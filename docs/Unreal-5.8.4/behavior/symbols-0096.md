# Записи 95001–96000

[По модулям](README.md) · [Предыдущий том](symbols-0095.md) · [Следующий том](symbols-0097.md)

<a id="sym-95001"></a>

## UE::RigLogic::Tests::SnapshotCurves::__anon18d422bf0102

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 206 · function

```
UE::RigLogic::Tests::SnapshotCurves::__anon18d422bf0102(const UE::Anim::FCurveElement& InElement)
```

Лямбда AST · строки 206–208

```
205 Захват лямбды — [&Result]
207 Вызывает Result.Add(InElement.Name, InElement.Value)
```

<a id="sym-95002"></a>

## UE::RigLogic::Tests::SetRawControlCurve

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 212 · function

```
void UE::RigLogic::Tests::SetRawControlCurve(FPoseContext & InputContext,FName CurveName,float Value)
```

Передаёт управление InputContext.Curve.Set с аргументами CurveName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 212–215

```
214 Вызывает InputContext.Curve.Set(CurveName, Value)
```

<a id="sym-95003"></a>

## UE::RigLogic::Tests::FAnimNodeFixture::FAnimNodeFixture

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 237 · function

```
UE::RigLogic::Tests::FAnimNodeFixture::FAnimNodeFixture()
```

AST · строки 237–239

```
237 Инициализирует — : MemMark(FMemStack::Get())
238 Пустое тело функции.
```

<a id="sym-95004"></a>

## UE::RigLogic::Tests::FAnimNodeFixture::Setup

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 244 · function

```
bool UE::RigLogic::Tests::FAnimNodeFixture::Setup(FAutomationTestBase & Test,bool bUseLegacyDNA)
```

AST · строки 244–298

```
246 Объявляет — const FString DNAFilePath = GetTestDNAFilePath();
247 Если (!FPaths::FileExists(DNAFilePath))
249   Вызывает Test.AddError(FString::Printf(TEXT("Test DNA not found at %s"), *DNAFilePath))
250   Возвращает false
253 Записывает в DNAReader значение LoadDNAFromFile(DNAFilePath)
254 Если (!DNAReader.IsValid())
256   Вызывает Test.AddError(FString::Printf(TEXT("LoadDNAFromFile returned an invalid reader for %s"), *DNAFilePath))
257   Возвращает false
260 Вызывает Skeleton.Reset(BuildSkeletonForDNA(*DNAReader))
261 Вызывает Mesh.Reset(BuildSkeletalMeshForDNA(Skeleton.Get(), *DNAReader))
263 Если (bUseLegacyDNA)
265   Если (AttachLegacyDNAToMesh(Mesh.Get(), DNAFilePath) == nullptr)
267     Вызывает Test.AddError(FString::Printf(TEXT("Failed to attach legacy UDNAAsset to mesh from %s"), *DNAFilePath))
268     Возвращает false
271 Иначе
273   Вызывает DNA.Reset(AttachDNAToMesh(Mesh.Get(), DNAFilePath))
274   Если (!DNA.IsValid())
276     Вызывает Test.AddError(FString::Printf(TEXT("Failed to attach UDNA to mesh from %s"), *DNAFilePath))
277     Возвращает false
281 Вызывает Component.Reset(BuildSkeletalMeshComponent(Mesh.Get()))
282 Вызывает AnimInstance.Reset(BuildAnimInstance(Component.Get()))
284 Записывает в Proxy значение MakeUnique<FTestAnimInstanceProxy>()
285 Вызывает Proxy->Initialize(AnimInstance.Get())
286 Вызывает Proxy->RecalcRequiredBones(Component.Get(), Mesh.Get())
288 Если (!Proxy->GetRequiredBones().IsValid())
290   Вызывает Test.AddError(TEXT("Proxy required-bones container is invalid"))
291   Возвращает false
294 Вызывает CacheDNAJointMapping()
295 Вызывает CacheExpectedCurveNames()
296 Вызывает CacheRawControlNames()
297 Возвращает true
```

<a id="sym-95005"></a>

## UE::RigLogic::Tests::FAnimNodeFixture::CacheDNAJointMapping

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 300 · function

```
void UE::RigLogic::Tests::FAnimNodeFixture::CacheDNAJointMapping()
```

AST · строки 300–312

```
302 Объявляет — const uint16 JointCount = DNAReader->GetJointCount();
303 Вызывает DNAJointToBoneIndex.Reset(JointCount)
304 Вызывает DNAJointToBoneIndex.AddUninitialized(JointCount)
306 Объявляет — const FReferenceSkeleton& RefSkeleton = Mesh->GetRefSkeleton();
307 Цикл — for (uint16 JointIndex = 0; JointIndex < JointCount; ++JointIndex)
309   Объявляет — const FName JointName(*DNAReader->GetJointName(JointIndex));
310   Записывает в DNAJointToBoneIndex[JointIndex] значение RefSkeleton.FindBoneIndex(JointName)
```

<a id="sym-95006"></a>

## UE::RigLogic::Tests::FAnimNodeFixture::CacheExpectedCurveNames

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 314 · function

```
void UE::RigLogic::Tests::FAnimNodeFixture::CacheExpectedCurveNames()
```

AST · строки 314–338

```
316 Объявляет — const uint16 LODIndex = 0;
317 Вызывает ExpectedMorphCurveNames.Reset()
318 Объявляет — TArrayView<const uint16> Mappings = DNAReader->GetMeshBlendShapeChannelMappingIndicesForLOD(LODIndex);
319 Перебор — for (const uint16 MappingIndex : Mappings)
321   Объявляет — const FMeshBlendShapeChannelMapping Mapping = DNAReader->GetMeshBlendShapeChannelMapping(MappingIndex);
322   Объявляет — const FString MeshName = DNAReader->GetMeshName(Mapping.MeshIndex);
323   Объявляет — const FString BlendShapeName = DNAReader->GetBlendShapeChannelName(Mapping.BlendShapeChannelIndex);
324   Вызывает ExpectedMorphCurveNames.Add(FName(*(MeshName + TEXT("__") + BlendShapeName)))
327 Вызывает ExpectedAnimMapCurveNames.Reset()
328 Объявляет — TArrayView<const uint16> AnimMapIndices = DNAReader->GetAnimatedMapIndicesForLOD(LODIndex);
329 Перебор — for (const uint16 AnimMapIndex : AnimMapIndices)
331   Объявляет — const FString AnimMapName = DNAReader->GetAnimatedMapName(AnimMapIndex);
332   Объявляет — FString ObjectName, AttrName;
333   Если (AnimMapName.Split(TEXT("."), &ObjectName, &AttrName))
335     Вызывает ExpectedAnimMapCurveNames.Add(FName(*(ObjectName + TEXT("_") + AttrName)))
```

<a id="sym-95007"></a>

## UE::RigLogic::Tests::FAnimNodeFixture::CacheRawControlNames

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 340 · function

```
void UE::RigLogic::Tests::FAnimNodeFixture::CacheRawControlNames()
```

AST · строки 340–357

```
342 Объявляет — const uint16 ControlCount = DNAReader->GetRawControlCount();
343 Вызывает RawControlNames.Reset(ControlCount)
344 Цикл — for (uint16 ControlIndex = 0; ControlIndex < ControlCount; ++ControlIndex)
346   Объявляет — const FString ControlName = DNAReader->GetRawControlName(ControlIndex);
347   Объявляет — FString ObjectName, AttrName;
348   Если (ControlName.Split(TEXT("."), &ObjectName, &AttrName))
350     Вызывает RawControlNames.Add(FName(*(ObjectName + TEXT("_") + AttrName)))
352   Иначе
354     Вызывает RawControlNames.Add(FName(*ControlName))
```

<a id="sym-95008"></a>

## UE::RigLogic::Tests::FAnimNodeFixture::InitializeAndCacheBones

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 359 · function

```
void UE::RigLogic::Tests::FAnimNodeFixture::InitializeAndCacheBones(FAnimNode_RigLogic & Node)
```

AST · строки 359–365

```
361 Объявляет — FAnimationInitializeContext InitContext(Proxy.Get());
362 Вызывает Node.Initialize_AnyThread(InitContext)
363 Объявляет — FAnimationCacheBonesContext CacheContext(Proxy.Get());
364 Вызывает Node.CacheBones_AnyThread(CacheContext)
```

<a id="sym-95009"></a>

## UE::RigLogic::Tests::FAnimNodeFixture::DidJointMove

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 367 · function

```
bool UE::RigLogic::Tests::FAnimNodeFixture::DidJointMove(const FPoseContext & OutputContext,uint16 DNAJointIndex,float Tolerance=KINDA_SMALL_NUMBER) const
```

AST · строки 367–389

```
369 Если (!DNAJointToBoneIndex.IsValidIndex(DNAJointIndex))
371   Возвращает false
374 Объявляет — const int32 MeshBoneIndex = DNAJointToBoneIndex[DNAJointIndex];
375 Если (MeshBoneIndex == INDEX_NONE)
377   Возвращает false
380 Объявляет — FBoneContainer& Bones = const_cast<FBoneContainer&>(OutputContext.Pose.GetBoneContainer());
381 Объявляет — const FCompactPoseBoneIndex CompactIndex = Bones.MakeCompactPoseIndex(FMeshPoseBoneIndex(MeshBoneIndex));
382 Если (CompactIndex.GetInt() == INDEX_NONE)
384   Возвращает false
387 Объявляет — const FTransform Posed = OutputContext.Pose[CompactIndex];
388 Возвращает !Posed.Equals(GetSentinelTransform(), Tolerance)
```

<a id="sym-95010"></a>

## UE::RigLogic::Tests::FAnimNodeFixture::CollectMovedJoints

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 391 · function

```
TArray<uint16> UE::RigLogic::Tests::FAnimNodeFixture::CollectMovedJoints(const FPoseContext & OutputContext,float Tolerance=KINDA_SMALL_NUMBER) const
```

AST · строки 391–402

```
393 Объявляет — TArray<uint16> Moved;
394 Цикл — for (uint16 JointIndex = 0; JointIndex < static_cast<uint16>(DNAJointToBoneIndex.Num()); ++JointIndex)
396   Если (DidJointMove(OutputContext, JointIndex, Tolerance))
398     Вызывает Moved.Add(JointIndex)
401 Возвращает Moved
```

<a id="sym-95011"></a>

## UE::RigLogic::Tests::SeedAllRawControlsZero

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 410 · function

```
void UE::RigLogic::Tests::SeedAllRawControlsZero(FPoseContext & InputContext,const FAnimNodeFixture & Fixture)
```

AST · строки 410–416

```
412 Перебор — for (const FName& Name : Fixture.RawControlNames)
414   Вызывает InputContext.Curve.Set(Name, 0.0f)
```

<a id="sym-95012"></a>

## UE::RigLogic::Tests::AssertJoint

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 428 · function

```
void UE::RigLogic::Tests::AssertJoint(FAutomationTestBase & Test,const FPoseContext & Output,const FAnimNodeFixture & Fixture,const FExpectedJoint & Expected,const TCHAR * ScenarioTag,float Tolerance=1.e-3f)
```

AST · строки 428–462

```
430 Объявляет — const int32 MeshBoneIndex = Fixture.DNAJointToBoneIndex[Expected.JointIndex];
431 Если (MeshBoneIndex == INDEX_NONE)
433   Вызывает Test.AddError(FString::Printf(TEXT("%s J%u: not in ref skeleton"), ScenarioTag, Expected.JointIndex))
434   Завершает вызов без значения
437 Объявляет — FBoneContainer& Bones = const_cast<FBoneContainer&>(Output.Pose.GetBoneContainer());
438 Объявляет — const FCompactPoseBoneIndex CompactIndex = Bones.MakeCompactPoseIndex(FMeshPoseBoneIndex(MeshBoneIndex));
439 Если (CompactIndex.GetInt() == INDEX_NONE)
441   Вызывает Test.AddError(FString::Printf(TEXT("%s J%u: not in compact pose"), ScenarioTag, Expected.JointIndex))
442   Завершает вызов без значения
445 Объявляет — const FTransform Posed = Output.Pose[CompactIndex];
446 Объявляет — const FVector T = Posed.GetTranslation();
447 Объявляет — const FQuat R = Posed.GetRotation();
448 Объявляет — const float QuatLength = static_cast<float>(R.Size());
449 Вызывает Test.TestEqual(*FString::Printf(TEXT("%s J%u rotation must be a unit quaternion"), ScenarioTag, Expected.JointIndex), QuatLength, 1.0f, 1.e-3f)
450 Объявляет — const FVector S = Posed.GetScale3D();
452 Вызывает Test.TestEqual(*FString::Printf(TEXT("%s J%u TX"), ScenarioTag, Expected.JointIndex), static_cast<float>(T.X), static_cast<float>(Expected.Translation.X), Tolerance)
453 Вызывает Test.TestEqual(*FString::Printf(TEXT("%s J%u TY"), ScenarioTag, Expected.JointIndex), static_cast<float>(T.Y), static_cast<float>(Expected.Translation.Y), Tolerance)
454 Вызывает Test.TestEqual(*FString::Printf(TEXT("%s J%u TZ"), ScenarioTag, Expected.JointIndex), static_cast<float>(T.Z), static_cast<float>(Expected.Translation.Z), Tolerance)
455 Вызывает Test.TestEqual(*FString::Printf(TEXT("%s J%u RX"), ScenarioTag, Expected.JointIndex), static_cast<float>(R.X), static_cast<float>(Expected.Rotation.X), Tolerance)
456 Вызывает Test.TestEqual(*FString::Printf(TEXT("%s J%u RY"), ScenarioTag, Expected.JointIndex), static_cast<float>(R.Y), static_cast<float>(Expected.Rotation.Y), Tolerance)
457 Вызывает Test.TestEqual(*FString::Printf(TEXT("%s J%u RZ"), ScenarioTag, Expected.JointIndex), static_cast<float>(R.Z), static_cast<float>(Expected.Rotation.Z), Tolerance)
458 Вызывает Test.TestEqual(*FString::Printf(TEXT("%s J%u RW"), ScenarioTag, Expected.JointIndex), static_cast<float>(R.W), static_cast<float>(Expected.Rotation.W), Tolerance)
459 Вызывает Test.TestEqual(*FString::Printf(TEXT("%s J%u SX"), ScenarioTag, Expected.JointIndex), static_cast<float>(S.X), static_cast<float>(Expected.Scale.X), Tolerance)
460 Вызывает Test.TestEqual(*FString::Printf(TEXT("%s J%u SY"), ScenarioTag, Expected.JointIndex), static_cast<float>(S.Y), static_cast<float>(Expected.Scale.Y), Tolerance)
461 Вызывает Test.TestEqual(*FString::Printf(TEXT("%s J%u SZ"), ScenarioTag, Expected.JointIndex), static_cast<float>(S.Z), static_cast<float>(Expected.Scale.Z), Tolerance)
```

<a id="sym-95013"></a>

## UE::RigLogic::Tests::RunCacheBonesResolutionTest

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 482 · function

```
void UE::RigLogic::Tests::RunCacheBonesResolutionTest(FAutomationTestBase & Test,bool bUseLegacyDNA)
```

AST · строки 482–508

```
484 Объявляет — FAnimNodeFixture Fixture;
485 Если (!Fixture.Setup(Test, bUseLegacyDNA))
487   Завершает вызов без значения
490 Объявляет — FAnimNode_RigLogic Node;
491 Вызывает Fixture.InitializeAndCacheBones(Node)
493 Объявляет — FPoseContext Output(Fixture.Proxy.Get());
494 Вызывает SeedSentinelPose(Output)
495 Вызывает SeedAllRawControlsZero(Output, Fixture)
496 Вызывает Node.Evaluate_AnyThread(Output)
500 Вызывает Test.TestFalse(TEXT("Some DNA joints should be written by Evaluate"), Fixture.CollectMovedJoints(Output).IsEmpty())
503 Объявляет — const TMap<FName, float> Curves = SnapshotCurves(Output);
504 Перебор — for (const FName& Expected : Fixture.ExpectedMorphCurveNames)
506   Вызывает Test.TestTrue(*FString::Printf(TEXT("Morph curve missing: %s"), *Expected.ToString()), Curves.Contains(Expected))
```

<a id="sym-95014"></a>

## FAnimNode_RigLogic_CacheBones_ResolvesDNAFromAssetUserData::RunTest

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 512 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAnimNode_RigLogic_CacheBones_ResolvesDNAFromAssetUserData,"RigLogic.RigLogicModule.AnimNode_RigLogic.CacheBones.ResolvesDNAFromAssetUserData",GTestFlags)bool FAnimNode_RigLogic_CacheBones_ResolvesDNAFromAssetUserData::RunTest(const FString &)
```

AST · строки 512–516

```
514 Вызывает UE::RigLogic::Tests::RunCacheBonesResolutionTest(*this, /*bUseLegacyDNA=*/false)
515 Возвращает true
```

<a id="sym-95015"></a>

## FAnimNode_RigLogic_CacheBones_ResolvesDNAFromLegacyAssetUserData::RunTest

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 519 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAnimNode_RigLogic_CacheBones_ResolvesDNAFromLegacyAssetUserData,"RigLogic.RigLogicModule.AnimNode_RigLogic.CacheBones.ResolvesDNAFromLegacyAssetUserData",GTestFlags)bool FAnimNode_RigLogic_CacheBones_ResolvesDNAFromLegacyAssetUserData::RunTest(const FString &)
```

AST · строки 519–523

```
521 Вызывает UE::RigLogic::Tests::RunCacheBonesResolutionTest(*this, /*bUseLegacyDNA=*/true)
522 Возвращает true
```

<a id="sym-95016"></a>

## FAnimNode_RigLogic_Evaluate_WritesNoNaN::RunTest

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 530 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAnimNode_RigLogic_Evaluate_WritesNoNaN,"RigLogic.RigLogicModule.AnimNode_RigLogic.Evaluate.WritesNoNaN",GTestFlags)bool FAnimNode_RigLogic_Evaluate_WritesNoNaN::RunTest(const FString &)
```

AST · строки 530–574

```
532 Объявляет — using namespace UE::RigLogic::Tests;
534 Объявляет — FAnimNodeFixture Fixture;
535 Если (!Fixture.Setup(*this, /*bUseLegacyDNA=*/false))
537   Возвращает false
540 Объявляет — FAnimNode_RigLogic Node;
541 Вызывает Fixture.InitializeAndCacheBones(Node)
543 Объявляет — FPoseContext Output(Fixture.Proxy.Get());
544 Вызывает SeedSentinelPose(Output)
545 Вызывает SeedAllRawControlsZero(Output, Fixture)
546 Перебор — for (const FName& ControlName : Fixture.RawControlNames)
548   Вызывает SetRawControlCurve(Output, ControlName, 1.0e6f)
550 Вызывает Node.Evaluate_AnyThread(Output)
552 Объявляет — const FBoneContainer& Bones = Output.Pose.GetBoneContainer();
553 Перебор — for (FCompactPoseBoneIndex CompactIndex : Output.Pose.ForEachBoneIndex())
555   Объявляет — const FTransform& T = Output.Pose[CompactIndex];
556   Если (T.ContainsNaN())
558     Объявляет — const FMeshPoseBoneIndex MeshIndex = const_cast<FBoneContainer&>(Bones).MakeMeshPoseIndex(CompactIndex);
559     Вызывает AddError(FString::Printf(TEXT("Bone transform contains NaN: %s"), *Bones.GetReferenceSkeleton().GetBoneName(MeshIndex.GetInt()).ToString()))
560     Возвращает false
564 Объявляет — bool bCurveNaN = false;
565 Вызывает Output.Curve.ForEachElement([&bCurveNaN](const UE::Anim::FCurveElement& InElement) { if (FMath::IsNaN(InElement.Value)) { bCurveNaN = true; } })
572 Вызывает TestFalse(TEXT("No output curve should be NaN"), bCurveNaN)
573 Возвращает true
```

<a id="sym-95017"></a>

## FAnimNode_RigLogic_Evaluate_WritesNoNaN::RunTest::__anon18d422bf0302

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 566 · function

```
FAnimNode_RigLogic_Evaluate_WritesNoNaN::RunTest::__anon18d422bf0302(const UE::Anim::FCurveElement& InElement)
```

Лямбда AST · строки 566–571

```
565 Захват лямбды — [&bCurveNaN]
567 Если (FMath::IsNaN(InElement.Value))
569   Записывает в bCurveNaN значение true
```

<a id="sym-95018"></a>

## FAnimNode_RigLogic_Evaluate_CachedAndUncachedAgree::RunTest

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 581 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAnimNode_RigLogic_Evaluate_CachedAndUncachedAgree,"RigLogic.RigLogicModule.AnimNode_RigLogic.Evaluate.CachedAndUncachedAgree",GTestFlags)bool FAnimNode_RigLogic_Evaluate_CachedAndUncachedAgree::RunTest(const FString &)
```

AST · строки 581–644

```
583 Объявляет — using namespace UE::RigLogic::Tests;
585 Объявляет — FAnimNodeFixture Fixture;
586 Если (!Fixture.Setup(*this, /*bUseLegacyDNA=*/false))
588   Возвращает false
591 Объявляет — FAnimNode_RigLogic Uncached;
592 Записывает в Uncached.CacheAnimCurveNames значение false
593 Вызывает Fixture.InitializeAndCacheBones(Uncached)
595 Объявляет — FAnimNode_RigLogic Cached;
596 Записывает в Cached.CacheAnimCurveNames значение true
597 Вызывает Fixture.InitializeAndCacheBones(Cached)
599 Объявляет — auto SeedInputs = [&Fixture](FPoseContext& Ctx) { float Value = 0.1f; for (const FName& ControlName : Fixture.RawControlNames) { SetRawControlCurve(Ctx, ControlName, Value); Value = FMath::Min(Value + 0.05f, 1.0f); } };
609 Объявляет — FPoseContext UncachedOutput(Fixture.Proxy.Get());
610 Вызывает SeedSentinelPose(UncachedOutput)
611 Вызывает SeedAllRawControlsZero(UncachedOutput, Fixture)
612 Вызывает SeedInputs(UncachedOutput)
613 Вызывает Uncached.Evaluate_AnyThread(UncachedOutput)
617 Объявляет — FPoseContext CachedOutput(Fixture.Proxy.Get());
618 Вызывает SeedSentinelPose(CachedOutput)
619 Вызывает SeedAllRawControlsZero(CachedOutput, Fixture)
620 Вызывает SeedInputs(CachedOutput)
621 Вызывает Cached.Evaluate_AnyThread(CachedOutput)
623 Перебор — for (FCompactPoseBoneIndex CompactIndex : UncachedOutput.Pose.ForEachBoneIndex())
625   Объявляет — const FTransform& TUncached = UncachedOutput.Pose[CompactIndex];
626   Объявляет — const FTransform& TCached = CachedOutput.Pose[CompactIndex];
627   Вызывает TestTrue(TEXT("Cached path produced a different bone transform"), TUncached.Equals(TCached, 1.e-4f))
630 Объявляет — const TMap<FName, float> UncachedCurves = SnapshotCurves(UncachedOutput);
631 Объявляет — const TMap<FName, float> CachedCurves = SnapshotCurves(CachedOutput);
632 Вызывает TestEqual(TEXT("Cached and uncached paths emitted a different number of curves"), UncachedCurves.Num(), CachedCurves.Num())
633 Перебор — for (const TPair<FName, float>& Pair : UncachedCurves)
635   Объявляет — const float* Other = CachedCurves.Find(Pair.Key);
636   Если (Other == nullptr)
638     Вызывает AddError(FString::Printf(TEXT("Curve %s present in uncached output but missing from cached"), *Pair.Key.ToString()))
639     Переходит к следующей итерации — continue;
641   Вызывает TestEqual(*FString::Printf(TEXT("Curve %s value differs between cached and uncached"), *Pair.Key.ToString()), Pair.Value, *Other, 1.e-4f)
643 Возвращает true
```

<a id="sym-95019"></a>

## FAnimNode_RigLogic_Evaluate_CachedAndUncachedAgree::RunTest::__anon18d422bf0402

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 600 · function

```
FAnimNode_RigLogic_Evaluate_CachedAndUncachedAgree::RunTest::__anon18d422bf0402(FPoseContext& Ctx)
```

Лямбда AST · строки 600–607

```
599 Захват лямбды — [&Fixture]
601 Объявляет — float Value = 0.1f;
602 Перебор — for (const FName& ControlName : Fixture.RawControlNames)
604   Вызывает SetRawControlCurve(Ctx, ControlName, Value)
605   Записывает в Value значение FMath::Min(Value + 0.05f, 1.0f)
```

<a id="sym-95020"></a>

## FAnimNode_RigLogic_Fixtures_AnimMapCurvesAtZero::RunTest

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 700 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAnimNode_RigLogic_Fixtures_AnimMapCurvesAtZero,"RigLogic.RigLogicModule.AnimNode_RigLogic.Fixtures.AnimMapCurvesAtZero",GTestFlags)bool FAnimNode_RigLogic_Fixtures_AnimMapCurvesAtZero::RunTest(const FString &)
```

AST · строки 700–732

```
702 Объявляет — using namespace UE::RigLogic::Tests;
704 Объявляет — FAnimNodeFixture Fixture;
705 Если (!Fixture.Setup(*this, /*bUseLegacyDNA=*/false))
707   Возвращает false
710 Объявляет — FAnimNode_RigLogic Node;
711 Вызывает Fixture.InitializeAndCacheBones(Node)
713 Объявляет — FPoseContext Output(Fixture.Proxy.Get());
714 Вызывает SeedSentinelPose(Output)
715 Вызывает SeedAllRawControlsZero(Output, Fixture)
717 Вызывает Node.Evaluate_AnyThread(Output)
719 Объявляет — const TMap<FName, float> Curves = SnapshotCurves(Output);
720 Перебор — for (const TPair<const TCHAR*, float>& Expected : Fixtures::ExpectedAnimMapCurvesAtZero)
722   Объявляет — const FName Name(Expected.Key);
723   Объявляет — const float* ActualPtr = Curves.Find(Name);
724   Если (ActualPtr == nullptr)
726     Вызывает AddError(FString::Printf(TEXT("Animated-map curve missing: %s"), Expected.Key))
727     Переходит к следующей итерации — continue;
729   Вызывает TestEqual(*FString::Printf(TEXT("Animated-map curve %s value"), Expected.Key), *ActualPtr, Expected.Value, 1.e-4f)
731 Возвращает true
```

<a id="sym-95021"></a>

## FAnimNode_RigLogic_Fixtures_BlendShapeCurvesAtZero::RunTest

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 735 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAnimNode_RigLogic_Fixtures_BlendShapeCurvesAtZero,"RigLogic.RigLogicModule.AnimNode_RigLogic.Fixtures.BlendShapeCurvesAtZero",GTestFlags)bool FAnimNode_RigLogic_Fixtures_BlendShapeCurvesAtZero::RunTest(const FString &)
```

AST · строки 735–769

```
737 Объявляет — using namespace UE::RigLogic::Tests;
743 Объявляет — FAnimNodeFixture Fixture;
744 Если (!Fixture.Setup(*this, /*bUseLegacyDNA=*/false))
746   Возвращает false
749 Объявляет — FAnimNode_RigLogic Node;
750 Вызывает Fixture.InitializeAndCacheBones(Node)
752 Объявляет — FPoseContext Output(Fixture.Proxy.Get());
753 Вызывает SeedSentinelPose(Output)
754 Вызывает SeedAllRawControlsZero(Output, Fixture)
755 Вызывает Node.Evaluate_AnyThread(Output)
757 Объявляет — const TMap<FName, float> Curves = SnapshotCurves(Output);
758 Перебор — for (const FName& Name : Fixture.ExpectedMorphCurveNames)
760   Объявляет — const float* ActualPtr = Curves.Find(Name);
761   Если (ActualPtr == nullptr)
763     Вызывает AddError(FString::Printf(TEXT("Morph curve missing: %s"), *Name.ToString()))
764     Переходит к следующей итерации — continue;
766   Вызывает TestEqual(*FString::Printf(TEXT("Morph curve %s should be zero at zero input"), *Name.ToString()), *ActualPtr, 0.0f, 1.e-4f)
768 Возвращает true
```

<a id="sym-95022"></a>

## FAnimNode_RigLogic_Fixtures_JointsAtZero::RunTest

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 772 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAnimNode_RigLogic_Fixtures_JointsAtZero,"RigLogic.RigLogicModule.AnimNode_RigLogic.Fixtures.JointsAtZero",GTestFlags)bool FAnimNode_RigLogic_Fixtures_JointsAtZero::RunTest(const FString &)
```

AST · строки 772–806

```
774 Объявляет — using namespace UE::RigLogic::Tests;
787 Объявляет — FAnimNodeFixture Fixture;
788 Если (!Fixture.Setup(*this, /*bUseLegacyDNA=*/false))
790   Возвращает false
793 Объявляет — FAnimNode_RigLogic Node;
794 Вызывает Fixture.InitializeAndCacheBones(Node)
796 Объявляет — FPoseContext Output(Fixture.Proxy.Get());
797 Вызывает SeedSentinelPose(Output)
798 Вызывает SeedAllRawControlsZero(Output, Fixture)
799 Вызывает Node.Evaluate_AnyThread(Output)
801 Перебор — for (const FExpectedJoint& Expected : Fixtures::ExpectedJointsAtZero)
803   Вызывает AssertJoint(*this, Output, Fixture, Expected, TEXT("Zero"))
805 Возвращает true
```

<a id="sym-95023"></a>

## FAnimNode_RigLogic_Fixtures_SingleControlAtRB1::RunTest

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 892 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAnimNode_RigLogic_Fixtures_SingleControlAtRB1,"RigLogic.RigLogicModule.AnimNode_RigLogic.Fixtures.SingleControlAtRB1",GTestFlags)bool FAnimNode_RigLogic_Fixtures_SingleControlAtRB1::RunTest(const FString &)
```

AST · строки 892–945

```
894 Объявляет — using namespace UE::RigLogic::Tests;
900 Объявляет — FAnimNodeFixture Fixture;
901 Если (!Fixture.Setup(*this, /*bUseLegacyDNA=*/false))
903   Возвращает false
906 Объявляет — FAnimNode_RigLogic Node;
907 Вызывает Fixture.InitializeAndCacheBones(Node)
909 Объявляет — FPoseContext Output(Fixture.Proxy.Get());
910 Вызывает SeedSentinelPose(Output)
911 Вызывает SeedAllRawControlsZero(Output, Fixture)
912 Вызывает SetRawControlCurve(Output, Fixture.RawControlNames[1], 1.0f)
913 Вызывает Node.Evaluate_AnyThread(Output)
915 Перебор — for (const FExpectedJoint& Expected : Fixtures::ExpectedJointsAtRB1)
917   Вызывает AssertJoint(*this, Output, Fixture, Expected, TEXT("RB1"))
920 Объявляет — const TMap<FName, float> Curves = SnapshotCurves(Output);
921 Перебор — for (const TPair<const TCHAR*, float>& Expected : Fixtures::ExpectedMorphCurves_RB1)
923   Объявляет — const FName Name(Expected.Key);
924   Объявляет — const float* ActualPtr = Curves.Find(Name);
925   Если (ActualPtr == nullptr)
927     Вызывает AddError(FString::Printf(TEXT("Morph curve missing: %s"), Expected.Key))
928     Переходит к следующей итерации — continue;
930   Вызывает TestEqual(*FString::Printf(TEXT("Morph curve %s value at R.B=1"), Expected.Key), *ActualPtr, Expected.Value, 1.e-4f)
932 Перебор — for (const TPair<const TCHAR*, float>& Expected : Fixtures::ExpectedAnimMapCurves_RB1)
934   Объявляет — const FName Name(Expected.Key);
935   Объявляет — const float* ActualPtr = Curves.Find(Name);
936   Если (ActualPtr == nullptr)
938     Вызывает AddError(FString::Printf(TEXT("Animated-map curve missing: %s"), Expected.Key))
939     Переходит к следующей итерации — continue;
941   Вызывает TestEqual(*FString::Printf(TEXT("Animated-map curve %s value at R.B=1"), Expected.Key), *ActualPtr, Expected.Value, 1.e-4f)
944 Возвращает true
```

<a id="sym-95024"></a>

## FAnimNode_RigLogic_Fixtures_RawControlScalesLinearly::RunTest

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 948 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAnimNode_RigLogic_Fixtures_RawControlScalesLinearly,"RigLogic.RigLogicModule.AnimNode_RigLogic.Fixtures.RawControlScalesLinearly",GTestFlags)bool FAnimNode_RigLogic_Fixtures_RawControlScalesLinearly::RunTest(const FString &)
```

AST · строки 948–995

```
950 Объявляет — using namespace UE::RigLogic::Tests;
955 Объявляет — FAnimNodeFixture Fixture;
956 Если (!Fixture.Setup(*this, /*bUseLegacyDNA=*/false))
958   Возвращает false
961 Объявляет — FAnimNode_RigLogic Node;
962 Вызывает Fixture.InitializeAndCacheBones(Node)
964 Объявляет — FPoseContext Neutral(Fixture.Proxy.Get());
965 Вызывает SeedSentinelPose(Neutral)
966 Вызывает SeedAllRawControlsZero(Neutral, Fixture)
967 Вызывает Node.Evaluate_AnyThread(Neutral)
969 Объявляет — FPoseContext Half(Fixture.Proxy.Get());
970 Вызывает SeedSentinelPose(Half)
971 Вызывает SeedAllRawControlsZero(Half, Fixture)
972 Вызывает SetRawControlCurve(Half, Fixture.RawControlNames[1], 0.5f)
973 Вызывает Node.Evaluate_AnyThread(Half)
975 Объявляет — FPoseContext Full(Fixture.Proxy.Get());
976 Вызывает SeedSentinelPose(Full)
977 Вызывает SeedAllRawControlsZero(Full, Fixture)
978 Вызывает SetRawControlCurve(Full, Fixture.RawControlNames[1], 1.0f)
979 Вызывает Node.Evaluate_AnyThread(Full)
981 Объявляет — const int32 J0BoneIndex = Fixture.DNAJointToBoneIndex[0];
982 Объявляет — FBoneContainer& B = const_cast<FBoneContainer&>(Full.Pose.GetBoneContainer());
983 Объявляет — const FCompactPoseBoneIndex J0 = B.MakeCompactPoseIndex(FMeshPoseBoneIndex(J0BoneIndex));
985 Объявляет — const FVector NeutralT = Neutral.Pose[J0].GetTranslation();
986 Объявляет — const FVector HalfDelta = Half.Pose[J0].GetTranslation() - NeutralT;
987 Объявляет — const FVector FullDelta = Full.Pose[J0].GetTranslation() - NeutralT;
989 Вызывает TestEqual(TEXT("Joint 0 dTx scales linearly"), static_cast<float>(HalfDelta.X) * 2.0f, static_cast<float>(FullDelta.X), 1.e-3f)
990 Вызывает TestEqual(TEXT("Joint 0 dTy scales linearly"), static_cast<float>(HalfDelta.Y) * 2.0f, static_cast<float>(FullDelta.Y), 1.e-3f)
991 Вызывает TestEqual(TEXT("Joint 0 dTz scales linearly"), static_cast<float>(HalfDelta.Z) * 2.0f, static_cast<float>(FullDelta.Z), 1.e-3f)
993 Вызывает TestEqual(TEXT("Joint 0 dTz at R.B=1 equals expected value 0.05f"), static_cast<float>(FullDelta.Z), 0.05f, 1.e-3f)
994 Возвращает true
```

<a id="sym-95025"></a>

## FAnimNode_RigLogic_Fixtures_MultiControlPSDActivation::RunTest

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 1106 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAnimNode_RigLogic_Fixtures_MultiControlPSDActivation,"RigLogic.RigLogicModule.AnimNode_RigLogic.Fixtures.MultiControlPSDActivation",GTestFlags)bool FAnimNode_RigLogic_Fixtures_MultiControlPSDActivation::RunTest(const FString &)
```

AST · строки 1106–1158

```
1108 Объявляет — using namespace UE::RigLogic::Tests;
1111 Объявляет — FAnimNodeFixture Fixture;
1112 Если (!Fixture.Setup(*this, /*bUseLegacyDNA=*/false))
1114   Возвращает false
1117 Объявляет — FAnimNode_RigLogic Node;
1118 Вызывает Fixture.InitializeAndCacheBones(Node)
1120 Объявляет — FPoseContext Output(Fixture.Proxy.Get());
1121 Вызывает SeedSentinelPose(Output)
1122 Вызывает SeedAllRawControlsZero(Output, Fixture)
1123 Вызывает SetRawControlCurve(Output, Fixture.RawControlNames[0], 1.0f)
1124 Вызывает SetRawControlCurve(Output, Fixture.RawControlNames[3], 1.0f)
1125 Вызывает SetRawControlCurve(Output, Fixture.RawControlNames[6], 1.0f)
1126 Вызывает Node.Evaluate_AnyThread(Output)
1129 Перебор — for (const FExpectedJoint& Expected : Fixtures::ExpectedJointsAtRABDG1)
1131   Вызывает AssertJoint(*this, Output, Fixture, Expected, TEXT("RABDG1"))
1135 Объявляет — const TMap<FName, float> Curves = SnapshotCurves(Output);
1136 Перебор — for (const TPair<const TCHAR*, float>& E : Fixtures::ExpectedMorphCurves_RABDG1)
1138   Объявляет — const float* Actual = Curves.Find(FName(E.Key));
1139   Если (Actual == nullptr)
1141     Вызывает AddError(FString::Printf(TEXT("Morph curve missing: %s"), E.Key))
1142     Переходит к следующей итерации — continue;
1144   Вызывает TestEqual(*FString::Printf(TEXT("Morph curve %s"), E.Key), *Actual, E.Value, 1.e-4f)
1146 Перебор — for (const TPair<const TCHAR*, float>& E : Fixtures::ExpectedAnimMapCurves_RABDG1)
1148   Объявляет — const float* Actual = Curves.Find(FName(E.Key));
1149   Если (Actual == nullptr)
1151     Вызывает AddError(FString::Printf(TEXT("Animated-map curve missing: %s"), E.Key))
1152     Переходит к следующей итерации — continue;
1154   Вызывает TestEqual(*FString::Printf(TEXT("Animated-map curve %s"), E.Key), *Actual, E.Value, 1.e-4f)
1157 Возвращает true
```

<a id="sym-95026"></a>

## FAnimNode_RigLogic_Fixtures_ConditionalAtNonZeroInput::RunTest

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 1173 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAnimNode_RigLogic_Fixtures_ConditionalAtNonZeroInput,"RigLogic.RigLogicModule.AnimNode_RigLogic.Fixtures.ConditionalAtNonZeroInput",GTestFlags)bool FAnimNode_RigLogic_Fixtures_ConditionalAtNonZeroInput::RunTest(const FString &)
```

AST · строки 1173–1201

```
1175 Объявляет — using namespace UE::RigLogic::Tests;
1177 Объявляет — FAnimNodeFixture Fixture;
1178 Если (!Fixture.Setup(*this, /*bUseLegacyDNA=*/false))
1180   Возвращает false
1183 Объявляет — FAnimNode_RigLogic Node;
1184 Вызывает Fixture.InitializeAndCacheBones(Node)
1186 Объявляет — FPoseContext Output(Fixture.Proxy.Get());
1187 Вызывает SeedSentinelPose(Output)
1188 Вызывает SeedAllRawControlsZero(Output, Fixture)
1189 Вызывает SetRawControlCurve(Output, Fixture.RawControlNames[1], 0.5f)
1190 Вызывает Node.Evaluate_AnyThread(Output)
1192 Объявляет — const TMap<FName, float> Curves = SnapshotCurves(Output);
1193 Объявляет — const float* AB = Curves.Find(FName(TEXT("A_B")));
1194 Если (AB == nullptr)
1196   Вызывает AddError(TEXT("A_B animated-map curve missing"))
1197   Возвращает false
1199 Вызывает TestEqual(TEXT("A_B at R.B=0.5 hits conditional in active region (slope*0.5 + cut = 0.95)"), *AB, 0.95f, 1.e-4f)
1200 Возвращает true
```

<a id="sym-95027"></a>

## UE::RigLogic::Tests::OverrideRigLogicConfig

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 1217 · function

```
void UE::RigLogic::Tests::OverrideRigLogicConfig(UDNA * DNA,TFunctionRef<void (FRigLogicConfiguration &)> Mutator)
```

AST · строки 1217–1223

```
1219 Вызывает Mutator(DNA->RigLogicConfiguration)
1220 Объявляет — FProperty* Prop = FindFProperty<FProperty>(UDNA::StaticClass(), GET_MEMBER_NAME_CHECKED(UDNA, RigLogicConfiguration));
1221 Объявляет — FPropertyChangedEvent Event(Prop, EPropertyChangeType::ValueSet);
1222 Вызывает DNA->PostEditChangeProperty(Event)
```

<a id="sym-95028"></a>

## FAnimNode_RigLogic_Config_LoadJointsFalseSkipsJoints::RunTest

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 1227 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAnimNode_RigLogic_Config_LoadJointsFalseSkipsJoints,"RigLogic.RigLogicModule.AnimNode_RigLogic.Config.LoadJointsFalseSkipsJoints",GTestFlags)bool FAnimNode_RigLogic_Config_LoadJointsFalseSkipsJoints::RunTest(const FString &)
```

AST · строки 1227–1316

```
1229 Объявляет — using namespace UE::RigLogic::Tests;
1241 Объявляет — auto EvaluateWith = [this](TFunctionRef<void(FRigLogicConfiguration&)> ConfigMutator) -> TTuple<bool, TArray<FTransform>, TMap<FName, float>> { FAnimNodeFixture Fixture; if (!Fixture.Setup(*this, /*bUseLegacyDNA=*/false)) { return {}; } if (!Fixture.DNA.IsValid()) { return {}; } OverrideRigLogicConfig(Fixture.DNA.Get(), ConfigMutator); FAnimNode_RigLogic Node; Fixture.InitializeAndCacheBones(Node); FPoseContext Output(Fixture.Proxy.Get()); SeedSentinelPose(Output); SeedAllRawControlsZero(Output, Fixture); SetRawControlCurve(Output, Fixture.RawControlNames[0], 1.0f); SetRawControlCurve(Output, Fixture.RawControlNames[3], 1.0f); SetRawControlCurve(Output, Fixture.RawControlNames[6], 1.0f); Node.Evaluate_AnyThread(Output); TArray<FTransform> JointTransforms; // Snapshot the variable joints' transforms (in DNA-joint-index order). static const uint16 VariableJoints[] = { 0, 2, 4, 5, 6, 7 }; FBoneContainer& Bones = const_cast<FBoneContainer&>(Output.Pose.GetBoneContainer()); for (const uint16 J : VariableJoints) { const int32 MeshIdx = Fixture.DNAJointToBoneIndex[J]; const FCompactPoseBoneIndex CompactIdx = Bones.MakeCompactPoseIndex(FMeshPoseBoneIndex(MeshIdx)); JointTransforms.Add(CompactIdx.GetInt() != INDEX_NONE ? Output.Pose[CompactIdx] : FTransform::Identity); } return MakeTuple(true, JointTransforms, SnapshotCurves(Output)); };
1280 Объявляет — auto Default = EvaluateWith([](FRigLogicConfiguration&) { /* leave defaults */ });
1281 Объявляет — auto NoJoints = EvaluateWith([](FRigLogicConfiguration& Cfg) { Cfg.LoadJoints = false; });
1285 Если (!Default.Get<0>() || !NoJoints.Get<0>())
1287   Вызывает AddError(TEXT("Fixture setup failed"))
1288   Возвращает false
1291 Объявляет — const TArray<FTransform>& DefaultJoints = Default.Get<1>();
1292 Объявляет — const TArray<FTransform>& NoJointsJoints = NoJoints.Get<1>();
1295 Объявляет — bool bAnyDiffer = false;
1296 Цикл — for (int32 i = 0; i < DefaultJoints.Num(); ++i)
1298   Если (!DefaultJoints[i].Equals(NoJointsJoints[i], 1.e-3f))
1300     Записывает в bAnyDiffer значение true
1301     Выходит из ближайшего цикла или switch — break;
1304 Вызывает TestTrue(TEXT("Variable joint transforms must differ between LoadJoints=true and LoadJoints=false"), bAnyDiffer)
1308 Цикл — for (int32 i = 0; i < NoJointsJoints.Num(); ++i)
1310   Вызывает TestTrue(*FString::Printf(TEXT("Variable joint #%d should equal ref pose with LoadJoints=false"), i), NoJointsJoints[i].Equals(FTransform::Identity, 1.e-3f))
1314 Вызывает TestTrue(TEXT("Morph curves should still be emitted with LoadJoints=false"), NoJoints.Get<2>().Contains(FName(TEXT("MA__BA"))))
1315 Возвращает true
```

<a id="sym-95029"></a>

## FAnimNode_RigLogic_Config_LoadJointsFalseSkipsJoints::RunTest::__anon18d422bf0502

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 1243 · function

```
TTuple<bool,TArray<FTransform>,TMap<FName,float>> FAnimNode_RigLogic_Config_LoadJointsFalseSkipsJoints::RunTest::__anon18d422bf0502(TFunctionRef<void(FRigLogicConfiguration&)> ConfigMutator)
```

Лямбда AST · строки 1243–1278

```
1241 Захват лямбды — [this]
1244 Объявляет — FAnimNodeFixture Fixture;
1245 Если (!Fixture.Setup(*this, /*bUseLegacyDNA=*/false))
1247   Возвращает {}
1249 Если (!Fixture.DNA.IsValid())
1251   Возвращает {}
1254 Вызывает OverrideRigLogicConfig(Fixture.DNA.Get(), ConfigMutator)
1256 Объявляет — FAnimNode_RigLogic Node;
1257 Вызывает Fixture.InitializeAndCacheBones(Node)
1259 Объявляет — FPoseContext Output(Fixture.Proxy.Get());
1260 Вызывает SeedSentinelPose(Output)
1261 Вызывает SeedAllRawControlsZero(Output, Fixture)
1262 Вызывает SetRawControlCurve(Output, Fixture.RawControlNames[0], 1.0f)
1263 Вызывает SetRawControlCurve(Output, Fixture.RawControlNames[3], 1.0f)
1264 Вызывает SetRawControlCurve(Output, Fixture.RawControlNames[6], 1.0f)
1265 Вызывает Node.Evaluate_AnyThread(Output)
1267 Объявляет — TArray<FTransform> JointTransforms;
1269 Объявляет — static const uint16 VariableJoints[] = { 0, 2, 4, 5, 6, 7 };
1270 Объявляет — FBoneContainer& Bones = const_cast<FBoneContainer&>(Output.Pose.GetBoneContainer());
1271 Перебор — for (const uint16 J : VariableJoints)
1273   Объявляет — const int32 MeshIdx = Fixture.DNAJointToBoneIndex[J];
1274   Объявляет — const FCompactPoseBoneIndex CompactIdx = Bones.MakeCompactPoseIndex(FMeshPoseBoneIndex(MeshIdx));
1275   Вызывает JointTransforms.Add(CompactIdx.GetInt() != INDEX_NONE ? Output.Pose[CompactIdx] : FTransform::Identity)
1277 Возвращает MakeTuple(true, JointTransforms, SnapshotCurves(Output))
```

<a id="sym-95030"></a>

## FAnimNode_RigLogic_Config_LoadJointsFalseSkipsJoints::RunTest::__anon18d422bf0602

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 1280 · function

```
FAnimNode_RigLogic_Config_LoadJointsFalseSkipsJoints::RunTest::__anon18d422bf0602(FRigLogicConfiguration&)
```

Лямбда AST · строки 1280–1280

```
1280 Захват лямбды — []
1280 Пустое тело функции.
```

<a id="sym-95031"></a>

## FAnimNode_RigLogic_Config_LoadJointsFalseSkipsJoints::RunTest::__anon18d422bf0702

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 1282 · function

```
FAnimNode_RigLogic_Config_LoadJointsFalseSkipsJoints::RunTest::__anon18d422bf0702(FRigLogicConfiguration& Cfg)
```

Лямбда AST · строки 1282–1284

```
1281 Захват лямбды — []
1283 Записывает в Cfg.LoadJoints значение false
```

<a id="sym-95032"></a>

## FAnimNode_RigLogic_Config_LoadBlendShapesFalseSkipsMorphs::RunTest

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 1319 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAnimNode_RigLogic_Config_LoadBlendShapesFalseSkipsMorphs,"RigLogic.RigLogicModule.AnimNode_RigLogic.Config.LoadBlendShapesFalseSkipsMorphs",GTestFlags)bool FAnimNode_RigLogic_Config_LoadBlendShapesFalseSkipsMorphs::RunTest(const FString &)
```

AST · строки 1319–1355

```
1321 Объявляет — using namespace UE::RigLogic::Tests;
1323 Объявляет — FAnimNodeFixture Fixture;
1324 Если (!Fixture.Setup(*this, /*bUseLegacyDNA=*/false))
1326   Возвращает false
1329 Если (!Fixture.DNA.IsValid())
1331   Вызывает AddError(TEXT("UDNA path required for this test"))
1332   Возвращает false
1335 Вызывает OverrideRigLogicConfig(Fixture.DNA.Get(), [](FRigLogicConfiguration& Cfg) { Cfg.LoadBlendShapes = false; })
1340 Объявляет — FAnimNode_RigLogic Node;
1341 Вызывает Fixture.InitializeAndCacheBones(Node)
1343 Объявляет — FPoseContext Output(Fixture.Proxy.Get());
1344 Вызывает SeedSentinelPose(Output)
1345 Вызывает SeedAllRawControlsZero(Output, Fixture)
1346 Вызывает SetRawControlCurve(Output, Fixture.RawControlNames[0], 1.0f)
1347 Вызывает Node.Evaluate_AnyThread(Output)
1349 Объявляет — const TMap<FName, float> Curves = SnapshotCurves(Output);
1350 Перебор — for (const FName& MorphName : Fixture.ExpectedMorphCurveNames)
1352   Вызывает TestFalse(*FString::Printf(TEXT("Morph curve %s should NOT be emitted with LoadBlendShapes=false"), *MorphName.ToString()), Curves.Contains(MorphName))
1354 Возвращает true
```

<a id="sym-95033"></a>

## FAnimNode_RigLogic_Config_LoadBlendShapesFalseSkipsMorphs::RunTest::__anon18d422bf0802

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 1336 · function

```
FAnimNode_RigLogic_Config_LoadBlendShapesFalseSkipsMorphs::RunTest::__anon18d422bf0802(FRigLogicConfiguration& Cfg)
```

Лямбда AST · строки 1336–1338

```
1335 Захват лямбды — []
1337 Записывает в Cfg.LoadBlendShapes значение false
```

<a id="sym-95034"></a>

## FAnimNode_RigLogic_Config_LoadAnimatedMapsFalseSkipsAnimMaps::RunTest

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 1358 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAnimNode_RigLogic_Config_LoadAnimatedMapsFalseSkipsAnimMaps,"RigLogic.RigLogicModule.AnimNode_RigLogic.Config.LoadAnimatedMapsFalseSkipsAnimMaps",GTestFlags)bool FAnimNode_RigLogic_Config_LoadAnimatedMapsFalseSkipsAnimMaps::RunTest(const FString &)
```

AST · строки 1358–1393

```
1360 Объявляет — using namespace UE::RigLogic::Tests;
1362 Объявляет — FAnimNodeFixture Fixture;
1363 Если (!Fixture.Setup(*this, /*bUseLegacyDNA=*/false))
1365   Возвращает false
1368 Если (!Fixture.DNA.IsValid())
1370   Вызывает AddError(TEXT("UDNA path required for this test"))
1371   Возвращает false
1374 Вызывает OverrideRigLogicConfig(Fixture.DNA.Get(), [](FRigLogicConfiguration& Cfg) { Cfg.LoadAnimatedMaps = false; })
1379 Объявляет — FAnimNode_RigLogic Node;
1380 Вызывает Fixture.InitializeAndCacheBones(Node)
1382 Объявляет — FPoseContext Output(Fixture.Proxy.Get());
1383 Вызывает SeedSentinelPose(Output)
1384 Вызывает SeedAllRawControlsZero(Output, Fixture)
1385 Вызывает Node.Evaluate_AnyThread(Output)
1387 Объявляет — const TMap<FName, float> Curves = SnapshotCurves(Output);
1388 Перебор — for (const FName& AnimMapName : Fixture.ExpectedAnimMapCurveNames)
1390   Вызывает TestFalse(*FString::Printf(TEXT("Animated-map curve %s should NOT be emitted with LoadAnimatedMaps=false"), *AnimMapName.ToString()), Curves.Contains(AnimMapName))
1392 Возвращает true
```

<a id="sym-95035"></a>

## FAnimNode_RigLogic_Config_LoadAnimatedMapsFalseSkipsAnimMaps::RunTest::__anon18d422bf0902

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 1375 · function

```
FAnimNode_RigLogic_Config_LoadAnimatedMapsFalseSkipsAnimMaps::RunTest::__anon18d422bf0902(FRigLogicConfiguration& Cfg)
```

Лямбда AST · строки 1375–1377

```
1374 Захват лямбды — []
1376 Записывает в Cfg.LoadAnimatedMaps значение false
```

<a id="sym-95036"></a>

## UE::RigLogic::Tests::EvaluateWithSingleControl

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 1422 · function

```
FRunSnapshot UE::RigLogic::Tests::EvaluateWithSingleControl(FAnimNodeFixture & Fixture,FAnimNode_RigLogic & Node,int32 ControlIndex,float Value)
```

AST · строки 1422–1441

```
1424 Объявляет — FPoseContext Output(Fixture.Proxy.Get());
1425 Вызывает SeedSentinelPose(Output)
1426 Вызывает SeedAllRawControlsZero(Output, Fixture)
1427 Если (ControlIndex != -1)
1429   Вызывает SetRawControlCurve(Output, Fixture.RawControlNames[ControlIndex], Value)
1431 Вызывает Node.Evaluate_AnyThread(Output)
1433 Объявляет — FRunSnapshot Snap;
1434 Вызывает Snap.BoneTransforms.Reserve(Output.Pose.GetNumBones())
1435 Перебор — for (FCompactPoseBoneIndex CompactIndex : Output.Pose.ForEachBoneIndex())
1437   Вызывает Snap.BoneTransforms.Add(Output.Pose[CompactIndex])
1439 Записывает в Snap.Curves значение SnapshotCurves(Output)
1440 Возвращает Snap
```

<a id="sym-95037"></a>

## UE::RigLogic::Tests::DerivedOutputsMatch

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 1448 · function

```
bool UE::RigLogic::Tests::DerivedOutputsMatch(FAutomationTestBase & Test,FAnimNodeFixture & Fixture,const FRunSnapshot & A,const FRunSnapshot & B,const TCHAR * Label)
```

AST · строки 1448–1497

```
1450 Объявляет — bool bOk = true;
1453 Если (A.BoneTransforms.Num() != B.BoneTransforms.Num())
1455   Вызывает Test.AddError(FString::Printf(TEXT("%s: bone count differs (%d vs %d)"), Label, A.BoneTransforms.Num(), B.BoneTransforms.Num()))
1456   Возвращает false
1458 Цикл — for (int32 i = 0; i < A.BoneTransforms.Num(); ++i)
1460   Если (!A.BoneTransforms[i].Equals(B.BoneTransforms[i], 1.e-3f))
1462     Вызывает Test.AddError(FString::Printf(TEXT("%s: bone %d transforms differ"), Label, i))
1463     Записывает в bOk значение false
1468 Объявляет — auto CompareDerivedCurve = [&](FName Name) { const float* PtrA = A.Curves.Find(Name); const float* PtrB = B.Curves.Find(Name); if (PtrA == nullptr && PtrB == nullptr) { return; } if (PtrA == nullptr || PtrB == nullptr) { Test.AddError(FString::Printf(TEXT("%s: derived curve %s presence differs"), Label, *Name.ToString())); bOk = false; return; } if (!FMath::IsNearlyEqual(*PtrA, *PtrB, 1.e-4f)) { Test.AddError(FString::Printf(TEXT("%s: derived curve %s differs (%f vs %f)"), Label, *Name.ToString(), *PtrA, *PtrB)); bOk = false; } };
1488 Перебор — for (const FName& Name : Fixture.ExpectedMorphCurveNames)
1490   Вызывает CompareDerivedCurve(Name)
1492 Перебор — for (const FName& Name : Fixture.ExpectedAnimMapCurveNames)
1494   Вызывает CompareDerivedCurve(Name)
1496 Возвращает bOk
```

<a id="sym-95038"></a>

## UE::RigLogic::Tests::DerivedOutputsMatch::__anon18d422bf0a02

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 1469 · function

```
UE::RigLogic::Tests::DerivedOutputsMatch::__anon18d422bf0a02(FName Name)
```

Лямбда AST · строки 1469–1487

```
1468 Захват лямбды — [&]
1470 Объявляет — const float* PtrA = A.Curves.Find(Name);
1471 Объявляет — const float* PtrB = B.Curves.Find(Name);
1472 Если (PtrA == nullptr && PtrB == nullptr)
1474   Завершает вызов без значения
1476 Если (PtrA == nullptr || PtrB == nullptr)
1478   Вызывает Test.AddError(FString::Printf(TEXT("%s: derived curve %s presence differs"), Label, *Name.ToString()))
1479   Записывает в bOk значение false
1480   Завершает вызов без значения
1482 Если (!FMath::IsNearlyEqual(*PtrA, *PtrB, 1.e-4f))
1484   Вызывает Test.AddError(FString::Printf(TEXT("%s: derived curve %s differs (%f vs %f)"), Label, *Name.ToString(), *PtrA, *PtrB))
1485   Записывает в bOk значение false
```

<a id="sym-95039"></a>

## FAnimNode_RigLogic_InputClamping_Uncached::RunTest

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 1501 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAnimNode_RigLogic_InputClamping_Uncached,"RigLogic.RigLogicModule.AnimNode_RigLogic.InputClamping.Uncached",GTestFlags)bool FAnimNode_RigLogic_InputClamping_Uncached::RunTest(const FString &)
```

AST · строки 1501–1523

```
1503 Объявляет — using namespace UE::RigLogic::Tests;
1505 Объявляет — FAnimNodeFixture Fixture;
1506 Если (!Fixture.Setup(*this, /*bUseLegacyDNA=*/false))
1508   Возвращает false
1511 Объявляет — FAnimNode_RigLogic Node;
1512 Записывает в Node.CacheAnimCurveNames значение false
1513 Вызывает Fixture.InitializeAndCacheBones(Node)
1515 Объявляет — FRunSnapshot OneOutput = EvaluateWithSingleControl(Fixture, Node, 1, 1.0f);
1516 Объявляет — FRunSnapshot OverOneOutput = EvaluateWithSingleControl(Fixture, Node, 1, 2.0f);
1517 Вызывает DerivedOutputsMatch(*this, Fixture, OneOutput, OverOneOutput, TEXT("Uncached: R.B=2.0 should match R.B=1.0"))
1519 Объявляет — FRunSnapshot ZeroOutput = EvaluateWithSingleControl(Fixture, Node, /*all zero=*/-1, 0.0f);
1520 Объявляет — FRunSnapshot NegativeOutput = EvaluateWithSingleControl(Fixture, Node, 1, -0.5f);
1521 Вызывает DerivedOutputsMatch(*this, Fixture, ZeroOutput, NegativeOutput, TEXT("Uncached: R.B=-0.5 should match R.B=0"))
1522 Возвращает true
```

<a id="sym-95040"></a>

## FAnimNode_RigLogic_InputClamping_Cached::RunTest

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 1526 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAnimNode_RigLogic_InputClamping_Cached,"RigLogic.RigLogicModule.AnimNode_RigLogic.InputClamping.Cached",GTestFlags)bool FAnimNode_RigLogic_InputClamping_Cached::RunTest(const FString &)
```

AST · строки 1526–1548

```
1528 Объявляет — using namespace UE::RigLogic::Tests;
1530 Объявляет — FAnimNodeFixture Fixture;
1531 Если (!Fixture.Setup(*this, /*bUseLegacyDNA=*/false))
1533   Возвращает false
1536 Объявляет — FAnimNode_RigLogic Node;
1537 Записывает в Node.CacheAnimCurveNames значение true
1538 Вызывает Fixture.InitializeAndCacheBones(Node)
1540 Объявляет — FRunSnapshot OneOutput = EvaluateWithSingleControl(Fixture, Node, 1, 1.0f);
1541 Объявляет — FRunSnapshot OverOneOutput = EvaluateWithSingleControl(Fixture, Node, 1, 2.0f);
1542 Вызывает DerivedOutputsMatch(*this, Fixture, OneOutput, OverOneOutput, TEXT("Cached: R.B=2.0 should match R.B=1.0"))
1544 Объявляет — FRunSnapshot ZeroOutput = EvaluateWithSingleControl(Fixture, Node, /*all zero=*/-1, 0.0f);
1545 Объявляет — FRunSnapshot NegativeOutput = EvaluateWithSingleControl(Fixture, Node, 1, -0.5f);
1546 Вызывает DerivedOutputsMatch(*this, Fixture, ZeroOutput, NegativeOutput, TEXT("Cached: R.B=-0.5 should match R.B=0"))
1547 Возвращает true
```

<a id="sym-95041"></a>

## FRigUnit_RigLogic::TestAccessor::GetData

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 35 · function

```
FRigUnit_RigLogic_Data & FRigUnit_RigLogic::TestAccessor::GetData(FRigUnit_RigLogic & Unit)
```

Границы Ctags · строки 35–38

```
37 Возвращает Unit.Data
```

<a id="sym-95042"></a>

## FRigUnit_RigLogic::TestAccessor::ResetInitFlag

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 40 · function

```
void FRigUnit_RigLogic::TestAccessor::ResetInitFlag(FRigUnit_RigLogic & Unit)
```

Выполняет присваивание Unit.bIsInitialized из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–43

```
42 Записывает в Unit.bIsInitialized значение false
```

<a id="sym-95043"></a>

## UE::RigLogic::Tests::RigUnit::GetTestDNAFilePath

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 48 · function

```
FString UE::RigLogic::Tests::RigUnit::GetTestDNAFilePath()
```

AST · строки 48–52

```
50 Объявляет — const FString PluginDir = FPaths::Combine(FPaths::EnginePluginsDir(), TEXT("Animation"), TEXT("RigLogic"));
51 Возвращает FPaths::Combine(PluginDir, TEXT("Content"), TEXT("Test"), TEXT("DNA"), TEXT("rl_unit_behavior_test.dna"))
```

<a id="sym-95044"></a>

## UE::RigLogic::Tests::RigUnit::BuildSkeletonForDNA

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 58 · function

```
USkeleton * UE::RigLogic::Tests::RigUnit::BuildSkeletonForDNA(const IDNAReader & DNAReader)
```

AST · строки 58–80

```
60 Объявляет — USkeleton* Skeleton = NewObject<USkeleton>(GetTransientPackage(), NAME_None, RF_Transient);
61 Вызывает check(Skeleton != nullptr)
62 Объявляет — FReferenceSkeletonModifier Modifier(Skeleton);
64 Объявляет — const uint16 JointCount = DNAReader.GetJointCount();
65 Цикл — for (uint16 JointIndex = 0; JointIndex < JointCount; ++JointIndex)
67   Объявляет — const FString JointName = DNAReader.GetJointName(JointIndex);
68   Объявляет — const uint16 ParentIndex = DNAReader.GetJointParentIndex(JointIndex);
70   Объявляет — int32 ParentBoneIndex = INDEX_NONE;
71   Если (ParentIndex != JointIndex)
73     Объявляет — const FString ParentName = DNAReader.GetJointName(ParentIndex);
74     Записывает в ParentBoneIndex значение Modifier.FindBoneIndex(FName(*ParentName))
76   Объявляет — const FMeshBoneInfo Info(FName(*JointName), JointName, ParentBoneIndex);
77   Вызывает Modifier.Add(Info, FTransform::Identity)
79 Возвращает Skeleton
```

<a id="sym-95045"></a>

## UE::RigLogic::Tests::RigUnit::BuildSkeletalMeshForDNA

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 87 · function

```
USkeletalMesh * UE::RigLogic::Tests::RigUnit::BuildSkeletalMeshForDNA(USkeleton * Skeleton,const IDNAReader & DNAReader)
```

AST · строки 87–118

```
89 Объявляет — USkeletalMesh* Mesh = NewObject<USkeletalMesh>(GetTransientPackage(), NAME_None, RF_Transient);
90 Вызывает check(Mesh != nullptr)
91 Вызывает Mesh->SetSkeleton(Skeleton)
92 Вызывает Mesh->SetRefSkeleton(Skeleton->GetReferenceSkeleton())
94 Объявляет — const uint16 LODCount = DNAReader.GetLODCount();
95 Объявляет — TSet<FName> RegisteredNames;
96 Объявляет — TArray<UMorphTarget*> MorphTargetList = Mesh->GetMorphTargets();
97 Цикл — for (uint16 LODIndex = 0; LODIndex < LODCount; ++LODIndex)
99   Объявляет — TArrayView<const uint16> Mappings = DNAReader.GetMeshBlendShapeChannelMappingIndicesForLOD(LODIndex);
100   Перебор — for (const uint16 MappingIndex : Mappings)
102     Объявляет — const FMeshBlendShapeChannelMapping Mapping = DNAReader.GetMeshBlendShapeChannelMapping(MappingIndex);
103     Объявляет — const FString MeshName = DNAReader.GetMeshName(Mapping.MeshIndex);
104     Объявляет — const FString BlendShapeName = DNAReader.GetBlendShapeChannelName(Mapping.BlendShapeChannelIndex);
105     Объявляет — const FName MorphTargetName(*(MeshName + TEXT("__") + BlendShapeName));
107     Если (!RegisteredNames.Contains(MorphTargetName))
109       Объявляет — UMorphTarget* MorphTarget = NewObject<UMorphTarget>(Mesh, MorphTargetName, RF_Transient);
110       Вызывает MorphTargetList.Add(MorphTarget)
111       Вызывает RegisteredNames.Add(MorphTargetName)
115 Вызывает Mesh->SetMorphTargets(MorphTargetList)
116 Вызывает Mesh->InitMorphTargets(/*bInKeepEmptyMorphTargets=*/true)
117 Возвращает Mesh
```

<a id="sym-95046"></a>

## UE::RigLogic::Tests::RigUnit::AttachDNAToMesh

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 120 · function

```
UDNA * UE::RigLogic::Tests::RigUnit::AttachDNAToMesh(USkeletalMesh * Mesh,const FString & DNAFilePath)
```

AST · строки 120–132

```
124 Объявляет — UDNA* DNA = ReadDNAAssetFromFile(DNAFilePath, Mesh);
125 Если (DNA)
127   Объявляет — UDNAAssetUserData* UserData = NewObject<UDNAAssetUserData>(Mesh, NAME_None, RF_Transient);
128   Записывает в UserData->DNAAsset значение DNA
129   Вызывает Mesh->AddAssetUserData(UserData)
131 Возвращает DNA
```

<a id="sym-95047"></a>

## UE::RigLogic::Tests::RigUnit::AttachLegacyDNAToMesh

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 134 · function

```
UDNAAsset * UE::RigLogic::Tests::RigUnit::AttachLegacyDNAToMesh(USkeletalMesh * Mesh,const FString & DNAFilePath)
```

AST · строки 134–142

```
136 Объявляет — UDNAAsset* DNAAsset = NewObject<UDNAAsset>(Mesh, NAME_None, RF_Transient);
137 Если (DNAAsset && DNAAsset->Init(DNAFilePath))
139   Вызывает Mesh->AddAssetUserData(Cast<UAssetUserData>(DNAAsset))
141 Возвращает DNAAsset
```

<a id="sym-95048"></a>

## UE::RigLogic::Tests::RigUnit::PopulateHierarchy

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 150 · function

```
void UE::RigLogic::Tests::RigUnit::PopulateHierarchy(URigHierarchy * Hierarchy,URigHierarchyController * Controller,const IDNAReader & DNAReader)
```

AST · строки 150–234

```
153 Объявляет — const uint16 JointCount = DNAReader.GetJointCount();
154 Объявляет — TArray<FRigElementKey> BoneKeys;
155 Вызывает BoneKeys.SetNum(JointCount)
156 Цикл — for (uint16 JointIndex = 0; JointIndex < JointCount; ++JointIndex)
158   Объявляет — const FString JointName = DNAReader.GetJointName(JointIndex);
159   Объявляет — const uint16 ParentIndex = DNAReader.GetJointParentIndex(JointIndex);
160   Объявляет — FRigElementKey ParentKey;
161   Если (ParentIndex != JointIndex)
163     Записывает в ParentKey значение BoneKeys[ParentIndex]
165   Записывает в BoneKeys[JointIndex] значение Controller->AddBone(FName(*JointName), ParentKey, FTransform::Identity, /*bTransformInGlobal=*/false)
170 Объявляет — const uint16 ControlCount = DNAReader.GetRawControlCount();
171 Цикл — for (uint16 ControlIndex = 0; ControlIndex < ControlCount; ++ControlIndex)
173   Объявляет — const FString ControlName = DNAReader.GetRawControlName(ControlIndex);
174   Объявляет — FString ObjectName, AttrName;
175   Объявляет — FName CurveName;
176   Если (ControlName.Split(TEXT("."), &ObjectName, &AttrName))
178     Записывает в CurveName значение FName(*(ObjectName + TEXT("_") + AttrName))
180   Иначе
182     Записывает в CurveName значение FName(*ControlName)
184   Вызывает Controller->AddCurve(CurveName, 0.f)
189 Объявляет — const uint16 LODCount = DNAReader.GetLODCount();
190 Объявляет — TSet<FName> Seen;
191 Цикл — for (uint16 LODIndex = 0; LODIndex < LODCount; ++LODIndex)
193   Объявляет — TArrayView<const uint16> Mappings = DNAReader.GetMeshBlendShapeChannelMappingIndicesForLOD(LODIndex);
194   Перебор — for (const uint16 MappingIndex : Mappings)
196     Объявляет — const FMeshBlendShapeChannelMapping Mapping = DNAReader.GetMeshBlendShapeChannelMapping(MappingIndex);
197     Объявляет — const FString MeshName = DNAReader.GetMeshName(Mapping.MeshIndex);
198     Объявляет — const FString BlendShapeName = DNAReader.GetBlendShapeChannelName(Mapping.BlendShapeChannelIndex);
199     Объявляет — const FName CurveName(*(MeshName + TEXT("__") + BlendShapeName));
200     Объявляет — bool bSeen = false;
201     Вызывает Seen.Add(CurveName, &bSeen)
202     Если (!bSeen)
204       Вызывает Controller->AddCurve(CurveName, 0.f)
212 Объявляет — const uint16 LODCount = DNAReader.GetLODCount();
213 Объявляет — TSet<FName> Seen;
214 Цикл — for (uint16 LODIndex = 0; LODIndex < LODCount; ++LODIndex)
216   Объявляет — TArrayView<const uint16> AnimMapIndicesForLOD = DNAReader.GetAnimatedMapIndicesForLOD(LODIndex);
217   Перебор — for (const uint16 AnimMapIndex : AnimMapIndicesForLOD)
219     Объявляет — const FString AnimMapName = DNAReader.GetAnimatedMapName(AnimMapIndex);
220     Объявляет — FString ObjectName, AttrName;
221     Если (AnimMapName.Split(TEXT("."), &ObjectName, &AttrName))
223       Объявляет — const FName CurveName(*(ObjectName + TEXT("_") + AttrName));
224       Объявляет — bool bSeen = false;
225       Вызывает Seen.Add(CurveName, &bSeen)
226       Если (!bSeen)
228         Вызывает Controller->AddCurve(CurveName, 0.f)
```

<a id="sym-95049"></a>

## UE::RigLogic::Tests::RigUnit::GetSentinelTransform

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 244 · function

```
FTransform UE::RigLogic::Tests::RigUnit::GetSentinelTransform()
```

AST · строки 244–250

```
246 Возвращает FTransform( FQuat(0.4f, 0.3f, 0.2f, 0.1f).GetNormalized(), FVector(1234.5f, -987.65f, 4242.0f), FVector(2.5f, 3.5f, 4.5f))
```

<a id="sym-95050"></a>

## UE::RigLogic::Tests::RigUnit::FRigUnitFixture::FRigUnitFixture

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 272 · function

```
UE::RigLogic::Tests::RigUnit::FRigUnitFixture::FRigUnitFixture()
```

AST · строки 272–274

```
272 Инициализирует — : MemMark(FMemStack::Get())
273 Пустое тело функции.
```

<a id="sym-95051"></a>

## UE::RigLogic::Tests::RigUnit::FRigUnitFixture::Setup

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 279 · function

```
bool UE::RigLogic::Tests::RigUnit::FRigUnitFixture::Setup(FAutomationTestBase & Test,bool bUseLegacyDNA)
```

AST · строки 279–333

```
281 Объявляет — const FString DNAFilePath = GetTestDNAFilePath();
282 Если (!FPaths::FileExists(DNAFilePath))
284   Вызывает Test.AddError(FString::Printf(TEXT("Test DNA not found at %s"), *DNAFilePath))
285   Возвращает false
288 Записывает в DNAReader значение LoadDNAFromFile(DNAFilePath)
289 Если (!DNAReader.IsValid())
291   Вызывает Test.AddError(FString::Printf(TEXT("LoadDNAFromFile returned an invalid reader for %s"), *DNAFilePath))
292   Возвращает false
295 Вызывает Skeleton.Reset(BuildSkeletonForDNA(*DNAReader))
296 Вызывает Mesh.Reset(BuildSkeletalMeshForDNA(Skeleton.Get(), *DNAReader))
298 Если (bUseLegacyDNA)
300   Если (AttachLegacyDNAToMesh(Mesh.Get(), DNAFilePath) == nullptr)
302     Вызывает Test.AddError(FString::Printf(TEXT("Failed to attach legacy UDNAAsset to mesh from %s"), *DNAFilePath))
303     Возвращает false
306 Иначе
308   Вызывает DNA.Reset(AttachDNAToMesh(Mesh.Get(), DNAFilePath))
309   Если (!DNA.IsValid())
311     Вызывает Test.AddError(FString::Printf(TEXT("Failed to attach UDNA to mesh from %s"), *DNAFilePath))
312     Возвращает false
320 Вызывает Component.Reset(NewObject<USkeletalMeshComponent>(GetTransientPackage(), NAME_None, RF_Transient))
321 Вызывает Component->SetSkinnedAssetAndUpdate(Mesh.Get())
323 Вызывает Hierarchy.Reset(NewObject<URigHierarchy>(GetTransientPackage(), NAME_None, RF_Transient))
324 Объявляет — URigHierarchyController* Controller = Hierarchy->GetController(true);
325 Вызывает PopulateHierarchy(Hierarchy.Get(), Controller, *DNAReader)
327 Записывает в ExecuteContext.Hierarchy значение Hierarchy.Get()
329 Вызывает CacheBoneKeys()
330 Вызывает CacheRawControlNames()
331 Вызывает CacheExpectedCurveNames()
332 Возвращает true
```

<a id="sym-95052"></a>

## UE::RigLogic::Tests::RigUnit::FRigUnitFixture::Run

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 338 · function

```
void UE::RigLogic::Tests::RigUnit::FRigUnitFixture::Run(FRigUnit_RigLogic & Unit)
```

AST · строки 338–342

```
340 Записывает в FRigUnit_RigLogic::TestAccessor::GetData(Unit).SkelMeshComponent значение Component.Get()
341 Вызывает Unit.Execute(ExecuteContext)
```

<a id="sym-95053"></a>

## UE::RigLogic::Tests::RigUnit::FRigUnitFixture::SeedSentinelHierarchy

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 344 · function

```
void UE::RigLogic::Tests::RigUnit::FRigUnitFixture::SeedSentinelHierarchy()
```

AST · строки 344–351

```
346 Объявляет — const FTransform Sentinel = GetSentinelTransform();
347 Перебор — for (const FRigElementKey& BoneKey : BoneKeys)
349   Вызывает Hierarchy->SetLocalTransform(BoneKey, Sentinel)
```

<a id="sym-95054"></a>

## UE::RigLogic::Tests::RigUnit::FRigUnitFixture::CacheBoneKeys

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 353 · function

```
void UE::RigLogic::Tests::RigUnit::FRigUnitFixture::CacheBoneKeys()
```

AST · строки 353–363

```
355 Вызывает BoneKeys.Reset()
356 Объявляет — const uint16 JointCount = DNAReader->GetJointCount();
357 Вызывает BoneKeys.Reserve(JointCount)
358 Цикл — for (uint16 JointIndex = 0; JointIndex < JointCount; ++JointIndex)
360   Объявляет — const FString JointName = DNAReader->GetJointName(JointIndex);
361   Вызывает BoneKeys.Add(FRigElementKey(FName(*JointName), ERigElementType::Bone))
```

<a id="sym-95055"></a>

## UE::RigLogic::Tests::RigUnit::FRigUnitFixture::CacheRawControlNames

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 365 · function

```
void UE::RigLogic::Tests::RigUnit::FRigUnitFixture::CacheRawControlNames()
```

AST · строки 365–382

```
367 Вызывает RawControlNames.Reset()
368 Объявляет — const uint16 ControlCount = DNAReader->GetRawControlCount();
369 Цикл — for (uint16 ControlIndex = 0; ControlIndex < ControlCount; ++ControlIndex)
371   Объявляет — const FString ControlName = DNAReader->GetRawControlName(ControlIndex);
372   Объявляет — FString ObjectName, AttrName;
373   Если (ControlName.Split(TEXT("."), &ObjectName, &AttrName))
375     Вызывает RawControlNames.Add(FName(*(ObjectName + TEXT("_") + AttrName)))
377   Иначе
379     Вызывает RawControlNames.Add(FName(*ControlName))
```

<a id="sym-95056"></a>

## UE::RigLogic::Tests::RigUnit::FRigUnitFixture::CacheExpectedCurveNames

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 384 · function

```
void UE::RigLogic::Tests::RigUnit::FRigUnitFixture::CacheExpectedCurveNames()
```

AST · строки 384–425

```
386 Вызывает ExpectedMorphCurveNames.Reset()
387 Вызывает ExpectedAnimMapCurveNames.Reset()
388 Объявляет — TSet<FName> SeenMorphs;
389 Объявляет — TSet<FName> SeenAnimMaps;
390 Объявляет — const uint16 LODCount = DNAReader->GetLODCount();
391 Цикл — for (uint16 LODIndex = 0; LODIndex < LODCount; ++LODIndex)
393   Объявляет — TArrayView<const uint16> Mappings = DNAReader->GetMeshBlendShapeChannelMappingIndicesForLOD(LODIndex);
394   Перебор — for (const uint16 MappingIndex : Mappings)
396     Объявляет — const FMeshBlendShapeChannelMapping Mapping = DNAReader->GetMeshBlendShapeChannelMapping(MappingIndex);
397     Объявляет — const FString MeshName = DNAReader->GetMeshName(Mapping.MeshIndex);
398     Объявляет — const FString BlendShapeName = DNAReader->GetBlendShapeChannelName(Mapping.BlendShapeChannelIndex);
399     Объявляет — const FName CurveName(*(MeshName + TEXT("__") + BlendShapeName));
400     Объявляет — bool bSeen = false;
401     Вызывает SeenMorphs.Add(CurveName, &bSeen)
402     Если (!bSeen)
404       Вызывает ExpectedMorphCurveNames.Add(CurveName)
408   Объявляет — TArrayView<const uint16> AnimMapIndices = DNAReader->GetAnimatedMapIndicesForLOD(LODIndex);
409   Перебор — for (const uint16 AnimMapIndex : AnimMapIndices)
411     Объявляет — const FString AnimMapName = DNAReader->GetAnimatedMapName(AnimMapIndex);
412     Объявляет — FString ObjectName, AttrName;
413     Если (AnimMapName.Split(TEXT("."), &ObjectName, &AttrName))
415       Объявляет — const FName CurveName(*(ObjectName + TEXT("_") + AttrName));
416       Объявляет — bool bSeen = false;
417       Вызывает SeenAnimMaps.Add(CurveName, &bSeen)
418       Если (!bSeen)
420         Вызывает ExpectedAnimMapCurveNames.Add(CurveName)
```

<a id="sym-95057"></a>

## UE::RigLogic::Tests::RigUnit::FRigUnitFixture::CollectMovedJoints

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 429 · function

```
TArray<uint16> UE::RigLogic::Tests::RigUnit::FRigUnitFixture::CollectMovedJoints(float Tolerance=KINDA_SMALL_NUMBER) const
```

AST · строки 429–442

```
431 Объявляет — TArray<uint16> Moved;
432 Объявляет — const FTransform Sentinel = GetSentinelTransform();
433 Цикл — for (uint16 JointIndex = 0; JointIndex < static_cast<uint16>(BoneKeys.Num()); ++JointIndex)
435   Объявляет — const FTransform T = Hierarchy->GetLocalTransform(BoneKeys[JointIndex]);
436   Если (!T.Equals(Sentinel, Tolerance))
438     Вызывает Moved.Add(JointIndex)
441 Возвращает Moved
```

<a id="sym-95058"></a>

## UE::RigLogic::Tests::RigUnit::SeedAllRawControlsZero

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 447 · function

```
void UE::RigLogic::Tests::RigUnit::SeedAllRawControlsZero(URigHierarchy * Hierarchy,const FRigUnitFixture & Fixture)
```

AST · строки 447–454

```
449 Перебор — for (const FName& ControlName : Fixture.RawControlNames)
451   Объявляет — const FRigElementKey Key(ControlName, ERigElementType::Curve);
452   Вызывает Hierarchy->SetCurveValue(Key, 0.f)
```

<a id="sym-95059"></a>

## UE::RigLogic::Tests::RigUnit::SetRawControlCurve

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 456 · function

```
void UE::RigLogic::Tests::RigUnit::SetRawControlCurve(URigHierarchy * Hierarchy,FName CurveName,float Value)
```

AST · строки 456–460

```
458 Объявляет — const FRigElementKey Key(CurveName, ERigElementType::Curve);
459 Вызывает Hierarchy->SetCurveValue(Key, Value)
```

<a id="sym-95060"></a>

## UE::RigLogic::Tests::RigUnit::SnapshotCurves

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 463 · function

```
TMap<FName,float> UE::RigLogic::Tests::RigUnit::SnapshotCurves(URigHierarchy * Hierarchy)
```

AST · строки 463–472

```
465 Объявляет — TMap<FName, float> Out;
466 Вызывает Hierarchy->ForEach<FRigCurveElement>([&Out](FRigCurveElement* Curve) -> bool { Out.Add(Curve->GetFName(), Curve->Get()); return true; })
471 Возвращает Out
```

<a id="sym-95061"></a>

## UE::RigLogic::Tests::RigUnit::SnapshotCurves::__anon0f9eadb60102

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 467 · function

```
bool UE::RigLogic::Tests::RigUnit::SnapshotCurves::__anon0f9eadb60102(FRigCurveElement* Curve)
```

Лямбда AST · строки 467–470

```
466 Захват лямбды — [&Out]
468 Вызывает Out.Add(Curve->GetFName(), Curve->Get())
469 Возвращает true
```

<a id="sym-95062"></a>

## UE::RigLogic::Tests::RigUnit::GetBoneLocal

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 474 · function

```
FTransform UE::RigLogic::Tests::RigUnit::GetBoneLocal(URigHierarchy * Hierarchy,const FRigUnitFixture & Fixture,uint16 DNAJointIndex)
```

AST · строки 474–481

```
476 Если (!Fixture.BoneKeys.IsValidIndex(DNAJointIndex))
478   Возвращает FTransform::Identity
480 Возвращает Hierarchy->GetLocalTransform(Fixture.BoneKeys[DNAJointIndex])
```

<a id="sym-95063"></a>

## UE::RigLogic::Tests::RigUnit::AssertJoint

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 493 · function

```
void UE::RigLogic::Tests::RigUnit::AssertJoint(FAutomationTestBase & Test,URigHierarchy * Hierarchy,const FRigUnitFixture & Fixture,const FExpectedJoint & Expected,const TCHAR * ScenarioTag,float Tolerance=1.e-3f)
```

AST · строки 493–517

```
495 Если (!Fixture.BoneKeys.IsValidIndex(Expected.JointIndex))
497   Вызывает Test.AddError(FString::Printf(TEXT("%s J%u: out-of-range JointIndex"), ScenarioTag, Expected.JointIndex))
498   Завершает вызов без значения
500 Объявляет — const FTransform Posed = Hierarchy->GetLocalTransform(Fixture.BoneKeys[Expected.JointIndex]);
501 Объявляет — const FVector T = Posed.GetTranslation();
502 Объявляет — const FQuat R = Posed.GetRotation();
503 Объявляет — const float QuatLength = static_cast<float>(R.Size());
504 Вызывает Test.TestEqual(*FString::Printf(TEXT("%s J%u rotation must be a unit quaternion"), ScenarioTag, Expected.JointIndex), QuatLength, 1.0f, 1.e-3f)
505 Объявляет — const FVector S = Posed.GetScale3D();
507 Вызывает Test.TestEqual(*FString::Printf(TEXT("%s J%u TX"), ScenarioTag, Expected.JointIndex), static_cast<float>(T.X), static_cast<float>(Expected.Translation.X), Tolerance)
508 Вызывает Test.TestEqual(*FString::Printf(TEXT("%s J%u TY"), ScenarioTag, Expected.JointIndex), static_cast<float>(T.Y), static_cast<float>(Expected.Translation.Y), Tolerance)
509 Вызывает Test.TestEqual(*FString::Printf(TEXT("%s J%u TZ"), ScenarioTag, Expected.JointIndex), static_cast<float>(T.Z), static_cast<float>(Expected.Translation.Z), Tolerance)
510 Вызывает Test.TestEqual(*FString::Printf(TEXT("%s J%u RX"), ScenarioTag, Expected.JointIndex), static_cast<float>(R.X), static_cast<float>(Expected.Rotation.X), Tolerance)
511 Вызывает Test.TestEqual(*FString::Printf(TEXT("%s J%u RY"), ScenarioTag, Expected.JointIndex), static_cast<float>(R.Y), static_cast<float>(Expected.Rotation.Y), Tolerance)
512 Вызывает Test.TestEqual(*FString::Printf(TEXT("%s J%u RZ"), ScenarioTag, Expected.JointIndex), static_cast<float>(R.Z), static_cast<float>(Expected.Rotation.Z), Tolerance)
513 Вызывает Test.TestEqual(*FString::Printf(TEXT("%s J%u RW"), ScenarioTag, Expected.JointIndex), static_cast<float>(R.W), static_cast<float>(Expected.Rotation.W), Tolerance)
514 Вызывает Test.TestEqual(*FString::Printf(TEXT("%s J%u SX"), ScenarioTag, Expected.JointIndex), static_cast<float>(S.X), static_cast<float>(Expected.Scale.X), Tolerance)
515 Вызывает Test.TestEqual(*FString::Printf(TEXT("%s J%u SY"), ScenarioTag, Expected.JointIndex), static_cast<float>(S.Y), static_cast<float>(Expected.Scale.Y), Tolerance)
516 Вызывает Test.TestEqual(*FString::Printf(TEXT("%s J%u SZ"), ScenarioTag, Expected.JointIndex), static_cast<float>(S.Z), static_cast<float>(Expected.Scale.Z), Tolerance)
```

<a id="sym-95064"></a>

## UE::RigLogic::Tests::RigUnit::EvaluateWithSingleControl

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 526 · function

```
FRunSnapshot UE::RigLogic::Tests::RigUnit::EvaluateWithSingleControl(FAutomationTestBase & Test,int32 ControlIndex,float Value)
```

AST · строки 526–551

```
528 Объявляет — FRunSnapshot Out;
529 Объявляет — FRigUnitFixture Fixture;
530 Если (!Fixture.Setup(Test, /*bUseLegacyDNA=*/false))
532   Возвращает Out
535 Объявляет — URigHierarchy* H = Fixture.Hierarchy.Get();
536 Вызывает SeedAllRawControlsZero(H, Fixture)
537 Если (ControlIndex != -1)
539   Вызывает SetRawControlCurve(H, Fixture.RawControlNames[ControlIndex], Value)
541 Объявляет — FRigUnit_RigLogic Unit;
542 Вызывает Fixture.SeedSentinelHierarchy()
543 Вызывает Fixture.Run(Unit)
544 Вызывает Out.BoneTransforms.Reserve(Fixture.BoneKeys.Num())
545 Перебор — for (const FRigElementKey& Key : Fixture.BoneKeys)
547   Вызывает Out.BoneTransforms.Add(H->GetLocalTransform(Key))
549 Записывает в Out.Curves значение SnapshotCurves(H)
550 Возвращает Out
```

<a id="sym-95065"></a>

## UE::RigLogic::Tests::RigUnit::DerivedOutputsMatch

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 557 · function

```
bool UE::RigLogic::Tests::RigUnit::DerivedOutputsMatch(FAutomationTestBase & Test,const FRigUnitFixture & Fixture,const FRunSnapshot & A,const FRunSnapshot & B,const TCHAR * Label)
```

AST · строки 557–609

```
559 Объявляет — bool bOk = true;
562 Если (A.BoneTransforms.Num() != B.BoneTransforms.Num())
564   Вызывает Test.AddError(FString::Printf(TEXT("%s: bone count differs (%d vs %d)"), Label, A.BoneTransforms.Num(), B.BoneTransforms.Num()))
565   Возвращает false
567 Цикл — for (int32 i = 0; i < A.BoneTransforms.Num(); ++i)
569   Если (!A.BoneTransforms[i].Equals(B.BoneTransforms[i], 1.e-3f))
571     Вызывает Test.AddError(FString::Printf(TEXT("%s: bone %d transforms differ"), Label, i))
572     Записывает в bOk значение false
578 Объявляет — auto CompareDerivedCurve = [&](FName Name) { const float* PtrA = A.Curves.Find(Name); const float* PtrB = B.Curves.Find(Name); if (PtrA == nullptr && PtrB == nullptr) { return; } if (PtrA == nullptr || PtrB == nullptr) { Test.AddError(FString::Printf(TEXT("%s: derived curve %s presence differs"), Label, *Name.ToString())); bOk = false; return; } if (!FMath::IsNearlyEqual(*PtrA, *PtrB, 1.e-4f)) { Test.AddError(FString::Printf(TEXT("%s: derived curve %s differs (%f vs %f)"), Label, *Name.ToString(), *PtrA, *PtrB)); bOk = false; } };
600 Перебор — for (const FName& Name : Fixture.ExpectedMorphCurveNames)
602   Вызывает CompareDerivedCurve(Name)
604 Перебор — for (const FName& Name : Fixture.ExpectedAnimMapCurveNames)
606   Вызывает CompareDerivedCurve(Name)
608 Возвращает bOk
```

<a id="sym-95066"></a>

## UE::RigLogic::Tests::RigUnit::DerivedOutputsMatch::__anon0f9eadb60202

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 579 · function

```
UE::RigLogic::Tests::RigUnit::DerivedOutputsMatch::__anon0f9eadb60202(FName Name)
```

Лямбда AST · строки 579–599

```
578 Захват лямбды — [&]
580 Объявляет — const float* PtrA = A.Curves.Find(Name);
581 Объявляет — const float* PtrB = B.Curves.Find(Name);
582 Если (PtrA == nullptr && PtrB == nullptr)
584   Завершает вызов без значения
587 Если (PtrA == nullptr || PtrB == nullptr)
589   Вызывает Test.AddError(FString::Printf(TEXT("%s: derived curve %s presence differs"), Label, *Name.ToString()))
590   Записывает в bOk значение false
591   Завершает вызов без значения
594 Если (!FMath::IsNearlyEqual(*PtrA, *PtrB, 1.e-4f))
596   Вызывает Test.AddError(FString::Printf(TEXT("%s: derived curve %s differs (%f vs %f)"), Label, *Name.ToString(), *PtrA, *PtrB))
597   Записывает в bOk значение false
```

<a id="sym-95067"></a>

## UE::RigLogic::Tests::RigUnit::RunCacheBonesResolutionTest

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 628 · function

```
void UE::RigLogic::Tests::RigUnit::RunCacheBonesResolutionTest(FAutomationTestBase & Test,bool bUseLegacyDNA)
```

AST · строки 628–650

```
630 Объявляет — FRigUnitFixture Fixture;
631 Если (!Fixture.Setup(Test, bUseLegacyDNA))
633   Завершает вызов без значения
636 Объявляет — FRigUnit_RigLogic Unit;
637 Вызывает Fixture.SeedSentinelHierarchy()
638 Вызывает Fixture.Run(Unit)
642 Вызывает Test.TestFalse(TEXT("Some DNA joints should be written by Execute"), Fixture.CollectMovedJoints().IsEmpty())
645 Объявляет — const TMap<FName, float> Curves = SnapshotCurves(Fixture.Hierarchy.Get());
646 Перебор — for (const FName& Expected : Fixture.ExpectedMorphCurveNames)
648   Вызывает Test.TestTrue(*FString::Printf(TEXT("Morph curve missing: %s"), *Expected.ToString()), Curves.Contains(Expected))
```

<a id="sym-95068"></a>

## FRigUnit_RigLogic_CacheBones_ResolvesDNAFromAssetUserData::RunTest

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 654 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRigUnit_RigLogic_CacheBones_ResolvesDNAFromAssetUserData,"RigLogic.RigLogicModule.RigUnit_RigLogic.CacheBones.ResolvesDNAFromAssetUserData",GRigUnitTestFlags)bool FRigUnit_RigLogic_CacheBones_ResolvesDNAFromAssetUserData::RunTest(const FString &)
```

AST · строки 654–658

```
656 Вызывает UE::RigLogic::Tests::RigUnit::RunCacheBonesResolutionTest(*this, /*bUseLegacyDNA=*/false)
657 Возвращает true
```

<a id="sym-95069"></a>

## FRigUnit_RigLogic_CacheBones_ResolvesDNAFromLegacyAssetUserData::RunTest

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 661 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRigUnit_RigLogic_CacheBones_ResolvesDNAFromLegacyAssetUserData,"RigLogic.RigLogicModule.RigUnit_RigLogic.CacheBones.ResolvesDNAFromLegacyAssetUserData",GRigUnitTestFlags)bool FRigUnit_RigLogic_CacheBones_ResolvesDNAFromLegacyAssetUserData::RunTest(const FString &)
```

AST · строки 661–665

```
663 Вызывает UE::RigLogic::Tests::RigUnit::RunCacheBonesResolutionTest(*this, /*bUseLegacyDNA=*/true)
664 Возвращает true
```

<a id="sym-95070"></a>

## FRigUnit_RigLogic_Evaluate_WritesNoNaN::RunTest

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 672 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRigUnit_RigLogic_Evaluate_WritesNoNaN,"RigLogic.RigLogicModule.RigUnit_RigLogic.Evaluate.WritesNoNaN",GRigUnitTestFlags)bool FRigUnit_RigLogic_Evaluate_WritesNoNaN::RunTest(const FString &)
```

AST · строки 672–713

```
674 Объявляет — using namespace UE::RigLogic::Tests::RigUnit;
676 Объявляет — FRigUnitFixture Fixture;
677 Если (!Fixture.Setup(*this, /*bUseLegacyDNA=*/false))
679   Возвращает false
682 Объявляет — URigHierarchy* H = Fixture.Hierarchy.Get();
683 Вызывает SeedAllRawControlsZero(H, Fixture)
684 Перебор — for (const FName& ControlName : Fixture.RawControlNames)
686   Вызывает SetRawControlCurve(H, ControlName, 1.0e6f)
688 Объявляет — FRigUnit_RigLogic Unit;
689 Вызывает Fixture.SeedSentinelHierarchy()
690 Вызывает Fixture.Run(Unit)
692 Объявляет — bool bAnyNaN = false;
693 Вызывает H->ForEach<FRigCurveElement>([&bAnyNaN](FRigCurveElement* Curve) -> bool { if (FMath::IsNaN(Curve->Get())) { bAnyNaN = true; } return true; })
701 Вызывает TestFalse(TEXT("No output curve should be NaN"), bAnyNaN)
703 Вызывает H->ForEach<FRigBoneElement>([&bAnyNaN, H](FRigBoneElement* Bone) -> bool { if (H->GetLocalTransform(Bone->GetIndex()).ContainsNaN()) { bAnyNaN = true; } return true; })
711 Вызывает TestFalse(TEXT("No bone transform should contain NaN"), bAnyNaN)
712 Возвращает true
```

<a id="sym-95071"></a>

## FRigUnit_RigLogic_Evaluate_WritesNoNaN::RunTest::__anon0f9eadb60402

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 694 · function

```
bool FRigUnit_RigLogic_Evaluate_WritesNoNaN::RunTest::__anon0f9eadb60402(FRigCurveElement* Curve)
```

Лямбда AST · строки 694–700

```
693 Захват лямбды — [&bAnyNaN]
695 Если (FMath::IsNaN(Curve->Get()))
697   Записывает в bAnyNaN значение true
699 Возвращает true
```

<a id="sym-95072"></a>

## FRigUnit_RigLogic_Evaluate_WritesNoNaN::RunTest::__anon0f9eadb60502

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 704 · function

```
bool FRigUnit_RigLogic_Evaluate_WritesNoNaN::RunTest::__anon0f9eadb60502(FRigBoneElement* Bone)
```

Лямбда AST · строки 704–710

```
703 Захват лямбды — [&bAnyNaN, H]
705 Если (H->GetLocalTransform(Bone->GetIndex()).ContainsNaN())
707   Записывает в bAnyNaN значение true
709 Возвращает true
```

<a id="sym-95073"></a>

## FRigUnit_RigLogic_Fixtures_AnimMapCurvesAtZero::RunTest

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 773 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRigUnit_RigLogic_Fixtures_AnimMapCurvesAtZero,"RigLogic.RigLogicModule.RigUnit_RigLogic.Fixtures.AnimMapCurvesAtZero",GRigUnitTestFlags)bool FRigUnit_RigLogic_Fixtures_AnimMapCurvesAtZero::RunTest(const FString &)
```

AST · строки 773–801

```
775 Объявляет — using namespace UE::RigLogic::Tests::RigUnit;
777 Объявляет — FRigUnitFixture Fixture;
778 Если (!Fixture.Setup(*this, /*bUseLegacyDNA=*/false))
780   Возвращает false
783 Объявляет — URigHierarchy* H = Fixture.Hierarchy.Get();
784 Вызывает SeedAllRawControlsZero(H, Fixture)
785 Объявляет — FRigUnit_RigLogic Unit;
786 Вызывает Fixture.SeedSentinelHierarchy()
787 Вызывает Fixture.Run(Unit)
789 Объявляет — const TMap<FName, float> Curves = SnapshotCurves(H);
790 Перебор — for (const TPair<const TCHAR*, float>& E : Fixtures::ExpectedAnimMapCurvesAtZero)
792   Объявляет — const float* Actual = Curves.Find(FName(E.Key));
793   Если (Actual == nullptr)
795     Вызывает AddError(FString::Printf(TEXT("Animated-map curve missing: %s"), E.Key))
796     Переходит к следующей итерации — continue;
798   Вызывает TestEqual(*FString::Printf(TEXT("Anim-map curve %s at zero input"), E.Key), *Actual, E.Value, 1.e-4f)
800 Возвращает true
```

<a id="sym-95074"></a>

## FRigUnit_RigLogic_Fixtures_BlendShapeCurvesAtZero::RunTest

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 804 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRigUnit_RigLogic_Fixtures_BlendShapeCurvesAtZero,"RigLogic.RigLogicModule.RigUnit_RigLogic.Fixtures.BlendShapeCurvesAtZero",GRigUnitTestFlags)bool FRigUnit_RigLogic_Fixtures_BlendShapeCurvesAtZero::RunTest(const FString &)
```

AST · строки 804–836

```
806 Объявляет — using namespace UE::RigLogic::Tests::RigUnit;
812 Объявляет — FRigUnitFixture Fixture;
813 Если (!Fixture.Setup(*this, /*bUseLegacyDNA=*/false))
815   Возвращает false
818 Объявляет — URigHierarchy* H = Fixture.Hierarchy.Get();
819 Вызывает SeedAllRawControlsZero(H, Fixture)
820 Объявляет — FRigUnit_RigLogic Unit;
821 Вызывает Fixture.SeedSentinelHierarchy()
822 Вызывает Fixture.Run(Unit)
824 Объявляет — const TMap<FName, float> Curves = SnapshotCurves(H);
825 Перебор — for (const FName& Name : Fixture.ExpectedMorphCurveNames)
827   Объявляет — const float* Actual = Curves.Find(Name);
828   Если (Actual == nullptr)
830     Вызывает AddError(FString::Printf(TEXT("Morph curve missing: %s"), *Name.ToString()))
831     Переходит к следующей итерации — continue;
833   Вызывает TestEqual(*FString::Printf(TEXT("Morph curve %s should be zero at zero input"), *Name.ToString()), *Actual, 0.f, 1.e-4f)
835 Возвращает true
```

<a id="sym-95075"></a>

## FRigUnit_RigLogic_Fixtures_JointsAtZero::RunTest

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 839 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRigUnit_RigLogic_Fixtures_JointsAtZero,"RigLogic.RigLogicModule.RigUnit_RigLogic.Fixtures.JointsAtZero",GRigUnitTestFlags)bool FRigUnit_RigLogic_Fixtures_JointsAtZero::RunTest(const FString &)
```

AST · строки 839–869

```
841 Объявляет — using namespace UE::RigLogic::Tests::RigUnit;
852 Объявляет — FRigUnitFixture Fixture;
853 Если (!Fixture.Setup(*this, /*bUseLegacyDNA=*/false))
855   Возвращает false
858 Объявляет — URigHierarchy* H = Fixture.Hierarchy.Get();
859 Вызывает SeedAllRawControlsZero(H, Fixture)
860 Объявляет — FRigUnit_RigLogic Unit;
861 Вызывает Fixture.SeedSentinelHierarchy()
862 Вызывает Fixture.Run(Unit)
864 Перебор — for (const FExpectedJoint& Expected : Fixtures::ExpectedJointsAtZero)
866   Вызывает AssertJoint(*this, H, Fixture, Expected, TEXT("Zero"))
868 Возвращает true
```

<a id="sym-95076"></a>

## FRigUnit_RigLogic_Fixtures_SingleControlAtRB1::RunTest

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 955 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRigUnit_RigLogic_Fixtures_SingleControlAtRB1,"RigLogic.RigLogicModule.RigUnit_RigLogic.Fixtures.SingleControlAtRB1",GRigUnitTestFlags)bool FRigUnit_RigLogic_Fixtures_SingleControlAtRB1::RunTest(const FString &)
```

AST · строки 955–1003

```
957 Объявляет — using namespace UE::RigLogic::Tests::RigUnit;
963 Объявляет — FRigUnitFixture Fixture;
964 Если (!Fixture.Setup(*this, /*bUseLegacyDNA=*/false))
966   Возвращает false
969 Объявляет — URigHierarchy* H = Fixture.Hierarchy.Get();
970 Вызывает SeedAllRawControlsZero(H, Fixture)
971 Вызывает SetRawControlCurve(H, Fixture.RawControlNames[1], 1.0f)
972 Объявляет — FRigUnit_RigLogic Unit;
973 Вызывает Fixture.SeedSentinelHierarchy()
974 Вызывает Fixture.Run(Unit)
976 Перебор — for (const FExpectedJoint& Expected : Fixtures::ExpectedJointsAtRB1)
978   Вызывает AssertJoint(*this, H, Fixture, Expected, TEXT("RB1"))
981 Объявляет — const TMap<FName, float> Curves = SnapshotCurves(H);
982 Перебор — for (const TPair<const TCHAR*, float>& E : Fixtures::ExpectedMorphCurves_RB1)
984   Объявляет — const float* Actual = Curves.Find(FName(E.Key));
985   Если (Actual == nullptr)
987     Вызывает AddError(FString::Printf(TEXT("Morph curve missing: %s"), E.Key))
988     Переходит к следующей итерации — continue;
990   Вызывает TestEqual(*FString::Printf(TEXT("Morph curve %s value at R.B=1"), E.Key), *Actual, E.Value, 1.e-4f)
992 Перебор — for (const TPair<const TCHAR*, float>& E : Fixtures::ExpectedAnimMapCurves_RB1)
994   Объявляет — const float* Actual = Curves.Find(FName(E.Key));
995   Если (Actual == nullptr)
997     Вызывает AddError(FString::Printf(TEXT("Animated-map curve missing: %s"), E.Key))
998     Переходит к следующей итерации — continue;
1000   Вызывает TestEqual(*FString::Printf(TEXT("Animated-map curve %s value at R.B=1"), E.Key), *Actual, E.Value, 1.e-4f)
1002 Возвращает true
```

<a id="sym-95077"></a>

## FRigUnit_RigLogic_Fixtures_RawControlScalesLinearly::RunTest

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 1006 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRigUnit_RigLogic_Fixtures_RawControlScalesLinearly,"RigLogic.RigLogicModule.RigUnit_RigLogic.Fixtures.RawControlScalesLinearly",GRigUnitTestFlags)bool FRigUnit_RigLogic_Fixtures_RawControlScalesLinearly::RunTest(const FString &)
```

AST · строки 1006–1053

```
1008 Объявляет — using namespace UE::RigLogic::Tests::RigUnit;
1013 Объявляет — FTransform J0_Full;
1014 Объявляет — FTransform J0_Half;
1016 Объявляет — FRigUnitFixture Fixture;
1017 Если (!Fixture.Setup(*this, /*bUseLegacyDNA=*/false))
1019   Возвращает false
1021 Объявляет — URigHierarchy* H = Fixture.Hierarchy.Get();
1022 Вызывает SeedAllRawControlsZero(H, Fixture)
1023 Вызывает SetRawControlCurve(H, Fixture.RawControlNames[1], 1.0f)
1024 Объявляет — FRigUnit_RigLogic Unit;
1025 Вызывает Fixture.SeedSentinelHierarchy()
1026 Вызывает Fixture.Run(Unit)
1027 Записывает в J0_Full значение GetBoneLocal(H, Fixture, 0)
1030 Объявляет — FRigUnitFixture Fixture;
1031 Если (!Fixture.Setup(*this, /*bUseLegacyDNA=*/false))
1033   Возвращает false
1035 Объявляет — URigHierarchy* H = Fixture.Hierarchy.Get();
1036 Вызывает SeedAllRawControlsZero(H, Fixture)
1037 Вызывает SetRawControlCurve(H, Fixture.RawControlNames[1], 0.5f)
1038 Объявляет — FRigUnit_RigLogic Unit;
1039 Вызывает Fixture.SeedSentinelHierarchy()
1040 Вызывает Fixture.Run(Unit)
1041 Записывает в J0_Half значение GetBoneLocal(H, Fixture, 0)
1044 Объявляет — const FVector NeutralTUE(-1.f, -1.f, 1.f);
1045 Объявляет — const FVector FullDelta = J0_Full.GetTranslation() - NeutralTUE;
1046 Объявляет — const FVector HalfDelta = J0_Half.GetTranslation() - NeutralTUE;
1047 Вызывает TestEqual(TEXT("Joint 0 dTx scales linearly"), static_cast<float>(HalfDelta.X) * 2.0f, static_cast<float>(FullDelta.X), 1.e-3f)
1048 Вызывает TestEqual(TEXT("Joint 0 dTy scales linearly"), static_cast<float>(HalfDelta.Y) * 2.0f, static_cast<float>(FullDelta.Y), 1.e-3f)
1049 Вызывает TestEqual(TEXT("Joint 0 dTz scales linearly"), static_cast<float>(HalfDelta.Z) * 2.0f, static_cast<float>(FullDelta.Z), 1.e-3f)
1051 Вызывает TestEqual(TEXT("Joint 0 dTz at R.B=1 equals expected value 0.05f"), static_cast<float>(FullDelta.Z), 0.05f, 1.e-3f)
1052 Возвращает true
```

<a id="sym-95078"></a>

## FRigUnit_RigLogic_Fixtures_MultiControlPSDActivation::RunTest

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 1164 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRigUnit_RigLogic_Fixtures_MultiControlPSDActivation,"RigLogic.RigLogicModule.RigUnit_RigLogic.Fixtures.MultiControlPSDActivation",GRigUnitTestFlags)bool FRigUnit_RigLogic_Fixtures_MultiControlPSDActivation::RunTest(const FString &)
```

AST · строки 1164–1212

```
1166 Объявляет — using namespace UE::RigLogic::Tests::RigUnit;
1168 Объявляет — FRigUnitFixture Fixture;
1169 Если (!Fixture.Setup(*this, /*bUseLegacyDNA=*/false))
1171   Возвращает false
1174 Объявляет — URigHierarchy* H = Fixture.Hierarchy.Get();
1175 Вызывает SeedAllRawControlsZero(H, Fixture)
1176 Вызывает SetRawControlCurve(H, Fixture.RawControlNames[0], 1.0f)
1177 Вызывает SetRawControlCurve(H, Fixture.RawControlNames[3], 1.0f)
1178 Вызывает SetRawControlCurve(H, Fixture.RawControlNames[6], 1.0f)
1179 Объявляет — FRigUnit_RigLogic Unit;
1180 Вызывает Fixture.SeedSentinelHierarchy()
1181 Вызывает Fixture.Run(Unit)
1184 Перебор — for (const FExpectedJoint& Expected : Fixtures::ExpectedJointsAtRABDG1)
1186   Вызывает AssertJoint(*this, H, Fixture, Expected, TEXT("RABDG1"))
1190 Объявляет — const TMap<FName, float> Curves = SnapshotCurves(H);
1191 Перебор — for (const TPair<const TCHAR*, float>& E : Fixtures::ExpectedMorphCurves_RABDG1)
1193   Объявляет — const float* Actual = Curves.Find(FName(E.Key));
1194   Если (Actual == nullptr)
1196     Вызывает AddError(FString::Printf(TEXT("Morph curve missing: %s"), E.Key))
1197     Переходит к следующей итерации — continue;
1199   Вызывает TestEqual(*FString::Printf(TEXT("Morph curve %s at RABDG1"), E.Key), *Actual, E.Value, 1.e-4f)
1201 Перебор — for (const TPair<const TCHAR*, float>& E : Fixtures::ExpectedAnimMapCurves_RABDG1)
1203   Объявляет — const float* Actual = Curves.Find(FName(E.Key));
1204   Если (Actual == nullptr)
1206     Вызывает AddError(FString::Printf(TEXT("Animated-map curve missing: %s"), E.Key))
1207     Переходит к следующей итерации — continue;
1209   Вызывает TestEqual(*FString::Printf(TEXT("Animated-map curve %s at RABDG1"), E.Key), *Actual, E.Value, 1.e-4f)
1211 Возвращает true
```

<a id="sym-95079"></a>

## FRigUnit_RigLogic_Fixtures_ConditionalAtNonZeroInput::RunTest

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 1227 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRigUnit_RigLogic_Fixtures_ConditionalAtNonZeroInput,"RigLogic.RigLogicModule.RigUnit_RigLogic.Fixtures.ConditionalAtNonZeroInput",GRigUnitTestFlags)bool FRigUnit_RigLogic_Fixtures_ConditionalAtNonZeroInput::RunTest(const FString &)
```

AST · строки 1227–1253

```
1229 Объявляет — using namespace UE::RigLogic::Tests::RigUnit;
1231 Объявляет — FRigUnitFixture Fixture;
1232 Если (!Fixture.Setup(*this, /*bUseLegacyDNA=*/false))
1234   Возвращает false
1237 Объявляет — URigHierarchy* H = Fixture.Hierarchy.Get();
1238 Вызывает SeedAllRawControlsZero(H, Fixture)
1239 Вызывает SetRawControlCurve(H, Fixture.RawControlNames[1], 0.5f)
1240 Объявляет — FRigUnit_RigLogic Unit;
1241 Вызывает Fixture.SeedSentinelHierarchy()
1242 Вызывает Fixture.Run(Unit)
1244 Объявляет — const TMap<FName, float> Curves = SnapshotCurves(H);
1245 Объявляет — const float* AB = Curves.Find(FName(TEXT("A_B")));
1246 Если (AB == nullptr)
1248   Вызывает AddError(TEXT("A_B animated-map curve missing"))
1249   Возвращает false
1251 Вызывает TestEqual(TEXT("A_B at R.B=0.5 hits conditional in active region (slope*0.5 + cut = 0.95)"), *AB, 0.95f, 1.e-4f)
1252 Возвращает true
```

<a id="sym-95080"></a>

## UE::RigLogic::Tests::RigUnit::OverrideRigLogicConfig

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 1269 · function

```
void UE::RigLogic::Tests::RigUnit::OverrideRigLogicConfig(UDNA * DNA,TFunctionRef<void (FRigLogicConfiguration &)> Mutator)
```

AST · строки 1269–1275

```
1271 Вызывает Mutator(DNA->RigLogicConfiguration)
1272 Объявляет — FProperty* Prop = FindFProperty<FProperty>(UDNA::StaticClass(), GET_MEMBER_NAME_CHECKED(UDNA, RigLogicConfiguration));
1273 Объявляет — FPropertyChangedEvent Event(Prop, EPropertyChangeType::ValueSet);
1274 Вызывает DNA->PostEditChangeProperty(Event)
```

<a id="sym-95081"></a>

## FRigUnit_RigLogic_Config_LoadJointsFalseSkipsJoints::RunTest

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 1279 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRigUnit_RigLogic_Config_LoadJointsFalseSkipsJoints,"RigLogic.RigLogicModule.RigUnit_RigLogic.Config.LoadJointsFalseSkipsJoints",GRigUnitTestFlags)bool FRigUnit_RigLogic_Config_LoadJointsFalseSkipsJoints::RunTest(const FString &)
```

AST · строки 1279–1316

```
1281 Объявляет — using namespace UE::RigLogic::Tests::RigUnit;
1283 Объявляет — FRigUnitFixture Fixture;
1284 Если (!Fixture.Setup(*this, /*bUseLegacyDNA=*/false))
1286   Возвращает false
1289 Если (!Fixture.DNA.IsValid())
1291   Вызывает AddError(TEXT("UDNA path required for this test"))
1292   Возвращает false
1295 Вызывает OverrideRigLogicConfig(Fixture.DNA.Get(), [](FRigLogicConfiguration& Cfg) { Cfg.LoadJoints = false; })
1300 Объявляет — URigHierarchy* H = Fixture.Hierarchy.Get();
1301 Вызывает SeedAllRawControlsZero(H, Fixture)
1302 Вызывает SetRawControlCurve(H, Fixture.RawControlNames[0], 1.0f)
1303 Объявляет — FRigUnit_RigLogic Unit;
1304 Вызывает Fixture.SeedSentinelHierarchy()
1305 Вызывает Fixture.Run(Unit)
1309 Объявляет — const TArray<uint16> Moved = Fixture.CollectMovedJoints();
1310 Вызывает TestTrue(*FString::Printf(TEXT("LoadJoints=false but %d joints were written"), Moved.Num()), Moved.IsEmpty())
1313 Объявляет — const TMap<FName, float> Curves = SnapshotCurves(H);
1314 Вызывает TestTrue(TEXT("Morph curves should still be emitted with LoadJoints=false"), Curves.Contains(FName(TEXT("MA__BA"))))
1315 Возвращает true
```

<a id="sym-95082"></a>

## FRigUnit_RigLogic_Config_LoadJointsFalseSkipsJoints::RunTest::__anon0f9eadb60602

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 1296 · function

```
FRigUnit_RigLogic_Config_LoadJointsFalseSkipsJoints::RunTest::__anon0f9eadb60602(FRigLogicConfiguration& Cfg)
```

Лямбда AST · строки 1296–1298

```
1295 Захват лямбды — []
1297 Записывает в Cfg.LoadJoints значение false
```

<a id="sym-95083"></a>

## FRigUnit_RigLogic_Config_LoadBlendShapesFalseSkipsMorphs::RunTest

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 1319 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRigUnit_RigLogic_Config_LoadBlendShapesFalseSkipsMorphs,"RigLogic.RigLogicModule.RigUnit_RigLogic.Config.LoadBlendShapesFalseSkipsMorphs",GRigUnitTestFlags)bool FRigUnit_RigLogic_Config_LoadBlendShapesFalseSkipsMorphs::RunTest(const FString &)
```

AST · строки 1319–1354

```
1321 Объявляет — using namespace UE::RigLogic::Tests::RigUnit;
1323 Объявляет — FRigUnitFixture Fixture;
1324 Если (!Fixture.Setup(*this, /*bUseLegacyDNA=*/false))
1326   Возвращает false
1329 Если (!Fixture.DNA.IsValid())
1331   Вызывает AddError(TEXT("UDNA path required for this test"))
1332   Возвращает false
1335 Вызывает OverrideRigLogicConfig(Fixture.DNA.Get(), [](FRigLogicConfiguration& Cfg) { Cfg.LoadBlendShapes = false; })
1340 Объявляет — URigHierarchy* H = Fixture.Hierarchy.Get();
1341 Вызывает SeedAllRawControlsZero(H, Fixture)
1342 Вызывает SetRawControlCurve(H, Fixture.RawControlNames[0], 1.0f)
1343 Объявляет — FRigUnit_RigLogic Unit;
1344 Вызывает Fixture.SeedSentinelHierarchy()
1345 Вызывает Fixture.Run(Unit)
1347 Объявляет — const TMap<FName, float> Curves = SnapshotCurves(H);
1348 Перебор — for (const FName& MorphName : Fixture.ExpectedMorphCurveNames)
1350   Объявляет — const float* V = Curves.Find(MorphName);
1351   Вызывает TestTrue(*FString::Printf(TEXT("Morph curve %s should NOT be emitted with LoadBlendShapes=false"), *MorphName.ToString()), V == nullptr || FMath::IsNearlyZero(*V, 1.e-4f))
1353 Возвращает true
```

<a id="sym-95084"></a>

## FRigUnit_RigLogic_Config_LoadBlendShapesFalseSkipsMorphs::RunTest::__anon0f9eadb60702

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 1336 · function

```
FRigUnit_RigLogic_Config_LoadBlendShapesFalseSkipsMorphs::RunTest::__anon0f9eadb60702(FRigLogicConfiguration& Cfg)
```

Лямбда AST · строки 1336–1338

```
1335 Захват лямбды — []
1337 Записывает в Cfg.LoadBlendShapes значение false
```

<a id="sym-95085"></a>

## FRigUnit_RigLogic_Config_LoadAnimatedMapsFalseSkipsAnimMaps::RunTest

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 1357 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRigUnit_RigLogic_Config_LoadAnimatedMapsFalseSkipsAnimMaps,"RigLogic.RigLogicModule.RigUnit_RigLogic.Config.LoadAnimatedMapsFalseSkipsAnimMaps",GRigUnitTestFlags)bool FRigUnit_RigLogic_Config_LoadAnimatedMapsFalseSkipsAnimMaps::RunTest(const FString &)
```

AST · строки 1357–1391

```
1359 Объявляет — using namespace UE::RigLogic::Tests::RigUnit;
1361 Объявляет — FRigUnitFixture Fixture;
1362 Если (!Fixture.Setup(*this, /*bUseLegacyDNA=*/false))
1364   Возвращает false
1367 Если (!Fixture.DNA.IsValid())
1369   Вызывает AddError(TEXT("UDNA path required for this test"))
1370   Возвращает false
1373 Вызывает OverrideRigLogicConfig(Fixture.DNA.Get(), [](FRigLogicConfiguration& Cfg) { Cfg.LoadAnimatedMaps = false; })
1378 Объявляет — URigHierarchy* H = Fixture.Hierarchy.Get();
1379 Вызывает SeedAllRawControlsZero(H, Fixture)
1380 Объявляет — FRigUnit_RigLogic Unit;
1381 Вызывает Fixture.SeedSentinelHierarchy()
1382 Вызывает Fixture.Run(Unit)
1384 Объявляет — const TMap<FName, float> Curves = SnapshotCurves(H);
1385 Перебор — for (const FName& MapName : Fixture.ExpectedAnimMapCurveNames)
1387   Объявляет — const float* V = Curves.Find(MapName);
1388   Вызывает TestTrue(*FString::Printf(TEXT("Animated-map curve %s should NOT be emitted with LoadAnimatedMaps=false"), *MapName.ToString()), V == nullptr || FMath::IsNearlyZero(*V, 1.e-4f))
1390 Возвращает true
```

<a id="sym-95086"></a>

## FRigUnit_RigLogic_Config_LoadAnimatedMapsFalseSkipsAnimMaps::RunTest::__anon0f9eadb60802

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 1374 · function

```
FRigUnit_RigLogic_Config_LoadAnimatedMapsFalseSkipsAnimMaps::RunTest::__anon0f9eadb60802(FRigLogicConfiguration& Cfg)
```

Лямбда AST · строки 1374–1376

```
1373 Захват лямбды — []
1375 Записывает в Cfg.LoadAnimatedMaps значение false
```

<a id="sym-95087"></a>

## FRigUnit_RigLogic_InputClamping::RunTest

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/RigUnit_RigLogic_Test.cpp, строка 1405 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRigUnit_RigLogic_InputClamping,"RigLogic.RigLogicModule.RigUnit_RigLogic.InputClamping",GRigUnitTestFlags)bool FRigUnit_RigLogic_InputClamping::RunTest(const FString &)
```

AST · строки 1405–1426

```
1407 Объявляет — using namespace UE::RigLogic::Tests::RigUnit;
1412 Объявляет — FRigUnitFixture RefFixture;
1413 Если (!RefFixture.Setup(*this, /*bUseLegacyDNA=*/false))
1415   Возвращает false
1418 Объявляет — const FRunSnapshot OneOutput = EvaluateWithSingleControl(*this, 1, 1.0f);
1419 Объявляет — const FRunSnapshot OverOneOutput = EvaluateWithSingleControl(*this, 1, 2.0f);
1420 Вызывает DerivedOutputsMatch(*this, RefFixture, OneOutput, OverOneOutput, TEXT("R.B=2.0 should match R.B=1.0"))
1422 Объявляет — const FRunSnapshot ZeroOutput = EvaluateWithSingleControl(*this, /*all zero=*/-1, 0.0f);
1423 Объявляет — const FRunSnapshot NegativeOutput = EvaluateWithSingleControl(*this, 1, -0.5f);
1424 Вызывает DerivedOutputsMatch(*this, RefFixture, ZeroOutput, NegativeOutput, TEXT("R.B=-0.5 should match R.B=0"))
1425 Возвращает true
```

<a id="sym-95088"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/AnimNode_RigLogic.h, строка 16 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRigLogicAnimNode,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-95089"></a>

## FAnimNode_RigLogic::GENERATED_USTRUCT_BODY

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/AnimNode_RigLogic.h, строка 25 · prototype

```
FAnimNode_RigLogic::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-95090"></a>

## FAnimNode_RigLogic::~FAnimNode_RigLogic

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/AnimNode_RigLogic.h, строка 28 · prototype

```
UE_API FAnimNode_RigLogic::~FAnimNode_RigLogic()
```

[Разбор связанной реализации](symbols-0095.md#sym-94332)

<a id="sym-95091"></a>

## FAnimNode_RigLogic::Initialize_AnyThread

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/AnimNode_RigLogic.h, строка 30 · prototype

```
UE_API void FAnimNode_RigLogic::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-0095.md#sym-94333)

<a id="sym-95092"></a>

## FAnimNode_RigLogic::CacheBones_AnyThread

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/AnimNode_RigLogic.h, строка 31 · prototype

```
UE_API void FAnimNode_RigLogic::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-0095.md#sym-94339)

<a id="sym-95093"></a>

## FAnimNode_RigLogic::Update_AnyThread

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/AnimNode_RigLogic.h, строка 32 · prototype

```
UE_API void FAnimNode_RigLogic::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0095.md#sym-94340)

<a id="sym-95094"></a>

## FAnimNode_RigLogic::Evaluate_AnyThread

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/AnimNode_RigLogic.h, строка 33 · prototype

```
UE_API void FAnimNode_RigLogic::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-0095.md#sym-94341)

<a id="sym-95095"></a>

## FAnimNode_RigLogic::GatherDebugData

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/AnimNode_RigLogic.h, строка 34 · prototype

```
UE_API void FAnimNode_RigLogic::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-0095.md#sym-94342)

<a id="sym-95096"></a>

## FAnimNode_RigLogic::GetLODThreshold

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/AnimNode_RigLogic.h, строка 35 · function

```
int32 FAnimNode_RigLogic::GetLODThreshold() const
```

AST · строки 35–35

```
35 Возвращает LODThreshold
```

<a id="sym-95097"></a>

## FAnimNode_RigLogic::CacheVariableJointAttributes

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/AnimNode_RigLogic.h, строка 54 · prototype

```
UE_API void FAnimNode_RigLogic::CacheVariableJointAttributes(const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-0095.md#sym-94334)

<a id="sym-95098"></a>

## FAnimNode_RigLogic::CacheDriverJoints

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/AnimNode_RigLogic.h, строка 55 · prototype

```
UE_API void FAnimNode_RigLogic::CacheDriverJoints(const FBoneContainer & RequiredBones)
```

[Разбор связанной реализации](symbols-0095.md#sym-94335)

<a id="sym-95099"></a>

## FAnimNode_RigLogic::CachePoseCurvesToRigLogicControlsMap

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/AnimNode_RigLogic.h, строка 56 · prototype

```
UE_API void FAnimNode_RigLogic::CachePoseCurvesToRigLogicControlsMap(const FPoseContext & InputContext,const FCachedIndexedCurve & IndexedCurves,TArray<int32> & Indices)
```

[Разбор связанной реализации](symbols-0095.md#sym-94336)

<a id="sym-95100"></a>

## FAnimNode_RigLogic::UpdateRawControls

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/AnimNode_RigLogic.h, строка 57 · prototype

```
UE_API void FAnimNode_RigLogic::UpdateRawControls(const FPoseContext & InputContext)
```

[Разбор связанной реализации](symbols-0095.md#sym-94343)

<a id="sym-95101"></a>

## FAnimNode_RigLogic::UpdateRawControlsCached

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/AnimNode_RigLogic.h, строка 58 · prototype

```
UE_API void FAnimNode_RigLogic::UpdateRawControlsCached(const FPoseContext & InputContext)
```

[Разбор связанной реализации](symbols-0095.md#sym-94345)

<a id="sym-95102"></a>

## FAnimNode_RigLogic::UpdateSparseDriverJointDrivenControlCurves

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/AnimNode_RigLogic.h, строка 59 · prototype

```
UE_API void FAnimNode_RigLogic::UpdateSparseDriverJointDrivenControlCurves(const FPoseContext & InputContext)
```

[Разбор связанной реализации](symbols-0095.md#sym-94347)

<a id="sym-95103"></a>

## FAnimNode_RigLogic::UpdateDenseDriverJointDrivenControlCurves

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/AnimNode_RigLogic.h, строка 60 · prototype

```
UE_API void FAnimNode_RigLogic::UpdateDenseDriverJointDrivenControlCurves(const FPoseContext & InputContext)
```

[Разбор связанной реализации](symbols-0095.md#sym-94348)

<a id="sym-95104"></a>

## FAnimNode_RigLogic::UpdateMLMaskCurves

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/AnimNode_RigLogic.h, строка 61 · prototype

```
UE_API void FAnimNode_RigLogic::UpdateMLMaskCurves(const FPoseContext & InputContext)
```

[Разбор связанной реализации](symbols-0095.md#sym-94349)

<a id="sym-95105"></a>

## FAnimNode_RigLogic::UpdateMLMaskCurvesCached

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/AnimNode_RigLogic.h, строка 62 · prototype

```
UE_API void FAnimNode_RigLogic::UpdateMLMaskCurvesCached(const FPoseContext & InputContext)
```

[Разбор связанной реализации](symbols-0095.md#sym-94351)

<a id="sym-95106"></a>

## FAnimNode_RigLogic::UpdateControlCurves

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/AnimNode_RigLogic.h, строка 63 · prototype

```
UE_API void FAnimNode_RigLogic::UpdateControlCurves(const FPoseContext & InputContext)
```

[Разбор связанной реализации](symbols-0095.md#sym-94353)

<a id="sym-95107"></a>

## FAnimNode_RigLogic::CalculateRigLogic

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/AnimNode_RigLogic.h, строка 64 · prototype

```
UE_API void FAnimNode_RigLogic::CalculateRigLogic()
```

[Разбор связанной реализации](symbols-0095.md#sym-94354)

<a id="sym-95108"></a>

## FAnimNode_RigLogic::UpdateJoints

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/AnimNode_RigLogic.h, строка 65 · prototype

```
UE_API void FAnimNode_RigLogic::UpdateJoints(FPoseContext & OutputContext)
```

[Разбор связанной реализации](symbols-0095.md#sym-94355)

<a id="sym-95109"></a>

## FAnimNode_RigLogic::UpdateBlendShapeCurves

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/AnimNode_RigLogic.h, строка 66 · prototype

```
UE_API void FAnimNode_RigLogic::UpdateBlendShapeCurves(FPoseContext & OutputContext)
```

[Разбор связанной реализации](symbols-0095.md#sym-94356)

<a id="sym-95110"></a>

## FAnimNode_RigLogic::UpdateAnimMapCurves

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/AnimNode_RigLogic.h, строка 67 · prototype

```
UE_API void FAnimNode_RigLogic::UpdateAnimMapCurves(FPoseContext & OutputContext)
```

[Разбор связанной реализации](symbols-0095.md#sym-94358)

<a id="sym-95111"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNA.h, строка 22 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDNA,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-95112"></a>

## UDNA::UDNA

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNA.h, строка 47 · prototype

```
UE_API UDNA::UDNA()
```

[Разбор связанной реализации](symbols-0095.md#sym-94366)

<a id="sym-95113"></a>

## UDNA::~UDNA

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNA.h, строка 48 · prototype

```
UE_API UDNA::~UDNA()
```

[Разбор связанной реализации](symbols-0095.md#sym-94367)

<a id="sym-95114"></a>

## UDNA::GetDNAReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNA.h, строка 55 · prototype

```
UE_API TSharedPtr<IDNAReader> UDNA::GetDNAReader()
```

[Разбор связанной реализации](symbols-0095.md#sym-94368)

<a id="sym-95115"></a>

## UDNA::PostEditChangeProperty

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNA.h, строка 84 · prototype

```
UE_API void UDNA::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0095.md#sym-94383)

<a id="sym-95116"></a>

## UDNA::Init

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNA.h, строка 88 · prototype

```
UE_API bool UDNA::Init(const FString & Filename)
```

[Разбор связанной реализации](symbols-0095.md#sym-94378)

<a id="sym-95117"></a>

## UDNA::Init

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNA.h, строка 89 · prototype

```
UE_API bool UDNA::Init(const FString & Filename,const FDNAConfig & InDNAConfig)
```

[Разбор связанной реализации](symbols-0095.md#sym-94379)

<a id="sym-95118"></a>

## UDNA::Serialize

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNA.h, строка 90 · prototype

```
UE_API void UDNA::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0095.md#sym-94380)

<a id="sym-95119"></a>

## UDNA::PreSave

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNA.h, строка 91 · prototype

```
UE_API void UDNA::PreSave(FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-0095.md#sym-94381)

<a id="sym-95120"></a>

## UDNA::PostLoad

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNA.h, строка 92 · prototype

```
UE_API void UDNA::PostLoad()
```

[Разбор связанной реализации](symbols-0095.md#sym-94382)

<a id="sym-95121"></a>

## UDNA::SetDNAReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNA.h, строка 103 · prototype

```
UE_API void UDNA::SetDNAReader(TSharedPtr<IDNAReader> SourceDNAReader,EDNACopyPolicy CopyPolicy=EDNACopyPolicy::Copy,ERigLogicInitPolicy InitPolicy=ERigLogicInitPolicy::Initialize)
```

[Разбор связанной реализации](symbols-0095.md#sym-94369)

Комментарий исходника

```
Alias or Copy DNA Reader and optionally reinitialize RigLogic with the new DNA data.

Pass EDNACopyPolicy::Alias to prevent creation of a deep-copy of the given DNA and
instead just take the given shared pointer as-is.

Pass ERigLogicInitPolicy::Defer when this call is immediately followed by another
operation that rebuilds the runtime context (e.g. RestoreLegacyUEMHCCompatibility)
to avoid constructing an FRigLogic that will be thrown away.
```

<a id="sym-95122"></a>

## UDNA::InitializeForRuntimeFrom

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNA.h, строка 119 · prototype

```
UE_API void UDNA::InitializeForRuntimeFrom(UDNA * Other)
```

[Разбор связанной реализации](symbols-0095.md#sym-94370)

Комментарий исходника

```
Initialize this object for use at runtime from another instance that has already been
initialized. 

Overwrites all member variables. Only data needed for runtime evaluation will be copied.

Performs a shallow copy, so the runtime data is shared between the two instances and the
memory cost of the copied UDNA is very low.

Note that the reference to the shared runtime data will be dropped if the source DNA is
modified, so the two instances are effectively independent and can safely be modified or
deleted without affecting the other.
```

<a id="sym-95123"></a>

## UDNA::GetRigRuntimeContext

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNA.h, строка 120 · prototype

```
UE_API TSharedPtr<FSharedRigRuntimeContext> UDNA::GetRigRuntimeContext()
```

[Разбор связанной реализации](symbols-0095.md#sym-94373)

<a id="sym-95124"></a>

## UDNA::GetDNAIndexMapping

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNA.h, строка 121 · prototype

```
UE_API TSharedPtr<FDNAIndexMapping> UDNA::GetDNAIndexMapping(const USkeleton * Skeleton,const USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-0095.md#sym-94374)

<a id="sym-95125"></a>

## UDNA::RestoreLegacyUEMHCCompatibility

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNA.h, строка 127 · prototype

```
UE_API void UDNA::RestoreLegacyUEMHCCompatibility()
```

[Разбор связанной реализации](symbols-0095.md#sym-94375)

Комментарий исходника

```
Fallback for users who have not updated to the new conversion workflow.
Converts DNA reader data back to its original source space (Maya coordinate space)
and provides RigLogic with the same transformed data as in the legacy pipeline.
```

<a id="sym-95126"></a>

## UDNA::InvalidateRigRuntimeContext

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNA.h, строка 133 · prototype

```
void UDNA::InvalidateRigRuntimeContext()
```

[Разбор связанной реализации](symbols-0095.md#sym-94371)

<a id="sym-95127"></a>

## UDNA::InitializeRigRuntimeContext

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNA.h, строка 134 · prototype

```
void UDNA::InitializeRigRuntimeContext(TSharedPtr<IDNAReader> ReaderForRigLogic)
```

[Разбор связанной реализации](symbols-0095.md#sym-94372)

<a id="sym-95128"></a>

## UDNA::FSkeletalMeshSkeletonToDNAIndexMappingKey::operator ==

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNA.h, строка 142 · function

```
bool UDNA::FSkeletalMeshSkeletonToDNAIndexMappingKey::operator ==(const FSkeletalMeshSkeletonToDNAIndexMappingKey & Other) const
```

AST · строки 142–145

```
144 Возвращает (SkeletalMesh == Other.SkeletalMesh) && (Skeleton == Other.Skeleton)
```

<a id="sym-95129"></a>

## UDNA::FSkeletalMeshSkeletonToDNAIndexMappingKey::operator !=

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNA.h, строка 146 · function

```
bool UDNA::FSkeletalMeshSkeletonToDNAIndexMappingKey::operator !=(const FSkeletalMeshSkeletonToDNAIndexMappingKey & Other) const
```

AST · строки 146–149

```
148 Возвращает !(*this == Other)
```

<a id="sym-95130"></a>

## UDNA::GetTypeHash

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNA.h, строка 150 · function

```
uint32 UDNA::GetTypeHash(const FSkeletalMeshSkeletonToDNAIndexMappingKey & Instance)
```

AST · строки 150–153

```
152 Возвращает HashCombine(GetTypeHash(Instance.SkeletalMesh), GetTypeHash(Instance.Skeleton))
```

<a id="sym-95131"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAAsset.h, строка 21 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDNAAsset,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-95132"></a>

## UDNAAsset::UDNAAsset

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAAsset.h, строка 46 · prototype

```
UE_API UDNAAsset::UDNAAsset()
```

[Разбор связанной реализации](symbols-0095.md#sym-94386)

<a id="sym-95133"></a>

## UDNAAsset::~UDNAAsset

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAAsset.h, строка 47 · prototype

```
UE_API UDNAAsset::~UDNAAsset()
```

[Разбор связанной реализации](symbols-0095.md#sym-94387)

<a id="sym-95134"></a>

## UDNAAsset::GetBehaviorReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAAsset.h, строка 55 · prototype

```
UE_API TSharedPtr<IDNAReader> UDNAAsset::GetBehaviorReader()
```

[Разбор связанной реализации](symbols-0095.md#sym-94389)

<a id="sym-95135"></a>

## UDNAAsset::GetGeometryReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAAsset.h, строка 59 · prototype

```
UE_API TSharedPtr<IDNAReader> UDNAAsset::GetGeometryReader()
```

[Разбор связанной реализации](symbols-0095.md#sym-94390)

<a id="sym-95136"></a>

## UDNAAsset::GetDNAReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAAsset.h, строка 62 · prototype

```
UE_API TSharedPtr<IDNAReader> UDNAAsset::GetDNAReader()
```

[Разбор связанной реализации](symbols-0095.md#sym-94391)

<a id="sym-95137"></a>

## UDNAAsset::PostEditChangeProperty

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAAsset.h, строка 86 · prototype

```
UE_API void UDNAAsset::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0095.md#sym-94405)

<a id="sym-95138"></a>

## UDNAAsset::Init

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAAsset.h, строка 89 · prototype

```
UE_API bool UDNAAsset::Init(const FString & Filename)
```

[Разбор связанной реализации](symbols-0095.md#sym-94403)

<a id="sym-95139"></a>

## UDNAAsset::Serialize

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAAsset.h, строка 90 · prototype

```
UE_API void UDNAAsset::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0095.md#sym-94404)

<a id="sym-95140"></a>

## UDNAAsset::SetDNAReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAAsset.h, строка 99 · prototype

```
UE_API void UDNAAsset::SetDNAReader(TSharedPtr<IDNAReader> SourceDNAReader,EDNACopyPolicy CopyPolicy=EDNACopyPolicy::Copy,ERigLogicInitPolicy InitPolicy=ERigLogicInitPolicy::Initialize)
```

[Разбор связанной реализации](symbols-0095.md#sym-94392)

Комментарий исходника

```
Used when importing behavior into archetype SkelMesh in the editor,
and when updating SkeletalMesh runtime with GeneSplicer.

Pass ERigLogicInitPolicy::Defer when this call is immediately followed by another
operation that rebuilds the runtime context (e.g. RestoreLegacyUEMHCCompatibility)
to avoid constructing an FRigLogic that will be thrown away.
```

<a id="sym-95141"></a>

## UDNAAsset::SetBehaviorReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAAsset.h, строка 104 · prototype

```
UE_API void UDNAAsset::SetBehaviorReader(TSharedPtr<IDNAReader> SourceDNAReader)
```

[Разбор связанной реализации](symbols-0095.md#sym-94393)

<a id="sym-95142"></a>

## UDNAAsset::SetGeometryReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAAsset.h, строка 106 · prototype

```
UE_API void UDNAAsset::SetGeometryReader(TSharedPtr<IDNAReader> SourceDNAReader)
```

[Разбор связанной реализации](symbols-0095.md#sym-94394)

<a id="sym-95143"></a>

## UDNAAsset::InitializeForRuntimeFrom

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAAsset.h, строка 120 · prototype

```
UE_API void UDNAAsset::InitializeForRuntimeFrom(UDNAAsset * Other)
```

[Разбор связанной реализации](symbols-0095.md#sym-94395)

Комментарий исходника

```
Initialize this object for use at runtime from another instance that has already been
initialized. 

Overwrites all member variables. Only data needed for runtime evaluation will be copied.

Performs a shallow copy, so the runtime data is shared between the two instances and the
memory cost of the copied UDNAAsset is very low.

Note that the reference to the shared runtime data will be dropped if the source DNA is
modified, so the two instances are effectively independent and can safely be modified or
deleted without affecting the other.
```

<a id="sym-95144"></a>

## UDNAAsset::GetRigRuntimeContext

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAAsset.h, строка 121 · prototype

```
UE_API TSharedPtr<FSharedRigRuntimeContext> UDNAAsset::GetRigRuntimeContext()
```

[Разбор связанной реализации](symbols-0095.md#sym-94398)

<a id="sym-95145"></a>

## UDNAAsset::GetDNAIndexMapping

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAAsset.h, строка 122 · prototype

```
UE_API TSharedPtr<FDNAIndexMapping> UDNAAsset::GetDNAIndexMapping(const USkeleton * Skeleton,const USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-0095.md#sym-94399)

<a id="sym-95146"></a>

## UDNAAsset::GetDnaReaderFromAsset

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAAsset.h, строка 125 · prototype

```
UE_API const TSharedRef<IDNAReader> UDNAAsset::GetDnaReaderFromAsset()
```

[Разбор связанной реализации](symbols-0095.md#sym-94388)

<a id="sym-95147"></a>

## UDNAAsset::RestoreLegacyUEMHCCompatibility

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAAsset.h, строка 131 · prototype

```
UE_API void UDNAAsset::RestoreLegacyUEMHCCompatibility()
```

[Разбор связанной реализации](symbols-0095.md#sym-94400)

Комментарий исходника

```
Fallback for users who have not updated to the new conversion workflow.
Converts DNA reader data back to its original source space (Maya coordinate space)
and provides RigLogic with the same transformed data as in the legacy pipeline.
```

<a id="sym-95148"></a>

## UDNAAsset::InvalidateRigRuntimeContext

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAAsset.h, строка 137 · prototype

```
void UDNAAsset::InvalidateRigRuntimeContext()
```

[Разбор связанной реализации](symbols-0095.md#sym-94396)

<a id="sym-95149"></a>

## UDNAAsset::InitializeRigRuntimeContext

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAAsset.h, строка 138 · prototype

```
void UDNAAsset::InitializeRigRuntimeContext(TSharedPtr<IDNAReader> ReaderForRigLogic)
```

[Разбор связанной реализации](symbols-0095.md#sym-94397)

<a id="sym-95150"></a>

## UDNAAsset::FSkeletalMeshSkeletonToDNAIndexMappingKey::operator ==

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAAsset.h, строка 146 · function

```
bool UDNAAsset::FSkeletalMeshSkeletonToDNAIndexMappingKey::operator ==(const FSkeletalMeshSkeletonToDNAIndexMappingKey & Other) const
```

AST · строки 146–149

```
148 Возвращает (SkeletalMesh == Other.SkeletalMesh) && (Skeleton == Other.Skeleton)
```

<a id="sym-95151"></a>

## UDNAAsset::FSkeletalMeshSkeletonToDNAIndexMappingKey::operator !=

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAAsset.h, строка 150 · function

```
bool UDNAAsset::FSkeletalMeshSkeletonToDNAIndexMappingKey::operator !=(const FSkeletalMeshSkeletonToDNAIndexMappingKey & Other) const
```

AST · строки 150–153

```
152 Возвращает !(*this == Other)
```

<a id="sym-95152"></a>

## UDNAAsset::GetTypeHash

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAAsset.h, строка 154 · function

```
uint32 UDNAAsset::GetTypeHash(const FSkeletalMeshSkeletonToDNAIndexMappingKey & Instance)
```

AST · строки 154–157

```
156 Возвращает HashCombine(GetTypeHash(Instance.SkeletalMesh), GetTypeHash(Instance.Skeleton))
```

<a id="sym-95153"></a>

## ENUM_CLASS_FLAGS

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNACommon.h, строка 177 · prototype

```
ENUM_CLASS_FLAGS(EDNADataLayer)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-95154"></a>

## FRotationSign::FRotationSign

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNACommon.h, строка 241 · function

```
FRotationSign::FRotationSign()
```

AST · строки 241–243

```
241 Инициализирует — : XAxis(), YAxis(), ZAxis()
242 Пустое тело функции.
```

<a id="sym-95155"></a>

## FRotationSign::FRotationSign

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNACommon.h, строка 245 · function

```
FRotationSign::FRotationSign(ERotationDirection XAxis,ERotationDirection YAxis,ERotationDirection ZAxis)
```

AST · строки 245–247

```
245 Инициализирует — : XAxis(XAxis), YAxis(YAxis), ZAxis(ZAxis)
246 Пустое тело функции.
```

<a id="sym-95156"></a>

## FRotationSign::operator ==

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNACommon.h, строка 249 · function

```
bool FRotationSign::operator ==(const FRotationSign & Other) const
```

AST · строки 249–252

```
251 Возвращает (XAxis == Other.XAxis) && (YAxis == Other.YAxis) && (ZAxis == Other.ZAxis)
```

<a id="sym-95157"></a>

## FRotationSign::operator !=

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNACommon.h, строка 254 · function

```
bool FRotationSign::operator !=(const FRotationSign & Other) const
```

AST · строки 254–257

```
256 Возвращает !(*this == Other)
```

<a id="sym-95158"></a>

## FCoordinateSystem::FCoordinateSystem

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNACommon.h, строка 272 · function

```
FCoordinateSystem::FCoordinateSystem()
```

AST · строки 272–274

```
272 Инициализирует — : XAxis(), YAxis(), ZAxis()
273 Пустое тело функции.
```

<a id="sym-95159"></a>

## FCoordinateSystem::FCoordinateSystem

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNACommon.h, строка 276 · function

```
FCoordinateSystem::FCoordinateSystem(EDirection XAxis,EDirection YAxis,EDirection ZAxis)
```

AST · строки 276–278

```
276 Инициализирует — : XAxis(XAxis), YAxis(YAxis), ZAxis(ZAxis)
277 Пустое тело функции.
```

<a id="sym-95160"></a>

## FCoordinateSystem::operator ==

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNACommon.h, строка 280 · function

```
bool FCoordinateSystem::operator ==(const FCoordinateSystem & Other) const
```

AST · строки 280–283

```
282 Возвращает (XAxis == Other.XAxis) && (YAxis == Other.YAxis) && (ZAxis == Other.ZAxis)
```

<a id="sym-95161"></a>

## FCoordinateSystem::operator !=

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNACommon.h, строка 285 · function

```
bool FCoordinateSystem::operator !=(const FCoordinateSystem & Other) const
```

AST · строки 285–288

```
287 Возвращает !(*this == Other)
```

<a id="sym-95162"></a>

## FDNAConfig::FDNAConfig

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNACommon.h, строка 303 · prototype

```
FDNAConfig::FDNAConfig()
```

Явное объявление · строки 303–303

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-95163"></a>

## FDNAConfig::FDNAConfig

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNACommon.h, строка 305 · function

```
FDNAConfig::FDNAConfig(EDNADataLayer Layers,FPerPlatformInt MaxLOD,FPerPlatformInt MinLOD,TArrayView<const uint16> ExactLODs,ECoordinateSystemTransformPolicy CoordinateSystemTransformPolicy,FCoordinateSystem CoordinateSystem,FRotationSign RotationSign,ERotationSequence RotationSequence)
```

AST · строки 305–315

```
305 Инициализирует — : Layers(static_cast<int32>(Layers)), MaxLODPerPlatform(MaxLOD), MinLODPerPlatform(MinLOD), ExactLODs(ExactLODs), CoordinateSystemTransformPolicy(CoordinateSystemTransformPolicy), CoordinateSystem(CoordinateSystem), RotationSign(RotationSign), RotationSequence(RotationSequence)
314 Пустое тело функции.
```

<a id="sym-95164"></a>

## FDNAConfig::Legacy

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNACommon.h, строка 317 · function

```
FDNAConfig FDNAConfig::Legacy(ECoordinateSystemTransformPolicy CoordinateSystemTransformPolicy=ECoordinateSystemTransformPolicy::Preserve)
```

AST · строки 317–327

```
320 Объявляет — FDNAConfig DNAConfig;
321 Записывает в DNAConfig.CoordinateSystemTransformPolicy значение CoordinateSystemTransformPolicy
322 Записывает в DNAConfig.CoordinateSystem значение {EDirection::Left, EDirection::Down, EDirection::Front}
323 Записывает в DNAConfig.RotationSign значение {ERotationDirection::Positive, ERotationDirection::Positive, ERotationDirection::Positive}
324 Записывает в DNAConfig.RotationSequence значение ERotationSequence::XYZ
325 Записывает в DNAConfig.FaceWindingOrder значение EFaceWindingOrder::CW
326 Возвращает DNAConfig
```

<a id="sym-95165"></a>

## FDNAConfig::Source

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNACommon.h, строка 329 · function

```
FDNAConfig FDNAConfig::Source(ECoordinateSystemTransformPolicy CoordinateSystemTransformPolicy=ECoordinateSystemTransformPolicy::Preserve)
```

AST · строки 329–339

```
332 Объявляет — FDNAConfig DNAConfig;
333 Записывает в DNAConfig.CoordinateSystemTransformPolicy значение CoordinateSystemTransformPolicy
334 Записывает в DNAConfig.CoordinateSystem значение {EDirection::Left, EDirection::Up, EDirection::Front}
335 Записывает в DNAConfig.RotationSequence значение ERotationSequence::XYZ
336 Записывает в DNAConfig.RotationSign значение {ERotationDirection::Positive, ERotationDirection::Positive, ERotationDirection::Positive}
337 Записывает в DNAConfig.FaceWindingOrder значение EFaceWindingOrder::CCW
338 Возвращает DNAConfig
```

<a id="sym-95166"></a>

## FMeshBlendShapeChannelMapping::FMeshBlendShapeChannelMapping

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNACommon.h, строка 387 · function

```
FMeshBlendShapeChannelMapping::FMeshBlendShapeChannelMapping()
```

AST · строки 387–389

```
387 Инициализирует — : MeshIndex(), BlendShapeChannelIndex()
388 Пустое тело функции.
```

<a id="sym-95167"></a>

## FMeshBlendShapeChannelMapping::FMeshBlendShapeChannelMapping

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNACommon.h, строка 391 · function

```
FMeshBlendShapeChannelMapping::FMeshBlendShapeChannelMapping(int32 MeshIndex,int32 BlendShapeChannelIndex)
```

AST · строки 391–393

```
391 Инициализирует — : MeshIndex(MeshIndex), BlendShapeChannelIndex(BlendShapeChannelIndex)
392 Пустое тело функции.
```

<a id="sym-95168"></a>

## FTextureCoordinate::FTextureCoordinate

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNACommon.h, строка 406 · function

```
FTextureCoordinate::FTextureCoordinate()
```

AST · строки 406–408

```
406 Инициализирует — : U(), V()
407 Пустое тело функции.
```

<a id="sym-95169"></a>

## FTextureCoordinate::FTextureCoordinate

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNACommon.h, строка 410 · function

```
FTextureCoordinate::FTextureCoordinate(float U,float V)
```

AST · строки 410–412

```
410 Инициализирует — : U(U), V(V)
411 Пустое тело функции.
```

<a id="sym-95170"></a>

## FVertexLayout::FVertexLayout

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNACommon.h, строка 425 · function

```
FVertexLayout::FVertexLayout()
```

AST · строки 425–427

```
425 Инициализирует — : Position(), TextureCoordinate(), Normal()
426 Пустое тело функции.
```

<a id="sym-95171"></a>

## FVertexLayout::FVertexLayout

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNACommon.h, строка 429 · function

```
FVertexLayout::FVertexLayout(int32 Position,int32 TextureCoordinate,int32 Normal)
```

AST · строки 429–431

```
429 Инициализирует — : Position(Position), TextureCoordinate(TextureCoordinate), Normal(Normal)
430 Пустое тело функции.
```

<a id="sym-95172"></a>

## FDNAIndexMapping::Init

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAIndexMapping.h, строка 46 · prototype

```
UE_API void FDNAIndexMapping::Init(const IDNAReader * DNAReader,const USkeleton * Skeleton,const USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-0095.md#sym-94421)

<a id="sym-95173"></a>

## FDNAIndexMapping::MapControlCurves

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAIndexMapping.h, строка 48 · prototype

```
UE_API void FDNAIndexMapping::MapControlCurves(const IDNAReader * DNAReader,const USkeleton * Skeleton)
```

[Разбор связанной реализации](symbols-0095.md#sym-94409)

<a id="sym-95174"></a>

## FDNAIndexMapping::MapMLMaskCurves

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAIndexMapping.h, строка 49 · prototype

```
UE_API void FDNAIndexMapping::MapMLMaskCurves(const IDNAReader * DNAReader,const USkeleton * Skeleton)
```

[Разбор связанной реализации](symbols-0095.md#sym-94411)

<a id="sym-95175"></a>

## FDNAIndexMapping::MapDriverJoints

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAIndexMapping.h, строка 50 · prototype

```
UE_API void FDNAIndexMapping::MapDriverJoints(const IDNAReader * DNAReader,const USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-0095.md#sym-94414)

<a id="sym-95176"></a>

## FDNAIndexMapping::MapJoints

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAIndexMapping.h, строка 51 · prototype

```
UE_API void FDNAIndexMapping::MapJoints(const IDNAReader * DNAReader,const USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-0095.md#sym-94416)

<a id="sym-95177"></a>

## FDNAIndexMapping::MapMorphTargets

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAIndexMapping.h, строка 52 · prototype

```
UE_API void FDNAIndexMapping::MapMorphTargets(const IDNAReader * DNAReader,const USkeleton * Skeleton,const USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-0095.md#sym-94417)

<a id="sym-95178"></a>

## FDNAIndexMapping::MapMaskMultipliers

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAIndexMapping.h, строка 53 · prototype

```
UE_API void FDNAIndexMapping::MapMaskMultipliers(const IDNAReader * DNAReader,const USkeleton * Skeleton)
```

[Разбор связанной реализации](symbols-0095.md#sym-94419)

<a id="sym-95179"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDNAReader,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-95180"></a>

## IDNAReaderBase::~IDNAReaderBase

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 25 · prototype

```
IDNAReaderBase::~IDNAReaderBase()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-95181"></a>

## IDNAReaderBase::Unwrap

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 28 · prototype

```
dna::Reader * IDNAReaderBase::Unwrap() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95182"></a>

## IDNAReaderBase::Unload

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 29 · prototype

```
void IDNAReaderBase::Unload(EDNADataLayer Layer)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95183"></a>

## IDNAReaderBase::GetConfig

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 37 · prototype

```
const FDNAConfig & IDNAReaderBase::GetConfig() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95184"></a>

## IDNAReaderBase::IsLegacyWrapped

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 44 · function

```
bool IDNAReaderBase::IsLegacyWrapped() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 44–44

```
44 Возвращает false
```

<a id="sym-95185"></a>

## IHeaderReader::~IHeaderReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 51 · prototype

```
IHeaderReader::~IHeaderReader()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-95186"></a>

## IHeaderReader::GetFileFormatGeneration

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 54 · prototype

```
uint16 IHeaderReader::GetFileFormatGeneration() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95187"></a>

## IHeaderReader::GetFileFormatVersion

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 55 · prototype

```
uint16 IHeaderReader::GetFileFormatVersion() const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95188"></a>

## IDescriptorReader::~IDescriptorReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 62 · prototype

```
IDescriptorReader::~IDescriptorReader()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-95189"></a>

## IDescriptorReader::GetName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 65 · prototype

```
FString IDescriptorReader::GetName() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95190"></a>

## IDescriptorReader::GetArchetype

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 66 · prototype

```
EArchetype IDescriptorReader::GetArchetype() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95191"></a>

## IDescriptorReader::GetGender

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 67 · prototype

```
EGender IDescriptorReader::GetGender() const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95192"></a>

## IDescriptorReader::GetAge

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 68 · prototype

```
uint16 IDescriptorReader::GetAge() const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95193"></a>

## IDescriptorReader::GetMetaDataCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 69 · prototype

```
uint32 IDescriptorReader::GetMetaDataCount() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95194"></a>

## IDescriptorReader::GetMetaDataKey

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 70 · prototype

```
FString IDescriptorReader::GetMetaDataKey(uint32 Index) const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95195"></a>

## IDescriptorReader::GetMetaDataValue

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 71 · prototype

```
FString IDescriptorReader::GetMetaDataValue(const FString & Key) const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95196"></a>

## IDescriptorReader::GetTranslationUnit

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 72 · prototype

```
ETranslationUnit IDescriptorReader::GetTranslationUnit() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95197"></a>

## IDescriptorReader::GetRotationUnit

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 73 · prototype

```
ERotationUnit IDescriptorReader::GetRotationUnit() const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95198"></a>

## IDescriptorReader::GetCoordinateSystem

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 74 · prototype

```
FCoordinateSystem IDescriptorReader::GetCoordinateSystem() const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95199"></a>

## IDescriptorReader::GetRotationSequence

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 75 · prototype

```
ERotationSequence IDescriptorReader::GetRotationSequence() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95200"></a>

## IDescriptorReader::GetRotationSign

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 76 · prototype

```
FRotationSign IDescriptorReader::GetRotationSign() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95201"></a>

## IDescriptorReader::GetFaceWindingOrder

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 77 · prototype

```
EFaceWindingOrder IDescriptorReader::GetFaceWindingOrder() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95202"></a>

## IDescriptorReader::GetLODCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 78 · prototype

```
uint16 IDescriptorReader::GetLODCount() const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95203"></a>

## IDescriptorReader::GetDBMaxLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 79 · prototype

```
uint16 IDescriptorReader::GetDBMaxLOD() const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95204"></a>

## IDescriptorReader::GetDBComplexity

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 80 · prototype

```
FString IDescriptorReader::GetDBComplexity() const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95205"></a>

## IDescriptorReader::GetDBName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 81 · prototype

```
FString IDescriptorReader::GetDBName() const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95206"></a>

## IDefinitionReader::~IDefinitionReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 88 · prototype

```
IDefinitionReader::~IDefinitionReader()
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-95207"></a>

## IDefinitionReader::GetGUIControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 91 · prototype

```
uint16 IDefinitionReader::GetGUIControlCount() const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95208"></a>

## IDefinitionReader::GetGUIControlName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 92 · prototype

```
FString IDefinitionReader::GetGUIControlName(uint16 Index) const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95209"></a>

## IDefinitionReader::GetRawControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 93 · prototype

```
uint16 IDefinitionReader::GetRawControlCount() const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95210"></a>

## IDefinitionReader::GetRawControlName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 94 · prototype

```
FString IDefinitionReader::GetRawControlName(uint16 Index) const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95211"></a>

## IDefinitionReader::GetJointCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 95 · prototype

```
uint16 IDefinitionReader::GetJointCount() const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95212"></a>

## IDefinitionReader::GetJointName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 96 · prototype

```
FString IDefinitionReader::GetJointName(uint16 Index) const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95213"></a>

## IDefinitionReader::GetJointIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 97 · prototype

```
uint16 IDefinitionReader::GetJointIndexListCount() const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95214"></a>

## IDefinitionReader::GetJointIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 98 · prototype

```
TArrayView<const uint16> IDefinitionReader::GetJointIndicesForLOD(uint16 LOD) const
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95215"></a>

## IDefinitionReader::GetJointParentIndex

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 99 · prototype

```
uint16 IDefinitionReader::GetJointParentIndex(uint16 Index) const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95216"></a>

## IDefinitionReader::GetBlendShapeChannelCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 100 · prototype

```
uint16 IDefinitionReader::GetBlendShapeChannelCount() const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95217"></a>

## IDefinitionReader::GetBlendShapeChannelName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 101 · prototype

```
FString IDefinitionReader::GetBlendShapeChannelName(uint16 Index) const
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95218"></a>

## IDefinitionReader::GetBlendShapeChannelIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 102 · prototype

```
uint16 IDefinitionReader::GetBlendShapeChannelIndexListCount() const
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95219"></a>

## IDefinitionReader::GetBlendShapeChannelIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 103 · prototype

```
TArrayView<const uint16> IDefinitionReader::GetBlendShapeChannelIndicesForLOD(uint16 LOD) const
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95220"></a>

## IDefinitionReader::GetAnimatedMapCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 104 · prototype

```
uint16 IDefinitionReader::GetAnimatedMapCount() const
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95221"></a>

## IDefinitionReader::GetAnimatedMapName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 105 · prototype

```
FString IDefinitionReader::GetAnimatedMapName(uint16 Index) const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95222"></a>

## IDefinitionReader::GetAnimatedMapIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 106 · prototype

```
uint16 IDefinitionReader::GetAnimatedMapIndexListCount() const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95223"></a>

## IDefinitionReader::GetAnimatedMapIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 107 · prototype

```
TArrayView<const uint16> IDefinitionReader::GetAnimatedMapIndicesForLOD(uint16 LOD) const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95224"></a>

## IDefinitionReader::GetMeshCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 108 · prototype

```
uint16 IDefinitionReader::GetMeshCount() const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95225"></a>

## IDefinitionReader::GetMeshName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 109 · prototype

```
FString IDefinitionReader::GetMeshName(uint16 Index) const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95226"></a>

## IDefinitionReader::GetMeshIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 110 · prototype

```
uint16 IDefinitionReader::GetMeshIndexListCount() const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95227"></a>

## IDefinitionReader::GetMeshIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 111 · prototype

```
TArrayView<const uint16> IDefinitionReader::GetMeshIndicesForLOD(uint16 LOD) const
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95228"></a>

## IDefinitionReader::GetMeshBlendShapeChannelMappingCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 112 · prototype

```
uint16 IDefinitionReader::GetMeshBlendShapeChannelMappingCount() const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95229"></a>

## IDefinitionReader::GetMeshBlendShapeChannelMapping

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 113 · prototype

```
FMeshBlendShapeChannelMapping IDefinitionReader::GetMeshBlendShapeChannelMapping(uint16 Index) const
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95230"></a>

## IDefinitionReader::GetMeshBlendShapeChannelMappingIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 114 · prototype

```
TArrayView<const uint16> IDefinitionReader::GetMeshBlendShapeChannelMappingIndicesForLOD(uint16 LOD) const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95231"></a>

## IDefinitionReader::GetNeutralJointTranslation

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 115 · prototype

```
FVector IDefinitionReader::GetNeutralJointTranslation(uint16 Index) const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95232"></a>

## IDefinitionReader::GetNeutralJointRotation

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 116 · prototype

```
FVector IDefinitionReader::GetNeutralJointRotation(uint16 Index) const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95233"></a>

## IBehaviorReader::~IBehaviorReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 122 · prototype

```
IBehaviorReader::~IBehaviorReader()
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-95234"></a>

## IBehaviorReader::GetGUIToRawInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 125 · prototype

```
TArrayView<const uint16> IBehaviorReader::GetGUIToRawInputIndices() const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95235"></a>

## IBehaviorReader::GetGUIToRawOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 126 · prototype

```
TArrayView<const uint16> IBehaviorReader::GetGUIToRawOutputIndices() const
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95236"></a>

## IBehaviorReader::GetGUIToRawFromValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 127 · prototype

```
TArrayView<const float> IBehaviorReader::GetGUIToRawFromValues() const
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95237"></a>

## IBehaviorReader::GetGUIToRawToValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 128 · prototype

```
TArrayView<const float> IBehaviorReader::GetGUIToRawToValues() const
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95238"></a>

## IBehaviorReader::GetGUIToRawSlopeValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 129 · prototype

```
TArrayView<const float> IBehaviorReader::GetGUIToRawSlopeValues() const
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95239"></a>

## IBehaviorReader::GetGUIToRawCutValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 130 · prototype

```
TArrayView<const float> IBehaviorReader::GetGUIToRawCutValues() const
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95240"></a>

## IBehaviorReader::GetPSDCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 131 · prototype

```
uint16 IBehaviorReader::GetPSDCount() const
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95241"></a>

## IBehaviorReader::GetPSDRowIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 132 · prototype

```
TArrayView<const uint16> IBehaviorReader::GetPSDRowIndices() const
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95242"></a>

## IBehaviorReader::GetPSDColumnIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 133 · prototype

```
TArrayView<const uint16> IBehaviorReader::GetPSDColumnIndices() const
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95243"></a>

## IBehaviorReader::GetPSDValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 134 · prototype

```
TArrayView<const float> IBehaviorReader::GetPSDValues() const
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95244"></a>

## IBehaviorReader::GetJointRowCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 135 · prototype

```
uint16 IBehaviorReader::GetJointRowCount() const
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95245"></a>

## IBehaviorReader::GetJointColumnCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 136 · prototype

```
uint16 IBehaviorReader::GetJointColumnCount() const
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95246"></a>

## IBehaviorReader::GetJointVariableAttributeIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 137 · prototype

```
TArrayView<const uint16> IBehaviorReader::GetJointVariableAttributeIndices(uint16 LOD) const
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95247"></a>

## IBehaviorReader::GetJointGroupCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 138 · prototype

```
uint16 IBehaviorReader::GetJointGroupCount() const
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95248"></a>

## IBehaviorReader::GetJointGroupLODs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 139 · prototype

```
TArrayView<const uint16> IBehaviorReader::GetJointGroupLODs(uint16 JointGroupIndex) const
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95249"></a>

## IBehaviorReader::GetJointGroupInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 140 · prototype

```
TArrayView<const uint16> IBehaviorReader::GetJointGroupInputIndices(uint16 JointGroupIndex) const
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95250"></a>

## IBehaviorReader::GetJointGroupOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 141 · prototype

```
TArrayView<const uint16> IBehaviorReader::GetJointGroupOutputIndices(uint16 JointGroupIndex) const
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95251"></a>

## IBehaviorReader::GetJointGroupValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 142 · prototype

```
TArrayView<const float> IBehaviorReader::GetJointGroupValues(uint16 JointGroupIndex) const
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95252"></a>

## IBehaviorReader::GetJointGroupJointIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 143 · prototype

```
TArrayView<const uint16> IBehaviorReader::GetJointGroupJointIndices(uint16 JointGroupIndex) const
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95253"></a>

## IBehaviorReader::GetBlendShapeChannelLODs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 144 · prototype

```
TArrayView<const uint16> IBehaviorReader::GetBlendShapeChannelLODs() const
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95254"></a>

## IBehaviorReader::GetBlendShapeChannelOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 145 · prototype

```
TArrayView<const uint16> IBehaviorReader::GetBlendShapeChannelOutputIndices() const
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95255"></a>

## IBehaviorReader::GetBlendShapeChannelInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 146 · prototype

```
TArrayView<const uint16> IBehaviorReader::GetBlendShapeChannelInputIndices() const
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95256"></a>

## IBehaviorReader::GetAnimatedMapLODs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 147 · prototype

```
TArrayView<const uint16> IBehaviorReader::GetAnimatedMapLODs() const
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95257"></a>

## IBehaviorReader::GetAnimatedMapInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 148 · prototype

```
TArrayView<const uint16> IBehaviorReader::GetAnimatedMapInputIndices() const
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95258"></a>

## IBehaviorReader::GetAnimatedMapOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 149 · prototype

```
TArrayView<const uint16> IBehaviorReader::GetAnimatedMapOutputIndices() const
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95259"></a>

## IBehaviorReader::GetAnimatedMapFromValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 150 · prototype

```
TArrayView<const float> IBehaviorReader::GetAnimatedMapFromValues() const
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95260"></a>

## IBehaviorReader::GetAnimatedMapToValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 151 · prototype

```
TArrayView<const float> IBehaviorReader::GetAnimatedMapToValues() const
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95261"></a>

## IBehaviorReader::GetAnimatedMapSlopeValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 152 · prototype

```
TArrayView<const float> IBehaviorReader::GetAnimatedMapSlopeValues() const
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95262"></a>

## IBehaviorReader::GetAnimatedMapCutValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 153 · prototype

```
TArrayView<const float> IBehaviorReader::GetAnimatedMapCutValues() const
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95263"></a>

## IGeometryReader::~IGeometryReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 159 · prototype

```
IGeometryReader::~IGeometryReader()
```

Явное объявление · строки 159–159

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-95264"></a>

## IGeometryReader::GetVertexPositionCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 162 · prototype

```
uint32 IGeometryReader::GetVertexPositionCount(uint16 MeshIndex) const
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95265"></a>

## IGeometryReader::GetVertexPosition

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 163 · prototype

```
FVector IGeometryReader::GetVertexPosition(uint16 MeshIndex,uint32 VertexIndex) const
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95266"></a>

## IGeometryReader::GetVertexPositionXs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 164 · prototype

```
TArrayView<const float> IGeometryReader::GetVertexPositionXs(uint16 MeshIndex) const
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95267"></a>

## IGeometryReader::GetVertexPositionYs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 165 · prototype

```
TArrayView<const float> IGeometryReader::GetVertexPositionYs(uint16 MeshIndex) const
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95268"></a>

## IGeometryReader::GetVertexPositionZs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 166 · prototype

```
TArrayView<const float> IGeometryReader::GetVertexPositionZs(uint16 MeshIndex) const
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95269"></a>

## IGeometryReader::GetVertexTextureCoordinateCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 167 · prototype

```
uint32 IGeometryReader::GetVertexTextureCoordinateCount(uint16 MeshIndex) const
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95270"></a>

## IGeometryReader::GetVertexTextureCoordinate

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 168 · prototype

```
FTextureCoordinate IGeometryReader::GetVertexTextureCoordinate(uint16 MeshIndex,uint32 TextureCoordinateIndex) const
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95271"></a>

## IGeometryReader::GetVertexNormalCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 169 · prototype

```
uint32 IGeometryReader::GetVertexNormalCount(uint16 MeshIndex) const
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95272"></a>

## IGeometryReader::GetVertexNormal

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 170 · prototype

```
FVector IGeometryReader::GetVertexNormal(uint16 MeshIndex,uint32 NormalIndex) const
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95273"></a>

## IGeometryReader::GetFaceCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 171 · prototype

```
uint32 IGeometryReader::GetFaceCount(uint16 MeshIndex) const
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95274"></a>

## IGeometryReader::GetFaceVertexLayoutIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 172 · prototype

```
TArrayView<const uint32> IGeometryReader::GetFaceVertexLayoutIndices(uint16 MeshIndex,uint32 FaceIndex) const
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95275"></a>

## IGeometryReader::GetVertexLayoutCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 173 · prototype

```
uint32 IGeometryReader::GetVertexLayoutCount(uint16 MeshIndex) const
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95276"></a>

## IGeometryReader::GetVertexLayout

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 174 · prototype

```
FVertexLayout IGeometryReader::GetVertexLayout(uint16 MeshIndex,uint32 LayoutIndex) const
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95277"></a>

## IGeometryReader::GetMaximumInfluencePerVertex

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 175 · prototype

```
uint16 IGeometryReader::GetMaximumInfluencePerVertex(uint16 MeshIndex) const
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95278"></a>

## IGeometryReader::GetSkinWeightsCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 176 · prototype

```
uint32 IGeometryReader::GetSkinWeightsCount(uint16 MeshIndex) const
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95279"></a>

## IGeometryReader::GetSkinWeightsValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 177 · prototype

```
TArrayView<const float> IGeometryReader::GetSkinWeightsValues(uint16 MeshIndex,uint32 VertexIndex) const
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95280"></a>

## IGeometryReader::GetSkinWeightsJointIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 178 · prototype

```
TArrayView<const uint16> IGeometryReader::GetSkinWeightsJointIndices(uint16 MeshIndex,uint32 VertexIndex) const
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95281"></a>

## IGeometryReader::GetBlendShapeTargetCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 179 · prototype

```
uint16 IGeometryReader::GetBlendShapeTargetCount(uint16 MeshIndex) const
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95282"></a>

## IGeometryReader::GetBlendShapeChannelIndex

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 180 · prototype

```
uint16 IGeometryReader::GetBlendShapeChannelIndex(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95283"></a>

## IGeometryReader::GetBlendShapeTargetDeltaCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 181 · prototype

```
uint32 IGeometryReader::GetBlendShapeTargetDeltaCount(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95284"></a>

## IGeometryReader::GetBlendShapeTargetDelta

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 182 · prototype

```
FVector IGeometryReader::GetBlendShapeTargetDelta(uint16 MeshIndex,uint16 BlendShapeTargetIndex,uint32 DeltaIndex) const
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95285"></a>

## IGeometryReader::GetBlendShapeTargetDeltaXs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 183 · prototype

```
TArrayView<const float> IGeometryReader::GetBlendShapeTargetDeltaXs(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95286"></a>

## IGeometryReader::GetBlendShapeTargetDeltaYs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 184 · prototype

```
TArrayView<const float> IGeometryReader::GetBlendShapeTargetDeltaYs(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95287"></a>

## IGeometryReader::GetBlendShapeTargetDeltaZs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 185 · prototype

```
TArrayView<const float> IGeometryReader::GetBlendShapeTargetDeltaZs(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95288"></a>

## IGeometryReader::GetBlendShapeTargetVertexIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 186 · prototype

```
TArrayView<const uint32> IGeometryReader::GetBlendShapeTargetVertexIndices(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95289"></a>

## IMachineLearnedBehaviorReader::~IMachineLearnedBehaviorReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 192 · prototype

```
IMachineLearnedBehaviorReader::~IMachineLearnedBehaviorReader()
```

Явное объявление · строки 192–192

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-95290"></a>

## IMachineLearnedBehaviorReader::GetMLControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 195 · prototype

```
uint16 IMachineLearnedBehaviorReader::GetMLControlCount() const
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95291"></a>

## IMachineLearnedBehaviorReader::GetMLControlName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 196 · prototype

```
FString IMachineLearnedBehaviorReader::GetMLControlName(uint16 Index) const
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95292"></a>

## IMachineLearnedBehaviorReader::GetNeuralNetworkCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 197 · prototype

```
uint16 IMachineLearnedBehaviorReader::GetNeuralNetworkCount() const
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95293"></a>

## IMachineLearnedBehaviorReader::GetNeuralNetworkIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 198 · prototype

```
uint16 IMachineLearnedBehaviorReader::GetNeuralNetworkIndexListCount() const
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95294"></a>

## IMachineLearnedBehaviorReader::GetNeuralNetworkIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 199 · prototype

```
TArrayView<const uint16> IMachineLearnedBehaviorReader::GetNeuralNetworkIndicesForLOD(uint16 LOD) const
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95295"></a>

## IMachineLearnedBehaviorReader::GetMeshRegionCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 200 · prototype

```
uint16 IMachineLearnedBehaviorReader::GetMeshRegionCount(uint16 MeshIndex) const
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95296"></a>

## IMachineLearnedBehaviorReader::GetMeshRegionName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 201 · prototype

```
FString IMachineLearnedBehaviorReader::GetMeshRegionName(uint16 MeshIndex,uint16 RegionIndex) const
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95297"></a>

## IMachineLearnedBehaviorReader::GetNeuralNetworkIndicesForMeshRegion

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 202 · prototype

```
TArrayView<const uint16> IMachineLearnedBehaviorReader::GetNeuralNetworkIndicesForMeshRegion(uint16 MeshIndex,uint16 RegionIndex) const
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95298"></a>

## IMachineLearnedBehaviorReader::GetNeuralNetworkInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 203 · prototype

```
TArrayView<const uint16> IMachineLearnedBehaviorReader::GetNeuralNetworkInputIndices(uint16 NetIndex) const
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95299"></a>

## IMachineLearnedBehaviorReader::GetNeuralNetworkOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 204 · prototype

```
TArrayView<const uint16> IMachineLearnedBehaviorReader::GetNeuralNetworkOutputIndices(uint16 NetIndex) const
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95300"></a>

## IMachineLearnedBehaviorReader::GetNeuralNetworkLayerCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 205 · prototype

```
uint16 IMachineLearnedBehaviorReader::GetNeuralNetworkLayerCount(uint16 NetIndex) const
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95301"></a>

## IMachineLearnedBehaviorReader::GetNeuralNetworkLayerActivationFunction

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 206 · prototype

```
EActivationFunction IMachineLearnedBehaviorReader::GetNeuralNetworkLayerActivationFunction(uint16 NetIndex,uint16 LayerIndex) const
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95302"></a>

## IMachineLearnedBehaviorReader::GetNeuralNetworkLayerActivationFunctionParameters

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 207 · prototype

```
TArrayView<const float> IMachineLearnedBehaviorReader::GetNeuralNetworkLayerActivationFunctionParameters(uint16 NetIndex,uint16 LayerIndex) const
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95303"></a>

## IMachineLearnedBehaviorReader::GetNeuralNetworkLayerBiases

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 208 · prototype

```
TArrayView<const float> IMachineLearnedBehaviorReader::GetNeuralNetworkLayerBiases(uint16 NetIndex,uint16 LayerIndex) const
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95304"></a>

## IMachineLearnedBehaviorReader::GetNeuralNetworkLayerWeights

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 209 · prototype

```
TArrayView<const float> IMachineLearnedBehaviorReader::GetNeuralNetworkLayerWeights(uint16 NetIndex,uint16 LayerIndex) const
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95305"></a>

## IJointBehaviorMetadataReader::~IJointBehaviorMetadataReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 216 · prototype

```
IJointBehaviorMetadataReader::~IJointBehaviorMetadataReader()
```

Явное объявление · строки 216–216

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-95306"></a>

## IJointBehaviorMetadataReader::GetJointTranslationRepresentation

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 219 · prototype

```
ETranslationRepresentation IJointBehaviorMetadataReader::GetJointTranslationRepresentation(uint16 JointIndex) const
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95307"></a>

## IJointBehaviorMetadataReader::GetJointRotationRepresentation

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 220 · prototype

```
ERotationRepresentation IJointBehaviorMetadataReader::GetJointRotationRepresentation(uint16 JointIndex) const
```

Явное объявление · строки 220–220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95308"></a>

## IJointBehaviorMetadataReader::GetJointScaleRepresentation

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 221 · prototype

```
EScaleRepresentation IJointBehaviorMetadataReader::GetJointScaleRepresentation(uint16 JointIndex) const
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95309"></a>

## IRBFBehaviorReader::~IRBFBehaviorReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 228 · prototype

```
IRBFBehaviorReader::~IRBFBehaviorReader()
```

Явное объявление · строки 228–228

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-95310"></a>

## IRBFBehaviorReader::GetRBFPoseCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 231 · prototype

```
uint16 IRBFBehaviorReader::GetRBFPoseCount() const
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95311"></a>

## IRBFBehaviorReader::GetRBFPoseName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 232 · prototype

```
FString IRBFBehaviorReader::GetRBFPoseName(uint16 PoseIndex) const
```

Явное объявление · строки 232–232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95312"></a>

## IRBFBehaviorReader::GetRBFPoseJointOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 233 · prototype

```
TArrayView<const uint16> IRBFBehaviorReader::GetRBFPoseJointOutputIndices(uint16 PoseIndex) const
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95313"></a>

## IRBFBehaviorReader::GetRBFPoseBlendShapeChannelOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 234 · prototype

```
TArrayView<const uint16> IRBFBehaviorReader::GetRBFPoseBlendShapeChannelOutputIndices(uint16 PoseIndex) const
```

Явное объявление · строки 234–234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95314"></a>

## IRBFBehaviorReader::GetRBFPoseAnimatedMapOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 235 · prototype

```
TArrayView<const uint16> IRBFBehaviorReader::GetRBFPoseAnimatedMapOutputIndices(uint16 PoseIndex) const
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95315"></a>

## IRBFBehaviorReader::GetRBFPoseJointOutputValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 236 · prototype

```
TArrayView<const float> IRBFBehaviorReader::GetRBFPoseJointOutputValues(uint16 PoseIndex) const
```

Явное объявление · строки 236–236

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95316"></a>

## IRBFBehaviorReader::GetRBFPoseScale

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 237 · prototype

```
float IRBFBehaviorReader::GetRBFPoseScale(uint16 PoseIndex) const
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95317"></a>

## IRBFBehaviorReader::GetRBFPoseControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 238 · prototype

```
uint16 IRBFBehaviorReader::GetRBFPoseControlCount() const
```

Явное объявление · строки 238–238

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95318"></a>

## IRBFBehaviorReader::GetRBFPoseControlName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 239 · prototype

```
FString IRBFBehaviorReader::GetRBFPoseControlName(uint16 PoseControlIndex) const
```

Явное объявление · строки 239–239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95319"></a>

## IRBFBehaviorReader::GetRBFPoseInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 240 · prototype

```
TArrayView<const uint16> IRBFBehaviorReader::GetRBFPoseInputControlIndices(uint16 PoseIndex) const
```

Явное объявление · строки 240–240

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95320"></a>

## IRBFBehaviorReader::GetRBFPoseOutputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 241 · prototype

```
TArrayView<const uint16> IRBFBehaviorReader::GetRBFPoseOutputControlIndices(uint16 PoseIndex) const
```

Явное объявление · строки 241–241

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95321"></a>

## IRBFBehaviorReader::GetRBFPoseOutputControlWeights

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 242 · prototype

```
TArrayView<const float> IRBFBehaviorReader::GetRBFPoseOutputControlWeights(uint16 PoseIndex) const
```

Явное объявление · строки 242–242

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95322"></a>

## IRBFBehaviorReader::GetRBFSolverCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 243 · prototype

```
uint16 IRBFBehaviorReader::GetRBFSolverCount() const
```

Явное объявление · строки 243–243

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95323"></a>

## IRBFBehaviorReader::GetRBFSolverIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 244 · prototype

```
uint16 IRBFBehaviorReader::GetRBFSolverIndexListCount() const
```

Явное объявление · строки 244–244

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95324"></a>

## IRBFBehaviorReader::GetRBFSolverIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 245 · prototype

```
TArrayView<const uint16> IRBFBehaviorReader::GetRBFSolverIndicesForLOD(uint16 LOD) const
```

Явное объявление · строки 245–245

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95325"></a>

## IRBFBehaviorReader::GetRBFSolverName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 246 · prototype

```
FString IRBFBehaviorReader::GetRBFSolverName(uint16 SolverIndex) const
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95326"></a>

## IRBFBehaviorReader::GetRBFSolverRawControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 247 · prototype

```
TArrayView<const uint16> IRBFBehaviorReader::GetRBFSolverRawControlIndices(uint16 SolverIndex) const
```

Явное объявление · строки 247–247

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95327"></a>

## IRBFBehaviorReader::GetRBFSolverPoseIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 248 · prototype

```
TArrayView<const uint16> IRBFBehaviorReader::GetRBFSolverPoseIndices(uint16 SolverIndex) const
```

Явное объявление · строки 248–248

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95328"></a>

## IRBFBehaviorReader::GetRBFSolverRawControlValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 249 · prototype

```
TArrayView<const float> IRBFBehaviorReader::GetRBFSolverRawControlValues(uint16 SolverIndex) const
```

Явное объявление · строки 249–249

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95329"></a>

## IRBFBehaviorReader::GetRBFSolverType

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 250 · prototype

```
ERBFSolverType IRBFBehaviorReader::GetRBFSolverType(uint16 SolverIndex) const
```

Явное объявление · строки 250–250

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95330"></a>

## IRBFBehaviorReader::GetRBFSolverRadius

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 251 · prototype

```
float IRBFBehaviorReader::GetRBFSolverRadius(uint16 SolverIndex) const
```

Явное объявление · строки 251–251

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95331"></a>

## IRBFBehaviorReader::GetRBFSolverAutomaticRadius

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 252 · prototype

```
EAutomaticRadius IRBFBehaviorReader::GetRBFSolverAutomaticRadius(uint16 SolverIndex) const
```

Явное объявление · строки 252–252

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95332"></a>

## IRBFBehaviorReader::GetRBFSolverWeightThreshold

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 253 · prototype

```
float IRBFBehaviorReader::GetRBFSolverWeightThreshold(uint16 SolverIndex) const
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95333"></a>

## IRBFBehaviorReader::GetRBFSolverDistanceMethod

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 254 · prototype

```
ERBFDistanceMethod IRBFBehaviorReader::GetRBFSolverDistanceMethod(uint16 SolverIndex) const
```

Явное объявление · строки 254–254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95334"></a>

## IRBFBehaviorReader::GetRBFSolverNormalizeMethod

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 255 · prototype

```
ERBFNormalizeMethod IRBFBehaviorReader::GetRBFSolverNormalizeMethod(uint16 SolverIndex) const
```

Явное объявление · строки 255–255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95335"></a>

## IRBFBehaviorReader::GetRBFSolverFunctionType

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 256 · prototype

```
ERBFFunctionType IRBFBehaviorReader::GetRBFSolverFunctionType(uint16 SolverIndex) const
```

Явное объявление · строки 256–256

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95336"></a>

## IRBFBehaviorReader::GetRBFSolverTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 257 · prototype

```
ETwistAxis IRBFBehaviorReader::GetRBFSolverTwistAxis(uint16 SolverIndex) const
```

Явное объявление · строки 257–257

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95337"></a>

## ITwistSwingBehaviorReader::~ITwistSwingBehaviorReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 264 · prototype

```
ITwistSwingBehaviorReader::~ITwistSwingBehaviorReader()
```

Явное объявление · строки 264–264

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-95338"></a>

## ITwistSwingBehaviorReader::GetTwistCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 267 · prototype

```
uint16 ITwistSwingBehaviorReader::GetTwistCount() const
```

Явное объявление · строки 267–267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95339"></a>

## ITwistSwingBehaviorReader::GetTwistSetupTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 268 · prototype

```
ETwistAxis ITwistSwingBehaviorReader::GetTwistSetupTwistAxis(uint16 TwistIndex) const
```

Явное объявление · строки 268–268

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95340"></a>

## ITwistSwingBehaviorReader::GetTwistInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 269 · prototype

```
TArrayView<const uint16> ITwistSwingBehaviorReader::GetTwistInputControlIndices(uint16 TwistIndex) const
```

Явное объявление · строки 269–269

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95341"></a>

## ITwistSwingBehaviorReader::GetTwistOutputJointIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 270 · prototype

```
TArrayView<const uint16> ITwistSwingBehaviorReader::GetTwistOutputJointIndices(uint16 TwistIndex) const
```

Явное объявление · строки 270–270

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95342"></a>

## ITwistSwingBehaviorReader::GetTwistBlendWeights

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 271 · prototype

```
TArrayView<const float> ITwistSwingBehaviorReader::GetTwistBlendWeights(uint16 TwistIndex) const
```

Явное объявление · строки 271–271

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95343"></a>

## ITwistSwingBehaviorReader::GetSwingCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 272 · prototype

```
uint16 ITwistSwingBehaviorReader::GetSwingCount() const
```

Явное объявление · строки 272–272

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95344"></a>

## ITwistSwingBehaviorReader::GetSwingSetupTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 273 · prototype

```
ETwistAxis ITwistSwingBehaviorReader::GetSwingSetupTwistAxis(uint16 SwingIndex) const
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95345"></a>

## ITwistSwingBehaviorReader::GetSwingInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 274 · prototype

```
TArrayView<const uint16> ITwistSwingBehaviorReader::GetSwingInputControlIndices(uint16 SwingIndex) const
```

Явное объявление · строки 274–274

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95346"></a>

## ITwistSwingBehaviorReader::GetSwingOutputJointIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 275 · prototype

```
TArrayView<const uint16> ITwistSwingBehaviorReader::GetSwingOutputJointIndices(uint16 SwingIndex) const
```

Явное объявление · строки 275–275

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95347"></a>

## ITwistSwingBehaviorReader::GetSwingBlendWeights

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 276 · prototype

```
TArrayView<const float> ITwistSwingBehaviorReader::GetSwingBlendWeights(uint16 SwingIndex) const
```

Явное объявление · строки 276–276

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95348"></a>

## IMachineLearnedBehaviorExtReader::~IMachineLearnedBehaviorExtReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 283 · prototype

```
IMachineLearnedBehaviorExtReader::~IMachineLearnedBehaviorExtReader()
```

Явное объявление · строки 283–283

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-95349"></a>

## IMachineLearnedBehaviorExtReader::GetMLTypeCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 286 · prototype

```
uint16 IMachineLearnedBehaviorExtReader::GetMLTypeCount() const
```

Явное объявление · строки 286–286

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95350"></a>

## IMachineLearnedBehaviorExtReader::GetMLOperationSetCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 287 · prototype

```
uint16 IMachineLearnedBehaviorExtReader::GetMLOperationSetCount(uint16 MLTypeIndex) const
```

Явное объявление · строки 287–287

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95351"></a>

## IMachineLearnedBehaviorExtReader::GetMLOperationCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 288 · prototype

```
uint16 IMachineLearnedBehaviorExtReader::GetMLOperationCount(uint16 MLTypeIndex,uint16 MLOperationSetIndex) const
```

Явное объявление · строки 288–288

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95352"></a>

## IMachineLearnedBehaviorExtReader::GetMLOperationType

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 289 · prototype

```
EMachineLearnedBehaviorOperationType IMachineLearnedBehaviorExtReader::GetMLOperationType(uint16 MLTypeIndex,uint16 MLOperationSetIndex,uint16 MLOperationIndex) const
```

Явное объявление · строки 289–289

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95353"></a>

## IMachineLearnedBehaviorExtReader::GetMLOperationParameters

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 290 · prototype

```
TArrayView<const uint32> IMachineLearnedBehaviorExtReader::GetMLOperationParameters(uint16 MLTypeIndex,uint16 MLOperationSetIndex,uint16 MLOperationIndex) const
```

Явное объявление · строки 290–290

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95354"></a>

## IMachineLearnedBehaviorExtReader::GetMLOperationDependencyOperationSetIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 291 · prototype

```
TArrayView<const uint16> IMachineLearnedBehaviorExtReader::GetMLOperationDependencyOperationSetIndices(uint16 MLTypeIndex,uint16 MLOperationSetIndex,uint16 MLOperationIndex) const
```

Явное объявление · строки 291–291

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95355"></a>

## IMachineLearnedBehaviorExtReader::GetMLOperationDependencyOperationIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 292 · prototype

```
TArrayView<const uint16> IMachineLearnedBehaviorExtReader::GetMLOperationDependencyOperationIndices(uint16 MLTypeIndex,uint16 MLOperationSetIndex,uint16 MLOperationIndex) const
```

Явное объявление · строки 292–292

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95356"></a>

## IMachineLearnedBehaviorExtReader::GetMLOperationIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 293 · prototype

```
uint16 IMachineLearnedBehaviorExtReader::GetMLOperationIndexListCount(uint16 MLTypeIndex,uint16 MLOperationSetIndex) const
```

Явное объявление · строки 293–293

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95357"></a>

## IMachineLearnedBehaviorExtReader::GetMLOperationIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 294 · prototype

```
TArrayView<const uint16> IMachineLearnedBehaviorExtReader::GetMLOperationIndicesForLOD(uint16 MLTypeIndex,uint16 MLOperationSetIndex,uint16 LOD) const
```

Явное объявление · строки 294–294

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95358"></a>

## IMachineLearnedBehaviorExtReader::GetMLJointsInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 295 · prototype

```
TArrayView<const uint16> IMachineLearnedBehaviorExtReader::GetMLJointsInputIndices() const
```

Явное объявление · строки 295–295

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95359"></a>

## IMachineLearnedBehaviorExtReader::GetMLJointsOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 296 · prototype

```
TArrayView<const uint16> IMachineLearnedBehaviorExtReader::GetMLJointsOutputIndices() const
```

Явное объявление · строки 296–296

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95360"></a>

## IMachineLearnedBehaviorExtReader::GetMLJointsParameterKeys

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 297 · prototype

```
TArrayView<const uint16> IMachineLearnedBehaviorExtReader::GetMLJointsParameterKeys() const
```

Явное объявление · строки 297–297

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95361"></a>

## IMachineLearnedBehaviorExtReader::GetMLJointsParameterValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 298 · prototype

```
TArrayView<const uint16> IMachineLearnedBehaviorExtReader::GetMLJointsParameterValues() const
```

Явное объявление · строки 298–298

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-95362"></a>

## IDNAReader::~IDNAReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReader.h, строка 308 · prototype

```
IDNAReader::~IDNAReader()
```

Явное объявление · строки 308–308

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-95363"></a>

## FDNAReader::FDNAReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 15 · prototype

```
FDNAReader::FDNAReader(TWrappedReader * Source,const FDNAConfig & InConfig)
```

[Разбор связанной реализации](symbols-0096.md#sym-95540)

<a id="sym-95364"></a>

## FDNAReader::~FDNAReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 16 · prototype

```
FDNAReader::~FDNAReader()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-95365"></a>

## FDNAReader::FDNAReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 18 · prototype

```
FDNAReader::FDNAReader(const FDNAReader &)
```

Явное объявление · строки 18–18

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-95366"></a>

## FDNAReader::operator =

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 19 · prototype

```
FDNAReader & FDNAReader::operator =(const FDNAReader &)
```

Явное объявление · строки 19–19

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-95367"></a>

## FDNAReader::FDNAReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 21 · prototype

```
FDNAReader::FDNAReader(FDNAReader &&)
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-95368"></a>

## FDNAReader::operator =

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 22 · prototype

```
FDNAReader & FDNAReader::operator =(FDNAReader &&)
```

Явное объявление · строки 22–22

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-95369"></a>

## FDNAReader::GetFileFormatGeneration

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 25 · prototype

```
uint16 FDNAReader::GetFileFormatGeneration() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95545)

Комментарий исходника

```
Header
```

<a id="sym-95370"></a>

## FDNAReader::GetFileFormatVersion

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 26 · prototype

```
uint16 FDNAReader::GetFileFormatVersion() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95546)

<a id="sym-95371"></a>

## FDNAReader::GetName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 28 · prototype

```
FString FDNAReader::GetName() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95547)

Комментарий исходника

```
Descriptor
```

<a id="sym-95372"></a>

## FDNAReader::GetArchetype

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 29 · prototype

```
EArchetype FDNAReader::GetArchetype() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95548)

<a id="sym-95373"></a>

## FDNAReader::GetGender

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 30 · prototype

```
EGender FDNAReader::GetGender() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95549)

<a id="sym-95374"></a>

## FDNAReader::GetAge

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 31 · prototype

```
uint16 FDNAReader::GetAge() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95550)

<a id="sym-95375"></a>

## FDNAReader::GetMetaDataCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 32 · prototype

```
uint32 FDNAReader::GetMetaDataCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95551)

<a id="sym-95376"></a>

## FDNAReader::GetMetaDataKey

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 33 · prototype

```
FString FDNAReader::GetMetaDataKey(uint32 Index) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95552)

<a id="sym-95377"></a>

## FDNAReader::GetMetaDataValue

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 34 · prototype

```
FString FDNAReader::GetMetaDataValue(const FString & Key) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95553)

<a id="sym-95378"></a>

## FDNAReader::GetTranslationUnit

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 35 · prototype

```
ETranslationUnit FDNAReader::GetTranslationUnit() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95554)

<a id="sym-95379"></a>

## FDNAReader::GetRotationUnit

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 36 · prototype

```
ERotationUnit FDNAReader::GetRotationUnit() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95555)

<a id="sym-95380"></a>

## FDNAReader::GetCoordinateSystem

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 37 · prototype

```
FCoordinateSystem FDNAReader::GetCoordinateSystem() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95556)

<a id="sym-95381"></a>

## FDNAReader::GetRotationSequence

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 38 · prototype

```
ERotationSequence FDNAReader::GetRotationSequence() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95557)

<a id="sym-95382"></a>

## FDNAReader::GetRotationSign

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 39 · prototype

```
FRotationSign FDNAReader::GetRotationSign() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95558)

<a id="sym-95383"></a>

## FDNAReader::GetFaceWindingOrder

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 40 · prototype

```
EFaceWindingOrder FDNAReader::GetFaceWindingOrder() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95560)

<a id="sym-95384"></a>

## FDNAReader::GetLODCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 41 · prototype

```
uint16 FDNAReader::GetLODCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95561)

<a id="sym-95385"></a>

## FDNAReader::GetDBMaxLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 42 · prototype

```
uint16 FDNAReader::GetDBMaxLOD() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95562)

<a id="sym-95386"></a>

## FDNAReader::GetDBComplexity

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 43 · prototype

```
FString FDNAReader::GetDBComplexity() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95563)

<a id="sym-95387"></a>

## FDNAReader::GetDBName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 44 · prototype

```
FString FDNAReader::GetDBName() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95564)

<a id="sym-95388"></a>

## FDNAReader::GetGUIControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 46 · prototype

```
uint16 FDNAReader::GetGUIControlCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95565)

Комментарий исходника

```
Definition
```

<a id="sym-95389"></a>

## FDNAReader::GetGUIControlName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 47 · prototype

```
FString FDNAReader::GetGUIControlName(uint16 Index) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95566)

<a id="sym-95390"></a>

## FDNAReader::GetRawControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 48 · prototype

```
uint16 FDNAReader::GetRawControlCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95567)

<a id="sym-95391"></a>

## FDNAReader::GetRawControlName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 49 · prototype

```
FString FDNAReader::GetRawControlName(uint16 Index) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95568)

<a id="sym-95392"></a>

## FDNAReader::GetJointCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 50 · prototype

```
uint16 FDNAReader::GetJointCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95569)

<a id="sym-95393"></a>

## FDNAReader::GetJointName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 51 · prototype

```
FString FDNAReader::GetJointName(uint16 Index) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95570)

<a id="sym-95394"></a>

## FDNAReader::GetJointIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 52 · prototype

```
uint16 FDNAReader::GetJointIndexListCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95571)

<a id="sym-95395"></a>

## FDNAReader::GetJointIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 53 · prototype

```
TArrayView<const uint16> FDNAReader::GetJointIndicesForLOD(uint16 LOD) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95572)

<a id="sym-95396"></a>

## FDNAReader::GetJointParentIndex

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 54 · prototype

```
uint16 FDNAReader::GetJointParentIndex(uint16 Index) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95573)

<a id="sym-95397"></a>

## FDNAReader::GetBlendShapeChannelCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 55 · prototype

```
uint16 FDNAReader::GetBlendShapeChannelCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95574)

<a id="sym-95398"></a>

## FDNAReader::GetBlendShapeChannelName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 56 · prototype

```
FString FDNAReader::GetBlendShapeChannelName(uint16 Index) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95575)

<a id="sym-95399"></a>

## FDNAReader::GetBlendShapeChannelIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 57 · prototype

```
uint16 FDNAReader::GetBlendShapeChannelIndexListCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95576)

<a id="sym-95400"></a>

## FDNAReader::GetBlendShapeChannelIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 58 · prototype

```
TArrayView<const uint16> FDNAReader::GetBlendShapeChannelIndicesForLOD(uint16 LOD) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95577)

<a id="sym-95401"></a>

## FDNAReader::GetAnimatedMapCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 59 · prototype

```
uint16 FDNAReader::GetAnimatedMapCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95578)

<a id="sym-95402"></a>

## FDNAReader::GetAnimatedMapName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 60 · prototype

```
FString FDNAReader::GetAnimatedMapName(uint16 Index) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95579)

<a id="sym-95403"></a>

## FDNAReader::GetAnimatedMapIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 61 · prototype

```
uint16 FDNAReader::GetAnimatedMapIndexListCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95580)

<a id="sym-95404"></a>

## FDNAReader::GetAnimatedMapIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 62 · prototype

```
TArrayView<const uint16> FDNAReader::GetAnimatedMapIndicesForLOD(uint16 LOD) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95581)

<a id="sym-95405"></a>

## FDNAReader::GetMeshCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 63 · prototype

```
uint16 FDNAReader::GetMeshCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95582)

<a id="sym-95406"></a>

## FDNAReader::GetMeshName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 64 · prototype

```
FString FDNAReader::GetMeshName(uint16 Index) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95583)

<a id="sym-95407"></a>

## FDNAReader::GetMeshIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 65 · prototype

```
uint16 FDNAReader::GetMeshIndexListCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95584)

<a id="sym-95408"></a>

## FDNAReader::GetMeshIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 66 · prototype

```
TArrayView<const uint16> FDNAReader::GetMeshIndicesForLOD(uint16 LOD) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95585)

<a id="sym-95409"></a>

## FDNAReader::GetMeshBlendShapeChannelMappingCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 67 · prototype

```
uint16 FDNAReader::GetMeshBlendShapeChannelMappingCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95586)

<a id="sym-95410"></a>

## FDNAReader::GetMeshBlendShapeChannelMapping

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 68 · prototype

```
FMeshBlendShapeChannelMapping FDNAReader::GetMeshBlendShapeChannelMapping(uint16 Index) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95587)

<a id="sym-95411"></a>

## FDNAReader::GetMeshBlendShapeChannelMappingIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 69 · prototype

```
TArrayView<const uint16> FDNAReader::GetMeshBlendShapeChannelMappingIndicesForLOD(uint16 LOD) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95588)

<a id="sym-95412"></a>

## FDNAReader::GetNeutralJointTranslation

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 70 · prototype

```
FVector FDNAReader::GetNeutralJointTranslation(uint16 Index) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95589)

<a id="sym-95413"></a>

## FDNAReader::GetNeutralJointRotation

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 71 · prototype

```
FVector FDNAReader::GetNeutralJointRotation(uint16 Index) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95590)

<a id="sym-95414"></a>

## FDNAReader::GetGUIToRawInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 73 · prototype

```
TArrayView<const uint16> FDNAReader::GetGUIToRawInputIndices() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95591)

Комментарий исходника

```
Behavior
```

<a id="sym-95415"></a>

## FDNAReader::GetGUIToRawOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 74 · prototype

```
TArrayView<const uint16> FDNAReader::GetGUIToRawOutputIndices() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95592)

<a id="sym-95416"></a>

## FDNAReader::GetGUIToRawFromValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 75 · prototype

```
TArrayView<const float> FDNAReader::GetGUIToRawFromValues() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95593)

<a id="sym-95417"></a>

## FDNAReader::GetGUIToRawToValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 76 · prototype

```
TArrayView<const float> FDNAReader::GetGUIToRawToValues() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95594)

<a id="sym-95418"></a>

## FDNAReader::GetGUIToRawSlopeValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 77 · prototype

```
TArrayView<const float> FDNAReader::GetGUIToRawSlopeValues() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95595)

<a id="sym-95419"></a>

## FDNAReader::GetGUIToRawCutValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 78 · prototype

```
TArrayView<const float> FDNAReader::GetGUIToRawCutValues() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95596)

<a id="sym-95420"></a>

## FDNAReader::GetPSDCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 79 · prototype

```
uint16 FDNAReader::GetPSDCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95597)

<a id="sym-95421"></a>

## FDNAReader::GetPSDRowIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 80 · prototype

```
TArrayView<const uint16> FDNAReader::GetPSDRowIndices() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95598)

<a id="sym-95422"></a>

## FDNAReader::GetPSDColumnIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 81 · prototype

```
TArrayView<const uint16> FDNAReader::GetPSDColumnIndices() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95599)

<a id="sym-95423"></a>

## FDNAReader::GetPSDValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 82 · prototype

```
TArrayView<const float> FDNAReader::GetPSDValues() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95600)

<a id="sym-95424"></a>

## FDNAReader::GetJointRowCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 83 · prototype

```
uint16 FDNAReader::GetJointRowCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95601)

<a id="sym-95425"></a>

## FDNAReader::GetJointColumnCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 84 · prototype

```
uint16 FDNAReader::GetJointColumnCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95602)

<a id="sym-95426"></a>

## FDNAReader::GetJointVariableAttributeIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 85 · prototype

```
TArrayView<const uint16> FDNAReader::GetJointVariableAttributeIndices(uint16 LOD) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95603)

<a id="sym-95427"></a>

## FDNAReader::GetJointGroupCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 86 · prototype

```
uint16 FDNAReader::GetJointGroupCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95604)

<a id="sym-95428"></a>

## FDNAReader::GetJointGroupLODs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 87 · prototype

```
TArrayView<const uint16> FDNAReader::GetJointGroupLODs(uint16 JointGroupIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95605)

<a id="sym-95429"></a>

## FDNAReader::GetJointGroupInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 88 · prototype

```
TArrayView<const uint16> FDNAReader::GetJointGroupInputIndices(uint16 JointGroupIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95606)

<a id="sym-95430"></a>

## FDNAReader::GetJointGroupOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 89 · prototype

```
TArrayView<const uint16> FDNAReader::GetJointGroupOutputIndices(uint16 JointGroupIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95607)

<a id="sym-95431"></a>

## FDNAReader::GetJointGroupValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 90 · prototype

```
TArrayView<const float> FDNAReader::GetJointGroupValues(uint16 JointGroupIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95608)

<a id="sym-95432"></a>

## FDNAReader::GetJointGroupJointIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 91 · prototype

```
TArrayView<const uint16> FDNAReader::GetJointGroupJointIndices(uint16 JointGroupIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95609)

<a id="sym-95433"></a>

## FDNAReader::GetBlendShapeChannelLODs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 92 · prototype

```
TArrayView<const uint16> FDNAReader::GetBlendShapeChannelLODs() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95610)

<a id="sym-95434"></a>

## FDNAReader::GetBlendShapeChannelOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 93 · prototype

```
TArrayView<const uint16> FDNAReader::GetBlendShapeChannelOutputIndices() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95611)

<a id="sym-95435"></a>

## FDNAReader::GetBlendShapeChannelInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 94 · prototype

```
TArrayView<const uint16> FDNAReader::GetBlendShapeChannelInputIndices() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95612)

<a id="sym-95436"></a>

## FDNAReader::GetAnimatedMapLODs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 95 · prototype

```
TArrayView<const uint16> FDNAReader::GetAnimatedMapLODs() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95613)

<a id="sym-95437"></a>

## FDNAReader::GetAnimatedMapInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 96 · prototype

```
TArrayView<const uint16> FDNAReader::GetAnimatedMapInputIndices() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95614)

<a id="sym-95438"></a>

## FDNAReader::GetAnimatedMapOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 97 · prototype

```
TArrayView<const uint16> FDNAReader::GetAnimatedMapOutputIndices() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95615)

<a id="sym-95439"></a>

## FDNAReader::GetAnimatedMapFromValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 98 · prototype

```
TArrayView<const float> FDNAReader::GetAnimatedMapFromValues() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95616)

<a id="sym-95440"></a>

## FDNAReader::GetAnimatedMapToValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 99 · prototype

```
TArrayView<const float> FDNAReader::GetAnimatedMapToValues() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95617)

<a id="sym-95441"></a>

## FDNAReader::GetAnimatedMapSlopeValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 100 · prototype

```
TArrayView<const float> FDNAReader::GetAnimatedMapSlopeValues() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95618)

<a id="sym-95442"></a>

## FDNAReader::GetAnimatedMapCutValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 101 · prototype

```
TArrayView<const float> FDNAReader::GetAnimatedMapCutValues() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95619)

<a id="sym-95443"></a>

## FDNAReader::GetVertexPositionCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 103 · prototype

```
uint32 FDNAReader::GetVertexPositionCount(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95620)

Комментарий исходника

```
Geometry
```

<a id="sym-95444"></a>

## FDNAReader::GetVertexPosition

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 104 · prototype

```
FVector FDNAReader::GetVertexPosition(uint16 MeshIndex,uint32 VertexIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95621)

<a id="sym-95445"></a>

## FDNAReader::GetVertexPositionXs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 105 · prototype

```
TArrayView<const float> FDNAReader::GetVertexPositionXs(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95622)

<a id="sym-95446"></a>

## FDNAReader::GetVertexPositionYs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 106 · prototype

```
TArrayView<const float> FDNAReader::GetVertexPositionYs(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95623)

<a id="sym-95447"></a>

## FDNAReader::GetVertexPositionZs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 107 · prototype

```
TArrayView<const float> FDNAReader::GetVertexPositionZs(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95624)

<a id="sym-95448"></a>

## FDNAReader::GetVertexTextureCoordinateCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 108 · prototype

```
uint32 FDNAReader::GetVertexTextureCoordinateCount(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95625)

<a id="sym-95449"></a>

## FDNAReader::GetVertexTextureCoordinate

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 109 · prototype

```
FTextureCoordinate FDNAReader::GetVertexTextureCoordinate(uint16 MeshIndex,uint32 TextureCoordinateIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95626)

<a id="sym-95450"></a>

## FDNAReader::GetVertexNormalCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 110 · prototype

```
uint32 FDNAReader::GetVertexNormalCount(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95627)

<a id="sym-95451"></a>

## FDNAReader::GetVertexNormal

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 111 · prototype

```
FVector FDNAReader::GetVertexNormal(uint16 MeshIndex,uint32 NormalIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95628)

<a id="sym-95452"></a>

## FDNAReader::GetFaceCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 112 · prototype

```
uint32 FDNAReader::GetFaceCount(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95629)

<a id="sym-95453"></a>

## FDNAReader::GetFaceVertexLayoutIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 113 · prototype

```
TArrayView<const uint32> FDNAReader::GetFaceVertexLayoutIndices(uint16 MeshIndex,uint32 FaceIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95630)

<a id="sym-95454"></a>

## FDNAReader::GetVertexLayoutCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 114 · prototype

```
uint32 FDNAReader::GetVertexLayoutCount(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95631)

<a id="sym-95455"></a>

## FDNAReader::GetVertexLayout

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 115 · prototype

```
FVertexLayout FDNAReader::GetVertexLayout(uint16 MeshIndex,uint32 LayoutIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95632)

<a id="sym-95456"></a>

## FDNAReader::GetMaximumInfluencePerVertex

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 116 · prototype

```
uint16 FDNAReader::GetMaximumInfluencePerVertex(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95633)

<a id="sym-95457"></a>

## FDNAReader::GetSkinWeightsCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 117 · prototype

```
uint32 FDNAReader::GetSkinWeightsCount(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95634)

<a id="sym-95458"></a>

## FDNAReader::GetSkinWeightsValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 118 · prototype

```
TArrayView<const float> FDNAReader::GetSkinWeightsValues(uint16 MeshIndex,uint32 VertexIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95635)

<a id="sym-95459"></a>

## FDNAReader::GetSkinWeightsJointIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 119 · prototype

```
TArrayView<const uint16> FDNAReader::GetSkinWeightsJointIndices(uint16 MeshIndex,uint32 VertexIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95636)

<a id="sym-95460"></a>

## FDNAReader::GetBlendShapeTargetCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 120 · prototype

```
uint16 FDNAReader::GetBlendShapeTargetCount(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95637)

<a id="sym-95461"></a>

## FDNAReader::GetBlendShapeChannelIndex

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 121 · prototype

```
uint16 FDNAReader::GetBlendShapeChannelIndex(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95638)

<a id="sym-95462"></a>

## FDNAReader::GetBlendShapeTargetDeltaCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 122 · prototype

```
uint32 FDNAReader::GetBlendShapeTargetDeltaCount(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95639)

<a id="sym-95463"></a>

## FDNAReader::GetBlendShapeTargetDelta

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 123 · prototype

```
FVector FDNAReader::GetBlendShapeTargetDelta(uint16 MeshIndex,uint16 BlendShapeTargetIndex,uint32 DeltaIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95640)

<a id="sym-95464"></a>

## FDNAReader::GetBlendShapeTargetDeltaXs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 124 · prototype

```
TArrayView<const float> FDNAReader::GetBlendShapeTargetDeltaXs(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95641)

<a id="sym-95465"></a>

## FDNAReader::GetBlendShapeTargetDeltaYs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 125 · prototype

```
TArrayView<const float> FDNAReader::GetBlendShapeTargetDeltaYs(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95642)

<a id="sym-95466"></a>

## FDNAReader::GetBlendShapeTargetDeltaZs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 126 · prototype

```
TArrayView<const float> FDNAReader::GetBlendShapeTargetDeltaZs(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95643)

<a id="sym-95467"></a>

## FDNAReader::GetBlendShapeTargetVertexIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 127 · prototype

```
TArrayView<const uint32> FDNAReader::GetBlendShapeTargetVertexIndices(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95644)

<a id="sym-95468"></a>

## FDNAReader::GetMLControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 129 · prototype

```
uint16 FDNAReader::GetMLControlCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95645)

Комментарий исходника

```
Machine Learned Behavior
```

<a id="sym-95469"></a>

## FDNAReader::GetMLControlName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 130 · prototype

```
FString FDNAReader::GetMLControlName(uint16 Index) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95646)

<a id="sym-95470"></a>

## FDNAReader::GetNeuralNetworkCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 131 · prototype

```
uint16 FDNAReader::GetNeuralNetworkCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95647)

<a id="sym-95471"></a>

## FDNAReader::GetNeuralNetworkIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 132 · prototype

```
uint16 FDNAReader::GetNeuralNetworkIndexListCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95648)

<a id="sym-95472"></a>

## FDNAReader::GetNeuralNetworkIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 133 · prototype

```
TArrayView<const uint16> FDNAReader::GetNeuralNetworkIndicesForLOD(uint16 LOD) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95649)

<a id="sym-95473"></a>

## FDNAReader::GetMeshRegionCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 134 · prototype

```
uint16 FDNAReader::GetMeshRegionCount(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95650)

<a id="sym-95474"></a>

## FDNAReader::GetMeshRegionName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 135 · prototype

```
FString FDNAReader::GetMeshRegionName(uint16 MeshIndex,uint16 RegionIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95651)

<a id="sym-95475"></a>

## FDNAReader::GetNeuralNetworkIndicesForMeshRegion

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 136 · prototype

```
TArrayView<const uint16> FDNAReader::GetNeuralNetworkIndicesForMeshRegion(uint16 MeshIndex,uint16 RegionIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95652)

<a id="sym-95476"></a>

## FDNAReader::GetNeuralNetworkInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 137 · prototype

```
TArrayView<const uint16> FDNAReader::GetNeuralNetworkInputIndices(uint16 NetIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95653)

<a id="sym-95477"></a>

## FDNAReader::GetNeuralNetworkOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 138 · prototype

```
TArrayView<const uint16> FDNAReader::GetNeuralNetworkOutputIndices(uint16 NetIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95654)

<a id="sym-95478"></a>

## FDNAReader::GetNeuralNetworkLayerCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 139 · prototype

```
uint16 FDNAReader::GetNeuralNetworkLayerCount(uint16 NetIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95655)

<a id="sym-95479"></a>

## FDNAReader::GetNeuralNetworkLayerActivationFunction

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 140 · prototype

```
EActivationFunction FDNAReader::GetNeuralNetworkLayerActivationFunction(uint16 NetIndex,uint16 LayerIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95656)

<a id="sym-95480"></a>

## FDNAReader::GetNeuralNetworkLayerActivationFunctionParameters

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 141 · prototype

```
TArrayView<const float> FDNAReader::GetNeuralNetworkLayerActivationFunctionParameters(uint16 NetIndex,uint16 LayerIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95657)

<a id="sym-95481"></a>

## FDNAReader::GetNeuralNetworkLayerBiases

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 142 · prototype

```
TArrayView<const float> FDNAReader::GetNeuralNetworkLayerBiases(uint16 NetIndex,uint16 LayerIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95658)

<a id="sym-95482"></a>

## FDNAReader::GetNeuralNetworkLayerWeights

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 143 · prototype

```
TArrayView<const float> FDNAReader::GetNeuralNetworkLayerWeights(uint16 NetIndex,uint16 LayerIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95659)

<a id="sym-95483"></a>

## FDNAReader::GetJointTranslationRepresentation

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 145 · prototype

```
ETranslationRepresentation FDNAReader::GetJointTranslationRepresentation(uint16 JointIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95660)

Комментарий исходника

```
JointBehaviorMetadataReader
```

<a id="sym-95484"></a>

## FDNAReader::GetJointRotationRepresentation

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 146 · prototype

```
ERotationRepresentation FDNAReader::GetJointRotationRepresentation(uint16 JointIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95661)

<a id="sym-95485"></a>

## FDNAReader::GetJointScaleRepresentation

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 147 · prototype

```
EScaleRepresentation FDNAReader::GetJointScaleRepresentation(uint16 JointIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95662)

<a id="sym-95486"></a>

## FDNAReader::GetRBFPoseCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 149 · prototype

```
uint16 FDNAReader::GetRBFPoseCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95663)

Комментарий исходника

```
RBFBehavior
```

<a id="sym-95487"></a>

## FDNAReader::GetRBFPoseName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 150 · prototype

```
FString FDNAReader::GetRBFPoseName(uint16 PoseIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95664)

<a id="sym-95488"></a>

## FDNAReader::GetRBFPoseJointOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 151 · prototype

```
TArrayView<const uint16> FDNAReader::GetRBFPoseJointOutputIndices(uint16 PoseIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95665)

<a id="sym-95489"></a>

## FDNAReader::GetRBFPoseBlendShapeChannelOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 152 · prototype

```
TArrayView<const uint16> FDNAReader::GetRBFPoseBlendShapeChannelOutputIndices(uint16 PoseIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95666)

<a id="sym-95490"></a>

## FDNAReader::GetRBFPoseAnimatedMapOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 153 · prototype

```
TArrayView<const uint16> FDNAReader::GetRBFPoseAnimatedMapOutputIndices(uint16 PoseIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95667)

<a id="sym-95491"></a>

## FDNAReader::GetRBFPoseJointOutputValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 154 · prototype

```
TArrayView<const float> FDNAReader::GetRBFPoseJointOutputValues(uint16 PoseIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95668)

<a id="sym-95492"></a>

## FDNAReader::GetRBFPoseScale

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 155 · prototype

```
float FDNAReader::GetRBFPoseScale(uint16 PoseIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95669)

<a id="sym-95493"></a>

## FDNAReader::GetRBFPoseControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 156 · prototype

```
uint16 FDNAReader::GetRBFPoseControlCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95670)

<a id="sym-95494"></a>

## FDNAReader::GetRBFPoseControlName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 157 · prototype

```
FString FDNAReader::GetRBFPoseControlName(uint16 PoseControlIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95671)

<a id="sym-95495"></a>

## FDNAReader::GetRBFPoseInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 158 · prototype

```
TArrayView<const uint16> FDNAReader::GetRBFPoseInputControlIndices(uint16 PoseIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95672)

<a id="sym-95496"></a>

## FDNAReader::GetRBFPoseOutputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 159 · prototype

```
TArrayView<const uint16> FDNAReader::GetRBFPoseOutputControlIndices(uint16 PoseIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95673)

<a id="sym-95497"></a>

## FDNAReader::GetRBFPoseOutputControlWeights

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 160 · prototype

```
TArrayView<const float> FDNAReader::GetRBFPoseOutputControlWeights(uint16 PoseIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95674)

<a id="sym-95498"></a>

## FDNAReader::GetRBFSolverCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 161 · prototype

```
uint16 FDNAReader::GetRBFSolverCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95675)

<a id="sym-95499"></a>

## FDNAReader::GetRBFSolverIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 162 · prototype

```
uint16 FDNAReader::GetRBFSolverIndexListCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95676)

<a id="sym-95500"></a>

## FDNAReader::GetRBFSolverIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 163 · prototype

```
TArrayView<const uint16> FDNAReader::GetRBFSolverIndicesForLOD(uint16 LOD) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95677)

<a id="sym-95501"></a>

## FDNAReader::GetRBFSolverName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 164 · prototype

```
FString FDNAReader::GetRBFSolverName(uint16 SolverIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95678)

<a id="sym-95502"></a>

## FDNAReader::GetRBFSolverRawControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 165 · prototype

```
TArrayView<const uint16> FDNAReader::GetRBFSolverRawControlIndices(uint16 SolverIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95679)

<a id="sym-95503"></a>

## FDNAReader::GetRBFSolverPoseIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 166 · prototype

```
TArrayView<const uint16> FDNAReader::GetRBFSolverPoseIndices(uint16 SolverIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95680)

<a id="sym-95504"></a>

## FDNAReader::GetRBFSolverRawControlValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 167 · prototype

```
TArrayView<const float> FDNAReader::GetRBFSolverRawControlValues(uint16 SolverIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95681)

<a id="sym-95505"></a>

## FDNAReader::GetRBFSolverType

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 168 · prototype

```
ERBFSolverType FDNAReader::GetRBFSolverType(uint16 SolverIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95682)

<a id="sym-95506"></a>

## FDNAReader::GetRBFSolverRadius

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 169 · prototype

```
float FDNAReader::GetRBFSolverRadius(uint16 SolverIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95683)

<a id="sym-95507"></a>

## FDNAReader::GetRBFSolverAutomaticRadius

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 170 · prototype

```
EAutomaticRadius FDNAReader::GetRBFSolverAutomaticRadius(uint16 SolverIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95684)

<a id="sym-95508"></a>

## FDNAReader::GetRBFSolverWeightThreshold

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 171 · prototype

```
float FDNAReader::GetRBFSolverWeightThreshold(uint16 SolverIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95685)

<a id="sym-95509"></a>

## FDNAReader::GetRBFSolverDistanceMethod

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 172 · prototype

```
ERBFDistanceMethod FDNAReader::GetRBFSolverDistanceMethod(uint16 SolverIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95686)

<a id="sym-95510"></a>

## FDNAReader::GetRBFSolverNormalizeMethod

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 173 · prototype

```
ERBFNormalizeMethod FDNAReader::GetRBFSolverNormalizeMethod(uint16 SolverIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95687)

<a id="sym-95511"></a>

## FDNAReader::GetRBFSolverFunctionType

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 174 · prototype

```
ERBFFunctionType FDNAReader::GetRBFSolverFunctionType(uint16 SolverIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95688)

<a id="sym-95512"></a>

## FDNAReader::GetRBFSolverTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 175 · prototype

```
ETwistAxis FDNAReader::GetRBFSolverTwistAxis(uint16 SolverIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95689)

<a id="sym-95513"></a>

## FDNAReader::GetTwistCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 177 · prototype

```
uint16 FDNAReader::GetTwistCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95690)

Комментарий исходника

```
TwistSwingBehavior
```

<a id="sym-95514"></a>

## FDNAReader::GetTwistSetupTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 178 · prototype

```
ETwistAxis FDNAReader::GetTwistSetupTwistAxis(uint16 TwistIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95691)

<a id="sym-95515"></a>

## FDNAReader::GetTwistInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 179 · prototype

```
TArrayView<const uint16> FDNAReader::GetTwistInputControlIndices(uint16 TwistIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95692)

<a id="sym-95516"></a>

## FDNAReader::GetTwistOutputJointIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 180 · prototype

```
TArrayView<const uint16> FDNAReader::GetTwistOutputJointIndices(uint16 TwistIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95693)

<a id="sym-95517"></a>

## FDNAReader::GetTwistBlendWeights

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 181 · prototype

```
TArrayView<const float> FDNAReader::GetTwistBlendWeights(uint16 TwistIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95694)

<a id="sym-95518"></a>

## FDNAReader::GetSwingCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 182 · prototype

```
uint16 FDNAReader::GetSwingCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95695)

<a id="sym-95519"></a>

## FDNAReader::GetSwingSetupTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 183 · prototype

```
ETwistAxis FDNAReader::GetSwingSetupTwistAxis(uint16 SwingIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95696)

<a id="sym-95520"></a>

## FDNAReader::GetSwingInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 184 · prototype

```
TArrayView<const uint16> FDNAReader::GetSwingInputControlIndices(uint16 SwingIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95697)

<a id="sym-95521"></a>

## FDNAReader::GetSwingOutputJointIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 185 · prototype

```
TArrayView<const uint16> FDNAReader::GetSwingOutputJointIndices(uint16 SwingIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95698)

<a id="sym-95522"></a>

## FDNAReader::GetSwingBlendWeights

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 186 · prototype

```
TArrayView<const float> FDNAReader::GetSwingBlendWeights(uint16 SwingIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95699)

<a id="sym-95523"></a>

## FDNAReader::GetMLTypeCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 188 · prototype

```
uint16 FDNAReader::GetMLTypeCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95700)

Комментарий исходника

```
MachineLearnedBehaviorExtReader
```

<a id="sym-95524"></a>

## FDNAReader::GetMLOperationSetCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 189 · prototype

```
uint16 FDNAReader::GetMLOperationSetCount(uint16 MLTypeIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95701)

<a id="sym-95525"></a>

## FDNAReader::GetMLOperationCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 190 · prototype

```
uint16 FDNAReader::GetMLOperationCount(uint16 MLTypeIndex,uint16 MLOperationSetIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95702)

<a id="sym-95526"></a>

## FDNAReader::GetMLOperationType

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 191 · prototype

```
EMachineLearnedBehaviorOperationType FDNAReader::GetMLOperationType(uint16 MLTypeIndex,uint16 MLOperationSetIndex,uint16 MLOperationIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95703)

<a id="sym-95527"></a>

## FDNAReader::GetMLOperationParameters

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 192 · prototype

```
TArrayView<const uint32> FDNAReader::GetMLOperationParameters(uint16 MLTypeIndex,uint16 MLOperationSetIndex,uint16 MLOperationIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95704)

<a id="sym-95528"></a>

## FDNAReader::GetMLOperationDependencyOperationSetIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 193 · prototype

```
TArrayView<const uint16> FDNAReader::GetMLOperationDependencyOperationSetIndices(uint16 MLTypeIndex,uint16 MLOperationSetIndex,uint16 MLOperationIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95705)

<a id="sym-95529"></a>

## FDNAReader::GetMLOperationDependencyOperationIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 194 · prototype

```
TArrayView<const uint16> FDNAReader::GetMLOperationDependencyOperationIndices(uint16 MLTypeIndex,uint16 MLOperationSetIndex,uint16 MLOperationIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95706)

<a id="sym-95530"></a>

## FDNAReader::GetMLOperationIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 195 · prototype

```
uint16 FDNAReader::GetMLOperationIndexListCount(uint16 MLTypeIndex,uint16 MLOperationSetIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95707)

<a id="sym-95531"></a>

## FDNAReader::GetMLOperationIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 196 · prototype

```
TArrayView<const uint16> FDNAReader::GetMLOperationIndicesForLOD(uint16 MLTypeIndex,uint16 MLOperationSetIndex,uint16 LOD) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95708)

<a id="sym-95532"></a>

## FDNAReader::GetMLJointsInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 197 · prototype

```
TArrayView<const uint16> FDNAReader::GetMLJointsInputIndices() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95709)

<a id="sym-95533"></a>

## FDNAReader::GetMLJointsOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 198 · prototype

```
TArrayView<const uint16> FDNAReader::GetMLJointsOutputIndices() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95710)

<a id="sym-95534"></a>

## FDNAReader::GetMLJointsParameterKeys

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 199 · prototype

```
TArrayView<const uint16> FDNAReader::GetMLJointsParameterKeys() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95711)

<a id="sym-95535"></a>

## FDNAReader::GetMLJointsParameterValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 200 · prototype

```
TArrayView<const uint16> FDNAReader::GetMLJointsParameterValues() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95712)

<a id="sym-95536"></a>

## FDNAReader::Unload

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 202 · prototype

```
void FDNAReader::Unload(EDNADataLayer Layer)
```

[Разбор связанной реализации](symbols-0096.md#sym-95543)

<a id="sym-95537"></a>

## FDNAReader::GetConfig

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 204 · prototype

```
const FDNAConfig & FDNAReader::GetConfig() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95541)

<a id="sym-95538"></a>

## FDNAReader::Unwrap

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 207 · prototype

```
dna::Reader * FDNAReader::Unwrap() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95542)

<a id="sym-95539"></a>

## FDNAReader::FWrappedReaderDeleter::operator ()

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 214 · prototype

```
void FDNAReader::FWrappedReaderDeleter::operator ()(TWrappedReader * Pointer)
```

[Разбор связанной реализации](symbols-0096.md#sym-95544)

<a id="sym-95540"></a>

## FDNAReader::FDNAReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 221 · function

```
FDNAReader::FDNAReader(TWrappedReader * Source,const FDNAConfig & InConfig)
```

AST · строки 221–226

```
221 Инициализирует — : MemoryResource{FMemoryResource::SharedInstance()}, ReaderPtr{Source}, Config{InConfig}
225 Пустое тело функции.
```

<a id="sym-95541"></a>

## FDNAReader::GetConfig

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 229 · function

```
const FDNAConfig & FDNAReader::GetConfig() const
```

Границы Ctags · строки 229–232

```
231 Возвращает Config
```

<a id="sym-95542"></a>

## FDNAReader::Unwrap

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 235 · function

```
dna::Reader * FDNAReader::Unwrap() const
```

Возвращает результат ReaderPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–238

```
237 Возвращает ReaderPtr.Get()
```

<a id="sym-95543"></a>

## FDNAReader::Unload

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 241 · function

```
void FDNAReader::Unload(EDNADataLayer Layer)
```

AST · строки 241–244

```
243 Вызывает ReaderPtr->unload(CalculateDNADataLayerBitmask(Layer))
```

<a id="sym-95544"></a>

## FDNAReader::FWrappedReaderDeleter::operator ()

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 247 · function

```
void FDNAReader::FWrappedReaderDeleter::operator ()(TWrappedReader * Pointer)
```

Границы Ctags · строки 247–253

```
249 Если (Pointer != nullptr)
251   Вызывает TWrappedReader::destroy(Pointer)
```

<a id="sym-95545"></a>

## FDNAReader::GetFileFormatGeneration

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 256 · function

```
uint16 FDNAReader::GetFileFormatGeneration() const
```

Возвращает результат ReaderPtr->getFileFormatGeneration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–259

```
258 Возвращает ReaderPtr->getFileFormatGeneration()
```

<a id="sym-95546"></a>

## FDNAReader::GetFileFormatVersion

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 262 · function

```
uint16 FDNAReader::GetFileFormatVersion() const
```

Возвращает результат ReaderPtr->getFileFormatVersion без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–265

```
264 Возвращает ReaderPtr->getFileFormatVersion()
```

<a id="sym-95547"></a>

## FDNAReader::GetName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 268 · function

```
FString FDNAReader::GetName() const
```

AST · строки 268–271

```
270 Возвращает FString(ANSI_TO_TCHAR(ReaderPtr->getName().data()))
```

<a id="sym-95548"></a>

## FDNAReader::GetArchetype

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 274 · function

```
EArchetype FDNAReader::GetArchetype() const
```

AST · строки 274–277

```
276 Возвращает static_cast<EArchetype>(ReaderPtr->getArchetype())
```

<a id="sym-95549"></a>

## FDNAReader::GetGender

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 280 · function

```
EGender FDNAReader::GetGender() const
```

AST · строки 280–283

```
282 Возвращает static_cast<EGender>(ReaderPtr->getGender())
```

<a id="sym-95550"></a>

## FDNAReader::GetAge

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 286 · function

```
uint16 FDNAReader::GetAge() const
```

Возвращает результат ReaderPtr->getAge без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–289

```
288 Возвращает ReaderPtr->getAge()
```

<a id="sym-95551"></a>

## FDNAReader::GetMetaDataCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 292 · function

```
uint32 FDNAReader::GetMetaDataCount() const
```

Возвращает результат ReaderPtr->getMetaDataCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–295

```
294 Возвращает ReaderPtr->getMetaDataCount()
```

<a id="sym-95552"></a>

## FDNAReader::GetMetaDataKey

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 298 · function

```
FString FDNAReader::GetMetaDataKey(uint32 Index) const
```

AST · строки 298–301

```
300 Возвращает FString(ANSI_TO_TCHAR(ReaderPtr->getMetaDataKey(Index).data()))
```

<a id="sym-95553"></a>

## FDNAReader::GetMetaDataValue

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 304 · function

```
FString FDNAReader::GetMetaDataValue(const FString & Key) const
```

AST · строки 304–307

```
306 Возвращает FString(ANSI_TO_TCHAR(ReaderPtr->getMetaDataValue(TCHAR_TO_ANSI(*Key)).data()))
```

<a id="sym-95554"></a>

## FDNAReader::GetTranslationUnit

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 310 · function

```
ETranslationUnit FDNAReader::GetTranslationUnit() const
```

AST · строки 310–313

```
312 Возвращает static_cast<ETranslationUnit>(ReaderPtr->getTranslationUnit())
```

<a id="sym-95555"></a>

## FDNAReader::GetRotationUnit

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 316 · function

```
ERotationUnit FDNAReader::GetRotationUnit() const
```

AST · строки 316–319

```
318 Возвращает static_cast<ERotationUnit>(ReaderPtr->getRotationUnit())
```

<a id="sym-95556"></a>

## FDNAReader::GetCoordinateSystem

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 322 · function

```
FCoordinateSystem FDNAReader::GetCoordinateSystem() const
```

AST · строки 322–331

```
324 Объявляет — const auto System = ReaderPtr->getCoordinateSystem();
325 Возвращает FCoordinateSystem { static_cast<EDirection>(System.x), static_cast<EDirection>(System.y), static_cast<EDirection>(System.z) }
```

<a id="sym-95557"></a>

## FDNAReader::GetRotationSequence

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 334 · function

```
ERotationSequence FDNAReader::GetRotationSequence() const
```

AST · строки 334–337

```
336 Возвращает static_cast<ERotationSequence>(ReaderPtr->getRotationSequence())
```

<a id="sym-95558"></a>

## FDNAReader::GetRotationSign

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 340 · function

```
FRotationSign FDNAReader::GetRotationSign() const
```

AST · строки 340–348

```
342 Объявляет — const auto ConvertRotationDir = [](dna::RotationDirection RotationDir) { return RotationDir == dna::RotationDirection::negative ? ERotationDirection::Negative : ERotationDirection::Positive; };
346 Объявляет — const dna::RotationSign RotationSigns = ReaderPtr->getRotationSign();
347 Возвращает FRotationSign{ ConvertRotationDir(RotationSigns.x), ConvertRotationDir(RotationSigns.y), ConvertRotationDir(RotationSigns.z) }
```

<a id="sym-95559"></a>

## FDNAReader::GetRotationSign::__anonc14f02140102

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 343 · function

```
FDNAReader::GetRotationSign::__anonc14f02140102(dna::RotationDirection RotationDir)
```

Лямбда AST · строки 343–345

```
342 Захват лямбды — []
344 Возвращает RotationDir == dna::RotationDirection::negative ? ERotationDirection::Negative : ERotationDirection::Positive
```

<a id="sym-95560"></a>

## FDNAReader::GetFaceWindingOrder

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 351 · function

```
EFaceWindingOrder FDNAReader::GetFaceWindingOrder() const
```

AST · строки 351–354

```
353 Возвращает static_cast<EFaceWindingOrder>(ReaderPtr->getFaceWindingOrder())
```

<a id="sym-95561"></a>

## FDNAReader::GetLODCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 357 · function

```
uint16 FDNAReader::GetLODCount() const
```

Возвращает результат ReaderPtr->getLODCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 357–360

```
359 Возвращает ReaderPtr->getLODCount()
```

<a id="sym-95562"></a>

## FDNAReader::GetDBMaxLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 363 · function

```
uint16 FDNAReader::GetDBMaxLOD() const
```

Возвращает результат ReaderPtr->getDBMaxLOD без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 363–366

```
365 Возвращает ReaderPtr->getDBMaxLOD()
```

<a id="sym-95563"></a>

## FDNAReader::GetDBComplexity

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 369 · function

```
FString FDNAReader::GetDBComplexity() const
```

AST · строки 369–372

```
371 Возвращает FString(ANSI_TO_TCHAR(ReaderPtr->getDBComplexity().data()))
```

<a id="sym-95564"></a>

## FDNAReader::GetDBName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 375 · function

```
FString FDNAReader::GetDBName() const
```

AST · строки 375–378

```
377 Возвращает FString(ANSI_TO_TCHAR(ReaderPtr->getDBName().data()))
```

<a id="sym-95565"></a>

## FDNAReader::GetGUIControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 382 · function

```
uint16 FDNAReader::GetGUIControlCount() const
```

Возвращает результат ReaderPtr->getGUIControlCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 382–385

```
384 Возвращает ReaderPtr->getGUIControlCount()
```

<a id="sym-95566"></a>

## FDNAReader::GetGUIControlName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 388 · function

```
FString FDNAReader::GetGUIControlName(uint16 Index) const
```

AST · строки 388–391

```
390 Возвращает FString(ANSI_TO_TCHAR(ReaderPtr->getGUIControlName(Index).data()))
```

<a id="sym-95567"></a>

## FDNAReader::GetRawControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 394 · function

```
uint16 FDNAReader::GetRawControlCount() const
```

Возвращает результат ReaderPtr->getRawControlCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 394–397

```
396 Возвращает ReaderPtr->getRawControlCount()
```

<a id="sym-95568"></a>

## FDNAReader::GetRawControlName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 400 · function

```
FString FDNAReader::GetRawControlName(uint16 Index) const
```

AST · строки 400–403

```
402 Возвращает FString(ANSI_TO_TCHAR(ReaderPtr->getRawControlName(Index).data()))
```

<a id="sym-95569"></a>

## FDNAReader::GetJointCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 406 · function

```
uint16 FDNAReader::GetJointCount() const
```

Возвращает результат ReaderPtr->getJointCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 406–409

```
408 Возвращает ReaderPtr->getJointCount()
```

<a id="sym-95570"></a>

## FDNAReader::GetJointName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 412 · function

```
FString FDNAReader::GetJointName(uint16 Index) const
```

AST · строки 412–415

```
414 Возвращает FString(ANSI_TO_TCHAR(ReaderPtr->getJointName(Index).data()))
```

<a id="sym-95571"></a>

## FDNAReader::GetJointIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 418 · function

```
uint16 FDNAReader::GetJointIndexListCount() const
```

Возвращает результат ReaderPtr->getJointIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 418–421

```
420 Возвращает ReaderPtr->getJointIndexListCount()
```

<a id="sym-95572"></a>

## FDNAReader::GetJointIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 424 · function

```
TArrayView<const uint16> FDNAReader::GetJointIndicesForLOD(uint16 LOD) const
```

AST · строки 424–428

```
426 Объявляет — const auto Indices = ReaderPtr->getJointIndicesForLOD(LOD);
427 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95573"></a>

## FDNAReader::GetJointParentIndex

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 431 · function

```
uint16 FDNAReader::GetJointParentIndex(uint16 Index) const
```

Возвращает результат ReaderPtr->getJointParentIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 431–434

```
433 Возвращает ReaderPtr->getJointParentIndex(Index)
```

<a id="sym-95574"></a>

## FDNAReader::GetBlendShapeChannelCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 437 · function

```
uint16 FDNAReader::GetBlendShapeChannelCount() const
```

Возвращает результат ReaderPtr->getBlendShapeChannelCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 437–440

```
439 Возвращает ReaderPtr->getBlendShapeChannelCount()
```

<a id="sym-95575"></a>

## FDNAReader::GetBlendShapeChannelName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 443 · function

```
FString FDNAReader::GetBlendShapeChannelName(uint16 Index) const
```

AST · строки 443–446

```
445 Возвращает FString(ANSI_TO_TCHAR(ReaderPtr->getBlendShapeChannelName(Index).data()))
```

<a id="sym-95576"></a>

## FDNAReader::GetBlendShapeChannelIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 449 · function

```
uint16 FDNAReader::GetBlendShapeChannelIndexListCount() const
```

Возвращает результат ReaderPtr->getBlendShapeChannelIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 449–452

```
451 Возвращает ReaderPtr->getBlendShapeChannelIndexListCount()
```

<a id="sym-95577"></a>

## FDNAReader::GetBlendShapeChannelIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 455 · function

```
TArrayView<const uint16> FDNAReader::GetBlendShapeChannelIndicesForLOD(uint16 LOD) const
```

AST · строки 455–459

```
457 Объявляет — const auto Indices = ReaderPtr->getBlendShapeChannelIndicesForLOD(LOD);
458 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95578"></a>

## FDNAReader::GetAnimatedMapCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 462 · function

```
uint16 FDNAReader::GetAnimatedMapCount() const
```

Возвращает результат ReaderPtr->getAnimatedMapCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 462–465

```
464 Возвращает ReaderPtr->getAnimatedMapCount()
```

<a id="sym-95579"></a>

## FDNAReader::GetAnimatedMapName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 468 · function

```
FString FDNAReader::GetAnimatedMapName(uint16 Index) const
```

AST · строки 468–471

```
470 Возвращает FString(ANSI_TO_TCHAR(ReaderPtr->getAnimatedMapName(Index).data()))
```

<a id="sym-95580"></a>

## FDNAReader::GetAnimatedMapIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 474 · function

```
uint16 FDNAReader::GetAnimatedMapIndexListCount() const
```

Возвращает результат ReaderPtr->getAnimatedMapIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 474–477

```
476 Возвращает ReaderPtr->getAnimatedMapIndexListCount()
```

<a id="sym-95581"></a>

## FDNAReader::GetAnimatedMapIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 480 · function

```
TArrayView<const uint16> FDNAReader::GetAnimatedMapIndicesForLOD(uint16 LOD) const
```

AST · строки 480–484

```
482 Объявляет — const auto Indices = ReaderPtr->getAnimatedMapIndicesForLOD(LOD);
483 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95582"></a>

## FDNAReader::GetMeshCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 487 · function

```
uint16 FDNAReader::GetMeshCount() const
```

Возвращает результат ReaderPtr->getMeshCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 487–490

```
489 Возвращает ReaderPtr->getMeshCount()
```

<a id="sym-95583"></a>

## FDNAReader::GetMeshName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 493 · function

```
FString FDNAReader::GetMeshName(uint16 Index) const
```

AST · строки 493–496

```
495 Возвращает FString(ANSI_TO_TCHAR(ReaderPtr->getMeshName(Index).data()))
```

<a id="sym-95584"></a>

## FDNAReader::GetMeshIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 499 · function

```
uint16 FDNAReader::GetMeshIndexListCount() const
```

Возвращает результат ReaderPtr->getMeshIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 499–502

```
501 Возвращает ReaderPtr->getMeshIndexListCount()
```

<a id="sym-95585"></a>

## FDNAReader::GetMeshIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 505 · function

```
TArrayView<const uint16> FDNAReader::GetMeshIndicesForLOD(uint16 LOD) const
```

AST · строки 505–509

```
507 Объявляет — const auto Indices = ReaderPtr->getMeshIndicesForLOD(LOD);
508 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95586"></a>

## FDNAReader::GetMeshBlendShapeChannelMappingCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 512 · function

```
uint16 FDNAReader::GetMeshBlendShapeChannelMappingCount() const
```

Возвращает результат ReaderPtr->getMeshBlendShapeChannelMappingCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 512–515

```
514 Возвращает ReaderPtr->getMeshBlendShapeChannelMappingCount()
```

<a id="sym-95587"></a>

## FDNAReader::GetMeshBlendShapeChannelMapping

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 518 · function

```
FMeshBlendShapeChannelMapping FDNAReader::GetMeshBlendShapeChannelMapping(uint16 Index) const
```

AST · строки 518–522

```
520 Объявляет — const auto Mapping = ReaderPtr->getMeshBlendShapeChannelMapping(Index);
521 Возвращает FMeshBlendShapeChannelMapping{Mapping.meshIndex, Mapping.blendShapeChannelIndex}
```

<a id="sym-95588"></a>

## FDNAReader::GetMeshBlendShapeChannelMappingIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 525 · function

```
TArrayView<const uint16> FDNAReader::GetMeshBlendShapeChannelMappingIndicesForLOD(uint16 LOD) const
```

AST · строки 525–529

```
527 Объявляет — const auto Indices = ReaderPtr->getMeshBlendShapeChannelMappingIndicesForLOD(LOD);
528 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95589"></a>

## FDNAReader::GetNeutralJointTranslation

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 532 · function

```
FVector FDNAReader::GetNeutralJointTranslation(uint16 Index) const
```

AST · строки 532–536

```
534 Объявляет — const auto Translation = ReaderPtr->getNeutralJointTranslation(Index);
535 Возвращает FVector(Translation.x, Translation.y, Translation.z)
```

<a id="sym-95590"></a>

## FDNAReader::GetNeutralJointRotation

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 539 · function

```
FVector FDNAReader::GetNeutralJointRotation(uint16 Index) const
```

AST · строки 539–543

```
541 Объявляет — const auto Rotation = ReaderPtr->getNeutralJointRotation(Index);
542 Возвращает FVector{Rotation.x, Rotation.y, Rotation.z}
```

<a id="sym-95591"></a>

## FDNAReader::GetGUIToRawInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 546 · function

```
TArrayView<const uint16> FDNAReader::GetGUIToRawInputIndices() const
```

AST · строки 546–550

```
548 Объявляет — const auto Indices = ReaderPtr->getGUIToRawInputIndices();
549 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95592"></a>

## FDNAReader::GetGUIToRawOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 553 · function

```
TArrayView<const uint16> FDNAReader::GetGUIToRawOutputIndices() const
```

AST · строки 553–557

```
555 Объявляет — const auto Indices = ReaderPtr->getGUIToRawOutputIndices();
556 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95593"></a>

## FDNAReader::GetGUIToRawFromValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 560 · function

```
TArrayView<const float> FDNAReader::GetGUIToRawFromValues() const
```

AST · строки 560–564

```
562 Объявляет — const auto Values = ReaderPtr->getGUIToRawFromValues();
563 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95594"></a>

## FDNAReader::GetGUIToRawToValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 567 · function

```
TArrayView<const float> FDNAReader::GetGUIToRawToValues() const
```

AST · строки 567–571

```
569 Объявляет — const auto Values = ReaderPtr->getGUIToRawToValues();
570 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95595"></a>

## FDNAReader::GetGUIToRawSlopeValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 574 · function

```
TArrayView<const float> FDNAReader::GetGUIToRawSlopeValues() const
```

AST · строки 574–578

```
576 Объявляет — const auto Values = ReaderPtr->getGUIToRawSlopeValues();
577 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95596"></a>

## FDNAReader::GetGUIToRawCutValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 581 · function

```
TArrayView<const float> FDNAReader::GetGUIToRawCutValues() const
```

AST · строки 581–585

```
583 Объявляет — const auto Values = ReaderPtr->getGUIToRawCutValues();
584 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95597"></a>

## FDNAReader::GetPSDCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 588 · function

```
uint16 FDNAReader::GetPSDCount() const
```

Возвращает результат ReaderPtr->getPSDCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 588–591

```
590 Возвращает ReaderPtr->getPSDCount()
```

<a id="sym-95598"></a>

## FDNAReader::GetPSDRowIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 594 · function

```
TArrayView<const uint16> FDNAReader::GetPSDRowIndices() const
```

AST · строки 594–598

```
596 Объявляет — const auto Indices = ReaderPtr->getPSDRowIndices();
597 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95599"></a>

## FDNAReader::GetPSDColumnIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 601 · function

```
TArrayView<const uint16> FDNAReader::GetPSDColumnIndices() const
```

AST · строки 601–605

```
603 Объявляет — const auto Indices = ReaderPtr->getPSDColumnIndices();
604 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95600"></a>

## FDNAReader::GetPSDValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 608 · function

```
TArrayView<const float> FDNAReader::GetPSDValues() const
```

AST · строки 608–612

```
610 Объявляет — const auto Values = ReaderPtr->getPSDValues();
611 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95601"></a>

## FDNAReader::GetJointRowCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 615 · function

```
uint16 FDNAReader::GetJointRowCount() const
```

Возвращает результат ReaderPtr->getJointRowCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 615–618

```
617 Возвращает ReaderPtr->getJointRowCount()
```

<a id="sym-95602"></a>

## FDNAReader::GetJointColumnCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 621 · function

```
uint16 FDNAReader::GetJointColumnCount() const
```

Возвращает результат ReaderPtr->getJointColumnCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 621–624

```
623 Возвращает ReaderPtr->getJointColumnCount()
```

<a id="sym-95603"></a>

## FDNAReader::GetJointVariableAttributeIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 627 · function

```
TArrayView<const uint16> FDNAReader::GetJointVariableAttributeIndices(uint16 LOD) const
```

AST · строки 627–631

```
629 Объявляет — const auto Indices = ReaderPtr->getJointVariableAttributeIndices(LOD);
630 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95604"></a>

## FDNAReader::GetJointGroupCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 634 · function

```
uint16 FDNAReader::GetJointGroupCount() const
```

Возвращает результат ReaderPtr->getJointGroupCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 634–637

```
636 Возвращает ReaderPtr->getJointGroupCount()
```

<a id="sym-95605"></a>

## FDNAReader::GetJointGroupLODs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 640 · function

```
TArrayView<const uint16> FDNAReader::GetJointGroupLODs(uint16 JointGroupIndex) const
```

AST · строки 640–644

```
642 Объявляет — const auto LODs = ReaderPtr->getJointGroupLODs(JointGroupIndex);
643 Возвращает TArrayView<const uint16>(LODs.data(), static_cast<int32>(LODs.size()))
```

<a id="sym-95606"></a>

## FDNAReader::GetJointGroupInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 647 · function

```
TArrayView<const uint16> FDNAReader::GetJointGroupInputIndices(uint16 JointGroupIndex) const
```

AST · строки 647–651

```
649 Объявляет — const auto Indices = ReaderPtr->getJointGroupInputIndices(JointGroupIndex);
650 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95607"></a>

## FDNAReader::GetJointGroupOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 654 · function

```
TArrayView<const uint16> FDNAReader::GetJointGroupOutputIndices(uint16 JointGroupIndex) const
```

AST · строки 654–658

```
656 Объявляет — const auto Indices = ReaderPtr->getJointGroupOutputIndices(JointGroupIndex);
657 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95608"></a>

## FDNAReader::GetJointGroupValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 661 · function

```
TArrayView<const float> FDNAReader::GetJointGroupValues(uint16 JointGroupIndex) const
```

AST · строки 661–665

```
663 Объявляет — const auto Values = ReaderPtr->getJointGroupValues(JointGroupIndex);
664 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95609"></a>

## FDNAReader::GetJointGroupJointIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 668 · function

```
TArrayView<const uint16> FDNAReader::GetJointGroupJointIndices(uint16 JointGroupIndex) const
```

AST · строки 668–672

```
670 Объявляет — const auto Indices = ReaderPtr->getJointGroupJointIndices(JointGroupIndex);
671 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95610"></a>

## FDNAReader::GetBlendShapeChannelLODs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 675 · function

```
TArrayView<const uint16> FDNAReader::GetBlendShapeChannelLODs() const
```

AST · строки 675–679

```
677 Объявляет — const auto LODs = ReaderPtr->getBlendShapeChannelLODs();
678 Возвращает TArrayView<const uint16>(LODs.data(), static_cast<int32>(LODs.size()))
```

<a id="sym-95611"></a>

## FDNAReader::GetBlendShapeChannelOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 682 · function

```
TArrayView<const uint16> FDNAReader::GetBlendShapeChannelOutputIndices() const
```

AST · строки 682–686

```
684 Объявляет — const auto Indices = ReaderPtr->getBlendShapeChannelOutputIndices();
685 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95612"></a>

## FDNAReader::GetBlendShapeChannelInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 689 · function

```
TArrayView<const uint16> FDNAReader::GetBlendShapeChannelInputIndices() const
```

AST · строки 689–693

```
691 Объявляет — const auto Indices = ReaderPtr->getBlendShapeChannelInputIndices();
692 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95613"></a>

## FDNAReader::GetAnimatedMapLODs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 696 · function

```
TArrayView<const uint16> FDNAReader::GetAnimatedMapLODs() const
```

AST · строки 696–700

```
698 Объявляет — const auto LODs = ReaderPtr->getAnimatedMapLODs();
699 Возвращает TArrayView<const uint16>(LODs.data(), static_cast<int32>(LODs.size()))
```

<a id="sym-95614"></a>

## FDNAReader::GetAnimatedMapInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 703 · function

```
TArrayView<const uint16> FDNAReader::GetAnimatedMapInputIndices() const
```

AST · строки 703–707

```
705 Объявляет — const auto Indices = ReaderPtr->getAnimatedMapInputIndices();
706 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95615"></a>

## FDNAReader::GetAnimatedMapOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 710 · function

```
TArrayView<const uint16> FDNAReader::GetAnimatedMapOutputIndices() const
```

AST · строки 710–714

```
712 Объявляет — const auto Indices = ReaderPtr->getAnimatedMapOutputIndices();
713 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95616"></a>

## FDNAReader::GetAnimatedMapFromValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 717 · function

```
TArrayView<const float> FDNAReader::GetAnimatedMapFromValues() const
```

AST · строки 717–721

```
719 Объявляет — const auto Values = ReaderPtr->getAnimatedMapFromValues();
720 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95617"></a>

## FDNAReader::GetAnimatedMapToValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 724 · function

```
TArrayView<const float> FDNAReader::GetAnimatedMapToValues() const
```

AST · строки 724–728

```
726 Объявляет — const auto Values = ReaderPtr->getAnimatedMapToValues();
727 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95618"></a>

## FDNAReader::GetAnimatedMapSlopeValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 731 · function

```
TArrayView<const float> FDNAReader::GetAnimatedMapSlopeValues() const
```

AST · строки 731–735

```
733 Объявляет — const auto Values = ReaderPtr->getAnimatedMapSlopeValues();
734 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95619"></a>

## FDNAReader::GetAnimatedMapCutValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 738 · function

```
TArrayView<const float> FDNAReader::GetAnimatedMapCutValues() const
```

AST · строки 738–742

```
740 Объявляет — const auto Values = ReaderPtr->getAnimatedMapCutValues();
741 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95620"></a>

## FDNAReader::GetVertexPositionCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 746 · function

```
uint32 FDNAReader::GetVertexPositionCount(uint16 MeshIndex) const
```

Возвращает результат ReaderPtr->getVertexPositionCount с аргументами MeshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 746–749

```
748 Возвращает ReaderPtr->getVertexPositionCount(MeshIndex)
```

<a id="sym-95621"></a>

## FDNAReader::GetVertexPosition

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 752 · function

```
FVector FDNAReader::GetVertexPosition(uint16 MeshIndex,uint32 VertexIndex) const
```

AST · строки 752–756

```
754 Объявляет — const auto Position = ReaderPtr->getVertexPosition(MeshIndex, VertexIndex);
755 Возвращает FVector(Position.x, Position.y, Position.z)
```

<a id="sym-95622"></a>

## FDNAReader::GetVertexPositionXs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 759 · function

```
TArrayView<const float> FDNAReader::GetVertexPositionXs(uint16 MeshIndex) const
```

AST · строки 759–763

```
761 Объявляет — const auto Values = ReaderPtr->getVertexPositionXs(MeshIndex);
762 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95623"></a>

## FDNAReader::GetVertexPositionYs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 766 · function

```
TArrayView<const float> FDNAReader::GetVertexPositionYs(uint16 MeshIndex) const
```

AST · строки 766–770

```
768 Объявляет — const auto Values = ReaderPtr->getVertexPositionYs(MeshIndex);
769 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95624"></a>

## FDNAReader::GetVertexPositionZs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 773 · function

```
TArrayView<const float> FDNAReader::GetVertexPositionZs(uint16 MeshIndex) const
```

AST · строки 773–777

```
775 Объявляет — const auto Values = ReaderPtr->getVertexPositionZs(MeshIndex);
776 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95625"></a>

## FDNAReader::GetVertexTextureCoordinateCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 780 · function

```
uint32 FDNAReader::GetVertexTextureCoordinateCount(uint16 MeshIndex) const
```

Возвращает результат ReaderPtr->getVertexTextureCoordinateCount с аргументами MeshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 780–783

```
782 Возвращает ReaderPtr->getVertexTextureCoordinateCount(MeshIndex)
```

<a id="sym-95626"></a>

## FDNAReader::GetVertexTextureCoordinate

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 786 · function

```
FTextureCoordinate FDNAReader::GetVertexTextureCoordinate(uint16 MeshIndex,uint32 TextureCoordinateIndex) const
```

AST · строки 786–790

```
788 Объявляет — const auto Coordinate = ReaderPtr->getVertexTextureCoordinate(MeshIndex, TextureCoordinateIndex);
789 Возвращает FTextureCoordinate{Coordinate.u, Coordinate.v}
```

<a id="sym-95627"></a>

## FDNAReader::GetVertexNormalCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 793 · function

```
uint32 FDNAReader::GetVertexNormalCount(uint16 MeshIndex) const
```

Возвращает результат ReaderPtr->getVertexNormalCount с аргументами MeshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 793–796

```
795 Возвращает ReaderPtr->getVertexNormalCount(MeshIndex)
```

<a id="sym-95628"></a>

## FDNAReader::GetVertexNormal

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 799 · function

```
FVector FDNAReader::GetVertexNormal(uint16 MeshIndex,uint32 NormalIndex) const
```

AST · строки 799–803

```
801 Объявляет — const auto Normal = ReaderPtr->getVertexNormal(MeshIndex, NormalIndex);
802 Возвращает FVector(Normal.x, Normal.y, Normal.z)
```

<a id="sym-95629"></a>

## FDNAReader::GetFaceCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 806 · function

```
uint32 FDNAReader::GetFaceCount(uint16 MeshIndex) const
```

Возвращает результат ReaderPtr->getFaceCount с аргументами MeshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 806–809

```
808 Возвращает ReaderPtr->getFaceCount(MeshIndex)
```

<a id="sym-95630"></a>

## FDNAReader::GetFaceVertexLayoutIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 812 · function

```
TArrayView<const uint32> FDNAReader::GetFaceVertexLayoutIndices(uint16 MeshIndex,uint32 FaceIndex) const
```

AST · строки 812–816

```
814 Объявляет — const auto Indices = ReaderPtr->getFaceVertexLayoutIndices(MeshIndex, FaceIndex);
815 Возвращает TArrayView<const uint32>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95631"></a>

## FDNAReader::GetVertexLayoutCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 819 · function

```
uint32 FDNAReader::GetVertexLayoutCount(uint16 MeshIndex) const
```

Возвращает результат ReaderPtr->getVertexLayoutCount с аргументами MeshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 819–822

```
821 Возвращает ReaderPtr->getVertexLayoutCount(MeshIndex)
```

<a id="sym-95632"></a>

## FDNAReader::GetVertexLayout

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 825 · function

```
FVertexLayout FDNAReader::GetVertexLayout(uint16 MeshIndex,uint32 LayoutIndex) const
```

AST · строки 825–829

```
827 Объявляет — const auto Layout = ReaderPtr->getVertexLayout(MeshIndex, LayoutIndex);
828 Возвращает FVertexLayout{static_cast<int32>(Layout.position), static_cast<int32>(Layout.textureCoordinate), static_cast<int32>(Layout.normal)}
```

<a id="sym-95633"></a>

## FDNAReader::GetMaximumInfluencePerVertex

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 832 · function

```
uint16 FDNAReader::GetMaximumInfluencePerVertex(uint16 MeshIndex) const
```

Возвращает результат ReaderPtr->getMaximumInfluencePerVertex с аргументами MeshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 832–835

```
834 Возвращает ReaderPtr->getMaximumInfluencePerVertex(MeshIndex)
```

<a id="sym-95634"></a>

## FDNAReader::GetSkinWeightsCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 838 · function

```
uint32 FDNAReader::GetSkinWeightsCount(uint16 MeshIndex) const
```

Возвращает результат ReaderPtr->getSkinWeightsCount с аргументами MeshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 838–841

```
840 Возвращает ReaderPtr->getSkinWeightsCount(MeshIndex)
```

<a id="sym-95635"></a>

## FDNAReader::GetSkinWeightsValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 844 · function

```
TArrayView<const float> FDNAReader::GetSkinWeightsValues(uint16 MeshIndex,uint32 VertexIndex) const
```

AST · строки 844–848

```
846 Объявляет — const auto Values = ReaderPtr->getSkinWeightsValues(MeshIndex, VertexIndex);
847 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95636"></a>

## FDNAReader::GetSkinWeightsJointIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 851 · function

```
TArrayView<const uint16> FDNAReader::GetSkinWeightsJointIndices(uint16 MeshIndex,uint32 VertexIndex) const
```

AST · строки 851–855

```
853 Объявляет — const auto Indices = ReaderPtr->getSkinWeightsJointIndices(MeshIndex, VertexIndex);
854 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95637"></a>

## FDNAReader::GetBlendShapeTargetCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 858 · function

```
uint16 FDNAReader::GetBlendShapeTargetCount(uint16 MeshIndex) const
```

Возвращает результат ReaderPtr->getBlendShapeTargetCount с аргументами MeshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 858–861

```
860 Возвращает ReaderPtr->getBlendShapeTargetCount(MeshIndex)
```

<a id="sym-95638"></a>

## FDNAReader::GetBlendShapeChannelIndex

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 864 · function

```
uint16 FDNAReader::GetBlendShapeChannelIndex(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

Возвращает результат ReaderPtr->getBlendShapeChannelIndex с аргументами MeshIndex, BlendShapeTargetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 864–867

```
866 Возвращает ReaderPtr->getBlendShapeChannelIndex(MeshIndex, BlendShapeTargetIndex)
```

<a id="sym-95639"></a>

## FDNAReader::GetBlendShapeTargetDeltaCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 870 · function

```
uint32 FDNAReader::GetBlendShapeTargetDeltaCount(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

Возвращает результат ReaderPtr->getBlendShapeTargetDeltaCount с аргументами MeshIndex, BlendShapeTargetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 870–873

```
872 Возвращает ReaderPtr->getBlendShapeTargetDeltaCount(MeshIndex, BlendShapeTargetIndex)
```

<a id="sym-95640"></a>

## FDNAReader::GetBlendShapeTargetDelta

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 876 · function

```
FVector FDNAReader::GetBlendShapeTargetDelta(uint16 MeshIndex,uint16 BlendShapeTargetIndex,uint32 DeltaIndex) const
```

AST · строки 876–880

```
878 Объявляет — const auto Delta = ReaderPtr->getBlendShapeTargetDelta(MeshIndex, BlendShapeTargetIndex, DeltaIndex);
879 Возвращает FVector(Delta.x, Delta.y, Delta.z)
```

<a id="sym-95641"></a>

## FDNAReader::GetBlendShapeTargetDeltaXs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 883 · function

```
TArrayView<const float> FDNAReader::GetBlendShapeTargetDeltaXs(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

AST · строки 883–887

```
885 Объявляет — const auto Values = ReaderPtr->getBlendShapeTargetDeltaXs(MeshIndex, BlendShapeTargetIndex);
886 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95642"></a>

## FDNAReader::GetBlendShapeTargetDeltaYs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 890 · function

```
TArrayView<const float> FDNAReader::GetBlendShapeTargetDeltaYs(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

AST · строки 890–894

```
892 Объявляет — const auto Values = ReaderPtr->getBlendShapeTargetDeltaYs(MeshIndex, BlendShapeTargetIndex);
893 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95643"></a>

## FDNAReader::GetBlendShapeTargetDeltaZs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 897 · function

```
TArrayView<const float> FDNAReader::GetBlendShapeTargetDeltaZs(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

AST · строки 897–901

```
899 Объявляет — const auto Values = ReaderPtr->getBlendShapeTargetDeltaZs(MeshIndex, BlendShapeTargetIndex);
900 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95644"></a>

## FDNAReader::GetBlendShapeTargetVertexIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 904 · function

```
TArrayView<const uint32> FDNAReader::GetBlendShapeTargetVertexIndices(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

AST · строки 904–908

```
906 Объявляет — const auto Indices = ReaderPtr->getBlendShapeTargetVertexIndices(MeshIndex, BlendShapeTargetIndex);
907 Возвращает TArrayView<const uint32>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95645"></a>

## FDNAReader::GetMLControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 911 · function

```
uint16 FDNAReader::GetMLControlCount() const
```

Возвращает результат ReaderPtr->getMLControlCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 911–914

```
913 Возвращает ReaderPtr->getMLControlCount()
```

<a id="sym-95646"></a>

## FDNAReader::GetMLControlName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 917 · function

```
FString FDNAReader::GetMLControlName(uint16 Index) const
```

AST · строки 917–920

```
919 Возвращает FString(ANSI_TO_TCHAR(ReaderPtr->getMLControlName(Index).data()))
```

<a id="sym-95647"></a>

## FDNAReader::GetNeuralNetworkCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 923 · function

```
uint16 FDNAReader::GetNeuralNetworkCount() const
```

Возвращает результат ReaderPtr->getNeuralNetworkCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 923–926

```
925 Возвращает ReaderPtr->getNeuralNetworkCount()
```

<a id="sym-95648"></a>

## FDNAReader::GetNeuralNetworkIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 929 · function

```
uint16 FDNAReader::GetNeuralNetworkIndexListCount() const
```

Возвращает результат ReaderPtr->getNeuralNetworkIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 929–932

```
931 Возвращает ReaderPtr->getNeuralNetworkIndexListCount()
```

<a id="sym-95649"></a>

## FDNAReader::GetNeuralNetworkIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 935 · function

```
TArrayView<const uint16> FDNAReader::GetNeuralNetworkIndicesForLOD(uint16 LOD) const
```

AST · строки 935–939

```
937 Объявляет — const auto Values = ReaderPtr->getNeuralNetworkIndicesForLOD(LOD);
938 Возвращает TArrayView<const uint16>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95650"></a>

## FDNAReader::GetMeshRegionCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 942 · function

```
uint16 FDNAReader::GetMeshRegionCount(uint16 MeshIndex) const
```

Возвращает результат ReaderPtr->getMeshRegionCount с аргументами MeshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 942–945

```
944 Возвращает ReaderPtr->getMeshRegionCount(MeshIndex)
```

<a id="sym-95651"></a>

## FDNAReader::GetMeshRegionName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 948 · function

```
FString FDNAReader::GetMeshRegionName(uint16 MeshIndex,uint16 RegionIndex) const
```

AST · строки 948–951

```
950 Возвращает FString(ANSI_TO_TCHAR(ReaderPtr->getMeshRegionName(MeshIndex, RegionIndex).data()))
```

<a id="sym-95652"></a>

## FDNAReader::GetNeuralNetworkIndicesForMeshRegion

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 954 · function

```
TArrayView<const uint16> FDNAReader::GetNeuralNetworkIndicesForMeshRegion(uint16 MeshIndex,uint16 RegionIndex) const
```

AST · строки 954–958

```
956 Объявляет — const auto Values = ReaderPtr->getNeuralNetworkIndicesForMeshRegion(MeshIndex, RegionIndex);
957 Возвращает TArrayView<const uint16>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95653"></a>

## FDNAReader::GetNeuralNetworkInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 961 · function

```
TArrayView<const uint16> FDNAReader::GetNeuralNetworkInputIndices(uint16 NetIndex) const
```

AST · строки 961–965

```
963 Объявляет — const auto Values = ReaderPtr->getNeuralNetworkInputIndices(NetIndex);
964 Возвращает TArrayView<const uint16>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95654"></a>

## FDNAReader::GetNeuralNetworkOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 968 · function

```
TArrayView<const uint16> FDNAReader::GetNeuralNetworkOutputIndices(uint16 NetIndex) const
```

AST · строки 968–972

```
970 Объявляет — const auto Values = ReaderPtr->getNeuralNetworkOutputIndices(NetIndex);
971 Возвращает TArrayView<const uint16>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95655"></a>

## FDNAReader::GetNeuralNetworkLayerCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 975 · function

```
uint16 FDNAReader::GetNeuralNetworkLayerCount(uint16 NetIndex) const
```

Возвращает результат ReaderPtr->getNeuralNetworkLayerCount с аргументами NetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 975–978

```
977 Возвращает ReaderPtr->getNeuralNetworkLayerCount(NetIndex)
```

<a id="sym-95656"></a>

## FDNAReader::GetNeuralNetworkLayerActivationFunction

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 981 · function

```
EActivationFunction FDNAReader::GetNeuralNetworkLayerActivationFunction(uint16 NetIndex,uint16 LayerIndex) const
```

AST · строки 981–984

```
983 Возвращает static_cast<EActivationFunction>(ReaderPtr->getNeuralNetworkLayerActivationFunction(NetIndex, LayerIndex))
```

<a id="sym-95657"></a>

## FDNAReader::GetNeuralNetworkLayerActivationFunctionParameters

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 987 · function

```
TArrayView<const float> FDNAReader::GetNeuralNetworkLayerActivationFunctionParameters(uint16 NetIndex,uint16 LayerIndex) const
```

AST · строки 987–991

```
989 Объявляет — const auto Values = ReaderPtr->getNeuralNetworkLayerActivationFunctionParameters(NetIndex, LayerIndex);
990 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95658"></a>

## FDNAReader::GetNeuralNetworkLayerBiases

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 994 · function

```
TArrayView<const float> FDNAReader::GetNeuralNetworkLayerBiases(uint16 NetIndex,uint16 LayerIndex) const
```

AST · строки 994–998

```
996 Объявляет — const auto Values = ReaderPtr->getNeuralNetworkLayerBiases(NetIndex, LayerIndex);
997 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95659"></a>

## FDNAReader::GetNeuralNetworkLayerWeights

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1001 · function

```
TArrayView<const float> FDNAReader::GetNeuralNetworkLayerWeights(uint16 NetIndex,uint16 LayerIndex) const
```

AST · строки 1001–1005

```
1003 Объявляет — const auto Values = ReaderPtr->getNeuralNetworkLayerWeights(NetIndex, LayerIndex);
1004 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95660"></a>

## FDNAReader::GetJointTranslationRepresentation

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1008 · function

```
ETranslationRepresentation FDNAReader::GetJointTranslationRepresentation(uint16 JointIndex) const
```

AST · строки 1008–1011

```
1010 Возвращает static_cast<ETranslationRepresentation>(ReaderPtr->getJointTranslationRepresentation(JointIndex))
```

<a id="sym-95661"></a>

## FDNAReader::GetJointRotationRepresentation

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1014 · function

```
ERotationRepresentation FDNAReader::GetJointRotationRepresentation(uint16 JointIndex) const
```

AST · строки 1014–1017

```
1016 Возвращает static_cast<ERotationRepresentation>(ReaderPtr->getJointRotationRepresentation(JointIndex))
```

<a id="sym-95662"></a>

## FDNAReader::GetJointScaleRepresentation

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1020 · function

```
EScaleRepresentation FDNAReader::GetJointScaleRepresentation(uint16 JointIndex) const
```

AST · строки 1020–1023

```
1022 Возвращает static_cast<EScaleRepresentation>(ReaderPtr->getJointScaleRepresentation(JointIndex))
```

<a id="sym-95663"></a>

## FDNAReader::GetRBFPoseCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1026 · function

```
uint16 FDNAReader::GetRBFPoseCount() const
```

Возвращает результат ReaderPtr->getRBFPoseCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1026–1029

```
1028 Возвращает ReaderPtr->getRBFPoseCount()
```

<a id="sym-95664"></a>

## FDNAReader::GetRBFPoseName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1032 · function

```
FString FDNAReader::GetRBFPoseName(uint16 PoseIndex) const
```

AST · строки 1032–1035

```
1034 Возвращает FString(ANSI_TO_TCHAR(ReaderPtr->getRBFPoseName(PoseIndex).data()))
```

<a id="sym-95665"></a>

## FDNAReader::GetRBFPoseJointOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1038 · function

```
TArrayView<const uint16> FDNAReader::GetRBFPoseJointOutputIndices(uint16 PoseIndex) const
```

AST · строки 1038–1042

```
1040 Объявляет — const auto Indices = ReaderPtr->getRBFPoseJointOutputIndices(PoseIndex);
1041 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95666"></a>

## FDNAReader::GetRBFPoseBlendShapeChannelOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1045 · function

```
TArrayView<const uint16> FDNAReader::GetRBFPoseBlendShapeChannelOutputIndices(uint16 PoseIndex) const
```

AST · строки 1045–1049

```
1047 Объявляет — const auto Indices = ReaderPtr->getRBFPoseBlendShapeChannelOutputIndices(PoseIndex);
1048 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95667"></a>

## FDNAReader::GetRBFPoseAnimatedMapOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1052 · function

```
TArrayView<const uint16> FDNAReader::GetRBFPoseAnimatedMapOutputIndices(uint16 PoseIndex) const
```

AST · строки 1052–1056

```
1054 Объявляет — const auto Indices = ReaderPtr->getRBFPoseAnimatedMapOutputIndices(PoseIndex);
1055 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95668"></a>

## FDNAReader::GetRBFPoseJointOutputValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1059 · function

```
TArrayView<const float> FDNAReader::GetRBFPoseJointOutputValues(uint16 PoseIndex) const
```

AST · строки 1059–1063

```
1061 Объявляет — const auto Values = ReaderPtr->getRBFPoseJointOutputValues(PoseIndex);
1062 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95669"></a>

## FDNAReader::GetRBFPoseScale

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1066 · function

```
float FDNAReader::GetRBFPoseScale(uint16 PoseIndex) const
```

Возвращает результат ReaderPtr->getRBFPoseScale с аргументами PoseIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1066–1069

```
1068 Возвращает ReaderPtr->getRBFPoseScale(PoseIndex)
```

<a id="sym-95670"></a>

## FDNAReader::GetRBFPoseControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1072 · function

```
uint16 FDNAReader::GetRBFPoseControlCount() const
```

Возвращает результат ReaderPtr->getRBFPoseControlCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1072–1075

```
1074 Возвращает ReaderPtr->getRBFPoseControlCount()
```

<a id="sym-95671"></a>

## FDNAReader::GetRBFPoseControlName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1078 · function

```
FString FDNAReader::GetRBFPoseControlName(uint16 PoseControlIndex) const
```

AST · строки 1078–1081

```
1080 Возвращает FString(ANSI_TO_TCHAR(ReaderPtr->getRBFPoseControlName(PoseControlIndex).data()))
```

<a id="sym-95672"></a>

## FDNAReader::GetRBFPoseInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1084 · function

```
TArrayView<const uint16> FDNAReader::GetRBFPoseInputControlIndices(uint16 PoseIndex) const
```

AST · строки 1084–1088

```
1086 Объявляет — const auto Indices = ReaderPtr->getRBFPoseInputControlIndices(PoseIndex);
1087 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95673"></a>

## FDNAReader::GetRBFPoseOutputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1091 · function

```
TArrayView<const uint16> FDNAReader::GetRBFPoseOutputControlIndices(uint16 PoseIndex) const
```

AST · строки 1091–1095

```
1093 Объявляет — const auto Indices = ReaderPtr->getRBFPoseOutputControlIndices(PoseIndex);
1094 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95674"></a>

## FDNAReader::GetRBFPoseOutputControlWeights

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1098 · function

```
TArrayView<const float> FDNAReader::GetRBFPoseOutputControlWeights(uint16 PoseIndex) const
```

AST · строки 1098–1102

```
1100 Объявляет — const auto Values = ReaderPtr->getRBFPoseOutputControlWeights(PoseIndex);
1101 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95675"></a>

## FDNAReader::GetRBFSolverCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1105 · function

```
uint16 FDNAReader::GetRBFSolverCount() const
```

Возвращает результат ReaderPtr->getRBFSolverCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1105–1108

```
1107 Возвращает ReaderPtr->getRBFSolverCount()
```

<a id="sym-95676"></a>

## FDNAReader::GetRBFSolverIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1111 · function

```
uint16 FDNAReader::GetRBFSolverIndexListCount() const
```

Возвращает результат ReaderPtr->getRBFSolverIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1111–1114

```
1113 Возвращает ReaderPtr->getRBFSolverIndexListCount()
```

<a id="sym-95677"></a>

## FDNAReader::GetRBFSolverIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1117 · function

```
TArrayView<const uint16> FDNAReader::GetRBFSolverIndicesForLOD(uint16 LOD) const
```

AST · строки 1117–1121

```
1119 Объявляет — const auto Indices = ReaderPtr->getRBFSolverIndicesForLOD(LOD);
1120 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95678"></a>

## FDNAReader::GetRBFSolverName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1124 · function

```
FString FDNAReader::GetRBFSolverName(uint16 SolverIndex) const
```

AST · строки 1124–1127

```
1126 Возвращает FString(ANSI_TO_TCHAR(ReaderPtr->getRBFSolverName(SolverIndex).data()))
```

<a id="sym-95679"></a>

## FDNAReader::GetRBFSolverRawControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1130 · function

```
TArrayView<const uint16> FDNAReader::GetRBFSolverRawControlIndices(uint16 SolverIndex) const
```

AST · строки 1130–1134

```
1132 Объявляет — const auto Indices = ReaderPtr->getRBFSolverRawControlIndices(SolverIndex);
1133 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95680"></a>

## FDNAReader::GetRBFSolverPoseIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1137 · function

```
TArrayView<const uint16> FDNAReader::GetRBFSolverPoseIndices(uint16 SolverIndex) const
```

AST · строки 1137–1141

```
1139 Объявляет — const auto Indices = ReaderPtr->getRBFSolverPoseIndices(SolverIndex);
1140 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95681"></a>

## FDNAReader::GetRBFSolverRawControlValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1144 · function

```
TArrayView<const float> FDNAReader::GetRBFSolverRawControlValues(uint16 SolverIndex) const
```

AST · строки 1144–1148

```
1146 Объявляет — const auto Values = ReaderPtr->getRBFSolverRawControlValues(SolverIndex);
1147 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95682"></a>

## FDNAReader::GetRBFSolverType

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1151 · function

```
ERBFSolverType FDNAReader::GetRBFSolverType(uint16 SolverIndex) const
```

AST · строки 1151–1154

```
1153 Возвращает static_cast<ERBFSolverType>(ReaderPtr->getRBFSolverType(SolverIndex))
```

<a id="sym-95683"></a>

## FDNAReader::GetRBFSolverRadius

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1157 · function

```
float FDNAReader::GetRBFSolverRadius(uint16 SolverIndex) const
```

Возвращает результат ReaderPtr->getRBFSolverRadius с аргументами SolverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1157–1160

```
1159 Возвращает ReaderPtr->getRBFSolverRadius(SolverIndex)
```

<a id="sym-95684"></a>

## FDNAReader::GetRBFSolverAutomaticRadius

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1163 · function

```
EAutomaticRadius FDNAReader::GetRBFSolverAutomaticRadius(uint16 SolverIndex) const
```

AST · строки 1163–1166

```
1165 Возвращает static_cast<EAutomaticRadius>(ReaderPtr->getRBFSolverAutomaticRadius(SolverIndex))
```

<a id="sym-95685"></a>

## FDNAReader::GetRBFSolverWeightThreshold

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1169 · function

```
float FDNAReader::GetRBFSolverWeightThreshold(uint16 SolverIndex) const
```

Возвращает результат ReaderPtr->getRBFSolverWeightThreshold с аргументами SolverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1169–1172

```
1171 Возвращает ReaderPtr->getRBFSolverWeightThreshold(SolverIndex)
```

<a id="sym-95686"></a>

## FDNAReader::GetRBFSolverDistanceMethod

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1175 · function

```
ERBFDistanceMethod FDNAReader::GetRBFSolverDistanceMethod(uint16 SolverIndex) const
```

AST · строки 1175–1178

```
1177 Возвращает static_cast<ERBFDistanceMethod>(ReaderPtr->getRBFSolverDistanceMethod(SolverIndex))
```

<a id="sym-95687"></a>

## FDNAReader::GetRBFSolverNormalizeMethod

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1181 · function

```
ERBFNormalizeMethod FDNAReader::GetRBFSolverNormalizeMethod(uint16 SolverIndex) const
```

AST · строки 1181–1184

```
1183 Возвращает static_cast<ERBFNormalizeMethod>(ReaderPtr->getRBFSolverNormalizeMethod(SolverIndex))
```

<a id="sym-95688"></a>

## FDNAReader::GetRBFSolverFunctionType

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1187 · function

```
ERBFFunctionType FDNAReader::GetRBFSolverFunctionType(uint16 SolverIndex) const
```

AST · строки 1187–1190

```
1189 Возвращает static_cast<ERBFFunctionType>(ReaderPtr->getRBFSolverFunctionType(SolverIndex))
```

<a id="sym-95689"></a>

## FDNAReader::GetRBFSolverTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1193 · function

```
ETwistAxis FDNAReader::GetRBFSolverTwistAxis(uint16 SolverIndex) const
```

AST · строки 1193–1196

```
1195 Возвращает static_cast<ETwistAxis>(ReaderPtr->getRBFSolverTwistAxis(SolverIndex))
```

<a id="sym-95690"></a>

## FDNAReader::GetTwistCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1199 · function

```
uint16 FDNAReader::GetTwistCount() const
```

Возвращает результат ReaderPtr->getTwistCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1199–1202

```
1201 Возвращает ReaderPtr->getTwistCount()
```

<a id="sym-95691"></a>

## FDNAReader::GetTwistSetupTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1205 · function

```
ETwistAxis FDNAReader::GetTwistSetupTwistAxis(uint16 TwistIndex) const
```

AST · строки 1205–1208

```
1207 Возвращает static_cast<ETwistAxis>(ReaderPtr->getTwistSetupTwistAxis(TwistIndex))
```

<a id="sym-95692"></a>

## FDNAReader::GetTwistInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1211 · function

```
TArrayView<const uint16> FDNAReader::GetTwistInputControlIndices(uint16 TwistIndex) const
```

AST · строки 1211–1215

```
1213 Объявляет — const auto Indices = ReaderPtr->getTwistInputControlIndices(TwistIndex);
1214 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95693"></a>

## FDNAReader::GetTwistOutputJointIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1218 · function

```
TArrayView<const uint16> FDNAReader::GetTwistOutputJointIndices(uint16 TwistIndex) const
```

AST · строки 1218–1222

```
1220 Объявляет — const auto Indices = ReaderPtr->getTwistOutputJointIndices(TwistIndex);
1221 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95694"></a>

## FDNAReader::GetTwistBlendWeights

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1225 · function

```
TArrayView<const float> FDNAReader::GetTwistBlendWeights(uint16 TwistIndex) const
```

AST · строки 1225–1229

```
1227 Объявляет — const auto Values = ReaderPtr->getTwistBlendWeights(TwistIndex);
1228 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95695"></a>

## FDNAReader::GetSwingCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1232 · function

```
uint16 FDNAReader::GetSwingCount() const
```

Возвращает результат ReaderPtr->getSwingCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1232–1235

```
1234 Возвращает ReaderPtr->getSwingCount()
```

<a id="sym-95696"></a>

## FDNAReader::GetSwingSetupTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1238 · function

```
ETwistAxis FDNAReader::GetSwingSetupTwistAxis(uint16 SwingIndex) const
```

AST · строки 1238–1242

```
1240 Возвращает static_cast<ETwistAxis>(ReaderPtr->getSwingSetupTwistAxis(SwingIndex))
```

<a id="sym-95697"></a>

## FDNAReader::GetSwingInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1245 · function

```
TArrayView<const uint16> FDNAReader::GetSwingInputControlIndices(uint16 SwingIndex) const
```

AST · строки 1245–1249

```
1247 Объявляет — const auto Indices = ReaderPtr->getSwingInputControlIndices(SwingIndex);
1248 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95698"></a>

## FDNAReader::GetSwingOutputJointIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1252 · function

```
TArrayView<const uint16> FDNAReader::GetSwingOutputJointIndices(uint16 SwingIndex) const
```

AST · строки 1252–1256

```
1254 Объявляет — const auto Indices = ReaderPtr->getSwingOutputJointIndices(SwingIndex);
1255 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95699"></a>

## FDNAReader::GetSwingBlendWeights

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1259 · function

```
TArrayView<const float> FDNAReader::GetSwingBlendWeights(uint16 SwingIndex) const
```

AST · строки 1259–1263

```
1261 Объявляет — const auto Values = ReaderPtr->getSwingBlendWeights(SwingIndex);
1262 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95700"></a>

## FDNAReader::GetMLTypeCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1266 · function

```
uint16 FDNAReader::GetMLTypeCount() const
```

Возвращает результат ReaderPtr->getMLTypeCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1266–1269

```
1268 Возвращает ReaderPtr->getMLTypeCount()
```

<a id="sym-95701"></a>

## FDNAReader::GetMLOperationSetCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1272 · function

```
uint16 FDNAReader::GetMLOperationSetCount(uint16 MLTypeIndex) const
```

Возвращает результат ReaderPtr->getMLOperationSetCount с аргументами MLTypeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1272–1275

```
1274 Возвращает ReaderPtr->getMLOperationSetCount(MLTypeIndex)
```

<a id="sym-95702"></a>

## FDNAReader::GetMLOperationCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1278 · function

```
uint16 FDNAReader::GetMLOperationCount(uint16 MLTypeIndex,uint16 MLOperationSetIndex) const
```

Возвращает результат ReaderPtr->getMLOperationCount с аргументами MLTypeIndex, MLOperationSetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1278–1281

```
1280 Возвращает ReaderPtr->getMLOperationCount(MLTypeIndex, MLOperationSetIndex)
```

<a id="sym-95703"></a>

## FDNAReader::GetMLOperationType

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1284 · function

```
EMachineLearnedBehaviorOperationType FDNAReader::GetMLOperationType(uint16 MLTypeIndex,uint16 MLOperationSetIndex,uint16 MLOperationIndex) const
```

AST · строки 1284–1287

```
1286 Возвращает static_cast<EMachineLearnedBehaviorOperationType>(ReaderPtr->getMLOperationType(MLTypeIndex, MLOperationSetIndex, MLOperationIndex))
```

<a id="sym-95704"></a>

## FDNAReader::GetMLOperationParameters

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1290 · function

```
TArrayView<const uint32> FDNAReader::GetMLOperationParameters(uint16 MLTypeIndex,uint16 MLOperationSetIndex,uint16 MLOperationIndex) const
```

AST · строки 1290–1294

```
1292 Объявляет — const auto Values = ReaderPtr->getMLOperationParameters(MLTypeIndex, MLOperationSetIndex, MLOperationIndex);
1293 Возвращает TArrayView<const uint32>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95705"></a>

## FDNAReader::GetMLOperationDependencyOperationSetIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1297 · function

```
TArrayView<const uint16> FDNAReader::GetMLOperationDependencyOperationSetIndices(uint16 MLTypeIndex,uint16 MLOperationSetIndex,uint16 MLOperationIndex) const
```

AST · строки 1297–1301

```
1299 Объявляет — const auto Values = ReaderPtr->getMLOperationDependencyOperationSetIndices(MLTypeIndex, MLOperationSetIndex, MLOperationIndex);
1300 Возвращает TArrayView<const uint16>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95706"></a>

## FDNAReader::GetMLOperationDependencyOperationIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1304 · function

```
TArrayView<const uint16> FDNAReader::GetMLOperationDependencyOperationIndices(uint16 MLTypeIndex,uint16 MLOperationSetIndex,uint16 MLOperationIndex) const
```

AST · строки 1304–1308

```
1306 Объявляет — const auto Values = ReaderPtr->getMLOperationDependencyOperationIndices(MLTypeIndex, MLOperationSetIndex, MLOperationIndex);
1307 Возвращает TArrayView<const uint16>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95707"></a>

## FDNAReader::GetMLOperationIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1311 · function

```
uint16 FDNAReader::GetMLOperationIndexListCount(uint16 MLTypeIndex,uint16 MLOperationSetIndex) const
```

Возвращает результат ReaderPtr->getMLOperationIndexListCount с аргументами MLTypeIndex, MLOperationSetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1311–1314

```
1313 Возвращает ReaderPtr->getMLOperationIndexListCount(MLTypeIndex, MLOperationSetIndex)
```

<a id="sym-95708"></a>

## FDNAReader::GetMLOperationIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1317 · function

```
TArrayView<const uint16> FDNAReader::GetMLOperationIndicesForLOD(uint16 MLTypeIndex,uint16 MLOperationSetIndex,uint16 LOD) const
```

AST · строки 1317–1321

```
1319 Объявляет — const auto Values = ReaderPtr->getMLOperationIndicesForLOD(MLTypeIndex, MLOperationSetIndex, LOD);
1320 Возвращает TArrayView<const uint16>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95709"></a>

## FDNAReader::GetMLJointsInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1324 · function

```
TArrayView<const uint16> FDNAReader::GetMLJointsInputIndices() const
```

AST · строки 1324–1328

```
1326 Объявляет — const auto Values = ReaderPtr->getMLJointsInputIndices();
1327 Возвращает TArrayView<const uint16>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95710"></a>

## FDNAReader::GetMLJointsOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1331 · function

```
TArrayView<const uint16> FDNAReader::GetMLJointsOutputIndices() const
```

AST · строки 1331–1335

```
1333 Объявляет — const auto Values = ReaderPtr->getMLJointsOutputIndices();
1334 Возвращает TArrayView<const uint16>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95711"></a>

## FDNAReader::GetMLJointsParameterKeys

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1338 · function

```
TArrayView<const uint16> FDNAReader::GetMLJointsParameterKeys() const
```

AST · строки 1338–1342

```
1340 Объявляет — const auto Values = ReaderPtr->getMLJointsParameterKeys();
1341 Возвращает TArrayView<const uint16>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95712"></a>

## FDNAReader::GetMLJointsParameterValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAReaderAdapter.h, строка 1345 · function

```
TArrayView<const uint16> FDNAReader::GetMLJointsParameterValues() const
```

AST · строки 1345–1349

```
1347 Объявляет — const auto Values = ReaderPtr->getMLJointsParameterValues();
1348 Возвращает TArrayView<const uint16>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95713"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAToSkelMeshMap.h, строка 14 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDNAToSkelMeshMap,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-95714"></a>

## FDNABlendShapeTarget::FDNABlendShapeTarget

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAToSkelMeshMap.h, строка 21 · function

```
FDNABlendShapeTarget::FDNABlendShapeTarget()
```

AST · строки 21–25

```
22 Инициализирует — : MeshIndex(INDEX_NONE) , TargetIndex(INDEX_NONE)
24 Пустое тело функции.
```

<a id="sym-95715"></a>

## FDNABlendShapeTarget::FDNABlendShapeTarget

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAToSkelMeshMap.h, строка 27 · function

```
FDNABlendShapeTarget::FDNABlendShapeTarget(const int16 InMeshIndex,const int16 InTargetIndex)
```

AST · строки 27–31

```
28 Инициализирует — : MeshIndex(InMeshIndex) , TargetIndex(InTargetIndex)
30 Пустое тело функции.
```

<a id="sym-95716"></a>

## FDNAToSkelMeshMap::FDNAToSkelMeshMap

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAToSkelMeshMap.h, строка 42 · function

```
FDNAToSkelMeshMap::FDNAToSkelMeshMap()
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-95717"></a>

## FDNAToSkelMeshMap::InitBaseMesh

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAToSkelMeshMap.h, строка 48 · prototype

```
UE_API void FDNAToSkelMeshMap::InitBaseMesh(IDNAReader * InSourceDNAReader,USkeletalMesh * InTargetSkeletalMesh)
```

[Разбор связанной реализации](symbols-0095.md#sym-94424)

Комментарий исходника

```
Creates vertex map between source DNA and target SkelMesh, and stores DNAReader
Enough for updating neutral meshes, but not for updating joints and morphtargets; call the next method for that
TODO: When ImportedModel is added to runtime, WITH_EDITORONLY_DATA should be removed*
```

<a id="sym-95718"></a>

## FDNAToSkelMeshMap::MapJoints

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAToSkelMeshMap.h, строка 50 · prototype

```
UE_API void FDNAToSkelMeshMap::MapJoints(IDNAReader * InDNAReader)
```

[Разбор связанной реализации](symbols-0095.md#sym-94427)

Комментарий исходника

```
Creates map for updating joints; needs to be called before playing animation on the rig *
```

<a id="sym-95719"></a>

## FDNAToSkelMeshMap::GetMappedJointCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAToSkelMeshMap.h, строка 52 · function

```
int32 FDNAToSkelMeshMap::GetMappedJointCount() const
```

Возвращает результат RLJointToUEBoneIndices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает RLJointToUEBoneIndices.Num()
```

<a id="sym-95720"></a>

## FDNAToSkelMeshMap::MapMorphTargets

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAToSkelMeshMap.h, строка 57 · prototype

```
UE_API void FDNAToSkelMeshMap::MapMorphTargets(IDNAReader * InDNAReader)
```

[Разбор связанной реализации](symbols-0095.md#sym-94428)

Комментарий исходника

```
Creates map for updating morph targets; needs to be called before playing animation on the rig *
```

<a id="sym-95721"></a>

## FDNAToSkelMeshMap::InitFromDNAAsset

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAToSkelMeshMap.h, строка 61 · prototype

```
UE_API bool FDNAToSkelMeshMap::InitFromDNAAsset(USkeletalMesh * InSkelMesh)
```

[Разбор связанной реализации](symbols-0095.md#sym-94425)

Комментарий исходника

```
Creates mappings between source DNA stored in DNAAsset AssetUserData attached to SkeletalMesh;
Uses FSkeletalMeshDNAReader to be able to read geometry which, in this case, is NOT present in the DNAAsset *
```

<a id="sym-95722"></a>

## FDNAToSkelMeshMap::InitVertexMap

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAToSkelMeshMap.h, строка 62 · prototype

```
UE_API void FDNAToSkelMeshMap::InitVertexMap(IDNAReader * InDNAReader)
```

[Разбор связанной реализации](symbols-0095.md#sym-94426)

<a id="sym-95723"></a>

## FDNAToSkelMeshMap::GetUEBoneIndex

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAToSkelMeshMap.h, строка 65 · function

```
int32 FDNAToSkelMeshMap::GetUEBoneIndex(int32 InRLJointIndex)
```

Возвращает результат индексирования RLJointToUEBoneIndices значением InRLJointIndex. Проверка допустимости индекса внутри оператора [] зависит от типа RLJointToUEBoneIndices.

AST · строки 65–68

```
67 Возвращает RLJointToUEBoneIndices[InRLJointIndex]
```

<a id="sym-95724"></a>

## FDNAToSkelMeshMap::GetMeshBlendShapeTargets

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAToSkelMeshMap.h, строка 70 · function

```
TArray<FDNABlendShapeTarget> & FDNAToSkelMeshMap::GetMeshBlendShapeTargets()
```

Границы Ctags · строки 70–73

```
72 Возвращает MeshBlendShapeTargets
```

<a id="sym-95725"></a>

## CalculateDNADataLayerBitmask

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAUtils.h, строка 26 · prototype

```
dna::DataLayer CalculateDNADataLayerBitmask(EDNADataLayer Layer)
```

[Разбор связанной реализации](symbols-0095.md#sym-94429)

<a id="sym-95726"></a>

## LoadDNAFromStream

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAUtils.h, строка 28 · prototype

```
TSharedPtr<IDNAReader> LoadDNAFromStream(dna::BoundedIOStream * Stream,const FDNAConfig & DNAConfig={})
```

[Разбор связанной реализации](symbols-0095.md#sym-94435)

<a id="sym-95727"></a>

## LoadDNAFromBuffer

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAUtils.h, строка 29 · prototype

```
TSharedPtr<IDNAReader> LoadDNAFromBuffer(TArray<uint8> * DNABuffer,const FDNAConfig & DNAConfig={})
```

[Разбор связанной реализации](symbols-0095.md#sym-94440)

<a id="sym-95728"></a>

## LoadDNAFromFile

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAUtils.h, строка 30 · prototype

```
TSharedPtr<IDNAReader> LoadDNAFromFile(const FString & Path,const FDNAConfig & DNAConfig={})
```

[Разбор связанной реализации](symbols-0095.md#sym-94438)

<a id="sym-95729"></a>

## SaveDNAToStream

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAUtils.h, строка 32 · prototype

```
void SaveDNAToStream(const IDNAReader * Reader,EDNADataLayer Layer,TNotNull<dna::BoundedIOStream * > Stream)
```

[Разбор связанной реализации](symbols-0095.md#sym-94447)

<a id="sym-95730"></a>

## SaveDNAToBuffer

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAUtils.h, строка 33 · prototype

```
void SaveDNAToBuffer(const IDNAReader * Reader,EDNADataLayer Layer,TArray<uint8> & DNABuffer)
```

[Разбор связанной реализации](symbols-0095.md#sym-94448)

<a id="sym-95731"></a>

## SaveDNAToFile

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAUtils.h, строка 34 · prototype

```
void SaveDNAToFile(const IDNAReader * Reader,EDNADataLayer Layer,const FString & Path)
```

[Разбор связанной реализации](symbols-0095.md#sym-94449)

<a id="sym-95732"></a>

## ReadDNAFromStream

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAUtils.h, строка 37 · prototype

```
TSharedPtr<IDNAReader> ReadDNAFromStream(dna::BoundedIOStream * Stream,const FDNAConfig & DNAConfig={})
```

[Разбор связанной реализации](symbols-0095.md#sym-94436)

Комментарий исходника

```
To be used as legacy (returning FLegacyDNAReader)
```

<a id="sym-95733"></a>

## ReadDNAFromFile

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAUtils.h, строка 38 · prototype

```
TSharedPtr<IDNAReader> ReadDNAFromFile(const FString & Path,EDNADataLayer Layer=EDNADataLayer::All,uint16_t MaxLOD=0)
```

[Разбор связанной реализации](symbols-0095.md#sym-94442)

<a id="sym-95734"></a>

## ReadDNAFromFile

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAUtils.h, строка 39 · prototype

```
TSharedPtr<IDNAReader> ReadDNAFromFile(const FString & Path,EDNADataLayer Layer,TArrayView<uint16_t> LODs)
```

[Разбор связанной реализации](symbols-0095.md#sym-94443)

<a id="sym-95735"></a>

## ReadDNAFromBuffer

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAUtils.h, строка 40 · prototype

```
TSharedPtr<IDNAReader> ReadDNAFromBuffer(TArray<uint8> * DNABuffer,EDNADataLayer Layer=EDNADataLayer::All,uint16_t MaxLOD=0)
```

[Разбор связанной реализации](symbols-0095.md#sym-94444)

<a id="sym-95736"></a>

## ReadDNAFromBuffer

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAUtils.h, строка 41 · prototype

```
TSharedPtr<IDNAReader> ReadDNAFromBuffer(TArray<uint8> * DNABuffer,EDNADataLayer Layer,TArrayView<uint16_t> LODs)
```

[Разбор связанной реализации](symbols-0095.md#sym-94445)

<a id="sym-95737"></a>

## ReadStreamFromDNA

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAUtils.h, строка 43 · prototype

```
TArray<uint8> ReadStreamFromDNA(const IDNAReader * Reader,EDNADataLayer Layer)
```

[Разбор связанной реализации](symbols-0095.md#sym-94446)

<a id="sym-95738"></a>

## WriteDNAToFile

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAUtils.h, строка 44 · prototype

```
void WriteDNAToFile(const IDNAReader * Reader,EDNADataLayer Layer,const FString & Path)
```

[Разбор связанной реализации](symbols-0095.md#sym-94450)

<a id="sym-95739"></a>

## LoadDNAAssetFromFile

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAUtils.h, строка 47 · prototype

```
TObjectPtr<class UDNAAsset> LoadDNAAssetFromFile(const FString & InFilePath,UObject * InOuter,EDNADataLayer InLayer=EDNADataLayer::All)
```

[Разбор связанной реализации](symbols-0095.md#sym-94453)

Комментарий исходника

```
Creates a new DNA asset with behavior/geometry data set. FileHelper is used to load dna data from specified file
```

<a id="sym-95740"></a>

## GetDNAAssetFromFile

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAUtils.h, строка 49 · prototype

```
TObjectPtr<class UDNAAsset> GetDNAAssetFromFile(const FString & InFilePath,UObject * InOuter,EDNADataLayer InLayer=EDNADataLayer::All)
```

[Разбор связанной реализации](symbols-0095.md#sym-94454)

Комментарий исходника

```
UE_DEPRECATED(5.8, "Use GetDNAFromFile instead.")
```

<a id="sym-95741"></a>

## ReadDNAAssetFromFile

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/DNAUtils.h, строка 50 · prototype

```
TObjectPtr<class UDNA> ReadDNAAssetFromFile(const FString & InFilePath,UObject * InOuter,EDNADataLayer InLayer=EDNADataLayer::All)
```

[Разбор связанной реализации](symbols-0095.md#sym-94452)

<a id="sym-95742"></a>

## FLegacyDNAReader::FLegacyDNAReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 16 · prototype

```
FLegacyDNAReader::FLegacyDNAReader(TWrappedReader * Source,const FDNAConfig & InConfig)
```

[Разбор связанной реализации](symbols-0096.md#sym-95920)

<a id="sym-95743"></a>

## FLegacyDNAReader::~FLegacyDNAReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 17 · prototype

```
FLegacyDNAReader::~FLegacyDNAReader()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-95744"></a>

## FLegacyDNAReader::FLegacyDNAReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 19 · prototype

```
FLegacyDNAReader::FLegacyDNAReader(const FLegacyDNAReader &)
```

Явное объявление · строки 19–19

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-95745"></a>

## FLegacyDNAReader::operator =

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 20 · prototype

```
FLegacyDNAReader & FLegacyDNAReader::operator =(const FLegacyDNAReader &)
```

Явное объявление · строки 20–20

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-95746"></a>

## FLegacyDNAReader::FLegacyDNAReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 22 · prototype

```
FLegacyDNAReader::FLegacyDNAReader(FLegacyDNAReader &&)
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-95747"></a>

## FLegacyDNAReader::operator =

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 23 · prototype

```
FLegacyDNAReader & FLegacyDNAReader::operator =(FLegacyDNAReader &&)
```

Явное объявление · строки 23–23

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-95748"></a>

## FLegacyDNAReader::GetFileFormatGeneration

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 26 · prototype

```
uint16 FLegacyDNAReader::GetFileFormatGeneration() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95925)

Комментарий исходника

```
Header
```

<a id="sym-95749"></a>

## FLegacyDNAReader::GetFileFormatVersion

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 27 · prototype

```
uint16 FLegacyDNAReader::GetFileFormatVersion() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95926)

<a id="sym-95750"></a>

## FLegacyDNAReader::GetName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 29 · prototype

```
FString FLegacyDNAReader::GetName() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95927)

Комментарий исходника

```
Descriptor
```

<a id="sym-95751"></a>

## FLegacyDNAReader::GetArchetype

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 30 · prototype

```
EArchetype FLegacyDNAReader::GetArchetype() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95928)

<a id="sym-95752"></a>

## FLegacyDNAReader::GetGender

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 31 · prototype

```
EGender FLegacyDNAReader::GetGender() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95929)

<a id="sym-95753"></a>

## FLegacyDNAReader::GetAge

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 32 · prototype

```
uint16 FLegacyDNAReader::GetAge() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95930)

<a id="sym-95754"></a>

## FLegacyDNAReader::GetMetaDataCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 33 · prototype

```
uint32 FLegacyDNAReader::GetMetaDataCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95931)

<a id="sym-95755"></a>

## FLegacyDNAReader::GetMetaDataKey

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 34 · prototype

```
FString FLegacyDNAReader::GetMetaDataKey(uint32 Index) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95932)

<a id="sym-95756"></a>

## FLegacyDNAReader::GetMetaDataValue

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 35 · prototype

```
FString FLegacyDNAReader::GetMetaDataValue(const FString & Key) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95933)

<a id="sym-95757"></a>

## FLegacyDNAReader::GetTranslationUnit

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 36 · prototype

```
ETranslationUnit FLegacyDNAReader::GetTranslationUnit() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95934)

<a id="sym-95758"></a>

## FLegacyDNAReader::GetRotationUnit

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 37 · prototype

```
ERotationUnit FLegacyDNAReader::GetRotationUnit() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95935)

<a id="sym-95759"></a>

## FLegacyDNAReader::GetCoordinateSystem

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 38 · prototype

```
FCoordinateSystem FLegacyDNAReader::GetCoordinateSystem() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95936)

<a id="sym-95760"></a>

## FLegacyDNAReader::GetRotationSequence

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 39 · prototype

```
ERotationSequence FLegacyDNAReader::GetRotationSequence() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95937)

<a id="sym-95761"></a>

## FLegacyDNAReader::GetRotationSign

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 40 · prototype

```
FRotationSign FLegacyDNAReader::GetRotationSign() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95938)

<a id="sym-95762"></a>

## FLegacyDNAReader::GetFaceWindingOrder

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 41 · prototype

```
EFaceWindingOrder FLegacyDNAReader::GetFaceWindingOrder() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95940)

<a id="sym-95763"></a>

## FLegacyDNAReader::GetLODCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 42 · prototype

```
uint16 FLegacyDNAReader::GetLODCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95941)

<a id="sym-95764"></a>

## FLegacyDNAReader::GetDBMaxLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 43 · prototype

```
uint16 FLegacyDNAReader::GetDBMaxLOD() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95942)

<a id="sym-95765"></a>

## FLegacyDNAReader::GetDBComplexity

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 44 · prototype

```
FString FLegacyDNAReader::GetDBComplexity() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95943)

<a id="sym-95766"></a>

## FLegacyDNAReader::GetDBName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 45 · prototype

```
FString FLegacyDNAReader::GetDBName() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95944)

<a id="sym-95767"></a>

## FLegacyDNAReader::GetGUIControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 47 · prototype

```
uint16 FLegacyDNAReader::GetGUIControlCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95945)

Комментарий исходника

```
Definition
```

<a id="sym-95768"></a>

## FLegacyDNAReader::GetGUIControlName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 48 · prototype

```
FString FLegacyDNAReader::GetGUIControlName(uint16 Index) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95946)

<a id="sym-95769"></a>

## FLegacyDNAReader::GetRawControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 49 · prototype

```
uint16 FLegacyDNAReader::GetRawControlCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95947)

<a id="sym-95770"></a>

## FLegacyDNAReader::GetRawControlName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 50 · prototype

```
FString FLegacyDNAReader::GetRawControlName(uint16 Index) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95948)

<a id="sym-95771"></a>

## FLegacyDNAReader::GetJointCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 51 · prototype

```
uint16 FLegacyDNAReader::GetJointCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95949)

<a id="sym-95772"></a>

## FLegacyDNAReader::GetJointName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 52 · prototype

```
FString FLegacyDNAReader::GetJointName(uint16 Index) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95950)

<a id="sym-95773"></a>

## FLegacyDNAReader::GetJointIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 53 · prototype

```
uint16 FLegacyDNAReader::GetJointIndexListCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95951)

<a id="sym-95774"></a>

## FLegacyDNAReader::GetJointIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 54 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetJointIndicesForLOD(uint16 LOD) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95952)

<a id="sym-95775"></a>

## FLegacyDNAReader::GetJointParentIndex

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 55 · prototype

```
uint16 FLegacyDNAReader::GetJointParentIndex(uint16 Index) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95953)

<a id="sym-95776"></a>

## FLegacyDNAReader::GetBlendShapeChannelCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 56 · prototype

```
uint16 FLegacyDNAReader::GetBlendShapeChannelCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95954)

<a id="sym-95777"></a>

## FLegacyDNAReader::GetBlendShapeChannelName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 57 · prototype

```
FString FLegacyDNAReader::GetBlendShapeChannelName(uint16 Index) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95955)

<a id="sym-95778"></a>

## FLegacyDNAReader::GetBlendShapeChannelIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 58 · prototype

```
uint16 FLegacyDNAReader::GetBlendShapeChannelIndexListCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95956)

<a id="sym-95779"></a>

## FLegacyDNAReader::GetBlendShapeChannelIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 59 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetBlendShapeChannelIndicesForLOD(uint16 LOD) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95957)

<a id="sym-95780"></a>

## FLegacyDNAReader::GetAnimatedMapCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 60 · prototype

```
uint16 FLegacyDNAReader::GetAnimatedMapCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95958)

<a id="sym-95781"></a>

## FLegacyDNAReader::GetAnimatedMapName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 61 · prototype

```
FString FLegacyDNAReader::GetAnimatedMapName(uint16 Index) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95959)

<a id="sym-95782"></a>

## FLegacyDNAReader::GetAnimatedMapIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 62 · prototype

```
uint16 FLegacyDNAReader::GetAnimatedMapIndexListCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95960)

<a id="sym-95783"></a>

## FLegacyDNAReader::GetAnimatedMapIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 63 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetAnimatedMapIndicesForLOD(uint16 LOD) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95961)

<a id="sym-95784"></a>

## FLegacyDNAReader::GetMeshCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 64 · prototype

```
uint16 FLegacyDNAReader::GetMeshCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95962)

<a id="sym-95785"></a>

## FLegacyDNAReader::GetMeshName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 65 · prototype

```
FString FLegacyDNAReader::GetMeshName(uint16 Index) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95963)

<a id="sym-95786"></a>

## FLegacyDNAReader::GetMeshIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 66 · prototype

```
uint16 FLegacyDNAReader::GetMeshIndexListCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95964)

<a id="sym-95787"></a>

## FLegacyDNAReader::GetMeshIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 67 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetMeshIndicesForLOD(uint16 LOD) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95965)

<a id="sym-95788"></a>

## FLegacyDNAReader::GetMeshBlendShapeChannelMappingCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 68 · prototype

```
uint16 FLegacyDNAReader::GetMeshBlendShapeChannelMappingCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95966)

<a id="sym-95789"></a>

## FLegacyDNAReader::GetMeshBlendShapeChannelMapping

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 69 · prototype

```
FMeshBlendShapeChannelMapping FLegacyDNAReader::GetMeshBlendShapeChannelMapping(uint16 Index) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95967)

<a id="sym-95790"></a>

## FLegacyDNAReader::GetMeshBlendShapeChannelMappingIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 70 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetMeshBlendShapeChannelMappingIndicesForLOD(uint16 LOD) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95968)

<a id="sym-95791"></a>

## FLegacyDNAReader::GetNeutralJointTranslation

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 71 · prototype

```
FVector FLegacyDNAReader::GetNeutralJointTranslation(uint16 Index) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95969)

<a id="sym-95792"></a>

## FLegacyDNAReader::GetNeutralJointRotation

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 72 · prototype

```
FVector FLegacyDNAReader::GetNeutralJointRotation(uint16 Index) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95970)

<a id="sym-95793"></a>

## FLegacyDNAReader::GetGUIToRawInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 74 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetGUIToRawInputIndices() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95971)

Комментарий исходника

```
Behavior
```

<a id="sym-95794"></a>

## FLegacyDNAReader::GetGUIToRawOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 75 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetGUIToRawOutputIndices() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95972)

<a id="sym-95795"></a>

## FLegacyDNAReader::GetGUIToRawFromValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 76 · prototype

```
TArrayView<const float> FLegacyDNAReader::GetGUIToRawFromValues() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95973)

<a id="sym-95796"></a>

## FLegacyDNAReader::GetGUIToRawToValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 77 · prototype

```
TArrayView<const float> FLegacyDNAReader::GetGUIToRawToValues() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95974)

<a id="sym-95797"></a>

## FLegacyDNAReader::GetGUIToRawSlopeValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 78 · prototype

```
TArrayView<const float> FLegacyDNAReader::GetGUIToRawSlopeValues() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95975)

<a id="sym-95798"></a>

## FLegacyDNAReader::GetGUIToRawCutValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 79 · prototype

```
TArrayView<const float> FLegacyDNAReader::GetGUIToRawCutValues() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95976)

<a id="sym-95799"></a>

## FLegacyDNAReader::GetPSDCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 80 · prototype

```
uint16 FLegacyDNAReader::GetPSDCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95977)

<a id="sym-95800"></a>

## FLegacyDNAReader::GetPSDRowIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 81 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetPSDRowIndices() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95978)

<a id="sym-95801"></a>

## FLegacyDNAReader::GetPSDColumnIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 82 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetPSDColumnIndices() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95979)

<a id="sym-95802"></a>

## FLegacyDNAReader::GetPSDValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 83 · prototype

```
TArrayView<const float> FLegacyDNAReader::GetPSDValues() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95980)

<a id="sym-95803"></a>

## FLegacyDNAReader::GetJointRowCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 84 · prototype

```
uint16 FLegacyDNAReader::GetJointRowCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95981)

<a id="sym-95804"></a>

## FLegacyDNAReader::GetJointColumnCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 85 · prototype

```
uint16 FLegacyDNAReader::GetJointColumnCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95982)

<a id="sym-95805"></a>

## FLegacyDNAReader::GetJointVariableAttributeIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 86 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetJointVariableAttributeIndices(uint16 LOD) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95983)

<a id="sym-95806"></a>

## FLegacyDNAReader::GetJointGroupCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 87 · prototype

```
uint16 FLegacyDNAReader::GetJointGroupCount() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95984)

<a id="sym-95807"></a>

## FLegacyDNAReader::GetJointGroupLODs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 88 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetJointGroupLODs(uint16 JointGroupIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95985)

<a id="sym-95808"></a>

## FLegacyDNAReader::GetJointGroupInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 89 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetJointGroupInputIndices(uint16 JointGroupIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95986)

<a id="sym-95809"></a>

## FLegacyDNAReader::GetJointGroupOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 90 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetJointGroupOutputIndices(uint16 JointGroupIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95987)

<a id="sym-95810"></a>

## FLegacyDNAReader::GetJointGroupValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 91 · prototype

```
TArrayView<const float> FLegacyDNAReader::GetJointGroupValues(uint16 JointGroupIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95988)

<a id="sym-95811"></a>

## FLegacyDNAReader::GetJointGroupJointIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 92 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetJointGroupJointIndices(uint16 JointGroupIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-95989)

<a id="sym-95812"></a>

## FLegacyDNAReader::GetBlendShapeChannelLODs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 93 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetBlendShapeChannelLODs() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95990)

<a id="sym-95813"></a>

## FLegacyDNAReader::GetBlendShapeChannelOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 94 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetBlendShapeChannelOutputIndices() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95991)

<a id="sym-95814"></a>

## FLegacyDNAReader::GetBlendShapeChannelInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 95 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetBlendShapeChannelInputIndices() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95992)

<a id="sym-95815"></a>

## FLegacyDNAReader::GetAnimatedMapLODs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 96 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetAnimatedMapLODs() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95993)

<a id="sym-95816"></a>

## FLegacyDNAReader::GetAnimatedMapInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 97 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetAnimatedMapInputIndices() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95994)

<a id="sym-95817"></a>

## FLegacyDNAReader::GetAnimatedMapOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 98 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetAnimatedMapOutputIndices() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95995)

<a id="sym-95818"></a>

## FLegacyDNAReader::GetAnimatedMapFromValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 99 · prototype

```
TArrayView<const float> FLegacyDNAReader::GetAnimatedMapFromValues() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95996)

<a id="sym-95819"></a>

## FLegacyDNAReader::GetAnimatedMapToValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 100 · prototype

```
TArrayView<const float> FLegacyDNAReader::GetAnimatedMapToValues() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95997)

<a id="sym-95820"></a>

## FLegacyDNAReader::GetAnimatedMapSlopeValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 101 · prototype

```
TArrayView<const float> FLegacyDNAReader::GetAnimatedMapSlopeValues() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95998)

<a id="sym-95821"></a>

## FLegacyDNAReader::GetAnimatedMapCutValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 102 · prototype

```
TArrayView<const float> FLegacyDNAReader::GetAnimatedMapCutValues() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95999)

<a id="sym-95822"></a>

## FLegacyDNAReader::GetVertexPositionCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 104 · prototype

```
uint32 FLegacyDNAReader::GetVertexPositionCount(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0096.md#sym-96000)

Комментарий исходника

```
Geometry
```

<a id="sym-95823"></a>

## FLegacyDNAReader::GetVertexPosition

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 105 · prototype

```
FVector FLegacyDNAReader::GetVertexPosition(uint16 MeshIndex,uint32 VertexIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96001)

<a id="sym-95824"></a>

## FLegacyDNAReader::GetVertexPositionXs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 106 · prototype

```
TArrayView<const float> FLegacyDNAReader::GetVertexPositionXs(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96002)

<a id="sym-95825"></a>

## FLegacyDNAReader::GetVertexPositionYs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 107 · prototype

```
TArrayView<const float> FLegacyDNAReader::GetVertexPositionYs(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96003)

<a id="sym-95826"></a>

## FLegacyDNAReader::GetVertexPositionZs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 108 · prototype

```
TArrayView<const float> FLegacyDNAReader::GetVertexPositionZs(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96004)

<a id="sym-95827"></a>

## FLegacyDNAReader::GetVertexTextureCoordinateCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 109 · prototype

```
uint32 FLegacyDNAReader::GetVertexTextureCoordinateCount(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96005)

<a id="sym-95828"></a>

## FLegacyDNAReader::GetVertexTextureCoordinate

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 110 · prototype

```
FTextureCoordinate FLegacyDNAReader::GetVertexTextureCoordinate(uint16 MeshIndex,uint32 TextureCoordinateIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96006)

<a id="sym-95829"></a>

## FLegacyDNAReader::GetVertexNormalCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 111 · prototype

```
uint32 FLegacyDNAReader::GetVertexNormalCount(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96007)

<a id="sym-95830"></a>

## FLegacyDNAReader::GetVertexNormal

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 112 · prototype

```
FVector FLegacyDNAReader::GetVertexNormal(uint16 MeshIndex,uint32 NormalIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96008)

<a id="sym-95831"></a>

## FLegacyDNAReader::GetFaceCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 113 · prototype

```
uint32 FLegacyDNAReader::GetFaceCount(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96009)

<a id="sym-95832"></a>

## FLegacyDNAReader::GetFaceVertexLayoutIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 114 · prototype

```
TArrayView<const uint32> FLegacyDNAReader::GetFaceVertexLayoutIndices(uint16 MeshIndex,uint32 FaceIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96010)

<a id="sym-95833"></a>

## FLegacyDNAReader::GetVertexLayoutCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 115 · prototype

```
uint32 FLegacyDNAReader::GetVertexLayoutCount(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96011)

<a id="sym-95834"></a>

## FLegacyDNAReader::GetVertexLayout

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 116 · prototype

```
FVertexLayout FLegacyDNAReader::GetVertexLayout(uint16 MeshIndex,uint32 LayoutIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96012)

<a id="sym-95835"></a>

## FLegacyDNAReader::GetMaximumInfluencePerVertex

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 117 · prototype

```
uint16 FLegacyDNAReader::GetMaximumInfluencePerVertex(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96013)

<a id="sym-95836"></a>

## FLegacyDNAReader::GetSkinWeightsCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 118 · prototype

```
uint32 FLegacyDNAReader::GetSkinWeightsCount(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96014)

<a id="sym-95837"></a>

## FLegacyDNAReader::GetSkinWeightsValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 119 · prototype

```
TArrayView<const float> FLegacyDNAReader::GetSkinWeightsValues(uint16 MeshIndex,uint32 VertexIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96015)

<a id="sym-95838"></a>

## FLegacyDNAReader::GetSkinWeightsJointIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 120 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetSkinWeightsJointIndices(uint16 MeshIndex,uint32 VertexIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96016)

<a id="sym-95839"></a>

## FLegacyDNAReader::GetBlendShapeTargetCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 121 · prototype

```
uint16 FLegacyDNAReader::GetBlendShapeTargetCount(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96017)

<a id="sym-95840"></a>

## FLegacyDNAReader::GetBlendShapeChannelIndex

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 122 · prototype

```
uint16 FLegacyDNAReader::GetBlendShapeChannelIndex(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96018)

<a id="sym-95841"></a>

## FLegacyDNAReader::GetBlendShapeTargetDeltaCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 123 · prototype

```
uint32 FLegacyDNAReader::GetBlendShapeTargetDeltaCount(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96019)

<a id="sym-95842"></a>

## FLegacyDNAReader::GetBlendShapeTargetDelta

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 124 · prototype

```
FVector FLegacyDNAReader::GetBlendShapeTargetDelta(uint16 MeshIndex,uint16 BlendShapeTargetIndex,uint32 DeltaIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96020)

<a id="sym-95843"></a>

## FLegacyDNAReader::GetBlendShapeTargetDeltaXs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 125 · prototype

```
TArrayView<const float> FLegacyDNAReader::GetBlendShapeTargetDeltaXs(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96021)

<a id="sym-95844"></a>

## FLegacyDNAReader::GetBlendShapeTargetDeltaYs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 126 · prototype

```
TArrayView<const float> FLegacyDNAReader::GetBlendShapeTargetDeltaYs(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96022)

<a id="sym-95845"></a>

## FLegacyDNAReader::GetBlendShapeTargetDeltaZs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 127 · prototype

```
TArrayView<const float> FLegacyDNAReader::GetBlendShapeTargetDeltaZs(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96023)

<a id="sym-95846"></a>

## FLegacyDNAReader::GetBlendShapeTargetVertexIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 128 · prototype

```
TArrayView<const uint32> FLegacyDNAReader::GetBlendShapeTargetVertexIndices(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96024)

<a id="sym-95847"></a>

## FLegacyDNAReader::GetMLControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 130 · prototype

```
uint16 FLegacyDNAReader::GetMLControlCount() const
```

[Разбор связанной реализации](symbols-0097.md#sym-96025)

Комментарий исходника

```
Machine Learned Behavior
```

<a id="sym-95848"></a>

## FLegacyDNAReader::GetMLControlName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 131 · prototype

```
FString FLegacyDNAReader::GetMLControlName(uint16 Index) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96026)

<a id="sym-95849"></a>

## FLegacyDNAReader::GetNeuralNetworkCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 132 · prototype

```
uint16 FLegacyDNAReader::GetNeuralNetworkCount() const
```

[Разбор связанной реализации](symbols-0097.md#sym-96027)

<a id="sym-95850"></a>

## FLegacyDNAReader::GetNeuralNetworkIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 133 · prototype

```
uint16 FLegacyDNAReader::GetNeuralNetworkIndexListCount() const
```

[Разбор связанной реализации](symbols-0097.md#sym-96028)

<a id="sym-95851"></a>

## FLegacyDNAReader::GetNeuralNetworkIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 134 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetNeuralNetworkIndicesForLOD(uint16 LOD) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96029)

<a id="sym-95852"></a>

## FLegacyDNAReader::GetMeshRegionCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 135 · prototype

```
uint16 FLegacyDNAReader::GetMeshRegionCount(uint16 MeshIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96030)

<a id="sym-95853"></a>

## FLegacyDNAReader::GetMeshRegionName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 136 · prototype

```
FString FLegacyDNAReader::GetMeshRegionName(uint16 MeshIndex,uint16 RegionIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96031)

<a id="sym-95854"></a>

## FLegacyDNAReader::GetNeuralNetworkIndicesForMeshRegion

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 137 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetNeuralNetworkIndicesForMeshRegion(uint16 MeshIndex,uint16 RegionIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96032)

<a id="sym-95855"></a>

## FLegacyDNAReader::GetNeuralNetworkInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 138 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetNeuralNetworkInputIndices(uint16 NetIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96033)

<a id="sym-95856"></a>

## FLegacyDNAReader::GetNeuralNetworkOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 139 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetNeuralNetworkOutputIndices(uint16 NetIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96034)

<a id="sym-95857"></a>

## FLegacyDNAReader::GetNeuralNetworkLayerCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 140 · prototype

```
uint16 FLegacyDNAReader::GetNeuralNetworkLayerCount(uint16 NetIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96035)

<a id="sym-95858"></a>

## FLegacyDNAReader::GetNeuralNetworkLayerActivationFunction

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 141 · prototype

```
EActivationFunction FLegacyDNAReader::GetNeuralNetworkLayerActivationFunction(uint16 NetIndex,uint16 LayerIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96036)

<a id="sym-95859"></a>

## FLegacyDNAReader::GetNeuralNetworkLayerActivationFunctionParameters

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 142 · prototype

```
TArrayView<const float> FLegacyDNAReader::GetNeuralNetworkLayerActivationFunctionParameters(uint16 NetIndex,uint16 LayerIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96037)

<a id="sym-95860"></a>

## FLegacyDNAReader::GetNeuralNetworkLayerBiases

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 143 · prototype

```
TArrayView<const float> FLegacyDNAReader::GetNeuralNetworkLayerBiases(uint16 NetIndex,uint16 LayerIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96038)

<a id="sym-95861"></a>

## FLegacyDNAReader::GetNeuralNetworkLayerWeights

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 144 · prototype

```
TArrayView<const float> FLegacyDNAReader::GetNeuralNetworkLayerWeights(uint16 NetIndex,uint16 LayerIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96039)

<a id="sym-95862"></a>

## FLegacyDNAReader::GetJointTranslationRepresentation

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 146 · prototype

```
ETranslationRepresentation FLegacyDNAReader::GetJointTranslationRepresentation(uint16 JointIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96040)

Комментарий исходника

```
JointBehaviorMetadataReader
```

<a id="sym-95863"></a>

## FLegacyDNAReader::GetJointRotationRepresentation

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 147 · prototype

```
ERotationRepresentation FLegacyDNAReader::GetJointRotationRepresentation(uint16 JointIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96041)

<a id="sym-95864"></a>

## FLegacyDNAReader::GetJointScaleRepresentation

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 148 · prototype

```
EScaleRepresentation FLegacyDNAReader::GetJointScaleRepresentation(uint16 JointIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96042)

<a id="sym-95865"></a>

## FLegacyDNAReader::GetRBFPoseCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 150 · prototype

```
uint16 FLegacyDNAReader::GetRBFPoseCount() const
```

[Разбор связанной реализации](symbols-0097.md#sym-96043)

Комментарий исходника

```
RBFBehavior
```

<a id="sym-95866"></a>

## FLegacyDNAReader::GetRBFPoseName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 151 · prototype

```
FString FLegacyDNAReader::GetRBFPoseName(uint16 PoseIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96044)

<a id="sym-95867"></a>

## FLegacyDNAReader::GetRBFPoseJointOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 152 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetRBFPoseJointOutputIndices(uint16 PoseIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96045)

<a id="sym-95868"></a>

## FLegacyDNAReader::GetRBFPoseBlendShapeChannelOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 153 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetRBFPoseBlendShapeChannelOutputIndices(uint16 PoseIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96046)

<a id="sym-95869"></a>

## FLegacyDNAReader::GetRBFPoseAnimatedMapOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 154 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetRBFPoseAnimatedMapOutputIndices(uint16 PoseIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96047)

<a id="sym-95870"></a>

## FLegacyDNAReader::GetRBFPoseJointOutputValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 155 · prototype

```
TArrayView<const float> FLegacyDNAReader::GetRBFPoseJointOutputValues(uint16 PoseIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96048)

<a id="sym-95871"></a>

## FLegacyDNAReader::GetRBFPoseScale

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 156 · prototype

```
float FLegacyDNAReader::GetRBFPoseScale(uint16 PoseIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96049)

<a id="sym-95872"></a>

## FLegacyDNAReader::GetRBFPoseControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 157 · prototype

```
uint16 FLegacyDNAReader::GetRBFPoseControlCount() const
```

[Разбор связанной реализации](symbols-0097.md#sym-96050)

<a id="sym-95873"></a>

## FLegacyDNAReader::GetRBFPoseControlName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 158 · prototype

```
FString FLegacyDNAReader::GetRBFPoseControlName(uint16 PoseControlIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96051)

<a id="sym-95874"></a>

## FLegacyDNAReader::GetRBFPoseInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 159 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetRBFPoseInputControlIndices(uint16 PoseIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96052)

<a id="sym-95875"></a>

## FLegacyDNAReader::GetRBFPoseOutputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 160 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetRBFPoseOutputControlIndices(uint16 PoseIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96053)

<a id="sym-95876"></a>

## FLegacyDNAReader::GetRBFPoseOutputControlWeights

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 161 · prototype

```
TArrayView<const float> FLegacyDNAReader::GetRBFPoseOutputControlWeights(uint16 PoseIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96054)

<a id="sym-95877"></a>

## FLegacyDNAReader::GetRBFSolverCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 162 · prototype

```
uint16 FLegacyDNAReader::GetRBFSolverCount() const
```

[Разбор связанной реализации](symbols-0097.md#sym-96055)

<a id="sym-95878"></a>

## FLegacyDNAReader::GetRBFSolverIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 163 · prototype

```
uint16 FLegacyDNAReader::GetRBFSolverIndexListCount() const
```

[Разбор связанной реализации](symbols-0097.md#sym-96056)

<a id="sym-95879"></a>

## FLegacyDNAReader::GetRBFSolverIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 164 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetRBFSolverIndicesForLOD(uint16 LOD) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96057)

<a id="sym-95880"></a>

## FLegacyDNAReader::GetRBFSolverName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 165 · prototype

```
FString FLegacyDNAReader::GetRBFSolverName(uint16 SolverIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96058)

<a id="sym-95881"></a>

## FLegacyDNAReader::GetRBFSolverRawControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 166 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetRBFSolverRawControlIndices(uint16 SolverIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96059)

<a id="sym-95882"></a>

## FLegacyDNAReader::GetRBFSolverPoseIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 167 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetRBFSolverPoseIndices(uint16 SolverIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96060)

<a id="sym-95883"></a>

## FLegacyDNAReader::GetRBFSolverRawControlValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 168 · prototype

```
TArrayView<const float> FLegacyDNAReader::GetRBFSolverRawControlValues(uint16 SolverIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96061)

<a id="sym-95884"></a>

## FLegacyDNAReader::GetRBFSolverType

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 169 · prototype

```
ERBFSolverType FLegacyDNAReader::GetRBFSolverType(uint16 SolverIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96062)

<a id="sym-95885"></a>

## FLegacyDNAReader::GetRBFSolverRadius

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 170 · prototype

```
float FLegacyDNAReader::GetRBFSolverRadius(uint16 SolverIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96063)

<a id="sym-95886"></a>

## FLegacyDNAReader::GetRBFSolverAutomaticRadius

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 171 · prototype

```
EAutomaticRadius FLegacyDNAReader::GetRBFSolverAutomaticRadius(uint16 SolverIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96064)

<a id="sym-95887"></a>

## FLegacyDNAReader::GetRBFSolverWeightThreshold

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 172 · prototype

```
float FLegacyDNAReader::GetRBFSolverWeightThreshold(uint16 SolverIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96065)

<a id="sym-95888"></a>

## FLegacyDNAReader::GetRBFSolverDistanceMethod

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 173 · prototype

```
ERBFDistanceMethod FLegacyDNAReader::GetRBFSolverDistanceMethod(uint16 SolverIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96066)

<a id="sym-95889"></a>

## FLegacyDNAReader::GetRBFSolverNormalizeMethod

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 174 · prototype

```
ERBFNormalizeMethod FLegacyDNAReader::GetRBFSolverNormalizeMethod(uint16 SolverIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96067)

<a id="sym-95890"></a>

## FLegacyDNAReader::GetRBFSolverFunctionType

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 175 · prototype

```
ERBFFunctionType FLegacyDNAReader::GetRBFSolverFunctionType(uint16 SolverIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96068)

<a id="sym-95891"></a>

## FLegacyDNAReader::GetRBFSolverTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 176 · prototype

```
ETwistAxis FLegacyDNAReader::GetRBFSolverTwistAxis(uint16 SolverIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96069)

<a id="sym-95892"></a>

## FLegacyDNAReader::GetTwistCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 178 · prototype

```
uint16 FLegacyDNAReader::GetTwistCount() const
```

[Разбор связанной реализации](symbols-0097.md#sym-96070)

Комментарий исходника

```
TwistSwingBehavior
```

<a id="sym-95893"></a>

## FLegacyDNAReader::GetTwistSetupTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 179 · prototype

```
ETwistAxis FLegacyDNAReader::GetTwistSetupTwistAxis(uint16 TwistIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96071)

<a id="sym-95894"></a>

## FLegacyDNAReader::GetTwistInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 180 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetTwistInputControlIndices(uint16 TwistIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96072)

<a id="sym-95895"></a>

## FLegacyDNAReader::GetTwistOutputJointIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 181 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetTwistOutputJointIndices(uint16 TwistIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96073)

<a id="sym-95896"></a>

## FLegacyDNAReader::GetTwistBlendWeights

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 182 · prototype

```
TArrayView<const float> FLegacyDNAReader::GetTwistBlendWeights(uint16 TwistIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96074)

<a id="sym-95897"></a>

## FLegacyDNAReader::GetSwingCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 183 · prototype

```
uint16 FLegacyDNAReader::GetSwingCount() const
```

[Разбор связанной реализации](symbols-0097.md#sym-96075)

<a id="sym-95898"></a>

## FLegacyDNAReader::GetSwingSetupTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 184 · prototype

```
ETwistAxis FLegacyDNAReader::GetSwingSetupTwistAxis(uint16 SwingIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96076)

<a id="sym-95899"></a>

## FLegacyDNAReader::GetSwingInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 185 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetSwingInputControlIndices(uint16 SwingIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96077)

<a id="sym-95900"></a>

## FLegacyDNAReader::GetSwingOutputJointIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 186 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetSwingOutputJointIndices(uint16 SwingIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96078)

<a id="sym-95901"></a>

## FLegacyDNAReader::GetSwingBlendWeights

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 187 · prototype

```
TArrayView<const float> FLegacyDNAReader::GetSwingBlendWeights(uint16 SwingIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96079)

<a id="sym-95902"></a>

## FLegacyDNAReader::GetMLTypeCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 189 · prototype

```
uint16 FLegacyDNAReader::GetMLTypeCount() const
```

[Разбор связанной реализации](symbols-0097.md#sym-96080)

Комментарий исходника

```
MachineLearnedBehaviorExtReader
```

<a id="sym-95903"></a>

## FLegacyDNAReader::GetMLOperationSetCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 190 · prototype

```
uint16 FLegacyDNAReader::GetMLOperationSetCount(uint16 MLTypeIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96081)

<a id="sym-95904"></a>

## FLegacyDNAReader::GetMLOperationCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 191 · prototype

```
uint16 FLegacyDNAReader::GetMLOperationCount(uint16 MLTypeIndex,uint16 MLOperationSetIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96082)

<a id="sym-95905"></a>

## FLegacyDNAReader::GetMLOperationType

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 192 · prototype

```
EMachineLearnedBehaviorOperationType FLegacyDNAReader::GetMLOperationType(uint16 MLTypeIndex,uint16 MLOperationSetIndex,uint16 MLOperationIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96083)

<a id="sym-95906"></a>

## FLegacyDNAReader::GetMLOperationParameters

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 193 · prototype

```
TArrayView<const uint32> FLegacyDNAReader::GetMLOperationParameters(uint16 MLTypeIndex,uint16 MLOperationSetIndex,uint16 MLOperationIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96084)

<a id="sym-95907"></a>

## FLegacyDNAReader::GetMLOperationDependencyOperationSetIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 194 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetMLOperationDependencyOperationSetIndices(uint16 MLTypeIndex,uint16 MLOperationSetIndex,uint16 MLOperationIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96085)

<a id="sym-95908"></a>

## FLegacyDNAReader::GetMLOperationDependencyOperationIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 195 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetMLOperationDependencyOperationIndices(uint16 MLTypeIndex,uint16 MLOperationSetIndex,uint16 MLOperationIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96086)

<a id="sym-95909"></a>

## FLegacyDNAReader::GetMLOperationIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 196 · prototype

```
uint16 FLegacyDNAReader::GetMLOperationIndexListCount(uint16 MLTypeIndex,uint16 MLOperationSetIndex) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96087)

<a id="sym-95910"></a>

## FLegacyDNAReader::GetMLOperationIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 197 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetMLOperationIndicesForLOD(uint16 MLTypeIndex,uint16 MLOperationSetIndex,uint16 LOD) const
```

[Разбор связанной реализации](symbols-0097.md#sym-96088)

<a id="sym-95911"></a>

## FLegacyDNAReader::GetMLJointsInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 198 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetMLJointsInputIndices() const
```

[Разбор связанной реализации](symbols-0097.md#sym-96089)

<a id="sym-95912"></a>

## FLegacyDNAReader::GetMLJointsOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 199 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetMLJointsOutputIndices() const
```

[Разбор связанной реализации](symbols-0097.md#sym-96090)

<a id="sym-95913"></a>

## FLegacyDNAReader::GetMLJointsParameterKeys

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 200 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetMLJointsParameterKeys() const
```

[Разбор связанной реализации](symbols-0097.md#sym-96091)

<a id="sym-95914"></a>

## FLegacyDNAReader::GetMLJointsParameterValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 201 · prototype

```
TArrayView<const uint16> FLegacyDNAReader::GetMLJointsParameterValues() const
```

[Разбор связанной реализации](symbols-0097.md#sym-96092)

<a id="sym-95915"></a>

## FLegacyDNAReader::Unload

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 203 · prototype

```
void FLegacyDNAReader::Unload(EDNADataLayer Layer)
```

[Разбор связанной реализации](symbols-0096.md#sym-95923)

<a id="sym-95916"></a>

## FLegacyDNAReader::GetConfig

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 205 · prototype

```
const FDNAConfig & FLegacyDNAReader::GetConfig() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95921)

<a id="sym-95917"></a>

## FLegacyDNAReader::IsLegacyWrapped

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 207 · function

```
bool FLegacyDNAReader::IsLegacyWrapped() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 207–207

```
207 Возвращает true
```

<a id="sym-95918"></a>

## FLegacyDNAReader::Unwrap

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 210 · prototype

```
dna::Reader * FLegacyDNAReader::Unwrap() const
```

[Разбор связанной реализации](symbols-0096.md#sym-95922)

<a id="sym-95919"></a>

## FLegacyDNAReader::FWrappedReaderDeleter::operator ()

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 217 · prototype

```
void FLegacyDNAReader::FWrappedReaderDeleter::operator ()(TWrappedReader * Pointer)
```

[Разбор связанной реализации](symbols-0096.md#sym-95924)

<a id="sym-95920"></a>

## FLegacyDNAReader::FLegacyDNAReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 224 · function

```
FLegacyDNAReader::FLegacyDNAReader(TWrappedReader * Source,const FDNAConfig & InConfig)
```

AST · строки 224–229

```
224 Инициализирует — : MemoryResource{ FMemoryResource::SharedInstance() }, ReaderPtr{ Source }, Config{ InConfig }
228 Пустое тело функции.
```

<a id="sym-95921"></a>

## FLegacyDNAReader::GetConfig

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 232 · function

```
const FDNAConfig & FLegacyDNAReader::GetConfig() const
```

Границы Ctags · строки 232–235

```
234 Возвращает Config
```

<a id="sym-95922"></a>

## FLegacyDNAReader::Unwrap

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 238 · function

```
dna::Reader * FLegacyDNAReader::Unwrap() const
```

Возвращает результат ReaderPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–241

```
240 Возвращает ReaderPtr.Get()
```

<a id="sym-95923"></a>

## FLegacyDNAReader::Unload

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 244 · function

```
void FLegacyDNAReader::Unload(EDNADataLayer Layer)
```

AST · строки 244–247

```
246 Вызывает ReaderPtr->unload(CalculateDNADataLayerBitmask(Layer))
```

<a id="sym-95924"></a>

## FLegacyDNAReader::FWrappedReaderDeleter::operator ()

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 250 · function

```
void FLegacyDNAReader::FWrappedReaderDeleter::operator ()(TWrappedReader * Pointer)
```

Границы Ctags · строки 250–256

```
252 Если (Pointer != nullptr)
254   Вызывает TWrappedReader::destroy(Pointer)
```

<a id="sym-95925"></a>

## FLegacyDNAReader::GetFileFormatGeneration

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 259 · function

```
uint16 FLegacyDNAReader::GetFileFormatGeneration() const
```

Возвращает результат ReaderPtr->getFileFormatGeneration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–262

```
261 Возвращает ReaderPtr->getFileFormatGeneration()
```

<a id="sym-95926"></a>

## FLegacyDNAReader::GetFileFormatVersion

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 265 · function

```
uint16 FLegacyDNAReader::GetFileFormatVersion() const
```

Возвращает результат ReaderPtr->getFileFormatVersion без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–268

```
267 Возвращает ReaderPtr->getFileFormatVersion()
```

<a id="sym-95927"></a>

## FLegacyDNAReader::GetName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 271 · function

```
FString FLegacyDNAReader::GetName() const
```

AST · строки 271–274

```
273 Возвращает FString(ANSI_TO_TCHAR(ReaderPtr->getName().data()))
```

<a id="sym-95928"></a>

## FLegacyDNAReader::GetArchetype

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 277 · function

```
EArchetype FLegacyDNAReader::GetArchetype() const
```

AST · строки 277–280

```
279 Возвращает static_cast<EArchetype>(ReaderPtr->getArchetype())
```

<a id="sym-95929"></a>

## FLegacyDNAReader::GetGender

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 283 · function

```
EGender FLegacyDNAReader::GetGender() const
```

AST · строки 283–286

```
285 Возвращает static_cast<EGender>(ReaderPtr->getGender())
```

<a id="sym-95930"></a>

## FLegacyDNAReader::GetAge

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 289 · function

```
uint16 FLegacyDNAReader::GetAge() const
```

Возвращает результат ReaderPtr->getAge без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–292

```
291 Возвращает ReaderPtr->getAge()
```

<a id="sym-95931"></a>

## FLegacyDNAReader::GetMetaDataCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 295 · function

```
uint32 FLegacyDNAReader::GetMetaDataCount() const
```

Возвращает результат ReaderPtr->getMetaDataCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–298

```
297 Возвращает ReaderPtr->getMetaDataCount()
```

<a id="sym-95932"></a>

## FLegacyDNAReader::GetMetaDataKey

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 301 · function

```
FString FLegacyDNAReader::GetMetaDataKey(uint32 Index) const
```

AST · строки 301–304

```
303 Возвращает FString(ANSI_TO_TCHAR(ReaderPtr->getMetaDataKey(Index).data()))
```

<a id="sym-95933"></a>

## FLegacyDNAReader::GetMetaDataValue

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 307 · function

```
FString FLegacyDNAReader::GetMetaDataValue(const FString & Key) const
```

AST · строки 307–310

```
309 Возвращает FString(ANSI_TO_TCHAR(ReaderPtr->getMetaDataValue(TCHAR_TO_ANSI(*Key)).data()))
```

<a id="sym-95934"></a>

## FLegacyDNAReader::GetTranslationUnit

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 313 · function

```
ETranslationUnit FLegacyDNAReader::GetTranslationUnit() const
```

AST · строки 313–316

```
315 Возвращает static_cast<ETranslationUnit>(ReaderPtr->getTranslationUnit())
```

<a id="sym-95935"></a>

## FLegacyDNAReader::GetRotationUnit

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 319 · function

```
ERotationUnit FLegacyDNAReader::GetRotationUnit() const
```

AST · строки 319–322

```
321 Возвращает static_cast<ERotationUnit>(ReaderPtr->getRotationUnit())
```

<a id="sym-95936"></a>

## FLegacyDNAReader::GetCoordinateSystem

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 325 · function

```
FCoordinateSystem FLegacyDNAReader::GetCoordinateSystem() const
```

AST · строки 325–334

```
327 Объявляет — const auto System = ReaderPtr->getCoordinateSystem();
328 Возвращает FCoordinateSystem { static_cast<EDirection>(System.x), static_cast<EDirection>(System.y), static_cast<EDirection>(System.z) }
```

<a id="sym-95937"></a>

## FLegacyDNAReader::GetRotationSequence

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 337 · function

```
ERotationSequence FLegacyDNAReader::GetRotationSequence() const
```

AST · строки 337–340

```
339 Возвращает static_cast<ERotationSequence>(ReaderPtr->getRotationSequence())
```

<a id="sym-95938"></a>

## FLegacyDNAReader::GetRotationSign

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 343 · function

```
FRotationSign FLegacyDNAReader::GetRotationSign() const
```

AST · строки 343–351

```
345 Объявляет — const auto ConvertRotationDir = [](dna::RotationDirection RotationDir) { return RotationDir == dna::RotationDirection::negative ? ERotationDirection::Negative : ERotationDirection::Positive; };
349 Объявляет — const dna::RotationSign RotationSigns = ReaderPtr->getRotationSign();
350 Возвращает FRotationSign{ ConvertRotationDir(RotationSigns.x), ConvertRotationDir(RotationSigns.y), ConvertRotationDir(RotationSigns.z) }
```

<a id="sym-95939"></a>

## FLegacyDNAReader::GetRotationSign::__anoncc4812290102

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 346 · function

```
FLegacyDNAReader::GetRotationSign::__anoncc4812290102(dna::RotationDirection RotationDir)
```

Лямбда AST · строки 346–348

```
345 Захват лямбды — []
347 Возвращает RotationDir == dna::RotationDirection::negative ? ERotationDirection::Negative : ERotationDirection::Positive
```

<a id="sym-95940"></a>

## FLegacyDNAReader::GetFaceWindingOrder

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 354 · function

```
EFaceWindingOrder FLegacyDNAReader::GetFaceWindingOrder() const
```

AST · строки 354–357

```
356 Возвращает static_cast<EFaceWindingOrder>(ReaderPtr->getFaceWindingOrder())
```

<a id="sym-95941"></a>

## FLegacyDNAReader::GetLODCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 360 · function

```
uint16 FLegacyDNAReader::GetLODCount() const
```

Возвращает результат ReaderPtr->getLODCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–363

```
362 Возвращает ReaderPtr->getLODCount()
```

<a id="sym-95942"></a>

## FLegacyDNAReader::GetDBMaxLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 366 · function

```
uint16 FLegacyDNAReader::GetDBMaxLOD() const
```

Возвращает результат ReaderPtr->getDBMaxLOD без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–369

```
368 Возвращает ReaderPtr->getDBMaxLOD()
```

<a id="sym-95943"></a>

## FLegacyDNAReader::GetDBComplexity

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 372 · function

```
FString FLegacyDNAReader::GetDBComplexity() const
```

AST · строки 372–375

```
374 Возвращает FString(ANSI_TO_TCHAR(ReaderPtr->getDBComplexity().data()))
```

<a id="sym-95944"></a>

## FLegacyDNAReader::GetDBName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 378 · function

```
FString FLegacyDNAReader::GetDBName() const
```

AST · строки 378–381

```
380 Возвращает FString(ANSI_TO_TCHAR(ReaderPtr->getDBName().data()))
```

<a id="sym-95945"></a>

## FLegacyDNAReader::GetGUIControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 385 · function

```
uint16 FLegacyDNAReader::GetGUIControlCount() const
```

Возвращает результат ReaderPtr->getGUIControlCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 385–388

```
387 Возвращает ReaderPtr->getGUIControlCount()
```

<a id="sym-95946"></a>

## FLegacyDNAReader::GetGUIControlName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 391 · function

```
FString FLegacyDNAReader::GetGUIControlName(uint16 Index) const
```

AST · строки 391–394

```
393 Возвращает FString(ANSI_TO_TCHAR(ReaderPtr->getGUIControlName(Index).data()))
```

<a id="sym-95947"></a>

## FLegacyDNAReader::GetRawControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 397 · function

```
uint16 FLegacyDNAReader::GetRawControlCount() const
```

Возвращает результат ReaderPtr->getRawControlCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 397–400

```
399 Возвращает ReaderPtr->getRawControlCount()
```

<a id="sym-95948"></a>

## FLegacyDNAReader::GetRawControlName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 403 · function

```
FString FLegacyDNAReader::GetRawControlName(uint16 Index) const
```

AST · строки 403–406

```
405 Возвращает FString(ANSI_TO_TCHAR(ReaderPtr->getRawControlName(Index).data()))
```

<a id="sym-95949"></a>

## FLegacyDNAReader::GetJointCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 409 · function

```
uint16 FLegacyDNAReader::GetJointCount() const
```

Возвращает результат ReaderPtr->getJointCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 409–412

```
411 Возвращает ReaderPtr->getJointCount()
```

<a id="sym-95950"></a>

## FLegacyDNAReader::GetJointName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 415 · function

```
FString FLegacyDNAReader::GetJointName(uint16 Index) const
```

AST · строки 415–418

```
417 Возвращает FString(ANSI_TO_TCHAR(ReaderPtr->getJointName(Index).data()))
```

<a id="sym-95951"></a>

## FLegacyDNAReader::GetJointIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 421 · function

```
uint16 FLegacyDNAReader::GetJointIndexListCount() const
```

Возвращает результат ReaderPtr->getJointIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 421–424

```
423 Возвращает ReaderPtr->getJointIndexListCount()
```

<a id="sym-95952"></a>

## FLegacyDNAReader::GetJointIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 427 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetJointIndicesForLOD(uint16 LOD) const
```

AST · строки 427–431

```
429 Объявляет — const auto Indices = ReaderPtr->getJointIndicesForLOD(LOD);
430 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95953"></a>

## FLegacyDNAReader::GetJointParentIndex

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 434 · function

```
uint16 FLegacyDNAReader::GetJointParentIndex(uint16 Index) const
```

Возвращает результат ReaderPtr->getJointParentIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 434–437

```
436 Возвращает ReaderPtr->getJointParentIndex(Index)
```

<a id="sym-95954"></a>

## FLegacyDNAReader::GetBlendShapeChannelCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 440 · function

```
uint16 FLegacyDNAReader::GetBlendShapeChannelCount() const
```

Возвращает результат ReaderPtr->getBlendShapeChannelCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 440–443

```
442 Возвращает ReaderPtr->getBlendShapeChannelCount()
```

<a id="sym-95955"></a>

## FLegacyDNAReader::GetBlendShapeChannelName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 446 · function

```
FString FLegacyDNAReader::GetBlendShapeChannelName(uint16 Index) const
```

AST · строки 446–449

```
448 Возвращает FString(ANSI_TO_TCHAR(ReaderPtr->getBlendShapeChannelName(Index).data()))
```

<a id="sym-95956"></a>

## FLegacyDNAReader::GetBlendShapeChannelIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 452 · function

```
uint16 FLegacyDNAReader::GetBlendShapeChannelIndexListCount() const
```

Возвращает результат ReaderPtr->getBlendShapeChannelIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 452–455

```
454 Возвращает ReaderPtr->getBlendShapeChannelIndexListCount()
```

<a id="sym-95957"></a>

## FLegacyDNAReader::GetBlendShapeChannelIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 458 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetBlendShapeChannelIndicesForLOD(uint16 LOD) const
```

AST · строки 458–462

```
460 Объявляет — const auto Indices = ReaderPtr->getBlendShapeChannelIndicesForLOD(LOD);
461 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95958"></a>

## FLegacyDNAReader::GetAnimatedMapCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 465 · function

```
uint16 FLegacyDNAReader::GetAnimatedMapCount() const
```

Возвращает результат ReaderPtr->getAnimatedMapCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 465–468

```
467 Возвращает ReaderPtr->getAnimatedMapCount()
```

<a id="sym-95959"></a>

## FLegacyDNAReader::GetAnimatedMapName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 471 · function

```
FString FLegacyDNAReader::GetAnimatedMapName(uint16 Index) const
```

AST · строки 471–474

```
473 Возвращает FString(ANSI_TO_TCHAR(ReaderPtr->getAnimatedMapName(Index).data()))
```

<a id="sym-95960"></a>

## FLegacyDNAReader::GetAnimatedMapIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 477 · function

```
uint16 FLegacyDNAReader::GetAnimatedMapIndexListCount() const
```

Возвращает результат ReaderPtr->getAnimatedMapIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 477–480

```
479 Возвращает ReaderPtr->getAnimatedMapIndexListCount()
```

<a id="sym-95961"></a>

## FLegacyDNAReader::GetAnimatedMapIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 483 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetAnimatedMapIndicesForLOD(uint16 LOD) const
```

AST · строки 483–487

```
485 Объявляет — const auto Indices = ReaderPtr->getAnimatedMapIndicesForLOD(LOD);
486 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95962"></a>

## FLegacyDNAReader::GetMeshCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 490 · function

```
uint16 FLegacyDNAReader::GetMeshCount() const
```

Возвращает результат ReaderPtr->getMeshCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 490–493

```
492 Возвращает ReaderPtr->getMeshCount()
```

<a id="sym-95963"></a>

## FLegacyDNAReader::GetMeshName

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 496 · function

```
FString FLegacyDNAReader::GetMeshName(uint16 Index) const
```

AST · строки 496–499

```
498 Возвращает FString(ANSI_TO_TCHAR(ReaderPtr->getMeshName(Index).data()))
```

<a id="sym-95964"></a>

## FLegacyDNAReader::GetMeshIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 502 · function

```
uint16 FLegacyDNAReader::GetMeshIndexListCount() const
```

Возвращает результат ReaderPtr->getMeshIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 502–505

```
504 Возвращает ReaderPtr->getMeshIndexListCount()
```

<a id="sym-95965"></a>

## FLegacyDNAReader::GetMeshIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 508 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetMeshIndicesForLOD(uint16 LOD) const
```

AST · строки 508–512

```
510 Объявляет — const auto Indices = ReaderPtr->getMeshIndicesForLOD(LOD);
511 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95966"></a>

## FLegacyDNAReader::GetMeshBlendShapeChannelMappingCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 515 · function

```
uint16 FLegacyDNAReader::GetMeshBlendShapeChannelMappingCount() const
```

Возвращает результат ReaderPtr->getMeshBlendShapeChannelMappingCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 515–518

```
517 Возвращает ReaderPtr->getMeshBlendShapeChannelMappingCount()
```

<a id="sym-95967"></a>

## FLegacyDNAReader::GetMeshBlendShapeChannelMapping

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 521 · function

```
FMeshBlendShapeChannelMapping FLegacyDNAReader::GetMeshBlendShapeChannelMapping(uint16 Index) const
```

AST · строки 521–525

```
523 Объявляет — const auto Mapping = ReaderPtr->getMeshBlendShapeChannelMapping(Index);
524 Возвращает FMeshBlendShapeChannelMapping{ Mapping.meshIndex, Mapping.blendShapeChannelIndex }
```

<a id="sym-95968"></a>

## FLegacyDNAReader::GetMeshBlendShapeChannelMappingIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 528 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetMeshBlendShapeChannelMappingIndicesForLOD(uint16 LOD) const
```

AST · строки 528–532

```
530 Объявляет — const auto Indices = ReaderPtr->getMeshBlendShapeChannelMappingIndicesForLOD(LOD);
531 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95969"></a>

## FLegacyDNAReader::GetNeutralJointTranslation

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 535 · function

```
FVector FLegacyDNAReader::GetNeutralJointTranslation(uint16 Index) const
```

AST · строки 535–540

```
537 Объявляет — const auto Translation = ReaderPtr->getNeutralJointTranslation(Index);
539 Возвращает FVector(Translation.x, -Translation.y, Translation.z)
```

<a id="sym-95970"></a>

## FLegacyDNAReader::GetNeutralJointRotation

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 543 · function

```
FVector FLegacyDNAReader::GetNeutralJointRotation(uint16 Index) const
```

AST · строки 543–548

```
545 Объявляет — const auto Rotation = ReaderPtr->getNeutralJointRotation(Index);
547 Возвращает FVector(-Rotation.y, -Rotation.z, Rotation.x)
```

<a id="sym-95971"></a>

## FLegacyDNAReader::GetGUIToRawInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 551 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetGUIToRawInputIndices() const
```

AST · строки 551–555

```
553 Объявляет — const auto Indices = ReaderPtr->getGUIToRawInputIndices();
554 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95972"></a>

## FLegacyDNAReader::GetGUIToRawOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 558 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetGUIToRawOutputIndices() const
```

AST · строки 558–562

```
560 Объявляет — const auto Indices = ReaderPtr->getGUIToRawOutputIndices();
561 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95973"></a>

## FLegacyDNAReader::GetGUIToRawFromValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 565 · function

```
TArrayView<const float> FLegacyDNAReader::GetGUIToRawFromValues() const
```

AST · строки 565–569

```
567 Объявляет — const auto Values = ReaderPtr->getGUIToRawFromValues();
568 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95974"></a>

## FLegacyDNAReader::GetGUIToRawToValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 572 · function

```
TArrayView<const float> FLegacyDNAReader::GetGUIToRawToValues() const
```

AST · строки 572–576

```
574 Объявляет — const auto Values = ReaderPtr->getGUIToRawToValues();
575 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95975"></a>

## FLegacyDNAReader::GetGUIToRawSlopeValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 579 · function

```
TArrayView<const float> FLegacyDNAReader::GetGUIToRawSlopeValues() const
```

AST · строки 579–583

```
581 Объявляет — const auto Values = ReaderPtr->getGUIToRawSlopeValues();
582 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95976"></a>

## FLegacyDNAReader::GetGUIToRawCutValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 586 · function

```
TArrayView<const float> FLegacyDNAReader::GetGUIToRawCutValues() const
```

AST · строки 586–590

```
588 Объявляет — const auto Values = ReaderPtr->getGUIToRawCutValues();
589 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95977"></a>

## FLegacyDNAReader::GetPSDCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 593 · function

```
uint16 FLegacyDNAReader::GetPSDCount() const
```

Возвращает результат ReaderPtr->getPSDCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 593–596

```
595 Возвращает ReaderPtr->getPSDCount()
```

<a id="sym-95978"></a>

## FLegacyDNAReader::GetPSDRowIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 599 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetPSDRowIndices() const
```

AST · строки 599–603

```
601 Объявляет — const auto Indices = ReaderPtr->getPSDRowIndices();
602 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95979"></a>

## FLegacyDNAReader::GetPSDColumnIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 606 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetPSDColumnIndices() const
```

AST · строки 606–610

```
608 Объявляет — const auto Indices = ReaderPtr->getPSDColumnIndices();
609 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95980"></a>

## FLegacyDNAReader::GetPSDValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 613 · function

```
TArrayView<const float> FLegacyDNAReader::GetPSDValues() const
```

AST · строки 613–617

```
615 Объявляет — const auto Values = ReaderPtr->getPSDValues();
616 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95981"></a>

## FLegacyDNAReader::GetJointRowCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 620 · function

```
uint16 FLegacyDNAReader::GetJointRowCount() const
```

Возвращает результат ReaderPtr->getJointRowCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 620–623

```
622 Возвращает ReaderPtr->getJointRowCount()
```

<a id="sym-95982"></a>

## FLegacyDNAReader::GetJointColumnCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 626 · function

```
uint16 FLegacyDNAReader::GetJointColumnCount() const
```

Возвращает результат ReaderPtr->getJointColumnCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 626–629

```
628 Возвращает ReaderPtr->getJointColumnCount()
```

<a id="sym-95983"></a>

## FLegacyDNAReader::GetJointVariableAttributeIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 632 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetJointVariableAttributeIndices(uint16 LOD) const
```

AST · строки 632–636

```
634 Объявляет — const auto Indices = ReaderPtr->getJointVariableAttributeIndices(LOD);
635 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95984"></a>

## FLegacyDNAReader::GetJointGroupCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 639 · function

```
uint16 FLegacyDNAReader::GetJointGroupCount() const
```

Возвращает результат ReaderPtr->getJointGroupCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 639–642

```
641 Возвращает ReaderPtr->getJointGroupCount()
```

<a id="sym-95985"></a>

## FLegacyDNAReader::GetJointGroupLODs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 645 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetJointGroupLODs(uint16 JointGroupIndex) const
```

AST · строки 645–649

```
647 Объявляет — const auto LODs = ReaderPtr->getJointGroupLODs(JointGroupIndex);
648 Возвращает TArrayView<const uint16>(LODs.data(), static_cast<int32>(LODs.size()))
```

<a id="sym-95986"></a>

## FLegacyDNAReader::GetJointGroupInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 652 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetJointGroupInputIndices(uint16 JointGroupIndex) const
```

AST · строки 652–656

```
654 Объявляет — const auto Indices = ReaderPtr->getJointGroupInputIndices(JointGroupIndex);
655 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95987"></a>

## FLegacyDNAReader::GetJointGroupOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 659 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetJointGroupOutputIndices(uint16 JointGroupIndex) const
```

AST · строки 659–663

```
661 Объявляет — const auto Indices = ReaderPtr->getJointGroupOutputIndices(JointGroupIndex);
662 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95988"></a>

## FLegacyDNAReader::GetJointGroupValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 666 · function

```
TArrayView<const float> FLegacyDNAReader::GetJointGroupValues(uint16 JointGroupIndex) const
```

AST · строки 666–670

```
668 Объявляет — const auto Values = ReaderPtr->getJointGroupValues(JointGroupIndex);
669 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95989"></a>

## FLegacyDNAReader::GetJointGroupJointIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 673 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetJointGroupJointIndices(uint16 JointGroupIndex) const
```

AST · строки 673–677

```
675 Объявляет — const auto Indices = ReaderPtr->getJointGroupJointIndices(JointGroupIndex);
676 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95990"></a>

## FLegacyDNAReader::GetBlendShapeChannelLODs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 680 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetBlendShapeChannelLODs() const
```

AST · строки 680–684

```
682 Объявляет — const auto LODs = ReaderPtr->getBlendShapeChannelLODs();
683 Возвращает TArrayView<const uint16>(LODs.data(), static_cast<int32>(LODs.size()))
```

<a id="sym-95991"></a>

## FLegacyDNAReader::GetBlendShapeChannelOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 687 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetBlendShapeChannelOutputIndices() const
```

AST · строки 687–691

```
689 Объявляет — const auto Indices = ReaderPtr->getBlendShapeChannelOutputIndices();
690 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95992"></a>

## FLegacyDNAReader::GetBlendShapeChannelInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 694 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetBlendShapeChannelInputIndices() const
```

AST · строки 694–698

```
696 Объявляет — const auto Indices = ReaderPtr->getBlendShapeChannelInputIndices();
697 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95993"></a>

## FLegacyDNAReader::GetAnimatedMapLODs

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 701 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetAnimatedMapLODs() const
```

AST · строки 701–705

```
703 Объявляет — const auto LODs = ReaderPtr->getAnimatedMapLODs();
704 Возвращает TArrayView<const uint16>(LODs.data(), static_cast<int32>(LODs.size()))
```

<a id="sym-95994"></a>

## FLegacyDNAReader::GetAnimatedMapInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 708 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetAnimatedMapInputIndices() const
```

AST · строки 708–712

```
710 Объявляет — const auto Indices = ReaderPtr->getAnimatedMapInputIndices();
711 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95995"></a>

## FLegacyDNAReader::GetAnimatedMapOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 715 · function

```
TArrayView<const uint16> FLegacyDNAReader::GetAnimatedMapOutputIndices() const
```

AST · строки 715–719

```
717 Объявляет — const auto Indices = ReaderPtr->getAnimatedMapOutputIndices();
718 Возвращает TArrayView<const uint16>(Indices.data(), static_cast<int32>(Indices.size()))
```

<a id="sym-95996"></a>

## FLegacyDNAReader::GetAnimatedMapFromValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 722 · function

```
TArrayView<const float> FLegacyDNAReader::GetAnimatedMapFromValues() const
```

AST · строки 722–726

```
724 Объявляет — const auto Values = ReaderPtr->getAnimatedMapFromValues();
725 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95997"></a>

## FLegacyDNAReader::GetAnimatedMapToValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 729 · function

```
TArrayView<const float> FLegacyDNAReader::GetAnimatedMapToValues() const
```

AST · строки 729–733

```
731 Объявляет — const auto Values = ReaderPtr->getAnimatedMapToValues();
732 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95998"></a>

## FLegacyDNAReader::GetAnimatedMapSlopeValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 736 · function

```
TArrayView<const float> FLegacyDNAReader::GetAnimatedMapSlopeValues() const
```

AST · строки 736–740

```
738 Объявляет — const auto Values = ReaderPtr->getAnimatedMapSlopeValues();
739 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-95999"></a>

## FLegacyDNAReader::GetAnimatedMapCutValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 743 · function

```
TArrayView<const float> FLegacyDNAReader::GetAnimatedMapCutValues() const
```

AST · строки 743–747

```
745 Объявляет — const auto Values = ReaderPtr->getAnimatedMapCutValues();
746 Возвращает TArrayView<const float>(Values.data(), static_cast<int32>(Values.size()))
```

<a id="sym-96000"></a>

## FLegacyDNAReader::GetVertexPositionCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Public/LegacyDNAReaderAdapter.h, строка 751 · function

```
uint32 FLegacyDNAReader::GetVertexPositionCount(uint16 MeshIndex) const
```

Возвращает результат ReaderPtr->getVertexPositionCount с аргументами MeshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 751–754

```
753 Возвращает ReaderPtr->getVertexPositionCount(MeshIndex)
```

