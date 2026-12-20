# Записи 271001–272000

[По модулям](README.md) · [Предыдущий том](symbols-0271.md) · [Следующий том](symbols-0273.md)

<a id="sym-271001"></a>

## UCharacterMoverComponent::IsFalling

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/CharacterMoverComponent.cpp, строка 84 · function

```
bool UCharacterMoverComponent::IsFalling() const
```

Возвращает результат HasGameplayTag с аргументами Mover_IsFalling, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает HasGameplayTag(Mover_IsFalling, true)
```

<a id="sym-271002"></a>

## UCharacterMoverComponent::IsAirborne

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/CharacterMoverComponent.cpp, строка 89 · function

```
bool UCharacterMoverComponent::IsAirborne() const
```

Возвращает результат HasGameplayTag с аргументами Mover_IsInAir, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает HasGameplayTag(Mover_IsInAir, true)
```

<a id="sym-271003"></a>

## UCharacterMoverComponent::IsOnGround

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/CharacterMoverComponent.cpp, строка 94 · function

```
bool UCharacterMoverComponent::IsOnGround() const
```

Возвращает результат HasGameplayTag с аргументами Mover_IsOnGround, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает HasGameplayTag(Mover_IsOnGround, true)
```

<a id="sym-271004"></a>

## UCharacterMoverComponent::IsSwimming

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/CharacterMoverComponent.cpp, строка 99 · function

```
bool UCharacterMoverComponent::IsSwimming() const
```

Возвращает результат HasGameplayTag с аргументами Mover_IsSwimming, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает HasGameplayTag(Mover_IsSwimming, true)
```

<a id="sym-271005"></a>

## UCharacterMoverComponent::IsSlopeSliding

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/CharacterMoverComponent.cpp, строка 104 · function

```
bool UCharacterMoverComponent::IsSlopeSliding() const
```

AST · строки 104–117

```
106 Если (IsAirborne())
108   Объявляет — FFloorCheckResult HitResult;
109   Объявляет — const UMoverBlackboard* MoverBlackboard = GetSimBlackboard();
110   Если (MoverBlackboard && MoverBlackboard->TryGet(CommonBlackboard::LastFloorResult, HitResult))
112     Возвращает HitResult.bBlockingHit && !HitResult.bWalkableFloor
116 Возвращает false
```

<a id="sym-271006"></a>

## UCharacterMoverComponent::CanActorJump

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/CharacterMoverComponent.cpp, строка 119 · function

```
bool UCharacterMoverComponent::CanActorJump() const
```

Возвращает результат IsOnGround без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает IsOnGround()
```

<a id="sym-271007"></a>

## UCharacterMoverComponent::Jump

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/CharacterMoverComponent.cpp, строка 124 · function

```
bool UCharacterMoverComponent::Jump()
```

AST · строки 124–137

```
126 Если (const UCommonLegacyMovementSettings* CommonSettings = FindSharedSettings<UCommonLegacyMovementSettings>())
128   Объявляет — TSharedPtr<FJumpImpulseEffect> JumpMove = MakeShared<FJumpImpulseEffect>();
129   Записывает в JumpMove->UpwardsSpeed значение CommonSettings->JumpUpwardsSpeed
131   Вызывает QueueInstantMovementEffect(JumpMove)
133   Возвращает true
136 Возвращает false
```

<a id="sym-271008"></a>

## UCharacterMoverComponent::CanCrouch

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/CharacterMoverComponent.cpp, строка 139 · function

```
bool UCharacterMoverComponent::CanCrouch()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 139–142

```
141 Возвращает true
```

<a id="sym-271009"></a>

## UCharacterMoverComponent::Crouch

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/CharacterMoverComponent.cpp, строка 144 · function

```
void UCharacterMoverComponent::Crouch()
```

AST · строки 144–150

```
146 Если (CanCrouch())
148   Записывает в bWantsToCrouch значение true
```

<a id="sym-271010"></a>

## UCharacterMoverComponent::UnCrouch

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/CharacterMoverComponent.cpp, строка 152 · function

```
void UCharacterMoverComponent::UnCrouch()
```

Выполняет присваивание bWantsToCrouch из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 152–155

```
154 Записывает в bWantsToCrouch значение false
```

<a id="sym-271011"></a>

## UCharacterMoverComponent::OnMoverPreSimulationTick

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/CharacterMoverComponent.cpp, строка 157 · function

```
void UCharacterMoverComponent::OnMoverPreSimulationTick(const FMoverTimeStep & TimeStep,const FMoverInputCmdContext & InputCmd)
```

AST · строки 157–213

```
159 Если (bHandleJump)
161   Объявляет — const FCharacterDefaultInputs* CharacterInputs = InputCmd.InputCollection.FindDataByType<FCharacterDefaultInputs>();
162   Если (CharacterInputs && CharacterInputs->bIsJumpJustPressed && CanActorJump())
164     Вызывает Jump()
168 Если (bHandleStanceChanges)
170   Объявляет — const FStanceModifier* StanceModifier = static_cast<const FStanceModifier*>(FindMovementModifier(StanceModifierHandle));
172   Если (!StanceModifier)
174     Записывает в StanceModifier значение FindMovementModifierByType<FStanceModifier>()
177   Объявляет — EStanceMode OldActiveStance = EStanceMode::Invalid;
178   Если (StanceModifier)
180     Записывает в OldActiveStance значение StanceModifier->ActiveStance
183   Объявляет — const bool bIsCrouching = HasGameplayTag(Mover_IsCrouching, true);
184   Если (bIsCrouching && (!bWantsToCrouch || !CanCrouch()))
186     Если (StanceModifier && StanceModifier->CanExpand(this))
188       Вызывает CancelModifierFromHandle(StanceModifier->GetHandle())
189       Вызывает StanceModifierHandle.Invalidate()
191       Записывает в StanceModifier значение nullptr
194   Иначе
194     Если (!bIsCrouching && bWantsToCrouch && CanCrouch())
196       Объявляет — TSharedPtr<FStanceModifier> NewStanceModifier = MakeShared<FStanceModifier>();
197       Записывает в StanceModifierHandle значение QueueMovementModifier(NewStanceModifier)
199       Записывает в StanceModifier значение NewStanceModifier.Get()
202   Объявляет — EStanceMode NewActiveStance = EStanceMode::Invalid;
203   Если (StanceModifier)
205     Записывает в NewActiveStance значение StanceModifier->ActiveStance
208   Если (OldActiveStance != NewActiveStance)
210     Вызывает OnStanceChanged.Broadcast(OldActiveStance, NewActiveStance)
```

<a id="sym-271012"></a>

## UCharacterMoverComponent::OnMoverPostFinalize

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/CharacterMoverComponent.cpp, строка 215 · function

```
void UCharacterMoverComponent::OnMoverPostFinalize(const FMoverSyncState & SyncState,const FMoverAuxStateContext & AuxState)
```

AST · строки 215–218

```
217 Вызывает UpdateSyncedMontageState(GetLastTimeStep(), SyncState, AuxState)
```

<a id="sym-271013"></a>

## UCharacterMoverComponent::OnHandlerSettingChanged

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/CharacterMoverComponent.cpp, строка 220 · function

```
void UCharacterMoverComponent::OnHandlerSettingChanged()
```

AST · строки 220–232

```
222 Объявляет — const bool bIsHandlingAnySettings = bHandleJump || bHandleStanceChanges;
224 Если (bIsHandlingAnySettings)
226   Вызывает OnPreSimulationTick.AddUniqueDynamic(this, &UCharacterMoverComponent::OnMoverPreSimulationTick)
228 Иначе
230   Вызывает OnPreSimulationTick.RemoveDynamic(this, &UCharacterMoverComponent::OnMoverPreSimulationTick)
```

<a id="sym-271014"></a>

## UCharacterMoverComponent::UpdateSyncedMontageState

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/CharacterMoverComponent.cpp, строка 234 · function

```
void UCharacterMoverComponent::UpdateSyncedMontageState(const FMoverTimeStep & TimeStep,const FMoverSyncState & SyncState,const FMoverAuxStateContext & AuxState)
```

AST · строки 234–331

```
236 Если (GetOwnerRole() == ROLE_SimulatedProxy)
238   Объявляет — const FLayeredMove_MontageStateProvider* MontageStateProvider = static_cast<const FLayeredMove_MontageStateProvider*>(SyncState.LayeredMoves.FindActiveMove(FLayeredMove_MontageStateProvider::StaticStruct()));
240   Объявляет — bool bShouldStopSyncedMontage = false;
241   Объявляет — bool bShouldStartNewMontage = false;
242   Объявляет — FMoverAnimMontageState NewMontageState;
244   Если (SyncedMontageState.Montage)
246     Если (MontageStateProvider)
248       Записывает в NewMontageState значение MontageStateProvider->GetMontageState()
250       Если (NewMontageState.Montage != SyncedMontageState.Montage)
252         Записывает в bShouldStartNewMontage значение true
253         Записывает в bShouldStopSyncedMontage значение true
255       Иначе
258         Объявляет — const USkeletalMeshComponent* MeshComp = Cast<USkeletalMeshComponent>(GetPrimaryVisualComponent());
259         Если (UAnimInstance* MeshAnimInstance = MeshComp ? MeshComp->GetAnimInstance() : nullptr)
261           Объявляет — const float LocalMontagePos = MeshAnimInstance->Montage_GetPosition(SyncedMontageState.Montage);
263           Объявляет — const float MontagePosError = NewMontageState.CurrentPosition - LocalMontagePos;
265           Объявляет — constexpr float MaxDriftCorrectionPct = 0.1f;
266           Объявляет — constexpr float DriftSecsForMaxCorrection = 0.010f;
268           Объявляет — const float CorrectivePlayRate = NewMontageState.PlayRate + (MaxDriftCorrectionPct * (FMath::Clamp(MontagePosError, -DriftSecsForMaxCorrection, DriftSecsForMaxCorrection) / DriftSecsForMaxCorrection));
270           Вызывает MeshAnimInstance->Montage_SetPlayRate(SyncedMontageState.Montage, CorrectivePlayRate)
272           Ветка препроцессора — #if !UE_BUILD_SHIPPING
273             Вызывает UE_CLOG(CVarLogSimProxyMontageReplication->GetBool(), LogMover, Log, TEXT("Mover SP montage continued (SimF %i SimT: %.3f) LocalMontagePos %.3f (Drift %.3f) => corrective playrate: %.2f"), TimeStep.ServerFrame, TimeStep.BaseSimTimeMs, LocalMontagePos, MontagePosError, CorrectivePlayRate)
279     Иначе
281       Записывает в bShouldStopSyncedMontage значение true
284   Иначе
286     Если (MontageStateProvider)
289       Записывает в NewMontageState значение MontageStateProvider->GetMontageState()
290       Записывает в bShouldStartNewMontage значение true
294   Если (bShouldStopSyncedMontage || bShouldStartNewMontage)
296     Объявляет — const USkeletalMeshComponent* MeshComp = Cast<USkeletalMeshComponent>(GetPrimaryVisualComponent());
297     Объявляет — UAnimInstance* MeshAnimInstance = MeshComp ? MeshComp->GetAnimInstance() : nullptr;
299     Если (bShouldStopSyncedMontage)
301       Ветка препроцессора — #if !UE_BUILD_SHIPPING
302         Вызывает UE_CLOGF(CVarLogSimProxyMontageReplication->GetBool(), LogMover, Log, "Mover SP montage repl (SimF %i SimT: %.3f): STOP %ls", TimeStep.ServerFrame, TimeStep.BaseSimTimeMs, *SyncedMontageState.Montage->GetName())
306       Если (MeshAnimInstance)
308         Вызывает MeshAnimInstance->Montage_Stop(SyncedMontageState.Montage->GetDefaultBlendOutTime(), SyncedMontageState.Montage)
311       Вызывает SyncedMontageState.Reset()
314     Если (bShouldStartNewMontage && NewMontageState.Montage && MeshAnimInstance)
316       Объявляет — const float StartPosition = NewMontageState.CurrentPosition;
317       Объявляет — const float PlaySeconds = MeshAnimInstance->Montage_Play(NewMontageState.Montage, NewMontageState.PlayRate, EMontagePlayReturnType::MontageLength, StartPosition);
319       Ветка препроцессора — #if !UE_BUILD_SHIPPING
320         Вызывает UE_CLOGF(CVarLogSimProxyMontageReplication->GetBool(), LogMover, Log, "Mover SP montage repl (SimF %i SimT: %.3f): PLAY %ls (StartPos: %.3f  Rate: %.3f  PlaySecs: %.3f)", TimeStep.ServerFrame, TimeStep.BaseSimTimeMs, *NewMontageState.Montage->GetName(), StartPosition, NewMontageState.PlayRate, PlaySeconds)
324       Если (PlaySeconds > 0.0f)
326         Записывает в SyncedMontageState значение NewMontageState
```

<a id="sym-271015"></a>

## FFloorResultData::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/CharacterMoverSimulationTypes.cpp, строка 7 · function

```
bool FFloorResultData::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 7–29

```
9 Вызывает Super::NetSerialize(Ar, Map, bOutSuccess)
11 Объявляет — bool bBlockingHit = (bool)FloorResult.bBlockingHit;
12 Объявляет — bool bLineTrace = (bool)FloorResult.bLineTrace;
13 Объявляет — bool bWalkableFloor = (bool)FloorResult.bWalkableFloor;
14 Вызывает Ar.SerializeBits(&bBlockingHit, 1)
15 Вызывает Ar.SerializeBits(&bLineTrace, 1)
16 Вызывает Ar.SerializeBits(&bWalkableFloor, 1)
18 Если (Ar.IsLoading())
20   Записывает в FloorResult.bBlockingHit значение bBlockingHit
21   Записывает в FloorResult.bLineTrace значение bLineTrace
22   Записывает в FloorResult.bWalkableFloor значение bWalkableFloor
25 Операция — Ar << FloorResult.FloorDist
26 Вызывает FloorResult.HitResult.NetSerialize(Ar, Map, bOutSuccess)
28 Возвращает true
```

<a id="sym-271016"></a>

## FFloorResultData::ToString

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/CharacterMoverSimulationTypes.cpp, строка 31 · function

```
void FFloorResultData::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 31–40

```
33 Вызывает Super::ToString(Out)
35 Вызывает Out.Appendf("bBlockingHit: %i | ", FloorResult.bBlockingHit)
36 Вызывает Out.Appendf("bLineTrace: %i | ", FloorResult.bLineTrace)
37 Вызывает Out.Appendf("bWalkableFloor: %i | ", FloorResult.bWalkableFloor)
38 Вызывает Out.Appendf("FloorDist: %.2f/n", FloorResult.FloorDist)
39 Вызывает Out.Appendf("HitResult: %s/n", *FloorResult.HitResult.ToString())
```

<a id="sym-271017"></a>

## FFloorResultData::ShouldReconcile

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/CharacterMoverSimulationTypes.cpp, строка 42 · function

```
bool FFloorResultData::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–45

```
44 Возвращает false
```

<a id="sym-271018"></a>

## FFloorResultData::Interpolate

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/CharacterMoverSimulationTypes.cpp, строка 47 · function

```
void FFloorResultData::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

AST · строки 47–57

```
49 Если (Pct < 0.5f)
51   Записывает в *this значение static_cast<const FFloorResultData&>(From)
53 Иначе
55   Записывает в *this значение static_cast<const FFloorResultData&>(To)
```

<a id="sym-271019"></a>

## FFloorResultData::Merge

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/CharacterMoverSimulationTypes.cpp, строка 59 · function

```
void FFloorResultData::Merge(const FMoverDataStructBase & From)
```

AST · строки 59–61

```
60 Пустое тело функции.
```

<a id="sym-271020"></a>

## FFloorResultData::Decay

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/CharacterMoverSimulationTypes.cpp, строка 63 · function

```
void FFloorResultData::Decay(float DecayAmount)
```

AST · строки 63–65

```
64 Пустое тело функции.
```

<a id="sym-271021"></a>

## FTeleportEffect::FTeleportEffect

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.cpp, строка 31 · function

```
FTeleportEffect::FTeleportEffect()
```

AST · строки 31–36

```
32 Инициализирует — : TargetLocation(FVector::ZeroVector) , bUseActorRotation(true) , TargetRotation(FRotator::ZeroRotator)
35 Пустое тело функции.
```

<a id="sym-271022"></a>

## FTeleportEffect::ApplyMovementEffect

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.cpp, строка 38 · function

```
bool FTeleportEffect::ApplyMovementEffect(FApplyMovementEffectParams & ApplyEffectParams,FMoverSyncState & OutputState)
```

AST · строки 38–90

```
40 Объявляет — USceneComponent* UpdatedComponent = ApplyEffectParams.UpdatedComponent;
41 Объявляет — const FRotator FinalTargetRotation = bUseActorRotation ? UpdatedComponent->GetComponentRotation() : TargetRotation;
43 Объявляет — const FVector PreviousLocation = UpdatedComponent->GetComponentLocation();
44 Объявляет — const FQuat PreviousRotation = UpdatedComponent->GetComponentQuat();
45 Объявляет — AActor* OwnerActor = UpdatedComponent->GetOwner();
47 Если (OwnerActor->TeleportTo(TargetLocation, FinalTargetRotation))
49   Объявляет — const FVector UpdatedLocation = UpdatedComponent->GetComponentLocation();
50   Ветка препроцессора — #if !UE_BUILD_SHIPPING
51     Если (ShowTeleportDiffs)
53       Если (!(UpdatedLocation - TargetLocation).IsNearlyZero())
55         Вызывает DrawDebugCapsule(OwnerActor->GetWorld(), TargetLocation, OwnerActor->GetSimpleCollisionHalfHeight(), OwnerActor->GetSimpleCollisionRadius(), FQuat::Identity, FColor::Red, false, ShowTeleportDiffsLifetimeSecs)
57       Вызывает DrawDebugCapsule(OwnerActor->GetWorld(), UpdatedLocation, OwnerActor->GetSimpleCollisionHalfHeight(), OwnerActor->GetSimpleCollisionRadius(), FQuat::Identity, FColor(100, 100, 255), false, ShowTeleportDiffsLifetimeSecs)
61   Объявляет — FMoverDefaultSyncState& OutputSyncState = OutputState.SyncStateCollection.FindOrAddMutableDataByType<FMoverDefaultSyncState>();
62   Вызывает OutputSyncState.SetTransforms_WorldSpace(UpdatedLocation, UpdatedComponent->GetComponentRotation(), OutputSyncState.GetVelocity_WorldSpace(), OutputSyncState.GetAngularVelocityDegrees_WorldSpace(), nullptr )
69   Если (UMoverBlackboard* SimBlackboard = ApplyEffectParams.MoverComp->GetSimBlackboard_Mutable())
71     Вызывает SimBlackboard->Invalidate(CommonBlackboard::LastFloorResult)
72     Вызывает SimBlackboard->Invalidate(CommonBlackboard::LastFoundDynamicMovementBase)
75   Вызывает ApplyEffectParams.OutputEvents.Add(MakeShared<FTeleportSucceededEventData>(*ApplyEffectParams.TimeStep, PreviousLocation, PreviousRotation, TargetLocation, FQuat(FinalTargetRotation)))
77   Возвращает true
80 Ветка препроцессора — #if !UE_BUILD_SHIPPING
81   Если (ShowTeleportDiffs)
83     Вызывает DrawDebugCapsule(OwnerActor->GetWorld(), TargetLocation, OwnerActor->GetSimpleCollisionHalfHeight(), OwnerActor->GetSimpleCollisionRadius(), FQuat::Identity, FColor::Red, false, ShowTeleportDiffsLifetimeSecs)
87 Вызывает ApplyEffectParams.OutputEvents.Add(MakeShared<FTeleportFailedEventData>(*ApplyEffectParams.TimeStep, PreviousLocation, PreviousRotation, TargetLocation, FQuat(FinalTargetRotation), ETeleportFailureReason::Reason_NotAvailable))
89 Возвращает false
```

<a id="sym-271023"></a>

## FTeleportEffect::ApplyMovementEffect_Async

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.cpp, строка 92 · function

```
bool FTeleportEffect::ApplyMovementEffect_Async(FApplyMovementEffectParams_Async & ApplyEffectParams,FMoverSyncState & OutputState)
```

AST · строки 92–101

```
94 Если (ApplyEffectParams.Simulation)
96   Вызывает ApplyEffectParams.Simulation->AttemptTeleport(*ApplyEffectParams.TimeStep, FTransform(TargetRotation, TargetLocation), bUseActorRotation, OutputState)
97   Возвращает true
100 Возвращает false
```

<a id="sym-271024"></a>

## FTeleportEffect::Clone

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.cpp, строка 103 · function

```
FInstantMovementEffect * FTeleportEffect::Clone() const
```

AST · строки 103–107

```
105 Объявляет — FTeleportEffect* CopyPtr = new FTeleportEffect(*this);
106 Возвращает CopyPtr
```

<a id="sym-271025"></a>

## FTeleportEffect::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.cpp, строка 109 · function

```
void FTeleportEffect::NetSerialize(FArchive & Ar)
```

AST · строки 109–120

```
111 Вызывает Super::NetSerialize(Ar)
113 Операция — Ar << TargetLocation
115 Вызывает Ar.SerializeBits(&bUseActorRotation, 1)
116 Если (!bUseActorRotation)
118   Операция — Ar << TargetRotation
```

<a id="sym-271026"></a>

## FTeleportEffect::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.cpp, строка 122 · function

```
UScriptStruct * FTeleportEffect::GetScriptStruct() const
```

Возвращает результат FTeleportEffect::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает FTeleportEffect::StaticStruct()
```

<a id="sym-271027"></a>

## FTeleportEffect::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.cpp, строка 127 · function

```
FString FTeleportEffect::ToSimpleString() const
```

AST · строки 127–130

```
129 Возвращает bUseActorRotation ? FString::Printf(TEXT("Teleport to %s (bUseActorRotation = True)"), *TargetLocation.ToString()) : FString::Printf(TEXT("Teleport to %s, %s (bUseActorRotation = False)"), *TargetLocation.ToString(), *FRotator(TargetRotation).ToString())
```

<a id="sym-271028"></a>

## FTeleportEffect::AddReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.cpp, строка 132 · function

```
void FTeleportEffect::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Super::AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 132–135

```
134 Вызывает Super::AddReferencedObjects(Collector)
```

<a id="sym-271029"></a>

## FAsyncTeleportEffect::ApplyMovementEffect

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.cpp, строка 142 · function

```
bool FAsyncTeleportEffect::ApplyMovementEffect(FApplyMovementEffectParams & ApplyEffectParams,FMoverSyncState & OutputState)
```

AST с фрагментами · строки 142–190

```
144 Объявляет — FVector TeleportLocation = TargetLocation;
145 Объявляет — const FRotator TeleportRotation = bUseActorRotation ? ApplyEffectParams.UpdatedComponent->GetComponentRotation() : TargetRotation;
147 Если (UMovementUtils::FindTeleportSpot(ApplyEffectParams.MoverComp, OUT TeleportLocation, TeleportRotation))
149   Если (ShowTeleportDiffs)
151     Объявляет — const AActor* OwnerActor = ApplyEffectParams.UpdatedComponent->GetOwner();
153     Если (!(TeleportLocation - TargetLocation).IsNearlyZero())
155       Вызывает DrawDebugCapsule(OwnerActor->GetWorld(), TargetLocation, OwnerActor->GetSimpleCollisionHalfHeight(), OwnerActor->GetSimpleCollisionRadius(), FQuat::Identity, FColor::Red, false, ShowTeleportDiffsLifetimeSecs)
158     Вызывает DrawDebugCapsule(OwnerActor->GetWorld(), TeleportLocation, OwnerActor->GetSimpleCollisionHalfHeight(), OwnerActor->GetSimpleCollisionRadius(), FQuat::Identity, FColor(100, 100, 255), false, ShowTeleportDiffsLifetimeSecs)
161   Объявляет — FMoverDefaultSyncState& OutputSyncState = OutputState.SyncStateCollection.FindOrAddMutableDataByType<FMoverDefaultSyncState>();
163   Если (const FMoverDefaultSyncState* StartingSyncState = ApplyEffectParams.StartState->SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>())
165     Вызывает OutputSyncState.SetTransforms_WorldSpace(TeleportLocation, TeleportRotation, OutputSyncState.GetVelocity_WorldSpace(), OutputSyncState.GetAngularVelocityDegrees_WorldSpace(), nullptr)
172     Если (UMoverBlackboard* SimBlackboard = ApplyEffectParams.MoverComp->GetSimBlackboard_Mutable())
174       Вызывает SimBlackboard->Invalidate(CommonBlackboard::LastFloorResult)
175       Вызывает SimBlackboard->Invalidate(CommonBlackboard::LastFoundDynamicMovementBase)
178     Возвращает true
183 Если (ShowTeleportDiffs)
185   Объявляет — const AActor* OwnerActor = ApplyEffectParams.UpdatedComponent->GetOwner();
186   Вызывает DrawDebugCapsule(OwnerActor->GetWorld(), TargetLocation, OwnerActor->GetSimpleCollisionHalfHeight(), OwnerActor->GetSimpleCollisionRadius(), FQuat::Identity, FColor::Red, false, ShowTeleportDiffsLifetimeSecs)
189 Возвращает false
```

<a id="sym-271030"></a>

## FAsyncTeleportEffect::Clone

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.cpp, строка 192 · function

```
FInstantMovementEffect * FAsyncTeleportEffect::Clone() const
```

AST · строки 192–196

```
194 Объявляет — FAsyncTeleportEffect* CopyPtr = new FAsyncTeleportEffect(*this);
195 Возвращает CopyPtr
```

<a id="sym-271031"></a>

## FAsyncTeleportEffect::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.cpp, строка 198 · function

```
UScriptStruct * FAsyncTeleportEffect::GetScriptStruct() const
```

Возвращает результат FAsyncTeleportEffect::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–201

```
200 Возвращает FAsyncTeleportEffect::StaticStruct()
```

<a id="sym-271032"></a>

## FAsyncTeleportEffect::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.cpp, строка 203 · function

```
FString FAsyncTeleportEffect::ToSimpleString() const
```

AST · строки 203–206

```
205 Возвращает FString::Printf(TEXT("Async Teleport"))
```

<a id="sym-271033"></a>

## FJumpImpulseEffect::FJumpImpulseEffect

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.cpp, строка 213 · function

```
FJumpImpulseEffect::FJumpImpulseEffect()
```

AST · строки 213–216

```
214 Инициализирует — : UpwardsSpeed(0.f)
215 Пустое тело функции.
```

<a id="sym-271034"></a>

## FJumpImpulseEffect::ApplyMovementEffect

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.cpp, строка 218 · function

```
bool FJumpImpulseEffect::ApplyMovementEffect(FApplyMovementEffectParams & ApplyEffectParams,FMoverSyncState & OutputState)
```

AST с фрагментами · строки 218–261

```
220 Если (const FMoverDefaultSyncState* SyncState = ApplyEffectParams.StartState->SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>())
222   Объявляет — FMoverDefaultSyncState& OutputSyncState = OutputState.SyncStateCollection.FindOrAddMutableDataByType<FMoverDefaultSyncState>();
225   Объявляет — FVector MovementBaseVelocityWS;
226   Вызывает UBasedMovementUtils::GetMovementBaseVelocityAtPoint(SyncState->GetMovementBase(), ApplyEffectParams.UpdatedComponent->GetComponentLocation(), OUT MovementBaseVelocityWS)
228   Объявляет — const FVector UpDir = ApplyEffectParams.MoverComp->GetUpDirection();
229   Объявляет — const FVector ImpulseVelocity = UpDir * UpwardsSpeed;
232   Объявляет — const FVector PriorVelocityWS = SyncState->GetVelocity_WorldSpace();
233   Объявляет — const FVector StartingNonUpwardsVelocity = PriorVelocityWS - PriorVelocityWS.ProjectOnToNormal(UpDir);
235   Если (const UCommonLegacyMovementSettings* CommonSettings = ApplyEffectParams.MoverComp->FindSharedSettings<UCommonLegacyMovementSettings>())
237     Записывает в OutputState.MovementMode значение CommonSettings->AirMovementModeName
240   Объявляет — FRelativeBaseInfo MovementBaseInfo;
241   Если (const UMoverBlackboard* SimBlackboard = ApplyEffectParams.MoverComp->GetSimBlackboard())
243     Вызывает SimBlackboard->TryGet(CommonBlackboard::LastFoundDynamicMovementBase, MovementBaseInfo)
246   Объявляет — const FVector FinalVelocity = StartingNonUpwardsVelocity + ImpulseVelocity + MovementBaseVelocityWS;
248   Вызывает OutputSyncState.SetTransforms_WorldSpace( ApplyEffectParams.UpdatedComponent->GetComponentLocation(), ApplyEffectParams.UpdatedComponent->GetComponentRotation(), FinalVelocity, FVector::ZeroVector, MovementBaseInfo.MovementBase.Get(), MovementBaseInfo.BoneName)
255   Записывает в ApplyEffectParams.UpdatedComponent->ComponentVelocity значение FinalVelocity
257   Возвращает true
260 Возвращает false
```

<a id="sym-271035"></a>

## FJumpImpulseEffect::Clone

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.cpp, строка 263 · function

```
FInstantMovementEffect * FJumpImpulseEffect::Clone() const
```

AST · строки 263–267

```
265 Объявляет — FJumpImpulseEffect* CopyPtr = new FJumpImpulseEffect(*this);
266 Возвращает CopyPtr
```

<a id="sym-271036"></a>

## FJumpImpulseEffect::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.cpp, строка 269 · function

```
void FJumpImpulseEffect::NetSerialize(FArchive & Ar)
```

AST · строки 269–274

```
271 Вызывает Super::NetSerialize(Ar)
273 Операция — Ar << UpwardsSpeed
```

<a id="sym-271037"></a>

## FJumpImpulseEffect::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.cpp, строка 276 · function

```
UScriptStruct * FJumpImpulseEffect::GetScriptStruct() const
```

Возвращает результат FJumpImpulseEffect::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–279

```
278 Возвращает FJumpImpulseEffect::StaticStruct()
```

<a id="sym-271038"></a>

## FJumpImpulseEffect::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.cpp, строка 281 · function

```
FString FJumpImpulseEffect::ToSimpleString() const
```

AST · строки 281–284

```
283 Возвращает FString::Printf(TEXT("JumpImpulse"))
```

<a id="sym-271039"></a>

## FJumpImpulseEffect::AddReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.cpp, строка 286 · function

```
void FJumpImpulseEffect::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Super::AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 286–289

```
288 Вызывает Super::AddReferencedObjects(Collector)
```

<a id="sym-271040"></a>

## FApplyVelocityEffect::FApplyVelocityEffect

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.cpp, строка 295 · function

```
FApplyVelocityEffect::FApplyVelocityEffect()
```

AST · строки 295–300

```
296 Инициализирует — : VelocityToApply(FVector::ZeroVector) , bAdditiveVelocity(false) , ForceMovementMode(NAME_None)
299 Пустое тело функции.
```

<a id="sym-271041"></a>

## FApplyVelocityEffect::ApplyMovementEffect

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.cpp, строка 302 · function

```
bool FApplyVelocityEffect::ApplyMovementEffect(FApplyMovementEffectParams & ApplyEffectParams,FMoverSyncState & OutputState)
```

AST · строки 302–333

```
304 Объявляет — FMoverDefaultSyncState& OutputSyncState = OutputState.SyncStateCollection.FindOrAddMutableDataByType<FMoverDefaultSyncState>();
306 Записывает в OutputState.MovementMode значение ForceMovementMode
308 Объявляет — FRelativeBaseInfo MovementBaseInfo;
309 Если (const UMoverBlackboard* SimBlackboard = ApplyEffectParams.MoverComp->GetSimBlackboard())
311   Вызывает SimBlackboard->TryGet(CommonBlackboard::LastFoundDynamicMovementBase, MovementBaseInfo)
314 Объявляет — FVector Velocity = VelocityToApply;
315 Если (bAdditiveVelocity)
317   Если (const FMoverDefaultSyncState* SyncState = ApplyEffectParams.StartState->SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>())
319     Обновляет Velocity операцией += с SyncState->GetVelocity_WorldSpace()
323 Вызывает OutputSyncState.SetTransforms_WorldSpace( ApplyEffectParams.UpdatedComponent->GetComponentLocation(), ApplyEffectParams.UpdatedComponent->GetComponentRotation(), Velocity, FVector::ZeroVector, MovementBaseInfo.MovementBase.Get(), MovementBaseInfo.BoneName)
330 Записывает в ApplyEffectParams.UpdatedComponent->ComponentVelocity значение Velocity
332 Возвращает true
```

<a id="sym-271042"></a>

## FApplyVelocityEffect::Clone

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.cpp, строка 335 · function

```
FInstantMovementEffect * FApplyVelocityEffect::Clone() const
```

AST · строки 335–339

```
337 Объявляет — FApplyVelocityEffect* CopyPtr = new FApplyVelocityEffect(*this);
338 Возвращает CopyPtr
```

<a id="sym-271043"></a>

## FApplyVelocityEffect::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.cpp, строка 341 · function

```
void FApplyVelocityEffect::NetSerialize(FArchive & Ar)
```

AST · строки 341–356

```
343 Вызывает Super::NetSerialize(Ar)
345 Вызывает SerializePackedVector<10, 16>(VelocityToApply, Ar)
347 Операция — Ar << bAdditiveVelocity
349 Объявляет — bool bUsingForcedMovementMode = !ForceMovementMode.IsNone();
350 Вызывает Ar.SerializeBits(&bUsingForcedMovementMode, 1)
352 Если (bUsingForcedMovementMode)
354   Операция — Ar << ForceMovementMode
```

<a id="sym-271044"></a>

## FApplyVelocityEffect::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.cpp, строка 358 · function

```
UScriptStruct * FApplyVelocityEffect::GetScriptStruct() const
```

Возвращает результат FApplyVelocityEffect::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 358–361

```
360 Возвращает FApplyVelocityEffect::StaticStruct()
```

<a id="sym-271045"></a>

## FApplyVelocityEffect::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.cpp, строка 363 · function

```
FString FApplyVelocityEffect::ToSimpleString() const
```

AST · строки 363–366

```
365 Возвращает FString::Printf(TEXT("ApplyVelocity"))
```

<a id="sym-271046"></a>

## FApplyVelocityEffect::AddReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/InstantMovementEffects/BasicInstantMovementEffects.cpp, строка 368 · function

```
void FApplyVelocityEffect::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Super::AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 368–371

```
370 Вызывает Super::AddReferencedObjects(Collector)
```

<a id="sym-271047"></a>

## FLayeredMove_AnimRootMotion::FLayeredMove_AnimRootMotion

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/AnimRootMotionLayeredMove.cpp, строка 34 · function

```
FLayeredMove_AnimRootMotion::FLayeredMove_AnimRootMotion()
```

AST · строки 34–38

```
36 Записывает в DurationMs значение 0.f
37 Записывает в MixMode значение EMoveMixMode::OverrideAll
```

<a id="sym-271048"></a>

## FLayeredMove_AnimRootMotion::GenerateMove

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/AnimRootMotionLayeredMove.cpp, строка 40 · function

```
bool FLayeredMove_AnimRootMotion::GenerateMove(const FMoverTickStartData & SimState,const FMoverTimeStep & TimeStep,const UMoverComponent * MoverComp,UMoverBlackboard * SimBlackboard,FProposedMove & OutProposedMove)
```

AST · строки 40–124

```
42 Объявляет — float MeshMontagePos = -1.f;
44 Если (!TimeStep.bIsResimulating)
46   Объявляет — bool bIsMontageStillPlaying = false;
48   Если (const USkeletalMeshComponent* MeshComp = Cast<USkeletalMeshComponent>(MoverComp->GetPrimaryVisualComponent()))
50     Если (const UAnimInstance* MeshAnimInstance = MeshComp->GetAnimInstance())
52       Записывает в bIsMontageStillPlaying значение MontageState.Montage && MeshAnimInstance->Montage_IsPlaying(MontageState.Montage)
53       Если (bIsMontageStillPlaying)
55         Записывает в MeshMontagePos значение MeshAnimInstance->Montage_GetPosition(MontageState.Montage)
60   Если (!bIsMontageStillPlaying)
62     Записывает в DurationMs значение 0.f
63     Возвращает false
67 Объявляет — const float DeltaSeconds = TimeStep.StepMs / 1000.f;
69 Объявляет — const FMoverDefaultSyncState* SyncState = SimState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
71 Если (SyncState == nullptr)
73   Возвращает false
80 Объявляет — const float MontageRateScale = (MontageState.Montage ? MontageState.Montage->RateScale : 1.0f);
83 Объявляет — const double SecondsSinceMontageStarted = (TimeStep.BaseSimTimeMs - StartSimTimeMs) / 1000.0;
84 Объявляет — const double ScaledSecondsSinceMontageStarted = SecondsSinceMontageStarted * MontageState.PlayRate * MontageRateScale;
86 Объявляет — const float ExtractionStartPosition = MontageState.StartingMontagePosition + ScaledSecondsSinceMontageStarted;
87 Объявляет — const float ExtractionEndPosition = ExtractionStartPosition + (DeltaSeconds * MontageState.PlayRate * MontageRateScale);
90 Объявляет — const FTransform LocalRootMotion = MontageState.Montage ? UMotionWarpingUtilities::ExtractRootMotionFromAnimation(MontageState.Montage, ExtractionStartPosition, ExtractionEndPosition) : FTransform::Identity;
92 Объявляет — FMotionWarpingUpdateContext WarpingContext;
93 Записывает в WarpingContext.Animation значение MontageState.Montage
94 Записывает в WarpingContext.CurrentPosition значение ExtractionEndPosition
95 Записывает в WarpingContext.PreviousPosition значение ExtractionStartPosition
96 Записывает в WarpingContext.PlayRate значение MontageState.PlayRate * MontageRateScale
97 Записывает в WarpingContext.Weight значение 1.f
101 Объявляет — const FTransform SimActorTransform = FTransform(SyncState->GetOrientation_WorldSpace().Quaternion(), SyncState->GetLocation_WorldSpace());
102 Объявляет — const FTransform WorldSpaceRootMotion = MoverComp->ConvertLocalRootMotionToWorld(LocalRootMotion, DeltaSeconds, &SimActorTransform, &WarpingContext);
104 Записывает в OutProposedMove значение FProposedMove()
105 Записывает в OutProposedMove.MixMode значение MixMode
108 Если (DeltaSeconds > UE_KINDA_SMALL_NUMBER)
110   Записывает в OutProposedMove.LinearVelocity значение WorldSpaceRootMotion.GetTranslation() / DeltaSeconds
111   Объявляет — const FQuat ShortestArcRootRotation = WorldSpaceRootMotion.GetRotation().GetShortestArcWith(FQuat::Identity);
112   Записывает в OutProposedMove.AngularVelocityDegrees значение FMath::RadiansToDegrees(ShortestArcRootRotation.ToRotationVector() / DeltaSeconds)
115 Записывает в MontageState.CurrentPosition значение ExtractionEndPosition
117 Ветка препроцессора — #if !UE_BUILD_SHIPPING
118   Вызывает UE_CLOGF(CVarLogAnimRootMotionSteps->GetBool(), LogMover, Log, "AnimRootMotion. SimF %i / SimT %.1f (Resim? %i) (dt %.3f) Range [%.3f, %.3f] => LocalT: %ls (WST: %ls)  Vel: %.3f  MntPos: %.3f", TimeStep.ServerFrame, TimeStep.BaseSimTimeMs, TimeStep.bIsResimulating, DeltaSeconds, ExtractionStartPosition, ExtractionEndPosition, *LocalRootMotion.GetTranslation().ToString(), *WorldSpaceRootMotion.GetTranslation().ToString(), OutProposedMove.LinearVelocity.Length(), MeshMontagePos)
123 Возвращает true
```

<a id="sym-271049"></a>

## FLayeredMove_AnimRootMotion::HasGameplayTag

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/AnimRootMotionLayeredMove.cpp, строка 126 · function

```
bool FLayeredMove_AnimRootMotion::HasGameplayTag(FGameplayTag TagToFind,bool bExactMatch) const
```

AST · строки 126–132

```
128 Объявляет — static const FGameplayTag MontageAttributeTag = Mover_AnimRootMotion_Montage.GetTag();
129 Объявляет — const bool bFoundMatch = bExactMatch ? MontageAttributeTag.MatchesTagExact(TagToFind) : MontageAttributeTag.MatchesTag(TagToFind);
131 Возвращает bFoundMatch || Super::HasGameplayTag(TagToFind, bExactMatch)
```

<a id="sym-271050"></a>

## FLayeredMove_AnimRootMotion::Clone

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/AnimRootMotionLayeredMove.cpp, строка 134 · function

```
FLayeredMoveBase * FLayeredMove_AnimRootMotion::Clone() const
```

AST · строки 134–138

```
136 Объявляет — FLayeredMove_AnimRootMotion* CopyPtr = new FLayeredMove_AnimRootMotion(*this);
137 Возвращает CopyPtr
```

<a id="sym-271051"></a>

## FLayeredMove_AnimRootMotion::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/AnimRootMotionLayeredMove.cpp, строка 140 · function

```
void FLayeredMove_AnimRootMotion::NetSerialize(FArchive & Ar)
```

AST · строки 140–145

```
142 Вызывает Super::NetSerialize(Ar)
144 Вызывает MontageState.NetSerialize(Ar)
```

<a id="sym-271052"></a>

## FLayeredMove_AnimRootMotion::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/AnimRootMotionLayeredMove.cpp, строка 147 · function

```
UScriptStruct * FLayeredMove_AnimRootMotion::GetScriptStruct() const
```

Возвращает результат FLayeredMove_AnimRootMotion::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает FLayeredMove_AnimRootMotion::StaticStruct()
```

<a id="sym-271053"></a>

## FLayeredMove_AnimRootMotion::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/AnimRootMotionLayeredMove.cpp, строка 152 · function

```
FString FLayeredMove_AnimRootMotion::ToSimpleString() const
```

AST · строки 152–155

```
154 Возвращает FString::Printf(TEXT("AnimRootMotion"))
```

<a id="sym-271054"></a>

## FLayeredMove_AnimRootMotion::AddReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/AnimRootMotionLayeredMove.cpp, строка 157 · function

```
void FLayeredMove_AnimRootMotion::AddReferencedObjects(class FReferenceCollector & Collector)
```

Передаёт управление Super::AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает Super::AddReferencedObjects(Collector)
```

<a id="sym-271055"></a>

## FLayeredMove_AnimRootMotion::GetMontageState

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/AnimRootMotionLayeredMove.cpp, строка 162 · function

```
FMoverAnimMontageState FLayeredMove_AnimRootMotion::GetMontageState() const
```

AST · строки 162–165

```
164 Возвращает MontageState
```

<a id="sym-271056"></a>

## FLayeredMove_AnimRootMotion_SimDriven::OnStart_Async

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/AnimRootMotionLayeredMove.cpp, строка 172 · function

```
void FLayeredMove_AnimRootMotion_SimDriven::OnStart_Async(UMoverBlackboard * SimBlackboard,const FMoverTime & SimTime)
```

Выполняет присваивание StartMoverTime из SimTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 172–175

```
174 Записывает в StartMoverTime значение SimTime
```

<a id="sym-271057"></a>

## FLayeredMove_AnimRootMotion_SimDriven::GenerateMove_Async

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/AnimRootMotionLayeredMove.cpp, строка 177 · function

```
bool FLayeredMove_AnimRootMotion_SimDriven::GenerateMove_Async(const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,UMoverBlackboard * SimBlackboard,FProposedMove & OutProposedMove)
```

AST · строки 177–421

```
181 Если (!TimeStep.bIsResimulating && bIsFinished)
183   Записывает в DurationMs значение 0.f
184   Возвращает false
187 Объявляет — const float DeltaSeconds = TimeStep.StepMs * 0.001f;
189 Объявляет — const FMoverDefaultSyncState* SyncState = StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
191 Если (SyncState == nullptr)
193   Возвращает false
196 Если (!MontageState.Montage)
198   Возвращает false
203 Объявляет — const float MontageRateScale = (MontageState.Montage ? MontageState.Montage->RateScale : 1.0f);
205 Объявляет — const double SecondsSinceMontageStarted = StartMoverTime.ElapsedSecondsTo(TimeStep.ToStartTime(), TimeStep.StepMs * 0.001);
206 Объявляет — const double ScaledSecondsSinceMontageStarted = SecondsSinceMontageStarted * MontageState.PlayRate * MontageRateScale;
208 Объявляет — const float ExtractionStartPosition = MontageState.StartingMontagePosition + ScaledSecondsSinceMontageStarted;
209 Объявляет — const float ExtractionEndPosition = ExtractionStartPosition + (DeltaSeconds * MontageState.PlayRate * MontageRateScale);
212 Объявляет — FTransform LocalRootMotion = UMotionWarpingUtilities::ExtractRootMotionFromAnimation(MontageState.Montage, ExtractionStartPosition, ExtractionEndPosition);
216 Объявляет — const FTransform SimActorTransform = FTransform(SyncState->GetOrientation_WorldSpace().Quaternion(), SyncState->GetLocation_WorldSpace());
225 Объявляет — FTransform PrimaryVisualCompRelativeTransform = FTransform::Identity;
226 Если (SimBlackboard)
228   Вызывает SimBlackboard->TryGet(AnimRootMotionBlackboard::LastPrimaryVisualComponentRelativeTransform, PrimaryVisualCompRelativeTransform)
230 Объявляет — const FTransform ComponentTransform = PrimaryVisualCompRelativeTransform * SimActorTransform;
236 Объявляет — TArray<FMoverResolvedWarpTarget> ResolvedWarpTargets;
237 Если (SimBlackboard)
239   Вызывает SimBlackboard->TryGet(AnimRootMotionBlackboard::LastResolvedMotionWarpTargets, ResolvedWarpTargets)
241 Если (!ResolvedWarpTargets.IsEmpty() && MontageState.Montage && !LocalRootMotion.GetTranslation().IsNearlyZero())
243   Объявляет — TArray<FMotionWarpingWindowData> WarpWindows;
244   Вызывает UMotionWarpingUtilities::GetMotionWarpingWindowsFromAnimation(MontageState.Montage, WarpWindows)
246   Перебор — for (const FMotionWarpingWindowData& Window : WarpWindows)
249     Если (ExtractionStartPosition >= Window.EndTime || ExtractionEndPosition <= Window.StartTime)
251       Переходит к следующей итерации — continue;
256     Объявляет — FName WarpTargetName = NAME_None;
257     Если (Window.AnimNotify && Window.AnimNotify->RootMotionModifier)
259       Если (const URootMotionModifier_Warp* WarpModifier = Cast<URootMotionModifier_Warp>(Window.AnimNotify->RootMotionModifier))
261         Записывает в WarpTargetName значение WarpModifier->WarpTargetName
264     Если (WarpTargetName.IsNone())
266       Переходит к следующей итерации — continue;
270     Объявляет — const FMoverResolvedWarpTarget* ResolvedTarget = ResolvedWarpTargets.FindByPredicate( [&WarpTargetName](const FMoverResolvedWarpTarget& T) { return T.Name == WarpTargetName; });
272     Если (!ResolvedTarget)
274       Переходит к следующей итерации — continue;
279     Объявляет — const FTransform TotalRootMotion = UMotionWarpingUtilities::ExtractRootMotionFromAnimation( MontageState.Montage, ExtractionStartPosition, Window.EndTime);
281     Объявляет — const FVector TotalTranslation = TotalRootMotion.GetTranslation();
283     Если (!TotalTranslation.IsNearlyZero())
287       Объявляет — const FVector LocalTargetLocation = ComponentTransform.InverseTransformPositionNoScale(ResolvedTarget->Location);
294       Объявляет — const bool bStraddles = ExtractionEndPosition > Window.EndTime;
295       Объявляет — const FVector InWarpingWindowRootMotion = bStraddles ? TotalTranslation : LocalRootMotion.GetTranslation();
296       Объявляет — const FVector PostWarpingWindowRootMotion = bStraddles ? UMotionWarpingUtilities::ExtractRootMotionFromAnimation(MontageState.Montage, Window.EndTime, ExtractionEndPosition).GetTranslation() : FVector::ZeroVector;
301       Объявляет — const FVector WarpedTranslation = URootMotionModifier_SkewWarp::WarpTranslation( FTransform::Identity, InWarpingWindowRootMotion, TotalTranslation, LocalTargetLocation) + PostWarpingWindowRootMotion;
310       Вызывает LocalRootMotion.SetTranslation(WarpedTranslation)
315 Объявляет — const FTransform ActorToWorld = SimActorTransform;
316 Объявляет — const FTransform ActorToComponent = ActorToWorld.GetRelativeTransform(ComponentTransform);
317 Объявляет — const FTransform NewComponentToWorld = LocalRootMotion * ComponentTransform;
318 Объявляет — const FTransform NewActorTransform = ActorToComponent * NewComponentToWorld;
319 Объявляет — const FVector DeltaWorldTranslation = NewActorTransform.GetTranslation() - ActorToWorld.GetTranslation();
320 Объявляет — const FQuat NewWorldRotation = ComponentTransform.GetRotation() * LocalRootMotion.GetRotation();
321 Объявляет — const FQuat DeltaWorldRotation = NewWorldRotation * ComponentTransform.GetRotation().Inverse();
322 Объявляет — const FTransform WorldSpaceRootMotion(DeltaWorldRotation, DeltaWorldTranslation);
324 Записывает в OutProposedMove значение FProposedMove()
325 Записывает в OutProposedMove.MixMode значение MixMode
328 Если (DeltaSeconds > UE_KINDA_SMALL_NUMBER)
330   Записывает в OutProposedMove.LinearVelocity значение WorldSpaceRootMotion.GetTranslation() / DeltaSeconds
331   Объявляет — const FQuat ShortestArcRootRotation = WorldSpaceRootMotion.GetRotation().GetShortestArcWith(FQuat::Identity);
332   Записывает в OutProposedMove.AngularVelocityDegrees значение FMath::RadiansToDegrees(ShortestArcRootRotation.ToRotationVector() / DeltaSeconds)
338 Объявляет — const float PlayLength = MontageState.Montage ? MontageState.Montage->GetPlayLength() : 0.f;
339 Объявляет — const float ClampedEndPosition = (MontageState.PlayRate >= 0.f) ? FMath::Min(ExtractionEndPosition, PlayLength) : FMath::Max(ExtractionEndPosition, 0.f);
343 Записывает в MontageState.CurrentPosition значение ClampedEndPosition
346 Если (MontageState.bEnableAutoBlendOut && MontageState.Montage)
348   Если (MontageState.PlayRate >= 0.f)
351     Если (!bShouldBlendOut && MontageState.BlendOutTimeSeconds > 0.f)
353       Объявляет — const float TriggerPos = PlayLength - MontageState.BlendOutTimeSeconds;
354       Если (ClampedEndPosition >= TriggerPos)
356         Записывает в bShouldBlendOut значение true
357         Записывает в BlendOutServerFrame значение TimeStep.ServerFrame
360     Если (!bIsFinished && ClampedEndPosition >= PlayLength)
362       Записывает в bIsFinished значение true
363       Записывает в FinishServerFrame значение TimeStep.ServerFrame
366   Иначе
369     Если (!bShouldBlendOut && MontageState.BlendOutTimeSeconds > 0.f)
371       Объявляет — const float TriggerPos = MontageState.BlendOutTimeSeconds;
372       Если (ClampedEndPosition <= TriggerPos)
374         Записывает в bShouldBlendOut значение true
375         Записывает в BlendOutServerFrame значение TimeStep.ServerFrame
378     Если (!bIsFinished && ClampedEndPosition <= 0.f)
380       Записывает в bIsFinished значение true
381       Записывает в FinishServerFrame значение TimeStep.ServerFrame
391 Если (DurationMs >= 0.f && MontageState.Montage)
393   Объявляет — const double StepEndTimeMs = TimeStep.BaseSimTimeMs + TimeStep.StepMs;
394   Объявляет — const double MoveEndTimeMs = StartSimTimeMs + (double)DurationMs;
396   Если (!bShouldBlendOut && MontageState.BlendOutTimeSeconds > 0.f && StepEndTimeMs >= MoveEndTimeMs - MontageState.BlendOutTimeSeconds * 1000.0)
399     Записывает в bShouldBlendOut значение true
400     Записывает в BlendOutServerFrame значение TimeStep.ServerFrame
402   Если (!bIsFinished && StepEndTimeMs >= MoveEndTimeMs)
404     Записывает в bIsFinished значение true
405     Записывает в FinishServerFrame значение TimeStep.ServerFrame
409 Если (bShouldBlendOut)
411   Записывает в OutProposedMove.MixMode значение EMoveMixMode::OverrideAllExceptVerticalVelocity
414 Ветка препроцессора — #if !UE_BUILD_SHIPPING
415   Вызывает UE_CLOG(CVarLogAnimRootMotionSteps->GetBool(), LogMover, Log, TEXT("AnimRootMotion_SimDriven. SimF %i (dt %.3f) Range [%.3f, %.3f] => LocalT: %s (WST: %s)  Vel: %.3f"), TimeStep.ServerFrame, DeltaSeconds, ExtractionStartPosition, ExtractionEndPosition, *LocalRootMotion.GetTranslation().ToString(), *WorldSpaceRootMotion.GetTranslation().ToString(), OutProposedMove.LinearVelocity.Length())
420 Возвращает true
```

<a id="sym-271058"></a>

## FLayeredMove_AnimRootMotion_SimDriven::GenerateMove_Async::__anonaff49f640102

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/AnimRootMotionLayeredMove.cpp, строка 271 · function

```
FLayeredMove_AnimRootMotion_SimDriven::GenerateMove_Async::__anonaff49f640102(const FMoverResolvedWarpTarget& T)
```

Лямбда AST · строки 271–271

```
271 Захват лямбды — [&WarpTargetName]
271 Возвращает T.Name == WarpTargetName
```

<a id="sym-271059"></a>

## FLayeredMove_AnimRootMotion_SimDriven::Clone

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/AnimRootMotionLayeredMove.cpp, строка 423 · function

```
FLayeredMoveBase * FLayeredMove_AnimRootMotion_SimDriven::Clone() const
```

AST · строки 423–427

```
425 Объявляет — FLayeredMove_AnimRootMotion_SimDriven* CopyPtr = new FLayeredMove_AnimRootMotion_SimDriven(*this);
426 Возвращает CopyPtr
```

<a id="sym-271060"></a>

## FLayeredMove_AnimRootMotion_SimDriven::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/AnimRootMotionLayeredMove.cpp, строка 429 · function

```
void FLayeredMove_AnimRootMotion_SimDriven::NetSerialize(FArchive & Ar)
```

AST · строки 429–480

```
431 Вызывает Super::NetSerialize(Ar)
438 Объявляет — uint8 bFinished = bIsFinished ? 1 : 0;
439 Объявляет — uint8 bBlendOut = bShouldBlendOut ? 1 : 0;
440 Вызывает Ar.SerializeBits(&bFinished, 1)
441 Вызывает Ar.SerializeBits(&bBlendOut, 1)
442 Если (Ar.IsLoading())
444   Записывает в bIsFinished значение (bFinished != 0)
445   Записывает в bShouldBlendOut значение (bBlendOut != 0)
449 Если (bBlendOut)
451   Операция — Ar << BlendOutServerFrame
453 Иначе
453   Если (Ar.IsLoading())
455     Записывает в BlendOutServerFrame значение INDEX_NONE
458 Если (bFinished)
460   Операция — Ar << FinishServerFrame
462 Иначе
462   Если (Ar.IsLoading())
464     Записывает в FinishServerFrame значение INDEX_NONE
475 Операция — Ar << StartMoverTime.FrameCount
476 Если (Ar.IsLoading())
478   Записывает в StartMoverTime.TimeMs значение StartSimTimeMs
```

<a id="sym-271061"></a>

## FLayeredMove_AnimRootMotion_SimDriven::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/AnimRootMotionLayeredMove.cpp, строка 482 · function

```
UScriptStruct * FLayeredMove_AnimRootMotion_SimDriven::GetScriptStruct() const
```

Возвращает результат FLayeredMove_AnimRootMotion_SimDriven::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 482–485

```
484 Возвращает FLayeredMove_AnimRootMotion_SimDriven::StaticStruct()
```

<a id="sym-271062"></a>

## FLayeredMove_AnimRootMotion_SimDriven::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/AnimRootMotionLayeredMove.cpp, строка 487 · function

```
FString FLayeredMove_AnimRootMotion_SimDriven::ToSimpleString() const
```

AST · строки 487–490

```
489 Возвращает FString::Printf(TEXT("AnimRootMotion_SimDriven"))
```

<a id="sym-271063"></a>

## FLayeredMove_AnimRootMotion_SimDriven::AppendMontageOutputEntry

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/AnimRootMotionLayeredMove.cpp, строка 492 · function

```
void FLayeredMove_AnimRootMotion_SimDriven::AppendMontageOutputEntry(TArray<FMoverSimDrivenMontageEntry> & OutEntries,const FMoverTimeStep & TimeStep) const
```

AST · строки 492–512

```
494 Объявляет — FMoverSimDrivenMontageEntry& Entry = OutEntries.AddDefaulted_GetRef();
495 Записывает в Entry.Montage значение MontageState.Montage
496 Записывает в Entry.CurrentPosition значение MontageState.CurrentPosition
497 Записывает в Entry.PlayRate значение MontageState.PlayRate
498 Записывает в Entry.bShouldBlendOut значение bShouldBlendOut
499 Записывает в Entry.BlendOutTimeSeconds значение MontageState.BlendOutTimeSeconds
500 Записывает в Entry.bIsFinished значение bIsFinished
504 Объявляет — const float EndOfStepSimTimeMs = TimeStep.BaseSimTimeMs + TimeStep.StepMs;
505 Записывает в Entry.FrameSimTimeMs значение EndOfStepSimTimeMs
506 Записывает в Entry.StartSimTimeMs значение (float)StartMoverTime.TimeMs
507 Записывает в Entry.BlendOutSimTimeMs значение bShouldBlendOut ? (BlendOutServerFrame == TimeStep.ServerFrame ? EndOfStepSimTimeMs : 0.f) : -1.f
508 Записывает в Entry.FinishSimTimeMs значение bIsFinished ? (FinishServerFrame == TimeStep.ServerFrame ? EndOfStepSimTimeMs : 0.f) : -1.f
509 Ветка препроцессора — #if !UE_BUILD_SHIPPING
510   Записывает в Entry.Debug_MontageName значение MontageState.Debug_MontageName
```

<a id="sym-271064"></a>

## FMoverMotionWarpingInputs::Clone

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/AnimRootMotionWarpingTypes.cpp, строка 13 · function

```
FMoverDataStructBase * FMoverMotionWarpingInputs::Clone() const
```

AST · строки 13–16

```
15 Возвращает new FMoverMotionWarpingInputs(*this)
```

<a id="sym-271065"></a>

## FMoverMotionWarpingInputs::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/AnimRootMotionWarpingTypes.cpp, строка 18 · function

```
bool FMoverMotionWarpingInputs::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 18–34

```
20 Объявляет — uint16 NumTargets = static_cast<uint16>(WarpTargets.Num());
21 Операция — Ar << NumTargets
22 Если (Ar.IsLoading())
24   Вызывает WarpTargets.SetNum(NumTargets)
26 Перебор — for (FMoverResolvedWarpTarget& Target : WarpTargets)
28   Операция — Ar << Target.Name
29   Операция — Ar << Target.Location
30   Операция — Ar << Target.Rotation
32 Записывает в bOutSuccess значение true
33 Возвращает true
```

<a id="sym-271066"></a>

## FMoverMotionWarpingInputs::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/AnimRootMotionWarpingTypes.cpp, строка 36 · function

```
UScriptStruct * FMoverMotionWarpingInputs::GetScriptStruct() const
```

Возвращает результат FMoverMotionWarpingInputs::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает FMoverMotionWarpingInputs::StaticStruct()
```

<a id="sym-271067"></a>

## FMoverMotionWarpingInputs::ShouldReconcile

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/AnimRootMotionWarpingTypes.cpp, строка 41 · function

```
bool FMoverMotionWarpingInputs::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

AST · строки 41–58

```
43 Объявляет — const FMoverMotionWarpingInputs& Authority = static_cast<const FMoverMotionWarpingInputs&>(AuthorityState);
44 Если (WarpTargets.Num() != Authority.WarpTargets.Num())
46   Возвращает true
48 Цикл — for (int32 i = 0; i < WarpTargets.Num(); ++i)
50   Если (WarpTargets[i].Name != Authority.WarpTargets[i].Name || !WarpTargets[i].Location.Equals(Authority.WarpTargets[i].Location, UE_KINDA_SMALL_NUMBER) || !WarpTargets[i].Rotation.Equals(Authority.WarpTargets[i].Rotation, UE_KINDA_SMALL_NUMBER))
54     Возвращает true
57 Возвращает false
```

<a id="sym-271068"></a>

## FMoverMotionWarpingInputs::Interpolate

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/AnimRootMotionWarpingTypes.cpp, строка 60 · function

```
void FMoverMotionWarpingInputs::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

AST · строки 60–66

```
63 Записывает в WarpTargets значение (Pct < 0.5f) ? static_cast<const FMoverMotionWarpingInputs&>(From).WarpTargets : static_cast<const FMoverMotionWarpingInputs&>(To).WarpTargets
```

<a id="sym-271069"></a>

## FMoverMotionWarpingInputs::Merge

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/AnimRootMotionWarpingTypes.cpp, строка 68 · function

```
void FMoverMotionWarpingInputs::Merge(const FMoverDataStructBase & From)
```

AST · строки 68–76

```
72 Если (WarpTargets.IsEmpty())
74   Записывает в WarpTargets значение static_cast<const FMoverMotionWarpingInputs&>(From).WarpTargets
```

<a id="sym-271070"></a>

## FLayeredMove_LinearVelocity::FLayeredMove_LinearVelocity

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 19 · function

```
FLayeredMove_LinearVelocity::FLayeredMove_LinearVelocity()
```

AST · строки 19–24

```
20 Инициализирует — : Velocity(FVector::ZeroVector) , MagnitudeOverTime(nullptr) , SettingsFlags(0)
23 Пустое тело функции.
```

<a id="sym-271071"></a>

## FLayeredMove_LinearVelocity::GenerateMove

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 26 · function

```
bool FLayeredMove_LinearVelocity::GenerateMove(const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,const UMoverComponent * MoverComp,UMoverBlackboard * SimBlackboard,FProposedMove & OutProposedMove)
```

AST · строки 26–38

```
28 Объявляет — bool GeneratedAProposedMove = GenerateMove_Async(StartState, TimeStep, SimBlackboard, OutProposedMove);
30 Если (GeneratedAProposedMove && MagnitudeOverTime && DurationMs > 0)
32   Объявляет — const double TimeValue = FMath::Clamp((TimeStep.BaseSimTimeMs - StartSimTimeMs) / DurationMs, 0.0, 1.0);
33   Объявляет — const float TimeFactor = MagnitudeOverTime->GetFloatValue(TimeValue);
34   Обновляет OutProposedMove.LinearVelocity операцией *= с TimeFactor
37 Возвращает GeneratedAProposedMove
```

<a id="sym-271072"></a>

## FLayeredMove_LinearVelocity::GenerateMove_Async

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 40 · function

```
bool FLayeredMove_LinearVelocity::GenerateMove_Async(const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,UMoverBlackboard * SimBlackboard,FProposedMove & OutProposedMove)
```

AST · строки 40–73

```
42 Если (!ensureMsgf(IsInGameThread() || MagnitudeOverTime == nullptr, TEXT("MagnitudeOverTime is not thread safe and cannot be set in async mode")))
45   Записывает в DurationMs значение 0.0f
46   Возвращает false
49 Объявляет — const FMoverDefaultSyncState* SyncState = StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
50 Вызывает check(SyncState)
52 Объявляет — const float DeltaSeconds = TimeStep.StepMs * 0.001f;
55 Если (SettingsFlags & (uint8)ELayeredMove_ConstantVelocitySettingsFlags::VelocityStartRelative && StartSimTimeMs == TimeStep.BaseSimTimeMs)
58   Обновляет SettingsFlags операцией &= с ~(uint8)ELayeredMove_ConstantVelocitySettingsFlags::VelocityStartRelative
59   Записывает в Velocity значение SyncState->GetOrientation_WorldSpace().RotateVector(Velocity)
62 Объявляет — FVector VelocityThisFrame = Velocity;
65 Если (SettingsFlags & (uint8)ELayeredMove_ConstantVelocitySettingsFlags::VelocityAlwaysRelative)
67   Записывает в VelocityThisFrame значение SyncState->GetOrientation_WorldSpace().RotateVector(Velocity)
70 Записывает в OutProposedMove.LinearVelocity значение VelocityThisFrame
72 Возвращает true
```

<a id="sym-271073"></a>

## FLayeredMove_LinearVelocity::Clone

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 75 · function

```
FLayeredMoveBase * FLayeredMove_LinearVelocity::Clone() const
```

AST · строки 75–79

```
77 Объявляет — FLayeredMove_LinearVelocity* CopyPtr = new FLayeredMove_LinearVelocity(*this);
78 Возвращает CopyPtr
```

<a id="sym-271074"></a>

## FLayeredMove_LinearVelocity::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 81 · function

```
void FLayeredMove_LinearVelocity::NetSerialize(FArchive & Ar)
```

AST · строки 81–88

```
83 Вызывает Super::NetSerialize(Ar)
85 Вызывает SerializePackedVector<10, 16>(Velocity, Ar)
86 Операция — Ar << SettingsFlags
87 Операция — Ar << MagnitudeOverTime
```

<a id="sym-271075"></a>

## FLayeredMove_LinearVelocity::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 90 · function

```
UScriptStruct * FLayeredMove_LinearVelocity::GetScriptStruct() const
```

Возвращает результат FLayeredMove_LinearVelocity::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает FLayeredMove_LinearVelocity::StaticStruct()
```

<a id="sym-271076"></a>

## FLayeredMove_LinearVelocity::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 95 · function

```
FString FLayeredMove_LinearVelocity::ToSimpleString() const
```

AST · строки 95–98

```
97 Возвращает FString::Printf(TEXT("LinearVelocity"))
```

<a id="sym-271077"></a>

## FLayeredMove_LinearVelocity::AddReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 100 · function

```
void FLayeredMove_LinearVelocity::AddReferencedObjects(class FReferenceCollector & Collector)
```

Передаёт управление Super::AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает Super::AddReferencedObjects(Collector)
```

<a id="sym-271078"></a>

## FLinearVelocityMoveData::ActivateFromContext

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 110 · function

```
void FLinearVelocityMoveData::ActivateFromContext(const FLayeredMoveActivationParams * ActivationParams)
```

AST · строки 110–119

```
112 Если (ActivationParams)
114   Объявляет — const FLinearVelocityMoveActivationParams* Params = static_cast<const FLinearVelocityMoveActivationParams*>(ActivationParams);
115   Записывает в DurationMs значение Params->DurationMs
116   Записывает в Velocity значение Params->Velocity
117   Записывает в SettingsFlags значение Params->SettingsFlags
```

<a id="sym-271079"></a>

## FLinearVelocityMoveData::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 121 · function

```
void FLinearVelocityMoveData::NetSerialize(FArchive & Ar)
```

AST · строки 121–127

```
123 Вызывает Super::NetSerialize(Ar)
125 Вызывает SerializePackedVector<10, 16>(Velocity, Ar)
126 Операция — Ar << SettingsFlags
```

<a id="sym-271080"></a>

## ULinearVelocityMoveLogic::ULinearVelocityMoveLogic

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 133 · function

```
ULinearVelocityMoveLogic::ULinearVelocityMoveLogic()
```

AST · строки 133–137

```
135 Записывает в MixMode значение EMoveMixMode::AdditiveVelocity
136 Записывает в InstancedDataStructType значение FLinearVelocityMoveData::StaticStruct()
```

<a id="sym-271081"></a>

## ULinearVelocityMoveLogic::GenerateMove_Implementation

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 139 · function

```
bool ULinearVelocityMoveLogic::GenerateMove_Implementation(const FMoverTimeStep & TimeStep,UMoverBlackboard * SimBlackboard,const FMoverTickStartData & StartState,FProposedMove & OutProposedMove)
```

Возвращает результат GenerateMove_Async_Implementation с аргументами TimeStep, SimBlackboard, StartState, OutProposedMove. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает GenerateMove_Async_Implementation(TimeStep, SimBlackboard, StartState, OutProposedMove)
```

<a id="sym-271082"></a>

## ULinearVelocityMoveLogic::GenerateMove_Async_Implementation

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 144 · function

```
bool ULinearVelocityMoveLogic::GenerateMove_Async_Implementation(const FMoverTimeStep & TimeStep,UMoverBlackboard * SimBlackboard,const FMoverTickStartData & StartState,FProposedMove & OutProposedMove)
```

AST · строки 144–170

```
146 Объявляет — const FMoverDefaultSyncState* SyncState = StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
147 Вызывает check(SyncState)
149 Объявляет — FLinearVelocityMoveData& MoveData = AccessExecutionMoveData<FLinearVelocityMoveData>();
152 Если (MoveData.SettingsFlags & (uint8)ELayeredMove_ConstantVelocitySettingsFlags::VelocityStartRelative && MoveData.StartSimTimeMs == TimeStep.BaseSimTimeMs)
155   Обновляет MoveData.SettingsFlags операцией &= с ~(uint8)ELayeredMove_ConstantVelocitySettingsFlags::VelocityStartRelative
156   Записывает в MoveData.Velocity значение SyncState->GetOrientation_WorldSpace().RotateVector(MoveData.Velocity)
159 Объявляет — FVector VelocityThisFrame = MoveData.Velocity;
161 Если (MoveData.SettingsFlags & (uint8)ELayeredMove_ConstantVelocitySettingsFlags::VelocityAlwaysRelative)
163   Записывает в VelocityThisFrame значение SyncState->GetOrientation_WorldSpace().RotateVector(MoveData.Velocity)
166 Записывает в OutProposedMove.MixMode значение MixMode
167 Записывает в OutProposedMove.LinearVelocity значение VelocityThisFrame
169 Возвращает true
```

<a id="sym-271083"></a>

## FLayeredMove_JumpImpulseOverDuration::FLayeredMove_JumpImpulseOverDuration

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 177 · function

```
FLayeredMove_JumpImpulseOverDuration::FLayeredMove_JumpImpulseOverDuration()
```

AST · строки 177–182

```
178 Инициализирует — : UpwardsSpeed(0.f)
180 Записывает в DurationMs значение 100.f
181 Записывает в MixMode значение EMoveMixMode::OverrideVelocity
```

<a id="sym-271084"></a>

## FLayeredMove_JumpImpulseOverDuration::GenerateMove

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 185 · function

```
bool FLayeredMove_JumpImpulseOverDuration::GenerateMove(const FMoverTickStartData & SimState,const FMoverTimeStep & TimeStep,const UMoverComponent * MoverComp,UMoverBlackboard * SimBlackboard,FProposedMove & OutProposedMove)
```

AST с фрагментами · строки 185–213

```
187 Объявляет — const FMoverDefaultSyncState* SyncState = SimState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
188 Вызывает check(SyncState)
190 Объявляет — const FVector UpDir = MoverComp->GetUpDirection();
192 Объявляет — const FVector ImpulseVelocity = UpDir * UpwardsSpeed;
195 Если (MixMode == EMoveMixMode::OverrideVelocity)
197   Объявляет — const FVector PriorVelocityWS = SyncState->GetVelocity_WorldSpace();
198   Объявляет — const FVector StartingNonUpwardsVelocity = PriorVelocityWS - PriorVelocityWS.ProjectOnToNormal(UpDir);
201   Объявляет — FVector MovementBaseVelocityWS;
202   Вызывает UBasedMovementUtils::GetMovementBaseVelocityAtPoint(SyncState->GetMovementBase(), MoverComp->GetUpdatedComponent()->GetComponentLocation(), OUT MovementBaseVelocityWS)
204   Записывает в OutProposedMove.LinearVelocity значение StartingNonUpwardsVelocity + ImpulseVelocity + MovementBaseVelocityWS
206 Иначе
208   Вызывает ensureMsgf(false, TEXT("JumpImpulse layered move only supports Override Velocity mix mode and was queued with a different mix mode. Layered move will do nothing."))
209   Возвращает false
212 Возвращает true
```

<a id="sym-271085"></a>

## FLayeredMove_JumpImpulseOverDuration::Clone

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 215 · function

```
FLayeredMoveBase * FLayeredMove_JumpImpulseOverDuration::Clone() const
```

AST · строки 215–219

```
217 Объявляет — FLayeredMove_JumpImpulseOverDuration* CopyPtr = new FLayeredMove_JumpImpulseOverDuration(*this);
218 Возвращает CopyPtr
```

<a id="sym-271086"></a>

## FLayeredMove_JumpImpulseOverDuration::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 221 · function

```
void FLayeredMove_JumpImpulseOverDuration::NetSerialize(FArchive & Ar)
```

AST · строки 221–226

```
223 Вызывает Super::NetSerialize(Ar)
225 Операция — Ar << UpwardsSpeed
```

<a id="sym-271087"></a>

## FLayeredMove_JumpImpulseOverDuration::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 228 · function

```
UScriptStruct * FLayeredMove_JumpImpulseOverDuration::GetScriptStruct() const
```

Возвращает результат FLayeredMove_JumpImpulseOverDuration::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает FLayeredMove_JumpImpulseOverDuration::StaticStruct()
```

<a id="sym-271088"></a>

## FLayeredMove_JumpImpulseOverDuration::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 233 · function

```
FString FLayeredMove_JumpImpulseOverDuration::ToSimpleString() const
```

AST · строки 233–236

```
235 Возвращает FString::Printf(TEXT("JumpImpulseOverDuration"))
```

<a id="sym-271089"></a>

## FLayeredMove_JumpImpulseOverDuration::AddReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 238 · function

```
void FLayeredMove_JumpImpulseOverDuration::AddReferencedObjects(class FReferenceCollector & Collector)
```

Передаёт управление Super::AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 238–241

```
240 Вызывает Super::AddReferencedObjects(Collector)
```

<a id="sym-271090"></a>

## FLayeredMove_JumpTo::FLayeredMove_JumpTo

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 247 · function

```
FLayeredMove_JumpTo::FLayeredMove_JumpTo()
```

AST · строки 247–257

```
248 Инициализирует — : JumpDistance(-1.0f) , JumpHeight(-1.0f) , bUseActorRotation(true) , JumpRotation(ForceInitToZero) , PathOffsetCurve(nullptr) , TimeMappingCurve(nullptr)
255 Записывает в DurationMs значение 1.f
256 Записывает в MixMode значение EMoveMixMode::OverrideVelocity
```

<a id="sym-271091"></a>

## FLayeredMove_JumpTo::GenerateMove

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 259 · function

```
bool FLayeredMove_JumpTo::GenerateMove(const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,const UMoverComponent * MoverComp,UMoverBlackboard * SimBlackboard,FProposedMove & OutProposedMove)
```

AST · строки 259–303

```
261 Объявляет — const FMoverDefaultSyncState* SyncState = StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
262 Вызывает check(SyncState)
264 Если (DurationMs == 0)
266   Вызывает ensureMsgf(false, TEXT("JumpTo expected a non-zero duration."))
267   Возвращает false
270 Объявляет — const float DeltaSeconds = TimeStep.StepMs / 1000.f;
271 Объявляет — float CurrentTimeFraction = (TimeStep.BaseSimTimeMs - StartSimTimeMs) / DurationMs;
272 Объявляет — float TargetTimeFraction = CurrentTimeFraction + DeltaSeconds;
276 Если (TargetTimeFraction > 1.f)
278   Объявляет — float TimeFractionPastAllowable = TargetTimeFraction - 1.0f;
279   Обновляет TargetTimeFraction операцией -= с TimeFractionPastAllowable
280   Обновляет CurrentTimeFraction операцией -= с TimeFractionPastAllowable
283 Объявляет — float CurrentMoveFraction = CurrentTimeFraction;
284 Объявляет — float TargetMoveFraction = TargetTimeFraction;
286 Если (TimeMappingCurve)
288   Записывает в CurrentMoveFraction значение EvaluateFloatCurveAtFraction(*TimeMappingCurve, CurrentMoveFraction)
289   Записывает в TargetMoveFraction значение EvaluateFloatCurveAtFraction(*TimeMappingCurve, TargetMoveFraction)
292 Объявляет — const FRotator Rotation = bUseActorRotation ? SyncState->GetOrientation_WorldSpace() : JumpRotation;
293 Объявляет — const FVector CurrentRelativeLocation = GetRelativeLocation(CurrentMoveFraction, Rotation);
294 Объявляет — const FVector TargetRelativeLocation = GetRelativeLocation(TargetMoveFraction, Rotation);
296 Записывает в OutProposedMove.LinearVelocity значение (TargetRelativeLocation - CurrentRelativeLocation) / DeltaSeconds
296 Операция — ;
297 Если (const TObjectPtr<const UCommonLegacyMovementSettings> CommonLegacySettings = MoverComp->FindSharedSettings<UCommonLegacyMovementSettings>())
299   Записывает в OutProposedMove.PreferredMode значение CommonLegacySettings->AirMovementModeName
302 Возвращает true
```

<a id="sym-271092"></a>

## FLayeredMove_JumpTo::Clone

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 305 · function

```
FLayeredMoveBase * FLayeredMove_JumpTo::Clone() const
```

AST · строки 305–309

```
307 Объявляет — FLayeredMove_JumpTo* CopyPtr = new FLayeredMove_JumpTo(*this);
308 Возвращает CopyPtr
```

<a id="sym-271093"></a>

## FLayeredMove_JumpTo::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 311 · function

```
void FLayeredMove_JumpTo::NetSerialize(FArchive & Ar)
```

AST · строки 311–326

```
313 Вызывает Super::NetSerialize(Ar)
315 Операция — Ar << JumpDistance
316 Операция — Ar << JumpHeight
317 Вызывает Ar.SerializeBits(&bUseActorRotation, 1)
319 Если (!bUseActorRotation)
321   Операция — Ar << JumpRotation
324 Операция — Ar << PathOffsetCurve
325 Операция — Ar << TimeMappingCurve
```

<a id="sym-271094"></a>

## FLayeredMove_JumpTo::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 328 · function

```
UScriptStruct * FLayeredMove_JumpTo::GetScriptStruct() const
```

Возвращает результат FLayeredMove_JumpTo::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 328–331

```
330 Возвращает FLayeredMove_JumpTo::StaticStruct()
```

<a id="sym-271095"></a>

## FLayeredMove_JumpTo::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 333 · function

```
FString FLayeredMove_JumpTo::ToSimpleString() const
```

AST · строки 333–336

```
335 Возвращает FString::Printf(TEXT("JumpTo"))
```

<a id="sym-271096"></a>

## FLayeredMove_JumpTo::AddReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 338 · function

```
void FLayeredMove_JumpTo::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Super::AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 338–341

```
340 Вызывает Super::AddReferencedObjects(Collector)
```

<a id="sym-271097"></a>

## FLayeredMove_JumpTo::GetPathOffset

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 343 · function

```
FVector FLayeredMove_JumpTo::GetPathOffset(const float MoveFraction) const
```

AST · строки 343–372

```
345 Объявляет — FVector PathOffset(FVector::ZeroVector);
346 Если (PathOffsetCurve)
349   Объявляет — float MinCurveTime(0.f);
350   Объявляет — float MaxCurveTime(1.f);
352   Вызывает PathOffsetCurve->GetTimeRange(MinCurveTime, MaxCurveTime)
353   Записывает в PathOffset значение PathOffsetCurve->GetVectorValue(FMath::GetRangeValue(FVector2f(MinCurveTime, MaxCurveTime), MoveFraction))
355 Иначе
360   Объявляет — const float Phi = 2.f*MoveFraction - 1;
361   Объявляет — const float Z = -(Phi*Phi) + 1;
362   Записывает в PathOffset.Z значение Z
366 Если (JumpHeight >= 0.f)
368   Обновляет PathOffset.Z операцией *= с JumpHeight
371 Возвращает PathOffset
```

<a id="sym-271098"></a>

## FLayeredMove_JumpTo::EvaluateFloatCurveAtFraction

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 374 · function

```
float FLayeredMove_JumpTo::EvaluateFloatCurveAtFraction(const UCurveFloat & Curve,const float Fraction) const
```

AST · строки 374–381

```
376 Объявляет — float MinCurveTime(0.f);
377 Объявляет — float MaxCurveTime(1.f);
379 Вызывает Curve.GetTimeRange(MinCurveTime, MaxCurveTime)
380 Возвращает Curve.GetFloatValue(FMath::GetRangeValue(FVector2f(MinCurveTime, MaxCurveTime), Fraction))
```

<a id="sym-271099"></a>

## FLayeredMove_JumpTo::GetRelativeLocation

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 383 · function

```
FVector FLayeredMove_JumpTo::GetRelativeLocation(float MoveFraction,const FRotator & Rotator) const
```

AST · строки 383–392

```
386 Объявляет — FRotator FacingRotation(Rotator);
387 Записывает в FacingRotation.Pitch значение 0.f
389 Объявляет — const FVector RelativeLocationFacingSpace = FVector(MoveFraction * JumpDistance, 0.f, 0.f) + GetPathOffset(MoveFraction);
391 Возвращает FacingRotation.RotateVector(RelativeLocationFacingSpace)
```

<a id="sym-271100"></a>

## FLayeredMove_MoveTo::FLayeredMove_MoveTo

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 398 · function

```
FLayeredMove_MoveTo::FLayeredMove_MoveTo()
```

AST · строки 398–407

```
399 Инициализирует — : StartLocation(ForceInitToZero) , TargetLocation(ForceInitToZero) , bRestrictSpeedToExpected(false) , PathOffsetCurve(nullptr) , TimeMappingCurve(nullptr)
405 Записывает в DurationMs значение 1000.f
406 Записывает в MixMode значение EMoveMixMode::OverrideVelocity
```

<a id="sym-271101"></a>

## FLayeredMove_MoveTo::GetPathOffsetInWorldSpace

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 409 · function

```
FVector FLayeredMove_MoveTo::GetPathOffsetInWorldSpace(const float MoveFraction) const
```

AST · строки 409–426

```
411 Если (PathOffsetCurve)
413   Объявляет — float MinCurveTime(0.f);
414   Объявляет — float MaxCurveTime(1.f);
416   Вызывает PathOffsetCurve->GetTimeRange(MinCurveTime, MaxCurveTime)
419   Объявляет — const FVector PathOffsetInFacingSpace = PathOffsetCurve->GetVectorValue(FMath::GetRangeValue(FVector2f(MinCurveTime, MaxCurveTime), MoveFraction));
419   Операция — ;
420   Объявляет — FRotator FacingRotation((TargetLocation-StartLocation).Rotation());
421   Записывает в FacingRotation.Pitch значение 0.f
422   Возвращает FacingRotation.RotateVector(PathOffsetInFacingSpace)
425 Возвращает FVector::ZeroVector
```

<a id="sym-271102"></a>

## FLayeredMove_MoveTo::EvaluateFloatCurveAtFraction

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 428 · function

```
float FLayeredMove_MoveTo::EvaluateFloatCurveAtFraction(const UCurveFloat & Curve,const float Fraction) const
```

AST · строки 428–435

```
430 Объявляет — float MinCurveTime(0.f);
431 Объявляет — float MaxCurveTime(1.f);
433 Вызывает Curve.GetTimeRange(MinCurveTime, MaxCurveTime)
434 Возвращает Curve.GetFloatValue(FMath::GetRangeValue(FVector2f(MinCurveTime, MaxCurveTime), Fraction))
```

<a id="sym-271103"></a>

## FLayeredMove_MoveTo::GenerateMove

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 437 · function

```
bool FLayeredMove_MoveTo::GenerateMove(const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,const UMoverComponent * MoverComp,UMoverBlackboard * SimBlackboard,FProposedMove & OutProposedMove)
```

AST · строки 437–483

```
439 Записывает в OutProposedMove.MixMode значение MixMode
441 Объявляет — const float DeltaSeconds = TimeStep.StepMs / 1000.f;
443 Объявляет — float MoveFraction = (TimeStep.BaseSimTimeMs - StartSimTimeMs) / DurationMs;
445 Если (TimeMappingCurve)
447   Записывает в MoveFraction значение EvaluateFloatCurveAtFraction(*TimeMappingCurve, MoveFraction)
450 Объявляет — const AActor* MoverActor = MoverComp->GetOwner();
452 Объявляет — FVector CurrentTargetLocation = FMath::Lerp<FVector, float>(StartLocation, TargetLocation, MoveFraction);
453 Объявляет — FVector PathOffset = GetPathOffsetInWorldSpace(MoveFraction);
454 Обновляет CurrentTargetLocation операцией += с PathOffset
456 Объявляет — const FVector CurrentLocation = MoverActor->GetActorLocation();
458 Объявляет — FVector Velocity = (CurrentTargetLocation - CurrentLocation) / DeltaSeconds;
460 Если (bRestrictSpeedToExpected && !Velocity.IsNearlyZero(UE_KINDA_SMALL_NUMBER))
463   Объявляет — const float PreviousMoveFraction = (TimeStep.BaseSimTimeMs - StartSimTimeMs - TimeStep.StepMs) / DurationMs;
464   Объявляет — FVector CurrentExpectedLocation = FMath::Lerp<FVector, float>(StartLocation, TargetLocation, PreviousMoveFraction);
465   Обновляет CurrentExpectedLocation операцией += с GetPathOffsetInWorldSpace(PreviousMoveFraction)
468   Объявляет — const FVector ExpectedForce = (CurrentTargetLocation - CurrentExpectedLocation) / DeltaSeconds;
469   Объявляет — const float ExpectedSpeed = ExpectedForce.Size();
470   Объявляет — const float CurrentSpeedSqr = Velocity.SizeSquared();
472   Объявляет — const float ErrorAllowance = 0.5f;
473   Если (CurrentSpeedSqr > FMath::Square(ExpectedSpeed + ErrorAllowance))
475     Вызывает Velocity.Normalize()
476     Обновляет Velocity операцией *= с ExpectedSpeed
480 Записывает в OutProposedMove.LinearVelocity значение Velocity
482 Возвращает true
```

<a id="sym-271104"></a>

## FLayeredMove_MoveTo::Clone

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 485 · function

```
FLayeredMoveBase * FLayeredMove_MoveTo::Clone() const
```

AST · строки 485–489

```
487 Объявляет — FLayeredMove_MoveTo* CopyPtr = new FLayeredMove_MoveTo(*this);
488 Возвращает CopyPtr
```

<a id="sym-271105"></a>

## FLayeredMove_MoveTo::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 491 · function

```
void FLayeredMove_MoveTo::NetSerialize(FArchive & Ar)
```

AST · строки 491–500

```
493 Вызывает Super::NetSerialize(Ar)
495 Операция — Ar << StartLocation
496 Операция — Ar << TargetLocation
497 Операция — Ar << bRestrictSpeedToExpected
498 Операция — Ar << PathOffsetCurve
499 Операция — Ar << TimeMappingCurve
```

<a id="sym-271106"></a>

## FLayeredMove_MoveTo::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 502 · function

```
UScriptStruct * FLayeredMove_MoveTo::GetScriptStruct() const
```

Возвращает результат FLayeredMove_MoveTo::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 502–505

```
504 Возвращает FLayeredMove_MoveTo::StaticStruct()
```

<a id="sym-271107"></a>

## FLayeredMove_MoveTo::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 507 · function

```
FString FLayeredMove_MoveTo::ToSimpleString() const
```

AST · строки 507–510

```
509 Возвращает FString::Printf(TEXT("Move To"))
```

<a id="sym-271108"></a>

## FLayeredMove_MoveTo::AddReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 512 · function

```
void FLayeredMove_MoveTo::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Super::AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 512–515

```
514 Вызывает Super::AddReferencedObjects(Collector)
```

<a id="sym-271109"></a>

## FLayeredMove_MoveToDynamic::FLayeredMove_MoveToDynamic

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 521 · function

```
FLayeredMove_MoveToDynamic::FLayeredMove_MoveToDynamic()
```

AST · строки 521–531

```
522 Инициализирует — : LocationActor(nullptr)
524 Записывает в StartLocation значение FVector::ZeroVector
525 Записывает в TargetLocation значение FVector::ZeroVector
526 Записывает в bRestrictSpeedToExpected значение false
527 Записывает в PathOffsetCurve значение nullptr
528 Записывает в TimeMappingCurve значение nullptr
529 Записывает в DurationMs значение 1000.f
530 Записывает в MixMode значение EMoveMixMode::OverrideVelocity
```

<a id="sym-271110"></a>

## FLayeredMove_MoveToDynamic::GenerateMove

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 533 · function

```
bool FLayeredMove_MoveToDynamic::GenerateMove(const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,const UMoverComponent * MoverComp,UMoverBlackboard * SimBlackboard,FProposedMove & OutProposedMove)
```

AST · строки 533–541

```
535 Если (LocationActor)
537   Записывает в TargetLocation значение LocationActor->GetActorLocation()
540 Возвращает Super::GenerateMove(StartState, TimeStep, MoverComp, SimBlackboard, OutProposedMove)
```

<a id="sym-271111"></a>

## FLayeredMove_MoveToDynamic::Clone

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 543 · function

```
FLayeredMoveBase * FLayeredMove_MoveToDynamic::Clone() const
```

AST · строки 543–547

```
545 Объявляет — FLayeredMove_MoveToDynamic* CopyPtr = new FLayeredMove_MoveToDynamic(*this);
546 Возвращает CopyPtr
```

<a id="sym-271112"></a>

## FLayeredMove_MoveToDynamic::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 549 · function

```
void FLayeredMove_MoveToDynamic::NetSerialize(FArchive & Ar)
```

AST · строки 549–554

```
551 Вызывает Super::NetSerialize(Ar)
553 Операция — Ar << LocationActor
```

<a id="sym-271113"></a>

## FLayeredMove_MoveToDynamic::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 556 · function

```
UScriptStruct * FLayeredMove_MoveToDynamic::GetScriptStruct() const
```

Возвращает результат FLayeredMove_MoveToDynamic::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 556–559

```
558 Возвращает FLayeredMove_MoveToDynamic::StaticStruct()
```

<a id="sym-271114"></a>

## FLayeredMove_MoveToDynamic::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 561 · function

```
FString FLayeredMove_MoveToDynamic::ToSimpleString() const
```

AST · строки 561–564

```
563 Возвращает FString::Printf(TEXT("Move To Dynamic"))
```

<a id="sym-271115"></a>

## FLayeredMove_MoveToDynamic::AddReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 566 · function

```
void FLayeredMove_MoveToDynamic::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Super::AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 566–569

```
568 Вызывает Super::AddReferencedObjects(Collector)
```

<a id="sym-271116"></a>

## FLayeredMove_RadialImpulse::FLayeredMove_RadialImpulse

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 575 · function

```
FLayeredMove_RadialImpulse::FLayeredMove_RadialImpulse()
```

AST · строки 575–589

```
576 Инициализирует — : Location(ForceInitToZero) , LocationActor(nullptr) , Radius(1.f) , Magnitude(0.f) , bIsPush(true) , bNoVerticalVelocity(false) , DistanceFalloff(nullptr) , MagnitudeOverTime(nullptr) , bUseFixedWorldDirection(false) , FixedWorldDirection(ForceInitToZero)
587 Записывает в DurationMs значение 0.f
588 Записывает в MixMode значение EMoveMixMode::AdditiveVelocity
```

<a id="sym-271117"></a>

## FLayeredMove_RadialImpulse::GenerateMove

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 591 · function

```
bool FLayeredMove_RadialImpulse::GenerateMove(const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,const UMoverComponent * MoverComp,UMoverBlackboard * SimBlackboard,FProposedMove & OutProposedMove)
```

AST · строки 591–651

```
593 Объявляет — const FMoverDefaultSyncState* SyncState = StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
594 Вызывает check(SyncState)
596 Объявляет — const FVector CharacterLocation = SyncState->GetLocation_WorldSpace();
597 Объявляет — FVector Velocity = FVector::ZeroVector;
598 Объявляет — const FVector VelocityLocation = LocationActor ? LocationActor->GetActorLocation() : Location;
599 Объявляет — float Distance = FVector::Dist(VelocityLocation, CharacterLocation);
601 Если (Distance < Radius)
604   Объявляет — float CurrentMagnitude = Magnitude;
606   Объявляет — float AdditiveMagnitudeFactor = 1.f;
607   Если (DistanceFalloff)
609     Объявляет — const float DistanceFactor = DistanceFalloff->GetFloatValue(FMath::Clamp(Distance / Radius, 0.f, 1.f));
610     Обновляет AdditiveMagnitudeFactor операцией -= с (1.f - DistanceFactor)
613   Если (MagnitudeOverTime && DurationMs > 0)
615     Объявляет — const double TimeValue = FMath::Clamp((TimeStep.BaseSimTimeMs - StartSimTimeMs) / DurationMs, 0.0, 1.0);
616     Объявляет — const float TimeFactor = MagnitudeOverTime->GetFloatValue(TimeValue);
617     Обновляет AdditiveMagnitudeFactor операцией -= с (1.f - TimeFactor)
620   Записывает в CurrentMagnitude значение Magnitude * FMath::Clamp(AdditiveMagnitudeFactor, 0.f, 1.f)
623   Если (bUseFixedWorldDirection)
625     Записывает в Velocity значение FixedWorldDirection.Vector() * CurrentMagnitude
627   Иначе
629     Записывает в Velocity значение (VelocityLocation - CharacterLocation).GetSafeNormal() * CurrentMagnitude
631     Если (bIsPush)
633       Обновляет Velocity операцией *= с -1.f
637   Если (bNoVerticalVelocity)
639     Объявляет — const FPlane MovementPlane(FVector::ZeroVector, MoverComp->GetUpDirection());
640     Записывает в Velocity значение UMovementUtils::ConstrainToPlane(Velocity, MovementPlane)
643 Иначе
645   Возвращает false
648 Записывает в OutProposedMove.LinearVelocity значение Velocity
650 Возвращает true
```

<a id="sym-271118"></a>

## FLayeredMove_RadialImpulse::Clone

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 653 · function

```
FLayeredMoveBase * FLayeredMove_RadialImpulse::Clone() const
```

AST · строки 653–657

```
655 Объявляет — FLayeredMove_RadialImpulse* CopyPtr = new FLayeredMove_RadialImpulse(*this);
656 Возвращает CopyPtr
```

<a id="sym-271119"></a>

## FLayeredMove_RadialImpulse::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 659 · function

```
void FLayeredMove_RadialImpulse::NetSerialize(FArchive & Ar)
```

AST · строки 659–676

```
661 Вызывает Super::NetSerialize(Ar)
663 Операция — Ar << Location
664 Операция — Ar << LocationActor
665 Операция — Ar << Radius
666 Операция — Ar << Magnitude
667 Операция — Ar << bIsPush
668 Операция — Ar << bNoVerticalVelocity
669 Операция — Ar << DistanceFalloff
670 Операция — Ar << MagnitudeOverTime
671 Операция — Ar << bUseFixedWorldDirection
672 Если (bUseFixedWorldDirection)
674   Операция — Ar << FixedWorldDirection
```

<a id="sym-271120"></a>

## FLayeredMove_RadialImpulse::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 678 · function

```
UScriptStruct * FLayeredMove_RadialImpulse::GetScriptStruct() const
```

Возвращает результат FLayeredMove_RadialImpulse::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 678–681

```
680 Возвращает FLayeredMove_RadialImpulse::StaticStruct()
```

<a id="sym-271121"></a>

## FLayeredMove_RadialImpulse::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 683 · function

```
FString FLayeredMove_RadialImpulse::ToSimpleString() const
```

AST · строки 683–686

```
685 Возвращает FString::Printf(TEXT("Radial Impulse"))
```

<a id="sym-271122"></a>

## FLayeredMove_RadialImpulse::AddReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/BasicLayeredMoves.cpp, строка 688 · function

```
void FLayeredMove_RadialImpulse::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Super::AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 688–691

```
690 Вызывает Super::AddReferencedObjects(Collector)
```

<a id="sym-271123"></a>

## FLaunchMoveData::ActivateFromContext

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/LaunchMove.cpp, строка 8 · function

```
void FLaunchMoveData::ActivateFromContext(const FLayeredMoveActivationParams * ActivationParams)
```

AST · строки 8–19

```
10 Если (ActivationParams)
12   Если (const FLaunchMoveActivationParams* LaunchMoveActivationParams = static_cast<const FLaunchMoveActivationParams*>(ActivationParams))
14     Записывает в LaunchVelocity значение LaunchMoveActivationParams->LaunchVelocity
15     Записывает в DurationMs значение LaunchMoveActivationParams->DurationMs
16     Записывает в ForceMovementMode значение LaunchMoveActivationParams->ForceMovementMode
```

<a id="sym-271124"></a>

## FLaunchMoveData::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/LaunchMove.cpp, строка 21 · function

```
void FLaunchMoveData::NetSerialize(FArchive & Ar)
```

AST · строки 21–39

```
23 Вызывает Super::NetSerialize(Ar)
25 Вызывает SerializePackedVector<10, 16>(LaunchVelocity, Ar)
27 Объявляет — bool bUsingForcedMovementMode = !ForceMovementMode.IsNone();
29 Вызывает Ar.SerializeBits(&bUsingForcedMovementMode, 1)
31 Если (bUsingForcedMovementMode)
33   Операция — Ar << ForceMovementMode
35 Иначе
37   Записывает в ForceMovementMode значение NAME_None
```

<a id="sym-271125"></a>

## ULaunchMoveLogic::ULaunchMoveLogic

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/LaunchMove.cpp, строка 41 · function

```
ULaunchMoveLogic::ULaunchMoveLogic()
```

AST · строки 41–46

```
43 Записывает в DefaultDurationMs значение 0.f
44 Записывает в MixMode значение EMoveMixMode::OverrideVelocity
45 Записывает в InstancedDataStructType значение FLaunchMoveData::StaticStruct()
```

<a id="sym-271126"></a>

## ULaunchMoveLogic::GenerateMove_Implementation

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/LaunchMove.cpp, строка 48 · function

```
bool ULaunchMoveLogic::GenerateMove_Implementation(const FMoverTimeStep & TimeStep,UMoverBlackboard * SimBlackboard,const FMoverTickStartData & StartState,FProposedMove & OutProposedMove)
```

Возвращает результат GenerateMove_Async_Implementation с аргументами TimeStep, SimBlackboard, StartState, OutProposedMove. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает GenerateMove_Async_Implementation(TimeStep, SimBlackboard, StartState, OutProposedMove)
```

<a id="sym-271127"></a>

## ULaunchMoveLogic::GenerateMove_Async_Implementation

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/LaunchMove.cpp, строка 53 · function

```
bool ULaunchMoveLogic::GenerateMove_Async_Implementation(const FMoverTimeStep & TimeStep,UMoverBlackboard * SimBlackboard,const FMoverTickStartData & StartState,FProposedMove & OutProposedMove)
```

AST · строки 53–62

```
55 Объявляет — const FLaunchMoveData& LaunchMoveData = AccessExecutionMoveData<FLaunchMoveData>();
57 Записывает в OutProposedMove.MixMode значение MixMode
58 Записывает в OutProposedMove.LinearVelocity значение LaunchMoveData.LaunchVelocity
59 Записывает в OutProposedMove.PreferredMode значение LaunchMoveData.ForceMovementMode
61 Возвращает true
```

<a id="sym-271128"></a>

## FLayeredMove_Launch::GenerateMove_Async

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/LaunchMove.cpp, строка 64 · function

```
bool FLayeredMove_Launch::GenerateMove_Async(const FMoverTickStartData & SimState,const FMoverTimeStep & TimeStep,UMoverBlackboard * SimBlackboard,FProposedMove & OutProposedMove)
```

AST · строки 64–70

```
66 Записывает в OutProposedMove.MixMode значение MixMode
67 Записывает в OutProposedMove.LinearVelocity значение LaunchVelocity
68 Записывает в OutProposedMove.PreferredMode значение ForceMovementMode
69 Возвращает true
```

<a id="sym-271129"></a>

## FLayeredMove_Launch::FLayeredMove_Launch

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/LaunchMove.cpp, строка 72 · function

```
FLayeredMove_Launch::FLayeredMove_Launch()
```

AST · строки 72–76

```
74 Записывает в DurationMs значение 0.f
75 Записывает в MixMode значение EMoveMixMode::OverrideVelocity
```

<a id="sym-271130"></a>

## FLayeredMove_Launch::GenerateMove

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/LaunchMove.cpp, строка 78 · function

```
bool FLayeredMove_Launch::GenerateMove(const FMoverTickStartData & SimState,const FMoverTimeStep & TimeStep,const UMoverComponent * MoverComp,UMoverBlackboard * SimBlackboard,FProposedMove & OutProposedMove)
```

Возвращает результат GenerateMove_Async с аргументами SimState, TimeStep, SimBlackboard, OutProposedMove. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает GenerateMove_Async(SimState, TimeStep, SimBlackboard, OutProposedMove)
```

<a id="sym-271131"></a>

## FLayeredMove_Launch::Clone

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/LaunchMove.cpp, строка 83 · function

```
FLayeredMoveBase * FLayeredMove_Launch::Clone() const
```

AST · строки 83–87

```
85 Объявляет — FLayeredMove_Launch* CopyPtr = new FLayeredMove_Launch(*this);
86 Возвращает CopyPtr
```

<a id="sym-271132"></a>

## FLayeredMove_Launch::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/LaunchMove.cpp, строка 89 · function

```
void FLayeredMove_Launch::NetSerialize(FArchive & Ar)
```

AST · строки 89–104

```
91 Вызывает Super::NetSerialize(Ar)
93 Вызывает SerializePackedVector<10, 16>(LaunchVelocity, Ar)
95 Объявляет — bool bUsingForcedMovementMode = !ForceMovementMode.IsNone();
97 Вызывает Ar.SerializeBits(&bUsingForcedMovementMode, 1)
99 Если (bUsingForcedMovementMode)
101   Операция — Ar << ForceMovementMode
```

<a id="sym-271133"></a>

## FLayeredMove_Launch::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/LaunchMove.cpp, строка 106 · function

```
UScriptStruct * FLayeredMove_Launch::GetScriptStruct() const
```

Возвращает результат FLayeredMove_Launch::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает FLayeredMove_Launch::StaticStruct()
```

<a id="sym-271134"></a>

## FLayeredMove_Launch::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/LaunchMove.cpp, строка 111 · function

```
FString FLayeredMove_Launch::ToSimpleString() const
```

AST · строки 111–114

```
113 Возвращает FString::Printf(TEXT("Launch"))
```

<a id="sym-271135"></a>

## FLayeredMove_Launch::AddReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/LaunchMove.cpp, строка 116 · function

```
void FLayeredMove_Launch::AddReferencedObjects(class FReferenceCollector & Collector)
```

Передаёт управление Super::AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает Super::AddReferencedObjects(Collector)
```

<a id="sym-271136"></a>

## FMoverAnimMontageState::Reset

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/MontageStateProvider.cpp, строка 9 · function

```
void FMoverAnimMontageState::Reset()
```

AST · строки 9–17

```
11 Записывает в Montage значение nullptr
12 Записывает в BlendOutTimeSeconds значение 0.f
13 Записывает в bEnableAutoBlendOut значение true
14 Ветка препроцессора — #if !UE_BUILD_SHIPPING
15   Записывает в Debug_MontageName значение NAME_None
```

<a id="sym-271137"></a>

## FMoverAnimMontageState::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/MontageStateProvider.cpp, строка 19 · function

```
void FMoverAnimMontageState::NetSerialize(FArchive & Ar)
```

AST · строки 19–87

```
21 Операция — Ar << Montage
23 Объявляет — uint8 bHasNonDefaultStartingPosition = 0;
24 Объявляет — uint8 bHasNonDefaultPlayRate = 0;
26 Если (Ar.IsSaving())
28   Записывает в bHasNonDefaultStartingPosition значение (StartingMontagePosition != 0.0f)
29   Записывает в bHasNonDefaultPlayRate значение (PlayRate != 1.0f)
32 Вызывает Ar.SerializeBits(&bHasNonDefaultStartingPosition, 1)
33 Вызывает Ar.SerializeBits(&bHasNonDefaultPlayRate, 1)
35 Если (bHasNonDefaultStartingPosition)
37   Операция — Ar << StartingMontagePosition
39 Иначе
41   Записывает в StartingMontagePosition значение 0.0f
44 Если (bHasNonDefaultPlayRate)
46   Операция — Ar << PlayRate
48 Иначе
50   Записывает в PlayRate значение 1.0f
53 Операция — Ar << CurrentPosition
57 Объявляет — uint8 bHasBlendOutData = 0;
58 Если (Ar.IsSaving())
60   Записывает в bHasBlendOutData значение (BlendOutTimeSeconds > 0.f || !bEnableAutoBlendOut) ? 1 : 0
62 Вызывает Ar.SerializeBits(&bHasBlendOutData, 1)
63 Если (bHasBlendOutData)
65   Операция — Ar << BlendOutTimeSeconds
66   Объявляет — uint8 bEnableAutoBlendOutBit = bEnableAutoBlendOut ? 1 : 0;
67   Вызывает Ar.SerializeBits(&bEnableAutoBlendOutBit, 1)
68   Если (Ar.IsLoading())
70     Записывает в bEnableAutoBlendOut значение (bEnableAutoBlendOutBit != 0)
73 Иначе
73   Если (Ar.IsLoading())
75     Записывает в BlendOutTimeSeconds значение 0.f
76     Записывает в bEnableAutoBlendOut значение true
79 Ветка препроцессора — #if !UE_BUILD_SHIPPING
80   Если (Ar.IsLoading())
84     Записывает в Debug_MontageName значение Montage ? Montage->GetFName() : NAME_None
```

<a id="sym-271138"></a>

## FLayeredMove_MultiJump::FLayeredMove_MultiJump

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/MultiJumpLayeredMove.cpp, строка 11 · function

```
FLayeredMove_MultiJump::FLayeredMove_MultiJump()
```

AST · строки 11–19

```
12 Инициализирует — : MaximumInAirJumps(1) , UpwardsSpeed(800) , JumpsInAirRemaining(-1) , TimeOfLastJumpMS(0)
17 Записывает в DurationMs значение -1.f
18 Записывает в MixMode значение EMoveMixMode::OverrideVelocity
```

<a id="sym-271139"></a>

## FLayeredMove_MultiJump::WantsToJump

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/MultiJumpLayeredMove.cpp, строка 21 · function

```
bool FLayeredMove_MultiJump::WantsToJump(const FMoverInputCmdContext & InputCmd)
```

AST · строки 21–29

```
23 Если (const FCharacterDefaultInputs* CharacterInputs = InputCmd.InputCollection.FindDataByType<FCharacterDefaultInputs>())
25   Возвращает CharacterInputs->bIsJumpJustPressed
28 Возвращает false
```

<a id="sym-271140"></a>

## FLayeredMove_MultiJump::GenerateMove

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/MultiJumpLayeredMove.cpp, строка 31 · function

```
bool FLayeredMove_MultiJump::GenerateMove(const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,const UMoverComponent * MoverComp,UMoverBlackboard * SimBlackboard,FProposedMove & OutProposedMove)
```

AST с фрагментами · строки 31–85

```
33 Объявляет — const FCharacterDefaultInputs* CharacterInputs = StartState.InputCmd.InputCollection.FindDataByType<FCharacterDefaultInputs>();
34 Объявляет — const FMoverDefaultSyncState* SyncState = StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
35 Вызывает check(SyncState)
37 Записывает в OutProposedMove.MixMode значение MixMode
39 Объявляет — FFloorCheckResult FloorHitResult;
40 Объявляет — bool bValidBlackboard = SimBlackboard->TryGet(CommonBlackboard::LastFloorResult, OUT FloorHitResult);
42 Если (FMath::IsNearlyEqual(StartSimTimeMs, TimeStep.BaseSimTimeMs))
44   Записывает в JumpsInAirRemaining значение MaximumInAirJumps
47 Объявляет — bool bPerformedJump = false;
48 Если (CharacterInputs && CharacterInputs->bIsJumpJustPressed)
50   Если (StartSimTimeMs == TimeStep.BaseSimTimeMs)
53     Если (bValidBlackboard && FloorHitResult.IsWalkableFloor())
55       Записывает в bPerformedJump значение PerformJump(SyncState, TimeStep, MoverComp, OutProposedMove)
56       Возвращает bPerformedJump
61   Если (TimeStep.BaseSimTimeMs > TimeOfLastJumpMS && JumpsInAirRemaining > 0)
63     Операция — JumpsInAirRemaining--
64     Записывает в bPerformedJump значение PerformJump(SyncState, TimeStep, MoverComp, OutProposedMove)
66   Иначе
69     Записывает в OutProposedMove.MixMode значение EMoveMixMode::AdditiveVelocity
72 Иначе
75   Записывает в OutProposedMove.MixMode значение EMoveMixMode::AdditiveVelocity
79 Если ((bValidBlackboard && FloorHitResult.IsWalkableFloor() && StartSimTimeMs < TimeStep.BaseSimTimeMs) || JumpsInAirRemaining <= 0)
81   Записывает в DurationMs значение 0
84 Возвращает bPerformedJump
```

<a id="sym-271141"></a>

## FLayeredMove_MultiJump::Clone

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/MultiJumpLayeredMove.cpp, строка 87 · function

```
FLayeredMoveBase * FLayeredMove_MultiJump::Clone() const
```

AST · строки 87–91

```
89 Объявляет — FLayeredMove_MultiJump* CopyPtr = new FLayeredMove_MultiJump(*this);
90 Возвращает CopyPtr
```

<a id="sym-271142"></a>

## FLayeredMove_MultiJump::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/MultiJumpLayeredMove.cpp, строка 93 · function

```
void FLayeredMove_MultiJump::NetSerialize(FArchive & Ar)
```

AST · строки 93–101

```
95 Вызывает Super::NetSerialize(Ar)
97 Операция — Ar << MaximumInAirJumps
98 Операция — Ar << UpwardsSpeed
99 Операция — Ar << JumpsInAirRemaining
100 Операция — Ar << TimeOfLastJumpMS
```

<a id="sym-271143"></a>

## FLayeredMove_MultiJump::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/MultiJumpLayeredMove.cpp, строка 103 · function

```
UScriptStruct * FLayeredMove_MultiJump::GetScriptStruct() const
```

Возвращает результат FLayeredMove_MultiJump::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает FLayeredMove_MultiJump::StaticStruct()
```

<a id="sym-271144"></a>

## FLayeredMove_MultiJump::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/MultiJumpLayeredMove.cpp, строка 108 · function

```
FString FLayeredMove_MultiJump::ToSimpleString() const
```

AST · строки 108–111

```
110 Возвращает FString::Printf(TEXT("Multi-jump"))
```

<a id="sym-271145"></a>

## FLayeredMove_MultiJump::AddReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/MultiJumpLayeredMove.cpp, строка 113 · function

```
void FLayeredMove_MultiJump::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Super::AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает Super::AddReferencedObjects(Collector)
```

<a id="sym-271146"></a>

## FLayeredMove_MultiJump::PerformJump

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/MultiJumpLayeredMove.cpp, строка 118 · function

```
bool FLayeredMove_MultiJump::PerformJump(const FMoverDefaultSyncState * SyncState,const FMoverTimeStep & TimeStep,const UMoverComponent * MoverComp,FProposedMove & OutProposedMove)
```

AST с фрагментами · строки 118–159

```
120 Записывает в TimeOfLastJumpMS значение TimeStep.BaseSimTimeMs
121 Если (const TObjectPtr<const UCommonLegacyMovementSettings> CommonLegacySettings = MoverComp->FindSharedSettings<UCommonLegacyMovementSettings>())
123   Записывает в OutProposedMove.PreferredMode значение CommonLegacySettings->AirMovementModeName
126 Объявляет — const FVector UpDir = MoverComp->GetUpDirection();
128 Объявляет — const FVector ImpulseVelocity = UpDir * UpwardsSpeed;
130 Выбор ветви — switch (MixMode)
132   Ветка EMoveMixMode::AdditiveVelocity
134     Записывает в OutProposedMove.LinearVelocity значение ImpulseVelocity
135     Выходит из ближайшего цикла или switch — break;
138   Ветка EMoveMixMode::OverrideAll
139   Ветка EMoveMixMode::OverrideVelocity
142     Объявляет — const FVector PriorVelocityWS = SyncState->GetVelocity_WorldSpace();
143     Объявляет — const FVector StartingNonUpwardsVelocity = PriorVelocityWS - PriorVelocityWS.ProjectOnToNormal(UpDir);
146     Объявляет — FVector MovementBaseVelocityWS;
147     Вызывает UBasedMovementUtils::GetMovementBaseVelocityAtPoint(SyncState->GetMovementBase(), MoverComp->GetUpdatedComponent()->GetComponentLocation(), OUT MovementBaseVelocityWS)
149     Записывает в OutProposedMove.LinearVelocity значение StartingNonUpwardsVelocity + ImpulseVelocity + MovementBaseVelocityWS
150     Выходит из ближайшего цикла или switch — break;
153   Ветка default
154     Вызывает ensureMsgf(false, TEXT("Multi-Jump layered move has an invalid MixMode and will do nothing."))
155     Возвращает false
158 Возвращает true
```

<a id="sym-271147"></a>

## FLayeredMove_RootMotionAttribute::FLayeredMove_RootMotionAttribute

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/RootMotionAttributeLayeredMove.cpp, строка 44 · function

```
FLayeredMove_RootMotionAttribute::FLayeredMove_RootMotionAttribute()
```

AST · строки 44–48

```
46 Записывает в DurationMs значение -1.f
47 Записывает в MixMode значение EMoveMixMode::OverrideAll
```

<a id="sym-271148"></a>

## FLayeredMove_RootMotionAttribute::GenerateMove

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/RootMotionAttributeLayeredMove.cpp, строка 50 · function

```
bool FLayeredMove_RootMotionAttribute::GenerateMove(const FMoverTickStartData & SimState,const FMoverTimeStep & TimeStep,const UMoverComponent * MoverComp,UMoverBlackboard * SimBlackboard,FProposedMove & OutProposedMove)
```

AST · строки 50–191

```
52 Ветка препроцессора — #if !UE_BUILD_SHIPPING
53   Если (CVarDisableRootMotionAttrContributions->GetBool())
55     Возвращает false
59 Объявляет — const float DeltaSeconds = TimeStep.StepMs / 1000.f;
61 Объявляет — bool bDidAttrHaveRootMotion = false;
62 Объявляет — FTransform LocalRootMotion;
63 Объявляет — bool bHasValidWarpingContext = false;
64 Объявляет — FMotionWarpingUpdateContext WarpingContext;
66 Если (!TimeStep.bIsResimulating)
69   Записывает в bDidAttrHaveRootMotionForResim значение false
70   Записывает в LocalRootMotionForResim значение FTransform::Identity
71   Записывает в WarpingContextForResim значение FMotionWarpingUpdateContext()
74   Объявляет — const USkeletalMeshComponent* Mesh = Cast<const USkeletalMeshComponent>(MoverComp->GetPrimaryVisualComponent());
76   Если (Mesh)
79     Если (const FTransformAnimationAttribute* RootMotionAttribute = Mesh->GetCustomAttributes().Find<FTransformAnimationAttribute>(RootMotionAttributeId))
83       Записывает в LocalRootMotion значение RootMotionAttribute->Value
84       Вызывает LocalRootMotion.SetScale3D(FVector::OneVector)
85       Записывает в bDidAttrHaveRootMotion значение true
89   Объявляет — static const bool bShouldWarpFromMontage = true;
91   Если (bDidAttrHaveRootMotion && bShouldWarpFromMontage)
94     Объявляет — const FAnimMontageInstance* RootMotionMontageInstance = Mesh && Mesh->GetAnimInstance() ? Mesh->GetAnimInstance()->GetRootMotionMontageInstance() : nullptr;
96     Если (RootMotionMontageInstance)
98       Объявляет — const UAnimMontage* Montage = RootMotionMontageInstance->Montage;
100       Записывает в WarpingContext.DeltaSeconds значение DeltaSeconds
101       Записывает в WarpingContext.Animation значение Montage
102       Записывает в WarpingContext.CurrentPosition значение RootMotionMontageInstance->GetPosition()
103       Записывает в WarpingContext.PreviousPosition значение RootMotionMontageInstance->GetPreviousPosition()
104       Записывает в WarpingContext.Weight значение RootMotionMontageInstance->GetWeight()
105       Записывает в WarpingContext.PlayRate значение RootMotionMontageInstance->Montage->RateScale * RootMotionMontageInstance->GetPlayRate()
107       Записывает в bHasValidWarpingContext значение true
113   Записывает в bDidAttrHaveRootMotionForResim значение bDidAttrHaveRootMotion
114   Записывает в LocalRootMotionForResim значение LocalRootMotion
116   Если (bHasValidWarpingContext)
118     Записывает в WarpingContextForResim значение WarpingContext
123 Иначе
126   Записывает в bDidAttrHaveRootMotion значение bDidAttrHaveRootMotionForResim
127   Записывает в LocalRootMotion значение LocalRootMotionForResim
128   Записывает в bHasValidWarpingContext значение WarpingContextForResim.Animation != nullptr
129   Записывает в WarpingContext значение WarpingContextForResim
132 Если (bDidAttrHaveRootMotion)
134   Объявляет — const FMoverDefaultSyncState* SyncState = SimState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
135   Объявляет — const FCharacterDefaultInputs* InputCmd = SimState.InputCmd.InputCollection.FindDataByType<FCharacterDefaultInputs>();
137   Если (!bHasValidWarpingContext && ((InputCmd && InputCmd->bIsJumpJustPressed) || MoverComp->HasGameplayTagInState(SimState.SyncState, Mover_SkipAnimRootMotion, false)))
140     Возвращает false
145   Объявляет — const FTransform SimActorTransform = FTransform(SyncState->GetOrientation_WorldSpace().Quaternion(), SyncState->GetLocation_WorldSpace());
146   Объявляет — FTransform WorldSpaceRootMotion = MoverComp->ConvertLocalRootMotionToWorld(LocalRootMotion, DeltaSeconds, &SimActorTransform, (bHasValidWarpingContext ? &WarpingContext : nullptr));
148   Если (bConstrainWorldRotToMovementPlane)
151     Объявляет — const FMatrix ConstrainedRot = FRotationMatrix::MakeFromZX(MoverComp->GetUpDirection(), WorldSpaceRootMotion.GetRotation().GetForwardVector());
152     Вызывает WorldSpaceRootMotion.SetRotation(ConstrainedRot.ToQuat())
155   Записывает в OutProposedMove значение FProposedMove()
156   Записывает в OutProposedMove.MixMode значение MixMode
159   Если (DeltaSeconds > UE_SMALL_NUMBER)
161     Записывает в OutProposedMove.LinearVelocity значение WorldSpaceRootMotion.GetTranslation() * (1.f / DeltaSeconds)
162     Объявляет — const FQuat ShortestArcRootRotation = WorldSpaceRootMotion.GetRotation().GetShortestArcWith(FQuat::Identity);
163     Записывает в OutProposedMove.AngularVelocityDegrees значение FMath::RadiansToDegrees(ShortestArcRootRotation.ToRotationVector() / DeltaSeconds)
165   Иначе
167     Записывает в OutProposedMove.LinearVelocity значение FVector::ZeroVector
168     Записывает в OutProposedMove.AngularVelocityDegrees значение FVector::ZeroVector
171   Ветка препроцессора — #if !UE_BUILD_SHIPPING
172     Вызывает UE_CLOGF(CVarLogRootMotionAttrSteps->GetBool(), LogMover, Log, "RootMotionAttr. SimF %i (dt %.3f) => LocalT: %ls (WST: %ls)  XY Speed: %.6f Z: %.6f   AngV: %ls", TimeStep.ServerFrame, DeltaSeconds, *LocalRootMotion.GetTranslation().ToString(), *WorldSpaceRootMotion.GetTranslation().ToString(), OutProposedMove.LinearVelocity.Size2D(), OutProposedMove.LinearVelocity.Z, *OutProposedMove.AngularVelocityDegrees.ToCompactString())
177     Если (ExcessiveLinearVelocitySquaredThreshold > 0.f && ExcessiveLinearVelocitySquaredThreshold < OutProposedMove.LinearVelocity.SquaredLength())
179       Вызывает UE_LOGF(LogMover, Warning, "RootMotionAttr on %ls has excessive speed.  LocalTrans: %ls (DT: %.5f) -> XY Vel: %.6f  Z Vel: %.6f", *GetNameSafe(MoverComp->GetOwner()), *LocalRootMotion.GetTranslation().ToString(), DeltaSeconds, OutProposedMove.LinearVelocity.Size2D(), OutProposedMove.LinearVelocity.Z)
187   Возвращает true
190 Возвращает false
```

<a id="sym-271149"></a>

## FLayeredMove_RootMotionAttribute::HasGameplayTag

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/RootMotionAttributeLayeredMove.cpp, строка 193 · function

```
bool FLayeredMove_RootMotionAttribute::HasGameplayTag(FGameplayTag TagToFind,bool bExactMatch) const
```

AST · строки 193–199

```
195 Объявляет — static const FGameplayTag MeshAttributeTag = Mover_AnimRootMotion_MeshAttribute.GetTag();
196 Объявляет — const bool bFoundMatch = bExactMatch ? MeshAttributeTag.MatchesTagExact(TagToFind) : MeshAttributeTag.MatchesTag(TagToFind);
198 Возвращает bFoundMatch || Super::HasGameplayTag(TagToFind, bExactMatch)
```

<a id="sym-271150"></a>

## FLayeredMove_RootMotionAttribute::Clone

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/RootMotionAttributeLayeredMove.cpp, строка 201 · function

```
FLayeredMoveBase * FLayeredMove_RootMotionAttribute::Clone() const
```

AST · строки 201–205

```
203 Объявляет — FLayeredMove_RootMotionAttribute* CopyPtr = new FLayeredMove_RootMotionAttribute(*this);
204 Возвращает CopyPtr
```

<a id="sym-271151"></a>

## FLayeredMove_RootMotionAttribute::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/RootMotionAttributeLayeredMove.cpp, строка 207 · function

```
void FLayeredMove_RootMotionAttribute::NetSerialize(FArchive & Ar)
```

Передаёт управление Super::NetSerialize с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 207–210

```
209 Вызывает Super::NetSerialize(Ar)
```

<a id="sym-271152"></a>

## FLayeredMove_RootMotionAttribute::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/RootMotionAttributeLayeredMove.cpp, строка 212 · function

```
UScriptStruct * FLayeredMove_RootMotionAttribute::GetScriptStruct() const
```

Возвращает результат FLayeredMove_RootMotionAttribute::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–215

```
214 Возвращает FLayeredMove_RootMotionAttribute::StaticStruct()
```

<a id="sym-271153"></a>

## FLayeredMove_RootMotionAttribute::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/RootMotionAttributeLayeredMove.cpp, строка 217 · function

```
FString FLayeredMove_RootMotionAttribute::ToSimpleString() const
```

AST · строки 217–220

```
219 Возвращает FString::Printf(TEXT("RootMotionAttribute"))
```

<a id="sym-271154"></a>

## FLayeredMove_RootMotionAttribute::AddReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/LayeredMoves/RootMotionAttributeLayeredMove.cpp, строка 222 · function

```
void FLayeredMove_RootMotionAttribute::AddReferencedObjects(class FReferenceCollector & Collector)
```

Передаёт управление Super::AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 222–225

```
224 Вызывает Super::AddReferencedObjects(Collector)
```

<a id="sym-271155"></a>

## UAsyncFallingMode::UAsyncFallingMode

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/AsyncFallingMode.cpp, строка 19 · function

```
UAsyncFallingMode::UAsyncFallingMode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–35

```
20 Инициализирует — : Super(ObjectInitializer) , bCancelVerticalSpeedOnLanding(true) , AirControlPercentage(0.4f) , FallingDeceleration(200.0f) , OverTerminalSpeedFallingDeceleration(800.0f) , TerminalMovementPlaneSpeed(1500.0f) , bShouldClampTerminalVerticalSpeed(true) , VerticalFallingDeceleration(4000.0f) , TerminalVerticalSpeed(2000.0f)
30 Вызывает SharedSettingsClasses.Add(UCommonLegacyMovementSettings::StaticClass())
32 Вызывает GameplayTags.AddTag(Mover_IsInAir)
33 Вызывает GameplayTags.AddTag(Mover_IsFalling)
34 Вызывает GameplayTags.AddTag(Mover_SkipVerticalAnimRootMotion)
```

<a id="sym-271156"></a>

## UAsyncFallingMode::GenerateMove_Implementation

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/AsyncFallingMode.cpp, строка 38 · function

```
void UAsyncFallingMode::GenerateMove_Implementation(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

AST · строки 38–149

```
40 Объявляет — const UMoverComponent* MoverComp = GetMoverComponent();
41 Объявляет — const FCharacterDefaultInputs* CharacterInputs = StartState.InputCmd.InputCollection.FindDataByType<FCharacterDefaultInputs>();
42 Объявляет — const FMoverDefaultSyncState* StartingSyncState = StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
43 Вызывает check(StartingSyncState)
45 Если (!CommonLegacySettings.IsValid())
47   Завершает вызов без значения
50 Объявляет — const float DeltaSeconds = TimeStep.StepMs * 0.001f;
52 Объявляет — FVector UpDirection = MoverComp->GetUpDirection();
56 Объявляет — const FVector StartVelocity = StartingSyncState->GetVelocity_WorldSpace();
57 Объявляет — const FVector StartHorizontalVelocity = FVector::VectorPlaneProject(StartVelocity, UpDirection);
59 Объявляет — FFreeMoveParams Params;
60 Если (CharacterInputs)
62   Записывает в Params.MoveInputType значение CharacterInputs->GetMoveInputType()
63   Объявляет — const bool bMaintainInputMagnitude = true;
64   Записывает в Params.MoveInput значение UPlanarConstraintUtils::ConstrainDirectionToPlane(MoverComp->GetPlanarConstraint(), CharacterInputs->GetMoveInput_WorldSpace(), bMaintainInputMagnitude)
66 Иначе
68   Записывает в Params.MoveInputType значение EMoveInputType::None
69   Записывает в Params.MoveInput значение FVector::ZeroVector
72 Обновляет Params.MoveInput операцией *= с AirControlPercentage
74 Записывает в Params.MoveInput значение FVector::VectorPlaneProject(Params.MoveInput, UpDirection)
76 Объявляет — FRotator IntendedOrientation_WorldSpace;
78 Если (!CharacterInputs || CharacterInputs->OrientationIntent.IsNearlyZero())
80   Записывает в IntendedOrientation_WorldSpace значение StartingSyncState->GetOrientation_WorldSpace()
82 Иначе
84   Записывает в IntendedOrientation_WorldSpace значение CharacterInputs->GetOrientationIntentDir_WorldSpace().ToOrientationRotator()
87 Записывает в IntendedOrientation_WorldSpace значение UMovementUtils::ApplyGravityToOrientationIntent(IntendedOrientation_WorldSpace, MoverComp->GetWorldToGravityTransform(), CommonLegacySettings->bShouldRemainVertical)
89 Записывает в Params.OrientationIntent значение IntendedOrientation_WorldSpace
90 Записывает в Params.PriorVelocity значение StartHorizontalVelocity
91 Записывает в Params.PriorOrientation значение StartingSyncState->GetOrientation_WorldSpace()
92 Записывает в Params.DeltaSeconds значение DeltaSeconds
93 Записывает в Params.TurningRate значение CommonLegacySettings->TurningRate
94 Записывает в Params.TurningBoost значение CommonLegacySettings->TurningBoost
95 Записывает в Params.MaxSpeed значение CommonLegacySettings->MaxSpeed
96 Записывает в Params.Acceleration значение CommonLegacySettings->Acceleration
97 Записывает в Params.Deceleration значение FallingDeceleration
98 Записывает в Params.WorldToGravityQuat значение MoverComp->GetWorldToGravityTransform()
99 Записывает в Params.bUseAccelerationForVelocityMove значение CommonLegacySettings->bUseAccelerationForVelocityMove
102 Если (Params.MoveInput.Dot(StartVelocity) > 0 && StartHorizontalVelocity.Size() >= TerminalMovementPlaneSpeed)
104   Записывает в Params.Deceleration значение OverTerminalSpeedFallingDeceleration
107 Объявляет — UMoverBlackboard* SimBlackboard = MoverComp->GetSimBlackboard_Mutable();
108 Объявляет — FFloorCheckResult LastFloorResult;
110 Если (SimBlackboard && SimBlackboard->TryGet(CommonBlackboard::LastFloorResult, LastFloorResult))
112   Если (LastFloorResult.HitResult.IsValidBlockingHit() && LastFloorResult.HitResult.Normal.Dot(UpDirection) > UE::MoverUtils::VERTICAL_SLOPE_NORMAL_MAX_DOT && !LastFloorResult.IsWalkableFloor())
115     Если (FVector::DotProduct(Params.MoveInput, LastFloorResult.HitResult.Normal) < 0.f)
118       Объявляет — const FVector FallingHitNormal = FVector::VectorPlaneProject( LastFloorResult.HitResult.Normal, -UpDirection).GetSafeNormal();
119       Записывает в Params.MoveInput значение FVector::VectorPlaneProject(Params.MoveInput, FallingHitNormal)
124 Записывает в OutProposedMove значение UAirMovementUtils::ComputeControlledFreeMove(Params)
125 Объявляет — const FVector VelocityWithGravity = StartVelocity + UMovementUtils::ComputeVelocityFromGravity(MoverComp->GetGravityAcceleration(), DeltaSeconds);
128 Если (VelocityWithGravity.GetAbs().Dot(UpDirection) > TerminalVerticalSpeed)
130   Если (bShouldClampTerminalVerticalSpeed)
132     Объявляет — const float ClampedVerticalSpeed = FMath::Sign(VelocityWithGravity.Dot(UpDirection)) * TerminalVerticalSpeed;
133     Вызывает UMovementUtils::SetGravityVerticalComponent(OutProposedMove.LinearVelocity, ClampedVerticalSpeed, UpDirection)
135   Иначе
137     Объявляет — float DesiredDeceleration = FMath::Abs(TerminalVerticalSpeed - VelocityWithGravity.GetAbs().Dot(UpDirection)) / DeltaSeconds;
138     Объявляет — float DecelerationToApply = FMath::Min(DesiredDeceleration, VerticalFallingDeceleration);
139     Записывает в DecelerationToApply значение FMath::Sign(VelocityWithGravity.Dot(UpDirection)) * DecelerationToApply * DeltaSeconds
140     Объявляет — FVector MaxUpDirVelocity = VelocityWithGravity * UpDirection - (UpDirection * DecelerationToApply);
142     Вызывает UMovementUtils::SetGravityVerticalComponent(OutProposedMove.LinearVelocity, MaxUpDirVelocity.Dot(UpDirection), UpDirection)
145 Иначе
147   Вызывает UMovementUtils::SetGravityVerticalComponent(OutProposedMove.LinearVelocity, VelocityWithGravity.Dot(UpDirection), UpDirection)
```

<a id="sym-271157"></a>

## UAsyncFallingMode::SimulationTick_Implementation

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/AsyncFallingMode.cpp, строка 151 · function

```
void UAsyncFallingMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

AST с фрагментами · строки 151–274

```
153 Если (!CommonLegacySettings.IsValid())
155   Завершает вызов без значения
158 Объявляет — UMoverComponent* MoverComponent = GetMoverComponent();
159 Объявляет — const FMoverTickStartData& StartState = Params.StartState;
160 Объявляет — USceneComponent* UpdatedComponent = Params.MovingComps.UpdatedComponent.Get();
161 Объявляет — FProposedMove ProposedMove = Params.ProposedMove;
163 Объявляет — const FCharacterDefaultInputs* CharacterInputs = StartState.InputCmd.InputCollection.FindDataByType<FCharacterDefaultInputs>();
164 Объявляет — const FMoverDefaultSyncState* StartingSyncState = StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
165 Вызывает check(StartingSyncState)
167 Объявляет — FMoverDefaultSyncState& OutputSyncState = OutputState.SyncState.SyncStateCollection.FindOrAddMutableDataByType<FMoverDefaultSyncState>();
169 Объявляет — const float DeltaSeconds = Params.TimeStep.StepMs * 0.001f;
170 Объявляет — float PctTimeApplied = 0.f;
172 Объявляет — FMovementRecord MoveRecord;
173 Вызывает MoveRecord.SetDeltaSeconds(DeltaSeconds)
175 Объявляет — UMoverBlackboard* SimBlackboard = MoverComponent->GetSimBlackboard_Mutable();
177 Вызывает SimBlackboard->Invalidate(CommonBlackboard::LastFloorResult)
178 Вызывает SimBlackboard->Invalidate(CommonBlackboard::LastFoundDynamicMovementBase)
180 Записывает в OutputSyncState.MoveDirectionIntent значение (ProposedMove.bHasDirIntent ? ProposedMove.DirectionIntent : FVector::ZeroVector)
183 Объявляет — const FRotator StartingOrient = StartingSyncState->GetOrientation_WorldSpace();
184 Объявляет — const FRotator TargetOrient = UMovementUtils::ApplyAngularVelocityToRotator(StartingOrient, ProposedMove.AngularVelocityDegrees, DeltaSeconds);
186 Объявляет — const FVector StartingFallingVelocity = StartingSyncState->GetVelocity_WorldSpace();
189 Объявляет — const FVector StartLocation = StartingSyncState->GetLocation_WorldSpace();
190 Объявляет — const FVector TargetLocation = StartLocation + (ProposedMove.LinearVelocity * DeltaSeconds);
192 Объявляет — const FQuat StartRotation = StartingOrient.Quaternion();
193 Объявляет — FQuat TargetRotation = TargetOrient.Quaternion();
194 Если (CommonLegacySettings->bShouldRemainVertical)
196   Записывает в TargetRotation значение FRotationMatrix::MakeFromZX(MoverComponent->GetUpDirection(), TargetRotation.GetForwardVector()).ToQuat()
200 Объявляет — FHitResult SweepHit(1.f);
202 Объявляет — FVector LocationInProgress = StartLocation;
203 Объявляет — FQuat RotationInProgress = StartRotation;
205 Объявляет — const FVector MoveDelta = TargetLocation - StartLocation;
207 Объявляет — const bool bWouldMove = UAsyncMovementUtils::TestDepenetratingMove(Params.MovingComps, StartLocation, TargetLocation, StartRotation, TargetRotation, /* bShouldSweep */ true, OUT SweepHit, IN OUT MoveRecord);
209 Записывает в LocationInProgress значение StartLocation + ((TargetLocation - StartLocation) * SweepHit.Time)
210 Записывает в RotationInProgress значение FQuat::Slerp(StartRotation, TargetRotation, SweepHit.Time)
214 Объявляет — FFloorCheckResult LandingFloor;
216 Объявляет — FFloorCheckSettings FloorCheckSettings;
217 Записывает в FloorCheckSettings.FloorSweepDistance значение CommonLegacySettings->FloorSweepDistance
218 Записывает в FloorCheckSettings.MaxWalkSlopeCosine значение CommonLegacySettings->MaxWalkSlopeCosine
219 Записывает в FloorCheckSettings.bUseFlatBaseForFloorChecks значение CommonLegacySettings->bUseFlatBaseForFloorChecks
220 Записывает в FloorCheckSettings.PerchRadiusThreshold значение CommonLegacySettings->PerchRadiusThreshold
223 Если (SweepHit.IsValidBlockingHit())
225   Объявляет — float LastMoveTimeSlice = DeltaSeconds;
226   Объявляет — float SubTimeTickRemaining = LastMoveTimeSlice * (1.f - SweepHit.Time);
228   Обновляет PctTimeApplied операцией += с SweepHit.Time * (1.f - PctTimeApplied)
231   Если (UAirMovementUtils::IsValidLandingSpot(Params.MovingComps, LocationInProgress, SweepHit, FloorCheckSettings, LandingFloor))
235     Записывает в LocationInProgress значение UGroundMovementUtils::TestMoveToKeepMinHeightAboveFloor(Params.MovingComps, LocationInProgress, RotationInProgress, CommonLegacySettings->MaxWalkSlopeCosine, IN OUT LandingFloor, IN OUT MoveRecord)
236     Вызывает CaptureFinalState(StartingSyncState, LocationInProgress, RotationInProgress.Rotator(), LandingFloor, DeltaSeconds, DeltaSeconds * PctTimeApplied, ProposedMove.AngularVelocityDegrees, OutputSyncState, OutputState, IN OUT MoveRecord)
237     Завершает вызов без значения
241   Записывает в LandingFloor.HitResult значение SweepHit
242   Вызывает SimBlackboard->Set(CommonBlackboard::LastFloorResult, LandingFloor)
244   Объявляет — FMoverOnImpactParams ImpactParams(DefaultModeNames::Falling, SweepHit, MoveDelta);
245   Вызывает MoverComponent->HandleImpact(ImpactParams)
248   Объявляет — const float PctOfTimeUsedForSliding = UAirMovementUtils::TestFallingMoveAlongHitSurface( Params.MovingComps, TargetLocation-StartLocation, LocationInProgress, TargetRotation, /*bHandleImpact=*/true, FloorCheckSettings, IN OUT SweepHit, OUT LandingFloor, IN OUT MoveRecord);
253   Если (PctOfTimeUsedForSliding > 0.f)
255     Записывает в LocationInProgress значение SweepHit.TraceStart + ((SweepHit.TraceEnd - SweepHit.TraceStart) * PctOfTimeUsedForSliding)
256     Записывает в RotationInProgress значение FQuat::Slerp(RotationInProgress, TargetRotation, PctOfTimeUsedForSliding)
259   Обновляет PctTimeApplied операцией += с SweepHit.Time * (1.f - PctTimeApplied)
261   Если (LandingFloor.IsWalkableFloor())
264     Записывает в LocationInProgress значение UGroundMovementUtils::TestMoveToKeepMinHeightAboveFloor(Params.MovingComps, LocationInProgress, RotationInProgress, CommonLegacySettings->MaxWalkSlopeCosine, IN OUT LandingFloor, IN OUT MoveRecord)
267 Иначе
270   Записывает в PctTimeApplied значение 1.f
273 Вызывает CaptureFinalState(StartingSyncState, LocationInProgress, RotationInProgress.Rotator(), LandingFloor, DeltaSeconds, DeltaSeconds* PctTimeApplied,ProposedMove.AngularVelocityDegrees, OutputSyncState, OutputState, MoveRecord)
```

<a id="sym-271158"></a>

## UAsyncFallingMode::OnRegistered

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/AsyncFallingMode.cpp, строка 277 · function

```
void UAsyncFallingMode::OnRegistered(const FName ModeName,const FMoverSimContext & SimContext)
```

AST · строки 277–283

```
279 Вызывает Super::OnRegistered(ModeName, SimContext)
281 Записывает в CommonLegacySettings значение GetMoverComponent()->FindSharedSettings<UCommonLegacyMovementSettings>()
282 Вызывает ensureMsgf(CommonLegacySettings.IsValid(), TEXT("Failed to find instance of CommonLegacyMovementSettings on %s. Movement may not function properly."), *GetPathNameSafe(this))
```

<a id="sym-271159"></a>

## UAsyncFallingMode::OnUnregistered

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/AsyncFallingMode.cpp, строка 286 · function

```
void UAsyncFallingMode::OnUnregistered(const FMoverSimContext & SimContext)
```

AST · строки 286–291

```
288 Записывает в CommonLegacySettings значение nullptr
290 Вызывает Super::OnUnregistered(SimContext)
```

<a id="sym-271160"></a>

## UAsyncFallingMode::ProcessLanded

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/AsyncFallingMode.cpp, строка 293 · function

```
void UAsyncFallingMode::ProcessLanded(const FFloorCheckResult & FloorResult,FVector Location,FVector & Velocity,FRelativeBaseInfo & BaseInfo,FMoverTickEndData & TickEndData) const
```

AST · строки 293–336

```
297 Объявляет — const UMoverComponent* MoverComp = GetMoverComponent();
298 Объявляет — UMoverBlackboard* SimBlackboard = MoverComp->GetSimBlackboard_Mutable();
300 Объявляет — FName NextMovementMode = NAME_None;
302 Если (FloorResult.IsWalkableFloor())
304   Объявляет — const FVector UpDir = MoverComp->GetUpDirection();
306   Если (bCancelVerticalSpeedOnLanding)
308     Объявляет — const FPlane MovementPlane(FVector::ZeroVector, UpDir);
309     Записывает в Velocity значение UMovementUtils::ConstrainToPlane(Velocity, MovementPlane, false)
311   Иначе
313     Записывает в Velocity значение FVector::VectorPlaneProject(Velocity, FloorResult.HitResult.Normal)
317   Записывает в NextMovementMode значение CommonLegacySettings->GroundMovementModeName
319   Вызывает SimBlackboard->Set(CommonBlackboard::LastFloorResult, FloorResult)
321   Если (UBasedMovementUtils::IsADynamicBase(FloorResult.HitResult.GetComponent()))
323     Вызывает BaseInfo.SetFromFloorResult(FloorResult, Location, UpDir)
331 Если (!NextMovementMode.IsNone())
333   Записывает в TickEndData.MovementEndState.NextModeName значение NextMovementMode
334   Вызывает OnLanded.Broadcast(NextMovementMode, FloorResult.HitResult)
```

<a id="sym-271161"></a>

## UAsyncFallingMode::CaptureFinalState

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/AsyncFallingMode.cpp, строка 338 · function

```
void UAsyncFallingMode::CaptureFinalState(const FMoverDefaultSyncState * StartSyncState,const FVector FinalLocation,const FRotator FinalRotation,const FFloorCheckResult & FloorResult,float DeltaSeconds,float DeltaSecondsUsed,const FVector & AngularVelocityDegrees,FMoverDefaultSyncState & OutputSyncState,FMoverTickEndData & TickEndData,FMovementRecord & Record) const
```

AST · строки 338–381

```
340 Объявляет — UMoverBlackboard* SimBlackboard = GetMoverComponent()->GetSimBlackboard_Mutable();
343 Объявляет — constexpr float MinRemainingSecondsToRefund = 0.0001f;
345 Если ((DeltaSeconds - DeltaSecondsUsed) >= MinRemainingSecondsToRefund)
347   Объявляет — const float PctOfTimeRemaining = (1.0f - (DeltaSecondsUsed / DeltaSeconds));
348   Записывает в TickEndData.MovementEndState.RemainingMs значение PctOfTimeRemaining * DeltaSeconds * 1000.f
350 Иначе
352   Записывает в TickEndData.MovementEndState.RemainingMs значение 0.f
355 Вызывает Record.SetDeltaSeconds( DeltaSecondsUsed )
358 Объявляет — FVector EffectiveVelocity = DeltaSecondsUsed <= UE_SMALL_NUMBER ? StartSyncState->GetVelocity_WorldSpace() : Record.GetRelevantVelocity();
360 Объявляет — FRelativeBaseInfo MovementBaseInfo;
361 Вызывает ProcessLanded(FloorResult, FinalLocation, EffectiveVelocity, MovementBaseInfo, TickEndData)
363 Если (MovementBaseInfo.HasRelativeInfo())
365   Вызывает SimBlackboard->Set(CommonBlackboard::LastFoundDynamicMovementBase, MovementBaseInfo)
367   Вызывает OutputSyncState.SetTransforms_WorldSpace( FinalLocation, FinalRotation, EffectiveVelocity, AngularVelocityDegrees, MovementBaseInfo.MovementBase.Get(), MovementBaseInfo.BoneName)
373 Иначе
375   Вызывает OutputSyncState.SetTransforms_WorldSpace( FinalLocation, FinalRotation, EffectiveVelocity, AngularVelocityDegrees, nullptr)
```

<a id="sym-271162"></a>

## UAsyncFlyingMode::UAsyncFlyingMode

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/AsyncFlyingMode.cpp, строка 16 · function

```
UAsyncFlyingMode::UAsyncFlyingMode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–23

```
17 Инициализирует — : Super(ObjectInitializer)
19 Вызывает SharedSettingsClasses.Add(UCommonLegacyMovementSettings::StaticClass())
21 Вызывает GameplayTags.AddTag(Mover_IsInAir)
22 Вызывает GameplayTags.AddTag(Mover_IsFlying)
```

<a id="sym-271163"></a>

## UAsyncFlyingMode::GenerateMove_Implementation

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/AsyncFlyingMode.cpp, строка 25 · function

```
void UAsyncFlyingMode::GenerateMove_Implementation(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

AST · строки 25–73

```
27 Объявляет — const UMoverComponent* MoverComp = GetMoverComponent();
28 Объявляет — const FCharacterDefaultInputs* CharacterInputs = StartState.InputCmd.InputCollection.FindDataByType<FCharacterDefaultInputs>();
29 Объявляет — const FMoverDefaultSyncState* StartingSyncState = StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
30 Вызывает check(StartingSyncState)
32 Объявляет — const float DeltaSeconds = TimeStep.StepMs * 0.001f;
34 Объявляет — FFreeMoveParams Params;
35 Если (CharacterInputs)
37   Записывает в Params.MoveInputType значение CharacterInputs->GetMoveInputType()
38   Объявляет — const bool bMaintainInputMagnitude = true;
39   Записывает в Params.MoveInput значение UPlanarConstraintUtils::ConstrainDirectionToPlane(MoverComp->GetPlanarConstraint(), CharacterInputs->GetMoveInput_WorldSpace(), bMaintainInputMagnitude)
41 Иначе
43   Записывает в Params.MoveInputType значение EMoveInputType::None
44   Записывает в Params.MoveInput значение FVector::ZeroVector
47 Объявляет — FRotator IntendedOrientation_WorldSpace;
49 Если (!CharacterInputs || CharacterInputs->OrientationIntent.IsNearlyZero())
51   Записывает в IntendedOrientation_WorldSpace значение StartingSyncState->GetOrientation_WorldSpace()
53 Иначе
55   Записывает в IntendedOrientation_WorldSpace значение CharacterInputs->GetOrientationIntentDir_WorldSpace().ToOrientationRotator()
58 Записывает в IntendedOrientation_WorldSpace значение UMovementUtils::ApplyGravityToOrientationIntent(IntendedOrientation_WorldSpace, MoverComp->GetWorldToGravityTransform(), CommonLegacySettings->bShouldRemainVertical)
60 Записывает в Params.OrientationIntent значение IntendedOrientation_WorldSpace
61 Записывает в Params.PriorVelocity значение StartingSyncState->GetVelocity_WorldSpace()
62 Записывает в Params.PriorOrientation значение StartingSyncState->GetOrientation_WorldSpace()
63 Записывает в Params.TurningRate значение CommonLegacySettings->TurningRate
64 Записывает в Params.TurningBoost значение CommonLegacySettings->TurningBoost
65 Записывает в Params.MaxSpeed значение CommonLegacySettings->MaxSpeed
66 Записывает в Params.Acceleration значение CommonLegacySettings->Acceleration
67 Записывает в Params.Deceleration значение CommonLegacySettings->Deceleration
68 Записывает в Params.DeltaSeconds значение DeltaSeconds
69 Записывает в Params.WorldToGravityQuat значение MoverComp->GetWorldToGravityTransform()
70 Записывает в Params.bUseAccelerationForVelocityMove значение CommonLegacySettings->bUseAccelerationForVelocityMove
72 Записывает в OutProposedMove значение UAirMovementUtils::ComputeControlledFreeMove(Params)
```

<a id="sym-271164"></a>

## UAsyncFlyingMode::SimulationTick_Implementation

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/AsyncFlyingMode.cpp, строка 75 · function

```
void UAsyncFlyingMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

AST с фрагментами · строки 75–160

```
77 Объявляет — const UMoverComponent* MoverComp = GetMoverComponent();
78 Объявляет — const FMoverTickStartData& StartState = Params.StartState;
79 Объявляет — USceneComponent* UpdatedComponent = Params.MovingComps.UpdatedComponent.Get();
80 Объявляет — const FProposedMove& ProposedMove = Params.ProposedMove;
82 Объявляет — const FCharacterDefaultInputs* CharacterInputs = StartState.InputCmd.InputCollection.FindDataByType<FCharacterDefaultInputs>();
83 Объявляет — const FMoverDefaultSyncState* StartingSyncState = StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
84 Вызывает check(StartingSyncState)
86 Объявляет — FMoverDefaultSyncState& OutputSyncState = OutputState.SyncState.SyncStateCollection.FindOrAddMutableDataByType<FMoverDefaultSyncState>();
88 Объявляет — const float DeltaSeconds = Params.TimeStep.StepMs * 0.001f;
90 Объявляет — FMovementRecord MoveRecord;
91 Вызывает MoveRecord.SetDeltaSeconds(DeltaSeconds)
93 Объявляет — UMoverBlackboard* SimBlackboard = MoverComp->GetSimBlackboard_Mutable();
94 Вызывает SimBlackboard->Invalidate(CommonBlackboard::LastFloorResult)
95 Вызывает SimBlackboard->Invalidate(CommonBlackboard::LastFoundDynamicMovementBase)
97 Записывает в OutputSyncState.MoveDirectionIntent значение (ProposedMove.bHasDirIntent ? ProposedMove.DirectionIntent : FVector::ZeroVector)
100 Объявляет — const FRotator StartingOrient = StartingSyncState->GetOrientation_WorldSpace();
101 Объявляет — const FRotator TargetOrient = UMovementUtils::ApplyAngularVelocityToRotator(StartingOrient, ProposedMove.AngularVelocityDegrees, DeltaSeconds);
103 Объявляет — const FVector StartLocation = StartingSyncState->GetLocation_WorldSpace();
104 Объявляет — const FVector TargetLocation = StartLocation + (ProposedMove.LinearVelocity * DeltaSeconds);
106 Объявляет — const FQuat StartRotation = StartingOrient.Quaternion();
107 Объявляет — FQuat TargetRotation = TargetOrient.Quaternion();
108 Если (CommonLegacySettings->bShouldRemainVertical)
110   Записывает в TargetRotation значение FRotationMatrix::MakeFromZX(MoverComp->GetUpDirection(), TargetRotation.GetForwardVector()).ToQuat()
113 Объявляет — FHitResult SweepHit(1.f);
114 Объявляет — FMovementRecord SweepRecord;
115 Вызывает SweepRecord.SetDeltaSeconds(DeltaSeconds)
116 Объявляет — FVector LocationInProgress = StartLocation;
117 Объявляет — FQuat RotationInProgress = StartRotation;
119 Объявляет — const bool bWouldMove = UAsyncMovementUtils::TestDepenetratingMove(Params.MovingComps, StartLocation, TargetLocation, StartRotation, TargetRotation, /* bShouldSweep */ true, OUT SweepHit, SweepRecord);
121 Записывает в LocationInProgress значение StartLocation + ((TargetLocation - StartLocation) * SweepHit.Time)
122 Записывает в RotationInProgress значение FQuat::Slerp(StartRotation, TargetRotation, SweepHit.Time)
124 Если (SweepHit.IsValidBlockingHit())
126   Объявляет — const float PctOfTimeUsedForSliding = UAsyncMovementUtils::TestSlidingMoveAlongHitSurface(Params.MovingComps, TargetLocation - StartLocation, LocationInProgress, TargetRotation, SweepHit, SweepRecord);
128   Если (PctOfTimeUsedForSliding > 0.f)
130     Записывает в LocationInProgress значение SweepHit.TraceStart + ((SweepHit.TraceEnd - SweepHit.TraceStart) * PctOfTimeUsedForSliding)
131     Записывает в RotationInProgress значение FQuat::Slerp(RotationInProgress, TargetRotation, PctOfTimeUsedForSliding)
135 Если (bRespectDistanceOverWalkableSurfaces)
138   Объявляет — FFloorCheckResult FloorUnderActor;
140   Объявляет — FFloorCheckSettings FloorCheckSettings;
141   Записывает в FloorCheckSettings.FloorSweepDistance значение CommonLegacySettings->FloorSweepDistance
142   Записывает в FloorCheckSettings.MaxWalkSlopeCosine значение CommonLegacySettings->MaxWalkSlopeCosine
143   Записывает в FloorCheckSettings.bUseFlatBaseForFloorChecks значение CommonLegacySettings->bUseFlatBaseForFloorChecks
144   Записывает в FloorCheckSettings.PerchRadiusThreshold значение CommonLegacySettings->PerchRadiusThreshold
146   Вызывает UFloorQueryUtils::FindFloor(Params.MovingComps, FloorCheckSettings, LocationInProgress, FloorUnderActor)
148   Если (FloorUnderActor.IsWalkableFloor())
150     Записывает в LocationInProgress значение UGroundMovementUtils::TestMoveToKeepMinHeightAboveFloor(Params.MovingComps, LocationInProgress, RotationInProgress, CommonLegacySettings->MaxWalkSlopeCosine, IN OUT FloorUnderActor, MoveRecord)
154 Вызывает OutputSyncState.SetTransforms_WorldSpace( LocationInProgress, RotationInProgress.Rotator(), SweepRecord.GetRelevantVelocity(), ProposedMove.AngularVelocityDegrees, nullptr)
```

<a id="sym-271165"></a>

## UAsyncFlyingMode::OnRegistered

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/AsyncFlyingMode.cpp, строка 163 · function

```
void UAsyncFlyingMode::OnRegistered(const FName ModeName,const FMoverSimContext & SimContext)
```

AST · строки 163–169

```
165 Вызывает Super::OnRegistered(ModeName, SimContext)
167 Записывает в CommonLegacySettings значение GetMoverComponent()->FindSharedSettings<UCommonLegacyMovementSettings>()
168 Вызывает ensureMsgf(CommonLegacySettings, TEXT("Failed to find instance of CommonLegacyMovementSettings on %s. Movement may not function properly."), *GetPathNameSafe(this))
```

<a id="sym-271166"></a>

## UAsyncFlyingMode::OnUnregistered

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/AsyncFlyingMode.cpp, строка 172 · function

```
void UAsyncFlyingMode::OnUnregistered(const FMoverSimContext & SimContext)
```

AST · строки 172–177

```
174 Записывает в CommonLegacySettings значение nullptr
176 Вызывает Super::OnUnregistered(SimContext)
```

<a id="sym-271167"></a>

## UAsyncNavWalkingMode::UAsyncNavWalkingMode

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/AsyncNavWalkingMode.cpp, строка 41 · function

```
UAsyncNavWalkingMode::UAsyncNavWalkingMode()
```

AST · строки 41–57

```
42 Инициализирует — : bSweepWhileNavWalking(true) , bProjectNavMeshWalking(false) , NavMeshProjectionHeightScaleUp(0.67f) , NavMeshProjectionHeightScaleDown(1.0f) , NavMeshProjectionInterval(0.1f) , NavMeshProjectionInterpSpeed(12.f) , NavMeshProjectionTimer(0) , NavMoverComponent(nullptr) , NavDataInterface(nullptr) , bProjectNavMeshOnBothWorldChannels(true)
53 Вызывает SharedSettingsClasses.Add(UCommonLegacyMovementSettings::StaticClass())
55 Вызывает GameplayTags.AddTag(Mover_IsOnGround)
56 Вызывает GameplayTags.AddTag(Mover_IsNavWalking)
```

<a id="sym-271168"></a>

## UAsyncNavWalkingMode::GenerateMove_Implementation

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/AsyncNavWalkingMode.cpp, строка 59 · function

```
void UAsyncNavWalkingMode::GenerateMove_Implementation(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

AST · строки 59–144

```
61 Если (!CommonLegacySettings.IsValid())
63   Завершает вызов без значения
66 Объявляет — const UMoverComponent* MoverComp = GetMoverComponent();
67 Объявляет — const FCharacterDefaultInputs* CharacterInputs = StartState.InputCmd.InputCollection.FindDataByType<FCharacterDefaultInputs>();
68 Объявляет — const FMoverDefaultSyncState* StartingSyncState = StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
69 Вызывает check(StartingSyncState)
71 Объявляет — const float DeltaSeconds = TimeStep.StepMs * 0.001f;
72 Объявляет — FFloorCheckResult LastFloorResult;
73 Объявляет — FVector MovementNormal;
74 Объявляет — FVector UpDirection = MoverComp->GetUpDirection();
76 Объявляет — UMoverBlackboard* SimBlackboard = MoverComp->GetSimBlackboard_Mutable();
79 Если (SimBlackboard && SimBlackboard->TryGet(CommonBlackboard::LastFloorResult, LastFloorResult) && LastFloorResult.IsWalkableFloor())
81   Записывает в MovementNormal значение LastFloorResult.HitResult.ImpactNormal
83 Иначе
85   Записывает в MovementNormal значение MoverComp->GetUpDirection()
88 Объявляет — FRotator IntendedOrientation_WorldSpace;
90 Если (!CharacterInputs || CharacterInputs->OrientationIntent.IsNearlyZero())
92   Записывает в IntendedOrientation_WorldSpace значение StartingSyncState->GetOrientation_WorldSpace()
94 Иначе
96   Записывает в IntendedOrientation_WorldSpace значение CharacterInputs->GetOrientationIntentDir_WorldSpace().ToOrientationRotator()
99 Записывает в IntendedOrientation_WorldSpace значение UMovementUtils::ApplyGravityToOrientationIntent(IntendedOrientation_WorldSpace, MoverComp->GetWorldToGravityTransform(), CommonLegacySettings->bShouldRemainVertical)
101 Объявляет — FGroundMoveParams Params;
103 Если (CharacterInputs)
105   Записывает в Params.MoveInputType значение CharacterInputs->GetMoveInputType()
106   Записывает в Params.MoveInput значение CharacterInputs->GetMoveInput_WorldSpace()
108 Иначе
110   Записывает в Params.MoveInputType значение EMoveInputType::None
111   Записывает в Params.MoveInput значение FVector::ZeroVector
114 Записывает в Params.OrientationIntent значение IntendedOrientation_WorldSpace
115 Записывает в Params.PriorVelocity значение FVector::VectorPlaneProject(StartingSyncState->GetVelocity_WorldSpace(), MovementNormal)
116 Записывает в Params.PriorOrientation значение StartingSyncState->GetOrientation_WorldSpace()
117 Записывает в Params.GroundNormal значение MovementNormal
118 Записывает в Params.TurningRate значение CommonLegacySettings->TurningRate
119 Записывает в Params.TurningBoost значение CommonLegacySettings->TurningBoost
120 Записывает в Params.MaxSpeed значение CommonLegacySettings->MaxSpeed
121 Записывает в Params.Acceleration значение CommonLegacySettings->Acceleration
122 Записывает в Params.Deceleration значение CommonLegacySettings->Deceleration
123 Записывает в Params.DeltaSeconds значение DeltaSeconds
124 Записывает в Params.WorldToGravityQuat значение MoverComp->GetWorldToGravityTransform()
125 Записывает в Params.UpDirection значение UpDirection
126 Записывает в Params.bUseAccelerationForVelocityMove значение CommonLegacySettings->bUseAccelerationForVelocityMove
128 Если (Params.MoveInput.SizeSquared() > 0.f && !UMovementUtils::IsExceedingMaxSpeed(Params.PriorVelocity, CommonLegacySettings->MaxSpeed))
130   Записывает в Params.Friction значение CommonLegacySettings->GroundFriction
132 Иначе
134   Записывает в Params.Friction значение CommonLegacySettings->bUseSeparateBrakingFriction ? CommonLegacySettings->BrakingFriction : CommonLegacySettings->GroundFriction
135   Обновляет Params.Friction операцией *= с CommonLegacySettings->BrakingFrictionFactor
138 Записывает в OutProposedMove значение UGroundMovementUtils::ComputeControlledGroundMove(Params)
140 Если (TurnGenerator)
142   Записывает в OutProposedMove.AngularVelocityDegrees значение ITurnGeneratorInterface::Execute_GetTurn(TurnGenerator, IntendedOrientation_WorldSpace, StartState, *StartingSyncState, TimeStep, OutProposedMove, SimBlackboard)
```

<a id="sym-271169"></a>

## UAsyncNavWalkingMode::SimulationTick_Implementation

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/AsyncNavWalkingMode.cpp, строка 146 · function

```
void UAsyncNavWalkingMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

AST с фрагментами · строки 146–381

```
148 Вызывает SCOPED_NAMED_EVENT(AsyncNavWalkingMode_SimulationTick, FColor::Yellow)
150 Объявляет — const UMoverComponent* MoverComp = Cast<UMoverComponent>(GetMoverComponent());
151 Если (!MoverComp || !NavMoverComponent.IsValid() || !CommonLegacySettings.IsValid())
153   Записывает в OutputState.MovementEndState.bEndedWithNoChanges значение true
154   Завершает вызов без значения
157 Объявляет — const FMoverTickStartData& StartState = Params.StartState;
158 Объявляет — const FProposedMove& ProposedMove = Params.ProposedMove;
159 Объявляет — FVector UpDirection = MoverComp->GetUpDirection();
161 Объявляет — const FCharacterDefaultInputs* CharacterInputs = StartState.InputCmd.InputCollection.FindDataByType<FCharacterDefaultInputs>();
162 Объявляет — const FMoverDefaultSyncState* StartingSyncState = StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
163 Вызывает check(StartingSyncState)
165 Объявляет — FMoverDefaultSyncState& OutputSyncState = OutputState.SyncState.SyncStateCollection.FindOrAddMutableDataByType<FMoverDefaultSyncState>();
167 Объявляет — const float DeltaSeconds = Params.TimeStep.StepMs * 0.001f;
168 Объявляет — const FVector OrigMoveDelta = ProposedMove.LinearVelocity * DeltaSeconds;
170 Объявляет — FMovementRecord MoveRecord;
171 Вызывает MoveRecord.SetDeltaSeconds(DeltaSeconds)
173 Записывает в OutputSyncState.MoveDirectionIntent значение (ProposedMove.bHasDirIntent ? ProposedMove.DirectionIntent : FVector::ZeroVector)
175 Объявляет — const FRotator StartingOrient = StartingSyncState->GetOrientation_WorldSpace();
177 Объявляет — const FRotator TargetOrient = UMovementUtils::ApplyAngularVelocityToRotator(StartingOrient, ProposedMove.AngularVelocityDegrees, DeltaSeconds);
179 Объявляет — const FVector StartingFeetLocation = NavMoverComponent->GetFeetLocationAt(StartingSyncState->GetLocation_WorldSpace());
180 Объявляет — FVector TargetFeetLocation = StartingFeetLocation + (ProposedMove.LinearVelocity * DeltaSeconds);
182 Объявляет — const FVector StartLocation = StartingSyncState->GetLocation_WorldSpace();
184 Объявляет — const FQuat StartRotation = StartingOrient.Quaternion();
186 Объявляет — FQuat TargetRotation = TargetOrient.Quaternion();
187 Если (CommonLegacySettings->bShouldRemainVertical)
189   Записывает в TargetRotation значение FRotationMatrix::MakeFromZX(UpDirection, TargetRotation.GetForwardVector()).ToQuat()
192 Объявляет — FVector LocationInProgress = StartLocation;
193 Объявляет — FQuat RotationInProgress = StartRotation;
195 Объявляет — const bool bDeltaMoveNearlyZero = OrigMoveDelta.IsNearlyZero();
196 Объявляет — FNavLocation DestNavLocation;
198 Объявляет — float SimpleRadius = 0;
199 Объявляет — float SimpleHalfHeight = 0;
200 Вызывает NavMoverComponent->GetSimpleCollisionCylinder(OUT SimpleRadius, OUT SimpleHalfHeight)
202 Если (!NavDataInterface.IsValid())
204   Записывает в NavDataInterface значение GetNavData()
207 Объявляет — bool bSameNavLocation = false;
208 Если (CachedNavLocation.HasNodeRef())
210   Если (bProjectNavMeshWalking)
212     Объявляет — const float DistSq = UMovementUtils::ProjectToGravityFloor(StartingFeetLocation - CachedNavLocation.Location, UpDirection).SizeSquared();
213     Объявляет — const float DistDot = FMath::Abs((StartingFeetLocation - CachedNavLocation.Location).Dot(UpDirection));
215     Объявляет — const float TotalCapsuleHeight = SimpleHalfHeight * 2.0f;
216     Объявляет — const float ProjectionScale = (StartingFeetLocation.Dot(UpDirection) > CachedNavLocation.Location.Dot(UpDirection)) ? NavMeshProjectionHeightScaleUp : NavMeshProjectionHeightScaleDown;
217     Объявляет — const float DistThr = TotalCapsuleHeight * FMath::Max(0.f, ProjectionScale);
219     Записывает в bSameNavLocation значение (DistSq <= UE_KINDA_SMALL_NUMBER) && (DistDot < DistThr)
221   Иначе
223     Записывает в bSameNavLocation значение CachedNavLocation.Location.Equals(StartingFeetLocation)
226   Если (bDeltaMoveNearlyZero && bSameNavLocation)
228     Если (NavDataInterface.IsValid())
230       Если (!NavDataInterface->IsNodeRefValid(CachedNavLocation.NodeRef))
232         Записывает в CachedNavLocation.NodeRef значение INVALID_NAVNODEREF
233         Записывает в bSameNavLocation значение false
239 Если (bDeltaMoveNearlyZero && bSameNavLocation)
241   Записывает в DestNavLocation значение CachedNavLocation
242   Вызывает UE_LOGF(LogMover, VeryVerbose, "%ls using cached navmesh location! (bProjectNavMeshWalking = %d)", *GetNameSafe(GetMoverComponent()->GetOwner()), bProjectNavMeshWalking)
244 Иначе
249   Если (bSameNavLocation && bProjectNavMeshWalking)
251     Вызывает UMovementUtils::SetGravityVerticalComponent(TargetFeetLocation, CachedNavLocation.Location.Dot(UpDirection), UpDirection)
255   Объявляет — bool bFoundPointOnNavMesh = false;
257   Если (NavDataInterface.IsValid())
259     Объявляет — const IPathFollowingAgentInterface* PathFollowingAgent = NavMoverComponent->GetPathFollowingAgent();
260     Объявляет — const bool bIsOnNavLink = PathFollowingAgent && PathFollowingAgent->IsFollowingNavLink();
262     Если (bSlideAlongNavMeshEdge && !bIsOnNavLink)
264       Объявляет — FNavLocation StartingNavFloorLocation;
265       Объявляет — bool bHasValidCachedNavLocation = NavDataInterface->IsNodeRefValid(CachedNavLocation.NodeRef);
268       Если (!bHasValidCachedNavLocation)
270         Записывает в bHasValidCachedNavLocation значение FindNavFloor(StartingFeetLocation, OUT StartingNavFloorLocation, NavDataInterface.Get())
272       Иначе
274         Записывает в StartingNavFloorLocation значение CachedNavLocation
277       Если (bHasValidCachedNavLocation)
279         Записывает в bFoundPointOnNavMesh значение NavDataInterface->FindMoveAlongSurface(StartingNavFloorLocation, TargetFeetLocation, OUT DestNavLocation)
281         Если (bFoundPointOnNavMesh)
283           Записывает в TargetFeetLocation значение UMovementUtils::ProjectToGravityFloor(DestNavLocation.Location, UpDirection) + UMovementUtils::GetGravityVerticalComponent(TargetFeetLocation, UpDirection)
287     Иначе
289       Записывает в bFoundPointOnNavMesh значение FindNavFloor(TargetFeetLocation, OUT DestNavLocation, NavDataInterface.Get())
293   Если (!bFoundPointOnNavMesh)
296     Выбор ветви — switch (BehaviorOffNavMesh)
298       Ветка default
299       Ветка EOffNavMeshBehavior::SwitchToWalking
300         Вызывает UE_LOGF(LogMover, Verbose, "%ls could not find valid navigation data at location %ls. Switching to walking mode.", *GetNameSafe(MoverComp->GetOwner()), *TargetFeetLocation.ToCompactString())
301         Записывает в OutputState.MovementEndState.NextModeName значение DefaultModeNames::Walking
302         Записывает в OutputState.MovementEndState.RemainingMs значение Params.TimeStep.StepMs
303         Вызывает MoveRecord.SetDeltaSeconds(0.0f)
304         Выходит из ближайшего цикла или switch — break;
306       Ветка EOffNavMeshBehavior::MoveWithoutNavMesh
308         Записывает в LocationInProgress значение StartingSyncState->GetLocation_WorldSpace() + (ProposedMove.LinearVelocity* DeltaSeconds)
309         Записывает в RotationInProgress значение TargetRotation
310         Вызывает MoveRecord.Append(FMovementSubstep(MoveWithoutNavMeshSubstepName, ProposedMove.LinearVelocity * DeltaSeconds, true))
311         Выходит из ближайшего цикла или switch — break;
313       Ветка EOffNavMeshBehavior::DoNotMove
314         Вызывает UE_LOGF(LogMover, Verbose, "%ls could not find valid navigation data at location %ls. Cannot move.", *GetNameSafe(MoverComp->GetOwner()), *TargetFeetLocation.ToCompactString())
316         Выходит из ближайшего цикла или switch — break;
318       Ветка EOffNavMeshBehavior::RotateOnly
319         Записывает в RotationInProgress значение TargetRotation
320         Выходит из ближайшего цикла или switch — break;
323     Вызывает CaptureOutputState(*StartingSyncState, LocationInProgress, RotationInProgress.Rotator(), MoveRecord, ProposedMove.AngularVelocityDegrees, OutputSyncState, OutputState)
324     Завершает вызов без значения
327   Записывает в CachedNavLocation значение DestNavLocation
330 Если (DestNavLocation.NodeRef != INVALID_NAVNODEREF)
332   Объявляет — FVector NewFeetLocation = UMovementUtils::ProjectToGravityFloor(TargetFeetLocation, UpDirection) + UMovementUtils::GetGravityVerticalComponent(DestNavLocation.Location, UpDirection);
333   Если (bProjectNavMeshWalking)
335     Объявляет — const float TotalCapsuleHeight = SimpleHalfHeight * 2.0f;
336     Объявляет — const float UpOffset = TotalCapsuleHeight * FMath::Max(0.f, NavMeshProjectionHeightScaleUp);
337     Объявляет — const float DownOffset = TotalCapsuleHeight * FMath::Max(0.f, NavMeshProjectionHeightScaleDown);
338     Записывает в NewFeetLocation значение ProjectLocationFromNavMesh(DeltaSeconds, StartingFeetLocation, NewFeetLocation, UpOffset, DownOffset)
340   Иначе
342     Если (UMoverBlackboard* SimBlackboard = MoverComp->GetSimBlackboard_Mutable())
344       Объявляет — const FFloorCheckResult EmptyFloorCheckResult;
345       Вызывает SimBlackboard->Set(CommonBlackboard::LastFloorResult, EmptyFloorCheckResult)
349   Объявляет — FVector AdjustedDelta = NewFeetLocation - StartingFeetLocation;
351   Если (!AdjustedDelta.IsNearlyZero())
353     Объявляет — FHitResult MoveHitResult;
355     Объявляет — FMoverCollisionParams CollisionParams(Params.MovingComps.UpdatedComponent.Get());
358     Вызывает CollisionParams.ResponseParams.CollisionResponse.SetResponse(ECC_WorldStatic, ECR_Ignore)
359     Вызывает CollisionParams.ResponseParams.CollisionResponse.SetResponse(ECC_WorldDynamic, ECR_Ignore)
361     Если (UAsyncMovementUtils::TestDepenetratingMove(Params.MovingComps, StartLocation, StartLocation + AdjustedDelta, StartRotation, TargetRotation, bSweepWhileNavWalking, CollisionParams, OUT MoveHitResult, IN OUT MoveRecord))
363       Записывает в LocationInProgress значение StartLocation + (AdjustedDelta * MoveHitResult.Time)
364       Записывает в RotationInProgress значение FQuat::Slerp(StartRotation, TargetRotation, MoveHitResult.Time)
367   Иначе
370     Записывает в RotationInProgress значение TargetRotation
373 Иначе
375   Записывает в OutputState.MovementEndState.NextModeName значение CommonLegacySettings->AirMovementModeName
376   Записывает в OutputState.MovementEndState.RemainingMs значение Params.TimeStep.StepMs
377   Вызывает MoveRecord.SetDeltaSeconds((Params.TimeStep.StepMs - OutputState.MovementEndState.RemainingMs) * 0.001f)
380 Вызывает CaptureOutputState(*StartingSyncState, LocationInProgress, RotationInProgress.Rotator(), MoveRecord, ProposedMove.AngularVelocityDegrees, OutputSyncState, OutputState)
```

<a id="sym-271170"></a>

## UAsyncNavWalkingMode::FindNavFloor

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/AsyncNavWalkingMode.cpp, строка 383 · function

```
bool UAsyncNavWalkingMode::FindNavFloor(const FVector & TestLocation,FNavLocation & OutNavFloorLocation,const INavigationDataInterface * NavData) const
```

AST · строки 383–395

```
385 Если (NavData == nullptr || !NavMoverComponent.IsValid())
387   Возвращает false
390 Объявляет — const FNavAgentProperties& AgentProps = NavMoverComponent->GetNavAgentPropertiesRef();
391 Объявляет — const float SearchRadius = AgentProps.AgentRadius * 2.0f;
392 Объявляет — const float SearchHeight = AgentProps.AgentHeight * AgentProps.NavWalkingSearchHeightScale;
394 Возвращает NavData->ProjectPoint(TestLocation, OutNavFloorLocation, FVector(SearchRadius, SearchRadius, SearchHeight))
```

<a id="sym-271171"></a>

## UAsyncNavWalkingMode::GetTurnGenerator

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/AsyncNavWalkingMode.cpp, строка 397 · function

```
UObject * UAsyncNavWalkingMode::GetTurnGenerator()
```

AST · строки 397–400

```
399 Возвращает TurnGenerator
```

<a id="sym-271172"></a>

## UAsyncNavWalkingMode::SetTurnGeneratorClass

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/AsyncNavWalkingMode.cpp, строка 402 · function

```
void UAsyncNavWalkingMode::SetTurnGeneratorClass(TSubclassOf<UObject> TurnGeneratorClass)
```

AST · строки 402–412

```
404 Если (TurnGeneratorClass)
406   Записывает в TurnGenerator значение NewObject<UObject>(this, TurnGeneratorClass)
408 Иначе
410   Записывает в TurnGenerator значение nullptr
```

<a id="sym-271173"></a>

## UAsyncNavWalkingMode::Activate

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/AsyncNavWalkingMode.cpp, строка 414 · function

```
void UAsyncNavWalkingMode::Activate(const FMoverEventContext & Context,FName PrevModeName,const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,FMoverSyncState * OutSyncState,FMoverAuxStateContext * OutAuxState)
```

AST · строки 414–429

```
416 Вызывает Super::Activate(Context, PrevModeName, SimContext, StartState, OutSyncState, OutAuxState)
418 Если (UMoverComponent* MoverComp = GetMoverComponent())
420   Если (UMoverBlackboard* SimBlackboard = MoverComp->GetSimBlackboard_Mutable())
422     Вызывает SimBlackboard->Invalidate(CommonBlackboard::LastFloorResult)
426 Записывает в NavDataInterface значение GetNavData()
428 Записывает в NavMeshProjectionTimer значение (NavMeshProjectionInterval > 0.f) ? FMath::FRandRange(-NavMeshProjectionInterval, 0.f) : 0.f
```

<a id="sym-271174"></a>

## UAsyncNavWalkingMode::GetNavData

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/AsyncNavWalkingMode.cpp, строка 432 · function

```
const INavigationDataInterface * UAsyncNavWalkingMode::GetNavData() const
```

AST · строки 432–453

```
434 Объявляет — ANavigationData* NavData = nullptr;
436 Если (const UWorld* World = GetWorld())
438   Если (const UNavigationSystemV1* NavSys = Cast<UNavigationSystemV1>(World->GetNavigationSystem()))
440     Если (NavMoverComponent.IsValid())
442       Объявляет — const FNavAgentProperties& AgentProps = NavMoverComponent->GetNavAgentPropertiesRef();
443       Записывает в NavData значение NavSys->GetNavDataForProps(AgentProps, NavMoverComponent->GetNavLocation())
446   Иначе
448     Вызывает NavWalkingUtils::CheckClientSideNavigationSettings(GetMoverComponent())
452 Возвращает NavData
```

<a id="sym-271175"></a>

## UAsyncNavWalkingMode::FindBestNavMeshLocation

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/AsyncNavWalkingMode.cpp, строка 455 · function

```
void UAsyncNavWalkingMode::FindBestNavMeshLocation(const FVector & TraceStart,const FVector & TraceEnd,const FVector & CurrentFeetLocation,const FVector & TargetNavLocation,FHitResult & OutHitResult) const
```

AST с фрагментами · строки 455–533

```
460 Объявляет — FCollisionQueryParams Params(SCENE_QUERY_STAT(ProjectLocation), false);
461 Вызывает Params.AddIgnoredActor(GetMoverComponent()->GetOwner())
464 Объявляет — FCollisionResponseParams ResponseParams(ECR_Ignore);
465 Вызывает ResponseParams.CollisionResponse.SetResponse(ECC_WorldStatic, ECR_Overlap)
466 Вызывает ResponseParams.CollisionResponse.SetResponse(ECC_WorldDynamic, bProjectNavMeshOnBothWorldChannels ? ECR_Overlap : ECR_Ignore)
468 Объявляет — TArray<FHitResult> MultiTraceHits;
469 Вызывает GetWorld()->LineTraceMultiByChannel(MultiTraceHits, TraceStart, TraceEnd, ECC_WorldStatic, Params, ResponseParams)
471 Операция — struct FRemoveNotBlockingResponseNavMeshTrace { FRemoveNotBlockingResponseNavMeshTrace(bool bInCheckOnlyWorldStatic) : bCheckOnlyWorldStatic(bInCheckOnlyWorldStatic) {} FORCEINLINE bool operator()(const FHitResult& TestHit) const { const IPhysicsBodyInstanceOwner* BodyInstanceOwner = IPhysicsBodyInstanceOwner::GetPhysicsBodyInstanceOwnerFromHitResult(TestHit); const bool bBlockOnWorldStatic = BodyInstanceOwner && (BodyInstanceOwner->GetCollisionResponseToChannel(ECC_WorldStatic) == ECR_Block); const bool bBlockOnWorldDynamic = BodyInstanceOwner && (BodyInstanceOwner->GetCollisionResponseToChannel(ECC_WorldDynamic) == ECR_Block); return !bBlockOnWorldStatic && (!bBlockOnWorldDynamic || bCheckOnlyWorldStatic); } bool bCheckOnlyWorldStatic; }
486 Вызывает MultiTraceHits.RemoveAllSwap(FRemoveNotBlockingResponseNavMeshTrace(!bProjectNavMeshOnBothWorldChannels), EAllowShrinking::No)
487 Если (MultiTraceHits.Num() > 0)
489   Если (ProjectNavMeshToGeometryBehavior == EProjectNavMeshToGeometryBehavior::UseTopGeometry)
491     Объявляет — FVector UpDirection = (TraceStart - TraceEnd).GetSafeNormal();
492     Вызывает MultiTraceHits.Sort([UpDirection](const FHitResult& A, const FHitResult& B) { return A.ImpactPoint.Dot(UpDirection) > B.ImpactPoint.Dot(UpDirection); })
497   Иначе
497     Если (ProjectNavMeshToGeometryBehavior == EProjectNavMeshToGeometryBehavior::UseClosestGeometry)
500       Вызывает MultiTraceHits.Sort([TargetNavLocation](const FHitResult& A, const FHitResult& B) { const float ADistSqr = (TargetNavLocation - A.ImpactPoint).SizeSquared(); const float BDistSqr = (TargetNavLocation - B.ImpactPoint).SizeSquared(); return (ADistSqr < BDistSqr); })
509   Записывает в OutHitResult значение MultiTraceHits[0]
510   Записывает в OutHitResult.bBlockingHit значение true
513 Ветка препроцессора — #if UE_DEBUG_RECORDING_ENABLED
514   Объявляет — const float DebugNormalLength = 50.0f;
515   Вызывает UE_VLOG_SEGMENT(GetMoverComponent(), AsyncWalkModeLogCategory, Display, TraceStart, TraceEnd, FColor::Green, TEXT(""))
516   Цикл — for (int i = 0; i < MultiTraceHits.Num(); i++)
518     Вызывает UE_VLOG_SPHERE(GetMoverComponent(), "AsyncNavWalkingMode", Display, MultiTraceHits[i].ImpactPoint, i == 0 ? 5.0f : 2.5f, i == 0 ? FColor::Red : FColor::Yellow, TEXT("%i"), i)
519     Вызывает UE_VLOG_ARROW(GetMoverComponent(), "AsyncNavWalkingMode", Display, MultiTraceHits[i].ImpactPoint, (MultiTraceHits[i].ImpactPoint + DebugNormalLength * MultiTraceHits[i].ImpactNormal), i == 0 ? FColor::Red : FColor::Yellow, TEXT(""))
523 Если (AsyncWalkingModeCVars::bUseNavMeshNormal && CachedNavLocation.HasNodeRef() && MultiTraceHits.Num() > 0)
525   Объявляет — FVector NavMeshNormal;
526   Если (NavMovementUtils::CalculateNavMeshNormal(CachedNavLocation, NavMeshNormal, NavDataInterface.Get(), GetMoverComponent()))
528     Записывает в OutHitResult.ImpactNormal значение NavMeshNormal
529     Записывает в OutHitResult.Normal значение NavMeshNormal
530     Вызывает UE_VLOG_ARROW(GetMoverComponent(), "AsyncNavWalkingMode", Display, OutHitResult.ImpactPoint, (OutHitResult.ImpactPoint + DebugNormalLength * OutHitResult.ImpactNormal), FColor::Magenta, TEXT("NavMeshNormal"))
```

<a id="sym-271176"></a>

## UAsyncNavWalkingMode::FindBestNavMeshLocation::FRemoveNotBlockingResponseNavMeshTrace::FRemoveNotBlockingResponseNavMeshTrace

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/AsyncNavWalkingMode.cpp, строка 473 · function

```
UAsyncNavWalkingMode::FindBestNavMeshLocation::FRemoveNotBlockingResponseNavMeshTrace::FRemoveNotBlockingResponseNavMeshTrace(bool bInCheckOnlyWorldStatic)
```

AST · строки 473–473

```
473 Инициализирует — : bCheckOnlyWorldStatic(bInCheckOnlyWorldStatic)
473 Пустое тело функции.
```

<a id="sym-271177"></a>

## UAsyncNavWalkingMode::FindBestNavMeshLocation::FRemoveNotBlockingResponseNavMeshTrace::operator ()

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/AsyncNavWalkingMode.cpp, строка 475 · function

```
bool UAsyncNavWalkingMode::FindBestNavMeshLocation::FRemoveNotBlockingResponseNavMeshTrace::operator ()(const FHitResult & TestHit) const
```

AST · строки 475–481

```
477 Объявляет — const IPhysicsBodyInstanceOwner* BodyInstanceOwner = IPhysicsBodyInstanceOwner::GetPhysicsBodyInstanceOwnerFromHitResult(TestHit);
478 Объявляет — const bool bBlockOnWorldStatic = BodyInstanceOwner && (BodyInstanceOwner->GetCollisionResponseToChannel(ECC_WorldStatic) == ECR_Block);
479 Объявляет — const bool bBlockOnWorldDynamic = BodyInstanceOwner && (BodyInstanceOwner->GetCollisionResponseToChannel(ECC_WorldDynamic) == ECR_Block);
480 Возвращает !bBlockOnWorldStatic && (!bBlockOnWorldDynamic || bCheckOnlyWorldStatic)
```

<a id="sym-271178"></a>

## UAsyncNavWalkingMode::FindBestNavMeshLocation::__anon240e61250102

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/AsyncNavWalkingMode.cpp, строка 493 · function

```
UAsyncNavWalkingMode::FindBestNavMeshLocation::__anon240e61250102(const FHitResult& A, const FHitResult& B)
```

Лямбда AST · строки 493–495

```
492 Захват лямбды — [UpDirection]
494 Возвращает A.ImpactPoint.Dot(UpDirection) > B.ImpactPoint.Dot(UpDirection)
```

<a id="sym-271179"></a>

## UAsyncNavWalkingMode::FindBestNavMeshLocation::__anon240e61250202

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/AsyncNavWalkingMode.cpp, строка 501 · function

```
UAsyncNavWalkingMode::FindBestNavMeshLocation::__anon240e61250202(const FHitResult& A, const FHitResult& B)
```

Лямбда AST · строки 501–506

```
500 Захват лямбды — [TargetNavLocation]
502 Объявляет — const float ADistSqr = (TargetNavLocation - A.ImpactPoint).SizeSquared();
503 Объявляет — const float BDistSqr = (TargetNavLocation - B.ImpactPoint).SizeSquared();
505 Возвращает (ADistSqr < BDistSqr)
```

<a id="sym-271180"></a>

## UAsyncNavWalkingMode::ProjectLocationFromNavMesh

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/AsyncNavWalkingMode.cpp, строка 535 · function

```
FVector UAsyncNavWalkingMode::ProjectLocationFromNavMesh(float DeltaSeconds,const FVector & CurrentFeetLocation,const FVector & TargetNavLocation,float UpOffset,float DownOffset)
```

AST · строки 535–643

```
537 Объявляет — FVector NewLocation = TargetNavLocation;
539 Объявляет — const float VerticalOffset = -(DownOffset + UpOffset);
540 Если (VerticalOffset > -UE_SMALL_NUMBER)
542   Возвращает NewLocation
545 Объявляет — const UMoverComponent* MoverComp = GetMoverComponent();
546 Объявляет — const FVector UpDirection = MoverComp->GetUpDirection();
548 Объявляет — const FVector TraceStart = TargetNavLocation + UpOffset * UpDirection;
549 Объявляет — const FVector TraceEnd = TargetNavLocation + DownOffset * -UpDirection;
551 Объявляет — FFloorCheckResult CachedFloorCheckResult;
552 Объявляет — UMoverBlackboard* SimBlackboard = MoverComp->GetSimBlackboard_Mutable();
553 Объявляет — bool bHasValidFloorResult = SimBlackboard->TryGet(CommonBlackboard::LastFloorResult, CachedFloorCheckResult);
554 Объявляет — FHitResult CachedProjectedNavMeshHitResult = CachedFloorCheckResult.HitResult;
557 Объявляет — const bool bCachedLocationStillValid = (CachedProjectedNavMeshHitResult.bBlockingHit && CachedProjectedNavMeshHitResult.TraceStart == TraceStart && CachedProjectedNavMeshHitResult.TraceEnd == TraceEnd);
562 Вызывает UE_VLOG_SPHERE(GetMoverComponent(), AsyncWalkModeLogCategory, Display, TargetNavLocation, 5.0f, FColor::Blue, TEXT("TargetNavLocation"))
563 Обновляет NavMeshProjectionTimer операцией -= с DeltaSeconds
564 Если (NavMeshProjectionTimer <= 0.0f || !bHasValidFloorResult)
566   Если (!bCachedLocationStillValid)
568     Вызывает UE_LOGF(LogMover, VeryVerbose, "ProjectLocationFromNavMesh(): %ls interval: %.3f [SKIP TRACE]", *GetNameSafe(GetMoverComponent()->GetOwner()), NavMeshProjectionInterval)
570     Объявляет — FHitResult HitResult;
571     Вызывает FindBestNavMeshLocation(TraceStart, TraceEnd, CurrentFeetLocation, TargetNavLocation, HitResult)
574     Если (HitResult.bStartPenetrating || !HitResult.bBlockingHit)
576       Вызывает CachedProjectedNavMeshHitResult.Reset()
577       Объявляет — const FFloorCheckResult EmptyFloorCheckResult;
578       Вызывает SimBlackboard->Set(CommonBlackboard::LastFloorResult, EmptyFloorCheckResult)
580     Иначе
582       Записывает в CachedProjectedNavMeshHitResult значение HitResult
584       Объявляет — FFloorCheckResult FloorCheckResult;
585       Записывает в FloorCheckResult.bBlockingHit значение HitResult.bBlockingHit
586       Записывает в FloorCheckResult.bLineTrace значение true
587       Записывает в FloorCheckResult.bWalkableFloor значение true
588       Записывает в FloorCheckResult.LineDist значение FMath::Abs((CurrentFeetLocation - CachedProjectedNavMeshHitResult.ImpactPoint).Dot(UpDirection))
589       Записывает в FloorCheckResult.FloorDist значение FloorCheckResult.LineDist
590       Записывает в FloorCheckResult.HitResult значение CachedProjectedNavMeshHitResult
591       Вызывает SimBlackboard->Set(CommonBlackboard::LastFloorResult, FloorCheckResult)
594   Иначе
596     Вызывает UE_LOGF(LogMover, VeryVerbose, "ProjectLocationFromNavMesh(): %ls interval: %.3f [SKIP TRACE]", *GetNameSafe(GetMoverComponent()->GetOwner()), NavMeshProjectionInterval)
601   Объявляет — float ModTime = 0.f;
602   Объявляет — float Interval = AsyncWalkingModeCVars::OverrideRaycastInterval >= 0.0f ? AsyncWalkingModeCVars::OverrideRaycastInterval : NavMeshProjectionInterval;
603   Если (Interval > UE_SMALL_NUMBER)
605     Записывает в ModTime значение FMath::Fmod(-NavMeshProjectionTimer, Interval)
608   Записывает в NavMeshProjectionTimer значение Interval - ModTime
612 Если (CachedProjectedNavMeshHitResult.bBlockingHit)
614   Если (bCachedLocationStillValid && FMath::IsNearlyEqual(CurrentFeetLocation.Dot(UpDirection), CachedProjectedNavMeshHitResult.ImpactPoint.Dot(UpDirection), (FVector::FReal)0.01f))
617     Вызывает UMovementUtils::SetGravityVerticalComponent(NewLocation, CurrentFeetLocation.Dot(UpDirection), UpDirection)
619   Иначе
621     Объявляет — const FVector ProjectedPoint = FMath::LinePlaneIntersection(TraceStart, TraceEnd, CachedProjectedNavMeshHitResult.ImpactPoint, CachedProjectedNavMeshHitResult.ImpactNormal);
622     Вызывает UE_VLOG_SPHERE(GetMoverComponent(), "AsyncNavWalkingMode", Display, ProjectedPoint, 2.5f, FColor::Orange, TEXT("ProjectedPoint"))
623     Объявляет — FVector::FReal ProjectedVertical = ProjectedPoint.Dot(UpDirection);
626     Объявляет — const FVector::FReal VertTraceStart = TraceStart.Dot(UpDirection);
627     Объявляет — const FVector::FReal VertTraceEnd = TraceEnd.Dot(UpDirection);
628     Объявляет — const FVector::FReal TraceMin = FMath::Min(VertTraceStart, VertTraceEnd);
629     Объявляет — const FVector::FReal TraceMax = FMath::Max(VertTraceStart, VertTraceEnd);
630     Записывает в ProjectedVertical значение FMath::Clamp(ProjectedVertical, TraceMin, TraceMax)
633     Объявляет — const FVector::FReal InterpSpeed = FMath::Max<FVector::FReal>(0.f, NavMeshProjectionInterpSpeed);
634     Записывает в ProjectedVertical значение FMath::FInterpTo(CurrentFeetLocation.Dot(UpDirection), ProjectedVertical, (FVector::FReal)DeltaSeconds, InterpSpeed)
635     Записывает в ProjectedVertical значение FMath::Clamp(ProjectedVertical, TraceMin, TraceMax)
638     Вызывает UMovementUtils::SetGravityVerticalComponent(NewLocation, ProjectedVertical, UpDirection)
642 Возвращает NewLocation
```

<a id="sym-271181"></a>

## UAsyncNavWalkingMode::OnRegistered

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/AsyncNavWalkingMode.cpp, строка 645 · function

```
void UAsyncNavWalkingMode::OnRegistered(const FName ModeName,const FMoverSimContext & SimContext)
```

AST · строки 645–662

```
647 Вызывает Super::OnRegistered(ModeName, SimContext)
649 Объявляет — UMoverComponent* MoverComponent = GetMoverComponent();
650 Записывает в CommonLegacySettings значение MoverComponent->FindSharedSettings<UCommonLegacyMovementSettings>()
651 Вызывает ensureMsgf(CommonLegacySettings.IsValid(), TEXT("Failed to find instance of CommonLegacyMovementSettings on %s. Movement may not function properly."), *GetPathNameSafe(this))
653 Если (const AActor* MoverCompOwner = MoverComponent->GetOwner())
655   Записывает в NavMoverComponent значение MoverCompOwner->FindComponentByClass<UNavMoverComponent>()
658 Если (!NavMoverComponent.IsValid())
660   Вызывает UE_LOGF(LogMover, Warning, "NavWalkingMode on %ls could not find a valid NavMoverComponent and will not function properly.", *GetNameSafe(GetMoverComponent()->GetOwner()))
```

<a id="sym-271182"></a>

## UAsyncNavWalkingMode::OnUnregistered

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/AsyncNavWalkingMode.cpp, строка 664 · function

```
void UAsyncNavWalkingMode::OnUnregistered(const FMoverSimContext & SimContext)
```

AST · строки 664–671

```
666 Записывает в CommonLegacySettings значение nullptr
667 Записывает в NavMoverComponent значение nullptr
668 Записывает в NavDataInterface значение nullptr
670 Вызывает Super::OnUnregistered(SimContext)
```

<a id="sym-271183"></a>

## UAsyncNavWalkingMode::CaptureOutputState

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/AsyncNavWalkingMode.cpp, строка 673 · function

```
void UAsyncNavWalkingMode::CaptureOutputState(const FMoverDefaultSyncState & StartSyncState,const FVector & FinalLocation,const FRotator & FinalRotation,const FMovementRecord & Record,const FVector & AngularVelocityDegrees,FMoverDefaultSyncState & OutputSyncState,FMoverTickEndData & TickEndData) const
```

AST · строки 673–686

```
675 Объявляет — UMoverBlackboard* SimBlackboard = GetMoverComponent()->GetSimBlackboard_Mutable();
677 Вызывает SimBlackboard->Invalidate(CommonBlackboard::LastFoundDynamicMovementBase)
679 Вызывает OutputSyncState.SetTransforms_WorldSpace(FinalLocation, FinalRotation, Record.GetRelevantVelocity(), AngularVelocityDegrees, nullptr)
685 Записывает в TickEndData.MovementEndState.bEndedWithNoChanges значение OutputSyncState.IsNearlyEqual(StartSyncState)
```

<a id="sym-271184"></a>

## UAsyncWalkingMode::UAsyncWalkingMode

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/AsyncWalkingMode.cpp, строка 21 · function

```
UAsyncWalkingMode::UAsyncWalkingMode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–27

```
22 Инициализирует — : Super(ObjectInitializer)
24 Вызывает SharedSettingsClasses.Add(UCommonLegacyMovementSettings::StaticClass())
26 Вызывает GameplayTags.AddTag(Mover_IsOnGround)
```

<a id="sym-271185"></a>

## UAsyncWalkingMode::Activate

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/AsyncWalkingMode.cpp, строка 29 · function

```
void UAsyncWalkingMode::Activate(const FMoverEventContext & Context,FName PrevModeName,const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,FMoverSyncState * OutSyncState,FMoverAuxStateContext * OutAuxState)
```

AST · строки 29–38

```
31 Вызывает Super::Activate(Context, PrevModeName, SimContext, StartState, OutSyncState, OutAuxState)
34 Если (UMoverBlackboard* SimBlackboard = GetMoverComponent()->GetSimBlackboard_Mutable())
36   Вызывает SimBlackboard->Invalidate(CommonBlackboard::LastFloorResult)
```

<a id="sym-271186"></a>

## UAsyncWalkingMode::GenerateMove_Implementation

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/AsyncWalkingMode.cpp, строка 40 · function

```
void UAsyncWalkingMode::GenerateMove_Implementation(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

AST · строки 40–127

```
42 Объявляет — const UMoverComponent* MoverComp = GetMoverComponent();
43 Объявляет — const FCharacterDefaultInputs* CharacterInputs = StartState.InputCmd.InputCollection.FindDataByType<FCharacterDefaultInputs>();
44 Объявляет — const FMoverDefaultSyncState* StartingSyncState = StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
45 Вызывает check(StartingSyncState)
47 Если (!CommonLegacySettings.IsValid())
49   Завершает вызов без значения
52 Объявляет — const float DeltaSeconds = TimeStep.StepMs * 0.001f;
53 Объявляет — FFloorCheckResult LastFloorResult;
54 Объявляет — FVector MovementNormal;
56 Объявляет — UMoverBlackboard* SimBlackboard = MoverComp->GetSimBlackboard_Mutable();
57 Объявляет — FVector UpDirection = MoverComp->GetUpDirection();
60 Если (SimBlackboard && SimBlackboard->TryGet(CommonBlackboard::LastFloorResult, LastFloorResult) && LastFloorResult.IsWalkableFloor())
62   Записывает в MovementNormal значение LastFloorResult.HitResult.ImpactNormal
64 Иначе
66   Записывает в MovementNormal значение UpDirection
69 Объявляет — FRotator IntendedOrientation_WorldSpace;
71 Если (!CharacterInputs || CharacterInputs->OrientationIntent.IsNearlyZero())
73   Записывает в IntendedOrientation_WorldSpace значение StartingSyncState->GetOrientation_WorldSpace()
75 Иначе
77   Записывает в IntendedOrientation_WorldSpace значение CharacterInputs->GetOrientationIntentDir_WorldSpace().ToOrientationRotator()
80 Записывает в IntendedOrientation_WorldSpace значение UMovementUtils::ApplyGravityToOrientationIntent(IntendedOrientation_WorldSpace, MoverComp->GetWorldToGravityTransform(), CommonLegacySettings->bShouldRemainVertical)
82 Объявляет — FGroundMoveParams Params;
84 Если (CharacterInputs)
86   Записывает в Params.MoveInputType значение CharacterInputs->GetMoveInputType()
88   Объявляет — const bool bMaintainInputMagnitude = true;
89   Записывает в Params.MoveInput значение UPlanarConstraintUtils::ConstrainDirectionToPlane(MoverComp->GetPlanarConstraint(), CharacterInputs->GetMoveInput_WorldSpace(), bMaintainInputMagnitude)
91 Иначе
93   Записывает в Params.MoveInputType значение EMoveInputType::None
94   Записывает в Params.MoveInput значение FVector::ZeroVector
97 Записывает в Params.OrientationIntent значение IntendedOrientation_WorldSpace
98 Записывает в Params.PriorVelocity значение FVector::VectorPlaneProject(StartingSyncState->GetVelocity_WorldSpace(), MovementNormal)
99 Записывает в Params.PriorOrientation значение StartingSyncState->GetOrientation_WorldSpace()
100 Записывает в Params.GroundNormal значение MovementNormal
101 Записывает в Params.TurningRate значение CommonLegacySettings->TurningRate
102 Записывает в Params.TurningBoost значение CommonLegacySettings->TurningBoost
103 Записывает в Params.MaxSpeed значение CommonLegacySettings->MaxSpeed
104 Записывает в Params.Acceleration значение CommonLegacySettings->Acceleration
105 Записывает в Params.Deceleration значение CommonLegacySettings->Deceleration
106 Записывает в Params.DeltaSeconds значение DeltaSeconds
107 Записывает в Params.WorldToGravityQuat значение MoverComp->GetWorldToGravityTransform()
108 Записывает в Params.UpDirection значение UpDirection
109 Записывает в Params.bUseAccelerationForVelocityMove значение CommonLegacySettings->bUseAccelerationForVelocityMove
111 Если (Params.MoveInput.SizeSquared() > 0.f && !UMovementUtils::IsExceedingMaxSpeed(Params.PriorVelocity, CommonLegacySettings->MaxSpeed))
113   Записывает в Params.Friction значение CommonLegacySettings->GroundFriction
115 Иначе
117   Записывает в Params.Friction значение CommonLegacySettings->bUseSeparateBrakingFriction ? CommonLegacySettings->BrakingFriction : CommonLegacySettings->GroundFriction
118   Обновляет Params.Friction операцией *= с CommonLegacySettings->BrakingFrictionFactor
121 Записывает в OutProposedMove значение UGroundMovementUtils::ComputeControlledGroundMove(Params)
123 Если (TurnGenerator)
125   Записывает в OutProposedMove.AngularVelocityDegrees значение ITurnGeneratorInterface::Execute_GetTurn(TurnGenerator, IntendedOrientation_WorldSpace, StartState, *StartingSyncState, TimeStep, OutProposedMove, SimBlackboard)
```

<a id="sym-271187"></a>

## UAsyncWalkingMode::SimulationTick_Implementation

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/AsyncWalkingMode.cpp, строка 129 · function

```
void UAsyncWalkingMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

AST с фрагментами · строки 129–352

```
131 Если (!CommonLegacySettings.IsValid())
133   Завершает вызов без значения
136 Объявляет — UMoverComponent* MoverComp = GetMoverComponent();
137 Объявляет — const FMoverTickStartData& StartState = Params.StartState;
138 Объявляет — FProposedMove ProposedMove = Params.ProposedMove;
140 Объявляет — const FCharacterDefaultInputs* CharacterInputs = StartState.InputCmd.InputCollection.FindDataByType<FCharacterDefaultInputs>();
141 Объявляет — const FMoverDefaultSyncState* StartingSyncState = StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
142 Вызывает check(StartingSyncState)
144 Объявляет — FMoverDefaultSyncState& OutputSyncState = OutputState.SyncState.SyncStateCollection.FindOrAddMutableDataByType<FMoverDefaultSyncState>();
147 Объявляет — const float DeltaSeconds = Params.TimeStep.StepMs * 0.001f;
149 Объявляет — const FVector OrigMoveDelta = ProposedMove.LinearVelocity * DeltaSeconds;
151 Объявляет — const FVector StartLocation = StartingSyncState->GetLocation_WorldSpace();
152 Объявляет — const FVector TargetLocation = StartLocation + OrigMoveDelta;
155 Объявляет — FMovementRecord MoveRecord;
156 Вызывает MoveRecord.SetDeltaSeconds(DeltaSeconds)
158 Объявляет — FFloorCheckResult CurrentFloor;
159 Объявляет — UMoverBlackboard* SimBlackboard = MoverComp->GetSimBlackboard_Mutable();
161 Объявляет — FVector UpDirection = MoverComp->GetUpDirection();
163 Объявляет — FFloorCheckSettings FloorCheckSettings;
164 Записывает в FloorCheckSettings.FloorSweepDistance значение CommonLegacySettings->FloorSweepDistance
165 Записывает в FloorCheckSettings.MaxWalkSlopeCosine значение CommonLegacySettings->MaxWalkSlopeCosine
166 Записывает в FloorCheckSettings.bUseFlatBaseForFloorChecks значение CommonLegacySettings->bUseFlatBaseForFloorChecks
167 Записывает в FloorCheckSettings.PerchRadiusThreshold значение CommonLegacySettings->PerchRadiusThreshold
170 Если (!SimBlackboard->TryGet(CommonBlackboard::LastFloorResult, CurrentFloor))
172   Вызывает UFloorQueryUtils::FindFloor(Params.MovingComps, FloorCheckSettings, StartLocation, CurrentFloor)
175 Записывает в OutputSyncState.MoveDirectionIntent значение (ProposedMove.bHasDirIntent ? ProposedMove.DirectionIntent : FVector::ZeroVector)
177 Объявляет — const FRotator StartingOrient = StartingSyncState->GetOrientation_WorldSpace();
178 Объявляет — const FRotator TargetOrient = UMovementUtils::ApplyAngularVelocityToRotator(StartingOrient, ProposedMove.AngularVelocityDegrees, DeltaSeconds);
179 Объявляет — const bool bIsOrientationChanging = !StartingOrient.Equals(TargetOrient);
181 Объявляет — const FQuat StartRotation = StartingOrient.Quaternion();
183 Объявляет — FQuat TargetRotation = TargetOrient.Quaternion();
184 Если (CommonLegacySettings->bShouldRemainVertical)
186   Записывает в TargetRotation значение FRotationMatrix::MakeFromZX(UpDirection, TargetRotation.GetForwardVector()).ToQuat()
189 Объявляет — FVector LocationInProgress = StartLocation;
190 Объявляет — FQuat RotationInProgress = StartRotation;
192 Объявляет — FHitResult MoveHitResult(1.f);
194 Объявляет — FVector CurMoveDelta = OrigMoveDelta;
196 Объявляет — bool bDidAttemptMovement = false;
198 Объявляет — float PercentTimeAppliedSoFar = MoveHitResult.Time;
199 Объявляет — bool bWasFirstMoveBlocked = false;
201 Если (!CurMoveDelta.IsNearlyZero() || bIsOrientationChanging)
204   Записывает в bDidAttemptMovement значение true
206   Объявляет — const bool bWouldMove = UAsyncMovementUtils::TestDepenetratingMove(Params.MovingComps, StartLocation, TargetLocation, StartRotation, TargetRotation, /* bShouldSweep */ true, OUT MoveHitResult, MoveRecord);
208   Объявляет — float LastMoveSeconds = DeltaSeconds;
210   Записывает в LocationInProgress значение StartLocation + ((TargetLocation - StartLocation) * MoveHitResult.Time)
211   Записывает в RotationInProgress значение FQuat::Slerp(StartRotation, TargetRotation, MoveHitResult.Time)
213   Если (MoveHitResult.bStartPenetrating)
218   Иначе
218     Если (MoveHitResult.IsValidBlockingHit())
221       Записывает в PercentTimeAppliedSoFar значение MoveHitResult.Time
224       Если ((MoveHitResult.Time > 0.f) && (MoveHitResult.Normal.Dot(UpDirection) > UE_KINDA_SMALL_NUMBER) && UFloorQueryUtils::IsHitSurfaceWalkable(MoveHitResult, UpDirection, CommonLegacySettings->MaxWalkSlopeCosine))
228         Объявляет — const float PercentTimeRemaining = 1.f - PercentTimeAppliedSoFar;
229         Записывает в CurMoveDelta значение UGroundMovementUtils::ComputeDeflectedMoveOntoRamp(CurMoveDelta * PercentTimeRemaining, UpDirection, MoveHitResult, CommonLegacySettings->MaxWalkSlopeCosine, CurrentFloor.bLineTrace)
231         Вызывает UAsyncMovementUtils::TestDepenetratingMove(Params.MovingComps, LocationInProgress, LocationInProgress+CurMoveDelta, RotationInProgress, TargetRotation, /*bShouldSweep=*/ true, OUT MoveHitResult, MoveRecord)
233         Записывает в LastMoveSeconds значение PercentTimeRemaining * LastMoveSeconds
235         Записывает в LocationInProgress значение LocationInProgress + ((MoveHitResult.TraceEnd - MoveHitResult.TraceStart) * MoveHitResult.Time)
236         Записывает в RotationInProgress значение FQuat::Slerp(RotationInProgress, TargetRotation, MoveHitResult.Time)
238         Объявляет — const float SecondHitPercent = MoveHitResult.Time * PercentTimeRemaining;
239         Записывает в PercentTimeAppliedSoFar значение FMath::Clamp(PercentTimeAppliedSoFar + SecondHitPercent, 0.f, 1.f)
242       Если (MoveHitResult.IsValidBlockingHit())
247         Если (UGroundMovementUtils::CanStepUpOnHitSurface(MoveHitResult))
250           Объявляет — const FVector PreStepUpLocation = LocationInProgress;
251           Объявляет — const FVector DownwardDir = -UpDirection;
253           Объявляет — FOptionalFloorCheckResult StepUpFloorResult;
254           Объявляет — FVector PostStepUpLocation;
256           Объявляет — float StepUpMovePercentage = UGroundMovementUtils::TestMoveToStepOver(Params.MovingComps, DownwardDir, CommonLegacySettings->MaxStepHeight, FloorCheckSettings, OrigMoveDelta * (1.f - PercentTimeAppliedSoFar), RotationInProgress, MoveHitResult, CurrentFloor, false, &StepUpFloorResult, PostStepUpLocation, MoveRecord);
257           Записывает в PercentTimeAppliedSoFar значение FMath::Clamp(PercentTimeAppliedSoFar + (StepUpMovePercentage * (1.f - PercentTimeAppliedSoFar)), 0.f, 1.f)
258           Если (StepUpMovePercentage > 0)
260             Записывает в LocationInProgress значение PostStepUpLocation
261             Записывает в RotationInProgress значение TargetRotation
262             Записывает в PercentTimeAppliedSoFar значение 1.0f
264           Иначе
266             Объявляет — FMoverOnImpactParams ImpactParams(DefaultModeNames::Walking, MoveHitResult, OrigMoveDelta);
267             Вызывает MoverComp->HandleImpact(ImpactParams)
268             Объявляет — float PercentAvailableToSlide = 1.f - PercentTimeAppliedSoFar;
270             Объявляет — float SlideAmount = UGroundMovementUtils::TestGroundedMoveAlongHitSurface(Params.MovingComps, OrigMoveDelta, LocationInProgress, TargetRotation, /*bHandleImpact=*/true, CommonLegacySettings->MaxStepHeight, CommonLegacySettings->MaxWalkSlopeCosine, IN OUT MoveHitResult, IN OUT MoveRecord);
272             Записывает в LocationInProgress значение LocationInProgress + ((MoveHitResult.TraceEnd - MoveHitResult.TraceStart) * SlideAmount)
273             Записывает в RotationInProgress значение FQuat::Slerp(RotationInProgress, TargetRotation, SlideAmount)
274             Обновляет PercentTimeAppliedSoFar операцией += с PercentAvailableToSlide * SlideAmount
277         Иначе
277           Если (MoveHitResult.Component.IsValid() && !MoveHitResult.Component.Get()->CanCharacterStepUp(Cast<APawn>(MoveHitResult.GetActor())))
279             Объявляет — FMoverOnImpactParams ImpactParams(DefaultModeNames::Walking, MoveHitResult, OrigMoveDelta);
280             Вызывает MoverComp->HandleImpact(ImpactParams)
281             Объявляет — float PercentAvailableToSlide = 1.f - PercentTimeAppliedSoFar;
283             Объявляет — float SlideAmount = UGroundMovementUtils::TestGroundedMoveAlongHitSurface(Params.MovingComps, OrigMoveDelta, LocationInProgress, TargetRotation, /*bHandleImpact=*/true, CommonLegacySettings->MaxStepHeight, CommonLegacySettings->MaxWalkSlopeCosine, IN OUT MoveHitResult, IN OUT MoveRecord);
285             Записывает в LocationInProgress значение LocationInProgress + ((MoveHitResult.TraceEnd - MoveHitResult.TraceStart) * SlideAmount)
286             Записывает в RotationInProgress значение FQuat::Slerp(RotationInProgress, TargetRotation, SlideAmount)
289             Обновляет PercentTimeAppliedSoFar операцией += с PercentAvailableToSlide * SlideAmount
295   Вызывает UFloorQueryUtils::FindFloor(Params.MovingComps, FloorCheckSettings, LocationInProgress, CurrentFloor)
297   Если (CurrentFloor.IsWalkableFloor())
299     Записывает в LocationInProgress значение UGroundMovementUtils::TestMoveToAdjustToFloor(Params.MovingComps, LocationInProgress, RotationInProgress, CommonLegacySettings->MaxWalkSlopeCosine, IN OUT CurrentFloor, MoveRecord)
302   Если (!CurrentFloor.IsWalkableFloor() && !CurrentFloor.HitResult.bStartPenetrating)
305     Записывает в OutputState.MovementEndState.NextModeName значение CommonLegacySettings->AirMovementModeName
306     Записывает в OutputState.MovementEndState.RemainingMs значение Params.TimeStep.StepMs - (Params.TimeStep.StepMs * PercentTimeAppliedSoFar)
307     Вызывает MoveRecord.SetDeltaSeconds((Params.TimeStep.StepMs - OutputState.MovementEndState.RemainingMs) * 0.001f)
308     Вызывает CaptureFinalState(StartingSyncState, LocationInProgress, RotationInProgress.Rotator(), bDidAttemptMovement, CurrentFloor, MoveRecord, ProposedMove.AngularVelocityDegrees, OutputSyncState)
309     Завершает вызов без значения
312 Иначе
350 Вызывает CaptureFinalState(StartingSyncState, LocationInProgress, RotationInProgress.Rotator(), bDidAttemptMovement, CurrentFloor, MoveRecord, ProposedMove.AngularVelocityDegrees, OutputSyncState)
```

<a id="sym-271188"></a>

## UAsyncWalkingMode::GetTurnGenerator

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/AsyncWalkingMode.cpp, строка 354 · function

```
UObject * UAsyncWalkingMode::GetTurnGenerator()
```

AST · строки 354–357

```
356 Возвращает TurnGenerator
```

<a id="sym-271189"></a>

## UAsyncWalkingMode::SetTurnGeneratorClass

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/AsyncWalkingMode.cpp, строка 359 · function

```
void UAsyncWalkingMode::SetTurnGeneratorClass(TSubclassOf<UObject> TurnGeneratorClass)
```

AST · строки 359–369

```
361 Если (TurnGeneratorClass)
363   Записывает в TurnGenerator значение NewObject<UObject>(this, TurnGeneratorClass)
365 Иначе
367   Записывает в TurnGenerator значение nullptr
```

<a id="sym-271190"></a>

## UAsyncWalkingMode::OnRegistered

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/AsyncWalkingMode.cpp, строка 372 · function

```
void UAsyncWalkingMode::OnRegistered(const FName ModeName,const FMoverSimContext & SimContext)
```

AST · строки 372–378

```
374 Вызывает Super::OnRegistered(ModeName, SimContext)
376 Записывает в CommonLegacySettings значение GetMoverComponent()->FindSharedSettings<UCommonLegacyMovementSettings>()
377 Вызывает ensureMsgf(CommonLegacySettings.IsValid(), TEXT("Failed to find instance of CommonLegacyMovementSettings on %s. Movement may not function properly."), *GetPathNameSafe(this))
```

<a id="sym-271191"></a>

## UAsyncWalkingMode::OnUnregistered

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/AsyncWalkingMode.cpp, строка 380 · function

```
void UAsyncWalkingMode::OnUnregistered(const FMoverSimContext & SimContext)
```

AST · строки 380–385

```
382 Записывает в CommonLegacySettings значение nullptr
384 Вызывает Super::OnUnregistered(SimContext)
```

<a id="sym-271192"></a>

## UAsyncWalkingMode::CaptureFinalState

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/AsyncWalkingMode.cpp, строка 387 · function

```
void UAsyncWalkingMode::CaptureFinalState(const FMoverDefaultSyncState * StartingState,const FVector FinalLocation,const FRotator FinalRotation,bool bDidAttemptMovement,const FFloorCheckResult & FloorResult,const FMovementRecord & Record,const FVector & AngularVelocityDegrees,FMoverDefaultSyncState & OutputSyncState) const
```

AST с фрагментами · строки 387–440

```
389 Объявляет — FRelativeBaseInfo PriorBaseInfo;
391 Объявляет — const UMoverComponent* MoverComp = GetMoverComponent();
392 Объявляет — UMoverBlackboard* SimBlackboard = MoverComp->GetSimBlackboard_Mutable();
394 Объявляет — const bool bHasPriorBaseInfo = SimBlackboard->TryGet(CommonBlackboard::LastFoundDynamicMovementBase, PriorBaseInfo);
396 Объявляет — FRelativeBaseInfo CurrentBaseInfo = UpdateFloorAndBaseInfo(FloorResult, FinalLocation);
400 Если (CurrentBaseInfo.HasRelativeInfo() && bHasPriorBaseInfo && !bDidAttemptMovement && PriorBaseInfo.UsesSameBase(CurrentBaseInfo))
404   Записывает в CurrentBaseInfo.ContactLocalPosition значение PriorBaseInfo.ContactLocalPosition
405   Записывает в CurrentBaseInfo.WorldspaceOffsetFromContactPos значение PriorBaseInfo.WorldspaceOffsetFromContactPos
408 Если (CurrentBaseInfo.HasRelativeInfo())
410   Вызывает SimBlackboard->Set(CommonBlackboard::LastFoundDynamicMovementBase, CurrentBaseInfo)
412   Вызывает OutputSyncState.SetTransforms_WorldSpace( FinalLocation, FinalRotation, Record.GetRelevantVelocity(), AngularVelocityDegrees, CurrentBaseInfo.MovementBase.Get(), CurrentBaseInfo.BoneName)
418 Иначе
420   Вызывает SimBlackboard->Invalidate(CommonBlackboard::LastFoundDynamicMovementBase)
422   Объявляет — FVector NewWorldVelocity = Record.GetRelevantVelocity();
425   Если (const UPrimitiveComponent* BaseComp = StartingState->GetMovementBase())
427     Объявляет — FVector DepartingBaseVelocity;
428     Если (UBasedMovementUtils::GetMovementBaseVelocityAtPoint(BaseComp, FinalLocation, OUT DepartingBaseVelocity))
430       Обновляет NewWorldVelocity операцией += с DepartingBaseVelocity
434   Вызывает OutputSyncState.SetTransforms_WorldSpace( FinalLocation, FinalRotation, NewWorldVelocity, AngularVelocityDegrees, nullptr)
```

<a id="sym-271193"></a>

## UAsyncWalkingMode::UpdateFloorAndBaseInfo

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/AsyncWalkingMode.cpp, строка 443 · function

```
FRelativeBaseInfo UAsyncWalkingMode::UpdateFloorAndBaseInfo(const FFloorCheckResult & FloorResult,FVector CurrentLocation) const
```

AST · строки 443–458

```
445 Объявляет — FRelativeBaseInfo ReturnBaseInfo;
447 Объявляет — const UMoverComponent* MoverComp = GetMoverComponent();
448 Объявляет — UMoverBlackboard* SimBlackboard = MoverComp->GetSimBlackboard_Mutable();
450 Вызывает SimBlackboard->Set(CommonBlackboard::LastFloorResult, FloorResult)
452 Если (FloorResult.IsWalkableFloor() && UBasedMovementUtils::IsADynamicBase(FloorResult.HitResult.GetComponent()))
454   Вызывает ReturnBaseInfo.SetFromFloorResult(FloorResult, CurrentLocation, MoverComp->GetUpDirection())
457 Возвращает ReturnBaseInfo
```

<a id="sym-271194"></a>

## UFallingMode::UFallingMode

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/FallingMode.cpp, строка 16 · function

```
UFallingMode::UFallingMode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–33

```
17 Инициализирует — : Super(ObjectInitializer) , bCancelVerticalSpeedOnLanding(true) , AirControlPercentage(0.4f) , FallingDeceleration(200.0f) , FallingLateralFriction(0.0f) , OverTerminalSpeedFallingDeceleration(800.0f) , TerminalMovementPlaneSpeed(1500.0f) , bShouldClampTerminalVerticalSpeed(true) , VerticalFallingDeceleration(4000.0f) , TerminalVerticalSpeed(2000.0f)
28 Вызывает SharedSettingsClasses.Add(UCommonLegacyMovementSettings::StaticClass())
30 Вызывает GameplayTags.AddTag(Mover_IsInAir)
31 Вызывает GameplayTags.AddTag(Mover_IsFalling)
32 Вызывает GameplayTags.AddTag(Mover_SkipVerticalAnimRootMotion)
```

<a id="sym-271195"></a>

## UFallingMode::GenerateMove_Implementation

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/FallingMode.cpp, строка 36 · function

```
void UFallingMode::GenerateMove_Implementation(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

AST · строки 36–143

```
38 Объявляет — const UMoverComponent* MoverComp = GetMoverComponent();
39 Объявляет — const FCharacterDefaultInputs* CharacterInputs = StartState.InputCmd.InputCollection.FindDataByType<FCharacterDefaultInputs>();
40 Объявляет — const FMoverDefaultSyncState* StartingSyncState = StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
41 Вызывает check(StartingSyncState)
43 Объявляет — const float DeltaSeconds = TimeStep.StepMs * 0.001f;
45 Объявляет — FVector UpDirection = MoverComp->GetUpDirection();
49 Объявляет — const FVector StartVelocity = StartingSyncState->GetVelocity_WorldSpace();
50 Объявляет — const FVector StartHorizontalVelocity = FVector::VectorPlaneProject(StartVelocity, UpDirection);
52 Объявляет — FFreeMoveParams Params;
53 Если (CharacterInputs)
55   Записывает в Params.MoveInputType значение CharacterInputs->GetMoveInputType()
56   Объявляет — const bool bMaintainInputMagnitude = true;
57   Записывает в Params.MoveInput значение UPlanarConstraintUtils::ConstrainDirectionToPlane(MoverComp->GetPlanarConstraint(), CharacterInputs->GetMoveInput_WorldSpace(), bMaintainInputMagnitude)
59 Иначе
61   Записывает в Params.MoveInputType значение EMoveInputType::None
62   Записывает в Params.MoveInput значение FVector::ZeroVector
65 Обновляет Params.MoveInput операцией *= с AirControlPercentage
67 Записывает в Params.MoveInput значение FVector::VectorPlaneProject(Params.MoveInput, UpDirection)
69 Объявляет — FRotator IntendedOrientation_WorldSpace;
71 Если (!CharacterInputs || CharacterInputs->OrientationIntent.IsNearlyZero())
73   Записывает в IntendedOrientation_WorldSpace значение StartingSyncState->GetOrientation_WorldSpace()
75 Иначе
77   Записывает в IntendedOrientation_WorldSpace значение CharacterInputs->GetOrientationIntentDir_WorldSpace().ToOrientationRotator()
80 Записывает в IntendedOrientation_WorldSpace значение UMovementUtils::ApplyGravityToOrientationIntent(IntendedOrientation_WorldSpace, MoverComp->GetWorldToGravityTransform(), CommonLegacySettings->bShouldRemainVertical)
82 Записывает в Params.OrientationIntent значение IntendedOrientation_WorldSpace
83 Записывает в Params.PriorVelocity значение StartHorizontalVelocity
84 Записывает в Params.PriorOrientation значение StartingSyncState->GetOrientation_WorldSpace()
85 Записывает в Params.DeltaSeconds значение DeltaSeconds
86 Записывает в Params.TurningRate значение CommonLegacySettings->TurningRate
87 Записывает в Params.TurningBoost значение CommonLegacySettings->TurningBoost
88 Записывает в Params.MaxSpeed значение CommonLegacySettings->MaxSpeed
89 Записывает в Params.Acceleration значение CommonLegacySettings->Acceleration
90 Записывает в Params.Deceleration значение FallingDeceleration
91 Записывает в Params.WorldToGravityQuat значение MoverComp->GetWorldToGravityTransform()
92 Записывает в Params.bUseAccelerationForVelocityMove значение CommonLegacySettings->bUseAccelerationForVelocityMove
93 Записывает в Params.Friction значение FallingLateralFriction
96 Если (Params.MoveInput.Dot(StartVelocity) > 0 && StartHorizontalVelocity.Size() >= TerminalMovementPlaneSpeed)
98   Записывает в Params.Deceleration значение OverTerminalSpeedFallingDeceleration
101 Объявляет — UMoverBlackboard* SimBlackboard = MoverComp->GetSimBlackboard_Mutable();
102 Объявляет — FFloorCheckResult LastFloorResult;
104 Если (SimBlackboard && SimBlackboard->TryGet(CommonBlackboard::LastFloorResult, LastFloorResult))
106   Если (LastFloorResult.HitResult.IsValidBlockingHit() && LastFloorResult.HitResult.Normal.Dot(UpDirection) > UE::MoverUtils::VERTICAL_SLOPE_NORMAL_MAX_DOT && !LastFloorResult.IsWalkableFloor())
109     Если (FVector::DotProduct(Params.MoveInput, LastFloorResult.HitResult.Normal) < 0.f)
112       Объявляет — const FVector FallingHitNormal = FVector::VectorPlaneProject( LastFloorResult.HitResult.Normal, -UpDirection).GetSafeNormal();
113       Записывает в Params.MoveInput значение FVector::VectorPlaneProject(Params.MoveInput, FallingHitNormal)
118 Записывает в OutProposedMove значение UAirMovementUtils::ComputeControlledFreeMove(Params)
119 Объявляет — const FVector VelocityWithGravity = StartVelocity + UMovementUtils::ComputeVelocityFromGravity(MoverComp->GetGravityAcceleration(), DeltaSeconds);
122 Если (VelocityWithGravity.GetAbs().Dot(UpDirection) > TerminalVerticalSpeed)
124   Если (bShouldClampTerminalVerticalSpeed)
126     Объявляет — const float ClampedVerticalSpeed = FMath::Sign(VelocityWithGravity.Dot(UpDirection)) * TerminalVerticalSpeed;
127     Вызывает UMovementUtils::SetGravityVerticalComponent(OutProposedMove.LinearVelocity, ClampedVerticalSpeed, UpDirection)
129   Иначе
131     Объявляет — float DesiredDeceleration = FMath::Abs(TerminalVerticalSpeed - VelocityWithGravity.GetAbs().Dot(UpDirection)) / DeltaSeconds;
132     Объявляет — float DecelerationToApply = FMath::Min(DesiredDeceleration, VerticalFallingDeceleration);
133     Записывает в DecelerationToApply значение FMath::Sign(VelocityWithGravity.Dot(UpDirection)) * DecelerationToApply * DeltaSeconds
134     Объявляет — FVector MaxUpDirVelocity = VelocityWithGravity * UpDirection - (UpDirection * DecelerationToApply);
136     Вызывает UMovementUtils::SetGravityVerticalComponent(OutProposedMove.LinearVelocity, MaxUpDirVelocity.Dot(UpDirection), UpDirection)
139 Иначе
141   Вызывает UMovementUtils::SetGravityVerticalComponent(OutProposedMove.LinearVelocity, VelocityWithGravity.Dot(UpDirection), UpDirection)
```

<a id="sym-271196"></a>

## UFallingMode::SimulationTick_Implementation

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/FallingMode.cpp, строка 145 · function

```
void UFallingMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

AST с фрагментами · строки 145–265

```
147 Объявляет — UMoverComponent* MoverComponent = GetMoverComponent();
148 Объявляет — const FMoverTickStartData& StartState = Params.StartState;
149 Объявляет — USceneComponent* UpdatedComponent = Params.MovingComps.UpdatedComponent.Get();
150 Объявляет — FProposedMove ProposedMove = Params.ProposedMove;
152 Если (!UpdatedComponent)
154   Завершает вызов без значения
157 Объявляет — const FCharacterDefaultInputs* CharacterInputs = StartState.InputCmd.InputCollection.FindDataByType<FCharacterDefaultInputs>();
158 Объявляет — const FMoverDefaultSyncState* StartingSyncState = StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
159 Вызывает check(StartingSyncState)
161 Объявляет — FMoverDefaultSyncState& OutputSyncState = OutputState.SyncState.SyncStateCollection.FindOrAddMutableDataByType<FMoverDefaultSyncState>();
163 Объявляет — const float DeltaSeconds = Params.TimeStep.StepMs * 0.001f;
164 Объявляет — float PctTimeApplied = 0.f;
166 Объявляет — FMovementRecord MoveRecord;
167 Вызывает MoveRecord.SetDeltaSeconds(DeltaSeconds)
169 Объявляет — UMoverBlackboard* SimBlackboard = MoverComponent->GetSimBlackboard_Mutable();
171 Вызывает SimBlackboard->Invalidate(CommonBlackboard::LastFloorResult)
172 Вызывает SimBlackboard->Invalidate(CommonBlackboard::LastFoundDynamicMovementBase)
174 Записывает в OutputSyncState.MoveDirectionIntent значение (ProposedMove.bHasDirIntent ? ProposedMove.DirectionIntent : FVector::ZeroVector)
177 Объявляет — const FRotator StartingOrient = StartingSyncState->GetOrientation_WorldSpace();
178 Объявляет — const FRotator TargetOrient = UMovementUtils::ApplyAngularVelocityToRotator(StartingOrient, ProposedMove.AngularVelocityDegrees, DeltaSeconds);
180 Объявляет — const FVector StartingFallingVelocity = StartingSyncState->GetVelocity_WorldSpace();
182 Объявляет — const FVector UpDirection = MoverComponent->GetUpDirection();
184 Объявляет — FFloorCheckSettings FloorCheckSettings;
185 Записывает в FloorCheckSettings.FloorSweepDistance значение CommonLegacySettings->FloorSweepDistance
186 Записывает в FloorCheckSettings.MaxWalkSlopeCosine значение CommonLegacySettings->MaxWalkSlopeCosine
187 Записывает в FloorCheckSettings.bUseFlatBaseForFloorChecks значение CommonLegacySettings->bUseFlatBaseForFloorChecks
188 Записывает в FloorCheckSettings.PerchRadiusThreshold значение CommonLegacySettings->PerchRadiusThreshold
191 Если (FMath::IsNearlyZero(StartingFallingVelocity.Dot(UpDirection)) && !ProposedMove.LinearVelocity.IsNearlyZero() && ProposedMove.LinearVelocity.Dot(MoverComponent->GetUpDirection()) < 0.0)
195   Объявляет — FFloorCheckResult FloorUnderActor;
196   Вызывает UFloorQueryUtils::FindFloor(Params.MovingComps, FloorCheckSettings, UpdatedComponent->GetComponentLocation(), OUT FloorUnderActor)
198   Если (FloorUnderActor.IsWalkableFloor())
200     Вызывает UGroundMovementUtils::TryMoveToKeepMinHeightAboveFloor(MoverComponent, FloorUnderActor, CommonLegacySettings->MaxWalkSlopeCosine, MoveRecord)
201     Вызывает CaptureFinalState(UpdatedComponent, *StartingSyncState, FloorUnderActor, DeltaSeconds, DeltaSeconds * PctTimeApplied, ProposedMove.AngularVelocityDegrees, OutputSyncState, OutputState, MoveRecord)
202     Завершает вызов без значения
207 Объявляет — FVector MoveDelta = ProposedMove.LinearVelocity * DeltaSeconds;
209 Объявляет — FHitResult Hit(1.f);
210 Объявляет — FQuat TargetOrientQuat = TargetOrient.Quaternion();
212 Если (CommonLegacySettings->bShouldRemainVertical)
214   Записывает в TargetOrientQuat значение FRotationMatrix::MakeFromZX(UpDirection, TargetOrientQuat.GetForwardVector()).ToQuat()
217 Вызывает UMovementUtils::TrySafeMoveUpdatedComponent(Params.MovingComps, MoveDelta, TargetOrientQuat, true, Hit, ETeleportType::None, MoveRecord)
219 Объявляет — FFloorCheckResult LandingFloor;
222 Если (Hit.IsValidBlockingHit() && UpdatedComponent)
224   Объявляет — float LastMoveTimeSlice = DeltaSeconds;
225   Объявляет — float SubTimeTickRemaining = LastMoveTimeSlice * (1.f - Hit.Time);
227   Обновляет PctTimeApplied операцией += с Hit.Time * (1.f - PctTimeApplied)
230   Если (UAirMovementUtils::IsValidLandingSpot(Params.MovingComps, UpdatedComponent->GetComponentLocation(), Hit, FloorCheckSettings, OUT LandingFloor))
233     Вызывает UGroundMovementUtils::TryMoveToKeepMinHeightAboveFloor(MoverComponent, LandingFloor, CommonLegacySettings->MaxWalkSlopeCosine, MoveRecord)
234     Вызывает CaptureFinalState(UpdatedComponent, *StartingSyncState, LandingFloor, DeltaSeconds, DeltaSeconds * PctTimeApplied, ProposedMove.AngularVelocityDegrees, OutputSyncState, OutputState, MoveRecord)
235     Завершает вызов без значения
238   Записывает в LandingFloor.HitResult значение Hit
239   Вызывает SimBlackboard->Set(CommonBlackboard::LastFloorResult, LandingFloor)
241   Объявляет — FMoverOnImpactParams ImpactParams(DefaultModeNames::Falling, Hit, MoveDelta);
242   Вызывает MoverComponent->HandleImpact(ImpactParams)
245   Вызывает UAirMovementUtils::TryMoveToFallAlongSurface(Params.MovingComps, MoveDelta, (1.f - Hit.Time), TargetOrientQuat, Hit.Normal, Hit, true, FloorCheckSettings, LandingFloor, MoveRecord)
249   Обновляет PctTimeApplied операцией += с Hit.Time * (1.f - PctTimeApplied)
251   Если (LandingFloor.IsWalkableFloor())
253     Вызывает UGroundMovementUtils::TryMoveToKeepMinHeightAboveFloor(MoverComponent, LandingFloor, CommonLegacySettings->MaxWalkSlopeCosine, MoveRecord)
254     Вызывает CaptureFinalState(UpdatedComponent, *StartingSyncState, LandingFloor, DeltaSeconds, DeltaSeconds * PctTimeApplied, ProposedMove.AngularVelocityDegrees, OutputSyncState, OutputState, MoveRecord)
255     Завершает вызов без значения
258 Иначе
261   Записывает в PctTimeApplied значение 1.f
264 Вызывает CaptureFinalState(UpdatedComponent, *StartingSyncState, LandingFloor, DeltaSeconds, DeltaSeconds* PctTimeApplied, ProposedMove.AngularVelocityDegrees, OutputSyncState, OutputState, MoveRecord)
```

<a id="sym-271197"></a>

## UFallingMode::OnRegistered

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/FallingMode.cpp, строка 268 · function

```
void UFallingMode::OnRegistered(const FName ModeName,const FMoverSimContext & SimContext)
```

AST · строки 268–274

```
270 Вызывает Super::OnRegistered(ModeName, SimContext)
272 Записывает в CommonLegacySettings значение GetMoverComponent()->FindSharedSettings<UCommonLegacyMovementSettings>()
273 Вызывает ensureMsgf(CommonLegacySettings, TEXT("Failed to find instance of CommonLegacyMovementSettings on %s. Movement may not function properly."), *GetPathNameSafe(this))
```

<a id="sym-271198"></a>

## UFallingMode::OnUnregistered

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/FallingMode.cpp, строка 277 · function

```
void UFallingMode::OnUnregistered(const FMoverSimContext & SimContext)
```

AST · строки 277–282

```
279 Записывает в CommonLegacySettings значение nullptr
281 Вызывает Super::OnUnregistered(SimContext)
```

<a id="sym-271199"></a>

## UFallingMode::ProcessLanded

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/FallingMode.cpp, строка 284 · function

```
void UFallingMode::ProcessLanded(const FFloorCheckResult & FloorResult,FVector Location,FVector & Velocity,FRelativeBaseInfo & BaseInfo,FMoverTickEndData & TickEndData) const
```

AST · строки 284–325

```
286 Объявляет — const UMoverComponent* MoverComp = GetMoverComponent();
287 Объявляет — UMoverBlackboard* SimBlackboard = MoverComp->GetSimBlackboard_Mutable();
289 Объявляет — const FVector UpDir = MoverComp->GetUpDirection();
291 Объявляет — FName NextMovementMode = NAME_None;
293 Если (FloorResult.IsWalkableFloor())
295   Если (bCancelVerticalSpeedOnLanding)
297     Объявляет — const FPlane MovementPlane(FVector::ZeroVector, UpDir);
298     Записывает в Velocity значение UMovementUtils::ConstrainToPlane(Velocity, MovementPlane, false)
300   Иначе
302     Записывает в Velocity значение FVector::VectorPlaneProject(Velocity, FloorResult.HitResult.Normal)
306   Записывает в NextMovementMode значение CommonLegacySettings->GroundMovementModeName
308   Вызывает SimBlackboard->Set(CommonBlackboard::LastFloorResult, FloorResult)
310   Если (UBasedMovementUtils::IsADynamicBase(FloorResult.HitResult.GetComponent()))
312     Вызывает BaseInfo.SetFromFloorResult(FloorResult, Location, UpDir)
320 Если (!NextMovementMode.IsNone())
322   Записывает в TickEndData.MovementEndState.NextModeName значение NextMovementMode
323   Вызывает OnLanded.Broadcast(NextMovementMode, FloorResult.HitResult)
```

<a id="sym-271200"></a>

## UFallingMode::CaptureFinalState

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/FallingMode.cpp, строка 327 · function

```
void UFallingMode::CaptureFinalState(USceneComponent * UpdatedComponent,const FMoverDefaultSyncState & StartSyncState,const FFloorCheckResult & FloorResult,float DeltaSeconds,float DeltaSecondsUsed,const FVector & AngularVelocityDegrees,FMoverDefaultSyncState & OutputSyncState,FMoverTickEndData & TickEndData,FMovementRecord & Record) const
```

AST · строки 327–375

```
329 Объявляет — UMoverBlackboard* SimBlackboard = GetMoverComponent()->GetSimBlackboard_Mutable();
331 Объявляет — const FVector FinalLocation = UpdatedComponent->GetComponentLocation();
334 Объявляет — constexpr float MinRemainingSecondsToRefund = 0.0001f;
336 Если ((DeltaSeconds - DeltaSecondsUsed) >= MinRemainingSecondsToRefund)
338   Объявляет — const float PctOfTimeRemaining = (1.0f - (DeltaSecondsUsed / DeltaSeconds));
339   Записывает в TickEndData.MovementEndState.RemainingMs значение PctOfTimeRemaining * DeltaSeconds * 1000.f
341 Иначе
343   Записывает в TickEndData.MovementEndState.RemainingMs значение 0.f
346 Вызывает Record.SetDeltaSeconds( DeltaSecondsUsed )
349 Объявляет — FVector EffectiveVelocity = DeltaSecondsUsed <= UE_SMALL_NUMBER ? StartSyncState.GetVelocity_WorldSpace() : Record.GetRelevantVelocity();
352 Объявляет — FRelativeBaseInfo MovementBaseInfo;
353 Вызывает ProcessLanded(FloorResult, FinalLocation, EffectiveVelocity, MovementBaseInfo, TickEndData)
355 Если (MovementBaseInfo.HasRelativeInfo())
357   Вызывает SimBlackboard->Set(CommonBlackboard::LastFoundDynamicMovementBase, MovementBaseInfo)
359   Вызывает OutputSyncState.SetTransforms_WorldSpace( FinalLocation, UpdatedComponent->GetComponentRotation(), EffectiveVelocity, AngularVelocityDegrees, MovementBaseInfo.MovementBase.Get(), MovementBaseInfo.BoneName)
365 Иначе
367   Вызывает OutputSyncState.SetTransforms_WorldSpace( FinalLocation, UpdatedComponent->GetComponentRotation(), EffectiveVelocity, AngularVelocityDegrees, nullptr)
374 Записывает в UpdatedComponent->ComponentVelocity значение EffectiveVelocity
```

<a id="sym-271201"></a>

## UFlyingMode::UFlyingMode

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/FlyingMode.cpp, строка 14 · function

```
UFlyingMode::UFlyingMode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–21

```
15 Инициализирует — : Super(ObjectInitializer)
17 Вызывает SharedSettingsClasses.Add(UCommonLegacyMovementSettings::StaticClass())
19 Вызывает GameplayTags.AddTag(Mover_IsInAir)
20 Вызывает GameplayTags.AddTag(Mover_IsFlying)
```

<a id="sym-271202"></a>

## UFlyingMode::GenerateMove_Implementation

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/FlyingMode.cpp, строка 23 · function

```
void UFlyingMode::GenerateMove_Implementation(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

AST · строки 23–71

```
25 Объявляет — const UMoverComponent* MoverComp = GetMoverComponent();
26 Объявляет — const FCharacterDefaultInputs* CharacterInputs = StartState.InputCmd.InputCollection.FindDataByType<FCharacterDefaultInputs>();
27 Объявляет — const FMoverDefaultSyncState* StartingSyncState = StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
28 Вызывает check(StartingSyncState)
30 Объявляет — const float DeltaSeconds = TimeStep.StepMs * 0.001f;
32 Объявляет — FFreeMoveParams Params;
33 Если (CharacterInputs)
35   Записывает в Params.MoveInputType значение CharacterInputs->GetMoveInputType()
36   Объявляет — const bool bMaintainInputMagnitude = true;
37   Записывает в Params.MoveInput значение UPlanarConstraintUtils::ConstrainDirectionToPlane(MoverComp->GetPlanarConstraint(), CharacterInputs->GetMoveInput_WorldSpace(), bMaintainInputMagnitude)
39 Иначе
41   Записывает в Params.MoveInputType значение EMoveInputType::None
42   Записывает в Params.MoveInput значение FVector::ZeroVector
45 Объявляет — FRotator IntendedOrientation_WorldSpace;
47 Если (!CharacterInputs || CharacterInputs->OrientationIntent.IsNearlyZero())
49   Записывает в IntendedOrientation_WorldSpace значение StartingSyncState->GetOrientation_WorldSpace()
51 Иначе
53   Записывает в IntendedOrientation_WorldSpace значение CharacterInputs->GetOrientationIntentDir_WorldSpace().ToOrientationRotator()
56 Записывает в IntendedOrientation_WorldSpace значение UMovementUtils::ApplyGravityToOrientationIntent(IntendedOrientation_WorldSpace, MoverComp->GetWorldToGravityTransform(), CommonLegacySettings->bShouldRemainVertical)
58 Записывает в Params.OrientationIntent значение IntendedOrientation_WorldSpace
59 Записывает в Params.PriorVelocity значение StartingSyncState->GetVelocity_WorldSpace()
60 Записывает в Params.PriorOrientation значение StartingSyncState->GetOrientation_WorldSpace()
61 Записывает в Params.TurningRate значение CommonLegacySettings->TurningRate
62 Записывает в Params.TurningBoost значение CommonLegacySettings->TurningBoost
63 Записывает в Params.MaxSpeed значение CommonLegacySettings->MaxSpeed
64 Записывает в Params.Acceleration значение CommonLegacySettings->Acceleration
65 Записывает в Params.Deceleration значение CommonLegacySettings->Deceleration
66 Записывает в Params.DeltaSeconds значение DeltaSeconds
67 Записывает в Params.WorldToGravityQuat значение MoverComp->GetWorldToGravityTransform()
68 Записывает в Params.bUseAccelerationForVelocityMove значение CommonLegacySettings->bUseAccelerationForVelocityMove
70 Записывает в OutProposedMove значение UAirMovementUtils::ComputeControlledFreeMove(Params)
```

<a id="sym-271203"></a>

## UFlyingMode::SimulationTick_Implementation

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/FlyingMode.cpp, строка 73 · function

```
void UFlyingMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

AST с фрагментами · строки 73–153

```
75 Объявляет — UMoverComponent* MoverComp = GetMoverComponent();
76 Объявляет — const FMoverTickStartData& StartState = Params.StartState;
77 Объявляет — USceneComponent* UpdatedComponent = Params.MovingComps.UpdatedComponent.Get();
78 Объявляет — FProposedMove ProposedMove = Params.ProposedMove;
80 Если (!UpdatedComponent)
82   Завершает вызов без значения
85 Объявляет — const FCharacterDefaultInputs* CharacterInputs = StartState.InputCmd.InputCollection.FindDataByType<FCharacterDefaultInputs>();
86 Объявляет — const FMoverDefaultSyncState* StartingSyncState = StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
87 Вызывает check(StartingSyncState)
89 Объявляет — FMoverDefaultSyncState& OutputSyncState = OutputState.SyncState.SyncStateCollection.FindOrAddMutableDataByType<FMoverDefaultSyncState>();
91 Объявляет — const float DeltaSeconds = Params.TimeStep.StepMs * 0.001f;
93 Объявляет — FMovementRecord MoveRecord;
94 Вызывает MoveRecord.SetDeltaSeconds(DeltaSeconds)
96 Объявляет — UMoverBlackboard* SimBlackboard = MoverComp->GetSimBlackboard_Mutable();
98 Вызывает SimBlackboard->Invalidate(CommonBlackboard::LastFloorResult)
99 Вызывает SimBlackboard->Invalidate(CommonBlackboard::LastFoundDynamicMovementBase)
101 Записывает в OutputSyncState.MoveDirectionIntent значение (ProposedMove.bHasDirIntent ? ProposedMove.DirectionIntent : FVector::ZeroVector)
104 Объявляет — const FRotator StartingOrient = StartingSyncState->GetOrientation_WorldSpace();
106 Объявляет — const FRotator TargetOrient = UMovementUtils::ApplyAngularVelocityToRotator(StartingOrient, ProposedMove.AngularVelocityDegrees, DeltaSeconds);
107 Объявляет — const bool bIsOrientationChanging = !StartingOrient.Equals(TargetOrient);
109 Объявляет — FVector MoveDelta = ProposedMove.LinearVelocity * DeltaSeconds;
111 Объявляет — FQuat TargetOrientQuat = TargetOrient.Quaternion();
112 Если (CommonLegacySettings->bShouldRemainVertical)
114   Записывает в TargetOrientQuat значение FRotationMatrix::MakeFromZX(MoverComp->GetUpDirection(), TargetOrientQuat.GetForwardVector()).ToQuat()
117 Объявляет — FHitResult Hit(1.f);
119 Если (!MoveDelta.IsNearlyZero() || bIsOrientationChanging)
121   Вызывает UMovementUtils::TrySafeMoveUpdatedComponent(Params.MovingComps, MoveDelta, TargetOrientQuat, true, Hit, ETeleportType::None, MoveRecord)
124 Если (Hit.IsValidBlockingHit())
126   Объявляет — FMoverOnImpactParams ImpactParams(DefaultModeNames::Flying, Hit, MoveDelta);
127   Вызывает MoverComp->HandleImpact(ImpactParams)
130   Вызывает UMovementUtils::TryMoveToSlideAlongSurface(FMovingComponentSet(MoverComp), MoveDelta, 1.f - Hit.Time, TargetOrientQuat, Hit.Normal, Hit, true, MoveRecord)
133 Если (bRespectDistanceOverWalkableSurfaces)
136   Объявляет — FFloorCheckResult FloorUnderActor;
138   Объявляет — FFloorCheckSettings FloorCheckSettings;
139   Записывает в FloorCheckSettings.FloorSweepDistance значение CommonLegacySettings->FloorSweepDistance
140   Записывает в FloorCheckSettings.MaxWalkSlopeCosine значение CommonLegacySettings->MaxWalkSlopeCosine
141   Записывает в FloorCheckSettings.bUseFlatBaseForFloorChecks значение CommonLegacySettings->bUseFlatBaseForFloorChecks
142   Записывает в FloorCheckSettings.PerchRadiusThreshold значение CommonLegacySettings->PerchRadiusThreshold
144   Вызывает UFloorQueryUtils::FindFloor(Params.MovingComps, FloorCheckSettings, UpdatedComponent->GetComponentLocation(), OUT FloorUnderActor)
146   Если (FloorUnderActor.IsWalkableFloor())
148     Вызывает UGroundMovementUtils::TryMoveToKeepMinHeightAboveFloor(MoverComp, FloorUnderActor, CommonLegacySettings->MaxWalkSlopeCosine, MoveRecord)
152 Вызывает CaptureFinalState(UpdatedComponent, MoveRecord, *StartingSyncState, ProposedMove.AngularVelocityDegrees, OutputSyncState, DeltaSeconds)
```

<a id="sym-271204"></a>

## UFlyingMode::CaptureFinalState

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/FlyingMode.cpp, строка 156 · function

```
void UFlyingMode::CaptureFinalState(USceneComponent * UpdatedComponent,FMovementRecord & Record,const FMoverDefaultSyncState & StartSyncState,const FVector & AngularVelocityDegrees,FMoverDefaultSyncState & OutputSyncState,const float DeltaSeconds) const
```

AST · строки 156–170

```
158 Объявляет — const FVector FinalLocation = UpdatedComponent->GetComponentLocation();
159 Объявляет — const FVector FinalVelocity = Record.GetRelevantVelocity();
163 Вызывает OutputSyncState.SetTransforms_WorldSpace(FinalLocation, UpdatedComponent->GetComponentRotation(), FinalVelocity, AngularVelocityDegrees, nullptr)
169 Записывает в UpdatedComponent->ComponentVelocity значение FinalVelocity
```

<a id="sym-271205"></a>

## UFlyingMode::OnRegistered

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/FlyingMode.cpp, строка 172 · function

```
void UFlyingMode::OnRegistered(const FName ModeName,const FMoverSimContext & SimContext)
```

AST · строки 172–178

```
174 Вызывает Super::OnRegistered(ModeName, SimContext)
176 Записывает в CommonLegacySettings значение GetMoverComponent()->FindSharedSettings<UCommonLegacyMovementSettings>()
177 Вызывает ensureMsgf(CommonLegacySettings, TEXT("Failed to find instance of CommonLegacyMovementSettings on %s. Movement may not function properly."), *GetPathNameSafe(this))
```

<a id="sym-271206"></a>

## UFlyingMode::OnUnregistered

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/FlyingMode.cpp, строка 181 · function

```
void UFlyingMode::OnUnregistered(const FMoverSimContext & SimContext)
```

AST · строки 181–186

```
183 Записывает в CommonLegacySettings значение nullptr
185 Вызывает Super::OnUnregistered(SimContext)
```

<a id="sym-271207"></a>

## NavWalkingUtils::CheckClientSideNavigationSettings

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/NavWalkingMode.cpp, строка 22 · function

```
void NavWalkingUtils::CheckClientSideNavigationSettings(const UMoverComponent * MoverComponent)
```

AST · строки 22–31

```
24 Если (MoverComponent && MoverComponent->GetNetMode() == NM_Client)
26   Объявляет — bool bClientSideNavigationAllowed = false;
27   Вызывает GConfig->GetBool(TEXT("/Script/NavigationSystem"), TEXT("bAllowClientSideNavigation"), bClientSideNavigationAllowed, GEngineIni)
29   Вызывает ensureMsgf(bClientSideNavigationAllowed, TEXT("NavWalking Mode on %s expected a valid navigation system on clients but bAllowClientSideNavigation wasn't enabled. Enable bAllowClientSideNavigation if NavWalking needs to run on Clients."), *GetNameSafe(MoverComponent->GetOwner()))
```

<a id="sym-271208"></a>

## UNavWalkingMode::UNavWalkingMode

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/NavWalkingMode.cpp, строка 33 · function

```
UNavWalkingMode::UNavWalkingMode()
```

AST · строки 33–49

```
34 Инициализирует — : bSweepWhileNavWalking(true) , bProjectNavMeshWalking(false) , NavMeshProjectionHeightScaleUp(0.67f) , NavMeshProjectionHeightScaleDown(1.0f) , NavMeshProjectionInterval(0.1f) , NavMeshProjectionInterpSpeed(12.f) , NavMeshProjectionTimer(0) , NavMoverComponent(nullptr) , NavDataInterface(nullptr) , bProjectNavMeshOnBothWorldChannels(true)
45 Вызывает SharedSettingsClasses.Add(UCommonLegacyMovementSettings::StaticClass())
47 Вызывает GameplayTags.AddTag(Mover_IsOnGround)
48 Вызывает GameplayTags.AddTag(Mover_IsNavWalking)
```

<a id="sym-271209"></a>

## UNavWalkingMode::GenerateMove_Implementation

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/NavWalkingMode.cpp, строка 51 · function

```
void UNavWalkingMode::GenerateMove_Implementation(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

AST · строки 51–131

```
53 Объявляет — const UMoverComponent* MoverComp = GetMoverComponent();
54 Объявляет — const FCharacterDefaultInputs* CharacterInputs = StartState.InputCmd.InputCollection.FindDataByType<FCharacterDefaultInputs>();
55 Объявляет — const FMoverDefaultSyncState* StartingSyncState = StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
56 Вызывает check(StartingSyncState)
58 Объявляет — const float DeltaSeconds = TimeStep.StepMs * 0.001f;
59 Объявляет — FFloorCheckResult LastFloorResult;
60 Объявляет — FVector MovementNormal;
61 Объявляет — FVector UpDirection = MoverComp->GetUpDirection();
63 Объявляет — UMoverBlackboard* SimBlackboard = MoverComp->GetSimBlackboard_Mutable();
66 Если (SimBlackboard && SimBlackboard->TryGet(CommonBlackboard::LastFloorResult, LastFloorResult) && LastFloorResult.IsWalkableFloor())
68   Записывает в MovementNormal значение LastFloorResult.HitResult.ImpactNormal
70 Иначе
72   Записывает в MovementNormal значение MoverComp->GetUpDirection()
75 Объявляет — FRotator IntendedOrientation_WorldSpace;
77 Если (!CharacterInputs || CharacterInputs->OrientationIntent.IsNearlyZero())
79   Записывает в IntendedOrientation_WorldSpace значение StartingSyncState->GetOrientation_WorldSpace()
81 Иначе
83   Записывает в IntendedOrientation_WorldSpace значение CharacterInputs->GetOrientationIntentDir_WorldSpace().ToOrientationRotator()
86 Записывает в IntendedOrientation_WorldSpace значение UMovementUtils::ApplyGravityToOrientationIntent(IntendedOrientation_WorldSpace, MoverComp->GetWorldToGravityTransform(), CommonLegacySettings->bShouldRemainVertical)
88 Объявляет — FGroundMoveParams Params;
90 Если (CharacterInputs)
92   Записывает в Params.MoveInputType значение CharacterInputs->GetMoveInputType()
93   Записывает в Params.MoveInput значение CharacterInputs->GetMoveInput_WorldSpace()
95 Иначе
97   Записывает в Params.MoveInputType значение EMoveInputType::None
98   Записывает в Params.MoveInput значение FVector::ZeroVector
101 Записывает в Params.OrientationIntent значение IntendedOrientation_WorldSpace
102 Записывает в Params.PriorVelocity значение FVector::VectorPlaneProject(StartingSyncState->GetVelocity_WorldSpace(), MovementNormal)
103 Записывает в Params.PriorOrientation значение StartingSyncState->GetOrientation_WorldSpace()
104 Записывает в Params.GroundNormal значение MovementNormal
105 Записывает в Params.TurningRate значение CommonLegacySettings->TurningRate
106 Записывает в Params.TurningBoost значение CommonLegacySettings->TurningBoost
107 Записывает в Params.MaxSpeed значение CommonLegacySettings->MaxSpeed
108 Записывает в Params.Acceleration значение CommonLegacySettings->Acceleration
109 Записывает в Params.Deceleration значение CommonLegacySettings->Deceleration
110 Записывает в Params.DeltaSeconds значение DeltaSeconds
111 Записывает в Params.WorldToGravityQuat значение MoverComp->GetWorldToGravityTransform()
112 Записывает в Params.UpDirection значение UpDirection
113 Записывает в Params.bUseAccelerationForVelocityMove значение CommonLegacySettings->bUseAccelerationForVelocityMove
115 Если (Params.MoveInput.SizeSquared() > 0.f && !UMovementUtils::IsExceedingMaxSpeed(Params.PriorVelocity, CommonLegacySettings->MaxSpeed))
117   Записывает в Params.Friction значение CommonLegacySettings->GroundFriction
119 Иначе
121   Записывает в Params.Friction значение CommonLegacySettings->bUseSeparateBrakingFriction ? CommonLegacySettings->BrakingFriction : CommonLegacySettings->GroundFriction
122   Обновляет Params.Friction операцией *= с CommonLegacySettings->BrakingFrictionFactor
125 Записывает в OutProposedMove значение UGroundMovementUtils::ComputeControlledGroundMove(Params)
127 Если (TurnGenerator)
129   Записывает в OutProposedMove.AngularVelocityDegrees значение ITurnGeneratorInterface::Execute_GetTurn(TurnGenerator, IntendedOrientation_WorldSpace, StartState, *StartingSyncState, TimeStep, OutProposedMove, SimBlackboard)
```

<a id="sym-271210"></a>

## UNavWalkingMode::SimulationTick_Implementation

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/NavWalkingMode.cpp, строка 133 · function

```
void UNavWalkingMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

AST с фрагментами · строки 133–353

```
135 Объявляет — const UMoverComponent* MoverComp = Cast<UMoverComponent>(GetMoverComponent());
136 Если (!ensureMsgf(MoverComp, TEXT("Nav Walking Mode couldn't find a valid MoverComponent!")))
138   Завершает вызов без значения
141 Объявляет — const FMoverTickStartData& StartState = Params.StartState;
142 Объявляет — USceneComponent* UpdatedComponent = Params.MovingComps.UpdatedComponent.Get();
143 Объявляет — UPrimitiveComponent* UpdatedPrimitive = Params.MovingComps.UpdatedPrimitive.Get();
144 Объявляет — const FProposedMove& ProposedMove = Params.ProposedMove;
145 Объявляет — const FVector UpDirection = MoverComp->GetUpDirection();
147 Если (!UpdatedComponent || !UpdatedPrimitive)
149   Завершает вызов без значения
152 Объявляет — const FCharacterDefaultInputs* CharacterInputs = StartState.InputCmd.InputCollection.FindDataByType<FCharacterDefaultInputs>();
153 Объявляет — const FMoverDefaultSyncState* StartingSyncState = StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
154 Вызывает check(StartingSyncState)
156 Объявляет — FMoverDefaultSyncState& OutputSyncState = OutputState.SyncState.SyncStateCollection.FindOrAddMutableDataByType<FMoverDefaultSyncState>();
158 Объявляет — const float DeltaSeconds = Params.TimeStep.StepMs * 0.001f;
159 Объявляет — const FVector OrigMoveDelta = ProposedMove.LinearVelocity * DeltaSeconds;
161 Объявляет — TObjectPtr<AActor> OwnerActor = UpdatedComponent->GetOwner();
162 Вызывает check(OwnerActor)
164 Объявляет — FMovementRecord MoveRecord;
165 Вызывает MoveRecord.SetDeltaSeconds(DeltaSeconds)
167 Записывает в OutputSyncState.MoveDirectionIntent значение (ProposedMove.bHasDirIntent ? ProposedMove.DirectionIntent : FVector::ZeroVector)
169 Объявляет — const FRotator StartingOrient = StartingSyncState->GetOrientation_WorldSpace();
170 Объявляет — const FRotator TargetOrient = UMovementUtils::ApplyAngularVelocityToRotator(StartingOrient, ProposedMove.AngularVelocityDegrees, DeltaSeconds);
171 Объявляет — const bool bIsOrientationChanging = !StartingOrient.Equals(TargetOrient);
173 Объявляет — FQuat TargetOrientQuat = TargetOrient.Quaternion();
174 Если (CommonLegacySettings->bShouldRemainVertical)
176   Записывает в TargetOrientQuat значение FRotationMatrix::MakeFromZX(UpDirection, TargetOrientQuat.GetForwardVector()).ToQuat()
179 Объявляет — FVector StartingLocation = NavMoverComponent->GetFeetLocation();
180 Объявляет — FVector AdjustedDest = StartingLocation + OrigMoveDelta;
182 Объявляет — const bool bDeltaMoveNearlyZero = OrigMoveDelta.IsNearlyZero();
183 Объявляет — FNavLocation DestNavLocation;
185 Объявляет — float SimpleRadius = 0;
186 Объявляет — float SimpleHalfHeight = 0;
187 Вызывает NavMoverComponent->GetSimpleCollisionCylinder(SimpleRadius, SimpleHalfHeight)
189 Если (!NavDataInterface.IsValid())
191   Записывает в NavDataInterface значение GetNavData()
194 Объявляет — bool bSameNavLocation = false;
195 Если (CachedNavLocation.NodeRef != INVALID_NAVNODEREF)
197   Если (bProjectNavMeshWalking)
199     Объявляет — const float DistSq = UMovementUtils::ProjectToGravityFloor(StartingLocation - CachedNavLocation.Location, UpDirection).SizeSquared();
200     Объявляет — const float DistDot = FMath::Abs((StartingLocation - CachedNavLocation.Location).Dot(UpDirection));
202     Объявляет — const float TotalCapsuleHeight = SimpleHalfHeight * 2.0f;
203     Объявляет — const float ProjectionScale = (StartingLocation.Dot(UpDirection) > CachedNavLocation.Location.Dot(UpDirection)) ? NavMeshProjectionHeightScaleUp : NavMeshProjectionHeightScaleDown;
204     Объявляет — const float DistThr = TotalCapsuleHeight * FMath::Max(0.f, ProjectionScale);
206     Записывает в bSameNavLocation значение (DistSq <= UE_KINDA_SMALL_NUMBER) && (DistDot < DistThr)
208   Иначе
210     Записывает в bSameNavLocation значение CachedNavLocation.Location.Equals(StartingLocation)
213   Если (bDeltaMoveNearlyZero && bSameNavLocation)
215     Если (NavDataInterface.IsValid())
217       Если (!NavDataInterface->IsNodeRefValid(CachedNavLocation.NodeRef))
219         Записывает в CachedNavLocation.NodeRef значение INVALID_NAVNODEREF
220         Записывает в bSameNavLocation значение false
226 Если (bDeltaMoveNearlyZero && bSameNavLocation)
228   Записывает в DestNavLocation значение CachedNavLocation
229   Вызывает UE_LOGF(LogMover, VeryVerbose, "%ls using cached navmesh location! (bProjectNavMeshWalking = %d)", *GetNameSafe(GetMoverComponent()->GetOwner()), bProjectNavMeshWalking)
231 Иначе
236   Если (bSameNavLocation && bProjectNavMeshWalking)
238     Вызывает UMovementUtils::SetGravityVerticalComponent(AdjustedDest, CachedNavLocation.Location.Dot(UpDirection), UpDirection)
242   Объявляет — bool bFoundPointOnNavMesh = false;
244   Если (NavDataInterface.IsValid())
246     Объявляет — const IPathFollowingAgentInterface* PathFollowingAgent = NavMoverComponent->GetPathFollowingAgent();
247     Объявляет — const bool bIsOnNavLink = PathFollowingAgent && PathFollowingAgent->IsFollowingNavLink();
249     Если (bSlideAlongNavMeshEdge && !bIsOnNavLink)
251       Объявляет — FNavLocation StartingNavFloorLocation;
252       Объявляет — bool bHasValidCachedNavLocation = NavDataInterface->IsNodeRefValid(CachedNavLocation.NodeRef);
255       Если (!bHasValidCachedNavLocation)
257         Записывает в bHasValidCachedNavLocation значение FindNavFloor(StartingLocation, OUT StartingNavFloorLocation, NavDataInterface.Get())
259       Иначе
261         Записывает в StartingNavFloorLocation значение CachedNavLocation
264       Если (bHasValidCachedNavLocation)
266         Записывает в bFoundPointOnNavMesh значение NavDataInterface->FindMoveAlongSurface(StartingNavFloorLocation, AdjustedDest, OUT DestNavLocation)
268         Если (bFoundPointOnNavMesh)
270           Записывает в AdjustedDest значение UMovementUtils::ProjectToGravityFloor(DestNavLocation.Location, UpDirection) + UMovementUtils::GetGravityVerticalComponent(AdjustedDest, UpDirection)
274     Иначе
276       Записывает в bFoundPointOnNavMesh значение FindNavFloor(AdjustedDest, DestNavLocation, NavDataInterface.Get())
281   Если (!bFoundPointOnNavMesh)
283     Объявляет — FHitResult MoveHitResult;
285     Выбор ветви — switch (BehaviorOffNavMesh)
287       Ветка default
288       Ветка EOffNavMeshBehavior::SwitchToWalking
289         Вызывает UE_LOGF(LogMover, Verbose, "%ls could not find valid navigation data at location %ls. Switching to walking mode.", *GetNameSafe(MoverComp->GetOwner()), *AdjustedDest.ToCompactString())
290         Записывает в OutputState.MovementEndState.NextModeName значение DefaultModeNames::Walking
291         Записывает в OutputState.MovementEndState.RemainingMs значение Params.TimeStep.StepMs
292         Вызывает MoveRecord.SetDeltaSeconds(0.0f)
293         Выходит из ближайшего цикла или switch — break;
295       Ветка EOffNavMeshBehavior::MoveWithoutNavMesh
297         Вызывает UMovementUtils::TrySafeMoveUpdatedComponent(Params.MovingComps, OrigMoveDelta, TargetOrientQuat, /*bSweep?*/ false, MoveHitResult, ETeleportType::None, MoveRecord)
298         Выходит из ближайшего цикла или switch — break;
300       Ветка EOffNavMeshBehavior::DoNotMove
301         Вызывает UE_LOGF(LogMover, Verbose, "%ls could not find valid navigation data at location %ls. Cannot move.", *GetNameSafe(MoverComp->GetOwner()), *AdjustedDest.ToCompactString())
303         Выходит из ближайшего цикла или switch — break;
305       Ветка EOffNavMeshBehavior::RotateOnly
306         Вызывает UMovementUtils::TrySafeMoveUpdatedComponent(Params.MovingComps, FVector::ZeroVector, TargetOrientQuat, /*bSweep?*/ false, MoveHitResult, ETeleportType::None, MoveRecord)
307         Выходит из ближайшего цикла или switch — break;
310     Вызывает CaptureFinalState(UpdatedComponent, MoveRecord, ProposedMove.AngularVelocityDegrees, OutputSyncState)
311     Завершает вызов без значения
314   Записывает в CachedNavLocation значение DestNavLocation
317 Если (DestNavLocation.NodeRef != INVALID_NAVNODEREF)
319   Объявляет — FVector NewLocation = UMovementUtils::ProjectToGravityFloor(AdjustedDest, UpDirection) + UMovementUtils::GetGravityVerticalComponent(DestNavLocation.Location, UpDirection);
320   Если (bProjectNavMeshWalking)
322     Объявляет — const float TotalCapsuleHeight = SimpleHalfHeight * 2.0f;
323     Объявляет — const float UpOffset = TotalCapsuleHeight * FMath::Max(0.f, NavMeshProjectionHeightScaleUp);
324     Объявляет — const float DownOffset = TotalCapsuleHeight * FMath::Max(0.f, NavMeshProjectionHeightScaleDown);
325     Записывает в NewLocation значение ProjectLocationFromNavMesh(DeltaSeconds, StartingLocation, NewLocation, UpOffset, DownOffset)
327   Иначе
329     Если (UMoverBlackboard* SimBlackboard = MoverComp->GetSimBlackboard_Mutable())
331       Объявляет — const FFloorCheckResult EmptyFloorCheckResult;
332       Вызывает SimBlackboard->Set(CommonBlackboard::LastFloorResult, EmptyFloorCheckResult)
336   Объявляет — FVector AdjustedDelta = NewLocation - StartingLocation;
338   Если (!AdjustedDelta.IsNearlyZero() || bIsOrientationChanging)
340     Объявляет — FHitResult MoveHitResult;
341     Вызывает UMovementUtils::TrySafeMoveUpdatedComponent(Params.MovingComps, AdjustedDelta, TargetOrientQuat, bSweepWhileNavWalking, MoveHitResult, ETeleportType::None, MoveRecord)
344 Иначе
347   Записывает в OutputState.MovementEndState.NextModeName значение CommonLegacySettings->AirMovementModeName
348   Записывает в OutputState.MovementEndState.RemainingMs значение Params.TimeStep.StepMs
349   Вызывает MoveRecord.SetDeltaSeconds(0.0f)
352 Вызывает CaptureFinalState(UpdatedComponent, MoveRecord, ProposedMove.AngularVelocityDegrees, OutputSyncState)
```

<a id="sym-271211"></a>

## UNavWalkingMode::FindNavFloor

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/NavWalkingMode.cpp, строка 355 · function

```
bool UNavWalkingMode::FindNavFloor(const FVector & TestLocation,FNavLocation & OutNavFloorLocation,const INavigationDataInterface * NavData) const
```

AST · строки 355–367

```
357 Если (NavData == nullptr || NavMoverComponent == nullptr)
359   Возвращает false
362 Объявляет — const FNavAgentProperties& AgentProps = NavMoverComponent->GetNavAgentPropertiesRef();
363 Объявляет — const float SearchRadius = AgentProps.AgentRadius * 2.0f;
364 Объявляет — const float SearchHeight = AgentProps.AgentHeight * AgentProps.NavWalkingSearchHeightScale;
366 Возвращает NavData->ProjectPoint(TestLocation, OutNavFloorLocation, FVector(SearchRadius, SearchRadius, SearchHeight))
```

<a id="sym-271212"></a>

## UNavWalkingMode::GetTurnGenerator

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/NavWalkingMode.cpp, строка 369 · function

```
UObject * UNavWalkingMode::GetTurnGenerator()
```

AST · строки 369–372

```
371 Возвращает TurnGenerator
```

<a id="sym-271213"></a>

## UNavWalkingMode::SetTurnGeneratorClass

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/NavWalkingMode.cpp, строка 374 · function

```
void UNavWalkingMode::SetTurnGeneratorClass(TSubclassOf<UObject> TurnGeneratorClass)
```

AST · строки 374–384

```
376 Если (TurnGeneratorClass)
378   Записывает в TurnGenerator значение NewObject<UObject>(this, TurnGeneratorClass)
380 Иначе
382   Записывает в TurnGenerator значение nullptr
```

<a id="sym-271214"></a>

## UNavWalkingMode::SetCollisionForNavWalking

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/NavWalkingMode.cpp, строка 386 · function

```
void UNavWalkingMode::SetCollisionForNavWalking(bool bEnable)
```

AST · строки 386–428

```
388 Если (const UMoverComponent* MoverComponent = GetMoverComponent())
390   Если (UPrimitiveComponent* UpdatedCompAsPrimitive = Cast<UPrimitiveComponent>(MoverComponent->GetUpdatedComponent()))
392     Если (bEnable)
394       Записывает в CollideVsWorldStatic значение UpdatedCompAsPrimitive->GetCollisionResponseToChannel(ECC_WorldStatic)
395       Записывает в CollideVsWorldDynamic значение UpdatedCompAsPrimitive->GetCollisionResponseToChannel(ECC_WorldDynamic)
398       Вызывает UpdatedCompAsPrimitive->SetCollisionResponseToChannel(ECC_WorldStatic, ECR_Ignore)
399       Вызывает UpdatedCompAsPrimitive->SetCollisionResponseToChannel(ECC_WorldDynamic, ECR_Ignore)
401       Если (UNavWalkingMode* NavWalkingMode = Cast<UNavWalkingMode>(MoverComponent->FindMovementMode(UNavWalkingMode::StaticClass())))
403         Если (UMoverBlackboard* SimBlackboard = MoverComponent->GetSimBlackboard_Mutable())
405           Объявляет — const FFloorCheckResult EmptyFloorCheckResult;
406           Вызывает SimBlackboard->Set(CommonBlackboard::LastFloorResult, EmptyFloorCheckResult)
411         Записывает в NavWalkingMode->NavMeshProjectionTimer значение (NavWalkingMode->NavMeshProjectionInterval > 0.f) ? FMath::FRandRange(-NavWalkingMode->NavMeshProjectionInterval, 0.f) : 0.f
414     Иначе
417       Если (const UShapeComponent* OriginalShapeComp = UMovementUtils::GetOriginalComponentType<UShapeComponent>(MoverComponent->GetOwner()))
419         Записывает в CollideVsWorldStatic значение OriginalShapeComp->GetCollisionResponseToChannel(ECC_WorldStatic)
420         Записывает в CollideVsWorldDynamic значение OriginalShapeComp->GetCollisionResponseToChannel(ECC_WorldDynamic)
423       Вызывает UpdatedCompAsPrimitive->SetCollisionResponseToChannel(ECC_WorldStatic, CollideVsWorldStatic)
424       Вызывает UpdatedCompAsPrimitive->SetCollisionResponseToChannel(ECC_WorldDynamic, CollideVsWorldDynamic)
```

<a id="sym-271215"></a>

## UNavWalkingMode::Activate

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/NavWalkingMode.cpp, строка 430 · function

```
void UNavWalkingMode::Activate(const FMoverEventContext & Context,FName PrevModeName,const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,FMoverSyncState * OutSyncState,FMoverAuxStateContext * OutAuxState)
```

AST · строки 430–436

```
432 Вызывает Super::Activate(Context, PrevModeName, SimContext, StartState, OutSyncState, OutAuxState)
433 Вызывает SetCollisionForNavWalking(true)
435 Записывает в NavDataInterface значение GetNavData()
```

<a id="sym-271216"></a>

## UNavWalkingMode::Deactivate

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/NavWalkingMode.cpp, строка 438 · function

```
void UNavWalkingMode::Deactivate(const FMoverEventContext & Context,FName NextModeName,const FMoverSimContext & SimContext)
```

AST · строки 438–442

```
440 Вызывает SetCollisionForNavWalking(false)
441 Вызывает Super::Deactivate(Context, NextModeName, SimContext)
```

<a id="sym-271217"></a>

## UNavWalkingMode::GetNavData

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/NavWalkingMode.cpp, строка 444 · function

```
const INavigationDataInterface * UNavWalkingMode::GetNavData() const
```

AST · строки 444–465

```
446 Объявляет — ANavigationData* NavData = nullptr;
448 Если (const UWorld* World = GetWorld())
450   Если (const UNavigationSystemV1* NavSys = Cast<UNavigationSystemV1>(World->GetNavigationSystem()))
452     Если (NavMoverComponent)
454       Объявляет — const FNavAgentProperties& AgentProps = NavMoverComponent->GetNavAgentPropertiesRef();
455       Записывает в NavData значение NavSys->GetNavDataForProps(AgentProps, NavMoverComponent->GetNavLocation())
458   Иначе
460     Вызывает NavWalkingUtils::CheckClientSideNavigationSettings(GetMoverComponent())
464 Возвращает NavData
```

<a id="sym-271218"></a>

## UNavWalkingMode::FindBestNavMeshLocation

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/NavWalkingMode.cpp, строка 467 · function

```
void UNavWalkingMode::FindBestNavMeshLocation(const FVector & TraceStart,const FVector & TraceEnd,const FVector & CurrentFeetLocation,const FVector & TargetNavLocation,FHitResult & OutHitResult) const
```

AST с фрагментами · строки 467–524

```
472 Объявляет — FCollisionQueryParams Params(SCENE_QUERY_STAT(ProjectLocation), false);
475 Объявляет — FCollisionResponseParams ResponseParams(ECR_Ignore);
476 Вызывает ResponseParams.CollisionResponse.SetResponse(ECC_WorldStatic, ECR_Overlap)
477 Вызывает ResponseParams.CollisionResponse.SetResponse(ECC_WorldDynamic, bProjectNavMeshOnBothWorldChannels ? ECR_Overlap : ECR_Ignore)
479 Объявляет — TArray<FHitResult> MultiTraceHits;
480 Вызывает GetWorld()->LineTraceMultiByChannel(MultiTraceHits, TraceStart, TraceEnd, ECC_WorldStatic, Params, ResponseParams)
482 Операция — struct FRemoveNotBlockingResponseNavMeshTrace { FRemoveNotBlockingResponseNavMeshTrace(bool bInCheckOnlyWorldStatic) : bCheckOnlyWorldStatic(bInCheckOnlyWorldStatic) {} FORCEINLINE bool operator()(const FHitResult& TestHit) const { UPrimitiveComponent* PrimComp = TestHit.GetComponent(); const bool bBlockOnWorldStatic = PrimComp && (PrimComp->GetCollisionResponseToChannel(ECC_WorldStatic) == ECR_Block); const bool bBlockOnWorldDynamic = PrimComp && (PrimComp->GetCollisionResponseToChannel(ECC_WorldDynamic) == ECR_Block); return !bBlockOnWorldStatic && (!bBlockOnWorldDynamic || bCheckOnlyWorldStatic); } bool bCheckOnlyWorldStatic; }
498 Вызывает MultiTraceHits.RemoveAllSwap(FRemoveNotBlockingResponseNavMeshTrace(!bProjectNavMeshOnBothWorldChannels), EAllowShrinking::No)
499 Если (MultiTraceHits.Num() > 0)
501   Если (ProjectNavMeshToGeometryBehavior == EProjectNavMeshToGeometryBehavior::UseTopGeometry)
503     Объявляет — FVector UpDirection = (TraceStart - TraceEnd).GetSafeNormal();
504     Вызывает MultiTraceHits.Sort([UpDirection](const FHitResult& A, const FHitResult& B) { return A.ImpactPoint.Dot(UpDirection) > B.ImpactPoint.Dot(UpDirection); })
509   Иначе
509     Если (ProjectNavMeshToGeometryBehavior == EProjectNavMeshToGeometryBehavior::UseClosestGeometry)
512       Вызывает MultiTraceHits.Sort([TargetNavLocation](const FHitResult& A, const FHitResult& B) { const float ADistSqr = (TargetNavLocation - A.ImpactPoint).SizeSquared(); const float BDistSqr = (TargetNavLocation - B.ImpactPoint).SizeSquared(); return (ADistSqr < BDistSqr); })
521   Записывает в OutHitResult значение MultiTraceHits[0]
522   Записывает в OutHitResult.bBlockingHit значение true
```

<a id="sym-271219"></a>

## UNavWalkingMode::FindBestNavMeshLocation::FRemoveNotBlockingResponseNavMeshTrace::FRemoveNotBlockingResponseNavMeshTrace

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/NavWalkingMode.cpp, строка 484 · function

```
UNavWalkingMode::FindBestNavMeshLocation::FRemoveNotBlockingResponseNavMeshTrace::FRemoveNotBlockingResponseNavMeshTrace(bool bInCheckOnlyWorldStatic)
```

AST · строки 484–484

```
484 Инициализирует — : bCheckOnlyWorldStatic(bInCheckOnlyWorldStatic)
484 Пустое тело функции.
```

<a id="sym-271220"></a>

## UNavWalkingMode::FindBestNavMeshLocation::FRemoveNotBlockingResponseNavMeshTrace::operator ()

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/NavWalkingMode.cpp, строка 486 · function

```
bool UNavWalkingMode::FindBestNavMeshLocation::FRemoveNotBlockingResponseNavMeshTrace::operator ()(const FHitResult & TestHit) const
```

AST · строки 486–493

```
488 Объявляет — UPrimitiveComponent* PrimComp = TestHit.GetComponent();
489 Объявляет — const bool bBlockOnWorldStatic = PrimComp && (PrimComp->GetCollisionResponseToChannel(ECC_WorldStatic) == ECR_Block);
490 Объявляет — const bool bBlockOnWorldDynamic = PrimComp && (PrimComp->GetCollisionResponseToChannel(ECC_WorldDynamic) == ECR_Block);
492 Возвращает !bBlockOnWorldStatic && (!bBlockOnWorldDynamic || bCheckOnlyWorldStatic)
```

<a id="sym-271221"></a>

## UNavWalkingMode::FindBestNavMeshLocation::__anon6b1140a70102

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/NavWalkingMode.cpp, строка 505 · function

```
UNavWalkingMode::FindBestNavMeshLocation::__anon6b1140a70102(const FHitResult& A, const FHitResult& B)
```

Лямбда AST · строки 505–507

```
504 Захват лямбды — [UpDirection]
506 Возвращает A.ImpactPoint.Dot(UpDirection) > B.ImpactPoint.Dot(UpDirection)
```

<a id="sym-271222"></a>

## UNavWalkingMode::FindBestNavMeshLocation::__anon6b1140a70202

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/NavWalkingMode.cpp, строка 513 · function

```
UNavWalkingMode::FindBestNavMeshLocation::__anon6b1140a70202(const FHitResult& A, const FHitResult& B)
```

Лямбда AST · строки 513–518

```
512 Захват лямбды — [TargetNavLocation]
514 Объявляет — const float ADistSqr = (TargetNavLocation - A.ImpactPoint).SizeSquared();
515 Объявляет — const float BDistSqr = (TargetNavLocation - B.ImpactPoint).SizeSquared();
517 Возвращает (ADistSqr < BDistSqr)
```

<a id="sym-271223"></a>

## UNavWalkingMode::ProjectLocationFromNavMesh

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/NavWalkingMode.cpp, строка 526 · function

```
FVector UNavWalkingMode::ProjectLocationFromNavMesh(float DeltaSeconds,const FVector & CurrentFeetLocation,const FVector & TargetNavLocation,float UpOffset,float DownOffset)
```

AST · строки 526–631

```
528 Объявляет — FVector NewLocation = TargetNavLocation;
530 Объявляет — const float VerticalOffset = -(DownOffset + UpOffset);
531 Если (VerticalOffset > -UE_SMALL_NUMBER)
533   Возвращает NewLocation
536 Объявляет — const UMoverComponent* MoverComp = GetMoverComponent();
537 Объявляет — const FVector UpDirection = MoverComp->GetUpDirection();
539 Объявляет — const FVector TraceStart = TargetNavLocation + UpOffset * UpDirection;
540 Объявляет — const FVector TraceEnd = TargetNavLocation + DownOffset * -UpDirection;
542 Объявляет — FFloorCheckResult CachedFloorCheckResult;
543 Объявляет — UMoverBlackboard* SimBlackboard = MoverComp->GetSimBlackboard_Mutable();
544 Объявляет — bool bHasValidFloorResult = SimBlackboard->TryGet(CommonBlackboard::LastFloorResult, CachedFloorCheckResult);
545 Объявляет — FHitResult CachedProjectedNavMeshHitResult = CachedFloorCheckResult.HitResult;
548 Объявляет — const bool bCachedLocationStillValid = (CachedProjectedNavMeshHitResult.bBlockingHit && CachedProjectedNavMeshHitResult.TraceStart == TraceStart && CachedProjectedNavMeshHitResult.TraceEnd == TraceEnd);
553 Обновляет NavMeshProjectionTimer операцией -= с DeltaSeconds
554 Если (NavMeshProjectionTimer <= 0.0f || !bHasValidFloorResult)
556   Если (!bCachedLocationStillValid)
558     Вызывает UE_LOGF(LogMover, VeryVerbose, "ProjectLocationFromNavMesh(): %ls interval: %.3f [SKIP TRACE]", *GetNameSafe(GetMoverComponent()->GetOwner()), NavMeshProjectionInterval)
560     Объявляет — FHitResult HitResult;
561     Вызывает FindBestNavMeshLocation(TraceStart, TraceEnd, CurrentFeetLocation, TargetNavLocation, HitResult)
564     Если (HitResult.bStartPenetrating || !HitResult.bBlockingHit)
566       Вызывает CachedProjectedNavMeshHitResult.Reset()
567       Объявляет — const FFloorCheckResult EmptyFloorCheckResult;
568       Вызывает SimBlackboard->Set(CommonBlackboard::LastFloorResult, EmptyFloorCheckResult)
570     Иначе
572       Записывает в CachedProjectedNavMeshHitResult значение HitResult
574       Объявляет — FFloorCheckResult FloorCheckResult;
575       Записывает в FloorCheckResult.bBlockingHit значение HitResult.bBlockingHit
576       Записывает в FloorCheckResult.bLineTrace значение true
577       Записывает в FloorCheckResult.bWalkableFloor значение true
578       Записывает в FloorCheckResult.LineDist значение FMath::Abs((CurrentFeetLocation - CachedProjectedNavMeshHitResult.ImpactPoint).Dot(UpDirection))
579       Записывает в FloorCheckResult.FloorDist значение FloorCheckResult.LineDist
580       Записывает в FloorCheckResult.HitResult значение HitResult
581       Вызывает SimBlackboard->Set(CommonBlackboard::LastFloorResult, FloorCheckResult)
584   Иначе
586     Вызывает UE_LOGF(LogMover, VeryVerbose, "ProjectLocationFromNavMesh(): %ls interval: %.3f [SKIP TRACE]", *GetNameSafe(GetMoverComponent()->GetOwner()), NavMeshProjectionInterval)
591   Объявляет — float ModTime = 0.f;
592   Если (NavMeshProjectionInterval > UE_SMALL_NUMBER)
594     Записывает в ModTime значение FMath::Fmod(-NavMeshProjectionTimer, NavMeshProjectionInterval)
597   Записывает в NavMeshProjectionTimer значение NavMeshProjectionInterval - ModTime
601 Если (CachedProjectedNavMeshHitResult.bBlockingHit)
603   Если (bCachedLocationStillValid && FMath::IsNearlyEqual(CurrentFeetLocation.Dot(UpDirection), CachedProjectedNavMeshHitResult.ImpactPoint.Dot(UpDirection), (FVector::FReal)0.01f))
606     Вызывает UMovementUtils::SetGravityVerticalComponent(NewLocation, CurrentFeetLocation.Dot(UpDirection), UpDirection)
608   Иначе
610     Объявляет — const FVector ProjectedPoint = FMath::LinePlaneIntersection(TraceStart, TraceEnd, CachedProjectedNavMeshHitResult.ImpactPoint, CachedProjectedNavMeshHitResult.Normal);
611     Объявляет — FVector::FReal ProjectedVertical = ProjectedPoint.Dot(UpDirection);
614     Объявляет — const FVector::FReal VertTraceStart = TraceStart.Dot(UpDirection);
615     Объявляет — const FVector::FReal VertTraceEnd = TraceEnd.Dot(UpDirection);
616     Объявляет — const FVector::FReal TraceMin = FMath::Min(VertTraceStart, VertTraceEnd);
617     Объявляет — const FVector::FReal TraceMax = FMath::Max(VertTraceStart, VertTraceEnd);
618     Записывает в ProjectedVertical значение FMath::Clamp(ProjectedVertical, TraceMin, TraceMax)
621     Объявляет — const FVector::FReal InterpSpeed = FMath::Max<FVector::FReal>(0.f, NavMeshProjectionInterpSpeed);
622     Записывает в ProjectedVertical значение FMath::FInterpTo(CurrentFeetLocation.Dot(UpDirection), ProjectedVertical, (FVector::FReal)DeltaSeconds, InterpSpeed)
623     Записывает в ProjectedVertical значение FMath::Clamp(ProjectedVertical, TraceMin, TraceMax)
626     Вызывает UMovementUtils::SetGravityVerticalComponent(NewLocation, ProjectedVertical, UpDirection)
630 Возвращает NewLocation
```

<a id="sym-271224"></a>

## UNavWalkingMode::OnRegistered

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/NavWalkingMode.cpp, строка 633 · function

```
void UNavWalkingMode::OnRegistered(const FName ModeName,const FMoverSimContext & SimContext)
```

AST · строки 633–650

```
635 Вызывает Super::OnRegistered(ModeName, SimContext)
637 Объявляет — UMoverComponent* MoverComponent = GetMoverComponent();
638 Записывает в CommonLegacySettings значение MoverComponent->FindSharedSettings<UCommonLegacyMovementSettings>()
639 Вызывает ensureMsgf(CommonLegacySettings, TEXT("Failed to find instance of CommonLegacyMovementSettings on %s. Movement may not function properly."), *GetPathNameSafe(this))
641 Если (const AActor* MoverCompOwner = MoverComponent->GetOwner())
643   Записывает в NavMoverComponent значение MoverCompOwner->FindComponentByClass<UNavMoverComponent>()
646 Если (!NavMoverComponent)
648   Вызывает UE_LOGF(LogMover, Warning, "NavWalkingMode on %ls could not find a valid NavMoverComponent and will not function properly.", *GetNameSafe(GetMoverComponent()->GetOwner()))
```

<a id="sym-271225"></a>

## UNavWalkingMode::OnUnregistered

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/NavWalkingMode.cpp, строка 652 · function

```
void UNavWalkingMode::OnUnregistered(const FMoverSimContext & SimContext)
```

AST · строки 652–658

```
654 Записывает в CommonLegacySettings значение nullptr
655 Записывает в NavDataInterface значение nullptr
657 Вызывает Super::OnUnregistered(SimContext)
```

<a id="sym-271226"></a>

## UNavWalkingMode::CaptureFinalState

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/NavWalkingMode.cpp, строка 660 · function

```
void UNavWalkingMode::CaptureFinalState(USceneComponent * UpdatedComponent,const FMovementRecord & Record,const FVector & AngularVelocityDegrees,FMoverDefaultSyncState & OutputSyncState) const
```

AST · строки 660–673

```
662 Объявляет — UMoverBlackboard* SimBlackboard = GetMoverComponent()->GetSimBlackboard_Mutable();
664 Вызывает SimBlackboard->Invalidate(CommonBlackboard::LastFoundDynamicMovementBase)
666 Вызывает OutputSyncState.SetTransforms_WorldSpace(UpdatedComponent->GetComponentLocation(), UpdatedComponent->GetComponentRotation(), Record.GetRelevantVelocity(), AngularVelocityDegrees, nullptr)
672 Записывает в UpdatedComponent->ComponentVelocity значение OutputSyncState.GetVelocity_WorldSpace()
```

<a id="sym-271227"></a>

## USimpleFlyingMode::GenerateMove_Implementation

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/SimpleFlyingMode.cpp, строка 12 · function

```
void USimpleFlyingMode::GenerateMove_Implementation(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

AST · строки 12–96

```
15 Объявляет — const FMoverDefaultSyncState* StartingSyncState = StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
17 Если (CommonLegacySettings.Get() == nullptr || !StartingSyncState)
19   Завершает вызов без значения
22 Объявляет — const float DeltaSeconds = TimeStep.StepMs * 0.001f;
23 Если (DeltaSeconds <= FLT_EPSILON)
25   Завершает вызов без значения
29 Объявляет — FVector DesiredVelocity;
30 Объявляет — EMoveInputType MoveInputType;
31 Объявляет — FVector DesiredFacingDir;
33 Если (const FCharacterDefaultInputs* CharacterInputs = StartState.InputCmd.InputCollection.FindDataByType<FCharacterDefaultInputs>())
35   Записывает в DesiredVelocity значение CharacterInputs->GetMoveInput_WorldSpace()
36   Записывает в MoveInputType значение CharacterInputs->GetMoveInputType()
37   Записывает в DesiredFacingDir значение CharacterInputs->GetOrientationIntentDir_WorldSpace()
39 Иначе
43   Записывает в DesiredVelocity значение StartingSyncState->GetIntent_WorldSpace()
44   Записывает в MoveInputType значение EMoveInputType::DirectionalIntent
45   Записывает в DesiredFacingDir значение StartingSyncState->GetOrientation_WorldSpace().Quaternion().GetForwardVector()
47 Объявляет — float MaxMoveSpeed = MaxSpeedOverride >= 0.0f ? MaxSpeedOverride : CommonLegacySettings->MaxSpeed;
49 Выбор ветви — switch (MoveInputType)
51   Ветка EMoveInputType::DirectionalIntent
53     Записывает в OutProposedMove.DirectionIntent значение DesiredVelocity
54     Обновляет DesiredVelocity операцией *= с MaxMoveSpeed
56     Выходит из ближайшего цикла или switch — break;
57   Ветка EMoveInputType::Velocity
60     Записывает в DesiredVelocity значение DesiredVelocity.GetClampedToMaxSize(MaxMoveSpeed)
61     Записывает в OutProposedMove.DirectionIntent значение MaxMoveSpeed > UE_KINDA_SMALL_NUMBER ? DesiredVelocity / MaxMoveSpeed : FVector::ZeroVector
63     Выходит из ближайшего цикла или switch — break;
64   Ветка EMoveInputType::None
65   Ветка EMoveInputType::Invalid
66   Ветка default
68     Вызывает UE_LOGF(LogMover, Warning, "Unhandled MoveInputType %i in USimpleFlyingMode", EnumToUnderlyingType(MoveInputType))
69     Записывает в DesiredVelocity значение FVector::ZeroVector
70     Записывает в OutProposedMove.DirectionIntent значение FVector::ZeroVector
72     Выходит из ближайшего цикла или switch — break;
75 Записывает в OutProposedMove.bHasDirIntent значение !OutProposedMove.DirectionIntent.IsNearlyZero()
76 Обновляет DesiredFacingDir операцией -= с DesiredFacingDir.ProjectOnTo(GetMoverComponent()->GetUpDirection())
77 Объявляет — FQuat CurrentFacing = StartingSyncState->GetOrientation_WorldSpace().Quaternion();
78 Объявляет — FQuat DesiredFacing = CurrentFacing;
80 Если (DesiredFacingDir.Normalize())
82   Записывает в DesiredFacing значение FQuat::FindBetween(FVector::ForwardVector, DesiredFacingDir)
85 Записывает в OutProposedMove.LinearVelocity значение StartingSyncState->GetVelocity_WorldSpace()
86 Объявляет — FVector AngularVelocityDegrees = StartingSyncState->GetAngularVelocityDegrees_WorldSpace();
91 Объявляет — USimpleFlyingMode* MutableSimpleMode = const_cast<USimpleFlyingMode*>(this);
92 Вызывает MutableSimpleMode->GenerateFlyingMove(const_cast<FMoverTickStartData&>(StartState), DeltaSeconds, DesiredVelocity, DesiredFacing, CurrentFacing, AngularVelocityDegrees, OutProposedMove.LinearVelocity)
95 Записывает в OutProposedMove.AngularVelocityDegrees значение AngularVelocityDegrees
```

<a id="sym-271228"></a>

## USimpleFlyingMode::GenerateFlyingMove_Implementation

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/SimpleFlyingMode.cpp, строка 98 · function

```
void USimpleFlyingMode::GenerateFlyingMove_Implementation(FMoverTickStartData & StartState,float DeltaSeconds,const FVector & DesiredVelocity,const FQuat & DesiredFacing,const FQuat & CurrentFacing,FVector & InOutAngularVelocityDegrees,FVector & InOutVelocity)
```

AST · строки 98–104

```
101 Записывает в InOutVelocity значение DesiredVelocity
102 Объявляет — FQuat ToFacing = CurrentFacing.Inverse() * DesiredFacing;
103 Записывает в InOutAngularVelocityDegrees значение DeltaSeconds > 0.0f ? FMath::RadiansToDegrees(ToFacing.ToRotationVector() / DeltaSeconds) : FVector::ZeroVector
```

<a id="sym-271229"></a>

## FSimpleSpringState::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/SimpleSpringState.cpp, строка 7 · function

```
UScriptStruct * FSimpleSpringState::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает StaticStruct()
```

<a id="sym-271230"></a>

## FSimpleSpringState::Clone

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/SimpleSpringState.cpp, строка 12 · function

```
FMoverDataStructBase * FSimpleSpringState::Clone() const
```

AST · строки 12–15

```
14 Возвращает new FSimpleSpringState(*this)
```

<a id="sym-271231"></a>

## FSimpleSpringState::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/SimpleSpringState.cpp, строка 17 · function

```
bool FSimpleSpringState::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 17–25

```
19 Объявляет — bool bSuccess = Super::NetSerialize(Ar, Map, bOutSuccess);
22 Операция — Ar << CurrentAccel
24 Возвращает bSuccess
```

<a id="sym-271232"></a>

## FSimpleSpringState::ToString

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/SimpleSpringState.cpp, строка 27 · function

```
void FSimpleSpringState::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 27–32

```
29 Вызывает Super::ToString(Out)
31 Вызывает Out.Appendf("Accel=%s\n", *CurrentAccel.ToCompactString())
```

<a id="sym-271233"></a>

## FSimpleSpringState::ShouldReconcile

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/SimpleSpringState.cpp, строка 34 · function

```
bool FSimpleSpringState::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

AST · строки 34–40

```
36 Объявляет — const FSimpleSpringState* AuthoritySpringState = static_cast<const FSimpleSpringState*>(&AuthorityState);
38 Возвращает !(CurrentAccel - AuthoritySpringState->CurrentAccel).IsNearlyZero()
```

<a id="sym-271234"></a>

## FSimpleSpringState::Interpolate

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/SimpleSpringState.cpp, строка 43 · function

```
void FSimpleSpringState::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

AST · строки 43–49

```
45 Объявляет — const FSimpleSpringState* FromState = static_cast<const FSimpleSpringState*>(&From);
46 Объявляет — const FSimpleSpringState* ToState = static_cast<const FSimpleSpringState*>(&To);
48 Записывает в CurrentAccel значение FMath::Lerp(FromState->CurrentAccel, ToState->CurrentAccel, Pct)
```

<a id="sym-271235"></a>

## FSimpleSpringState::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/SimpleSpringState.h, строка 18 · prototype

```
UScriptStruct * FSimpleSpringState::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271229)

<a id="sym-271236"></a>

## FSimpleSpringState::Clone

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/SimpleSpringState.h, строка 19 · prototype

```
FMoverDataStructBase * FSimpleSpringState::Clone() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271230)

<a id="sym-271237"></a>

## FSimpleSpringState::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/SimpleSpringState.h, строка 20 · prototype

```
bool FSimpleSpringState::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0272.md#sym-271231)

<a id="sym-271238"></a>

## FSimpleSpringState::ToString

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/SimpleSpringState.h, строка 21 · prototype

```
void FSimpleSpringState::ToString(FAnsiStringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271232)

<a id="sym-271239"></a>

## FSimpleSpringState::ShouldReconcile

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/SimpleSpringState.h, строка 22 · prototype

```
bool FSimpleSpringState::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271233)

<a id="sym-271240"></a>

## FSimpleSpringState::Interpolate

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/SimpleSpringState.h, строка 23 · prototype

```
void FSimpleSpringState::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

[Разбор связанной реализации](symbols-0272.md#sym-271234)

<a id="sym-271241"></a>

## IsSimpleSpringWalkingMoverSimulatingLocally

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/SimpleSpringWalkingMode.cpp, строка 18 · function

```
bool IsSimpleSpringWalkingMoverSimulatingLocally(const UMoverComponent * MoverComp)
```

AST · строки 18–26

```
20 Если (MoverComp && MoverComp->GetOwnerRole() == ROLE_SimulatedProxy && UNetworkPredictionWorldManager::ActiveInstance)
22   Возвращает UNetworkPredictionWorldManager::ActiveInstance->GetSettings().SimulatedProxyNetworkLOD != ENetworkLOD::Interpolated
25 Возвращает true
```

<a id="sym-271242"></a>

## USimpleSpringWalkingMode::SimulationTick_Implementation

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/SimpleSpringWalkingMode.cpp, строка 30 · function

```
void USimpleSpringWalkingMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

AST · строки 30–40

```
32 Вызывает Super::SimulationTick_Implementation(Params, OutputState)
35 Если (const FSimpleSpringState* InSpringState = Params.StartState.SyncState.SyncStateCollection.FindDataByType<FSimpleSpringState>())
37   Объявляет — FSimpleSpringState& OutputSpringState = OutputState.SyncState.SyncStateCollection.FindOrAddMutableDataByType<FSimpleSpringState>();
38   Записывает в OutputSpringState значение *InSpringState
```

<a id="sym-271243"></a>

## USimpleSpringWalkingMode::GenerateWalkMove_Implementation

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/SimpleSpringWalkingMode.cpp, строка 42 · function

```
void USimpleSpringWalkingMode::GenerateWalkMove_Implementation(FMoverTickStartData & StartState,float DeltaSeconds,const FMoverSimContext & SimContext,const FVector & DesiredVelocity,const FQuat & DesiredFacing,const FQuat & CurrentFacing,FVector & InOutAngularVelocityDegrees,FVector & InOutVelocity)
```

AST · строки 42–70

```
45 Объявляет — bool bIsSpringStateNew = false;
46 Объявляет — FSimpleSpringState& SpringState = StartState.SyncState.SyncStateCollection.FindOrAddMutableDataByType<FSimpleSpringState>(bIsSpringStateNew);
50 Если (!bIsSpringStateNew && IsSimpleSpringWalkingMoverSimulatingLocally(GetMoverComponent()))
52   Объявляет — bool bDidGenerateMoveSinceLastFrame = false;
53   Вызывает SimContext.Blackboard.TryGet(DidGenerateMoveEntry, bDidGenerateMoveSinceLastFrame)
54   Если (!bDidGenerateMoveSinceLastFrame)
56     Записывает в SpringState значение FSimpleSpringState()
62 Вызывает SpringMath::CriticalSpringDamper(InOutVelocity, SpringState.CurrentAccel, DesiredVelocity, VelocitySmoothingTime, DeltaSeconds)
66 Объявляет — FVector CurrentAngularVelocityRad = FMath::DegreesToRadians(InOutAngularVelocityDegrees);
67 Объявляет — FQuat UpdatedFacing = CurrentFacing;
68 Вызывает SpringMath::CriticalSpringDamperQuat(UpdatedFacing, CurrentAngularVelocityRad, DesiredFacing, FacingSmoothingTime, DeltaSeconds)
69 Записывает в InOutAngularVelocityDegrees значение FMath::RadiansToDegrees(CurrentAngularVelocityRad)
```

<a id="sym-271244"></a>

## USimpleWalkingMode::OnRegistered

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/SimpleWalkingMode.cpp, строка 14 · function

```
void USimpleWalkingMode::OnRegistered(const FName ModeName,const FMoverSimContext & SimContext)
```

AST · строки 14–22

```
16 Вызывает Super::OnRegistered(ModeName, SimContext)
18 Объявляет — URollbackBlackboard::EntrySettings DidGenerateMoveEntrySettings = URollbackBlackboardLibrary::MakeSingleFrameEntrySettings();
19 Записывает в DidGenerateMoveEntrySettings.PersistencePolicy значение EBlackboardPersistencePolicy::ThroughNextFrame
21 Вызывает SimContext.Blackboard.CreateEntry<bool>(DidGenerateMoveEntry, DidGenerateMoveEntrySettings)
```

<a id="sym-271245"></a>

## USimpleWalkingMode::GenerateMove_Implementation

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/SimpleWalkingMode.cpp, строка 25 · function

```
void USimpleWalkingMode::GenerateMove_Implementation(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

AST · строки 25–124

```
28 Объявляет — const FMoverDefaultSyncState* StartingSyncState = StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
30 Если (!StartingSyncState)
32   Завершает вызов без значения
35 Объявляет — const float DeltaSeconds = TimeStep.StepMs * 0.001f;
36 Если (DeltaSeconds <= FLT_EPSILON)
38   Завершает вызов без значения
42 Объявляет — FVector DesiredVelocity;
43 Объявляет — EMoveInputType MoveInputType;
44 Объявляет — FVector DesiredFacingDir;
46 Если (const FCharacterDefaultInputs* CharacterInputs = StartState.InputCmd.InputCollection.FindDataByType<FCharacterDefaultInputs>())
48   Записывает в DesiredVelocity значение CharacterInputs->GetMoveInput_WorldSpace()
49   Записывает в MoveInputType значение CharacterInputs->GetMoveInputType()
50   Записывает в DesiredFacingDir значение CharacterInputs->GetOrientationIntentDir_WorldSpace()
52 Иначе
56   Записывает в DesiredVelocity значение StartingSyncState->GetIntent_WorldSpace()
57   Записывает в MoveInputType значение EMoveInputType::DirectionalIntent
58   Записывает в DesiredFacingDir значение StartingSyncState->GetOrientation_WorldSpace().Quaternion().GetForwardVector()
61 Объявляет — const bool bHasMaxMoveSpeed = MaxSpeedOverride >= 0.0f || CommonLegacySettings;
62 Объявляет — float MaxMoveSpeed = MaxSpeedOverride >= 0.0f ? MaxSpeedOverride : (CommonLegacySettings ? CommonLegacySettings->MaxSpeed : 0.0f);
64 Объявляет — const UMoverComponent* MoverComponent = GetMoverComponent();
65 Объявляет — const FVector UpVector = MoverComponent ? MoverComponent->GetUpDirection() : FVector::UpVector;
68 Объявляет — float DesiredVelMag = DesiredVelocity.Length();
69 Обновляет DesiredVelocity операцией -= с DesiredVelocity.ProjectOnTo(UpVector)
70 Объявляет — float DesiredVel2DSquaredLength = DesiredVelocity.SquaredLength();
71 Если (DesiredVel2DSquaredLength > 0.0f)
73   Обновляет DesiredVelocity операцией *= с DesiredVelMag / FMath::Sqrt(DesiredVel2DSquaredLength)
76 Объявляет — const float DefaultDirectionalIntentSpeed = 100.0f;
78 Выбор ветви — switch (MoveInputType)
80   Ветка EMoveInputType::DirectionalIntent
82     Записывает в OutProposedMove.DirectionIntent значение DesiredVelocity
83     Записывает в DesiredVelocity значение bHasMaxMoveSpeed ? DesiredVelocity * MaxMoveSpeed : DesiredVelocity * DefaultDirectionalIntentSpeed
85     Выходит из ближайшего цикла или switch — break;
86   Ветка EMoveInputType::Velocity
89     Записывает в DesiredVelocity значение bHasMaxMoveSpeed ? DesiredVelocity.GetClampedToMaxSize(MaxMoveSpeed) : DesiredVelocity
90     Записывает в OutProposedMove.DirectionIntent значение MaxMoveSpeed > UE_KINDA_SMALL_NUMBER ? DesiredVelocity / MaxMoveSpeed : FVector::ZeroVector
92     Выходит из ближайшего цикла или switch — break;
93   Ветка EMoveInputType::None
94   Ветка EMoveInputType::Invalid
95   Ветка default
97     Вызывает UE_LOGF(LogMover, Warning, "Unhandled MoveInputType %i in USimpleWalkingMode", EnumToUnderlyingType(MoveInputType))
98     Записывает в DesiredVelocity значение FVector::ZeroVector
99     Записывает в OutProposedMove.DirectionIntent значение FVector::ZeroVector
101     Выходит из ближайшего цикла или switch — break;
104 Записывает в OutProposedMove.bHasDirIntent значение !OutProposedMove.DirectionIntent.IsNearlyZero()
105 Обновляет DesiredFacingDir операцией -= с DesiredFacingDir.ProjectOnTo(UpVector)
106 Объявляет — FQuat CurrentFacing = StartingSyncState->GetOrientation_WorldSpace().Quaternion();
107 Объявляет — FQuat DesiredFacing = CurrentFacing;
109 Если (DesiredFacingDir.Normalize())
111   Записывает в DesiredFacing значение FQuat::FindBetween(FVector::ForwardVector, DesiredFacingDir)
114 Записывает в OutProposedMove.LinearVelocity значение StartingSyncState->GetVelocity_WorldSpace()
115 Записывает в OutProposedMove.AngularVelocityDegrees значение StartingSyncState->GetAngularVelocityDegrees_WorldSpace()
120 Объявляет — USimpleWalkingMode* MutableSimpleWalkMode = const_cast<USimpleWalkingMode*>(this);
121 Вызывает MutableSimpleWalkMode->GenerateWalkMove(const_cast<FMoverTickStartData&>(StartState), DeltaSeconds, SimContext, DesiredVelocity, DesiredFacing, CurrentFacing, OutProposedMove.AngularVelocityDegrees, OutProposedMove.LinearVelocity)
123 Вызывает SimContext.Blackboard.TrySet(DidGenerateMoveEntry, true)
```

<a id="sym-271246"></a>

## USimpleWalkingMode::GenerateWalkMove_Implementation

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/SimpleWalkingMode.cpp, строка 126 · function

```
void USimpleWalkingMode::GenerateWalkMove_Implementation(FMoverTickStartData & StartState,float DeltaSeconds,const FMoverSimContext & SimContext,const FVector & DesiredVelocity,const FQuat & DesiredFacing,const FQuat & CurrentFacing,FVector & InOutAngularVelocityDegrees,FVector & InOutVelocity)
```

AST · строки 126–133

```
129 Записывает в InOutVelocity значение DesiredVelocity
131 Объявляет — FQuat ToFacing = CurrentFacing.Inverse() * DesiredFacing;
132 Записывает в InOutAngularVelocityDegrees значение DeltaSeconds > 0.0f ? FMath::RadiansToDegrees(ToFacing.ToRotationVector() / DeltaSeconds) : FVector::ZeroVector
```

<a id="sym-271247"></a>

## IsSmoothWalkingMoverSimulatingLocally

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/SmoothWalkingMode.cpp, строка 16 · function

```
bool IsSmoothWalkingMoverSimulatingLocally(const UMoverComponent * MoverComp)
```

AST · строки 16–24

```
18 Если (MoverComp && MoverComp->GetOwnerRole() == ROLE_SimulatedProxy && UNetworkPredictionWorldManager::ActiveInstance)
20   Возвращает UNetworkPredictionWorldManager::ActiveInstance->GetSettings().SimulatedProxyNetworkLOD != ENetworkLOD::Interpolated
23 Возвращает true
```

<a id="sym-271248"></a>

## USmoothWalkingMode::SimulationTick_Implementation

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/SmoothWalkingMode.cpp, строка 26 · function

```
void USmoothWalkingMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

AST · строки 26–36

```
28 Вызывает Super::SimulationTick_Implementation(Params, OutputState)
31 Если (const FSmoothWalkingState* InSpringState = Params.StartState.SyncState.SyncStateCollection.FindDataByType<FSmoothWalkingState>())
33   Объявляет — FSmoothWalkingState& OutputSpringState = OutputState.SyncState.SyncStateCollection.FindOrAddMutableDataByType<FSmoothWalkingState>();
34   Записывает в OutputSpringState значение *InSpringState
```

<a id="sym-271249"></a>

## USmoothWalkingMode::GenerateWalkMove_Implementation

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/SmoothWalkingMode.cpp, строка 38 · function

```
void USmoothWalkingMode::GenerateWalkMove_Implementation(FMoverTickStartData & StartState,float DeltaSeconds,const FMoverSimContext & SimContext,const FVector & DesiredVelocity,const FQuat & DesiredFacing,const FQuat & CurrentFacing,FVector & InOutAngularVelocityDegrees,FVector & InOutVelocity)
```

AST · строки 38–200

```
41 Если (DeltaSeconds <= FLT_EPSILON)
43   Завершает вызов без значения
46 Объявляет — const FMoverDefaultSyncState* StartingSyncState = StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
47 Если (!ensure(StartingSyncState))
49   Завершает вызов без значения
53 Объявляет — bool bIsSmoothWalkingStateNew = false;
54 Объявляет — FSmoothWalkingState& SpringState = StartState.SyncState.SyncStateCollection.FindOrAddMutableDataByType<FSmoothWalkingState>(bIsSmoothWalkingStateNew);
56 Объявляет — bool bDidGenerateMoveSinceLastFrame = false;
57 Вызывает SimContext.Blackboard.TryGet(DidGenerateMoveEntry, bDidGenerateMoveSinceLastFrame)
62 Если (bIsSmoothWalkingStateNew || (!bDidGenerateMoveSinceLastFrame && IsSmoothWalkingMoverSimulatingLocally(GetMoverComponent())))
64   Записывает в SpringState.SpringVelocity значение InOutVelocity
65   Записывает в SpringState.SpringAcceleration значение FVector::ZeroVector
66   Записывает в SpringState.IntermediateVelocity значение InOutVelocity
67   Записывает в SpringState.IntermediateFacing значение CurrentFacing
68   Записывает в SpringState.IntermediateAngularVelocity значение FVector::ZeroVector
73 Объявляет — const float VelocityMatch = FMath::Clamp(SpringState.SpringVelocity.Dot(InOutVelocity) / FMath::Max(InOutVelocity.Length() * SpringState.SpringVelocity.Length(), UE_SMALL_NUMBER), 0.0f, 1.0f);
78 Вызывает FMath::ExponentialSmoothingApprox(SpringState.IntermediateVelocity, InOutVelocity, DeltaSeconds, (OutsideInfluenceSmoothingTime + UE_KINDA_SMALL_NUMBER) / (1.0f - VelocityMatch))
82 Записывает в SpringState.SpringVelocity значение InOutVelocity
85 Если (TurningStrength > 0.0f)
87   Если (!DesiredVelocity.IsNearlyZero())
89     Вызывает FMath::ExponentialSmoothingApprox( SpringState.IntermediateVelocity, DesiredVelocity.GetSafeNormal() * SpringState.IntermediateVelocity.Length(), DeltaSeconds, SpringMath::StrengthToSmoothingTime(TurningStrength))
99 Объявляет — const bool bIsAccelerating = (1.01f * DesiredVelocity.SquaredLength()) > SpringState.SpringVelocity.SquaredLength();
100 Объявляет — const float LateralAccelerationMagnitude = bIsAccelerating ? (1.0f - DirectionalAccelerationFactor) * Acceleration : Deceleration;
101 Объявляет — const float DirectionalAccelerationMagnitude = bIsAccelerating ? DirectionalAccelerationFactor * Acceleration : 0.0f;
104 Объявляет — const float PreviousVelocityLength = SpringState.IntermediateVelocity.Length();
107 Объявляет — const FVector VelocityDifference = DesiredVelocity - SpringState.IntermediateVelocity;
110 Объявляет — const FVector LateralAccelerationVector = VelocityDifference.GetSafeNormal() * FMath::Min(LateralAccelerationMagnitude, VelocityDifference.Length() / FMath::Max(DeltaSeconds, UE_SMALL_NUMBER));
113 Объявляет — const FVector DirectionalAccelerationVector = DesiredVelocity.GetSafeNormal() * DirectionalAccelerationMagnitude;
116 Объявляет — const FVector DesiredAcceleration = LateralAccelerationVector + DirectionalAccelerationVector;
123 Объявляет — FVector NextVelocity = VelocityDifference.Dot(DesiredAcceleration * DeltaSeconds) < VelocityDifference.SquaredLength() ? SpringState.IntermediateVelocity + DesiredAcceleration * DeltaSeconds : DesiredVelocity;
126 Записывает в NextVelocity значение NextVelocity.GetClampedToMaxSize(FMath::Max(PreviousVelocityLength, DesiredVelocity.Length()))
129 Объявляет — const float VelocitySmoothingTime = bIsAccelerating ? AccelerationSmoothingTime : DecelerationSmoothingTime;
132 Объявляет — const float VelocitySmoothingCompensation = bIsAccelerating ? AccelerationSmoothingCompensation : DecelerationSmoothingCompensation;
136 Объявляет — const float LagSeconds = DeltaSeconds + (VelocitySmoothingCompensation * VelocitySmoothingTime);
138 Объявляет — FVector TrackVelocity = VelocityDifference.Dot(DesiredAcceleration * LagSeconds) < VelocityDifference.SquaredLength() ? SpringState.IntermediateVelocity + DesiredAcceleration * LagSeconds : DesiredVelocity;
141 Записывает в TrackVelocity значение TrackVelocity.GetClampedToMaxSize(FMath::Max(PreviousVelocityLength, DesiredVelocity.Length()))
144 Вызывает SpringMath::CriticalSpringDamper(SpringState.SpringVelocity, SpringState.SpringAcceleration, TrackVelocity, VelocitySmoothingTime, DeltaSeconds)
147 Если ((DesiredVelocity - SpringState.SpringVelocity).SquaredLength() < FMath::Square(VelocityDeadzoneThreshold))
150   Записывает в SpringState.SpringVelocity значение DesiredVelocity
153   Если (SpringState.SpringAcceleration.SquaredLength() < FMath::Square(AccelerationDeadzoneThreshold))
155     Записывает в SpringState.SpringAcceleration значение FVector::ZeroVector
160 Записывает в InOutVelocity значение SpringState.SpringVelocity
163 Записывает в SpringState.IntermediateVelocity значение NextVelocity
165 Объявляет — FVector CurrentAngularVelocityRadians = FMath::DegreesToRadians(InOutAngularVelocityDegrees);
166 Объявляет — FQuat UpdatedFacing = CurrentFacing;
169 Если (bSmoothFacingWithDoubleSpring)
171   Вызывает SpringMath::CriticalSpringDamperQuat(SpringState.IntermediateFacing, SpringState.IntermediateAngularVelocity, DesiredFacing, FacingSmoothingTime / 2.0f, DeltaSeconds)
172   Вызывает SpringMath::CriticalSpringDamperQuat(UpdatedFacing, CurrentAngularVelocityRadians, SpringState.IntermediateFacing, FacingSmoothingTime / 2.0f, DeltaSeconds)
174 Иначе
176   Записывает в SpringState.IntermediateFacing значение DesiredFacing
177   Записывает в SpringState.IntermediateAngularVelocity значение CurrentAngularVelocityRadians
178   Вызывает SpringMath::CriticalSpringDamperQuat(UpdatedFacing, CurrentAngularVelocityRadians, DesiredFacing, FacingSmoothingTime, DeltaSeconds)
182 Если (DesiredFacing.AngularDistance(UpdatedFacing) < FMath::DegreesToRadians(FacingDeadzoneThreshold))
189   Записывает в CurrentAngularVelocityRadians значение DeltaSeconds > 0.0f ? ((CurrentFacing.Inverse() * UpdatedFacing).GetShortestArcWith(FQuat::Identity)).ToRotationVector() / DeltaSeconds : FVector::ZeroVector
190   Записывает в SpringState.IntermediateFacing значение DesiredFacing
193   Если (CurrentAngularVelocityRadians.SquaredLength() < FMath::Square(FMath::DegreesToRadians(AngularVelocityDeadzoneThreshold)))
195     Записывает в SpringState.IntermediateAngularVelocity значение FVector::ZeroVector
199 Записывает в InOutAngularVelocityDegrees значение FMath::RadiansToDegrees(CurrentAngularVelocityRadians)
```

<a id="sym-271250"></a>

## FSmoothWalkingState::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/SmoothWalkingState.cpp, строка 15 · function

```
UScriptStruct * FSmoothWalkingState::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает StaticStruct()
```

<a id="sym-271251"></a>

## FSmoothWalkingState::Clone

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/SmoothWalkingState.cpp, строка 20 · function

```
FMoverDataStructBase * FSmoothWalkingState::Clone() const
```

AST · строки 20–23

```
22 Возвращает new FSmoothWalkingState(*this)
```

<a id="sym-271252"></a>

## FSmoothWalkingState::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/SmoothWalkingState.cpp, строка 25 · function

```
bool FSmoothWalkingState::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 25–37

```
27 Объявляет — bool bSuccess = Super::NetSerialize(Ar, Map, bOutSuccess);
30 Операция — Ar << SpringVelocity
31 Операция — Ar << SpringAcceleration
32 Операция — Ar << IntermediateVelocity
33 Операция — Ar << IntermediateFacing
34 Операция — Ar << IntermediateAngularVelocity
36 Возвращает bSuccess
```

<a id="sym-271253"></a>

## FSmoothWalkingState::ToString

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/SmoothWalkingState.cpp, строка 39 · function

```
void FSmoothWalkingState::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 39–49

```
41 Вызывает Super::ToString(Out)
43 Вызывает Out.Appendf("SpringVelocity=%s SpringAcceleration=%s IntVel=%s IntFac=%s IntAng=%s\n", *SpringVelocity.ToCompactString(), *SpringAcceleration.ToCompactString(), *IntermediateVelocity.ToCompactString(), *IntermediateFacing.ToString(), *IntermediateAngularVelocity.ToString())
```

<a id="sym-271254"></a>

## FSmoothWalkingState::ShouldReconcile

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/SmoothWalkingState.cpp, строка 51 · function

```
bool FSmoothWalkingState::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

AST · строки 51–60

```
53 Объявляет — const FSmoothWalkingState* AuthoritySpringState = static_cast<const FSmoothWalkingState*>(&AuthorityState);
55 Возвращает (!(SpringVelocity - AuthoritySpringState->SpringVelocity).IsNearlyZero(SmoothWalkingStateErrorTolerance::VelocityErrorTolerance) || !(SpringAcceleration - AuthoritySpringState->SpringAcceleration).IsNearlyZero(SmoothWalkingStateErrorTolerance::AccelerationErrorTolerance) || !(IntermediateVelocity - AuthoritySpringState->IntermediateVelocity).IsNearlyZero(SmoothWalkingStateErrorTolerance::VelocityErrorTolerance) || (FMath::RadiansToDegrees(IntermediateFacing.AngularDistance(AuthoritySpringState->IntermediateFacing)) > SmoothWalkingStateErrorTolerance::FacingDegreeErrorTolerance || !(IntermediateAngularVelocity - AuthoritySpringState->IntermediateAngularVelocity).IsNearlyZero(SmoothWalkingStateErrorTolerance::AngularVelocityErrorTolerance)))
```

<a id="sym-271255"></a>

## FSmoothWalkingState::Interpolate

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/SmoothWalkingState.cpp, строка 63 · function

```
void FSmoothWalkingState::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

AST · строки 63–73

```
65 Объявляет — const FSmoothWalkingState* FromState = static_cast<const FSmoothWalkingState*>(&From);
66 Объявляет — const FSmoothWalkingState* ToState = static_cast<const FSmoothWalkingState*>(&To);
68 Записывает в SpringVelocity значение FMath::Lerp(FromState->SpringVelocity, ToState->SpringVelocity, Pct)
69 Записывает в SpringAcceleration значение FMath::Lerp(FromState->SpringAcceleration, ToState->SpringAcceleration, Pct)
70 Записывает в IntermediateVelocity значение FMath::Lerp(FromState->IntermediateVelocity, ToState->IntermediateVelocity, Pct)
71 Записывает в IntermediateFacing значение FQuat::Slerp(FromState->IntermediateFacing, ToState->IntermediateFacing, Pct)
72 Записывает в IntermediateAngularVelocity значение FMath::Lerp(FromState->IntermediateAngularVelocity, ToState->IntermediateAngularVelocity, Pct)
```

<a id="sym-271256"></a>

## FSmoothWalkingState::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/SmoothWalkingState.h, строка 18 · prototype

```
UScriptStruct * FSmoothWalkingState::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271250)

<a id="sym-271257"></a>

## FSmoothWalkingState::Clone

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/SmoothWalkingState.h, строка 19 · prototype

```
FMoverDataStructBase * FSmoothWalkingState::Clone() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271251)

<a id="sym-271258"></a>

## FSmoothWalkingState::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/SmoothWalkingState.h, строка 20 · prototype

```
bool FSmoothWalkingState::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0272.md#sym-271252)

<a id="sym-271259"></a>

## FSmoothWalkingState::ToString

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/SmoothWalkingState.h, строка 21 · prototype

```
void FSmoothWalkingState::ToString(FAnsiStringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271253)

<a id="sym-271260"></a>

## FSmoothWalkingState::ShouldReconcile

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/SmoothWalkingState.h, строка 22 · prototype

```
bool FSmoothWalkingState::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271254)

<a id="sym-271261"></a>

## FSmoothWalkingState::Interpolate

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/SmoothWalkingState.h, строка 23 · prototype

```
void FSmoothWalkingState::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

[Разбор связанной реализации](symbols-0272.md#sym-271255)

<a id="sym-271262"></a>

## USwimmingMode::USwimmingMode

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/SwimmingMode.cpp, строка 16 · function

```
USwimmingMode::USwimmingMode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–22

```
17 Инициализирует — : Super(ObjectInitializer)
19 Вызывает SharedSettingsClasses.Add(UCommonLegacyMovementSettings::StaticClass())
21 Вызывает GameplayTags.AddTag(Mover_IsSwimming)
```

<a id="sym-271263"></a>

## USwimmingMode::GenerateMove_Implementation

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/SwimmingMode.cpp, строка 24 · function

```
void USwimmingMode::GenerateMove_Implementation(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

AST · строки 24–163

```
26 Объявляет — const UMoverComponent* MoverComp = GetMoverComponent();
27 Объявляет — const FCharacterDefaultInputs* CharacterInputs = StartState.InputCmd.InputCollection.FindDataByType<FCharacterDefaultInputs>();
28 Объявляет — const FMoverDefaultSyncState* StartingSyncState = StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
29 Вызывает check(StartingSyncState)
31 Объявляет — const float DeltaSeconds = TimeStep.StepMs * 0.001f;
33 Объявляет — UMoverBlackboard* SimBlackboard = MoverComp->GetSimBlackboard_Mutable();
34 Объявляет — FWaterCheckResult LastWaterResult;
36 Объявляет — const float CapsuleHalfHeight = MoverComp->GetOwner()->GetSimpleCollisionHalfHeight();
38 Если (SimBlackboard)
40   Вызывает SimBlackboard->TryGet(CommonBlackboard::LastWaterResult, LastWaterResult)
43 Объявляет — FVector Velocity = StartingSyncState->GetVelocity_WorldSpace();
47 Объявляет — const FWaterFlowSplineData& WaterData = LastWaterResult.WaterSplineData;
49 Объявляет — const float ReciprocalCapsuleHeight = 0.5f / CapsuleHalfHeight;
50 Объявляет — const float ReciprocalOriginalCapsuleHeight = 0.5f / OriginalCapsuleHalfHeight;
51 Объявляет — const FVector CapsuleLocation = StartingSyncState->GetLocation_WorldSpace();
53 Объявляет — const float ImmersionDepth = WaterData.ImmersionDepth + CapsuleHalfHeight;
54 Объявляет — const float ImmersionPercent = FMath::Clamp(ImmersionDepth * ReciprocalCapsuleHeight, UE_KINDA_SMALL_NUMBER, 1.f);
55 Объявляет — const float IdealDepth = CommonLegacySettings->SwimmingIdealImmersionDepth + CapsuleHalfHeight;
56 Объявляет — const float IdealImmersionPercent = FMath::Clamp(IdealDepth * ReciprocalOriginalCapsuleHeight, UE_KINDA_SMALL_NUMBER, 1.f);
58 Объявляет — const float GravityForce = GetMoverComponent()->GetGravityAcceleration().Z;
62 Объявляет — const float BuoyancyForce = -GravityForce / IdealImmersionPercent;
65 Объявляет — float BobbingForce = (BuoyancyForce * ImmersionPercent) + GravityForce;
66 Объявляет — const float MaxForce = SurfaceSwimmingWaterControlSettings.BobbingMaxForce;
67 Записывает в BobbingForce значение FMath::Clamp(BobbingForce, -MaxForce, MaxForce)
69 Обновляет Velocity.Z операцией += с BobbingForce * DeltaSeconds
72 Если (!FMath::IsNearlyZero(Velocity.Z, (FVector::FReal)0.1f))
74   Объявляет — const float IdealDepthTolerance = SurfaceSwimmingWaterControlSettings.BobbingIdealDepthTolerance;
75   Если (FMath::Sign(Velocity.Z) != FMath::Sign(BobbingForce) || FMath::IsNearlyEqual(ImmersionDepth, IdealDepth, IdealDepthTolerance))
77     Объявляет — float FluidFriction = 0.f;
78     Объявляет — float ExpDrag = 0.f;
79     Объявляет — const bool bFullySubmerged = ImmersionPercent > 1.f;
80     Если (Velocity.Z > 0)
82       Записывает в FluidFriction значение SurfaceSwimmingWaterControlSettings.BobbingFrictionUp
83       Записывает в ExpDrag значение SurfaceSwimmingWaterControlSettings.BobbingExpDragUp
85     Иначе
88       Записывает в FluidFriction значение bFullySubmerged ? SurfaceSwimmingWaterControlSettings.BobbingFrictionDownSubmerged : SurfaceSwimmingWaterControlSettings.BobbingFrictionDown
89       Записывает в ExpDrag значение bFullySubmerged ? SurfaceSwimmingWaterControlSettings.BobbingExpDragDownSubmerged : SurfaceSwimmingWaterControlSettings.BobbingExpDragDown
92     Обновляет FluidFriction операцией *= с SurfaceSwimmingWaterControlSettings.BobbingFrictionMultiplier
93     Обновляет ExpDrag операцией *= с SurfaceSwimmingWaterControlSettings.BobbingExpDragMultiplier
95     Записывает в Velocity.Z значение Velocity.Z * (1.f - FMath::Min(FluidFriction * DeltaSeconds, 1.f))
96     Записывает в Velocity.Z значение Velocity.Z * (1.f - FMath::Min(FMath::Abs(Velocity.Z) * FMath::Square(ExpDrag) * DeltaSeconds, 1.f))
103 Объявляет — const float MaxVerticalWaterSpeedUp = SurfaceSwimmingWaterControlSettings.MaxSpeedUp;
104 Объявляет — const float MaxVerticalWaterSpeedDown = SurfaceSwimmingWaterControlSettings.MaxSpeedDown;
106 Записывает в Velocity.Z значение FMath::Clamp(Velocity.Z, -FMath::Abs(MaxVerticalWaterSpeedDown), FMath::Abs(MaxVerticalWaterSpeedUp))
112 Объявляет — const float MaxWaterForce = SurfaceSwimmingWaterControlSettings.MaxWaterForce;
113 Объявляет — const float WaterForceMultiplier = SurfaceSwimmingWaterControlSettings.WaterForceMultiplier * SurfaceSwimmingWaterControlSettings.WaterForceSecondMultiplier;
114 Объявляет — const FVector WaterVelocity = LastWaterResult.WaterSplineData.WaterVelocity;
115 Объявляет — const FVector WaterAcceleration = (WaterVelocity * WaterForceMultiplier).GetClampedToMaxSize(MaxWaterForce);
116 Объявляет — const float WaterSpeed = WaterVelocity.Size();
119 Объявляет — FRotator IntendedOrientation_WorldSpace;
120 Если (!CharacterInputs || CharacterInputs->OrientationIntent.IsNearlyZero())
122   Записывает в IntendedOrientation_WorldSpace значение StartingSyncState->GetOrientation_WorldSpace()
124 Иначе
126   Записывает в IntendedOrientation_WorldSpace значение CharacterInputs->GetOrientationIntentDir_WorldSpace().ToOrientationRotator()
129 Записывает в IntendedOrientation_WorldSpace значение UMovementUtils::ApplyGravityToOrientationIntent(IntendedOrientation_WorldSpace, MoverComp->GetWorldToGravityTransform(), CommonLegacySettings->bShouldRemainVertical)
131 Объявляет — FWaterMoveParams Params;
132 Если (CharacterInputs)
134   Записывает в Params.MoveInputType значение CharacterInputs->GetMoveInputType()
136   Объявляет — const bool bMaintainInputMagnitude = true;
137   Записывает в Params.MoveInput значение UPlanarConstraintUtils::ConstrainDirectionToPlane(MoverComp->GetPlanarConstraint(), CharacterInputs->GetMoveInput_WorldSpace(), bMaintainInputMagnitude)
139 Иначе
141   Записывает в Params.MoveInputType значение EMoveInputType::None
142   Записывает в Params.MoveInput значение FVector::ZeroVector
144 Записывает в Params.OrientationIntent значение IntendedOrientation_WorldSpace
145 Записывает в Params.PriorVelocity значение StartingSyncState->GetVelocity_WorldSpace()
146 Записывает в Params.PriorOrientation значение StartingSyncState->GetOrientation_WorldSpace()
147 Записывает в Params.TurningRate значение CommonLegacySettings->TurningRate
148 Записывает в Params.TurningBoost значение CommonLegacySettings->TurningBoost
149 Записывает в Params.MaxSpeed значение CommonLegacySettings->MaxSpeed
150 Записывает в Params.Acceleration значение CommonLegacySettings->Acceleration
151 Записывает в Params.Deceleration значение CommonLegacySettings->Deceleration
152 Записывает в Params.DeltaSeconds значение DeltaSeconds
153 Записывает в Params.MoveSpeed значение WaterSpeed
154 Записывает в Params.MoveAcceleration значение WaterAcceleration
155 Записывает в Params.WorldToGravityQuat значение MoverComp->GetWorldToGravityTransform()
158 Записывает в OutProposedMove значение UWaterMovementUtils::ComputeControlledWaterMove(Params)
161 Записывает в OutProposedMove.LinearVelocity.Z значение Velocity.Z
```

<a id="sym-271264"></a>

## USwimmingMode::SimulationTick_Implementation

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/SwimmingMode.cpp, строка 165 · function

```
void USwimmingMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

AST · строки 165–167

```
166 Пустое тело функции.
```

<a id="sym-271265"></a>

## USwimmingMode::OnRegistered

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/SwimmingMode.cpp, строка 169 · function

```
void USwimmingMode::OnRegistered(const FName ModeName,const FMoverSimContext & SimContext)
```

AST · строки 169–179

```
171 Вызывает Super::OnRegistered(ModeName, SimContext)
173 Если (UMoverComponent* MoverComp = GetMoverComponent())
175   Записывает в CommonLegacySettings значение MoverComp->FindSharedSettings<UCommonLegacyMovementSettings>()
176   Записывает в OriginalCapsuleHalfHeight значение MoverComp->GetOwner()->GetSimpleCollisionHalfHeight()
178 Вызывает ensureMsgf(CommonLegacySettings, TEXT("Failed to find instance of CommonLegacyMovementSettings on %s. Movement may not function properly."), *GetPathNameSafe(this))
```

<a id="sym-271266"></a>

## USwimmingMode::OnUnregistered

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/SwimmingMode.cpp, строка 181 · function

```
void USwimmingMode::OnUnregistered(const FMoverSimContext & SimContext)
```

AST · строки 181–186

```
183 Записывает в CommonLegacySettings значение nullptr
185 Вызывает Super::OnUnregistered(SimContext)
```

<a id="sym-271267"></a>

## USwimmingMode::AttemptJump

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/SwimmingMode.cpp, строка 188 · function

```
bool USwimmingMode::AttemptJump(const FSimulationTickParams & Params,float UpwardsSpeed,FMoverTickEndData & OutputState)
```

AST · строки 188–198

```
191 Объявляет — TSharedPtr<FJumpImpulseEffect> JumpMove = MakeShared<FJumpImpulseEffect>();
192 Записывает в JumpMove->UpwardsSpeed значение UpwardsSpeed
195 Вызывает GetMoverComponent()->QueueInstantMovementEffect_Internal(Params.TimeStep, JumpMove)
197 Возвращает true
```

<a id="sym-271268"></a>

## UWalkingMode::UWalkingMode

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/WalkingMode.cpp, строка 19 · function

```
UWalkingMode::UWalkingMode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–25

```
20 Инициализирует — : Super(ObjectInitializer)
22 Вызывает SharedSettingsClasses.Add(UCommonLegacyMovementSettings::StaticClass())
24 Вызывает GameplayTags.AddTag(Mover_IsOnGround)
```

<a id="sym-271269"></a>

## UWalkingMode::Activate

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/WalkingMode.cpp, строка 27 · function

```
void UWalkingMode::Activate(const FMoverEventContext & Context,FName PrevModeName,const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,FMoverSyncState * OutSyncState,FMoverAuxStateContext * OutAuxState)
```

AST · строки 27–36

```
29 Вызывает Super::Activate(Context, PrevModeName, SimContext, StartState, OutSyncState, OutAuxState)
32 Если (UMoverBlackboard* SimBlackboard = GetMoverComponent()->GetSimBlackboard_Mutable())
34   Вызывает SimBlackboard->Invalidate(CommonBlackboard::LastFloorResult)
```

<a id="sym-271270"></a>

## UWalkingMode::GenerateMove_Implementation

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/WalkingMode.cpp, строка 38 · function

```
void UWalkingMode::GenerateMove_Implementation(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

AST · строки 38–121

```
40 Объявляет — const UMoverComponent* MoverComp = GetMoverComponent();
41 Объявляет — const FCharacterDefaultInputs* CharacterInputs = StartState.InputCmd.InputCollection.FindDataByType<FCharacterDefaultInputs>();
42 Объявляет — const FMoverDefaultSyncState* StartingSyncState = StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
43 Вызывает check(StartingSyncState)
46 Объявляет — const float DeltaSeconds = TimeStep.StepMs * 0.001f;
47 Объявляет — FFloorCheckResult LastFloorResult;
48 Объявляет — FVector MovementNormal;
50 Объявляет — UMoverBlackboard* SimBlackboard = MoverComp->GetSimBlackboard_Mutable();
51 Объявляет — FVector UpDirection = MoverComp->GetUpDirection();
54 Если (SimBlackboard && SimBlackboard->TryGet(CommonBlackboard::LastFloorResult, LastFloorResult) && LastFloorResult.IsWalkableFloor())
56   Записывает в MovementNormal значение LastFloorResult.HitResult.ImpactNormal
58 Иначе
60   Записывает в MovementNormal значение UpDirection
63 Объявляет — FRotator IntendedOrientation_WorldSpace;
65 Если (!CharacterInputs || CharacterInputs->OrientationIntent.IsNearlyZero())
67   Записывает в IntendedOrientation_WorldSpace значение StartingSyncState->GetOrientation_WorldSpace()
69 Иначе
71   Записывает в IntendedOrientation_WorldSpace значение CharacterInputs->GetOrientationIntentDir_WorldSpace().ToOrientationRotator()
74 Записывает в IntendedOrientation_WorldSpace значение UMovementUtils::ApplyGravityToOrientationIntent(IntendedOrientation_WorldSpace, MoverComp->GetWorldToGravityTransform(), CommonLegacySettings->bShouldRemainVertical)
76 Объявляет — FGroundMoveParams Params;
78 Если (CharacterInputs)
80   Записывает в Params.MoveInputType значение CharacterInputs->GetMoveInputType()
82   Объявляет — const bool bMaintainInputMagnitude = true;
83   Записывает в Params.MoveInput значение UPlanarConstraintUtils::ConstrainDirectionToPlane(MoverComp->GetPlanarConstraint(), CharacterInputs->GetMoveInput_WorldSpace(), bMaintainInputMagnitude)
85 Иначе
87   Записывает в Params.MoveInputType значение EMoveInputType::None
88   Записывает в Params.MoveInput значение FVector::ZeroVector
91 Записывает в Params.OrientationIntent значение IntendedOrientation_WorldSpace
92 Записывает в Params.PriorVelocity значение FVector::VectorPlaneProject(StartingSyncState->GetVelocity_WorldSpace(), MovementNormal)
93 Записывает в Params.PriorOrientation значение StartingSyncState->GetOrientation_WorldSpace()
94 Записывает в Params.GroundNormal значение MovementNormal
95 Записывает в Params.TurningRate значение CommonLegacySettings->TurningRate
96 Записывает в Params.TurningBoost значение CommonLegacySettings->TurningBoost
97 Записывает в Params.MaxSpeed значение CommonLegacySettings->MaxSpeed
98 Записывает в Params.Acceleration значение CommonLegacySettings->Acceleration
99 Записывает в Params.Deceleration значение CommonLegacySettings->Deceleration
100 Записывает в Params.DeltaSeconds значение DeltaSeconds
101 Записывает в Params.WorldToGravityQuat значение MoverComp->GetWorldToGravityTransform()
102 Записывает в Params.UpDirection значение UpDirection
103 Записывает в Params.bUseAccelerationForVelocityMove значение CommonLegacySettings->bUseAccelerationForVelocityMove
105 Если (Params.MoveInput.SizeSquared() > 0.f && !UMovementUtils::IsExceedingMaxSpeed(Params.PriorVelocity, CommonLegacySettings->MaxSpeed))
107   Записывает в Params.Friction значение CommonLegacySettings->GroundFriction
109 Иначе
111   Записывает в Params.Friction значение CommonLegacySettings->bUseSeparateBrakingFriction ? CommonLegacySettings->BrakingFriction : CommonLegacySettings->GroundFriction
112   Обновляет Params.Friction операцией *= с CommonLegacySettings->BrakingFrictionFactor
115 Записывает в OutProposedMove значение UGroundMovementUtils::ComputeControlledGroundMove(Params)
117 Если (TurnGenerator)
119   Записывает в OutProposedMove.AngularVelocityDegrees значение ITurnGeneratorInterface::Execute_GetTurn(TurnGenerator, IntendedOrientation_WorldSpace, StartState, *StartingSyncState, TimeStep, OutProposedMove, SimBlackboard)
```

<a id="sym-271271"></a>

## UWalkingMode::SimulationTick_Implementation

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/WalkingMode.cpp, строка 123 · function

```
void UWalkingMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

AST · строки 123–322

```
125 Объявляет — UMoverComponent* MoverComp = GetMoverComponent();
126 Объявляет — const FMoverTickStartData& StartState = Params.StartState;
127 Объявляет — USceneComponent* UpdatedComponent = Params.MovingComps.UpdatedComponent.Get();
128 Объявляет — FProposedMove ProposedMove = Params.ProposedMove;
130 Если (!UpdatedComponent)
132   Завершает вызов без значения
135 Объявляет — const FCharacterDefaultInputs* CharacterInputs = StartState.InputCmd.InputCollection.FindDataByType<FCharacterDefaultInputs>();
136 Объявляет — const FMoverDefaultSyncState* StartingSyncState = StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
137 Вызывает check(StartingSyncState)
139 Объявляет — FMoverDefaultSyncState& OutputSyncState = OutputState.SyncState.SyncStateCollection.FindOrAddMutableDataByType<FMoverDefaultSyncState>();
141 Объявляет — UMoverBlackboard* SimBlackboard = MoverComp->GetSimBlackboard_Mutable();
143 Объявляет — FRelativeBaseInfo CurrentBaseInfo;
145 Если (StartingSyncState->GetMovementBase() && SimBlackboard->TryGet(CommonBlackboard::LastFoundDynamicMovementBase, CurrentBaseInfo))
147   Если (CurrentBaseInfo.HasRelativeInfo())
149     Записывает в CurrentBaseInfo значение UBasedMovementUtils::ApplyMovementBaseChange(MoverComp, CurrentBaseInfo, CommonLegacySettings->bIgnoreBaseRotation)
150     Вызывает SimBlackboard->Set(CommonBlackboard::LastFoundDynamicMovementBase, CurrentBaseInfo)
154 Объявляет — const float DeltaSeconds = Params.TimeStep.StepMs * 0.001f;
156 Объявляет — const FVector OrigMoveDelta = ProposedMove.LinearVelocity * DeltaSeconds;
158 Объявляет — FMovementRecord MoveRecord;
159 Вызывает MoveRecord.SetDeltaSeconds(DeltaSeconds)
161 Объявляет — FFloorCheckResult CurrentFloor;
163 Объявляет — const FVector UpDirection = MoverComp->GetUpDirection();
164 Объявляет — FMovingComponentSet MovingComponents(MoverComp);
166 Объявляет — FFloorCheckSettings FloorCheckSettings;
167 Записывает в FloorCheckSettings.FloorSweepDistance значение CommonLegacySettings->FloorSweepDistance
168 Записывает в FloorCheckSettings.MaxWalkSlopeCosine значение CommonLegacySettings->MaxWalkSlopeCosine
169 Записывает в FloorCheckSettings.bUseFlatBaseForFloorChecks значение CommonLegacySettings->bUseFlatBaseForFloorChecks
170 Записывает в FloorCheckSettings.PerchRadiusThreshold значение CommonLegacySettings->PerchRadiusThreshold
173 Если (!SimBlackboard->TryGet(CommonBlackboard::LastFloorResult, CurrentFloor))
175   Вызывает UFloorQueryUtils::FindFloor(MovingComponents, FloorCheckSettings, UpdatedComponent->GetComponentLocation(), CurrentFloor)
178 Записывает в OutputSyncState.MoveDirectionIntent значение (ProposedMove.bHasDirIntent ? ProposedMove.DirectionIntent : FVector::ZeroVector)
180 Объявляет — const FRotator StartingOrient = StartingSyncState->GetOrientation_WorldSpace();
181 Объявляет — const FRotator TargetOrient = UMovementUtils::ApplyAngularVelocityToRotator(StartingOrient, ProposedMove.AngularVelocityDegrees, DeltaSeconds);
183 Объявляет — const bool bIsOrientationChanging = !StartingOrient.Equals(TargetOrient);
185 Объявляет — FQuat TargetOrientQuat = TargetOrient.Quaternion();
186 Если (CommonLegacySettings->bShouldRemainVertical)
188   Записывает в TargetOrientQuat значение FRotationMatrix::MakeFromZX(UpDirection, TargetOrientQuat.GetForwardVector()).ToQuat()
191 Объявляет — FHitResult MoveHitResult(1.f);
193 Объявляет — FVector CurMoveDelta = OrigMoveDelta;
195 Объявляет — FOptionalFloorCheckResult StepUpFloorResult;
197 Объявляет — bool bDidAttemptMovement = false;
199 Объявляет — float PercentTimeAppliedSoFar = MoveHitResult.Time;
201 Если (!CurMoveDelta.IsNearlyZero() || bIsOrientationChanging)
204   Записывает в bDidAttemptMovement значение true
205   Объявляет — bool bMoved = UMovementUtils::TrySafeMoveUpdatedComponent(Params.MovingComps, CurMoveDelta, TargetOrientQuat, true, MoveHitResult, ETeleportType::None, MoveRecord);
206   Объявляет — float LastMoveSeconds = DeltaSeconds;
208   Если (MoveHitResult.bStartPenetrating)
213   Иначе
213     Если (MoveHitResult.IsValidBlockingHit())
216       Записывает в PercentTimeAppliedSoFar значение MoveHitResult.Time
219       Если ((MoveHitResult.Time > 0.f) && (MoveHitResult.Normal.Dot(UpDirection) > UE_KINDA_SMALL_NUMBER) && UFloorQueryUtils::IsHitSurfaceWalkable(MoveHitResult, UpDirection, CommonLegacySettings->MaxWalkSlopeCosine))
223         Объявляет — const float PercentTimeRemaining = 1.f - PercentTimeAppliedSoFar;
224         Записывает в CurMoveDelta значение UGroundMovementUtils::ComputeDeflectedMoveOntoRamp(CurMoveDelta * PercentTimeRemaining, UpDirection, MoveHitResult, CommonLegacySettings->MaxWalkSlopeCosine, CurrentFloor.bLineTrace)
225         Вызывает UMovementUtils::TrySafeMoveUpdatedComponent(Params.MovingComps, CurMoveDelta, TargetOrientQuat, true, MoveHitResult, ETeleportType::None, MoveRecord)
226         Записывает в LastMoveSeconds значение PercentTimeRemaining * LastMoveSeconds
228         Объявляет — const float SecondHitPercent = MoveHitResult.Time * PercentTimeRemaining;
229         Записывает в PercentTimeAppliedSoFar значение FMath::Clamp(PercentTimeAppliedSoFar + SecondHitPercent, 0.f, 1.f)
232       Если (MoveHitResult.IsValidBlockingHit())
237         Если (UGroundMovementUtils::CanStepUpOnHitSurface(MoveHitResult))
240           Объявляет — const FVector PreStepUpLocation = UpdatedComponent->GetComponentLocation();
241           Объявляет — const FVector DownwardDir = -MoverComp->GetUpDirection();
244           Объявляет — float StepUpMovePercentage = UGroundMovementUtils::TryMoveToStepUp(Params.MovingComps, DownwardDir, CommonLegacySettings->MaxStepHeight, FloorCheckSettings, OrigMoveDelta * (1.f - PercentTimeAppliedSoFar), MoveHitResult, CurrentFloor, false, &StepUpFloorResult, MoveRecord);
245           Записывает в PercentTimeAppliedSoFar значение FMath::Clamp(PercentTimeAppliedSoFar + (StepUpMovePercentage * (1.f - PercentTimeAppliedSoFar)), 0.f, 1.f)
246           Если (StepUpMovePercentage <= 0)
248             Объявляет — FMoverOnImpactParams ImpactParams(DefaultModeNames::Walking, MoveHitResult, OrigMoveDelta);
249             Вызывает MoverComp->HandleImpact(ImpactParams)
250             Объявляет — float PercentAvailableToSlide = 1.f - PercentTimeAppliedSoFar;
251             Объявляет — float SlideAmount = UGroundMovementUtils::TryWalkToSlideAlongSurface(Params.MovingComps, OrigMoveDelta, PercentAvailableToSlide, TargetOrientQuat, MoveHitResult.Normal, MoveHitResult, true, MoveRecord, CommonLegacySettings->MaxWalkSlopeCosine, CommonLegacySettings->MaxStepHeight);
252             Обновляет PercentTimeAppliedSoFar операцией += с PercentAvailableToSlide * SlideAmount
255         Иначе
255           Если (MoveHitResult.Component.IsValid() && !MoveHitResult.Component.Get()->CanCharacterStepUp(Cast<APawn>(MoveHitResult.GetActor())))
257             Объявляет — FMoverOnImpactParams ImpactParams(DefaultModeNames::Walking, MoveHitResult, OrigMoveDelta);
258             Вызывает MoverComp->HandleImpact(ImpactParams)
259             Объявляет — float PercentAvailableToSlide = 1.f - PercentTimeAppliedSoFar;
260             Объявляет — float SlideAmount = UGroundMovementUtils::TryWalkToSlideAlongSurface(Params.MovingComps, OrigMoveDelta, 1.f - PercentTimeAppliedSoFar, TargetOrientQuat, MoveHitResult.Normal, MoveHitResult, true, MoveRecord, CommonLegacySettings->MaxWalkSlopeCosine, CommonLegacySettings->MaxStepHeight);
261             Обновляет PercentTimeAppliedSoFar операцией += с PercentAvailableToSlide * SlideAmount
267   Вызывает UFloorQueryUtils::FindFloor(MovingComponents, FloorCheckSettings, UpdatedComponent->GetComponentLocation(), CurrentFloor)
269   Если (CurrentFloor.IsWalkableFloor())
271     Вызывает UGroundMovementUtils::TryMoveToAdjustHeightAboveFloor(MoverComp, CurrentFloor, CommonLegacySettings->MaxWalkSlopeCosine, MoveRecord)
274   Если (!CurrentFloor.IsWalkableFloor() && !CurrentFloor.HitResult.bStartPenetrating)
277     Записывает в OutputState.MovementEndState.NextModeName значение CommonLegacySettings->AirMovementModeName
278     Записывает в OutputState.MovementEndState.RemainingMs значение Params.TimeStep.StepMs - (Params.TimeStep.StepMs * PercentTimeAppliedSoFar)
279     Вызывает MoveRecord.SetDeltaSeconds((Params.TimeStep.StepMs - OutputState.MovementEndState.RemainingMs) * 0.001f)
280     Вызывает CaptureFinalState(StartingSyncState, UpdatedComponent, bDidAttemptMovement, CurrentFloor, MoveRecord, Params.TimeStep, ProposedMove.AngularVelocityDegrees, OutputSyncState)
282     Завершает вызов без значения
285 Иначе
288   Если ((FloorCheckPolicy == EStaticFloorCheckPolicy::Always) || (FloorCheckPolicy == EStaticFloorCheckPolicy::OnDynamicBaseOnly && StartingSyncState->GetMovementBase()))
291     Вызывает UFloorQueryUtils::FindFloor(MovingComponents, FloorCheckSettings, UpdatedComponent->GetComponentLocation(), CurrentFloor)
293     Объявляет — FHitResult Hit(CurrentFloor.HitResult);
294     Если (Hit.bStartPenetrating)
298       Записывает в Hit.TraceEnd значение Hit.TraceStart + UpDirection * 2.4
299       Объявляет — FVector RequestedAdjustment = UMovementUtils::ComputePenetrationAdjustment(Hit);
301       Объявляет — const EMoveComponentFlags IncludeBlockingOverlapsWithoutEvents = (MOVECOMP_NeverIgnoreBlockingOverlaps | MOVECOMP_DisableBlockingOverlapDispatch);
302       Объявляет — EMoveComponentFlags MoveComponentFlags = MOVECOMP_NoFlags;
303       Записывает в MoveComponentFlags значение (MoveComponentFlags | IncludeBlockingOverlapsWithoutEvents)
304       Вызывает UMovementUtils::TryMoveToResolvePenetration(Params.MovingComps, MoveComponentFlags, RequestedAdjustment, Hit, UpdatedComponent->GetComponentQuat(), MoveRecord)
307     Если (!CurrentFloor.IsWalkableFloor() && !Hit.bStartPenetrating)
310       Записывает в OutputState.MovementEndState.NextModeName значение CommonLegacySettings->AirMovementModeName
311       Записывает в OutputState.MovementEndState.RemainingMs значение Params.TimeStep.StepMs
312       Вызывает MoveRecord.SetDeltaSeconds((Params.TimeStep.StepMs - OutputState.MovementEndState.RemainingMs) * 0.001f)
313       Вызывает CaptureFinalState(StartingSyncState, UpdatedComponent, bDidAttemptMovement, CurrentFloor, MoveRecord, Params.TimeStep, ProposedMove.AngularVelocityDegrees, OutputSyncState)
315       Завершает вызов без значения
320 Вызывает CaptureFinalState(StartingSyncState, UpdatedComponent, bDidAttemptMovement, CurrentFloor, MoveRecord, Params.TimeStep, ProposedMove.AngularVelocityDegrees, OutputSyncState)
```

<a id="sym-271272"></a>

## UWalkingMode::GetTurnGenerator

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/WalkingMode.cpp, строка 324 · function

```
UObject * UWalkingMode::GetTurnGenerator()
```

AST · строки 324–327

```
326 Возвращает TurnGenerator
```

<a id="sym-271273"></a>

## UWalkingMode::SetTurnGeneratorClass

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/WalkingMode.cpp, строка 329 · function

```
void UWalkingMode::SetTurnGeneratorClass(TSubclassOf<UObject> TurnGeneratorClass)
```

AST · строки 329–339

```
331 Если (TurnGeneratorClass)
333   Записывает в TurnGenerator значение NewObject<UObject>(this, TurnGeneratorClass)
335 Иначе
337   Записывает в TurnGenerator значение nullptr
```

<a id="sym-271274"></a>

## UWalkingMode::OnRegistered

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/WalkingMode.cpp, строка 342 · function

```
void UWalkingMode::OnRegistered(const FName ModeName,const FMoverSimContext & SimContext)
```

AST · строки 342–348

```
344 Вызывает Super::OnRegistered(ModeName, SimContext)
346 Записывает в CommonLegacySettings значение GetMoverComponent()->FindSharedSettings<UCommonLegacyMovementSettings>()
347 Вызывает ensureMsgf(CommonLegacySettings, TEXT("Failed to find instance of CommonLegacyMovementSettings on %s. Movement may not function properly."), *GetPathNameSafe(this))
```

<a id="sym-271275"></a>

## UWalkingMode::OnUnregistered

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/WalkingMode.cpp, строка 350 · function

```
void UWalkingMode::OnUnregistered(const FMoverSimContext & SimContext)
```

AST · строки 350–355

```
352 Записывает в CommonLegacySettings значение nullptr
354 Вызывает Super::OnUnregistered(SimContext)
```

<a id="sym-271276"></a>

## UWalkingMode::CaptureFinalState

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/WalkingMode.cpp, строка 357 · function

```
void UWalkingMode::CaptureFinalState(const FMoverDefaultSyncState * StartingState,USceneComponent * UpdatedComponent,bool bDidAttemptMovement,const FFloorCheckResult & FloorResult,const FMovementRecord & Record,const FMoverTimeStep & TimeStep,const FVector & AngularVelocityDegrees,FMoverDefaultSyncState & OutputSyncState) const
```

AST с фрагментами · строки 357–413

```
359 Объявляет — const UMoverComponent* MoverComp = GetMoverComponent();
360 Объявляет — UMoverBlackboard* SimBlackboard = MoverComp->GetSimBlackboard_Mutable();
362 Объявляет — FRelativeBaseInfo PriorBaseInfo;
363 Объявляет — const bool bHasPriorBaseInfo = SimBlackboard->TryGet(CommonBlackboard::LastFoundDynamicMovementBase, PriorBaseInfo);
365 Объявляет — FRelativeBaseInfo CurrentBaseInfo = UpdateFloorAndBaseInfo(FloorResult, UpdatedComponent->GetComponentLocation());
369 Если (!bDidAttemptMovement && CurrentBaseInfo.HasRelativeInfo() && bHasPriorBaseInfo && PriorBaseInfo.UsesSameBase(CurrentBaseInfo))
372   Записывает в CurrentBaseInfo.ContactLocalPosition значение PriorBaseInfo.ContactLocalPosition
373   Записывает в CurrentBaseInfo.WorldspaceOffsetFromContactPos значение PriorBaseInfo.WorldspaceOffsetFromContactPos
378 Если (CurrentBaseInfo.HasRelativeInfo())
380   Вызывает SimBlackboard->Set(CommonBlackboard::LastFoundDynamicMovementBase, CurrentBaseInfo)
382   Вызывает OutputSyncState.SetTransforms_WorldSpace( UpdatedComponent->GetComponentLocation(), UpdatedComponent->GetComponentRotation(), Record.GetRelevantVelocity(), AngularVelocityDegrees, CurrentBaseInfo.MovementBase.Get(), CurrentBaseInfo.BoneName)
389 Иначе
391   Вызывает SimBlackboard->Invalidate(CommonBlackboard::LastFoundDynamicMovementBase)
393   Объявляет — FVector NewWorldVelocity = Record.GetRelevantVelocity();
396   Если (const UPrimitiveComponent* BaseComp = StartingState->GetMovementBase())
398     Объявляет — FVector DepartingBaseVelocity;
399     Если (UBasedMovementUtils::GetMovementBaseVelocityAtPoint(BaseComp, UpdatedComponent->GetComponentLocation(), OUT DepartingBaseVelocity))
401       Обновляет NewWorldVelocity операцией += с DepartingBaseVelocity
405   Вызывает OutputSyncState.SetTransforms_WorldSpace( UpdatedComponent->GetComponentLocation(), UpdatedComponent->GetComponentRotation(), NewWorldVelocity, AngularVelocityDegrees, nullptr)
412 Записывает в UpdatedComponent->ComponentVelocity значение OutputSyncState.GetVelocity_WorldSpace()
```

<a id="sym-271277"></a>

## UWalkingMode::UpdateFloorAndBaseInfo

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/Modes/WalkingMode.cpp, строка 416 · function

```
FRelativeBaseInfo UWalkingMode::UpdateFloorAndBaseInfo(const FFloorCheckResult & FloorResult,FVector CurrentLocation) const
```

AST · строки 416–431

```
418 Объявляет — FRelativeBaseInfo ReturnBaseInfo;
420 Объявляет — const UMoverComponent* MoverComp = GetMoverComponent();
421 Объявляет — UMoverBlackboard* SimBlackboard = MoverComp->GetSimBlackboard_Mutable();
423 Вызывает SimBlackboard->Set(CommonBlackboard::LastFloorResult, FloorResult)
425 Если (FloorResult.IsWalkableFloor() && UBasedMovementUtils::IsADynamicBase(FloorResult.HitResult.GetComponent()))
427   Вызывает ReturnBaseInfo.SetFromFloorResult(FloorResult, CurrentLocation, MoverComp->GetUpDirection())
430 Возвращает ReturnBaseInfo
```

<a id="sym-271278"></a>

## FStanceModifier::FStanceModifier

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/MovementModifiers/StanceModifier.cpp, строка 17 · function

```
FStanceModifier::FStanceModifier()
```

AST · строки 17–21

```
18 Инициализирует — : ActiveStance(EStanceMode::Crouch)
20 Записывает в DurationMs значение -1.0f
```

<a id="sym-271279"></a>

## FStanceModifier::HasGameplayTag

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/MovementModifiers/StanceModifier.cpp, строка 23 · function

```
bool FStanceModifier::HasGameplayTag(FGameplayTag TagToFind,bool bExactMatch) const
```

AST · строки 23–32

```
26 Если (bExactMatch)
28   Возвращает TagToFind.MatchesTagExact(Mover_IsCrouching)
31 Возвращает TagToFind.MatchesTag(Mover_IsCrouching)
```

<a id="sym-271280"></a>

## FStanceModifier::GetGameplayTags

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/MovementModifiers/StanceModifier.cpp, строка 34 · function

```
void FStanceModifier::GetGameplayTags(FGameplayTagContainer & InOutTags) const
```

Передаёт управление InOutTags.AddTag с аргументами Mover_IsCrouching. Сам вызов записан как отдельная инструкция.

AST · строки 34–38

```
37 Вызывает InOutTags.AddTag(Mover_IsCrouching)
```

<a id="sym-271281"></a>

## FStanceModifier::OnStart

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/MovementModifiers/StanceModifier.cpp, строка 40 · function

```
void FStanceModifier::OnStart(UMoverComponent * MoverComp,const FMoverTimeStep & TimeStep,const FMoverSyncState & SyncState,const FMoverAuxStateContext & AuxState)
```

AST · строки 40–70

```
42 Если (UStanceSettings* StanceSettings = MoverComp->FindSharedSettings_Mutable<UStanceSettings>())
44   Если (const UCapsuleComponent* CapsuleComponent = Cast<UCapsuleComponent>(MoverComp->GetUpdatedComponent()))
46     Объявляет — float OldHalfHeight = CapsuleComponent->GetScaledCapsuleHalfHeight();
47     Объявляет — float NewHalfHeight = 0;
48     Объявляет — float NewEyeHeight = 0;
50     Выбор ветви — switch (ActiveStance)
52       Ветка default
53       Ветка EStanceMode::Crouch
54         Записывает в NewHalfHeight значение StanceSettings->CrouchHalfHeight
55         Записывает в NewEyeHeight значение StanceSettings->CrouchedEyeHeight
56         Выходит из ближайшего цикла или switch — break;
59       Ветка EStanceMode::Prone
60         Вызывает UE_LOGF(LogMover, Warning, "Stance got into prone stance - That stance is not currently implemented.")
62         Записывает в DurationMs значение 0
63         Завершает вызов без значения
66     Вызывает AdjustCapsule(MoverComp, OldHalfHeight, NewHalfHeight, NewEyeHeight)
67     Вызывает ApplyMovementSettings(MoverComp)
```

<a id="sym-271282"></a>

## FStanceModifier::OnEnd

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/MovementModifiers/StanceModifier.cpp, строка 72 · function

```
void FStanceModifier::OnEnd(UMoverComponent * MoverComp,const FMoverTimeStep & TimeStep,const FMoverSyncState & SyncState,const FMoverAuxStateContext & AuxState)
```

AST · строки 72–87

```
74 Объявляет — const AActor* OwnerCDO = Cast<AActor>(MoverComp->GetOwner()->GetClass()->GetDefaultObject());
76 Если (UCapsuleComponent* CapsuleComponent = Cast<UCapsuleComponent>(MoverComp->GetUpdatedComponent()))
78   Если (const UCapsuleComponent* OriginalCapsule = UMovementUtils::GetOriginalComponentType<UCapsuleComponent>(MoverComp->GetOwner()))
80     Если (const APawn* OwnerCDOAsPawn = Cast<APawn>(OwnerCDO))
82       Вызывает AdjustCapsule(MoverComp, CapsuleComponent->GetScaledCapsuleHalfHeight(), OriginalCapsule->GetScaledCapsuleHalfHeight(), OwnerCDOAsPawn->BaseEyeHeight)
83       Вызывает RevertMovementSettings(MoverComp)
```

<a id="sym-271283"></a>

## FStanceModifier::OnPreMovement

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/MovementModifiers/StanceModifier.cpp, строка 89 · function

```
void FStanceModifier::OnPreMovement(UMoverComponent * MoverComp,const FMoverTimeStep & TimeStep)
```

AST · строки 89–99

```
94 Если (ActiveStance == EStanceMode::Prone)
96   Вызывает UE_LOGF(LogMover, Warning, "Stance got into prone stance - That stance is not currently implemented.")
97   Записывает в DurationMs значение 0
```

<a id="sym-271284"></a>

## FStanceModifier::OnPostMovement

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/MovementModifiers/StanceModifier.cpp, строка 101 · function

```
void FStanceModifier::OnPostMovement(UMoverComponent * MoverComp,const FMoverTimeStep & TimeStep,const FMoverSyncState & SyncState,const FMoverAuxStateContext & AuxState)
```

Передаёт управление FMovementModifierBase::OnPostMovement с аргументами MoverComp, TimeStep, SyncState, AuxState. Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает FMovementModifierBase::OnPostMovement(MoverComp, TimeStep, SyncState, AuxState)
```

<a id="sym-271285"></a>

## FStanceModifier::Clone

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/MovementModifiers/StanceModifier.cpp, строка 106 · function

```
FMovementModifierBase * FStanceModifier::Clone() const
```

AST · строки 106–110

```
108 Объявляет — FStanceModifier* CopyPtr = new FStanceModifier(*this);
109 Возвращает CopyPtr
```

<a id="sym-271286"></a>

## FStanceModifier::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/MovementModifiers/StanceModifier.cpp, строка 112 · function

```
void FStanceModifier::NetSerialize(FArchive & Ar)
```

Передаёт управление Super::NetSerialize с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает Super::NetSerialize(Ar)
```

<a id="sym-271287"></a>

## FStanceModifier::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/MovementModifiers/StanceModifier.cpp, строка 117 · function

```
UScriptStruct * FStanceModifier::GetScriptStruct() const
```

Возвращает результат FStanceModifier::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает FStanceModifier::StaticStruct()
```

<a id="sym-271288"></a>

## FStanceModifier::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/MovementModifiers/StanceModifier.cpp, строка 122 · function

```
FString FStanceModifier::ToSimpleString() const
```

AST · строки 122–125

```
124 Возвращает FString::Printf(TEXT("Stance Modifier"))
```

<a id="sym-271289"></a>

## FStanceModifier::AddReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/MovementModifiers/StanceModifier.cpp, строка 127 · function

```
void FStanceModifier::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Super::AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 127–130

```
129 Вызывает Super::AddReferencedObjects(Collector)
```

<a id="sym-271290"></a>

## FStanceModifier::CanExpand

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/MovementModifiers/StanceModifier.cpp, строка 132 · function

```
bool FStanceModifier::CanExpand(const UCharacterMoverComponent * MoverComp) const
```

AST · строки 132–184

```
134 Объявляет — float StandingHalfHeight = 90;
135 Объявляет — float CurrentHalfHeight = 55;
137 Объявляет — USceneComponent* UpdatedComponent = MoverComp->GetUpdatedComponent();
138 Объявляет — UPrimitiveComponent* UpdatedCompAsPrimitive = Cast<UPrimitiveComponent>(UpdatedComponent);
140 Если (const UCapsuleComponent* OriginalCapsule = UMovementUtils::GetOriginalComponentType<UCapsuleComponent>(MoverComp->GetOwner()))
142   Записывает в StandingHalfHeight значение OriginalCapsule->GetScaledCapsuleHalfHeight()
145 Если (UCapsuleComponent* CapsuleComponent = Cast<UCapsuleComponent>(UpdatedComponent))
147   Записывает в CurrentHalfHeight значение CapsuleComponent->GetScaledCapsuleHalfHeight()
150 Объявляет — float HalfHeightDifference = StandingHalfHeight - CurrentHalfHeight;
153 Объявляет — FCollisionQueryParams CapsuleParams(SCENE_QUERY_STAT(CrouchTrace), false, MoverComp->GetOwner());
154 Объявляет — FCollisionResponseParams ResponseParam;
155 Вызывает UMovementUtils::InitCollisionParams(UpdatedCompAsPrimitive, CapsuleParams, ResponseParam)
157 Объявляет — const FMoverDefaultSyncState* SyncState = MoverComp->GetSyncState().SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
159 Объявляет — FVector PawnLocation = SyncState->GetLocation_WorldSpace();
160 Объявляет — FQuat PawnRot = SyncState->GetOrientation_WorldSpace().Quaternion();
161 Объявляет — float PawnRadius = 0.0f;
162 Объявляет — float PawnHalfHeight = 0.0f;
163 Вызывает UpdatedCompAsPrimitive->CalcBoundingCylinder(PawnRadius, PawnHalfHeight)
166 Объявляет — FCollisionShape StandingCapsuleShape = FCollisionShape::MakeCapsule(PawnRadius, StandingHalfHeight);
167 Объявляет — const ECollisionChannel CollisionChannel = UpdatedCompAsPrimitive->GetCollisionObjectType();
168 Объявляет — bool bEncroached = true;
171 Если (!ShouldExpandingMaintainBase(MoverComp))
174   Записывает в bEncroached значение UMovementUtils::OverlapTest(UpdatedComponent, UpdatedCompAsPrimitive, PawnLocation, PawnRot, CollisionChannel, StandingCapsuleShape, MoverComp->GetOwner())
176 Иначе
179   Объявляет — FVector StandingLocation = PawnLocation + (HalfHeightDifference + .01f) * MoverComp->GetUpDirection();
180   Записывает в bEncroached значение UMovementUtils::OverlapTest(UpdatedComponent, UpdatedCompAsPrimitive, StandingLocation, PawnRot, CollisionChannel, StandingCapsuleShape, MoverComp->GetOwner())
183 Возвращает !bEncroached
```

<a id="sym-271291"></a>

## FStanceModifier::ShouldExpandingMaintainBase

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/MovementModifiers/StanceModifier.cpp, строка 186 · function

```
bool FStanceModifier::ShouldExpandingMaintainBase(const UCharacterMoverComponent * MoverComp) const
```

AST · строки 186–194

```
188 Если (MoverComp->IsOnGround())
190   Возвращает true
193 Возвращает false
```

<a id="sym-271292"></a>

## FStanceModifier::AdjustCapsule

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/MovementModifiers/StanceModifier.cpp, строка 196 · function

```
void FStanceModifier::AdjustCapsule(UMoverComponent * MoverComp,float OldHalfHeight,float NewHalfHeight,float NewEyeHeight)
```

AST · строки 196–233

```
198 Объявляет — const float HalfHeightDifference = FMath::Abs(NewHalfHeight - OldHalfHeight);
199 Объявляет — const bool bExpanding = OldHalfHeight < NewHalfHeight;
202 Если (UCapsuleComponent* CapsuleComponent = Cast<UCapsuleComponent>(MoverComp->GetOwner()->FindComponentByClass(UCapsuleComponent::StaticClass())))
204   Если (CapsuleComponent->GetUnscaledCapsuleHalfHeight() == NewHalfHeight)
206     Завершает вызов без значения
209   Вызывает CapsuleComponent->SetCapsuleSize(CapsuleComponent->GetUnscaledCapsuleRadius(), NewHalfHeight, false)
213 Если (APawn* MoverCompOwnerAsPawn = Cast<APawn>(MoverComp->GetOwner()))
215   Записывает в MoverCompOwnerAsPawn->BaseEyeHeight значение NewEyeHeight
218 Объявляет — const FVector CapsuleOffset = MoverComp->GetUpDirection() * (bExpanding ? HalfHeightDifference : -HalfHeightDifference);
220 Объявляет — const FVector VisualOffset = FVector::UpVector * (bExpanding ? -HalfHeightDifference : HalfHeightDifference);
223 Объявляет — TSharedPtr<FTeleportEffect> TeleportEffect = MakeShared<FTeleportEffect>();
224 Записывает в TeleportEffect->TargetLocation значение MoverComp->GetUpdatedComponentTransform().GetLocation() + (CapsuleOffset)
225 Вызывает MoverComp->QueueInstantMovementEffect(TeleportEffect)
228 Объявляет — FTransform MoverVisualComponentOffset = MoverComp->GetBaseVisualComponentTransform();
229 Вызывает MoverVisualComponentOffset.SetLocation(MoverVisualComponentOffset.GetLocation() + VisualOffset)
230 Вызывает MoverComp->SetBaseVisualComponentTransform(MoverVisualComponentOffset)
232 Вызывает MoverComp->GetPrimaryVisualComponent()->SetRelativeLocation(MoverVisualComponentOffset.GetLocation(), false, nullptr, ETeleportType::TeleportPhysics)
```

<a id="sym-271293"></a>

## FStanceModifier::ApplyMovementSettings

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/MovementModifiers/StanceModifier.cpp, строка 235 · function

```
void FStanceModifier::ApplyMovementSettings(UMoverComponent * MoverComp)
```

AST · строки 235–258

```
237 Выбор ветви — switch (ActiveStance)
239   Ветка default
240   Ветка EStanceMode::Crouch
241     Если (UStanceSettings* StanceSettings = MoverComp->FindSharedSettings_Mutable<UStanceSettings>())
244       Если (UCommonLegacyMovementSettings* MovementSettings = MoverComp->FindSharedSettings_Mutable<UCommonLegacyMovementSettings>())
246         Записывает в MovementSettings->Acceleration значение StanceSettings->CrouchingMaxAcceleration
247         Записывает в MovementSettings->MaxSpeed значение StanceSettings->CrouchingMaxSpeed
251     Выходит из ближайшего цикла или switch — break;
254   Ветка EStanceMode::Prone
255     Вызывает UE_LOGF(LogMover, Warning, "Stance got into prone stance - That mode is not currently implemented fully.")
256     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-271294"></a>

## FStanceModifier::RevertMovementSettings

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/MovementModifiers/StanceModifier.cpp, строка 260 · function

```
void FStanceModifier::RevertMovementSettings(UMoverComponent * MoverComp)
```

AST · строки 260–274

```
262 Если (const UMoverComponent* CDOMoverComp = UMovementUtils::GetOriginalComponentType<UMoverComponent>(MoverComp->GetOwner()))
264   Объявляет — const UCommonLegacyMovementSettings* OriginalMovementSettings = CDOMoverComp->FindSharedSettings<UCommonLegacyMovementSettings>();
265   Объявляет — UCommonLegacyMovementSettings* MovementSettings = MoverComp->FindSharedSettings_Mutable<UCommonLegacyMovementSettings>();
268   Если (MovementSettings && OriginalMovementSettings)
270     Записывает в MovementSettings->Acceleration значение OriginalMovementSettings->Acceleration
271     Записывает в MovementSettings->MaxSpeed значение OriginalMovementSettings->MaxSpeed
```

<a id="sym-271295"></a>

## FMoverSimDrivenMontageData::Interpolate

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/MoverMontageSimulationTypes.cpp, строка 8 · function

```
void FMoverSimDrivenMontageData::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

AST · строки 8–53

```
10 Объявляет — const FMoverSimDrivenMontageData& FromData = static_cast<const FMoverSimDrivenMontageData&>(From);
11 Объявляет — const FMoverSimDrivenMontageData& ToData = static_cast<const FMoverSimDrivenMontageData&>(To);
14 Записывает в MontageStates значение ToData.MontageStates
17 Перебор — for (FMoverSimDrivenMontageEntry& Entry : MontageStates)
19   Объявляет — const FMoverSimDrivenMontageEntry* FromEntry = FromData.MontageStates.FindByPredicate( [&](const FMoverSimDrivenMontageEntry& E) { return E.Montage == Entry.Montage; });
22   Если (FromEntry)
24     Записывает в Entry.CurrentPosition значение FMath::Lerp(FromEntry->CurrentPosition, Entry.CurrentPosition, Pct)
28     Объявляет — const float InterpolatedSimTimeMs = FMath::Lerp(FromEntry->FrameSimTimeMs, Entry.FrameSimTimeMs, Pct);
29     Записывает в Entry.bShouldBlendOut значение Entry.BlendOutSimTimeMs >= 0.f && InterpolatedSimTimeMs >= Entry.BlendOutSimTimeMs
30     Записывает в Entry.bIsFinished значение Entry.FinishSimTimeMs >= 0.f && InterpolatedSimTimeMs >= Entry.FinishSimTimeMs
43 Перебор — for (const FMoverSimDrivenMontageEntry& FromEntry : FromData.MontageStates)
45   Объявляет — const bool bPresentInTo = MontageStates.ContainsByPredicate( [&](const FMoverSimDrivenMontageEntry& E) { return E.Montage == FromEntry.Montage; });
48   Если (!bPresentInTo && (FromEntry.bIsFinished || FromEntry.bShouldBlendOut))
50     Вызывает MontageStates.Add(FromEntry)
```

<a id="sym-271296"></a>

## FMoverSimDrivenMontageData::Interpolate::__anon2faa50970102

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/MoverMontageSimulationTypes.cpp, строка 20 · function

```
FMoverSimDrivenMontageData::Interpolate::__anon2faa50970102(const FMoverSimDrivenMontageEntry& E)
```

Лямбда AST · строки 20–20

```
20 Захват лямбды — [&]
20 Возвращает E.Montage == Entry.Montage
```

<a id="sym-271297"></a>

## FMoverSimDrivenMontageData::Interpolate::__anon2faa50970202

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/MoverMontageSimulationTypes.cpp, строка 46 · function

```
FMoverSimDrivenMontageData::Interpolate::__anon2faa50970202(const FMoverSimDrivenMontageEntry& E)
```

Лямбда AST · строки 46–46

```
46 Захват лямбды — [&]
46 Возвращает E.Montage == FromEntry.Montage
```

<a id="sym-271298"></a>

## UNavMoverComponent::UNavMoverComponent

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 14 · function

```
UNavMoverComponent::UNavMoverComponent()
```

AST · строки 14–25

```
15 Инициализирует — : AvoidanceUID(0) , AvoidanceWeight(0.5) , AvoidanceConsiderationRadius(500)
19 Записывает в bWantsInitializeComponent значение true
20 Записывает в bAutoActivate значение true
22 Записывает в AvoidanceGroup.bGroup0 значение true
23 Записывает в GroupsToAvoid.Packed значение 0xFFFFFFFF
24 Записывает в GroupsToIgnore.Packed значение 0
```

<a id="sym-271299"></a>

## UNavMoverComponent::SetAvoidanceGroupMask

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 27 · function

```
void UNavMoverComponent::SetAvoidanceGroupMask(const FNavAvoidanceMask & GroupMask)
```

Передаёт управление SetAvoidanceGroupMask с аргументами GroupMask.Packed. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает SetAvoidanceGroupMask(GroupMask.Packed)
```

<a id="sym-271300"></a>

## UNavMoverComponent::SetGroupsToAvoidMask

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 32 · function

```
void UNavMoverComponent::SetGroupsToAvoidMask(const FNavAvoidanceMask & GroupMask)
```

Передаёт управление SetGroupsToAvoidMask с аргументами GroupMask.Packed. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает SetGroupsToAvoidMask(GroupMask.Packed)
```

<a id="sym-271301"></a>

## UNavMoverComponent::SetGroupsToIgnoreMask

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 37 · function

```
void UNavMoverComponent::SetGroupsToIgnoreMask(const FNavAvoidanceMask & GroupMask)
```

Передаёт управление SetGroupsToIgnoreMask с аргументами GroupMask.Packed. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает SetGroupsToIgnoreMask(GroupMask.Packed)
```

<a id="sym-271302"></a>

## UNavMoverComponent::InitializeComponent

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 42 · function

```
void UNavMoverComponent::InitializeComponent()
```

AST · строки 42–55

```
44 Вызывает Super::InitializeComponent()
46 Если (const AActor* MovementCompOwner = GetOwner())
48   Записывает в MoverComponent значение MovementCompOwner->FindComponentByClass<UMoverComponent>()
51 Если (!MoverComponent.IsValid())
53   Вызывает UE_LOGF(LogMover, Warning, "NavMoverComponent on %ls could not find a valid MoverComponent and will not function properly.", *GetNameSafe(GetOwner()))
```

<a id="sym-271303"></a>

## UNavMoverComponent::BeginPlay

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 57 · function

```
void UNavMoverComponent::BeginPlay()
```

AST · строки 57–69

```
59 Вызывает Super::BeginPlay()
61 Если (MoverComponent.IsValid() && MoverComponent->GetUpdatedComponent())
63   Вызывает UpdateNavAgent(*MoverComponent->GetUpdatedComponent())
65 Иначе
67   Вызывает UpdateNavAgent(*GetOwner())
```

<a id="sym-271304"></a>

## UNavMoverComponent::GetMaxSpeedForNavMovement

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 71 · function

```
float UNavMoverComponent::GetMaxSpeedForNavMovement() const
```

AST · строки 71–84

```
73 Объявляет — float MaxSpeed = 0.0f;
75 Если (MoverComponent.IsValid())
77   Если (const UCommonLegacyMovementSettings* MovementSettings = MoverComponent.Get()->FindSharedSettings_Mutable<UCommonLegacyMovementSettings>())
79     Записывает в MaxSpeed значение MovementSettings->MaxSpeed
83 Возвращает MaxSpeed
```

<a id="sym-271305"></a>

## UNavMoverComponent::StopMovementImmediately

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 86 · function

```
void UNavMoverComponent::StopMovementImmediately()
```

AST · строки 86–96

```
88 Если (MoverComponent.IsValid())
90   Объявляет — TSharedPtr<FApplyVelocityEffect> VelocityEffect = MakeShared<FApplyVelocityEffect>();
91   Вызывает MoverComponent->QueueInstantMovementEffect(VelocityEffect)
94 Записывает в CachedNavMoveInputIntent значение FVector::ZeroVector
95 Записывает в CachedNavMoveInputVelocity значение FVector::ZeroVector
```

<a id="sym-271306"></a>

## UNavMoverComponent::ConsumeNavMovementData

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 98 · function

```
bool UNavMoverComponent::ConsumeNavMovementData(FVector & OutMoveInputIntent,FVector & OutMoveInputVelocity)
```

AST · строки 98–122

```
100 Объявляет — const bool bHasFrameAdvanced = GFrameCounter > GameFrameNavMovementConsumed;
101 Объявляет — const bool bNoNewRequests = GameFrameNavMovementConsumed > GameFrameNavMovementRequested;
102 Объявляет — bool bHasNavMovement = false;
104 Если (bHasFrameAdvanced && bNoNewRequests)
106   Записывает в CachedNavMoveInputIntent значение FVector::ZeroVector
107   Записывает в CachedNavMoveInputVelocity значение FVector::ZeroVector
109 Иначе
111   Записывает в OutMoveInputIntent значение CachedNavMoveInputIntent
112   Записывает в OutMoveInputVelocity значение CachedNavMoveInputVelocity
113   Записывает в bHasNavMovement значение true
115   Вызывает UE_LOGF(LogMover, VeryVerbose, "Applying %ls as NavMoveInputIntent.", *CachedNavMoveInputIntent.ToString())
116   Вызывает UE_LOGF(LogMover, VeryVerbose, "Applying %ls as NavMoveInputVelocity.", *CachedNavMoveInputVelocity.ToString())
119 Записывает в GameFrameNavMovementConsumed значение GFrameCounter
121 Возвращает bHasNavMovement
```

<a id="sym-271307"></a>

## UNavMoverComponent::GetLocation

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 124 · function

```
FVector UNavMoverComponent::GetLocation() const
```

AST · строки 124–135

```
126 Если (MoverComponent.IsValid())
128   Если (const USceneComponent* UpdatedComponent = MoverComponent->GetUpdatedComponent())
130     Возвращает UpdatedComponent->GetComponentLocation()
134 Возвращает FVector(FLT_MAX)
```

<a id="sym-271308"></a>

## UNavMoverComponent::GetFeetLocation

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 137 · function

```
FVector UNavMoverComponent::GetFeetLocation() const
```

AST · строки 137–148

```
139 Если (MoverComponent.IsValid())
141   Если (const USceneComponent* UpdatedComponent = MoverComponent->GetUpdatedComponent())
143     Возвращает UpdatedComponent->GetComponentLocation() - FVector(0,0,UpdatedComponent->Bounds.BoxExtent.Z)
147 Возвращает FNavigationSystem::InvalidLocation
```

<a id="sym-271309"></a>

## UNavMoverComponent::GetFeetLocationAt

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 150 · function

```
FVector UNavMoverComponent::GetFeetLocationAt(FVector ComponentLocation) const
```

AST · строки 150–161

```
152 Если (MoverComponent.IsValid())
154   Если (const USceneComponent* UpdatedComponent = MoverComponent->GetUpdatedComponent())
156     Возвращает ComponentLocation - FVector(0, 0, UpdatedComponent->Bounds.BoxExtent.Z)
160 Возвращает FNavigationSystem::InvalidLocation
```

<a id="sym-271310"></a>

## UNavMoverComponent::GetFeetLocationBased

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 163 · function

```
FBasedPosition UNavMoverComponent::GetFeetLocationBased() const
```

AST · строки 163–193

```
165 Объявляет — FBasedPosition BasedPosition;
166 Если (MoverComponent.IsValid())
168   Объявляет — bool bSetFromMoverBlackboard = false;
169   Если (const UMoverBlackboard* Blackboard = MoverComponent->GetSimBlackboard())
171     Объявляет — FRelativeBaseInfo MovementBaseInfo;
172     Если (Blackboard->TryGet(CommonBlackboard::LastFoundDynamicMovementBase, MovementBaseInfo))
174       Если (MovementBaseInfo.HasRelativeInfo())
176         Записывает в bSetFromMoverBlackboard значение true
177         Записывает в BasedPosition.Base значение MovementBaseInfo.MovementBase->GetOwner()
178         Записывает в BasedPosition.Position значение MovementBaseInfo.ContactLocalPosition
179         Записывает в BasedPosition.CachedBaseLocation значение MovementBaseInfo.Location
180         Записывает в BasedPosition.CachedBaseRotation значение MovementBaseInfo.Rotation.Rotator()
181         Записывает в BasedPosition.CachedTransPosition значение GetFeetLocation()
186   Если (!bSetFromMoverBlackboard)
188     Вызывает BasedPosition.Set(nullptr, GetFeetLocation())
192 Возвращает BasedPosition
```

<a id="sym-271311"></a>

## UNavMoverComponent::UpdateNavAgent

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 195 · function

```
void UNavMoverComponent::UpdateNavAgent(const UObject & ObjectToUpdateFrom)
```

AST · строки 195–216

```
197 Если (!NavMovementProperties.bUpdateNavAgentWithOwnersCollision)
199   Завершает вызов без значения
202 Если (const UCapsuleComponent* CapsuleComponent = Cast<UCapsuleComponent>(&ObjectToUpdateFrom))
204   Записывает в NavAgentProps.AgentRadius значение CapsuleComponent->GetScaledCapsuleRadius()
205   Записывает в NavAgentProps.AgentHeight значение CapsuleComponent->GetScaledCapsuleHalfHeight() * 2.f
205   Операция — ;
207 Иначе
207   Если (const AActor* ObjectAsActor = Cast<AActor>(&ObjectToUpdateFrom))
209     Вызывает ensureMsgf(&ObjectToUpdateFrom == GetOwner(), TEXT("Object passed to UpdateNavAgent should be the owner actor of the Nav Movement Component"))
211     Объявляет — float BoundRadius, BoundHalfHeight;
212     Вызывает ObjectAsActor->GetSimpleCollisionCylinder(BoundRadius, BoundHalfHeight)
213     Записывает в NavAgentProps.AgentRadius значение BoundRadius
214     Записывает в NavAgentProps.AgentHeight значение BoundHalfHeight * 2.f
```

<a id="sym-271312"></a>

## UNavMoverComponent::RequestDirectMove

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 218 · function

```
void UNavMoverComponent::RequestDirectMove(const FVector & MoveVelocity,bool bForceMaxSpeed)
```

AST · строки 218–243

```
220 Если (MoveVelocity.SizeSquared() < UE_KINDA_SMALL_NUMBER)
222   Завершает вызов без значения
225 Записывает в GameFrameNavMovementRequested значение GFrameCounter
227 Если (IsFalling())
229   Объявляет — const FVector FallVelocity = MoveVelocity.GetClampedToMaxSize(GetMaxSpeedForNavMovement());
232   Записывает в CachedNavMoveInputVelocity значение FallVelocity
233   Завершает вызов без значения
236 Записывает в CachedNavMoveInputVelocity значение MoveVelocity
238 Если (IsMovingOnGround())
240   Объявляет — const FPlane MovementPlane(FVector::ZeroVector, FVector::UpVector);
241   Записывает в CachedNavMoveInputVelocity значение UMovementUtils::ConstrainToPlane(CachedNavMoveInputVelocity, MovementPlane, true)
```

<a id="sym-271313"></a>

## UNavMoverComponent::RequestPathMove

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 245 · function

```
void UNavMoverComponent::RequestPathMove(const FVector & MoveInput)
```

AST · строки 245–259

```
247 Объявляет — FVector AdjustedMoveInput(MoveInput);
251 Если (MoveInput.Z != 0.f && (IsMovingOnGround() || IsFalling()))
253   Объявляет — const float Mag = MoveInput.Size();
254   Записывает в AdjustedMoveInput значение MoveInput.GetSafeNormal2D() * Mag
257 Записывает в GameFrameNavMovementRequested значение GFrameCounter
258 Записывает в CachedNavMoveInputIntent значение AdjustedMoveInput.GetSafeNormal()
```

<a id="sym-271314"></a>

## UNavMoverComponent::CanStopPathFollowing

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 261 · function

```
bool UNavMoverComponent::CanStopPathFollowing() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 261–264

```
263 Возвращает true
```

<a id="sym-271315"></a>

## UNavMoverComponent::SetPathFollowingAgent

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 266 · function

```
void UNavMoverComponent::SetPathFollowingAgent(IPathFollowingAgentInterface * InPathFollowingAgent)
```

Выполняет присваивание PathFollowingComp из InPathFollowingAgent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 266–269

```
268 Записывает в PathFollowingComp значение InPathFollowingAgent
```

<a id="sym-271316"></a>

## UNavMoverComponent::GetPathFollowingAgent

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 271 · function

```
IPathFollowingAgentInterface * UNavMoverComponent::GetPathFollowingAgent()
```

Возвращает результат PathFollowingComp.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–274

```
273 Возвращает PathFollowingComp.Get()
```

<a id="sym-271317"></a>

## UNavMoverComponent::GetPathFollowingAgent

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 276 · function

```
const IPathFollowingAgentInterface * UNavMoverComponent::GetPathFollowingAgent() const
```

Возвращает результат PathFollowingComp.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–279

```
278 Возвращает PathFollowingComp.Get()
```

<a id="sym-271318"></a>

## UNavMoverComponent::GetNavAgentPropertiesRef

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 281 · function

```
const FNavAgentProperties & UNavMoverComponent::GetNavAgentPropertiesRef() const
```

Границы Ctags · строки 281–284

```
283 Возвращает NavAgentProps
```

<a id="sym-271319"></a>

## UNavMoverComponent::GetNavAgentPropertiesRef

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 286 · function

```
FNavAgentProperties & UNavMoverComponent::GetNavAgentPropertiesRef()
```

Границы Ctags · строки 286–289

```
288 Возвращает NavAgentProps
```

<a id="sym-271320"></a>

## UNavMoverComponent::ResetMoveState

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 291 · function

```
void UNavMoverComponent::ResetMoveState()
```

Выполняет присваивание MovementState из NavAgentProps. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 291–294

```
293 Записывает в MovementState значение NavAgentProps
```

<a id="sym-271321"></a>

## UNavMoverComponent::CanStartPathFollowing

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 296 · function

```
bool UNavMoverComponent::CanStartPathFollowing() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 296–299

```
298 Возвращает true
```

<a id="sym-271322"></a>

## UNavMoverComponent::IsCrouching

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 301 · function

```
bool UNavMoverComponent::IsCrouching() const
```

AST · строки 301–304

```
303 Возвращает MoverComponent.IsValid() ? MoverComponent->HasGameplayTag(Mover_IsCrouching, true) : false
```

<a id="sym-271323"></a>

## UNavMoverComponent::IsFalling

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 306 · function

```
bool UNavMoverComponent::IsFalling() const
```

AST · строки 306–309

```
308 Возвращает MoverComponent.IsValid() ? MoverComponent->HasGameplayTag(Mover_IsFalling, true) : false
```

<a id="sym-271324"></a>

## UNavMoverComponent::IsMovingOnGround

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 311 · function

```
bool UNavMoverComponent::IsMovingOnGround() const
```

AST · строки 311–314

```
313 Возвращает MoverComponent.IsValid() ? MoverComponent->HasGameplayTag(Mover_IsOnGround, true) : false
```

<a id="sym-271325"></a>

## UNavMoverComponent::IsSwimming

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 316 · function

```
bool UNavMoverComponent::IsSwimming() const
```

AST · строки 316–319

```
318 Возвращает MoverComponent.IsValid() ? MoverComponent->HasGameplayTag(Mover_IsSwimming, true) : false
```

<a id="sym-271326"></a>

## UNavMoverComponent::IsFlying

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 321 · function

```
bool UNavMoverComponent::IsFlying() const
```

AST · строки 321–324

```
323 Возвращает MoverComponent.IsValid() ? MoverComponent->HasGameplayTag(Mover_IsFlying, true) : false
```

<a id="sym-271327"></a>

## UNavMoverComponent::GetSimpleCollisionCylinder

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 326 · function

```
void UNavMoverComponent::GetSimpleCollisionCylinder(float & CollisionRadius,float & CollisionHalfHeight) const
```

AST · строки 326–329

```
328 Вызывает GetOwner()->GetSimpleCollisionCylinder(CollisionRadius, CollisionHalfHeight)
```

<a id="sym-271328"></a>

## UNavMoverComponent::GetSimpleCollisionCylinderExtent

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 331 · function

```
FVector UNavMoverComponent::GetSimpleCollisionCylinderExtent() const
```

AST · строки 331–334

```
333 Возвращает GetOwner()->GetSimpleCollisionCylinderExtent()
```

<a id="sym-271329"></a>

## UNavMoverComponent::GetForwardVector

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 336 · function

```
FVector UNavMoverComponent::GetForwardVector() const
```

AST · строки 336–339

```
338 Возвращает GetOwner()->GetActorForwardVector()
```

<a id="sym-271330"></a>

## UNavMoverComponent::GetVelocityForNavMovement

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 341 · function

```
FVector UNavMoverComponent::GetVelocityForNavMovement() const
```

AST · строки 341–344

```
343 Возвращает MoverComponent.IsValid() ? MoverComponent->GetVelocity() : FVector::ZeroVector
```

<a id="sym-271331"></a>

## UNavMoverComponent::SetRVOAvoidanceUID

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 346 · function

```
void UNavMoverComponent::SetRVOAvoidanceUID(int32 UID)
```

Выполняет присваивание AvoidanceUID из UID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 346–349

```
348 Записывает в AvoidanceUID значение UID
```

<a id="sym-271332"></a>

## UNavMoverComponent::GetRVOAvoidanceUID

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 351 · function

```
int32 UNavMoverComponent::GetRVOAvoidanceUID()
```

AST · строки 351–354

```
353 Возвращает AvoidanceUID
```

<a id="sym-271333"></a>

## UNavMoverComponent::SetRVOAvoidanceWeight

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 356 · function

```
void UNavMoverComponent::SetRVOAvoidanceWeight(float Weight)
```

Выполняет присваивание AvoidanceWeight из Weight. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 356–359

```
358 Записывает в AvoidanceWeight значение Weight
```

<a id="sym-271334"></a>

## UNavMoverComponent::GetRVOAvoidanceWeight

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 361 · function

```
float UNavMoverComponent::GetRVOAvoidanceWeight()
```

AST · строки 361–364

```
363 Возвращает AvoidanceWeight
```

<a id="sym-271335"></a>

## UNavMoverComponent::GetRVOAvoidanceOrigin

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 366 · function

```
FVector UNavMoverComponent::GetRVOAvoidanceOrigin()
```

Возвращает результат GetFeetLocation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–369

```
368 Возвращает GetFeetLocation()
```

<a id="sym-271336"></a>

## UNavMoverComponent::GetRVOAvoidanceRadius

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 371 · function

```
float UNavMoverComponent::GetRVOAvoidanceRadius()
```

AST · строки 371–375

```
373 Объявляет — const UCapsuleComponent* CapsuleComp = Cast<UCapsuleComponent>(GetUpdatedObject());
374 Возвращает CapsuleComp ? CapsuleComp->GetScaledCapsuleRadius() : 0.0f
```

<a id="sym-271337"></a>

## UNavMoverComponent::GetRVOAvoidanceConsiderationRadius

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 377 · function

```
float UNavMoverComponent::GetRVOAvoidanceConsiderationRadius()
```

AST · строки 377–380

```
379 Возвращает AvoidanceConsiderationRadius
```

<a id="sym-271338"></a>

## UNavMoverComponent::GetRVOAvoidanceHeight

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 382 · function

```
float UNavMoverComponent::GetRVOAvoidanceHeight()
```

AST · строки 382–386

```
384 Объявляет — const UCapsuleComponent* CapsuleComp = Cast<UCapsuleComponent>(GetUpdatedObject());
385 Возвращает CapsuleComp ? CapsuleComp->GetScaledCapsuleHalfHeight() : 0.0f
```

<a id="sym-271339"></a>

## UNavMoverComponent::GetVelocityForRVOConsideration

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 388 · function

```
FVector UNavMoverComponent::GetVelocityForRVOConsideration()
```

Возвращает результат GetVelocityForNavMovement без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 388–391

```
390 Возвращает GetVelocityForNavMovement()
```

<a id="sym-271340"></a>

## UNavMoverComponent::SetAvoidanceGroupMask

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 393 · function

```
void UNavMoverComponent::SetAvoidanceGroupMask(int32 GroupFlags)
```

Передаёт управление AvoidanceGroup.SetFlagsDirectly с аргументами GroupFlags. Сам вызов записан как отдельная инструкция.

AST · строки 393–396

```
395 Вызывает AvoidanceGroup.SetFlagsDirectly(GroupFlags)
```

<a id="sym-271341"></a>

## UNavMoverComponent::GetAvoidanceGroupMask

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 398 · function

```
int32 UNavMoverComponent::GetAvoidanceGroupMask()
```

AST · строки 398–401

```
400 Возвращает AvoidanceGroup.Packed
```

<a id="sym-271342"></a>

## UNavMoverComponent::SetGroupsToAvoidMask

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 403 · function

```
void UNavMoverComponent::SetGroupsToAvoidMask(int32 GroupFlags)
```

Передаёт управление GroupsToAvoid.SetFlagsDirectly с аргументами GroupFlags. Сам вызов записан как отдельная инструкция.

AST · строки 403–406

```
405 Вызывает GroupsToAvoid.SetFlagsDirectly(GroupFlags)
```

<a id="sym-271343"></a>

## UNavMoverComponent::GetGroupsToAvoidMask

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 408 · function

```
int32 UNavMoverComponent::GetGroupsToAvoidMask()
```

AST · строки 408–411

```
410 Возвращает GroupsToAvoid.Packed
```

<a id="sym-271344"></a>

## UNavMoverComponent::SetGroupsToIgnoreMask

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 413 · function

```
void UNavMoverComponent::SetGroupsToIgnoreMask(int32 GroupFlags)
```

Передаёт управление GroupsToIgnore.SetFlagsDirectly с аргументами GroupFlags. Сам вызов записан как отдельная инструкция.

AST · строки 413–416

```
415 Вызывает GroupsToIgnore.SetFlagsDirectly(GroupFlags)
```

<a id="sym-271345"></a>

## UNavMoverComponent::GetGroupsToIgnoreMask

Plugins/Experimental/Mover/Source/Mover/Private/DefaultMovementSet/NavMoverComponent.cpp, строка 418 · function

```
int32 UNavMoverComponent::GetGroupsToIgnoreMask()
```

AST · строки 418–421

```
420 Возвращает GroupsToIgnore.Packed
```

<a id="sym-271346"></a>

## FMoverInputContainerDataStruct::Interpolate

Plugins/Experimental/Mover/Source/Mover/Private/InputContainerStruct.cpp, строка 13 · function

```
void FMoverInputContainerDataStruct::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float LerpFactor)
```

AST · строки 13–19

```
15 Объявляет — const FMoverInputContainerDataStruct* FromContainer = static_cast<const FMoverInputContainerDataStruct*>(&From);
16 Объявляет — const FMoverInputContainerDataStruct* ToContainer = static_cast<const FMoverInputContainerDataStruct*>(&To);
18 Вызывает InputCollection.Interpolate(FromContainer->InputCollection, ToContainer->InputCollection, LerpFactor)
```

<a id="sym-271347"></a>

## FMoverInputContainerDataStruct::Clone

Plugins/Experimental/Mover/Source/Mover/Private/InputContainerStruct.cpp, строка 22 · function

```
FMoverDataStructBase * FMoverInputContainerDataStruct::Clone() const
```

AST · строки 22–26

```
24 Объявляет — FMoverInputContainerDataStruct* CopyPtr = new FMoverInputContainerDataStruct(*this);
25 Возвращает CopyPtr
```

<a id="sym-271348"></a>

## FMoverInputContainerDataStruct::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Private/InputContainerStruct.cpp, строка 28 · function

```
bool FMoverInputContainerDataStruct::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 28–44

```
30 Если (!Super::NetSerialize(Ar, Map, bOutSuccess))
32   Записывает в bOutSuccess значение false
33   Возвращает false
36 Если (!InputCollection.NetSerialize(Ar, Map, bOutSuccess))
38   Записывает в bOutSuccess значение false
39   Возвращает false
42 Записывает в bOutSuccess значение true
43 Возвращает true
```

<a id="sym-271349"></a>

## FInstantMovementEffect::Clone

Plugins/Experimental/Mover/Source/Mover/Private/InstantMovementEffect.cpp, строка 7 · function

```
FInstantMovementEffect * FInstantMovementEffect::Clone() const
```

AST · строки 7–12

```
10 Вызывает checkf(false, TEXT("FInstantMovementEffect::Clone() being called erroneously from %s. A FInstantMovementEffect should never be queued directly and Clone should always be overridden in child structs!"), *GetNameSafe(GetScriptStruct()))
11 Возвращает nullptr
```

<a id="sym-271350"></a>

## FInstantMovementEffect::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Private/InstantMovementEffect.cpp, строка 14 · function

```
void FInstantMovementEffect::NetSerialize(FArchive & Ar)
```

AST · строки 14–17

```
15 Пустое тело функции.
```

<a id="sym-271351"></a>

## FInstantMovementEffect::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Private/InstantMovementEffect.cpp, строка 19 · function

```
UScriptStruct * FInstantMovementEffect::GetScriptStruct() const
```

Возвращает результат FInstantMovementEffect::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает FInstantMovementEffect::StaticStruct()
```

<a id="sym-271352"></a>

## FInstantMovementEffect::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Private/InstantMovementEffect.cpp, строка 24 · function

```
FString FInstantMovementEffect::ToSimpleString() const
```

AST · строки 24–27

```
26 Возвращает GetScriptStruct()->GetName()
```

<a id="sym-271353"></a>

## UKinematicActorSimulation::UKinematicActorSimulation

Plugins/Experimental/Mover/Source/Mover/Private/KinematicActorSimulation.cpp, строка 10 · function

```
UKinematicActorSimulation::UKinematicActorSimulation()
```

AST · строки 10–13

```
11 Инициализирует — : UMoverSimulation()
12 Пустое тело функции.
```

<a id="sym-271354"></a>

## UKinematicActorSimulation::BeginDestroy

Plugins/Experimental/Mover/Source/Mover/Private/KinematicActorSimulation.cpp, строка 15 · function

```
void UKinematicActorSimulation::BeginDestroy()
```

AST · строки 15–19

```
17 Вызывает Uninit()
18 Вызывает Super::BeginDestroy()
```

<a id="sym-271355"></a>

## UKinematicActorSimulation::Init

Plugins/Experimental/Mover/Source/Mover/Private/KinematicActorSimulation.cpp, строка 22 · function

```
void UKinematicActorSimulation::Init(const FInitParams & InInitParams)
```

AST · строки 22–47

```
24 Записывает в InitParams значение InInitParams
25 Записывает в MoverComp значение InitParams.MoverComp.Get()
27 Записывает в ModeFSM значение NewObject<UMovementModeStateMachine>(this, TEXT("KinematicActorStateMachine"), RF_Transient)
28 Вызывает ModeFSM->SetSimulation(*this)
30 Вызывает RegisterMovementModes(InitParams.ModesToRegister, InitParams.StartingMovementMode)
31 Вызывает RegisterGlobalTransitions(InitParams.TransitionsToRegister)
34 Если (InitParams.StartingMovementMode != NAME_None)
36   Если (ModeFSM->FindMovementMode(InitParams.StartingMovementMode))
38     Вызывает ModeFSM->SetDefaultMode(InitParams.StartingMovementMode)
39     Вызывает ModeFSM->QueueNextMode(InitParams.StartingMovementMode)
41   Иначе
43     Вызывает UE_LOGF(LogMover, Warning, "Invalid StartingMovementMode '%ls' specified on %ls. Mover actor will not function until something queues a valid mode.", *InitParams.StartingMovementMode.ToString(), *GetNameSafe(GetTypedOuter<AActor>()))
```

<a id="sym-271356"></a>

## UKinematicActorSimulation::Uninit

Plugins/Experimental/Mover/Source/Mover/Private/KinematicActorSimulation.cpp, строка 50 · function

```
void UKinematicActorSimulation::Uninit()
```

AST · строки 50–60

```
52 Если (ModeFSM)
54   Вызывает ModeFSM->ClearAllMovementModes()
55   Вызывает ModeFSM->ClearAllGlobalTransitions()
58 Записывает в MoverComp значение nullptr
59 Записывает в ModeFSM значение nullptr
```

<a id="sym-271357"></a>

## UKinematicActorSimulation::InitializeSimulationState

Plugins/Experimental/Mover/Source/Mover/Private/KinematicActorSimulation.cpp, строка 63 · function

```
void UKinematicActorSimulation::InitializeSimulationState(FMoverSyncState & OutSync,FMoverAuxStateContext & OutAux)
```

AST · строки 63–98

```
65 Вызывает ensureMsgf(IsInGameThread(), TEXT("%hs must only be called on the game thread"), __FUNCTION__)
66 Вызывает check(MoverComp)
69 Записывает в OutSync значение FMoverSyncState()
70 Записывает в OutAux значение FMoverAuxStateContext()
73 Перебор — for (const FMoverDataPersistence& PersistentSyncEntry : MoverComp->PersistentSyncStateDataTypes)
75   Если (PersistentSyncEntry.RequiredType.Get())
77     Вызывает OutSync.SyncStateCollection.FindOrAddDataByType(PersistentSyncEntry.RequiredType)
82 Если (const USceneComponent* UpdatedComponent = MoverComp->GetUpdatedComponent())
84   Если (FMoverDefaultSyncState* MoverState = OutSync.SyncStateCollection.FindMutableDataByType<FMoverDefaultSyncState>())
86     Вызывает MoverState->SetTransforms_WorldSpace( UpdatedComponent->GetComponentLocation(), UpdatedComponent->GetComponentRotation(), UpdatedComponent->GetComponentVelocity(), FVector::ZeroVector)
94 Записывает в OutSync.MovementMode значение InitParams.StartingMovementMode
96 Записывает в LastSyncState значение OutSync
97 Записывает в LastAuxState значение OutAux
```

<a id="sym-271358"></a>

## UKinematicActorSimulation::DoSimulationTick

Plugins/Experimental/Mover/Source/Mover/Private/KinematicActorSimulation.cpp, строка 100 · function

```
void UKinematicActorSimulation::DoSimulationTick(const FMoverTimeStep & InTimeStep,const FMoverTickStartData & StartData,OUT FMoverTickEndData & EndData)
```

AST с фрагментами · строки 100–135

```
105 Объявляет — const bool bIsResimulating = InTimeStep.BaseSimTimeMs <= NewestSimTickTimeStep.BaseSimTimeMs;
107 Объявляет — FMoverTimeStep MoverTimeStep(InTimeStep);
108 Записывает в MoverTimeStep.bIsResimulating значение bIsResimulating
109 Записывает в MoverTimeStep.bIsFirstResimFrame значение bJustStartedResim
110 Записывает в bJustStartedResim значение false
112 Фрагмент с неоднозначным синтаксисом — PrepareStateDataForNewFrame(MoverTimeStep, StartData, OUT EndData)
112 Операция — ;
114 Вызывает CheckForExternalChanges(StartData)
116 Фрагмент с неоднозначным синтаксисом — OnPreSimulationAdvance(MoverTimeStep, StartData, OUT EndData)
116 Операция — ;
120 Фрагмент с неоднозначным синтаксисом — AdvanceSimulation(MoverTimeStep, StartData, OUT EndData)
120 Операция — ;
124 Фрагмент с неоднозначным синтаксисом — OnPostSimulationAdvance(MoverTimeStep, StartData, OUT EndData)
124 Операция — ;
127 Если (MoverTimeStep.ServerFrame > NewestSimTickTimeStep.ServerFrame || MoverTimeStep.BaseSimTimeMs > NewestSimTickTimeStep.BaseSimTimeMs)
129   Записывает в NewestSimTickTimeStep значение MoverTimeStep
132 Записывает в LastSyncState значение EndData.SyncState
133 Записывает в LastAuxState значение EndData.AuxState
```

<a id="sym-271359"></a>

## UKinematicActorSimulation::RollbackToPriorState

Plugins/Experimental/Mover/Source/Mover/Private/KinematicActorSimulation.cpp, строка 137 · function

```
void UKinematicActorSimulation::RollbackToPriorState(const FMoverTimeStep & NewBaseTimeStep,const FMoverSyncState & SyncState,const FMoverAuxStateContext & AuxState)
```

AST · строки 137–158

```
139 Объявляет — const FMoverSyncState& InvalidSyncState = LastSyncState;
140 Объявляет — const FMoverAuxStateContext& InvalidAuxState = LastAuxState;
142 Вызывает ModeFSM->OnSimulationPreRollback(&InvalidSyncState, &SyncState, &InvalidAuxState, &AuxState, NewBaseTimeStep)
144 Вызывает Blackboard->Invalidate(EInvalidationReason::Rollback)
145 Вызывает RollbackBlackboard->BeginRollback(NewBaseTimeStep)
147 Вызывает ModeFSM->OnSimulationRollback(&SyncState, &AuxState, NewBaseTimeStep)
149 Вызывает RollbackBlackboard->EndRollback()
151 Записывает в LastSimTickTimeStep значение NewBaseTimeStep
152 Записывает в LastSyncState значение SyncState
153 Записывает в LastAuxState значение AuxState
155 Записывает в bJustStartedResim значение true
157 Вызывает OnSimulationRolledBack(NewBaseTimeStep, SyncState, AuxState)
```

<a id="sym-271360"></a>

## UKinematicActorSimulation::QueueNextMode

Plugins/Experimental/Mover/Source/Mover/Private/KinematicActorSimulation.cpp, строка 161 · function

```
void UKinematicActorSimulation::QueueNextMode(FModeChangeParams ModeChangeParams)
```

Передаёт управление ModeFSM->QueueNextMode с аргументами ModeChangeParams.DesiredModeName, ModeChangeParams.bShouldReenter. Сам вызов записан как отдельная инструкция.

AST · строки 161–164

```
163 Вызывает ModeFSM->QueueNextMode(ModeChangeParams.DesiredModeName, ModeChangeParams.bShouldReenter)
```

<a id="sym-271361"></a>

## UKinematicActorSimulation::GetNextModeName

Plugins/Experimental/Mover/Source/Mover/Private/KinematicActorSimulation.cpp, строка 166 · function

```
FName UKinematicActorSimulation::GetNextModeName() const
```

AST · строки 166–176

```
168 Объявляет — const FName QueuedModeName = ModeFSM->GetQueuedModeName();
170 Если (QueuedModeName != NAME_None)
172   Возвращает QueuedModeName
175 Возвращает ModeFSM->GetCurrentModeName()
```

<a id="sym-271362"></a>

## UKinematicActorSimulation::HasFeaturesWithTag

Plugins/Experimental/Mover/Source/Mover/Private/KinematicActorSimulation.cpp, строка 178 · function

```
bool UKinematicActorSimulation::HasFeaturesWithTag(FGameplayTag TagToMatch,bool bRequireExactMatch) const
```

Возвращает результат ModeFSM->HasFeaturesWithTag с аргументами TagToMatch, bRequireExactMatch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–181

```
180 Возвращает ModeFSM->HasFeaturesWithTag(TagToMatch, bRequireExactMatch)
```

<a id="sym-271363"></a>

## UKinematicActorSimulation::CancelFeaturesWithTag

Plugins/Experimental/Mover/Source/Mover/Private/KinematicActorSimulation.cpp, строка 183 · function

```
void UKinematicActorSimulation::CancelFeaturesWithTag(FGameplayTag TagToCancel,bool bRequireExactMatch)
```

Передаёт управление ModeFSM->CancelFeaturesWithTag с аргументами TagToCancel, bRequireExactMatch. Сам вызов записан как отдельная инструкция.

AST · строки 183–186

```
185 Вызывает ModeFSM->CancelFeaturesWithTag(TagToCancel, bRequireExactMatch)
```

<a id="sym-271364"></a>

## UKinematicActorSimulation::RegisterMovementMode

Plugins/Experimental/Mover/Source/Mover/Private/KinematicActorSimulation.cpp, строка 188 · function

```
void UKinematicActorSimulation::RegisterMovementMode(FModeRegistrationParams ModeRegisterParams)
```

Передаёт управление ModeFSM->RegisterMovementMode с аргументами ModeRegisterParams.ModeName, ModeRegisterParams.ModeObject, ModeRegisterParams.bIsTheDefaultMode. Сам вызов записан как отдельная инструкция.

AST · строки 188–191

```
190 Вызывает ModeFSM->RegisterMovementMode(ModeRegisterParams.ModeName, ModeRegisterParams.ModeObject, ModeRegisterParams.bIsTheDefaultMode)
```

<a id="sym-271365"></a>

## UKinematicActorSimulation::UnregisterMovementMode

Plugins/Experimental/Mover/Source/Mover/Private/KinematicActorSimulation.cpp, строка 193 · function

```
void UKinematicActorSimulation::UnregisterMovementMode(FModeRegistrationParams ModeRegisterParams)
```

AST · строки 193–203

```
195 Объявляет — FName ModeNameToRemove = ModeRegisterParams.ModeName;
197 Если (ModeFSM->GetCurrentModeName() == ModeNameToRemove)
199   Вызывает UE_LOGF(LogMover, Warning, "The mode being removed (%ls Movement Mode) is the mode this actor (%ls) is currently in. It was removed but may cause issues. Consider waiting to remove the mode or queueing a different valid mode to avoid issues.", *ModeNameToRemove.ToString(), *GetContextNameSafe())
202 Вызывает ModeFSM->UnregisterMovementMode(ModeNameToRemove)
```

<a id="sym-271366"></a>

## UKinematicActorSimulation::FindQueuedModifier

Plugins/Experimental/Mover/Source/Mover/Private/KinematicActorSimulation.cpp, строка 205 · function

```
const FMovementModifierBase * UKinematicActorSimulation::FindQueuedModifier(FMovementModifierHandle ModifierHandle) const
```

Возвращает результат ModeFSM->FindQueuedModifier с аргументами ModifierHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–208

```
207 Возвращает ModeFSM->FindQueuedModifier(ModifierHandle)
```

<a id="sym-271367"></a>

## UKinematicActorSimulation::FindQueuedModifierByType

Plugins/Experimental/Mover/Source/Mover/Private/KinematicActorSimulation.cpp, строка 210 · function

```
const FMovementModifierBase * UKinematicActorSimulation::FindQueuedModifierByType(const UScriptStruct * ModifierType) const
```

Возвращает результат ModeFSM->FindQueuedModifierByType с аргументами ModifierType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–213

```
212 Возвращает ModeFSM->FindQueuedModifierByType(ModifierType)
```

<a id="sym-271368"></a>

## UKinematicActorSimulation::QueueMovementModifier

Plugins/Experimental/Mover/Source/Mover/Private/KinematicActorSimulation.cpp, строка 215 · function

```
FMovementModifierHandle UKinematicActorSimulation::QueueMovementModifier(TSharedPtr<FMovementModifierBase> Modifier)
```

Возвращает результат ModeFSM->QueueMovementModifier с аргументами Modifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–218

```
217 Возвращает ModeFSM->QueueMovementModifier(Modifier)
```

<a id="sym-271369"></a>

## UKinematicActorSimulation::CancelModifierFromHandle

Plugins/Experimental/Mover/Source/Mover/Private/KinematicActorSimulation.cpp, строка 220 · function

```
void UKinematicActorSimulation::CancelModifierFromHandle(FMovementModifierHandle ModifierHandle)
```

Возвращает результат ModeFSM->CancelModifierFromHandle с аргументами ModifierHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–223

```
222 Возвращает ModeFSM->CancelModifierFromHandle(ModifierHandle)
```

<a id="sym-271370"></a>

## UKinematicActorSimulation::RegisterMovementModes

Plugins/Experimental/Mover/Source/Mover/Private/KinematicActorSimulation.cpp, строка 225 · function

```
void UKinematicActorSimulation::RegisterMovementModes(const TMap<FName,TWeakObjectPtr<UBaseMovementMode>> & ModeMap,FName StartingModeName)
```

AST · строки 225–247

```
228 Вызывает ModeFSM->ClearAllMovementModes()
230 Объявляет — FModeRegistrationParams Params;
232 Перебор — for (const TPair<FName, TWeakObjectPtr<UBaseMovementMode>>& Element : ModeMap)
234   Если (Element.Value.Get() == nullptr)
236     Вызывает UE_LOGF(LogMover, Warning, "Invalid Movement Mode type '%ls' detected on %ls. Mover actor will not function correctly.", *Element.Key.ToString(), *GetContextNameSafe())
238     Переходит к следующей итерации — continue;
241   Записывает в Params.ModeName значение Element.Key
242   Записывает в Params.ModeObject значение Element.Value.Get()
243   Записывает в Params.bIsTheDefaultMode значение (StartingModeName == Element.Key)
245   Вызывает RegisterMovementMode(Params)
```

<a id="sym-271371"></a>

## UKinematicActorSimulation::RegisterGlobalTransitions

Plugins/Experimental/Mover/Source/Mover/Private/KinematicActorSimulation.cpp, строка 249 · function

```
void UKinematicActorSimulation::RegisterGlobalTransitions(const TArray<TWeakObjectPtr<UBaseMovementModeTransition>> & Transitions)
```

AST · строки 249–257

```
251 Вызывает ModeFSM->ClearAllGlobalTransitions()
253 Перебор — for (const TWeakObjectPtr<UBaseMovementModeTransition>& Transition : Transitions)
255   Вызывает ModeFSM->RegisterGlobalTransition(Transition.Get())
```

<a id="sym-271372"></a>

## UKinematicActorSimulation::CheckForExternalChanges

Plugins/Experimental/Mover/Source/Mover/Private/KinematicActorSimulation.cpp, строка 259 · function

```
void UKinematicActorSimulation::CheckForExternalChanges(const FMoverTickStartData & SimStartingData)
```

AST · строки 259–302

```
261 Если (!MoverComp || (!MoverComp->bWarnOnExternalMovement && !MoverComp->bAcceptExternalMovement))
263   Завершает вызов без значения
266 Объявляет — const USceneComponent* UpdatedComponent = MoverComp->GetUpdatedComponent();
267 Если (!UpdatedComponent)
269   Завершает вызов без значения
272 Если (const FMoverDefaultSyncState* StartingSyncState = SimStartingData.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>())
274   Если (StartingSyncState->GetMovementBase())
276     Завершает вызов без значения
279   Объявляет — const FTransform& ComponentTransform = UpdatedComponent->GetComponentTransform();
281   Если (!ComponentTransform.GetLocation().Equals(StartingSyncState->GetLocation_WorldSpace()))
283     Если (MoverComp->bWarnOnExternalMovement)
285       Вызывает UE_LOGF(LogMover, Warning, "%ls: Simulation start location (%ls) disagrees with actual component location (%ls). This indicates movement of the component out-of-band with the simulation, and may cause poor quality motion.", *GetContextNameSafe(), *StartingSyncState->GetLocation_WorldSpace().ToCompactString(), *UpdatedComponent->GetComponentLocation().ToCompactString())
291     Если (MoverComp->bAcceptExternalMovement)
293       Объявляет — FMoverDefaultSyncState* MutableSyncState = const_cast<FMoverDefaultSyncState*>(StartingSyncState);
295       Вызывает MutableSyncState->SetTransforms_WorldSpace(ComponentTransform.GetLocation(), ComponentTransform.GetRotation().Rotator(), MutableSyncState->GetVelocity_WorldSpace(), MutableSyncState->GetAngularVelocityDegrees_WorldSpace())
```

<a id="sym-271373"></a>

## UKinematicActorSimulation::PrepareStateDataForNewFrame

Plugins/Experimental/Mover/Source/Mover/Private/KinematicActorSimulation.cpp, строка 304 · function

```
void UKinematicActorSimulation::PrepareStateDataForNewFrame(const FMoverTimeStep & TimeStep,const FMoverTickStartData & StartData,FMoverTickEndData & EndData)
```

AST · строки 304–354

```
306 Записывает в EndData.AuxState значение StartData.AuxState
308 Если (MoverComp)
311   Перебор — for (const FMoverDataPersistence& PersistentSyncEntry : MoverComp->PersistentSyncStateDataTypes)
313     Объявляет — bool bShouldAddDefaultData = true;
315     Если (PersistentSyncEntry.bCopyFromPriorFrame)
317       Если (const FMoverDataStructBase* PriorFrameData = StartData.SyncState.SyncStateCollection.FindDataByType(PersistentSyncEntry.RequiredType))
319         Вызывает EndData.SyncState.SyncStateCollection.AddDataByCopy(PriorFrameData)
320         Записывает в bShouldAddDefaultData значение false
324     Если (bShouldAddDefaultData)
326       Вызывает EndData.SyncState.SyncStateCollection.FindOrAddDataByType(PersistentSyncEntry.RequiredType)
331   Объявляет — const TArray<TSharedPtr<FMoverDataStructBase>>& AllSyncStructs = EndData.SyncState.SyncStateCollection.GetDataArray();
332   Цикл — for (int32 i = AllSyncStructs.Num() - 1; i >= 0; --i)
334     Объявляет — bool bShouldRemoveStructType = true;
336     Объявляет — const UScriptStruct* ScriptStruct = AllSyncStructs[i]->GetScriptStruct();
338     Перебор — for (const FMoverDataPersistence& PersistentSyncEntry : MoverComp->PersistentSyncStateDataTypes)
340       Если (PersistentSyncEntry.RequiredType == ScriptStruct)
342         Записывает в bShouldRemoveStructType значение false
343         Выходит из ближайшего цикла или switch — break;
347     Если (bShouldRemoveStructType)
349       Вызывает EndData.SyncState.SyncStateCollection.RemoveDataByType(ScriptStruct)
```

<a id="sym-271374"></a>

## UKinematicActorSimulation::OnPreSimulationAdvance

Plugins/Experimental/Mover/Source/Mover/Private/KinematicActorSimulation.cpp, строка 370 · function

```
void UKinematicActorSimulation::OnPreSimulationAdvance(const FMoverTimeStep & TimeStep,const FMoverTickStartData & StartData,FMoverTickEndData & EndData)
```

AST · строки 370–379

```
372 Если (FCharacterDefaultInputs* Input = StartData.InputCmd.InputCollection.FindMutableDataByType<FCharacterDefaultInputs>())
374   Если (Input && !Input->SuggestedMovementMode.IsNone())
376     Вызывает ModeFSM->QueueNextMode(Input->SuggestedMovementMode)
```

<a id="sym-271375"></a>

## UKinematicActorSimulation::AdvanceSimulation

Plugins/Experimental/Mover/Source/Mover/Private/KinematicActorSimulation.cpp, строка 381 · function

```
void UKinematicActorSimulation::AdvanceSimulation(const FMoverTimeStep & TimeStep,const FMoverTickStartData & StartData,FMoverTickEndData & EndData)
```

AST с фрагментами · строки 381–410

```
383 Объявляет — USceneComponent* UpdatedComp = MoverComp ? MoverComp->GetUpdatedComponent() : nullptr;
384 Объявляет — UPrimitiveComponent* UpdatedCompAsPrimitive = Cast<UPrimitiveComponent>(UpdatedComp);
386 Объявляет — FMoverSimContext SimContext;
387 Записывает в SimContext.Simulation значение this
388 Записывает в SimContext.Blackboard значение GetRollbackBlackboardSimWrapper()
389 Записывает в SimContext.SimulationOwner значение MoverComp
391 Вызывает RollbackBlackboard->BeginSimulationFrame(TimeStep)
394 Если (IsInGameThread())
397   Объявляет — FScopedMovementUpdate ScopedMovementUpdate(UpdatedComp, EScopedUpdate::DeferredUpdates);
398   Вызывает ModeFSM->OnSimulationTick(UpdatedComp, UpdatedCompAsPrimitive, Blackboard, SimContext, StartData, TimeStep, OUT EndData)
400 Иначе
402   Вызывает ModeFSM->OnSimulationTick(UpdatedComp, UpdatedCompAsPrimitive, Blackboard, SimContext, StartData, TimeStep, OUT EndData)
405 Объявляет — const FName MovementModeAfterTick = ModeFSM->GetCurrentModeName();
406 Записывает в EndData.SyncState.MovementMode значение MovementModeAfterTick
409 Вызывает RollbackBlackboard->EndSimulationFrame()
```

<a id="sym-271376"></a>

## UKinematicActorSimulation::OnPostSimulationAdvance

Plugins/Experimental/Mover/Source/Mover/Private/KinematicActorSimulation.cpp, строка 412 · function

```
void UKinematicActorSimulation::OnPostSimulationAdvance(const FMoverTimeStep & TimeStep,const FMoverTickStartData & StartData,FMoverTickEndData & EndData)
```

AST · строки 412–416

```
413 Пустое тело функции.
```

<a id="sym-271377"></a>

## UKinematicActorSimulation::OnSimulationRolledBack

Plugins/Experimental/Mover/Source/Mover/Private/KinematicActorSimulation.cpp, строка 419 · function

```
void UKinematicActorSimulation::OnSimulationRolledBack(const FMoverTimeStep & NewBaseTimeStep,const FMoverSyncState & SyncState,const FMoverAuxStateContext & AuxState)
```

AST · строки 419–421

```
420 Пустое тело функции.
```

<a id="sym-271378"></a>

## UKinematicActorSimulation::GetContextNameSafe

Plugins/Experimental/Mover/Source/Mover/Private/KinematicActorSimulation.cpp, строка 425 · function

```
FString UKinematicActorSimulation::GetContextNameSafe() const
```

AST · строки 425–433

```
427 Если (MoverComp)
429   Возвращает FString::Printf(TEXT("%s (%s)"), *GetNameSafe(MoverComp->GetOwner()), *StaticEnum<ENetRole>()->GetValueAsString(MoverComp->GetOwnerRole()))
432 Возвращает TEXT("None")
```

<a id="sym-271379"></a>

## FLayeredMoveFinishVelocitySettings::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMove.cpp, строка 13 · function

```
void FLayeredMoveFinishVelocitySettings::NetSerialize(FArchive & Ar)
```

AST · строки 13–33

```
15 Объявляет — uint8 bHasFinishVelocitySettings = Ar.IsSaving() ? 0 : (FinishVelocityMode == ELayeredMoveFinishVelocityMode::MaintainLastRootMotionVelocity);
16 Вызывает Ar.SerializeBits(&bHasFinishVelocitySettings, 1)
18 Если (bHasFinishVelocitySettings)
20   Объявляет — uint8 FinishVelocityModeAsU8 = (uint8)(FinishVelocityMode);
21   Операция — Ar << FinishVelocityModeAsU8
22   Записывает в FinishVelocityMode значение (ELayeredMoveFinishVelocityMode)FinishVelocityModeAsU8
24   Если (FinishVelocityMode == ELayeredMoveFinishVelocityMode::SetVelocity)
26     Операция — Ar << SetVelocity
28   Иначе
28     Если (FinishVelocityMode == ELayeredMoveFinishVelocityMode::ClampVelocity)
30       Операция — Ar << ClampVelocity
```

<a id="sym-271380"></a>

## FLayeredMoveBase::FLayeredMoveBase

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMove.cpp, строка 35 · function

```
FLayeredMoveBase::FLayeredMoveBase()
```

AST · строки 35–41

```
35 Инициализирует — : MixMode(EMoveMixMode::AdditiveVelocity), Priority(0), DurationMs(-1.f), StartSimTimeMs(LayeredMove_InvalidTime)
40 Пустое тело функции.
```

<a id="sym-271381"></a>

## FLayeredMoveBase::StartMove

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMove.cpp, строка 44 · function

```
void FLayeredMoveBase::StartMove(const UMoverComponent * MoverComp,UMoverBlackboard * SimBlackboard,double CurrentSimTimeMs)
```

AST · строки 44–48

```
46 Записывает в StartSimTimeMs значение CurrentSimTimeMs
47 Вызывает OnStart(MoverComp, SimBlackboard)
```

<a id="sym-271382"></a>

## FLayeredMoveBase::StartMove_Async

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMove.cpp, строка 50 · function

```
void FLayeredMoveBase::StartMove_Async(UMoverBlackboard * SimBlackboard,const FMoverTime & SimTime)
```

AST · строки 50–54

```
52 Записывает в StartSimTimeMs значение SimTime.TimeMs
53 Вызывает OnStart_Async(SimBlackboard, SimTime)
```

<a id="sym-271383"></a>

## FLayeredMoveBase::GenerateMove_Async

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMove.cpp, строка 56 · function

```
bool FLayeredMoveBase::GenerateMove_Async(const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,UMoverBlackboard * SimBlackboard,FProposedMove & OutProposedMove)
```

AST · строки 56–60

```
58 Вызывает ensureMsgf(false, TEXT("GenerateMove_Async is not implemented"))
59 Возвращает false
```

<a id="sym-271384"></a>

## FLayeredMoveBase::IsFinished

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMove.cpp, строка 62 · function

```
bool FLayeredMoveBase::IsFinished(double CurrentSimTimeMs) const
```

AST · строки 62–69

```
64 Объявляет — const bool bHasStarted = (StartSimTimeMs >= 0.0);
65 Объявляет — const bool bTimeExpired = bHasStarted && (DurationMs > 0.f) && (StartSimTimeMs + DurationMs <= CurrentSimTimeMs);
66 Объявляет — const bool bDidTickOnceAndExpire = bHasStarted && (DurationMs == 0.f);
68 Возвращает bTimeExpired || bDidTickOnceAndExpire
```

<a id="sym-271385"></a>

## FLayeredMoveBase::EndMove

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMove.cpp, строка 71 · function

```
void FLayeredMoveBase::EndMove(const UMoverComponent * MoverComp,UMoverBlackboard * SimBlackboard,double CurrentSimTimeMs)
```

Передаёт управление OnEnd с аргументами MoverComp, SimBlackboard, CurrentSimTimeMs. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает OnEnd(MoverComp, SimBlackboard, CurrentSimTimeMs)
```

<a id="sym-271386"></a>

## FLayeredMoveBase::EndMove_Async

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMove.cpp, строка 76 · function

```
void FLayeredMoveBase::EndMove_Async(UMoverBlackboard * SimBlackboard,double CurrentSimTimeMs)
```

Передаёт управление OnEnd_Async с аргументами SimBlackboard, CurrentSimTimeMs. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает OnEnd_Async(SimBlackboard, CurrentSimTimeMs)
```

<a id="sym-271387"></a>

## FLayeredMoveBase::Clone

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMove.cpp, строка 81 · function

```
FLayeredMoveBase * FLayeredMoveBase::Clone() const
```

AST · строки 81–86

```
84 Вызывает checkf(false, TEXT("FLayeredMoveBase::Clone() being called erroneously from %s. A FLayeredMoveBase should never be queued directly and Clone should always be overridden in child structs!"), *GetNameSafe(GetScriptStruct()))
85 Возвращает nullptr
```

<a id="sym-271388"></a>

## FLayeredMoveBase::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMove.cpp, строка 89 · function

```
void FLayeredMoveBase::NetSerialize(FArchive & Ar)
```

AST · строки 89–106

```
91 Объявляет — uint8 MixModeAsU8 = (uint8)MixMode;
92 Операция — Ar << MixModeAsU8
93 Записывает в MixMode значение (EMoveMixMode)MixModeAsU8
95 Объявляет — uint8 bHasDefaultPriority = Priority == 0;
96 Вызывает Ar.SerializeBits(&bHasDefaultPriority, 1)
97 Если (!bHasDefaultPriority)
99   Операция — Ar << Priority
102 Операция — Ar << DurationMs
103 Операция — Ar << StartSimTimeMs
105 Вызывает FinishVelocitySettings.NetSerialize(Ar)
```

<a id="sym-271389"></a>

## FLayeredMoveBase::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMove.cpp, строка 109 · function

```
UScriptStruct * FLayeredMoveBase::GetScriptStruct() const
```

Возвращает результат FLayeredMoveBase::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает FLayeredMoveBase::StaticStruct()
```

<a id="sym-271390"></a>

## FLayeredMoveBase::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMove.cpp, строка 115 · function

```
FString FLayeredMoveBase::ToSimpleString() const
```

AST · строки 115–118

```
117 Возвращает GetScriptStruct()->GetName()
```

<a id="sym-271391"></a>

## FLayeredMoveGroup::FLayeredMoveGroup

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMove.cpp, строка 121 · function

```
FLayeredMoveGroup::FLayeredMoveGroup()
```

AST · строки 121–126

```
122 Инициализирует — : ResidualVelocity(FVector::Zero()) , ResidualClamping(-1.f) , bApplyResidualVelocity(false)
125 Пустое тело функции.
```

<a id="sym-271392"></a>

## FLayeredMoveGroup::QueueLayeredMove

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMove.cpp, строка 129 · function

```
void FLayeredMoveGroup::QueueLayeredMove(TSharedPtr<FLayeredMoveBase> Move)
```

AST · строки 129–136

```
131 Если (ensure(Move.IsValid()))
133   Вызывает QueuedLayeredMoves.Add(Move)
134   Вызывает UE_LOGF(LogMover, VeryVerbose, "LayeredMove queued move (%ls)", *Move->ToSimpleString())
```

<a id="sym-271393"></a>

## FLayeredMoveGroup::CancelMovesByTag

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMove.cpp, строка 138 · function

```
void FLayeredMoveGroup::CancelMovesByTag(FGameplayTag Tag,bool bRequireExactMatch)
```

AST · строки 138–148

```
141 Вызывает QueuedLayeredMoves.RemoveAll([Tag, bRequireExactMatch](const TSharedPtr<FLayeredMoveBase>& Move) { return (Move.IsValid() && Move->HasGameplayTag(Tag, bRequireExactMatch)); })
147 Вызывает TagCancellationRequests.Add(TPair<FGameplayTag, bool>(Tag, bRequireExactMatch))
```

<a id="sym-271394"></a>

## FLayeredMoveGroup::CancelMovesByTag::__anonceff1c7b0102

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMove.cpp, строка 142 · function

```
FLayeredMoveGroup::CancelMovesByTag::__anonceff1c7b0102(const TSharedPtr<FLayeredMoveBase>& Move)
```

Лямбда AST · строки 142–144

```
141 Захват лямбды — [Tag, bRequireExactMatch]
143 Возвращает (Move.IsValid() && Move->HasGameplayTag(Tag, bRequireExactMatch))
```

<a id="sym-271395"></a>

## FLayeredMoveGroup::GenerateActiveMoves

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMove.cpp, строка 150 · function

```
TArray<TSharedPtr<FLayeredMoveBase>> FLayeredMoveGroup::GenerateActiveMoves(const FMoverTimeStep & TimeStep,const UMoverComponent * MoverComp,UMoverBlackboard * SimBlackboard)
```

AST · строки 150–154

```
152 Вызывает FlushMoveArrays(MoverComp, SimBlackboard, TimeStep.ToStartTime(), /* bIsAsync = */ false)
153 Возвращает ActiveLayeredMoves
```

<a id="sym-271396"></a>

## FLayeredMoveGroup::GenerateActiveMoves_Async

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMove.cpp, строка 156 · function

```
TArray<TSharedPtr<FLayeredMoveBase>> FLayeredMoveGroup::GenerateActiveMoves_Async(const FMoverTimeStep & TimeStep,UMoverBlackboard * SimBlackboard)
```

AST · строки 156–160

```
158 Вызывает FlushMoveArrays(nullptr, SimBlackboard, TimeStep.ToStartTime(), /* bIsAsync = */ true)
159 Возвращает ActiveLayeredMoves
```

<a id="sym-271397"></a>

## FLayeredMoveGroup::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMove.cpp, строка 162 · function

```
void FLayeredMoveGroup::NetSerialize(FArchive & Ar,uint8 MaxNumMovesToSerialize)
```

AST · строки 162–169

```
165 Объявляет — const uint8 NumActiveMovesToSerialize = FMath::Min<int32>(ActiveLayeredMoves.Num(), MaxNumMovesToSerialize);
166 Объявляет — const uint8 NumQueuedMovesToSerialize = NumActiveMovesToSerialize < MaxNumMovesToSerialize ? MaxNumMovesToSerialize - NumActiveMovesToSerialize : 0;
167 Вызывает NetSerializeLayeredMovesArray(Ar, ActiveLayeredMoves, NumActiveMovesToSerialize)
168 Вызывает NetSerializeLayeredMovesArray(Ar, QueuedLayeredMoves, NumQueuedMovesToSerialize)
```

<a id="sym-271398"></a>

## CopyLayeredMoveArray

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMove.cpp, строка 172 · function

```
void CopyLayeredMoveArray(TArray<TSharedPtr<FLayeredMoveBase>> & Dest,const TArray<TSharedPtr<FLayeredMoveBase>> & Src)
```

AST · строки 172–222

```
174 Объявляет — bool bCanCopyInPlace = (UE::Mover::DisableDataCopyInPlace == 0 && Dest.Num() == Src.Num());
175 Если (bCanCopyInPlace)
178   Цикл — for (int32 i = 0; i < Dest.Num(); ++i)
180     Если (FLayeredMoveBase* SrcData = Src[i].Get())
182       Объявляет — FLayeredMoveBase* DestData = Dest[i].Get();
183       Объявляет — UScriptStruct* SourceStruct = SrcData->GetScriptStruct();
185       Если (DestData && SourceStruct == DestData->GetScriptStruct())
188         Вызывает SourceStruct->CopyScriptStruct(DestData, SrcData, 1)
190       Иначе
193         Записывает в Dest[i] значение TSharedPtr<FLayeredMoveBase>(SrcData->Clone())
196     Иначе
199       Записывает в bCanCopyInPlace значение false
200       Выходит из ближайшего цикла или switch — break;
205 Если (!bCanCopyInPlace)
208   Вызывает Dest.Empty(Src.Num())
209   Цикл — for (int i = 0; i < Src.Num(); ++i)
211     Если (Src[i].IsValid())
213       Объявляет — FLayeredMoveBase* CopyOfSourcePtr = Src[i]->Clone();
214       Вызывает Dest.Add(TSharedPtr<FLayeredMoveBase>(CopyOfSourcePtr))
216     Иначе
218       Вызывает UE_LOGF(LogMover, Warning, "CopyLayeredMoveArray trying to copy invalid Other Layered Move")
```

<a id="sym-271399"></a>

## FLayeredMoveGroup::operator =

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMove.cpp, строка 225 · function

```
FLayeredMoveGroup & FLayeredMoveGroup::operator =(const FLayeredMoveGroup & Other)
```

Границы Ctags · строки 225–237

```
228 Если (this != &Other)
230   Вызывает CopyLayeredMoveArray(ActiveLayeredMoves, Other.ActiveLayeredMoves)
231   Вызывает CopyLayeredMoveArray(QueuedLayeredMoves, Other.QueuedLayeredMoves)
233   Записывает в TagCancellationRequests значение Other.TagCancellationRequests
236 Возвращает *this
```

<a id="sym-271400"></a>

## FLayeredMoveGroup::operator ==

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMove.cpp, строка 239 · function

```
bool FLayeredMoveGroup::operator ==(const FLayeredMoveGroup & Other) const
```

AST · строки 239–289

```
242 Если (ActiveLayeredMoves.Num() != Other.ActiveLayeredMoves.Num())
244   Возвращает false
246 Если (QueuedLayeredMoves.Num() != Other.QueuedLayeredMoves.Num())
248   Возвращает false
252 Цикл — for (int32 i = 0; i < ActiveLayeredMoves.Num(); ++i)
254   Если (ActiveLayeredMoves[i].IsValid() == Other.ActiveLayeredMoves[i].IsValid())
256     Если (ActiveLayeredMoves[i].IsValid())
265   Иначе
267     Возвращает false
270 Цикл — for (int32 i = 0; i < QueuedLayeredMoves.Num(); ++i)
272   Если (QueuedLayeredMoves[i].IsValid() == Other.QueuedLayeredMoves[i].IsValid())
274     Если (QueuedLayeredMoves[i].IsValid())
283   Иначе
285     Возвращает false
288 Возвращает true
```

<a id="sym-271401"></a>

## FLayeredMoveGroup::operator !=

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMove.cpp, строка 291 · function

```
bool FLayeredMoveGroup::operator !=(const FLayeredMoveGroup & Other) const
```

AST · строки 291–294

```
293 Возвращает !(FLayeredMoveGroup::operator==(Other))
```

<a id="sym-271402"></a>

## FLayeredMoveGroup::HasSameContents

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMove.cpp, строка 296 · function

```
bool FLayeredMoveGroup::HasSameContents(const FLayeredMoveGroup & Other) const
```

AST · строки 296–322

```
299 Если (ActiveLayeredMoves.Num() != Other.ActiveLayeredMoves.Num() || QueuedLayeredMoves.Num() != Other.QueuedLayeredMoves.Num())
302   Возвращает false
305 Цикл — for (int32 i = 0; i < ActiveLayeredMoves.Num(); ++i)
307   Если (ActiveLayeredMoves[i]->GetScriptStruct() != Other.ActiveLayeredMoves[i]->GetScriptStruct())
309     Возвращает false
313 Цикл — for (int32 i = 0; i < QueuedLayeredMoves.Num(); ++i)
315   Если (QueuedLayeredMoves[i]->GetScriptStruct() != Other.QueuedLayeredMoves[i]->GetScriptStruct())
317     Возвращает false
321 Возвращает true
```

<a id="sym-271403"></a>

## FLayeredMoveGroup::AddStructReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMove.cpp, строка 325 · function

```
void FLayeredMoveGroup::AddStructReferencedObjects(FReferenceCollector & Collector) const
```

AST · строки 325–342

```
327 Перебор — for (const TSharedPtr<FLayeredMoveBase>& LayeredMove : ActiveLayeredMoves)
329   Если (LayeredMove.IsValid())
331     Вызывает LayeredMove->AddReferencedObjects(Collector)
335 Перебор — for (const TSharedPtr<FLayeredMoveBase>& LayeredMove : QueuedLayeredMoves)
337   Если (LayeredMove.IsValid())
339     Вызывает LayeredMove->AddReferencedObjects(Collector)
```

<a id="sym-271404"></a>

## FLayeredMoveGroup::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMove.cpp, строка 344 · function

```
FString FLayeredMoveGroup::ToSimpleString() const
```

AST · строки 344–347

```
346 Возвращает FString::Printf(TEXT("FLayeredMoveGroup. Active: %i Queued: %i"), ActiveLayeredMoves.Num(), QueuedLayeredMoves.Num())
```

<a id="sym-271405"></a>

## FLayeredMoveGroup::FindActiveMove

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMove.cpp, строка 349 · function

```
const FLayeredMoveBase * FLayeredMoveGroup::FindActiveMove(const UScriptStruct * LayeredMoveStructType) const
```

AST · строки 349–359

```
351 Перебор — for (const TSharedPtr<FLayeredMoveBase>& ActiveMove : ActiveLayeredMoves)
353   Если (ActiveMove && ActiveMove->GetScriptStruct()->IsChildOf(LayeredMoveStructType))
355     Возвращает ActiveMove.Get()
358 Возвращает nullptr
```

<a id="sym-271406"></a>

## FLayeredMoveGroup::FindQueuedMove

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMove.cpp, строка 361 · function

```
const FLayeredMoveBase * FLayeredMoveGroup::FindQueuedMove(const UScriptStruct * LayeredMoveStructType) const
```

AST · строки 361–371

```
363 Перебор — for (const TSharedPtr<FLayeredMoveBase>& QueuedMove : QueuedLayeredMoves)
365   Если (QueuedMove && QueuedMove->GetScriptStruct()->IsChildOf(LayeredMoveStructType))
367     Возвращает QueuedMove.Get()
370 Возвращает nullptr
```

<a id="sym-271407"></a>

## FLayeredMoveGroup::FlushMoveArrays

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMove.cpp, строка 373 · function

```
void FLayeredMoveGroup::FlushMoveArrays(const UMoverComponent * MoverComp,UMoverBlackboard * SimBlackboard,const FMoverTime & SimTime,bool bIsAsync)
```

AST · строки 373–461

```
375 Если (bIsAsync)
377   Вызывает ensureMsgf(MoverComp == nullptr, TEXT("In async mode, no mover Component should be passed in as argument in FLayeredMoveGroup::FlushMoveArrays"))
378   Записывает в MoverComp значение nullptr
381 Объявляет — const double CurrentSimTimeMs = SimTime.TimeMs;
383 Объявляет — bool bResidualVelocityOverridden = false;
384 Объявляет — bool bClampVelocityOverridden = false;
388 Перебор — for (TPair<FGameplayTag, bool> CancelRequest : TagCancellationRequests)
390   Объявляет — const FGameplayTag TagToMatch = CancelRequest.Key;
391   Объявляет — const bool bRequireExactMatch = CancelRequest.Value;
394   Вызывает ActiveLayeredMoves.RemoveAll([MoverComp, SimBlackboard, CurrentSimTimeMs, &bResidualVelocityOverridden, &bClampVelocityOverridden, bIsAsync, TagToMatch, bRequireExactMatch, this] (const TSharedPtr<FLayeredMoveBase>& Move) { if (Move.IsValid() && Move->HasGameplayTag(TagToMatch, bRequireExactMatch)) { GatherResidualVelocitySettings(Move, bResidualVelocityOverridden, bClampVelocityOverridden); if (bIsAsync) { Move->EndMove_Async(SimBlackboard, CurrentSimTimeMs); } else { Move->EndMove(MoverComp, SimBlackboard, CurrentSimTimeMs); } return true; } return false; })
414 Вызывает TagCancellationRequests.Empty()
419 Вызывает ActiveLayeredMoves.RemoveAll([MoverComp, SimBlackboard, CurrentSimTimeMs, &bResidualVelocityOverridden, &bClampVelocityOverridden, bIsAsync, this] (const TSharedPtr<FLayeredMoveBase>& Move) { if (Move.IsValid()) { if (Move->IsFinished(CurrentSimTimeMs)) { GatherResidualVelocitySettings(Move, bResidualVelocityOverridden, bClampVelocityOverridden); if (bIsAsync) { Move->EndMove_Async(SimBlackboard, CurrentSimTimeMs); } else { Move->EndMove(MoverComp, SimBlackboard, CurrentSimTimeMs); } return true; } } else { return true; } return false; })
447 Перебор — for (TSharedPtr<FLayeredMoveBase>& QueuedMove : QueuedLayeredMoves)
449   Вызывает ActiveLayeredMoves.Add(QueuedMove)
450   Если (bIsAsync)
452     Вызывает QueuedMove->StartMove_Async(SimBlackboard, SimTime)
454   Иначе
456     Вызывает QueuedMove->StartMove(MoverComp, SimBlackboard, CurrentSimTimeMs)
460 Вызывает QueuedLayeredMoves.Empty()
```

<a id="sym-271408"></a>

## FLayeredMoveGroup::FlushMoveArrays::__anonceff1c7b0202

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMove.cpp, строка 395 · function

```
FLayeredMoveGroup::FlushMoveArrays::__anonceff1c7b0202(const TSharedPtr<FLayeredMoveBase>& Move)
```

Лямбда AST · строки 395–411

```
394 Захват лямбды — [MoverComp, SimBlackboard, CurrentSimTimeMs, &bResidualVelocityOverridden, &bClampVelocityOverridden, bIsAsync, TagToMatch, bRequireExactMatch, this]
396 Если (Move.IsValid() && Move->HasGameplayTag(TagToMatch, bRequireExactMatch))
398   Вызывает GatherResidualVelocitySettings(Move, bResidualVelocityOverridden, bClampVelocityOverridden)
399   Если (bIsAsync)
401     Вызывает Move->EndMove_Async(SimBlackboard, CurrentSimTimeMs)
403   Иначе
405     Вызывает Move->EndMove(MoverComp, SimBlackboard, CurrentSimTimeMs)
407   Возвращает true
410 Возвращает false
```

<a id="sym-271409"></a>

## FLayeredMoveGroup::FlushMoveArrays::__anonceff1c7b0302

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMove.cpp, строка 421 · function

```
FLayeredMoveGroup::FlushMoveArrays::__anonceff1c7b0302(const TSharedPtr<FLayeredMoveBase>& Move)
```

Лямбда AST · строки 421–444

```
419 Захват лямбды — [MoverComp, SimBlackboard, CurrentSimTimeMs, &bResidualVelocityOverridden, &bClampVelocityOverridden, bIsAsync, this]
422 Если (Move.IsValid())
424   Если (Move->IsFinished(CurrentSimTimeMs))
426     Вызывает GatherResidualVelocitySettings(Move, bResidualVelocityOverridden, bClampVelocityOverridden)
427     Если (bIsAsync)
429       Вызывает Move->EndMove_Async(SimBlackboard, CurrentSimTimeMs)
431     Иначе
433       Вызывает Move->EndMove(MoverComp, SimBlackboard, CurrentSimTimeMs)
435     Возвращает true
438 Иначе
440   Возвращает true
443 Возвращает false
```

<a id="sym-271410"></a>

## FLayeredMoveGroup::GatherResidualVelocitySettings

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMove.cpp, строка 463 · function

```
void FLayeredMoveGroup::GatherResidualVelocitySettings(const TSharedPtr<FLayeredMoveBase> & Move,bool & bResidualVelocityOverridden,bool & bClampVelocityOverridden)
```

AST · строки 463–536

```
465 Если (Move->FinishVelocitySettings.FinishVelocityMode == ELayeredMoveFinishVelocityMode::SetVelocity)
467   Если (Move->MixMode == EMoveMixMode::OverrideVelocity)
469     Если (bResidualVelocityOverridden)
471       Вызывает UE_LOGF(LogMover, Log, "Multiple LayeredMove residual settings have a MixMode that overrides. Only one will take effect.")
474     Записывает в bResidualVelocityOverridden значение true
475     Записывает в ResidualVelocity значение Move->FinishVelocitySettings.SetVelocity
477   Иначе
477     Если (Move->MixMode == EMoveMixMode::AdditiveVelocity && !bResidualVelocityOverridden)
479       Обновляет ResidualVelocity операцией += с Move->FinishVelocitySettings.SetVelocity
481     Иначе
481       Если (Move->MixMode == EMoveMixMode::OverrideAll)
483         Если (bResidualVelocityOverridden)
485           Вызывает UE_LOGF(LogMover, Log, "Multiple LayeredMove residual settings have a MixMode that overrides. Only one will take effect.")
488         Записывает в bResidualVelocityOverridden значение true
489         Записывает в ResidualVelocity значение Move->FinishVelocitySettings.SetVelocity
491       Иначе
493         Вызывает check(0)
495   Записывает в bApplyResidualVelocity значение true
497 Иначе
497   Если (Move->FinishVelocitySettings.FinishVelocityMode == ELayeredMoveFinishVelocityMode::ClampVelocity)
499     Если (Move->MixMode == EMoveMixMode::OverrideVelocity)
501       Если (bClampVelocityOverridden)
503         Вызывает UE_LOGF(LogMover, Log, "Multiple LayeredMove residual settings have a MixMode that overrides. Only one will take effect.")
506       Записывает в bClampVelocityOverridden значение true
507       Записывает в ResidualClamping значение Move->FinishVelocitySettings.ClampVelocity
509     Иначе
509       Если (Move->MixMode == EMoveMixMode::AdditiveVelocity && !bClampVelocityOverridden)
511         Если (ResidualClamping < 0)
513           Записывает в ResidualClamping значение Move->FinishVelocitySettings.ClampVelocity
516         Иначе
516           Если (ResidualClamping > Move->FinishVelocitySettings.ClampVelocity)
518             Записывает в ResidualClamping значение Move->FinishVelocitySettings.ClampVelocity
521       Иначе
521         Если (Move->MixMode == EMoveMixMode::OverrideAll)
523           Если (bClampVelocityOverridden)
525             Вызывает UE_LOGF(LogMover, Log, "Multiple LayeredMove residual settings have a MixMode that overrides. Only one will take effect.")
528           Записывает в bClampVelocityOverridden значение true
529           Записывает в ResidualClamping значение Move->FinishVelocitySettings.ClampVelocity
531         Иначе
533           Вызывает check(0)
```

<a id="sym-271411"></a>

## FLayeredMoveDeleter::operator ()

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMove.cpp, строка 540 · function

```
void FLayeredMoveDeleter::operator ()(FLayeredMoveBase * Object) const
```

AST · строки 540–547

```
542 Вызывает check(Object)
543 Объявляет — UScriptStruct* ScriptStruct = Object->GetScriptStruct();
544 Вызывает check(ScriptStruct)
545 Вызывает ScriptStruct->DestroyStruct(Object)
546 Вызывает FMemory::Free(Object)
```

<a id="sym-271412"></a>

## FLayeredMoveGroup::NetSerializeLayeredMovesArray

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMove.cpp, строка 551 · function

```
void FLayeredMoveGroup::NetSerializeLayeredMovesArray(FArchive & Ar,TArray<TSharedPtr<FLayeredMoveBase>> & LayeredMovesArray,uint8 MaxNumLayeredMovesToSerialize)
```

AST · строки 551–631

```
553 Объявляет — uint8 NumMovesToSerialize;
554 Если (Ar.IsSaving())
556   Вызывает UE_CLOGF(LayeredMovesArray.Num() > MaxNumLayeredMovesToSerialize, LogMover, Warning, "Too many Layered Moves (%d!) to net serialize. Clamping to %d", LayeredMovesArray.Num(), MaxNumLayeredMovesToSerialize)
559   Записывает в NumMovesToSerialize значение FMath::Min<int32>(LayeredMovesArray.Num(), MaxNumLayeredMovesToSerialize)
562 Операция — Ar << NumMovesToSerialize
564 Если (Ar.IsLoading())
566   Вызывает LayeredMovesArray.SetNumZeroed(NumMovesToSerialize)
569 Цикл — for (int32 i = 0; i < NumMovesToSerialize && !Ar.IsError(); ++i)
571   Объявляет — TCheckedObjPtr<UScriptStruct> ScriptStruct = LayeredMovesArray[i].IsValid() ? LayeredMovesArray[i]->GetScriptStruct() : nullptr;
572   Объявляет — UScriptStruct* ScriptStructLocal = ScriptStruct.Get();
573   Операция — Ar << ScriptStruct
575   Если (ScriptStruct.IsValid())
582     Объявляет — bool bIsDerivedFromBase = false;
583     Объявляет — UStruct* CurrentSuperStruct = ScriptStruct->GetSuperStruct();
584     Цикл с условием — while (CurrentSuperStruct)
586       Если (CurrentSuperStruct == FLayeredMoveBase::StaticStruct())
588         Записывает в bIsDerivedFromBase значение true
589         Выходит из ближайшего цикла или switch — break;
591       Записывает в CurrentSuperStruct значение CurrentSuperStruct->GetSuperStruct()
594     Если (bIsDerivedFromBase)
596       Если (Ar.IsLoading())
598         Если (LayeredMovesArray[i].IsValid() && ScriptStructLocal == ScriptStruct.Get())
603         Иначе
608           Объявляет — FLayeredMoveBase* NewMove = (FLayeredMoveBase*)FMemory::Malloc(ScriptStruct->GetCppStructOps()->GetSize());
609           Вызывает ScriptStruct->InitializeStruct(NewMove)
611           Записывает в LayeredMovesArray[i] значение TSharedPtr<FLayeredMoveBase>(NewMove, FLayeredMoveDeleter())
615       Вызывает LayeredMovesArray[i]->NetSerialize(Ar)
617     Иначе
619       Вызывает UE_LOGF(LogMover, Error, "FLayeredMoveGroup::NetSerialize: ScriptStruct not derived from FLayeredMoveBase attempted to serialize.")
620       Вызывает Ar.SetError()
621       Выходит из ближайшего цикла или switch — break;
624   Иначе
624     Если (ScriptStruct.IsError())
626       Вызывает UE_LOGF(LogMover, Error, "FLayeredMoveGroup::NetSerialize: Invalid ScriptStruct serialized.")
627       Вызывает Ar.SetError()
628       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-271413"></a>

## FLayeredMoveGroup::ResetResidualVelocity

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMove.cpp, строка 633 · function

```
void FLayeredMoveGroup::ResetResidualVelocity()
```

AST · строки 633–638

```
635 Записывает в bApplyResidualVelocity значение false
636 Записывает в ResidualVelocity значение FVector::ZeroVector
637 Записывает в ResidualClamping значение -1.f
```

<a id="sym-271414"></a>

## FLayeredMoveGroup::Reset

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMove.cpp, строка 640 · function

```
void FLayeredMoveGroup::Reset()
```

AST · строки 640–646

```
642 Вызывает ResetResidualVelocity()
643 Вызывает QueuedLayeredMoves.Empty()
644 Вызывает ActiveLayeredMoves.Empty()
645 Вызывает TagCancellationRequests.Empty()
```

<a id="sym-271415"></a>

## FLayeredMoveGroup::PrepareCVDMirror

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMove.cpp, строка 649 · function

```
void FLayeredMoveGroup::PrepareCVDMirror() const
```

AST · строки 649–659

```
651 Вызывает Debug_ActiveMoves.Reset(ActiveLayeredMoves.Num())
652 Перебор — for (const TSharedPtr<FLayeredMoveBase>& Move : ActiveLayeredMoves)
654   Если (Move.IsValid())
656     Вызывает Debug_ActiveMoves.Emplace_GetRef().InitializeAs(Move->GetScriptStruct(), reinterpret_cast<const uint8*>(Move.Get()))
```

<a id="sym-271416"></a>

## FLayeredMoveInstancedData::operator ==

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveBase.cpp, строка 17 · function

```
bool FLayeredMoveInstancedData::operator ==(const FLayeredMoveInstancedData & Other) const
```

AST · строки 17–25

```
20 Если (GetScriptStruct() == Other.GetScriptStruct())
22   Возвращает Equals(Other)
24 Возвращает false
```

<a id="sym-271417"></a>

## FLayeredMoveInstancedData::Equals

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveBase.cpp, строка 27 · function

```
bool FLayeredMoveInstancedData::Equals(const FLayeredMoveInstancedData & OtherData) const
```

AST · строки 27–31

```
29 Возвращает StartSimTimeMs == OtherData.StartSimTimeMs && DurationMs == OtherData.DurationMs
```

<a id="sym-271418"></a>

## FLayeredMoveInstancedData::ActivateFromContext

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveBase.cpp, строка 33 · function

```
void FLayeredMoveInstancedData::ActivateFromContext(const FLayeredMoveActivationParams * ActivationParams)
```

AST · строки 33–36

```
34 Пустое тело функции.
```

<a id="sym-271419"></a>

## FLayeredMoveInstancedData::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveBase.cpp, строка 38 · function

```
void FLayeredMoveInstancedData::NetSerialize(FArchive & Ar)
```

AST · строки 38–42

```
40 Операция — Ar << StartSimTimeMs
41 Операция — Ar << DurationMs
```

<a id="sym-271420"></a>

## ULayeredMoveLogic::ULayeredMoveLogic

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveBase.cpp, строка 47 · function

```
ULayeredMoveLogic::ULayeredMoveLogic()
```

AST · строки 47–50

```
48 Инициализирует — : InstancedDataStructType(FLayeredMoveInstancedData::StaticStruct())
49 Пустое тело функции.
```

<a id="sym-271421"></a>

## ULayeredMoveLogic::IsFinished_Implementation

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveBase.cpp, строка 52 · function

```
bool ULayeredMoveLogic::IsFinished_Implementation(const FMoverTimeStep & TimeStep,const UMoverBlackboard * SimBlackboard)
```

AST · строки 52–66

```
54 Объявляет — const FLayeredMoveInstancedData& ExecData = AccessExecutionMoveData();
55 Объявляет — const double DurationMs = ExecData.DurationMs;
56 Если (DurationMs < 0.f)
58   Возвращает false
61 Объявляет — const double StartSimTimeMs = ExecData.GetStartSimTimeMs();
63 Объявляет — const bool bHasStarted = StartSimTimeMs >= 0.f;
64 Объявляет — const bool bTimeExpired = StartSimTimeMs + DurationMs <= TimeStep.BaseSimTimeMs;
65 Возвращает bHasStarted && bTimeExpired
```

<a id="sym-271422"></a>

## ULayeredMoveLogic::K2_GetActiveMoveData

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveBase.cpp, строка 68 · function

```
bool ULayeredMoveLogic::K2_GetActiveMoveData(ULayeredMoveLogic * MoveLogic,FLayeredMoveInstancedData & OutMoveData)
```

AST · строки 68–73

```
71 Вызывает checkNoEntry()
72 Возвращает false
```

<a id="sym-271423"></a>

## DEFINE_FUNCTION

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveBase.cpp, строка 76 · function

```
DEFINE_FUNCTION(ULayeredMoveLogic::execK2_GetActiveMoveData)
```

AST с фрагментами · строки 76–99

```
78 Вызывает P_GET_OBJECT(ULayeredMoveLogic, MoveLogic)
80 Записывает в Stack.MostRecentPropertyAddress значение nullptr
81 Записывает в Stack.MostRecentPropertyContainer значение nullptr
82 Вызывает Stack.StepCompiledIn<FStructProperty>(nullptr)
84 Объявляет — const FStructProperty* MoveDataProperty = CastField<FStructProperty>(Stack.MostRecentProperty);
85 Объявляет — uint8* OutMoveDataPtr = Stack.MostRecentPropertyAddress;
87 Объявляет — P_FINISH const bool bHasValidMoveData = ValidateMoveDataGetSet(P_THIS, MoveLogic, MoveDataProperty, OutMoveDataPtr, Stack);
90 Если (bHasValidMoveData)
93   Операция — P_NATIVE_BEGIN
94   Вызывает MoveDataProperty->Struct->CopyScriptStruct(OutMoveDataPtr, MoveLogic->CurrentInstancedData.Get())
95   Операция — P_NATIVE_END
98 Записывает в *(bool*)RESULT_PARAM значение bHasValidMoveData
```

<a id="sym-271424"></a>

## ULayeredMoveLogic::K2_SetActiveMoveData

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveBase.cpp, строка 101 · function

```
void ULayeredMoveLogic::K2_SetActiveMoveData(ULayeredMoveLogic * MoveLogic,const FLayeredMoveInstancedData & OutMoveData)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 101–105

```
104 Вызывает checkNoEntry()
```

<a id="sym-271425"></a>

## DEFINE_FUNCTION

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveBase.cpp, строка 107 · function

```
DEFINE_FUNCTION(ULayeredMoveLogic::execK2_SetActiveMoveData)
```

AST · строки 107–127

```
109 Вызывает P_GET_OBJECT(ULayeredMoveLogic, MoveLogic)
111 Записывает в Stack.MostRecentPropertyAddress значение nullptr
112 Записывает в Stack.MostRecentPropertyContainer значение nullptr
113 Вызывает Stack.StepCompiledIn<FStructProperty>(nullptr)
115 Объявляет — const FStructProperty* MoveDataProperty = CastField<FStructProperty>(Stack.MostRecentProperty);
116 Объявляет — const uint8* MoveDataPtr = Stack.MostRecentPropertyAddress;
118 Вложенное определение — P_FINISH
```

<a id="sym-271426"></a>

## FLayeredMoveInstance::FLayeredMoveInstance

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveBase.cpp, строка 129 · function

```
FLayeredMoveInstance::FLayeredMoveInstance()
```

AST · строки 129–133

```
130 Инициализирует — : InstanceMoveData(nullptr) , MoveLogic(nullptr)
132 Пустое тело функции.
```

<a id="sym-271427"></a>

## FLayeredMoveInstance::FLayeredMoveInstance

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveBase.cpp, строка 135 · function

```
FLayeredMoveInstance::FLayeredMoveInstance(const FLayeredMoveInstance & OtherActiveLayeredMove)
```

AST · строки 135–139

```
136 Инициализирует — : InstanceMoveData(OtherActiveLayeredMove.InstanceMoveData) , MoveLogic(OtherActiveLayeredMove.MoveLogic)
138 Пустое тело функции.
```

<a id="sym-271428"></a>

## FLayeredMoveInstance::FLayeredMoveInstance

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveBase.cpp, строка 141 · function

```
FLayeredMoveInstance::FLayeredMoveInstance(const TSharedRef<FLayeredMoveInstancedData> & InMoveData,ULayeredMoveLogic * InMoveLogic)
```

AST · строки 141–145

```
142 Инициализирует — : InstanceMoveData(InMoveData) , MoveLogic(InMoveLogic)
144 Пустое тело функции.
```

<a id="sym-271429"></a>

## ULayeredMoveLogic::ValidateMoveDataGetSet

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveBase.cpp, строка 147 · function

```
bool ULayeredMoveLogic::ValidateMoveDataGetSet(const UObject * ObjectValidatingData,const ULayeredMoveLogic * MoveLogic,const FStructProperty * MoveDataProperty,const uint8 * MoveDataPtr,FFrame & StackFrame)
```

AST · строки 147–191

```
149 Объявляет — FText BlueprintExceptionText;
150 Объявляет — bool bIsValid = true;
151 Если (!MoveLogic)
153   Записывает в BlueprintExceptionText значение LOCTEXT("ValidateMoveDataNoMoveLogic", "No MoveLogic was present.")
154   Записывает в bIsValid значение false
156 Иначе
156   Если (!MoveLogic->CurrentInstancedData)
158     Записывает в BlueprintExceptionText значение LOCTEXT("ValidateMoveDataNoCurrentActiveMoveData", "No CurrentActiveMoveData on the MoveLogic was present.")
159     Записывает в bIsValid значение false
161   Иначе
161     Если (!MoveDataProperty)
163       Записывает в BlueprintExceptionText значение LOCTEXT("ValidateMoveDataNoMoveData", "No MoveData was present.")
164       Записывает в bIsValid значение false
166     Иначе
166       Если (!MoveDataPtr)
168         Записывает в BlueprintExceptionText значение LOCTEXT("ValidateMoveDataNoMoveData", "No MoveData was present.")
169         Записывает в bIsValid значение false
171       Иначе
171         Если (MoveDataProperty->Struct != MoveLogic->InstancedDataStructType.Get())
173           Записывает в BlueprintExceptionText значение FText::Format(LOCTEXT("ValidateMoveDataMisMatchData", "MoveData passed in did not match MoveLogic Active mode data. Expected: {0}. Found: {1}."), FText::FromString(MoveDataProperty->Struct.GetName()), FText::FromString(MoveLogic->InstancedDataStructType.GetName()) )
177           Записывает в bIsValid значение false
180 Если (!bIsValid)
182   Объявляет — const FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::NonFatalError, BlueprintExceptionText );
187   Вызывает FBlueprintCoreDelegates::ThrowScriptException(ObjectValidatingData, StackFrame, ExceptionInfo)
190 Возвращает bIsValid
```

<a id="sym-271430"></a>

## FScopedMoveLogicExecContext::FScopedMoveLogicExecContext

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveBase.cpp, строка 203 · function

```
FScopedMoveLogicExecContext::FScopedMoveLogicExecContext(ULayeredMoveLogic & MoveLogic,const TSharedRef<FLayeredMoveInstancedData> & MoveData)
```

AST · строки 203–207

```
204 Инициализирует — : LogicObj(MoveLogic)
206 Записывает в MoveLogic.CurrentInstancedData значение MoveData.ToSharedPtr()
```

<a id="sym-271431"></a>

## FScopedMoveLogicExecContext::OnStart

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveBase.cpp, строка 210 · function

```
void FScopedMoveLogicExecContext::OnStart(ArgsT &&...Args)
```

Передаёт управление LogicObj.OnStart с аргументами Args.... Сам вызов записан как отдельная инструкция.

AST · строки 210–213

```
212 Вызывает LogicObj.OnStart(Args...)
```

<a id="sym-271432"></a>

## FScopedMoveLogicExecContext::OnEnd

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveBase.cpp, строка 216 · function

```
void FScopedMoveLogicExecContext::OnEnd(ArgsT &&...Args)
```

Передаёт управление LogicObj.OnEnd с аргументами Args.... Сам вызов записан как отдельная инструкция.

AST · строки 216–219

```
218 Вызывает LogicObj.OnEnd(Args...)
```

<a id="sym-271433"></a>

## FScopedMoveLogicExecContext::GenerateMove

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveBase.cpp, строка 222 · function

```
bool FScopedMoveLogicExecContext::GenerateMove(ArgsT &&...Args)
```

Возвращает результат LogicObj.GenerateMove с аргументами Args.... Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает LogicObj.GenerateMove(Args...)
```

<a id="sym-271434"></a>

## FScopedMoveLogicExecContext::IsFinished

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveBase.cpp, строка 228 · function

```
bool FScopedMoveLogicExecContext::IsFinished(ArgsT &&...Args)
```

Возвращает результат LogicObj.IsFinished с аргументами Args.... Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает LogicObj.IsFinished(Args...)
```

<a id="sym-271435"></a>

## FScopedMoveLogicExecContext::OnStart_Async

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveBase.cpp, строка 234 · function

```
void FScopedMoveLogicExecContext::OnStart_Async(ArgsT &&...Args)
```

Передаёт управление LogicObj.OnStart_Async с аргументами Args.... Сам вызов записан как отдельная инструкция.

AST · строки 234–234

```
234 Вызывает LogicObj.OnStart_Async(Args...)
```

<a id="sym-271436"></a>

## FScopedMoveLogicExecContext::GenerateMove_Async

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveBase.cpp, строка 237 · function

```
bool FScopedMoveLogicExecContext::GenerateMove_Async(ArgsT &&...Args)
```

Возвращает результат LogicObj.GenerateMove_Async с аргументами Args.... Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–237

```
237 Возвращает LogicObj.GenerateMove_Async(Args...)
```

<a id="sym-271437"></a>

## FScopedMoveLogicExecContext::OnEnd_Async

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveBase.cpp, строка 240 · function

```
void FScopedMoveLogicExecContext::OnEnd_Async(ArgsT &&...Args)
```

Передаёт управление LogicObj.OnEnd_Async с аргументами Args.... Сам вызов записан как отдельная инструкция.

AST · строки 240–240

```
240 Вызывает LogicObj.OnEnd_Async(Args...)
```

<a id="sym-271438"></a>

## FScopedMoveLogicExecContext::~FScopedMoveLogicExecContext

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveBase.cpp, строка 242 · function

```
FScopedMoveLogicExecContext::~FScopedMoveLogicExecContext()
```

Передаёт управление LogicObj.CurrentInstancedData.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 242–245

```
244 Вызывает LogicObj.CurrentInstancedData.Reset()
```

<a id="sym-271439"></a>

## FLayeredMoveInstance::StartMove

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveBase.cpp, строка 251 · function

```
void FLayeredMoveInstance::StartMove(const FMoverTimeStep & TimeStep,UMoverBlackboard * SimBlackboard) const
```

AST · строки 251–260

```
253 Если (ensure(MoveLogic))
255   Объявляет — FScopedMoveLogicExecContext LogicExecContext(*MoveLogic, InstanceMoveData.ToSharedRef());
256   Вызывает LogicExecContext.OnStart(TimeStep, SimBlackboard)
258   Записывает в InstanceMoveData->StartSimTimeMs значение TimeStep.BaseSimTimeMs
```

<a id="sym-271440"></a>

## FLayeredMoveInstance::GenerateMove

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveBase.cpp, строка 262 · function

```
bool FLayeredMoveInstance::GenerateMove(const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,UMoverBlackboard * SimBlackboard,FProposedMove & OutProposedMove) const
```

AST · строки 262–280

```
264 Если (ensure(MoveLogic))
266   Объявляет — FScopedMoveLogicExecContext LogicExecContext(*MoveLogic, InstanceMoveData.ToSharedRef());
267   Если (LogicExecContext.GenerateMove(TimeStep, SimBlackboard, StartState, OutProposedMove))
271     Если (InstanceMoveData->GetStartSimTimeMs() < TimeStep.BaseSimTimeMs)
273       Записывает в OutProposedMove.PreferredMode значение NAME_None
275     Возвращает true
279 Возвращает false
```

<a id="sym-271441"></a>

## FLayeredMoveInstance::EndMove

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveBase.cpp, строка 282 · function

```
void FLayeredMoveInstance::EndMove(const FMoverTimeStep & TimeStep,UMoverBlackboard * SimBlackboard) const
```

AST · строки 282–289

```
284 Если (ensure(MoveLogic))
286   Объявляет — FScopedMoveLogicExecContext LogicExecContext(*MoveLogic, InstanceMoveData.ToSharedRef());
287   Вызывает LogicExecContext.OnEnd(TimeStep, SimBlackboard)
```

<a id="sym-271442"></a>

## FLayeredMoveInstance::IsFinished

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveBase.cpp, строка 291 · function

```
bool FLayeredMoveInstance::IsFinished(const FMoverTimeStep & TimeStep,const UMoverBlackboard * SimBlackboard) const
```

AST · строки 291–299

```
293 Если (ensure(MoveLogic))
295   Объявляет — FScopedMoveLogicExecContext LogicExecContext(*MoveLogic, InstanceMoveData.ToSharedRef());
296   Возвращает LogicExecContext.IsFinished(TimeStep, SimBlackboard)
298 Возвращает true
```

<a id="sym-271443"></a>

## FLayeredMoveInstance::StartMove_Async

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveBase.cpp, строка 301 · function

```
void FLayeredMoveInstance::StartMove_Async(UMoverBlackboard * SimBlackboard,const FMoverTime & SimTime) const
```

AST · строки 301–309

```
303 Если (ensure(MoveLogic))
305   Объявляет — FScopedMoveLogicExecContext LogicExecContext(*MoveLogic, InstanceMoveData.ToSharedRef());
306   Вызывает LogicExecContext.OnStart_Async(SimBlackboard, SimTime)
307   Записывает в InstanceMoveData->StartSimTimeMs значение SimTime.TimeMs
```

<a id="sym-271444"></a>

## FLayeredMoveInstance::GenerateMove_Async

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveBase.cpp, строка 311 · function

```
bool FLayeredMoveInstance::GenerateMove_Async(const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,UMoverBlackboard * SimBlackboard,FProposedMove & OutProposedMove) const
```

AST · строки 311–326

```
313 Если (ensure(MoveLogic))
315   Объявляет — FScopedMoveLogicExecContext LogicExecContext(*MoveLogic, InstanceMoveData.ToSharedRef());
316   Если (LogicExecContext.GenerateMove_Async(TimeStep, SimBlackboard, StartState, OutProposedMove))
318     Если (InstanceMoveData->GetStartSimTimeMs() < TimeStep.BaseSimTimeMs)
320       Записывает в OutProposedMove.PreferredMode значение NAME_None
322     Возвращает true
325 Возвращает false
```

<a id="sym-271445"></a>

## FLayeredMoveInstance::EndMove_Async

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveBase.cpp, строка 328 · function

```
void FLayeredMoveInstance::EndMove_Async(UMoverBlackboard * SimBlackboard,const FMoverTime & SimTime) const
```

AST · строки 328–335

```
330 Если (ensure(MoveLogic))
332   Объявляет — FScopedMoveLogicExecContext LogicExecContext(*MoveLogic, InstanceMoveData.ToSharedRef());
333   Вызывает LogicExecContext.OnEnd_Async(SimBlackboard, SimTime)
```

<a id="sym-271446"></a>

## FLayeredMoveInstance::GetFinishVelocitySettings

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveBase.cpp, строка 337 · function

```
const FLayeredMoveFinishVelocitySettings & FLayeredMoveInstance::GetFinishVelocitySettings() const
```

Границы Ctags · строки 337–346

```
339 Если (MoveLogic)
341   Возвращает MoveLogic->GetFinishVelocitySettings()
344 Объявляет — static const FLayeredMoveFinishVelocitySettings Defaults;
345 Возвращает Defaults
```

<a id="sym-271447"></a>

## FLayeredMoveInstance::GetMixMode

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveBase.cpp, строка 348 · function

```
EMoveMixMode FLayeredMoveInstance::GetMixMode() const
```

AST · строки 348–355

```
350 Если (MoveLogic)
352   Возвращает MoveLogic->GetMixMode()
354 Возвращает EMoveMixMode::AdditiveVelocity
```

<a id="sym-271448"></a>

## FLayeredMoveInstance::Clone

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveBase.cpp, строка 357 · function

```
FLayeredMoveInstance FLayeredMoveInstance::Clone() const
```

AST · строки 357–360

```
359 Возвращает FLayeredMoveInstance(TSharedRef<FLayeredMoveInstancedData>(InstanceMoveData->Clone()), MoveLogic.Get())
```

<a id="sym-271449"></a>

## FLayeredMoveInstance::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveBase.cpp, строка 362 · function

```
void FLayeredMoveInstance::NetSerialize(FArchive & Ar)
```

AST с фрагментами · строки 362–424

```
367 Объявляет — TSharedPtr<FLayeredMoveInstancedData> PossiblyNullData = InstanceMoveData;
368 Объявляет — TCheckedObjPtr<UScriptStruct> DataStructType = PossiblyNullData ? PossiblyNullData->GetScriptStruct() : nullptr;
369 Объявляет — UScriptStruct* ExistingDataType = DataStructType.Get();
370 Операция — Ar << DataStructType
372 Объявляет — UClass* CurrentMoveLogicClassType = MoveLogic ? MoveLogic->GetClass() : nullptr;
374 Операция — Ar << CurrentMoveLogicClassType
375 Если (!MoveLogic)
377   Записывает в MoveLogicClassType значение CurrentMoveLogicClassType
380 Если (DataStructType.IsValid())
387   Если (DataStructType->IsChildOf(FLayeredMoveInstancedData::StaticStruct()))
390     Если (DataStructType.Get() != ExistingDataType && ensure(Ar.IsLoading()))
393       Объявляет — FLayeredMoveInstancedData* NewMove = (FLayeredMoveInstancedData*)FMemory::Malloc(DataStructType->GetCppStructOps()->GetSize());
394       Вызывает DataStructType->InitializeStruct(NewMove)
396       Операция — struct FSerializationAllocatedLayeredMoveDataDeleter { FORCEINLINE void operator()(FLayeredMoveInstancedData* MoveData) const { check(MoveData); UScriptStruct* ScriptStruct = MoveData->GetScriptStruct(); check(ScriptStruct); ScriptStruct->DestroyStruct(MoveData); FMemory::Free(MoveData); } }
407       Записывает в InstanceMoveData значение TSharedRef<FLayeredMoveInstancedData>(NewMove, FSerializationAllocatedLayeredMoveDataDeleter())
410     Вызывает InstanceMoveData->NetSerialize(Ar)
412   Иначе
414     Вызывает UE_LOGF(LogMover, Error, "FLayeredMoveInstanceGroup::NetSerialize: ScriptStruct [%ls] not derived from FLayeredMoveInstancedData attempted to serialize.", *DataStructType->GetName())
416     Вызывает Ar.SetError()
419 Иначе
419   Если (DataStructType.IsError())
421     Вызывает UE_LOGF(LogMover, Error, "FLayeredMoveInstanceGroup::NetSerialize: Invalid ScriptStruct serialized.")
422     Вызывает Ar.SetError()
```

<a id="sym-271450"></a>

## FLayeredMoveInstance::NetSerialize::FSerializationAllocatedLayeredMoveDataDeleter::operator ()

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveBase.cpp, строка 398 · function

```
void FLayeredMoveInstance::NetSerialize::FSerializationAllocatedLayeredMoveDataDeleter::operator ()(FLayeredMoveInstancedData * MoveData) const
```

AST · строки 398–405

```
400 Вызывает check(MoveData)
401 Объявляет — UScriptStruct* ScriptStruct = MoveData->GetScriptStruct();
402 Вызывает check(ScriptStruct)
403 Вызывает ScriptStruct->DestroyStruct(MoveData)
404 Вызывает FMemory::Free(MoveData)
```

<a id="sym-271451"></a>

## FLayeredMoveInstance::GetSerializedMoveLogicClass

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveBase.cpp, строка 426 · function

```
const UClass * FLayeredMoveInstance::GetSerializedMoveLogicClass() const
```

AST · строки 426–429

```
428 Возвращает MoveLogicClassType
```

<a id="sym-271452"></a>

## FLayeredMoveInstance::PopulateMissingActiveMoveLogic

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveBase.cpp, строка 431 · function

```
bool FLayeredMoveInstance::PopulateMissingActiveMoveLogic(const TArray<TObjectPtr<ULayeredMoveLogic>> & RegisteredMoves)
```

AST · строки 431–464

```
433 Если (!HasLogic())
435   Объявляет — bool bFoundMissingLogic = false;
437   Если (MoveLogicClassType)
439     Перебор — for (const TObjectPtr<ULayeredMoveLogic>& RegisteredMoveLogic : RegisteredMoves)
441       Если (RegisteredMoveLogic->GetClass() == MoveLogicClassType)
443         Записывает в MoveLogic значение RegisteredMoveLogic
445         Записывает в bFoundMissingLogic значение true
446         Выходит из ближайшего цикла или switch — break;
450     Если (!bFoundMissingLogic)
452       Вызывает UE_LOGF(LogMover, Warning, "Active Layered Move couldn't find it's serialized MoveLogicClass (%ls) among registered MoveLogic", *MoveLogicClassType->GetName())
455   Иначе
457     Вызывает UE_LOGF(LogMover, Warning, "Active Layered Move didn't have a valid logic class or class type to search for")
460   Возвращает bFoundMissingLogic
463 Возвращает true
```

<a id="sym-271453"></a>

## FLayeredMoveInstanceGroup::FLayeredMoveInstanceGroup

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveGroup.cpp, строка 11 · function

```
FLayeredMoveInstanceGroup::FLayeredMoveInstanceGroup()
```

AST · строки 11–16

```
12 Инициализирует — : ResidualClamping(-1.f) , bApplyResidualVelocity(false) , ResidualVelocity(FVector::Zero())
15 Пустое тело функции.
```

<a id="sym-271454"></a>

## FLayeredMoveInstanceGroup::operator =

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveGroup.cpp, строка 18 · function

```
FLayeredMoveInstanceGroup & FLayeredMoveInstanceGroup::operator =(const FLayeredMoveInstanceGroup & Other)
```

Границы Ctags · строки 18–37

```
20 Если (this != &Other)
22   Объявляет — const auto DeepCopyMovesFunc = [](const TArray<TSharedPtr<FLayeredMoveInstance>>& From, TArray<TSharedPtr<FLayeredMoveInstance>>& To) { To.Empty(From.Num()); for (const TSharedPtr<FLayeredMoveInstance>& Move : From) { To.Add(Move); } };
30   Вызывает DeepCopyMovesFunc(Other.ActiveMoves, ActiveMoves)
31   Вызывает DeepCopyMovesFunc(Other.QueuedMoves, QueuedMoves)
33   Записывает в TagCancellationRequests значение Other.TagCancellationRequests
36 Возвращает *this
```

<a id="sym-271455"></a>

## FLayeredMoveInstanceGroup::operator =::__anon7472d7e80102

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveGroup.cpp, строка 23 · function

```
FLayeredMoveInstanceGroup::operator =::__anon7472d7e80102(const TArray<TSharedPtr<FLayeredMoveInstance>>& From, TArray<TSharedPtr<FLayeredMoveInstance>>& To)
```

Лямбда AST · строки 23–29

```
22 Захват лямбды — []
24 Вызывает To.Empty(From.Num())
25 Перебор — for (const TSharedPtr<FLayeredMoveInstance>& Move : From)
27   Вызывает To.Add(Move)
```

<a id="sym-271456"></a>

## FLayeredMoveInstanceGroup::operator ==

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveGroup.cpp, строка 39 · function

```
bool FLayeredMoveInstanceGroup::operator ==(const FLayeredMoveInstanceGroup & Other) const
```

AST · строки 39–52

```
42 Если (ActiveMoves.Num() != Other.ActiveMoves.Num())
44   Возвращает false
46 Если (QueuedMoves.Num() != Other.QueuedMoves.Num())
48   Возвращает false
51 Возвращает true
```

<a id="sym-271457"></a>

## FLayeredMoveInstanceGroup::QueueLayeredMove

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveGroup.cpp, строка 54 · function

```
void FLayeredMoveInstanceGroup::QueueLayeredMove(const TSharedPtr<FLayeredMoveInstance> & Move)
```

AST · строки 54–62

```
56 Если (ensure(Move.IsValid() && Move->HasLogic()))
58   Вызывает QueuedMoves.Add(Move)
```

<a id="sym-271458"></a>

## FLayeredMoveInstanceGroup::HasSameContents

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveGroup.cpp, строка 63 · function

```
bool FLayeredMoveInstanceGroup::HasSameContents(const FLayeredMoveInstanceGroup & Other) const
```

AST · строки 63–86

```
66 Если (ActiveMoves.Num() != Other.ActiveMoves.Num() || QueuedMoves.Num() != Other.QueuedMoves.Num())
69   Возвращает false
71 Цикл — for (int32 i = 0; i < ActiveMoves.Num(); ++i)
73   Если (ActiveMoves[i]->GetDataStructType() != Other.ActiveMoves[i]->GetDataStructType())
75     Возвращает false
78 Цикл — for (int32 i = 0; i < QueuedMoves.Num(); ++i)
80   Если (QueuedMoves[i]->GetDataStructType() != Other.QueuedMoves[i]->GetDataStructType())
82     Возвращает false
85 Возвращает true
```

<a id="sym-271459"></a>

## FLayeredMoveInstanceGroup::ApplyResidualVelocity

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveGroup.cpp, строка 87 · function

```
void FLayeredMoveInstanceGroup::ApplyResidualVelocity(FProposedMove & ProposedMove)
```

AST · строки 87–98

```
89 Если (bApplyResidualVelocity)
91   Записывает в ProposedMove.LinearVelocity значение ResidualVelocity
93 Если (ResidualClamping >= 0.0f)
95   Записывает в ProposedMove.LinearVelocity значение ProposedMove.LinearVelocity.GetClampedToMaxSize(ResidualClamping)
97 Вызывает ResetResidualVelocity()
```

<a id="sym-271460"></a>

## FLayeredMoveInstanceGroup::GenerateMixedMove

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveGroup.cpp, строка 99 · function

```
bool FLayeredMoveInstanceGroup::GenerateMixedMove(const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,UMovementMixer & MovementMixer,UMoverBlackboard * SimBlackboard,FProposedMove & OutMixedMove)
```

AST · строки 99–117

```
104 Объявляет — bool bHasLayeredMoveContributions = false;
105 Перебор — for (const TSharedPtr<FLayeredMoveInstance>& Move : ActiveMoves)
107   Объявляет — FProposedMove MoveStep;
108   Если (Move->GenerateMove(StartState, TimeStep, SimBlackboard, MoveStep))
110     Записывает в bHasLayeredMoveContributions значение true
112     Вызывает MovementMixer.MixLayeredMove(*Move, MoveStep, OutMixedMove)
116 Возвращает bHasLayeredMoveContributions
```

<a id="sym-271461"></a>

## FLayeredMoveInstanceGroup::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveGroup.cpp, строка 119 · function

```
void FLayeredMoveInstanceGroup::NetSerialize(FArchive & Ar,uint8 MaxNumMovesToSerialize)
```

AST · строки 119–159

```
121 Объявляет — const auto NetSerializeMovesArrayFunc = [&Ar, this](TArray<TSharedPtr<FLayeredMoveInstance>>& MovesArray, uint8 MaxArraySize) { uint8 NumMovesToSerialize; if (Ar.IsSaving()) { UE_CLOGF(MovesArray.Num() > MaxArraySize, LogMover, Warning, "Too many Layered Moves (%d!) to net serialize. Clamping to %d", MovesArray.Num(), MaxArraySize); NumMovesToSerialize = FMath::Min<int32>(MovesArray.Num(), MaxArraySize); } Ar << NumMovesToSerialize; if (Ar.IsLoading()) { // Note that any instances of FLayeredMoveInstance added this way won't have their constructor called
			// They are not safe to use until after the NetSerialize() that immediately follows below (so don't add anything in between!) MovesArray.SetNumZeroed(NumMovesToSerialize); for (int32 MoveIdx = 0; MoveIdx < NumMovesToSerialize && !Ar.IsError(); ++MoveIdx) { MovesArray[MoveIdx] = MakeShared<FLayeredMoveInstance>(MakeShared<FLayeredMoveInstancedData>(), nullptr); FLayeredMoveInstance* Move = MovesArray[MoveIdx].Get(); Move->NetSerialize(Ar); } } else { for (int32 MoveIdx = 0; MoveIdx < NumMovesToSerialize && !Ar.IsError(); ++MoveIdx) { FLayeredMoveInstance* Move = MovesArray[MoveIdx].Get(); Move->NetSerialize(Ar); } } };
155 Вызывает NetSerializeMovesArrayFunc(ActiveMoves, MaxNumMovesToSerialize)
157 Объявляет — const uint8 MaxNumQueuedMovesToSerialize = FMath::Max(MaxNumMovesToSerialize - ActiveMoves.Num(), 0);
158 Вызывает NetSerializeMovesArrayFunc(QueuedMoves, MaxNumQueuedMovesToSerialize)
```

<a id="sym-271462"></a>

## FLayeredMoveInstanceGroup::NetSerialize::__anon7472d7e80202

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveGroup.cpp, строка 122 · function

```
FLayeredMoveInstanceGroup::NetSerialize::__anon7472d7e80202(TArray<TSharedPtr<FLayeredMoveInstance>>& MovesArray, uint8 MaxArraySize)
```

Лямбда AST · строки 122–153

```
121 Захват лямбды — [&Ar, this]
123 Объявляет — uint8 NumMovesToSerialize;
124 Если (Ar.IsSaving())
126   Вызывает UE_CLOGF(MovesArray.Num() > MaxArraySize, LogMover, Warning, "Too many Layered Moves (%d!) to net serialize. Clamping to %d", MovesArray.Num(), MaxArraySize)
127   Записывает в NumMovesToSerialize значение FMath::Min<int32>(MovesArray.Num(), MaxArraySize)
130 Операция — Ar << NumMovesToSerialize
132 Если (Ar.IsLoading())
136   Вызывает MovesArray.SetNumZeroed(NumMovesToSerialize)
138   Цикл — for (int32 MoveIdx = 0; MoveIdx < NumMovesToSerialize && !Ar.IsError(); ++MoveIdx)
140     Записывает в MovesArray[MoveIdx] значение MakeShared<FLayeredMoveInstance>(MakeShared<FLayeredMoveInstancedData>(), nullptr)
141     Объявляет — FLayeredMoveInstance* Move = MovesArray[MoveIdx].Get();
142     Вызывает Move->NetSerialize(Ar)
145 Иначе
147   Цикл — for (int32 MoveIdx = 0; MoveIdx < NumMovesToSerialize && !Ar.IsError(); ++MoveIdx)
149     Объявляет — FLayeredMoveInstance* Move = MovesArray[MoveIdx].Get();
150     Вызывает Move->NetSerialize(Ar)
```

<a id="sym-271463"></a>

## FLayeredMoveInstanceGroup::AddStructReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveGroup.cpp, строка 162 · function

```
void FLayeredMoveInstanceGroup::AddStructReferencedObjects(FReferenceCollector & Collector) const
```

AST · строки 162–172

```
164 Перебор — for (const TSharedPtr<FLayeredMoveInstance>& Move : ActiveMoves)
166   Вызывает Move->AddReferencedObjects(Collector)
168 Перебор — for (const TSharedPtr<FLayeredMoveInstance>& Move : QueuedMoves)
170   Вызывает Move->AddReferencedObjects(Collector)
```

<a id="sym-271464"></a>

## FLayeredMoveInstanceGroup::ResetResidualVelocity

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveGroup.cpp, строка 174 · function

```
void FLayeredMoveInstanceGroup::ResetResidualVelocity()
```

AST · строки 174–179

```
176 Записывает в bApplyResidualVelocity значение false
177 Записывает в ResidualVelocity значение FVector::ZeroVector
178 Записывает в ResidualClamping значение -1.f
```

<a id="sym-271465"></a>

## FLayeredMoveInstanceGroup::Reset

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveGroup.cpp, строка 181 · function

```
void FLayeredMoveInstanceGroup::Reset()
```

AST · строки 181–187

```
183 Вызывает ResetResidualVelocity()
184 Вызывает QueuedMoves.Empty()
185 Вызывает ActiveMoves.Empty()
186 Вызывает TagCancellationRequests.Empty()
```

<a id="sym-271466"></a>

## FLayeredMoveInstanceGroup::PopulateMissingActiveMoveLogic

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveGroup.cpp, строка 189 · function

```
void FLayeredMoveInstanceGroup::PopulateMissingActiveMoveLogic(const TArray<TObjectPtr<ULayeredMoveLogic>> & RegisteredMoves)
```

AST · строки 189–206

```
191 Перебор — for (TSharedPtr<FLayeredMoveInstance> ActiveMove : ActiveMoves)
193   Если (ActiveMove && !ActiveMove->HasLogic())
195     Объявляет — bool bPopulatedActiveMoveLogic = ActiveMove->PopulateMissingActiveMoveLogic(RegisteredMoves);
199 Перебор — for (TSharedPtr<FLayeredMoveInstance> QueuedMove : QueuedMoves)
201   Если (QueuedMove && !QueuedMove->HasLogic())
203     Объявляет — bool bPopulatedActiveMoveLogic = QueuedMove->PopulateMissingActiveMoveLogic(RegisteredMoves);
```

<a id="sym-271467"></a>

## FLayeredMoveInstanceGroup::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveGroup.cpp, строка 208 · function

```
FString FLayeredMoveInstanceGroup::ToSimpleString() const
```

AST · строки 208–211

```
210 Возвращает FString::Printf(TEXT("FLayeredMoveInstanceGroup. Active: %i Queued: %i"), ActiveMoves.Num(), QueuedMoves.Num())
```

<a id="sym-271468"></a>

## FLayeredMoveInstanceGroup::PrivateFindActiveMove

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveGroup.cpp, строка 213 · function

```
const FLayeredMoveInstance * FLayeredMoveInstanceGroup::PrivateFindActiveMove(const TSubclassOf<ULayeredMoveLogic> & MoveLogicClass) const
```

AST · строки 213–224

```
215 Перебор — for (const TSharedPtr<FLayeredMoveInstance>& Move : ActiveMoves)
217   Если (Move->GetLogicClass() == MoveLogicClass)
219     Возвращает Move.Get()
223 Возвращает nullptr
```

<a id="sym-271469"></a>

## FLayeredMoveInstanceGroup::PrivateFindActiveMove

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveGroup.cpp, строка 226 · function

```
const FLayeredMoveInstance * FLayeredMoveInstanceGroup::PrivateFindActiveMove(const UScriptStruct * MoveDataType) const
```

AST · строки 226–237

```
228 Перебор — for (const TSharedPtr<FLayeredMoveInstance>& Move : ActiveMoves)
230   Если (Move->GetDataStructType() == MoveDataType)
232     Возвращает Move.Get()
236 Возвращает nullptr
```

<a id="sym-271470"></a>

## FLayeredMoveInstanceGroup::PrivateFindQueuedMove

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveGroup.cpp, строка 239 · function

```
const FLayeredMoveInstance * FLayeredMoveInstanceGroup::PrivateFindQueuedMove(const TSubclassOf<ULayeredMoveLogic> & MoveLogicClass) const
```

AST · строки 239–250

```
241 Перебор — for (const TSharedPtr<FLayeredMoveInstance>& Move : QueuedMoves)
243   Если (Move->GetLogicClass() == MoveLogicClass)
245     Возвращает Move.Get()
249 Возвращает nullptr
```

<a id="sym-271471"></a>

## FLayeredMoveInstanceGroup::PrivateFindQueuedMove

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveGroup.cpp, строка 252 · function

```
const FLayeredMoveInstance * FLayeredMoveInstanceGroup::PrivateFindQueuedMove(const UScriptStruct * MoveDataType) const
```

AST · строки 252–263

```
254 Перебор — for (const TSharedPtr<FLayeredMoveInstance>& Move : QueuedMoves)
256   Если (Move->GetDataStructType() == MoveDataType)
258     Возвращает Move.Get()
262 Возвращает nullptr
```

<a id="sym-271472"></a>

## FLayeredMoveInstanceGroup::CancelMovesByTag

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveGroup.cpp, строка 265 · function

```
void FLayeredMoveInstanceGroup::CancelMovesByTag(FGameplayTag Tag,bool bRequireExactMatch)
```

AST · строки 265–276

```
268 Вызывает QueuedMoves.RemoveAll([Tag, bRequireExactMatch](const TSharedPtr<FLayeredMoveInstance>& Move) { return (!Move.IsValid() || Move->HasGameplayTag(Tag, bRequireExactMatch)); })
274 Вызывает TagCancellationRequests.Add(TPair<FGameplayTag, bool>(Tag, bRequireExactMatch))
```

<a id="sym-271473"></a>

## FLayeredMoveInstanceGroup::CancelMovesByTag::__anon7472d7e80302

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveGroup.cpp, строка 269 · function

```
FLayeredMoveInstanceGroup::CancelMovesByTag::__anon7472d7e80302(const TSharedPtr<FLayeredMoveInstance>& Move)
```

Лямбда AST · строки 269–271

```
268 Захват лямбды — [Tag, bRequireExactMatch]
270 Возвращает (!Move.IsValid() || Move->HasGameplayTag(Tag, bRequireExactMatch))
```

<a id="sym-271474"></a>

## FLayeredMoveInstanceGroup::FlushMoveArrays

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveGroup.cpp, строка 279 · function

```
void FLayeredMoveInstanceGroup::FlushMoveArrays(const FMoverTimeStep & TimeStep,UMoverBlackboard * SimBlackboard,bool bIsAsync)
```

AST · строки 279–366

```
281 Объявляет — bool bResidualVelocityOverridden = false;
282 Объявляет — bool bClampVelocityOverridden = false;
286 Перебор — for (TPair<FGameplayTag, bool> CancelRequest : TagCancellationRequests)
288   Объявляет — const FGameplayTag TagToMatch = CancelRequest.Key;
289   Объявляет — const bool bRequireExactMatch = CancelRequest.Value;
295   Вызывает ActiveMoves.RemoveAll([&TimeStep, &SimBlackboard, &bResidualVelocityOverridden, &bClampVelocityOverridden, TagToMatch, bRequireExactMatch, bIsAsync, this] (const TSharedPtr<FLayeredMoveInstance>& Move) { if (Move.IsValid() && Move->HasGameplayTag(TagToMatch, bRequireExactMatch)) { ProcessFinishedMove(*Move, bResidualVelocityOverridden, bClampVelocityOverridden); if (bIsAsync) { Move->EndMove_Async(SimBlackboard, TimeStep.ToStartTime()); } else { Move->EndMove(TimeStep, SimBlackboard); } return true; } return false; })
314 Вызывает TagCancellationRequests.Empty()
320 Вызывает ActiveMoves.RemoveAll([&TimeStep, &SimBlackboard, &bResidualVelocityOverridden, &bClampVelocityOverridden, bIsAsync, this] (const TSharedPtr<FLayeredMoveInstance>& Move) { if (Move.IsValid() && Move->IsFinished(TimeStep, SimBlackboard)) { ProcessFinishedMove(*Move, bResidualVelocityOverridden, bClampVelocityOverridden); if (bIsAsync) { Move->EndMove_Async(SimBlackboard, TimeStep.ToStartTime()); } else { Move->EndMove(TimeStep, SimBlackboard); } return true; } return false; })
341 Перебор — for (TSharedPtr<FLayeredMoveInstance>& QueuedMove : QueuedMoves)
343   Если (QueuedMove.IsValid())
345     Если (QueuedMove->HasLogic())
347       Вызывает ActiveMoves.Add(QueuedMove)
348       Если (bIsAsync)
350         Вызывает QueuedMove->StartMove_Async(SimBlackboard, TimeStep.ToStartTime())
352       Иначе
354         Вызывает QueuedMove->StartMove(TimeStep, SimBlackboard)
357     Иначе
360       Вызывает UE_LOGF(LogMover, Warning, "Queued Active Move (%ls) logic was not present. Move will not be activated.", *QueuedMove->GetDataStructType()->GetName())
365 Вызывает QueuedMoves.Empty()
```

<a id="sym-271475"></a>

## FLayeredMoveInstanceGroup::FlushMoveArrays::__anon7472d7e80402

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveGroup.cpp, строка 296 · function

```
FLayeredMoveInstanceGroup::FlushMoveArrays::__anon7472d7e80402(const TSharedPtr<FLayeredMoveInstance>& Move)
```

Лямбда AST · строки 296–311

```
295 Захват лямбды — [&TimeStep, &SimBlackboard, &bResidualVelocityOverridden, &bClampVelocityOverridden, TagToMatch, bRequireExactMatch, bIsAsync, this]
297 Если (Move.IsValid() && Move->HasGameplayTag(TagToMatch, bRequireExactMatch))
299   Вызывает ProcessFinishedMove(*Move, bResidualVelocityOverridden, bClampVelocityOverridden)
300   Если (bIsAsync)
302     Вызывает Move->EndMove_Async(SimBlackboard, TimeStep.ToStartTime())
304   Иначе
306     Вызывает Move->EndMove(TimeStep, SimBlackboard)
308   Возвращает true
310 Возвращает false
```

<a id="sym-271476"></a>

## FLayeredMoveInstanceGroup::FlushMoveArrays::__anon7472d7e80502

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveGroup.cpp, строка 322 · function

```
FLayeredMoveInstanceGroup::FlushMoveArrays::__anon7472d7e80502(const TSharedPtr<FLayeredMoveInstance>& Move)
```

Лямбда AST · строки 322–337

```
320 Захват лямбды — [&TimeStep, &SimBlackboard, &bResidualVelocityOverridden, &bClampVelocityOverridden, bIsAsync, this]
323 Если (Move.IsValid() && Move->IsFinished(TimeStep, SimBlackboard))
325   Вызывает ProcessFinishedMove(*Move, bResidualVelocityOverridden, bClampVelocityOverridden)
326   Если (bIsAsync)
328     Вызывает Move->EndMove_Async(SimBlackboard, TimeStep.ToStartTime())
330   Иначе
332     Вызывает Move->EndMove(TimeStep, SimBlackboard)
334   Возвращает true
336 Возвращает false
```

<a id="sym-271477"></a>

## FLayeredMoveInstanceGroup::GenerateActiveMoves_Async

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveGroup.cpp, строка 368 · function

```
TArray<TSharedPtr<FLayeredMoveInstance>> FLayeredMoveInstanceGroup::GenerateActiveMoves_Async(const FMoverTimeStep & TimeStep,UMoverBlackboard * SimBlackboard)
```

AST · строки 368–376

```
371 Вызывает FlushMoveArrays(TimeStep, SimBlackboard, /* bIsAsync = */ true)
372 Возвращает ActiveMoves.FilterByPredicate([](const TSharedPtr<FLayeredMoveInstance>& Move) { return Move.IsValid() && Move->HasLogic() && Move->GetLogic()->SupportsAsync(); })
```

<a id="sym-271478"></a>

## FLayeredMoveInstanceGroup::GenerateActiveMoves_Async::__anon7472d7e80602

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveGroup.cpp, строка 373 · function

```
FLayeredMoveInstanceGroup::GenerateActiveMoves_Async::__anon7472d7e80602(const TSharedPtr<FLayeredMoveInstance>& Move)
```

Лямбда AST · строки 373–375

```
372 Захват лямбды — []
374 Возвращает Move.IsValid() && Move->HasLogic() && Move->GetLogic()->SupportsAsync()
```

<a id="sym-271479"></a>

## FLayeredMoveInstanceGroup::ProcessFinishedMove

Plugins/Experimental/Mover/Source/Mover/Private/LayeredMoveGroup.cpp, строка 378 · function

```
void FLayeredMoveInstanceGroup::ProcessFinishedMove(const FLayeredMoveInstance & Move,bool & bResidualVelocityOverridden,bool & bClampVelocityOverridden)
```

AST · строки 378–433

```
380 Объявляет — const FLayeredMoveFinishVelocitySettings& FinishVelocitySettings = Move.GetFinishVelocitySettings();
381 Объявляет — const EMoveMixMode MixMode = Move.GetMixMode();
383 Если (FinishVelocitySettings.FinishVelocityMode == ELayeredMoveFinishVelocityMode::SetVelocity)
385   Записывает в bApplyResidualVelocity значение true
387   Выбор ветви — switch (MixMode)
389     Ветка EMoveMixMode::AdditiveVelocity
390       Если (!bResidualVelocityOverridden)
392         Обновляет ResidualVelocity операцией += с FinishVelocitySettings.SetVelocity
394       Выходит из ближайшего цикла или switch — break;
395     Ветка EMoveMixMode::OverrideVelocity
396     Ветка EMoveMixMode::OverrideAll
398       Вызывает UE_CLOGF(bClampVelocityOverridden, LogMover, Log, "Multiple LayeredMove residual settings have a MixMode that overrides. Only one will take effect.")
399       Записывает в bResidualVelocityOverridden значение true
400       Записывает в ResidualVelocity значение FinishVelocitySettings.SetVelocity
402       Выходит из ближайшего цикла или switch — break;
405 Иначе
405   Если (FinishVelocitySettings.FinishVelocityMode == ELayeredMoveFinishVelocityMode::ClampVelocity)
407     Выбор ветви — switch (MixMode)
409       Ветка EMoveMixMode::AdditiveVelocity
410         Если (!bClampVelocityOverridden)
412           Если (ResidualClamping < 0)
414             Записывает в ResidualClamping значение FinishVelocitySettings.ClampVelocity
416           Иначе
416             Если (ResidualClamping > FinishVelocitySettings.ClampVelocity)
419               Записывает в ResidualClamping значение FinishVelocitySettings.ClampVelocity
422         Выходит из ближайшего цикла или switch — break;
423       Ветка EMoveMixMode::OverrideVelocity
424       Ветка EMoveMixMode::OverrideAll
426         Вызывает UE_CLOGF(bClampVelocityOverridden, LogMover, Log, "Multiple LayeredMove residual settings have a MixMode that overrides. Only one will take effect.")
427         Записывает в bClampVelocityOverridden значение true
428         Записывает в ResidualClamping значение FinishVelocitySettings.ClampVelocity
430         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-271480"></a>

## UMotionWarpingMoverAdapter::BeginDestroy

Plugins/Experimental/Mover/Source/Mover/Private/MotionWarpingMoverAdapter.cpp, строка 8 · function

```
void UMotionWarpingMoverAdapter::BeginDestroy()
```

AST · строки 8–16

```
10 Если (TargetMoverComp)
12   Вызывает TargetMoverComp->ProcessLocalRootMotionDelegate.Unbind()
15 Вызывает Super::BeginDestroy()
```

<a id="sym-271481"></a>

## UMotionWarpingMoverAdapter::SetMoverComp

Plugins/Experimental/Mover/Source/Mover/Private/MotionWarpingMoverAdapter.cpp, строка 18 · function

```
void UMotionWarpingMoverAdapter::SetMoverComp(UMoverComponent * InMoverComp)
```

AST · строки 18–23

```
21 Записывает в TargetMoverComp значение InMoverComp
22 Вызывает TargetMoverComp->ProcessLocalRootMotionDelegate.BindUObject(this, &UMotionWarpingMoverAdapter::WarpLocalRootMotionOnMoverComp)
```

<a id="sym-271482"></a>

## UMotionWarpingMoverAdapter::GetActor

Plugins/Experimental/Mover/Source/Mover/Private/MotionWarpingMoverAdapter.cpp, строка 25 · function

```
AActor * UMotionWarpingMoverAdapter::GetActor() const
```

Возвращает результат TargetMoverComp->GetOwner без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает TargetMoverComp->GetOwner()
```

<a id="sym-271483"></a>

## UMotionWarpingMoverAdapter::GetMesh

Plugins/Experimental/Mover/Source/Mover/Private/MotionWarpingMoverAdapter.cpp, строка 30 · function

```
USkeletalMeshComponent * UMotionWarpingMoverAdapter::GetMesh() const
```

AST · строки 30–33

```
32 Возвращает TargetMoverComp->GetPrimaryVisualComponent<USkeletalMeshComponent>()
```

<a id="sym-271484"></a>

## UMotionWarpingMoverAdapter::GetVisualRootLocation

Plugins/Experimental/Mover/Source/Mover/Private/MotionWarpingMoverAdapter.cpp, строка 35 · function

```
FVector UMotionWarpingMoverAdapter::GetVisualRootLocation() const
```

AST · строки 35–52

```
37 Если (const USceneComponent* PrimaryVisualComp = TargetMoverComp->GetPrimaryVisualComponent())
39   Возвращает PrimaryVisualComp->GetComponentLocation()
42 Если (const USceneComponent* UpdatedComponent = TargetMoverComp->GetUpdatedComponent())
44   Объявляет — const FVector ActorRootLocation = UpdatedComponent->GetComponentLocation();
45   Объявляет — const FQuat ActorRootOrientation = UpdatedComponent->GetComponentQuat();
46   Объявляет — FBoxSphereBounds ActorRootBounds = UpdatedComponent->GetLocalBounds();
48   Возвращает ActorRootLocation - (ActorRootOrientation.GetUpVector() * ActorRootBounds.BoxExtent.Z)
51 Возвращает TargetMoverComp->GetOwner()->GetActorLocation()
```

<a id="sym-271485"></a>

## UMotionWarpingMoverAdapter::GetBaseVisualTranslationOffset

Plugins/Experimental/Mover/Source/Mover/Private/MotionWarpingMoverAdapter.cpp, строка 54 · function

```
FVector UMotionWarpingMoverAdapter::GetBaseVisualTranslationOffset() const
```

AST · строки 54–63

```
57 Если (const USceneComponent* VisualComp = TargetMoverComp->GetPrimaryVisualComponent())
59   Возвращает VisualComp->GetRelativeLocation()
62 Возвращает FVector::ZeroVector
```

<a id="sym-271486"></a>

## UMotionWarpingMoverAdapter::GetBaseVisualRotationOffset

Plugins/Experimental/Mover/Source/Mover/Private/MotionWarpingMoverAdapter.cpp, строка 65 · function

```
FQuat UMotionWarpingMoverAdapter::GetBaseVisualRotationOffset() const
```

AST · строки 65–73

```
67 Если (const USceneComponent* VisualComp = TargetMoverComp->GetPrimaryVisualComponent())
69   Возвращает VisualComp->GetRelativeRotation().Quaternion()
72 Возвращает FQuat::Identity
```

<a id="sym-271487"></a>

## UMotionWarpingMoverAdapter::WarpLocalRootMotionOnMoverComp

Plugins/Experimental/Mover/Source/Mover/Private/MotionWarpingMoverAdapter.cpp, строка 75 · function

```
FTransform UMotionWarpingMoverAdapter::WarpLocalRootMotionOnMoverComp(const FTransform & LocalRootMotionTransform,float DeltaSeconds,const FMotionWarpingUpdateContext * OptionalWarpingContext)
```

AST · строки 75–83

```
77 Если (WarpLocalRootMotionDelegate.IsBound())
79   Возвращает WarpLocalRootMotionDelegate.Execute(LocalRootMotionTransform, DeltaSeconds, OptionalWarpingContext)
82 Возвращает LocalRootMotionTransform
```

<a id="sym-271488"></a>

## UAirMovementUtils::ComputeControlledFreeMove

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/AirMovementUtils.cpp, строка 12 · function

```
FProposedMove UAirMovementUtils::ComputeControlledFreeMove(const FFreeMoveParams & InParams)
```

AST · строки 12–38

```
14 Объявляет — FProposedMove OutMove;
16 Объявляет — const FPlane MovementPlane(FVector::ZeroVector, FVector::UpVector);
18 Записывает в OutMove.DirectionIntent значение UMovementUtils::ComputeDirectionIntent(InParams.MoveInput, InParams.MoveInputType, InParams.MaxSpeed)
19 Записывает в OutMove.bHasDirIntent значение !OutMove.DirectionIntent.IsNearlyZero()
21 Объявляет — FComputeVelocityParams ComputeVelocityParams;
22 Записывает в ComputeVelocityParams.DeltaSeconds значение InParams.DeltaSeconds
23 Записывает в ComputeVelocityParams.InitialVelocity значение InParams.PriorVelocity
24 Записывает в ComputeVelocityParams.MoveDirectionIntent значение InParams.MoveInput
25 Записывает в ComputeVelocityParams.MaxSpeed значение InParams.MaxSpeed
26 Записывает в ComputeVelocityParams.TurningBoost значение InParams.TurningBoost
27 Записывает в ComputeVelocityParams.Deceleration значение InParams.Deceleration
28 Записывает в ComputeVelocityParams.Acceleration значение InParams.Acceleration
29 Записывает в ComputeVelocityParams.MoveInputType значение InParams.MoveInputType
30 Записывает в ComputeVelocityParams.MoveInput значение InParams.MoveInput
31 Записывает в ComputeVelocityParams.bUseAccelerationForVelocityMove значение InParams.bUseAccelerationForVelocityMove
32 Записывает в ComputeVelocityParams.Friction значение InParams.Friction
34 Записывает в OutMove.LinearVelocity значение UMovementUtils::ComputeVelocity(ComputeVelocityParams)
35 Записывает в OutMove.AngularVelocityDegrees значение UMovementUtils::ComputeAngularVelocityDegrees(InParams.PriorOrientation, InParams.OrientationIntent, InParams.DeltaSeconds, InParams.TurningRate)
37 Возвращает OutMove
```

<a id="sym-271489"></a>

## UAirMovementUtils::IsValidLandingSpot

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/AirMovementUtils.cpp, строка 40 · function

```
bool UAirMovementUtils::IsValidLandingSpot(const FMovingComponentSet & MovingComps,const FVector & Location,const FHitResult & Hit,const FFloorCheckSettings & FloorCheckSettings,FFloorCheckResult & OutFloorResult)
```

AST · строки 40–69

```
42 Вызывает OutFloorResult.Clear()
44 Если (!Hit.bBlockingHit)
46   Возвращает false
49 Если (Hit.bStartPenetrating)
51   Возвращает false
55 Если (!UFloorQueryUtils::IsHitSurfaceWalkable(Hit, MovingComps.MoverComponent->GetUpDirection(), FloorCheckSettings.MaxWalkSlopeCosine))
57   Возвращает false
61 Вызывает UFloorQueryUtils::FindFloor(MovingComps, FloorCheckSettings, Location, OutFloorResult)
63 Если (!OutFloorResult.IsWalkableFloor())
65   Возвращает false
68 Возвращает true
```

<a id="sym-271490"></a>

## UAirMovementUtils::IsValidLandingSpot

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/AirMovementUtils.cpp, строка 72 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool UAirMovementUtils::IsValidLandingSpot(const FMovingComponentSet & MovingComps,const FVector & Location,const FHitResult & Hit,float FloorSweepDistance,float MaxWalkSlopeCosine,bool bUseFlatBaseForFloorChecks,FFloorCheckResult & OutFloorResult,float PerchRadiusThreshold)
```

AST · строки 72–80

```
74 Объявляет — FFloorCheckSettings Settings;
75 Записывает в Settings.FloorSweepDistance значение FloorSweepDistance
76 Записывает в Settings.MaxWalkSlopeCosine значение MaxWalkSlopeCosine
77 Записывает в Settings.bUseFlatBaseForFloorChecks значение bUseFlatBaseForFloorChecks
78 Записывает в Settings.PerchRadiusThreshold значение PerchRadiusThreshold
79 Возвращает IsValidLandingSpot(MovingComps, Location, Hit, Settings, OutFloorResult)
```

<a id="sym-271491"></a>

## UAirMovementUtils::TryMoveToFallAlongSurface

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/AirMovementUtils.cpp, строка 83 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS float UAirMovementUtils::TryMoveToFallAlongSurface(const FMovingComponentSet & MovingComps,const FVector & Delta,float PctOfDeltaToMove,const FQuat Rotation,const FVector & Normal,FHitResult & Hit,bool bHandleImpact,const FFloorCheckSettings & FloorCheckSettings,FFloorCheckResult & OutFloorResult,FMovementRecord & MoveRecord)
```

AST · строки 83–149

```
85 Вызывает OutFloorResult.Clear()
87 Если (!Hit.bBlockingHit)
89   Возвращает 0.f
92 Объявляет — float PctOfTimeUsed = 0.f;
93 Объявляет — const FVector OldHitNormal = Normal;
95 Объявляет — FVector SlideDelta = UMovementUtils::ComputeSlideDelta(MovingComps, Delta, PctOfDeltaToMove, Normal, Hit);
97 Если ((SlideDelta | Delta) > 0.f)
100   Вызывает UMovementUtils::TrySafeMoveUpdatedComponent(MovingComps, SlideDelta, Rotation, true, Hit, ETeleportType::None, MoveRecord)
102   Записывает в PctOfTimeUsed значение Hit.Time
103   Если (Hit.IsValidBlockingHit())
105     Объявляет — UMoverComponent* MoverComponent = MovingComps.MoverComponent.Get();
106     Объявляет — UPrimitiveComponent* UpdatedPrimitive = MovingComps.UpdatedPrimitive.Get();
109     Если (MoverComponent && bHandleImpact)
111       Объявляет — FMoverOnImpactParams ImpactParams(NAME_None, Hit, SlideDelta);
112       Вызывает MoverComponent->HandleImpact(ImpactParams)
116     Если (!IsValidLandingSpot(MovingComps, UpdatedPrimitive->GetComponentLocation(), Hit, FloorCheckSettings, OutFloorResult))
122       Записывает в SlideDelta значение UMovementUtils::ComputeTwoWallAdjustedDelta(MovingComps, SlideDelta, Hit, OldHitNormal)
125       Если (!SlideDelta.IsNearlyZero(UE::MoverUtils::SMALL_MOVE_DISTANCE) && (SlideDelta | Delta) > 0.f)
128         Вызывает UMovementUtils::TrySafeMoveUpdatedComponent(MovingComps, SlideDelta, Rotation, true, Hit, ETeleportType::None, MoveRecord)
129         Обновляет PctOfTimeUsed операцией += с (Hit.Time * (1.f - PctOfTimeUsed))
132         Если (MoverComponent && bHandleImpact && Hit.bBlockingHit)
134           Объявляет — FMoverOnImpactParams ImpactParams(NAME_None, Hit, SlideDelta);
135           Вызывает MoverComponent->HandleImpact(ImpactParams)
139         Вызывает IsValidLandingSpot(MovingComps, UpdatedPrimitive->GetComponentLocation(), Hit, FloorCheckSettings, OutFloorResult)
145   Возвращает FMath::Clamp(PctOfTimeUsed, 0.f, 1.f)
148 Возвращает 0.f
```

<a id="sym-271492"></a>

## UAirMovementUtils::TryMoveToFallAlongSurface

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/AirMovementUtils.cpp, строка 152 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS float UAirMovementUtils::TryMoveToFallAlongSurface(const FMovingComponentSet & MovingComps,const FVector & Delta,float PctOfDeltaToMove,const FQuat Rotation,const FVector & Normal,FHitResult & Hit,bool bHandleImpact,float FloorSweepDistance,float MaxWalkSlopeCosine,bool bUseFlatBaseForFloorChecks,FFloorCheckResult & OutFloorResult,FMovementRecord & MoveRecord,float PerchRadiusThreshold)
```

AST · строки 152–160

```
154 Объявляет — FFloorCheckSettings Settings;
155 Записывает в Settings.FloorSweepDistance значение FloorSweepDistance
156 Записывает в Settings.MaxWalkSlopeCosine значение MaxWalkSlopeCosine
157 Записывает в Settings.bUseFlatBaseForFloorChecks значение bUseFlatBaseForFloorChecks
158 Записывает в Settings.PerchRadiusThreshold значение PerchRadiusThreshold
159 Возвращает TryMoveToFallAlongSurface(MovingComps, Delta, PctOfDeltaToMove, Rotation, Normal, Hit, bHandleImpact, Settings, OutFloorResult, MoveRecord)
```

<a id="sym-271493"></a>

## UAirMovementUtils::TestFallingMoveAlongHitSurface

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/AirMovementUtils.cpp, строка 165 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS float UAirMovementUtils::TestFallingMoveAlongHitSurface(const FMovingComponentSet & MovingComps,const FVector & OriginalMoveDelta,const FVector & LocationAtHit,const FQuat & TargetRotation,bool bHandleImpact,const FFloorCheckSettings & FloorCheckSettings,FHitResult & InOutHit,FFloorCheckResult & OutFloorResult,FMovementRecord & InOutMoveRecord)
```

AST · строки 165–237

```
167 Вызывает OutFloorResult.Clear()
169 Если (!InOutHit.bBlockingHit)
171   Возвращает 0.f
174 Объявляет — float PctOfTimeUsed = 0.f;
175 Объявляет — float PctOfOrigDeltaToSlide = 1.f - InOutHit.Time;
176 Объявляет — const FVector OrigHitNormal = InOutHit.Normal;
178 Объявляет — FVector SlideDelta = UMovementUtils::ComputeSlideDelta(MovingComps, OriginalMoveDelta, PctOfOrigDeltaToSlide, OrigHitNormal, InOutHit);
180 Если ((SlideDelta | OriginalMoveDelta) > 0.f)
183   Вызывает UAsyncMovementUtils::TestDepenetratingMove(MovingComps, LocationAtHit, LocationAtHit + SlideDelta, TargetRotation, TargetRotation, /*bShouldSweep*/ true, InOutHit, InOutMoveRecord)
185   Записывает в PctOfTimeUsed значение InOutHit.Time
187   Если (InOutHit.IsValidBlockingHit())
189     Объявляет — UMoverComponent* MoverComponent = MovingComps.MoverComponent.Get();
190     Объявляет — const UPrimitiveComponent* UpdatedPrimitive = MovingComps.UpdatedPrimitive.Get();
193     Если (MoverComponent && bHandleImpact)
195       Объявляет — FMoverOnImpactParams ImpactParams(NAME_None, InOutHit, SlideDelta);
196       Вызывает MoverComponent->HandleImpact(ImpactParams)
199     Объявляет — const FVector LocationAfter1stSlide = InOutHit.TraceStart + ((InOutHit.TraceEnd - InOutHit.TraceStart) * InOutHit.Time);
202     Если (!UAirMovementUtils::IsValidLandingSpot(MovingComps, LocationAfter1stSlide, InOutHit, FloorCheckSettings, OutFloorResult))
208       Записывает в SlideDelta значение UMovementUtils::ComputeTwoWallAdjustedDelta(MovingComps, SlideDelta, InOutHit, OrigHitNormal)
211       Если (!SlideDelta.IsNearlyZero(UE::MoverUtils::SMALL_MOVE_DISTANCE) && (SlideDelta | OriginalMoveDelta) > 0.f)
214         Вызывает UAsyncMovementUtils::TestDepenetratingMove(MovingComps, LocationAfter1stSlide, LocationAfter1stSlide + SlideDelta, TargetRotation, TargetRotation, /*bShouldSweep*/ true, InOutHit, InOutMoveRecord)
215         Обновляет PctOfTimeUsed операцией += с (InOutHit.Time * (1.f - PctOfTimeUsed))
218         Если (MoverComponent && bHandleImpact && InOutHit.bBlockingHit)
220           Объявляет — FMoverOnImpactParams ImpactParams(NAME_None, InOutHit, SlideDelta);
221           Вызывает MoverComponent->HandleImpact(ImpactParams)
224         Объявляет — const FVector LocationAfter2ndSlide = InOutHit.TraceStart + ((InOutHit.TraceEnd - InOutHit.TraceStart) * InOutHit.Time);
227         Вызывает UAirMovementUtils::IsValidLandingSpot(MovingComps, LocationAfter2ndSlide, InOutHit, FloorCheckSettings, OutFloorResult)
233   Возвращает FMath::Clamp(PctOfTimeUsed, 0.f, 1.f)
236 Возвращает 0.f
```

<a id="sym-271494"></a>

## UAirMovementUtils::TestFallingMoveAlongHitSurface

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/AirMovementUtils.cpp, строка 240 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS float UAirMovementUtils::TestFallingMoveAlongHitSurface(const FMovingComponentSet & MovingComps,const FVector & OriginalMoveDelta,const FVector & LocationAtHit,const FQuat & TargetRotation,bool bHandleImpact,float FloorSweepDistance,float MaxWalkSlopeCosine,bool bUseFlatBaseForFloorChecks,FHitResult & InOutHit,FFloorCheckResult & OutFloorResult,FMovementRecord & InOutMoveRecord,float PerchRadiusThreshold)
```

AST · строки 240–248

```
242 Объявляет — FFloorCheckSettings Settings;
243 Записывает в Settings.FloorSweepDistance значение FloorSweepDistance
244 Записывает в Settings.MaxWalkSlopeCosine значение MaxWalkSlopeCosine
245 Записывает в Settings.bUseFlatBaseForFloorChecks значение bUseFlatBaseForFloorChecks
246 Записывает в Settings.PerchRadiusThreshold значение PerchRadiusThreshold
247 Возвращает TestFallingMoveAlongHitSurface(MovingComps, OriginalMoveDelta, LocationAtHit, TargetRotation, bHandleImpact, Settings, InOutHit, OutFloorResult, InOutMoveRecord)
```

<a id="sym-271495"></a>

## UAsyncMovementUtils::TestDepenetratingMove

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/AsyncMovementUtils.cpp, строка 23 · function

```
bool UAsyncMovementUtils::TestDepenetratingMove(const FMovingComponentSet & MovingComps,const FVector & StartLocation,const FVector & TargetLocation,const FQuat & StartRotation,const FQuat & TargetRotation,bool bShouldSweep,FHitResult & OutHit,FMovementRecord & InOutMoveRecord)
```

AST · строки 23–27

```
25 Объявляет — FMoverCollisionParams CollisionParams(MovingComps.UpdatedComponent.Get());
26 Возвращает TestDepenetratingMove(MovingComps, StartLocation, TargetLocation, StartRotation, TargetRotation, bShouldSweep, CollisionParams, OutHit, InOutMoveRecord)
```

<a id="sym-271496"></a>

## UAsyncMovementUtils::TestDepenetratingMove

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/AsyncMovementUtils.cpp, строка 30 · function

```
bool UAsyncMovementUtils::TestDepenetratingMove(const FMovingComponentSet & MovingComps,const FVector & StartLocation,const FVector & TargetLocation,const FQuat & StartRotation,const FQuat & TargetRotation,bool bShouldSweep,FMoverCollisionParams & CollisionParams,FHitResult & OutHit,FMovementRecord & InOutMoveRecord)
```

AST · строки 30–89

```
32 Объявляет — const USceneComponent* UpdatedComponent = MovingComps.UpdatedComponent.Get();
34 Если (!UpdatedComponent)
36   Вызывает OutHit.Reset(1.f)
37   Возвращает false
40 Объявляет — bool bDidMove = false;
42 Объявляет — FVector ResolvedStartLocation = StartLocation;
43 Объявляет — FVector CurrentLocation = StartLocation;
47 Объявляет — const EMoveComponentFlags IncludeBlockingOverlapsWithoutEvents = (MOVECOMP_NeverIgnoreBlockingOverlaps | MOVECOMP_DisableBlockingOverlapDispatch);
49 Объявляет — TGuardValue<EMoveComponentFlags> ScopedFlagRestore(CollisionParams.MoveComponentFlags, EMoveComponentFlags(CollisionParams.MoveComponentFlags | IncludeBlockingOverlapsWithoutEvents));
51 Записывает в bDidMove значение TestMoveComponent_Internal(MovingComps, ResolvedStartLocation, TargetLocation, StartRotation, TargetRotation, bShouldSweep, CollisionParams, OutHit)
53 Записывает в CurrentLocation значение ResolvedStartLocation + ((TargetLocation-ResolvedStartLocation) * OutHit.Time)
55 Вызывает UE_LOGF(LogMover, VeryVerbose, "TestDepenetratingMove: %ls (role %i) Delta=%ls DidMove=%i", *GetNameSafe(UpdatedComponent->GetOwner()), UpdatedComponent->GetOwnerRole(), *(TargetLocation- ResolvedStartLocation).ToCompactString(), bDidMove)
60 Если (OutHit.bStartPenetrating)
62   Объявляет — FVector AdjustmentToResolve = FVector::ZeroVector;
63   Если (FindMoveToResolveInitialPenetration_Internal(MovingComps, StartLocation, StartRotation, OutHit, CollisionParams, AdjustmentToResolve))
65     Записывает в ResolvedStartLocation значение StartLocation + AdjustmentToResolve
66     Записывает в CurrentLocation значение ResolvedStartLocation
68     Вызывает InOutMoveRecord.Append(FMovementSubstep(TestSafeDepenetrationSubstepName, AdjustmentToResolve, false))
71     Обновляет bDidMove операцией |= с TestMoveComponent_Internal(MovingComps, ResolvedStartLocation, TargetLocation, StartRotation, TargetRotation, bShouldSweep, CollisionParams, OutHit)
73     Вызывает UE_LOGF(LogMover, VeryVerbose, "TestDepenetratingMove retry: %ls (role %i) Delta=%ls DidMove=%i", *GetNameSafe(UpdatedComponent->GetOwner()), UpdatedComponent->GetOwnerRole(), *(TargetLocation - ResolvedStartLocation).ToCompactString(), bDidMove)
76     Если (bDidMove)
78       Записывает в CurrentLocation значение ResolvedStartLocation + ((TargetLocation - ResolvedStartLocation) * OutHit.Time)
83 Если (bDidMove)
85   Вызывает InOutMoveRecord.Append(FMovementSubstep(TestSafeMoveSubstepName, CurrentLocation - ResolvedStartLocation, true))
88 Возвращает bDidMove
```

<a id="sym-271497"></a>

## UAsyncMovementUtils::TestSlidingMoveAlongHitSurface

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/AsyncMovementUtils.cpp, строка 92 · function

```
float UAsyncMovementUtils::TestSlidingMoveAlongHitSurface(const FMovingComponentSet & MovingComps,const FVector & OriginalMoveDelta,const FVector & LocationAtHit,const FQuat & TargetRotation,FHitResult & InOutHit,FMovementRecord & InOutMoveRecord)
```

AST · строки 92–97

```
94 Объявляет — FMoverCollisionParams CollisionParams(MovingComps.UpdatedComponent.Get());
95 Возвращает TestSlidingMoveAlongHitSurface(MovingComps, OriginalMoveDelta, LocationAtHit, TargetRotation, CollisionParams, InOutHit, InOutMoveRecord)
```

<a id="sym-271498"></a>

## UAsyncMovementUtils::TestSlidingMoveAlongHitSurface

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/AsyncMovementUtils.cpp, строка 100 · function

```
float UAsyncMovementUtils::TestSlidingMoveAlongHitSurface(const FMovingComponentSet & MovingComps,const FVector & OriginalMoveDelta,const FVector & LocationAtHit,const FQuat & TargetRotation,FMoverCollisionParams & CollisionParams,FHitResult & InOutHit,FMovementRecord & InOutMoveRecord)
```

AST · строки 100–144

```
102 Если (!InOutHit.bBlockingHit)
104   Возвращает 0.f
107 Объявляет — float PctOfTimeUsed = 0.f;
108 Объявляет — float PctOfOrigDeltaToSlide = 1.f - InOutHit.Time;
109 Объявляет — const FVector OrigHitNormal = InOutHit.Normal;
111 Объявляет — FVector SlideDelta = UMovementUtils::ComputeSlideDelta(MovingComps, OriginalMoveDelta, PctOfOrigDeltaToSlide, OrigHitNormal, InOutHit);
113 Если ((SlideDelta | OriginalMoveDelta) > 0.f)
115   Вызывает TestDepenetratingMove(MovingComps, LocationAtHit, LocationAtHit+SlideDelta, TargetRotation, TargetRotation, /*bShouldSweep*/ true, CollisionParams, InOutHit, InOutMoveRecord)
117   Записывает в PctOfTimeUsed значение InOutHit.Time
119   Если (InOutHit.IsValidBlockingHit())
124     Записывает в SlideDelta значение UMovementUtils::ComputeTwoWallAdjustedDelta(MovingComps, SlideDelta, InOutHit, OrigHitNormal)
127     Если (!SlideDelta.IsNearlyZero(UE::MoverUtils::SMALL_MOVE_DISTANCE) && (SlideDelta | OriginalMoveDelta) > 0.f)
129       Объявляет — const FVector LocationAfter1stSlide = InOutHit.TraceStart + ((InOutHit.TraceEnd-InOutHit.TraceStart) * InOutHit.Time);
132       Вызывает TestDepenetratingMove(MovingComps, LocationAfter1stSlide, LocationAfter1stSlide + SlideDelta, TargetRotation, TargetRotation, /*bShouldSweep*/ true, CollisionParams, InOutHit, InOutMoveRecord)
133       Обновляет PctOfTimeUsed операцией += с (InOutHit.Time * (1.f - PctOfTimeUsed))
139   Возвращает FMath::Clamp(PctOfTimeUsed, 0.f, 1.f)
142 Возвращает 0.f
```

<a id="sym-271499"></a>

## UAsyncMovementUtils::FindMoveToResolveInitialPenetration_Internal

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/AsyncMovementUtils.cpp, строка 148 · function

```
bool UAsyncMovementUtils::FindMoveToResolveInitialPenetration_Internal(const FMovingComponentSet & MovingComps,const FVector & StartLocation,const FQuat & StartRotation,const FHitResult & PenetratingHit,FMoverCollisionParams & CollisionParams,FVector & OutAdjustmentDelta)
```

AST · строки 148–250

```
150 Если (ensureMsgf(PenetratingHit.bStartPenetrating, TEXT("Expected a hit that started penetrating. Will not attempt adjustment.")))
152   Если (!MovingComps.UpdatedComponent.IsValid() || !MovingComps.UpdatedPrimitive.IsValid())
154     Возвращает false
157   Объявляет — const USceneComponent* UpdatedComponent = MovingComps.UpdatedComponent.Get();
158   Объявляет — const UPrimitiveComponent* UpdatedPrimitive = MovingComps.UpdatedPrimitive.Get();
160   Объявляет — const AActor* ActorOwner = UpdatedPrimitive->GetOwner();
161   Если (!ActorOwner)
163     Возвращает false
166   Объявляет — FVector ProposedAdjustment = UMovementUtils::ComputePenetrationAdjustment(PenetratingHit);
167   Записывает в ProposedAdjustment значение UPlanarConstraintUtils::ConstrainDirectionToPlane(MovingComps.MoverComponent->GetPlanarConstraint(), ProposedAdjustment)
170   Если (!ProposedAdjustment.IsZero())
183     Объявляет — const float OverlapInflation = PenetrationOverlapCheckInflationCVar;
184     Объявляет — bool bEncroached = UMovementUtils::OverlapTest(UpdatedComponent, UpdatedPrimitive, PenetratingHit.TraceStart + ProposedAdjustment, StartRotation, UpdatedPrimitive->GetCollisionObjectType(), UpdatedPrimitive->GetCollisionShape(OverlapInflation), ActorOwner);
186     Если (!bEncroached)
189       Записывает в OutAdjustmentDelta значение ProposedAdjustment
190       Возвращает true
194     Объявляет — TGuardValue<EMoveComponentFlags> ScopedFlagRestore(CollisionParams.MoveComponentFlags, EMoveComponentFlags(CollisionParams.MoveComponentFlags & (~MOVECOMP_NeverIgnoreBlockingOverlaps)));
198     Объявляет — FHitResult SweepOutHit(1.f);
200     Объявляет — bool bMoved = TestMoveComponent_Internal(MovingComps, StartLocation, StartLocation + ProposedAdjustment, StartRotation, StartRotation, /* bShouldSweep */ true, CollisionParams, SweepOutHit);
202     Вызывает UE_LOGF(LogMover, VeryVerbose, "FindMoveToResolveInitialPenetration_Internal: %ls (role %i) Adjustment=%ls DidMove=%i", *GetNameSafe(UpdatedComponent->GetOwner()), UpdatedComponent->GetOwnerRole(), *ProposedAdjustment.ToCompactString(), bMoved)
206     Если (!bMoved && SweepOutHit.bStartPenetrating)
209       Объявляет — const FVector SecondMTD = UMovementUtils::ComputePenetrationAdjustment(SweepOutHit);
210       Объявляет — const FVector CombinedMTD = ProposedAdjustment + SecondMTD;
212       Если (SecondMTD != ProposedAdjustment && !CombinedMTD.IsZero())
214         Записывает в bMoved значение TestMoveComponent_Internal(MovingComps, StartLocation, StartLocation+CombinedMTD, StartRotation, StartRotation, /*bShouldSweep*/ true, CollisionParams, SweepOutHit)
216         Вызывает UE_LOGF(LogMover, VeryVerbose, "FindMoveToResolveInitialPenetration_Internal combined: %ls (role %i) CombinedAdjustment=%ls DidMove=%i", *GetNameSafe(UpdatedComponent->GetOwner()), UpdatedComponent->GetOwnerRole(), *CombinedMTD.ToCompactString(), bMoved)
223     Если (!bMoved)
225       Объявляет — const UMoverComponent* MoverComp = MovingComps.MoverComponent.Get();
228       Объявляет — const FVector FullMoveDelta = UPlanarConstraintUtils::ConstrainDirectionToPlane(MoverComp->GetPlanarConstraint(), (PenetratingHit.TraceEnd - PenetratingHit.TraceStart));
229       Если (!FullMoveDelta.IsZero())
231         Объявляет — const FVector TargetLocationWithAdjustment = StartLocation + ProposedAdjustment + FullMoveDelta;
232         Записывает в bMoved значение TestMoveComponent_Internal(MovingComps, StartLocation, TargetLocationWithAdjustment, StartRotation, StartRotation, /*bShouldSweep*/ true, CollisionParams, SweepOutHit)
234         Вызывает UE_LOGF(LogMover, VeryVerbose, "FindMoveToResolveInitialPenetration_Internal multiple: %ls (role %i) TargetLocationWithAdjustment=%ls DidMove=%i", *GetNameSafe(UpdatedComponent->GetOwner()), UpdatedComponent->GetOwnerRole(), *TargetLocationWithAdjustment.ToCompactString(), bMoved)
239     Если (bMoved)
241       Объявляет — const FVector FinalAdjustmentLocation = SweepOutHit.TraceStart + ((SweepOutHit.TraceEnd-SweepOutHit.TraceStart) * SweepOutHit.Time);
242       Записывает в OutAdjustmentDelta значение FinalAdjustmentLocation - StartLocation
243       Возвращает true
248 Записывает в OutAdjustmentDelta значение FVector::ZeroVector
249 Возвращает false
```

<a id="sym-271500"></a>

## ShouldIgnoreHitResult

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/AsyncMovementUtils.cpp, строка 252 · function

```
bool ShouldIgnoreHitResult(const UWorld * InWorld,FHitResult const & TestHit,FVector const & MovementDirDenormalized,const AActor * MovingActor,EMoveComponentFlags MoveFlags)
```

AST · строки 252–291

```
254 Если (TestHit.bBlockingHit)
257   Если ((MoveFlags & MOVECOMP_IgnoreBases) && MovingActor)
260     Объявляет — AActor const* const HitActor = TestHit.HitObjectHandle.FetchActor();
261     Если (HitActor)
263       Если (MovingActor->IsBasedOnActor(HitActor) || HitActor->IsBasedOnActor(MovingActor))
265         Возвращает true
272   Если ((TestHit.Distance < HitDistanceToleranceCVar || TestHit.bStartPenetrating) && !(MoveFlags & MOVECOMP_NeverIgnoreBlockingOverlaps))
274     Объявляет — const float DotTolerance = InitialOverlapToleranceCVar;
277     Объявляет — const FVector MovementDir = MovementDirDenormalized.GetSafeNormal();
278     Объявляет — const float MoveDot = (TestHit.ImpactNormal | MovementDir);
280     Объявляет — const bool bMovingOut = MoveDot > DotTolerance;
283     Если (bMovingOut)
285       Возвращает true
290 Возвращает false
```

<a id="sym-271501"></a>

## PullBackHit

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/AsyncMovementUtils.cpp, строка 294 · function

```
void PullBackHit(FHitResult & Hit,const float OrigMoveDist)
```

AST · строки 294–298

```
296 Объявляет — const float DesiredTimeBack = FMath::Clamp(0.1f, 0.1f / OrigMoveDist, 1.f / OrigMoveDist) + 0.001f;
297 Записывает в Hit.Time значение FMath::Clamp(Hit.Time - DesiredTimeBack, 0.f, 1.f)
```

<a id="sym-271502"></a>

## UAsyncMovementUtils::TestMoveComponent_Internal

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/AsyncMovementUtils.cpp, строка 304 · function

```
bool UAsyncMovementUtils::TestMoveComponent_Internal(const FMovingComponentSet & MovingComps,const FVector & StartLocation,const FVector & TargetLocation,const FQuat & StartRotation,const FQuat & TargetRotation,bool bShouldSweep,FMoverCollisionParams & CollisionParams,FHitResult & OutHit)
```

AST · строки 304–416

```
306 Объявляет — UPrimitiveComponent* UpdatedPrimitive = MovingComps.UpdatedPrimitive.Get();
307 Если (!UpdatedPrimitive)
309   Вызывает OutHit.Reset(1.f)
310   Возвращает false
313 Объявляет — FVector ConstrainedDelta = TargetLocation - StartLocation;
315 Если (MovingComps.MoverComponent.IsValid())
317   Записывает в ConstrainedDelta значение UPlanarConstraintUtils::ConstrainDirectionToPlane(MovingComps.MoverComponent->GetPlanarConstraint(), ConstrainedDelta)
320 Объявляет — const AActor* OwningActor = UpdatedPrimitive->GetOwner();
322 Объявляет — const FVector TraceStart = StartLocation;
323 Объявляет — const FVector TraceEnd = StartLocation + ConstrainedDelta;
324 Объявляет — float DeltaSizeSq = (TraceEnd - TraceStart).SizeSquared();
325 Объявляет — const FQuat InitialRotationQuat = StartRotation;
328 Если (!bShouldSweep)
330   Вызывает OutHit.Init(TraceStart, TraceEnd)
331   Возвращает true
335 Объявляет — constexpr float MinMovementDistSq = FMath::Square(4.f * UE_KINDA_SMALL_NUMBER);
336 Если (DeltaSizeSq <= MinMovementDistSq)
339   Если (TargetRotation.Equals(InitialRotationQuat, SCENECOMPONENT_QUAT_TOLERANCE))
341     Вызывает OutHit.Init(TraceStart, TraceEnd)
342     Возвращает true
345   Записывает в DeltaSizeSq значение 0.f
349 Объявляет — const bool bCollisionEnabled = UpdatedPrimitive->IsQueryCollisionEnabled();
350 Объявляет — UWorld* const MyWorld = UpdatedPrimitive->GetWorld();
351 Если (MyWorld && bCollisionEnabled && (DeltaSizeSq > 0.f))
353   Объявляет — TArray<FHitResult> AllHits;
355   Объявляет — TGuardValue<bool> GuardIgnoreTouches(CollisionParams.QueryParams.bIgnoreTouches, true);
357   Объявляет — const bool bHadBlockingHit = MyWorld->SweepMultiByChannel(AllHits, TraceStart, TraceEnd, InitialRotationQuat, CollisionParams.Channel, CollisionParams.Shape, CollisionParams.QueryParams, CollisionParams.ResponseParams);
360   Если (AllHits.Num() > 0)
362     Объявляет — const float DeltaSize = FMath::Sqrt(DeltaSizeSq);
363     Цикл — for (int32 HitIdx = 0; HitIdx < AllHits.Num(); HitIdx++)
365       Вызывает PullBackHit(AllHits[HitIdx], DeltaSize)
370   Если (bHadBlockingHit)
372     Объявляет — int32 BlockingHitIndex = INDEX_NONE;
373     Объявляет — float BlockingHitNormalDotDelta = UE_BIG_NUMBER;
375     Цикл — for (int32 HitIdx = 0; HitIdx < AllHits.Num(); ++HitIdx)
377       Объявляет — const FHitResult& TestHit = AllHits[HitIdx];
378       Если (TestHit.bBlockingHit)
380         Если (!ShouldIgnoreHitResult(MyWorld, TestHit, ConstrainedDelta, OwningActor, CollisionParams.MoveComponentFlags) && !UpdatedPrimitive->ShouldComponentIgnoreHitResult(TestHit, CollisionParams.MoveComponentFlags))
383           Если (TestHit.bStartPenetrating)
386             Объявляет — const float NormalDotDelta = (TestHit.ImpactNormal | ConstrainedDelta);
387             Если (NormalDotDelta < BlockingHitNormalDotDelta)
389               Записывает в BlockingHitNormalDotDelta значение NormalDotDelta
390               Записывает в BlockingHitIndex значение HitIdx
393           Иначе
393             Если (BlockingHitIndex == INDEX_NONE)
397               Записывает в BlockingHitIndex значение HitIdx
398               Выходит из ближайшего цикла или switch — break;
404     Если (BlockingHitIndex != INDEX_NONE)
406       Записывает в OutHit значение AllHits[BlockingHitIndex]
407       Возвращает OutHit.Time > 0.f
413 Вызывает OutHit.Init(TraceStart, TraceEnd)
414 Возвращает true
```

<a id="sym-271503"></a>

## FRelativeBaseInfo::Clear

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/BasedMovementUtils.cpp, строка 15 · function

```
void FRelativeBaseInfo::Clear()
```

AST · строки 15–23

```
17 Записывает в MovementBase значение nullptr
18 Записывает в BoneName значение NAME_None
19 Записывает в Location значение FVector::ZeroVector
20 Записывает в Rotation значение FQuat::Identity
21 Записывает в ContactLocalPosition значение FVector::ZeroVector
22 Записывает в WorldspaceOffsetFromContactPos значение FVector::ZeroVector
```

<a id="sym-271504"></a>

## FRelativeBaseInfo::HasRelativeInfo

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/BasedMovementUtils.cpp, строка 25 · function

```
bool FRelativeBaseInfo::HasRelativeInfo() const
```

Результат определяет оператор != для левого операнда MovementBase и правого операнда nullptr.

AST · строки 25–28

```
27 Возвращает MovementBase != nullptr
```

<a id="sym-271505"></a>

## FRelativeBaseInfo::UsesSameBase

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/BasedMovementUtils.cpp, строка 30 · function

```
bool FRelativeBaseInfo::UsesSameBase(const FRelativeBaseInfo & Other) const
```

AST · строки 30–33

```
32 Возвращает UsesSameBase(Other.MovementBase.Get(), Other.BoneName)
```

<a id="sym-271506"></a>

## FRelativeBaseInfo::UsesSameBase

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/BasedMovementUtils.cpp, строка 35 · function

```
bool FRelativeBaseInfo::UsesSameBase(const UPrimitiveComponent * OtherComp,FName OtherBoneName) const
```

AST · строки 35–40

```
37 Возвращает HasRelativeInfo() && (MovementBase == OtherComp) && (BoneName == OtherBoneName)
```

<a id="sym-271507"></a>

## FRelativeBaseInfo::SetFromFloorResult

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/BasedMovementUtils.cpp, строка 42 · function

```
void FRelativeBaseInfo::SetFromFloorResult(const FFloorCheckResult & FloorTestResult,const FVector ObjectWorldLocation,const FVector UpDir)
```

AST с фрагментами · строки 42–74

```
44 Объявляет — bool bDidSucceed = false;
46 Если (FloorTestResult.bWalkableFloor)
48   Записывает в MovementBase значение FloorTestResult.HitResult.GetComponent()
50   Если (MovementBase.IsValid())
52     Записывает в BoneName значение FloorTestResult.HitResult.BoneName
54     Если (UBasedMovementUtils::GetMovementBaseTransform(MovementBase.Get(), BoneName, OUT Location, OUT Rotation))
57       Объявляет — FVector ContactPositionInWorldSpace = FMath::ClosestPointOnInfiniteLine(FloorTestResult.HitResult.TraceStart, FloorTestResult.HitResult.TraceEnd, FloorTestResult.HitResult.ImpactPoint);
61       Если (UBasedMovementUtils::TransformWorldLocationToBased(MovementBase.Get(), BoneName, ContactPositionInWorldSpace, OUT ContactLocalPosition))
63         Записывает в WorldspaceOffsetFromContactPos значение (ObjectWorldLocation - ContactPositionInWorldSpace).ProjectOnToNormal(UpDir)
64         Записывает в bDidSucceed значение true
70 Если (!bDidSucceed)
72   Вызывает Clear()
```

<a id="sym-271508"></a>

## FRelativeBaseInfo::UpdateToLatestBaseTransform

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/BasedMovementUtils.cpp, строка 76 · function

```
void FRelativeBaseInfo::UpdateToLatestBaseTransform()
```

AST с фрагментами · строки 76–82

```
78 Если (!UBasedMovementUtils::GetMovementBaseTransform(MovementBase.Get(), BoneName, OUT Location, OUT Rotation))
80   Вызывает Clear()
```

<a id="sym-271509"></a>

## FRelativeBaseInfo::ToString

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/BasedMovementUtils.cpp, строка 85 · function

```
FString FRelativeBaseInfo::ToString() const
```

AST · строки 85–98

```
87 Если (MovementBase.IsValid())
89   Возвращает FString::Printf(TEXT("Base: %s, Loc: %s, Rot: %s, LocalContact: %s, WSContactOffset: %s"), *GetNameSafe(MovementBase->GetOwner()), *Location.ToCompactString(), *Rotation.Rotator().ToCompactString(), *ContactLocalPosition.ToCompactString(), *WorldspaceOffsetFromContactPos.ToCompactString())
97 Возвращает FString(TEXT("Base: NULL"))
```

<a id="sym-271510"></a>

## UBasedMovementUtils::IsADynamicBase

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/BasedMovementUtils.cpp, строка 100 · function

```
bool UBasedMovementUtils::IsADynamicBase(const UPrimitiveComponent * MovementBase)
```

AST · строки 100–103

```
102 Возвращает (MovementBase && MovementBase->Mobility == EComponentMobility::Movable)
```

<a id="sym-271511"></a>

## UBasedMovementUtils::IsBaseSimulatingPhysics

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/BasedMovementUtils.cpp, строка 105 · function

```
bool UBasedMovementUtils::IsBaseSimulatingPhysics(const UPrimitiveComponent * MovementBase)
```

AST · строки 105–115

```
107 Объявляет — bool bBaseIsSimulatingPhysics = false;
108 Объявляет — const USceneComponent* AttachParent = MovementBase;
109 Цикл с условием — while (!bBaseIsSimulatingPhysics && AttachParent)
111   Записывает в bBaseIsSimulatingPhysics значение AttachParent->IsSimulatingPhysics()
112   Записывает в AttachParent значение AttachParent->GetAttachParent()
114 Возвращает bBaseIsSimulatingPhysics
```

<a id="sym-271512"></a>

## UBasedMovementUtils::GetMovementBaseTransform

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/BasedMovementUtils.cpp, строка 118 · function

```
bool UBasedMovementUtils::GetMovementBaseTransform(const UPrimitiveComponent * MovementBase,const FName BoneName,FVector & OutLocation,FQuat & OutQuat)
```

AST · строки 118–146

```
120 Если (MovementBase)
122   Объявляет — bool bBoneNameIsInvalid = false;
124   Если (BoneName != NAME_None)
127     Если (MovementBase->DoesSocketExist(BoneName))
129       Вызывает MovementBase->GetSocketWorldLocationAndRotation(BoneName, OutLocation, OutQuat)
130       Возвращает true
133     Записывает в bBoneNameIsInvalid значение true
134     Вызывает UE_LOGF(LogMover, Warning, "GetMovementBaseTransform(): Invalid bone or socket '%ls' for PrimitiveComponent base %ls. Using component's root transform instead.", *BoneName.ToString(), *GetPathNameSafe(MovementBase))
137   Записывает в OutLocation значение MovementBase->GetComponentLocation()
138   Записывает в OutQuat значение MovementBase->GetComponentQuat()
139   Возвращает !bBoneNameIsInvalid
143 Записывает в OutLocation значение FVector::ZeroVector
144 Записывает в OutQuat значение FQuat::Identity
145 Возвращает false
```

<a id="sym-271513"></a>

## UBasedMovementUtils::GetMovementBaseVelocity

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/BasedMovementUtils.cpp, строка 148 · function

```
bool UBasedMovementUtils::GetMovementBaseVelocity(const UPrimitiveComponent * MovementBase,FVector & OutWorldVelocity)
```

AST · строки 148–167

```
150 Если (MovementBase)
152   Если (const UMoverComponent* BaseMoverComp = MovementBase->GetOwner()->GetComponentByClass<UMoverComponent>())
154     Записывает в OutWorldVelocity значение BaseMoverComp->GetVelocity()
156   Иначе
158     Записывает в OutWorldVelocity значение MovementBase->GetComponentVelocity()
162   Возвращает true
165 Записывает в OutWorldVelocity значение FVector::ZeroVector
166 Возвращает false
```

<a id="sym-271514"></a>

## UBasedMovementUtils::GetMovementBaseVelocityAtPoint

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/BasedMovementUtils.cpp, строка 169 · function

```
bool UBasedMovementUtils::GetMovementBaseVelocityAtPoint(const UPrimitiveComponent * MovementBase,const FVector & WorldPoint,FVector & OutWorldVelocity)
```

AST · строки 169–179

```
171 Если (MovementBase)
173   Записывает в OutWorldVelocity значение MovementBase->GetPhysicsLinearVelocityAtPoint(WorldPoint)
174   Возвращает true
177 Записывает в OutWorldVelocity значение FVector::ZeroVector
178 Возвращает false
```

<a id="sym-271515"></a>

## UBasedMovementUtils::TransformBasedLocationToWorld

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/BasedMovementUtils.cpp, строка 182 · function

```
bool UBasedMovementUtils::TransformBasedLocationToWorld(const UPrimitiveComponent * MovementBase,const FName BoneName,FVector LocalLocation,FVector & OutLocationWorldSpace)
```

AST · строки 182–194

```
184 Объявляет — FVector BaseLocation;
185 Объявляет — FQuat BaseQuat;
187 Если (GetMovementBaseTransform(MovementBase, BoneName, /*out*/ BaseLocation, /*out*/ BaseQuat))
189   Вызывает TransformLocationToWorld(BaseLocation, BaseQuat, LocalLocation, OutLocationWorldSpace)
190   Возвращает true
193 Возвращает false
```

<a id="sym-271516"></a>

## UBasedMovementUtils::TransformWorldLocationToBased

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/BasedMovementUtils.cpp, строка 197 · function

```
bool UBasedMovementUtils::TransformWorldLocationToBased(const UPrimitiveComponent * MovementBase,const FName BoneName,FVector WorldSpaceLocation,FVector & OutLocalLocation)
```

AST · строки 197–208

```
199 Объявляет — FVector BaseLocation;
200 Объявляет — FQuat BaseQuat;
201 Если (GetMovementBaseTransform(MovementBase, BoneName, /*out*/ BaseLocation, /*out*/ BaseQuat))
203   Вызывает TransformLocationToLocal(BaseLocation, BaseQuat, WorldSpaceLocation, OutLocalLocation)
204   Возвращает true
207 Возвращает false
```

<a id="sym-271517"></a>

## UBasedMovementUtils::TransformBasedDirectionToWorld

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/BasedMovementUtils.cpp, строка 211 · function

```
bool UBasedMovementUtils::TransformBasedDirectionToWorld(const UPrimitiveComponent * MovementBase,const FName BoneName,FVector LocalDirection,FVector & OutDirectionWorldSpace)
```

AST · строки 211–222

```
213 Объявляет — FVector IgnoredLocation;
214 Объявляет — FQuat BaseQuat;
215 Если (GetMovementBaseTransform(MovementBase, BoneName, /*out*/ IgnoredLocation, /*out*/ BaseQuat))
217   Вызывает TransformDirectionToWorld(BaseQuat, LocalDirection, OutDirectionWorldSpace)
218   Возвращает true
221 Возвращает false
```

<a id="sym-271518"></a>

## UBasedMovementUtils::TransformWorldDirectionToBased

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/BasedMovementUtils.cpp, строка 225 · function

```
bool UBasedMovementUtils::TransformWorldDirectionToBased(const UPrimitiveComponent * MovementBase,const FName BoneName,FVector WorldSpaceDirection,FVector & OutLocalDirection)
```

AST · строки 225–236

```
227 Объявляет — FVector IgnoredLocation;
228 Объявляет — FQuat BaseQuat;
229 Если (GetMovementBaseTransform(MovementBase, BoneName, /*out*/ IgnoredLocation, /*out*/ BaseQuat))
231   Вызывает TransformDirectionToLocal(BaseQuat, WorldSpaceDirection, OutLocalDirection)
232   Возвращает true
235 Возвращает false
```

<a id="sym-271519"></a>

## UBasedMovementUtils::TransformBasedRotatorToWorld

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/BasedMovementUtils.cpp, строка 239 · function

```
bool UBasedMovementUtils::TransformBasedRotatorToWorld(const UPrimitiveComponent * MovementBase,const FName BoneName,FRotator LocalRotator,FRotator & OutWorldSpaceRotator)
```

AST · строки 239–251

```
241 Объявляет — FVector IgnoredLocation;
242 Объявляет — FQuat BaseQuat;
244 Если (GetMovementBaseTransform(MovementBase, BoneName, /*out*/ IgnoredLocation, /*out*/ BaseQuat))
246   Вызывает TransformRotatorToWorld(BaseQuat, LocalRotator, OutWorldSpaceRotator)
247   Возвращает true
250 Возвращает false
```

<a id="sym-271520"></a>

## UBasedMovementUtils::TransformWorldRotatorToBased

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/BasedMovementUtils.cpp, строка 254 · function

```
bool UBasedMovementUtils::TransformWorldRotatorToBased(const UPrimitiveComponent * MovementBase,const FName BoneName,FRotator WorldSpaceRotator,FRotator & OutLocalRotator)
```

AST · строки 254–264

```
256 Объявляет — FVector IgnoredLocation;
257 Объявляет — FQuat BaseQuat;
258 Если (GetMovementBaseTransform(MovementBase, BoneName, /*out*/ IgnoredLocation, /*out*/ BaseQuat))
260   Вызывает TransformRotatorToLocal(BaseQuat, WorldSpaceRotator, OutLocalRotator)
261   Возвращает true
263 Возвращает false
```

<a id="sym-271521"></a>

## UBasedMovementUtils::TransformLocationToWorld

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/BasedMovementUtils.cpp, строка 267 · function

```
void UBasedMovementUtils::TransformLocationToWorld(FVector BasePos,FQuat BaseQuat,FVector LocalLocation,FVector & OutLocationWorldSpace)
```

AST · строки 267–270

```
269 Записывает в OutLocationWorldSpace значение FTransform(BaseQuat, BasePos).TransformPositionNoScale(LocalLocation)
```

<a id="sym-271522"></a>

## UBasedMovementUtils::TransformLocationToLocal

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/BasedMovementUtils.cpp, строка 272 · function

```
void UBasedMovementUtils::TransformLocationToLocal(FVector BasePos,FQuat BaseQuat,FVector WorldSpaceLocation,FVector & OutLocalLocation)
```

AST · строки 272–275

```
274 Записывает в OutLocalLocation значение FTransform(BaseQuat, BasePos).InverseTransformPositionNoScale(WorldSpaceLocation)
```

<a id="sym-271523"></a>

## UBasedMovementUtils::TransformDirectionToWorld

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/BasedMovementUtils.cpp, строка 277 · function

```
void UBasedMovementUtils::TransformDirectionToWorld(FQuat BaseQuat,FVector LocalDirection,FVector & OutDirectionWorldSpace)
```

AST · строки 277–280

```
279 Записывает в OutDirectionWorldSpace значение BaseQuat.RotateVector(LocalDirection)
```

<a id="sym-271524"></a>

## UBasedMovementUtils::TransformDirectionToLocal

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/BasedMovementUtils.cpp, строка 282 · function

```
void UBasedMovementUtils::TransformDirectionToLocal(FQuat BaseQuat,FVector WorldSpaceDirection,FVector & OutLocalDirection)
```

AST · строки 282–285

```
284 Записывает в OutLocalDirection значение BaseQuat.UnrotateVector(WorldSpaceDirection)
```

<a id="sym-271525"></a>

## UBasedMovementUtils::TransformRotatorToWorld

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/BasedMovementUtils.cpp, строка 287 · function

```
void UBasedMovementUtils::TransformRotatorToWorld(FQuat BaseQuat,FRotator LocalRotator,FRotator & OutWorldSpaceRotator)
```

AST · строки 287–291

```
289 Объявляет — FQuat LocalQuat(LocalRotator);
290 Записывает в OutWorldSpaceRotator значение (BaseQuat * LocalQuat).Rotator()
```

<a id="sym-271526"></a>

## UBasedMovementUtils::TransformRotatorToLocal

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/BasedMovementUtils.cpp, строка 293 · function

```
void UBasedMovementUtils::TransformRotatorToLocal(FQuat BaseQuat,FRotator WorldSpaceRotator,FRotator & OutLocalRotator)
```

AST · строки 293–297

```
295 Объявляет — FQuat WorldQuat(WorldSpaceRotator);
296 Записывает в OutLocalRotator значение (BaseQuat.Inverse() * WorldQuat).Rotator()
```

<a id="sym-271527"></a>

## UBasedMovementUtils::ApplyMovementBaseChange

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/BasedMovementUtils.cpp, строка 299 · function

```
FRelativeBaseInfo UBasedMovementUtils::ApplyMovementBaseChange(UMoverComponent * TargetMoverComp,const FRelativeBaseInfo & PriorBaseInfo,bool bIgnoreBaseRotation)
```

AST с фрагментами · строки 299–405

```
302 Если (!PriorBaseInfo.HasRelativeInfo())
304   Возвращает PriorBaseInfo
307 Объявляет — FRelativeBaseInfo CurrentBaseInfo = PriorBaseInfo;
308 Вызывает CurrentBaseInfo.UpdateToLatestBaseTransform()
310 Если (!CurrentBaseInfo.HasRelativeInfo())
312   Возвращает CurrentBaseInfo
316 Объявляет — const FQuatRotationTranslationMatrix CurrentBaseLocalToWorld(CurrentBaseInfo.Rotation, CurrentBaseInfo.Location);
322 Объявляет — const FVector CurrentWorldBaseContactPos = CurrentBaseLocalToWorld.TransformPosition(CurrentBaseInfo.ContactLocalPosition);
323 Объявляет — const FVector TargetWorldPos = CurrentWorldBaseContactPos + CurrentBaseInfo.WorldspaceOffsetFromContactPos;
325 Объявляет — USceneComponent* UpdatedComponent = TargetMoverComp->GetUpdatedComponent();
326 Объявляет — const FVector OldWorldPos = UpdatedComponent->GetComponentLocation();
327 Объявляет — const FVector WorldBaseMovementDelta = TargetWorldPos - OldWorldPos;
329 Объявляет — FQuat WorldTargetQuat = UpdatedComponent->GetComponentQuat();
332 Если (!bIgnoreBaseRotation && !CurrentBaseInfo.Rotation.Equals(PriorBaseInfo.Rotation, UE_SMALL_NUMBER))
337   Объявляет — FQuat DeltaQuat = CurrentBaseInfo.Rotation * PriorBaseInfo.Rotation.Inverse();
338   Записывает в WorldTargetQuat значение DeltaQuat * WorldTargetQuat
340   Объявляет — FVector TargetForwVector = WorldTargetQuat.GetForwardVector();
341   Записывает в TargetForwVector значение FVector::VectorPlaneProject(TargetForwVector, -TargetMoverComp->GetUpDirection())
342   Вызывает TargetForwVector.Normalize()
344   Объявляет — FVector TargetRightVector = WorldTargetQuat.GetRightVector();
345   Записывает в TargetRightVector значение FVector::VectorPlaneProject(TargetRightVector, -TargetMoverComp->GetUpDirection())
346   Вызывает TargetRightVector.Normalize()
348   Записывает в WorldTargetQuat значение UKismetMathLibrary::MakeRotFromXY(TargetForwVector, TargetRightVector).Quaternion()
351 Объявляет — const FTransform OldTransform = UpdatedComponent->GetComponentTransform();
352 Объявляет — FTransform NewTransform = OldTransform;
354 Если (!WorldBaseMovementDelta.IsZero() || WorldTargetQuat != UpdatedComponent->GetComponentQuat())
356   Объявляет — EMoveComponentFlags MoveComponentFlags = MOVECOMP_IgnoreBases | MOVECOMP_DisableBlockingOverlapDispatch;
357   Объявляет — const bool bSweep = true;
358   Объявляет — FHitResult MoveHitResult;
360   Объявляет — bool bDidMove = UMovementUtils::TryMoveUpdatedComponent_Internal(FMovingComponentSet(TargetMoverComp), WorldBaseMovementDelta, WorldTargetQuat, bSweep, MoveComponentFlags, &MoveHitResult, ETeleportType::None);
362   Записывает в NewTransform значение UpdatedComponent->GetComponentTransform()
363   Объявляет — const FVector NewWorldPos = NewTransform.GetLocation();
367   Объявляет — const FVector RemainingWorldDelta = (OldWorldPos + WorldBaseMovementDelta) - NewWorldPos;
369   Если (!RemainingWorldDelta.IsNearlyZero())
373     Объявляет — FVector RemainingLocalDelta;
374     Вызывает UBasedMovementUtils::TransformDirectionToLocal(CurrentBaseInfo.Rotation, RemainingWorldDelta, OUT RemainingLocalDelta)
377     Обновляет CurrentBaseInfo.ContactLocalPosition операцией -= с RemainingLocalDelta
381   Объявляет — FRollbackBlackboardExternalWrapper RollbackBlackboard = TargetMoverComp->GetRollbackBlackboardExternal();
383   Объявляет — FTransform AccumulatedTransformDelta = FTransform::Identity;
385   Если (!RollbackBlackboard.TryGet(CommonBlackboard::AccumulatedBasedTransformDelta, AccumulatedTransformDelta))
387     Если (!RollbackBlackboard.HasEntry(CommonBlackboard::AccumulatedBasedTransformDelta))
389       Объявляет — URollbackBlackboard::EntrySettings AccumTransformDeltaSettings = URollbackBlackboardLibrary::MakeSingleFrameEntrySettings();
390       Записывает в AccumTransformDeltaSettings.PersistencePolicy значение EBlackboardPersistencePolicy::ThroughNextFrame
391       Вызывает RollbackBlackboard.CreateEntry<FTransform>(CommonBlackboard::AccumulatedBasedTransformDelta, AccumTransformDeltaSettings)
395   Объявляет — const FVector DiffInWorldPos = NewTransform.GetLocation() - OldTransform.GetLocation();
396   Объявляет — const FQuat DiffInWorldQuat = NewTransform.GetRotation() * OldTransform.GetRotation().Inverse();
398   Вызывает AccumulatedTransformDelta.AddToTranslation(DiffInWorldPos)
399   Вызывает AccumulatedTransformDelta.SetRotation((DiffInWorldQuat * AccumulatedTransformDelta.GetRotation()).GetNormalized())
401   Вызывает RollbackBlackboard.TrySet(CommonBlackboard::AccumulatedBasedTransformDelta, AccumulatedTransformDelta)
404 Возвращает CurrentBaseInfo
```

<a id="sym-271528"></a>

## UBasedMovementUtils::AddTickDependency

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/BasedMovementUtils.cpp, строка 407 · function

```
void UBasedMovementUtils::AddTickDependency(FTickFunction & BasedObjectTick,UPrimitiveComponent * NewBase)
```

AST · строки 407–439

```
409 Если (NewBase && IsADynamicBase(NewBase))
411   Если (NewBase->PrimaryComponentTick.bCanEverTick)
413     Вызывает BasedObjectTick.AddPrerequisite(NewBase, NewBase->PrimaryComponentTick)
416   Объявляет — AActor* NewBaseOwner = NewBase->GetOwner();
417   Если (NewBaseOwner)
419     Если (NewBaseOwner->PrimaryActorTick.bCanEverTick)
421       Вызывает BasedObjectTick.AddPrerequisite(NewBaseOwner, NewBaseOwner->PrimaryActorTick)
425     Перебор — for (UActorComponent* Component : NewBaseOwner->GetComponents())
428       Если (Component && Component->PrimaryComponentTick.bCanEverTick && Component->PrimaryComponentTick.TickGroup <= BasedObjectTick.TickGroup)
430         Вызывает BasedObjectTick.AddPrerequisite(Component, Component->PrimaryComponentTick)
435 Иначе
437   Вызывает UE_LOGF(LogMover, Warning, "Attempted to AddTickDependency on an invalid or non-dynamic base: %ls", *GetNameSafe(NewBase))
```

<a id="sym-271529"></a>

## UBasedMovementUtils::RemoveTickDependency

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/BasedMovementUtils.cpp, строка 441 · function

```
void UBasedMovementUtils::RemoveTickDependency(FTickFunction & BasedObjectTick,UPrimitiveComponent * OldBase)
```

AST · строки 441–461

```
443 Если (OldBase)
445   Вызывает BasedObjectTick.RemovePrerequisite(OldBase, OldBase->PrimaryComponentTick)
447   Если (AActor* OldBaseOwner = OldBase->GetOwner())
449     Вызывает BasedObjectTick.RemovePrerequisite(OldBaseOwner, OldBaseOwner->PrimaryActorTick)
452     Перебор — for (UActorComponent* Component : OldBaseOwner->GetComponents())
454       Если (Component && Component->PrimaryComponentTick.bCanEverTick)
456         Вызывает BasedObjectTick.RemovePrerequisite(Component, Component->PrimaryComponentTick)
```

<a id="sym-271530"></a>

## UBasedMovementUtils::UpdateSimpleBasedMovement

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/BasedMovementUtils.cpp, строка 464 · function

```
void UBasedMovementUtils::UpdateSimpleBasedMovement(UMoverComponent * TargetMoverComp)
```

AST с фрагментами · строки 464–608

```
466 Если (!TargetMoverComp)
468   Завершает вызов без значения
471 Объявляет — UMoverBlackboard* SimBlackboard = TargetMoverComp->GetSimBlackboard_Mutable();
472 Объявляет — USceneComponent* UpdatedComponent = TargetMoverComp->UpdatedComponent;
474 Объявляет — bool bIgnoreBaseRotation = false;
476 Если (const UCommonLegacyMovementSettings* CommonSettings = TargetMoverComp->FindSharedSettings<UCommonLegacyMovementSettings>())
478   Записывает в bIgnoreBaseRotation значение CommonSettings->bIgnoreBaseRotation
481 Объявляет — bool bDidPerformBasedMovement = false;
482 Операция — ON_SCOPE_EXIT { if (!bDidPerformBasedMovement) { SimBlackboard->Invalidate(CommonBlackboard::LastFoundDynamicMovementBase); } }
492 Объявляет — FRelativeBaseInfo PriorBaseInfo;
494 Объявляет — const bool bHasPriorBaseInfo = SimBlackboard->TryGet(CommonBlackboard::LastFoundDynamicMovementBase, PriorBaseInfo);
497 Если (!ensureMsgf(bHasPriorBaseInfo, TEXT("No information about the prior movement base info. Nothing we can do.")))
499   Завершает вызов без значения
504 Объявляет — FRelativeBaseInfo CurrentBaseInfo = UBasedMovementUtils::ApplyMovementBaseChange(TargetMoverComp, PriorBaseInfo, bIgnoreBaseRotation);
512 Объявляет — FMoverSyncState PendingSimSyncState;
513 Если (TargetMoverComp->BackendLiaisonComp->ReadPendingSyncState(OUT PendingSimSyncState))
516   Если (FMoverDefaultSyncState* PendingMoverState = PendingSimSyncState.SyncStateCollection.FindMutableDataByType<FMoverDefaultSyncState>())
518     Объявляет — FTransform OldSyncTransformWs = PendingMoverState->GetTransform_WorldSpace();
519     Объявляет — FTransform NewSyncTransformWs = UpdatedComponent->GetComponentTransform();
521     Вызывает PendingMoverState->SetTransforms_WorldSpace( NewSyncTransformWs.GetLocation(), NewSyncTransformWs.GetRotation().Rotator(), PendingMoverState->GetVelocity_WorldSpace(), // keep same velocity and base PendingMoverState->GetAngularVelocityDegrees_WorldSpace(), PendingMoverState->GetMovementBase(), PendingMoverState->GetMovementBaseBoneName())
528     Вызывает TargetMoverComp->BackendLiaisonComp->WritePendingSyncState(PendingSimSyncState)
531     Если (TargetMoverComp->SmoothingMode != EMoverSmoothingMode::None)
533       Объявляет — const FTransform OldToNewTransform = NewSyncTransformWs.GetRelativeTransform(OldSyncTransformWs);
536       Объявляет — FMoverSyncState PresentationSyncState;
537       Если (TargetMoverComp->BackendLiaisonComp->ReadPresentationSyncState(OUT PresentationSyncState))
539         Если (FMoverDefaultSyncState* PresentationMoverState = PresentationSyncState.SyncStateCollection.FindMutableDataByType<FMoverDefaultSyncState>())
541           Записывает в OldSyncTransformWs значение PresentationMoverState->GetTransform_WorldSpace()
542           Записывает в NewSyncTransformWs значение OldToNewTransform * OldSyncTransformWs
544           Вызывает PresentationMoverState->SetTransforms_WorldSpace( NewSyncTransformWs.GetLocation(), NewSyncTransformWs.GetRotation().Rotator(), PresentationMoverState->GetVelocity_WorldSpace(), // keep same velocity and base PresentationMoverState->GetAngularVelocityDegrees_WorldSpace(), PresentationMoverState->GetMovementBase(), PresentationMoverState->GetMovementBaseBoneName())
551           Вызывает TargetMoverComp->BackendLiaisonComp->WritePresentationSyncState(PresentationSyncState)
556       Объявляет — FMoverSyncState PrevPresentationSyncState;
557       Если (TargetMoverComp->BackendLiaisonComp->ReadPrevPresentationSyncState(OUT PrevPresentationSyncState))
559         Если (FMoverDefaultSyncState* PrevPresentationMoverState = PrevPresentationSyncState.SyncStateCollection.FindMutableDataByType<FMoverDefaultSyncState>())
561           Записывает в OldSyncTransformWs значение PrevPresentationMoverState->GetTransform_WorldSpace()
562           Записывает в NewSyncTransformWs значение OldToNewTransform * OldSyncTransformWs
564           Вызывает PrevPresentationMoverState->SetTransforms_WorldSpace( NewSyncTransformWs.GetLocation(), NewSyncTransformWs.GetRotation().Rotator(), PrevPresentationMoverState->GetVelocity_WorldSpace(), // keep same velocity and base PrevPresentationMoverState->GetAngularVelocityDegrees_WorldSpace(), PrevPresentationMoverState->GetMovementBase(), PrevPresentationMoverState->GetMovementBaseBoneName())
571           Вызывает TargetMoverComp->BackendLiaisonComp->WritePrevPresentationSyncState(PrevPresentationSyncState)
578 Вызывает SimBlackboard->Set(CommonBlackboard::LastFoundDynamicMovementBase, CurrentBaseInfo)
579 Записывает в bDidPerformBasedMovement значение true
584 Объявляет — FRollbackBlackboardExternalWrapper RollbackBlackboard = TargetMoverComp->GetRollbackBlackboardExternal();
585 Объявляет — FMoverTimeStep CurrentTimeStep = TargetMoverComp->GetLastTimeStep();
586 Объявляет — FMoverTimeStep LastBasedMovementAppliedEventTimeStep;
588 Если (!RollbackBlackboard.TryGet(CommonBlackboard::LastBasedMovementAppliedEventTime, LastBasedMovementAppliedEventTimeStep))
590   Объявляет — URollbackBlackboard::EntrySettings LastAppliedEvtSettings = URollbackBlackboardLibrary::MakeSingleFrameEntrySettings();
591   Записывает в LastAppliedEvtSettings.PersistencePolicy значение EBlackboardPersistencePolicy::Forever
592   Вызывает RollbackBlackboard.CreateEntry<FMoverTimeStep>(CommonBlackboard::LastBasedMovementAppliedEventTime, LastAppliedEvtSettings)
594   Вызывает RollbackBlackboard.TrySet(CommonBlackboard::LastBasedMovementAppliedEventTime, CurrentTimeStep)
598 Если (CurrentTimeStep.ServerFrame > LastBasedMovementAppliedEventTimeStep.ServerFrame)
600   Объявляет — FTransform AccumulatedTransformDelta = FTransform::Identity;
601   Вызывает RollbackBlackboard.TryGet(CommonBlackboard::AccumulatedBasedTransformDelta, AccumulatedTransformDelta)
603   Вызывает TargetMoverComp->OnBasedMovementApplied.Broadcast(AccumulatedTransformDelta, CurrentTimeStep)
605   Вызывает RollbackBlackboard.TrySet(CommonBlackboard::AccumulatedBasedTransformDelta, FTransform::Identity)
606   Вызывает RollbackBlackboard.TrySet(CommonBlackboard::LastBasedMovementAppliedEventTime, CurrentTimeStep)
```

<a id="sym-271531"></a>

## FMoverDynamicBasedMovementTickFunction::ExecuteTick

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/BasedMovementUtils.cpp, строка 614 · function

```
void FMoverDynamicBasedMovementTickFunction::ExecuteTick(float DeltaTime,enum ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 614–625

```
616 Вызывает FActorComponentTickFunction::ExecuteTickHelper(TargetMoverComp, /*bTickInEditor=*/ false, DeltaTime, TickType, [this](float DilatedTime) { UBasedMovementUtils::UpdateSimpleBasedMovement(TargetMoverComp); })
621 Если (bAutoDisableAfterTick)
623   Вызывает SetTickFunctionEnable(false)
```

<a id="sym-271532"></a>

## FMoverDynamicBasedMovementTickFunction::ExecuteTick::__anonebf6f2f40102

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/BasedMovementUtils.cpp, строка 617 · function

```
FMoverDynamicBasedMovementTickFunction::ExecuteTick::__anonebf6f2f40102(float DilatedTime)
```

Лямбда AST · строки 617–619

```
616 Захват лямбды — [this]
618 Вызывает UBasedMovementUtils::UpdateSimpleBasedMovement(TargetMoverComp)
```

<a id="sym-271533"></a>

## FMoverDynamicBasedMovementTickFunction::DiagnosticMessage

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/BasedMovementUtils.cpp, строка 626 · function

```
FString FMoverDynamicBasedMovementTickFunction::DiagnosticMessage()
```

AST · строки 626–629

```
628 Возвращает TargetMoverComp->GetFullName() + TEXT("[FMoverDynamicBasedMovementTickFunction]")
```

<a id="sym-271534"></a>

## FMoverDynamicBasedMovementTickFunction::DiagnosticContext

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/BasedMovementUtils.cpp, строка 630 · function

```
FName FMoverDynamicBasedMovementTickFunction::DiagnosticContext(bool bDetailed)
```

AST · строки 630–637

```
632 Если (bDetailed)
634   Возвращает FName(*FString::Printf(TEXT("UMoverComponent/%s"), *GetFullNameSafe(TargetMoverComp)))
636 Возвращает FName(TEXT("FMoverDynamicBasedMovementTickFunction"))
```

<a id="sym-271535"></a>

## UPlanarConstraintUtils::SetPlanarConstraintEnabled

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/ConstrainedMoveUtils.cpp, строка 9 · function

```
void UPlanarConstraintUtils::SetPlanarConstraintEnabled(FPlanarConstraint & Constraint,bool bEnabled)
```

Выполняет присваивание Constraint.bConstrainToPlane из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 9–12

```
11 Записывает в Constraint.bConstrainToPlane значение bEnabled
```

<a id="sym-271536"></a>

## UPlanarConstraintUtils::SetPlanarConstraintNormal

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/ConstrainedMoveUtils.cpp, строка 15 · function

```
void UPlanarConstraintUtils::SetPlanarConstraintNormal(FPlanarConstraint & Constraint,FVector PlaneNormal)
```

AST · строки 15–27

```
17 Записывает в PlaneNormal значение PlaneNormal.GetSafeNormal()
19 Если (PlaneNormal.IsNearlyZero())
21   Вызывает UE_LOGF(LogMover, Warning, "Can't use SetPlanarConstraintNormal with a zero-length normal. Leaving normal as %ls", *Constraint.PlaneConstraintNormal.ToCompactString())
23 Иначе
25   Записывает в Constraint.PlaneConstraintNormal значение PlaneNormal
```

<a id="sym-271537"></a>

## UPlanarConstraintUtils::SetPlaneConstraintOrigin

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/ConstrainedMoveUtils.cpp, строка 30 · function

```
void UPlanarConstraintUtils::SetPlaneConstraintOrigin(FPlanarConstraint & Constraint,FVector PlaneOrigin)
```

Выполняет присваивание Constraint.PlaneConstraintOrigin из PlaneOrigin. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–33

```
32 Записывает в Constraint.PlaneConstraintOrigin значение PlaneOrigin
```

<a id="sym-271538"></a>

## UPlanarConstraintUtils::ConstrainDirectionToPlane

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/ConstrainedMoveUtils.cpp, строка 36 · function

```
FVector UPlanarConstraintUtils::ConstrainDirectionToPlane(const FPlanarConstraint & Constraint,FVector Direction,bool bMaintainMagnitude)
```

AST · строки 36–51

```
38 Если (Constraint.bConstrainToPlane)
40   Объявляет — float OrigSize = Direction.Size();
42   Записывает в Direction значение FVector::VectorPlaneProject(Direction, Constraint.PlaneConstraintNormal)
44   Если (bMaintainMagnitude)
46     Записывает в Direction значение Direction.GetSafeNormal() * OrigSize
50 Возвращает Direction
```

<a id="sym-271539"></a>

## UPlanarConstraintUtils::ConstrainLocationToPlane

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/ConstrainedMoveUtils.cpp, строка 53 · function

```
FVector UPlanarConstraintUtils::ConstrainLocationToPlane(const FPlanarConstraint & Constraint,FVector Location)
```

AST · строки 53–61

```
55 Если (Constraint.bConstrainToPlane)
57   Записывает в Location значение FVector::PointPlaneProject(Location, Constraint.PlaneConstraintOrigin, Constraint.PlaneConstraintNormal)
60 Возвращает Location
```

<a id="sym-271540"></a>

## UPlanarConstraintUtils::ConstrainNormalToPlane

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/ConstrainedMoveUtils.cpp, строка 63 · function

```
FVector UPlanarConstraintUtils::ConstrainNormalToPlane(const FPlanarConstraint & Constraint,FVector Normal)
```

AST · строки 63–71

```
65 Если (Constraint.bConstrainToPlane)
67   Записывает в Normal значение FVector::VectorPlaneProject(Normal, Constraint.PlaneConstraintNormal).GetSafeNormal()
70 Возвращает Normal
```

<a id="sym-271541"></a>

## UFloorQueryUtils::FindFloor

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/FloorQueryUtils.cpp, строка 22 · function

```
void UFloorQueryUtils::FindFloor(const FMovingComponentSet & MovingComps,const FFloorCheckSettings & FloorCheckSettings,const FVector & Location,FFloorCheckResult & OutFloorResult)
```

AST · строки 22–91

```
24 Если (!MovingComps.UpdatedComponent->IsQueryCollisionEnabled())
26   Вызывает OutFloorResult.Clear()
27   Завершает вызов без значения
32 Вызывает ComputeFloorDist(MovingComps, FloorCheckSettings, FloorCheckSettings.FloorSweepDistance, Location, OutFloorResult)
39 Если (FloorCheckSettings.PerchRadiusThreshold > 0.f && !FloorCheckSettings.bUseFlatBaseForFloorChecks && OutFloorResult.bBlockingHit && !OutFloorResult.bLineTrace)
44   Объявляет — float PawnRadius = 0.0f;
45   Объявляет — float PawnHalfHeight = 0.0f;
46   Если (const UCapsuleComponent* CapsuleComponent = Cast<UCapsuleComponent>(MovingComps.UpdatedComponent))
48     Вызывает CapsuleComponent->GetScaledCapsuleSize(PawnRadius, PawnHalfHeight)
50   Иначе
50     Если (MovingComps.UpdatedPrimitive.IsValid())
52       Вызывает MovingComps.UpdatedPrimitive->CalcBoundingCylinder(PawnRadius, PawnHalfHeight)
55   Объявляет — const float ValidPerchRadius = FMath::Clamp(PawnRadius - FloorCheckSettings.PerchRadiusThreshold, 0.1f, PawnRadius);
56   Объявляет — const FVector UpDirection = MovingComps.MoverComponent->GetUpDirection();
60   Объявляет — const float DistFromCenterSq = FVector::VectorPlaneProject((OutFloorResult.HitResult.ImpactPoint - OutFloorResult.HitResult.Location), -UpDirection).SizeSquared();
62   Если (DistFromCenterSq > FMath::Square(ValidPerchRadius))
66     Объявляет — const float MaxPerchFloorDist = FMath::Max(UE::FloorQueryUtility::MAX_FLOOR_DIST, FloorCheckSettings.FloorSweepDistance);
67     Объявляет — const float PerchSweepDist = MaxPerchFloorDist + PawnRadius;
69     Объявляет — FCollisionQueryParams QueryParams(SCENE_QUERY_STAT(ComputePerchResult), false, MovingComps.UpdatedPrimitive->GetOwner());
70     Объявляет — FCollisionResponseParams ResponseParam;
71     Вызывает UMovementUtils::InitCollisionParams(MovingComps.UpdatedPrimitive.Get(), QueryParams, ResponseParam)
72     Объявляет — const ECollisionChannel CollisionChannel = MovingComps.UpdatedComponent->GetCollisionObjectType();
74     Объявляет — const float ShrinkHeight = FMath::Max(0.f, PawnHalfHeight - ValidPerchRadius);
75     Объявляет — const FCollisionShape PerchCapsuleShape = FCollisionShape::MakeCapsule(ValidPerchRadius, PawnHalfHeight - ShrinkHeight);
76     Объявляет — const FVector SweepStart = OutFloorResult.HitResult.Location;
77     Объявляет — const FVector SweepEnd = SweepStart + UpDirection * -(PerchSweepDist + ShrinkHeight);
79     Объявляет — FHitResult PerchHit(1.f);
80     Объявляет — const bool bPerchHit = MovingComps.UpdatedComponent->GetWorld()->SweepSingleByChannel( PerchHit, SweepStart, SweepEnd, FRotationMatrix::MakeFromZX(UpDirection, FVector::ForwardVector).ToQuat(), CollisionChannel, PerchCapsuleShape, QueryParams, ResponseParam);
85     Если (!bPerchHit || !PerchHit.IsValidBlockingHit() || !IsHitSurfaceWalkable(PerchHit, UpDirection, FloorCheckSettings.MaxWalkSlopeCosine))
87       Записывает в OutFloorResult.bWalkableFloor значение false
```

<a id="sym-271542"></a>

## UFloorQueryUtils::FindFloor

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/FloorQueryUtils.cpp, строка 93 · function

```
void UFloorQueryUtils::FindFloor(const FMovingComponentSet & MovingComps,float FloorSweepDistance,float MaxWalkSlopeCosine,bool bUseFlatBaseForFloorChecks,const FVector & Location,FFloorCheckResult & OutFloorResult,float PerchRadiusThreshold)
```

AST · строки 93–101

```
95 Объявляет — FFloorCheckSettings Settings;
96 Записывает в Settings.FloorSweepDistance значение FloorSweepDistance
97 Записывает в Settings.MaxWalkSlopeCosine значение MaxWalkSlopeCosine
98 Записывает в Settings.bUseFlatBaseForFloorChecks значение bUseFlatBaseForFloorChecks
99 Записывает в Settings.PerchRadiusThreshold значение PerchRadiusThreshold
100 Вызывает FindFloor(MovingComps, Settings, Location, OutFloorResult)
```

<a id="sym-271543"></a>

## UFloorQueryUtils::ComputeFloorDist

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/FloorQueryUtils.cpp, строка 103 · function

```
void UFloorQueryUtils::ComputeFloorDist(const FMovingComponentSet & MovingComps,const FFloorCheckSettings & FloorCheckSettings,float LineTraceDistance,const FVector & Location,FFloorCheckResult & OutFloorResult)
```

AST · строки 103–221

```
105 Вызывает OutFloorResult.Clear()
107 Объявляет — FCollisionQueryParams QueryParams(SCENE_QUERY_STAT(ComputeFloorDist), false, MovingComps.UpdatedPrimitive->GetOwner());
108 Объявляет — FCollisionResponseParams ResponseParam;
109 Вызывает UMovementUtils::InitCollisionParams(MovingComps.UpdatedPrimitive.Get(), QueryParams, ResponseParam)
110 Объявляет — const ECollisionChannel CollisionChannel = MovingComps.UpdatedComponent->GetCollisionObjectType();
113 Объявляет — float PawnRadius = 0.0f;
114 Объявляет — float PawnHalfHeight = 0.0f;
115 Если (UCapsuleComponent* CapsuleComponent = Cast<UCapsuleComponent>(MovingComps.UpdatedComponent))
117   Вызывает CapsuleComponent->GetScaledCapsuleSize(PawnRadius, PawnHalfHeight)
119 Иначе
119   Если (MovingComps.UpdatedPrimitive.IsValid())
121     Вызывает MovingComps.UpdatedPrimitive->CalcBoundingCylinder(PawnRadius, PawnHalfHeight)
124 Объявляет — FVector UpDirection = MovingComps.MoverComponent->GetUpDirection();
126 Объявляет — bool bBlockingHit = false;
129 Если (FloorCheckSettings.FloorSweepDistance > 0.f)
133   Объявляет — const float ShrinkScale = 0.9f;
134   Объявляет — const float ShrinkScaleOverlap = 0.1f;
135   Объявляет — float ShrinkHeight = (PawnHalfHeight - PawnRadius) * (1.f - ShrinkScale);
136   Объявляет — float TraceDist = FloorCheckSettings.FloorSweepDistance + ShrinkHeight;
137   Объявляет — FCollisionShape CapsuleShape = FCollisionShape::MakeCapsule(PawnRadius, PawnHalfHeight - ShrinkHeight);
139   Объявляет — FHitResult Hit(1.f);
140   Объявляет — FVector SweepDirection = UpDirection * -TraceDist;
141   Записывает в bBlockingHit значение FloorSweepTest(MovingComps, Hit, Location, Location + SweepDirection, CollisionChannel, CapsuleShape, QueryParams, ResponseParam, FloorCheckSettings.bUseFlatBaseForFloorChecks, FloorCheckSettings.PerchRadiusThreshold)
143   Если (bBlockingHit)
147     Если (Hit.bStartPenetrating || !IsWithinEdgeTolerance(Location, Hit.ImpactPoint, CapsuleShape.Capsule.Radius, UpDirection))
151       Записывает в CapsuleShape.Capsule.Radius значение FMath::Max(0.f, CapsuleShape.Capsule.Radius - UE::FloorQueryUtility::SWEEP_EDGE_REJECT_DISTANCE - KINDA_SMALL_NUMBER)
152       Если (!CapsuleShape.IsNearlyZero())
154         Записывает в ShrinkHeight значение (PawnHalfHeight - PawnRadius) * (1.f - ShrinkScaleOverlap)
155         Записывает в TraceDist значение FloorCheckSettings.FloorSweepDistance + ShrinkHeight
156         Записывает в SweepDirection значение UpDirection * -TraceDist
157         Записывает в CapsuleShape.Capsule.HalfHeight значение FMath::Max(PawnHalfHeight - ShrinkHeight, CapsuleShape.Capsule.Radius)
158         Вызывает Hit.Reset(1.f, false)
160         Записывает в bBlockingHit значение FloorSweepTest(MovingComps, Hit, Location, Location + SweepDirection, CollisionChannel, CapsuleShape, QueryParams, ResponseParam, FloorCheckSettings.bUseFlatBaseForFloorChecks, FloorCheckSettings.PerchRadiusThreshold)
167     Объявляет — const float MaxPenetrationAdjust = FMath::Max(UE::FloorQueryUtility::MAX_FLOOR_DIST, PawnRadius);
168     Объявляет — const float SweepResult = FMath::Max(-MaxPenetrationAdjust, Hit.Time * TraceDist - ShrinkHeight);
170     Вызывает OutFloorResult.SetFromSweep(Hit, SweepResult, false)
171     Если (Hit.IsValidBlockingHit() && IsHitSurfaceWalkable(Hit, UpDirection, FloorCheckSettings.MaxWalkSlopeCosine))
173       Если (SweepResult <= FloorCheckSettings.FloorSweepDistance)
176         Записывает в OutFloorResult.bWalkableFloor значение true
177         Завершает вызов без значения
185 Если (!OutFloorResult.bBlockingHit && !OutFloorResult.HitResult.bStartPenetrating)
187   Записывает в OutFloorResult.FloorDist значение FloorCheckSettings.FloorSweepDistance
188   Завершает вызов без значения
192 Если (LineTraceDistance > 0.f)
194   Объявляет — const float ShrinkHeight = PawnHalfHeight;
195   Объявляет — const FVector LineTraceStart = Location;
196   Объявляет — const float TraceDist = LineTraceDistance + ShrinkHeight;
197   Объявляет — const FVector Down = UpDirection * -TraceDist;
198   Записывает в QueryParams.TraceTag значение SCENE_QUERY_STAT_NAME_ONLY(FloorLineTrace)
200   Объявляет — FHitResult Hit(1.f);
201   Записывает в bBlockingHit значение MovingComps.UpdatedComponent->GetWorld()->LineTraceSingleByChannel(Hit, LineTraceStart, LineTraceStart + Down, CollisionChannel, QueryParams, ResponseParam)
203   Если (bBlockingHit && Hit.Time > 0.f)
207     Объявляет — const float MaxPenetrationAdjust = FMath::Max(UE::FloorQueryUtility::MAX_FLOOR_DIST, PawnRadius);
208     Объявляет — const float LineResult = FMath::Max(-MaxPenetrationAdjust, Hit.Time * TraceDist - ShrinkHeight);
210     Записывает в OutFloorResult.bBlockingHit значение true
211     Если (LineResult <= LineTraceDistance && IsHitSurfaceWalkable(Hit, UpDirection, FloorCheckSettings.MaxWalkSlopeCosine))
213       Вызывает OutFloorResult.SetFromLineTrace(Hit, OutFloorResult.FloorDist, LineResult, true)
214       Завершает вызов без значения
220 Записывает в OutFloorResult.bWalkableFloor значение false
```

<a id="sym-271544"></a>

## UFloorQueryUtils::ComputeFloorDist

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/FloorQueryUtils.cpp, строка 224 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UFloorQueryUtils::ComputeFloorDist(const FMovingComponentSet & MovingComps,float LineTraceDistance,float FloorSweepDistance,float MaxWalkSlopeCosine,const FVector & Location,bool bUseFlatBaseForFloorChecks,FFloorCheckResult & OutFloorResult,float PerchRadiusThreshold)
```

AST · строки 224–232

```
226 Объявляет — FFloorCheckSettings Settings;
227 Записывает в Settings.FloorSweepDistance значение FloorSweepDistance
228 Записывает в Settings.MaxWalkSlopeCosine значение MaxWalkSlopeCosine
229 Записывает в Settings.bUseFlatBaseForFloorChecks значение bUseFlatBaseForFloorChecks
230 Записывает в Settings.PerchRadiusThreshold значение PerchRadiusThreshold
231 Вызывает ComputeFloorDist(MovingComps, Settings, LineTraceDistance, Location, OutFloorResult)
```

<a id="sym-271545"></a>

## UFloorQueryUtils::FloorSweepTest

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/FloorQueryUtils.cpp, строка 235 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool UFloorQueryUtils::FloorSweepTest(const FMovingComponentSet & MovingComps,FHitResult & OutHit,const FVector & Start,const FVector & End,ECollisionChannel TraceChannel,const struct FCollisionShape & CollisionShape,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParam,bool bUseFlatBaseForFloorChecks,float PerchRadiusThreshold)
```

AST · строки 235–275

```
237 Объявляет — const FVector DirAwayFromFloor = (Start - End).GetSafeNormal();
238 Если (!MovingComps.UpdatedPrimitive.IsValid() || !DirAwayFromFloor.IsNormalized())
240   Возвращает false
243 Объявляет — UWorld* World = MovingComps.UpdatedPrimitive->GetWorld();
245 Объявляет — const FQuat UpDirOrientation = FRotationMatrix::MakeFromZX(DirAwayFromFloor, FVector::ForwardVector).ToQuat();
247 Объявляет — bool bBlockingHit = false;
249 Если (bUseFlatBaseForFloorChecks)
252   Объявляет — const float CapsuleRadius = CollisionShape.GetCapsuleRadius();
253   Объявляет — const float CapsuleHeight = CollisionShape.GetCapsuleHalfHeight();
254   Объявляет — const float EffectiveRadius = FMath::Max(0.1f, CapsuleRadius - PerchRadiusThreshold);
255   Объявляет — const FCollisionShape BoxShape = FCollisionShape::MakeBox(FVector(EffectiveRadius * 0.707f, EffectiveRadius * 0.707f, CapsuleHeight));
258   Объявляет — const FQuat Rotate45LocalYaw = FQuat::MakeFromEuler(FVector(0.0f, 0.0f, 45.0f));
260   Записывает в bBlockingHit значение World->SweepSingleByChannel(OutHit, Start, End, UpDirOrientation * Rotate45LocalYaw, TraceChannel, BoxShape, Params, ResponseParam)
262   Если (!bBlockingHit)
265     Вызывает OutHit.Reset(1.f, false)
266     Записывает в bBlockingHit значение World->SweepSingleByChannel(OutHit, Start, End, UpDirOrientation, TraceChannel, BoxShape, Params, ResponseParam)
269 Иначе
271   Записывает в bBlockingHit значение World->SweepSingleByChannel(OutHit, Start, End, UpDirOrientation, TraceChannel, CollisionShape, Params, ResponseParam)
274 Возвращает bBlockingHit
```

<a id="sym-271546"></a>

## UFloorQueryUtils::IsHitSurfaceWalkable

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/FloorQueryUtils.cpp, строка 277 · function

```
bool UFloorQueryUtils::IsHitSurfaceWalkable(const FHitResult & Hit,const FVector & UpDirection,float MaxWalkSlopeCosine)
```

AST · строки 277–308

```
279 Если (!Hit.IsValidBlockingHit())
282   Возвращает false
286 Если (Hit.ImpactNormal.Dot(UpDirection) < KINDA_SMALL_NUMBER)
288   Возвращает false
291 Объявляет — float TestWalkableSlopeCosine = MaxWalkSlopeCosine;
294 Объявляет — const UPrimitiveComponent* HitComponent = Hit.Component.Get();
295 Если (HitComponent)
297   Объявляет — const FWalkableSlopeOverride& SlopeOverride = HitComponent->GetWalkableSlopeOverride();
298   Записывает в TestWalkableSlopeCosine значение SlopeOverride.ModifyWalkableFloorZ(TestWalkableSlopeCosine)
302 Если (Hit.ImpactNormal.Dot(UpDirection) < TestWalkableSlopeCosine)
304   Возвращает false
307 Возвращает true
```

<a id="sym-271547"></a>

## UFloorQueryUtils::IsWithinEdgeTolerance

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/FloorQueryUtils.cpp, строка 310 · function

```
bool UFloorQueryUtils::IsWithinEdgeTolerance(const FVector & CapsuleLocation,const FVector & TestImpactPoint,float CapsuleRadius,const FVector & UpDirection)
```

AST · строки 310–315

```
312 Объявляет — const float DistFromCenterSq = FVector::VectorPlaneProject((TestImpactPoint - CapsuleLocation), -UpDirection).SizeSquared();
313 Объявляет — const float ReducedRadiusSq = FMath::Square(FMath::Max(UE::FloorQueryUtility::SWEEP_EDGE_REJECT_DISTANCE + UE_KINDA_SMALL_NUMBER, CapsuleRadius - UE::FloorQueryUtility::SWEEP_EDGE_REJECT_DISTANCE));
314 Возвращает DistFromCenterSq < ReducedRadiusSq
```

<a id="sym-271548"></a>

## UFloorQueryUtils::TryFindFloor

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/FloorQueryUtils.cpp, строка 318 · function

```
void UFloorQueryUtils::TryFindFloor(UMoverComponent * MoverComp,OUT bool & DidFindWalkableFloor,OUT FFloorCheckResult & OutFloorResult)
```

AST · строки 318–340

```
320 Записывает в DidFindWalkableFloor значение false
322 Если (MoverComp && MoverComp->GetUpdatedComponent())
324   Если (const UCommonLegacyMovementSettings* CommonLegacySettings = MoverComp->FindSharedSettings<UCommonLegacyMovementSettings>())
326     Объявляет — const FVector Location = MoverComp->GetUpdatedComponent()->GetComponentLocation();
327     Объявляет — const FMovingComponentSet MovingComps(MoverComp);
329     Объявляет — FFloorCheckSettings FloorCheckSettings;
330     Записывает в FloorCheckSettings.FloorSweepDistance значение CommonLegacySettings->FloorSweepDistance
331     Записывает в FloorCheckSettings.MaxWalkSlopeCosine значение CommonLegacySettings->MaxWalkSlopeCosine
332     Записывает в FloorCheckSettings.bUseFlatBaseForFloorChecks значение CommonLegacySettings->bUseFlatBaseForFloorChecks
333     Записывает в FloorCheckSettings.PerchRadiusThreshold значение CommonLegacySettings->PerchRadiusThreshold
335     Вызывает UFloorQueryUtils::FindFloor(MovingComps, FloorCheckSettings, Location, OutFloorResult)
337     Записывает в DidFindWalkableFloor значение OutFloorResult.IsWalkableFloor()
```

<a id="sym-271549"></a>

## FFloorCheckResult::SetFromSweep

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/FloorQueryUtils.cpp, строка 343 · function

```
void FFloorCheckResult::SetFromSweep(const FHitResult & InHit,const float InSweepFloorDist,const bool bIsWalkableFloor)
```

AST · строки 343–351

```
345 Записывает в bBlockingHit значение InHit.IsValidBlockingHit()
346 Записывает в bWalkableFloor значение bIsWalkableFloor
347 Записывает в FloorDist значение InSweepFloorDist
348 Записывает в HitResult значение InHit
349 Записывает в bLineTrace значение false
350 Записывает в LineDist значение 0.f
```

<a id="sym-271550"></a>

## FFloorCheckResult::SetFromLineTrace

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/FloorQueryUtils.cpp, строка 353 · function

```
void FFloorCheckResult::SetFromLineTrace(const FHitResult & InHit,const float InSweepFloorDist,const float InLineDist,const bool bIsWalkableFloor)
```

AST · строки 353–375

```
356 Вызывает ensure(HitResult.bBlockingHit)
357 Если (HitResult.bBlockingHit && InHit.bBlockingHit)
360   Объявляет — FHitResult OldHit(HitResult);
361   Записывает в HitResult значение InHit
364   Записывает в HitResult.Time значение OldHit.Time
365   Записывает в HitResult.ImpactPoint значение OldHit.ImpactPoint
366   Записывает в HitResult.Location значение OldHit.Location
367   Записывает в HitResult.TraceStart значение OldHit.TraceStart
368   Записывает в HitResult.TraceEnd значение OldHit.TraceEnd
369   Записывает в bLineTrace значение true
370   Записывает в LineDist значение InLineDist
372   Записывает в FloorDist значение InSweepFloorDist
373   Записывает в bWalkableFloor значение bIsWalkableFloor
```

<a id="sym-271551"></a>

## UGroundMovementUtils::ComputeControlledGroundMove

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/GroundMovementUtils.cpp, строка 16 · function

```
FProposedMove UGroundMovementUtils::ComputeControlledGroundMove(const FGroundMoveParams & InParams)
```

AST · строки 16–51

```
18 Объявляет — FProposedMove OutMove;
20 Объявляет — const FVector MoveDirIntent = UMovementUtils::ComputeDirectionIntent(InParams.MoveInput, InParams.MoveInputType, InParams.MaxSpeed);
22 Объявляет — const FPlane MovementPlane(FVector::ZeroVector, InParams.UpDirection);
23 Объявляет — FVector MoveDirIntentInMovementPlane = UMovementUtils::ConstrainToPlane(MoveDirIntent, MovementPlane, true);
25 Объявляет — const FPlane GroundSurfacePlane(FVector::ZeroVector, InParams.GroundNormal);
26 Записывает в OutMove.DirectionIntent значение UMovementUtils::ConstrainToPlane(MoveDirIntentInMovementPlane, GroundSurfacePlane, true)
28 Записывает в OutMove.bHasDirIntent значение !OutMove.DirectionIntent.IsNearlyZero()
30 Объявляет — FComputeVelocityParams ComputeVelocityParams;
31 Записывает в ComputeVelocityParams.DeltaSeconds значение InParams.DeltaSeconds
32 Записывает в ComputeVelocityParams.InitialVelocity значение InParams.PriorVelocity
33 Записывает в ComputeVelocityParams.MoveDirectionIntent значение MoveDirIntentInMovementPlane
34 Записывает в ComputeVelocityParams.MaxSpeed значение InParams.MaxSpeed
35 Записывает в ComputeVelocityParams.TurningBoost значение InParams.TurningBoost
36 Записывает в ComputeVelocityParams.Deceleration значение InParams.Deceleration
37 Записывает в ComputeVelocityParams.Acceleration значение InParams.Acceleration
38 Записывает в ComputeVelocityParams.Friction значение InParams.Friction
39 Записывает в ComputeVelocityParams.MoveInputType значение InParams.MoveInputType
40 Записывает в ComputeVelocityParams.MoveInput значение InParams.MoveInput
41 Записывает в ComputeVelocityParams.bUseAccelerationForVelocityMove значение InParams.bUseAccelerationForVelocityMove
44 Объявляет — const FVector Velocity = UMovementUtils::ComputeVelocity(ComputeVelocityParams);
45 Записывает в OutMove.LinearVelocity значение UMovementUtils::ConstrainToPlane(Velocity, GroundSurfacePlane, true)
48 Записывает в OutMove.AngularVelocityDegrees значение UMovementUtils::ComputeAngularVelocityDegrees(InParams.PriorOrientation, InParams.OrientationIntent, InParams.DeltaSeconds, InParams.TurningRate)
50 Возвращает OutMove
```

<a id="sym-271552"></a>

## UGroundMovementUtils::TryMoveToStepUp

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/GroundMovementUtils.cpp, строка 58 · function

```
float UGroundMovementUtils::TryMoveToStepUp(const FMovingComponentSet & MovingComps,const FVector & GravDir,float MaxStepHeight,const FFloorCheckSettings & FloorCheckSettings,const FVector & MoveDelta,const FHitResult & MoveHitResult,const FFloorCheckResult & CurrentFloor,bool bIsFalling,FOptionalFloorCheckResult * OutFloorTestResult,FMovementRecord & MoveRecord)
```

AST · строки 58–360

```
60 Объявляет — float PercentMovementUsed = 0;
61 Если (!CanStepUpOnHitSurface(MoveHitResult) || MaxStepHeight <= 0.f)
63   Возвращает 0
66 Объявляет — float PawnRadius(0.0f), PawnHalfHeight(0.0f);
67 Если (const UCapsuleComponent* CapsuleComponent = Cast<UCapsuleComponent>(MovingComps.UpdatedPrimitive.Get()))
69   Вызывает CapsuleComponent->GetScaledCapsuleSize(PawnRadius, PawnHalfHeight)
71 Иначе
71   Если (MovingComps.UpdatedPrimitive.IsValid())
73     Вызывает MovingComps.UpdatedPrimitive->CalcBoundingCylinder(PawnRadius, PawnHalfHeight)
76 Объявляет — USceneComponent* RootComponent = MovingComps.UpdatedComponent.Get();
78 Объявляет — const FVector OldLocation = RootComponent->GetComponentLocation();
80 Объявляет — TArray<FMovementSubstep> QueuedSubsteps;
82 Объявляет — FVector UpDirection = MovingComps.MoverComponent->GetUpDirection();
84 Объявляет — FVector LastComponentLocation = OldLocation;
87 Объявляет — const float InitialImpactDot = MoveHitResult.ImpactPoint.Dot(UpDirection);
88 Объявляет — const float OldLocationDot = OldLocation.Dot(UpDirection);
89 Если (InitialImpactDot > OldLocationDot + (PawnHalfHeight - PawnRadius))
91   Вызывает UE_LOGF(LogMover, VeryVerbose, "Not stepping up due to top of shape hitting something")
92   Возвращает 0
96 Если (GravDir.IsZero())
98   Вызывает UE_LOGF(LogMover, VeryVerbose, "Not stepping up because there's no gravity")
99   Возвращает 0
103 Вызывает ensure(GravDir.IsNormalized())
105 Объявляет — float StepTravelUpHeight = MaxStepHeight;
106 Объявляет — float StepTravelDownHeight = StepTravelUpHeight;
107 Объявляет — const float StepSideDot = -1.f * FVector::DotProduct(MoveHitResult.ImpactNormal, GravDir);
108 Объявляет — float PawnInitialFloorBaseDot = OldLocationDot - PawnHalfHeight;
109 Объявляет — float PawnFloorPointDot = PawnInitialFloorBaseDot;
112 Если (CurrentFloor.IsWalkableFloor())
115   Объявляет — const float FloorDist = FMath::Max(0.f, CurrentFloor.GetDistanceToFloor());
116   Обновляет PawnInitialFloorBaseDot операцией -= с FloorDist
117   Записывает в StepTravelUpHeight значение FMath::Max(StepTravelUpHeight - FloorDist, 0.f)
118   Записывает в StepTravelDownHeight значение (MaxStepHeight + UE::FloorQueryUtility::MAX_FLOOR_DIST * 2.f)
120   Объявляет — const bool bHitVerticalFace = !UFloorQueryUtils::IsWithinEdgeTolerance(MoveHitResult.Location, MoveHitResult.ImpactPoint, PawnRadius, UpDirection);
121   Если (!CurrentFloor.bLineTrace && !bHitVerticalFace)
123     Записывает в PawnFloorPointDot значение CurrentFloor.HitResult.ImpactPoint.Dot(UpDirection)
125   Иначе
128     Обновляет PawnFloorPointDot операцией -= с CurrentFloor.FloorDist
133 Если (InitialImpactDot <= PawnInitialFloorBaseDot)
135   Вызывает UE_LOGF(LogMover, VeryVerbose, "Not stepping up because the impact is below us")
136   Возвращает 0
140 Объявляет — FScopedMovementUpdate ScopedStepUpMovement(RootComponent, EScopedUpdate::DeferredUpdates);
143 Объявляет — FHitResult SweepUpHit(1.f);
144 Объявляет — const FQuat PawnRotation = RootComponent->GetComponentQuat();
146 Объявляет — const FVector UpAdjustment = -GravDir * StepTravelUpHeight;
147 Объявляет — const bool bDidStepUp = UMovementUtils::TryMoveUpdatedComponent_Internal(MovingComps, UpAdjustment, PawnRotation, true, MOVECOMP_NoFlags, &SweepUpHit, ETeleportType::None);
149 Вызывает UE_LOGF(LogMover, VeryVerbose, "TryMoveToStepUp Up: %ls (role %i) UpAdjustment=%ls DidMove=%i", *GetNameSafe(RootComponent->GetOwner()), RootComponent->GetOwnerRole(), *UpAdjustment.ToCompactString(), bDidStepUp)
152 Если (SweepUpHit.bStartPenetrating)
155   Вызывает UE_LOGF(LogMover, VeryVerbose, "Reverting step-up attempt because we started in a penetrating state")
156   Вызывает ScopedStepUpMovement.RevertMove()
157   Возвращает 0
161 Вызывает QueuedSubsteps.Add(FMovementSubstep(StepUpSubstepName, RootComponent->GetComponentLocation()-LastComponentLocation, false))
162 Записывает в LastComponentLocation значение RootComponent->GetComponentLocation()
165 Объявляет — FHitResult StepFwdHit(1.f);
166 Объявляет — const bool bDidStepFwd = UMovementUtils::TryMoveUpdatedComponent_Internal(MovingComps, MoveDelta, PawnRotation, true, MOVECOMP_NoFlags, &StepFwdHit, ETeleportType::None);
168 Вызывает UE_LOGF(LogMover, VeryVerbose, "TryMoveToStepUp Fwd: %ls (role %i) MoveDelta=%ls DidMove=%i", *GetNameSafe(RootComponent->GetOwner()), RootComponent->GetOwnerRole(), *MoveDelta.ToCompactString(), bDidStepFwd)
171 Обновляет PercentMovementUsed операцией += с StepFwdHit.Time
174 Если (StepFwdHit.bBlockingHit)
176   Если (StepFwdHit.bStartPenetrating)
179     Вызывает UE_LOGF(LogMover, VeryVerbose, "Reverting step-fwd attempt during step-up, because we started in a penetrating state")
180     Вызывает ScopedStepUpMovement.RevertMove()
181     Возвращает 0
184   Объявляет — UMoverComponent* MoverComp = MovingComps.MoverComponent.Get();
188   Если (MoverComp && SweepUpHit.bBlockingHit && StepFwdHit.bBlockingHit)
190     Объявляет — FMoverOnImpactParams ImpactParams(NAME_None, SweepUpHit, MoveDelta);
191     Вызывает MoverComp->HandleImpact(ImpactParams)
195   Если (MoverComp)
197     Объявляет — FMoverOnImpactParams ImpactParams(NAME_None, StepFwdHit, MoveDelta);
198     Вызывает MoverComp->HandleImpact(ImpactParams)
201   Если (bIsFalling)
203     Вызывает QueuedSubsteps.Add( FMovementSubstep(StepFwdSubstepName, RootComponent->GetComponentLocation() - LastComponentLocation, true) )
206     Перебор — for (FMovementSubstep Substep : QueuedSubsteps)
208       Вызывает MoveRecord.Append(Substep)
211     Возвращает PercentMovementUsed
215   Вызывает QueuedSubsteps.Add(FMovementSubstep(StepFwdSubstepName, RootComponent->GetComponentLocation() - LastComponentLocation, true))
216   Записывает в LastComponentLocation значение RootComponent->GetComponentLocation()
219   Объявляет — const float ForwardHitTime = StepFwdHit.Time;
222   Вызывает MoveRecord.LockRelevancy(false)
223   Объявляет — const float ForwardSlideAmount = TryWalkToSlideAlongSurface(MovingComps, MoveDelta, 1.f - StepFwdHit.Time, PawnRotation, StepFwdHit.Normal, StepFwdHit, true, MoveRecord, FloorCheckSettings.MaxWalkSlopeCosine, MaxStepHeight);
224   Вызывает QueuedSubsteps.Add( FMovementSubstep(SlideSubstepName, RootComponent->GetComponentLocation() - LastComponentLocation, true) )
225   Записывает в LastComponentLocation значение RootComponent->GetComponentLocation()
226   Вызывает MoveRecord.UnlockRelevancy()
228   Обновляет PercentMovementUsed операцией += с ForwardSlideAmount * (1 - PercentMovementUsed)
231   Если (ForwardHitTime == 0.f && ForwardSlideAmount == 0.f)
233     Вызывает UE_LOGF(LogMover, VeryVerbose, "Reverting step-fwd attempt during step-up, because no movement differences occurred")
234     Вызывает ScopedStepUpMovement.RevertMove()
235     Возвращает 0
238 Иначе
241   Вызывает QueuedSubsteps.Add(FMovementSubstep(StepFwdSubstepName, RootComponent->GetComponentLocation() - LastComponentLocation, true))
242   Записывает в LastComponentLocation значение RootComponent->GetComponentLocation()
243   Записывает в PercentMovementUsed значение 1.f
248 Объявляет — FHitResult StepDownHit(1.f);
249 Объявляет — const FVector StepDownAdjustment = GravDir * StepTravelDownHeight;
250 Объявляет — const bool bDidStepDown = UMovementUtils::TryMoveUpdatedComponent_Internal(MovingComps, StepDownAdjustment, RootComponent->GetComponentQuat(), true, MOVECOMP_NoFlags, &StepDownHit, ETeleportType::None);
252 Вызывает UE_LOGF(LogMover, VeryVerbose, "TryMoveToStepUp Down: %ls (role %i) StepDownAdjustment=%ls DidMove=%i", *GetNameSafe(RootComponent->GetOwner()), RootComponent->GetOwnerRole(), *StepDownAdjustment.ToCompactString(), bDidStepDown)
257 Если (StepDownHit.bStartPenetrating)
259   Вызывает UE_LOGF(LogMover, VeryVerbose, "Reverting step-down attempt during step-up/step-fwd, because we started in a penetrating state")
260   Вызывает ScopedStepUpMovement.RevertMove()
261   Возвращает 0
264 Объявляет — FOptionalFloorCheckResult StepDownResult;
265 Если (StepDownHit.IsValidBlockingHit())
268   Объявляет — const float DeltaDot = (StepDownHit.ImpactPoint.Dot(UpDirection)) - PawnFloorPointDot;
269   Если (DeltaDot > MaxStepHeight)
271     Вызывает UE_LOGF(LogMover, VeryVerbose, "Reject step-down attempt during step-up/step-fwd, because it made us travel too high (too high Height %.3f) up from floor base %f to %f", DeltaDot, PawnInitialFloorBaseDot, StepDownHit.ImpactPoint.Z)
272     Вызывает ScopedStepUpMovement.RevertMove()
273     Возвращает 0
277   Если (!UFloorQueryUtils::IsHitSurfaceWalkable(StepDownHit, UpDirection, FloorCheckSettings.MaxWalkSlopeCosine))
280     Объявляет — const bool bNormalTowardsMe = (MoveDelta | StepDownHit.ImpactNormal) < 0.f;
281     Если (bNormalTowardsMe)
283       Вызывает UE_LOGF(LogMover, VeryVerbose, "Reject step-down attempt during step-up/step-fwd, due to unwalkable normal %ls opposed to movement", *StepDownHit.ImpactNormal.ToString())
284       Вызывает ScopedStepUpMovement.RevertMove()
285       Возвращает 0
290     Если (StepDownHit.Location.Dot(UpDirection) > OldLocationDot)
292       Вызывает UE_LOGF(LogMover, VeryVerbose, "Reject step-down attempt during step-up/step-fwd, due to unwalkable normal %ls above old position)", *StepDownHit.ImpactNormal.ToString())
293       Вызывает ScopedStepUpMovement.RevertMove()
294       Возвращает 0
299   Если (!UFloorQueryUtils::IsWithinEdgeTolerance(StepDownHit.Location, StepDownHit.ImpactPoint, PawnRadius, UpDirection))
301     Вызывает UE_LOGF(LogMover, VeryVerbose, "Reject step-down attempt during step-up/step-fwd, due to being outside edge tolerance")
302     Вызывает ScopedStepUpMovement.RevertMove()
303     Возвращает 0
307   Если (DeltaDot > 0.f && !CanStepUpOnHitSurface(StepDownHit))
309     Вызывает UE_LOGF(LogMover, VeryVerbose, "Reject step-down attempt during step-up/step-fwd, due to being up onto surface with !CanStepUpOnHitSurface")
310     Вызывает ScopedStepUpMovement.RevertMove()
311     Возвращает 0
315   Если (OutFloorTestResult != NULL)
318     Вызывает UFloorQueryUtils::FindFloor(MovingComps, FloorCheckSettings, RootComponent->GetComponentLocation(), StepDownResult.FloorTestResult)
322     Если (StepDownHit.Location.Dot(UpDirection) > OldLocationDot)
326       Объявляет — const float MAX_STEP_SIDE_DOT = 0.08f;
327       Если (!StepDownResult.FloorTestResult.bBlockingHit && StepSideDot < MAX_STEP_SIDE_DOT)
329         Вызывает UE_LOGF(LogMover, VeryVerbose, "Reject step-down attempt during step-up/step-fwd, due to it being an unperchable step")
330         Вызывает ScopedStepUpMovement.RevertMove()
331         Возвращает 0
335     Записывает в StepDownResult.bHasFloorResult значение true
340 Вызывает QueuedSubsteps.Add(FMovementSubstep(StepDownSubstepName, RootComponent->GetComponentLocation() - LastComponentLocation, false))
341 Записывает в LastComponentLocation значение RootComponent->GetComponentLocation()
344 Если (OutFloorTestResult != NULL)
346   Записывает в *OutFloorTestResult значение StepDownResult
353 Перебор — for (FMovementSubstep Substep : QueuedSubsteps)
355   Вызывает MoveRecord.Append(Substep)
358 Возвращает PercentMovementUsed
```

<a id="sym-271553"></a>

## UGroundMovementUtils::TryMoveToStepUp

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/GroundMovementUtils.cpp, строка 363 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS float UGroundMovementUtils::TryMoveToStepUp(const FMovingComponentSet & MovingComps,const FVector & GravDir,float MaxStepHeight,float MaxWalkSlopeCosine,bool bUseFlatBaseForFloorChecks,float FloorSweepDistance,const FVector & MoveDelta,const FHitResult & MoveHitResult,const FFloorCheckResult & CurrentFloor,bool bIsFalling,FOptionalFloorCheckResult * OutFloorTestResult,FMovementRecord & MoveRecord,float PerchRadiusThreshold)
```

AST · строки 363–371

```
365 Объявляет — FFloorCheckSettings Settings;
366 Записывает в Settings.FloorSweepDistance значение FloorSweepDistance
367 Записывает в Settings.MaxWalkSlopeCosine значение MaxWalkSlopeCosine
368 Записывает в Settings.bUseFlatBaseForFloorChecks значение bUseFlatBaseForFloorChecks
369 Записывает в Settings.PerchRadiusThreshold значение PerchRadiusThreshold
370 Возвращает TryMoveToStepUp(MovingComps, GravDir, MaxStepHeight, Settings, MoveDelta, MoveHitResult, CurrentFloor, bIsFalling, OutFloorTestResult, MoveRecord)
```

<a id="sym-271554"></a>

## TryMoveToAdjustHeightAboveFloorInternal

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/GroundMovementUtils.cpp, строка 374 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool TryMoveToAdjustHeightAboveFloorInternal(const FMovingComponentSet & MovingComps,FFloorCheckResult & CurrentFloor,float MaxWalkSlopeCosine,bool bPushAwayOnly,FMovementRecord & MoveRecord)
```

AST · строки 374–444

```
377 Если (!CurrentFloor.IsWalkableFloor())
379   Возвращает false
382 Объявляет — const FVector UpDirection = MovingComps.MoverComponent->GetUpDirection();
384 Объявляет — float OldFloorDist = CurrentFloor.FloorDist;
385 Если (CurrentFloor.bLineTrace)
387   Если (OldFloorDist < UE::FloorQueryUtility::MIN_FLOOR_DIST && CurrentFloor.LineDist >= UE::FloorQueryUtility::MIN_FLOOR_DIST)
390     Возвращает false
393   Записывает в OldFloorDist значение CurrentFloor.LineDist
397 Если (OldFloorDist < UE::FloorQueryUtility::MIN_FLOOR_DIST || OldFloorDist > UE::FloorQueryUtility::MAX_FLOOR_DIST)
399   Объявляет — const float AvgFloorDist = (UE::FloorQueryUtility::MIN_FLOOR_DIST + UE::FloorQueryUtility::MAX_FLOOR_DIST) * 0.5f;
400   Объявляет — const float MoveDist = AvgFloorDist - OldFloorDist;
403   Если (bPushAwayOnly && MoveDist <= 0.0)
405     Возвращает false
408   Объявляет — USceneComponent* UpdatedComponent = MovingComps.UpdatedComponent.Get();
409   Объявляет — const float InitialUp = UpdatedComponent->GetComponentLocation().Dot(UpDirection);
410   Объявляет — FHitResult AdjustHit(1.f);
412   Вызывает MoveRecord.LockRelevancy(false)
414   Вызывает UMovementUtils::TrySafeMoveUpdatedComponent(MovingComps, UpDirection * MoveDist, UpdatedComponent->GetComponentQuat(), true, AdjustHit, ETeleportType::None, MoveRecord)
418   Вызывает MoveRecord.UnlockRelevancy()
420   Если (!AdjustHit.IsValidBlockingHit())
422     Обновляет CurrentFloor.FloorDist операцией += с MoveDist
424   Иначе
424     Если (MoveDist > 0.f)
426       Объявляет — const float CurrentUp = UpdatedComponent->GetComponentLocation().Dot(UpDirection);
427       Обновляет CurrentFloor.FloorDist операцией += с CurrentUp - InitialUp
429     Иначе
431       Вызывает checkSlow(MoveDist < 0.f)
432       Объявляет — const float CurrentUp = UpdatedComponent->GetComponentLocation().Dot(UpDirection);
433       Записывает в CurrentFloor.FloorDist значение CurrentUp - AdjustHit.Location.Dot(UpDirection)
434       Если (UFloorQueryUtils::IsHitSurfaceWalkable(AdjustHit, UpDirection, MaxWalkSlopeCosine))
436         Вызывает CurrentFloor.SetFromSweep(AdjustHit, CurrentFloor.FloorDist, true)
440   Возвращает true
443 Возвращает false
```

<a id="sym-271555"></a>

## UGroundMovementUtils::TryMoveToAdjustHeightAboveFloor

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/GroundMovementUtils.cpp, строка 447 · function

```
bool UGroundMovementUtils::TryMoveToAdjustHeightAboveFloor(const FMovingComponentSet & MovingComps,FFloorCheckResult & CurrentFloor,float MaxWalkSlopeCosine,FMovementRecord & MoveRecord)
```

Возвращает результат TryMoveToAdjustHeightAboveFloorInternal с аргументами MovingComps, CurrentFloor, MaxWalkSlopeCosine, /*bPushAwayOnly*/false, MoveRecord. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 447–450

```
449 Возвращает TryMoveToAdjustHeightAboveFloorInternal(MovingComps, CurrentFloor, MaxWalkSlopeCosine, /*bPushAwayOnly*/false, MoveRecord)
```

<a id="sym-271556"></a>

## UGroundMovementUtils::TryMoveToKeepMinHeightAboveFloor

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/GroundMovementUtils.cpp, строка 453 · function

```
bool UGroundMovementUtils::TryMoveToKeepMinHeightAboveFloor(const FMovingComponentSet & MovingComps,FFloorCheckResult & CurrentFloor,float MaxWalkSlopeCosine,FMovementRecord & MoveRecord)
```

Возвращает результат TryMoveToAdjustHeightAboveFloorInternal с аргументами MovingComps, CurrentFloor, MaxWalkSlopeCosine, /*bPushAwayOnly*/true, MoveRecord. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 453–456

```
455 Возвращает TryMoveToAdjustHeightAboveFloorInternal(MovingComps, CurrentFloor, MaxWalkSlopeCosine, /*bPushAwayOnly*/true, MoveRecord)
```

<a id="sym-271557"></a>

## UGroundMovementUtils::TryWalkToSlideAlongSurface

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/GroundMovementUtils.cpp, строка 459 · function

```
float UGroundMovementUtils::TryWalkToSlideAlongSurface(const FMovingComponentSet & MovingComps,const FVector & Delta,float PctOfDeltaToMove,const FQuat Rotation,const FVector & Normal,FHitResult & Hit,bool bHandleImpact,FMovementRecord & MoveRecord,float MaxWalkSlopeCosine,float MaxStepHeight)
```

AST · строки 459–545

```
461 Если (!Hit.bBlockingHit)
463   Возвращает 0.f
466 Если (UMoverComponent* MoverComponent = MovingComps.MoverComponent.Get())
468   Объявляет — const FVector UpDirection = MoverComponent->GetUpDirection();
469   Объявляет — FVector SafeWalkNormal(Normal);
470   Объявляет — const FVector::FReal NormalDot = Normal.Dot(UpDirection);
473   Если (NormalDot > 0.f && !UFloorQueryUtils::IsHitSurfaceWalkable(Hit, UpDirection, MaxWalkSlopeCosine))
475     Записывает в SafeWalkNormal значение FVector::VectorPlaneProject(SafeWalkNormal, -UpDirection).GetSafeNormal()
478   Объявляет — float PctOfTimeUsed = 0.f;
479   Объявляет — const FVector OldSafeHitNormal = SafeWalkNormal;
481   Объявляет — FVector SlideDelta = UMovementUtils::ComputeSlideDelta(MovingComps, Delta, PctOfDeltaToMove, SafeWalkNormal, Hit);
482   Объявляет — FVector OriginalSlideDelta = SlideDelta;
484   Если (SlideDelta.Dot(Delta) > 0.f)
486     Вызывает UMovementUtils::TrySafeMoveUpdatedComponent(MovingComps, SlideDelta, Rotation, true, Hit, ETeleportType::None, MoveRecord)
488     Записывает в PctOfTimeUsed значение Hit.Time
490     Если (Hit.IsValidBlockingHit())
493       Если (MoverComponent && bHandleImpact)
495         Объявляет — FMoverOnImpactParams ImpactParams(NAME_None, Hit, SlideDelta);
496         Вызывает MoverComponent->HandleImpact(ImpactParams)
500       Записывает в SlideDelta значение UMovementUtils::ComputeTwoWallAdjustedDelta(MovingComps, SlideDelta, Hit, OldSafeHitNormal)
501       Объявляет — const float SlideDeltaDot = SlideDelta.Dot(UpDirection);
502       Объявляет — const float HitNormalDot = Hit.Normal.Dot(UpDirection);
503       Если (SlideDeltaDot > 0.f && UFloorQueryUtils::IsHitSurfaceWalkable(Hit, UpDirection, MaxWalkSlopeCosine) && HitNormalDot > UE_KINDA_SMALL_NUMBER)
506         Объявляет — const float Time = (1.f - Hit.Time);
507         Объявляет — const FVector ScaledDelta = SlideDelta.GetSafeNormal() * SlideDelta.Size();
508         Объявляет — const FVector::FReal NewDeltaDot = (ScaledDelta.Dot(UpDirection) / HitNormalDot);
509         Объявляет — FVector SlideProjectedToGrav = FVector::VectorPlaneProject(OriginalSlideDelta, -UpDirection);
510         Записывает в SlideDelta значение (SlideProjectedToGrav + NewDeltaDot * UpDirection) * Time
513         Если (SlideDeltaDot > MaxStepHeight)
515           Объявляет — const float Rescale = MaxStepHeight / SlideDeltaDot;
516           Обновляет SlideDelta операцией *= с Rescale
519       Иначе
521         Записывает в SlideDelta значение FVector::VectorPlaneProject(SlideDelta, -UpDirection)
525       Если (!SlideDelta.IsNearlyZero(UE::MoverUtils::SMALL_MOVE_DISTANCE) && (SlideDelta | Delta) > 0.f)
528         Вызывает UMovementUtils::TrySafeMoveUpdatedComponent(MovingComps, SlideDelta, Rotation, true, Hit, ETeleportType::None, MoveRecord)
529         Обновляет PctOfTimeUsed операцией += с (Hit.Time * (1.f - PctOfTimeUsed))
532         Если (MoverComponent && bHandleImpact && Hit.bBlockingHit)
534           Объявляет — FMoverOnImpactParams ImpactParams(NAME_None, Hit, SlideDelta);
535           Вызывает MoverComponent->HandleImpact(ImpactParams)
540     Возвращает FMath::Clamp(PctOfTimeUsed, 0.f, 1.f)
544 Возвращает 0.f
```

<a id="sym-271558"></a>

## UGroundMovementUtils::ComputeDeflectedMoveOntoRamp

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/GroundMovementUtils.cpp, строка 547 · function

```
FVector UGroundMovementUtils::ComputeDeflectedMoveOntoRamp(const FVector & OrigMoveDelta,const FVector & UpDirection,const FHitResult & RampHitResult,float MaxWalkSlopeCosine,const bool bHitFromLineTrace)
```

AST · строки 547–563

```
549 Объявляет — const FVector FloorNormal = RampHitResult.ImpactNormal;
550 Объявляет — const FVector::FReal FloorNormalDot = FloorNormal.Dot(UpDirection);
551 Объявляет — const FVector::FReal ContactNormalDot = RampHitResult.Normal.Dot(UpDirection);
553 Если (FloorNormalDot < (1.f - UE_KINDA_SMALL_NUMBER) && FloorNormalDot > UE_KINDA_SMALL_NUMBER && ContactNormalDot > UE_KINDA_SMALL_NUMBER && UFloorQueryUtils::IsHitSurfaceWalkable(RampHitResult, UpDirection, MaxWalkSlopeCosine) && !bHitFromLineTrace)
558   Объявляет — const FPlane RampSurfacePlane(FVector::ZeroVector, FloorNormal);
559   Возвращает UMovementUtils::ConstrainToPlane(OrigMoveDelta, RampSurfacePlane, true)
562 Возвращает OrigMoveDelta
```

<a id="sym-271559"></a>

## UGroundMovementUtils::CanStepUpOnHitSurface

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/GroundMovementUtils.cpp, строка 565 · function

```
bool UGroundMovementUtils::CanStepUpOnHitSurface(const FHitResult & Hit)
```

AST · строки 565–600

```
567 Если (!Hit.IsValidBlockingHit())
569   Возвращает false
573 Объявляет — const UPrimitiveComponent* HitComponent = Hit.Component.Get();
574 Если (!HitComponent)
576   Возвращает true
579 Объявляет — APawn* PawnOwner = Cast<APawn>(Hit.GetActor());
581 Если (!HitComponent->CanCharacterStepUp(PawnOwner))
583   Возвращает false
588 Если (!Hit.HitObjectHandle.IsValid())
590   Возвращает true
593 Объявляет — const AActor* HitActor = Hit.HitObjectHandle.GetManagingActor();
594 Если (!HitActor->CanBeBaseForCharacter(PawnOwner))
596   Возвращает false
599 Возвращает true
```

<a id="sym-271560"></a>

## UGroundMovementUtils::TestGroundedMoveAlongHitSurface

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/GroundMovementUtils.cpp, строка 602 · function

```
float UGroundMovementUtils::TestGroundedMoveAlongHitSurface(const FMovingComponentSet & MovingComps,const FVector & OriginalMoveDelta,const FVector & LocationAtHit,const FQuat & TargetRotation,bool bHandleImpact,float MaxStepHeight,float MaxWalkSlopeCosine,FHitResult & InOutHit,FMovementRecord & InOutMoveRecord)
```

AST · строки 602–692

```
604 Если (!InOutHit.bBlockingHit)
606   Возвращает 0.f
609 Объявляет — float PctOfOrigDeltaToSlide = 1.f - InOutHit.Time;
611 Если (UMoverComponent* MoverComponent = MovingComps.MoverComponent.Get())
613   Объявляет — const FVector UpDirection = MoverComponent->GetUpDirection();
614   Объявляет — FVector SafeWalkNormal(InOutHit.Normal);
615   Объявляет — const FVector::FReal NormalDot = InOutHit.Normal.Dot(UpDirection);
618   Если (NormalDot > 0.f && !UFloorQueryUtils::IsHitSurfaceWalkable(InOutHit, UpDirection, MaxWalkSlopeCosine))
620     Записывает в SafeWalkNormal значение FVector::VectorPlaneProject(SafeWalkNormal, -UpDirection).GetSafeNormal()
623   Объявляет — float PctOfTimeUsed = 0.f;
624   Объявляет — const FVector OldSafeHitNormal = SafeWalkNormal;
626   Объявляет — FVector SlideDelta = UMovementUtils::ComputeSlideDelta(MovingComps, OriginalMoveDelta, PctOfOrigDeltaToSlide, SafeWalkNormal, InOutHit);
627   Объявляет — const FVector OriginalSlideDelta = SlideDelta;
629   Если (SlideDelta.Dot(OriginalMoveDelta) > 0.f)
631     Вызывает UAsyncMovementUtils::TestDepenetratingMove(MovingComps, LocationAtHit, LocationAtHit + SlideDelta, TargetRotation, TargetRotation, /*bShouldSweep*/ true, InOutHit, InOutMoveRecord)
633     Объявляет — FVector LocationInProgress = InOutHit.TraceStart + ((InOutHit.TraceEnd - InOutHit.TraceStart) * InOutHit.Time);
635     Записывает в PctOfTimeUsed значение InOutHit.Time
637     Если (InOutHit.IsValidBlockingHit())
640       Если (MoverComponent && bHandleImpact)
642         Объявляет — FMoverOnImpactParams ImpactParams(NAME_None, InOutHit, SlideDelta);
643         Вызывает MoverComponent->HandleImpact(ImpactParams)
647       Записывает в SlideDelta значение UMovementUtils::ComputeTwoWallAdjustedDelta(MovingComps, SlideDelta, InOutHit, OldSafeHitNormal)
648       Объявляет — const float SlideDeltaDot = SlideDelta.Dot(UpDirection);
649       Объявляет — const float HitNormalDot = InOutHit.Normal.Dot(UpDirection);
650       Если (SlideDeltaDot > 0.f && UFloorQueryUtils::IsHitSurfaceWalkable(InOutHit, UpDirection, MaxWalkSlopeCosine) && HitNormalDot > UE_KINDA_SMALL_NUMBER)
653         Объявляет — const float Time = (1.f - InOutHit.Time);
654         Объявляет — const FVector ScaledDelta = SlideDelta.GetSafeNormal() * SlideDelta.Size();
655         Объявляет — const FVector::FReal NewDeltaDot = (ScaledDelta.Dot(UpDirection) / HitNormalDot);
656         Объявляет — FVector SlideProjectedToGrav = FVector::VectorPlaneProject(OriginalSlideDelta, -UpDirection);
657         Записывает в SlideDelta значение (SlideProjectedToGrav + NewDeltaDot * UpDirection) * Time
660         Если (SlideDeltaDot > MaxStepHeight)
662           Объявляет — const float Rescale = MaxStepHeight / SlideDeltaDot;
663           Обновляет SlideDelta операцией *= с Rescale
666       Иначе
668         Записывает в SlideDelta значение FVector::VectorPlaneProject(SlideDelta, -UpDirection)
672       Если (!SlideDelta.IsNearlyZero(UE::MoverUtils::SMALL_MOVE_DISTANCE) && (SlideDelta | OriginalMoveDelta) > 0.f)
675         Вызывает UAsyncMovementUtils::TestDepenetratingMove(MovingComps, LocationInProgress, LocationInProgress + SlideDelta, TargetRotation, TargetRotation, /*bShouldSweep*/ true, InOutHit, InOutMoveRecord)
676         Обновляет PctOfTimeUsed операцией += с (InOutHit.Time * (1.f - PctOfTimeUsed))
679         Если (MoverComponent && bHandleImpact && InOutHit.bBlockingHit)
681           Объявляет — FMoverOnImpactParams ImpactParams(NAME_None, InOutHit, SlideDelta);
682           Вызывает MoverComponent->HandleImpact(ImpactParams)
687     Возвращает FMath::Clamp(PctOfTimeUsed, 0.f, 1.f)
691 Возвращает 0.f
```

<a id="sym-271561"></a>

## TestMoveToAdjustToFloorInternal

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/GroundMovementUtils.cpp, строка 695 · function

```
FVector TestMoveToAdjustToFloorInternal(const FMovingComponentSet & MovingComps,const FVector & Location,const FQuat & Rotation,float MaxWalkSlopeCosine,bool bPushAwayOnly,FFloorCheckResult & InOutCurrentFloor,FMovementRecord & InOutMoveRecord)
```

AST · строки 695–765

```
698 Если (!InOutCurrentFloor.IsWalkableFloor())
700   Возвращает Location
703 Объявляет — const FVector UpDirection = MovingComps.MoverComponent->GetUpDirection();
705 Объявляет — float OldFloorDist = InOutCurrentFloor.FloorDist;
706 Если (InOutCurrentFloor.bLineTrace)
708   Если (OldFloorDist < UE::FloorQueryUtility::MIN_FLOOR_DIST && InOutCurrentFloor.LineDist >= UE::FloorQueryUtility::MIN_FLOOR_DIST)
711     Возвращает Location
714   Записывает в OldFloorDist значение InOutCurrentFloor.LineDist
718 Если (OldFloorDist < UE::FloorQueryUtility::MIN_FLOOR_DIST || OldFloorDist > UE::FloorQueryUtility::MAX_FLOOR_DIST)
720   Объявляет — const float AvgFloorDist = (UE::FloorQueryUtility::MIN_FLOOR_DIST + UE::FloorQueryUtility::MAX_FLOOR_DIST) * 0.5f;
721   Объявляет — const float MoveDist = AvgFloorDist - OldFloorDist;
723   Если (bPushAwayOnly && MoveDist <= 0.0f)
725     Возвращает Location
728   Объявляет — FHitResult AdjustHit(1.f);
729   Объявляет — const float InitialUp = Location.Dot(UpDirection);
730   Объявляет — const FVector TargetAdjustedLocation = Location + (UpDirection * MoveDist);
733   Вызывает InOutMoveRecord.LockRelevancy(false)
735   Вызывает UAsyncMovementUtils::TestDepenetratingMove(MovingComps, Location, TargetAdjustedLocation, Rotation, Rotation, /*bShouldSweep*/ true, AdjustHit, InOutMoveRecord)
737   Вызывает InOutMoveRecord.UnlockRelevancy()
739   Объявляет — const FVector AdjustedLocation = AdjustHit.TraceStart + ((AdjustHit.TraceEnd - AdjustHit.TraceStart) * AdjustHit.Time);
741   Если (!AdjustHit.IsValidBlockingHit())
743     Обновляет InOutCurrentFloor.FloorDist операцией += с MoveDist
745   Иначе
745     Если (MoveDist > 0.f)
747       Объявляет — const float CurrentUp = AdjustedLocation.Dot(UpDirection);
748       Обновляет InOutCurrentFloor.FloorDist операцией += с CurrentUp - InitialUp
750     Иначе
752       Вызывает checkSlow(MoveDist < 0.f)
753       Объявляет — const float CurrentUp = AdjustedLocation.Dot(UpDirection);
754       Записывает в InOutCurrentFloor.FloorDist значение CurrentUp - AdjustHit.Location.Dot(UpDirection)
755       Если (UFloorQueryUtils::IsHitSurfaceWalkable(AdjustHit, UpDirection, MaxWalkSlopeCosine))
757         Вызывает InOutCurrentFloor.SetFromSweep(AdjustHit, InOutCurrentFloor.FloorDist, true)
761   Возвращает AdjustedLocation
764 Возвращает Location
```

<a id="sym-271562"></a>

## UGroundMovementUtils::TestMoveToAdjustToFloor

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/GroundMovementUtils.cpp, строка 768 · function

```
FVector UGroundMovementUtils::TestMoveToAdjustToFloor(const FMovingComponentSet & MovingComps,const FVector & Location,const FQuat & Rotation,float MaxWalkSlopeCosine,FFloorCheckResult & InOutCurrentFloor,FMovementRecord & InOutMoveRecord)
```

Возвращает результат TestMoveToAdjustToFloorInternal с аргументами MovingComps, Location, Rotation, MaxWalkSlopeCosine, /*bPushAwayOnly*/false, InOutCurrentFloor, InOutMoveRecord. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 768–771

```
770 Возвращает TestMoveToAdjustToFloorInternal(MovingComps, Location, Rotation, MaxWalkSlopeCosine, /*bPushAwayOnly*/false, InOutCurrentFloor, InOutMoveRecord)
```

<a id="sym-271563"></a>

## UGroundMovementUtils::TestMoveToKeepMinHeightAboveFloor

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/GroundMovementUtils.cpp, строка 774 · function

```
FVector UGroundMovementUtils::TestMoveToKeepMinHeightAboveFloor(const FMovingComponentSet & MovingComps,const FVector & Location,const FQuat & Rotation,float MaxWalkSlopeCosine,FFloorCheckResult & InOutCurrentFloor,FMovementRecord & InOutMoveRecord)
```

Возвращает результат TestMoveToAdjustToFloorInternal с аргументами MovingComps, Location, Rotation, MaxWalkSlopeCosine, /*bPushAwayOnly*/true, InOutCurrentFloor, InOutMoveRecord. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 774–777

```
776 Возвращает TestMoveToAdjustToFloorInternal(MovingComps, Location, Rotation, MaxWalkSlopeCosine, /*bPushAwayOnly*/true, InOutCurrentFloor, InOutMoveRecord)
```

<a id="sym-271564"></a>

## UGroundMovementUtils::TestMoveToStepOver

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/GroundMovementUtils.cpp, строка 781 · function

```
float UGroundMovementUtils::TestMoveToStepOver(const FMovingComponentSet & MovingComps,const FVector & GravDir,float MaxStepHeight,const FFloorCheckSettings & FloorCheckSettings,const FVector & MoveDelta,const FQuat & Rotation,const FHitResult & MoveHitResult,const FFloorCheckResult & CurrentFloor,bool bIsFalling,FOptionalFloorCheckResult * OutFloorTestResult,FVector & OutFinalLocation,FMovementRecord & InOutMoveRecord)
```

AST с фрагментами · строки 781–1087

```
783 Если (!UGroundMovementUtils::CanStepUpOnHitSurface(MoveHitResult) || MaxStepHeight <= 0.f)
785   Возвращает 0
788 Объявляет — float PercentMovementUsed = 0;
790 Объявляет — TArray<FMovementSubstep> QueuedSubsteps;
792 Объявляет — FVector UpDirection = MovingComps.MoverComponent->GetUpDirection();
794 Объявляет — const FVector OldLocation = MoveHitResult.TraceStart + ((MoveHitResult.TraceEnd - MoveHitResult.TraceStart) * MoveHitResult.Time);
795 Объявляет — FVector LocationInProgress = OldLocation;
797 Объявляет — float PawnRadius(0.0f), PawnHalfHeight(0.0f);
798 Если (const UCapsuleComponent* CapsuleComponent = Cast<UCapsuleComponent>(MovingComps.UpdatedPrimitive.Get()))
800   Вызывает CapsuleComponent->GetScaledCapsuleSize(PawnRadius, PawnHalfHeight)
802 Иначе
802   Если (MovingComps.UpdatedPrimitive.IsValid())
804     Вызывает MovingComps.UpdatedPrimitive->CalcBoundingCylinder(PawnRadius, PawnHalfHeight)
807 Объявляет — USceneComponent* RootComponent = MovingComps.UpdatedComponent.Get();
810 Объявляет — const float InitialImpactDot = MoveHitResult.ImpactPoint.Dot(UpDirection);
811 Объявляет — const float OldLocationDot = OldLocation.Dot(UpDirection);
812 Если (InitialImpactDot > OldLocationDot + (PawnHalfHeight - PawnRadius))
814   Вызывает UE_LOGF(LogMover, VeryVerbose, "Not stepping up due to top of shape hitting something")
815   Возвращает 0
819 Если (GravDir.IsZero())
821   Вызывает UE_LOGF(LogMover, VeryVerbose, "Not stepping up because there's no gravity")
822   Возвращает 0
826 Вызывает ensure(GravDir.IsNormalized())
828 Объявляет — float StepTravelUpHeight = MaxStepHeight;
829 Объявляет — float StepTravelDownHeight = StepTravelUpHeight;
830 Объявляет — const float StepSideDot = -1.f * FVector::DotProduct(MoveHitResult.ImpactNormal, GravDir);
831 Объявляет — float PawnInitialFloorBaseDot = OldLocationDot - PawnHalfHeight;
832 Объявляет — float PawnFloorPointDot = PawnInitialFloorBaseDot;
834 Если (CurrentFloor.IsWalkableFloor())
837   Объявляет — const float FloorDist = FMath::Max(0.f, CurrentFloor.GetDistanceToFloor());
838   Обновляет PawnInitialFloorBaseDot операцией -= с FloorDist
839   Записывает в StepTravelUpHeight значение FMath::Max(StepTravelUpHeight - FloorDist, 0.f)
840   Записывает в StepTravelDownHeight значение (MaxStepHeight + UE::FloorQueryUtility::MAX_FLOOR_DIST * 2.f)
842   Объявляет — const bool bHitVerticalFace = !UFloorQueryUtils::IsWithinEdgeTolerance(MoveHitResult.Location, MoveHitResult.ImpactPoint, PawnRadius, UpDirection);
843   Если (!CurrentFloor.bLineTrace && !bHitVerticalFace)
845     Записывает в PawnFloorPointDot значение CurrentFloor.HitResult.ImpactPoint.Dot(UpDirection)
847   Иначе
850     Обновляет PawnFloorPointDot операцией -= с CurrentFloor.FloorDist
855 Если (InitialImpactDot <= PawnInitialFloorBaseDot)
857   Вызывает UE_LOGF(LogMover, VeryVerbose, "Not stepping up because the impact is below us")
858   Возвращает 0
861 Объявляет — FMoverCollisionParams CollisionParams(MovingComps.UpdatedComponent.Get());
863 Объявляет — FHitResult SweepUpHit(1.f);
865 Объявляет — const FVector UpAdjustment = -GravDir * StepTravelUpHeight;
867 Объявляет — const bool bDidStepUp = UAsyncMovementUtils::TestMoveComponent_Internal(MovingComps, LocationInProgress, LocationInProgress + UpAdjustment, Rotation, Rotation, /*bShouldSweep=*/ true, CollisionParams, SweepUpHit);
869 Вызывает UE_LOGF(LogMover, VeryVerbose, "TestMoveToStepOver Up: %ls (role %i) UpAdjustment=%ls DidMove=%i", *GetNameSafe(RootComponent->GetOwner()), RootComponent->GetOwnerRole(), *UpAdjustment.ToCompactString(), bDidStepUp)
872 Если (SweepUpHit.bStartPenetrating)
875   Вызывает UE_LOGF(LogMover, VeryVerbose, "Reverting step-up attempt because we started in a penetrating state")
876   Возвращает 0
879 Объявляет — FVector UpStepDelta = (SweepUpHit.TraceStart + ((SweepUpHit.TraceEnd - SweepUpHit.TraceStart) * SweepUpHit.Time)) - LocationInProgress;
882 Вызывает QueuedSubsteps.Add(FMovementSubstep(StepUpSubstepName, UpStepDelta, false))
883 Обновляет LocationInProgress операцией += с UpStepDelta
886 Объявляет — FHitResult StepFwdHit(1.f);
887 Объявляет — const bool bDidStepFwd = UAsyncMovementUtils::TestMoveComponent_Internal(MovingComps, LocationInProgress, LocationInProgress + MoveDelta, Rotation, Rotation, /*bShouldSweep=*/ true, CollisionParams, StepFwdHit);
889 Объявляет — FVector FwdStepDelta = (StepFwdHit.TraceStart + ((StepFwdHit.TraceEnd - StepFwdHit.TraceStart) * StepFwdHit.Time)) - LocationInProgress;
891 Вызывает UE_LOGF(LogMover, VeryVerbose, "TestMoveToStepOver Fwd: %ls (role %i) MoveDelta=%ls DidMove=%i", *GetNameSafe(RootComponent->GetOwner()), RootComponent->GetOwnerRole(), *MoveDelta.ToCompactString(), bDidStepFwd)
895 Если (StepFwdHit.bBlockingHit)
897   Если (StepFwdHit.bStartPenetrating)
900     Вызывает UE_LOGF(LogMover, VeryVerbose, "Reverting step-fwd attempt during step-up, because we started in a penetrating state")
901     Возвращает 0
904   Объявляет — UMoverComponent* MoverComp = MovingComps.MoverComponent.Get();
908   Если (MoverComp && SweepUpHit.bBlockingHit && StepFwdHit.bBlockingHit)
910     Объявляет — FMoverOnImpactParams ImpactParams(NAME_None, SweepUpHit, MoveDelta);
911     Вызывает MoverComp->HandleImpact(ImpactParams)
915   Если (MoverComp)
917     Объявляет — FMoverOnImpactParams ImpactParams(NAME_None, StepFwdHit, MoveDelta);
918     Вызывает MoverComp->HandleImpact(ImpactParams)
922   Вызывает QueuedSubsteps.Add(FMovementSubstep(StepFwdSubstepName, FwdStepDelta, true))
923   Обновляет LocationInProgress операцией += с FwdStepDelta
925   Записывает в PercentMovementUsed значение StepFwdHit.Time
928   Если (bIsFalling)
931     Перебор — for (FMovementSubstep Substep : QueuedSubsteps)
933       Вызывает InOutMoveRecord.Append(Substep)
936     Записывает в OutFinalLocation значение LocationInProgress
937     Возвращает PercentMovementUsed
942   Объявляет — const float ForwardHitTime = StepFwdHit.Time;
945   Вызывает InOutMoveRecord.LockRelevancy(false)
947   Объявляет — const float ForwardSlideAmount = TestGroundedMoveAlongHitSurface(MovingComps, MoveDelta, LocationInProgress, Rotation, /*bHandleImpact=*/true, MaxStepHeight, FloorCheckSettings.MaxWalkSlopeCosine, StepFwdHit, IN OUT InOutMoveRecord);
949   Объявляет — const FVector FwdSlideDelta = (StepFwdHit.TraceStart + ((StepFwdHit.TraceEnd - StepFwdHit.TraceStart) * StepFwdHit.Time)) - LocationInProgress;
951   Вызывает QueuedSubsteps.Add(FMovementSubstep(SlideSubstepName, FwdSlideDelta, true))
952   Обновляет LocationInProgress операцией += с FwdSlideDelta
954   Обновляет PercentMovementUsed операцией += с ForwardSlideAmount * (1 - PercentMovementUsed)
956   Вызывает InOutMoveRecord.UnlockRelevancy()
958   Если (bIsFalling)
960     Вызывает UE_LOGF(LogMover, VeryVerbose, "Reverting step-fwd attempt during step-up, because we could not adjust without falling")
961     Возвращает 0
965   Если (ForwardHitTime == 0.f && ForwardSlideAmount == 0.f)
967     Вызывает UE_LOGF(LogMover, VeryVerbose, "Reverting step-fwd attempt during step-up, because no movement differences occurred")
968     Возвращает 0
971 Иначе
974   Вызывает QueuedSubsteps.Add(FMovementSubstep(StepFwdSubstepName, FwdStepDelta, true))
975   Обновляет LocationInProgress операцией += с FwdStepDelta
976   Записывает в PercentMovementUsed значение 1.f
981 Объявляет — const FVector StepDownAdjustment = GravDir * StepTravelDownHeight;
983 Объявляет — const bool bDidStepDown = UAsyncMovementUtils::TestMoveComponent_Internal(MovingComps, LocationInProgress, LocationInProgress + StepDownAdjustment, Rotation, Rotation, /*bShouldSweep=*/ true, CollisionParams, StepFwdHit);
986 Вызывает UE_LOGF(LogMover, VeryVerbose, "TestMoveToStepOver Down: %ls (role %i) StepDownAdjustment=%ls DidMove=%i", *GetNameSafe(RootComponent->GetOwner()), RootComponent->GetOwnerRole(), *StepDownAdjustment.ToCompactString(), bDidStepDown)
991 Если (StepFwdHit.bStartPenetrating)
993   Вызывает UE_LOGF(LogMover, VeryVerbose, "Reverting step-down attempt during step-up/step-fwd, because we started in a penetrating state")
994   Возвращает 0
997 Объявляет — FOptionalFloorCheckResult StepDownResult;
998 Если (StepFwdHit.IsValidBlockingHit())
1001   Объявляет — const float DeltaDot = (StepFwdHit.ImpactPoint.Dot(UpDirection)) - PawnFloorPointDot;
1002   Если (DeltaDot > MaxStepHeight)
1004     Вызывает UE_LOGF(LogMover, VeryVerbose, "Reject step-down attempt during step-up/step-fwd, because it made us travel too high (too high Height %.3f) up from floor base %f to %f", DeltaDot, PawnInitialFloorBaseDot, StepFwdHit.ImpactPoint.Z)
1005     Возвращает 0
1009   Если (!UFloorQueryUtils::IsHitSurfaceWalkable(StepFwdHit, UpDirection, FloorCheckSettings.MaxWalkSlopeCosine))
1012     Объявляет — const bool bNormalTowardsMe = (MoveDelta | StepFwdHit.ImpactNormal) < 0.f;
1013     Если (bNormalTowardsMe)
1015       Вызывает UE_LOGF(LogMover, VeryVerbose, "Reject step-down attempt during step-up/step-fwd, due to unwalkable normal %ls opposed to movement", *StepFwdHit.ImpactNormal.ToString())
1016       Возвращает 0
1021     Если (StepFwdHit.Location.Dot(UpDirection) > OldLocationDot)
1023       Вызывает UE_LOGF(LogMover, VeryVerbose, "Reject step-down attempt during step-up/step-fwd, due to unwalkable normal %ls above old position)", *StepFwdHit.ImpactNormal.ToString())
1024       Возвращает 0
1029   Если (!UFloorQueryUtils::IsWithinEdgeTolerance(StepFwdHit.Location, StepFwdHit.ImpactPoint, PawnRadius, UpDirection))
1031     Вызывает UE_LOGF(LogMover, VeryVerbose, "Reject step-down attempt during step-up/step-fwd, due to being outside edge tolerance")
1032     Возвращает 0
1036   Если (DeltaDot > 0.f && !UGroundMovementUtils::CanStepUpOnHitSurface(StepFwdHit))
1038     Вызывает UE_LOGF(LogMover, VeryVerbose, "Reject step-down attempt during step-up/step-fwd, due to being up onto surface with !CanStepUpOnHitSurface")
1039     Возвращает 0
1043   Если (OutFloorTestResult != NULL)
1046     Вызывает UFloorQueryUtils::FindFloor(MovingComps, FloorCheckSettings, LocationInProgress, StepDownResult.FloorTestResult)
1050     Если (StepFwdHit.Location.Dot(UpDirection) > OldLocationDot)
1054       Объявляет — const float MAX_STEP_SIDE_DOT = 0.08f;
1055       Если (!StepDownResult.FloorTestResult.bBlockingHit && StepSideDot < MAX_STEP_SIDE_DOT)
1057         Вызывает UE_LOGF(LogMover, VeryVerbose, "Reject step-down attempt during step-up/step-fwd, due to it being an unperchable step")
1058         Возвращает 0
1062     Записывает в StepDownResult.bHasFloorResult значение true
1066 Объявляет — const FVector StepDownDelta = (StepFwdHit.TraceStart + ((StepFwdHit.TraceEnd - StepFwdHit.TraceStart) * StepFwdHit.Time)) - LocationInProgress;
1070 Вызывает QueuedSubsteps.Add(FMovementSubstep(StepDownSubstepName, StepDownDelta, false))
1071 Обновляет LocationInProgress операцией += с StepDownDelta
1074 Если (OutFloorTestResult != NULL)
1076   Записывает в *OutFloorTestResult значение StepDownResult
1080 Перебор — for (FMovementSubstep Substep : QueuedSubsteps)
1082   Вызывает InOutMoveRecord.Append(Substep)
1085 Записывает в OutFinalLocation значение LocationInProgress
1086 Возвращает PercentMovementUsed
```

<a id="sym-271565"></a>

## UGroundMovementUtils::TestMoveToStepOver

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/GroundMovementUtils.cpp, строка 1090 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS float UGroundMovementUtils::TestMoveToStepOver(const FMovingComponentSet & MovingComps,const FVector & GravDir,float MaxStepHeight,float MaxWalkSlopeCosine,bool bUseFlatBaseForFloorChecks,float FloorSweepDistance,const FVector & MoveDelta,const FQuat & Rotation,const FHitResult & MoveHitResult,const FFloorCheckResult & CurrentFloor,bool bIsFalling,FOptionalFloorCheckResult * OutFloorTestResult,FVector & OutFinalLocation,FMovementRecord & InOutMoveRecord,float PerchRadiusThreshold)
```

AST · строки 1090–1098

```
1092 Объявляет — FFloorCheckSettings Settings;
1093 Записывает в Settings.FloorSweepDistance значение FloorSweepDistance
1094 Записывает в Settings.MaxWalkSlopeCosine значение MaxWalkSlopeCosine
1095 Записывает в Settings.bUseFlatBaseForFloorChecks значение bUseFlatBaseForFloorChecks
1096 Записывает в Settings.PerchRadiusThreshold значение PerchRadiusThreshold
1097 Возвращает TestMoveToStepOver(MovingComps, GravDir, MaxStepHeight, Settings, MoveDelta, Rotation, MoveHitResult, CurrentFloor, bIsFalling, OutFloorTestResult, OutFinalLocation, InOutMoveRecord)
```

<a id="sym-271566"></a>

## ULinearTurnGenerator::GetTurn_Implementation

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/ModularMovement.cpp, строка 11 · function

```
FVector ULinearTurnGenerator::GetTurn_Implementation(FRotator TargetOrientation,const FMoverTickStartData & FullStartState,const FMoverDefaultSyncState & MoverState,const FMoverTimeStep & TimeStep,const FProposedMove & ProposedMove,UMoverBlackboard * SimBlackboard)
```

AST · строки 11–46

```
13 Объявляет — FVector AngularVelocityDpS(FVector::ZeroVector);
15 Объявляет — const float DeltaSeconds = TimeStep.StepMs * 0.001f;
17 Если (DeltaSeconds > 0.f)
19   Объявляет — FRotator AngularDelta = (TargetOrientation - MoverState.GetOrientation_WorldSpace());
20   Объявляет — FRotator Winding, Remainder;
22   Вызывает AngularDelta.GetWindingAndRemainder(Winding, Remainder)
24   Объявляет — FRotator AngularVelocityRotator = Remainder * (1.f / DeltaSeconds);
26   Если (HeadingRate >= 0.f)
28     Записывает в AngularVelocityRotator.Yaw значение FMath::Clamp(AngularVelocityRotator.Yaw, -HeadingRate, HeadingRate)
31   Если (PitchRate >= 0.f)
33     Записывает в AngularVelocityRotator.Pitch значение FMath::Clamp(AngularVelocityRotator.Pitch, -PitchRate, PitchRate)
36   Если (RollRate >= 0.f)
38     Записывает в AngularVelocityRotator.Roll значение FMath::Clamp(AngularVelocityRotator.Roll, -RollRate, RollRate)
41   Записывает в AngularDelta значение AngularVelocityRotator * DeltaSeconds
42   Записывает в AngularVelocityDpS значение FMath::RadiansToDegrees(AngularDelta.Quaternion().ToRotationVector()) / DeltaSeconds
45 Возвращает AngularVelocityDpS
```

<a id="sym-271567"></a>

## CalcExactDampedInterpolation

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/ModularMovement.cpp, строка 50 · function

```
float CalcExactDampedInterpolation(float CurrentVal,float TargetVal,float HalflifeTime,float DeltaTime)
```

AST · строки 50–53

```
52 Возвращает FMath::Lerp(CurrentVal, TargetVal, 1.f - FMath::Pow(2.f, (-DeltaTime / HalflifeTime)))
```

<a id="sym-271568"></a>

## UExactDampedTurnGenerator::GetTurn_Implementation

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/ModularMovement.cpp, строка 55 · function

```
FVector UExactDampedTurnGenerator::GetTurn_Implementation(FRotator TargetOrientation,const FMoverTickStartData & FullStartState,const FMoverDefaultSyncState & MoverState,const FMoverTimeStep & TimeStep,const FProposedMove & ProposedMove,UMoverBlackboard * SimBlackboard)
```

AST · строки 55–80

```
57 Объявляет — FVector AngularVelocityDpS(FVector::ZeroVector);
59 Объявляет — const float DeltaSeconds = TimeStep.StepMs * 0.001f;
61 Если (DeltaSeconds > 0.f && HalfLifeSeconds > UE_KINDA_SMALL_NUMBER)
63   Объявляет — FRotator AngularDelta = (TargetOrientation - MoverState.GetOrientation_WorldSpace());
64   Объявляет — FRotator Winding, Remainder;
66   Вызывает AngularDelta.GetWindingAndRemainder(Winding, Remainder)
68   Объявляет — const float OneOverDeltaSecs = 1.f / DeltaSeconds;
69   Объявляет — FRotator AngularVelocityRotator;
71   Записывает в AngularVelocityRotator.Yaw значение CalcExactDampedInterpolation(0.f, Remainder.Yaw, HalfLifeSeconds, DeltaSeconds) * OneOverDeltaSecs
72   Записывает в AngularVelocityRotator.Pitch значение CalcExactDampedInterpolation(0.f, Remainder.Pitch, HalfLifeSeconds, DeltaSeconds) * OneOverDeltaSecs
73   Записывает в AngularVelocityRotator.Roll значение CalcExactDampedInterpolation(0.f, Remainder.Roll, HalfLifeSeconds, DeltaSeconds) * OneOverDeltaSecs
75   Записывает в AngularDelta значение AngularVelocityRotator * DeltaSeconds
76   Записывает в AngularVelocityDpS значение FMath::RadiansToDegrees(AngularDelta.Quaternion().ToRotationVector()) / DeltaSeconds
79 Возвращает AngularVelocityDpS
```

<a id="sym-271569"></a>

## UMovementMixer::UMovementMixer

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementMixer.cpp, строка 10 · function

```
UMovementMixer::UMovementMixer()
```

AST · строки 10–14

```
11 Инициализирует — : CurrentHighestPriority(0) , CurrentLayeredMoveStartTime(TNumericLimits<float>::Max())
13 Пустое тело функции.
```

<a id="sym-271570"></a>

## UMovementMixer::MixLayeredMove

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementMixer.cpp, строка 16 · function

```
void UMovementMixer::MixLayeredMove(const FLayeredMoveBase & ActiveMove,const FProposedMove & MoveStep,FProposedMove & OutCumulativeMove)
```

AST · строки 16–97

```
18 Если (OutCumulativeMove.PreferredMode != MoveStep.PreferredMode && !OutCumulativeMove.PreferredMode.IsNone() && !MoveStep.PreferredMode.IsNone())
20   Вызывает UE_LOGF(LogMover, Log, "Multiple LayeredMoves are conflicting with preferred moves. %ls will override %ls", *MoveStep.PreferredMode.ToString(), *OutCumulativeMove.PreferredMode.ToString())
24 Если (MoveStep.bHasDirIntent && OutCumulativeMove.MixMode != EMoveMixMode::OverrideAll && ActiveMove.Priority >= CurrentHighestPriority)
26   Если (OutCumulativeMove.bHasDirIntent)
28     Вызывает UE_LOGF(LogMover, Log, "Multiple LayeredMoves are setting direction intent and the layered move with highest priority will be used.")
31   Записывает в OutCumulativeMove.bHasDirIntent значение MoveStep.bHasDirIntent
32   Записывает в OutCumulativeMove.DirectionIntent значение MoveStep.DirectionIntent
35 Если (MoveStep.MixMode == EMoveMixMode::OverrideVelocity)
37   Если (CheckPriority(&ActiveMove, CurrentHighestPriority, CurrentLayeredMoveStartTime))
39     Если (OutCumulativeMove.MixMode == EMoveMixMode::OverrideVelocity || OutCumulativeMove.MixMode == EMoveMixMode::OverrideAll)
41       Вызывает UE_LOGF(LogMover, Log, "Multiple LayeredMoves with Override mix mode are active simultaneously. Layered move with the highest priority will take effect.")
44     Если (!MoveStep.PreferredMode.IsNone() && OutCumulativeMove.MixMode != EMoveMixMode::OverrideAll)
46       Записывает в OutCumulativeMove.PreferredMode значение MoveStep.PreferredMode
49     Записывает в OutCumulativeMove.MixMode значение EMoveMixMode::OverrideVelocity
50     Записывает в OutCumulativeMove.LinearVelocity значение MoveStep.LinearVelocity
51     Записывает в OutCumulativeMove.AngularVelocityDegrees значение MoveStep.AngularVelocityDegrees
54 Иначе
54   Если (MoveStep.MixMode == EMoveMixMode::AdditiveVelocity)
56     Если (OutCumulativeMove.MixMode != EMoveMixMode::OverrideVelocity && OutCumulativeMove.MixMode != EMoveMixMode::OverrideAll)
58       Если (!MoveStep.PreferredMode.IsNone())
60         Записывает в OutCumulativeMove.PreferredMode значение MoveStep.PreferredMode
63       Обновляет OutCumulativeMove.LinearVelocity операцией += с MoveStep.LinearVelocity
64       Обновляет OutCumulativeMove.AngularVelocityDegrees операцией += с MoveStep.AngularVelocityDegrees
67   Иначе
67     Если (MoveStep.MixMode == EMoveMixMode::OverrideAll)
69       Если (CheckPriority(&ActiveMove, CurrentHighestPriority, CurrentLayeredMoveStartTime))
71         Если (OutCumulativeMove.MixMode == EMoveMixMode::OverrideVelocity || OutCumulativeMove.MixMode == EMoveMixMode::OverrideAll)
73           Вызывает UE_LOGF(LogMover, Log, "Multiple LayeredMoves with Override mix mode are active simultaneously. Layered move with the highest priority will take effect.")
76         Записывает в OutCumulativeMove значение MoveStep
77         Записывает в OutCumulativeMove.MixMode значение EMoveMixMode::OverrideAll
80     Иначе
80       Если (MoveStep.MixMode == EMoveMixMode::OverrideAllExceptVerticalVelocity)
82         Если (CheckPriority(&ActiveMove, CurrentHighestPriority, CurrentLayeredMoveStartTime))
84           Если (OutCumulativeMove.MixMode == EMoveMixMode::OverrideVelocity || OutCumulativeMove.MixMode == EMoveMixMode::OverrideAll || OutCumulativeMove.MixMode == EMoveMixMode::OverrideAllExceptVerticalVelocity)
86             Вызывает UE_LOGF(LogMover, Log, "Multiple LayeredMoves with Override mix mode are active simultaneously. Layered move with the highest priority will take effect.")
89           Записывает в OutCumulativeMove значение MoveStep
90           Записывает в OutCumulativeMove.MixMode значение EMoveMixMode::OverrideAllExceptVerticalVelocity
93       Иначе
95         Вызывает ensureMsgf(false, TEXT("Unhandled move mix mode was found."))
```

<a id="sym-271571"></a>

## UMovementMixer::MixLayeredMove

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementMixer.cpp, строка 99 · function

```
void UMovementMixer::MixLayeredMove(const FLayeredMoveInstance & ActiveMove,const FProposedMove & MoveStep,FProposedMove & OutCumulativeMove)
```

AST · строки 99–180

```
101 Если (OutCumulativeMove.PreferredMode != MoveStep.PreferredMode && !OutCumulativeMove.PreferredMode.IsNone() && !MoveStep.PreferredMode.IsNone())
103   Вызывает UE_LOGF(LogMover, Log, "Multiple LayeredMoves are conflicting with preferred moves. %ls will override %ls", *MoveStep.PreferredMode.ToString(), *OutCumulativeMove.PreferredMode.ToString())
107 Если (MoveStep.bHasDirIntent && OutCumulativeMove.MixMode != EMoveMixMode::OverrideAll && ActiveMove.GetPriority() >= CurrentHighestPriority)
109   Если (OutCumulativeMove.bHasDirIntent)
111     Вызывает UE_LOGF(LogMover, Log, "Multiple LayeredMoves are setting direction intent and the layered move with highest priority will be used.")
114   Записывает в OutCumulativeMove.bHasDirIntent значение MoveStep.bHasDirIntent
115   Записывает в OutCumulativeMove.DirectionIntent значение MoveStep.DirectionIntent
118 Если (MoveStep.MixMode == EMoveMixMode::OverrideVelocity)
120   Если (CheckPriority(ActiveMove.GetPriority(), ActiveMove.GetStartingTimeMs(), CurrentHighestPriority, CurrentLayeredMoveStartTime))
122     Если (OutCumulativeMove.MixMode == EMoveMixMode::OverrideVelocity || OutCumulativeMove.MixMode == EMoveMixMode::OverrideAll)
124       Вызывает UE_LOGF(LogMover, Log, "Multiple LayeredMoves with Override mix mode are active simultaneously. Layered move with the highest priority will take effect.")
127     Если (!MoveStep.PreferredMode.IsNone() && OutCumulativeMove.MixMode != EMoveMixMode::OverrideAll)
129       Записывает в OutCumulativeMove.PreferredMode значение MoveStep.PreferredMode
132     Записывает в OutCumulativeMove.MixMode значение EMoveMixMode::OverrideVelocity
133     Записывает в OutCumulativeMove.LinearVelocity значение MoveStep.LinearVelocity
134     Записывает в OutCumulativeMove.AngularVelocityDegrees значение MoveStep.AngularVelocityDegrees
137 Иначе
137   Если (MoveStep.MixMode == EMoveMixMode::AdditiveVelocity)
139     Если (OutCumulativeMove.MixMode != EMoveMixMode::OverrideVelocity && OutCumulativeMove.MixMode != EMoveMixMode::OverrideAll)
141       Если (!MoveStep.PreferredMode.IsNone())
143         Записывает в OutCumulativeMove.PreferredMode значение MoveStep.PreferredMode
146       Обновляет OutCumulativeMove.LinearVelocity операцией += с MoveStep.LinearVelocity
147       Обновляет OutCumulativeMove.AngularVelocityDegrees операцией += с MoveStep.AngularVelocityDegrees
150   Иначе
150     Если (MoveStep.MixMode == EMoveMixMode::OverrideAll)
152       Если (CheckPriority(ActiveMove.GetPriority(), ActiveMove.GetStartingTimeMs(), CurrentHighestPriority, CurrentLayeredMoveStartTime))
154         Если (OutCumulativeMove.MixMode == EMoveMixMode::OverrideVelocity || OutCumulativeMove.MixMode == EMoveMixMode::OverrideAll)
156           Вызывает UE_LOGF(LogMover, Log, "Multiple LayeredMoves with Override mix mode are active simultaneously. Layered move with the highest priority will take effect.")
159         Записывает в OutCumulativeMove значение MoveStep
160         Записывает в OutCumulativeMove.MixMode значение EMoveMixMode::OverrideAll
163     Иначе
163       Если (MoveStep.MixMode == EMoveMixMode::OverrideAllExceptVerticalVelocity)
165         Если (CheckPriority(ActiveMove.GetPriority(), ActiveMove.GetStartingTimeMs(), CurrentHighestPriority, CurrentLayeredMoveStartTime))
167           Если (OutCumulativeMove.MixMode == EMoveMixMode::OverrideVelocity || OutCumulativeMove.MixMode == EMoveMixMode::OverrideAll || OutCumulativeMove.MixMode == EMoveMixMode::OverrideAllExceptVerticalVelocity)
169             Вызывает UE_LOGF(LogMover, Log, "Multiple LayeredMoves with Override mix mode are active simultaneously. Layered move with the highest priority will take effect.")
172           Записывает в OutCumulativeMove значение MoveStep
173           Записывает в OutCumulativeMove.MixMode значение EMoveMixMode::OverrideAllExceptVerticalVelocity
176       Иначе
178         Вызывает ensureMsgf(false, TEXT("Unhandled move mix mode was found."))
```

<a id="sym-271572"></a>

## UMovementMixer::MixProposedMoves

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementMixer.cpp, строка 182 · function

```
void UMovementMixer::MixProposedMoves(const FProposedMove & MoveToMix,FVector UpDirection,FProposedMove & OutCumulativeMove)
```

AST · строки 182–218

```
184 Если (MoveToMix.bHasDirIntent && OutCumulativeMove.MixMode != EMoveMixMode::OverrideAll)
186   Записывает в OutCumulativeMove.bHasDirIntent значение MoveToMix.bHasDirIntent
187   Записывает в OutCumulativeMove.DirectionIntent значение MoveToMix.DirectionIntent
191 Если (MoveToMix.MixMode == EMoveMixMode::OverrideAll)
193   Записывает в OutCumulativeMove значение MoveToMix
195 Иначе
195   Если (MoveToMix.MixMode == EMoveMixMode::AdditiveVelocity)
197     Обновляет OutCumulativeMove.LinearVelocity операцией += с MoveToMix.LinearVelocity
198     Обновляет OutCumulativeMove.AngularVelocityDegrees операцией += с MoveToMix.AngularVelocityDegrees
200   Иначе
200     Если (MoveToMix.MixMode == EMoveMixMode::OverrideVelocity)
202       Записывает в OutCumulativeMove.LinearVelocity значение MoveToMix.LinearVelocity
203       Записывает в OutCumulativeMove.AngularVelocityDegrees значение MoveToMix.AngularVelocityDegrees
205     Иначе
205       Если (MoveToMix.MixMode == EMoveMixMode::OverrideAllExceptVerticalVelocity)
207         Объявляет — const FVector IncomingVerticalVelocity = MoveToMix.LinearVelocity.ProjectOnToNormal(UpDirection);
208         Объявляет — const FVector IncomingNonVerticalVelocity = MoveToMix.LinearVelocity - IncomingVerticalVelocity;
209         Объявляет — const FVector ExistingVerticalVelocity = OutCumulativeMove.LinearVelocity.ProjectOnToNormal(UpDirection);
211         Записывает в OutCumulativeMove значение MoveToMix
212         Записывает в OutCumulativeMove.LinearVelocity значение IncomingNonVerticalVelocity + ExistingVerticalVelocity
214       Иначе
216         Вызывает ensureMsgf(false, TEXT("Unhandled move mix mode was found."))
```

<a id="sym-271573"></a>

## UMovementMixer::ResetMixerState

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementMixer.cpp, строка 220 · function

```
void UMovementMixer::ResetMixerState()
```

AST · строки 220–224

```
222 Записывает в CurrentHighestPriority значение 0
223 Записывает в CurrentLayeredMoveStartTime значение TNumericLimits<double>::Max()
```

<a id="sym-271574"></a>

## UMovementMixer::CheckPriority

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementMixer.cpp, строка 226 · function

```
bool UMovementMixer::CheckPriority(const FLayeredMoveBase * LayeredMove,uint8 & InOutHighestPriority,double & InOutCurrentLayeredMoveStartTimeMs)
```

AST · строки 226–241

```
228 Если (LayeredMove->Priority > InOutHighestPriority)
230   Записывает в InOutHighestPriority значение LayeredMove->Priority
231   Записывает в InOutCurrentLayeredMoveStartTimeMs значение LayeredMove->StartSimTimeMs
232   Возвращает true
234 Если (LayeredMove->Priority == InOutHighestPriority && LayeredMove->StartSimTimeMs < InOutCurrentLayeredMoveStartTimeMs)
236   Записывает в InOutCurrentLayeredMoveStartTimeMs значение LayeredMove->StartSimTimeMs
237   Возвращает true
240 Возвращает false
```

<a id="sym-271575"></a>

## UMovementMixer::CheckPriority

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementMixer.cpp, строка 243 · function

```
bool UMovementMixer::CheckPriority(const uint8 LayeredMovePriority,const double LayeredMoveStartTimeMs,uint8 & InOutHighestPriority,double & InOutCurrentLayeredMoveStartTimeMs)
```

AST · строки 243–258

```
245 Если (LayeredMovePriority > InOutHighestPriority)
247   Записывает в InOutHighestPriority значение LayeredMovePriority
248   Записывает в InOutCurrentLayeredMoveStartTimeMs значение LayeredMoveStartTimeMs
249   Возвращает true
251 Если (LayeredMovePriority == InOutHighestPriority && LayeredMoveStartTimeMs < InOutCurrentLayeredMoveStartTimeMs)
253   Записывает в InOutCurrentLayeredMoveStartTimeMs значение LayeredMoveStartTimeMs
254   Возвращает true
257 Возвращает false
```

<a id="sym-271576"></a>

## FMovementRecord::Reset

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementRecord.cpp, строка 8 · function

```
void FMovementRecord::Reset()
```

AST · строки 8–18

```
10 Записывает в TotalMoveDelta значение FVector::ZeroVector
11 Записывает в RelevantMoveDelta значение FVector::ZeroVector
12 Записывает в TotalDeltaSeconds значение 0.f
14 Записывает в bIsRelevancyLocked значение false
15 Записывает в bRelevancyLockValue значение false
17 Вызывает Substeps.Empty(Substeps.Num())
```

<a id="sym-271577"></a>

## FMovementRecord::Append

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementRecord.cpp, строка 20 · function

```
void FMovementRecord::Append(FMovementSubstep Substep)
```

AST · строки 20–35

```
22 Если (bIsRelevancyLocked)
24   Записывает в Substep.bIsRelevant значение bRelevancyLockValue
27 Если (Substep.bIsRelevant)
29   Обновляет RelevantMoveDelta операцией += с Substep.MoveDelta
32 Обновляет TotalMoveDelta операцией += с Substep.MoveDelta
34 Вызывает Substeps.Add(Substep)
```

<a id="sym-271578"></a>

## FMovementRecord::ToString

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementRecord.cpp, строка 37 · function

```
FString FMovementRecord::ToString() const
```

AST · строки 37–44

```
39 Возвращает FString::Printf( TEXT("TotalMove: %s over %.3f seconds. RelevantVelocity: %s. Substeps: %s"), *TotalMoveDelta.ToCompactString(), TotalDeltaSeconds, *GetRelevantVelocity().ToCompactString(), *FString::JoinBy(Substeps, TEXT(","), [](const FMovementSubstep& Substep) { return Substep.MoveName.ToString(); }))
```

<a id="sym-271579"></a>

## FMovementRecord::ToString::__anon182c0c430102

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementRecord.cpp, строка 43 · function

```
FMovementRecord::ToString::__anon182c0c430102(const FMovementSubstep& Substep)
```

Лямбда AST · строки 43–43

```
43 Захват лямбды — []
43 Возвращает Substep.MoveName.ToString()
```

<a id="sym-271580"></a>

## UMovementRecordUtils::K2_SetDeltaSeconds

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementRecordUtils.cpp, строка 8 · function

```
void UMovementRecordUtils::K2_SetDeltaSeconds(FMovementRecord & OutMovementRecord,float DeltaSeconds)
```

Передаёт управление OutMovementRecord.SetDeltaSeconds с аргументами DeltaSeconds. Сам вызов записан как отдельная инструкция.

AST · строки 8–11

```
10 Вызывает OutMovementRecord.SetDeltaSeconds(DeltaSeconds)
```

<a id="sym-271581"></a>

## UMovementRecordUtils::K2_GetTotalMoveDelta

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementRecordUtils.cpp, строка 13 · function

```
const FVector & UMovementRecordUtils::K2_GetTotalMoveDelta(const FMovementRecord & MovementRecord)
```

Возвращает результат MovementRecord.GetTotalMoveDelta без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 13–16

```
15 Возвращает MovementRecord.GetTotalMoveDelta()
```

<a id="sym-271582"></a>

## UMovementRecordUtils::K2_GetRelevantMoveDelta

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementRecordUtils.cpp, строка 18 · function

```
const FVector & UMovementRecordUtils::K2_GetRelevantMoveDelta(const FMovementRecord & MovementRecord)
```

Возвращает результат MovementRecord.GetRelevantMoveDelta без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 18–21

```
20 Возвращает MovementRecord.GetRelevantMoveDelta()
```

<a id="sym-271583"></a>

## UMovementRecordUtils::K2_GetRelevantVelocity

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementRecordUtils.cpp, строка 23 · function

```
FVector UMovementRecordUtils::K2_GetRelevantVelocity(const FMovementRecord & MovementRecord)
```

Возвращает результат MovementRecord.GetRelevantVelocity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает MovementRecord.GetRelevantVelocity()
```

<a id="sym-271584"></a>

## UMovementUtils::IsExceedingMaxSpeed

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementUtils.cpp, строка 24 · function

```
bool UMovementUtils::IsExceedingMaxSpeed(const FVector & Velocity,float InMaxSpeed)
```

AST · строки 24–32

```
26 Записывает в InMaxSpeed значение FMath::Max(0.f, InMaxSpeed)
27 Объявляет — const float MaxSpeedSquared = FMath::Square(InMaxSpeed);
30 Объявляет — const float OverVelocityPercent = 1.01f;
31 Возвращает (Velocity.SizeSquared() > MaxSpeedSquared * OverVelocityPercent)
```

<a id="sym-271585"></a>

## UMovementUtils::ComputeVelocity

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementUtils.cpp, строка 35 · function

```
FVector UMovementUtils::ComputeVelocity(const FComputeVelocityParams & InParams)
```

AST · строки 35–117

```
37 Объявляет — FVector Acceleration = FVector::ZeroVector;
38 Объявляет — FVector Velocity = InParams.InitialVelocity;
39 Объявляет — float DesiredSpeed = 0.0f;
41 Если (InParams.MoveInputType == EMoveInputType::Velocity)
43   Объявляет — const float RequestedSpeed = FMath::Min(InParams.MaxSpeed, InParams.MoveInput.Size());
44   Объявляет — const FVector RequestedMoveDir = InParams.MoveInput.GetSafeNormal();
45   Записывает в DesiredSpeed значение RequestedSpeed
46   Объявляет — const FVector MoveVelocity = RequestedMoveDir * DesiredSpeed;
49   Если (InParams.bUseAccelerationForVelocityMove && InParams.InitialVelocity.Size() < RequestedSpeed * UE::MoverUtils::VELOCITY_INPUT_NO_ACCELERATION_DIFFERENCE)
52     Записывает в Velocity значение Velocity - (Velocity - RequestedMoveDir * RequestedSpeed) * FMath::Min(InParams.DeltaSeconds * InParams.Friction, 1.f)
55     Записывает в Acceleration значение (MoveVelocity - Velocity) / InParams.DeltaSeconds
56     Записывает в Acceleration значение Acceleration.GetClampedToMaxSize(InParams.Acceleration)
58   Иначе
62     Записывает в Velocity значение MoveVelocity
65 Иначе
65   Если (InParams.MoveInputType == EMoveInputType::DirectionalIntent)
67     Объявляет — const FVector ControlAcceleration = InParams.MoveDirectionIntent.GetClampedToMaxSize(1.f);
68     Объявляет — const float AnalogInputModifier = (ControlAcceleration.SizeSquared() > 0.f ? ControlAcceleration.Size() : 0.f);
69     Записывает в DesiredSpeed значение InParams.MaxSpeed * AnalogInputModifier
71     Если (Velocity.SizeSquared() > 0.f)
73       Если (!InParams.MoveDirectionIntent.IsNearlyZero() && AnalogInputModifier > 0.f )
75         Объявляет — const FVector VelocityAlongInput = Velocity.ProjectOnTo(InParams.MoveDirectionIntent);
76         Объявляет — const bool bExceedingMaxSpeedAlongInput = IsExceedingMaxSpeed(VelocityAlongInput, DesiredSpeed);
78         Если (!bExceedingMaxSpeedAlongInput)
82           Объявляет — const float TimeScale = FMath::Clamp(InParams.DeltaSeconds * InParams.TurningBoost, 0.f, 1.f);
83           Записывает в Velocity значение Velocity + (ControlAcceleration * Velocity.Size() - Velocity) * FMath::Min(TimeScale * InParams.Friction, 1.f)
87       Объявляет — const bool bExceedingMaxSpeed = IsExceedingMaxSpeed(Velocity, DesiredSpeed);
88       Если (bExceedingMaxSpeed)
91         Объявляет — const FVector OldVelocity = Velocity;
92         Объявляет — const float VelSize = FMath::Max(Velocity.Size() - FMath::Abs(InParams.Friction * Velocity.Size() + InParams.Deceleration) * InParams.DeltaSeconds, 0.f);
93         Записывает в Velocity значение Velocity.GetSafeNormal() * VelSize
96         Если (bExceedingMaxSpeed && Velocity.SizeSquared() < FMath::Square(DesiredSpeed))
98           Записывает в Velocity значение OldVelocity.GetSafeNormal() * DesiredSpeed
103     Записывает в Acceleration значение ControlAcceleration * FMath::Abs(InParams.Acceleration)
105   Иначе
107     Вызывает UE_CLOGF((InParams.MoveInputType == EMoveInputType::Invalid), LogMover, Warning, "Mover Compute Velocity has received an invalid input type and no velocity will be generated!")
108     Возвращает FVector::ZeroVector
112 Объявляет — const float NewMaxSpeed = (IsExceedingMaxSpeed(Velocity, DesiredSpeed)) ? Velocity.Size() : DesiredSpeed;
113 Обновляет Velocity операцией += с Acceleration * InParams.DeltaSeconds
114 Записывает в Velocity значение Velocity.GetClampedToMaxSize(NewMaxSpeed)
116 Возвращает Velocity
```

<a id="sym-271586"></a>

## UMovementUtils::ComputeCombinedVelocity

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementUtils.cpp, строка 119 · function

```
FVector UMovementUtils::ComputeCombinedVelocity(const FComputeCombinedVelocityParams & InParams)
```

AST · строки 119–169

```
121 Объявляет — const FVector ControlAcceleration = InParams.MoveDirectionIntent.GetClampedToMaxSize(1.f);
122 Объявляет — FVector Velocity = InParams.InitialVelocity;
124 Объявляет — const float AnalogInputModifier = (ControlAcceleration.SizeSquared() > 0.f ? ControlAcceleration.Size() : 0.f);
126 Объявляет — const float MaxInputSpeed = InParams.MaxSpeed * AnalogInputModifier;
127 Объявляет — const float MaxSpeed = FMath::Max(InParams.OverallMaxSpeed, MaxInputSpeed);
129 Объявляет — const bool bExceedingMaxSpeed = IsExceedingMaxSpeed(Velocity, MaxSpeed);
131 Если ((AnalogInputModifier > KINDA_SMALL_NUMBER || InParams.ExternalAcceleration.Size() > KINDA_SMALL_NUMBER) && !bExceedingMaxSpeed)
134   Если (Velocity.SizeSquared() > 0.f)
137     Объявляет — const float TimeScale = FMath::Clamp(InParams.DeltaSeconds * InParams.TurningBoost, 0.f, 1.f);
138     Записывает в Velocity значение Velocity + (ControlAcceleration * Velocity.Size() - Velocity) * FMath::Min(TimeScale * InParams.Friction, 1.f)
141 Иначе
144   Если (Velocity.SizeSquared() > 0.f)
146     Объявляет — const FVector OldVelocity = Velocity;
147     Объявляет — const float VelSize = FMath::Max(Velocity.Size() - FMath::Abs(InParams.Friction * Velocity.Size() + InParams.Deceleration) * InParams.DeltaSeconds, 0.f);
148     Записывает в Velocity значение Velocity.GetSafeNormal() * VelSize
151     Если (bExceedingMaxSpeed && Velocity.SizeSquared() < FMath::Square(MaxSpeed))
153       Записывает в Velocity значение OldVelocity.GetSafeNormal() * MaxSpeed
159 Объявляет — const float NewMaxInputSpeed = (IsExceedingMaxSpeed(Velocity, MaxInputSpeed)) ? Velocity.Size() : MaxInputSpeed;
160 Обновляет Velocity операцией += с ControlAcceleration * FMath::Abs(InParams.Acceleration) * InParams.DeltaSeconds
161 Записывает в Velocity значение Velocity.GetClampedToMaxSize(NewMaxInputSpeed)
164 Объявляет — const float NewMaxMoveSpeed = (IsExceedingMaxSpeed(Velocity, InParams.OverallMaxSpeed)) ? Velocity.Size() : InParams.OverallMaxSpeed;
165 Обновляет Velocity операцией += с InParams.ExternalAcceleration * InParams.DeltaSeconds
166 Записывает в Velocity значение Velocity.GetClampedToMaxSize(NewMaxMoveSpeed)
168 Возвращает Velocity
```

<a id="sym-271587"></a>

## UMovementUtils::DeduceUpDirectionFromGravity

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementUtils.cpp, строка 171 · function

```
FVector UMovementUtils::DeduceUpDirectionFromGravity(const FVector & GravityAcceleration)
```

AST · строки 171–181

```
173 Объявляет — const FVector DeducedUpDir = -GravityAcceleration.GetSafeNormal();
175 Если (DeducedUpDir.IsZero())
177   Возвращает MoverComponentConstants::DefaultUpDir
180 Возвращает DeducedUpDir
```

<a id="sym-271588"></a>

## UMovementUtils::CanEscapeGravity

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementUtils.cpp, строка 183 · function

```
bool UMovementUtils::CanEscapeGravity(const FVector & PriorVelocity,const FVector & NewVelocity,const FVector & GravityAccel,float DeltaSeconds)
```

AST · строки 183–200

```
185 Если (DeltaSeconds > UE_SMALL_NUMBER)
187   Объявляет — const FVector VelocityDelta = NewVelocity - PriorVelocity;
188   Объявляет — const FVector Acceleration = VelocityDelta / DeltaSeconds;
189   Объявляет — const FVector AccelOntoGravity = Acceleration.ProjectOnTo(GravityAccel);
192   Если (AccelOntoGravity.Dot(GravityAccel) < 0.0 && AccelOntoGravity.SizeSquared() > GravityAccel.SizeSquared())
195     Возвращает true
199 Возвращает false
```

<a id="sym-271589"></a>

## UMovementUtils::ConstrainToPlane

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementUtils.cpp, строка 202 · function

```
FVector UMovementUtils::ConstrainToPlane(const FVector & Vector,const FPlane & MovementPlane,bool bMaintainMagnitude)
```

AST · строки 202–212

```
204 Объявляет — FVector ConstrainedResult = FVector::PointPlaneProject(Vector, MovementPlane);
206 Если (bMaintainMagnitude)
208   Записывает в ConstrainedResult значение ConstrainedResult.GetSafeNormal() * Vector.Size()
211 Возвращает ConstrainedResult
```

<a id="sym-271590"></a>

## UMovementUtils::ApplyGravityToOrientationIntent

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementUtils.cpp, строка 214 · function

```
FRotator UMovementUtils::ApplyGravityToOrientationIntent(const FRotator & IntendedOrientation,const FQuat & WorldToGravity,bool bStayVertical)
```

AST · строки 214–228

```
216 Если (!bStayVertical)
218   Возвращает IntendedOrientation
221 Объявляет — FRotator GravityRelativeDesiredRotation = (WorldToGravity.Inverse() * IntendedOrientation.Quaternion()).Rotator();
223 Записывает в GravityRelativeDesiredRotation.Pitch значение 0.f
224 Записывает в GravityRelativeDesiredRotation.Yaw значение FRotator::NormalizeAxis(GravityRelativeDesiredRotation.Yaw)
225 Записывает в GravityRelativeDesiredRotation.Roll значение 0.f
227 Возвращает (WorldToGravity * GravityRelativeDesiredRotation.Quaternion()).Rotator()
```

<a id="sym-271591"></a>

## UMovementUtils::ComputeSlideDelta

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementUtils.cpp, строка 230 · function

```
FVector UMovementUtils::ComputeSlideDelta(const FMovingComponentSet & MovingComps,const FVector & Delta,const float PctOfDeltaToMove,const FVector & Normal,const FHitResult & Hit)
```

AST · строки 230–240

```
232 Объявляет — FVector ConstrainedNormal = Normal;
234 Если (MovingComps.MoverComponent.IsValid())
236   Записывает в ConstrainedNormal значение UPlanarConstraintUtils::ConstrainNormalToPlane(MovingComps.MoverComponent->GetPlanarConstraint(), Normal)
239 Возвращает FVector::VectorPlaneProject(Delta, ConstrainedNormal) * PctOfDeltaToMove
```

<a id="sym-271592"></a>

## UMovementUtils::ComputeTwoWallAdjustedDelta

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementUtils.cpp, строка 242 · function

```
FVector UMovementUtils::ComputeTwoWallAdjustedDelta(const FMovingComponentSet & MovingComps,const FVector & MoveDelta,const FHitResult & Hit,const FVector & OldHitNormal)
```

AST · строки 242–275

```
244 Объявляет — FVector Delta = MoveDelta;
245 Объявляет — const FVector HitNormal = Hit.Normal;
247 Если ((OldHitNormal | HitNormal) <= 0.f)
249   Объявляет — const FVector DesiredDir = Delta;
250   Объявляет — FVector NewDir = (HitNormal ^ OldHitNormal);
251   Записывает в NewDir значение NewDir.GetSafeNormal()
252   Записывает в Delta значение (Delta | NewDir) * (1.f - Hit.Time) * NewDir
253   Если ((DesiredDir | Delta) < 0.f)
255     Записывает в Delta значение -1.f * Delta
258 Иначе
260   Объявляет — const FVector DesiredDir = Delta;
261   Записывает в Delta значение UMovementUtils::ComputeSlideDelta(MovingComps, Delta, 1.f - Hit.Time, HitNormal, Hit)
262   Если ((Delta | DesiredDir) <= 0.f)
264     Записывает в Delta значение FVector::ZeroVector
266   Иначе
266     Если (FMath::Abs((HitNormal | OldHitNormal) - 1.f) < KINDA_SMALL_NUMBER)
270       Обновляет Delta операцией += с HitNormal * 0.01f
274 Возвращает Delta
```

<a id="sym-271593"></a>

## UMovementUtils::TryMoveToSlideAlongSurface

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementUtils.cpp, строка 277 · function

```
float UMovementUtils::TryMoveToSlideAlongSurface(const FMovingComponentSet & MovingComps,const FVector & Delta,float PctOfDeltaToMove,const FQuat Rotation,const FVector & Normal,FHitResult & Hit,bool bHandleImpact,FMovementRecord & MoveRecord)
```

AST · строки 277–327

```
279 Если (!Hit.bBlockingHit)
281   Возвращает 0.f
284 Объявляет — float PctOfTimeUsed = 0.f;
285 Объявляет — const FVector OldHitNormal = Normal;
287 Объявляет — FVector SlideDelta = UMovementUtils::ComputeSlideDelta(MovingComps, Delta, PctOfDeltaToMove, Normal, Hit);
289 Если ((SlideDelta | Delta) > 0.f)
291   Вызывает TrySafeMoveUpdatedComponent(MovingComps, SlideDelta, Rotation, true, Hit, ETeleportType::None, MoveRecord)
293   Записывает в PctOfTimeUsed значение Hit.Time
295   Если (Hit.IsValidBlockingHit())
298     Если (MovingComps.MoverComponent.IsValid() && bHandleImpact)
300       Объявляет — FMoverOnImpactParams ImpactParams(NAME_None, Hit, SlideDelta);
301       Вызывает MovingComps.MoverComponent->HandleImpact(ImpactParams)
305     Записывает в SlideDelta значение UMovementUtils::ComputeTwoWallAdjustedDelta(MovingComps, SlideDelta, Hit, OldHitNormal)
308     Если (!SlideDelta.IsNearlyZero(UE::MoverUtils::SMALL_MOVE_DISTANCE) && (SlideDelta | Delta) > 0.f)
311       Вызывает TrySafeMoveUpdatedComponent(MovingComps, SlideDelta, Rotation, true, Hit, ETeleportType::None, MoveRecord)
312       Обновляет PctOfTimeUsed операцией += с (Hit.Time * (1.f - PctOfTimeUsed))
315       Если (MovingComps.MoverComponent.IsValid() && bHandleImpact && Hit.bBlockingHit)
317         Объявляет — FMoverOnImpactParams ImpactParams(NAME_None, Hit, SlideDelta);
318         Вызывает MovingComps.MoverComponent->HandleImpact(ImpactParams)
323   Возвращает FMath::Clamp(PctOfTimeUsed, 0.f, 1.f)
326 Возвращает 0.f
```

<a id="sym-271594"></a>

## UMovementUtils::TryMoveToSlideAlongSurfaceNoMovementRecord

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementUtils.cpp, строка 329 · function

```
float UMovementUtils::TryMoveToSlideAlongSurfaceNoMovementRecord(const FMovingComponentSet & MovingComps,const FVector & Delta,float PctOfDeltaToMove,const FQuat Rotation,const FVector & Normal,FHitResult & Hit,bool bHandleImpact)
```

AST · строки 329–333

```
331 Объявляет — FMovementRecord TempMoveRecord;
332 Возвращает TryMoveToSlideAlongSurface(MovingComps, Delta, PctOfDeltaToMove, Rotation, Normal, Hit, bHandleImpact, TempMoveRecord)
```

<a id="sym-271595"></a>

## UMovementUtils::TrySafeMoveAndSlideUpdatedComponent

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementUtils.cpp, строка 335 · function

```
float UMovementUtils::TrySafeMoveAndSlideUpdatedComponent(const FMovingComponentSet & MovingComps,const FVector & Delta,const FQuat & NewRotation,bool bSweep,FHitResult & OutHit,ETeleportType Teleport,FMovementRecord & MoveRecord,bool bSlideAlongSurface)
```

AST · строки 335–359

```
337 Вызывает TrySafeMoveUpdatedComponent(MovingComps, Delta, NewRotation, bSweep, OutHit, Teleport, MoveRecord)
339 Объявляет — float PercentMovementApplied = OutHit.Time;
341 Если (OutHit.IsValidBlockingHit())
343   Если (bSlideAlongSurface)
345     Объявляет — UMoverComponent* MoverComponent = MovingComps.MoverComponent.Get();
346     Объявляет — FMoverOnImpactParams ImpactParams(DefaultModeNames::Flying, OutHit, Delta);
347     Вызывает MoverComponent->HandleImpact(ImpactParams)
349     Вызывает TryMoveToSlideAlongSurface(FMovingComponentSet(MoverComponent), Delta, 1.f - OutHit.Time, NewRotation, OutHit.Normal, OutHit, true, MoveRecord)
350     Записывает в PercentMovementApplied значение OutHit.Time
353 Иначе
355   Записывает в PercentMovementApplied значение 1.0f
358 Возвращает PercentMovementApplied
```

<a id="sym-271596"></a>

## UMovementUtils::TrySafeMoveAndSlideUpdatedComponentNoMovementRecord

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementUtils.cpp, строка 361 · function

```
float UMovementUtils::TrySafeMoveAndSlideUpdatedComponentNoMovementRecord(const FMovingComponentSet & MovingComps,const FVector & Delta,const FQuat & NewRotation,bool bSweep,FHitResult & OutHit,ETeleportType Teleport,bool bSlideAlongSurface)
```

AST · строки 361–365

```
363 Объявляет — FMovementRecord TempRecord;
364 Возвращает TrySafeMoveAndSlideUpdatedComponent(MovingComps, Delta, NewRotation, bSweep, OutHit, Teleport, TempRecord)
```

<a id="sym-271597"></a>

## UMovementUtils::TrySafeMoveUpdatedComponent

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementUtils.cpp, строка 370 · function

```
bool UMovementUtils::TrySafeMoveUpdatedComponent(const FMovingComponentSet & MovingComps,const FVector & Delta,const FQuat & NewRotation,bool bSweep,FHitResult & OutHit,ETeleportType Teleport,FMovementRecord & MoveRecord)
```

AST · строки 370–423

```
372 Объявляет — USceneComponent* UpdatedComponent = MovingComps.UpdatedComponent.Get();
374 Если (!UpdatedComponent)
376   Вызывает OutHit.Reset(1.f)
377   Возвращает false
380 Объявляет — bool bMoveResult = false;
381 Объявляет — EMoveComponentFlags MoveComponentFlags = MOVECOMP_NoFlags;
383 Объявляет — FVector PreviousCompPos = UpdatedComponent->GetComponentLocation();
388 Объявляет — const EMoveComponentFlags IncludeBlockingOverlapsWithoutEvents = (MOVECOMP_NeverIgnoreBlockingOverlaps | MOVECOMP_DisableBlockingOverlapDispatch);
390 Записывает в MoveComponentFlags значение (MoveComponentFlags | IncludeBlockingOverlapsWithoutEvents)
391 Записывает в bMoveResult значение TryMoveUpdatedComponent_Internal(MovingComps, Delta, NewRotation, bSweep, MoveComponentFlags, &OutHit, Teleport)
393 Если (UpdatedComponent)
395   Вызывает UE_LOGF(LogMover, VeryVerbose, "TrySafeMove: %ls (role %i) Delta=%ls DidMove=%i", *GetNameSafe(UpdatedComponent->GetOwner()), UpdatedComponent->GetOwnerRole(), *Delta.ToCompactString(), bMoveResult)
401 Если (OutHit.bStartPenetrating && UpdatedComponent)
403   Объявляет — const FVector RequestedAdjustment = ComputePenetrationAdjustment(OutHit);
404   Если (TryMoveToResolvePenetration(MovingComps, MoveComponentFlags, RequestedAdjustment, OutHit, NewRotation, MoveRecord))
406     Записывает в PreviousCompPos значение UpdatedComponent->GetComponentLocation()
409     Записывает в bMoveResult значение TryMoveUpdatedComponent_Internal(MovingComps, Delta, NewRotation, bSweep, MoveComponentFlags, &OutHit, Teleport)
411     Вызывает UE_LOGF(LogMover, VeryVerbose, "TrySafeMove retry: %ls (role %i) Delta=%ls DidMove=%i", *GetNameSafe(UpdatedComponent->GetOwner()), UpdatedComponent->GetOwnerRole(), *Delta.ToCompactString(), bMoveResult)
416 Если (bMoveResult && UpdatedComponent)
418   Вызывает MoveRecord.Append( FMovementSubstep(SafeMoveSubstepName, UpdatedComponent->GetComponentLocation()-PreviousCompPos, true) )
422 Возвращает bMoveResult
```

<a id="sym-271598"></a>

## UMovementUtils::TrySafeMoveUpdatedComponentNoMovementRecord

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementUtils.cpp, строка 425 · function

```
bool UMovementUtils::TrySafeMoveUpdatedComponentNoMovementRecord(const FMovingComponentSet & MovingComps,const FVector & Delta,const FQuat & NewRotation,bool bSweep,FHitResult & OutHit,ETeleportType Teleport)
```

AST · строки 425–429

```
427 Объявляет — FMovementRecord TempMovementRecord;
428 Возвращает TrySafeMoveUpdatedComponent(MovingComps, Delta, NewRotation, bSweep, OutHit, Teleport, TempMovementRecord)
```

<a id="sym-271599"></a>

## UMovementUtils::ComputePenetrationAdjustment

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementUtils.cpp, строка 431 · function

```
FVector UMovementUtils::ComputePenetrationAdjustment(const FHitResult & Hit)
```

AST · строки 431–445

```
433 Если (!Hit.bStartPenetrating)
435   Возвращает FVector::ZeroVector
438 Объявляет — FVector Result;
439 Объявляет — const float PullBackDistance = 0.125f;
440 Объявляет — const float PenetrationDepth = (Hit.PenetrationDepth > 0.f ? Hit.PenetrationDepth : 0.125f);
442 Записывает в Result значение Hit.Normal * (PenetrationDepth + PullBackDistance)
444 Возвращает Result
```

<a id="sym-271600"></a>

## UMovementUtils::TryMoveToResolvePenetration

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementUtils.cpp, строка 450 · function

```
bool UMovementUtils::TryMoveToResolvePenetration(const FMovingComponentSet & MovingComps,EMoveComponentFlags MoveComponentFlags,const FVector & ProposedAdjustment,const FHitResult & Hit,const FQuat & NewRotationQuat,FMovementRecord & MoveRecord)
```

AST · строки 450–537

```
452 Объявляет — USceneComponent* UpdatedComponent = MovingComps.UpdatedComponent.Get();
453 Объявляет — UPrimitiveComponent* UpdatedPrimitive = Cast<UPrimitiveComponent>(UpdatedComponent);
454 Объявляет — UMoverComponent* MoverComp = MovingComps.MoverComponent.Get();
457 Объявляет — const FVector Adjustment = UPlanarConstraintUtils::ConstrainDirectionToPlane(MovingComps.MoverComponent->GetPlanarConstraint(), ProposedAdjustment);
458 Если (!Adjustment.IsZero() && UpdatedPrimitive)
460   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_BaseMovementComponent_ResolvePenetration)
462   Объявляет — AActor* ActorOwner = MoverComp->GetOwner();
463   Если (!ActorOwner)
465     Возвращает false
468   Объявляет — const FVector OriginalCompPos = UpdatedComponent->GetComponentLocation();
472   Объявляет — const float OverlapInflation = 0.1f;
473   Объявляет — bool bEncroached = OverlapTest(UpdatedComponent, UpdatedPrimitive, Hit.TraceStart + Adjustment, NewRotationQuat, UpdatedPrimitive->GetCollisionObjectType(), UpdatedPrimitive->GetCollisionShape(OverlapInflation), ActorOwner);
474   Если (!bEncroached)
477     Объявляет — const bool bDidMove = TryMoveUpdatedComponent_Internal(UpdatedComponent, Adjustment, NewRotationQuat, false, MoveComponentFlags, nullptr, ETeleportType::TeleportPhysics);
479     Вызывает UE_LOGF(LogMover, VeryVerbose, "TryMoveToResolvePenetration unencroached: %ls (role %i) Adjustment=%ls DidMove=%i", *GetNameSafe(UpdatedComponent->GetOwner()), UpdatedComponent->GetOwnerRole(), *Adjustment.ToCompactString(), bDidMove)
482     Вызывает MoveRecord.Append( FMovementSubstep(PenetrationResolutionSubstepName, UpdatedComponent->GetComponentLocation()-OriginalCompPos, false) )
483     Возвращает true
485   Иначе
488     Объявляет — TGuardValue<EMoveComponentFlags> ScopedFlagRestore(MoveComponentFlags, EMoveComponentFlags(MoveComponentFlags & (~MOVECOMP_NeverIgnoreBlockingOverlaps)));
491     Объявляет — FHitResult SweepOutHit(1.f);
492     Объявляет — bool bMoved = TryMoveUpdatedComponent_Internal(MovingComps, Adjustment, NewRotationQuat, true, MoveComponentFlags, &SweepOutHit, ETeleportType::TeleportPhysics);
494     Вызывает UE_LOGF(LogMover, VeryVerbose, "TryMoveToResolvePenetration: %ls (role %i) Adjustment=%ls DidMove=%i", *GetNameSafe(UpdatedComponent->GetOwner()), UpdatedComponent->GetOwnerRole(), *Adjustment.ToCompactString(), bMoved)
498     Если (!bMoved && SweepOutHit.bStartPenetrating)
501       Объявляет — const FVector SecondMTD = ComputePenetrationAdjustment(SweepOutHit);
502       Объявляет — const FVector CombinedMTD = Adjustment + SecondMTD;
503       Если (SecondMTD != Adjustment && !CombinedMTD.IsZero())
505         Записывает в bMoved значение TryMoveUpdatedComponent_Internal(MovingComps, CombinedMTD, NewRotationQuat, true, MoveComponentFlags, nullptr, ETeleportType::TeleportPhysics)
507         Вызывает UE_LOGF(LogMover, VeryVerbose, "TryMoveToResolvePenetration combined: %ls (role %i) CombinedAdjustment=%ls DidMove=%i", *GetNameSafe(UpdatedComponent->GetOwner()), UpdatedComponent->GetOwnerRole(), *CombinedMTD.ToCompactString(), bMoved)
513     Если (!bMoved)
516       Объявляет — const FVector MoveDelta = UPlanarConstraintUtils::ConstrainDirectionToPlane(MoverComp->GetPlanarConstraint(), (Hit.TraceEnd - Hit.TraceStart));
517       Если (!MoveDelta.IsZero())
519         Объявляет — const FVector AdjustAndMoveDelta = Adjustment + MoveDelta;
520         Записывает в bMoved значение TryMoveUpdatedComponent_Internal(MovingComps, AdjustAndMoveDelta, NewRotationQuat, true, MoveComponentFlags, nullptr, ETeleportType::TeleportPhysics)
522         Вызывает UE_LOGF(LogMover, VeryVerbose, "TryMoveToResolvePenetration multiple: %ls (role %i) AdjustAndMoveDelta=%ls DidMove=%i", *GetNameSafe(UpdatedComponent->GetOwner()), UpdatedComponent->GetOwnerRole(), *AdjustAndMoveDelta.ToCompactString(), bMoved)
527     Если (bMoved)
529       Вызывает MoveRecord.Append( FMovementSubstep(PenetrationResolutionSubstepName, UpdatedComponent->GetComponentLocation()-OriginalCompPos, false) )
532     Возвращает bMoved
536 Возвращает false
```

<a id="sym-271601"></a>

## UMovementUtils::InitCollisionParams

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementUtils.cpp, строка 540 · function

```
void UMovementUtils::InitCollisionParams(const UPrimitiveComponent * UpdatedPrimitive,FCollisionQueryParams & OutParams,FCollisionResponseParams & OutResponseParam)
```

AST · строки 540–546

```
542 Если (UpdatedPrimitive)
544   Вызывает UpdatedPrimitive->InitSweepCollisionParams(OutParams, OutResponseParam)
```

<a id="sym-271602"></a>

## UMovementUtils::OverlapTest

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementUtils.cpp, строка 549 · function

```
bool UMovementUtils::OverlapTest(const USceneComponent * UpdatedComponent,const UPrimitiveComponent * UpdatedPrimitive,const FVector & Location,const FQuat & RotationQuat,const ECollisionChannel CollisionChannel,const FCollisionShape & CollisionShape,const AActor * IgnoreActor)
```

AST · строки 549–555

```
551 Объявляет — FCollisionQueryParams QueryParams(SCENE_QUERY_STAT(MovementOverlapTest), false, IgnoreActor);
552 Объявляет — FCollisionResponseParams ResponseParam;
553 Вызывает InitCollisionParams(UpdatedPrimitive, QueryParams, ResponseParam)
554 Возвращает UpdatedComponent->GetWorld()->OverlapBlockingTestByChannel(Location, RotationQuat, CollisionChannel, CollisionShape, QueryParams, ResponseParam)
```

<a id="sym-271603"></a>

## UMovementUtils::ComputeVelocityFromPositions

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementUtils.cpp, строка 557 · function

```
FVector UMovementUtils::ComputeVelocityFromPositions(const FVector & FromPos,const FVector & ToPos,float DeltaSeconds)
```

AST · строки 557–565

```
559 Если (DeltaSeconds > 0.f)
561   Возвращает (ToPos - FromPos) / DeltaSeconds
564 Возвращает FVector::ZeroVector
```

<a id="sym-271604"></a>

## UMovementUtils::ComputeAngularVelocity

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementUtils.cpp, строка 567 · function

```
FRotator UMovementUtils::ComputeAngularVelocity(const FRotator & FromOrientation,const FRotator & ToOrientation,const FQuat & WorldToGravity,float DeltaSeconds,float TurningRateLimit)
```

AST · строки 567–606

```
569 Объявляет — FRotator AngularVelocityDpS(FRotator::ZeroRotator);
571 Объявляет — const float AngleTolerance = 1e-3f;
572 Если (!FromOrientation.Equals(ToOrientation, AngleTolerance))
574   Объявляет — FRotator GravityRelativeCurrentRotation = (WorldToGravity.Inverse() * FromOrientation.Quaternion()).Rotator();
575   Объявляет — FRotator GravityRelativeDesiredRotation = (WorldToGravity.Inverse() * ToOrientation.Quaternion()).Rotator();
577   Объявляет — const FRotator RotationDelta = GravityRelativeDesiredRotation - GravityRelativeCurrentRotation;
578   Объявляет — const float YawTurnRateLimit = FMath::Clamp(RotationDelta.Yaw, -TurningRateLimit, TurningRateLimit);
579   Объявляет — const float PitchTurnRateLimit = FMath::Clamp(RotationDelta.Pitch, -TurningRateLimit, TurningRateLimit);
580   Объявляет — const float RollTurnRateLimit = FMath::Clamp(RotationDelta.Roll, -TurningRateLimit, TurningRateLimit);
583   Если (!FMath::IsNearlyEqual(GravityRelativeCurrentRotation.Pitch, GravityRelativeDesiredRotation.Pitch, AngleTolerance))
585     Записывает в GravityRelativeDesiredRotation.Pitch значение FMath::FixedTurn(GravityRelativeCurrentRotation.Pitch, GravityRelativeDesiredRotation.Pitch, TurningRateLimit * DeltaSeconds)
589   Если (!FMath::IsNearlyEqual(GravityRelativeCurrentRotation.Yaw, GravityRelativeDesiredRotation.Yaw, AngleTolerance))
591     Записывает в GravityRelativeDesiredRotation.Yaw значение FMath::FixedTurn(GravityRelativeCurrentRotation.Yaw, GravityRelativeDesiredRotation.Yaw, TurningRateLimit * DeltaSeconds)
595   Если (!FMath::IsNearlyEqual(GravityRelativeCurrentRotation.Roll, GravityRelativeDesiredRotation.Roll, AngleTolerance))
597     Записывает в GravityRelativeDesiredRotation.Roll значение FMath::FixedTurn(GravityRelativeCurrentRotation.Roll, GravityRelativeDesiredRotation.Roll, TurningRateLimit * DeltaSeconds)
600   Объявляет — const FRotator DesiredRotation = (WorldToGravity * GravityRelativeDesiredRotation.Quaternion()).Rotator();
601   Объявляет — const FRotator AngularVelocity = DesiredRotation - FromOrientation;
602   Записывает в AngularVelocityDpS значение AngularVelocity * (1.f / DeltaSeconds)
605 Возвращает AngularVelocityDpS
```

<a id="sym-271605"></a>

## UMovementUtils::ComputeAngularVelocityDegrees

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementUtils.cpp, строка 608 · function

```
FVector UMovementUtils::ComputeAngularVelocityDegrees(const FRotator & From,const FRotator & To,float DeltaSeconds,float TurningRateLimit)
```

AST · строки 608–625

```
610 Если (DeltaSeconds <= UE_SMALL_NUMBER)
612   Возвращает FVector::ZeroVector
615 Объявляет — FQuat Diff = From.Quaternion().Inverse() * To.Quaternion();
616 Вызывает Diff.EnforceShortestArcWith(FQuat::Identity)
617 Объявляет — FVector AngularVelocity = FMath::RadiansToDegrees(Diff.ToRotationVector() / DeltaSeconds);
619 Если (TurningRateLimit >= 0.0f)
621   Записывает в AngularVelocity значение AngularVelocity.GetClampedToMaxSize(TurningRateLimit)
624 Возвращает AngularVelocity
```

<a id="sym-271606"></a>

## UMovementUtils::ComputeDirectionIntent

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementUtils.cpp, строка 627 · function

```
FVector UMovementUtils::ComputeDirectionIntent(const FVector & MoveInput,EMoveInputType MoveInputType,float MaxSpeed)
```

AST · строки 627–646

```
629 Объявляет — FVector ResultDirIntent(FVector::ZeroVector);
631 Выбор ветви — switch (MoveInputType)
633   Ветка default
633     Выходит из ближайшего цикла или switch — break;
635   Ветка EMoveInputType::DirectionalIntent
636     Записывает в ResultDirIntent значение MoveInput
637     Выходит из ближайшего цикла или switch — break;
639   Ветка EMoveInputType::Velocity
640     Объявляет — const float IntentScalar = FMath::Clamp(MoveInput.Size() / MaxSpeed, 0.0f, 1.0f);
641     Записывает в ResultDirIntent значение MoveInput.GetSafeNormal() * IntentScalar
642     Выходит из ближайшего цикла или switch — break;
645 Возвращает ResultDirIntent
```

<a id="sym-271607"></a>

## UMovementUtils::IsAngularVelocityZero

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementUtils.cpp, строка 648 · function

```
bool UMovementUtils::IsAngularVelocityZero(const FRotator & AngularVelocity)
```

AST · строки 648–651

```
650 Возвращает (AngularVelocity.Yaw == 0.0 && AngularVelocity.Pitch == 0.0 && AngularVelocity.Roll == 0.0)
```

<a id="sym-271608"></a>

## UMovementUtils::ApplyAngularVelocity

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementUtils.cpp, строка 654 · function

```
FRotator UMovementUtils::ApplyAngularVelocity(const FRotator & StartingOrient,const FRotator & AngularVelocity,float DeltaSeconds)
```

AST с фрагментами · строки 654–666

```
656 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!UMovementUtils::IsAngularVelocityZero(AngularVelocity))
659 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS const FQuat ProposedMoveQuat(AngularVelocity * DeltaSeconds);
661 Объявляет — const FQuat TargetOrientQuat = FQuat(StartingOrient) * ProposedMoveQuat;
662 Возвращает TargetOrientQuat.Rotator()
665 Возвращает StartingOrient
```

<a id="sym-271609"></a>

## UMovementUtils::ApplyAngularVelocityToRotator

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementUtils.cpp, строка 668 · function

```
FRotator UMovementUtils::ApplyAngularVelocityToRotator(const FRotator & StartingOrient,const FVector & AngularVelocityDegrees,float DeltaSeconds)
```

AST · строки 668–671

```
670 Возвращает ApplyAngularVelocityToQuat(StartingOrient.Quaternion(), AngularVelocityDegrees, DeltaSeconds).Rotator()
```

<a id="sym-271610"></a>

## UMovementUtils::ApplyAngularVelocityToQuat

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementUtils.cpp, строка 673 · function

```
FQuat UMovementUtils::ApplyAngularVelocityToQuat(const FQuat & StartingOrient,const FVector & AngularVelocityDegrees,float DeltaSeconds)
```

AST · строки 673–682

```
675 Если (!AngularVelocityDegrees.IsZero())
677   Объявляет — const FQuat TargetOrientQuat = StartingOrient * FQuat::MakeFromRotationVector(FMath::DegreesToRadians(AngularVelocityDegrees) * DeltaSeconds);
678   Возвращает TargetOrientQuat
681 Возвращает StartingOrient
```

<a id="sym-271611"></a>

## UMovementUtils::FindTeleportSpot

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementUtils.cpp, строка 684 · function

```
bool UMovementUtils::FindTeleportSpot(const UMoverComponent * MoverComp,FVector & TestLocation,FRotator TestRotation)
```

AST с фрагментами · строки 684–792

```
686 Если (!MoverComp || !MoverComp->GetUpdatedComponent())
688   Возвращает true
690 Объявляет — FVector ProposedTeleportAdjustment(0.f);
692 Объявляет — const FVector OriginalTestLocation = TestLocation;
695 Если (!TestEncroachmentAndAdjust(MoverComp, TestLocation, TestRotation, OUT ProposedTeleportAdjustment))
697   Возвращает true
700 Если (ProposedTeleportAdjustment.IsNearlyZero())
704   Записывает в TestLocation значение OriginalTestLocation
705   Возвращает false
711 Объявляет — const FVector::FReal ZeroThreshold = UE_KINDA_SMALL_NUMBER;
712 Объявляет — const bool bZeroZ = FMath::IsNearlyZero(ProposedTeleportAdjustment.Z, ZeroThreshold);
713 Если (!bZeroZ)
715   Обновляет TestLocation.Z операцией += с ProposedTeleportAdjustment.Z
716   Если (!TestEncroachment(MoverComp, TestLocation, TestRotation))
718     Возвращает true
721   Записывает в TestLocation значение OriginalTestLocation
725 Объявляет — const bool bZeroX = FMath::IsNearlyZero(ProposedTeleportAdjustment.X, ZeroThreshold);
726 Объявляет — const bool bZeroY = FMath::IsNearlyZero(ProposedTeleportAdjustment.Y, ZeroThreshold);
727 Если (!bZeroX || !bZeroY)
729   Объявляет — const float X = bZeroX ? 0.f : ProposedTeleportAdjustment.X;
730   Объявляет — const float Y = bZeroY ? 0.f : ProposedTeleportAdjustment.Y;
731   Объявляет — FVector Adjustments[8];
732   Записывает в Adjustments[0] значение FVector(X, Y, 0)
736   Объявляет — const int32 Iterations = (MoverComp->HasBegunPlay() ? 1 : 8);
738   Если (Iterations > 1)
740     Если (!bZeroX && !bZeroY)
742       Записывает в Adjustments[1] значение FVector(-X, Y, 0)
743       Записывает в Adjustments[2] значение FVector(X, -Y, 0)
744       Записывает в Adjustments[3] значение FVector(-X, -Y, 0)
745       Записывает в Adjustments[4] значение FVector(Y, X, 0)
746       Записывает в Adjustments[5] значение FVector(-Y, X, 0)
747       Записывает в Adjustments[6] значение FVector(Y, -X, 0)
748       Записывает в Adjustments[7] значение FVector(-Y, -X, 0)
750     Иначе
753       Записывает в Adjustments[1] значение FVector(-X, -Y, 0)
754       Записывает в Adjustments[2] значение FVector(Y, X, 0)
755       Записывает в Adjustments[3] значение FVector(-Y, -X, 0)
757       Объявляет — const float D = bZeroY ? X : Y;
758       Записывает в Adjustments[4] значение FVector(D, D, 0)
759       Записывает в Adjustments[5] значение FVector(D, -D, 0)
760       Записывает в Adjustments[6] значение FVector(-D, D, 0)
761       Записывает в Adjustments[7] значение FVector(-D, -D, 0)
765   Цикл — for (int i = 0; i < Iterations; ++i)
767     Записывает в TestLocation значение OriginalTestLocation + Adjustments[i]
768     Если (!TestEncroachment(MoverComp, TestLocation, TestRotation))
770       Возвращает true
775   Если (!bZeroZ)
777     Цикл — for (int i = 0; i < Iterations; ++i)
779       Записывает в TestLocation значение OriginalTestLocation + Adjustments[i]
780       Обновляет TestLocation.Z операцией += с ProposedTeleportAdjustment.Z
781       Если (!TestEncroachment(MoverComp, TestLocation, TestRotation))
783         Возвращает true
790 Записывает в TestLocation значение OriginalTestLocation
791 Возвращает false
```

<a id="sym-271612"></a>

## UMovementUtils::TestEncroachment

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementUtils.cpp, строка 794 · function

```
bool UMovementUtils::TestEncroachment(const UMoverComponent * MoverComp,FVector TestLocation,FRotator TestRotation)
```

AST · строки 794–810

```
796 Объявляет — const AActor* OwnerActor = MoverComp->GetOwner();
797 Объявляет — const UWorld* OwnerWorld = OwnerActor->GetWorld();
798 Объявляет — const UPrimitiveComponent* MovingPrimitiveRoot = Cast<UPrimitiveComponent>(MoverComp->GetUpdatedComponent());
799 Если (MovingPrimitiveRoot && MovingPrimitiveRoot->IsQueryCollisionEnabled())
801   Объявляет — FTransform const TestRootToWorld = FTransform(TestRotation, TestLocation);
803   Объявляет — TArray<AActor*> ChildActors;
804   Вызывает OwnerActor->GetAllChildActors(ChildActors)
806   Возвращает TestEncroachment_Internal(OwnerWorld, OwnerActor, MovingPrimitiveRoot, TestRootToWorld, ChildActors)
809 Возвращает false
```

<a id="sym-271613"></a>

## UMovementUtils::TestEncroachmentAndAdjust

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementUtils.cpp, строка 812 · function

```
bool UMovementUtils::TestEncroachmentAndAdjust(const UMoverComponent * MoverComp,FVector TestLocation,FRotator TestRotation,OUT FVector & OutProposedAdjustment)
```

AST · строки 812–851

```
814 Если (MoverComp == nullptr)
816   Возвращает false
819 Объявляет — USceneComponent* const RootComponent = MoverComp->GetUpdatedComponent();
820 Если (RootComponent == nullptr)
822   Возвращает false
825 Объявляет — bool bFoundEncroacher = false;
827 Объявляет — FTransform const TestRootToWorld = FTransform(TestRotation, TestLocation);
828 Объявляет — FTransform const WorldToOldRoot = RootComponent->GetComponentToWorld().Inverse();
830 Объявляет — const UPrimitiveComponent* MovingPrimitiveRoot = Cast<UPrimitiveComponent>(MoverComp->GetUpdatedComponent());
831 Если (MovingPrimitiveRoot)
837   Если (MovingPrimitiveRoot->IsQueryCollisionEnabled())
840     Объявляет — FTransform const CompToRoot = MovingPrimitiveRoot->GetComponentToWorld() * WorldToOldRoot;
841     Объявляет — FTransform const CompToNewWorld = CompToRoot * TestRootToWorld;
843     Объявляет — TArray<AActor*> ChildActors;
844     Вызывает MoverComp->GetOwner()->GetAllChildActors(ChildActors)
846     Записывает в bFoundEncroacher значение TestEncroachmentWithAdjustment_Internal(MoverComp->GetOwner()->GetWorld(), MoverComp->GetOwner(), MovingPrimitiveRoot, CompToNewWorld, ChildActors, OutProposedAdjustment)
850 Возвращает bFoundEncroacher
```

<a id="sym-271614"></a>

## UMovementUtils::TryMoveUpdatedComponent_Internal

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementUtils.cpp, строка 854 · function

```
bool UMovementUtils::TryMoveUpdatedComponent_Internal(const FMovingComponentSet & MovingComps,const FVector & Delta,const FQuat & NewRotation,bool bSweep,EMoveComponentFlags MoveComponentFlags,FHitResult * OutHit,ETeleportType Teleport)
```

AST · строки 854–869

```
856 Если (MovingComps.UpdatedComponent.IsValid())
858   Объявляет — FVector ConstrainedDelta = Delta;
860   Если (MovingComps.MoverComponent.IsValid())
862     Записывает в ConstrainedDelta значение UPlanarConstraintUtils::ConstrainDirectionToPlane(MovingComps.MoverComponent->GetPlanarConstraint(), Delta)
865   Возвращает MovingComps.UpdatedComponent->MoveComponent(ConstrainedDelta, NewRotation, bSweep, OutHit, MoveComponentFlags, Teleport)
868 Возвращает false
```

<a id="sym-271615"></a>

## UMovementUtils::TestEncroachment_Internal

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementUtils.cpp, строка 876 · function

```
bool UMovementUtils::TestEncroachment_Internal(const UWorld * World,const AActor * TestActor,const UPrimitiveComponent * PrimComp,const FTransform & TestWorldTransform,const TArray<AActor * > & IgnoreActors)
```

AST · строки 876–919

```
878 Объявляет — const float Epsilon = ENCROACH_SHRINK_EPSILON;
880 Если (World && PrimComp)
882   Объявляет — bool bFoundBlockingHit = false;
884   Объявляет — ECollisionChannel const BlockingChannel = PrimComp->GetCollisionObjectType();
885   Объявляет — FCollisionShape const CollisionShape = PrimComp->GetCollisionShape(-Epsilon);
887   Если (CollisionShape.IsBox() && (Cast<UBoxComponent>(PrimComp) == nullptr))
891     Если (PrimComp->IsRegistered())
894       Объявляет — TArray<FOverlapResult> Overlaps;
895       Объявляет — FComponentQueryParams Params(SCENE_QUERY_STAT(ComponentEncroachesBlockingGeometry_NoAdjustment), TestActor);
896       Объявляет — FCollisionResponseParams ResponseParams;
897       Вызывает PrimComp->InitSweepCollisionParams(Params, ResponseParams)
898       Вызывает Params.AddIgnoredActors(IgnoreActors)
899       Возвращает World->ComponentOverlapMultiByChannel(Overlaps, PrimComp, TestWorldTransform.GetLocation(), TestWorldTransform.GetRotation(), BlockingChannel, Params)
901     Иначе
903       Вызывает UE_LOGF(LogMover, Log, "Components must be registered in order to be used in a ComponentOverlapMulti call. PriComp: %ls TestActor: %ls", *PrimComp->GetName(), *TestActor->GetName())
904       Возвращает false
907   Иначе
909     Объявляет — FCollisionQueryParams Params(SCENE_QUERY_STAT(ComponentEncroachesBlockingGeometry_NoAdjustment), false, TestActor);
910     Объявляет — FCollisionResponseParams ResponseParams;
911     Вызывает PrimComp->InitSweepCollisionParams(Params, ResponseParams)
912     Вызывает Params.AddIgnoredActors(IgnoreActors)
913     Возвращает World->OverlapBlockingTestByChannel(TestWorldTransform.GetLocation(), TestWorldTransform.GetRotation(), BlockingChannel, CollisionShape, Params, ResponseParams)
917 Возвращает false
```

<a id="sym-271616"></a>

## UMovementUtils::TestEncroachmentWithAdjustment_Internal

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementUtils.cpp, строка 921 · function

```
bool UMovementUtils::TestEncroachmentWithAdjustment_Internal(const UWorld * World,const AActor * TestActor,const UPrimitiveComponent * PrimComp,const FTransform & TestWorldTransform,const TArray<AActor * > & IgnoreActors,OUT FVector & OutProposedAdjustment)
```

AST · строки 921–1031

```
926 Записывает в OutProposedAdjustment значение FVector::ZeroVector
928 Объявляет — float const Epsilon = ENCROACH_SHRINK_EPSILON;
930 Если (World && PrimComp)
932   Объявляет — bool bFoundBlockingHit = false;
933   Объявляет — bool bComputePenetrationAdjustment = true;
935   Объявляет — TArray<FOverlapResult> Overlaps;
936   Объявляет — ECollisionChannel const BlockingChannel = PrimComp->GetCollisionObjectType();
937   Объявляет — FCollisionShape const CollisionShape = PrimComp->GetCollisionShape(-Epsilon);
939   Если (CollisionShape.IsBox() && (Cast<UBoxComponent>(PrimComp) == nullptr))
944     Если (PrimComp->IsRegistered())
947       Объявляет — FComponentQueryParams Params(SCENE_QUERY_STAT(TestEncroachmentWithAdjustment), TestActor);
948       Объявляет — FCollisionResponseParams ResponseParams;
949       Вызывает PrimComp->InitSweepCollisionParams(Params, ResponseParams)
950       Вызывает Params.AddIgnoredActors(IgnoreActors)
951       Записывает в bFoundBlockingHit значение World->ComponentOverlapMultiByChannel(Overlaps, PrimComp, TestWorldTransform.GetLocation(), TestWorldTransform.GetRotation(), BlockingChannel, Params)
952       Записывает в bComputePenetrationAdjustment значение false
954     Иначе
956       Вызывает UE_LOGF(LogMover, Log, "Components must be registered in order to be used in a ComponentOverlapMulti call. PriComp: %ls TestActor: %ls", *PrimComp->GetName(), *TestActor->GetName())
959   Иначе
962     Объявляет — FCollisionQueryParams Params(SCENE_QUERY_STAT(TestEncroachmentWithAdjustment), false, TestActor);
963     Объявляет — FCollisionResponseParams ResponseParams;
964     Вызывает PrimComp->InitSweepCollisionParams(Params, ResponseParams)
965     Вызывает Params.AddIgnoredActors(IgnoreActors)
966     Записывает в bFoundBlockingHit значение World->OverlapMultiByChannel(Overlaps, TestWorldTransform.GetLocation(), TestWorldTransform.GetRotation(), BlockingChannel, CollisionShape, Params, ResponseParams)
970   Если (bFoundBlockingHit && bComputePenetrationAdjustment)
973     Объявляет — FMTDResult MTDResult;
974     Объявляет — uint32 NumBlockingHits = 0;
975     Цикл — for (int32 HitIdx = 0; HitIdx < Overlaps.Num(); HitIdx++)
977       Объявляет — UPrimitiveComponent* const OverlapComponent = Overlaps[HitIdx].Component.Get();
979       Если (OverlapComponent && OverlapComponent->GetCollisionResponseToChannel(BlockingChannel) == ECR_Block)
981         Операция — NumBlockingHits++
982         Объявляет — FCollisionShape const NonShrunkenCollisionShape = PrimComp->GetCollisionShape();
983         Объявляет — const FBodyInstance* OverlapBodyInstance = OverlapComponent->GetBodyInstance(NAME_None, true, Overlaps[HitIdx].GetItemIndex());
984         Объявляет — bool bSuccess = OverlapBodyInstance && OverlapBodyInstance->OverlapTest(TestWorldTransform.GetLocation(), TestWorldTransform.GetRotation(), NonShrunkenCollisionShape, &MTDResult);
985         Если (bSuccess)
987           Обновляет OutProposedAdjustment операцией += с MTDResult.Direction * MTDResult.Distance
989         Иначе
991           Вызывает UE_LOGF(LogMover, Log, "OverlapTest says we are overlapping, yet MTD says we're not. Something is wrong")
993           Записывает в OutProposedAdjustment значение FVector::ZeroVector
994           Возвращает true
1000         Если (bSuccess && FMath::IsNearlyZero(MTDResult.Distance))
1002           Объявляет — FCollisionShape const ShrunkenCollisionShape = PrimComp->GetCollisionShape(-Epsilon);
1003           Записывает в bSuccess значение OverlapBodyInstance && OverlapBodyInstance->OverlapTest(TestWorldTransform.GetLocation(), TestWorldTransform.GetRotation(), ShrunkenCollisionShape, &MTDResult)
1004           Если (bSuccess)
1006             Обновляет OutProposedAdjustment операцией += с MTDResult.Direction * MTDResult.Distance
1008           Иначе
1011             Вызывает UE_LOGF(LogMover, Log, "OverlapTest says we are overlapping, yet MTD says we're not (with smaller shape). Ignoring this overlap.")
1012             Операция — NumBlockingHits--
1013             Переходит к следующей итерации — continue;
1020     Если (NumBlockingHits == 0)
1022       Записывает в OutProposedAdjustment значение FVector::ZeroVector
1023       Записывает в bFoundBlockingHit значение false
1027   Возвращает bFoundBlockingHit
1030 Возвращает false
```

<a id="sym-271617"></a>

## FMovingComponentSet::SetFrom

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementUtilsTypes.cpp, строка 11 · function

```
void FMovingComponentSet::SetFrom(USceneComponent * InUpdatedComponent)
```

AST · строки 11–22

```
13 Записывает в UpdatedComponent значение InUpdatedComponent
15 Если (UpdatedComponent.IsValid())
17   Записывает в UpdatedPrimitive значение Cast<UPrimitiveComponent>(UpdatedComponent)
18   Записывает в MoverComponent значение UpdatedComponent->GetOwner()->FindComponentByClass<UMoverComponent>()
20   Вызывает checkf(!MoverComponent.IsValid() || UpdatedComponent == MoverComponent->GetUpdatedComponent(), TEXT("Expected MoverComponent to have the same UpdatedComponent"))
```

<a id="sym-271618"></a>

## FMovingComponentSet::SetFrom

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementUtilsTypes.cpp, строка 24 · function

```
void FMovingComponentSet::SetFrom(UMoverComponent * InMoverComponent)
```

AST · строки 24–33

```
26 Записывает в MoverComponent значение InMoverComponent
28 Если (MoverComponent.IsValid())
30   Записывает в UpdatedComponent значение MoverComponent->GetUpdatedComponent()
31   Записывает в UpdatedPrimitive значение Cast<UPrimitiveComponent>(UpdatedComponent)
```

<a id="sym-271619"></a>

## FMoverCollisionParams::FMoverCollisionParams

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementUtilsTypes.cpp, строка 38 · function

```
FMoverCollisionParams::FMoverCollisionParams(const USceneComponent * SceneComp)
```

AST · строки 38–49

```
40 Если (const UPrimitiveComponent* AsPrimitive = Cast<const UPrimitiveComponent>(SceneComp))
42   Вызывает SetFromPrimitiveComponent(AsPrimitive)
44 Иначе
47   Вызывает ensureMsgf(0, TEXT("Support for non-primitive components is not yet implemented"))
```

<a id="sym-271620"></a>

## FMoverCollisionParams::SetFromPrimitiveComponent

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MovementUtilsTypes.cpp, строка 51 · function

```
void FMoverCollisionParams::SetFromPrimitiveComponent(const UPrimitiveComponent * PrimitiveComp)
```

AST · строки 51–64

```
53 Записывает в Channel значение PrimitiveComp->GetCollisionObjectType()
55 Записывает в Shape значение PrimitiveComp->GetCollisionShape()
57 Вызывает PrimitiveComp->InitSweepCollisionParams(QueryParams, ResponseParams)
59 Объявляет — const AActor* OwningActor = PrimitiveComp->GetOwner();
61 Записывает в QueryParams.TraceTag значение DefaultCollisionTraceTag
62 Записывает в QueryParams.OwnerTag значение OwningActor->GetFName()
63 Вызывает QueryParams.AddIgnoredActor(OwningActor)
```

<a id="sym-271621"></a>

## UMoverBlackboard::Invalidate

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MoverBlackboard.cpp, строка 10 · function

```
void UMoverBlackboard::Invalidate(FName ObjName)
```

AST · строки 10–14

```
12 Объявляет — UE::TWriteScopeLock Lock(ObjectsMapLock);
13 Вызывает ObjectsByName.Remove(ObjName)
```

<a id="sym-271622"></a>

## UMoverBlackboard::Invalidate

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MoverBlackboard.cpp, строка 16 · function

```
void UMoverBlackboard::Invalidate(EInvalidationReason Reason)
```

AST · строки 16–30

```
18 Выбор ветви — switch (Reason)
20   Ветка default
21   Ветка EInvalidationReason::FullReset
23     Объявляет — UE::TWriteScopeLock Lock(ObjectsMapLock);
24     Вызывает ObjectsByName.Empty()
26     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-271623"></a>

## UMoverBlackboard::BeginDestroy

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/MoverBlackboard.cpp, строка 32 · function

```
void UMoverBlackboard::BeginDestroy()
```

AST · строки 32–36

```
34 Вызывает InvalidateAll()
35 Вызывает Super::BeginDestroy()
```

<a id="sym-271624"></a>

## NavMovementUtils::CalculateNavMeshNormal

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/NavMovementUtils.cpp, строка 8 · function

```
bool NavMovementUtils::CalculateNavMeshNormal(const FNavLocation & Location,FVector & OutNormal,const INavigationDataInterface * NavData,UObject * LogOwner)
```

AST · строки 8–49

```
11 Объявляет — const ARecastNavMesh* RecastNavMesh = Cast<ARecastNavMesh>(NavData);
12 Если (RecastNavMesh == nullptr)
14   Возвращает false
17 Если (Location.HasNodeRef() == false)
19   Возвращает false
22 Объявляет — TArray<FVector> OutVerts;
23 Если (RecastNavMesh->GetPolyVerts(Location.NodeRef, OutVerts) == false)
25   Возвращает false
28 Вызывает check(OutVerts.Num() >= 3)
29 Записывает в OutNormal значение FVector::ZeroVector
30 Объявляет — float DebugThickness = 2.0f;
33 Цикл — for (int i = 0; i < OutVerts.Num() - 1; ++i)
35   Обновляет OutNormal операцией += с OutVerts[i+1].Cross(OutVerts[i])
36   Вызывает UE_VLOG_SEGMENT_THICK(LogOwner, "AsyncNavWalkingMode", Display, OutVerts[i], OutVerts[i+1], FColor::Magenta, DebugThickness, TEXT(""))
38 Обновляет OutNormal операцией += с OutVerts[0].Cross(OutVerts.Last())
39 Вызывает UE_VLOG_SEGMENT_THICK(LogOwner, "AsyncNavWalkingMode", Display, OutVerts.Last(), OutVerts[0], FColor::Magenta, DebugThickness, TEXT(""))
42 Объявляет — float SizeSquared = OutNormal.SizeSquared();
43 Если (FMath::IsNearlyZero(SizeSquared))
45   Возвращает false
47 Обновляет OutNormal операцией /= с FMath::Sqrt(SizeSquared)
48 Возвращает true
```

<a id="sym-271625"></a>

## NavMovementUtils::CalculateNavMeshNormal

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/NavMovementUtils.h, строка 15 · prototype

```
bool NavMovementUtils::CalculateNavMeshNormal(const FNavLocation & Location,FVector & OutNormal,const INavigationDataInterface * NavData,UObject * LogOwner=nullptr)
```

[Разбор связанной реализации](symbols-0272.md#sym-271624)

<a id="sym-271626"></a>

## UPlayMoverMontageCallbackProxy::UPlayMoverMontageCallbackProxy

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/PlayMoverMontageCallbackProxy.cpp, строка 11 · function

```
UPlayMoverMontageCallbackProxy::UPlayMoverMontageCallbackProxy(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–14

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-271627"></a>

## UPlayMoverMontageCallbackProxy::CreateProxyObjectForPlayMoverMontage

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/PlayMoverMontageCallbackProxy.cpp, строка 16 · function

```
UPlayMoverMontageCallbackProxy * UPlayMoverMontageCallbackProxy::CreateProxyObjectForPlayMoverMontage(class UMoverComponent * InMoverComponent,class UAnimMontage * MontageToPlay,float PlayRate,float StartingPosition,FName StartingSection,bool bShouldStopAllMontages,float BlendOutOverride)
```

AST · строки 16–42

```
25 Объявляет — USkeletalMeshComponent* SkelMeshComp = nullptr;
27 Если (InMoverComponent)
29   Записывает в SkelMeshComp значение Cast<USkeletalMeshComponent>(InMoverComponent->GetPrimaryVisualComponent())
31   Если (!SkelMeshComp)
33     Записывает в SkelMeshComp значение InMoverComponent->GetOwner()->GetComponentByClass<USkeletalMeshComponent>()
37 Объявляет — UPlayMoverMontageCallbackProxy* Proxy = NewObject<UPlayMoverMontageCallbackProxy>();
38 Вызывает Proxy->SetFlags(RF_StrongRefOnFrame)
39 Вызывает Proxy->PlayMoverMontage(InMoverComponent, SkelMeshComp, MontageToPlay, PlayRate, StartingPosition, StartingSection, bShouldStopAllMontages, BlendOutOverride, EMoveMixMode::OverrideAll)
41 Возвращает Proxy
```

<a id="sym-271628"></a>

## UPlayMoverMontageCallbackProxy::PlayMoverMontage

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/PlayMoverMontageCallbackProxy.cpp, строка 45 · function

```
bool UPlayMoverMontageCallbackProxy::PlayMoverMontage(UMoverComponent * InMoverComponent,USkeletalMeshComponent * InSkeletalMeshComponent,UAnimMontage * MontageToPlay,float PlayRate,float StartingPosition,FName StartingSection,bool bShouldStopAllMontages,float BlendOutOverride,EMoveMixMode MixMode)
```

AST · строки 45–119

```
56 Вызывает UE_CLOGF(!MontageToPlay, LogMover, Warning, "PlayMoverMontage: MontageToPlay is null")
58 Объявляет — bool bDidPlay = PlayMontage(InSkeletalMeshComponent, MontageToPlay, PlayRate, StartingPosition, StartingSection, bShouldStopAllMontages);
60 Если (bDidPlay && PlayRate != 0.f && MontageToPlay && MontageToPlay->HasRootMotion() && !FMath::IsNearlyZero(MontageToPlay->RateScale))
63   Вызывает InMoverComponent->CancelFeaturesWithTag(Mover_AnimRootMotion_Montage, /* bExactMatch? */false)
65   Если (UAnimInstance* AnimInstance = InSkeletalMeshComponent->GetAnimInstance())
67     Если (FAnimMontageInstance* MontageInstance = AnimInstance->GetActiveInstanceForMontage(MontageToPlay))
70       Вызывает OnCompleted.AddUniqueDynamic(this, &UPlayMoverMontageCallbackProxy::OnMoverMontageEnded)
71       Вызывает OnInterrupted.AddUniqueDynamic(this, &UPlayMoverMontageCallbackProxy::OnMoverMontageEnded)
74       Вызывает MontageInstance->PushDisableRootMotion()
76       Объявляет — const float StartingMontagePosition = MontageInstance->GetPosition();
81       Объявляет — TSharedPtr<FLayeredMove_AnimRootMotion> AnimRootMotionMove = InMoverComponent->IsBackendAsync() ? MakeShared<FLayeredMove_AnimRootMotion_SimDriven>() : MakeShared<FLayeredMove_AnimRootMotion>();
84       Записывает в AnimRootMotionMove->MontageState.Montage значение MontageToPlay
85       Записывает в AnimRootMotionMove->MontageState.PlayRate значение PlayRate
86       Записывает в AnimRootMotionMove->MontageState.StartingMontagePosition значение StartingMontagePosition
87       Записывает в AnimRootMotionMove->MontageState.CurrentPosition значение StartingMontagePosition
88       Записывает в AnimRootMotionMove->MontageState.BlendOutTimeSeconds значение (BlendOutOverride >= 0.f) ? BlendOutOverride : MontageToPlay->GetDefaultBlendOutTime()
92       Записывает в AnimRootMotionMove->MontageState.bEnableAutoBlendOut значение MontageToPlay->CompositeSections.IsEmpty() || MontageToPlay->CompositeSections.Last().NextSectionName == NAME_None
93       Ветка препроцессора — #if !UE_BUILD_SHIPPING
94         Записывает в AnimRootMotionMove->MontageState.Debug_MontageName значение MontageToPlay->GetFName()
97       Объявляет — float RemainingUnscaledMontageSeconds(0.f);
99       Если (PlayRate > 0.f)
102         Записывает в RemainingUnscaledMontageSeconds значение MontageToPlay->GetPlayLength() - StartingMontagePosition
104       Иначе
107         Записывает в RemainingUnscaledMontageSeconds значение StartingMontagePosition
110       Записывает в AnimRootMotionMove->DurationMs значение (RemainingUnscaledMontageSeconds / FMath::Abs(PlayRate)) * (1.0 / MontageToPlay->RateScale) * 1000.f
111       Записывает в AnimRootMotionMove->MixMode значение MixMode
113       Вызывает InMoverComponent->QueueLayeredMove(AnimRootMotionMove)
118 Возвращает bDidPlay
```

<a id="sym-271629"></a>

## UPlayMoverMontageCallbackProxy::OnMoverMontageEnded

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/PlayMoverMontageCallbackProxy.cpp, строка 121 · function

```
void UPlayMoverMontageCallbackProxy::OnMoverMontageEnded(FName IgnoredNotifyName)
```

Передаёт управление UnbindMontageDelegates без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 121–126

```
125 Вызывает UnbindMontageDelegates()
```

<a id="sym-271630"></a>

## UPlayMoverMontageCallbackProxy::UnbindMontageDelegates

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/PlayMoverMontageCallbackProxy.cpp, строка 128 · function

```
void UPlayMoverMontageCallbackProxy::UnbindMontageDelegates()
```

AST · строки 128–132

```
130 Вызывает OnCompleted.RemoveDynamic(this, &UPlayMoverMontageCallbackProxy::OnMoverMontageEnded)
131 Вызывает OnInterrupted.RemoveDynamic(this, &UPlayMoverMontageCallbackProxy::OnMoverMontageEnded)
```

<a id="sym-271631"></a>

## UPlayMoverMontageCallbackProxy::BeginDestroy

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/PlayMoverMontageCallbackProxy.cpp, строка 135 · function

```
void UPlayMoverMontageCallbackProxy::BeginDestroy()
```

AST · строки 135–140

```
137 Вызывает UnbindMontageDelegates()
139 Вызывает Super::BeginDestroy()
```

<a id="sym-271632"></a>

## __anonb278ac080111::GetStripeLock

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/RollbackBlackboard.cpp, строка 19 · function

```
FCriticalSection & __anonb278ac080111::GetStripeLock(const URollbackBlackboard & Blackboard)
```

Границы Ctags · строки 19–22

```
21 Возвращает Stripes[Blackboard.GetUniqueID() % StripeCount]
```

<a id="sym-271633"></a>

## URollbackBlackboard::BlackboardEntryBase::ComputeBufferSize

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/RollbackBlackboard.cpp, строка 26 · function

```
uint32 URollbackBlackboard::BlackboardEntryBase::ComputeBufferSize(EBlackboardSizingPolicy SizingPolicy,uint32 FixedBufferSize)
```

Границы Ctags · строки 26–51

```
28 Объявляет — uint32 BufferSize = 2;
34 Выбор ветви — switch (SizingPolicy)
36   Ветка EBlackboardSizingPolicy::FixedDeclaredSize
38     Записывает в BufferSize значение FMath::Max(BufferSize, FixedBufferSize)
39     Выходит из ближайшего цикла или switch — break;
41   Ветка EBlackboardSizingPolicy::SingleEntry
43     Записывает в BufferSize значение 2
44     Выходит из ближайшего цикла или switch — break;
46   Ветка default
47     Выходит из ближайшего цикла или switch — break;
50 Возвращает BufferSize
```

<a id="sym-271634"></a>

## URollbackBlackboard::BlackboardEntryBase::BlackboardEntryBase

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/RollbackBlackboard.cpp, строка 53 · function

```
URollbackBlackboard::BlackboardEntryBase::BlackboardEntryBase(const EntrySettings & InSettings,uint32 BufferSize,ERollbackBufferFlags BufferFlags)
```

Границы Ctags · строки 53–59

```
58 Пустое тело функции.
```

<a id="sym-271635"></a>

## URollbackBlackboard::BlackboardEntryBase::RollBack

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/RollbackBlackboard.cpp, строка 61 · function

```
void URollbackBlackboard::BlackboardEntryBase::RollBack(uint32 NewPendingFrame)
```

Границы Ctags · строки 61–87

```
63 Если (Settings.RollbackPolicy == EBlackboardRollbackPolicy::IgnoreRollback)
65   Завершает вызов без значения
69 Вызывает check(ExternalIdx == InternalIdx)
71 Объявляет — const uint32 LowestPossibleIdx = (ExternalIdx > Timestamps.Capacity()) ? (ExternalIdx - Timestamps.Capacity()) : 0u;
75 Цикл — for (uint32 IdxToCheck = ExternalIdx; IdxToCheck >= LowestPossibleIdx && IdxToCheck != TNumericLimits<uint32>::Max(); --IdxToCheck)
77   Если (Timestamps[IdxToCheck].IsValid() && Timestamps[IdxToCheck].Frame < NewPendingFrame)
79     Записывает в ExternalIdx значение InternalIdx = IdxToCheck
80     Завершает вызов без значения
85 Вызывает Timestamps[ExternalIdx].Invalidate()
```

<a id="sym-271636"></a>

## URollbackBlackboard::BlackboardEntryBase::InvalidatePredictiveState

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/RollbackBlackboard.cpp, строка 89 · function

```
void URollbackBlackboard::BlackboardEntryBase::InvalidatePredictiveState()
```

Границы Ctags · строки 89–94

```
91 Вызывает Timestamps.GetPredictiveElement().Invalidate()
93 Вызывает ResetPredictiveElement()
```

<a id="sym-271637"></a>

## URollbackBlackboard::BlackboardEntryBase::CanReadEntryAtTime

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/RollbackBlackboard.cpp, строка 98 · function

```
bool URollbackBlackboard::BlackboardEntryBase::CanReadEntryAtTime(const EntryTimeStamp & ReaderTimeStamp,const EntryTimeStamp & EntryTimeStamp) const
```

Границы Ctags · строки 98–148

```
101 Если (!EntryTimeStamp.IsValid() || !ReaderTimeStamp.IsValid())
103   Возвращает false
106 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
108 Выбор ветви — switch (Settings.PersistencePolicy)
110   Ветка EBlackboardPersistencePolicy::NextFrameOnly
111   Ветка EBlackboardPersistencePolicy::ThroughNextFrame
114     Если (!(ReaderTimeStamp.Frame == EntryTimeStamp.Frame || ReaderTimeStamp.Frame == EntryTimeStamp.Frame+1))
117       Возвращает false
120     Выходит из ближайшего цикла или switch — break;
122   Ветка EBlackboardPersistencePolicy::CurrentFrameOnly
125     Если (ReaderTimeStamp.Frame != EntryTimeStamp.Frame)
127       Возвращает false
130     Выходит из ближайшего цикла или switch — break;
132   Ветка EBlackboardPersistencePolicy::Forever
134     Если (ReaderTimeStamp.Frame < EntryTimeStamp.Frame)
136       Возвращает false
138     Выходит из ближайшего цикла или switch — break;
140   Ветка default
141     Выходит из ближайшего цикла или switch — break;
144 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
147 Возвращает true
```

<a id="sym-271638"></a>

## URollbackBlackboard::BlackboardEntryBase::CanReadEntryAtTime

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/RollbackBlackboard.cpp, строка 150 · function

```
bool URollbackBlackboard::BlackboardEntryBase::CanReadEntryAtTime(const EntryTimeStamp & ReaderTimeStamp,EEntryIndexType IndexType) const
```

Границы Ctags · строки 150–165

```
152 Объявляет — const EntryTimeStamp* TargetEntryTimeStamp = nullptr;
154 Если (IndexType == EEntryIndexType::Predictive)
156   Записывает в TargetEntryTimeStamp значение &Timestamps.GetPredictiveElement()
158 Иначе
160   Объявляет — const uint32 TimestampIdx = ((IndexType == EEntryIndexType::External) ? ExternalIdx : InternalIdx);
161   Записывает в TargetEntryTimeStamp значение &Timestamps[TimestampIdx]
164 Возвращает CanReadEntryAtTime(ReaderTimeStamp, *TargetEntryTimeStamp)
```

<a id="sym-271639"></a>

## URollbackBlackboard::BeginSimulationFrame

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/RollbackBlackboard.cpp, строка 168 · function

```
void URollbackBlackboard::BeginSimulationFrame(const FMoverTimeStep & PendingTimeStep)
```

AST · строки 168–177

```
170 Вызывает check(!bIsSimulationInProgress && !bIsRollbackInProgress)
171 Записывает в InProgressSimFrameThreadId значение FPlatformTLS::GetCurrentThreadId()
172 Записывает в bIsSimulationInProgress значение true
173 Записывает в bIsResimulating значение PendingTimeStep.bIsResimulating
175 Записывает в InProgressSimTimeStamp.TimeMs значение PendingTimeStep.BaseSimTimeMs
176 Записывает в InProgressSimTimeStamp.Frame значение PendingTimeStep.ServerFrame
```

<a id="sym-271640"></a>

## URollbackBlackboard::EndSimulationFrame

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/RollbackBlackboard.cpp, строка 179 · function

```
void URollbackBlackboard::EndSimulationFrame()
```

AST · строки 179–195

```
181 Вызывает check(bIsSimulationInProgress && (InProgressSimFrameThreadId == FPlatformTLS::GetCurrentThreadId()))
182 Записывает в bIsSimulationInProgress значение bIsResimulating = false
183 Записывает в InProgressSimFrameThreadId значение 0
186 Записывает в CurrentSimTimeStamp значение InProgressSimTimeStamp
191 Перебор — for (const TPair<FName, TUniquePtr<BlackboardEntryBase>>& KVP : EntryMap)
193   Вызывает KVP.Value->OnSimulationFrameEnd()
```

<a id="sym-271641"></a>

## URollbackBlackboard::BeginRollback

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/RollbackBlackboard.cpp, строка 198 · function

```
void URollbackBlackboard::BeginRollback(const FMoverTimeStep & NewBaseTimeStep)
```

AST · строки 198–218

```
200 Вызывает check(!bIsSimulationInProgress && !bIsRollbackInProgress)
201 Записывает в InRollbackThreadId значение FPlatformTLS::GetCurrentThreadId()
202 Записывает в bIsRollbackInProgress значение true
204 Вызывает UE_LOGF(LogMover, Verbose, "Blackboard begin rollback. From Sim F %i / T %.3f -> F %i / T %.3f", CurrentSimTimeStamp.Frame, CurrentSimTimeStamp.TimeMs, NewBaseTimeStep.ServerFrame, NewBaseTimeStep.BaseSimTimeMs)
209 Объявляет — const EntryTimeStamp NewBaseTimeStamp((double)NewBaseTimeStep.BaseSimTimeMs, NewBaseTimeStep.ServerFrame);
211 Перебор — for (const TPair<FName, TUniquePtr<BlackboardEntryBase>>& KVP : EntryMap)
213   Вызывает KVP.Value->RollBack(NewBaseTimeStamp.Frame)
217 Записывает в CurrentSimTimeStamp значение InProgressSimTimeStamp = NewBaseTimeStamp
```

<a id="sym-271642"></a>

## URollbackBlackboard::EndRollback

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/RollbackBlackboard.cpp, строка 220 · function

```
void URollbackBlackboard::EndRollback()
```

AST · строки 220–225

```
222 Вызывает check (bIsRollbackInProgress && (InRollbackThreadId == FPlatformTLS::GetCurrentThreadId()))
223 Записывает в bIsRollbackInProgress значение false
224 Записывает в InRollbackThreadId значение 0
```

<a id="sym-271643"></a>

## URollbackBlackboard::BeginPredictionFrame

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/RollbackBlackboard.cpp, строка 227 · function

```
void URollbackBlackboard::BeginPredictionFrame(const FMoverTimeStep & PendingTimeStep)
```

AST · строки 227–243

```
229 Вызывает check(BufferFlags & ERollbackBufferFlags::Prediction)
231 Объявляет — const uint32 ThreadId = FPlatformTLS::GetCurrentThreadId();
235 Если (bIsPredictionInProgress && InPredictionThreadId == ThreadId)
237   Завершает вызов без значения
240 Вызывает GetStripeLock(*this).Lock()
241 Записывает в bIsPredictionInProgress значение true
242 Записывает в InPredictionThreadId значение ThreadId
```

<a id="sym-271644"></a>

## URollbackBlackboard::EndPrediction

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/RollbackBlackboard.cpp, строка 245 · function

```
void URollbackBlackboard::EndPrediction()
```

AST · строки 245–264

```
247 Если (!ensureMsgf((BufferFlags & ERollbackBufferFlags::Prediction) == ERollbackBufferFlags::Prediction && bIsPredictionInProgress && IsInPredictionThread(), TEXT("EndPrediction without an owned prediction session; ignoring to avoid unlocking an unowned stripe lock.")))
252   Завершает вызов без значения
255 Записывает в bIsPredictionInProgress значение false
256 Записывает в InPredictionThreadId значение 0
258 Перебор — for (const TPair<FName, TUniquePtr<BlackboardEntryBase>>& KVP : EntryMap)
260   Вызывает KVP.Value->InvalidatePredictiveState()
263 Вызывает GetStripeLock(*this).Unlock()
```

<a id="sym-271645"></a>

## URollbackBlackboard::IsInSimulationThread

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/RollbackBlackboard.cpp, строка 266 · function

```
bool URollbackBlackboard::IsInSimulationThread() const
```

AST · строки 266–269

```
268 Возвращает (InProgressSimFrameThreadId == FPlatformTLS::GetCurrentThreadId())
```

<a id="sym-271646"></a>

## URollbackBlackboard::IsInPredictionThread

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/RollbackBlackboard.cpp, строка 271 · function

```
bool URollbackBlackboard::IsInPredictionThread() const
```

AST · строки 271–274

```
273 Возвращает (InPredictionThreadId == FPlatformTLS::GetCurrentThreadId())
```

<a id="sym-271647"></a>

## URollbackBlackboardLibrary::MakeEventEntrySettings

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/RollbackBlackboardLibrary.cpp, строка 8 · function

```
URollbackBlackboard::EntrySettings URollbackBlackboardLibrary::MakeEventEntrySettings(int32 MaxHistoryCount)
```

AST · строки 8–16

```
10 Объявляет — URollbackBlackboard::EntrySettings EventEntrySettings;
11 Записывает в EventEntrySettings.SizingPolicy значение EBlackboardSizingPolicy::FixedDeclaredSize
12 Записывает в EventEntrySettings.FixedSize значение MaxHistoryCount
13 Записывает в EventEntrySettings.PersistencePolicy значение EBlackboardPersistencePolicy::Forever
14 Записывает в EventEntrySettings.RollbackPolicy значение EBlackboardRollbackPolicy::InvalidatedOnRollback
15 Возвращает EventEntrySettings
```

<a id="sym-271648"></a>

## URollbackBlackboardLibrary::MakeSingleFrameEntrySettings

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/RollbackBlackboardLibrary.cpp, строка 19 · function

```
URollbackBlackboard::EntrySettings URollbackBlackboardLibrary::MakeSingleFrameEntrySettings()
```

AST · строки 19–26

```
21 Объявляет — URollbackBlackboard::EntrySettings SingleFrameEntrySettings;
22 Записывает в SingleFrameEntrySettings.SizingPolicy значение EBlackboardSizingPolicy::SingleEntry
23 Записывает в SingleFrameEntrySettings.PersistencePolicy значение EBlackboardPersistencePolicy::CurrentFrameOnly
24 Записывает в SingleFrameEntrySettings.RollbackPolicy значение EBlackboardRollbackPolicy::InvalidatedOnRollback
25 Возвращает SingleFrameEntrySettings
```

<a id="sym-271649"></a>

## URollbackBlackboardLibrary::MakeRollingEntrySettings

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/RollbackBlackboardLibrary.cpp, строка 29 · function

```
URollbackBlackboard::EntrySettings URollbackBlackboardLibrary::MakeRollingEntrySettings()
```

AST · строки 29–37

```
31 Объявляет — URollbackBlackboard::EntrySettings RollingEntrySettings;
32 Записывает в RollingEntrySettings.SizingPolicy значение EBlackboardSizingPolicy::FixedDeclaredSize
33 Записывает в RollingEntrySettings.FixedSize значение 30
34 Записывает в RollingEntrySettings.PersistencePolicy значение EBlackboardPersistencePolicy::Forever
35 Записывает в RollingEntrySettings.RollbackPolicy значение EBlackboardRollbackPolicy::InvalidatedOnRollback
36 Возвращает RollingEntrySettings
```

<a id="sym-271650"></a>

## FRollbackBlackboardExternalWrapper::FRollbackBlackboardExternalWrapper

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/RollbackBlackboardWrappers.cpp, строка 5 · function

```
FRollbackBlackboardExternalWrapper::FRollbackBlackboardExternalWrapper(URollbackBlackboard & InBlackboard)
```

AST · строки 5–8

```
6 Инициализирует — : Blackboard(&InBlackboard)
7 Пустое тело функции.
```

<a id="sym-271651"></a>

## FRollbackBlackboardExternalWrapper::FRollbackBlackboardExternalWrapper

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/RollbackBlackboardWrappers.cpp, строка 10 · function

```
FRollbackBlackboardExternalWrapper::FRollbackBlackboardExternalWrapper(const FRollbackBlackboardExternalWrapper & Other)
```

AST · строки 10–13

```
11 Инициализирует — : Blackboard(Other.Blackboard)
12 Пустое тело функции.
```

<a id="sym-271652"></a>

## FRollbackBlackboardExternalWrapper::FRollbackBlackboardExternalWrapper

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/RollbackBlackboardWrappers.cpp, строка 15 · function

```
FRollbackBlackboardExternalWrapper::FRollbackBlackboardExternalWrapper()
```

AST · строки 15–18

```
16 Инициализирует — : Blackboard(nullptr)
17 Пустое тело функции.
```

<a id="sym-271653"></a>

## FRollbackBlackboardSimWrapper::FRollbackBlackboardSimWrapper

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/RollbackBlackboardWrappers.cpp, строка 20 · function

```
FRollbackBlackboardSimWrapper::FRollbackBlackboardSimWrapper(URollbackBlackboard & InBlackboard,bool bUsePredictiveMode)
```

AST · строки 20–23

```
21 Инициализирует — : Blackboard(&InBlackboard), bInPredictiveMode(bUsePredictiveMode)
22 Пустое тело функции.
```

<a id="sym-271654"></a>

## FRollbackBlackboardSimWrapper::FRollbackBlackboardSimWrapper

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/RollbackBlackboardWrappers.cpp, строка 25 · function

```
FRollbackBlackboardSimWrapper::FRollbackBlackboardSimWrapper(const FRollbackBlackboardSimWrapper & Other)
```

AST · строки 25–28

```
26 Инициализирует — : Blackboard(Other.Blackboard), bInPredictiveMode(Other.bInPredictiveMode)
27 Пустое тело функции.
```

<a id="sym-271655"></a>

## FRollbackBlackboardSimWrapper::FRollbackBlackboardSimWrapper

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/RollbackBlackboardWrappers.cpp, строка 31 · function

```
FRollbackBlackboardSimWrapper::FRollbackBlackboardSimWrapper()
```

AST · строки 31–34

```
32 Инициализирует — : Blackboard(nullptr), bInPredictiveMode(false)
33 Пустое тело функции.
```

<a id="sym-271656"></a>

## UWaterMovementUtils::ComputeControlledWaterMove

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/WaterMovementUtils.cpp, строка 8 · function

```
FProposedMove UWaterMovementUtils::ComputeControlledWaterMove(const FWaterMoveParams & InParams)
```

AST · строки 8–33

```
10 Объявляет — FProposedMove OutMove;
12 Записывает в OutMove.DirectionIntent значение UMovementUtils::ComputeDirectionIntent(InParams.MoveInput, InParams.MoveInputType, InParams.MaxSpeed)
13 Записывает в OutMove.bHasDirIntent значение !OutMove.DirectionIntent.IsNearlyZero()
15 Объявляет — FComputeCombinedVelocityParams ComputeCombinedVelocityParams;
16 Записывает в ComputeCombinedVelocityParams.DeltaSeconds значение InParams.DeltaSeconds
17 Записывает в ComputeCombinedVelocityParams.InitialVelocity значение InParams.PriorVelocity
18 Записывает в ComputeCombinedVelocityParams.MoveDirectionIntent значение InParams.MoveInput
19 Записывает в ComputeCombinedVelocityParams.MaxSpeed значение InParams.MaxSpeed
20 Записывает в ComputeCombinedVelocityParams.TurningBoost значение InParams.TurningBoost
21 Записывает в ComputeCombinedVelocityParams.Deceleration значение InParams.Deceleration
22 Записывает в ComputeCombinedVelocityParams.Acceleration значение InParams.Acceleration
23 Записывает в ComputeCombinedVelocityParams.ExternalAcceleration значение InParams.MoveAcceleration
24 Записывает в ComputeCombinedVelocityParams.OverallMaxSpeed значение InParams.MoveSpeed
26 Записывает в OutMove.LinearVelocity значение UMovementUtils::ComputeCombinedVelocity(ComputeCombinedVelocityParams)
29 Объявляет — FVector IntendedFacingDir = InParams.OrientationIntent.RotateVector(FVector::ForwardVector).GetSafeNormal();
30 Записывает в OutMove.AngularVelocityDegrees значение UMovementUtils::ComputeAngularVelocityDegrees(InParams.PriorOrientation, IntendedFacingDir.ToOrientationRotator(), InParams.DeltaSeconds, InParams.TurningRate)
32 Возвращает OutMove
```

<a id="sym-271657"></a>

## UWaterMovementUtils::UpdateWaterSplineData

Plugins/Experimental/Mover/Source/Mover/Private/MoveLibrary/WaterMovementUtils.cpp, строка 35 · function

```
void UWaterMovementUtils::UpdateWaterSplineData(const FUpdateWaterSplineDataParams & UpdateWaterSplineDataParams,FWaterCheckResult & WaterCheckResult)
```

AST · строки 35–99

```
37 Если (WaterCheckResult.HitResult.Component.IsValid())
39   Если (AWaterBody* WaterBody = Cast<AWaterBody>(WaterCheckResult.HitResult.Component->GetOwner()))
41     Если (WaterBody->GetWaterBodyComponent())
43       Объявляет — const TValueOrError<FWaterBodyQueryResult, EWaterBodyQueryError> QueryResult = WaterBody->GetWaterBodyComponent()->TryQueryWaterInfoClosestToWorldLocation(UpdateWaterSplineDataParams.PlayerLocation, EWaterBodyQueryFlags::ComputeLocation | EWaterBodyQueryFlags::ComputeDepth | EWaterBodyQueryFlags::ComputeNormal | EWaterBodyQueryFlags::ComputeVelocity | EWaterBodyQueryFlags::ComputeImmersionDepth);
50       Если (!QueryResult.HasValue())
52         Завершает вызов без значения
55       Объявляет — const FWaterBodyQueryResult& Query = QueryResult.GetValue();
57       Объявляет — FWaterFlowSplineData& WaterSplineData = WaterCheckResult.WaterSplineData;
60       Записывает в WaterSplineData.ImmersionDepth значение Query.GetImmersionDepth()
62       Записывает в WaterSplineData.WaterPlaneLocation значение Query.GetWaterPlaneLocation()
63       Записывает в WaterSplineData.WaterPlaneNormal значение Query.GetWaterPlaneNormal()
66       Записывает в WaterSplineData.WaterDepth значение Query.GetWaterSurfaceDepth()
69       Записывает в WaterSplineData.RawWaterVelocity значение Query.GetVelocity()
72       Объявляет — const FVector2D DepthRange = FVector2D(UpdateWaterSplineDataParams.TargetImmersionDepth, UpdateWaterSplineDataParams.WaterVelocityDepthForMax);
73       Объявляет — const FVector2D VelocityMultiplierRange = FVector2D(UpdateWaterSplineDataParams.WaterVelocityMinMultiplier, 1.0f);
74       Записывает в WaterSplineData.WaterVelocityDepthMultiplier значение FMath::GetMappedRangeValueClamped(DepthRange, VelocityMultiplierRange, WaterSplineData.WaterDepth)
75       Записывает в WaterSplineData.WaterVelocity значение WaterSplineData.RawWaterVelocity * WaterSplineData.WaterVelocityDepthMultiplier
78       Объявляет — const FVector PlayerVelocity2D = FVector(UpdateWaterSplineDataParams.PlayerVelocity.X, UpdateWaterSplineDataParams.PlayerVelocity.Y, 0.f);
79       Объявляет — const FVector WaterVelocity2D = FVector(WaterSplineData.WaterVelocity.X, WaterSplineData.WaterVelocity.Y, 0.f);
80       Объявляет — const FVector WaterVelocityProjection = PlayerVelocity2D.IsNearlyZero(0.1f) ? WaterVelocity2D : WaterVelocity2D.ProjectOnToNormal(PlayerVelocity2D.GetSafeNormal2D());
81       Записывает в WaterSplineData.PlayerRelativeVelocityToWater значение PlayerVelocity2D - WaterVelocityProjection
84       Объявляет — const float CapsuleBottom = UpdateWaterSplineDataParams.PlayerLocation.Z - UpdateWaterSplineDataParams.CapsuleHalfHeight;
85       Объявляет — const float CapsuleTop = UpdateWaterSplineDataParams.PlayerLocation.Z + UpdateWaterSplineDataParams.CapsuleHalfHeight;
86       Записывает в WaterSplineData.WaterSurfaceLocation значение Query.GetWaterSurfaceLocation()
89       Записывает в WaterSplineData.WaterSurfaceOffset значение WaterSplineData.WaterSurfaceLocation - UpdateWaterSplineDataParams.PlayerLocation
92       Записывает в WaterSplineData.ImmersionPercent значение FMath::Clamp((WaterSplineData.WaterSurfaceLocation.Z - CapsuleBottom) / (CapsuleTop - CapsuleBottom), 0.f, 1.f)
95       Записывает в WaterSplineData.WaterSurfaceNormal значение Query.GetWaterSurfaceNormal()
```

<a id="sym-271658"></a>

## UBaseMovementMode::GetWorld

Plugins/Experimental/Mover/Source/Mover/Private/MovementMode.cpp, строка 17 · function

```
UWorld * UBaseMovementMode::GetWorld() const
```

AST · строки 17–27

```
19 Ветка препроцессора — #if WITH_EDITOR
21   Если (IsTemplate())
23     Возвращает nullptr
26 Возвращает GetOuter()->GetWorld()
```

<a id="sym-271659"></a>

## UBaseMovementMode::OnRegistered

Plugins/Experimental/Mover/Source/Mover/Private/MovementMode.cpp, строка 30 · function

```
void UBaseMovementMode::OnRegistered(const FName ModeName,const FMoverSimContext & SimContext)
```

AST · строки 30–45

```
32 Перебор — for (TObjectPtr<UBaseMovementModeTransition>& Transition : Transitions)
34   Если (Transition)
36     Вызывает Transition->OnRegistered()
38   Иначе
40     Вызывает UE_LOGF(LogMover, Error, "Invalid or missing transition object on mode of type %ls of component %ls for actor %ls", *GetPathNameSafe(this), *GetNameSafe(GetOuter()), *GetNameSafe(GetOutermost()))
44 Вызывает K2_OnRegistered(ModeName)
```

<a id="sym-271660"></a>

## UBaseMovementMode::OnUnregistered

Plugins/Experimental/Mover/Source/Mover/Private/MovementMode.cpp, строка 47 · function

```
void UBaseMovementMode::OnUnregistered(const FMoverSimContext & SimContext)
```

AST · строки 47–62

```
49 Перебор — for (TObjectPtr<UBaseMovementModeTransition>& Transition : Transitions)
51   Если (Transition)
53     Вызывает Transition->OnUnregistered()
55   Иначе
57     Вызывает UE_LOGF(LogMover, Error, "Invalid or missing transition object on mode of type %ls of component %ls for actor %ls", *GetPathNameSafe(this), *GetNameSafe(GetOuter()), *GetNameSafe(GetOutermost()))
61 Вызывает K2_OnUnregistered()
```

<a id="sym-271661"></a>

## UBaseMovementMode::Activate

Plugins/Experimental/Mover/Source/Mover/Private/MovementMode.cpp, строка 64 · function

```
void UBaseMovementMode::Activate(const FMoverEventContext & Context,FName PrevModeName,const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,FMoverSyncState * OutSyncState,FMoverAuxStateContext * OutAuxState)
```

AST · строки 64–70

```
66 Если (!bSupportsAsync)
68   Вызывает K2_OnActivated()
```

<a id="sym-271662"></a>

## UBaseMovementMode::Deactivate

Plugins/Experimental/Mover/Source/Mover/Private/MovementMode.cpp, строка 72 · function

```
void UBaseMovementMode::Deactivate(const FMoverEventContext & Context,FName NextModeName,const FMoverSimContext & SimContext)
```

AST · строки 72–78

```
74 Если (!bSupportsAsync)
76   Вызывает K2_OnDeactivated()
```

<a id="sym-271663"></a>

## UBaseMovementMode::Activate_External

Plugins/Experimental/Mover/Source/Mover/Private/MovementMode.cpp, строка 80 · function

```
void UBaseMovementMode::Activate_External(const FMoverEventContext & Context)
```

AST · строки 80–86

```
82 Если (bSupportsAsync)
84   Вызывает K2_OnActivated()
```

<a id="sym-271664"></a>

## UBaseMovementMode::Deactivate_External

Plugins/Experimental/Mover/Source/Mover/Private/MovementMode.cpp, строка 88 · function

```
void UBaseMovementMode::Deactivate_External(const FMoverEventContext & Context)
```

AST · строки 88–94

```
90 Если (bSupportsAsync)
92   Вызывает K2_OnDeactivated()
```

<a id="sym-271665"></a>

## UBaseMovementMode::GenerateMove_Implementation

Plugins/Experimental/Mover/Source/Mover/Private/MovementMode.cpp, строка 96 · function

```
void UBaseMovementMode::GenerateMove_Implementation(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

AST · строки 96–98

```
97 Пустое тело функции.
```

<a id="sym-271666"></a>

## UBaseMovementMode::SimulationTick_Implementation

Plugins/Experimental/Mover/Source/Mover/Private/MovementMode.cpp, строка 100 · function

```
void UBaseMovementMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

AST · строки 100–102

```
101 Пустое тело функции.
```

<a id="sym-271667"></a>

## UBaseMovementMode::K2_GetMoverComponent

Plugins/Experimental/Mover/Source/Mover/Private/MovementMode.cpp, строка 104 · function

```
UMoverComponent * UBaseMovementMode::K2_GetMoverComponent() const
```

AST · строки 104–107

```
106 Возвращает Cast<UMoverComponent>(GetOuter())
```

<a id="sym-271668"></a>

## UBaseMovementMode::IsDataValid

Plugins/Experimental/Mover/Source/Mover/Private/MovementMode.cpp, строка 110 · function

```
EDataValidationResult UBaseMovementMode::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 110–129

```
112 Объявляет — EDataValidationResult Result = EDataValidationResult::Valid;
113 Перебор — for (UBaseMovementModeTransition* Transition : Transitions)
115   Если (!IsValid(Transition))
117     Вызывает Context.AddError(FText::Format(LOCTEXT("InvalidTransitionOnModeError", "Invalid or missing transition object on mode of type {0}. Clean up the Transitions array."), FText::FromString(GetClass()->GetName())))
120     Записывает в Result значение EDataValidationResult::Invalid
122   Иначе
122     Если (Transition->IsDataValid(Context) == EDataValidationResult::Invalid)
124       Записывает в Result значение EDataValidationResult::Invalid
128 Возвращает Result
```

<a id="sym-271669"></a>

## UBaseMovementMode::HasGameplayTag

Plugins/Experimental/Mover/Source/Mover/Private/MovementMode.cpp, строка 133 · function

```
bool UBaseMovementMode::HasGameplayTag(FGameplayTag TagToFind,bool bExactMatch) const
```

AST · строки 133–141

```
135 Если (bExactMatch)
137   Возвращает GameplayTags.HasTagExact(TagToFind)
140 Возвращает GameplayTags.HasTag(TagToFind)
```

<a id="sym-271670"></a>

## UBaseMovementMode::GetGameplayTags

Plugins/Experimental/Mover/Source/Mover/Private/MovementMode.cpp, строка 143 · function

```
void UBaseMovementMode::GetGameplayTags(FGameplayTagContainer & InOutTags) const
```

Передаёт управление InOutTags.AppendTags с аргументами GameplayTags. Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает InOutTags.AppendTags(GameplayTags)
```

<a id="sym-271671"></a>

## UNullMovementMode::UNullMovementMode

Plugins/Experimental/Mover/Source/Mover/Private/MovementMode.cpp, строка 150 · function

```
UNullMovementMode::UNullMovementMode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 150–153

```
151 Инициализирует — : Super(ObjectInitializer)
152 Пустое тело функции.
```

<a id="sym-271672"></a>

## UNullMovementMode::SimulationTick_Implementation

Plugins/Experimental/Mover/Source/Mover/Private/MovementMode.cpp, строка 155 · function

```
void UNullMovementMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

AST · строки 155–157

```
156 Пустое тело функции.
```

<a id="sym-271673"></a>

## UMovementModeStateMachine::UMovementModeStateMachine

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 28 · function

```
UMovementModeStateMachine::UMovementModeStateMachine(const FObjectInitializer & ObjectInitializer)
```

AST · строки 28–31

```
29 Инициализирует — : Super(ObjectInitializer)
30 Пустое тело функции.
```

<a id="sym-271674"></a>

## UMovementModeStateMachine::BeginDestroy

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 33 · function

```
void UMovementModeStateMachine::BeginDestroy()
```

AST · строки 33–39

```
35 Записывает в QueuedModeTransition значение nullptr
36 Записывает в Simulation значение nullptr
38 Вызывает Super::BeginDestroy()
```

<a id="sym-271675"></a>

## UMovementModeStateMachine::RegisterMovementMode

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 41 · function

```
void UMovementModeStateMachine::RegisterMovementMode(FName ModeName,TObjectPtr<UBaseMovementMode> Mode,bool bIsDefaultMode)
```

AST · строки 41–55

```
46 Вызывает Modes.Add(ModeName, Mode)
48 Если (bIsDefaultMode)
51   Записывает в DefaultModeName значение ModeName
54 Вызывает Mode->OnRegistered(ModeName, GetSimContext())
```

<a id="sym-271676"></a>

## UMovementModeStateMachine::RegisterMovementMode

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 58 · function

```
void UMovementModeStateMachine::RegisterMovementMode(FName ModeName,TSubclassOf<UBaseMovementMode> ModeType,bool bIsDefaultMode)
```

AST · строки 58–63

```
61 Вызывает RegisterMovementMode(ModeName, NewObject<UBaseMovementMode>(GetOuter(), ModeType), bIsDefaultMode)
```

<a id="sym-271677"></a>

## UMovementModeStateMachine::UnregisterMovementMode

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 67 · function

```
void UMovementModeStateMachine::UnregisterMovementMode(FName ModeName)
```

AST · строки 67–75

```
69 Объявляет — TObjectPtr<UBaseMovementMode> ModeToUnregister;
71 Если (Modes.RemoveAndCopyValue(ModeName, ModeToUnregister) && ModeToUnregister)
73   Вызывает ModeToUnregister->OnUnregistered(GetSimContext())
```

<a id="sym-271678"></a>

## UMovementModeStateMachine::ClearAllMovementModes

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 77 · function

```
void UMovementModeStateMachine::ClearAllMovementModes()
```

AST · строки 77–107

```
79 Если (Modes.Contains(CurrentModeName))
81   Если (TObjectPtr<UBaseMovementMode> CurrentMode = Modes[CurrentModeName])
83     Если (IsValid(CurrentMode))
85       Объявляет — FMoverEventContext MoverEventContext;
86       Записывает в MoverEventContext.EventTimeMs значение CurrentBaseTimeStep.BaseSimTimeMs
87       Записывает в MoverEventContext.ServerFrame значение CurrentBaseTimeStep.ServerFrame
88       Записывает в MoverEventContext.bIsDuringResimulation значение false
89       Записывает в MoverEventContext.bIsCausedByRollback значение false
91       Вызывает CurrentMode->Deactivate(MoverEventContext, NAME_None, GetSimContext())
96 Перебор — for (TPair<FName, TObjectPtr<UBaseMovementMode>>& Element : Modes)
98   Если (IsValid(Element.Value))
100     Вызывает Element.Value->OnUnregistered(GetSimContext())
104 Вызывает Modes.Empty()
106 Вызывает ConstructDefaultModes()
```

<a id="sym-271679"></a>

## UMovementModeStateMachine::SetDefaultMode

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 109 · function

```
void UMovementModeStateMachine::SetDefaultMode(FName NewDefaultModeName)
```

AST · строки 109–114

```
111 Вызывает check(Modes.Contains(NewDefaultModeName))
113 Записывает в DefaultModeName значение NewDefaultModeName
```

<a id="sym-271680"></a>

## UMovementModeStateMachine::RegisterGlobalTransition

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 116 · function

```
void UMovementModeStateMachine::RegisterGlobalTransition(TObjectPtr<UBaseMovementModeTransition> Transition)
```

AST · строки 116–121

```
118 Вызывает GlobalTransitions.Add(Transition)
120 Вызывает Transition->OnRegistered()
```

<a id="sym-271681"></a>

## UMovementModeStateMachine::UnregisterGlobalTransition

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 123 · function

```
void UMovementModeStateMachine::UnregisterGlobalTransition(TObjectPtr<UBaseMovementModeTransition> Transition)
```

AST · строки 123–128

```
125 Вызывает Transition->OnUnregistered()
127 Вызывает GlobalTransitions.Remove(Transition)
```

<a id="sym-271682"></a>

## UMovementModeStateMachine::ClearAllGlobalTransitions

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 130 · function

```
void UMovementModeStateMachine::ClearAllGlobalTransitions()
```

AST · строки 130–141

```
132 Перебор — for (TObjectPtr<UBaseMovementModeTransition>& Transition : GlobalTransitions)
134   Если (IsValid(Transition))
136     Вызывает Transition->OnUnregistered()
140 Вызывает GlobalTransitions.Empty()
```

<a id="sym-271683"></a>

## UMovementModeStateMachine::SetSimulation

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 143 · function

```
void UMovementModeStateMachine::SetSimulation(UMoverSimulation & InSimulation)
```

AST · строки 143–146

```
145 Записывает в Simulation значение &InSimulation
```

<a id="sym-271684"></a>

## UMovementModeStateMachine::QueueNextMode

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 148 · function

```
void UMovementModeStateMachine::QueueNextMode(FName DesiredNextModeName,bool bShouldReenter)
```

Передаёт управление QueueNextModeInternal с аргументами DesiredNextModeName, bShouldReenter, /*bIsFromRollback*/ false. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает QueueNextModeInternal(DesiredNextModeName, bShouldReenter, /*bIsFromRollback*/ false)
```

<a id="sym-271685"></a>

## UMovementModeStateMachine::QueueNextModeInternal

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 153 · function

```
void UMovementModeStateMachine::QueueNextModeInternal(FName DesiredNextModeName,bool bShouldReenter,bool bIsFromRollback)
```

AST · строки 153–179

```
155 Если (DesiredNextModeName != NAME_None)
157   Объявляет — const FName NextModeName = QueuedModeTransition->GetNextModeName();
158   Объявляет — const bool bShouldNextModeReenter = QueuedModeTransition->ShouldReenter();
160   Если ((NextModeName != NAME_None) && (NextModeName != DesiredNextModeName || bShouldReenter != bShouldNextModeReenter))
163     Вызывает UE_LOGF(LogMover, Log, "%ls Overwriting of queued mode change (%ls, reenter: %i) with (%ls, reenter: %i)", *GetNameSafe(GetTypedOuter<AActor>()), *NextModeName.ToString(), bShouldNextModeReenter, *DesiredNextModeName.ToString(), bShouldReenter)
166   Если (Modes.Contains(DesiredNextModeName))
168     Вызывает QueuedModeTransition->SetNextMode(DesiredNextModeName, bShouldReenter, bIsFromRollback)
170   Иначе
172     Вызывает UE_LOGF(LogMover, Warning, "Attempted to queue an unregistered movement mode: %ls on owner %ls", *DesiredNextModeName.ToString(), *GetNameSafe(GetTypedOuter<AActor>()))
175 Иначе
177   Вызывает ClearQueuedMode()
```

<a id="sym-271686"></a>

## UMovementModeStateMachine::SetModeImmediately

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 182 · function

```
void UMovementModeStateMachine::SetModeImmediately(FName DesiredModeName,bool bShouldReenter)
```

Передаёт управление SetModeImmediatelyInternal с аргументами DesiredModeName, bShouldReenter, /*bIsFromRollback*/ false. Сам вызов записан как отдельная инструкция.

AST · строки 182–185

```
184 Вызывает SetModeImmediatelyInternal(DesiredModeName, bShouldReenter, /*bIsFromRollback*/ false)
```

<a id="sym-271687"></a>

## UMovementModeStateMachine::SetModeImmediatelyInternal

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 188 · function

```
void UMovementModeStateMachine::SetModeImmediatelyInternal(FName DesiredModeName,bool bShouldReenter,bool bIsFromRollback)
```

AST · строки 188–192

```
190 Вызывает QueueNextModeInternal(DesiredModeName, bShouldReenter, bIsFromRollback)
191 Вызывает AdvanceToNextMode()
```

<a id="sym-271688"></a>

## UMovementModeStateMachine::ClearQueuedMode

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 195 · function

```
void UMovementModeStateMachine::ClearQueuedMode()
```

Передаёт управление QueuedModeTransition->Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 195–198

```
197 Вызывает QueuedModeTransition->Clear()
```

<a id="sym-271689"></a>

## UMovementModeStateMachine::OnSimulationTick

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 201 · function

```
void UMovementModeStateMachine::OnSimulationTick(USceneComponent * UpdatedComponent,UPrimitiveComponent * UpdatedPrimitive,UMoverBlackboard * SimBlackboard,const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FMoverTickEndData & OutputState)
```

AST с фрагментами · строки 201–531

```
204 Объявляет — FMoverTimeStep SubTimeStep = TimeStep;
205 Записывает в CurrentBaseTimeStep значение TimeStep
207 Записывает в WorkingSimTickEndData значение &OutputState
208 Операция — ON_SCOPE_EXIT { WorkingSimTickEndData = nullptr; }
210 Записывает в WorkingSubstepStartData значение StartState
211 Объявляет — bool bIsWorkingStartStateReady = true;
213 Объявляет — UMoverComponent* MoverComp = CastChecked<UMoverComponent>(SimContext.SimulationOwner);
214 Вызывает check(MoverComp->MovementMixer)
218 Если (SimContext.Simulation)
220   Вызывает QueueInstantMovementEffects(SimContext.Simulation->ConsumeQueuedInstantMovementEffects())
222   Вызывает QueueLayeredMoves(SimContext.Simulation->ConsumeQueuedLayeredMoves())
224   Перебор — for (TSharedPtr<FLayeredMoveInstance>& MoveInstance : SimContext.Simulation->ConsumeQueuedLayeredMoveInstances())
226     Вызывает QueueActiveLayeredMove(MoveInstance)
230 Если (!QueuedModeTransition->IsSet())
232   Вызывает QueueNextMode(WorkingSubstepStartData.SyncState.MovementMode)
235 Вызывает AdvanceToNextMode()
237 Объявляет — int SubStepCount = 0;
238 Объявляет — const int32 MaxConsecutiveFullRefundedSubsteps = GetDefault<UMoverDeveloperSettings>()->MaxTimesToRefundSubstep;
239 Объявляет — int32 NumConsecutiveFullRefundedSubsteps = 0;
241 Объявляет — float TotalUsedMs = 0.0f;
242 Цикл с условием — while (TotalUsedMs < TimeStep.StepMs)
244   Если (!bIsWorkingStartStateReady)
246     Записывает в WorkingSubstepStartData.SyncState значение OutputState.SyncState
247     Записывает в WorkingSubstepStartData.AuxState значение OutputState.AuxState
248     Записывает в bIsWorkingStartStateReady значение true
251   Записывает в WorkingSubstepStartData.SyncState.MovementMode значение CurrentModeName
253   Объявляет — FMoverDefaultSyncState* OutputSyncState = &OutputState.SyncState.SyncStateCollection.FindOrAddMutableDataByType<FMoverDefaultSyncState>();
254   Записывает в OutputState.SyncState.MovementMode значение CurrentModeName
256   Вызывает OutputState.MovementEndState.ResetToDefaults()
258   Записывает в SubTimeStep.StepMs значение TimeStep.StepMs - TotalUsedMs
261   Вызывает FlushTagCancellationsToSyncState(WorkingSubstepStartData.SyncState)
264   Вызывает FlushQueuedMovesToGroup(TimeStep, WorkingSubstepStartData.SyncState.LayeredMoves)
265   Записывает в OutputState.SyncState.LayeredMoves значение WorkingSubstepStartData.SyncState.LayeredMoves
267   Вызывает ActivateQueuedMoves(WorkingSubstepStartData.SyncState.LayeredMoveInstances)
268   Вызывает WorkingSubstepStartData.SyncState.LayeredMoveInstances.PopulateMissingActiveMoveLogic(*MoverComp->GetRegisteredMoves())
269   Записывает в OutputState.SyncState.LayeredMoveInstances значение WorkingSubstepStartData.SyncState.LayeredMoveInstances
271   Вызывает FlushQueuedModifiersToGroup(WorkingSubstepStartData.SyncState.MovementModifiers)
272   Записывает в OutputState.SyncState.MovementModifiers значение WorkingSubstepStartData.SyncState.MovementModifiers
274   Объявляет — FApplyMovementEffectParams EffectParams;
275   Записывает в EffectParams.MoverComp значение MoverComp
276   Записывает в EffectParams.StartState значение &WorkingSubstepStartData
277   Записывает в EffectParams.TimeStep значение &SubTimeStep
278   Записывает в EffectParams.UpdatedComponent значение UpdatedComponent
279   Записывает в EffectParams.UpdatedPrimitive значение UpdatedPrimitive
281   Объявляет — bool bModeSetFromInstantEffect = false;
283   Если (ApplyInstantEffects(EffectParams, OutputState.SyncState))
285     Записывает в bModeSetFromInstantEffect значение UpdateWorkingStateFromSyncState(OutputState.SyncState)
288   Объявляет — FMovementModifierGroup& CurrentModifiers = OutputState.SyncState.MovementModifiers;
289   Вызывает FlushModifierCancellationsToGroup(CurrentModifiers)
290   Объявляет — TArray<TSharedPtr<FMovementModifierBase>> ActiveModifiers = CurrentModifiers.GenerateActiveModifiers(MoverComp, SubTimeStep, WorkingSubstepStartData.SyncState, WorkingSubstepStartData.AuxState);
292   Перебор — for (TSharedPtr<FMovementModifierBase> Modifier : ActiveModifiers)
294     Вызывает Modifier->OnPreMovement(MoverComp, SubTimeStep)
297   Объявляет — FLayeredMoveGroup& CurrentLayeredMoves = OutputState.SyncState.LayeredMoves;
298   Объявляет — FLayeredMoveInstanceGroup& CurrentActiveLayeredMoves = OutputState.SyncState.LayeredMoveInstances;
301   Объявляет — FProposedMove CombinedLayeredMove;
302   Записывает в CombinedLayeredMove.MixMode значение EMoveMixMode::AdditiveVelocity
303   Объявляет — bool bHasLayeredMoveContributions = false;
304   Вызывает MoverComp->MovementMixer->ResetMixerState()
306   Объявляет — TArray<TSharedPtr<FLayeredMoveBase>> ActiveMoves = CurrentLayeredMoves.GenerateActiveMoves(SubTimeStep, MoverComp, SimBlackboard);
307   Вызывает CurrentActiveLayeredMoves.FlushMoveArrays(SubTimeStep, SimBlackboard)
308   Записывает в bHasLayeredMoveContributions значение CurrentActiveLayeredMoves.GenerateMixedMove(WorkingSubstepStartData, SubTimeStep, *MoverComp->MovementMixer, SimBlackboard, CombinedLayeredMove)
313   Перебор — for (TSharedPtr<FLayeredMoveBase>& ActiveMove : ActiveMoves)
315     Объявляет — FProposedMove MoveStep;
316     Записывает в MoveStep.MixMode значение ActiveMove->MixMode
318     Если (ActiveMove->GenerateMove(WorkingSubstepStartData, SubTimeStep, MoverComp, SimBlackboard, MoveStep))
321       Если (ActiveMove->StartSimTimeMs < SubTimeStep.BaseSimTimeMs)
323         Записывает в MoveStep.PreferredMode значение NAME_None
327       Если (MoveStep.MixMode == EMoveMixMode::OverrideAll && ActiveMove->HasGameplayTag(Mover_AnimRootMotion, /*exact?*/false) && MoverComp->HasGameplayTagInState(WorkingSubstepStartData.SyncState, Mover_SkipVerticalAnimRootMotion, /*exact?*/false))
331         Записывает в MoveStep.MixMode значение EMoveMixMode::OverrideAllExceptVerticalVelocity
334       Записывает в bHasLayeredMoveContributions значение true
335       Вызывает MoverComp->MovementMixer->MixLayeredMove(*ActiveMove, MoveStep, CombinedLayeredMove)
340   Если (SimContext.Simulation)
342     Вызывает QueueInstantMovementEffects(SimContext.Simulation->ConsumeQueuedInstantMovementEffects())
346   Если (ApplyInstantEffects(EffectParams, OutputState.SyncState))
348     Записывает в bModeSetFromInstantEffect значение UpdateWorkingStateFromSyncState(OutputState.SyncState)
351   Если (bHasLayeredMoveContributions && !CombinedLayeredMove.PreferredMode.IsNone() && !bModeSetFromInstantEffect)
353     Вызывает SetModeImmediately(CombinedLayeredMove.PreferredMode)
354     Записывает в OutputState.SyncState.MovementMode значение CurrentModeName
358   Если (!CurrentModeName.IsNone() && Modes.Contains(CurrentModeName))
360     Объявляет — UBaseMovementMode* CurrentMode = Modes[CurrentModeName];
361     Объявляет — FProposedMove CombinedMove;
362     Объявляет — bool bHasModeMoveContribution = false;
364     Если (!MoverComponentCVars::SkipGenerateMoveIfOverridden || !(bHasLayeredMoveContributions && CombinedLayeredMove.MixMode == EMoveMixMode::OverrideAll))
367       Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_GenerateMoveFromMode)
368       Вызывает CurrentMode->GenerateMove(SimContext, WorkingSubstepStartData, SubTimeStep, OUT CombinedMove)
370       Записывает в bHasModeMoveContribution значение true
373     Если (bHasModeMoveContribution && bHasLayeredMoveContributions)
375       Вызывает MoverComp->MovementMixer->MixProposedMoves(CombinedLayeredMove, MoverComp->GetUpDirection(), CombinedMove)
377     Иначе
377       Если (bHasLayeredMoveContributions && !bHasModeMoveContribution)
379         Записывает в CombinedMove значение CombinedLayeredMove
383     Если (CurrentLayeredMoves.bApplyResidualVelocity)
385       Записывает в CombinedMove.LinearVelocity значение CurrentLayeredMoves.ResidualVelocity
387     Если (CurrentLayeredMoves.ResidualClamping >= 0.0f)
389       Записывает в CombinedMove.LinearVelocity значение CombinedMove.LinearVelocity.GetClampedToMaxSize(CurrentLayeredMoves.ResidualClamping)
391     Вызывает CurrentLayeredMoves.ResetResidualVelocity()
393     Вызывает MoverComp->ProcessGeneratedMovement.ExecuteIfBound(WorkingSubstepStartData, SubTimeStep, OUT CombinedMove)
397     Записывает в WorkingSimTickParams.SimContext значение SimContext
398     Записывает в WorkingSimTickParams.StartState значение WorkingSubstepStartData
399     Вызывает WorkingSimTickParams.MovingComps.SetFrom(MoverComp)
400     Записывает в WorkingSimTickParams.SimBlackboard значение SimBlackboard
401     Записывает в WorkingSimTickParams.TimeStep значение SubTimeStep
402     Записывает в WorkingSimTickParams.ProposedMove значение CombinedMove
405     Объявляет — FTransitionEvalResult EvalResult = FTransitionEvalResult::NoTransition;
406     Объявляет — TObjectPtr<UBaseMovementModeTransition> TransitionToTrigger;
408     Перебор — for (UBaseMovementModeTransition* Transition : CurrentMode->Transitions)
410       Если (IsValid(Transition) && ((SubStepCount == 0) || !Transition->bFirstSubStepOnly))
412         Записывает в EvalResult значение Transition->Evaluate(WorkingSimTickParams)
414         Если (!EvalResult.NextMode.IsNone())
416           Если (EvalResult.NextMode != CurrentModeName || Transition->bAllowModeReentry)
418             Записывает в TransitionToTrigger значение Transition
419             Выходит из ближайшего цикла или switch — break;
425     Если (TransitionToTrigger == nullptr)
427       Перебор — for (UBaseMovementModeTransition* Transition : GlobalTransitions)
429         Если (IsValid(Transition))
431           Записывает в EvalResult значение Transition->Evaluate(WorkingSimTickParams)
433           Если (!EvalResult.NextMode.IsNone())
435             Если (EvalResult.NextMode != CurrentModeName || Transition->bAllowModeReentry)
437               Записывает в TransitionToTrigger значение Transition
438               Выходит из ближайшего цикла или switch — break;
445     Если (TransitionToTrigger && !EvalResult.NextMode.IsNone())
447       Записывает в OutputState.MovementEndState.NextModeName значение EvalResult.NextMode
448       Записывает в OutputState.MovementEndState.RemainingMs значение WorkingSimTickParams.TimeStep.StepMs
449       Вызывает TransitionToTrigger->Trigger(WorkingSimTickParams)
451       Вызывает MoverComp->OnMovementTransitionTriggered.Broadcast(TransitionToTrigger)
453     Иначе
455       Вызывает CurrentMode->SimulationTick(WorkingSimTickParams, OutputState)
458     Записывает в OutputState.MovementEndState.RemainingMs значение FMath::Clamp(OutputState.MovementEndState.RemainingMs, 0.0f, SubTimeStep.StepMs)
462     Если (!QueuedModeTransition->IsSet())
464       Вызывает QueueNextMode(OutputState.MovementEndState.NextModeName)
468     Если (FMath::IsNearlyEqual(SubTimeStep.StepMs, OutputState.MovementEndState.RemainingMs, UE_KINDA_SMALL_NUMBER))
470       Операция — NumConsecutiveFullRefundedSubsteps++
472       Если (NumConsecutiveFullRefundedSubsteps >= MaxConsecutiveFullRefundedSubsteps)
474         Вызывает UE_LOGF(LogMover, Warning, "Movement mode %ls and %ls on %ls are stuck giving time back to each other. Overriding to advance to next substep.", *CurrentModeName.ToString(), *OutputState.MovementEndState.NextModeName.ToString(), *MoverComp->GetOwner()->GetName())
475         Обновляет TotalUsedMs операцией += с SubTimeStep.StepMs
478     Иначе
480       Записывает в NumConsecutiveFullRefundedSubsteps значение 0
487   Если (SimContext.Simulation)
489     Вызывает QueueInstantMovementEffects(SimContext.Simulation->ConsumeQueuedInstantMovementEffects())
492   Если (HasAnyInstantEffectsQueued())
494     Объявляет — FApplyMovementEffectParams EndSubStepEffectParams;
495     Записывает в EndSubStepEffectParams.MoverComp значение MoverComp
496     Записывает в EndSubStepEffectParams.StartState значение &WorkingSubstepStartData
497     Записывает в EndSubStepEffectParams.TimeStep значение &SubTimeStep
498     Записывает в EndSubStepEffectParams.UpdatedComponent значение UpdatedComponent
499     Записывает в EndSubStepEffectParams.UpdatedPrimitive значение UpdatedPrimitive
502     Если (ApplyInstantEffects(EndSubStepEffectParams, OutputState.SyncState))
504       Если (CurrentModeName != OutputState.SyncState.MovementMode)
506         Вызывает SetModeImmediately(OutputState.SyncState.MovementMode)
511   Объявляет — const float RemainingMs = FMath::Clamp(OutputState.MovementEndState.RemainingMs, 0.0f, SubTimeStep.StepMs);
512   Объявляет — const float SubstepUsedMs = (SubTimeStep.StepMs - RemainingMs);
513   Записывает в CurrentBaseTimeStep.BaseSimTimeMs значение SubTimeStep.BaseSimTimeMs + SubstepUsedMs
514   Обновляет TotalUsedMs операцией += с SubstepUsedMs
517   Вызывает AdvanceToNextMode()
518   Записывает в OutputState.SyncState.MovementMode значение CurrentModeName
520   Перебор — for (TSharedPtr<FMovementModifierBase> Modifier : ActiveModifiers)
522     Вызывает Modifier->OnPostMovement(MoverComp, SubTimeStep, OutputState.SyncState, OutputState.AuxState)
525   Обновляет SubTimeStep.BaseSimTimeMs операцией += с SubstepUsedMs
526   Записывает в SubTimeStep.StepMs значение RemainingMs
528   Записывает в bIsWorkingStartStateReady значение false
529   Операция — ++SubStepCount
```

<a id="sym-271690"></a>

## UMovementModeStateMachine::OnSimulationPreRollback

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 533 · function

```
void UMovementModeStateMachine::OnSimulationPreRollback(const FMoverSyncState * InvalidSyncState,const FMoverSyncState * SyncState,const FMoverAuxStateContext * InvalidAuxState,const FMoverAuxStateContext * AuxState,const FMoverTimeStep & NewBaseTimeStep)
```

AST · строки 533–537

```
535 Записывает в CurrentBaseTimeStep значение NewBaseTimeStep
536 Вызывает RollbackModifiers(InvalidSyncState, SyncState, InvalidAuxState, AuxState)
```

<a id="sym-271691"></a>

## UMovementModeStateMachine::OnSimulationRollback

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 539 · function

```
void UMovementModeStateMachine::OnSimulationRollback(const FMoverSyncState * SyncState,const FMoverAuxStateContext * AuxState,const FMoverTimeStep & NewBaseTimeStep)
```

AST · строки 539–561

```
541 Вызывает ClearQueuedMode()
543 Если (CurrentModeName != SyncState->MovementMode)
545   Вызывает SetModeImmediatelyInternal(SyncState->MovementMode, /*bShouldReenter*/ false, /*bIsFromRollback*/ true)
548 Вызывает RollBackQueuedLayeredMoves(NewBaseTimeStep)
551 Объявляет — UE::TRWScopeLock QueueLock(LayeredMoveQueueLock, SLT_Write);
552 Вызывает QueuedLayeredMoveInstances.Empty()
555 Вызывает RollBackQueuedInstantMovementEffects(NewBaseTimeStep)
558 Объявляет — UE::TRWScopeLock QueueLock(ModifiersQueueLock, SLT_Write);
559 Вызывает QueuedMovementModifiers.Empty()
```

<a id="sym-271692"></a>

## UMovementModeStateMachine::RollBackQueuedInstantMovementEffects

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 563 · function

```
void UMovementModeStateMachine::RollBackQueuedInstantMovementEffects(const FMoverTimeStep & NewBaseTimeStep)
```

AST · строки 563–580

```
565 Объявляет — UE::TRWScopeLock QueueLock(InstantEffectsQueueLock, SLT_Write);
567 Цикл — for (int EffectIndex = 0; EffectIndex < QueuedInstantEffects.Num();)
569   Объявляет — const FScheduledInstantMovementEffect& QueuedEffect = QueuedInstantEffects[EffectIndex];
571   Если (QueuedEffect.SchedulingInfo.ShouldRollBackAtTimeStep(NewBaseTimeStep))
573     Вызывает QueuedInstantEffects.RemoveAt(EffectIndex)
575   Иначе
577     Операция — EffectIndex++
```

<a id="sym-271693"></a>

## UMovementModeStateMachine::RollBackQueuedLayeredMoves

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 582 · function

```
void UMovementModeStateMachine::RollBackQueuedLayeredMoves(const FMoverTimeStep & NewBaseTimeStep)
```

AST · строки 582–599

```
584 Объявляет — UE::TRWScopeLock QueueLock(LayeredMoveQueueLock, SLT_Write);
586 Цикл — for (int MoveIndex = 0; MoveIndex < QueuedLayeredMoves.Num();)
588   Объявляет — const FScheduledLayeredMove& QueuedMove = QueuedLayeredMoves[MoveIndex];
590   Если (QueuedMove.SchedulingInfo.ShouldRollBackAtTimeStep(NewBaseTimeStep))
592     Вызывает QueuedLayeredMoves.RemoveAt(MoveIndex)
594   Иначе
596     Операция — MoveIndex++
```

<a id="sym-271694"></a>

## UMovementModeStateMachine::GetCurrentMode

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 601 · function

```
const UBaseMovementMode * UMovementModeStateMachine::GetCurrentMode() const
```

AST · строки 601–609

```
603 Если (CurrentModeName != NAME_None && Modes.Contains(CurrentModeName))
605   Возвращает Modes[CurrentModeName]
608 Возвращает nullptr
```

<a id="sym-271695"></a>

## UMovementModeStateMachine::GetQueuedModeName

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 611 · function

```
FName UMovementModeStateMachine::GetQueuedModeName() const
```

AST · строки 611–619

```
613 Если (QueuedModeTransition)
615   Возвращает QueuedModeTransition->GetNextModeName()
618 Возвращает NAME_None
```

<a id="sym-271696"></a>

## UMovementModeStateMachine::FindMovementMode

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 621 · function

```
const UBaseMovementMode * UMovementModeStateMachine::FindMovementMode(FName ModeName) const
```

AST · строки 621–629

```
623 Если (ModeName != NAME_None && Modes.Contains(ModeName))
625   Возвращает Modes[ModeName]
628 Возвращает nullptr
```

<a id="sym-271697"></a>

## UMovementModeStateMachine::QueueInstantMovementEffect

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 631 · function

```
void UMovementModeStateMachine::QueueInstantMovementEffect(const FScheduledInstantMovementEffect & ScheduledInstantMovementEffect)
```

AST · строки 631–635

```
633 Объявляет — UE::TRWScopeLock QueueLock(InstantEffectsQueueLock, SLT_Write);
634 Вызывает QueuedInstantEffects.Add(ScheduledInstantMovementEffect)
```

<a id="sym-271698"></a>

## UMovementModeStateMachine::QueueInstantMovementEffects

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 637 · function

```
void UMovementModeStateMachine::QueueInstantMovementEffects(const TArray<FScheduledInstantMovementEffect> & ScheduledInstantMovementEffects)
```

AST · строки 637–644

```
639 Объявляет — UE::TRWScopeLock QueueLock(InstantEffectsQueueLock, SLT_Write);
640 Перебор — for (const FScheduledInstantMovementEffect& ScheduledInstantMovementEffect : ScheduledInstantMovementEffects)
642   Вызывает QueuedInstantEffects.Add(ScheduledInstantMovementEffect)
```

<a id="sym-271699"></a>

## UMovementModeStateMachine::QueueInstantMovementEffect_Internal

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 646 · function

```
void UMovementModeStateMachine::QueueInstantMovementEffect_Internal(const FScheduledInstantMovementEffect & ScheduledInstantMovementEffect)
```

AST · строки 646–650

```
648 Вызывает ensure(!IsInGameThread())
649 Вызывает QueueInstantMovementEffect(ScheduledInstantMovementEffect)
```

<a id="sym-271700"></a>

## UMovementModeStateMachine::QueueLayeredMove

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 652 · function

```
void UMovementModeStateMachine::QueueLayeredMove(const FScheduledLayeredMove & ScheduledLayeredMove)
```

AST · строки 652–656

```
654 Объявляет — UE::TRWScopeLock QueueLock(LayeredMoveQueueLock, SLT_Write);
655 Вызывает QueuedLayeredMoves.Add(ScheduledLayeredMove)
```

<a id="sym-271701"></a>

## UMovementModeStateMachine::QueueLayeredMoves

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 658 · function

```
void UMovementModeStateMachine::QueueLayeredMoves(const TArray<FScheduledLayeredMove> & ScheduledLayeredMoves)
```

AST · строки 658–665

```
660 Объявляет — UE::TRWScopeLock QueueLock(LayeredMoveQueueLock, SLT_Write);
661 Перебор — for (const FScheduledLayeredMove& ScheduledLayeredMove : ScheduledLayeredMoves)
663   Вызывает QueuedLayeredMoves.Add(ScheduledLayeredMove)
```

<a id="sym-271702"></a>

## UMovementModeStateMachine::QueueLayeredMove_Internal

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 667 · function

```
void UMovementModeStateMachine::QueueLayeredMove_Internal(const FScheduledLayeredMove & ScheduledLayeredMove)
```

AST · строки 667–671

```
669 Вызывает ensure(!IsInGameThread())
670 Вызывает QueueLayeredMove(ScheduledLayeredMove)
```

<a id="sym-271703"></a>

## UMovementModeStateMachine::QueueActiveLayeredMove

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 673 · function

```
void UMovementModeStateMachine::QueueActiveLayeredMove(const TSharedPtr<FLayeredMoveInstance> & LayeredMove)
```

AST · строки 673–677

```
675 Объявляет — UE::TRWScopeLock QueueLock(LayeredMoveQueueLock, SLT_Write);
676 Вызывает QueuedLayeredMoveInstances.Add(LayeredMove)
```

<a id="sym-271704"></a>

## UMovementModeStateMachine::QueueMovementModifier

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 679 · function

```
FMovementModifierHandle UMovementModeStateMachine::QueueMovementModifier(TSharedPtr<FMovementModifierBase> Modifier)
```

AST · строки 679–692

```
681 Если (ensure(Modifier.IsValid()))
683   Объявляет — UE::TRWScopeLock QueueLock(ModifiersQueueLock, SLT_Write);
685   Вызывает QueuedMovementModifiers.Add(Modifier)
686   Вызывает Modifier->GenerateHandle()
688   Возвращает Modifier->GetHandle()
691 Возвращает 0
```

<a id="sym-271705"></a>

## UMovementModeStateMachine::CancelModifierFromHandle

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 694 · function

```
void UMovementModeStateMachine::CancelModifierFromHandle(FMovementModifierHandle ModifierHandle)
```

AST · строки 694–721

```
697 Объявляет — UE::TRWScopeLock QueueLock(ModifiersQueueLock, SLT_Write);
698 Вызывает QueuedMovementModifiers.RemoveAll([ModifierHandle, this] (const TSharedPtr<FMovementModifierBase>& Modifier) { if (Modifier.IsValid()) { if (Modifier->GetHandle() == ModifierHandle) { return true; } } else { return true; } return false; })
718 Объявляет — UE::TRWScopeLock QueueLock(ModifierCancelQueueLock, SLT_Write);
719 Вызывает ModifiersToCancel.Add(ModifierHandle)
```

<a id="sym-271706"></a>

## UMovementModeStateMachine::CancelModifierFromHandle::__anoncc6478a40102

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 700 · function

```
UMovementModeStateMachine::CancelModifierFromHandle::__anoncc6478a40102(const TSharedPtr<FMovementModifierBase>& Modifier)
```

Лямбда AST · строки 700–714

```
698 Захват лямбды — [ModifierHandle, this]
701 Если (Modifier.IsValid())
703   Если (Modifier->GetHandle() == ModifierHandle)
705     Возвращает true
708 Иначе
710   Возвращает true
713 Возвращает false
```

<a id="sym-271707"></a>

## UMovementModeStateMachine::FindQueuedModifier

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 723 · function

```
const FMovementModifierBase * UMovementModeStateMachine::FindQueuedModifier(FMovementModifierHandle ModifierHandle) const
```

AST · строки 723–734

```
725 Перебор — for (const TSharedPtr<FMovementModifierBase>& QueuedModifier : QueuedMovementModifiers)
727   Если (QueuedModifier->GetHandle() == ModifierHandle)
729     Возвращает QueuedModifier.Get()
733 Возвращает nullptr
```

<a id="sym-271708"></a>

## UMovementModeStateMachine::FindQueuedModifierByType

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 736 · function

```
const FMovementModifierBase * UMovementModeStateMachine::FindQueuedModifierByType(const UScriptStruct * ModifierType) const
```

AST · строки 736–747

```
738 Перебор — for (const TSharedPtr<FMovementModifierBase>& QueuedModifier : QueuedMovementModifiers)
740   Если (QueuedModifier->GetScriptStruct()->IsChildOf(ModifierType))
742     Возвращает QueuedModifier.Get()
746 Возвращает nullptr
```

<a id="sym-271709"></a>

## UMovementModeStateMachine::CancelFeaturesWithTag

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 749 · function

```
void UMovementModeStateMachine::CancelFeaturesWithTag(FGameplayTag TagToCancel,bool bRequireExactMatch)
```

AST · строки 749–783

```
753 Объявляет — UE::TRWScopeLock QueueLock(ModifiersQueueLock, SLT_Write);
754 Вызывает QueuedMovementModifiers.RemoveAll([TagToCancel, bRequireExactMatch] (const TSharedPtr<FMovementModifierBase>& Modifier) { return (Modifier.IsValid() && Modifier->HasGameplayTag(TagToCancel, bRequireExactMatch)); })
761 Объявляет — UE::TRWScopeLock QueueLock(LayeredMoveQueueLock, SLT_Write);
762 Вызывает QueuedLayeredMoves.RemoveAll([TagToCancel, bRequireExactMatch](const FScheduledLayeredMove& LayeredMove) { return (LayeredMove.Move.IsValid() && LayeredMove.Move->HasGameplayTag(TagToCancel, bRequireExactMatch)); })
769 Объявляет — UE::TRWScopeLock QueueLock(LayeredMoveQueueLock, SLT_Write);
770 Вызывает QueuedLayeredMoveInstances.RemoveAll([TagToCancel, bRequireExactMatch](const TSharedPtr<FLayeredMoveInstance>& LayeredMoveInstance) { return (LayeredMoveInstance.IsValid() && LayeredMoveInstance->HasGameplayTag(TagToCancel, bRequireExactMatch)); })
780 Объявляет — UE::TRWScopeLock QueueLock(ModifierCancelQueueLock, SLT_Write);
781 Вызывает TagCancellationRequests.Add(TPair<FGameplayTag, bool>(TagToCancel, bRequireExactMatch))
```

<a id="sym-271710"></a>

## UMovementModeStateMachine::CancelFeaturesWithTag::__anoncc6478a40202

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 755 · function

```
UMovementModeStateMachine::CancelFeaturesWithTag::__anoncc6478a40202(const TSharedPtr<FMovementModifierBase>& Modifier)
```

Лямбда AST · строки 755–757

```
754 Захват лямбды — [TagToCancel, bRequireExactMatch]
756 Возвращает (Modifier.IsValid() && Modifier->HasGameplayTag(TagToCancel, bRequireExactMatch))
```

<a id="sym-271711"></a>

## UMovementModeStateMachine::CancelFeaturesWithTag::__anoncc6478a40302

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 763 · function

```
UMovementModeStateMachine::CancelFeaturesWithTag::__anoncc6478a40302(const FScheduledLayeredMove& LayeredMove)
```

Лямбда AST · строки 763–765

```
762 Захват лямбды — [TagToCancel, bRequireExactMatch]
764 Возвращает (LayeredMove.Move.IsValid() && LayeredMove.Move->HasGameplayTag(TagToCancel, bRequireExactMatch))
```

<a id="sym-271712"></a>

## UMovementModeStateMachine::CancelFeaturesWithTag::__anoncc6478a40402

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 771 · function

```
UMovementModeStateMachine::CancelFeaturesWithTag::__anoncc6478a40402(const TSharedPtr<FLayeredMoveInstance>& LayeredMoveInstance)
```

Лямбда AST · строки 771–773

```
770 Захват лямбды — [TagToCancel, bRequireExactMatch]
772 Возвращает (LayeredMoveInstance.IsValid() && LayeredMoveInstance->HasGameplayTag(TagToCancel, bRequireExactMatch))
```

<a id="sym-271713"></a>

## UMovementModeStateMachine::HasFeaturesWithTag

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 785 · function

```
bool UMovementModeStateMachine::HasFeaturesWithTag(FGameplayTag TagToMatch,bool bRequireExactMatch) const
```

AST · строки 785–820

```
787 Объявляет — bool bResult = false;
791 Объявляет — UE::TRWScopeLock QueueLock(ModifiersQueueLock, SLT_ReadOnly);
792 Объявляет — const TSharedPtr<FMovementModifierBase>* FindResult = QueuedMovementModifiers.FindByPredicate([TagToMatch, bRequireExactMatch] (const TSharedPtr<FMovementModifierBase>& Modifier) { return (Modifier.IsValid() && Modifier->HasGameplayTag(TagToMatch, bRequireExactMatch)); });
796 Записывает в bResult значение FindResult != nullptr
799 Если (!bResult)
801   Объявляет — UE::TRWScopeLock QueueLock(LayeredMoveQueueLock, SLT_ReadOnly);
802   Объявляет — const FScheduledLayeredMove* FindResult = QueuedLayeredMoves.FindByPredicate([TagToMatch, bRequireExactMatch](const FScheduledLayeredMove& LayeredMove) { return (LayeredMove.Move.IsValid() && LayeredMove.Move->HasGameplayTag(TagToMatch, bRequireExactMatch)); });
806   Записывает в bResult значение FindResult != nullptr
809 Если (!bResult)
811   Объявляет — UE::TRWScopeLock QueueLock(LayeredMoveQueueLock, SLT_ReadOnly);
812   Объявляет — const TSharedPtr<FLayeredMoveInstance>* FindResult = QueuedLayeredMoveInstances.FindByPredicate([TagToMatch, bRequireExactMatch](const TSharedPtr<FLayeredMoveInstance>& LayeredMoveInstance) { return (LayeredMoveInstance.IsValid() && LayeredMoveInstance->HasGameplayTag(TagToMatch, bRequireExactMatch)); });
816   Записывает в bResult значение FindResult != nullptr
819 Возвращает bResult
```

<a id="sym-271714"></a>

## UMovementModeStateMachine::HasFeaturesWithTag::__anoncc6478a40502

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 793 · function

```
UMovementModeStateMachine::HasFeaturesWithTag::__anoncc6478a40502(const TSharedPtr<FMovementModifierBase>& Modifier)
```

Лямбда AST · строки 793–795

```
792 Захват лямбды — [TagToMatch, bRequireExactMatch]
794 Возвращает (Modifier.IsValid() && Modifier->HasGameplayTag(TagToMatch, bRequireExactMatch))
```

<a id="sym-271715"></a>

## UMovementModeStateMachine::HasFeaturesWithTag::__anoncc6478a40602

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 803 · function

```
UMovementModeStateMachine::HasFeaturesWithTag::__anoncc6478a40602(const FScheduledLayeredMove& LayeredMove)
```

Лямбда AST · строки 803–805

```
802 Захват лямбды — [TagToMatch, bRequireExactMatch]
804 Возвращает (LayeredMove.Move.IsValid() && LayeredMove.Move->HasGameplayTag(TagToMatch, bRequireExactMatch))
```

<a id="sym-271716"></a>

## UMovementModeStateMachine::HasFeaturesWithTag::__anoncc6478a40702

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 813 · function

```
UMovementModeStateMachine::HasFeaturesWithTag::__anoncc6478a40702(const TSharedPtr<FLayeredMoveInstance>& LayeredMoveInstance)
```

Лямбда AST · строки 813–815

```
812 Захват лямбды — [TagToMatch, bRequireExactMatch]
814 Возвращает (LayeredMoveInstance.IsValid() && LayeredMoveInstance->HasGameplayTag(TagToMatch, bRequireExactMatch))
```

<a id="sym-271717"></a>

## UMovementModeStateMachine::ConstructDefaultModes

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 823 · function

```
void UMovementModeStateMachine::ConstructDefaultModes()
```

AST · строки 823–831

```
825 Вызывает RegisterMovementMode(UNullMovementMode::NullModeName, UNullMovementMode::StaticClass(), true)
827 Записывает в DefaultModeName значение NAME_None
828 Записывает в CurrentModeName значение UNullMovementMode::NullModeName
830 Вызывает ClearQueuedMode()
```

<a id="sym-271718"></a>

## UMovementModeStateMachine::AdvanceToNextMode

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 833 · function

```
void UMovementModeStateMachine::AdvanceToNextMode()
```

AST · строки 833–893

```
835 Объявляет — const FName NextModeName = QueuedModeTransition->GetNextModeName();
836 Объявляет — const bool bShouldNextModeReenter = QueuedModeTransition->ShouldReenter();
837 Объявляет — const bool bIsCausedByRollback = QueuedModeTransition->IsCausedByRollback();
839 Вызывает ClearQueuedMode()
841 Если ((NextModeName != NAME_None && Modes.Contains(NextModeName)) && (CurrentModeName != NextModeName || bShouldNextModeReenter))
844   Вызывает UE_LOGF(LogMover, Verbose, "AdvanceToNextMode: %ls from %ls to %ls", *GetNameSafe(GetTypedOuter<AActor>()), *CurrentModeName.ToString(), *NextModeName.ToString())
847   Объявляет — const FName PreviousModeName = CurrentModeName;
848   Записывает в CurrentModeName значение NextModeName
850   Объявляет — FMoverEventContext MoverEventContext;
851   Записывает в MoverEventContext.EventTimeMs значение CurrentBaseTimeStep.BaseSimTimeMs
852   Записывает в MoverEventContext.ServerFrame значение CurrentBaseTimeStep.ServerFrame
853   Записывает в MoverEventContext.bIsDuringResimulation значение CurrentBaseTimeStep.bIsResimulating
854   Записывает в MoverEventContext.bIsCausedByRollback значение bIsCausedByRollback
856   Объявляет — FMoverSimContext SimContext = GetSimContext();
858   Если (PreviousModeName != NAME_None && Modes.Contains(PreviousModeName))
860     Вызывает Modes[PreviousModeName]->Deactivate(MoverEventContext, NextModeName, SimContext)
864   Объявляет — const UMoverComponent* MoverComp = CastChecked<UMoverComponent>(SimContext.SimulationOwner);
867   Если (Simulation)
869     Объявляет — FRollbackBlackboardSimWrapper RollbackBlackboard = Simulation->GetRollbackBlackboardSimWrapper();
871     Объявляет — FMovementModeChangeRecord ModeChangeRecord;
872     Записывает в ModeChangeRecord.ModeName значение CurrentModeName
873     Записывает в ModeChangeRecord.PrevModeName значение PreviousModeName
874     Записывает в ModeChangeRecord.Frame значение CurrentBaseTimeStep.ServerFrame
875     Записывает в ModeChangeRecord.SimTimeMs значение CurrentBaseTimeStep.BaseSimTimeMs
877     Вызывает RollbackBlackboard.TrySet(CommonBlackboard::LastModeChangeRecord, ModeChangeRecord)
880   Объявляет — FMoverSyncState* InProgressSyncState = nullptr;
881   Объявляет — FMoverAuxStateContext* InProgressAuxState = nullptr;
883   Если (WorkingSimTickEndData)
885     Записывает в InProgressSyncState значение &WorkingSimTickEndData->SyncState
886     Записывает в InProgressAuxState значение &WorkingSimTickEndData->AuxState
889   Вызывает Modes[CurrentModeName]->Activate(MoverEventContext, PreviousModeName, SimContext, WorkingSimTickParams.StartState, InProgressSyncState, InProgressAuxState)
891   Вызывает MoverComp->OnMovementModeChanged.Broadcast(PreviousModeName, NextModeName)
```

<a id="sym-271719"></a>

## UMovementModeStateMachine::FlushQueuedMovesToGroup

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 895 · function

```
void UMovementModeStateMachine::FlushQueuedMovesToGroup(const FMoverTimeStep & TimeStep,FLayeredMoveGroup & Group)
```

AST · строки 895–923

```
897 Объявляет — UE::TRWScopeLock QueueLock(LayeredMoveQueueLock, SLT_Write);
899 Цикл — for (int MoveIndex = 0; MoveIndex < QueuedLayeredMoves.Num(); )
901   Объявляет — const FScheduledLayeredMove& QueuedMove = QueuedLayeredMoves[MoveIndex];
902   Объявляет — bool bShouldFlushMove = false;
903   Если (QueuedMove.SchedulingInfo.bIsFixedDt)
905     Записывает в bShouldFlushMove значение QueuedMove.SchedulingInfo.ShouldExecuteAtFrame(TimeStep.ServerFrame)
907   Иначе
909     Объявляет — double MaxServerTimeMsThisFrame = TimeStep.BaseSimTimeMs + TimeStep.StepMs;
910     Записывает в bShouldFlushMove значение QueuedMove.SchedulingInfo.ShouldExecuteAtTimeMs(MaxServerTimeMsThisFrame)
912   Если (bShouldFlushMove)
915     Вызывает Group.QueueLayeredMove(QueuedMove.Move)
916     Вызывает QueuedLayeredMoves.RemoveAt(MoveIndex)
918   Иначе
920     Операция — MoveIndex++
```

<a id="sym-271720"></a>

## UMovementModeStateMachine::ActivateQueuedMoves

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 925 · function

```
void UMovementModeStateMachine::ActivateQueuedMoves(FLayeredMoveInstanceGroup & Group)
```

AST · строки 925–938

```
927 Объявляет — UE::TRWScopeLock QueueLock(LayeredMoveQueueLock, SLT_Write);
929 Если (!QueuedLayeredMoveInstances.IsEmpty())
931   Перебор — for (TSharedPtr<FLayeredMoveInstance>& QueuedMove : QueuedLayeredMoveInstances)
933     Вызывает Group.QueueLayeredMove(QueuedMove)
936   Вызывает QueuedLayeredMoveInstances.Empty()
```

<a id="sym-271721"></a>

## UMovementModeStateMachine::FlushQueuedModifiersToGroup

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 940 · function

```
void UMovementModeStateMachine::FlushQueuedModifiersToGroup(FMovementModifierGroup & ModifierGroup)
```

AST · строки 940–953

```
942 Объявляет — UE::TRWScopeLock QueueLock(ModifiersQueueLock, SLT_Write);
944 Если (!QueuedMovementModifiers.IsEmpty())
946   Перебор — for (TSharedPtr<FMovementModifierBase>& QueuedModifier : QueuedMovementModifiers)
948     Вызывает ModifierGroup.QueueMovementModifier(QueuedModifier)
951   Вызывает QueuedMovementModifiers.Empty()
```

<a id="sym-271722"></a>

## UMovementModeStateMachine::FlushModifierCancellationsToGroup

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 955 · function

```
void UMovementModeStateMachine::FlushModifierCancellationsToGroup(FMovementModifierGroup & ActiveModifierGroup)
```

AST · строки 955–965

```
957 Объявляет — UE::TRWScopeLock QueueLock(ModifierCancelQueueLock, SLT_Write);
959 Перебор — for (FMovementModifierHandle HandleToCancel : ModifiersToCancel)
961   Вызывает ActiveModifierGroup.CancelModifierFromHandle(HandleToCancel)
964 Вызывает ModifiersToCancel.Empty()
```

<a id="sym-271723"></a>

## UMovementModeStateMachine::FlushTagCancellationsToSyncState

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 967 · function

```
void UMovementModeStateMachine::FlushTagCancellationsToSyncState(FMoverSyncState & SyncState)
```

AST · строки 967–979

```
969 Объявляет — UE::TRWScopeLock QueueLock(TagCancellationRequestsLock, SLT_Write);
971 Перебор — for (TPair<FGameplayTag, bool> TagCancelRequest : TagCancellationRequests)
973   Вызывает SyncState.MovementModifiers.CancelModifiersByTag(TagCancelRequest.Key, TagCancelRequest.Value)
974   Вызывает SyncState.LayeredMoves.CancelMovesByTag(TagCancelRequest.Key, TagCancelRequest.Value)
975   Вызывает SyncState.LayeredMoveInstances.CancelMovesByTag(TagCancelRequest.Key, TagCancelRequest.Value)
978 Вызывает TagCancellationRequests.Empty()
```

<a id="sym-271724"></a>

## UMovementModeStateMachine::RollbackModifiers

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 981 · function

```
void UMovementModeStateMachine::RollbackModifiers(const FMoverSyncState * InvalidSyncState,const FMoverSyncState * SyncState,const FMoverAuxStateContext * InvalidAuxState,const FMoverAuxStateContext * AuxState)
```

AST · строки 981–1032

```
984 Объявляет — UE::TRWScopeLock QueueLock(ModifiersQueueLock, SLT_Write);
985 Вызывает QueuedMovementModifiers.Empty()
988 Если (UMoverComponent* MoverComp = Simulation ? Simulation->GetTypedOuter<UMoverComponent>() : nullptr)
990   Цикл — for (auto ModifierFromRollbackIt = SyncState->MovementModifiers.GetActiveModifiersIterator(); ModifierFromRollbackIt; ++ModifierFromRollbackIt)
992     Объявляет — bool bContainsModifier = false;
993     Цикл — for (auto ModifierFromCacheIt = InvalidSyncState->MovementModifiers.GetActiveModifiersIterator(); ModifierFromCacheIt; ++ModifierFromCacheIt)
995       Если (ModifierFromRollbackIt->Get()->Matches(ModifierFromCacheIt->Get()))
997         Записывает в bContainsModifier значение true
1000         Вызывает ModifierFromRollbackIt->Get()->OverwriteHandleIfInvalid(ModifierFromCacheIt->Get()->GetHandle())
1002         Выходит из ближайшего цикла или switch — break;
1006     Если (!bContainsModifier)
1008       Вызывает UE_LOGF(LogMover, Log, "Modifier(%ls) was started on %ls after a rollback.", *ModifierFromRollbackIt->Get()->ToSimpleString(), *GetNameSafe(MoverComp->GetOwner()))
1009       Вызывает ModifierFromRollbackIt->Get()->OnStart(MoverComp, MoverComp->GetLastTimeStep(), *SyncState, *AuxState)
1013   Цикл — for (auto ModifierFromCacheIt = InvalidSyncState->MovementModifiers.GetActiveModifiersIterator(); ModifierFromCacheIt; ++ModifierFromCacheIt)
1015     Объявляет — bool bContainsModifier = false;
1016     Цикл — for (auto ModifierFromRollbackIt = SyncState->MovementModifiers.GetActiveModifiersIterator(); ModifierFromRollbackIt; ++ModifierFromRollbackIt)
1018       Если (ModifierFromRollbackIt->Get()->Matches(ModifierFromCacheIt->Get()))
1020         Записывает в bContainsModifier значение true
1021         Выходит из ближайшего цикла или switch — break;
1025     Если (!bContainsModifier)
1027       Вызывает UE_LOGF(LogMover, Log, "Modifier(%ls) was ended on %ls after a rollback.", *ModifierFromCacheIt->Get()->ToSimpleString(), *GetNameSafe(MoverComp->GetOwner()))
1028       Вызывает ModifierFromCacheIt->Get()->OnEnd(MoverComp, MoverComp->GetLastTimeStep(), *SyncState, *AuxState)
```

<a id="sym-271725"></a>

## UMovementModeStateMachine::HasAnyInstantEffectsQueued

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 1034 · function

```
bool UMovementModeStateMachine::HasAnyInstantEffectsQueued() const
```

AST · строки 1034–1039

```
1036 Объявляет — UE::TRWScopeLock QueueLock(InstantEffectsQueueLock, SLT_ReadOnly);
1038 Возвращает !QueuedInstantEffects.IsEmpty()
```

<a id="sym-271726"></a>

## UMovementModeStateMachine::ApplyInstantEffects

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 1041 · function

```
bool UMovementModeStateMachine::ApplyInstantEffects(FApplyMovementEffectParams & ApplyEffectParams,FMoverSyncState & OutputState)
```

AST · строки 1041–1074

```
1043 Объявляет — bool bInstantMovementEffectApplied = false;
1045 Объявляет — UE::TRWScopeLock QueueLock(InstantEffectsQueueLock, SLT_Write);
1047 Цикл — for (int EffectIndex = 0; EffectIndex < QueuedInstantEffects.Num(); )
1049   Объявляет — const FScheduledInstantMovementEffect& QueuedEffect = QueuedInstantEffects[EffectIndex];
1050   Объявляет — bool bShouldApplyEffect = false;
1051   Если (QueuedEffect.SchedulingInfo.bIsFixedDt)
1053     Записывает в bShouldApplyEffect значение QueuedEffect.SchedulingInfo.ShouldExecuteAtFrame(ApplyEffectParams.TimeStep->ServerFrame)
1055   Иначе
1057     Объявляет — double MaxServerTimeMsThisFrame = ApplyEffectParams.TimeStep->BaseSimTimeMs + ApplyEffectParams.TimeStep->StepMs;
1058     Записывает в bShouldApplyEffect значение QueuedEffect.SchedulingInfo.ShouldExecuteAtTimeMs(MaxServerTimeMsThisFrame)
1060   Если (bShouldApplyEffect)
1062     Обновляет bInstantMovementEffectApplied операцией |= с QueuedEffect.Effect->ApplyMovementEffect(ApplyEffectParams, OutputState)
1063     Вызывает QueuedInstantEffects.RemoveAt(EffectIndex)
1064     Вызывает ProcessEvents(ApplyEffectParams.OutputEvents)
1065     Вызывает ApplyEffectParams.OutputEvents.Empty()
1067   Иначе
1069     Операция — EffectIndex++
1073 Возвращает bInstantMovementEffectApplied
```

<a id="sym-271727"></a>

## UMovementModeStateMachine::UpdateWorkingStateFromSyncState

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 1076 · function

```
bool UMovementModeStateMachine::UpdateWorkingStateFromSyncState(FMoverSyncState & OutputState)
```

AST · строки 1076–1097

```
1078 Объявляет — bool bModeSetFromInstantEffect = false;
1081 Цикл — for (auto SyncDataIt = OutputState.SyncStateCollection.GetCollectionDataIterator(); SyncDataIt; ++SyncDataIt)
1083   Если (SyncDataIt->Get())
1085     Вызывает WorkingSubstepStartData.SyncState.SyncStateCollection.AddDataByCopy(SyncDataIt->Get())
1089 Если (CurrentModeName != OutputState.MovementMode)
1091   Записывает в bModeSetFromInstantEffect значение true
1092   Вызывает SetModeImmediately(OutputState.MovementMode)
1093   Записывает в WorkingSubstepStartData.SyncState.MovementMode значение CurrentModeName
1096 Возвращает bModeSetFromInstantEffect
```

<a id="sym-271728"></a>

## UMovementModeStateMachine::ProcessEvents

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 1100 · function

```
void UMovementModeStateMachine::ProcessEvents(const TArray<TSharedPtr<FMoverSimulationEventData>> & InEvents)
```

AST · строки 1100–1117

```
1102 Объявляет — FMoverSimContext SimContext = GetSimContext();
1103 Объявляет — UMoverComponent* MoverComp = CastChecked<UMoverComponent>(SimContext.SimulationOwner);
1105 Перебор — for (TSharedPtr<FMoverSimulationEventData> Event : InEvents)
1107   Если (const FMoverSimulationEventData* EventData = Event.Get())
1109     Вызывает ProcessSimulationEvent(*EventData)
1111     Ветка препроцессора — #if !UE_BUILD_SHIPPING
1112       Вызывает ensureMsgf(IsInGameThread(), TEXT("Dispatching an event to the mover component from outside the game thread, this is not thread safe"))
1114     Вызывает MoverComp->DispatchSimulationEvent(*EventData)
```

<a id="sym-271729"></a>

## UMovementModeStateMachine::ProcessSimulationEvent

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 1119 · function

```
void UMovementModeStateMachine::ProcessSimulationEvent(const FMoverSimulationEventData & EventData)
```

AST · строки 1119–1121

```
1120 Пустое тело функции.
```

<a id="sym-271730"></a>

## UMovementModeStateMachine::GetSimContext

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 1124 · function

```
FMoverSimContext UMovementModeStateMachine::GetSimContext() const
```

AST · строки 1124–1136

```
1126 Объявляет — FMoverSimContext SimContext;
1128 Если (Simulation)
1130   Записывает в SimContext.Simulation значение Simulation
1131   Записывает в SimContext.Blackboard значение Simulation->GetRollbackBlackboardSimWrapper()
1132   Записывает в SimContext.SimulationOwner значение CastChecked<UMoverComponent>(Simulation->GetOuter())
1135 Возвращает SimContext
```

<a id="sym-271731"></a>

## UMovementModeStateMachine::PostInitProperties

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeStateMachine.cpp, строка 1138 · function

```
void UMovementModeStateMachine::PostInitProperties()
```

AST · строки 1138–1146

```
1140 Вызывает Super::PostInitProperties()
1142 Если (!HasAnyFlags(RF_ClassDefaultObject))
1144   Записывает в QueuedModeTransition значение NewObject<UImmediateMovementModeTransition>(this, TEXT("QueuedModeTransition"), RF_Transient)
```

<a id="sym-271732"></a>

## UBaseMovementModeTransition::GetWorld

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeTransition.cpp, строка 14 · function

```
UWorld * UBaseMovementModeTransition::GetWorld() const
```

AST · строки 14–21

```
16 Если (UMoverComponent* MoverComponent = GetMoverComponent())
18   Возвращает MoverComponent->GetWorld()
20 Возвращает nullptr
```

<a id="sym-271733"></a>

## UBaseMovementModeTransition::OnRegistered

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeTransition.cpp, строка 23 · function

```
void UBaseMovementModeTransition::OnRegistered()
```

Передаёт управление K2_OnRegistered без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает K2_OnRegistered()
```

<a id="sym-271734"></a>

## UBaseMovementModeTransition::OnUnregistered

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeTransition.cpp, строка 28 · function

```
void UBaseMovementModeTransition::OnUnregistered()
```

Передаёт управление K2_OnUnregistered без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает K2_OnUnregistered()
```

<a id="sym-271735"></a>

## UBaseMovementModeTransition::K2_GetMoverComponent

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeTransition.cpp, строка 33 · function

```
UMoverComponent * UBaseMovementModeTransition::K2_GetMoverComponent() const
```

AST · строки 33–37

```
36 Возвращает GetTypedOuter<UMoverComponent>()
```

<a id="sym-271736"></a>

## UBaseMovementModeTransition::Evaluate_Implementation

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeTransition.cpp, строка 39 · function

```
FTransitionEvalResult UBaseMovementModeTransition::Evaluate_Implementation(const FSimulationTickParams & Params) const
```

AST · строки 39–42

```
41 Возвращает FTransitionEvalResult::NoTransition
```

<a id="sym-271737"></a>

## UBaseMovementModeTransition::Trigger_Implementation

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeTransition.cpp, строка 44 · function

```
void UBaseMovementModeTransition::Trigger_Implementation(const FSimulationTickParams & Params)
```

AST · строки 44–46

```
45 Пустое тело функции.
```

<a id="sym-271738"></a>

## UBaseMovementModeTransition::IsDataValid

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeTransition.cpp, строка 49 · function

```
EDataValidationResult UBaseMovementModeTransition::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 49–52

```
51 Возвращает EDataValidationResult::Valid
```

<a id="sym-271739"></a>

## UImmediateMovementModeTransition::UImmediateMovementModeTransition

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeTransition.cpp, строка 55 · function

```
UImmediateMovementModeTransition::UImmediateMovementModeTransition(const FObjectInitializer & ObjectInitializer)
```

AST · строки 55–59

```
56 Инициализирует — : Super(ObjectInitializer)
58 Вызывает Clear()
```

<a id="sym-271740"></a>

## UImmediateMovementModeTransition::Evaluate_Implementation

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeTransition.cpp, строка 61 · function

```
FTransitionEvalResult UImmediateMovementModeTransition::Evaluate_Implementation(const FSimulationTickParams & Params) const
```

AST · строки 61–76

```
63 Если (NextMode != NAME_None)
65   Если (bAllowModeReentry)
67     Возвращает FTransitionEvalResult(NextMode)
69   Иначе
69     Если (NextMode != Params.StartState.SyncState.MovementMode)
71       Возвращает FTransitionEvalResult(NextMode)
75 Возвращает FTransitionEvalResult::NoTransition
```

<a id="sym-271741"></a>

## UImmediateMovementModeTransition::Trigger_Implementation

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeTransition.cpp, строка 78 · function

```
void UImmediateMovementModeTransition::Trigger_Implementation(const FSimulationTickParams & Params)
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает Clear()
```

<a id="sym-271742"></a>

## UImmediateMovementModeTransition::SetNextMode

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeTransition.cpp, строка 83 · function

```
void UImmediateMovementModeTransition::SetNextMode(FName DesiredModeName,bool bShouldReenter,bool bIsFromRollback)
```

AST · строки 83–88

```
85 Записывает в NextMode значение DesiredModeName
86 Записывает в bAllowModeReentry значение bShouldReenter
87 Записывает в bIsCausedByRollback значение bIsFromRollback
```

<a id="sym-271743"></a>

## UImmediateMovementModeTransition::Clear

Plugins/Experimental/Mover/Source/Mover/Private/MovementModeTransition.cpp, строка 90 · function

```
void UImmediateMovementModeTransition::Clear()
```

AST · строки 90–95

```
92 Записывает в NextMode значение NAME_None
93 Записывает в bAllowModeReentry значение false
94 Записывает в bIsCausedByRollback значение false
```

<a id="sym-271744"></a>

## FMovementModifierHandle::GenerateHandle

Plugins/Experimental/Mover/Source/Mover/Private/MovementModifier.cpp, строка 11 · function

```
void FMovementModifierHandle::GenerateHandle()
```

AST · строки 11–23

```
13 Объявляет — static MODIFIER_HANDLE_TYPE LocalModifierIDGenerator = 0;
14 Объявляет — MODIFIER_HANDLE_TYPE LocalID = ++LocalModifierIDGenerator;
17 Если (LocalID == 0)
19   Записывает в LocalID значение ++LocalModifierIDGenerator
22 Записывает в Handle значение LocalID
```

<a id="sym-271745"></a>

## FMovementModifierBase::FMovementModifierBase

Plugins/Experimental/Mover/Source/Mover/Private/MovementModifier.cpp, строка 25 · function

```
FMovementModifierBase::FMovementModifierBase()
```

AST · строки 25–29

```
26 Инициализирует — : DurationMs(-1) , StartSimTimeMs(MovementModifier_InvalidTime)
28 Пустое тело функции.
```

<a id="sym-271746"></a>

## FMovementModifierBase::StartModifier

Plugins/Experimental/Mover/Source/Mover/Private/MovementModifier.cpp, строка 31 · function

```
void FMovementModifierBase::StartModifier(UMoverComponent * MoverComp,const FMoverTimeStep & TimeStep,const FMoverSyncState & SyncState,const FMoverAuxStateContext & AuxState)
```

AST · строки 31–35

```
33 Записывает в StartSimTimeMs значение TimeStep.BaseSimTimeMs
34 Вызывает OnStart(MoverComp, TimeStep, SyncState, AuxState)
```

<a id="sym-271747"></a>

## FMovementModifierBase::EndModifier

Plugins/Experimental/Mover/Source/Mover/Private/MovementModifier.cpp, строка 37 · function

```
void FMovementModifierBase::EndModifier(UMoverComponent * MoverComp,const FMoverTimeStep & TimeStep,const FMoverSyncState & SyncState,const FMoverAuxStateContext & AuxState)
```

Передаёт управление OnEnd с аргументами MoverComp, TimeStep, SyncState, AuxState. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает OnEnd(MoverComp, TimeStep, SyncState, AuxState)
```

<a id="sym-271748"></a>

## FMovementModifierBase::StartModifier_Async

Plugins/Experimental/Mover/Source/Mover/Private/MovementModifier.cpp, строка 42 · function

```
void FMovementModifierBase::StartModifier_Async(const FMovementModifierParams_Async & Params)
```

AST · строки 42–47

```
44 Вызывает check(Params.TimeStep)
45 Записывает в StartSimTimeMs значение Params.TimeStep->BaseSimTimeMs
46 Вызывает OnStart_Async(Params)
```

<a id="sym-271749"></a>

## FMovementModifierBase::EndModifier_Async

Plugins/Experimental/Mover/Source/Mover/Private/MovementModifier.cpp, строка 49 · function

```
void FMovementModifierBase::EndModifier_Async(const FMovementModifierParams_Async & Params)
```

Передаёт управление OnEnd_Async с аргументами Params. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает OnEnd_Async(Params)
```

<a id="sym-271750"></a>

## FMovementModifierBase::IsFinished

Plugins/Experimental/Mover/Source/Mover/Private/MovementModifier.cpp, строка 54 · function

```
bool FMovementModifierBase::IsFinished(double CurrentSimTimeMs) const
```

AST · строки 54–61

```
56 Объявляет — const bool bHasStarted = (StartSimTimeMs >= 0.f);
57 Объявляет — const bool bTimeExpired = bHasStarted && (DurationMs > 0.f) && (StartSimTimeMs + DurationMs <= CurrentSimTimeMs);
58 Объявляет — const bool bDidTickOnceAndExpire = bHasStarted && (DurationMs == 0.f);
60 Возвращает bTimeExpired || bDidTickOnceAndExpire
```

<a id="sym-271751"></a>

## FMovementModifierBase::Clone

Plugins/Experimental/Mover/Source/Mover/Private/MovementModifier.cpp, строка 63 · function

```
FMovementModifierBase * FMovementModifierBase::Clone() const
```

AST · строки 63–68

```
66 Вызывает checkf(false, TEXT("FMovementModifierBase::Clone() being called erroneously from %s. A FMovementModifierBase should never be queued directly and Clone should always be overridden in child structs!"), *GetNameSafe(GetScriptStruct()))
67 Возвращает nullptr
```

<a id="sym-271752"></a>

## FMovementModifierBase::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Private/MovementModifier.cpp, строка 70 · function

```
void FMovementModifierBase::NetSerialize(FArchive & Ar)
```

AST · строки 70–74

```
72 Операция — Ar << DurationMs
73 Операция — Ar << StartSimTimeMs
```

<a id="sym-271753"></a>

## FMovementModifierBase::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Private/MovementModifier.cpp, строка 76 · function

```
UScriptStruct * FMovementModifierBase::GetScriptStruct() const
```

Возвращает результат FMovementModifierBase::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает FMovementModifierBase::StaticStruct()
```

<a id="sym-271754"></a>

## FMovementModifierBase::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Private/MovementModifier.cpp, строка 81 · function

```
FString FMovementModifierBase::ToSimpleString() const
```

AST · строки 81–84

```
83 Возвращает GetScriptStruct()->GetName()
```

<a id="sym-271755"></a>

## FMovementModifierBase::Matches

Plugins/Experimental/Mover/Source/Mover/Private/MovementModifier.cpp, строка 86 · function

```
bool FMovementModifierBase::Matches(const FMovementModifierBase * Other) const
```

AST · строки 86–90

```
89 Возвращает Other != nullptr && GetScriptStruct() == Other->GetScriptStruct()
```

<a id="sym-271756"></a>

## FMovementModifierBase::GetHandle

Plugins/Experimental/Mover/Source/Mover/Private/MovementModifier.cpp, строка 92 · function

```
FMovementModifierHandle FMovementModifierBase::GetHandle() const
```

AST · строки 92–95

```
94 Возвращает LocalModifierHandle
```

<a id="sym-271757"></a>

## FMovementModifierBase::GenerateHandle

Plugins/Experimental/Mover/Source/Mover/Private/MovementModifier.cpp, строка 97 · function

```
void FMovementModifierBase::GenerateHandle()
```

Передаёт управление LocalModifierHandle.GenerateHandle без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает LocalModifierHandle.GenerateHandle()
```

<a id="sym-271758"></a>

## FMovementModifierBase::OverwriteHandleIfInvalid

Plugins/Experimental/Mover/Source/Mover/Private/MovementModifier.cpp, строка 102 · function

```
void FMovementModifierBase::OverwriteHandleIfInvalid(const FMovementModifierHandle & ValidModifierHandle)
```

AST · строки 102–108

```
104 Если (ValidModifierHandle.IsValid() && !LocalModifierHandle.IsValid())
106   Записывает в LocalModifierHandle значение ValidModifierHandle
```

<a id="sym-271759"></a>

## FMovementModifierGroup::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Private/MovementModifier.cpp, строка 110 · function

```
void FMovementModifierGroup::NetSerialize(FArchive & Ar,uint8 MaxNumModifiersToSerialize)
```

AST · строки 110–117

```
113 Объявляет — const uint8 NumActiveMovesToSerialize = FMath::Min<int32>(ActiveModifiers.Num(), MaxNumModifiersToSerialize);
114 Объявляет — const uint8 NumQueuedMovesToSerialize = NumActiveMovesToSerialize < MaxNumModifiersToSerialize ? MaxNumModifiersToSerialize - NumActiveMovesToSerialize : 0;
115 Вызывает NetSerializeMovementModifierArray(Ar, ActiveModifiers, NumActiveMovesToSerialize)
116 Вызывает NetSerializeMovementModifierArray(Ar, QueuedModifiers, NumQueuedMovesToSerialize)
```

<a id="sym-271760"></a>

## FMovementModifierGroup::QueueMovementModifier

Plugins/Experimental/Mover/Source/Mover/Private/MovementModifier.cpp, строка 119 · function

```
void FMovementModifierGroup::QueueMovementModifier(TSharedPtr<FMovementModifierBase> Modifier)
```

AST · строки 119–126

```
121 Если (ensure(Modifier.IsValid()))
123   Вызывает QueuedModifiers.Add(Modifier)
124   Вызывает UE_LOGF(LogMover, VeryVerbose, "Queued Movement Modifier (%ls)", *Modifier->ToSimpleString())
```

<a id="sym-271761"></a>

## FMovementModifierGroup::CancelModifierFromHandle

Plugins/Experimental/Mover/Source/Mover/Private/MovementModifier.cpp, строка 128 · function

```
void FMovementModifierGroup::CancelModifierFromHandle(const FMovementModifierHandle & HandleToCancel)
```

AST · строки 128–143

```
130 Перебор — for (TSharedPtr<FMovementModifierBase> ActiveModifier : ActiveModifiers)
132   Если (HandleToCancel == ActiveModifier->GetHandle())
134     Записывает в ActiveModifier->DurationMs значение 0
138 Вызывает QueuedModifiers.RemoveAll([HandleToCancel](const TSharedPtr<FMovementModifierBase>& Modifier) { return (!Modifier.IsValid() || HandleToCancel == Modifier->GetHandle()); })
```

<a id="sym-271762"></a>

## FMovementModifierGroup::CancelModifierFromHandle::__anon95bb82380102

Plugins/Experimental/Mover/Source/Mover/Private/MovementModifier.cpp, строка 139 · function

```
FMovementModifierGroup::CancelModifierFromHandle::__anon95bb82380102(const TSharedPtr<FMovementModifierBase>& Modifier)
```

Лямбда AST · строки 139–141

```
138 Захват лямбды — [HandleToCancel]
140 Возвращает (!Modifier.IsValid() || HandleToCancel == Modifier->GetHandle())
```

<a id="sym-271763"></a>

## FMovementModifierGroup::CancelModifiersByTag

Plugins/Experimental/Mover/Source/Mover/Private/MovementModifier.cpp, строка 145 · function

```
void FMovementModifierGroup::CancelModifiersByTag(FGameplayTag Tag,bool bRequiresExactMatch)
```

AST · строки 145–159

```
147 Перебор — for (TSharedPtr<FMovementModifierBase> ActiveModifier : ActiveModifiers)
149   Если (ActiveModifier.IsValid() && ActiveModifier->HasGameplayTag(Tag, bRequiresExactMatch))
151     Записывает в ActiveModifier->DurationMs значение 0
155 Вызывает QueuedModifiers.RemoveAll([Tag, bRequiresExactMatch](const TSharedPtr<FMovementModifierBase>& Modifier) { return (!Modifier.IsValid() || Modifier->HasGameplayTag(Tag, bRequiresExactMatch)); })
```

<a id="sym-271764"></a>

## FMovementModifierGroup::CancelModifiersByTag::__anon95bb82380202

Plugins/Experimental/Mover/Source/Mover/Private/MovementModifier.cpp, строка 156 · function

```
FMovementModifierGroup::CancelModifiersByTag::__anon95bb82380202(const TSharedPtr<FMovementModifierBase>& Modifier)
```

Лямбда AST · строки 156–158

```
155 Захват лямбды — [Tag, bRequiresExactMatch]
157 Возвращает (!Modifier.IsValid() || Modifier->HasGameplayTag(Tag, bRequiresExactMatch))
```

<a id="sym-271765"></a>

## FMovementModifierGroup::GenerateActiveModifiers

Plugins/Experimental/Mover/Source/Mover/Private/MovementModifier.cpp, строка 162 · function

```
TArray<TSharedPtr<FMovementModifierBase>> FMovementModifierGroup::GenerateActiveModifiers(UMoverComponent * MoverComp,const FMoverTimeStep & TimeStep,const FMoverSyncState & SyncState,const FMoverAuxStateContext & AuxState)
```

AST · строки 162–166

```
164 Вызывает FlushModifierArrays(MoverComp, TimeStep, SyncState, AuxState)
165 Возвращает ActiveModifiers
```

<a id="sym-271766"></a>

## FMovementModifierGroup::GenerateActiveModifiers_Async

Plugins/Experimental/Mover/Source/Mover/Private/MovementModifier.cpp, строка 168 · function

```
TArray<TSharedPtr<FMovementModifierBase>> FMovementModifierGroup::GenerateActiveModifiers_Async(const FMovementModifierParams_Async & Params)
```

AST · строки 168–172

```
170 Вызывает FlushModifierArrays_Async(Params)
171 Возвращает ActiveModifiers
```

<a id="sym-271767"></a>

## CopyModifierArray

Plugins/Experimental/Mover/Source/Mover/Private/MovementModifier.cpp, строка 174 · function

```
void CopyModifierArray(TArray<TSharedPtr<FMovementModifierBase>> & Dest,const TArray<TSharedPtr<FMovementModifierBase>> & Src)
```

AST · строки 174–225

```
176 Объявляет — bool bCanCopyInPlace = (UE::Mover::DisableDataCopyInPlace == 0 && Dest.Num() == Src.Num());
177 Если (bCanCopyInPlace)
180   Цикл — for (int32 i = 0; i < Dest.Num(); ++i)
182     Если (FMovementModifierBase* SrcData = Src[i].Get())
184       Объявляет — FMovementModifierBase* DestData = Dest[i].Get();
185       Объявляет — UScriptStruct* SourceStruct = SrcData->GetScriptStruct();
187       Если (DestData && SourceStruct == DestData->GetScriptStruct())
190         Вызывает SourceStruct->CopyScriptStruct(DestData, SrcData, 1)
192       Иначе
195         Записывает в Dest[i] значение TSharedPtr<FMovementModifierBase>(SrcData->Clone())
198     Иначе
201       Записывает в bCanCopyInPlace значение false
202       Выходит из ближайшего цикла или switch — break;
207 Если (!bCanCopyInPlace)
210   Вызывает Dest.Empty(Src.Num())
211   Цикл — for (int i = 0; i < Src.Num(); ++i)
213     Если (Src[i].IsValid())
215       Объявляет — FMovementModifierBase* CopyOfSourcePtr = Src[i]->Clone();
216       Вызывает Dest.Add(TSharedPtr<FMovementModifierBase>(CopyOfSourcePtr))
218     Иначе
220       Вызывает UE_LOGF(LogMover, Warning, "CopyModifierArray trying to copy invalid Other Modifier")
```

<a id="sym-271768"></a>

## FMovementModifierGroup::operator =

Plugins/Experimental/Mover/Source/Mover/Private/MovementModifier.cpp, строка 228 · function

```
FMovementModifierGroup & FMovementModifierGroup::operator =(const FMovementModifierGroup & Other)
```

Границы Ctags · строки 228–238

```
231 Если (this != &Other)
233   Вызывает CopyModifierArray(ActiveModifiers, Other.ActiveModifiers)
234   Вызывает CopyModifierArray(QueuedModifiers, Other.QueuedModifiers)
237 Возвращает *this
```

<a id="sym-271769"></a>

## FMovementModifierGroup::operator ==

Plugins/Experimental/Mover/Source/Mover/Private/MovementModifier.cpp, строка 240 · function

```
bool FMovementModifierGroup::operator ==(const FMovementModifierGroup & Other) const
```

AST · строки 240–281

```
242 Если (ActiveModifiers.Num() != Other.ActiveModifiers.Num())
244   Возвращает false
246 Если (QueuedModifiers.Num() != Other.QueuedModifiers.Num())
248   Возвращает false
252 Цикл — for (int32 i = 0; i < ActiveModifiers.Num(); ++i)
254   Если (ActiveModifiers[i].IsValid() == Other.ActiveModifiers[i].IsValid())
256     Если (ActiveModifiers[i].IsValid())
261   Иначе
263     Возвращает false
266 Цикл — for (int32 i = 0; i < QueuedModifiers.Num(); ++i)
268   Если (QueuedModifiers[i].IsValid() == Other.QueuedModifiers[i].IsValid())
270     Если (QueuedModifiers[i].IsValid())
275   Иначе
277     Возвращает false
280 Возвращает true
```

<a id="sym-271770"></a>

## FMovementModifierGroup::operator !=

Plugins/Experimental/Mover/Source/Mover/Private/MovementModifier.cpp, строка 283 · function

```
bool FMovementModifierGroup::operator !=(const FMovementModifierGroup & Other) const
```

AST · строки 283–286

```
285 Возвращает !(FMovementModifierGroup::operator==(Other))
```

<a id="sym-271771"></a>

## FMovementModifierGroup::HasSameContents

Plugins/Experimental/Mover/Source/Mover/Private/MovementModifier.cpp, строка 289 · function

```
bool FMovementModifierGroup::HasSameContents(const FMovementModifierGroup & Other) const
```

AST · строки 289–315

```
292 Если (ActiveModifiers.Num() != Other.ActiveModifiers.Num() || QueuedModifiers.Num() != Other.QueuedModifiers.Num())
295   Возвращает false
298 Цикл — for (int32 i = 0; i < ActiveModifiers.Num(); ++i)
300   Если (ActiveModifiers[i]->GetScriptStruct() != Other.ActiveModifiers[i]->GetScriptStruct())
302     Возвращает false
306 Цикл — for (int32 i = 0; i < QueuedModifiers.Num(); ++i)
308   Если (QueuedModifiers[i]->GetScriptStruct() != Other.QueuedModifiers[i]->GetScriptStruct())
310     Возвращает false
314 Возвращает true
```

<a id="sym-271772"></a>

## FMovementModifierGroup::AddStructReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Private/MovementModifier.cpp, строка 318 · function

```
void FMovementModifierGroup::AddStructReferencedObjects(FReferenceCollector & Collector) const
```

AST · строки 318–335

```
320 Перебор — for (const TSharedPtr<FMovementModifierBase>& Modifier : ActiveModifiers)
322   Если (Modifier.IsValid())
324     Вызывает Modifier->AddReferencedObjects(Collector)
328 Перебор — for (const TSharedPtr<FMovementModifierBase>& Modifier : QueuedModifiers)
330   Если (Modifier.IsValid())
332     Вызывает Modifier->AddReferencedObjects(Collector)
```

<a id="sym-271773"></a>

## FMovementModifierGroup::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Private/MovementModifier.cpp, строка 337 · function

```
FString FMovementModifierGroup::ToSimpleString() const
```

AST · строки 337–340

```
339 Возвращает FString::Printf(TEXT("FMovementModifierGroup: Active: %i Queued: %i"), ActiveModifiers.Num(), QueuedModifiers.Num())
```

<a id="sym-271774"></a>

## FMovementModifierGroup::GetActiveModifiersIterator

Plugins/Experimental/Mover/Source/Mover/Private/MovementModifier.cpp, строка 342 · function

```
TArray<TSharedPtr<FMovementModifierBase>>::TConstIterator FMovementModifierGroup::GetActiveModifiersIterator() const
```

Возвращает результат ActiveModifiers.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–345

```
344 Возвращает ActiveModifiers.CreateConstIterator()
```

<a id="sym-271775"></a>

## FMovementModifierGroup::GetQueuedModifiersIterator

Plugins/Experimental/Mover/Source/Mover/Private/MovementModifier.cpp, строка 347 · function

```
TArray<TSharedPtr<FMovementModifierBase>>::TConstIterator FMovementModifierGroup::GetQueuedModifiersIterator() const
```

Возвращает результат QueuedModifiers.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 347–350

```
349 Возвращает QueuedModifiers.CreateConstIterator()
```

<a id="sym-271776"></a>

## FMovementModifierGroup::FlushModifierArrays

Plugins/Experimental/Mover/Source/Mover/Private/MovementModifier.cpp, строка 352 · function

```
void FMovementModifierGroup::FlushModifierArrays(UMoverComponent * MoverComp,const FMoverTimeStep & TimeStep,const FMoverSyncState & SyncState,const FMoverAuxStateContext & AuxState)
```

AST · строки 352–400

```
355 Вызывает ActiveModifiers.RemoveAll([MoverComp, TimeStep, SyncState, AuxState, this] (const TSharedPtr<FMovementModifierBase>& Modifier) { if (Modifier.IsValid()) { if (Modifier->IsFinished(TimeStep.BaseSimTimeMs)) { Modifier->EndModifier(MoverComp, TimeStep, SyncState, AuxState); return true; } } else { return true; } return false; })
375 Перебор — for (TSharedPtr<FMovementModifierBase>& QueuedModifier : QueuedModifiers)
377   Объявляет — bool bModifierAlreadyActive = false;
378   Перебор — for (TSharedPtr<FMovementModifierBase>& ActiveModifier : ActiveModifiers)
381     Записывает в QueuedModifier->StartSimTimeMs значение TimeStep.BaseSimTimeMs
384     Если (QueuedModifier->Matches(ActiveModifier.Get()))
386       Вызывает ActiveModifier->OverwriteHandleIfInvalid(QueuedModifier->GetHandle())
387       Записывает в bModifierAlreadyActive значение true
388       Выходит из ближайшего цикла или switch — break;
392   Если (!bModifierAlreadyActive)
394     Вызывает ActiveModifiers.Add(QueuedModifier)
395     Вызывает QueuedModifier->StartModifier(MoverComp, TimeStep, SyncState, AuxState)
399 Вызывает QueuedModifiers.Empty()
```

<a id="sym-271777"></a>

## FMovementModifierGroup::FlushModifierArrays::__anon95bb82380302

Plugins/Experimental/Mover/Source/Mover/Private/MovementModifier.cpp, строка 357 · function

```
FMovementModifierGroup::FlushModifierArrays::__anon95bb82380302(const TSharedPtr<FMovementModifierBase>& Modifier)
```

Лямбда AST · строки 357–372

```
355 Захват лямбды — [MoverComp, TimeStep, SyncState, AuxState, this]
358 Если (Modifier.IsValid())
360   Если (Modifier->IsFinished(TimeStep.BaseSimTimeMs))
362     Вызывает Modifier->EndModifier(MoverComp, TimeStep, SyncState, AuxState)
363     Возвращает true
366 Иначе
368   Возвращает true
371 Возвращает false
```

<a id="sym-271778"></a>

## FMovementModifierGroup::FlushModifierArrays_Async

Plugins/Experimental/Mover/Source/Mover/Private/MovementModifier.cpp, строка 402 · function

```
void FMovementModifierGroup::FlushModifierArrays_Async(const FMovementModifierParams_Async & Params)
```

AST · строки 402–452

```
404 Вызывает check(Params.TimeStep)
407 Вызывает ActiveModifiers.RemoveAll([Params, this] (const TSharedPtr<FMovementModifierBase>& Modifier) { if (Modifier.IsValid()) { if (Modifier->IsFinished(Params.TimeStep->BaseSimTimeMs)) { Modifier->EndModifier_Async(Params); return true; } } else { return true; } return false; })
427 Перебор — for (TSharedPtr<FMovementModifierBase>& QueuedModifier : QueuedModifiers)
429   Объявляет — bool bModifierAlreadyActive = false;
430   Перебор — for (TSharedPtr<FMovementModifierBase>& ActiveModifier : ActiveModifiers)
433     Записывает в QueuedModifier->StartSimTimeMs значение Params.TimeStep->BaseSimTimeMs
436     Если (QueuedModifier->Matches(ActiveModifier.Get()))
438       Вызывает ActiveModifier->OverwriteHandleIfInvalid(QueuedModifier->GetHandle())
439       Записывает в bModifierAlreadyActive значение true
440       Выходит из ближайшего цикла или switch — break;
444   Если (!bModifierAlreadyActive)
446     Вызывает ActiveModifiers.Add(QueuedModifier)
447     Вызывает QueuedModifier->StartModifier_Async(Params)
451 Вызывает QueuedModifiers.Empty()
```

<a id="sym-271779"></a>

## FMovementModifierGroup::FlushModifierArrays_Async::__anon95bb82380402

Plugins/Experimental/Mover/Source/Mover/Private/MovementModifier.cpp, строка 409 · function

```
FMovementModifierGroup::FlushModifierArrays_Async::__anon95bb82380402(const TSharedPtr<FMovementModifierBase>& Modifier)
```

Лямбда AST · строки 409–424

```
407 Захват лямбды — [Params, this]
410 Если (Modifier.IsValid())
412   Если (Modifier->IsFinished(Params.TimeStep->BaseSimTimeMs))
414     Вызывает Modifier->EndModifier_Async(Params)
415     Возвращает true
418 Иначе
420   Возвращает true
423 Возвращает false
```

<a id="sym-271780"></a>

## FMovementModifierDeleter::operator ()

Plugins/Experimental/Mover/Source/Mover/Private/MovementModifier.cpp, строка 456 · function

```
void FMovementModifierDeleter::operator ()(FMovementModifierBase * Object) const
```

AST · строки 456–463

```
458 Вызывает check(Object)
459 Объявляет — UScriptStruct* ScriptStruct = Object->GetScriptStruct();
460 Вызывает check(ScriptStruct)
461 Вызывает ScriptStruct->DestroyStruct(Object)
462 Вызывает FMemory::Free(Object)
```

<a id="sym-271781"></a>

## FMovementModifierGroup::NetSerializeMovementModifierArray

Plugins/Experimental/Mover/Source/Mover/Private/MovementModifier.cpp, строка 466 · function

```
void FMovementModifierGroup::NetSerializeMovementModifierArray(FArchive & Ar,TArray<TSharedPtr<FMovementModifierBase>> & ModifierArray,uint8 MaxNumModifiersToSerialize)
```

AST · строки 466–546

```
468 Объявляет — uint8 NumModifiersToSerialize;
469 Если (Ar.IsSaving())
471   Вызывает UE_CLOGF(ModifierArray.Num() > MaxNumModifiersToSerialize, LogMover, Warning, "Too many Modifiers (%d!) to net serialize. Clamping to %d", ModifierArray.Num(), MaxNumModifiersToSerialize)
474   Записывает в NumModifiersToSerialize значение FMath::Min<int32>(ModifierArray.Num(), MaxNumModifiersToSerialize)
477 Операция — Ar << NumModifiersToSerialize
479 Если (Ar.IsLoading())
481   Вызывает ModifierArray.SetNumZeroed(NumModifiersToSerialize)
484 Цикл — for (int32 i = 0; i < NumModifiersToSerialize && !Ar.IsError(); ++i)
486   Объявляет — TCheckedObjPtr<UScriptStruct> ScriptStruct = ModifierArray[i].IsValid() ? ModifierArray[i]->GetScriptStruct() : nullptr;
487   Объявляет — UScriptStruct* ScriptStructLocal = ScriptStruct.Get();
488   Операция — Ar << ScriptStruct
490   Если (ScriptStruct.IsValid())
497     Объявляет — bool bIsDerivedFromBase = false;
498     Объявляет — UStruct* CurrentSuperStruct = ScriptStruct->GetSuperStruct();
499     Цикл с условием — while (CurrentSuperStruct)
501       Если (CurrentSuperStruct == FMovementModifierBase::StaticStruct())
503         Записывает в bIsDerivedFromBase значение true
504         Выходит из ближайшего цикла или switch — break;
506       Записывает в CurrentSuperStruct значение CurrentSuperStruct->GetSuperStruct()
509     Если (bIsDerivedFromBase)
511       Если (Ar.IsLoading())
513         Если (ModifierArray[i].IsValid() && ScriptStructLocal == ScriptStruct.Get())
518         Иначе
523           Объявляет — FMovementModifierBase* NewModifier = (FMovementModifierBase*)FMemory::Malloc(ScriptStruct->GetCppStructOps()->GetSize());
524           Вызывает ScriptStruct->InitializeStruct(NewModifier)
526           Записывает в ModifierArray[i] значение TSharedPtr<FMovementModifierBase>(NewModifier, FMovementModifierDeleter())
530       Вызывает ModifierArray[i]->NetSerialize(Ar)
532     Иначе
534       Вызывает UE_LOGF(LogMover, Error, "FMovementModifierGroup::NetSerialize: ScriptStruct not derived from FMovementModifierBase attempted to serialize.")
535       Вызывает Ar.SetError()
536       Выходит из ближайшего цикла или switch — break;
539   Иначе
539     Если (ScriptStruct.IsError())
541       Вызывает UE_LOGF(LogMover, Error, "FMovementModifierGroup::NetSerialize: Invalid ScriptStruct serialized.")
542       Вызывает Ar.SetError()
543       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-271782"></a>

## FMovementModifierGroup::Reset

Plugins/Experimental/Mover/Source/Mover/Private/MovementModifier.cpp, строка 548 · function

```
void FMovementModifierGroup::Reset()
```

AST · строки 548–552

```
550 Вызывает QueuedModifiers.Empty()
551 Вызывает ActiveModifiers.Empty()
```

<a id="sym-271783"></a>

## FMovementModifierGroup::ShouldReconcile

Plugins/Experimental/Mover/Source/Mover/Private/MovementModifier.cpp, строка 554 · function

```
bool FMovementModifierGroup::ShouldReconcile(const FMovementModifierGroup & Other) const
```

AST · строки 554–581

```
557 Если (ActiveModifiers.Num() != Other.ActiveModifiers.Num() || QueuedModifiers.Num() != Other.QueuedModifiers.Num())
560   Возвращает true
564 Цикл — for (int32 i = 0; i < ActiveModifiers.Num(); ++i)
566   Если (ActiveModifiers[i]->GetScriptStruct() != Other.ActiveModifiers[i]->GetScriptStruct())
568     Возвращает true
572 Цикл — for (int32 i = 0; i < QueuedModifiers.Num(); ++i)
574   Если (QueuedModifiers[i]->GetScriptStruct() != Other.QueuedModifiers[i]->GetScriptStruct())
576     Возвращает true
580 Возвращает false
```

<a id="sym-271784"></a>

## UMoverComponent::UMoverComponent

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 97 · function

```
UMoverComponent::UMoverComponent()
```

AST · строки 97–113

```
99 Записывает в PrimaryComponentTick.TickGroup значение TG_PrePhysics
100 Записывает в PrimaryComponentTick.bCanEverTick значение false
102 Записывает в BasedMovementTickFunction.bCanEverTick значение true
103 Записывает в BasedMovementTickFunction.bStartWithTickEnabled значение false
104 Вызывает BasedMovementTickFunction.SetTickFunctionEnable(false)
105 Записывает в BasedMovementTickFunction.TickGroup значение TG_PostPhysics
107 Записывает в bWantsInitializeComponent значение true
108 Записывает в bAutoActivate значение true
110 Вызывает PersistentSyncStateDataTypes.Add(FMoverDataPersistence(FMoverDefaultSyncState::StaticStruct(), true))
112 Записывает в BackendClass значение UMoverNetworkPredictionLiaisonComponent::StaticClass()
```

<a id="sym-271785"></a>

## UMoverComponent::InitializeComponent

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 116 · function

```
void UMoverComponent::InitializeComponent()
```

AST с фрагментами · строки 116–163

```
118 Объявляет — TGuardValue<bool> InInitializeComponentGuard(bInInitializeComponent, true);
120 Вызывает Super::InitializeComponent()
122 Объявляет — const UWorld* MyWorld = GetWorld();
124 Если (MyWorld && MyWorld->IsGameWorld())
127   Вызывает FindDefaultUpdatedComponent()
131   Если (BackendClass)
133     Объявляет — UActorComponent* NewLiaisonComp = Cast<UActorComponent>(GetOwner()->FindComponentByInterface<IMoverBackendLiaisonInterface>());
134     Если (!NewLiaisonComp)
136       Записывает в NewLiaisonComp значение NewObject<UActorComponent>(this, BackendClass, TEXT("BackendLiaisonComponent"))
139     Вызывает BackendLiaisonComp.SetObject(NewLiaisonComp)
140     Вызывает BackendLiaisonComp.SetInterface(CastChecked<IMoverBackendLiaisonInterface>(NewLiaisonComp))
141     Если (BackendLiaisonComp)
143       Вызывает NewLiaisonComp->RegisterComponent()
144       Если (!NewLiaisonComp->HasBeenInitialized())
146         Вызывает NewLiaisonComp->InitializeComponent()
148       Вызывает NewLiaisonComp->SetNetAddressable()
151   Иначе
153     Вызывает UE_LOGF(LogMover, Error, "No backend class set on %ls. Mover actor will not function.", *GetNameSafe(GetOwner()))
158 Объявляет — FMoverSyncState DefaultMoverSyncState;
159 Фрагмент с неоднозначным синтаксисом — GetDefaultInputAndState(OUT CachedLastProducedInputCmd, OUT DefaultMoverSyncState, OUT CachedLastAuxState)
159 Операция — ;
160 Вызывает MoverSyncStateDoubleBuffer.SetBufferedData(DefaultMoverSyncState)
161 Записывает в CachedLastUsedInputCmd значение CachedLastProducedInputCmd
162 Записывает в LastMoverDefaultSyncState значение MoverSyncStateDoubleBuffer.GetReadable().SyncStateCollection.FindDataByType<FMoverDefaultSyncState>()
```

<a id="sym-271786"></a>

## UMoverComponent::UninitializeComponent

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 166 · function

```
void UMoverComponent::UninitializeComponent()
```

AST · строки 166–182

```
168 Если (UActorComponent* LiaisonAsComp = Cast<UActorComponent>(BackendLiaisonComp.GetObject()))
170   Вызывает LiaisonAsComp->DestroyComponent()
172 Записывает в BackendLiaisonComp значение nullptr
173 Записывает в Simulation значение nullptr
175 Если (SimBlackboard)
177   Вызывает SimBlackboard->InvalidateAll()
178   Записывает в SimBlackboard значение nullptr
181 Вызывает Super::UninitializeComponent()
```

<a id="sym-271787"></a>

## UMoverComponent::OnRegister

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 185 · function

```
void UMoverComponent::OnRegister()
```

AST · строки 185–196

```
187 Объявляет — TGuardValue<bool> InOnRegisterGuard(bInOnRegister, true);
189 Вызывает Super::OnRegister()
191 Вызывает RefreshSharedSettings()
195 Вызывает FindAndRegisterDefaults()
```

<a id="sym-271788"></a>

## UMoverComponent::RegisterComponentTickFunctions

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 199 · function

```
void UMoverComponent::RegisterComponentTickFunctions(bool bRegister)
```

AST · строки 199–230

```
201 Вызывает Super::RegisterComponentTickFunctions(bRegister)
204 Вызывает UpdateTickRegistration()
207 Объявляет — AActor* Owner = GetOwner();
209 Если (bRegister && PrimaryComponentTick.bCanEverTick && Owner && Owner->CanEverTick())
211   Вызывает Owner->PrimaryActorTick.AddPrerequisite(this, PrimaryComponentTick)
215 Если (bRegister)
217   Если (SetupActorComponentTickFunction(&BasedMovementTickFunction))
219     Записывает в BasedMovementTickFunction.TargetMoverComp значение this
220     Вызывает BasedMovementTickFunction.AddPrerequisite(this, this->PrimaryComponentTick)
223 Иначе
225   Если (BasedMovementTickFunction.IsTickFunctionRegistered())
227     Вызывает BasedMovementTickFunction.UnRegisterTickFunction()
```

<a id="sym-271789"></a>

## UMoverComponent::PostLoad

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 233 · function

```
void UMoverComponent::PostLoad()
```

AST · строки 233–238

```
235 Вызывает Super::PostLoad()
237 Вызывает RefreshSharedSettings()
```

<a id="sym-271790"></a>

## UMoverComponent::BeginPlay

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 240 · function

```
void UMoverComponent::BeginPlay()
```

AST · строки 240–320

```
242 Вызывает Super::BeginPlay()
244 Вызывает ensureMsgf(Simulation != nullptr, TEXT("MoverComponent requires a Simulation to be set during initialization. The backend should have done this already."))
246 Объявляет — static URollbackBlackboard::EntrySettings ModeChangeRecordSettings;
247 Записывает в ModeChangeRecordSettings.SizingPolicy значение EBlackboardSizingPolicy::FixedDeclaredSize
248 Записывает в ModeChangeRecordSettings.FixedSize значение 4
249 Записывает в ModeChangeRecordSettings.PersistencePolicy значение EBlackboardPersistencePolicy::Forever
250 Записывает в ModeChangeRecordSettings.RollbackPolicy значение EBlackboardRollbackPolicy::InvalidatedOnRollback
251 Вызывает RollbackBlackboardExternalWrapper.CreateEntry<FMovementModeChangeRecord>(CommonBlackboard::LastModeChangeRecord, ModeChangeRecordSettings)
253 Вызывает FindDefaultUpdatedComponent()
254 Вызывает ensureMsgf(UpdatedComponent != nullptr, TEXT("No root component found on %s. Simulation initialization will most likely fail."), *GetPathNameSafe(GetOwner()))
256 Записывает в WorldToGravityTransform значение FQuat::FindBetweenNormals(FVector::UpVector, GetUpDirection())
257 Записывает в GravityToWorldTransform значение WorldToGravityTransform.Inverse()
259 Объявляет — AActor* MyActor = GetOwner();
260 Если (MyActor)
264   Если (!PrimaryVisualComponent)
266     Если (UpdatedComponent)
268       Перебор — for (USceneComponent* ChildComp : UpdatedComponent->GetAttachChildren())
270         Если (ChildComp->IsA<UMeshComponent>())
272           Вызывает SetPrimaryVisualComponent(ChildComp)
273           Выходит из ближайшего цикла или switch — break;
278     Если (!PrimaryVisualComponent)
280       Вызывает SetPrimaryVisualComponent(MyActor->FindComponentByClass<UMeshComponent>())
284   Вызывает ensureMsgf(UpdatedComponent, TEXT("A Mover actor (%s) must have an UpdatedComponent"), *GetNameSafe(MyActor))
287   Если (UMotionWarpingComponent* WarpingComp = MyActor->FindComponentByClass<UMotionWarpingComponent>())
289     Объявляет — UMotionWarpingMoverAdapter* WarpingAdapter = WarpingComp->CreateOwnerAdapter<UMotionWarpingMoverAdapter>();
290     Вызывает WarpingAdapter->SetMoverComp(this)
294   Если (!InputProducer && MyActor->GetClass()->ImplementsInterface(UMoverInputProducerInterface::StaticClass()))
297     Записывает в InputProducer значение MyActor
300   Если (InputProducer)
302     Вызывает InputProducers.AddUnique(InputProducer)
305   Объявляет — TSet<UActorComponent*> Components = MyActor->GetComponents();
306   Перебор — for (UActorComponent* Component : Components)
308     Если (IsValid(Component) && Component->GetClass()->ImplementsInterface(UMoverInputProducerInterface::StaticClass()))
311       Вызывает InputProducers.AddUnique(Component)
316 Если (!MovementMixer)
318   Записывает в MovementMixer значение NewObject<UMovementMixer>(this, TEXT("Default Movement Mixer"))
```

<a id="sym-271791"></a>

## UMoverComponent::EndPlay

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 322 · function

```
void UMoverComponent::EndPlay(const EEndPlayReason::Type Reason)
```

AST · строки 322–329

```
324 Записывает в Simulation значение nullptr
325 Записывает в BackendLiaisonComp значение nullptr
326 Записывает в SimBlackboard значение nullptr
328 Вызывает Super::EndPlay(Reason)
```

<a id="sym-271792"></a>

## UMoverComponent::BindProcessGeneratedMovement

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 331 · function

```
void UMoverComponent::BindProcessGeneratedMovement(FMover_ProcessGeneratedMovement ProcessGeneratedMovementEvent)
```

Выполняет присваивание ProcessGeneratedMovement из ProcessGeneratedMovementEvent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 331–334

```
333 Записывает в ProcessGeneratedMovement значение ProcessGeneratedMovementEvent
```

<a id="sym-271793"></a>

## UMoverComponent::UnbindProcessGeneratedMovement

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 336 · function

```
void UMoverComponent::UnbindProcessGeneratedMovement()
```

Передаёт управление ProcessGeneratedMovement.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 336–339

```
338 Вызывает ProcessGeneratedMovement.Clear()
```

<a id="sym-271794"></a>

## UMoverComponent::ProduceInput

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 341 · function

```
void UMoverComponent::ProduceInput(const int32 DeltaTimeMS,FMoverInputCmdContext * Cmd)
```

AST с фрагментами · строки 341–354

```
343 Вызывает Cmd->InputCollection.Empty()
345 Перебор — for (TObjectPtr<UObject> InputProducerComponent : InputProducers)
347   Если (IsValid(InputProducerComponent))
349     Фрагмент с неоднозначным синтаксисом — IMoverInputProducerInterface::Execute_ProduceInput(InputProducerComponent, DeltaTimeMS, IN OUT *Cmd)
349     Операция — ;
353 Записывает в CachedLastProducedInputCmd значение *Cmd
```

<a id="sym-271795"></a>

## UMoverComponent::FinalizeFrame

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 357 · function

```
void UMoverComponent::FinalizeFrame(const FMoverSyncState * SyncState,const FMoverAuxStateContext * AuxState)
```

AST · строки 357–400

```
359 Объявляет — const FMoverDefaultSyncState* MoverState = SyncState->SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
363 Если (MoverState && (UpdatedComponent->GetComponentLocation().Equals(MoverState->GetLocation_WorldSpace()) == false || UpdatedComponent->GetComponentQuat().Rotator().Equals(MoverState->GetOrientation_WorldSpace(), ROTATOR_TOLERANCE) == false))
367   Вызывает SetFrameStateFromContext(SyncState, AuxState, /* bDueToRollback= */ false)
369 Иначе
371   Вызывает UpdateCachedFrameState(SyncState, AuxState)
380 Объявляет — FGameplayTagContainer CollectedTags;
381 Вызывает CollectGameplayTagsFromSyncState(*SyncState, CollectedTags)
382 Объявляет — const FGameplayTagContainer PreviousGameplayTags = InternalGameplayTags;
383 Записывает в InternalGameplayTags значение CollectedTags
384 Вызывает RebuildAllGameplayTags()
385 Вызывает DispatchGameplayTagTransitionEvents(PreviousGameplayTags, InternalGameplayTags, {}, CachedLastSimTickTimeStep)
388 Если (PrimaryVisualComponent)
390   Если (!PrimaryVisualComponent->GetRelativeTransform().Equals(BaseVisualComponentTransform))
392     Вызывает PrimaryVisualComponent->SetRelativeTransform(BaseVisualComponentTransform)
396 Если (OnPostFinalize.IsBound())
398   Вызывает OnPostFinalize.Broadcast(MoverSyncStateDoubleBuffer.GetReadable(), CachedLastAuxState)
```

<a id="sym-271796"></a>

## UMoverComponent::FinalizeUnchangedFrame

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 402 · function

```
void UMoverComponent::FinalizeUnchangedFrame()
```

AST · строки 402–411

```
404 Записывает в CachedLastSimTickTimeStep.BaseSimTimeMs значение BackendLiaisonComp->GetCurrentSimTimeMs()
405 Записывает в CachedLastSimTickTimeStep.ServerFrame значение BackendLiaisonComp->GetCurrentSimFrame()
407 Если (OnPostFinalize.IsBound())
409   Вызывает OnPostFinalize.Broadcast(MoverSyncStateDoubleBuffer.GetReadable(), CachedLastAuxState)
```

<a id="sym-271797"></a>

## UMoverComponent::FinalizeSmoothingFrame

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 414 · function

```
void UMoverComponent::FinalizeSmoothingFrame(const FMoverSyncState * SyncState,const FMoverAuxStateContext * AuxState)
```

AST · строки 414–428

```
416 Если (PrimaryVisualComponent)
418   Если (SmoothingMode == EMoverSmoothingMode::VisualComponentOffset && (PrimaryVisualComponent != UpdatedComponent))
421     Если (const FMoverDefaultSyncState* MoverState = SyncState->SyncStateCollection.FindDataByType<FMoverDefaultSyncState>())
423       Объявляет — FTransform ActorTransform = FTransform(MoverState->GetOrientation_WorldSpace(), MoverState->GetLocation_WorldSpace(), FVector::OneVector);
424       Вызывает PrimaryVisualComponent->SetWorldTransform(BaseVisualComponentTransform * ActorTransform)
```

<a id="sym-271798"></a>

## UMoverComponent::TickInterpolatedSimProxy

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 430 · function

```
void UMoverComponent::TickInterpolatedSimProxy(const FMoverTimeStep & TimeStep,const FMoverInputCmdContext & InputCmd,UMoverComponent * MoverComp,const FMoverSyncState & CachedSyncState,const FMoverSyncState & SyncState,const FMoverAuxStateContext & AuxState)
```

AST · строки 430–521

```
432 Если (bSyncInputsForSimProxy)
434   Записывает в CachedLastUsedInputCmd значение InputCmd
437   Если (FMoverInputContainerDataStruct* InputContainer = static_cast<FMoverInputContainerDataStruct*>(SyncState.SyncStateCollection.FindDataByType(FMoverInputContainerDataStruct::StaticStruct())))
439     Цикл — for (auto InputStructIt = InputContainer->InputCollection.GetCollectionDataIterator(); InputStructIt; ++InputStructIt)
441       Если (const FMoverDataStructBase* InputDataStruct = InputStructIt->Get())
443         Вызывает CachedLastUsedInputCmd.InputCollection.AddDataByCopy(InputDataStruct)
449 Объявляет — TArray<TSharedPtr<FMovementModifierBase>> ModifiersToStart;
450 Объявляет — TArray<TSharedPtr<FMovementModifierBase>> ModifiersToEnd;
452 Цикл — for (auto ModifierFromSyncStateIt = SyncState.MovementModifiers.GetActiveModifiersIterator(); ModifierFromSyncStateIt; ++ModifierFromSyncStateIt)
454   Объявляет — const TSharedPtr<FMovementModifierBase> ModifierFromSyncState = *ModifierFromSyncStateIt;
456   Объявляет — bool bContainsModifier = false;
457   Цикл — for (auto ModifierFromCacheIt = CachedSyncState.MovementModifiers.GetActiveModifiersIterator(); ModifierFromCacheIt; ++ModifierFromCacheIt)
459     Объявляет — const TSharedPtr<FMovementModifierBase> ModifierFromCache = *ModifierFromCacheIt;
461     Если (ModifierFromSyncState->Matches(ModifierFromCache.Get()))
463       Записывает в bContainsModifier значение true
464       Выходит из ближайшего цикла или switch — break;
468   Если (!bContainsModifier)
470     Вызывает ModifiersToStart.Add(ModifierFromSyncState)
474 Цикл — for (auto ModifierFromCacheIt = CachedSyncState.MovementModifiers.GetActiveModifiersIterator(); ModifierFromCacheIt; ++ModifierFromCacheIt)
476   Объявляет — const TSharedPtr<FMovementModifierBase> ModifierFromCache = *ModifierFromCacheIt;
478   Объявляет — bool bContainsModifier = false;
479   Цикл — for (auto ModifierFromSyncStateIt = SyncState.MovementModifiers.GetActiveModifiersIterator(); ModifierFromSyncStateIt; ++ModifierFromSyncStateIt)
481     Объявляет — const TSharedPtr<FMovementModifierBase> ModifierFromSyncState = *ModifierFromSyncStateIt;
483     Если (ModifierFromSyncState->Matches(ModifierFromCache.Get()))
485       Записывает в bContainsModifier значение true
486       Выходит из ближайшего цикла или switch — break;
490   Если (!bContainsModifier)
492     Вызывает ModifiersToEnd.Add(ModifierFromCache)
496 Перебор — for (TSharedPtr<FMovementModifierBase> Modifier : ModifiersToStart)
498   Вызывает Modifier->GenerateHandle()
499   Вызывает Modifier->OnStart(MoverComp, TimeStep, SyncState, AuxState)
502 Цикл — for (auto ModifierIt = SyncState.MovementModifiers.GetActiveModifiersIterator(); ModifierIt; ++ModifierIt)
504   Если (ModifierIt->IsValid())
506     Вызывает ModifierIt->Get()->OnPreMovement(this, TimeStep)
507     Вызывает ModifierIt->Get()->OnPostMovement(this, TimeStep, SyncState, AuxState)
511 Перебор — for (TSharedPtr<FMovementModifierBase> Modifier : ModifiersToEnd)
513   Вызывает Modifier->OnEnd(MoverComp, TimeStep, SyncState, AuxState)
517 Если (CachedSyncState.MovementMode != SyncState.MovementMode)
519   Вызывает OnMovementModeChanged.Broadcast(CachedSyncState.MovementMode, SyncState.MovementMode)
```

<a id="sym-271799"></a>

## UMoverComponent::OnSimulationStateInitialized

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 524 · function

```
void UMoverComponent::OnSimulationStateInitialized(const FMoverSyncState & InitialSyncState,const FMoverAuxStateContext & InitialAuxState)
```

AST · строки 524–533

```
527 Записывает в CachedLastUsedInputCmd значение CachedLastProducedInputCmd = FMoverInputCmdContext()
530 Вызывает MoverSyncStateDoubleBuffer.SetBufferedData(InitialSyncState)
531 Записывает в LastMoverDefaultSyncState значение MoverSyncStateDoubleBuffer.GetReadable().SyncStateCollection.FindDataByType<FMoverDefaultSyncState>()
532 Записывает в CachedLastAuxState значение InitialAuxState
```

<a id="sym-271800"></a>

## UMoverComponent::FindMovementMode

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 536 · function

```
UBaseMovementMode * UMoverComponent::FindMovementMode(TSubclassOf<UBaseMovementMode> MovementMode) const
```

Возвращает результат FindMode_Mutable с аргументами MovementMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 536–539

```
538 Возвращает FindMode_Mutable(MovementMode)
```

<a id="sym-271801"></a>

## UMoverComponent::K2_FindMovementModifier

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 541 · function

```
void UMoverComponent::K2_FindMovementModifier(FMovementModifierHandle ModifierHandle,bool & bFoundModifier,int32 & TargetAsRawBytes) const
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 541–545

```
544 Вызывает checkNoEntry()
```

<a id="sym-271802"></a>

## DEFINE_FUNCTION

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 547 · function

```
DEFINE_FUNCTION(UMoverComponent::execK2_FindMovementModifier)
```

AST · строки 547–602

```
549 Вызывает P_GET_STRUCT(FMovementModifierHandle, ModifierHandle)
550 Вызывает P_GET_UBOOL_REF(bFoundModifier)
552 Записывает в Stack.MostRecentPropertyAddress значение nullptr
553 Записывает в Stack.MostRecentPropertyContainer значение nullptr
554 Вызывает Stack.StepCompiledIn<FStructProperty>(nullptr)
556 Объявляет — void* ModifierPtr = Stack.MostRecentPropertyAddress;
557 Объявляет — FStructProperty* StructProp = CastField<FStructProperty>(Stack.MostRecentProperty);
559 Операция — P_FINISH
561 Записывает в bFoundModifier значение false
563 Если (!ModifierPtr)
565   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AbortExecution, LOCTEXT("MoverComponent_FindMovementModifier_UnresolvedTarget", "Failed to resolve the OutMovementModifier for FindMovementModifier") );
570   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
572 Иначе
572   Если (!StructProp)
574     Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AbortExecution, LOCTEXT("MoverComponent_FindMovementModifier_TargetNotStruct", "FindMovementModifier: Target for OutMovementModifier is not a valid type. It must be a Struct and a child of FMovementModifierBase.") );
579     Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
581   Иначе
581     Если (!StructProp->Struct || !StructProp->Struct->IsChildOf(FMovementModifierBase::StaticStruct()))
583       Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AbortExecution, LOCTEXT("MoverComponent_FindMovementModifier_BadType", "FindMovementModifier: Target for OutMovementModifier is not a valid type. Must be a child of FMovementModifierBase.") );
588       Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
590     Иначе
592       Операция — P_NATIVE_BEGIN
594       Если (const FMovementModifierBase* FoundActiveMove = P_THIS->FindMovementModifier(ModifierHandle))
596         Вызывает StructProp->Struct->CopyScriptStruct(ModifierPtr, FoundActiveMove)
597         Записывает в bFoundModifier значение true
600       Операция — P_NATIVE_END
```

<a id="sym-271803"></a>

## UMoverComponent::IsModifierActiveOrQueued

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 604 · function

```
bool UMoverComponent::IsModifierActiveOrQueued(const FMovementModifierHandle & ModifierHandle) const
```

AST · строки 604–607

```
606 Возвращает FindMovementModifier(ModifierHandle) ? true : false
```

<a id="sym-271804"></a>

## UMoverComponent::FindMovementModifier

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 609 · function

```
const FMovementModifierBase * UMoverComponent::FindMovementModifier(const FMovementModifierHandle & ModifierHandle) const
```

AST · строки 609–646

```
611 Если (!ModifierHandle.IsValid())
613   Возвращает nullptr
616 Объявляет — const FMoverSyncState& CachedSyncState = MoverSyncStateDoubleBuffer.GetReadable();
619 Цикл — for (auto ActiveModifierFromSyncStateIt = CachedSyncState.MovementModifiers.GetActiveModifiersIterator(); ActiveModifierFromSyncStateIt; ++ActiveModifierFromSyncStateIt)
621   Объявляет — const TSharedPtr<FMovementModifierBase> ActiveModifierFromSyncState = *ActiveModifierFromSyncStateIt;
623   Если (ModifierHandle == ActiveModifierFromSyncState->GetHandle())
625     Возвращает ActiveModifierFromSyncState.Get()
630 Цикл — for (auto QueuedModifierFromSyncStateIt = CachedSyncState.MovementModifiers.GetQueuedModifiersIterator(); QueuedModifierFromSyncStateIt; ++QueuedModifierFromSyncStateIt)
632   Объявляет — const TSharedPtr<FMovementModifierBase> QueuedModifierFromSyncState = *QueuedModifierFromSyncStateIt;
634   Если (ModifierHandle == QueuedModifierFromSyncState->GetHandle())
636     Возвращает QueuedModifierFromSyncState.Get()
640 Если (Simulation)
642   Возвращает Simulation->FindQueuedModifier(ModifierHandle)
645 Возвращает nullptr
```

<a id="sym-271805"></a>

## UMoverComponent::FindMovementModifierByType

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 648 · function

```
const FMovementModifierBase * UMoverComponent::FindMovementModifierByType(const UScriptStruct * DataStructType) const
```

AST · строки 648–682

```
652 Объявляет — const FMoverSyncState& CachedSyncState = MoverSyncStateDoubleBuffer.GetReadable();
655 Цикл — for (auto ActiveModifierFromSyncStateIt = CachedSyncState.MovementModifiers.GetActiveModifiersIterator(); ActiveModifierFromSyncStateIt; ++ActiveModifierFromSyncStateIt)
657   Объявляет — const TSharedPtr<FMovementModifierBase> ActiveModifierFromSyncState = *ActiveModifierFromSyncStateIt;
659   Если (ActiveModifierFromSyncState->GetScriptStruct()->IsChildOf(DataStructType))
661     Возвращает ActiveModifierFromSyncState.Get()
666 Цикл — for (auto QueuedModifierFromSyncStateIt = CachedSyncState.MovementModifiers.GetQueuedModifiersIterator(); QueuedModifierFromSyncStateIt; ++QueuedModifierFromSyncStateIt)
668   Объявляет — const TSharedPtr<FMovementModifierBase> QueuedModifierFromSyncState = *QueuedModifierFromSyncStateIt;
670   Если (QueuedModifierFromSyncState->GetScriptStruct()->IsChildOf(DataStructType))
672     Возвращает QueuedModifierFromSyncState.Get()
676 Если (Simulation)
678   Возвращает Simulation->FindQueuedModifierByType(DataStructType)
681 Возвращает nullptr
```

<a id="sym-271806"></a>

## UMoverComponent::HasGameplayTag

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 684 · function

```
bool UMoverComponent::HasGameplayTag(FGameplayTag TagToFind,bool bExactMatch) const
```

AST · строки 684–692

```
686 Если ((BackendLiaisonComp && BackendLiaisonComp->IsAsync()) || MoverComponentCVars::UseSnapshotGameplayTagsForSyncBackend != 0)
688   Возвращает bExactMatch ? AllGameplayTags.HasTagExact(TagToFind) : AllGameplayTags.HasTag(TagToFind)
691 Возвращает HasGameplayTagInState(MoverSyncStateDoubleBuffer.GetReadable(), TagToFind, bExactMatch)
```

<a id="sym-271807"></a>

## UMoverComponent::HasGameplayTagInState

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 694 · function

```
bool UMoverComponent::HasGameplayTagInState(const FMoverSyncState & SyncState,FGameplayTag TagToFind,bool bExactMatch) const
```

AST · строки 694–743

```
697 Если (bExactMatch)
699   Если (ExternalGameplayTags.HasTagExact(TagToFind))
701     Возвращает true
704 Иначе
706   Если (ExternalGameplayTags.HasTag(TagToFind))
708     Возвращает true
713 Если (const UBaseMovementMode* ActiveMovementMode = FindMovementModeByName(SyncState.MovementMode))
715   Если (ActiveMovementMode->HasGameplayTag(TagToFind, bExactMatch))
717     Возвращает true
722 Цикл — for (auto ModifierFromSyncStateIt = SyncState.MovementModifiers.GetActiveModifiersIterator(); ModifierFromSyncStateIt; ++ModifierFromSyncStateIt)
724   Если (const TSharedPtr<FMovementModifierBase> ModifierFromSyncState = *ModifierFromSyncStateIt)
726     Если (ModifierFromSyncState.IsValid() && ModifierFromSyncState->HasGameplayTag(TagToFind, bExactMatch))
728       Возвращает true
734 Перебор — for (const TSharedPtr<FLayeredMoveBase>& LayeredMove : SyncState.LayeredMoves.GetActiveMoves())
736   Если (LayeredMove->HasGameplayTag(TagToFind, bExactMatch))
738     Возвращает true
742 Возвращает false
```

<a id="sym-271808"></a>

## UMoverComponent::AddGameplayTag

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 746 · function

```
void UMoverComponent::AddGameplayTag(FGameplayTag TagToAdd)
```

AST · строки 746–769

```
748 Если (!ExternalGameplayTags.HasTagExact(TagToAdd))
750   Вызывает ExternalGameplayTags.AddTag(TagToAdd)
751   Вызывает RebuildAllGameplayTags()
753   Если (InternalGameplayTags.HasTagExact(TagToAdd))
755     Вызывает UE_LOGF(LogMover, Verbose, "External gameplay tag '%ls' added but tag is already active via the simulation - event suppressed to avoid a duplicate added event.", *TagToAdd.ToString())
757   Иначе
759     Объявляет — FMoverEventContext EventContext;
760     Если (BackendLiaisonComp)
762       Записывает в EventContext.EventTimeMs значение BackendLiaisonComp->GetCurrentSimTimeMs()
763       Записывает в EventContext.ServerFrame значение BackendLiaisonComp->GetCurrentSimFrame()
766     Вызывает OnGameplayTagAdded.Broadcast(TagToAdd, EventContext, /* bIsExternalTag = */ true)
```

<a id="sym-271809"></a>

## UMoverComponent::AddGameplayTags

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 771 · function

```
void UMoverComponent::AddGameplayTags(const FGameplayTagContainer & TagsToAdd)
```

AST · строки 771–777

```
773 Перебор — for (const FGameplayTag& Tag : TagsToAdd)
775   Вызывает AddGameplayTag(Tag)
```

<a id="sym-271810"></a>

## UMoverComponent::RemoveGameplayTag

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 779 · function

```
void UMoverComponent::RemoveGameplayTag(FGameplayTag TagToRemove)
```

AST · строки 779–802

```
781 Если (ExternalGameplayTags.HasTagExact(TagToRemove))
783   Вызывает ExternalGameplayTags.RemoveTag(TagToRemove)
784   Вызывает RebuildAllGameplayTags()
786   Если (InternalGameplayTags.HasTagExact(TagToRemove))
788     Вызывает UE_LOGF(LogMover, Verbose, "External gameplay tag '%ls' removed but tag is still active via the simulation - event suppressed to avoid a duplicate removed event.", *TagToRemove.ToString())
790   Иначе
792     Объявляет — FMoverEventContext EventContext;
793     Если (BackendLiaisonComp)
795       Записывает в EventContext.EventTimeMs значение BackendLiaisonComp->GetCurrentSimTimeMs()
796       Записывает в EventContext.ServerFrame значение BackendLiaisonComp->GetCurrentSimFrame()
799     Вызывает OnGameplayTagRemoved.Broadcast(TagToRemove, EventContext, /* bIsExternalTag = */ true)
```

<a id="sym-271811"></a>

## UMoverComponent::RemoveGameplayTags

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 804 · function

```
void UMoverComponent::RemoveGameplayTags(const FGameplayTagContainer & TagsToRemove)
```

AST · строки 804–810

```
806 Перебор — for (const FGameplayTag& Tag : TagsToRemove)
808   Вызывает RemoveGameplayTag(Tag)
```

<a id="sym-271812"></a>

## UMoverComponent::GetMovementOwner

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 812 · function

```
UObject * UMoverComponent::GetMovementOwner() const
```

Возвращает результат GetOwner без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 812–815

```
814 Возвращает GetOwner()
```

<a id="sym-271813"></a>

## UMoverComponent::GetUpdatedObject

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 817 · function

```
UObject * UMoverComponent::GetUpdatedObject() const
```

AST · строки 817–820

```
819 Возвращает UpdatedComponent
```

<a id="sym-271814"></a>

## UMoverComponent::GetTransform

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 822 · function

```
FTransform UMoverComponent::GetTransform() const
```

AST · строки 822–830

```
824 Если (LastMoverDefaultSyncState)
826   Возвращает LastMoverDefaultSyncState->GetTransform_WorldSpace()
829 Возвращает FTransform::Identity
```

<a id="sym-271815"></a>

## UMoverComponent::RequestStopMovement

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 832 · function

```
void UMoverComponent::RequestStopMovement()
```

AST · строки 832–835

```
833 Пустое тело функции.
```

<a id="sym-271816"></a>

## UMoverComponent::OnPreSimulate

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 837 · function

```
void UMoverComponent::OnPreSimulate(const FMoverTimeStep & TimeStep,const FMoverTickStartData & StartingData)
```

AST · строки 837–851

```
843 Вызывает UE::MoverUtils::FMoverCVDRuntimeTrace::TraceMoverData(this, &StartingData.InputCmd, &StartingData.SyncState)
845 Если (OnPreSimulationTick.IsBound())
847   Вызывает OnPreSimulationTick.Broadcast(TimeStep, StartingData.InputCmd)
850 Вызывает FlushPendingMoveRegistrations()
```

<a id="sym-271817"></a>

## UMoverComponent::FlushPendingMoveRegistrations

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 853 · function

```
void UMoverComponent::FlushPendingMoveRegistrations()
```

AST · строки 853–878

```
855 Перебор — for (const TSubclassOf<ULayeredMoveLogic>& PendingRegistrantClass : MovesPendingRegistration)
857   Объявляет — TObjectPtr<ULayeredMoveLogic> RegisteredMove = NewObject<ULayeredMoveLogic>(this, PendingRegistrantClass);
858   Вызывает RegisteredMoves.Add(RegisteredMove)
861 Перебор — for (const TSubclassOf<ULayeredMoveLogic>& PendingUnregistrantClass : MovesPendingUnregistration)
863   Вызывает RegisteredMoves.RemoveAll([&PendingUnregistrantClass, this] (const TObjectPtr<ULayeredMoveLogic>& MoveLogic) { if (MoveLogic->GetClass() == PendingUnregistrantClass) { return true; } return false; })
875 Вызывает MovesPendingRegistration.Empty()
876 Вызывает MovesPendingUnregistration.Empty()
```

<a id="sym-271818"></a>

## UMoverComponent::FlushPendingMoveRegistrations::__anonc5902aba0102

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 865 · function

```
UMoverComponent::FlushPendingMoveRegistrations::__anonc5902aba0102(const TObjectPtr<ULayeredMoveLogic>& MoveLogic)
```

Лямбда AST · строки 865–872

```
863 Захват лямбды — [&PendingUnregistrantClass, this]
866 Если (MoveLogic->GetClass() == PendingUnregistrantClass)
868   Возвращает true
871 Возвращает false
```

<a id="sym-271819"></a>

## UMoverComponent::OnPostSimulate

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 880 · function

```
void UMoverComponent::OnPostSimulate(const FMoverTimeStep & TimeStep,const FMoverTickStartData & StartData,FMoverTickEndData & EndData)
```

AST · строки 880–934

```
885 Если (OnPostMovement.IsBound())
888   Вызывает OnPostMovement.Broadcast(TimeStep, EndData.SyncState, EndData.AuxState)
891 Если (bSyncInputsForSimProxy)
895   Если (FMoverInputContainerDataStruct* InputContainer = static_cast<FMoverInputContainerDataStruct*>(EndData.SyncState.SyncStateCollection.FindOrAddDataByType(FMoverInputContainerDataStruct::StaticStruct())))
897     Цикл — for (auto InputCmdIt = StartData.InputCmd.InputCollection.GetCollectionDataIterator(); InputCmdIt; ++InputCmdIt)
899       Если (InputCmdIt->Get())
901         Вызывает InputContainer->InputCollection.AddDataByCopy(InputCmdIt->Get())
908 Если (MoverComponentCVars::WarnOnPostSimDifference)
910   Если (FMoverDefaultSyncState* OutputSyncState = EndData.SyncState.SyncStateCollection.FindMutableDataByType<FMoverDefaultSyncState>())
912     Если (UpdatedComponent->GetComponentLocation().Equals(OutputSyncState->GetLocation_WorldSpace()) == false || UpdatedComponent->GetComponentQuat().Equals(OutputSyncState->GetOrientation_WorldSpace().Quaternion(), UE_KINDA_SMALL_NUMBER) == false)
915       Вызывает UE_LOGF(LogMover, Warning, "Detected pos/rot difference between Mover actor (%ls) sync state and scene component after sim ticking. This indicates a movement mode may not be authoring the final state correctly.", *GetNameSafe(UpdatedComponent->GetOwner()))
920 Записывает в CachedLastUsedInputCmd значение StartData.InputCmd
921 Записывает в CachedLastSimTickTimeStep значение TimeStep
923 Если (TimeStep.ServerFrame > CachedNewestSimTickTimeStep.ServerFrame || TimeStep.BaseSimTimeMs > CachedNewestSimTickTimeStep.BaseSimTimeMs)
925   Записывает в CachedNewestSimTickTimeStep значение TimeStep
928 Вызывает OnPostSimulationTick.Broadcast(TimeStep)
930 Если (bSupportsKinematicBasedMovement)
932   Вызывает UpdateBasedMovementScheduling(EndData)
```

<a id="sym-271820"></a>

## UMoverComponent::UpdateCachedFrameState

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 936 · function

```
void UMoverComponent::UpdateCachedFrameState(const FMoverSyncState * SyncState,const FMoverAuxStateContext * AuxState)
```

AST · строки 936–948

```
939 Объявляет — FMoverSyncState& BufferedSyncState = MoverSyncStateDoubleBuffer.GetWritable();
940 Записывает в BufferedSyncState значение *SyncState
941 Записывает в LastMoverDefaultSyncState значение BufferedSyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>()
942 Вызывает MoverSyncStateDoubleBuffer.Flip()
945 Записывает в CachedLastAuxState значение *AuxState
946 Записывает в CachedLastSimTickTimeStep.BaseSimTimeMs значение BackendLiaisonComp->GetCurrentSimTimeMs()
947 Записывает в CachedLastSimTickTimeStep.ServerFrame значение BackendLiaisonComp->GetCurrentSimFrame()
```

<a id="sym-271821"></a>

## UMoverComponent::SetFrameStateFromContext

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 950 · function

```
void UMoverComponent::SetFrameStateFromContext(const FMoverSyncState * SyncState,const FMoverAuxStateContext * AuxState,bool bDueToRollback)
```

AST · строки 950–996

```
952 Вызывает UpdateCachedFrameState(SyncState, AuxState)
954 Если (FMoverDefaultSyncState* MoverState = const_cast<FMoverDefaultSyncState*>(LastMoverDefaultSyncState))
956   Объявляет — const bool bShouldRebaseBasedState = bDueToRollback;
958   Если (bShouldRebaseBasedState && MoverState->GetMovementBase())
962     Вызывает MoverState->UpdateCurrentMovementBase()
966   Объявляет — const FVector WorldLocation = MoverState->GetLocation_WorldSpace();
967   Объявляет — const FRotator WorldOrientation = MoverState->GetOrientation_WorldSpace();
968   Объявляет — const FVector WorldVelocity = MoverState->GetVelocity_WorldSpace();
973   Объявляет — ETeleportType TeleportType = bDueToRollback ? ETeleportType::TeleportPhysics : ETeleportType::None;
976   Если (IsUsingDeferredGroupMovement())
980     Объявляет — FScopedMovementUpdate MovementUpdate( UpdatedComponent, EScopedUpdate::DeferredGroupUpdates, /*bRequireOverlapsEventFlagToQueueOverlaps*/ true);
985     Объявляет — FTransform Transform(WorldOrientation, WorldLocation, UpdatedComponent->GetComponentTransform().GetScale3D());
986     Вызывает UpdatedComponent->SetWorldTransform(Transform, /*bSweep*/false, nullptr, TeleportType)
987     Записывает в UpdatedComponent->ComponentVelocity значение WorldVelocity
989   Иначе
991     Объявляет — FTransform Transform(WorldOrientation, WorldLocation, UpdatedComponent->GetComponentTransform().GetScale3D());
992     Вызывает UpdatedComponent->SetWorldTransform(Transform, /*bSweep*/false, nullptr, TeleportType)
993     Записывает в UpdatedComponent->ComponentVelocity значение WorldVelocity
```

<a id="sym-271822"></a>

## UMoverComponent::GetDefaultInputAndState

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 999 · function

```
void UMoverComponent::GetDefaultInputAndState(FMoverInputCmdContext & OutInputCmd,FMoverSyncState & OutSyncState,FMoverAuxStateContext & OutAuxState) const
```

AST · строки 999–1030

```
1001 Записывает в OutInputCmd значение FMoverInputCmdContext()
1004 Записывает в OutSyncState значение FMoverSyncState()
1007 Перебор — for (const FMoverDataPersistence& PersistentSyncEntry : PersistentSyncStateDataTypes)
1009   Если (PersistentSyncEntry.RequiredType.Get())
1011     Вызывает OutSyncState.SyncStateCollection.FindOrAddDataByType(PersistentSyncEntry.RequiredType)
1016 Объявляет — FMoverDefaultSyncState* MoverState = OutSyncState.SyncStateCollection.FindMutableDataByType<FMoverDefaultSyncState>();
1017 Если (MoverState && UpdatedComponent)
1019   Вызывает MoverState->SetTransforms_WorldSpace( UpdatedComponent->GetComponentLocation(), UpdatedComponent->GetComponentRotation(), UpdatedComponent->GetComponentVelocity(), FVector::ZeroVector)
1026 Записывает в OutSyncState.MovementMode значение StartingMovementMode
1028 Записывает в OutAuxState значение FMoverAuxStateContext()
```

<a id="sym-271823"></a>

## UMoverComponent::SetSimulation

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1032 · function

```
void UMoverComponent::SetSimulation(UMoverSimulation & InSimulation)
```

AST · строки 1032–1040

```
1034 Записывает в Simulation значение &InSimulation
1035 Вызывает check(Simulation->RollbackBlackboard != nullptr)
1037 Записывает в SimBlackboard значение InSimulation.GetBlackboard_Mutable()
1039 Записывает в RollbackBlackboardExternalWrapper значение FRollbackBlackboardExternalWrapper(*Simulation->RollbackBlackboard)
```

<a id="sym-271824"></a>

## UMoverComponent::HandleImpact

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1042 · function

```
void UMoverComponent::HandleImpact(FMoverOnImpactParams & ImpactParams)
```

Передаёт управление OnHandleImpact с аргументами ImpactParams. Сам вызов записан как отдельная инструкция.

AST · строки 1042–1045

```
1044 Вызывает OnHandleImpact(ImpactParams)
```

<a id="sym-271825"></a>

## UMoverComponent::OnHandleImpact

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1047 · function

```
void UMoverComponent::OnHandleImpact(const FMoverOnImpactParams & ImpactParams)
```

AST · строки 1047–1050

```
1048 Пустое тело функции.
```

<a id="sym-271826"></a>

## UMoverComponent::UpdateBasedMovementScheduling

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1052 · function

```
void UMoverComponent::UpdateBasedMovementScheduling(const FMoverTickEndData & SimOutput)
```

AST · строки 1052–1102

```
1055 Объявляет — UPrimitiveComponent* SyncStateDynamicBase = nullptr;
1056 Если (const FMoverDefaultSyncState* OutputSyncState = SimOutput.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>())
1058   Если (UBasedMovementUtils::IsADynamicBase(OutputSyncState->GetMovementBase()))
1060     Записывает в SyncStateDynamicBase значение OutputSyncState->GetMovementBase()
1065 Если (MovementBaseDependency && (MovementBaseDependency != SyncStateDynamicBase))
1067   Вызывает UBasedMovementUtils::RemoveTickDependency(BasedMovementTickFunction, MovementBaseDependency)
1068   Записывает в MovementBaseDependency значение nullptr
1071   Вызывает RollbackBlackboardExternalWrapper.TrySet(CommonBlackboard::AccumulatedBasedTransformDelta, FTransform::Identity)
1072   Вызывает OnBasedMovementApplied.Broadcast(FTransform::Identity, GetLastTimeStep())
1076 Если (SyncStateDynamicBase)
1078   Вызывает BasedMovementTickFunction.SetTickFunctionEnable(true)
1080   Если (UBasedMovementUtils::IsBaseSimulatingPhysics(SyncStateDynamicBase))
1082     Записывает в BasedMovementTickFunction.TickGroup значение TG_PostPhysics
1084   Иначе
1086     Записывает в BasedMovementTickFunction.TickGroup значение TG_PrePhysics
1089   Если (MovementBaseDependency == nullptr)
1091     Вызывает UBasedMovementUtils::AddTickDependency(BasedMovementTickFunction, SyncStateDynamicBase)
1092     Записывает в MovementBaseDependency значение SyncStateDynamicBase
1095 Иначе
1097   Вызывает BasedMovementTickFunction.SetTickFunctionEnable(false)
1098   Записывает в MovementBaseDependency значение nullptr
1100   Вызывает SimBlackboard->Invalidate(CommonBlackboard::LastFoundDynamicMovementBase)
```

<a id="sym-271827"></a>

## UMoverComponent::FindDefaultUpdatedComponent

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1105 · function

```
void UMoverComponent::FindDefaultUpdatedComponent()
```

AST · строки 1105–1121

```
1107 Если (!IsValid(UpdatedComponent))
1109   Объявляет — USceneComponent* NewUpdatedComponent = nullptr;
1111   Объявляет — const AActor* MyActor = GetOwner();
1112   Объявляет — const UWorld* MyWorld = GetWorld();
1114   Если (MyActor && MyWorld && MyWorld->IsGameWorld())
1116     Записывает в NewUpdatedComponent значение MyActor->GetRootComponent()
1119   Вызывает SetUpdatedComponent(NewUpdatedComponent)
```

<a id="sym-271828"></a>

## UMoverComponent::FindAndRegisterDefaults

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1124 · function

```
void UMoverComponent::FindAndRegisterDefaults()
```

AST · строки 1124–1132

```
1126 Вызывает FindDefaultUpdatedComponent()
1128 Если (UMoverNetworkPredictionLiaisonComponent* NppBackend = Cast<UMoverNetworkPredictionLiaisonComponent>(BackendLiaisonComp.GetObject()))
1130   Вызывает NppBackend->ResetSimulation()
```

<a id="sym-271829"></a>

## UMoverComponent::UpdateTickRegistration

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1134 · function

```
void UMoverComponent::UpdateTickRegistration()
```

AST · строки 1134–1138

```
1136 Объявляет — const bool bHasUpdatedComponent = (UpdatedComponent != NULL);
1137 Вызывает SetComponentTickEnabled(bHasUpdatedComponent && bAutoActivate)
```

<a id="sym-271830"></a>

## UMoverComponent::OnSimulationRollback

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1140 · function

```
void UMoverComponent::OnSimulationRollback(const FMoverSyncState * SyncState,const FMoverAuxStateContext * AuxState,const FMoverTimeStep & NewBaseTimeStep)
```

AST · строки 1140–1153

```
1142 Вызывает SetFrameStateFromContext(SyncState, AuxState, /* bDueToRollback? */ true)
1146 Объявляет — const FString DebugActorName = FString::Printf(TEXT("%s[%s]"), *GetNameSafe(GetOwner()), GetOwner() && GetOwner()->GetWorld() ? *GetOwner()->GetWorld()->GetOutermost()->GetName() : TEXT("null"));
1147 Объявляет — const FString DebugActorRole = GetOwner() ? UEnum::GetValueAsString(TEXT("Engine.ENetRole"), GetOwner()->GetLocalRole()) : FString(TEXT("null"));
1148 Вызывает MOVER_TAG_LOG(LogMover, "[GT:RollbackNotify] Actor=%s Role=%s Frame=%d IsResim=%d IsRollback=%d | FromFrame=%d FromTimeMs=%.3f", *DebugActorName, *DebugActorRole, NewBaseTimeStep.ServerFrame, (int32)NewBaseTimeStep.bIsResimulating, (int32)true, CachedLastSimTickTimeStep.ServerFrame, CachedLastSimTickTimeStep.BaseSimTimeMs)
1152 Вызывает OnPostSimulationRollback.Broadcast(NewBaseTimeStep, CachedLastSimTickTimeStep)
```

<a id="sym-271831"></a>

## UMoverComponent::PreSave

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1158 · function

```
void UMoverComponent::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 1158–1163

```
1160 Вызывает Super::PreSave(ObjectSaveContext)
1162 Вызывает RefreshSharedSettings()
```

<a id="sym-271832"></a>

## UMoverComponent::PostCDOCompiled

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1165 · function

```
void UMoverComponent::PostCDOCompiled(const FPostCDOCompiledContext & Context)
```

AST · строки 1165–1170

```
1167 Вызывает Super::PostCDOCompiled(Context)
1169 Вызывает RefreshSharedSettings()
```

<a id="sym-271833"></a>

## UMoverComponent::PostEditChangeProperty

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1173 · function

```
void UMoverComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1173–1181

```
1175 Если ((PropertyChangedEvent.Property) && (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UMoverComponent, MovementModes)))
1177   Вызывает RefreshSharedSettings()
1180 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-271834"></a>

## UMoverComponent::PostTransacted

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1184 · function

```
void UMoverComponent::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

AST · строки 1184–1194

```
1186 Вызывает Super::PostTransacted(TransactionEvent)
1188 Если ((TransactionEvent.GetEventType() == ETransactionObjectEventType::Finalized || TransactionEvent.GetEventType() == ETransactionObjectEventType::UndoRedo) && TransactionEvent.HasPropertyChanges() && TransactionEvent.GetChangedProperties().Contains(GET_MEMBER_NAME_CHECKED(UMoverComponent, MovementModes)))
1192   Вызывает RefreshSharedSettings()
```

<a id="sym-271835"></a>

## UMoverComponent::IsDataValid

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1197 · function

```
EDataValidationResult UMoverComponent::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 1197–1207

```
1199 Объявляет — EDataValidationResult Result = Super::IsDataValid(Context);
1201 Если (!ValidateSetup(Context))
1203   Записывает в Result значение EDataValidationResult::Invalid
1206 Возвращает Result
```

<a id="sym-271836"></a>

## UMoverComponent::ValidateSetup

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1210 · function

```
bool UMoverComponent::ValidateSetup(FDataValidationContext & Context) const
```

AST · строки 1210–1408

```
1212 Объявляет — bool bHasMatchingStartingMode = false;
1213 Объявляет — bool bDidFindAnyProblems = false;
1214 Объявляет — bool bIsAsyncBackend = false;
1217 Если (!BackendClass)
1219   Вызывает Context.AddError(FText::Format(LOCTEXT("MissingBackendClassError", "No BackendClass property specified on {0}. Mover actor will not function."), FText::FromString(GetNameSafe(GetOwner()))))
1222   Записывает в bDidFindAnyProblems значение true
1224 Иначе
1224   Если (!BackendClass->ImplementsInterface(UMoverBackendLiaisonInterface::StaticClass()))
1226     Вызывает Context.AddError(FText::Format(LOCTEXT("InvalidBackendClassError", "BackendClass {0} on {1} does not implement IMoverBackendLiaisonInterface. Mover actor will not function."), FText::FromString(BackendClass->GetName()), FText::FromString(GetNameSafe(GetOwner()))))
1230     Записывает в bDidFindAnyProblems значение true
1232   Иначе
1234     Объявляет — IMoverBackendLiaisonInterface* BackendCDOAsInterface = Cast<IMoverBackendLiaisonInterface>(BackendClass->GetDefaultObject());
1235     Если (BackendCDOAsInterface)
1237       Записывает в bIsAsyncBackend значение BackendCDOAsInterface->IsAsync()
1238       Если (BackendCDOAsInterface->ValidateData(Context, *this) == EDataValidationResult::Invalid)
1240         Записывает в bDidFindAnyProblems значение true
1246 Перебор — for (const TPair<FName, TObjectPtr<UBaseMovementMode>>& Element : MovementModes)
1248   Если (StartingMovementMode == Element.Key)
1250     Записывает в bHasMatchingStartingMode значение true
1254   Если (!Element.Value)
1256     Вызывает Context.AddError(FText::Format(LOCTEXT("InvalidMovementModeError", "Invalid movement mode on {0}, mapped as {1}. Mover actor will not function."), FText::FromString(GetNameSafe(GetOwner())), FText::FromName(Element.Key)))
1260     Записывает в bDidFindAnyProblems значение true
1262   Иначе
1262     Если (Element.Value->IsDataValid(Context) == EDataValidationResult::Invalid)
1264       Записывает в bDidFindAnyProblems значение true
1268   Если (Element.Value)
1270     Если (bIsAsyncBackend && !Element.Value->bSupportsAsync)
1272       Вызывает Context.AddError(FText::Format(LOCTEXT("InvalidModeAsyncSupportsError", "Movement mode on {0}, mapped as {1} does not support asynchrony but its backend is asynchronous"), FText::FromString(GetNameSafe(GetOwner())), FText::FromName(Element.Key)))
1276       Записывает в bDidFindAnyProblems значение true
1279     Перебор — for (TSubclassOf<UObject>& Type : Element.Value->SharedSettingsClasses)
1281       Если (Type.Get() == nullptr)
1283         Вызывает Context.AddError(FText::Format(LOCTEXT("InvalidModeSettingsError", "Movement mode on {0}, mapped as {1}, has an invalid SharedSettingsClass. You may need to remove the invalid settings class."), FText::FromString(GetNameSafe(GetOwner())), FText::FromName(Element.Key)))
1287         Записывает в bDidFindAnyProblems значение true
1289       Иначе
1289         Если (FindSharedSettings(Type) == nullptr)
1291           Вызывает Context.AddError(FText::Format(LOCTEXT("MissingModeSettingsError", "Movement mode on {0}, mapped as {1}, is missing its desired SharedSettingsClass {2}. You may need to save the asset and/or recompile."), FText::FromString(GetNameSafe(GetOwner())), FText::FromName(Element.Key), FText::FromString(Type->GetName())))
1296           Записывает в bDidFindAnyProblems значение true
1300     Перебор — for (const UBaseMovementModeTransition* Transition : Element.Value->Transitions)
1302       Если (!IsValid(Transition))
1304         Переходит к следующей итерации — continue;
1307       Если (bIsAsyncBackend && !Transition->bSupportsAsync)
1309         Вызывает Context.AddError(FText::Format(LOCTEXT("InvalidModeTransitionAsyncSupportError", "Transition on mode {0} on {1} does not support asynchrony but its backend is asynchronous"), FText::FromName(Element.Key), FText::FromString(GetNameSafe(GetOwner()))))
1313         Записывает в bDidFindAnyProblems значение true
1316       Перебор — for (const TSubclassOf<UObject>& Type : Transition->SharedSettingsClasses)
1318         Если (Type.Get() == nullptr)
1320           Вызывает Context.AddError(FText::Format(LOCTEXT("InvalidModeTransitionSettingsError", "Transition on mode {0} on {1}, has an invalid SharedSettingsClass. You may need to remove the invalid settings class."), FText::FromName(Element.Key), FText::FromString(GetNameSafe(GetOwner()))))
1324           Записывает в bDidFindAnyProblems значение true
1326         Иначе
1326           Если (FindSharedSettings(Type) == nullptr)
1328             Вызывает Context.AddError(FText::Format(LOCTEXT("MissingModeTransitionSettingsError", "Transition on mode {0} on {1}, is missing its desired SharedSettingsClass {2}. You may need to save the asset and/or recompile."), FText::FromName(Element.Key), FText::FromString(GetNameSafe(GetOwner())), FText::FromString(Type->GetName())))
1333             Записывает в bDidFindAnyProblems значение true
1341 Если (!bHasMatchingStartingMode && StartingMovementMode != NAME_None)
1343   Вызывает Context.AddError(FText::Format(LOCTEXT("InvalidStartingModeError", "Invalid StartingMovementMode {0} specified on {1}. Mover actor will not function."), FText::FromName(StartingMovementMode), FText::FromString(GetNameSafe(GetOwner()))))
1347   Записывает в bDidFindAnyProblems значение true
1351 Перебор — for (const UBaseMovementModeTransition* Transition : Transitions)
1353   Если (!IsValid(Transition))
1355     Вызывает Context.AddError(FText::Format(LOCTEXT("InvalidTransitionError", "Invalid or missing transition object on {0}. Clean up the Transitions array."), FText::FromString(GetNameSafe(GetOwner()))))
1358     Записывает в bDidFindAnyProblems значение true
1359     Переходит к следующей итерации — continue;
1362   Перебор — for (const TSubclassOf<UObject>& Type : Transition->SharedSettingsClasses)
1364     Если (Type.Get() == nullptr)
1366       Вызывает Context.AddError(FText::Format(LOCTEXT("InvalidTransitionSettingsError", "Transition on {0}, has an invalid SharedSettingsClass. You may need to remove the invalid settings class."), FText::FromString(GetNameSafe(GetOwner()))))
1369       Записывает в bDidFindAnyProblems значение true
1371     Иначе
1371       Если (FindSharedSettings(Type) == nullptr)
1373         Вызывает Context.AddError(FText::Format(LOCTEXT("MissingTransitionSettingsError", "Transition on {0}, is missing its desired SharedSettingsClass {2}. You may need to save the asset and/or recompile."), FText::FromString(GetNameSafe(GetOwner())), FText::FromString(Type->GetName())))
1377         Записывает в bDidFindAnyProblems значение true
1383 Перебор — for (const FMoverDataPersistence& PersistentSyncEntry : PersistentSyncStateDataTypes)
1385   Если (!PersistentSyncEntry.RequiredType || !PersistentSyncEntry.RequiredType->IsChildOf(FMoverDataStructBase::StaticStruct()))
1387     Вызывает Context.AddError(FText::Format(LOCTEXT("InvalidSyncStateTypeError", "RequiredType '{0}' is not a valid type or is missing. Must be a child of FMoverDataStructBase."), FText::FromString(GetNameSafe(PersistentSyncEntry.RequiredType))))
1390     Записывает в bDidFindAnyProblems значение true
1395 Если (bHasUpDirectionOverride)
1397   Если (!UpDirectionOverride.IsNormalized())
1399     Вызывает Context.AddError(FText::Format(LOCTEXT("InvalidUpDirectionOverrideError", "UpDirectionOverride {0} needs to be a normalized vector, but it is not. {1}"), FText::FromString(UpDirectionOverride.ToString()), FText::FromString(GetNameSafe(GetOwner()))))
1403     Записывает в bDidFindAnyProblems значение true
1407 Возвращает !bDidFindAnyProblems
```

<a id="sym-271837"></a>

## UMoverComponent::GetStartingMovementModeNames

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1410 · function

```
TArray<FString> UMoverComponent::GetStartingMovementModeNames()
```

AST · строки 1410–1424

```
1412 Объявляет — TArray<FString> PossibleModeNames;
1414 Вызывает PossibleModeNames.Add(TEXT(""))
1416 Перебор — for (const TPair<FName, TObjectPtr<UBaseMovementMode>>& Element : MovementModes)
1418   Объявляет — FString ModeNameAsString;
1419   Вызывает Element.Key.ToString(ModeNameAsString)
1420   Вызывает PossibleModeNames.Add(ModeNameAsString)
1423 Возвращает PossibleModeNames
```

<a id="sym-271838"></a>

## UMoverComponent::PhysicsVolumeChanged

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1429 · function

```
void UMoverComponent::PhysicsVolumeChanged(APhysicsVolume * NewVolume)
```

AST · строки 1429–1434

```
1430 Пустое тело функции.
```

<a id="sym-271839"></a>

## UMoverComponent::RefreshSharedSettings

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1437 · function

```
void UMoverComponent::RefreshSharedSettings()
```

AST · строки 1437–1551

```
1439 Объявляет — TArray<TObjectPtr<UObject>> UnreferencedSettingsObjs = SharedSettings;
1442 Перебор — for (const TPair<FName, TObjectPtr<UBaseMovementMode>>& Element : MovementModes)
1444   Если (UBaseMovementMode* Mode = Element.Value.Get())
1446     Перебор — for (TSubclassOf<UObject>& SharedSettingsType : Mode->SharedSettingsClasses)
1448       Если (SharedSettingsType.Get() == nullptr)
1450         Вызывает UE_LOGF(LogMover, Warning, "Invalid shared setting class detected on Movement Mode %ls.", *Mode->GetName())
1451         Переходит к следующей итерации — continue;
1454       Объявляет — bool bFoundMatchingClass = false;
1455       Перебор — for (const TObjectPtr<UObject>& SettingsObj : SharedSettings)
1457         Если (SettingsObj && SettingsObj->IsA(SharedSettingsType))
1459           Записывает в bFoundMatchingClass значение true
1460           Вызывает UnreferencedSettingsObjs.Remove(SettingsObj)
1461           Выходит из ближайшего цикла или switch — break;
1465       Если (!bFoundMatchingClass)
1467         Объявляет — UObject* NewSettings = NewObject<UObject>(this, SharedSettingsType, NAME_None, GetMaskedFlags(RF_PropagateToSubObjects) | RF_Transactional);
1468         Вызывает SharedSettings.Add(NewSettings)
1472     Перебор — for (const UBaseMovementModeTransition* Transition : Mode->Transitions)
1474       Если (!IsValid(Transition))
1476         Переходит к следующей итерации — continue;
1479       Перебор — for (const TSubclassOf<UObject>& SharedSettingsType : Transition->SharedSettingsClasses)
1481         Если (SharedSettingsType.Get() == nullptr)
1483           Вызывает UE_LOGF(LogMover, Warning, "Invalid shared setting class detected on Transition on Movement Mode %ls.", *Mode->GetName())
1484           Переходит к следующей итерации — continue;
1487         Объявляет — bool bFoundMatchingClass = false;
1488         Перебор — for (const TObjectPtr<UObject>& SettingsObj : SharedSettings)
1490           Если (SettingsObj && SettingsObj->IsA(SharedSettingsType))
1492             Записывает в bFoundMatchingClass значение true
1493             Вызывает UnreferencedSettingsObjs.Remove(SettingsObj)
1494             Выходит из ближайшего цикла или switch — break;
1498         Если (!bFoundMatchingClass)
1500           Объявляет — UObject* NewSettings = NewObject<UObject>(this, SharedSettingsType, NAME_None, GetMaskedFlags(RF_PropagateToSubObjects) | RF_Transactional);
1501           Вызывает SharedSettings.Add(NewSettings)
1508 Перебор — for (const UBaseMovementModeTransition* Transition : Transitions)
1510   Если (!IsValid(Transition))
1512     Переходит к следующей итерации — continue;
1515   Перебор — for (const TSubclassOf<UObject>& SharedSettingsType : Transition->SharedSettingsClasses)
1517     Если (SharedSettingsType.Get() == nullptr)
1519       Вызывает UE_LOGF(LogMover, Warning, "Invalid shared setting class detected on Transition.")
1520       Переходит к следующей итерации — continue;
1523     Объявляет — bool bFoundMatchingClass = false;
1524     Перебор — for (const TObjectPtr<UObject>& SettingsObj : SharedSettings)
1526       Если (SettingsObj && SettingsObj->IsA(SharedSettingsType))
1528         Записывает в bFoundMatchingClass значение true
1529         Вызывает UnreferencedSettingsObjs.Remove(SettingsObj)
1530         Выходит из ближайшего цикла или switch — break;
1534     Если (!bFoundMatchingClass)
1536       Объявляет — UObject* NewSettings = NewObject<UObject>(this, SharedSettingsType, NAME_None, GetMaskedFlags(RF_PropagateToSubObjects) | RF_Transactional);
1537       Вызывает SharedSettings.Add(NewSettings)
1543 Перебор — for (const TObjectPtr<UObject>& SettingsObjToRemove : UnreferencedSettingsObjs)
1545   Вызывает SharedSettings.Remove(SettingsObjToRemove)
1549 Вызывает Algo::Sort(SharedSettings, [](const TObjectPtr<UObject>& LHS, const TObjectPtr<UObject>& RHS) { return (LHS->GetClass()->GetPathName() < RHS.GetClass()->GetPathName()); })
```

<a id="sym-271840"></a>

## UMoverComponent::RefreshSharedSettings::__anonc5902aba0202

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1550 · function

```
UMoverComponent::RefreshSharedSettings::__anonc5902aba0202(const TObjectPtr<UObject>& LHS, const TObjectPtr<UObject>& RHS)
```

Лямбда AST · строки 1550–1550

```
1549 Захват лямбды — []
1550 Возвращает (LHS->GetClass()->GetPathName() < RHS.GetClass()->GetPathName())
```

<a id="sym-271841"></a>

## UMoverComponent::GetRegisteredMoves

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1554 · function

```
const TArray<TObjectPtr<ULayeredMoveLogic>> * UMoverComponent::GetRegisteredMoves() const
```

Применяет унарный оператор & к RegisteredMoves и возвращает результат.

AST · строки 1554–1557

```
1556 Возвращает &RegisteredMoves
```

<a id="sym-271842"></a>

## UMoverComponent::K2_RegisterMove

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1559 · function

```
void UMoverComponent::K2_RegisterMove(TSubclassOf<ULayeredMoveLogic> MoveClass)
```

AST · строки 1559–1570

```
1561 Вызывает MovesPendingUnregistration.Remove(MoveClass)
1562 Если (!MovesPendingRegistration.Contains(MoveClass))
1564   Объявляет — const bool bAlreadyRegistered = RegisteredMoves.ContainsByPredicate([MoveClass](const TObjectPtr<ULayeredMoveLogic>& Move) { return Move->GetClass() == MoveClass; });
1565   Если (!bAlreadyRegistered)
1567     Вызывает MovesPendingRegistration.AddUnique(MoveClass)
```

<a id="sym-271843"></a>

## UMoverComponent::K2_RegisterMove::__anonc5902aba0302

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1564 · function

```
UMoverComponent::K2_RegisterMove::__anonc5902aba0302(const TObjectPtr<ULayeredMoveLogic>& Move)
```

Лямбда AST · строки 1564–1564

```
1564 Захват лямбды — [MoveClass]
1564 Возвращает Move->GetClass() == MoveClass
```

<a id="sym-271844"></a>

## UMoverComponent::K2_RegisterMoves

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1572 · function

```
void UMoverComponent::K2_RegisterMoves(TArray<TSubclassOf<ULayeredMoveLogic>> MoveClasses)
```

AST · строки 1572–1578

```
1574 Перебор — for (const TSubclassOf<ULayeredMoveLogic>& MoveClass : MoveClasses)
1576   Вызывает K2_RegisterMove(MoveClass)
```

<a id="sym-271845"></a>

## UMoverComponent::K2_UnregisterMove

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1580 · function

```
void UMoverComponent::K2_UnregisterMove(TSubclassOf<ULayeredMoveLogic> MoveClass)
```

AST · строки 1580–1591

```
1582 Вызывает MovesPendingRegistration.Remove(MoveClass)
1583 Если (!MovesPendingUnregistration.Contains(MoveClass))
1585   Объявляет — const bool bAlreadyUnregistered = RegisteredMoves.ContainsByPredicate([MoveClass](const TObjectPtr<ULayeredMoveLogic>& Move) { return Move->GetClass() == MoveClass; });
1586   Если (!bAlreadyUnregistered)
1588     Вызывает MovesPendingUnregistration.AddUnique(MoveClass)
```

<a id="sym-271846"></a>

## UMoverComponent::K2_UnregisterMove::__anonc5902aba0402

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1585 · function

```
UMoverComponent::K2_UnregisterMove::__anonc5902aba0402(const TObjectPtr<ULayeredMoveLogic>& Move)
```

Лямбда AST · строки 1585–1585

```
1585 Захват лямбды — [MoveClass]
1585 Возвращает Move->GetClass() == MoveClass
```

<a id="sym-271847"></a>

## UMoverComponent::K2_QueueLayeredMoveActivationWithContext

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1593 · function

```
bool UMoverComponent::K2_QueueLayeredMoveActivationWithContext(TSubclassOf<ULayeredMoveLogic> MoveLogicClass,const int32 & MoveAsRawData)
```

AST · строки 1593–1598

```
1596 Вызывает checkNoEntry()
1597 Возвращает false
```

<a id="sym-271848"></a>

## DEFINE_FUNCTION

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1600 · function

```
DEFINE_FUNCTION(UMoverComponent::execK2_QueueLayeredMoveActivationWithContext)
```

AST · строки 1600–1628

```
1602 Вызывает P_GET_OBJECT(UClass, MoveLogicClass)
1604 Записывает в Stack.MostRecentPropertyAddress значение nullptr
1605 Записывает в Stack.MostRecentPropertyContainer значение nullptr
1606 Вызывает Stack.StepCompiledIn<FStructProperty>(nullptr)
1608 Объявляет — const FStructProperty* MoveActivationProperty = CastField<FStructProperty>(Stack.MostRecentProperty);
1609 Объявляет — uint8* MoveActivationPtr = Stack.MostRecentPropertyAddress;
1611 Объявляет — P_FINISH P_NATIVE_BEGIN;
1616 Объявляет — const bool bHasValidActivationStructProp = MoveActivationProperty && MoveActivationProperty->Struct && MoveActivationProperty->Struct->IsChildOf(FLayeredMoveActivationParams::StaticStruct());
1618 Объявляет — bool bHasValidMoveData = MoveLogicClass && bHasValidActivationStructProp;
1619 Если (bHasValidMoveData)
1621   Объявляет — const FLayeredMoveActivationParams* MoveActivationContext = reinterpret_cast<FLayeredMoveActivationParams*>(MoveActivationPtr);
1622   Записывает в bHasValidMoveData значение P_THIS->MakeAndQueueLayeredMove(MoveLogicClass, MoveActivationContext)
1625 Записывает в *(bool*)RESULT_PARAM значение bHasValidMoveData
1627 Операция — P_NATIVE_END
```

<a id="sym-271849"></a>

## UMoverComponent::QueueLayeredMoveActivation

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1630 · function

```
bool UMoverComponent::QueueLayeredMoveActivation(TSubclassOf<ULayeredMoveLogic> MoveLogicClass)
```

Возвращает результат MakeAndQueueLayeredMove с аргументами MoveLogicClass, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1630–1633

```
1632 Возвращает MakeAndQueueLayeredMove(MoveLogicClass, nullptr)
```

<a id="sym-271850"></a>

## UMoverComponent::K2_QueueLayeredMove

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1635 · function

```
void UMoverComponent::K2_QueueLayeredMove(const int32 & MoveAsRawData)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1635–1639

```
1638 Вызывает checkNoEntry()
```

<a id="sym-271851"></a>

## DEFINE_FUNCTION

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1641 · function

```
DEFINE_FUNCTION(UMoverComponent::execK2_QueueLayeredMove)
```

AST · строки 1641–1664

```
1643 Вызывает Stack.StepCompiledIn<FStructProperty>(nullptr)
1644 Объявляет — void* MovePtr = Stack.MostRecentPropertyAddress;
1645 Объявляет — FStructProperty* StructProp = CastField<FStructProperty>(Stack.MostRecentProperty);
1647 Операция — P_FINISH
1649 Операция — P_NATIVE_BEGIN
1651 Объявляет — const bool bHasValidStructProp = StructProp && StructProp->Struct && StructProp->Struct->IsChildOf(FLayeredMoveBase::StaticStruct());
1653 Если (ensureMsgf((bHasValidStructProp && MovePtr), TEXT("An invalid type (%s) was sent to a QueueLayeredMove node. A struct derived from FLayeredMoveBase is required. No layered move will be queued."), StructProp ? *GetNameSafe(StructProp->Struct) : *Stack.MostRecentProperty->GetClass()->GetName()))
1657   Объявляет — FLayeredMoveBase* MoveAsBasePtr = reinterpret_cast<FLayeredMoveBase*>(MovePtr);
1658   Объявляет — FLayeredMoveBase* ClonedMove = MoveAsBasePtr->Clone();
1660   Вызывает P_THIS->QueueLayeredMove(TSharedPtr<FLayeredMoveBase>(ClonedMove))
1663 Операция — P_NATIVE_END
```

<a id="sym-271852"></a>

## UMoverComponent::ScheduleLayeredMove

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1666 · function

```
void UMoverComponent::ScheduleLayeredMove(TSharedPtr<FLayeredMoveBase> LayeredMove)
```

AST · строки 1666–1680

```
1668 Вызывает ensureMsgf(IsInGameThread(), TEXT("UMoverComponent::ScheduleLayeredMove should only be called from the game thread. Inspect code for incorrect calls."))
1669 Объявляет — FMoverTimeStep TimeStep;
1670 Если (ensureMsgf(BackendLiaisonComp, TEXT("UMoverComponent::ScheduleLayeredMove was unexpectedly called with a null backend liaison component. The move will be ignored.")))
1672   Если (ensure(LayeredMove.IsValid()))
1674     Записывает в TimeStep.BaseSimTimeMs значение BackendLiaisonComp->GetCurrentSimTimeMs()
1675     Записывает в TimeStep.ServerFrame значение BackendLiaisonComp->GetCurrentSimFrame()
1677     Вызывает QueueScheduledLayeredMove(UE::Mover::MakeScheduledMove(BackendLiaisonComp, TimeStep, LayeredMove))
```

<a id="sym-271853"></a>

## UMoverComponent::QueueLayeredMove

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1682 · function

```
void UMoverComponent::QueueLayeredMove(TSharedPtr<FLayeredMoveBase> LayeredMove)
```

AST · строки 1682–1698

```
1687 Объявляет — FMoverTimeStep TimeStep;
1688 Если (ensureMsgf(BackendLiaisonComp, TEXT("UMoverComponent::QueueLayeredMove was unexpectedly called with a null backend liaison component. The move will be ignored.")))
1690   Если (ensure(LayeredMove.IsValid()))
1692     Записывает в TimeStep.BaseSimTimeMs значение BackendLiaisonComp->GetCurrentSimTimeMs()
1693     Записывает в TimeStep.ServerFrame значение BackendLiaisonComp->GetCurrentSimFrame()
1695     Вызывает QueueScheduledLayeredMove(UE::Mover::MakeScheduledMoveForNextFrame(BackendLiaisonComp, TimeStep, LayeredMove))
```

<a id="sym-271854"></a>

## UMoverComponent::QueueScheduledLayeredMove

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1700 · function

```
void UMoverComponent::QueueScheduledLayeredMove(const FScheduledLayeredMove & ScheduledLayeredMove)
```

AST · строки 1700–1712

```
1702 Если (Simulation)
1704   Вызывает Simulation->QueueLayeredMove(ScheduledLayeredMove)
1707 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1708   Объявляет — ENetMode NetMode = GetWorld() ? GetWorld()->GetNetMode() : NM_MAX;
1709   Вызывает UE_LOGF(LogMover, Verbose, "(%ls) UMoverComponent::QueueScheduledLayeredMove: %ls thread queueing a layered move scheduled at [%ls]: %ls.", *ToString(NetMode), IsInGameThread() ? TEXT("Game") : TEXT("Physics"), *ScheduledLayeredMove.SchedulingInfo.ToString(), ScheduledLayeredMove.Move.IsValid() ? *ScheduledLayeredMove.Move->ToSimpleString() : TEXT("INVALID MOVE"))
```

<a id="sym-271855"></a>

## UMoverComponent::K2_QueueMovementModifier

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1714 · function

```
FMovementModifierHandle UMoverComponent::K2_QueueMovementModifier(const int32 & MoveAsRawData)
```

AST · строки 1714–1719

```
1717 Вызывает checkNoEntry()
1718 Возвращает 0
```

<a id="sym-271856"></a>

## DEFINE_FUNCTION

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1721 · function

```
DEFINE_FUNCTION(UMoverComponent::execK2_QueueMovementModifier)
```

AST · строки 1721–1745

```
1723 Вызывает Stack.StepCompiledIn<FStructProperty>(nullptr)
1724 Объявляет — void* MovePtr = Stack.MostRecentPropertyAddress;
1725 Объявляет — FStructProperty* StructProp = CastField<FStructProperty>(Stack.MostRecentProperty);
1727 Операция — P_FINISH
1729 Операция — P_NATIVE_BEGIN
1731 Объявляет — const bool bHasValidStructProp = StructProp && StructProp->Struct && StructProp->Struct->IsChildOf(FMovementModifierBase::StaticStruct());
1733 Если (ensureMsgf((bHasValidStructProp && MovePtr), TEXT("An invalid type (%s) was sent to a QueueMovementModifier node. A struct derived from FMovementModifierBase is required. No modifier will be queued."), StructProp ? *GetNameSafe(StructProp->Struct) : *Stack.MostRecentProperty->GetClass()->GetName()))
1737   Объявляет — FMovementModifierBase* MoveAsBasePtr = reinterpret_cast<FMovementModifierBase*>(MovePtr);
1738   Объявляет — FMovementModifierBase* ClonedMove = MoveAsBasePtr->Clone();
1740   Объявляет — FMovementModifierHandle ModifierID = P_THIS->QueueMovementModifier(TSharedPtr<FMovementModifierBase>(ClonedMove));
1741   Записывает в *static_cast<FMovementModifierHandle*>(RESULT_PARAM) значение ModifierID
1744 Операция — P_NATIVE_END
```

<a id="sym-271857"></a>

## UMoverComponent::QueueMovementModifier

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1747 · function

```
FMovementModifierHandle UMoverComponent::QueueMovementModifier(TSharedPtr<FMovementModifierBase> Modifier)
```

AST · строки 1747–1755

```
1749 Если (Simulation)
1751   Возвращает Simulation->QueueMovementModifier(Modifier)
1754 Возвращает FMovementModifierHandle(MODIFIER_INVALID_HANDLE)
```

<a id="sym-271858"></a>

## UMoverComponent::CancelModifierFromHandle

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1757 · function

```
void UMoverComponent::CancelModifierFromHandle(FMovementModifierHandle ModifierHandle)
```

AST · строки 1757–1763

```
1759 Если (Simulation)
1761   Вызывает Simulation->CancelModifierFromHandle(ModifierHandle)
```

<a id="sym-271859"></a>

## UMoverComponent::CancelFeaturesWithTag

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1765 · function

```
void UMoverComponent::CancelFeaturesWithTag(FGameplayTag TagToCancel,bool bRequireExactMatch)
```

AST · строки 1765–1771

```
1767 Если (Simulation)
1769   Вызывает Simulation->CancelFeaturesWithTag(TagToCancel, bRequireExactMatch)
```

<a id="sym-271860"></a>

## UMoverComponent::HasFeaturesWithTag

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1773 · function

```
bool UMoverComponent::HasFeaturesWithTag(FGameplayTag TagToMatch,bool bRequireExactMatch) const
```

AST · строки 1773–1781

```
1775 Если (Simulation)
1777   Возвращает Simulation->HasFeaturesWithTag(TagToMatch, bRequireExactMatch)
1780 Возвращает false
```

<a id="sym-271861"></a>

## UMoverComponent::K2_QueueInstantMovementEffect

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1783 · function

```
void UMoverComponent::K2_QueueInstantMovementEffect(const int32 & EffectAsRawData)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1783–1787

```
1786 Вызывает checkNoEntry()
```

<a id="sym-271862"></a>

## DEFINE_FUNCTION

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1789 · function

```
DEFINE_FUNCTION(UMoverComponent::execK2_QueueInstantMovementEffect)
```

AST · строки 1789–1812

```
1791 Вызывает Stack.StepCompiledIn<FStructProperty>(nullptr)
1792 Объявляет — void* EffectPtr = Stack.MostRecentPropertyAddress;
1793 Объявляет — FStructProperty* StructProp = CastField<FStructProperty>(Stack.MostRecentProperty);
1795 Операция — P_FINISH
1797 Операция — P_NATIVE_BEGIN
1799 Объявляет — const bool bHasValidStructProp = StructProp && StructProp->Struct && StructProp->Struct->IsChildOf(FInstantMovementEffect::StaticStruct());
1801 Если (ensureMsgf((bHasValidStructProp && EffectPtr), TEXT("An invalid type (%s) was sent to a QueueInstantMovementEffect node. A struct derived from FInstantMovementEffect is required. No Movement Effect will be queued."), StructProp ? *GetNameSafe(StructProp->Struct) : *Stack.MostRecentProperty->GetClass()->GetName()))
1805   Объявляет — FInstantMovementEffect* EffectAsBasePtr = reinterpret_cast<FInstantMovementEffect*>(EffectPtr);
1806   Объявляет — FInstantMovementEffect* ClonedMove = EffectAsBasePtr->Clone();
1808   Вызывает P_THIS->QueueInstantMovementEffect(TSharedPtr<FInstantMovementEffect>(ClonedMove))
1811 Операция — P_NATIVE_END
```

<a id="sym-271863"></a>

## UMoverComponent::K2_ScheduleInstantMovementEffect

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1814 · function

```
void UMoverComponent::K2_ScheduleInstantMovementEffect(const int32 & EffectAsRawData)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1814–1818

```
1817 Вызывает checkNoEntry()
```

<a id="sym-271864"></a>

## DEFINE_FUNCTION

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1820 · function

```
DEFINE_FUNCTION(UMoverComponent::execK2_ScheduleInstantMovementEffect)
```

AST · строки 1820–1843

```
1822 Вызывает Stack.StepCompiledIn<FStructProperty>(nullptr)
1823 Объявляет — void* EffectPtr = Stack.MostRecentPropertyAddress;
1824 Объявляет — FStructProperty* StructProp = CastField<FStructProperty>(Stack.MostRecentProperty);
1826 Операция — P_FINISH
1828 Операция — P_NATIVE_BEGIN
1830 Объявляет — const bool bHasValidStructProp = StructProp && StructProp->Struct && StructProp->Struct->IsChildOf(FInstantMovementEffect::StaticStruct());
1832 Если (ensureMsgf((bHasValidStructProp && EffectPtr), TEXT("An invalid type (%s) was sent to a QueueInstantMovementEffect node. A struct derived from FInstantMovementEffect is required. No Movement Effect will be queued."), StructProp ? *GetNameSafe(StructProp->Struct) : *Stack.MostRecentProperty->GetClass()->GetName()))
1836   Объявляет — FInstantMovementEffect* EffectAsBasePtr = reinterpret_cast<FInstantMovementEffect*>(EffectPtr);
1837   Объявляет — FInstantMovementEffect* ClonedMove = EffectAsBasePtr->Clone();
1839   Вызывает P_THIS->ScheduleInstantMovementEffect(TSharedPtr<FInstantMovementEffect>(ClonedMove))
1842 Операция — P_NATIVE_END
```

<a id="sym-271865"></a>

## UMoverComponent::ScheduleInstantMovementEffect

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1845 · function

```
void UMoverComponent::ScheduleInstantMovementEffect(TSharedPtr<FInstantMovementEffect> InstantMovementEffect)
```

AST · строки 1845–1859

```
1847 Вызывает ensureMsgf(IsInGameThread(), TEXT("UMoverComponent::ScheduleInstantMovementEffect should only be called from the game thread. Inspect code for incorrect calls."))
1848 Объявляет — FMoverTimeStep TimeStep;
1849 Если (ensureMsgf(BackendLiaisonComp, TEXT("UMoverComponent::ScheduleInstantMovementEffect was unexpectedly called with a null backend liaison component. The instant movement effect will be ignored.")))
1851   Если (ensure(InstantMovementEffect.IsValid()))
1853     Записывает в TimeStep.BaseSimTimeMs значение BackendLiaisonComp->GetCurrentSimTimeMs()
1854     Записывает в TimeStep.ServerFrame значение BackendLiaisonComp->GetCurrentSimFrame()
1856     Вызывает QueueScheduledInstantMovementEffect(UE::Mover::MakeScheduledEffect(BackendLiaisonComp, TimeStep, InstantMovementEffect))
```

<a id="sym-271866"></a>

## UMoverComponent::QueueInstantMovementEffect_Internal

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1861 · function

```
void UMoverComponent::QueueInstantMovementEffect_Internal(const FMoverTimeStep & TimeStep,TSharedPtr<FInstantMovementEffect> InstantMovementEffect)
```

AST · строки 1861–1867

```
1863 Если (ensureMsgf(BackendLiaisonComp, TEXT("UMoverComponent::QueueInstantMovementEffect_Internal was unexpectedly called with a null backend liaison component. The instant movement effect will be ignored.")))
1865   Вызывает QueueScheduledInstantMovementEffect(UE::Mover::MakeScheduledEffect(BackendLiaisonComp, TimeStep, InstantMovementEffect))
```

<a id="sym-271867"></a>

## UMoverComponent::QueueInstantMovementEffect

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1869 · function

```
void UMoverComponent::QueueInstantMovementEffect(TSharedPtr<FInstantMovementEffect> InstantMovementEffect)
```

AST · строки 1869–1883

```
1871 Вызывает ensureMsgf(IsInGameThread(), TEXT("UMoverComponent::QueueInstantMovementEffect(TSharedPtr<FInstantMovementEffect>) should only be called from the game thread. Inspect code for incorrect calls."))
1872 Объявляет — FMoverTimeStep TimeStep;
1873 Если (ensureMsgf(BackendLiaisonComp, TEXT("UMoverComponent::QueueInstantMovementEffect was unexpectedly called with a null backend liaison component. The instant movement effect will be ignored.")))
1875   Если (ensure(InstantMovementEffect.IsValid()))
1877     Записывает в TimeStep.BaseSimTimeMs значение BackendLiaisonComp->GetCurrentSimTimeMs()
1878     Записывает в TimeStep.ServerFrame значение BackendLiaisonComp->GetCurrentSimFrame()
1880     Вызывает QueueScheduledInstantMovementEffect(UE::Mover::MakeScheduledEffectForNextFrame(BackendLiaisonComp, TimeStep, InstantMovementEffect))
```

<a id="sym-271868"></a>

## UMoverComponent::QueueScheduledInstantMovementEffect

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1885 · function

```
void UMoverComponent::QueueScheduledInstantMovementEffect(const FScheduledInstantMovementEffect & InstantMovementEffect)
```

AST · строки 1885–1897

```
1887 Если (Simulation)
1889   Вызывает Simulation->QueueInstantMovementEffect(InstantMovementEffect)
1892 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1893   Объявляет — ENetMode NetMode = GetWorld() ? GetWorld()->GetNetMode() : NM_MAX;
1894   Вызывает UE_LOGF(LogMover, Verbose, "(%ls) UMoverComponent::QueueScheduledInstantMovementEffect: %ls thread queueing an instant movement effect scheduled at [%ls]: %ls.", *ToString(NetMode), IsInGameThread() ? TEXT("Game") : TEXT("Physics"), *InstantMovementEffect.SchedulingInfo.ToString(), InstantMovementEffect.Effect.IsValid() ? *InstantMovementEffect.Effect->ToSimpleString() : TEXT("INVALID INSTANT EFFECT"))
```

<a id="sym-271869"></a>

## UMoverComponent::FindMovementModeByName

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1899 · function

```
UBaseMovementMode * UMoverComponent::FindMovementModeByName(FName MovementModeName) const
```

AST · строки 1899–1906

```
1901 Если (const TObjectPtr<UBaseMovementMode>* FoundMode = MovementModes.Find(MovementModeName))
1903   Возвращает *FoundMode
1905 Возвращает nullptr
```

<a id="sym-271870"></a>

## UMoverComponent::K2_FindActiveLayeredMove

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1908 · function

```
void UMoverComponent::K2_FindActiveLayeredMove(bool & DidSucceed,int32 & TargetAsRawBytes) const
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1908–1912

```
1911 Вызывает checkNoEntry()
```

<a id="sym-271871"></a>

## DEFINE_FUNCTION

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1914 · function

```
DEFINE_FUNCTION(UMoverComponent::execK2_FindActiveLayeredMove)
```

AST · строки 1914–1968

```
1916 Вызывает P_GET_UBOOL_REF(DidSucceed)
1918 Записывает в Stack.MostRecentPropertyAddress значение nullptr
1919 Записывает в Stack.MostRecentPropertyContainer значение nullptr
1920 Вызывает Stack.StepCompiledIn<FStructProperty>(nullptr)
1922 Объявляет — void* MovePtr = Stack.MostRecentPropertyAddress;
1923 Объявляет — FStructProperty* StructProp = CastField<FStructProperty>(Stack.MostRecentProperty);
1925 Операция — P_FINISH
1927 Записывает в DidSucceed значение false
1929 Если (!MovePtr)
1931   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AbortExecution, LOCTEXT("MoverComponent_GetActiveLayeredMove_UnresolvedTarget", "Failed to resolve the OutLayeredMove for GetActiveLayeredMove") );
1936   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
1938 Иначе
1938   Если (!StructProp)
1940     Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AbortExecution, LOCTEXT("MoverComponent_GetActiveLayeredMove_TargetNotStruct", "GetActiveLayeredMove: Target for OutLayeredMove is not a valid type. It must be a Struct and a child of FLayeredMoveBase.") );
1945     Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
1947   Иначе
1947     Если (!StructProp->Struct || !StructProp->Struct->IsChildOf(FLayeredMoveBase::StaticStruct()))
1949       Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AbortExecution, LOCTEXT("MoverComponent_GetActiveLayeredMove_BadType", "GetActiveLayeredMove: Target for OutLayeredMove is not a valid type. Must be a child of FLayeredMoveBase.") );
1954       Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
1956     Иначе
1958       Операция — P_NATIVE_BEGIN
1960       Если (const FLayeredMoveBase* FoundActiveMove = P_THIS->FindActiveLayeredMoveByType(StructProp->Struct))
1962         Вызывает StructProp->Struct->CopyScriptStruct(MovePtr, FoundActiveMove)
1963         Записывает в DidSucceed значение true
1966       Операция — P_NATIVE_END
```

<a id="sym-271872"></a>

## UMoverComponent::FindActiveLayeredMoveByType

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1970 · function

```
const FLayeredMoveBase * UMoverComponent::FindActiveLayeredMoveByType(const UScriptStruct * LayeredMoveStructType) const
```

AST · строки 1970–1974

```
1972 Объявляет — const FMoverSyncState& CachedSyncState = MoverSyncStateDoubleBuffer.GetReadable();
1973 Возвращает CachedSyncState.LayeredMoves.FindActiveMove(LayeredMoveStructType)
```

<a id="sym-271873"></a>

## UMoverComponent::QueueNextMode

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1976 · function

```
void UMoverComponent::QueueNextMode(FName DesiredModeName,bool bShouldReenter)
```

Передаёт управление DoQueueNextMode с аргументами DesiredModeName, bShouldReenter. Сам вызов записан как отдельная инструкция.

AST · строки 1976–1979

```
1978 Вызывает DoQueueNextMode(DesiredModeName, bShouldReenter)
```

<a id="sym-271874"></a>

## UMoverComponent::DoQueueNextMode

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1981 · function

```
void UMoverComponent::DoQueueNextMode(FName DesiredModeName,bool bShouldReenter)
```

AST · строки 1981–1987

```
1983 Если (HasBegunPlay() && Simulation)
1985   Вызывает Simulation->QueueNextMode({ DesiredModeName, bShouldReenter })
```

<a id="sym-271875"></a>

## UMoverComponent::AddMovementModeFromClass

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 1989 · function

```
UBaseMovementMode * UMoverComponent::AddMovementModeFromClass(FName ModeName,TSubclassOf<UBaseMovementMode> MovementMode)
```

AST · строки 1989–2004

```
1991 Если (!MovementMode)
1993   Вызывает UE_LOGF(LogMover, Warning, "Attempted to add a movement mode that wasn't valid. AddMovementModeFromClass will not add anything. (%ls)", *GetNameSafe(GetOwner()))
1994   Возвращает nullptr
1996 Если (MovementMode->HasAnyClassFlags(CLASS_Abstract))
1998   Вызывает UE_LOGF(LogMover, Warning, "The Movement Mode class (%ls) is abstract and is not a valid class to instantiate. AddMovementModeFromClass will not do anything. (%ls)", *GetNameSafe(MovementMode), *GetNameSafe(GetOwner()))
1999   Возвращает nullptr
2002 Объявляет — TObjectPtr<UBaseMovementMode> AddedMovementMode = NewObject<UBaseMovementMode>(this, MovementMode);
2003 Возвращает AddMovementModeFromObject(ModeName, AddedMovementMode) ? AddedMovementMode : nullptr
```

<a id="sym-271876"></a>

## UMoverComponent::AddMovementModeFromObject

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2006 · function

```
bool UMoverComponent::AddMovementModeFromObject(FName ModeName,UBaseMovementMode * MovementMode)
```

AST · строки 2006–2046

```
2008 Если (MovementMode)
2010   Если (MovementMode->GetClass()->HasAnyClassFlags(CLASS_Abstract))
2012     Вызывает UE_LOGF(LogMover, Warning, "The Movement Mode class (%ls) is abstract and is not a valid class to instantiate. AddMovementModeFromObject will not do anything. (%ls)", *GetNameSafe(MovementMode), *GetNameSafe(GetOwner()))
2013     Возвращает false
2016   Если (TObjectPtr<UBaseMovementMode>* FoundMovementMode = MovementModes.Find(ModeName))
2018     Если (FoundMovementMode->Get()->GetClass() == MovementMode->GetClass())
2020       Вызывает UE_LOGF(LogMover, Warning, "Added the same movement mode (%ls) for a movement mode name (%ls). AddMovementModeFromObject will add the mode but is likely unwanted/unnecessary behavior. (%ls)", *GetNameSafe(MovementMode), *ModeName.ToString(), *GetNameSafe(GetOwner()))
2023     Вызывает RemoveMovementMode(ModeName)
2026   Если (MovementMode->GetOuter() != this)
2028     Вызывает UE_LOGF(LogMover, Verbose, "Movement modes are expected to be parented to the MoverComponent. The %ls movement mode was reparented to %ls! (%ls)", *GetNameSafe(MovementMode), *GetNameSafe(this), *GetNameSafe(GetOwner()))
2029     Вызывает MovementMode->Rename(nullptr, this, REN_DoNotDirty | REN_NonTransactional)
2032   Вызывает MovementModes.Add(ModeName, MovementMode)
2034   Если (Simulation)
2036     Вызывает Simulation->RegisterMovementMode({ ModeName, MovementMode, false })
2039 Иначе
2041   Вызывает UE_LOGF(LogMover, Warning, "Attempted to add %ls movement mode that wasn't valid to %ls. AddMovementModeFromObject did not add anything. (%ls)", *GetNameSafe(MovementMode), *GetNameSafe(this), *GetNameSafe(GetOwner()))
2042   Возвращает false
2045 Возвращает true
```

<a id="sym-271877"></a>

## UMoverComponent::RemoveMovementMode

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2048 · function

```
bool UMoverComponent::RemoveMovementMode(FName ModeName)
```

AST · строки 2048–2063

```
2050 Объявляет — TObjectPtr<UBaseMovementMode>* ModeToRemove = MovementModes.Find(ModeName);
2051 Объявляет — const bool ModeRemoved = MovementModes.Remove(ModeName) > 0;
2052 Если (ModeRemoved && ModeToRemove)
2054   Если (Simulation)
2056     Вызывает Simulation->UnregisterMovementMode({ ModeName })
2059   Вызывает ModeToRemove->Get()->ConditionalBeginDestroy()
2062 Возвращает ModeRemoved
```

<a id="sym-271878"></a>

## ConvertLocalRootMotionToAltWorldSpace

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2067 · function

```
FTransform ConvertLocalRootMotionToAltWorldSpace(const FTransform & LocalRootMotionTransform,const FTransform & AltWorldspaceTransform,const USceneComponent & RelativeComp)
```

AST · строки 2067–2080

```
2069 Объявляет — const FTransform TrueActorToWorld = RelativeComp.GetOwner()->GetTransform();
2070 Объявляет — const FTransform RelativeCompToActor = TrueActorToWorld.GetRelativeTransform(RelativeComp.GetComponentTransform());
2072 Объявляет — const FTransform AltComponentWorldTransform = RelativeCompToActor.Inverse() * AltWorldspaceTransform;
2074 Объявляет — const FTransform NewComponentToWorld = LocalRootMotionTransform * AltComponentWorldTransform;
2075 Объявляет — const FTransform NewActorTransform = RelativeCompToActor * NewComponentToWorld;
2077 Объявляет — FTransform ActorDeltaTransform = NewActorTransform.GetRelativeTransform(AltWorldspaceTransform);
2079 Возвращает FTransform(ActorDeltaTransform.GetRotation(), NewActorTransform.GetTranslation() - AltWorldspaceTransform.GetTranslation())
```

<a id="sym-271879"></a>

## UMoverComponent::ConvertLocalRootMotionToWorld

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2082 · function

```
FTransform UMoverComponent::ConvertLocalRootMotionToWorld(const FTransform & LocalRootMotionTransform,float DeltaSeconds,const FTransform * AlternateActorToWorld,const FMotionWarpingUpdateContext * OptionalWarpingContext) const
```

AST · строки 2082–2118

```
2085 Объявляет — const FTransform ProcessedLocalRootMotion = ProcessLocalRootMotionDelegate.IsBound() ? ProcessLocalRootMotionDelegate.Execute(LocalRootMotionTransform, DeltaSeconds, OptionalWarpingContext) : LocalRootMotionTransform;
2090 Объявляет — FTransform WorldSpaceRootMotion;
2092 Если (USkeletalMeshComponent* SkeletalMesh = GetPrimaryVisualComponent<USkeletalMeshComponent>())
2094   Если (AlternateActorToWorld)
2096     Записывает в WorldSpaceRootMotion значение ConvertLocalRootMotionToAltWorldSpace(ProcessedLocalRootMotion, *AlternateActorToWorld, *SkeletalMesh)
2098   Иначе
2100     Записывает в WorldSpaceRootMotion значение SkeletalMesh->ConvertLocalRootMotionToWorld(ProcessedLocalRootMotion)
2103 Иначе
2105   Объявляет — const FTransform PresentationActorToWorldTransform = AlternateActorToWorld ? *AlternateActorToWorld : GetOwner()->GetTransform();
2106   Объявляет — const FVector DeltaWorldTranslation = ProcessedLocalRootMotion.GetTranslation() - PresentationActorToWorldTransform.GetTranslation();
2108   Объявляет — const FQuat NewWorldRotation = PresentationActorToWorldTransform.GetRotation() * ProcessedLocalRootMotion.GetRotation();
2109   Объявляет — const FQuat DeltaWorldRotation = NewWorldRotation * PresentationActorToWorldTransform.GetRotation().Inverse();
2111   Вызывает WorldSpaceRootMotion.SetComponents(DeltaWorldRotation, DeltaWorldTranslation, FVector::OneVector)
2115 Возвращает ProcessWorldRootMotionDelegate.IsBound() ? ProcessWorldRootMotionDelegate.Execute(WorldSpaceRootMotion, DeltaSeconds, OptionalWarpingContext) : WorldSpaceRootMotion
```

<a id="sym-271880"></a>

## UMoverComponent::GetUpdatedComponentTransform

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2121 · function

```
FTransform UMoverComponent::GetUpdatedComponentTransform() const
```

AST · строки 2121–2128

```
2123 Если (UpdatedComponent)
2125   Возвращает UpdatedComponent->GetComponentTransform()
2127 Возвращает FTransform::Identity
```

<a id="sym-271881"></a>

## UMoverComponent::SetUpdatedComponent

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2131 · function

```
void UMoverComponent::SetUpdatedComponent(USceneComponent * NewUpdatedComponent)
```

AST · строки 2131–2175

```
2134 Если (UpdatedComponent)
2136   Вызывает UpdatedComponent->SetShouldUpdatePhysicsVolume(false)
2137   Вызывает UpdatedComponent->SetPhysicsVolume(nullptr, true)
2138   Вызывает UpdatedComponent->PhysicsVolumeChangedDelegate.RemoveDynamic(this, &UMoverComponent::PhysicsVolumeChanged)
2141   Вызывает UpdatedComponent->PrimaryComponentTick.RemovePrerequisite(this, PrimaryComponentTick)
2144 Если (UpdatedCompAsPrimitive)
2146   Вызывает UpdatedCompAsPrimitive->OnComponentBeginOverlap.RemoveDynamic(this, &UMoverComponent::OnBeginOverlap)
2150 Записывает в UpdatedComponent значение GetValid(NewUpdatedComponent)
2151 Записывает в UpdatedCompAsPrimitive значение Cast<UPrimitiveComponent>(UpdatedComponent)
2154 Если (IsValid(UpdatedComponent))
2156   Вызывает UpdatedComponent->SetShouldUpdatePhysicsVolume(true)
2157   Вызывает UpdatedComponent->PhysicsVolumeChangedDelegate.AddUniqueDynamic(this, &UMoverComponent::PhysicsVolumeChanged)
2159   Если (!bInOnRegister && !bInInitializeComponent)
2162     Вызывает UpdatedComponent->UpdatePhysicsVolume(true)
2166   Вызывает UpdatedComponent->PrimaryComponentTick.AddPrerequisite(this, PrimaryComponentTick)
2169 Если (IsValid(UpdatedCompAsPrimitive))
2171   Вызывает UpdatedCompAsPrimitive->OnComponentBeginOverlap.AddDynamic(this, &UMoverComponent::OnBeginOverlap)
2174 Вызывает UpdateTickRegistration()
```

<a id="sym-271882"></a>

## UMoverComponent::GetUpdatedComponent

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2178 · function

```
USceneComponent * UMoverComponent::GetUpdatedComponent() const
```

Возвращает результат UpdatedComponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2178–2181

```
2180 Возвращает UpdatedComponent.Get()
```

<a id="sym-271883"></a>

## UMoverComponent::GetPrimaryVisualComponent

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2183 · function

```
USceneComponent * UMoverComponent::GetPrimaryVisualComponent() const
```

Возвращает результат PrimaryVisualComponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2183–2186

```
2185 Возвращает PrimaryVisualComponent.Get()
```

<a id="sym-271884"></a>

## UMoverComponent::SetPrimaryVisualComponent

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2188 · function

```
void UMoverComponent::SetPrimaryVisualComponent(USceneComponent * SceneComponent)
```

AST · строки 2188–2201

```
2190 Если (SceneComponent && ensureMsgf(SceneComponent->GetOwner() == GetOwner(), TEXT("Primary visual component must be owned by the same actor. MoverComp owner: %s  VisualComp owner: %s"), *GetNameSafe(GetOwner()), *GetNameSafe(SceneComponent->GetOwner())))
2193   Записывает в PrimaryVisualComponent значение SceneComponent
2194   Записывает в BaseVisualComponentTransform значение SceneComponent->GetRelativeTransform()
2196 Иначе
2198   Записывает в PrimaryVisualComponent значение nullptr
2199   Записывает в BaseVisualComponentTransform значение FTransform::Identity
```

<a id="sym-271885"></a>

## UMoverComponent::GetVelocity

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2203 · function

```
FVector UMoverComponent::GetVelocity() const
```

AST · строки 2203–2211

```
2205 Если (LastMoverDefaultSyncState)
2207   Возвращает LastMoverDefaultSyncState->GetVelocity_WorldSpace()
2210 Возвращает FVector::ZeroVector
```

<a id="sym-271886"></a>

## UMoverComponent::GetMovementIntent

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2214 · function

```
FVector UMoverComponent::GetMovementIntent() const
```

AST · строки 2214–2222

```
2216 Если (LastMoverDefaultSyncState)
2218   Возвращает LastMoverDefaultSyncState->GetIntent_WorldSpace()
2221 Возвращает FVector::ZeroVector
```

<a id="sym-271887"></a>

## UMoverComponent::GetTargetOrientation

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2225 · function

```
FRotator UMoverComponent::GetTargetOrientation() const
```

AST · строки 2225–2245

```
2228 Объявляет — const FMoverInputCmdContext& LastInputCmd = GetLastInputCmd();
2229 Если (const FCharacterDefaultInputs* MoverInputs = LastInputCmd.InputCollection.FindDataByType<FCharacterDefaultInputs>())
2231   Объявляет — const FVector TargetOrientationDir = MoverInputs->GetOrientationIntentDir_WorldSpace();
2233   Если (!TargetOrientationDir.IsNearlyZero())
2235     Возвращает TargetOrientationDir.ToOrientationRotator()
2239 Если (LastMoverDefaultSyncState)
2241   Возвращает LastMoverDefaultSyncState->GetOrientation_WorldSpace()
2244 Возвращает GetOwner() ? GetOwner()->GetActorRotation() : FRotator::ZeroRotator
```

<a id="sym-271888"></a>

## UMoverComponent::SetGravityOverride

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2248 · function

```
void UMoverComponent::SetGravityOverride(bool bOverrideGravity,FVector NewGravityAcceleration)
```

AST · строки 2248–2255

```
2250 Записывает в bHasGravityOverride значение bOverrideGravity
2251 Записывает в GravityAccelOverride значение NewGravityAcceleration
2253 Записывает в WorldToGravityTransform значение FQuat::FindBetweenNormals(FVector::UpVector, -GravityAccelOverride.GetSafeNormal())
2254 Записывает в GravityToWorldTransform значение WorldToGravityTransform.Inverse()
```

<a id="sym-271889"></a>

## UMoverComponent::GetGravityAcceleration

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2258 · function

```
FVector UMoverComponent::GetGravityAcceleration() const
```

AST · строки 2258–2275

```
2260 Если (bHasGravityOverride)
2262   Возвращает GravityAccelOverride
2265 Если (UpdatedComponent)
2267   Объявляет — APhysicsVolume* CurPhysVolume = UpdatedComponent->GetPhysicsVolume();
2268   Если (CurPhysVolume)
2270     Возвращает CurPhysVolume->GetGravityZ() * FVector::UpVector
2274 Возвращает MoverComponentConstants::DefaultGravityAccel
```

<a id="sym-271890"></a>

## UMoverComponent::SetUpDirectionOverride

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2277 · function

```
void UMoverComponent::SetUpDirectionOverride(bool bOverrideUpDirection,FVector UpDirection)
```

AST · строки 2277–2290

```
2279 Записывает в bHasUpDirectionOverride значение bOverrideUpDirection
2280 Если (bOverrideUpDirection)
2282   Если (UpDirection.IsNearlyZero())
2284     Вызывает UE_LOGF(LogMover, Warning, "Ignoring the provided UpDirection (%ls) override because it is a zero vector. (%ls)", *UpDirection.ToString(), *GetNameSafe(GetOwner()))
2285     Записывает в bHasUpDirectionOverride значение false
2286     Завершает вызов без значения
2288   Записывает в UpDirectionOverride значение UpDirection.GetSafeNormal()
```

<a id="sym-271891"></a>

## UMoverComponent::GetUpDirection

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2292 · function

```
FVector UMoverComponent::GetUpDirection() const
```

AST · строки 2292–2301

```
2295 Если (bHasUpDirectionOverride)
2297   Возвращает UpDirectionOverride
2300 Возвращает UMovementUtils::DeduceUpDirectionFromGravity(GetGravityAcceleration())
```

<a id="sym-271892"></a>

## UMoverComponent::GetPlanarConstraint

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2303 · function

```
const FPlanarConstraint & UMoverComponent::GetPlanarConstraint() const
```

Границы Ctags · строки 2303–2306

```
2305 Возвращает PlanarConstraint
```

<a id="sym-271893"></a>

## UMoverComponent::SetPlanarConstraint

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2308 · function

```
void UMoverComponent::SetPlanarConstraint(const FPlanarConstraint & InConstraint)
```

Выполняет присваивание PlanarConstraint из InConstraint. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2308–2311

```
2310 Записывает в PlanarConstraint значение InConstraint
```

<a id="sym-271894"></a>

## UMoverComponent::SetBaseVisualComponentTransform

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2313 · function

```
void UMoverComponent::SetBaseVisualComponentTransform(const FTransform & ComponentTransform)
```

Выполняет присваивание BaseVisualComponentTransform из ComponentTransform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2313–2316

```
2315 Записывает в BaseVisualComponentTransform значение ComponentTransform
```

<a id="sym-271895"></a>

## UMoverComponent::GetBaseVisualComponentTransform

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2318 · function

```
FTransform UMoverComponent::GetBaseVisualComponentTransform() const
```

AST · строки 2318–2321

```
2320 Возвращает BaseVisualComponentTransform
```

<a id="sym-271896"></a>

## UMoverComponent::SetUseDeferredGroupMovement

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2323 · function

```
void UMoverComponent::SetUseDeferredGroupMovement(bool bEnable)
```

Выполняет присваивание bUseDeferredGroupMovement из bEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2323–2328

```
2325 Записывает в bUseDeferredGroupMovement значение bEnable
```

<a id="sym-271897"></a>

## UMoverComponent::IsUsingDeferredGroupMovement

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2330 · function

```
bool UMoverComponent::IsUsingDeferredGroupMovement() const
```

AST · строки 2330–2333

```
2332 Возвращает bUseDeferredGroupMovement && USceneComponent::IsGroupedComponentMovementEnabled()
```

<a id="sym-271898"></a>

## UMoverComponent::GetFutureTrajectory

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2335 · function

```
TArray<FTrajectorySampleInfo> UMoverComponent::GetFutureTrajectory(float FutureSeconds,float SamplesPerSecond)
```

AST · строки 2335–2342

```
2337 Объявляет — FMoverPredictTrajectoryParams PredictionParams;
2338 Записывает в PredictionParams.NumPredictionSamples значение FMath::Max(1, FutureSeconds * SamplesPerSecond)
2339 Записывает в PredictionParams.SecondsPerSample значение FutureSeconds / (float)PredictionParams.NumPredictionSamples
2341 Возвращает GetPredictedTrajectory(PredictionParams)
```

<a id="sym-271899"></a>

## UMoverComponent::GetPredictedTrajectory

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2344 · function

```
TArray<FTrajectorySampleInfo> UMoverComponent::GetPredictedTrajectory(FMoverPredictTrajectoryParams PredictionParams)
```

AST · строки 2344–2504

```
2347 Объявляет — TStrongObjectPtr<UMoverSimulation> PinnedSimulation(Simulation);
2348 Объявляет — TStrongObjectPtr<URollbackBlackboard> PinnedRollbackBlackboard(PinnedSimulation ? PinnedSimulation->RollbackBlackboard : nullptr);
2350 Если (PinnedSimulation && PinnedRollbackBlackboard)
2352   Объявляет — FMoverSimContext SimContext;
2353   Записывает в SimContext.Simulation значение PinnedSimulation.Get()
2354   Записывает в SimContext.Blackboard значение PinnedSimulation->GetRollbackBlackboardPredictionWrapper()
2355   Записывает в SimContext.SimulationOwner значение this
2357   Объявляет — FMoverTickStartData StepState;
2360   Если (PredictionParams.OptionalInputCmds.IsEmpty())
2362     Записывает в StepState.InputCmd значение GetLastInputCmd()
2366   Если (PredictionParams.OptionalStartSyncState.IsSet())
2368     Записывает в StepState.SyncState значение PredictionParams.OptionalStartSyncState.GetValue()
2370   Иначе
2372     Записывает в StepState.SyncState значение MoverSyncStateDoubleBuffer.GetReadable()
2375   Если (PredictionParams.OptionalStartAuxState.IsSet())
2377     Записывает в StepState.AuxState значение PredictionParams.OptionalStartAuxState.GetValue()
2379   Иначе
2381     Записывает в StepState.AuxState значение CachedLastAuxState
2385   Объявляет — FMoverTimeStep FutureTimeStep;
2386   Записывает в FutureTimeStep.StepMs значение (PredictionParams.SecondsPerSample * 1000.f)
2388   Если (PredictionParams.OptionalStartTime.IsSet())
2390     Записывает в FutureTimeStep.BaseSimTimeMs значение FMath::Max(0.0, PredictionParams.OptionalStartTime.GetValue().TimeMs)
2391     Записывает в FutureTimeStep.ServerFrame значение FMath::Max(0, PredictionParams.OptionalStartTime.GetValue().FrameCount)
2393   Иначе
2395     Записывает в FutureTimeStep.BaseSimTimeMs значение FMath::Max(0.0, CachedLastSimTickTimeStep.BaseSimTimeMs)
2396     Записывает в FutureTimeStep.ServerFrame значение FMath::Max(0, CachedLastSimTickTimeStep.ServerFrame)
2399   Если (const UBaseMovementMode* CurrentMovementMode = GetMovementMode())
2401     Объявляет — TStrongObjectPtr<UBaseMovementMode> PinnedMovementMode(const_cast<UBaseMovementMode*>(CurrentMovementMode));
2403     Если (FMoverDefaultSyncState* StepSyncState = StepState.SyncState.SyncStateCollection.FindMutableDataByType<FMoverDefaultSyncState>())
2406       Вызывает PinnedRollbackBlackboard->BeginPredictionFrame(FutureTimeStep)
2408       Объявляет — const bool bOrigHasGravityOverride = bHasGravityOverride;
2409       Объявляет — const FVector OrigGravityAccelOverride = GravityAccelOverride;
2411       Если (PredictionParams.bDisableGravity)
2413         Вызывает SetGravityOverride(true, FVector::ZeroVector)
2416       Объявляет — TArray<FTrajectorySampleInfo> OutSamples;
2417       Вызывает OutSamples.SetNumUninitialized(PredictionParams.NumPredictionSamples)
2419       Объявляет — FVector PriorLocation = StepSyncState->GetLocation_WorldSpace();
2420       Объявляет — FRotator PriorOrientation = StepSyncState->GetOrientation_WorldSpace();
2421       Объявляет — FVector PriorVelocity = StepSyncState->GetVelocity_WorldSpace();
2423       Цикл — for (int32 i = 0; i < PredictionParams.NumPredictionSamples; ++i)
2425         Вызывает PinnedRollbackBlackboard->BeginPredictionFrame(FutureTimeStep)
2428         Если (i < PredictionParams.OptionalInputCmds.Num())
2430           Записывает в StepState.InputCmd значение PredictionParams.OptionalInputCmds[i]
2434         Объявляет — FTrajectorySampleInfo& Sample = OutSamples[i];
2436         Вызывает Sample.Transform.SetTranslationAndScale3D(StepSyncState->GetLocation_WorldSpace(), FVector::OneVector)
2437         Вызывает Sample.Transform.SetRotation(StepSyncState->GetOrientation_WorldSpace().Quaternion())
2438         Записывает в Sample.LinearVelocity значение StepSyncState->GetVelocity_WorldSpace()
2439         Записывает в Sample.InstantaneousAcceleration значение (StepSyncState->GetVelocity_WorldSpace() - PriorVelocity) / PredictionParams.SecondsPerSample
2440         Записывает в Sample.AngularVelocity значение (StepSyncState->GetOrientation_WorldSpace() - PriorOrientation) * (1.f / PredictionParams.SecondsPerSample)
2442         Записывает в Sample.SimTimeMs значение FutureTimeStep.BaseSimTimeMs
2445         Записывает в PriorLocation значение StepSyncState->GetLocation_WorldSpace()
2446         Записывает в PriorOrientation значение StepSyncState->GetOrientation_WorldSpace()
2447         Записывает в PriorVelocity значение StepSyncState->GetVelocity_WorldSpace()
2450         Объявляет — FProposedMove StepMove;
2451         Вызывает PinnedMovementMode->GenerateMove(SimContext, StepState, FutureTimeStep, StepMove)
2454         Вызывает StepSyncState->SetTransforms_WorldSpace(StepSyncState->GetLocation_WorldSpace() + (StepMove.LinearVelocity * PredictionParams.SecondsPerSample), UMovementUtils::ApplyAngularVelocityToRotator(StepSyncState->GetOrientation_WorldSpace(),StepMove.AngularVelocityDegrees, PredictionParams.SecondsPerSample), StepMove.LinearVelocity, StepMove.AngularVelocityDegrees, StepSyncState->GetMovementBase(), StepSyncState->GetMovementBaseBoneName())
2461         Обновляет FutureTimeStep.BaseSimTimeMs операцией += с FutureTimeStep.StepMs
2462         Операция — ++FutureTimeStep.ServerFrame
2466       Если (PredictionParams.bUseVisualComponentRoot)
2468         Если (const USceneComponent* VisualComp = GetPrimaryVisualComponent())
2470           Объявляет — const FVector VisualCompOffset = VisualComp->GetRelativeLocation();
2471           Объявляет — const FTransform VisualCompRelativeTransform = VisualComp->GetRelativeTransform();
2473           Цикл — for (int32 i=0; i < PredictionParams.NumPredictionSamples; ++i)
2475             Записывает в OutSamples[i].Transform значение VisualCompRelativeTransform * OutSamples[i].Transform
2480       Если (PredictionParams.bDisableGravity)
2482         Вызывает SetGravityOverride(bOrigHasGravityOverride, OrigGravityAccelOverride)
2485       Вызывает PinnedRollbackBlackboard->EndPrediction()
2487       Возвращает OutSamples
2495 Объявляет — const UWorld* World = GetWorld();
2496 Если (World && World->WorldType != EWorldType::EditorPreview && World->WorldType != EWorldType::Editor)
2498   Вызывает UE_LOGF(LogMover, Warning, "Cannot predict trajectory on a MoverComponent that is not initialized. Returning defaulted samples. Actor: %ls  Initialized? %i BegunPlay? %i BeingDestroyed? %i WorldType: %ls", *GetNameSafe(GetOwner()), HasBeenInitialized(), HasBegunPlay(), IsBeingDestroyed(), LexToString(World->WorldType))
2501 Объявляет — TArray<FTrajectorySampleInfo> BlankDefaultSamples;
2502 Вызывает BlankDefaultSamples.AddDefaulted(PredictionParams.NumPredictionSamples)
2503 Возвращает BlankDefaultSamples
```

<a id="sym-271900"></a>

## UMoverComponent::GetMovementModeName

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2507 · function

```
FName UMoverComponent::GetMovementModeName() const
```

AST · строки 2507–2510

```
2509 Возвращает MoverSyncStateDoubleBuffer.GetReadable().MovementMode
```

<a id="sym-271901"></a>

## UMoverComponent::GetNextMovementModeName

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2512 · function

```
FName UMoverComponent::GetNextMovementModeName() const
```

AST · строки 2512–2520

```
2514 Если (Simulation)
2516   Возвращает Simulation->GetNextModeName()
2519 Возвращает GetMovementModeName()
```

<a id="sym-271902"></a>

## UMoverComponent::GetMovementMode

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2523 · function

```
const UBaseMovementMode * UMoverComponent::GetMovementMode() const
```

AST · строки 2523–2526

```
2525 Возвращает GetActiveModeInternal(UBaseMovementMode::StaticClass())
```

<a id="sym-271903"></a>

## UMoverComponent::GetMovementBase

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2528 · function

```
UPrimitiveComponent * UMoverComponent::GetMovementBase() const
```

AST · строки 2528–2536

```
2530 Если (LastMoverDefaultSyncState)
2532   Возвращает LastMoverDefaultSyncState->GetMovementBase()
2535 Возвращает nullptr
```

<a id="sym-271904"></a>

## UMoverComponent::GetMovementBaseBoneName

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2538 · function

```
FName UMoverComponent::GetMovementBaseBoneName() const
```

AST · строки 2538–2546

```
2540 Если (LastMoverDefaultSyncState)
2542   Возвращает LastMoverDefaultSyncState->GetMovementBaseBoneName()
2545 Возвращает NAME_None
```

<a id="sym-271905"></a>

## UMoverComponent::HasValidCachedState

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2548 · function

```
bool UMoverComponent::HasValidCachedState() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2548–2551

```
2550 Возвращает true
```

<a id="sym-271906"></a>

## UMoverComponent::GetSyncState

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2553 · function

```
const FMoverSyncState & UMoverComponent::GetSyncState() const
```

Возвращает результат MoverSyncStateDoubleBuffer.GetReadable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2553–2556

```
2555 Возвращает MoverSyncStateDoubleBuffer.GetReadable()
```

<a id="sym-271907"></a>

## UMoverComponent::TryGetFloorCheckHitResult

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2558 · function

```
bool UMoverComponent::TryGetFloorCheckHitResult(FHitResult & OutHitResult) const
```

AST · строки 2558–2567

```
2560 Объявляет — FFloorCheckResult FloorCheck;
2561 Если (SimBlackboard != nullptr && SimBlackboard->TryGet(CommonBlackboard::LastFloorResult, FloorCheck))
2563   Записывает в OutHitResult значение FloorCheck.HitResult
2564   Возвращает true
2566 Возвращает false
```

<a id="sym-271908"></a>

## UMoverComponent::GetSimBlackboard

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2569 · function

```
const UMoverBlackboard * UMoverComponent::GetSimBlackboard() const
```

AST · строки 2569–2572

```
2571 Возвращает SimBlackboard
```

<a id="sym-271909"></a>

## UMoverComponent::GetSimBlackboard_Mutable

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2574 · function

```
UMoverBlackboard * UMoverComponent::GetSimBlackboard_Mutable() const
```

AST · строки 2574–2577

```
2576 Возвращает SimBlackboard
```

<a id="sym-271910"></a>

## UMoverComponent::HasValidCachedInputCmd

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2579 · function

```
bool UMoverComponent::HasValidCachedInputCmd() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2579–2582

```
2581 Возвращает true
```

<a id="sym-271911"></a>

## UMoverComponent::GetLastInputCmd

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2584 · function

```
const FMoverInputCmdContext & UMoverComponent::GetLastInputCmd() const
```

Границы Ctags · строки 2584–2587

```
2586 Возвращает CachedLastUsedInputCmd
```

<a id="sym-271912"></a>

## UMoverComponent::GetLastTimeStep

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2589 · function

```
const FMoverTimeStep & UMoverComponent::GetLastTimeStep() const
```

Границы Ctags · строки 2589–2592

```
2591 Возвращает CachedLastSimTickTimeStep
```

<a id="sym-271913"></a>

## UMoverComponent::FindSharedSettings_Mutable

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2594 · function

```
IMovementSettingsInterface * UMoverComponent::FindSharedSettings_Mutable(const UClass * ByType) const
```

AST · строки 2594–2607

```
2596 Вызывает check(ByType)
2598 Перебор — for (const TObjectPtr<UObject>& SettingsObj : SharedSettings)
2600   Если (SettingsObj && SettingsObj->IsA(ByType))
2602     Возвращает Cast<IMovementSettingsInterface>(SettingsObj)
2606 Возвращает nullptr
```

<a id="sym-271914"></a>

## UMoverComponent::FindSharedSettings_Mutable_BP

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2609 · function

```
UObject * UMoverComponent::FindSharedSettings_Mutable_BP(TSubclassOf<UObject> SharedSetting) const
```

AST · строки 2609–2617

```
2611 Если (SharedSetting->ImplementsInterface(UMovementSettingsInterface::StaticClass()))
2613   Возвращает Cast<UObject>(FindSharedSettings_Mutable(SharedSetting))
2616 Возвращает nullptr
```

<a id="sym-271915"></a>

## UMoverComponent::FindSharedSettings_BP

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2619 · function

```
const UObject * UMoverComponent::FindSharedSettings_BP(TSubclassOf<UObject> SharedSetting) const
```

AST · строки 2619–2627

```
2621 Если (SharedSetting->ImplementsInterface(UMovementSettingsInterface::StaticClass()))
2623   Возвращает Cast<UObject>(FindSharedSettings(SharedSetting))
2626 Возвращает nullptr
```

<a id="sym-271916"></a>

## UMoverComponent::FindMode_Mutable

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2629 · function

```
UBaseMovementMode * UMoverComponent::FindMode_Mutable(TSubclassOf<UBaseMovementMode> ModeType,bool bRequireExactClass) const
```

AST · строки 2629–2644

```
2631 Если (ModeType)
2633   Перебор — for (const TPair<FName, TObjectPtr<UBaseMovementMode>>& NameModePair : MovementModes)
2635     Если ( (!bRequireExactClass && NameModePair.Value->IsA(ModeType)) || (NameModePair.Value->GetClass() == ModeType) )
2638       Возвращает NameModePair.Value.Get()
2643 Возвращает nullptr
```

<a id="sym-271917"></a>

## UMoverComponent::FindMode_Mutable

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2646 · function

```
UBaseMovementMode * UMoverComponent::FindMode_Mutable(TSubclassOf<UBaseMovementMode> ModeType,FName ModeName,bool bRequireExactClass) const
```

AST · строки 2646–2659

```
2648 Если (!ModeName.IsNone())
2650   Если (const TObjectPtr<UBaseMovementMode>* FoundMode = MovementModes.Find(ModeName))
2652     Если ((!bRequireExactClass && FoundMode->IsA(ModeType)) || FoundMode->GetClass() == ModeType)
2654       Возвращает *FoundMode
2658 Возвращает nullptr
```

<a id="sym-271918"></a>

## UMoverComponent::GetActiveModeInternal

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2661 · function

```
UBaseMovementMode * UMoverComponent::GetActiveModeInternal(TSubclassOf<UBaseMovementMode> ModeType,bool bRequireExactClass) const
```

AST · строки 2661–2673

```
2663 Если (const TObjectPtr<UBaseMovementMode>* CurrentMode = MovementModes.Find(GetMovementModeName()))
2665   Если ((!bRequireExactClass && CurrentMode->IsA(ModeType)) || CurrentMode->GetClass() == ModeType)
2668     Возвращает CurrentMode->Get()
2672 Возвращает nullptr
```

<a id="sym-271919"></a>

## UMoverComponent::MakeAndQueueLayeredMove

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2675 · function

```
bool UMoverComponent::MakeAndQueueLayeredMove(const TSubclassOf<ULayeredMoveLogic> & MoveLogicClass,const FLayeredMoveActivationParams * ActivationParams)
```

AST с фрагментами · строки 2675–2743

```
2678 Объявляет — TObjectPtr<ULayeredMoveLogic> FoundRegisteredMoveLogic = nullptr;
2679 Перебор — for (TObjectPtr<ULayeredMoveLogic> RegisteredMoveLogic : RegisteredMoves)
2681   Если (RegisteredMoveLogic.GetClass()->IsChildOf(MoveLogicClass))
2683     Записывает в FoundRegisteredMoveLogic значение RegisteredMoveLogic
2684     Выходит из ближайшего цикла или switch — break;
2688 Объявляет — ULayeredMoveLogic* ActiveMoveLogic;
2689 Объявляет — TSharedPtr<FLayeredMoveInstancedData> QueuedInstancedData;
2691 Если (FoundRegisteredMoveLogic)
2693   Записывает в ActiveMoveLogic значение FoundRegisteredMoveLogic
2695   Объявляет — const UScriptStruct* InstancedDataType = FoundRegisteredMoveLogic->GetInstancedDataType();
2696   Если (InstancedDataType && InstancedDataType->IsChildOf(FLayeredMoveInstancedData::StaticStruct()))
2698     Объявляет — TCheckedObjPtr<UScriptStruct> DataStructType = FoundRegisteredMoveLogic->GetInstancedDataType();
2699     Объявляет — FLayeredMoveInstancedData* NewMove = (FLayeredMoveInstancedData*)FMemory::Malloc(DataStructType->GetCppStructOps()->GetSize());
2700     Вызывает DataStructType->InitializeStruct(NewMove)
2702     Операция — struct FAllocatedLayeredMoveDataDeleter { FORCEINLINE void operator()(FLayeredMoveInstancedData* MoveData) const { check(MoveData); UScriptStruct* ScriptStruct = MoveData->GetScriptStruct(); check(ScriptStruct); ScriptStruct->DestroyStruct(MoveData); FMemory::Free(MoveData); } }
2714     Записывает в QueuedInstancedData значение TSharedRef<FLayeredMoveInstancedData>(NewMove, FAllocatedLayeredMoveDataDeleter())
2715     Вызывает QueuedInstancedData->ActivateFromContext(ActivationParams)
2717   Иначе
2719     Вызывает UE_LOGF(LogMover, Warning, "%ls activation was queued on %ls but the move was NOT queued since it did not have valid data. InstancedDataStructType on Move Logic needs to be a FLayeredMoveInstancedData or child struct of.", *MoveLogicClass->GetName(), *GetOwner()->GetName())
2723     Возвращает false
2726 Иначе
2728   Вызывает UE_LOGF(LogMover, Warning, "%ls activation was queued on %ls and the move was not registered. Any move activated on a MoverComponent Needs to be Registered with the MoverCompoent. The layered move will not be queued for activation.", *MoveLogicClass->GetName(), *GetOwner()->GetName())
2732   Возвращает false
2735 Объявляет — const TSharedPtr<FLayeredMoveInstance> ActiveMoveToQueue = MakeShared<FLayeredMoveInstance>(QueuedInstancedData.ToSharedRef(), ActiveMoveLogic);
2737 Если (Simulation)
2739   Вызывает Simulation->QueueLayeredMoveInstance(ActiveMoveToQueue)
2742 Возвращает true
```

<a id="sym-271920"></a>

## UMoverComponent::MakeAndQueueLayeredMove::FAllocatedLayeredMoveDataDeleter::operator ()

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2704 · function

```
void UMoverComponent::MakeAndQueueLayeredMove::FAllocatedLayeredMoveDataDeleter::operator ()(FLayeredMoveInstancedData * MoveData) const
```

AST · строки 2704–2711

```
2706 Вызывает check(MoveData)
2707 Объявляет — UScriptStruct* ScriptStruct = MoveData->GetScriptStruct();
2708 Вызывает check(ScriptStruct)
2709 Вызывает ScriptStruct->DestroyStruct(MoveData)
2710 Вызывает FMemory::Free(MoveData)
```

<a id="sym-271921"></a>

## UMoverComponent::SetSimulationOutput

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2745 · function

```
void UMoverComponent::SetSimulationOutput(const FMoverTimeStep & TimeStep,const UE::Mover::FSimulationOutputData & OutputData)
```

AST · строки 2745–2783

```
2747 Записывает в CachedLastSimTickTimeStep значение TimeStep
2751 Если (TimeStep.ServerFrame > CachedNewestSimTickTimeStep.ServerFrame || TimeStep.BaseSimTimeMs > CachedNewestSimTickTimeStep.BaseSimTimeMs)
2753   Записывает в CachedNewestSimTickTimeStep значение TimeStep
2756 Записывает в CachedLastUsedInputCmd значение OutputData.LastUsedInputCmd
2758 Объявляет — FMoverSyncState& BufferedSyncState = MoverSyncStateDoubleBuffer.GetWritable();
2759 Записывает в BufferedSyncState значение OutputData.SyncState
2760 Записывает в LastMoverDefaultSyncState значение BufferedSyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>()
2761 Вызывает MoverSyncStateDoubleBuffer.Flip()
2765 Объявляет — const FGameplayTagContainer PreviousGameplayTags = InternalGameplayTags;
2766 Записывает в InternalGameplayTags значение OutputData.InternalGameplayTags
2767 Вызывает RebuildAllGameplayTags()
2769 Вызывает DispatchUnexpectedTagDriftEvents(PreviousGameplayTags, InternalGameplayTags, OutputData.Events, TimeStep)
2771 Вызывает DispatchSimulationEvents(OutputData)
2775 Вызывает SetAdditionalSimulationOutput(OutputData.AdditionalOutputData)
2779 Если (const FMoverSimDrivenMontageData* MontageData = OutputData.AdditionalOutputData.FindDataByType<FMoverSimDrivenMontageData>())
2781   Вызывает FlushMontageStates(*MontageData)
```

<a id="sym-271922"></a>

## UMoverComponent::DispatchSimulationEvents

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2785 · function

```
void UMoverComponent::DispatchSimulationEvents(const UE::Mover::FSimulationOutputData & OutputData)
```

AST · строки 2785–2794

```
2787 Перебор — for (const TSharedPtr<FMoverSimulationEventData>& EventData : OutputData.Events)
2789   Если (const FMoverSimulationEventData* Data = EventData.Get())
2791     Вызывает DispatchSimulationEvent(*Data)
```

<a id="sym-271923"></a>

## UMoverComponent::DispatchGameplayTagTransitionEvents

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2796 · function

```
void UMoverComponent::DispatchGameplayTagTransitionEvents(const FGameplayTagContainer & PreviousTags,const FGameplayTagContainer & NewTags,const TArray<TSharedPtr<FMoverSimulationEventData>> & EventsToSkip,const FMoverTimeStep & TimeStep)
```

AST · строки 2796–2847

```
2798 Объявляет — const FMoverEventContext EventContext(TimeStep);
2800 Перебор — for (const FGameplayTag& Tag : PreviousTags)
2802   Если (!NewTags.HasTagExact(Tag))
2804     Объявляет — const bool bAlreadyCovered = EventsToSkip.ContainsByPredicate([&Tag](const TSharedPtr<FMoverSimulationEventData>& E) { const FMoverGameplayTagChangeEventData* TagEvent = E.IsValid() ? E->CastTo<FMoverGameplayTagChangeEventData>() : nullptr; return TagEvent && !TagEvent->bWasAdded && TagEvent->Tag == Tag; });
2810     Если (!bAlreadyCovered)
2812       Если (ExternalGameplayTags.HasTagExact(Tag))
2814         Вызывает UE_LOGF(LogMover, Verbose, "Gameplay tag '%ls' removed event suppressed on frame %d - tag is also held externally.", *Tag.ToString(), TimeStep.ServerFrame)
2816       Иначе
2818         Вызывает OnGameplayTagRemoved.Broadcast(Tag, EventContext, /* bIsExternalTag = */ false)
2824 Перебор — for (const FGameplayTag& Tag : NewTags)
2826   Если (!PreviousTags.HasTagExact(Tag))
2828     Объявляет — const bool bAlreadyCovered = EventsToSkip.ContainsByPredicate([&Tag](const TSharedPtr<FMoverSimulationEventData>& E) { const FMoverGameplayTagChangeEventData* TagEvent = E.IsValid() ? E->CastTo<FMoverGameplayTagChangeEventData>() : nullptr; return TagEvent && TagEvent->bWasAdded && TagEvent->Tag == Tag; });
2834     Если (!bAlreadyCovered)
2836       Если (ExternalGameplayTags.HasTagExact(Tag))
2838         Вызывает UE_LOGF(LogMover, Verbose, "Gameplay tag '%ls' added event suppressed on frame %d - tag is also held externally.", *Tag.ToString(), TimeStep.ServerFrame)
2840       Иначе
2842         Вызывает OnGameplayTagAdded.Broadcast(Tag, EventContext, /* bIsExternalTag = */ false)
```

<a id="sym-271924"></a>

## UMoverComponent::DispatchGameplayTagTransitionEvents::__anonc5902aba0502

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2805 · function

```
UMoverComponent::DispatchGameplayTagTransitionEvents::__anonc5902aba0502(const TSharedPtr<FMoverSimulationEventData>& E)
```

Лямбда AST · строки 2805–2808

```
2804 Захват лямбды — [&Tag]
2806 Объявляет — const FMoverGameplayTagChangeEventData* TagEvent = E.IsValid() ? E->CastTo<FMoverGameplayTagChangeEventData>() : nullptr;
2807 Возвращает TagEvent && !TagEvent->bWasAdded && TagEvent->Tag == Tag
```

<a id="sym-271925"></a>

## UMoverComponent::DispatchGameplayTagTransitionEvents::__anonc5902aba0602

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2829 · function

```
UMoverComponent::DispatchGameplayTagTransitionEvents::__anonc5902aba0602(const TSharedPtr<FMoverSimulationEventData>& E)
```

Лямбда AST · строки 2829–2832

```
2828 Захват лямбды — [&Tag]
2830 Объявляет — const FMoverGameplayTagChangeEventData* TagEvent = E.IsValid() ? E->CastTo<FMoverGameplayTagChangeEventData>() : nullptr;
2831 Возвращает TagEvent && TagEvent->bWasAdded && TagEvent->Tag == Tag
```

<a id="sym-271926"></a>

## UMoverComponent::DispatchUnexpectedTagDriftEvents

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2849 · function

```
void UMoverComponent::DispatchUnexpectedTagDriftEvents(const FGameplayTagContainer & PreviousTags,const FGameplayTagContainer & NewTags,const TArray<TSharedPtr<FMoverSimulationEventData>> & Events,const FMoverTimeStep & TimeStep)
```

AST · строки 2849–2916

```
2851 Объявляет — const AActor* DebugOwner = GetOwner();
2852 Объявляет — const UWorld* DebugWorld = DebugOwner ? DebugOwner->GetWorld() : nullptr;
2853 Объявляет — const FString DebugActorName = FString::Printf(TEXT("%s[%s]"), *GetNameSafe(DebugOwner), DebugWorld ? *DebugWorld->GetOutermost()->GetName() : TEXT("null"));
2854 Объявляет — const FString DebugActorRole = DebugOwner ? UEnum::GetValueAsString(TEXT("Engine.ENetRole"), DebugOwner->GetLocalRole()) : FString(TEXT("null"));
2870 Если (!TimeStep.bIsResimulating)
2872   Перебор — for (const FGameplayTag& Tag : PreviousTags)
2874     Если (!NewTags.HasTagExact(Tag))
2876       Объявляет — const bool bAlreadyCovered = Events.ContainsByPredicate([&Tag](const TSharedPtr<FMoverSimulationEventData>& E) { const FMoverGameplayTagChangeEventData* TagEvent = E.IsValid() ? E->CastTo<FMoverGameplayTagChangeEventData>() : nullptr; return TagEvent && !TagEvent->bWasAdded && TagEvent->Tag == Tag; });
2882       Если (!bAlreadyCovered)
2884         Вызывает ensureMsgf(false, TEXT("Gameplay tag '%s' was removed on frame %d without a corresponding simulation event - possible PT/GT drift [Actor=%s Role=%s]"), *Tag.ToString(), TimeStep.ServerFrame, *DebugActorName, *DebugActorRole)
2885         Вызывает UE_LOGF(LogMover, Warning, "Gameplay tag '%ls' was removed on frame %d without a corresponding simulation event - possible PT/GT drift [Actor=%ls Role=%ls]", *Tag.ToString(), TimeStep.ServerFrame, *DebugActorName, *DebugActorRole)
2888         Вызывает LogGameplayTagDriftDetect(DebugActorName, *DebugActorRole, TimeStep, Tag, /* bWasAdded= */ false, Events, PreviousTags, NewTags)
2893   Перебор — for (const FGameplayTag& Tag : NewTags)
2895     Если (!PreviousTags.HasTagExact(Tag))
2897       Объявляет — const bool bAlreadyCovered = Events.ContainsByPredicate([&Tag](const TSharedPtr<FMoverSimulationEventData>& E) { const FMoverGameplayTagChangeEventData* TagEvent = E.IsValid() ? E->CastTo<FMoverGameplayTagChangeEventData>() : nullptr; return TagEvent && TagEvent->bWasAdded && TagEvent->Tag == Tag; });
2903       Если (!bAlreadyCovered)
2905         Вызывает ensureMsgf(false, TEXT("Gameplay tag '%s' was added on frame %d without a corresponding simulation event - possible PT/GT drift [Actor=%s Role=%s]"), *Tag.ToString(), TimeStep.ServerFrame, *DebugActorName, *DebugActorRole)
2906         Вызывает UE_LOGF(LogMover, Warning, "Gameplay tag '%ls' was added on frame %d without a corresponding simulation event - possible PT/GT drift [Actor=%ls Role=%ls]", *Tag.ToString(), TimeStep.ServerFrame, *DebugActorName, *DebugActorRole)
2909         Вызывает LogGameplayTagDriftDetect(DebugActorName, *DebugActorRole, TimeStep, Tag, /* bWasAdded= */ true, Events, PreviousTags, NewTags)
2915 Вызывает DispatchGameplayTagTransitionEvents(PreviousTags, NewTags, Events, TimeStep)
```

<a id="sym-271927"></a>

## UMoverComponent::DispatchUnexpectedTagDriftEvents::__anonc5902aba0702

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2877 · function

```
UMoverComponent::DispatchUnexpectedTagDriftEvents::__anonc5902aba0702(const TSharedPtr<FMoverSimulationEventData>& E)
```

Лямбда AST · строки 2877–2880

```
2876 Захват лямбды — [&Tag]
2878 Объявляет — const FMoverGameplayTagChangeEventData* TagEvent = E.IsValid() ? E->CastTo<FMoverGameplayTagChangeEventData>() : nullptr;
2879 Возвращает TagEvent && !TagEvent->bWasAdded && TagEvent->Tag == Tag
```

<a id="sym-271928"></a>

## UMoverComponent::DispatchUnexpectedTagDriftEvents::__anonc5902aba0802

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2898 · function

```
UMoverComponent::DispatchUnexpectedTagDriftEvents::__anonc5902aba0802(const TSharedPtr<FMoverSimulationEventData>& E)
```

Лямбда AST · строки 2898–2901

```
2897 Захват лямбды — [&Tag]
2899 Объявляет — const FMoverGameplayTagChangeEventData* TagEvent = E.IsValid() ? E->CastTo<FMoverGameplayTagChangeEventData>() : nullptr;
2900 Возвращает TagEvent && TagEvent->bWasAdded && TagEvent->Tag == Tag
```

<a id="sym-271929"></a>

## UMoverComponent::DispatchSimulationEvent

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2918 · function

```
void UMoverComponent::DispatchSimulationEvent(const FMoverSimulationEventData & EventData)
```

AST · строки 2918–2932

```
2921 Объявляет — FMoverSimEventGameThreadContext GTContext({ this });
2922 Вызывает EventData.OnEventProcessed(GTContext)
2925 Вызывает ProcessSimulationEvent(EventData)
2928 Если (OnPostSimEventReceived.IsBound())
2930   Вызывает OnPostSimEventReceived.Broadcast(EventData)
```

<a id="sym-271930"></a>

## UMoverComponent::ProcessSimulationEvent

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 2934 · function

```
void UMoverComponent::ProcessSimulationEvent(const FMoverSimulationEventData & EventData)
```

AST · строки 2934–2999

```
2938 Если (const FMovementModeChangedEventData* ModeChangedData = EventData.CastTo<FMovementModeChangedEventData>())
2940   Если (ModeChangedData->PreviousModeName != NAME_None)
2942     Если (TObjectPtr<UBaseMovementMode>* PrevModePtr = MovementModes.Find(ModeChangedData->PreviousModeName))
2944       Объявляет — UBaseMovementMode* PrevMode = PrevModePtr->Get();
2945       Если (PrevMode && PrevMode->bSupportsAsync)
2947         Вызывает PrevMode->Deactivate_External(EventData.Context)
2952   Если (ModeChangedData->NewModeName != NAME_None)
2954     Если (TObjectPtr<UBaseMovementMode>* NewModePtr = MovementModes.Find(ModeChangedData->NewModeName))
2956       Объявляет — UBaseMovementMode* NewMode = NewModePtr->Get();
2957       Если (NewMode && NewMode->bSupportsAsync)
2959         Вызывает NewMode->Activate_External(EventData.Context)
2964   Вызывает OnMovementModeChanged.Broadcast(ModeChangedData->PreviousModeName, ModeChangedData->NewModeName)
2966 Иначе
2966   Если (const FTeleportSucceededEventData* TeleportSucceededEventData = EventData.CastTo<FTeleportSucceededEventData>())
2968     Вызывает OnTeleportSucceeded.Broadcast(TeleportSucceededEventData->FromLocation, TeleportSucceededEventData->FromRotation, TeleportSucceededEventData->ToLocation, TeleportSucceededEventData->ToRotation)
2970   Иначе
2970     Если (const FTeleportFailedEventData* TeleportFailedEventData = EventData.CastTo<FTeleportFailedEventData>())
2972       Вызывает OnTeleportFailed.Broadcast(TeleportFailedEventData->FromLocation, TeleportFailedEventData->FromRotation, TeleportFailedEventData->ToLocation, TeleportFailedEventData->ToRotation, TeleportFailedEventData->TeleportFailureReason)
2974     Иначе
2974       Если (const FMoverGameplayTagChangeEventData* TagStateChangeData = EventData.CastTo<FMoverGameplayTagChangeEventData>())
2976         Если (TagStateChangeData->bWasAdded)
2978           Если (ExternalGameplayTags.HasTagExact(TagStateChangeData->Tag))
2980             Вызывает UE_LOGF(LogMover, Verbose, "Simulation gameplay tag '%ls' added but tag is already active externally - event suppressed to avoid a duplicate added event.", *TagStateChangeData->Tag.ToString())
2982           Иначе
2984             Вызывает OnGameplayTagAdded.Broadcast(TagStateChangeData->Tag, TagStateChangeData->Context, TagStateChangeData->bIsExternalTag)
2987         Иначе
2989           Если (ExternalGameplayTags.HasTagExact(TagStateChangeData->Tag))
2991             Вызывает UE_LOGF(LogMover, Verbose, "Simulation gameplay tag '%ls' removed but tag is still active externally - event suppressed to avoid a duplicate removed event.", *TagStateChangeData->Tag.ToString())
2993           Иначе
2995             Вызывает OnGameplayTagRemoved.Broadcast(TagStateChangeData->Tag, TagStateChangeData->Context, TagStateChangeData->bIsExternalTag)
```

<a id="sym-271931"></a>

## UMoverComponent::GetGameplayTags

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 3001 · function

```
FGameplayTagContainer UMoverComponent::GetGameplayTags() const
```

AST · строки 3001–3012

```
3003 Если ((BackendLiaisonComp && BackendLiaisonComp->IsAsync()) || MoverComponentCVars::UseSnapshotGameplayTagsForSyncBackend != 0)
3005   Возвращает AllGameplayTags
3008 Объявляет — FGameplayTagContainer LiveTags;
3009 Вызывает CollectGameplayTagsFromSyncState(MoverSyncStateDoubleBuffer.GetReadable(), LiveTags)
3010 Вызывает LiveTags.AppendTags(ExternalGameplayTags)
3011 Возвращает LiveTags
```

<a id="sym-271932"></a>

## UMoverComponent::RebuildAllGameplayTags

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 3014 · function

```
void UMoverComponent::RebuildAllGameplayTags()
```

AST · строки 3014–3018

```
3016 Записывает в AllGameplayTags значение InternalGameplayTags
3017 Вызывает AllGameplayTags.AppendTags(ExternalGameplayTags)
```

<a id="sym-271933"></a>

## UMoverComponent::CollectGameplayTagsFromSyncState

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 3020 · function

```
void UMoverComponent::CollectGameplayTagsFromSyncState(const FMoverSyncState & SyncState,FGameplayTagContainer & OutTags) const
```

AST · строки 3020–3042

```
3022 Если (const UBaseMovementMode* ActiveMovementMode = FindMovementModeByName(SyncState.MovementMode))
3024   Вызывает ActiveMovementMode->GetGameplayTags(OutTags)
3027 Цикл — for (auto ModifierIt = SyncState.MovementModifiers.GetActiveModifiersIterator(); ModifierIt; ++ModifierIt)
3029   Если (const TSharedPtr<FMovementModifierBase> Modifier = *ModifierIt)
3031     Вызывает Modifier->GetGameplayTags(OutTags)
3035 Перебор — for (const TSharedPtr<FLayeredMoveBase>& LayeredMove : SyncState.LayeredMoves.GetActiveMoves())
3037   Если (LayeredMove.IsValid())
3039     Вызывает LayeredMove->GetGameplayTags(OutTags)
```

<a id="sym-271934"></a>

## UMoverComponent::SetAdditionalSimulationOutput

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 3044 · function

```
void UMoverComponent::SetAdditionalSimulationOutput(const FMoverDataCollection & Data)
```

AST · строки 3044–3046

```
3045 Пустое тело функции.
```

<a id="sym-271935"></a>

## UMoverComponent::FlushMontageStates

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 3048 · function

```
void UMoverComponent::FlushMontageStates(const FMoverSimDrivenMontageData & MontageData)
```

AST · строки 3048–3083

```
3050 Объявляет — UAnimInstance* AnimInstance = nullptr;
3051 Если (const USkeletalMeshComponent* MeshComp = Cast<USkeletalMeshComponent>(GetPrimaryVisualComponent()))
3053   Записывает в AnimInstance значение MeshComp->GetAnimInstance()
3057 Объявляет — TSet<UAnimMontage*> SeenMontages;
3058 Вызывает SeenMontages.Reserve(MontageData.MontageStates.Num())
3059 Перебор — for (const FMoverSimDrivenMontageEntry& Entry : MontageData.MontageStates)
3061   Вызывает SeenMontages.Add(Entry.Montage)
3062   Вызывает ApplyMontageEntry(Entry, AnimInstance)
3066 Объявляет — TArray<UAnimMontage*> ToRemove;
3067 Перебор — for (const auto& [Montage, LastEntry] : DrivenMontageStateMap)
3069   Если (!SeenMontages.Contains(Montage))
3071     Если (!LastEntry.bShouldBlendOut && !LastEntry.bIsFinished)
3074       Вызывает StopDrivenMontage(LastEntry, AnimInstance)
3076     Вызывает ToRemove.Add(Montage)
3079 Перебор — for (UAnimMontage* Montage : ToRemove)
3081   Вызывает DrivenMontageStateMap.Remove(Montage)
```

<a id="sym-271936"></a>

## UMoverComponent::ApplyMontageEntry

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 3085 · function

```
void UMoverComponent::ApplyMontageEntry(const FMoverSimDrivenMontageEntry & Entry,UAnimInstance * AnimInstance)
```

AST · строки 3085–3190

```
3088 Объявляет — const FMoverSimDrivenMontageEntry* Previous = DrivenMontageStateMap.Find(Entry.Montage);
3089 Объявляет — const bool bWasBlendOutTriggered = Previous ? Previous->bShouldBlendOut : false;
3092 Записывает в DrivenMontageStateMap.FindOrAdd(Entry.Montage) значение Entry
3094 Если (!AnimInstance || !Entry.Montage)
3096   Завершает вызов без значения
3105 Если (IsBackendAsync())
3109   Объявляет — FAnimMontageInstance* MontageInst = AnimInstance->GetInstanceForMontage(Entry.Montage);
3110   Если (!MontageInst && !Previous)
3115     Вызывает AnimInstance->Montage_Play(Entry.Montage, /* InPlayRate= */ 1.f)
3116     Записывает в MontageInst значение AnimInstance->GetInstanceForMontage(Entry.Montage)
3119   Если (MontageInst)
3121     Если (MoverCVars::bEnableAsyncMontageSimMaster)
3123       Если (!Previous)
3131         Вызывает MontageInst->SetPosition(Entry.CurrentPosition)
3132         Вызывает MontageInst->SetPlayRate(0.f)
3134       Иначе
3139         Вызывает MontageInst->SetNextPositionWithEvents(Previous->CurrentPosition, Entry.CurrentPosition)
3142     Иначе
3146       Вызывает MontageInst->SetPosition(Entry.CurrentPosition)
3155 Если (Entry.bShouldBlendOut && !bWasBlendOutTriggered)
3157   Если (IsBackendAsync())
3159     Если (FAnimMontageInstance* MontageInst = AnimInstance->GetInstanceForMontage(Entry.Montage))
3161       Вызывает MontageInst->Stop(FAlphaBlend(Entry.BlendOutTimeSeconds), /* bInterrupt= */ false)
3164   Иначе
3166     Вызывает AnimInstance->Montage_Stop(Entry.BlendOutTimeSeconds, Entry.Montage)
3169 Иначе
3169   Если (Entry.bIsFinished && !Entry.bShouldBlendOut)
3172     Если (IsBackendAsync())
3174       Если (FAnimMontageInstance* MontageInst = AnimInstance->GetInstanceForMontage(Entry.Montage))
3176         Вызывает MontageInst->Stop(FAlphaBlend(0.f), /* bInterrupt= */ false)
3179     Иначе
3181       Вызывает AnimInstance->Montage_Stop(0.f, Entry.Montage)
3186 Если (Entry.bIsFinished)
3188   Вызывает DrivenMontageStateMap.Remove(Entry.Montage)
```

<a id="sym-271937"></a>

## UMoverComponent::StopDrivenMontage

Plugins/Experimental/Mover/Source/Mover/Private/MoverComponent.cpp, строка 3192 · function

```
void UMoverComponent::StopDrivenMontage(const FMoverSimDrivenMontageEntry & LastEntry,UAnimInstance * AnimInstance)
```

AST · строки 3192–3198

```
3194 Если (AnimInstance && LastEntry.Montage)
3196   Вызывает AnimInstance->Montage_Stop(0.f, LastEntry.Montage)
```

<a id="sym-271938"></a>

## FCharacterDefaultInputs::SetMoveInput

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 15 · function

```
void FCharacterDefaultInputs::SetMoveInput(EMoveInputType InMoveInputType,const FVector & InMoveInput)
```

AST · строки 15–25

```
17 Записывает в MoveInputType значение InMoveInputType
22 Записывает в MoveInput.X значение FMath::RoundToFloat(InMoveInput.X * 100.0) / 100.0
23 Записывает в MoveInput.Y значение FMath::RoundToFloat(InMoveInput.Y * 100.0) / 100.0
24 Записывает в MoveInput.Z значение FMath::RoundToFloat(InMoveInput.Z * 100.0) / 100.0
```

<a id="sym-271939"></a>

## FCharacterDefaultInputs::GetMoveInput_WorldSpace

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 28 · function

```
FVector FCharacterDefaultInputs::GetMoveInput_WorldSpace() const
```

AST · строки 28–38

```
30 Если (bUsingMovementBase && MovementBase)
32   Объявляет — FVector MoveInputWorldSpace;
33   Вызывает UBasedMovementUtils::TransformBasedDirectionToWorld(MovementBase, MovementBaseBoneName, MoveInput, MoveInputWorldSpace)
34   Возвращает MoveInputWorldSpace
37 Возвращает MoveInput
```

<a id="sym-271940"></a>

## FCharacterDefaultInputs::GetOrientationIntentDir_WorldSpace

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 41 · function

```
FVector FCharacterDefaultInputs::GetOrientationIntentDir_WorldSpace() const
```

AST · строки 41–51

```
43 Если (bUsingMovementBase && MovementBase)
45   Объявляет — FVector OrientIntentDirWorldSpace;
46   Вызывает UBasedMovementUtils::TransformBasedDirectionToWorld(MovementBase, MovementBaseBoneName, OrientationIntent, OrientIntentDirWorldSpace)
47   Возвращает OrientIntentDirWorldSpace
50 Возвращает OrientationIntent
```

<a id="sym-271941"></a>

## FCharacterDefaultInputs::Clone

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 54 · function

```
FMoverDataStructBase * FCharacterDefaultInputs::Clone() const
```

AST · строки 54–59

```
57 Объявляет — FCharacterDefaultInputs* CopyPtr = new FCharacterDefaultInputs(*this);
58 Возвращает CopyPtr
```

<a id="sym-271942"></a>

## FCharacterDefaultInputs::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 61 · function

```
bool FCharacterDefaultInputs::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 61–92

```
63 Вызывает Super::NetSerialize(Ar, Map, bOutSuccess)
65 Операция — Ar << MoveInputType
67 Вызывает SerializePackedVector<100, 30>(MoveInput, Ar)
68 Вызывает SerializeFixedVector<1, 16>(OrientationIntent, Ar)
69 Вызывает ControlRotation.SerializeCompressedShort(Ar)
71 Операция — Ar << SuggestedMovementMode
73 Вызывает Ar.SerializeBits(&bUsingMovementBase, 1)
75 Если (bUsingMovementBase)
77   Операция — Ar << MovementBase
78   Операция — Ar << MovementBaseBoneName
80 Иначе
80   Если (Ar.IsLoading())
83     Записывает в MovementBase значение nullptr
84     Записывает в MovementBaseBoneName значение NAME_None
87 Вызывает Ar.SerializeBits(&bIsJumpJustPressed, 1)
88 Вызывает Ar.SerializeBits(&bIsJumpPressed, 1)
90 Записывает в bOutSuccess значение true
91 Возвращает true
```

<a id="sym-271943"></a>

## FCharacterDefaultInputs::ToString

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 95 · function

```
void FCharacterDefaultInputs::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 95–114

```
97 Вызывает Super::ToString(Out)
99 Вызывает Out.Appendf("MoveInput: %s (Type %u)\n", TCHAR_TO_ANSI(*MoveInput.ToCompactString()), uint32{EnumToUnderlyingType(MoveInputType)})
100 Вызывает Out.Appendf("OrientationIntent: X=%.2f Y=%.2f Z=%.2f\n", OrientationIntent.X, OrientationIntent.Y, OrientationIntent.Z)
101 Вызывает Out.Appendf("ControlRotation: P=%.2f Y=%.2f R=%.2f\n", ControlRotation.Pitch, ControlRotation.Yaw, ControlRotation.Roll)
102 Вызывает Out.Appendf("SuggestedMovementMode: %s\n", TCHAR_TO_ANSI(*SuggestedMovementMode.ToString()))
104 Если (MovementBase)
106   Вызывает Out.Appendf("MovementBase: %s (bone %s)\n", TCHAR_TO_ANSI(*GetNameSafe(MovementBase->GetOwner())), TCHAR_TO_ANSI(*MovementBaseBoneName.ToString()))
108 Иначе
110   Вызывает Out.Appendf("MovementBase: none\n")
113 Вызывает Out.Appendf("bIsJumpPressed: %i\tbIsJumpJustPressed: %i\n", bIsJumpPressed, bIsJumpJustPressed)
```

<a id="sym-271944"></a>

## FCharacterDefaultInputs::ShouldReconcile

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 116 · function

```
bool FCharacterDefaultInputs::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

AST · строки 116–120

```
118 Объявляет — const FCharacterDefaultInputs& TypedAuthority = static_cast<const FCharacterDefaultInputs&>(AuthorityState);
119 Возвращает *this != TypedAuthority
```

<a id="sym-271945"></a>

## FCharacterDefaultInputs::Interpolate

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 122 · function

```
void FCharacterDefaultInputs::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

AST · строки 122–149

```
124 Объявляет — const FCharacterDefaultInputs& TypedFrom = static_cast<const FCharacterDefaultInputs&>(From);
125 Объявляет — const FCharacterDefaultInputs& TypedTo = static_cast<const FCharacterDefaultInputs&>(To);
127 Объявляет — const FCharacterDefaultInputs* ClosestInputs = Pct + UE_SMALL_NUMBER < 0.5f ? &TypedFrom : &TypedTo;
130 Записывает в bIsJumpJustPressed значение (!TypedFrom.bIsJumpJustPressed && !TypedFrom.bIsJumpPressed) && (!ClosestInputs->bIsJumpJustPressed && ClosestInputs->bIsJumpPressed)
131 Записывает в bIsJumpPressed значение ClosestInputs->bIsJumpPressed
134 Записывает в SuggestedMovementMode значение ClosestInputs->SuggestedMovementMode
136 Вызывает SetMoveInput(ClosestInputs->GetMoveInputType(), FMath::Lerp(TypedFrom.GetMoveInput(), TypedTo.GetMoveInput(), Pct))
139 Если (!TypedFrom.OrientationIntent.IsNearlyZero() && !TypedTo.OrientationIntent.IsNearlyZero())
141   Записывает в OrientationIntent значение FQuat::Slerp(TypedFrom.OrientationIntent.ToOrientationQuat(), TypedTo.OrientationIntent.ToOrientationQuat(), Pct).GetForwardVector()
143 Иначе
145   Записывает в OrientationIntent значение ClosestInputs->OrientationIntent
148 Записывает в ControlRotation значение FQuat::Slerp(TypedFrom.ControlRotation.Quaternion(), TypedTo.ControlRotation.Quaternion(), Pct).Rotator()
```

<a id="sym-271946"></a>

## FCharacterDefaultInputs::Merge

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 151 · function

```
void FCharacterDefaultInputs::Merge(const FMoverDataStructBase & From)
```

AST · строки 151–179

```
153 Объявляет — const FCharacterDefaultInputs& TypedFrom = static_cast<const FCharacterDefaultInputs&>(From);
156 Обновляет bIsJumpJustPressed операцией |= с TypedFrom.bIsJumpJustPressed
157 Обновляет bIsJumpPressed операцией |= с TypedFrom.bIsJumpPressed
160 Если (GetMoveInputType() == TypedFrom.GetMoveInputType())
162   Вызывает SetMoveInput(GetMoveInputType(), (GetMoveInput() + TypedFrom.GetMoveInput()) * 0.5)
167 Если (!OrientationIntent.IsNearlyZero() && !TypedFrom.OrientationIntent.IsNearlyZero())
169   Записывает в OrientationIntent значение FQuat::Slerp(OrientationIntent.ToOrientationQuat(), TypedFrom.OrientationIntent.ToOrientationQuat(), 0.5f).GetForwardVector()
173 Записывает в ControlRotation значение FQuat::Slerp(ControlRotation.Quaternion(), TypedFrom.ControlRotation.Quaternion(), 0.5f).Rotator()
```

<a id="sym-271947"></a>

## FCharacterDefaultInputs::Decay

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 187 · function

```
void FCharacterDefaultInputs::Decay(float DecayAmount)
```

AST · строки 187–192

```
189 Обновляет DecayAmount операцией *= с CharacterDefaultInputsDecayAmountMultiplier
191 Обновляет MoveInput операцией *= с (1.0f - DecayAmount)
```

<a id="sym-271948"></a>

## FMoverDefaultSyncState::Clone

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 196 · function

```
FMoverDataStructBase * FMoverDefaultSyncState::Clone() const
```

AST · строки 196–201

```
199 Объявляет — FMoverDefaultSyncState* CopyPtr = new FMoverDefaultSyncState(*this);
200 Возвращает CopyPtr
```

<a id="sym-271949"></a>

## FMoverDefaultSyncState::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 203 · function

```
bool FMoverDefaultSyncState::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 203–233

```
205 Вызывает Super::NetSerialize(Ar, Map, bOutSuccess)
207 Вызывает SerializePackedVector<100, 30>(Location, Ar)
208 Вызывает SerializeFixedVector<2, 8>(MoveDirectionIntent, Ar)
209 Вызывает SerializePackedVector<10, 16>(Velocity, Ar)
210 Вызывает SerializePackedVector<10, 16>(AngularVelocityDegrees, Ar)
211 Вызывает Orientation.SerializeCompressedShort(Ar)
214 Объявляет — bool bIsUsingMovementBase = (Ar.IsSaving() ? MovementBase.IsValid() : false);
215 Вызывает Ar.SerializeBits(&bIsUsingMovementBase, 1)
217 Если (bIsUsingMovementBase)
219   Операция — Ar << MovementBase
220   Операция — Ar << MovementBaseBoneName
222   Вызывает SerializePackedVector<100, 30>(MovementBasePos, Ar)
223   Вызывает MovementBaseQuat.NetSerialize(Ar, Map, bOutSuccess)
225 Иначе
225   Если (Ar.IsLoading())
227     Записывает в MovementBase значение nullptr
228     Записывает в MovementBaseBoneName значение NAME_None
231 Записывает в bOutSuccess значение true
232 Возвращает true
```

<a id="sym-271950"></a>

## FMoverDefaultSyncState::ToString

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 235 · function

```
void FMoverDefaultSyncState::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 235–255

```
237 Вызывает Super::ToString(Out)
239 Вызывает Out.Appendf("Loc: X=%.2f Y=%.2f Z=%.2f\n", Location.X, Location.Y, Location.Z)
240 Вызывает Out.Appendf("Intent: X=%.2f Y=%.2f Z=%.2f\n", MoveDirectionIntent.X, MoveDirectionIntent.Y, MoveDirectionIntent.Z)
241 Вызывает Out.Appendf("Vel: X=%.2f Y=%.2f Z=%.2f\n", Velocity.X, Velocity.Y, Velocity.Z)
242 Вызывает Out.Appendf("Ang Vel: X=%.2f Y=%.2f Z=%.2f\n", AngularVelocityDegrees.X, AngularVelocityDegrees.Y, AngularVelocityDegrees.Z)
243 Вызывает Out.Appendf("Orient: P=%.2f Y=%.2f R=%.2f\n", Orientation.Pitch, Orientation.Yaw, Orientation.Roll)
245 Если (const UPrimitiveComponent* MovementBasePtr = MovementBase.Get())
247   Вызывает Out.Appendf("MovementBase: %s (bone %s)\n", TCHAR_TO_ANSI(*GetNameSafe(MovementBasePtr->GetOwner())), TCHAR_TO_ANSI(*MovementBaseBoneName.ToString()))
248   Вызывает Out.Appendf("    BasePos: %s   BaseRot: %s\n", TCHAR_TO_ANSI(*MovementBasePos.ToCompactString()), TCHAR_TO_ANSI(*MovementBaseQuat.Rotator().ToCompactString()))
250 Иначе
252   Вызывает Out.Appendf("MovementBase: none\n")
```

<a id="sym-271951"></a>

## FMoverDefaultSyncState::ShouldReconcile

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 258 · function

```
bool FMoverDefaultSyncState::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

AST · строки 258–280

```
260 Объявляет — const FMoverDefaultSyncState* AuthoritySyncState = static_cast<const FMoverDefaultSyncState*>(&AuthorityState);
261 Объявляет — const float DistErrorTolerance = 5.f;
263 Объявляет — const bool bAreInDifferentSpaces = !((MovementBase.HasSameIndexAndSerialNumber(AuthoritySyncState->MovementBase)) && (MovementBaseBoneName == AuthoritySyncState->MovementBaseBoneName));
265 Объявляет — bool bIsNearEnough = false;
267 Если (!bAreInDifferentSpaces)
269   Если (MovementBase.IsValid())
271     Записывает в bIsNearEnough значение GetLocation_BaseSpace().Equals(AuthoritySyncState->GetLocation_BaseSpace(), DistErrorTolerance)
273   Иначе
275     Записывает в bIsNearEnough значение GetLocation_WorldSpace().Equals(AuthoritySyncState->GetLocation_WorldSpace(), DistErrorTolerance)
279 Возвращает bAreInDifferentSpaces || !bIsNearEnough
```

<a id="sym-271952"></a>

## FMoverDefaultSyncState::Interpolate

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 283 · function

```
void FMoverDefaultSyncState::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

AST с фрагментами · строки 283–346

```
285 Объявляет — const FMoverDefaultSyncState* FromState = static_cast<const FMoverDefaultSyncState*>(&From);
286 Объявляет — const FMoverDefaultSyncState* ToState = static_cast<const FMoverDefaultSyncState*>(&To);
289 Объявляет — static constexpr float TeleportThreshold = 500.f * 500.f;
290 Если (FVector::DistSquared(FromState->GetLocation_WorldSpace(), ToState->GetLocation_WorldSpace()) > TeleportThreshold)
292   Записывает в *this значение *ToState
294 Иначе
298   Записывает в MovementBase значение ToState->MovementBase
299   Записывает в MovementBaseBoneName значение ToState->MovementBaseBoneName
300   Записывает в MovementBasePos значение ToState->MovementBasePos
301   Записывает в MovementBaseQuat значение ToState->MovementBaseQuat
303   Объявляет — FVector FromLocation_ToSpace, FromIntent_ToSpace, FromVelocity_ToSpace, FromAngularVelocity_ToSpace;
304   Объявляет — FRotator FromOrientation_ToSpace;
308   Если (FromState->MovementBase.HasSameIndexAndSerialNumber(ToState->MovementBase) && FromState->MovementBaseBoneName == ToState->MovementBaseBoneName)
310     Если (FromState->MovementBase.IsValid())
312       Записывает в MovementBasePos значение FMath::Lerp(FromState->MovementBasePos, ToState->MovementBasePos, Pct)
313       Записывает в MovementBaseQuat значение FQuat::Slerp(FromState->MovementBaseQuat, ToState->MovementBaseQuat, Pct)
316     Записывает в FromLocation_ToSpace значение FromState->Location
317     Записывает в FromIntent_ToSpace значение FromState->MoveDirectionIntent
318     Записывает в FromVelocity_ToSpace значение FromState->Velocity
319     Записывает в FromAngularVelocity_ToSpace значение FromState->AngularVelocityDegrees
320     Записывает в FromOrientation_ToSpace значение FromState->Orientation
322   Иначе
322     Если (ToState->MovementBase.IsValid())
324       Вызывает UBasedMovementUtils::TransformLocationToLocal(ToState->MovementBasePos, ToState->MovementBaseQuat, FromState->GetLocation_WorldSpace(), OUT FromLocation_ToSpace)
325       Вызывает UBasedMovementUtils::TransformDirectionToLocal(ToState->MovementBaseQuat, FromState->GetIntent_WorldSpace(), OUT FromIntent_ToSpace)
326       Вызывает UBasedMovementUtils::TransformDirectionToLocal(ToState->MovementBaseQuat, FromState->GetVelocity_WorldSpace(), OUT FromVelocity_ToSpace)
327       Вызывает UBasedMovementUtils::TransformDirectionToLocal(ToState->MovementBaseQuat, FromState->GetAngularVelocityDegrees_WorldSpace(), OUT FromAngularVelocity_ToSpace)
328       Вызывает UBasedMovementUtils::TransformRotatorToLocal(ToState->MovementBaseQuat, FromState->GetOrientation_WorldSpace(), OUT FromOrientation_ToSpace)
330     Иначе
330       Если (FromState->MovementBase.IsValid())
332         Записывает в FromLocation_ToSpace значение FromState->GetLocation_WorldSpace()
333         Записывает в FromIntent_ToSpace значение FromState->GetIntent_WorldSpace()
334         Записывает в FromVelocity_ToSpace значение FromState->GetVelocity_WorldSpace()
335         Записывает в FromAngularVelocity_ToSpace значение FromState->GetAngularVelocityDegrees_WorldSpace()
336         Записывает в FromOrientation_ToSpace значение FromState->GetOrientation_WorldSpace()
339   Записывает в Location значение FMath::Lerp(FromLocation_ToSpace, ToState->Location, Pct)
340   Записывает в MoveDirectionIntent значение FMath::Lerp(FromIntent_ToSpace, ToState->MoveDirectionIntent, Pct)
341   Записывает в Velocity значение FMath::Lerp(FromVelocity_ToSpace, ToState->Velocity, Pct)
342   Записывает в AngularVelocityDegrees значение FMath::Lerp(FromAngularVelocity_ToSpace,ToState->AngularVelocityDegrees, Pct)
343   Записывает в Orientation значение FMath::Lerp(FromOrientation_ToSpace, ToState->Orientation, Pct)
```

<a id="sym-271953"></a>

## FMoverDefaultSyncState::SetTransforms_WorldSpace

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 348 · function

```
void FMoverDefaultSyncState::SetTransforms_WorldSpace(FVector WorldLocation,FRotator WorldOrient,FVector WorldVelocity,UPrimitiveComponent * Base,FName BaseBone)
```

Передаёт управление SetTransforms_WorldSpace с аргументами WorldLocation, WorldOrient, WorldVelocity, FVector::ZeroVector, Base, BaseBone. Сам вызов записан как отдельная инструкция.

AST · строки 348–352

```
351 Вызывает SetTransforms_WorldSpace(WorldLocation, WorldOrient, WorldVelocity, FVector::ZeroVector, Base, BaseBone)
```

<a id="sym-271954"></a>

## FMoverDefaultSyncState::SetTransforms_WorldSpace

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 354 · function

```
void FMoverDefaultSyncState::SetTransforms_WorldSpace(FVector WorldLocation,FRotator WorldOrient,FVector WorldVelocity,FVector WorldAngularVelocityDegrees,UPrimitiveComponent * Base,FName BaseBone)
```

AST с фрагментами · строки 354–375

```
356 Если (SetMovementBase(Base, BaseBone))
358   Фрагмент с неоднозначным синтаксисом — UBasedMovementUtils::TransformLocationToLocal( MovementBasePos, MovementBaseQuat, WorldLocation, OUT Location)
358   Операция — ;
359   Фрагмент с неоднозначным синтаксисом — UBasedMovementUtils::TransformRotatorToLocal( MovementBaseQuat, WorldOrient, OUT Orientation)
359   Операция — ;
360   Фрагмент с неоднозначным синтаксисом — UBasedMovementUtils::TransformDirectionToLocal( MovementBaseQuat, WorldVelocity, OUT Velocity)
360   Операция — ;
361   Фрагмент с неоднозначным синтаксисом — UBasedMovementUtils::TransformDirectionToLocal( MovementBaseQuat, WorldAngularVelocityDegrees, OUT AngularVelocityDegrees)
361   Операция — ;
363 Иначе
365   Если (Base)
367     Вызывает UE_LOGF(LogMover, Warning, "Failed to set base as %ls. Falling back to world space movement", *GetNameSafe(Base->GetOwner()))
370   Записывает в Location значение WorldLocation
371   Записывает в Orientation значение WorldOrient
372   Записывает в Velocity значение WorldVelocity
373   Записывает в AngularVelocityDegrees значение WorldAngularVelocityDegrees
```

<a id="sym-271955"></a>

## FMoverDefaultSyncState::SetMovementBase

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 378 · function

```
bool FMoverDefaultSyncState::SetMovementBase(UPrimitiveComponent * Base,FName BaseBone)
```

AST · строки 378–385

```
380 Записывает в MovementBase значение Base
381 Записывает в MovementBaseBoneName значение BaseBone
383 Объявляет — const bool bDidCaptureBaseTransform = UpdateCurrentMovementBase();
384 Возвращает !Base || bDidCaptureBaseTransform
```

<a id="sym-271956"></a>

## FMoverDefaultSyncState::UpdateCurrentMovementBase

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 388 · function

```
bool FMoverDefaultSyncState::UpdateCurrentMovementBase()
```

AST с фрагментами · строки 388–406

```
390 Объявляет — bool bDidGetBaseTransform = false;
392 Если (const UPrimitiveComponent* MovementBasePtr = MovementBase.Get())
394   Записывает в bDidGetBaseTransform значение UBasedMovementUtils::GetMovementBaseTransform(MovementBasePtr, MovementBaseBoneName, OUT MovementBasePos, OUT MovementBaseQuat)
397 Если (!bDidGetBaseTransform)
399   Записывает в MovementBase значение nullptr
400   Записывает в MovementBaseBoneName значение NAME_None
401   Записывает в MovementBasePos значение FVector::ZeroVector
402   Записывает в MovementBaseQuat значение FQuat::Identity
405 Возвращает bDidGetBaseTransform
```

<a id="sym-271957"></a>

## FMoverDefaultSyncState::IsNearlyEqual

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 408 · function

```
bool FMoverDefaultSyncState::IsNearlyEqual(const FMoverDefaultSyncState & Other) const
```

AST · строки 408–421

```
410 Объявляет — const bool bHasSameBaseBaseInfo = (!MovementBase.IsValid() && !Other.MovementBase.IsValid()) || (MovementBase == Other.MovementBase && MovementBaseBoneName == Other.MovementBaseBoneName && (MovementBasePos - Other.MovementBasePos).IsNearlyZero() && MovementBaseQuat.Equals(Other.MovementBaseQuat));
416 Возвращает (Location-Other.Location).IsNearlyZero() && (Orientation-Other.Orientation).IsNearlyZero() && (Velocity-Other.Velocity).IsNearlyZero() &&(AngularVelocityDegrees-Other.AngularVelocityDegrees).IsNearlyZero() && (MoveDirectionIntent-Other.MoveDirectionIntent).IsNearlyZero() && bHasSameBaseBaseInfo
```

<a id="sym-271958"></a>

## FMoverDefaultSyncState::GetLocation_WorldSpace

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 423 · function

```
FVector FMoverDefaultSyncState::GetLocation_WorldSpace() const
```

AST · строки 423–431

```
425 Если (MovementBase.IsValid())
427   Возвращает FTransform(MovementBaseQuat, MovementBasePos).TransformPositionNoScale(Location)
430 Возвращает Location
```

<a id="sym-271959"></a>

## FMoverDefaultSyncState::GetLocation_BaseSpace

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 433 · function

```
FVector FMoverDefaultSyncState::GetLocation_BaseSpace() const
```

AST · строки 433–436

```
435 Возвращает Location
```

<a id="sym-271960"></a>

## FMoverDefaultSyncState::GetIntent_WorldSpace

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 439 · function

```
FVector FMoverDefaultSyncState::GetIntent_WorldSpace() const
```

AST · строки 439–447

```
441 Если (MovementBase.IsValid())
443   Возвращает MovementBaseQuat.RotateVector(MoveDirectionIntent)
446 Возвращает MoveDirectionIntent
```

<a id="sym-271961"></a>

## FMoverDefaultSyncState::GetIntent_BaseSpace

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 449 · function

```
FVector FMoverDefaultSyncState::GetIntent_BaseSpace() const
```

AST · строки 449–452

```
451 Возвращает MoveDirectionIntent
```

<a id="sym-271962"></a>

## FMoverDefaultSyncState::GetVelocity_WorldSpace

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 454 · function

```
FVector FMoverDefaultSyncState::GetVelocity_WorldSpace() const
```

AST · строки 454–462

```
456 Если (MovementBase.IsValid())
458   Возвращает MovementBaseQuat.RotateVector(Velocity)
461 Возвращает Velocity
```

<a id="sym-271963"></a>

## FMoverDefaultSyncState::GetVelocity_BaseSpace

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 464 · function

```
FVector FMoverDefaultSyncState::GetVelocity_BaseSpace() const
```

AST · строки 464–467

```
466 Возвращает Velocity
```

<a id="sym-271964"></a>

## FMoverDefaultSyncState::GetOrientation_WorldSpace

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 470 · function

```
FRotator FMoverDefaultSyncState::GetOrientation_WorldSpace() const
```

AST · строки 470–478

```
472 Если (MovementBase.IsValid())
474   Возвращает (MovementBaseQuat * FQuat(Orientation)).Rotator()
477 Возвращает Orientation
```

<a id="sym-271965"></a>

## FMoverDefaultSyncState::GetOrientation_BaseSpace

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 481 · function

```
FRotator FMoverDefaultSyncState::GetOrientation_BaseSpace() const
```

AST · строки 481–484

```
483 Возвращает Orientation
```

<a id="sym-271966"></a>

## FMoverDefaultSyncState::GetTransform_WorldSpace

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 486 · function

```
FTransform FMoverDefaultSyncState::GetTransform_WorldSpace() const
```

AST · строки 486–494

```
488 Если (MovementBase.IsValid())
490   Возвращает FTransform(Orientation, Location) * FTransform(MovementBaseQuat, MovementBasePos)
493 Возвращает FTransform(Orientation, Location)
```

<a id="sym-271967"></a>

## FMoverDefaultSyncState::GetTransform_BaseSpace

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 496 · function

```
FTransform FMoverDefaultSyncState::GetTransform_BaseSpace() const
```

Возвращает результат FTransform с аргументами Orientation, Location. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 496–499

```
498 Возвращает FTransform(Orientation, Location)
```

<a id="sym-271968"></a>

## FMoverDefaultSyncState::GetAngularVelocityDegrees_WorldSpace

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 501 · function

```
FVector FMoverDefaultSyncState::GetAngularVelocityDegrees_WorldSpace() const
```

AST · строки 501–509

```
503 Если (MovementBase.IsValid())
505   Возвращает MovementBaseQuat.RotateVector(AngularVelocityDegrees)
508 Возвращает AngularVelocityDegrees
```

<a id="sym-271969"></a>

## FMoverDefaultSyncState::GetAngularVelocityDegrees_BaseSpace

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 511 · function

```
FVector FMoverDefaultSyncState::GetAngularVelocityDegrees_BaseSpace() const
```

AST · строки 511–514

```
513 Возвращает AngularVelocityDegrees
```

<a id="sym-271970"></a>

## UMoverDataModelBlueprintLibrary::SetDirectionalInput

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 519 · function

```
void UMoverDataModelBlueprintLibrary::SetDirectionalInput(FCharacterDefaultInputs & Inputs,const FVector & DirectionInput)
```

Передаёт управление Inputs.SetMoveInput с аргументами EMoveInputType::DirectionalIntent, DirectionInput. Сам вызов записан как отдельная инструкция.

AST · строки 519–522

```
521 Вызывает Inputs.SetMoveInput(EMoveInputType::DirectionalIntent, DirectionInput)
```

<a id="sym-271971"></a>

## UMoverDataModelBlueprintLibrary::SetVelocityInput

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 524 · function

```
void UMoverDataModelBlueprintLibrary::SetVelocityInput(FCharacterDefaultInputs & Inputs,const FVector & VelocityInput)
```

Передаёт управление Inputs.SetMoveInput с аргументами EMoveInputType::Velocity, VelocityInput. Сам вызов записан как отдельная инструкция.

AST · строки 524–527

```
526 Вызывает Inputs.SetMoveInput(EMoveInputType::Velocity, VelocityInput)
```

<a id="sym-271972"></a>

## UMoverDataModelBlueprintLibrary::GetMoveDirectionIntentFromInputs

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 529 · function

```
FVector UMoverDataModelBlueprintLibrary::GetMoveDirectionIntentFromInputs(const FCharacterDefaultInputs & Inputs)
```

Возвращает результат Inputs.GetMoveInput_WorldSpace без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 529–532

```
531 Возвращает Inputs.GetMoveInput_WorldSpace()
```

<a id="sym-271973"></a>

## UMoverDataModelBlueprintLibrary::GetLocationFromSyncState

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 534 · function

```
FVector UMoverDataModelBlueprintLibrary::GetLocationFromSyncState(const FMoverDefaultSyncState & SyncState)
```

Возвращает результат SyncState.GetLocation_WorldSpace без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 534–537

```
536 Возвращает SyncState.GetLocation_WorldSpace()
```

<a id="sym-271974"></a>

## UMoverDataModelBlueprintLibrary::GetMoveDirectionIntentFromSyncState

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 539 · function

```
FVector UMoverDataModelBlueprintLibrary::GetMoveDirectionIntentFromSyncState(const FMoverDefaultSyncState & SyncState)
```

Возвращает результат SyncState.GetIntent_WorldSpace без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 539–542

```
541 Возвращает SyncState.GetIntent_WorldSpace()
```

<a id="sym-271975"></a>

## UMoverDataModelBlueprintLibrary::GetVelocityFromSyncState

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 544 · function

```
FVector UMoverDataModelBlueprintLibrary::GetVelocityFromSyncState(const FMoverDefaultSyncState & SyncState)
```

Возвращает результат SyncState.GetVelocity_WorldSpace без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 544–547

```
546 Возвращает SyncState.GetVelocity_WorldSpace()
```

<a id="sym-271976"></a>

## UMoverDataModelBlueprintLibrary::GetAngularVelocityDegreesFromSyncState

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 549 · function

```
FVector UMoverDataModelBlueprintLibrary::GetAngularVelocityDegreesFromSyncState(const FMoverDefaultSyncState & SyncState)
```

Возвращает результат SyncState.GetAngularVelocityDegrees_WorldSpace без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 549–552

```
551 Возвращает SyncState.GetAngularVelocityDegrees_WorldSpace()
```

<a id="sym-271977"></a>

## UMoverDataModelBlueprintLibrary::GetOrientationFromSyncState

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 554 · function

```
FRotator UMoverDataModelBlueprintLibrary::GetOrientationFromSyncState(const FMoverDefaultSyncState & SyncState)
```

Возвращает результат SyncState.GetOrientation_WorldSpace без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 554–557

```
556 Возвращает SyncState.GetOrientation_WorldSpace()
```

<a id="sym-271978"></a>

## FMoverAIInputs::Clone

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 563 · function

```
FMoverDataStructBase * FMoverAIInputs::Clone() const
```

AST · строки 563–567

```
565 Объявляет — FMoverAIInputs* CopyPtr = new FMoverAIInputs(*this);
566 Возвращает CopyPtr
```

<a id="sym-271979"></a>

## FMoverAIInputs::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 569 · function

```
bool FMoverAIInputs::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 569–577

```
571 Вызывает Super::NetSerialize(Ar, Map, bOutSuccess)
573 Операция — Ar << RVOVelocityDelta
575 Записывает в bOutSuccess значение true
576 Возвращает true
```

<a id="sym-271980"></a>

## FMoverAIInputs::ToString

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 579 · function

```
void FMoverAIInputs::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 579–584

```
581 Вызывает Super::ToString(Out)
583 Вызывает Out.Appendf("ROVVelDelta: X=%.2f Y=%.2f Z=%.2f\n", RVOVelocityDelta.X, RVOVelocityDelta.Y, RVOVelocityDelta.Z)
```

<a id="sym-271981"></a>

## FMoverAIInputs::ShouldReconcile

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 586 · function

```
bool FMoverAIInputs::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

AST · строки 586–590

```
588 Объявляет — const FMoverAIInputs& TypedAuthority = static_cast<const FMoverAIInputs&>(AuthorityState);
589 Возвращает TypedAuthority.RVOVelocityDelta != RVOVelocityDelta
```

<a id="sym-271982"></a>

## FMoverAIInputs::Interpolate

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 592 · function

```
void FMoverAIInputs::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

AST · строки 592–598

```
594 Объявляет — const FMoverAIInputs& TypedFrom = static_cast<const FMoverAIInputs&>(From);
595 Объявляет — const FMoverAIInputs& TypedTo = static_cast<const FMoverAIInputs&>(To);
597 Записывает в RVOVelocityDelta значение FMath::Lerp(TypedFrom.RVOVelocityDelta, TypedTo.RVOVelocityDelta, Pct)
```

<a id="sym-271983"></a>

## FMoverAIInputs::Merge

Plugins/Experimental/Mover/Source/Mover/Private/MoverDataModelTypes.cpp, строка 600 · function

```
void FMoverAIInputs::Merge(const FMoverDataStructBase & From)
```

AST · строки 600–602

```
601 Пустое тело функции.
```

<a id="sym-271984"></a>

## UMoverDeveloperSettings::UMoverDeveloperSettings

Plugins/Experimental/Mover/Source/Mover/Private/MoverDeveloperSettings.cpp, строка 7 · function

```
UMoverDeveloperSettings::UMoverDeveloperSettings()
```

AST · строки 7–10

```
8 Инициализирует — : MaxTimesToRefundSubstep(10)
9 Пустое тело функции.
```

<a id="sym-271985"></a>

## LogGameplayTagDriftDetect

Plugins/Experimental/Mover/Source/Mover/Private/MoverGameplayTagLog.cpp, строка 6 · function

```
void LogGameplayTagDriftDetect(const FString & ActorName,const TCHAR * RoleStr,const FMoverTimeStep & TimeStep,const FGameplayTag & Tag,bool bWasAdded,const TArray<TSharedPtr<FMoverSimulationEventData>> & Events,const FGameplayTagContainer & PreviousTags,const FGameplayTagContainer & NewTags)
```

AST · строки 6–51

```
16 Если (!MoverCVars::bEnableGameplayTagLog)
18   Завершает вызов без значения
21 Вызывает UE_LOGF(LogMover, Log, "[GameplayTagLog][GT:DriftDetect] Actor=%ls Role=%ls Frame=%d TimeMs=%.3f IsResim=%d IsFirstResim=%d Tag=%ls Change=%ls Status=MissingEvent EventQueueSize=%d PreviousTags=[%ls] NewTags=[%ls]", *ActorName, RoleStr, TimeStep.ServerFrame, TimeStep.BaseSimTimeMs, (int32)TimeStep.bIsResimulating, (int32)TimeStep.bIsFirstResimFrame, *Tag.ToString(), bWasAdded ? TEXT("Added") : TEXT("Removed"), Events.Num(), *PreviousTags.ToStringSimple(), *NewTags.ToStringSimple())
29 Перебор — for (const TSharedPtr<FMoverSimulationEventData>& E : Events)
31   Если (!E.IsValid())
33     Переходит к следующей итерации — continue;
36   Объявляет — const FMoverGameplayTagChangeEventData* TagEvent = E->CastTo<FMoverGameplayTagChangeEventData>();
37   Если (TagEvent)
39     Вызывает UE_LOGF(LogMover, Log, "[GameplayTagLog][GT:DriftDetect:Event] Actor=%ls Role=%ls Frame=%d TimeMs=%.3f IsResim=%d IsRollback=%d Tag=%ls Change=%ls", *ActorName, RoleStr, E->Context.ServerFrame, E->Context.EventTimeMs, (int32)E->Context.bIsDuringResimulation, (int32)E->Context.bIsCausedByRollback, *TagEvent->Tag.ToString(), TagEvent->bWasAdded ? TEXT("Added") : TEXT("Removed"))
44   Иначе
46     Вызывает UE_LOGF(LogMover, Log, "[GameplayTagLog][GT:DriftDetect:Event] Actor=%ls Role=%ls Frame=%d TimeMs=%.3f IsResim=%d IsRollback=%d", *ActorName, RoleStr, E->Context.ServerFrame, E->Context.EventTimeMs, (int32)E->Context.bIsDuringResimulation, (int32)E->Context.bIsCausedByRollback)
```

<a id="sym-271986"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/Mover/Source/Mover/Private/MoverLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogMover)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-271987"></a>

## FMoverModule::StartupModule

Plugins/Experimental/Mover/Source/Mover/Private/MoverModule.cpp, строка 31 · function

```
void FMoverModule::StartupModule()
```

AST · строки 31–61

```
35 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("Mover.LocalPlayer.ShowTrail"), TEXT("Toggles showing the players trail according to the mover component. Trail will show previous path and some information on rollbacks. NOTE: this is applied the first local player controller."), FConsoleCommandWithWorldAndArgsDelegate::CreateRaw(this, &FMoverModule::ShowTrail), ECVF_Cheat ))
42 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("Mover.LocalPlayer.ShowTrajectory"), TEXT("Toggles showing the players trajectory according to the mover component. NOTE: this is applied the first local player controller"), FConsoleCommandWithWorldAndArgsDelegate::CreateRaw(this, &FMoverModule::ShowTrajectory), ECVF_Cheat ))
49 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("Mover.LocalPlayer.ShowCorrections"), TEXT("Toggles showing corrections that were applied to the actor. Green is the updated position after correction, Red was the position before correction. NOTE: this is applied the first local player controller."), FConsoleCommandWithWorldAndArgsDelegate::CreateRaw(this, &FMoverModule::ShowCorrections), ECVF_Cheat ))
56 Ветка препроцессора — #if WITH_GAMEPLAY_DEBUGGER
57   Объявляет — IGameplayDebugger& GameplayDebuggerModule = IGameplayDebugger::Get();
58   Вызывает GameplayDebuggerModule.RegisterCategory(MOVER_CATEGORY_NAME, IGameplayDebugger::FOnGetCategory::CreateStatic(&FGameplayDebuggerCategory_Mover::MakeInstance))
59   Вызывает GameplayDebuggerModule.NotifyCategoriesChanged()
```

<a id="sym-271988"></a>

## FMoverModule::ShutdownModule

Plugins/Experimental/Mover/Source/Mover/Private/MoverModule.cpp, строка 63 · function

```
void FMoverModule::ShutdownModule()
```

AST · строки 63–76

```
68 Ветка препроцессора — #if WITH_GAMEPLAY_DEBUGGER
69   Если (IGameplayDebugger::IsAvailable())
71     Объявляет — IGameplayDebugger& GameplayDebuggerModule = IGameplayDebugger::Get();
72     Вызывает GameplayDebuggerModule.UnregisterCategory(MOVER_CATEGORY_NAME)
73     Вызывает GameplayDebuggerModule.NotifyCategoriesChanged()
```

<a id="sym-271989"></a>

## FMoverModule::ShowTrajectory

Plugins/Experimental/Mover/Source/Mover/Private/MoverModule.cpp, строка 78 · function

```
void FMoverModule::ShowTrajectory(const TArray<FString> & Args,UWorld * World)
```

AST · строки 78–96

```
80 Если (const APlayerController* PC = World->GetFirstPlayerController())
82   Объявляет — APawn* MyPawn = PC->GetPawn();
83   Если (UMoverDebugComponent* MoverDebugComponent = MyPawn ? Cast<UMoverDebugComponent>(MyPawn->GetComponentByClass(UMoverDebugComponent::StaticClass())) : nullptr)
85     Записывает в MoverDebugComponent->bShowTrajectory значение !MoverDebugComponent->bShowTrajectory
87   Иначе
89     Объявляет — UMoverDebugComponent* NewMoverDebugComponent = Cast<UMoverDebugComponent>(MyPawn->AddComponentByClass(UMoverDebugComponent::StaticClass(), false, FTransform::Identity, false));
90     Записывает в NewMoverDebugComponent->bShowTrajectory значение true
91     Записывает в NewMoverDebugComponent->bShowTrail значение false
92     Записывает в NewMoverDebugComponent->bShowCorrections значение false
93     Вызывает NewMoverDebugComponent->SetHistoryTracking(1.0f, 20.0f)
```

<a id="sym-271990"></a>

## FMoverModule::ShowTrail

Plugins/Experimental/Mover/Source/Mover/Private/MoverModule.cpp, строка 97 · function

```
void FMoverModule::ShowTrail(const TArray<FString> & Args,UWorld * World)
```

AST · строки 97–115

```
99 Если (const APlayerController* PC = World->GetFirstPlayerController())
101   Объявляет — APawn* MyPawn = PC->GetPawn();
102   Если (UMoverDebugComponent* MoverDebugComponent = MyPawn ? Cast<UMoverDebugComponent>(MyPawn->GetComponentByClass(UMoverDebugComponent::StaticClass())) : nullptr)
104     Записывает в MoverDebugComponent->bShowTrail значение !MoverDebugComponent->bShowTrail
106   Иначе
108     Объявляет — UMoverDebugComponent* NewMoverDebugComponent = Cast<UMoverDebugComponent>(MyPawn->AddComponentByClass(UMoverDebugComponent::StaticClass(), false, FTransform::Identity, false));
109     Записывает в NewMoverDebugComponent->bShowTrail значение true
110     Записывает в NewMoverDebugComponent->bShowTrajectory значение false
111     Записывает в NewMoverDebugComponent->bShowCorrections значение false
112     Вызывает NewMoverDebugComponent->SetHistoryTracking(1.0f, 20.0f)
```

<a id="sym-271991"></a>

## FMoverModule::ShowCorrections

Plugins/Experimental/Mover/Source/Mover/Private/MoverModule.cpp, строка 117 · function

```
void FMoverModule::ShowCorrections(const TArray<FString> & Args,UWorld * World)
```

AST · строки 117–135

```
119 Если (const APlayerController* PC = World->GetFirstPlayerController())
121   Объявляет — APawn* MyPawn = PC->GetPawn();
122   Если (UMoverDebugComponent* MoverDebugComponent = MyPawn ? Cast<UMoverDebugComponent>(MyPawn->GetComponentByClass(UMoverDebugComponent::StaticClass())) : nullptr)
124     Записывает в MoverDebugComponent->bShowCorrections значение !MoverDebugComponent->bShowCorrections
126   Иначе
128     Объявляет — UMoverDebugComponent* NewMoverDebugComponent = Cast<UMoverDebugComponent>(MyPawn->AddComponentByClass(UMoverDebugComponent::StaticClass(), false, FTransform::Identity, false));
129     Записывает в NewMoverDebugComponent->bShowTrail значение false
130     Записывает в NewMoverDebugComponent->bShowTrajectory значение false
131     Записывает в NewMoverDebugComponent->bShowCorrections значение true
132     Вызывает NewMoverDebugComponent->SetHistoryTracking(1.0f, 20.0f)
```

<a id="sym-271992"></a>

## UMoverTrajectoryPredictor::Predict

Plugins/Experimental/Mover/Source/Mover/Private/MoverPoseSearchTrajectoryPredictor.cpp, строка 12 · function

```
void UMoverTrajectoryPredictor::Predict(FTransformTrajectory & InOutTrajectory,int32 NumPredictionSamples,float SecondsPerPredictionSample,int NumHistorySamples)
```

AST · строки 12–22

```
15 Если (!MoverComponent)
17   Вызывает UE_LOGF(LogMover, Log, "Calling Predict without a Mover Component. This is invalid and the trajectory will not be modified.")
18   Завершает вызов без значения
21 Вызывает Predict(*MoverComponent, InOutTrajectory, NumPredictionSamples, SecondsPerPredictionSample, NumHistorySamples, static_cast<float>(MoverSamplingFrameRate.AsInterval()), bDisableGravity)
```

<a id="sym-271993"></a>

## UMoverTrajectoryPredictor::Predict

Plugins/Experimental/Mover/Source/Mover/Private/MoverPoseSearchTrajectoryPredictor.cpp, строка 24 · function

```
void UMoverTrajectoryPredictor::Predict(UMoverComponent & MoverComponent,FTransformTrajectory & InOutTrajectory,int32 NumPredictionSamples,float SecondsPerPredictionSample,int32 NumHistorySamples,float MoverSamplingInterval,bool bDisableGravity)
```

AST · строки 24–95

```
26 Объявляет — FMoverPredictTrajectoryParams PredictParams;
29 Объявляет — const float LookAheadTime = NumPredictionSamples * SecondsPerPredictionSample;
30 Объявляет — const int NumMoverPredictionSamplesRequired = FMath::FloorToInt32(LookAheadTime / MoverSamplingInterval) + 2;
32 Записывает в PredictParams.NumPredictionSamples значение NumMoverPredictionSamplesRequired
33 Записывает в PredictParams.SecondsPerSample значение MoverSamplingInterval
34 Записывает в PredictParams.bUseVisualComponentRoot значение true
35 Записывает в PredictParams.bDisableGravity значение bDisableGravity
38 Объявляет — TArray<FTrajectorySampleInfo> MoverPredictionSamples = MoverComponent.GetPredictedTrajectory(PredictParams);
40 Если (InOutTrajectory.Samples.Num() != (NumHistorySamples + 1 + NumPredictionSamples))
42   Вызывает UE_LOGF(LogMover, Warning, "UMoverTrajectoryPredictor::Predict - InOutTrajectory Samples array containing %d items does not match the requirement for %i history samples, 1 current sample, %i predicted samples", InOutTrajectory.Samples.Num(), NumHistorySamples, NumPredictionSamples)
44 Иначе
48   Объявляет — int MoverPredictionSampleIndex = 1;
51   Объявляет — float CurrentTime = InOutTrajectory.Samples[NumHistorySamples].TimeInSeconds;
54   Объявляет — auto SampleTimeToSeconds = [&](int32 Idx) -> float { return (MoverPredictionSamples[Idx].SimTimeMs - MoverPredictionSamples[0].SimTimeMs)*0.001f + CurrentTime; };
59   Объявляет — float TimeInSecondsUpper = SampleTimeToSeconds(MoverPredictionSampleIndex);
60   Объявляет — float AccumulatedSeconds = CurrentTime + SecondsPerPredictionSample;
62   Цикл — for (int32 i = 0; i < NumPredictionSamples; ++i)
65     Цикл с условием — while (AccumulatedSeconds > TimeInSecondsUpper && MoverPredictionSampleIndex < MoverPredictionSamples.Num() - 1)
67       Операция — MoverPredictionSampleIndex++
70       Записывает в TimeInSecondsUpper значение SampleTimeToSeconds(MoverPredictionSampleIndex)
73     Объявляет — const int PoseSampleIdx = i + NumHistorySamples + 1;
75     Объявляет — const float TimeInSecondsLower = SampleTimeToSeconds(MoverPredictionSampleIndex - 1);
76     Объявляет — const float DeltaTimeInSeconds = TimeInSecondsUpper - TimeInSecondsLower;
78     Объявляет — float T = 0.f;
79     Если (DeltaTimeInSeconds > UE_SMALL_NUMBER)
81       Записывает в T значение (AccumulatedSeconds - TimeInSecondsLower) / DeltaTimeInSeconds
82       Записывает в T значение FMath::Clamp(T, 0.f, 1.f)
85     Объявляет — const FTransform& MoverPredictLower = MoverPredictionSamples[MoverPredictionSampleIndex - 1].Transform;
86     Объявляет — const FTransform& MoverPredictUpper = MoverPredictionSamples[MoverPredictionSampleIndex].Transform;
88     Записывает в InOutTrajectory.Samples[PoseSampleIdx].Position значение FMath::Lerp(MoverPredictLower.GetLocation(), MoverPredictUpper.GetLocation(), T)
89     Записывает в InOutTrajectory.Samples[PoseSampleIdx].Facing значение FQuat::Slerp(MoverPredictLower.GetRotation(), MoverPredictUpper.GetRotation(), T)
90     Записывает в InOutTrajectory.Samples[PoseSampleIdx].TimeInSeconds значение AccumulatedSeconds
92     Обновляет AccumulatedSeconds операцией += с SecondsPerPredictionSample
```

<a id="sym-271994"></a>

## UMoverTrajectoryPredictor::Predict::__anon596ae1e70102

Plugins/Experimental/Mover/Source/Mover/Private/MoverPoseSearchTrajectoryPredictor.cpp, строка 55 · function

```
float UMoverTrajectoryPredictor::Predict::__anon596ae1e70102(int32 Idx)
```

Лямбда AST · строки 55–57

```
54 Захват лямбды — [&]
56 Возвращает (MoverPredictionSamples[Idx].SimTimeMs - MoverPredictionSamples[0].SimTimeMs)*0.001f + CurrentTime
```

<a id="sym-271995"></a>

## UMoverTrajectoryPredictor::GetGravity

Plugins/Experimental/Mover/Source/Mover/Private/MoverPoseSearchTrajectoryPredictor.cpp, строка 97 · function

```
void UMoverTrajectoryPredictor::GetGravity(FVector & OutGravityAccel)
```

AST · строки 97–107

```
99 Если (!MoverComponent)
101   Вызывает UE_LOGF(LogMover, Log, "Calling GetGravity without a Mover Component. Return value will be defaulted.")
102   Записывает в OutGravityAccel значение FVector::ZeroVector
103   Завершает вызов без значения
106 Записывает в OutGravityAccel значение MoverComponent->GetGravityAcceleration()
```

<a id="sym-271996"></a>

## UMoverTrajectoryPredictor::GetCurrentState

Plugins/Experimental/Mover/Source/Mover/Private/MoverPoseSearchTrajectoryPredictor.cpp, строка 110 · function

```
void UMoverTrajectoryPredictor::GetCurrentState(FVector & OutPosition,FQuat & OutFacing,FVector & OutVelocity)
```

AST · строки 110–121

```
112 Если (!MoverComponent)
114   Вызывает UE_LOGF(LogMover, Log, "Calling GetCurrentState without a Mover Component. Return values will be defaulted.")
115   Записывает в OutPosition значение OutVelocity = FVector::ZeroVector
116   Записывает в OutFacing значение FQuat::Identity
117   Завершает вызов без значения
120 Вызывает GetCurrentState(*MoverComponent, OutPosition, OutFacing, OutVelocity)
```

<a id="sym-271997"></a>

## UMoverTrajectoryPredictor::GetCurrentState

Plugins/Experimental/Mover/Source/Mover/Private/MoverPoseSearchTrajectoryPredictor.cpp, строка 123 · function

```
void UMoverTrajectoryPredictor::GetCurrentState(UMoverComponent & MoverComponent,FVector & OutPosition,FQuat & OutFacing,FVector & OutVelocity)
```

AST · строки 123–156

```
125 Объявляет — const USceneComponent* VisualComp = MoverComponent.GetPrimaryVisualComponent();
127 Если (VisualComp)
129   Записывает в OutPosition значение VisualComp->GetComponentLocation()
131 Иначе
133   Записывает в OutPosition значение MoverComponent.GetUpdatedComponentTransform().GetLocation()
136 Объявляет — const bool bOrientRotationToMovement = true;
138 Если (bOrientRotationToMovement)
140   Если (VisualComp)
142     Записывает в OutFacing значение VisualComp->GetComponentRotation().Quaternion()
144   Иначе
146     Записывает в OutFacing значение MoverComponent.GetUpdatedComponentTransform().GetRotation()
149 Иначе
155 Записывает в OutVelocity значение MoverComponent.GetVelocity()
```

<a id="sym-271998"></a>

## UMoverTrajectoryPredictor::GetVelocity

Plugins/Experimental/Mover/Source/Mover/Private/MoverPoseSearchTrajectoryPredictor.cpp, строка 159 · function

```
void UMoverTrajectoryPredictor::GetVelocity(FVector & OutVelocity)
```

AST · строки 159–169

```
161 Если (!MoverComponent)
163   Вызывает UE_LOGF(LogMover, Log, "Calling GetVelocity without a Mover Component. Return value will be defaulted.")
164   Записывает в OutVelocity значение FVector::ZeroVector
165   Завершает вызов без значения
168 Записывает в OutVelocity значение MoverComponent->GetVelocity()
```

<a id="sym-271999"></a>

## UMoverTrajectoryPredictor::GetAngularVelocity

Plugins/Experimental/Mover/Source/Mover/Private/MoverPoseSearchTrajectoryPredictor.cpp, строка 171 · function

```
void UMoverTrajectoryPredictor::GetAngularVelocity(FVector & OutAngularVelocityDegrees)
```

AST · строки 171–186

```
173 Записывает в OutAngularVelocityDegrees значение FVector::ZeroVector
175 Если (!MoverComponent)
177   Вызывает UE_LOGF(LogMover, Log, "Calling GetAngularVelocity without a Mover Component. Return value will be defaulted.")
178   Завершает вызов без значения
181 Объявляет — const FMoverSyncState& SyncState = MoverComponent->GetSyncState();
182 Если (const FMoverDefaultSyncState* DefaultSyncState = SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>())
184   Записывает в OutAngularVelocityDegrees значение DefaultSyncState->GetAngularVelocityDegrees_WorldSpace()
```

<a id="sym-272000"></a>

## UE::Mover::MakeSchedulingInfoForScheduledNetworkTime

Plugins/Experimental/Mover/Source/Mover/Private/MoverSchedulingUtils.cpp, строка 10 · function

```
FMoverSchedulingInfo UE::Mover::MakeSchedulingInfoForScheduledNetworkTime(const TScriptInterface<IMoverBackendLiaisonInterface> & Backend,const FMoverTimeStep & TimeStep)
```

AST · строки 10–18

```
12 Объявляет — FMoverTime ScheduledTime = ensure(Backend) ? Backend->GetScheduledNetworkTime(FMoverTime(TimeStep.ServerFrame, TimeStep.BaseSimTimeMs)) : FMoverTime();
13 Объявляет — bool bIsFixedDt = Backend ? Backend->IsFixedDt() : false;
14 Возвращает FMoverSchedulingInfo( /* ServerIssuanceTime = */ FMoverTime(TimeStep.ServerFrame, TimeStep.BaseSimTimeMs), /* ServerExecutionTime = */ FMoverTime(ScheduledTime.FrameCount, ScheduledTime.TimeMs), /* bIsFixedDt = */ bIsFixedDt)
```

