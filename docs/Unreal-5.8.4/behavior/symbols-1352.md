# Записи 1351001–1352000

[По модулям](README.md) · [Предыдущий том](symbols-1351.md) · [Следующий том](symbols-1353.md)

<a id="sym-1351001"></a>

## USkeletalMeshComponent::AccumulateAllBodiesBelowPhysicsBlendWeight::__anonc05e11501302

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 1835 · function

```
USkeletalMeshComponent::AccumulateAllBodiesBelowPhysicsBlendWeight::__anonc05e11501302(FBodyInstance* BI)
```

Лямбда AST · строки 1835–1837

```
1834 Захват лямбды — [PhysicsBlendWeight]
1836 Записывает в BI->PhysicsBlendWeight значение FMath::Min(BI->PhysicsBlendWeight + PhysicsBlendWeight, 1.f)
```

<a id="sym-1351002"></a>

## USkeletalMeshComponent::FindConstraintInstance

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 1848 · function

```
FConstraintInstance * USkeletalMeshComponent::FindConstraintInstance(FName ConName)
```

AST · строки 1848–1861

```
1850 Объявляет — UPhysicsAsset* const PhysicsAsset = GetPhysicsAsset();
1851 Если (PhysicsAsset && PhysicsAsset->ConstraintSetup.Num() == Constraints.Num())
1853   Объявляет — int32 ConIndex = PhysicsAsset->FindConstraintIndex(ConName);
1854   Если (ConIndex != INDEX_NONE)
1856     Возвращает Constraints[ConIndex]
1860 Возвращает NULL
```

<a id="sym-1351003"></a>

## USkeletalMeshComponent::GetConstraintInstanceByIndex

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 1863 · function

```
FConstraintInstance * USkeletalMeshComponent::GetConstraintInstanceByIndex(uint32 Index)
```

AST · строки 1863–1870

```
1865 Если (Index < (uint32)Constraints.Num())
1867   Возвращает Constraints[Index]
1869 Возвращает nullptr
```

<a id="sym-1351004"></a>

## USkeletalMeshComponent::AddForceToAllBodiesBelow

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 1872 · function

```
void USkeletalMeshComponent::AddForceToAllBodiesBelow(FVector Force,FName BoneName,bool bAccelChange,bool bIncludeSelf)
```

AST · строки 1872–1878

```
1874 Вызывает ForEachBodyBelow(BoneName, bIncludeSelf, /*bSkipCustomPhysics=*/false, [Force, bAccelChange](FBodyInstance* BI) { BI->AddForce(Force, /*bAllowSubstepping=*/ true, bAccelChange); })
```

<a id="sym-1351005"></a>

## USkeletalMeshComponent::AddForceToAllBodiesBelow::__anonc05e11501402

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 1875 · function

```
USkeletalMeshComponent::AddForceToAllBodiesBelow::__anonc05e11501402(FBodyInstance* BI)
```

Лямбда AST · строки 1875–1877

```
1874 Захват лямбды — [Force, bAccelChange]
1876 Вызывает BI->AddForce(Force, /*bAllowSubstepping=*/ true, bAccelChange)
```

<a id="sym-1351006"></a>

## USkeletalMeshComponent::AddImpulseToAllBodiesBelow

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 1880 · function

```
void USkeletalMeshComponent::AddImpulseToAllBodiesBelow(FVector Impulse,FName BoneName,bool bVelChange,bool bIncludeSelf)
```

AST · строки 1880–1886

```
1882 Вызывает ForEachBodyBelow(BoneName, bIncludeSelf,/*bSkipCustomPhysics=*/false, [Impulse, bVelChange](FBodyInstance* BI) { BI->AddImpulse(Impulse, bVelChange); })
```

<a id="sym-1351007"></a>

## USkeletalMeshComponent::AddImpulseToAllBodiesBelow::__anonc05e11501502

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 1883 · function

```
USkeletalMeshComponent::AddImpulseToAllBodiesBelow::__anonc05e11501502(FBodyInstance* BI)
```

Лямбда AST · строки 1883–1885

```
1882 Захват лямбды — [Impulse, bVelChange]
1884 Вызывает BI->AddImpulse(Impulse, bVelChange)
```

<a id="sym-1351008"></a>

## USkeletalMeshComponent::OnUpdateTransform

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 1892 · function

```
void USkeletalMeshComponent::OnUpdateTransform(EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

AST · строки 1892–1951

```
1895 Вызывает Super::OnUpdateTransform(UpdateTransformFlags | EUpdateTransformFlags::SkipPhysicsUpdate, Teleport)
1898 Если (bPhysicsStateCreated && !(UpdateTransformFlags&EUpdateTransformFlags::SkipPhysicsUpdate))
1900   Ветка препроцессора — #if !OLD_FORCE_UPDATE_BEHAVIOR
1905     Объявляет — EAllowKinematicDeferral AllowDeferral = EAllowKinematicDeferral::AllowDeferral;
1907     Если (!!(UpdateTransformFlags & EUpdateTransformFlags::PropagateFromParent))
1909       Записывает в AllowDeferral значение EAllowKinematicDeferral::DisallowDeferral
1913       Объявляет — UWorld* World = GetWorld();
1914       Если (CVarEnableKinematicDeferralPrePhysicsCondition.GetValueOnGameThread())
1916         Если (World && (World->TickGroup == ETickingGroup::TG_PrePhysics))
1918           Записывает в AllowDeferral значение EAllowKinematicDeferral::AllowDeferral
1922       Если (GEnableKinematicDeferralStartPhysicsCondition)
1924         Если (World && (World->TickGroup == ETickingGroup::TG_StartPhysics))
1926           Записывает в AllowDeferral значение EAllowKinematicDeferral::AllowDeferral
1931     Вызывает UpdateKinematicBonesToAnim(GetComponentSpaceTransforms(), Teleport, false, AllowDeferral)
1932     Ветка препроцессора — #else
1933       Вызывает UpdateKinematicBonesToAnim(GetComponentSpaceTransforms(), ETeleportType::TeleportPhysics, false)
1938 Если (Teleport != ETeleportType::None)
1940   Вызывает ResetAnimInstanceDynamics(Teleport)
1944 Вызывает UpdateClothTransform(CVarClothPhysicsOnUpdateTransformTeleport.GetValueOnGameThread() ? Teleport : ETeleportType::None)
1946 Если (CVarUpdateRigidBodyScaling.GetValueOnGameThread())
1949   Вызывает UpdateRigidBodyScaling(Teleport)
```

<a id="sym-1351009"></a>

## USkeletalMeshComponent::UpdateOverlapsImpl

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 1953 · function

```
bool USkeletalMeshComponent::UpdateOverlapsImpl(const TOverlapArrayView * PendingOverlaps,bool bDoNotifies,const TOverlapArrayView * OverlapsAtEndLocation)
```

Возвращает результат UPrimitiveComponent::UpdateOverlapsImpl с аргументами PendingOverlaps, bDoNotifies, OverlapsAtEndLocation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1953–1957

```
1956 Возвращает UPrimitiveComponent::UpdateOverlapsImpl(PendingOverlaps, bDoNotifies, OverlapsAtEndLocation)
```

<a id="sym-1351010"></a>

## USkeletalMeshComponent::ShouldCreatePhysicsState

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 1959 · function

```
bool USkeletalMeshComponent::ShouldCreatePhysicsState() const
```

AST · строки 1959–1965

```
1961 Объявляет — bool bShouldCreatePhysicsState = Super::ShouldCreatePhysicsState();
1962 Обновляет bShouldCreatePhysicsState операцией &= с (LeaderPoseComponent.IsValid() == false)
1964 Возвращает bShouldCreatePhysicsState
```

<a id="sym-1351011"></a>

## USkeletalMeshComponent::HasValidPhysicsState

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 1967 · function

```
bool USkeletalMeshComponent::HasValidPhysicsState() const
```

AST · строки 1967–1970

```
1969 Возвращает !Bodies.IsEmpty()
```

<a id="sym-1351012"></a>

## USkeletalMeshComponent::OnCreatePhysicsState

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 1972 · function

```
void USkeletalMeshComponent::OnCreatePhysicsState()
```

AST · строки 1972–1996

```
1974 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(USkeletalMeshComponent::OnCreatePhysicsState)
1977 Если (bEnablePerPolyCollision == false)
1979   Вызывает InitArticulated(GetWorld()->GetPhysicsScene())
1980   Вызывает USceneComponent::OnCreatePhysicsState()
1981   Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
1982     Вызывает SendRenderDebugPhysics()
1985   Вызывает UE::PhysicsReplicationQuantization::NotifyComponentPhysicsState(this, /*bRegister*/true)
1987 Иначе
1989   Вызывает CreateBodySetup()
1990   Вызывает BodySetup->CreatePhysicsMeshes()
1991   Вызывает Super::OnCreatePhysicsState()
1995 Вызывает OnSkelMeshPhysicsCreated.Broadcast()
```

<a id="sym-1351013"></a>

## USkeletalMeshComponent::OnDestroyPhysicsState

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 1999 · function

```
void USkeletalMeshComponent::OnDestroyPhysicsState()
```

AST · строки 1999–2009

```
2001 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(USkeletalMeshComponent::OnDestroyPhysicsState)
2004 Вызывает UE::PhysicsReplicationQuantization::NotifyComponentPhysicsState(this, /*bRegister*/false)
2006 Вызывает DestroyPhysicsStateInternal()
2008 Вызывает Super::OnDestroyPhysicsState()
```

<a id="sym-1351014"></a>

## USkeletalMeshComponent::DestroyPhysicsStateInternal

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 2011 · function

```
void USkeletalMeshComponent::DestroyPhysicsStateInternal()
```

AST · строки 2011–2021

```
2013 Вызывает check(IsInGameThread())
2015 Если (bEnablePerPolyCollision == false)
2017   Вызывает UnWeldFromParent()
2018   Вызывает UnWeldChildren()
2019   Вызывает TermArticulated()
```

<a id="sym-1351015"></a>

## USkeletalMeshComponent::SendRenderDebugPhysics

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 2030 · function

```
void USkeletalMeshComponent::SendRenderDebugPhysics(FPrimitiveSceneProxy * OverrideSceneProxy)
```

AST · строки 2030–2069

```
2032 Объявляет — FPrimitiveSceneProxy* UseSceneProxy = OverrideSceneProxy ? OverrideSceneProxy : SceneProxy;
2033 Если (UseSceneProxy)
2035   Объявляет — TArray<FPrimitiveSceneProxy::FDebugMassData> DebugMassData;
2036   Вызывает DebugMassData.Reserve(Bodies.Num())
2038   Перебор — for (FBodyInstance* BI : Bodies)
2040     Если (BI && BI->IsValidBodyInstance())
2042       Объявляет — const int32 BoneIndex = BI->InstanceBoneIndex;
2043       Если (BoneIndex >= GetComponentSpaceTransforms().Num())
2045         Вызывает UE_LOGF(LogSkeletalMesh, Log, "SkeletalMeshComponent : (%d) Bone index out of bounds", BoneIndex)
2046         Переходит к следующей итерации — continue;
2048       Вызывает DebugMassData.AddDefaulted()
2049       Объявляет — FPrimitiveSceneProxy::FDebugMassData& MassData = DebugMassData.Last();
2050       Объявляет — const FTransform MassToWorld = BI->GetMassSpaceToWorldSpace();
2051       Объявляет — const FTransform& BoneTM = GetComponentSpaceTransforms()[BoneIndex];
2052       Объявляет — const FTransform BoneToWorld = BoneTM * GetComponentTransform();
2054       Записывает в MassData.LocalCenterOfMass значение BoneToWorld.InverseTransformPosition(MassToWorld.GetLocation())
2055       Записывает в MassData.LocalTensorOrientation значение MassToWorld.GetRotation() * BoneToWorld.GetRotation().Inverse()
2056       Записывает в MassData.MassSpaceInertiaTensor значение BI->GetBodyInertiaTensor()
2057       Записывает в MassData.BoneIndex значение BoneIndex
2061   Вызывает ENQUEUE_RENDER_COMMAND(SkeletalMesh_SendRenderDebugPhysics)(UE::RenderCommandPipe::SkeletalMesh, [UseSceneProxy, DebugMassData] { UseSceneProxy->SetDebugMassData(DebugMassData); } )
```

<a id="sym-1351016"></a>

## USkeletalMeshComponent::SendRenderDebugPhysics::__anonc05e11501602

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 2063 · function

```
USkeletalMeshComponent::SendRenderDebugPhysics::__anonc05e11501602
```

Лямбда AST · строки 2063–2065

```
2062 Захват лямбды — [UseSceneProxy, DebugMassData]
2064 Вызывает UseSceneProxy->SetDebugMassData(DebugMassData)
```

<a id="sym-1351017"></a>

## USkeletalMeshComponent::UpdateMeshForBrokenConstraints

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 2072 · function

```
void USkeletalMeshComponent::UpdateMeshForBrokenConstraints()
```

AST с фрагментами · строки 2072–2148

```
2074 Объявляет — UPhysicsAsset * const PhysicsAsset = GetPhysicsAsset();
2076 Если ( !GetSkeletalMeshAsset() || !PhysicsAsset )
2078   Завершает вызов без значения
2081 Вызывает DEBUGBROKENCONSTRAINTUPDATE(UE_LOGF(LogSkeletalMesh, Log, "%3.3f UpdateMeshForBrokenConstraints", GetWorld()->GetTimeSeconds());)
2084 Цикл — for(int32 ConstraintInstIndex = 0; ConstraintInstIndex < Constraints.Num(); ConstraintInstIndex++)
2087   Объявляет — FConstraintInstance* ConstraintInst = Constraints[ConstraintInstIndex];
2088   Если ( ConstraintInst && ConstraintInst->IsTerminated() )
2091     Объявляет — int32 JointBoneIndex = GetBoneIndex(ConstraintInst->GetChildBoneName());
2092     Если ( JointBoneIndex == INDEX_NONE )
2094       Переходит к следующей итерации — continue;
2097     Вызывает DEBUGBROKENCONSTRAINTUPDATE(UE_LOGF(LogSkeletalMesh, Log, "  Found Broken Constraint: (%d) %ls", JointBoneIndex, *PhysicsAsset->ConstraintSetup(ConstraintInstIndex)->JointName.ToString());)
2100     Цикл — for(int32 BodySetupIndex = 0; BodySetupIndex < PhysicsAsset->SkeletalBodySetups.Num(); BodySetupIndex++)
2102       Объявляет — UBodySetup* PhysicsAssetBodySetup = PhysicsAsset->SkeletalBodySetups[BodySetupIndex];
2103       Объявляет — int32 BoneIndex = GetBoneIndex(PhysicsAssetBodySetup->BoneName);
2104       Если ( BoneIndex != INDEX_NONE && (BoneIndex == JointBoneIndex || GetSkeletalMeshAsset()->GetRefSkeleton().BoneIsChildOf(BoneIndex, JointBoneIndex)) )
2107         Вызывает DEBUGBROKENCONSTRAINTUPDATE(UE_LOGF(LogSkeletalMesh, Log, "    Found Child Bone: (%d) %ls", BoneIndex, *PhysicsAssetBodySetup->BoneName.ToString());)
2109         Объявляет — FBodyInstance* ChildBodyInst = Bodies[BodySetupIndex];
2110         Если ( ChildBodyInst )
2113           Если ( !ChildBodyInst->IsInstanceSimulatingPhysics() )
2115             Вызывает DEBUGBROKENCONSTRAINTUPDATE(UE_LOGF(LogSkeletalMesh, Log, "      Unfixing body.");)
2116             Вызывает ChildBodyInst->SetInstanceSimulatePhysics(true, false, true)
2120         Объявляет — FConstraintInstance* ChildConstraintInst = FindConstraintInstance(PhysicsAssetBodySetup->BoneName);
2121         Если ( ChildConstraintInst )
2123           Если ( ChildConstraintInst->IsLinearPositionDriveEnabled() )
2125             Вызывает DEBUGBROKENCONSTRAINTUPDATE(UE_LOGF(LogSkeletalMesh, Log, "      Turning off LinearPositionDrive.");)
2126             Вызывает ChildConstraintInst->SetLinearPositionDrive(false, false, false)
2128           Если ( ChildConstraintInst->IsLinearVelocityDriveEnabled() )
2130             Вызывает DEBUGBROKENCONSTRAINTUPDATE(UE_LOGF(LogSkeletalMesh, Log, "      Turning off LinearVelocityDrive.");)
2131             Вызывает ChildConstraintInst->SetLinearVelocityDrive(false, false, false)
2133           Если ( ChildConstraintInst->IsAngularOrientationDriveEnabled() )
2135             Вызывает DEBUGBROKENCONSTRAINTUPDATE(UE_LOGF(LogSkeletalMesh, Log, "      Turning off AngularPositionDrive.");)
2136             Вызывает ChildConstraintInst->SetOrientationDriveTwistAndSwing(false, false)
2138           Если ( ChildConstraintInst->IsAngularVelocityDriveEnabled() )
2140             Вызывает DEBUGBROKENCONSTRAINTUPDATE(UE_LOGF(LogSkeletalMesh, Log, "      Turning off AngularVelocityDrive.");)
2141             Вызывает ChildConstraintInst->SetAngularVelocityDriveTwistAndSwing(false, false)
```

<a id="sym-1351018"></a>

## USkeletalMeshComponent::FindConstraintIndex

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 2151 · function

```
int32 USkeletalMeshComponent::FindConstraintIndex(FName ConstraintName)
```

AST · строки 2151–2155

```
2153 Объявляет — UPhysicsAsset * const PhysicsAsset = GetPhysicsAsset();
2154 Возвращает PhysicsAsset ? PhysicsAsset->FindConstraintIndex(ConstraintName) : INDEX_NONE
```

<a id="sym-1351019"></a>

## USkeletalMeshComponent::FindConstraintBoneName

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 2158 · function

```
FName USkeletalMeshComponent::FindConstraintBoneName(int32 ConstraintIndex)
```

AST · строки 2158–2162

```
2160 Объявляет — UPhysicsAsset * const PhysicsAsset = GetPhysicsAsset();
2161 Возвращает PhysicsAsset ? PhysicsAsset->FindConstraintBoneName(ConstraintIndex) : NAME_None
```

<a id="sym-1351020"></a>

## USkeletalMeshComponent::IsSimulatingPhysics

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 2164 · function

```
bool USkeletalMeshComponent::IsSimulatingPhysics(FName BoneName) const
```

AST · строки 2164–2182

```
2168 Если (BoneName == NAME_None && PhysicsTransformUpdateMode == EPhysicsTransformUpdateMode::ComponentTransformIsKinematic)
2171   Возвращает false
2176 Объявляет — FBodyInstance* BI = GetBodyInstance(BoneName);
2177 Если (BI)
2179   Возвращает BI->IsInstanceSimulatingPhysics()
2181 Возвращает false
```

<a id="sym-1351021"></a>

## USkeletalMeshComponent::GetBodyInstance

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 2184 · function

```
FBodyInstance * USkeletalMeshComponent::GetBodyInstance(FName BoneName,bool,int32) const
```

AST · строки 2184–2212

```
2186 Объявляет — UPhysicsAsset * const PhysicsAsset = GetPhysicsAsset();
2187 Объявляет — FBodyInstance* BodyInst = NULL;
2189 Если (PhysicsAsset != NULL)
2192   Если (BoneName == NAME_None)
2194     Если (Bodies.IsValidIndex(RootBodyData.BodyIndex))
2196       Записывает в BodyInst значение Bodies[RootBodyData.BodyIndex]
2200   Иначе
2202     Объявляет — int32 BodyIndex = PhysicsAsset->FindBodyIndex(BoneName);
2203     Если (Bodies.IsValidIndex(BodyIndex))
2205       Записывает в BodyInst значение Bodies[BodyIndex]
2211 Возвращает BodyInst
```

<a id="sym-1351022"></a>

## USkeletalMeshComponent::GetWeldedBodies

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 2214 · function

```
void USkeletalMeshComponent::GetWeldedBodies(TArray<FBodyInstance * > & OutWeldedBodies,TArray<FName> & OutLabels,bool bIncludingAutoWeld)
```

AST · строки 2214–2249

```
2216 Объявляет — UPhysicsAsset* PhysicsAsset = GetPhysicsAsset();
2218 Цикл — for (int32 BodyIdx = 0; BodyIdx < Bodies.Num(); ++BodyIdx)
2220   Объявляет — FBodyInstance* BI = Bodies[BodyIdx];
2221   Если (BI && (BI->WeldParent != nullptr || (bIncludingAutoWeld && BI->bAutoWeld)))
2223     Вызывает OutWeldedBodies.Add(BI)
2224     Если (PhysicsAsset)
2226       Если (UBodySetup * PhysicsAssetBodySetup = PhysicsAsset->SkeletalBodySetups[BodyIdx])
2228         Вызывает OutLabels.Add(PhysicsAssetBodySetup->BoneName)
2230       Иначе
2232         Вызывает OutLabels.Add(NAME_None)
2235     Иначе
2237       Вызывает OutLabels.Add(NAME_None)
2240     Перебор — for (USceneComponent * Child : GetAttachChildren())
2242       Если (UPrimitiveComponent * PrimChild = Cast<UPrimitiveComponent>(Child))
2244         Вызывает PrimChild->GetWeldedBodies(OutWeldedBodies, OutLabels, bIncludingAutoWeld)
```

<a id="sym-1351023"></a>

## USkeletalMeshComponent::ForEachBodyBelow

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 2251 · function

```
int32 USkeletalMeshComponent::ForEachBodyBelow(FName BoneName,bool bIncludeSelf,bool bSkipCustomType,TFunctionRef<void (FBodyInstance *)> Func)
```

AST · строки 2251–2309

```
2253 Если (BoneName == NAME_None && bIncludeSelf && !bSkipCustomType)
2255   Перебор — for (FBodyInstance* BI : Bodies) //we want all bodies so just iterate the regular array
2257     Вызывает Func(BI)
2260   Возвращает Bodies.Num()
2262 Иначе
2264   Объявляет — UPhysicsAsset* const PhysicsAsset = GetPhysicsAsset();
2265   Если (!PhysicsAsset || !GetSkeletalMeshAsset())
2267     Возвращает 0
2271   Если (!IsPhysicsStateCreated() || !bHasValidBodies)
2273     Вызывает FMessageLog("PIE").Warning(LOCTEXT("InvalidBodies", "Invalid Bodies : Make sure collision is enabled or root bone has body in PhysicsAsset."))
2274     Возвращает 0
2277   Объявляет — TArray<int32> BodyIndices;
2278   Вызывает BodyIndices.Reserve(Bodies.Num())
2279   Вызывает PhysicsAsset->GetBodyIndicesBelow(BodyIndices, BoneName, GetSkeletalMeshAsset(), bIncludeSelf)
2281   Объявляет — int32 NumBodiesFound = 0;
2282   Перебор — for (int32 BodyIdx : BodyIndices)
2285     Если (!Bodies.IsValidIndex(BodyIdx))
2287       Вызывает UE_LOGF(LogSkeletalMesh, Warning, "%s: assumed we had BodyIdx %d but we only have %d Bodies", __FUNCTION__, BodyIdx, Bodies.Num())
2288       Выходит из ближайшего цикла или switch — break;
2291     Объявляет — FBodyInstance* BI = Bodies[BodyIdx];
2292     Если (bSkipCustomType)
2294       Если (UBodySetup* PhysAssetBodySetup = PhysicsAsset->SkeletalBodySetups[BodyIdx])
2296         Если (PhysAssetBodySetup->PhysicsType != EPhysicsType::PhysType_Default)
2298           Переходит к следующей итерации — continue;
2303     Операция — ++NumBodiesFound
2304     Вызывает Func(BI)
2307   Возвращает NumBodiesFound
```

<a id="sym-1351024"></a>

## USkeletalMeshComponent::SetNotifyRigidBodyCollision

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 2311 · function

```
void USkeletalMeshComponent::SetNotifyRigidBodyCollision(bool bNewNotifyRigidBodyCollision)
```

AST · строки 2311–2322

```
2313 Перебор — for(FBodyInstance* BI : Bodies)
2315   Вызывает BI->SetInstanceNotifyRBCollision(bNewNotifyRigidBodyCollision)
2318 Если (Bodies.Num() > 0)
2320   Вызывает OnComponentCollisionSettingsChanged()
```

<a id="sym-1351025"></a>

## USkeletalMeshComponent::SetBodyNotifyRigidBodyCollision

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 2324 · function

```
void USkeletalMeshComponent::SetBodyNotifyRigidBodyCollision(bool bNewNotifyRigidBodyCollision,FName BoneName)
```

AST · строки 2324–2332

```
2326 Если (FBodyInstance* BI = GetBodyInstance(BoneName))
2328   Вызывает BI->SetInstanceNotifyRBCollision(bNewNotifyRigidBodyCollision)
2330   Вызывает OnComponentCollisionSettingsChanged()
```

<a id="sym-1351026"></a>

## USkeletalMeshComponent::SetNotifyRigidBodyCollisionBelow

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 2334 · function

```
void USkeletalMeshComponent::SetNotifyRigidBodyCollisionBelow(bool bNewNotifyRigidBodyCollision,FName BoneName,bool bIncludeSelf)
```

AST · строки 2334–2345

```
2336 Объявляет — const int32 NumBodiesFound = ForEachBodyBelow(BoneName, bIncludeSelf, /*bSkipCustomType=*/false, [bNewNotifyRigidBodyCollision](FBodyInstance* BI) { BI->SetInstanceNotifyRBCollision(bNewNotifyRigidBodyCollision); });
2341 Если (NumBodiesFound > 0)
2343   Вызывает OnComponentCollisionSettingsChanged()
```

<a id="sym-1351027"></a>

## USkeletalMeshComponent::SetNotifyRigidBodyCollisionBelow::__anonc05e11501702

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 2337 · function

```
USkeletalMeshComponent::SetNotifyRigidBodyCollisionBelow::__anonc05e11501702(FBodyInstance* BI)
```

Лямбда AST · строки 2337–2339

```
2336 Захват лямбды — [bNewNotifyRigidBodyCollision]
2338 Вызывает BI->SetInstanceNotifyRBCollision(bNewNotifyRigidBodyCollision)
```

<a id="sym-1351028"></a>

## USkeletalMeshComponent::GetConstraintByName

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 2347 · function

```
FConstraintInstanceAccessor USkeletalMeshComponent::GetConstraintByName(FName ConstraintName,bool bIncludesTerminated)
```

AST · строки 2347–2363

```
2349 Объявляет — int32 ConstraintIndex = FindConstraintIndex(ConstraintName);
2350 Если (ConstraintIndex == INDEX_NONE || ConstraintIndex >= Constraints.Num())
2352   Возвращает FConstraintInstanceAccessor()
2355 Если (FConstraintInstance* Constraint = Constraints[ConstraintIndex])
2357   Если (bIncludesTerminated || !Constraint->IsTerminated())
2359     Возвращает FConstraintInstanceAccessor(this, ConstraintIndex)
2362 Возвращает FConstraintInstanceAccessor()
```

<a id="sym-1351029"></a>

## USkeletalMeshComponent::GetConstraints

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 2365 · function

```
void USkeletalMeshComponent::GetConstraints(bool bIncludesTerminated,TArray<FConstraintInstanceAccessor> & OutConstraints)
```

AST · строки 2365–2380

```
2367 Если (UPhysicsAsset* const PhysicsAsset = GetPhysicsAsset())
2369   Цикл — for (int32 i = 0; i < Constraints.Num(); i++)
2371     Если (FConstraintInstance* ConstraintInstance = Constraints[i])
2373       Если (bIncludesTerminated || !ConstraintInstance->IsTerminated())
2375         Вызывает OutConstraints.Add(FConstraintInstanceAccessor(this, i))
```

<a id="sym-1351030"></a>

## USkeletalMeshComponent::GetConstraintsFromBody

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 2382 · function

```
void USkeletalMeshComponent::GetConstraintsFromBody(FName BodyName,bool bParentConstraints,bool bChildConstraints,bool bIncludesTerminated,TArray<FConstraintInstanceAccessor> & OutConstraints)
```

AST · строки 2382–2404

```
2384 Если (UPhysicsAsset* const PhysicsAsset = GetPhysicsAsset())
2386   Цикл — for (int32 i = 0; i < Constraints.Num(); i++)
2388     Если (FConstraintInstance* ConstraintInstance = Constraints[i])
2390       Если (bIncludesTerminated || !ConstraintInstance->IsTerminated())
2392         Если (bParentConstraints && ConstraintInstance->GetChildBoneName() == BodyName)
2394           Вызывает OutConstraints.Add(FConstraintInstanceAccessor(this, i))
2396         Если (bChildConstraints && ConstraintInstance->GetParentBoneName() == BodyName)
2398           Вызывает OutConstraints.Add(FConstraintInstanceAccessor(this, i))
```

<a id="sym-1351031"></a>

## USkeletalMeshComponent::BreakConstraint

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 2406 · function

```
void USkeletalMeshComponent::BreakConstraint(FVector Impulse,FVector HitLocation,FName InBoneName)
```

AST · строки 2406–2439

```
2409 Объявляет — int32 ConstraintIndex = FindConstraintIndex(InBoneName);
2410 Если ( ConstraintIndex == INDEX_NONE || ConstraintIndex >= Constraints.Num() )
2412   Завершает вызов без значения
2415 Объявляет — FConstraintInstance* Constraint = Constraints[ConstraintIndex];
2417 Если ( Constraint->IsTerminated() )
2419   Завершает вызов без значения
2422 Объявляет — UPhysicsAsset * const PhysicsAsset = GetPhysicsAsset();
2425 Объявляет — FBodyInstance* Body = GetBodyInstance(Constraint->GetChildBoneName());
2427 Если ( Body != NULL && !Body->IsInstanceSimulatingPhysics() )
2430   Вызывает Body->SetInstanceSimulatePhysics(true, false, true)
2434 Вызывает Constraint->TermConstraint()
2436 Вызывает UpdateMeshForBrokenConstraints()
2438 Вызывает AddImpulseAtLocation(Impulse, HitLocation, InBoneName)
```

<a id="sym-1351032"></a>

## USkeletalMeshComponent::SetAngularLimits

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 2442 · function

```
void USkeletalMeshComponent::SetAngularLimits(FName InBoneName,float Swing1LimitAngle,float TwistLimitAngle,float Swing2LimitAngle)
```

AST · строки 2442–2472

```
2444 Объявляет — int32 ConstraintIndex = FindConstraintIndex(InBoneName);
2445 Если (ConstraintIndex == INDEX_NONE || ConstraintIndex >= Constraints.Num())
2447   Завершает вызов без значения
2450 Объявляет — FConstraintInstance* Constraint = Constraints[ConstraintIndex];
2452 Если (Constraint->IsTerminated())
2454   Завершает вызов без значения
2457 Объявляет — UPhysicsAsset * const PhysicsAsset = GetPhysicsAsset();
2460 Объявляет — FBodyInstance* Body = GetBodyInstance(Constraint->GetChildBoneName());
2462 Если (Body != NULL && Body->IsInstanceSimulatingPhysics())
2465   Вызывает Body->SetInstanceSimulatePhysics(true, false, true)
2469 Вызывает Constraint->SetAngularSwing1Limit(Swing1LimitAngle == 0 ? ACM_Locked : (Swing1LimitAngle >= 180) ? ACM_Free : ACM_Limited, Swing1LimitAngle)
2470 Вызывает Constraint->SetAngularTwistLimit(TwistLimitAngle == 0 ? ACM_Locked : (TwistLimitAngle >= 180) ? ACM_Free : ACM_Limited, TwistLimitAngle)
2471 Вызывает Constraint->SetAngularSwing2Limit(Swing2LimitAngle == 0 ? ACM_Locked : (Swing2LimitAngle >= 180) ? ACM_Free : ACM_Limited, Swing2LimitAngle)
```

<a id="sym-1351033"></a>

## USkeletalMeshComponent::GetCurrentJointAngles

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 2475 · function

```
void USkeletalMeshComponent::GetCurrentJointAngles(FName InBoneName,float & Swing1Angle,float & TwistAngle,float & Swing2Angle)
```

AST · строки 2475–2488

```
2477 Объявляет — int32 ConstraintIndex = FindConstraintIndex(InBoneName);
2478 Если (ConstraintIndex == INDEX_NONE || ConstraintIndex >= Constraints.Num())
2480   Завершает вызов без значения
2483 Объявляет — FConstraintInstance* Constraint = Constraints[ConstraintIndex];
2485 Записывает в Swing1Angle значение FMath::RadiansToDegrees(Constraint->GetCurrentSwing1())
2486 Записывает в Swing2Angle значение FMath::RadiansToDegrees(Constraint->GetCurrentSwing2())
2487 Записывает в TwistAngle значение FMath::RadiansToDegrees(Constraint->GetCurrentTwist())
```

<a id="sym-1351034"></a>

## USkeletalMeshComponent::SetPhysicsAsset

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 2491 · function

```
void USkeletalMeshComponent::SetPhysicsAsset(UPhysicsAsset * InPhysicsAsset,bool bForceReInit)
```

AST · строки 2491–2542

```
2494 Если (bForceReInit || InPhysicsAsset != GetPhysicsAsset())
2497   Вызывает TermArticulated()
2500   Вызывает Super::SetPhysicsAsset(InPhysicsAsset, bForceReInit)
2501   Вызывает MarkRenderStateDirty()
2504   Вызывает UpdateHasValidBodies()
2507   Если (GetSkeletalMeshAsset())
2510     Вызывает RequiredBones.Reset(GetSkeletalMeshAsset()->GetRefSkeleton().GetNum())
2511     Вызывает RequiredBones.AddUninitialized(GetSkeletalMeshAsset()->GetRefSkeleton().GetNum() )
2512     Цикл — for(int32 i=0; i< GetSkeletalMeshAsset()->GetRefSkeleton().GetNum(); i++)
2514       Записывает в RequiredBones[i] значение (FBoneIndexType)i
2516     Вызывает RefreshBoneTransforms()
2519     Объявляет — UWorld* World = GetWorld();
2520     Если (World && World->GetPhysicsScene() != nullptr)
2523       Вызывает InitArticulated(World->GetPhysicsScene())
2526   Иначе
2529     Вызывает Super::SetPhysicsAsset(InPhysicsAsset, bForceReInit)
2532     Вызывает UpdateHasValidBodies()
2536   Записывает в bRequiredBonesUpToDate значение false
2538   Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
2539     Вызывает SendRenderDebugPhysics()
```

<a id="sym-1351035"></a>

## USkeletalMeshComponent::UpdateHasValidBodies

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 2545 · function

```
void USkeletalMeshComponent::UpdateHasValidBodies()
```

AST · строки 2545–2573

```
2548 Записывает в bHasValidBodies значение false
2550 Объявляет — const UPhysicsAsset* const PhysicsAsset = GetPhysicsAsset();
2553 Если (PhysicsAsset != NULL)
2556   Цикл — for( int32 BodyIndex = 0; BodyIndex < PhysicsAsset->SkeletalBodySetups.Num(); BodyIndex++ )
2558     Объявляет — int32 BoneIndex = INDEX_NONE;
2560     Если (TObjectPtr<USkeletalBodySetup> SkeletalBodySetup = PhysicsAsset->SkeletalBodySetups[BodyIndex])
2562       Записывает в BoneIndex значение GetBoneIndex(SkeletalBodySetup->BoneName)
2566     Если (BoneIndex != INDEX_NONE)
2568       Записывает в bHasValidBodies значение true
2569       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1351036"></a>

## USkeletalMeshComponent::UpdateBoneBodyMapping

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 2575 · function

```
void USkeletalMeshComponent::UpdateBoneBodyMapping()
```

AST · строки 2575–2610

```
2577 Если (Bodies.Num() > 0)
2580   Если (const UPhysicsAsset* const PhysicsAsset = GetPhysicsAsset())
2582     Объявляет — bool bNeedsReInit = false;
2585     Цикл — for (int32 BodyIndex = 0; BodyIndex < PhysicsAsset->SkeletalBodySetups.Num(); BodyIndex++)
2588       Объявляет — int32 BoneIndex = GetBoneIndex(PhysicsAsset->SkeletalBodySetups[BodyIndex]->BoneName);
2589       Объявляет — FBodyInstance* Inst = Bodies[BodyIndex];
2590       Вызывает check(Inst)
2593       Объявляет — bool bHasValidBone = (BoneIndex != INDEX_NONE);
2594       Если (bHasValidBone != Inst->IsValidBodyInstance())
2597         Записывает в bNeedsReInit значение true
2600       Записывает в Inst->InstanceBoneIndex значение BoneIndex
2604     Если (bNeedsReInit)
2606       Вызывает RecreatePhysicsState()
```

<a id="sym-1351037"></a>

## USkeletalMeshComponent::UpdatePhysicsToRBChannels

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 2612 · function

```
void USkeletalMeshComponent::UpdatePhysicsToRBChannels()
```

AST · строки 2612–2621

```
2615 Цикл — for (int32 i = 0; i < Bodies.Num(); i++)
2617   Объявляет — FBodyInstance* BI = Bodies[i];
2618   Вызывает check(BI)
2619   Вызывает BI->UpdatePhysicsFilterData()
```

<a id="sym-1351038"></a>

## GetTypedSkinnedVertexPositionWithCloth

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 2624 · function

```
FVector GetTypedSkinnedVertexPositionWithCloth(USkeletalMeshComponent * Component,int32 VertexIndex,const FSkeletalMeshLODRenderData & LODData,const FSkinWeightVertexBuffer & SkinWeightBuffer,TArray<FMatrix44f> & CachedRefToLocals)
```

AST · строки 2624–2673

```
2627 Объявляет — int32 SectionIndex;
2628 Объявляет — int32 VertIndexInChunk;
2629 Вызывает LODData.GetSectionFromVertexIndex(VertexIndex, SectionIndex, VertIndexInChunk)
2630 Объявляет — const FSkelMeshRenderSection& Section = LODData.RenderSections[SectionIndex];
2633 Если (Component->GetSkeletalMeshAsset() && Component->GetSkeletalMeshAsset()->GetMeshClothingAssets().Num() > 0 && !Component->bDisableClothSimulation && Component->ClothBlendWeight > 0.0f // if cloth blend weight is 0.0, only showing skinned vertices regardless of simulation positions )
2639   Объявляет — bool bClothVertex = false;
2640   Объявляет — FGuid ClothAssetGuid;
2644   Если (Section.HasClothingData())
2646     Записывает в bClothVertex значение true
2647     Записывает в ClothAssetGuid значение Section.ClothingData.AssetGuid
2650   Если (bClothVertex)
2652     Объявляет — FVector SimulatedPos;
2653     Если (Component->GetClothSimulatedPosition_GameThread(ClothAssetGuid, VertIndexInChunk, SimulatedPos))
2657       Записывает в SimulatedPos значение Component->GetComponentTransform().InverseTransformPosition(SimulatedPos)
2660       Если (Component->ClothBlendWeight < 1.0f)
2663         Объявляет — FVector SkinnedPos = (FVector)GetTypedSkinnedVertexPosition<bCachedMatrices>(Component, Section, LODData.StaticVertexBuffers.PositionVertexBuffer, SkinWeightBuffer, VertIndexInChunk, CachedRefToLocals);
2665         Записывает в SimulatedPos значение SimulatedPos*Component->ClothBlendWeight + SkinnedPos*(1.0f - Component->ClothBlendWeight)
2667       Возвращает SimulatedPos
2672 Возвращает (FVector)GetTypedSkinnedVertexPosition<bCachedMatrices>(Component, Section, LODData.StaticVertexBuffers.PositionVertexBuffer, SkinWeightBuffer, VertIndexInChunk, CachedRefToLocals)
```

<a id="sym-1351039"></a>

## USkeletalMeshComponent::GetSkinnedVertexPosition

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 2675 · function

```
FVector3f USkeletalMeshComponent::GetSkinnedVertexPosition(USkeletalMeshComponent * Component,int32 VertexIndex,const FSkeletalMeshLODRenderData & LODData,const FSkinWeightVertexBuffer & SkinWeightBuffer)
```

AST · строки 2675–2679

```
2677 Объявляет — TArray<FMatrix44f> Dummy;
2678 Возвращает (FVector3f)GetTypedSkinnedVertexPositionWithCloth<false>(Component, VertexIndex, LODData, SkinWeightBuffer, Dummy)
```

<a id="sym-1351040"></a>

## USkeletalMeshComponent::GetSkinnedVertexPosition

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 2681 · function

```
FVector3f USkeletalMeshComponent::GetSkinnedVertexPosition(USkeletalMeshComponent * Component,int32 VertexIndex,const FSkeletalMeshLODRenderData & LODData,const FSkinWeightVertexBuffer & SkinWeightBuffer,TArray<FMatrix44f> & CachedRefToLocals)
```

AST · строки 2681–2684

```
2683 Возвращает (FVector3f)GetTypedSkinnedVertexPositionWithCloth<true>(Component, VertexIndex, LODData, SkinWeightBuffer, CachedRefToLocals)
```

<a id="sym-1351041"></a>

## USkeletalMeshComponent::ComputeSkinnedPositions

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 2686 · function

```
void USkeletalMeshComponent::ComputeSkinnedPositions(USkeletalMeshComponent * Component,TArray<FVector3f> & OutPositions,TArray<FMatrix44f> & CachedRefToLocals,const FSkeletalMeshLODRenderData & LODData,const FSkinWeightVertexBuffer & SkinWeightBuffer)
```

AST · строки 2686–2792

```
2689 Если (!Component->GetSkeletalMeshAsset())
2691   Завершает вызов без значения
2694 Если (Component->GetSkeletalMeshAsset()->GetMeshClothingAssets().Num() > 0 && !Component->bDisableClothSimulation && Component->ClothBlendWeight > 0.0f // if cloth blend weight is 0.0, only showing skinned vertices regardless of simulation positions )
2700   Объявляет — const TMap<int32, FClothSimulData>& ClothData = Component->GetCurrentClothingData_GameThread();
2701   Если (ClothData.Num() == 0)
2703     Завершает вызов без значения
2706   Вызывает OutPositions.Empty()
2707   Вызывает OutPositions.AddUninitialized(LODData.GetNumVertices())
2710   Цикл — for (int32 SectionIdx = 0; SectionIdx < LODData.RenderSections.Num(); ++SectionIdx)
2712     Объявляет — const FSkelMeshRenderSection& Section = LODData.RenderSections[SectionIdx];
2714     Объявляет — bool bClothVertex = false;
2715     Объявляет — int32 ClothAssetIndex = -1;
2716     Объявляет — FGuid ClothAssetGuid;
2720     Если (Section.HasClothingData())
2722       Записывает в bClothVertex значение true
2723       Записывает в ClothAssetIndex значение Section.CorrespondClothAssetIndex
2724       Записывает в ClothAssetGuid значение Section.ClothingData.AssetGuid
2727     Если (bClothVertex)
2729       Объявляет — int32 AssetIndex = Component->GetSkeletalMeshAsset()->GetClothingAssetIndex(ClothAssetGuid);
2730       Если (AssetIndex != INDEX_NONE)
2732         Объявляет — const FClothSimulData* ActorData = ClothData.Find(AssetIndex);
2734         Если (ActorData)
2736           Объявляет — const uint32 SoftOffset = Section.GetVertexBufferIndex();
2737           Объявляет — const uint32 NumSoftVerts = FMath::Min(Section.GetNumVertices(), ActorData->Positions.Num());
2740           Если (Component->ClothBlendWeight < 1.0f)
2742             Цикл — for (uint32 SoftIdx = 0; SoftIdx < NumSoftVerts; ++SoftIdx)
2744               Объявляет — FVector3f SimulatedPos = ActorData->Positions[SoftIdx];
2746               Объявляет — FVector3f SkinnedPosition = GetTypedSkinnedVertexPosition<true>(Component, Section, LODData.StaticVertexBuffers.PositionVertexBuffer, SkinWeightBuffer, SoftIdx, CachedRefToLocals);
2748               Записывает в OutPositions[SoftOffset + SoftIdx] значение SimulatedPos*Component->ClothBlendWeight + SkinnedPosition*(1.0f - Component->ClothBlendWeight)
2751           Иначе
2753             Цикл — for (uint32 SoftIdx = 0; SoftIdx < NumSoftVerts; ++SoftIdx)
2755               Записывает в OutPositions[SoftOffset + SoftIdx] значение ActorData->Positions[SoftIdx]
2759           Завершает вызов без значения
2765     Объявляет — const uint32 SoftOffset = Section.GetVertexBufferIndex();
2766     Объявляет — const uint32 NumSoftVerts = Section.GetNumVertices();
2767     Цикл — for (uint32 SoftIdx = 0; SoftIdx < NumSoftVerts; ++SoftIdx)
2769       Объявляет — FVector3f SkinnedPosition = GetTypedSkinnedVertexPosition<true>(Component, Section, LODData.StaticVertexBuffers.PositionVertexBuffer, SkinWeightBuffer, SoftIdx, CachedRefToLocals);
2770       Записывает в OutPositions[SoftOffset + SoftIdx] значение SkinnedPosition
2774 Иначе
2776   Вызывает OutPositions.Empty()
2777   Вызывает OutPositions.AddUninitialized(LODData.GetNumVertices())
2779   Цикл — for (int32 SectionIdx = 0; SectionIdx < LODData.RenderSections.Num(); ++SectionIdx)
2781     Объявляет — const FSkelMeshRenderSection& Section = LODData.RenderSections[SectionIdx];
2783     Объявляет — const uint32 SoftOffset = Section.GetVertexBufferIndex();
2784     Объявляет — const uint32 NumSoftVerts = Section.GetNumVertices();
2785     Цикл — for (uint32 SoftIdx = 0; SoftIdx < NumSoftVerts; ++SoftIdx)
2787       Объявляет — FVector3f SkinnedPosition = GetTypedSkinnedVertexPosition<true>(Component, Section, LODData.StaticVertexBuffers.PositionVertexBuffer, SkinWeightBuffer, SoftIdx, CachedRefToLocals);
2788       Записывает в OutPositions[SoftOffset + SoftIdx] значение SkinnedPosition
```

<a id="sym-1351042"></a>

## USkeletalMeshComponent::GetSkinnedTangentBasis

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 2794 · function

```
void USkeletalMeshComponent::GetSkinnedTangentBasis(USkeletalMeshComponent * Component,int32 VertexIndex,const FSkeletalMeshLODRenderData & LODData,const FSkinWeightVertexBuffer & SkinWeightBuffer,TArray<FMatrix44f> & CachedRefToLocals,FVector3f & OutTangentX,FVector3f & OutTangentY,FVector3f & OutTangentZ)
```

AST · строки 2794–2804

```
2796 Объявляет — int32 SectionIndex;
2797 Объявляет — int32 VertIndexInChunk;
2798 Вызывает LODData.GetSectionFromVertexIndex(VertexIndex, SectionIndex, VertIndexInChunk)
2800 Вызывает check(SectionIndex < LODData.RenderSections.Num())
2801 Объявляет — const FSkelMeshRenderSection& Section = LODData.RenderSections[SectionIndex];
2803 Возвращает GetTypedSkinnedTangentBasis(Component, Section, LODData.StaticVertexBuffers, SkinWeightBuffer, VertIndexInChunk, CachedRefToLocals, OutTangentX, OutTangentY, OutTangentZ)
```

<a id="sym-1351043"></a>

## USkeletalMeshComponent::ComputeSkinnedTangentBasis

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 2806 · function

```
void USkeletalMeshComponent::ComputeSkinnedTangentBasis(USkeletalMeshComponent * Component,TArray<FVector3f> & OutTangenXYZ,TArray<FMatrix44f> & CachedRefToLocals,const FSkeletalMeshLODRenderData & LODData,const FSkinWeightVertexBuffer & SkinWeightBuffer)
```

AST · строки 2806–2829

```
2809 Если (!Component->GetSkeletalMeshAsset())
2811   Завершает вызов без значения
2814 Вызывает OutTangenXYZ.Empty()
2815 Вызывает OutTangenXYZ.AddUninitialized(LODData.GetNumVertices() * 3)
2817 Цикл — for (int32 SectionIdx = 0; SectionIdx < LODData.RenderSections.Num(); ++SectionIdx)
2819   Объявляет — const FSkelMeshRenderSection& Section = LODData.RenderSections[SectionIdx];
2821   Объявляет — const uint32 SoftOffset = Section.GetVertexBufferIndex();
2822   Объявляет — const uint32 NumSoftVerts = Section.GetNumVertices();
2823   Цикл — for (uint32 SoftIdx = 0; SoftIdx < NumSoftVerts; ++SoftIdx)
2825     Объявляет — const uint32 TangentOffset = (SoftOffset + SoftIdx) * 3;
2826     Вызывает GetTypedSkinnedTangentBasis(Component, Section, LODData.StaticVertexBuffers, SkinWeightBuffer, SoftIdx, CachedRefToLocals, OutTangenXYZ[TangentOffset + 0], OutTangenXYZ[TangentOffset + 1], OutTangenXYZ[TangentOffset + 2])
```

<a id="sym-1351044"></a>

## USkeletalMeshComponent::SetEnablePerPolyCollision

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 2831 · function

```
void USkeletalMeshComponent::SetEnablePerPolyCollision(bool bInEnablePerPolyCollision)
```

AST · строки 2831–2844

```
2833 Если (bInEnablePerPolyCollision != bEnablePerPolyCollision)
2835   Вызывает DestroyPhysicsState()
2837   Записывает в bEnablePerPolyCollision значение bInEnablePerPolyCollision
2839   Если (IsRegistered())
2841     Вызывает CreatePhysicsState()
```

<a id="sym-1351045"></a>

## USkeletalMeshComponent::SetEnableBodyGravity

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 2846 · function

```
void USkeletalMeshComponent::SetEnableBodyGravity(bool bEnableGravity,FName BoneName)
```

AST · строки 2846–2852

```
2848 Если (FBodyInstance* BI = GetBodyInstance(BoneName))
2850   Вызывает BI->SetEnableGravity(bEnableGravity)
```

<a id="sym-1351046"></a>

## USkeletalMeshComponent::IsBodyGravityEnabled

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 2854 · function

```
bool USkeletalMeshComponent::IsBodyGravityEnabled(FName BoneName)
```

AST · строки 2854–2858

```
2856 Объявляет — const FBodyInstance* BI = GetBodyInstance(BoneName);
2857 Возвращает BI && BI->bEnableGravity
```

<a id="sym-1351047"></a>

## USkeletalMeshComponent::SetEnableGravityOnAllBodiesBelow

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 2860 · function

```
void USkeletalMeshComponent::SetEnableGravityOnAllBodiesBelow(bool bEnableGravity,FName BoneName,bool bIncludeSelf)
```

AST · строки 2860–2866

```
2862 Вызывает ForEachBodyBelow(BoneName, bIncludeSelf, /*bSkipCustomPhysics=*/false, [bEnableGravity](FBodyInstance* BI) { BI->SetEnableGravity(bEnableGravity); })
```

<a id="sym-1351048"></a>

## USkeletalMeshComponent::SetEnableGravityOnAllBodiesBelow::__anonc05e11501802

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 2863 · function

```
USkeletalMeshComponent::SetEnableGravityOnAllBodiesBelow::__anonc05e11501802(FBodyInstance* BI)
```

Лямбда AST · строки 2863–2865

```
2862 Захват лямбды — [bEnableGravity]
2864 Вызывает BI->SetEnableGravity(bEnableGravity)
```

<a id="sym-1351049"></a>

## USkeletalMeshComponent::GetSquaredDistanceToCollision

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 2873 · function

```
bool USkeletalMeshComponent::GetSquaredDistanceToCollision(const FVector & Point,float & OutSquaredDistance,FVector & OutClosestPointOnCollision) const
```

AST · строки 2873–2908

```
2875 Записывает в OutClosestPointOnCollision значение Point
2876 Объявляет — bool bHasResult = false;
2878 Цикл — for (int32 BodyIdx = 0; BodyIdx < Bodies.Num(); ++BodyIdx)
2880   Объявляет — FBodyInstance* BodyInst = Bodies[BodyIdx];
2881   Если (BodyInst && BodyInst->IsValidBodyInstance() && (BodyInst->GetCollisionEnabled() != ECollisionEnabled::NoCollision))
2883     Объявляет — FVector ClosestPoint;
2884     Объявляет — float DistanceSqr = -1.f;
2886     Если (!Bodies[BodyIdx]->GetSquaredDistanceToBody(Point, DistanceSqr, ClosestPoint))
2889       Переходит к следующей итерации — continue;
2892     Если (!bHasResult || (DistanceSqr < OutSquaredDistance))
2894       Записывает в bHasResult значение true
2895       Записывает в OutSquaredDistance значение DistanceSqr
2896       Записывает в OutClosestPointOnCollision значение ClosestPoint
2899       Если (DistanceSqr <= UE_KINDA_SMALL_NUMBER)
2901         Выходит из ближайшего цикла или switch — break;
2907 Возвращает bHasResult
```

<a id="sym-1351050"></a>

## USkeletalMeshComponent::GetClosestPointOnPhysicsAsset

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 2912 · function

```
bool USkeletalMeshComponent::GetClosestPointOnPhysicsAsset(const FVector & WorldPosition,FClosestPointOnPhysicsAsset & ClosestPointOnPhysicsAsset,bool bApproximate) const
```

AST · строки 2912–2961

```
2914 Вызывает SCOPE_CYCLE_COUNTER(STAT_GetClosestPointOnPhysicsAsset)
2916 Объявляет — bool bSuccess = false;
2917 Объявляет — const UPhysicsAsset* PhysicsAsset = GetPhysicsAsset();
2918 Объявляет — const FReferenceSkeleton* RefSkeleton = GetSkeletalMeshAsset() ? &GetSkeletalMeshAsset()->GetRefSkeleton() : nullptr;
2919 Если (PhysicsAsset && RefSkeleton)
2921   Объявляет — const TArray<FTransform>& BoneTransforms = GetComponentSpaceTransforms();
2922   Объявляет — const bool bHasLeaderPoseComponent = LeaderPoseComponent.IsValid();
2923   Объявляет — const FVector ComponentPosition = GetComponentTransform().InverseTransformPosition(WorldPosition);
2925   Объявляет — float CurrentClosestDistance = FLT_MAX;
2926   Объявляет — int32 CurrentClosestBoneIndex = INDEX_NONE;
2927   Объявляет — const UBodySetup* CurrentClosestBodySetup = nullptr;
2929   Перебор — for(const UBodySetup* BodySetupInstance : PhysicsAsset->SkeletalBodySetups)
2931     Записывает в ClosestPointOnPhysicsAsset.Distance значение FLT_MAX
2932     Объявляет — const FName BoneName = BodySetupInstance->BoneName;
2933     Объявляет — const int32 BoneIndex = RefSkeleton->FindBoneIndex(BoneName);
2934     Если (BoneIndex != INDEX_NONE)
2936       Объявляет — const FTransform BoneTM = bHasLeaderPoseComponent ? GetBoneTransform(BoneIndex) : BoneTransforms[BoneIndex];
2937       Объявляет — const float Dist = bApproximate ? (BoneTM.GetLocation() - ComponentPosition).SizeSquared() : BodySetupInstance->GetShortestDistanceToPoint(ComponentPosition, BoneTM);
2939       Если (Dist < CurrentClosestDistance)
2941         Записывает в CurrentClosestDistance значение Dist
2942         Записывает в CurrentClosestBoneIndex значение BoneIndex
2943         Записывает в CurrentClosestBodySetup значение BodySetupInstance
2945         Если (Dist <= 0.f)
2945           Выходит из ближайшего цикла или switch — break;
2950   Если (CurrentClosestBoneIndex >= 0)
2952     Записывает в bSuccess значение true
2954     Объявляет — const FTransform BoneTM = bHasLeaderPoseComponent ? GetBoneTransform(CurrentClosestBoneIndex) : (BoneTransforms[CurrentClosestBoneIndex] * GetComponentTransform());
2955     Записывает в ClosestPointOnPhysicsAsset.Distance значение CurrentClosestBodySetup->GetClosestPointAndNormal(WorldPosition, BoneTM, ClosestPointOnPhysicsAsset.ClosestWorldPosition, ClosestPointOnPhysicsAsset.Normal)
2956     Записывает в ClosestPointOnPhysicsAsset.BoneName значение CurrentClosestBodySetup->BoneName
2960 Возвращает bSuccess
```

<a id="sym-1351051"></a>

## USkeletalMeshComponent::K2_GetClosestPointOnPhysicsAsset

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 2963 · function

```
bool USkeletalMeshComponent::K2_GetClosestPointOnPhysicsAsset(const FVector & WorldPosition,FVector & ClosestWorldPosition,FVector & Normal,FName & BoneName,float & Distance) const
```

AST · строки 2963–2983

```
2965 Объявляет — FClosestPointOnPhysicsAsset ClosestPointOnPhysicsAsset;
2966 Объявляет — bool bSuccess = GetClosestPointOnPhysicsAsset(WorldPosition, ClosestPointOnPhysicsAsset, /*bApproximate =*/ false);
2967 Если (bSuccess)
2969   Записывает в ClosestWorldPosition значение ClosestPointOnPhysicsAsset.ClosestWorldPosition
2970   Записывает в Normal значение ClosestPointOnPhysicsAsset.Normal
2971   Записывает в BoneName значение ClosestPointOnPhysicsAsset.BoneName
2972   Записывает в Distance значение ClosestPointOnPhysicsAsset.Distance
2974 Иначе
2976   Записывает в ClosestWorldPosition значение FVector::ZeroVector
2977   Записывает в Normal значение FVector::ZeroVector
2978   Записывает в BoneName значение NAME_None
2979   Записывает в Distance значение -1
2982 Возвращает bSuccess
```

<a id="sym-1351052"></a>

## USkeletalMeshComponent::LineTraceComponent

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 2985 · function

```
bool USkeletalMeshComponent::LineTraceComponent(struct FHitResult & OutHit,const FVector Start,const FVector End,const struct FCollisionQueryParams & Params)
```

AST · строки 2985–3027

```
2987 Объявляет — UWorld* const World = GetWorld();
2988 Объявляет — bool bHaveHit = false;
2990 Если (bEnablePerPolyCollision)
2994   Записывает в bHaveHit значение UPrimitiveComponent::LineTraceComponent(OutHit, Start, End, Params)
2996 Иначе
2998   Объявляет — float MinTime = UE_MAX_FLT;
2999   Объявляет — FHitResult Hit;
3000   Цикл — for (int32 BodyIdx = 0; BodyIdx < Bodies.Num(); ++BodyIdx)
3002     Если (Bodies[BodyIdx] && Bodies[BodyIdx]->LineTrace(Hit, Start, End, Params.bTraceComplex, Params.bReturnPhysicalMaterial))
3004       Записывает в bHaveHit значение true
3005       Если (MinTime > Hit.Time)
3007         Записывает в MinTime значение Hit.Time
3008         Записывает в OutHit значение Hit
3014 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
3015   Если (World && World->DebugDrawSceneQueries(Params.TraceTag))
3017     Объявляет — TArray<FHitResult> Hits;
3018     Если (bHaveHit)
3020       Вызывает Hits.Add(OutHit)
3022     Вызывает DrawLineTraces(GetWorld(), Start, End, Hits, DebugLineLifetime)
3026 Возвращает bHaveHit
```

<a id="sym-1351053"></a>

## USkeletalMeshComponent::SweepComponent

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3029 · function

```
bool USkeletalMeshComponent::SweepComponent(FHitResult & OutHit,const FVector Start,const FVector End,const FQuat & ShapeWorldRotation,const FCollisionShape & CollisionShape,bool bTraceComplex)
```

AST · строки 3029–3056

```
3031 Объявляет — bool bHaveHit = false;
3033 Если (bEnablePerPolyCollision)
3037   Записывает в bHaveHit значение UPrimitiveComponent::SweepComponent(OutHit, Start, End, ShapeWorldRotation, CollisionShape, bTraceComplex)
3039 Иначе
3041   Объявляет — FHitResult Hit;
3042   Цикл — for (int32 BodyIdx = 0; BodyIdx < Bodies.Num(); ++BodyIdx)
3044     Если (Bodies[BodyIdx] && Bodies[BodyIdx]->Sweep(Hit, Start, End, ShapeWorldRotation, CollisionShape, bTraceComplex))
3046       Если (!bHaveHit || Hit.Time < OutHit.Time)
3048         Записывает в OutHit значение Hit
3050       Записывает в bHaveHit значение true
3055 Возвращает bHaveHit
```

<a id="sym-1351054"></a>

## USkeletalMeshComponent::ComponentOverlapComponentImpl

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3058 · function

```
bool USkeletalMeshComponent::ComponentOverlapComponentImpl(class UPrimitiveComponent * PrimComp,const FVector Pos,const FQuat & Quat,const struct FCollisionQueryParams & Params)
```

AST · строки 3058–3080

```
3061 Если (PrimComp->IsA<USkeletalMeshComponent>())
3063   Вызывает UE_LOGF(LogCollision, Warning, "ComponentOverlapComponent : (%ls) Does not support skeletalmesh with Physics Asset", *PrimComp->GetPathName())
3064   Возвращает false
3068 Если (PrimComp->IsA<UInstancedStaticMeshComponent>())
3070   Вызывает UE_LOGF(LogCollision, Warning, "ComponentOverlapComponent : (%ls) Does not support skeletalmesh with Physics Asset", *PrimComp->GetPathName())
3071   Возвращает false
3074 Если (FBodyInstance* BI = PrimComp->GetBodyInstance())
3076   Возвращает BI->OverlapTestForBodies(Pos, Quat, Bodies)
3079 Возвращает false
```

<a id="sym-1351055"></a>

## USkeletalMeshComponent::OverlapComponent

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3082 · function

```
bool USkeletalMeshComponent::OverlapComponent(const FVector & Pos,const FQuat & Rot,const FCollisionShape & CollisionShape) const
```

AST · строки 3082–3093

```
3084 Перебор — for (FBodyInstance* Body : Bodies)
3086   Если (Body->OverlapTest(Pos, Rot, CollisionShape))
3088     Возвращает true
3092 Возвращает false
```

<a id="sym-1351056"></a>

## USkeletalMeshComponent::ComponentOverlapMultiImpl

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3095 · function

```
bool USkeletalMeshComponent::ComponentOverlapMultiImpl(TArray<struct FOverlapResult> & OutOverlaps,const UWorld * World,const FVector & Pos,const FQuat & Quat,ECollisionChannel TestChannel,const struct FComponentQueryParams & Params,const struct FCollisionObjectQueryParams & ObjectQueryParams) const
```

AST · строки 3095–3121

```
3097 Вызывает OutOverlaps.Reset()
3099 Если (!Bodies.IsValidIndex(RootBodyData.BodyIndex))
3101   Возвращает false
3104 Объявляет — const FTransform WorldToComponent(GetComponentTransform().Inverse());
3105 Объявляет — const FCollisionResponseParams ResponseParams(GetCollisionResponseToChannels());
3107 Объявляет — FComponentQueryParams ParamsWithSelf = Params;
3108 Вызывает ParamsWithSelf.AddIgnoredComponent(this)
3110 Объявляет — bool bHaveBlockingHit = false;
3111 Перебор — for (const FBodyInstance* Body : Bodies)
3113   Вызывает checkSlow(Body)
3114   Если (Body->OverlapMulti(OutOverlaps, World, &WorldToComponent, Pos, Quat, TestChannel, ParamsWithSelf, ResponseParams, ObjectQueryParams))
3116     Записывает в bHaveBlockingHit значение true
3120 Возвращает bHaveBlockingHit
```

<a id="sym-1351057"></a>

## USkeletalMeshComponent::AddClothingBounds

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3123 · function

```
void USkeletalMeshComponent::AddClothingBounds(FBoxSphereBounds & InOutBounds,const FTransform & LocalToWorld) const
```

AST · строки 3123–3130

```
3125 Объявляет — const int32 PredictedLOD = GetPredictedLODLevel();
3126 Перебор — for (const FClothingSimulationInstance& ClothingSimulationInstance : ClothingSimulationInstances)
3128   Записывает в InOutBounds значение InOutBounds + ClothingSimulationInstance.GetBounds(this).TransformBy(LocalToWorld)
```

<a id="sym-1351058"></a>

## USkeletalMeshComponent::RecreateClothingActors

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3132 · function

```
void USkeletalMeshComponent::RecreateClothingActors()
```

AST с фрагментами · строки 3132–3204

```
3134 Вызывает CSV_SCOPED_TIMING_STAT(Animation, ClothInit)
3136 Вызывает ReleaseAllClothingResources()
3138 Объявляет — const USkeletalMesh* const SkelMesh = GetSkeletalMeshAsset();
3139 Если (SkelMesh == nullptr || !IsRegistered())
3141   Завершает вызов без значения
3145 Объявляет — const UWorld* const World = GetWorld();
3146 Фрагмент с неоднозначным синтаксисом — const bool bIsWorldReadyForSimulation =
3147 Ветка препроцессора — #if WITH_EDITORONLY_DATA
3148   Операция — World && (World->bShouldSimulatePhysics || bUpdateClothInEditor) && World->GetPhysicsScene()
3149   Ветка препроцессора — #else
3150     Операция — World && World->bShouldSimulatePhysics && World->GetPhysicsScene()
3153 Если (bIsWorldReadyForSimulation && bAllowClothActors && CVarEnableClothPhysics.GetValueOnGameThread())
3155   Объявляет — const TArray<UClothingAssetBase*>& MeshClothingAssets = SkelMesh->GetMeshClothingAssets();
3156   Если (MeshClothingAssets.Num())
3158     Вызывает UE_LOGF(LogSkeletalMesh, Log, "USkeletalMeshComponent: Recreating Clothing Actors for '%ls' with '%ls'", *GetName(), *SkelMesh->GetName())
3161     Объявляет — TArray<UClothingAssetBase*> ClothingAssetsInUse;
3162     Вызывает SkelMesh->GetClothingAssetsInUse(ClothingAssetsInUse)
3164     Объявляет — TArray<FClothingSimulationInstance::FFactoryAssetGroup, TInlineAllocator<8>> FactoryAssetGroups;
3165     Вызывает FactoryAssetGroups.Reserve(ClothingAssetsInUse.Num())
3167     Цикл — for (int32 ClothingAssetIndex = 0; ClothingAssetIndex < MeshClothingAssets.Num(); ++ClothingAssetIndex)
3169       Объявляет — const UClothingAssetBase* const ClothingAsset = MeshClothingAssets[ClothingAssetIndex];
3170       Если (ClothingAsset && ClothingAsset->IsValid() && ClothingAssetsInUse.Contains(ClothingAsset))
3172         Если (UClothingSimulationFactory* const ClothingAssetFactory = UClothingSimulationFactory::GetClothingSimulationFactory(ClothingAsset))
3174           Объявляет — FClothingSimulationInstance::FFactoryAssetGroup* FactoryAssetGroup = FactoryAssetGroups.FindByPredicate( [&ClothingAssetFactory](const FClothingSimulationInstance::FFactoryAssetGroup& FactoryAssetGroup) { return FactoryAssetGroup.GetClothingSimulationFactory() == ClothingAssetFactory; });
3179           Если (!FactoryAssetGroup)
3181             Записывает в FactoryAssetGroup значение &FactoryAssetGroups.Emplace_GetRef(ClothingAssetFactory, MeshClothingAssets.Num())
3183           Вызывает FactoryAssetGroup->AddClothingAsset(ClothingAsset, ClothingAssetIndex)
3189     Вызывает checkf(!ClothingSimulationInstances.Num(), TEXT("ReleaseAllClothingResources() should have been called to clear all clothing simulation instances before this point."))
3190     Вызывает ClothingSimulationInstances.Reserve(FactoryAssetGroups.Num())
3191     Перебор — for (FClothingSimulationInstance::FFactoryAssetGroup& FactoryAssetGroup : FactoryAssetGroups)
3194       Объявляет — FClothingSimulationInstance& ClothingSimulationInstance = ClothingSimulationInstances.Emplace_GetRef(this, FactoryAssetGroup);
3197     Если (ClothingSimulationInstances.Num())
3200       Вызывает WritebackClothingSimulationData()
```

<a id="sym-1351059"></a>

## USkeletalMeshComponent::RecreateClothingActors::__anonc05e11501902

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3176 · function

```
USkeletalMeshComponent::RecreateClothingActors::__anonc05e11501902(const FClothingSimulationInstance::FFactoryAssetGroup& FactoryAssetGroup)
```

Лямбда AST · строки 3176–3178

```
3175 Захват лямбды — [&ClothingAssetFactory]
3177 Возвращает FactoryAssetGroup.GetClothingSimulationFactory() == ClothingAssetFactory
```

<a id="sym-1351060"></a>

## USkeletalMeshComponent::RemoveAllClothingActors

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3207 · function

```
void USkeletalMeshComponent::RemoveAllClothingActors()
```

AST · строки 3207–3219

```
3209 Если (ClothingSimulationInstances.Num())
3212   Вызывает HandleExistingParallelClothSimulation()
3214   Перебор — for (FClothingSimulationInstance& ClothingSimulationInstance : ClothingSimulationInstances)
3216     Вызывает ClothingSimulationInstance.RemoveAllClothingActors()
```

<a id="sym-1351061"></a>

## USkeletalMeshComponent::ReleaseAllClothingResources

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3221 · function

```
void USkeletalMeshComponent::ReleaseAllClothingResources()
```

AST · строки 3221–3240

```
3223 Если (ClothingSimulationInstances.Num())
3226   Вызывает HandleExistingParallelClothSimulation()
3228   Перебор — for (FClothingSimulationInstance& ClothingSimulationInstance : ClothingSimulationInstances)
3230     Ветка препроцессора — #if WITH_CLOTH_COLLISION_DETECTION
3231       Вызывает ClothingSimulationInstance.ClearExternalCollisions()
3234     Вызывает ClothingSimulationInstance.RemoveAllClothingActors()
3238   Вызывает ClothingSimulationInstances.Reset()
```

<a id="sym-1351062"></a>

## USkeletalMeshComponent::GetWindForCloth_GameThread

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3242 · function

```
void USkeletalMeshComponent::GetWindForCloth_GameThread(FVector & WindDirection,float & WindAdaption) const
```

AST · строки 3242–3266

```
3244 Вызывает check(IsInGameThread())
3246 Записывает в WindDirection значение FVector::ZeroVector
3247 Записывает в WindAdaption значение 2.f
3249 Объявляет — UWorld* World = GetWorld();
3250 Если (World && World->Scene)
3253   Если (IsWindEnabled())
3255     Объявляет — FVector Position = GetComponentTransform().GetTranslation();
3257     Объявляет — float WindSpeed;
3258     Объявляет — float WindMinGust;
3259     Объявляет — float WindMaxGust;
3260     Вызывает World->Scene->GetWindParameters_GameThread(Position, WindDirection, WindSpeed, WindMinGust, WindMaxGust)
3262     Обновляет WindDirection операцией *= с WindSpeed
3263     Записывает в WindAdaption значение FMath::Rand() % 20 * 0.1f
```

<a id="sym-1351063"></a>

## USkeletalMeshComponent::ExtractCollisionsForCloth

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3271 · function

```
void USkeletalMeshComponent::ExtractCollisionsForCloth(USkeletalMeshComponent * SourceComponent,UPhysicsAsset * PhysicsAsset,USkeletalMeshComponent * DestClothComponent,FClothCollisionData & OutCollisions,FClothCollisionSource & ClothCollisionSource)
```

AST · строки 3271–3283

```
3278 Если (ensure(ClothCollisionSource.SourceComponent.Get() == SourceComponent && ClothCollisionSource.SourcePhysicsAsset.Get() == PhysicsAsset))
3281   Вызывает ClothCollisionSource.ExtractCollisions(DestClothComponent, OutCollisions)
```

<a id="sym-1351064"></a>

## USkeletalMeshComponent::CopyClothCollisionSources

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3286 · function

```
void USkeletalMeshComponent::CopyClothCollisionSources()
```

AST · строки 3286–3299

```
3288 Объявляет — FClothCollisionData ExternalCollisions;
3290 Перебор — for (FClothCollisionSource& ClothCollisionSource : ClothCollisionSources)
3292   Вызывает ClothCollisionSource.ExtractCollisions(this, ExternalCollisions)
3295 Перебор — for (FClothingSimulationInstance& ClothingSimulationInstance : ClothingSimulationInstances)
3297   Вызывает ClothingSimulationInstance.AddExternalCollisions(ExternalCollisions)
```

<a id="sym-1351065"></a>

## USkeletalMeshComponent::ProcessClothCollisionWithEnvironment

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3301 · function

```
void USkeletalMeshComponent::ProcessClothCollisionWithEnvironment()
```

AST · строки 3301–3316

```
3304 Если (!GetWorld()->IsGameWorld() || !ClothingSimulationInstances.Num())
3306   Завершает вызов без значения
3309 Объявляет — FClothCollisionData NewCollisionData;
3310 Вызывает FEnvironmentalCollisions::AppendCollisionDataFromEnvironment(this, NewCollisionData)
3312 Перебор — for (FClothingSimulationInstance& ClothingSimulationInstance : ClothingSimulationInstances)
3314   Вызывает ClothingSimulationInstance.AddExternalCollisions(NewCollisionData)
```

<a id="sym-1351066"></a>

## USkeletalMeshComponent::AddClothCollisionSource

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3320 · function

```
void USkeletalMeshComponent::AddClothCollisionSource(USkeletalMeshComponent * InSourceComponent,UPhysicsAsset * InSourcePhysicsAsset)
```

AST · строки 3320–3346

```
3322 Ветка препроцессора — #if WITH_CLOTH_COLLISION_DETECTION
3323   Если (InSourceComponent && InSourcePhysicsAsset)
3325     Объявляет — FClothCollisionSource* FoundCollisionSource = ClothCollisionSources.FindByPredicate( [InSourceComponent, InSourcePhysicsAsset](const FClothCollisionSource& InCollisionSource) { return InCollisionSource.SourceComponent.Get() == InSourceComponent && InCollisionSource.SourcePhysicsAsset.Get() == InSourcePhysicsAsset; } );
3332     Если (FoundCollisionSource == nullptr)
3335       Объявляет — const FOnBoneTransformsFinalizedMultiCast::FDelegate OnBoneTransformsFinalizedDelegate = FOnBoneTransformsFinalizedMultiCast::FDelegate::CreateUObject(this, &USkeletalMeshComponent::UpdateClothTransform);
3339       Вызывает ClothCollisionSources.Emplace(InSourceComponent, InSourcePhysicsAsset, OnBoneTransformsFinalizedDelegate)
3342       Вызывает ClothTickFunction.AddPrerequisite(InSourceComponent, InSourceComponent->PrimaryComponentTick)
```

<a id="sym-1351067"></a>

## USkeletalMeshComponent::AddClothCollisionSource::__anonc05e11501a02

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3327 · function

```
USkeletalMeshComponent::AddClothCollisionSource::__anonc05e11501a02(const FClothCollisionSource& InCollisionSource)
```

Лямбда AST · строки 3327–3329

```
3326 Захват лямбды — [InSourceComponent, InSourcePhysicsAsset]
3328 Возвращает InCollisionSource.SourceComponent.Get() == InSourceComponent && InCollisionSource.SourcePhysicsAsset.Get() == InSourcePhysicsAsset
```

<a id="sym-1351068"></a>

## USkeletalMeshComponent::RemoveClothCollisionSources

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3348 · function

```
void USkeletalMeshComponent::RemoveClothCollisionSources(USkeletalMeshComponent * InSourceComponent)
```

AST · строки 3348–3366

```
3350 Ветка препроцессора — #if WITH_CLOTH_COLLISION_DETECTION
3351   Если (InSourceComponent)
3353     Объявляет — const int32 NumRemoved = ClothCollisionSources.RemoveAll([InSourceComponent](const FClothCollisionSource& InCollisionSource) { return !InCollisionSource.SourceComponent.IsValid() || InCollisionSource.SourceComponent.Get() == InSourceComponent; });
3358     Если (NumRemoved)
3361       Вызывает ClothTickFunction.RemovePrerequisite(InSourceComponent, InSourceComponent->PrimaryComponentTick)
3362       Вызывает UpdateClothTransform()
```

<a id="sym-1351069"></a>

## USkeletalMeshComponent::RemoveClothCollisionSources::__anonc05e11501b02

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3354 · function

```
USkeletalMeshComponent::RemoveClothCollisionSources::__anonc05e11501b02(const FClothCollisionSource& InCollisionSource)
```

Лямбда AST · строки 3354–3356

```
3353 Захват лямбды — [InSourceComponent]
3355 Возвращает !InCollisionSource.SourceComponent.IsValid() || InCollisionSource.SourceComponent.Get() == InSourceComponent
```

<a id="sym-1351070"></a>

## USkeletalMeshComponent::RemoveClothCollisionSource

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3368 · function

```
void USkeletalMeshComponent::RemoveClothCollisionSource(USkeletalMeshComponent * InSourceComponent,UPhysicsAsset * InSourcePhysicsAsset)
```

AST · строки 3368–3398

```
3370 Ветка препроцессора — #if WITH_CLOTH_COLLISION_DETECTION
3371   Если (InSourceComponent && InSourcePhysicsAsset)
3373     Объявляет — const int32 NumRemoved = ClothCollisionSources.RemoveAll([InSourceComponent, InSourcePhysicsAsset](const FClothCollisionSource& InCollisionSource) { return !InCollisionSource.SourceComponent.IsValid() || (InCollisionSource.SourceComponent.Get() == InSourceComponent && InCollisionSource.SourcePhysicsAsset.Get() == InSourcePhysicsAsset); });
3378     Если (NumRemoved)
3381       Объявляет — bool bRemovePrerequisite = true;
3382       Перебор — for (const FClothCollisionSource& ClothCollisionSource : ClothCollisionSources)
3384         Если (ClothCollisionSource.SourceComponent.Get() == InSourceComponent)
3386           Записывает в bRemovePrerequisite значение false
3387           Выходит из ближайшего цикла или switch — break;
3390       Если (bRemovePrerequisite)
3392         Вызывает ClothTickFunction.RemovePrerequisite(InSourceComponent, InSourceComponent->PrimaryComponentTick)
3394       Вызывает UpdateClothTransform()
```

<a id="sym-1351071"></a>

## USkeletalMeshComponent::RemoveClothCollisionSource::__anonc05e11501c02

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3374 · function

```
USkeletalMeshComponent::RemoveClothCollisionSource::__anonc05e11501c02(const FClothCollisionSource& InCollisionSource)
```

Лямбда AST · строки 3374–3376

```
3373 Захват лямбды — [InSourceComponent, InSourcePhysicsAsset]
3375 Возвращает !InCollisionSource.SourceComponent.IsValid() || (InCollisionSource.SourceComponent.Get() == InSourceComponent && InCollisionSource.SourcePhysicsAsset.Get() == InSourcePhysicsAsset)
```

<a id="sym-1351072"></a>

## USkeletalMeshComponent::ResetClothCollisionSources

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3400 · function

```
void USkeletalMeshComponent::ResetClothCollisionSources()
```

AST · строки 3400–3417

```
3402 Ветка препроцессора — #if WITH_CLOTH_COLLISION_DETECTION
3403   Если (ClothCollisionSources.Num())
3406     Перебор — for (const FClothCollisionSource& ClothCollisionSource : ClothCollisionSources)
3408       Если (ClothCollisionSource.SourceComponent.IsValid())
3410         Вызывает ClothTickFunction.RemovePrerequisite(ClothCollisionSource.SourceComponent.Get(), ClothCollisionSource.SourceComponent.Get()->PrimaryComponentTick)
3413     Вызывает ClothCollisionSources.Reset()
3414     Вызывает UpdateClothTransform()
```

<a id="sym-1351073"></a>

## USkeletalMeshComponent::EndPhysicsTickComponent

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3419 · function

```
void USkeletalMeshComponent::EndPhysicsTickComponent(FSkeletalMeshComponentEndPhysicsTickFunction & ThisTickFunction)
```

AST · строки 3419–3459

```
3428 Если (!bEnablePhysicsOnDedicatedServer && IsRunningDedicatedServer())
3430   Вызывает FinalizeBoneTransform()
3431   Завершает вызов без значения
3434 Если (IsRegistered() && IsSimulatingPhysics() && RigidBodyIsAwake())
3436   Если (bNotifySyncComponentToRBPhysics)
3438     Вызывает OnSyncComponentToRBPhysics()
3441   Вызывает SyncComponentToRBPhysics()
3452 Если (ShouldBlendPhysicsBones())
3454   Если (IsRegistered())
3456     Вызывает BlendInPhysicsInternal(ThisTickFunction)
```

<a id="sym-1351074"></a>

## USkeletalMeshComponent::UpdateClothTransformImp

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3461 · function

```
void USkeletalMeshComponent::UpdateClothTransformImp()
```

AST · строки 3461–3498

```
3463 Ветка препроцессора — #if WITH_CLOTH_COLLISION_DETECTION
3464   Если (ClothingSimulationInstances.Num())
3466     Перебор — for (FClothingSimulationInstance& ClothingSimulationInstance : ClothingSimulationInstances)
3469       Вызывает ClothingSimulationInstance.ClearExternalCollisions()
3472     Если (ClothCollisionSources.Num() > 0)
3474       Вызывает CopyClothCollisionSources()
3477     Если (bCollideWithEnvironment)
3479       Вызывает ProcessClothCollisionWithEnvironment()
3484 Ветка препроцессора — #if !(UE_BUILD_SHIPPING)
3485   Объявляет — FTransform ComponentTransform = GetComponentTransform();
3486   Если (ComponentTransform.GetRotation().ContainsNaN())
3488     Вызывает logOrEnsureNanError(TEXT("SkeletalMeshComponent::UpdateClothTransform found NaN in GetComponentTransform().GetRotation()"))
3489     Вызывает ComponentTransform.SetRotation(FQuat(0.0f, 0.0f, 0.0f, 1.0f))
3490     Вызывает SetComponentToWorld(ComponentTransform)
3492   Если (ComponentTransform.ContainsNaN())
3494     Вызывает logOrEnsureNanError(TEXT("SkeletalMeshComponent::UpdateClothTransform still found NaN in GetComponentTransform() (wasn't the rotation)"))
3495     Вызывает SetComponentToWorld(FTransform::Identity)
```

<a id="sym-1351075"></a>

## USkeletalMeshComponent::UpdateClothTransform

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3500 · function

```
void USkeletalMeshComponent::UpdateClothTransform(ETeleportType TeleportType)
```

AST · строки 3500–3505

```
3503 Записывает в bPendingClothTransformUpdate значение true
3504 Записывает в PendingTeleportType значение ((TeleportType > PendingTeleportType) ? TeleportType : PendingTeleportType)
```

<a id="sym-1351076"></a>

## USkeletalMeshComponent::UpdateRigidBodyScaling

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3507 · function

```
void USkeletalMeshComponent::UpdateRigidBodyScaling(ETeleportType TeleportType)
```

AST · строки 3507–3593

```
3509 Если (bEnablePerPolyCollision)
3511   Завершает вызов без значения
3514 Объявляет — const FVector3f SceneRelativeScale = FVector3f(GetRelativeScale3D());
3517 Если (!SceneRelativeScale.IsUniform())
3519   Завершает вызов без значения
3523 Если ((PrevRootRigidBodyScale - SceneRelativeScale).IsNearlyZero())
3525   Завершает вызов без значения
3533 Объявляет — const bool bGoingToZero = SceneRelativeScale.IsNearlyZero() && !PrevRootRigidBodyScale.IsNearlyZero();
3534 Объявляет — const bool bComingFromZero = PrevRootRigidBodyScale.IsNearlyZero() && !SceneRelativeScale.IsNearlyZero();
3536 Если (bGoingToZero)
3541   Вызывает SetAllBodiesSimulatePhysics(false)
3544 Иначе
3544   Если (bComingFromZero)
3549     Вызывает RecreatePhysicsState()
3551   Иначе
3554     Объявляет — const FVector RelativeScale3DLocal = FVector(SceneRelativeScale / PrevRootRigidBodyScale);
3558     Если (RelativeScale3DLocal.ContainsNaN())
3560       Завершает вызов без значения
3563     Перебор — for (FBodyInstance* BI : Bodies)
3565       Если (BI && BI->IsValidBodyInstance())
3569         Если (BI->UpdateBodyScale(RelativeScale3DLocal * BI->Scale3D, true))
3572           Вызывает BI->SetBodyTransform(GetBoneTransform(BI->InstanceBoneIndex), TeleportType, true)
3578     Цикл — for (int32 i = 0; i < Constraints.Num(); i++)
3580       Вызывает check(Constraints[i])
3581       Если (Chaos::FJointConstraint* JointConstraint = static_cast<Chaos::FJointConstraint*>(Constraints[i]->ConstraintHandle.Constraint))
3583         Объявляет — Chaos::FTransformPair JointTransforms = JointConstraint->GetJointTransforms();
3584         Вызывает JointTransforms[0].SetTranslation(JointTransforms[0].GetTranslation() * RelativeScale3DLocal)
3585         Вызывает JointTransforms[1].SetTranslation(JointTransforms[1].GetTranslation() * RelativeScale3DLocal)
3587         Вызывает JointConstraint->SetJointTransforms(JointTransforms)
3592 Записывает в PrevRootRigidBodyScale значение SceneRelativeScale
```

<a id="sym-1351077"></a>

## USkeletalMeshComponent::CheckClothTeleport

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3595 · function

```
void USkeletalMeshComponent::CheckClothTeleport()
```

AST · строки 3595–3603

```
3598 Объявляет — FMatrix CurRootBoneMat = GetBoneMatrix(0);
3600 Записывает в ClothTeleportMode значение UE::ClothingSimulation::TeleportHelpers::CalculateClothingTeleport(ClothTeleportMode, CurRootBoneMat, PrevRootBoneMatrix, bResetAfterTeleport, ClothTeleportDistThresholdSquared, ClothTeleportCosineThresholdInRad)
3602 Записывает в PrevRootBoneMatrix значение CurRootBoneMat
```

<a id="sym-1351078"></a>

## FParallelClothTask::FParallelClothTask

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3619 · function

```
FParallelClothTask::FParallelClothTask(USkeletalMeshComponent & InSkeletalMeshComponent,float InDeltaTime)
```

AST · строки 3619–3623

```
3620 Инициализирует — : SkeletalMeshComponent(InSkeletalMeshComponent) , DeltaTime(InDeltaTime)
3622 Пустое тело функции.
```

<a id="sym-1351079"></a>

## FParallelClothTask::GetStatId

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3625 · function

```
TStatId FParallelClothTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FParallelClothTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 3625–3628

```
3627 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FParallelClothTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-1351080"></a>

## FParallelClothTask::GetDesiredThread

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3629 · function

```
ENamedThreads::Type FParallelClothTask::GetDesiredThread()
```

AST · строки 3629–3636

```
3631 Если (CVarEnableClothPhysicsUseTaskThread.GetValueOnAnyThread() != 0)
3633   Возвращает CPrio_FParallelClothTask.Get()
3635 Возвращает ENamedThreads::GameThread
```

<a id="sym-1351081"></a>

## FParallelClothTask::GetSubsequentsMode

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3637 · function

```
ESubsequentsMode::Type FParallelClothTask::GetSubsequentsMode()
```

AST · строки 3637–3640

```
3639 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1351082"></a>

## FParallelClothTask::DoTask

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3642 · function

```
void FParallelClothTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 3642–3652

```
3644 Объявляет — FScopeCycleCounterUObject ContextScope(SkeletalMeshComponent.GetSkeletalMeshAsset());
3645 Вызывает SCOPE_CYCLE_COUNTER(STAT_ClothTotalTime)
3646 Вызывает CSV_SCOPED_TIMING_STAT(Animation, Cloth)
3648 Перебор — for (FClothingSimulationInstance& ClothingSimulationInstance : SkeletalMeshComponent.ClothingSimulationInstances)
3650   Вызывает ClothingSimulationInstance.Simulate()
```

<a id="sym-1351083"></a>

## FParallelClothCompletionTask::FParallelClothCompletionTask

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3663 · function

```
FParallelClothCompletionTask::FParallelClothCompletionTask(TWeakObjectPtr<USkeletalMeshComponent> InSkeletalMeshComponent)
```

AST · строки 3663–3665

```
3664 Инициализирует — : SkeletalMeshComponent(InSkeletalMeshComponent)
3665 Пустое тело функции.
```

<a id="sym-1351084"></a>

## FParallelClothCompletionTask::GetStatId

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3667 · function

```
TStatId FParallelClothCompletionTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FParallelClothCompletionTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 3667–3670

```
3669 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FParallelClothCompletionTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-1351085"></a>

## FParallelClothCompletionTask::GetDesiredThread

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3672 · function

```
ENamedThreads::Type FParallelClothCompletionTask::GetDesiredThread()
```

AST · строки 3672–3675

```
3674 Возвращает ENamedThreads::GameThread
```

<a id="sym-1351086"></a>

## FParallelClothCompletionTask::GetSubsequentsMode

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3677 · function

```
ESubsequentsMode::Type FParallelClothCompletionTask::GetSubsequentsMode()
```

AST · строки 3677–3680

```
3679 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1351087"></a>

## FParallelClothCompletionTask::DoTask

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3682 · function

```
void FParallelClothCompletionTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST с фрагментами · строки 3682–3690

```
3684 Вызывает SCOPE_CYCLE_COUNTER(STAT_ClothWriteback)
3686 Если (USkeletalMeshComponent* MeshComp = SkeletalMeshComponent.Get())
3688   Вызывает MeshComp->CompleteParallelClothSimulation()
```

<a id="sym-1351088"></a>

## USkeletalMeshComponent::RequiresPreEndOfFrameSync

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3693 · function

```
bool USkeletalMeshComponent::RequiresPreEndOfFrameSync() const
```

AST · строки 3693–3703

```
3695 Если (!ShouldUseClothEndTickWait() && ClothingSimulationInstances.Num() && CVarEnableClothPhysics.GetValueOnGameThread() && !ShouldWaitForClothInTickFunction())
3700   Возвращает true
3702 Возвращает Super::RequiresPreEndOfFrameSync()
```

<a id="sym-1351089"></a>

## USkeletalMeshComponent::OnPreEndOfFrameSync

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3705 · function

```
void USkeletalMeshComponent::OnPreEndOfFrameSync()
```

AST · строки 3705–3713

```
3707 Вызывает Super::OnPreEndOfFrameSync()
3709 Если (!ShouldUseClothEndTickWait())
3711   Вызывает HandleExistingParallelClothSimulation()
```

<a id="sym-1351090"></a>

## USkeletalMeshComponent::ShouldWaitForClothInTickFunction

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3715 · function

```
bool USkeletalMeshComponent::ShouldWaitForClothInTickFunction() const
```

AST · строки 3715–3718

```
3717 Возвращает bWaitForParallelClothTask || (CVarClothPhysicsTickWaitForParallelClothTask.GetValueOnAnyThread() != 0)
```

<a id="sym-1351091"></a>

## USkeletalMeshComponent::ShouldUseClothEndTickWait

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3720 · function

```
bool USkeletalMeshComponent::ShouldUseClothEndTickWait() const
```

AST · строки 3720–3723

```
3722 Возвращает CVarClothPhysicsUseEndTickWait.GetValueOnAnyThread() != 0
```

<a id="sym-1351092"></a>

## USkeletalMeshComponent::GetCurrentClothingData_GameThread

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3725 · function

```
const TMap<int32,FClothSimulData> & USkeletalMeshComponent::GetCurrentClothingData_GameThread() const
```

Границы Ctags · строки 3725–3741

```
3728 Если (!ShouldWaitForClothInTickFunction())
3731   Вызывает UE_LOGF(LogSkeletalMesh, Warning, "Use of USkeletalMeshComponent::GetCurrentClothingData_GameThread requires that property bWaitForParallelClothTask be set to true")
3734   Записывает в const_cast<USkeletalMeshComponent*>(this)->bWaitForParallelClothTask значение true
3737   Возвращает SEmptyClothSimulationData
3740 Возвращает ClothingSimulationInstances.Num() ? CurrentSimulationData : SEmptyClothSimulationData
```

<a id="sym-1351093"></a>

## USkeletalMeshComponent::GetCurrentClothingData_AnyThread

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3743 · function

```
const TMap<int32,FClothSimulData> & USkeletalMeshComponent::GetCurrentClothingData_AnyThread() const
```

Границы Ctags · строки 3743–3755

```
3749 Если (ClothingSimulationInstances.Num() && (!IsValidRef(ParallelClothTask) || ParallelClothTask->IsComplete()))
3751   Возвращает CurrentSimulationData
3754 Возвращает SEmptyClothSimulationData
```

<a id="sym-1351094"></a>

## USkeletalMeshComponent::UpdateClothStateAndSimulate

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3757 · function

```
void USkeletalMeshComponent::UpdateClothStateAndSimulate(float DeltaTime,FTickFunction & ThisTickFunction)
```

AST · строки 3757–3789

```
3759 Вызывает check(IsInGameThread())
3762 Если (CVarEnableClothPhysics.GetValueOnGameThread() == 0 || !ClothingSimulationInstances.Num() || bDisableClothSimulation)
3764   Завершает вызов без значения
3770 Если (DeltaTime == 0.0f)
3772   Завершает вызов без значения
3776 Вызывает HandleExistingParallelClothSimulation()
3778 Вызывает UpdateClothSimulationContext(DeltaTime)
3780 Записывает в ParallelClothTask значение TGraphTask<FParallelClothTask>::CreateTask(nullptr, ENamedThreads::GameThread).ConstructAndDispatchWhenReady(*this, DeltaTime)
3782 Если (ShouldWaitForClothInTickFunction())
3784   Объявляет — FGraphEventArray Prerequisites;
3785   Вызывает Prerequisites.Add(ParallelClothTask)
3786   Объявляет — FGraphEventRef ClothCompletionEvent = TGraphTask<FParallelClothCompletionTask>::CreateTask(&Prerequisites, ENamedThreads::GameThread).ConstructAndDispatchWhenReady(this);
3787   Вызывает ThisTickFunction.GetCompletionHandle()->DontCompleteUntil(ClothCompletionEvent)
```

<a id="sym-1351095"></a>

## USkeletalMeshComponent::GetClothSimulatedPosition_GameThread

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3794 · function

```
bool USkeletalMeshComponent::GetClothSimulatedPosition_GameThread(const FGuid & AssetGuid,int32 VertexIndex,FVector & OutSimulPos) const
```

AST · строки 3794–3818

```
3796 Если (!GetSkeletalMeshAsset())
3799   Возвращает false
3802 Объявляет — bool bSucceed = false;
3804 Объявляет — int32 AssetIndex = GetSkeletalMeshAsset()->GetClothingAssetIndex(AssetGuid);
3806 Если (AssetIndex != INDEX_NONE)
3808   Объявляет — const FClothSimulData* ActorData = GetCurrentClothingData_GameThread().Find(AssetIndex);
3810   Если (ActorData && ActorData->Positions.IsValidIndex(VertexIndex))
3812     Записывает в OutSimulPos значение (FVector)ActorData->Positions[VertexIndex]
3814     Записывает в bSucceed значение true
3817 Возвращает bSucceed
```

<a id="sym-1351096"></a>

## USkeletalMeshComponent::TickClothing

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3820 · function

```
void USkeletalMeshComponent::TickClothing(float DeltaTime,FTickFunction & ThisTickFunction)
```

AST · строки 3820–3847

```
3822 Объявляет — bool bIsCompiling = false;
3823 Ветка препроцессора — #if WITH_EDITOR
3824   Записывает в bIsCompiling значение (GetSkeletalMeshAsset() && GetSkeletalMeshAsset()->IsCompiling())
3826 Если (GetSkeletalMeshAsset() == nullptr || !ClothingSimulationInstances.Num() || CVarEnableClothPhysics.GetValueOnGameThread() == 0 || bIsCompiling)
3828   Завершает вызов без значения
3832 Объявляет — static const bool bClothPhysicsTickWithMontages = (CVarClothPhysicsTickWithMontages.GetValueOnAnyThread() != 0);
3833 Объявляет — const bool bShouldTick = bClothPhysicsTickWithMontages ? ((VisibilityBasedAnimTickOption < EVisibilityBasedAnimTickOption::OnlyTickPoseWhenRendered) || bRecentlyRendered) : // Legacy ticking behavior that ticked with montages (VisibilityBasedAnimTickOption == EVisibilityBasedAnimTickOption::AlwaysTickPoseAndRefreshBones || VisibilityBasedAnimTickOption == EVisibilityBasedAnimTickOption::AlwaysTickPose || bRecentlyRendered);
3839 Если (bShouldTick)
3841   Вызывает UpdateClothStateAndSimulate(DeltaTime, ThisTickFunction)
3843 Иначе
3845   Вызывает ForceClothNextUpdateTeleportAndReset()
```

<a id="sym-1351097"></a>

## USkeletalMeshComponent::GetUpdateClothSimulationData_AnyThread

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3849 · function

```
void USkeletalMeshComponent::GetUpdateClothSimulationData_AnyThread(TMap<int32,FClothSimulData> & OutClothSimulData,FMatrix & OutLocalToWorld,float & OutClothBlendWeight) const
```

AST · строки 3849–3874

```
3851 Записывает в OutLocalToWorld значение GetComponentToWorld().ToMatrixWithScale()
3853 Объявляет — const USkeletalMeshComponent* const LeaderPoseSkeletalMeshComponent = Cast<USkeletalMeshComponent>(LeaderPoseComponent.Get());
3854 Если (LeaderPoseSkeletalMeshComponent && bBindClothToLeaderComponent)
3856   Записывает в OutClothBlendWeight значение ClothBlendWeight
3857   Записывает в OutClothSimulData значение LeaderPoseSkeletalMeshComponent->GetCurrentClothingData_AnyThread()
3859 Иначе
3859   Если (!bDisableClothSimulation && !bBindClothToLeaderComponent)
3861     Записывает в OutClothBlendWeight значение ClothBlendWeight
3862     Записывает в OutClothSimulData значение GetCurrentClothingData_AnyThread()
3864   Иначе
3866     Вызывает OutClothSimulData.Reset()
3870 Если (!OutClothSimulData.Num())
3872   Записывает в OutClothBlendWeight значение 0.0f
```

<a id="sym-1351098"></a>

## USkeletalMeshComponent::WaitForExistingParallelClothSimulation_GameThread

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3876 · function

```
void USkeletalMeshComponent::WaitForExistingParallelClothSimulation_GameThread()
```

AST · строки 3876–3881

```
3879 Вызывает check(IsInGameThread())
3880 Вызывает HandleExistingParallelClothSimulation()
```

<a id="sym-1351099"></a>

## USkeletalMeshComponent::DebugDrawClothing

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3883 · function

```
void USkeletalMeshComponent::DebugDrawClothing(FPrimitiveDrawInterface * PDI)
```

AST · строки 3883–3902

```
3885 Ветка препроцессора — #if WITH_EDITOR && ENABLE_DRAW_DEBUG
3887   Если (ClothingSimulationInstances.Num())
3889     Объявляет — FClothingSystemEditorInterfaceModule& ClothingEditorModule = FModuleManager::LoadModuleChecked<FClothingSystemEditorInterfaceModule>(TEXT("ClothingSystemEditorInterface"));
3891     Перебор — for (const FClothingSimulationInstance& ClothingSimulationInstance : ClothingSimulationInstances)
3893       Объявляет — const FName ClothingSimulationFactoryName = ClothingSimulationInstance.GetClothingSimulationFactory()->GetClass()->GetFName();
3894       Если (ISimulationEditorExtender* const Extender = ClothingEditorModule.GetSimulationEditorExtender(ClothingSimulationFactoryName))
3896         Вызывает Extender->DebugDrawSimulation(ClothingSimulationInstance.GetClothingSimulation(), this, PDI)
```

<a id="sym-1351100"></a>

## USkeletalMeshComponent::DebugDrawClothingTexts

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3904 · function

```
void USkeletalMeshComponent::DebugDrawClothingTexts(FCanvas * Canvas,const FSceneView * SceneView)
```

AST · строки 3904–3923

```
3906 Ветка препроцессора — #if WITH_EDITOR && ENABLE_DRAW_DEBUG
3908   Если (ClothingSimulationInstances.Num())
3910     Объявляет — FClothingSystemEditorInterfaceModule& ClothingEditorModule = FModuleManager::LoadModuleChecked<FClothingSystemEditorInterfaceModule>(TEXT("ClothingSystemEditorInterface"));
3912     Перебор — for (const FClothingSimulationInstance& ClothingSimulationInstance : ClothingSimulationInstances)
3914       Объявляет — const FName ClothingSimulationFactoryName = ClothingSimulationInstance.GetClothingSimulationFactory()->GetClass()->GetFName();
3915       Если (ISimulationEditorExtender* const Extender = ClothingEditorModule.GetSimulationEditorExtender(ClothingSimulationFactoryName))
3917         Вызывает Extender->DebugDrawSimulationTexts(ClothingSimulationInstance.GetClothingSimulation(), this, Canvas, SceneView)
```

<a id="sym-1351101"></a>

## USkeletalMeshComponent::SetAllMassScale

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3925 · function

```
void USkeletalMeshComponent::SetAllMassScale(float InMassScale)
```

AST · строки 3925–3935

```
3928 Перебор — for(FBodyInstance* BI : Bodies)
3930   Если (BI->IsValidBodyInstance())
3932     Вызывает BI->SetMassScale(InMassScale)
```

<a id="sym-1351102"></a>

## USkeletalMeshComponent::GetMass

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3938 · function

```
float USkeletalMeshComponent::GetMass() const
```

AST · строки 3938–3951

```
3940 Объявляет — float Mass = 0.0f;
3941 Цикл — for (int32 i=0; i < Bodies.Num(); ++i)
3943   Объявляет — FBodyInstance* BI = Bodies[i];
3945   Если (BI->IsValidBodyInstance())
3947     Обновляет Mass операцией += с BI->GetBodyMass()
3950 Возвращает Mass
```

<a id="sym-1351103"></a>

## USkeletalMeshComponent::GetBoneMass

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3953 · function

```
float USkeletalMeshComponent::GetBoneMass(FName BoneName,bool bScaleMass) const
```

AST · строки 3953–3966

```
3955 Если (FBodyInstance* BI = GetBodyInstance(BoneName))
3957   Объявляет — float Scale = 1.0f;
3958   Если (bScaleMass)
3960     Записывает в Scale значение BI->MassScale
3962   Возвращает Scale*BI->GetBodyMass()
3965 Возвращает 0.0f
```

<a id="sym-1351104"></a>

## USkeletalMeshComponent::GetSkeletalCenterOfMass

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3968 · function

```
FVector USkeletalMeshComponent::GetSkeletalCenterOfMass() const
```

AST · строки 3968–3984

```
3970 Объявляет — FVector Location = FVector::ZeroVector;
3971 Объявляет — float Mass = 0.0f;
3972 Цикл — for (int32 i = 0; i < Bodies.Num(); i++)
3974   Объявляет — FBodyInstance* BI = Bodies[i];
3975   Если (BI->IsValidBodyInstance())
3977     Объявляет — float BodyMass = BI->MassScale*BI->GetBodyMass();
3978     Обновляет Location операцией += с BodyMass*BI->GetCOMPosition()
3979     Обновляет Mass операцией += с BodyMass
3983 Возвращает Location / Mass
```

<a id="sym-1351105"></a>

## USkeletalMeshComponent::SetAllUseCCD

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3986 · function

```
void USkeletalMeshComponent::SetAllUseCCD(bool InUseCCD)
```

AST · строки 3986–3996

```
3989 Перебор — for (FBodyInstance* BI : Bodies)
3991   Если (BI->IsValidBodyInstance())
3993     Вызывает BI->SetUseCCD(InUseCCD)
```

<a id="sym-1351106"></a>

## USkeletalMeshComponent::GetClothMaxDistanceScale

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 3999 · function

```
float USkeletalMeshComponent::GetClothMaxDistanceScale() const
```

AST · строки 3999–4002

```
4001 Возвращает ClothMaxDistanceScale
```

<a id="sym-1351107"></a>

## USkeletalMeshComponent::SetClothMaxDistanceScale

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 4004 · function

```
void USkeletalMeshComponent::SetClothMaxDistanceScale(float Scale)
```

Выполняет присваивание ClothMaxDistanceScale из Scale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4004–4007

```
4006 Записывает в ClothMaxDistanceScale значение Scale
```

<a id="sym-1351108"></a>

## USkeletalMeshComponent::ResetClothTeleportMode

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 4009 · function

```
void USkeletalMeshComponent::ResetClothTeleportMode()
```

Выполняет присваивание ClothTeleportMode из EClothingTeleportMode::None. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4009–4012

```
4011 Записывает в ClothTeleportMode значение EClothingTeleportMode::None
```

<a id="sym-1351109"></a>

## USkeletalMeshComponent::ForceClothNextUpdateTeleport

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 4014 · function

```
void USkeletalMeshComponent::ForceClothNextUpdateTeleport()
```

Выполняет присваивание ClothTeleportMode из EClothingTeleportMode::Teleport. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4014–4017

```
4016 Записывает в ClothTeleportMode значение EClothingTeleportMode::Teleport
```

<a id="sym-1351110"></a>

## USkeletalMeshComponent::ForceClothNextUpdateTeleportAndReset

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 4019 · function

```
void USkeletalMeshComponent::ForceClothNextUpdateTeleportAndReset()
```

Выполняет присваивание ClothTeleportMode из EClothingTeleportMode::TeleportAndReset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4019–4022

```
4021 Записывает в ClothTeleportMode значение EClothingTeleportMode::TeleportAndReset
```

<a id="sym-1351111"></a>

## USkeletalMeshComponent::GetComponentTransformFromBodyInstance

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 4024 · function

```
FTransform USkeletalMeshComponent::GetComponentTransformFromBodyInstance(FBodyInstance * UseBI)
```

AST · строки 4024–4036

```
4026 Если (PhysicsTransformUpdateMode == EPhysicsTransformUpdateMode::SimulationUpatesComponentTransform)
4029   Объявляет — const FTransform& BodyTransform = UseBI->GetUnrealWorldTransform();
4030   Возвращает RootBodyData.TransformToRoot * BodyTransform
4032 Иначе
4034   Возвращает GetComponentTransform()
```

<a id="sym-1351112"></a>

## USkeletalMeshComponent::GetPhysicsObjectById

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 4039 · function

```
Chaos::FPhysicsObject * USkeletalMeshComponent::GetPhysicsObjectById(Chaos::FPhysicsObjectId Id) const
```

AST · строки 4039–4046

```
4041 Если (!Bodies.IsValidIndex(Id) || !Bodies[Id] || !Bodies[Id]->GetPhysicsActor())
4043   Возвращает nullptr
4045 Возвращает Bodies[Id]->GetPhysicsActor()->GetPhysicsObject()
```

<a id="sym-1351113"></a>

## USkeletalMeshComponent::GetPhysicsObjectByName

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 4048 · function

```
Chaos::FPhysicsObject * USkeletalMeshComponent::GetPhysicsObjectByName(const FName & Name) const
```

AST · строки 4048–4057

```
4050 Объявляет — FBodyInstance* Body = GetBodyInstance(Name);
4051 Если (!Body || !Body->GetPhysicsActor())
4053   Возвращает nullptr
4056 Возвращает Body->GetPhysicsActor()->GetPhysicsObject()
```

<a id="sym-1351114"></a>

## USkeletalMeshComponent::GetAllPhysicsObjects

Source/Runtime/Engine/Private/SkeletalMeshComponentPhysics.cpp, строка 4059 · function

```
TArray<Chaos::FPhysicsObject * > USkeletalMeshComponent::GetAllPhysicsObjects() const
```

AST · строки 4059–4068

```
4061 Объявляет — TArray<Chaos::FPhysicsObject*> Objects;
4062 Вызывает Objects.Reserve(Bodies.Num())
4063 Цикл — for (int32 Index = 0; Index < Bodies.Num(); ++Index)
4065   Вызывает Objects.Add(GetPhysicsObjectById(Index))
4067 Возвращает Objects
```

<a id="sym-1351115"></a>

## FSkeletalMeshDeformerHelpers::GetBoneBufferForReading

Source/Runtime/Engine/Private/SkeletalMeshDeformerHelpers.cpp, строка 14 · function

```
FRHIShaderResourceView * FSkeletalMeshDeformerHelpers::GetBoneBufferForReading(FSkeletalMeshObject const * InMeshObject,int32 InLodIndex,int32 InSectionIndex,bool bInPreviousFrame)
```

AST · строки 14–34

```
20 Если (InMeshObject->IsCPUSkinned())
22   Возвращает nullptr
25 Объявляет — FSkeletalMeshObjectGPUSkin const* MeshObjectGPU = static_cast<FSkeletalMeshObjectGPUSkin const*>(InMeshObject);
26 Объявляет — FGPUBaseSkinVertexFactory const* BaseVertexFactory = MeshObjectGPU->GetBaseSkinVertexFactory(InLodIndex, InSectionIndex);
27 Объявляет — bool bHasBoneBuffer = BaseVertexFactory != nullptr && BaseVertexFactory->GetShaderData().HasBoneBufferForReading(bInPreviousFrame);
28 Если (!bHasBoneBuffer)
30   Возвращает nullptr
33 Возвращает BaseVertexFactory->GetShaderData().GetBoneBufferForReading(bInPreviousFrame).VertexBufferSRV
```

<a id="sym-1351116"></a>

## FSkeletalMeshDeformerHelpers::GetMorphTargetBufferForReading

Source/Runtime/Engine/Private/SkeletalMeshDeformerHelpers.cpp, строка 36 · function

```
FRHIShaderResourceView * FSkeletalMeshDeformerHelpers::GetMorphTargetBufferForReading(const FSkeletalMeshObject * InMeshObject,int32 InLodIndex,bool bInPreviousFrame)
```

AST · строки 36–54

```
41 Если (InMeshObject->IsCPUSkinned())
43   Возвращает nullptr
46 Объявляет — const FSkeletalMeshObjectGPUSkin* MeshObjectGPU = static_cast<const FSkeletalMeshObjectGPUSkin *>(InMeshObject);
48 Объявляет — const FMorphVertexBuffer* MorphVertexBuffer = MeshObjectGPU->LODs[InLodIndex].MorphVertexBufferPool->TryGetMorphVertexBufferForReading(bInPreviousFrame);
49 Если (!MorphVertexBuffer)
51   Возвращает nullptr
53 Возвращает MorphVertexBuffer->GetSRV()
```

<a id="sym-1351117"></a>

## FSkeletalMeshDeformerHelpers::GetClothBuffersForReading

Source/Runtime/Engine/Private/SkeletalMeshDeformerHelpers.cpp, строка 56 · function

```
FSkeletalMeshDeformerHelpers::FClothBuffers FSkeletalMeshDeformerHelpers::GetClothBuffersForReading(FSkeletalMeshObject const * InMeshObject,int32 InLodIndex,int32 InSectionIndex,uint32 InFrameNumber,bool bInPreviousFrame)
```

AST · строки 56–87

```
63 Если (InMeshObject->IsCPUSkinned())
65   Возвращает FClothBuffers()
68 Объявляет — FSkeletalMeshObjectGPUSkin const* MeshObjectGPU = static_cast<FSkeletalMeshObjectGPUSkin const*>(InMeshObject);
69 Объявляет — FGPUBaseSkinVertexFactory const* BaseVertexFactory = MeshObjectGPU->GetBaseSkinVertexFactory(InLodIndex, InSectionIndex);
70 Объявляет — FGPUBaseSkinAPEXClothVertexFactory const* ClothVertexFactory = BaseVertexFactory != nullptr ? BaseVertexFactory->GetClothVertexFactory() : nullptr;
72 Если (ClothVertexFactory == nullptr || !ClothVertexFactory->GetClothShaderData().HasClothBufferForReading(bInPreviousFrame))
74   Возвращает FClothBuffers()
77 Объявляет — FSkeletalMeshRenderData const& SkeletalMeshRenderData = InMeshObject->GetSkeletalMeshRenderData();
78 Объявляет — FSkeletalMeshLODRenderData const* LodRenderData = SkeletalMeshRenderData.GetPendingFirstLOD(InLodIndex);
79 Объявляет — FSkelMeshRenderSection const& RenderSection = LodRenderData->RenderSections[InSectionIndex];
81 Объявляет — FClothBuffers Ret;
82 Записывает в Ret.ClothInfluenceBuffer значение ClothVertexFactory->GetClothBuffer()
83 Записывает в Ret.ClothInfluenceBufferOffset значение ClothVertexFactory->GetClothIndexOffset(RenderSection.BaseVertexIndex)
84 Записывает в Ret.ClothSimulatedPositionAndNormalBuffer значение ClothVertexFactory->GetClothShaderData().GetClothBufferForReading(bInPreviousFrame).VertexBufferSRV
85 Записывает в Ret.ClothToLocal значение ClothVertexFactory->GetClothShaderData().GetClothToLocalForReading(bInPreviousFrame)
86 Возвращает Ret
```

<a id="sym-1351118"></a>

## FSkeletalMeshDeformerHelpers::GetAllocatedPositionBuffer

Source/Runtime/Engine/Private/SkeletalMeshDeformerHelpers.cpp, строка 89 · function

```
FRDGBuffer * FSkeletalMeshDeformerHelpers::GetAllocatedPositionBuffer(FRDGBuilder & GraphBuilder,FSkeletalMeshObject * InMeshObject,int32 InLodIndex)
```

AST · строки 89–106

```
91 Если (InMeshObject->IsCPUSkinned())
93   Возвращает nullptr
96 Объявляет — FSkeletalMeshObjectGPUSkin* MeshObjectGPU = static_cast<FSkeletalMeshObjectGPUSkin*>(InMeshObject);
98 Объявляет — FMeshDeformerGeometry& DeformerGeometry = MeshObjectGPU->GetDeformerGeometry(InLodIndex);
100 Объявляет — FRDGBuffer* PositionBuffer = nullptr;
101 Если (DeformerGeometry.Position)
103   Записывает в PositionBuffer значение GraphBuilder.RegisterExternalBuffer(DeformerGeometry.Position)
105 Возвращает PositionBuffer
```

<a id="sym-1351119"></a>

## FSkeletalMeshDeformerHelpers::GetAllocatedTangentBuffer

Source/Runtime/Engine/Private/SkeletalMeshDeformerHelpers.cpp, строка 108 · function

```
FRDGBuffer * FSkeletalMeshDeformerHelpers::GetAllocatedTangentBuffer(FRDGBuilder & GraphBuilder,FSkeletalMeshObject * InMeshObject,int32 InLodIndex)
```

AST · строки 108–125

```
110 Если (InMeshObject->IsCPUSkinned())
112   Возвращает nullptr
115 Объявляет — FSkeletalMeshObjectGPUSkin* MeshObjectGPU = static_cast<FSkeletalMeshObjectGPUSkin*>(InMeshObject);
117 Объявляет — FMeshDeformerGeometry& DeformerGeometry = MeshObjectGPU->GetDeformerGeometry(InLodIndex);
119 Объявляет — FRDGBuffer* TangentBuffer = nullptr;
120 Если (DeformerGeometry.Tangent)
122   Записывает в TangentBuffer значение GraphBuilder.RegisterExternalBuffer(DeformerGeometry.Tangent)
124 Возвращает TangentBuffer
```

<a id="sym-1351120"></a>

## FSkeletalMeshDeformerHelpers::GetAllocatedColorBuffer

Source/Runtime/Engine/Private/SkeletalMeshDeformerHelpers.cpp, строка 127 · function

```
FRDGBuffer * FSkeletalMeshDeformerHelpers::GetAllocatedColorBuffer(FRDGBuilder & GraphBuilder,FSkeletalMeshObject * InMeshObject,int32 InLodIndex)
```

AST · строки 127–144

```
129 Если (InMeshObject->IsCPUSkinned())
131   Возвращает nullptr
134 Объявляет — FSkeletalMeshObjectGPUSkin* MeshObjectGPU = static_cast<FSkeletalMeshObjectGPUSkin*>(InMeshObject);
136 Объявляет — FMeshDeformerGeometry& DeformerGeometry = MeshObjectGPU->GetDeformerGeometry(InLodIndex);
138 Объявляет — FRDGBuffer* ColorBuffer = nullptr;
139 Если (DeformerGeometry.Color)
141   Записывает в ColorBuffer значение GraphBuilder.RegisterExternalBuffer(DeformerGeometry.Color)
143 Возвращает ColorBuffer
```

<a id="sym-1351121"></a>

## FSkeletalMeshDeformerHelpers::GetIndexOfFirstAvailableSection

Source/Runtime/Engine/Private/SkeletalMeshDeformerHelpers.cpp, строка 146 · function

```
int32 FSkeletalMeshDeformerHelpers::GetIndexOfFirstAvailableSection(FSkeletalMeshObject * InMeshObject,int32 InLodIndex)
```

AST · строки 146–160

```
148 Объявляет — int32 Result = INDEX_NONE;
149 Объявляет — const TArray<FSkelMeshRenderSection>& RenderSections = InMeshObject->GetRenderSections(InLodIndex);
150 Цикл — for (int32 Index = 0; Index < RenderSections.Num(); Index++)
152   Если (!RenderSections[Index].bDisabled)
154     Записывает в Result значение Index
155     Выходит из ближайшего цикла или switch — break;
159 Возвращает Result
```

<a id="sym-1351122"></a>

## FSkeletalMeshDeformerHelpers::GetSkeletalMeshObject

Source/Runtime/Engine/Private/SkeletalMeshDeformerHelpers.cpp, строка 162 · function

```
FSkeletalMeshObject * FSkeletalMeshDeformerHelpers::GetSkeletalMeshObject(FSceneInterface * InSceneInterface,FPrimitiveComponentId InComponentId)
```

AST · строки 162–182

```
164 Если (!InSceneInterface || !InComponentId.IsValid())
166   Возвращает nullptr
169 Объявляет — FPrimitiveSceneInfo* PrimitiveSceneInfo = InSceneInterface->GetPrimitiveSceneInfo(InComponentId);
170 Если (!PrimitiveSceneInfo || !PrimitiveSceneInfo->Proxy || !PrimitiveSceneInfo->Proxy->IsSkinnedMesh())
172   Возвращает nullptr
175 Объявляет — FSkeletalMeshObject* MeshObject = static_cast<FSkeletalMeshSceneProxy*>(PrimitiveSceneInfo->Proxy)->GetMeshObject();
176 Если (!MeshObject || MeshObject->IsCPUSkinned())
178   Возвращает nullptr
181 Возвращает MeshObject
```

<a id="sym-1351123"></a>

## FSkeletalMeshDeformerHelpers::AllocateVertexFactoryPositionBuffer

Source/Runtime/Engine/Private/SkeletalMeshDeformerHelpers.cpp, строка 184 · function

```
FRDGBuffer * FSkeletalMeshDeformerHelpers::AllocateVertexFactoryPositionBuffer(FRDGBuilder & GraphBuilder,FRDGExternalAccessQueue & ExternalAccesQueue,FSkeletalMeshObject * InMeshObject,int32 InLodIndex,TCHAR const * InBufferName)
```

AST · строки 184–264

```
186 Если (InMeshObject->IsCPUSkinned())
188   Возвращает nullptr
191 Объявляет — FSkeletalMeshRenderData const& SkeletalMeshRenderData = InMeshObject->GetSkeletalMeshRenderData();
192 Объявляет — FSkeletalMeshLODRenderData const* LodRenderData = SkeletalMeshRenderData.GetPendingFirstLOD(InLodIndex);
193 Объявляет — const int32 NumVertices = LodRenderData->GetNumVertices();
194 Объявляет — const FRDGBufferDesc BufferDesc = FRDGBufferDesc::CreateBufferDesc(PosBufferBytesPerElement, NumVertices * PosBufferElementMultiplier);
196 Объявляет — FSkeletalMeshObjectGPUSkin* MeshObjectGPU = static_cast<FSkeletalMeshObjectGPUSkin*>(InMeshObject);
197 Объявляет — FGPUBaseSkinVertexFactory const* BaseVertexFactory = MeshObjectGPU->GetBaseSkinVertexFactory(InLodIndex, GetIndexOfFirstAvailableSection(InMeshObject, InLodIndex));
198 Объявляет — uint32 Frame = BaseVertexFactory->GetShaderData().UpdatedFrameNumber;
200 Объявляет — FMeshDeformerGeometry& DeformerGeometry = MeshObjectGPU->GetDeformerGeometry(InLodIndex);
202 Объявляет — FRDGBuffer* PositionBuffer = nullptr;
203 Если (DeformerGeometry.Position.IsValid() && Frame == DeformerGeometry.PositionUpdatedFrame)
205   Записывает в PositionBuffer значение GraphBuilder.RegisterExternalBuffer(DeformerGeometry.Position)
206   Вызывает GraphBuilder.UseInternalAccessMode(PositionBuffer)
208 Иначе
210   Объявляет — const bool bIsMatchingDescription = DeformerGeometry.Position.IsValid() && DeformerGeometry.Position->Desc == BufferDesc;
211   Объявляет — const bool bIsMatchingPreviousDescription = DeformerGeometry.PrevPosition.IsValid() && DeformerGeometry.PrevPosition->Desc == BufferDesc;
213   Если (bIsMatchingDescription && bIsMatchingPreviousDescription)
216     Вызывает DeformerGeometry.PrevPosition.Swap(DeformerGeometry.Position)
217     Вызывает DeformerGeometry.PrevPositionSRV.Swap(DeformerGeometry.PositionSRV)
219     Записывает в PositionBuffer значение GraphBuilder.RegisterExternalBuffer(DeformerGeometry.Position)
220     Вызывает GraphBuilder.UseInternalAccessMode(PositionBuffer)
222   Иначе
224     Если (bIsMatchingDescription)
226       Записывает в DeformerGeometry.PrevPosition значение MoveTemp(DeformerGeometry.Position)
227       Записывает в DeformerGeometry.PrevPositionSRV значение MoveTemp(DeformerGeometry.PositionSRV)
229     Иначе
231       Записывает в DeformerGeometry.PrevPosition значение nullptr
232       Записывает в DeformerGeometry.PrevPositionSRV значение nullptr
235     Записывает в PositionBuffer значение GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateBufferDesc(PosBufferBytesPerElement, NumVertices * PosBufferElementMultiplier), InBufferName, ERDGBufferFlags::None)
236     Записывает в DeformerGeometry.Position значение GraphBuilder.ConvertToExternalBuffer(PositionBuffer)
238     Записывает в DeformerGeometry.PositionSRV значение DeformerGeometry.Position->GetOrCreateSRV(GraphBuilder.RHICmdList, FRHIBufferSRVCreateInfo(PF_R32_FLOAT))
241   Ветка препроцессора — #if RHI_RAYTRACING
243     Объявляет — FSkeletalMeshRenderData& SkelMeshRenderData = MeshObjectGPU->GetSkeletalMeshRenderData();
244     Объявляет — FSkeletalMeshLODRenderData& LODModel = SkelMeshRenderData.LODRenderData[InLodIndex];
246     Объявляет — const int32 NumSections = InMeshObject->GetRenderSections(InLodIndex).Num();
248     Объявляет — TArray<FBufferRHIRef> VertexBuffers;
249     Вызывает VertexBuffers.SetNum(NumSections)
250     Цикл — for (int32 SectionIndex = 0; SectionIndex < NumSections; ++SectionIndex)
252       Записывает в VertexBuffers[SectionIndex] значение DeformerGeometry.Position->GetRHI()
255     Вызывает MeshObjectGPU->UpdateRayTracingGeometry(GraphBuilder.RHICmdList, LODModel, InLodIndex, VertexBuffers)
259 Записывает в DeformerGeometry.PositionUpdatedFrame значение Frame
261 Вызывает ExternalAccesQueue.AddUnique(PositionBuffer, ERHIAccess::VertexOrIndexBuffer | ERHIAccess::SRVMask)
263 Возвращает PositionBuffer
```

<a id="sym-1351124"></a>

## FSkeletalMeshDeformerHelpers::AllocateVertexFactoryPositionBuffer

Source/Runtime/Engine/Private/SkeletalMeshDeformerHelpers.cpp, строка 266 · function

```
FRDGBuffer * FSkeletalMeshDeformerHelpers::AllocateVertexFactoryPositionBuffer(FRDGBuilder & GraphBuilder,FSkeletalMeshObject * InMeshObject,int32 InLodIndex,bool bInLodJustChanged,TCHAR const * InBufferName)
```

AST с фрагментами · строки 266–274

```
268 Объявляет — FRDGExternalAccessQueue Queue;
269 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FRDGBuffer* Buffer = AllocateVertexFactoryPositionBuffer(GraphBuilder, Queue, InMeshObject, InLodIndex, InBufferName);
271 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Queue.Submit(GraphBuilder);
273 Возвращает Buffer
```

<a id="sym-1351125"></a>

## FSkeletalMeshDeformerHelpers::AllocateVertexFactoryTangentBuffer

Source/Runtime/Engine/Private/SkeletalMeshDeformerHelpers.cpp, строка 276 · function

```
FRDGBuffer * FSkeletalMeshDeformerHelpers::AllocateVertexFactoryTangentBuffer(FRDGBuilder & GraphBuilder,FRDGExternalAccessQueue & ExternalAccesQueue,FSkeletalMeshObject * InMeshObject,int32 InLodIndex,TCHAR const * InBufferName)
```

AST · строки 276–313

```
278 Если (InMeshObject->IsCPUSkinned())
280   Возвращает nullptr
283 Объявляет — FSkeletalMeshRenderData const& SkeletalMeshRenderData = InMeshObject->GetSkeletalMeshRenderData();
284 Объявляет — FSkeletalMeshLODRenderData const* LodRenderData = SkeletalMeshRenderData.GetPendingFirstLOD(InLodIndex);
285 Объявляет — const int32 NumVertices = LodRenderData->GetNumVertices();
286 Объявляет — const FRDGBufferDesc BufferDesc = FRDGBufferDesc::CreateBufferDesc(TangentBufferBytesPerElement, NumVertices * TangentBufferElementMultiplier);
288 Объявляет — FSkeletalMeshObjectGPUSkin* MeshObjectGPU = static_cast<FSkeletalMeshObjectGPUSkin*>(InMeshObject);
289 Объявляет — FGPUBaseSkinVertexFactory const* BaseVertexFactory = MeshObjectGPU->GetBaseSkinVertexFactory(InLodIndex, GetIndexOfFirstAvailableSection(InMeshObject, InLodIndex));
290 Объявляет — uint32 Frame = BaseVertexFactory->GetShaderData().UpdatedFrameNumber;
292 Объявляет — FMeshDeformerGeometry& DeformerGeometry = MeshObjectGPU->GetDeformerGeometry(InLodIndex);
294 Объявляет — FRDGBuffer* TangentBuffer = nullptr;
295 Если (DeformerGeometry.Tangent.IsValid() && DeformerGeometry.Tangent->Desc == BufferDesc)
297   Записывает в TangentBuffer значение GraphBuilder.RegisterExternalBuffer(DeformerGeometry.Tangent)
298   Вызывает GraphBuilder.UseInternalAccessMode(TangentBuffer)
300 Иначе
302   Записывает в TangentBuffer значение GraphBuilder.CreateBuffer(BufferDesc, InBufferName, ERDGBufferFlags::None)
303   Записывает в DeformerGeometry.Tangent значение GraphBuilder.ConvertToExternalBuffer(TangentBuffer)
304   Объявляет — const EPixelFormat TangentsFormat = IsOpenGLPlatform(GMaxRHIShaderPlatform) ? PF_R16G16B16A16_SINT : PF_R16G16B16A16_SNORM;
305   Записывает в DeformerGeometry.TangentSRV значение DeformerGeometry.Tangent->GetOrCreateSRV(GraphBuilder.RHICmdList, FRHIBufferSRVCreateInfo(TangentsFormat))
308 Записывает в DeformerGeometry.TangentUpdatedFrame значение Frame
310 Вызывает ExternalAccesQueue.AddUnique(TangentBuffer, ERHIAccess::VertexOrIndexBuffer | ERHIAccess::SRVMask)
312 Возвращает TangentBuffer
```

<a id="sym-1351126"></a>

## FSkeletalMeshDeformerHelpers::AllocateVertexFactoryTangentBuffer

Source/Runtime/Engine/Private/SkeletalMeshDeformerHelpers.cpp, строка 315 · function

```
FRDGBuffer * FSkeletalMeshDeformerHelpers::AllocateVertexFactoryTangentBuffer(FRDGBuilder & GraphBuilder,FSkeletalMeshObject * InMeshObject,int32 InLodIndex,TCHAR const * InBufferName)
```

AST с фрагментами · строки 315–323

```
317 Объявляет — FRDGExternalAccessQueue Queue;
318 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FRDGBuffer* Buffer = AllocateVertexFactoryTangentBuffer(GraphBuilder, Queue, InMeshObject, InLodIndex, InBufferName);
320 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Queue.Submit(GraphBuilder);
322 Возвращает Buffer
```

<a id="sym-1351127"></a>

## FSkeletalMeshDeformerHelpers::AllocateVertexFactoryColorBuffer

Source/Runtime/Engine/Private/SkeletalMeshDeformerHelpers.cpp, строка 325 · function

```
FRDGBuffer * FSkeletalMeshDeformerHelpers::AllocateVertexFactoryColorBuffer(FRDGBuilder & GraphBuilder,FRDGExternalAccessQueue & ExternalAccesQueue,FSkeletalMeshObject * InMeshObject,int32 InLodIndex,TCHAR const * InBufferName)
```

AST · строки 325–361

```
327 Если (InMeshObject->IsCPUSkinned())
329   Возвращает nullptr
332 Объявляет — FSkeletalMeshRenderData const& SkeletalMeshRenderData = InMeshObject->GetSkeletalMeshRenderData();
333 Объявляет — FSkeletalMeshLODRenderData const* LodRenderData = SkeletalMeshRenderData.GetPendingFirstLOD(InLodIndex);
334 Объявляет — const int32 NumVertices = LodRenderData->GetNumVertices();
335 Объявляет — const FRDGBufferDesc BufferDesc = FRDGBufferDesc::CreateBufferDesc(ColorBufferBytesPerElement, NumVertices);
337 Объявляет — FSkeletalMeshObjectGPUSkin* MeshObjectGPU = static_cast<FSkeletalMeshObjectGPUSkin*>(InMeshObject);
338 Объявляет — FGPUBaseSkinVertexFactory const* BaseVertexFactory = MeshObjectGPU->GetBaseSkinVertexFactory(InLodIndex, GetIndexOfFirstAvailableSection(InMeshObject, InLodIndex));
339 Объявляет — uint32 Frame = BaseVertexFactory->GetShaderData().UpdatedFrameNumber;
341 Объявляет — FMeshDeformerGeometry& DeformerGeometry = MeshObjectGPU->GetDeformerGeometry(InLodIndex);
343 Объявляет — FRDGBuffer* ColorBuffer = nullptr;
344 Если (DeformerGeometry.Color.IsValid() && DeformerGeometry.Color->Desc == BufferDesc)
346   Записывает в ColorBuffer значение GraphBuilder.RegisterExternalBuffer(DeformerGeometry.Color)
347   Вызывает GraphBuilder.UseInternalAccessMode(ColorBuffer)
349 Иначе
351   Записывает в ColorBuffer значение GraphBuilder.CreateBuffer(BufferDesc, InBufferName, ERDGBufferFlags::None)
352   Записывает в DeformerGeometry.Color значение GraphBuilder.ConvertToExternalBuffer(ColorBuffer)
353   Записывает в DeformerGeometry.ColorSRV значение DeformerGeometry.Color->GetOrCreateSRV(GraphBuilder.RHICmdList, FRHIBufferSRVCreateInfo(PF_R8G8B8A8))
356 Записывает в DeformerGeometry.ColorUpdatedFrame значение Frame
358 Вызывает ExternalAccesQueue.AddUnique(ColorBuffer, ERHIAccess::VertexOrIndexBuffer | ERHIAccess::SRVMask)
360 Возвращает ColorBuffer
```

<a id="sym-1351128"></a>

## FSkeletalMeshDeformerHelpers::AllocateVertexFactoryColorBuffer

Source/Runtime/Engine/Private/SkeletalMeshDeformerHelpers.cpp, строка 363 · function

```
FRDGBuffer * FSkeletalMeshDeformerHelpers::AllocateVertexFactoryColorBuffer(FRDGBuilder & GraphBuilder,FSkeletalMeshObject * InMeshObject,int32 InLodIndex,TCHAR const * InBufferName)
```

AST с фрагментами · строки 363–371

```
365 Объявляет — FRDGExternalAccessQueue Queue;
366 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FRDGBuffer* Buffer = AllocateVertexFactoryColorBuffer(GraphBuilder, Queue, InMeshObject, InLodIndex, InBufferName);
368 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Queue.Submit(GraphBuilder);
370 Возвращает Buffer
```

<a id="sym-1351129"></a>

## FSkeletalMeshDeformerHelpers::UpdateVertexFactoryBufferOverrides

Source/Runtime/Engine/Private/SkeletalMeshDeformerHelpers.cpp, строка 373 · function

```
void FSkeletalMeshDeformerHelpers::UpdateVertexFactoryBufferOverrides(FRHICommandListBase & RHICmdList,FSkeletalMeshObject * InMeshObject,int32 InLodIndex,bool bInvalidatePreviousPosition)
```

AST · строки 373–422

```
375 Если (InMeshObject->IsCPUSkinned())
377   Завершает вызов без значения
380 Объявляет — FSkeletalMeshObjectGPUSkin* MeshObjectGPU = static_cast<FSkeletalMeshObjectGPUSkin*>(InMeshObject);
381 Объявляет — FMeshDeformerGeometry& DeformerGeometry = MeshObjectGPU->GetDeformerGeometry(InLodIndex);
383 Объявляет — FGPUSkinPassthroughVertexFactory::FAddVertexAttributeDesc Desc;
384 Записывает в Desc.FrameNumber значение DeformerGeometry.PositionUpdatedFrame
386 Объявляет — bool bAssignedAttributes = false;
388 Если (DeformerGeometry.PositionSRV)
390   Записывает в Desc.StreamBuffers[FGPUSkinPassthroughVertexFactory::VertexPosition] значение DeformerGeometry.Position->GetRHI()
391   Записывает в Desc.SRVs[FGPUSkinPassthroughVertexFactory::Position] значение DeformerGeometry.PositionSRV
392   Записывает в Desc.SRVs[FGPUSkinPassthroughVertexFactory::PreviousPosition] значение bInvalidatePreviousPosition ? nullptr : DeformerGeometry.PrevPositionSRV.GetReference()
393   Записывает в bAssignedAttributes значение true
395 Если (DeformerGeometry.TangentSRV)
397   Записывает в Desc.StreamBuffers[FGPUSkinPassthroughVertexFactory::VertexTangent] значение DeformerGeometry.Tangent->GetRHI()
398   Записывает в Desc.SRVs[FGPUSkinPassthroughVertexFactory::Tangent] значение DeformerGeometry.TangentSRV
399   Записывает в bAssignedAttributes значение true
401 Если (DeformerGeometry.ColorSRV)
403   Записывает в Desc.StreamBuffers[FGPUSkinPassthroughVertexFactory::VertexColor] значение DeformerGeometry.Color->GetRHI()
404   Записывает в Desc.SRVs[FGPUSkinPassthroughVertexFactory::Color] значение DeformerGeometry.ColorSRV
405   Записывает в bAssignedAttributes значение true
408 Если (!bAssignedAttributes)
410   Завершает вызов без значения
413 Объявляет — const FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectLOD& LOD = MeshObjectGPU->LODs[InLodIndex];
414 Объявляет — FGPUBaseSkinVertexFactory const* BaseVertexFactory = MeshObjectGPU->GetBaseSkinVertexFactory(InLodIndex, GetIndexOfFirstAvailableSection(InMeshObject, InLodIndex));
415 Объявляет — FGPUSkinPassthroughVertexFactory* TargetVertexFactory = LOD.GPUSkinVertexFactories.PassthroughVertexFactory.Get();
418 Если (ensure(TargetVertexFactory))
420   Вызывает TargetVertexFactory->SetVertexAttributes(RHICmdList, BaseVertexFactory, Desc)
```

<a id="sym-1351130"></a>

## FSkeletalMeshDeformerHelpers::UpdateVertexFactoryBufferOverrides

Source/Runtime/Engine/Private/SkeletalMeshDeformerHelpers.cpp, строка 424 · function

```
void FSkeletalMeshDeformerHelpers::UpdateVertexFactoryBufferOverrides(FRDGBuilder & GraphBuilder,FSkeletalMeshObject * InMeshObject,int32 InLodIndex,bool bInvalidatePreviousPosition)
```

AST · строки 424–430

```
426 Вызывает GraphBuilder.AddPass({}, ERDGPassFlags::None, [InMeshObject, InLodIndex, bInvalidatePreviousPosition](FRHICommandList& RHICmdList) { UpdateVertexFactoryBufferOverrides(RHICmdList, InMeshObject, InLodIndex, bInvalidatePreviousPosition); })
```

<a id="sym-1351131"></a>

## FSkeletalMeshDeformerHelpers::UpdateVertexFactoryBufferOverrides::__anon05816fe10102

Source/Runtime/Engine/Private/SkeletalMeshDeformerHelpers.cpp, строка 427 · function

```
FSkeletalMeshDeformerHelpers::UpdateVertexFactoryBufferOverrides::__anon05816fe10102(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 427–429

```
426 Захват лямбды — [InMeshObject, InLodIndex, bInvalidatePreviousPosition]
428 Вызывает UpdateVertexFactoryBufferOverrides(RHICmdList, InMeshObject, InLodIndex, bInvalidatePreviousPosition)
```

<a id="sym-1351132"></a>

## FSkeletalMeshDeformerHelpers::UpdateVertexFactoryBufferOverrides

Source/Runtime/Engine/Private/SkeletalMeshDeformerHelpers.cpp, строка 432 · function

```
void FSkeletalMeshDeformerHelpers::UpdateVertexFactoryBufferOverrides(FRHICommandListBase & RHICmdList,FSkeletalMeshObject * InMeshObject,int32 InLodIndex)
```

AST с фрагментами · строки 432–437

```
434 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS UpdateVertexFactoryBufferOverrides(RHICmdList, InMeshObject, InLodIndex, false);
436 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1351133"></a>

## FSkeletalMeshDeformerHelpers::UpdateVertexFactoryBufferOverrides

Source/Runtime/Engine/Private/SkeletalMeshDeformerHelpers.cpp, строка 439 · function

```
void FSkeletalMeshDeformerHelpers::UpdateVertexFactoryBufferOverrides(FSkeletalMeshObject * InMeshObject,int32 InLodIndex)
```

AST с фрагментами · строки 439–444

```
441 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS UpdateVertexFactoryBufferOverrides(FRHICommandListImmediate::Get(), InMeshObject, InLodIndex);
443 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1351134"></a>

## FSkeletalMeshDeformerHelpers::GetMorphTargetBufferForReading

Source/Runtime/Engine/Private/SkeletalMeshDeformerHelpers.cpp, строка 446 · function

```
FRHIShaderResourceView * FSkeletalMeshDeformerHelpers::GetMorphTargetBufferForReading(FSkeletalMeshObject const * InMeshObject,int32 InLodIndex,int32 InSectionIndex,uint32 InFrameNumber,bool bInPreviousFrame)
```

AST с фрагментами · строки 446–452

```
449 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GetMorphTargetBufferForReading(InMeshObject, InLodIndex, bInPreviousFrame);
451 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1351135"></a>

## FSkeletalMeshDeformerHelpers::ResetVertexFactoryBufferOverrides

Source/Runtime/Engine/Private/SkeletalMeshDeformerHelpers.cpp, строка 454 · function

```
void FSkeletalMeshDeformerHelpers::ResetVertexFactoryBufferOverrides(FSkeletalMeshObject * InMeshObject,int32 LODIndex)
```

AST · строки 454–497

```
456 Если (InMeshObject->IsCPUSkinned())
458   Завершает вызов без значения
461 Объявляет — FRHICommandListBase& RHICmdList = FRHICommandListImmediate::Get();
463 Объявляет — FSkeletalMeshObjectGPUSkin* MeshObjectGPU = static_cast<FSkeletalMeshObjectGPUSkin*>(InMeshObject);
464 Объявляет — FMeshDeformerGeometry& DeformerGeometry = MeshObjectGPU->GetDeformerGeometry(LODIndex);
467 Объявляет — const bool bIsReset = DeformerGeometry.PositionUpdatedFrame == 0 && DeformerGeometry.TangentUpdatedFrame == 0 && DeformerGeometry.ColorUpdatedFrame == 0;
468 Если (bIsReset)
470   Завершает вызов без значения
474 Вызывает DeformerGeometry.Reset()
477 Объявляет — const FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectLOD& LOD = MeshObjectGPU->LODs[LODIndex];
478 Объявляет — FGPUSkinPassthroughVertexFactory* TargetVertexFactory = LOD.GPUSkinVertexFactories.PassthroughVertexFactory.Get();
481 Если (ensure(TargetVertexFactory))
483   Вызывает TargetVertexFactory->ResetVertexAttributes(RHICmdList)
486 Ветка препроцессора — #if RHI_RAYTRACING
488   Объявляет — FSkeletalMeshRenderData& SkelMeshRenderData = MeshObjectGPU->GetSkeletalMeshRenderData();
489   Объявляет — FSkeletalMeshLODRenderData& LODModel = SkelMeshRenderData.LODRenderData[LODIndex];
490   Объявляет — FBufferRHIRef VertexBuffer = LODModel.StaticVertexBuffers.PositionVertexBuffer.VertexBufferRHI;
492   Объявляет — TArray<FBufferRHIRef> VertexBuffers;
493   Объявляет — const int32 NumSections = InMeshObject->GetRenderSections(LODIndex).Num();
494   Вызывает VertexBuffers.Init(VertexBuffer, NumSections)
495   Вызывает MeshObjectGPU->UpdateRayTracingGeometry(RHICmdList, LODModel, LODIndex, VertexBuffers)
```

<a id="sym-1351136"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/SkeletalMeshEditorData.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSkeletalMeshEditorData,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1351137"></a>

## USkeletalMeshEditorData::USkeletalMeshEditorData

Source/Runtime/Engine/Private/SkeletalMeshEditorData.cpp, строка 17 · function

```
USkeletalMeshEditorData::USkeletalMeshEditorData(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–19

```
18 Инициализирует — : Super(ObjectInitializer)
19 Пустое тело функции.
```

<a id="sym-1351138"></a>

## USkeletalMeshEditorData::PostLoad

Source/Runtime/Engine/Private/SkeletalMeshEditorData.cpp, строка 23 · function

```
void USkeletalMeshEditorData::PostLoad()
```

AST · строки 23–27

```
25 Вызывает ClearFlags(RF_Standalone)
26 Вызывает Super::PostLoad()
```

<a id="sym-1351139"></a>

## USkeletalMeshEditorData::GetLODImportedData

Source/Runtime/Engine/Private/SkeletalMeshEditorData.cpp, строка 29 · function

```
FRawSkeletalMeshBulkData & USkeletalMeshEditorData::GetLODImportedData(int32 LODIndex)
```

Границы Ctags · строки 29–47

```
33 Вызывает check(LODIndex >= 0)
34 Если (LODIndex >= RawSkeletalMeshBulkDatas.Num())
36   Объявляет — const int32 AddItemCount = 1 + (LODIndex - RawSkeletalMeshBulkDatas.Num());
37   Вызывает RawSkeletalMeshBulkDatas.Reserve(AddItemCount)
38   Цикл с условием — while (LODIndex >= RawSkeletalMeshBulkDatas.Num())
40     Вызывает RawSkeletalMeshBulkDatas.Add(MakeShared<FRawSkeletalMeshBulkData>())
44 Вызывает check(RawSkeletalMeshBulkDatas.IsValidIndex(LODIndex))
46 Возвращает RawSkeletalMeshBulkDatas[LODIndex].Get()
```

<a id="sym-1351140"></a>

## USkeletalMeshEditorData::IsLODImportDataValid

Source/Runtime/Engine/Private/SkeletalMeshEditorData.cpp, строка 49 · function

```
bool USkeletalMeshEditorData::IsLODImportDataValid(int32 LODIndex)
```

Возвращает результат RawSkeletalMeshBulkDatas.IsValidIndex с аргументами LODIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает RawSkeletalMeshBulkDatas.IsValidIndex(LODIndex)
```

<a id="sym-1351141"></a>

## USkeletalMeshEditorData::RemoveLODImportedData

Source/Runtime/Engine/Private/SkeletalMeshEditorData.cpp, строка 54 · function

```
bool USkeletalMeshEditorData::RemoveLODImportedData(int32 LODIndex)
```

AST · строки 54–62

```
56 Если (RawSkeletalMeshBulkDatas.IsValidIndex(LODIndex))
58   Вызывает RawSkeletalMeshBulkDatas.RemoveAt(LODIndex)
59   Возвращает true
61 Возвращает false
```

<a id="sym-1351142"></a>

## USkeletalMeshEditorData::Serialize

Source/Runtime/Engine/Private/SkeletalMeshEditorData.cpp, строка 64 · function

```
void USkeletalMeshEditorData::Serialize(FArchive & Ar)
```

AST · строки 64–76

```
66 Вызывает Super::Serialize(Ar)
68 Если (!Ar.IsLoading() && !Ar.IsSaving() && Ar.IsObjectReferenceCollector())
71   Завершает вызов без значения
75 Вызывает FRawSkeletalMeshBulkData::Serialize(Ar, RawSkeletalMeshBulkDatas, this)
```

<a id="sym-1351143"></a>

## operator <<

Source/Runtime/Engine/Private/SkeletalMeshLODModel.cpp, строка 33 · function

```
FArchive & operator <<(FArchive & Ar,FSoftSkinVertex & V)
```

Границы Ctags · строки 33–135

```
35 Операция — Ar << V.Position
37 Если (Ar.CustomVer(FRenderingObjectVersion::GUID) < FRenderingObjectVersion::IncreaseNormalPrecision)
39   Объявляет — FDeprecatedSerializedPackedNormal Temp;
40   Операция — Ar << Temp
41   Записывает в V.TangentX значение Temp
42   Операция — Ar << Temp
43   Записывает в V.TangentY значение Temp
44   Операция — Ar << Temp
45   Записывает в V.TangentZ значение Temp
47 Иначе
49   Операция — Ar << V.TangentX << V.TangentY << V.TangentZ
52 Цикл — for (int32 UVIdx = 0; UVIdx < MAX_TEXCOORDS; ++UVIdx)
54   Операция — Ar << V.UVs[UVIdx]
57 Операция — Ar << V.Color
59 Если (Ar.IsLoading())
61   Вызывает FMemory::Memzero(V.InfluenceBones)
62   Вызывает FMemory::Memzero(V.InfluenceWeights)
67 Объявляет — const bool bBeforeIncreaseBoneIndexLimitPerChunk = Ar.CustomVer(FAnimObjectVersion::GUID) < FAnimObjectVersion::IncreaseBoneIndexLimitPerChunk;
68 Цикл — for (uint32 InfluenceIndex = 0; InfluenceIndex < MAX_INFLUENCES_PER_STREAM; InfluenceIndex++)
70   Если (Ar.IsLoading() && bBeforeIncreaseBoneIndexLimitPerChunk)
72     Объявляет — uint8 BoneIndex = 0;
73     Операция — Ar << BoneIndex
74     Записывает в V.InfluenceBones[InfluenceIndex] значение BoneIndex
76   Иначе
78     Операция — Ar << V.InfluenceBones[InfluenceIndex]
82 Если (Ar.UEVer() >= VER_UE4_SUPPORT_8_BONE_INFLUENCES_SKELETAL_MESHES)
84   Цикл — for (uint32 InfluenceIndex = MAX_INFLUENCES_PER_STREAM; InfluenceIndex < EXTRA_BONE_INFLUENCES; InfluenceIndex++)
86     Если (Ar.IsLoading() && bBeforeIncreaseBoneIndexLimitPerChunk)
88       Объявляет — uint8 BoneIndex = 0;
89       Операция — Ar << BoneIndex
90       Записывает в V.InfluenceBones[InfluenceIndex] значение BoneIndex
92     Иначе
94       Операция — Ar << V.InfluenceBones[InfluenceIndex]
99 Если (Ar.CustomVer(FAnimObjectVersion::GUID) >= FAnimObjectVersion::UnlimitedBoneInfluences)
101   Цикл — for (uint32 InfluenceIndex = EXTRA_BONE_INFLUENCES; InfluenceIndex < MAX_TOTAL_INFLUENCES; InfluenceIndex++)
103     Операция — Ar << V.InfluenceBones[InfluenceIndex]
107 Если (!Ar.IsLoading() || Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) >= FUE5MainStreamObjectVersion::IncreasedSkinWeightPrecision)
109   Цикл — for (uint32 InfluenceIndex = 0; InfluenceIndex < MAX_TOTAL_INFLUENCES; InfluenceIndex++)
111     Операция — Ar << V.InfluenceWeights[InfluenceIndex]
114 Иначе
116   Объявляет — uint32 MaxInfluences = MAX_INFLUENCES_PER_STREAM;
117   Если (Ar.CustomVer(FAnimObjectVersion::GUID) >= FAnimObjectVersion::UnlimitedBoneInfluences)
119     Записывает в MaxInfluences значение MAX_TOTAL_INFLUENCES
121   Иначе
121     Если (Ar.UEVer() >= VER_UE4_SUPPORT_8_BONE_INFLUENCES_SKELETAL_MESHES)
123       Записывает в MaxInfluences значение EXTRA_BONE_INFLUENCES
126   Объявляет — uint8 OldInfluence = 0;
127   Цикл — for (uint32 InfluenceIndex = 0; InfluenceIndex < MaxInfluences; InfluenceIndex++)
129     Операция — Ar << OldInfluence
130     Записывает в V.InfluenceWeights[InfluenceIndex] значение (static_cast<uint16>(OldInfluence) << 8) | OldInfluence
134 Возвращает Ar
```

<a id="sym-1351144"></a>

## FSoftSkinVertex::GetRigidWeightBone

Source/Runtime/Engine/Private/SkeletalMeshLODModel.cpp, строка 139 · function

```
bool FSoftSkinVertex::GetRigidWeightBone(uint16 & OutBoneIndex) const
```

AST · строки 139–154

```
141 Объявляет — bool bIsRigid = false;
143 Цикл — for (int32 WeightIdx = 0; WeightIdx < MAX_TOTAL_INFLUENCES; WeightIdx++)
145   Если (InfluenceWeights[WeightIdx] == std::numeric_limits<uint16>::max())
147     Записывает в bIsRigid значение true
148     Записывает в OutBoneIndex значение InfluenceBones[WeightIdx]
149     Выходит из ближайшего цикла или switch — break;
153 Возвращает bIsRigid
```

<a id="sym-1351145"></a>

## FSoftSkinVertex::GetMaximumWeight

Source/Runtime/Engine/Private/SkeletalMeshLODModel.cpp, строка 156 · function

```
uint16 FSoftSkinVertex::GetMaximumWeight() const
```

AST · строки 156–171

```
158 Объявляет — uint16 MaxInfluenceWeight = 0;
160 Цикл — for (int32 Index = 0; Index < MAX_TOTAL_INFLUENCES; Index++)
162   Объявляет — const uint16 Weight = InfluenceWeights[Index];
164   Если (Weight > MaxInfluenceWeight)
166     Записывает в MaxInfluenceWeight значение Weight
170 Возвращает MaxInfluenceWeight
```

<a id="sym-1351146"></a>

## operator <<

Source/Runtime/Engine/Private/SkeletalMeshLODModel.cpp, строка 184 · function

```
FArchive & operator <<(FArchive & Ar,FLegacyRigidSkinVertex & V)
```

Границы Ctags · строки 184–212

```
186 Операция — Ar << V.Position
188 Если (Ar.CustomVer(FRenderingObjectVersion::GUID) < FRenderingObjectVersion::IncreaseNormalPrecision)
190   Объявляет — FDeprecatedSerializedPackedNormal Temp;
191   Операция — Ar << Temp
192   Записывает в V.TangentX значение Temp
193   Операция — Ar << Temp
194   Записывает в V.TangentY значение Temp
195   Операция — Ar << Temp
196   Записывает в V.TangentZ значение Temp
198 Иначе
200   Операция — Ar << V.TangentX << V.TangentY << V.TangentZ
203 Цикл — for (int32 UVIdx = 0; UVIdx < MAX_TEXCOORDS; ++UVIdx)
205   Операция — Ar << V.UVs[UVIdx]
208 Операция — Ar << V.Color
209 Операция — Ar << V.Bone
211 Возвращает Ar
```

<a id="sym-1351147"></a>

## FLegacyRigidSkinVertex::ConvertToSoftVert

Source/Runtime/Engine/Private/SkeletalMeshLODModel.cpp, строка 215 · function

```
void FLegacyRigidSkinVertex::ConvertToSoftVert(FSoftSkinVertex & DestVertex)
```

AST · строки 215–238

```
217 Записывает в DestVertex.Position значение Position
218 Записывает в DestVertex.TangentX значение TangentX
219 Записывает в DestVertex.TangentY значение TangentY
220 Записывает в DestVertex.TangentZ значение TangentZ
222 Записывает в DestVertex.TangentZ.W значение GetBasisDeterminantSign((FVector)TangentX, (FVector)TangentY, (FVector)TangentZ)
225 Цикл — for(int32 i = 0; i < MAX_TEXCOORDS; ++i)
227   Записывает в DestVertex.UVs[i] значение FVector2f(UVs[i])
230 Записывает в DestVertex.Color значение Color
231 Записывает в DestVertex.InfluenceBones[0] значение Bone
232 Записывает в DestVertex.InfluenceWeights[0] значение std::numeric_limits<uint16>::max()
233 Цикл — for (int32 InfluenceIndex = 1; InfluenceIndex < MAX_TOTAL_INFLUENCES; InfluenceIndex++)
235   Записывает в DestVertex.InfluenceBones[InfluenceIndex] значение 0
236   Записывает в DestVertex.InfluenceWeights[InfluenceIndex] значение 0
```

<a id="sym-1351148"></a>

## FSkelMeshSection::CalcMaxBoneInfluences

Source/Runtime/Engine/Private/SkeletalMeshLODModel.cpp, строка 245 · function

```
void FSkelMeshSection::CalcMaxBoneInfluences()
```

AST · строки 245–283

```
248 Записывает в MaxBoneInfluences значение 1
250 Цикл — for (int32 VertIdx = 0; VertIdx < SoftVertices.Num(); VertIdx++)
252   Объявляет — FSoftSkinVertex& SoftVert = SoftVertices[VertIdx];
255   Объявляет — int32 BonesUsed = 0;
256   Цикл — for (int32 InfluenceIdx = 0; InfluenceIdx < MAX_TOTAL_INFLUENCES; InfluenceIdx++)
258     Если (SoftVert.InfluenceWeights[InfluenceIdx] > 0)
260       Операция — BonesUsed++
264   Цикл — for (int32 InfluenceIdx = 0; InfluenceIdx < BonesUsed; InfluenceIdx++)
266     Если (SoftVert.InfluenceWeights[InfluenceIdx] == 0)
268       Цикл — for (int32 ExchangeIdx = InfluenceIdx + 1; ExchangeIdx < MAX_TOTAL_INFLUENCES; ExchangeIdx++)
270         Если (SoftVert.InfluenceWeights[ExchangeIdx] != 0)
272           Вызывает Exchange(SoftVert.InfluenceWeights[InfluenceIdx], SoftVert.InfluenceWeights[ExchangeIdx])
273           Вызывает Exchange(SoftVert.InfluenceBones[InfluenceIdx], SoftVert.InfluenceBones[ExchangeIdx])
274           Выходит из ближайшего цикла или switch — break;
281   Записывает в MaxBoneInfluences значение FMath::Max(MaxBoneInfluences, BonesUsed)
```

<a id="sym-1351149"></a>

## FSkelMeshSection::CalcUse16BitBoneIndex

Source/Runtime/Engine/Private/SkeletalMeshLODModel.cpp, строка 288 · function

```
void FSkelMeshSection::CalcUse16BitBoneIndex()
```

AST · строки 288–305

```
290 Записывает в bUse16BitBoneIndex значение false
291 Объявляет — FBoneIndexType MaxBoneIndex = 0;
292 Цикл — for (int32 VertIdx = 0; VertIdx < SoftVertices.Num(); VertIdx++)
294   Объявляет — FSoftSkinVertex& SoftVert = SoftVertices[VertIdx];
295   Цикл — for (int32 InfluenceIdx = 0; InfluenceIdx < MAX_TOTAL_INFLUENCES; InfluenceIdx++)
297     Записывает в MaxBoneIndex значение FMath::Max(SoftVert.InfluenceBones[InfluenceIdx], MaxBoneIndex)
298     Если (MaxBoneIndex > 255)
300       Записывает в bUse16BitBoneIndex значение true
301       Завершает вызов без значения
```

<a id="sym-1351150"></a>

## operator <<

Source/Runtime/Engine/Private/SkeletalMeshLODModel.cpp, строка 308 · function

```
FArchive & operator <<(FArchive & Ar,FSkelMeshSection & S)
```

Границы Ctags · строки 308–556

```
310 Вызывает Ar.UsingCustomVersion(FEditorObjectVersion::GUID)
311 Вызывает Ar.UsingCustomVersion(FReleaseObjectVersion::GUID)
312 Вызывает Ar.UsingCustomVersion(FRenderingObjectVersion::GUID)
313 Вызывает Ar.UsingCustomVersion(FAnimObjectVersion::GUID)
314 Вызывает Ar.UsingCustomVersion(FSkeletalMeshCustomVersion::GUID)
315 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
316 Вызывает Ar.UsingCustomVersion(FRecomputeTangentCustomVersion::GUID)
317 Вызывает Ar.UsingCustomVersion(FOverlappingVerticesCustomVersion::GUID)
318 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
323 Объявляет — FStripDataFlags StripFlags(Ar);
325 Операция — Ar << S.MaterialIndex
327 Если (Ar.CustomVer(FSkeletalMeshCustomVersion::GUID) < FSkeletalMeshCustomVersion::CombineSectionWithChunk)
329   Объявляет — uint16 DummyChunkIndex;
330   Операция — Ar << DummyChunkIndex
333 Если (!StripFlags.IsAudioVisualDataStripped())
335   Операция — Ar << S.BaseIndex
336   Операция — Ar << S.NumTriangles
339 Если (Ar.CustomVer(FSkeletalMeshCustomVersion::GUID) < FSkeletalMeshCustomVersion::RemoveTriangleSorting)
341   Объявляет — uint8 DummyTriangleSorting;
342   Операция — Ar << DummyTriangleSorting
346 Если (Ar.UEVer() >= VER_UE4_APEX_CLOTH)
349   Если (Ar.CustomVer(FSkeletalMeshCustomVersion::GUID) < FSkeletalMeshCustomVersion::DeprecateSectionDisabledFlag)
351     Операция — Ar << S.bLegacyClothingSection_DEPRECATED
355   Если (Ar.CustomVer(FSkeletalMeshCustomVersion::GUID) < FSkeletalMeshCustomVersion::RemoveDuplicatedClothingSections)
357     Операция — Ar << S.CorrespondClothSectionIndex_DEPRECATED
361 Если (Ar.UEVer() >= VER_UE4_APEX_CLOTH_LOD)
363   Если (Ar.CustomVer(FSkeletalMeshCustomVersion::GUID) < FSkeletalMeshCustomVersion::RemoveEnableClothLOD)
365     Объявляет — uint8 DummyEnableClothLOD;
366     Операция — Ar << DummyEnableClothLOD
370 Если (Ar.CustomVer(FRecomputeTangentCustomVersion::GUID) >= FRecomputeTangentCustomVersion::RuntimeRecomputeTangent)
372   Операция — Ar << S.bRecomputeTangent
375 Если (Ar.CustomVer(FRecomputeTangentCustomVersion::GUID) >= FRecomputeTangentCustomVersion::RecomputeTangentVertexColorMask)
377   Операция — Ar << S.RecomputeTangentsVertexMaskChannel
379 Иначе
382   Записывает в S.RecomputeTangentsVertexMaskChannel значение ESkinVertexColorChannel::None
385 Если (Ar.CustomVer(FEditorObjectVersion::GUID) >= FEditorObjectVersion::RefactorMeshEditorMaterials)
387   Операция — Ar << S.bCastShadow
389 Иначе
391   Записывает в S.bCastShadow значение true
394 Если (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) >= FUE5MainStreamObjectVersion::SkelMeshSectionVisibleInRayTracingFlagAdded)
396   Операция — Ar << S.bVisibleInRayTracing
398 Иначе
401   Записывает в S.bVisibleInRayTracing значение true
404 Если (Ar.CustomVer(FSkeletalMeshCustomVersion::GUID) >= FSkeletalMeshCustomVersion::CombineSectionWithChunk)
407   Если (!StripFlags.IsAudioVisualDataStripped())
410     Операция — Ar << S.BaseVertexIndex
413   Если (!StripFlags.IsEditorDataStripped() && !(Ar.IsFilterEditorOnly() && Ar.IsCountingMemory()) && !Ar.IsObjectReferenceCollector())
416     Объявляет — TArray<FLegacyRigidSkinVertex> LegacyRigidVertices;
417     Если (Ar.IsLoading() && Ar.CustomVer(FSkeletalMeshCustomVersion::GUID) < FSkeletalMeshCustomVersion::CombineSoftAndRigidVerts)
419       Операция — Ar << LegacyRigidVertices
422     Операция — Ar << S.SoftVertices
425     Объявляет — const int32 NumRigidVerts = LegacyRigidVertices.Num();
426     Если (NumRigidVerts > 0 && Ar.CustomVer(FSkeletalMeshCustomVersion::GUID) < FSkeletalMeshCustomVersion::CombineSoftAndRigidVerts)
428       Вызывает S.SoftVertices.InsertUninitialized(0, NumRigidVerts)
430       Цикл — for (int32 VertIdx = 0; VertIdx < NumRigidVerts; VertIdx++)
432         Вызывает LegacyRigidVertices[VertIdx].ConvertToSoftVert(S.SoftVertices[VertIdx])
438   Если (Ar.IsLoading() && Ar.CustomVer(FSkeletalMeshCustomVersion::GUID) < FSkeletalMeshCustomVersion::SaveNumVertices)
440     Если (!StripFlags.IsAudioVisualDataStripped())
442       Записывает в S.NumVertices значение S.SoftVertices.Num()
444     Иначе
446       Вызывает UE_LOGF(LogSkeletalMesh, Warning, "Cannot set FSkelMeshSection::NumVertices for older content, loading in non-editor build.")
447       Записывает в S.NumVertices значение 0
451   Если (Ar.IsLoading() && Ar.CustomVer(FAnimObjectVersion::GUID) < FAnimObjectVersion::IncreaseBoneIndexLimitPerChunk)
454     Вызывает S.CalcUse16BitBoneIndex()
455     Вызывает check(!S.bUse16BitBoneIndex)
457   Иначе
459     Операция — Ar << S.bUse16BitBoneIndex
462   Операция — Ar << S.BoneMap
464   Если (Ar.CustomVer(FSkeletalMeshCustomVersion::GUID) >= FSkeletalMeshCustomVersion::SaveNumVertices)
466     Операция — Ar << S.NumVertices
470   Если (Ar.CustomVer(FSkeletalMeshCustomVersion::GUID) < FSkeletalMeshCustomVersion::CombineSoftAndRigidVerts)
472     Объявляет — int32 DummyNumRigidVerts, DummyNumSoftVerts;
473     Операция — Ar << DummyNumRigidVerts
474     Операция — Ar << DummyNumSoftVerts
476     Если (DummyNumRigidVerts + DummyNumSoftVerts != S.SoftVertices.Num())
478       Вызывает UE_LOGF(LogSkeletalMesh, Error, "Legacy NumSoftVerts + NumRigidVerts != SoftVertices.Num()")
482   Операция — Ar << S.MaxBoneInfluences
484   Ветка препроцессора — #if WITH_EDITOR
486     Если (!StripFlags.IsEditorDataStripped() && Ar.IsLoading() && Ar.CustomVer(FSkeletalMeshCustomVersion::GUID) < FSkeletalMeshCustomVersion::RecalcMaxBoneInfluences)
488       Вызывает S.CalcMaxBoneInfluences()
492   Если (Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) < FUE5ReleaseStreamObjectVersion::AddClothMappingLODBias)
494     Объявляет — constexpr int32 ClothLODBias = 0;
495     Вызывает S.ClothMappingDataLODs.SetNum(1)
496     Операция — Ar << S.ClothMappingDataLODs[ClothLODBias]
498   Иначе
500     Операция — Ar << S.ClothMappingDataLODs
504   Если (Ar.CustomVer(FSkeletalMeshCustomVersion::GUID) < FSkeletalMeshCustomVersion::RemoveDuplicatedClothingSections)
506     Объявляет — TArray<FVector> DummyArray;
507     Операция — Ar << DummyArray
508     Операция — Ar << DummyArray
511   Операция — Ar << S.CorrespondClothAssetIndex
513   Если (Ar.CustomVer(FSkeletalMeshCustomVersion::GUID) < FSkeletalMeshCustomVersion::NewClothingSystemAdded)
515     Объявляет — int16 DummyClothAssetSubmeshIndex;
516     Операция — Ar << DummyClothAssetSubmeshIndex
518   Иначе
520     Операция — Ar << S.ClothingData
523   Если (Ar.CustomVer(FOverlappingVerticesCustomVersion::GUID) >= FOverlappingVerticesCustomVersion::DetectOVerlappingVertices)
525     Операция — Ar << S.OverlappingVertices
528   Если (Ar.CustomVer(FReleaseObjectVersion::GUID) >= FReleaseObjectVersion::AddSkeletalMeshSectionDisable)
530     Операция — Ar << S.bDisabled
533   Если (Ar.CustomVer(FSkeletalMeshCustomVersion::GUID) >= FSkeletalMeshCustomVersion::SectionIgnoreByReduceAdded)
535     Операция — Ar << S.GenerateUpToLodIndex
537   Иначе
537     Если (Ar.IsLoading())
539       Записывает в S.GenerateUpToLodIndex значение -1
542   Если (Ar.CustomVer(FEditorObjectVersion::GUID) >= FEditorObjectVersion::SkeletalMeshBuildRefactor)
544     Операция — Ar << S.OriginalDataSectionIndex
545     Операция — Ar << S.ChunkedParentSectionIndex
547   Иначе
547     Если (Ar.IsLoading())
549       Записывает в S.OriginalDataSectionIndex значение INDEX_NONE
550       Записывает в S.ChunkedParentSectionIndex значение INDEX_NONE
552   Возвращает Ar
555 Возвращает Ar
```

<a id="sym-1351151"></a>

## FSkelMeshSection::DeclareCustomVersions

Source/Runtime/Engine/Private/SkeletalMeshLODModel.cpp, строка 558 · function

```
void FSkelMeshSection::DeclareCustomVersions(FArchive & Ar)
```

AST · строки 558–570

```
560 Вызывает Ar.UsingCustomVersion(FEditorObjectVersion::GUID)
561 Вызывает Ar.UsingCustomVersion(FReleaseObjectVersion::GUID)
562 Вызывает Ar.UsingCustomVersion(FRenderingObjectVersion::GUID)
563 Вызывает Ar.UsingCustomVersion(FAnimObjectVersion::GUID)
564 Вызывает Ar.UsingCustomVersion(FSkeletalMeshCustomVersion::GUID)
565 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
566 Вызывает Ar.UsingCustomVersion(FRecomputeTangentCustomVersion::GUID)
567 Вызывает Ar.UsingCustomVersion(FOverlappingVerticesCustomVersion::GUID)
568 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
569 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
```

<a id="sym-1351152"></a>

## operator <<

Source/Runtime/Engine/Private/SkeletalMeshLODModel.cpp, строка 573 · function

```
FArchive & operator <<(FArchive & Ar,FSkelMeshSourceSectionUserData & S)
```

Границы Ctags · строки 573–615

```
575 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
576 Вызывает Ar.UsingCustomVersion(FRecomputeTangentCustomVersion::GUID)
578 Объявляет — FStripDataFlags StripFlags(Ar);
581 Если (StripFlags.IsEditorDataStripped())
583   Возвращает Ar
586 Операция — Ar << S.bRecomputeTangent
587 Если (Ar.CustomVer(FRecomputeTangentCustomVersion::GUID) >= FRecomputeTangentCustomVersion::RecomputeTangentVertexColorMask)
589   Операция — Ar << S.RecomputeTangentsVertexMaskChannel
591 Иначе
594   Записывает в S.RecomputeTangentsVertexMaskChannel значение ESkinVertexColorChannel::None
597 Операция — Ar << S.bCastShadow
599 Если (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) >= FUE5MainStreamObjectVersion::SkelMeshSectionVisibleInRayTracingFlagAdded)
601   Операция — Ar << S.bVisibleInRayTracing
603 Иначе
606   Записывает в S.bVisibleInRayTracing значение true
609 Операция — Ar << S.bDisabled
610 Операция — Ar << S.GenerateUpToLodIndex
611 Операция — Ar << S.CorrespondClothAssetIndex
612 Операция — Ar << S.ClothingData
614 Возвращает Ar
```

<a id="sym-1351153"></a>

## FLegacySkelMeshChunk::FLegacySkelMeshChunk

Source/Runtime/Engine/Private/SkeletalMeshLODModel.cpp, строка 633 · function

```
FLegacySkelMeshChunk::FLegacySkelMeshChunk()
```

AST · строки 633–638

```
634 Инициализирует — : BaseVertexIndex(0) , MaxBoneInfluences(4) , CorrespondClothAssetIndex(INDEX_NONE) , ClothAssetSubmeshIndex(INDEX_NONE)
638 Пустое тело функции.
```

<a id="sym-1351154"></a>

## FLegacySkelMeshChunk::CopyToSection

Source/Runtime/Engine/Private/SkeletalMeshLODModel.cpp, строка 640 · function

```
void FLegacySkelMeshChunk::CopyToSection(FSkelMeshSection & Section)
```

AST · строки 640–652

```
642 Записывает в Section.BaseVertexIndex значение BaseVertexIndex
643 Записывает в Section.SoftVertices значение SoftVertices
645 Объявляет — constexpr int32 ClothLODBias = 0;
646 Вызывает Section.ClothMappingDataLODs.SetNum(1)
647 Записывает в Section.ClothMappingDataLODs[ClothLODBias] значение ApexClothMappingData
649 Записывает в Section.BoneMap значение BoneMap
650 Записывает в Section.MaxBoneInfluences значение MaxBoneInfluences
651 Записывает в Section.CorrespondClothAssetIndex значение CorrespondClothAssetIndex
```

<a id="sym-1351155"></a>

## operator <<

Source/Runtime/Engine/Private/SkeletalMeshLODModel.cpp, строка 655 · function

```
FArchive & operator <<(FArchive & Ar,FLegacySkelMeshChunk & C)
```

Границы Ctags · строки 655–715

```
657 Объявляет — FStripDataFlags StripFlags(Ar);
659 Если (!StripFlags.IsAudioVisualDataStripped())
662   Операция — Ar << C.BaseVertexIndex
664 Если (!StripFlags.IsEditorDataStripped())
667   Объявляет — TArray<FLegacyRigidSkinVertex> LegacyRigidVertices;
668   Если (Ar.IsLoading() && Ar.CustomVer(FSkeletalMeshCustomVersion::GUID) < FSkeletalMeshCustomVersion::CombineSoftAndRigidVerts)
670     Операция — Ar << LegacyRigidVertices
673   Операция — Ar << C.SoftVertices
676   Объявляет — const int32 NumRigidVerts = LegacyRigidVertices.Num();
677   Если (NumRigidVerts > 0 && Ar.CustomVer(FSkeletalMeshCustomVersion::GUID) < FSkeletalMeshCustomVersion::CombineSoftAndRigidVerts)
679     Вызывает C.SoftVertices.InsertUninitialized(0, NumRigidVerts)
681     Цикл — for (int32 VertIdx = 0; VertIdx < NumRigidVerts; VertIdx++)
683       Вызывает LegacyRigidVertices[VertIdx].ConvertToSoftVert(C.SoftVertices[VertIdx])
687 Операция — Ar << C.BoneMap
690 Если (Ar.CustomVer(FSkeletalMeshCustomVersion::GUID) < FSkeletalMeshCustomVersion::CombineSoftAndRigidVerts)
692   Объявляет — int32 DummyNumRigidVerts, DummyNumSoftVerts;
693   Операция — Ar << DummyNumRigidVerts
694   Операция — Ar << DummyNumSoftVerts
696   Если (DummyNumRigidVerts + DummyNumSoftVerts != C.SoftVertices.Num())
698     Вызывает UE_LOGF(LogSkeletalMesh, Error, "Legacy NumSoftVerts + NumRigidVerts != SoftVertices.Num()")
702 Операция — Ar << C.MaxBoneInfluences
705 Если (Ar.UEVer() >= VER_UE4_APEX_CLOTH)
707   Операция — Ar << C.ApexClothMappingData
708   Операция — Ar << C.PhysicalMeshVertices
709   Операция — Ar << C.PhysicalMeshNormals
710   Операция — Ar << C.CorrespondClothAssetIndex
711   Операция — Ar << C.ClothAssetSubmeshIndex
714 Возвращает Ar
```

<a id="sym-1351156"></a>

## FSkeletalMeshLODModel::Serialize

Source/Runtime/Engine/Private/SkeletalMeshLODModel.cpp, строка 718 · function

```
void FSkeletalMeshLODModel::Serialize(FArchive & Ar,UObject * Owner,int32 Idx)
```

AST · строки 718–976

```
720 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FSkeletalMeshLODModel::Serialize"), STAT_SkeletalMeshLODModel_Serialize, STATGROUP_LoadTime)
722 Объявляет — const uint8 LodAdjacencyStripFlag = 1;
723 Объявляет — FStripDataFlags StripFlags(Ar, Ar.IsCooking() ? LodAdjacencyStripFlag : 0);
725 Вызывает Ar.UsingCustomVersion(FSkeletalMeshCustomVersion::GUID)
726 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
727 Вызывает Ar.UsingCustomVersion(FEditorObjectVersion::GUID)
728 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
729 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
731 Если (StripFlags.IsAudioVisualDataStripped())
733   Объявляет — TArray<FSkelMeshSection> TempSections;
734   Операция — Ar << TempSections
736   Если (Ar.CustomVer(FEditorObjectVersion::GUID) >= FEditorObjectVersion::SkeletalMeshBuildRefactor)
738     Объявляет — TMap<int32, FSkelMeshSourceSectionUserData> TempUserSectionsData;
739     Операция — Ar << TempUserSectionsData
743   Если (Ar.IsLoading() && Ar.CustomVer(FSkeletalMeshCustomVersion::GUID) < FSkeletalMeshCustomVersion::SplitModelAndRenderData)
745     Объявляет — FMultiSizeIndexContainer TempMultiSizeIndexContainer;
746     Вызывает TempMultiSizeIndexContainer.Serialize(Ar, false)
748   Иначе
750     Объявляет — TArray<int32> DummyIndexBuffer;
751     Операция — Ar << DummyIndexBuffer
754   Объявляет — TArray<FBoneIndexType> TempActiveBoneIndices;
755   Операция — Ar << TempActiveBoneIndices
757   Если (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) >= FUE5MainStreamObjectVersion::SkeletalMeshLODModelMeshInfo)
759     Объявляет — TArray<FSkelMeshImportedMeshInfo> TempMeshInfos;
760     Операция — Ar << TempMeshInfos
763 Иначе
765   Операция — Ar << Sections
767   Если (!StripFlags.IsEditorDataStripped() && Ar.CustomVer(FEditorObjectVersion::GUID) >= FEditorObjectVersion::SkeletalMeshBuildRefactor)
770     Операция — Ar << UserSectionsData
774   Если (Ar.IsLoading() && Ar.CustomVer(FSkeletalMeshCustomVersion::GUID) < FSkeletalMeshCustomVersion::SplitModelAndRenderData)
776     Объявляет — FMultiSizeIndexContainer TempMultiSizeIndexContainer;
777     Вызывает TempMultiSizeIndexContainer.Serialize(Ar, false)
780     Если (!StripFlags.IsEditorDataStripped())
782       Вызывает TempMultiSizeIndexContainer.GetIndexBuffer(IndexBuffer)
786   Иначе
786     Если (!StripFlags.IsEditorDataStripped())
788       Операция — Ar << IndexBuffer
791   Операция — Ar << ActiveBoneIndices
794   Если (!StripFlags.IsEditorDataStripped() && Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) >= FUE5MainStreamObjectVersion::SkeletalMeshLODModelMeshInfo)
796     Операция — Ar << ImportedMeshInfos
801 Если (Ar.IsLoading() && Ar.CustomVer(FSkeletalMeshCustomVersion::GUID) < FSkeletalMeshCustomVersion::CombineSectionWithChunk)
803   Объявляет — TArray<FLegacySkelMeshChunk> LegacyChunks;
805   Операция — Ar << LegacyChunks
807   Вызывает check(LegacyChunks.Num() == Sections.Num())
808   Цикл — for (int32 ChunkIdx = 0; ChunkIdx < LegacyChunks.Num(); ChunkIdx++)
810     Объявляет — FSkelMeshSection& Section = Sections[ChunkIdx];
812     Вызывает LegacyChunks[ChunkIdx].CopyToSection(Section)
815     Если (!StripFlags.IsAudioVisualDataStripped())
817       Записывает в Section.NumVertices значение Section.SoftVertices.Num()
819     Иначе
821       Вызывает UE_LOGF(LogSkeletalMesh, Warning, "Cannot set FSkelMeshSection::NumVertices for older content, loading in non-editor build.")
822       Записывает в Section.NumVertices значение 0
829 Объявляет — uint32 LegacySize = 0;
830 Операция — Ar << LegacySize
833 Если (!StripFlags.IsAudioVisualDataStripped())
835   Операция — Ar << NumVertices
837 Операция — Ar << RequiredBones
839 Если (!StripFlags.IsEditorDataStripped())
841   Если (Ar.IsLoading() && Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) < FUE5ReleaseStreamObjectVersion::RemoveSkeletalMeshLODModelBulkDatas)
843     Вызывает RawPointIndices_DEPRECATED.Serialize(Ar, Owner)
844     Если (RawPointIndices_DEPRECATED.GetBulkDataSize())
846       Если (!RawPointIndices_DEPRECATED.IsBulkDataLoaded())
848         Вызывает RawPointIndices_DEPRECATED.LoadBulkDataWithFileReader()
851       Вызывает RawPointIndices2.Empty(RawPointIndices_DEPRECATED.GetElementCount())
852       Вызывает RawPointIndices2.AddUninitialized(RawPointIndices_DEPRECATED.GetElementCount())
853       Вызывает FMemory::Memcpy(RawPointIndices2.GetData(), RawPointIndices_DEPRECATED.Lock(LOCK_READ_ONLY), RawPointIndices_DEPRECATED.GetBulkDataSize())
854       Вызывает RawPointIndices_DEPRECATED.Unlock()
856     Вызывает RawPointIndices_DEPRECATED.RemoveBulkData()
858   Иначе
860     Операция — Ar << RawPointIndices2
862   Если (Ar.IsLoading() && (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::NewSkeletalMeshImporterWorkflow) && (Ar.CustomVer(FEditorObjectVersion::GUID) < FEditorObjectVersion::SkeletalMeshMoveEditorSourceDataToPrivateAsset))
866     Вызывает RawSkeletalMeshBulkData_DEPRECATED.Serialize(Ar, Owner)
867     Записывает в RawSkeletalMeshBulkDataID значение RawSkeletalMeshBulkData_DEPRECATED.GetIdString()
868     Записывает в bIsBuildDataAvailable значение RawSkeletalMeshBulkData_DEPRECATED.IsBuildDataAvailable()
869     Записывает в bIsRawSkeletalMeshBulkDataEmpty значение RawSkeletalMeshBulkData_DEPRECATED.IsEmpty()
871   Если (Ar.CustomVer(FEditorObjectVersion::GUID) >= FEditorObjectVersion::SkeletalMeshMoveEditorSourceDataToPrivateAsset)
873     Операция — Ar << RawSkeletalMeshBulkDataID
874     Операция — Ar << bIsBuildDataAvailable
875     Операция — Ar << bIsRawSkeletalMeshBulkDataEmpty
879 Если (StripFlags.IsAudioVisualDataStripped())
881   Объявляет — TArray<int32> TempMeshToImportVertexMap;
882   Операция — Ar << TempMeshToImportVertexMap
884   Объявляет — int32 TempMaxImportVertex;
885   Операция — Ar << TempMaxImportVertex
887 Иначе
889   Операция — Ar << MeshToImportVertexMap
890   Операция — Ar << MaxImportVertex
893 Если (!StripFlags.IsAudioVisualDataStripped())
895   Операция — Ar << NumTexCoords
898   Если (Ar.IsLoading() && Ar.CustomVer(FSkeletalMeshCustomVersion::GUID) < FSkeletalMeshCustomVersion::SplitModelAndRenderData)
900     Объявляет — FDummySkeletalMeshVertexBuffer DummyVertexBuffer;
901     Операция — Ar << DummyVertexBuffer
903     Если (Ar.CustomVer(FSkeletalMeshCustomVersion::GUID) >= FSkeletalMeshCustomVersion::UseSeparateSkinWeightBuffer)
905       Объявляет — FSkinWeightVertexBuffer DummyWeightBuffer;
906       Операция — Ar << DummyWeightBuffer
909     Объявляет — USkeletalMesh* SkelMeshOwner = CastChecked<USkeletalMesh>(Owner);
910     Если (SkelMeshOwner->GetHasVertexColors())
913       Если (Ar.IsLoading() && Ar.CustomVer(FSkeletalMeshCustomVersion::GUID) < FSkeletalMeshCustomVersion::UseSharedColorBufferFormat)
915         Объявляет — TArray<FColor> OldColors;
916         Объявляет — FStripDataFlags LegacyColourStripFlags(Ar, 0, FPackageFileVersion::CreateUE4Version(VER_UE4_STATIC_SKELETAL_MESH_SERIALIZATION_FIX));
917         Вызывает OldColors.BulkSerialize(Ar)
919       Иначе
921         Объявляет — FColorVertexBuffer DummyColorBuffer;
922         Вызывает DummyColorBuffer.Serialize(Ar, false)
924         Объявляет — int32 VertexColorCount = DummyColorBuffer.GetNumVertices();
925         Если (NumVertices == VertexColorCount)
927           Объявляет — TArray<FColor> OutColors;
928           Вызывает DummyColorBuffer.GetVertexColors(OutColors)
929           Объявляет — int32 DummyVertexColorIndex = 0;
930           Цикл — for (int32 SectionIndex = 0; SectionIndex < Sections.Num(); ++SectionIndex)
932             Объявляет — int32 SectionVertexCount = Sections[SectionIndex].GetNumVertices();
933             Объявляет — TArray<FSoftSkinVertex>& SoftVertices = Sections[SectionIndex].SoftVertices;
934             Цикл — for (int32 SectionVertexIndex = 0; SectionVertexIndex < SectionVertexCount; ++SectionVertexIndex)
936               Записывает в SoftVertices[SectionVertexIndex].Color значение OutColors[DummyVertexColorIndex++]
943     Если (!StripFlags.IsClassDataStripped(LodAdjacencyStripFlag))
948       Объявляет — FMultiSizeIndexContainer TempMultiSizeAdjacencyIndexContainer;
949       Вызывает TempMultiSizeAdjacencyIndexContainer.Serialize(Ar, false)
953     Если (Ar.UEVer() >= VER_UE4_APEX_CLOTH && HasClothData())
955       Объявляет — FStripDataFlags StripFlags2(Ar, 0, FPackageFileVersion::CreateUE4Version(VER_UE4_STATIC_SKELETAL_MESH_SERIALIZATION_FIX));
956       Объявляет — TSkeletalMeshVertexData<FMeshToMeshVertData> DummyClothData(true);
958       Если (!StripFlags2.IsAudioVisualDataStripped() || Ar.IsCountingMemory())
960         Вызывает DummyClothData.Serialize(Ar)
962         Если (Ar.CustomVer(FSkeletalMeshCustomVersion::GUID) >= FSkeletalMeshCustomVersion::CompactClothVertexBuffer)
964           Объявляет — TArray<uint64> DummyIndexMapping;
965           Операция — Ar << DummyIndexMapping
972 Если (Ar.CustomVer(FSkeletalMeshCustomVersion::GUID) >= FSkeletalMeshCustomVersion::SkinWeightProfiles)
974   Операция — Ar << SkinWeightProfiles
```

<a id="sym-1351157"></a>

## FSkeletalMeshLODModel::DeclareCustomVersions

Source/Runtime/Engine/Private/SkeletalMeshLODModel.cpp, строка 978 · function

```
void FSkeletalMeshLODModel::DeclareCustomVersions(FArchive & Ar)
```

AST · строки 978–984

```
980 Вызывает Ar.UsingCustomVersion(FSkeletalMeshCustomVersion::GUID)
981 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
982 Вызывает Ar.UsingCustomVersion(FEditorObjectVersion::GUID)
983 Вызывает FSkelMeshSection::DeclareCustomVersions(Ar)
```

<a id="sym-1351158"></a>

## FSkeletalMeshLODModel::GetSectionFromVertexIndex

Source/Runtime/Engine/Private/SkeletalMeshLODModel.cpp, строка 986 · function

```
void FSkeletalMeshLODModel::GetSectionFromVertexIndex(int32 InVertIndex,int32 & OutSectionIndex,int32 & OutVertIndex) const
```

AST · строки 986–1010

```
988 Записывает в OutSectionIndex значение 0
989 Записывает в OutVertIndex значение 0
991 Объявляет — int32 VertCount = 0;
994 Цикл — for (int32 SectionCount = 0; SectionCount < Sections.Num(); SectionCount++)
996   Объявляет — const FSkelMeshSection& Section = Sections[SectionCount];
997   Записывает в OutSectionIndex значение SectionCount
1000   Если (InVertIndex < VertCount + Section.GetNumVertices())
1002     Записывает в OutVertIndex значение InVertIndex - VertCount
1003     Завершает вызов без значения
1005   Обновляет VertCount операцией += с Section.GetNumVertices()
```

<a id="sym-1351159"></a>

## FSkeletalMeshLODModel::GetVertices

Source/Runtime/Engine/Private/SkeletalMeshLODModel.cpp, строка 1012 · function

```
void FSkeletalMeshLODModel::GetVertices(TArray<FSoftSkinVertex> & Vertices,const FSkeletalMeshUnifiedBoneIndices * UnifiedBoneIndices) const
```

AST · строки 1012–1054

```
1014 Вызывает Vertices.Empty(NumVertices)
1015 Вызывает Vertices.AddUninitialized(NumVertices)
1019 Объявляет — int32 TotalSoftVertices = 0;
1020 Цикл — for (int32 SectionIndex = 0; SectionIndex < Sections.Num(); SectionIndex++)
1022   Обновляет TotalSoftVertices операцией += с Sections[SectionIndex].SoftVertices.Num()
1024 Если (TotalSoftVertices != NumVertices)
1028   Вызывает UE_LOGF(LogSkeletalMesh, Fatal, "NumVertices (%i) != TotalSoftVertices (%i)", NumVertices, TotalSoftVertices)
1034 Объявляет — FSoftSkinVertex* DstVertices = (FSoftSkinVertex*)Vertices.GetData();
1036 Перебор — for (const FSkelMeshSection& Section : Sections)
1038   Если (UnifiedBoneIndices && UnifiedBoneIndices->IsValid())
1040     Цикл — for (int32 VertexIndex = 0; VertexIndex < Section.SoftVertices.Num(); ++VertexIndex)
1042       Объявляет — FSoftSkinVertex& DstVertex = DstVertices[VertexIndex];
1043       Записывает в DstVertex значение Section.SoftVertices[VertexIndex]
1044       Вызывает UnifiedBoneIndices->RemapVertex(Section.BoneMap, DstVertex)
1047   Иначе
1049     Вызывает FMemory::Memcpy(DstVertices, Section.SoftVertices.GetData(), Section.SoftVertices.Num() * sizeof(FSoftSkinVertex))
1052   Обновляет DstVertices операцией += с Section.SoftVertices.Num()
```

<a id="sym-1351160"></a>

## FSkeletalMeshLODModel::GetClothMappingData

Source/Runtime/Engine/Private/SkeletalMeshLODModel.cpp, строка 1056 · function

```
void FSkeletalMeshLODModel::GetClothMappingData(TArray<FMeshToMeshVertData> & MappingData,TArray<FClothBufferIndexMapping> & OutClothIndexMapping) const
```

AST · строки 1056–1082

```
1058 Цикл — for (int32 SectionIndex = 0; SectionIndex < Sections.Num(); SectionIndex++)
1060   Объявляет — const FSkelMeshSection& Section = Sections[SectionIndex];
1061   Объявляет — constexpr int32 ClothLODBias = 0;
1062   Если (Section.ClothMappingDataLODs.Num() && Section.ClothMappingDataLODs[ClothLODBias].Num())
1064     Объявляет — FClothBufferIndexMapping ClothBufferIndexMapping;
1065     Записывает в ClothBufferIndexMapping.BaseVertexIndex значение Section.BaseVertexIndex
1066     Записывает в ClothBufferIndexMapping.MappingOffset значение (uint32)MappingData.Num()
1067     Записывает в ClothBufferIndexMapping.LODBiasStride значение (uint32)Section.ClothMappingDataLODs[ClothLODBias].Num()
1069     Вызывает OutClothIndexMapping.Add(ClothBufferIndexMapping)
1072     Перебор — for (const TArray<FMeshToMeshVertData>& ClothMappingDataLOD : Section.ClothMappingDataLODs)
1074       Обновляет MappingData операцией += с ClothMappingDataLOD
1077   Иначе
1079     Вызывает OutClothIndexMapping.Add({ 0, 0, 0 })
```

<a id="sym-1351161"></a>

## FSkeletalMeshLODModel::GetResourceSizeEx

Source/Runtime/Engine/Private/SkeletalMeshLODModel.cpp, строка 1084 · function

```
void FSkeletalMeshLODModel::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize) const
```

AST · строки 1084–1093

```
1086 Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(Sections.GetAllocatedSize())
1087 Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(ActiveBoneIndices.GetAllocatedSize())
1088 Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(RequiredBones.GetAllocatedSize())
1089 Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(IndexBuffer.GetAllocatedSize())
1091 Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(RawPointIndices2.GetAllocatedSize())
1092 Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(MeshToImportVertexMap.GetAllocatedSize())
```

<a id="sym-1351162"></a>

## FSkeletalMeshLODModel::HasClothData

Source/Runtime/Engine/Private/SkeletalMeshLODModel.cpp, строка 1095 · function

```
bool FSkeletalMeshLODModel::HasClothData() const
```

AST · строки 1095–1105

```
1097 Цикл — for (int32 SectionIdx = 0; SectionIdx < Sections.Num(); SectionIdx++)
1099   Если (Sections[SectionIdx].HasClothingData())
1101     Возвращает true
1104 Возвращает false
```

<a id="sym-1351163"></a>

## FSkeletalMeshLODModel::NumNonClothingSections

Source/Runtime/Engine/Private/SkeletalMeshLODModel.cpp, строка 1107 · function

```
int32 FSkeletalMeshLODModel::NumNonClothingSections() const
```

AST · строки 1107–1121

```
1109 Объявляет — const int32 NumSections = Sections.Num();
1110 Объявляет — int32 Count = 0;
1112 Цикл — for (int32 SectionIndex = 0; SectionIndex < NumSections; SectionIndex++)
1114   Если (!Sections[SectionIndex].HasClothingData())
1116     Операция — Count++
1120 Возвращает Count
```

<a id="sym-1351164"></a>

## FSkeletalMeshLODModel::GetNumNonClothingVertices

Source/Runtime/Engine/Private/SkeletalMeshLODModel.cpp, строка 1123 · function

```
int32 FSkeletalMeshLODModel::GetNumNonClothingVertices() const
```

AST · строки 1123–1142

```
1125 Объявляет — int32 NumVerts = 0;
1126 Объявляет — int32 NumSections = Sections.Num();
1128 Цикл — for (int32 i = 0; i < NumSections; i++)
1130   Объявляет — const FSkelMeshSection& Section = Sections[i];
1133   Если (Section.ClothingData.AssetGuid.IsValid())
1135     Переходит к следующей итерации — continue;
1138   Обновляет NumVerts операцией += с Section.SoftVertices.Num()
1141 Возвращает NumVerts
```

<a id="sym-1351165"></a>

## FSkeletalMeshLODModel::GetNonClothVertices

Source/Runtime/Engine/Private/SkeletalMeshLODModel.cpp, строка 1144 · function

```
void FSkeletalMeshLODModel::GetNonClothVertices(TArray<FSoftSkinVertex> & OutVertices,const FSkeletalMeshUnifiedBoneIndices * UnifiedBoneIndices) const
```

AST · строки 1144–1181

```
1147 Объявляет — int32 NumSections = Sections.Num();
1150 Объявляет — int32 NumVertsToCopy = GetNumNonClothingVertices();
1152 Вызывает OutVertices.Empty(NumVertsToCopy)
1153 Вызывает OutVertices.AddUninitialized(NumVertsToCopy)
1157 Объявляет — FSoftSkinVertex* DstVertices = (FSoftSkinVertex*)OutVertices.GetData();
1158 Перебор — for (const FSkelMeshSection& Section : Sections)
1160   Если (Section.ClothingData.AssetGuid.IsValid())
1162     Переходит к следующей итерации — continue;
1165   Если (UnifiedBoneIndices && UnifiedBoneIndices->IsValid())
1167     Цикл — for (int32 VertexIndex = 0; VertexIndex < Section.SoftVertices.Num(); ++VertexIndex)
1169       Объявляет — FSoftSkinVertex& DstVertex = DstVertices[VertexIndex];
1170       Записывает в DstVertex значение Section.SoftVertices[VertexIndex]
1171       Вызывает UnifiedBoneIndices->RemapVertex(Section.BoneMap, DstVertex)
1174   Иначе
1176     Вызывает FMemory::Memcpy(DstVertices, Section.SoftVertices.GetData(), Section.SoftVertices.Num() * sizeof(FSoftSkinVertex))
1179   Обновляет DstVertices операцией += с Section.SoftVertices.Num()
```

<a id="sym-1351166"></a>

## FSkeletalMeshLODModel::GetMaxBoneInfluences

Source/Runtime/Engine/Private/SkeletalMeshLODModel.cpp, строка 1183 · function

```
int32 FSkeletalMeshLODModel::GetMaxBoneInfluences() const
```

AST · строки 1183–1192

```
1185 Объявляет — int32 NumBoneInfluences = 0;
1186 Цикл — for (int32 SectionIdx = 0; SectionIdx < Sections.Num(); ++SectionIdx)
1188   Записывает в NumBoneInfluences значение FMath::Max(NumBoneInfluences, Sections[SectionIdx].GetMaxBoneInfluences())
1191 Возвращает NumBoneInfluences
```

<a id="sym-1351167"></a>

## FSkeletalMeshLODModel::DoSectionsUse16BitBoneIndex

Source/Runtime/Engine/Private/SkeletalMeshLODModel.cpp, строка 1194 · function

```
bool FSkeletalMeshLODModel::DoSectionsUse16BitBoneIndex() const
```

AST · строки 1194–1205

```
1196 Цикл — for (int32 SectionIdx = 0; SectionIdx < Sections.Num(); ++SectionIdx)
1198   Если (Sections[SectionIdx].Use16BitBoneIndex())
1200     Возвращает true
1204 Возвращает false
```

<a id="sym-1351168"></a>

## FSkeletalMeshLODModel::SyncronizeUserSectionsDataArray

Source/Runtime/Engine/Private/SkeletalMeshLODModel.cpp, строка 1207 · function

```
void FSkeletalMeshLODModel::SyncronizeUserSectionsDataArray(bool bResetNonUsedSection)
```

AST · строки 1207–1250

```
1209 Объявляет — int32 SectionNum = Sections.Num();
1210 Цикл — for (int32 SectionIndex = 0; SectionIndex < SectionNum; ++SectionIndex)
1212   Объявляет — FSkelMeshSection& Section = Sections[SectionIndex];
1213   Объявляет — FSkelMeshSourceSectionUserData& SectionUserData = UserSectionsData.FindOrAdd(Section.OriginalDataSectionIndex);
1214   Записывает в Section.bCastShadow значение SectionUserData.bCastShadow
1215   Записывает в Section.bVisibleInRayTracing значение SectionUserData.bVisibleInRayTracing
1216   Записывает в Section.bRecomputeTangent значение SectionUserData.bRecomputeTangent
1217   Записывает в Section.RecomputeTangentsVertexMaskChannel значение SectionUserData.RecomputeTangentsVertexMaskChannel
1218   Записывает в Section.bDisabled значение SectionUserData.bDisabled
1219   Записывает в Section.GenerateUpToLodIndex значение SectionUserData.GenerateUpToLodIndex
1220   Записывает в Section.CorrespondClothAssetIndex значение SectionUserData.CorrespondClothAssetIndex
1221   Записывает в Section.ClothingData.AssetGuid значение SectionUserData.ClothingData.AssetGuid
1222   Записывает в Section.ClothingData.AssetLodIndex значение SectionUserData.ClothingData.AssetLodIndex
1226 Если (bResetNonUsedSection)
1229   Вызывает UserSectionsData.Reset()
1230   Цикл — for (int32 SectionIndex = 0; SectionIndex < SectionNum; ++SectionIndex)
1232     Объявляет — FSkelMeshSection& Section = Sections[SectionIndex];
1234     Если (Section.ChunkedParentSectionIndex != INDEX_NONE)
1236       Переходит к следующей итерации — continue;
1238     Объявляет — FSkelMeshSourceSectionUserData& SectionUserData = UserSectionsData.FindOrAdd(Section.OriginalDataSectionIndex);
1239     Записывает в SectionUserData.bCastShadow значение Section.bCastShadow
1240     Записывает в SectionUserData.bVisibleInRayTracing значение Section.bVisibleInRayTracing
1241     Записывает в SectionUserData.bRecomputeTangent значение Section.bRecomputeTangent
1242     Записывает в SectionUserData.RecomputeTangentsVertexMaskChannel значение Section.RecomputeTangentsVertexMaskChannel
1243     Записывает в SectionUserData.bDisabled значение Section.bDisabled
1244     Записывает в SectionUserData.GenerateUpToLodIndex значение Section.GenerateUpToLodIndex
1245     Записывает в SectionUserData.CorrespondClothAssetIndex значение Section.CorrespondClothAssetIndex
1246     Записывает в SectionUserData.ClothingData.AssetGuid значение Section.ClothingData.AssetGuid
1247     Записывает в SectionUserData.ClothingData.AssetLodIndex значение Section.ClothingData.AssetLodIndex
```

<a id="sym-1351169"></a>

## FSkeletalMeshLODModel::GetLODModelDeriveDataKey

Source/Runtime/Engine/Private/SkeletalMeshLODModel.cpp, строка 1252 · function

```
FString FSkeletalMeshLODModel::GetLODModelDeriveDataKey() const
```

AST · строки 1252–1279

```
1254 Объявляет — FString KeySuffix = "LODMODEL";
1256 Объявляет — TArray<uint8> ByteData;
1257 Объявляет — FMemoryWriter Ar(ByteData, true);
1260 Объявляет — FString BulkDatIDString = RawSkeletalMeshBulkDataID;
1261 Операция — Ar << BulkDatIDString
1262 Объявляет — int32 UserSectionCount = UserSectionsData.Num();
1263 Операция — Ar << UserSectionCount
1264 Перебор — for (auto Kvp : UserSectionsData)
1266   Операция — Ar << Kvp.Key
1267   Операция — Ar << Kvp.Value
1270 Объявляет — FSHA1 Sha;
1271 Вызывает Sha.Update(ByteData.GetData(), ByteData.Num() * ByteData.GetTypeSize())
1272 Вызывает Sha.Final()
1274 Объявляет — uint32 Hash[5];
1275 Вызывает Sha.GetHash((uint8*)Hash)
1276 Обновляет KeySuffix операцией += с FGuid(Hash[0] ^ Hash[4], Hash[1], Hash[2], Hash[3]).ToString(EGuidFormats::Digits)
1278 Возвращает KeySuffix
```

<a id="sym-1351170"></a>

## FSkeletalMeshLODModel::UpdateChunkedSectionInfo

Source/Runtime/Engine/Private/SkeletalMeshLODModel.cpp, строка 1281 · function

```
void FSkeletalMeshLODModel::UpdateChunkedSectionInfo(const FString & SkeletalMeshName)
```

AST · строки 1281–1341

```
1283 Объявляет — int32 LODModelSectionNum = Sections.Num();
1285 Объявляет — int32 LastMaterialIndex = INDEX_NONE;
1286 Объявляет — int32 LastOriginalDataSectionIndex = INDEX_NONE;
1287 Объявляет — int32 CurrentParentChunkIndex = INDEX_NONE;
1288 Объявляет — int32 OriginalIndex = 0;
1290 Цикл — for (int32 LODModelSectionIndex = 0; LODModelSectionIndex < LODModelSectionNum; ++LODModelSectionIndex)
1292   Объявляет — FSkelMeshSection& Section = Sections[LODModelSectionIndex];
1295   Объявляет — const bool bIsOldChunkingSection = LastOriginalDataSectionIndex != INDEX_NONE && Section.OriginalDataSectionIndex == LastOriginalDataSectionIndex;
1297   Если (bIsOldChunkingSection && Section.MaterialIndex == LastMaterialIndex && !Section.ClothingData.AssetGuid.IsValid())
1299     Записывает в Section.ChunkedParentSectionIndex значение CurrentParentChunkIndex
1300     Записывает в Section.OriginalDataSectionIndex значение Sections[CurrentParentChunkIndex].OriginalDataSectionIndex
1302     Объявляет — FSkelMeshSourceSectionUserData& SectionUserData = UserSectionsData.FindOrAdd(Section.OriginalDataSectionIndex);
1303     Записывает в Section.bDisabled значение SectionUserData.bDisabled
1304     Записывает в Section.bCastShadow значение SectionUserData.bCastShadow
1305     Записывает в Section.bVisibleInRayTracing значение SectionUserData.bVisibleInRayTracing
1306     Записывает в Section.bRecomputeTangent значение SectionUserData.bRecomputeTangent
1307     Записывает в Section.RecomputeTangentsVertexMaskChannel значение SectionUserData.RecomputeTangentsVertexMaskChannel
1308     Записывает в Section.GenerateUpToLodIndex значение SectionUserData.GenerateUpToLodIndex
1310     Записывает в Section.CorrespondClothAssetIndex значение INDEX_NONE
1311     Записывает в Section.ClothingData.AssetGuid значение FGuid()
1312     Записывает в Section.ClothingData.AssetLodIndex значение INDEX_NONE
1314   Иначе
1316     Записывает в CurrentParentChunkIndex значение LODModelSectionIndex
1317     Объявляет — FSkelMeshSourceSectionUserData& SectionUserData = UserSectionsData.FindOrAdd(OriginalIndex);
1318     Записывает в SectionUserData.bDisabled значение Section.bDisabled
1319     Записывает в SectionUserData.bCastShadow значение Section.bCastShadow
1320     Записывает в SectionUserData.bVisibleInRayTracing значение Section.bVisibleInRayTracing
1321     Записывает в SectionUserData.bRecomputeTangent значение Section.bRecomputeTangent
1322     Записывает в SectionUserData.RecomputeTangentsVertexMaskChannel значение Section.RecomputeTangentsVertexMaskChannel
1323     Записывает в SectionUserData.GenerateUpToLodIndex значение Section.GenerateUpToLodIndex
1325     Если (Section.CorrespondClothAssetIndex < -1)
1327       Записывает в Section.CorrespondClothAssetIndex значение INDEX_NONE
1330     Записывает в SectionUserData.CorrespondClothAssetIndex значение Section.CorrespondClothAssetIndex
1331     Записывает в SectionUserData.ClothingData.AssetGuid значение Section.ClothingData.AssetGuid
1332     Записывает в SectionUserData.ClothingData.AssetLodIndex значение Section.ClothingData.AssetLodIndex
1334     Записывает в Section.OriginalDataSectionIndex значение OriginalIndex++
1335     Записывает в Section.ChunkedParentSectionIndex значение INDEX_NONE
1338   Записывает в LastMaterialIndex значение Section.MaterialIndex
1339   Записывает в LastOriginalDataSectionIndex значение Section.OriginalDataSectionIndex
```

<a id="sym-1351171"></a>

## FSkeletalMeshLODModel::CopyStructure

Source/Runtime/Engine/Private/SkeletalMeshLODModel.cpp, строка 1343 · function

```
void FSkeletalMeshLODModel::CopyStructure(FSkeletalMeshLODModel * Destination,const FSkeletalMeshLODModel * Source)
```

AST · строки 1343–1360

```
1346 Вызывает check(Source)
1347 Вызывает check(Destination)
1348 Вызывает check(Source->BulkDataReadMutex)
1349 Вызывает check(Destination->BulkDataReadMutex)
1351 Объявляет — FScopeLock LockSource(Source->BulkDataReadMutex);
1352 Объявляет — FScopeLock LockDestination(Destination->BulkDataReadMutex);
1354 Объявляет — FCriticalSection* DestinationBulkDataReadMutex = Destination->BulkDataReadMutex;
1356 Записывает в *Destination значение *Source
1359 Записывает в Destination->BulkDataReadMutex значение DestinationBulkDataReadMutex
```

<a id="sym-1351172"></a>

## FSkeletalMeshLODModel::GetMeshDescription

Source/Runtime/Engine/Private/SkeletalMeshLODModel.cpp, строка 1363 · function

```
void FSkeletalMeshLODModel::GetMeshDescription(const USkeletalMesh * InSkeletalMesh,const int32 InLODIndex,FMeshDescription & OutMeshDescription) const
```

AST · строки 1363–1689

```
1365 Объявляет — using UE::AnimationCore::FBoneWeights;
1367 Вызывает OutMeshDescription.Empty()
1369 Объявляет — FSkeletalMeshAttributes MeshAttributes(OutMeshDescription);
1372 Вызывает MeshAttributes.Register()
1374 Объявляет — TVertexAttributesRef<FVector3f> VertexPositions = MeshAttributes.GetVertexPositions();
1375 Объявляет — FSkinWeightsVertexAttributesRef VertexSkinWeights = MeshAttributes.GetVertexSkinWeights();
1376 Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceNormals = MeshAttributes.GetVertexInstanceNormals();
1377 Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceTangents = MeshAttributes.GetVertexInstanceTangents();
1378 Объявляет — TVertexInstanceAttributesRef<float> VertexInstanceBinormalSigns = MeshAttributes.GetVertexInstanceBinormalSigns();
1379 Объявляет — TVertexInstanceAttributesRef<FVector4f> VertexInstanceColors = MeshAttributes.GetVertexInstanceColors();
1380 Объявляет — TVertexInstanceAttributesRef<FVector2f> VertexInstanceUVs = MeshAttributes.GetVertexInstanceUVs();
1382 Объявляет — TPolygonGroupAttributesRef<FName> PolygonGroupMaterialSlotNames = MeshAttributes.GetPolygonGroupMaterialSlotNames();
1384 Объявляет — FSkeletalMeshAttributes::FBoneNameAttributesRef BoneNames = MeshAttributes.GetBoneNames();
1385 Объявляет — FSkeletalMeshAttributes::FBoneParentIndexAttributesRef BoneParentIndices = MeshAttributes.GetBoneParentIndices();
1386 Объявляет — FSkeletalMeshAttributes::FBonePoseAttributesRef BonePoses = MeshAttributes.GetBonePoses();
1390 Объявляет — const bool bMorphTargetIncludeNormals = (RawPointIndices2.Num() == IndexBuffer.Num() && MeshToImportVertexMap.IsEmpty());
1392 Объявляет — TArray<TPair<FName, const FMorphTargetLODModel*>> MorphTargets;
1393 Перебор — for (UMorphTarget* MorphTargetSource: InSkeletalMesh->GetMorphTargets())
1395   Если (!MorphTargetSource->HasDataForLOD(InLODIndex))
1397     Переходит к следующей итерации — continue;
1400   Объявляет — FName Name = MorphTargetSource->GetFName();
1401   Если (Name.IsNone())
1403     Записывает в Name значение TEXT("Unnamed")
1406   Вызывает MorphTargets.Emplace(Name, &MorphTargetSource->GetMorphLODModels()[InLODIndex])
1407   Вызывает MeshAttributes.RegisterMorphTargetAttribute(Name, bMorphTargetIncludeNormals)
1410 Перебор — for (const TPair<FName, FImportedSkinWeightProfileData>& SkinWeightProfileInfo: SkinWeightProfiles)
1412   Вызывает MeshAttributes.RegisterSkinWeightAttribute(SkinWeightProfileInfo.Key)
1415 Объявляет — const int32 NumTriangles = IndexBuffer.Num() / 3;
1417 Объявляет — const FReferenceSkeleton& RefSkeleton = InSkeletalMesh->GetRefSkeleton();
1418 Объявляет — const int NumBones = RefSkeleton.GetRawBoneNum();
1420 Вызывает OutMeshDescription.ReserveNewPolygonGroups(Sections.Num())
1421 Вызывает OutMeshDescription.ReserveNewPolygons(NumTriangles)
1422 Вызывает OutMeshDescription.ReserveNewTriangles(NumTriangles)
1423 Вызывает OutMeshDescription.ReserveNewVertexInstances(NumTriangles * 3)
1424 Вызывает OutMeshDescription.ReserveNewVertices(static_cast<int32>(NumVertices))
1425 Вызывает MeshAttributes.ReserveNewBones(NumBones)
1429 Объявляет — TArray<int32> SourceToTargetVertexMap;
1431 Объявляет — int32 TargetVertexCount = 0;
1433 Если (RawPointIndices2.Num() == NumVertices)
1435   Вызывает SourceToTargetVertexMap.Reserve(RawPointIndices2.Num())
1437   Перебор — for (const uint32 VertexIndex: RawPointIndices2)
1439     Вызывает SourceToTargetVertexMap.Add(VertexIndex)
1440     Записывает в TargetVertexCount значение FMath::Max(TargetVertexCount, static_cast<int32>(VertexIndex))
1443   Обновляет TargetVertexCount операцией += с 1
1445 Иначе
1447   Вызывает SourceToTargetVertexMap.Reserve(NumVertices)
1448   Цикл — for (uint32 Index = 0; Index < NumVertices; Index++)
1450     Вызывает SourceToTargetVertexMap.Add(Index)
1452   Записывает в TargetVertexCount значение NumVertices
1455 Объявляет — TArray<FVertexID> VertexIDs;
1456 Вызывает VertexIDs.Reserve(TargetVertexCount)
1457 Цикл — for (int32 VertexIndex = 0; VertexIndex < TargetVertexCount; VertexIndex++)
1459   Вызывает VertexIDs.Add(OutMeshDescription.CreateVertex())
1463 Объявляет — TMultiMap<int32, FVertexInstanceID> SourceVertexToVertexInstanceMap;
1464 Если (bMorphTargetIncludeNormals)
1466   Вызывает SourceVertexToVertexInstanceMap.Reserve(IndexBuffer.Num())
1470 Вызывает VertexInstanceUVs.SetNumChannels(static_cast<int32>(NumTexCoords))
1471 Вызывает OutMeshDescription.SetNumUVChannels(static_cast<int32>(NumTexCoords))
1473 Объявляет — const TArray<FSkeletalMaterial>& Materials = InSkeletalMesh->GetMaterials();
1474 Объявляет — const bool bHasVertexColors = EnumHasAllFlags(InSkeletalMesh->GetVertexBufferFlags(), ESkeletalMeshVertexFlags::HasVertexColors);
1476 Объявляет — TSet<int32> ProcessedTargetVertex;
1477 Вызывает ProcessedTargetVertex.Reserve(TargetVertexCount)
1480 Цикл — for (int32 SectionIndex = 0; SectionIndex < Sections.Num(); SectionIndex++)
1482   Объявляет — const FSkelMeshSection& Section = Sections[SectionIndex];
1485   Объявляет — const TArray<FSoftSkinVertex>& SourceVertices = Section.SoftVertices;
1486   Цикл — for (int32 VertexIndex = 0; VertexIndex < SourceVertices.Num(); VertexIndex++)
1488     Объявляет — const int32 SourceVertexIndex = VertexIndex + Section.BaseVertexIndex;
1489     Объявляет — const int32 TargetVertexIndex = SourceToTargetVertexMap[SourceVertexIndex];
1491     Если (ProcessedTargetVertex.Contains(TargetVertexIndex))
1493       Переходит к следующей итерации — continue;
1495     Вызывает ProcessedTargetVertex.Add(TargetVertexIndex)
1497     Объявляет — const FVertexID VertexID = VertexIDs[TargetVertexIndex];
1499     Вызывает VertexPositions.Set(VertexID, SourceVertices[VertexIndex].Position)
1502     Объявляет — FBoneIndexType InfluenceBones[MAX_TOTAL_INFLUENCES];
1504     Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < MAX_TOTAL_INFLUENCES && SourceVertices[VertexIndex].InfluenceWeights[InfluenceIndex]; InfluenceIndex++)
1506       Объявляет — const int32 BoneId = SourceVertices[VertexIndex].InfluenceBones[InfluenceIndex];
1508       Записывает в InfluenceBones[InfluenceIndex] значение Section.BoneMap[BoneId]
1511     Вызывает VertexSkinWeights.Set(VertexID, FBoneWeights::Create(InfluenceBones, SourceVertices[VertexIndex].InfluenceWeights))
1515   Объявляет — const FPolygonGroupID PolygonGroupID(Section.MaterialIndex);
1517   Если (!OutMeshDescription.IsPolygonGroupValid(PolygonGroupID))
1519     Вызывает OutMeshDescription.CreatePolygonGroupWithID(PolygonGroupID)
1522   Если (ensure(Materials.IsValidIndex(Section.MaterialIndex)))
1524     Вызывает PolygonGroupMaterialSlotNames.Set(PolygonGroupID, Materials[Section.MaterialIndex].ImportedMaterialSlotName)
1527   Цикл — for (int32 TriangleID = 0; TriangleID < int32(Section.NumTriangles); TriangleID++)
1529     Объявляет — const int32 VertexIndexBase = TriangleID * 3 + Section.BaseIndex;
1531     Объявляет — TArray<FVertexInstanceID> TriangleVertexInstanceIDs;
1532     Вызывает TriangleVertexInstanceIDs.SetNum(3)
1534     Цикл — for (int32 Corner = 0; Corner < 3; Corner++)
1536       Объявляет — const int32 SourceVertexIndex = IndexBuffer[VertexIndexBase + Corner];
1537       Объявляет — const int32 TargetVertexIndex = SourceToTargetVertexMap[SourceVertexIndex];
1539       Объявляет — const FVertexID VertexID = VertexIDs[TargetVertexIndex];
1540       Объявляет — const FVertexInstanceID VertexInstanceID = OutMeshDescription.CreateVertexInstance(VertexID);
1542       Если (bMorphTargetIncludeNormals)
1544         Вызывает SourceVertexToVertexInstanceMap.Add(SourceVertexIndex, VertexInstanceID)
1547       Объявляет — const FSoftSkinVertex& SourceVertex = SourceVertices[SourceVertexIndex - Section.BaseVertexIndex];
1549       Вызывает VertexInstanceNormals.Set(VertexInstanceID, SourceVertex.TangentZ)
1550       Вызывает VertexInstanceTangents.Set(VertexInstanceID, SourceVertex.TangentX)
1551       Вызывает VertexInstanceBinormalSigns.Set(VertexInstanceID, FMatrix44f( SourceVertex.TangentX.GetSafeNormal(), SourceVertex.TangentY.GetSafeNormal(), FVector3f(SourceVertex.TangentZ.GetSafeNormal()), FVector3f::ZeroVector).Determinant() < 0.0f ? -1.0f : +1.0f)
1557       Цикл — for (int32 UVIndex = 0; UVIndex < static_cast<int32>(NumTexCoords); UVIndex++)
1559         Вызывает VertexInstanceUVs.Set(VertexInstanceID, UVIndex, SourceVertex.UVs[UVIndex])
1562       Если (bHasVertexColors)
1564         Вызывает VertexInstanceColors.Set(VertexInstanceID, FVector4f(SourceVertex.Color.ReinterpretAsLinear()))
1567       Записывает в TriangleVertexInstanceIDs[Corner] значение VertexInstanceID
1570     Вызывает OutMeshDescription.CreateTriangle(PolygonGroupID, TriangleVertexInstanceIDs)
1575 Перебор — for (TPair<FName, const FMorphTargetLODModel*>& MorphSource: MorphTargets)
1577   Объявляет — TVertexAttributesRef<FVector3f> PositionDelta = MeshAttributes.GetVertexMorphPositionDelta(MorphSource.Key);
1578   Объявляет — TVertexInstanceAttributesRef<FVector3f> NormalDelta = MeshAttributes.GetVertexInstanceMorphNormalDelta(MorphSource.Key);
1579   Объявляет — TArray<FVertexInstanceID> VertexInstanceIDs;
1581   Перебор — for (const FMorphTargetDelta& Delta: MorphSource.Value->Vertices)
1583     Если (SourceToTargetVertexMap.IsValidIndex(Delta.SourceIdx))
1585       Объявляет — const int32 TargetVertexIndex = SourceToTargetVertexMap[Delta.SourceIdx];
1586       Объявляет — const FVertexID VertexID = VertexIDs[TargetVertexIndex];
1588       Вызывает PositionDelta.Set(VertexID, Delta.PositionDelta)
1590       Если (bMorphTargetIncludeNormals)
1592         Вызывает VertexInstanceIDs.Reset()
1593         Вызывает SourceVertexToVertexInstanceMap.MultiFind(Delta.SourceIdx, VertexInstanceIDs)
1595         Перебор — for (FVertexInstanceID VertexInstanceID: VertexInstanceIDs)
1597           Вызывает NormalDelta.Set(VertexInstanceID, Delta.TangentZDelta)
1604 Перебор — for (const TPair<FName, FImportedSkinWeightProfileData>& SkinWeightProfileInfo: SkinWeightProfiles)
1606   Объявляет — FSkinWeightsVertexAttributesRef SkinWeightAttribute = MeshAttributes.GetVertexSkinWeights(SkinWeightProfileInfo.Key);
1607   Объявляет — const FImportedSkinWeightProfileData& SkinWeightProfileData = SkinWeightProfileInfo.Value;
1609   Ветка препроцессора — #if 0
1612     Объявляет — TMultiMap<int32, int32> InfluenceMap;
1613     Цикл — for (int32 Index = 0; Index < SkinWeightProfileData.SourceModelInfluences.Num(); Index++)
1615       Объявляет — const SkeletalMeshImportData::FVertInfluence& Influence = SkinWeightProfileData.SourceModelInfluences[Index];
1616       Вызывает InfluenceMap.Add(Influence.VertIndex, Index)
1619     Объявляет — TArray<FBoneIndexType> BoneIndexes;
1620     Объявляет — TArray<float> BoneWeights;
1621     Объявляет — TArray<int32> InfluenceIndexes;
1622     Цикл — for (int32 Index = 0; Index < VertexIDs.Num(); Index++)
1624       Вызывает InfluenceIndexes.Reset()
1625       Вызывает InfluenceMap.MultiFind(Index, InfluenceIndexes)
1627       Если (!InfluenceIndexes.IsEmpty())
1629         Вызывает BoneIndexes.Reset()
1630         Вызывает BoneWeights.Reset()
1631         Перебор — for (int32 InfluenceIndex: InfluenceIndexes)
1633           Объявляет — const SkeletalMeshImportData::FVertInfluence& Influence = SkinWeightProfileData.SourceModelInfluences[InfluenceIndex];
1634           Вызывает BoneIndexes.Add(Influence.BoneIndex)
1635           Вызывает BoneWeights.Add(Influence.Weight)
1638         Объявляет — FBoneWeights Weights = FBoneWeights::Create(BoneIndexes.GetData(), BoneWeights.GetData(), BoneIndexes.Num());
1639         Вызывает SkinWeightAttribute.Set(VertexIDs[Index], Weights)
1642     Ветка препроцессора — #else
1643       Вызывает check(SkinWeightProfileData.SkinWeights.Num() == NumVertices)
1645       Объявляет — int32 Index = 0;
1646       Цикл — for (int32 SectionIndex = 0; SectionIndex < Sections.Num(); SectionIndex++)
1648         Объявляет — const FSkelMeshSection& Section = Sections[SectionIndex];
1651         Объявляет — const TArray<FBoneIndexType>& BoneMap = Section.BoneMap;
1652         Цикл — for (int32 VertexIndex = 0; VertexIndex < Section.SoftVertices.Num(); VertexIndex++)
1654           Объявляет — FRawSkinWeight RawSkinWeights = SkinWeightProfileData.SkinWeights[Index];
1655           Объявляет — const int32 TargetVertexIndex = SourceToTargetVertexMap[Index];
1656           Объявляет — const FVertexID VertexID = VertexIDs[TargetVertexIndex];
1658           Цикл — for (int32 WeightIndex = 0; WeightIndex < MAX_TOTAL_INFLUENCES; WeightIndex++)
1660             Объявляет — const uint16 BoneWeight = RawSkinWeights.InfluenceWeights[WeightIndex];
1661             Объявляет — FBoneIndexType& BoneIndex = RawSkinWeights.InfluenceBones[WeightIndex];
1662             Если (BoneWeight != 0 && ensure(BoneMap.IsValidIndex(BoneIndex)))
1664               Записывает в BoneIndex значение BoneMap[BoneIndex]
1668           Объявляет — FBoneWeights Weights = FBoneWeights::Create(RawSkinWeights.InfluenceBones, RawSkinWeights.InfluenceWeights);
1669           Вызывает SkinWeightAttribute.Set(VertexID, Weights)
1671           Операция — Index++
1678 Цикл — for (int Index = 0; Index < NumBones; ++Index)
1680   Объявляет — const FMeshBoneInfo& BoneInfo = RefSkeleton.GetRawRefBoneInfo()[Index];
1681   Объявляет — const FTransform& BoneTransform = RefSkeleton.GetRawRefBonePose()[Index];
1683   Объявляет — const FBoneID BoneID = MeshAttributes.CreateBone();
1685   Вызывает BoneNames.Set(BoneID, BoneInfo.Name)
1686   Вызывает BoneParentIndices.Set(BoneID, BoneInfo.ParentIndex)
1687   Вызывает BonePoses.Set(BoneID, BoneTransform)
```

<a id="sym-1351173"></a>

## __anonedcbe6930111::FReverseOrderBitArraysBySetBits::operator ()

Source/Runtime/Engine/Private/SkeletalMeshLODRenderData.cpp, строка 42 · function

```
bool __anonedcbe6930111::FReverseOrderBitArraysBySetBits::operator ()(const TBitArray<> & Lhs,const TBitArray<> & Rhs) const
```

AST · строки 42–76

```
45 Если (Lhs.Num() != Rhs.Num())
47   Возвращает Lhs.Num() > Rhs.Num()
50 Объявляет — uint32 NumWords = FMath::DivideAndRoundUp(Lhs.Num(), NumBitsPerDWORD);
51 Объявляет — const uint32* Data0 = Lhs.GetData();
52 Объявляет — const uint32* Data1 = Rhs.GetData();
55 Объявляет — int32 Count0 = 0, Count1 = 0;
56 Цикл — for (uint32 i = 0; i < NumWords; i++)
58   Обновляет Count0 операцией += с FPlatformMath::CountBits(Data0[i])
59   Обновляет Count1 операцией += с FPlatformMath::CountBits(Data1[i])
62 Если (Count0 != Count1)
64   Возвращает Count0 > Count1
68 Цикл — for (uint32 i = NumWords - 1; i != ~0u; i--)
70   Если (Data0[i] != Data1[i])
72     Возвращает Data0[i] > Data1[i]
75 Возвращает false
```

<a id="sym-1351174"></a>

## RequiresDuplicateVerticesInCook

Source/Runtime/Engine/Private/SkeletalMeshLODRenderData.cpp, строка 84 · function

```
bool RequiresDuplicateVerticesInCook(EShaderPlatform InPlatform,FSkelMeshRenderSection const & RenderSection)
```

AST · строки 84–88

```
87 Возвращает IsGPUSkinCacheAvailable(InPlatform) && (RenderSection.bRecomputeTangent || GPUSkinCacheStoreDuplicatedVertices())
```

<a id="sym-1351175"></a>

## RequiresDuplicateVerticesInCook

Source/Runtime/Engine/Private/SkeletalMeshLODRenderData.cpp, строка 90 · function

```
bool RequiresDuplicateVerticesInCook(const ITargetPlatform & InTargetPlatform,FSkelMeshRenderSection const & RenderSection)
```

AST · строки 90–103

```
92 Объявляет — TArray<FName> TargetedShaderFormats;
93 Вызывает InTargetPlatform.GetAllTargetedShaderFormats(TargetedShaderFormats)
94 Цикл — for (int32 FormatIndex = 0; FormatIndex < TargetedShaderFormats.Num(); ++FormatIndex)
96   Объявляет — const EShaderPlatform LegacyShaderPlatform = ShaderFormatToLegacyShaderPlatform(TargetedShaderFormats[FormatIndex]);
97   Если (RequiresDuplicateVerticesInCook(LegacyShaderPlatform, RenderSection))
99     Возвращает true
102 Возвращает false
```

<a id="sym-1351176"></a>

## IsMeshDeformerSupportedByCookTargetPlatform

Source/Runtime/Engine/Private/SkeletalMeshLODRenderData.cpp, строка 105 · function

```
bool IsMeshDeformerSupportedByCookTargetPlatform(const ITargetPlatform & InTargetPlatform)
```

AST · строки 105–120

```
107 Объявляет — TArray<FName> TargetedShaderFormats;
108 Вызывает InTargetPlatform.GetAllTargetedShaderFormats(TargetedShaderFormats)
109 Цикл — for (int32 FormatIndex = 0; FormatIndex < TargetedShaderFormats.Num(); ++FormatIndex)
111   Объявляет — const EShaderPlatform LegacyShaderPlatform = ShaderFormatToLegacyShaderPlatform(TargetedShaderFormats[FormatIndex]);
113   Если (AreMeshDeformersAvailable(LegacyShaderPlatform))
115     Возвращает true
119 Возвращает false
```

<a id="sym-1351177"></a>

## operator <<

Source/Runtime/Engine/Private/SkeletalMeshLODRenderData.cpp, строка 123 · function

```
FArchive & operator <<(FArchive & Ar,FSkelMeshRenderSection & S)
```

Границы Ctags · строки 123–205

```
125 Объявляет — const uint8 DuplicatedVertices = 1;
127 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
128 Вызывает Ar.UsingCustomVersion(FRecomputeTangentCustomVersion::GUID)
129 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
132 Объявляет — uint8 ClassDataStripFlags = 0;
133 Если (Ar.IsCooking() && !RequiresDuplicateVerticesInCook(*Ar.CookingTarget(), S))
135   Обновляет ClassDataStripFlags операцией |= с DuplicatedVertices
141 Объявляет — FStripDataFlags StripFlags(Ar, ClassDataStripFlags);
143 Операция — Ar << S.MaterialIndex
144 Операция — Ar << S.BaseIndex
145 Операция — Ar << S.NumTriangles
146 Операция — Ar << S.bRecomputeTangent
147 Если (Ar.CustomVer(FRecomputeTangentCustomVersion::GUID) >= FRecomputeTangentCustomVersion::RecomputeTangentVertexColorMask)
149   Операция — Ar << S.RecomputeTangentsVertexMaskChannel
151 Иначе
154   Записывает в S.RecomputeTangentsVertexMaskChannel значение ESkinVertexColorChannel::None
156 Операция — Ar << S.bCastShadow
157 Если (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) >= FUE5MainStreamObjectVersion::SkelMeshSectionVisibleInRayTracingFlagAdded)
159   Операция — Ar << S.bVisibleInRayTracing
161 Иначе
164   Записывает в S.bVisibleInRayTracing значение true
166 Операция — Ar << S.BaseVertexIndex
168 Если (Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) < FUE5ReleaseStreamObjectVersion::AddClothMappingLODBias)
170   Объявляет — constexpr int32 ClothLODBias = 0;
171   Вызывает S.ClothMappingDataLODs.SetNum(1)
172   Операция — Ar << S.ClothMappingDataLODs[ClothLODBias]
174 Иначе
176   Операция — Ar << S.ClothMappingDataLODs
179 Операция — Ar << S.BoneMap
180 Операция — Ar << S.NumVertices
182 Если (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) >= FUE5MainStreamObjectVersion::SkeletalMeshUnifiedBoneMap)
184   Объявляет — const uint32 UnifiedBoneMapBit = 1u << 31;
185   Объявляет — uint32 PackedBits = S.MaxBoneInfluences | (S.bUnifiedBoneMap ? UnifiedBoneMapBit : 0);
186   Операция — Ar << PackedBits
187   Записывает в S.bUnifiedBoneMap значение (PackedBits & UnifiedBoneMapBit) != 0
188   Записывает в S.MaxBoneInfluences значение (PackedBits & ~UnifiedBoneMapBit)
190 Иначе
192   Операция — Ar << S.MaxBoneInfluences
193   Записывает в S.bUnifiedBoneMap значение false
196 Операция — Ar << S.CorrespondClothAssetIndex
197 Операция — Ar << S.ClothingData
198 Если (!StripFlags.IsClassDataStripped(DuplicatedVertices))
200   Операция — Ar << S.DuplicatedVerticesBuffer
202 Операция — Ar << S.bDisabled
204 Возвращает Ar
```

<a id="sym-1351178"></a>

## FSkeletalMeshLODRenderData::InitMorphResources

Source/Runtime/Engine/Private/SkeletalMeshLODRenderData.cpp, строка 207 · function

```
void FSkeletalMeshLODRenderData::InitMorphResources()
```

AST · строки 207–219

```
209 Если (!MorphTargetVertexInfoBuffers.IsRHIInitialized() && MorphTargetVertexInfoBuffers.IsMorphCPUDataValid() && MorphTargetVertexInfoBuffers.NumTotalBatches > 0)
213   Если (MorphTargetVertexInfoBuffers.IsInitialized())
215     Вызывает BeginReleaseResource(&MorphTargetVertexInfoBuffers, &UE::RenderCommandPipe::SkeletalMesh)
217   Вызывает BeginInitResource(&MorphTargetVertexInfoBuffers, &UE::RenderCommandPipe::SkeletalMesh)
```

<a id="sym-1351179"></a>

## FSkeletalMeshLODRenderData::InitResources

Source/Runtime/Engine/Private/SkeletalMeshLODRenderData.cpp, строка 221 · function

```
void FSkeletalMeshLODRenderData::InitResources(bool bNeedsVertexColors,int32 LODIndex,USkinnedAsset * Owner)
```

AST · строки 221–319

```
223 Объявляет — const FName OwnerName(USkinnedAsset::GetLODPathName(Owner, LODIndex));
225 Если (bStreamedDataInlined)
227   Вызывает IncrementMemoryStats(bNeedsVertexColors)
230 Вызывает MultiSizeIndexContainer.SetOwnerName(OwnerName)
231 Вызывает MultiSizeIndexContainer.InitResources()
233 Вызывает BeginInitResource(OwnerName, &StaticVertexBuffers.PositionVertexBuffer, &UE::RenderCommandPipe::SkeletalMesh)
234 Вызывает BeginInitResource(OwnerName, &StaticVertexBuffers.StaticMeshVertexBuffer, &UE::RenderCommandPipe::SkeletalMesh)
236 Вызывает SkinWeightVertexBuffer.SetOwnerName(OwnerName)
237 Вызывает SkinWeightVertexBuffer.BeginInitResources()
239 Если (bNeedsVertexColors)
242   Вызывает BeginInitResource(OwnerName, &StaticVertexBuffers.ColorVertexBuffer, &UE::RenderCommandPipe::SkeletalMesh)
245 Если (ClothVertexBuffer.GetNumVertices() > 0)
248   Вызывает BeginInitResource(OwnerName, &ClothVertexBuffer, &UE::RenderCommandPipe::SkeletalMesh)
252 Перебор — for (FSkelMeshRenderSection& RenderSection : RenderSections)
254   Если (RenderSection.DuplicatedVerticesBuffer.DupVertData.Num())
258     Вызывает BeginInitResource(OwnerName, &RenderSection.DuplicatedVerticesBuffer, &UE::RenderCommandPipe::SkeletalMesh)
262 Если (Owner)
264   Объявляет — const TArray<TObjectPtr<UMorphTarget>>& MorphTargets = Owner->GetMorphTargets();
266   Объявляет — bool bNeedsMorphTargetRenderData = !MorphTargets.IsEmpty() && !MorphTargetVertexInfoBuffers.IsMorphResourcesInitialized();
267   Если (bNeedsMorphTargetRenderData)
269     Объявляет — const FSkeletalMeshLODInfo* SkeletalMeshLODInfo = Owner->GetLODInfo(LODIndex);
270     Вызывает MorphTargetVertexInfoBuffers.InitMorphResources(GMaxRHIShaderPlatform, RenderSections, MorphTargets, StaticVertexBuffers.StaticMeshVertexBuffer.GetNumVertices(), LODIndex, SkeletalMeshLODInfo->MorphTargetPositionErrorTolerance)
274 Если (!MorphTargetVertexInfoBuffers.IsRHIInitialized() && MorphTargetVertexInfoBuffers.IsMorphCPUDataValid() && MorphTargetVertexInfoBuffers.NumTotalBatches > 0)
276   Вызывает BeginInitResource(OwnerName, &MorphTargetVertexInfoBuffers, &UE::RenderCommandPipe::SkeletalMesh)
279 Вызывает VertexAttributeBuffers.InitResources()
281 Вызывает BeginInitResource(OwnerName, &HalfEdgeBuffer, &UE::RenderCommandPipe::SkeletalMesh)
283 Ветка препроцессора — #if RHI_RAYTRACING
284   Если (IsRayTracingAllowed())
286     Если (SourceRayTracingGeometry.RawDataHeader.IsValid())
288       Объявляет — uint32 TrianglesCount = 0;
290       Объявляет — TArray<FRayTracingGeometrySegment> GeometrySections;
291       Вызывает GeometrySections.Reserve(RenderSections.Num())
293       Перебор — for (const FSkelMeshRenderSection& Section : RenderSections)
295         Объявляет — FRayTracingGeometrySegment Segment;
296         Записывает в Segment.FirstPrimitive значение Section.BaseIndex / 3
297         Записывает в Segment.NumPrimitives значение Section.NumTriangles
298         Записывает в Segment.bEnabled значение !Section.bDisabled && Section.bVisibleInRayTracing
299         Вызывает GeometrySections.Add(Segment)
301         Обновляет TrianglesCount операцией += с Section.NumTriangles
304       Объявляет — FRayTracingGeometryInitializer Initializer;
305       Записывает в Initializer.DebugName значение (Owner ? Owner->GetFName() : NAME_None)
306       Записывает в Initializer.OwnerName значение OwnerName
307       Записывает в Initializer.bTemplate значение true
308       Записывает в Initializer.TotalPrimitiveCount значение TrianglesCount
309       Записывает в Initializer.Segments значение GeometrySections
311       Вызывает SourceRayTracingGeometry.SetInitializer(Initializer)
313       Записывает в SourceRayTracingGeometry.LODIndex значение LODIndex
315       Вызывает BeginInitResource(OwnerName, &SourceRayTracingGeometry, &UE::RenderCommandPipe::SkeletalMesh)
```

<a id="sym-1351180"></a>

## FSkeletalMeshLODRenderData::ReleaseResources

Source/Runtime/Engine/Private/SkeletalMeshLODRenderData.cpp, строка 321 · function

```
void FSkeletalMeshLODRenderData::ReleaseResources()
```

AST · строки 321–352

```
323 Вызывает DecrementMemoryStats()
325 Вызывает MultiSizeIndexContainer.ReleaseResources()
327 Вызывает BeginReleaseResource(&StaticVertexBuffers.PositionVertexBuffer, &UE::RenderCommandPipe::SkeletalMesh)
328 Вызывает BeginReleaseResource(&StaticVertexBuffers.StaticMeshVertexBuffer, &UE::RenderCommandPipe::SkeletalMesh)
329 Вызывает SkinWeightVertexBuffer.BeginReleaseResources()
330 Вызывает BeginReleaseResource(&StaticVertexBuffers.ColorVertexBuffer, &UE::RenderCommandPipe::SkeletalMesh)
331 Вызывает BeginReleaseResource(&ClothVertexBuffer, &UE::RenderCommandPipe::SkeletalMesh)
332 Перебор — for (FSkelMeshRenderSection& RenderSection : RenderSections)
334   Вызывает BeginReleaseResource(&RenderSection.DuplicatedVerticesBuffer, &UE::RenderCommandPipe::SkeletalMesh)
336 Вызывает BeginReleaseResource(&MorphTargetVertexInfoBuffers, &UE::RenderCommandPipe::SkeletalMesh)
338 Вызывает DEC_DWORD_STAT_BY(STAT_SkeletalMeshVertexMemory, SkinWeightProfilesData.GetResourcesSize())
339 Вызывает SkinWeightProfilesData.ReleaseResources()
341 Вызывает VertexAttributeBuffers.ReleaseResources()
343 Вызывает BeginReleaseResource(&HalfEdgeBuffer, &UE::RenderCommandPipe::SkeletalMesh)
345 Ветка препроцессора — #if RHI_RAYTRACING
346   Если (IsRayTracingAllowed())
348     Вызывает BeginReleaseResource(&SourceRayTracingGeometry, &UE::RenderCommandPipe::SkeletalMesh)
349     Вызывает BeginReleaseResource(&StaticRayTracingGeometry, &UE::RenderCommandPipe::SkeletalMesh)
```

<a id="sym-1351181"></a>

## FSkeletalMeshLODRenderData::IncrementMemoryStats

Source/Runtime/Engine/Private/SkeletalMeshLODRenderData.cpp, строка 354 · function

```
void FSkeletalMeshLODRenderData::IncrementMemoryStats(bool bNeedsVertexColors)
```

AST · строки 354–370

```
356 Вызывает INC_DWORD_STAT_BY(STAT_SkeletalMeshIndexMemory, MultiSizeIndexContainer.IsIndexBufferValid() ? (MultiSizeIndexContainer.GetIndexBuffer()->Num() * MultiSizeIndexContainer.GetDataTypeSize()) : 0)
357 Вызывает INC_DWORD_STAT_BY(STAT_SkeletalMeshVertexMemory, StaticVertexBuffers.PositionVertexBuffer.GetStride() * StaticVertexBuffers.PositionVertexBuffer.GetNumVertices())
358 Вызывает INC_DWORD_STAT_BY(STAT_SkeletalMeshVertexMemory, StaticVertexBuffers.StaticMeshVertexBuffer.GetResourceSize())
359 Вызывает INC_DWORD_STAT_BY(STAT_SkeletalMeshVertexMemory, SkinWeightVertexBuffer.GetVertexDataSize())
361 Если (bNeedsVertexColors)
363   Вызывает INC_DWORD_STAT_BY(STAT_SkeletalMeshVertexMemory, StaticVertexBuffers.ColorVertexBuffer.GetAllocatedSize())
366 Если (ClothVertexBuffer.GetNumVertices() > 0)
368   Вызывает INC_DWORD_STAT_BY(STAT_SkeletalMeshVertexMemory, ClothVertexBuffer.GetVertexDataSize())
```

<a id="sym-1351182"></a>

## FSkeletalMeshLODRenderData::DecrementMemoryStats

Source/Runtime/Engine/Private/SkeletalMeshLODRenderData.cpp, строка 372 · function

```
void FSkeletalMeshLODRenderData::DecrementMemoryStats()
```

AST · строки 372–381

```
374 Вызывает DEC_DWORD_STAT_BY(STAT_SkeletalMeshIndexMemory, MultiSizeIndexContainer.IsIndexBufferValid() ? (MultiSizeIndexContainer.GetIndexBuffer()->Num() * MultiSizeIndexContainer.GetDataTypeSize()) : 0)
375 Вызывает DEC_DWORD_STAT_BY(STAT_SkeletalMeshVertexMemory, StaticVertexBuffers.PositionVertexBuffer.GetStride() * StaticVertexBuffers.PositionVertexBuffer.GetNumVertices())
376 Вызывает DEC_DWORD_STAT_BY(STAT_SkeletalMeshVertexMemory, StaticVertexBuffers.StaticMeshVertexBuffer.GetResourceSize())
378 Вызывает DEC_DWORD_STAT_BY(STAT_SkeletalMeshVertexMemory, SkinWeightVertexBuffer.GetVertexDataSize())
379 Вызывает DEC_DWORD_STAT_BY(STAT_SkeletalMeshVertexMemory, StaticVertexBuffers.ColorVertexBuffer.GetAllocatedSize())
380 Вызывает DEC_DWORD_STAT_BY(STAT_SkeletalMeshVertexMemory, ClothVertexBuffer.GetVertexDataSize())
```

<a id="sym-1351183"></a>

## FSkeletalMeshLODRenderData::BuildFromLODModel

Source/Runtime/Engine/Private/SkeletalMeshLODRenderData.cpp, строка 384 · function

```
void FSkeletalMeshLODRenderData::BuildFromLODModel(const FSkeletalMeshLODModel * InLODModel,TConstArrayView<FSkeletalMeshVertexAttributeInfo> InVertexAttributeInfos,const FBuildSettings & InBuildSettings)
```

AST · строки 384–627

```
390 Объявляет — const ESkeletalMeshVertexFlags& BuildFlags = InBuildSettings.BuildFlags;
392 Объявляет — const bool bUseFullPrecisionUVs = EnumHasAllFlags(BuildFlags, ESkeletalMeshVertexFlags::UseFullPrecisionUVs);
393 Объявляет — const bool bUseHighPrecisionTangentBasis = EnumHasAllFlags(BuildFlags, ESkeletalMeshVertexFlags::UseHighPrecisionTangentBasis);
394 Объявляет — const bool bHasVertexColors = EnumHasAllFlags(BuildFlags, ESkeletalMeshVertexFlags::HasVertexColors);
395 Объявляет — const bool bUseBackwardsCompatibleF16TruncUVs = EnumHasAllFlags(BuildFlags, ESkeletalMeshVertexFlags::UseBackwardsCompatibleF16TruncUVs);
396 Объявляет — const bool bUseHighPrecisionWeights = EnumHasAllFlags(BuildFlags, ESkeletalMeshVertexFlags::UseHighPrecisionWeights);
398 Объявляет — const FSkeletalMeshUnifiedBoneIndices UnifiedBoneIndices(InBuildSettings.UnifiedBoneMap);
401 Вызывает RenderSections.Empty()
402 Цикл — for (int32 SectionIndex = 0; SectionIndex < InLODModel->Sections.Num(); SectionIndex++)
404   Объявляет — const FSkelMeshSection& ModelSection = InLODModel->Sections[SectionIndex];
406   Объявляет — FSkelMeshRenderSection& NewRenderSection = RenderSections.Emplace_GetRef();
407   Записывает в NewRenderSection.MaterialIndex значение ModelSection.MaterialIndex
408   Записывает в NewRenderSection.BaseIndex значение ModelSection.BaseIndex
409   Записывает в NewRenderSection.NumTriangles значение ModelSection.NumTriangles
410   Записывает в NewRenderSection.bRecomputeTangent значение ModelSection.bRecomputeTangent
411   Записывает в NewRenderSection.RecomputeTangentsVertexMaskChannel значение ModelSection.RecomputeTangentsVertexMaskChannel
412   Записывает в NewRenderSection.bCastShadow значение ModelSection.bCastShadow
413   Записывает в NewRenderSection.bVisibleInRayTracing значение ModelSection.bVisibleInRayTracing
414   Записывает в NewRenderSection.BaseVertexIndex значение ModelSection.BaseVertexIndex
415   Записывает в NewRenderSection.ClothMappingDataLODs значение ModelSection.ClothMappingDataLODs
416   Записывает в NewRenderSection.BoneMap значение ModelSection.BoneMap
417   Записывает в NewRenderSection.NumVertices значение ModelSection.NumVertices
418   Записывает в NewRenderSection.MaxBoneInfluences значение ModelSection.MaxBoneInfluences
419   Записывает в NewRenderSection.CorrespondClothAssetIndex значение ModelSection.CorrespondClothAssetIndex
420   Записывает в NewRenderSection.ClothingData значение ModelSection.ClothingData
421   Вызывает NewRenderSection.DuplicatedVerticesBuffer.Init(ModelSection.NumVertices, ModelSection.OverlappingVertices)
422   Записывает в NewRenderSection.bDisabled значение ModelSection.bDisabled
424   Если (UnifiedBoneIndices.IsValid())
426     Записывает в NewRenderSection.BoneMap значение UnifiedBoneIndices.GetBoneMap()
427     Записывает в NewRenderSection.bUnifiedBoneMap значение true
430     Записывает в UnifiedBoneMap значение NewRenderSection.BoneMap
432   Иначе
434     Записывает в NewRenderSection.BoneMap значение ModelSection.BoneMap
435     Записывает в NewRenderSection.bUnifiedBoneMap значение false
439 Объявляет — TArray<FSoftSkinVertex> Vertices;
440 Вызывает InLODModel->GetVertices(Vertices, &UnifiedBoneIndices)
443 Вызывает StaticVertexBuffers.StaticMeshVertexBuffer.SetUseFullPrecisionUVs(bUseFullPrecisionUVs)
444 Вызывает StaticVertexBuffers.StaticMeshVertexBuffer.SetUseHighPrecisionTangentBasis(bUseHighPrecisionTangentBasis)
447 Вызывает StaticVertexBuffers.PositionVertexBuffer.Init(Vertices.Num())
448 Вызывает StaticVertexBuffers.StaticMeshVertexBuffer.Init(Vertices.Num(), InLODModel->NumTexCoords)
450 Цикл — for (int32 i = 0; i < Vertices.Num(); i++)
452   Записывает в StaticVertexBuffers.PositionVertexBuffer.VertexPosition(i) значение Vertices[i].Position
453   Вызывает StaticVertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(i, Vertices[i].TangentX, Vertices[i].TangentY, Vertices[i].TangentZ)
454   Цикл — for (uint32 j = 0; j < InLODModel->NumTexCoords; j++)
456     Вызывает StaticVertexBuffers.StaticMeshVertexBuffer.SetVertexUV(i, j, Vertices[i].UVs[j], bUseBackwardsCompatibleF16TruncUVs)
460 Если (!bUseHighPrecisionWeights)
464   Объявляет — uint8 InfluenceWeights[MAX_TOTAL_INFLUENCES] = {0};
466   Перебор — for (FSoftSkinVertex& Vertex: Vertices)
468     Объявляет — uint32 TotalInfluenceWeight = 0;
469     Объявляет — int32 MaxInfluenceIndex = 0;
470     Цикл — for (; MaxInfluenceIndex < MAX_TOTAL_INFLUENCES && Vertex.InfluenceWeights[MaxInfluenceIndex]; MaxInfluenceIndex++)
472       Записывает в InfluenceWeights[MaxInfluenceIndex] значение static_cast<uint8>(Vertex.InfluenceWeights[MaxInfluenceIndex] >> 8)
473       Если (InfluenceWeights[MaxInfluenceIndex] == 0)
475         Выходит из ближайшего цикла или switch — break;
477       Обновляет TotalInfluenceWeight операцией += с InfluenceWeights[MaxInfluenceIndex]
479     Обновляет InfluenceWeights[0] операцией += с 255 - TotalInfluenceWeight
481     Вызывает FMemory::Memzero(Vertex.InfluenceWeights)
482     Цикл — for (int32 Index = 0; Index < MaxInfluenceIndex; Index++)
485       Записывает в Vertex.InfluenceWeights[Index] значение (static_cast<uint16>(InfluenceWeights[Index]) << 8) | InfluenceWeights[Index]
491 Вызывает SkinWeightVertexBuffer.SetNeedsCPUAccess(true)
492 Вызывает SkinWeightVertexBuffer.SetMaxBoneInfluences(InLODModel->GetMaxBoneInfluences())
494 Если (UnifiedBoneIndices.IsValid())
496   Вызывает SkinWeightVertexBuffer.SetUse16BitBoneIndex(UnifiedBoneIndices.GetNumUnifiedBones() > 256)
498 Иначе
500   Вызывает SkinWeightVertexBuffer.SetUse16BitBoneIndex(InLODModel->DoSectionsUse16BitBoneIndex())
503 Вызывает SkinWeightVertexBuffer.SetUse16BitBoneWeight(bUseHighPrecisionWeights)
504 Вызывает SkinWeightVertexBuffer.Init(Vertices)
507 Если (bHasVertexColors && Vertices.Num() > 0 && StaticVertexBuffers.ColorVertexBuffer.GetAllocatedSize() == 0)
509   Вызывает StaticVertexBuffers.ColorVertexBuffer.InitFromColorArray(&Vertices[0].Color, Vertices.Num(), sizeof(FSoftSkinVertex))
512 Если (InLODModel->HasClothData())
514   Объявляет — TArray<FMeshToMeshVertData> MappingData;
515   Объявляет — TArray<FClothBufferIndexMapping> ClothIndexMapping;
516   Вызывает InLODModel->GetClothMappingData(MappingData, ClothIndexMapping)
517   Вызывает ClothVertexBuffer.Init(MappingData, ClothIndexMapping)
520 Объявляет — const uint8 DataTypeSize = (InLODModel->NumVertices < MAX_uint16) ? sizeof(uint16) : sizeof(uint32);
522 Вызывает MultiSizeIndexContainer.RebuildIndexBuffer(DataTypeSize, InLODModel->IndexBuffer)
524 Объявляет — IMeshUtilities& MeshUtilities = FModuleManager::Get().LoadModuleChecked<IMeshUtilities>("MeshUtilities");
528 Вызывает SkinWeightProfilesData.Init(&SkinWeightVertexBuffer)
530 Перебор — for (const auto& Pair : InLODModel->SkinWeightProfiles)
532   Объявляет — FRuntimeSkinWeightProfileData& Override = SkinWeightProfilesData.AddOverrideData(Pair.Key);
533   Вызывает MeshUtilities.GenerateRuntimeSkinWeightData(InLODModel, Pair.Value.SkinWeights, bUseHighPrecisionWeights, Override, &UnifiedBoneIndices)
536 Перебор — for (const FSkeletalMeshVertexAttributeInfo& VertexAttributeInfo: InVertexAttributeInfos)
538   Если (!VertexAttributeInfo.IsEnabledForRender())
540     Переходит к следующей итерации — continue;
543   Объявляет — const FSkeletalMeshModelVertexAttribute* VertexAttribute = InLODModel->VertexAttributes.Find(VertexAttributeInfo.Name);
544   Если (ensure(VertexAttribute))
546     Вызывает VertexAttributeBuffers.AddAttribute( VertexAttributeInfo.Name, VertexAttributeInfo.DataType, InLODModel->NumVertices, VertexAttribute->ComponentCount, VertexAttribute->Values)
555 Если (InBuildSettings.bBuildHalfEdgeBuffers)
557   Вызывает HalfEdgeBuffer.Init(*this)
560 Записывает в ActiveBoneIndices значение InLODModel->ActiveBoneIndices
561 Записывает в RequiredBones значение InLODModel->RequiredBones
563 Если (UnifiedBoneIndices.IsValid())
573   Объявляет — bool bRequiredBonesChanged = false;
575   Перебор — for (const FSkelMeshRenderSection& Section : RenderSections)
577     Перебор — for (FBoneIndexType BoneIndex : Section.BoneMap)
579       Если (!RequiredBones.Contains(BoneIndex))
581         Вызывает RequiredBones.Add(BoneIndex)
582         Вызывает ActiveBoneIndices.AddUnique(BoneIndex)
583         Записывает в bRequiredBonesChanged значение true
588   Если (bRequiredBonesChanged)
590     Вызывает RequiredBones.Sort()
591     Вызывает ActiveBoneIndices.Sort()
600 Если (UnifiedBoneIndices.IsValid() && RenderSections.Num() > 0)
602   Объявляет — const TArray<FBoneIndexType>& ReferenceBoneMap = RenderSections[0].BoneMap;
603   Цикл — for (int32 SectionIndex = 1; SectionIndex < RenderSections.Num(); ++SectionIndex)
605     Объявляет — const TArray<FBoneIndexType>& SectionBoneMap = RenderSections[SectionIndex].BoneMap;
606     Если (SectionBoneMap.Num() != ReferenceBoneMap.Num())
608       Вызывает UE_LOG(LogSkeletalMesh, Error, TEXT("Unified BoneMap invariant violated: section %d has BoneMap size %d but section 0 has size %d"), SectionIndex, SectionBoneMap.Num(), ReferenceBoneMap.Num())
611       Переходит к следующей итерации — continue;
614     Цикл — for (int32 BoneMapIndex = 0; BoneMapIndex < SectionBoneMap.Num(); ++BoneMapIndex)
616       Если (SectionBoneMap[BoneMapIndex] != ReferenceBoneMap[BoneMapIndex])
618         Вызывает UE_LOG(LogSkeletalMesh, Error, TEXT("Unified BoneMap invariant violated: section %d BoneMap[%d] = %u, but section 0 BoneMap[%d] = %u"), SectionIndex, BoneMapIndex, SectionBoneMap[BoneMapIndex], BoneMapIndex, ReferenceBoneMap[BoneMapIndex])
622         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1351184"></a>

## FSkeletalMeshLODRenderData::ReleaseCPUResources

Source/Runtime/Engine/Private/SkeletalMeshLODRenderData.cpp, строка 631 · function

```
void FSkeletalMeshLODRenderData::ReleaseCPUResources(bool bForStreaming)
```

AST · строки 631–653

```
633 Если (!GIsEditor && !IsRunningCommandlet())
635   Если (MultiSizeIndexContainer.IsIndexBufferValid())
637     Вызывает MultiSizeIndexContainer.GetIndexBuffer()->Empty()
640   Вызывает SkinWeightVertexBuffer.CleanUp()
641   Вызывает StaticVertexBuffers.PositionVertexBuffer.CleanUp()
642   Вызывает StaticVertexBuffers.StaticMeshVertexBuffer.CleanUp()
644   Если (bForStreaming)
646     Вызывает ClothVertexBuffer.CleanUp()
647     Вызывает StaticVertexBuffers.ColorVertexBuffer.CleanUp()
648     Вызывает SkinWeightProfilesData.ReleaseCPUResources()
649     Вызывает VertexAttributeBuffers.CleanUp()
650     Вызывает HalfEdgeBuffer.CleanUp()
```

<a id="sym-1351185"></a>

## FSkeletalMeshLODRenderData::GetResourceSizeEx

Source/Runtime/Engine/Private/SkeletalMeshLODRenderData.cpp, строка 656 · function

```
void FSkeletalMeshLODRenderData::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize) const
```

AST · строки 656–676

```
658 Если (MultiSizeIndexContainer.IsIndexBufferValid())
660   Объявляет — const FRawStaticIndexBuffer16or32Interface* IndexBuffer = MultiSizeIndexContainer.GetIndexBuffer();
661   Если (IndexBuffer)
663     Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(TEXT("IndexBuffer"), IndexBuffer->GetResourceDataSize())
667 Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(TEXT("PositionVertexBuffer"), StaticVertexBuffers.PositionVertexBuffer.GetNumVertices() * StaticVertexBuffers.PositionVertexBuffer.GetStride())
668 Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(TEXT("TexcoordBuffer and TangentBuffer"), StaticVertexBuffers.StaticMeshVertexBuffer.GetResourceSize())
669 Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(TEXT("SkinWeightVertexBuffer"), SkinWeightVertexBuffer.GetVertexDataSize())
670 Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(TEXT("ColorVertexBuffer"), StaticVertexBuffers.ColorVertexBuffer.GetAllocatedSize())
671 Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(TEXT("ClothVertexBuffer"), ClothVertexBuffer.GetVertexDataSize())
672 Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(TEXT("SkinWeightProfilesData"), SkinWeightProfilesData.GetResourcesSize())
673 Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(TEXT("VertexAttributeData"), VertexAttributeBuffers.GetResourceSize())
674 Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(TEXT("HalfEdgeBuffer"), HalfEdgeBuffer.GetResourceSize())
```

<a id="sym-1351186"></a>

## FSkeletalMeshLODRenderData::GetCPUAccessMemoryOverhead

Source/Runtime/Engine/Private/SkeletalMeshLODRenderData.cpp, строка 678 · function

```
SIZE_T FSkeletalMeshLODRenderData::GetCPUAccessMemoryOverhead() const
```

AST · строки 678–695

```
680 Объявляет — SIZE_T Result = 0;
682 Если (MultiSizeIndexContainer.IsIndexBufferValid())
684   Объявляет — const FRawStaticIndexBuffer16or32Interface* IndexBuffer = MultiSizeIndexContainer.GetIndexBuffer();
685   Обновляет Result операцией += с IndexBuffer && IndexBuffer->GetNeedsCPUAccess() ? IndexBuffer->GetResourceDataSize() : 0
688 Обновляет Result операцией += с StaticVertexBuffers.StaticMeshVertexBuffer.GetAllowCPUAccess() ? StaticVertexBuffers.StaticMeshVertexBuffer.GetResourceSize() : 0
689 Обновляет Result операцией += с StaticVertexBuffers.PositionVertexBuffer.GetAllowCPUAccess() ? StaticVertexBuffers.PositionVertexBuffer.GetNumVertices() * StaticVertexBuffers.PositionVertexBuffer.GetStride() : 0
690 Обновляет Result операцией += с StaticVertexBuffers.ColorVertexBuffer.GetAllowCPUAccess() ? StaticVertexBuffers.ColorVertexBuffer.GetAllocatedSize() : 0
691 Обновляет Result операцией += с SkinWeightVertexBuffer.GetNeedsCPUAccess() ? SkinWeightVertexBuffer.GetVertexDataSize() : 0
692 Обновляет Result операцией += с ClothVertexBuffer.GetVertexDataSize()
693 Обновляет Result операцией += с SkinWeightProfilesData.GetCPUAccessMemoryOverhead()
694 Возвращает Result
```

<a id="sym-1351187"></a>

## FSkeletalMeshLODRenderData::GenerateClassStripFlags

Source/Runtime/Engine/Private/SkeletalMeshLODRenderData.cpp, строка 697 · function

```
uint8 FSkeletalMeshLODRenderData::GenerateClassStripFlags(FArchive & Ar,const USkinnedAsset * OwnerMesh,int32 LODIdx)
```

AST · строки 697–718

```
699 Ветка препроцессора — #if WITH_EDITOR
700   Объявляет — const bool bIsCook = Ar.IsCooking();
701   Объявляет — const ITargetPlatform* CookTarget = Ar.CookingTarget();
703   Объявляет — int32 MinMeshLod = 0;
704   Объявляет — bool bMeshDisablesMinLodStrip = false;
705   Если (bIsCook)
707     Записывает в MinMeshLod значение OwnerMesh ? OwnerMesh->GetPlatformMinLODIdx(Ar.CookingTarget()) : 0
708     Записывает в bMeshDisablesMinLodStrip значение OwnerMesh ? OwnerMesh->GetDisableBelowMinLodStripping().GetValueForPlatform(CookTarget->GetPlatformInfo().IniPlatformName) : false
710   Объявляет — const bool bWantToStripBelowMinLod = bIsCook && GStripSkeletalMeshLodsDuringCooking != 0 && MinMeshLod > LODIdx && !bMeshDisablesMinLodStrip;
712   Объявляет — uint8 ClassDataStripFlags = 0;
713   Обновляет ClassDataStripFlags операцией |= с bWantToStripBelowMinLod ? CDSF_MinLodData : 0
714   Возвращает ClassDataStripFlags
715   Ветка препроцессора — #else
716     Возвращает 0
```

<a id="sym-1351188"></a>

## FSkeletalMeshLODRenderData::IsLODCookedOut

Source/Runtime/Engine/Private/SkeletalMeshLODRenderData.cpp, строка 720 · function

```
bool FSkeletalMeshLODRenderData::IsLODCookedOut(const ITargetPlatform * TargetPlatform,const USkinnedAsset * SkinnedAsset,bool bIsBelowMinLOD)
```

AST · строки 720–739

```
722 Вызывает check(SkinnedAsset)
723 Ветка препроцессора — #if WITH_EDITOR
724   Если (!bIsBelowMinLOD)
726     Возвращает false
729   Если (!TargetPlatform)
731     Записывает в TargetPlatform значение GetTargetPlatformManagerRef().GetRunningTargetPlatform()
733   Вызывает check(TargetPlatform)
735   Возвращает !SkinnedAsset->GetEnableLODStreaming(TargetPlatform)
736   Ветка препроцессора — #else
737     Возвращает false
```

<a id="sym-1351189"></a>

## FSkeletalMeshLODRenderData::IsLODInlined

Source/Runtime/Engine/Private/SkeletalMeshLODRenderData.cpp, строка 741 · function

```
bool FSkeletalMeshLODRenderData::IsLODInlined(const ITargetPlatform * TargetPlatform,const USkinnedAsset * SkinnedAsset,int32 LODIdx,bool bIsBelowMinLOD)
```

AST · строки 741–769

```
743 Вызывает check(SkinnedAsset)
744 Ветка препроцессора — #if WITH_EDITOR
745   Если (!TargetPlatform)
747     Записывает в TargetPlatform значение GetTargetPlatformManagerRef().GetRunningTargetPlatform()
749   Вызывает check(TargetPlatform)
751   Если (!SkinnedAsset->GetEnableLODStreaming(TargetPlatform))
753     Возвращает true
756   Если (bIsBelowMinLOD)
758     Возвращает false
761   Объявляет — const int32 MaxNumStreamedLODs = SkinnedAsset->GetMaxNumStreamedLODs(TargetPlatform);
762   Объявляет — const int32 NumLODs = SkinnedAsset->GetLODNum();
763   Объявляет — const int32 NumStreamedLODs = FMath::Min(MaxNumStreamedLODs, NumLODs - 1);
764   Объявляет — const int32 InlinedLODStartIdx = NumStreamedLODs;
765   Возвращает LODIdx >= InlinedLODStartIdx
766   Ветка препроцессора — #else
767     Возвращает false
```

<a id="sym-1351190"></a>

## FSkeletalMeshLODRenderData::GetNumOptionalLODsAllowed

Source/Runtime/Engine/Private/SkeletalMeshLODRenderData.cpp, строка 771 · function

```
int32 FSkeletalMeshLODRenderData::GetNumOptionalLODsAllowed(const ITargetPlatform * TargetPlatform,const USkinnedAsset * SkinnedAsset)
```

AST · строки 771–779

```
773 Ветка препроцессора — #if WITH_EDITOR
774   Вызывает check(TargetPlatform && SkinnedAsset)
775   Возвращает SkinnedAsset->GetMaxNumOptionalLODs(TargetPlatform)
776   Ветка препроцессора — #else
777     Возвращает 0
```

<a id="sym-1351191"></a>

## FSkeletalMeshLODRenderData::ShouldForceKeepCPUResources

Source/Runtime/Engine/Private/SkeletalMeshLODRenderData.cpp, строка 781 · function

```
bool FSkeletalMeshLODRenderData::ShouldForceKeepCPUResources()
```

AST · строки 781–791

```
783 Ветка препроцессора — #if !WITH_EDITOR
784   Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.FreeSkeletalMeshBuffers"));
785   Если (CVar)
787     Возвращает !CVar->GetValueOnAnyThread()
790 Возвращает true
```

<a id="sym-1351192"></a>

## FSkeletalMeshLODRenderData::ShouldKeepCPUResources

Source/Runtime/Engine/Private/SkeletalMeshLODRenderData.cpp, строка 793 · function

```
bool FSkeletalMeshLODRenderData::ShouldKeepCPUResources(const USkinnedAsset * SkinnedAsset,int32 LODIdx,bool bForceKeep)
```

AST · строки 793–797

```
795 Возвращает bForceKeep || SkinnedAsset->NeedCPUData(LODIdx)
```

<a id="sym-1351193"></a>

## FSkeletalMeshLODSizeCounter::FSkeletalMeshLODSizeCounter

Source/Runtime/Engine/Private/SkeletalMeshLODRenderData.cpp, строка 802 · function

```
FSkeletalMeshLODSizeCounter::FSkeletalMeshLODSizeCounter()
```

AST · строки 802–808

```
803 Инициализирует — : Size(0)
805 Вызывает SetIsSaving(true)
806 Вызывает SetIsPersistent(true)
807 Записывает в ArIsCountingMemory значение true
```

<a id="sym-1351194"></a>

## FSkeletalMeshLODSizeCounter::Serialize

Source/Runtime/Engine/Private/SkeletalMeshLODRenderData.cpp, строка 810 · function

```
void FSkeletalMeshLODSizeCounter::Serialize(void *,int64 Length)
```

AST · строки 810–813

```
812 Обновляет Size операцией += с Length
```

<a id="sym-1351195"></a>

## FSkeletalMeshLODSizeCounter::TotalSize

Source/Runtime/Engine/Private/SkeletalMeshLODRenderData.cpp, строка 815 · function

```
int64 FSkeletalMeshLODSizeCounter::TotalSize()
```

AST · строки 815–818

```
817 Возвращает Size
```

<a id="sym-1351196"></a>

## FSkeletalMeshLODRenderData::SerializeStreamedData

Source/Runtime/Engine/Private/SkeletalMeshLODRenderData.cpp, строка 836 · function

```
void FSkeletalMeshLODRenderData::SerializeStreamedData(FArchive & Ar,USkinnedAsset * Owner,int32 LODIdx,uint8 ClassDataStripFlags,bool bNeedsCPUAccess,bool bForceKeepCPUResources)
```

AST с фрагментами · строки 836–1002

```
838 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::TScopeLock Lock(RenderDataMutex);
840 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Ar.UsingCustomVersion(FUE5SpecialProjectStreamObjectVersion::GUID);
843 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
844 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
846 Объявляет — FStripDataFlags StripFlags(Ar, ClassDataStripFlags);
851 Вызывает MultiSizeIndexContainer.Serialize(Ar, bNeedsCPUAccess)
852 Вызывает MultiSizeIndexContainer.GetIndexBuffer()->SetResourceName(SkeletalMeshResourceNames::MultiSizeIndexContainerName)
854 Если (Ar.IsLoading())
856   Вызывает SkinWeightVertexBuffer.SetNeedsCPUAccess(bNeedsCPUAccess)
859 Вызывает StaticVertexBuffers.PositionVertexBuffer.Serialize(Ar, bNeedsCPUAccess)
860 Вызывает StaticVertexBuffers.PositionVertexBuffer.SetResourceName(SkeletalMeshResourceNames::StaticPositionVertexBufferName)
861 Вызывает StaticVertexBuffers.StaticMeshVertexBuffer.Serialize(Ar, bNeedsCPUAccess)
862 Вызывает StaticVertexBuffers.StaticMeshVertexBuffer.SetResourceName(SkeletalMeshResourceNames::StaticMeshVertexBufferName)
863 Операция — Ar << SkinWeightVertexBuffer
865 Если (Owner && Owner->GetHasVertexColors())
867   Вызывает StaticVertexBuffers.ColorVertexBuffer.Serialize(Ar, bNeedsCPUAccess)
868   Вызывает StaticVertexBuffers.ColorVertexBuffer.SetResourceName(SkeletalMeshResourceNames::StaticColorVertexBufferName)
871 Если (Ar.IsLoading() && Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) < FUE5ReleaseStreamObjectVersion::RemovingTessellation && !StripFlags.IsClassDataStripped(CDSF_AdjacencyData_DEPRECATED))
873   Объявляет — FMultiSizeIndexContainer AdjacencyMultiSizeIndexContainer;
874   Вызывает AdjacencyMultiSizeIndexContainer.Serialize(Ar, bForceKeepCPUResources)
877 Если (HasClothData())
879   Операция — Ar << ClothVertexBuffer
880   Вызывает ClothVertexBuffer.SetResourceName(SkeletalMeshResourceNames::ClothVertexBufferName)
883 Операция — Ar << SkinWeightProfilesData
884 Вызывает SkinWeightProfilesData.Init(&SkinWeightVertexBuffer)
886 Если (Ar.IsLoading() && !Ar.IsError() && Owner)
888   Вызывает Owner->SetSkinWeightProfilesData(LODIdx, SkinWeightProfilesData)
891 Операция — Ar << SourceRayTracingGeometry.RawDataHeader
892 Вызывает SourceRayTracingGeometry.RawData.BulkSerialize(Ar)
893 Вызывает SourceRayTracingGeometry.SetResourceName(SkeletalMeshResourceNames::SourceRayTracingGeometryName)
895 Если (Ar.IsLoading() && RayTracing::ShouldForceRuntimeBLAS())
897   Записывает в SourceRayTracingGeometry.RawDataHeader значение FRayTracingGeometryOfflineDataHeader()
898   Вызывает SourceRayTracingGeometry.RawData.Discard()
902 Объявляет — EShaderPlatform MorphTargetShaderPlatform = GMaxRHIShaderPlatform;
903 Объявляет — bool bSerializeCompressedMorphTargets = Ar.IsSaving() && FMorphTargetVertexInfoBuffers::IsPlatformShaderSupported(MorphTargetShaderPlatform) && Owner && Owner->GetMorphTargets().Num() > 0;
904 Если (Ar.IsCooking())
906   Объявляет — const ITargetPlatform* Platform = Ar.CookingTarget();
908   Записывает в bSerializeCompressedMorphTargets значение false
911   Если (!Platform->IsServerOnly() && Owner && Owner->GetMorphTargets().Num() > 0)
914     Объявляет — TArray<FName> ShaderFormats;
915     Вызывает Ar.CookingTarget()->GetAllTargetedShaderFormats(ShaderFormats)
916     Перебор — for (FName ShaderFormat : ShaderFormats)
918       Объявляет — const EShaderPlatform ShaderPlatform = ShaderFormatToLegacyShaderPlatform(ShaderFormat);
919       Если (FMorphTargetVertexInfoBuffers::IsPlatformShaderSupported(ShaderPlatform))
921         Записывает в MorphTargetShaderPlatform значение ShaderPlatform
922         Записывает в bSerializeCompressedMorphTargets значение true
923         Выходит из ближайшего цикла или switch — break;
929 Если (Ar.CustomVer(FUE5SpecialProjectStreamObjectVersion::GUID) >= FUE5SpecialProjectStreamObjectVersion::SerializeSkeletalMeshMorphTargetRenderData)
931   Операция — Ar << bSerializeCompressedMorphTargets
933   Если (bSerializeCompressedMorphTargets && Owner)
935     Ветка препроцессора — #if WITH_EDITOR
936       Если (Ar.IsSaving())
938         Объявляет — FMorphTargetVertexInfoBuffers LocalMorphTargetVertexInfoBuffers;
939         Объявляет — FMorphTargetVertexInfoBuffers* TargetMorphTargetVertexInfoBuffers;
940         Объявляет — const FSkeletalMeshLODInfo* SkeletalMeshLODInfo = Owner->GetLODInfo(LODIdx);
941         Объявляет — const TArray<UMorphTarget*>& MorphTargets = Owner->GetMorphTargets();
944         Если (!MorphTargetVertexInfoBuffers.IsMorphResourcesInitialized())
946           Записывает в TargetMorphTargetVertexInfoBuffers значение &MorphTargetVertexInfoBuffers
947           Вызывает TargetMorphTargetVertexInfoBuffers->InitMorphResources(MorphTargetShaderPlatform, RenderSections, MorphTargets, StaticVertexBuffers.StaticMeshVertexBuffer.GetNumVertices(), LODIdx, SkeletalMeshLODInfo->MorphTargetPositionErrorTolerance)
949         Иначе
949           Если (MorphTargetVertexInfoBuffers.IsMorphCPUDataValid() && !MorphTargetVertexInfoBuffers.IsRHIInitialized())
951             Записывает в TargetMorphTargetVertexInfoBuffers значение &MorphTargetVertexInfoBuffers
952             Вызывает check(TargetMorphTargetVertexInfoBuffers->IsMorphCPUDataValid())
954           Иначе
957             Записывает в TargetMorphTargetVertexInfoBuffers значение &LocalMorphTargetVertexInfoBuffers
958             Вызывает TargetMorphTargetVertexInfoBuffers->InitMorphResources(MorphTargetShaderPlatform, RenderSections, MorphTargets, StaticVertexBuffers.StaticMeshVertexBuffer.GetNumVertices(), LODIdx, SkeletalMeshLODInfo->MorphTargetPositionErrorTolerance)
959             Вызывает check(TargetMorphTargetVertexInfoBuffers->IsMorphCPUDataValid())
962         Операция — Ar << *TargetMorphTargetVertexInfoBuffers
964       Фрагмент с неоднозначным синтаксисом — else
967     Операция — Ar << MorphTargetVertexInfoBuffers
968     Вызывает MorphTargetVertexInfoBuffers.SetResourceName(SkeletalMeshResourceNames::MorphTargetVertexInfoBuffersName)
970     Ветка препроцессора — #if DO_CHECK
971       Объявляет — const FSkeletalMeshLODInfo* SkeletalMeshLODInfo = Owner->GetLODInfo(LODIdx);
972       Объявляет — const float ExpectedPositionPrecision = UE::MorphTargetVertexCodec::ComputePositionPrecision(SkeletalMeshLODInfo->MorphTargetPositionErrorTolerance);
973       Вызывает checkf(FMath::IsNearlyEqualByULP(ExpectedPositionPrecision, MorphTargetVertexInfoBuffers.GetPositionPrecision()), TEXT("Morph target render data position tollerance in the LOD info (%f) for the skeleton %s does not match the expected tolerance (%f)."), MorphTargetVertexInfoBuffers.GetPositionPrecision(), *Owner->GetName(), ExpectedPositionPrecision)
979 Если (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) >= FUE5MainStreamObjectVersion::SkeletalVertexAttributes)
981   Операция — Ar << VertexAttributeBuffers
984 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::SkeletalHalfEdgeData)
986   Объявляет — uint8 ClassStripFlag = 0;
987   Объявляет — const uint8 MeshDeformerStripFlag = 1;
988   Если (Ar.IsCooking() && !IsMeshDeformerSupportedByCookTargetPlatform(*Ar.CookingTarget()))
990     Обновляет ClassStripFlag операцией |= с MeshDeformerStripFlag
993   Объявляет — FStripDataFlags MeshDeformerStripFlags(Ar, ClassStripFlag);
995   Если (!MeshDeformerStripFlags.IsClassDataStripped(MeshDeformerStripFlag))
997     Операция — Ar << HalfEdgeBuffer
998     Вызывает HalfEdgeBuffer.SetResourceName(SkeletalMeshResourceNames::HalfEdgeBufferName)
```

<a id="sym-1351197"></a>

## FSkeletalMeshLODRenderData::SerializeAvailabilityInfo

Source/Runtime/Engine/Private/SkeletalMeshLODRenderData.cpp, строка 1004 · function

```
void FSkeletalMeshLODRenderData::SerializeAvailabilityInfo(FArchive & Ar,int32 LODIdx,bool bAdjacencyDataStripped,bool bNeedsCPUAccess)
```

AST · строки 1004–1036

```
1006 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
1007 Вызывает MultiSizeIndexContainer.SerializeMetaData(Ar, bNeedsCPUAccess)
1008 Если (Ar.IsLoading() && Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) < FUE5ReleaseStreamObjectVersion::RemovingTessellation && !bAdjacencyDataStripped)
1010   Объявляет — FMultiSizeIndexContainer AdjacencyMultiSizeIndexContainer;
1011   Вызывает AdjacencyMultiSizeIndexContainer.SerializeMetaData(Ar, bNeedsCPUAccess)
1013 Вызывает StaticVertexBuffers.StaticMeshVertexBuffer.SerializeMetaData(Ar)
1014 Вызывает StaticVertexBuffers.PositionVertexBuffer.SerializeMetaData(Ar)
1015 Вызывает StaticVertexBuffers.ColorVertexBuffer.SerializeMetaData(Ar)
1016 Если (Ar.IsLoading())
1018   Вызывает SkinWeightVertexBuffer.SetNeedsCPUAccess(bNeedsCPUAccess)
1020 Вызывает SkinWeightVertexBuffer.SerializeMetaData(Ar)
1021 Если (HasClothData())
1023   Вызывает ClothVertexBuffer.SerializeMetaData(Ar)
1025 Вызывает SkinWeightProfilesData.SerializeMetaData(Ar)
1026 Вызывает SkinWeightProfilesData.Init(&SkinWeightVertexBuffer)
1029 Операция — Ar << SourceRayTracingGeometry.RawDataHeader
1031 Если (Ar.IsLoading() && RayTracing::ShouldForceRuntimeBLAS())
1033   Записывает в SourceRayTracingGeometry.RawDataHeader значение FRayTracingGeometryOfflineDataHeader()
```

<a id="sym-1351198"></a>

## FSkeletalMeshLODRenderData::Serialize

Source/Runtime/Engine/Private/SkeletalMeshLODRenderData.cpp, строка 1038 · function

```
void FSkeletalMeshLODRenderData::Serialize(FArchive & Ar,UObject * Owner,int32 Idx)
```

AST с фрагментами · строки 1038–1227

```
1040 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FSkeletalMeshLODRenderData::Serialize"), STAT_SkeletalMeshLODRenderData_Serialize, STATGROUP_LoadTime)
1043 Если (Ar.IsLoading())
1045   Вызывает SetIsDataReady(false)
1048 Объявляет — USkinnedAsset* OwnerMesh = CastChecked<USkinnedAsset>(Owner);
1051 Если (!OwnerMesh)
1053   Завершает вызов без значения
1056 Объявляет — bool bUsingCookedEditorData = false;
1057 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1058   Записывает в bUsingCookedEditorData значение Owner->GetOutermost()->bIsCookedForEditor
1062 Объявляет — const uint8 ClassDataStripFlags = GenerateClassStripFlags(Ar, OwnerMesh, Idx);
1063 Объявляет — FStripDataFlags StripFlags(Ar, ClassDataStripFlags);
1065 Ветка препроцессора — #if WITH_EDITOR
1066   Объявляет — const bool bIsBelowMinLOD = StripFlags.IsClassDataStripped(CDSF_MinLodData) || (Ar.IsCooking() && OwnerMesh && Idx < OwnerMesh->GetPlatformMinLODIdx(Ar.CookingTarget()));
1068   Ветка препроцессора — #else
1069     Объявляет — const bool bIsBelowMinLOD = false;
1071 Объявляет — bool bIsLODCookedOut = false;
1072 Объявляет — bool bInlined = false;
1074 Если (Ar.IsSaving() && !Ar.IsCooking() && !!(Ar.GetPortFlags() & PPF_Duplicate))
1076   Записывает в bInlined значение bStreamedDataInlined
1077   Записывает в bIsLODCookedOut значение bIsBelowMinLOD && bInlined
1078   Операция — Ar << bIsLODCookedOut
1079   Операция — Ar << bInlined
1081 Иначе
1083   Записывает в bIsLODCookedOut значение IsLODCookedOut(Ar.CookingTarget(), OwnerMesh, bIsBelowMinLOD)
1084   Операция — Ar << bIsLODCookedOut
1086   Записывает в bInlined значение bIsLODCookedOut || IsLODInlined(Ar.CookingTarget(), OwnerMesh, Idx, bIsBelowMinLOD)
1087   Операция — Ar << bInlined
1088   Записывает в bStreamedDataInlined значение bInlined
1092 Объявляет — const bool bForceKeepCPUResources = ShouldForceKeepCPUResources();
1093 Объявляет — bool bNeedsCPUAccess = bForceKeepCPUResources;
1095 Если (!StripFlags.IsAudioVisualDataStripped())
1098   Записывает в bNeedsCPUAccess значение ShouldKeepCPUResources(OwnerMesh, Idx, bForceKeepCPUResources)
1101 Если (Ar.IsFilterEditorOnly())
1103   Если (bNeedsCPUAccess)
1105     Вызывает UE_LOGF(LogSkeletalMesh, Verbose, "[%ls] Skeletal Mesh is marked for CPU read.", *OwnerMesh->GetName())
1109 Операция — Ar << RequiredBones
1111 Если (!StripFlags.IsAudioVisualDataStripped() && !bIsLODCookedOut)
1113   Операция — Ar << RenderSections
1114   Операция — Ar << ActiveBoneIndices
1116   Записывает в UnifiedBoneMap значение !RenderSections.IsEmpty() && RenderSections[0].bUnifiedBoneMap ? RenderSections[0].BoneMap : TConstArrayView<FBoneIndexType>()
1118   Ветка препроцессора — #if WITH_EDITOR
1119     Если (Ar.IsSaving())
1121       Объявляет — FSkeletalMeshLODSizeCounter LODSizeCounter;
1122       Вызывает LODSizeCounter.SetSavePackageData(Ar.GetSavePackageData())
1123       Вызывает LODSizeCounter.SetByteSwapping(Ar.IsByteSwapping())
1124       Вызывает SerializeStreamedData(LODSizeCounter, OwnerMesh, Idx, ClassDataStripFlags, bNeedsCPUAccess, bForceKeepCPUResources)
1125       Записывает в BuffersSize значение LODSizeCounter.TotalSize()
1128   Операция — Ar << BuffersSize
1130   Если (Ar.IsFilterEditorOnly())
1132     Объявляет — bool bDiscardBulkData = false;
1134     Ветка препроцессора — #if WITH_EDITOR
1135       Если (Ar.IsSaving())
1137         Объявляет — const int32 MaxNumOptionalLODs = GetNumOptionalLODsAllowed(Ar.CookingTarget(), OwnerMesh);
1138         Объявляет — const int32 OptionalLODIdx = OwnerMesh->GetPlatformMinLODIdx(Ar.CookingTarget()) - Idx;
1139         Записывает в bDiscardBulkData значение OptionalLODIdx > MaxNumOptionalLODs
1141         Объявляет — TArray<uint8> TmpBuff;
1142         Если (!bDiscardBulkData)
1144           Объявляет — FMemoryWriter MemWriter(TmpBuff, true);
1145           Вызывает MemWriter.SetSavePackageData(Ar.GetSavePackageData())
1146           Вызывает MemWriter.SetByteSwapping(Ar.IsByteSwapping())
1147           Вызывает SerializeStreamedData(MemWriter, OwnerMesh, Idx, ClassDataStripFlags, bNeedsCPUAccess, bForceKeepCPUResources)
1150         Объявляет — const uint32 OldBulkDataFlags = StreamingBulkData.GetBulkDataFlags();
1151         Вызывает StreamingBulkData.ClearBulkDataFlags(0xffffffffu)
1152         Если (TmpBuff.Num() > 0)
1154           Вызывает StreamingBulkData.Lock(LOCK_READ_WRITE)
1155           Объявляет — void* BulkDataMem = StreamingBulkData.Realloc(TmpBuff.Num());
1156           Вызывает FMemory::Memcpy(BulkDataMem, TmpBuff.GetData(), TmpBuff.Num())
1157           Вызывает StreamingBulkData.Unlock()
1160         Записывает в bIsLODOptional значение bIsBelowMinLOD
1162         Объявляет — const uint32 BulkDataInlineFlags = bInlined ? BULKDATA_ForceInlinePayload | BULKDATA_SingleUse : BULKDATA_Force_NOT_InlinePayload;
1163         Объявляет — const uint32 BulkDataFlags = (bDiscardBulkData ? 0 : BulkDataInlineFlags) | (bIsLODOptional ? BULKDATA_OptionalPayload : 0);
1166         Вызывает StreamingBulkData.SetBulkDataFlags(BulkDataFlags)
1168         Вызывает StreamingBulkData.Serialize(Ar, Owner, Idx)
1170         Вызывает StreamingBulkData.ClearBulkDataFlags(0xffffffffu)
1171         Вызывает StreamingBulkData.SetBulkDataFlags(OldBulkDataFlags)
1173       Фрагмент с неоднозначным синтаксисом — else
1176     Вызывает StreamingBulkData.Serialize(Ar, Owner, Idx, false)
1177     Записывает в bIsLODOptional значение StreamingBulkData.IsOptional()
1179     Объявляет — const int64 BulkDataSize = StreamingBulkData.GetBulkDataSize();
1180     Если (BulkDataSize == 0)
1182       Записывает в bDiscardBulkData значение true
1183       Записывает в BuffersSize значение 0
1185     Ветка препроцессора — #if WITH_EDITORONLY_DATA
1186       Объявляет — else if (bUsingCookedEditorData && Ar.IsLoading())
1190       Объявляет — TArray<uint8> TempData;
1191       Вызывает TempData.SetNum(BulkDataSize)
1192       Объявляет — void* Dest = TempData.GetData();
1193       Вызывает StreamingBulkData.GetCopy(&Dest)
1195       Объявляет — FMemoryReader MemReader(TempData, true);
1196       Вызывает MemReader.SetByteSwapping(Ar.IsByteSwapping())
1197       Вызывает SerializeStreamedData(MemReader, OwnerMesh, Idx, ClassDataStripFlags, bNeedsCPUAccess, bForceKeepCPUResources)
1202     Если (!bDiscardBulkData)
1204       Вызывает SerializeAvailabilityInfo(Ar, Idx, StripFlags.IsClassDataStripped(CDSF_AdjacencyData_DEPRECATED), bNeedsCPUAccess)
1207     Если (bInlined && Ar.IsLoading() && StreamingBulkData.GetBulkDataSize() > 0)
1209       Объявляет — void* Data = StreamingBulkData.Lock(LOCK_READ_ONLY);
1210       Объявляет — FMemoryReaderView MemReader(MakeMemoryView(Data, StreamingBulkData.GetBulkDataSize()), true);
1211       Вызывает MemReader.SetByteSwapping(Ar.IsByteSwapping())
1212       Вызывает SerializeStreamedData(MemReader, OwnerMesh, Idx, ClassDataStripFlags, bNeedsCPUAccess, bForceKeepCPUResources)
1213       Вызывает StreamingBulkData.Unlock()
1216   Иначе
1216     Если (bInlined)
1218       Вызывает SerializeStreamedData(Ar, OwnerMesh, Idx, ClassDataStripFlags, bNeedsCPUAccess, bForceKeepCPUResources)
1219       Записывает в bIsLODOptional значение false
1223 Если (Ar.IsLoading())
1225   Вызывает SetIsDataReady(true)
```

<a id="sym-1351199"></a>

## FSkeletalMeshLODRenderData::NumNonClothingSections

Source/Runtime/Engine/Private/SkeletalMeshLODRenderData.cpp, строка 1229 · function

```
int32 FSkeletalMeshLODRenderData::NumNonClothingSections() const
```

AST · строки 1229–1246

```
1231 Объявляет — int32 NumSections = RenderSections.Num();
1232 Объявляет — int32 Count = 0;
1234 Цикл — for (int32 i = 0; i < NumSections; i++)
1236   Объявляет — const FSkelMeshRenderSection& Section = RenderSections[i];
1239   Если (!Section.HasClothingData())
1241     Операция — Count++
1245 Возвращает Count
```

<a id="sym-1351200"></a>

## FSkeletalMeshLODRenderData::FindSectionIndex

Source/Runtime/Engine/Private/SkeletalMeshLODRenderData.cpp, строка 1248 · function

```
uint32 FSkeletalMeshLODRenderData::FindSectionIndex(const FSkelMeshRenderSection & Section) const
```

AST · строки 1248–1265

```
1250 Объявляет — const FSkelMeshRenderSection* Start = RenderSections.GetData();
1252 Если (Start == nullptr)
1254   Возвращает -1
1257 Объявляет — uint32 Ret = &Section - Start;
1259 Если (Ret >= (uint32)RenderSections.Num())
1261   Записывает в Ret значение -1
1264 Возвращает Ret
```

<a id="sym-1351201"></a>

## FSkeletalMeshLODRenderData::GetSkinWeightProfileVertexBuffer

Source/Runtime/Engine/Private/SkeletalMeshLODRenderData.cpp, строка 1267 · function

```
FSkinWeightVertexBuffer * FSkeletalMeshLODRenderData::GetSkinWeightProfileVertexBuffer(const FSkinWeightProfileStack & InProfileStack)
```

AST · строки 1267–1299

```
1269 Объявляет — const FSkinWeightProfileStack ProfileStack = InProfileStack.Normalized();
1270 Если (!SkinWeightProfilesData.HasProfileStack(ProfileStack) && !ProfileStack.IsEmpty())
1272   Объявляет — const bool bAllowCPU = FSkinWeightProfilesData::AllowCPU();
1273   Объявляет — const bool bHandleDelayedLoads = FSkinWeightProfilesData::HandleDelayedLoads();
1276   Если (bAllowCPU && ((bHandleDelayedLoads && SkinWeightVertexBuffer.GetDataVertexBuffer()->IsWeightDataValid()) || (!bHandleDelayedLoads && SkinWeightVertexBuffer.GetNeedsCPUAccess())))
1280     Вызывает SkinWeightProfilesData.InitialiseProfileBuffer(ProfileStack)
1282   Иначе
1284     Операция — using EReadbackStatus = FSkinWeightProfilesData::EReadbackStatus;
1285     Объявляет — const EReadbackStatus Status = SkinWeightProfilesData.GetReadbackStatus();
1286     Записывает в SkinWeightProfilesData.PendingProfileStack значение ProfileStack
1287     Если (Status != EReadbackStatus::BufferInitialized)
1292       Вызывает SkinWeightProfilesData.PumpGPUReadback()
1298 Возвращает SkinWeightProfilesData.GetOverrideBuffer(ProfileStack)
```

<a id="sym-1351202"></a>

## FSkeletalMeshLODRenderData::GetTotalFaces

Source/Runtime/Engine/Private/SkeletalMeshLODRenderData.cpp, строка 1301 · function

```
int32 FSkeletalMeshLODRenderData::GetTotalFaces() const
```

AST · строки 1301–1310

```
1303 Объявляет — int32 TotalFaces = 0;
1304 Цикл — for (int32 i = 0; i < RenderSections.Num(); i++)
1306   Обновляет TotalFaces операцией += с RenderSections[i].NumTriangles
1309 Возвращает TotalFaces
```

<a id="sym-1351203"></a>

## FSkeletalMeshLODRenderData::HasClothData

Source/Runtime/Engine/Private/SkeletalMeshLODRenderData.cpp, строка 1312 · function

```
bool FSkeletalMeshLODRenderData::HasClothData() const
```

AST · строки 1312–1322

```
1314 Цикл — for (int32 SectionIdx = 0; SectionIdx<RenderSections.Num(); SectionIdx++)
1316   Если (RenderSections[SectionIdx].HasClothingData())
1318     Возвращает true
1321 Возвращает false
```

<a id="sym-1351204"></a>

## FSkeletalMeshLODRenderData::GetSectionFromVertexIndex

Source/Runtime/Engine/Private/SkeletalMeshLODRenderData.cpp, строка 1324 · function

```
void FSkeletalMeshLODRenderData::GetSectionFromVertexIndex(int32 InVertIndex,int32 & OutSectionIndex,int32 & OutVertIndex) const
```

AST · строки 1324–1348

```
1326 Записывает в OutSectionIndex значение 0
1327 Записывает в OutVertIndex значение 0
1329 Объявляет — int32 VertCount = 0;
1332 Цикл — for (int32 SectionCount = 0; SectionCount < RenderSections.Num(); SectionCount++)
1334   Объявляет — const FSkelMeshRenderSection& Section = RenderSections[SectionCount];
1335   Записывает в OutSectionIndex значение SectionCount
1338   Если (InVertIndex < VertCount + Section.GetNumVertices())
1340     Записывает в OutVertIndex значение InVertIndex - VertCount
1341     Завершает вызов без значения
1343   Обновляет VertCount операцией += с Section.NumVertices
```

<a id="sym-1351205"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/SkeletalMeshLODSettings.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSkeletalMeshLODSettings,Warning,All) const
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1351206"></a>

## USkeletalMeshLODSettings::USkeletalMeshLODSettings

Source/Runtime/Engine/Private/SkeletalMeshLODSettings.cpp, строка 21 · function

```
USkeletalMeshLODSettings::USkeletalMeshLODSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–33

```
22 Инициализирует — : Super(ObjectInitializer)
24 Записывает в bSupportLODStreaming.Default значение false
25 Записывает в MaxNumStreamedLODs.Default значение 0
27 Записывает в MaxNumOptionalLODs.Default значение 0
29 Вызывает MinQualityLevelLod.SetQualityLevelCVarForCooking(GSkeletalMeshMinLodQualityLevelCVarName, GSkeletalMeshMinLodQualityLevelScalabilitySection)
31 Записывает в NoRefStreamingLODBias.Default значение -1
32 Вызывает NoRefStreamingLODBias.SetQualityLevelCVarForCooking(GNoRefBiasQualityLevelCVarName, GNoRefBiasQualityLevelScalabilitySection)
```

<a id="sym-1351207"></a>

## USkeletalMeshLODSettings::GetSettingsForLODLevel

Source/Runtime/Engine/Private/SkeletalMeshLODSettings.cpp, строка 35 · function

```
const FSkeletalMeshLODGroupSettings & USkeletalMeshLODSettings::GetSettingsForLODLevel(const int32 LODIndex) const
```

Границы Ctags · строки 35–48

```
37 Если (LODIndex < LODGroups.Num())
39   Возвращает LODGroups[LODIndex]
43 Вызывает ensureMsgf(false, TEXT("Invalid Skeletal mesh default settings LOD Level"))
46 Объявляет — static FSkeletalMeshLODGroupSettings DefaultReturnValue;
47 Возвращает DefaultReturnValue
```

<a id="sym-1351208"></a>

## USkeletalMeshLODSettings::GetNumberOfSettings

Source/Runtime/Engine/Private/SkeletalMeshLODSettings.cpp, строка 51 · function

```
int32 USkeletalMeshLODSettings::GetNumberOfSettings() const
```

Возвращает результат LODGroups.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает LODGroups.Num()
```

<a id="sym-1351209"></a>

## USkeletalMeshLODSettings::SetLODSettingsToMesh

Source/Runtime/Engine/Private/SkeletalMeshLODSettings.cpp, строка 56 · function

```
bool USkeletalMeshLODSettings::SetLODSettingsToMesh(USkeletalMesh * InMesh,int32 LODIndex) const
```

AST · строки 56–205

```
58 Если (InMesh->IsValidLODIndex(LODIndex) && LODGroups.IsValidIndex(LODIndex))
60   Объявляет — FSkeletalMeshLODInfo* LODInfo = InMesh->GetLODInfo(LODIndex);
61   Объявляет — const FSkeletalMeshLODGroupSettings& Setting = LODGroups[LODIndex];
62   Записывает в LODInfo->ReductionSettings значение Setting.ReductionSettings
63   Записывает в LODInfo->ScreenSize значение Setting.ScreenSize
64   Записывает в LODInfo->LODHysteresis значение Setting.LODHysteresis
65   Записывает в LODInfo->WeightOfPrioritization значение Setting.WeightOfPrioritization
66   Записывает в LODInfo->bAllowMeshDeformer значение Setting.bAllowMeshDeformer
70   Если (Setting.BakePose && (!InMesh->GetSkeleton() || !Setting.BakePose->GetSkeleton()))
72     Записывает в LODInfo->BakePose значение Setting.BakePose
74   Иначе
76     Записывает в LODInfo->BakePose значение nullptr
81   Вызывает LODInfo->BonesToRemove.Reset()
82   Объявляет — const FReferenceSkeleton& RefSkeleton = InMesh->GetRefSkeleton();
86   Вызывает LODInfo->BonesToPrioritize.Reset()
87   Перебор — for (auto& Bone : Setting.BonesToPrioritize)
89     Если (RefSkeleton.FindBoneIndex(Bone) != INDEX_NONE)
91       Вызывает LODInfo->BonesToPrioritize.Add(FBoneReference(Bone))
96   Ветка препроцессора — #if WITH_EDITOR
97     Объявляет — const FSkeletalMeshLODModel* LodModel = InMesh->GetImportedModel()->LODModels.IsValidIndex(LODIndex) ? &(InMesh->GetImportedModel()->LODModels[LODIndex]) : nullptr;
99   Вызывает LODInfo->SectionsToPrioritize.Reset()
100   Перебор — for (const int32 SettingSectionIndex : Setting.SectionsToPrioritize)
102     Объявляет — int32 FinalSettingSectionIndex = SettingSectionIndex;
103     Ветка препроцессора — #if WITH_EDITOR
104       Если (LodModel)
107         Записывает в FinalSettingSectionIndex значение INDEX_NONE
108         Цикл — for (int32 SectionIndex = 0; SectionIndex < LodModel->Sections.Num(); ++SectionIndex)
110           Объявляет — const FSkelMeshSection& Section = LodModel->Sections[SectionIndex];
111           Если (Section.ChunkedParentSectionIndex == INDEX_NONE && SettingSectionIndex == Section.OriginalDataSectionIndex)
113             Записывает в FinalSettingSectionIndex значение Section.OriginalDataSectionIndex
114             Выходит из ближайшего цикла или switch — break;
119     Если (FinalSettingSectionIndex != INDEX_NONE)
121       Вызывает LODInfo->SectionsToPrioritize.AddUnique(FSectionReference(FinalSettingSectionIndex))
125   Если (Setting.BoneFilterActionOption == EBoneFilterActionOption::Remove)
127     Цикл — for (int32 BoneListIndex = 0; BoneListIndex < Setting.BoneList.Num(); ++BoneListIndex)
129       Объявляет — const int32 BoneIndex = RefSkeleton.FindBoneIndex(Setting.BoneList[BoneListIndex].BoneName);
131       Если (BoneIndex != INDEX_NONE)
134         Если (Setting.BoneList[BoneListIndex].bExcludeSelf == false)
136           Вызывает LODInfo->BonesToRemove.Add(FBoneReference(Setting.BoneList[BoneListIndex].BoneName))
138         Иначе
140           Объявляет — TArray<int32> ChildBones;
141           Если (RefSkeleton.GetDirectChildBones(BoneIndex, ChildBones) > 0)
143             Цикл — for (int32 ChildIndex = 0; ChildIndex < ChildBones.Num(); ++ChildIndex)
145               Вызывает LODInfo->BonesToRemove.Add(FBoneReference(RefSkeleton.GetBoneName(ChildBones[ChildIndex])))
152   Иначе
152     Если (Setting.BoneFilterActionOption == EBoneFilterActionOption::Keep)
155       Объявляет — auto AddChain = [](const FReferenceSkeleton& InRefSkeleton, int32 InBoneIndex, TArray<int32>& InOutBoneIndices) { int32 BoneIndex = InBoneIndex; while (BoneIndex != INDEX_NONE) { InOutBoneIndices.AddUnique(BoneIndex); BoneIndex = InRefSkeleton.GetParentIndex(BoneIndex); } };
165       Объявляет — TArray<int32> BoneIndices;
168       Цикл — for (int32 BoneListIndex = 0; BoneListIndex < Setting.BoneList.Num(); ++BoneListIndex)
170         Объявляет — const int32 BoneIndex = RefSkeleton.FindBoneIndex(Setting.BoneList[BoneListIndex].BoneName);
171         Если (BoneIndex != INDEX_NONE)
174           Если (Setting.BoneList[BoneListIndex].bExcludeSelf == false)
176             Вызывает AddChain(RefSkeleton, BoneIndex, BoneIndices)
178           Иначе
181             Объявляет — int32 ParentIndex = RefSkeleton.GetParentIndex(BoneIndex);
182             Если (ParentIndex != INDEX_NONE)
184               Вызывает AddChain(RefSkeleton, ParentIndex, BoneIndices)
191       Объявляет — const TArray<FMeshBoneInfo>& MeshRefInfo = RefSkeleton.GetRefBoneInfo();
192       Цикл — for (int32 BoneIndex = 0; BoneIndex<MeshRefInfo.Num(); ++BoneIndex)
194         Если (!BoneIndices.Contains(BoneIndex))
196           Вызывает LODInfo->BonesToRemove.Add(FBoneReference(MeshRefInfo[BoneIndex].Name))
201   Возвращает true
204 Возвращает false
```

<a id="sym-1351210"></a>

## USkeletalMeshLODSettings::SetLODSettingsToMesh::__anonfe58794a0102

Source/Runtime/Engine/Private/SkeletalMeshLODSettings.cpp, строка 156 · function

```
USkeletalMeshLODSettings::SetLODSettingsToMesh::__anonfe58794a0102(const FReferenceSkeleton& InRefSkeleton, int32 InBoneIndex, TArray<int32>& InOutBoneIndices)
```

Лямбда AST · строки 156–163

```
155 Захват лямбды — []
157 Объявляет — int32 BoneIndex = InBoneIndex;
158 Цикл с условием — while (BoneIndex != INDEX_NONE)
160   Вызывает InOutBoneIndices.AddUnique(BoneIndex)
161   Записывает в BoneIndex значение InRefSkeleton.GetParentIndex(BoneIndex)
```

<a id="sym-1351211"></a>

## USkeletalMeshLODSettings::SetLODSettingsToMesh

Source/Runtime/Engine/Private/SkeletalMeshLODSettings.cpp, строка 207 · function

```
int32 USkeletalMeshLODSettings::SetLODSettingsToMesh(USkeletalMesh * InMesh) const
```

AST · строки 207–232

```
209 Если (InMesh)
211   Вызывает InMesh->SetMinLod(MinLod)
212   Вызывает InMesh->SetQualityLevelMinLod(MinQualityLevelLod)
213   Вызывает InMesh->SetDisableBelowMinLodStripping(DisableBelowMinLodStripping)
214   Вызывает InMesh->SetNoRefStreamingLODBias(NoRefStreamingLODBias)
215   Ветка препроцессора — #if WITH_EDITORONLY_DATA
216     Вызывает InMesh->SetOverrideLODStreamingSettings(bOverrideLODStreamingSettings)
217     Вызывает InMesh->SetSupportLODStreaming(bSupportLODStreaming)
218     Вызывает InMesh->SetMaxNumStreamedLODs(MaxNumStreamedLODs)
219     Вызывает InMesh->SetMaxNumOptionalLODs(MaxNumOptionalLODs)
222   Объявляет — const int32 NumSettings = FMath::Min(LODGroups.Num(), InMesh->GetLODNum());
223   Цикл — for (int32 Index = 0; Index < NumSettings; ++Index)
225     Вызывает SetLODSettingsToMesh(InMesh, Index)
228   Возвращает NumSettings
231 Возвращает 0
```

<a id="sym-1351212"></a>

## USkeletalMeshLODSettings::SetLODSettingsFromMesh

Source/Runtime/Engine/Private/SkeletalMeshLODSettings.cpp, строка 234 · function

```
int32 USkeletalMeshLODSettings::SetLODSettingsFromMesh(USkeletalMesh * InMesh)
```

AST · строки 234–310

```
237 Если (InMesh)
239   Записывает в MinLod значение InMesh->GetMinLod()
240   Записывает в MinQualityLevelLod значение InMesh->GetQualityLevelMinLod()
241   Записывает в DisableBelowMinLodStripping значение InMesh->GetDisableBelowMinLodStripping()
242   Записывает в NoRefStreamingLODBias значение InMesh->GetNoRefStreamingLODBias()
243   Ветка препроцессора — #if WITH_EDITORONLY_DATA
244     Записывает в bOverrideLODStreamingSettings значение InMesh->GetOverrideLODStreamingSettings()
245     Записывает в bSupportLODStreaming значение InMesh->GetSupportLODStreaming()
246     Записывает в MaxNumStreamedLODs значение InMesh->GetMaxNumStreamedLODs()
247     Записывает в MaxNumOptionalLODs значение InMesh->GetMaxNumOptionalLODs()
250   Объявляет — const int32 NumSettings = InMesh->GetLODNum();
251   Вызывает LODGroups.Reset(NumSettings)
252   Вызывает LODGroups.AddDefaulted(NumSettings)
254   Цикл — for (int32 Index = 0; Index < NumSettings; ++Index)
256     Объявляет — FSkeletalMeshLODInfo* LODInfo = InMesh->GetLODInfo(Index);
257     Объявляет — FSkeletalMeshLODGroupSettings& Setting = LODGroups[Index];
258     Записывает в Setting.ReductionSettings значение LODInfo->ReductionSettings
259     Записывает в Setting.ScreenSize значение LODInfo->ScreenSize
260     Записывает в Setting.LODHysteresis значение LODInfo->LODHysteresis
262     Вызывает Setting.BonesToPrioritize.Reset()
263     Перебор — for (auto& Bone : LODInfo->BonesToPrioritize)
265       Вызывает Setting.BonesToPrioritize.Add(Bone.BoneName)
268     Ветка препроцессора — #if WITH_EDITOR
271       Объявляет — const FSkeletalMeshLODModel& LodModel = InMesh->GetImportedModel()->LODModels[Index];
273     Вызывает Setting.SectionsToPrioritize.Reset()
274     Перебор — for (const FSectionReference& SectionReference : LODInfo->SectionsToPrioritize)
276       Объявляет — int32 FinalSettingSectionIndex = SectionReference.SectionIndex;
277       Ветка препроцессора — #if WITH_EDITOR
279         Если (!SectionReference.IsValidToEvaluate(LodModel))
281           Записывает в FinalSettingSectionIndex значение INDEX_NONE
284       Если (FinalSettingSectionIndex != INDEX_NONE)
286         Вызывает Setting.SectionsToPrioritize.AddUnique(FinalSettingSectionIndex)
290     Записывает в Setting.WeightOfPrioritization значение LODInfo->WeightOfPrioritization
291     Записывает в Setting.BakePose значение LODInfo->BakePose
292     Записывает в Setting.BoneFilterActionOption значение EBoneFilterActionOption::Remove
295     Цикл — for (int32 BoneIndex = 0; BoneIndex < LODInfo->BonesToRemove.Num(); ++BoneIndex)
297       Объявляет — FBoneFilter NewFilter;
298       Записывает в NewFilter.bExcludeSelf значение false
299       Записывает в NewFilter.BoneName значение LODInfo->BonesToRemove[BoneIndex].BoneName
300       Вызывает Setting.BoneList.Add(NewFilter)
303     Записывает в Setting.bAllowMeshDeformer значение LODInfo->bAllowMeshDeformer
306   Возвращает NumSettings
309 Возвращает 0
```

<a id="sym-1351213"></a>

## USkeletalMeshLODSettings::PostEditChangeProperty

Source/Runtime/Engine/Private/SkeletalMeshLODSettings.cpp, строка 313 · function

```
void USkeletalMeshLODSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 313–328

```
315 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
318 Цикл — for (FThreadSafeObjectIterator Iter(USkeletalMesh::StaticClass()); Iter; ++Iter)
320   Объявляет — USkeletalMesh* Mesh = Cast<USkeletalMesh>(*Iter);
322   Если (Mesh->GetLODSettings() == this)
325     Вызывает SetLODSettingsToMesh(Mesh)
```

<a id="sym-1351214"></a>

## USkeletalMeshLODSettings::Serialize

Source/Runtime/Engine/Private/SkeletalMeshLODSettings.cpp, строка 331 · function

```
void USkeletalMeshLODSettings::Serialize(FArchive & Ar)
```

AST · строки 331–353

```
333 Вызывает Super::Serialize(Ar)
335 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
336 Вызывает Ar.UsingCustomVersion(FEditorObjectVersion::GUID)
338 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::ConvertReductionSettingOptions)
340   Цикл — for (int32 Index = 0; Index < LODGroups.Num(); ++Index)
342     Объявляет — FSkeletalMeshOptimizationSettings& ReductionSettings = LODGroups[Index].ReductionSettings;
344     Записывает в ReductionSettings.ReductionMethod значение SMOT_TriangleOrDeviation
345     Если (ReductionSettings.MaxDeviationPercentage == 0.f)
349       Записывает в ReductionSettings.MaxDeviationPercentage значение 1.f
```

<a id="sym-1351215"></a>

## FSkeletalMeshLODGroupSettings::GetReductionSettings

Source/Runtime/Engine/Private/SkeletalMeshLODSettings.cpp, строка 358 · function

```
FSkeletalMeshOptimizationSettings FSkeletalMeshLODGroupSettings::GetReductionSettings() const
```

AST · строки 358–361

```
360 Возвращает ReductionSettings
```

<a id="sym-1351216"></a>

## FSkeletalMeshLODGroupSettings::GetScreenSize

Source/Runtime/Engine/Private/SkeletalMeshLODSettings.cpp, строка 363 · function

```
const float FSkeletalMeshLODGroupSettings::GetScreenSize() const
```

AST · строки 363–366

```
365 Возвращает ScreenSize.Default
```

<a id="sym-1351217"></a>

## FSkeletalMeshMerge::FSkeletalMeshMerge

Source/Runtime/Engine/Private/SkeletalMeshMerge.cpp, строка 29 · function

```
FSkeletalMeshMerge::FSkeletalMeshMerge(USkeletalMesh * InMergeMesh,const TArray<USkeletalMesh * > & InSrcMeshList,const TArray<FSkelMeshMergeSectionMapping> & InForceSectionMapping,int32 InStripTopLODs,EMeshBufferAccess InMeshBufferAccess,const FSkelMeshMergeUVTransformMapping * InSectionUVTransforms)
```

AST · строки 29–43

```
35 Инициализирует — : MergeMesh(InMergeMesh) , SrcMeshList(InSrcMeshList) , StripTopLODs(InStripTopLODs) , MeshBufferAccess(InMeshBufferAccess) , ForceSectionMapping(InForceSectionMapping) , SectionUVTransforms(InSectionUVTransforms)
42 Вызывает check(MergeMesh)
```

<a id="sym-1351218"></a>

## FSkeletalMeshMerge::FSkeletalMeshMerge

Source/Runtime/Engine/Private/SkeletalMeshMerge.cpp, строка 46 · function

```
FSkeletalMeshMerge::FSkeletalMeshMerge(USkeletalMesh * InMergeMesh,const TArray<USkeletalMesh * > & InSrcMeshList,const TArray<FSkelMeshMergeSectionMapping> & InForceSectionMapping,int32 InStripTopLODs,EMeshBufferAccess InMeshBufferAccess,PRAGMA_DISABLE_DEPRECATION_WARNINGS FSkelMeshMergeUVTransforms * InSectionUVTransforms)
```

AST с фрагментами · строки 46–77

```
54 Инициализирует — : MergeMesh(InMergeMesh) , SrcMeshList(InSrcMeshList) , StripTopLODs(InStripTopLODs) , MeshBufferAccess(InMeshBufferAccess) , ForceSectionMapping(InForceSectionMapping) PRAGMA_DISABLE_DEPRECATION_WARNINGS , SectionUVTransforms(&DummySectionUVTransforms)
63 Если (InSectionUVTransforms)
65   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS for (int32 MeshIdx = 0;
66   Операция — MeshIdx < InSrcMeshList.Num()
66   Фрагмент с неоднозначным синтаксисом — ++MeshIdx)
68   Если (MeshIdx < InSectionUVTransforms->UVTransformsPerMesh.Num())
70     Объявляет — const TArray<FTransform>& OldPerMeshTransforms = InSectionUVTransforms->UVTransformsPerMesh[MeshIdx];
71     Объявляет — FSkelMeshMergeMeshUVTransforms& NewPerMeshTransforms = DummySectionUVTransforms.UVTransformsPerMesh.AddDefaulted_GetRef();
72     Записывает в NewPerMeshTransforms.UVTransforms значение OldPerMeshTransforms
75   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1351219"></a>

## FSkeletalMeshMerge::DoMerge

Source/Runtime/Engine/Private/SkeletalMeshMerge.cpp, строка 107 · function

```
bool FSkeletalMeshMerge::DoMerge(TArray<FRefPoseOverride> * RefPoseOverrides)
```

AST · строки 107–112

```
109 Вызывает MergeSkeleton(RefPoseOverrides)
111 Возвращает FinalizeMesh()
```

<a id="sym-1351220"></a>

## FSkeletalMeshMerge::MergeSkeleton

Source/Runtime/Engine/Private/SkeletalMeshMerge.cpp, строка 114 · function

```
void FSkeletalMeshMerge::MergeSkeleton(const TArray<FRefPoseOverride> * RefPoseOverrides)
```

AST · строки 114–143

```
118 Вызывает MergeMesh->ReleaseResources()
119 Вызывает MergeMesh->ReleaseResourcesFence.Wait()
123 Вызывает BuildReferenceSkeleton(SrcMeshList, NewRefSkeleton, MergeMesh->GetSkeleton())
126 Вызывает MergeMesh->SetRefSkeleton(NewRefSkeleton)
128 Вызывает BuildSockets(SrcMeshList)
132 Если (RefPoseOverrides)
134   Вызывает OverrideReferenceSkeletonPose(*RefPoseOverrides, NewRefSkeleton, MergeMesh->GetSkeleton())
135   Вызывает OverrideMergedSockets(*RefPoseOverrides)
141 Вызывает MergeMesh->GetRefBasesInvMatrix().Empty()
142 Вызывает MergeMesh->CalculateInvRefMatrices()
```

<a id="sym-1351221"></a>

## FSkeletalMeshMerge::FinalizeMesh

Source/Runtime/Engine/Private/SkeletalMeshMerge.cpp, строка 145 · function

```
bool FSkeletalMeshMerge::FinalizeMesh()
```

AST · строки 145–272

```
147 Объявляет — bool Result = true;
151 Объявляет — int32 MaxNumLODs = CalculateLodCount(SrcMeshList);
153 Если (MaxNumLODs == -1)
155   Вызывает UE_LOGF(LogSkeletalMesh, Warning, "FSkeletalMeshMerge: Invalid source mesh list")
156   Возвращает false
159 Вызывает ReleaseResources(MaxNumLODs)
163 Вызывает SrcMeshInfo.Empty()
164 Вызывает SrcMeshInfo.AddZeroed(SrcMeshList.Num())
166 Цикл — for (int32 MeshIdx = 0; MeshIdx < SrcMeshList.Num(); MeshIdx++)
168   Объявляет — USkeletalMesh* SrcMesh = SrcMeshList[MeshIdx];
169   Если (SrcMesh)
171     Если (SrcMesh->GetHasVertexColors())
173       Вызывает MergeMesh->SetHasVertexColors(true)
174       Ветка препроцессора — #if WITH_EDITORONLY_DATA
175         Вызывает MergeMesh->SetVertexColorGuid(FGuid::NewGuid())
179     Объявляет — FMergeMeshInfo& MeshInfo = SrcMeshInfo[MeshIdx];
180     Вызывает MeshInfo.SrcToDestRefSkeletonMap.AddUninitialized(SrcMesh->GetRefSkeleton().GetRawBoneNum())
182     Цикл — for (int32 i = 0; i < SrcMesh->GetRefSkeleton().GetRawBoneNum(); i++)
184       Объявляет — FName SrcBoneName = SrcMesh->GetRefSkeleton().GetBoneName(i);
185       Объявляет — int32 DestBoneIndex = NewRefSkeleton.FindBoneIndex(SrcBoneName);
187       Если (DestBoneIndex == INDEX_NONE)
192         Записывает в DestBoneIndex значение 0
195       Записывает в MeshInfo.SrcToDestRefSkeletonMap[i] значение DestBoneIndex
201 Если (Result)
205   Объявляет — TArray<uint32> PerLODNumUVSets;
206   Объявляет — TArray<uint32> PerLODMaxBoneInfluences;
207   Объявляет — TArray<bool> PerLODUse16BitBoneIndex;
208   Вызывает PerLODNumUVSets.AddZeroed(MaxNumLODs)
209   Вызывает PerLODMaxBoneInfluences.AddZeroed(MaxNumLODs)
210   Вызывает PerLODUse16BitBoneIndex.AddZeroed(MaxNumLODs)
213   Цикл — for (int32 MeshIdx = 0; MeshIdx < SrcMeshList.Num(); MeshIdx++)
215     Объявляет — USkeletalMesh* SrcSkelMesh = SrcMeshList[MeshIdx];
216     Объявляет — FSkeletalMeshRenderData* SrcResource = SrcSkelMesh->GetResourceForRendering();
218     Цикл — for (int32 LODIdx = 0; LODIdx < MaxNumLODs; LODIdx++)
220       Если (SrcResource->LODRenderData.IsValidIndex(LODIdx))
222         Объявляет — uint32& NumUVSets = PerLODNumUVSets[LODIdx];
223         Записывает в NumUVSets значение FMath::Max(NumUVSets, SrcResource->LODRenderData[LODIdx].GetNumTexCoords())
225         Записывает в PerLODMaxBoneInfluences[LODIdx] значение FMath::Max(PerLODMaxBoneInfluences[LODIdx], SrcResource->LODRenderData[LODIdx].GetVertexBufferMaxBoneInfluences())
226         Обновляет PerLODUse16BitBoneIndex[LODIdx] операцией |= с SrcResource->LODRenderData[LODIdx].DoesVertexBufferUse16BitBoneIndex()
232   Вызывает MergeMesh->AllocateResourceForRendering()
233   Цикл — for (int32 LODIdx = 0; LODIdx < MaxNumLODs; LODIdx++)
235     Объявляет — const FSkeletalMeshLODInfo* LODInfoPtr = MergeMesh->GetLODInfo(LODIdx);
236     Объявляет — bool bUseFullPrecisionUVs = LODInfoPtr ? LODInfoPtr->BuildSettings.bUseFullPrecisionUVs : false;
237     Если (!bUseFullPrecisionUVs)
239       Вызывает GENERATE_LOD_MODEL(TGPUSkinVertexFloat16Uvs, PerLODNumUVSets[LODIdx])
241     Иначе
243       Вызывает GENERATE_LOD_MODEL(TGPUSkinVertexFloat32Uvs, PerLODNumUVSets[LODIdx])
248   Объявляет — FSkeletalMeshRenderData* MergeResource = MergeMesh->GetResourceForRendering();
249   Если (MergeResource)
251     Вызывает MergeResource->InitUnifiedBoneMapFromLODs()
255   Если (!ProcessMergeMesh())
257     Записывает в Result значение false
262   Если (!GIsEditor)
264     Записывает в MergeMesh->NeverStream значение true
268   Вызывает MergeMesh->InitResources()
271 Возвращает Result
```

<a id="sym-1351222"></a>

## FSkeletalMeshMerge::MergeBoneMap

Source/Runtime/Engine/Private/SkeletalMeshMerge.cpp, строка 281 · function

```
void FSkeletalMeshMerge::MergeBoneMap(TArray<FBoneIndexType> & MergedBoneMap,TArray<FBoneIndexType> & BoneMapToMergedBoneMap,const TArray<FBoneIndexType> & BoneMap)
```

AST · строки 281–288

```
283 Вызывает BoneMapToMergedBoneMap.AddUninitialized( BoneMap.Num() )
284 Цикл — for( int32 IdxB=0; IdxB < BoneMap.Num(); IdxB++ )
286   Записывает в BoneMapToMergedBoneMap[IdxB] значение MergedBoneMap.AddUnique( BoneMap[IdxB] )
```

<a id="sym-1351223"></a>

## BoneMapToNewRefSkel

Source/Runtime/Engine/Private/SkeletalMeshMerge.cpp, строка 290 · function

```
void BoneMapToNewRefSkel(const TArray<FBoneIndexType> & InBoneMap,const TArray<int32> & SrcToDestRefSkeletonMap,TArray<FBoneIndexType> & OutBoneMap)
```

AST · строки 290–300

```
292 Вызывает OutBoneMap.Empty()
293 Вызывает OutBoneMap.AddUninitialized(InBoneMap.Num())
295 Цикл — for(int32 i=0; i<InBoneMap.Num(); i++)
297   Вызывает check(InBoneMap[i] < SrcToDestRefSkeletonMap.Num())
298   Записывает в OutBoneMap[i] значение SrcToDestRefSkeletonMap[InBoneMap[i]]
```

<a id="sym-1351224"></a>

## FSkeletalMeshMerge::GenerateNewSectionArray

Source/Runtime/Engine/Private/SkeletalMeshMerge.cpp, строка 307 · function

```
void FSkeletalMeshMerge::GenerateNewSectionArray(TArray<FNewSectionInfo> & NewSectionArray,int32 LODIdx)
```

AST · строки 307–426

```
310 Вызывает NewSectionArray.Empty()
311 Цикл — for( int32 MeshIdx=0; MeshIdx < SrcMeshList.Num(); MeshIdx++ )
314   Объявляет — USkeletalMesh* SrcMesh = SrcMeshList[MeshIdx];
316   Если ( SrcMesh )
318     Объявляет — FSkeletalMeshRenderData* SrcResource = SrcMesh->GetResourceForRendering();
319     Объявляет — int32 SourceLODIdx = FMath::Min(LODIdx, SrcResource->LODRenderData.Num()-1);
320     Объявляет — FSkeletalMeshLODRenderData& SrcLODData = SrcResource->LODRenderData[SourceLODIdx];
321     Объявляет — FSkeletalMeshLODInfo& SrcLODInfo = *(SrcMesh->GetLODInfo(SourceLODIdx));
324     Цикл — for( int32 SectionIdx=0; SectionIdx < SrcLODData.RenderSections.Num(); SectionIdx++ )
326       Объявляет — int32 MaterialId = -1;
329       Если ( ForceSectionMapping.Num() == SrcMeshList.Num() && ForceSectionMapping.IsValidIndex(MeshIdx) && ForceSectionMapping[MeshIdx].SectionIDs.IsValidIndex(SectionIdx) )
333         Записывает в MaterialId значение ForceSectionMapping[MeshIdx].SectionIDs[SectionIdx]
336       Объявляет — FSkelMeshRenderSection& Section = SrcLODData.RenderSections[SectionIdx];
339       Объявляет — TArray<FBoneIndexType> DestChunkBoneMap;
340       Вызывает BoneMapToNewRefSkel(Section.BoneMap, SrcMeshInfo[MeshIdx].SrcToDestRefSkeletonMap, DestChunkBoneMap)
344       Объявляет — int32 MaterialIndex = Section.MaterialIndex;
346       Если (SrcLODInfo.LODMaterialMap.IsValidIndex(SectionIdx) && SrcLODInfo.LODMaterialMap[SectionIdx] != INDEX_NONE && SrcMesh->GetMaterials().Num() > 0)
348         Записывает в MaterialIndex значение FMath::Clamp<int32>( SrcLODInfo.LODMaterialMap[SectionIdx], 0, SrcMesh->GetMaterials().Num() - 1)
351       Объявляет — const FSkeletalMaterial& SkeletalMaterial = SrcMesh->GetMaterials()[MaterialIndex];
352       Объявляет — UMaterialInterface* Material = SkeletalMaterial.MaterialInterface;
356       Объявляет — int32 FoundIdx = INDEX_NONE;
357       Цикл — for( int32 Idx=0; Idx < NewSectionArray.Num(); Idx++ )
359         Объявляет — FNewSectionInfo& NewSectionInfo = NewSectionArray[Idx];
361         Если ( (MaterialId == -1 && Material == NewSectionInfo.Material) || (MaterialId != -1 && MaterialId == NewSectionInfo.MaterialId) )
364           Вызывает check(NewSectionInfo.MergeSections.Num())
367           Объявляет — TArray<FBoneIndexType> TempMergedBoneMap(NewSectionInfo.MergedBoneMap);
368           Объявляет — TArray<FBoneIndexType> TempBoneMapToMergedBoneMap;
369           Вызывает MergeBoneMap(TempMergedBoneMap,TempBoneMapToMergedBoneMap,DestChunkBoneMap)
371           Объявляет — TArray<FTransform> SrcUVTransform;
372           Если (SectionUVTransforms != nullptr && MeshIdx < SectionUVTransforms->UVTransformsPerMesh.Num())
374             Записывает в SrcUVTransform значение SectionUVTransforms->UVTransformsPerMesh[MeshIdx].UVTransforms
378           Объявляет — FMergeSectionInfo& MergeSectionInfo = *new(NewSectionInfo.MergeSections) FMergeSectionInfo( SrcMesh, &SrcLODData.RenderSections[SectionIdx], SrcUVTransform );
385           Записывает в MergeSectionInfo.BoneMapToMergedBoneMap значение TempBoneMapToMergedBoneMap
388           Записывает в NewSectionInfo.MergedBoneMap значение TempMergedBoneMap
391           Записывает в FoundIdx значение Idx
392           Выходит из ближайшего цикла или switch — break;
397       Если ( FoundIdx == INDEX_NONE )
400         Объявляет — const FName& MaterialSlotName = SkeletalMaterial.MaterialSlotName;
401         Объявляет — const FMeshUVChannelInfo& UVChannelData = SkeletalMaterial.UVChannelData;
402         Объявляет — FNewSectionInfo& NewSectionInfo = *new(NewSectionArray) FNewSectionInfo(Material, MaterialId, MaterialSlotName, UVChannelData);
404         Записывает в NewSectionInfo.MergedBoneMap значение DestChunkBoneMap
406         Объявляет — TArray<FTransform> SrcUVTransform;
407         Если (SectionUVTransforms != nullptr && MeshIdx < SectionUVTransforms->UVTransformsPerMesh.Num())
409           Записывает в SrcUVTransform значение SectionUVTransforms->UVTransformsPerMesh[MeshIdx].UVTransforms
412         Объявляет — FMergeSectionInfo& MergeSectionInfo = *new(NewSectionInfo.MergeSections) FMergeSectionInfo( SrcMesh, &SrcLODData.RenderSections[SectionIdx], SrcUVTransform);
417         Вызывает MergeSectionInfo.BoneMapToMergedBoneMap.Empty( DestChunkBoneMap.Num() )
418         Цикл — for( int32 i=0; i < DestChunkBoneMap.Num(); i++ )
420           Вызывает MergeSectionInfo.BoneMapToMergedBoneMap.Add((FBoneIndexType)i)
```

<a id="sym-1351225"></a>

## FSkeletalMeshMerge::CopyVertexFromSource

Source/Runtime/Engine/Private/SkeletalMeshMerge.cpp, строка 429 · function

```
void FSkeletalMeshMerge::CopyVertexFromSource(VertexDataType & DestVert,const FSkeletalMeshLODRenderData & SrcLODData,int32 SourceVertIdx,const FMergeSectionInfo & MergeSectionInfo)
```

AST · строки 429–454

```
431 Записывает в DestVert.Position значение SrcLODData.StaticVertexBuffers.PositionVertexBuffer.VertexPosition(SourceVertIdx)
432 Записывает в DestVert.TangentX значение SrcLODData.StaticVertexBuffers.StaticMeshVertexBuffer.VertexTangentX(SourceVertIdx)
433 Записывает в DestVert.TangentZ значение SrcLODData.StaticVertexBuffers.StaticMeshVertexBuffer.VertexTangentZ(SourceVertIdx)
436 Объявляет — uint32 LODNumTexCoords = SrcLODData.StaticVertexBuffers.StaticMeshVertexBuffer.GetNumTexCoords();
437 Объявляет — const uint32 ValidLoopCount = FMath::Min(VertexDataType::NumTexCoords, LODNumTexCoords);
438 Цикл — for (uint32 UVIndex = 0; UVIndex < ValidLoopCount; ++UVIndex)
440   Объявляет — FVector2D UVs = FVector2D(SrcLODData.StaticVertexBuffers.StaticMeshVertexBuffer.GetVertexUV_Typed<VertexDataType::StaticMeshVertexUVType>(SourceVertIdx, UVIndex));
441   Если (UVIndex < (uint32)MergeSectionInfo.UVTransforms.Num())
443     Объявляет — FVector Transformed = MergeSectionInfo.UVTransforms[UVIndex].TransformPosition(FVector(UVs, 1.f));
444     Записывает в UVs значение FVector2D(Transformed.X, Transformed.Y)
446   Записывает в DestVert.UVs[UVIndex] значение FVector2f(UVs)
450 Цикл — for (uint32 UVIndex = ValidLoopCount; UVIndex < VertexDataType::NumTexCoords; ++UVIndex)
452   Записывает в DestVert.UVs[UVIndex] значение FVector2f::ZeroVector
```

<a id="sym-1351226"></a>

## FSkeletalMeshMerge::GenerateLODModel

Source/Runtime/Engine/Private/SkeletalMeshMerge.cpp, строка 461 · function

```
void FSkeletalMeshMerge::GenerateLODModel(int32 LODIdx)
```

AST · строки 461–860

```
464 Объявляет — FSkeletalMeshRenderData* MergeResource = MergeMesh->GetResourceForRendering();
465 Вызывает check(MergeResource)
467 Объявляет — FSkeletalMeshLODRenderData& MergeLODData = *new FSkeletalMeshLODRenderData;
468 Вызывает MergeResource->LODRenderData.Add(&MergeLODData)
470 Объявляет — FSkeletalMeshLODInfo& MergeLODInfo = MergeMesh->AddLODInfo();
471 Записывает в MergeLODInfo.ScreenSize значение MergeLODInfo.LODHysteresis = UE_MAX_FLT
474 Объявляет — TArray<FNewSectionInfo> NewSectionArray;
475 Вызывает GenerateNewSectionArray( NewSectionArray, LODIdx )
477 Объявляет — uint32 MaxIndex = 0;
480 Объявляет — TArray< VertexDataType > MergedVertexBuffer;
482 Объявляет — TArray< FSkinWeightInfo > MergedSkinWeightBuffer;
484 Объявляет — TArray< FColor > MergedColorBuffer;
486 Объявляет — TArray<uint32> MergedIndexBuffer;
489 Объявляет — uint32 TotalNumUVs = 0;
491 Объявляет — uint32 SourceMaxBoneInfluences = 0;
492 Объявляет — bool bSourceUse16BitBoneIndex = false;
494 Цикл — for( int32 CreateIdx=0; CreateIdx < NewSectionArray.Num(); CreateIdx++ )
496   Объявляет — FNewSectionInfo& NewSectionInfo = NewSectionArray[CreateIdx];
500   Цикл — for( int32 Idx=0; Idx < NewSectionInfo.MergedBoneMap.Num(); Idx++ )
502     Вызывает MergeLODData.ActiveBoneIndices.AddUnique( NewSectionInfo.MergedBoneMap[Idx] )
506   Объявляет — FSkelMeshRenderSection& Section = *new(MergeLODData.RenderSections) FSkelMeshRenderSection;
510   Записывает в Section.BoneMap значение NewSectionInfo.MergedBoneMap
513   Записывает в Section.NumVertices значение 0
516   Записывает в Section.BaseVertexIndex значение MergedVertexBuffer.Num()
519   Вызывает check(MergeMesh->GetMaterials().Num() == MaterialIds.Num())
520   Объявляет — int32 MatIndex;
521   Если (NewSectionInfo.MaterialId == -1)
523     Записывает в MatIndex значение MergeMesh->GetMaterials().Find(NewSectionInfo.Material)
525   Иначе
527     Записывает в MatIndex значение MaterialIds.Find(NewSectionInfo.MaterialId)
531   Если (MatIndex == INDEX_NONE)
533     Объявляет — FSkeletalMaterial SkeletalMaterial(NewSectionInfo.Material, true, false, NewSectionInfo.SlotName);
534     Записывает в SkeletalMaterial.UVChannelData значение NewSectionInfo.UVChannelData
535     Вызывает MergeMesh->GetMaterials().Add(SkeletalMaterial)
536     Вызывает MaterialIds.Add(NewSectionInfo.MaterialId)
537     Записывает в Section.MaterialIndex значение MergeMesh->GetMaterials().Num()-1
539   Иначе
541     Записывает в Section.MaterialIndex значение MatIndex
545   Записывает в Section.NumTriangles значение 0
547   Записывает в Section.BaseIndex значение MergedIndexBuffer.Num()
549   Объявляет — FMeshUVChannelInfo& MergedUVData = MergeMesh->GetMaterials()[Section.MaterialIndex].UVChannelData;
552   Цикл — for( int32 MergeIdx=0; MergeIdx < NewSectionInfo.MergeSections.Num(); MergeIdx++ )
554     Объявляет — FMergeSectionInfo& MergeSectionInfo = NewSectionInfo.MergeSections[MergeIdx];
555     Объявляет — int32 SourceLODIdx = FMath::Min(LODIdx, MergeSectionInfo.SkelMesh->GetResourceForRendering()->LODRenderData.Num()-1);
558     Объявляет — const int32 NewSectionMatId = MergeSectionInfo.Section->MaterialIndex;
559     Если (MergeSectionInfo.SkelMesh->GetMaterials().IsValidIndex(NewSectionMatId))
561       Объявляет — const FMeshUVChannelInfo& NewSectionUVData = MergeSectionInfo.SkelMesh->GetMaterials()[NewSectionMatId].UVChannelData;
562       Цикл — for (int32 i = 0; i < MAX_TEXCOORDS; i++)
564         Объявляет — const float NewSectionUVDensity = NewSectionUVData.LocalUVDensities[i];
565         Объявляет — float& UVDensity = MergedUVData.LocalUVDensities[i];
567         Записывает в UVDensity значение FMath::Max(UVDensity, NewSectionUVDensity)
572     Объявляет — const FSkeletalMeshLODInfo& SrcLODInfo = *(MergeSectionInfo.SkelMesh->GetLODInfo(SourceLODIdx));
575     Записывает в MergeLODInfo.ScreenSize.Default значение FMath::Min<float>(MergeLODInfo.ScreenSize.Default, SrcLODInfo.ScreenSize.Default)
576     Ветка препроцессора — #if WITH_EDITORONLY_DATA
577       Перебор — for(const TPair<FName, float>& PerPlatform : SrcLODInfo.ScreenSize.PerPlatform)
579         Объявляет — float* Value = MergeLODInfo.ScreenSize.PerPlatform.Find(PerPlatform.Key);
580         Если (Value)
582           Записывает в *Value значение FMath::Min<float>(PerPlatform.Value, *Value)
584         Иначе
586           Вызывает MergeLODInfo.ScreenSize.PerPlatform.Add(PerPlatform.Key, PerPlatform.Value)
590     Обновляет MergeLODInfo.BuildSettings.bUseFullPrecisionUVs операцией |= с SrcLODInfo.BuildSettings.bUseFullPrecisionUVs
591     Обновляет MergeLODInfo.BuildSettings.bUseBackwardsCompatibleF16TruncUVs операцией |= с SrcLODInfo.BuildSettings.bUseBackwardsCompatibleF16TruncUVs
592     Обновляет MergeLODInfo.BuildSettings.bUseHighPrecisionTangentBasis операцией |= с SrcLODInfo.BuildSettings.bUseHighPrecisionTangentBasis
594     Записывает в MergeLODInfo.LODHysteresis значение FMath::Min<float>(MergeLODInfo.LODHysteresis,SrcLODInfo.LODHysteresis)
597     Объявляет — const FSkeletalMeshLODRenderData& SrcLODData = MergeSectionInfo.SkelMesh->GetResourceForRendering()->LODRenderData[SourceLODIdx];
600     Цикл — for( int32 Idx=0; Idx < SrcLODData.RequiredBones.Num(); Idx++ )
602       Объявляет — FName SrcLODBoneName = MergeSectionInfo.SkelMesh->GetRefSkeleton().GetBoneName(SrcLODData.RequiredBones[Idx] );
603       Объявляет — int32 MergeBoneIndex = NewRefSkeleton.FindBoneIndex(SrcLODBoneName);
605       Если (MergeBoneIndex != INDEX_NONE)
607         Вызывает MergeLODData.RequiredBones.AddUnique(MergeBoneIndex)
612     Обновляет Section.NumVertices операцией += с MergeSectionInfo.Section->NumVertices
615     Объявляет — const int32 NumTotalVertices = MergeSectionInfo.Section->NumVertices;
618     Объявляет — const int32 MaxVertIdx = FMath::Min<int32>( MergeSectionInfo.Section->BaseVertexIndex + NumTotalVertices, SrcLODData.StaticVertexBuffers.PositionVertexBuffer.GetNumVertices() );
623     Объявляет — const int32 MaxColorIdx = SrcLODData.StaticVertexBuffers.ColorVertexBuffer.GetNumVertices();
626     Объявляет — const uint32 MaxBoneInfluences = SrcLODData.GetSkinWeightVertexBuffer()->GetMaxBoneInfluences();
627     Объявляет — const bool bUse16BitBoneIndex = SrcLODData.GetSkinWeightVertexBuffer()->Use16BitBoneIndex();
629     Записывает в SourceMaxBoneInfluences значение FMath::Max(SourceMaxBoneInfluences, MaxBoneInfluences)
630     Обновляет bSourceUse16BitBoneIndex операцией |= с bUse16BitBoneIndex
633     Записывает в Section.MaxBoneInfluences значение MaxBoneInfluences
636     Объявляет — const uint32 LODNumTexCoords = SrcLODData.StaticVertexBuffers.StaticMeshVertexBuffer.GetNumTexCoords();
637     Если (TotalNumUVs < LODNumTexCoords)
639       Записывает в TotalNumUVs значение LODNumTexCoords
644     Объявляет — const int32 CurrentBaseVertexIndex = MergedVertexBuffer.Num();
646     Цикл — for( int32 VertIdx=MergeSectionInfo.Section->BaseVertexIndex; VertIdx < MaxVertIdx; VertIdx++ )
649       Объявляет — VertexDataType& DestVert = MergedVertexBuffer[MergedVertexBuffer.AddUninitialized()];
650       Объявляет — FSkinWeightInfo& DestWeight = MergedSkinWeightBuffer[MergedSkinWeightBuffer.AddUninitialized()];
652       Вызывает CopyVertexFromSource<VertexDataType>(DestVert, SrcLODData, VertIdx, MergeSectionInfo)
654       Записывает в DestWeight значение SrcLODData.GetSkinWeightVertexBuffer()->GetVertexSkinWeights(VertIdx)
657       Если ( MergeMesh->GetHasVertexColors() )
659         Если ( VertIdx < MaxColorIdx )
661           Объявляет — const FColor& SrcColor = SrcLODData.StaticVertexBuffers.ColorVertexBuffer.VertexColor(VertIdx);
662           Вызывает MergedColorBuffer.Add(SrcColor)
664         Иначе
666           Объявляет — const FColor ColorWhite(255, 255, 255);
667           Вызывает MergedColorBuffer.Add(ColorWhite)
672       Цикл — for( uint32 Idx=0; Idx < MAX_TOTAL_INFLUENCES; Idx++ )
674         Если (DestWeight.InfluenceWeights[Idx] > 0)
676           Вызывает checkSlow(MergeSectionInfo.BoneMapToMergedBoneMap.IsValidIndex(DestWeight.InfluenceBones[Idx]))
677           Записывает в DestWeight.InfluenceBones[Idx] значение (FBoneIndexType)MergeSectionInfo.BoneMapToMergedBoneMap[DestWeight.InfluenceBones[Idx]]
683     Обновляет Section.NumTriangles операцией += с MergeSectionInfo.Section->NumTriangles
686     Объявляет — const int32 MaxIndexIdx = FMath::Min<int32>( MergeSectionInfo.Section->BaseIndex + MergeSectionInfo.Section->NumTriangles * 3, SrcLODData.MultiSizeIndexContainer.GetIndexBuffer()->Num() );
690     Цикл — for (int32 IndexIdx = MergeSectionInfo.Section->BaseIndex; IndexIdx < MaxIndexIdx; IndexIdx++)
692       Объявляет — uint32 SrcIndex = SrcLODData.MultiSizeIndexContainer.GetIndexBuffer()->Get(IndexIdx);
695       Вызывает checkSlow(SrcIndex >= MergeSectionInfo.Section->BaseVertexIndex)
696       Объявляет — uint32 DstIndex = SrcIndex - MergeSectionInfo.Section->BaseVertexIndex + CurrentBaseVertexIndex;
697       Вызывает checkSlow(DstIndex < (uint32)MergedVertexBuffer.Num())
700       Вызывает MergedIndexBuffer.Add(DstIndex)
701       Если (MaxIndex < DstIndex)
703         Записывает в MaxIndex значение DstIndex
709     Если (MergeSectionInfo.Section->DuplicatedVerticesBuffer.bHasOverlappingVertices)
711       Если (Section.DuplicatedVerticesBuffer.bHasOverlappingVertices)
714         Объявляет — int32 StartIndex = Section.DuplicatedVerticesBuffer.DupVertData.Num();
715         Объявляет — int32 StartVertex = Section.DuplicatedVerticesBuffer.DupVertIndexData.Num();
716         Вызывает Section.DuplicatedVerticesBuffer.DupVertData.ResizeBuffer(StartIndex + MergeSectionInfo.Section->DuplicatedVerticesBuffer.DupVertData.Num())
717         Вызывает Section.DuplicatedVerticesBuffer.DupVertIndexData.ResizeBuffer(Section.NumVertices)
719         Объявляет — uint8* VertData = Section.DuplicatedVerticesBuffer.DupVertData.GetDataPointer();
720         Объявляет — uint8* IndexData = Section.DuplicatedVerticesBuffer.DupVertIndexData.GetDataPointer();
721         Цикл — for (int32 i = StartIndex; i < Section.DuplicatedVerticesBuffer.DupVertData.Num(); ++i)
723           Обновляет *((uint32*)(VertData + i * sizeof(uint32))) операцией += с CurrentBaseVertexIndex - MergeSectionInfo.Section->BaseVertexIndex
725         Цикл — for (uint32 i = StartVertex; i < Section.NumVertices; ++i)
727           Обновляет ((FIndexLengthPair*)(IndexData + i * sizeof(FIndexLengthPair)))->Index операцией += с StartIndex
730       Иначе
732         Записывает в Section.DuplicatedVerticesBuffer.DupVertData значение MergeSectionInfo.Section->DuplicatedVerticesBuffer.DupVertData
733         Записывает в Section.DuplicatedVerticesBuffer.DupVertIndexData значение MergeSectionInfo.Section->DuplicatedVerticesBuffer.DupVertIndexData
734         Объявляет — uint8* VertData = Section.DuplicatedVerticesBuffer.DupVertData.GetDataPointer();
735         Цикл — for (int32 i = 0; i < Section.DuplicatedVerticesBuffer.DupVertData.Num(); ++i)
737           Обновляет *((uint32*)(VertData + i * sizeof(uint32))) операцией += с CurrentBaseVertexIndex - MergeSectionInfo.Section->BaseVertexIndex
740       Записывает в Section.DuplicatedVerticesBuffer.bHasOverlappingVertices значение true
742     Иначе
744       Вызывает Section.DuplicatedVerticesBuffer.DupVertData.ResizeBuffer(1)
745       Вызывает Section.DuplicatedVerticesBuffer.DupVertIndexData.ResizeBuffer(Section.NumVertices)
747       Объявляет — uint8* VertData = Section.DuplicatedVerticesBuffer.DupVertData.GetDataPointer();
748       Объявляет — uint8* IndexData = Section.DuplicatedVerticesBuffer.DupVertIndexData.GetDataPointer();
750       Вызывает FMemory::Memzero(IndexData, Section.NumVertices * sizeof(FIndexLengthPair))
751       Вызывает FMemory::Memzero(VertData, sizeof(uint32))
760 Объявляет — bool bAnySourceHasUnifiedBoneMap = false;
761 Перебор — for (USkeletalMesh* SrcMesh : SrcMeshList)
763   Если (SrcMesh && SrcMesh->GetResourceForRendering() && SrcMesh->GetResourceForRendering()->HasUnifiedBoneMap())
765     Записывает в bAnySourceHasUnifiedBoneMap значение true
766     Выходит из ближайшего цикла или switch — break;
770 Если (bAnySourceHasUnifiedBoneMap)
773   Объявляет — TArray<FBoneIndexType> UnifiedBoneMap;
774   Перебор — for (const FSkelMeshRenderSection& Section : MergeLODData.RenderSections)
776     Вызывает UnifiedBoneMap.Append(Section.BoneMap)
778   Вызывает UnifiedBoneMap.Sort()
779   Вызывает UnifiedBoneMap.SetNum(Algo::Unique(UnifiedBoneMap))
783   Перебор — for (FSkelMeshRenderSection& Section : MergeLODData.RenderSections)
786     Объявляет — TArray<uint32> RemapTable;
787     Вызывает RemapTable.SetNumUninitialized(Section.BoneMap.Num())
788     Цикл — for (int32 OldIndex = 0; OldIndex < Section.BoneMap.Num(); ++OldIndex)
790       Объявляет — const int32 UnifiedIndex = UnifiedBoneMap.Find(Section.BoneMap[OldIndex]);
791       Вызывает check(UnifiedIndex != INDEX_NONE)
792       Записывает в RemapTable[OldIndex] значение (uint32)UnifiedIndex
796     Цикл — for (uint32 VertIdx = 0; VertIdx < Section.NumVertices; ++VertIdx)
798       Объявляет — FSkinWeightInfo& Weight = MergedSkinWeightBuffer[Section.BaseVertexIndex + VertIdx];
800       Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < MAX_TOTAL_INFLUENCES; ++InfluenceIndex)
802         Если (Weight.InfluenceWeights[InfluenceIndex] > 0)
804           Записывает в Weight.InfluenceBones[InfluenceIndex] значение (FBoneIndexType)RemapTable[Weight.InfluenceBones[InfluenceIndex]]
809     Записывает в Section.BoneMap значение UnifiedBoneMap
810     Записывает в Section.bUnifiedBoneMap значение true
814   Если (!MergeLODData.RenderSections.IsEmpty())
816     Записывает в MergeLODData.UnifiedBoneMap значение MergeLODData.RenderSections[0].BoneMap
821 Объявляет — const bool bNeedsCPUAccess = (MeshBufferAccess == EMeshBufferAccess::ForceCPUAndGPU);
824 Вызывает MergeLODData.RequiredBones.Sort()
825 Вызывает MergeMesh->GetRefSkeleton().EnsureParentsExistAndSort(MergeLODData.ActiveBoneIndices)
828 Вызывает MergeLODData.StaticVertexBuffers.StaticMeshVertexBuffer.SetUseFullPrecisionUVs(MergeLODInfo.BuildSettings.bUseFullPrecisionUVs)
830 Вызывает MergeLODData.StaticVertexBuffers.PositionVertexBuffer.Init(MergedVertexBuffer.Num(), bNeedsCPUAccess)
831 Вызывает MergeLODData.StaticVertexBuffers.StaticMeshVertexBuffer.Init(MergedVertexBuffer.Num(), TotalNumUVs, bNeedsCPUAccess)
833 Объявляет — bool bUseBackwardsCompatibleF16TruncUVs = MergeLODInfo.BuildSettings.bUseBackwardsCompatibleF16TruncUVs;
835 Цикл — for (int i = 0; i < MergedVertexBuffer.Num(); i++)
837   Записывает в MergeLODData.StaticVertexBuffers.PositionVertexBuffer.VertexPosition(i) значение MergedVertexBuffer[i].Position
838   Вызывает MergeLODData.StaticVertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(i, MergedVertexBuffer[i].TangentX.ToFVector3f(), MergedVertexBuffer[i].GetTangentY(), MergedVertexBuffer[i].TangentZ.ToFVector3f())
839   Цикл — for (uint32 j = 0; j < TotalNumUVs; j++)
841     Вызывает MergeLODData.StaticVertexBuffers.StaticMeshVertexBuffer.SetVertexUV(i, j, MergedVertexBuffer[i].UVs[j], bUseBackwardsCompatibleF16TruncUVs)
845 Вызывает MergeLODData.SkinWeightVertexBuffer.SetMaxBoneInfluences(SourceMaxBoneInfluences)
846 Вызывает MergeLODData.SkinWeightVertexBuffer.SetUse16BitBoneIndex(bSourceUse16BitBoneIndex)
847 Вызывает MergeLODData.SkinWeightVertexBuffer.SetNeedsCPUAccess(bNeedsCPUAccess)
850 Записывает в MergeLODData.SkinWeightVertexBuffer значение MergedSkinWeightBuffer
852 Если ( MergeMesh->GetHasVertexColors() )
854   Вызывает MergeLODData.StaticVertexBuffers.ColorVertexBuffer.InitFromColorArray(MergedColorBuffer)
858 Объявляет — const uint8 DataTypeSize = (MaxIndex < MAX_uint16) ? sizeof(uint16) : sizeof(uint32);
859 Вызывает MergeLODData.MultiSizeIndexContainer.RebuildIndexBuffer(DataTypeSize, MergedIndexBuffer)
```

<a id="sym-1351227"></a>

## FSkeletalMeshMerge::ProcessMergeMesh

Source/Runtime/Engine/Private/SkeletalMeshMerge.cpp, строка 866 · function

```
bool FSkeletalMeshMerge::ProcessMergeMesh()
```

AST · строки 866–897

```
868 Объявляет — bool Result=true;
871 Объявляет — bool bNeedsInit=true;
873 Цикл — for( int32 MeshIdx=0; MeshIdx < SrcMeshList.Num(); MeshIdx++ )
875   Объявляет — USkeletalMesh* SrcMesh = SrcMeshList[MeshIdx];
876   Если ( SrcMesh )
878     Если ( bNeedsInit )
881       Вызывает MergeMesh->SetImportedBounds(SrcMesh->GetImportedBounds())
883       Записывает в bNeedsInit значение false
885     Иначе
888       Вызывает MergeMesh->SetImportedBounds(MergeMesh->GetImportedBounds() + SrcMesh->GetImportedBounds())
893 Вызывает MergeMesh->GetRefBasesInvMatrix().Empty()
894 Вызывает MergeMesh->CalculateInvRefMatrices()
896 Возвращает Result
```

<a id="sym-1351228"></a>

## FSkeletalMeshMerge::CalculateLodCount

Source/Runtime/Engine/Private/SkeletalMeshMerge.cpp, строка 899 · function

```
int32 FSkeletalMeshMerge::CalculateLodCount(const TArray<USkeletalMesh * > & SourceMeshList) const
```

AST · строки 899–925

```
901 Объявляет — int32 LodCount = INT_MAX;
903 Цикл — for (int32 i = 0, MeshCount = SourceMeshList.Num(); i < MeshCount; ++i)
905   Объявляет — USkeletalMesh* SourceMesh = SourceMeshList[i];
907   Если (SourceMesh)
909     Записывает в LodCount значение FMath::Min<int32>(LodCount, SourceMesh->GetLODNum())
913 Если (LodCount == INT_MAX)
915   Возвращает -1
921 Обновляет LodCount операцией -= с StripTopLODs
922 Записывает в LodCount значение FMath::Max(LodCount, 1)
924 Возвращает LodCount
```

<a id="sym-1351229"></a>

## FSkeletalMeshMerge::BuildReferenceSkeleton

Source/Runtime/Engine/Private/SkeletalMeshMerge.cpp, строка 927 · function

```
void FSkeletalMeshMerge::BuildReferenceSkeleton(const TArray<USkeletalMesh * > & SourceMeshList,FReferenceSkeleton & RefSkeleton,const USkeleton * SkeletonAsset)
```

AST · строки 927–983

```
929 Вызывает RefSkeleton.Empty()
933 Объявляет — FReferenceSkeletonModifier RefSkelModifier(RefSkeleton, SkeletonAsset);
935 Цикл — for (int32 MeshIndex = 0; MeshIndex < SourceMeshList.Num(); ++MeshIndex)
937   Объявляет — USkeletalMesh* SourceMesh = SourceMeshList[MeshIndex];
939   Если (!SourceMesh)
941     Переходит к следующей итерации — continue;
946   Если (RefSkeleton.GetRawBoneNum() == 0)
948     Записывает в RefSkeleton значение SourceMesh->GetRefSkeleton()
949     Переходит к следующей итерации — continue;
954   Цикл — for (int32 i = 1; i < SourceMesh->GetRefSkeleton().GetRawBoneNum(); ++i)
956     Объявляет — FName SourceBoneName = SourceMesh->GetRefSkeleton().GetBoneName(i);
957     Объявляет — int32 TargetBoneIndex = RefSkeleton.FindRawBoneIndex(SourceBoneName);
961     Если (TargetBoneIndex != INDEX_NONE)
963       Переходит к следующей итерации — continue;
968     Объявляет — int32 SourceParentIndex = SourceMesh->GetRefSkeleton().GetParentIndex(i);
969     Объявляет — FName SourceParentName = SourceMesh->GetRefSkeleton().GetBoneName(SourceParentIndex);
970     Объявляет — int32 TargetParentIndex = RefSkeleton.FindRawBoneIndex(SourceParentName);
972     Если (TargetParentIndex == INDEX_NONE)
974       Переходит к следующей итерации — continue;
977     Объявляет — FMeshBoneInfo MeshBoneInfo = SourceMesh->GetRefSkeleton().GetRefBoneInfo()[i];
978     Записывает в MeshBoneInfo.ParentIndex значение TargetParentIndex
980     Вызывает RefSkelModifier.Add(MeshBoneInfo, SourceMesh->GetRefSkeleton().GetRefBonePose()[i])
```

<a id="sym-1351230"></a>

## FSkeletalMeshMerge::OverrideReferenceSkeletonPose

Source/Runtime/Engine/Private/SkeletalMeshMerge.cpp, строка 985 · function

```
void FSkeletalMeshMerge::OverrideReferenceSkeletonPose(const TArray<FRefPoseOverride> & PoseOverrides,FReferenceSkeleton & TargetSkeleton,const USkeleton * SkeletonAsset)
```

AST · строки 985–1023

```
987 Цикл — for (int32 i = 0, PoseMax = PoseOverrides.Num(); i < PoseMax; ++i)
989   Объявляет — const FRefPoseOverride& PoseOverride = PoseOverrides[i];
990   Объявляет — const FReferenceSkeleton& SourceSkeleton = PoseOverride.SkeletalMesh->GetRefSkeleton();
992   Объявляет — FReferenceSkeletonModifier RefSkelModifier(TargetSkeleton, SkeletonAsset);
994   Цикл — for (int32 j = 0, BoneMax = PoseOverride.Overrides.Num(); j < BoneMax; ++j)
996     Объявляет — const FName& BoneName = PoseOverride.Overrides[j].BoneName;
997     Объявляет — int32 SourceBoneIndex = SourceSkeleton.FindBoneIndex(BoneName);
999     Если (SourceBoneIndex != INDEX_NONE)
1001       Объявляет — bool bOverrideBone = (PoseOverride.Overrides[j].OverrideMode == FRefPoseOverride::ChildrenOnly) ? false : true;
1003       Если (bOverrideBone)
1005         Вызывает OverrideReferenceBonePose(SourceBoneIndex, SourceSkeleton, RefSkelModifier)
1008       Объявляет — bool bOverrideChildren = (PoseOverride.Overrides[j].OverrideMode == FRefPoseOverride::BoneOnly) ? false : true;
1010       Если (bOverrideChildren)
1012         Цикл — for (int32 ChildBoneIndex = SourceBoneIndex + 1; ChildBoneIndex < SourceSkeleton.GetRawBoneNum(); ++ChildBoneIndex)
1014           Если (SourceSkeleton.BoneIsChildOf(ChildBoneIndex, SourceBoneIndex))
1016             Вызывает OverrideReferenceBonePose(ChildBoneIndex, SourceSkeleton, RefSkelModifier)
```

<a id="sym-1351231"></a>

## FSkeletalMeshMerge::OverrideReferenceBonePose

Source/Runtime/Engine/Private/SkeletalMeshMerge.cpp, строка 1025 · function

```
bool FSkeletalMeshMerge::OverrideReferenceBonePose(int32 SourceBoneIndex,const FReferenceSkeleton & SourceSkeleton,FReferenceSkeletonModifier & TargetSkeleton)
```

AST · строки 1025–1039

```
1027 Объявляет — FName BoneName = SourceSkeleton.GetBoneName(SourceBoneIndex);
1028 Объявляет — int32 TargetBoneIndex = TargetSkeleton.GetReferenceSkeleton().FindBoneIndex(BoneName);
1030 Если (TargetBoneIndex != INDEX_NONE)
1032   Объявляет — const FTransform& SourceBoneTransform = SourceSkeleton.GetRefBonePose()[SourceBoneIndex];
1033   Вызывает TargetSkeleton.UpdateRefPoseTransform(TargetBoneIndex, SourceBoneTransform)
1035   Возвращает true
1038 Возвращает false
```

<a id="sym-1351232"></a>

## FSkeletalMeshMerge::ReleaseResources

Source/Runtime/Engine/Private/SkeletalMeshMerge.cpp, строка 1041 · function

```
void FSkeletalMeshMerge::ReleaseResources(int32 Slack)
```

AST · строки 1041–1051

```
1043 Объявляет — FSkeletalMeshRenderData* Resource = MergeMesh->GetResourceForRendering();
1044 Если (Resource)
1046   Вызывает Resource->LODRenderData.Empty(Slack)
1049 Вызывает MergeMesh->SetNumSourceModels(0)
1050 Вызывает MergeMesh->GetMaterials().Empty()
```

<a id="sym-1351233"></a>

## FSkeletalMeshMerge::AddSocket

Source/Runtime/Engine/Private/SkeletalMeshMerge.cpp, строка 1053 · function

```
bool FSkeletalMeshMerge::AddSocket(const USkeletalMeshSocket * NewSocket,bool bIsSkeletonSocket)
```

AST · строки 1053–1082

```
1055 Объявляет — TArray<TObjectPtr<USkeletalMeshSocket>>& MergeMeshSockets = MergeMesh->GetMeshOnlySocketList();
1058 Перебор — for (USkeletalMeshSocket const * const ExistingSocket : MergeMeshSockets)
1060   Если (ExistingSocket->SocketName == NewSocket->SocketName)
1062     Возвращает false
1070 Если (bIsSkeletonSocket && MergeMesh->GetSkeleton())
1072   Если (MergeMesh->GetSkeleton()->Sockets.Num() > 0)
1074     Возвращает false
1078 Объявляет — USkeletalMeshSocket* NewSocketDuplicate = CastChecked<USkeletalMeshSocket>(StaticDuplicateObject(NewSocket, MergeMesh));
1079 Вызывает MergeMeshSockets.Add(NewSocketDuplicate)
1081 Возвращает true
```

<a id="sym-1351234"></a>

## FSkeletalMeshMerge::AddSockets

Source/Runtime/Engine/Private/SkeletalMeshMerge.cpp, строка 1084 · function

```
void FSkeletalMeshMerge::AddSockets(const TArray<USkeletalMeshSocket * > & NewSockets,bool bAreSkeletonSockets)
```

AST · строки 1084–1090

```
1086 Перебор — for (USkeletalMeshSocket* NewSocket : NewSockets)
1088   Вызывает AddSocket(NewSocket, bAreSkeletonSockets)
```

<a id="sym-1351235"></a>

## FSkeletalMeshMerge::BuildSockets

Source/Runtime/Engine/Private/SkeletalMeshMerge.cpp, строка 1092 · function

```
void FSkeletalMeshMerge::BuildSockets(const TArray<USkeletalMesh * > & SourceMeshList)
```

AST · строки 1092–1120

```
1094 Объявляет — TArray<TObjectPtr<USkeletalMeshSocket>>& MeshSocketList = MergeMesh->GetMeshOnlySocketList();
1095 Вызывает MeshSocketList.Empty()
1099 Перебор — for (USkeletalMesh const * const SourceMesh : SourceMeshList)
1101   Если (SourceMesh)
1103     Объявляет — const TArray<USkeletalMeshSocket*>& NewMeshSocketList = SourceMesh->GetMeshOnlySocketList();
1104     Вызывает AddSockets(NewMeshSocketList, false)
1110 Перебор — for (USkeletalMesh const * const SourceMesh : SourceMeshList)
1112   Если (SourceMesh && SourceMesh->GetSkeleton())
1114     Объявляет — const TArray<USkeletalMeshSocket*>& NewSkeletonSocketList = SourceMesh->GetSkeleton()->Sockets;
1115     Вызывает AddSockets(NewSkeletonSocketList, true)
1119 Вызывает MergeMesh->RebuildSocketMap()
```

<a id="sym-1351236"></a>

## FSkeletalMeshMerge::OverrideSocket

Source/Runtime/Engine/Private/SkeletalMeshMerge.cpp, строка 1122 · function

```
void FSkeletalMeshMerge::OverrideSocket(const USkeletalMeshSocket * SourceSocket)
```

AST · строки 1122–1138

```
1124 Объявляет — TArray<TObjectPtr<USkeletalMeshSocket>>& SocketList = MergeMesh->GetMeshOnlySocketList();
1126 Цикл — for (int32 i = 0, SocketCount = SocketList.Num(); i < SocketCount; ++i)
1128   Объявляет — USkeletalMeshSocket* TargetSocket = SocketList[i];
1130   Если (TargetSocket->SocketName == SourceSocket->SocketName)
1132     Записывает в TargetSocket->BoneName значение SourceSocket->BoneName
1133     Записывает в TargetSocket->RelativeLocation значение SourceSocket->RelativeLocation
1134     Записывает в TargetSocket->RelativeRotation значение SourceSocket->RelativeRotation
1135     Записывает в TargetSocket->RelativeScale значение SourceSocket->RelativeScale
```

<a id="sym-1351237"></a>

## FSkeletalMeshMerge::OverrideBoneSockets

Source/Runtime/Engine/Private/SkeletalMeshMerge.cpp, строка 1140 · function

```
void FSkeletalMeshMerge::OverrideBoneSockets(const FName & BoneName,const TArray<USkeletalMeshSocket * > & SourceSocketList)
```

AST · строки 1140–1151

```
1142 Цикл — for (int32 i = 0, SourceSocketCount = SourceSocketList.Num(); i < SourceSocketCount; ++i)
1144   Объявляет — const USkeletalMeshSocket* SourceSocket = SourceSocketList[i];
1146   Если (SourceSocket->BoneName == BoneName)
1148     Вызывает OverrideSocket(SourceSocket)
```

<a id="sym-1351238"></a>

## FSkeletalMeshMerge::OverrideMergedSockets

Source/Runtime/Engine/Private/SkeletalMeshMerge.cpp, строка 1153 · function

```
void FSkeletalMeshMerge::OverrideMergedSockets(const TArray<FRefPoseOverride> & PoseOverrides)
```

AST · строки 1153–1204

```
1155 Цикл — for (int32 i = 0, PoseMax = PoseOverrides.Num(); i < PoseMax; ++i)
1157   Объявляет — const FRefPoseOverride& PoseOverride = PoseOverrides[i];
1158   Объявляет — const FReferenceSkeleton& SourceSkeleton = PoseOverride.SkeletalMesh->GetRefSkeleton();
1161   Если (!ensure(PoseOverride.SkeletalMesh->GetSkeleton()))
1163     Переходит к следующей итерации — continue;
1166   Объявляет — const TArray<USkeletalMeshSocket*>& SkeletonSocketList = PoseOverride.SkeletalMesh->GetSkeleton()->Sockets;
1167   Объявляет — const TArray<USkeletalMeshSocket*>& MeshSocketList = const_cast<USkeletalMesh*>(PoseOverride.SkeletalMesh)->GetMeshOnlySocketList();
1169   Цикл — for (int32 j = 0, BoneMax = PoseOverride.Overrides.Num(); j < BoneMax; ++j)
1171     Объявляет — const FName& BoneName = PoseOverride.Overrides[j].BoneName;
1172     Объявляет — int32 SourceBoneIndex = SourceSkeleton.FindBoneIndex(BoneName);
1174     Если (SourceBoneIndex != INDEX_NONE)
1176       Объявляет — bool bOverrideBone = (PoseOverride.Overrides[j].OverrideMode == FRefPoseOverride::ChildrenOnly) ? false : true;
1178       Если (bOverrideBone)
1180         Вызывает OverrideBoneSockets(BoneName, SkeletonSocketList)
1181         Вызывает OverrideBoneSockets(BoneName, MeshSocketList)
1184       Объявляет — bool bOverrideChildren = (PoseOverride.Overrides[j].OverrideMode == FRefPoseOverride::BoneOnly) ? false : true;
1186       Если (bOverrideChildren)
1188         Цикл — for (int32 ChildBoneIndex = SourceBoneIndex + 1; ChildBoneIndex < SourceSkeleton.GetRawBoneNum(); ++ChildBoneIndex)
1190           Если (SourceSkeleton.BoneIsChildOf(ChildBoneIndex, SourceBoneIndex))
1192             Объявляет — FName ChildBoneName = SourceSkeleton.GetBoneName(ChildBoneIndex);
1194             Вызывает OverrideBoneSockets(ChildBoneName, SkeletonSocketList)
1195             Вызывает OverrideBoneSockets(ChildBoneName, MeshSocketList)
1203 Вызывает MergeMesh->RebuildSocketMap()
```

<a id="sym-1351239"></a>

## FSkeletalMeshModel::FSkeletalMeshModel

Source/Runtime/Engine/Private/SkeletalMeshModel.cpp, строка 14 · function

```
FSkeletalMeshModel::FSkeletalMeshModel()
```

AST · строки 14–17

```
15 Инициализирует — : bGuidIsHash(false)
16 Пустое тело функции.
```

<a id="sym-1351240"></a>

## FSkeletalMeshModel::Serialize

Source/Runtime/Engine/Private/SkeletalMeshModel.cpp, строка 19 · function

```
void FSkeletalMeshModel::Serialize(FArchive & Ar,USkinnedAsset * Owner)
```

AST · строки 19–110

```
21 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FSkeletalMeshModel::Serialize"), STAT_SkeletalMeshModel_Serialize, STATGROUP_LoadTime)
22 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
23 Вызывает Ar.UsingCustomVersion(FSkeletalMeshCustomVersion::GUID)
24 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
26 Объявляет — bool bIsEditorDataStripped = false;
27 Если (Ar.IsSaving() || (Ar.IsLoading() && Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::AllowSkeletalMeshToReduceTheBaseLOD))
29   Объявляет — FStripDataFlags StripFlags(Ar);
30   Записывает в bIsEditorDataStripped значение StripFlags.IsEditorDataStripped()
33 Вызывает LODModels.Serialize(Ar, Owner)
36 Если (Ar.IsLoading() && Ar.CustomVer(FSkeletalMeshCustomVersion::GUID) < FSkeletalMeshCustomVersion::SplitModelAndRenderData)
38   Вызывает GenerateGUIDFromHash(Owner)
41 Иначе
43   Операция — Ar << SkeletalMeshModelGUID
44   Операция — Ar << bGuidIsHash
47 Если (!bIsEditorDataStripped)
49   Если (Ar.IsLoading() && (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::AllowSkeletalMeshToReduceTheBaseLOD) && (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::ConvertReductionBaseSkeletalMeshBulkDataToInlineReductionCacheData))
53     Вызывает FReductionBaseSkeletalMeshBulkData::Serialize(Ar, OriginalReductionSourceMeshData_DEPRECATED, Owner)
55     Вызывает InlineReductionCacheDatas.Reserve(OriginalReductionSourceMeshData_DEPRECATED.Num())
56     Цикл — for (int32 LodIndex = 0; LodIndex < OriginalReductionSourceMeshData_DEPRECATED.Num(); ++LodIndex)
58       Если (!LODModels.IsValidIndex(LodIndex))
60         Выходит из ближайшего цикла или switch — break;
62       Объявляет — bool bNeedToUseReductionData = true;
63       Если (const FSkeletalMeshLODInfo* LODInfo = Owner->GetLODInfo(LodIndex))
65         Если (!LODInfo->bHasBeenSimplified)
67           Записывает в bNeedToUseReductionData значение false
70       Если (bNeedToUseReductionData)
72         Если (FReductionBaseSkeletalMeshBulkData* ReductionBaseSkeletalMeshBulkData = OriginalReductionSourceMeshData_DEPRECATED[LodIndex])
74           Объявляет — uint32 LodVertexCount = 0;
75           Объявляет — uint32 LodTriangleCount = 0;
76           Вызывает ReductionBaseSkeletalMeshBulkData->GetGeometryInfo(LodVertexCount, LodTriangleCount, Owner)
77           Вызывает InlineReductionCacheDatas.AddDefaulted_GetRef().SetCacheGeometryInfo(LodVertexCount, LodTriangleCount)
80       Иначе
82         Вызывает InlineReductionCacheDatas.AddDefaulted_GetRef().SetCacheGeometryInfo(LODModels[LodIndex])
87   Если (Ar.IsSaving() || (Ar.IsLoading() && Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) >= FUE5MainStreamObjectVersion::ConvertReductionBaseSkeletalMeshBulkDataToInlineReductionCacheData))
89     Операция — Ar << InlineReductionCacheDatas
92   Если (Ar.IsLoading())
95     Если (InlineReductionCacheDatas.Num() < LODModels.Num())
97       Вызывает InlineReductionCacheDatas.AddDefaulted(LODModels.Num() - InlineReductionCacheDatas.Num())
98       Цикл — for (int32 LodIndex = InlineReductionCacheDatas.Num(); LodIndex < LODModels.Num(); ++LodIndex)
100         Вызывает InlineReductionCacheDatas[LodIndex].SetCacheGeometryInfo(LODModels[LodIndex])
103     Иначе
103       Если (InlineReductionCacheDatas.Num() > LODModels.Num())
106         Вызывает InlineReductionCacheDatas.SetNum(LODModels.Num())
```

<a id="sym-1351241"></a>

## FSkeletalMeshModel::GenerateNewGUID

Source/Runtime/Engine/Private/SkeletalMeshModel.cpp, строка 112 · function

```
void FSkeletalMeshModel::GenerateNewGUID()
```

AST · строки 112–116

```
114 Записывает в SkeletalMeshModelGUID значение FGuid::NewGuid()
115 Записывает в bGuidIsHash значение false
```

<a id="sym-1351242"></a>

## FSkeletalMeshModel::GenerateGUIDFromHash

Source/Runtime/Engine/Private/SkeletalMeshModel.cpp, строка 119 · function

```
void FSkeletalMeshModel::GenerateGUIDFromHash(USkinnedAsset * Owner)
```

AST · строки 119–142

```
122 Объявляет — FSHA1 Sha;
123 Объявляет — TArray<TCHAR, FString::AllocatorType> OwnerName = Owner->GetPathName().GetCharArray();
124 Вызывает Sha.Update((uint8*)OwnerName.GetData(), OwnerName.Num() * OwnerName.GetTypeSize())
126 Объявляет — TArray<uint8> TempBytes;
127 Объявляет — FMemoryWriter Ar(TempBytes, /*bIsPersistent=*/ true);
128 Вызывает LODModels.Serialize(Ar, Owner)
130 Если (TempBytes.Num() > 0)
132   Вызывает Sha.Update(TempBytes.GetData(), TempBytes.Num() * sizeof(uint8))
134 Вызывает Sha.Final()
137 Объявляет — uint32 Hash[5];
138 Вызывает Sha.GetHash((uint8*)Hash)
139 Записывает в SkeletalMeshModelGUID значение FGuid(Hash[0] ^ Hash[4], Hash[1], Hash[2], Hash[3])
141 Записывает в bGuidIsHash значение true
```

<a id="sym-1351243"></a>

## FSkeletalMeshModel::GetIdString

Source/Runtime/Engine/Private/SkeletalMeshModel.cpp, строка 144 · function

```
FString FSkeletalMeshModel::GetIdString() const
```

AST · строки 144–152

```
146 Объявляет — FString GuidString = SkeletalMeshModelGUID.ToString();
147 Если (bGuidIsHash)
149   Обновляет GuidString операцией += с TEXT("X")
151 Возвращает GuidString
```

<a id="sym-1351244"></a>

## FSkeletalMeshModel::SyncronizeLODUserSectionsData

Source/Runtime/Engine/Private/SkeletalMeshModel.cpp, строка 154 · function

```
void FSkeletalMeshModel::SyncronizeLODUserSectionsData()
```

AST · строки 154–161

```
156 Цикл — for (int32 LODIndex = 0; LODIndex < LODModels.Num(); ++LODIndex)
158   Объявляет — FSkeletalMeshLODModel& Model = LODModels[LODIndex];
159   Вызывает Model.SyncronizeUserSectionsDataArray()
```

<a id="sym-1351245"></a>

## FSkeletalMeshModel::GetLODModelIdString

Source/Runtime/Engine/Private/SkeletalMeshModel.cpp, строка 163 · function

```
FString FSkeletalMeshModel::GetLODModelIdString() const
```

AST · строки 163–179

```
165 Объявляет — FSHA1 Sha;
166 Цикл — for (int32 LODIndex = 0; LODIndex < LODModels.Num(); ++LODIndex)
168   Объявляет — const FSkeletalMeshLODModel& Model = LODModels[LODIndex];
169   Объявляет — const FString BuildStringID = Model.GetLODModelDeriveDataKey();
170   Записывает в Model.BuildStringID значение BuildStringID
171   Объявляет — TArray<TCHAR, FString::AllocatorType> IDArray = BuildStringID.GetCharArray();
172   Вызывает Sha.Update((uint8*)IDArray.GetData(), IDArray.Num() * IDArray.GetTypeSize())
174 Вызывает Sha.Final()
176 Объявляет — uint32 Hash[5];
177 Вызывает Sha.GetHash((uint8*)Hash)
178 Возвращает FGuid(Hash[0] ^ Hash[4], Hash[1], Hash[2], Hash[3]).ToString(EGuidFormats::Digits)
```

<a id="sym-1351246"></a>

## FSkeletalMeshModel::GetResourceSizeEx

Source/Runtime/Engine/Private/SkeletalMeshModel.cpp, строка 181 · function

```
void FSkeletalMeshModel::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 181–188

```
183 Цикл — for (int32 LODIndex = 0; LODIndex < LODModels.Num(); ++LODIndex)
185   Объявляет — const FSkeletalMeshLODModel& Model = LODModels[LODIndex];
186   Вызывает Model.GetResourceSizeEx(CumulativeResourceSize)
```

<a id="sym-1351247"></a>

## FSkeletalMeshModel::EmptyOriginalReductionSourceMeshData

Source/Runtime/Engine/Private/SkeletalMeshModel.cpp, строка 190 · function

```
void FSkeletalMeshModel::EmptyOriginalReductionSourceMeshData()
```

AST · строки 190–198

```
192 Перебор — for (FReductionBaseSkeletalMeshBulkData* ReductionData : OriginalReductionSourceMeshData_DEPRECATED)
194   Вызывает ReductionData->EmptyBulkData()
195   Операция — delete ReductionData
197 Вызывает OriginalReductionSourceMeshData_DEPRECATED.Empty()
```

<a id="sym-1351248"></a>

## SkeletalMeshCookStats::__anon3b6c07340102

Source/Runtime/Engine/Private/SkeletalMeshRenderData.cpp, строка 32 · function

```
SkeletalMeshCookStats::__anon3b6c07340102(FCookStatsManager::AddStatFuncRef AddStat)
```

Лямбда AST · строки 32–34

```
31 Захват лямбды — []
33 Вызывает UsageStats.LogStats(AddStat, TEXT("SkeletalMesh.Usage"), TEXT(""))
```

<a id="sym-1351249"></a>

## DDCUtils64Bit::GetSynchronous

Source/Runtime/Engine/Private/SkeletalMeshRenderData.cpp, строка 68 · function

```
bool DDCUtils64Bit::GetSynchronous(const FString & DerivedDataKey,USkinnedAsset * Owner,TArray64<uint8> & OutDerivedData)
```

AST · строки 68–116

```
70 Объявляет — TStringBuilder<512> OwnerPathName;
71 Вызывает Owner->GetPathName(nullptr, OwnerPathName)
73 Объявляет — TArray<uint8> Data32Bit;
74 Если (GetDerivedDataCacheRef().GetSynchronous(*DerivedDataKey, Data32Bit, OwnerPathName))
79   Записывает в OutDerivedData значение MoveTemp(Data32Bit)
80   Возвращает true
82 Иначе
84   Объявляет — TStringBuilder<512> HeaderKey;
85   Операция — HeaderKey << DerivedDataKey << TEXT("Header")
87   Объявляет — TArray<uint8> HeaderData;
88   Вызывает HeaderData.Reserve(sizeof(FDDCChunkingHeader))
91   Если (!GetDerivedDataCacheRef().GetSynchronous(HeaderKey.ToString(), HeaderData, Owner->GetPathName()) || HeaderData.Num() != sizeof(FDDCChunkingHeader))
93     Возвращает false
96   Объявляет — FDDCChunkingHeader* Header = (FDDCChunkingHeader*)HeaderData.GetData();
97   Вызывает OutDerivedData.Reserve(Header->TotalSize)
99   Цикл — for (int32 ChunkIndex = 0; ChunkIndex < Header->NumChunks; ChunkIndex++)
101     Объявляет — TStringBuilder<512> ChunkKey;
102     Операция — ChunkKey << DerivedDataKey << TEXT("Chunk") << ChunkIndex
104     Объявляет — TArray<uint8> ChunkData;
105     Если (!GetDerivedDataCacheRef().GetSynchronous(ChunkKey.ToString(), ChunkData, OwnerPathName))
107       Вызывает OutDerivedData.Empty()
108       Возвращает false
111     Вызывает OutDerivedData.Append(ChunkData)
114   Возвращает true
```

<a id="sym-1351250"></a>

## DDCUtils64Bit::Put

Source/Runtime/Engine/Private/SkeletalMeshRenderData.cpp, строка 119 · function

```
void DDCUtils64Bit::Put(const FString & DerivedDataKey,USkinnedAsset * Owner,TArrayView64<const uint8> DerivedData)
```

AST · строки 119–160

```
121 Объявляет — TStringBuilder<512> OwnerPathName;
122 Вызывает Owner->GetPathName(nullptr, OwnerPathName)
127 Объявляет — const int64 ChunkSize = MAX_int32 - (4 * 1024);
128 Если (DerivedData.Num() <= ChunkSize)
130   Объявляет — TArrayView<const uint8> DerivedData32Bit(DerivedData.GetData(), (int32)DerivedData.Num());
131   Вызывает GetDerivedDataCacheRef().Put(*DerivedDataKey, DerivedData32Bit, OwnerPathName)
133 Иначе
135   Объявляет — const int32 NumChunks = (int32)FMath::DivideAndRoundUp(DerivedData.Num(), ChunkSize);
137   Объявляет — FDDCChunkingHeader Header{ DerivedData.Num(), NumChunks };
140   Объявляет — TStringBuilder<512> HeaderKey;
141   Операция — HeaderKey << DerivedDataKey << TEXT("Header")
143   Объявляет — TArrayView<const uint8> HeaderView((uint8*)&Header, sizeof(FDDCChunkingHeader));
145   Вызывает GetDerivedDataCacheRef().Put(HeaderKey.ToString(), HeaderView, OwnerPathName)
148   Цикл — for (int32 ChunkIndex = 0; ChunkIndex < NumChunks; ++ChunkIndex)
150     Объявляет — const int64 ChunkStart = ChunkIndex * ChunkSize;
151     Объявляет — const uint64 BytesInChunk = FMath::Min(ChunkSize, DerivedData.Num() - ChunkStart);
153     Объявляет — TArrayView<const uint8> ChunkData(DerivedData.GetData() + ChunkStart, (int32)BytesInChunk);
155     Объявляет — TStringBuilder<512> ChunkKey;
156     Операция — ChunkKey << DerivedDataKey << TEXT("Chunk") << ChunkIndex
157     Вызывает GetDerivedDataCacheRef().Put(ChunkKey.ToString(), ChunkData, OwnerPathName)
```

<a id="sym-1351251"></a>

## VerifyAllLodSkeletalMeshModelIntegrity

Source/Runtime/Engine/Private/SkeletalMeshRenderData.cpp, строка 164 · function

```
void VerifyAllLodSkeletalMeshModelIntegrity(USkinnedAsset * Owner)
```

AST · строки 164–211

```
166 Если (!Owner || !Owner->GetImportedModel())
168   Завершает вызов без значения
171 Объявляет — FSkeletalMeshModel* SkelMeshModel = Owner->GetImportedModel();
172 Цикл — for (int32 LODIndex = 0; LODIndex < SkelMeshModel->LODModels.Num(); LODIndex++)
174   Объявляет — FSkeletalMeshLODModel* LODModel = &(SkelMeshModel->LODModels[LODIndex]);
175   Объявляет — int32 SectionsVertexNum = 0;
176   Объявляет — int32 SectionsTriangleNum = 0;
177   Перебор — for (const FSkelMeshSection& Section : LODModel->Sections)
179     Если (Section.NumTriangles == 0)
181       Переходит к следующей итерации — continue;
184     Обновляет SectionsVertexNum операцией += с Section.GetNumVertices()
185     Обновляет SectionsTriangleNum операцией += с Section.NumTriangles
186     Объявляет — int32 LastSectionIndexBuffer = Section.BaseIndex + (Section.NumTriangles * 3) - 1;
187     Если (LODModel->IndexBuffer.IsValidIndex(LastSectionIndexBuffer))
189       Объявляет — uint32 FirstSectionIndexBufferValue = LODModel->IndexBuffer[Section.BaseIndex];
190       Объявляет — uint32 LastSectionIndexBufferValue = LODModel->IndexBuffer[LastSectionIndexBuffer];
191       Если (FirstSectionIndexBufferValue < Section.BaseVertexIndex || LastSectionIndexBufferValue >= Section.BaseVertexIndex + Section.GetNumVertices())
193         Вызывает UE_ASSET_LOG(LogSkeletalMesh, Error, Owner, TEXT("The source model is corrupted! Section triangle refers to a vertex not in the section. LOD %d"), LODIndex)
196     Иначе
198       Вызывает UE_ASSET_LOG(LogSkeletalMesh, Error, Owner, TEXT("The source model is corrupted! Section index buffer is invalid. LOD %d"), LODIndex)
202   Если (LODModel->NumVertices != SectionsVertexNum)
204     Вызывает UE_ASSET_LOG(LogSkeletalMesh, Error, Owner, TEXT("The source model is corrupted! Total sections vertex count is different from source model vertex count. LOD %d"), LODIndex)
206   Если ((LODModel->IndexBuffer.Num() / 3) != SectionsTriangleNum)
208     Вызывает UE_ASSET_LOG(LogSkeletalMesh, Error, Owner, TEXT("The source model is corrupted! Total sections triangle count is different from source model triangle count (index count divide by 3). LOD %d"), LODIndex)
```

<a id="sym-1351252"></a>

## FSkeletalMeshUnifiedBoneIndices::RemapVertex

Source/Runtime/Engine/Private/SkeletalMeshRenderData.cpp, строка 213 · function

```
void FSkeletalMeshUnifiedBoneIndices::RemapVertex(TConstArrayView<uint16> BoneMap,FSoftSkinVertex & Vertex) const
```

AST · строки 213–257

```
215 Вызывает check(IsValid())
217 Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < MAX_TOTAL_INFLUENCES; ++InfluenceIndex)
219   Объявляет — const int32 LocalBoneIndex = Vertex.InfluenceBones[InfluenceIndex];
220   Если (LocalBoneIndex >= BoneMap.Num())
222     Вызывает UE_LOG(LogSkeletalMesh, Error, TEXT("RemapVertex: LocalBoneIndex %d >= BoneMap.Num() %d (influence %d, weight %d). " "Vertex references a BoneMap slot that doesn't exist — likely bone reduction " "shrunk the BoneMap without remapping all vertex indices."), LocalBoneIndex, BoneMap.Num(), InfluenceIndex, (int32)Vertex.InfluenceWeights[InfluenceIndex])
227     Записывает в Vertex.InfluenceBones[InfluenceIndex] значение 0
228     Записывает в Vertex.InfluenceWeights[InfluenceIndex] значение 0
229     Переходит к следующей итерации — continue;
232   Объявляет — const int32 SkeletonBoneIndex = BoneMap[LocalBoneIndex];
233   Если (SkeletonBoneIndex >= SkeletonToUnifiedBoneIndex.Num())
235     Вызывает UE_LOG(LogSkeletalMesh, Error, TEXT("RemapVertex: SkeletonBoneIndex %d >= SkeletonToUnifiedBoneIndex.Num() %d"), SkeletonBoneIndex, SkeletonToUnifiedBoneIndex.Num())
238     Записывает в Vertex.InfluenceBones[InfluenceIndex] значение 0
239     Записывает в Vertex.InfluenceWeights[InfluenceIndex] значение 0
240     Переходит к следующей итерации — continue;
243   Объявляет — const uint16 UnifiedIndex = SkeletonToUnifiedBoneIndex[SkeletonBoneIndex];
244   Если (UnifiedIndex == 0xFFFF && Vertex.InfluenceWeights[InfluenceIndex] != 0)
246     Вызывает UE_LOG(LogSkeletalMesh, Error, TEXT("RemapVertex: skeleton bone %d (from BoneMap[%d]) has no unified mapping " "but vertex has non-zero weight %d — vertex references a bone not in the unified map."), SkeletonBoneIndex, LocalBoneIndex, (int32)Vertex.InfluenceWeights[InfluenceIndex])
250     Записывает в Vertex.InfluenceBones[InfluenceIndex] значение 0
251     Записывает в Vertex.InfluenceWeights[InfluenceIndex] значение 0
252     Переходит к следующей итерации — continue;
255   Записывает в Vertex.InfluenceBones[InfluenceIndex] значение UnifiedIndex
```

<a id="sym-1351253"></a>

## BuildUnifiedBoneMap

Source/Runtime/Engine/Private/SkeletalMeshRenderData.cpp, строка 259 · function

```
TArray<FBoneIndexType> BuildUnifiedBoneMap(USkinnedAsset * Owner)
```

AST · строки 259–391

```
261 Объявляет — FSkeletalMeshModel* SkelMeshModel = Owner->GetImportedModel();
262 Вызывает check(SkelMeshModel)
264 Объявляет — bool bOptimizeForInstancing = false;
266 Цикл — for (int32 LODIndex = 0; LODIndex < Owner->GetLODNum(); LODIndex++)
268   Объявляет — const FSkeletalMeshLODInfo* LODInfo = Owner->GetLODInfo(LODIndex);
269   Вызывает check(LODInfo)
270   Если (LODInfo->BuildSettings.bOptimizeForInstancing)
272     Записывает в bOptimizeForInstancing значение true
273     Выходит из ближайшего цикла или switch — break;
277 Объявляет — TArray<FBoneIndexType> UnifiedBoneMap;
279 Если (bOptimizeForInstancing)
281   Объявляет — USkeletalMesh* SkelMesh = Cast<USkeletalMesh>(Owner);
283   Объявляет — IMeshUtilities& MeshUtilities = FModuleManager::Get().LoadModuleChecked<IMeshUtilities>("MeshUtilities");
285   Цикл — for (int32 LODIndex = 0; LODIndex < SkelMeshModel->LODModels.Num(); LODIndex++)
290     Объявляет — TMap<uint16, uint16> BonesToReplace;
291     Если (SkelMesh)
293       Вызывает MeshUtilities.GetBoneReductionData(SkelMesh, LODIndex, BonesToReplace)
301     Объявляет — auto AddBoneAndReparentTarget = [&UnifiedBoneMap, &BonesToReplace](int32 BoneIndex) { if (BoneIndex == INDEX_NONE) { return; } UnifiedBoneMap.AddUnique((FBoneIndexType)BoneIndex); if (const uint16* ReparentTarget = BonesToReplace.Find((uint16)BoneIndex)) { UnifiedBoneMap.AddUnique(*ReparentTarget); } };
316     Объявляет — const FMeshDescription* MeshDescription = SkelMesh ? SkelMesh->GetMeshDescription(LODIndex) : nullptr;
317     Если (MeshDescription)
319       Объявляет — const FSkeletalMeshConstAttributes MeshAttributes(*MeshDescription);
325       Объявляет — TArray<FName> ProfileNames = MeshAttributes.GetSkinWeightProfileNames();
326       Вызывает ProfileNames.AddUnique(NAME_None)
328       Перебор — for (const FName ProfileName : ProfileNames)
330         Объявляет — const FSkinWeightsVertexAttributesConstRef VertexSkinWeights = MeshAttributes.GetVertexSkinWeights(ProfileName);
331         Если (!VertexSkinWeights.IsValid())
333           Переходит к следующей итерации — continue;
336         Перебор — for (const FVertexID VertexID : MeshDescription->Vertices().GetElementIDs())
338           Объявляет — const FVertexBoneWeightsConst BoneWeights = VertexSkinWeights.Get(VertexID);
339           Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < BoneWeights.Num(); ++InfluenceIndex)
341             Если (BoneWeights[InfluenceIndex].GetWeight() > 0.0f)
343               Вызывает AddBoneAndReparentTarget(BoneWeights[InfluenceIndex].GetBoneIndex())
349     Иначе
353       Объявляет — const FSkeletalMeshLODModel& LOD = SkelMeshModel->LODModels[LODIndex];
354       Перебор — for (const FSkelMeshSection& Section : LOD.Sections)
356         Перебор — for (FBoneIndexType BoneIndex : Section.BoneMap)
358           Вызывает AddBoneAndReparentTarget(BoneIndex)
369     Объявляет — const FSkeletalMeshLODModel& AltLOD = SkelMeshModel->LODModels[LODIndex];
370     Перебор — for (const TPair<FName, FImportedSkinWeightProfileData>& Pair : AltLOD.SkinWeightProfiles)
372       Перебор — for (const SkeletalMeshImportData::FVertInfluence& Influence : Pair.Value.SourceModelInfluences)
374         Если (Influence.Weight > 0.0f)
376           Вызывает AddBoneAndReparentTarget(Influence.BoneIndex)
383     Вызывает UnifiedBoneMap.Add(0)
386   Вызывает UnifiedBoneMap.Sort()
387   Вызывает UnifiedBoneMap.SetNum(Algo::Unique(UnifiedBoneMap))
390 Возвращает UnifiedBoneMap
```

<a id="sym-1351254"></a>

## BuildUnifiedBoneMap::__anon3b6c07340202

Source/Runtime/Engine/Private/SkeletalMeshRenderData.cpp, строка 302 · function

```
BuildUnifiedBoneMap::__anon3b6c07340202(int32 BoneIndex)
```

Лямбда AST · строки 302–312

```
301 Захват лямбды — [&UnifiedBoneMap, &BonesToReplace]
303 Если (BoneIndex == INDEX_NONE)
305   Завершает вызов без значения
307 Вызывает UnifiedBoneMap.AddUnique((FBoneIndexType)BoneIndex)
308 Если (const uint16* ReparentTarget = BonesToReplace.Find((uint16)BoneIndex))
310   Вызывает UnifiedBoneMap.AddUnique(*ReparentTarget)
```

<a id="sym-1351255"></a>

## FSkeletalMeshRenderData::GetDerivedDataKey

Source/Runtime/Engine/Private/SkeletalMeshRenderData.cpp, строка 393 · function

```
FString FSkeletalMeshRenderData::GetDerivedDataKey(const ITargetPlatform * TargetPlatform,USkinnedAsset * Owner)
```

Возвращает результат Owner->BuildDerivedDataKey с аргументами TargetPlatform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 393–396

```
395 Возвращает Owner->BuildDerivedDataKey(TargetPlatform)
```

<a id="sym-1351256"></a>

## FSkeletalMeshRenderData::Cache

Source/Runtime/Engine/Private/SkeletalMeshRenderData.cpp, строка 398 · function

```
void FSkeletalMeshRenderData::Cache(const ITargetPlatform * TargetPlatform,USkinnedAsset * Owner,FSkinnedAssetCompilationContext * ContextPtr)
```

AST с фрагментами · строки 398–624

```
400 Вызывает check(Owner)
401 Вызывает check(ContextPtr)
403 Вызывает check(LODRenderData.Num() == 0)
404 Вызывает check(TargetPlatform)
406 Вызывает check(NaniteResourcesPtr.IsValid())
407 Объявляет — Nanite::FResources& NaniteResources = *NaniteResourcesPtr.Get();
409 Если (USkeletalMesh* SkelMesh = Cast<USkeletalMesh>(Owner))
411   Если (SkelMesh->IsNaniteAssembly() && !NaniteAssembliesSupported())
414     Объявляет — extern void ShowNaniteAssembliesDisabledWarningNotification();
415     Вызывает ShowNaniteAssembliesDisabledWarningNotification()
419 Объявляет — auto SerializeLODModelDDCData = [&Owner](FSkeletalMeshLODModel* LODModel, FArchive& Ar) { //Make sure we add everything FSkeletalMeshLODModel got modified by the skeletal mesh builder Ar << LODModel->Sections; Ar << LODModel->NumVertices; Ar << LODModel->NumTexCoords; Ar << LODModel->IndexBuffer; Ar << LODModel->ActiveBoneIndices; Ar << LODModel->RequiredBones; Ar << LODModel->MeshToImportVertexMap; Ar << LODModel->MaxImportVertex; TArray<uint32>& RawPointIndices = LODModel->GetRawPointIndices(); Ar << RawPointIndices; };
435 Фрагмент с неоднозначным синтаксисом — COOK_STAT(auto Timer = SkeletalMeshCookStats::UsageStats.TimeSyncWork())
435 Операция — ;
436 Объявляет — int32 T0 = FPlatformTime::Cycles();
442 Объявляет — const bool bAllowDDCFetch = Owner->IsInitialBuildDone();
443 Если (bAllowDDCFetch)
445   Записывает в DerivedDataKey значение Owner->BuildDerivedDataKey(TargetPlatform)
450 Объявляет — TArray64<uint8> DerivedData;
451 Если (bAllowDDCFetch && DDCUtils64Bit::GetSynchronous(DerivedDataKey, Owner, DerivedData))
453   Вызывает COOK_STAT(Timer.AddHit(DerivedData.Num()))
455   Объявляет — FLargeMemoryReader Ar(DerivedData.GetData(), DerivedData.Num(), ELargeMemoryReaderFlags::Persistent);
457   Объявляет — FSkeletalMeshModel* SkelMeshModel = Owner->GetImportedModel();
458   Вызывает check(SkelMeshModel)
461   Если (Owner->GetMorphTargets().Num() > 0)
463     Записывает в ContextPtr->FinishBuildMorphTargetData значение Owner->GetMorphTargets()[0]->CreateFinishBuildMorphTargetData()
465   Иначе
468     Записывает в ContextPtr->FinishBuildMorphTargetData значение UMorphTarget::StaticClass()->GetDefaultObject<UMorphTarget>()->CreateFinishBuildMorphTargetData()
470   Вызывает check(ContextPtr->FinishBuildMorphTargetData)
471   Вызывает ContextPtr->FinishBuildMorphTargetData->LoadFromMemoryArchive(Ar)
474   Цикл — for (int32 LODIndex = 0; LODIndex < SkelMeshModel->LODModels.Num(); LODIndex++)
476     Объявляет — FSkeletalMeshLODModel* LODModel = &(SkelMeshModel->LODModels[LODIndex]);
477     Вызывает SerializeLODModelDDCData(LODModel, Ar)
478     Вызывает LODModel->SyncronizeUserSectionsDataArray()
481   Вызывает Serialize(Ar, Owner)
483   Цикл — for (int32 LODIndex = 0; LODIndex < LODRenderData.Num(); ++LODIndex)
485     Объявляет — FSkeletalMeshLODRenderData& LODData = LODRenderData[LODIndex];
486     Если (LODData.bStreamedDataInlined)
488       Выходит из ближайшего цикла или switch — break;
490     Объявляет — constexpr uint8 DummyStripFlags = 0;
491     Объявляет — const bool bForceKeepCPUResources = FSkeletalMeshLODRenderData::ShouldForceKeepCPUResources();
492     Объявляет — const bool bNeedsCPUAccess = FSkeletalMeshLODRenderData::ShouldKeepCPUResources(Owner, LODIndex, bForceKeepCPUResources);
493     Вызывает LODData.SerializeStreamedData(Ar, Owner, LODIndex, DummyStripFlags, bNeedsCPUAccess, bForceKeepCPUResources)
496   Объявляет — int32 T1 = FPlatformTime::Cycles();
497   Вызывает UE_LOGF(LogSkeletalMesh, Verbose, "Skeletal Mesh found in DDC [%fms] %ls", FPlatformTime::ToMilliseconds(T1 - T0), *Owner->GetPathName())
499 Иначе
501   Вызывает UE_LOGF(LogSkeletalMesh, Log, "Building Skeletal Mesh %ls...",*Owner->GetName())
504   Объявляет — FSkeletalMeshModel* SkelMeshModel = Owner->GetImportedModel();
505   Вызывает check(SkelMeshModel)
507   Объявляет — TArray<FBoneIndexType> UnifiedBoneMapStorage = BuildUnifiedBoneMap(Owner);
510   Записывает в UnifiedBoneMap значение UnifiedBoneMapStorage
512   Цикл — for (int32 LODIndex = 0; LODIndex < SkelMeshModel->LODModels.Num(); LODIndex++)
514     Вызывает Owner->BuildLODModel(*this, TargetPlatform, LODIndex)
516     Объявляет — const FSkeletalMeshLODModel* LODModel = &(SkelMeshModel->LODModels[LODIndex]);
517     Объявляет — const FSkeletalMeshLODInfo* LODInfo = Owner->GetLODInfo(LODIndex);
518     Вызывает check(LODInfo)
520     Объявляет — FSkeletalMeshLODRenderData* LODData = new FSkeletalMeshLODRenderData();
521     Вызывает LODRenderData.Add(LODData)
524     Объявляет — ESkeletalMeshVertexFlags VertexBufferBuildFlags = Owner->GetVertexBufferFlags();
526     Объявляет — const bool bUseFullPrecisionUVs = LODInfo->BuildSettings.bUseFullPrecisionUVs;
527     Объявляет — const bool bUseHighPrecisionTangentBasis = LODInfo->BuildSettings.bUseHighPrecisionTangentBasis;
528     Объявляет — const bool bUseBackwardsCompatibleF16TruncUVs = LODInfo->BuildSettings.bUseBackwardsCompatibleF16TruncUVs;
529     Объявляет — const bool bUseHighPrecisionWeights = LODInfo->BuildSettings.bUseHighPrecisionSkinWeights;
530     Если (bUseFullPrecisionUVs)
532       Обновляет VertexBufferBuildFlags операцией |= с ESkeletalMeshVertexFlags::UseFullPrecisionUVs
534     Если (bUseHighPrecisionTangentBasis)
536       Обновляет VertexBufferBuildFlags операцией |= с ESkeletalMeshVertexFlags::UseHighPrecisionTangentBasis
538     Если (bUseBackwardsCompatibleF16TruncUVs)
540       Обновляет VertexBufferBuildFlags операцией |= с ESkeletalMeshVertexFlags::UseBackwardsCompatibleF16TruncUVs
542     Если (bUseHighPrecisionWeights)
544       Обновляет VertexBufferBuildFlags операцией |= с ESkeletalMeshVertexFlags::UseHighPrecisionWeights
547     Объявляет — FSkeletalMeshLODRenderData::FBuildSettings BuildSettings;
548     Записывает в BuildSettings.UnifiedBoneMap значение UnifiedBoneMap
549     Записывает в BuildSettings.BuildFlags значение VertexBufferBuildFlags
550     Записывает в BuildSettings.bBuildHalfEdgeBuffers значение Owner->HasHalfEdgeBuffer(LODIndex)
552     Вызывает LODData->BuildFromLODModel(LODModel, LODInfo->VertexAttributes, BuildSettings)
556   Вызывает InitUnifiedBoneMapFromLODs()
558   Объявляет — FLargeMemoryWriter Ar(0, /*bIsPersistent=*/ true);
560   Объявляет — int32 MorphTargetNumber = Owner->GetMorphTargets().Num();
561   Операция — Ar << MorphTargetNumber
562   Цикл — for (int32 MorphTargetIndex = 0; MorphTargetIndex < MorphTargetNumber; ++MorphTargetIndex)
564     Вызывает Owner->GetMorphTargets()[MorphTargetIndex]->SerializeMemoryArchive(Ar)
569   Цикл — for (int32 LODIndex = 0; LODIndex < SkelMeshModel->LODModels.Num(); LODIndex++)
571     Объявляет — FSkeletalMeshLODModel* LODModel = &(SkelMeshModel->LODModels[LODIndex]);
572     Вызывает SerializeLODModelDDCData(LODModel, Ar)
575   Объявляет — IMeshBuilderModule& MeshBuilderModule = IMeshBuilderModule::GetForPlatform(TargetPlatform);
576   Вызывает MeshBuilderModule.PostBuildSkeletalMesh(this, Owner)
579   Вызывает Serialize(Ar, Owner)
581   Цикл — for (int32 LODIndex = 0; LODIndex < LODRenderData.Num(); ++LODIndex)
583     Объявляет — FSkeletalMeshLODRenderData& LODData = LODRenderData[LODIndex];
584     Если (LODData.bStreamedDataInlined)
586       Выходит из ближайшего цикла или switch — break;
588     Объявляет — const uint8 LODStripFlags = FSkeletalMeshLODRenderData::GenerateClassStripFlags(Ar, Owner, LODIndex);
589     Объявляет — const bool bForceKeepCPUResources = FSkeletalMeshLODRenderData::ShouldForceKeepCPUResources();
590     Объявляет — const bool bNeedsCPUAccess = FSkeletalMeshLODRenderData::ShouldKeepCPUResources(Owner, LODIndex, bForceKeepCPUResources);
591     Вызывает LODData.SerializeStreamedData(Ar, Owner, LODIndex, LODStripFlags, bNeedsCPUAccess, bForceKeepCPUResources)
596   Объявляет — FString BuiltDerivedDataKey = Owner->BuildDerivedDataKey(TargetPlatform);
598   Если (bAllowDDCFetch)
600     Если (BuiltDerivedDataKey != DerivedDataKey)
605       Вызывает UE_LOGF(LogSkeletalMesh, Log, "Skeletal mesh [%ls]: The derived data key is different after the build. Save the asset to avoid rebuilding it everytime the editor load it.", *Owner->GetPathName())
608   Иначе
611     Записывает в DerivedDataKey значение BuiltDerivedDataKey
615   Объявляет — TArrayView64<const uint8> ArView(Ar.GetData(), Ar.TotalSize());
616   Вызывает DDCUtils64Bit::Put(BuiltDerivedDataKey, Owner, ArView)
618   Объявляет — int32 T1 = FPlatformTime::Cycles();
619   Вызывает UE_LOGF(LogSkeletalMesh, Log, "Built Skeletal Mesh [%.2fs] %ls", FPlatformTime::ToMilliseconds(T1 - T0) / 1000.0f, *Owner->GetPathName())
620   Вызывает COOK_STAT(Timer.AddMiss(DerivedData.Num()))
623 Вызывает VerifyAllLodSkeletalMeshModelIntegrity(Owner)
```

<a id="sym-1351257"></a>

## FSkeletalMeshRenderData::Cache::__anon3b6c07340302

Source/Runtime/Engine/Private/SkeletalMeshRenderData.cpp, строка 420 · function

```
FSkeletalMeshRenderData::Cache::__anon3b6c07340302(FSkeletalMeshLODModel* LODModel, FArchive& Ar)
```

Лямбда AST · строки 420–432

```
419 Захват лямбды — [&Owner]
422 Операция — Ar << LODModel->Sections
423 Операция — Ar << LODModel->NumVertices
424 Операция — Ar << LODModel->NumTexCoords
425 Операция — Ar << LODModel->IndexBuffer
426 Операция — Ar << LODModel->ActiveBoneIndices
427 Операция — Ar << LODModel->RequiredBones
428 Операция — Ar << LODModel->MeshToImportVertexMap
429 Операция — Ar << LODModel->MaxImportVertex
430 Объявляет — TArray<uint32>& RawPointIndices = LODModel->GetRawPointIndices();
431 Операция — Ar << RawPointIndices
```

<a id="sym-1351258"></a>

## FSkeletalMeshRenderData::SyncUVChannelData

Source/Runtime/Engine/Private/SkeletalMeshRenderData.cpp, строка 626 · function

```
void FSkeletalMeshRenderData::SyncUVChannelData(const TArray<FSkeletalMaterial> & ObjectData)
```

AST · строки 626–652

```
628 Объявляет — TUniquePtr< TArray<FMeshUVChannelInfo> > UpdateData = MakeUnique< TArray<FMeshUVChannelInfo> >();
629 Вызывает UpdateData->Empty(ObjectData.Num())
631 Перебор — for (const FSkeletalMaterial& SkeletalMaterial : ObjectData)
633   Вызывает UpdateData->Add(SkeletalMaterial.UVChannelData)
641 Если (bInitialized)
643   Вызывает ENQUEUE_RENDER_COMMAND(SyncUVChannelData)(UE::RenderCommandPipe::SkeletalMesh, [this, UpdateData = MoveTemp(UpdateData)] { Swap(UVChannelDataPerMaterial, *UpdateData.Get()); })
648 Иначе
650   Вызывает Swap(UVChannelDataPerMaterial, *UpdateData.Get())
```

<a id="sym-1351259"></a>

## FSkeletalMeshRenderData::SyncUVChannelData::__anon3b6c07340402

Source/Runtime/Engine/Private/SkeletalMeshRenderData.cpp, строка 644 · function

```
FSkeletalMeshRenderData::SyncUVChannelData::__anon3b6c07340402
```

Лямбда AST · строки 644–646

```
643 Захват лямбды — [this, UpdateData = MoveTemp(UpdateData)]
645 Вызывает Swap(UVChannelDataPerMaterial, *UpdateData.Get())
```

<a id="sym-1351260"></a>

## FSkeletalMeshRenderData::FSkeletalMeshRenderData

Source/Runtime/Engine/Private/SkeletalMeshRenderData.cpp, строка 656 · function

```
FSkeletalMeshRenderData::FSkeletalMeshRenderData()
```

AST · строки 656–667

```
657 Инициализирует — : bReadyForStreaming(false) , NumInlinedLODs(0) , NumNonOptionalLODs(0) , CurrentFirstLODIdx(0) , PendingFirstLODIdx(0) , LODBiasModifier(0) , bSupportRayTracing(true) , bInitialized(false)
666 Вызывает ClearNaniteResources(NaniteResourcesPtr)
```

<a id="sym-1351261"></a>

## FSkeletalMeshRenderData::~FSkeletalMeshRenderData

Source/Runtime/Engine/Private/SkeletalMeshRenderData.cpp, строка 669 · function

```
FSkeletalMeshRenderData::~FSkeletalMeshRenderData()
```

AST · строки 669–682

```
671 Объявляет — FRenderResourceNameScope FatalScope(OwnerName);
673 Объявляет — FSkeletalMeshLODRenderData** LODRenderDataArray = LODRenderData.GetData();
674 Цикл — for (int32 LODIndex = 0; LODIndex < LODRenderData.Num(); ++LODIndex)
676   Вызывает LODRenderDataArray[LODIndex]->Release()
679   Записывает в LODRenderDataArray[LODIndex] значение nullptr
681 Вызывает LODRenderData.Empty()
```

<a id="sym-1351262"></a>

## FSkeletalMeshRenderData::GetNumNonStreamingLODs

Source/Runtime/Engine/Private/SkeletalMeshRenderData.cpp, строка 684 · function

```
int32 FSkeletalMeshRenderData::GetNumNonStreamingLODs() const
```

AST · строки 684–707

```
686 Объявляет — int LODCount = 0;
687 Цикл — for (int32 Idx = LODRenderData.Num() - 1; Idx >= 0; --Idx)
689   Если (LODRenderData[Idx].bStreamedDataInlined)
691     Операция — ++LODCount
693   Иначе
695     Выходит из ближайшего цикла или switch — break;
699 Если (LODCount == 0 && LODRenderData.Num())
701   Возвращает 1
703 Иначе
705   Возвращает LODCount
```

<a id="sym-1351263"></a>

## FSkeletalMeshRenderData::GetNumNonOptionalLODs

Source/Runtime/Engine/Private/SkeletalMeshRenderData.cpp, строка 709 · function

```
int32 FSkeletalMeshRenderData::GetNumNonOptionalLODs() const
```

AST · строки 709–733

```
711 Объявляет — int LODCount = 0;
712 Цикл — for (int32 Idx = LODRenderData.Num() - 1; Idx >= 0; --Idx)
715   Если (LODRenderData[Idx].bStreamedDataInlined || !LODRenderData[Idx].bIsLODOptional)
717     Операция — ++LODCount
719   Иначе
721     Выходит из ближайшего цикла или switch — break;
725 Если (LODCount == 0 && LODRenderData.Num())
727   Возвращает 1
729 Иначе
731   Возвращает LODCount
```

<a id="sym-1351264"></a>

## FSkeletalMeshRenderData::Serialize

Source/Runtime/Engine/Private/SkeletalMeshRenderData.cpp, строка 735 · function

```
void FSkeletalMeshRenderData::Serialize(FArchive & Ar,USkinnedAsset * Owner)
```

AST с фрагментами · строки 735–826

```
737 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FSkeletalMeshRenderData::Serialize"), STAT_SkeletalMeshRenderData_Serialize, STATGROUP_LoadTime)
738 Вызывает Ar.UsingCustomVersion(FSkeletalMeshCustomVersion::GUID)
740 Ветка препроцессора — #if PLATFORM_DESKTOP
742   Если (Ar.IsFilterEditorOnly())
744     Объявляет — int32 MinMobileLODIdx = 0;
745     Объявляет — bool bShouldSerialize = GSkeletalMeshKeepMobileMinLODSettingOnDesktop != 0;
746     Ветка препроцессора — #if WITH_EDITOR
747       Если (Ar.IsSaving())
749         Если (Ar.CookingTarget()->GetPlatformInfo().PlatformGroupName == TEXT("Desktop") && GStripSkeletalMeshLodsDuringCooking != 0 && GSkeletalMeshKeepMobileMinLODSettingOnDesktop != 0)
754           Если (!Owner->IsMinLodQualityLevelEnable())
756             Записывает в MinMobileLODIdx значение Owner->GetMinLod().GetValueForPlatform(TEXT("Mobile")) - Owner->GetMinLod().GetValueForPlatform(TEXT("Desktop"))
759             Записывает в MinMobileLODIdx значение FMath::Clamp(MinMobileLODIdx, 0, 255)
762         Иначе
764           Записывает в bShouldSerialize значение false
769     Если (bShouldSerialize)
771       Операция — Ar << MinMobileLODIdx
773       Если (Ar.IsLoading() && GMaxRHIFeatureLevel == ERHIFeatureLevel::ES3_1)
775         Записывает в LODBiasModifier значение MinMobileLODIdx
781 Вызывает LODRenderData.Serialize(Ar, Owner)
783 Если (Ar.IsLoading())
785   Вызывает InitUnifiedBoneMapFromLODs()
788 Вызывает check(NaniteResourcesPtr.IsValid())
789 Вызывает NaniteResourcesPtr->Serialize(Ar, Owner, false /* bCooked */)
791 Ветка препроцессора — #if WITH_EDITOR
792   Если (Ar.IsSaving())
794     Записывает в NumInlinedLODs значение GetNumNonStreamingLODs()
795     Записывает в NumNonOptionalLODs значение GetNumNonOptionalLODs()
798 Операция — Ar << NumInlinedLODs << NumNonOptionalLODs
799 Ветка препроцессора — #if WITH_EDITOR
801   Если (Ar.IsLoading())
803     Записывает в NumInlinedLODs значение GetNumNonStreamingLODs()
804     Записывает в NumNonOptionalLODs значение GetNumNonOptionalLODs()
807 Вызывает ensure(LODRenderData.Num() >= NumInlinedLODs)
809 Ветка препроцессора — #if WITH_EDITORONLY_DATA
810   Объявляет — const bool bUsingCookedEditorData = Owner->GetOutermost()->bIsCookedForEditor;
811   Если (bUsingCookedEditorData && Ar.IsLoading())
813     Записывает в CurrentFirstLODIdx значение Owner->GetMinLodIdx()
815   Фрагмент с неоднозначным синтаксисом — else
818 Записывает в CurrentFirstLODIdx значение LODRenderData.Num() - NumInlinedLODs
821 Записывает в PendingFirstLODIdx значение CurrentFirstLODIdx
823 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bSupportRayTracing = Owner->GetSupportRayTracing();
825 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1351265"></a>

## FSkeletalMeshRenderData::InitResources

Source/Runtime/Engine/Private/SkeletalMeshRenderData.cpp, строка 828 · function

```
void FSkeletalMeshRenderData::InitResources(bool bNeedsVertexColors,USkinnedAsset * Owner)
```

AST · строки 828–866

```
830 Если (!bInitialized)
832   Ветка препроцессора — #if RHI_RAYTRACING
833     Если (IsRayTracingAllowed())
835       Вызывает ENQUEUE_RENDER_COMMAND(SkeletalMeshInitRayTracingGeometryGroup)(UE::RenderCommandPipe::SkeletalMesh, [this, NumLODs = LODRenderData.Num()] { check(RayTracingGeometryGroupHandle.IsNull()); RayTracingGeometryGroupHandle = GRayTracingGeometryManager->RegisterRayTracingGeometryGroup(NumLODs, CurrentFirstLODIdx); })
845   Цикл — for (int32 LODIndex = 0; LODIndex < LODRenderData.Num(); LODIndex++)
847     Объявляет — FSkeletalMeshLODRenderData& RenderData = LODRenderData[LODIndex];
849     Если (RenderData.GetNumVertices() > 0)
851       Вызывает RenderData.InitResources(bNeedsVertexColors, LODIndex, Owner)
855   Вызывает check(NaniteResourcesPtr.IsValid())
856   Вызывает NaniteResourcesPtr->InitResources(Owner)
858   Вызывает ENQUEUE_RENDER_COMMAND(CmdSetSkeletalMeshReadyForStreaming)(UE::RenderCommandPipe::SkeletalMesh, [this, Owner] { bReadyForStreaming = true; })
864   Записывает в bInitialized значение true
```

<a id="sym-1351266"></a>

## FSkeletalMeshRenderData::InitResources::__anon3b6c07340502

Source/Runtime/Engine/Private/SkeletalMeshRenderData.cpp, строка 837 · function

```
FSkeletalMeshRenderData::InitResources::__anon3b6c07340502
```

Лямбда AST · строки 837–840

```
836 Захват лямбды — [this, NumLODs = LODRenderData.Num()]
838 Вызывает check(RayTracingGeometryGroupHandle.IsNull())
839 Записывает в RayTracingGeometryGroupHandle значение GRayTracingGeometryManager->RegisterRayTracingGeometryGroup(NumLODs, CurrentFirstLODIdx)
```

<a id="sym-1351267"></a>

## FSkeletalMeshRenderData::InitResources::__anon3b6c07340602

Source/Runtime/Engine/Private/SkeletalMeshRenderData.cpp, строка 860 · function

```
FSkeletalMeshRenderData::InitResources::__anon3b6c07340602
```

Лямбда AST · строки 860–862

```
859 Захват лямбды — [this, Owner]
861 Записывает в bReadyForStreaming значение true
```

<a id="sym-1351268"></a>

## FSkeletalMeshRenderData::ReleaseResources

Source/Runtime/Engine/Private/SkeletalMeshRenderData.cpp, строка 868 · function

```
void FSkeletalMeshRenderData::ReleaseResources()
```

AST · строки 868–895

```
870 Если (bInitialized)
873   Цикл — for (int32 LODIndex = 0; LODIndex < LODRenderData.Num(); LODIndex++)
875     Вызывает LODRenderData[LODIndex].ReleaseResources()
878   Ветка препроцессора — #if RHI_RAYTRACING
879     Если (IsRayTracingAllowed())
881       Вызывает ENQUEUE_RENDER_COMMAND(SkeletalMeshReleaseRayTracingGeometryGroup)(UE::RenderCommandPipe::SkeletalMesh, [this] { GRayTracingGeometryManager->ReleaseRayTracingGeometryGroup(RayTracingGeometryGroupHandle); RayTracingGeometryGroupHandle = {}; })
890   Вызывает check(NaniteResourcesPtr.IsValid())
891   Вызывает NaniteResourcesPtr->ReleaseResources()
893   Записывает в bInitialized значение false
```

<a id="sym-1351269"></a>

## FSkeletalMeshRenderData::ReleaseResources::__anon3b6c07340702

Source/Runtime/Engine/Private/SkeletalMeshRenderData.cpp, строка 883 · function

```
FSkeletalMeshRenderData::ReleaseResources::__anon3b6c07340702
```

Лямбда AST · строки 883–886

```
882 Захват лямбды — [this]
884 Вызывает GRayTracingGeometryManager->ReleaseRayTracingGeometryGroup(RayTracingGeometryGroupHandle)
885 Записывает в RayTracingGeometryGroupHandle значение {}
```

<a id="sym-1351270"></a>

## FSkeletalMeshRenderData::InitStaticRayTracingGeometry

Source/Runtime/Engine/Private/SkeletalMeshRenderData.cpp, строка 897 · function

```
void FSkeletalMeshRenderData::InitStaticRayTracingGeometry(int32 LODIndex)
```

AST · строки 897–982

```
899 Ветка препроцессора — #if RHI_RAYTRACING
900   Объявляет — FSkeletalMeshLODRenderData& LODData = LODRenderData[LODIndex];
902   Если (LODData.NumReferencingStaticSkeletalMeshObjects == 0)
904     Объявляет — FPositionVertexBuffer* PositionVertexBufferPtr = &LODData.StaticVertexBuffers.PositionVertexBuffer;
905     Объявляет — FRawStaticIndexBuffer16or32Interface* IndexBufferPtr = LODData.MultiSizeIndexContainer.GetIndexBuffer();
907     Объявляет — uint32 TrianglesCount = 0;
908     Цикл — for (int32 SectionIndex = 0; SectionIndex < LODData.RenderSections.Num(); SectionIndex++)
910       Объявляет — const FSkelMeshRenderSection& Section = LODData.RenderSections[SectionIndex];
911       Обновляет TrianglesCount операцией += с Section.NumTriangles
914     Объявляет — TArray<FSkelMeshRenderSection>* RenderSections = &LODData.RenderSections;
915     Вызывает ENQUEUE_RENDER_COMMAND(InitSkeletalRenderStaticRayTracingGeometry)(UE::RenderCommandPipe::SkeletalMesh, [PositionVertexBufferPtr, IndexBufferPtr, TrianglesCount, RenderSections, LODIndex = LODIndex, SkelMeshRenderData = this, &RayTracingGeometry = LODData.StaticRayTracingGeometry, &SourceRayTracingGeometry = LODData.SourceRayTracingGeometry, &bReferencedByStaticSkeletalMeshObjects_RenderThread = LODData.bReferencedByStaticSkeletalMeshObjects_RenderThread](FRHICommandList& RHICmdList) { FRayTracingGeometryInitializer Initializer; Initializer.IndexBuffer = IndexBufferPtr->IndexBufferRHI; Initializer.TotalPrimitiveCount = TrianglesCount; Initializer.GeometryType = RTGT_Triangles; Initializer.bFastBuild = false; TArray<FRayTracingGeometrySegment> GeometrySections; GeometrySections.Reserve(RenderSections->Num()); for (const FSkelMeshRenderSection& Section : *RenderSections) { FRayTracingGeometrySegment Segment; Segment.VertexBuffer = PositionVertexBufferPtr->VertexBufferRHI; Segment.VertexBufferElementType = VET_Float3; Segment.VertexBufferOffset = 0; Segment.VertexBufferStride = PositionVertexBufferPtr->GetStride(); Segment.MaxVertices = PositionVertexBufferPtr->GetNumVertices(); Segment.FirstPrimitive = Section.BaseIndex / 3; Segment.NumPrimitives = Section.NumTriangles; Segment.bEnabled = !Section.bDisabled && Section.bVisibleInRayTracing; GeometrySections.Add(Segment); } Initializer.Segments = GeometrySections; if (LODIndex < SkelMeshRenderData->CurrentFirstLODIdx) // According to GetMeshElementsConditionallySelectable(), non-resident LODs should just be skipped { Initializer.Type = ERayTracingGeometryInitializerType::StreamingDestination; } Initializer.SourceGeometry = SourceRayTracingGeometry.GetRHI(); RayTracingGeometry.GroupHandle = SkelMeshRenderData->RayTracingGeometryGroupHandle; RayTracingGeometry.LODIndex = LODIndex; static const FName StaticRayTracingGeometryName("FSkeletalMeshLODRenderData.StaticRayTracingGeometry"); static int32 DebugNumber = 0; Initializer.DebugName = FDebugName(StaticRayTracingGeometryName, DebugNumber++); Initializer.OwnerName = SkelMeshRenderData->OwnerName; RayTracingGeometry.SetInitializer(Initializer); RayTracingGeometry.SetResourceName(StaticRayTracingGeometryName); RayTracingGeometry.SetOwnerName(SkelMeshRenderData->OwnerName); RayTracingGeometry.InitResource(RHICmdList); if (LODIndex >= SkelMeshRenderData->CurrentFirstLODIdx && LODIndex < SkelMeshRenderData->LODRenderData.Num() - SkelMeshRenderData->NumInlinedLODs) { // If this LOD is not inlined and is currently streamed-in tag it as such RayTracingGeometry.SetAsStreamedIn(); } bReferencedByStaticSkeletalMeshObjects_RenderThread = true; } )
980   Операция — LODData.NumReferencingStaticSkeletalMeshObjects++
```

<a id="sym-1351271"></a>

## FSkeletalMeshRenderData::InitStaticRayTracingGeometry::__anon3b6c07340802

Source/Runtime/Engine/Private/SkeletalMeshRenderData.cpp, строка 922 · function

```
FSkeletalMeshRenderData::InitStaticRayTracingGeometry::__anon3b6c07340802(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 922–976

```
916 Захват лямбды — [PositionVertexBufferPtr, IndexBufferPtr, TrianglesCount, RenderSections, LODIndex = LODIndex, SkelMeshRenderData = this, &RayTracingGeometry = LODData.StaticRayTracingGeometry, &SourceRayTracingGeometry = LODData.SourceRayTracingGeometry, &bReferencedByStaticSkeletalMeshObjects_RenderThread = LODData.bReferencedByStaticSkeletalMeshObjects_RenderThread]
923 Объявляет — FRayTracingGeometryInitializer Initializer;
924 Записывает в Initializer.IndexBuffer значение IndexBufferPtr->IndexBufferRHI
925 Записывает в Initializer.TotalPrimitiveCount значение TrianglesCount
926 Записывает в Initializer.GeometryType значение RTGT_Triangles
927 Записывает в Initializer.bFastBuild значение false
929 Объявляет — TArray<FRayTracingGeometrySegment> GeometrySections;
930 Вызывает GeometrySections.Reserve(RenderSections->Num())
932 Перебор — for (const FSkelMeshRenderSection& Section : *RenderSections)
934   Объявляет — FRayTracingGeometrySegment Segment;
935   Записывает в Segment.VertexBuffer значение PositionVertexBufferPtr->VertexBufferRHI
936   Записывает в Segment.VertexBufferElementType значение VET_Float3
937   Записывает в Segment.VertexBufferOffset значение 0
938   Записывает в Segment.VertexBufferStride значение PositionVertexBufferPtr->GetStride()
939   Записывает в Segment.MaxVertices значение PositionVertexBufferPtr->GetNumVertices()
940   Записывает в Segment.FirstPrimitive значение Section.BaseIndex / 3
941   Записывает в Segment.NumPrimitives значение Section.NumTriangles
942   Записывает в Segment.bEnabled значение !Section.bDisabled && Section.bVisibleInRayTracing
943   Вызывает GeometrySections.Add(Segment)
945 Записывает в Initializer.Segments значение GeometrySections
947 Если (LODIndex < SkelMeshRenderData->CurrentFirstLODIdx)
949   Записывает в Initializer.Type значение ERayTracingGeometryInitializerType::StreamingDestination
952 Записывает в Initializer.SourceGeometry значение SourceRayTracingGeometry.GetRHI()
954 Записывает в RayTracingGeometry.GroupHandle значение SkelMeshRenderData->RayTracingGeometryGroupHandle
955 Записывает в RayTracingGeometry.LODIndex значение LODIndex
957 Объявляет — static const FName StaticRayTracingGeometryName("FSkeletalMeshLODRenderData.StaticRayTracingGeometry");
958 Объявляет — static int32 DebugNumber = 0;
959 Записывает в Initializer.DebugName значение FDebugName(StaticRayTracingGeometryName, DebugNumber++)
960 Записывает в Initializer.OwnerName значение SkelMeshRenderData->OwnerName
962 Вызывает RayTracingGeometry.SetInitializer(Initializer)
964 Вызывает RayTracingGeometry.SetResourceName(StaticRayTracingGeometryName)
965 Вызывает RayTracingGeometry.SetOwnerName(SkelMeshRenderData->OwnerName)
967 Вызывает RayTracingGeometry.InitResource(RHICmdList)
969 Если (LODIndex >= SkelMeshRenderData->CurrentFirstLODIdx && LODIndex < SkelMeshRenderData->LODRenderData.Num() - SkelMeshRenderData->NumInlinedLODs)
972   Вызывает RayTracingGeometry.SetAsStreamedIn()
975 Записывает в bReferencedByStaticSkeletalMeshObjects_RenderThread значение true
```

<a id="sym-1351272"></a>

## FSkeletalMeshRenderData::ReleaseStaticRayTracingGeometry

Source/Runtime/Engine/Private/SkeletalMeshRenderData.cpp, строка 984 · function

```
void FSkeletalMeshRenderData::ReleaseStaticRayTracingGeometry(int32 LODIndex)
```

AST · строки 984–1005

```
986 Ветка препроцессора — #if RHI_RAYTRACING
987   Объявляет — FSkeletalMeshLODRenderData& LODData = LODRenderData[LODIndex];
989   Если (LODData.NumReferencingStaticSkeletalMeshObjects > 0)
991     Операция — LODData.NumReferencingStaticSkeletalMeshObjects--
993     Если (LODData.NumReferencingStaticSkeletalMeshObjects == 0)
995       Вызывает ENQUEUE_RENDER_COMMAND(ResetStaticRayTracingGeometryFlag)(UE::RenderCommandPipe::SkeletalMesh, [&bReferencedByStaticSkeletalMeshObjects_RenderThread = LODData.bReferencedByStaticSkeletalMeshObjects_RenderThread] { bReferencedByStaticSkeletalMeshObjects_RenderThread = false; })
1001       Вызывает BeginReleaseResource(&LODData.StaticRayTracingGeometry, &UE::RenderCommandPipe::SkeletalMesh)
```

<a id="sym-1351273"></a>

## FSkeletalMeshRenderData::ReleaseStaticRayTracingGeometry::__anon3b6c07340902

Source/Runtime/Engine/Private/SkeletalMeshRenderData.cpp, строка 997 · function

```
FSkeletalMeshRenderData::ReleaseStaticRayTracingGeometry::__anon3b6c07340902
```

Лямбда AST · строки 997–999

```
996 Захват лямбды — [&bReferencedByStaticSkeletalMeshObjects_RenderThread = LODData.bReferencedByStaticSkeletalMeshObjects_RenderThread]
998 Записывает в bReferencedByStaticSkeletalMeshObjects_RenderThread значение false
```

<a id="sym-1351274"></a>

## FSkeletalMeshRenderData::GetNumBoneInfluences

Source/Runtime/Engine/Private/SkeletalMeshRenderData.cpp, строка 1007 · function

```
uint32 FSkeletalMeshRenderData::GetNumBoneInfluences(int32 MinLODIndex) const
```

AST · строки 1007–1017

```
1009 Объявляет — uint32 NumBoneInfluences = 0;
1010 Цикл — for (int32 LODIndex = MinLODIndex; LODIndex < LODRenderData.Num(); ++LODIndex)
1012   Объявляет — const FSkeletalMeshLODRenderData& Data = LODRenderData[LODIndex];
1013   Записывает в NumBoneInfluences значение FMath::Max(NumBoneInfluences, Data.GetVertexBufferMaxBoneInfluences())
1016 Возвращает NumBoneInfluences
```

<a id="sym-1351275"></a>

## FSkeletalMeshRenderData::GetNumBoneInfluences

Source/Runtime/Engine/Private/SkeletalMeshRenderData.cpp, строка 1019 · function

```
uint32 FSkeletalMeshRenderData::GetNumBoneInfluences() const
```

Возвращает результат GetNumBoneInfluences с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1019–1022

```
1021 Возвращает GetNumBoneInfluences(0)
```

<a id="sym-1351276"></a>

## FSkeletalMeshRenderData::RequiresCPUSkinning

Source/Runtime/Engine/Private/SkeletalMeshRenderData.cpp, строка 1025 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool FSkeletalMeshRenderData::RequiresCPUSkinning(ERHIFeatureLevel::Type FeatureLevel,int32 MinLODIndex) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1025–1030

```
1029 Возвращает false
```

<a id="sym-1351277"></a>

## FSkeletalMeshRenderData::RequiresCPUSkinning

Source/Runtime/Engine/Private/SkeletalMeshRenderData.cpp, строка 1032 · function

```
bool FSkeletalMeshRenderData::RequiresCPUSkinning(ERHIFeatureLevel::Type FeatureLevel) const
```

Возвращает результат RequiresCPUSkinning с аргументами FeatureLevel, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1032–1035

```
1034 Возвращает RequiresCPUSkinning(FeatureLevel, 0)
```

<a id="sym-1351278"></a>

## FSkeletalMeshRenderData::GetResourceSizeEx

Source/Runtime/Engine/Private/SkeletalMeshRenderData.cpp, строка 1038 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FSkeletalMeshRenderData::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 1038–1047

```
1040 Цикл — for (int32 LODIndex = 0; LODIndex < LODRenderData.Num(); ++LODIndex)
1042   Объявляет — const FSkeletalMeshLODRenderData& RenderData = LODRenderData[LODIndex];
1043   Вызывает RenderData.GetResourceSizeEx(CumulativeResourceSize)
1046 Вызывает GetNaniteResourcesSizeEx(NaniteResourcesPtr, CumulativeResourceSize)
```

<a id="sym-1351279"></a>

## FSkeletalMeshRenderData::GetCPUAccessMemoryOverhead

Source/Runtime/Engine/Private/SkeletalMeshRenderData.cpp, строка 1049 · function

```
SIZE_T FSkeletalMeshRenderData::GetCPUAccessMemoryOverhead() const
```

AST · строки 1049–1058

```
1051 Объявляет — SIZE_T Result = 0;
1052 Цикл — for (int32 LODIndex = 0; LODIndex < LODRenderData.Num(); ++LODIndex)
1054   Объявляет — const FSkeletalMeshLODRenderData& RenderData = LODRenderData[LODIndex];
1055   Обновляет Result операцией += с RenderData.GetCPUAccessMemoryOverhead()
1057 Возвращает Result
```

<a id="sym-1351280"></a>

## FSkeletalMeshRenderData::GetMaxBonesPerSection

Source/Runtime/Engine/Private/SkeletalMeshRenderData.cpp, строка 1061 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS int32 FSkeletalMeshRenderData::GetMaxBonesPerSection(int32 MinLODIdx) const
```

AST · строки 1061–1073

```
1063 Объявляет — int32 MaxBonesPerSection = 0;
1064 Цикл — for (int32 LODIndex = MinLODIdx; LODIndex < LODRenderData.Num(); ++LODIndex)
1066   Объявляет — const FSkeletalMeshLODRenderData& RenderData = LODRenderData[LODIndex];
1067   Цикл — for (int32 SectionIndex = 0; SectionIndex < RenderData.RenderSections.Num(); ++SectionIndex)
1069     Записывает в MaxBonesPerSection значение FMath::Max<int32>(MaxBonesPerSection, RenderData.RenderSections[SectionIndex].BoneMap.Num())
1072 Возвращает MaxBonesPerSection
```

<a id="sym-1351281"></a>

## FSkeletalMeshRenderData::AnyRenderSectionCastsShadows

Source/Runtime/Engine/Private/SkeletalMeshRenderData.cpp, строка 1075 · function

```
bool FSkeletalMeshRenderData::AnyRenderSectionCastsShadows(int32 MinLODIdx) const
```

AST · строки 1075–1089

```
1077 Цикл — for (int32 LODIndex = MinLODIdx; LODIndex < LODRenderData.Num(); LODIndex++)
1079   Перебор — for (const FSkelMeshRenderSection& RenderSection : LODRenderData[LODIndex].RenderSections)
1081     Если (RenderSection.bCastShadow)
1083       Возвращает true
1088 Возвращает false
```

<a id="sym-1351282"></a>

## FSkeletalMeshRenderData::GetMaxBonesPerSection

Source/Runtime/Engine/Private/SkeletalMeshRenderData.cpp, строка 1091 · function

```
int32 FSkeletalMeshRenderData::GetMaxBonesPerSection() const
```

Возвращает результат GetMaxBonesPerSection с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1091–1094

```
1093 Возвращает GetMaxBonesPerSection(0)
```

<a id="sym-1351283"></a>

## FSkeletalMeshRenderData::GetFirstValidLODIdx

Source/Runtime/Engine/Private/SkeletalMeshRenderData.cpp, строка 1097 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS int32 FSkeletalMeshRenderData::GetFirstValidLODIdx(int32 MinIdx) const
```

AST · строки 1097–1111

```
1099 Объявляет — const int32 LODCount = LODRenderData.Num();
1100 Если (LODCount == 0)
1102   Возвращает INDEX_NONE
1105 Объявляет — int32 LODIndex = FMath::Clamp<int32>(MinIdx, 0, LODCount - 1);
1106 Цикл с условием — while (LODIndex < LODCount && !LODRenderData[LODIndex].GetNumVertices())
1108   Операция — ++LODIndex
1110 Возвращает (LODIndex < LODCount) ? LODIndex : INDEX_NONE
```

<a id="sym-1351284"></a>

## FSkeletalMeshRenderData::HasValidNaniteData

Source/Runtime/Engine/Private/SkeletalMeshRenderData.cpp, строка 1113 · function

```
bool FSkeletalMeshRenderData::HasValidNaniteData() const
```

AST · строки 1113–1116

```
1115 Возвращает NaniteResourcesPtr->PageStreamingStates.Num() > 0
```

<a id="sym-1351285"></a>

## FSkeletalMeshRenderData::IsLODDataReady

Source/Runtime/Engine/Private/SkeletalMeshRenderData.cpp, строка 1118 · function

```
bool FSkeletalMeshRenderData::IsLODDataReady() const
```

AST · строки 1118–1127

```
1120 Объявляет — bool bIsReady = true;
1121 Перебор — for (const FSkeletalMeshLODRenderData& LODData : LODRenderData)
1123   Записывает в bIsReady значение bIsReady && LODData.IsDataReady()
1126 Возвращает bIsReady
```

<a id="sym-1351286"></a>

## FSkeletalMeshAreaWeightedTriangleSampler::FSkeletalMeshAreaWeightedTriangleSampler

Source/Runtime/Engine/Private/SkeletalMeshSampling.cpp, строка 14 · function

```
FSkeletalMeshAreaWeightedTriangleSampler::FSkeletalMeshAreaWeightedTriangleSampler()
```

AST · строки 14–20

```
15 Инициализирует — : Owner(nullptr) , TriangleIndices(nullptr) , LODIndex(INDEX_NONE)
18 Пустое тело функции.
```

<a id="sym-1351287"></a>

## FSkeletalMeshAreaWeightedTriangleSampler::Init

Source/Runtime/Engine/Private/SkeletalMeshSampling.cpp, строка 22 · function

```
void FSkeletalMeshAreaWeightedTriangleSampler::Init(USkeletalMesh * InOwner,int32 InLODIndex,TArray<int32> * InTriangleIndices)
```

AST · строки 22–31

```
24 Записывает в Owner значение InOwner
25 Вызывает check(InOwner)
26 Вызывает check(InOwner->IsValidLODIndex(InLODIndex))
28 Записывает в LODIndex значение InLODIndex
29 Записывает в TriangleIndices значение InTriangleIndices
30 Вызывает Initialize()
```

<a id="sym-1351288"></a>

## FSkeletalMeshAreaWeightedTriangleSampler::GetWeights

Source/Runtime/Engine/Private/SkeletalMeshSampling.cpp, строка 33 · function

```
float FSkeletalMeshAreaWeightedTriangleSampler::GetWeights(TArray<float> & OutWeights)
```

AST · строки 33–98

```
36 Вызывает check(Owner)
38 Объявляет — FSkeletalMeshLODRenderData& LODData = Owner->GetResourceForRendering()->LODRenderData[LODIndex];
39 Объявляет — FSkinWeightVertexBuffer* SkinWeightBuffer = &LODData.SkinWeightVertexBuffer;
40 Объявляет — FRawStaticIndexBuffer16or32Interface* IndexBuffer = LODData.MultiSizeIndexContainer.GetIndexBuffer();
42 Объявляет — auto GetTriVerts = [&](int32 Tri, FVector& OutPos0, FVector& OutPos1, FVector& OutPos2) { int32 Idx0 = IndexBuffer->Get(Tri); int32 Idx1 = IndexBuffer->Get(Tri + 1); int32 Idx2 = IndexBuffer->Get(Tri + 2); OutPos0 = GetSkeletalMeshRefVertLocation(Owner, LODData, *SkinWeightBuffer, Idx0); OutPos1 = GetSkeletalMeshRefVertLocation(Owner, LODData, *SkinWeightBuffer, Idx1); OutPos2 = GetSkeletalMeshRefVertLocation(Owner, LODData, *SkinWeightBuffer, Idx2); };
53 Объявляет — const FSkeletalMeshSamplingInfo& SamplingInfo = Owner->GetSamplingInfo();
55 Объявляет — float Total = 0.0f;
56 Если (TriangleIndices)
58   Объявляет — TArray<int32>& Tris = *TriangleIndices;
59   Объявляет — int32 NumTris = Tris.Num();
60   Если (NumTris == 0)
62     Возвращает 0.0f
65   Вызывает OutWeights.Empty(NumTris)
66   Цикл — for (int32 i = 0; i < NumTris; ++i)
68     Объявляет — int32 TriIdx = Tris[i];
69     Объявляет — FVector V0;
70     Объявляет — FVector V1;
71     Объявляет — FVector V2;
72     Вызывает GetTriVerts(TriIdx, V0, V1, V2)
74     Объявляет — float Area = ((V1 - V0) ^ (V2 - V0)).Size() * 0.5f;
75     Вызывает OutWeights.Add(Area)
76     Обновляет Total операцией += с Area
79 Иначе
82   Объявляет — int32 NumIndices = LODData.MultiSizeIndexContainer.GetIndexBuffer()->Num();
83   Объявляет — int32 NumTris = NumIndices / 3;
84   Вызывает OutWeights.Empty(NumTris)
85   Цикл — for (int32 TriIdx = 0; TriIdx < NumIndices; TriIdx += 3)
87     Объявляет — FVector V0;
88     Объявляет — FVector V1;
89     Объявляет — FVector V2;
90     Вызывает GetTriVerts(TriIdx, V0, V1, V2)
92     Объявляет — float Area = ((V1 - V0) ^ (V2 - V0)).Size() * 0.5f;
93     Вызывает OutWeights.Add(Area)
94     Обновляет Total операцией += с Area
97 Возвращает Total
```

<a id="sym-1351289"></a>

## FSkeletalMeshAreaWeightedTriangleSampler::GetWeights::__anonda34b1f50102

Source/Runtime/Engine/Private/SkeletalMeshSampling.cpp, строка 43 · function

```
FSkeletalMeshAreaWeightedTriangleSampler::GetWeights::__anonda34b1f50102(int32 Tri, FVector& OutPos0, FVector& OutPos1, FVector& OutPos2)
```

Лямбда AST · строки 43–51

```
42 Захват лямбды — [&]
44 Объявляет — int32 Idx0 = IndexBuffer->Get(Tri);
45 Объявляет — int32 Idx1 = IndexBuffer->Get(Tri + 1);
46 Объявляет — int32 Idx2 = IndexBuffer->Get(Tri + 2);
48 Записывает в OutPos0 значение GetSkeletalMeshRefVertLocation(Owner, LODData, *SkinWeightBuffer, Idx0)
49 Записывает в OutPos1 значение GetSkeletalMeshRefVertLocation(Owner, LODData, *SkinWeightBuffer, Idx1)
50 Записывает в OutPos2 значение GetSkeletalMeshRefVertLocation(Owner, LODData, *SkinWeightBuffer, Idx2)
```

<a id="sym-1351290"></a>

## FSkeletalMeshSamplingLODBuiltData::Serialize

Source/Runtime/Engine/Private/SkeletalMeshSampling.cpp, строка 103 · function

```
bool FSkeletalMeshSamplingLODBuiltData::Serialize(FArchive & Ar)
```

AST · строки 103–107

```
105 Вызывает AreaWeightedTriangleSampler.Serialize(Ar)
106 Возвращает true
```

<a id="sym-1351291"></a>

## FSkeletalMeshSamplingRegionBuiltData::Serialize

Source/Runtime/Engine/Private/SkeletalMeshSampling.cpp, строка 112 · function

```
bool FSkeletalMeshSamplingRegionBuiltData::Serialize(FArchive & Ar)
```

AST · строки 112–126

```
114 Вызывает Ar.UsingCustomVersion(FNiagaraObjectVersion::GUID)
116 Операция — Ar << TriangleIndices
117 Операция — Ar << BoneIndices
118 Вызывает AreaWeightedSampler.Serialize(Ar)
120 Если (Ar.CustomVer(FNiagaraObjectVersion::GUID) >= FNiagaraObjectVersion::SkeletalMeshVertexSampling)
122   Операция — Ar << Vertices
125 Возвращает true
```

<a id="sym-1351292"></a>

## FSkeletalMeshSamplingRegionMaterialFilter::FSkeletalMeshSamplingRegionMaterialFilter

Source/Runtime/Engine/Private/SkeletalMeshSampling.cpp, строка 130 · function

```
FSkeletalMeshSamplingRegionMaterialFilter::FSkeletalMeshSamplingRegionMaterialFilter()
```

AST · строки 130–132

```
131 Инициализирует — : MaterialName(NAME_None)
132 Пустое тело функции.
```

<a id="sym-1351293"></a>

## FSkeletalMeshSamplingRegionBoneFilter::FSkeletalMeshSamplingRegionBoneFilter

Source/Runtime/Engine/Private/SkeletalMeshSampling.cpp, строка 134 · function

```
FSkeletalMeshSamplingRegionBoneFilter::FSkeletalMeshSamplingRegionBoneFilter()
```

AST · строки 134–139

```
135 Инициализирует — : BoneName(NAME_None) , bIncludeOrExclude(true) , bApplyToChildren(true)
138 Пустое тело функции.
```

<a id="sym-1351294"></a>

## FSkeletalMeshSamplingRegion::FSkeletalMeshSamplingRegion

Source/Runtime/Engine/Private/SkeletalMeshSampling.cpp, строка 144 · function

```
FSkeletalMeshSamplingRegion::FSkeletalMeshSamplingRegion()
```

AST · строки 144–150

```
145 Инициализирует — : Name(NAME_None) , LODIndex(INDEX_NONE) , bSupportUniformlyDistributedSampling(false)
148 Пустое тело функции.
```

<a id="sym-1351295"></a>

## FSkeletalMeshSamplingRegion::GetFilteredBones

Source/Runtime/Engine/Private/SkeletalMeshSampling.cpp, строка 152 · function

```
void FSkeletalMeshSamplingRegion::GetFilteredBones(FReferenceSkeleton & RefSkel,TArray<int32> & OutIncludedBoneIndices,TArray<int32> & OutExcludedBoneIndices)
```

AST · строки 152–200

```
154 Цикл — for (int32 RefBoneIdx = 0; RefBoneIdx < RefSkel.GetNum(); ++RefBoneIdx)
156   Объявляет — const FMeshBoneInfo& BoneInfo = RefSkel.GetRefBoneInfo()[RefBoneIdx];
158   Если (BoneFilters.Num() == 0)
160     Вызывает OutIncludedBoneIndices.Add(RefBoneIdx)
163   Перебор — for (FSkeletalMeshSamplingRegionBoneFilter& BoneFilter : BoneFilters)
165     Объявляет — bool bAddBone = false;
166     Объявляет — int32 BoneIdx = RefSkel.FindBoneIndex(BoneFilter.BoneName);
167     Если (BoneIdx != INDEX_NONE)
169       Если (BoneFilter.bApplyToChildren)
171         Если (RefSkel.GetDepthBetweenBones(RefBoneIdx, BoneIdx) != INDEX_NONE)
173           Если (BoneFilter.bIncludeOrExclude)
175             Вызывает OutIncludedBoneIndices.Add(RefBoneIdx)
177           Иначе
179             Вызывает OutExcludedBoneIndices.Add(RefBoneIdx)
183       Иначе
185         Если (BoneIdx == RefBoneIdx)
187           Если (BoneFilter.bIncludeOrExclude)
189             Вызывает OutIncludedBoneIndices.Add(RefBoneIdx)
191           Иначе
193             Вызывает OutExcludedBoneIndices.Add(RefBoneIdx)
```

<a id="sym-1351296"></a>

## FSkeletalMeshSamplingRegion::IsMaterialAllowed

Source/Runtime/Engine/Private/SkeletalMeshSampling.cpp, строка 202 · function

```
bool FSkeletalMeshSamplingRegion::IsMaterialAllowed(FName MaterialName)
```

AST · строки 202–218

```
204 Если (MaterialFilters.Num() == 0)
206   Возвращает true
209 Перебор — for (FSkeletalMeshSamplingRegionMaterialFilter& MaterialFilter : MaterialFilters)
211   Если (MaterialFilter.MaterialName == MaterialName)
213     Возвращает true
217 Возвращает false
```

<a id="sym-1351297"></a>

## GetRegionValidData

Source/Runtime/Engine/Private/SkeletalMeshSampling.cpp, строка 225 · function

```
void GetRegionValidData(USkeletalMesh * SkeletalMesh,FSkeletalMeshSamplingRegion & SamplingRegion,FSkeletalMeshLODRenderData & LODData,FReferenceSkeleton & RefSkel,FSkinWeightVertexBuffer * SkinWeightBuffer,TArray<int32> & IncludedBoneIndices,TArray<int32> & ExcludedBoneIndices,TArray<int32> & OutValidTris,TArray<int32> & OutValidVerts)
```

AST с фрагментами · строки 225–281

```
229 Объявляет — int32 MaxBoneInfluences = SkinWeightBuffer->GetMaxBoneInfluences();
230 Объявляет — auto VertIsValid = [&](FSkelMeshRenderSection& Section, int32 VertexIdx) { #if !PLATFORM_LITTLE_ENDIAN // uint8[] elements in LOD.VertexBufferGPUSkin have been swapped for VET_UBYTE4 vertex stream use for (int32 InfluenceIndex = MAX_INFLUENCES - 1; InfluenceIndex >= MAX_INFLUENCES - Section.MaxBoneInfluences; InfluenceIndex--) #else for (int32 InfluenceIndex = 0; InfluenceIndex < MaxBoneInfluences; InfluenceIndex++) #endif { int32 BoneIndex = Section.BoneMap[SkinWeightBuffer->GetBoneIndex(VertexIdx, InfluenceIndex)]; if (IncludedBoneIndices.Contains(BoneIndex) && !ExcludedBoneIndices.Contains(BoneIndex)) { return true; } } return false; };
250 Перебор — for (FSkelMeshRenderSection& Section : LODData.RenderSections)
252   Объявляет — FName MaterialName = SkeletalMesh->GetMaterials()[Section.MaterialIndex].MaterialSlotName;
254   Если (SamplingRegion.IsMaterialAllowed(MaterialName))
256     Объявляет — int32 StartTri = Section.BaseIndex;
257     Объявляет — int32 FinalIndex = StartTri + Section.NumTriangles * 3;
258     Цикл — for (int32 TriBase = StartTri; TriBase < FinalIndex; TriBase += 3)
260       Объявляет — int32 Idx0 = LODData.MultiSizeIndexContainer.GetIndexBuffer()->Get(TriBase);
261       Объявляет — int32 Idx1 = LODData.MultiSizeIndexContainer.GetIndexBuffer()->Get(TriBase + 1);
262       Объявляет — int32 Idx2 = LODData.MultiSizeIndexContainer.GetIndexBuffer()->Get(TriBase + 2);
264       Если (VertIsValid(Section, Idx0) || VertIsValid(Section, Idx1) || VertIsValid(Section, Idx2))
266         Вызывает OutValidTris.Add(TriBase)
270     Объявляет — int32 FirstVert = Section.BaseVertexIndex;
271     Объявляет — int32 MaxVert = FirstVert + Section.GetNumVertices();
272     Цикл — for (int32 VertexIdx = Section.BaseVertexIndex ; VertexIdx < MaxVert; ++VertexIdx)
274       Если (VertIsValid(Section, VertexIdx))
276         Вызывает OutValidVerts.Add(VertexIdx)
```

<a id="sym-1351298"></a>

## GetRegionValidData::__anonda34b1f50202

Source/Runtime/Engine/Private/SkeletalMeshSampling.cpp, строка 231 · function

```
GetRegionValidData::__anonda34b1f50202(FSkelMeshRenderSection& Section, int32 VertexIdx)
```

Лямбда AST с фрагментами · строки 231–248

```
230 Захват лямбды — [&]
232 Ветка препроцессора — #if !PLATFORM_LITTLE_ENDIAN
234   Цикл — for (int32 InfluenceIndex = MAX_INFLUENCES - 1; InfluenceIndex >= MAX_INFLUENCES - Section.MaxBoneInfluences; InfluenceIndex--) #else
236     Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < MaxBoneInfluences; InfluenceIndex++)
236       Операция — 
239 Объявляет — int32 BoneIndex = Section.BoneMap[SkinWeightBuffer->GetBoneIndex(VertexIdx, InfluenceIndex)];
241 Если (IncludedBoneIndices.Contains(BoneIndex) && !ExcludedBoneIndices.Contains(BoneIndex))
243   Возвращает true
247 Возвращает false
```

<a id="sym-1351299"></a>

## FSkeletalMeshSamplingInfo::BuildWholeMesh

Source/Runtime/Engine/Private/SkeletalMeshSampling.cpp, строка 283 · function

```
void FSkeletalMeshSamplingInfo::BuildWholeMesh(USkeletalMesh * SkeletalMesh)
```

AST · строки 283–298

```
286 Вызывает BuiltData.WholeMeshBuiltData.Reset(SkeletalMesh->GetLODNum())
287 Вызывает BuiltData.WholeMeshBuiltData.SetNum(SkeletalMesh->GetLODNum())
288 Цикл — for (int32 LODIndex = 0; LODIndex < SkeletalMesh->GetLODNum(); ++LODIndex)
290   Объявляет — FSkeletalMeshLODInfo& LODInfo = *SkeletalMesh->GetLODInfo(LODIndex);
291   Объявляет — FSkeletalMeshSamplingLODBuiltData& WholeMeshBuiltData = BuiltData.WholeMeshBuiltData[LODIndex];
293   Если (LODInfo.bSupportUniformlyDistributedSampling)
295     Вызывает WholeMeshBuiltData.AreaWeightedTriangleSampler.Init(SkeletalMesh, LODIndex, nullptr)
```

<a id="sym-1351300"></a>

## FSkeletalMeshSamplingInfo::BuildRegions

Source/Runtime/Engine/Private/SkeletalMeshSampling.cpp, строка 300 · function

```
void FSkeletalMeshSamplingInfo::BuildRegions(USkeletalMesh * SkeletalMesh)
```

AST · строки 300–337

```
303 Вызывает BuiltData.RegionBuiltData.Reset(Regions.Num())
304 Вызывает BuiltData.RegionBuiltData.SetNum(Regions.Num())
305 Цикл — for (int32 RegionIndex = 0; RegionIndex < Regions.Num(); ++RegionIndex)
307   Объявляет — FSkeletalMeshSamplingRegion& Region = Regions[RegionIndex];
308   Объявляет — FSkeletalMeshSamplingRegionBuiltData& RegionBuiltData = BuiltData.RegionBuiltData[RegionIndex];
309   Объявляет — int32 LODIndex = Region.LODIndex;
310   Если (LODIndex == INDEX_NONE)
312     Записывает в LODIndex значение SkeletalMesh->GetResourceForRendering()->LODRenderData.Num() - 1
314   Если (!SkeletalMesh->IsValidLODIndex(LODIndex))
316     Переходит к следующей итерации — continue;
319   Объявляет — FSkeletalMeshLODRenderData& LODData = SkeletalMesh->GetResourceForRendering()->LODRenderData[LODIndex];
320   Объявляет — FSkinWeightVertexBuffer* SkinWeightBuffer = &LODData.SkinWeightVertexBuffer;
321   Вызывает check(SkinWeightBuffer)
323   Объявляет — FReferenceSkeleton& RefSkel = SkeletalMesh->GetRefSkeleton();
324   Объявляет — TArray<int32> IncludedBoneIndices;
325   Объявляет — TArray<int32> ExcludedBoneIndices;
326   Вызывает Region.GetFilteredBones(RefSkel, IncludedBoneIndices, ExcludedBoneIndices)
328   Записывает в RegionBuiltData.BoneIndices значение IncludedBoneIndices
330   Вызывает GetRegionValidData(SkeletalMesh, Region, LODData, RefSkel, SkinWeightBuffer, IncludedBoneIndices, ExcludedBoneIndices, RegionBuiltData.TriangleIndices, RegionBuiltData.Vertices)
332   Если (Region.bSupportUniformlyDistributedSampling)
334     Вызывает RegionBuiltData.AreaWeightedSampler.Init(SkeletalMesh, LODIndex, &RegionBuiltData.TriangleIndices)
```

<a id="sym-1351301"></a>

## FSkeletalMeshSamplingInfo::IsSamplingEnabled

Source/Runtime/Engine/Private/SkeletalMeshSampling.cpp, строка 340 · function

```
bool FSkeletalMeshSamplingInfo::IsSamplingEnabled(const USkeletalMesh * OwnerMesh,int32 LODIndex) const
```

AST · строки 340–357

```
342 Вызывает check(OwnerMesh && OwnerMesh->IsValidLODIndex(LODIndex))
343 Если (OwnerMesh->GetLODInfo(LODIndex)->bAllowCPUAccess)
345   Возвращает true
348 Перебор — for (const FSkeletalMeshSamplingRegion& Region : Regions)
350   Если (Region.LODIndex == LODIndex)
352     Возвращает true
356 Возвращает false
```

<a id="sym-1351302"></a>

## __anon9102796a0102

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 77 · function

```
__anon9102796a0102(IConsoleVariable* InVariable)
```

Лямбда AST · строки 77–77

```
77 Захват лямбды — []
77 Объявляет — FSkinnedMeshComponentRecreateRenderStateContext Context(nullptr);
```

<a id="sym-1351303"></a>

## AllowLumenCardGenerationForSkeletalMeshes

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 82 · function

```
bool AllowLumenCardGenerationForSkeletalMeshes(EShaderPlatform Platform)
```

AST · строки 82–86

```
84 Возвращает CVarMeshCardRepresentationSkeletalMesh.GetValueOnAnyThread() != 0 && DoesPlatformSupportLumenGI(Platform)
```

<a id="sym-1351304"></a>

## FSkeletalMeshSceneProxy::FSkeletalMeshSceneProxy

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 92 · function

```
FSkeletalMeshSceneProxy::FSkeletalMeshSceneProxy(const USkinnedMeshComponent * Component,FSkeletalMeshRenderData * InRenderData)
```

AST · строки 92–94

```
93 Инициализирует — : FSkeletalMeshSceneProxy(FSkinnedMeshSceneProxyDesc(Component), InRenderData)
94 Пустое тело функции.
```

<a id="sym-1351305"></a>

## FSkeletalMeshSceneProxy::FSkeletalMeshSceneProxy

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 96 · function

```
FSkeletalMeshSceneProxy::FSkeletalMeshSceneProxy(const FSkinnedMeshSceneProxyDesc & InMeshDesc,FSkeletalMeshRenderData * InRenderData,int32 InMinLODLevel)
```

AST · строки 96–98

```
97 Инициализирует — : FSkeletalMeshSceneProxy(InMeshDesc, InRenderData)
98 Пустое тело функции.
```

<a id="sym-1351306"></a>

## FSkeletalMeshSceneProxy::FSkeletalMeshSceneProxy

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 100 · function

```
FSkeletalMeshSceneProxy::FSkeletalMeshSceneProxy(const FSkinnedMeshSceneProxyDesc & InMeshDesc,FSkeletalMeshRenderData * InRenderData)
```

AST · строки 100–378

```
101 Инициализирует — : FPrimitiveSceneProxy(InMeshDesc, InMeshDesc.GetSkinnedAsset()->GetFName()) , Owner(Cast<AActor>(InMeshDesc.GetOwner())) , MeshObject(InMeshDesc.MeshObject) , SkinnedAsset(InMeshDesc.GetSkinnedAsset()) , SceneExtensionProxy(MeshObject->CreateSceneExtensionProxy(InMeshDesc.GetSkinnedAsset(), true)) , RenderData(InRenderData) , MinLODLevel(InMeshDesc.MinLODLevel) , ForceStreamedLOD(InMeshDesc.ForceStreamedLOD) #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) , PhysicsAssetForDebug(InMeshDesc.GetPhysicsAsset()) #endif , OverlayMaterial(InMeshDesc.GetOverlayMaterial()) , OverlayMaterialMaxDrawDistance(InMeshDesc.GetOverlayMaterialMaxDrawDistance()) , WPODisableDistance(static_cast<float>(InMeshDesc.WorldPositionOffsetDisableDistance)) #if RHI_RAYTRACING , bAnySegmentUsesWorldPositionOffset(false) #endif , bForceWireframe(InMeshDesc.bForceWireframe) , bCanHighlightSelectedSections(InMeshDesc.bCanHighlightSelectedSections) , bRenderStatic(InMeshDesc.bRenderStatic) , bMobileGPUScene(false) #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) , bDrawDebugSkeleton(InMeshDesc.ShouldDrawDebugSkeleton()) #endif , bAllowDynamicMeshBounds(FMath::IsNearlyEqual(InMeshDesc.BoundsScale, 1.0f)) , bUseGpuLodSelection(false) , FeatureLevel(GetScene().GetFeatureLevel()) , bMaterialsNeedMorphUsage_GameThread(false) , MaterialRelevance(InMeshDesc.GetMaterialRelevance(GetScene().GetShaderPlatform())) #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) , DebugDrawColor(InMeshDesc.GetDebugDrawColor()) #endif #if WITH_EDITORONLY_DATA , StreamingDistanceMultiplier(FMath::Max(0.0f, InMeshDesc.StreamingDistanceMultiplier))
137 Вызывает check(MeshObject)
138 Вызывает check(RenderData)
140 Записывает в bEvaluateWorldPositionOffset значение InMeshDesc.EvaluateWorldPositionOffset()
142 Ветка препроцессора — #if WITH_EDITOR
143   Записывает в PoseWatchDynamicData значение nullptr
147 Записывает в bSkinnedMesh значение true
148 Записывает в bInstancedSkinnedMesh значение SceneExtensionProxy && SceneExtensionProxy->UseInstancing()
149 Записывает в bDoesMeshBatchesUseSceneInstanceCount значение bInstancedSkinnedMesh
150 Записывает в NumLODs значение RenderData->LODRenderData.Num()
152 Ветка препроцессора — #if RHI_RAYTRACING
153   Записывает в bHasRayTracingRepresentation значение RenderData->bSupportRayTracing && (bRenderStatic || CVarRayTracingSupportSkeletalMeshes.GetValueOnAnyThread() != 0)
154   Записывает в bRayTraceStatic значение bRenderStatic || bInstancedSkinnedMesh
158 Записывает в bHasDeformableMesh значение !bRenderStatic
160 Записывает в bIsCPUSkinned значение MeshObject->IsCPUSkinned()
162 Записывает в bCastCapsuleDirectShadow значение InMeshDesc.bCastDynamicShadow && InMeshDesc.CastShadow && InMeshDesc.bCastCapsuleDirectShadow && !InMeshDesc.bIsFirstPerson
163 Записывает в bCastsDynamicIndirectShadow значение InMeshDesc.bCastDynamicShadow && InMeshDesc.CastShadow && InMeshDesc.bCastCapsuleIndirectShadow && !InMeshDesc.bIsFirstPerson
165 Записывает в DynamicIndirectShadowMinVisibility значение FMath::Clamp(InMeshDesc.CapsuleIndirectShadowMinVisibility, 0.0f, 1.0f)
168 Записывает в bCastInsetShadow значение bCastInsetShadow || bCastCapsuleDirectShadow
171 Вызывает InMeshDesc.GetPreSkinnedLocalBounds(PreSkinnedLocalBounds)
173 Вызывает InMeshDesc.GetMaterialSlotsOverlayMaterial(MaterialSlotsOverlayMaterial)
175 Если (InMeshDesc.bPerBoneMotionBlur)
177   Записывает в bAlwaysHasVelocity значение true
180 Объявляет — const bool bUsePSOPrecacheFallbackMaterial = InMeshDesc.UsePSOPrecacheFallbackMaterial();
183 Записывает в bSupportsSortedTriangles значение InMeshDesc.bSortTriangles
186 Объявляет — extern bool GForceDefaultMaterial;
187 Объявляет — const bool bCastShadow = InMeshDesc.CastShadow;
188 Объявляет — bool bAnySectionCastsShadow = false;
189 Объявляет — bool bAnySectionHasSkelMeshUsage = false;
190 Объявляет — bool bAnySectionHasMeshDeformerUsage = false;
191 Вызывает LODSections.Reserve(RenderData->LODRenderData.Num())
192 Вызывает LODSections.AddZeroed(RenderData->LODRenderData.Num())
193 Цикл — for(int32 LODIdx=MinLODLevel; LODIdx < RenderData->LODRenderData.Num(); LODIdx++)
195   Объявляет — const FSkeletalMeshLODRenderData& LODData = RenderData->LODRenderData[LODIdx];
196   Объявляет — const FSkeletalMeshLODInfo& Info = *(InMeshDesc.GetSkinnedAsset()->GetLODInfo(LODIdx));
198   Объявляет — FLODSectionElements& LODSection = LODSections[LODIdx];
201   Вызывает LODSection.SectionElements.Empty(LODData.RenderSections.Num() )
202   Цикл — for(int32 SectionIndex = 0;SectionIndex < LODData.RenderSections.Num();SectionIndex++)
204     Объявляет — const FSkelMeshRenderSection& Section = LODData.RenderSections[SectionIndex];
207     Объявляет — int32 UseMaterialIndex = Section.MaterialIndex;
209     Если (SectionIndex < Info.LODMaterialMap.Num() && InMeshDesc.GetSkinnedAsset()->IsValidMaterialIndex(Info.LODMaterialMap[SectionIndex]))
211       Записывает в UseMaterialIndex значение Info.LODMaterialMap[SectionIndex]
212       Записывает в UseMaterialIndex значение FMath::Clamp( UseMaterialIndex, 0, InMeshDesc.GetSkinnedAsset()->GetNumMaterials())
217     Объявляет — const bool bSectionHidden = MeshObject->IsMaterialHidden(LODIdx,UseMaterialIndex);
220     Объявляет — UMaterialInterface* Material = InMeshDesc.GetMaterial(UseMaterialIndex);
221     Объявляет — bool bUseDefaultMaterial = (GForceDefaultMaterial && Material && !IsTranslucentBlendMode(*Material));
222     Если (bUsePSOPrecacheFallbackMaterial || bUseDefaultMaterial)
224       Записывает в Material значение (bUseDefaultMaterial || UPSOPrecacheSettingsManager::GetFallbackMaterial() == nullptr) ? UMaterial::GetDefaultMaterial(MD_Surface) : UPSOPrecacheSettingsManager::GetFallbackMaterial()
225       Обновляет MaterialRelevance операцией |= с Material->GetRelevance(GetScene().GetShaderPlatform())
229     Объявляет — const bool bUsesMeshDeformer = InMeshDesc.GetMeshDeformerInstanceForLOD(LODIdx) != nullptr;
230     Объявляет — const EMaterialUsage RequiredUsage = bUsesMeshDeformer ? MATUSAGE_MeshDeformer : MATUSAGE_SkeletalMesh;
231     Обновляет bAnySectionHasMeshDeformerUsage операцией |= с RequiredUsage == MATUSAGE_MeshDeformer
232     Обновляет bAnySectionHasSkelMeshUsage операцией |= с RequiredUsage == MATUSAGE_SkeletalMesh
233     Объявляет — bool bValidUsage = Material && Material->CheckMaterialUsage_Concurrent(RequiredUsage);
237     Если (bInstancedSkinnedMesh)
239       Обновляет bValidUsage операцией &= с Material && Material->CheckMaterialUsage_Concurrent(MATUSAGE_InstancedSkinnedMesh)
243     Объявляет — const bool bClothSection = Section.HasClothingData();
244     Если (bClothSection)
246       Обновляет bValidUsage операцией &= с Material && Material->CheckMaterialUsage_Concurrent(MATUSAGE_Clothing)
249     Если (!Material || !bValidUsage)
251       Вызывает UE_CLOGF(Material && !bValidUsage, LogSkeletalMesh, Warning, "Material with missing usage flag was applied to skeletal mesh %ls", *InMeshDesc.GetSkinnedAsset()->GetPathName())
255       Записывает в Material значение UMaterial::GetDefaultMaterial(MD_Surface)
256       Обновляет MaterialRelevance операцией |= с Material->GetRelevance(GetScene().GetShaderPlatform())
259     Объявляет — const bool bSectionCastsShadow = !bSectionHidden && bCastShadow && (InMeshDesc.GetSkinnedAsset()->IsValidMaterialIndex(UseMaterialIndex) == false || Section.bCastShadow);
262     Обновляет bAnySectionCastsShadow операцией |= с bSectionCastsShadow
264     Ветка препроцессора — #if RHI_RAYTRACING
265       Обновляет bAnySegmentUsesWorldPositionOffset операцией |= с MaterialRelevance.bUsesWorldPositionOffset
268     Объявляет — UMaterialInterface* SectionOverlayMaterial = FMaterialOverlayHelper::GetOverlayMaterial(MaterialSlotsOverlayMaterial, UseMaterialIndex);
270     Если (SectionOverlayMaterial != nullptr)
272       Если (!SectionOverlayMaterial->CheckMaterialUsage_Concurrent(MATUSAGE_SkeletalMesh))
274         Записывает в SectionOverlayMaterial значение nullptr
275         Вызывает UE_LOGF(LogSkeletalMesh, Warning, "Overlay material per section with missing usage flag was applied to skeletal mesh[%ls] LOD %d, section index %d.", *InMeshDesc.GetSkinnedAsset()->GetPathName(), LODIdx, SectionIndex)
276         Вызывает FMaterialOverlayHelper::ForceMaterial(MaterialSlotsOverlayMaterial, UseMaterialIndex, SectionOverlayMaterial)
278       Иначе
278         Если (bUsePSOPrecacheFallbackMaterial)
280           Записывает в SectionOverlayMaterial значение nullptr
281           Вызывает FMaterialOverlayHelper::ForceMaterial(MaterialSlotsOverlayMaterial, UseMaterialIndex, SectionOverlayMaterial)
285     Вызывает LODSection.SectionElements.Add( FSectionElementInfo( Material, bSectionCastsShadow, UseMaterialIndex, SectionOverlayMaterial ))
292     Вызывает MaterialsInUse_GameThread.Add(Material)
296 Если (OverlayMaterial != nullptr)
298   Объявляет — bool bInvalidUsage = false;
299   Если (bAnySectionHasSkelMeshUsage && !OverlayMaterial->CheckMaterialUsage_Concurrent(MATUSAGE_SkeletalMesh))
301     Записывает в bInvalidUsage значение true
302     Вызывает UE_LOGF(LogSkeletalMesh, Warning, "Overlay material with missing skel mesh usage flag was applied to skeletal mesh %ls", *InMeshDesc.GetSkinnedAsset()->GetPathName())
304   Если (bAnySectionHasMeshDeformerUsage && !OverlayMaterial->CheckMaterialUsage_Concurrent(MATUSAGE_MeshDeformer))
306     Записывает в bInvalidUsage значение true
307     Вызывает UE_LOGF(LogSkeletalMesh, Warning, "Overlay material with missing mesh deformer usage flag was applied to skeletal mesh %ls", *InMeshDesc.GetSkinnedAsset()->GetPathName())
309   Если (bInvalidUsage || bUsePSOPrecacheFallbackMaterial)
311     Записывает в OverlayMaterial значение nullptr
315 Записывает в bCastDynamicShadow значение bCastDynamicShadow && bAnySectionCastsShadow
318 Если (UPhysicsAsset* ShadowPhysicsAsset = InMeshDesc.GetSkinnedAsset()->GetShadowPhysicsAsset())
320   Если (InMeshDesc.CastShadow && (InMeshDesc.bCastCapsuleDirectShadow || InMeshDesc.bCastCapsuleIndirectShadow))
322     Цикл — for (int32 BodyIndex = 0; BodyIndex < ShadowPhysicsAsset->SkeletalBodySetups.Num(); BodyIndex++)
324       Объявляет — const UBodySetup* BodySetup = ShadowPhysicsAsset->SkeletalBodySetups[BodyIndex];
325       Объявляет — const int32 BoneIndex = InMeshDesc.GetBoneIndex(BodySetup->BoneName);
327       Если (BoneIndex != INDEX_NONE)
329         Объявляет — const FMatrix& RefBoneMatrix = InMeshDesc.GetSkinnedAsset()->GetComposedRefPoseMatrix(BoneIndex);
331         Объявляет — const int32 NumSpheres = BodySetup->AggGeom.SphereElems.Num();
332         Цикл — for (int32 SphereIndex = 0; SphereIndex < NumSpheres; SphereIndex++)
334           Объявляет — const FKSphereElem& SphereShape = BodySetup->AggGeom.SphereElems[SphereIndex];
335           Вызывает ShadowCapsuleData.Emplace(BoneIndex, FCapsuleShape(RefBoneMatrix.TransformPosition(SphereShape.Center), SphereShape.Radius, FVector(0.0f, 0.0f, 1.0f), 0.0f))
338         Объявляет — const int32 NumCapsules = BodySetup->AggGeom.SphylElems.Num();
339         Цикл — for (int32 CapsuleIndex = 0; CapsuleIndex < NumCapsules; CapsuleIndex++)
341           Объявляет — const FKSphylElem& SphylShape = BodySetup->AggGeom.SphylElems[CapsuleIndex];
342           Вызывает ShadowCapsuleData.Emplace(BoneIndex, FCapsuleShape(RefBoneMatrix.TransformPosition(SphylShape.Center), SphylShape.Radius, RefBoneMatrix.TransformVector((SphylShape.Rotation.Quaternion() * SphylBasis).Vector()), SphylShape.Length))
345         Если (NumSpheres > 0 || NumCapsules > 0)
347           Вызывает ShadowCapsuleBoneIndices.AddUnique(BoneIndex)
355 Если (ShadowCapsuleBoneIndices.Num())
357   Вызывает ShadowCapsuleBoneIndices.Sort()
361 Записывает в bImplementsStreamableAssetGathering значение true
363 Вызывает EnableGPUSceneSupportFlags()
364 Записывает в bMobileGPUScene значение UseGPUScene(GetScene().GetShaderPlatform()) && PlatformGPUSceneUsesUniformBufferView(GetScene().GetShaderPlatform())
365 Обновляет bVFRequiresPrimitiveUniformBuffer операцией |= с bMobileGPUScene
367 Если (IsAllowingApproximateOcclusionQueries())
369   Записывает в bAllowApproximateOcclusion значение (bAllowApproximateOcclusion || bRenderStatic)
372 Записывает в bStaticElementsAlwaysUseProxyPrimitiveUniformBuffer значение true
373 Записывает в bOpaqueOrMasked значение MaterialRelevance.bOpaque || MaterialRelevance.bMasked
374 Записывает в bSupportsMaterialCache значение MaterialRelevance.bSamplesMaterialCache
376 Вызывает UpdateVisibleInLumenScene()
377 Вызывает UpdateLumenCardsFromBounds()
```

<a id="sym-1351307"></a>

## FSkeletalMeshSceneProxy::~FSkeletalMeshSceneProxy

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 380 · function

```
FSkeletalMeshSceneProxy::~FSkeletalMeshSceneProxy()
```

AST · строки 380–387

```
382 Если (CardRepresentationData)
384   Операция — delete CardRepresentationData
385   Записывает в CardRepresentationData значение nullptr
```

<a id="sym-1351308"></a>

## FSkeletalMeshSceneProxy::GetStreamableRenderAssetInfo

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 389 · function

```
void FSkeletalMeshSceneProxy::GetStreamableRenderAssetInfo(const FBoxSphereBounds & InPrimitiveBounds,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamableRenderAssets) const
```

AST · строки 389–436

```
391 Объявляет — constexpr float ComponentScaling = 1.0f;
392 Объявляет — const EMaterialQualityLevel::Type QualityLevel = GetCurrentMaterialQualityLevelChecked();
393 Перебор — for (const FLODSectionElements& LOD : LODSections)
395   Перебор — for (const FSectionElementInfo& Section : LOD.SectionElements)
397     Если (const UMaterialInterface* ShadingMaterial = Section.Material)
399       Объявляет — const static FMeshUVChannelInfo Fallback(1.0f);
400       Объявляет — const FMeshUVChannelInfo* UVChannelData = SkinnedAsset->GetUVChannelData(Section.UseMaterialIndex);
401       Объявляет — const FMeshUVChannelInfo* UsedUVChannelData = UVChannelData ? UVChannelData : &Fallback;
403       Если (TSharedPtr<const FMaterialCachedTexturesSamplingInfo> CachedSamplingInfo = ShadingMaterial->GetCachedTexturesSamplingInfo())
405         Вызывает CachedSamplingInfo->GetStreamingRenderAssetPrimitiveInfo(InPrimitiveBounds, ComponentScaling, *UsedUVChannelData, QualityLevel, OutStreamableRenderAssets)
407       Иначе
411         Вызывает ensureMsgf(IsRunningCookCommandlet(), TEXT("No cached texture sampling info for material %s; skipping its textures in the streaming report."), *ShadingMaterial->GetName())
417 Если (SkinnedAsset->IsStreamable())
424   Объявляет — const int32 LODNum = SkinnedAsset->GetLODNum();
425   Если (LODNum > 0)
427     Вызывает ensureMsgf(ForceStreamedLOD < LODNum, TEXT("ForceStreamedLOD (%d) >= LODNum (%d) on %s; clamping to LODNum-1 to keep TexelFactor strictly negative."), ForceStreamedLOD, LODNum, *SkinnedAsset->GetName())
428     Объявляет — const float TexelFactor = ForceStreamedLOD >= 0 ? static_cast<float>(FMath::Min(ForceStreamedLOD, LODNum - 1) - LODNum) : InPrimitiveBounds.SphereRadius * 2.0f;
431     Объявляет — const bool bAllowInvalidTexelFactorWhenUnregistered = false;
432     Объявляет — const bool bAffectedByComponentScale = false;
433     Вызывает OutStreamableRenderAssets.Add(FStreamingRenderAssetPrimitiveInfo(SkinnedAsset, InPrimitiveBounds, TexelFactor, PackedRelativeBox_Identity, bAllowInvalidTexelFactorWhenUnregistered, bAffectedByComponentScale))
```

<a id="sym-1351309"></a>

## FSkeletalMeshSectionIter::FSkeletalMeshSectionIter

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 447 · function

```
FSkeletalMeshSectionIter::FSkeletalMeshSectionIter(const int32 InLODIdx,const FSkeletalMeshObject & InMeshObject,const FSkeletalMeshLODRenderData & InLODData,const FSkeletalMeshSceneProxy::FLODSectionElements & InLODSectionElements,bool bIgnorePreviewFilter=false)
```

AST · строки 447–461

```
448 Инициализирует — : SectionIndex(0) , MeshObject(InMeshObject) , LODSectionElements(InLODSectionElements) , Sections(InLODData.RenderSections) #if WITH_EDITORONLY_DATA , SectionIndexPreview(bIgnorePreviewFilter ? INDEX_NONE : InMeshObject.SectionIndexPreview) , MaterialIndexPreview(bIgnorePreviewFilter ? INDEX_NONE : InMeshObject.MaterialIndexPreview)
457 Цикл с условием — while (NotValidPreviewSection())
459   Операция — SectionIndex++
```

<a id="sym-1351310"></a>

## FSkeletalMeshSectionIter::operator ++

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 462 · function

```
FSkeletalMeshSectionIter & FSkeletalMeshSectionIter::operator ++()
```

Границы Ctags · строки 462–469

```
464 Тело цикла — do
466   Операция — SectionIndex++
464 Условие продолжения — (NotValidPreviewSection())
468 Возвращает *this
```

<a id="sym-1351311"></a>

## FSkeletalMeshSectionIter::operator bool

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 470 · function

```
FSkeletalMeshSectionIter::operator bool() const
```

Границы Ctags · строки 470–473

```
472 Возвращает ((SectionIndex < Sections.Num()) && LODSectionElements.SectionElements.IsValidIndex(GetSectionElementIndex()))
```

<a id="sym-1351312"></a>

## FSkeletalMeshSectionIter::GetSection

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 474 · function

```
const FSkelMeshRenderSection & FSkeletalMeshSectionIter::GetSection() const
```

Возвращает результат индексирования Sections значением SectionIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Sections.

Границы Ctags · строки 474–477

```
476 Возвращает Sections[SectionIndex]
```

<a id="sym-1351313"></a>

## FSkeletalMeshSectionIter::GetSectionElementIndex

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 478 · function

```
const int32 FSkeletalMeshSectionIter::GetSectionElementIndex() const
```

AST · строки 478–481

```
480 Возвращает SectionIndex
```

<a id="sym-1351314"></a>

## FSkeletalMeshSectionIter::GetSectionElementInfo

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 482 · function

```
const FSkeletalMeshSceneProxy::FSectionElementInfo & FSkeletalMeshSectionIter::GetSectionElementInfo() const
```

Границы Ctags · строки 482–486

```
484 Объявляет — int32 SectionElementInfoIndex = GetSectionElementIndex();
485 Возвращает LODSectionElements.SectionElements[SectionElementInfoIndex]
```

<a id="sym-1351315"></a>

## FSkeletalMeshSectionIter::NotValidPreviewSection

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 487 · function

```
bool FSkeletalMeshSectionIter::NotValidPreviewSection()
```

AST · строки 487–516

```
489 Ветка препроцессора — #if WITH_EDITORONLY_DATA
490   Если (MaterialIndexPreview == INDEX_NONE)
492     Объявляет — int32 ActualPreviewSectionIdx = SectionIndexPreview;
494     Возвращает (SectionIndex < Sections.Num()) && ((ActualPreviewSectionIdx >= 0) && (ActualPreviewSectionIdx != SectionIndex))
497   Иначе
499     Объявляет — int32 ActualPreviewMaterialIdx = MaterialIndexPreview;
500     Объявляет — int32 ActualPreviewSectionIdx = INDEX_NONE;
501     Если (ActualPreviewMaterialIdx != INDEX_NONE && Sections.IsValidIndex(SectionIndex))
503       Объявляет — const FSkeletalMeshSceneProxy::FSectionElementInfo& SectionInfo = LODSectionElements.SectionElements[SectionIndex];
504       Если (SectionInfo.UseMaterialIndex == ActualPreviewMaterialIdx)
506         Записывает в ActualPreviewSectionIdx значение SectionIndex
510     Возвращает (SectionIndex < Sections.Num()) && ((ActualPreviewMaterialIdx >= 0) && (ActualPreviewSectionIdx != SectionIndex))
513   Ветка препроцессора — #else
514     Возвращает false
```

<a id="sym-1351316"></a>

## FSkeletalMeshSceneProxy::CreateHitProxies

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 529 · function

```
HHitProxy * FSkeletalMeshSceneProxy::CreateHitProxies(UPrimitiveComponent * Component,TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

AST · строки 529–571

```
531 Если ( Component->GetOwner() )
533   Если ( LODSections.Num() > 0 )
535     Цикл — for ( int32 LODIndex = MinLODLevel; LODIndex < RenderData->LODRenderData.Num(); LODIndex++ )
537       Объявляет — const FSkeletalMeshLODRenderData& LODData = RenderData->LODRenderData[LODIndex];
539       Объявляет — FLODSectionElements& LODSection = LODSections[LODIndex];
541       Вызывает check(LODSection.SectionElements.Num() == LODData.RenderSections.Num())
543       Цикл — for ( int32 SectionIndex = 0; SectionIndex < LODData.RenderSections.Num(); SectionIndex++ )
545         Объявляет — HHitProxy* ActorHitProxy;
547         Объявляет — int32 MaterialIndex = LODData.RenderSections[SectionIndex].MaterialIndex;
548         Если ( Component->GetOwner()->IsA(ABrush::StaticClass()) && Component->IsA(UBrushComponent::StaticClass()) )
550           Записывает в ActorHitProxy значение new HActor(Component->GetOwner(), Component, HPP_Wireframe, SectionIndex, MaterialIndex)
552         Иначе
554           Записывает в ActorHitProxy значение new HActor(Component->GetOwner(), Component, Component->HitProxyPriority, SectionIndex, MaterialIndex)
558         Вызывает check(LODSection.SectionElements[SectionIndex].HitProxy == NULL)
559         Записывает в LODSection.SectionElements[SectionIndex].HitProxy значение ActorHitProxy
560         Вызывает OutHitProxies.Add(ActorHitProxy)
564   Иначе
566     Возвращает FPrimitiveSceneProxy::CreateHitProxies(Component, OutHitProxies)
570 Возвращает NULL
```

<a id="sym-1351317"></a>

## FSkeletalMeshSceneProxy::DrawStaticElements

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 574 · function

```
void FSkeletalMeshSceneProxy::DrawStaticElements(FStaticPrimitiveDrawInterface * PDI)
```

AST · строки 574–640

```
576 Если (!MeshObject)
578   Завершает вызов без значения
581 Если (!HasViewDependentDPG())
583   Объявляет — ESceneDepthPriorityGroup PrimitiveDPG = GetStaticDepthPriorityGroup();
585   Цикл — for (int32 LODIndex = MinLODLevel; LODIndex < NumLODs; ++LODIndex)
587     Объявляет — const FSkeletalMeshLODRenderData& LODData = RenderData->LODRenderData[LODIndex];
589     Если (LODSections.Num() > 0 && LODData.GetNumVertices() > 0)
591       Объявляет — float ScreenSize = MeshObject->GetScreenSize(LODIndex);
592       Объявляет — const FLODSectionElements& LODSection = LODSections[LODIndex];
593       Вызывает check(LODSection.SectionElements.Num() == LODData.RenderSections.Num())
595       Цикл — for (FSkeletalMeshSectionIter Iter(LODIndex, *MeshObject, LODData, LODSection); Iter; ++Iter)
597         Объявляет — const FSkelMeshRenderSection& Section = Iter.GetSection();
598         Объявляет — const int32 SectionIndex = Iter.GetSectionElementIndex();
599         Объявляет — const FVertexFactory* VertexFactory = MeshObject->GetStaticSkinVertexFactory(LODIndex, SectionIndex, ESkinVertexFactoryMode::Default);
601         Если (!VertexFactory || Section.NumTriangles == 0)
604           Переходит к следующей итерации — continue;
607         Объявляет — const FSectionElementInfo& SectionElementInfo = Iter.GetSectionElementInfo();
610         Если (MeshObject->IsMaterialHidden(LODIndex, SectionElementInfo.UseMaterialIndex) || Section.bDisabled)
612           Переходит к следующей итерации — continue;
615         Ветка препроцессора — #if WITH_EDITOR
616           Если (GIsEditor)
618             Вызывает PDI->SetHitProxy(SectionElementInfo.HitProxy)
622         Объявляет — FMeshBatch MeshElement;
623         Вызывает GetStaticMeshBatch(LODData, LODIndex, Section, SectionIndex, SectionElementInfo, VertexFactory, PrimitiveDPG, MeshElement)
625         Вызывает PDI->DrawMesh(MeshElement, ScreenSize)
627         Объявляет — UMaterialInterface* SectionOverlayMaterial = (SectionElementInfo.PerSectionOverlayMaterial != nullptr) ? SectionElementInfo.PerSectionOverlayMaterial : OverlayMaterial;
628         Если (SectionOverlayMaterial != nullptr)
630           Объявляет — FMeshBatch OverlayMeshBatch;
631           Вызывает GetOverlayMeshBatch(LODData, SectionOverlayMaterial, MeshElement, OverlayMeshBatch)
633           Объявляет — float OverlayMeshScreenSize = OverlayMaterialMaxDrawDistance;
634           Вызывает PDI->DrawMesh(OverlayMeshBatch, OverlayMeshScreenSize)
```

<a id="sym-1351318"></a>

## FSkeletalMeshSceneProxy::GetDynamicMeshElements

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 642 · function

```
void FSkeletalMeshSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 642–646

```
644 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FSkeletalMeshSceneProxy_GetMeshElements)
645 Вызывает GetMeshElementsConditionallySelectable(Views, ViewFamily, true, VisibilityMap, Collector)
```

<a id="sym-1351319"></a>

## FSkeletalMeshSceneProxy::GetMeshElementsConditionallySelectable

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 648 · function

```
void FSkeletalMeshSceneProxy::GetMeshElementsConditionallySelectable(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,bool bInSelectable,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 648–755

```
650 Если (!MeshObject)
652   Завершает вызов без значения
655 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SkeletalMesh)
657 Объявляет — const FEngineShowFlags& EngineShowFlags = ViewFamily.EngineShowFlags;
659 Объявляет — const int32 FirstLODIdx = RenderData->GetFirstValidLODIdx(RenderData->CurrentFirstLODIdx);
660 Если (FirstLODIdx == INDEX_NONE)
662   Ветка препроцессора — #if DO_CHECK
663     Вызывает UE_LOGF(LogSkeletalMesh, Warning, "Skeletal mesh %ls has no valid LODs for rendering.", *GetResourceName().ToString())
666 Иначе
668   Объявляет — const int32 LODIndex = MeshObject->GetLOD();
669   Вызывает check(LODIndex < RenderData->LODRenderData.Num())
670   Объявляет — const FSkeletalMeshLODRenderData& LODData = RenderData->LODRenderData[LODIndex];
672   Если (LODSections.Num() > 0 && LODIndex >= FirstLODIdx)
674     Вызывает check(RenderData->LODRenderData[LODIndex].GetNumVertices() > 0)
676     Объявляет — const FLODSectionElements& LODSection = LODSections[LODIndex];
678     Вызывает check(LODSection.SectionElements.Num() == LODData.RenderSections.Num())
680     Цикл — for (FSkeletalMeshSectionIter Iter(LODIndex, *MeshObject, LODData, LODSection); Iter; ++Iter)
682       Объявляет — const FSkelMeshRenderSection& Section = Iter.GetSection();
683       Объявляет — const int32 SectionIndex = Iter.GetSectionElementIndex();
684       Объявляет — const FSectionElementInfo& SectionElementInfo = Iter.GetSectionElementInfo();
686       Объявляет — bool bSectionSelected = false;
688       Ветка препроцессора — #if WITH_EDITORONLY_DATA
690         Если (MeshObject->SelectedEditorMaterial != INDEX_NONE)
692           Записывает в bSectionSelected значение (MeshObject->SelectedEditorMaterial == SectionElementInfo.UseMaterialIndex)
694         Иначе
696           Записывает в bSectionSelected значение (MeshObject->SelectedEditorSection == SectionIndex)
701       Если (MeshObject->IsMaterialHidden(LODIndex, SectionElementInfo.UseMaterialIndex) || Section.bDisabled || Section.NumTriangles == 0)
703         Переходит к следующей итерации — continue;
706       Вызывает GetDynamicElementsSection(Views, ViewFamily, VisibilityMap, LODData, LODIndex, SectionIndex, bSectionSelected, SectionElementInfo, bInSelectable, Collector)
711 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
712   Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
714     Если (VisibilityMap & (1 << ViewIndex))
716       Если ( PhysicsAssetForDebug )
718         Вызывает DebugDrawPhysicsAsset(ViewIndex, Collector, ViewFamily.EngineShowFlags)
721       Если (EngineShowFlags.MassProperties && DebugMassData.Num() > 0)
723         Объявляет — FPrimitiveDrawInterface* PDI = Collector.GetPDI(ViewIndex);
724         Если (MeshObject->GetComponentSpaceTransforms())
726           Объявляет — const TArray<FTransform>& ComponentSpaceTransforms = *MeshObject->GetComponentSpaceTransforms();
728           Перебор — for (const FDebugMassData& DebugMass : DebugMassData)
730             Если (ComponentSpaceTransforms.IsValidIndex(DebugMass.BoneIndex))
732               Объявляет — const FTransform BoneToWorld = ComponentSpaceTransforms[DebugMass.BoneIndex] * FTransform(GetLocalToWorld());
733               Вызывает DebugMass.DrawDebugMass(PDI, BoneToWorld)
739       Если (ViewFamily.EngineShowFlags.SkeletalMeshes)
741         Вызывает RenderBounds(Collector.GetPDI(ViewIndex), ViewFamily.EngineShowFlags, GetBounds(), IsSelected())
744       Если (ViewFamily.EngineShowFlags.Bones || bDrawDebugSkeleton)
746         Вызывает DebugDrawSkeleton(ViewIndex, Collector, ViewFamily.EngineShowFlags)
749       Ветка препроцессора — #if WITH_EDITOR
750         Вызывает DebugDrawPoseWatchSkeletons(ViewIndex, Collector, ViewFamily.EngineShowFlags)
```

<a id="sym-1351320"></a>

## FSkeletalMeshSceneProxy::UpdateLumenCardsFromBounds

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 757 · function

```
void FSkeletalMeshSceneProxy::UpdateLumenCardsFromBounds()
```

AST · строки 757–779

```
759 Если (CardRepresentationData)
761   Операция — delete CardRepresentationData
762   Записывает в CardRepresentationData значение nullptr
765 Если (!bVisibleInLumenScene || !AllowLumenCardGenerationForSkeletalMeshes(GetFeatureLevelShaderPlatform(FeatureLevel)))
767   Завершает вызов без значения
770 Записывает в CardRepresentationData значение new FCardRepresentationData
771 Объявляет — FMeshCardsBuildData& CardData = CardRepresentationData->MeshCardsBuildData;
773 Записывает в CardData.Bounds значение PreSkinnedLocalBounds.GetBox()
776 Записывает в CardData.bMostlyTwoSided значение true
778 Вызывает MeshCardRepresentation::SetCardsFromBounds(CardData)
```

<a id="sym-1351321"></a>

## FSkeletalMeshSceneProxy::GetMeshCardRepresentation

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 781 · function

```
const FCardRepresentationData * FSkeletalMeshSceneProxy::GetMeshCardRepresentation() const
```

AST · строки 781–784

```
783 Возвращает CardRepresentationData
```

<a id="sym-1351322"></a>

## FSkeletalMeshSceneProxy::GetStaticMeshBatch

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 786 · function

```
void FSkeletalMeshSceneProxy::GetStaticMeshBatch(const FSkeletalMeshLODRenderData & LODData,const int32 LODIndex,const FSkelMeshRenderSection & Section,const int32 SectionIndex,const FSectionElementInfo & SectionElementInfo,const FVertexFactory * VertexFactory,ESceneDepthPriorityGroup PrimitiveDPG,FMeshBatch & OutMeshBatch) const
```

AST · строки 786–835

```
796 Объявляет — FMeshBatchElement& BatchElement = OutMeshBatch.Elements[0];
797 Записывает в OutMeshBatch.DepthPriorityGroup значение PrimitiveDPG
798 Записывает в OutMeshBatch.VertexFactory значение VertexFactory
799 Записывает в OutMeshBatch.MaterialRenderProxy значение SectionElementInfo.Material->GetRenderProxy()
800 Записывает в OutMeshBatch.ReverseCulling значение IsLocalToWorldDeterminantNegative()
801 Записывает в OutMeshBatch.CastShadow значение SectionElementInfo.bEnableShadowCasting
802 Ветка препроцессора — #if RHI_RAYTRACING
803   Записывает в OutMeshBatch.CastRayTracedShadow значение OutMeshBatch.CastShadow && bCastDynamicShadow
805 Записывает в OutMeshBatch.Type значение PT_TriangleList
806 Записывает в OutMeshBatch.LODIndex значение LODIndex
807 Записывает в OutMeshBatch.SegmentIndex значение SectionIndex
808 Записывает в OutMeshBatch.MeshIdInPrimitive значение SectionIndex
810 Объявляет — int32 DynamicBoundsStartOffset = MeshObject->GetDynamicBoundsStartOffset(LODIndex);
811 Если (bAllowDynamicMeshBounds && DynamicBoundsStartOffset >= 0)
813   Записывает в OutMeshBatch.DynamicMeshBoundsIndex значение DynamicBoundsStartOffset + SectionIndex
816 Записывает в BatchElement.PrimitiveUniformBuffer значение GetUniformBuffer()
817 Записывает в BatchElement.FirstIndex значение Section.BaseIndex
818 Записывает в BatchElement.MinVertexIndex значение Section.BaseVertexIndex
819 Записывает в BatchElement.MaxVertexIndex значение LODData.GetNumVertices() - 1
820 Записывает в BatchElement.NumPrimitives значение Section.NumTriangles
821 Записывает в BatchElement.IndexBuffer значение LODData.MultiSizeIndexContainer.GetIndexBuffer()
822 Записывает в BatchElement.bFetchInstanceCountFromScene значение bInstancedSkinnedMesh
823 Записывает в BatchElement.NumInstances значение GetInstanceDataHeader().NumInstances
824 Записывает в BatchElement.bForceInstanceCulling значение bMobileGPUScene && VertexFactory && !VertexFactory->GetType()->SupportsGPUSkinPassThrough()
826 Если (bUseGpuLodSelection)
828   Записывает в BatchElement.MaxScreenSize значение MeshObject->GetScreenSize(LODIndex)
829   Записывает в BatchElement.MinScreenSize значение 0.0f
830   Если (LODIndex < MAX_STATIC_MESH_LODS - 1)
832     Записывает в BatchElement.MinScreenSize значение MeshObject->GetScreenSize(LODIndex + 1)
```

<a id="sym-1351323"></a>

## FSkeletalMeshSceneProxy::GetOverlayMeshBatch

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 837 · function

```
void FSkeletalMeshSceneProxy::GetOverlayMeshBatch(const FSkeletalMeshLODRenderData & LODData,UMaterialInterface * SectionOverlayMaterial,const FMeshBatch & MeshBatch,FMeshBatch & OutOverlayMeshBatch) const
```

AST · строки 837–846

```
839 Записывает в OutOverlayMeshBatch значение FMeshBatch(MeshBatch)
840 Записывает в OutOverlayMeshBatch.bOverlayMaterial значение true
841 Записывает в OutOverlayMeshBatch.CastShadow значение false
842 Записывает в OutOverlayMeshBatch.bSelectable значение false
843 Записывает в OutOverlayMeshBatch.MaterialRenderProxy значение SectionOverlayMaterial->GetRenderProxy()
845 Обновляет OutOverlayMeshBatch.MeshIdInPrimitive операцией += с LODData.RenderSections.Num()
```

<a id="sym-1351324"></a>

## FSkeletalMeshSceneProxy::CreateBaseMeshBatch

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 848 · function

```
void FSkeletalMeshSceneProxy::CreateBaseMeshBatch(const FSceneView * View,const FSkeletalMeshLODRenderData & LODData,const int32 LODIndex,const int32 SectionIndex,const FSectionElementInfo & SectionElementInfo,FMeshBatch & Mesh,ESkinVertexFactoryMode VFMode) const
```

AST · строки 848–879

```
850 Объявляет — const FSkelMeshRenderSection& Section = LODData.RenderSections[SectionIndex];
852 Если (Section.bDisabled && VFMode == ESkinVertexFactoryMode::RayTracing)
857   Записывает в Mesh.VertexFactory значение MeshObject->GetStaticSkinVertexFactory(LODIndex, SectionIndex, VFMode)
859 Иначе
861   Записывает в Mesh.VertexFactory значение MeshObject->GetSkinVertexFactory(View, LODIndex, SectionIndex, VFMode)
863 Записывает в Mesh.MaterialRenderProxy значение SectionElementInfo.Material->GetRenderProxy()
864 Ветка препроцессора — #if RHI_RAYTRACING
865   Записывает в Mesh.SegmentIndex значение SectionIndex
866   Записывает в Mesh.CastRayTracedShadow значение SectionElementInfo.bEnableShadowCasting && bCastDynamicShadow
869 Объявляет — FMeshBatchElement& BatchElement = Mesh.Elements[0];
870 Записывает в BatchElement.FirstIndex значение Section.BaseIndex
871 Записывает в BatchElement.IndexBuffer значение LODData.MultiSizeIndexContainer.GetIndexBuffer()
872 Записывает в BatchElement.MinVertexIndex значение Section.GetVertexBufferIndex()
873 Записывает в BatchElement.MaxVertexIndex значение Section.GetVertexBufferIndex() + Section.GetNumVertices() - 1
874 Записывает в BatchElement.bFetchInstanceCountFromScene значение bInstancedSkinnedMesh
875 Записывает в BatchElement.NumInstances значение GetInstanceDataHeader().NumInstances
876 Записывает в BatchElement.NumPrimitives значение Section.NumTriangles
877 Записывает в BatchElement.PrimitiveUniformBuffer значение GetUniformBuffer()
878 Записывает в BatchElement.bForceInstanceCulling значение bMobileGPUScene && Mesh.VertexFactory && !Mesh.VertexFactory->GetType()->SupportsGPUSkinPassThrough()
```

<a id="sym-1351325"></a>

## FSkeletalMeshSceneProxy::GetCurrentFirstLODIdx_Internal

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 881 · function

```
uint8 FSkeletalMeshSceneProxy::GetCurrentFirstLODIdx_Internal() const
```

AST · строки 881–884

```
883 Возвращает RenderData->CurrentFirstLODIdx
```

<a id="sym-1351326"></a>

## FSkeletalMeshSceneProxy::GetStreamingLODWantedDeficit

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 887 · function

```
uint8 FSkeletalMeshSceneProxy::GetStreamingLODWantedDeficit() const
```

AST · строки 887–899

```
889 Если (SkinnedAsset)
891   Объявляет — const FStreamableRenderResourceState State = SkinnedAsset->GetStreamableResourceState();
892   Объявляет — const uint8 WantedLODs = SkinnedAsset->GetCachedNumWantedLODs();
893   Если (WantedLODs > 0 && State.NumResidentLODs > 0)
895     Возвращает static_cast<uint8>(FMath::Max(0, (int32)WantedLODs - (int32)State.NumResidentLODs))
898 Возвращает 0
```

<a id="sym-1351327"></a>

## FSkeletalMeshSceneProxy::GetDesiredLODLevel_RenderThread

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 902 · function

```
FDesiredLODLevel FSkeletalMeshSceneProxy::GetDesiredLODLevel_RenderThread(const FSceneView * View) const
```

AST · строки 902–907

```
904 Объявляет — const int32 LODIndex = MeshObject->GetLOD();
905 Вызывает check(LODIndex >= MinLODLevel)
906 Возвращает FDesiredLODLevel::CreateFixed(LODIndex)
```

<a id="sym-1351328"></a>

## FSkeletalMeshSceneProxy::GetCachedGeometry

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 909 · function

```
bool FSkeletalMeshSceneProxy::GetCachedGeometry(FRDGBuilder & GraphBuilder,FCachedGeometry & OutCachedGeometry) const
```

AST · строки 909–912

```
911 Возвращает MeshObject != nullptr && MeshObject->GetCachedGeometry(GraphBuilder, OutCachedGeometry)
```

<a id="sym-1351329"></a>

## FSkeletalMeshSceneProxy::GetDynamicElementsSection

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 914 · function

```
void FSkeletalMeshSceneProxy::GetDynamicElementsSection(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,const FSkeletalMeshLODRenderData & LODData,const int32 LODIndex,const int32 SectionIndex,bool bSectionSelected,const FSectionElementInfo & SectionElementInfo,bool bInSelectable,FMeshElementCollector & Collector) const
```

AST · строки 914–1044

```
918 Объявляет — const FSkelMeshRenderSection& Section = LODData.RenderSections[SectionIndex];
920 Ветка препроцессора — #if !WITH_EDITOR
921   Объявляет — const bool bIsSelected = false;
922   Ветка препроцессора — #else // #if !WITH_EDITOR
923     Объявляет — bool bIsSelected = IsSelected();
926     Если ( !bIsSelected && bSectionSelected && bCanHighlightSelectedSections )
928       Записывает в bIsSelected значение true
930     Если (WantsEditorEffects())
932       Записывает в bIsSelected значение true
936 Объявляет — const bool bIsWireframe = ViewFamily.EngineShowFlags.Wireframe;
938 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
940   Если (VisibilityMap & (1 << ViewIndex))
942     Объявляет — const FSceneView* View = Views[ViewIndex];
944     Объявляет — FMeshBatch& Mesh = Collector.AllocateMesh();
946     Вызывает CreateBaseMeshBatch(View, LODData, LODIndex, SectionIndex, SectionElementInfo, Mesh)
949     Если (!Mesh.VertexFactory)
952       Переходит к следующей итерации — continue;
955     Обновляет Mesh.bWireframe операцией |= с bForceWireframe
956     Записывает в Mesh.Type значение PT_TriangleList
957     Записывает в Mesh.bSelectable значение bInSelectable
959     Объявляет — FMeshBatchElement& BatchElement = Mesh.Elements[0];
961     Ветка препроцессора — #if WITH_EDITOR
962       Записывает в Mesh.BatchHitProxyId значение SectionElementInfo.HitProxy ? SectionElementInfo.HitProxy->Id : FHitProxyId()
964       Если (bSectionSelected && bCanHighlightSelectedSections)
966         Записывает в Mesh.bUseSelectionOutline значение true
968       Иначе
970         Записывает в Mesh.bUseSelectionOutline значение !bCanHighlightSelectedSections && bIsSelected
974     Ветка препроцессора — #if WITH_EDITORONLY_DATA
975       Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
976         Если (bIsSelected && ViewFamily.EngineShowFlags.VertexColors && AllowDebugViewmodes())
979           Если (FMaterialRenderProxy* VertexColorVisualizationMaterialInstance = MeshPaintVisualize::GetMaterialRenderProxy(bIsSelected, IsHovered()))
981             Вызывает Collector.RegisterOneFrameMaterialProxy(VertexColorVisualizationMaterialInstance)
982             Записывает в Mesh.MaterialRenderProxy значение VertexColorVisualizationMaterialInstance
988     Записывает в Mesh.ReverseCulling значение IsLocalToWorldDeterminantNegative()
989     Записывает в Mesh.CastShadow значение SectionElementInfo.bEnableShadowCasting
990     Записывает в Mesh.bCanApplyViewModeOverrides значение true
991     Записывает в Mesh.bUseWireframeSelectionColoring значение bIsSelected
993     Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
994       Записывает в BatchElement.SkinCacheDebugColor значение MeshObject->GetSkinCacheVisualizationDebugColor(View->CurrentGPUSkinCacheVisualizationMode, SectionIndex)
995       Записывает в BatchElement.VisualizeElementIndex значение SectionIndex
996       Записывает в Mesh.VisualizeLODIndex значение LODIndex
999     Если (ensureMsgf(Mesh.MaterialRenderProxy, TEXT("GetDynamicElementsSection with invalid MaterialRenderProxy. Owner:%s LODIndex:%d UseMaterialIndex:%d"), *GetOwnerName().ToString(), LODIndex, SectionElementInfo.UseMaterialIndex))
1001       Вызывает Collector.AddMesh(ViewIndex, Mesh)
1004     Объявляет — const int32 NumVertices = Section.GetNumVertices();
1005     Вызывает INC_DWORD_STAT_BY(STAT_GPUSkinVertices,(uint32)(bIsCPUSkinned ? 0 : NumVertices))
1006     Вызывает INC_DWORD_STAT_BY(STAT_SkelMeshTriangles,Mesh.GetNumPrimitives())
1007     Вызывает INC_DWORD_STAT(STAT_SkelMeshDrawCalls)
1009     Объявляет — UMaterialInterface* ActiveOverlayMaterial = SectionElementInfo.PerSectionOverlayMaterial ? SectionElementInfo.PerSectionOverlayMaterial : OverlayMaterial;
1011     Если (ActiveOverlayMaterial != nullptr && OverlayMaterialMaxDrawDistance >= 0.f)
1013       Объявляет — const bool bHasOverlayCullDistance = OverlayMaterialMaxDrawDistance > 0.f && OverlayMaterialMaxDrawDistance != FLT_MAX && !ViewFamily.EngineShowFlags.DistanceCulledPrimitives;
1018       Объявляет — bool bAddOverlay = true;
1019       Если (bHasOverlayCullDistance)
1022         Объявляет — float MaxDrawDistanceScale = GetCachedScalabilityCVars().SkeletalMeshOverlayDistanceScale;
1023         Обновляет MaxDrawDistanceScale операцией *= с GetCachedScalabilityCVars().CalculateFieldOfViewDistanceScale(View->DesiredFOV)
1024         Объявляет — float DistanceSquared = (GetBounds().Origin - View->ViewMatrices.GetViewOrigin()).SizeSquared();
1025         Если (DistanceSquared > FMath::Square(OverlayMaterialMaxDrawDistance * MaxDrawDistanceScale))
1028           Записывает в bAddOverlay значение false
1032       Если (bAddOverlay)
1034         Объявляет — FMeshBatch& OverlayMeshBatch = Collector.AllocateMesh();
1035         Вызывает GetOverlayMeshBatch(LODData, ActiveOverlayMaterial, Mesh, OverlayMeshBatch)
1036         Вызывает Collector.AddMesh(ViewIndex, OverlayMeshBatch)
1038         Вызывает INC_DWORD_STAT_BY(STAT_SkelMeshTriangles, OverlayMeshBatch.GetNumPrimitives())
1039         Вызывает INC_DWORD_STAT(STAT_SkelMeshDrawCalls)
```

<a id="sym-1351330"></a>

## FSkeletalMeshSceneProxy::CreateRenderThreadResources

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 1046 · function

```
void FSkeletalMeshSceneProxy::CreateRenderThreadResources(FRHICommandListBase & RHICmdList)
```

AST · строки 1046–1060

```
1048 Ветка препроцессора — #if RHI_RAYTRACING
1049   Если (IsRayTracingAllowed())
1052     Записывает в RayTracingGeometryGroupHandle значение RenderData->RayTracingGeometryGroupHandle
1056 Если (SceneExtensionProxy)
1058   Вызывает SceneExtensionProxy->CreateRenderThreadResources(GetScene(), RHICmdList)
```

<a id="sym-1351331"></a>

## FSkeletalMeshSceneProxy::DestroyRenderThreadResources

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 1062 · function

```
void FSkeletalMeshSceneProxy::DestroyRenderThreadResources()
```

AST · строки 1062–1068

```
1064 Если (SceneExtensionProxy)
1066   Вызывает SceneExtensionProxy->DestroyRenderThreadResources()
```

<a id="sym-1351332"></a>

## FSkeletalMeshSceneProxy::HasRayTracingRepresentation

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 1071 · function

```
bool FSkeletalMeshSceneProxy::HasRayTracingRepresentation() const
```

AST · строки 1071–1074

```
1073 Возвращает bHasRayTracingRepresentation
```

<a id="sym-1351333"></a>

## FSkeletalMeshSceneProxy::GetRayTracingGeometryGroupHandle

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 1076 · function

```
RayTracing::FGeometryGroupHandle FSkeletalMeshSceneProxy::GetRayTracingGeometryGroupHandle() const
```

AST · строки 1076–1080

```
1078 Вызывает check(IsInRenderingThread() || IsInParallelRenderingThread())
1079 Возвращает RayTracingGeometryGroupHandle
```

<a id="sym-1351334"></a>

## FSkeletalMeshSceneProxy::GetStaticRayTracingGeometries

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 1082 · function

```
TArray<FRayTracingGeometry * > FSkeletalMeshSceneProxy::GetStaticRayTracingGeometries() const
```

AST · строки 1082–1104

```
1084 Если (IsRayTracingEnabled() && bHasRayTracingRepresentation && bRayTraceStatic)
1086   Объявляет — TArray<FRayTracingGeometry*> RayTracingGeometries;
1087   Вызывает RayTracingGeometries.AddDefaulted(RenderData->LODRenderData.Num())
1088   Цикл — for (int32 LODIndex = MinLODLevel; LODIndex < RenderData->LODRenderData.Num(); LODIndex++)
1090     Объявляет — FSkeletalMeshLODRenderData& LODRenderData = RenderData->LODRenderData[LODIndex];
1093     Если (LODRenderData.GetNumVertices() > 0)
1095       Вызывает ensure(LODRenderData.NumReferencingStaticSkeletalMeshObjects > 0)
1096       Записывает в RayTracingGeometries[LODIndex] значение &LODRenderData.StaticRayTracingGeometry
1100   Возвращает MoveTemp(RayTracingGeometries)
1103 Возвращает {}
```

<a id="sym-1351335"></a>

## FSkeletalMeshSceneProxy::GetStaticRayTracingInstances

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 1106 · function

```
void FSkeletalMeshSceneProxy::GetStaticRayTracingInstances(FStaticRayTracingInstances & OutRayTracingInstances)
```

AST · строки 1106–1169

```
1108 Объявляет — const ESceneDepthPriorityGroup PrimitiveDPG = GetStaticDepthPriorityGroup();
1109 Объявляет — const bool bIgnorePreviewFilter = true;
1111 Вызывает OutRayTracingInstances.LODs.SetNum(NumLODs)
1113 Цикл — for (int32 LODIndex = MinLODLevel; LODIndex < NumLODs; ++LODIndex)
1115   Объявляет — const FSkeletalMeshLODRenderData& LODData = RenderData->LODRenderData[LODIndex];
1117   Если (LODSections.Num() > 0 && LODData.GetNumVertices() > 0)
1119     Объявляет — const FLODSectionElements& LODSection = LODSections[LODIndex];
1120     Вызывает check(LODSection.SectionElements.Num() == LODData.RenderSections.Num())
1122     Объявляет — TArray<FMeshBatch> RayTracingMaterials;
1124     Цикл — for (FSkeletalMeshSectionIter Iter(LODIndex, *MeshObject, LODData, LODSection, bIgnorePreviewFilter); Iter; ++Iter)
1126       Объявляет — const FSkelMeshRenderSection& Section = Iter.GetSection();
1127       Объявляет — const int32 SectionIndex = Iter.GetSectionElementIndex();
1128       Объявляет — const FVertexFactory* VertexFactory = MeshObject->GetStaticSkinVertexFactory(LODIndex, SectionIndex, ESkinVertexFactoryMode::Default);
1130       Если (!VertexFactory || Section.NumTriangles == 0)
1133         Переходит к следующей итерации — continue;
1136       Объявляет — const FSectionElementInfo& SectionElementInfo = Iter.GetSectionElementInfo();
1139       Если (MeshObject->IsMaterialHidden(LODIndex, SectionElementInfo.UseMaterialIndex) || Section.bDisabled)
1141         Переходит к следующей итерации — continue;
1144       Объявляет — FMeshBatch MeshElement;
1145       Вызывает GetStaticMeshBatch(LODData, LODIndex, Section, SectionIndex, SectionElementInfo, VertexFactory, PrimitiveDPG, MeshElement)
1147       Вызывает RayTracingMaterials.Add(MeshElement)
1149       Объявляет — UMaterialInterface* SectionOverlayMaterial = (SectionElementInfo.PerSectionOverlayMaterial != nullptr) ? SectionElementInfo.PerSectionOverlayMaterial : OverlayMaterial;
1150       Если (SectionOverlayMaterial != nullptr)
1152         Объявляет — FMeshBatch OverlayMeshBatch;
1153         Вызывает GetOverlayMeshBatch(LODData, SectionOverlayMaterial, MeshElement, OverlayMeshBatch)
1155         Вызывает RayTracingMaterials.Add(OverlayMeshBatch)
1159     Если (RayTracingMaterials.IsEmpty())
1161       Переходит к следующей итерации — continue;
1164     Объявляет — FRayTracingInstance& OutRayTracingInstance = OutRayTracingInstances.LODs[LODIndex].Instances.AddDefaulted_GetRef();
1165     Записывает в OutRayTracingInstance.Geometry значение &LODData.StaticRayTracingGeometry
1166     Записывает в OutRayTracingInstance.Materials значение MoveTemp(RayTracingMaterials)
```

<a id="sym-1351336"></a>

## FSkeletalMeshSceneProxy::GetDynamicRayTracingInstances

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 1171 · function

```
void FSkeletalMeshSceneProxy::GetDynamicRayTracingInstances(FRayTracingInstanceCollector & Collector)
```

AST с фрагментами · строки 1171–1327

```
1173 Если (!ensure(CVarRayTracingSkeletalMeshes.GetValueOnRenderThread() && CVarRayTracingSupportSkeletalMeshes.GetValueOnRenderThread()))
1175   Завершает вызов без значения
1178 Объявляет — const int32 LODIndex = MeshObject->GetRayTracingLOD();
1179 Объявляет — FRayTracingGeometry* RayTracingGeometry = MeshObject->GetRayTracingGeometry();
1182 Если (LODIndex < RenderData->CurrentFirstLODIdx)
1184   Завершает вызов без значения
1187 Если (RayTracingGeometry == nullptr)
1189   Завершает вызов без значения
1193 Если (!ensureMsgf(LODIndex == RayTracingGeometry->LODIndex, TEXT("Mismatch between MeshObject ray tracing LOD and RayTracingGeometry (%s)."), *MeshObject->GetDebugName().ToString()))
1196   Завершает вызов без значения
1199 Вызывает check(RayTracingGeometry->GetInitializer().IndexBuffer.IsValid())
1202 Объявляет — bool bRequiresUpdate = RayTracingGeometry->GetRequiresUpdate() || !RayTracingGeometry->IsValid() || RayTracingGeometry->IsEvicted();
1204 Объявляет — TArray<FMeshBatch>& CollectorMeshBatches = Collector.AllocateMeshBatchArray();
1207 Вызывает check(LODIndex < RenderData->LODRenderData.Num())
1208 Объявляет — const FSkeletalMeshLODRenderData& LODData = RenderData->LODRenderData[LODIndex];
1210 Вызывает ensure(LODSections.Num() > 0)
1211 Объявляет — const FLODSectionElements& LODSection = LODSections[LODIndex];
1212 Вызывает check(LODSection.SectionElements.Num() == LODData.RenderSections.Num())
1215 Если (!ensure(LODSection.SectionElements.Num() == RayTracingGeometry->GetInitializer().Segments.Num()))
1217   Завершает вызов без значения
1220 Объявляет — TConstArrayView<const FSceneView*> Views = Collector.GetViews();
1221 Объявляет — const uint32 VisibilityMap = Collector.GetVisibilityMap();
1225 Объявляет — const int32 FirstActiveView = FMath::CountTrailingZeros(VisibilityMap);
1226 Вызывает checkf(Views.IsValidIndex(FirstActiveView), TEXT("There should be at least one active view when calling GetDynamicRayTracingInstances(...)."))
1228 Объявляет — const bool bIgnorePreviewFilter = true;
1230 Объявляет — bool bVFsSupportRayTracingDynamicGeometry = true;
1232 Цикл — for (FSkeletalMeshSectionIter Iter(LODIndex, *MeshObject, LODData, LODSection, bIgnorePreviewFilter); Iter; ++Iter)
1234   Объявляет — const FSkelMeshRenderSection& Section = Iter.GetSection();
1236   Если (Section.bDisabled)
1238     Переходит к следующей итерации — continue;
1241   Объявляет — const int32 SectionIndex = Iter.GetSectionElementIndex();
1242   Объявляет — const FSectionElementInfo& SectionElementInfo = Iter.GetSectionElementInfo();
1244   Объявляет — FMeshBatch MeshBatch;
1245   Вызывает CreateBaseMeshBatch(nullptr, LODData, LODIndex, SectionIndex, SectionElementInfo, MeshBatch, ESkinVertexFactoryMode::RayTracing)
1247   Вызывает CollectorMeshBatches.Add(MeshBatch)
1249   Если (bAnySegmentUsesWorldPositionOffset && !Section.bDisabled)
1251     Объявляет — const FVertexFactoryType* VertexFactoryType = MeshBatch.VertexFactory->GetType();
1253     Если (!ensureMsgf(VertexFactoryType->SupportsRayTracingDynamicGeometry(), TEXT("Mesh uses world position offset, but the vertex factory does not support ray tracing dynamic geometry. ") TEXT("MeshObject: %s, VertexFactory: %s."), *MeshObject->GetDebugName().ToString(), VertexFactoryType->GetName()))
1257       Записывает в bVFsSupportRayTracingDynamicGeometry значение false
1262 Если (CollectorMeshBatches.IsEmpty())
1264   Завершает вызов без значения
1267 Объявляет — const uint32 VertexBufferNumVertices = LODData.StaticVertexBuffers.PositionVertexBuffer.GetNumVertices();
1268 Объявляет — const uint32 VertexBufferStride = LODData.StaticVertexBuffers.PositionVertexBuffer.GetStride();
1270 Если (bAnySegmentUsesWorldPositionOffset && bVFsSupportRayTracingDynamicGeometry)
1272   Объявляет — TArray<FRayTracingGeometrySegment> GeometrySections;
1273   Вызывает GeometrySections.Reserve(LODData.RenderSections.Num())
1275   Цикл — for (FSkeletalMeshSectionIter Iter(LODIndex, *MeshObject, LODData, LODSection, bIgnorePreviewFilter); Iter; ++Iter)
1277     Объявляет — const FSkelMeshRenderSection& Section = Iter.GetSection();
1278     Объявляет — const FSectionElementInfo& SectionElementInfo = Iter.GetSectionElementInfo();
1280     Объявляет — FRayTracingGeometrySegment Segment;
1281     Записывает в Segment.VertexBufferStride значение VertexBufferStride
1282     Записывает в Segment.MaxVertices значение VertexBufferNumVertices
1283     Записывает в Segment.FirstPrimitive значение Section.BaseIndex / 3
1284     Записывает в Segment.NumPrimitives значение Section.NumTriangles
1285     Записывает в Segment.bEnabled значение !MeshObject->IsMaterialHidden(LODIndex, SectionElementInfo.UseMaterialIndex) && !Section.bDisabled && Section.bVisibleInRayTracing
1286     Вызывает GeometrySections.Add(Segment)
1289   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // TODO: Shouldn't directly modify FRayTracingGeometry initializer RayTracingGeometry->Initializer.Segments = GeometrySections;
1292   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS FRayTracingDynamicGeometryUpdateParams UpdateParams;
1295   Записывает в UpdateParams.MeshBatchesView значение CollectorMeshBatches
1296   Записывает в UpdateParams.bUsingIndirectDraw значение false
1297   Записывает в UpdateParams.NumVertices значение LODData.GetNumVertices()
1298   Записывает в UpdateParams.VertexBufferSize значение LODData.GetNumVertices() * (uint32)sizeof(FVector3f)
1299   Записывает в UpdateParams.NumTriangles значение RayTracingGeometry->GetInitializer().TotalPrimitiveCount
1300   Записывает в UpdateParams.Geometry значение RayTracingGeometry
1301   Записывает в UpdateParams.Buffer значение MeshObject->GetRayTracingDynamicVertexBuffer()
1302   Записывает в UpdateParams.bApplyWorldPositionOffset значение true
1303   Вызывает Collector.AddRayTracingGeometryUpdate(FirstActiveView, MoveTemp(UpdateParams))
1305 Иначе
1305   Если (bRequiresUpdate)
1308     Объявляет — FRayTracingDynamicGeometryUpdateParams UpdateParams;
1309     Записывает в UpdateParams.Geometry значение RayTracingGeometry
1310     Вызывает Collector.AddRayTracingGeometryUpdate(FirstActiveView, MoveTemp(UpdateParams))
1313 Объявляет — FRayTracingInstance RayTracingInstance;
1314 Записывает в RayTracingInstance.Geometry значение RayTracingGeometry
1315 Записывает в RayTracingInstance.MaterialsView значение CollectorMeshBatches
1316 Записывает в RayTracingInstance.NumTransforms значение 1
1318 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
1320   Если ((VisibilityMap & (1 << ViewIndex)) == 0)
1322     Переходит к следующей итерации — continue;
1325   Вызывает Collector.AddRayTracingInstance(ViewIndex, RayTracingInstance)
```

<a id="sym-1351337"></a>

## FSkeletalMeshSceneProxy::GetTypeHash

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 1330 · function

```
SIZE_T FSkeletalMeshSceneProxy::GetTypeHash() const
```

AST · строки 1330–1334

```
1332 Объявляет — static size_t UniquePointer;
1333 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-1351338"></a>

## FSkeletalMeshSceneProxy::HasDynamicIndirectShadowCasterRepresentation

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 1336 · function

```
bool FSkeletalMeshSceneProxy::HasDynamicIndirectShadowCasterRepresentation() const
```

AST · строки 1336–1339

```
1338 Возвращает CastsDynamicShadow() && CastsDynamicIndirectShadow()
```

<a id="sym-1351339"></a>

## FSkeletalMeshSceneProxy::GetShadowShapes

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 1341 · function

```
void FSkeletalMeshSceneProxy::GetShadowShapes(FVector PreViewTranslation,TArray<FCapsuleShape3f> & OutCapsuleShapes) const
```

AST · строки 1341–1367

```
1343 Вызывает SCOPE_CYCLE_COUNTER(STAT_GetShadowShapes)
1345 Объявляет — TConstArrayView<FMatrix44f> ReferenceToLocalMatrices = MeshObject->GetReferenceToLocalMatrices();
1346 Объявляет — const FMatrix& ProxyLocalToWorld = GetLocalToWorld();
1348 Объявляет — int32 CapsuleIndex = OutCapsuleShapes.Num();
1349 Вызывает OutCapsuleShapes.SetNum(OutCapsuleShapes.Num() + ShadowCapsuleData.Num(), EAllowShrinking::No)
1351 Перебор — for(const TPair<int32, FCapsuleShape>& CapsuleData : ShadowCapsuleData)
1353   Объявляет — FMatrix ReferenceToWorld = ProxyLocalToWorld;
1354   Если (ReferenceToLocalMatrices.IsValidIndex(CapsuleData.Key))
1356     Записывает в ReferenceToWorld значение FMatrix(ReferenceToLocalMatrices[CapsuleData.Key]) * ProxyLocalToWorld
1358   Объявляет — const float MaxScale = ReferenceToWorld.GetScaleVector().GetMax();
1360   Объявляет — FCapsuleShape3f& NewCapsule = OutCapsuleShapes[CapsuleIndex++];
1362   Записывает в NewCapsule.Center значение (FVector4f)(ReferenceToWorld.TransformPosition(CapsuleData.Value.Center) + PreViewTranslation)
1363   Записывает в NewCapsule.Radius значение CapsuleData.Value.Radius * MaxScale
1364   Записывает в NewCapsule.Orientation значение (FVector4f)ReferenceToWorld.TransformVector(CapsuleData.Value.Orientation).GetSafeNormal()
1365   Записывает в NewCapsule.Length значение CapsuleData.Value.Length * MaxScale
```

<a id="sym-1351340"></a>

## FSkeletalMeshSceneProxy::GetWorldMatrices

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 1374 · function

```
bool FSkeletalMeshSceneProxy::GetWorldMatrices(FMatrix & OutLocalToWorld,FMatrix & OutWorldToLocal) const
```

AST · строки 1374–1385

```
1376 Записывает в OutLocalToWorld значение GetLocalToWorld()
1377 Если (OutLocalToWorld.GetScaledAxis(EAxis::X).IsNearlyZero(UE_SMALL_NUMBER) && OutLocalToWorld.GetScaledAxis(EAxis::Y).IsNearlyZero(UE_SMALL_NUMBER) && OutLocalToWorld.GetScaledAxis(EAxis::Z).IsNearlyZero(UE_SMALL_NUMBER))
1381   Возвращает false
1383 Записывает в OutWorldToLocal значение GetLocalToWorld().InverseFast()
1384 Возвращает true
```

<a id="sym-1351341"></a>

## FSkeletalMeshSceneProxy::GetViewRelevance

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 1390 · function

```
FPrimitiveViewRelevance FSkeletalMeshSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST с фрагментами · строки 1390–1454

```
1393 Вызывает MeshObject->UpdateMinDesiredLODLevel(View, GetBounds())
1395 Объявляет — const auto& EngineShowFlags = View->Family->EngineShowFlags;
1397 Объявляет — const auto IsDynamic = [&] { #if !(UE_BUILD_SHIPPING) || WITH_EDITOR return IsRichView(*View->Family) || EngineShowFlags.Bounds || EngineShowFlags.Bones || EngineShowFlags.Collision || EngineShowFlags.VisualizeGPUSkinCache || (IsSelected() && EngineShowFlags.VertexColors) || bForceWireframe || bHasSelectedInstances #if WITH_EDITORONLY_DATA || MeshObject->SelectedEditorMaterial != -1 || MeshObject->SelectedEditorSection != -1 || (PoseWatchDynamicData && !PoseWatchDynamicData->PoseWatches.IsEmpty()) #endif ; #else return false; #endif };
1419 Объявляет — FPrimitiveViewRelevance Result;
1420 Записывает в Result.bDrawRelevance значение IsShown(View) && !!EngineShowFlags.SkeletalMeshes
1421 Записывает в Result.bShadowRelevance значение IsShadowCast(View)
1422 Записывает в Result.bStaticRelevance значение (bRenderStatic || GSkeletalMeshUseCachedMDCs) && MeshObject->SupportsStaticRelevance() // Switch to dynamic if the mesh object is not ready. GetDynamicMeshElements won't generate any mesh batch in this case.
		// Consequently, this mesh won't be drawn this frame but render time will be updated which triggers an update to the mesh object. && MeshObject->GetLOD() >= GetCurrentFirstLODIdx_Internal() && !IsDynamic()
1428 Записывает в Result.bDynamicRelevance значение ~Result.bStaticRelevance
1429 Записывает в Result.bRenderCustomDepth значение ShouldRenderCustomDepth()
1430 Записывает в Result.bRenderInMainPass значение ShouldRenderInMainPass()
1431 Записывает в Result.bRenderInDepthPass значение ShouldRenderInDepthPass()
1432 Записывает в Result.bUsesLightingChannels значение GetLightingChannelMask() != GetDefaultLightingChannelMask()
1433 Записывает в Result.bTranslucentSelfShadow значение bCastVolumetricTranslucentShadow
1435 Вызывает MaterialRelevance.SetPrimitiveViewRelevance(Result)
1437 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1438   Обновляет Result.bSeparateTranslucency операцией |= с EngineShowFlags.Constraints
1441 Ветка препроцессора — #if WITH_EDITOR
1443   Если (Result.bStaticRelevance)
1445     Записывает в Result.bEditorStaticSelectionRelevance значение (IsSelected() || IsHovered() || WantsEditorEffects())
1447     Записывает в Result.bEditorVisualizeLevelInstanceRelevance значение IsEditingLevelInstanceChild()
1451 Записывает в Result.bVelocityRelevance значение DrawsVelocity() && Result.bOpaque && Result.bRenderInMainPass
1453 Возвращает Result
```

<a id="sym-1351342"></a>

## FSkeletalMeshSceneProxy::GetViewRelevance::__anon9102796a0202

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 1398 · function

```
FSkeletalMeshSceneProxy::GetViewRelevance::__anon9102796a0202
```

Лямбда AST с фрагментами · строки 1398–1417

```
1397 Захват лямбды — [&]
1399 Ветка препроцессора — #if !(UE_BUILD_SHIPPING) || WITH_EDITOR
1400   Возвращает IsRichView(*View->Family) || EngineShowFlags.Bounds || EngineShowFlags.Bones || EngineShowFlags.Collision || EngineShowFlags.VisualizeGPUSkinCache || (IsSelected() && EngineShowFlags.VertexColors) || bForceWireframe || bHasSelectedInstances #if WITH_EDITORONLY_DATA || MeshObject->SelectedEditorMaterial != -1 || MeshObject->SelectedEditorSection != -1 || (PoseWatchDynamicData && !PoseWatchDynamicData->PoseWatches.IsEmpty()) #endif
1414   Ветка препроцессора — #else
1415     Возвращает false
```

<a id="sym-1351343"></a>

## FSkeletalMeshSceneProxy::CanBeOccluded

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 1456 · function

```
bool FSkeletalMeshSceneProxy::CanBeOccluded() const
```

AST · строки 1456–1459

```
1458 Возвращает !MaterialRelevance.bDisableDepthTest && !MaterialRelevance.bPostMotionBlurTranslucency && !ShouldRenderCustomDepth()
```

<a id="sym-1351344"></a>

## FSkeletalMeshSceneProxy::IsUsingDistanceCullFade

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 1461 · function

```
bool FSkeletalMeshSceneProxy::IsUsingDistanceCullFade() const
```

AST · строки 1461–1464

```
1463 Возвращает MaterialRelevance.bUsesDistanceCullFade
```

<a id="sym-1351345"></a>

## FSkeletalMeshSceneProxy::GetCurrentLODIndex

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 1467 · function

```
int32 FSkeletalMeshSceneProxy::GetCurrentLODIndex()
```

AST · строки 1467–1477

```
1469 Если (MeshObject)
1471   Возвращает MeshObject->GetLOD()
1473 Иначе
1475   Возвращает 0
```

<a id="sym-1351346"></a>

## FSkeletalMeshSceneProxy::DebugDrawPhysicsAsset

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 1482 · function

```
void FSkeletalMeshSceneProxy::DebugDrawPhysicsAsset(int32 ViewIndex,FMeshElementCollector & Collector,const FEngineShowFlags & EngineShowFlags) const
```

AST · строки 1482–1511

```
1484 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1485   Объявляет — const FMatrix& ProxyLocalToWorld = GetLocalToWorld();
1487   Объявляет — FMatrix ScalingMatrix = ProxyLocalToWorld;
1488   Объявляет — FVector TotalScale = ScalingMatrix.ExtractScaling();
1491   Если ( !TotalScale.IsNearlyZero() )
1493     Объявляет — FTransform LocalToWorldTransform(ProxyLocalToWorld);
1495     Объявляет — TArray<FTransform>* BoneSpaceBases = MeshObject->GetComponentSpaceTransforms();
1496     Если (BoneSpaceBases)
1499       Вызывает check(PhysicsAssetForDebug)
1500       Если (EngineShowFlags.Collision && IsCollisionEnabled())
1502         Вызывает PhysicsAssetForDebug->GetCollisionMesh(ViewIndex, Collector, SkinnedAsset->GetRefSkeleton(), *BoneSpaceBases, LocalToWorldTransform, TotalScale)
1504       Если (EngineShowFlags.Constraints)
1506         Вызывает PhysicsAssetForDebug->DrawConstraints(ViewIndex, Collector, SkinnedAsset->GetRefSkeleton(), *BoneSpaceBases, LocalToWorldTransform, TotalScale.X)
```

<a id="sym-1351347"></a>

## FSkeletalMeshSceneProxy::DebugDrawPoseWatchSkeletons

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 1514 · function

```
void FSkeletalMeshSceneProxy::DebugDrawPoseWatchSkeletons(int32 ViewIndex,FMeshElementCollector & Collector,const FEngineShowFlags & EngineShowFlags) const
```

AST · строки 1514–1525

```
1516 Объявляет — FPrimitiveDrawInterface* PDI = Collector.GetPDI(ViewIndex);
1518 Если (PoseWatchDynamicData)
1520   Перебор — for (const FAnimNodePoseWatch& PoseWatch : PoseWatchDynamicData->PoseWatches)
1522     Вызывает SkeletalDebugRendering::DrawBonesFromPoseWatch(PDI, PoseWatch, true)
```

<a id="sym-1351348"></a>

## FSkeletalMeshSceneProxy::DebugDrawSkeleton

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 1528 · function

```
void FSkeletalMeshSceneProxy::DebugDrawSkeleton(int32 ViewIndex,FMeshElementCollector & Collector,const FEngineShowFlags & EngineShowFlags) const
```

AST · строки 1528–1590

```
1530 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1531   Объявляет — const FMatrix& ProxyLocalToWorld = GetLocalToWorld();
1534   Если (!MeshObject || !MeshObject->GetComponentSpaceTransforms())
1536     Завершает вызов без значения
1539   Объявляет — FTransform LocalToWorldTransform(ProxyLocalToWorld);
1541   Объявляет — auto MakeRandomColorForSkeleton = [](uint32 InUID) { FRandomStream Stream((int32)InUID); const uint8 Hue = (uint8)(Stream.FRand()*255.f); return FLinearColor::MakeFromHSV8(Hue, 255, 255); };
1548   Объявляет — FPrimitiveDrawInterface* PDI = Collector.GetPDI(ViewIndex);
1549   Объявляет — TArray<FTransform>& ComponentSpaceTransforms = *MeshObject->GetComponentSpaceTransforms();
1550   Объявляет — const FReferenceSkeleton& RefSkeleton = SkinnedAsset->GetRefSkeleton();
1551   Объявляет — const int32 NumBones = FMath::Min(ComponentSpaceTransforms.Num(), RefSkeleton.GetNum());
1553   Цикл — for (int32 Index = 0; Index < NumBones; ++Index)
1555     Объявляет — const int32 ParentIndex = RefSkeleton.GetParentIndex(Index);
1556     Объявляет — FVector Start, End;
1558     Объявляет — FLinearColor LineColor = DebugDrawColor.Get(MakeRandomColorForSkeleton(GetPrimitiveComponentId().PrimIDValue));
1559     Объявляет — const FTransform Transform = ComponentSpaceTransforms[Index] * LocalToWorldTransform;
1561     Если (ParentIndex >= 0)
1563       Записывает в Start значение (ComponentSpaceTransforms[ParentIndex] * LocalToWorldTransform).GetLocation()
1564       Записывает в End значение Transform.GetLocation()
1566     Иначе
1568       Записывает в Start значение LocalToWorldTransform.GetLocation()
1569       Записывает в End значение Transform.GetLocation()
1572     Если (EngineShowFlags.Bones || bDrawDebugSkeleton)
1574       Если (CVarDebugDrawSimpleBones.GetValueOnRenderThread() != 0)
1576         Вызывает PDI->DrawLine(Start, End, LineColor, SDPG_Foreground, 0.0f, 1.0f)
1578       Иначе
1580         Вызывает SkeletalDebugRendering::DrawWireBone(PDI, Start, End, LineColor, SDPG_Foreground)
1583       Если (CVarDebugDrawBoneAxes.GetValueOnRenderThread() != 0)
1585         Вызывает SkeletalDebugRendering::DrawAxes(PDI, Transform, SDPG_Foreground)
```

<a id="sym-1351349"></a>

## FSkeletalMeshSceneProxy::DebugDrawSkeleton::__anon9102796a0302

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 1542 · function

```
FSkeletalMeshSceneProxy::DebugDrawSkeleton::__anon9102796a0302(uint32 InUID)
```

Лямбда AST · строки 1542–1546

```
1541 Захват лямбды — []
1543 Объявляет — FRandomStream Stream((int32)InUID);
1544 Объявляет — const uint8 Hue = (uint8)(Stream.FRand()*255.f);
1545 Возвращает FLinearColor::MakeFromHSV8(Hue, 255, 255)
```

<a id="sym-1351350"></a>

## FSkeletalMeshSceneProxy::UpdateMorphMaterialUsage_GameThread

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 1597 · function

```
void FSkeletalMeshSceneProxy::UpdateMorphMaterialUsage_GameThread(TArray<UMaterialInterface * > & MaterialUsingMorphTarget)
```

AST · строки 1597–1655

```
1599 Объявляет — bool bNeedsMorphUsage = MaterialUsingMorphTarget.Num() > 0;
1600 Если ( bNeedsMorphUsage != bMaterialsNeedMorphUsage_GameThread )
1603   Записывает в bMaterialsNeedMorphUsage_GameThread значение bNeedsMorphUsage
1605   Объявляет — TSet<UMaterialInterface*> MaterialsToSwap;
1606   Цикл — for (auto It = MaterialsInUse_GameThread.CreateConstIterator(); It; ++It)
1608     Объявляет — UMaterialInterface* Material = *It;
1609     Если (Material)
1611       Объявляет — const bool bCheckSkelUsage = Material->CheckMaterialUsage_Concurrent(MATUSAGE_SkeletalMesh);
1612       Если (!bCheckSkelUsage)
1614         Вызывает MaterialsToSwap.Add(Material)
1616       Иначе
1616         Если (MaterialUsingMorphTarget.Contains(Material))
1618           Объявляет — const bool bCheckMorphUsage = !bMaterialsNeedMorphUsage_GameThread || (bMaterialsNeedMorphUsage_GameThread && Material->CheckMaterialUsage_Concurrent(MATUSAGE_MorphTargets));
1620           Если (!bCheckMorphUsage)
1622             Вызывает MaterialsToSwap.Add(Material)
1629   Если (MaterialsToSwap.Num())
1631     Объявляет — TSet<UMaterialInterface*> InMaterialsToSwap = MaterialsToSwap;
1632     Объявляет — UMaterialInterface* DefaultMaterial = UMaterial::GetDefaultMaterial(MD_Surface);
1633     Объявляет — FSkeletalMeshSceneProxy* SkelMeshSceneProxy = this;
1634     Объявляет — FMaterialRelevance DefaultRelevance = DefaultMaterial->GetRelevance(GetScene().GetShaderPlatform());
1635     Вызывает ENQUEUE_RENDER_COMMAND(UpdateSkelProxyLODSectionElementsCmd)(UE::RenderCommandPipe::SkeletalMesh, [InMaterialsToSwap, DefaultMaterial, DefaultRelevance, SkelMeshSceneProxy] { for( int32 LodIdx=0; LodIdx < SkelMeshSceneProxy->LODSections.Num(); LodIdx++ ) { FLODSectionElements& LODSection = SkelMeshSceneProxy->LODSections[LodIdx]; for( int32 SectIdx=0; SectIdx < LODSection.SectionElements.Num(); SectIdx++ ) { FSectionElementInfo& SectionElement = LODSection.SectionElements[SectIdx]; if( InMaterialsToSwap.Contains(SectionElement.Material) ) { // fallback to default material if needed SectionElement.Material = DefaultMaterial; } } } SkelMeshSceneProxy->MaterialRelevance |= DefaultRelevance; })
```

<a id="sym-1351351"></a>

## FSkeletalMeshSceneProxy::UpdateMorphMaterialUsage_GameThread::__anon9102796a0402

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 1637 · function

```
FSkeletalMeshSceneProxy::UpdateMorphMaterialUsage_GameThread::__anon9102796a0402
```

Лямбда AST · строки 1637–1652

```
1636 Захват лямбды — [InMaterialsToSwap, DefaultMaterial, DefaultRelevance, SkelMeshSceneProxy]
1638 Цикл — for( int32 LodIdx=0; LodIdx < SkelMeshSceneProxy->LODSections.Num(); LodIdx++ )
1640   Объявляет — FLODSectionElements& LODSection = SkelMeshSceneProxy->LODSections[LodIdx];
1641   Цикл — for( int32 SectIdx=0; SectIdx < LODSection.SectionElements.Num(); SectIdx++ )
1643     Объявляет — FSectionElementInfo& SectionElement = LODSection.SectionElements[SectIdx];
1644     Если ( InMaterialsToSwap.Contains(SectionElement.Material) )
1647       Записывает в SectionElement.Material значение DefaultMaterial
1651 Обновляет SkelMeshSceneProxy->MaterialRelevance операцией |= с DefaultRelevance
```

<a id="sym-1351352"></a>

## FSkeletalMeshSceneProxy::GetPrimitiveDistance

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 1659 · function

```
bool FSkeletalMeshSceneProxy::GetPrimitiveDistance(int32 LODIndex,int32 SectionIndex,const FVector & ViewOrigin,float & PrimitiveDistance) const
```

AST · строки 1659–1669

```
1662 Если (FPrimitiveSceneProxy::GetPrimitiveDistance(LODIndex, SectionIndex, ViewOrigin, PrimitiveDistance))
1664   Объявляет — const float OneOverDistanceMultiplier = 1.f / FMath::Max<float>(UE_SMALL_NUMBER, StreamingDistanceMultiplier);
1665   Обновляет PrimitiveDistance операцией *= с OneOverDistanceMultiplier
1666   Возвращает true
1668 Возвращает false
```

<a id="sym-1351353"></a>

## FSkeletalMeshSceneProxy::GetMeshUVDensities

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 1671 · function

```
bool FSkeletalMeshSceneProxy::GetMeshUVDensities(int32 LODIndex,int32 SectionIndex,FVector4 & WorldUVDensities) const
```

AST · строки 1671–1692

```
1673 Если (LODSections.IsValidIndex(LODIndex) && LODSections[LODIndex].SectionElements.IsValidIndex(SectionIndex))
1676   Объявляет — const int32 MaterialIndex = LODSections[LODIndex].SectionElements[SectionIndex].UseMaterialIndex;
1677   Если (RenderData && RenderData->UVChannelDataPerMaterial.IsValidIndex(MaterialIndex))
1679     Объявляет — const float TransformScale = GetLocalToWorld().GetMaximumAxisScale();
1680     Объявляет — const float* LocalUVDensities = RenderData->UVChannelDataPerMaterial[MaterialIndex].LocalUVDensities;
1682     Вызывает WorldUVDensities.Set( LocalUVDensities[0] * TransformScale, LocalUVDensities[1] * TransformScale, LocalUVDensities[2] * TransformScale, LocalUVDensities[3] * TransformScale)
1688     Возвращает true
1691 Возвращает FPrimitiveSceneProxy::GetMeshUVDensities(LODIndex, SectionIndex, WorldUVDensities)
```

<a id="sym-1351354"></a>

## FSkeletalMeshSceneProxy::GetMaterialTextureScales

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 1694 · function

```
bool FSkeletalMeshSceneProxy::GetMaterialTextureScales(int32 LODIndex,int32 SectionIndex,const FMaterialRenderProxy * MaterialRenderProxy,FVector4f * OneOverScales,FIntVector4 * UVChannelIndices) const
```

AST · строки 1694–1724

```
1696 Если (LODSections.IsValidIndex(LODIndex) && LODSections[LODIndex].SectionElements.IsValidIndex(SectionIndex))
1698   Объявляет — const UMaterialInterface* Material = LODSections[LODIndex].SectionElements[SectionIndex].Material;
1699   Если (Material)
1702     Перебор — for (const FMaterialTextureInfo& TextureData : Material->GetTextureStreamingData())
1704       Объявляет — const int32 TextureIndex = TextureData.TextureIndex;
1705       Если (TextureData.IsValid(true))
1707         Записывает в OneOverScales[TextureIndex / 4][TextureIndex % 4] значение 1.f / TextureData.SamplingScale
1708         Записывает в UVChannelIndices[TextureIndex / 4][TextureIndex % 4] значение TextureData.UVChannelIndex
1711     Перебор — for (const FMaterialTextureInfo& TextureData : Material->TextureStreamingDataMissingEntries)
1713       Объявляет — const int32 TextureIndex = TextureData.TextureIndex;
1714       Если (TextureIndex >= 0 && TextureIndex < TEXSTREAM_MAX_NUM_TEXTURES_PER_MATERIAL)
1716         Записывает в OneOverScales[TextureIndex / 4][TextureIndex % 4] значение 1.f
1717         Записывает в UVChannelIndices[TextureIndex / 4][TextureIndex % 4] значение 0
1720     Возвращает true
1723 Возвращает false
```

<a id="sym-1351355"></a>

## FSkeletalMeshSceneProxy::OnTransformChanged

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 1727 · function

```
void FSkeletalMeshSceneProxy::OnTransformChanged(FRHICommandListBase & RHICmdList)
```

AST · строки 1727–1731

```
1730 Вызывает MeshObject->RefreshClothingTransforms(GetLocalToWorld(), GetScene().GetFrameNumber())
```

<a id="sym-1351356"></a>

## FSkeletalMeshSceneProxy::GetInstanceWorldPositionOffsetDisableDistance

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 1733 · function

```
bool FSkeletalMeshSceneProxy::GetInstanceWorldPositionOffsetDisableDistance(float & OutWPODisableDistance) const
```

AST · строки 1733–1737

```
1735 Записывает в OutWPODisableDistance значение WPODisableDistance
1736 Возвращает WPODisableDistance > 0.f
```

<a id="sym-1351357"></a>

## FSkeletalMeshSceneProxy::SetWorldPositionOffsetDisableDistance_GameThread

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 1739 · function

```
void FSkeletalMeshSceneProxy::SetWorldPositionOffsetDisableDistance_GameThread(int32 NewValue)
```

AST · строки 1739–1762

```
1741 Вызывает check(IsInGameThread())
1742 Вызывает ENQUEUE_RENDER_COMMAND(CmdSetSkelMeshWPODisableDistance)( [this, NewValue](FRHICommandList&) { const float NewFloatValue = static_cast<float>(NewValue); const bool bUpdate = !FMath::IsNearlyEqual(WPODisableDistance, NewFloatValue); const bool bToggleZero = bUpdate && (WPODisableDistance == 0.f || NewFloatValue == 0.f); if (bUpdate) { WPODisableDistance = NewFloatValue; if (FPrimitiveSceneInfo* PrimitiveSceneInfo = GetPrimitiveSceneInfo()) { GetScene().RequestUniformBufferUpdate(*PrimitiveSceneInfo); GetScene().RequestGPUSceneUpdate(*PrimitiveSceneInfo, EPrimitiveDirtyState::ChangedOther); if (bToggleZero) { GetRendererModule().RequestStaticMeshUpdate(PrimitiveSceneInfo); } } } })
```

<a id="sym-1351358"></a>

## FSkeletalMeshSceneProxy::SetWorldPositionOffsetDisableDistance_GameThread::__anon9102796a0502

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 1744 · function

```
FSkeletalMeshSceneProxy::SetWorldPositionOffsetDisableDistance_GameThread::__anon9102796a0502(FRHICommandList&)
```

Лямбда AST · строки 1744–1761

```
1743 Захват лямбды — [this, NewValue]
1745 Объявляет — const float NewFloatValue = static_cast<float>(NewValue);
1746 Объявляет — const bool bUpdate = !FMath::IsNearlyEqual(WPODisableDistance, NewFloatValue);
1747 Объявляет — const bool bToggleZero = bUpdate && (WPODisableDistance == 0.f || NewFloatValue == 0.f);
1748 Если (bUpdate)
1750   Записывает в WPODisableDistance значение NewFloatValue
1751   Если (FPrimitiveSceneInfo* PrimitiveSceneInfo = GetPrimitiveSceneInfo())
1753     Вызывает GetScene().RequestUniformBufferUpdate(*PrimitiveSceneInfo)
1754     Вызывает GetScene().RequestGPUSceneUpdate(*PrimitiveSceneInfo, EPrimitiveDirtyState::ChangedOther)
1755     Если (bToggleZero)
1757       Вызывает GetRendererModule().RequestStaticMeshUpdate(PrimitiveSceneInfo)
```

<a id="sym-1351359"></a>

## FSkeletalMeshSceneProxy::GetSkinningSceneExtensionProxy

Source/Runtime/Engine/Private/SkeletalMeshSceneProxy.cpp, строка 1764 · function

```
FSkinningSceneExtensionProxy * FSkeletalMeshSceneProxy::GetSkinningSceneExtensionProxy() const
```

Возвращает результат SceneExtensionProxy.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1764–1767

```
1766 Возвращает SceneExtensionProxy.Get()
```

<a id="sym-1351360"></a>

## USkeletalMeshSimplificationSettings::USkeletalMeshSimplificationSettings

Source/Runtime/Engine/Private/SkeletalMeshSimplificationSettings.cpp, строка 15 · function

```
USkeletalMeshSimplificationSettings::USkeletalMeshSimplificationSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–18

```
16 Инициализирует — : Super(ObjectInitializer)
17 Пустое тело функции.
```

<a id="sym-1351361"></a>

## USkeletalMeshSimplificationSettings::GetContainerName

Source/Runtime/Engine/Private/SkeletalMeshSimplificationSettings.cpp, строка 20 · function

```
FName USkeletalMeshSimplificationSettings::GetContainerName() const
```

AST · строки 20–24

```
22 Объявляет — static const FName ContainerName("Project");
23 Возвращает ContainerName
```

<a id="sym-1351362"></a>

## USkeletalMeshSimplificationSettings::GetCategoryName

Source/Runtime/Engine/Private/SkeletalMeshSimplificationSettings.cpp, строка 26 · function

```
FName USkeletalMeshSimplificationSettings::GetCategoryName() const
```

AST · строки 26–30

```
28 Объявляет — static const FName EditorCategoryName("Editor");
29 Возвращает EditorCategoryName
```

<a id="sym-1351363"></a>

## USkeletalMeshSimplificationSettings::SetSkeletalMeshReductionModuleName

Source/Runtime/Engine/Private/SkeletalMeshSimplificationSettings.cpp, строка 32 · function

```
void USkeletalMeshSimplificationSettings::SetSkeletalMeshReductionModuleName(FName InSkeletalMeshReductionModuleName)
```

AST · строки 32–36

```
34 Записывает в SkeletalMeshReductionModuleName значение InSkeletalMeshReductionModuleName
35 Вызывает CVarSkeletalMeshReductionModule->Set(*SkeletalMeshReductionModuleName.ToString())
```

<a id="sym-1351364"></a>

## USkeletalMeshSimplificationSettings::PostInitProperties

Source/Runtime/Engine/Private/SkeletalMeshSimplificationSettings.cpp, строка 38 · function

```
void USkeletalMeshSimplificationSettings::PostInitProperties()
```

AST · строки 38–48

```
40 Вызывает Super::PostInitProperties()
42 Ветка препроцессора — #if WITH_EDITOR
43   Если (IsTemplate())
45     Вызывает ImportConsoleVariableValues()
```

<a id="sym-1351365"></a>

## USkeletalMeshSimplificationSettings::PostEditChangeProperty

Source/Runtime/Engine/Private/SkeletalMeshSimplificationSettings.cpp, строка 53 · function

```
void USkeletalMeshSimplificationSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 53–61

```
55 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
57 Если (PropertyChangedEvent.Property)
59   Вызывает ExportValuesToConsoleVariables(PropertyChangedEvent.Property)
```

<a id="sym-1351366"></a>

## USkeletalMeshDescriptionBulkData::USkeletalMeshDescriptionBulkData

Source/Runtime/Engine/Private/SkeletalMeshSourceModel.cpp, строка 17 · function

```
USkeletalMeshDescriptionBulkData::USkeletalMeshDescriptionBulkData()
```

AST · строки 17–25

```
19 Ветка препроцессора — #if WITH_EDITOR
22   Объявляет — constexpr bool bTransient = true;
23   Записывает в PreallocatedMeshDescription значение CreateDefaultSubobject<USkeletalMeshDescription>(TEXT("MeshDescription"), bTransient)
```

<a id="sym-1351367"></a>

## USkeletalMeshDescriptionBulkData::Initialize

Source/Runtime/Engine/Private/SkeletalMeshSourceModel.cpp, строка 28 · function

```
void USkeletalMeshDescriptionBulkData::Initialize()
```

AST · строки 28–36

```
32 Операция — (void)AtomicallyClearInternalFlags(EInternalObjectFlags::Async)
33 Ветка препроцессора — #if WITH_EDITOR
34   Операция — (void)PreallocatedMeshDescription->AtomicallyClearInternalFlags(EInternalObjectFlags::Async)
```

<a id="sym-1351368"></a>

## FSkeletalMeshSourceModel::FSkeletalMeshSourceModel

Source/Runtime/Engine/Private/SkeletalMeshSourceModel.cpp, строка 39 · function

```
FSkeletalMeshSourceModel::FSkeletalMeshSourceModel()
```

AST · строки 39–43

```
39 Инициализирует — : Bounds(ForceInitToZero)
41 Пустое тело функции.
```

<a id="sym-1351369"></a>

## FSkeletalMeshSourceModel::FSkeletalMeshSourceModel

Source/Runtime/Engine/Private/SkeletalMeshSourceModel.cpp, строка 46 · function

```
FSkeletalMeshSourceModel::FSkeletalMeshSourceModel(FSkeletalMeshSourceModel && InSource)
```

AST · строки 46–49

```
48 Записывает в *this значение MoveTemp(InSource)
```

<a id="sym-1351370"></a>

## FSkeletalMeshSourceModel::operator =

Source/Runtime/Engine/Private/SkeletalMeshSourceModel.cpp, строка 52 · function

```
FSkeletalMeshSourceModel & FSkeletalMeshSourceModel::operator =(FSkeletalMeshSourceModel && InSource)
```

Границы Ctags · строки 52–67

```
54 Ветка препроцессора — #if WITH_EDITOR
55   Записывает в RawMeshBulkData значение MoveTemp(InSource.RawMeshBulkData)
58   Объявляет — FScopeLock LockA(FMath::Max(&MeshDescriptionBulkDataMutex, &InSource.MeshDescriptionBulkDataMutex));
59   Объявляет — FScopeLock LockB(FMath::Min(&MeshDescriptionBulkDataMutex, &InSource.MeshDescriptionBulkDataMutex));
61   Записывает в MeshDescriptionBulkData значение InSource.MeshDescriptionBulkData
62   Записывает в InSource.MeshDescriptionBulkData значение nullptr
66 Возвращает *this
```

<a id="sym-1351371"></a>

## FSkeletalMeshSourceModel::Initialize

Source/Runtime/Engine/Private/SkeletalMeshSourceModel.cpp, строка 69 · function

```
void FSkeletalMeshSourceModel::Initialize(USkeletalMesh * InOwner)
```

AST · строки 69–86

```
71 Ветка препроцессора — #if WITH_EDITOR
72   Объявляет — FScopeLock Lock(&MeshDescriptionBulkDataMutex);
74   Если (!MeshDescriptionBulkData)
78     Объявляет — FGCScopeGuard Guard;
79     Записывает в MeshDescriptionBulkData значение NewObject<USkeletalMeshDescriptionBulkData>(InOwner, NAME_None, RF_Transactional)
80     Вызывает MeshDescriptionBulkData->Initialize()
84   Вызывает check(MeshDescriptionBulkData->GetMeshDescription() == nullptr)
```

<a id="sym-1351372"></a>

## FSkeletalMeshSourceModel::GetSkinWeightProfileNames

Source/Runtime/Engine/Private/SkeletalMeshSourceModel.cpp, строка 89 · function

```
TConstArrayView<FName> FSkeletalMeshSourceModel::GetSkinWeightProfileNames() const
```

AST · строки 89–101

```
91 Если (CachedSkinWeightProfileNames.Num() == 1 && CachedSkinWeightProfileNames[0] == NAME_None)
93   Ветка препроцессора — #if WITH_EDITOR
94     Вызывает const_cast<FSkeletalMeshSourceModel*>(this)->UpdateCachedMeshStatisticsFromBulkIfNeeded()
95     Ветка препроцессора — #else
96       Объявляет — static TArray<FName> EmptyArray;
97       Возвращает EmptyArray
100 Возвращает CachedSkinWeightProfileNames
```

<a id="sym-1351373"></a>

## FSkeletalMeshSourceModel::GetMorphTargetNames

Source/Runtime/Engine/Private/SkeletalMeshSourceModel.cpp, строка 103 · function

```
TConstArrayView<FName> FSkeletalMeshSourceModel::GetMorphTargetNames() const
```

AST · строки 103–115

```
105 Если (CachedMorphTargetNames.Num() == 1 && CachedMorphTargetNames[0] == NAME_None)
107   Ветка препроцессора — #if WITH_EDITOR
108     Вызывает const_cast<FSkeletalMeshSourceModel*>(this)->UpdateCachedMeshStatisticsFromBulkIfNeeded()
109     Ветка препроцессора — #else
110       Объявляет — static TArray<FName> EmptyArray;
111       Возвращает EmptyArray
114 Возвращает CachedMorphTargetNames
```

<a id="sym-1351374"></a>

## FSkeletalMeshSourceModel::GetVertexColorGuid

Source/Runtime/Engine/Private/SkeletalMeshSourceModel.cpp, строка 117 · function

```
TOptional<FGuid> FSkeletalMeshSourceModel::GetVertexColorGuid() const
```

AST · строки 117–132

```
119 Ветка препроцессора — #if WITH_EDITOR
120   Если (!CachedHasVertexColors.IsSet())
122     Вызывает const_cast<FSkeletalMeshSourceModel*>(this)->UpdateCachedMeshStatisticsFromBulkIfNeeded()
126 Если (CachedHasVertexColors.Get(false))
128   Возвращает CachedVertexColorGuid
131 Возвращает {}
```

<a id="sym-1351375"></a>

## FSkeletalMeshSourceModel::IsInitialized

Source/Runtime/Engine/Private/SkeletalMeshSourceModel.cpp, строка 139 · function

```
bool FSkeletalMeshSourceModel::IsInitialized() const
```

AST · строки 139–144

```
141 Объявляет — FScopeLock Lock(&MeshDescriptionBulkDataMutex);
143 Возвращает MeshDescriptionBulkData != nullptr
```

<a id="sym-1351376"></a>

## FSkeletalMeshSourceModel::HasMeshDescription

Source/Runtime/Engine/Private/SkeletalMeshSourceModel.cpp, строка 147 · function

```
bool FSkeletalMeshSourceModel::HasMeshDescription() const
```

AST · строки 147–164

```
149 Объявляет — FScopeLock Lock(&MeshDescriptionBulkDataMutex);
151 Если (!ensure(MeshDescriptionBulkData != nullptr))
153   Возвращает false
156 Если (MeshDescriptionBulkData->IsBulkDataValid() || MeshDescriptionBulkData->HasCachedMeshDescription())
158   Возвращает true
163 Возвращает RawMeshBulkData.IsValid()
```

<a id="sym-1351377"></a>

## FSkeletalMeshSourceModel::CreateMeshDescription

Source/Runtime/Engine/Private/SkeletalMeshSourceModel.cpp, строка 166 · function

```
FMeshDescription * FSkeletalMeshSourceModel::CreateMeshDescription()
```

AST · строки 166–180

```
168 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSkeletalMeshSourceData::CreateMeshDescription)
169 Объявляет — FScopeLock Lock(&MeshDescriptionBulkDataMutex);
171 Если (!ensure(MeshDescriptionBulkData != nullptr))
173   Возвращает nullptr
177 Записывает в RawMeshBulkData значение nullptr
179 Возвращает &MeshDescriptionBulkData->CreateMeshDescription()->GetMeshDescription()
```

<a id="sym-1351378"></a>

## FSkeletalMeshSourceModel::GetMeshDescription

Source/Runtime/Engine/Private/SkeletalMeshSourceModel.cpp, строка 183 · function

```
FMeshDescription * FSkeletalMeshSourceModel::GetMeshDescription() const
```

AST · строки 183–211

```
185 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSkeletalMeshSourceData::GetMeshDescription)
186 Объявляет — FScopeLock Lock(&MeshDescriptionBulkDataMutex);
188 Если (!ensure(MeshDescriptionBulkData))
190   Возвращает nullptr
193 Если (!MeshDescriptionBulkData->HasCachedMeshDescription())
195   Объявляет — FMeshDescription MeshDescription;
196   Если (LoadMeshDescriptionFromBulkData(MeshDescription))
198     Объявляет — UMeshDescriptionBase* MeshDescriptionBase = MeshDescriptionBulkData->CreateMeshDescription();
199     Вызывает MeshDescriptionBase->SetMeshDescription(MoveTemp(MeshDescription))
203 Если (MeshDescriptionBulkData->HasCachedMeshDescription())
205   Объявляет — FMeshDescription& MeshDescription = MeshDescriptionBulkData->GetMeshDescription()->GetMeshDescription();
206   Вызывает UpdateBonesDataIfNeeded(MeshDescription)
207   Возвращает &MeshDescription
210 Возвращает nullptr
```

<a id="sym-1351379"></a>

## FSkeletalMeshSourceModel::CommitMeshDescription

Source/Runtime/Engine/Private/SkeletalMeshSourceModel.cpp, строка 214 · function

```
void FSkeletalMeshSourceModel::CommitMeshDescription(bool bInUseHashAsGuid)
```

AST · строки 214–234

```
216 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSkeletalMeshSourceData::CommitMeshDescription)
217 Объявляет — FScopeLock Lock(&MeshDescriptionBulkDataMutex);
219 Если (!ensure(MeshDescriptionBulkData))
221   Завершает вызов без значения
224 Если (MeshDescriptionBulkData->HasCachedMeshDescription())
226   Вызывает MeshDescriptionBulkData->CommitMeshDescription(bInUseHashAsGuid)
227   Вызывает UpdateCachedMeshStatistics(&MeshDescriptionBulkData->GetMeshDescription()->GetMeshDescription())
229 Иначе
231   Вызывает MeshDescriptionBulkData->Empty()
232   Вызывает UpdateCachedMeshStatistics(nullptr)
```

<a id="sym-1351380"></a>

## FSkeletalMeshSourceModel::CloneMeshDescription

Source/Runtime/Engine/Private/SkeletalMeshSourceModel.cpp, строка 237 · function

```
bool FSkeletalMeshSourceModel::CloneMeshDescription(FMeshDescription & OutMeshDescription) const
```

AST · строки 237–254

```
239 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSkeletalMeshSourceData::CloneMeshDescription)
240 Объявляет — FScopeLock Lock(&MeshDescriptionBulkDataMutex);
242 Если (!ensure(MeshDescriptionBulkData))
244   Возвращает false
247 Если (MeshDescriptionBulkData->HasCachedMeshDescription())
249   Записывает в OutMeshDescription значение MeshDescriptionBulkData->GetMeshDescription()->GetMeshDescription()
250   Возвращает true
253 Возвращает LoadMeshDescriptionFromBulkData(OutMeshDescription)
```

<a id="sym-1351381"></a>

## FSkeletalMeshSourceModel::ClearMeshDescription

Source/Runtime/Engine/Private/SkeletalMeshSourceModel.cpp, строка 257 · function

```
void FSkeletalMeshSourceModel::ClearMeshDescription()
```

AST · строки 257–266

```
259 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSkeletalMeshSourceData::ClearMeshDescription)
260 Объявляет — FScopeLock Lock(&MeshDescriptionBulkDataMutex);
262 Если (ensure(MeshDescriptionBulkData))
264   Вызывает MeshDescriptionBulkData->RemoveMeshDescription()
```

<a id="sym-1351382"></a>

## FSkeletalMeshSourceModel::ClearAllMeshData

Source/Runtime/Engine/Private/SkeletalMeshSourceModel.cpp, строка 269 · function

```
void FSkeletalMeshSourceModel::ClearAllMeshData()
```

AST · строки 269–279

```
271 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSkeletalMeshSourceData::ClearAllMeshData)
272 Объявляет — FScopeLock Lock(&MeshDescriptionBulkDataMutex);
274 Если (ensure(MeshDescriptionBulkData))
276   Вызывает MeshDescriptionBulkData->RemoveMeshDescription()
277   Вызывает MeshDescriptionBulkData->Empty()
```

<a id="sym-1351383"></a>

## FSkeletalMeshSourceModel::GetMeshDescriptionBulkData

Source/Runtime/Engine/Private/SkeletalMeshSourceModel.cpp, строка 281 · function

```
const FMeshDescriptionBulkData * FSkeletalMeshSourceModel::GetMeshDescriptionBulkData() const
```

AST · строки 281–290

```
283 Объявляет — FScopeLock Lock(&MeshDescriptionBulkDataMutex);
284 Если (!ensure(MeshDescriptionBulkData))
286   Возвращает nullptr
289 Возвращает &MeshDescriptionBulkData->GetBulkData()
```

<a id="sym-1351384"></a>

## FSkeletalMeshSourceModel::GetOwner

Source/Runtime/Engine/Private/SkeletalMeshSourceModel.cpp, строка 293 · function

```
USkeletalMesh * FSkeletalMeshSourceModel::GetOwner() const
```

AST · строки 293–301

```
295 Если (!ensure(MeshDescriptionBulkData))
297   Возвращает nullptr
300 Возвращает Cast<USkeletalMesh>(MeshDescriptionBulkData->GetOuter())
```

<a id="sym-1351385"></a>

## FSkeletalMeshSourceModel::EnsureRawMeshBulkDataIsConvertedToNew

Source/Runtime/Engine/Private/SkeletalMeshSourceModel.cpp, строка 303 · function

```
void FSkeletalMeshSourceModel::EnsureRawMeshBulkDataIsConvertedToNew()
```

AST · строки 303–314

```
305 Если (!ensure(MeshDescriptionBulkData))
307   Завершает вызов без значения
310 Если (!MeshDescriptionBulkData->IsBulkDataValid() && RawMeshBulkData.IsValid())
312   Вызывает ConvertRawMeshToMeshDescriptionBulkData()
```

<a id="sym-1351386"></a>

## FSkeletalMeshSourceModel::LoadMeshDescriptionFromBulkData

Source/Runtime/Engine/Private/SkeletalMeshSourceModel.cpp, строка 317 · function

```
bool FSkeletalMeshSourceModel::LoadMeshDescriptionFromBulkData(FMeshDescription & OutMeshDescription) const
```

AST · строки 317–345

```
321 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSkeletalMeshSourceData::LoadMeshDescriptionFromBulkData)
324 Если (!ensure(MeshDescriptionBulkData != nullptr))
326   Возвращает false
329 Если (!MeshDescriptionBulkData->IsBulkDataValid() && RawMeshBulkData.IsValid())
331   Вызывает const_cast<FSkeletalMeshSourceModel*>(this)->ConvertRawMeshToMeshDescriptionBulkData()
334 Если (!MeshDescriptionBulkData->IsBulkDataValid())
336   Возвращает false
339 Вызывает MeshDescriptionBulkData->GetBulkData().LoadMeshDescription(OutMeshDescription)
342 Вызывает UpgradeMorphTargets(OutMeshDescription)
344 Возвращает true
```

<a id="sym-1351387"></a>

## FSkeletalMeshSourceModel::UpgradeMorphTargets

Source/Runtime/Engine/Private/SkeletalMeshSourceModel.cpp, строка 347 · function

```
void FSkeletalMeshSourceModel::UpgradeMorphTargets(FMeshDescription & InOutMeshDescription)
```

AST · строки 347–383

```
351 Объявляет — TArray<FName> AttributeNames;
352 Вызывает InOutMeshDescription.VertexAttributes().GetAttributeNames(AttributeNames)
354 Объявляет — TArray<FVector3f> SavedPointDelta;
355 Перебор — for (const FName AttributeName: AttributeNames)
357   Если (!FSkeletalMeshAttributes::IsMorphTargetAttribute(AttributeName))
359     Переходит к следующей итерации — continue;
362   Объявляет — TVertexAttributesConstRef<TArrayView<FVector3f>> OldMorphTarget = InOutMeshDescription.VertexAttributes().GetAttributesRef<TArrayView<FVector3f>>(AttributeName);
364   Если (!OldMorphTarget.IsValid())
366     Переходит к следующей итерации — continue;
370   Вызывает SavedPointDelta.SetNumUninitialized(InOutMeshDescription.Vertices().GetArraySize())
372   Перебор — for (FVertexID VertexID: InOutMeshDescription.Vertices().GetElementIDs())
374     Записывает в SavedPointDelta[VertexID.GetValue()] значение OldMorphTarget.Get(VertexID)[0]
377   Объявляет — TVertexAttributesRef<FVector3f> PointDelta = InOutMeshDescription.VertexAttributes().RegisterAttribute<FVector3f>(AttributeName, 1, FVector3f::ZeroVector, EMeshAttributeFlags::None);
378   Перебор — for (FVertexID VertexID: InOutMeshDescription.Vertices().GetElementIDs())
380     Вызывает PointDelta.Set(VertexID, SavedPointDelta[VertexID.GetValue()])
```

<a id="sym-1351388"></a>

## FSkeletalMeshSourceModel::ConvertRawMeshToMeshDescriptionBulkData

Source/Runtime/Engine/Private/SkeletalMeshSourceModel.cpp, строка 386 · function

```
void FSkeletalMeshSourceModel::ConvertRawMeshToMeshDescriptionBulkData()
```

AST · строки 386–421

```
388 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSkeletalMeshSourceData::ConvertRawMeshToMeshDescriptionBulkData)
390 Объявляет — FSkeletalMeshImportData ImportData;
391 Вызывает RawMeshBulkData->LoadRawMesh(ImportData)
395 Объявляет — const USkeletalMesh* SkeletalMesh = GetOwner();
396 Если (SkeletalMesh && SkeletalMesh->GetImportedModel() && SkeletalMesh->GetImportedModel()->LODModels.IsValidIndex(RawMeshBulkDataLODIndex))
398   Объявляет — const FSkeletalMeshLODModel& Model = SkeletalMesh->GetImportedModel()->LODModels[RawMeshBulkDataLODIndex];
399   Если (!Model.ImportedMeshInfos.IsEmpty() && ImportData.MeshInfos.IsEmpty())
401     Перебор — for (const FSkeletalMeshLODModel::FSkelMeshImportedMeshInfo& SourceInfo: Model.ImportedMeshInfos)
403       Объявляет — SkeletalMeshImportData::FMeshInfo& TargetInfo = ImportData.MeshInfos.AddDefaulted_GetRef();
404       Записывает в TargetInfo.Name значение SourceInfo.Name
405       Записывает в TargetInfo.StartImportedVertex значение SourceInfo.StartImportedVertex
406       Записывает в TargetInfo.NumVertices значение SourceInfo.NumVertices
411 Объявляет — FMeshDescription& MeshDescription = MeshDescriptionBulkData->CreateMeshDescription()->GetMeshDescription();
412 Вызывает ImportData.GetMeshDescription(SkeletalMesh, &SkeletalMesh->GetLODInfo(RawMeshBulkDataLODIndex)->BuildSettings, MeshDescription)
414 Вызывает UpdateCachedMeshStatistics(&MeshDescription)
416 Объявляет — constexpr bool bUseHashAsGuid = true;
417 Вызывает MeshDescriptionBulkData->CommitMeshDescription(bUseHashAsGuid)
420 Записывает в RawMeshBulkData значение nullptr
```

<a id="sym-1351389"></a>

## FSkeletalMeshSourceModel::UpdateCachedMeshStatistics

Source/Runtime/Engine/Private/SkeletalMeshSourceModel.cpp, строка 423 · function

```
void FSkeletalMeshSourceModel::UpdateCachedMeshStatistics(const FMeshDescription * InMeshDescription)
```

AST · строки 423–495

```
425 Если (InMeshDescription)
428   Записывает в TriangleCount значение InMeshDescription->Triangles().Num()
429   Записывает в VertexCount значение InMeshDescription->Vertices().Num()
430   Записывает в Bounds значение InMeshDescription->GetBounds()
432   Объявляет — FSkeletalMeshConstAttributes Attributes(*InMeshDescription);
433   Объявляет — constexpr bool bInUserDefinedOnly = true;
434   Записывает в CachedSkinWeightProfileNames значение Attributes.GetSkinWeightProfileNames(bInUserDefinedOnly)
435   Записывает в CachedMorphTargetNames значение Attributes.GetMorphTargetNames()
439   Операция — struct FContext { uint32 Parts[4] = {0}; bool bHasVertexColors = false; }
444   Объявляет — TArray<FContext> VertexColorContexts;
446   Объявляет — TVertexInstanceAttributesConstRef<FVector4f> ColorAttrib = Attributes.GetVertexInstanceColors();
447   Объявляет — const FVertexInstanceArray& VertexInstances = InMeshDescription->VertexInstances();
448   Вызывает ParallelForWithTaskContext(VertexColorContexts, VertexInstances.GetArraySize(), [&ColorAttrib, VertexInstances](FContext &InOutContext, int32 InIndex) { const FVertexInstanceID VertexInstanceID(InIndex); if (VertexInstances.IsValid(VertexInstanceID)) { const FVector4f VertexColor = ColorAttrib.Get(VertexInstanceID); if (!VertexColor.IsNearlyZero()) { InOutContext.bHasVertexColors = true; } // Build a pseudo-hash for the vertex colors, in a thread-safe manner by just adding up the float bits. This will be consistent // no matter how the vertex instances are partitioned across threads. InOutContext.Parts[0] += *reinterpret_cast<const uint32*>(&VertexColor.X) + static_cast<uint32>(InIndex); InOutContext.Parts[1] += *reinterpret_cast<const uint32*>(&VertexColor.Y) + static_cast<uint32>(InIndex); InOutContext.Parts[2] += *reinterpret_cast<const uint32*>(&VertexColor.Z) + static_cast<uint32>(InIndex); InOutContext.Parts[3] += *reinterpret_cast<const uint32*>(&VertexColor.W) + static_cast<uint32>(InIndex); } })
469   Объявляет — uint32 Parts[4] = {0};
470   Объявляет — bool bHasVertexColors = false;
471   Перебор — for (const FContext& Context: VertexColorContexts)
473     Если (Context.bHasVertexColors)
475       Записывает в bHasVertexColors значение true
477     Обновляет Parts[0] операцией += с Context.Parts[0]
478     Обновляет Parts[1] операцией += с Context.Parts[1]
479     Обновляет Parts[2] операцией += с Context.Parts[2]
480     Обновляет Parts[3] операцией += с Context.Parts[3]
483   Записывает в CachedHasVertexColors значение bHasVertexColors
484   Записывает в CachedVertexColorGuid значение FGuid(Parts[0], Parts[1], Parts[2], Parts[3])
486 Иначе
488   Записывает в TriangleCount значение VertexCount = 0
489   Записывает в Bounds значение FBoxSphereBounds{ForceInitToZero}
490   Вызывает CachedSkinWeightProfileNames.Reset()
491   Вызывает CachedMorphTargetNames.Reset()
492   Вызывает CachedHasVertexColors.Reset()
493   Записывает в CachedVertexColorGuid значение {}
```

<a id="sym-1351390"></a>

## FSkeletalMeshSourceModel::UpdateCachedMeshStatistics::__anon784b4c7c0102

Source/Runtime/Engine/Private/SkeletalMeshSourceModel.cpp, строка 449 · function

```
FSkeletalMeshSourceModel::UpdateCachedMeshStatistics::__anon784b4c7c0102(FContext &InOutContext, int32 InIndex)
```

Лямбда AST · строки 449–467

```
448 Захват лямбды — [&ColorAttrib, VertexInstances]
450 Объявляет — const FVertexInstanceID VertexInstanceID(InIndex);
451 Если (VertexInstances.IsValid(VertexInstanceID))
453   Объявляет — const FVector4f VertexColor = ColorAttrib.Get(VertexInstanceID);
455   Если (!VertexColor.IsNearlyZero())
457     Записывает в InOutContext.bHasVertexColors значение true
462   Обновляет InOutContext.Parts[0] операцией += с *reinterpret_cast<const uint32*>(&VertexColor.X) + static_cast<uint32>(InIndex)
463   Обновляет InOutContext.Parts[1] операцией += с *reinterpret_cast<const uint32*>(&VertexColor.Y) + static_cast<uint32>(InIndex)
464   Обновляет InOutContext.Parts[2] операцией += с *reinterpret_cast<const uint32*>(&VertexColor.Z) + static_cast<uint32>(InIndex)
465   Обновляет InOutContext.Parts[3] операцией += с *reinterpret_cast<const uint32*>(&VertexColor.W) + static_cast<uint32>(InIndex)
```

<a id="sym-1351391"></a>

## FSkeletalMeshSourceModel::UpdateCachedMeshStatisticsFromBulkIfNeeded

Source/Runtime/Engine/Private/SkeletalMeshSourceModel.cpp, строка 497 · function

```
void FSkeletalMeshSourceModel::UpdateCachedMeshStatisticsFromBulkIfNeeded()
```

AST · строки 497–534

```
499 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSkeletalMeshSourceData::UpdateCachedMeshStatisticsFromBulkIfNeeded)
501 Объявляет — FScopeLock Lock(&MeshDescriptionBulkDataMutex);
503 Если (!ensure(MeshDescriptionBulkData))
505   Завершает вызов без значения
508 Если (MeshDescriptionBulkData->HasCachedMeshDescription())
510   Вызывает UpdateCachedMeshStatistics(&MeshDescriptionBulkData->GetMeshDescription()->GetMeshDescription())
513 Если (!MeshDescriptionBulkData->IsBulkDataValid())
515   Если (RawMeshBulkData.IsValid())
518     Вызывает ConvertRawMeshToMeshDescriptionBulkData()
520   Иначе
522     Вызывает UpdateCachedMeshStatistics(nullptr)
525 Иначе
529   Объявляет — FMeshDescription MeshDescription;
530   Вызывает MeshDescriptionBulkData->GetBulkData().LoadMeshDescription(MeshDescription)
532   Вызывает UpdateCachedMeshStatistics(&MeshDescription)
```

<a id="sym-1351392"></a>

## FSkeletalMeshSourceModel::UpdateBonesDataIfNeeded

Source/Runtime/Engine/Private/SkeletalMeshSourceModel.cpp, строка 536 · function

```
void FSkeletalMeshSourceModel::UpdateBonesDataIfNeeded(FMeshDescription & InOutMeshDescription) const
```

AST · строки 536–574

```
538 Объявляет — FSkeletalMeshAttributes MeshAttributes(InOutMeshDescription);
539 Если (!MeshAttributes.HasBones())
541   Вызывает MeshAttributes.Register(true)
544 Объявляет — const USkeletalMesh* SkeletalMesh = GetOwner();
545 Если (!SkeletalMesh)
547   Завершает вызов без значения
550 Объявляет — const int32 NumMeshDescBones = MeshAttributes.GetNumBones();
551 Объявляет — const FReferenceSkeleton RefSkeleton = SkeletalMesh->GetRefSkeleton();
552 Объявляет — const int32 NumRefBones = SkeletalMesh->GetRefSkeleton().GetRawBoneNum();
553 Если (NumMeshDescBones != NumRefBones && NumRefBones > 0)
555   Вызывает MeshAttributes.Bones().Reset(NumRefBones)
557   Объявляет — FSkeletalMeshAttributes::FBoneNameAttributesRef BoneNames = MeshAttributes.GetBoneNames();
558   Объявляет — FSkeletalMeshAttributes::FBoneParentIndexAttributesRef BoneParentIndices = MeshAttributes.GetBoneParentIndices();
559   Объявляет — FSkeletalMeshAttributes::FBonePoseAttributesRef BonePoses = MeshAttributes.GetBonePoses();
562   Цикл — for (int Index = 0; Index < NumRefBones; ++Index)
564     Объявляет — const FMeshBoneInfo& BoneInfo = RefSkeleton.GetRawRefBoneInfo()[Index];
565     Объявляет — const FTransform& BoneTransform = RefSkeleton.GetRawRefBonePose()[Index];
567     Объявляет — const FBoneID BoneID = MeshAttributes.CreateBone();
569     Вызывает BoneNames.Set(BoneID, BoneInfo.Name)
570     Вызывает BoneParentIndices.Set(BoneID, BoneInfo.ParentIndex)
571     Вызывает BonePoses.Set(BoneID, BoneTransform)
```

<a id="sym-1351393"></a>

## FSkeletalMeshDynamicDataPool::GetPoolBudget

Source/Runtime/Engine/Private/SkeletalMeshUpdater.cpp, строка 28 · function

```
int64 FSkeletalMeshDynamicDataPool::GetPoolBudget()
```

Возвращает результат FMath::Max с аргументами 0, GSkeletalMeshDynamicDataPoolBudget * 1024. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает FMath::Max(0, GSkeletalMeshDynamicDataPoolBudget * 1024)
```

<a id="sym-1351394"></a>

## FSkeletalMeshDynamicDataPool::GetBucketIndex

Source/Runtime/Engine/Private/SkeletalMeshUpdater.cpp, строка 35 · function

```
int32 FSkeletalMeshDynamicDataPool::GetBucketIndex(int32 NumTransforms) const
```

AST · строки 35–55

```
37 Операция — static_assert(NumPoolBuckets == 5);
38 Если (NumTransforms <= 64)
40   Возвращает 4
42 Иначе
42   Если (NumTransforms <= 128)
44     Возвращает 3
46   Иначе
46     Если (NumTransforms <= 256)
48       Возвращает 2
50     Иначе
50       Если (NumTransforms <= 512)
52         Возвращает 1
54 Возвращает 0
```

<a id="sym-1351395"></a>

## FSkeletalMeshDynamicDataPool::AddStatsMemory

Source/Runtime/Engine/Private/SkeletalMeshUpdater.cpp, строка 66 · function

```
void FSkeletalMeshDynamicDataPool::AddStatsMemory(int32 BucketIndex,int32 Size)
```

AST · строки 66–93

```
68 Если (!UE_TRACE_CHANNELEXPR_IS_ENABLED(CountersChannel))
70   Завершает вызов без значения
73 Вызывает TRACE_COUNTER_ADD(SkeletalMesh_DynamicDataPool_Size, Size)
75 Выбор ветви — switch (BucketIndex)
77   Ветка 0
78     Вызывает TRACE_COUNTER_ADD(SkeletalMesh_DynamicDataPool_Bucket0, Size)
79     Выходит из ближайшего цикла или switch — break;
80   Ветка 1
81     Вызывает TRACE_COUNTER_ADD(SkeletalMesh_DynamicDataPool_Bucket1, Size)
82     Выходит из ближайшего цикла или switch — break;
83   Ветка 2
84     Вызывает TRACE_COUNTER_ADD(SkeletalMesh_DynamicDataPool_Bucket2, Size)
85     Выходит из ближайшего цикла или switch — break;
86   Ветка 3
87     Вызывает TRACE_COUNTER_ADD(SkeletalMesh_DynamicDataPool_Bucket3, Size)
88     Выходит из ближайшего цикла или switch — break;
89   Ветка 4
90     Вызывает TRACE_COUNTER_ADD(SkeletalMesh_DynamicDataPool_Bucket4, Size)
91     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1351396"></a>

## FSkeletalMeshUpdatePacket::Init

Source/Runtime/Engine/Private/SkeletalMeshUpdater.cpp, строка 99 · function

```
void FSkeletalMeshUpdatePacket::Init(FSceneInterface * InScene,FGPUSkinCache * InGPUSkinCache,ERHIPipeline InGPUSkinCachePipeline,const FInitializer & Initializer)
```

AST · строки 99–110

```
101 Записывает в GPUSkinCache значение InGPUSkinCache
102 Записывает в GPUSkinCachePipeline значение InGPUSkinCachePipeline
103 Записывает в Scene значение InScene
105 Ветка препроцессора — #if RHI_RAYTRACING
106   Записывает в bSkinCacheForRayTracingSupported значение GPUSkinCache && FGPUSkinCache::IsGPUSkinCacheRayTracingSupported(GPUSkinCache->GetFeatureLevel())
109 Вызывает Init(Initializer)
```

<a id="sym-1351397"></a>

## FSkeletalMeshUpdatePacket::Finalize

Source/Runtime/Engine/Private/SkeletalMeshUpdater.cpp, строка 112 · function

```
void FSkeletalMeshUpdatePacket::Finalize()
```

AST · строки 112–120

```
114 Ветка препроцессора — #if RHI_RAYTRACING
115   Если (bInvalidatePathTracedOutput)
117     Вызывает Scene->InvalidatePathTracedOutput()
```

<a id="sym-1351398"></a>

## FSkeletalMeshUpdateChannel::FBackend::GetGlobalList

Source/Runtime/Engine/Private/SkeletalMeshUpdater.cpp, строка 124 · function

```
FSkeletalMeshUpdateChannel::FBackend::FGlobalList & FSkeletalMeshUpdateChannel::FBackend::GetGlobalList()
```

Границы Ctags · строки 124–128

```
126 Объявляет — static FGlobalList GlobalList;
127 Возвращает GlobalList
```

<a id="sym-1351399"></a>

## FSkeletalMeshUpdateChannel::FBackend::FBackend

Source/Runtime/Engine/Private/SkeletalMeshUpdater.cpp, строка 130 · function

```
FSkeletalMeshUpdateChannel::FBackend::FBackend()
```

Границы Ctags · строки 130–135

```
132 Объявляет — FGlobalList& GlobalList = GetGlobalList();
133 Вызывает GlobalList.List.AddTail(this)
134 Записывает в GlobalListIndex значение GlobalList.Num++
```

<a id="sym-1351400"></a>

## FSkeletalMeshUpdateChannel::FBackend::~FBackend

Source/Runtime/Engine/Private/SkeletalMeshUpdater.cpp, строка 137 · function

```
FSkeletalMeshUpdateChannel::FBackend::~FBackend()
```

Границы Ctags · строки 137–145

```
139 Перебор — for (FSkeletalMeshUpdateChannel* Channel : Channels)
141   Записывает в Channel->Backend значение nullptr
143 Вызывает Channels.Empty()
144 Вызывает Reset()
```

<a id="sym-1351401"></a>

## FSkeletalMeshUpdateChannel::FIndexAllocator::Allocate

Source/Runtime/Engine/Private/SkeletalMeshUpdater.cpp, строка 149 · function

```
int32 FSkeletalMeshUpdateChannel::FIndexAllocator::Allocate()
```

Границы Ctags · строки 149–157

```
151 Объявляет — UE::TScopeLock Lock(Mutex);
152 Если (!FreeList.IsEmpty())
154   Возвращает FreeList.Pop(EAllowShrinking::No)
156 Возвращает Max++
```

<a id="sym-1351402"></a>

## FSkeletalMeshUpdateChannel::FIndexAllocator::Free

Source/Runtime/Engine/Private/SkeletalMeshUpdater.cpp, строка 159 · function

```
void FSkeletalMeshUpdateChannel::FIndexAllocator::Free(int32 Index)
```

Границы Ctags · строки 159–163

```
161 Объявляет — UE::TScopeLock Lock(Mutex);
162 Вызывает FreeList.Push(Index)
```

<a id="sym-1351403"></a>

## FSkeletalMeshUpdateChannel::GetChannels

Source/Runtime/Engine/Private/SkeletalMeshUpdater.cpp, строка 167 · function

```
TArray<FSkeletalMeshUpdateChannel> FSkeletalMeshUpdateChannel::GetChannels()
```

AST · строки 167–184

```
169 Объявляет — FBackend::FGlobalList& GlobalList = FBackend::GetGlobalList();
171 Объявляет — TArray<FSkeletalMeshUpdateChannel> Channels;
172 Вызывает Channels.Reserve(GlobalList.Num)
174 Объявляет — int32 ChannelIndex = 0;
175 Перебор — for (FBackend& Backend : GlobalList.List)
178   Вызывает check(ChannelIndex++ == Backend.GlobalListIndex)
180   Вызывает Channels.Emplace(&Backend)
183 Возвращает Channels
```

<a id="sym-1351404"></a>

## FSkeletalMeshUpdateChannel::FSkeletalMeshUpdateChannel

Source/Runtime/Engine/Private/SkeletalMeshUpdater.cpp, строка 186 · function

```
FSkeletalMeshUpdateChannel::FSkeletalMeshUpdateChannel(FBackend * InBackend)
```

AST · строки 186–192

```
187 Инициализирует — : OpQueue(new FOpQueue) , Backend(InBackend)
190 Вызывает check(Backend)
191 Вызывает Backend->Channels.Emplace(this)
```

<a id="sym-1351405"></a>

## FSkeletalMeshUpdateChannel::~FSkeletalMeshUpdateChannel

Source/Runtime/Engine/Private/SkeletalMeshUpdater.cpp, строка 194 · function

```
FSkeletalMeshUpdateChannel::~FSkeletalMeshUpdateChannel()
```

AST · строки 194–207

```
197 Если (Backend)
199   Вызывает Backend->Channels.Remove(this)
202 Вызывает check(!OpQueue)
203 Вызывает check(OpStream.Ops.IsEmpty())
205 Объявляет — const int32 NumAllocatedHandles = IndexAllocator.NumAllocated();
206 Вызывает checkf(NumAllocatedHandles == 0, TEXT("FSkeletalMeshUpdateChannel is destructing but still has %d valid handles!"), NumAllocatedHandles)
```

<a id="sym-1351406"></a>

## FSkeletalMeshUpdateChannel::Create

Source/Runtime/Engine/Private/SkeletalMeshUpdater.cpp, строка 209 · function

```
FSkeletalMeshUpdateHandle FSkeletalMeshUpdateChannel::Create(FSkeletalMeshObject * MeshObject)
```

AST с фрагментами · строки 209–231

```
211 Объявляет — SKELETAL_MESH_UPDATER_CHECK_THREAD_ACCESS FSkeletalMeshUpdateHandle Handle;
214 Записывает в Handle.Index значение IndexAllocator.Allocate()
215 Записывает в Handle.Channel значение this
217 Объявляет — FOp Op;
218 Записывает в Op.HandleIndex значение Handle.Index
219 Записывает в Op.Type значение FOp::EType::Add
220 Записывает в Op.Data_Add.MeshObject значение MeshObject
224 Объявляет — FReadScopeLock ReadLock(OpQueueLock);
225 Вызывает check(OpQueue)
226 Вызывает OpQueue->Queue.Enqueue(Op)
227 Вызывает OpQueue->NumAdds.fetch_add(1, std::memory_order_relaxed)
228 Вызывает OpQueue->Num.fetch_add(1, std::memory_order_relaxed)
230 Возвращает Handle
```

<a id="sym-1351407"></a>

## FSkeletalMeshUpdateChannel::Release

Source/Runtime/Engine/Private/SkeletalMeshUpdater.cpp, строка 233 · function

```
void FSkeletalMeshUpdateChannel::Release(FSkeletalMeshUpdateHandle && Handle)
```

AST · строки 233–255

```
235 Объявляет — SKELETAL_MESH_UPDATER_CHECK_THREAD_ACCESS check(Handle.Channel == this);
238 Объявляет — FOp Op;
239 Записывает в Op.HandleIndex значение Handle.Index
240 Записывает в Op.Type значение FOp::EType::Remove
244 Объявляет — FReadScopeLock ReadLock(OpQueueLock);
245 Вызывает check(OpQueue)
246 Вызывает OpQueue->Queue.Enqueue(Op)
247 Вызывает OpQueue->NumRemoves.fetch_add(1, std::memory_order_relaxed)
248 Вызывает OpQueue->Num.fetch_add(1, std::memory_order_relaxed)
251 Вызывает IndexAllocator.Free(Handle.Index)
254 Записывает в Handle.Channel значение nullptr
```

<a id="sym-1351408"></a>

## FSkeletalMeshUpdateChannel::Update

Source/Runtime/Engine/Private/SkeletalMeshUpdater.cpp, строка 257 · function

```
void FSkeletalMeshUpdateChannel::Update(const FSkeletalMeshUpdateHandle & Handle,FSkeletalMeshDynamicData * MeshDynamicData)
```

AST · строки 257–274

```
259 Объявляет — SKELETAL_MESH_UPDATER_CHECK_THREAD_ACCESS check(MeshDynamicData);
261 Вызывает check(Handle.Channel == this)
263 Объявляет — FOp Op;
264 Записывает в Op.HandleIndex значение Handle.Index
265 Записывает в Op.Type значение FOp::EType::Update
266 Записывает в Op.Data_Update.MeshDynamicData значение MeshDynamicData
269 Объявляет — FReadScopeLock ReadLock(OpQueueLock);
270 Вызывает check(OpQueue)
271 Вызывает OpQueue->Queue.Enqueue(Op)
272 Вызывает OpQueue->NumUpdates.fetch_add(1, std::memory_order_relaxed)
273 Вызывает OpQueue->Num.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-1351409"></a>

## FSkeletalMeshUpdateChannel::Shutdown

Source/Runtime/Engine/Private/SkeletalMeshUpdater.cpp, строка 276 · function

```
void FSkeletalMeshUpdateChannel::Shutdown()
```

AST · строки 276–281

```
279 Объявляет — FWriteScopeLock WriteLock(OpQueueLock);
280 Записывает в OpQueue значение nullptr
```

<a id="sym-1351410"></a>

## FSkeletalMeshUpdateChannel::PopFromQueue

Source/Runtime/Engine/Private/SkeletalMeshUpdater.cpp, строка 283 · function

```
TUniquePtr<FSkeletalMeshUpdateChannel::FOpQueue> FSkeletalMeshUpdateChannel::PopFromQueue()
```

AST с фрагментами · строки 283–299

```
285 Объявляет — SKELETAL_MESH_UPDATER_CHECK_THREAD_ACCESS // Exclusive lock: waits for all producers to finish enqueuing before swapping the queue. // Without this, a producer could be mid-Enqueue on the old queue when it's passed to // the render thread for Close(), losing the op. FWriteScopeLock WriteLock(OpQueueLock);
291 Если (!OpQueue || OpQueue->Num.load(std::memory_order_relaxed) == 0)
293   Возвращает {}
296 Объявляет — TUniquePtr<FOpQueue> Data(MoveTemp(OpQueue));
297 Записывает в OpQueue значение MakeUnique<FOpQueue>()
298 Возвращает Data
```

<a id="sym-1351411"></a>

## FSkeletalMeshUpdateChannel::PushToStream

Source/Runtime/Engine/Private/SkeletalMeshUpdater.cpp, строка 301 · function

```
void FSkeletalMeshUpdateChannel::PushToStream(TUniquePtr<FSkeletalMeshUpdateChannel::FOpQueue> && InOps)
```

AST · строки 301–315

```
303 Вызывает check(IsInRenderingThread())
305 Обновляет OpStream.NumAdds операцией += с InOps->NumAdds.load(std::memory_order_relaxed)
306 Обновляет OpStream.NumRemoves операцией += с InOps->NumRemoves.load(std::memory_order_relaxed)
307 Обновляет OpStream.NumUpdates операцией += с InOps->NumUpdates.load(std::memory_order_relaxed)
308 Обновляет OpStream.Num операцией += с InOps->Num.load(std::memory_order_relaxed)
309 Вызывает OpStream.Ops.Reserve(OpStream.Num)
311 Вызывает InOps->Queue.Close([&] (const FOp& Op) { OpStream.Ops.Emplace(Op); })
```

<a id="sym-1351412"></a>

## FSkeletalMeshUpdateChannel::PushToStream::__anon11b5d52f0102

Source/Runtime/Engine/Private/SkeletalMeshUpdater.cpp, строка 312 · function

```
FSkeletalMeshUpdateChannel::PushToStream::__anon11b5d52f0102(const FOp& Op)
```

Лямбда AST · строки 312–314

```
311 Захват лямбды — [&]
313 Вызывает OpStream.Ops.Emplace(Op)
```

<a id="sym-1351413"></a>

## FSkeletalMeshUpdater::FSkeletalMeshUpdater

Source/Runtime/Engine/Private/SkeletalMeshUpdater.cpp, строка 319 · function

```
FSkeletalMeshUpdater::FSkeletalMeshUpdater(FSceneInterface * InScene,FGPUSkinCache * InGPUSkinCache)
```

AST · строки 319–355

```
320 Инициализирует — : Scene(InScene) , GPUSkinCache(InGPUSkinCache) , Channels(FSkeletalMeshUpdateChannel::GetChannels())
324 Ветка препроцессора — #if !WITH_STATE_STREAM
325   Записывает в DelegateHandle значение UE::RenderCommandPipe::GetStopRecordingDelegate().AddLambda([this] (const FRenderCommandPipeBitArray&) { if (bInAsyncPushCommandsRegion) { return; } TArray<TPair<FSkeletalMeshUpdateChannel*, TUniquePtr<FSkeletalMeshUpdateChannel::FOpQueue>>, FConcurrentLinearArrayAllocator> ChannelsToPush; ChannelsToPush.Reserve(Channels.Num()); for (FSkeletalMeshUpdateChannel& Channel : Channels) { if (TUniquePtr<FSkeletalMeshUpdateChannel::FOpQueue> Ops{ Channel.PopFromQueue() }; Ops.IsValid()) { ChannelsToPush.Emplace(&Channel, MoveTemp(Ops)); } } if (!Channels.IsEmpty()) { ENQUEUE_RENDER_COMMAND(FSkeletalMeshUpdater_PopFromQueues)([this, ChannelsToPush = MoveTemp(ChannelsToPush)](FRHICommandList& RHICmdList) mutable { for (auto& KeyValue : ChannelsToPush) { KeyValue.Key->PushToStream(MoveTemp(KeyValue.Value)); } }); } })
```

<a id="sym-1351414"></a>

## FSkeletalMeshUpdater::FSkeletalMeshUpdater::__anon11b5d52f0202

Source/Runtime/Engine/Private/SkeletalMeshUpdater.cpp, строка 326 · function

```
FSkeletalMeshUpdater::FSkeletalMeshUpdater::__anon11b5d52f0202(const FRenderCommandPipeBitArray&)
```

Лямбда AST · строки 326–353

```
325 Захват лямбды — [this]
327 Если (bInAsyncPushCommandsRegion)
329   Завершает вызов без значения
332 Объявляет — TArray<TPair<FSkeletalMeshUpdateChannel*, TUniquePtr<FSkeletalMeshUpdateChannel::FOpQueue>>, FConcurrentLinearArrayAllocator> ChannelsToPush;
333 Вызывает ChannelsToPush.Reserve(Channels.Num())
335 Перебор — for (FSkeletalMeshUpdateChannel& Channel : Channels)
337   Если (TUniquePtr<FSkeletalMeshUpdateChannel::FOpQueue> Ops{ Channel.PopFromQueue() }; Ops.IsValid())
339     Вызывает ChannelsToPush.Emplace(&Channel, MoveTemp(Ops))
343 Если (!Channels.IsEmpty())
345   Вызывает ENQUEUE_RENDER_COMMAND(FSkeletalMeshUpdater_PopFromQueues)([this, ChannelsToPush = MoveTemp(ChannelsToPush)](FRHICommandList& RHICmdList) mutable { for (auto& KeyValue : ChannelsToPush) { KeyValue.Key->PushToStream(MoveTemp(KeyValue.Value)); } })
```

<a id="sym-1351415"></a>

## FSkeletalMeshUpdater::FSkeletalMeshUpdater::__anon11b5d52f0202::__anon11b5d52f0302

Source/Runtime/Engine/Private/SkeletalMeshUpdater.cpp, строка 346 · function

```
FSkeletalMeshUpdater::FSkeletalMeshUpdater::__anon11b5d52f0202::__anon11b5d52f0302(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 346–351

```
345 Захват лямбды — [this, ChannelsToPush = MoveTemp(ChannelsToPush)]
347 Перебор — for (auto& KeyValue : ChannelsToPush)
349   Вызывает KeyValue.Key->PushToStream(MoveTemp(KeyValue.Value))
```

<a id="sym-1351416"></a>

## FSkeletalMeshUpdater::Shutdown

Source/Runtime/Engine/Private/SkeletalMeshUpdater.cpp, строка 357 · function

```
void FSkeletalMeshUpdater::Shutdown()
```

AST · строки 357–365

```
359 Вызывает UE::RenderCommandPipe::GetStopRecordingDelegate().Remove(DelegateHandle)
361 Перебор — for (FSkeletalMeshUpdateChannel& Channel : Channels)
363   Вызывает Channel.Shutdown()
```

<a id="sym-1351417"></a>

## FSkeletalMeshUpdater::PushChangesToStream

Source/Runtime/Engine/Private/SkeletalMeshUpdater.cpp, строка 367 · function

```
void FSkeletalMeshUpdater::PushChangesToStream()
```

AST · строки 367–384

```
369 Объявляет — TArray<TPair<FSkeletalMeshUpdateChannel*, TUniquePtr<FSkeletalMeshUpdateChannel::FOpQueue>>, FConcurrentLinearArrayAllocator> ChannelsToPush;
370 Вызывает ChannelsToPush.Reserve(Channels.Num())
372 Перебор — for (FSkeletalMeshUpdateChannel& Channel : Channels)
374   Если (TUniquePtr<FSkeletalMeshUpdateChannel::FOpQueue> Ops{ Channel.PopFromQueue() }; Ops.IsValid())
376     Вызывает ChannelsToPush.Emplace(&Channel, MoveTemp(Ops))
380 Перебор — for (auto& KeyValue : ChannelsToPush)
382   Вызывает KeyValue.Key->PushToStream(MoveTemp(KeyValue.Value))
```

<a id="sym-1351418"></a>

## FSkeletalMeshUpdater::AddPushCommandsTask

Source/Runtime/Engine/Private/SkeletalMeshUpdater.cpp, строка 386 · function

```
UE::Tasks::FTask FSkeletalMeshUpdater::AddPushCommandsTask(const UE::Tasks::FTask & PrerequisiteTask)
```

AST · строки 386–420

```
388 Вызывает check(bInAsyncPushCommandsRegion)
390 Операция — using FChannelsToPush = TArray<TPair<FSkeletalMeshUpdateChannel*, TUniquePtr<FSkeletalMeshUpdateChannel::FOpQueue>>, FConcurrentLinearArrayAllocator>;
392 Объявляет — FChannelsToPush* ChannelsToPush = new FChannelsToPush();
394 Записывает в PushCommandsTask значение UE::Tasks::Launch(UE_SOURCE_LOCATION, [this, ChannelsToPush] { FTaskTagScope TagScope(ETaskTag::EParallelGameThread); ChannelsToPush->Reserve(Channels.Num()); for (FSkeletalMeshUpdateChannel& Channel : Channels) { if (TUniquePtr<FSkeletalMeshUpdateChannel::FOpQueue> Ops{ Channel.PopFromQueue() }; Ops.IsValid()) { ChannelsToPush->Emplace(&Channel, MoveTemp(Ops)); } } }, MakeArrayView({ PushCommandsTask, PrerequisiteTask }), UE::Tasks::ETaskPriority::Default, UE::Tasks::EExtendedTaskPriority::Inline)
409 Вызывает ENQUEUE_RENDER_COMMAND(FSkeletalMeshUpdater_PopFromQueues)([this, ChannelsToPush, ChannelsToPushTask = PushCommandsTask](FRHICommandList& RHICmdList) mutable { ChannelsToPushTask.Wait(); for (auto& KeyValue : *ChannelsToPush) { KeyValue.Key->PushToStream(MoveTemp(KeyValue.Value)); } delete ChannelsToPush; })
419 Возвращает PushCommandsTask
```

<a id="sym-1351419"></a>

## FSkeletalMeshUpdater::AddPushCommandsTask::__anon11b5d52f0402

Source/Runtime/Engine/Private/SkeletalMeshUpdater.cpp, строка 395 · function

```
FSkeletalMeshUpdater::AddPushCommandsTask::__anon11b5d52f0402
```

Лямбда AST · строки 395–407

```
394 Захват лямбды — [this, ChannelsToPush]
396 Объявляет — FTaskTagScope TagScope(ETaskTag::EParallelGameThread);
397 Вызывает ChannelsToPush->Reserve(Channels.Num())
399 Перебор — for (FSkeletalMeshUpdateChannel& Channel : Channels)
401   Если (TUniquePtr<FSkeletalMeshUpdateChannel::FOpQueue> Ops{ Channel.PopFromQueue() }; Ops.IsValid())
403     Вызывает ChannelsToPush->Emplace(&Channel, MoveTemp(Ops))
```

<a id="sym-1351420"></a>

## FSkeletalMeshUpdater::AddPushCommandsTask::__anon11b5d52f0502

Source/Runtime/Engine/Private/SkeletalMeshUpdater.cpp, строка 410 · function

```
FSkeletalMeshUpdater::AddPushCommandsTask::__anon11b5d52f0502(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 410–417

```
409 Захват лямбды — [this, ChannelsToPush, ChannelsToPushTask = PushCommandsTask]
411 Вызывает ChannelsToPushTask.Wait()
412 Перебор — for (auto& KeyValue : *ChannelsToPush)
414   Вызывает KeyValue.Key->PushToStream(MoveTemp(KeyValue.Value))
416 Операция — delete ChannelsToPush
```

<a id="sym-1351421"></a>

## RDG_REGISTER_BLACKBOARD_STRUCT

Source/Runtime/Engine/Private/SkeletalMeshUpdater.cpp, строка 422 · prototype

```
RDG_REGISTER_BLACKBOARD_STRUCT(FSkeletalMeshUpdater::FTaskData)
```

[Одноимённые определения макроса](macros.md#macro-1714)

<a id="sym-1351422"></a>

## FSkeletalMeshUpdater::FTaskData::FTaskData

Source/Runtime/Engine/Private/SkeletalMeshUpdater.cpp, строка 426 · function

```
FSkeletalMeshUpdater::FTaskData::FTaskData(FRDGBuilder & GraphBuilder,ERHIPipeline InGPUSkinCachePipeline)
```

AST · строки 426–446

```
427 Инициализирует — : GPUSkinCachePipeline(InGPUSkinCachePipeline) , bAsyncCommandList(GraphBuilder.IsParallelSetupEnabled())
430 Записывает в Tasks.Filter значение TaskEvents.Filter
431 Записывает в Tasks.Inline значение TaskEvents.Inline
432 Записывает в Tasks.MeshDeformer значение TaskEvents.MeshDeformer
433 Записывает в Tasks.SkinCache значение TaskEvents.SkinCache
435 Если (bAsyncCommandList)
437   Записывает в RHICmdList значение new FRHICommandList
439   Объявляет — FRHICommandListScopedPipeline ScopedPipeline(GraphBuilder.RHICmdList, GPUSkinCachePipeline);
440   Вызывает GraphBuilder.RHICmdList.QueueAsyncCommandListSubmit(RHICmdList)
442 Иначе
444   Записывает в RHICmdList значение &GraphBuilder.RHICmdList
```

<a id="sym-1351423"></a>

## FSkeletalMeshUpdater::FTaskData::Begin

Source/Runtime/Engine/Private/SkeletalMeshUpdater.cpp, строка 448 · function

```
void FSkeletalMeshUpdater::FTaskData::Begin(int32 NumChannels)
```

AST · строки 448–458

```
450 Вызывает Packets.Reserve(NumChannels)
452 Если (bAsyncCommandList)
454   Вызывает RHICmdList->SwitchPipeline(ERHIPipeline::Graphics)
457 Вызывает RHICmdListScopedFence.Emplace(*RHICmdList)
```

<a id="sym-1351424"></a>

## FSkeletalMeshUpdater::FTaskData::End

Source/Runtime/Engine/Private/SkeletalMeshUpdater.cpp, строка 460 · function

```
void FSkeletalMeshUpdater::FTaskData::End()
```

AST · строки 460–475

```
462 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Cleanup)
463 Вызывает RHICmdListScopedFence.Reset()
465 Если (bAsyncCommandList)
467   Вызывает RHICmdList->FinishRecording()
470 Перебор — for (auto& UpdatePacket : Packets)
472   Вызывает UpdatePacket->TrimPool()
474 Вызывает Packets.Empty()
```

<a id="sym-1351425"></a>

## FSkeletalMeshUpdater::FTaskData::ProcessForeground

Source/Runtime/Engine/Private/SkeletalMeshUpdater.cpp, строка 477 · function

```
void FSkeletalMeshUpdater::FTaskData::ProcessForeground()
```

AST · строки 477–507

```
479 Вызывает TaskEvents.Filter.Trigger()
482 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Inline)
483 Перебор — for (auto& UpdatePacket : Packets)
485   Вызывает UpdatePacket->ProcessStage_Inline(*RHICmdList, TaskEvents.Inline)
487 Вызывает TaskEvents.Inline.Trigger()
491 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshDeformer)
492 Перебор — for (auto& UpdatePacket : Packets)
494   Вызывает UpdatePacket->ProcessStage_MeshDeformer(*RHICmdList, TaskEvents.MeshDeformer)
496 Вызывает TaskEvents.MeshDeformer.Trigger()
500 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GPUSkinCache)
501 Перебор — for (auto& UpdatePacket : Packets)
503   Вызывает UpdatePacket->ProcessStage_SkinCache(*RHICmdList, TaskEvents.SkinCache)
505 Вызывает TaskEvents.SkinCache.Trigger()
```

<a id="sym-1351426"></a>

## FSkeletalMeshUpdater::FTaskData::ProcessUpload

Source/Runtime/Engine/Private/SkeletalMeshUpdater.cpp, строка 509 · function

```
void FSkeletalMeshUpdater::FTaskData::ProcessUpload()
```

AST · строки 509–517

```
511 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSkeletalMeshUpdater::ProcessUpload)
513 Перебор — for (auto& UpdatePacket : Packets)
515   Вызывает UpdatePacket->ProcessStage_Upload(*RHICmdList)
```

<a id="sym-1351427"></a>

## FSkeletalMeshUpdater::Submit

Source/Runtime/Engine/Private/SkeletalMeshUpdater.cpp, строка 535 · function

```
const FSkeletalMeshUpdater::FSubmitData & FSkeletalMeshUpdater::Submit(FRDGBuilder & GraphBuilder,ERHIPipeline GPUSkinCachePipeline)
```

Границы Ctags · строки 535–587

```
537 Объявляет — bool bAllOpsEmpty = true;
539 Перебор — for (FSkeletalMeshUpdateChannel& Channel : Channels)
541   Если (Channel.OpStream.Num > 0)
543     Записывает в bAllOpsEmpty значение false
544     Выходит из ближайшего цикла или switch — break;
548 Если (bAllOpsEmpty)
550   Возвращает FSubmitData::EmptyData
553 Вызывает checkf(!bSubmitting, TEXT("Submit was called twice on the same RDG builder. This is not allowed."))
554 Записывает в bSubmitting значение true
556 Объявляет — FTaskData& TaskData = GraphBuilder.Blackboard.Create<FTaskData>(GraphBuilder, GPUSkinCachePipeline);
558 Объявляет — UE::Tasks::FTask ForegroundTask = GraphBuilder.AddSetupTask([this, &TaskData] { TaskData.Begin(Channels.Num()); for (FSkeletalMeshUpdateChannel& Channel : Channels) { TUniquePtr<FSkeletalMeshUpdatePacket> Packet = Channel.CreatePacket(); Packet->Init(Scene, GPUSkinCache, TaskData.GPUSkinCachePipeline, Channel.GetPacketInitializer()); Channel.Replay(*TaskData.RHICmdList, *Packet, TaskData.UpdateEvents); Packet->Finalize(); TaskData.Packets.Emplace(MoveTemp(Packet)); } TaskData.ProcessForeground(); }, UE::Tasks::ETaskPriority::High);
577 Вызывает GraphBuilder.AddSetupTask([this, &TaskData] { TaskData.ProcessUpload(); TaskData.End(); bSubmitting = false; }, ForegroundTask, UE::Tasks::ETaskPriority::BackgroundHigh)
586 Возвращает TaskData
```

<a id="sym-1351428"></a>

## FSkeletalMeshUpdater::Submit::__anon11b5d52f0702

Source/Runtime/Engine/Private/SkeletalMeshUpdater.cpp, строка 559 · function

```
FSkeletalMeshUpdater::Submit::__anon11b5d52f0702
```

Лямбда AST · строки 559–575

```
558 Захват лямбды — [this, &TaskData]
560 Вызывает TaskData.Begin(Channels.Num())
562 Перебор — for (FSkeletalMeshUpdateChannel& Channel : Channels)
564   Объявляет — TUniquePtr<FSkeletalMeshUpdatePacket> Packet = Channel.CreatePacket();
566   Вызывает Packet->Init(Scene, GPUSkinCache, TaskData.GPUSkinCachePipeline, Channel.GetPacketInitializer())
567   Вызывает Channel.Replay(*TaskData.RHICmdList, *Packet, TaskData.UpdateEvents)
568   Вызывает Packet->Finalize()
570   Вызывает TaskData.Packets.Emplace(MoveTemp(Packet))
573 Вызывает TaskData.ProcessForeground()
```

<a id="sym-1351429"></a>

## FSkeletalMeshUpdater::Submit::__anon11b5d52f0802

Source/Runtime/Engine/Private/SkeletalMeshUpdater.cpp, строка 578 · function

```
FSkeletalMeshUpdater::Submit::__anon11b5d52f0802
```

Лямбда AST · строки 578–584

```
577 Захват лямбды — [this, &TaskData]
579 Вызывает TaskData.ProcessUpload()
580 Вызывает TaskData.End()
582 Записывает в bSubmitting значение false
```

<a id="sym-1351430"></a>

## FSkeletalMeshUpdater::WaitForStage

Source/Runtime/Engine/Private/SkeletalMeshUpdater.cpp, строка 589 · function

```
void FSkeletalMeshUpdater::WaitForStage(FRDGBuilder & GraphBuilder,ESkeletalMeshUpdateStage Stage)
```

AST · строки 589–614

```
591 Если (FTaskData* TaskData = GraphBuilder.Blackboard.GetMutable<FTaskData>())
593   Выбор ветви — switch (Stage)
595     Ветка default
595       Вызывает checkNoEntry()
596     Ветка ESkeletalMeshUpdateStage::Filter
597       Вызывает TaskData->Tasks.Filter.Wait()
598       Записывает в TaskData->Tasks.Filter значение {}
599       Выходит из ближайшего цикла или switch — break;
600     Ветка ESkeletalMeshUpdateStage::Inline
601       Вызывает TaskData->Tasks.Inline.Wait()
602       Записывает в TaskData->Tasks.Inline значение {}
603       Выходит из ближайшего цикла или switch — break;
604     Ветка ESkeletalMeshUpdateStage::MeshDeformer
605       Вызывает TaskData->Tasks.MeshDeformer.Wait()
606       Записывает в TaskData->Tasks.MeshDeformer значение {}
607       Выходит из ближайшего цикла или switch — break;
608     Ветка ESkeletalMeshUpdateStage::SkinCache
609       Вызывает TaskData->Tasks.SkinCache.Wait()
610       Записывает в TaskData->Tasks.SkinCache значение {}
611       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1351431"></a>

## UE::SkeletalRender::Settings::GetMorphTargetMaxBlendWeight

Source/Runtime/Engine/Private/SkeletalRender.cpp, строка 46 · function

```
float UE::SkeletalRender::Settings::GetMorphTargetMaxBlendWeight()
```

AST · строки 46–51

```
48 Объявляет — static const IConsoleVariable* MorphTargetMaxBlendWeightCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.MorphTarget.MaxBlendWeight"));
50 Возвращает (MorphTargetMaxBlendWeightCVar != nullptr) ? MorphTargetMaxBlendWeightCVar->GetFloat() : GetDefault<URendererSettings>()->MorphTargetMaxBlendWeight
```

<a id="sym-1351432"></a>

## IsSkeletalMeshRayTracingSupported

Source/Runtime/Engine/Private/SkeletalRender.cpp, строка 55 · function

```
bool IsSkeletalMeshRayTracingSupported()
```

AST · строки 55–60

```
57 Объявляет — static const auto CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.RayTracing.Geometry.SupportSkeletalMeshes"));
58 Объявляет — static const bool SupportSkeletalMeshes = CVar->GetInt() != 0;
59 Возвращает SupportSkeletalMeshes
```

<a id="sym-1351433"></a>

## FSkeletalMeshObject::FSkeletalMeshObject

Source/Runtime/Engine/Private/SkeletalRender.cpp, строка 68 · function

```
FSkeletalMeshObject::FSkeletalMeshObject(const USkinnedMeshComponent * InMeshComponent,FSkeletalMeshRenderData * InSkelMeshRenderData,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 68–73

```
72 Инициализирует — : FSkeletalMeshObject(FSkinnedMeshSceneProxyDesc(InMeshComponent), InSkelMeshRenderData, InFeatureLevel)
73 Пустое тело функции.
```

<a id="sym-1351434"></a>

## FSkeletalMeshObject::FSkeletalMeshObject

Source/Runtime/Engine/Private/SkeletalRender.cpp, строка 75 · function

```
FSkeletalMeshObject::FSkeletalMeshObject(const FSkinnedMeshSceneProxyDesc & InMeshDesc,FSkeletalMeshRenderData * InSkelMeshRenderData,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 75–127

```
76 Инициализирует — : MinDesiredLODLevel(FMath::Max<int32>(InMeshDesc.GetPredictedLODLevel(), InSkelMeshRenderData->CurrentFirstLODIdx)) , MinLODLevel(InMeshDesc.GetMinLODLevel()) , MaxDistanceFactor(0.f) , WorkingMinDesiredLODLevel(MinDesiredLODLevel) , WorkingMaxDistanceFactor(0.f) , bHasBeenUpdatedAtLeastOnce(false) #if RHI_RAYTRACING , bSupportRayTracing(IsSkeletalMeshRayTracingSupported() && InMeshDesc.GetSkinnedAsset()->GetSupportRayTracing()) , bHiddenMaterialVisibilityDirtyForRayTracing(false) , RayTracingMinLOD(InMeshDesc.GetSkinnedAsset()->GetRayTracingMinLOD()) #endif #if !UE_BUILD_SHIPPING , DebugName(InMeshDesc.GetSkinnedAsset()->GetFName()) #endif // !UE_BUILD_SHIPPING #if WITH_EDITORONLY_DATA , SectionIndexPreview(InMeshDesc.GetSectionPreview()) , MaterialIndexPreview(InMeshDesc.GetMaterialPreview()) , SelectedEditorSection(InMeshDesc.GetSelectedEditorSection()) , SelectedEditorMaterial(InMeshDesc.GetSelectedEditorMaterial()) #endif , SkeletalMeshRenderData(InSkelMeshRenderData) , SkinCacheEntry(nullptr) , SkinCacheEntryForRayTracing(nullptr) , LastFrameNumber(0) , bUsePerBoneMotionBlur(InMeshDesc.bPerBoneMotionBlur) , StatId(InMeshDesc.GetSkinnedAsset()->GetStatID(true)) , FeatureLevel(InFeatureLevel) , ComponentId(InMeshDesc.GetPrimitiveSceneId().PrimIDValue) , WorldScale(InMeshDesc.GetComponentScale()) #if RHI_ENABLE_RESOURCE_INFO , AssetPathName(InMeshDesc.GetSkinnedAsset()->GetPathName())
109 Вызывает check(SkeletalMeshRenderData)
111 Ветка препроцессора — #if WITH_EDITORONLY_DATA
112   Если ( !GIsEditor )
114     Записывает в SectionIndexPreview значение -1
115     Записывает в MaterialIndexPreview значение -1
123 Записывает в MaxDistanceFactor значение InMeshDesc.MaxDistanceFactor
124 Записывает в WorkingMaxDistanceFactor значение MaxDistanceFactor
126 Вызывает InitLODInfos(InMeshDesc.LODInfo, InMeshDesc.SkinnedAsset)
```

<a id="sym-1351435"></a>

## FSkeletalMeshObject::~FSkeletalMeshObject

Source/Runtime/Engine/Private/SkeletalRender.cpp, строка 129 · function

```
FSkeletalMeshObject::~FSkeletalMeshObject()
```

AST · строки 129–131

```
130 Пустое тело функции.
```

<a id="sym-1351436"></a>

## FSkeletalMeshObject::UpdateMinDesiredLODLevel

Source/Runtime/Engine/Private/SkeletalRender.cpp, строка 133 · function

```
void FSkeletalMeshObject::UpdateMinDesiredLODLevel(const FSceneView * View,const FBoxSphereBounds & Bounds)
```

AST · строки 133–216

```
135 Вызывает check(View)
136 Вызывает check(View->Family)
139 Если ((View->Family->bThumbnailRendering || !View->Family->GetIsInFocus()))
141   Завершает вызов без значения
144 Объявляет — static const auto* SkeletalMeshLODRadiusScale = IConsoleManager::Get().FindTConsoleVariableDataFloat(TEXT("r.SkeletalMeshLODRadiusScale"));
145 Объявляет — float LODScale = FMath::Clamp(SkeletalMeshLODRadiusScale->GetValueOnRenderThread(), 0.25f, 1.0f);
147 Объявляет — const float ScreenRadiusSquared = ComputeBoundsScreenRadiusSquared(Bounds.Origin, Bounds.SphereRadius, *View) * LODScale * LODScale;
148 Объявляет — const uint32 FrameNumber = View->Family->FrameNumber;
150 Вызывает checkf(LODInfo.Num() == SkeletalMeshRenderData->LODRenderData.Num(), TEXT("Mismatched LOD arrays. LODInfo.Num() = %d, SkeletalMeshRenderData->LODRenderData.Num() = %d"), LODInfo.Num(), SkeletalMeshRenderData->LODRenderData.Num())
153 Объявляет — const int32 CurrentLODLevel = GetLOD();
155 Объявляет — int32 NewLODLevel = 0;
158 Если (View->Family->EngineShowFlags.LOD)
161   Цикл — for (int32 LODLevel = SkeletalMeshRenderData->LODRenderData.Num() - 1; LODLevel > 0; LODLevel--)
164     Объявляет — float ScreenSize = LODInfo[LODLevel].ScreenSize.GetValue();
167     Если (LODLevel <= CurrentLODLevel)
169       Обновляет ScreenSize операцией += с LODInfo[LODLevel].LODHysteresis
173     Если (FMath::Square(ScreenSize * 0.5f) > ScreenRadiusSquared)
175       Записывает в NewLODLevel значение LODLevel
176       Выходит из ближайшего цикла или switch — break;
182 Объявляет — const bool bMultiView = View->Family->AllViews.Num() > 1;
183 Если (bMultiView)
185   Вызывает DesiredLODLevelMutex.Lock()
188 Если (!LastFrameNumber)
192   Записывает в WorkingMinDesiredLODLevel значение NewLODLevel
196 Если (FrameNumber != LastFrameNumber)
199   Записывает в MaxDistanceFactor значение WorkingMaxDistanceFactor
200   Записывает в MinDesiredLODLevel значение WorkingMinDesiredLODLevel
201   Записывает в LastFrameNumber значение FrameNumber
203   Записывает в WorkingMaxDistanceFactor значение ScreenRadiusSquared
204   Записывает в WorkingMinDesiredLODLevel значение NewLODLevel
206 Иначе
208   Записывает в WorkingMaxDistanceFactor значение FMath::Max(WorkingMaxDistanceFactor, ScreenRadiusSquared)
209   Записывает в WorkingMinDesiredLODLevel значение FMath::Min(WorkingMinDesiredLODLevel, NewLODLevel)
212 Если (bMultiView)
214   Вызывает DesiredLODLevelMutex.Unlock()
```

<a id="sym-1351437"></a>

## FSkeletalMeshObject::GetRenderSections

Source/Runtime/Engine/Private/SkeletalRender.cpp, строка 222 · function

```
const TArray<FSkelMeshRenderSection> & FSkeletalMeshObject::GetRenderSections(int32 InLODIndex) const
```

Границы Ctags · строки 222–226

```
224 Объявляет — const FSkeletalMeshLODRenderData& LOD = SkeletalMeshRenderData->LODRenderData[InLODIndex];
225 Возвращает LOD.RenderSections
```

<a id="sym-1351438"></a>

## FSkeletalMeshObject::GetSkinCacheVisualizationDebugColor

Source/Runtime/Engine/Private/SkeletalRender.cpp, строка 228 · function

```
FColor FSkeletalMeshObject::GetSkinCacheVisualizationDebugColor(const FName & GPUSkinCacheVisualizationMode,uint32 SectionIndex) const
```

AST · строки 228–236

```
230 Объявляет — FGPUSkinCacheEntry* RTEntry = nullptr;
231 Ветка препроцессора — #if RHI_RAYTRACING
232   Записывает в RTEntry значение GetSkinCacheEntryForRayTracing()
234 Возвращает FGPUSkinCache::GetVisualizationDebugColor(GPUSkinCacheVisualizationMode, SkinCacheEntry, RTEntry, SectionIndex)
```

<a id="sym-1351439"></a>

## FSkeletalMeshObject::SetHiddenMaterials

Source/Runtime/Engine/Private/SkeletalRender.cpp, строка 244 · function

```
void FSkeletalMeshObject::SetHiddenMaterials(int32 InLODIndex,const TArray<bool> & HiddenMaterials)
```

AST · строки 244–251

```
246 Вызывает check(LODInfo.IsValidIndex(InLODIndex))
247 Ветка препроцессора — #if RHI_RAYTRACING
248   Записывает в bHiddenMaterialVisibilityDirtyForRayTracing значение true
250 Записывает в LODInfo[InLODIndex].HiddenMaterials значение HiddenMaterials
```

<a id="sym-1351440"></a>

## FSkeletalMeshObject::IsMaterialHidden

Source/Runtime/Engine/Private/SkeletalRender.cpp, строка 259 · function

```
bool FSkeletalMeshObject::IsMaterialHidden(int32 InLODIndex,int32 MaterialIdx) const
```

AST · строки 259–263

```
261 Вызывает check(LODInfo.IsValidIndex(InLODIndex))
262 Возвращает LODInfo[InLODIndex].HiddenMaterials.IsValidIndex(MaterialIdx) && LODInfo[InLODIndex].HiddenMaterials[MaterialIdx]
```

<a id="sym-1351441"></a>

## FSkeletalMeshObject::InitLODInfos

Source/Runtime/Engine/Private/SkeletalRender.cpp, строка 267 · function

```
void FSkeletalMeshObject::InitLODInfos(const TArrayView<const FSkelMeshComponentLODInfo> InComponentLODInfo,const USkinnedAsset * InSkinnedAsset)
```

AST · строки 267–290

```
269 Объявляет — const int32 LODCount = InSkinnedAsset->GetLODNum();
271 Вызывает LODInfo.Reset(LODCount)
272 Цикл — for (int32 Idx=0; Idx < LODCount; Idx++)
274   Объявляет — const FSkeletalMeshLODInfo& MeshLODInfo = *InSkinnedAsset->GetLODInfo(Idx);
275   Объявляет — FSkelMeshObjectLODInfo& MeshObjectLODInfo = LODInfo.AddDefaulted_GetRef();
277   Записывает в MeshObjectLODInfo.ScreenSize значение MeshLODInfo.ScreenSize
278   Записывает в MeshObjectLODInfo.LODHysteresis значение MeshLODInfo.LODHysteresis
280   Если (InComponentLODInfo.IsValidIndex(Idx))
282     Объявляет — const FSkelMeshComponentLODInfo &Info = InComponentLODInfo[Idx];
283     Записывает в MeshObjectLODInfo.HiddenMaterials значение Info.HiddenMaterials
286   Ветка препроцессора — #if RHI_ENABLE_RESOURCE_INFO
287     Записывает в MeshObjectLODInfo.AssetPathName значение FName(FString::Printf(TEXT("%s [LOD%d]"), *AssetPathName.ToString(), Idx))
```

<a id="sym-1351442"></a>

## FSkeletalMeshObject::GetScreenSize

Source/Runtime/Engine/Private/SkeletalRender.cpp, строка 292 · function

```
float FSkeletalMeshObject::GetScreenSize(int32 LODIndex) const
```

AST · строки 292–299

```
294 Если (LODInfo.IsValidIndex(LODIndex))
296   Возвращает LODInfo[LODIndex].ScreenSize.GetValue()
298 Возвращает 0.f
```

<a id="sym-1351443"></a>

## FSkeletalMeshObject::GetAssetPathName

Source/Runtime/Engine/Private/SkeletalRender.cpp, строка 301 · function

```
FName FSkeletalMeshObject::GetAssetPathName(int32 LODIndex) const
```

AST · строки 301–315

```
303 Ветка препроцессора — #if RHI_ENABLE_RESOURCE_INFO
304   Если (LODIndex > -1)
306     Возвращает LODInfo[LODIndex].AssetPathName
308   Иначе
310     Возвращает AssetPathName
312   Ветка препроцессора — #else
313     Возвращает NAME_None
```

<a id="sym-1351444"></a>

## FSkeletalMeshObject::GetSkinWeightVertexBuffer

Source/Runtime/Engine/Private/SkeletalRender.cpp, строка 317 · function

```
FSkinWeightVertexBuffer * FSkeletalMeshObject::GetSkinWeightVertexBuffer(FSkeletalMeshLODRenderData & LODData,const FSkelMeshComponentLODInfo * CompLODInfo)
```

AST · строки 317–354

```
319 Если (CompLODInfo)
321   Если (CompLODInfo->OverrideSkinWeights && CompLODInfo->OverrideSkinWeights->GetNumVertices() == LODData.StaticVertexBuffers.PositionVertexBuffer.GetNumVertices())
323     Возвращает CompLODInfo->OverrideSkinWeights
326   Объявляет — FSkinWeightProfileStack ActiveProfileStack;
327   Объявляет — const bool bRenderSideProfiles = IsSkinnedMeshSkinWeightProfilesOnRenderThread();
329   Если (bRenderSideProfiles && CompLODInfo->GetActiveSkinWeightProfileStack(ActiveProfileStack))
336     Объявляет — FSkinWeightVertexBuffer* OverrideProfileSkinWeights = LODData.GetSkinWeightProfileVertexBuffer(ActiveProfileStack);
337     Если (OverrideProfileSkinWeights)
339       Вызывает check(OverrideProfileSkinWeights->GetNumVertices() == LODData.StaticVertexBuffers.PositionVertexBuffer.GetNumVertices())
340       Вызывает check(LODData.SkinWeightVertexBuffer.GetMaxBoneInfluences() == OverrideProfileSkinWeights->GetMaxBoneInfluences())
341       Возвращает OverrideProfileSkinWeights
345   Если (!bRenderSideProfiles && CompLODInfo->OverrideProfileSkinWeights && CompLODInfo->OverrideProfileSkinWeights->GetNumVertices() == LODData.StaticVertexBuffers.PositionVertexBuffer.GetNumVertices())
348     Вызывает check(LODData.SkinWeightVertexBuffer.GetMaxBoneInfluences() == CompLODInfo->OverrideProfileSkinWeights->GetMaxBoneInfluences())
349     Возвращает CompLODInfo->OverrideProfileSkinWeights
353 Возвращает LODData.GetSkinWeightVertexBuffer()
```

<a id="sym-1351445"></a>

## FSkeletalMeshObject::GetColorVertexBuffer

Source/Runtime/Engine/Private/SkeletalRender.cpp, строка 356 · function

```
FColorVertexBuffer * FSkeletalMeshObject::GetColorVertexBuffer(FSkeletalMeshLODRenderData & LODData,const FSkelMeshComponentLODInfo * CompLODInfo)
```

AST · строки 356–368

```
359 Если (CompLODInfo && CompLODInfo->OverrideVertexColors && CompLODInfo->OverrideVertexColors->GetNumVertices() == LODData.StaticVertexBuffers.PositionVertexBuffer.GetNumVertices())
362   Возвращает CompLODInfo->OverrideVertexColors
364 Иначе
366   Возвращает &LODData.StaticVertexBuffers.ColorVertexBuffer
```

<a id="sym-1351446"></a>

## FSkeletalMeshObject::Update

Source/Runtime/Engine/Private/SkeletalRender.cpp, строка 370 · function

```
void FSkeletalMeshObject::Update(int32 LODIndex,const USkinnedMeshComponent * InMeshComponent,const FMorphTargetWeightMap & InActiveMorphTargets,const TArray<float> & MorphTargetWeights,EPreviousBoneTransformUpdateMode PreviousBoneTransformUpdateMode,const FExternalMorphWeightData & InExternalMorphWeightData)
```

AST · строки 370–373

```
372 Возвращает Update(LODIndex, FSkinnedMeshSceneProxyDynamicData(InMeshComponent), InMeshComponent->GetSceneProxy(), InMeshComponent->GetSkinnedAsset(), InActiveMorphTargets, MorphTargetWeights, PreviousBoneTransformUpdateMode, InExternalMorphWeightData)
```

<a id="sym-1351447"></a>

## FSkeletalMeshObject::UpdateSkinWeightBuffer

Source/Runtime/Engine/Private/SkeletalRender.cpp, строка 375 · function

```
void FSkeletalMeshObject::UpdateSkinWeightBuffer(const USkinnedMeshComponent * InMeshComponent)
```

Передаёт управление UpdateSkinWeightBuffer с аргументами InMeshComponent->LODInfo. Сам вызов записан как отдельная инструкция.

AST · строки 375–378

```
377 Вызывает UpdateSkinWeightBuffer(InMeshComponent->LODInfo)
```

<a id="sym-1351448"></a>

## UpdateRefToLocalMatricesInner

Source/Runtime/Engine/Private/SkeletalRender.cpp, строка 384 · function

```
void UpdateRefToLocalMatricesInner(const TArrayView<const FTransform> ComponentTransform,const TArrayView<const uint8> BoneVisibilityStates,TArray<FMatrix44f> & ReferenceToLocal,const FSkinnedMeshSceneProxyDynamicData & DynamicData,const USkinnedAsset * SkinnedAsset,const FSkeletalMeshRenderData * InSkeletalMeshRenderData,int32 LODIndex,const TArray<FBoneIndexType> * ExtraRequiredBoneIndices,TArray<FTransform> * LeaderBoneMappedComponentSpaceTransform)
```

AST с фрагментами · строки 384–560

```
395 Если (!InSkeletalMeshRenderData->LODRenderData.IsValidIndex(LODIndex))
397   Вызывает UE_LOG(LogSkeletalMesh, Error, TEXT("Mesh %s : Invalid LODIndex [count %d, index %d], streaming[Ready(%d), F(%d), P(%d)], \
			ExtraRequiredBoneIndices is (%d), and total number is (%d)"), *GetNameSafe(SkinnedAsset), InSkeletalMeshRenderData->LODRenderData.Num(), LODIndex, InSkeletalMeshRenderData->bReadyForStreaming, InSkeletalMeshRenderData->CurrentFirstLODIdx, InSkeletalMeshRenderData->PendingFirstLODIdx, (ExtraRequiredBoneIndices) ? 1 : 0, (ExtraRequiredBoneIndices) ? ExtraRequiredBoneIndices->Num() : 0)
404   Цикл — for (int32 Index = 0; Index < ReferenceToLocal.Num(); ++Index)
406     Записывает в ReferenceToLocal[Index] значение FMatrix44f::Identity
409   Завершает вызов без значения
412 Объявляет — const FReferenceSkeleton& RefSkeleton = SkinnedAsset->GetRefSkeleton();
413 Объявляет — const TArray<FMatrix44f>* RefBasesInvMatrix = &SkinnedAsset->GetRefBasesInvMatrix();
416 Если (DynamicData.GetRefPoseOverride() && DynamicData.GetRefPoseOverride()->RefBasesInvMatrix.Num() == RefBasesInvMatrix->Num())
418   Записывает в RefBasesInvMatrix значение &DynamicData.GetRefPoseOverride()->RefBasesInvMatrix
421 Объявляет — const int32 NumRefBasesInvMatrix = RefBasesInvMatrix->Num();
423 Вызывает check(NumRefBasesInvMatrix != 0)
425 Объявляет — TBitArray<FConcurrentLinearBitArrayAllocator> BitsToReset;
426 Вызывает BitsToReset.Init(true, NumRefBasesInvMatrix)
428 Объявляет — const auto SetValidReferenceToLocal = [&] (int32 Index, const FMatrix44f& Matrix) { ReferenceToLocal[Index] = Matrix; BitsToReset[Index] = false; };
434 Объявляет — const auto IsValidReferenceToLocal = [&] (int32 Index) { return !BitsToReset[Index]; };
439 Вызывает ReferenceToLocal.Reset()
441 Если (ReferenceToLocal.Max() < NumRefBasesInvMatrix)
443   Вызывает ReferenceToLocal.Reserve(NumRefBasesInvMatrix)
446 Вызывает ReferenceToLocal.AddUninitialized(NumRefBasesInvMatrix)
448 Объявляет — const bool bIsLeaderCompValid = DynamicData.HasLeaderPoseComponent() && DynamicData.GetLeaderBoneMap().Num() == SkinnedAsset->GetRefSkeleton().GetNum();
449 Объявляет — const TArrayView<const int32>* LeaderBoneMap = bIsLeaderCompValid ? &DynamicData.GetLeaderBoneMap() : nullptr;
451 Объявляет — const FSkeletalMeshLODRenderData& LOD = InSkeletalMeshRenderData->LODRenderData[LODIndex];
453 Объявляет — const TArray<FBoneIndexType>* RequiredBoneSets[3] = { &LOD.ActiveBoneIndices, ExtraRequiredBoneIndices, NULL };
455 Объявляет — const bool bBoneVisibilityStatesValid = BoneVisibilityStates.Num() == ComponentTransform.Num();
456 Объявляет — const bool bCheckForValidMeshPoseOnLeader = UE::Anim::bUseSafeMeshPoseIndices && bIsLeaderCompValid && !DynamicData.GetLeaderValidMeshPoseTransforms()->IsEmpty();
458 Цикл — for (int32 RequiredBoneSetIndex = 0; RequiredBoneSets[RequiredBoneSetIndex] != NULL; RequiredBoneSetIndex++)
460   Объявляет — const TArray<FBoneIndexType>& RequiredBoneIndices = *RequiredBoneSets[RequiredBoneSetIndex];
463   Объявляет — const int32 NumRequiredBoneIndices = RequiredBoneIndices.Num();
464   Цикл — for (int32 BoneIndex = 0; BoneIndex < NumRequiredBoneIndices; BoneIndex++)
466     Объявляет — const int32 ThisBoneIndex = RequiredBoneIndices[BoneIndex];
468     Если (!RefBasesInvMatrix->IsValidIndex(ThisBoneIndex))
470       Переходит к следующей итерации — continue;
474     Если ( bIsLeaderCompValid )
477       Объявляет — const int32 LeaderBoneIndex = (*LeaderBoneMap)[ThisBoneIndex];
478       Объявляет — const TBitArray<>& LeaderValidMeshPoseTransforms = *(DynamicData.GetLeaderValidMeshPoseTransforms());
480       Если (ComponentTransform.IsValidIndex(LeaderBoneIndex) && (!bCheckForValidMeshPoseOnLeader || LeaderValidMeshPoseTransforms[LeaderBoneIndex]))
482         Объявляет — const int32 ParentIndex = RefSkeleton.GetParentIndex(ThisBoneIndex);
483         Объявляет — bool bNeedToHideBone = BoneVisibilityStates[LeaderBoneIndex] != BVS_Visible;
484         Если (bNeedToHideBone && ParentIndex != INDEX_NONE)
486           Вызывает SetValidReferenceToLocal(ThisBoneIndex, ReferenceToLocal[ParentIndex].ApplyScale(0.f))
488         Иначе
490           Вызывает checkSlow(ComponentTransform[LeaderBoneIndex].IsRotationNormalized())
491           Вызывает SetValidReferenceToLocal(ThisBoneIndex, (FMatrix44f)ComponentTransform[LeaderBoneIndex].ToMatrixWithScale())
494       Иначе
496         Объявляет — const int32 ParentIndex = RefSkeleton.GetParentIndex(ThisBoneIndex);
497         Объявляет — const FMatrix44f RefLocalPose = (FMatrix44f)RefSkeleton.GetRefBonePose()[ThisBoneIndex].ToMatrixWithScale();
498         Если (ParentIndex != INDEX_NONE)
500           Вызывает SetValidReferenceToLocal(ThisBoneIndex, RefLocalPose * ReferenceToLocal[ParentIndex])
502         Иначе
504           Вызывает SetValidReferenceToLocal(ThisBoneIndex, RefLocalPose)
508     Иначе
510       Если (ComponentTransform.IsValidIndex(ThisBoneIndex))
512         Если (bBoneVisibilityStatesValid)
515           Объявляет — const int32 ParentIndex = RefSkeleton.GetParentIndex(ThisBoneIndex);
516           Объявляет — bool bNeedToHideBone = BoneVisibilityStates[ThisBoneIndex] != BVS_Visible;
517           Если (bNeedToHideBone && ParentIndex != INDEX_NONE)
519             Вызывает SetValidReferenceToLocal(ThisBoneIndex, ReferenceToLocal[ParentIndex].ApplyScale(0.f))
521           Иначе
523             Вызывает checkSlow(ComponentTransform[ThisBoneIndex].IsRotationNormalized())
524             Вызывает SetValidReferenceToLocal(ThisBoneIndex, (FMatrix44f)ComponentTransform[ThisBoneIndex].ToMatrixWithScale())
527         Иначе
529           Вызывает checkSlow(ComponentTransform[ThisBoneIndex].IsRotationNormalized())
530           Вызывает SetValidReferenceToLocal(ThisBoneIndex, (FMatrix44f)ComponentTransform[ThisBoneIndex].ToMatrixWithScale())
537 Цикл — for (TConstSetBitIterator BitIt(BitsToReset); BitIt; ++BitIt)
539   Записывает в ReferenceToLocal[BitIt.GetIndex()] значение FMatrix44f::Identity
542 Объявляет — const int32 NumReferenceToLocal = ReferenceToLocal.Num();
544 Если (LeaderBoneMappedComponentSpaceTransform && bIsLeaderCompValid)
546   Вызывает LeaderBoneMappedComponentSpaceTransform->SetNumUninitialized(NumReferenceToLocal)
547   Цикл — for (int32 ThisBoneIndex = 0; ThisBoneIndex < NumReferenceToLocal; ++ThisBoneIndex)
549     Записывает в (*LeaderBoneMappedComponentSpaceTransform)[ThisBoneIndex] значение FTransform((FMatrix)ReferenceToLocal[ThisBoneIndex])
553 Цикл — for (int32 ThisBoneIndex = 0; ThisBoneIndex < NumReferenceToLocal; ++ThisBoneIndex)
555   Если (!BitsToReset[ThisBoneIndex])
557     Вызывает VectorMatrixMultiply(&ReferenceToLocal[ThisBoneIndex], &(*RefBasesInvMatrix)[ThisBoneIndex], &ReferenceToLocal[ThisBoneIndex])
```

<a id="sym-1351449"></a>

## UpdateRefToLocalMatricesInner::__anon2450bfad0102

Source/Runtime/Engine/Private/SkeletalRender.cpp, строка 429 · function

```
UpdateRefToLocalMatricesInner::__anon2450bfad0102(int32 Index, const FMatrix44f& Matrix)
```

Лямбда AST · строки 429–432

```
428 Захват лямбды — [&]
430 Записывает в ReferenceToLocal[Index] значение Matrix
431 Записывает в BitsToReset[Index] значение false
```

<a id="sym-1351450"></a>

## UpdateRefToLocalMatricesInner::__anon2450bfad0202

Source/Runtime/Engine/Private/SkeletalRender.cpp, строка 435 · function

```
UpdateRefToLocalMatricesInner::__anon2450bfad0202(int32 Index)
```

Лямбда AST · строки 435–437

```
434 Захват лямбды — [&]
436 Возвращает !BitsToReset[Index]
```

<a id="sym-1351451"></a>

## UpdateRefToLocalMatrices

Source/Runtime/Engine/Private/SkeletalRender.cpp, строка 570 · function

```
void UpdateRefToLocalMatrices(TArray<FMatrix44f> & ReferenceToLocal,const FSkinnedMeshSceneProxyDynamicData & InDynamicData,const USkinnedAsset * InSkinnedAsset,const FSkeletalMeshRenderData * InSkeletalMeshRenderData,int32 LODIndex,const TArray<FBoneIndexType> * ExtraRequiredBoneIndices,TArray<FTransform> * LeaderBoneMappedComponentSpaceTransform)
```

AST · строки 570–577

```
573 Объявляет — const TArrayView<const FTransform> ComponentTransforms = InDynamicData.GetComponentSpaceTransforms();
574 Объявляет — const TArrayView<const uint8> BoneVisibilityStates = InDynamicData.GetBoneVisibilityStates();
576 Вызывает UpdateRefToLocalMatricesInner(ComponentTransforms, BoneVisibilityStates, ReferenceToLocal, InDynamicData, InSkinnedAsset, InSkeletalMeshRenderData, LODIndex, ExtraRequiredBoneIndices, LeaderBoneMappedComponentSpaceTransform)
```

<a id="sym-1351452"></a>

## UpdatePreviousRefToLocalMatrices

Source/Runtime/Engine/Private/SkeletalRender.cpp, строка 579 · function

```
void UpdatePreviousRefToLocalMatrices(TArray<FMatrix44f> & ReferenceToLocal,const FSkinnedMeshSceneProxyDynamicData & InDynamicData,const USkinnedAsset * InSkinnedAsset,const FSkeletalMeshRenderData * InSkeletalMeshRenderData,int32 LODIndex,const TArray<FBoneIndexType> * ExtraRequiredBoneIndices)
```

AST · строки 579–585

```
581 Объявляет — const TArrayView<const FTransform> ComponentTransforms = InDynamicData.GetPreviousComponentTransformsArray();
582 Объявляет — const TArrayView<const uint8> BoneVisibilityStates = InDynamicData.GetPreviousBoneVisibilityStates();
584 Вызывает UpdateRefToLocalMatricesInner(ComponentTransforms, BoneVisibilityStates, ReferenceToLocal, InDynamicData, InSkinnedAsset, InSkeletalMeshRenderData, LODIndex, ExtraRequiredBoneIndices, nullptr)
```

<a id="sym-1351453"></a>

## UpdateBonesRemovedByLOD

Source/Runtime/Engine/Private/SkeletalRender.cpp, строка 587 · function

```
void UpdateBonesRemovedByLOD(FSkeletalMeshObject * MeshObject,TArray<FMatrix44f> & PoseBuffer,const FSkinnedMeshSceneProxyDynamicData & InDynamicData,const USkinnedAsset * SkinnedAsset,int32 LODIndex,bool bUsePreviousTransforms)
```

AST · строки 587–672

```
604 Объявляет — TConstArrayView<FBoneReference> BonesToRemove = MeshObject->GetCachedBonesToRemove(SkinnedAsset, LODIndex);
605 Если (BonesToRemove.IsEmpty())
607   Завершает вызов без значения
610 Объявляет — TArrayView<const FTransform> ComponentSpacePose = bUsePreviousTransforms ? InDynamicData.GetPreviousComponentTransformsArray() : InDynamicData.GetComponentSpaceTransforms();
614 Если (ComponentSpacePose.IsEmpty())
616   Завершает вызов без значения
619 Объявляет — const TArray<FMatrix44f>* RefBasesInvMatrix = &SkinnedAsset->GetRefBasesInvMatrix();
620 Объявляет — const FReferenceSkeleton& RefSkeleton = SkinnedAsset->GetRefSkeleton();
621 Объявляет — const int32 NumBones = RefSkeleton.GetRawBoneNum();
623 Если (PoseBuffer.Num() < NumBones || RefBasesInvMatrix->Num() < NumBones)
625   Завершает вызов без значения
628 Объявляет — TArray<int32> AllChildrenBones;
629 Перебор — for (const FBoneReference& RemovedBone : BonesToRemove)
631   Вызывает AllChildrenBones.Reset()
632   Объявляет — const int32 BoneIndex = RefSkeleton.FindRawBoneIndex(RemovedBone.BoneName);
633   Если (BoneIndex == INDEX_NONE)
635     Переходит к следующей итерации — continue;
637   Вызывает AllChildrenBones.Add(BoneIndex)
638   Вызывает RefSkeleton.GetRawChildrenIndicesRecursiveCached(BoneIndex, AllChildrenBones)
641   Цикл — for (int32 ChildIndex = 0; ChildIndex < AllChildrenBones.Num(); ++ChildIndex)
643     Объявляет — const int32 ChildBoneIndex = AllChildrenBones[ChildIndex];
644     Объявляет — const int32 ParentIndex = RefSkeleton.GetParentIndex(ChildBoneIndex);
646     Объявляет — FMatrix44f ParentComponentTransform;
647     Если (ParentIndex == INDEX_NONE)
649       Записывает в ParentComponentTransform значение FMatrix44f::Identity
651     Иначе
651       Если (ChildIndex == 0)
653         Записывает в ParentComponentTransform значение ComponentSpacePose.IsValidIndex(ParentIndex) ? static_cast<FMatrix44f>(ComponentSpacePose[ParentIndex].ToMatrixWithScale()) : FMatrix44f::Identity
657       Иначе
659         Записывает в ParentComponentTransform значение PoseBuffer[ParentIndex]
662     Объявляет — const FMatrix44f RefLocalTransform = static_cast<FMatrix44f>(RefSkeleton.GetRefBonePose()[ChildBoneIndex].ToMatrixWithScale());
663     Записывает в PoseBuffer[ChildBoneIndex] значение RefLocalTransform * ParentComponentTransform
667   Перебор — for (const int32 ChildBoneIndex : AllChildrenBones)
669     Записывает в PoseBuffer[ChildBoneIndex] значение (*RefBasesInvMatrix)[ChildBoneIndex] * PoseBuffer[ChildBoneIndex]
```

<a id="sym-1351454"></a>

## IsSkeletalMeshClothBlendEnabled

Source/Runtime/Engine/Private/SkeletalRender.cpp, строка 674 · function

```
bool IsSkeletalMeshClothBlendEnabled()
```

Возвращает результат CVarSkeletalMeshClothBlendEnabled.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 674–677

```
676 Возвращает CVarSkeletalMeshClothBlendEnabled.GetValueOnAnyThread()
```

<a id="sym-1351455"></a>

## IsSkinnedMeshSkinWeightProfilesOnRenderThread

Source/Runtime/Engine/Private/SkeletalRender.cpp, строка 679 · function

```
bool IsSkinnedMeshSkinWeightProfilesOnRenderThread()
```

Возвращает результат CVarSkinnedMeshSkinWeightProfilesOnRenderThread.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 679–682

```
681 Возвращает CVarSkinnedMeshSkinWeightProfilesOnRenderThread.GetValueOnAnyThread()
```

<a id="sym-1351456"></a>

## UpdateRefToLocalMatrices

Source/Runtime/Engine/Private/SkeletalRender.h, строка 36 · prototype

```
void UpdateRefToLocalMatrices(TArray<FMatrix44f> & ReferenceToLocal,const FSkinnedMeshSceneProxyDynamicData & InDynamicData,const USkinnedAsset * InSkinnedAsset,const FSkeletalMeshRenderData * InSkeletalMeshRenderData,int32 LODIndex,const TArray<FBoneIndexType> * ExtraRequiredBoneIndices=nullptr,TArray<FTransform> * LeaderBoneMappedComponentSpaceTransform=nullptr)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351451)

Комментарий исходника

```
Utility function that fills in the array of ref-pose to local-space matrices using 
the mesh component's updated space bases
@param	ReferenceToLocal - matrices to update
@param	InDynamicData - mesh primitive with updated bone matrices
@param	InSkinnedAsset - asset used to initialize mesh primitive
@param	InSkeletalMeshRenderData - resource for which to compute RefToLocal matrices
@param	LODIndex - each LOD has its own mapping of bones to update
@param	ExtraRequiredBoneIndices - any extra bones apart from those active in the LOD that we'd like to update
@param	LeaderBoneMappedComponentSpaceTransform - optional output of follower component space transforms.
```

<a id="sym-1351457"></a>

## UpdatePreviousRefToLocalMatrices

Source/Runtime/Engine/Private/SkeletalRender.h, строка 48 · prototype

```
void UpdatePreviousRefToLocalMatrices(TArray<FMatrix44f> & ReferenceToLocal,const FSkinnedMeshSceneProxyDynamicData & InDynamicData,const USkinnedAsset * InSkinnedAsset,const FSkeletalMeshRenderData * InSkeletalMeshRenderData,int32 LODIndex,const TArray<FBoneIndexType> * ExtraRequiredBoneIndices=NULL)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351452)

Комментарий исходника

```
Utility function that fills in the array of ref-pose to local-space matrices using 
the mesh component's updated previous space bases
@param	ReferenceToLocal - matrices to update
@param	InDynamicData - mesh primitive with updated bone matrices
@param	InSkinnedAsset - asset used to initialize mesh primitive
@param	InSkeletalMeshRenderData - resource for which to compute RefToLocal matrices
@param	LODIndex - each LOD has its own mapping of bones to update
@param	ExtraRequiredBoneIndices - any extra bones apart from those active in the LOD that we'd like to update
```

<a id="sym-1351458"></a>

## UpdateBonesRemovedByLOD

Source/Runtime/Engine/Private/SkeletalRender.h, строка 60 · prototype

```
void UpdateBonesRemovedByLOD(FSkeletalMeshObject * MeshObject,TArray<FMatrix44f> & PoseBuffer,const FSkinnedMeshSceneProxyDynamicData & InDynamicData,const USkinnedAsset * SkinnedAsset,int32 LODIndex,bool bUsePreviousTransforms)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351453)

Комментарий исходника

```
Forward kinematic update of bones removed at a given LOD level.
Fixes frozen transforms in the pose buffer for bones that were LOD'd out.
@param	MeshObject - mesh object that caches the bones-to-remove list
@param	PoseBuffer - reference-to-local matrices to fix up
@param	InDynamicData - dynamic data providing component space transforms
@param	SkinnedAsset - asset providing ref skeleton and inverse ref pose
@param	LODIndex - LOD level whose removed bones should be fixed
@param	bUsePreviousTransforms - if true, reads previous component space transforms instead of current
```

<a id="sym-1351459"></a>

## Unpack3

Source/Runtime/Engine/Private/SkeletalRender.h, строка 71 · function

```
VectorRegister Unpack3(const uint32 * PackedNormal)
```

AST · строки 71–74

```
73 Возвращает VectorMultiply(VectorLoadSignedByte4(PackedNormal), VectorSetFloat3(1.0f / 127.0f, 1.0f / 127.0f, 1.0f / 127.0f))
```

<a id="sym-1351460"></a>

## Pack3

Source/Runtime/Engine/Private/SkeletalRender.h, строка 83 · function

```
void Pack3(VectorRegister4Float Normal,uint32 * PackedNormal)
```

AST · строки 83–87

```
85 Записывает в Normal значение VectorMultiply(Normal, VectorSetFloat3(127.0f, 127.0f, 127.0f))
86 Вызывает VectorStoreSignedByte4( Normal, PackedNormal )
```

<a id="sym-1351461"></a>

## Pack3

Source/Runtime/Engine/Private/SkeletalRender.h, строка 89 · function

```
void Pack3(VectorRegister4Double Normal,uint32 * PackedNormal)
```

AST · строки 89–93

```
91 Записывает в Normal значение VectorMultiply(Normal, VectorSetFloat3(127.0f, 127.0f, 127.0f))
92 Вызывает VectorStoreSignedByte4(MakeVectorRegisterFloatFromDouble(Normal), PackedNormal)
```

<a id="sym-1351462"></a>

## Unpack4

Source/Runtime/Engine/Private/SkeletalRender.h, строка 102 · function

```
VectorRegister Unpack4(const uint32 * PackedNormal)
```

AST · строки 102–105

```
104 Возвращает VectorMultiply(VectorLoadSignedByte4(PackedNormal), VectorSetFloat1(1.0f / 127.0f))
```

<a id="sym-1351463"></a>

## Pack4

Source/Runtime/Engine/Private/SkeletalRender.h, строка 114 · function

```
void Pack4(VectorRegister4Float Normal,uint32 * PackedNormal)
```

AST · строки 114–118

```
116 Записывает в Normal значение VectorMultiply(Normal, VectorSetFloat1(127.0f))
117 Вызывает VectorStoreSignedByte4( Normal, PackedNormal )
```

<a id="sym-1351464"></a>

## Pack4

Source/Runtime/Engine/Private/SkeletalRender.h, строка 120 · function

```
void Pack4(VectorRegister4Double Normal,uint32 * PackedNormal)
```

AST · строки 120–124

```
122 Записывает в Normal значение VectorMultiply(Normal, VectorSetFloat1(127.0f))
123 Вызывает VectorStoreSignedByte4(MakeVectorRegisterFloatFromDouble(Normal), PackedNormal)
```

<a id="sym-1351465"></a>

## IsSkeletalMeshClothBlendEnabled

Source/Runtime/Engine/Private/SkeletalRender.h, строка 129 · prototype

```
bool IsSkeletalMeshClothBlendEnabled()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351454)

Комментарий исходника

```
Returns true if the cloth blend weight defined in the SkeletalMeshComponent should be used by skin rendereding.
```

<a id="sym-1351466"></a>

## IsSkinnedMeshSkinWeightProfilesOnRenderThread

Source/Runtime/Engine/Private/SkeletalRender.h, строка 132 · prototype

```
bool IsSkinnedMeshSkinWeightProfilesOnRenderThread()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351455)

Комментарий исходника

```
Returns true if skin weight profile management is to be done on the render thread exclusively
```

<a id="sym-1351467"></a>

## SkinVertices

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.cpp, строка 28 · prototype

```
void SkinVertices(FFinalSkinVertex * DestVertex,FMatrix44f * ReferenceToLocal,int32 LODIndex,FSkeletalMeshLODRenderData & LOD,FSkinWeightVertexBuffer & WeightBuffer,const FMorphTargetWeightMap & ActiveMorphTargets,const TArray<float> & MorphTargetWeights,const TMap<int32,FClothSimulData> & ClothSimulUpdateData,float ClothBlendWeight,const FMatrix & WorldToLocal,const FVector & WorldScale)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351503)

<a id="sym-1351468"></a>

## CalculateBoneWeights

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.cpp, строка 49 · prototype

```
void CalculateBoneWeights(FFinalSkinVertex * DestVertex,FSkeletalMeshLODRenderData & LOD,FSkinWeightVertexBuffer & WeightBuffer,TArray<int32> InBonesOfInterest)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351506)

Комментарий исходника

```
Modify the vertex buffer to store bone weights in the UV coordinates for rendering 
@param DestVertex - already filled out vertex buffer from SkinVertices
@param LOD - LOD model corresponding to DestVertex 
@param BonesOfInterest - array of bones we want to display
```

<a id="sym-1351469"></a>

## CalculateMorphTargetWeights

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.cpp, строка 57 · prototype

```
void CalculateMorphTargetWeights(FFinalSkinVertex * DestVertex,FSkeletalMeshLODRenderData & LOD,int LODIndex,TArray<UMorphTarget * > InMorphTargetOfInterest)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351507)

Комментарий исходника

```
Modify the vertex buffer to store morph target weights in the UV coordinates for rendering
@param DestVertex - already filled out vertex buffer from SkinVertices
@param LOD - LOD model corresponding to DestVertex
@param MorphTargetOfInterest - array of morphtargets to draw
```

<a id="sym-1351470"></a>

## FSkeletalMeshObjectCPUSkin::FSkeletalMeshObjectCPUSkin

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.cpp, строка 63 · function

```
FSkeletalMeshObjectCPUSkin::FSkeletalMeshObjectCPUSkin(const USkinnedMeshComponent * InMeshComponent,FSkeletalMeshRenderData * InSkelMeshRenderData,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 63–64

```
64 Инициализирует — : FSkeletalMeshObjectCPUSkin(FSkinnedMeshSceneProxyDesc(InMeshComponent), InSkelMeshRenderData, InFeatureLevel)
64 Пустое тело функции.
```

<a id="sym-1351471"></a>

## FSkeletalMeshObjectCPUSkin::FSkeletalMeshObjectCPUSkin

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.cpp, строка 66 · function

```
FSkeletalMeshObjectCPUSkin::FSkeletalMeshObjectCPUSkin(const FSkinnedMeshSceneProxyDesc & InMeshDesc,FSkeletalMeshRenderData * InSkelMeshRenderData,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 66–82

```
67 Инициализирует — : FSkeletalMeshObject(InMeshDesc, InSkelMeshRenderData, InFeatureLevel) , DynamicData(NULL) , CachedVertexLOD(INDEX_NONE) , bRenderOverlayMaterial(false)
73 Цикл — for( int32 LODIndex=0;LODIndex < InSkelMeshRenderData->LODRenderData.Num();LODIndex++ )
75   Операция — new(LODs) FSkeletalMeshObjectLOD(InFeatureLevel, InSkelMeshRenderData,LODIndex)
78 Вызывает InitResources(InMeshDesc)
81 Записывает в bSupportsStaticRelevance значение false
```

<a id="sym-1351472"></a>

## FSkeletalMeshObjectCPUSkin::~FSkeletalMeshObjectCPUSkin

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.cpp, строка 85 · function

```
FSkeletalMeshObjectCPUSkin::~FSkeletalMeshObjectCPUSkin()
```

AST · строки 85–88

```
87 Операция — delete DynamicData
```

<a id="sym-1351473"></a>

## FSkeletalMeshObjectCPUSkin::InitResources

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.cpp, строка 90 · function

```
void FSkeletalMeshObjectCPUSkin::InitResources(const FSkinnedMeshSceneProxyDesc & InMeshDesc)
```

AST · строки 90–103

```
92 Цикл — for( int32 LODIndex=0;LODIndex < LODs.Num();LODIndex++ )
94   Объявляет — FSkeletalMeshObjectLOD& SkelLOD = LODs[LODIndex];
97   Если (SkelLOD.SkelMeshRenderData->LODRenderData[LODIndex].GetNumVertices() > 0)
99     Объявляет — const FSkelMeshComponentLODInfo* CompLODInfo = InMeshDesc.LODInfo.IsValidIndex(LODIndex) ? &InMeshDesc.LODInfo[LODIndex] : nullptr;
100     Вызывает SkelLOD.InitResources(CompLODInfo)
```

<a id="sym-1351474"></a>

## FSkeletalMeshObjectCPUSkin::ReleaseResources

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.cpp, строка 106 · function

```
void FSkeletalMeshObjectCPUSkin::ReleaseResources()
```

AST · строки 106–113

```
108 Цикл — for( int32 LODIndex=0;LODIndex < LODs.Num();LODIndex++ )
110   Объявляет — FSkeletalMeshObjectLOD& SkelLOD = LODs[LODIndex];
111   Вызывает SkelLOD.ReleaseResources()
```

<a id="sym-1351475"></a>

## FSkeletalMeshObjectCPUSkin::EnableOverlayRendering

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.cpp, строка 116 · function

```
void FSkeletalMeshObjectCPUSkin::EnableOverlayRendering(bool bEnabled,const TArray<int32> * InBonesOfInterest,const TArray<UMorphTarget * > * InMorphTargetOfInterest)
```

AST · строки 116–131

```
118 Записывает в bRenderOverlayMaterial значение bEnabled
120 Вызывает BonesOfInterest.Reset()
121 Вызывает MorphTargetOfInterest.Reset()
123 Если (InBonesOfInterest)
125   Вызывает BonesOfInterest.Append(*InBonesOfInterest)
127 Иначе
127   Если (InMorphTargetOfInterest)
129     Вызывает MorphTargetOfInterest.Append(*InMorphTargetOfInterest)
```

<a id="sym-1351476"></a>

## FSkeletalMeshObjectCPUSkin::Update

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.cpp, строка 133 · function

```
void FSkeletalMeshObjectCPUSkin::Update(int32 LODIndex,const FSkinnedMeshSceneProxyDynamicData & InDynamicData,const FPrimitiveSceneProxy * InSceneProxy,const USkinnedAsset * InSkinnedAsset,const FMorphTargetWeightMap & InActiveMorphTargets,const TArray<float> & InMorphTargetWeights,EPreviousBoneTransformUpdateMode PreviousBoneTransformUpdateMode,const FExternalMorphWeightData & InExternalMorphWeightData)
```

AST · строки 133–166

```
145 Объявляет — FDynamicSkelMeshObjectDataCPUSkin* NewDynamicData = new FDynamicSkelMeshObjectDataCPUSkin(InDynamicData, InSkinnedAsset, SkeletalMeshRenderData, LODIndex, InActiveMorphTargets, InMorphTargetWeights);
147 Объявляет — uint64 FrameNumberToPrepare = GFrameCounter;
148 Объявляет — uint32 RevisionNumber = 0;
150 Если (InSceneProxy)
152   Записывает в RevisionNumber значение InDynamicData.GetBoneTransformRevisionNumber()
157 Объявляет — FSkeletalMeshObjectCPUSkin* MeshObject = this;
158 Вызывает ENQUEUE_RENDER_COMMAND(SkelMeshObjectUpdateDataCommand)(UE::RenderCommandPipe::SkeletalMesh, [MeshObject, FrameNumberToPrepare, RevisionNumber, NewDynamicData](FRHICommandList& RHICmdList) { FScopeCycleCounter Context(MeshObject->GetStatId()); MeshObject->UpdateDynamicData_RenderThread(RHICmdList, NewDynamicData, FrameNumberToPrepare, RevisionNumber); } )
```

<a id="sym-1351477"></a>

## FSkeletalMeshObjectCPUSkin::Update::__anonb1444eea0102

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.cpp, строка 160 · function

```
FSkeletalMeshObjectCPUSkin::Update::__anonb1444eea0102(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 160–163

```
159 Захват лямбды — [MeshObject, FrameNumberToPrepare, RevisionNumber, NewDynamicData]
161 Объявляет — FScopeCycleCounter Context(MeshObject->GetStatId());
162 Вызывает MeshObject->UpdateDynamicData_RenderThread(RHICmdList, NewDynamicData, FrameNumberToPrepare, RevisionNumber)
```

<a id="sym-1351478"></a>

## FSkeletalMeshObjectCPUSkin::UpdateSkinWeightBuffer

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.cpp, строка 168 · function

```
void FSkeletalMeshObjectCPUSkin::UpdateSkinWeightBuffer(const TArrayView<const FSkelMeshComponentLODInfo> InLODInfo)
```

AST · строки 168–182

```
170 Цикл — for (int32 LODIndex = 0; LODIndex < LODs.Num(); LODIndex++)
172   Объявляет — FSkeletalMeshObjectLOD& SkelLOD = LODs[LODIndex];
175   Если (SkelLOD.SkelMeshRenderData->LODRenderData[LODIndex].GetNumVertices() > 0)
177     Объявляет — const FSkelMeshComponentLODInfo* CompLODInfo = InLODInfo.IsValidIndex(LODIndex) ? &InLODInfo[LODIndex] : nullptr;
179     Вызывает SkelLOD.UpdateSkinWeights(CompLODInfo)
```

<a id="sym-1351479"></a>

## FSkeletalMeshObjectCPUSkin::UpdateDynamicData_RenderThread

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.cpp, строка 184 · function

```
void FSkeletalMeshObjectCPUSkin::UpdateDynamicData_RenderThread(FRHICommandList & RHICmdList,FDynamicSkelMeshObjectDataCPUSkin * InDynamicData,uint64 FrameNumberToPrepare,uint32 RevisionNumber)
```

AST · строки 184–194

```
187 Операция — delete DynamicData
189 Записывает в DynamicData значение InDynamicData
190 Вызывает check(DynamicData)
193 Вызывает CacheVertices(DynamicData->LODIndex, true, RHICmdList)
```

<a id="sym-1351480"></a>

## FSkeletalMeshObjectCPUSkin::CacheVertices

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.cpp, строка 219 · function

```
void FSkeletalMeshObjectCPUSkin::CacheVertices(int32 LODIndex,bool bForce,FRHICommandList & RHICmdList) const
```

AST · строки 219–308

```
221 Вызывает SCOPE_CYCLE_COUNTER( STAT_CPUSkinUpdateRTTime)
222 Вызывает check(IsInParallelRenderingThread())
225 Объявляет — FSkeletalMeshLODRenderData& LOD = SkeletalMeshRenderData->LODRenderData[LODIndex];
228 Объявляет — const FSkeletalMeshObjectLOD& MeshLOD = LODs[LODIndex];
231 Если ( (LODIndex != CachedVertexLOD || bForce) && DynamicData && MeshLOD.StaticMeshVertexBuffer.IsValid() )
235   Объявляет — const FSkelMeshObjectLODInfo& MeshLODInfo = LODInfo[LODIndex];
238   Объявляет — FMatrix44f* ReferenceToLocal = DynamicData->ReferenceToLocal.GetData();
240   Объявляет — int32 CachedFinalVerticesNum = LOD.GetNumVertices();
241   Вызывает CachedFinalVertices.Empty(CachedFinalVerticesNum)
242   Вызывает CachedFinalVertices.AddUninitialized(CachedFinalVerticesNum)
245   Объявляет — FFinalSkinVertex* DestVertex = CachedFinalVertices.GetData();
247   Если (DestVertex)
249     Вызывает check(GIsEditor || LOD.StaticVertexBuffers.StaticMeshVertexBuffer.GetAllowCPUAccess())
250     Вызывает SCOPE_CYCLE_COUNTER(STAT_SkinningTime)
253     Если (LOD.StaticVertexBuffers.StaticMeshVertexBuffer.GetUseFullPrecisionUVs())
255       Вызывает SKIN_LOD_VERTICES(TGPUSkinVertexFloat32Uvs, LOD.StaticVertexBuffers.StaticMeshVertexBuffer.GetNumTexCoords())
257     Иначе
259       Вызывает SKIN_LOD_VERTICES(TGPUSkinVertexFloat16Uvs, LOD.StaticVertexBuffers.StaticMeshVertexBuffer.GetNumTexCoords())
262     Если (bRenderOverlayMaterial)
264       Если (MorphTargetOfInterest.Num() > 0)
267         Вызывает CalculateMorphTargetWeights(DestVertex, LOD, LODIndex, MorphTargetOfInterest)
269       Иначе
274         Вызывает CalculateBoneWeights(DestVertex, LOD, *MeshLOD.MeshObjectWeightBuffer, BonesOfInterest)
280   Записывает в CachedVertexLOD значение LODIndex
282   Вызывает check(LOD.GetNumVertices() == CachedFinalVertices.Num())
284   Цикл — for (int i = 0; i < CachedFinalVertices.Num(); i++)
286     Записывает в MeshLOD.PositionVertexBuffer.VertexPosition(i) значение CachedFinalVertices[i].Position
287     Вызывает MeshLOD.StaticMeshVertexBuffer.SetVertexTangents(i, (FVector3f)CachedFinalVertices[i].TangentX.ToFVector(), CachedFinalVertices[i].GetTangentY(), (FVector3f)CachedFinalVertices[i].TangentZ.ToFVector())
289     Цикл — for (uint32 UVIndex = 0; UVIndex < LOD.StaticVertexBuffers.StaticMeshVertexBuffer.GetNumTexCoords(); ++UVIndex)
291       Вызывает MeshLOD.StaticMeshVertexBuffer.SetVertexUV(i, UVIndex, FVector2f(CachedFinalVertices[i].TextureCoordinates[UVIndex].X, CachedFinalVertices[i].TextureCoordinates[UVIndex].Y))
295   Вызывает MeshLOD.PositionVertexBuffer.UpdateRHI(RHICmdList)
296   Вызывает MeshLOD.StaticMeshVertexBuffer.UpdateRHI(RHICmdList)
298   Объявляет — FLocalVertexFactory::FDataType Data;
299   Вызывает MeshLOD.PositionVertexBuffer.BindPositionVertexBuffer(&MeshLOD.VertexFactory, Data)
300   Вызывает MeshLOD.StaticMeshVertexBuffer.BindTangentVertexBuffer(&MeshLOD.VertexFactory, Data)
301   Вызывает MeshLOD.StaticMeshVertexBuffer.BindPackedTexCoordVertexBuffer(&MeshLOD.VertexFactory, Data, MAX_TEXCOORDS)
302   Вызывает MeshLOD.StaticMeshVertexBuffer.BindLightMapVertexBuffer(&MeshLOD.VertexFactory, Data, 0)
303   Вызывает MeshLOD.MeshObjectColorBuffer->BindColorVertexBuffer(&MeshLOD.VertexFactory, Data)
305   Вызывает MeshLOD.VertexFactory.SetData(RHICmdList, Data)
306   Вызывает MeshLOD.VertexFactory.InitResource(RHICmdList)
```

<a id="sym-1351481"></a>

## FSkeletalMeshObjectCPUSkin::GetSkinVertexFactory

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.cpp, строка 310 · function

```
const FVertexFactory * FSkeletalMeshObjectCPUSkin::GetSkinVertexFactory(const FSceneView * View,int32 LODIndex,int32 ChunkIdx,ESkinVertexFactoryMode VFMode) const
```

Возвращает результат GetStaticSkinVertexFactory с аргументами LODIndex, ChunkIdx, VFMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–313

```
312 Возвращает GetStaticSkinVertexFactory(LODIndex, ChunkIdx, VFMode)
```

<a id="sym-1351482"></a>

## FSkeletalMeshObjectCPUSkin::GetStaticSkinVertexFactory

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.cpp, строка 315 · function

```
const FVertexFactory * FSkeletalMeshObjectCPUSkin::GetStaticSkinVertexFactory(int32 LODIndex,int32 ChunkIdx,ESkinVertexFactoryMode VFMode) const
```

AST · строки 315–319

```
317 Вызывает check( LODs.IsValidIndex(LODIndex) )
318 Возвращает &LODs[LODIndex].VertexFactory
```

<a id="sym-1351483"></a>

## FSkeletalMeshObjectCPUSkin::FSkeletalMeshObjectLOD::InitResources

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.cpp, строка 324 · function

```
void FSkeletalMeshObjectCPUSkin::FSkeletalMeshObjectLOD::InitResources(const FSkelMeshComponentLODInfo * CompLODInfo)
```

Границы Ctags · строки 324–423

```
326 Вызывает check(SkelMeshRenderData)
327 Вызывает check(SkelMeshRenderData->LODRenderData.IsValidIndex(LODIndex))
330 Объявляет — FSkeletalMeshLODRenderData& LODData = SkelMeshRenderData->LODRenderData[LODIndex];
331 Записывает в MeshObjectWeightBuffer значение FSkeletalMeshObject::GetSkinWeightVertexBuffer(LODData, CompLODInfo)
332 Записывает в MeshObjectColorBuffer значение FSkeletalMeshObject::GetColorVertexBuffer(LODData, CompLODInfo)
334 Объявляет — const FStaticMeshVertexBuffer& SrcVertexBuf = LODData.StaticVertexBuffers.StaticMeshVertexBuffer;
335 Вызывает PositionVertexBuffer.Init(LODData.StaticVertexBuffers.PositionVertexBuffer)
336 Вызывает StaticMeshVertexBuffer.Init(SrcVertexBuf.GetNumVertices(), MAX_TEXCOORDS)
338 Цикл — for (uint32 i = 0; i < SrcVertexBuf.GetNumVertices(); i++)
340   Вызывает StaticMeshVertexBuffer.SetVertexTangents(i, SrcVertexBuf.VertexTangentX(i), SrcVertexBuf.VertexTangentY(i), SrcVertexBuf.VertexTangentZ(i))
341   Вызывает StaticMeshVertexBuffer.SetVertexUV(i, 0, SrcVertexBuf.GetVertexUV(i, 0))
344 Вызывает BeginInitResource(&PositionVertexBuffer, &UE::RenderCommandPipe::SkeletalMesh)
345 Вызывает BeginInitResource(&StaticMeshVertexBuffer, &UE::RenderCommandPipe::SkeletalMesh)
347 Объявляет — FSkeletalMeshObjectCPUSkin::FSkeletalMeshObjectLOD* Self = this;
348 Объявляет — FLocalVertexFactory* VertexFactoryPtr = &VertexFactory;
350 Вызывает ENQUEUE_RENDER_COMMAND(InitSkeletalMeshCPUSkinVertexFactory)(UE::RenderCommandPipe::SkeletalMesh, [VertexFactoryPtr, Self](FRHICommandListBase& RHICmdList) { FLocalVertexFactory::FDataType Data; Self->PositionVertexBuffer.BindPositionVertexBuffer(VertexFactoryPtr, Data); Self->StaticMeshVertexBuffer.BindTangentVertexBuffer(VertexFactoryPtr, Data); Self->StaticMeshVertexBuffer.BindPackedTexCoordVertexBuffer(VertexFactoryPtr, Data, MAX_TEXCOORDS); Self->StaticMeshVertexBuffer.BindLightMapVertexBuffer(VertexFactoryPtr, Data, 0); Self->MeshObjectColorBuffer->BindColorVertexBuffer(VertexFactoryPtr, Data); VertexFactoryPtr->SetData(RHICmdList, Data); VertexFactoryPtr->InitResource(RHICmdList); })
365 Ветка препроцессора — #if RHI_RAYTRACING
366   Если (IsRayTracingEnabled() && SkelMeshRenderData->bSupportRayTracing)
368     Вызывает check(SkelMeshRenderData)
369     Вызывает check(SkelMeshRenderData->LODRenderData.IsValidIndex(LODIndex))
370     Объявляет — FSkeletalMeshLODRenderData& LODModel = SkelMeshRenderData->LODRenderData[LODIndex];
371     Объявляет — FBufferRHIRef VertexBufferRHI = LODModel.StaticVertexBuffers.PositionVertexBuffer.VertexBufferRHI;
372     Объявляет — FBufferRHIRef IndexBufferRHI = LODModel.MultiSizeIndexContainer.GetIndexBuffer()->IndexBufferRHI;
373     Объявляет — uint32 VertexBufferNumVertices = LODModel.StaticVertexBuffers.PositionVertexBuffer.GetNumVertices();
374     Объявляет — uint32 VertexBufferStride = LODModel.StaticVertexBuffers.PositionVertexBuffer.GetStride();
376     Объявляет — uint32 TrianglesCount = 0;
377     Цикл — for (int32 SectionIndex = 0; SectionIndex < LODModel.RenderSections.Num(); SectionIndex++)
379       Объявляет — const FSkelMeshRenderSection& Section = LODModel.RenderSections[SectionIndex];
380       Обновляет TrianglesCount операцией += с Section.NumTriangles
383     Объявляет — TArray<FSkelMeshRenderSection>* RenderSections = &LODModel.RenderSections;
384     Вызывает ENQUEUE_RENDER_COMMAND(InitSkeletalRenderCPUSkinRayTracingGeometry)(UE::RenderCommandPipe::SkeletalMesh, [this, VertexBufferRHI, IndexBufferRHI, VertexBufferNumVertices, VertexBufferStride, TrianglesCount, RenderSections, &SourceGeometry = LODModel.SourceRayTracingGeometry](FRHICommandListBase& RHICmdList) { FRayTracingGeometryInitializer Initializer; static const FName DebugName("FSkeletalMeshObjectCPUSkin"); static int32 DebugNumber = 0; Initializer.DebugName = FDebugName(DebugName, DebugNumber++); Initializer.IndexBuffer = IndexBufferRHI; Initializer.TotalPrimitiveCount = TrianglesCount; Initializer.GeometryType = RTGT_Triangles; Initializer.bFastBuild = true; TArray<FRayTracingGeometrySegment> GeometrySections; GeometrySections.Reserve(RenderSections->Num()); for (const FSkelMeshRenderSection& Section : *RenderSections) { FRayTracingGeometrySegment Segment; Segment.VertexBuffer = VertexBufferRHI; Segment.VertexBufferStride = VertexBufferStride; Segment.VertexBufferOffset = 0; Segment.VertexBufferElementType = VET_Float3; Segment.MaxVertices = VertexBufferNumVertices; Segment.FirstPrimitive = Section.BaseIndex / 3; Segment.NumPrimitives = Section.NumTriangles; Segment.bEnabled = !Section.bDisabled && Section.bVisibleInRayTracing; GeometrySections.Add(Segment); } Initializer.Segments = GeometrySections; Initializer.SourceGeometry = SourceGeometry.GetRHI(); RayTracingGeometry.SetInitializer(Initializer); RayTracingGeometry.InitResource(RHICmdList); } )
422 Записывает в bResourcesInitialized значение true
```

<a id="sym-1351484"></a>

## FSkeletalMeshObjectCPUSkin::FSkeletalMeshObjectLOD::InitResources::__anonb1444eea0202

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.cpp, строка 352 · function

```
FSkeletalMeshObjectCPUSkin::FSkeletalMeshObjectLOD::InitResources::__anonb1444eea0202(FRHICommandListBase& RHICmdList)
```

Лямбда AST · строки 352–363

```
351 Захват лямбды — [VertexFactoryPtr, Self]
353 Объявляет — FLocalVertexFactory::FDataType Data;
355 Вызывает Self->PositionVertexBuffer.BindPositionVertexBuffer(VertexFactoryPtr, Data)
356 Вызывает Self->StaticMeshVertexBuffer.BindTangentVertexBuffer(VertexFactoryPtr, Data)
357 Вызывает Self->StaticMeshVertexBuffer.BindPackedTexCoordVertexBuffer(VertexFactoryPtr, Data, MAX_TEXCOORDS)
358 Вызывает Self->StaticMeshVertexBuffer.BindLightMapVertexBuffer(VertexFactoryPtr, Data, 0)
359 Вызывает Self->MeshObjectColorBuffer->BindColorVertexBuffer(VertexFactoryPtr, Data)
361 Вызывает VertexFactoryPtr->SetData(RHICmdList, Data)
362 Вызывает VertexFactoryPtr->InitResource(RHICmdList)
```

<a id="sym-1351485"></a>

## FSkeletalMeshObjectCPUSkin::FSkeletalMeshObjectLOD::InitResources::__anonb1444eea0302

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.cpp, строка 386 · function

```
FSkeletalMeshObjectCPUSkin::FSkeletalMeshObjectLOD::InitResources::__anonb1444eea0302(FRHICommandListBase& RHICmdList)
```

Лямбда AST · строки 386–417

```
385 Захват лямбды — [this, VertexBufferRHI, IndexBufferRHI, VertexBufferNumVertices, VertexBufferStride, TrianglesCount, RenderSections, &SourceGeometry = LODModel.SourceRayTracingGeometry]
387 Объявляет — FRayTracingGeometryInitializer Initializer;
388 Объявляет — static const FName DebugName("FSkeletalMeshObjectCPUSkin");
389 Объявляет — static int32 DebugNumber = 0;
390 Записывает в Initializer.DebugName значение FDebugName(DebugName, DebugNumber++)
391 Записывает в Initializer.IndexBuffer значение IndexBufferRHI
392 Записывает в Initializer.TotalPrimitiveCount значение TrianglesCount
393 Записывает в Initializer.GeometryType значение RTGT_Triangles
394 Записывает в Initializer.bFastBuild значение true
396 Объявляет — TArray<FRayTracingGeometrySegment> GeometrySections;
397 Вызывает GeometrySections.Reserve(RenderSections->Num())
399 Перебор — for (const FSkelMeshRenderSection& Section : *RenderSections)
401   Объявляет — FRayTracingGeometrySegment Segment;
402   Записывает в Segment.VertexBuffer значение VertexBufferRHI
403   Записывает в Segment.VertexBufferStride значение VertexBufferStride
404   Записывает в Segment.VertexBufferOffset значение 0
405   Записывает в Segment.VertexBufferElementType значение VET_Float3
406   Записывает в Segment.MaxVertices значение VertexBufferNumVertices
407   Записывает в Segment.FirstPrimitive значение Section.BaseIndex / 3
408   Записывает в Segment.NumPrimitives значение Section.NumTriangles
409   Записывает в Segment.bEnabled значение !Section.bDisabled && Section.bVisibleInRayTracing
410   Вызывает GeometrySections.Add(Segment)
412 Записывает в Initializer.Segments значение GeometrySections
413 Записывает в Initializer.SourceGeometry значение SourceGeometry.GetRHI()
415 Вызывает RayTracingGeometry.SetInitializer(Initializer)
416 Вызывает RayTracingGeometry.InitResource(RHICmdList)
```

<a id="sym-1351486"></a>

## FSkeletalMeshObjectCPUSkin::FSkeletalMeshObjectLOD::UpdateSkinWeights

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.cpp, строка 425 · function

```
void FSkeletalMeshObjectCPUSkin::FSkeletalMeshObjectLOD::UpdateSkinWeights(const FSkelMeshComponentLODInfo * CompLODInfo)
```

Границы Ctags · строки 425–433

```
427 Вызывает check(SkelMeshRenderData)
428 Вызывает check(SkelMeshRenderData->LODRenderData.IsValidIndex(LODIndex))
431 Объявляет — FSkeletalMeshLODRenderData& LODData = SkelMeshRenderData->LODRenderData[LODIndex];
432 Записывает в MeshObjectWeightBuffer значение FSkeletalMeshObject::GetSkinWeightVertexBuffer(LODData, CompLODInfo)
```

<a id="sym-1351487"></a>

## FSkeletalMeshObjectCPUSkin::FSkeletalMeshObjectLOD::ReleaseResources

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.cpp, строка 438 · function

```
void FSkeletalMeshObjectCPUSkin::FSkeletalMeshObjectLOD::ReleaseResources()
```

Границы Ctags · строки 438–449

```
440 Вызывает BeginReleaseResource(&VertexFactory, &UE::RenderCommandPipe::SkeletalMesh)
441 Вызывает BeginReleaseResource(&PositionVertexBuffer, &UE::RenderCommandPipe::SkeletalMesh)
442 Вызывает BeginReleaseResource(&StaticMeshVertexBuffer, &UE::RenderCommandPipe::SkeletalMesh)
444 Ветка препроцессора — #if RHI_RAYTRACING
445   Вызывает BeginReleaseResource(&RayTracingGeometry, &UE::RenderCommandPipe::SkeletalMesh)
448 Записывает в bResourcesInitialized значение false
```

<a id="sym-1351488"></a>

## FSkeletalMeshObjectCPUSkin::GetComponentSpaceTransforms

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.cpp, строка 451 · function

```
TArray<FTransform> * FSkeletalMeshObjectCPUSkin::GetComponentSpaceTransforms() const
```

AST с фрагментами · строки 451–463

```
453 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
454   Если (DynamicData)
456     Возвращает &(DynamicData->MeshComponentSpaceTransforms)
458   Фрагмент с неоднозначным синтаксисом — else
461 Возвращает NULL
```

<a id="sym-1351489"></a>

## FSkeletalMeshObjectCPUSkin::GetReferenceToLocalMatrices

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.cpp, строка 465 · function

```
TConstArrayView<FMatrix44f> FSkeletalMeshObjectCPUSkin::GetReferenceToLocalMatrices() const
```

AST · строки 465–468

```
467 Возвращает DynamicData->ReferenceToLocal
```

<a id="sym-1351490"></a>

## FSkeletalMeshObjectCPUSkin::DrawVertexElements

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.cpp, строка 470 · function

```
void FSkeletalMeshObjectCPUSkin::DrawVertexElements(FPrimitiveDrawInterface * PDI,const FMatrix & ToWorldSpace,bool bDrawNormals,bool bDrawTangents,bool bDrawBinormals) const
```

AST · строки 470–503

```
472 Объявляет — uint32 NumIndices = CachedFinalVertices.Num();
474 Объявляет — FMatrix LocalToWorldInverseTranspose = ToWorldSpace.InverseFast().GetTransposed();
476 Цикл — for (uint32 i = 0; i < NumIndices; i++)
478   Объявляет — FFinalSkinVertex& Vert = CachedFinalVertices[i];
480   Объявляет — const FVector WorldPos = ToWorldSpace.TransformPosition( FVector(Vert.Position) );
482   Объявляет — const FVector Normal = Vert.TangentZ.ToFVector();
483   Объявляет — const FVector Tangent = Vert.TangentX.ToFVector();
484   Объявляет — const FVector Binormal = FVector(Normal) ^ FVector(Tangent);
486   Объявляет — const float Len = 1.0f;
488   Если ( bDrawNormals )
490     Вызывает PDI->DrawLine( WorldPos, WorldPos+LocalToWorldInverseTranspose.TransformVector( (FVector)(Normal) ).GetSafeNormal() * Len, FLinearColor( 0.0f, 1.0f, 0.0f), SDPG_World )
493   Если ( bDrawTangents )
495     Вызывает PDI->DrawLine( WorldPos, WorldPos+LocalToWorldInverseTranspose.TransformVector( Tangent ).GetSafeNormal() * Len, FLinearColor( 1.0f, 0.0f, 0.0f), SDPG_World )
498   Если ( bDrawBinormals )
500     Вызывает PDI->DrawLine( WorldPos, WorldPos+LocalToWorldInverseTranspose.TransformVector( Binormal ).GetSafeNormal() * Len, FLinearColor( 0.0f, 0.0f, 1.0f), SDPG_World )
```

<a id="sym-1351491"></a>

## FDynamicSkelMeshObjectDataCPUSkin::FDynamicSkelMeshObjectDataCPUSkin

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.cpp, строка 509 · function

```
FDynamicSkelMeshObjectDataCPUSkin::FDynamicSkelMeshObjectDataCPUSkin(const FSkinnedMeshSceneProxyDynamicData & InDynamicData,const USkinnedAsset * InSkinnedAsset,FSkeletalMeshRenderData * InSkelMeshRenderData,int32 InLODIndex,const FMorphTargetWeightMap & InActiveMorphTargets,const TArrayView<const float> & InMorphTargetWeights)
```

AST · строки 509–557

```
516 Инициализирует — : LODIndex(InLODIndex) , ActiveMorphTargets(InActiveMorphTargets) , MorphTargetWeights(InMorphTargetWeights) , ClothBlendWeight(0.0f)
521 Если (InDynamicData.bUseReferenceToLocalMatrices)
523   Записывает в ReferenceToLocal значение InDynamicData.ReferenceToLocalMatrices
525 Иначе
527   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
528     Записывает в MeshComponentSpaceTransforms значение InDynamicData.GetComponentSpaceTransforms()
530     Объявляет — const bool bCalculateComponentSpaceTransformsFromLeader = MeshComponentSpaceTransforms.IsEmpty();
531     Объявляет — TArray<FTransform>* const LeaderBoneMappedMeshComponentSpaceTransforms = bCalculateComponentSpaceTransformsFromLeader ? &MeshComponentSpaceTransforms : nullptr;
532     Ветка препроцессора — #else
533       Объявляет — TArray<FTransform>* const LeaderBoneMappedMeshComponentSpaceTransforms = nullptr;
536   Вызывает UpdateRefToLocalMatrices( ReferenceToLocal, InDynamicData, InSkinnedAsset, InSkelMeshRenderData, LODIndex, nullptr, LeaderBoneMappedMeshComponentSpaceTransforms )
540 Объявляет — FMatrix LocalToWorld;
541 Если (const IClothSimulationDataProvider* Provider = InDynamicData.GetClothSimulationDataProvider())
543   Вызывает Provider->GetUpdateClothSimulationData_AnyThread(ClothSimulUpdateData, LocalToWorld, ClothBlendWeight)
545 Иначе
547   Вызывает ClothSimulUpdateData.Reset()
548   Записывает в LocalToWorld значение FMatrix::Identity
549   Записывает в ClothBlendWeight значение 0.f
552 Записывает в WorldToLocal значение LocalToWorld.InverseFast()
553 Если (!IsSkeletalMeshClothBlendEnabled())
555   Записывает в ClothBlendWeight значение 0.f
```

<a id="sym-1351492"></a>

## FDynamicSkelMeshObjectDataCPUSkin::~FDynamicSkelMeshObjectDataCPUSkin

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.cpp, строка 559 · prototype

```
FDynamicSkelMeshObjectDataCPUSkin::~FDynamicSkelMeshObjectDataCPUSkin()
```

Явное объявление · строки 559–559

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1351493"></a>

## InitEvalInfos

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.cpp, строка 580 · function

```
uint32 InitEvalInfos(const FMorphTargetWeightMap & InActiveMorphTargets,const TArray<float> & MorphTargetWeights,int32 LODIndex,TArray<FMorphTargetInfo> & OutEvalInfos)
```

AST · строки 580–609

```
582 Объявляет — uint32 NumValidMorphTargets=0;
584 Объявляет — const float MorphTargetMaxBlendWeight = UE::SkeletalRender::Settings::GetMorphTargetMaxBlendWeight();
586 Перебор — for(const TTuple<const UMorphTarget*, int32>& MorphItem: InActiveMorphTargets)
588   Объявляет — FMorphTargetInfo NewInfo;
589   Объявляет — const UMorphTarget* MorphTarget = MorphItem.Key;
590   Объявляет — const int32 WeightIndex = MorphItem.Value;
592   Объявляет — const float ActiveMorphAbsVertexWeight = FMath::Abs(MorphTargetWeights[WeightIndex]);
594   Если ( MorphTarget != nullptr && ActiveMorphAbsVertexWeight >= MinMorphTargetBlendWeight && ActiveMorphAbsVertexWeight <= MorphTargetMaxBlendWeight && MorphItem.Key->HasDataForLOD(LODIndex) )
600     Записывает в NewInfo.WeightIndex значение WeightIndex
601     Записывает в NewInfo.VertexDeltaIterator значение MorphTarget->GetDeltaIteratorForLOD(LODIndex)
603     Операция — NumValidMorphTargets++
606   Вызывает OutEvalInfos.Add(NewInfo)
608 Возвращает NumValidMorphTargets
```

<a id="sym-1351494"></a>

## TermEvalInfos

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.cpp, строка 612 · function

```
void TermEvalInfos(TArray<FMorphTargetInfo> & EvalInfos)
```

Передаёт управление EvalInfos.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 612–615

```
614 Вызывает EvalInfos.Empty()
```

<a id="sym-1351495"></a>

## RebuildTangentBasis

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.cpp, строка 621 · function

```
void RebuildTangentBasis(VertexType & DestVertex)
```

AST · строки 621–630

```
625 Объявляет — FVector Tangent = DestVertex.TangentX.ToFVector();
626 Объявляет — FVector Normal = DestVertex.TangentZ.ToFVector();
627 Записывает в Tangent значение Tangent - ((Tangent | Normal) * Normal)
628 Вызывает Tangent.Normalize()
629 Записывает в DestVertex.TangentX значение Tangent
```

<a id="sym-1351496"></a>

## ApplyMorphBlend

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.cpp, строка 636 · function

```
void ApplyMorphBlend(VertexType & DestVertex,const FMorphTargetDelta & SrcMorph,float Weight)
```

AST · строки 636–650

```
639 Обновляет DestVertex.Position операцией += с SrcMorph.PositionDelta * Weight
642 Объявляет — int8 W = DestVertex.TangentZ.Vector.W;
644 Объявляет — FVector TanZ = DestVertex.TangentZ.ToFVector();
647 Записывает в DestVertex.TangentZ значение (TanZ + FVector(SrcMorph.TangentZDelta * FMath::Min(Weight,1.0f))).GetUnsafeNormal()
649 Записывает в DestVertex.TangentZ.Vector.W значение W
```

<a id="sym-1351497"></a>

## UpdateMorphedVertex

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.cpp, строка 656 · function

```
void UpdateMorphedVertex(VertexType & MorphedVertex,const VertexType & SrcVertex,int32 CurBaseVertIdx,int32 LODIndex,TArray<FMorphTargetInfo> & EvalInfos,const TArray<float> & MorphWeights)
```

AST · строки 656–674

```
658 Записывает в MorphedVertex значение SrcVertex
661 Цикл — for( int32 MorphIdx=0; MorphIdx < EvalInfos.Num(); MorphIdx++ )
663   Объявляет — FMorphTargetInfo& Info = EvalInfos[MorphIdx];
665   Если (!Info.VertexDeltaIterator.AtEnd() && Info.VertexDeltaIterator->SourceIdx == CurBaseVertIdx)
667     Вызывает ApplyMorphBlend(MorphedVertex, *Info.VertexDeltaIterator, MorphWeights[Info.WeightIndex])
668     Операция — ++Info.VertexDeltaIterator
673 Вызывает RebuildTangentBasis( MorphedVertex )
```

<a id="sym-1351498"></a>

## SkinVertexSection

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.cpp, строка 690 · function

```
void SkinVertexSection(FFinalSkinVertex * & DestVertex,TArray<FMorphTargetInfo> & MorphEvalInfos,const TArray<float> & MorphWeights,const FSkelMeshRenderSection & Section,const FSkeletalMeshLODRenderData & LOD,FSkinWeightVertexBuffer & WeightBuffer,int32 VertexBufferBaseIndex,uint32 NumValidMorphs,int32 & CurBaseVertIdx,int32 LODIndex,const FMatrix44f * RESTRICT ReferenceToLocal,const FClothSimulData * ClothSimData,float ClothBlendWeight,const FMatrix & WorldToLocal,const FVector & WorldScaleAbs)
```

AST с фрагментами · строки 690–1014

```
707 Объявляет — static constexpr VectorRegister VECTOR_INV_65535 = MakeVectorRegisterDoubleConstant(1.0 / 65535, 1.0 / 65535, 1.0 / 65535, 1.0 / 65535);
711 Объявляет — VertexType VertexCopy;
714 Объявляет — const FBoneIndexType* BoneMap = Section.BoneMap.GetData();
715 Вызывает FPlatformMisc::Prefetch( BoneMap )
716 Вызывает FPlatformMisc::Prefetch( BoneMap, PLATFORM_CACHE_LINE_SIZE )
718 Объявляет — const int32 MaxSectionBoneInfluences = WeightBuffer.GetMaxBoneInfluences();
719 Объявляет — const bool bLODUsesCloth = LOD.HasClothData() && ClothSimData != nullptr && ClothBlendWeight > 0.0f;
720 Объявляет — const int32 NumSoftVertices = Section.GetNumVertices();
721 Если (NumSoftVertices > 0)
723   Вызывает INC_DWORD_STAT_BY(STAT_CPUSkinVertices,NumSoftVertices)
724   Цикл — for(int32 VertexIndex = VertexBufferBaseIndex;VertexIndex < NumSoftVertices;VertexIndex++,DestVertex++)
726     Объявляет — const int32 VertexBufferIndex = Section.GetVertexBufferIndex() + VertexIndex;
728     Объявляет — VertexType SrcSoftVertex;
729     Объявляет — const FVector& VertexPosition = (FVector)LOD.StaticVertexBuffers.PositionVertexBuffer.VertexPosition(VertexBufferIndex);
730     Вызывает FPlatformMisc::Prefetch(&VertexPosition, PLATFORM_CACHE_LINE_SIZE)
732     Записывает в SrcSoftVertex.Position значение (FVector3f)VertexPosition
733     Записывает в SrcSoftVertex.TangentX значение LOD.StaticVertexBuffers.StaticMeshVertexBuffer.VertexTangentX(VertexBufferIndex)
734     Записывает в SrcSoftVertex.TangentZ значение LOD.StaticVertexBuffers.StaticMeshVertexBuffer.VertexTangentZ(VertexBufferIndex)
735     Цикл — for (uint32 j = 0; j < VertexType::NumTexCoords; j++)
737       Записывает в SrcSoftVertex.UVs[j] значение LOD.StaticVertexBuffers.StaticMeshVertexBuffer.GetVertexUV_Typed<VertexType::StaticMeshVertexUVType>(VertexBufferIndex, j)
740     Объявляет — VertexType* MorphedVertex = &SrcSoftVertex;
742     Объявляет — FSkinWeightInfo SrcWeights = WeightBuffer.GetVertexSkinWeights(VertexBufferIndex);
744     Если ( NumValidMorphs )
746       Записывает в MorphedVertex значение &VertexCopy
747       Вызывает UpdateMorphedVertex<VertexType>( *MorphedVertex, SrcSoftVertex, CurBaseVertIdx, LODIndex, MorphEvalInfos, MorphWeights)
750     Объявляет — const FMeshToMeshVertData* ClothVertData = nullptr;
751     Если (bLODUsesCloth)
753       Объявляет — constexpr int32 ClothLODBias = 0;
754       Записывает в ClothVertData значение &Section.ClothMappingDataLODs[ClothLODBias][VertexIndex]
755       Вызывает FPlatformMisc::Prefetch(ClothVertData, PLATFORM_CACHE_LINE_SIZE)
758     Объявляет — const FBoneIndexType* RESTRICT BoneIndices = SrcWeights.InfluenceBones;
759     Объявляет — const uint16* RESTRICT BoneWeights = SrcWeights.InfluenceWeights;
761     Объявляет — static VectorRegister SrcNormals[3];
762     Объявляет — VectorRegister DstNormals[3];
763     Записывает в SrcNormals[0] значение VectorLoadFloat3_W1( &MorphedVertex->Position)
764     Записывает в SrcNormals[1] значение Unpack3( &MorphedVertex->TangentX.Vector.Packed )
765     Записывает в SrcNormals[2] значение Unpack4( &MorphedVertex->TangentZ.Vector.Packed )
766     Объявляет — VectorRegister Weights = VectorMultiply( VectorLoadURGBA16N(BoneWeights), VECTOR_INV_65535 );
767     Объявляет — VectorRegister ExtraWeights = MakeVectorRegister(0.f, 0.f, 0.f, 0.f);
768     Объявляет — VectorRegister ExtraWeights2 = MakeVectorRegister(0.f, 0.f, 0.f, 0.f);
769     Если (MaxSectionBoneInfluences > 4)
771       Записывает в ExtraWeights значение VectorMultiply( VectorLoadURGBA16N(&BoneWeights[MAX_INFLUENCES_PER_STREAM]), VECTOR_INV_65535 )
773     Если (MaxSectionBoneInfluences > 8)
775       Записывает в ExtraWeights2 значение VectorMultiply(VectorLoadURGBA16N(&BoneWeights[EXTRA_BONE_INFLUENCES]), VECTOR_INV_65535)
777     Вызывает VectorResetFloatRegisters()
779     Объявляет — const FMatrix44f BoneMatrix0 = ReferenceToLocal[BoneMap[BoneIndices[INFLUENCE_0]]];
780     Объявляет — VectorRegister Weight0 = VectorReplicate( Weights, INFLUENCE_0 );
781     Объявляет — VectorRegister M00 = VectorMultiply( VectorLoadAligned( &BoneMatrix0.M[0][0] ), Weight0 );
782     Объявляет — VectorRegister M10 = VectorMultiply( VectorLoadAligned( &BoneMatrix0.M[1][0] ), Weight0 );
783     Объявляет — VectorRegister M20 = VectorMultiply( VectorLoadAligned( &BoneMatrix0.M[2][0] ), Weight0 );
784     Объявляет — VectorRegister M30 = VectorMultiply( VectorLoadAligned( &BoneMatrix0.M[3][0] ), Weight0 );
786     Если (MaxSectionBoneInfluences > 1 )
788       Объявляет — const FMatrix44f BoneMatrix1 = ReferenceToLocal[BoneMap[BoneIndices[INFLUENCE_1]]];
789       Объявляет — VectorRegister Weight1 = VectorReplicate( Weights, INFLUENCE_1 );
790       Записывает в M00 значение VectorMultiplyAdd( VectorLoadAligned( &BoneMatrix1.M[0][0] ), Weight1, M00 )
791       Записывает в M10 значение VectorMultiplyAdd( VectorLoadAligned( &BoneMatrix1.M[1][0] ), Weight1, M10 )
792       Записывает в M20 значение VectorMultiplyAdd( VectorLoadAligned( &BoneMatrix1.M[2][0] ), Weight1, M20 )
793       Записывает в M30 значение VectorMultiplyAdd( VectorLoadAligned( &BoneMatrix1.M[3][0] ), Weight1, M30 )
795       Если (MaxSectionBoneInfluences > 2 )
797         Объявляет — const FMatrix44f BoneMatrix2 = ReferenceToLocal[BoneMap[BoneIndices[INFLUENCE_2]]];
798         Объявляет — VectorRegister Weight2 = VectorReplicate( Weights, INFLUENCE_2 );
799         Записывает в M00 значение VectorMultiplyAdd( VectorLoadAligned( &BoneMatrix2.M[0][0] ), Weight2, M00 )
800         Записывает в M10 значение VectorMultiplyAdd( VectorLoadAligned( &BoneMatrix2.M[1][0] ), Weight2, M10 )
801         Записывает в M20 значение VectorMultiplyAdd( VectorLoadAligned( &BoneMatrix2.M[2][0] ), Weight2, M20 )
802         Записывает в M30 значение VectorMultiplyAdd( VectorLoadAligned( &BoneMatrix2.M[3][0] ), Weight2, M30 )
804         Если (MaxSectionBoneInfluences > 3 )
806           Объявляет — const FMatrix44f BoneMatrix3 = ReferenceToLocal[BoneMap[BoneIndices[INFLUENCE_3]]];
807           Объявляет — VectorRegister Weight3 = VectorReplicate( Weights, INFLUENCE_3 );
808           Записывает в M00 значение VectorMultiplyAdd( VectorLoadAligned( &BoneMatrix3.M[0][0] ), Weight3, M00 )
809           Записывает в M10 значение VectorMultiplyAdd( VectorLoadAligned( &BoneMatrix3.M[1][0] ), Weight3, M10 )
810           Записывает в M20 значение VectorMultiplyAdd( VectorLoadAligned( &BoneMatrix3.M[2][0] ), Weight3, M20 )
811           Записывает в M30 значение VectorMultiplyAdd( VectorLoadAligned( &BoneMatrix3.M[3][0] ), Weight3, M30 )
814         Если (MaxSectionBoneInfluences > 4)
816           Объявляет — const FMatrix44f BoneMatrix4 = ReferenceToLocal[BoneMap[BoneIndices[INFLUENCE_4]]];
817           Объявляет — VectorRegister Weight4 = VectorReplicate( ExtraWeights, INFLUENCE_4 - INFLUENCE_4 );
818           Записывает в M00 значение VectorMultiplyAdd( VectorLoadAligned( &BoneMatrix4.M[0][0] ), Weight4, M00 )
819           Записывает в M10 значение VectorMultiplyAdd( VectorLoadAligned( &BoneMatrix4.M[1][0] ), Weight4, M10 )
820           Записывает в M20 значение VectorMultiplyAdd( VectorLoadAligned( &BoneMatrix4.M[2][0] ), Weight4, M20 )
821           Записывает в M30 значение VectorMultiplyAdd( VectorLoadAligned( &BoneMatrix4.M[3][0] ), Weight4, M30 )
823           Если (MaxSectionBoneInfluences > 5)
825             Объявляет — const FMatrix44f BoneMatrix5 = ReferenceToLocal[BoneMap[BoneIndices[INFLUENCE_5]]];
826             Объявляет — VectorRegister Weight5 = VectorReplicate( ExtraWeights, INFLUENCE_5 - INFLUENCE_4 );
827             Записывает в M00 значение VectorMultiplyAdd( VectorLoadAligned( &BoneMatrix5.M[0][0] ), Weight5, M00 )
828             Записывает в M10 значение VectorMultiplyAdd( VectorLoadAligned( &BoneMatrix5.M[1][0] ), Weight5, M10 )
829             Записывает в M20 значение VectorMultiplyAdd( VectorLoadAligned( &BoneMatrix5.M[2][0] ), Weight5, M20 )
830             Записывает в M30 значение VectorMultiplyAdd( VectorLoadAligned( &BoneMatrix5.M[3][0] ), Weight5, M30 )
832             Если (MaxSectionBoneInfluences > 6)
834               Объявляет — const FMatrix44f BoneMatrix6 = ReferenceToLocal[BoneMap[BoneIndices[INFLUENCE_6]]];
835               Объявляет — VectorRegister Weight6 = VectorReplicate( ExtraWeights, INFLUENCE_6 - INFLUENCE_4 );
836               Записывает в M00 значение VectorMultiplyAdd( VectorLoadAligned( &BoneMatrix6.M[0][0] ), Weight6, M00 )
837               Записывает в M10 значение VectorMultiplyAdd( VectorLoadAligned( &BoneMatrix6.M[1][0] ), Weight6, M10 )
838               Записывает в M20 значение VectorMultiplyAdd( VectorLoadAligned( &BoneMatrix6.M[2][0] ), Weight6, M20 )
839               Записывает в M30 значение VectorMultiplyAdd( VectorLoadAligned( &BoneMatrix6.M[3][0] ), Weight6, M30 )
841               Если (MaxSectionBoneInfluences > 7)
843                 Объявляет — const FMatrix44f BoneMatrix7 = ReferenceToLocal[BoneMap[BoneIndices[INFLUENCE_7]]];
844                 Объявляет — VectorRegister Weight7 = VectorReplicate( ExtraWeights, INFLUENCE_7 - INFLUENCE_4 );
845                 Записывает в M00 значение VectorMultiplyAdd( VectorLoadAligned( &BoneMatrix7.M[0][0] ), Weight7, M00 )
846                 Записывает в M10 значение VectorMultiplyAdd( VectorLoadAligned( &BoneMatrix7.M[1][0] ), Weight7, M10 )
847                 Записывает в M20 значение VectorMultiplyAdd( VectorLoadAligned( &BoneMatrix7.M[2][0] ), Weight7, M20 )
848                 Записывает в M30 значение VectorMultiplyAdd( VectorLoadAligned( &BoneMatrix7.M[3][0] ), Weight7, M30 )
850                 Если (MaxSectionBoneInfluences > 8)
852                   Объявляет — const FMatrix44f BoneMatrix8 = ReferenceToLocal[BoneMap[BoneIndices[INFLUENCE_8]]];
853                   Объявляет — VectorRegister Weight8 = VectorReplicate( ExtraWeights2, INFLUENCE_8 - INFLUENCE_8 );
854                   Записывает в M00 значение VectorMultiplyAdd(VectorLoadAligned( &BoneMatrix8.M[0][0]), Weight8, M00 )
855                   Записывает в M10 значение VectorMultiplyAdd(VectorLoadAligned( &BoneMatrix8.M[1][0]), Weight8, M10 )
856                   Записывает в M20 значение VectorMultiplyAdd(VectorLoadAligned( &BoneMatrix8.M[2][0]), Weight8, M20 )
857                   Записывает в M30 значение VectorMultiplyAdd(VectorLoadAligned( &BoneMatrix8.M[3][0]), Weight8, M30 )
859                   Если (MaxSectionBoneInfluences > 9)
861                     Объявляет — const FMatrix44f BoneMatrix9 = ReferenceToLocal[BoneMap[BoneIndices[INFLUENCE_9]]];
862                     Объявляет — VectorRegister Weight9 = VectorReplicate(ExtraWeights2, INFLUENCE_9 - INFLUENCE_8);
863                     Записывает в M00 значение VectorMultiplyAdd(VectorLoadAligned(&BoneMatrix9.M[0][0]), Weight9, M00)
864                     Записывает в M10 значение VectorMultiplyAdd(VectorLoadAligned(&BoneMatrix9.M[1][0]), Weight9, M10)
865                     Записывает в M20 значение VectorMultiplyAdd(VectorLoadAligned(&BoneMatrix9.M[2][0]), Weight9, M20)
866                     Записывает в M30 значение VectorMultiplyAdd(VectorLoadAligned(&BoneMatrix9.M[3][0]), Weight9, M30)
868                     Если (MaxSectionBoneInfluences > 10)
870                       Объявляет — const FMatrix44f BoneMatrix10 = ReferenceToLocal[BoneMap[BoneIndices[INFLUENCE_10]]];
871                       Объявляет — VectorRegister Weight10 = VectorReplicate(ExtraWeights2, INFLUENCE_10 - INFLUENCE_8);
872                       Записывает в M00 значение VectorMultiplyAdd(VectorLoadAligned(&BoneMatrix10.M[0][0]), Weight10, M00)
873                       Записывает в M10 значение VectorMultiplyAdd(VectorLoadAligned(&BoneMatrix10.M[1][0]), Weight10, M10)
874                       Записывает в M20 значение VectorMultiplyAdd(VectorLoadAligned(&BoneMatrix10.M[2][0]), Weight10, M20)
875                       Записывает в M30 значение VectorMultiplyAdd(VectorLoadAligned(&BoneMatrix10.M[3][0]), Weight10, M30)
877                       Если (MaxSectionBoneInfluences > 11)
879                         Объявляет — const FMatrix44f BoneMatrix11 = ReferenceToLocal[BoneMap[BoneIndices[INFLUENCE_11]]];
880                         Объявляет — VectorRegister Weight11 = VectorReplicate(ExtraWeights2, INFLUENCE_11 - INFLUENCE_8);
881                         Записывает в M00 значение VectorMultiplyAdd(VectorLoadAligned(&BoneMatrix11.M[0][0]), Weight11, M00)
882                         Записывает в M10 значение VectorMultiplyAdd(VectorLoadAligned(&BoneMatrix11.M[1][0]), Weight11, M10)
883                         Записывает в M20 значение VectorMultiplyAdd(VectorLoadAligned(&BoneMatrix11.M[2][0]), Weight11, M20)
884                         Записывает в M30 значение VectorMultiplyAdd(VectorLoadAligned(&BoneMatrix11.M[3][0]), Weight11, M30)
896     Объявляет — VectorRegister N_xxxx = VectorReplicate( SrcNormals[0], 0 );
897     Объявляет — VectorRegister N_yyyy = VectorReplicate( SrcNormals[0], 1 );
898     Объявляет — VectorRegister N_zzzz = VectorReplicate( SrcNormals[0], 2 );
899     Записывает в DstNormals[0] значение VectorMultiplyAdd( N_xxxx, M00, VectorMultiplyAdd( N_yyyy, M10, VectorMultiplyAdd( N_zzzz, M20, M30 ) ) )
901     Записывает в DstNormals[1] значение VectorZero()
902     Записывает в N_xxxx значение VectorReplicate( SrcNormals[1], 0 )
903     Записывает в N_yyyy значение VectorReplicate( SrcNormals[1], 1 )
904     Записывает в N_zzzz значение VectorReplicate( SrcNormals[1], 2 )
905     Записывает в DstNormals[1] значение VectorNormalize(VectorMultiplyAdd( N_xxxx, M00, VectorMultiplyAdd( N_yyyy, M10, VectorMultiply( N_zzzz, M20 ) ) ))
907     Записывает в N_xxxx значение VectorReplicate( SrcNormals[2], 0 )
908     Записывает в N_yyyy значение VectorReplicate( SrcNormals[2], 1 )
909     Записывает в N_zzzz значение VectorReplicate( SrcNormals[2], 2 )
910     Записывает в DstNormals[2] значение VectorZero()
911     Записывает в DstNormals[2] значение VectorNormalize(VectorMultiplyAdd( N_xxxx, M00, VectorMultiplyAdd( N_yyyy, M10, VectorMultiply( N_zzzz, M20 ) ) ))
915     Записывает в DstNormals[2] значение VectorMultiplyAdd( VECTOR_0001, SrcNormals[2], DstNormals[2] )
918     Вызывает VectorStoreFloat3( DstNormals[0], &DestVertex->Position )
919     Вызывает Pack3( DstNormals[1], &DestVertex->TangentX.Vector.Packed )
920     Вызывает Pack4( DstNormals[2], &DestVertex->TangentZ.Vector.Packed )
921     Вызывает VectorResetFloatRegisters()
924     Если (ClothVertData != nullptr && ClothVertData->SourceMeshVertIndices[3] < FIXED_VERTEX_INDEX)
926       Операция — struct ClothCPU { FORCEINLINE static FVector GetClothSimulPosition(const FClothSimulData& InClothSimData, int32 InIndex) { if (InClothSimData.Positions.IsValidIndex(InIndex)) { return FVector(InClothSimData.Transform.TransformPosition((FVector)InClothSimData.Positions[InIndex])); } return FVector::ZeroVector; } FORCEINLINE static FVector GetClothSimulNormal(const FClothSimulData& InClothSimData, int32 InIndex) { if (InClothSimData.Normals.IsValidIndex(InIndex)) { return FVector(InClothSimData.Transform.TransformVector((FVector)InClothSimData.Normals[InIndex])); } return FVector(0, 0, 1); } FORCEINLINE static FVector ClothingPosition(const FMeshToMeshVertData& InClothVertData, const FClothSimulData& InClothSimData, const FVector& InWorldScaleAbs) { return InClothVertData.PositionBaryCoordsAndDist.X * (GetClothSimulPosition(InClothSimData, InClothVertData.SourceMeshVertIndices[0]) + GetClothSimulNormal(InClothSimData, InClothVertData.SourceMeshVertIndices[0]) * InClothVertData.PositionBaryCoordsAndDist.W * InWorldScaleAbs.X) + InClothVertData.PositionBaryCoordsAndDist.Y * (GetClothSimulPosition(InClothSimData, InClothVertData.SourceMeshVertIndices[1]) + GetClothSimulNormal(InClothSimData, InClothVertData.SourceMeshVertIndices[1]) * InClothVertData.PositionBaryCoordsAndDist.W * InWorldScaleAbs.Y) + InClothVertData.PositionBaryCoordsAndDist.Z * (GetClothSimulPosition(InClothSimData, InClothVertData.SourceMeshVertIndices[2]) + GetClothSimulNormal(InClothSimData, InClothVertData.SourceMeshVertIndices[2]) * InClothVertData.PositionBaryCoordsAndDist.W * InWorldScaleAbs.Z); } FORCEINLINE static void ClothingTangents(const FMeshToMeshVertData& InClothVertData, const FClothSimulData& InClothSimData, const FVector& InSimulatedPosition, const FMatrix& InWorldToLocal, const FVector& InWorldScaleAbs, FVector& OutTangentX, FVector& OutTangentZ) { FVector A = GetClothSimulPosition(InClothSimData, InClothVertData.SourceMeshVertIndices[0]); FVector B = GetClothSimulPosition(InClothSimData, InClothVertData.SourceMeshVertIndices[1]); FVector C = GetClothSimulPosition(InClothSimData, InClothVertData.SourceMeshVertIndices[2]); FVector NA = GetClothSimulNormal(InClothSimData, InClothVertData.SourceMeshVertIndices[0]); FVector NB = GetClothSimulNormal(InClothSimData, InClothVertData.SourceMeshVertIndices[1]); FVector NC = GetClothSimulNormal(InClothSimData, InClothVertData.SourceMeshVertIndices[2]); FVector NormalPosition = InClothVertData.NormalBaryCoordsAndDist.X*(A + NA*InClothVertData.NormalBaryCoordsAndDist.W * InWorldScaleAbs.X) + InClothVertData.NormalBaryCoordsAndDist.Y*(B + NB*InClothVertData.NormalBaryCoordsAndDist.W * InWorldScaleAbs.Y) + InClothVertData.NormalBaryCoordsAndDist.Z*(C + NC*InClothVertData.NormalBaryCoordsAndDist.W * InWorldScaleAbs.Z); FVector TangentPosition = InClothVertData.TangentBaryCoordsAndDist.X*(A + NA*InClothVertData.TangentBaryCoordsAndDist.W * InWorldScaleAbs.X) + InClothVertData.TangentBaryCoordsAndDist.Y*(B + NB*InClothVertData.TangentBaryCoordsAndDist.W * InWorldScaleAbs.Y) + InClothVertData.TangentBaryCoordsAndDist.Z*(C + NC*InClothVertData.TangentBaryCoordsAndDist.W * InWorldScaleAbs.Z); OutTangentX = (TangentPosition - InSimulatedPosition).GetUnsafeNormal(); OutTangentZ = (NormalPosition - InSimulatedPosition).GetUnsafeNormal(); // cloth data are all in world space so need to change into local space OutTangentX = InWorldToLocal.TransformVector(OutTangentX); OutTangentZ = InWorldToLocal.TransformVector(OutTangentZ); } }
983       Объявляет — FVector SimulatedPositionWorld = ClothCPU::ClothingPosition(*ClothVertData, *ClothSimData, WorldScaleAbs);
986       Объявляет — FVector3f SimulatedPosition = (FVector4f)WorldToLocal.TransformPosition(SimulatedPositionWorld);
988       Объявляет — const float VertexBlend = ClothBlendWeight * (1.0f - (ClothVertData->SourceMeshVertIndices[3] / 65535.0f));
991       Записывает в DestVertex->Position значение FMath::Lerp(DestVertex->Position, SimulatedPosition, VertexBlend)
994       Объявляет — FVector TangentX;
995       Объявляет — FVector TangentZ;
996       Вызывает ClothCPU::ClothingTangents(*ClothVertData, *ClothSimData, SimulatedPositionWorld, WorldToLocal, WorldScaleAbs, TangentX, TangentZ)
999       Объявляет — FVector SkinnedTangentX = DestVertex->TangentX.ToFVector();
1000       Объявляет — FVector4 SkinnedTangentZ = DestVertex->TangentZ.ToFVector4();
1001       Записывает в DestVertex->TangentX значение (TangentX * VertexBlend) + (SkinnedTangentX * (1.0f - VertexBlend))
1002       Записывает в DestVertex->TangentZ значение FVector4((TangentZ * VertexBlend) + (SkinnedTangentZ * (1.0f - VertexBlend)), SkinnedTangentZ.W)
1006     Цикл — for (int32 UVIndex = 0; UVIndex < NumberOfUVs; ++UVIndex)
1008       Записывает в DestVertex->TextureCoordinates[UVIndex] значение FVector2D(LOD.StaticVertexBuffers.StaticMeshVertexBuffer.GetVertexUV(Section.GetVertexBufferIndex() + VertexIndex, UVIndex))
1011     Операция — CurBaseVertIdx++
```

<a id="sym-1351499"></a>

## SkinVertexSection::ClothCPU::GetClothSimulPosition

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.cpp, строка 928 · function

```
FVector SkinVertexSection::ClothCPU::GetClothSimulPosition(const FClothSimulData & InClothSimData,int32 InIndex)
```

AST · строки 928–936

```
930 Если (InClothSimData.Positions.IsValidIndex(InIndex))
932   Возвращает FVector(InClothSimData.Transform.TransformPosition((FVector)InClothSimData.Positions[InIndex]))
935 Возвращает FVector::ZeroVector
```

<a id="sym-1351500"></a>

## SkinVertexSection::ClothCPU::GetClothSimulNormal

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.cpp, строка 938 · function

```
FVector SkinVertexSection::ClothCPU::GetClothSimulNormal(const FClothSimulData & InClothSimData,int32 InIndex)
```

AST · строки 938–946

```
940 Если (InClothSimData.Normals.IsValidIndex(InIndex))
942   Возвращает FVector(InClothSimData.Transform.TransformVector((FVector)InClothSimData.Normals[InIndex]))
945 Возвращает FVector(0, 0, 1)
```

<a id="sym-1351501"></a>

## SkinVertexSection::ClothCPU::ClothingPosition

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.cpp, строка 948 · function

```
FVector SkinVertexSection::ClothCPU::ClothingPosition(const FMeshToMeshVertData & InClothVertData,const FClothSimulData & InClothSimData,const FVector & InWorldScaleAbs)
```

AST · строки 948–953

```
950 Возвращает InClothVertData.PositionBaryCoordsAndDist.X * (GetClothSimulPosition(InClothSimData, InClothVertData.SourceMeshVertIndices[0]) + GetClothSimulNormal(InClothSimData, InClothVertData.SourceMeshVertIndices[0]) * InClothVertData.PositionBaryCoordsAndDist.W * InWorldScaleAbs.X) + InClothVertData.PositionBaryCoordsAndDist.Y * (GetClothSimulPosition(InClothSimData, InClothVertData.SourceMeshVertIndices[1]) + GetClothSimulNormal(InClothSimData, InClothVertData.SourceMeshVertIndices[1]) * InClothVertData.PositionBaryCoordsAndDist.W * InWorldScaleAbs.Y) + InClothVertData.PositionBaryCoordsAndDist.Z * (GetClothSimulPosition(InClothSimData, InClothVertData.SourceMeshVertIndices[2]) + GetClothSimulNormal(InClothSimData, InClothVertData.SourceMeshVertIndices[2]) * InClothVertData.PositionBaryCoordsAndDist.W * InWorldScaleAbs.Z)
```

<a id="sym-1351502"></a>

## SkinVertexSection::ClothCPU::ClothingTangents

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.cpp, строка 955 · function

```
void SkinVertexSection::ClothCPU::ClothingTangents(const FMeshToMeshVertData & InClothVertData,const FClothSimulData & InClothSimData,const FVector & InSimulatedPosition,const FMatrix & InWorldToLocal,const FVector & InWorldScaleAbs,FVector & OutTangentX,FVector & OutTangentZ)
```

AST · строки 955–979

```
957 Объявляет — FVector A = GetClothSimulPosition(InClothSimData, InClothVertData.SourceMeshVertIndices[0]);
958 Объявляет — FVector B = GetClothSimulPosition(InClothSimData, InClothVertData.SourceMeshVertIndices[1]);
959 Объявляет — FVector C = GetClothSimulPosition(InClothSimData, InClothVertData.SourceMeshVertIndices[2]);
961 Объявляет — FVector NA = GetClothSimulNormal(InClothSimData, InClothVertData.SourceMeshVertIndices[0]);
962 Объявляет — FVector NB = GetClothSimulNormal(InClothSimData, InClothVertData.SourceMeshVertIndices[1]);
963 Объявляет — FVector NC = GetClothSimulNormal(InClothSimData, InClothVertData.SourceMeshVertIndices[2]);
965 Объявляет — FVector NormalPosition = InClothVertData.NormalBaryCoordsAndDist.X*(A + NA*InClothVertData.NormalBaryCoordsAndDist.W * InWorldScaleAbs.X) + InClothVertData.NormalBaryCoordsAndDist.Y*(B + NB*InClothVertData.NormalBaryCoordsAndDist.W * InWorldScaleAbs.Y) + InClothVertData.NormalBaryCoordsAndDist.Z*(C + NC*InClothVertData.NormalBaryCoordsAndDist.W * InWorldScaleAbs.Z);
969 Объявляет — FVector TangentPosition = InClothVertData.TangentBaryCoordsAndDist.X*(A + NA*InClothVertData.TangentBaryCoordsAndDist.W * InWorldScaleAbs.X) + InClothVertData.TangentBaryCoordsAndDist.Y*(B + NB*InClothVertData.TangentBaryCoordsAndDist.W * InWorldScaleAbs.Y) + InClothVertData.TangentBaryCoordsAndDist.Z*(C + NC*InClothVertData.TangentBaryCoordsAndDist.W * InWorldScaleAbs.Z);
973 Записывает в OutTangentX значение (TangentPosition - InSimulatedPosition).GetUnsafeNormal()
974 Записывает в OutTangentZ значение (NormalPosition - InSimulatedPosition).GetUnsafeNormal()
977 Записывает в OutTangentX значение InWorldToLocal.TransformVector(OutTangentX)
978 Записывает в OutTangentZ значение InWorldToLocal.TransformVector(OutTangentZ)
```

<a id="sym-1351503"></a>

## SkinVertices

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.cpp, строка 1017 · function

```
void SkinVertices(FFinalSkinVertex * DestVertex,FMatrix44f * ReferenceToLocal,int32 LODIndex,FSkeletalMeshLODRenderData & LOD,FSkinWeightVertexBuffer & WeightBuffer,const FMorphTargetWeightMap & InActiveMorphTargets,const TArray<float> & MorphTargetWeights,const TMap<int32,FClothSimulData> & ClothSimulUpdateData,float ClothBlendWeight,const FMatrix & WorldToLocal,const FVector & WorldScale)
```

AST · строки 1017–1058

```
1030 Объявляет — uint32 StatusRegister = VectorGetControlRegister();
1031 Вызывает VectorSetControlRegister( StatusRegister | VECTOR_ROUND_TOWARD_ZERO )
1034 Объявляет — TArray<FMorphTargetInfo> MorphEvalInfos;
1035 Объявляет — uint32 NumValidMorphs = InitEvalInfos(InActiveMorphTargets, MorphTargetWeights, LODIndex, MorphEvalInfos);
1037 Цикл — for ( uint32 MatrixIndex=0; MatrixIndex < (uint32)LOD.RequiredBones.Num(); MatrixIndex+=2 )
1039   Вызывает FPlatformMisc::Prefetch( ReferenceToLocal + MatrixIndex )
1042 Объявляет — int32 CurBaseVertIdx = 0;
1044 Объявляет — int32 VertexBufferBaseIndex=0;
1046 Объявляет — const FVector WorldScaleAbs = WorldScale.GetAbs();
1048 Цикл — for(int32 SectionIndex= 0;SectionIndex< LOD.RenderSections.Num();SectionIndex++)
1050   Объявляет — FSkelMeshRenderSection& Section = LOD.RenderSections[SectionIndex];
1052   Объявляет — const FClothSimulData* ClothSimData = ClothSimulUpdateData.Find(Section.CorrespondClothAssetIndex);
1054   Вызывает SkinVertexSection<VertexType, NumberOfUVs>(DestVertex, MorphEvalInfos, MorphTargetWeights, Section, LOD, WeightBuffer, VertexBufferBaseIndex, NumValidMorphs, CurBaseVertIdx, LODIndex, ReferenceToLocal, ClothSimData, ClothBlendWeight, WorldToLocal, WorldScaleAbs)
1057 Вызывает VectorSetControlRegister( StatusRegister )
```

<a id="sym-1351504"></a>

## GetTangetToColor

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.cpp, строка 1063 · function

```
FVector4 GetTangetToColor(FPackedNormal Tangent)
```

AST · строки 1063–1074

```
1065 Объявляет — VectorRegister VectorToUnpack = Tangent.GetVectorRegister();
1067 Объявляет — FVector4 UnpackedVector;
1068 Вызывает VectorStoreAligned( VectorToUnpack, &UnpackedVector )
1070 Объявляет — FVector4 Src = UnpackedVector;
1071 Записывает в Src значение Src + FVector4(1.f, 1.f, 1.f, 1.f)
1072 Записывает в Src значение Src/2.f
1073 Возвращает Src
```

<a id="sym-1351505"></a>

## CalculateSectionBoneWeights

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.cpp, строка 1082 · function

```
void CalculateSectionBoneWeights(FFinalSkinVertex * & DestVertex,FSkinWeightVertexBuffer & SkinWeightVertexBuffer,FSkelMeshRenderSection & Section,const TArray<int32> & BonesOfInterest)
```

AST с фрагментами · строки 1082–1110

```
1084 Объявляет — int32 VertexBufferBaseIndex = 0;
1087 Объявляет — FBoneIndexType* BoneMap = Section.BoneMap.GetData();
1089 Цикл — for(int32 VertexIndex = VertexBufferBaseIndex;VertexIndex < Section.GetNumVertices();VertexIndex++,DestVertex++)
1091   Объявляет — const int32 VertexBufferIndex = Section.GetVertexBufferIndex() + VertexIndex;
1092   Объявляет — FSkinWeightInfo SrcWeight = SkinWeightVertexBuffer.GetVertexSkinWeights(VertexBufferIndex);
1095   Записывает в DestVertex->TextureCoordinates[0].X значение 0.0f
1096   Записывает в DestVertex->TextureCoordinates[0].Y значение 0.0f
1098   Объявляет — const FBoneIndexType* RESTRICT BoneIndices = SrcWeight.InfluenceBones;
1099   Объявляет — const uint16* RESTRICT BoneWeights = SrcWeight.InfluenceWeights;
1101   Цикл — for (uint32 i = 0; i < SkinWeightVertexBuffer.GetMaxBoneInfluences(); i++)
1103     Если (BonesOfInterest.Contains(BoneMap[BoneIndices[i]]))
1105       Обновляет DestVertex->TextureCoordinates[0].X операцией += с BoneWeights[i] / 65535.0
1106       Обновляет DestVertex->TextureCoordinates[0].Y операцией += с BoneWeights[i] / 65535.0
```

<a id="sym-1351506"></a>

## CalculateBoneWeights

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.cpp, строка 1119 · function

```
void CalculateBoneWeights(FFinalSkinVertex * DestVertex,FSkeletalMeshLODRenderData & LOD,FSkinWeightVertexBuffer & WeightBuffer,TArray<int32> InBonesOfInterest)
```

AST · строки 1119–1130

```
1121 Объявляет — const float INV255 = 1.f/255.f;
1123 Объявляет — int32 VertexBufferBaseIndex = 0;
1125 Цикл — for(int32 SectionIndex= 0;SectionIndex< LOD.RenderSections.Num();SectionIndex++)
1127   Объявляет — FSkelMeshRenderSection& Section = LOD.RenderSections[SectionIndex];
1128   Вызывает CalculateSectionBoneWeights(DestVertex, WeightBuffer, Section, InBonesOfInterest)
```

<a id="sym-1351507"></a>

## CalculateMorphTargetWeights

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.cpp, строка 1132 · function

```
void CalculateMorphTargetWeights(FFinalSkinVertex * DestVertex,FSkeletalMeshLODRenderData & LOD,int LODIndex,TArray<UMorphTarget * > InMorphTargetOfInterest)
```

AST · строки 1132–1151

```
1134 Объявляет — const FFinalSkinVertex* EndVert = DestVertex + LOD.GetNumVertices();
1136 Цикл — for (FFinalSkinVertex* ClearVert = DestVertex; ClearVert != EndVert; ++ClearVert)
1138   Записывает в ClearVert->TextureCoordinates[0].X значение 0.0f
1139   Записывает в ClearVert->TextureCoordinates[0].Y значение 0.0f
1142 Перебор — for (const UMorphTarget* MorphTarget : InMorphTargetOfInterest)
1144   Цикл — for (FMorphTargetDeltaIterator DeltaIt = MorphTarget->GetDeltaIteratorForLOD(LODIndex); !DeltaIt.AtEnd(); ++DeltaIt)
1146     Объявляет — FFinalSkinVertex* SetVert = DestVertex + DeltaIt->SourceIdx;
1147     Обновляет SetVert->TextureCoordinates[0].X операцией += с 1.0f
1148     Обновляет SetVert->TextureCoordinates[0].Y операцией += с 1.0f
```

<a id="sym-1351508"></a>

## FDynamicSkelMeshObjectDataCPUSkin::FDynamicSkelMeshObjectDataCPUSkin

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.h, строка 40 · prototype

```
FDynamicSkelMeshObjectDataCPUSkin::FDynamicSkelMeshObjectDataCPUSkin(const FSkinnedMeshSceneProxyDynamicData & InDynamicData,const USkinnedAsset * InSkinnedAsset,FSkeletalMeshRenderData * InSkelMeshRenderData,int32 InLODIndex,const FMorphTargetWeightMap & InActiveMorphTargets,const TArrayView<const float> & InMorphTargetWeights)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351491)

Комментарий исходника

```
Constructor
Updates the ReferenceToLocal matrices using the new dynamic data.
@param	InSkelMeshComponent - parent skel mesh component
@param	InLODIndex - each lod has its own bone map 
@param	InActiveMorphTargets - Active Morph Targets to blend with during skinning
@param	InMorphTargetWeights - All Morph Target weights to blend with during skinning
```

<a id="sym-1351509"></a>

## FDynamicSkelMeshObjectDataCPUSkin::~FDynamicSkelMeshObjectDataCPUSkin

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.h, строка 48 · prototype

```
FDynamicSkelMeshObjectDataCPUSkin::~FDynamicSkelMeshObjectDataCPUSkin()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351492)

<a id="sym-1351510"></a>

## FDynamicSkelMeshObjectDataCPUSkin::GetResourceSizeEx

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.h, строка 74 · function

```
void FDynamicSkelMeshObjectDataCPUSkin::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 74–80

```
76 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(sizeof(*this))
78 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(ReferenceToLocal.GetAllocatedSize())
79 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(ActiveMorphTargets.GetAllocatedSize())
```

<a id="sym-1351511"></a>

## FSkeletalMeshObjectCPUSkin::FSkeletalMeshObjectCPUSkin

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.h, строка 91 · prototype

```
FSkeletalMeshObjectCPUSkin::FSkeletalMeshObjectCPUSkin(const USkinnedMeshComponent * InMeshComponent,FSkeletalMeshRenderData * InSkelMeshRenderData,ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351470)

Комментарий исходника

```
@param	InSkeletalMeshComponent - skeletal mesh primitive we want to render
```

<a id="sym-1351512"></a>

## FSkeletalMeshObjectCPUSkin::FSkeletalMeshObjectCPUSkin

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.h, строка 92 · prototype

```
FSkeletalMeshObjectCPUSkin::FSkeletalMeshObjectCPUSkin(const FSkinnedMeshSceneProxyDesc & InMeshDesc,FSkeletalMeshRenderData * InSkelMeshRenderData,ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351471)

<a id="sym-1351513"></a>

## FSkeletalMeshObjectCPUSkin::~FSkeletalMeshObjectCPUSkin

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.h, строка 93 · prototype

```
FSkeletalMeshObjectCPUSkin::~FSkeletalMeshObjectCPUSkin()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351472)

<a id="sym-1351514"></a>

## FSkeletalMeshObjectCPUSkin::InitResources

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.h, строка 96 · prototype

```
void FSkeletalMeshObjectCPUSkin::InitResources(const FSkinnedMeshSceneProxyDesc & InMeshDesc)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351473)

Комментарий исходника

```
~ Begin FSkeletalMeshObject Interface
```

<a id="sym-1351515"></a>

## FSkeletalMeshObjectCPUSkin::ReleaseResources

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.h, строка 97 · prototype

```
void FSkeletalMeshObjectCPUSkin::ReleaseResources()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351474)

<a id="sym-1351516"></a>

## FSkeletalMeshObjectCPUSkin::Update

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.h, строка 98 · prototype

```
void FSkeletalMeshObjectCPUSkin::Update(int32 LODIndex,const FSkinnedMeshSceneProxyDynamicData & InDynamicData,const FPrimitiveSceneProxy * InSceneProxy,const USkinnedAsset * InSkinnedAsset,const FMorphTargetWeightMap & InActiveMorphTargets,const TArray<float> & InMorphTargetWeights,EPreviousBoneTransformUpdateMode PreviousBoneTransformUpdateMode,const FExternalMorphWeightData & InExternalMorphWeightData)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351476)

<a id="sym-1351517"></a>

## FSkeletalMeshObjectCPUSkin::UpdateDynamicData_RenderThread

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.h, строка 99 · prototype

```
void FSkeletalMeshObjectCPUSkin::UpdateDynamicData_RenderThread(FRHICommandList & RHICmdList,FDynamicSkelMeshObjectDataCPUSkin * InDynamicData,uint64 FrameNumberToPrepare,uint32 RevisionNumber)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351479)

<a id="sym-1351518"></a>

## FSkeletalMeshObjectCPUSkin::EnableOverlayRendering

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.h, строка 100 · prototype

```
void FSkeletalMeshObjectCPUSkin::EnableOverlayRendering(bool bEnabled,const TArray<int32> * InBonesOfInterest,const TArray<UMorphTarget * > * InMorphTargetOfInterest)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351475)

<a id="sym-1351519"></a>

## FSkeletalMeshObjectCPUSkin::GetSkinVertexFactory

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.h, строка 101 · prototype

```
const FVertexFactory * FSkeletalMeshObjectCPUSkin::GetSkinVertexFactory(const FSceneView * View,int32 LODIndex,int32 ChunkIdx,ESkinVertexFactoryMode VFMode=ESkinVertexFactoryMode::Default) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351481)

<a id="sym-1351520"></a>

## FSkeletalMeshObjectCPUSkin::GetStaticSkinVertexFactory

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.h, строка 102 · prototype

```
const FVertexFactory * FSkeletalMeshObjectCPUSkin::GetStaticSkinVertexFactory(int32 LODIndex,int32 ChunkIdx,ESkinVertexFactoryMode VFMode) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351482)

<a id="sym-1351521"></a>

## FSkeletalMeshObjectCPUSkin::GetComponentSpaceTransforms

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.h, строка 103 · prototype

```
TArray<FTransform> * FSkeletalMeshObjectCPUSkin::GetComponentSpaceTransforms() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351488)

<a id="sym-1351522"></a>

## FSkeletalMeshObjectCPUSkin::GetReferenceToLocalMatrices

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.h, строка 104 · prototype

```
TConstArrayView<FMatrix44f> FSkeletalMeshObjectCPUSkin::GetReferenceToLocalMatrices() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351489)

<a id="sym-1351523"></a>

## FSkeletalMeshObjectCPUSkin::CacheVertices

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.h, строка 112 · prototype

```
void FSkeletalMeshObjectCPUSkin::CacheVertices(int32 LODIndex,bool bForce,FRHICommandList & RHICmdList) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351480)

Комментарий исходника

```
Re-skin cached vertices for an LOD and update the vertex buffer. Note that this
function is called from the render thread!
@param	LODIndex - index to LODs
@param	bForce - force update even if LOD index hasn't changed
```

<a id="sym-1351524"></a>

## FSkeletalMeshObjectCPUSkin::GetLOD

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.h, строка 114 · function

```
int32 FSkeletalMeshObjectCPUSkin::GetLOD() const
```

AST · строки 114–124

```
116 Если (DynamicData)
118   Возвращает DynamicData->LODIndex
120 Иначе
122   Возвращает 0
```

<a id="sym-1351525"></a>

## FSkeletalMeshObjectCPUSkin::HaveValidDynamicData

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.h, строка 126 · function

```
bool FSkeletalMeshObjectCPUSkin::HaveValidDynamicData() const
```

AST · строки 126–129

```
128 Возвращает (DynamicData != nullptr)
```

<a id="sym-1351526"></a>

## FSkeletalMeshObjectCPUSkin::GetResourceSizeEx

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.h, строка 131 · function

```
void FSkeletalMeshObjectCPUSkin::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 131–150

```
133 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(sizeof(*this))
135 Если (DynamicData)
137   Вызывает DynamicData->GetResourceSizeEx(CumulativeResourceSize)
140 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(LODs.GetAllocatedSize())
143 Цикл — for (int32 I=0; I<LODs.Num(); ++I)
145   Вызывает LODs[I].GetResourceSizeEx(CumulativeResourceSize)
148 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(CachedFinalVertices.GetAllocatedSize())
149 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(BonesOfInterest.GetAllocatedSize())
```

<a id="sym-1351527"></a>

## FSkeletalMeshObjectCPUSkin::IsCPUSkinned

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.h, строка 152 · function

```
bool FSkeletalMeshObjectCPUSkin::IsCPUSkinned() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 152–152

```
152 Возвращает true
```

<a id="sym-1351528"></a>

## FSkeletalMeshObjectCPUSkin::DrawVertexElements

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.h, строка 154 · prototype

```
void FSkeletalMeshObjectCPUSkin::DrawVertexElements(FPrimitiveDrawInterface * PDI,const FMatrix & ToWorldSpace,bool bDrawNormals,bool bDrawTangents,bool bDrawBinormals) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351490)

<a id="sym-1351529"></a>

## FSkeletalMeshObjectCPUSkin::GetCachedFinalVertices

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.h, строка 158 · function

```
const TArray<FFinalSkinVertex> & FSkeletalMeshObjectCPUSkin::GetCachedFinalVertices() const
```

Границы Ctags · строки 158–158

```
158 Возвращает CachedFinalVertices
```

<a id="sym-1351530"></a>

## FSkeletalMeshObjectCPUSkin::UpdateSkinWeightBuffer

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.h, строка 161 · prototype

```
void FSkeletalMeshObjectCPUSkin::UpdateSkinWeightBuffer(const TArrayView<const FSkelMeshComponentLODInfo> InLODInfo)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351478)

<a id="sym-1351531"></a>

## FSkeletalMeshObjectCPUSkin::FSkeletalMeshObjectLOD::FSkeletalMeshObjectLOD

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.h, строка 192 · function

```
FSkeletalMeshObjectCPUSkin::FSkeletalMeshObjectLOD::FSkeletalMeshObjectLOD(ERHIFeatureLevel::Type InFeatureLevel,FSkeletalMeshRenderData * InSkelMeshRenderData,int32 InLOD)
```

AST · строки 192–200

```
193 Инициализирует — : SkelMeshRenderData(InSkelMeshRenderData) , LODIndex(InLOD) , VertexFactory(InFeatureLevel, "FSkeletalMeshObjectLOD") , MeshObjectWeightBuffer(nullptr) , MeshObjectColorBuffer(nullptr) , bResourcesInitialized( false )
199 Пустое тело функции.
```

<a id="sym-1351532"></a>

## FSkeletalMeshObjectCPUSkin::FSkeletalMeshObjectLOD::InitResources

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.h, строка 204 · prototype

```
void FSkeletalMeshObjectCPUSkin::FSkeletalMeshObjectLOD::InitResources(const FSkelMeshComponentLODInfo * CompLODInfo)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351483)

Комментарий исходника

```
Init rendering resources for this LOD
```

<a id="sym-1351533"></a>

## FSkeletalMeshObjectCPUSkin::FSkeletalMeshObjectLOD::ReleaseResources

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.h, строка 208 · prototype

```
void FSkeletalMeshObjectCPUSkin::FSkeletalMeshObjectLOD::ReleaseResources()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351487)

Комментарий исходника

```
Release rendering resources for this LOD
```

<a id="sym-1351534"></a>

## FSkeletalMeshObjectCPUSkin::FSkeletalMeshObjectLOD::GetResourceSizeEx

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.h, строка 213 · function

```
void FSkeletalMeshObjectCPUSkin::FSkeletalMeshObjectLOD::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 213–216

```
215 Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(StaticMeshVertexBuffer.GetResourceSize() + PositionVertexBuffer.GetStride() * PositionVertexBuffer.GetNumVertices())
```

<a id="sym-1351535"></a>

## FSkeletalMeshObjectCPUSkin::FSkeletalMeshObjectLOD::UpdateSkinWeights

Source/Runtime/Engine/Private/SkeletalRenderCPUSkin.h, строка 218 · prototype

```
void FSkeletalMeshObjectCPUSkin::FSkeletalMeshObjectLOD::UpdateSkinWeights(const FSkelMeshComponentLODInfo * CompLODInfo)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351486)

<a id="sym-1351536"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 27 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSkeletalGPUSkinMesh,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1351537"></a>

## __anonc6b723ee0102

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 96 · function

```
__anonc6b723ee0102(IConsoleVariable* InVariable)
```

Лямбда AST · строки 96–98

```
95 Захват лямбды — []
97 Объявляет — FGlobalComponentRecreateRenderStateContext Context;
```

<a id="sym-1351538"></a>

## GetBoneTransformAllocationMode

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 102 · function

```
EBoneTransformAllocationMode GetBoneTransformAllocationMode()
```

AST · строки 102–107

```
104 Возвращает GGPUSkinBoneTransformAllocationMode == 0 || !IsGPUSkinSceneExtensionEnabled() ? EBoneTransformAllocationMode::VertexFactory : EBoneTransformAllocationMode::Scene
```

<a id="sym-1351539"></a>

## IsGPUSkinSceneExtensionEnabled

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 117 · function

```
bool IsGPUSkinSceneExtensionEnabled()
```

AST · строки 117–120

```
119 Возвращает GGPUSkinSceneExtensionEnabled
```

<a id="sym-1351540"></a>

## UseGPUMorphTargets

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 129 · function

```
bool UseGPUMorphTargets(ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 129–132

```
131 Возвращает GUseGPUMorphTargets != 0 && FeatureLevel >= ERHIFeatureLevel::SM5
```

<a id="sym-1351541"></a>

## GetRayTracingSkeletalMeshGlobalLODBias

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 142 · function

```
int32 GetRayTracingSkeletalMeshGlobalLODBias()
```

AST · строки 142–149

```
144 Объявляет — static const TConsoleVariableData<int32>* const RayTracingSkeletalMeshLODBiasVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.RayTracing.Geometry.SkeletalMeshes.LODBias"));
147 Возвращает !RayTracingSkeletalMeshLODBiasVar ? 0 : FMath::Max(0, RayTracingSkeletalMeshLODBiasVar->GetValueOnAnyThread())
```

<a id="sym-1351542"></a>

## GetGPUSkinTechnique

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 151 · function

```
ESkeletalMeshGPUSkinTechnique GetGPUSkinTechnique(USkinnedMeshComponent * MeshComponent,FSkeletalMeshRenderData * RenderData,int32 LODIndex,ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 151–179

```
153 Объявляет — ESkeletalMeshGPUSkinTechnique GPUSkinTechnique = ESkeletalMeshGPUSkinTechnique::Inline;
155 Если (MeshComponent)
157   Если (MeshComponent->GetMeshDeformerInstanceForLOD(LODIndex) != nullptr)
159     Записывает в GPUSkinTechnique значение ESkeletalMeshGPUSkinTechnique::MeshDeformer
161   Иначе
161     Если (!AreInlineSkinningShadersEnabled(GetFeatureLevelShaderPlatform(FeatureLevel)) || MeshComponent->IsSkinCacheAllowed(LODIndex, FeatureLevel))
163       Записывает в GPUSkinTechnique значение ESkeletalMeshGPUSkinTechnique::GPUSkinCache
165       Если (FeatureLevel == ERHIFeatureLevel::ES3_1)
170         Если (RenderData->LODRenderData[LODIndex].GetNumVertices() * 3 >= (64 * 1024))
172           Записывает в GPUSkinTechnique значение ESkeletalMeshGPUSkinTechnique::Inline
178 Возвращает GPUSkinTechnique
```

<a id="sym-1351543"></a>

## GetGPUSkinTechnique

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 181 · function

```
ESkeletalMeshGPUSkinTechnique GetGPUSkinTechnique(const FSkinnedMeshSceneProxyDesc & InMeshDesc,FSkeletalMeshRenderData * RenderData,int32 LODIndex,ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 181–206

```
183 Объявляет — ESkeletalMeshGPUSkinTechnique GPUSkinTechnique = ESkeletalMeshGPUSkinTechnique::Inline;
185 Если (InMeshDesc.GetMeshDeformerInstanceForLOD(LODIndex) != nullptr)
187   Записывает в GPUSkinTechnique значение ESkeletalMeshGPUSkinTechnique::MeshDeformer
189 Иначе
189   Если (!AreInlineSkinningShadersEnabled(GetFeatureLevelShaderPlatform(FeatureLevel)) || InMeshDesc.IsSkinCacheAllowed(LODIndex))
191     Записывает в GPUSkinTechnique значение ESkeletalMeshGPUSkinTechnique::GPUSkinCache
193     Если (FeatureLevel == ERHIFeatureLevel::ES3_1)
198       Если (RenderData->LODRenderData[LODIndex].GetNumVertices() * 3 >= (64 * 1024))
200         Записывает в GPUSkinTechnique значение ESkeletalMeshGPUSkinTechnique::Inline
205 Возвращает GPUSkinTechnique
```

<a id="sym-1351544"></a>

## FMorphVertexBuffer::InitRHI

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 211 · function

```
void FMorphVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 211–251

```
214 Объявляет — FSkeletalMeshLODRenderData& LodData = SkelMeshRenderData->LODRenderData[LODIdx];
216 Объявляет — const bool bUseGPUMorphTargets = UseGPUMorphTargets(FeatureLevel);
217 Записывает в bUsesComputeShader значение bUseGPUMorphTargets
219 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex<FMorphGPUSkinVertex>(TEXT("MorphVertexBuffer"), LodData.GetNumVertices()) // EBufferUsageFlags::ShaderResource is needed for Morph support of the SkinCache .AddUsage(EBufferUsageFlags::ShaderResource) .AddUsage(bUseGPUMorphTargets ? (EBufferUsageFlags)(EBufferUsageFlags::Static | EBufferUsageFlags::UnorderedAccess) : EBufferUsageFlags::Dynamic) .SetOwnerName(GetOwnerName()) .SetInitialState(ERHIAccess::UAVCompute);
227 Если (!bUseGPUMorphTargets)
229   Записывает в VertexBufferRHI значение UE::RHIResourceUtils::CreateBufferZeroed(RHICmdList, CreateDesc)
230   Записывает в bNeedsInitialClear значение false
232 Иначе
234   Записывает в VertexBufferRHI значение RHICmdList.CreateBuffer(CreateDesc)
235   Записывает в UAVValue значение RHICmdList.CreateUnorderedAccessView( VertexBufferRHI, FRHIViewDesc::CreateBufferUAV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_UINT))
240   Записывает в bNeedsInitialClear значение true
243 Записывает в SRVValue значение RHICmdList.CreateShaderResourceView( VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_FLOAT))
250 Записывает в bHasBeenUpdated значение false
```

<a id="sym-1351545"></a>

## FMorphVertexBuffer::ReleaseRHI

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 253 · function

```
void FMorphVertexBuffer::ReleaseRHI()
```

AST · строки 253–258

```
255 Вызывает UAVValue.SafeRelease()
256 Вызывает VertexBufferRHI.SafeRelease()
257 Вызывает SRVValue.SafeRelease()
```

<a id="sym-1351546"></a>

## FMorphVertexBufferPool::InitResources

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 263 · function

```
void FMorphVertexBufferPool::InitResources(FName OwnerName)
```

AST · строки 263–278

```
266 Если (!bInitializedResources)
268   Вызывает check(!MorphVertexBuffers[0].VertexBufferRHI.IsValid())
269   Вызывает check(!MorphVertexBuffers[1].VertexBufferRHI.IsValid())
270   Вызывает BeginInitResource(OwnerName, &MorphVertexBuffers[0], &UE::RenderCommandPipe::SkeletalMesh)
271   Если (bDoubleBuffer)
273     Вызывает BeginInitResource(OwnerName, &MorphVertexBuffers[1], &UE::RenderCommandPipe::SkeletalMesh)
276   Записывает в bInitializedResources значение true
```

<a id="sym-1351547"></a>

## FMorphVertexBufferPool::ReleaseResources

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 280 · function

```
void FMorphVertexBufferPool::ReleaseResources()
```

AST · строки 280–286

```
282 Вызывает check(bInitializedResources)
283 Вызывает MorphVertexBuffers[0].ReleaseResource()
284 Вызывает MorphVertexBuffers[1].ReleaseResource()
285 Записывает в bInitializedResources значение false
```

<a id="sym-1351548"></a>

## FMorphVertexBufferPool::GetResourceSize

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 288 · function

```
SIZE_T FMorphVertexBufferPool::GetResourceSize() const
```

AST · строки 288–294

```
290 Объявляет — SIZE_T ResourceSize = sizeof(*this);
291 Обновляет ResourceSize операцией += с MorphVertexBuffers[0].GetResourceSize()
292 Обновляет ResourceSize операцией += с MorphVertexBuffers[1].GetResourceSize()
293 Возвращает ResourceSize
```

<a id="sym-1351549"></a>

## FMorphVertexBufferPool::EnableDoubleBuffer

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 296 · function

```
void FMorphVertexBufferPool::EnableDoubleBuffer(FRHICommandListBase & RHICmdList)
```

AST · строки 296–303

```
298 Записывает в bDoubleBuffer значение true
299 Если (!MorphVertexBuffers[1].VertexBufferRHI.IsValid())
301   Вызывает MorphVertexBuffers[1].InitResource(RHICmdList)
```

<a id="sym-1351550"></a>

## FMorphVertexBufferPool::SetCurrentRevisionNumber

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 305 · function

```
void FMorphVertexBufferPool::SetCurrentRevisionNumber(uint32 RevisionNumber)
```

AST · строки 305–317

```
307 Если (bDoubleBuffer)
310   Если (CurrentRevisionNumber != RevisionNumber)
312     Записывает в PreviousRevisionNumber значение CurrentRevisionNumber
313     Записывает в CurrentRevisionNumber значение RevisionNumber
314     Записывает в CurrentBuffer значение 1 - CurrentBuffer
```

<a id="sym-1351551"></a>

## FMorphVertexBufferPool::GetReadingIndex

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 319 · function

```
uint32 FMorphVertexBufferPool::GetReadingIndex(bool bPrevious) const
```

AST · строки 319–341

```
321 Объявляет — uint32 Index = 0;
322 Если (bDoubleBuffer)
324   Если ((CurrentRevisionNumber - PreviousRevisionNumber) > 1)
328     Записывает в bPrevious значение false
331   Записывает в Index значение CurrentBuffer ^ (uint32)bPrevious
333   Если (!MorphVertexBuffers[Index].bHasBeenUpdated)
336     Вызывает check(Index == 1)
337     Записывает в Index значение 0
340 Возвращает Index
```

<a id="sym-1351552"></a>

## FMorphVertexBufferPool::GetMorphVertexBufferForReading

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 343 · function

```
const FMorphVertexBuffer & FMorphVertexBufferPool::GetMorphVertexBufferForReading(bool bPrevious) const
```

Границы Ctags · строки 343–348

```
345 Объявляет — const uint32 Index = GetReadingIndex(bPrevious);
346 Вызывает checkf(MorphVertexBuffers[Index].VertexBufferRHI.IsValid(), TEXT("Index: %i Buffer0: %s Buffer1: %s"), Index, MorphVertexBuffers[0].VertexBufferRHI.IsValid() ? TEXT("true") : TEXT("false"), MorphVertexBuffers[1].VertexBufferRHI.IsValid() ? TEXT("true") : TEXT("false"))
347 Возвращает MorphVertexBuffers[Index]
```

<a id="sym-1351553"></a>

## FMorphVertexBufferPool::TryGetMorphVertexBufferForReading

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 350 · function

```
const FMorphVertexBuffer * FMorphVertexBufferPool::TryGetMorphVertexBufferForReading(bool bPrevious) const
```

AST · строки 350–358

```
352 Объявляет — const uint32 Index = GetReadingIndex(bPrevious);
353 Если (!MorphVertexBuffers[Index].VertexBufferRHI.IsValid())
355   Возвращает nullptr
357 Возвращает &MorphVertexBuffers[Index]
```

<a id="sym-1351554"></a>

## FMorphVertexBufferPool::GetMorphVertexBufferForWriting

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 360 · function

```
FMorphVertexBuffer & FMorphVertexBufferPool::GetMorphVertexBufferForWriting()
```

Возвращает результат индексирования MorphVertexBuffers значением CurrentBuffer. Проверка допустимости индекса внутри оператора [] зависит от типа MorphVertexBuffers.

Границы Ctags · строки 360–363

```
362 Возвращает MorphVertexBuffers[CurrentBuffer]
```

<a id="sym-1351555"></a>

## FSkeletalMeshUpdatePacketGPUSkin::Add

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 371 · prototype

```
void FSkeletalMeshUpdatePacketGPUSkin::Add(FSkeletalMeshObjectGPUSkin * MeshObject,FDynamicSkelMeshObjectDataGPUSkin * DynamicData)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351566)

Комментарий исходника

```
Template Overrides
```

<a id="sym-1351556"></a>

## FSkeletalMeshUpdatePacketGPUSkin::Free

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 372 · prototype

```
void FSkeletalMeshUpdatePacketGPUSkin::Free(FDynamicSkelMeshObjectDataGPUSkin * DynamicData)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351567)

<a id="sym-1351557"></a>

## FSkeletalMeshUpdatePacketGPUSkin::Init

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 375 · prototype

```
void FSkeletalMeshUpdatePacketGPUSkin::Init(const FInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351568)

Комментарий исходника

```
Virtual Overrides
```

<a id="sym-1351558"></a>

## FSkeletalMeshUpdatePacketGPUSkin::ProcessStage_MeshDeformer

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 376 · prototype

```
void FSkeletalMeshUpdatePacketGPUSkin::ProcessStage_MeshDeformer(FRHICommandList & RHICmdList,UE::Tasks::FTaskEvent & TaskEvent)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351569)

<a id="sym-1351559"></a>

## FSkeletalMeshUpdatePacketGPUSkin::ProcessStage_Inline

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 377 · prototype

```
void FSkeletalMeshUpdatePacketGPUSkin::ProcessStage_Inline(FRHICommandList & RHICmdList,UE::Tasks::FTaskEvent & TaskEvent)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351571)

<a id="sym-1351560"></a>

## FSkeletalMeshUpdatePacketGPUSkin::ProcessStage_SkinCache

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 378 · prototype

```
void FSkeletalMeshUpdatePacketGPUSkin::ProcessStage_SkinCache(FRHICommandList & RHICmdList,UE::Tasks::FTaskEvent & TaskEvent)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351570)

<a id="sym-1351561"></a>

## FSkeletalMeshUpdatePacketGPUSkin::ProcessStage_Upload

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 379 · prototype

```
void FSkeletalMeshUpdatePacketGPUSkin::ProcessStage_Upload(FRHICommandList & RHICmdList)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351572)

<a id="sym-1351562"></a>

## FSkeletalMeshUpdatePacketGPUSkin::FCommand::FCommand

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 386 · function

```
FSkeletalMeshUpdatePacketGPUSkin::FCommand::FCommand(FSkeletalMeshObjectGPUSkin * InMeshObject)
```

AST · строки 386–388

```
387 Инициализирует — : MeshObject(InMeshObject)
388 Пустое тело функции.
```

<a id="sym-1351563"></a>

## FSkeletalMeshUpdatePacketGPUSkin::ProcessUpdatedDynamicData

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 394 · prototype

```
void FSkeletalMeshUpdatePacketGPUSkin::ProcessUpdatedDynamicData(TArrayView<FCommand> Commands,FRHICommandList & RHICmdList)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351573)

<a id="sym-1351564"></a>

## FSkeletalMeshUpdatePacketGPUSkin::UpdateBufferData

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 395 · prototype

```
void FSkeletalMeshUpdatePacketGPUSkin::UpdateBufferData(TConstArrayView<FCommand> Commands,FRHICommandList & RHICmdList)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351575)

<a id="sym-1351565"></a>

## REGISTER_SKELETAL_MESH_UPDATE_BACKEND

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 403 · prototype

```
REGISTER_SKELETAL_MESH_UPDATE_BACKEND(FSkeletalMeshUpdatePacketGPUSkin)
```

[Одноимённые определения макроса](macros.md#macro-1723)

<a id="sym-1351566"></a>

## FSkeletalMeshUpdatePacketGPUSkin::Add

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 405 · function

```
void FSkeletalMeshUpdatePacketGPUSkin::Add(FSkeletalMeshObjectGPUSkin * MeshObject,FDynamicSkelMeshObjectDataGPUSkin * DynamicData)
```

AST · строки 405–438

```
407 Записывает в MeshObject->bMorphNeedsUpdate значение FDynamicSkelMeshObjectDataGPUSkin::IsMorphUpdateNeeded(MeshObject->DynamicData, DynamicData)
409 Если (MeshObject->PreviousDynamicData)
411   Вызывает DynamicDatasToFree.Emplace(MeshObject->PreviousDynamicData)
414 Записывает в MeshObject->PreviousDynamicData значение MeshObject->DynamicData
415 Записывает в MeshObject->DynamicData значение DynamicData
417 Ветка препроцессора — #if RHI_RAYTRACING
418   Если (MeshObject->bMorphNeedsUpdate)
420     Вызывает InvalidatePathTracedOutput()
424 Выбор ветви — switch (DynamicData->GPUSkinTechnique)
426   Ветка ESkeletalMeshGPUSkinTechnique::Inline
427     Вызывает Inline.Emplace(MeshObject)
428     Выходит из ближайшего цикла или switch — break;
430   Ветка ESkeletalMeshGPUSkinTechnique::GPUSkinCache
431     Вызывает SkinCache.Emplace(MeshObject)
432     Выходит из ближайшего цикла или switch — break;
434   Ветка ESkeletalMeshGPUSkinTechnique::MeshDeformer
435     Вызывает MeshDeformer.Emplace(MeshObject)
436     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1351567"></a>

## FSkeletalMeshUpdatePacketGPUSkin::Free

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 440 · function

```
void FSkeletalMeshUpdatePacketGPUSkin::Free(FDynamicSkelMeshObjectDataGPUSkin * DynamicData)
```

Передаёт управление DynamicDatasToFree.Emplace с аргументами DynamicData. Сам вызов записан как отдельная инструкция.

AST · строки 440–443

```
442 Вызывает DynamicDatasToFree.Emplace(DynamicData)
```

<a id="sym-1351568"></a>

## FSkeletalMeshUpdatePacketGPUSkin::Init

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 445 · function

```
void FSkeletalMeshUpdatePacketGPUSkin::Init(const FInitializer & Initializer)
```

AST · строки 445–451

```
447 Вызывает DynamicDatasToFree.Reserve(Initializer.NumRemoves)
448 Вызывает MeshDeformer.Reserve(Initializer.NumUpdates)
449 Вызывает SkinCache.Reserve(Initializer.NumUpdates)
450 Вызывает Inline.Reserve(Initializer.NumUpdates)
```

<a id="sym-1351569"></a>

## FSkeletalMeshUpdatePacketGPUSkin::ProcessStage_MeshDeformer

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 453 · function

```
void FSkeletalMeshUpdatePacketGPUSkin::ProcessStage_MeshDeformer(FRHICommandList & RHICmdList,UE::Tasks::FTaskEvent & TaskEvent)
```

AST · строки 453–459

```
455 Перебор — for (FSkeletalMeshObjectGPUSkin* MeshObject : MeshDeformer)
457   Вызывает MeshObject->ProcessUpdatedDynamicData(RHICmdList, EGPUSkinCacheEntryMode::Raster)
```

<a id="sym-1351570"></a>

## FSkeletalMeshUpdatePacketGPUSkin::ProcessStage_SkinCache

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 461 · function

```
void FSkeletalMeshUpdatePacketGPUSkin::ProcessStage_SkinCache(FRHICommandList & RHICmdList,UE::Tasks::FTaskEvent & TaskEvent)
```

Передаёт управление ProcessUpdatedDynamicData с аргументами SkinCache, RHICmdList. Сам вызов записан как отдельная инструкция.

AST · строки 461–464

```
463 Вызывает ProcessUpdatedDynamicData(SkinCache, RHICmdList)
```

<a id="sym-1351571"></a>

## FSkeletalMeshUpdatePacketGPUSkin::ProcessStage_Inline

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 466 · function

```
void FSkeletalMeshUpdatePacketGPUSkin::ProcessStage_Inline(FRHICommandList & RHICmdList,UE::Tasks::FTaskEvent & TaskEvent)
```

Передаёт управление ProcessUpdatedDynamicData с аргументами Inline, RHICmdList. Сам вызов записан как отдельная инструкция.

AST · строки 466–469

```
468 Вызывает ProcessUpdatedDynamicData(Inline, RHICmdList)
```

<a id="sym-1351572"></a>

## FSkeletalMeshUpdatePacketGPUSkin::ProcessStage_Upload

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 471 · function

```
void FSkeletalMeshUpdatePacketGPUSkin::ProcessStage_Upload(FRHICommandList & RHICmdList)
```

AST · строки 471–489

```
473 Перебор — for (FSkeletalMeshObjectGPUSkin* MeshObject : MeshDeformer)
475   Вызывает MeshObject->UpdateBufferData(RHICmdList, EGPUSkinCacheEntryMode::Raster)
478 Вызывает UpdateBufferData(Inline, RHICmdList)
481 Объявляет — FRHICommandListScopedPipeline SkinCacheScope(RHICmdList, GPUSkinCachePipeline);
482 Вызывает UpdateBufferData(SkinCache, RHICmdList)
485 Перебор — for (FDynamicSkelMeshObjectDataGPUSkin* DynamicData : DynamicDatasToFree)
487   Вызывает FDynamicSkelMeshObjectDataGPUSkin::Release(DynamicData)
```

<a id="sym-1351573"></a>

## FSkeletalMeshUpdatePacketGPUSkin::ProcessUpdatedDynamicData

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 491 · function

```
void FSkeletalMeshUpdatePacketGPUSkin::ProcessUpdatedDynamicData(TArrayView<FCommand> Commands,FRHICommandList & RHICmdList)
```

AST · строки 491–569

```
493 Ветка препроцессора — #if RHI_RAYTRACING
494   Операция — struct FSkinCacheEntryThrottled { FSkeletalMeshObjectGPUSkin* MeshObject; uint32 BoneFrameDelta; uint32 CommandIndex; }
501   Объявляет — TArray<FSkinCacheEntryThrottled, FConcurrentLinearArrayAllocator> SkinCacheRayTracingThrottled;
503   Если (GSkeletalMeshThrottleGPUSkinRayTracingUpdates > 0)
505     Вызывает SkinCacheRayTracingThrottled.Reserve(Commands.Num())
509 Цикл — for (int32 Index = 0; Index < Commands.Num(); ++Index)
511   Объявляет — FCommand& Command = Commands[Index];
512   Объявляет — FSkeletalMeshObjectGPUSkin& MeshObject = *Command.MeshObject;
513   Вызывает MeshObject.ProcessUpdatedDynamicData(RHICmdList, EGPUSkinCacheEntryMode::Raster)
515   Ветка препроцессора — #if RHI_RAYTRACING
516     Если (IsSkinCacheForRayTracingSupported() && MeshObject.IsRayTracingSkinCacheUpdateNeeded())
518       Объявляет — FDynamicSkelMeshObjectDataGPUSkin* DynamicData = MeshObject.DynamicData;
520       Если (DynamicData->IsRequiredUpdate() || GSkeletalMeshThrottleGPUSkinRayTracingUpdates <= 0)
522         Вызывает MeshObject.ProcessUpdatedDynamicData(RHICmdList, EGPUSkinCacheEntryMode::RayTracing)
523         Записывает в MeshObject.LastRayTracingBoneTransformUpdate значение DynamicData->BoneTransformFrameNumber
524         Записывает в Command.bUpdateRayTracingMode значение true
526       Иначе
528         Вызывает SkinCacheRayTracingThrottled.Emplace(FSkinCacheEntryThrottled{ &MeshObject, DynamicData->BoneTransformFrameNumber - MeshObject.LastRayTracingBoneTransformUpdate, (uint32)Index })
531     Иначе
533       Вызывает FGPUSkinCache::Release(MeshObject.SkinCacheEntryForRayTracing)
536     Если (!MeshObject.GetSkinCacheEntryForRayTracing())
539       Вызывает MeshObject.RayTracingGeometry.ReleaseRHI()
540       Вызывает MeshObject.RayTracingGeometry.SetInitializer(FRayTracingGeometryInitializer{})
543     Если (!SkinCacheRayTracingThrottled.IsEmpty())
545       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SkinCacheRayTracingThrottled)
546       Объявляет — FSkinCacheEntryThrottled* StartIt = SkinCacheRayTracingThrottled.GetData();
547       Объявляет — FSkinCacheEntryThrottled* EndIt = SkinCacheRayTracingThrottled.GetData() + SkinCacheRayTracingThrottled.Num();
548       Объявляет — FSkinCacheEntryThrottled* SortIt = SkinCacheRayTracingThrottled.GetData() + FMath::Min(GSkeletalMeshThrottleGPUSkinRayTracingUpdates, SkinCacheRayTracingThrottled.Num());
550       Вызывает std::partial_sort(StartIt, SortIt, EndIt, [] (FSkinCacheEntryThrottled A, FSkinCacheEntryThrottled B) { return A.BoneFrameDelta > B.BoneFrameDelta; })
555       Если (SkinCacheRayTracingThrottled.Num() > GSkeletalMeshThrottleGPUSkinRayTracingUpdates)
557         Вызывает SkinCacheRayTracingThrottled.SetNum(GSkeletalMeshThrottleGPUSkinRayTracingUpdates, EAllowShrinking::No)
561     Перебор — for (FSkinCacheEntryThrottled Entry : SkinCacheRayTracingThrottled)
563       Вызывает Entry.MeshObject->ProcessUpdatedDynamicData(RHICmdList, EGPUSkinCacheEntryMode::RayTracing)
564       Записывает в Entry.MeshObject->LastRayTracingBoneTransformUpdate значение Entry.MeshObject->DynamicData->BoneTransformFrameNumber
565       Записывает в Commands[Entry.CommandIndex].bUpdateRayTracingMode значение true
```

<a id="sym-1351574"></a>

## FSkeletalMeshUpdatePacketGPUSkin::ProcessUpdatedDynamicData::__anonc6b723ee0202

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 551 · function

```
FSkeletalMeshUpdatePacketGPUSkin::ProcessUpdatedDynamicData::__anonc6b723ee0202(FSkinCacheEntryThrottled A, FSkinCacheEntryThrottled B)
```

Лямбда AST · строки 551–553

```
550 Захват лямбды — []
552 Возвращает A.BoneFrameDelta > B.BoneFrameDelta
```

<a id="sym-1351575"></a>

## FSkeletalMeshUpdatePacketGPUSkin::UpdateBufferData

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 571 · function

```
void FSkeletalMeshUpdatePacketGPUSkin::UpdateBufferData(TConstArrayView<FCommand> Commands,FRHICommandList & RHICmdList)
```

AST · строки 571–582

```
573 Перебор — for (const FCommand& Command : Commands)
575   Объявляет — FSkeletalMeshObjectGPUSkin& MeshObject = *Command.MeshObject;
576   Вызывает MeshObject.UpdateBufferData(RHICmdList, EGPUSkinCacheEntryMode::Raster)
577   Если (Command.bUpdateRayTracingMode)
579     Вызывает MeshObject.UpdateBufferData(RHICmdList, EGPUSkinCacheEntryMode::RayTracing)
```

<a id="sym-1351576"></a>

## FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectGPUSkin

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 586 · function

```
FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectGPUSkin(const USkinnedMeshComponent * InMeshComponent,FSkeletalMeshRenderData * InSkelMeshRenderData,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 586–587

```
587 Инициализирует — : FSkeletalMeshObjectGPUSkin(FSkinnedMeshSceneProxyDesc(InMeshComponent), InSkelMeshRenderData, InFeatureLevel)
587 Пустое тело функции.
```

<a id="sym-1351577"></a>

## FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectGPUSkin

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 589 · function

```
FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectGPUSkin(const FSkinnedMeshSceneProxyDesc & InMeshDesc,FSkeletalMeshRenderData * InSkelMeshRenderData,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 589–660

```
590 Инициализирует — : FSkeletalMeshObject(InMeshDesc, InSkelMeshRenderData, InFeatureLevel)
592 Записывает в BoneTransformStorageMode значение EBoneTransformStorageMode::BoneMap
594 Объявляет — FSkeletalMeshObjectGPUSkin* PreviousMeshObject = nullptr;
595 Если (InMeshDesc.PreviousMeshObject && InMeshDesc.PreviousMeshObject->IsGPUSkinMesh())
597   Записывает в PreviousMeshObject значение (FSkeletalMeshObjectGPUSkin*)InMeshDesc.PreviousMeshObject
600   Если (PreviousMeshObject->SkeletalMeshRenderData != InSkelMeshRenderData || PreviousMeshObject->FeatureLevel != InFeatureLevel)
602     Записывает в PreviousMeshObject значение nullptr
606 Если (PreviousMeshObject)
609   Вызывает ENQUEUE_RENDER_COMMAND(ReleaseSkeletalMeshSkinCacheResources)(UE::RenderCommandPipe::SkeletalMesh, [this, PreviousMeshObject](FRHICommandList& RHICmdList) { SkinCacheEntry = PreviousMeshObject->SkinCacheEntry; SkinCacheEntryForRayTracing = PreviousMeshObject->SkinCacheEntryForRayTracing; // patch entries to point to new GPUSkin FGPUSkinCache::SetEntryGPUSkin(SkinCacheEntry, this); FGPUSkinCache::SetEntryGPUSkin(SkinCacheEntryForRayTracing, this); PreviousMeshObject->SkinCacheEntry = nullptr; PreviousMeshObject->SkinCacheEntryForRayTracing = nullptr; } )
625 Записывает в BoneTransformAllocationMode значение ::GetBoneTransformAllocationMode()
628 Вызывает LODs.Empty(SkeletalMeshRenderData->LODRenderData.Num())
629 Цикл — for (int32 LODIndex=0; LODIndex < SkeletalMeshRenderData->LODRenderData.Num(); LODIndex++)
631   Объявляет — FMorphVertexBufferPool* RecreateMorphVertexBuffer = nullptr;
632   Если (PreviousMeshObject)
634     Записывает в RecreateMorphVertexBuffer значение PreviousMeshObject->LODs[LODIndex].MorphVertexBufferPool
637   Объявляет — const ESkeletalMeshGPUSkinTechnique GPUSkinTechnique = ::GetGPUSkinTechnique(InMeshDesc, SkeletalMeshRenderData, LODIndex, InFeatureLevel);
639   Объявляет — FSkeletalMeshObjectLOD& LOD = LODs.Emplace_GetRef(SkeletalMeshRenderData, LODIndex, InFeatureLevel, RecreateMorphVertexBuffer, GPUSkinTechnique);
641   Объявляет — bool bHasValidSections = false;
643   Перебор — for (const FSkelMeshRenderSection& Section : GetRenderSections(LODIndex))
645     Если (Section.IsValid())
647       Записывает в bHasValidSections значение true
648       Выходит из ближайшего цикла или switch — break;
653   Если (!bHasValidSections || GPUSkinTechnique != ESkeletalMeshGPUSkinTechnique::Inline)
655     Записывает в BoneTransformAllocationMode значение EBoneTransformAllocationMode::VertexFactory
659 Вызывает InitResources(InMeshDesc)
```

<a id="sym-1351578"></a>

## FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectGPUSkin::__anonc6b723ee0302

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 611 · function

```
FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectGPUSkin::__anonc6b723ee0302(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 611–621

```
610 Захват лямбды — [this, PreviousMeshObject]
612 Записывает в SkinCacheEntry значение PreviousMeshObject->SkinCacheEntry
613 Записывает в SkinCacheEntryForRayTracing значение PreviousMeshObject->SkinCacheEntryForRayTracing
616 Вызывает FGPUSkinCache::SetEntryGPUSkin(SkinCacheEntry, this)
617 Вызывает FGPUSkinCache::SetEntryGPUSkin(SkinCacheEntryForRayTracing, this)
619 Записывает в PreviousMeshObject->SkinCacheEntry значение nullptr
620 Записывает в PreviousMeshObject->SkinCacheEntryForRayTracing значение nullptr
```

<a id="sym-1351579"></a>

## FSkeletalMeshObjectGPUSkin::~FSkeletalMeshObjectGPUSkin

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 663 · function

```
FSkeletalMeshObjectGPUSkin::~FSkeletalMeshObjectGPUSkin()
```

AST · строки 663–669

```
665 Вызывает FDynamicSkelMeshObjectDataGPUSkin::Release(DynamicData)
666 Вызывает FDynamicSkelMeshObjectDataGPUSkin::Release(PreviousDynamicData)
667 Записывает в DynamicData значение nullptr
668 Записывает в PreviousDynamicData значение nullptr
```

<a id="sym-1351580"></a>

## FSkeletalMeshObjectGPUSkin::InitResources

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 671 · function

```
void FSkeletalMeshObjectGPUSkin::InitResources(const FSkinnedMeshSceneProxyDesc & InMeshDesc)
```

AST · строки 671–724

```
673 Вызывает checkf(InMeshDesc.Scene && InMeshDesc.Scene->GetSkeletalMeshUpdater(), TEXT("Scene cannot be null when creating a SkeletalMeshObject."))
674 Записывает в UpdateHandle значение InMeshDesc.Scene->GetSkeletalMeshUpdater()->Create(this)
675 Записывает в GPUSkinCache значение InMeshDesc.Scene->GetGPUSkinCache()
677 Цикл — for( int32 LODIndex=0;LODIndex < LODs.Num();LODIndex++ )
679   Объявляет — FSkeletalMeshObjectLOD& SkelLOD = LODs[LODIndex];
682   Если (SkelLOD.SkelMeshRenderData && SkelLOD.SkelMeshRenderData->LODRenderData.IsValidIndex(LODIndex) && SkelLOD.SkelMeshRenderData->LODRenderData[LODIndex].GetNumVertices() > 0)
684     Объявляет — const FSkelMeshObjectLODInfo& MeshLODInfo = LODInfo[LODIndex];
686     Объявляет — const FSkelMeshComponentLODInfo* CompLODInfo = (InMeshDesc.LODInfo.IsValidIndex(LODIndex)) ? &InMeshDesc.LODInfo[LODIndex] : nullptr;
688     Объявляет — FGPUSkinPassthroughVertexFactory::EVertexAttributeFlags VertexAttributeMask = FGPUSkinPassthroughVertexFactory::EVertexAttributeFlags::None;
690     Если (SkelLOD.GPUSkinTechnique == ESkeletalMeshGPUSkinTechnique::MeshDeformer)
692       Объявляет — const EMeshDeformerOutputBuffer OutputBuffers = InMeshDesc.GetMeshDeformerInstanceForLOD(LODIndex)->GetOutputBuffers();
694       Если (EnumHasAnyFlags(OutputBuffers, EMeshDeformerOutputBuffer::SkinnedMeshPosition))
696         Обновляет VertexAttributeMask операцией |= с FGPUSkinPassthroughVertexFactory::EVertexAttributeFlags::Position
699       Если (EnumHasAnyFlags(OutputBuffers, EMeshDeformerOutputBuffer::SkinnedMeshVertexColor))
701         Обновляет VertexAttributeMask операцией |= с FGPUSkinPassthroughVertexFactory::EVertexAttributeFlags::Color
704       Если (EnumHasAnyFlags(OutputBuffers, EMeshDeformerOutputBuffer::SkinnedMeshTangents))
706         Обновляет VertexAttributeMask операцией |= с FGPUSkinPassthroughVertexFactory::EVertexAttributeFlags::Tangent
709     Иначе
709       Если (SkelLOD.GPUSkinTechnique == ESkeletalMeshGPUSkinTechnique::GPUSkinCache || (FGPUSkinCache::IsGPUSkinCacheRayTracingSupported(FeatureLevel) && SkelLOD.SkelMeshRenderData->bSupportRayTracing))
711         Записывает в VertexAttributeMask значение FGPUSkinPassthroughVertexFactory::EVertexAttributeFlags::Position | FGPUSkinPassthroughVertexFactory::EVertexAttributeFlags::Tangent
714     Вызывает SkelLOD.InitResources(GPUSkinCache, MeshLODInfo, CompLODInfo, FeatureLevel, VertexAttributeMask, BoneTransformStorageMode, BoneTransformAllocationMode)
718 Ветка препроцессора — #if RHI_RAYTRACING
719   Если (IsRayTracingEnabled() && bSupportRayTracing)
721     Вызывает BeginInitResource(&RayTracingGeometry, &UE::RenderCommandPipe::SkeletalMesh)
```

<a id="sym-1351581"></a>

## FSkeletalMeshObjectGPUSkin::ReleaseResources

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 725 · function

```
void FSkeletalMeshObjectGPUSkin::ReleaseResources()
```

AST · строки 725–756

```
727 Вызывает UpdateHandle.Release()
729 Цикл — for ( int32 LODIndex=0;LODIndex < LODs.Num();LODIndex++ )
731   Объявляет — FSkeletalMeshObjectLOD& SkelLOD = LODs[LODIndex];
732   Вызывает SkelLOD.ReleaseResources(GPUSkinCache)
735 Объявляет — FSkeletalMeshObjectGPUSkin* MeshObject = this;
736 Объявляет — FGPUSkinCacheEntry** PtrSkinCacheEntry = &SkinCacheEntry;
737 Вызывает ENQUEUE_RENDER_COMMAND(ReleaseSkeletalMeshSkinCacheResources)(UE::RenderCommandPipe::SkeletalMesh, [MeshObject, PtrSkinCacheEntry, &SkinCacheEntryForRayTracing = SkinCacheEntryForRayTracing](FRHICommandList& RHICmdList) { FGPUSkinCacheEntry*& LocalSkinCacheEntry = *PtrSkinCacheEntry; FGPUSkinCache::Release(LocalSkinCacheEntry); FGPUSkinCacheEntry* LocalSkinCacheEntryForRayTracing = SkinCacheEntryForRayTracing; FGPUSkinCache::Release(LocalSkinCacheEntryForRayTracing); *PtrSkinCacheEntry = nullptr; SkinCacheEntryForRayTracing = nullptr; } )
750 Ветка препроцессора — #if RHI_RAYTRACING
751   Если (bSupportRayTracing)
753     Вызывает BeginReleaseResource(&RayTracingGeometry, &UE::RenderCommandPipe::SkeletalMesh)
```

<a id="sym-1351582"></a>

## FSkeletalMeshObjectGPUSkin::ReleaseResources::__anonc6b723ee0402

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 739 · function

```
FSkeletalMeshObjectGPUSkin::ReleaseResources::__anonc6b723ee0402(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 739–747

```
738 Захват лямбды — [MeshObject, PtrSkinCacheEntry, &SkinCacheEntryForRayTracing = SkinCacheEntryForRayTracing]
740 Объявляет — FGPUSkinCacheEntry*& LocalSkinCacheEntry = *PtrSkinCacheEntry;
741 Вызывает FGPUSkinCache::Release(LocalSkinCacheEntry)
742 Объявляет — FGPUSkinCacheEntry* LocalSkinCacheEntryForRayTracing = SkinCacheEntryForRayTracing;
743 Вызывает FGPUSkinCache::Release(LocalSkinCacheEntryForRayTracing)
745 Записывает в *PtrSkinCacheEntry значение nullptr
746 Записывает в SkinCacheEntryForRayTracing значение nullptr
```

<a id="sym-1351583"></a>

## FSkeletalMeshObjectGPUSkin::InitMorphResources

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 758 · function

```
void FSkeletalMeshObjectGPUSkin::InitMorphResources()
```

AST · строки 758–779

```
760 Если (!bMorphResourcesInitialized)
762   Цикл — for( int32 LODIndex=0;LODIndex < LODs.Num();LODIndex++ )
764     Объявляет — FSkeletalMeshObjectLOD& SkelLOD = LODs[LODIndex];
767     Объявляет — const int32 LodIndexInMesh = SkelLOD.LODIndex;
768     Объявляет — const FSkeletalMeshLODRenderData& RenderData = SkelLOD.SkelMeshRenderData->LODRenderData[LodIndexInMesh];
770     Если (RenderData.GetNumVertices() > 0)
773       Объявляет — const FSkelMeshObjectLODInfo& MeshLODInfo = LODInfo[LODIndex];
774       Вызывает SkelLOD.InitMorphResources(MeshLODInfo, FeatureLevel)
777   Записывает в bMorphResourcesInitialized значение true
```

<a id="sym-1351584"></a>

## FSkeletalMeshObjectGPUSkin::Update

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 781 · function

```
void FSkeletalMeshObjectGPUSkin::Update(int32 LODIndex,const FSkinnedMeshSceneProxyDynamicData & InDynamicData,const FPrimitiveSceneProxy * InSceneProxy,const USkinnedAsset * InSkinnedAsset,const FMorphTargetWeightMap & InActiveMorphTargets,const TArray<float> & InMorphTargetWeights,EPreviousBoneTransformUpdateMode PreviousBoneTransformUpdateMode,const FExternalMorphWeightData & InExternalMorphWeightData)
```

AST · строки 781–817

```
791 Вызывает LLM_SCOPE(ELLMTag::SkeletalMesh)
794 Если ((!InActiveMorphTargets.IsEmpty() || !InExternalMorphWeightData.MorphSets.IsEmpty()))
797   Вызывает InitMorphResources()
802 Объявляет — const int32 NumBones = InDynamicData.bUseReferenceToLocalMatrices ? InDynamicData.ReferenceToLocalMatrices.Num() : InDynamicData.ComponentSpaceTransforms.Num();
803 Объявляет — FDynamicSkelMeshObjectDataGPUSkin* NewDynamicData = FDynamicSkelMeshObjectDataGPUSkin::Acquire(NumBones);
804 Вызывает NewDynamicData->InitDynamicSkelMeshObjectDataGPUSkin( InDynamicData, InSceneProxy, InSkinnedAsset, SkeletalMeshRenderData, this, LODIndex, InActiveMorphTargets, InMorphTargetWeights, PreviousBoneTransformUpdateMode, InExternalMorphWeightData)
816 Вызывает UpdateHandle.Update(NewDynamicData)
```

<a id="sym-1351585"></a>

## FSkeletalMeshObjectGPUSkin::UpdateSkinWeightBuffer

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 819 · function

```
void FSkeletalMeshObjectGPUSkin::UpdateSkinWeightBuffer(const TArrayView<const FSkelMeshComponentLODInfo> InLODInfo)
```

AST · строки 819–847

```
821 Цикл — for (int32 LODIndex = 0; LODIndex < LODs.Num(); LODIndex++)
823   Объявляет — FSkeletalMeshObjectLOD& SkelLOD = LODs[LODIndex];
826   Если (SkelLOD.SkelMeshRenderData->LODRenderData[LODIndex].GetNumVertices() > 0)
828     Объявляет — const FSkelMeshComponentLODInfo* CompLODInfo = InLODInfo.IsValidIndex(LODIndex) ? &InLODInfo[LODIndex] : nullptr;
830     Вызывает SkelLOD.UpdateSkinWeights(CompLODInfo, BoneTransformStorageMode)
834 Вызывает ENQUEUE_RENDER_COMMAND(UpdateSkinCacheSkinWeightBuffer)(UE::RenderCommandPipe::SkeletalMesh, [this](FRHICommandList& RHICmdList) { if (SkinCacheEntry) { FGPUSkinCache::UpdateSkinWeightBuffer(SkinCacheEntry); } if (SkinCacheEntryForRayTracing) { FGPUSkinCache::UpdateSkinWeightBuffer(SkinCacheEntryForRayTracing); } })
```

<a id="sym-1351586"></a>

## FSkeletalMeshObjectGPUSkin::UpdateSkinWeightBuffer::__anonc6b723ee0502

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 836 · function

```
FSkeletalMeshObjectGPUSkin::UpdateSkinWeightBuffer::__anonc6b723ee0502(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 836–846

```
835 Захват лямбды — [this]
837 Если (SkinCacheEntry)
839   Вызывает FGPUSkinCache::UpdateSkinWeightBuffer(SkinCacheEntry)
842 Если (SkinCacheEntryForRayTracing)
844   Вызывает FGPUSkinCache::UpdateSkinWeightBuffer(SkinCacheEntryForRayTracing)
```

<a id="sym-1351587"></a>

## FDynamicSkelMeshObjectDataGPUSkin::IsMorphUpdateNeeded

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 849 · function

```
bool FDynamicSkelMeshObjectDataGPUSkin::IsMorphUpdateNeeded(const FDynamicSkelMeshObjectDataGPUSkin * Previous,const FDynamicSkelMeshObjectDataGPUSkin * Current)
```

AST · строки 849–864

```
851 Если (!Previous)
853   Возвращает true
858 Если (Current->ExternalMorphWeightData.HasActiveMorphs() || Previous->ExternalMorphWeightData.HasActiveMorphs())
860   Возвращает true
863 Возвращает Previous->LODIndex != Current->LODIndex || !Previous->ActiveMorphTargetsEqual(Current->ActiveMorphTargets, Current->MorphTargetWeights)
```

<a id="sym-1351588"></a>

## FDynamicSkelMeshObjectDataGPUSkin::GetPreviousReferenceToLocal

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 866 · function

```
TConstArrayView<FMatrix44f> FDynamicSkelMeshObjectDataGPUSkin::GetPreviousReferenceToLocal(EGPUSkinCacheEntryMode Mode) const
```

AST · строки 866–869

```
868 Возвращает PreviousReferenceToLocal
```

<a id="sym-1351589"></a>

## FDynamicSkelMeshObjectDataGPUSkin::GetReferenceToLocal

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 871 · function

```
TConstArrayView<FMatrix44f> FDynamicSkelMeshObjectDataGPUSkin::GetReferenceToLocal(EGPUSkinCacheEntryMode Mode) const
```

AST · строки 871–880

```
873 Ветка препроцессора — #if RHI_RAYTRACING
874   Возвращает Mode == EGPUSkinCacheEntryMode::RayTracing && RayTracingLODIndex != LODIndex ? ReferenceToLocalForRayTracing : ReferenceToLocal
877   Ветка препроцессора — #else
878     Возвращает ReferenceToLocal
```

<a id="sym-1351590"></a>

## FDynamicSkelMeshObjectDataGPUSkin::GetLODIndex

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 882 · function

```
int32 FDynamicSkelMeshObjectDataGPUSkin::GetLODIndex(EGPUSkinCacheEntryMode Mode) const
```

AST · строки 882–889

```
884 Ветка препроцессора — #if RHI_RAYTRACING
885   Возвращает Mode == EGPUSkinCacheEntryMode::RayTracing ? RayTracingLODIndex : LODIndex
886   Ветка препроцессора — #else
887     Возвращает LODIndex
```

<a id="sym-1351591"></a>

## FSkeletalMeshObjectGPUSkin::IsSkinCacheEnabled

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 892 · function

```
bool FSkeletalMeshObjectGPUSkin::IsSkinCacheEnabled(EGPUSkinCacheEntryMode Mode) const
```

AST · строки 892–897

```
894 Возвращает FGPUSkinCache::IsGPUSkinCacheEnabled(FeatureLevel) && // Force skin cache enabled for ray tracing if the inline skinning technique was requested. (DynamicData->GPUSkinTechnique == ESkeletalMeshGPUSkinTechnique::GPUSkinCache || (DynamicData->GPUSkinTechnique == ESkeletalMeshGPUSkinTechnique::Inline && Mode == EGPUSkinCacheEntryMode::RayTracing))
```

<a id="sym-1351592"></a>

## FSkeletalMeshObjectGPUSkin::UpdateBufferData

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 899 · function

```
void FSkeletalMeshObjectGPUSkin::UpdateBufferData(FRHICommandList & RHICmdList,EGPUSkinCacheEntryMode Mode)
```

AST · строки 899–970

```
901 Объявляет — const int32 LODIndex = DynamicData->GetLODIndex(Mode);
902 Объявляет — FSkeletalMeshObjectLOD& LOD = LODs[LODIndex];
904 Если (Mode == EGPUSkinCacheEntryMode::Raster)
906   Вызывает UpdateMorphVertexBuffer(RHICmdList)
909 Если (BoneTransformAllocationMode == EBoneTransformAllocationMode::VertexFactory)
911   Объявляет — auto& VertexFactories = LOD.GPUSkinVertexFactories.VertexFactories;
912   Объявляет — const TArray<FSkelMeshRenderSection>& Sections = GetRenderSections(LODIndex);
913   Объявляет — const FName OwnerName = GetAssetPathName(LODIndex);
915   Объявляет — TConstArrayView<FMatrix44f> PreviousReferenceToLocalMatrices;
916   Объявляет — TConstArrayView<FMatrix44f> ReferenceToLocalMatrices = DynamicData->GetReferenceToLocal(Mode);
918   Если (Mode == EGPUSkinCacheEntryMode::Raster && DynamicData->PreviousBoneTransformUpdateMode != EPreviousBoneTransformUpdateMode::None)
920     Записывает в PreviousReferenceToLocalMatrices значение DynamicData->GetPreviousReferenceToLocal(Mode)
923   Если (LOD.UnifiedBoneBuffer)
925     Если (!PreviousReferenceToLocalMatrices.IsEmpty())
927       Объявляет — const bool bPrevious = true;
928       Вызывает LOD.UnifiedBoneBuffer->Update(RHICmdList, OwnerName, PreviousReferenceToLocalMatrices, bPrevious)
932     Объявляет — const bool bPrevious = false;
933     Вызывает LOD.UnifiedBoneBuffer->Update(RHICmdList, OwnerName, ReferenceToLocalMatrices, bPrevious)
937   Цикл — for (int32 SectionIdx = 0; SectionIdx < Sections.Num(); SectionIdx++)
939     Объявляет — const FSkelMeshRenderSection& Section = Sections[SectionIdx];
941     Если (!Section.IsValid())
943       Переходит к следующей итерации — continue;
946     Объявляет — FGPUBaseSkinVertexFactory* VertexFactory = VertexFactories[SectionIdx].Get();
948     Если (!LOD.UnifiedBoneBuffer)
950       Объявляет — FGPUBaseSkinVertexFactory::FShaderDataType& ShaderData = VertexFactory->GetShaderData();
952       Если (!PreviousReferenceToLocalMatrices.IsEmpty())
954         Объявляет — const bool bPrevious = true;
955         Вызывает ShaderData.UpdateBoneData(RHICmdList, OwnerName, PreviousReferenceToLocalMatrices, Section.BoneMap, ShaderData.GetBoneBufferForWriting(bPrevious).VertexBufferRHI)
959       Объявляет — const bool bPrevious = false;
960       Вызывает ShaderData.UpdateBoneData(RHICmdList, OwnerName, ReferenceToLocalMatrices, Section.BoneMap, ShaderData.GetBoneBufferForWriting(bPrevious).VertexBufferRHI)
964     Если (VertexFactory->IsUniformBufferValid())
966       Вызывает VertexFactory->UpdateUniformBuffer(RHICmdList, nullptr, nullptr)
```

<a id="sym-1351593"></a>

## FSkeletalMeshObjectGPUSkin::ProcessUpdatedDynamicData

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 972 · function

```
void FSkeletalMeshObjectGPUSkin::ProcessUpdatedDynamicData(FRHICommandList & RHICmdList,EGPUSkinCacheEntryMode Mode)
```

AST · строки 972–1256

```
974 Объявляет — const int32 LODIndex = DynamicData->GetLODIndex(Mode);
975 Объявляет — const uint32 BoneTransformFrameNumber = DynamicData->BoneTransformFrameNumber;
976 Объявляет — const uint32 CurrentRevisionNumber = DynamicData->RevisionNumber;
979 Записывает в SceneExtensionBoneBuffer значение {}
981 Объявляет — FSkeletalMeshObjectLOD& LOD = LODs[LODIndex];
982 Объявляет — FVertexFactoryData& VertexFactoryData = LOD.GPUSkinVertexFactories;
983 Объявляет — const FSkeletalMeshLODRenderData& LODData = SkeletalMeshRenderData->LODRenderData[LODIndex];
984 Объявляет — const TArray<FSkelMeshRenderSection>& Sections = GetRenderSections(LODIndex);
985 Объявляет — const FName OwnerName = GetAssetPathName(LODIndex);
987 Объявляет — const bool bHasWeightedActiveMorphs = DynamicData->NumWeightedActiveMorphTargets > 0;
988 Объявляет — const bool bHasExternalMorphs = DynamicData->ExternalMorphWeightData.HasActiveMorphs() && !DynamicData->ExternalMorphWeightData.MorphSets.IsEmpty();
990 Объявляет — const EShaderPlatform ShaderPlatform = GetFeatureLevelShaderPlatform(FeatureLevel);
991 Объявляет — const bool bIsMobile = IsMobilePlatform(ShaderPlatform);
993 Объявляет — bool bHasPreviousReferenceToLocal = false;
994 Объявляет — int32 PreviousRevisionNumber = CurrentRevisionNumber;
996 Если (Mode == EGPUSkinCacheEntryMode::Raster)
999   Записывает в bHasPreviousReferenceToLocal значение DynamicData->PreviousBoneTransformUpdateMode != EPreviousBoneTransformUpdateMode::None
1000   Записывает в PreviousRevisionNumber значение bHasPreviousReferenceToLocal ? DynamicData->PreviousRevisionNumber : INDEX_NONE
1003   Если (GEnableMorphTargets && LODData.GetNumVertices() > 0)
1005     Если (bHasWeightedActiveMorphs || bHasExternalMorphs)
1007       Обновляет bMorphNeedsUpdate операцией |= с GForceUpdateMorphTargets != 0
1009       Если (bMorphNeedsUpdate)
1011         Вызывает LOD.MorphVertexBufferPool->SetCurrentRevisionNumber(CurrentRevisionNumber)
1014       Записывает в MorphVertexBuffer значение &LOD.MorphVertexBufferPool->GetMorphVertexBufferForWriting()
1015       Записывает в MorphVertexBuffer->SectionIds значение DynamicData->SectionIdsUseByActiveMorphTargets
1018       Если (!MorphVertexBuffer->bHasBeenUpdated)
1020         Записывает в bMorphNeedsUpdate значение true
1023       Если (bMorphNeedsUpdate)
1025         Вызывает LOD.MorphVertexBufferPool->SetUpdatedFrameNumber(BoneTransformFrameNumber)
1029     Иначе
1029       Если (bMorphNeedsUpdate && LOD.MorphVertexBufferPool->IsInitialized())
1031         Записывает в MorphVertexBuffer значение &LOD.MorphVertexBufferPool->GetMorphVertexBufferForWriting()
1032         Записывает в MorphVertexBuffer->bNeedsInitialClear значение true
1033         Записывает в bMorphNeedsUpdate значение false
1035       Иначе
1037         Записывает в MorphVertexBuffer значение nullptr
1038         Записывает в bMorphNeedsUpdate значение false
1041   Иначе
1043     Записывает в MorphVertexBuffer значение nullptr
1044     Записывает в bMorphNeedsUpdate значение false
1048 Объявляет — const bool bGPUSkinCacheEnabled = GPUSkinCache && DynamicData->GPUSkinTechnique == ESkeletalMeshGPUSkinTechnique::GPUSkinCache && FGPUSkinCache::IsGPUSkinCacheEnabled(FeatureLevel);
1051 Если (!bGPUSkinCacheEnabled)
1053   Объявляет — bool bReleasedSkinCacheEntry = false;
1055   Если (SkinCacheEntry)
1057     Вызывает FGPUSkinCache::Release(SkinCacheEntry)
1058     Записывает в bReleasedSkinCacheEntry значение true
1061   Ветка препроцессора — #if RHI_RAYTRACING
1062     Если (SkinCacheEntryForRayTracing)
1064       Вызывает FGPUSkinCache::Release(SkinCacheEntryForRayTracing)
1065       Записывает в bReleasedSkinCacheEntry значение true
1068     Если (bReleasedSkinCacheEntry)
1071       Вызывает RayTracingGeometry.ReleaseRHI()
1072       Вызывает RayTracingGeometry.SetInitializer(FRayTracingGeometryInitializer{})
1077 Объявляет — TArray<FGPUSkinCache::FProcessEntrySection, TInlineAllocator<8>> ProcessEntrySections;
1079 Если (bGPUSkinCacheEnabled)
1081   Вызывает ProcessEntrySections.Reserve(Sections.Num())
1084 Если (LOD.UnifiedBoneBuffer)
1086   Вызывает LOD.UnifiedBoneBuffer->FlipBuffers()
1088   Если (bHasPreviousReferenceToLocal)
1090     Объявляет — const bool bPrevious = true;
1091     Вызывает LOD.UnifiedBoneBuffer->Allocate(RHICmdList, bPrevious)
1095   Объявляет — const bool bPrevious = false;
1096   Вызывает LOD.UnifiedBoneBuffer->Allocate(RHICmdList, bPrevious)
1100 Цикл — for (int32 SectionIdx = 0; SectionIdx < Sections.Num(); SectionIdx++)
1102   Объявляет — const FSkelMeshRenderSection& Section = Sections[SectionIdx];
1104   Если (!Section.IsValid())
1106     Переходит к следующей итерации — continue;
1109   Объявляет — FGPUBaseSkinVertexFactory* VertexFactory = VertexFactoryData.VertexFactories[SectionIdx].Get();
1110   Вызывает check(VertexFactory != nullptr)
1112   Объявляет — FGPUBaseSkinVertexFactory::FShaderDataType& ShaderData = VertexFactory->GetShaderData();
1113   Вызывает ShaderData.SetRevisionNumbers(CurrentRevisionNumber, PreviousRevisionNumber)
1114   Записывает в ShaderData.UpdatedFrameNumber значение BoneTransformFrameNumber
1116   Если (BoneTransformAllocationMode == EBoneTransformAllocationMode::VertexFactory)
1118     Объявляет — const auto AllocateBoneBuffer = [&](bool bPrevious) { FVertexBufferAndSRV& Buffer = ShaderData.GetBoneBufferForWriting(bPrevious); if (LOD.UnifiedBoneBuffer) { Buffer = LOD.UnifiedBoneBuffer->GetBuffer(bPrevious); } else { ShaderData.AllocateBoneBuffer(RHICmdList, VertexFactory->GetBoneBufferSize(), Buffer); } };
1131     Если (bHasPreviousReferenceToLocal)
1133       Объявляет — const bool bPrevious = true;
1134       Вызывает AllocateBoneBuffer(bPrevious)
1138     Объявляет — const bool bPrevious = false;
1139     Вызывает AllocateBoneBuffer(bPrevious)
1143   Объявляет — FGPUBaseSkinAPEXClothVertexFactory* ClothVertexFactory = VertexFactory->GetClothVertexFactory();
1144   Объявляет — FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType* ClothShaderData = nullptr;
1146   Объявляет — const bool bSectionUsingCloth = GEnableCloth && ClothVertexFactory != nullptr;
1147   Объявляет — const bool bSectionUsingMorph = Mode == EGPUSkinCacheEntryMode::Raster && MorphVertexBuffer && !bSectionUsingCloth && (bHasExternalMorphs || (bHasWeightedActiveMorphs && DynamicData->SectionIdsUseByActiveMorphTargets.Contains(SectionIdx)));
1149   Вызывает VertexFactory->UpdateMorphState(RHICmdList, bSectionUsingMorph)
1151   Объявляет — FMatrix44f ClothToLocal = FMatrix44f::Identity;
1152   Объявляет — const FClothSimulData* ClothSimulationData = nullptr;
1155   Если (bSectionUsingCloth)
1157     Записывает в ClothShaderData значение &ClothVertexFactory->GetClothShaderData()
1158     Записывает в ClothSimulationData значение DynamicData->ClothingSimData.Find(Section.CorrespondClothAssetIndex)
1159     Если (ClothSimulationData && ClothSimulationData->LODIndex > LODIndex)
1165       Записывает в ClothSimulationData значение nullptr
1168     Записывает в ClothShaderData->bEnabled значение ClothSimulationData != nullptr
1170     Если (ClothSimulationData)
1172       Записывает в ClothToLocal значение FMatrix44f(ClothSimulationData->ComponentRelativeTransform.ToMatrixWithScale())
1174       Если (!bGPUSkinCacheEnabled)
1176         Записывает в ClothShaderData->ClothBlendWeight значение DynamicData->ClothBlendWeight
1177         Записывает в ClothShaderData->WorldScale значение (FVector3f)WorldScale
1178         Вызывает ClothShaderData->UpdateClothSimulationData(RHICmdList, ClothSimulationData->Positions, ClothSimulationData->Normals, CurrentRevisionNumber, OwnerName)
1181         Записывает в ClothShaderData->GetClothToLocalForWriting() значение ClothToLocal
1186   Если (bGPUSkinCacheEnabled)
1188     Вызывает ProcessEntrySections.Emplace(FGPUSkinCache::FProcessEntrySection { .SourceVertexFactory = VertexFactory , .Section = &Section , .SectionIndex = SectionIdx , .ClothSimulationData = ClothSimulationData , .ClothToLocal = ClothToLocal })
1198   Если (Mode == EGPUSkinCacheEntryMode::Raster && DynamicData->GPUSkinTechnique != ESkeletalMeshGPUSkinTechnique::MeshDeformer && !bGPUSkinCacheEnabled)
1200     Если (BoneTransformAllocationMode == EBoneTransformAllocationMode::VertexFactory)
1202       Если (!VertexFactory->IsUniformBufferValid())
1204         Вызывает VertexFactory->UpdateUniformBuffer(RHICmdList, nullptr, nullptr)
1206       Иначе
1208         Вызывает VertexFactory->MarkUniformBufferDirty()
1214     Если (ClothSimulationData != nullptr && !bIsMobile)
1216       Вызывает ClothShaderData->EnableDoubleBuffer()
1221 Если (!ProcessEntrySections.IsEmpty())
1223   Объявляет — FGPUSkinCacheEntry*& InOutEntry = Mode == EGPUSkinCacheEntryMode::RayTracing ? SkinCacheEntryForRayTracing : SkinCacheEntry;
1225   Вызывает GPUSkinCache->ProcessEntry(RHICmdList, FGPUSkinCache::FProcessEntryInputs { .Mode = Mode , .Sections = ProcessEntrySections , .Skin = this , .TargetVertexFactory = VertexFactoryData.PassthroughVertexFactory.Get() , .MorphVertexBuffer = MorphVertexBuffer , .ClothVertexBuffer = &LODData.ClothVertexBuffer , .ClothWorldScale = (FVector3f)WorldScale , .ClothBlendWeight = DynamicData->ClothBlendWeight , .CurrentRevisionNumber = CurrentRevisionNumber , .LODIndex = LODIndex , .bRecreating = DynamicData->bRecreating != 0 }, InOutEntry)
1242 Если (Mode == EGPUSkinCacheEntryMode::Raster)
1244   Если (MorphVertexBuffer != nullptr && !LOD.MorphVertexBufferPool->IsDoubleBuffered() && // Mobile doesn't support motion blur so no need to double buffer morph deltas.
			!bIsMobile &&
			// Skin cache / mesh deformers don't need double buffered morph targets. !bGPUSkinCacheEnabled && DynamicData->GPUSkinTechnique != ESkeletalMeshGPUSkinTechnique::MeshDeformer)
1251     Вызывает LOD.MorphVertexBufferPool->EnableDoubleBuffer(RHICmdList)
1254   Записывает в bSupportsStaticRelevance значение true
```

<a id="sym-1351594"></a>

## FSkeletalMeshObjectGPUSkin::ProcessUpdatedDynamicData::__anonc6b723ee0602

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 1119 · function

```
FSkeletalMeshObjectGPUSkin::ProcessUpdatedDynamicData::__anonc6b723ee0602(bool bPrevious)
```

Лямбда AST · строки 1119–1129

```
1118 Захват лямбды — [&]
1120 Объявляет — FVertexBufferAndSRV& Buffer = ShaderData.GetBoneBufferForWriting(bPrevious);
1121 Если (LOD.UnifiedBoneBuffer)
1123   Записывает в Buffer значение LOD.UnifiedBoneBuffer->GetBuffer(bPrevious)
1125 Иначе
1127   Вызывает ShaderData.AllocateBoneBuffer(RHICmdList, VertexFactory->GetBoneBufferSize(), Buffer)
```

<a id="sym-1351595"></a>

## FSkeletalMeshObjectGPUSkin::UpdateRayTracingGeometry_Internal

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 1260 · function

```
void FSkeletalMeshObjectGPUSkin::UpdateRayTracingGeometry_Internal(FSkeletalMeshLODRenderData & LODModel,uint32 LODIndex,TArray<FBufferRHIRef> & VertexBuffers,FRayTracingGeometry & RayTracingGeometry,bool bAnySegmentUsesWorldPositionOffset,FSkeletalMeshObject * MeshObject)
```

AST с фрагментами · строки 1260–1389

```
1264 Если (IsRayTracingEnabled() && MeshObject->bSupportRayTracing)
1267   Объявляет — bool bRequireRecreatingRayTracingGeometry = LODIndex != RayTracingGeometry.LODIndex || MeshObject->bHiddenMaterialVisibilityDirtyForRayTracing || RayTracingGeometry.GetInitializer().Segments.Num() == 0;
1271   Если (!bRequireRecreatingRayTracingGeometry)
1273     Перебор — for (const FRayTracingGeometrySegment& Segment : RayTracingGeometry.GetInitializer().Segments)
1275       Если (Segment.VertexBuffer == nullptr)
1277         Записывает в bRequireRecreatingRayTracingGeometry значение true
1278         Выходит из ближайшего цикла или switch — break;
1282   Записывает в MeshObject->bHiddenMaterialVisibilityDirtyForRayTracing значение false
1284   Объявляет — auto PatchSegmentVertexBuffer = [&LODModel](FRayTracingGeometrySegment& Segment) { if (Segment.bEnabled) { checkf(Segment.VertexBuffer != nullptr, TEXT("Must provide valid vertex buffer when segment is enabled.")); } else if (Segment.VertexBuffer == nullptr) // TODO: Consider always doing this when !Segment.bEnabled { // TODO: RHIs should accept NULL VertexBuffer when Segment is disabled. // For now use the static PositionVertexBuffer as placeholder. // TODO: Consider also setting Segment.NumPrimitives = 0; in this case Segment.VertexBuffer = LODModel.StaticVertexBuffers.PositionVertexBuffer.GetRHI(); } };
1299   Если (bRequireRecreatingRayTracingGeometry)
1301     Объявляет — FBufferRHIRef IndexBufferRHI = LODModel.MultiSizeIndexContainer.GetIndexBuffer()->IndexBufferRHI;
1302     Объявляет — uint32 VertexBufferNumVertices = LODModel.StaticVertexBuffers.PositionVertexBuffer.GetNumVertices();
1303     Объявляет — uint32 VertexBufferStride = LODModel.StaticVertexBuffers.PositionVertexBuffer.GetStride();
1305     Объявляет — FRayTracingGeometryInitializer Initializer;
1307     Ветка препроцессора — #if !UE_BUILD_SHIPPING
1308       Если (MeshObject->DebugName.IsValid())
1310         Записывает в Initializer.DebugName значение MeshObject->DebugName
1312       Фрагмент с неоднозначным синтаксисом — else
1315     Объявляет — static const FName DefaultDebugName("FSkeletalMeshObject");
1316     Объявляет — static int32 DebugNumber = 0;
1317     Записывает в Initializer.DebugName значение FName(DefaultDebugName, DebugNumber++)
1320     Записывает в Initializer.OwnerName значение MeshObject->GetAssetPathName(LODIndex)
1321     Записывает в Initializer.IndexBuffer значение IndexBufferRHI
1322     Записывает в Initializer.GeometryType значение RTGT_Triangles
1323     Записывает в Initializer.bFastBuild значение true
1324     Записывает в Initializer.bAllowUpdate значение true
1326     Вызывает Initializer.Segments.Reserve(LODModel.RenderSections.Num())
1328     Цикл — for (int32 SectionIndex = 0; SectionIndex < LODModel.RenderSections.Num(); ++SectionIndex)
1330       Объявляет — const FSkelMeshRenderSection& Section = LODModel.RenderSections[SectionIndex];
1332       Объявляет — FRayTracingGeometrySegment Segment;
1333       Записывает в Segment.VertexBuffer значение VertexBuffers[SectionIndex]
1334       Записывает в Segment.VertexBufferElementType значение VET_Float3
1335       Записывает в Segment.VertexBufferStride значение VertexBufferStride
1336       Записывает в Segment.VertexBufferOffset значение 0
1337       Записывает в Segment.MaxVertices значение VertexBufferNumVertices
1338       Записывает в Segment.FirstPrimitive значение Section.BaseIndex / 3
1339       Записывает в Segment.NumPrimitives значение Section.NumTriangles
1342       Записывает в Segment.bEnabled значение !MeshObject->IsMaterialHidden(LODIndex, Section.MaterialIndex) && Section.IsValid() && Section.bVisibleInRayTracing
1344       Вызывает PatchSegmentVertexBuffer(Segment)
1346       Вызывает Initializer.Segments.Add(Segment)
1348       Обновляет Initializer.TotalPrimitiveCount операцией += с Segment.NumPrimitives
1351     Если (RayTracingGeometry.GetRHI() != nullptr)
1357       Вызывает RayTracingGeometry.GetRHI()->DisableLifetimeExtension()
1358       Вызывает RayTracingGeometry.ReleaseRHI()
1361     Записывает в Initializer.SourceGeometry значение LODModel.SourceRayTracingGeometry.GetRHI()
1363     Записывает в RayTracingGeometry.LODIndex значение LODIndex
1366     Вызывает RayTracingGeometry.SetInitializer(MoveTemp(Initializer))
1368   Иначе
1368     Если (!bAnySegmentUsesWorldPositionOffset)
1370       Вызывает check(LODModel.RenderSections.Num() == RayTracingGeometry.GetInitializer().Segments.Num())
1373       Цикл — for (int32 SectionIndex = 0; SectionIndex < LODModel.RenderSections.Num(); ++SectionIndex)
1375         Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // TODO: Shouldn't directly modify FRayTracingGeometry initializer FRayTracingGeometrySegment
1377         Записывает в & Segment значение RayTracingGeometry.Initializer.Segments[SectionIndex]
1378         Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Segment.VertexBuffer = VertexBuffers[SectionIndex];
1380         Записывает в Segment.VertexBufferOffset значение 0
1382         Вызывает PatchSegmentVertexBuffer(Segment)
1387   Вызывает RayTracingGeometry.SetRequiresUpdate(true)
```

<a id="sym-1351596"></a>

## FSkeletalMeshObjectGPUSkin::UpdateRayTracingGeometry_Internal::__anonc6b723ee0702

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 1285 · function

```
FSkeletalMeshObjectGPUSkin::UpdateRayTracingGeometry_Internal::__anonc6b723ee0702(FRayTracingGeometrySegment& Segment)
```

Лямбда AST · строки 1285–1297

```
1284 Захват лямбды — [&LODModel]
1286 Если (Segment.bEnabled)
1288   Вызывает checkf(Segment.VertexBuffer != nullptr, TEXT("Must provide valid vertex buffer when segment is enabled."))
1290 Иначе
1290   Если (Segment.VertexBuffer == nullptr)
1295     Записывает в Segment.VertexBuffer значение LODModel.StaticVertexBuffers.PositionVertexBuffer.GetRHI()
```

<a id="sym-1351597"></a>

## FSkeletalMeshObjectGPUSkin::UpdateRayTracingGeometry

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 1391 · function

```
void FSkeletalMeshObjectGPUSkin::UpdateRayTracingGeometry(FRHICommandListBase & RHICmdList,FSkeletalMeshLODRenderData & LODModel,uint32 LODIndex,TArray<FBufferRHIRef> & VertexBuffers)
```

AST · строки 1391–1396

```
1393 Объявляет — const bool bAnySegmentUsesWorldPositionOffset = DynamicData != nullptr ? DynamicData->bAnySegmentUsesWorldPositionOffset : false;
1395 Вызывает UpdateRayTracingGeometry_Internal(LODModel, LODIndex, VertexBuffers, RayTracingGeometry, bAnySegmentUsesWorldPositionOffset, this)
```

<a id="sym-1351598"></a>

## FSkeletalMeshObjectGPUSkin::IsExternalMorphSetActive

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 1400 · function

```
bool FSkeletalMeshObjectGPUSkin::IsExternalMorphSetActive(int32 MorphSetID,const FExternalMorphSet & MorphSet) const
```

AST · строки 1400–1407

```
1402 Объявляет — const FMorphTargetVertexInfoBuffers& CompressedBuffers = MorphSet.MorphBuffers;
1403 Объявляет — FExternalMorphSetWeights* WeightData = DynamicData->ExternalMorphWeightData.MorphSets.Find(MorphSetID);
1404 Возвращает (WeightData && WeightData->Weights.Num() == CompressedBuffers.GetNumMorphs() && WeightData->NumActiveMorphTargets > 0)
```

<a id="sym-1351599"></a>

## CalculateMorphDeltaBoundsAccum

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 1409 · function

```
void CalculateMorphDeltaBoundsAccum(const TArray<float> & MorphTargetWeights,const FMorphTargetVertexInfoBuffers & MorphTargetVertexInfoBuffers,FVector4 & MinAccumScale,FVector4 & MaxAccumScale,FVector4 & MaxScale)
```

AST · строки 1409–1436

```
1416 Цикл — for (uint32 i = 0; i < MorphTargetVertexInfoBuffers.GetNumMorphs(); i++)
1418   Объявляет — FVector4f MinMorphScale = MorphTargetVertexInfoBuffers.GetMinimumMorphScale(i);
1419   Объявляет — FVector4f MaxMorphScale = MorphTargetVertexInfoBuffers.GetMaximumMorphScale(i);
1421   Цикл — for (uint32 j = 0; j < 4; j++)
1423     Если (MorphTargetWeights.IsValidIndex(i))
1425       Обновляет MinAccumScale[j] операцией += с MorphTargetWeights[i] * MinMorphScale[j]
1426       Обновляет MaxAccumScale[j] операцией += с MorphTargetWeights[i] * MaxMorphScale[j]
1429     Объявляет — double AbsMorphScale = FMath::Max<double>(FMath::Abs(MinMorphScale[j]), FMath::Abs(MaxMorphScale[j]));
1430     Объявляет — double AbsAccumScale = FMath::Max<double>(FMath::Abs(MinAccumScale[j]), FMath::Abs(MaxAccumScale[j]));
1433     Записывает в MaxScale[j] значение FMath::Max(MaxScale[j], FMath::Max(AbsMorphScale, AbsAccumScale))
```

<a id="sym-1351600"></a>

## CalculateMorphDeltaBoundsIncludingExternalMorphs

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 1438 · function

```
void CalculateMorphDeltaBoundsIncludingExternalMorphs(const TArray<float> & MorphTargetWeights,const FMorphTargetVertexInfoBuffers & MorphTargetVertexInfoBuffers,const FExternalMorphSets & ExternalMorphSets,const TMap<int32,FExternalMorphSetWeights> & ExternalWeights,FVector4 & MorphScale,FVector4 & InvMorphScale)
```

AST · строки 1438–1485

```
1446 Объявляет — FVector4 MinAccumScale(0, 0, 0, 0);
1447 Объявляет — FVector4 MaxAccumScale(0, 0, 0, 0);
1448 Объявляет — FVector4 MaxScale(0, 0, 0, 0);
1451 Вызывает CalculateMorphDeltaBoundsAccum(MorphTargetWeights, MorphTargetVertexInfoBuffers, MinAccumScale, MaxAccumScale, MaxScale)
1454 Перебор — for (const auto& MorphSet : ExternalMorphSets)
1456   Объявляет — const int32 MorphSetID = MorphSet.Key;
1457   Объявляет — const FMorphTargetVertexInfoBuffers& CompressedBuffers = MorphSet.Value->MorphBuffers;
1458   Объявляет — const FExternalMorphSetWeights* WeightData = ExternalWeights.Find(MorphSetID);
1459   Вызывает check(WeightData)
1460   Вызывает CalculateMorphDeltaBoundsAccum(WeightData->Weights, CompressedBuffers, MinAccumScale, MaxAccumScale, MaxScale)
1463 Записывает в MaxScale[0] значение FMath::Max<double>(MaxScale[0], 1.0)
1464 Записывает в MaxScale[1] значение FMath::Max<double>(MaxScale[1], 1.0)
1465 Записывает в MaxScale[2] значение FMath::Max<double>(MaxScale[2], 1.0)
1466 Записывает в MaxScale[3] значение FMath::Max<double>(MaxScale[3], 1.0)
1468 Объявляет — const double ScaleToInt24 = 16777216.0;
1470 Записывает в MorphScale значение FVector4 ( ScaleToInt24 / (MaxScale[0]), ScaleToInt24 / (MaxScale[1]), ScaleToInt24 / (MaxScale[2]), ScaleToInt24 / (MaxScale[3]) )
1478 Записывает в InvMorphScale значение FVector4 ( MaxScale[0] / ScaleToInt24, MaxScale[1] / ScaleToInt24, MaxScale[2] / ScaleToInt24, MaxScale[3] / ScaleToInt24 )
```

<a id="sym-1351601"></a>

## FSkeletalMeshObjectGPUSkin::UpdateMorphVertexBuffer

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 1487 · function

```
void FSkeletalMeshObjectGPUSkin::UpdateMorphVertexBuffer(FRHICommandList & RHICmdList)
```

AST · строки 1487–1592

```
1489 Если (!MorphVertexBuffer)
1491   Завершает вызов без значения
1494 Если (bMorphNeedsUpdate)
1496   Объявляет — const EGPUSkinCacheEntryMode Mode = EGPUSkinCacheEntryMode::Raster;
1497   Объявляет — const int32 LODIndex = DynamicData->GetLODIndex(Mode);
1498   Объявляет — const FSkeletalMeshLODRenderData& LODData = SkeletalMeshRenderData->LODRenderData[LODIndex];
1499   Объявляет — FSkeletalMeshObjectLOD& LOD = LODs[LODIndex];
1501   Если (UseGPUMorphTargets(FeatureLevel))
1504     Объявляет — int32 NumMorphSets = 1;
1505     Перебор — for (const auto& MorphSet : DynamicData->ExternalMorphSets)
1507       Если (IsExternalMorphSetActive(MorphSet.Key, *MorphSet.Value))
1509         Операция — NumMorphSets++
1513     Объявляет — int32 MorphSetIndex = 0;
1516     Объявляет — FVector4 MorphScale;
1517     Объявляет — FVector4 InvMorphScale;
1519     Вызывает SCOPE_CYCLE_COUNTER(STAT_MorphVertexBuffer_ApplyDelta)
1520     Вызывает CalculateMorphDeltaBoundsIncludingExternalMorphs( DynamicData->MorphTargetWeights, LODData.MorphTargetVertexInfoBuffers, DynamicData->ExternalMorphSets, DynamicData->ExternalMorphWeightData.MorphSets, MorphScale, InvMorphScale)
1530     Вызывает ensureAlways(DynamicData->MorphTargetWeights.Num() == LODData.MorphTargetVertexInfoBuffers.GetNumMorphs())
1531     Вызывает LOD.UpdateMorphVertexBufferGPU( RHICmdList, DynamicData->MorphTargetWeights, LODData.MorphTargetVertexInfoBuffers, DynamicData->SectionIdsUseByActiveMorphTargets, GetDebugName(), Mode, *MorphVertexBuffer, true, // Only clear the morph vertex buffer at the first morph set. (MorphSetIndex == NumMorphSets-1), MorphScale, InvMorphScale)
1544     Операция — MorphSetIndex++
1547     Перебор — for (const auto& MorphSet : DynamicData->ExternalMorphSets)
1549       Объявляет — const int32 MorphSetID = MorphSet.Key;
1550       Объявляет — const FMorphTargetVertexInfoBuffers& CompressedBuffers = MorphSet.Value->MorphBuffers;
1551       Объявляет — FExternalMorphSetWeights* WeightData = DynamicData->ExternalMorphWeightData.MorphSets.Find(MorphSetID);
1552       Вызывает check(WeightData)
1553       Если (IsExternalMorphSetActive(MorphSetID, *MorphSet.Value))
1555         Вызывает LOD.UpdateMorphVertexBufferGPU( RHICmdList, WeightData->Weights, CompressedBuffers, DynamicData->SectionIdsUseByActiveMorphTargets, GetDebugName(), Mode, *MorphVertexBuffer, false, // Don't clear the vertex buffer as we already did with the standard morph targets above. (MorphSetIndex == NumMorphSets - 1), MorphScale, InvMorphScale)
1567         Операция — MorphSetIndex++
1572     Вызывает check(NumMorphSets == MorphSetIndex)
1574   Иначе
1577     Объявляет — const bool bSkinCacheEnabled = IsSkinCacheEnabled(EGPUSkinCacheEntryMode::Raster);
1578     Вызывает LOD.UpdateMorphVertexBufferCPU(RHICmdList, DynamicData->ActiveMorphTargets, DynamicData->MorphTargetWeights, DynamicData->SectionIdsUseByActiveMorphTargets, bSkinCacheEnabled, *MorphVertexBuffer)
1581 Иначе
1581   Если (MorphVertexBuffer->bNeedsInitialClear && MorphVertexBuffer->GetUAV())
1583     Вызывает SCOPED_DRAW_EVENTF(RHICmdList, MorphInitialClear, TEXT("MorphInitialClear"))
1584     Вызывает RHICmdList.Transition(FRHITransitionInfo(MorphVertexBuffer->GetUAV(), ERHIAccess::Unknown, ERHIAccess::UAVCompute))
1585     Вызывает RHICmdList.ClearUAVUint(MorphVertexBuffer->GetUAV(), FUintVector4(0, 0, 0, 0))
1586     Вызывает RHICmdList.Transition(FRHITransitionInfo(MorphVertexBuffer->GetUAV(), ERHIAccess::UAVCompute, RHICmdList.IsAsyncCompute() ? ERHIAccess::SRVCompute : ERHIAccess::SRVMask))
1589 Записывает в MorphVertexBuffer->bNeedsInitialClear значение false
1590 Записывает в MorphVertexBuffer->bHasBeenUpdated значение true
1591 Записывает в bMorphNeedsUpdate значение false
```

<a id="sym-1351602"></a>

## FGPUMorphUpdateCS::FGPUMorphUpdateCS

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 1596 · prototype

```
FGPUMorphUpdateCS::FGPUMorphUpdateCS()
```

Явное объявление · строки 1596–1596

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1351603"></a>

## FGPUMorphUpdateCS::FGPUMorphUpdateCS

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 1598 · function

```
FGPUMorphUpdateCS::FGPUMorphUpdateCS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 1598–1611

```
1599 Инициализирует — : FGlobalShader(Initializer)
1601 Вызывает MorphVertexBufferParameter.Bind(Initializer.ParameterMap, TEXT("MorphVertexBuffer"))
1603 Вызывает MorphTargetWeightsParameter.Bind(Initializer.ParameterMap, TEXT("MorphTargetWeights"))
1604 Вызывает MorphTargetBatchOffsetsParameter.Bind(Initializer.ParameterMap, TEXT("MorphTargetBatchOffsets"))
1605 Вызывает MorphTargetGroupOffsetsParameter.Bind(Initializer.ParameterMap, TEXT("MorphTargetGroupOffsets"))
1606 Вызывает PositionScaleParameter.Bind(Initializer.ParameterMap, TEXT("PositionScale"))
1607 Вызывает PrecisionParameter.Bind(Initializer.ParameterMap, TEXT("Precision"))
1608 Вызывает NumGroupsParameter.Bind(Initializer.ParameterMap, TEXT("NumGroups"))
1610 Вызывает MorphDataBufferParameter.Bind(Initializer.ParameterMap, TEXT("MorphDataBuffer"))
```

<a id="sym-1351604"></a>

## FGPUMorphUpdateCS::SetParameters

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 1613 · function

```
void FGPUMorphUpdateCS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FVector4 & LocalScale,const FMorphTargetVertexInfoBuffers & MorphTargetVertexInfoBuffers,FMorphVertexBuffer & MorphVertexBuffer,uint32 NumGroups,uint32 BatchOffsets[MorphTargetDispatchBatchSize],uint32 GroupOffsets[MorphTargetDispatchBatchSize],float Weights[MorphTargetDispatchBatchSize])
```

AST · строки 1613–1635

```
1623 Вызывает SetUAVParameter(BatchedParameters, MorphVertexBufferParameter, MorphVertexBuffer.GetUAV())
1625 Вызывает SetShaderValue(BatchedParameters, PositionScaleParameter, (FVector4f)LocalScale)
1626 Объявляет — FVector2f Precision = { MorphTargetVertexInfoBuffers.GetPositionPrecision(), MorphTargetVertexInfoBuffers.GetTangentZPrecision() };
1627 Вызывает SetShaderValue(BatchedParameters, PrecisionParameter, Precision)
1628 Вызывает SetShaderValue(BatchedParameters, NumGroupsParameter, NumGroups)
1630 Вызывает SetSRVParameter(BatchedParameters, MorphDataBufferParameter, MorphTargetVertexInfoBuffers.MorphDataSRV)
1632 Вызывает SetShaderValue(BatchedParameters, MorphTargetBatchOffsetsParameter, *(uint32(*)[MorphTargetDispatchBatchSize]) BatchOffsets)
1633 Вызывает SetShaderValue(BatchedParameters, MorphTargetGroupOffsetsParameter, *(uint32(*)[MorphTargetDispatchBatchSize]) GroupOffsets)
1634 Вызывает SetShaderValue(BatchedParameters, MorphTargetWeightsParameter, *(float(*)[MorphTargetDispatchBatchSize]) Weights)
```

<a id="sym-1351605"></a>

## FGPUMorphUpdateCS::Dispatch

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 1637 · function

```
void FGPUMorphUpdateCS::Dispatch(FRHICommandList & RHICmdList,uint32 Size)
```

AST · строки 1637–1641

```
1639 Объявляет — const FIntVector DispatchSize = FComputeShaderUtils::GetGroupCountWrapped(Size);
1640 Вызывает RHICmdList.DispatchComputeShader(DispatchSize.X, DispatchSize.Y, DispatchSize.Z)
```

<a id="sym-1351606"></a>

## FGPUMorphUpdateCS::UnsetParameters

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 1643 · function

```
void FGPUMorphUpdateCS::UnsetParameters(FRHIBatchedShaderUnbinds & BatchedUnbinds)
```

Передаёт управление UnsetUAVParameter с аргументами BatchedUnbinds, MorphVertexBufferParameter. Сам вызов записан как отдельная инструкция.

AST · строки 1643–1646

```
1645 Вызывает UnsetUAVParameter(BatchedUnbinds, MorphVertexBufferParameter)
```

<a id="sym-1351607"></a>

## FGPUMorphUpdateCS::ShouldCompilePermutation

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 1648 · function

```
bool FGPUMorphUpdateCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат IsFeatureLevelSupported с аргументами Parameters.Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1648–1651

```
1650 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-1351608"></a>

## FGPUMorphNormalizeCS::FGPUMorphNormalizeCS

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 1655 · prototype

```
FGPUMorphNormalizeCS::FGPUMorphNormalizeCS()
```

Явное объявление · строки 1655–1655

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1351609"></a>

## FGPUMorphNormalizeCS::FGPUMorphNormalizeCS

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 1657 · function

```
FGPUMorphNormalizeCS::FGPUMorphNormalizeCS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 1657–1663

```
1658 Инициализирует — : FGlobalShader(Initializer)
1660 Вызывает MorphVertexBufferParameter.Bind(Initializer.ParameterMap, TEXT("MorphVertexBuffer"))
1661 Вызывает PositionScaleParameter.Bind(Initializer.ParameterMap, TEXT("PositionScale"))
1662 Вызывает NumVerticesParameter.Bind(Initializer.ParameterMap, TEXT("NumVertices"))
```

<a id="sym-1351610"></a>

## FGPUMorphNormalizeCS::ShouldCompilePermutation

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 1665 · function

```
bool FGPUMorphNormalizeCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат IsFeatureLevelSupported с аргументами Parameters.Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1665–1668

```
1667 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-1351611"></a>

## FGPUMorphNormalizeCS::SetParameters

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 1670 · function

```
void FGPUMorphNormalizeCS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FVector4 & InvLocalScale,const FMorphTargetVertexInfoBuffers & MorphTargetVertexInfoBuffers,FMorphVertexBuffer & MorphVertexBuffer,uint32 NumVertices)
```

AST · строки 1670–1675

```
1672 Вызывает SetUAVParameter(BatchedParameters, MorphVertexBufferParameter, MorphVertexBuffer.GetUAV())
1673 Вызывает SetShaderValue(BatchedParameters, PositionScaleParameter, (FVector4f)InvLocalScale)
1674 Вызывает SetShaderValue(BatchedParameters, NumVerticesParameter, NumVertices)
```

<a id="sym-1351612"></a>

## FGPUMorphNormalizeCS::Dispatch

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 1677 · function

```
void FGPUMorphNormalizeCS::Dispatch(FRHICommandList & RHICmdList,uint32 NumVertices)
```

AST · строки 1677–1681

```
1679 Объявляет — FIntVector DispatchSize = FComputeShaderUtils::GetGroupCountWrapped(NumVertices, 64);
1680 Вызывает RHICmdList.DispatchComputeShader(DispatchSize.X, DispatchSize.Y, DispatchSize.Z)
```

<a id="sym-1351613"></a>

## FGPUMorphNormalizeCS::UnsetParameters

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 1683 · function

```
void FGPUMorphNormalizeCS::UnsetParameters(FRHIBatchedShaderUnbinds & BatchedUnbinds)
```

Передаёт управление UnsetUAVParameter с аргументами BatchedUnbinds, MorphVertexBufferParameter. Сам вызов записан как отдельная инструкция.

AST · строки 1683–1686

```
1685 Вызывает UnsetUAVParameter(BatchedUnbinds, MorphVertexBufferParameter)
```

<a id="sym-1351614"></a>

## FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectLOD::FSkeletalMeshObjectLOD

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 1690 · function

```
FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectLOD::FSkeletalMeshObjectLOD(FSkeletalMeshRenderData * InSkelMeshRenderData,int32 InLOD,ERHIFeatureLevel::Type InFeatureLevel,FMorphVertexBufferPool * InRecreateBufferPool,ESkeletalMeshGPUSkinTechnique InSkinTechnique)
```

Границы Ctags · строки 1690–1709

```
1701 Если (InRecreateBufferPool)
1703   Записывает в MorphVertexBufferPool значение InRecreateBufferPool
1705 Иначе
1707   Записывает в MorphVertexBufferPool значение new FMorphVertexBufferPool(InSkelMeshRenderData, LODIndex, FeatureLevel)
```

<a id="sym-1351615"></a>

## FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectLOD::UpdateMorphVertexBufferGPU

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 1711 · function

```
void FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectLOD::UpdateMorphVertexBufferGPU(FRHICommandList & RHICmdList,const TArray<float> & MorphTargetWeights,const FMorphTargetVertexInfoBuffers & MorphTargetVertexInfoBuffers,const TArray<int32> & SectionIdsUseByActiveMorphTargets,const FName & OwnerName,EGPUSkinCacheEntryMode Mode,FMorphVertexBuffer & InMorphVertexBuffer,bool bClearMorphVertexBuffer,bool bNormalizePass,const FVector4 & MorphScale,const FVector4 & InvMorphScale)
```

Границы Ctags · строки 1711–1834

```
1724 Вызывает check(InMorphVertexBuffer.VertexBufferRHI)
1726 Вызывает SCOPE_CYCLE_COUNTER(STAT_MorphVertexBuffer_Update)
1729 Объявляет — FSkeletalMeshLODRenderData& LodData = SkelMeshRenderData->LODRenderData[LODIndex];
1731 Объявляет — const bool bUseGPUMorphTargets = UseGPUMorphTargets(FeatureLevel);
1732 Вызывает InMorphVertexBuffer.RecreateResourcesIfRequired(RHICmdList, bUseGPUMorphTargets)
1734 Вызывает RHI_BREADCRUMB_EVENT_STAT_F(RHICmdList, MorphTargets, "MorphUpdate", "MorphUpdate%s_%s_LOD%d LodVertices=%d Batches=%d" , RHI_BREADCRUMB_FORCE_STRING_LITERAL(Mode == EGPUSkinCacheEntryMode::RayTracing ? TEXT("[RT]") : TEXT("")) , OwnerName , LODIndex , LodData.GetNumVertices() , MorphTargetVertexInfoBuffers.GetNumBatches() )
1742 Вызывает RHICmdList.Transition(FRHITransitionInfo(InMorphVertexBuffer.GetUAV(), ERHIAccess::Unknown, ERHIAccess::UAVCompute))
1743 Если (bClearMorphVertexBuffer)
1745   Вызывает RHICmdList.ClearUAVUint(InMorphVertexBuffer.GetUAV(), FUintVector4(0, 0, 0, 0))
1748 Если (MorphTargetVertexInfoBuffers.IsRHIInitialized() && (MorphTargetVertexInfoBuffers.GetNumMorphs() > 0))
1751   Вызывает SCOPED_DRAW_EVENTF(RHICmdList, MorphUpdateScatter, TEXT("Scatter"))
1753   Вызывает RHICmdList.Transition(FRHITransitionInfo(InMorphVertexBuffer.GetUAV(), ERHIAccess::UAVCompute, ERHIAccess::UAVCompute))
1754   Вызывает RHICmdList.BeginUAVOverlap(InMorphVertexBuffer.GetUAV())
1759   Объявляет — TShaderMapRef<FGPUMorphUpdateCS> GPUMorphUpdateCS(GetGlobalShaderMap(FeatureLevel));
1761   Объявляет — uint32 InputMorphStartIndex = 0;
1762   Цикл с условием — while (InputMorphStartIndex < MorphTargetVertexInfoBuffers.GetNumMorphs())
1764     Объявляет — uint32 BatchOffsets[FGPUMorphUpdateCS::MorphTargetDispatchBatchSize];
1765     Объявляет — uint32 GroupOffsets[FGPUMorphUpdateCS::MorphTargetDispatchBatchSize];
1766     Объявляет — float Weights[FGPUMorphUpdateCS::MorphTargetDispatchBatchSize];
1768     Объявляет — uint32 NumBatches = 0;
1769     Объявляет — uint32 NumOutputMorphs = 0;
1770     Цикл с условием — while (InputMorphStartIndex < MorphTargetVertexInfoBuffers.GetNumMorphs() && NumOutputMorphs < FGPUMorphUpdateCS::MorphTargetDispatchBatchSize)
1772       Если (MorphTargetWeights.IsValidIndex(InputMorphStartIndex) && MorphTargetWeights[InputMorphStartIndex] != 0.0f)
1774         Записывает в BatchOffsets[NumOutputMorphs] значение MorphTargetVertexInfoBuffers.GetBatchStartOffset(InputMorphStartIndex)
1775         Записывает в GroupOffsets[NumOutputMorphs] значение NumBatches
1776         Записывает в Weights[NumOutputMorphs] значение MorphTargetWeights[InputMorphStartIndex]
1777         Операция — NumOutputMorphs++
1779         Обновляет NumBatches операцией += с MorphTargetVertexInfoBuffers.GetNumBatches(InputMorphStartIndex)
1781       Операция — InputMorphStartIndex++
1784     Цикл — for (uint32 i = NumOutputMorphs; i < FGPUMorphUpdateCS::MorphTargetDispatchBatchSize; i++)
1786       Записывает в BatchOffsets[i] значение 0
1787       Записывает в GroupOffsets[i] значение NumBatches
1788       Записывает в Weights[i] значение 0.0f
1791     Вызывает SetComputePipelineState(RHICmdList, GPUMorphUpdateCS.GetComputeShader())
1793     Вызывает SetShaderParametersLegacyCS( RHICmdList, GPUMorphUpdateCS, MorphScale, MorphTargetVertexInfoBuffers, InMorphVertexBuffer, NumBatches, BatchOffsets, GroupOffsets, Weights)
1804     Вызывает GPUMorphUpdateCS->Dispatch(RHICmdList, NumBatches)
1807   Вызывает UnsetShaderParametersLegacyCS(RHICmdList, GPUMorphUpdateCS)
1809   Вызывает RHICmdList.EndUAVOverlap(InMorphVertexBuffer.GetUAV())
1812   Если (bNormalizePass)
1814     Вызывает SCOPED_DRAW_EVENTF(RHICmdList, MorphUpdateNormalize, TEXT("Normalize"))
1816     Вызывает RHICmdList.Transition(FRHITransitionInfo(InMorphVertexBuffer.GetUAV(), ERHIAccess::UAVCompute, ERHIAccess::UAVCompute))
1823     Объявляет — TShaderMapRef<FGPUMorphNormalizeCS> GPUMorphNormalizeCS(GetGlobalShaderMap(FeatureLevel));
1825     Вызывает SetComputePipelineState(RHICmdList, GPUMorphNormalizeCS.GetComputeShader())
1826     Вызывает SetShaderParametersLegacyCS(RHICmdList, GPUMorphNormalizeCS, InvMorphScale, MorphTargetVertexInfoBuffers, InMorphVertexBuffer, InMorphVertexBuffer.GetNumVerticies())
1827     Вызывает GPUMorphNormalizeCS->Dispatch(RHICmdList, InMorphVertexBuffer.GetNumVerticies())
1828     Вызывает UnsetShaderParametersLegacyCS(RHICmdList, GPUMorphNormalizeCS)
1831     Вызывает RHICmdList.Transition(FRHITransitionInfo(InMorphVertexBuffer.GetUAV(), ERHIAccess::UAVCompute, RHICmdList.IsAsyncCompute() ? ERHIAccess::SRVCompute : ERHIAccess::VertexOrIndexBuffer | ERHIAccess::SRVMask))
```

<a id="sym-1351616"></a>

## GetSkinWeightVertexBufferInfo

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 1836 · function

```
FSkinWeightVertexBufferInfo GetSkinWeightVertexBufferInfo(const FSkinWeightVertexBuffer * Buffer)
```

AST · строки 1836–1853

```
1838 Объявляет — FSkinWeightVertexBufferInfo Info;
1840 Если (Buffer)
1842   Записывает в Info.InputWeightStreamSRV значение Buffer->GetDataVertexBuffer()->GetSRV()
1843   Записывает в Info.InputWeightLookupStreamSRV значение Buffer->GetLookupVertexBuffer()->GetSRV()
1844   Записывает в Info.InputWeightIndexSize значение Buffer->GetBoneIndexByteSize() | (Buffer->GetBoneWeightByteSize() << 8)
1845   Записывает в Info.InputWeightStride значение Buffer->GetConstantInfluencesVertexStride()
1846   Записывает в Info.MaxBoneInfluences значение Buffer->GetMaxBoneInfluences()
1847   Записывает в Info.BoneInfluenceType значение Buffer->GetBoneInfluenceType()
1848   Записывает в Info.bUse16BitBoneIndex значение Buffer->Use16BitBoneIndex()
1849   Записывает в Info.bUse16BitBoneWeight значение Buffer->Use16BitBoneWeight()
1852 Возвращает Info
```

<a id="sym-1351617"></a>

## FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectLOD::UpdateSkinWeights

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 1855 · function

```
void FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectLOD::UpdateSkinWeights(const FSkelMeshComponentLODInfo * CompLODInfo,EBoneTransformStorageMode InBoneTransformStorageMode)
```

Границы Ctags · строки 1855–1885

```
1857 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FSkeletalMeshObjectLOD_UpdateSkinWeights)
1859 Вызывает check(SkelMeshRenderData)
1860 Вызывает check(SkelMeshRenderData->LODRenderData.IsValidIndex(LODIndex))
1863 Объявляет — FSkeletalMeshLODRenderData& LODData = SkelMeshRenderData->LODRenderData[LODIndex];
1864 Если (CompLODInfo)
1866   Объявляет — const FSkinWeightVertexBuffer* NewMeshObjectWeightBuffer = FSkeletalMeshObject::GetSkinWeightVertexBuffer(LODData, CompLODInfo);
1867   Если (MeshObjectWeightBuffer != NewMeshObjectWeightBuffer)
1869     Записывает в MeshObjectWeightBuffer значение NewMeshObjectWeightBuffer
1871     Объявляет — FVertexFactoryBuffers VertexBuffers;
1872     Вызывает GetVertexBuffers(VertexBuffers, LODData, InBoneTransformStorageMode)
1874     Объявляет — FSkeletalMeshObjectLOD* Self = this;
1876     Вызывает ENQUEUE_RENDER_COMMAND(UpdateSkinWeightsGPUSkin)(UE::RenderCommandPipe::SkeletalMesh, [NewMeshObjectWeightBuffer, VertexBuffers, Self](FRHICommandList& RHICmdList) mutable { Self->MeshObjectWeightBuffer_RenderThread = GetSkinWeightVertexBufferInfo(VertexBuffers.SkinWeightVertexBuffer); Self->GPUSkinVertexFactories.UpdateVertexFactoryData(VertexBuffers); })
```

<a id="sym-1351618"></a>

## FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectLOD::UpdateSkinWeights::__anonc6b723ee0802

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 1878 · function

```
FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectLOD::UpdateSkinWeights::__anonc6b723ee0802(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 1878–1882

```
1877 Захват лямбды — [NewMeshObjectWeightBuffer, VertexBuffers, Self]
1879 Записывает в Self->MeshObjectWeightBuffer_RenderThread значение GetSkinWeightVertexBufferInfo(VertexBuffers.SkinWeightVertexBuffer)
1881 Вызывает Self->GPUSkinVertexFactories.UpdateVertexFactoryData(VertexBuffers)
```

<a id="sym-1351619"></a>

## FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectLOD::UpdateMorphVertexBufferCPU

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 1887 · function

```
void FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectLOD::UpdateMorphVertexBufferCPU(FRHICommandList & RHICmdList,const FMorphTargetWeightMap & InActiveMorphTargets,const TArray<float> & MorphTargetWeights,const TArray<int32> & SectionIdsUseByActiveMorphTargets,bool bGPUSkinCacheEnabled,FMorphVertexBuffer & InMorphVertexBuffer)
```

Границы Ctags · строки 1887–2012

```
1895 Вызывает SCOPE_CYCLE_COUNTER(STAT_MorphVertexBuffer_Update)
1896 Вызывает check(IsValidRef(InMorphVertexBuffer.VertexBufferRHI))
1899 Объявляет — FSkeletalMeshLODRenderData& LodData = SkelMeshRenderData->LODRenderData[LODIndex];
1902 Объявляет — const int32 RecomputeTangentsMode = FGPUSkinCache::GetGPUSkinCacheRecomputeTangentsMode(FeatureLevel);
1903 Объявляет — bool bAllSectionsDoGPURecomputeTangent = bGPUSkinCacheEnabled && RecomputeTangentsMode > 0;
1904 Если (bAllSectionsDoGPURecomputeTangent && RecomputeTangentsMode == 2)
1906   Цикл — for (int32 i = 0; i < LodData.RenderSections.Num(); ++i)
1908     Объявляет — const FSkelMeshRenderSection& RenderSection = LodData.RenderSections[i];
1909     Если (RenderSection.NumTriangles > 0 && !RenderSection.bRecomputeTangent)
1911       Записывает в bAllSectionsDoGPURecomputeTangent значение false
1912       Выходит из ближайшего цикла или switch — break;
1918 Объявляет — bool bBlendTangentsOnCPU = !bAllSectionsDoGPURecomputeTangent;
1920 Объявляет — const bool bUseGPUMorphTargets = UseGPUMorphTargets(FeatureLevel);
1921 Вызывает InMorphVertexBuffer.RecreateResourcesIfRequired(RHICmdList, bUseGPUMorphTargets)
1923 Объявляет — uint32 Size = LodData.GetNumVertices() * sizeof(FMorphGPUSkinVertex);
1925 Объявляет — FMorphGPUSkinVertex* Buffer = nullptr;
1927 Вызывает SCOPE_CYCLE_COUNTER(STAT_MorphVertexBuffer_Alloc)
1928 Записывает в Buffer значение (FMorphGPUSkinVertex*)FMemory::Malloc(Size)
1932 Вызывает SCOPE_CYCLE_COUNTER(STAT_MorphVertexBuffer_Init)
1934 Если (bBlendTangentsOnCPU)
1937   Объявляет — int32 vertsToAdd = static_cast<int32>(LodData.GetNumVertices()) - MorphAccumulatedWeightArray.Num();
1938   Если (vertsToAdd > 0)
1940     Вызывает MorphAccumulatedWeightArray.AddUninitialized(vertsToAdd)
1943   Вызывает FMemory::Memzero(MorphAccumulatedWeightArray.GetData(), sizeof(float)*LodData.GetNumVertices())
1947 Вызывает FMemory::Memzero(&Buffer[0], sizeof(FMorphGPUSkinVertex)*LodData.GetNumVertices())
1951 Вызывает SCOPE_CYCLE_COUNTER(STAT_MorphVertexBuffer_ApplyDelta)
1953 Объявляет — const float MorphTargetMaxBlendWeight = UE::SkeletalRender::Settings::GetMorphTargetMaxBlendWeight();
1956 Перебор — for(const TTuple<const UMorphTarget*, int32>& MorphItem: InActiveMorphTargets)
1958   Объявляет — const UMorphTarget* MorphTarget = MorphItem.Key;
1959   Объявляет — const int32 WeightIndex = MorphItem.Value;
1960   Вызывает checkSlow(MorphTarget != nullptr)
1961   Вызывает checkSlow(MorphTarget->HasDataForLOD(LODIndex))
1962   Объявляет — const float MorphTargetWeight = MorphTargetWeights.IsValidIndex(WeightIndex) ? MorphTargetWeights[WeightIndex] : 0.0f;
1963   Объявляет — const float MorphAbsWeight = FMath::Abs(MorphTargetWeight);
1964   Вызывает checkSlow(MorphAbsWeight >= MinMorphTargetBlendWeight && MorphAbsWeight <= MorphTargetMaxBlendWeight)
1967   Цикл — for (FMorphTargetDeltaIterator DeltaIt = MorphTarget->GetDeltaIteratorForLOD(LODIndex); !DeltaIt.AtEnd(); ++DeltaIt)
1969     Если (ensure(DeltaIt->SourceIdx < LodData.GetNumVertices()))
1971       Объявляет — FMorphGPUSkinVertex& DestVertex = Buffer[DeltaIt->SourceIdx];
1972       Обновляет DestVertex.DeltaPosition операцией += с DeltaIt->PositionDelta * MorphTargetWeight
1975       Если (bBlendTangentsOnCPU)
1977         Обновляет DestVertex.DeltaTangentZ операцией += с DeltaIt->TangentZDelta * MorphTargetWeight
1979         Обновляет MorphAccumulatedWeightArray[DeltaIt->SourceIdx] операцией += с MorphAbsWeight
1985 Если (bBlendTangentsOnCPU)
1988   Цикл — for (uint32 iVertex = 0; iVertex < LodData.GetNumVertices(); ++iVertex)
1990     Объявляет — FMorphGPUSkinVertex& DestVertex = Buffer[iVertex];
1991     Объявляет — float AccumulatedWeight = MorphAccumulatedWeightArray[iVertex];
1997     Если (AccumulatedWeight > 1.f)
1999       Обновляет DestVertex.DeltaTangentZ операцией /= с AccumulatedWeight
2006 Вызывает SCOPE_CYCLE_COUNTER(STAT_MorphVertexBuffer_RhiLockAndCopy)
2007 Объявляет — FMorphGPUSkinVertex* ActualBuffer = (FMorphGPUSkinVertex*)RHICmdList.LockBuffer(InMorphVertexBuffer.VertexBufferRHI, 0, Size, RLM_WriteOnly);
2008 Вызывает FMemory::Memcpy(ActualBuffer, Buffer, Size)
2009 Вызывает RHICmdList.UnlockBuffer(InMorphVertexBuffer.VertexBufferRHI)
2010 Вызывает FMemory::Free(Buffer)
```

<a id="sym-1351620"></a>

## FSkeletalMeshObjectGPUSkin::GetSkinVertexFactory

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 2014 · function

```
const FVertexFactory * FSkeletalMeshObjectGPUSkin::GetSkinVertexFactory(const FSceneView * View,int32 LODIndex,int32 ChunkIdx,ESkinVertexFactoryMode VFMode) const
```

AST с фрагментами · строки 2014–2055

```
2016 Вызывает checkSlow( LODs.IsValidIndex(LODIndex) )
2017 Вызывает checkSlow( DynamicData )
2019 Объявляет — const FSkeletalMeshObjectLOD& LOD = LODs[LODIndex];
2022 Если (DynamicData->GPUSkinTechnique == ESkeletalMeshGPUSkinTechnique::MeshDeformer)
2024   Если (LOD.GPUSkinVertexFactories.PassthroughVertexFactory)
2026     Возвращает LOD.GPUSkinVertexFactories.PassthroughVertexFactory.Get()
2028   Возвращает nullptr
2031 Ветка препроцессора — #if RHI_RAYTRACING
2033   Если (VFMode == ESkinVertexFactoryMode::RayTracing)
2035     Вызывает check(GetSkinCacheEntryForRayTracing())
2036     Вызывает check(FGPUSkinCache::IsEntryValid(GetSkinCacheEntryForRayTracing(), ChunkIdx))
2038     Возвращает LOD.GPUSkinVertexFactories.PassthroughVertexFactory.Get()
2043 Если (DynamicData->GPUSkinTechnique == ESkeletalMeshGPUSkinTechnique::GPUSkinCache)
2045   Вызывает check(FGPUSkinCache::IsEntryValid(SkinCacheEntry, ChunkIdx))
2047   Возвращает LOD.GPUSkinVertexFactories.PassthroughVertexFactory.Get()
2051 Объявляет — check(AreInlineSkinningShadersEnabled(GetFeatureLevelShaderPlatform(FeatureLevel))) // No passthrough usage so return the base skin vertex factory.
2054 Возвращает GetBaseSkinVertexFactory(LODIndex, ChunkIdx)
```

<a id="sym-1351621"></a>

## FSkeletalMeshObjectGPUSkin::GetStaticSkinVertexFactory

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 2057 · function

```
const FVertexFactory * FSkeletalMeshObjectGPUSkin::GetStaticSkinVertexFactory(int32 LODIndex,int32 ChunkIdx,ESkinVertexFactoryMode VFMode) const
```

AST · строки 2057–2073

```
2059 Объявляет — const FSkeletalMeshObjectLOD& LOD = LODs[LODIndex];
2061 Если (LOD.GPUSkinTechnique != ESkeletalMeshGPUSkinTechnique::Inline || VFMode == ESkinVertexFactoryMode::RayTracing)
2063   Если (LOD.GPUSkinVertexFactories.PassthroughVertexFactory)
2065     Возвращает LOD.GPUSkinVertexFactories.PassthroughVertexFactory.Get()
2067   Возвращает nullptr
2070 Объявляет — const FGPUBaseSkinVertexFactory* VertexFactory = LOD.GPUSkinVertexFactories.VertexFactories[ChunkIdx].Get();
2071 Вызывает check(VertexFactory == nullptr || VertexFactory->IsReadyForStaticMeshCaching())
2072 Возвращает VertexFactory
```

<a id="sym-1351622"></a>

## FSkeletalMeshObjectGPUSkin::GetBaseSkinVertexFactory

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 2075 · function

```
FGPUBaseSkinVertexFactory const * FSkeletalMeshObjectGPUSkin::GetBaseSkinVertexFactory(int32 LODIndex,int32 ChunkIdx) const
```

AST · строки 2075–2078

```
2077 Возвращает LODs[LODIndex].GPUSkinVertexFactories.VertexFactories[ChunkIdx].Get()
```

<a id="sym-1351623"></a>

## FSkeletalMeshObjectGPUSkin::GetSkinWeightVertexBuffer_RenderThread

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 2080 · function

```
FSkinWeightVertexBufferInfo FSkeletalMeshObjectGPUSkin::GetSkinWeightVertexBuffer_RenderThread(int32 LODIndex) const
```

AST · строки 2080–2085

```
2082 Вызывает check(LODs.IsValidIndex(LODIndex))
2084 Возвращает LODs[LODIndex].MeshObjectWeightBuffer_RenderThread
```

<a id="sym-1351624"></a>

## FSkeletalMeshObjectGPUSkin::CreateSceneExtensionProxy

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 2087 · function

```
FSkinningSceneExtensionProxy * FSkeletalMeshObjectGPUSkin::CreateSceneExtensionProxy(const USkinnedAsset * InSkinnedAsset,bool bAllowScaling) const
```

AST · строки 2087–2094

```
2089 Если (IsGPUSkinSceneExtensionEnabled() && BoneTransformAllocationMode == EBoneTransformAllocationMode::Scene)
2091   Возвращает new FSkinningSceneExtensionProxy(this, InSkinnedAsset, bAllowScaling)
2093 Возвращает nullptr
```

<a id="sym-1351625"></a>

## FSkeletalMeshObjectGPUSkin::UpdateSceneExtensionHeader

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 2096 · function

```
void FSkeletalMeshObjectGPUSkin::UpdateSceneExtensionHeader(FRHICommandListBase & RHICmdList,const FSkinningHeader & SkinningHeader,FRHIShaderResourceView * TransformDataBufferSRV) const
```

AST · строки 2096–2115

```
2098 Вызывает check(DynamicData)
2099 Объявляет — const FSkeletalMeshObjectLOD& LOD = LODs[DynamicData->LODIndex];
2100 Вызывает check(BoneTransformAllocationMode == EBoneTransformAllocationMode::Scene)
2103 Записывает в SceneExtensionBoneBuffer.TransformBufferSRV значение TransformDataBufferSRV
2104 Записывает в SceneExtensionBoneBuffer.TransformBufferOffset значение SkinningHeader.TransformBufferOffset
2105 Записывает в SceneExtensionBoneBuffer.MaxTransformCount значение SkinningHeader.MaxTransformCount
2106 Записывает в SceneExtensionBoneBuffer.CurrentTransformSlot значение SkinningHeader.CurrentTransformSlot
2108 Перебор — for (const TUniquePtr<FGPUBaseSkinVertexFactory>& VertexFactory : LOD.GPUSkinVertexFactories.VertexFactories)
2110   Если (VertexFactory)
2112     Вызывает VertexFactory->UpdateUniformBuffer(RHICmdList, &SkinningHeader, TransformDataBufferSRV)
```

<a id="sym-1351626"></a>

## FSkeletalMeshObjectGPUSkin::RefreshClothingTransforms

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 2117 · function

```
void FSkeletalMeshObjectGPUSkin::RefreshClothingTransforms(const FMatrix & InNewLocalToWorld,uint32 FrameNumber)
```

AST · строки 2117–2148

```
2119 Если (DynamicData && DynamicData->ClothingSimData.Num() > 0)
2121   Объявляет — FSkeletalMeshObjectLOD& LOD = LODs[DynamicData->LODIndex];
2122   Объявляет — const TArray<FSkelMeshRenderSection>& Sections = GetRenderSections(DynamicData->LODIndex);
2123   Объявляет — const int32 NumSections = Sections.Num();
2125   Записывает в DynamicData->ClothObjectLocalToWorld значение InNewLocalToWorld
2127   Цикл — for(int32 SectionIndex = 0; SectionIndex < NumSections; ++SectionIndex)
2129     Если (LOD.GPUSkinVertexFactories.VertexFactories.IsValidIndex(SectionIndex) && LOD.GPUSkinVertexFactories.VertexFactories[SectionIndex].IsValid())
2132       Объявляет — FGPUBaseSkinAPEXClothVertexFactory* ClothFactory = LOD.GPUSkinVertexFactories.VertexFactories[SectionIndex]->GetClothVertexFactory();
2134       Если (ClothFactory)
2136         Объявляет — const FSkelMeshRenderSection& Section = Sections[SectionIndex];
2137         Объявляет — FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType& ClothShaderData = ClothFactory->GetClothShaderData();
2138         Объявляет — const int16 ActorIdx = Section.CorrespondClothAssetIndex;
2140         Если (FClothSimulData* SimData = DynamicData->ClothingSimData.Find(ActorIdx))
2142           Записывает в ClothShaderData.GetClothToLocalForWriting() значение FMatrix44f(SimData->ComponentRelativeTransform.ToMatrixWithScale())
```

<a id="sym-1351627"></a>

## InitGPUSkinVertexFactoryComponents

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 2157 · function

```
void InitGPUSkinVertexFactoryComponents(FGPUSkinDataType * VertexFactoryData,const FSkeletalMeshObjectGPUSkin::FVertexFactoryBuffers & VertexBuffers,FGPUBaseSkinVertexFactory * VertexFactory)
```

AST · строки 2157–2228

```
2160 Вызывает VertexBuffers.StaticVertexBuffers->PositionVertexBuffer.BindPositionVertexBuffer(VertexFactory, *VertexFactoryData)
2163 Вызывает VertexBuffers.StaticVertexBuffers->StaticMeshVertexBuffer.BindTangentVertexBuffer(VertexFactory, *VertexFactoryData)
2164 Вызывает VertexBuffers.StaticVertexBuffers->StaticMeshVertexBuffer.BindPackedTexCoordVertexBuffer(VertexFactory, *VertexFactoryData, MAX_TEXCOORDS)
2166 Объявляет — const FSkinWeightVertexBuffer* WeightBuffer = VertexBuffers.SkinWeightVertexBuffer;
2167 Объявляет — const bool bUse16BitBoneIndex = WeightBuffer->Use16BitBoneIndex();
2168 Объявляет — const bool bUse16BitBoneWeight = WeightBuffer->Use16BitBoneWeight();
2169 Записывает в VertexFactoryData->bUse16BitBoneIndex значение bUse16BitBoneIndex
2170 Записывает в VertexFactoryData->NumBoneInfluences значение WeightBuffer->GetMaxBoneInfluences()
2172 Объявляет — FGPUBaseSkinVertexFactory::FShaderDataType* ShaderData = VertexFactory ? &VertexFactory->GetShaderData() : nullptr;
2174 Объявляет — GPUSkinBoneInfluenceType BoneInfluenceType = WeightBuffer->GetBoneInfluenceType();
2175 Если (BoneInfluenceType == GPUSkinBoneInfluenceType::UnlimitedBoneInfluence)
2177   Если (ShaderData)
2179     Записывает в ShaderData->InputWeightIndexSize значение VertexBuffers.SkinWeightVertexBuffer->GetBoneIndexByteSize() | (VertexBuffers.SkinWeightVertexBuffer->GetBoneWeightByteSize() << 8)
2180     Записывает в ShaderData->InputWeightStream значение VertexBuffers.SkinWeightVertexBuffer->GetDataVertexBuffer()->GetSRV()
2183   Объявляет — const FSkinWeightLookupVertexBuffer* LookupVertexBuffer = WeightBuffer->GetLookupVertexBuffer();
2184   Записывает в VertexFactoryData->BlendOffsetCount значение FVertexStreamComponent(LookupVertexBuffer, 0, LookupVertexBuffer->GetStride(), VET_UInt)
2186 Иначе
2189   Объявляет — const FSkinWeightDataVertexBuffer* WeightDataVertexBuffer = WeightBuffer->GetDataVertexBuffer();
2190   Объявляет — const uint32 Stride = WeightBuffer->GetConstantInfluencesVertexStride();
2191   Объявляет — const uint32 WeightsOffset = WeightBuffer->GetConstantInfluencesBoneWeightsOffset();
2192   Записывает в VertexFactoryData->BoneIndices значение FVertexStreamComponent(WeightDataVertexBuffer, 0, Stride, bUse16BitBoneIndex ? VET_UShort4 : VET_UByte4)
2193   Записывает в VertexFactoryData->BoneWeights значение FVertexStreamComponent(WeightDataVertexBuffer, WeightsOffset, Stride, bUse16BitBoneWeight ? VET_UShort4N : VET_UByte4N)
2195   Если (VertexFactoryData->NumBoneInfluences > MAX_INFLUENCES_PER_STREAM)
2198     Записывает в VertexFactoryData->ExtraBoneIndices значение FVertexStreamComponent( WeightDataVertexBuffer, 4 * VertexBuffers.SkinWeightVertexBuffer->GetBoneIndexByteSize(), Stride, bUse16BitBoneIndex ? VET_UShort4 : VET_UByte4)
2200     Записывает в VertexFactoryData->ExtraBoneWeights значение FVertexStreamComponent( WeightDataVertexBuffer, WeightsOffset + 4 * VertexBuffers.SkinWeightVertexBuffer->GetBoneWeightByteSize(), Stride, bUse16BitBoneWeight ? VET_UShort4N : VET_UByte4N)
2206 Если ( VertexBuffers.ColorVertexBuffer != NULL && VertexBuffers.ColorVertexBuffer->IsInitialized() )
2210   Вызывает VertexBuffers.ColorVertexBuffer->BindColorVertexBuffer(VertexFactory, *VertexFactoryData)
2212 Иначе
2214   Записывает в VertexFactoryData->ColorComponentsSRV значение nullptr
2215   Записывает в VertexFactoryData->ColorIndexMask значение 0
2218 Записывает в VertexFactoryData->bMorphTarget значение false
2219 Записывает в VertexFactoryData->MorphVertexBufferPool значение VertexBuffers.MorphVertexBufferPool
2222 Записывает в VertexFactoryData->DeltaPositionComponent значение FVertexStreamComponent( nullptr, STRUCT_OFFSET(FMorphGPUSkinVertex, DeltaPosition), sizeof(FMorphGPUSkinVertex), VET_Float3, EVertexStreamUsage::Overridden)
2226 Записывает в VertexFactoryData->DeltaTangentZComponent значение FVertexStreamComponent( nullptr, STRUCT_OFFSET(FMorphGPUSkinVertex, DeltaTangentZ), sizeof(FMorphGPUSkinVertex), VET_Float3, EVertexStreamUsage::Overridden)
```

<a id="sym-1351628"></a>

## InitAPEXClothVertexFactoryComponents

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 2237 · function

```
void InitAPEXClothVertexFactoryComponents(FGPUSkinAPEXClothDataType * VertexFactoryData,const FSkeletalMeshObjectGPUSkin::FVertexFactoryBuffers & VertexBuffers)
```

AST · строки 2237–2242

```
2240 Записывает в VertexFactoryData->ClothBuffer значение VertexBuffers.APEXClothVertexBuffer->GetSRV()
2241 Записывает в VertexFactoryData->ClothIndexMapping значение VertexBuffers.APEXClothVertexBuffer->GetClothIndexMapping()
```

<a id="sym-1351629"></a>

## FDynamicUpdateVertexFactoryData::FDynamicUpdateVertexFactoryData

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 2250 · function

```
FDynamicUpdateVertexFactoryData::FDynamicUpdateVertexFactoryData(FGPUBaseSkinVertexFactory * InVertexFactory,const FSkeletalMeshObjectGPUSkin::FVertexFactoryBuffers & InVertexBuffers)
```

AST · строки 2250–2255

```
2253 Инициализирует — : VertexFactory(InVertexFactory) , VertexBuffers(InVertexBuffers)
2255 Пустое тело функции.
```

<a id="sym-1351630"></a>

## GetVertexFactoryData

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 2261 · function

```
FPSOPrecacheVertexFactoryData GetVertexFactoryData(FSkeletalMeshLODRenderData & LODRenderData,FGPUSkinDataType & GPUSkinDataType,ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 2261–2276

```
2263 Объявляет — const FVertexFactoryType* VertexFactoryType;
2264 Объявляет — FVertexDeclarationElementList VertexElements;
2265 Если (LODRenderData.SkinWeightVertexBuffer.GetBoneInfluenceType() == GPUSkinBoneInfluenceType::DefaultBoneInfluence)
2267   Записывает в VertexFactoryType значение &TGPUSkinVertexFactory<GPUSkinBoneInfluenceType::DefaultBoneInfluence>::StaticType
2268   Вызывает TGPUSkinVertexFactory<GPUSkinBoneInfluenceType::DefaultBoneInfluence>::GetVertexElements(FeatureLevel, EVertexInputStreamType::Default, GPUSkinDataType, VertexElements)
2270 Иначе
2272   Записывает в VertexFactoryType значение &TGPUSkinVertexFactory<GPUSkinBoneInfluenceType::UnlimitedBoneInfluence>::StaticType
2273   Вызывает TGPUSkinVertexFactory<GPUSkinBoneInfluenceType::UnlimitedBoneInfluence>::GetVertexElements(FeatureLevel, EVertexInputStreamType::Default, GPUSkinDataType, VertexElements)
2275 Возвращает FPSOPrecacheVertexFactoryData(VertexFactoryType, VertexElements)
```

<a id="sym-1351631"></a>

## InitPassthroughVertexFactory_RenderThread

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 2278 · function

```
void InitPassthroughVertexFactory_RenderThread(FRHICommandList & RHICmdList,TUniquePtr<FGPUSkinPassthroughVertexFactory> * PassthroughVertexFactory,FGPUBaseSkinVertexFactory * SourceVertexFactory,ERHIFeatureLevel::Type FeatureLevel,FGPUSkinPassthroughVertexFactory::EVertexAttributeFlags VertexAttributeMask)
```

AST · строки 2278–2293

```
2285 Если (PassthroughVertexFactory && !*PassthroughVertexFactory)
2287   Объявляет — FLocalVertexFactory::FDataType Data;
2288   Вызывает SourceVertexFactory->CopyDataTypeForLocalVertexFactory(Data)
2289   Записывает в *PassthroughVertexFactory значение MakeUnique<FGPUSkinPassthroughVertexFactory>(FeatureLevel, VertexAttributeMask, SourceVertexFactory->GetNumVertices())
2290   Вызывает (*PassthroughVertexFactory)->SetData(RHICmdList, Data)
2291   Вызывает (*PassthroughVertexFactory)->InitResource(RHICmdList)
```

<a id="sym-1351632"></a>

## FSkeletalMeshObjectGPUSkin::CreateVertexFactory

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 2298 · function

```
void FSkeletalMeshObjectGPUSkin::CreateVertexFactory(FRHICommandList & RHICmdList,TArray<TUniquePtr<FGPUBaseSkinVertexFactory>> & VertexFactories,TUniquePtr<FGPUSkinPassthroughVertexFactory> * PassthroughVertexFactory,const FSkeletalMeshObjectGPUSkin::FVertexFactoryBuffers & VertexBuffers,ERHIFeatureLevel::Type FeatureLevel,FGPUSkinPassthroughVertexFactory::EVertexAttributeFlags VertexAttributeMask,uint32 NumBones,uint32 BoneOffset,uint32 BaseVertexIndex,bool bUsedForPassthroughVertexFactory,bool bUnifiedBoneBuffer)
```

AST · строки 2298–2343

```
2311 Объявляет — FGPUBaseSkinVertexFactory* VertexFactory = nullptr;
2312 Объявляет — GPUSkinBoneInfluenceType BoneInfluenceType = VertexBuffers.SkinWeightVertexBuffer->GetBoneInfluenceType();
2314 Объявляет — const FGPUBaseSkinVertexFactory::FInitializer Initializer { .FeatureLevel = FeatureLevel , .NumBones = NumBones , .BoneOffset = BoneOffset , .NumVertices = VertexBuffers.NumVertices , .BaseVertexIndex = BaseVertexIndex , .bUsedForPassthroughVertexFactory = bUsedForPassthroughVertexFactory , .bUnifiedBoneBuffer = bUnifiedBoneBuffer };
2325 Если (BoneInfluenceType == GPUSkinBoneInfluenceType::DefaultBoneInfluence)
2327   Записывает в VertexFactory значение new TGPUSkinVertexFactory<GPUSkinBoneInfluenceType::DefaultBoneInfluence>(Initializer)
2329 Иначе
2331   Записывает в VertexFactory значение new TGPUSkinVertexFactory<GPUSkinBoneInfluenceType::UnlimitedBoneInfluence>(Initializer)
2333 Вызывает VertexFactories.Add(TUniquePtr<FGPUBaseSkinVertexFactory>(VertexFactory))
2335 Объявляет — FDynamicUpdateVertexFactoryData VertexUpdateData(VertexFactory, VertexBuffers);
2337 Объявляет — FGPUSkinDataType Data;
2338 Вызывает InitGPUSkinVertexFactoryComponents(&Data, VertexUpdateData.VertexBuffers, VertexUpdateData.VertexFactory)
2339 Вызывает VertexUpdateData.VertexFactory->SetData(RHICmdList, &Data)
2340 Вызывает VertexUpdateData.VertexFactory->InitResource(RHICmdList)
2342 Вызывает InitPassthroughVertexFactory_RenderThread(RHICmdList, PassthroughVertexFactory, VertexUpdateData.VertexFactory, FeatureLevel, VertexAttributeMask)
```

<a id="sym-1351633"></a>

## UpdateVertexFactory

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 2345 · function

```
void UpdateVertexFactory(TArray<TUniquePtr<FGPUBaseSkinVertexFactory>> & VertexFactories,const FSkeletalMeshObjectGPUSkin::FVertexFactoryBuffers & InVertexBuffers)
```

AST · строки 2345–2377

```
2349 Перебор — for (TUniquePtr<FGPUBaseSkinVertexFactory>& FactoryPtr : VertexFactories)
2351   Объявляет — FGPUBaseSkinVertexFactory* VertexFactory = FactoryPtr.Get();
2353   Если (VertexFactory != nullptr)
2356     Объявляет — FDynamicUpdateVertexFactoryData VertexUpdateData(VertexFactory, InVertexBuffers);
2359     Вызывает ENQUEUE_RENDER_COMMAND(UpdateGPUSkinVertexFactory)(UE::RenderCommandPipe::SkeletalMesh, [VertexUpdateData](FRHICommandList& RHICmdList) { // Do not recreate the factory if it's been released, given the loose scheduling this may result in dangling factories if (!VertexUpdateData.VertexFactory->IsInitialized()) { return; } // Use the cloth data type for both variants since the base version will just ignore the cloth parts. FGPUSkinAPEXClothDataType Data; InitGPUSkinVertexFactoryComponents(&Data, VertexUpdateData.VertexBuffers, VertexUpdateData.VertexFactory); InitAPEXClothVertexFactoryComponents(&Data, VertexUpdateData.VertexBuffers); VertexUpdateData.VertexFactory->SetData(RHICmdList, &Data); VertexUpdateData.VertexFactory->InitResource(RHICmdList); })
```

<a id="sym-1351634"></a>

## UpdateVertexFactory::__anonc6b723ee0902

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 2361 · function

```
UpdateVertexFactory::__anonc6b723ee0902(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 2361–2374

```
2360 Захват лямбды — [VertexUpdateData]
2363 Если (!VertexUpdateData.VertexFactory->IsInitialized())
2365   Завершает вызов без значения
2369 Объявляет — FGPUSkinAPEXClothDataType Data;
2370 Вызывает InitGPUSkinVertexFactoryComponents(&Data, VertexUpdateData.VertexBuffers, VertexUpdateData.VertexFactory)
2371 Вызывает InitAPEXClothVertexFactoryComponents(&Data, VertexUpdateData.VertexBuffers)
2372 Вызывает VertexUpdateData.VertexFactory->SetData(RHICmdList, &Data)
2373 Вызывает VertexUpdateData.VertexFactory->InitResource(RHICmdList)
```

<a id="sym-1351635"></a>

## GetVertexFactoryDataCloth

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 2381 · function

```
FPSOPrecacheVertexFactoryData GetVertexFactoryDataCloth(FSkeletalMeshLODRenderData & LODRenderData,FGPUSkinDataType & GPUSkinDataType,ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 2381–2396

```
2383 Объявляет — const FVertexFactoryType* VertexFactoryType;
2384 Объявляет — FVertexDeclarationElementList VertexElements;
2385 Если (LODRenderData.SkinWeightVertexBuffer.GetBoneInfluenceType() == GPUSkinBoneInfluenceType::DefaultBoneInfluence)
2387   Записывает в VertexFactoryType значение &TGPUSkinAPEXClothVertexFactory<GPUSkinBoneInfluenceType::DefaultBoneInfluence>::StaticType
2388   Вызывает TGPUSkinAPEXClothVertexFactory<GPUSkinBoneInfluenceType::DefaultBoneInfluence>::GetVertexElements(FeatureLevel, EVertexInputStreamType::Default, GPUSkinDataType, VertexElements)
2390 Иначе
2392   Записывает в VertexFactoryType значение &TGPUSkinAPEXClothVertexFactory<GPUSkinBoneInfluenceType::UnlimitedBoneInfluence>::StaticType
2393   Вызывает TGPUSkinAPEXClothVertexFactory<GPUSkinBoneInfluenceType::UnlimitedBoneInfluence>::GetVertexElements(FeatureLevel, EVertexInputStreamType::Default, GPUSkinDataType, VertexElements)
2395 Возвращает FPSOPrecacheVertexFactoryData(VertexFactoryType, VertexElements)
```

<a id="sym-1351636"></a>

## CreateVertexFactoryCloth

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 2401 · function

```
void CreateVertexFactoryCloth(FRHICommandList & RHICmdList,TArray<TUniquePtr<FGPUBaseSkinVertexFactory>> & VertexFactories,TUniquePtr<FGPUSkinPassthroughVertexFactory> * PassthroughVertexFactory,const FSkeletalMeshObjectGPUSkin::FVertexFactoryBuffers & VertexBuffers,ERHIFeatureLevel::Type FeatureLevel,FGPUSkinPassthroughVertexFactory::EVertexAttributeFlags VertexAttributeMask,uint32 NumBones,uint32 BoneOffset,uint32 BaseVertexIndex,uint32 NumInfluencesPerVertex,bool bUsedForPassthroughVertexFactory,bool bUnifiedBoneBuffer)
```

AST · строки 2401–2448

```
2415 Объявляет — FGPUBaseSkinVertexFactory* VertexFactory = nullptr;
2416 Объявляет — GPUSkinBoneInfluenceType BoneInfluenceType = VertexBuffers.SkinWeightVertexBuffer->GetBoneInfluenceType();
2417 Объявляет — const FGPUBaseSkinVertexFactory::FInitializer Initializer { .FeatureLevel = FeatureLevel , .NumBones = NumBones , .BoneOffset = BoneOffset , .NumVertices = VertexBuffers.NumVertices , .BaseVertexIndex = BaseVertexIndex , .bUsedForPassthroughVertexFactory = bUsedForPassthroughVertexFactory , .bUnifiedBoneBuffer = bUnifiedBoneBuffer };
2428 Если (BoneInfluenceType == GPUSkinBoneInfluenceType::DefaultBoneInfluence)
2430   Записывает в VertexFactory значение new TGPUSkinAPEXClothVertexFactory<GPUSkinBoneInfluenceType::DefaultBoneInfluence>(Initializer, NumInfluencesPerVertex)
2432 Иначе
2434   Записывает в VertexFactory значение new TGPUSkinAPEXClothVertexFactory<GPUSkinBoneInfluenceType::UnlimitedBoneInfluence>(Initializer, NumInfluencesPerVertex)
2436 Вызывает VertexFactories.Add(TUniquePtr<FGPUBaseSkinVertexFactory>(VertexFactory))
2438 Объявляет — FDynamicUpdateVertexFactoryData VertexUpdateData(VertexFactory, VertexBuffers);
2441 Объявляет — FGPUSkinAPEXClothDataType Data;
2442 Вызывает InitGPUSkinVertexFactoryComponents(&Data, VertexUpdateData.VertexBuffers, VertexUpdateData.VertexFactory)
2443 Вызывает InitAPEXClothVertexFactoryComponents(&Data, VertexUpdateData.VertexBuffers)
2444 Вызывает VertexUpdateData.VertexFactory->SetData(RHICmdList, &Data)
2445 Вызывает VertexUpdateData.VertexFactory->InitResource(RHICmdList)
2447 Вызывает InitPassthroughVertexFactory_RenderThread(RHICmdList, PassthroughVertexFactory, VertexUpdateData.VertexFactory, FeatureLevel, VertexAttributeMask)
```

<a id="sym-1351637"></a>

## FSkeletalMeshObjectGPUSkin::GetUsedVertexFactoryData

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 2450 · function

```
void FSkeletalMeshObjectGPUSkin::GetUsedVertexFactoryData(FSkeletalMeshRenderData * SkelMeshRenderData,int32 LODIndex,USkinnedMeshComponent * SkinnedMeshComponent,FSkelMeshRenderSection & RenderSection,ERHIFeatureLevel::Type InFeatureLevel,FPSOPrecacheVertexFactoryDataList & VertexFactoryDataList)
```

AST · строки 2450–2516

```
2458 Объявляет — FSkeletalMeshLODRenderData& LODRenderData = SkelMeshRenderData->LODRenderData[LODIndex];
2460 Объявляет — FSkelMeshComponentLODInfo* CompLODInfo = nullptr;
2461 Если (SkinnedMeshComponent && SkinnedMeshComponent->LODInfo.IsValidIndex(LODIndex))
2463   Записывает в CompLODInfo значение &SkinnedMeshComponent->LODInfo[LODIndex]
2466 Объявляет — const ESkeletalMeshGPUSkinTechnique GPUSkinTechnique = ::GetGPUSkinTechnique(SkinnedMeshComponent, SkelMeshRenderData, LODIndex, InFeatureLevel);
2469 Объявляет — FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectLOD SkeletalMeshObjectLOD(SkelMeshRenderData, LODIndex, InFeatureLevel, nullptr, GPUSkinTechnique);
2470 Записывает в SkeletalMeshObjectLOD.MeshObjectWeightBuffer значение FSkeletalMeshObject::GetSkinWeightVertexBuffer(LODRenderData, CompLODInfo)
2471 Записывает в SkeletalMeshObjectLOD.MeshObjectColorBuffer значение FSkeletalMeshObject::GetColorVertexBuffer(LODRenderData, CompLODInfo)
2474 Объявляет — FVertexFactoryBuffers VertexBuffers;
2475 Вызывает SkeletalMeshObjectLOD.GetVertexBuffers(VertexBuffers, LODRenderData, EBoneTransformStorageMode::Direct)
2478 Объявляет — FGPUSkinDataType GPUSkinDataType;
2479 Вызывает InitGPUSkinVertexFactoryComponents(&GPUSkinDataType, VertexBuffers, nullptr /*FGPUBaseSkinVertexFactory*/)
2481 Если (GPUSkinTechnique != ESkeletalMeshGPUSkinTechnique::Inline || FGPUSkinCache::IsGPUSkinCacheRayTracingSupported(InFeatureLevel))
2483   Объявляет — const FVertexFactoryType* GPUSkinVFType = &FGPUSkinPassthroughVertexFactory::StaticType;
2484   Объявляет — bool bSupportsManualVertexFetch = GPUSkinVFType->SupportsManualVertexFetch(GMaxRHIFeatureLevel);
2485   Если (!bSupportsManualVertexFetch)
2487     Объявляет — FVertexDeclarationElementList VertexElements;
2488     Объявляет — bool bOverrideColorVertexBuffer = false;
2489     Объявляет — FGPUSkinPassthroughVertexFactory::FDataType Data;
2490     Вызывает LODRenderData.StaticVertexBuffers.InitComponentVF(nullptr /*VertexFactory*/, 0, bOverrideColorVertexBuffer, Data)
2491     Вызывает FGPUSkinPassthroughVertexFactory::GetVertexElements(GMaxRHIFeatureLevel, EVertexInputStreamType::Default, bSupportsManualVertexFetch, Data, VertexElements)
2492     Вызывает VertexFactoryDataList.AddUnique(FPSOPrecacheVertexFactoryData(GPUSkinVFType, VertexElements))
2494   Иначе
2496     Вызывает VertexFactoryDataList.AddUnique(FPSOPrecacheVertexFactoryData(&FGPUSkinPassthroughVertexFactory::StaticType))
2501 Если (GPUSkinTechnique == ESkeletalMeshGPUSkinTechnique::Inline)
2504   Объявляет — const EShaderPlatform ShaderPlatform = GetFeatureLevelShaderPlatform(InFeatureLevel);
2505   Объявляет — const bool bClothEnabled = FGPUBaseSkinAPEXClothVertexFactory::IsClothEnabled(ShaderPlatform);
2506   Если (bClothEnabled && RenderSection.HasClothingData())
2508     Вызывает VertexFactoryDataList.AddUnique(GetVertexFactoryDataCloth(LODRenderData, GPUSkinDataType, InFeatureLevel))
2510   Иначе
2513     Вызывает VertexFactoryDataList.AddUnique(GetVertexFactoryData(LODRenderData, GPUSkinDataType, InFeatureLevel))
```

<a id="sym-1351638"></a>

## FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectLOD::GetVertexBuffers

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 2523 · function

```
void FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectLOD::GetVertexBuffers(FVertexFactoryBuffers & OutVertexBuffers,FSkeletalMeshLODRenderData & LODData,EBoneTransformStorageMode StorageMode)
```

Границы Ctags · строки 2523–2531

```
2525 Записывает в OutVertexBuffers.StaticVertexBuffers значение &LODData.StaticVertexBuffers
2526 Записывает в OutVertexBuffers.ColorVertexBuffer значение MeshObjectColorBuffer
2527 Записывает в OutVertexBuffers.SkinWeightVertexBuffer значение MeshObjectWeightBuffer
2528 Записывает в OutVertexBuffers.MorphVertexBufferPool значение MorphVertexBufferPool
2529 Записывает в OutVertexBuffers.APEXClothVertexBuffer значение &LODData.ClothVertexBuffer
2530 Записывает в OutVertexBuffers.NumVertices значение LODData.GetNumVertices()
```

<a id="sym-1351639"></a>

## FSkeletalMeshObjectGPUSkin::FVertexFactoryData::InitVertexFactories

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 2539 · function

```
void FSkeletalMeshObjectGPUSkin::FVertexFactoryData::InitVertexFactories(FRHICommandList & RHICmdList,const FVertexFactoryBuffers & VertexBuffers,const TArray<FSkelMeshRenderSection> & Sections,ERHIFeatureLevel::Type InFeatureLevel,FGPUSkinPassthroughVertexFactory::EVertexAttributeFlags VertexAttributeMask,ESkeletalMeshGPUSkinTechnique GPUSkinTechnique,bool bUnifiedBoneBuffer)
```

Границы Ctags · строки 2539–2590

```
2548 Объявляет — const EShaderPlatform ShaderPlatform = GetFeatureLevelShaderPlatform(InFeatureLevel);
2549 Объявляет — const bool bClothEnabled = FGPUBaseSkinAPEXClothVertexFactory::IsClothEnabled(ShaderPlatform);
2550 Объявляет — const bool bCreatePassthroughVFs = VertexAttributeMask != FGPUSkinPassthroughVertexFactory::EVertexAttributeFlags::None;
2551 Объявляет — const bool bUsedForPassthroughVertexFactory = GPUSkinTechnique != ESkeletalMeshGPUSkinTechnique::Inline;
2553 Объявляет — uint32 BoneOffset = 0;
2555 Вызывает VertexFactories.Empty(Sections.Num())
2558 Объявляет — TUniquePtr<FGPUSkinPassthroughVertexFactory>* Passthrough = nullptr;
2559 Если (bCreatePassthroughVFs)
2561   Записывает в PassthroughVertexFactory значение nullptr
2562   Записывает в Passthrough значение &PassthroughVertexFactory
2565 Перебор — for (const FSkelMeshRenderSection& Section : Sections)
2567   Объявляет — const int32 NumBones = Section.BoneMap.Num();
2569   Если (!Section.IsValid())
2571     Вызывает VertexFactories.Add(nullptr)
2573   Иначе
2573     Если (Section.HasClothingData() && bClothEnabled)
2575       Объявляет — constexpr int32 ClothLODBias = 0;
2576       Объявляет — const uint32 NumClothWeights = Section.ClothMappingDataLODs.Num() ? Section.ClothMappingDataLODs[ClothLODBias].Num(): 0;
2577       Объявляет — const uint32 NumPositionVertices = Section.NumVertices;
2579       Вызывает check(NumClothWeights % NumPositionVertices == 0)
2580       Объявляет — const uint32 NumInfluencesPerVertex = NumClothWeights / NumPositionVertices;
2581       Вызывает CreateVertexFactoryCloth(RHICmdList, VertexFactories, Passthrough, VertexBuffers, InFeatureLevel, VertexAttributeMask, NumBones, BoneOffset, Section.BaseVertexIndex, NumInfluencesPerVertex, bUsedForPassthroughVertexFactory, bUnifiedBoneBuffer)
2583     Иначе
2585       Вызывает CreateVertexFactory(RHICmdList, VertexFactories, Passthrough, VertexBuffers, InFeatureLevel, VertexAttributeMask, NumBones, BoneOffset, Section.BaseVertexIndex, bUsedForPassthroughVertexFactory, bUnifiedBoneBuffer)
2588   Обновляет BoneOffset операцией += с Section.IsValid() && !bUnifiedBoneBuffer ? Section.BoneMap.Num() : 0
```

<a id="sym-1351640"></a>

## FSkeletalMeshObjectGPUSkin::FVertexFactoryData::ReleaseVertexFactories

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 2592 · function

```
void FSkeletalMeshObjectGPUSkin::FVertexFactoryData::ReleaseVertexFactories()
```

Границы Ctags · строки 2592–2606

```
2594 Перебор — for (auto& VertexFactory : VertexFactories)
2596   Если (VertexFactory.IsValid())
2598     Вызывает VertexFactory->ReleaseResource()
2602 Если (PassthroughVertexFactory)
2604   Вызывает PassthroughVertexFactory->ReleaseResource()
```

<a id="sym-1351641"></a>

## FSkeletalMeshObjectGPUSkin::FVertexFactoryData::UpdateVertexFactoryData

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 2608 · function

```
void FSkeletalMeshObjectGPUSkin::FVertexFactoryData::UpdateVertexFactoryData(const FVertexFactoryBuffers & VertexBuffers)
```

Передаёт управление UpdateVertexFactory с аргументами VertexFactories, VertexBuffers. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 2608–2611

```
2610 Вызывает UpdateVertexFactory(VertexFactories, VertexBuffers)
```

<a id="sym-1351642"></a>

## FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectLOD::InitResources

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 2613 · function

```
void FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectLOD::InitResources(FGPUSkinCache * InGPUSkinCache,const FSkelMeshObjectLODInfo & MeshLODInfo,const FSkelMeshComponentLODInfo * CompLODInfo,ERHIFeatureLevel::Type InFeatureLevel,FGPUSkinPassthroughVertexFactory::EVertexAttributeFlags VertexAttributeMask,EBoneTransformStorageMode InBoneTransformStorageMode,EBoneTransformAllocationMode InBoneTransformAllocationMode)
```

Границы Ctags с фрагментами · строки 2613–2663

```
2622 Вызывает check(SkelMeshRenderData)
2623 Вызывает check(SkelMeshRenderData->LODRenderData.IsValidIndex(LODIndex))
2624 Объявляет — const bool bHasUnifiedBoneMap = SkelMeshRenderData->HasUnifiedBoneMap();
2627 Объявляет — FSkeletalMeshLODRenderData& LODData = SkelMeshRenderData->LODRenderData[LODIndex];
2628 Объявляет — FVertexFactoryBuffers VertexBuffers;
2631 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::TScopeLock Lock(LODData.RenderDataMutex);
2633 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS MeshObjectWeightBuffer = FSkeletalMeshObject::GetSkinWeightVertexBuffer(LODData, CompLODInfo);
2636 Записывает в MeshObjectColorBuffer значение FSkeletalMeshObject::GetColorVertexBuffer(LODData, CompLODInfo)
2639 Вызывает GetVertexBuffers(VertexBuffers, LODData, InBoneTransformStorageMode)
2642 Если (InBoneTransformAllocationMode == EBoneTransformAllocationMode::VertexFactory && bHasUnifiedBoneMap)
2644   Записывает в UnifiedBoneBuffer значение MakeUnique<FUnifiedBoneBuffer>(SkelMeshRenderData->GetUnifiedBoneMap())
2647 Вызывает ENQUEUE_RENDER_COMMAND(FSkeletalMeshObjectLOD_InitResources)(UE::RenderCommandPipe::SkeletalMesh, [this, InGPUSkinCache, VertexBuffers, &LODData, InFeatureLevel, VertexAttributeMask, bHasUnifiedBoneMap](FRHICommandList& RHICmdList) { PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::TScopeLock Lock(LODData.RenderDataMutex); PRAGMA_ENABLE_DEPRECATION_WARNINGS MeshObjectWeightBuffer_RenderThread = GetSkinWeightVertexBufferInfo(VertexBuffers.SkinWeightVertexBuffer); GPUSkinVertexFactories.InitVertexFactories(RHICmdList, VertexBuffers, LODData.RenderSections, InFeatureLevel, VertexAttributeMask, GPUSkinTechnique, bHasUnifiedBoneMap); if (DynamicBoundsStartOffset == INDEX_NONE && GPUSkinTechnique == ESkeletalMeshGPUSkinTechnique::GPUSkinCache) { DynamicBoundsNumSections = LODData.RenderSections.Num(); DynamicBoundsStartOffset = InGPUSkinCache->AllocateDynamicMeshBoundsSlot(DynamicBoundsNumSections); } })
```

<a id="sym-1351643"></a>

## FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectLOD::InitResources::__anonc6b723ee0a02

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 2649 · function

```
FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectLOD::InitResources::__anonc6b723ee0a02(FRHICommandList& RHICmdList)
```

Лямбда AST с фрагментами · строки 2649–2662

```
2648 Захват лямбды — [this, InGPUSkinCache, VertexBuffers, &LODData, InFeatureLevel, VertexAttributeMask, bHasUnifiedBoneMap]
2650 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::TScopeLock Lock(LODData.RenderDataMutex);
2652 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS MeshObjectWeightBuffer_RenderThread = GetSkinWeightVertexBufferInfo(VertexBuffers.SkinWeightVertexBuffer);
2655 Вызывает GPUSkinVertexFactories.InitVertexFactories(RHICmdList, VertexBuffers, LODData.RenderSections, InFeatureLevel, VertexAttributeMask, GPUSkinTechnique, bHasUnifiedBoneMap)
2657 Если (DynamicBoundsStartOffset == INDEX_NONE && GPUSkinTechnique == ESkeletalMeshGPUSkinTechnique::GPUSkinCache)
2659   Записывает в DynamicBoundsNumSections значение LODData.RenderSections.Num()
2660   Записывает в DynamicBoundsStartOffset значение InGPUSkinCache->AllocateDynamicMeshBoundsSlot(DynamicBoundsNumSections)
```

<a id="sym-1351644"></a>

## FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectLOD::ReleaseResources

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 2665 · function

```
void FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectLOD::ReleaseResources(FGPUSkinCache * InGPUSkinCache)
```

Границы Ctags · строки 2665–2680

```
2667 Вызывает ENQUEUE_RENDER_COMMAND(FSkeletalMeshObjectLOD_ReleaseResources)(UE::RenderCommandPipe::SkeletalMesh, [this, InGPUSkinCache](FRHICommandList& RHICmdList) { GPUSkinVertexFactories.ReleaseVertexFactories(); if (DynamicBoundsStartOffset != INDEX_NONE) { InGPUSkinCache->ReleaseDynamicMeshBoundsSlot(DynamicBoundsStartOffset, DynamicBoundsNumSections); DynamicBoundsStartOffset = INDEX_NONE; } UnifiedBoneBuffer = nullptr; })
```

<a id="sym-1351645"></a>

## FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectLOD::ReleaseResources::__anonc6b723ee0b02

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 2669 · function

```
FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectLOD::ReleaseResources::__anonc6b723ee0b02(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 2669–2679

```
2668 Захват лямбды — [this, InGPUSkinCache]
2670 Вызывает GPUSkinVertexFactories.ReleaseVertexFactories()
2672 Если (DynamicBoundsStartOffset != INDEX_NONE)
2674   Вызывает InGPUSkinCache->ReleaseDynamicMeshBoundsSlot(DynamicBoundsStartOffset, DynamicBoundsNumSections)
2675   Записывает в DynamicBoundsStartOffset значение INDEX_NONE
2678 Записывает в UnifiedBoneBuffer значение nullptr
```

<a id="sym-1351646"></a>

## FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectLOD::InitMorphResources

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 2682 · function

```
void FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectLOD::InitMorphResources(const FSkelMeshObjectLODInfo & MeshLODInfo,ERHIFeatureLevel::Type InFeatureLevel)
```

Границы Ctags · строки 2682–2696

```
2684 Вызывает check(SkelMeshRenderData)
2685 Вызывает check(SkelMeshRenderData->LODRenderData.IsValidIndex(LODIndex))
2688 Объявляет — const FSkeletalMeshLODRenderData& LODData = SkelMeshRenderData->LODRenderData[LODIndex];
2691 Объявляет — const FName OwnerName = LODData.MorphTargetVertexInfoBuffers.GetOwnerName();
2695 Вызывает MorphVertexBufferPool->InitResources(OwnerName)
```

<a id="sym-1351647"></a>

## FSkeletalMeshObjectGPUSkin::GetComponentSpaceTransforms

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 2698 · function

```
TArray<FTransform> * FSkeletalMeshObjectGPUSkin::GetComponentSpaceTransforms() const
```

AST с фрагментами · строки 2698–2710

```
2700 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
2701   Если (DynamicData)
2703     Возвращает &(DynamicData->MeshComponentSpaceTransforms)
2705   Фрагмент с неоднозначным синтаксисом — else
2708 Возвращает NULL
```

<a id="sym-1351648"></a>

## FSkeletalMeshObjectGPUSkin::GetReferenceToLocalMatrices

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 2712 · function

```
TConstArrayView<FMatrix44f> FSkeletalMeshObjectGPUSkin::GetReferenceToLocalMatrices() const
```

AST · строки 2712–2715

```
2714 Возвращает DynamicData->ReferenceToLocal
```

<a id="sym-1351649"></a>

## FSkeletalMeshObjectGPUSkin::GetPrevReferenceToLocalMatrices

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 2717 · function

```
TConstArrayView<FMatrix44f> FSkeletalMeshObjectGPUSkin::GetPrevReferenceToLocalMatrices() const
```

AST · строки 2717–2736

```
2720 Если (DynamicData->RevisionNumber - DynamicData->PreviousRevisionNumber > 1)
2722   Возвращает DynamicData->ReferenceToLocal
2725 Если (!DynamicData->PreviousReferenceToLocal.IsEmpty())
2727   Возвращает DynamicData->PreviousReferenceToLocal
2730 Если (PreviousDynamicData)
2732   Возвращает PreviousDynamicData->ReferenceToLocal
2735 Возвращает {}
```

<a id="sym-1351650"></a>

## FSkeletalMeshObjectGPUSkin::GetBoneTransforms

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 2738 · function

```
FSkeletalMeshObject::FBoneTransforms FSkeletalMeshObjectGPUSkin::GetBoneTransforms() const
```

AST · строки 2738–2748

```
2740 Возвращает FBoneTransforms { .CurrentTransforms = GetReferenceToLocalMatrices() , .PreviousTransforms = GetPrevReferenceToLocalMatrices() , .CurrentRevisionNumber = DynamicData->RevisionNumber , .PreviousRevisionNumber = DynamicData->PreviousRevisionNumber , .UpdateMode = DynamicData->PreviousBoneTransformUpdateMode }
```

<a id="sym-1351651"></a>

## FSkeletalMeshObjectGPUSkin::GetSectionBoneBuffer

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 2750 · function

```
FSkeletalMeshObject::FBoneBufferSRV FSkeletalMeshObjectGPUSkin::GetSectionBoneBuffer(int32 InLODIndex,int32 InSectionIndex,bool bPreviousFrame) const
```

AST · строки 2750–2783

```
2752 Объявляет — FBoneBufferSRV Result;
2754 Если (!DynamicData || !LODs.IsValidIndex(InLODIndex))
2756   Возвращает Result
2759 Объявляет — const FGPUBaseSkinVertexFactory* BaseVertexFactory = GetBaseSkinVertexFactory(InLODIndex, InSectionIndex);
2760 Если (!BaseVertexFactory)
2762   Возвращает Result
2765 Если (BoneTransformAllocationMode == EBoneTransformAllocationMode::Scene)
2768   Записывает в Result.SRV значение SceneExtensionBoneBuffer.TransformBufferSRV
2769   Записывает в Result.Offset значение SceneExtensionBoneBuffer.TransformBufferOffset + ((bPreviousFrame ? 1u : 0u) ^ SceneExtensionBoneBuffer.CurrentTransformSlot) * SceneExtensionBoneBuffer.MaxTransformCount + BaseVertexFactory->GetBoneOffset()
2773 Иначе
2775   Объявляет — const FGPUBaseSkinVertexFactory::FShaderDataType& ShaderData = BaseVertexFactory->GetShaderData();
2776   Если (ShaderData.HasBoneBufferForReading(bPreviousFrame))
2778     Записывает в Result.SRV значение ShaderData.GetBoneBufferForReading(bPreviousFrame).VertexBufferSRV
2782 Возвращает Result
```

<a id="sym-1351652"></a>

## FSkeletalMeshObjectGPUSkin::GetDeformerGeometry

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 2785 · function

```
FMeshDeformerGeometry & FSkeletalMeshObjectGPUSkin::GetDeformerGeometry(int32 LODIndex)
```

Границы Ctags · строки 2785–2788

```
2787 Возвращает LODs[LODIndex].DeformerGeometry
```

<a id="sym-1351653"></a>

## FSkeletalMeshObjectGPUSkin::GetCachedGeometry

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 2790 · function

```
bool FSkeletalMeshObjectGPUSkin::GetCachedGeometry(FRDGBuilder & GraphBuilder,FCachedGeometry & OutCachedGeometry) const
```

AST · строки 2790–2877

```
2792 Записывает в OutCachedGeometry значение FCachedGeometry()
2795 Если (DynamicData == nullptr || DynamicData->GPUSkinTechnique == ESkeletalMeshGPUSkinTechnique::Inline)
2797   Возвращает false
2800 Объявляет — const int32 LodIndex = GetLOD();
2801 Если (SkeletalMeshRenderData == nullptr || !SkeletalMeshRenderData->LODRenderData.IsValidIndex(LodIndex))
2803   Возвращает false
2806 Объявляет — FSkeletalMeshLODRenderData const& LODRenderData = SkeletalMeshRenderData->LODRenderData[LodIndex];
2807 Объявляет — const uint32 SectionCount = LODRenderData.RenderSections.Num();
2809 Объявляет — FVertexFactoryData const& VertexFactories = LODs[LodIndex].GPUSkinVertexFactories;
2810 Если (VertexFactories.VertexFactories.Num() != SectionCount)
2812   Возвращает false
2815 Вызывает FGPUSkinCache::AddAsyncComputeWait(GraphBuilder)
2817 Цикл — for (uint32 SectionIndex = 0; SectionIndex < SectionCount; ++SectionIndex)
2819   Объявляет — FCachedGeometry::Section& CachedSection = OutCachedGeometry.Sections.AddDefaulted_GetRef();
2821   Если (SkinCacheEntry != nullptr)
2824     Объявляет — FRWBuffer* PositionBuffer = FGPUSkinCache::GetPositionBuffer(GraphBuilder, SkinCacheEntry, SectionIndex);
2825     Если (!PositionBuffer || !PositionBuffer->SRV)
2829       Записывает в CachedSection значение FCachedGeometry::Section()
2830       Записывает в CachedSection.SectionIndex значение SectionIndex
2831       Переходит к следующей итерации — continue;
2833     Объявляет — FRWBuffer* PreviousPositionBuffer = FGPUSkinCache::GetPreviousPositionBuffer(GraphBuilder, SkinCacheEntry, SectionIndex);
2835     Записывает в CachedSection.PositionBuffer значение PositionBuffer->SRV
2836     Записывает в CachedSection.PreviousPositionBuffer значение PreviousPositionBuffer ? PreviousPositionBuffer->SRV : PositionBuffer->SRV
2838     Объявляет — FRWBuffer* TangentBuffer = FGPUSkinCache::GetTangentBuffer(GraphBuilder, SkinCacheEntry, SectionIndex);
2839     Записывает в CachedSection.TangentBuffer значение TangentBuffer ? TangentBuffer->SRV.GetReference() : nullptr
2841   Иначе
2845     Объявляет — FMeshDeformerGeometry const& DeformerGeometry = LODs[LodIndex].DeformerGeometry;
2847     Если (!DeformerGeometry.Position.IsValid())
2850       Вызывает OutCachedGeometry.Sections.Reset()
2851       Возвращает false
2854     Записывает в CachedSection.PositionBuffer значение DeformerGeometry.PositionSRV
2855     Записывает в CachedSection.PreviousPositionBuffer значение DeformerGeometry.PrevPositionSRV
2856     Записывает в CachedSection.PreviousPositionBuffer значение CachedSection.PreviousPositionBuffer != nullptr ? CachedSection.PreviousPositionBuffer : CachedSection.PositionBuffer
2859   Записывает в CachedSection.IndexBuffer значение LODRenderData.MultiSizeIndexContainer.GetIndexBuffer()->GetSRV()
2860   Записывает в CachedSection.TotalIndexCount значение LODRenderData.MultiSizeIndexContainer.GetIndexBuffer()->Num()
2861   Записывает в CachedSection.TotalVertexCount значение LODRenderData.StaticVertexBuffers.PositionVertexBuffer.GetNumVertices()
2862   Записывает в CachedSection.UVsBuffer значение LODRenderData.StaticVertexBuffers.StaticMeshVertexBuffer.GetTexCoordsSRV()
2863   Записывает в CachedSection.UVsChannelOffset значение 0
2864   Записывает в CachedSection.UVsChannelCount значение LODRenderData.StaticVertexBuffers.StaticMeshVertexBuffer.GetNumTexCoords()
2866   Объявляет — FSkelMeshRenderSection const& Section = LODRenderData.RenderSections[SectionIndex];
2867   Записывает в CachedSection.LODIndex значение LodIndex
2868   Записывает в CachedSection.SectionIndex значение SectionIndex
2869   Записывает в CachedSection.NumPrimitives значение Section.NumTriangles
2870   Записывает в CachedSection.NumVertices значение Section.NumVertices
2871   Записывает в CachedSection.IndexBaseIndex значение Section.BaseIndex
2872   Записывает в CachedSection.VertexBaseIndex значение Section.BaseVertexIndex
2875 Записывает в OutCachedGeometry.LODIndex значение LodIndex
2876 Возвращает true
```

<a id="sym-1351654"></a>

## FSkeletalMeshObjectGPUSkin::GetDynamicBoundsStartOffset

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 2879 · function

```
int32 FSkeletalMeshObjectGPUSkin::GetDynamicBoundsStartOffset(int32 LODIndex) const
```

AST · строки 2879–2882

```
2881 Возвращает LODs[LODIndex].DynamicBoundsStartOffset
```

<a id="sym-1351655"></a>

## FDynamicSkelMeshObjectDataGPUSkin::Reset

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 2888 · function

```
int32 FDynamicSkelMeshObjectDataGPUSkin::Reset()
```

AST · строки 2888–2922

```
2890 Записывает в bRecreating значение false
2891 Записывает в RevisionNumber значение INDEX_NONE
2892 Записывает в PreviousRevisionNumber значение INDEX_NONE
2893 Записывает в LODIndex значение 0
2894 Вызывает ActiveMorphTargets.Reset()
2895 Вызывает MorphTargetWeights.Reset()
2896 Вызывает ExternalMorphWeightData.Reset()
2897 Вызывает ExternalMorphSets.Reset()
2898 Записывает в NumWeightedActiveMorphTargets значение 0
2899 Вызывает ClothingSimData.Reset()
2900 Записывает в ClothBlendWeight значение 0.0f
2901 Записывает в GPUSkinTechnique значение ESkeletalMeshGPUSkinTechnique::Inline
2902 Ветка препроцессора — #if RHI_RAYTRACING
2903   Записывает в bAnySegmentUsesWorldPositionOffset значение false
2906 Вызывает PreviousReferenceToLocal.Empty()
2908 Объявляет — int32 Size = sizeof(FDynamicSkelMeshObjectDataGPUSkin);
2910 Вызывает ReferenceToLocal.Reset()
2911 Обновляет Size операцией += с ReferenceToLocal.GetAllocatedSize()
2913 Вызывает ReferenceToLocalForRayTracing.Reset()
2914 Обновляет Size операцией += с ReferenceToLocalForRayTracing.GetAllocatedSize()
2916 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
2917   Вызывает MeshComponentSpaceTransforms.Reset()
2918   Обновляет Size операцией += с MeshComponentSpaceTransforms.GetAllocatedSize()
2921 Возвращает Size
```

<a id="sym-1351656"></a>

## FDynamicSkelMeshObjectDataGPUSkin::InitDynamicSkelMeshObjectDataGPUSkin

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 2924 · function

```
void FDynamicSkelMeshObjectDataGPUSkin::InitDynamicSkelMeshObjectDataGPUSkin(const FSkinnedMeshSceneProxyDynamicData & InDynamicData,const FPrimitiveSceneProxy * InSceneProxy,const USkinnedAsset * InSkinnedAsset,FSkeletalMeshRenderData * InSkeletalMeshRenderData,FSkeletalMeshObjectGPUSkin * InMeshObject,int32 InLODIndex,const FMorphTargetWeightMap & InActiveMorphTargets,const TArray<float> & InMorphTargetWeights,EPreviousBoneTransformUpdateMode InPreviousBoneTransformUpdateMode,const FExternalMorphWeightData & InExternalMorphWeightData)
```

AST · строки 2924–3119

```
2936 Записывает в BoneTransformFrameNumber значение InDynamicData.GetCurrentBoneTransformFrame()
2937 Записывает в RevisionNumber значение InDynamicData.GetBoneTransformRevisionNumber()
2938 Записывает в PreviousRevisionNumber значение InDynamicData.GetPreviousBoneTransformRevisionNumber()
2939 Записывает в bRecreating значение InDynamicData.IsRenderStateRecreating()
2940 Записывает в PreviousBoneTransformUpdateMode значение InPreviousBoneTransformUpdateMode
2942 Записывает в LODIndex значение InLODIndex
2943 Вызывает check(!ActiveMorphTargets.Num() && !ReferenceToLocal.Num() && !ClothingSimData.Num() && !MorphTargetWeights.Num())
2946 Вызывает MorphTargetWeights.Append(InMorphTargetWeights)
2947 Записывает в NumWeightedActiveMorphTargets значение 0
2949 Записывает в ExternalMorphWeightData значение InExternalMorphWeightData
2950 Вызывает ExternalMorphWeightData.UpdateNumActiveMorphTargets()
2952 Если (InDynamicData.IsValidExternalMorphSetLODIndex(InLODIndex))
2954   Записывает в ExternalMorphSets значение InDynamicData.GetExternalMorphSets(InLODIndex)
2957 Объявляет — const FSkeletalMeshSceneProxy* SkeletalMeshProxy = static_cast<const FSkeletalMeshSceneProxy*>(InSceneProxy);
2959 Ветка препроцессора — #if RHI_RAYTRACING
2960   Объявляет — int32 RayTracingLODBias = GetRayTracingSkeletalMeshGlobalLODBias();
2962   Если (InMeshObject->GetGPUSkinTechnique(LODIndex) == ESkeletalMeshGPUSkinTechnique::MeshDeformer)
2964     Записывает в RayTracingLODBias значение 0
2967   Объявляет — const bool bVisibleInRayTracing = SkeletalMeshProxy ? SkeletalMeshProxy->IsVisibleInRayTracing() : true;
2968   Записывает в RayTracingLODIndex значение bVisibleInRayTracing ? FMath::Clamp(FMath::Max(LODIndex + RayTracingLODBias, InMeshObject->RayTracingMinLOD), LODIndex, InSkeletalMeshRenderData->LODRenderData.Num() - 1) : -1
2972 Если (InDynamicData.bUseReferenceToLocalMatrices)
2974   Записывает в ReferenceToLocal значение InDynamicData.ReferenceToLocalMatrices
2975   Ветка препроцессора — #if RHI_RAYTRACING
2976     Если (bVisibleInRayTracing && RayTracingLODIndex != LODIndex)
2978       Записывает в ReferenceToLocalForRayTracing значение InDynamicData.ReferenceToLocalMatrices
2981       Вызывает UpdateBonesRemovedByLOD(InMeshObject, ReferenceToLocalForRayTracing, InDynamicData, InSkinnedAsset, LODIndex, false)
2985   Выбор ветви — switch(PreviousBoneTransformUpdateMode)
2987     Ветка EPreviousBoneTransformUpdateMode::None
2989       Вызывает PreviousReferenceToLocal.Reset()
2990       Выходит из ближайшего цикла или switch — break;
2991     Ветка EPreviousBoneTransformUpdateMode::UpdatePrevious
2992       Записывает в PreviousReferenceToLocal значение InDynamicData.PreviousReferenceToLocalMatrices
2993       Выходит из ближайшего цикла или switch — break;
2994     Ветка EPreviousBoneTransformUpdateMode::DuplicateCurrentToPrevious
2995       Записывает в PreviousReferenceToLocal значение ReferenceToLocal
2996       Выходит из ближайшего цикла или switch — break;
2999 Иначе
3002   Объявляет — const TArray<FBoneIndexType>* ExtraRequiredBoneIndices = nullptr;
3003   Если (SkeletalMeshProxy && !SkeletalMeshProxy->IsNaniteMesh())
3006     Записывает в ExtraRequiredBoneIndices значение &SkeletalMeshProxy->GetSortedShadowBoneIndices()
3009   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
3010     Вызывает check(!MeshComponentSpaceTransforms.Num())
3012     Вызывает MeshComponentSpaceTransforms.Append(InDynamicData.GetComponentSpaceTransforms())
3014     Объявляет — const bool bCalculateComponentSpaceTransformsFromLeader = MeshComponentSpaceTransforms.IsEmpty();
3015     Объявляет — TArray<FTransform>* const LeaderBoneMappedMeshComponentSpaceTransforms = bCalculateComponentSpaceTransformsFromLeader ? &MeshComponentSpaceTransforms : nullptr;
3016     Ветка препроцессора — #else
3017       Объявляет — TArray<FTransform>* const LeaderBoneMappedMeshComponentSpaceTransforms = nullptr;
3020   Вызывает UpdateRefToLocalMatrices( ReferenceToLocal, InDynamicData, InSkinnedAsset, InSkeletalMeshRenderData, LODIndex, ExtraRequiredBoneIndices, LeaderBoneMappedMeshComponentSpaceTransforms )
3021   Ветка препроцессора — #if RHI_RAYTRACING
3022     Если (bVisibleInRayTracing && RayTracingLODIndex != LODIndex)
3024       Записывает в ReferenceToLocalForRayTracing значение ReferenceToLocal
3027       Вызывает UpdateBonesRemovedByLOD(InMeshObject, ReferenceToLocalForRayTracing, InDynamicData, InSkinnedAsset, LODIndex, false)
3031   Выбор ветви — switch(PreviousBoneTransformUpdateMode)
3033     Ветка EPreviousBoneTransformUpdateMode::None
3035       Вызывает PreviousReferenceToLocal.Reset()
3036       Выходит из ближайшего цикла или switch — break;
3037     Ветка EPreviousBoneTransformUpdateMode::UpdatePrevious
3038       Вызывает UpdatePreviousRefToLocalMatrices(PreviousReferenceToLocal, InDynamicData, InSkinnedAsset, InSkeletalMeshRenderData, LODIndex, ExtraRequiredBoneIndices)
3039       Выходит из ближайшего цикла или switch — break;
3040     Ветка EPreviousBoneTransformUpdateMode::DuplicateCurrentToPrevious
3041       Записывает в PreviousReferenceToLocal значение ReferenceToLocal
3042       Выходит из ближайшего цикла или switch — break;
3046 Вызывает SectionIdsUseByActiveMorphTargets.Reset()
3049 Если (ExternalMorphWeightData.HasActiveMorphs())
3051   Объявляет — const FSkeletalMeshLODRenderData& LOD = InSkeletalMeshRenderData->LODRenderData[LODIndex];
3052   Вызывает SectionIdsUseByActiveMorphTargets.SetNumUninitialized(LOD.RenderSections.Num(), EAllowShrinking::No)
3053   Цикл — for (int32 Index = 0; Index < LOD.RenderSections.Num(); ++Index)
3055     Записывает в SectionIdsUseByActiveMorphTargets[Index] значение Index
3059 Объявляет — const float MorphTargetMaxBlendWeight = UE::SkeletalRender::Settings::GetMorphTargetMaxBlendWeight();
3062 Вызывает ActiveMorphTargets.Reserve(InActiveMorphTargets.Num())
3063 Перебор — for(const TTuple<const UMorphTarget*, int32>& MorphItem: InActiveMorphTargets)
3065   Объявляет — const UMorphTarget* MorphTarget = MorphItem.Key;
3066   Объявляет — const int32 WeightIndex = MorphItem.Value;
3067   Объявляет — const float MorphTargetWeight = MorphTargetWeights[WeightIndex];
3068   Объявляет — const float MorphAbsWeight = FMath::Abs(MorphTargetWeight);
3070   Если ( MorphTarget != nullptr && MorphAbsWeight >= MinMorphTargetBlendWeight && MorphAbsWeight <= MorphTargetMaxBlendWeight && MorphTarget->HasDataForLOD(LODIndex) )
3075     Операция — NumWeightedActiveMorphTargets++
3076     Объявляет — const TArray<int32>& MorphSectionIndices = MorphTarget->GetMorphLODModels()[LODIndex].SectionIndices;
3077     Цикл — for (int32 SecId = 0; SecId < MorphSectionIndices.Num(); ++SecId)
3079       Вызывает SectionIdsUseByActiveMorphTargets.AddUnique(MorphSectionIndices[SecId])
3082     Вызывает ActiveMorphTargets.Add(MorphTarget, WeightIndex)
3087 Если (const IClothSimulationDataProvider* Provider = InDynamicData.GetClothSimulationDataProvider())
3089   Вызывает Provider->GetUpdateClothSimulationData_AnyThread(ClothingSimData, ClothObjectLocalToWorld, ClothBlendWeight)
3091 Иначе
3093   Вызывает ClothingSimData.Reset()
3094   Записывает в ClothObjectLocalToWorld значение FMatrix::Identity
3095   Записывает в ClothBlendWeight значение 0.f
3098 Записывает в GPUSkinTechnique значение InMeshObject->GetGPUSkinTechnique(LODIndex)
3100 Если (GPUSkinTechnique != ESkeletalMeshGPUSkinTechnique::MeshDeformer && InDynamicData.GetMeshDeformerInstanceForLOD(LODIndex) != nullptr)
3102   Вызывает UE_LOGF(LogSkeletalGPUSkinMesh, Fatal, "Skeletal mesh %ls, LOD %d is not set to use the mesh deformer skin technique, but the component deformer instance is valid. " "This means a mesh deformer was added but the skeletal mesh object was not recreated.", *InDynamicData.GetFName().ToString(), LODIndex)
3107 Если (!IsSkeletalMeshClothBlendEnabled())
3109   Записывает в ClothBlendWeight значение 0.f
3112 Ветка препроцессора — #if RHI_RAYTRACING
3113   Если (bVisibleInRayTracing && SkeletalMeshProxy && !SkeletalMeshProxy->IsNaniteMesh())
3116     Записывает в bAnySegmentUsesWorldPositionOffset значение SkeletalMeshProxy->bAnySegmentUsesWorldPositionOffset
```

<a id="sym-1351657"></a>

## FDynamicSkelMeshObjectDataGPUSkin::ActiveMorphTargetsEqual

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.cpp, строка 3121 · function

```
bool FDynamicSkelMeshObjectDataGPUSkin::ActiveMorphTargetsEqual(const FMorphTargetWeightMap & InCompareActiveMorphTargets,const TArray<float> & CompareMorphTargetWeights) const
```

AST · строки 3121–3147

```
3126 Если (InCompareActiveMorphTargets.Num() != ActiveMorphTargets.Num())
3128   Возвращает false
3131 Перебор — for(const TTuple<const UMorphTarget*, int32>& MorphItem: ActiveMorphTargets)
3133   Объявляет — const UMorphTarget* MorphTarget = MorphItem.Key;
3134   Объявляет — const int32 WeightIndex = MorphItem.Value;
3135   Объявляет — const int32* CompareWeightIndex = InCompareActiveMorphTargets.Find(MorphTarget);
3136   Если (CompareWeightIndex == nullptr)
3138     Возвращает false
3141   Если ( FMath::Abs(MorphTargetWeights[WeightIndex] - CompareMorphTargetWeights[*CompareWeightIndex]) >= GMorphTargetWeightThreshold)
3143     Возвращает false
3146 Возвращает true
```

<a id="sym-1351658"></a>

## GetSkinWeightVertexBufferInfo

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 46 · prototype

```
FSkinWeightVertexBufferInfo GetSkinWeightVertexBufferInfo(const FSkinWeightVertexBuffer * Buffer)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351616)

<a id="sym-1351659"></a>

## FDynamicSkelMeshObjectDataGPUSkin::FDynamicSkelMeshObjectDataGPUSkin

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 56 · function

```
FDynamicSkelMeshObjectDataGPUSkin::FDynamicSkelMeshObjectDataGPUSkin()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает Reset()
```

<a id="sym-1351660"></a>

## FDynamicSkelMeshObjectDataGPUSkin::Reset

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 61 · prototype

```
int32 FDynamicSkelMeshObjectDataGPUSkin::Reset()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351655)

<a id="sym-1351661"></a>

## FDynamicSkelMeshObjectDataGPUSkin::InitDynamicSkelMeshObjectDataGPUSkin

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 72 · prototype

```
void FDynamicSkelMeshObjectDataGPUSkin::InitDynamicSkelMeshObjectDataGPUSkin(const FSkinnedMeshSceneProxyDynamicData & InDynamicData,const FPrimitiveSceneProxy * SceneProxy,const USkinnedAsset * InSkinnedAsset,FSkeletalMeshRenderData * InSkeletalMeshRenderData,FSkeletalMeshObjectGPUSkin * InMeshObject,int32 InLODIndex,const FMorphTargetWeightMap & InActiveMorphTargets,const TArray<float> & InMorphTargetWeights,EPreviousBoneTransformUpdateMode PreviousBoneTransformUpdateMode,const FExternalMorphWeightData & InExternalMorphWeightData)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351656)

Комментарий исходника

```
Constructor
Updates the ReferenceToLocal matrices using the new dynamic data.
@param	InSkelMeshComponent - parent skel mesh component
@param	InLODIndex - each lod has its own bone map 
@param	InActiveMorphTargets - morph targets active for the mesh
@param	InMorphTargetWeights - All morph target weights for the mesh
```

<a id="sym-1351662"></a>

## FDynamicSkelMeshObjectDataGPUSkin::GetPreviousReferenceToLocal

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 91 · prototype

```
TConstArrayView<FMatrix44f> FDynamicSkelMeshObjectDataGPUSkin::GetPreviousReferenceToLocal(EGPUSkinCacheEntryMode Mode) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351588)

<a id="sym-1351663"></a>

## FDynamicSkelMeshObjectDataGPUSkin::GetReferenceToLocal

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 92 · prototype

```
TConstArrayView<FMatrix44f> FDynamicSkelMeshObjectDataGPUSkin::GetReferenceToLocal(EGPUSkinCacheEntryMode Mode) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351589)

<a id="sym-1351664"></a>

## FDynamicSkelMeshObjectDataGPUSkin::GetLODIndex

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 93 · prototype

```
int32 FDynamicSkelMeshObjectDataGPUSkin::GetLODIndex(EGPUSkinCacheEntryMode Mode) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351590)

<a id="sym-1351665"></a>

## FDynamicSkelMeshObjectDataGPUSkin::ActiveMorphTargetsEqual

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 143 · prototype

```
bool FDynamicSkelMeshObjectDataGPUSkin::ActiveMorphTargetsEqual(const FMorphTargetWeightMap & InCompareActiveMorphTargets,const TArray<float> & CompareMorphTargetWeights) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351657)

Комментарий исходника

```
Compare the given set of active morph targets with the current list to check if different
@param CompareActiveMorphTargets - array of morphs to compare
@param MorphTargetWeights - array of morphs weights to compare
@return true if both sets of active morphs are equal
```

<a id="sym-1351666"></a>

## FDynamicSkelMeshObjectDataGPUSkin::IsRequiredUpdate

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 145 · function

```
bool FDynamicSkelMeshObjectDataGPUSkin::IsRequiredUpdate() const
```

Результат определяет оператор != для левого операнда PreviousBoneTransformUpdateMode и правого операнда EPreviousBoneTransformUpdateMode::None.

AST · строки 145–148

```
147 Возвращает PreviousBoneTransformUpdateMode != EPreviousBoneTransformUpdateMode::None
```

<a id="sym-1351667"></a>

## FDynamicSkelMeshObjectDataGPUSkin::GetResourceSizeEx

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 151 · function

```
void FDynamicSkelMeshObjectDataGPUSkin::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 151–157

```
153 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(sizeof(*this))
155 Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(ReferenceToLocal.GetAllocatedSize())
156 Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(ActiveMorphTargets.GetAllocatedSize())
```

<a id="sym-1351668"></a>

## FDynamicSkelMeshObjectDataGPUSkin::IsMorphUpdateNeeded

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 159 · prototype

```
bool FDynamicSkelMeshObjectDataGPUSkin::IsMorphUpdateNeeded(const FDynamicSkelMeshObjectDataGPUSkin * Previous,const FDynamicSkelMeshObjectDataGPUSkin * Current)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351587)

<a id="sym-1351669"></a>

## FMorphGPUSkinVertex::FMorphGPUSkinVertex

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 178 · function

```
FMorphGPUSkinVertex::FMorphGPUSkinVertex()
```

AST · строки 178–178

```
178 Пустое тело функции.
```

<a id="sym-1351670"></a>

## FMorphGPUSkinVertex::FMorphGPUSkinVertex

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 181 · function

```
FMorphGPUSkinVertex::FMorphGPUSkinVertex(const FVector3f & InDeltaPosition,const FVector3f & InDeltaTangentZ)
```

AST · строки 181–185

```
183 Записывает в DeltaPosition значение InDeltaPosition
184 Записывает в DeltaTangentZ значение InDeltaTangentZ
```

<a id="sym-1351671"></a>

## FMorphVertexBuffer::FMorphVertexBuffer

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 197 · function

```
FMorphVertexBuffer::FMorphVertexBuffer()
```

AST · строки 197–204

```
198 Инициализирует — : bHasBeenUpdated(false) , bNeedsInitialClear(true) , bUsesComputeShader(false) , LODIdx(-1) , SkelMeshRenderData(nullptr)
203 Пустое тело функции.
```

<a id="sym-1351672"></a>

## FMorphVertexBuffer::FMorphVertexBuffer

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 211 · function

```
FMorphVertexBuffer::FMorphVertexBuffer(FSkeletalMeshRenderData * InSkelMeshRenderData,int32 InLODIdx,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 211–221

```
212 Инициализирует — : bHasBeenUpdated(false) , bNeedsInitialClear(true) , LODIdx(InLODIdx) , FeatureLevel(InFeatureLevel) , SkelMeshRenderData(InSkelMeshRenderData)
218 Вызывает check(SkelMeshRenderData)
219 Вызывает check(SkelMeshRenderData->LODRenderData.IsValidIndex(LODIdx))
220 Записывает в bUsesComputeShader значение false
```

<a id="sym-1351673"></a>

## FMorphVertexBuffer::InitRHI

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 225 · prototype

```
void FMorphVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351544)

Комментарий исходника

```
Initialize the dynamic RHI for this rendering resource
```

<a id="sym-1351674"></a>

## FMorphVertexBuffer::ReleaseRHI

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 230 · prototype

```
void FMorphVertexBuffer::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351545)

Комментарий исходника

```
Release the dynamic RHI for this rendering resource
```

<a id="sym-1351675"></a>

## FMorphVertexBuffer::RecreateResourcesIfRequired

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 232 · function

```
void FMorphVertexBuffer::RecreateResourcesIfRequired(FRHICommandListBase & RHICmdList,bool bInUsesComputeShader)
```

AST · строки 232–238

```
234 Если (bUsesComputeShader != bInUsesComputeShader)
236   Вызывает UpdateRHI(RHICmdList)
```

<a id="sym-1351676"></a>

## FMorphVertexBuffer::GetFriendlyName

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 243 · function

```
FString FMorphVertexBuffer::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "Morph target mesh vertices". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–243

```
243 Возвращает TEXT("Morph target mesh vertices")
```

<a id="sym-1351677"></a>

## FMorphVertexBuffer::GetResourceSize

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 248 · function

```
SIZE_T FMorphVertexBuffer::GetResourceSize() const
```

AST · строки 248–262

```
250 Объявляет — SIZE_T ResourceSize = sizeof(*this);
252 Если (VertexBufferRHI)
255   Объявляет — FSkeletalMeshLODRenderData& LodData = SkelMeshRenderData->LODRenderData[LODIdx];
258   Обновляет ResourceSize операцией += с LodData.GetNumVertices() * sizeof(FMorphGPUSkinVertex)
261 Возвращает ResourceSize
```

<a id="sym-1351678"></a>

## FMorphVertexBuffer::GetNumVerticies

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 264 · function

```
SIZE_T FMorphVertexBuffer::GetNumVerticies() const
```

AST · строки 264–270

```
267 Объявляет — FSkeletalMeshLODRenderData& LodData = SkelMeshRenderData->LODRenderData[LODIdx];
269 Возвращает LodData.GetNumVertices()
```

<a id="sym-1351679"></a>

## FMorphVertexBuffer::GetSRV

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 279 · function

```
FRHIShaderResourceView * FMorphVertexBuffer::GetSRV() const
```

AST · строки 279–282

```
281 Возвращает SRVValue
```

<a id="sym-1351680"></a>

## FMorphVertexBuffer::GetUAV

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 285 · function

```
FRHIUnorderedAccessView * FMorphVertexBuffer::GetUAV() const
```

AST · строки 285–288

```
287 Возвращает UAVValue
```

<a id="sym-1351681"></a>

## FMorphVertexBuffer::GetLODRenderData

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 290 · function

```
FSkeletalMeshLODRenderData * FMorphVertexBuffer::GetLODRenderData() const
```

AST · строки 290–290

```
290 Возвращает &SkelMeshRenderData->LODRenderData[LODIdx]
```

<a id="sym-1351682"></a>

## FMorphVertexBufferPool::FMorphVertexBufferPool

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 321 · function

```
FMorphVertexBufferPool::FMorphVertexBufferPool(FSkeletalMeshRenderData * InSkelMeshRenderData,int32 InLOD,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 321–325

```
323 Записывает в MorphVertexBuffers[0] значение FMorphVertexBuffer(InSkelMeshRenderData, InLOD, InFeatureLevel)
324 Записывает в MorphVertexBuffers[1] значение FMorphVertexBuffer(InSkelMeshRenderData, InLOD, InFeatureLevel)
```

<a id="sym-1351683"></a>

## FMorphVertexBufferPool::~FMorphVertexBufferPool

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 327 · function

```
FMorphVertexBufferPool::~FMorphVertexBufferPool()
```

AST · строки 327–335

```
331 Если (bInitializedResources)
333   Вызывает ReleaseResources()
```

<a id="sym-1351684"></a>

## FMorphVertexBufferPool::InitResources

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 337 · prototype

```
void FMorphVertexBufferPool::InitResources(FName OwnerName)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351546)

<a id="sym-1351685"></a>

## FMorphVertexBufferPool::ReleaseResources

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 338 · prototype

```
void FMorphVertexBufferPool::ReleaseResources()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351547)

<a id="sym-1351686"></a>

## FMorphVertexBufferPool::GetResourceSize

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 339 · prototype

```
SIZE_T FMorphVertexBufferPool::GetResourceSize() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351548)

<a id="sym-1351687"></a>

## FMorphVertexBufferPool::EnableDoubleBuffer

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 340 · prototype

```
void FMorphVertexBufferPool::EnableDoubleBuffer(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351549)

<a id="sym-1351688"></a>

## FMorphVertexBufferPool::IsInitialized

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 341 · function

```
bool FMorphVertexBufferPool::IsInitialized() const
```

AST · строки 341–341

```
341 Возвращает bInitializedResources
```

<a id="sym-1351689"></a>

## FMorphVertexBufferPool::IsDoubleBuffered

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 342 · function

```
bool FMorphVertexBufferPool::IsDoubleBuffered() const
```

AST · строки 342–342

```
342 Возвращает bDoubleBuffer
```

<a id="sym-1351690"></a>

## FMorphVertexBufferPool::SetUpdatedFrameNumber

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 343 · function

```
void FMorphVertexBufferPool::SetUpdatedFrameNumber(uint32 FrameNumber)
```

Выполняет присваивание UpdatedFrameNumber из FrameNumber. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 343–343

```
343 Записывает в UpdatedFrameNumber значение FrameNumber
```

<a id="sym-1351691"></a>

## FMorphVertexBufferPool::GetUpdatedFrameNumber

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 344 · function

```
uint32 FMorphVertexBufferPool::GetUpdatedFrameNumber() const
```

AST · строки 344–344

```
344 Возвращает UpdatedFrameNumber
```

<a id="sym-1351692"></a>

## FMorphVertexBufferPool::SetCurrentRevisionNumber

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 345 · prototype

```
void FMorphVertexBufferPool::SetCurrentRevisionNumber(uint32 RevisionNumber)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351550)

<a id="sym-1351693"></a>

## FMorphVertexBufferPool::GetMorphVertexBufferForReading

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 346 · prototype

```
const FMorphVertexBuffer & FMorphVertexBufferPool::GetMorphVertexBufferForReading(bool bPrevious) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351552)

<a id="sym-1351694"></a>

## FMorphVertexBufferPool::TryGetMorphVertexBufferForReading

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 351 · prototype

```
const FMorphVertexBuffer * FMorphVertexBufferPool::TryGetMorphVertexBufferForReading(bool bPrevious) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351553)

Комментарий исходника

```
Non-asserting variant of GetMorphVertexBufferForReading. Returns nullptr if the underlying
VertexBufferRHI isn't valid yet
```

<a id="sym-1351695"></a>

## FMorphVertexBufferPool::GetMorphVertexBufferForWriting

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 352 · prototype

```
FMorphVertexBuffer & FMorphVertexBufferPool::GetMorphVertexBufferForWriting()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351554)

<a id="sym-1351696"></a>

## FMorphVertexBufferPool::GetReadingIndex

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 356 · prototype

```
uint32 FMorphVertexBufferPool::GetReadingIndex(bool bPrevious) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351551)

Комментарий исходника

```
Resolves which MorphVertexBuffers[] slot a reader should observe
```

<a id="sym-1351697"></a>

## FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectGPUSkin

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 381 · prototype

```
FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectGPUSkin(const USkinnedMeshComponent * InMeshComponent,FSkeletalMeshRenderData * InSkelMeshRenderData,ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351576)

Комментарий исходника

```
@param	InSkeletalMeshComponent - skeletal mesh primitive we want to render
```

<a id="sym-1351698"></a>

## FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectGPUSkin

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 382 · prototype

```
FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectGPUSkin(const FSkinnedMeshSceneProxyDesc & InMeshDesc,FSkeletalMeshRenderData * InSkelMeshRenderData,ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351577)

<a id="sym-1351699"></a>

## FSkeletalMeshObjectGPUSkin::~FSkeletalMeshObjectGPUSkin

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 383 · prototype

```
FSkeletalMeshObjectGPUSkin::~FSkeletalMeshObjectGPUSkin()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351579)

<a id="sym-1351700"></a>

## FSkeletalMeshObjectGPUSkin::InitResources

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 386 · prototype

```
void FSkeletalMeshObjectGPUSkin::InitResources(const FSkinnedMeshSceneProxyDesc & InMeshDesc)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351580)

Комментарий исходника

```
~ Begin FSkeletalMeshObject Interface
```

<a id="sym-1351701"></a>

## FSkeletalMeshObjectGPUSkin::ReleaseResources

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 387 · prototype

```
void FSkeletalMeshObjectGPUSkin::ReleaseResources()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351581)

<a id="sym-1351702"></a>

## FSkeletalMeshObjectGPUSkin::Update

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 388 · prototype

```
void FSkeletalMeshObjectGPUSkin::Update(int32 LODIndex,const FSkinnedMeshSceneProxyDynamicData & InSkeletalMeshDynamicData,const FPrimitiveSceneProxy * InSceneProxy,const USkinnedAsset * InSkinnedAsset,const FMorphTargetWeightMap & InActiveMorphTargets,const TArray<float> & InMorphTargetWeights,EPreviousBoneTransformUpdateMode PreviousBoneTransformUpdateMode,const FExternalMorphWeightData & InExternalMorphWeightData)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351584)

<a id="sym-1351703"></a>

## FSkeletalMeshObjectGPUSkin::GetSkinVertexFactory

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 389 · prototype

```
const FVertexFactory * FSkeletalMeshObjectGPUSkin::GetSkinVertexFactory(const FSceneView * View,int32 LODIndex,int32 ChunkIdx,ESkinVertexFactoryMode VFMode=ESkinVertexFactoryMode::Default) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351620)

<a id="sym-1351704"></a>

## FSkeletalMeshObjectGPUSkin::GetStaticSkinVertexFactory

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 390 · prototype

```
const FVertexFactory * FSkeletalMeshObjectGPUSkin::GetStaticSkinVertexFactory(int32 LODIndex,int32 ChunkIdx,ESkinVertexFactoryMode VFMode) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351621)

<a id="sym-1351705"></a>

## FSkeletalMeshObjectGPUSkin::CreateSceneExtensionProxy

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 391 · prototype

```
FSkinningSceneExtensionProxy * FSkeletalMeshObjectGPUSkin::CreateSceneExtensionProxy(const USkinnedAsset * InSkinnedAsset,bool bAllowScaling) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351624)

<a id="sym-1351706"></a>

## FSkeletalMeshObjectGPUSkin::UpdateSceneExtensionHeader

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 392 · prototype

```
void FSkeletalMeshObjectGPUSkin::UpdateSceneExtensionHeader(FRHICommandListBase & RHICmdList,const FSkinningHeader & SkinningHeader,FRHIShaderResourceView * TransformDataBufferSRV) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351625)

<a id="sym-1351707"></a>

## FSkeletalMeshObjectGPUSkin::GetComponentSpaceTransforms

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 393 · prototype

```
TArray<FTransform> * FSkeletalMeshObjectGPUSkin::GetComponentSpaceTransforms() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351647)

<a id="sym-1351708"></a>

## FSkeletalMeshObjectGPUSkin::GetReferenceToLocalMatrices

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 394 · prototype

```
TConstArrayView<FMatrix44f> FSkeletalMeshObjectGPUSkin::GetReferenceToLocalMatrices() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351648)

<a id="sym-1351709"></a>

## FSkeletalMeshObjectGPUSkin::GetPrevReferenceToLocalMatrices

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 395 · prototype

```
TConstArrayView<FMatrix44f> FSkeletalMeshObjectGPUSkin::GetPrevReferenceToLocalMatrices() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351649)

<a id="sym-1351710"></a>

## FSkeletalMeshObjectGPUSkin::GetBoneTransforms

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 396 · prototype

```
FBoneTransforms FSkeletalMeshObjectGPUSkin::GetBoneTransforms() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351650)

<a id="sym-1351711"></a>

## FSkeletalMeshObjectGPUSkin::GetSectionBoneBuffer

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 397 · prototype

```
FBoneBufferSRV FSkeletalMeshObjectGPUSkin::GetSectionBoneBuffer(int32 InLODIndex,int32 InSectionIndex,bool bPreviousFrame) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351651)

<a id="sym-1351712"></a>

## FSkeletalMeshObjectGPUSkin::GetCachedGeometry

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 399 · prototype

```
bool FSkeletalMeshObjectGPUSkin::GetCachedGeometry(FRDGBuilder & GraphBuilder,FCachedGeometry & OutCachedGeometry) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351653)

<a id="sym-1351713"></a>

## FSkeletalMeshObjectGPUSkin::GetDeformerGeometry

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 401 · prototype

```
FMeshDeformerGeometry & FSkeletalMeshObjectGPUSkin::GetDeformerGeometry(int32 LODIndex)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351652)

<a id="sym-1351714"></a>

## FSkeletalMeshObjectGPUSkin::IsGPUSkinMesh

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 403 · function

```
bool FSkeletalMeshObjectGPUSkin::IsGPUSkinMesh() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 403–403

```
403 Возвращает true
```

<a id="sym-1351715"></a>

## FSkeletalMeshObjectGPUSkin::GetDynamicBoundsStartOffset

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 405 · prototype

```
int32 FSkeletalMeshObjectGPUSkin::GetDynamicBoundsStartOffset(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351654)

<a id="sym-1351716"></a>

## FSkeletalMeshObjectGPUSkin::GetRayTracingGeometry

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 413 · function

```
FRayTracingGeometry * FSkeletalMeshObjectGPUSkin::GetRayTracingGeometry()
```

AST · строки 413–413

```
413 Возвращает RayTracingGeometry.HasValidInitializer() && RayTracingGeometry.IsInitialized() ? & RayTracingGeometry : nullptr
```

<a id="sym-1351717"></a>

## FSkeletalMeshObjectGPUSkin::GetRayTracingGeometry

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 414 · function

```
const FRayTracingGeometry * FSkeletalMeshObjectGPUSkin::GetRayTracingGeometry() const
```

AST · строки 414–414

```
414 Возвращает RayTracingGeometry.HasValidInitializer() && RayTracingGeometry.IsInitialized() ? & RayTracingGeometry : nullptr
```

<a id="sym-1351718"></a>

## FSkeletalMeshObjectGPUSkin::GetRayTracingDynamicVertexBuffer

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 417 · function

```
FRWBuffer * FSkeletalMeshObjectGPUSkin::GetRayTracingDynamicVertexBuffer()
```

AST · строки 417–417

```
417 Возвращает RayTracingDynamicVertexBuffer.NumBytes > 0 ? &RayTracingDynamicVertexBuffer : nullptr
```

<a id="sym-1351719"></a>

## FSkeletalMeshObjectGPUSkin::GetRayTracingLOD

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 419 · function

```
int32 FSkeletalMeshObjectGPUSkin::GetRayTracingLOD() const
```

AST · строки 419–429

```
421 Если (DynamicData)
423   Возвращает DynamicData->RayTracingLODIndex
425 Иначе
427   Возвращает 0
```

<a id="sym-1351720"></a>

## FSkeletalMeshObjectGPUSkin::UpdateRayTracingGeometry

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 437 · prototype

```
void FSkeletalMeshObjectGPUSkin::UpdateRayTracingGeometry(FRHICommandListBase & RHICmdList,FSkeletalMeshLODRenderData & LODModel,uint32 LODIndex,TArray<FBufferRHIRef> & VertexBuffers)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351597)

Комментарий исходника

```
Directly update ray tracing geometry. 
This is quicker than the generic dynamic VSinCS path. 
VSinCS path is still required for world position offset materials but this can still use 
the updated vertex buffers from here with a passthrough vertex factory.
```

<a id="sym-1351721"></a>

## FSkeletalMeshObjectGPUSkin::GetLOD

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 441 · function

```
int32 FSkeletalMeshObjectGPUSkin::GetLOD() const
```

AST · строки 441–451

```
443 Если (DynamicData)
445   Возвращает DynamicData->LODIndex
447 Иначе
449   Возвращает 0
```

<a id="sym-1351722"></a>

## FSkeletalMeshObjectGPUSkin::HaveValidDynamicData

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 453 · function

```
bool FSkeletalMeshObjectGPUSkin::HaveValidDynamicData() const
```

AST · строки 453–456

```
455 Возвращает ( DynamicData!=NULL )
```

<a id="sym-1351723"></a>

## FSkeletalMeshObjectGPUSkin::GetResourceSizeEx

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 458 · function

```
void FSkeletalMeshObjectGPUSkin::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 458–474

```
460 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(sizeof(*this))
462 Если (DynamicData)
464   Вызывает DynamicData->GetResourceSizeEx(CumulativeResourceSize)
467 Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(LODs.GetAllocatedSize())
470 Цикл — for (int32 I=0; I<LODs.Num(); ++I)
472   Вызывает LODs[I].GetResourceSizeEx(CumulativeResourceSize)
```

<a id="sym-1351724"></a>

## FSkeletalMeshObjectGPUSkin::IsExternalMorphSetActive

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 478 · prototype

```
bool FSkeletalMeshObjectGPUSkin::IsExternalMorphSetActive(int32 MorphSetID,const FExternalMorphSet & MorphSet) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351598)

Комментарий исходника

```
Check if a given morph set is active or not. If so, we will process it.
```

<a id="sym-1351725"></a>

## FSkeletalMeshObjectGPUSkin::GetSkinWeightVertexBuffer_RenderThread

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 480 · prototype

```
FSkinWeightVertexBufferInfo FSkeletalMeshObjectGPUSkin::GetSkinWeightVertexBuffer_RenderThread(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351623)

<a id="sym-1351726"></a>

## FSkeletalMeshObjectGPUSkin::GetBaseSkinVertexFactory

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 486 · prototype

```
FGPUBaseSkinVertexFactory const * FSkeletalMeshObjectGPUSkin::GetBaseSkinVertexFactory(int32 LODIndex,int32 ChunkIdx) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351622)

Комментарий исходника

```
Get the skin vertex factory for direct skinning. 
This is different from GetSkinVertexFactory because it ignores any passthrough vertex factories that may be in use.
```

<a id="sym-1351727"></a>

## FSkeletalMeshObjectGPUSkin::RefreshClothingTransforms

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 502 · prototype

```
void FSkeletalMeshObjectGPUSkin::RefreshClothingTransforms(const FMatrix & InNewLocalToWorld,uint32 FrameNumber)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351626)

<a id="sym-1351728"></a>

## FSkeletalMeshObjectGPUSkin::UpdateSkinWeightBuffer

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 503 · prototype

```
void FSkeletalMeshObjectGPUSkin::UpdateSkinWeightBuffer(const TArrayView<const FSkelMeshComponentLODInfo> InLODInfo)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351585)

<a id="sym-1351729"></a>

## FSkeletalMeshObjectGPUSkin::GetUsedVertexFactoryData

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 505 · prototype

```
void FSkeletalMeshObjectGPUSkin::GetUsedVertexFactoryData(FSkeletalMeshRenderData * SkelMeshRenderData,int32 InLOD,USkinnedMeshComponent * SkinnedMeshComponent,FSkelMeshRenderSection & RenderSection,ERHIFeatureLevel::Type InFeatureLevel,FPSOPrecacheVertexFactoryDataList & VertexFactoryDataList)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351637)

<a id="sym-1351730"></a>

## FSkeletalMeshObjectGPUSkin::GetGPUSkinTechnique

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 507 · function

```
ESkeletalMeshGPUSkinTechnique FSkeletalMeshObjectGPUSkin::GetGPUSkinTechnique(int32 LODIndex)
```

AST · строки 507–510

```
509 Возвращает LODs[LODIndex].GPUSkinTechnique
```

<a id="sym-1351731"></a>

## FSkeletalMeshObjectGPUSkin::CreateVertexFactory

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 516 · prototype

```
void FSkeletalMeshObjectGPUSkin::CreateVertexFactory(FRHICommandList & RHICmdList,TArray<TUniquePtr<FGPUBaseSkinVertexFactory>> & VertexFactories,TUniquePtr<FGPUSkinPassthroughVertexFactory> * PassthroughVertexFactory,const FSkeletalMeshObjectGPUSkin::FVertexFactoryBuffers & VertexBuffers,ERHIFeatureLevel::Type FeatureLevel,FGPUSkinPassthroughVertexFactory::EVertexAttributeFlags VertexAttributeMask,uint32 NumBones,uint32 BoneOffset,uint32 BaseVertexIndex,bool bUsedForPassthroughVertexFactory,bool bUnifiedBoneBuffer)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351632)

<a id="sym-1351732"></a>

## FSkeletalMeshObjectGPUSkin::UpdateRayTracingGeometry_Internal

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 529 · prototype

```
void FSkeletalMeshObjectGPUSkin::UpdateRayTracingGeometry_Internal(FSkeletalMeshLODRenderData & LODModel,uint32 LODIndex,TArray<FBufferRHIRef> & VertexBuffers,FRayTracingGeometry & RayTracingGeometry,bool bAnySegmentUsesWorldPositionOffset,FSkeletalMeshObject * MeshObject)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351595)

<a id="sym-1351733"></a>

## FSkeletalMeshObjectGPUSkin::FVertexFactoryData::FVertexFactoryData

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 539 · function

```
FSkeletalMeshObjectGPUSkin::FVertexFactoryData::FVertexFactoryData()
```

AST · строки 539–539

```
539 Пустое тело функции.
```

<a id="sym-1351734"></a>

## FSkeletalMeshObjectGPUSkin::FVertexFactoryData::InitVertexFactories

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 556 · prototype

```
void FSkeletalMeshObjectGPUSkin::FVertexFactoryData::InitVertexFactories(FRHICommandList & RHICmdList,const FVertexFactoryBuffers & VertexBuffers,const TArray<FSkelMeshRenderSection> & Sections,ERHIFeatureLevel::Type FeatureLevel,FGPUSkinPassthroughVertexFactory::EVertexAttributeFlags VertexAttributeMask,ESkeletalMeshGPUSkinTechnique GPUSkinTechnique,bool bUnifiedBoneMap)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351639)

Комментарий исходника

```
Init default vertex factory resources for this LOD 

@param VertexBuffers - available vertex buffers to reference in vertex factory streams
@param Sections - relevant section information (either original or from swapped influence)
@param VertexAttributeMask - the mask of vertex attributes that can be written to by the passthrough vertex factory
```

<a id="sym-1351735"></a>

## FSkeletalMeshObjectGPUSkin::FVertexFactoryData::ReleaseVertexFactories

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 565 · prototype

```
void FSkeletalMeshObjectGPUSkin::FVertexFactoryData::ReleaseVertexFactories()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351640)

<a id="sym-1351736"></a>

## FSkeletalMeshObjectGPUSkin::FVertexFactoryData::UpdateVertexFactoryData

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 568 · prototype

```
void FSkeletalMeshObjectGPUSkin::FVertexFactoryData::UpdateVertexFactoryData(const FVertexFactoryBuffers & VertexBuffers)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351641)

Комментарий исходника

```
Refreshes the VertexFactor::FDataType to rebind any vertex buffers
```

<a id="sym-1351737"></a>

## FSkeletalMeshObjectGPUSkin::FVertexFactoryData::GetResourceSize

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 570 · function

```
uint64 FSkeletalMeshObjectGPUSkin::FVertexFactoryData::GetResourceSize() const
```

Возвращает результат VertexFactories.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 570–573

```
572 Возвращает VertexFactories.GetAllocatedSize()
```

<a id="sym-1351738"></a>

## FSkeletalMeshObjectGPUSkin::FVertexFactoryData::FVertexFactoryData

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 576 · prototype

```
FSkeletalMeshObjectGPUSkin::FVertexFactoryData::FVertexFactoryData(const FVertexFactoryData &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1351739"></a>

## FSkeletalMeshObjectGPUSkin::FVertexFactoryData::operator =

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 577 · prototype

```
FVertexFactoryData & FSkeletalMeshObjectGPUSkin::FVertexFactoryData::operator =(const FVertexFactoryData &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1351740"></a>

## FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectLOD::FSkeletalMeshObjectLOD

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 583 · prototype

```
FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectLOD::FSkeletalMeshObjectLOD(FSkeletalMeshRenderData * InSkelMeshRenderData,int32 InLOD,ERHIFeatureLevel::Type InFeatureLevel,FMorphVertexBufferPool * InRecreateBufferPool,ESkeletalMeshGPUSkinTechnique InSkinTechnique)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351614)

<a id="sym-1351741"></a>

## FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectLOD::InitResources

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 595 · prototype

```
void FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectLOD::InitResources(FGPUSkinCache * GPUSkinCache,const FSkelMeshObjectLODInfo & MeshLODInfo,const FSkelMeshComponentLODInfo * CompLODInfo,ERHIFeatureLevel::Type FeatureLevel,FGPUSkinPassthroughVertexFactory::EVertexAttributeFlags VertexAttributeMask,EBoneTransformStorageMode BoneTransformStorageMode,EBoneTransformAllocationMode InBoneTransformAllocationMode)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351642)

Комментарий исходника

```
Init rendering resources for this LOD 
@param MeshLODInfo - information about the state of the bone influence swapping
@param CompLODInfo - information about this LOD from the skeletal component
```

<a id="sym-1351742"></a>

## FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectLOD::ReleaseResources

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 607 · prototype

```
void FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectLOD::ReleaseResources(FGPUSkinCache * GPUSkinCache)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351644)

Комментарий исходника

```
Release rendering resources for this LOD
```

<a id="sym-1351743"></a>

## FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectLOD::InitMorphResources

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 614 · prototype

```
void FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectLOD::InitMorphResources(const FSkelMeshObjectLODInfo & MeshLODInfo,ERHIFeatureLevel::Type FeatureLevel)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351646)

Комментарий исходника

```
Init rendering resources for the morph stream of this LOD
@param MeshLODInfo - information about the state of the bone influence swapping
@param Chunks - relevant chunk information (either original or from swapped influence)
```

<a id="sym-1351744"></a>

## FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectLOD::GetResourceSizeEx

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 619 · function

```
void FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectLOD::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 619–623

```
621 Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(MorphVertexBufferPool->GetResourceSize())
622 Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(GPUSkinVertexFactories.GetResourceSize())
```

<a id="sym-1351745"></a>

## FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectLOD::UpdateMorphVertexBufferCPU

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 663 · prototype

```
void FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectLOD::UpdateMorphVertexBufferCPU(FRHICommandList & RHICmdList,const FMorphTargetWeightMap & InActiveMorphTargets,const TArray<float> & MorphTargetWeights,const TArray<int32> & SectionIdsUseByActiveMorphTargets,bool bGPUSkinCacheEnabled,FMorphVertexBuffer & MorphVertexBuffer)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351619)

Комментарий исходника

```
Update the contents of the morphtarget vertex buffer by accumulating all 
delta positions and delta normals from the set of active morph targets
@param ActiveMorphTargets - Morph to accumulate. assumed to be weighted and have valid targets
@param MorphTargetWeights - All Morph weights
```

<a id="sym-1351746"></a>

## FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectLOD::UpdateMorphVertexBufferGPU

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 666 · prototype

```
void FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectLOD::UpdateMorphVertexBufferGPU(FRHICommandList & RHICmdList,const TArray<float> & MorphTargetWeights,const FMorphTargetVertexInfoBuffers & MorphTargetVertexInfoBuffers,const TArray<int32> & SectionIdsUseByActiveMorphTargets,const FName & OwnerName,EGPUSkinCacheEntryMode Mode,FMorphVertexBuffer & MorphVertexBuffer,bool bClearMorphVertexBuffer,bool bNormalizePass,const FVector4 & MorphScale,const FVector4 & InvMorphScale)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351615)

<a id="sym-1351747"></a>

## FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectLOD::UpdateSkinWeights

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 670 · prototype

```
void FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectLOD::UpdateSkinWeights(const FSkelMeshComponentLODInfo * CompLODInfo,EBoneTransformStorageMode BoneTransformStorageMode)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351617)

<a id="sym-1351748"></a>

## FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectLOD::GetVertexBuffers

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 677 · prototype

```
void FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectLOD::GetVertexBuffers(FVertexFactoryBuffers & OutVertexBuffers,FSkeletalMeshLODRenderData & LODData,EBoneTransformStorageMode StorageMode)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351638)

Комментарий исходника

```
Determine the current vertex buffers valid for this LOD

@param OutVertexBuffers output vertex buffers
```

<a id="sym-1351749"></a>

## FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectGPUSkin

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 693 · prototype

```
FSkeletalMeshObjectGPUSkin::FSkeletalMeshObjectGPUSkin(const FSkeletalMeshObjectGPUSkin &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1351750"></a>

## FSkeletalMeshObjectGPUSkin::operator =

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 694 · prototype

```
FSkeletalMeshObjectGPUSkin & FSkeletalMeshObjectGPUSkin::operator =(const FSkeletalMeshObjectGPUSkin &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1351751"></a>

## FSkeletalMeshObjectGPUSkin::InitMorphResources

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 696 · prototype

```
void FSkeletalMeshObjectGPUSkin::InitMorphResources()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351583)

<a id="sym-1351752"></a>

## FSkeletalMeshObjectGPUSkin::UpdateBufferData

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 698 · prototype

```
void FSkeletalMeshObjectGPUSkin::UpdateBufferData(FRHICommandList & RHICmdList,EGPUSkinCacheEntryMode Mode)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351592)

<a id="sym-1351753"></a>

## FSkeletalMeshObjectGPUSkin::ProcessUpdatedDynamicData

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 699 · prototype

```
void FSkeletalMeshObjectGPUSkin::ProcessUpdatedDynamicData(FRHICommandList & RHICmdList,EGPUSkinCacheEntryMode Mode)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351593)

<a id="sym-1351754"></a>

## FSkeletalMeshObjectGPUSkin::UpdateMorphVertexBuffer

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 700 · prototype

```
void FSkeletalMeshObjectGPUSkin::UpdateMorphVertexBuffer(FRHICommandList & RHICmdList)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351601)

<a id="sym-1351755"></a>

## FSkeletalMeshObjectGPUSkin::IsRayTracingSkinCacheUpdateNeeded

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 702 · function

```
bool FSkeletalMeshObjectGPUSkin::IsRayTracingSkinCacheUpdateNeeded() const
```

AST · строки 702–712

```
704 Ветка препроцессора — #if RHI_RAYTRACING
705   Возвращает DynamicData->RayTracingLODIndex != -1 && DynamicData->GPUSkinTechnique != ESkeletalMeshGPUSkinTechnique::MeshDeformer && ShouldUseSeparateSkinCacheEntryForRayTracing() && GetSkeletalMeshRenderData().bSupportRayTracing
709   Ветка препроцессора — #else
710     Возвращает false
```

<a id="sym-1351756"></a>

## FSkeletalMeshObjectGPUSkin::IsSkinCacheEnabled

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 714 · prototype

```
bool FSkeletalMeshObjectGPUSkin::IsSkinCacheEnabled(EGPUSkinCacheEntryMode Mode) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351591)

<a id="sym-1351757"></a>

## FGPUMorphUpdateCS::DECLARE_SHADER_TYPE

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 742 · prototype

```
FGPUMorphUpdateCS::DECLARE_SHADER_TYPE(FGPUMorphUpdateCS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1351758"></a>

## FGPUMorphUpdateCS::FGPUMorphUpdateCS

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 744 · prototype

```
FGPUMorphUpdateCS::FGPUMorphUpdateCS()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351602)

<a id="sym-1351759"></a>

## FGPUMorphUpdateCS::FGPUMorphUpdateCS

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 745 · prototype

```
FGPUMorphUpdateCS::FGPUMorphUpdateCS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351603)

<a id="sym-1351760"></a>

## FGPUMorphUpdateCS::SetParameters

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 749 · prototype

```
void FGPUMorphUpdateCS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FVector4 & LocalScale,const FMorphTargetVertexInfoBuffers & MorphTargetVertexInfoBuffers,FMorphVertexBuffer & MorphVertexBuffer,uint32 NumGroups,uint32 BatchOffsets[MorphTargetDispatchBatchSize],uint32 GroupOffsets[MorphTargetDispatchBatchSize],float Weights[MorphTargetDispatchBatchSize])
```

[Разбор связанной реализации](symbols-1352.md#sym-1351604)

<a id="sym-1351761"></a>

## FGPUMorphUpdateCS::Dispatch

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 759 · prototype

```
void FGPUMorphUpdateCS::Dispatch(FRHICommandList & RHICmdList,uint32 Size)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351605)

<a id="sym-1351762"></a>

## FGPUMorphUpdateCS::UnsetParameters

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 760 · prototype

```
void FGPUMorphUpdateCS::UnsetParameters(FRHIBatchedShaderUnbinds & BatchedUnbinds)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351606)

<a id="sym-1351763"></a>

## FGPUMorphUpdateCS::ShouldCompilePermutation

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 762 · prototype

```
bool FGPUMorphUpdateCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351607)

<a id="sym-1351764"></a>

## FGPUMorphUpdateCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 765 · prototype

```
FGPUMorphUpdateCS::LAYOUT_FIELD(FShaderResourceParameter,MorphVertexBufferParameter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1351765"></a>

## FGPUMorphUpdateCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 767 · prototype

```
FGPUMorphUpdateCS::LAYOUT_FIELD(FShaderParameter,MorphTargetWeightsParameter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1351766"></a>

## FGPUMorphUpdateCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 768 · prototype

```
FGPUMorphUpdateCS::LAYOUT_FIELD(FShaderParameter,OffsetAndSizeParameter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1351767"></a>

## FGPUMorphUpdateCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 769 · prototype

```
FGPUMorphUpdateCS::LAYOUT_FIELD(FShaderParameter,MorphTargetBatchOffsetsParameter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1351768"></a>

## FGPUMorphUpdateCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 770 · prototype

```
FGPUMorphUpdateCS::LAYOUT_FIELD(FShaderParameter,MorphTargetGroupOffsetsParameter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1351769"></a>

## FGPUMorphUpdateCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 771 · prototype

```
FGPUMorphUpdateCS::LAYOUT_FIELD(FShaderParameter,PositionScaleParameter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1351770"></a>

## FGPUMorphUpdateCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 772 · prototype

```
FGPUMorphUpdateCS::LAYOUT_FIELD(FShaderParameter,PrecisionParameter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1351771"></a>

## FGPUMorphUpdateCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 773 · prototype

```
FGPUMorphUpdateCS::LAYOUT_FIELD(FShaderParameter,NumGroupsParameter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1351772"></a>

## FGPUMorphUpdateCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 775 · prototype

```
FGPUMorphUpdateCS::LAYOUT_FIELD(FShaderResourceParameter,MorphDataBufferParameter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1351773"></a>

## FGPUMorphNormalizeCS::DECLARE_SHADER_TYPE

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 781 · prototype

```
FGPUMorphNormalizeCS::DECLARE_SHADER_TYPE(FGPUMorphNormalizeCS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1351774"></a>

## FGPUMorphNormalizeCS::FGPUMorphNormalizeCS

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 783 · prototype

```
FGPUMorphNormalizeCS::FGPUMorphNormalizeCS()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351608)

<a id="sym-1351775"></a>

## FGPUMorphNormalizeCS::FGPUMorphNormalizeCS

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 784 · prototype

```
FGPUMorphNormalizeCS::FGPUMorphNormalizeCS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351609)

<a id="sym-1351776"></a>

## FGPUMorphNormalizeCS::ShouldCompilePermutation

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 786 · prototype

```
bool FGPUMorphNormalizeCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351610)

<a id="sym-1351777"></a>

## FGPUMorphNormalizeCS::SetParameters

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 788 · prototype

```
void FGPUMorphNormalizeCS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FVector4 & LocalScale,const FMorphTargetVertexInfoBuffers & MorphTargetVertexInfoBuffers,FMorphVertexBuffer & MorphVertexBuffer,uint32 NumVertices)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351611)

<a id="sym-1351778"></a>

## FGPUMorphNormalizeCS::Dispatch

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 790 · prototype

```
void FGPUMorphNormalizeCS::Dispatch(FRHICommandList & RHICmdList,uint32 NumVertices)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351612)

<a id="sym-1351779"></a>

## FGPUMorphNormalizeCS::UnsetParameters

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 791 · prototype

```
void FGPUMorphNormalizeCS::UnsetParameters(FRHIBatchedShaderUnbinds & BatchedUnbinds)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351613)

<a id="sym-1351780"></a>

## FGPUMorphNormalizeCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 794 · prototype

```
FGPUMorphNormalizeCS::LAYOUT_FIELD(FShaderResourceParameter,MorphVertexBufferParameter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1351781"></a>

## FGPUMorphNormalizeCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 796 · prototype

```
FGPUMorphNormalizeCS::LAYOUT_FIELD(FShaderParameter,PositionScaleParameter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1351782"></a>

## FGPUMorphNormalizeCS::LAYOUT_FIELD

Source/Runtime/Engine/Private/SkeletalRenderGPUSkin.h, строка 797 · prototype

```
FGPUMorphNormalizeCS::LAYOUT_FIELD(FShaderParameter,NumVerticesParameter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1351783"></a>

## FDynamicSkelMeshObjectDataNanite::Reset

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 29 · function

```
int32 FDynamicSkelMeshObjectDataNanite::Reset()
```

AST · строки 29–45

```
31 Объявляет — int32 Size = sizeof(FDynamicSkelMeshObjectDataNanite);
33 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
34   Вызывает ComponentSpaceTransforms.Reset()
35   Обновляет Size операцией += с ComponentSpaceTransforms.GetAllocatedSize()
38 Вызывает PreviousReferenceToLocal.Reset()
39 Обновляет Size операцией += с PreviousReferenceToLocal.GetAllocatedSize()
41 Вызывает ReferenceToLocal.Reset()
42 Обновляет Size операцией += с ReferenceToLocal.GetAllocatedSize()
44 Возвращает Size
```

<a id="sym-1351784"></a>

## FDynamicSkelMeshObjectDataNanite::Init

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 47 · function

```
void FDynamicSkelMeshObjectDataNanite::Init(USkinnedMeshComponent * InComponent,FSkeletalMeshRenderData * InRenderData,int32 InLODIndex,EPreviousBoneTransformUpdateMode InPreviousBoneTransformUpdateMode,FSkeletalMeshObjectNanite * InMeshObject)
```

AST · строки 47–61

```
54 Вызывает Init( FSkinnedMeshSceneProxyDynamicData(InComponent), InComponent->GetSkinnedAsset(), InRenderData, InLODIndex, InPreviousBoneTransformUpdateMode, InMeshObject)
```

<a id="sym-1351785"></a>

## FDynamicSkelMeshObjectDataNanite::Init

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 63 · function

```
void FDynamicSkelMeshObjectDataNanite::Init(const FSkinnedMeshSceneProxyDynamicData & InDynamicData,const USkinnedAsset * InSkinnedAsset,FSkeletalMeshRenderData * InRenderData,int32 InLODIndex,EPreviousBoneTransformUpdateMode InPreviousBoneTransformUpdateMode,FSkeletalMeshObjectNanite * InMeshObject)
```

AST с фрагментами · строки 63–177

```
72 Записывает в LODIndex значение InLODIndex
73 Записывает в PreviousBoneTransformUpdateMode значение InPreviousBoneTransformUpdateMode
75 Ветка препроцессора — #if RHI_RAYTRACING
76   Записывает в RayTracingLODIndex значение FMath::Clamp(FMath::Max(LODIndex, InMeshObject->RayTracingMinLOD), LODIndex, InRenderData->LODRenderData.Num() - 1)
79 Ветка препроцессора — #if !WITH_EDITOR
81   Записывает в bNeedsBoneTransformsPrevious значение InDynamicData.bDrawInGame
84   Записывает в bNeedsBoneTransformsCurrent значение bNeedsBoneTransformsPrevious || InDynamicData.bCastsHiddenShadow || InDynamicData.bAffectIndirectLightingWhileHidden
85   Ветка препроцессора — #if RHI_RAYTRACING
88   Операция — ;
90   Ветка препроцессора — #else
91     Записывает в bNeedsBoneTransformsCurrent значение true
92     Записывает в bNeedsBoneTransformsPrevious значение true
95 Если (InDynamicData.bUseReferenceToLocalMatrices)
97   Фрагмент с неоднозначным синтаксисом — if (bNeedsBoneTransformsCurrent
98   Ветка препроцессора — #if RHI_RAYTRACING
101   Фрагмент с неоднозначным синтаксисом — )
103   Записывает в ReferenceToLocal значение InDynamicData.ReferenceToLocalMatrices
106   Ветка препроцессора — #if RHI_RAYTRACING
107     Если (RayTracingLODIndex != LODIndex)
109       Записывает в ReferenceToLocalForRayTracing значение InDynamicData.ReferenceToLocalMatrices
112       Вызывает UpdateBonesRemovedByLOD(InMeshObject, ReferenceToLocalForRayTracing, InDynamicData, InSkinnedAsset, LODIndex, false)
116   Если (bNeedsBoneTransformsPrevious)
118     Если (PreviousBoneTransformUpdateMode == EPreviousBoneTransformUpdateMode::UpdatePrevious)
120       Записывает в PreviousReferenceToLocal значение InDynamicData.PreviousReferenceToLocalMatrices
122     Иначе
122       Если (PreviousBoneTransformUpdateMode == EPreviousBoneTransformUpdateMode::DuplicateCurrentToPrevious)
124         Записывает в PreviousReferenceToLocal значение ReferenceToLocal
128 Иначе
130   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
131     Записывает в ComponentSpaceTransforms значение InDynamicData.GetComponentSpaceTransforms()
133     Объявляет — const bool bCalculateComponentSpaceTransformsFromLeader = ComponentSpaceTransforms.IsEmpty();
134     Объявляет — TArray<FTransform>* const LeaderBoneMappedMeshComponentSpaceTransforms = bCalculateComponentSpaceTransformsFromLeader ? &ComponentSpaceTransforms : nullptr;
135     Ветка препроцессора — #else
136       Объявляет — TArray<FTransform>* const LeaderBoneMappedMeshComponentSpaceTransforms = nullptr;
139   Если (bNeedsBoneTransformsCurrent || LODIndex == RayTracingLODIndex)
141     Вызывает UpdateRefToLocalMatrices(ReferenceToLocal, InDynamicData, InSkinnedAsset, InRenderData, LODIndex, nullptr, LeaderBoneMappedMeshComponentSpaceTransforms)
143     Если (bNeedsBoneTransformsCurrent)
145       Вызывает UpdateBonesRemovedByLOD(InMeshObject, ReferenceToLocal, InDynamicData, InSkinnedAsset, LODIndex, false)
149   Ветка препроцессора — #if RHI_RAYTRACING
150     Если (RayTracingLODIndex != LODIndex)
152       Записывает в ReferenceToLocalForRayTracing значение ReferenceToLocal
155       Вызывает UpdateBonesRemovedByLOD(InMeshObject, ReferenceToLocalForRayTracing, InDynamicData, InSkinnedAsset, LODIndex, false)
159   Если (bNeedsBoneTransformsPrevious)
161     Если (PreviousBoneTransformUpdateMode == EPreviousBoneTransformUpdateMode::UpdatePrevious)
163       Вызывает UpdatePreviousRefToLocalMatrices(PreviousReferenceToLocal, InDynamicData, InSkinnedAsset, InRenderData, LODIndex)
164       Вызывает UpdateBonesRemovedByLOD(InMeshObject, PreviousReferenceToLocal, InDynamicData, InSkinnedAsset, LODIndex, true)
166     Иначе
166       Если (PreviousBoneTransformUpdateMode == EPreviousBoneTransformUpdateMode::DuplicateCurrentToPrevious)
168         Записывает в PreviousReferenceToLocal значение ReferenceToLocal
173 Записывает в BoneTransformFrameNumber значение GFrameCounter
174 Записывает в RevisionNumber значение InDynamicData.GetBoneTransformRevisionNumber()
175 Записывает в PreviousRevisionNumber значение InDynamicData.GetPreviousBoneTransformRevisionNumber()
176 Записывает в bRecreating значение InDynamicData.IsRenderStateRecreating()
```

<a id="sym-1351786"></a>

## FDynamicSkelMeshObjectDataNanite::GetResourceSizeEx

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 179 · function

```
void FDynamicSkelMeshObjectDataNanite::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 179–183

```
181 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(sizeof(*this))
182 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(ReferenceToLocal.GetAllocatedSize())
```

<a id="sym-1351787"></a>

## FSkeletalMeshUpdatePacketNanite::Init

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 190 · prototype

```
void FSkeletalMeshUpdatePacketNanite::Init(const FInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351793)

<a id="sym-1351788"></a>

## FSkeletalMeshUpdatePacketNanite::Add

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 191 · prototype

```
void FSkeletalMeshUpdatePacketNanite::Add(FSkeletalMeshObjectNanite * MeshObject,FDynamicSkelMeshObjectDataNanite * DynamicData)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351794)

<a id="sym-1351789"></a>

## FSkeletalMeshUpdatePacketNanite::ProcessStage_Inline

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 192 · prototype

```
void FSkeletalMeshUpdatePacketNanite::ProcessStage_Inline(FRHICommandList & RHICmdList,UE::Tasks::FTaskEvent & TaskEvent)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351795)

<a id="sym-1351790"></a>

## FSkeletalMeshUpdatePacketNanite::ProcessStage_SkinCache

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 193 · prototype

```
void FSkeletalMeshUpdatePacketNanite::ProcessStage_SkinCache(FRHICommandList & RHICmdList,UE::Tasks::FTaskEvent & TaskEvent)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351797)

<a id="sym-1351791"></a>

## FSkeletalMeshUpdatePacketNanite::ProcessStage_Upload

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 194 · prototype

```
void FSkeletalMeshUpdatePacketNanite::ProcessStage_Upload(FRHICommandList & RHICmdList)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351799)

<a id="sym-1351792"></a>

## FSkeletalMeshUpdatePacketNanite::Free

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 195 · prototype

```
void FSkeletalMeshUpdatePacketNanite::Free(FDynamicSkelMeshObjectDataNanite * DynamicData)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351800)

<a id="sym-1351793"></a>

## FSkeletalMeshUpdatePacketNanite::Init

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 220 · function

```
void FSkeletalMeshUpdatePacketNanite::Init(const FInitializer & Initializer)
```

AST · строки 220–232

```
222 Вызывает DynamicDatas.Reserve(Initializer.NumUpdates)
223 Ветка препроцессора — #if RHI_RAYTRACING
224   Записывает в bRayTracingEnabled значение IsRayTracingEnabled()
225   Вызывает SkinCacheRayTracing.Reserve(Initializer.NumUpdates)
227   Если (GSkeletalMeshThrottleNaniteRayTracingUpdates > 0)
229     Вызывает SkinCacheRayTracingThrottled.Reserve(Initializer.NumUpdates)
```

<a id="sym-1351794"></a>

## FSkeletalMeshUpdatePacketNanite::Add

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 234 · function

```
void FSkeletalMeshUpdatePacketNanite::Add(FSkeletalMeshObjectNanite * MeshObject,FDynamicSkelMeshObjectDataNanite * DynamicData)
```

AST · строки 234–255

```
236 Вызывает DynamicDatas.Emplace(FDynamicDataEntry{ DynamicData, MeshObject->PreviousDynamicData })
237 Записывает в MeshObject->PreviousDynamicData значение MeshObject->DynamicData
238 Записывает в MeshObject->DynamicData значение DynamicData
239 Вызывает check(DynamicData)
241 Ветка препроцессора — #if RHI_RAYTRACING
242   Если (bRayTracingEnabled && IsSkinCacheForRayTracingSupported() && MeshObject->SkeletalMeshRenderData->bSupportRayTracing)
244     Если (DynamicData->IsRequiredUpdate() || GSkeletalMeshThrottleNaniteRayTracingUpdates <= 0)
246       Вызывает SkinCacheRayTracing.Emplace(MeshObject)
247       Записывает в MeshObject->LastRayTracingBoneTransformUpdate значение DynamicData->BoneTransformFrameNumber
249     Иначе
251       Вызывает SkinCacheRayTracingThrottled.Emplace(FSkinCacheEntryThrottled{ MeshObject, DynamicData->BoneTransformFrameNumber - MeshObject->LastRayTracingBoneTransformUpdate, DynamicData->BoneTransformFrameNumber })
```

<a id="sym-1351795"></a>

## FSkeletalMeshUpdatePacketNanite::ProcessStage_Inline

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 257 · function

```
void FSkeletalMeshUpdatePacketNanite::ProcessStage_Inline(FRHICommandList & RHICmdList,UE::Tasks::FTaskEvent & TaskEvent)
```

AST · строки 257–273

```
259 Если (!DynamicDatas.IsEmpty())
262   Вызывает TaskEvent.AddPrerequisites(UE::Tasks::Launch(UE_SOURCE_LOCATION, [DynamicDatas = MoveTemp(DynamicDatas)] () mutable { TRACE_CPUPROFILER_EVENT_SCOPE(ProcessNaniteDynamicDatas); for (FDynamicDataEntry Entry : DynamicDatas) { FDynamicSkelMeshObjectDataNanite::Release(Entry.Previous); } }, UE::Tasks::ETaskPriority::High))
```

<a id="sym-1351796"></a>

## FSkeletalMeshUpdatePacketNanite::ProcessStage_Inline::__anon9391fdcc0102

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 263 · function

```
FSkeletalMeshUpdatePacketNanite::ProcessStage_Inline::__anon9391fdcc0102()
```

Лямбда AST · строки 263–271

```
262 Захват лямбды — [DynamicDatas = MoveTemp(DynamicDatas)]
264 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ProcessNaniteDynamicDatas)
266 Перебор — for (FDynamicDataEntry Entry : DynamicDatas)
268   Вызывает FDynamicSkelMeshObjectDataNanite::Release(Entry.Previous)
```

<a id="sym-1351797"></a>

## FSkeletalMeshUpdatePacketNanite::ProcessStage_SkinCache

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 275 · function

```
void FSkeletalMeshUpdatePacketNanite::ProcessStage_SkinCache(FRHICommandList & RHICmdList,UE::Tasks::FTaskEvent & TaskEvent)
```

AST · строки 275–317

```
277 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Nanite)
279 Ветка препроцессора — #if RHI_RAYTRACING
280   Если (!SkinCacheRayTracing.IsEmpty())
282     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SkinCacheRayTracing)
283     Перебор — for (FSkeletalMeshObjectNanite* MeshObject : SkinCacheRayTracing)
285       Вызывает MeshObject->ProcessUpdatedDynamicData(RHICmdList, GPUSkinCache)
289   Если (!SkinCacheRayTracingThrottled.IsEmpty())
291     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SkinCacheRayTracingThrottled)
293     Если (GSkeletalMeshThrottleNaniteRayTracingUpdates > 0 && !SkinCacheRayTracingThrottled.IsEmpty())
295       Объявляет — FSkinCacheEntryThrottled* StartIt = SkinCacheRayTracingThrottled.GetData();
296       Объявляет — FSkinCacheEntryThrottled* EndIt = SkinCacheRayTracingThrottled.GetData() + SkinCacheRayTracingThrottled.Num();
297       Объявляет — FSkinCacheEntryThrottled* SortIt = SkinCacheRayTracingThrottled.GetData() + FMath::Min(GSkeletalMeshThrottleNaniteRayTracingUpdates, SkinCacheRayTracingThrottled.Num());
299       Вызывает std::partial_sort(StartIt, SortIt, EndIt, [] (FSkinCacheEntryThrottled A, FSkinCacheEntryThrottled B) { return A.BoneFrameDelta > B.BoneFrameDelta; })
304       Если (SkinCacheRayTracingThrottled.Num() > GSkeletalMeshThrottleNaniteRayTracingUpdates)
306         Вызывает SkinCacheRayTracingThrottled.SetNum(GSkeletalMeshThrottleNaniteRayTracingUpdates, EAllowShrinking::No)
310     Перебор — for (FSkinCacheEntryThrottled Entry : SkinCacheRayTracingThrottled)
312       Вызывает Entry.MeshObject->ProcessUpdatedDynamicData(RHICmdList, GPUSkinCache)
313       Записывает в Entry.MeshObject->LastRayTracingBoneTransformUpdate значение Entry.BoneFrameNumber
```

<a id="sym-1351798"></a>

## FSkeletalMeshUpdatePacketNanite::ProcessStage_SkinCache::__anon9391fdcc0202

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 300 · function

```
FSkeletalMeshUpdatePacketNanite::ProcessStage_SkinCache::__anon9391fdcc0202(FSkinCacheEntryThrottled A, FSkinCacheEntryThrottled B)
```

Лямбда AST · строки 300–302

```
299 Захват лямбды — []
301 Возвращает A.BoneFrameDelta > B.BoneFrameDelta
```

<a id="sym-1351799"></a>

## FSkeletalMeshUpdatePacketNanite::ProcessStage_Upload

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 319 · function

```
void FSkeletalMeshUpdatePacketNanite::ProcessStage_Upload(FRHICommandList & RHICmdList)
```

AST · строки 319–332

```
321 Ветка препроцессора — #if RHI_RAYTRACING
322   Перебор — for (FSkeletalMeshObjectNanite* MeshObject : SkinCacheRayTracing)
324     Вызывает MeshObject->UpdateBoneData(RHICmdList)
327   Перебор — for (FSkinCacheEntryThrottled Entry : SkinCacheRayTracingThrottled)
329     Вызывает Entry.MeshObject->UpdateBoneData(RHICmdList)
```

<a id="sym-1351800"></a>

## FSkeletalMeshUpdatePacketNanite::Free

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 334 · function

```
void FSkeletalMeshUpdatePacketNanite::Free(FDynamicSkelMeshObjectDataNanite * DynamicData)
```

Передаёт управление FDynamicSkelMeshObjectDataNanite::Release с аргументами DynamicData. Сам вызов записан как отдельная инструкция.

AST · строки 334–337

```
336 Вызывает FDynamicSkelMeshObjectDataNanite::Release(DynamicData)
```

<a id="sym-1351801"></a>

## REGISTER_SKELETAL_MESH_UPDATE_BACKEND

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 339 · prototype

```
REGISTER_SKELETAL_MESH_UPDATE_BACKEND(FSkeletalMeshUpdatePacketNanite)
```

[Одноимённые определения макроса](macros.md#macro-1723)

<a id="sym-1351802"></a>

## FSkeletalMeshObjectNanite::FSkeletalMeshObjectNanite

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 343 · function

```
FSkeletalMeshObjectNanite::FSkeletalMeshObjectNanite(USkinnedMeshComponent * InComponent,FSkeletalMeshRenderData * InRenderData,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 343–345

```
344 Инициализирует — : FSkeletalMeshObjectNanite(FSkinnedMeshSceneProxyDesc(InComponent), InRenderData, InFeatureLevel)
345 Пустое тело функции.
```

<a id="sym-1351803"></a>

## FSkeletalMeshObjectNanite::FSkeletalMeshObjectNanite

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 347 · function

```
FSkeletalMeshObjectNanite::FSkeletalMeshObjectNanite(const FSkinnedMeshSceneProxyDesc & InMeshDesc,FSkeletalMeshRenderData * InRenderData,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 347–398

```
348 Инициализирует — : FSkeletalMeshObject(InMeshDesc, InRenderData, InFeatureLevel) , DynamicData(nullptr)
351 Записывает в BoneTransformStorageMode значение InRenderData->HasUnifiedBoneMap() ? EBoneTransformStorageMode::BoneMap : EBoneTransformStorageMode::Direct
353 Ветка препроцессора — #if RHI_RAYTRACING
354   Объявляет — FSkeletalMeshObjectNanite* PreviousMeshObject = nullptr;
355   Если (InMeshDesc.PreviousMeshObject && InMeshDesc.PreviousMeshObject->IsNaniteMesh())
357     Записывает в PreviousMeshObject значение (FSkeletalMeshObjectNanite*)InMeshDesc.PreviousMeshObject
360     Если (PreviousMeshObject->SkeletalMeshRenderData != InRenderData || PreviousMeshObject->FeatureLevel != InFeatureLevel)
362       Записывает в PreviousMeshObject значение nullptr
366   Если (PreviousMeshObject)
369     Вызывает ENQUEUE_RENDER_COMMAND(ReleaseSkeletalMeshSkinCacheResources)(UE::RenderCommandPipe::SkeletalMesh, [this, PreviousMeshObject](FRHICommandList& RHICmdList) { SkinCacheEntryForRayTracing = PreviousMeshObject->SkinCacheEntryForRayTracing; // patch entries to point to new GPUSkin FGPUSkinCache::SetEntryGPUSkin(SkinCacheEntryForRayTracing, this); PreviousMeshObject->SkinCacheEntryForRayTracing = nullptr; } )
383 Цикл — for (int32 LODIndex = 0; LODIndex < InRenderData->LODRenderData.Num(); ++LODIndex)
385   Операция — new(LODs) FSkeletalMeshObjectLOD(InFeatureLevel, InRenderData, LODIndex)
388 Вызывает InitResources(InMeshDesc)
390 Вызывает AuditMaterials(&InMeshDesc, NaniteMaterials, true /* Set material usage flags */)
392 Объявляет — const bool bIsMaskingAllowed = Nanite::IsMaskingAllowed(InMeshDesc.GetWorld(), false /* force Nanite for masked */);
394 Записывает в bHasValidMaterials значение NaniteMaterials.IsValid(bIsMaskingAllowed)
396 Вызывает checkf(InMeshDesc.Scene && InMeshDesc.Scene->GetSkeletalMeshUpdater(), TEXT("Scene cannot be null when creating a SkeletalMeshObject."))
397 Записывает в UpdateHandle значение InMeshDesc.Scene->GetSkeletalMeshUpdater()->Create(this)
```

<a id="sym-1351804"></a>

## FSkeletalMeshObjectNanite::FSkeletalMeshObjectNanite::__anon9391fdcc0302

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 371 · function

```
FSkeletalMeshObjectNanite::FSkeletalMeshObjectNanite::__anon9391fdcc0302(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 371–378

```
370 Захват лямбды — [this, PreviousMeshObject]
372 Записывает в SkinCacheEntryForRayTracing значение PreviousMeshObject->SkinCacheEntryForRayTracing
375 Вызывает FGPUSkinCache::SetEntryGPUSkin(SkinCacheEntryForRayTracing, this)
377 Записывает в PreviousMeshObject->SkinCacheEntryForRayTracing значение nullptr
```

<a id="sym-1351805"></a>

## FSkeletalMeshObjectNanite::~FSkeletalMeshObjectNanite

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 400 · function

```
FSkeletalMeshObjectNanite::~FSkeletalMeshObjectNanite()
```

AST · строки 400–406

```
402 Вызывает FDynamicSkelMeshObjectDataNanite::Release(DynamicData)
403 Вызывает FDynamicSkelMeshObjectDataNanite::Release(PreviousDynamicData)
404 Записывает в DynamicData значение nullptr
405 Записывает в PreviousDynamicData значение nullptr
```

<a id="sym-1351806"></a>

## FSkeletalMeshObjectNanite::InitResources

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 408 · function

```
void FSkeletalMeshObjectNanite::InitResources(const FSkinnedMeshSceneProxyDesc & InMeshDesc)
```

AST · строки 408–428

```
410 Цикл — for (int32 LODIndex = 0; LODIndex < LODs.Num(); ++LODIndex)
412   Объявляет — FSkeletalMeshObjectLOD& LOD = LODs[LODIndex];
415   Если (LOD.RenderData->LODRenderData[LODIndex].GetNumVertices() > 0)
417     Объявляет — const FSkelMeshComponentLODInfo* InitLODInfo = InMeshDesc.LODInfo.IsValidIndex(LODIndex) ? &InMeshDesc.LODInfo[LODIndex] : nullptr;
418     Вызывает LOD.InitResources(InitLODInfo, FeatureLevel)
422 Ветка препроцессора — #if RHI_RAYTRACING
423   Если (IsRayTracingEnabled() && bSupportRayTracing)
425     Вызывает BeginInitResource(&RayTracingGeometry, &UE::RenderCommandPipe::SkeletalMesh)
```

<a id="sym-1351807"></a>

## FSkeletalMeshObjectNanite::ReleaseResources

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 430 · function

```
void FSkeletalMeshObjectNanite::ReleaseResources()
```

AST · строки 430–447

```
432 Вызывает UpdateHandle.Release()
434 Вызывает ENQUEUE_RENDER_COMMAND(FSkeletalMeshObjectNanite_ReleaseResources)(UE::RenderCommandPipe::SkeletalMesh, [this](FRHICommandList& RHICmdList) { for (FSkeletalMeshObjectLOD& LOD : LODs) { LOD.ReleaseResources(); } #if RHI_RAYTRACING RayTracingGeometry.ReleaseResource(); FGPUSkinCache::Release(SkinCacheEntryForRayTracing); #endif })
```

<a id="sym-1351808"></a>

## FSkeletalMeshObjectNanite::ReleaseResources::__anon9391fdcc0402

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 436 · function

```
FSkeletalMeshObjectNanite::ReleaseResources::__anon9391fdcc0402(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 436–446

```
435 Захват лямбды — [this]
437 Перебор — for (FSkeletalMeshObjectLOD& LOD : LODs)
439   Вызывает LOD.ReleaseResources()
442 Ветка препроцессора — #if RHI_RAYTRACING
443   Вызывает RayTracingGeometry.ReleaseResource()
444   Вызывает FGPUSkinCache::Release(SkinCacheEntryForRayTracing)
```

<a id="sym-1351809"></a>

## FSkeletalMeshObjectNanite::Update

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 449 · function

```
void FSkeletalMeshObjectNanite::Update(int32 InLODIndex,USkinnedMeshComponent * InComponent,const FMorphTargetWeightMap & InActiveMorphTargets,const TArray<float> & InMorphTargetWeights,EPreviousBoneTransformUpdateMode InPreviousBoneTransformUpdateMode,const FExternalMorphWeightData & InExternalMorphWeightData)
```

AST · строки 449–469

```
457 Если (InComponent)
459   Вызывает Update( InLODIndex, FSkinnedMeshSceneProxyDynamicData(InComponent), InComponent->GetSceneProxy(), InComponent->GetSkinnedAsset(), InActiveMorphTargets, InMorphTargetWeights, InPreviousBoneTransformUpdateMode, InExternalMorphWeightData)
```

<a id="sym-1351810"></a>

## FSkeletalMeshObjectNanite::Update

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 471 · function

```
void FSkeletalMeshObjectNanite::Update(int32 InLODIndex,const FSkinnedMeshSceneProxyDynamicData & InDynamicData,const FPrimitiveSceneProxy * InSceneProxy,const USkinnedAsset * InSkinnedAsset,const FMorphTargetWeightMap & InActiveMorphTargets,const TArray<float> & InMorphTargetWeights,EPreviousBoneTransformUpdateMode InPreviousBoneTransformUpdateMode,const FExternalMorphWeightData & InExternalMorphWeightData)
```

AST · строки 471–477

```
473 Объявляет — FDynamicSkelMeshObjectDataNanite* DynamicDataToAssign = FDynamicSkelMeshObjectDataNanite::Acquire(InDynamicData.ComponentSpaceTransforms.Num());
474 Вызывает DynamicDataToAssign->Init(InDynamicData, InSkinnedAsset, SkeletalMeshRenderData, InLODIndex, InPreviousBoneTransformUpdateMode, this)
476 Вызывает UpdateHandle.Update(DynamicDataToAssign)
```

<a id="sym-1351811"></a>

## FSkeletalMeshObjectNanite::ProcessUpdatedDynamicData

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 479 · function

```
void FSkeletalMeshObjectNanite::ProcessUpdatedDynamicData(FRHICommandList & RHICmdList,FGPUSkinCache * GPUSkinCache)
```

AST · строки 479–543

```
481 Объявляет — const int32 RayTracingLODIndex = DynamicData->RayTracingLODIndex;
482 Объявляет — const TArray<FSkelMeshRenderSection>& Sections = GetRenderSections(RayTracingLODIndex);
483 Объявляет — FSkeletalMeshObjectLOD& LOD = LODs[RayTracingLODIndex];
485 Объявляет — const uint32 RevisionNumber = DynamicData->RevisionNumber;
487 Объявляет — TArray<FGPUSkinCache::FProcessEntrySection, TInlineAllocator<8>> ProcessEntrySections;
488 Вызывает ProcessEntrySections.Reserve(Sections.Num())
490 Если (LOD.UnifiedBoneBuffer)
492   Объявляет — const bool bPrevious = false;
493   Вызывает LOD.UnifiedBoneBuffer->Allocate(RHICmdList, bPrevious)
496 Цикл — for (int32 SectionIdx = 0; SectionIdx < Sections.Num(); SectionIdx++)
498   Объявляет — const FSkelMeshRenderSection& Section = Sections[SectionIdx];
500   Если (!Section.IsValid())
502     Переходит к следующей итерации — continue;
505   Объявляет — FGPUBaseSkinVertexFactory* VertexFactory = LOD.VertexFactories[SectionIdx].Get();
506   Объявляет — FGPUBaseSkinVertexFactory::FShaderDataType& ShaderData = VertexFactory->GetShaderData();
508   Вызывает ShaderData.SetRevisionNumbers(RevisionNumber, RevisionNumber)
509   Записывает в ShaderData.UpdatedFrameNumber значение DynamicData->BoneTransformFrameNumber
512   Объявляет — const bool bPrevious = false;
513   Объявляет — FVertexBufferAndSRV& BoneBuffer = ShaderData.GetBoneBufferForWriting(bPrevious);
514   Если (LOD.UnifiedBoneBuffer)
516     Записывает в BoneBuffer значение LOD.UnifiedBoneBuffer->GetBuffer(bPrevious)
518   Иначе
520     Вызывает ShaderData.AllocateBoneBuffer(RHICmdList, VertexFactory->GetBoneBufferSize(), BoneBuffer)
524   Вызывает ProcessEntrySections.Emplace(FGPUSkinCache::FProcessEntrySection { .SourceVertexFactory = VertexFactory , .Section = &Section , .SectionIndex = SectionIdx })
532 Вызывает GPUSkinCache->ProcessEntry(RHICmdList, FGPUSkinCache::FProcessEntryInputs { .Mode = EGPUSkinCacheEntryMode::RayTracing , .Sections = ProcessEntrySections , .Skin = this , .TargetVertexFactory = LOD.PassthroughVertexFactory.Get() , .CurrentRevisionNumber = RevisionNumber , .LODIndex = RayTracingLODIndex , .bRecreating = DynamicData->bRecreating != 0 }, SkinCacheEntryForRayTracing)
```

<a id="sym-1351812"></a>

## FSkeletalMeshObjectNanite::UpdateBoneData

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 545 · function

```
void FSkeletalMeshObjectNanite::UpdateBoneData(FRHICommandList & RHICmdList)
```

AST · строки 545–576

```
547 Объявляет — const int32 RayTracingLODIndex = DynamicData->RayTracingLODIndex;
548 Объявляет — const TArray<FSkelMeshRenderSection>& Sections = GetRenderSections(RayTracingLODIndex);
549 Объявляет — const FName OwnerName = GetAssetPathName(RayTracingLODIndex);
550 Объявляет — FSkeletalMeshObjectLOD& LOD = LODs[RayTracingLODIndex];
552 Объявляет — TConstArrayView<FMatrix44f> ReferenceToLocalMatrices = DynamicData->GetReferenceToLocal();
554 Если (LOD.UnifiedBoneBuffer)
556   Объявляет — const bool bPrevious = false;
557   Вызывает LOD.UnifiedBoneBuffer->Update(RHICmdList, OwnerName, ReferenceToLocalMatrices, bPrevious)
559 Иначе
561   Цикл — for (int32 SectionIdx = 0; SectionIdx < Sections.Num(); SectionIdx++)
563     Объявляет — const FSkelMeshRenderSection& Section = Sections[SectionIdx];
564     Объявляет — FGPUBaseSkinVertexFactory* VertexFactory = LOD.VertexFactories[SectionIdx].Get();
565     Объявляет — FGPUBaseSkinVertexFactory::FShaderDataType& ShaderData = VertexFactory->GetShaderData();
568     Объявляет — const bool bPrevious = false;
569     Если (FRHIBuffer* VertexBufferRHI = ShaderData.GetBoneBufferForWriting(bPrevious).VertexBufferRHI)
571       Вызывает ShaderData.UpdateBoneData(RHICmdList, OwnerName, ReferenceToLocalMatrices, Section.BoneMap, VertexBufferRHI)
```

<a id="sym-1351813"></a>

## FSkeletalMeshObjectNanite::GetSkinVertexFactory

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 580 · function

```
const FVertexFactory * FSkeletalMeshObjectNanite::GetSkinVertexFactory(const FSceneView * View,int32 LODIndex,int32 ChunkIdx,ESkinVertexFactoryMode VFMode) const
```

AST · строки 580–590

```
582 Вызывает check(LODs.IsValidIndex(LODIndex))
584 Если (VFMode == ESkinVertexFactoryMode::RayTracing)
586   Возвращает LODs[LODIndex].PassthroughVertexFactory.Get()
589 Возвращает LODs[LODIndex].VertexFactories[ChunkIdx].Get()
```

<a id="sym-1351814"></a>

## FSkeletalMeshObjectNanite::GetStaticSkinVertexFactory

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 592 · function

```
const FVertexFactory * FSkeletalMeshObjectNanite::GetStaticSkinVertexFactory(int32 LODIndex,int32 ChunkIdx,ESkinVertexFactoryMode VFMode) const
```

AST · строки 592–602

```
594 Вызывает check(LODs.IsValidIndex(LODIndex))
596 Если (VFMode == ESkinVertexFactoryMode::RayTracing)
598   Возвращает LODs[LODIndex].PassthroughVertexFactory.Get()
601 Возвращает LODs[LODIndex].VertexFactories[ChunkIdx].Get()
```

<a id="sym-1351815"></a>

## FSkeletalMeshObjectNanite::GetComponentSpaceTransforms

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 604 · function

```
TArray<FTransform> * FSkeletalMeshObjectNanite::GetComponentSpaceTransforms() const
```

AST с фрагментами · строки 604–616

```
606 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
607   Если (DynamicData)
609     Возвращает &(DynamicData->ComponentSpaceTransforms)
611   Фрагмент с неоднозначным синтаксисом — else
614 Возвращает nullptr
```

<a id="sym-1351816"></a>

## FSkeletalMeshObjectNanite::GetReferenceToLocalMatrices

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 618 · function

```
TConstArrayView<FMatrix44f> FSkeletalMeshObjectNanite::GetReferenceToLocalMatrices() const
```

AST · строки 618–621

```
620 Возвращает DynamicData->ReferenceToLocal
```

<a id="sym-1351817"></a>

## FSkeletalMeshObjectNanite::GetPrevReferenceToLocalMatrices

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 623 · function

```
TConstArrayView<FMatrix44f> FSkeletalMeshObjectNanite::GetPrevReferenceToLocalMatrices() const
```

AST · строки 623–644

```
625 Если (DynamicData->bNeedsBoneTransformsPrevious)
628   Если (DynamicData->RevisionNumber - DynamicData->PreviousRevisionNumber > 1)
630     Возвращает DynamicData->ReferenceToLocal
633   Если (!DynamicData->PreviousReferenceToLocal.IsEmpty())
635     Возвращает DynamicData->PreviousReferenceToLocal
638   Если (PreviousDynamicData)
640     Возвращает PreviousDynamicData->ReferenceToLocal
643 Возвращает {}
```

<a id="sym-1351818"></a>

## FSkeletalMeshObjectNanite::GetBoneTransforms

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 646 · function

```
FSkeletalMeshObject::FBoneTransforms FSkeletalMeshObjectNanite::GetBoneTransforms() const
```

AST · строки 646–656

```
648 Возвращает FBoneTransforms { .CurrentTransforms = GetReferenceToLocalMatrices() , .PreviousTransforms = GetPrevReferenceToLocalMatrices() , .CurrentRevisionNumber = DynamicData->RevisionNumber , .PreviousRevisionNumber = DynamicData->PreviousRevisionNumber , .UpdateMode = DynamicData->PreviousBoneTransformUpdateMode }
```

<a id="sym-1351819"></a>

## FSkeletalMeshObjectNanite::GetSectionBoneBuffer

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 658 · function

```
FSkeletalMeshObject::FBoneBufferSRV FSkeletalMeshObjectNanite::GetSectionBoneBuffer(int32 InLODIndex,int32 InSectionIndex,bool bPreviousFrame) const
```

AST · строки 658–678

```
660 Объявляет — FBoneBufferSRV Result;
662 Если (!DynamicData || !LODs.IsValidIndex(InLODIndex))
664   Возвращает Result
667 Объявляет — const FSkeletalMeshObjectLOD& LOD = LODs[InLODIndex];
668 Если (LOD.VertexFactories.IsValidIndex(InSectionIndex) && LOD.VertexFactories[InSectionIndex])
670   Объявляет — const FGPUBaseSkinVertexFactory::FShaderDataType& ShaderData = LOD.VertexFactories[InSectionIndex]->GetShaderData();
671   Если (ShaderData.HasBoneBufferForReading(bPreviousFrame))
673     Записывает в Result.SRV значение ShaderData.GetBoneBufferForReading(bPreviousFrame).VertexBufferSRV
677 Возвращает Result
```

<a id="sym-1351820"></a>

## FSkeletalMeshObjectNanite::GetLOD

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 680 · function

```
int32 FSkeletalMeshObjectNanite::GetLOD() const
```

AST · строки 680–684

```
683 Возвращает FMath::Max<int32>(WorkingMinDesiredLODLevel, SkeletalMeshRenderData->CurrentFirstLODIdx)
```

<a id="sym-1351821"></a>

## FSkeletalMeshObjectNanite::HaveValidDynamicData

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 686 · function

```
bool FSkeletalMeshObjectNanite::HaveValidDynamicData() const
```

AST · строки 686–689

```
688 Возвращает (DynamicData != nullptr)
```

<a id="sym-1351822"></a>

## FSkeletalMeshObjectNanite::GetResourceSizeEx

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 691 · function

```
void FSkeletalMeshObjectNanite::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 691–706

```
693 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(sizeof(*this))
695 Если (DynamicData)
697   Вызывает DynamicData->GetResourceSizeEx(CumulativeResourceSize)
700 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(LODs.GetAllocatedSize())
702 Цикл — for (int32 Index = 0; Index < LODs.Num(); ++Index)
704   Вызывает LODs[Index].GetResourceSizeEx(CumulativeResourceSize)
```

<a id="sym-1351823"></a>

## FSkeletalMeshObjectNanite::UpdateSkinWeightBuffer

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 708 · function

```
void FSkeletalMeshObjectNanite::UpdateSkinWeightBuffer(USkinnedMeshComponent * InComponent)
```

Передаёт управление UpdateSkinWeightBuffer с аргументами InComponent->LODInfo. Сам вызов записан как отдельная инструкция.

AST · строки 708–711

```
710 Вызывает UpdateSkinWeightBuffer(InComponent->LODInfo)
```

<a id="sym-1351824"></a>

## FSkeletalMeshObjectNanite::UpdateSkinWeightBuffer

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 713 · function

```
void FSkeletalMeshObjectNanite::UpdateSkinWeightBuffer(const TArrayView<const FSkelMeshComponentLODInfo> InLODInfo)
```

AST · строки 713–737

```
715 Цикл — for (int32 LODIndex = 0; LODIndex < LODs.Num(); ++LODIndex)
717   Объявляет — FSkeletalMeshObjectLOD& LOD = LODs[LODIndex];
720   Если (LOD.RenderData->LODRenderData[LODIndex].GetNumVertices() > 0)
722     Объявляет — const FSkelMeshComponentLODInfo* UpdateLODInfo = InLODInfo.IsValidIndex(LODIndex) ? &InLODInfo[LODIndex] : nullptr;
723     Вызывает LOD.UpdateSkinWeights(UpdateLODInfo)
725     Вызывает ENQUEUE_RENDER_COMMAND(UpdateSkinCacheSkinWeightBuffer)(UE::RenderCommandPipe::SkeletalMesh, [this, LODIndex, WeightBuffer = LOD.MeshObjectWeightBuffer](FRHICommandList& RHICmdList) { LODs[LODIndex].MeshObjectWeightBuffer_RenderThread = GetSkinWeightVertexBufferInfo(WeightBuffer); if (SkinCacheEntryForRayTracing) { FGPUSkinCache::UpdateSkinWeightBuffer(SkinCacheEntryForRayTracing); } })
```

<a id="sym-1351825"></a>

## FSkeletalMeshObjectNanite::UpdateSkinWeightBuffer::__anon9391fdcc0502

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 727 · function

```
FSkeletalMeshObjectNanite::UpdateSkinWeightBuffer::__anon9391fdcc0502(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 727–734

```
726 Захват лямбды — [this, LODIndex, WeightBuffer = LOD.MeshObjectWeightBuffer]
728 Записывает в LODs[LODIndex].MeshObjectWeightBuffer_RenderThread значение GetSkinWeightVertexBufferInfo(WeightBuffer)
730 Если (SkinCacheEntryForRayTracing)
732   Вызывает FGPUSkinCache::UpdateSkinWeightBuffer(SkinCacheEntryForRayTracing)
```

<a id="sym-1351826"></a>

## FSkeletalMeshObjectNanite::CreateSceneExtensionProxy

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 739 · function

```
FSkinningSceneExtensionProxy * FSkeletalMeshObjectNanite::CreateSceneExtensionProxy(const USkinnedAsset * InSkinnedAsset,bool bAllowScaling) const
```

AST · строки 739–742

```
741 Возвращает new FSkinningSceneExtensionProxy(this, InSkinnedAsset, bAllowScaling)
```

<a id="sym-1351827"></a>

## FSkeletalMeshObjectNanite::FSkeletalMeshObjectLOD::InitResources

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 744 · function

```
void FSkeletalMeshObjectNanite::FSkeletalMeshObjectLOD::InitResources(const FSkelMeshComponentLODInfo * InLODInfo,ERHIFeatureLevel::Type InFeatureLevel)
```

Границы Ctags · строки 744–805

```
746 Вызывает check(RenderData)
747 Вызывает check(RenderData->LODRenderData.IsValidIndex(LODIndex))
749 Объявляет — FSkeletalMeshLODRenderData& LODData = RenderData->LODRenderData[LODIndex];
752 Если (IsRayTracingEnabled())
754   Записывает в MeshObjectWeightBuffer значение FSkeletalMeshObject::GetSkinWeightVertexBuffer(LODData, InLODInfo)
756   Объявляет — FSkeletalMeshObjectGPUSkin::FVertexFactoryBuffers VertexBuffers;
757   Записывает в VertexBuffers.StaticVertexBuffers значение &LODData.StaticVertexBuffers
758   Записывает в VertexBuffers.ColorVertexBuffer значение FSkeletalMeshObject::GetColorVertexBuffer(LODData, InLODInfo)
759   Записывает в VertexBuffers.SkinWeightVertexBuffer значение MeshObjectWeightBuffer
760   Записывает в VertexBuffers.MorphVertexBufferPool значение nullptr
761   Записывает в VertexBuffers.APEXClothVertexBuffer значение &LODData.ClothVertexBuffer
762   Записывает в VertexBuffers.NumVertices значение LODData.GetNumVertices()
764   Если (RenderData->HasUnifiedBoneMap())
766     Записывает в UnifiedBoneBuffer значение MakeUnique<FUnifiedBoneBuffer>(RenderData->GetUnifiedBoneMap())
769   Вызывает ENQUEUE_RENDER_COMMAND(FSkeletalMeshObjectLOD_InitResources)(UE::RenderCommandPipe::SkeletalMesh, [this, &LODData, VertexBuffers = MoveTemp(VertexBuffers), InFeatureLevel](FRHICommandList& RHICmdList) { MeshObjectWeightBuffer_RenderThread = GetSkinWeightVertexBufferInfo(VertexBuffers.SkinWeightVertexBuffer); VertexFactories.Empty(LODData.RenderSections.Num()); const FGPUSkinPassthroughVertexFactory::EVertexAttributeFlags VertexAttributeMask = FGPUSkinPassthroughVertexFactory::EVertexAttributeFlags::Position | FGPUSkinPassthroughVertexFactory::EVertexAttributeFlags::Tangent; const bool bUsedForPassthroughVertexFactory = true; const bool bUnifiedBoneBuffer = UnifiedBoneBuffer.IsValid(); uint32 BoneOffset = 0; for (const FSkelMeshRenderSection& Section : LODData.RenderSections) { const uint32 NumBones = Section.BoneMap.Num(); FSkeletalMeshObjectGPUSkin::CreateVertexFactory( RHICmdList, VertexFactories, &PassthroughVertexFactory, VertexBuffers, InFeatureLevel, VertexAttributeMask, NumBones, BoneOffset, Section.BaseVertexIndex, bUsedForPassthroughVertexFactory, bUnifiedBoneBuffer); BoneOffset += bUnifiedBoneBuffer ? 0 : Section.BoneMap.Num(); } })
804 Записывает в bInitialized значение true
```

<a id="sym-1351828"></a>

## FSkeletalMeshObjectNanite::FSkeletalMeshObjectLOD::InitResources::__anon9391fdcc0602

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 771 · function

```
FSkeletalMeshObjectNanite::FSkeletalMeshObjectLOD::InitResources::__anon9391fdcc0602(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 771–801

```
770 Захват лямбды — [this, &LODData, VertexBuffers = MoveTemp(VertexBuffers), InFeatureLevel]
772 Записывает в MeshObjectWeightBuffer_RenderThread значение GetSkinWeightVertexBufferInfo(VertexBuffers.SkinWeightVertexBuffer)
774 Вызывает VertexFactories.Empty(LODData.RenderSections.Num())
776 Объявляет — const FGPUSkinPassthroughVertexFactory::EVertexAttributeFlags VertexAttributeMask = FGPUSkinPassthroughVertexFactory::EVertexAttributeFlags::Position | FGPUSkinPassthroughVertexFactory::EVertexAttributeFlags::Tangent;
777 Объявляет — const bool bUsedForPassthroughVertexFactory = true;
778 Объявляет — const bool bUnifiedBoneBuffer = UnifiedBoneBuffer.IsValid();
780 Объявляет — uint32 BoneOffset = 0;
782 Перебор — for (const FSkelMeshRenderSection& Section : LODData.RenderSections)
784   Объявляет — const uint32 NumBones = Section.BoneMap.Num();
786   Вызывает FSkeletalMeshObjectGPUSkin::CreateVertexFactory( RHICmdList, VertexFactories, &PassthroughVertexFactory, VertexBuffers, InFeatureLevel, VertexAttributeMask, NumBones, BoneOffset, Section.BaseVertexIndex, bUsedForPassthroughVertexFactory, bUnifiedBoneBuffer)
799   Обновляет BoneOffset операцией += с bUnifiedBoneBuffer ? 0 : Section.BoneMap.Num()
```

<a id="sym-1351829"></a>

## FSkeletalMeshObjectNanite::FSkeletalMeshObjectLOD::ReleaseResources

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 807 · function

```
void FSkeletalMeshObjectNanite::FSkeletalMeshObjectLOD::ReleaseResources()
```

Границы Ctags · строки 807–825

```
809 Записывает в bInitialized значение false
811 Перебор — for (auto& VertexFactory : VertexFactories)
813   Если (VertexFactory)
815     Вызывает VertexFactory->ReleaseResource()
819 Если (PassthroughVertexFactory)
821   Вызывает PassthroughVertexFactory->ReleaseResource()
824 Вызывает UnifiedBoneBuffer.Reset()
```

<a id="sym-1351830"></a>

## FSkeletalMeshObjectNanite::UpdateRayTracingGeometry

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 828 · function

```
void FSkeletalMeshObjectNanite::UpdateRayTracingGeometry(FRHICommandListBase & RHICmdList,FSkeletalMeshLODRenderData & LODModel,uint32 LODIndex,TArray<FBufferRHIRef> & VertexBuffers)
```

AST · строки 828–834

```
831 Объявляет — const bool bAnySegmentUsesWorldPositionOffset = false;
833 Вызывает FSkeletalMeshObjectGPUSkin::UpdateRayTracingGeometry_Internal(LODModel, LODIndex, VertexBuffers, RayTracingGeometry, bAnySegmentUsesWorldPositionOffset, this)
```

<a id="sym-1351831"></a>

## FSkeletalMeshObjectNanite::GetSkinWeightVertexBuffer_RenderThread

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 837 · function

```
FSkinWeightVertexBufferInfo FSkeletalMeshObjectNanite::GetSkinWeightVertexBuffer_RenderThread(int32 LODIndex) const
```

AST · строки 837–841

```
839 Вызывает check(LODs.IsValidIndex(LODIndex))
840 Возвращает LODs[LODIndex].MeshObjectWeightBuffer_RenderThread
```

<a id="sym-1351832"></a>

## FSkeletalMeshObjectNanite::FSkeletalMeshObjectLOD::GetResourceSizeEx

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 843 · function

```
void FSkeletalMeshObjectNanite::FSkeletalMeshObjectLOD::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

Границы Ctags · строки 843–845

```
844 Пустое тело функции.
```

<a id="sym-1351833"></a>

## FSkeletalMeshObjectNanite::FSkeletalMeshObjectLOD::UpdateSkinWeights

Source/Runtime/Engine/Private/SkeletalRenderNanite.cpp, строка 847 · function

```
void FSkeletalMeshObjectNanite::FSkeletalMeshObjectLOD::UpdateSkinWeights(const FSkelMeshComponentLODInfo * InLODInfo)
```

Границы Ctags · строки 847–854

```
849 Вызывает check(RenderData)
850 Вызывает check(RenderData->LODRenderData.IsValidIndex(LODIndex))
852 Объявляет — FSkeletalMeshLODRenderData& LODData = RenderData->LODRenderData[LODIndex];
853 Записывает в MeshObjectWeightBuffer значение FSkeletalMeshObject::GetSkinWeightVertexBuffer(LODData, InLODInfo)
```

<a id="sym-1351834"></a>

## FDynamicSkelMeshObjectDataNanite::Reset

Source/Runtime/Engine/Private/SkeletalRenderNanite.h, строка 33 · prototype

```
int32 FDynamicSkelMeshObjectDataNanite::Reset()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351783)

<a id="sym-1351835"></a>

## FDynamicSkelMeshObjectDataNanite::Init

Source/Runtime/Engine/Private/SkeletalRenderNanite.h, строка 36 · prototype

```
void FDynamicSkelMeshObjectDataNanite::Init(USkinnedMeshComponent * InComponent,FSkeletalMeshRenderData * InRenderData,int32 InLODIndex,EPreviousBoneTransformUpdateMode InPreviousBoneTransformUpdateMode,FSkeletalMeshObjectNanite * InMeshObject)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351784)

<a id="sym-1351836"></a>

## FDynamicSkelMeshObjectDataNanite::Init

Source/Runtime/Engine/Private/SkeletalRenderNanite.h, строка 43 · prototype

```
void FDynamicSkelMeshObjectDataNanite::Init(const FSkinnedMeshSceneProxyDynamicData & InDynamicData,const USkinnedAsset * InSkinnedAsset,FSkeletalMeshRenderData * InRenderData,int32 InLODIndex,EPreviousBoneTransformUpdateMode InPreviousBoneTransformUpdateMode,FSkeletalMeshObjectNanite * InMeshObject)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351785)

<a id="sym-1351837"></a>

## FDynamicSkelMeshObjectDataNanite::GetReferenceToLocal

Source/Runtime/Engine/Private/SkeletalRenderNanite.h, строка 56 · function

```
TConstArrayView<FMatrix44f> FDynamicSkelMeshObjectDataNanite::GetReferenceToLocal() const
```

AST · строки 56–59

```
58 Возвращает RayTracingLODIndex != LODIndex ? ReferenceToLocalForRayTracing : ReferenceToLocal
```

<a id="sym-1351838"></a>

## FDynamicSkelMeshObjectDataNanite::IsRequiredUpdate

Source/Runtime/Engine/Private/SkeletalRenderNanite.h, строка 61 · function

```
bool FDynamicSkelMeshObjectDataNanite::IsRequiredUpdate() const
```

Результат определяет оператор != для левого операнда PreviousBoneTransformUpdateMode и правого операнда EPreviousBoneTransformUpdateMode::None.

AST · строки 61–64

```
63 Возвращает PreviousBoneTransformUpdateMode != EPreviousBoneTransformUpdateMode::None
```

<a id="sym-1351839"></a>

## FDynamicSkelMeshObjectDataNanite::GetResourceSizeEx

Source/Runtime/Engine/Private/SkeletalRenderNanite.h, строка 83 · prototype

```
void FDynamicSkelMeshObjectDataNanite::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351786)

Комментарий исходника

```
Returns the size of memory allocated by render data
```

<a id="sym-1351840"></a>

## FSkeletalMeshObjectNanite::FSkeletalMeshObjectNanite

Source/Runtime/Engine/Private/SkeletalRenderNanite.h, строка 89 · prototype

```
FSkeletalMeshObjectNanite::FSkeletalMeshObjectNanite(USkinnedMeshComponent * InComponent,FSkeletalMeshRenderData * InRenderData,ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351802)

<a id="sym-1351841"></a>

## FSkeletalMeshObjectNanite::FSkeletalMeshObjectNanite

Source/Runtime/Engine/Private/SkeletalRenderNanite.h, строка 90 · prototype

```
FSkeletalMeshObjectNanite::FSkeletalMeshObjectNanite(const FSkinnedMeshSceneProxyDesc & InMeshComponent,FSkeletalMeshRenderData * InSkelMeshRenderData,ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351803)

<a id="sym-1351842"></a>

## FSkeletalMeshObjectNanite::~FSkeletalMeshObjectNanite

Source/Runtime/Engine/Private/SkeletalRenderNanite.h, строка 91 · prototype

```
FSkeletalMeshObjectNanite::~FSkeletalMeshObjectNanite()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351805)

<a id="sym-1351843"></a>

## FSkeletalMeshObjectNanite::InitResources

Source/Runtime/Engine/Private/SkeletalRenderNanite.h, строка 93 · prototype

```
void FSkeletalMeshObjectNanite::InitResources(const FSkinnedMeshSceneProxyDesc & InMeshDesc)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351806)

<a id="sym-1351844"></a>

## FSkeletalMeshObjectNanite::ReleaseResources

Source/Runtime/Engine/Private/SkeletalRenderNanite.h, строка 94 · prototype

```
void FSkeletalMeshObjectNanite::ReleaseResources()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351807)

<a id="sym-1351845"></a>

## FSkeletalMeshObjectNanite::Update

Source/Runtime/Engine/Private/SkeletalRenderNanite.h, строка 96 · prototype

```
void FSkeletalMeshObjectNanite::Update(int32 LODIndex,USkinnedMeshComponent * InComponent,const FMorphTargetWeightMap & InActiveMorphTargets,const TArray<float> & MorphTargetWeights,EPreviousBoneTransformUpdateMode PreviousBoneTransformUpdateMode,const FExternalMorphWeightData & InExternalMorphWeightData)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351809)

<a id="sym-1351846"></a>

## FSkeletalMeshObjectNanite::Update

Source/Runtime/Engine/Private/SkeletalRenderNanite.h, строка 104 · prototype

```
void FSkeletalMeshObjectNanite::Update(int32 LODIndex,const FSkinnedMeshSceneProxyDynamicData & InSkeletalMeshDynamicData,const FPrimitiveSceneProxy * InSceneProxy,const USkinnedAsset * InSkinnedAsset,const FMorphTargetWeightMap & InActiveMorphTargets,const TArray<float> & InMorphTargetWeights,EPreviousBoneTransformUpdateMode PreviousBoneTransformUpdateMode,const FExternalMorphWeightData & InExternalMorphWeightData)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351810)

<a id="sym-1351847"></a>

## FSkeletalMeshObjectNanite::CreateSceneExtensionProxy

Source/Runtime/Engine/Private/SkeletalRenderNanite.h, строка 106 · prototype

```
FSkinningSceneExtensionProxy * FSkeletalMeshObjectNanite::CreateSceneExtensionProxy(const USkinnedAsset * InSkinnedAsset,bool bAllowScaling) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351826)

<a id="sym-1351848"></a>

## FSkeletalMeshObjectNanite::GetSkinVertexFactory

Source/Runtime/Engine/Private/SkeletalRenderNanite.h, строка 108 · prototype

```
const FVertexFactory * FSkeletalMeshObjectNanite::GetSkinVertexFactory(const FSceneView * View,int32 LODIndex,int32 ChunkIdx,ESkinVertexFactoryMode VFMode=ESkinVertexFactoryMode::Default) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351813)

<a id="sym-1351849"></a>

## FSkeletalMeshObjectNanite::GetStaticSkinVertexFactory

Source/Runtime/Engine/Private/SkeletalRenderNanite.h, строка 109 · prototype

```
const FVertexFactory * FSkeletalMeshObjectNanite::GetStaticSkinVertexFactory(int32 LODIndex,int32 ChunkIdx,ESkinVertexFactoryMode VFMode=ESkinVertexFactoryMode::Default) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351814)

<a id="sym-1351850"></a>

## FSkeletalMeshObjectNanite::GetComponentSpaceTransforms

Source/Runtime/Engine/Private/SkeletalRenderNanite.h, строка 110 · prototype

```
TArray<FTransform> * FSkeletalMeshObjectNanite::GetComponentSpaceTransforms() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351815)

<a id="sym-1351851"></a>

## FSkeletalMeshObjectNanite::GetReferenceToLocalMatrices

Source/Runtime/Engine/Private/SkeletalRenderNanite.h, строка 111 · prototype

```
TConstArrayView<FMatrix44f> FSkeletalMeshObjectNanite::GetReferenceToLocalMatrices() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351816)

<a id="sym-1351852"></a>

## FSkeletalMeshObjectNanite::GetPrevReferenceToLocalMatrices

Source/Runtime/Engine/Private/SkeletalRenderNanite.h, строка 112 · prototype

```
TConstArrayView<FMatrix44f> FSkeletalMeshObjectNanite::GetPrevReferenceToLocalMatrices() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351817)

<a id="sym-1351853"></a>

## FSkeletalMeshObjectNanite::GetBoneTransforms

Source/Runtime/Engine/Private/SkeletalRenderNanite.h, строка 113 · prototype

```
FBoneTransforms FSkeletalMeshObjectNanite::GetBoneTransforms() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351818)

<a id="sym-1351854"></a>

## FSkeletalMeshObjectNanite::GetSectionBoneBuffer

Source/Runtime/Engine/Private/SkeletalRenderNanite.h, строка 114 · prototype

```
FBoneBufferSRV FSkeletalMeshObjectNanite::GetSectionBoneBuffer(int32 InLODIndex,int32 InSectionIndex,bool bPreviousFrame) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351819)

<a id="sym-1351855"></a>

## FSkeletalMeshObjectNanite::GetLOD

Source/Runtime/Engine/Private/SkeletalRenderNanite.h, строка 116 · prototype

```
int32 FSkeletalMeshObjectNanite::GetLOD() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351820)

<a id="sym-1351856"></a>

## FSkeletalMeshObjectNanite::HaveValidDynamicData

Source/Runtime/Engine/Private/SkeletalRenderNanite.h, строка 118 · prototype

```
bool FSkeletalMeshObjectNanite::HaveValidDynamicData() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351821)

<a id="sym-1351857"></a>

## FSkeletalMeshObjectNanite::GetResourceSizeEx

Source/Runtime/Engine/Private/SkeletalRenderNanite.h, строка 120 · prototype

```
void FSkeletalMeshObjectNanite::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351822)

<a id="sym-1351858"></a>

## FSkeletalMeshObjectNanite::UpdateSkinWeightBuffer

Source/Runtime/Engine/Private/SkeletalRenderNanite.h, строка 122 · prototype

```
void FSkeletalMeshObjectNanite::UpdateSkinWeightBuffer(USkinnedMeshComponent * InMeshComponent)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351823)

<a id="sym-1351859"></a>

## FSkeletalMeshObjectNanite::UpdateSkinWeightBuffer

Source/Runtime/Engine/Private/SkeletalRenderNanite.h, строка 123 · prototype

```
void FSkeletalMeshObjectNanite::UpdateSkinWeightBuffer(const TArrayView<const FSkelMeshComponentLODInfo> InLODInfo)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351824)

<a id="sym-1351860"></a>

## FSkeletalMeshObjectNanite::IsNaniteMesh

Source/Runtime/Engine/Private/SkeletalRenderNanite.h, строка 125 · function

```
bool FSkeletalMeshObjectNanite::IsNaniteMesh() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 125–125

```
125 Возвращает true
```

<a id="sym-1351861"></a>

## FSkeletalMeshObjectNanite::GetNaniteMaterials

Source/Runtime/Engine/Private/SkeletalRenderNanite.h, строка 126 · function

```
const Nanite::FMaterialAudit * FSkeletalMeshObjectNanite::GetNaniteMaterials() const
```

Применяет унарный оператор & к NaniteMaterials и возвращает результат.

AST · строки 126–126

```
126 Возвращает &NaniteMaterials
```

<a id="sym-1351862"></a>

## FSkeletalMeshObjectNanite::GetSkinWeightVertexBuffer_RenderThread

Source/Runtime/Engine/Private/SkeletalRenderNanite.h, строка 128 · prototype

```
FSkinWeightVertexBufferInfo FSkeletalMeshObjectNanite::GetSkinWeightVertexBuffer_RenderThread(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351831)

<a id="sym-1351863"></a>

## FSkeletalMeshObjectNanite::UpdateRayTracingGeometry

Source/Runtime/Engine/Private/SkeletalRenderNanite.h, строка 133 · prototype

```
void FSkeletalMeshObjectNanite::UpdateRayTracingGeometry(FRHICommandListBase & RHICmdList,FSkeletalMeshLODRenderData & LODModel,uint32 LODIndex,TArray<FBufferRHIRef> & VertexBuffers)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351830)

<a id="sym-1351864"></a>

## FSkeletalMeshObjectNanite::GetRayTracingGeometry

Source/Runtime/Engine/Private/SkeletalRenderNanite.h, строка 136 · function

```
FRayTracingGeometry * FSkeletalMeshObjectNanite::GetRayTracingGeometry()
```

AST · строки 136–136

```
136 Возвращает RayTracingGeometry.HasValidInitializer() && RayTracingGeometry.IsInitialized() ? & RayTracingGeometry : nullptr
```

<a id="sym-1351865"></a>

## FSkeletalMeshObjectNanite::GetRayTracingGeometry

Source/Runtime/Engine/Private/SkeletalRenderNanite.h, строка 137 · function

```
const FRayTracingGeometry * FSkeletalMeshObjectNanite::GetRayTracingGeometry() const
```

AST · строки 137–137

```
137 Возвращает RayTracingGeometry.HasValidInitializer() && RayTracingGeometry.IsInitialized() ? & RayTracingGeometry : nullptr
```

<a id="sym-1351866"></a>

## FSkeletalMeshObjectNanite::GetRayTracingLOD

Source/Runtime/Engine/Private/SkeletalRenderNanite.h, строка 139 · function

```
int32 FSkeletalMeshObjectNanite::GetRayTracingLOD() const
```

AST · строки 139–149

```
141 Если (DynamicData)
143   Возвращает DynamicData->RayTracingLODIndex
145 Иначе
147   Возвращает 0
```

<a id="sym-1351867"></a>

## FSkeletalMeshObjectNanite::HasValidMaterials

Source/Runtime/Engine/Private/SkeletalRenderNanite.h, строка 152 · function

```
bool FSkeletalMeshObjectNanite::HasValidMaterials() const
```

AST · строки 152–155

```
154 Возвращает bHasValidMaterials
```

<a id="sym-1351868"></a>

## FSkeletalMeshObjectNanite::ProcessUpdatedDynamicData

Source/Runtime/Engine/Private/SkeletalRenderNanite.h, строка 161 · prototype

```
void FSkeletalMeshObjectNanite::ProcessUpdatedDynamicData(FRHICommandList & RHICmdList,FGPUSkinCache * GPUSkinCache)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351811)

<a id="sym-1351869"></a>

## FSkeletalMeshObjectNanite::UpdateBoneData

Source/Runtime/Engine/Private/SkeletalRenderNanite.h, строка 162 · prototype

```
void FSkeletalMeshObjectNanite::UpdateBoneData(FRHICommandList & RHICmdList)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351812)

<a id="sym-1351870"></a>

## FSkeletalMeshObjectNanite::FSkeletalMeshObjectLOD::FSkeletalMeshObjectLOD

Source/Runtime/Engine/Private/SkeletalRenderNanite.h, строка 178 · function

```
FSkeletalMeshObjectNanite::FSkeletalMeshObjectLOD::FSkeletalMeshObjectLOD(ERHIFeatureLevel::Type InFeatureLevel,FSkeletalMeshRenderData * InRenderData,int32 InLOD)
```

AST · строки 178–183

```
179 Инициализирует — : RenderData(InRenderData) , LODIndex(InLOD) , bInitialized(false)
182 Пустое тело функции.
```

<a id="sym-1351871"></a>

## FSkeletalMeshObjectNanite::FSkeletalMeshObjectLOD::InitResources

Source/Runtime/Engine/Private/SkeletalRenderNanite.h, строка 185 · prototype

```
void FSkeletalMeshObjectNanite::FSkeletalMeshObjectLOD::InitResources(const FSkelMeshComponentLODInfo * LODInfo,ERHIFeatureLevel::Type FeatureLevel)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351827)

<a id="sym-1351872"></a>

## FSkeletalMeshObjectNanite::FSkeletalMeshObjectLOD::ReleaseResources

Source/Runtime/Engine/Private/SkeletalRenderNanite.h, строка 186 · prototype

```
void FSkeletalMeshObjectNanite::FSkeletalMeshObjectLOD::ReleaseResources()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351829)

<a id="sym-1351873"></a>

## FSkeletalMeshObjectNanite::FSkeletalMeshObjectLOD::GetResourceSizeEx

Source/Runtime/Engine/Private/SkeletalRenderNanite.h, строка 187 · prototype

```
void FSkeletalMeshObjectNanite::FSkeletalMeshObjectLOD::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351832)

<a id="sym-1351874"></a>

## FSkeletalMeshObjectNanite::FSkeletalMeshObjectLOD::UpdateSkinWeights

Source/Runtime/Engine/Private/SkeletalRenderNanite.h, строка 188 · prototype

```
void FSkeletalMeshObjectNanite::FSkeletalMeshObjectLOD::UpdateSkinWeights(const FSkelMeshComponentLODInfo * LODInfo)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351833)

<a id="sym-1351875"></a>

## FSkeletalMeshObjectStatic::FSkeletalMeshObjectStatic

Source/Runtime/Engine/Private/SkeletalRenderStatic.cpp, строка 17 · function

```
FSkeletalMeshObjectStatic::FSkeletalMeshObjectStatic(const USkinnedMeshComponent * InMeshComponent,FSkeletalMeshRenderData * InSkelMeshRenderData,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 17–18

```
18 Инициализирует — : FSkeletalMeshObjectStatic(FSkinnedMeshSceneProxyDesc(InMeshComponent), InSkelMeshRenderData, InFeatureLevel)
18 Пустое тело функции.
```

<a id="sym-1351876"></a>

## FSkeletalMeshObjectStatic::FSkeletalMeshObjectStatic

Source/Runtime/Engine/Private/SkeletalRenderStatic.cpp, строка 20 · function

```
FSkeletalMeshObjectStatic::FSkeletalMeshObjectStatic(const FSkinnedMeshSceneProxyDesc & InMeshDesc,FSkeletalMeshRenderData * InSkelMeshRenderData,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 20–31

```
21 Инициализирует — : FSkeletalMeshObject(InMeshDesc, InSkelMeshRenderData, InFeatureLevel)
24 Цикл — for (int32 LODIndex = 0; LODIndex < InSkelMeshRenderData->LODRenderData.Num(); LODIndex++)
26   Операция — new(LODs) FSkeletalMeshObjectLOD(InFeatureLevel, InSkelMeshRenderData, LODIndex)
29 Вызывает InitResources(InMeshDesc)
30 Записывает в bSupportsStaticRelevance значение true
```

<a id="sym-1351877"></a>

## FSkeletalMeshObjectStatic::~FSkeletalMeshObjectStatic

Source/Runtime/Engine/Private/SkeletalRenderStatic.cpp, строка 33 · function

```
FSkeletalMeshObjectStatic::~FSkeletalMeshObjectStatic()
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-1351878"></a>

## FSkeletalMeshObjectStatic::InitResources

Source/Runtime/Engine/Private/SkeletalRenderStatic.cpp, строка 37 · function

```
void FSkeletalMeshObjectStatic::InitResources(const FSkinnedMeshSceneProxyDesc & InMeshDesc)
```

AST · строки 37–53

```
39 Цикл — for( int32 LODIndex=0;LODIndex < LODs.Num();LODIndex++ )
41   Объявляет — FSkeletalMeshObjectLOD& SkelLOD = LODs[LODIndex];
43   Вызывает check(SkelLOD.SkelMeshRenderData)
44   Вызывает check(SkelLOD.SkelMeshRenderData->LODRenderData.IsValidIndex(LODIndex))
47   Если (SkelLOD.SkelMeshRenderData->LODRenderData[LODIndex].GetNumVertices() > 0)
49     Объявляет — const FSkelMeshComponentLODInfo* CompLODInfo = InMeshDesc.LODInfo.IsValidIndex(LODIndex) ? &InMeshDesc.LODInfo[LODIndex] : nullptr;
50     Вызывает SkelLOD.InitResources(CompLODInfo)
```

<a id="sym-1351879"></a>

## FSkeletalMeshObjectStatic::ReleaseResources

Source/Runtime/Engine/Private/SkeletalRenderStatic.cpp, строка 55 · function

```
void FSkeletalMeshObjectStatic::ReleaseResources()
```

AST · строки 55–70

```
57 Цикл — for( int32 LODIndex=0;LODIndex < LODs.Num();LODIndex++ )
59   Объявляет — FSkeletalMeshObjectLOD& SkelLOD = LODs[LODIndex];
61   Вызывает check(SkelLOD.SkelMeshRenderData)
62   Вызывает check(SkelLOD.SkelMeshRenderData->LODRenderData.IsValidIndex(LODIndex))
65   Если (SkelLOD.SkelMeshRenderData->LODRenderData[LODIndex].GetNumVertices() > 0)
67     Вызывает SkelLOD.ReleaseResources()
```

<a id="sym-1351880"></a>

## FSkeletalMeshObjectStatic::GetSkinVertexFactory

Source/Runtime/Engine/Private/SkeletalRenderStatic.cpp, строка 72 · function

```
const FVertexFactory * FSkeletalMeshObjectStatic::GetSkinVertexFactory(const FSceneView * View,int32 LODIndex,int32 ChunkIdx,ESkinVertexFactoryMode VFMode) const
```

AST · строки 72–75

```
74 Возвращает &LODs[LODIndex].VertexFactory
```

<a id="sym-1351881"></a>

## FSkeletalMeshObjectStatic::GetStaticSkinVertexFactory

Source/Runtime/Engine/Private/SkeletalRenderStatic.cpp, строка 77 · function

```
const FVertexFactory * FSkeletalMeshObjectStatic::GetStaticSkinVertexFactory(int32 LODIndex,int32 ChunkIdx,ESkinVertexFactoryMode VFMode) const
```

AST · строки 77–80

```
79 Возвращает &LODs[LODIndex].VertexFactory
```

<a id="sym-1351882"></a>

## FSkeletalMeshObjectStatic::GetComponentSpaceTransforms

Source/Runtime/Engine/Private/SkeletalRenderStatic.cpp, строка 82 · function

```
TArray<FTransform> * FSkeletalMeshObjectStatic::GetComponentSpaceTransforms() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 82–85

```
84 Возвращает nullptr
```

<a id="sym-1351883"></a>

## FSkeletalMeshObjectStatic::GetReferenceToLocalMatrices

Source/Runtime/Engine/Private/SkeletalRenderStatic.cpp, строка 87 · function

```
TConstArrayView<FMatrix44f> FSkeletalMeshObjectStatic::GetReferenceToLocalMatrices() const
```

AST · строки 87–90

```
89 Возвращает {}
```

<a id="sym-1351884"></a>

## FSkeletalMeshObjectStatic::GetLOD

Source/Runtime/Engine/Private/SkeletalRenderStatic.cpp, строка 92 · function

```
int32 FSkeletalMeshObjectStatic::GetLOD() const
```

AST · строки 92–96

```
95 Возвращает FMath::Max3<int32>(WorkingMinDesiredLODLevel, MinLODLevel, SkeletalMeshRenderData->CurrentFirstLODIdx)
```

<a id="sym-1351885"></a>

## FSkeletalMeshObjectStatic::FSkeletalMeshObjectLOD::InitResources

Source/Runtime/Engine/Private/SkeletalRenderStatic.cpp, строка 98 · function

```
void FSkeletalMeshObjectStatic::FSkeletalMeshObjectLOD::InitResources(const FSkelMeshComponentLODInfo * CompLODInfo)
```

Границы Ctags · строки 98–150

```
100 Вызывает check(SkelMeshRenderData)
101 Вызывает check(SkelMeshRenderData->LODRenderData.IsValidIndex(LODIndex))
103 Объявляет — FSkeletalMeshLODRenderData& LODData = SkelMeshRenderData->LODRenderData[LODIndex];
105 Объявляет — FPositionVertexBuffer* PositionVertexBufferPtr = &LODData.StaticVertexBuffers.PositionVertexBuffer;
106 Объявляет — FStaticMeshVertexBuffer* StaticMeshVertexBufferPtr = &LODData.StaticVertexBuffers.StaticMeshVertexBuffer;
109 Если (CompLODInfo && CompLODInfo->OverrideVertexColors && CompLODInfo->OverrideVertexColors->GetNumVertices() == PositionVertexBufferPtr->GetNumVertices())
113   Записывает в ColorVertexBuffer значение CompLODInfo->OverrideVertexColors
115 Иначе
117   Записывает в ColorVertexBuffer значение &LODData.StaticVertexBuffers.ColorVertexBuffer
120 Объявляет — FLocalVertexFactory* VertexFactoryPtr = &VertexFactory;
121 Объявляет — FColorVertexBuffer* ColorVertexBufferPtr = ColorVertexBuffer;
123 Вызывает ENQUEUE_RENDER_COMMAND(InitSkeletalMeshStaticSkinVertexFactory)(UE::RenderCommandPipe::SkeletalMesh, [VertexFactoryPtr, PositionVertexBufferPtr, StaticMeshVertexBufferPtr, ColorVertexBufferPtr](FRHICommandList& RHICmdList) { FLocalVertexFactory::FDataType Data; PositionVertexBufferPtr->InitResource(RHICmdList); StaticMeshVertexBufferPtr->InitResource(RHICmdList); ColorVertexBufferPtr->InitResource(RHICmdList); PositionVertexBufferPtr->BindPositionVertexBuffer(VertexFactoryPtr, Data); StaticMeshVertexBufferPtr->BindTangentVertexBuffer(VertexFactoryPtr, Data); StaticMeshVertexBufferPtr->BindPackedTexCoordVertexBuffer(VertexFactoryPtr, Data); StaticMeshVertexBufferPtr->BindLightMapVertexBuffer(VertexFactoryPtr, Data, 0); ColorVertexBufferPtr->BindColorVertexBuffer(VertexFactoryPtr, Data); VertexFactoryPtr->SetData(RHICmdList, Data); VertexFactoryPtr->InitResource(RHICmdList); })
141 Ветка препроцессора — #if RHI_RAYTRACING
142   Если (IsRayTracingEnabled() && SkelMeshRenderData->bSupportRayTracing)
144     Вызывает SkelMeshRenderData->InitStaticRayTracingGeometry(LODIndex)
145     Записывает в bStaticRayTracingGeometryInitialized значение true
149 Записывает в bResourcesInitialized значение true
```

<a id="sym-1351886"></a>

## FSkeletalMeshObjectStatic::FSkeletalMeshObjectLOD::InitResources::__anon829f13750102

Source/Runtime/Engine/Private/SkeletalRenderStatic.cpp, строка 125 · function

```
FSkeletalMeshObjectStatic::FSkeletalMeshObjectLOD::InitResources::__anon829f13750102(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 125–139

```
124 Захват лямбды — [VertexFactoryPtr, PositionVertexBufferPtr, StaticMeshVertexBufferPtr, ColorVertexBufferPtr]
126 Объявляет — FLocalVertexFactory::FDataType Data;
127 Вызывает PositionVertexBufferPtr->InitResource(RHICmdList)
128 Вызывает StaticMeshVertexBufferPtr->InitResource(RHICmdList)
129 Вызывает ColorVertexBufferPtr->InitResource(RHICmdList)
131 Вызывает PositionVertexBufferPtr->BindPositionVertexBuffer(VertexFactoryPtr, Data)
132 Вызывает StaticMeshVertexBufferPtr->BindTangentVertexBuffer(VertexFactoryPtr, Data)
133 Вызывает StaticMeshVertexBufferPtr->BindPackedTexCoordVertexBuffer(VertexFactoryPtr, Data)
134 Вызывает StaticMeshVertexBufferPtr->BindLightMapVertexBuffer(VertexFactoryPtr, Data, 0)
135 Вызывает ColorVertexBufferPtr->BindColorVertexBuffer(VertexFactoryPtr, Data)
137 Вызывает VertexFactoryPtr->SetData(RHICmdList, Data)
138 Вызывает VertexFactoryPtr->InitResource(RHICmdList)
```

<a id="sym-1351887"></a>

## FSkeletalMeshObjectStatic::FSkeletalMeshObjectLOD::ReleaseResources

Source/Runtime/Engine/Private/SkeletalRenderStatic.cpp, строка 155 · function

```
void FSkeletalMeshObjectStatic::FSkeletalMeshObjectLOD::ReleaseResources()
```

Границы Ctags · строки 155–168

```
157 Ветка препроцессора — #if RHI_RAYTRACING
158   Если (bStaticRayTracingGeometryInitialized)
160     Вызывает SkelMeshRenderData->ReleaseStaticRayTracingGeometry(LODIndex)
161     Записывает в bStaticRayTracingGeometryInitialized значение false
165 Вызывает BeginReleaseResource(&VertexFactory, &UE::RenderCommandPipe::SkeletalMesh)
167 Записывает в bResourcesInitialized значение false
```

<a id="sym-1351888"></a>

## FSkeletalMeshObjectStatic::FSkeletalMeshObjectStatic

Source/Runtime/Engine/Private/SkeletalRenderStatic.h, строка 26 · prototype

```
FSkeletalMeshObjectStatic::FSkeletalMeshObjectStatic(const USkinnedMeshComponent * InMeshComponent,FSkeletalMeshRenderData * InSkelMeshRenderData,ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351875)

Комментарий исходника

```
@param	InSkeletalMeshComponent - skeletal mesh primitive we want to render
```

<a id="sym-1351889"></a>

## FSkeletalMeshObjectStatic::FSkeletalMeshObjectStatic

Source/Runtime/Engine/Private/SkeletalRenderStatic.h, строка 27 · prototype

```
FSkeletalMeshObjectStatic::FSkeletalMeshObjectStatic(const FSkinnedMeshSceneProxyDesc & InMeshDesc,FSkeletalMeshRenderData * InSkelMeshRenderData,ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351876)

<a id="sym-1351890"></a>

## FSkeletalMeshObjectStatic::~FSkeletalMeshObjectStatic

Source/Runtime/Engine/Private/SkeletalRenderStatic.h, строка 28 · prototype

```
FSkeletalMeshObjectStatic::~FSkeletalMeshObjectStatic()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351877)

<a id="sym-1351891"></a>

## FSkeletalMeshObjectStatic::InitResources

Source/Runtime/Engine/Private/SkeletalRenderStatic.h, строка 31 · prototype

```
void FSkeletalMeshObjectStatic::InitResources(const FSkinnedMeshSceneProxyDesc & InMeshDesc)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351878)

Комментарий исходника

```
~ Begin FSkeletalMeshObject Interface
```

<a id="sym-1351892"></a>

## FSkeletalMeshObjectStatic::ReleaseResources

Source/Runtime/Engine/Private/SkeletalRenderStatic.h, строка 32 · prototype

```
void FSkeletalMeshObjectStatic::ReleaseResources()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351879)

<a id="sym-1351893"></a>

## FSkeletalMeshObjectStatic::Update

Source/Runtime/Engine/Private/SkeletalRenderStatic.h, строка 33 · function

```
void FSkeletalMeshObjectStatic::Update(int32 LODIndex,const FSkinnedMeshSceneProxyDynamicData & InSkeletalMeshDynamicData,const FPrimitiveSceneProxy * InSceneProxy,const USkinnedAsset * InSkinnedAsset,const FMorphTargetWeightMap & InActiveMorphTargets,const TArray<float> & MorphTargetWeights,EPreviousBoneTransformUpdateMode PreviousBoneTransformUpdateMode,const FExternalMorphWeightData & InExternalMorphWeightData)
```

Границы Ctags · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1351894"></a>

## FSkeletalMeshObjectStatic::EnableOverlayRendering

Source/Runtime/Engine/Private/SkeletalRenderStatic.h, строка 35 · function

```
void FSkeletalMeshObjectStatic::EnableOverlayRendering(bool bEnabled,const TArray<int32> * InBonesOfInterest,const TArray<UMorphTarget * > * InMorphTargetOfInterest)
```

Границы Ctags · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1351895"></a>

## FSkeletalMeshObjectStatic::IsCPUSkinned

Source/Runtime/Engine/Private/SkeletalRenderStatic.h, строка 36 · function

```
bool FSkeletalMeshObjectStatic::IsCPUSkinned() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-1351896"></a>

## FSkeletalMeshObjectStatic::GetSkinVertexFactory

Source/Runtime/Engine/Private/SkeletalRenderStatic.h, строка 37 · prototype

```
const FVertexFactory * FSkeletalMeshObjectStatic::GetSkinVertexFactory(const FSceneView * View,int32 LODIndex,int32 ChunkIdx,ESkinVertexFactoryMode VFMode=ESkinVertexFactoryMode::Default) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351880)

<a id="sym-1351897"></a>

## FSkeletalMeshObjectStatic::GetStaticSkinVertexFactory

Source/Runtime/Engine/Private/SkeletalRenderStatic.h, строка 38 · prototype

```
const FVertexFactory * FSkeletalMeshObjectStatic::GetStaticSkinVertexFactory(int32 LODIndex,int32 ChunkIdx,ESkinVertexFactoryMode VFMode) const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351881)

<a id="sym-1351898"></a>

## FSkeletalMeshObjectStatic::GetComponentSpaceTransforms

Source/Runtime/Engine/Private/SkeletalRenderStatic.h, строка 39 · prototype

```
TArray<FTransform> * FSkeletalMeshObjectStatic::GetComponentSpaceTransforms() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351882)

<a id="sym-1351899"></a>

## FSkeletalMeshObjectStatic::GetReferenceToLocalMatrices

Source/Runtime/Engine/Private/SkeletalRenderStatic.h, строка 40 · prototype

```
TConstArrayView<FMatrix44f> FSkeletalMeshObjectStatic::GetReferenceToLocalMatrices() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351883)

<a id="sym-1351900"></a>

## FSkeletalMeshObjectStatic::GetLOD

Source/Runtime/Engine/Private/SkeletalRenderStatic.h, строка 41 · prototype

```
int32 FSkeletalMeshObjectStatic::GetLOD() const
```

[Разбор связанной реализации](symbols-1352.md#sym-1351884)

<a id="sym-1351901"></a>

## FSkeletalMeshObjectStatic::DrawVertexElements

Source/Runtime/Engine/Private/SkeletalRenderStatic.h, строка 43 · function

```
void FSkeletalMeshObjectStatic::DrawVertexElements(FPrimitiveDrawInterface * PDI,const FMatrix & ToWorldSpace,bool bDrawNormals,bool bDrawTangents,bool bDrawBinormals) const
```

Границы Ctags · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1351902"></a>

## FSkeletalMeshObjectStatic::HaveValidDynamicData

Source/Runtime/Engine/Private/SkeletalRenderStatic.h, строка 44 · function

```
bool FSkeletalMeshObjectStatic::HaveValidDynamicData() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 44–47

```
46 Возвращает false
```

<a id="sym-1351903"></a>

## FSkeletalMeshObjectStatic::GetResourceSizeEx

Source/Runtime/Engine/Private/SkeletalRenderStatic.h, строка 49 · function

```
void FSkeletalMeshObjectStatic::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 49–58

```
51 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(sizeof(*this))
52 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(LODs.GetAllocatedSize())
54 Цикл — for (int32 I=0; I<LODs.Num(); ++I)
56   Вызывает LODs[I].GetResourceSizeEx(CumulativeResourceSize)
```

<a id="sym-1351904"></a>

## FSkeletalMeshObjectStatic::UpdateSkinWeightBuffer

Source/Runtime/Engine/Private/SkeletalRenderStatic.h, строка 59 · function

```
void FSkeletalMeshObjectStatic::UpdateSkinWeightBuffer(const TArrayView<const FSkelMeshComponentLODInfo> InLODInfo)
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-1351905"></a>

## FSkeletalMeshObjectStatic::FSkeletalMeshObjectLOD::FSkeletalMeshObjectLOD

Source/Runtime/Engine/Private/SkeletalRenderStatic.h, строка 84 · function

```
FSkeletalMeshObjectStatic::FSkeletalMeshObjectLOD::FSkeletalMeshObjectLOD(ERHIFeatureLevel::Type InFeatureLevel,FSkeletalMeshRenderData * InSkelMeshRenderData,int32 InLOD)
```

AST · строки 84–92

```
85 Инициализирует — : SkelMeshRenderData(InSkelMeshRenderData) , LODIndex(InLOD) , VertexFactory(InFeatureLevel, "FSkeletalMeshObjectStatic::FSkeletalMeshObjectLOD") , ColorVertexBuffer(nullptr) , bStaticRayTracingGeometryInitialized(false) , bResourcesInitialized(false)
91 Пустое тело функции.
```

<a id="sym-1351906"></a>

## FSkeletalMeshObjectStatic::FSkeletalMeshObjectLOD::InitResources

Source/Runtime/Engine/Private/SkeletalRenderStatic.h, строка 97 · prototype

```
void FSkeletalMeshObjectStatic::FSkeletalMeshObjectLOD::InitResources(const FSkelMeshComponentLODInfo * CompLODInfo)
```

[Разбор связанной реализации](symbols-1352.md#sym-1351885)

Комментарий исходника

```
Init rendering resources for this LOD
```

<a id="sym-1351907"></a>

## FSkeletalMeshObjectStatic::FSkeletalMeshObjectLOD::ReleaseResources

Source/Runtime/Engine/Private/SkeletalRenderStatic.h, строка 101 · prototype

```
void FSkeletalMeshObjectStatic::FSkeletalMeshObjectLOD::ReleaseResources()
```

[Разбор связанной реализации](symbols-1352.md#sym-1351887)

Комментарий исходника

```
Release rendering resources for this LOD
```

<a id="sym-1351908"></a>

## FSkeletalMeshObjectStatic::FSkeletalMeshObjectLOD::GetResourceSizeEx

Source/Runtime/Engine/Private/SkeletalRenderStatic.h, строка 103 · function

```
void FSkeletalMeshObjectStatic::FSkeletalMeshObjectLOD::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 103–106

```
105 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(sizeof(*this))
```

<a id="sym-1351909"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/SkinnedAsset.cpp, строка 38 · prototype

```
DEFINE_LOG_CATEGORY(LogSkinnedAsset)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1351910"></a>

## AccumulateUVDensities

Source/Runtime/Engine/Private/SkinnedAsset.cpp, строка 47 · function

```
void AccumulateUVDensities(float * OutWeightedUVDensities,float * OutWeights,const FSkeletalMeshLODRenderData & LODData,const FSkelMeshRenderSection & Section)
```

AST · строки 47–96

```
49 Объявляет — const int32 NumTotalTriangles = LODData.GetTotalFaces();
50 Объявляет — const int32 NumCoordinateIndex = FMath::Min<int32>(LODData.GetNumTexCoords(), TEXSTREAM_MAX_NUM_UVCHANNELS);
52 Объявляет — FUVDensityAccumulator UVDensityAccs[TEXSTREAM_MAX_NUM_UVCHANNELS];
53 Цикл — for (int32 CoordinateIndex = 0; CoordinateIndex < NumCoordinateIndex; ++CoordinateIndex)
55   Вызывает UVDensityAccs[CoordinateIndex].Reserve(NumTotalTriangles)
58 Объявляет — TArray<uint32> Indices;
59 Вызывает LODData.MultiSizeIndexContainer.GetIndexBuffer(Indices)
60 Если (!Indices.Num())
60   Завершает вызов без значения
62 Объявляет — const uint32* SrcIndices = Indices.GetData() + Section.BaseIndex;
63 Объявляет — uint32 NumTriangles = Section.NumTriangles;
66 Цикл — for (uint32 TriangleIndex = 0; TriangleIndex < NumTriangles; TriangleIndex++)
69   Объявляет — uint32 Index0 = SrcIndices[TriangleIndex * 3];
70   Объявляет — uint32 Index1 = SrcIndices[TriangleIndex * 3 + 1];
71   Объявляет — uint32 Index2 = SrcIndices[TriangleIndex * 3 + 2];
73   Объявляет — const float Area = FUVDensityAccumulator::GetTriangleArea( LODData.StaticVertexBuffers.PositionVertexBuffer.VertexPosition(Index0), LODData.StaticVertexBuffers.PositionVertexBuffer.VertexPosition(Index1), LODData.StaticVertexBuffers.PositionVertexBuffer.VertexPosition(Index2));
78   Если (Area > UE_SMALL_NUMBER)
80     Цикл — for (int32 CoordinateIndex = 0; CoordinateIndex < NumCoordinateIndex; ++CoordinateIndex)
82       Объявляет — const float UVArea = FUVDensityAccumulator::GetUVChannelArea( LODData.StaticVertexBuffers.StaticMeshVertexBuffer.GetVertexUV(Index0, CoordinateIndex), LODData.StaticVertexBuffers.StaticMeshVertexBuffer.GetVertexUV(Index1, CoordinateIndex), LODData.StaticVertexBuffers.StaticMeshVertexBuffer.GetVertexUV(Index2, CoordinateIndex));
87       Вызывает UVDensityAccs[CoordinateIndex].PushTriangle(Area, UVArea)
92 Цикл — for (int32 CoordinateIndex = 0; CoordinateIndex < NumCoordinateIndex; ++CoordinateIndex)
94   Вызывает UVDensityAccs[CoordinateIndex].AccumulateDensity(OutWeightedUVDensities[CoordinateIndex], OutWeights[CoordinateIndex])
```

<a id="sym-1351911"></a>

## USkinnedAsset::USkinnedAsset

Source/Runtime/Engine/Private/SkinnedAsset.cpp, строка 99 · function

```
USkinnedAsset::USkinnedAsset(const FObjectInitializer & ObjectInitializer)
```

AST · строки 99–101

```
100 Инициализирует — : Super(ObjectInitializer)
101 Пустое тело функции.
```

<a id="sym-1351912"></a>

## USkinnedAsset::~USkinnedAsset

Source/Runtime/Engine/Private/SkinnedAsset.cpp, строка 103 · function

```
USkinnedAsset::~USkinnedAsset()
```

AST · строки 103–112

```
105 Ветка препроцессора — #if WITH_EDITOR
106   Если (AsyncTask)
109     Вызывает AsyncTask->EnsureCompletion()
```

<a id="sym-1351913"></a>

## USkinnedAsset::IsValidMaterialIndex

Source/Runtime/Engine/Private/SkinnedAsset.cpp, строка 114 · function

```
bool USkinnedAsset::IsValidMaterialIndex(int32 Index) const
```

AST · строки 114–117

```
116 Возвращает GetMaterials().IsValidIndex(Index)
```

<a id="sym-1351914"></a>

## USkinnedAsset::GetNumMaterials

Source/Runtime/Engine/Private/SkinnedAsset.cpp, строка 119 · function

```
int32 USkinnedAsset::GetNumMaterials() const
```

AST · строки 119–122

```
121 Возвращает GetMaterials().Num()
```

<a id="sym-1351915"></a>

## USkinnedAsset::PostLoad

Source/Runtime/Engine/Private/SkinnedAsset.cpp, строка 124 · function

```
void USkinnedAsset::PostLoad()
```

AST с фрагментами · строки 124–193

```
126 Вызывает Super::PostLoad()
128 Ветка препроцессора — #if WITH_EDITOR
129   Объявляет — FSkinnedAssetAsyncBuildScope AsyncBuildScope(this);
132 Объявляет — FSkinnedAssetPostLoadContext Context;
133 Вызывает BeginPostLoadInternal(Context)
135 Ветка препроцессора — #if WITH_EDITOR
136   Если (FSkinnedAssetCompilingManager::Get().IsAsyncCompilationAllowed(this))
138     Вызывает PrepareForAsyncCompilation()
140     Объявляет — FQueuedThreadPool* ThreadPool = FSkinnedAssetCompilingManager::Get().GetThreadPool();
141     Объявляет — EQueuedWorkPriority BasePriority = FSkinnedAssetCompilingManager::Get().GetBasePriority(this);
143     Записывает в AsyncTask значение MakeUnique<FSkinnedAssetAsyncBuildTask>(this, MoveTemp(Context))
144     Если (!HasAnyDependenciesCompiling())
146       Вызывает AsyncTask->StartBackgroundTask(ThreadPool, BasePriority, EQueuedWorkFlags::DoNotRunInsideBusyWait, GetRequiredMemoryForCompile(), TEXT("SkinnedAsset"))
149     Если (HasCompileDependencies())
151       Вызывает FSkinnedAssetCompilingManager::Get().AddSkinnedAssetsWithDependencies({ this })
153     Иначе
155       Вызывает FSkinnedAssetCompilingManager::Get().AddSkinnedAssets({ this })
158   Фрагмент с неоднозначным синтаксисом — else
161 Вызывает ExecutePostLoadInternal(Context)
162 Вызывает FinishPostLoadInternal(Context)
165 Если (IsResourcePSOPrecachingEnabled() && GetResourceForRendering() != nullptr)
169   Объявляет — bool bCPUSkin = false;
170   Объявляет — ERHIFeatureLevel::Type FeatureLevel = GetWorld() ? GetWorld()->GetFeatureLevel() : GMaxRHIFeatureLevel;
171   Объявляет — int32 MinLODIndex = GetMinLodIdx();
173   Объявляет — FPSOPrecacheVertexFactoryDataPerMaterialIndexList VFsPerMaterials;
174   Вызывает GetVertexFactoryTypesPerMaterialIndex(VFsPerMaterials, nullptr, MinLODIndex, bCPUSkin, FeatureLevel)
175   Объявляет — bool bAnySectionCastsShadows = GetResourceForRendering()->AnyRenderSectionCastsShadows(MinLODIndex);
178   Объявляет — const TArray<FSkeletalMaterial>& Materials = GetMaterials();
179   Объявляет — FPSOPrecacheParams PrecachePSOParams;
180   Вызывает PrecachePSOParams.SetMobility(EComponentMobility::Movable)
181   Записывает в PrecachePSOParams.bCastShadow значение bAnySectionCastsShadows
183   Объявляет — TArray<FMaterialPSOPrecacheRequestID> MaterialPSOPrecacheRequestIDs;
184   Перебор — for (auto VFsPerMaterial : VFsPerMaterials)
186     Объявляет — UMaterialInterface* MaterialInterface = Materials[VFsPerMaterial.MaterialIndex].MaterialInterface;
187     Если (MaterialInterface)
189       Вызывает MaterialInterface->PrecachePSOs(VFsPerMaterial.VertexFactoryDataList, PrecachePSOParams, EPSOPrecachePriority::Medium, MaterialPSOPrecacheRequestIDs)
```

<a id="sym-1351916"></a>

## USkinnedAsset::GetVertexFactoryTypesPerMaterialIndex

Source/Runtime/Engine/Private/SkinnedAsset.cpp, строка 195 · function

```
void USkinnedAsset::GetVertexFactoryTypesPerMaterialIndex(FPSOPrecacheVertexFactoryDataPerMaterialIndexList & OutList,USkinnedMeshComponent * SkinnedMeshComponent,int32 MinLODIndex,bool bCPUSkin,ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 195–254

```
198 Объявляет — FSkeletalMeshRenderData* SkelMeshRenderData = GetResourceForRendering();
199 Цикл — for (int32 LODIndex = MinLODIndex; LODIndex < SkelMeshRenderData->LODRenderData.Num(); LODIndex++)
201   Объявляет — FSkeletalMeshLODRenderData& LODRenderData = SkelMeshRenderData->LODRenderData[LODIndex];
202   Объявляет — const FSkeletalMeshLODInfo& Info = *(GetLODInfo(LODIndex));
205   Цикл — for (int32 SectionIndex = 0; SectionIndex < LODRenderData.RenderSections.Num(); SectionIndex++)
207     Объявляет — FSkelMeshRenderSection& RenderSection = LODRenderData.RenderSections[SectionIndex];
210     Объявляет — uint16 MaterialIndex = RenderSection.MaterialIndex;
213     Если (SectionIndex < Info.LODMaterialMap.Num() && IsValidMaterialIndex(Info.LODMaterialMap[SectionIndex]))
215       Записывает в MaterialIndex значение Info.LODMaterialMap[SectionIndex]
216       Записывает в MaterialIndex значение FMath::Clamp(MaterialIndex, 0, GetNumMaterials())
219     Объявляет — FPSOPrecacheVertexFactoryDataPerMaterialIndex* VFsPerMaterial = OutList.FindByPredicate( [MaterialIndex](const FPSOPrecacheVertexFactoryDataPerMaterialIndex& Other) { return Other.MaterialIndex == MaterialIndex; });
221     Если (VFsPerMaterial == nullptr)
223       Записывает в VFsPerMaterial значение &OutList.AddDefaulted_GetRef()
224       Записывает в VFsPerMaterial->MaterialIndex значение MaterialIndex
228     Если (bCPUSkin)
231       Объявляет — const FVertexFactoryType* CPUSkinVFType = &FLocalVertexFactory::StaticType;
232       Объявляет — bool bSupportsManualVertexFetch = CPUSkinVFType->SupportsManualVertexFetch(GMaxRHIFeatureLevel);
233       Если (!bSupportsManualVertexFetch)
235         Объявляет — FVertexDeclarationElementList VertexElements;
236         Объявляет — bool bOverrideColorVertexBuffer = false;
237         Объявляет — FLocalVertexFactory::FDataType Data;
238         Вызывает LODRenderData.StaticVertexBuffers.InitComponentVF(nullptr /*VertexFactory*/, 0, bOverrideColorVertexBuffer, Data)
239         Вызывает FLocalVertexFactory::GetVertexElements(GMaxRHIFeatureLevel, EVertexInputStreamType::Default, bSupportsManualVertexFetch, Data, VertexElements)
240         Вызывает VFsPerMaterial->VertexFactoryDataList.AddUnique(FPSOPrecacheVertexFactoryData(CPUSkinVFType, VertexElements))
242       Иначе
244         Вызывает VFsPerMaterial->VertexFactoryDataList.AddUnique(FPSOPrecacheVertexFactoryData(CPUSkinVFType))
247     Иначе
250       Вызывает FSkeletalMeshObjectGPUSkin::GetUsedVertexFactoryData(SkelMeshRenderData, LODIndex, SkinnedMeshComponent, RenderSection, FeatureLevel, VFsPerMaterial->VertexFactoryDataList)
```

<a id="sym-1351917"></a>

## USkinnedAsset::GetVertexFactoryTypesPerMaterialIndex::__anon602bf2c40102

Source/Runtime/Engine/Private/SkinnedAsset.cpp, строка 220 · function

```
USkinnedAsset::GetVertexFactoryTypesPerMaterialIndex::__anon602bf2c40102(const FPSOPrecacheVertexFactoryDataPerMaterialIndex& Other)
```

Лямбда AST · строки 220–220

```
220 Захват лямбды — [MaterialIndex]
220 Возвращает Other.MaterialIndex == MaterialIndex
```

<a id="sym-1351918"></a>

## USkinnedAsset::IsCompiling

Source/Runtime/Engine/Private/SkinnedAsset.cpp, строка 257 · function

```
bool USkinnedAsset::IsCompiling() const
```

AST · строки 257–260

```
259 Возвращает AsyncTask != nullptr || AccessedProperties.load(std::memory_order_relaxed) != 0
```

<a id="sym-1351919"></a>

## USkinnedAsset::GetRequiredMemoryForCompile

Source/Runtime/Engine/Private/SkinnedAsset.cpp, строка 262 · function

```
int64 USkinnedAsset::GetRequiredMemoryForCompile() const
```

AST · строки 262–265

```
264 Возвращает 1024ull * 1024ull * CVarMemoryForSkinnedAssetCompile.GetValueOnAnyThread()
```

<a id="sym-1351920"></a>

## USkinnedAsset::UpdateUVChannelData

Source/Runtime/Engine/Private/SkinnedAsset.cpp, строка 269 · function

```
void USkinnedAsset::UpdateUVChannelData(bool bRebuildAll)
```

AST · строки 269–291

```
271 Ветка препроцессора — #if WITH_EDITORONLY_DATA
273   Объявляет — FSkeletalMeshRenderData* Resource = GetResourceForRendering();
274   Если (FPlatformProperties::HasEditorOnlyData() && Resource)
276     Объявляет — TArray<FSkeletalMaterial>& MeshMaterials = GetMaterials();
277     Цикл — for (int32 MaterialIndex = 0; MaterialIndex < MeshMaterials.Num(); ++MaterialIndex)
279       Объявляет — FMeshUVChannelInfo& UVChannelData = MeshMaterials[MaterialIndex].UVChannelData;
282       Если (UVChannelData.IsInitialized() && (!bRebuildAll || UVChannelData.bOverrideDensities))
283         Переходит к следующей итерации — continue;
285       Вызывает UpdateMaterialUVChannelData(UVChannelData, MaterialIndex)
288     Вызывает Resource->SyncUVChannelData(GetMaterials())
```

<a id="sym-1351921"></a>

## USkinnedAsset::UpdateMaterialUVChannelData

Source/Runtime/Engine/Private/SkinnedAsset.cpp, строка 295 · function

```
void USkinnedAsset::UpdateMaterialUVChannelData(FMeshUVChannelInfo & UVChannelData,int32 MaterialIndex)
```

AST · строки 295–328

```
297 Объявляет — float WeightedUVDensities[TEXSTREAM_MAX_NUM_UVCHANNELS] = { 0, 0, 0, 0 };
298 Объявляет — float Weights[TEXSTREAM_MAX_NUM_UVCHANNELS] = { 0, 0, 0, 0 };
300 Объявляет — FSkeletalMeshRenderData* Resource = GetResourceForRendering();
301 Объявляет — TArray<FSkeletalMaterial>& MeshMaterials = GetMaterials();
302 Цикл — for (int32 LODIndex = 0; LODIndex < Resource->LODRenderData.Num(); ++LODIndex)
304   Объявляет — const FSkeletalMeshLODRenderData& LODData = Resource->LODRenderData[LODIndex];
305   Объявляет — const TArray<int32>& RemappedMaterialIndices = GetLODInfo(LODIndex)->LODMaterialMap;
307   Цикл — for (int32 SectionIndex = 0; SectionIndex < LODData.RenderSections.Num(); ++SectionIndex)
309     Объявляет — const FSkelMeshRenderSection& SectionInfo = LODData.RenderSections[SectionIndex];
310     Объявляет — const int32 UsedMaterialIndex = SectionIndex < RemappedMaterialIndices.Num() && MeshMaterials.IsValidIndex(RemappedMaterialIndices[SectionIndex]) ? RemappedMaterialIndices[SectionIndex] : SectionInfo.MaterialIndex;
315     Если (UsedMaterialIndex != MaterialIndex)
316       Переходит к следующей итерации — continue;
318     Вызывает AccumulateUVDensities(WeightedUVDensities, Weights, LODData, SectionInfo)
322 Записывает в UVChannelData.bInitialized значение true
323 Записывает в UVChannelData.bOverrideDensities значение false
324 Цикл — for (int32 CoordinateIndex = 0; CoordinateIndex < TEXSTREAM_MAX_NUM_UVCHANNELS; ++CoordinateIndex)
326   Записывает в UVChannelData.LocalUVDensities[CoordinateIndex] значение (Weights[CoordinateIndex] > UE_KINDA_SMALL_NUMBER) ? (WeightedUVDensities[CoordinateIndex] / Weights[CoordinateIndex]) : 0
```

<a id="sym-1351922"></a>

## USkinnedAsset::AcquireAsyncProperty

Source/Runtime/Engine/Private/SkinnedAsset.cpp, строка 332 · function

```
void USkinnedAsset::AcquireAsyncProperty(uint64 AsyncProperties,ESkinnedAssetAsyncPropertyLockType LockType)
```

AST · строки 332–345

```
334 Ветка препроцессора — #if WITH_EDITOR
335   Если ((LockType & ESkinnedAssetAsyncPropertyLockType::ReadOnly) == ESkinnedAssetAsyncPropertyLockType::ReadOnly)
337     Обновляет AccessedProperties операцией |= с AsyncProperties
340   Если ((LockType & ESkinnedAssetAsyncPropertyLockType::WriteOnly) == ESkinnedAssetAsyncPropertyLockType::WriteOnly)
342     Обновляет ModifiedProperties операцией |= с AsyncProperties
```

<a id="sym-1351923"></a>

## USkinnedAsset::ReleaseAsyncProperty

Source/Runtime/Engine/Private/SkinnedAsset.cpp, строка 347 · function

```
void USkinnedAsset::ReleaseAsyncProperty(uint64 AsyncProperties,ESkinnedAssetAsyncPropertyLockType LockType)
```

AST · строки 347–360

```
349 Ветка препроцессора — #if WITH_EDITOR
350   Если ((LockType & ESkinnedAssetAsyncPropertyLockType::ReadOnly) == ESkinnedAssetAsyncPropertyLockType::ReadOnly)
352     Обновляет AccessedProperties операцией &= с ~AsyncProperties
355   Если ((LockType & ESkinnedAssetAsyncPropertyLockType::WriteOnly) == ESkinnedAssetAsyncPropertyLockType::WriteOnly)
357     Обновляет ModifiedProperties операцией &= с ~AsyncProperties
```

<a id="sym-1351924"></a>

## USkinnedAsset::WaitUntilAsyncPropertyReleasedInternal

Source/Runtime/Engine/Private/SkinnedAsset.cpp, строка 362 · function

```
void USkinnedAsset::WaitUntilAsyncPropertyReleasedInternal(uint64 AsyncProperties,ESkinnedAssetAsyncPropertyLockType LockType) const
```

AST · строки 362–426

```
364 Ветка препроцессора — #if WITH_EDITOR
366   Если (IsCompiling())
368     Если (FSkinnedAssetAsyncBuildScope::ShouldWaitOnLockedProperties(this))
370       Объявляет — bool bIsLocked = true;
372       Если ((LockType & ESkinnedAssetAsyncPropertyLockType::ReadOnly) == ESkinnedAssetAsyncPropertyLockType::ReadOnly)
375         Обновляет bIsLocked операцией &= с (ModifiedProperties & AsyncProperties) != 0
378       Если (bIsLocked)
380         Объявляет — FString PropertyName = GetAsyncPropertyName(AsyncProperties);
381         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("SkinnedAssetCompilationStall %s"), *PropertyName))
383         Если (IsInGameThread())
385           Вызывает UE_LOGF( LogSkinnedAsset, Verbose, "Accessing property %ls of the SkinnedAsset while it is still being built asynchronously will force it to be compiled before continuing. " "For better performance, consider making the caller async aware so it can wait until the static mesh is ready to access this property." "To better understand where those calls are coming from, you can use Editor.AsyncAssetDumpStallStacks on the console.", *PropertyName )
394           Вызывает FSkinnedAssetCompilingManager::Get().FinishCompilation({ const_cast<USkinnedAsset*>(this) })
396         Иначе
399           Вызывает ensureMsgf( false, TEXT("Accessing property %s of the SkinnedAsset while it is still being built asynchronously is only supported on the game-thread. " "To avoid any race-condition, consider finishing the compilation before pushing tasks to other threads or making higher-level game-thread code async aware so it " "schedules the task only when the static mesh's compilation is finished. If this is a blocker, you can disable async static mesh from the editor experimental settings."), *PropertyName )
410     Иначе
412       Объявляет — bool bIsLocked = true;
413       Если ((LockType & ESkinnedAssetAsyncPropertyLockType::ReadOnly) == ESkinnedAssetAsyncPropertyLockType::ReadOnly)
415         Обновляет bIsLocked операцией &= с (AccessedProperties & AsyncProperties) != 0
418       Если ((LockType & ESkinnedAssetAsyncPropertyLockType::WriteOnly) == ESkinnedAssetAsyncPropertyLockType::WriteOnly)
420         Обновляет bIsLocked операцией &= с (ModifiedProperties & AsyncProperties) != 0
422       Вызывает ensureMsgf(bIsLocked, TEXT("Property %s has not been locked properly for use by async build"), *GetAsyncPropertyName(AsyncProperties))
```

<a id="sym-1351925"></a>

## IsISPCEnabled

Source/Runtime/Engine/Private/SkinnedAsset.cpp, строка 429 · function

```
bool IsISPCEnabled()
```

AST · строки 429–453

```
433 Если (!bAnim_SkeletalMesh_ISPC_Enabled)
435   Ветка препроцессора — #if INTEL_ISPC
436     Объявляет — static bool bWarningLogged = false;
437     Если (!bWarningLogged)
439       Вызывает UE_LOGF( LogSkinnedAsset, Warning, "ANIM_SKELETAL_MESH_ISPC_ENABLED_DEFAULT and CVar 'a.SkeletalMesh.ISPC' are deprecated and will be removed in future releases." "Please switch to ANIM_SKINNED_ASSET_ISPC_ENABLED_DEFAULT and 'a.SkinnedAsset.ISPC'" )
445       Записывает в bWarningLogged значение true
448   Возвращает false
452 Возвращает bAnim_SkinnedAsset_ISPC_Enabled
```

<a id="sym-1351926"></a>

## USkinnedAsset::GetVertexBufferFlags

Source/Runtime/Engine/Private/SkinnedAsset.cpp, строка 455 · function

```
ESkeletalMeshVertexFlags USkinnedAsset::GetVertexBufferFlags() const
```

AST · строки 455–458

```
457 Возвращает GetHasVertexColors() ? ESkeletalMeshVertexFlags::HasVertexColors : ESkeletalMeshVertexFlags::None
```

<a id="sym-1351927"></a>

## USkinnedAsset::FillComponentSpaceTransforms

Source/Runtime/Engine/Private/SkinnedAsset.cpp, строка 460 · function

```
void USkinnedAsset::FillComponentSpaceTransforms(const TArray<FTransform> & InBoneSpaceTransforms,const TArray<FBoneIndexType> & InFillComponentSpaceTransformsRequiredBones,TArray<FTransform> & OutComponentSpaceTransforms) const
```

AST с фрагментами · строки 460–550

```
464 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER(FillComponentSpaceTransforms, !IsInGameThread())
467 Вызывает checkf(GetRefSkeleton().GetNum() == InBoneSpaceTransforms.Num(), TEXT("RefSkeleton bone count (%d) and input bone transforms array count (%d) mismatches. Skinned Asset: [%s]"), GetRefSkeleton().GetNum(), InBoneSpaceTransforms.Num(), *GetPathName())
469 Вызывает checkf(GetRefSkeleton().GetNum() == OutComponentSpaceTransforms.Num(), TEXT("RefSkeleton bone count (%d) and output bone transforms array count (%d) mismatches. Skinned Asset: [%s]"), GetRefSkeleton().GetNum(), OutComponentSpaceTransforms.Num(), *GetPathName())
472 Объявляет — const int32 NumBones = InBoneSpaceTransforms.Num();
474 Если (!NumBones)
476   Завершает вызов без значения
479 Ветка препроцессора — #if DO_GUARD_SLOW
481   Объявляет — TArray<uint8, TInlineAllocator<256>> BoneProcessed;
482   Вызывает BoneProcessed.AddZeroed(NumBones)
485 Объявляет — const FTransform* LocalTransformsData = InBoneSpaceTransforms.GetData();
486 Объявляет — FTransform* ComponentSpaceData = OutComponentSpaceTransforms.GetData();
490 Вызывает check(InFillComponentSpaceTransformsRequiredBones.Num() == 0 || InFillComponentSpaceTransformsRequiredBones[0] == 0)
491 Записывает в OutComponentSpaceTransforms[0] значение InBoneSpaceTransforms[0]
493 Ветка препроцессора — #if DO_GUARD_SLOW
495   Записывает в BoneProcessed[0] значение 1
499 Если (IsISPCEnabled())
501   Ветка препроцессора — #if INTEL_ISPC
504     Операция — UE_AUTORTFM_OPEN_NO_SANITIZE { AutoRTFM::RecordOpenWrite( ComponentSpaceData, OutComponentSpaceTransforms.Num() * sizeof(FTransform))
509     Вызывает ispc::FillComponentSpaceTransforms( reinterpret_cast<ispc::FTransform*>(ComponentSpaceData), reinterpret_cast<const ispc::FTransform*>(LocalTransformsData), InFillComponentSpaceTransformsRequiredBones.GetData(), reinterpret_cast<const uint8*>(GetRefSkeleton().GetRefBoneInfo().GetData()), sizeof(FMeshBoneInfo), offsetof(FMeshBoneInfo, ParentIndex), InFillComponentSpaceTransformsRequiredBones.Num())
517     Фрагмент с неоднозначным синтаксисом — }
517     Операция — ;
520 Иначе
522   Цикл — for (int32 i = 1; i < InFillComponentSpaceTransformsRequiredBones.Num(); i++)
524     Объявляет — const int32 BoneIndex = InFillComponentSpaceTransformsRequiredBones[i];
525     Объявляет — FTransform* SpaceBase = ComponentSpaceData + BoneIndex;
527     Вызывает FPlatformMisc::Prefetch(SpaceBase)
529     Ветка препроцессора — #if DO_GUARD_SLOW
531       Записывает в BoneProcessed[BoneIndex] значение 1
534     Объявляет — const int32 ParentIndex = GetRefSkeleton().GetParentIndex(BoneIndex);
535     Объявляет — FTransform* ParentSpaceBase = ComponentSpaceData + ParentIndex;
536     Вызывает FPlatformMisc::Prefetch(ParentSpaceBase)
538     Ветка препроцессора — #if DO_GUARD_SLOW
540       Вызывает checkSlow(BoneProcessed[ParentIndex] == 1)
542     Вызывает FTransform::Multiply(SpaceBase, LocalTransformsData + BoneIndex, ParentSpaceBase)
544     Вызывает SpaceBase->NormalizeRotation()
546     Вызывает checkSlow(SpaceBase->IsRotationNormalized())
547     Вызывает checkSlow(!SpaceBase->ContainsNaN())
```

<a id="sym-1351928"></a>

## USkinnedAsset::GetMeshLodInfoDummyArray

Source/Runtime/Engine/Private/SkinnedAsset.cpp, строка 552 · function

```
TArray<FSkeletalMeshLODInfo> & USkinnedAsset::GetMeshLodInfoDummyArray()
```

Границы Ctags · строки 552–556

```
554 Объявляет — static TArray<FSkeletalMeshLODInfo> Dummy;
555 Возвращает Dummy
```

<a id="sym-1351929"></a>

## USkinnedAsset::GetSkeletalMaterialDummyArray

Source/Runtime/Engine/Private/SkinnedAsset.cpp, строка 558 · function

```
TArray<FSkeletalMaterial> & USkinnedAsset::GetSkeletalMaterialDummyArray()
```

Границы Ctags · строки 558–562

```
560 Объявляет — static TArray<FSkeletalMaterial> Dummy;
561 Возвращает Dummy
```

<a id="sym-1351930"></a>

## USkinnedAsset::TryCancelAsyncTasks

Source/Runtime/Engine/Private/SkinnedAsset.cpp, строка 565 · function

```
bool USkinnedAsset::TryCancelAsyncTasks()
```

AST · строки 565–576

```
567 Если (AsyncTask)
569   Если (AsyncTask->IsDone() || AsyncTask->Cancel())
571     Вызывает AsyncTask.Reset()
575 Возвращает AsyncTask == nullptr
```

<a id="sym-1351931"></a>

## USkinnedAsset::GetLODPathName

Source/Runtime/Engine/Private/SkinnedAsset.cpp, строка 579 · function

```
FString USkinnedAsset::GetLODPathName(const USkinnedAsset * Mesh,int32 LODIndex)
```

AST · строки 579–586

```
581 Ветка препроцессора — #if RHI_ENABLE_RESOURCE_INFO
582   Возвращает FString::Printf(TEXT("%s [LOD%d]"), Mesh ? *Mesh->GetPathName() : TEXT("UnknownSkinnedAsset"), LODIndex)
583   Ветка препроцессора — #else
584     Возвращает TEXT("")
```

<a id="sym-1351932"></a>

## FSkinnedMeshComponentRecreateRenderStateContext::FSkinnedMeshComponentRecreateRenderStateContext

Source/Runtime/Engine/Private/SkinnedAsset.cpp, строка 588 · function

```
FSkinnedMeshComponentRecreateRenderStateContext::FSkinnedMeshComponentRecreateRenderStateContext(USkinnedAsset * InSkinnedAsset,bool InRefreshBounds)
```

AST · строки 588–619

```
589 Инициализирует — : bRefreshBounds(InRefreshBounds)
591 Объявляет — TSet<FSceneInterface*> Scenes;
593 Объявляет — FObjectCacheContextScope ObjectCacheScope;
594 Объявляет — TObjectCacheIterator<ISkinnedMeshComponent> SkinnedMeshComponentsIter = InSkinnedAsset ? ObjectCacheScope.GetContext().GetSkinnedMeshComponents(InSkinnedAsset) : ObjectCacheScope.GetContext().GetSkinnedMeshComponents();
598 Перебор — for (ISkinnedMeshComponent* Component : SkinnedMeshComponentsIter)
600   Объявляет — IPrimitiveComponent* PrimitiveComponent = Component->GetPrimitiveComponentInterface();
602   Если (PrimitiveComponent->IsRenderStateCreated())
604     Вызывает check(PrimitiveComponent->IsRegistered())
605     Вызывает PrimitiveComponent->DestroyRenderState()
606     Вызывает SkinnedMeshComponents.Add({PrimitiveComponent->GetUObject(), Component})
607     Вызывает Scenes.Add(PrimitiveComponent->GetScene())
611 Если (Scenes.Num())
613   Вызывает UpdateAllPrimitiveSceneInfosForScenes(MoveTemp(Scenes))
617   Вызывает FlushRenderingCommands()
```

<a id="sym-1351933"></a>

## FSkinnedMeshComponentRecreateRenderStateContext::~FSkinnedMeshComponentRecreateRenderStateContext

Source/Runtime/Engine/Private/SkinnedAsset.cpp, строка 621 · function

```
FSkinnedMeshComponentRecreateRenderStateContext::~FSkinnedMeshComponentRecreateRenderStateContext()
```

AST · строки 621–652

```
623 Объявляет — TSet<FSceneInterface*> Scenes;
625 Перебор — for (const TPair<TWeakObjectPtr<>, ISkinnedMeshComponent*>& ComponentPair : SkinnedMeshComponents)
628   Если (ComponentPair.Key.Get() == nullptr)
630     Переходит к следующей итерации — continue;
633   Объявляет — IPrimitiveComponent* PrimitiveComponent = ComponentPair.Value->GetPrimitiveComponentInterface();
636   Если (USceneComponent* SceneComponent = Cast<USceneComponent>(PrimitiveComponent->GetUObject()))
638     Если (bRefreshBounds)
640       Вызывает SceneComponent->UpdateBounds()
644   Если (PrimitiveComponent->IsRegistered() && !PrimitiveComponent->IsRenderStateCreated() && PrimitiveComponent->ShouldCreateRenderState())
646     Вызывает PrimitiveComponent->CreateRenderState(nullptr)
647     Вызывает Scenes.Add(PrimitiveComponent->GetScene())
651 Вызывает UpdateAllPrimitiveSceneInfosForScenes(MoveTemp(Scenes))
```

<a id="sym-1351934"></a>

## FSkinnedAssetAsyncBuildScope::FSkinnedAssetAsyncBuildScope

Source/Runtime/Engine/Private/SkinnedAssetAsyncCompileUtils.cpp, строка 13 · function

```
FSkinnedAssetAsyncBuildScope::FSkinnedAssetAsyncBuildScope(const USkinnedAsset * SkinnedAsset)
```

AST · строки 13–17

```
15 Записывает в PreviousScope значение SkinnedAssetBeingAsyncCompiled
16 Записывает в SkinnedAssetBeingAsyncCompiled значение SkinnedAsset
```

<a id="sym-1351935"></a>

## FSkinnedAssetAsyncBuildScope::~FSkinnedAssetAsyncBuildScope

Source/Runtime/Engine/Private/SkinnedAssetAsyncCompileUtils.cpp, строка 19 · function

```
FSkinnedAssetAsyncBuildScope::~FSkinnedAssetAsyncBuildScope()
```

AST · строки 19–23

```
21 Вызывает check(SkinnedAssetBeingAsyncCompiled)
22 Записывает в SkinnedAssetBeingAsyncCompiled значение PreviousScope
```

<a id="sym-1351936"></a>

## FSkinnedAssetAsyncBuildScope::ShouldWaitOnLockedProperties

Source/Runtime/Engine/Private/SkinnedAssetAsyncCompileUtils.cpp, строка 25 · function

```
bool FSkinnedAssetAsyncBuildScope::ShouldWaitOnLockedProperties(const USkinnedAsset * SkinnedAsset)
```

Результат определяет оператор != для левого операнда SkinnedAssetBeingAsyncCompiled и правого операнда SkinnedAsset.

AST · строки 25–28

```
27 Возвращает SkinnedAssetBeingAsyncCompiled != SkinnedAsset
```

<a id="sym-1351937"></a>

## FSkinnedAssetAsyncBuildWorker::DoWork

Source/Runtime/Engine/Private/SkinnedAssetAsyncCompileUtils.cpp, строка 34 · function

```
void FSkinnedAssetAsyncBuildWorker::DoWork()
```

AST · строки 34–50

```
36 Если (PostLoadContext.IsSet())
38   Вызывает SkinnedAsset->ExecutePostLoadInternal(*PostLoadContext)
41 Если (BuildContext.IsSet())
43   Вызывает SkinnedAsset->ExecuteBuildInternal(*BuildContext)
46 Если (AsyncTaskContext.IsSet())
48   Вызывает SkinnedAsset->ExecuteAsyncTaskInternal(*AsyncTaskContext)
```

<a id="sym-1351938"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/SkinnedAssetCommon.cpp, строка 24 · prototype

```
DEFINE_STAT(STAT_ClothTotalTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1351939"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/SkinnedAssetCommon.cpp, строка 25 · prototype

```
DEFINE_STAT(STAT_ClothWriteback)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1351940"></a>

## FMorphTargetImportedSourceFileInfo::GetSourceFilename

Source/Runtime/Engine/Private/SkinnedAssetCommon.cpp, строка 34 · function

```
const FString & FMorphTargetImportedSourceFileInfo::GetSourceFilename() const
```

Границы Ctags · строки 34–42

```
36 Объявляет — static FString EmptyString = FString();
37 Если (!IsGeneratedByEngine())
39   Возвращает SourceFilename
41 Возвращает EmptyString
```

<a id="sym-1351941"></a>

## FMorphTargetImportedSourceFileInfo::IsGeneratedByEngine

Source/Runtime/Engine/Private/SkinnedAssetCommon.cpp, строка 44 · function

```
bool FMorphTargetImportedSourceFileInfo::IsGeneratedByEngine() const
```

Возвращает результат SourceFilename.StartsWith с аргументами GeneratedByEnginePrefix. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает SourceFilename.StartsWith(GeneratedByEnginePrefix)
```

<a id="sym-1351942"></a>

## FMorphTargetImportedSourceFileInfo::SetGeneratedByEngine

Source/Runtime/Engine/Private/SkinnedAssetCommon.cpp, строка 49 · function

```
void FMorphTargetImportedSourceFileInfo::SetGeneratedByEngine(bool bInGeneratedByEngine)
```

AST · строки 49–54

```
51 Объявляет — FString NewSourceFilename = GeneratedByEnginePrefix;
52 Обновляет NewSourceFilename операцией += с FGuid::NewGuid().ToString(EGuidFormats::Base36Encoded)
53 Вызывает SetSourceFilename(NewSourceFilename)
```

<a id="sym-1351943"></a>

## FMorphTargetImportedSourceFileInfo::SetSourceFilename

Source/Runtime/Engine/Private/SkinnedAssetCommon.cpp, строка 56 · function

```
void FMorphTargetImportedSourceFileInfo::SetSourceFilename(const FString & Filename)
```

AST · строки 56–74

```
58 Объявляет — FString DerivedDataKey = Filename;
59 Если (FPaths::FileExists(Filename))
61   Обновляет DerivedDataKey операцией += с IFileManager::Get().GetTimeStamp(*Filename).ToString()
64 Объявляет — const auto CharArray = DerivedDataKey.GetCharArray();
65 Объявляет — FSHA1 Sha;
66 Вызывает Sha.Update(reinterpret_cast<const uint8*>(CharArray.GetData()), CharArray.Num() * CharArray.GetTypeSize())
67 Вызывает Sha.Final()
69 Объявляет — uint32 Hash[5];
70 Вызывает Sha.GetHash((uint8*)Hash)
71 Записывает в DerivedDataHash значение FGuid(Hash[0] ^ Hash[4], Hash[1], Hash[2], Hash[3])
73 Записывает в SourceFilename значение Filename
```

<a id="sym-1351944"></a>

## operator <<

Source/Runtime/Engine/Private/SkinnedAssetCommon.cpp, строка 76 · function

```
FArchive & operator <<(FArchive & Ar,FMorphTargetImportedSourceFileInfo & MorphTargetImportedSourceFileInfo)
```

Границы Ctags · строки 76–81

```
78 Операция — Ar << MorphTargetImportedSourceFileInfo.SourceFilename
79 Операция — Ar << MorphTargetImportedSourceFileInfo.DerivedDataHash
80 Возвращает Ar
```

<a id="sym-1351945"></a>

## SerializeReductionSettingsForDDC

Source/Runtime/Engine/Private/SkinnedAssetCommon.cpp, строка 85 · function

```
void SerializeReductionSettingsForDDC(FArchive & Ar,FSkeletalMeshOptimizationSettings & ReductionSettings)
```

AST · строки 85–123

```
87 Вызывает check(Ar.IsSaving())
89 Вызывает FArchive_Serialize_BitfieldBool(Ar, ReductionSettings.bRemapMorphTargets)
90 Вызывает FArchive_Serialize_BitfieldBool(Ar, ReductionSettings.bRecalcNormals)
91 Вызывает FArchive_Serialize_BitfieldBool(Ar, ReductionSettings.bEnforceBoneBoundaries)
92 Вызывает FArchive_Serialize_BitfieldBool(Ar, ReductionSettings.bMergeCoincidentVertBones)
93 Вызывает FArchive_Serialize_BitfieldBool(Ar, ReductionSettings.bLockEdges)
94 Вызывает FArchive_Serialize_BitfieldBool(Ar, ReductionSettings.bLockColorBounaries)
95 Вызывает FArchive_Serialize_BitfieldBool(Ar, ReductionSettings.bImproveTrianglesForCloth)
96 Операция — Ar << ReductionSettings.TerminationCriterion
97 Операция — Ar << ReductionSettings.NumOfTrianglesPercentage
98 Операция — Ar << ReductionSettings.NumOfVertPercentage
99 Операция — Ar << ReductionSettings.MaxNumOfTriangles
100 Операция — Ar << ReductionSettings.MaxNumOfVerts
103 Если (ReductionSettings.MaxNumOfTrianglesPercentage != MAX_uint32 || ReductionSettings.MaxNumOfVertsPercentage != MAX_uint32)
106   Объявляет — uint32 AvoidCachePoisoningFromOldBug = 0;
107   Операция — Ar << AvoidCachePoisoningFromOldBug
108   Операция — Ar << ReductionSettings.MaxNumOfTrianglesPercentage
109   Операция — Ar << ReductionSettings.MaxNumOfVertsPercentage
112 Операция — Ar << ReductionSettings.MaxDeviationPercentage
113 Операция — Ar << ReductionSettings.ReductionMethod
114 Операция — Ar << ReductionSettings.SilhouetteImportance
115 Операция — Ar << ReductionSettings.TextureImportance
116 Операция — Ar << ReductionSettings.ShadingImportance
117 Операция — Ar << ReductionSettings.SkinningImportance
118 Операция — Ar << ReductionSettings.WeldingThreshold
119 Операция — Ar << ReductionSettings.NormalsThreshold
120 Операция — Ar << ReductionSettings.MaxBonesPerVertex
121 Операция — Ar << ReductionSettings.VolumeImportance
122 Операция — Ar << ReductionSettings.BaseLOD
```

<a id="sym-1351946"></a>

## SerializeBuildSettingsForDDC

Source/Runtime/Engine/Private/SkinnedAssetCommon.cpp, строка 125 · function

```
void SerializeBuildSettingsForDDC(FArchive & Ar,FSkeletalMeshBuildSettings & BuildSettings)
```

AST · строки 125–144

```
127 Вызывает check(Ar.IsSaving())
129 Вызывает FArchive_Serialize_BitfieldBool(Ar, BuildSettings.bRecomputeNormals)
130 Вызывает FArchive_Serialize_BitfieldBool(Ar, BuildSettings.bRecomputeTangents)
131 Вызывает FArchive_Serialize_BitfieldBool(Ar, BuildSettings.bUseMikkTSpace)
132 Вызывает FArchive_Serialize_BitfieldBool(Ar, BuildSettings.bComputeWeightedNormals)
133 Вызывает FArchive_Serialize_BitfieldBool(Ar, BuildSettings.bRemoveDegenerates)
134 Вызывает FArchive_Serialize_BitfieldBool(Ar, BuildSettings.bUseFullPrecisionUVs)
135 Вызывает FArchive_Serialize_BitfieldBool(Ar, BuildSettings.bUseBackwardsCompatibleF16TruncUVs)
136 Вызывает FArchive_Serialize_BitfieldBool(Ar, BuildSettings.bUseHighPrecisionTangentBasis)
137 Вызывает FArchive_Serialize_BitfieldBool(Ar, BuildSettings.bUseHighPrecisionSkinWeights)
138 Вызывает FArchive_Serialize_BitfieldBool(Ar, BuildSettings.bOptimizeForInstancing)
139 Операция — Ar << BuildSettings.ThresholdPosition
140 Операция — Ar << BuildSettings.ThresholdTangentNormal
141 Операция — Ar << BuildSettings.ThresholdUV
142 Операция — Ar << BuildSettings.MorphThresholdPosition
143 Операция — Ar << BuildSettings.BoneInfluenceLimit
```

<a id="sym-1351947"></a>

## FSkeletalMeshLODInfo::ComputeDeriveDataCacheKey

Source/Runtime/Engine/Private/SkinnedAssetCommon.cpp, строка 146 · function

```
FGuid FSkeletalMeshLODInfo::ComputeDeriveDataCacheKey(const FSkeletalMeshLODGroupSettings * SkeletalMeshLODGroupSettings)
```

AST · строки 146–210

```
149 Объявляет — TArray<uint8> TempBytes;
150 Вызывает TempBytes.Reserve(64)
152 Объявляет — FMemoryWriter Ar(TempBytes, /*bIsPersistent=*/ true);
154 Операция — Ar << BonesToRemove
155 Операция — Ar << BonesToPrioritize
156 Операция — Ar << SectionsToPrioritize
157 Операция — Ar << WeightOfPrioritization
158 Операция — Ar << MorphTargetPositionErrorTolerance
159 Операция — Ar << ImportedMorphTargetSourceFilename
163 Если (BakePose != nullptr)
165   Объявляет — FString BakePosePath = BakePose->GetFullName();
166   Операция — Ar << BakePosePath
168 Если (BakePoseOverride != nullptr)
170   Объявляет — FString BakePoseOverridePath = BakePoseOverride->GetFullName();
171   Операция — Ar << BakePoseOverridePath
174 Вызывает FArchive_Serialize_BitfieldBool(Ar, bAllowCPUAccess)
175 Вызывает FArchive_Serialize_BitfieldBool(Ar, bBuildHalfEdgeBuffers)
176 Вызывает FArchive_Serialize_BitfieldBool(Ar, bSupportUniformlyDistributedSampling)
179 Объявляет — FSkeletalMeshOptimizationSettings RealReductionSettings = ReductionSettings;
180 Если (SkeletalMeshLODGroupSettings != nullptr)
182   Записывает в RealReductionSettings значение SkeletalMeshLODGroupSettings->GetReductionSettings()
185 Вызывает SerializeBuildSettingsForDDC(Ar, BuildSettings)
186 Вызывает SerializeReductionSettingsForDDC(Ar, RealReductionSettings)
188 Объявляет — int32 NumRenderableAttributes = 0;
189 Перебор — for (const FSkeletalMeshVertexAttributeInfo& VertexAttributeInfo: VertexAttributes)
191   Если (VertexAttributeInfo.IsEnabledForRender())
193     Объявляет — FString AttributeName(VertexAttributeInfo.Name.ToString());
194     Операция — Ar << AttributeName
195     Операция — Ar << VertexAttributeInfo.DataType
196     Операция — NumRenderableAttributes++
199 Операция — Ar << NumRenderableAttributes
202 Объявляет — FSHA1 Sha;
203 Вызывает Sha.Update(TempBytes.GetData(), TempBytes.Num() * TempBytes.GetTypeSize())
204 Вызывает Sha.Final()
206 Объявляет — uint32 Hash[5];
207 Вызывает Sha.GetHash((uint8*)Hash)
208 Объявляет — FGuid Guid = FGuid(Hash[0] ^ Hash[4], Hash[1], Hash[2], Hash[3]);
209 Возвращает Guid
```

<a id="sym-1351948"></a>

## FSectionReference::IsValidToEvaluate

Source/Runtime/Engine/Private/SkinnedAssetCommon.cpp, строка 218 · function

```
bool FSectionReference::IsValidToEvaluate(const FSkeletalMeshLODModel & LodModel) const
```

AST · строки 218–221

```
220 Возвращает GetMeshLodSection(LodModel) != nullptr
```

<a id="sym-1351949"></a>

## FSectionReference::GetMeshLodSection

Source/Runtime/Engine/Private/SkinnedAssetCommon.cpp, строка 223 · function

```
const FSkelMeshSection * FSectionReference::GetMeshLodSection(const FSkeletalMeshLODModel & LodModel) const
```

AST · строки 223–234

```
225 Цикл — for (int32 LodModelSectionIndex = 0; LodModelSectionIndex < LodModel.Sections.Num(); ++LodModelSectionIndex)
227   Объявляет — const FSkelMeshSection& Section = LodModel.Sections[LodModelSectionIndex];
228   Если (Section.ChunkedParentSectionIndex == INDEX_NONE && SectionIndex == Section.OriginalDataSectionIndex)
230     Возвращает &Section
233 Возвращает nullptr
```

<a id="sym-1351950"></a>

## FSectionReference::GetMeshLodSectionIndex

Source/Runtime/Engine/Private/SkinnedAssetCommon.cpp, строка 236 · function

```
int32 FSectionReference::GetMeshLodSectionIndex(const FSkeletalMeshLODModel & LodModel) const
```

AST · строки 236–247

```
238 Цикл — for (int32 LodModelSectionIndex = 0; LodModelSectionIndex < LodModel.Sections.Num(); ++LodModelSectionIndex)
240   Объявляет — const FSkelMeshSection& Section = LodModel.Sections[LodModelSectionIndex];
241   Если (Section.ChunkedParentSectionIndex == INDEX_NONE && SectionIndex == Section.OriginalDataSectionIndex)
243     Возвращает LodModelSectionIndex
246 Возвращает INDEX_NONE
```

<a id="sym-1351951"></a>

## operator ==

Source/Runtime/Engine/Private/SkinnedAssetCommon.cpp, строка 254 · function

```
bool operator ==(const FSkeletalMaterial & LHS,const FSkeletalMaterial & RHS)
```

AST · строки 254–257

```
256 Возвращает (LHS.MaterialInterface == RHS.MaterialInterface)
```

<a id="sym-1351952"></a>

## operator ==

Source/Runtime/Engine/Private/SkinnedAssetCommon.cpp, строка 259 · function

```
bool operator ==(const FSkeletalMaterial & LHS,const UMaterialInterface & RHS)
```

AST · строки 259–262

```
261 Возвращает (LHS.MaterialInterface == &RHS)
```

<a id="sym-1351953"></a>

## operator ==

Source/Runtime/Engine/Private/SkinnedAssetCommon.cpp, строка 264 · function

```
bool operator ==(const UMaterialInterface & LHS,const FSkeletalMaterial & RHS)
```

AST · строки 264–267

```
266 Возвращает (RHS.MaterialInterface == &LHS)
```

<a id="sym-1351954"></a>

## operator <<

Source/Runtime/Engine/Private/SkinnedAssetCommon.cpp, строка 269 · function

```
FArchive & operator <<(FArchive & Ar,FMeshUVChannelInfo & ChannelData)
```

Границы Ctags · строки 269–280

```
271 Операция — Ar << ChannelData.bInitialized
272 Операция — Ar << ChannelData.bOverrideDensities
274 Цикл — for (int32 CoordIndex = 0; CoordIndex < TEXSTREAM_MAX_NUM_UVCHANNELS; ++CoordIndex)
276   Операция — Ar << ChannelData.LocalUVDensities[CoordIndex]
279 Возвращает Ar
```

<a id="sym-1351955"></a>

## FSkeletalMaterial::DeclareCustomVersions

Source/Runtime/Engine/Private/SkinnedAssetCommon.cpp, строка 283 · function

```
void FSkeletalMaterial::DeclareCustomVersions(FArchive & Ar)
```

AST · строки 283–288

```
285 Вызывает Ar.UsingCustomVersion(FEditorObjectVersion::GUID)
286 Вызывает Ar.UsingCustomVersion(FCoreObjectVersion::GUID)
287 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
```

<a id="sym-1351956"></a>

## operator <<

Source/Runtime/Engine/Private/SkinnedAssetCommon.cpp, строка 291 · function

```
FArchive & operator <<(FArchive & Ar,FSkeletalMaterial & Elem)
```

Границы Ctags с фрагментами · строки 291–353

```
293 Вызывает Ar.UsingCustomVersion(FEditorObjectVersion::GUID)
294 Вызывает Ar.UsingCustomVersion(FCoreObjectVersion::GUID)
295 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
297 Операция — Ar << Elem.MaterialInterface
300 Если (Ar.CustomVer(FEditorObjectVersion::GUID) >= FEditorObjectVersion::RefactorMeshEditorMaterials)
302   Операция — Ar << Elem.MaterialSlotName
304   Объявляет — bool bSerializeImportedMaterialSlotName = !Ar.IsCooking() || Ar.CookingTarget()->HasEditorOnlyData();
305   Если (Ar.CustomVer(FCoreObjectVersion::GUID) >= FCoreObjectVersion::SkeletalMaterialEditorDataStripping)
307     Операция — Ar << bSerializeImportedMaterialSlotName
309   Иначе
309     Если (!FPlatformProperties::HasEditorOnlyData())
311       Записывает в bSerializeImportedMaterialSlotName значение false
313   Если (bSerializeImportedMaterialSlotName)
315     Ветка препроцессора — #if WITH_EDITORONLY_DATA
316       Операция — Ar << Elem.ImportedMaterialSlotName
317       Ветка препроцессора — #else
318         Объявляет — FName UnusedImportedMaterialSlotName;
319         Операция — Ar << UnusedImportedMaterialSlotName
323 Ветка препроцессора — #if WITH_EDITORONLY_DATA
324   Операция — else { if (Ar.UEVer() >= VER_UE4_MOVE_SKELETALMESH_SHADOWCASTING) { Ar << Elem.bEnableShadowCasting_DEPRECATED; } Ar.UsingCustomVersion(FRecomputeTangentCustomVersion::GUID)
332   Если (Ar.CustomVer(FRecomputeTangentCustomVersion::GUID) >= FRecomputeTangentCustomVersion::RuntimeRecomputeTangent)
334     Операция — Ar << Elem.bRecomputeTangent_DEPRECATED
336   Фрагмент с неоднозначным синтаксисом — }
339 Если (!Ar.IsLoading() || Ar.CustomVer(FRenderingObjectVersion::GUID) >= FRenderingObjectVersion::TextureStreamingMeshUVChannelData)
341   Операция — Ar << Elem.UVChannelData
344 Если (!Ar.IsLoading() || Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::MeshMaterialSlotOverlayMaterialAdded)
346   Операция — Ar << Elem.OverlayMaterialInterface
348 Иначе
350   Записывает в Elem.OverlayMaterialInterface значение nullptr
352 Возвращает Ar
```

<a id="sym-1351957"></a>

## __anonb9c8bb7f0102

Source/Runtime/Engine/Private/SkinnedAssetCompiler.cpp, строка 30 · function

```
__anonb9c8bb7f0102()
```

Лямбда AST · строки 30–32

```
29 Захват лямбды — []
31 Вызывает FSkinnedAssetCompilingManager::Get().FinishAllCompilation()
```

<a id="sym-1351958"></a>

## SkinnedAssetCompilingManagerImpl::EnsureInitializedCVars

Source/Runtime/Engine/Private/SkinnedAssetCompiler.cpp, строка 37 · function

```
void SkinnedAssetCompilingManagerImpl::EnsureInitializedCVars()
```

AST · строки 37–51

```
39 Объявляет — static bool bIsInitialized = false;
41 Если (!bIsInitialized)
43   Записывает в bIsInitialized значение true
45   Вызывает AsyncCompilationHelpers::EnsureInitializedCVars( TEXT("skinnedasset"), CVarAsyncSkinnedAssetStandard.AsyncCompilation, CVarAsyncSkinnedAssetStandard.AsyncCompilationMaxConcurrency, GET_MEMBER_NAME_CHECKED(UEditorExperimentalSettings, bEnableAsyncSkinnedAssetCompilation))
```

<a id="sym-1351959"></a>

## FSkinnedAssetCompilingManager::FSkinnedAssetCompilingManager

Source/Runtime/Engine/Private/SkinnedAssetCompiler.cpp, строка 54 · function

```
FSkinnedAssetCompilingManager::FSkinnedAssetCompilingManager()
```

AST · строки 54–60

```
55 Инициализирует — : Notification(MakeUnique<FAsyncCompilationNotification>(GetAssetNameFormat()))
57 Вызывает SkinnedAssetCompilingManagerImpl::EnsureInitializedCVars()
58 Записывает в PostReachabilityAnalysisHandle значение FCoreUObjectDelegates::PostReachabilityAnalysis.AddRaw(this, &FSkinnedAssetCompilingManager::OnPostReachabilityAnalysis)
59 Записывает в PreGarbageCollectHandle значение FCoreUObjectDelegates::GetPreGarbageCollectDelegate().AddRaw(this, &FSkinnedAssetCompilingManager::OnPreGarbageCollect)
```

<a id="sym-1351960"></a>

## FSkinnedAssetCompilingManager::GetStaticAssetTypeName

Source/Runtime/Engine/Private/SkinnedAssetCompiler.cpp, строка 62 · function

```
FName FSkinnedAssetCompilingManager::GetStaticAssetTypeName()
```

Возвращает результат TEXT с аргументами "UE-SkinnedAsset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает TEXT("UE-SkinnedAsset")
```

<a id="sym-1351961"></a>

## FSkinnedAssetCompilingManager::GetAssetTypeName

Source/Runtime/Engine/Private/SkinnedAssetCompiler.cpp, строка 67 · function

```
FName FSkinnedAssetCompilingManager::GetAssetTypeName() const
```

Возвращает результат GetStaticAssetTypeName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает GetStaticAssetTypeName()
```

<a id="sym-1351962"></a>

## FSkinnedAssetCompilingManager::GetAssetNameFormat

Source/Runtime/Engine/Private/SkinnedAssetCompiler.cpp, строка 72 · function

```
FTextFormat FSkinnedAssetCompilingManager::GetAssetNameFormat() const
```

AST · строки 72–75

```
74 Возвращает LOCTEXT("SkinnedAssetNameFormat", "{0}|plural(one=Skinned Asset,other=Skinned Assets)")
```

<a id="sym-1351963"></a>

## FSkinnedAssetCompilingManager::GetDependentTypeNames

Source/Runtime/Engine/Private/SkinnedAssetCompiler.cpp, строка 77 · function

```
TArrayView<FName> FSkinnedAssetCompilingManager::GetDependentTypeNames() const
```

AST · строки 77–87

```
81 Объявляет — static FName DependentTypeNames[] = { FTextureCompilingManager::GetStaticAssetTypeName(), FShaderCompilingManager::GetStaticAssetTypeName() };
86 Возвращает TArrayView<FName>(DependentTypeNames)
```

<a id="sym-1351964"></a>

## FSkinnedAssetCompilingManager::GetNumRemainingAssets

Source/Runtime/Engine/Private/SkinnedAssetCompiler.cpp, строка 89 · function

```
int32 FSkinnedAssetCompilingManager::GetNumRemainingAssets() const
```

Возвращает результат GetNumRemainingJobs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает GetNumRemainingJobs()
```

<a id="sym-1351965"></a>

## FSkinnedAssetCompilingManager::GetBasePriority

Source/Runtime/Engine/Private/SkinnedAssetCompiler.cpp, строка 94 · function

```
EQueuedWorkPriority FSkinnedAssetCompilingManager::GetBasePriority(USkinnedAsset * InSkinnedAsset) const
```

AST · строки 94–97

```
96 Возвращает EQueuedWorkPriority::Low
```

<a id="sym-1351966"></a>

## FSkinnedAssetCompilingManager::GetThreadPool

Source/Runtime/Engine/Private/SkinnedAssetCompiler.cpp, строка 99 · function

```
FQueuedThreadPool * FSkinnedAssetCompilingManager::GetThreadPool() const
```

AST · строки 99–120

```
101 Объявляет — static FQueuedThreadPoolDynamicWrapper* GSkinnedAssetThreadPool = nullptr;
102 Если (GSkinnedAssetThreadPool == nullptr && FAssetCompilingManager::Get().GetThreadPool() != nullptr)
106   Объявляет — TFunction<EQueuedWorkPriority(EQueuedWorkPriority)> PriorityMapper = [](EQueuedWorkPriority) { return EQueuedWorkPriority::Highest; };
109   Записывает в GSkinnedAssetThreadPool значение new FQueuedThreadPoolDynamicWrapper(FAssetCompilingManager::Get().GetThreadPool(), -1, PriorityMapper)
111   Вызывает AsyncCompilationHelpers::BindThreadPoolToCVar( GSkinnedAssetThreadPool, CVarAsyncSkinnedAssetStandard.AsyncCompilation, CVarAsyncSkinnedAssetStandard.AsyncCompilationResume, CVarAsyncSkinnedAssetStandard.AsyncCompilationMaxConcurrency )
119 Возвращает GSkinnedAssetThreadPool
```

<a id="sym-1351967"></a>

## FSkinnedAssetCompilingManager::GetThreadPool::__anonb9c8bb7f0202

Source/Runtime/Engine/Private/SkinnedAssetCompiler.cpp, строка 106 · function

```
FSkinnedAssetCompilingManager::GetThreadPool::__anonb9c8bb7f0202(EQueuedWorkPriority)
```

Лямбда AST · строки 106–106

```
106 Захват лямбды — []
106 Возвращает EQueuedWorkPriority::Highest
```

<a id="sym-1351968"></a>

## FSkinnedAssetCompilingManager::Shutdown

Source/Runtime/Engine/Private/SkinnedAssetCompiler.cpp, строка 122 · function

```
void FSkinnedAssetCompilingManager::Shutdown()
```

AST с фрагментами · строки 122–170

```
124 Записывает в bHasShutdown значение true
125 Если (GetNumRemainingJobs())
127   Вызывает check(IsInGameThread())
128   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSkinnedAssetCompilingManager::Shutdown)
130   Если (GetNumRemainingJobs())
132     Объявляет — TArray<USkinnedAsset*> PendingSkinnedAssets;
133     Вызывает PendingSkinnedAssets.Reserve(GetNumRemainingJobs())
135     Объявляет — auto CancelAndCollect = [&PendingSkinnedAssets](TSet<TWeakObjectPtr<USkinnedAsset>>& Set) { for (TWeakObjectPtr<USkinnedAsset>& WeakSkinnedAsset : Set) { if (WeakSkinnedAsset.IsValid()) { USkinnedAsset* SkinnedAsset = WeakSkinnedAsset.Get(); if (!SkinnedAsset->IsAsyncTaskComplete()) { if (SkinnedAsset->AsyncTask->Cancel()) { SkinnedAsset->AsyncTask.Reset(); } } if (SkinnedAsset->AsyncTask) { PendingSkinnedAssets.Add(SkinnedAsset); } } } };
158     Вызывает CancelAndCollect(RegisteredSkinnedAsset)
159     Вызывает CancelAndCollect(SkinnedAssetsWithPendingDependencies)
161     Если (!PendingSkinnedAssets.IsEmpty())
163       Вызывает FinishCompilation(PendingSkinnedAssets)
168 Вызывает FCoreUObjectDelegates::PostReachabilityAnalysis.Remove(PostReachabilityAnalysisHandle)
169 Вызывает FCoreUObjectDelegates::GetPreGarbageCollectDelegate().Remove(PreGarbageCollectHandle)
```

<a id="sym-1351969"></a>

## FSkinnedAssetCompilingManager::Shutdown::__anonb9c8bb7f0302

Source/Runtime/Engine/Private/SkinnedAssetCompiler.cpp, строка 136 · function

```
FSkinnedAssetCompilingManager::Shutdown::__anonb9c8bb7f0302(TSet<TWeakObjectPtr<USkinnedAsset>>& Set)
```

Лямбда AST · строки 136–156

```
135 Захват лямбды — [&PendingSkinnedAssets]
137 Перебор — for (TWeakObjectPtr<USkinnedAsset>& WeakSkinnedAsset : Set)
139   Если (WeakSkinnedAsset.IsValid())
141     Объявляет — USkinnedAsset* SkinnedAsset = WeakSkinnedAsset.Get();
142     Если (!SkinnedAsset->IsAsyncTaskComplete())
144       Если (SkinnedAsset->AsyncTask->Cancel())
146         Вызывает SkinnedAsset->AsyncTask.Reset()
150     Если (SkinnedAsset->AsyncTask)
152       Вызывает PendingSkinnedAssets.Add(SkinnedAsset)
```

<a id="sym-1351970"></a>

## FSkinnedAssetCompilingManager::IsAsyncCompilationEnabled

Source/Runtime/Engine/Private/SkinnedAssetCompiler.cpp, строка 172 · function

```
bool FSkinnedAssetCompilingManager::IsAsyncCompilationEnabled() const
```

AST · строки 172–180

```
174 Если (bHasShutdown)
176   Возвращает false
179 Возвращает CVarAsyncSkinnedAssetStandard.AsyncCompilation.GetValueOnAnyThread() != 0
```

<a id="sym-1351971"></a>

## FSkinnedAssetCompilingManager::UpdateCompilationNotification

Source/Runtime/Engine/Private/SkinnedAssetCompiler.cpp, строка 183 · function

```
void FSkinnedAssetCompilingManager::UpdateCompilationNotification()
```

AST · строки 183–187

```
185 Вызывает TRACE_COUNTER_SET(QueuedSkinnedAssetCompilation, GetNumRemainingJobs())
186 Вызывает Notification->Update(GetNumRemainingJobs())
```

<a id="sym-1351972"></a>

## FSkinnedAssetCompilingManager::PostCompilation

Source/Runtime/Engine/Private/SkinnedAssetCompiler.cpp, строка 189 · function

```
void FSkinnedAssetCompilingManager::PostCompilation(TArrayView<USkinnedAsset * const> InSkinnedAssets)
```

AST · строки 189–208

```
191 Если (InSkinnedAssets.Num())
193   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(OnAssetPostCompileEvent)
195   Объявляет — TArray<FAssetCompileData> AssetsData;
196   Вызывает AssetsData.Reserve(InSkinnedAssets.Num())
198   Перебор — for (USkinnedAsset* SkinnedAsset : InSkinnedAssets)
200     Вызывает AssetsData.Emplace(SkinnedAsset)
203   Вызывает FAssetCompilingManager::Get().OnAssetPostCompileEvent().Broadcast(AssetsData)
206   Вызывает SchedulePendingCompilations()
```

<a id="sym-1351973"></a>

## FSkinnedAssetCompilingManager::PostCompilation

Source/Runtime/Engine/Private/SkinnedAssetCompiler.cpp, строка 210 · function

```
void FSkinnedAssetCompilingManager::PostCompilation(USkinnedAsset * SkinnedAsset)
```

AST · строки 210–287

```
212 Объявляет — using namespace SkinnedAssetCompilingManagerImpl;
215 Если (SkinnedAsset->AsyncTask)
217   Вызывает check(IsInGameThread())
218   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSkinnedAssetCompilingManager::PostCompilation)
220   Вызывает UE_LOGF(LogSkinnedAsset, Verbose, "Refreshing skinned asset %ls because it is ready", *SkinnedAsset->GetName())
222   Объявляет — FObjectCacheContextScope ObjectCacheScope;
227   Объявляет — TUniquePtr<FSkinnedAssetAsyncBuildTask> LocalAsyncTask = MoveTemp(SkinnedAsset->AsyncTask);
228   Вызывает LocalAsyncTask->EnsureCompletion()
231   Перебор — for (USkinnedAsset* Dependency : SkinnedAsset->GetSkinnedAssetDependencies())
233     Если (Dependency)
235       Если (TSet<TWeakObjectPtr<USkinnedAsset>>* ReverseDeps = ReverseDependencyLookup.Find(Dependency))
237         Вызывает ReverseDeps->Remove(SkinnedAsset)
238         Если (ReverseDeps->IsEmpty())
240           Вызывает ReverseDependencyLookup.Remove(Dependency)
246   Объявляет — FSkinnedAssetAsyncBuildScope AsyncBuildScope(SkinnedAsset);
248   Если (LocalAsyncTask->GetTask().PostLoadContext.IsSet())
250     Вызывает SkinnedAsset->FinishPostLoadInternal(*LocalAsyncTask->GetTask().PostLoadContext)
252     Вызывает LocalAsyncTask->GetTask().PostLoadContext.Reset()
255   Если (LocalAsyncTask->GetTask().BuildContext.IsSet())
257     Вызывает SkinnedAsset->FinishBuildInternal(*LocalAsyncTask->GetTask().BuildContext)
259     Вызывает LocalAsyncTask->GetTask().BuildContext.Reset()
262   Если (LocalAsyncTask->GetTask().AsyncTaskContext.IsSet())
264     Вызывает SkinnedAsset->FinishAsyncTaskInternal(*LocalAsyncTask->GetTask().AsyncTaskContext)
266     Вызывает LocalAsyncTask->GetTask().AsyncTaskContext.Reset()
270   Перебор — for (ISkinnedMeshComponent* Component : ObjectCacheScope.GetContext().GetSkinnedMeshComponents(SkinnedAsset))
272     Вызывает Component->PostAssetCompilation()
279   Если (!GExitPurge && !IsGarbageCollecting())
283     Объявляет — FPropertyChangedEvent EmptyPropertyChangedEvent(nullptr);
284     Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(SkinnedAsset, EmptyPropertyChangedEvent)
```

<a id="sym-1351974"></a>

## FSkinnedAssetCompilingManager::SchedulePendingCompilations

Source/Runtime/Engine/Private/SkinnedAssetCompiler.cpp, строка 289 · function

```
void FSkinnedAssetCompilingManager::SchedulePendingCompilations()
```

AST · строки 289–325

```
291 Объявляет — TArray<USkinnedAsset*> ReadyToSchedule;
292 Цикл — for (auto It = SkinnedAssetsWithPendingDependencies.CreateIterator(); It; ++It)
294   Если (USkinnedAsset* SkinnedAsset = It->Get())
296     Если (SkinnedAsset->HasAnyDependenciesCompiling())
298       Переходит к следующей итерации — continue;
300     Вызывает ReadyToSchedule.Emplace(SkinnedAsset)
302   Вызывает It.RemoveCurrent()
305 Если (ReadyToSchedule.Num() == 0)
307   Завершает вызов без значения
310 Перебор — for (USkinnedAsset* SkinnedAsset : ReadyToSchedule)
313   Вызывает check(SkinnedAsset->AsyncTask != nullptr && SkinnedAsset->AsyncTask->IsIdle())
314   Вызывает SkinnedAsset->AsyncTask->StartBackgroundTask( GetThreadPool(), GetBasePriority(SkinnedAsset), EQueuedWorkFlags::DoNotRunInsideBusyWait, SkinnedAsset->GetRequiredMemoryForCompile(), TEXT("SkinnedAsset") )
324 Вызывает AddSkinnedAssets(ReadyToSchedule)
```

<a id="sym-1351975"></a>

## FSkinnedAssetCompilingManager::IsAsyncCompilationAllowed

Source/Runtime/Engine/Private/SkinnedAssetCompiler.cpp, строка 327 · function

```
bool FSkinnedAssetCompilingManager::IsAsyncCompilationAllowed(USkinnedAsset * SkinnedAsset) const
```

Возвращает результат IsAsyncCompilationEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 327–330

```
329 Возвращает IsAsyncCompilationEnabled()
```

<a id="sym-1351976"></a>

## FSkinnedAssetCompilingManager::Get

Source/Runtime/Engine/Private/SkinnedAssetCompiler.cpp, строка 332 · function

```
FSkinnedAssetCompilingManager & FSkinnedAssetCompilingManager::Get()
```

Границы Ctags · строки 332–336

```
334 Объявляет — static FSkinnedAssetCompilingManager Singleton;
335 Возвращает Singleton
```

<a id="sym-1351977"></a>

## FSkinnedAssetCompilingManager::GetNumRemainingJobs

Source/Runtime/Engine/Private/SkinnedAssetCompiler.cpp, строка 338 · function

```
int32 FSkinnedAssetCompilingManager::GetNumRemainingJobs() const
```

AST · строки 338–341

```
340 Возвращает RegisteredSkinnedAsset.Num() + SkinnedAssetsWithPendingDependencies.Num()
```

<a id="sym-1351978"></a>

## FSkinnedAssetCompilingManager::AddSkinnedAssets

Source/Runtime/Engine/Private/SkinnedAssetCompiler.cpp, строка 343 · function

```
void FSkinnedAssetCompilingManager::AddSkinnedAssets(TArrayView<USkinnedAsset * const> InSkinnedAssets)
```

AST с фрагментами · строки 343–359

```
345 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSkinnedAssetCompilingManager::AddSkinnedAssets)
346 Вызывает check(IsInGameThread())
352 Перебор — for (USkinnedAsset* SkinnedAsset : InSkinnedAssets)
354   Вызывает check(SkinnedAsset->AsyncTask != nullptr)
355   Вызывает RegisteredSkinnedAsset.Emplace(SkinnedAsset)
358 Вызывает UpdateCompilationNotification()
```

<a id="sym-1351979"></a>

## FSkinnedAssetCompilingManager::AddSkinnedAssetsWithDependencies

Source/Runtime/Engine/Private/SkinnedAssetCompiler.cpp, строка 361 · function

```
void FSkinnedAssetCompilingManager::AddSkinnedAssetsWithDependencies(TArrayView<USkinnedAsset * const> InSkinnedAssets)
```

AST с фрагментами · строки 361–390

```
363 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSkinnedAssetCompilingManager::AddSkinnedAssets)
364 Вызывает check(IsInGameThread())
366 Перебор — for (USkinnedAsset* SkinnedAsset : InSkinnedAssets)
368   Перебор — for (USkinnedAsset* Dependency : SkinnedAsset->GetSkinnedAssetDependencies())
370     Если (Dependency)
372       Объявляет — TSet<TWeakObjectPtr<USkinnedAsset>>& ReverseLookup = ReverseDependencyLookup.FindOrAdd(Dependency);
373       Вызывает ReverseLookup.Add(SkinnedAsset)
377   Вызывает check(SkinnedAsset->AsyncTask != nullptr)
378   Если (SkinnedAsset->AsyncTask->IsIdle())
381     Вызывает SkinnedAssetsWithPendingDependencies.Add(SkinnedAsset)
383   Иначе
385     Вызывает RegisteredSkinnedAsset.Emplace(SkinnedAsset)
389 Вызывает UpdateCompilationNotification()
```

<a id="sym-1351980"></a>

## FSkinnedAssetCompilingManager::FinishCompilation

Source/Runtime/Engine/Private/SkinnedAssetCompiler.cpp, строка 394 · function

```
void FSkinnedAssetCompilingManager::FinishCompilation(TArrayView<USkinnedAsset * const> InSkinnedAssets,const FFinishCompilationOptions & Options)
```

AST · строки 394–518

```
396 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSkinnedAssetCompilingManager::FinishCompilation)
399 Если (!Options.bIncludeDependentAssets && Algo::NoneOf(InSkinnedAssets, &USkinnedAsset::IsCompiling))
401   Завершает вызов без значения
404 Вызывает check(IsInGameThread())
406 Объявляет — TArray<USkinnedAsset*> PendingSkinnedAssets, NextPendingSkinnedAssets;
407 Вызывает PendingSkinnedAssets.Reserve(InSkinnedAssets.Num())
409 Объявляет — auto FilterIntoPendingLists = [this, &PendingSkinnedAssets, &NextPendingSkinnedAssets, &Options] (TArrayView<USkinnedAsset* const> Assets) { PendingSkinnedAssets.SetNum(0, EAllowShrinking::No); NextPendingSkinnedAssets.SetNum(0, EAllowShrinking::No); for (USkinnedAsset* SkinnedAsset : Assets) { if (RegisteredSkinnedAsset.Contains(SkinnedAsset)) { PendingSkinnedAssets.AddUnique(SkinnedAsset); } else if (SkinnedAssetsWithPendingDependencies.Contains(SkinnedAsset)) { // Add it to the next wave of meshes to finish NextPendingSkinnedAssets.AddUnique(SkinnedAsset); } if (Options.bIncludeDependentAssets) { // If we're stalling on the mesh compilation because we're about to edit the mesh, we have to stall on any // compiling mesh that depends on us as well, to make sure we don't write to the mesh while it's being read if (TSet<TWeakObjectPtr<USkinnedAsset>>* ReverseLookup = ReverseDependencyLookup.Find(SkinnedAsset)) { for (TWeakObjectPtr<USkinnedAsset>& ReverseDependency : *ReverseLookup) { if (USkinnedAsset* Dependent = ReverseDependency.Get()) { NextPendingSkinnedAssets.AddUnique(Dependent); } } } } } // Recursively filter in all dependencies for (int32 NextPendingIndex = 0; NextPendingIndex < NextPendingSkinnedAssets.Num(); ++NextPendingIndex) { USkinnedAsset* SkinnedAsset = NextPendingSkinnedAssets[NextPendingIndex]; for (USkinnedAsset* Dependency : SkinnedAsset->GetSkinnedAssetDependencies()) { if (RegisteredSkinnedAsset.Contains(Dependency)) { PendingSkinnedAssets.AddUnique(Dependency); } else if (SkinnedAssetsWithPendingDependencies.Contains(Dependency)) { NextPendingSkinnedAssets.AddUnique(Dependency); } } } if (PendingSkinnedAssets.Num() == 0 && NextPendingSkinnedAssets.Num() > 0) { PendingSkinnedAssets = MoveTemp(NextPendingSkinnedAssets); } };
467 Объявляет — bool bFinishedAny = false;
468 Вызывает FilterIntoPendingLists(InSkinnedAssets)
469 Цикл с условием — while (PendingSkinnedAssets.Num())
471   Операция — class FCompilableSkinnedAsset : public AsyncCompilationHelpers::TCompilableAsyncTask<FSkinnedAssetAsyncBuildTask> { public: FCompilableSkinnedAsset(USkinnedAsset* InSkinnedAsset) : SkinnedAsset(InSkinnedAsset) { } FSkinnedAssetAsyncBuildTask* GetAsyncTask() override { return SkinnedAsset->AsyncTask.Get(); } TStrongObjectPtr<USkinnedAsset> SkinnedAsset; FName GetName() override { return SkinnedAsset->GetFName(); } }
488   Объявляет — TArray<FCompilableSkinnedAsset> CompilableSkinnedAsset(PendingSkinnedAssets);
490   Объявляет — FObjectCacheContextScope ObjectCacheScope;
491   Вызывает AsyncCompilationHelpers::FinishCompilation( [&CompilableSkinnedAsset](int32 Index) -> AsyncCompilationHelpers::ICompilable& { return CompilableSkinnedAsset[Index]; }, CompilableSkinnedAsset.Num(), LOCTEXT("SkinnedAssets", "Skinned Assets"), LogSkinnedAsset, [this](AsyncCompilationHelpers::ICompilable* Object) { USkinnedAsset* SkinnedAsset = static_cast<FCompilableSkinnedAsset*>(Object)->SkinnedAsset.Get(); PostCompilation(SkinnedAsset); RegisteredSkinnedAsset.Remove(SkinnedAsset); } )
504   Вызывает PostCompilation(PendingSkinnedAssets)
506   Объявляет — TArray<USkinnedAsset*> Temp = MoveTemp(NextPendingSkinnedAssets);
507   Вызывает FilterIntoPendingLists(Temp)
508   Записывает в bFinishedAny значение true
512 Вызывает check(NextPendingSkinnedAssets.Num() == 0)
514 Если (bFinishedAny)
516   Вызывает UpdateCompilationNotification()
```

<a id="sym-1351981"></a>

## FSkinnedAssetCompilingManager::FinishCompilation::__anonb9c8bb7f0402

Source/Runtime/Engine/Private/SkinnedAssetCompiler.cpp, строка 411 · function

```
FSkinnedAssetCompilingManager::FinishCompilation::__anonb9c8bb7f0402(TArrayView<USkinnedAsset* const> Assets)
```

Лямбда AST · строки 411–465

```
410 Захват лямбды — [this, &PendingSkinnedAssets, &NextPendingSkinnedAssets, &Options]
412 Вызывает PendingSkinnedAssets.SetNum(0, EAllowShrinking::No)
413 Вызывает NextPendingSkinnedAssets.SetNum(0, EAllowShrinking::No)
415 Перебор — for (USkinnedAsset* SkinnedAsset : Assets)
417   Если (RegisteredSkinnedAsset.Contains(SkinnedAsset))
419     Вызывает PendingSkinnedAssets.AddUnique(SkinnedAsset)
421   Иначе
421     Если (SkinnedAssetsWithPendingDependencies.Contains(SkinnedAsset))
424       Вызывает NextPendingSkinnedAssets.AddUnique(SkinnedAsset)
427   Если (Options.bIncludeDependentAssets)
431     Если (TSet<TWeakObjectPtr<USkinnedAsset>>* ReverseLookup = ReverseDependencyLookup.Find(SkinnedAsset))
433       Перебор — for (TWeakObjectPtr<USkinnedAsset>& ReverseDependency : *ReverseLookup)
435         Если (USkinnedAsset* Dependent = ReverseDependency.Get())
437           Вызывает NextPendingSkinnedAssets.AddUnique(Dependent)
445 Цикл — for (int32 NextPendingIndex = 0; NextPendingIndex < NextPendingSkinnedAssets.Num(); ++NextPendingIndex)
447   Объявляет — USkinnedAsset* SkinnedAsset = NextPendingSkinnedAssets[NextPendingIndex];
448   Перебор — for (USkinnedAsset* Dependency : SkinnedAsset->GetSkinnedAssetDependencies())
450     Если (RegisteredSkinnedAsset.Contains(Dependency))
452       Вызывает PendingSkinnedAssets.AddUnique(Dependency)
454     Иначе
454       Если (SkinnedAssetsWithPendingDependencies.Contains(Dependency))
456         Вызывает NextPendingSkinnedAssets.AddUnique(Dependency)
461 Если (PendingSkinnedAssets.Num() == 0 && NextPendingSkinnedAssets.Num() > 0)
463   Записывает в PendingSkinnedAssets значение MoveTemp(NextPendingSkinnedAssets)
```

<a id="sym-1351982"></a>

## FSkinnedAssetCompilingManager::FinishCompilation::FCompilableSkinnedAsset::FCompilableSkinnedAsset

Source/Runtime/Engine/Private/SkinnedAssetCompiler.cpp, строка 474 · function

```
FSkinnedAssetCompilingManager::FinishCompilation::FCompilableSkinnedAsset::FCompilableSkinnedAsset(USkinnedAsset * InSkinnedAsset)
```

AST · строки 474–477

```
475 Инициализирует — : SkinnedAsset(InSkinnedAsset)
476 Пустое тело функции.
```

<a id="sym-1351983"></a>

## FSkinnedAssetCompilingManager::FinishCompilation::FCompilableSkinnedAsset::GetAsyncTask

Source/Runtime/Engine/Private/SkinnedAssetCompiler.cpp, строка 479 · function

```
FSkinnedAssetAsyncBuildTask * FSkinnedAssetCompilingManager::FinishCompilation::FCompilableSkinnedAsset::GetAsyncTask()
```

Возвращает результат SkinnedAsset->AsyncTask.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 479–482

```
481 Возвращает SkinnedAsset->AsyncTask.Get()
```

<a id="sym-1351984"></a>

## FSkinnedAssetCompilingManager::FinishCompilation::FCompilableSkinnedAsset::GetName

Source/Runtime/Engine/Private/SkinnedAssetCompiler.cpp, строка 485 · function

```
FName FSkinnedAssetCompilingManager::FinishCompilation::FCompilableSkinnedAsset::GetName()
```

Возвращает результат SkinnedAsset->GetFName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 485–485

```
485 Возвращает SkinnedAsset->GetFName()
```

<a id="sym-1351985"></a>

## FSkinnedAssetCompilingManager::FinishCompilation::__anonb9c8bb7f0502

Source/Runtime/Engine/Private/SkinnedAssetCompiler.cpp, строка 492 · function

```
AsyncCompilationHelpers::ICompilable & FSkinnedAssetCompilingManager::FinishCompilation::__anonb9c8bb7f0502(int32 Index)
```

Лямбда AST · строки 492–492

```
492 Захват лямбды — [&CompilableSkinnedAsset]
492 Возвращает CompilableSkinnedAsset[Index]
```

<a id="sym-1351986"></a>

## FSkinnedAssetCompilingManager::FinishCompilation::__anonb9c8bb7f0602

Source/Runtime/Engine/Private/SkinnedAssetCompiler.cpp, строка 497 · function

```
FSkinnedAssetCompilingManager::FinishCompilation::__anonb9c8bb7f0602(AsyncCompilationHelpers::ICompilable* Object)
```

Лямбда AST · строки 497–501

```
496 Захват лямбды — [this]
498 Объявляет — USkinnedAsset* SkinnedAsset = static_cast<FCompilableSkinnedAsset*>(Object)->SkinnedAsset.Get();
499 Вызывает PostCompilation(SkinnedAsset)
500 Вызывает RegisteredSkinnedAsset.Remove(SkinnedAsset)
```

<a id="sym-1351987"></a>

## FSkinnedAssetCompilingManager::FinishCompilationsForGame

Source/Runtime/Engine/Private/SkinnedAssetCompiler.cpp, строка 520 · function

```
void FSkinnedAssetCompilingManager::FinishCompilationsForGame()
```

AST · строки 520–523

```
521 Пустое тело функции.
```

<a id="sym-1351988"></a>

## FSkinnedAssetCompilingManager::FinishAllCompilation

Source/Runtime/Engine/Private/SkinnedAssetCompiler.cpp, строка 525 · function

```
void FSkinnedAssetCompilingManager::FinishAllCompilation()
```

AST с фрагментами · строки 525–554

```
527 Вызывает check(IsInGameThread())
528 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSkinnedAssetCompilingManager::FinishAllCompilation)
530 Если (GetNumRemainingJobs())
532   Объявляет — TArray<USkinnedAsset*> PendingSkinnedAssets;
533   Вызывает PendingSkinnedAssets.Reserve(GetNumRemainingJobs())
535   Объявляет — auto CollectAllValid = [&PendingSkinnedAssets](TSet<TWeakObjectPtr<USkinnedAsset>>& Set) { for (TWeakObjectPtr<USkinnedAsset>& SkinnedAsset : Set) { if (SkinnedAsset.IsValid()) { PendingSkinnedAssets.Add(SkinnedAsset.Get()); } } };
546   Вызывает CollectAllValid(RegisteredSkinnedAsset)
547   Вызывает CollectAllValid(SkinnedAssetsWithPendingDependencies)
549   Если (!PendingSkinnedAssets.IsEmpty())
551     Вызывает FinishCompilation(PendingSkinnedAssets)
```

<a id="sym-1351989"></a>

## FSkinnedAssetCompilingManager::FinishAllCompilation::__anonb9c8bb7f0702

Source/Runtime/Engine/Private/SkinnedAssetCompiler.cpp, строка 536 · function

```
FSkinnedAssetCompilingManager::FinishAllCompilation::__anonb9c8bb7f0702(TSet<TWeakObjectPtr<USkinnedAsset>>& Set)
```

Лямбда AST · строки 536–544

```
535 Захват лямбды — [&PendingSkinnedAssets]
537 Перебор — for (TWeakObjectPtr<USkinnedAsset>& SkinnedAsset : Set)
539   Если (SkinnedAsset.IsValid())
541     Вызывает PendingSkinnedAssets.Add(SkinnedAsset.Get())
```

<a id="sym-1351990"></a>

## FSkinnedAssetCompilingManager::FinishCompilationForObjects

Source/Runtime/Engine/Private/SkinnedAssetCompiler.cpp, строка 556 · function

```
void FSkinnedAssetCompilingManager::FinishCompilationForObjects(TArrayView<UObject * const> InObjects)
```

AST · строки 556–582

```
558 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSkinnedAssetCompilingManager::FinishCompilationForObjects)
560 Объявляет — TSet<USkinnedAsset*> SkinnedAssets;
561 Перебор — for (UObject* Object : InObjects)
563   Если (USkinnedAsset* SkinnedAsset = Cast<USkinnedAsset>(Object))
565     Вызывает SkinnedAssets.Add(SkinnedAsset)
567   Иначе
567     Если (USkinnedMeshComponent* SkinnedMeshComponent = Cast<USkinnedMeshComponent>(Object))
569       Если (SkinnedMeshComponent->GetSkinnedAsset())
571         Вызывает SkinnedAssets.Add(SkinnedMeshComponent->GetSkinnedAsset())
576 Если (SkinnedAssets.Num())
578   Объявляет — FFinishCompilationOptions Options;
579   Записывает в Options.bIncludeDependentAssets значение true
580   Вызывает FinishCompilation(SkinnedAssets.Array(), Options)
```

<a id="sym-1351991"></a>

## FSkinnedAssetCompilingManager::Reschedule

Source/Runtime/Engine/Private/SkinnedAssetCompiler.cpp, строка 584 · function

```
void FSkinnedAssetCompilingManager::Reschedule()
```

AST · строки 584–587

```
585 Пустое тело функции.
```

<a id="sym-1351992"></a>

## FSkinnedAssetCompilingManager::ProcessSkinnedAssets

Source/Runtime/Engine/Private/SkinnedAssetCompiler.cpp, строка 589 · function

```
void FSkinnedAssetCompilingManager::ProcessSkinnedAssets(bool bLimitExecutionTime,int32 MinBatchSize)
```

AST · строки 589–641

```
591 Объявляет — using namespace SkinnedAssetCompilingManagerImpl;
592 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSkinnedAssetCompilingManager::ProcessSkinnedAssets)
593 Объявляет — const int32 NumRemainingMeshes = GetNumRemainingJobs();
595 Объявляет — const int32 MaxMeshUpdatesPerFrame = bLimitExecutionTime ? FMath::Max(64, NumRemainingMeshes / 10) : INT32_MAX;
597 Объявляет — FObjectCacheContextScope ObjectCacheScope;
598 Если (NumRemainingMeshes && NumRemainingMeshes >= MinBatchSize)
600   Объявляет — TSet<USkinnedAsset*> SkinnedAssetsToProcess;
601   Перебор — for (TWeakObjectPtr<USkinnedAsset>& SkinnedAsset : RegisteredSkinnedAsset)
603     Если (SkinnedAsset.IsValid())
605       Вызывает SkinnedAssetsToProcess.Add(SkinnedAsset.Get())
610   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ProcessFinishedSkinnedAssets)
612   Объявляет — const double TickStartTime = FPlatformTime::Seconds();
614   Объявляет — TSet<TWeakObjectPtr<USkinnedAsset>> SkinnedAssetsToPostpone;
615   Объявляет — TArray<USkinnedAsset*> ProcessedSkinnedAssets;
616   Если (SkinnedAssetsToProcess.Num())
618     Перебор — for (USkinnedAsset* SkinnedAsset : SkinnedAssetsToProcess)
620       Объявляет — const bool bHasMeshUpdateLeft = ProcessedSkinnedAssets.Num() <= MaxMeshUpdatesPerFrame;
621       Если (bHasMeshUpdateLeft && SkinnedAsset->IsAsyncTaskComplete())
623         Вызывает PostCompilation(SkinnedAsset)
624         Вызывает ProcessedSkinnedAssets.Add(SkinnedAsset)
626       Иначе
628         Вызывает SkinnedAssetsToPostpone.Emplace(SkinnedAsset)
633   Записывает в RegisteredSkinnedAsset значение MoveTemp(SkinnedAssetsToPostpone)
635   Если (ProcessedSkinnedAssets.Num())
637     Вызывает PostCompilation(ProcessedSkinnedAssets)
```

<a id="sym-1351993"></a>

## FSkinnedAssetCompilingManager::ProcessAsyncTasks

Source/Runtime/Engine/Private/SkinnedAssetCompiler.cpp, строка 643 · function

```
void FSkinnedAssetCompilingManager::ProcessAsyncTasks(bool bLimitExecutionTime)
```

AST · строки 643–653

```
645 Объявляет — FObjectCacheContextScope ObjectCacheScope;
646 Вызывает FinishCompilationsForGame()
648 Вызывает Reschedule()
650 Вызывает ProcessSkinnedAssets(bLimitExecutionTime)
652 Вызывает UpdateCompilationNotification()
```

<a id="sym-1351994"></a>

## FSkinnedAssetCompilingManager::OnPostReachabilityAnalysis

Source/Runtime/Engine/Private/SkinnedAssetCompiler.cpp, строка 655 · function

```
void FSkinnedAssetCompilingManager::OnPostReachabilityAnalysis()
```

AST · строки 655–693

```
657 Если (GetNumRemainingJobs())
659   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSkinnedAssetCompilingManager::CancelUnreachableMeshes)
661   Объявляет — TArray<USkinnedAsset*> PendingSkinnedMeshes;
662   Вызывает PendingSkinnedMeshes.Reserve(GetNumRemainingJobs())
664   Объявляет — auto CancelOrCollectUnreachable = [&PendingSkinnedMeshes](TSet<TWeakObjectPtr<USkinnedAsset>>& Set) { for (auto Iterator = Set.CreateIterator(); Iterator; ++Iterator) { USkinnedAsset* SkinnedMesh = Iterator->GetEvenIfUnreachable(); if (SkinnedMesh && SkinnedMesh->IsUnreachable()) { UE_LOGF(LogSkinnedAsset, Verbose, "Cancelling skinned mesh %ls async compilation because it's being garbage collected", *SkinnedMesh->GetName()); if (SkinnedMesh->TryCancelAsyncTasks()) { Iterator.RemoveCurrent(); } else { PendingSkinnedMeshes.Add(SkinnedMesh); } } } };
685   Вызывает CancelOrCollectUnreachable(RegisteredSkinnedAsset)
686   Вызывает CancelOrCollectUnreachable(SkinnedAssetsWithPendingDependencies)
688   Если (!PendingSkinnedMeshes.IsEmpty())
690     Вызывает FinishCompilation(PendingSkinnedMeshes)
```

<a id="sym-1351995"></a>

## FSkinnedAssetCompilingManager::OnPostReachabilityAnalysis::__anonb9c8bb7f0802

Source/Runtime/Engine/Private/SkinnedAssetCompiler.cpp, строка 665 · function

```
FSkinnedAssetCompilingManager::OnPostReachabilityAnalysis::__anonb9c8bb7f0802(TSet<TWeakObjectPtr<USkinnedAsset>>& Set)
```

Лямбда AST · строки 665–683

```
664 Захват лямбды — [&PendingSkinnedMeshes]
666 Цикл — for (auto Iterator = Set.CreateIterator(); Iterator; ++Iterator)
668   Объявляет — USkinnedAsset* SkinnedMesh = Iterator->GetEvenIfUnreachable();
669   Если (SkinnedMesh && SkinnedMesh->IsUnreachable())
671     Вызывает UE_LOGF(LogSkinnedAsset, Verbose, "Cancelling skinned mesh %ls async compilation because it's being garbage collected", *SkinnedMesh->GetName())
673     Если (SkinnedMesh->TryCancelAsyncTasks())
675       Вызывает Iterator.RemoveCurrent()
677     Иначе
679       Вызывает PendingSkinnedMeshes.Add(SkinnedMesh)
```

<a id="sym-1351996"></a>

## FSkinnedAssetCompilingManager::OnPreGarbageCollect

Source/Runtime/Engine/Private/SkinnedAssetCompiler.cpp, строка 695 · function

```
void FSkinnedAssetCompilingManager::OnPreGarbageCollect()
```

Передаёт управление FinishAllCompilation без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 695–698

```
697 Вызывает FinishAllCompilation()
```

<a id="sym-1351997"></a>

## FSkinnedMeshSceneProxyDesc::FSkinnedMeshSceneProxyDesc

Source/Runtime/Engine/Private/SkinnedMeshSceneProxyDesc.cpp, строка 26 · function

```
FSkinnedMeshSceneProxyDesc::FSkinnedMeshSceneProxyDesc(const USkinnedMeshComponent * Component)
```

Передаёт управление InitializeFromSkinnedMeshComponent с аргументами Component. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает InitializeFromSkinnedMeshComponent(Component)
```

<a id="sym-1351998"></a>

## FSkinnedMeshSceneProxyDesc::InitializeFromSkinnedMeshComponent

Source/Runtime/Engine/Private/SkinnedMeshSceneProxyDesc.cpp, строка 31 · function

```
void FSkinnedMeshSceneProxyDesc::InitializeFromSkinnedMeshComponent(const USkinnedMeshComponent * InComponent)
```

AST · строки 31–86

```
33 Вызывает InitializeFromPrimitiveComponent(InComponent)
34 Записывает в bForceWireframe значение InComponent->bForceWireframe
35 Записывает в bCanHighlightSelectedSections значение InComponent->bCanHighlightSelectedSections
36 Записывает в bRenderStatic значение InComponent->bRenderStatic
37 Записывает в bPerBoneMotionBlur значение InComponent->bPerBoneMotionBlur
38 Записывает в bCastCapsuleDirectShadow значение InComponent->bCastCapsuleDirectShadow
39 Записывает в bCastCapsuleIndirectShadow значение InComponent->bCastCapsuleIndirectShadow
40 Записывает в bAllowAlwaysVisible значение InComponent->VisibilityBasedAnimTickOption != EVisibilityBasedAnimTickOption::OnlyTickPoseWhenRendered
41 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
42   Записывает в bDrawDebugSkeleton значение InComponent->ShouldDrawDebugSkeleton()
44 Записывает в bCPUSkinning значение InComponent->ShouldCPUSkin()
45 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
46   Записывает в DebugDrawColor значение InComponent->GetDebugDrawColor()
48 Ветка препроцессора — #if WITH_EDITORONLY_DATA
49   Записывает в bClothPainting значение InComponent->IsA<UDebugSkelMeshComponent>()
51 Если (GetScene())
53   Записывает в MaterialRelevance значение InComponent->GetMaterialRelevance(GetScene()->GetShaderPlatform())
55 Записывает в StreamingDistanceMultiplier значение InComponent->StreamingDistanceMultiplier
56 Записывает в NanitePixelProgrammableDistance значение InComponent->NanitePixelProgrammableDistance
57 Записывает в WorldPositionOffsetDisableDistance значение InComponent->WorldPositionOffsetDisableDistance
58 Записывает в bEvaluateWorldPositionOffset значение InComponent->EvaluateWorldPositionOffset()
59 Записывает в bDisallowNanite значение InComponent->IsDisallowNanite()
60 Записывает в bForceDisableNanite значение InComponent->IsForceDisableNanite()
61 Записывает в CapsuleIndirectShadowMinVisibility значение InComponent->CapsuleIndirectShadowMinVisibility
62 Записывает в OverlayMaterialMaxDrawDistance значение InComponent->GetOverlayMaterialMaxDrawDistance()
63 Записывает в PredictedLODLevel значение InComponent->GetPredictedLODLevel()
64 Записывает в MinLODLevel значение InComponent->ComputeMinLOD()
65 Объявляет — const ILODSyncInterface* LODInterface = InComponent;
66 Записывает в ForceStreamedLOD значение LODInterface->GetForceStreamedLOD()
67 Записывает в MaxDistanceFactor значение InComponent->MaxDistanceFactor
68 Записывает в ComponentScale значение InComponent->GetComponentScale()
69 Записывает в LODInfo значение InComponent->LODInfo
70 Записывает в MeshObject значение InComponent->MeshObject
71 Записывает в PreviousMeshObject значение InComponent->PreviousMeshObject
72 Записывает в SkinnedAsset значение InComponent->GetSkinnedAsset()
73 Записывает в PhysicsAsset значение InComponent->GetPhysicsAsset()
74 Записывает в OverlayMaterial значение InComponent->GetOverlayMaterial()
75 Вызывает InComponent->GetMaterialSlotsOverlayMaterial(MaterialSlotsOverlayMaterial)
76 Записывает в MeshDeformerInstances значение &InComponent->GetMeshDeformerInstances()
77 Записывает в OverrideMaterials значение InComponent->OverrideMaterials
78 Записывает в SkinCacheUsage значение InComponent->SkinCacheUsage
79 Ветка препроцессора — #if WITH_EDITOR
80   Записывает в SectionIndexPreview значение InComponent->GetSectionPreview()
81   Записывает в MaterialIndexPreview значение InComponent->GetMaterialPreview()
82   Записывает в SelectedEditorSection значение InComponent->GetSelectedEditorSection()
83   Записывает в SelectedEditorMaterial значение InComponent->GetSelectedEditorMaterial()
85 Записывает в bSortTriangles значение InComponent->bSortTriangles
```

<a id="sym-1351999"></a>

## FSkinnedMeshSceneProxyDesc::GetSkinnedAsset

Source/Runtime/Engine/Private/SkinnedMeshSceneProxyDesc.cpp, строка 88 · function

```
USkinnedAsset * FSkinnedMeshSceneProxyDesc::GetSkinnedAsset() const
```

AST · строки 88–91

```
90 Возвращает SkinnedAsset
```

<a id="sym-1352000"></a>

## FSkinnedMeshSceneProxyDesc::GetPhysicsAsset

Source/Runtime/Engine/Private/SkinnedMeshSceneProxyDesc.cpp, строка 93 · function

```
UPhysicsAsset * FSkinnedMeshSceneProxyDesc::GetPhysicsAsset() const
```

AST · строки 93–96

```
95 Возвращает PhysicsAsset
```

