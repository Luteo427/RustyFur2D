# Записи 1344001–1345000

[По модулям](README.md) · [Предыдущий том](symbols-1344.md) · [Следующий том](symbols-1346.md)

<a id="sym-1344001"></a>

## FBodyInstance::AddTorqueInRadians::__anon1bb4a9432d02

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 3834 · function

```
FBodyInstance::AddTorqueInRadians::__anon1bb4a9432d02()
```

Лямбда AST · строки 3834–3839

```
3833 Захват лямбды — [&, Torque, bAllowSubstepping, bAccelChange, bIsInternal]
3835 Если (FPhysicsInterface::IsInScene(GetPhysicsActor()) && IsBodyDynamic(GetPhysicsActor(), bIsInternal))
3837   Вызывает FPhysicsInterface::AddTorque_AssumesLocked(GetPhysicsActor(), Torque, bAllowSubstepping, bAccelChange, bIsInternal)
```

<a id="sym-1344002"></a>

## FBodyInstance::ClearTorques

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 3842 · function

```
void FBodyInstance::ClearTorques(bool bAllowSubstepping)
```

AST · строки 3842–3854

```
3844 Вызывает FPhysicsCommand::ExecuteWrite(GetPhysicsActor(), [&](const FPhysicsActorHandle& Actor) { if(!IsRigidBodyKinematic_AssumesLocked(Actor)) { if(FPhysScene* PhysScene = GetPhysicsScene()) { PhysScene->ClearTorques_AssumesLocked(this, bAllowSubstepping); } } })
```

<a id="sym-1344003"></a>

## FBodyInstance::ClearTorques::__anon1bb4a9432e02

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 3845 · function

```
FBodyInstance::ClearTorques::__anon1bb4a9432e02(const FPhysicsActorHandle& Actor)
```

Лямбда AST · строки 3845–3853

```
3844 Захват лямбды — [&]
3846 Если (!IsRigidBodyKinematic_AssumesLocked(Actor))
3848   Если (FPhysScene* PhysScene = GetPhysicsScene())
3850     Вызывает PhysScene->ClearTorques_AssumesLocked(this, bAllowSubstepping)
```

<a id="sym-1344004"></a>

## FBodyInstance::AddAngularImpulseInRadians

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 3856 · function

```
void FBodyInstance::AddAngularImpulseInRadians(const FVector & AngularImpulse,bool bVelChange,const FAsyncPhysicsTimestamp TimeStamp,APlayerController * PlayerController)
```

AST · строки 3856–3873

```
3858 Объявляет — const bool bIsInternal = TimeStamp.IsValid();
3859 Вызывает ApplyAsyncPhysicsCommand(TimeStamp, bIsInternal, PlayerController, [&, AngularImpulse, bVelChange, bIsInternal]() { if (FPhysicsInterface::IsInScene(GetPhysicsActor()) && IsBodyDynamic(GetPhysicsActor(), bIsInternal)) { if (bVelChange) { FPhysicsInterface::AddAngularVelocityInRadians_AssumesLocked(GetPhysicsActor(), AngularImpulse, bIsInternal); } else { FPhysicsInterface::AddAngularImpulseInRadians_AssumesLocked(GetPhysicsActor(), AngularImpulse, bIsInternal); } } })
```

<a id="sym-1344005"></a>

## FBodyInstance::AddAngularImpulseInRadians::__anon1bb4a9432f02

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 3860 · function

```
FBodyInstance::AddAngularImpulseInRadians::__anon1bb4a9432f02()
```

Лямбда AST · строки 3860–3872

```
3859 Захват лямбды — [&, AngularImpulse, bVelChange, bIsInternal]
3861 Если (FPhysicsInterface::IsInScene(GetPhysicsActor()) && IsBodyDynamic(GetPhysicsActor(), bIsInternal))
3863   Если (bVelChange)
3865     Вызывает FPhysicsInterface::AddAngularVelocityInRadians_AssumesLocked(GetPhysicsActor(), AngularImpulse, bIsInternal)
3867   Иначе
3869     Вызывает FPhysicsInterface::AddAngularImpulseInRadians_AssumesLocked(GetPhysicsActor(), AngularImpulse, bIsInternal)
```

<a id="sym-1344006"></a>

## FBodyInstance::AddImpulse

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 3875 · function

```
void FBodyInstance::AddImpulse(const FVector & Impulse,bool bVelChange,const FAsyncPhysicsTimestamp TimeStamp,APlayerController * PlayerController)
```

AST · строки 3875–3892

```
3877 Объявляет — const bool bIsInternal = TimeStamp.IsValid();
3878 Вызывает ApplyAsyncPhysicsCommand(TimeStamp, bIsInternal, PlayerController, [&, Impulse, bVelChange, bIsInternal]() { if (FPhysicsInterface::IsInScene(GetPhysicsActor()) && IsBodyDynamic(GetPhysicsActor(), bIsInternal)) { if (bVelChange) { FPhysicsInterface::AddVelocity_AssumesLocked(GetPhysicsActor(), Impulse, bIsInternal); } else { FPhysicsInterface::AddImpulse_AssumesLocked(GetPhysicsActor(), Impulse, bIsInternal); } } })
```

<a id="sym-1344007"></a>

## FBodyInstance::AddImpulse::__anon1bb4a9433002

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 3879 · function

```
FBodyInstance::AddImpulse::__anon1bb4a9433002()
```

Лямбда AST · строки 3879–3891

```
3878 Захват лямбды — [&, Impulse, bVelChange, bIsInternal]
3880 Если (FPhysicsInterface::IsInScene(GetPhysicsActor()) && IsBodyDynamic(GetPhysicsActor(), bIsInternal))
3882   Если (bVelChange)
3884     Вызывает FPhysicsInterface::AddVelocity_AssumesLocked(GetPhysicsActor(), Impulse, bIsInternal)
3886   Иначе
3888     Вызывает FPhysicsInterface::AddImpulse_AssumesLocked(GetPhysicsActor(), Impulse, bIsInternal)
```

<a id="sym-1344008"></a>

## FBodyInstance::AddImpulseAtPosition

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 3894 · function

```
void FBodyInstance::AddImpulseAtPosition(const FVector & Impulse,const FVector & Position,const FAsyncPhysicsTimestamp TimeStamp,APlayerController * PlayerController)
```

AST · строки 3894–3904

```
3896 Объявляет — const bool bIsInternal = TimeStamp.IsValid();
3897 Вызывает ApplyAsyncPhysicsCommand(TimeStamp, bIsInternal, PlayerController, [&, Impulse, Position, bIsInternal]() { if (FPhysicsInterface::IsInScene(GetPhysicsActor()) && IsBodyDynamic(GetPhysicsActor(), bIsInternal)) { FPhysicsInterface::AddImpulseAtLocation_AssumesLocked(GetPhysicsActor(), Impulse, Position, bIsInternal); } })
```

<a id="sym-1344009"></a>

## FBodyInstance::AddImpulseAtPosition::__anon1bb4a9433102

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 3898 · function

```
FBodyInstance::AddImpulseAtPosition::__anon1bb4a9433102()
```

Лямбда AST · строки 3898–3903

```
3897 Захват лямбды — [&, Impulse, Position, bIsInternal]
3899 Если (FPhysicsInterface::IsInScene(GetPhysicsActor()) && IsBodyDynamic(GetPhysicsActor(), bIsInternal))
3901   Вызывает FPhysicsInterface::AddImpulseAtLocation_AssumesLocked(GetPhysicsActor(), Impulse, Position, bIsInternal)
```

<a id="sym-1344010"></a>

## FBodyInstance::AddVelocityChangeImpulseAtLocation

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 3906 · function

```
void FBodyInstance::AddVelocityChangeImpulseAtLocation(const FVector & Impulse,const FVector & Position,const FAsyncPhysicsTimestamp TimeStamp,APlayerController * PlayerController)
```

AST · строки 3906–3916

```
3908 Объявляет — const bool bIsInternal = TimeStamp.IsValid();
3909 Вызывает ApplyAsyncPhysicsCommand(TimeStamp, bIsInternal, PlayerController, [&, Impulse, Position, bIsInternal]() { if (FPhysicsInterface::IsInScene(GetPhysicsActor()) && IsBodyDynamic(GetPhysicsActor(), bIsInternal)) { FPhysicsInterface::AddVelocityChangeImpulseAtLocation_AssumesLocked(GetPhysicsActor(), Impulse, Position, bIsInternal); } })
```

<a id="sym-1344011"></a>

## FBodyInstance::AddVelocityChangeImpulseAtLocation::__anon1bb4a9433202

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 3910 · function

```
FBodyInstance::AddVelocityChangeImpulseAtLocation::__anon1bb4a9433202()
```

Лямбда AST · строки 3910–3915

```
3909 Захват лямбды — [&, Impulse, Position, bIsInternal]
3911 Если (FPhysicsInterface::IsInScene(GetPhysicsActor()) && IsBodyDynamic(GetPhysicsActor(), bIsInternal))
3913   Вызывает FPhysicsInterface::AddVelocityChangeImpulseAtLocation_AssumesLocked(GetPhysicsActor(), Impulse, Position, bIsInternal)
```

<a id="sym-1344012"></a>

## FBodyInstance::SetInstanceNotifyRBCollision

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 3918 · function

```
void FBodyInstance::SetInstanceNotifyRBCollision(bool bNewNotifyCollision)
```

AST · строки 3918–3949

```
3921 Если (bNewNotifyCollision == bNotifyRigidBodyCollision)
3924   Завершает вызов без значения
3928 Если (UPrimitiveComponent* PrimComp = OwnerComponent.Get())
3930   Если (UWorld* World = PrimComp->GetWorld())
3932     Если (FPhysScene_Chaos* PhysScene = World->GetPhysicsScene())
3934       Если (bNewNotifyCollision)
3937         Вызывает PhysScene->RegisterForCollisionEvents(PrimComp)
3939       Иначе
3941         Вызывает PhysScene->UnRegisterForCollisionEvents(PrimComp)
3947 Записывает в bNotifyRigidBodyCollision значение bNewNotifyCollision
3948 Вызывает UpdatePhysicsFilterData()
```

<a id="sym-1344013"></a>

## FBodyInstance::SetEnableGravity

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 3951 · function

```
void FBodyInstance::SetEnableGravity(bool bInGravityEnabled)
```

AST · строки 3951–3972

```
3953 Если (bEnableGravity != bInGravityEnabled)
3955   Записывает в bEnableGravity значение bInGravityEnabled
3958   Вызывает FPhysicsCommand::ExecuteWrite(GetPhysicsActor(), [&](const FPhysicsActorHandle& Actor) { if(FPhysicsInterface::IsRigidBody(Actor)) { FPhysicsInterface::SetGravityEnabled_AssumesLocked(Actor, bEnableGravity); } })
3967   Если (bEnableGravity)
3969     Вызывает WakeInstance()
```

<a id="sym-1344014"></a>

## FBodyInstance::SetEnableGravity::__anon1bb4a9433302

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 3959 · function

```
FBodyInstance::SetEnableGravity::__anon1bb4a9433302(const FPhysicsActorHandle& Actor)
```

Лямбда AST · строки 3959–3964

```
3958 Захват лямбды — [&]
3960 Если (FPhysicsInterface::IsRigidBody(Actor))
3962   Вызывает FPhysicsInterface::SetGravityEnabled_AssumesLocked(Actor, bEnableGravity)
```

<a id="sym-1344015"></a>

## FBodyInstance::SetGravityGroupIndex

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 3974 · function

```
void FBodyInstance::SetGravityGroupIndex(int32 NewGravityGroupIndex)
```

AST · строки 3974–3990

```
3976 Если (NewGravityGroupIndex >= 0)
3978   Записывает в GravityGroupIndex значение NewGravityGroupIndex
3981   Вызывает FPhysicsCommand::ExecuteWrite(GetPhysicsActor(), [&](const FPhysicsActorHandle& Actor) { if (FPhysicsInterface::IsRigidBody(Actor)) { FPhysicsInterface::SetGravityGroupIndex_AssumesLocked(Actor, GravityGroupIndex); } })
```

<a id="sym-1344016"></a>

## FBodyInstance::SetGravityGroupIndex::__anon1bb4a9433402

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 3982 · function

```
FBodyInstance::SetGravityGroupIndex::__anon1bb4a9433402(const FPhysicsActorHandle& Actor)
```

Лямбда AST · строки 3982–3987

```
3981 Захват лямбды — [&]
3983 Если (FPhysicsInterface::IsRigidBody(Actor))
3985   Вызывает FPhysicsInterface::SetGravityGroupIndex_AssumesLocked(Actor, GravityGroupIndex)
```

<a id="sym-1344017"></a>

## FBodyInstance::SetUpdateKinematicFromSimulation

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 3992 · function

```
void FBodyInstance::SetUpdateKinematicFromSimulation(bool bInUpdateKinematicFromSimulation)
```

AST · строки 3992–4008

```
3994 Если (bUpdateKinematicFromSimulation != bInUpdateKinematicFromSimulation)
3996   Записывает в bUpdateKinematicFromSimulation значение bInUpdateKinematicFromSimulation
3999   Вызывает FPhysicsCommand::ExecuteWrite(GetPhysicsActor(), [&](const FPhysicsActorHandle& Actor) { if (FPhysicsInterface::IsRigidBody(Actor)) { FPhysicsInterface::SetUpdateKinematicFromSimulation_AssumesLocked(Actor, bUpdateKinematicFromSimulation); } })
```

<a id="sym-1344018"></a>

## FBodyInstance::SetUpdateKinematicFromSimulation::__anon1bb4a9433502

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4000 · function

```
FBodyInstance::SetUpdateKinematicFromSimulation::__anon1bb4a9433502(const FPhysicsActorHandle& Actor)
```

Лямбда AST · строки 4000–4005

```
3999 Захват лямбды — [&]
4001 Если (FPhysicsInterface::IsRigidBody(Actor))
4003   Вызывает FPhysicsInterface::SetUpdateKinematicFromSimulation_AssumesLocked(Actor, bUpdateKinematicFromSimulation)
```

<a id="sym-1344019"></a>

## FBodyInstance::SetGyroscopicTorqueEnabled

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4010 · function

```
void FBodyInstance::SetGyroscopicTorqueEnabled(bool bInGyroscopicTorqueEnabled)
```

AST · строки 4010–4026

```
4012 Если (bGyroscopicTorqueEnabled != bInGyroscopicTorqueEnabled)
4014   Записывает в bGyroscopicTorqueEnabled значение bInGyroscopicTorqueEnabled
4017   Вызывает FPhysicsCommand::ExecuteWrite(GetPhysicsActor(), [&](const FPhysicsActorHandle& Actor) { if (FPhysicsInterface::IsRigidBody(Actor)) { FPhysicsInterface::SetGyroscopicTorqueEnabled_AssumesLocked(Actor, bGyroscopicTorqueEnabled); } })
```

<a id="sym-1344020"></a>

## FBodyInstance::SetGyroscopicTorqueEnabled::__anon1bb4a9433602

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4018 · function

```
FBodyInstance::SetGyroscopicTorqueEnabled::__anon1bb4a9433602(const FPhysicsActorHandle& Actor)
```

Лямбда AST · строки 4018–4023

```
4017 Захват лямбды — [&]
4019 Если (FPhysicsInterface::IsRigidBody(Actor))
4021   Вызывает FPhysicsInterface::SetGyroscopicTorqueEnabled_AssumesLocked(Actor, bGyroscopicTorqueEnabled)
```

<a id="sym-1344021"></a>

## FBodyInstance::SetContactModification

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4029 · function

```
void FBodyInstance::SetContactModification(bool bNewContactModification)
```

AST · строки 4029–4036

```
4031 Если (bNewContactModification != bContactModification)
4033   Записывает в bContactModification значение bNewContactModification
4034   Вызывает UpdatePhysicsFilterData()
```

<a id="sym-1344022"></a>

## FBodyInstance::SetSmoothEdgeCollisionsEnabled

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4038 · function

```
void FBodyInstance::SetSmoothEdgeCollisionsEnabled(bool bNewSmoothEdgeCollisions)
```

AST · строки 4038–4053

```
4040 Если (bNewSmoothEdgeCollisions != bSmoothEdgeCollisions)
4042   Записывает в bSmoothEdgeCollisions значение bNewSmoothEdgeCollisions
4044   Вызывает FPhysicsCommand::ExecuteWrite(GetPhysicsActor(), [bNewSmoothEdgeCollisions](const FPhysicsActorHandle& Actor) { if (FPhysicsInterface::IsRigidBody(Actor)) { FPhysicsInterface::SetSmoothEdgeCollisionsEnabled_AssumesLocked(Actor, bNewSmoothEdgeCollisions); } })
```

<a id="sym-1344023"></a>

## FBodyInstance::SetSmoothEdgeCollisionsEnabled::__anon1bb4a9433702

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4046 · function

```
FBodyInstance::SetSmoothEdgeCollisionsEnabled::__anon1bb4a9433702(const FPhysicsActorHandle& Actor)
```

Лямбда AST · строки 4046–4051

```
4045 Захват лямбды — [bNewSmoothEdgeCollisions]
4047 Если (FPhysicsInterface::IsRigidBody(Actor))
4049   Вызывает FPhysicsInterface::SetSmoothEdgeCollisionsEnabled_AssumesLocked(Actor, bNewSmoothEdgeCollisions)
```

<a id="sym-1344024"></a>

## FBodyInstance::SetUseCCD

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4055 · function

```
void FBodyInstance::SetUseCCD(bool bInUseCCD)
```

AST · строки 4055–4071

```
4057 Если (bUseCCD != bInUseCCD)
4059   Записывает в bUseCCD значение bInUseCCD
4061   Вызывает FPhysicsCommand::ExecuteWrite(GetPhysicsActor(), [&](const FPhysicsActorHandle& Actor) { if (FPhysicsInterface::IsValid(Actor) && FPhysicsInterface::IsRigidBody(Actor)) { FPhysicsInterface::SetCcdEnabled_AssumesLocked(Actor, bUseCCD); } })
4069   Вызывает UpdatePhysicsFilterData()
```

<a id="sym-1344025"></a>

## FBodyInstance::SetUseCCD::__anon1bb4a9433802

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4062 · function

```
FBodyInstance::SetUseCCD::__anon1bb4a9433802(const FPhysicsActorHandle& Actor)
```

Лямбда AST · строки 4062–4067

```
4061 Захват лямбды — [&]
4063 Если (FPhysicsInterface::IsValid(Actor) && FPhysicsInterface::IsRigidBody(Actor))
4065   Вызывает FPhysicsInterface::SetCcdEnabled_AssumesLocked(Actor, bUseCCD)
```

<a id="sym-1344026"></a>

## FBodyInstance::SetUseMACD

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4073 · function

```
void FBodyInstance::SetUseMACD(bool bInUseMACD)
```

AST · строки 4073–4087

```
4075 Если (bUseMACD != bInUseMACD)
4077   Записывает в bUseMACD значение bInUseMACD
4079   Вызывает FPhysicsCommand::ExecuteWrite(GetPhysicsActor(), [this, bInUseMACD](const FPhysicsActorHandle& Actor) { if (FPhysicsInterface::IsValid(Actor) && FPhysicsInterface::IsRigidBody(Actor)) { FPhysicsInterface::SetMACDEnabled_AssumesLocked(Actor, bInUseMACD); } })
```

<a id="sym-1344027"></a>

## FBodyInstance::SetUseMACD::__anon1bb4a9433902

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4080 · function

```
FBodyInstance::SetUseMACD::__anon1bb4a9433902(const FPhysicsActorHandle& Actor)
```

Лямбда AST · строки 4080–4085

```
4079 Захват лямбды — [this, bInUseMACD]
4081 Если (FPhysicsInterface::IsValid(Actor) && FPhysicsInterface::IsRigidBody(Actor))
4083   Вызывает FPhysicsInterface::SetMACDEnabled_AssumesLocked(Actor, bInUseMACD)
```

<a id="sym-1344028"></a>

## FBodyInstance::SetAllowPartialIslandSleep

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4089 · function

```
void FBodyInstance::SetAllowPartialIslandSleep(bool bInAllowPartialIslandSleep)
```

AST · строки 4089–4103

```
4091 Если (bAllowPartialIslandSleep != bInAllowPartialIslandSleep)
4093   Записывает в bAllowPartialIslandSleep значение bInAllowPartialIslandSleep
4095   Вызывает FPhysicsCommand::ExecuteWrite(GetPhysicsActor(), [this, bInAllowPartialIslandSleep](const FPhysicsActorHandle& Actor) { if (FPhysicsInterface::IsValid(Actor) && FPhysicsInterface::IsRigidBody(Actor)) { FPhysicsInterface::SetPartialIslandSleepAllowed_AssumesLocked(Actor, bInAllowPartialIslandSleep); } })
```

<a id="sym-1344029"></a>

## FBodyInstance::SetAllowPartialIslandSleep::__anon1bb4a9433a02

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4096 · function

```
FBodyInstance::SetAllowPartialIslandSleep::__anon1bb4a9433a02(const FPhysicsActorHandle& Actor)
```

Лямбда AST · строки 4096–4101

```
4095 Захват лямбды — [this, bInAllowPartialIslandSleep]
4097 Если (FPhysicsInterface::IsValid(Actor) && FPhysicsInterface::IsRigidBody(Actor))
4099   Вызывает FPhysicsInterface::SetPartialIslandSleepAllowed_AssumesLocked(Actor, bInAllowPartialIslandSleep)
```

<a id="sym-1344030"></a>

## FBodyInstance::SetOverrideIterationCounts

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4105 · function

```
void FBodyInstance::SetOverrideIterationCounts(bool bOverride)
```

AST · строки 4105–4125

```
4107 Если (bOverride != bOverrideIterationCounts)
4109   Записывает в bOverrideIterationCounts значение bOverride
4111   Объявляет — int32 PosCount = GetPositionSolverIterationCount();
4112   Объявляет — int32 VelCount = GetVelocitySolverIterationCount();
4113   Объявляет — int32 ProjCount = GetProjectionSolverIterationCount();
4115   Вызывает FPhysicsCommand::ExecuteWrite(GetPhysicsActor(), [this, PosCount, VelCount, ProjCount](const FPhysicsActorHandle& Actor) { if (FPhysicsInterface::IsValid(Actor) && FPhysicsInterface::IsRigidBody(Actor)) { FPhysicsInterface::SetPositionSolverIterationCount_AssumesLocked(Actor, PosCount); FPhysicsInterface::SetVelocitySolverIterationCount_AssumesLocked(Actor, VelCount); FPhysicsInterface::SetProjectionSolverIterationCount_AssumesLocked(Actor, ProjCount); } })
```

<a id="sym-1344031"></a>

## FBodyInstance::SetOverrideIterationCounts::__anon1bb4a9433b02

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4116 · function

```
FBodyInstance::SetOverrideIterationCounts::__anon1bb4a9433b02(const FPhysicsActorHandle& Actor)
```

Лямбда AST · строки 4116–4123

```
4115 Захват лямбды — [this, PosCount, VelCount, ProjCount]
4117 Если (FPhysicsInterface::IsValid(Actor) && FPhysicsInterface::IsRigidBody(Actor))
4119   Вызывает FPhysicsInterface::SetPositionSolverIterationCount_AssumesLocked(Actor, PosCount)
4120   Вызывает FPhysicsInterface::SetVelocitySolverIterationCount_AssumesLocked(Actor, VelCount)
4121   Вызывает FPhysicsInterface::SetProjectionSolverIterationCount_AssumesLocked(Actor, ProjCount)
```

<a id="sym-1344032"></a>

## FBodyInstance::SetPositionSolverIterationCount

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4127 · function

```
void FBodyInstance::SetPositionSolverIterationCount(uint8 PositionSolverIterationCountIn)
```

AST · строки 4127–4143

```
4129 Если (PositionSolverIterationCount != PositionSolverIterationCountIn)
4131   Записывает в PositionSolverIterationCount значение PositionSolverIterationCountIn
4133   Объявляет — int32 PosCount = GetPositionSolverIterationCount();
4135   Вызывает FPhysicsCommand::ExecuteWrite(GetPhysicsActor(), [this, PosCount](const FPhysicsActorHandle& Actor) { if (FPhysicsInterface::IsValid(Actor) && FPhysicsInterface::IsRigidBody(Actor)) { FPhysicsInterface::SetPositionSolverIterationCount_AssumesLocked(Actor, PosCount); } })
```

<a id="sym-1344033"></a>

## FBodyInstance::SetPositionSolverIterationCount::__anon1bb4a9433c02

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4136 · function

```
FBodyInstance::SetPositionSolverIterationCount::__anon1bb4a9433c02(const FPhysicsActorHandle& Actor)
```

Лямбда AST · строки 4136–4141

```
4135 Захват лямбды — [this, PosCount]
4137 Если (FPhysicsInterface::IsValid(Actor) && FPhysicsInterface::IsRigidBody(Actor))
4139   Вызывает FPhysicsInterface::SetPositionSolverIterationCount_AssumesLocked(Actor, PosCount)
```

<a id="sym-1344034"></a>

## FBodyInstance::SetVelocitySolverIterationCount

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4145 · function

```
void FBodyInstance::SetVelocitySolverIterationCount(uint8 VelocitySolverIterationCountIn)
```

AST · строки 4145–4161

```
4147 Если (VelocitySolverIterationCount != VelocitySolverIterationCountIn)
4149   Записывает в VelocitySolverIterationCount значение VelocitySolverIterationCountIn
4151   Объявляет — int32 VelCount = GetVelocitySolverIterationCount();
4153   Вызывает FPhysicsCommand::ExecuteWrite(GetPhysicsActor(), [this, VelCount](const FPhysicsActorHandle& Actor) { if (FPhysicsInterface::IsValid(Actor) && FPhysicsInterface::IsRigidBody(Actor)) { FPhysicsInterface::SetVelocitySolverIterationCount_AssumesLocked(Actor, VelCount); } })
```

<a id="sym-1344035"></a>

## FBodyInstance::SetVelocitySolverIterationCount::__anon1bb4a9433d02

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4154 · function

```
FBodyInstance::SetVelocitySolverIterationCount::__anon1bb4a9433d02(const FPhysicsActorHandle& Actor)
```

Лямбда AST · строки 4154–4159

```
4153 Захват лямбды — [this, VelCount]
4155 Если (FPhysicsInterface::IsValid(Actor) && FPhysicsInterface::IsRigidBody(Actor))
4157   Вызывает FPhysicsInterface::SetVelocitySolverIterationCount_AssumesLocked(Actor, VelCount)
```

<a id="sym-1344036"></a>

## FBodyInstance::SetProjectionSolverIterationCount

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4163 · function

```
void FBodyInstance::SetProjectionSolverIterationCount(uint8 ProjectionSolverIterationCountIn)
```

AST · строки 4163–4179

```
4165 Если (ProjectionSolverIterationCount != ProjectionSolverIterationCountIn)
4167   Записывает в ProjectionSolverIterationCount значение ProjectionSolverIterationCountIn
4169   Объявляет — int32 ProjCount = GetProjectionSolverIterationCount();
4171   Вызывает FPhysicsCommand::ExecuteWrite(GetPhysicsActor(), [this, ProjCount](const FPhysicsActorHandle& Actor) { if (FPhysicsInterface::IsValid(Actor) && FPhysicsInterface::IsRigidBody(Actor)) { FPhysicsInterface::SetProjectionSolverIterationCount_AssumesLocked(Actor, ProjCount); } })
```

<a id="sym-1344037"></a>

## FBodyInstance::SetProjectionSolverIterationCount::__anon1bb4a9433e02

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4172 · function

```
FBodyInstance::SetProjectionSolverIterationCount::__anon1bb4a9433e02(const FPhysicsActorHandle& Actor)
```

Лямбда AST · строки 4172–4177

```
4171 Захват лямбды — [this, ProjCount]
4173 Если (FPhysicsInterface::IsValid(Actor) && FPhysicsInterface::IsRigidBody(Actor))
4175   Вызывает FPhysicsInterface::SetProjectionSolverIterationCount_AssumesLocked(Actor, ProjCount)
```

<a id="sym-1344038"></a>

## FBodyInstance::SetPhysicsDisabled

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4181 · function

```
void FBodyInstance::SetPhysicsDisabled(bool bSetDisabled)
```

AST · строки 4181–4190

```
4183 Вызывает FPhysicsCommand::ExecuteWrite(GetPhysicsActor(), [&](const FPhysicsActorHandle& Actor) { if (FPhysicsInterface::IsValid(Actor) && FPhysicsInterface::IsRigidBody(Actor)) { FPhysicsInterface::SetDisabled(Actor, bSetDisabled); } })
```

<a id="sym-1344039"></a>

## FBodyInstance::SetPhysicsDisabled::__anon1bb4a9433f02

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4184 · function

```
FBodyInstance::SetPhysicsDisabled::__anon1bb4a9433f02(const FPhysicsActorHandle& Actor)
```

Лямбда AST · строки 4184–4189

```
4183 Захват лямбды — [&]
4185 Если (FPhysicsInterface::IsValid(Actor) && FPhysicsInterface::IsRigidBody(Actor))
4187   Вызывает FPhysicsInterface::SetDisabled(Actor, bSetDisabled)
```

<a id="sym-1344040"></a>

## FBodyInstance::IsPhysicsDisabled

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4192 · function

```
bool FBodyInstance::IsPhysicsDisabled() const
```

AST · строки 4192–4200

```
4194 Объявляет — bool bIsDisabled = false;
4195 Вызывает FPhysicsCommand::ExecuteRead(GetPhysicsActor(), [&](const FPhysicsActorHandle& Actor) { bIsDisabled = FPhysicsInterface::IsDisabled(Actor); })
4199 Возвращает bIsDisabled
```

<a id="sym-1344041"></a>

## FBodyInstance::IsPhysicsDisabled::__anon1bb4a9434002

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4196 · function

```
FBodyInstance::IsPhysicsDisabled::__anon1bb4a9434002(const FPhysicsActorHandle& Actor)
```

Лямбда AST · строки 4196–4198

```
4195 Захват лямбды — [&]
4197 Записывает в bIsDisabled значение FPhysicsInterface::IsDisabled(Actor)
```

<a id="sym-1344042"></a>

## FBodyInstance::GetPhysicsReplicationMode

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4202 · function

```
EPhysicsReplicationMode FBodyInstance::GetPhysicsReplicationMode() const
```

AST · строки 4202–4212

```
4204 Объявляет — UPrimitiveComponent* OwnerComponentInst = OwnerComponent.Get();
4205 Объявляет — AActor* OwningActor = OwnerComponentInst ? OwnerComponentInst->GetOwner() : nullptr;
4206 Если (OwningActor)
4208   Возвращает OwningActor->GetPhysicsReplicationMode()
4211 Возвращает EPhysicsReplicationMode::Default
```

<a id="sym-1344043"></a>

## FBodyInstance::AddRadialImpulseToBody

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4214 · function

```
void FBodyInstance::AddRadialImpulseToBody(const FVector & Origin,float Radius,float Strength,uint8 Falloff,bool bVelChange)
```

AST · строки 4214–4223

```
4216 Вызывает FPhysicsCommand::ExecuteWrite(GetPhysicsActor(), [&](const FPhysicsActorHandle& Actor) { if(FPhysicsInterface::IsRigidBody(Actor) && FPhysicsInterface::IsInScene(Actor) && !IsRigidBodyKinematic_AssumesLocked(Actor)) { FPhysicsInterface::AddRadialImpulse_AssumesLocked(Actor, Origin, Radius, Strength, (ERadialImpulseFalloff)Falloff, bVelChange); } })
```

<a id="sym-1344044"></a>

## FBodyInstance::AddRadialImpulseToBody::__anon1bb4a9434102

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4217 · function

```
FBodyInstance::AddRadialImpulseToBody::__anon1bb4a9434102(const FPhysicsActorHandle& Actor)
```

Лямбда AST · строки 4217–4222

```
4216 Захват лямбды — [&]
4218 Если (FPhysicsInterface::IsRigidBody(Actor) && FPhysicsInterface::IsInScene(Actor) && !IsRigidBodyKinematic_AssumesLocked(Actor))
4220   Вызывает FPhysicsInterface::AddRadialImpulse_AssumesLocked(Actor, Origin, Radius, Strength, (ERadialImpulseFalloff)Falloff, bVelChange)
```

<a id="sym-1344045"></a>

## FBodyInstance::AddRadialForceToBody

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4225 · function

```
void FBodyInstance::AddRadialForceToBody(const FVector & Origin,float Radius,float Strength,uint8 Falloff,bool bAccelChange,bool bAllowSubstepping)
```

AST · строки 4225–4237

```
4227 Вызывает FPhysicsCommand::ExecuteWrite(GetPhysicsActor(), [&](const FPhysicsActorHandle& Actor) { if(FPhysicsInterface::IsRigidBody(Actor) && FPhysicsInterface::IsInScene(Actor) && !IsRigidBodyKinematic_AssumesLocked(Actor)) { if(FPhysScene* PhysScene = GetPhysicsScene()) { PhysScene->AddRadialForceToBody_AssumesLocked(this, Origin, Radius, Strength, Falloff, bAccelChange, bAllowSubstepping); } } })
```

<a id="sym-1344046"></a>

## FBodyInstance::AddRadialForceToBody::__anon1bb4a9434202

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4228 · function

```
FBodyInstance::AddRadialForceToBody::__anon1bb4a9434202(const FPhysicsActorHandle& Actor)
```

Лямбда AST · строки 4228–4236

```
4227 Захват лямбды — [&]
4229 Если (FPhysicsInterface::IsRigidBody(Actor) && FPhysicsInterface::IsInScene(Actor) && !IsRigidBodyKinematic_AssumesLocked(Actor))
4231   Если (FPhysScene* PhysScene = GetPhysicsScene())
4233     Вызывает PhysScene->AddRadialForceToBody_AssumesLocked(this, Origin, Radius, Strength, Falloff, bAccelChange, bAllowSubstepping)
```

<a id="sym-1344047"></a>

## FBodyInstance::GetBodyDebugName

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4239 · function

```
FString FBodyInstance::GetBodyDebugName() const
```

AST · строки 4239–4260

```
4241 Объявляет — FString DebugName;
4243 Объявляет — UPrimitiveComponent* OwnerComponentInst = OwnerComponent.Get();
4244 Если (OwnerComponentInst != NULL)
4246   Записывает в DebugName значение OwnerComponentInst->GetPathName()
4247   Если (const UObject* StatObject = OwnerComponentInst->AdditionalStatObject())
4249     Обновляет DebugName операцией += с TEXT(" ")
4250     Вызывает StatObject->AppendName(DebugName)
4254 Если ((BodySetup != NULL) && (BodySetup->BoneName != NAME_None))
4256   Обновляет DebugName операцией += с FString(" Bone: ") + BodySetup->BoneName.ToString()
4259 Возвращает DebugName
```

<a id="sym-1344048"></a>

## FBodyInstance::LineTrace

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4266 · function

```
bool FBodyInstance::LineTrace(struct FHitResult & OutHit,const FVector & Start,const FVector & End,bool bTraceComplex,bool bReturnPhysicalMaterial) const
```

AST · строки 4266–4272

```
4268 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_SceneQueryTotal)
4269 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_FBodyInstance_LineTrace)
4271 Возвращает FPhysicsInterface::LineTrace_Geom(OutHit, this, Start, End, bTraceComplex, bReturnPhysicalMaterial)
```

<a id="sym-1344049"></a>

## FBodyInstance::Sweep

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4274 · function

```
bool FBodyInstance::Sweep(struct FHitResult & OutHit,const FVector & Start,const FVector & End,const FQuat & ShapeWorldRotation,const FCollisionShape & CollisionShape,bool bTraceComplex) const
```

Возвращает результат FPhysicsInterface::Sweep_Geom с аргументами OutHit, this, Start, End, ShapeWorldRotation, CollisionShape, bTraceComplex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4274–4277

```
4276 Возвращает FPhysicsInterface::Sweep_Geom(OutHit, this, Start, End, ShapeWorldRotation, CollisionShape, bTraceComplex)
```

<a id="sym-1344050"></a>

## FBodyInstance::GetSquaredDistanceToBody

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4279 · function

```
bool FBodyInstance::GetSquaredDistanceToBody(const FVector & Point,float & OutDistanceSquared,FVector & OutPointOnBody) const
```

Возвращает результат FPhysicsInterface::GetSquaredDistanceToBody с аргументами this, Point, OutDistanceSquared, &OutPointOnBody. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4279–4282

```
4281 Возвращает FPhysicsInterface::GetSquaredDistanceToBody(this, Point, OutDistanceSquared, &OutPointOnBody)
```

<a id="sym-1344051"></a>

## FBodyInstance::GetDistanceToBody

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4284 · function

```
float FBodyInstance::GetDistanceToBody(const FVector & Point,FVector & OutPointOnBody) const
```

AST · строки 4284–4288

```
4286 Объявляет — float DistanceSqr = -1.f;
4287 Возвращает (GetSquaredDistanceToBody(Point, DistanceSqr, OutPointOnBody) ? FMath::Sqrt(DistanceSqr) : -1.f)
```

<a id="sym-1344052"></a>

## FBodyInstance::OverlapTestForBodiesImpl

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4291 · function

```
bool FBodyInstance::OverlapTestForBodiesImpl(const FVector & Pos,const FQuat & Rot,const TArray<FBodyInstance *,AllocatorType> & Bodies,bool bTraceComplex) const
```

AST · строки 4291–4324

```
4293 Объявляет — bool bHaveOverlap = false;
4295 Вызывает FPhysicsCommand::ExecuteRead(GetPhysicsActor(), [&](const FPhysicsActorHandle& Actor) { // calculate the test global pose of the rigid body FTransform PTestGlobalPose = FTransform(Rot, Pos); // Get all the shapes from the actor FInlineShapeArray TargetShapes; const int32 NumTargetShapes = FillInlineShapeArray_AssumesLocked(TargetShapes, Actor); for(const FPhysicsShapeHandle& Shape : TargetShapes) { if (!Shape.GetGeometry().IsConvex()) { continue; //we skip complex shapes - should this respect ComplexAsSimple? } for (const FBodyInstance* BodyInstance : Bodies) { bHaveOverlap = FPhysicsInterface::Overlap_Geom(BodyInstance, FPhysicsInterface::GetGeometryCollection(Shape), PTestGlobalPose, /*bOutMTD=*/nullptr, bTraceComplex); if (bHaveOverlap) { return; } } } })
4323 Возвращает bHaveOverlap
```

<a id="sym-1344053"></a>

## FBodyInstance::OverlapTestForBodiesImpl::__anon1bb4a9434302

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4296 · function

```
FBodyInstance::OverlapTestForBodiesImpl::__anon1bb4a9434302(const FPhysicsActorHandle& Actor)
```

Лямбда AST · строки 4296–4322

```
4295 Захват лямбды — [&]
4298 Объявляет — FTransform PTestGlobalPose = FTransform(Rot, Pos);
4301 Объявляет — FInlineShapeArray TargetShapes;
4303 Объявляет — const int32 NumTargetShapes = FillInlineShapeArray_AssumesLocked(TargetShapes, Actor);
4305 Перебор — for(const FPhysicsShapeHandle& Shape : TargetShapes)
4307   Если (!Shape.GetGeometry().IsConvex())
4309     Переходит к следующей итерации — continue;
4312   Перебор — for (const FBodyInstance* BodyInstance : Bodies)
4314     Записывает в bHaveOverlap значение FPhysicsInterface::Overlap_Geom(BodyInstance, FPhysicsInterface::GetGeometryCollection(Shape), PTestGlobalPose, /*bOutMTD=*/nullptr, bTraceComplex)
4316     Если (bHaveOverlap)
4318       Завершает вызов без значения
```

<a id="sym-1344054"></a>

## FBodyInstance::OverlapTest

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4331 · function

```
bool FBodyInstance::OverlapTest(const FVector & Position,const FQuat & Rotation,const struct FCollisionShape & CollisionShape,FMTDResult * OutMTD,bool bTraceComplex) const
```

AST · строки 4331–4346

```
4333 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_SceneQueryTotal)
4334 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_FBodyInstance_OverlapTest)
4336 Объявляет — bool bHasOverlap = false;
4338 Вызывает FPhysicsCommand::ExecuteRead(GetPhysicsActor(), [&](const FPhysicsActorHandle& Actor) { FTransform GeomTransform(Rotation, Position); bHasOverlap = FPhysicsInterface::Overlap_Geom(this, CollisionShape, Rotation, GeomTransform, OutMTD, bTraceComplex); })
4345 Возвращает bHasOverlap
```

<a id="sym-1344055"></a>

## FBodyInstance::OverlapTest::__anon1bb4a9434402

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4339 · function

```
FBodyInstance::OverlapTest::__anon1bb4a9434402(const FPhysicsActorHandle& Actor)
```

Лямбда AST · строки 4339–4343

```
4338 Захват лямбды — [&]
4340 Объявляет — FTransform GeomTransform(Rotation, Position);
4342 Записывает в bHasOverlap значение FPhysicsInterface::Overlap_Geom(this, CollisionShape, Rotation, GeomTransform, OutMTD, bTraceComplex)
```

<a id="sym-1344056"></a>

## FBodyInstance::OverlapTest_AssumesLocked

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4348 · function

```
bool FBodyInstance::OverlapTest_AssumesLocked(const FVector & Position,const FQuat & Rotation,const struct FCollisionShape & CollisionShape,FMTDResult * OutMTD,bool bTraceComplex) const
```

AST · строки 4348–4356

```
4350 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_SceneQueryTotal)
4351 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_FBodyInstance_OverlapTest)
4353 Объявляет — FTransform GeomTransform(Rotation, Position);
4354 Объявляет — bool bHasOverlap = FPhysicsInterface::Overlap_Geom(this, CollisionShape, Rotation, GeomTransform, OutMTD, bTraceComplex);
4355 Возвращает bHasOverlap
```

<a id="sym-1344057"></a>

## RootSpaceToWeldedSpace

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4358 · function

```
FTransform RootSpaceToWeldedSpace(const FBodyInstance * BI,const FTransform & RootTM)
```

AST · строки 4358–4379

```
4360 Если (BI->WeldParent)
4362   Объявляет — UPrimitiveComponent* Parent = BI->WeldParent->OwnerComponent.Get();
4363   Объявляет — UPrimitiveComponent* Child = BI->OwnerComponent.Get();
4364   Если (Parent && Child)
4366     Объявляет — FTransform ParentT = Parent->GetComponentTransform();
4367     Объявляет — FTransform ChildT = Child->GetComponentTransform();
4368     Объявляет — FTransform RelativeT = ParentT.GetRelativeTransform(ChildT);
4369     Объявляет — FTransform ScaledRoot = RootTM;
4370     Вызывает ScaledRoot.SetScale3D(BI->Scale3D)
4371     Объявляет — FTransform FinalTM = RelativeT * ScaledRoot;
4372     Вызывает FinalTM.SetScale3D(FVector::OneVector)
4374     Возвращает FinalTM
4378 Возвращает RootTM
```

<a id="sym-1344058"></a>

## FBodyInstance::OverlapMulti

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4381 · function

```
bool FBodyInstance::OverlapMulti(TArray<struct FOverlapResult> & InOutOverlaps,const class UWorld * World,const FTransform * pWorldToComponent,const FVector & Pos,const FQuat & Quat,ECollisionChannel TestChannel,const struct FComponentQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectQueryParams) const
```

AST · строки 4381–4468

```
4383 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_SceneQueryTotal)
4384 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collision_FBodyInstance_OverlapMulti)
4386 Если ( !IsValidBodyInstance() && (!WeldParent || !WeldParent->IsValidBodyInstance()))
4388   Вызывает UE_LOGF(LogCollision, Log, "FBodyInstance::OverlapMulti : (%ls) No physics data", *GetBodyDebugName())
4389   Возвращает false
4392 Объявляет — bool bHaveBlockingHit = false;
4395 Объявляет — const FTransform ComponentSpaceToTestSpace(Quat, Pos);
4397 Объявляет — FTransform BodyInstanceSpaceToTestSpace(NoInit);
4398 Если (pWorldToComponent)
4400   Объявляет — const FTransform RootTM = WeldParent ? WeldParent->GetUnrealWorldTransform() : GetUnrealWorldTransform();
4401   Объявляет — const FTransform LocalOffset = (*pWorldToComponent) * RootTM;
4402   Записывает в BodyInstanceSpaceToTestSpace значение ComponentSpaceToTestSpace * LocalOffset
4404 Иначе
4406   Записывает в BodyInstanceSpaceToTestSpace значение ComponentSpaceToTestSpace
4411 Если (WeldParent)
4413   Записывает в BodyInstanceSpaceToTestSpace значение RootSpaceToWeldedSpace(this, BodyInstanceSpaceToTestSpace)
4416 Объявляет — const FBodyInstance* TargetInstance = WeldParent ? WeldParent : this;
4418 Вызывает FPhysicsCommand::ExecuteRead(TargetInstance->GetPhysicsActor(), [&](const FPhysicsActorHandle& Actor) { if(FPhysicsInterface::IsValid(Actor)) { // Get all the shapes from the actor FInlineShapeArray PShapes; const int32 NumShapes = FillInlineShapeArray_AssumesLocked(PShapes, Actor); // Iterate over each shape TArray<struct FOverlapResult> TempOverlaps; for (int32 ShapeIdx = 0; ShapeIdx < NumShapes; ShapeIdx++) { // Skip this shape if it's CollisionEnabled setting was masked out if (Params.ShapeCollisionMask && !(Params.ShapeCollisionMask & GetShapeCollisionEnabled(ShapeIdx))) { continue; } FPhysicsShapeHandle& ShapeRef = PShapes[ShapeIdx]; FPhysicsGeometryCollection GeomCollection = FPhysicsInterface::GetGeometryCollection(ShapeRef); if(IsShapeBoundToBody(ShapeRef) == false) { continue; } if (!ShapeRef.GetGeometry().IsConvex()) { continue; //we skip complex shapes - should this respect ComplexAsSimple? } TempOverlaps.Reset(); if(FPhysicsInterface::GeomOverlapMulti(World, GeomCollection, BodyInstanceSpaceToTestSpace.GetTranslation(), BodyInstanceSpaceToTestSpace.GetRotation(), TempOverlaps, TestChannel, Params, ResponseParams, ObjectQueryParams)) { bHaveBlockingHit = true; } // We need to make sure the results get the InstanceBodyIndex for (FOverlapResult& Result : TempOverlaps) { Result.MyItemIndex = InstanceBodyIndex; } InOutOverlaps.Append(TempOverlaps); } } })
4467 Возвращает bHaveBlockingHit
```

<a id="sym-1344059"></a>

## FBodyInstance::OverlapMulti::__anon1bb4a9434502

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4419 · function

```
FBodyInstance::OverlapMulti::__anon1bb4a9434502(const FPhysicsActorHandle& Actor)
```

Лямбда AST · строки 4419–4465

```
4418 Захват лямбды — [&]
4420 Если (FPhysicsInterface::IsValid(Actor))
4423   Объявляет — FInlineShapeArray PShapes;
4424   Объявляет — const int32 NumShapes = FillInlineShapeArray_AssumesLocked(PShapes, Actor);
4427   Объявляет — TArray<struct FOverlapResult> TempOverlaps;
4428   Цикл — for (int32 ShapeIdx = 0; ShapeIdx < NumShapes; ShapeIdx++)
4431     Если (Params.ShapeCollisionMask && !(Params.ShapeCollisionMask & GetShapeCollisionEnabled(ShapeIdx)))
4433       Переходит к следующей итерации — continue;
4436     Объявляет — FPhysicsShapeHandle& ShapeRef = PShapes[ShapeIdx];
4438     Объявляет — FPhysicsGeometryCollection GeomCollection = FPhysicsInterface::GetGeometryCollection(ShapeRef);
4440     Если (IsShapeBoundToBody(ShapeRef) == false)
4442       Переходит к следующей итерации — continue;
4445     Если (!ShapeRef.GetGeometry().IsConvex())
4447       Переходит к следующей итерации — continue;
4450     Вызывает TempOverlaps.Reset()
4451     Если (FPhysicsInterface::GeomOverlapMulti(World, GeomCollection, BodyInstanceSpaceToTestSpace.GetTranslation(), BodyInstanceSpaceToTestSpace.GetRotation(), TempOverlaps, TestChannel, Params, ResponseParams, ObjectQueryParams))
4453       Записывает в bHaveBlockingHit значение true
4457     Перебор — for (FOverlapResult& Result : TempOverlaps)
4459       Записывает в Result.MyItemIndex значение InstanceBodyIndex
4462     Вызывает InOutOverlaps.Append(TempOverlaps)
```

<a id="sym-1344060"></a>

## FBodyInstance::IsValidCollisionProfileName

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4470 · function

```
bool FBodyInstance::IsValidCollisionProfileName(FName InCollisionProfileName)
```

AST · строки 4470–4473

```
4472 Возвращает (InCollisionProfileName != NAME_None) && (InCollisionProfileName != UCollisionProfile::CustomCollisionProfileName)
```

<a id="sym-1344061"></a>

## FBodyInstance::LoadProfileData

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4475 · function

```
void FBodyInstance::LoadProfileData(bool bVerifyProfile)
```

AST · строки 4475–4535

```
4477 Объявляет — const FName UseCollisionProfileName = GetCollisionProfileName();
4478 Если ( bVerifyProfile )
4485   Если ( IsValidCollisionProfileName(UseCollisionProfileName) )
4487     Объявляет — FCollisionResponseTemplate Template;
4488     Если ( UCollisionProfile::Get()->GetProfileTemplate(UseCollisionProfileName, Template) )
4492       Если (Template.IsEqual(CollisionEnabled, ObjectType, CollisionResponses.GetResponseContainer()) == false)
4494         Вызывает InvalidateCollisionProfileName()
4497     Иначе
4499       Вызывает UE_LOGF(LogPhysics, Warning, "COLLISION PROFILE [%ls] is not found", *UseCollisionProfileName.ToString())
4501       Вызывает InvalidateCollisionProfileName()
4505 Иначе
4507   Если ( IsValidCollisionProfileName(UseCollisionProfileName) )
4509     Если ( UCollisionProfile::Get()->ReadConfig(UseCollisionProfileName, *this) == false)
4512       Вызывает InvalidateCollisionProfileName()
4517   Если ( DoesUseCollisionProfile() == false )
4520     Если (ExternalCollisionProfileBodySetup.IsValid(true))
4522       Объявляет — UBodySetup* BodySetupInstance = ExternalCollisionProfileBodySetup.Get(true);
4523       Объявляет — const FBodyInstance& ExternalBodyInstance = BodySetupInstance->DefaultInstance;
4524       Записывает в CollisionProfileName значение ExternalBodyInstance.CollisionProfileName
4525       Записывает в ObjectType значение ExternalBodyInstance.ObjectType
4526       Записывает в CollisionEnabled значение ExternalBodyInstance.CollisionEnabled
4527       Вызывает CollisionResponses.SetCollisionResponseContainer(ExternalBodyInstance.CollisionResponses.ResponseToChannels)
4529     Иначе
4531       Вызывает CollisionResponses.UpdateResponseContainerFromArray()
```

<a id="sym-1344062"></a>

## FBodyInstance::GetBodyInstanceResourceSizeEx

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4537 · function

```
void FBodyInstance::GetBodyInstanceResourceSizeEx(FResourceSizeEx & CumulativeResourceSize) const
```

AST · строки 4537–4540

```
4539 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(FPhysicsInterface::GetResourceSizeEx(GetPhysicsActor()))
```

<a id="sym-1344063"></a>

## FBodyInstance::FixupData

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4542 · function

```
void FBodyInstance::FixupData(class UObject * Loader)
```

AST · строки 4542–4577

```
4544 Вызывает check (Loader)
4546 Объявляет — FPackageFileVersion const UEVersion = Loader->GetLinkerUEVersion();
4548 Ветка препроцессора — #if WITH_EDITOR
4549   Если (UEVersion < VER_UE4_ADD_CUSTOMPROFILENAME_CHANGE)
4551     Если (CollisionProfileName == NAME_None)
4553       Записывает в CollisionProfileName значение UCollisionProfile::CustomCollisionProfileName
4557   Если (UEVersion < VER_UE4_SAVE_COLLISIONRESPONSE_PER_CHANNEL)
4559     Вызывает CollisionResponses.SetCollisionResponseContainer(ResponseToChannels_DEPRECATED)
4564 Объявляет — bool bNeedToVerifyProfile = (UEVersion < VER_UE4_COLLISION_PROFILE_SETTING) || // or shape component needs to convert since we added profile (UEVersion < VER_UE4_SAVE_COLLISIONRESPONSE_PER_CHANNEL && Loader->IsA(UShapeComponent::StaticClass()));
4567 Вызывает LoadProfileData(bNeedToVerifyProfile)
4570 Если ( CollisionProfileName == UCollisionProfile::CustomCollisionProfileName )
4572   Если (UEVersion >= VER_UE4_SAVE_COLLISIONRESPONSE_PER_CHANNEL)
4574     Вызывает CollisionResponses.UpdateResponseContainerFromArray()
```

<a id="sym-1344064"></a>

## FBodyInstance::ApplyMaterialToShape_AssumesLocked

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4579 · function

```
void FBodyInstance::ApplyMaterialToShape_AssumesLocked(const FPhysicsShapeHandle & InShape,UPhysicalMaterial * SimplePhysMat,const TArrayView<UPhysicalMaterial * > & ComplexPhysMats,const TArrayView<FPhysicalMaterialMaskParams> * ComplexPhysMatMasks)
```

AST · строки 4579–4619

```
4582 Объявляет — ECollisionShapeType GeomType = FPhysicsInterface::GetShapeType(InShape);
4583 Если (GeomType == ECollisionShapeType::Trimesh)
4585   Если (ComplexPhysMats.Num())
4587     Если (ensure(ComplexPhysMatMasks))
4589       Вызывает FPhysicsInterface::SetMaterials(InShape, ComplexPhysMats, *ComplexPhysMatMasks)
4591     Иначе
4593       Вызывает FPhysicsInterface::SetMaterials(InShape, ComplexPhysMats)
4596   Иначе
4598     Если (SimplePhysMat)
4600       Вызывает UE_LOGF(LogPhysics, Verbose, "FBodyInstance::ApplyMaterialToShape_AssumesLocked : PComplexMats is empty - falling back on simple physical material.")
4601       Вызывает FPhysicsInterface::SetMaterials(InShape, {&SimplePhysMat, 1})
4603     Иначе
4605       Вызывает UE_LOGF(LogPhysics, Error, "FBodyInstance::ApplyMaterialToShape_AssumesLocked : PComplexMats is empty, and we do not have a valid simple material.")
4611 Иначе
4611   Если (SimplePhysMat)
4613     Вызывает FPhysicsInterface::SetMaterials(InShape, {&SimplePhysMat, 1})
4615   Иначе
4617     Вызывает UE_LOGF(LogPhysics, Error, "FBodyInstance::ApplyMaterialToShape_AssumesLocked : No valid simple physics material found.")
```

<a id="sym-1344065"></a>

## FBodyInstance::ApplyMaterialToInstanceShapes_AssumesLocked

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4621 · function

```
void FBodyInstance::ApplyMaterialToInstanceShapes_AssumesLocked(UPhysicalMaterial * SimplePhysMat,TArray<UPhysicalMaterial * > & ComplexPhysMats,const TArrayView<FPhysicalMaterialMaskParams> & ComplexPhysMatMasks)
```

AST · строки 4621–4639

```
4623 Объявляет — FBodyInstance* TheirBI = this;
4624 Объявляет — FBodyInstance* BIWithActor = TheirBI->WeldParent ? TheirBI->WeldParent : TheirBI;
4626 Объявляет — TArray<FPhysicsShapeHandle> AllShapes;
4627 Вызывает BIWithActor->GetAllShapes_AssumesLocked(AllShapes)
4629 Перебор — for(FPhysicsShapeHandle& Shape : AllShapes)
4631   Если (TheirBI->IsShapeBoundToBody(Shape))
4633     Вызывает FPhysicsCommand::ExecuteShapeWrite(BIWithActor, Shape, [&](const FPhysicsShapeHandle& InnerShape) { ApplyMaterialToShape_AssumesLocked(InnerShape, SimplePhysMat, ComplexPhysMats, &ComplexPhysMatMasks); })
```

<a id="sym-1344066"></a>

## FBodyInstance::ApplyMaterialToInstanceShapes_AssumesLocked::__anon1bb4a9434602

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4634 · function

```
FBodyInstance::ApplyMaterialToInstanceShapes_AssumesLocked::__anon1bb4a9434602(const FPhysicsShapeHandle& InnerShape)
```

Лямбда AST · строки 4634–4636

```
4633 Захват лямбды — [&]
4635 Вызывает ApplyMaterialToShape_AssumesLocked(InnerShape, SimplePhysMat, ComplexPhysMats, &ComplexPhysMatMasks)
```

<a id="sym-1344067"></a>

## FBodyInstance::ValidateTransform

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4641 · function

```
bool FBodyInstance::ValidateTransform(const FTransform & Transform,const FString & DebugName,const UBodySetup * Setup)
```

AST · строки 4641–4646

```
4643 Возвращает ValidateTransformScale(Transform, DebugName) && ValidateTransformMirror(Transform, DebugName, Setup->bGenerateMirroredCollision, Setup->bGenerateNonMirroredCollision) && ValidateTransformNaN(Transform, DebugName, Setup->BoneName)
```

<a id="sym-1344068"></a>

## FBodyInstance::InitDynamicProperties_AssumesLocked

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4648 · function

```
void FBodyInstance::InitDynamicProperties_AssumesLocked()
```

AST · строки 4648–4743

```
4650 Объявляет — UBodySetup* ResolvedSetup = GetBodySetup();
4651 Если (!ResolvedSetup)
4655   Завершает вызов без значения
4660 Если (GetCollisionEnabled() == ECollisionEnabled::QueryOnly)
4662   Завершает вызов без значения
4665 Если (FPhysicsInterface::IsDynamic(GetPhysicsActor()))
4669   Если (ResolvedSetup->GetCollisionTraceFlag() != ECollisionTraceFlag::CTF_UseComplexAsSimple)
4671     Вызывает UpdateMassProperties()
4672     Вызывает UpdateDampingProperties()
4673     Вызывает SetMaxAngularVelocityInRadians(GetMaxAngularVelocityInRadians(), false, false)
4674     Вызывает UpdateMaxDepenetrationVelocity()
4675     Вызывает UpdateOneWayInteraction()
4677   Иначе
4679     Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
4680       Если (bSimulatePhysics && IsInGameThread())
4682         Если (UPrimitiveComponent* OwnerComponentInst = OwnerComponent.Get())
4684           Вызывает FMessageLog("PIE").Warning(FText::Format(LOCTEXT("SimComplexAsSimple", "Trying to simulate physics on ''{0}'' but it has ComplexAsSimple collision."), FText::FromString(GetPathNameSafe(OwnerComponentInst))))
4691   Объявляет — FVector InitialLinVel;
4692   Объявляет — bool bComponentAwake = false;
4693   Если (const FBodyInstancePhysicsCreationInputs* Cached = GetAsyncPhysicsCreationInputs())
4695     Записывает в InitialLinVel значение Cached->ResolvedInitialLinearVelocity
4696     Записывает в bComponentAwake значение Cached->bResolvedComponentAwake
4698   Иначе
4700     Объявляет — UPrimitiveComponent* OwnerComponentInst = OwnerComponent.Get();
4701     Объявляет — const AActor* OwningActor = OwnerComponentInst ? OwnerComponentInst->GetOwner() : nullptr;
4702     Записывает в InitialLinVel значение GetInitialLinearVelocity(OwningActor, bComponentAwake)
4705   Если (ShouldInstanceSimulatingPhysics())
4707     Вызывает FPhysicsInterface::SetLinearVelocity_AssumesLocked(GetPhysicsActor(), InitialLinVel)
4710   Вызывает FPhysicsInterface::SetSleepThresholdMultiplier_AssumesLocked(GetPhysicsActor(), GetSleepThresholdMultiplier())
4713   Объявляет — float SleepEnergyThresh = FPhysicsInterface::GetSleepEnergyThreshold_AssumesLocked(GetPhysicsActor());
4714   Обновляет SleepEnergyThresh операцией *= с GetSleepThresholdMultiplier()
4715   Вызывает FPhysicsInterface::SetSleepEnergyThreshold_AssumesLocked(GetPhysicsActor(), SleepEnergyThresh)
4719   Объявляет — float StabilizationThreshold = FPhysicsInterface::GetStabilizationEnergyThreshold_AssumesLocked(GetPhysicsActor());
4720   Обновляет StabilizationThreshold операцией *= с StabilizationThresholdMultiplier
4721   Вызывает FPhysicsInterface::SetStabilizationEnergyThreshold_AssumesLocked(GetPhysicsActor(), StabilizationThreshold)
4723   Вызывает FPhysicsInterface::SetSolverPositionIterationCount_AssumesLocked(GetPhysicsActor(), GetPositionSolverIterationCount())
4724   Вызывает FPhysicsInterface::SetSolverVelocityIterationCount_AssumesLocked(GetPhysicsActor(), GetVelocitySolverIterationCount())
4725   Вызывает FPhysicsInterface::SetSolverProjectionIterationCount_AssumesLocked(GetPhysicsActor(), GetProjectionSolverIterationCount())
4727   Вызывает CreateDOFLock()
4728   Если (FPhysicsInterface::IsInScene(GetPhysicsActor()) && !IsRigidBodyKinematic_AssumesLocked(GetPhysicsActor()))
4730     Если (!bStartAwake && !bComponentAwake)
4732       Вызывает FPhysicsInterface::SetWakeCounter_AssumesLocked(GetPhysicsActor(), 0.0f)
4733       Вызывает FPhysicsInterface::PutToSleep_AssumesLocked(GetPhysicsActor())
4737       Вызывает FPhysicsInterface::ClearWakeEvent_AssumesLocked(GetPhysicsActor())
4741   Вызывает FPhysicsInterface::SetInitialized_AssumesLocked(GetPhysicsActor(), true)
```

<a id="sym-1344069"></a>

## FBodyInstance::BuildBodyFilterData

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4745 · function

```
void FBodyInstance::BuildBodyFilterData(FBodyCollisionFilterData & OutFilterData,const int32 ShapeIndex) const
```

AST · строки 4745–4755

```
4747 Если (const FBodyInstancePhysicsCreationInputs* Cached = GetAsyncPhysicsCreationInputs())
4749   Записывает в OutFilterData значение Cached->ResolvedCollisionData.CollisionFilterData
4751 Иначе
4753   Вызывает FBodyInstance::BuildBodyFilterData(this, OwnerComponent.Get(), SourceObject.Get(), GetBodySetup(), OutFilterData, ShapeIndex)
```

<a id="sym-1344070"></a>

## FBodyInstance::BuildBodyFilterData

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4757 · function

```
void FBodyInstance::BuildBodyFilterData(const FBodyInstance * InInstance,UPrimitiveComponent * InOwnerComp,UObject * InSourceObj,UBodySetup * InSetup,FBodyCollisionFilterData & OutFilterData,const int32 InShapeIndex)
```

AST · строки 4757–4879

```
4760 Если (!InSetup)
4762   Завершает вызов без значения
4765 Объявляет — AActor* ActorOwner = Cast<AActor>(InSourceObj);
4766 Если (!ActorOwner && InOwnerComp)
4768   Записывает в ActorOwner значение InOwnerComp->GetOwner()
4771 Объявляет — const bool bPhysicsStatic = !InOwnerComp || InOwnerComp->IsWorldGeometry();
4775 Объявляет — ECollisionEnabled::Type UseCollisionEnabled // this checks actor/component override. = InShapeIndex == INDEX_NONE ? InInstance->GetCollisionEnabled() : CollisionEnabledIntersection(InInstance->GetCollisionEnabled(), InInstance->GetShapeCollisionEnabled(InShapeIndex));
4779 Объявляет — FCollisionResponseContainer UseResponse = InInstance->CollisionResponses.GetResponseContainer();
4780 Объявляет — bool bUseNotifyRBCollision = InInstance->bNotifyRigidBodyCollision;
4781 Объявляет — ECollisionChannel UseChannel = InInstance->ObjectType;
4784 Объявляет — bool bUseContactModification = InInstance->bContactModification;
4789 Если (USkeletalMeshComponent* SkelMeshComp = Cast<USkeletalMeshComponent>(InOwnerComp))
4791   Если (CVarEnableDynamicPerBodyFilterHacks.GetValueOnAnyThread() && InInstance->bHACK_DisableCollisionResponse)
4793     Вызывает UseResponse.SetAllChannels(ECR_Ignore)
4794     Записывает в UseCollisionEnabled значение ECollisionEnabled::PhysicsOnly
4796   Иначе
4796     Если (InSetup->CollisionReponse == EBodyCollisionResponse::BodyCollision_Enabled)
4798       Вызывает UseResponse.SetAllChannels(ECR_Block)
4800     Иначе
4800       Если (InSetup->CollisionReponse == EBodyCollisionResponse::BodyCollision_Disabled)
4802         Вызывает UseResponse.SetAllChannels(ECR_Ignore)
4803         Записывает в UseCollisionEnabled значение ECollisionEnabled::PhysicsOnly
4806   Объявляет — const bool bDisableSkelComponentOverride = CVarEnableDynamicPerBodyFilterHacks.GetValueOnAnyThread() && InInstance->bHACK_DisableSkelComponentFilterOverriding;
4807   Если (bDisableSkelComponentOverride)
4811     Записывает в UseResponse значение InInstance->CollisionResponses.GetResponseContainer()
4813   Иначе
4815     Записывает в UseChannel значение SkelMeshComp->GetCollisionObjectType()
4816     Записывает в UseResponse значение FCollisionResponseContainer::CreateMinContainer(UseResponse, SkelMeshComp->BodyInstance.CollisionResponses.GetResponseContainer())
4819   Записывает в bUseNotifyRBCollision значение bUseNotifyRBCollision && SkelMeshComp->BodyInstance.bNotifyRigidBodyCollision
4822 Если (InShapeIndex != INDEX_NONE)
4826   Объявляет — FCollisionResponseContainer ShapeResponse = InInstance->GetShapeResponseToChannels(InShapeIndex, UseResponse);
4827   Записывает в UseResponse значение FCollisionResponseContainer::CreateMinContainer(UseResponse, ShapeResponse)
4830 Ветка препроцессора — #if WITH_EDITOR
4832   Если ((UseCollisionEnabled == ECollisionEnabled::NoCollision) && ActorOwner && (ActorOwner->IsA(AVolume::StaticClass()) == false))
4834     Объявляет — UWorld* World = ActorOwner->GetWorld();
4835     Если (World && World->bEnableTraceCollision && InOwnerComp && (InOwnerComp->IsA(UStaticMeshComponent::StaticClass()) || InOwnerComp->IsA(USkeletalMeshComponent::StaticClass()) || InOwnerComp->IsA(UBrushComponent::StaticClass())))
4840       Вызывает UseResponse.SetAllChannels(ECR_Ignore)
4841       Записывает в UseCollisionEnabled значение ECollisionEnabled::QueryOnly
4846 Объявляет — const bool bUseComplexAsSimple = (InSetup->GetCollisionTraceFlag() == CTF_UseComplexAsSimple);
4847 Объявляет — const bool bUseSimpleAsComplex = (InSetup->GetCollisionTraceFlag() == CTF_UseSimpleAsComplex);
4849 Если (UseCollisionEnabled != ECollisionEnabled::NoCollision)
4852   Объявляет — bool bRootCCD = (InInstance->WeldParent != nullptr) ? InInstance->WeldParent->bUseCCD : InInstance->bUseCCD;
4854   Объявляет — uint32 SourceObjectID = InSourceObj ? InSourceObj->GetUniqueID() : ActorOwner ? ActorOwner->GetUniqueID() : 0;
4855   Объявляет — uint32 CompID = (InOwnerComp != nullptr) ? InOwnerComp->GetUniqueID() : 0;
4857   Объявляет — FPhysicsFilterBuilder Builder;
4858   Вызывает Builder.SetOwnerID(SourceObjectID)
4859   Вызывает Builder.SetComponentID(CompID)
4860   Вызывает Builder.SetCollisionChannelIndex(UseChannel)
4861   Вызывает Builder.SetResponses(UseResponse)
4862   Вызывает Builder.SetMaskFilter(InInstance->MaskFilter)
4863   Вызывает Builder.SetFlags(Chaos::EFilterFlags::CCD, bRootCCD && !bPhysicsStatic)
4864   Вызывает Builder.SetFlags(Chaos::EFilterFlags::ContactNotify, bUseNotifyRBCollision)
4865   Вызывает Builder.SetFlags(Chaos::EFilterFlags::StaticShape, bPhysicsStatic)
4866   Вызывает Builder.SetFlags(Chaos::EFilterFlags::ModifyContacts, bUseContactModification)
4868   Записывает в OutFilterData.FilterInstanceData значение Builder.BuildInstanceData()
4871   Вызывает Builder.SetFlags(Chaos::EFilterFlags::SimpleCollision, true)
4872   Вызывает Builder.SetFlags(Chaos::EFilterFlags::ComplexCollision, bUseSimpleAsComplex)
4873   Записывает в OutFilterData.SimpleShapeFilterData значение Builder.BuildShapeFilterData()
4875   Вызывает Builder.SetFlags(Chaos::EFilterFlags::ComplexCollision, true)
4876   Вызывает Builder.SetFlags(Chaos::EFilterFlags::SimpleCollision, bUseComplexAsSimple)
4877   Записывает в OutFilterData.ComplexShapeFilterData значение Builder.BuildShapeFilterData()
```

<a id="sym-1344071"></a>

## FBodyInstance::InitStaticBodies

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4881 · function

```
void FBodyInstance::InitStaticBodies(const TArray<FBodyInstance * > & Bodies,const TArray<FTransform> & Transforms,UBodySetup * BodySetup,UPrimitiveComponent * PrimitiveComp,FPhysScene * InRBScene)
```

AST · строки 4881–4904

```
4883 Вызывает SCOPE_CYCLE_COUNTER(STAT_StaticInitBodies)
4885 Вызывает check(BodySetup)
4886 Вызывает check(InRBScene)
4887 Вызывает check(Bodies.Num() > 0)
4888 Вызывает check(IsInGameThread())
4890 Объявляет — static TArray<FBodyInstance*> BodiesStatic;
4891 Объявляет — static TArray<FTransform> TransformsStatic;
4893 Вызывает check(BodiesStatic.Num() == 0)
4894 Вызывает check(TransformsStatic.Num() == 0)
4896 Записывает в BodiesStatic значение Bodies
4897 Записывает в TransformsStatic значение Transforms
4899 Объявляет — FInitBodiesHelper<true> InitBodiesHelper(BodiesStatic, TransformsStatic, BodySetup, PrimitiveComp, InRBScene, FInitBodySpawnParams(PrimitiveComp), FPhysicsAggregateHandle());
4900 Вызывает InitBodiesHelper.InitBodies()
4902 Вызывает BodiesStatic.Reset()
4903 Вызывает TransformsStatic.Reset()
```

<a id="sym-1344072"></a>

## FBodyInstance::InitStaticBodies

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4906 · function

```
void FBodyInstance::InitStaticBodies(TArray<FBodyInstance * > && Bodies,TArray<FTransform> && Transforms,UBodySetup * BodySetup,UPrimitiveComponent * PrimitiveComp,FPhysScene * InRBScene,IPhysicsBodyInstanceOwner * InBodyInstanceOwner)
```

AST · строки 4906–4915

```
4908 Вызывает SCOPE_CYCLE_COUNTER(STAT_StaticInitBodies)
4909 Вызывает check(BodySetup)
4910 Вызывает check(InRBScene)
4911 Вызывает check(Bodies.Num() > 0)
4912 Вызывает check(!InBodyInstanceOwner || InBodyInstanceOwner->IsStaticPhysics())
4913 Объявляет — FInitBodiesHelperWithData<true> InitBodiesHelper(MoveTemp(Bodies), MoveTemp(Transforms), BodySetup, PrimitiveComp, InRBScene, FInitBodySpawnParams(PrimitiveComp), FPhysicsAggregateHandle(), InBodyInstanceOwner);
4914 Вызывает InitBodiesHelper.InitBodies()
```

<a id="sym-1344073"></a>

## FBodyInstance::BuildBodyCollisionFlags

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4920 · function

```
void FBodyInstance::BuildBodyCollisionFlags(FBodyCollisionFlags & OutFlags,ECollisionEnabled::Type UseCollisionEnabled,bool bUseComplexAsSimple)
```

AST · строки 4920–4952

```
4922 Записывает в OutFlags.bEnableQueryCollision значение false
4923 Записывает в OutFlags.bEnableSimCollisionSimple значение false
4924 Записывает в OutFlags.bEnableSimCollisionComplex значение false
4925 Записывает в OutFlags.bEnableProbeCollision значение false
4927 Если (UseCollisionEnabled != ECollisionEnabled::NoCollision)
4930   Записывает в OutFlags.bEnableQueryCollision значение CollisionEnabledHasQuery(UseCollisionEnabled)
4933   Объявляет — const bool bProbe = CollisionEnabledHasProbe(UseCollisionEnabled);
4934   Объявляет — const bool bSimCollision = SimCollisionEnabled && (bProbe || CollisionEnabledHasPhysics(UseCollisionEnabled));
4937   Если (bSimCollision)
4940     Записывает в OutFlags.bEnableProbeCollision значение bProbe
4943     Записывает в OutFlags.bEnableSimCollisionSimple значение true
4946     Если (bUseComplexAsSimple)
4948       Записывает в OutFlags.bEnableSimCollisionComplex значение true
```

<a id="sym-1344074"></a>

## FBodyInstance::SetSolverAsyncDeltaTime

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4954 · function

```
void FBodyInstance::SetSolverAsyncDeltaTime(const float NewSolverAsyncDeltaTime)
```

AST · строки 4954–4959

```
4956 Записывает в bOverrideSolverAsyncDeltaTime значение true
4957 Записывает в SolverAsyncDeltaTime значение NewSolverAsyncDeltaTime
4958 Вызывает UpdateSolverAsyncDeltaTime()
```

<a id="sym-1344075"></a>

## FBodyInstance::UpdateSolverAsyncDeltaTime

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4961 · function

```
void FBodyInstance::UpdateSolverAsyncDeltaTime()
```

AST · строки 4961–4992

```
4963 Если (bOverrideSolverAsyncDeltaTime && !bEnableOverrideSolverDeltaTime)
4965   Вызывает UE_LOGF(LogPhysics, Warning, "FBodyInstance::SolverAsyncDeltaTime : Ignoring parameter because overriden by p.EnableOverrideSolverDeltaTime")
4966   Завершает вызов без значения
4969 Если (bOverrideSolverAsyncDeltaTime)
4971   Если (SolverAsyncDeltaTime < 0.f)
4973     Вызывает UE_LOGF(LogPhysics, Error, "FBodyInstance::SolverAsyncDeltaTime : Value must be greater than 0")
4974     Завершает вызов без значения
4977   Объявляет — Chaos::FPhysicsSolverBase* Solver = GetPhysicsActor()->GetSolverBase();
4979   Если (!Solver->IsUsingAsyncResults())
4981     Вызывает UE_LOGF(LogPhysics, Warning, "FBodyInstance::SolverAsyncDeltaTime : Ignoring parameter because solver is not setup to use async results")
4982     Завершает вызов без значения
4984   Иначе
4986     Объявляет — float OldAsyncDeltaTime = Solver->GetAsyncDeltaTime();
4989     Вызывает Solver->EnableAsyncMode(FMath::Min<float>(Solver->GetAsyncDeltaTime(), SolverAsyncDeltaTime))
```

<a id="sym-1344076"></a>

## FBodyInstance::UpdateInterpolateWhenSubStepping

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 4994 · function

```
void FBodyInstance::UpdateInterpolateWhenSubStepping()
```

AST · строки 4994–5019

```
4996 Если (UPhysicsSettings::Get()->bSubstepping)
4999   Объявляет — ECollisionEnabled::Type UseCollisionEnabled = ECollisionEnabled::NoCollision;
5000   Если (OwnerComponent.IsValid() && OwnerComponent.Get()->GetBodyInstance() != this)
5002     Записывает в UseCollisionEnabled значение OwnerComponent->GetCollisionEnabled()
5004   Иначе
5006     Записывает в UseCollisionEnabled значение GetCollisionEnabled()
5009   Записывает в bInterpolateWhenSubStepping значение CollisionEnabledHasPhysics(UseCollisionEnabled)
5012   Если (WeldParent)
5015     Вызывает WeldParent->UpdateInterpolateWhenSubStepping()
5016     Обновляет bInterpolateWhenSubStepping операцией |= с WeldParent->bInterpolateWhenSubStepping
```

<a id="sym-1344077"></a>

## FBodyInstance::ExecuteOnCalculateCustomProjection

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 5021 · function

```
void FBodyInstance::ExecuteOnCalculateCustomProjection(FTransform & WorldTM) const
```

AST · строки 5021–5027

```
5023 Если (BodyInstanceDelegates.IsValid())
5025   Вызывает BodyInstanceDelegates->OnCalculateCustomProjection.ExecuteIfBound(this, WorldTM)
```

<a id="sym-1344078"></a>

## FBodyInstance::OnCalculateCustomProjection

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 5029 · function

```
FCalculateCustomProjection & FBodyInstance::OnCalculateCustomProjection()
```

Границы Ctags · строки 5029–5037

```
5031 Если (!BodyInstanceDelegates.IsValid())
5033   Вызывает BodyInstanceDelegates.Reset(new FBodyInstanceDelegates)
5036 Возвращает BodyInstanceDelegates->OnCalculateCustomProjection
```

<a id="sym-1344079"></a>

## FBodyInstance::OnRecalculatedMassProperties

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 5039 · function

```
FRecalculatedMassProperties & FBodyInstance::OnRecalculatedMassProperties()
```

Границы Ctags · строки 5039–5047

```
5041 Если (!BodyInstanceDelegates.IsValid())
5043   Вызывает BodyInstanceDelegates.Reset(new FBodyInstanceDelegates)
5046 Возвращает BodyInstanceDelegates->OnRecalculatedMassProperties
```

<a id="sym-1344080"></a>

## FBodyInstance::GetAsyncPhysicsCreationInputs

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 5049 · function

```
const FBodyInstancePhysicsCreationInputs * FBodyInstance::GetAsyncPhysicsCreationInputs() const
```

AST · строки 5049–5056

```
5051 Если (!IsInGameThread() && !IsInParallelGameThread() && PhysicsCreationInputs.IsValid())
5053   Возвращает PhysicsCreationInputs.Get()
5055 Возвращает nullptr
```

<a id="sym-1344081"></a>

## FBodyInstance::CachePhysicsCreationInputs

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 5058 · function

```
const FBodyInstancePhysicsCreationInputsPtr & FBodyInstance::CachePhysicsCreationInputs(UPrimitiveComponent * InOwnerComponent,IPhysicsBodyInstanceOwner * InBodyInstanceOwner)
```

Границы Ctags · строки 5058–5094

```
5060 Вызывает check(IsInGameThread() || IsInParallelGameThread())
5061 Вызывает check(!PhysicsCreationInputs.IsValid())
5064 Если (!InBodyInstanceOwner)
5066   Записывает в InBodyInstanceOwner значение InOwnerComponent
5068 Вызывает check(InBodyInstanceOwner)
5070 Объявляет — FBodyInstancePhysicsCreationInputsPtr NewPhysicsCreationInputs = MakeShared<FBodyInstancePhysicsCreationInputs, ESPMode::ThreadSafe>();
5071 Объявляет — UBodySetup* OwnerBodySetup = InBodyInstanceOwner->GetPhysicsBodySetup();
5072 Записывает в NewPhysicsCreationInputs->ResolvedBodySetup значение OwnerBodySetup
5073 Записывает в NewPhysicsCreationInputs->ResolvedSimpleMaterial значение FBodyInstance::GetSimplePhysicalMaterial(this, TWeakObjectPtr<UPrimitiveComponent>(), OwnerBodySetup, InBodyInstanceOwner)
5074 Вызывает FBodyInstance::GetComplexPhysicalMaterials(this, TWeakObjectPtr<UPrimitiveComponent>(), NewPhysicsCreationInputs->ResolvedComplexMaterials, &NewPhysicsCreationInputs->ResolvedComplexMasks, InBodyInstanceOwner)
5077 Объявляет — UObject* SourceObj = UE::Private::GetSourceObject(InOwnerComponent, InBodyInstanceOwner);
5078 Вызывает FBodyInstance::BuildBodyFilterData(this, InOwnerComponent, SourceObj, OwnerBodySetup, NewPhysicsCreationInputs->ResolvedCollisionData.CollisionFilterData)
5079 Объявляет — const bool bUseComplexAsSimple = OwnerBodySetup ? OwnerBodySetup->GetCollisionTraceFlag() == CTF_UseComplexAsSimple : false;
5080 Вызывает FBodyInstance::BuildBodyCollisionFlags(NewPhysicsCreationInputs->ResolvedCollisionData.CollisionFlags, GetCollisionEnabled(), bUseComplexAsSimple)
5084 Объявляет — const AActor* OwningActor = InOwnerComponent ? InOwnerComponent->GetOwner() : nullptr;
5085 Объявляет — bool bComponentAwake = false;
5086 Записывает в NewPhysicsCreationInputs->ResolvedInitialLinearVelocity значение GetInitialLinearVelocity(OwningActor, bComponentAwake)
5087 Записывает в NewPhysicsCreationInputs->bResolvedComponentAwake значение bComponentAwake
5090 Записывает в NewPhysicsCreationInputs->OwnerComponentMapKey значение InOwnerComponent
5092 Записывает в PhysicsCreationInputs значение NewPhysicsCreationInputs
5093 Возвращает PhysicsCreationInputs
```

<a id="sym-1344082"></a>

## FBodyInstancePhysicsCreationInputs::GetReferencedObjects

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 5096 · function

```
void FBodyInstancePhysicsCreationInputs::GetReferencedObjects(TSet<UObject * > & OutReferencedObjects)
```

AST · строки 5096–5127

```
5098 Если (ResolvedBodySetup)
5100   Вызывает OutReferencedObjects.Add(ResolvedBodySetup)
5103 Если (ResolvedSimpleMaterial)
5105   Вызывает OutReferencedObjects.Add(ResolvedSimpleMaterial)
5108 Перебор — for (UPhysicalMaterial* ComplexMaterial : ResolvedComplexMaterials)
5110   Если (ComplexMaterial)
5112     Вызывает OutReferencedObjects.Add(ComplexMaterial)
5116 Перебор — for (const FPhysicalMaterialMaskParams& Mask : ResolvedComplexMasks)
5118   Если (Mask.PhysicalMaterialMap)
5120     Вызывает OutReferencedObjects.Add(Mask.PhysicalMaterialMap)
5122   Если (Mask.PhysicalMaterialMask)
5124     Вызывает OutReferencedObjects.Add(Mask.PhysicalMaterialMask)
```

<a id="sym-1344083"></a>

## FBodyInstanceAsyncPhysicsTickHandle::IsValid

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 5129 · function

```
bool FBodyInstanceAsyncPhysicsTickHandle::IsValid() const
```

AST · строки 5129–5132

```
5131 Возвращает Proxy && Proxy->GetPhysicsThreadAPI() != nullptr
```

<a id="sym-1344084"></a>

## FBodyInstanceAsyncPhysicsTickHandle::operator ->

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 5134 · function

```
Chaos::FRigidBodyHandle_Internal * FBodyInstanceAsyncPhysicsTickHandle::operator ->()
```

Возвращает результат Proxy->GetPhysicsThreadAPI без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5134–5137

```
5136 Возвращает Proxy->GetPhysicsThreadAPI()
```

<a id="sym-1344085"></a>

## FBodyInstanceEditorHelpers::EnsureConsistentMobilitySimulationSettingsOnPostEditChange

Source/Runtime/Engine/Private/PhysicsEngine/BodyInstance.cpp, строка 5145 · function

```
void FBodyInstanceEditorHelpers::EnsureConsistentMobilitySimulationSettingsOnPostEditChange(UPrimitiveComponent * Component,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 5145–5193

```
5147 Если (FProperty* PropertyThatChanged = PropertyChangedEvent.Property)
5149   Объявляет — const FName PropertyName = PropertyThatChanged->GetFName();
5152   Объявляет — const bool bMobilityChanged = PropertyName == GET_MEMBER_NAME_CHECKED(USceneComponent, Mobility);
5153   Объявляет — const bool bSimulatePhysicsChanged = PropertyName == GET_MEMBER_NAME_CHECKED(FBodyInstance, bSimulatePhysics);
5155   Если (bMobilityChanged || bSimulatePhysicsChanged)
5158     Если (bSimulatePhysicsChanged && Component->BodyInstance.bSimulatePhysics && (Component->Mobility != EComponentMobility::Movable))
5160       Вызывает Component->SetMobility(EComponentMobility::Movable)
5163     Иначе
5163       Если (bMobilityChanged && (Component->Mobility != EComponentMobility::Movable) && Component->BodyInstance.bSimulatePhysics)
5165         Записывает в Component->BodyInstance.bSimulatePhysics значение false
5170     Объявляет — const FName CurrentProfileName = Component->BodyInstance.GetCollisionProfileName();
5171     Если ((CurrentProfileName == UCollisionProfile::BlockAll_ProfileName) || (CurrentProfileName == UCollisionProfile::BlockAllDynamic_ProfileName) || (CurrentProfileName == UCollisionProfile::PhysicsActor_ProfileName))
5175       Если (Component->Mobility == EComponentMobility::Movable)
5177         Если (Component->BodyInstance.bSimulatePhysics)
5179           Вызывает Component->SetCollisionProfileName(UCollisionProfile::PhysicsActor_ProfileName)
5181         Иначе
5183           Вызывает Component->SetCollisionProfileName(UCollisionProfile::BlockAllDynamic_ProfileName)
5186       Иначе
5188         Вызывает Component->SetCollisionProfileName(UCollisionProfile::BlockAll_ProfileName)
```

<a id="sym-1344086"></a>

## FCookBodySetupInfo::FCookBodySetupInfo

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 59 · function

```
FCookBodySetupInfo::FCookBodySetupInfo()
```

AST · строки 59–70

```
59 Инициализирует — : bCookNonMirroredConvex(false), bCookMirroredConvex(false), bConvexDeformableMesh(false), bCookTriMesh(false), bSupportUVFromHitResults(false), bSupportFaceRemap(false), bSupportFaceRemapOnMeshBVH(true), bSupportVertexRemap(true), bTriMeshError(false)
69 Пустое тело функции.
```

<a id="sym-1344087"></a>

## UBodySetup::UBodySetup

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 72 · function

```
UBodySetup::UBodySetup(FVTableHelper & Helper)
```

AST · строки 72–75

```
73 Инициализирует — : Super(Helper)
74 Пустое тело функции.
```

<a id="sym-1344088"></a>

## UBodySetup::~UBodySetup

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 78 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UBodySetup::~UBodySetup()
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-1344089"></a>

## BodySetupCookStats::__anonb01ca9bf0102

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 86 · function

```
BodySetupCookStats::__anonb01ca9bf0102(FCookStatsManager::AddStatFuncRef AddStat)
```

Лямбда AST · строки 86–88

```
85 Захват лямбды — []
87 Вызывает UsageStats.LogStats(AddStat, TEXT("BodySetup.Usage"), TEXT(""))
```

<a id="sym-1344090"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 92 · prototype

```
DEFINE_STAT(STAT_PhysXCooking)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1344091"></a>

## IsRuntimeCookingEnabled

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 94 · function

```
bool IsRuntimeCookingEnabled()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 94–97

```
96 Возвращает false
```

<a id="sym-1344092"></a>

## FBodySetupUVInfo::GetResourceSizeEx

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 120 · function

```
void FBodySetupUVInfo::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize) const
```

AST · строки 120–131

```
122 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(IndexBuffer.GetAllocatedSize())
123 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(VertPositions.GetAllocatedSize())
125 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < VertUVs.Num(); ChannelIdx++)
127   Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(VertUVs[ChannelIdx].GetAllocatedSize())
130 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(VertUVs.GetAllocatedSize())
```

<a id="sym-1344093"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 133 · prototype

```
DEFINE_LOG_CATEGORY(LogPhysics)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1344094"></a>

## UBodySetup::UBodySetup

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 134 · function

```
UBodySetup::UBodySetup(const FObjectInitializer & ObjectInitializer)
```

AST · строки 134–157

```
135 Инициализирует — : Super(ObjectInitializer)
137 Записывает в bConsiderForBounds значение true
138 Записывает в bMeshCollideAll значение false
139 Записывает в bFailedToCreatePhysicsMeshes значение false
140 Записывает в bHasCookedCollisionData значение true
141 Записывает в bNeverNeedsCookedCollisionData значение false
142 Записывает в bGenerateMirroredCollision значение true
143 Записывает в bGenerateNonMirroredCollision значение true
144 Записывает в bSupportUVsAndFaceRemap значение false
145 Записывает в bSupportFaceRemapOnMeshBVH значение true
146 Записывает в bSupportVertexRemap значение true
147 Вызывает DefaultInstance.SetObjectType(ECC_PhysicsBody)
148 Ветка препроцессора — #if WITH_EDITORONLY_DATA
149   Записывает в BuildScale_DEPRECATED значение 1.0f
151 Записывает в BuildScale3D значение FVector::OneVector
152 Вызывает SetFlags(RF_Transactional)
153 Записывает в bSharedCookedData значение false
154 Записывает в bHasCookedFormatProvider значение false
155 Записывает в CookedFormatProvider значение nullptr
156 Записывает в CurrentCookHelper значение nullptr
```

<a id="sym-1344095"></a>

## UBodySetup::CopyBodyPropertiesFrom

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 159 · function

```
void UBodySetup::CopyBodyPropertiesFrom(const UBodySetup * FromSetup)
```

AST · строки 159–175

```
161 Записывает в AggGeom значение FromSetup->AggGeom
164 Цикл — for (int32 i = 0; i < AggGeom.ConvexElems.Num(); i++)
166   Объявляет — FKConvexElem& ConvexElem = AggGeom.ConvexElems[i];
167   Вызывает ConvexElem.ResetChaosConvexMesh()
170 Вызывает DefaultInstance.CopyBodyInstancePropertiesFrom(&FromSetup->DefaultInstance)
171 Записывает в PhysMaterial значение FromSetup->PhysMaterial
172 Записывает в PhysicsType значение FromSetup->PhysicsType
173 Записывает в bDoubleSidedGeometry значение FromSetup->bDoubleSidedGeometry
174 Записывает в CollisionTraceFlag значение FromSetup->CollisionTraceFlag
```

<a id="sym-1344096"></a>

## UBodySetup::AddCollisionFrom

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 177 · function

```
void UBodySetup::AddCollisionFrom(const FKAggregateGeom & FromAggGeom)
```

AST · строки 177–201

```
179 Операция — static_assert((int)EAggCollisionShape::Unknown == 9, "Did you forget to add a new AggCollisionShape type to this method?");
181 Вызывает AggGeom.SphereElems.Append(FromAggGeom.SphereElems)
182 Вызывает AggGeom.BoxElems.Append(FromAggGeom.BoxElems)
183 Вызывает AggGeom.SphylElems.Append(FromAggGeom.SphylElems)
186 Объявляет — int32 FirstNewConvexIdx = AggGeom.ConvexElems.Num();
188 Вызывает AggGeom.ConvexElems.Append(FromAggGeom.ConvexElems)
190 Цикл — for (int32 i = FirstNewConvexIdx; i < AggGeom.ConvexElems.Num(); i++)
192   Объявляет — FKConvexElem& ConvexElem = AggGeom.ConvexElems[i];
193   Вызывает ConvexElem.ResetChaosConvexMesh()
196 Вызывает AggGeom.TaperedCapsuleElems.Append(FromAggGeom.TaperedCapsuleElems)
197 Вызывает AggGeom.LevelSetElems.Append(FromAggGeom.LevelSetElems)
198 Вызывает AggGeom.SkinnedLevelSetElems.Append(FromAggGeom.SkinnedLevelSetElems)
199 Вызывает AggGeom.MLLevelSetElems.Append(FromAggGeom.MLLevelSetElems)
200 Вызывает AggGeom.SkinnedTriangleMeshElems.Append(FromAggGeom.SkinnedTriangleMeshElems)
```

<a id="sym-1344097"></a>

## __anonb01ca9bf0211::AddCollisionElemFrom_Helper

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 206 · function

```
bool __anonb01ca9bf0211::AddCollisionElemFrom_Helper(const TArray<TElem> & FromElems,const int32 ElemIndex,TArray<TElem> & ToElems)
```

AST · строки 206–214

```
208 Если (FromElems.IsValidIndex(ElemIndex))
210   Вызывает ToElems.Add(FromElems[ElemIndex])
211   Возвращает true
213 Возвращает false
```

<a id="sym-1344098"></a>

## UBodySetup::AddCollisionElemFrom

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 217 · function

```
bool UBodySetup::AddCollisionElemFrom(const FKAggregateGeom & FromAggGeom,const EAggCollisionShape::Type ShapeType,const int32 ElemIndex)
```

AST · строки 217–249

```
219 Операция — static_assert((int)EAggCollisionShape::Unknown == 9, "Did you forget to add a new AggCollisionShape type to this method?");
220 Выбор ветви — switch (ShapeType)
222   Ветка EAggCollisionShape::Sphere
223     Возвращает AddCollisionElemFrom_Helper(FromAggGeom.SphereElems, ElemIndex, AggGeom.SphereElems)
224   Ветка EAggCollisionShape::Box
225     Возвращает AddCollisionElemFrom_Helper(FromAggGeom.BoxElems, ElemIndex, AggGeom.BoxElems)
226   Ветка EAggCollisionShape::Sphyl
227     Возвращает AddCollisionElemFrom_Helper(FromAggGeom.SphylElems, ElemIndex, AggGeom.SphylElems)
228   Ветка EAggCollisionShape::Convex
229     Если (AddCollisionElemFrom_Helper(FromAggGeom.ConvexElems, ElemIndex, AggGeom.ConvexElems))
231       Вызывает AggGeom.ConvexElems.Last().ResetChaosConvexMesh()
232       Возвращает true
234     Возвращает false
235   Ветка EAggCollisionShape::TaperedCapsule
236     Возвращает AddCollisionElemFrom_Helper(FromAggGeom.TaperedCapsuleElems, ElemIndex, AggGeom.TaperedCapsuleElems)
237   Ветка EAggCollisionShape::LevelSet
238     Возвращает AddCollisionElemFrom_Helper(FromAggGeom.LevelSetElems, ElemIndex, AggGeom.LevelSetElems)
239   Ветка EAggCollisionShape::SkinnedLevelSet
240     Возвращает AddCollisionElemFrom_Helper(FromAggGeom.SkinnedLevelSetElems, ElemIndex, AggGeom.SkinnedLevelSetElems)
241   Ветка EAggCollisionShape::MLLevelSet
242     Возвращает AddCollisionElemFrom_Helper(FromAggGeom.MLLevelSetElems, ElemIndex, AggGeom.MLLevelSetElems)
243   Ветка EAggCollisionShape::SkinnedTriangleMesh
244     Возвращает AddCollisionElemFrom_Helper(FromAggGeom.SkinnedTriangleMeshElems, ElemIndex, AggGeom.SkinnedTriangleMeshElems)
245   Ветка default
246     Вызывает checkNoEntry()
248 Возвращает false
```

<a id="sym-1344099"></a>

## UBodySetup::GetCookInfo

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 251 · function

```
void UBodySetup::GetCookInfo(FCookBodySetupInfo & OutCookInfo,EPhysXMeshCookFlags InCookFlags) const
```

AST · строки 251–360

```
253 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UBodySetup::GetCookInfo)
255 Записывает в OutCookInfo.OuterDebugName значение GetOuter()->GetPathName()
256 Записывает в OutCookInfo.bConvexDeformableMesh значение false
259 Если (GetCollisionTraceFlag() != CTF_UseComplexAsSimple && AggGeom.ConvexElems.Num() > 0)
261   Записывает в OutCookInfo.bCookNonMirroredConvex значение bGenerateNonMirroredCollision
262   Записывает в OutCookInfo.bCookMirroredConvex значение bGenerateMirroredCollision
263   Цикл — for (int32 ElementIndex = 0; ElementIndex < AggGeom.ConvexElems.Num(); ElementIndex++)
265     Объявляет — const FKConvexElem& ConvexElem = AggGeom.ConvexElems[ElementIndex];
266     Объявляет — const int32 NumVertices = ConvexElem.VertexData.Num();
268     Объявляет — TArray<FVector>* NonMirroredConvexVertices = nullptr;
269     Объявляет — TArray<FVector>* MirroredConvexVertices = nullptr;
271     Если (bGenerateNonMirroredCollision)
273       Вызывает OutCookInfo.NonMirroredConvexVertices.AddDefaulted()
274       Записывает в NonMirroredConvexVertices значение &OutCookInfo.NonMirroredConvexVertices.Last()
275       Вызывает NonMirroredConvexVertices->AddUninitialized(NumVertices)
278     Если (bGenerateMirroredCollision)
280       Вызывает OutCookInfo.MirroredConvexVertices.AddDefaulted()
281       Записывает в MirroredConvexVertices значение &OutCookInfo.MirroredConvexVertices.Last()
282       Вызывает MirroredConvexVertices->AddUninitialized(NumVertices)
285     Объявляет — FTransform ConvexTransform = ConvexElem.GetTransform();
286     Если (!ConvexTransform.IsValid())
288       Вызывает UE_LOGF(LogPhysics, Warning, "UBodySetup::GetCookInfoConvex: [%ls] ConvexElem[%d] has invalid transform", *GetPathNameSafe(GetOuter()), ElementIndex)
289       Записывает в ConvexTransform значение FTransform::Identity
293     Цикл — for (int32 VertIdx = 0; VertIdx< NumVertices; VertIdx++)
295       Объявляет — FVector BodySpaceVert = ConvexTransform.TransformPosition(ConvexElem.VertexData[VertIdx]);
296       Если (NonMirroredConvexVertices)
298         Записывает в (*NonMirroredConvexVertices)[VertIdx] значение BodySpaceVert
301       Если (MirroredConvexVertices)
303         Записывает в (*MirroredConvexVertices)[VertIdx] значение BodySpaceVert * FVector(-1, 1, 1)
308     Записывает в OutCookInfo.ConvexCookFlags значение InCookFlags
309     Записывает в OutCookInfo.bConvexDeformableMesh значение GetOuter()->IsA(USplineMeshComponent::StaticClass())
312 Иначе
314   Записывает в OutCookInfo.bCookNonMirroredConvex значение false
315   Записывает в OutCookInfo.bCookMirroredConvex значение false
319 Объявляет — const bool bUsingAllTriData = bMeshCollideAll;
320 Записывает в OutCookInfo.bCookTriMesh значение false
321 Записывает в OutCookInfo.bTriMeshError значение false
323 Объявляет — UObject* CDPObj = GetOuter();
324 Объявляет — IInterface_CollisionDataProvider* CDP = Cast<IInterface_CollisionDataProvider>(CDPObj);
326 Если (GetCollisionTraceFlag() != CTF_UseSimpleAsComplex && CDP && CDP->ContainsPhysicsTriMeshData(bUsingAllTriData))
328   Записывает в OutCookInfo.bCookTriMesh значение CDP->GetPhysicsTriMeshData(&OutCookInfo.TriangleMeshDesc, bUsingAllTriData)
329   Объявляет — const FTriMeshCollisionData& TriangleMeshDesc = OutCookInfo.TriangleMeshDesc;
331   Если (OutCookInfo.bCookTriMesh)
335     Объявляет — const int32 NumIndices = TriangleMeshDesc.Indices.Num();
336     Объявляет — const int32 NumVerts = TriangleMeshDesc.Vertices.Num();
337     Если (NumIndices == 0 || NumVerts == 0 || TriangleMeshDesc.MaterialIndices.Num() > NumIndices)
339       Вызывает UE_LOGF(LogPhysics, Warning, "UBodySetup::GetCookInfo: Triangle data from '%ls' invalid (%d verts, %d indices).", *CDPObj->GetPathName(), NumVerts, NumIndices)
340       Записывает в OutCookInfo.bTriMeshError значение true
344     Объявляет — EPhysXMeshCookFlags CookFlags = InCookFlags;
345     Записывает в OutCookInfo.TriMeshCookFlags значение CookFlags
347     Записывает в OutCookInfo.bSupportFaceRemap значение bSupportUVsAndFaceRemap
348     Записывает в OutCookInfo.bSupportFaceRemapOnMeshBVH значение bSupportFaceRemapOnMeshBVH
349     Записывает в OutCookInfo.bSupportVertexRemap значение bSupportVertexRemap
351   Иначе
353     Вызывает UE_LOGF(LogPhysics, Warning, "UBodySetup::GetCookInfo: ContainsPhysicsTriMeshData returned true, but GetPhysicsTriMeshData returned false. This inconsistency should be fixed for asset '%ls'", *CDPObj->GetPathName())
357 Записывает в OutCookInfo.bSupportUVFromHitResults значение UPhysicsSettings::Get()->bSupportUVFromHitResults || bSupportUVsAndFaceRemap
```

<a id="sym-1344100"></a>

## FBodySetupUVInfo::FillFromTriMesh

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 362 · function

```
void FBodySetupUVInfo::FillFromTriMesh(const FTriMeshCollisionData & TriangleMeshDesc)
```

AST · строки 362–396

```
365 Объявляет — const int32 NumVerts = TriangleMeshDesc.Vertices.Num();
366 Объявляет — const int32 NumTris = TriangleMeshDesc.Indices.Num();
367 Вызывает IndexBuffer.Empty()
368 Вызывает IndexBuffer.AddUninitialized(NumTris * 3)
369 Цикл — for (int32 TriIdx = 0; TriIdx < TriangleMeshDesc.Indices.Num(); TriIdx++)
371   Записывает в IndexBuffer[TriIdx * 3 + 0] значение TriangleMeshDesc.Indices[TriIdx].v0
372   Записывает в IndexBuffer[TriIdx * 3 + 1] значение TriangleMeshDesc.Indices[TriIdx].v1
373   Записывает в IndexBuffer[TriIdx * 3 + 2] значение TriangleMeshDesc.Indices[TriIdx].v2
377 Вызывает VertPositions.Empty()
378 Вызывает VertPositions.AddUninitialized(NumVerts)
379 Цикл — for (int32 VertIdx = 0; VertIdx < TriangleMeshDesc.Vertices.Num(); VertIdx++)
381   Записывает в VertPositions[VertIdx] значение FVector3d(TriangleMeshDesc.Vertices[VertIdx])
385 Цикл — for (int32 UVIndex = 0; UVIndex < TriangleMeshDesc.UVs.Num(); UVIndex++)
387   Если (TriangleMeshDesc.UVs[UVIndex].Num() == NumVerts)
389     Вызывает VertUVs.Add(TriangleMeshDesc.UVs[UVIndex])
391   Иначе
393     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1344101"></a>

## UBodySetup::AddCollisionFrom

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 398 · function

```
void UBodySetup::AddCollisionFrom(class UBodySetup * FromSetup)
```

Передаёт управление AddCollisionFrom с аргументами FromSetup->AggGeom. Сам вызов записан как отдельная инструкция.

AST · строки 398–401

```
400 Вызывает AddCollisionFrom(FromSetup->AggGeom)
```

<a id="sym-1344102"></a>

## IsRuntime

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 403 · function

```
bool IsRuntime(const UBodySetup * BS)
```

AST · строки 403–408

```
405 Объявляет — UObject* OwningObject = BS->GetOuter();
406 Объявляет — UWorld* World = OwningObject ? OwningObject->GetWorld() : nullptr;
407 Возвращает World && World->IsGameWorld()
```

<a id="sym-1344103"></a>

## UBodySetup::GetCookedFormatData

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 412 · function

```
FByteBulkData * UBodySetup::GetCookedFormatData()
```

AST · строки 412–417

```
415 Объявляет — static FName PhysicsFormatName(FPlatformProperties::GetPhysicsFormat());
416 Возвращает GetCookedData(PhysicsFormatName)
```

<a id="sym-1344104"></a>

## UBodySetup::CreatePhysicsMeshes

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 419 · function

```
void UBodySetup::CreatePhysicsMeshes()
```

AST · строки 419–491

```
422 Если (bCreatedPhysicsMeshes)
424   Завершает вызов без значения
428 Если (bNeverNeedsCookedCollisionData)
430   Завершает вызов без значения
433 Вызывает SCOPE_CYCLE_COUNTER(STAT_CreatePhysicsMeshes)
435 Объявляет — bool bClearMeshes = true;
436 Объявляет — bool bSkipProcessFormatData = false;
439 Если (ChaosDerivedDataReader.IsValid())
441   Записывает в bClearMeshes значение !ProcessFormatData_Chaos(*ChaosDerivedDataReader.Get())
442   Вызывает ChaosDerivedDataReader.Reset()
443   Записывает в bSkipProcessFormatData значение true
446 Если (!bSkipProcessFormatData)
448   Если (FByteBulkData* FormatData = GetCookedFormatData())
450     Записывает в bClearMeshes значение !ProcessFormatData_Chaos(FormatData)
452   Иначе
454     Если (IsRuntime(this))
456       Записывает в bClearMeshes значение !RuntimeCookPhysics_Chaos()
463 Если ( GetLinkerUEVersion() < VER_UE4_FIXUP_BODYSETUP_INVALID_CONVEX_TRANSFORM )
465   Цикл — for (int32 i=0; i<AggGeom.ConvexElems.Num(); ++i)
467     Если ( AggGeom.ConvexElems[i].GetTransform().IsValid() == false )
469       Вызывает AggGeom.ConvexElems[i].SetTransform(FTransform::Identity)
479 Перебор — for(FKConvexElem& Convex : AggGeom.ConvexElems)
481   Вызывает Convex.ComputeChaosConvexIndices()
484 Если (bClearMeshes)
486   Вызывает ClearPhysicsMeshes()
489 Записывает в bCreatedPhysicsMeshes значение true
```

<a id="sym-1344105"></a>

## UBodySetup::CreatePhysicsMeshesAsync

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 493 · function

```
void UBodySetup::CreatePhysicsMeshesAsync(FOnAsyncPhysicsCookFinished OnAsyncPhysicsCookFinished)
```

AST · строки 493–513

```
495 Вызывает check(IsInGameThread())
498 Вызывает check(CurrentCookHelper == nullptr)
500 Объявляет — FAsyncCookHelper* NewCookHelper = new FAsyncCookHelper(this);
501 Если (NewCookHelper->HasWork())
503   Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady(FSimpleDelegateGraphTask::FDelegate::CreateRaw(NewCookHelper, &FAsyncCookHelper::CookAsync, /*FinishDelegate=*/FSimpleDelegateGraphTask::FDelegate::CreateUObject(this, &UBodySetup::FinishCreatePhysicsMeshesAsync, NewCookHelper, OnAsyncPhysicsCookFinished)), GET_STATID(STAT_PhysXCooking), nullptr, ENamedThreads::AnyThread)
506   Записывает в CurrentCookHelper значение NewCookHelper
508 Иначе
510   Операция — delete NewCookHelper
511   Вызывает FinishCreatePhysicsMeshesAsync(nullptr, OnAsyncPhysicsCookFinished)
```

<a id="sym-1344106"></a>

## UBodySetup::AbortPhysicsMeshAsyncCreation

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 515 · function

```
void UBodySetup::AbortPhysicsMeshAsyncCreation()
```

AST · строки 515–527

```
517 Вызывает check(IsInGameThread())
522 Если (CurrentCookHelper)
524   Вызывает CurrentCookHelper->CancelCookAsync()
525   Записывает в CurrentCookHelper значение nullptr
```

<a id="sym-1344107"></a>

## UBodySetup::FinishCreatePhysicsMeshesAsync

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 529 · function

```
void UBodySetup::FinishCreatePhysicsMeshesAsync(FAsyncCookHelper * AsyncPhysicsCookHelper,FOnAsyncPhysicsCookFinished OnAsyncPhysicsCookFinished)
```

AST · строки 529–562

```
531 Вызывает check(IsInGameThread())
534 Если (AsyncPhysicsCookHelper && AsyncPhysicsCookHelper->WasCanceled())
537   Вызывает check(CurrentCookHelper != AsyncPhysicsCookHelper)
538   Операция — delete AsyncPhysicsCookHelper
539   Завершает вызов без значения
544 Вызывает check(CurrentCookHelper == AsyncPhysicsCookHelper)
545 Записывает в CurrentCookHelper значение nullptr
547 Объявляет — bool bSuccess = AsyncPhysicsCookHelper != nullptr;
549 Если (AsyncPhysicsCookHelper)
551   Вызывает FinishCreatingPhysicsMeshes_Chaos(*AsyncPhysicsCookHelper)
553   Операция — delete AsyncPhysicsCookHelper
555 Иначе
557   Вызывает ClearPhysicsMeshes()
558   Записывает в bCreatedPhysicsMeshes значение true
561 Вызывает OnAsyncPhysicsCookFinished.ExecuteIfBound(bSuccess)
```

<a id="sym-1344108"></a>

## UBodySetup::ProcessFormatData_Chaos

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 564 · function

```
bool UBodySetup::ProcessFormatData_Chaos(FChaosDerivedDataReader<float,3> & Reader)
```

AST · строки 564–569

```
566 Вызывает FinishCreatingPhysicsMeshes_Chaos(Reader)
568 Возвращает true
```

<a id="sym-1344109"></a>

## UBodySetup::ProcessFormatData_Chaos

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 571 · function

```
bool UBodySetup::ProcessFormatData_Chaos(FByteBulkData * FormatData)
```

AST · строки 571–581

```
573 Если (FormatData->IsLocked())
576   Возвращает false
579 Объявляет — FChaosDerivedDataReader<float, 3> Reader(FormatData);
580 Возвращает ProcessFormatData_Chaos(Reader)
```

<a id="sym-1344110"></a>

## UBodySetup::RuntimeCookPhysics_Chaos

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 583 · function

```
bool UBodySetup::RuntimeCookPhysics_Chaos()
```

AST · строки 583–591

```
585 Объявляет — Chaos::FCookHelper Cooker(this);
586 Вызывает Cooker.Cook()
587 Вызывает FinishCreatingPhysicsMeshes_Chaos(Cooker)
589 Возвращает true
```

<a id="sym-1344111"></a>

## UBodySetup::FinishCreatingPhysicsMeshes_Chaos

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 593 · function

```
void UBodySetup::FinishCreatingPhysicsMeshes_Chaos(FChaosDerivedDataReader<float,3> & InReader)
```

Передаёт управление FinishCreatingPhysicsMeshes_Chaos с аргументами InReader.ConvexGeometries, InReader.TriMeshGeometries, InReader.UVInfo, InReader.FaceRemap. Сам вызов записан как отдельная инструкция.

AST · строки 593–596

```
595 Вызывает FinishCreatingPhysicsMeshes_Chaos(InReader.ConvexGeometries, InReader.TriMeshGeometries, InReader.UVInfo, InReader.FaceRemap)
```

<a id="sym-1344112"></a>

## UBodySetup::FinishCreatingPhysicsMeshes_Chaos

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 598 · function

```
void UBodySetup::FinishCreatingPhysicsMeshes_Chaos(Chaos::FCookHelper & InHelper)
```

AST · строки 598–619

```
600 Объявляет — TArray<Chaos::FConvexPtr> SimpleImplicits;
601 Объявляет — TArray<Chaos::FTriangleMeshImplicitObjectPtr> ComplexImplicits;
605 Перебор — for(Chaos::FImplicitObjectPtr& Simple : InHelper.SimpleImplicits)
607   Вызывает SimpleImplicits.Add( Chaos::FConvexPtr(Simple->GetObject<Chaos::FConvex>()))
610 Перебор — for(Chaos::FTriangleMeshImplicitObjectPtr& Complex : InHelper.ComplexImplicits)
612   Вызывает ComplexImplicits.Add( Chaos::FTriangleMeshImplicitObjectPtr(Complex->GetObject<Chaos::FTriangleMeshImplicitObject>()))
615 Вызывает InHelper.SimpleImplicits.Reset()
616 Вызывает InHelper.ComplexImplicits.Reset()
618 Вызывает FinishCreatingPhysicsMeshes_Chaos(SimpleImplicits, ComplexImplicits, InHelper.UVInfo, InHelper.FaceRemap)
```

<a id="sym-1344113"></a>

## UBodySetup::FinishCreatingPhysicsMeshes_Chaos

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 621 · function

```
void UBodySetup::FinishCreatingPhysicsMeshes_Chaos(TArray<Chaos::FConvexPtr> & ConvexImplicits,TArray<Chaos::FTriangleMeshImplicitObjectPtr> & TrimeshImplicits,FBodySetupUVInfo & InUvInfo,TArray<int32> & InFaceRemap)
```

AST · строки 621–684

```
623 Вызывает ClearPhysicsMeshes()
625 Объявляет — const FString FullName = GetFullName();
626 Если (GetCollisionTraceFlag() != CTF_UseComplexAsSimple)
628   Цикл — for(int32 ElementIndex = 0; ElementIndex < AggGeom.ConvexElems.Num(); ElementIndex++)
630     Объявляет — FKConvexElem& ConvexElem = AggGeom.ConvexElems[ElementIndex];
632     Если (CHAOS_ENSURE((ElementIndex < ConvexImplicits.Num()) && ConvexImplicits[ElementIndex]->IsValidGeometry()))
636       Вызывает ConvexElem.SetConvexMeshObject(MoveTemp(ConvexImplicits[ElementIndex]), FKConvexElem::EConvexDataUpdateMethod::UpdateConvexDataOnlyIfMissing)
638       Ветка препроцессора — #if TRACK_CHAOS_GEOMETRY
639         Вызывает ConvexElem.GetChaosConvexMesh()->Track(Chaos::MakeSerializable(ConvexElem.GetChaosConvexMesh()), FullName)
642       Если (ConvexElem.GetChaosConvexMesh()->IsPerformanceWarning())
644         Объявляет — const FString& PerformanceString = ConvexElem.GetChaosConvexMesh()->PerformanceWarningAndSimplifaction();
645         Вызывает CHAOS_LOG(LogPhysics, Warning, TEXT("TConvex Name:%s, Element [%d], %s"), *FullName, ElementIndex, *PerformanceString)
648     Иначе
650       Если (ElementIndex >= ConvexImplicits.Num())
652         Вызывает CHAOS_LOG(LogPhysics, Warning, TEXT("InReader.ConvexImplicitObjects.Num() [%d], AggGeom.ConvexElems.Num() [%d]"), ConvexImplicits.Num(), AggGeom.ConvexElems.Num())
655       Вызывает UE_LOGF(LogPhysics, Warning, "TConvex Name:%ls, Element [%d] has no Geometry", *FullName, ElementIndex)
658   Вызывает ConvexImplicits.Reset()
661 Записывает в TriMeshGeometries значение MoveTemp(TrimeshImplicits)
662 Записывает в UVInfo значение MoveTemp(InUvInfo)
663 Записывает в FaceRemap значение MoveTemp(InFaceRemap)
664 Ветка препроцессора — #if TRACK_CHAOS_GEOMETRY
665   Перебор — for(auto& TriMesh : TriMeshGeometries)
667     Вызывает TriMesh->Track(Chaos::MakeSerializable(TriMesh), FullName)
672 Перебор — for(auto& TriMesh : TriMeshGeometries)
674   Вызывает TriMesh->SetDoCollide(false)
678 Если (!GIsEditor && !bSharedCookedData)
680   Вызывает CookedFormatData.FlushData()
683 Записывает в bCreatedPhysicsMeshes значение true
```

<a id="sym-1344114"></a>

## UBodySetup::ClearPhysicsMeshes

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 687 · function

```
void UBodySetup::ClearPhysicsMeshes()
```

AST · строки 687–700

```
689 Цикл — for (int32 i = 0; i < AggGeom.ConvexElems.Num(); i++)
691   Объявляет — FKConvexElem* ConvexElem = &(AggGeom.ConvexElems[i]);
692   Вызывает ConvexElem->ResetChaosConvexMesh()
694 Вызывает TriMeshGeometries.Reset()
696 Записывает в bCreatedPhysicsMeshes значение false
699 Вызывает AggGeom.FreeRenderInfo()
```

<a id="sym-1344115"></a>

## UBodySetup::AddShapesToRigidActor_AssumesLocked

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 705 · function

```
void UBodySetup::AddShapesToRigidActor_AssumesLocked(FBodyInstance * OwningInstance,FVector & Scale3D,UPhysicalMaterial * SimpleMaterial,TArray<UPhysicalMaterial * > & ComplexMaterials,TArray<FPhysicalMaterialMaskParams> & ComplexMaterialMasks,const FBodyCollisionData & BodyCollisionData,const FTransform & RelativeTM,TArray<FPhysicsShapeHandle> * NewShapes)
```

AST · строки 705–748

```
715 Вызывает SCOPE_CYCLE_COUNTER(STAT_AddShapesToActor)
717 Вызывает check(OwningInstance)
720 Вызывает CreatePhysicsMeshes()
725 Если (Scale3D.IsNearlyZero())
728   Записывает в Scale3D значение FVector(0.1f)
731 Объявляет — FGeometryAddParams AddParams;
732 Записывает в AddParams.bDoubleSided значение bDoubleSidedGeometry
733 Записывает в AddParams.CollisionData значение BodyCollisionData
734 Записывает в AddParams.CollisionTraceType значение GetCollisionTraceFlag()
735 Записывает в AddParams.Scale значение Scale3D
736 Записывает в AddParams.SimpleMaterial значение SimpleMaterial
737 Записывает в AddParams.ComplexMaterials значение TArrayView<UPhysicalMaterial*>(ComplexMaterials)
738 Записывает в AddParams.ComplexMaterialMasks значение TArrayView<FPhysicalMaterialMaskParams>(ComplexMaterialMasks)
739 Записывает в AddParams.LocalTransform значение RelativeTM
740 Записывает в AddParams.WorldTransform значение OwningInstance->GetUnrealWorldTransform()
741 Записывает в AddParams.Geometry значение &AggGeom
742 Записывает в AddParams.TriMeshGeometries значение MakeArrayView(TriMeshGeometries)
745 Вызывает SCOPE_CYCLE_COUNTER(STAT_AddGeomToSolver)
746 Вызывает FPhysicsInterface::AddGeometry(OwningInstance->GetPhysicsActor(), AddParams, NewShapes)
```

<a id="sym-1344116"></a>

## UBodySetup::RemoveSimpleCollision

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 750 · function

```
void UBodySetup::RemoveSimpleCollision()
```

AST · строки 750–754

```
752 Вызывает InvalidatePhysicsData()
753 Вызывает AggGeom.EmptyElements()
```

<a id="sym-1344117"></a>

## UBodySetup::RescaleSimpleCollision

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 756 · function

```
void UBodySetup::RescaleSimpleCollision(FVector BuildScale)
```

AST · строки 756–814

```
758 Если ( FVector(BuildScale3D) != BuildScale )
761   Объявляет — const FVector ScaleMultiplier3D = (BuildScale / FVector(BuildScale3D));
763   Цикл — for (int32 i = 0; i < AggGeom.ConvexElems.Num(); i++)
765     Объявляет — FKConvexElem* ConvexElem = &(AggGeom.ConvexElems[i]);
767     Объявляет — FTransform ConvexTrans = ConvexElem->GetTransform();
768     Объявляет — FVector ConvexLoc = ConvexTrans.GetLocation();
769     Обновляет ConvexLoc операцией *= с ScaleMultiplier3D
770     Вызывает ConvexTrans.SetLocation(ConvexLoc)
771     Вызывает ConvexElem->SetTransform(ConvexTrans)
773     Объявляет — TArray<FVector>& Vertices = ConvexElem->VertexData;
774     Цикл — for (int32 VertIndex = 0; VertIndex < Vertices.Num(); ++VertIndex)
776       Обновляет Vertices[VertIndex] операцией *= с ScaleMultiplier3D
779     Вызывает ConvexElem->UpdateElemBox()
783   Объявляет — const float ScaleMultiplier = ScaleMultiplier3D.GetMax();
785   Цикл — for (int32 i = 0; i < AggGeom.SphereElems.Num(); i++)
787     Объявляет — FKSphereElem* SphereElem = &(AggGeom.SphereElems[i]);
789     Обновляет SphereElem->Center операцией *= с ScaleMultiplier3D
790     Обновляет SphereElem->Radius операцией *= с ScaleMultiplier
793   Цикл — for (int32 i = 0; i < AggGeom.BoxElems.Num(); i++)
795     Объявляет — FKBoxElem* BoxElem = &(AggGeom.BoxElems[i]);
797     Обновляет BoxElem->Center операцией *= с ScaleMultiplier3D
798     Обновляет BoxElem->X операцией *= с ScaleMultiplier3D.X
799     Обновляет BoxElem->Y операцией *= с ScaleMultiplier3D.Y
800     Обновляет BoxElem->Z операцией *= с ScaleMultiplier3D.Z
803   Цикл — for (int32 i = 0; i < AggGeom.SphylElems.Num(); i++)
805     Объявляет — FKSphylElem* SphylElem = &(AggGeom.SphylElems[i]);
807     Обновляет SphylElem->Center операцией *= с ScaleMultiplier3D
808     Обновляет SphylElem->Radius операцией *= с ScaleMultiplier
809     Обновляет SphylElem->Length операцией *= с ScaleMultiplier
812   Записывает в BuildScale3D значение BuildScale
```

<a id="sym-1344118"></a>

## UBodySetup::InvalidatePhysicsData

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 816 · function

```
void UBodySetup::InvalidatePhysicsData()
```

AST · строки 816–827

```
818 Вызывает ClearPhysicsMeshes()
822 Записывает в BodySetupGuid значение FGuid::NewGuid()
823 Если (!bSharedCookedData)
825   Вызывает CookedFormatData.FlushData()
```

<a id="sym-1344119"></a>

## UBodySetup::BeginDestroy

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 829 · function

```
void UBodySetup::BeginDestroy()
```

AST · строки 829–834

```
831 Вызывает Super::BeginDestroy()
833 Вызывает AggGeom.FreeRenderInfo()
```

<a id="sym-1344120"></a>

## UBodySetup::FinishDestroy

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 836 · function

```
void UBodySetup::FinishDestroy()
```

AST · строки 836–840

```
838 Вызывает ClearPhysicsMeshes()
839 Вызывает Super::FinishDestroy()
```

<a id="sym-1344121"></a>

## UBodySetup::Serialize

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 845 · function

```
void UBodySetup::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 845–1016

```
847 Вызывает Super::Serialize(Ar)
848 Вызывает Ar.UsingCustomVersion(FExternalPhysicsCustomObjectVersion::GUID)
849 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
850 Вызывает Ar.UsingCustomVersion(FFortniteReleaseBranchCustomObjectVersion::GUID)
853 Операция — Ar << BodySetupGuid
856 Если (Ar.IsLoading() && !BodySetupGuid.IsValid())
858   Вызывает MarkPackageDirty()
859   Объявляет — FString PathName = GetPathName();
860   Вызывает UE_LOGF(LogPhysics, Log, "FIX GUID FOR: %ls", *PathName)
867   Записывает в BodySetupGuid значение FGuid::NewDeterministicGuid(PathName)
870 Объявляет — bool bCooked = Ar.IsCooking();
871 Операция — Ar << bCooked
873 Объявляет — bool bDuplicating = (Ar.GetPortFlags() & PPF_Duplicate) != 0;
875 Если (bCooked)
877   Ветка препроцессора — #if WITH_EDITOR
878     Если (Ar.IsCooking())
881       Записывает в bHasCookedCollisionData значение true
882       Объявляет — FName Format = Ar.CookingTarget()->GetPhysicsFormat(this);
883       Записывает в bHasCookedCollisionData значение GetCookedData(Format) != NULL
885       Объявляет — TArray<FName> ActualFormatsToSave;
886       Вызывает ActualFormatsToSave.Add(Format)
888       Вызывает FArchive_Serialize_BitfieldBool(Ar, bHasCookedCollisionData)
890       Вызывает CookedFormatData.Serialize(Ar, this, &ActualFormatsToSave, !bSharedCookedData)
892       Ветка препроцессора — #if VERIFY_COOKED_PHYS_DATA
894         Если (GetCollisionTraceFlag() != CTF_UseComplexAsSimple)
896           Объявляет — UObject* Outer = GetOuter();
898           Перебор — for(TPair<FName, FByteBulkData*>& TestFormat : UseCookedFormatData->Formats)
900             Объявляет — FByteBulkData* BulkData = TestFormat.Value;
901             Если (BulkData && BulkData->GetBulkDataSize() > 0)
903               Объявляет — FPhysXCookingDataReader PhysDataReader(*BulkData, &UVInfo);
905               Если (PhysDataReader.ConvexMeshes.Num() != AggGeom.ConvexElems.Num() || PhysDataReader.TriMeshes.Num() != TriMeshes.Num())
908                 Вызывает UE_LOGF(LogPhysics, Warning, "Body setup cooked data for component %ls does not match uncooked geo. Convex: %d, %d, Trimesh: %d, %d", Outer ? *Outer->GetName() : TEXT("None"), AggGeom.ConvexElems.Num(), PhysDataReader.ConvexMeshes.Num(), TriMeshes.Num(), PhysDataReader.TriMeshes.Num())
915     Фрагмент с неоднозначным синтаксисом — else
918   Если (Ar.UEVer() >= VER_UE4_STORE_HASCOOKEDDATA_FOR_BODYSETUP)
926     Объявляет — bool bTemp = bHasCookedCollisionData;
927     Операция — Ar << bTemp
928     Записывает в bHasCookedCollisionData значение bTemp
930   Вызывает CookedFormatData.Serialize(Ar, this)
934 Ветка препроцессора — #if WITH_EDITOR
935   Вызывает AggGeom.FixupDeprecated( Ar )
938 Ветка препроцессора — #if WITH_EDITOR
940   Если (Ar.IsLoading())
942     Объявляет — const bool bForceIndexRebuild = Ar.CustomVer(FExternalPhysicsCustomObjectVersion::GUID) < FExternalPhysicsCustomObjectVersion::ForceRebuildBodySetupIndices;
943     Перебор — for (FKConvexElem& Convex : AggGeom.ConvexElems)
946       Если (bForceIndexRebuild)
948         Вызывает Convex.IndexData.Reset()
952       Вызывает Convex.ComputeChaosConvexIndices()
959 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::LevelsetSerializationSupportForBodySetup && Ar.CustomVer(FFortniteReleaseBranchCustomObjectVersion::GUID) < FFortniteReleaseBranchCustomObjectVersion::DisableLevelset_v14_10)
962   Объявляет — using namespace Chaos;
964   Объявляет — TArray<Chaos::FImplicitObjectPtr> ChaosImplicitObjects;
965   Объявляет — FChaosArchive ChaosAr(Ar);
967   Объявляет — int32 NumImplicits = 0;
969   Если (Ar.IsLoading())
971     Вызывает ChaosImplicitObjects.Reset()
973     Операция — Ar << NumImplicits
975     Цикл — for (int i = 0; i < NumImplicits; i++)
977       Если (FImplicitObject* ImplicitObject = FImplicitObject::SerializationFactory(ChaosAr, nullptr))
979         Вызывает ImplicitObject->Serialize(Ar)
980         Вызывает ChaosImplicitObjects.Add(Chaos::FImplicitObjectPtr(ImplicitObject))
1008 Если (bCooked && Ar.IsLoading())
1011   Если (FByteBulkData* FormatData = GetCookedFormatData())
1013     Записывает в ChaosDerivedDataReader значение MakeUnique<FChaosDerivedDataReader<float, 3>>(FormatData)
```

<a id="sym-1344122"></a>

## UBodySetup::PostLoad

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 1018 · function

```
void UBodySetup::PostLoad()
```

AST · строки 1018–1092

```
1020 Вызывает LLM_SCOPE(ELLMTag::Physics)
1021 Вызывает Super::PostLoad()
1025 Объявляет — UObject* Outer = GetOuter();
1026 Если (Outer)
1028   Вызывает Outer->ConditionalPostLoad()
1031 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1032   Если ( GetLinkerUEVersion() < VER_UE4_BUILD_SCALE_VECTOR )
1034     Записывает в BuildScale3D значение FVector(BuildScale_DEPRECATED)
1038 Вызывает DefaultInstance.FixupData(this)
1040 Если ( GetLinkerUEVersion() < VER_UE4_REFACTOR_PHYSICS_BLENDING )
1042   Если ( bAlwaysFullAnimWeight_DEPRECATED )
1044     Записывает в PhysicsType значение PhysType_Simulated
1046   Иначе
1046     Если ( DefaultInstance.bSimulatePhysics == false )
1048       Записывает в PhysicsType значение PhysType_Kinematic
1050     Иначе
1052       Записывает в PhysicsType значение PhysType_Default
1056 Если ( GetLinkerUEVersion() < VER_UE4_BODYSETUP_COLLISION_CONVERSION )
1058   Если ( DefaultInstance.GetCollisionEnabled() == ECollisionEnabled::NoCollision )
1060     Записывает в CollisionReponse значение EBodyCollisionResponse::BodyCollision_Disabled
1064 Ветка препроцессора — #if WITH_EDITOR
1068   Объявляет — UStaticMesh* StaticMesh = Cast<UStaticMesh>(GetOuter());
1069   Если (StaticMesh && StaticMesh->IsCompiling())
1071     Завершает вызов без значения
1076 Объявляет — ITargetPlatformManagerModule* TPM = GetTargetPlatformManager();
1077 Если (TPM)
1079   Объявляет — const TArray<ITargetPlatform*>& Platforms = TPM->GetActiveTargetPlatforms();
1081   Цикл — for (int32 Index = 0; Index < Platforms.Num(); Index++)
1083     Вызывает GetCookedData(Platforms[Index]->GetPhysicsFormat(this))
1088 Если (GEnableDeferredPhysicsCreation == false)
1090   Вызывает CreatePhysicsMeshes()
```

<a id="sym-1344123"></a>

## UBodySetup::UpdateTriMeshVertices

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 1094 · function

```
void UBodySetup::UpdateTriMeshVertices(const TArray<FVector> & NewPositions)
```

AST · строки 1094–1099

```
1096 Вызывает SCOPE_CYCLE_COUNTER(STAT_UpdateTriMeshVertices)
1098 Вызывает ensure(false)
```

<a id="sym-1344124"></a>

## GetClosestPointAndNormalImpl

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 1102 · function

```
float GetClosestPointAndNormalImpl(const UBodySetup * BodySetup,const FVector & WorldPosition,const FTransform & LocalToWorld,FVector * ClosestWorldPosition,FVector * FeatureNormal)
```

AST · строки 1102–1202

```
1104 Объявляет — float ClosestDist = FLT_MAX;
1105 Объявляет — FVector TmpPosition, TmpNormal;
1106 Объявляет — int32 NumShapeTested = 0;
1109 Перебор — for (const FKSphereElem& SphereElem : BodySetup->AggGeom.SphereElems)
1111   Операция — NumShapeTested++
1112   Если (bPositionAndNormal)
1114     Объявляет — const float Dist = SphereElem.GetClosestPointAndNormal(WorldPosition, LocalToWorld, TmpPosition, TmpNormal);
1116     Если (Dist < ClosestDist)
1118       Записывает в *ClosestWorldPosition значение TmpPosition
1119       Записывает в *FeatureNormal значение TmpNormal
1120       Записывает в ClosestDist значение Dist
1123   Иначе
1125     Объявляет — const float Dist = SphereElem.GetShortestDistanceToPoint(WorldPosition, LocalToWorld);
1126     Записывает в ClosestDist значение Dist < ClosestDist ? Dist : ClosestDist
1130 Перебор — for (const FKSphylElem& SphylElem : BodySetup->AggGeom.SphylElems)
1132   Операция — NumShapeTested++
1133   Если (bPositionAndNormal)
1135     Объявляет — const float Dist = SphylElem.GetClosestPointAndNormal(WorldPosition, LocalToWorld, TmpPosition, TmpNormal);
1137     Если (Dist < ClosestDist)
1139       Записывает в *ClosestWorldPosition значение TmpPosition
1140       Записывает в *FeatureNormal значение TmpNormal
1141       Записывает в ClosestDist значение Dist
1144   Иначе
1146     Объявляет — const float Dist = SphylElem.GetShortestDistanceToPoint(WorldPosition, LocalToWorld);
1147     Записывает в ClosestDist значение Dist < ClosestDist ? Dist : ClosestDist
1151 Перебор — for (const FKBoxElem& BoxElem : BodySetup->AggGeom.BoxElems)
1153   Операция — NumShapeTested++
1154   Если (bPositionAndNormal)
1156     Объявляет — const float Dist = BoxElem.GetClosestPointAndNormal(WorldPosition, LocalToWorld, TmpPosition, TmpNormal);
1158     Если (Dist < ClosestDist)
1160       Записывает в *ClosestWorldPosition значение TmpPosition
1161       Записывает в *FeatureNormal значение TmpNormal
1162       Записывает в ClosestDist значение Dist
1165   Иначе
1167     Объявляет — const float Dist = BoxElem.GetShortestDistanceToPoint(WorldPosition, LocalToWorld);
1168     Записывает в ClosestDist значение Dist < ClosestDist ? Dist : ClosestDist
1172 Если (bUseConvexShapes)
1174   Операция — NumShapeTested++
1175   Перебор — for (const FKConvexElem& ConvexElem : BodySetup->AggGeom.ConvexElems)
1177     Если (bPositionAndNormal)
1179       Объявляет — const float Dist = ConvexElem.GetClosestPointAndNormal(WorldPosition, LocalToWorld, TmpPosition, TmpNormal);
1181       Если (Dist < ClosestDist)
1183         Записывает в *ClosestWorldPosition значение TmpPosition
1184         Записывает в *FeatureNormal значение TmpNormal
1185         Записывает в ClosestDist значение Dist
1188     Иначе
1190       Объявляет — const float Dist = ConvexElem.GetShortestDistanceToPoint(WorldPosition, LocalToWorld);
1191       Записывает в ClosestDist значение Dist < ClosestDist ? Dist : ClosestDist
1196 Если (NumShapeTested > 0 && ClosestDist == FLT_MAX)
1198   Вызывает UE_LOGF(LogPhysics, Warning, "GetClosestPointAndNormalImpl ClosestDist for BodySetup %ls is coming back as FLT_MAX. WorldPosition = %ls, LocalToWorld = %ls", *BodySetup->GetFullName(), *WorldPosition.ToString(), *LocalToWorld.ToHumanReadableString())
1201 Возвращает ClosestDist
```

<a id="sym-1344125"></a>

## UBodySetup::GetShortestDistanceToPoint

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 1204 · function

```
float UBodySetup::GetShortestDistanceToPoint(const FVector & WorldPosition,const FTransform & LocalToWorld,bool bUseConvexShapes) const
```

AST · строки 1204–1214

```
1206 Если (bUseConvexShapes)
1208   Возвращает GetClosestPointAndNormalImpl<false, true>(this, WorldPosition, LocalToWorld, nullptr, nullptr)
1210 Иначе
1212   Возвращает GetClosestPointAndNormalImpl<false, false>(this, WorldPosition, LocalToWorld, nullptr, nullptr)
```

<a id="sym-1344126"></a>

## UBodySetup::GetClosestPointAndNormal

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 1216 · function

```
float UBodySetup::GetClosestPointAndNormal(const FVector & WorldPosition,const FTransform & LocalToWorld,FVector & ClosestWorldPosition,FVector & FeatureNormal,bool bUseConvexShapes) const
```

AST · строки 1216–1226

```
1218 Если (bUseConvexShapes)
1220   Возвращает GetClosestPointAndNormalImpl<true, true>(this, WorldPosition, LocalToWorld, &ClosestWorldPosition, &FeatureNormal)
1222 Иначе
1224   Возвращает GetClosestPointAndNormalImpl<true, false>(this, WorldPosition, LocalToWorld, &ClosestWorldPosition, &FeatureNormal)
```

<a id="sym-1344127"></a>

## UBodySetup::BeginCacheForCookedPlatformData

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 1229 · function

```
void UBodySetup::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

AST · строки 1229–1231

```
1230 Пустое тело функции.
```

<a id="sym-1344128"></a>

## UBodySetup::IsCachedCookedPlatformDataLoaded

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 1233 · function

```
bool UBodySetup::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

AST · строки 1233–1260

```
1235 Если (IInterface_CollisionDataProvider* CDP = Cast<IInterface_CollisionDataProvider>(GetOuter()))
1237   Объявляет — bool bInUseAllTriData = true;
1238   Если (!CDP->PollAsyncPhysicsTriMeshData(bInUseAllTriData))
1240     Возвращает false
1243 Объявляет — FBodySetupTryCookResult CookResult = TryGetCookedData(TargetPlatform->GetPhysicsFormat(this));
1245 Если (CookResult.CookResult == EBodySetupCookResult::FailedToLock)
1247   Вызывает UE_LOGF(LogPhysics, Warning, "Multiple writes to BodySetup bulk data detected during cook for setup: %ls", *GetPathName())
1248   Возвращает false
1250 Если (CookResult.CookResult == EBodySetupCookResult::DataFormatProviderUnavailable)
1252   Вызывает UE_LOGF(LogPhysics, Error, "This BodySetup is on a skeletal component, and is supposed to copy its FormatContainer from the body setup of its SkeletalMesh asset. But that Body setup is no longer available. %ls", *GetPathName())
1256   Возвращает true
1259 Возвращает true
```

<a id="sym-1344129"></a>

## UBodySetup::ClearCachedCookedPlatformData

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 1262 · function

```
void UBodySetup::ClearCachedCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

AST · строки 1262–1265

```
1263 Пустое тело функции.
```

<a id="sym-1344130"></a>

## UBodySetup::CalcUVAtLocation

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 1268 · function

```
bool UBodySetup::CalcUVAtLocation(const FVector & BodySpaceLocation,int32 FaceIndex,int32 UVChannel,FVector2D & UV) const
```

AST · строки 1268–1296

```
1270 Объявляет — bool bSuccess = false;
1272 Если (UVInfo.VertUVs.IsValidIndex(UVChannel) && UVInfo.IndexBuffer.IsValidIndex(FaceIndex * 3 + 2))
1274   Объявляет — int32 Index0 = UVInfo.IndexBuffer[FaceIndex * 3 + 0];
1275   Объявляет — int32 Index1 = UVInfo.IndexBuffer[FaceIndex * 3 + 1];
1276   Объявляет — int32 Index2 = UVInfo.IndexBuffer[FaceIndex * 3 + 2];
1278   Объявляет — FVector Pos0 = UVInfo.VertPositions[Index0];
1279   Объявляет — FVector Pos1 = UVInfo.VertPositions[Index1];
1280   Объявляет — FVector Pos2 = UVInfo.VertPositions[Index2];
1282   Объявляет — FVector2D UV0 = UVInfo.VertUVs[UVChannel][Index0];
1283   Объявляет — FVector2D UV1 = UVInfo.VertUVs[UVChannel][Index1];
1284   Объявляет — FVector2D UV2 = UVInfo.VertUVs[UVChannel][Index2];
1288   Объявляет — FVector BaryCoords = FMath::ComputeBaryCentric2D(BodySpaceLocation, Pos0, Pos1, Pos2);
1290   Записывает в UV значение (BaryCoords.X * UV0) + (BaryCoords.Y * UV1) + (BaryCoords.Z * UV2)
1292   Записывает в bSuccess значение true
1295 Возвращает bSuccess
```

<a id="sym-1344131"></a>

## ShouldSkipDDC

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 1300 · function

```
bool ShouldSkipDDC(UBodySetup * InSetup,FString & OutReason)
```

AST · строки 1300–1358

```
1305 Объявляет — const int32 SkipDDCThreshold = CVarBodySetupSkipDDCThreshold.GetValueOnAnyThread();
1306 Если (SkipDDCThreshold > 0)
1308   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ShouldSkipDDC)
1320   Если (InSetup->GetCollisionTraceFlag() != CTF_UseComplexAsSimple && InSetup->AggGeom.ConvexElems.Num() > 0)
1322     Объявляет — int32 VerticeCount = 0;
1323     Перебор — for (const FKConvexElem& ConvexElem : InSetup->AggGeom.ConvexElems)
1325       Обновляет VerticeCount операцией += с ConvexElem.VertexData.Num()
1328     Если (VerticeCount >= SkipDDCThreshold)
1330       Записывает в OutReason значение FString::Printf(TEXT("AggGeom Vertice Count %d"), VerticeCount)
1331       Возвращает false
1335   Если (InSetup->GetCollisionTraceFlag() != CTF_UseSimpleAsComplex)
1337     Объявляет — UObject* CDPObj = InSetup->GetOuter();
1338     Объявляет — IInterface_CollisionDataProvider* CDP = Cast<IInterface_CollisionDataProvider>(CDPObj);
1340     Если (CDP && CDP->ContainsPhysicsTriMeshData(InSetup->bMeshCollideAll))
1342       Объявляет — FTriMeshCollisionDataEstimates Estimates;
1343       Если (CDP->GetTriMeshSizeEstimates(Estimates, InSetup->bMeshCollideAll) && Estimates.VerticeCount >= SkipDDCThreshold)
1345         Записывает в OutReason значение FString::Printf(TEXT("CDP Vertice Count %lld"), Estimates.VerticeCount)
1346         Возвращает false
1352   Возвращает true
1354 Иначе
1356   Возвращает false
```

<a id="sym-1344132"></a>

## UE_TRACE_EVENT_BEGIN

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 1360 · function

```
UE_TRACE_EVENT_BEGIN(Cpu,BodySetupDDCFetch,NoSync)
```

Границы Ctags с фрагментами · строки 1360–1419

```
1366 Объявляет — TArray<uint8> OutData;
1367 Вызывает check(InBuilder)
1369 Если (InBuilder->CanBuild())
1371   Фрагмент с неоднозначным синтаксисом — COOK_STAT(FCookStats::FScopedStatsCounter Timer = BodySetupCookStats::UsageStats.TimeSyncWork())
1371   Операция — ;
1374   Объявляет — bool bSkipDDC = false;
1376   Объявляет — bool bDataWasBuilt = false;
1377   Объявляет — bool bDDCHit = false;
1379   Объявляет — FString FetchReason;
1380   Если (!bSkipDDC && !ShouldSkipDDC(InSetup, FetchReason))
1382     Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
1383       Операция — UE_TRACE_LOG_SCOPED_T(Cpu, BodySetupDDCFetch, CpuChannel) << BodySetupDDCFetch.FetchReason(*FetchReason)
1387     Объявляет — FChaosDerivedDataCooker* ReleasedBuilder = InBuilder.Release();
1388     Записывает в bDDCHit значение GetDerivedDataCacheRef().GetSynchronous(ReleasedBuilder, OutData, &bDataWasBuilt)
1391     Вызывает COOK_STAT(Timer.AddHitOrMiss(!bDDCHit || bDataWasBuilt ? FCookStats::CallStats::EHitOrMiss::Miss : FCookStats::CallStats::EHitOrMiss::Hit, OutData.Num()))
1393   Иначе
1395     Записывает в bDataWasBuilt значение true
1396     Вызывает InBuilder->Build(OutData)
1397     Вызывает COOK_STAT(Timer.TrackCyclesOnly())
1401 Если (OutData.Num())
1403   Если (OutResult->IsLocked())
1405     Возвращает UBodySetup::EBodySetupCookResult::FailedToLock
1408   Вызывает OutResult->Lock(LOCK_READ_WRITE)
1409   Вызывает FMemory::Memcpy(OutResult->Realloc(OutData.Num()), OutData.GetData(), OutData.Num())
1410   Вызывает OutResult->Unlock()
1412 Иначе
1412   Если (!bInIsRuntime)
1414     Вызывает UE_LOGF(LogPhysics, Warning, "Attempt to build physics data for %ls when we are unable to.", *InSetup->GetPathName())
1415     Возвращает UBodySetup::EBodySetupCookResult::FailedToCook
1418 Возвращает UBodySetup::EBodySetupCookResult::NoError
```

<a id="sym-1344133"></a>

## UBodySetup::GetCookedData

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 1423 · function

```
FByteBulkData * UBodySetup::GetCookedData(FName Format)
```

AST · строки 1423–1433

```
1425 Объявляет — UBodySetup::FBodySetupTryCookResult CookResult = TryGetCookedData(Format);
1430 Вызывает check(CookResult.CookResult != EBodySetupCookResult::FailedToLock)
1432 Возвращает CookResult.Data
```

<a id="sym-1344134"></a>

## UBodySetup::TryGetCookedData

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 1435 · function

```
UBodySetup::FBodySetupTryCookResult UBodySetup::TryGetCookedData(FName Format)
```

AST · строки 1435–1545

```
1437 Объявляет — EBodySetupCookResult CookDataResult = EBodySetupCookResult::NoError;
1439 Если (IsTemplate())
1441   Возвращает { nullptr, CookDataResult }
1445 Если (bNeverNeedsCookedCollisionData)
1447   Возвращает { nullptr, CookDataResult }
1450 Объявляет — IInterface_CollisionDataProvider* CDP = Cast<IInterface_CollisionDataProvider>(GetOuter());
1454 Если ((AggGeom.ConvexElems.Num() == 0 && CDP == nullptr) || !bHasCookedCollisionData)
1456   Возвращает { nullptr, CookDataResult }
1459 Объявляет — FFormatContainer* UsedFormatData = &CookedFormatData;
1460 Если (bHasCookedFormatProvider)
1462   Записывает в UsedFormatData значение nullptr
1463   Объявляет — const USkeletalMesh* SkeletalMeshWithFormat = CookedFormatProvider.Get();
1464   Если (SkeletalMeshWithFormat)
1466     Объявляет — UBodySetup* BodySetupWithFormat = SkeletalMeshWithFormat->GetBodySetup();
1467     Если (BodySetupWithFormat)
1469       Записывает в UsedFormatData значение &BodySetupWithFormat->CookedFormatData
1472   Если (!UsedFormatData)
1474     Возвращает { nullptr, EBodySetupCookResult::DataFormatProviderUnavailable }
1478 Объявляет — FByteBulkData* Result = nullptr;
1479 Объявляет — const bool bIsRuntime = IsRuntime(this);
1481 Ветка препроцессора — #if WITH_EDITOR
1482   Объявляет — bool bFormatDataContainsFormat;
1484   Объявляет — FReadScopeLock ScopeLock(CookedFormatDataMutex);
1485   Записывает в bFormatDataContainsFormat значение UsedFormatData->Contains(Format)
1486   Если (bFormatDataContainsFormat)
1488     Записывает в Result значение &UsedFormatData->GetFormat(Format)
1491   Если (!bFormatDataContainsFormat)
1493     Вызывает SCOPE_CYCLE_COUNTER(STAT_PhysXCooking)
1500     Если ((CDP == nullptr || CDP->ContainsPhysicsTriMeshData(bMeshCollideAll) == false) && AggGeom.ConvexElems.Num() == 0)
1502       Возвращает { nullptr, CookDataResult }
1511     Объявляет — const bool bUseRefHolder = false;
1512     Объявляет — TUniquePtr<FChaosDerivedDataCooker> PhysicsDerivedCooker( new FChaosDerivedDataCooker(this, Format, bUseRefHolder));
1513     Вызывает PhysicsDerivedCooker->GatherKeyData()
1518     Объявляет — FWriteScopeLock ScopeLock(CookedFormatDataMutex);
1522     Записывает в bFormatDataContainsFormat значение UsedFormatData->Contains(Format)
1523     Если (bFormatDataContainsFormat)
1526       Записывает в Result значение &UsedFormatData->GetFormat(Format)
1528     Иначе
1530       Записывает в Result значение &UsedFormatData->GetFormat(Format)
1531       Записывает в CookDataResult значение TryGetDDCBuiltData(Result, MoveTemp(PhysicsDerivedCooker), this, bIsRuntime)
1534   Ветка препроцессора — #else // #if WITH_EDITOR
1536     Записывает в Result значение &UsedFormatData->GetFormat(Format)
1540 Вызывает check(Result)
1543 Записывает в Result значение Result->GetBulkDataSize() > 0 ? Result : nullptr
1544 Возвращает {Result, CookDataResult}
```

<a id="sym-1344135"></a>

## UBodySetup::GetGeometryDDCKey

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 1547 · function

```
void UBodySetup::GetGeometryDDCKey(FString & OutString) const
```

AST · строки 1547–1585

```
1550 Операция — enum { BODY_SETUP_GEOMETRY_KEY_VER = 0 }
1552 Объявляет — FString MeshIdString("CDP_BODYSETUP");
1554 Объявляет — IInterface_CollisionDataProvider* CDP = Cast<IInterface_CollisionDataProvider>(GetOuter());
1555 Если (CDP)
1557   Вызывает CDP->GetMeshId(MeshIdString)
1560 Записывает в OutString значение FString::Printf(TEXT("%s_%s_%s_%d_%d_%d_%d_%f_%f_%d"), *BodySetupGuid.ToString(), *MeshIdString, *AggGeom.MakeDDCKey().ToString(), (int32)bGenerateNonMirroredCollision, (int32)bGenerateMirroredCollision, (int32)UPhysicsSettings::Get()->bSupportUVFromHitResults, (int32)GetCollisionTraceFlag(), UPhysicsSettings::Get()->SolverOptions.CollisionMarginFraction, UPhysicsSettings::Get()->SolverOptions.CollisionMarginMax, (int32)BODY_SETUP_GEOMETRY_KEY_VER)
1572 Если (bSupportUVsAndFaceRemap)
1574   Обновляет OutString операцией += с FString("_1")
1577 Если (!bSupportFaceRemapOnMeshBVH)
1579   Обновляет OutString операцией += с FString("_F")
1581 Если (!bSupportVertexRemap)
1583   Обновляет OutString операцией += с FString("_V")
```

<a id="sym-1344136"></a>

## UBodySetup::PostInitProperties

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 1587 · function

```
void UBodySetup::PostInitProperties()
```

AST · строки 1587–1600

```
1589 Вызывает Super::PostInitProperties()
1591 Если (!IsTemplate())
1598   Записывает в BodySetupGuid значение FGuid::NewDeterministicGuid(GetPathName())
```

<a id="sym-1344137"></a>

## UBodySetup::PostEditChangeProperty

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 1604 · function

```
void UBodySetup::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1604–1624

```
1606 Если (PropertyChangedEvent.MemberProperty && PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UBodySetup, AggGeom))
1608   Объявляет — UStaticMesh* StaticMesh = GetTypedOuter<UStaticMesh>();
1609   Если (StaticMesh)
1611     Перебор — for(UStaticMeshComponent* StaticMeshComponent : TObjectRange<UStaticMeshComponent>())
1613       Если (StaticMeshComponent->GetStaticMesh() == StaticMesh)
1616         Если (StaticMeshComponent->IsPhysicsStateCreated())
1618           Вызывает StaticMeshComponent->RecreatePhysicsState()
```

<a id="sym-1344138"></a>

## UBodySetup::PostEditUndo

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 1626 · function

```
void UBodySetup::PostEditUndo()
```

AST · строки 1626–1636

```
1628 Вызывает Super::PostEditUndo()
1631 Если (AggGeom.ConvexElems.Num() > 0)
1633   Вызывает InvalidatePhysicsData()
1634   Вызывает CreatePhysicsMeshes()
```

<a id="sym-1344139"></a>

## UBodySetup::CopyBodySetupProperty

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 1638 · function

```
void UBodySetup::CopyBodySetupProperty(const UBodySetup * Other)
```

AST · строки 1638–1654

```
1640 Записывает в BoneName значение Other->BoneName
1641 Записывает в PhysicsType значение Other->PhysicsType
1642 Записывает в bConsiderForBounds значение Other->bConsiderForBounds
1643 Записывает в bMeshCollideAll значение Other->bMeshCollideAll
1644 Записывает в bDoubleSidedGeometry значение Other->bDoubleSidedGeometry
1645 Записывает в bGenerateNonMirroredCollision значение Other->bGenerateNonMirroredCollision
1646 Записывает в bSharedCookedData значение Other->bSharedCookedData
1647 Записывает в bGenerateMirroredCollision значение Other->bGenerateMirroredCollision
1648 Записывает в PhysMaterial значение Other->PhysMaterial
1649 Записывает в CollisionReponse значение Other->CollisionReponse
1650 Записывает в CollisionTraceFlag значение Other->CollisionTraceFlag
1651 Записывает в DefaultInstance значение Other->DefaultInstance
1652 Записывает в WalkableSlopeOverride значение Other->WalkableSlopeOverride
1653 Записывает в BuildScale3D значение Other->BuildScale3D
```

<a id="sym-1344140"></a>

## UBodySetup::IsDataValid

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 1656 · function

```
EDataValidationResult UBodySetup::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 1656–1691

```
1658 Объявляет — EDataValidationResult Result = EDataValidationResult::Valid;
1661 Объявляет — int32 NumElements = AggGeom.GetElementCount();
1662 Если (NumElements == 0)
1664   Вызывает Context.AddError(FText::Format(LOCTEXT("UBodySetupHasNoCollision", "Bone {0} requires at least one collision shape"), FText::FromName(BoneName)))
1665   Записывает в Result значение EDataValidationResult::Invalid
1671 Если (PhysicsType == EPhysicsType::PhysType_Simulated)
1673   Объявляет — int32 NumMassContributors = 0;
1674   Цикл — for (int32 ElementIndex = 0; ElementIndex < NumElements; ++ElementIndex)
1676     Объявляет — const FKShapeElem* Shape = AggGeom.GetElement(ElementIndex);
1677     Если (Shape->GetContributeToMass())
1679       Операция — ++NumMassContributors
1683   Если (NumMassContributors == 0)
1685     Вызывает Context.AddError(FText::Format(LOCTEXT("UBodySetupHasNoMass", "Bone {0} requires at least one shape with 'Contribute to Mass' set to 'true'"), FText::FromName(BoneName)))
1686     Записывает в Result значение EDataValidationResult::Invalid
1690 Возвращает Result
```

<a id="sym-1344141"></a>

## UBodySetup::GetResourceSizeEx

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 1695 · function

```
void UBodySetup::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 1695–1741

```
1697 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
1700 Если (!GIsEditor && !bSharedCookedData)
1702   Если (GetCollisionTraceFlag() != CTF_UseComplexAsSimple)
1704     Цикл — for (int32 ElementIndex = 0; ElementIndex < AggGeom.ConvexElems.Num(); ElementIndex++)
1706       Объявляет — FKConvexElem& ConvexElem = AggGeom.ConvexElems[ElementIndex];
1707       Если (ConvexElem.GetChaosConvexMesh() != nullptr)
1709         Объявляет — TArray<uint8> Data;
1710         Объявляет — FMemoryWriter MemAr(Data);
1711         Объявляет — Chaos::FChaosArchive ChaosAr(MemAr);
1712         Вызывает ConvexElem.GetChaosConvexMesh()->Serialize(ChaosAr)
1713         Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(Data.Num())
1718   Перебор — for (auto& TriMesh : TriMeshGeometries)
1720     Если (TriMesh.GetReference() != nullptr)
1722       Объявляет — TArray<uint8> Data;
1723       Объявляет — FMemoryWriter MemAr(Data);
1724       Объявляет — Chaos::FChaosArchive ChaosAr(MemAr);
1725       Вызывает TriMesh.GetReference()->Serialize(ChaosAr)
1726       Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(Data.Num())
1731 Если (CookedFormatData.Contains(FPlatformProperties::GetPhysicsFormat()))
1733   Объявляет — const FByteBulkData& FmtData = CookedFormatData.GetFormat(FPlatformProperties::GetPhysicsFormat());
1734   Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(FmtData.GetBulkDataSize())
1737 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(FaceRemap.GetAllocatedSize())
1740 Вызывает UVInfo.GetResourceSizeEx(CumulativeResourceSize)
```

<a id="sym-1344142"></a>

## FKAggregateGeom::FixupDeprecated

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 1744 · function

```
void FKAggregateGeom::FixupDeprecated(FArchive & Ar)
```

AST · строки 1744–1760

```
1746 Цикл — for (auto SphereElemIt = SphereElems.CreateIterator(); SphereElemIt; ++SphereElemIt)
1748   Вызывает SphereElemIt->FixupDeprecated(Ar)
1751 Цикл — for (auto BoxElemIt = BoxElems.CreateIterator(); BoxElemIt; ++BoxElemIt)
1753   Вызывает BoxElemIt->FixupDeprecated(Ar)
1756 Цикл — for (auto SphylElemIt = SphylElems.CreateIterator(); SphylElemIt; ++SphylElemIt)
1758   Вызывает SphylElemIt->FixupDeprecated(Ar)
```

<a id="sym-1344143"></a>

## FKAggregateGeom::GetVolume

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 1763 · function

```
FVector::FReal FKAggregateGeom::GetVolume(const FVector & Scale) const
```

Возвращает результат GetScaledVolume с аргументами Scale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1763–1766

```
1765 Возвращает GetScaledVolume(Scale)
```

<a id="sym-1344144"></a>

## FKAggregateGeom::GetScaledVolume

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 1768 · function

```
FVector::FReal FKAggregateGeom::GetScaledVolume(const FVector & Scale3D) const
```

AST · строки 1768–1778

```
1770 Объявляет — float Volume = 0.0f;
1772 Вызывает VisitSimElements([&Scale3D, &Volume] <typename ElementType> (const ElementType & Elem) { Volume += Elem.GetScaledVolume(Scale3D); })
1777 Возвращает Volume
```

<a id="sym-1344145"></a>

## FKAggregateGeom::GetScaledVolumeForMassContribution

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 1780 · function

```
FVector::FReal FKAggregateGeom::GetScaledVolumeForMassContribution(const FVector & Scale3D) const
```

AST · строки 1780–1793

```
1782 Объявляет — float Volume = 0.0f;
1784 Вызывает VisitSimElements([&Scale3D, &Volume] <typename ElementType> (const ElementType& Elem) { if(Elem.GetContributeToMass()) { Volume += Elem.GetScaledVolume(Scale3D); } })
1792 Возвращает Volume
```

<a id="sym-1344146"></a>

## FKAggregateGeom::MakeDDCKey

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 1795 · function

```
FGuid FKAggregateGeom::MakeDDCKey() const
```

AST · строки 1795–1813

```
1797 Объявляет — UScriptStruct* StructType = FKAggregateGeom::StaticStruct();
1798 Объявляет — TArray<uint8> Bytes;
1799 Вызывает Bytes.Reserve(64)
1800 Объявляет — FMemoryWriter MemAr(Bytes);
1802 Вызывает StructType->SerializeTaggedProperties(MemAr, (uint8*)this, StructType, nullptr)
1804 Объявляет — FSHA1 Sha;
1805 Вызывает Sha.Update(Bytes.GetData(), Bytes.Num())
1806 Вызывает Sha.Final()
1808 Объявляет — uint32 Hash[5];
1809 Вызывает Sha.GetHash((uint8*)Hash)
1810 Объявляет — FGuid OutGuid(Hash[0] ^ Hash[4], Hash[1], Hash[2], Hash[3]);
1812 Возвращает OutGuid
```

<a id="sym-1344147"></a>

## FKAggregateGeom::GetElementCount

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 1815 · function

```
int32 FKAggregateGeom::GetElementCount(EAggCollisionShape::Type Type) const
```

AST · строки 1815–1834

```
1817 Выбор ветви — switch (Type)
1819   Ветка EAggCollisionShape::Box
1820     Возвращает BoxElems.Num()
1821   Ветка EAggCollisionShape::Convex
1822     Возвращает ConvexElems.Num()
1823   Ветка EAggCollisionShape::Sphyl
1824     Возвращает SphylElems.Num()
1825   Ветка EAggCollisionShape::Sphere
1826     Возвращает SphereElems.Num()
1827   Ветка EAggCollisionShape::TaperedCapsule
1828     Возвращает TaperedCapsuleElems.Num()
1829   Ветка EAggCollisionShape::LevelSet
1830     Возвращает LevelSetElems.Num()
1831   Ветка default
1832     Возвращает 0
```

<a id="sym-1344148"></a>

## FKConvexElem::FKConvexElem

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 1837 · function

```
FKConvexElem::FKConvexElem()
```

AST · строки 1837–1841

```
1838 Инициализирует — : FKShapeElem(EAggCollisionShape::Convex) , ElemBox(ForceInit) , Transform(FTransform::Identity)
1841 Пустое тело функции.
```

<a id="sym-1344149"></a>

## FKConvexElem::FKConvexElem

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 1843 · function

```
FKConvexElem::FKConvexElem(const FKConvexElem & Other)
```

Передаёт управление CloneElem с аргументами Other. Сам вызов записан как отдельная инструкция.

AST · строки 1843–1846

```
1845 Вызывает CloneElem(Other)
```

<a id="sym-1344150"></a>

## FKConvexElem::~FKConvexElem

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 1848 · function

```
FKConvexElem::~FKConvexElem()
```

AST · строки 1848–1851

```
1849 Пустое тело функции.
```

<a id="sym-1344151"></a>

## FKConvexElem::operator =

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 1853 · function

```
const FKConvexElem & FKConvexElem::operator =(const FKConvexElem & Other)
```

Границы Ctags · строки 1853–1859

```
1855 Вызывает ensureMsgf(!ChaosConvex, TEXT("We are leaking memory. Why are we calling the assignment operator on an element that has already allocated resources?"))
1856 Вызывает ResetChaosConvexMesh()
1857 Вызывает CloneElem(Other)
1858 Возвращает *this
```

<a id="sym-1344152"></a>

## FKConvexElem::CloneElem

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 1862 · function

```
void FKConvexElem::CloneElem(const FKConvexElem & Other)
```

AST · строки 1862–1869

```
1864 Вызывает Super::CloneElem(Other)
1865 Записывает в VertexData значение Other.VertexData
1866 Записывает в IndexData значение Other.IndexData
1867 Записывает в ElemBox значение Other.ElemBox
1868 Записывает в Transform значение Other.Transform
```

<a id="sym-1344153"></a>

## FKConvexElem::ScaleElem

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 1871 · function

```
void FKConvexElem::ScaleElem(FVector DeltaSize,float MinSize)
```

AST · строки 1871–1876

```
1873 Объявляет — FTransform ScaledTransform = GetTransform();
1874 Вызывает ScaledTransform.SetScale3D(ScaledTransform.GetScale3D() + DeltaSize)
1875 Вызывает SetTransform(ScaledTransform)
```

<a id="sym-1344154"></a>

## SignedVolumeOfTriangle

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 1881 · function

```
float SignedVolumeOfTriangle(const FVector3f & p1,const FVector3f & p2,const FVector3f & p3)
```

AST · строки 1881–1884

```
1883 Возвращает FVector3f::DotProduct(p1, FVector3f::CrossProduct(p2, p3)) / 6.0f
```

<a id="sym-1344155"></a>

## FKConvexElem::GetVolume

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 1886 · function

```
FVector::FReal FKConvexElem::GetVolume(const FVector & Scale) const
```

Возвращает результат GetScaledVolume с аргументами Scale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1886–1889

```
1888 Возвращает GetScaledVolume(Scale)
```

<a id="sym-1344156"></a>

## FKConvexElem::GetScaledVolume

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 1891 · function

```
FVector::FReal FKConvexElem::GetScaledVolume(const FVector & Scale) const
```

AST · строки 1891–1901

```
1893 Объявляет — float Volume = 0.0f;
1895 Если (ChaosConvex != nullptr)
1897   Записывает в Volume значение FMath::Abs(Scale.X * Scale.Y * Scale.Z) * ChaosConvex->GetVolume()
1900 Возвращает Volume
```

<a id="sym-1344157"></a>

## FKConvexElem::SetConvexMeshObject

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 1903 · function

```
void FKConvexElem::SetConvexMeshObject(Chaos::FConvexPtr && InChaosConvex,EConvexDataUpdateMethod ConvexDataUpdateMethod)
```

AST · строки 1903–1909

```
1905 Записывает в ChaosConvex значение MoveTemp(InChaosConvex)
1907 Объявляет — const bool bForceCompute = (ConvexDataUpdateMethod == EConvexDataUpdateMethod::AlwaysUpdateConvexData);
1908 Вызывает ComputeChaosConvexIndices(bForceCompute)
```

<a id="sym-1344158"></a>

## FKConvexElem::ResetChaosConvexMesh

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 1911 · function

```
void FKConvexElem::ResetChaosConvexMesh()
```

Передаёт управление ChaosConvex.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1911–1914

```
1913 Вызывает ChaosConvex.SafeRelease()
```

<a id="sym-1344159"></a>

## FKConvexElem::ComputeChaosConvexIndices

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 1916 · function

```
void FKConvexElem::ComputeChaosConvexIndices(bool bForceCompute)
```

AST · строки 1916–1923

```
1919 Если (bForceCompute || IndexData.Num() == 0)
1921   Записывает в IndexData значение GetChaosConvexIndices()
```

<a id="sym-1344160"></a>

## FKConvexElem::GetChaosConvexIndices

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 1925 · function

```
TArray<int32> FKConvexElem::GetChaosConvexIndices() const
```

AST · строки 1925–1943

```
1927 Объявляет — TArray<int32> ResultIndexData;
1928 Объявляет — const int32 NumVerts = VertexData.Num();
1929 Если (NumVerts > 0)
1931   Объявляет — TArray<Chaos::FConvex::FVec3Type> ConvexVertices;
1932   Вызывает ConvexVertices.SetNum(NumVerts)
1934   Цикл — for (int32 VertIndex = 0; VertIndex < NumVerts; ++VertIndex)
1936     Записывает в ConvexVertices[VertIndex] значение VertexData[VertIndex]
1939   Вызывает Chaos::FConvexBuilder::BuildIndices(ConvexVertices, ResultIndexData)
1942 Возвращает ResultIndexData
```

<a id="sym-1344161"></a>

## FKSphereElem::FixupDeprecated

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 1946 · function

```
void FKSphereElem::FixupDeprecated(FArchive & Ar)
```

AST · строки 1946–1952

```
1948 Если ( Ar.IsLoading() && Ar.UEVer() < VER_UE4_REFACTOR_PHYSICS_TRANSFORMS )
1950   Записывает в Center значение TM_DEPRECATED.GetOrigin()
```

<a id="sym-1344162"></a>

## FKSphereElem::GetShortestDistanceToPoint

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 1955 · function

```
float FKSphereElem::GetShortestDistanceToPoint(const FVector & WorldPosition,const FTransform & LocalToWorldTM) const
```

AST · строки 1955–1964

```
1957 Объявляет — FKSphereElem ScaledSphere = GetFinalScaled(LocalToWorldTM.GetScale3D(), FTransform::Identity);
1959 Объявляет — const FVector Dir = LocalToWorldTM.TransformPositionNoScale(ScaledSphere.Center) - WorldPosition;
1960 Объявляет — const float DistToCenter = Dir.Size();
1961 Объявляет — const float DistToEdge = DistToCenter - ScaledSphere.Radius;
1963 Возвращает DistToEdge > UE_SMALL_NUMBER ? DistToEdge : 0.f
```

<a id="sym-1344163"></a>

## FKSphereElem::GetClosestPointAndNormal

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 1966 · function

```
float FKSphereElem::GetClosestPointAndNormal(const FVector & WorldPosition,const FTransform & LocalToWorldTM,FVector & ClosestWorldPosition,FVector & Normal) const
```

AST · строки 1966–1986

```
1968 Объявляет — FKSphereElem ScaledSphere = GetFinalScaled(LocalToWorldTM.GetScale3D(), FTransform::Identity);
1970 Объявляет — const FVector Dir = LocalToWorldTM.TransformPositionNoScale(ScaledSphere.Center) - WorldPosition;
1971 Объявляет — const float DistToCenter = Dir.Size();
1972 Объявляет — const float DistToEdge = FMath::Max(DistToCenter - ScaledSphere.Radius, 0.f);
1974 Если (DistToCenter > UE_SMALL_NUMBER)
1976   Записывает в Normal значение -Dir.GetUnsafeNormal()
1978 Иначе
1980   Записывает в Normal значение FVector::ZeroVector
1983 Записывает в ClosestWorldPosition значение WorldPosition - Normal*DistToEdge
1985 Возвращает DistToEdge
```

<a id="sym-1344164"></a>

## FKSphereElem::ScaleElem

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 1988 · function

```
void FKSphereElem::ScaleElem(FVector DeltaSize,float MinSize)
```

AST · строки 1988–2004

```
1991 Объявляет — float DeltaRadius = DeltaSize.X;
1993 Если (FMath::Abs(DeltaSize.Y) > FMath::Abs(DeltaRadius))
1995   Записывает в DeltaRadius значение DeltaSize.Y
1998 Если (FMath::Abs(DeltaSize.Z) > FMath::Abs(DeltaRadius))
2000   Записывает в DeltaRadius значение DeltaSize.Z
2003 Записывает в Radius значение FMath::Max(Radius + DeltaRadius, MinSize)
```

<a id="sym-1344165"></a>

## FKSphereElem::GetFinalScaled

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 2006 · function

```
FKSphereElem FKSphereElem::GetFinalScaled(const FVector & Scale3D,const FTransform & RelativeTM) const
```

AST · строки 2006–2020

```
2008 Объявляет — float MinScale, MinScaleAbs;
2009 Объявляет — FVector Scale3DAbs;
2011 Вызывает SetupNonUniformHelper(Scale3D * RelativeTM.GetScale3D(), MinScale, MinScaleAbs, Scale3DAbs)
2013 Объявляет — FKSphereElem ScaledSphere = *this;
2014 Обновляет ScaledSphere.Radius операцией *= с MinScaleAbs
2016 Записывает в ScaledSphere.Center значение RelativeTM.TransformPosition(Center) * Scale3D
2019 Возвращает ScaledSphere
```

<a id="sym-1344166"></a>

## FKBoxElem::FixupDeprecated

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 2023 · function

```
void FKBoxElem::FixupDeprecated(FArchive & Ar)
```

AST · строки 2023–2036

```
2025 Если ( Ar.IsLoading() && Ar.UEVer() < VER_UE4_REFACTOR_PHYSICS_TRANSFORMS )
2027   Записывает в Center значение TM_DEPRECATED.GetOrigin()
2028   Записывает в Orientation_DEPRECATED значение TM_DEPRECATED.ToQuat()
2031 Вызывает Ar.UsingCustomVersion(FAnimPhysObjectVersion::GUID)
2032 Если (Ar.IsLoading() && Ar.CustomVer(FAnimPhysObjectVersion::GUID) < FAnimPhysObjectVersion::BoxSphylElemsUseRotators)
2034   Записывает в Rotation значение Orientation_DEPRECATED.Rotator()
```

<a id="sym-1344167"></a>

## FKBoxElem::ScaleElem

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 2039 · function

```
void FKBoxElem::ScaleElem(FVector DeltaSize,float MinSize)
```

AST · строки 2039–2045

```
2042 Записывает в X значение FMath::Max<FVector::FReal>(X + 2 * DeltaSize.X, MinSize)
2043 Записывает в Y значение FMath::Max<FVector::FReal>(Y + 2 * DeltaSize.Y, MinSize)
2044 Записывает в Z значение FMath::Max<FVector::FReal>(Z + 2 * DeltaSize.Z, MinSize)
```

<a id="sym-1344168"></a>

## FKBoxElem::GetFinalScaled

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 2048 · function

```
FKBoxElem FKBoxElem::GetFinalScaled(const FVector & Scale3D,const FTransform & RelativeTM) const
```

AST · строки 2048–2065

```
2050 Объявляет — float MinScale, MinScaleAbs;
2051 Объявляет — FVector Scale3DAbs;
2053 Вызывает SetupNonUniformHelper(Scale3D * RelativeTM.GetScale3D(), MinScale, MinScaleAbs, Scale3DAbs)
2055 Объявляет — FKBoxElem ScaledBox = *this;
2056 Обновляет ScaledBox.X операцией *= с Scale3DAbs.X
2057 Обновляет ScaledBox.Y операцией *= с Scale3DAbs.Y
2058 Обновляет ScaledBox.Z операцией *= с Scale3DAbs.Z
2060 Объявляет — FTransform ScaleTransform(FQuat::Identity, FVector::ZeroVector, Scale3D);
2061 Объявляет — FTransform BoxTransform = GetTransform() * RelativeTM * ScaleTransform;
2062 Вызывает ScaledBox.SetTransform(BoxTransform)
2064 Возвращает ScaledBox
```

<a id="sym-1344169"></a>

## FKBoxElem::GetShortestDistanceToPoint

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 2067 · function

```
float FKBoxElem::GetShortestDistanceToPoint(const FVector & WorldPosition,const FTransform & BoneToWorldTM) const
```

AST · строки 2067–2080

```
2069 Объявляет — const FKBoxElem& ScaledBox = GetFinalScaled(BoneToWorldTM.GetScale3D(), FTransform::Identity);
2070 Объявляет — const FTransform LocalToWorldTM = GetTransform() * BoneToWorldTM;
2071 Объявляет — const FVector LocalPosition = LocalToWorldTM.InverseTransformPositionNoScale(WorldPosition);
2072 Объявляет — const FVector LocalPositionAbs = LocalPosition.GetAbs();
2074 Объявляет — const FVector HalfPoint(ScaledBox.X*0.5f, ScaledBox.Y*0.5f, ScaledBox.Z*0.5f);
2075 Объявляет — const FVector Delta = LocalPositionAbs - HalfPoint;
2076 Объявляет — const FVector Errors = FVector(FMath::Max<FVector::FReal>(Delta.X, 0), FMath::Max<FVector::FReal>(Delta.Y, 0), FMath::Max<FVector::FReal>(Delta.Z, 0));
2077 Объявляет — const float Error = Errors.Size();
2079 Возвращает Error > UE_SMALL_NUMBER ? Error : 0.f
```

<a id="sym-1344170"></a>

## FKBoxElem::GetClosestPointAndNormal

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 2082 · function

```
float FKBoxElem::GetClosestPointAndNormal(const FVector & WorldPosition,const FTransform & BoneToWorldTM,FVector & ClosestWorldPosition,FVector & Normal) const
```

AST · строки 2082–2106

```
2084 Объявляет — const FKBoxElem& ScaledBox = GetFinalScaled(BoneToWorldTM.GetScale3D(), FTransform::Identity);
2085 Объявляет — const FTransform LocalToWorldTM = GetTransform() * BoneToWorldTM;
2086 Объявляет — const FVector LocalPosition = LocalToWorldTM.InverseTransformPositionNoScale(WorldPosition);
2088 Объявляет — const float HalfX = ScaledBox.X * 0.5f;
2089 Объявляет — const float HalfY = ScaledBox.Y * 0.5f;
2090 Объявляет — const float HalfZ = ScaledBox.Z * 0.5f;
2092 Объявляет — const FVector ClosestLocalPosition(FMath::Clamp<FVector::FReal>(LocalPosition.X, -HalfX, HalfX), FMath::Clamp<FVector::FReal>(LocalPosition.Y, -HalfY, HalfY), FMath::Clamp<double>(LocalPosition.Z, -HalfZ, HalfZ));
2093 Записывает в ClosestWorldPosition значение LocalToWorldTM.TransformPositionNoScale(ClosestLocalPosition)
2095 Объявляет — const FVector LocalDelta = LocalPosition - ClosestLocalPosition;
2096 Объявляет — float Error = LocalDelta.Size();
2098 Объявляет — bool bIsOutside = Error > UE_SMALL_NUMBER;
2100 Объявляет — const FVector LocalNormal = bIsOutside ? LocalDelta.GetUnsafeNormal() : FVector::ZeroVector;
2102 Записывает в ClosestWorldPosition значение LocalToWorldTM.TransformPositionNoScale(ClosestLocalPosition)
2103 Записывает в Normal значение LocalToWorldTM.TransformVectorNoScale(LocalNormal)
2105 Возвращает bIsOutside ? Error : 0.f
```

<a id="sym-1344171"></a>

## FKSphylElem::FixupDeprecated

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 2109 · function

```
void FKSphylElem::FixupDeprecated(FArchive & Ar)
```

AST · строки 2109–2122

```
2111 Если ( Ar.IsLoading() && Ar.UEVer() < VER_UE4_REFACTOR_PHYSICS_TRANSFORMS )
2113   Записывает в Center значение TM_DEPRECATED.GetOrigin()
2114   Записывает в Orientation_DEPRECATED значение TM_DEPRECATED.ToQuat()
2117 Вызывает Ar.UsingCustomVersion(FAnimPhysObjectVersion::GUID)
2118 Если (Ar.IsLoading() && Ar.CustomVer(FAnimPhysObjectVersion::GUID) < FAnimPhysObjectVersion::BoxSphylElemsUseRotators)
2120   Записывает в Rotation значение Orientation_DEPRECATED.Rotator()
```

<a id="sym-1344172"></a>

## FKSphylElem::ScaleElem

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 2125 · function

```
void FKSphylElem::ScaleElem(FVector DeltaSize,float MinSize)
```

AST · строки 2125–2142

```
2127 Объявляет — float DeltaRadius = DeltaSize.X;
2128 Если (FMath::Abs(DeltaSize.Y) > FMath::Abs(DeltaRadius))
2130   Записывает в DeltaRadius значение DeltaSize.Y
2133 Объявляет — float DeltaHeight = DeltaSize.Z;
2134 Объявляет — float radius = FMath::Max(Radius + DeltaRadius, MinSize);
2135 Объявляет — float length = Length + DeltaHeight;
2137 Обновляет length операцией += с Radius - radius
2138 Записывает в length значение FMath::Max(0.f, length)
2140 Записывает в Radius значение radius
2141 Записывает в Length значение length
```

<a id="sym-1344173"></a>

## FKSphylElem::GetFinalScaled

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 2144 · function

```
FKSphylElem FKSphylElem::GetFinalScaled(const FVector & Scale3D,const FTransform & RelativeTM) const
```

AST · строки 2144–2165

```
2146 Объявляет — FKSphylElem ScaledSphylElem = *this;
2148 Объявляет — float MinScale, MinScaleAbs;
2149 Объявляет — FVector Scale3DAbs;
2151 Вызывает SetupNonUniformHelper(Scale3D * RelativeTM.GetScale3D(), MinScale, MinScaleAbs, Scale3DAbs)
2153 Записывает в ScaledSphylElem.Radius значение GetScaledRadius(Scale3DAbs)
2154 Записывает в ScaledSphylElem.Length значение GetScaledCylinderLength(Scale3DAbs)
2156 Объявляет — const FTransform ScaleTransform(FQuat::Identity, FVector::ZeroVector, Scale3D);
2157 Объявляет — const FTransform RotationTransform(ScaledSphylElem.Rotation, FVector::ZeroVector, Scale3D);
2158 Объявляет — const FTransform ScaledRotationTransform = RotationTransform * ScaleTransform;
2160 Объявляет — const FVector LocalOrigin = RelativeTM.TransformPosition(Center) * Scale3D;
2161 Записывает в ScaledSphylElem.Center значение LocalOrigin
2162 Записывает в ScaledSphylElem.Rotation значение FRotator(RelativeTM.GetRotation() * ScaledRotationTransform.GetRotation())
2164 Возвращает ScaledSphylElem
```

<a id="sym-1344174"></a>

## FKSphylElem::GetScaledRadius

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 2167 · function

```
float FKSphylElem::GetScaledRadius(const FVector & Scale3D) const
```

AST · строки 2167–2172

```
2169 Объявляет — const FVector Scale3DAbs = Scale3D.GetAbs();
2170 Объявляет — const float RadiusScale = FMath::Max(Scale3DAbs.X, Scale3DAbs.Y);
2171 Возвращает FMath::Clamp(Radius * RadiusScale, 0.1f, GetScaledHalfLength(Scale3DAbs))
```

<a id="sym-1344175"></a>

## FKSphylElem::GetScaledCylinderLength

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 2174 · function

```
float FKSphylElem::GetScaledCylinderLength(const FVector & Scale3D) const
```

AST · строки 2174–2177

```
2176 Возвращает FMath::Max<float>(0.1f, (GetScaledHalfLength(Scale3D) - GetScaledRadius(Scale3D)) * 2.f)
```

<a id="sym-1344176"></a>

## FKSphylElem::GetScaledHalfLength

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 2179 · function

```
float FKSphylElem::GetScaledHalfLength(const FVector & Scale3D) const
```

AST · строки 2179–2182

```
2181 Возвращает FMath::Max<float>((Length + Radius * 2.0f) * FMath::Abs(Scale3D.Z) * 0.5f, 0.1f)
```

<a id="sym-1344177"></a>

## FKSphylElem::GetShortestDistanceToPoint

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 2184 · function

```
float FKSphylElem::GetShortestDistanceToPoint(const FVector & WorldPosition,const FTransform & BoneToWorldTM) const
```

AST · строки 2184–2198

```
2186 Объявляет — const FKSphylElem ScaledSphyl = GetFinalScaled(BoneToWorldTM.GetScale3D(), FTransform::Identity);
2188 Объявляет — const FTransform LocalToWorldTM = GetTransform() * BoneToWorldTM;
2189 Объявляет — const FVector ErrorScale = LocalToWorldTM.GetScale3D();
2190 Объявляет — const FVector LocalPosition = LocalToWorldTM.InverseTransformPositionNoScale(WorldPosition);
2191 Объявляет — const FVector LocalPositionAbs = LocalPosition.GetAbs();
2194 Объявляет — const FVector Target(LocalPositionAbs.X, LocalPositionAbs.Y, FMath::Max<FVector::FReal>(LocalPositionAbs.Z - ScaledSphyl.Length * 0.5f, 0.f));
2195 Объявляет — const float Error = FMath::Max(Target.Size() - ScaledSphyl.Radius, 0.f);
2197 Возвращает Error > UE_SMALL_NUMBER ? Error : 0.f
```

<a id="sym-1344178"></a>

## FKSphylElem::GetClosestPointAndNormal

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 2200 · function

```
float FKSphylElem::GetClosestPointAndNormal(const FVector & WorldPosition,const FTransform & BoneToWorldTM,FVector & ClosestWorldPosition,FVector & Normal) const
```

AST · строки 2200–2229

```
2202 Объявляет — const FKSphylElem ScaledSphyl = GetFinalScaled(BoneToWorldTM.GetScale3D(), FTransform::Identity);
2204 Объявляет — const FTransform LocalToWorldTM = GetTransform() * BoneToWorldTM;
2205 Объявляет — const FVector ErrorScale = LocalToWorldTM.GetScale3D();
2206 Объявляет — const FVector LocalPosition = LocalToWorldTM.InverseTransformPositionNoScale(WorldPosition);
2208 Объявляет — const float HalfLength = 0.5f * ScaledSphyl.Length;
2209 Объявляет — const float TargetZ = FMath::Clamp<FVector::FReal>(LocalPosition.Z, -HalfLength, HalfLength);
2211 Объявляет — const FVector WorldSphere = LocalToWorldTM.TransformPositionNoScale(FVector(0.f, 0.f, TargetZ));
2212 Объявляет — const FVector Dir = WorldSphere - WorldPosition;
2213 Объявляет — const float DistToCenter = Dir.Size();
2214 Объявляет — const float DistToEdge = FMath::Max(DistToCenter - ScaledSphyl.Radius, 0.f);
2216 Объявляет — bool bIsOutside = DistToCenter > UE_SMALL_NUMBER;
2217 Если (bIsOutside)
2219   Записывает в Normal значение -Dir.GetUnsafeNormal()
2221 Иначе
2223   Записывает в Normal значение FVector::ZeroVector
2226 Записывает в ClosestWorldPosition значение WorldPosition - Normal*DistToEdge
2228 Возвращает bIsOutside ? DistToEdge : 0.f
```

<a id="sym-1344179"></a>

## FKTaperedCapsuleElem::ScaleElem

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 2231 · function

```
void FKTaperedCapsuleElem::ScaleElem(FVector DeltaSize,float MinSize)
```

AST · строки 2231–2247

```
2233 Объявляет — float DeltaRadius0 = DeltaSize.X;
2234 Объявляет — float DeltaRadius1 = DeltaSize.Y;
2236 Объявляет — float DeltaHeight = DeltaSize.Z;
2237 Объявляет — float NewRadius0 = FMath::Max(Radius0 + DeltaRadius0, MinSize);
2238 Объявляет — float NewRadius1 = FMath::Max(Radius1 + DeltaRadius1, MinSize);
2239 Объявляет — float NewLength = Length + DeltaHeight;
2241 Обновляет NewLength операцией += с ((Radius1 - NewRadius1) + (Radius0 - NewRadius0)) * 0.5f
2242 Записывает в NewLength значение FMath::Max(0.f, NewLength)
2244 Записывает в Radius0 значение NewRadius0
2245 Записывает в Radius1 значение NewRadius1
2246 Записывает в Length значение NewLength
```

<a id="sym-1344180"></a>

## FKTaperedCapsuleElem::GetFinalScaled

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 2249 · function

```
FKTaperedCapsuleElem FKTaperedCapsuleElem::GetFinalScaled(const FVector & Scale3D,const FTransform & RelativeTM) const
```

AST · строки 2249–2271

```
2251 Объявляет — FKTaperedCapsuleElem ScaledTaperedCapsuleElem = *this;
2253 Объявляет — float MinScale, MinScaleAbs;
2254 Объявляет — FVector Scale3DAbs;
2256 Вызывает SetupNonUniformHelper(Scale3D * RelativeTM.GetScale3D(), MinScale, MinScaleAbs, Scale3DAbs)
2258 Вызывает GetScaledRadii(Scale3DAbs, ScaledTaperedCapsuleElem.Radius0, ScaledTaperedCapsuleElem.Radius1)
2259 Записывает в ScaledTaperedCapsuleElem.Length значение GetScaledCylinderLength(Scale3DAbs)
2260 Обновляет ScaledTaperedCapsuleElem.Width операцией *= с Scale3DAbs.X
2262 Объявляет — const FTransform ScaleTransform(FQuat::Identity, FVector::ZeroVector, Scale3D);
2263 Объявляет — const FTransform RotationTransform(ScaledTaperedCapsuleElem.Rotation, FVector::ZeroVector, Scale3D);
2264 Объявляет — const FTransform ScaledRotationTransform = RotationTransform * ScaleTransform;
2266 Объявляет — const FVector LocalOrigin = RelativeTM.TransformPosition(Center) * Scale3D;
2267 Записывает в ScaledTaperedCapsuleElem.Center значение LocalOrigin
2268 Записывает в ScaledTaperedCapsuleElem.Rotation значение FRotator(RelativeTM.GetRotation() * ScaledRotationTransform.GetRotation())
2270 Возвращает ScaledTaperedCapsuleElem
```

<a id="sym-1344181"></a>

## FKTaperedCapsuleElem::GetScaledRadii

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 2273 · function

```
void FKTaperedCapsuleElem::GetScaledRadii(const FVector & Scale3D,float & OutRadius0,float & OutRadius1) const
```

AST · строки 2273–2279

```
2275 Объявляет — const FVector Scale3DAbs = Scale3D.GetAbs();
2276 Объявляет — const float RadiusScale = FMath::Max(Scale3DAbs.X, Scale3DAbs.Y);
2277 Записывает в OutRadius0 значение FMath::Clamp(Radius0 * RadiusScale, 0.1f, GetScaledHalfLength(Scale3DAbs))
2278 Записывает в OutRadius1 значение FMath::Clamp(Radius1 * RadiusScale, 0.1f, GetScaledHalfLength(Scale3DAbs))
```

<a id="sym-1344182"></a>

## FKTaperedCapsuleElem::GetScaledCylinderLength

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 2281 · function

```
float FKTaperedCapsuleElem::GetScaledCylinderLength(const FVector & Scale3D) const
```

AST · строки 2281–2286

```
2283 Объявляет — float ScaledRadius0, ScaledRadius1;
2284 Вызывает GetScaledRadii(Scale3D, ScaledRadius0, ScaledRadius1)
2285 Возвращает FMath::Max(0.1f, ((GetScaledHalfLength(Scale3D) * 2.0f) - (ScaledRadius0 + ScaledRadius1)))
```

<a id="sym-1344183"></a>

## FKTaperedCapsuleElem::GetScaledHalfLength

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 2288 · function

```
float FKTaperedCapsuleElem::GetScaledHalfLength(const FVector & Scale3D) const
```

AST · строки 2288–2291

```
2290 Возвращает FMath::Max<float>((Length + Radius0 + Radius1) * FMath::Abs(Scale3D.Z) * 0.5f, 0.1f)
```

<a id="sym-1344184"></a>

## FKTaperedCapsuleElem::GetScaledExtrudedCylinderLengths

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 2293 · function

```
void FKTaperedCapsuleElem::GetScaledExtrudedCylinderLengths(const FVector & Scale3D,float & OutLength0,float & OutLength1) const
```

AST · строки 2293–2301

```
2295 Объявляет — float ScaledRadius0, ScaledRadius1;
2296 Вызывает GetScaledRadii(Scale3D, ScaledRadius0, ScaledRadius1)
2297 Объявляет — float ScaledExtendedHalfLength0, ScaledExtendedHalfLength1;
2298 Вызывает GetScaledExtrudedHalfLengths(Scale3D, ScaledExtendedHalfLength0, ScaledExtendedHalfLength1)
2299 Записывает в OutLength0 значение FMath::Max(0.1f, ((ScaledExtendedHalfLength0 - ScaledRadius0) * 2.0f))
2300 Записывает в OutLength1 значение FMath::Max(0.1f, ((ScaledExtendedHalfLength1 - ScaledRadius1) * 2.0f))
```

<a id="sym-1344185"></a>

## FKTaperedCapsuleElem::GetScaledExtrudedHalfLengths

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 2303 · function

```
void FKTaperedCapsuleElem::GetScaledExtrudedHalfLengths(const FVector & Scale3D,float & OutLength0,float & OutLength1) const
```

AST · строки 2303–2307

```
2305 Записывает в OutLength0 значение FMath::Max<float>((Width + 2.f * Radius0) * FMath::Abs(Scale3D.X) * 0.5f, 0.1f)
2306 Записывает в OutLength1 значение FMath::Max<float>((Width + 2.f * Radius1) * FMath::Abs(Scale3D.X) * 0.5f, 0.1f)
```

<a id="sym-1344186"></a>

## FKConvexElem::GetClosestPointAndNormal

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 2309 · function

```
float FKConvexElem::GetClosestPointAndNormal(const FVector & WorldPosition,const FTransform & BoneToWorldTM,FVector & ClosestWorldPosition,FVector & Normal) const
```

AST · строки 2309–2326

```
2311 Объявляет — float MinScale, MinScaleAbs;
2312 Объявляет — FVector Scale3DAbs;
2313 Вызывает SetupNonUniformHelper(BoneToWorldTM.GetScale3D() * GetTransform().GetScale3D(), MinScale, MinScaleAbs, Scale3DAbs)
2315 Объявляет — const FTransform LocalToWorldTM = GetTransform() * BoneToWorldTM;
2316 Объявляет — const FVector LocalPosition = LocalToWorldTM.InverseTransformPositionNoScale(WorldPosition);
2317 Если (ChaosConvex)
2319   Объявляет — Chaos::FVec3 OutNormal;
2320   Объявляет — Chaos::FReal Phi = ChaosConvex->PhiWithNormalScaled(LocalPosition, Scale3DAbs, OutNormal);
2321   Записывает в Normal значение LocalToWorldTM.TransformVectorNoScale(OutNormal)
2322   Записывает в ClosestWorldPosition значение WorldPosition - Normal * Phi
2323   Возвращает Phi > UE_SMALL_NUMBER ? Phi : 0.f
2325 Возвращает 0.f
```

<a id="sym-1344187"></a>

## FKConvexElem::GetShortestDistanceToPoint

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 2328 · function

```
float FKConvexElem::GetShortestDistanceToPoint(const FVector & WorldPosition,const FTransform & BoneToWorldTM) const
```

AST · строки 2328–2343

```
2330 Объявляет — float MinScale, MinScaleAbs;
2331 Объявляет — FVector Scale3DAbs;
2332 Вызывает SetupNonUniformHelper(BoneToWorldTM.GetScale3D() * GetTransform().GetScale3D(), MinScale, MinScaleAbs, Scale3DAbs)
2334 Объявляет — const FTransform LocalToWorldTM = GetTransform() * BoneToWorldTM;
2335 Объявляет — const FVector LocalPosition = LocalToWorldTM.InverseTransformPositionNoScale(WorldPosition);
2336 Если (ChaosConvex)
2338   Объявляет — Chaos::FVec3 OutNormal;
2339   Объявляет — Chaos::FReal Phi = ChaosConvex->PhiWithNormalScaled(LocalPosition, Scale3DAbs, OutNormal);
2340   Возвращает Phi > UE_SMALL_NUMBER ? Phi : 0.f
2342 Возвращает 0.f
```

<a id="sym-1344188"></a>

## UBodySetup::GetPhysMaterial

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 2345 · function

```
class:UPhysicalMaterial * UBodySetup::GetPhysMaterial() const
```

AST · строки 2345–2354

```
2347 Объявляет — UPhysicalMaterial* PhysMat = PhysMaterial;
2349 Если (PhysMat == NULL && GEngine != NULL)
2351   Записывает в PhysMat значение GEngine->DefaultPhysMaterial
2353 Возвращает PhysMat
```

<a id="sym-1344189"></a>

## UBodySetup::CalculateMass

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 2356 · function

```
float UBodySetup::CalculateMass(const UPrimitiveComponent * Component) const
```

AST · строки 2356–2410

```
2358 Объявляет — FVector ComponentScale(1.0f, 1.0f, 1.0f);
2359 Объявляет — const FBodyInstance* BodyInstance = &DefaultInstance;
2360 Объявляет — float MassScale = DefaultInstance.MassScale;
2362 Объявляет — const UPrimitiveComponent* OuterComp = Component != NULL ? Component : Cast<UPrimitiveComponent>(GetOuter());
2363 Если (OuterComp)
2365   Записывает в ComponentScale значение OuterComp->GetComponentScale()
2367   Записывает в BodyInstance значение &OuterComp->BodyInstance
2369   Объявляет — const USkinnedMeshComponent* SkinnedMeshComp = Cast<const USkinnedMeshComponent>(OuterComp);
2370   Если (SkinnedMeshComp != NULL)
2372     Объявляет — const FBodyInstance* Body = SkinnedMeshComp->GetBodyInstance(BoneName);
2374     Если (Body != NULL)
2376       Записывает в BodyInstance значение Body
2381 Если (BodyInstance->bOverrideMass)
2383   Возвращает BodyInstance->GetMassOverride()
2386 Объявляет — UPhysicalMaterial* PhysMat = BodyInstance->GetSimplePhysicalMaterial();
2387 Записывает в MassScale значение BodyInstance->MassScale
2390 Объявляет — float DensityKGPerCubicUU = 1.0f;
2391 Объявляет — float RaiseMassToPower = 0.75f;
2392 Если (PhysMat)
2394   Записывает в DensityKGPerCubicUU значение FMath::Max(0.00009f, PhysMat->Density * 0.001f)
2395   Записывает в RaiseMassToPower значение PhysMat->RaiseMassToPower
2399 Объявляет — const FVector::FReal BasicVolume = GetScaledVolume(ComponentScale, EVolumeCalculationMethod::OnlyMassRelevantGeoms);
2404 Объявляет — const FVector::FReal BasicMass = FMath::Max(BasicVolume, FVector::FReal(0)) * DensityKGPerCubicUU;
2406 Объявляет — const FVector::FReal UsePow = FMath::Clamp(RaiseMassToPower, FVector::FReal(UE_KINDA_SMALL_NUMBER), FVector::FReal(1));
2407 Объявляет — const FVector::FReal RealMass = FMath::Pow(BasicMass, UsePow);
2409 Возвращает float(RealMass * MassScale)
```

<a id="sym-1344190"></a>

## UBodySetup::GetVolume

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 2412 · function

```
float UBodySetup::GetVolume(const FVector & Scale) const
```

Возвращает результат GetScaledVolume с аргументами Scale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2412–2415

```
2414 Возвращает GetScaledVolume(Scale)
```

<a id="sym-1344191"></a>

## UBodySetup::GetScaledVolume

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 2417 · function

```
FVector::FReal UBodySetup::GetScaledVolume(const FVector & Scale,EVolumeCalculationMethod InMethod) const
```

AST · строки 2417–2425

```
2419 Если (InMethod == EVolumeCalculationMethod::AllGeoms)
2421   Возвращает AggGeom.GetScaledVolume(Scale)
2424 Возвращает AggGeom.GetScaledVolumeForMassContribution(Scale)
```

<a id="sym-1344192"></a>

## FKLevelSetElem::CloneElem

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 2428 · function

```
void FKLevelSetElem::CloneElem(const FKLevelSetElem & Other)
```

AST · строки 2428–2433

```
2430 Вызывает Super::CloneElem(Other)
2431 Записывает в LevelSet значение Other.LevelSet
2432 Записывает в Transform значение Other.Transform
```

<a id="sym-1344193"></a>

## FKLevelSetElem::ScaleElem

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 2435 · function

```
void FKLevelSetElem::ScaleElem(FVector DeltaSize,float MinSize)
```

AST · строки 2435–2440

```
2437 Объявляет — FTransform ScaledTransform = GetTransform();
2438 Вызывает ScaledTransform.SetScale3D(ScaledTransform.GetScale3D() + DeltaSize)
2439 Вызывает SetTransform(ScaledTransform)
```

<a id="sym-1344194"></a>

## FKSkinnedLevelSetElem::CloneElem

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 2444 · function

```
void FKSkinnedLevelSetElem::CloneElem(const FKSkinnedLevelSetElem & Other)
```

AST · строки 2444–2448

```
2446 Вызывает Super::CloneElem(Other)
2447 Записывает в WeightedLatticeLevelSet значение Other.WeightedLatticeLevelSet
```

<a id="sym-1344195"></a>

## FKMLLevelSetElem::CloneElem

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 2450 · function

```
void FKMLLevelSetElem::CloneElem(const FKMLLevelSetElem & Other)
```

AST · строки 2450–2456

```
2452 Вызывает Super::CloneElem(Other)
2453 Записывает в MLLevelSet значение Other.MLLevelSet
2454 Записывает в NNESignedDistanceModelData значение Other.NNESignedDistanceModelData
2455 Записывает в NNEIncorrectZoneModelData значение Other.NNEIncorrectZoneModelData
```

<a id="sym-1344196"></a>

## FKSkinnedTriangleMeshElem::CloneElem

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 2458 · function

```
void FKSkinnedTriangleMeshElem::CloneElem(const FKSkinnedTriangleMeshElem & Other)
```

AST · строки 2458–2462

```
2460 Вызывает Super::CloneElem(Other)
2461 Записывает в SkinnedTriangleMesh значение Other.SkinnedTriangleMesh
```

<a id="sym-1344197"></a>

## FBodySetupObjectTextFactory::CanCreateClass

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 2466 · function

```
bool FBodySetupObjectTextFactory::CanCreateClass(UClass * InObjectClass,bool & bOmitSubObjs) const
```

AST · строки 2466–2469

```
2468 Возвращает (InObjectClass->IsChildOf<UBodySetup>())
```

<a id="sym-1344198"></a>

## FBodySetupObjectTextFactory::ProcessConstructedObject

Source/Runtime/Engine/Private/PhysicsEngine/BodySetup.cpp, строка 2471 · function

```
void FBodySetupObjectTextFactory::ProcessConstructedObject(UObject * NewObject)
```

AST · строки 2471–2478

```
2473 Вызывает check(NewObject)
2474 Если (NewObject->IsA<UBodySetup>())
2476   Вызывает NewBodySetups.Add(Cast<UBodySetup>(NewObject))
```

<a id="sym-1344199"></a>

## BodyUtils::KgPerM3ToKgPerCm3

Source/Runtime/Engine/Private/PhysicsEngine/BodyUtils.cpp, строка 21 · function

```
float BodyUtils::KgPerM3ToKgPerCm3(float KgPerM3)
```

AST · строки 21–27

```
25 Объявляет — const float M3ToCm3Inv = 1.f / (100.f * 100.f * 100.f);
26 Возвращает KgPerM3 * M3ToCm3Inv
```

<a id="sym-1344200"></a>

## BodyUtils::gPerCm3ToKgPerCm3

Source/Runtime/Engine/Private/PhysicsEngine/BodyUtils.cpp, строка 29 · function

```
float BodyUtils::gPerCm3ToKgPerCm3(float gPerCm3)
```

AST · строки 29–35

```
33 Объявляет — const float gToKG = 1.f / 1000.f;
34 Возвращает gPerCm3 * gToKG
```

<a id="sym-1344201"></a>

## BodyUtils::GetBodyInstanceDensity

Source/Runtime/Engine/Private/PhysicsEngine/BodyUtils.cpp, строка 37 · function

```
float BodyUtils::GetBodyInstanceDensity(const FBodyInstance * OwningBodyInstance)
```

AST · строки 37–46

```
40 Объявляет — float DensityKGPerCubicUU = 1.0f;
41 Если (UPhysicalMaterial* PhysMat = OwningBodyInstance->GetSimplePhysicalMaterial())
43   Записывает в DensityKGPerCubicUU значение FMath::Max(KgPerM3ToKgPerCm3(0.09f), gPerCm3ToKgPerCm3(PhysMat->Density))
45 Возвращает DensityKGPerCubicUU
```

<a id="sym-1344202"></a>

## BodyUtils::ApplyMassPropertiesModifiers

Source/Runtime/Engine/Private/PhysicsEngine/BodyUtils.cpp, строка 48 · function

```
Chaos::FMassProperties BodyUtils::ApplyMassPropertiesModifiers(const FBodyInstance * OwningBodyInstance,Chaos::FMassProperties MassProps,const FTransform & MassModifierTransform,const bool bInertaScaleIncludeMass)
```

AST · строки 48–115

```
50 Объявляет — float OldMass = MassProps.Mass;
51 Объявляет — float NewMass = 0.f;
53 Если (OwningBodyInstance->bOverrideMass == false)
57   Объявляет — float RaiseMassToPower = 0.75f;
58   Если (UPhysicalMaterial* PhysMat = OwningBodyInstance->GetSimplePhysicalMaterial())
60     Записывает в RaiseMassToPower значение PhysMat->RaiseMassToPower
63   Объявляет — float UsePow = FMath::Clamp<float>(RaiseMassToPower, UE_KINDA_SMALL_NUMBER, 1.f);
64   Записывает в NewMass значение FMath::Pow(OldMass, UsePow)
67   Записывает в NewMass значение FMath::Max(OwningBodyInstance->MassScale * NewMass, 0.001f)
69 Иначе
71   Записывает в NewMass значение FMath::Max(OwningBodyInstance->GetMassOverride(), 0.001f)
74 Объявляет — float MassRatio = NewMass / OldMass;
75 Обновляет MassProps.Mass операцией *= с MassRatio
76 Обновляет MassProps.InertiaTensor операцией *= с MassRatio
78 Объявляет — Chaos::FVec3 COMNudgeInActorSpace = MassModifierTransform.TransformVector(OwningBodyInstance->COMNudge);
79 Обновляет MassProps.CenterOfMass операцией += с COMNudgeInActorSpace
90 Если (!(OwningBodyInstance->InertiaTensorScale - FVector::OneVector).IsNearlyZero(1e-3f))
92   Записывает в MassProps.InertiaTensor значение Chaos::Utilities::ComputeWorldSpaceInertia(MassProps.RotationOfMass, MassProps.InertiaTensor)
93   Записывает в MassProps.RotationOfMass значение Chaos::FRotation3::FromIdentity()
94   Записывает в MassProps.InertiaTensor значение Chaos::Utilities::ScaleInertia(MassProps.InertiaTensor, OwningBodyInstance->InertiaTensorScale, bInertaScaleIncludeMass)
95   Вызывает TransformToLocalSpace(MassProps)
102 Если (CVars::bPhysicsComNudgeAdjustInertia)
104   Записывает в MassProps.InertiaTensor значение Chaos::Utilities::ComputeWorldSpaceInertia(MassProps.RotationOfMass, MassProps.InertiaTensor)
105   Записывает в MassProps.RotationOfMass значение Chaos::FRotation3::FromIdentity()
107   Обновляет MassProps.InertiaTensor.M[0][0] операцией += с MassProps.Mass * COMNudgeInActorSpace.X * COMNudgeInActorSpace.X
108   Обновляет MassProps.InertiaTensor.M[1][1] операцией += с MassProps.Mass * COMNudgeInActorSpace.Y * COMNudgeInActorSpace.Y
109   Обновляет MassProps.InertiaTensor.M[2][2] операцией += с MassProps.Mass * COMNudgeInActorSpace.Z * COMNudgeInActorSpace.Z
111   Вызывает TransformToLocalSpace(MassProps)
114 Возвращает MassProps
```

<a id="sym-1344203"></a>

## BodyUtils::ComputeMassProperties

Source/Runtime/Engine/Private/PhysicsEngine/BodyUtils.cpp, строка 117 · function

```
Chaos::FMassProperties BodyUtils::ComputeMassProperties(const FBodyInstance * OwningBodyInstance,const TArray<FPhysicsShapeHandle> & Shapes,const FTransform & MassModifierTransform,const bool bInertaScaleIncludeMass)
```

AST · строки 117–128

```
120 Объявляет — Chaos::FMassProperties MassProps;
121 Вызывает ChaosInterface::CalculateMassPropertiesFromShapeCollection(MassProps, Shapes, GetBodyInstanceDensity(OwningBodyInstance))
124 Вызывает Chaos::TransformToLocalSpace(MassProps)
127 Возвращает ApplyMassPropertiesModifiers(OwningBodyInstance, MassProps, MassModifierTransform, bInertaScaleIncludeMass)
```

<a id="sym-1344204"></a>

## BodyUtils::ComputeMassProperties

Source/Runtime/Engine/Private/PhysicsEngine/BodyUtils.cpp, строка 130 · function

```
Chaos::FMassProperties BodyUtils::ComputeMassProperties(const FBodyInstance * OwningBodyInstance,const Chaos::FShapesArray & Shapes,const TArray<bool> & bContributesToMass,const FTransform & MassModifierTransform,const bool bInertaScaleIncludeMass)
```

AST · строки 130–141

```
133 Объявляет — Chaos::FMassProperties MassProps;
134 Вызывает ChaosInterface::CalculateMassPropertiesFromShapeCollection(MassProps, Shapes, bContributesToMass, GetBodyInstanceDensity(OwningBodyInstance))
137 Вызывает Chaos::TransformToLocalSpace(MassProps)
140 Возвращает ApplyMassPropertiesModifiers(OwningBodyInstance, MassProps, MassModifierTransform, bInertaScaleIncludeMass)
```

<a id="sym-1344205"></a>

## BodyUtils::ComputeMassProperties

Source/Runtime/Engine/Private/PhysicsEngine/BodyUtils.h, строка 27 · prototype

```
Chaos::FMassProperties BodyUtils::ComputeMassProperties(const FBodyInstance * OwningBodyInstance,const TArray<FPhysicsShapeHandle> & Shapes,const FTransform & MassModifierTransform,const bool bInertaScaleIncludeMass=false)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344203)

Комментарий исходника

```
Computes and adds the mass properties (inertia, com, etc...) based on the mass settings of the body instance. 
The inertia returned will be diagonal, and there may be a non-identity rotation of mass.
Note: this includes a call to ModifyMassProperties, so the BodyInstance modifiers will be included in the calculation.
```

<a id="sym-1344206"></a>

## BodyUtils::ComputeMassProperties

Source/Runtime/Engine/Private/PhysicsEngine/BodyUtils.h, строка 28 · prototype

```
Chaos::FMassProperties BodyUtils::ComputeMassProperties(const FBodyInstance * OwningBodyInstance,const Chaos::FShapesArray & Shapes,const TArray<bool> & bContributesToMass,const FTransform & MassModifierTransform,const bool bInertaScaleIncludeMass=false)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344204)

<a id="sym-1344207"></a>

## AClusterUnionActor::AClusterUnionActor

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionActor.cpp, строка 8 · function

```
AClusterUnionActor::AClusterUnionActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–17

```
9 Инициализирует — : AActor(ObjectInitializer)
11 Записывает в ClusterUnion значение CreateDefaultSubobject<UClusterUnionComponent>(TEXT("ClusterUnion"))
12 Вызывает SetRootComponent(ClusterUnion)
14 Вызывает SetRemoteRoleForBackwardsCompat(ROLE_SimulatedProxy)
15 Записывает в bReplicates значение true
16 Вызывает SetReplicatingMovement(true)
```

<a id="sym-1344208"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 23 · prototype

```
DEFINE_LOG_CATEGORY(LogClusterUnion)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1344209"></a>

## __anonf48b461e0111::TClusterUnionAABBTreeStorageTraits::InitPayloadToInfo

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 58 · function

```
void __anonf48b461e0111::TClusterUnionAABBTreeStorageTraits::InitPayloadToInfo(PayloadToInfoType & PayloadToInfo)
```

AST · строки 58–62

```
60 Вызывает ensureMsgf(PayloadToInfo.Num() == 0, TEXT("Expected an empty map in InitPayloadToInfo, this will incur a rehash of %d elems"), PayloadToInfo.Num())
61 Вызывает PayloadToInfo.ResizeHashBuckets(HashTableBucketsSize)
```

<a id="sym-1344210"></a>

## __anonf48b461e0111::CreateEmptyAccelerationStructure

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 73 · function

```
TUniquePtr<Chaos::ISpatialAcceleration<FExternalSpatialAccelerationPayload,Chaos::FReal,3>> __anonf48b461e0111::CreateEmptyAccelerationStructure()
```

AST · строки 73–87

```
75 Объявляет — FAccelerationStructure* Structure = new FAccelerationStructure{ FAccelerationStructure::EmptyInit{}, FAccelerationStructure::DefaultMaxChildrenInLeaf, FAccelerationStructure::DefaultMaxTreeDepth, FAccelerationStructure::DefaultMaxPayloadBounds, FAccelerationStructure::DefaultMaxNumToProcess, true, false };
85 Вызывает check(Structure != nullptr)
86 Возвращает TUniquePtr<Chaos::ISpatialAcceleration<FExternalSpatialAccelerationPayload, Chaos::FReal, 3>>(Structure)
```

<a id="sym-1344211"></a>

## __anonf48b461e0111::GetWorldBoundsForParticle

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 89 · function

```
FBox __anonf48b461e0111::GetWorldBoundsForParticle(const Chaos::FPBDRigidParticle * Particle)
```

AST · строки 89–103

```
91 Если (!Particle)
93   Возвращает FBox(ForceInit)
96 Если (const Chaos::FImplicitObjectRef Geometry = Particle->GetGeometry(); Geometry && Geometry->HasBoundingBox())
98   Объявляет — const Chaos::FAABB3 WorldBox = Geometry->CalculateTransformedBounds(Chaos::TRigidTransform<Chaos::FReal, 3>(Particle->X(), Particle->R()));
99   Возвращает FBox{ WorldBox.Min(), WorldBox.Max() }
102 Возвращает FBox(ForceInit)
```

<a id="sym-1344212"></a>

## UClusterUnionComponent::UClusterUnionComponent

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 106 · function

```
UClusterUnionComponent::UClusterUnionComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 106–118

```
107 Инициализирует — : UPrimitiveComponent(ObjectInitializer)
109 Записывает в PhysicsProxy значение nullptr
110 Вызывает SetIsReplicatedByDefault(true)
111 Записывает в bComputeBoundsOnceForGame значение false
112 Записывает в bHasCachedLocalBounds значение false
113 Ветка препроцессора — #if WITH_EDITORONLY_DATA
114   Записывает в bVisualizeComponent значение true
116 Записывает в GravityGroupIndexOverride значение INDEX_NONE
117 Записывает в bEnableDamageFromCollision значение true
```

<a id="sym-1344213"></a>

## UClusterUnionComponent::~UClusterUnionComponent

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 120 · function

```
UClusterUnionComponent::~UClusterUnionComponent()
```

AST · строки 120–127

```
122 Вызывает ensureMsgf( !PhysicsProxy, TEXT("ClusterUnionComponent %s destroyed while still attached to physics proxy. " "BeginDestroy() might be overridden without a base class call."), *GetName())
```

<a id="sym-1344214"></a>

## UClusterUnionComponent::GetChaosScene

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 129 · function

```
FPhysScene_Chaos * UClusterUnionComponent::GetChaosScene() const
```

AST · строки 129–138

```
131 Если (AActor* Owner = GetOwner(); Owner && Owner->GetWorld())
133   Возвращает Owner->GetWorld()->GetPhysicsScene()
136 Вызывает check(GWorld)
137 Возвращает GWorld->GetPhysicsScene()
```

<a id="sym-1344215"></a>

## UClusterUnionComponent::AddComponentToCluster

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 141 · function

```
void UClusterUnionComponent::AddComponentToCluster(UPrimitiveComponent * InComponent,const TArray<int32> & BoneIds,bool bRebuildGeometry)
```

AST с фрагментами · строки 141–271

```
143 Вызывает SCOPE_CYCLE_COUNTER(STAT_ClusterUnionComponent_AddComponentToCluster)
145 Если (!InComponent || !PhysicsProxy || !InComponent->GetWorld())
147   Завершает вызов без значения
150 Объявляет — TObjectKey<UPrimitiveComponent> ComponentKey(InComponent);
152 Объявляет — FClusterUnionPendingAddData PendingData;
154 Если (!InComponent->HasValidPhysicsState())
156   Если (!PendingComponentsToAdd.Contains(ComponentKey))
158     Вызывает Algo::Transform(BoneIds, PendingData.BonesData, [](int32 BoneID){ return FClusterUnionBoneData(BoneID); })
161     Вызывает PendingComponentsToAdd.Add(ComponentKey, PendingData)
162     Вызывает InComponent->OnComponentPhysicsStateChanged.AddDynamic(this, &UClusterUnionComponent::HandleComponentPhysicsStateChange)
164   Завершает вызов без значения
167 Вызывает PendingComponentsToAdd.Remove(ComponentKey)
169 Объявляет — TArray<Chaos::FPhysicsObjectHandle> AllObjects = InComponent->GetAllPhysicsObjects();
170 Объявляет — FLockedWritePhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockWrite(AllObjects);
172 Объявляет — TArray<Chaos::FPhysicsObjectHandle> Objects;
173 Если (BoneIds.IsEmpty())
175   Записывает в Objects значение AllObjects
177 Иначе
179   Вызывает Objects.Reserve(BoneIds.Num())
180   Перебор — for (int32 Id : BoneIds)
182     Вызывает Objects.Add(InComponent->GetPhysicsObjectById(Id))
186 Если (BoneIds.IsEmpty())
188   Записывает в Objects значение Objects.FilterByPredicate( [&Interface](Chaos::FPhysicsObjectHandle Handle) { return !Interface->AreAllDisabled({ &Handle, 1 }); } )
196 Если (Objects.IsEmpty())
198   Вызывает UE_LOGF(LogClusterUnion, Warning, "Trying to add a component [%p] with no physics objects to a cluster union...ignoring", InComponent)
202 Вызывает PendingData.BonesData.Empty(Objects.Num())
208 Объявляет — TArray<FTransform> ChildToParents;
209 Вызывает ChildToParents.Reserve(Objects.Num())
211 Объявляет — const FTransform CurrentComponentTransform = GetComponentTransform();
213 Объявляет — const bool bHasKinematicObject = !Interface->AreAllDynamicOrSleeping(Objects);
214 Перебор — for (Chaos::FPhysicsObjectHandle Object : Objects)
216   Если (Chaos::FPBDRigidParticle* Particle = Interface->GetRigidParticle(Object))
218     Объявляет — const int32 BoneId = Chaos::FPhysicsObjectInterface::GetId(Object);
219     Если (BoneId == INDEX_NONE)
221       Переходит к следующей итерации — continue;
223     Объявляет — FClusterUnionBoneData BoneData;
224     Записывает в BoneData.ID значение BoneId
225     Записывает в BoneData.ParticleID значение Particle ? Particle->UniqueIdx() : Chaos::FUniqueIdx()
227     Вызывает PendingData.BonesData.Add(BoneData)
229     Если (AccelerationStructure)
231       Объявляет — const FBox HandleBounds = GetWorldBoundsForParticle(Particle);
232       Объявляет — FExternalSpatialAccelerationPayload Handle;
233       Вызывает Handle.Initialize(ComponentKey, BoneData.ID, BoneData.ParticleID)
234       Если (ensure(Handle.IsValid()))
236         Вызывает AccelerationStructure->UpdateElement(Handle, Chaos::TAABB<Chaos::FReal, 3>{HandleBounds.Min, HandleBounds.Max}, HandleBounds.IsValid != 0)
240     Объявляет — const FTransform CurrentParticleTransform = Interface->GetTransform(Object);
241     Вызывает ChildToParents.Add(CurrentParticleTransform.GetRelativeTransform(CurrentComponentTransform))
245 Если (!ChildToParents.IsEmpty())
248   Если (bHasKinematicObject && PendingComponentSync.IsEmpty() && PerComponentData.IsEmpty())
250     Объявляет — Chaos::FPhysicsObjectHandle SelfHandle = PhysicsProxy->GetPhysicsObjectHandle();
251     Вызывает Interface->ForceKinematic( { &SelfHandle, 1 })
256   Вызывает InComponent->OnComponentPhysicsStateChanged.AddUniqueDynamic(this, &UClusterUnionComponent::HandleComponentPhysicsStateChangePostAddIntoClusterUnion)
258   Если (bRebuildGeometry)
260     Вызывает AddGTParticleGeometry(Objects)
263   Вызывает PendingComponentSync.Add(ComponentKey, PendingData)
265   Вызывает PhysicsProxy->AddPhysicsObjects_External(Objects)
267   Объявляет — TArray<int32> BoneIDs;
268   Вызывает GetBoneIDsFromComponentData(BoneIDs, PendingData)
269   Вызывает ForceSetChildToParent(InComponent, BoneIDs, ChildToParents)
```

<a id="sym-1344216"></a>

## UClusterUnionComponent::AddComponentToCluster::__anonf48b461e0202

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 158 · function

```
UClusterUnionComponent::AddComponentToCluster::__anonf48b461e0202(int32 BoneID)
```

Лямбда AST · строки 158–158

```
158 Захват лямбды — []
158 Возвращает FClusterUnionBoneData(BoneID)
```

<a id="sym-1344217"></a>

## UClusterUnionComponent::AddComponentToCluster::__anonf48b461e0302

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 190 · function

```
UClusterUnionComponent::AddComponentToCluster::__anonf48b461e0302(Chaos::FPhysicsObjectHandle Handle)
```

Лямбда AST · строки 190–192

```
189 Захват лямбды — [&Interface]
191 Возвращает !Interface->AreAllDisabled({ &Handle, 1 })
```

<a id="sym-1344218"></a>

## UClusterUnionComponent::RemoveComponentFromCluster

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 274 · function

```
void UClusterUnionComponent::RemoveComponentFromCluster(UPrimitiveComponent * InComponent)
```

AST · строки 274–359

```
276 Вызывает SCOPE_CYCLE_COUNTER(STAT_ClusterUnionComponent_RemoveComponentFromCluster)
278 Если (!InComponent || !PhysicsProxy)
280   Завершает вызов без значения
283 Объявляет — const TObjectKey<UPrimitiveComponent> RemovedComponentKey(InComponent);
284 Объявляет — const int32 NumRemoved = PendingComponentsToAdd.Remove(RemovedComponentKey);
285 Если (NumRemoved > 0)
288   Завершает вызов без значения
294 Если (FClusterUnionPendingAddData* PendingData = PendingComponentSync.Find(InComponent))
296   Если (AccelerationStructure)
298     Перебор — for (const FClusterUnionBoneData BoneData : PendingData->BonesData)
300       Объявляет — FExternalSpatialAccelerationPayload Payload;
301       Вызывает Payload.Initialize(RemovedComponentKey, BoneData.ID, BoneData.ParticleID)
302       Если (ensure(Payload.IsValid()))
304         Вызывает AccelerationStructure->RemoveElement(Payload)
309   Вызывает PendingComponentSync.Remove(InComponent)
312 Объявляет — TSet<Chaos::FPhysicsObjectHandle> PhysicsObjectsToRemove;
314 Объявляет — FLockedWritePhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockWrite(GetWorld()->GetPhysicsScene());
316 Если (FClusteredComponentData* ComponentData = PerComponentData.Find(InComponent))
321   Записывает в ComponentData->bPendingDeletion значение true
323   Если (InComponent->HasValidPhysicsState())
325     Объявляет — TArray<int32> BoneIDs;
326     Вызывает GetBoneIDsFromComponentData(BoneIDs, *ComponentData)
327     Записывает в PhysicsObjectsToRemove значение TSet<Chaos::FPhysicsObjectHandle>{ GetAllPhysicsObjectsById(InComponent, BoneIDs) }
330   Если (IsAuthority())
332     Если (UClusterUnionReplicatedProxyComponent* Component = ComponentData->ReplicatedProxyComponent.Get())
334       Вызывает Component->MarkPendingDeletion()
338   Если (AccelerationStructure)
340     Перебор — for (const FClusterUnionBoneData& BoneData : ComponentData->BonesData)
342       Объявляет — FExternalSpatialAccelerationPayload Payload;
343       Вызывает Payload.Initialize(RemovedComponentKey, BoneData.ID, BoneData.ParticleID)
344       Если (ensure(Payload.IsValid()))
346         Вызывает AccelerationStructure->RemoveElement(Payload)
353   Если (!PhysicsObjectsToRemove.IsEmpty())
355     Вызывает PhysicsProxy->RemovePhysicsObjects_External(PhysicsObjectsToRemove)
356     Вызывает RemoveGTParticleGeometry(PhysicsObjectsToRemove)
```

<a id="sym-1344219"></a>

## UClusterUnionComponent::RemoveComponentBonesFromCluster

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 362 · function

```
void UClusterUnionComponent::RemoveComponentBonesFromCluster(UPrimitiveComponent * InComponent,const TArray<int32> & BoneIds)
```

AST · строки 362–468

```
364 Если (!InComponent || !PhysicsProxy)
366   Завершает вызов без значения
369 Объявляет — TObjectKey<UPrimitiveComponent> ComponentKey(InComponent);
373 Если (FClusterUnionPendingAddData* PendingAdd = PendingComponentsToAdd.Find(ComponentKey))
375   Перебор — for (int32 BoneId : BoneIds)
377     Вызывает PendingAdd->BonesData.Remove(FClusterUnionBoneData(BoneId))
380   Если (PendingAdd->BonesData.IsEmpty())
382     Вызывает PendingComponentsToAdd.Remove(ComponentKey)
386   Завершает вызов без значения
392 Если (FClusterUnionPendingAddData* PendingData = PendingComponentSync.Find(ComponentKey))
394   Если (AccelerationStructure)
396     Перебор — for (int32 BoneId : BoneIds)
398       Объявляет — FExternalSpatialAccelerationPayload Payload;
399       Вызывает Payload.Initialize(ComponentKey, BoneId)
400       Если (ensure(Payload.IsValid()))
402         Вызывает AccelerationStructure->RemoveElement(Payload)
407   Перебор — for (int32 BoneId : BoneIds)
409     Вызывает PendingData->BonesData.Remove(FClusterUnionBoneData(BoneId))
412   Если (PendingData->BonesData.IsEmpty())
414     Вызывает PendingComponentSync.Remove(ComponentKey)
418 Объявляет — TSet<Chaos::FPhysicsObjectHandle> PhysicsObjectsToRemove;
419 Если (FClusteredComponentData* ComponentData = PerComponentData.Find(ComponentKey))
421   Цикл — for (TArray<FClusterUnionBoneData>::TIterator RemoveBoneDataIterator = ComponentData->BonesData.CreateIterator(); RemoveBoneDataIterator; ++RemoveBoneDataIterator)
423     Если (AccelerationStructure)
425       Объявляет — FExternalSpatialAccelerationPayload Payload;
426       Вызывает Payload.Initialize(InComponent, RemoveBoneDataIterator->ID, RemoveBoneDataIterator->ParticleID)
427       Если (ensure(Payload.IsValid()))
429         Вызывает AccelerationStructure->RemoveElement(Payload)
433     Вызывает RemoveBoneDataIterator.RemoveCurrent()
436   Если (InComponent->HasValidPhysicsState())
438     Записывает в PhysicsObjectsToRemove значение TSet<Chaos::FPhysicsObjectHandle>{ GetAllPhysicsObjectsById(InComponent, BoneIds) }
443   Если (!PhysicsObjectsToRemove.IsEmpty())
445     Вызывает PhysicsProxy->RemovePhysicsObjects_External(PhysicsObjectsToRemove)
446     Вызывает RemoveGTParticleGeometry(PhysicsObjectsToRemove)
449   Если (ComponentData->BonesData.IsEmpty())
454     Записывает в ComponentData->bPendingDeletion значение true
456     Если (IsAuthority())
458       Если (UClusterUnionReplicatedProxyComponent* Component = ComponentData->ReplicatedProxyComponent.Get())
460         Вызывает Component->MarkPendingDeletion()
464     Вызывает PerComponentData.Remove(ComponentKey)
```

<a id="sym-1344220"></a>

## UClusterUnionComponent::AddGTParticleGeometry

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 470 · function

```
void UClusterUnionComponent::AddGTParticleGeometry(const TArray<Chaos::FPhysicsObjectHandle> & PhysicsObjects)
```

AST · строки 470–516

```
472 Если (!PhysicsProxy)
474   Завершает вызов без значения
478 Объявляет — FLockedWritePhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockWrite(GetWorld()->GetPhysicsScene());
480 Объявляет — TArray<Chaos::FImplicitObjectPtr> ImplicitObjects;
481 Объявляет — TArray<Chaos::FPBDRigidParticle*> ShapeParticles;
483 Объявляет — const FTransform ClusterWorldTM = GetComponentTransform();
484 Перебор — for (Chaos::FPhysicsObjectHandle PhysicsObject : PhysicsObjects)
486   Объявляет — const int32 BoneId = Chaos::FPhysicsObjectInterface::GetId(PhysicsObject);
487   Если (BoneId == INDEX_NONE)
489     Переходит к следующей итерации — continue;
492   Объявляет — Chaos::FPBDRigidParticle* RigidParticle = Interface->GetRigidParticle(PhysicsObject);
493   Если (RigidParticle && RigidParticle->GetGeometry())
495     Объявляет — const FTransform ChildWorldTM{ RigidParticle->R(), RigidParticle->X() };
496     Объявляет — const FTransform Frame = ChildWorldTM.GetRelativeTransform(ClusterWorldTM);
497     Вызывает ImplicitObjects.Add(Chaos::FImplicitObjectPtr(Chaos::FClusterUnionManager::CreateTransformGeometryForClusterUnion<Chaos::EThreadContext::External>(RigidParticle, Frame)))
498     Вызывает ShapeParticles.Add(RigidParticle)
501 Если (!ImplicitObjects.IsEmpty() && PhysicsProxy->GetParticle_External())
503   Объявляет — const Chaos::FImplicitObjectRef ExistingGeometry = PhysicsProxy->GetParticle_External()->GetGeometry();
504   Если (ExistingGeometry == nullptr || ExistingGeometry->GetType() != Chaos::ImplicitObjectType::Union)
506     Объявляет — Chaos::FImplicitObjectUnion* NewGeometry = ImplicitObjects.IsEmpty() ? new Chaos::FImplicitObjectUnionClustered() : new Chaos::FImplicitObjectUnion(MoveTemp(ImplicitObjects));
507     Вызывает NewGeometry->SetAllowBVH(true)
509     Вызывает PhysicsProxy->SetGeometry_External(Chaos::FImplicitObjectPtr(NewGeometry), ShapeParticles)
511   Иначе
513     Вызывает PhysicsProxy->MergeGeometry_External(MoveTemp(ImplicitObjects), ShapeParticles)
```

<a id="sym-1344221"></a>

## UClusterUnionComponent::RemoveGTParticleGeometry

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 518 · function

```
void UClusterUnionComponent::RemoveGTParticleGeometry(const TSet<Chaos::FPhysicsObjectHandle> & PhysicsObjects)
```

AST · строки 518–555

```
520 Если (!PhysicsProxy)
522   Завершает вызов без значения
524 Объявляет — TArray<Chaos::FPhysicsObjectHandle> ArrayObjects;
525 Вызывает ArrayObjects.SetNum(PhysicsObjects.Num())
527 Перебор — for(Chaos::FPhysicsObjectHandle PhysicsObject : PhysicsObjects)
529   Вызывает ArrayObjects.Add(PhysicsObject)
533 Объявляет — FLockedWritePhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockWrite(GetWorld()->GetPhysicsScene());
535 Объявляет — TArray<Chaos::FPBDRigidParticle*> ShapeParticles;
536 Перебор — for (Chaos::FPhysicsObjectHandle PhysicsObject : PhysicsObjects)
538   Объявляет — const int32 BoneId = Chaos::FPhysicsObjectInterface::GetId(PhysicsObject);
539   Если (BoneId == INDEX_NONE)
541     Переходит к следующей итерации — continue;
544   Объявляет — Chaos::FPBDRigidParticle* RigidParticle = Interface->GetRigidParticle(PhysicsObject);
545   Если (RigidParticle && RigidParticle->GetGeometry())
547     Вызывает ShapeParticles.Add(RigidParticle)
551 Если (!ShapeParticles.IsEmpty() && PhysicsProxy->GetParticle_External())
553   Вызывает PhysicsProxy->RemoveShapes_External(ShapeParticles)
```

<a id="sym-1344222"></a>

## UClusterUnionComponent::ForceRebuildGTParticleGeometry

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 557 · function

```
void UClusterUnionComponent::ForceRebuildGTParticleGeometry()
```

AST · строки 557–611

```
559 Если (!PhysicsProxy)
561   Завершает вызов без значения
565 Объявляет — FLockedReadPhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockRead(GetWorld()->GetPhysicsScene());
567 Объявляет — const FTransform ClusterWorldTM = GetComponentTransform();
568 Объявляет — TArray<UPrimitiveComponent*> Components = GetAllCurrentChildComponents();
571 Объявляет — TArray<Chaos::FImplicitObjectPtr> Objects;
572 Объявляет — TArray<Chaos::FPBDRigidParticle*> Particles;
575 Вызывает Objects.Reserve(Components.Num())
576 Вызывает Particles.Reserve(Components.Num())
578 Перебор — for (UPrimitiveComponent* Child : Components)
580   Вызывает check(Child != nullptr)
581   Объявляет — TArray<int32> BoneIds = GetAddedBoneIdsForComponent(Child);
582   Объявляет — TArray<Chaos::FPhysicsObjectHandle> PhysicsObjects;
583   Вызывает PhysicsObjects.Reserve(BoneIds.Num())
584   Перебор — for (int32 Id : BoneIds)
586     Вызывает PhysicsObjects.Add(Child->GetPhysicsObjectById(Id))
589   Перебор — for (Chaos::FPBDRigidParticle* Particle : Interface->GetAllRigidParticles(PhysicsObjects))
591     Если (Particle && Particle->GetGeometry())
593       Объявляет — const FTransform ChildWorldTM{ Particle->R(), Particle->X() };
594       Объявляет — const FTransform Frame = ChildWorldTM.GetRelativeTransform(ClusterWorldTM);
595       Вызывает Objects.Add(Chaos::FImplicitObjectPtr(Chaos::FClusterUnionManager::CreateTransformGeometryForClusterUnion<Chaos::EThreadContext::External>(Particle, Frame)))
596       Вызывает Particles.Add(Particle)
602 Если (Particles.Num() == 0)
604   Завершает вызов без значения
607 Объявляет — Chaos::FImplicitObjectUnion* NewGeometry = Objects.IsEmpty() ? new Chaos::FImplicitObjectUnionClustered() : new Chaos::FImplicitObjectUnion(MoveTemp(Objects));
608 Вызывает NewGeometry->SetAllowBVH(true)
610 Вызывает PhysicsProxy->SetGeometry_External(Chaos::FImplicitObjectPtr(NewGeometry), Particles)
```

<a id="sym-1344223"></a>

## UClusterUnionComponent::GetSpatialAcceleration

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 613 · function

```
const UClusterUnionComponent::FSpatialAcceleration * UClusterUnionComponent::GetSpatialAcceleration() const
```

Возвращает результат AccelerationStructure.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 613–616

```
615 Возвращает AccelerationStructure.Get()
```

<a id="sym-1344224"></a>

## UClusterUnionComponent::GetPrimitiveComponents

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 618 · function

```
TArray<UPrimitiveComponent * > UClusterUnionComponent::GetPrimitiveComponents()
```

AST · строки 618–629

```
620 Объявляет — TArray<UPrimitiveComponent*> PrimitiveComponents;
621 Вызывает PrimitiveComponents.Reserve(PerComponentData.Num())
623 Цикл — for (auto Iter = PerComponentData.CreateIterator(); Iter; ++Iter)
625   Вызывает PrimitiveComponents.Add(Iter.Key().ResolveObjectPtr())
628 Возвращает PrimitiveComponents
```

<a id="sym-1344225"></a>

## UClusterUnionComponent::GetActors

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 631 · function

```
TArray<AActor * > UClusterUnionComponent::GetActors()
```

AST · строки 631–642

```
633 Объявляет — TArray<AActor*> Actors;
634 Вызывает Actors.Reserve(ActorToComponents.Num())
636 Цикл — for (auto Iter = ActorToComponents.CreateIterator(); Iter; ++Iter)
638   Вызывает Actors.Add(Iter.Key().ResolveObjectPtr())
641 Возвращает Actors
```

<a id="sym-1344226"></a>

## UClusterUnionComponent::SetIsAnchored

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 644 · function

```
void UClusterUnionComponent::SetIsAnchored(bool bIsAnchored)
```

AST · строки 644–654

```
647 Вызывает ensure(false)
648 Если (!PhysicsProxy)
650   Завершает вызов без значения
653 Вызывает PhysicsProxy->SetIsAnchored_External(bIsAnchored)
```

<a id="sym-1344227"></a>

## UClusterUnionComponent::IsAnchored

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 656 · function

```
bool UClusterUnionComponent::IsAnchored() const
```

AST · строки 656–664

```
658 Если (!PhysicsProxy)
660   Возвращает false
663 Возвращает PhysicsProxy->IsAnchored_External()
```

<a id="sym-1344228"></a>

## UClusterUnionComponent::SetEnableDamageFromCollision

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 666 · function

```
void UClusterUnionComponent::SetEnableDamageFromCollision(bool bValue)
```

AST · строки 666–674

```
668 Записывает в bEnableDamageFromCollision значение bValue
670 Если (PhysicsProxy)
672   Вызывает PhysicsProxy->SetEnableStrainOnCollision_External(bValue)
```

<a id="sym-1344229"></a>

## UClusterUnionComponent::IsAuthority

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 676 · function

```
bool UClusterUnionComponent::IsAuthority() const
```

AST · строки 676–700

```
678 Если (bUseLocalRoleForAuthorityCheck)
680   Если (AActor* Owner = GetOwner())
682     Возвращает Owner->GetLocalRole() == ROLE_Authority
685   Возвращает false
688 Объявляет — ENetMode Mode = GetNetMode();
689 Если (Mode == ENetMode::NM_Standalone)
691   Возвращает true
694 Если (AActor* Owner = GetOwner())
696   Возвращает Owner->GetLocalRole() == ROLE_Authority && Mode != NM_Client
699 Возвращает false
```

<a id="sym-1344230"></a>

## UClusterUnionComponent::OnCreatePhysicsState

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 702 · function

```
void UClusterUnionComponent::OnCreatePhysicsState()
```

AST · строки 702–806

```
704 Вызывает USceneComponent::OnCreatePhysicsState()
707 Если (PhysicsProxy)
709   Завершает вызов без значения
713 Записывает в BodyInstance.OwnerComponent значение this
716 Объявляет — const bool bValidWorld = GetWorld() && (GetWorld()->IsGameWorld() || GetWorld()->IsPreviewWorld());
717 Если (!bValidWorld)
719   Завершает вызов без значения
722 Объявляет — const FPhysicsPredictionSettings& PhysicsPredictionSettings = UPhysicsSettings::Get()->PhysicsPrediction;
723 Записывает в bPhysicsPredictionEnabled значение PhysicsPredictionSettings.bEnablePhysicsPrediction
726 Объявляет — Chaos::FClusterCreationParameters Parameters{ 0.3f, 100, false, false };
727 Записывает в Parameters.ConnectionMethod значение Chaos::FClusterCreationParameters::EConnectionMethod::PointImplicit
728 Записывает в Parameters.bEnableStrainOnCollision значение bEnableDamageFromCollision
730 Вызывает FChaosUserData::Set<UPrimitiveComponent>(&PhysicsUserData, this)
732 Объявляет — const bool bHasAuthority = GetOwner()->HasAuthority();
734 Объявляет — Chaos::FClusterUnionInitData InitData;
735 Записывает в InitData.UserData значение static_cast<void*>(&PhysicsUserData)
736 Записывает в InitData.ActorId значение GetOwner()->GetUniqueID()
737 Записывает в InitData.ComponentId значение GetUniqueID()
738 Записывает в InitData.InitialTransform значение GetComponentTransform()
739 Записывает в InitData.GravityGroupOverride значение GravityGroupIndexOverride
740 Записывает в InitData.bCCDEnabled значение BodyInstance.bUseCCD
741 Записывает в InitData.bMACDEnabled значение BodyInstance.GetUseMACD()
744 Записывает в InitData.bUnbreakable значение !bHasAuthority
747 Записывает в InitData.bCheckConnectivity значение bHasAuthority
748 Записывает в InitData.bGenerateConnectivityEdges значение bHasAuthority
750 Ветка препроцессора — #if CHAOS_DEBUG_NAME
751   Записывает в InitData.DebugName значение MakeShared<FString>(FString::Printf(TEXT("%s %s"), *AActor::GetDebugName(GetOwner()), *GetName()))
754 Записывает в PhysicsProxy значение new Chaos::FClusterUnionPhysicsProxy{ this, Parameters, InitData }
755 Вызывает PhysicsProxy->Initialize_External()
757 Если (FPhysScene_Chaos* Scene = GetChaosScene())
759   Вызывает Scene->AddObject(this, PhysicsProxy)
761   Если (BodyInstance.bNotifyRigidBodyCollision)
763     Вызывает Scene->RegisterForCollisionEvents(this)
767 Если (bUseClusterUnionAccelerationStructure)
769   Записывает в AccelerationStructure значение CreateEmptyAccelerationStructure()
770   Вызывает check(AccelerationStructure != nullptr)
774 Если (IsAuthority())
776   Перебор — for (const FComponentReference& ComponentReference : ClusteredComponentsReferences)
778     Если (!ComponentReference.OtherActor.IsValid())
780       Переходит к следующей итерации — continue;
783     Вызывает AddComponentToCluster(Cast<UPrimitiveComponent>(ComponentReference.GetComponent(ComponentReference.OtherActor.Get())), {})
786 Иначе
790   Объявляет — const FTransform Transform = GetComponentTransform();
791   Вызывает PhysicsProxy->SetXR_External(Transform.GetLocation(), Transform.GetRotation())
795   Если (bApplyReplicatedRigidStateOnCreatePhysicsState)
797     Вызывает OnRep_RigidState()
805 Вызывает UE::PhysicsReplicationQuantization::NotifyComponentPhysicsState(this, /*bRegister*/true)
```

<a id="sym-1344231"></a>

## UClusterUnionComponent::OnDestroyPhysicsState

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 808 · function

```
void UClusterUnionComponent::OnDestroyPhysicsState()
```

AST · строки 808–836

```
810 Вызывает USceneComponent::OnDestroyPhysicsState()
813 Вызывает UE::PhysicsReplicationQuantization::NotifyComponentPhysicsState(this, /*bRegister*/false)
815 Если (!PhysicsProxy)
817   Завершает вызов без значения
822 Перебор — for (TPair<TObjectKey<UPrimitiveComponent>, FClusteredComponentData>& ComponentData : PerComponentData)
824   Вызывает HandleRemovedClusteredComponent(ComponentData.Key, ComponentData.Value)
827 Вызывает PerComponentData.Reset()
829 Если (FPhysScene_Chaos* Scene = GetChaosScene())
831   Вызывает Scene->RemoveObject(PhysicsProxy)
834 Записывает в PhysicsProxy значение nullptr
835 Вызывает AccelerationStructure.Reset()
```

<a id="sym-1344232"></a>

## UClusterUnionComponent::OnReceiveReplicatedState

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 838 · function

```
void UClusterUnionComponent::OnReceiveReplicatedState(const FVector X,const FQuat R,const FVector V,const FVector W)
```

AST · строки 838–840

```
839 Пустое тело функции.
```

<a id="sym-1344233"></a>

## UClusterUnionComponent::OnUpdateTransform

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 842 · function

```
void UClusterUnionComponent::OnUpdateTransform(EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

AST · строки 842–858

```
844 Вызывает USceneComponent::OnUpdateTransform(UpdateTransformFlags, Teleport)
846 Если (PhysicsProxy && !(UpdateTransformFlags & EUpdateTransformFlags::SkipPhysicsUpdate))
850   Объявляет — const FTransform Transform = GetComponentTransform();
851   Вызывает PhysicsProxy->SetXR_External(Transform.GetLocation(), Transform.GetRotation())
852   Если (Teleport == ETeleportType::ResetPhysics)
854     Вызывает PhysicsProxy->SetLinearVelocity_External(FVector::ZeroVector)
855     Вызывает PhysicsProxy->SetAngularVelocity_External(FVector::ZeroVector)
```

<a id="sym-1344234"></a>

## UClusterUnionComponent::CalcBounds

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 860 · function

```
FBoxSphereBounds UClusterUnionComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 860–879

```
862 Если (!bHasCachedLocalBounds)
864   Если (!PhysicsProxy)
866     Возвращает Super::CalcBounds(LocalToWorld)
868   Иначе
870     Объявляет — Chaos::FPhysicsObjectHandle Handle = PhysicsProxy->GetPhysicsObjectHandle();
871     Объявляет — FLockedReadPhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockRead({ &Handle, 1 });
872     Объявляет — FBoxSphereBounds NewBounds = Interface->GetBounds({ &Handle, 1 });
873     Записывает в bHasCachedLocalBounds значение true
874     Записывает в CachedLocalBounds значение NewBounds
878 Возвращает CachedLocalBounds.TransformBy(LocalToWorld)
```

<a id="sym-1344235"></a>

## UClusterUnionComponent::GetComponentVelocity

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 881 · function

```
FVector UClusterUnionComponent::GetComponentVelocity() const
```

AST · строки 881–891

```
883 Если (!PhysicsProxy)
885   Возвращает Super::GetComponentVelocity()
888 Объявляет — Chaos::FPhysicsObjectHandle PhysicsObject = PhysicsProxy->GetPhysicsObjectHandle();
889 Объявляет — FLockedReadPhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockRead({&PhysicsObject, 1});
890 Возвращает Interface->GetV(PhysicsObject)
```

<a id="sym-1344236"></a>

## UClusterUnionComponent::ShouldCreatePhysicsState

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 893 · function

```
bool UClusterUnionComponent::ShouldCreatePhysicsState() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 893–896

```
895 Возвращает true
```

<a id="sym-1344237"></a>

## UClusterUnionComponent::HasValidPhysicsState

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 898 · function

```
bool UClusterUnionComponent::HasValidPhysicsState() const
```

Результат определяет оператор != для левого операнда PhysicsProxy и правого операнда nullptr.

AST · строки 898–901

```
900 Возвращает PhysicsProxy != nullptr
```

<a id="sym-1344238"></a>

## UClusterUnionComponent::GetPhysicsObjectById

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 903 · function

```
Chaos::FPhysicsObject * UClusterUnionComponent::GetPhysicsObjectById(Chaos::FPhysicsObjectId Id) const
```

AST · строки 903–910

```
905 Если (!PhysicsProxy)
907   Возвращает nullptr
909 Возвращает PhysicsProxy->GetPhysicsObjectHandle()
```

<a id="sym-1344239"></a>

## UClusterUnionComponent::GetPhysicsObjectByName

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 912 · function

```
Chaos::FPhysicsObject * UClusterUnionComponent::GetPhysicsObjectByName(const FName & Name) const
```

Возвращает результат GetPhysicsObjectById с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 912–915

```
914 Возвращает GetPhysicsObjectById(0)
```

<a id="sym-1344240"></a>

## UClusterUnionComponent::GetAllPhysicsObjects

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 917 · function

```
TArray<Chaos::FPhysicsObject * > UClusterUnionComponent::GetAllPhysicsObjects() const
```

AST · строки 917–920

```
919 Возвращает { GetPhysicsObjectById(0) }
```

<a id="sym-1344241"></a>

## UClusterUnionComponent::GetIdFromGTParticle

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 922 · function

```
Chaos::FPhysicsObjectId UClusterUnionComponent::GetIdFromGTParticle(Chaos::FGeometryParticle * Particle) const
```

AST · строки 922–925

```
924 Возвращает 0
```

<a id="sym-1344242"></a>

## UClusterUnionComponent::HandleComponentPhysicsStateChange

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 927 · function

```
void UClusterUnionComponent::HandleComponentPhysicsStateChange(UPrimitiveComponent * ChangedComponent,EComponentPhysicsStateChange StateChange)
```

AST · строки 927–942

```
929 Если (!ChangedComponent || StateChange != EComponentPhysicsStateChange::Created)
931   Завершает вызов без значения
934 Вызывает ChangedComponent->OnComponentPhysicsStateChanged.RemoveDynamic(this, &UClusterUnionComponent::HandleComponentPhysicsStateChange)
936 Если (FClusterUnionPendingAddData* PendingData = PendingComponentsToAdd.Find(ChangedComponent))
938   Объявляет — TArray<int32> AsBoneIDs;
939   Вызывает GetBoneIDsFromComponentData(AsBoneIDs, *PendingData)
940   Вызывает AddComponentToCluster(ChangedComponent, AsBoneIDs)
```

<a id="sym-1344243"></a>

## UClusterUnionComponent::HandleComponentPhysicsStateChangePostAddIntoClusterUnion

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 944 · function

```
void UClusterUnionComponent::HandleComponentPhysicsStateChangePostAddIntoClusterUnion(UPrimitiveComponent * ChangedComponent,EComponentPhysicsStateChange StateChange)
```

AST · строки 944–953

```
946 Если (!ChangedComponent || StateChange != EComponentPhysicsStateChange::Destroyed)
948   Завершает вызов без значения
951 Вызывает ChangedComponent->OnComponentPhysicsStateChanged.RemoveDynamic(this, &UClusterUnionComponent::HandleComponentPhysicsStateChangePostAddIntoClusterUnion)
952 Вызывает RemoveComponentFromCluster(ChangedComponent)
```

<a id="sym-1344244"></a>

## UClusterUnionComponent::SyncClusterUnionFromProxy

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 956 · function

```
void UClusterUnionComponent::SyncClusterUnionFromProxy(const FTransform & NewTransform,TArray<TTuple<UPrimitiveComponent *,FTransform>> * OutNewComponents)
```

AST · строки 956–1122

```
958 Вызывает SCOPE_CYCLE_COUNTER(STAT_ClusterUnionComponent_SyncClusterUnionFromProxy)
961 Если (!PhysicsProxy || !GetWorld())
963   Завершает вызов без значения
966 Объявляет — FPhysScene* Scene = GetWorld()->GetPhysicsScene();
967 Если (!Scene)
969   Завершает вызов без значения
972 Если (IsAuthority())
975   Объявляет — const FClusterUnionReplicatedData NewReplicatedRigidState = { static_cast<uint8>(PhysicsProxy->GetObjectState_External()), PhysicsProxy->IsAnchored_External() };
982   Если (ReplicatedRigidState != NewReplicatedRigidState || bDirtyRigidStateOnlyIfChanged == false)
986     Если (bFlushNetDormancyOnSyncProxy)
988       Если (AActor* Owner = GetOwner())
990         Вызывает Owner->FlushNetDormancy()
994     Записывает в ReplicatedRigidState значение NewReplicatedRigidState
995     Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(UClusterUnionComponent, ReplicatedRigidState, this)
999 Объявляет — const Chaos::FClusterUnionSyncedData& FullData = PhysicsProxy->GetSyncedData_External();
1001 Объявляет — TArray<Chaos::FPBDRigidParticle*> ChildParticles;
1003 Если (FullData.bDidSyncGeometry)
1005   Вызывает ChildParticles.Reserve(FullData.ChildParticles.Num())
1008 Вызывает PerShapeComponentBone.Reset(FullData.ChildParticles.Num())
1013 Объявляет — TMap<FMappedComponentKey, FLocalBonesToTransformMap> MappedData;
1015 Если (bPreAllocateLocalBoneDataMap)
1017   Вызывает MappedData.Reserve(PerComponentData.Num())
1021 Объявляет — FLockedReadPhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockRead(GetWorld()->GetPhysicsScene());
1022 Перебор — for (const Chaos::FClusterUnionChildData& ChildData : FullData.ChildParticles)
1025   Объявляет — UPrimitiveComponent* Component = Scene->GetOwningComponent<UPrimitiveComponent>(ChildData.Proxy);
1026   Если (Component && reinterpret_cast<void*>(Component) == ChildData.CachedOwner)
1028     Объявляет — FMappedComponentKey WrappedComponentKey(Component);
1029     Объявляет — int32 PrevMappedDataNum = MappedData.Num();
1030     Объявляет — FLocalBonesToTransformMap& BoneIDToBoneData = MappedData.FindOrAdd(WrappedComponentKey);
1034     Если (bPreAllocateLocalBoneDataMap && PrevMappedDataNum < MappedData.Num())
1036       Если (FClusteredComponentData* ComponentData = PerComponentData.Find(WrappedComponentKey.ComponentKey))
1038         Если (!ComponentData->BonesData.IsEmpty())
1040           Вызывает BoneIDToBoneData.Reserve(ComponentData->BonesData.Num() * LocalBoneDataMapGrowFactor)
1045     Вызывает ensure(ChildData.BoneId != INDEX_NONE)
1046     Объявляет — Chaos::FPhysicsObjectHandle Handle = Component->GetPhysicsObjectById(ChildData.BoneId);
1047     Объявляет — Chaos::FPBDRigidParticle* Particle = Interface->GetRigidParticle(Handle);
1049     Если (FullData.bDidSyncGeometry)
1051       Вызывает ChildParticles.Add(Particle)
1054     Объявляет — FMappedBoneData MappedBoneData(Handle, Particle, Particle ? Particle->UniqueIdx() : Chaos::FUniqueIdx(), ChildData.ChildToParent);
1055     Вызывает BoneIDToBoneData.Add(ChildData.BoneId, MappedBoneData)
1057     Вызывает PerShapeComponentBone.Add({Component, ChildData.BoneId})
1059   Иначе
1061     Если (FullData.bDidSyncGeometry)
1063       Вызывает ChildParticles.Add(nullptr)
1066     Вызывает PerShapeComponentBone.Add({})
1073 Если (FullData.bDidSyncGeometry)
1075   Вызывает PhysicsProxy->ForceSetGeometryChildParticles_External(MoveTemp(ChildParticles))
1081 Перебор — for (const TPair<FMappedComponentKey, FLocalBonesToTransformMap>& Kvp : MappedData)
1083   Вызывает HandleAddOrModifiedClusteredComponent(Kvp.Key, Kvp.Value, NewTransform, OutNewComponents)
1087 Цикл — for (TMap<TObjectKey<UPrimitiveComponent>, FClusteredComponentData>::TIterator RemoveComponentDataIterator = PerComponentData.CreateIterator(); RemoveComponentDataIterator; ++RemoveComponentDataIterator)
1090   Объявляет — FMappedComponentKey MappedComponentKey(RemoveComponentDataIterator.Key(), nullptr);
1091   Если (!MappedData.Contains(MappedComponentKey))
1093     Вызывает HandleRemovedClusteredComponent(MappedComponentKey.ComponentKey, RemoveComponentDataIterator.Value())
1095     Вызывает RemoveComponentDataIterator.RemoveCurrent()
1099 Объявляет — const FBoxSphereBounds OldBounds = CachedLocalBounds;
1100 Записывает в bHasCachedLocalBounds значение false
1101 Вызывает UpdateBounds()
1105 Объявляет — const bool bIsSameBounds = OldBounds.Origin.Equals(CachedLocalBounds.Origin) && OldBounds.BoxExtent.Equals(CachedLocalBounds.BoxExtent) && (FMath::Abs(OldBounds.SphereRadius - CachedLocalBounds.SphereRadius) < UE_KINDA_SMALL_NUMBER);
1106 Если (!bIsSameBounds)
1108   Вызывает OnComponentBoundsChangedEvent.Broadcast(this, CachedLocalBounds)
1111 Если (OnClusterUnionPostSyncBodiesEvent.IsBound())
1113   Объявляет — TArray<TObjectPtr<UPrimitiveComponent>> PrimitiveComponents;
1114   Вызывает PrimitiveComponents.Reserve(PerComponentData.Num())
1116   Цикл — for (auto Iter = PerComponentData.CreateIterator(); Iter; ++Iter)
1118     Вызывает PrimitiveComponents.Add(Iter.Key().ResolveObjectPtr())
1120   Вызывает OnClusterUnionPostSyncBodiesEvent.Broadcast({ this,PrimitiveComponents })
```

<a id="sym-1344245"></a>

## UClusterUnionComponent::HandleAddOrModifiedClusteredComponent

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1124 · function

```
void UClusterUnionComponent::HandleAddOrModifiedClusteredComponent(const FMappedComponentKey & ChangedComponentData,const FLocalBonesToTransformMap & PerBoneChildToParent,const FTransform & NewTransform,TArray<TTuple<UPrimitiveComponent *,FTransform>> * OutNewComponents)
```

AST · строки 1124–1261

```
1126 Если (!ChangedComponentData.ComponentPtr || !ChangedComponentData.ComponentPtr->HasValidPhysicsState() || !ChangedComponentData.ComponentPtr->GetWorld())
1128   Завершает вызов без значения
1131 Объявляет — const bool bIsNew = !PerComponentData.Contains(ChangedComponentData.ComponentKey);
1132 Объявляет — FClusteredComponentData& ComponentData = PerComponentData.FindOrAdd(ChangedComponentData.ComponentKey);
1137 Если (bIsNew)
1139   Вызывает PendingComponentSync.Remove(ChangedComponentData.ComponentKey)
1144   Если (AActor* Owner = ChangedComponentData.ComponentPtr->GetOwner())
1146     Если (FClusteredActorData* Data = ActorToComponents.Find(Owner))
1148       Вызывает Data->Components.Add(ChangedComponentData.ComponentKey)
1150     Иначе
1152       Объявляет — FClusteredActorData NewData;
1153       Вызывает NewData.Components.Add(ChangedComponentData.ComponentKey)
1154       Записывает в NewData.bWasReplicatingMovement значение Owner->IsReplicatingMovement()
1155       Вызывает ActorToComponents.Add(Owner, NewData)
1157       Если (IsAuthority() && Owner != GetOwner())
1159         Вызывает Owner->SetReplicatingMovement(false)
1163     Записывает в ComponentData.Owner значение Owner
1166   Записывает в ComponentData.bWasReplicating значение ChangedComponentData.ComponentPtr->GetIsReplicated()
1167   Если (IsAuthority())
1169     Если (AActor* Owner = ChangedComponentData.ComponentPtr->GetOwner())
1173       Объявляет — TObjectPtr<UClusterUnionReplicatedProxyComponent> ReplicatedProxy = NewObject<UClusterUnionReplicatedProxyComponent>(Owner);
1174       Если (ensure(ReplicatedProxy))
1176         Вызывает ReplicatedProxy->RegisterComponent()
1177         Вызывает ReplicatedProxy->SetParentClusterUnion(this)
1178         Вызывает ReplicatedProxy->SetChildClusteredComponent(ChangedComponentData.ComponentPtr)
1179         Вызывает ReplicatedProxy->SetIsReplicated(true)
1182       Записывает в ComponentData.ReplicatedProxyComponent значение ReplicatedProxy
1187 Объявляет — TArray<FClusterUnionBoneData> RemovedBoneIDs;
1188 Вызывает RemovedBoneIDs.Reserve(ComponentData.BonesData.Num())
1190 Перебор — for (const FClusterUnionBoneData& BoneData : ComponentData.BonesData)
1192   Если (!PerBoneChildToParent.Contains(BoneData.ID))
1196     Если (AccelerationStructure)
1198       Объявляет — FExternalSpatialAccelerationPayload Handle;
1199       Вызывает Handle.Initialize(ChangedComponentData.ComponentKey, BoneData.ID, BoneData.ParticleID)
1200       Если (ensure(Handle.IsValid()))
1202         Вызывает AccelerationStructure->RemoveElement(Handle)
1206     Вызывает RemovedBoneIDs.Emplace(FClusterUnionBoneData(BoneData.ID, BoneData.ParticleID))
1210 Вызывает ComponentData.BonesData.Reset()
1211 Вызывает ComponentData.BonesData.Reserve(PerBoneChildToParent.Num())
1213 Вызывает Algo::Transform(PerBoneChildToParent, ComponentData.BonesData, [](const TPair<int32, FMappedBoneData>& MappedData) { return FClusterUnionBoneData{MappedData.Key, MappedData.Value.ParticleID }; })
1218 Вызывает BroadcastComponentAddedEvents(ChangedComponentData.ComponentPtr, ComponentData.BonesData, bIsNew, RemovedBoneIDs)
1220 Если (IsAuthority() && ComponentData.ReplicatedProxyComponent.IsValid())
1223   Объявляет — TObjectPtr<UClusterUnionReplicatedProxyComponent> ReplicatedProxy = ComponentData.ReplicatedProxyComponent.Get();
1225   Объявляет — TArray<int32> AsBoneIdsArray;
1226   Вызывает GetBoneIDsFromComponentData(AsBoneIdsArray, ComponentData)
1227   Вызывает ReplicatedProxy->SetParticleBoneIds(AsBoneIdsArray)
1229   Перебор — for (const TPair<int32, FMappedBoneData>& Kvp : PerBoneChildToParent)
1231     Вызывает ReplicatedProxy->SetParticleChildToParent(Kvp.Key, Kvp.Value.ChildToParentTransform)
1235 Вызывает OnChildToParentUpdated(ChangedComponentData.ComponentPtr, PerBoneChildToParent, NewTransform, OutNewComponents)
1237 Если (PerBoneChildToParent.Num())
1240   Объявляет — FLockedReadPhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockRead(GetWorld()->GetPhysicsScene());
1244   Перебор — for (const TPair<int32, FMappedBoneData>& Kvp : PerBoneChildToParent)
1246     Если (AccelerationStructure)
1248       Если (Chaos::FPhysicsObjectHandle PhysicsObject = Kvp.Value.PhysicsObjectHandle)
1250         Объявляет — const FBox HandleBounds = GetWorldBoundsForParticle(Kvp.Value.RigidParticle);
1251         Объявляет — FExternalSpatialAccelerationPayload Handle;
1252         Вызывает Handle.Initialize(ChangedComponentData.ComponentKey, Kvp.Key, Kvp.Value.ParticleID)
1253         Если (ensure(Handle.IsValid()))
1255           Вызывает AccelerationStructure->UpdateElement(Handle, Chaos::TAABB<Chaos::FReal, 3>{HandleBounds.Min, HandleBounds.Max}, HandleBounds.IsValid != 0)
```

<a id="sym-1344246"></a>

## UClusterUnionComponent::HandleAddOrModifiedClusteredComponent::__anonf48b461e0402

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1214 · function

```
UClusterUnionComponent::HandleAddOrModifiedClusteredComponent::__anonf48b461e0402(const TPair<int32, FMappedBoneData>& MappedData)
```

Лямбда AST · строки 1214–1216

```
1213 Захват лямбды — []
1215 Возвращает FClusterUnionBoneData{MappedData.Key, MappedData.Value.ParticleID }
```

<a id="sym-1344247"></a>

## GetReplicatedProxyFromComponent

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1263 · function

```
UClusterUnionReplicatedProxyComponent * GetReplicatedProxyFromComponent(const UClusterUnionComponent * ClusterUnionComponent,const UPrimitiveComponent * Component)
```

AST · строки 1263–1280

```
1265 Если (Component)
1267   Если (AActor* ComponentOwner = Component->GetOwner())
1269     Объявляет — TInlineComponentArray<UClusterUnionReplicatedProxyComponent*> ReplicatedProxyComponents(ComponentOwner);
1270     Перебор — for (UClusterUnionReplicatedProxyComponent* ReplicatedProxyComponent : ReplicatedProxyComponents)
1272       Если (ReplicatedProxyComponent->GetParentClusterUnionComponent() == ClusterUnionComponent && ReplicatedProxyComponent->GetChildClusteredComponent() == Component)
1274         Возвращает ReplicatedProxyComponent
1279 Возвращает nullptr
```

<a id="sym-1344248"></a>

## UClusterUnionComponent::HandleRemovedClusteredComponent

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1282 · function

```
void UClusterUnionComponent::HandleRemovedClusteredComponent(TObjectKey<UPrimitiveComponent> RemovedComponent,const FClusteredComponentData & ComponentData)
```

AST · строки 1282–1344

```
1284 Если (AccelerationStructure)
1286   Перебор — for (const FClusterUnionBoneData& BoneData : ComponentData.BonesData)
1288     Объявляет — FExternalSpatialAccelerationPayload Handle;
1289     Вызывает Handle.Initialize(RemovedComponent, BoneData.ID, BoneData.ParticleID)
1291     Если (ensure(Handle.IsValid()))
1293       Вызывает AccelerationStructure->RemoveElement(Handle)
1298 Объявляет — UPrimitiveComponent* RemovedComponentPtr = RemovedComponent.ResolveObjectPtr();
1300 Если (IsAuthority())
1302   Если (UClusterUnionReplicatedProxyComponent* ProxyComponent = ComponentData.ReplicatedProxyComponent.Get())
1304     Вызывает ProxyComponent->DestroyComponent()
1307 Иначе
1312   Если (UClusterUnionReplicatedProxyComponent* ProxyComponent = GetReplicatedProxyFromComponent(this, RemovedComponentPtr))
1314     Вызывает ProxyComponent->ResetTransientState()
1319 Объявляет — TObjectKey<AActor> OwnerKey { ComponentData.Owner.Get(true) };
1320 Если (FClusteredActorData* ActorData = ActorToComponents.Find(OwnerKey))
1322   Вызывает ActorData->Components.Remove(RemovedComponent)
1324   Если (ActorData->Components.IsEmpty())
1326     Если (AActor* Owner = ComponentData.Owner.Get())
1328       Если (IsAuthority())
1330         Вызывает Owner->SetReplicatingMovement(ActorData->bWasReplicatingMovement)
1334     Вызывает ActorToComponents.Remove(OwnerKey)
1338 Если (RemovedComponentPtr)
1340   Вызывает BroadcastComponentRemovedEvents(RemovedComponentPtr, ComponentData.BonesData)
1342 Вызывает PendingComponentsToAdd.Remove(RemovedComponent)
1343 Вызывает PendingComponentSync.Remove(RemovedComponent)
```

<a id="sym-1344249"></a>

## UClusterUnionComponent::BroadcastComponentAddedEvents

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1346 · function

```
void UClusterUnionComponent::BroadcastComponentAddedEvents(UPrimitiveComponent * ChangedComponent,const TArray<FClusterUnionBoneData> & BoneIds,bool bIsNew,const TArray<FClusterUnionBoneData> & RemovedBoneIDs)
```

AST · строки 1346–1359

```
1349 Если (OnComponentAddedEvent.IsBound())
1351   Объявляет — TSet<int32> BoneIDsSet;
1352   Вызывает Algo::Transform(BoneIds, BoneIDsSet, &FClusterUnionBoneData::ID)
1353   Вызывает OnComponentAddedEvent.Broadcast(ChangedComponent, BoneIDsSet, bIsNew)
1355 Если (OnComponentAddedNativeEvent.IsBound())
1357   Вызывает OnComponentAddedNativeEvent.Broadcast(ChangedComponent, BoneIds, RemovedBoneIDs, bIsNew)
```

<a id="sym-1344250"></a>

## UClusterUnionComponent::BroadcastComponentRemovedEvents

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1361 · function

```
void UClusterUnionComponent::BroadcastComponentRemovedEvents(UPrimitiveComponent * ChangedComponent,const TArray<FClusterUnionBoneData> & InRemovedBonesData)
```

AST · строки 1361–1371

```
1363 Если (OnComponentRemovedEvent.IsBound())
1365   Вызывает OnComponentRemovedEvent.Broadcast(ChangedComponent)
1367 Если (OnComponentRemovedNativeEvent.IsBound())
1369   Вызывает OnComponentRemovedNativeEvent.Broadcast(ChangedComponent, InRemovedBonesData)
```

<a id="sym-1344251"></a>

## UClusterUnionComponent::OnRep_RigidState

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1373 · function

```
void UClusterUnionComponent::OnRep_RigidState()
```

AST · строки 1373–1393

```
1379 Если (!PhysicsProxy || (ReplicatedRigidState.ObjectState == 0 && GSkipZeroStateInOnRep))
1381   Завершает вызов без значения
1384 Объявляет — Chaos::EObjectStateType ObjectState = static_cast<Chaos::EObjectStateType>(ReplicatedRigidState.ObjectState);
1387 Если (!bPhysicsPredictionEnabled || PhysicsProxy->GetObjectState_External() == Chaos::EObjectStateType::Kinematic || ObjectState == Chaos::EObjectStateType::Kinematic)
1391   Вызывает SetRigidState(ObjectState)
```

<a id="sym-1344252"></a>

## UClusterUnionComponent::GetLifetimeReplicatedProps

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1395 · function

```
void UClusterUnionComponent::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 1395–1408

```
1397 Вызывает UPrimitiveComponent::GetLifetimeReplicatedProps(OutLifetimeProps)
1399 Объявляет — FDoRepLifetimeParams Params;
1400 Записывает в Params.bIsPushBased значение true
1402 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(UClusterUnionComponent, ReplicatedRigidState, Params)
1406 Вызывает DISABLE_REPLICATED_PROPERTY_FAST(USceneComponent, RelativeLocation)
1407 Вызывает DISABLE_REPLICATED_PROPERTY_FAST(USceneComponent, RelativeRotation)
```

<a id="sym-1344253"></a>

## UClusterUnionComponent::ForceSetChildToParent

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1410 · function

```
void UClusterUnionComponent::ForceSetChildToParent(UPrimitiveComponent * InComponent,const TArray<int32> & BoneIds,const TArray<FTransform> & ChildToParent)
```

AST · строки 1410–1436

```
1412 Если (!PhysicsProxy || !ensure(InComponent) || !ensure(BoneIds.Num() == ChildToParent.Num()))
1414   Завершает вызов без значения
1417 Объявляет — TArray< Chaos::FPhysicsObjectHandle> Objects;
1418 Вызывает Objects.Reserve(BoneIds.Num())
1420 Цикл — for (int32 Index = 0; Index < BoneIds.Num(); ++Index)
1422   Объявляет — Chaos::FPhysicsObjectHandle Handle = InComponent->GetPhysicsObjectById(BoneIds[Index]);
1423   Объявляет — const bool bIsValidHandle = ensureMsgf(Handle != nullptr, TEXT("UClusterUnionComponent::ForceSetChildToParent invalid BoneID %d on %s"), BoneIds[Index], *InComponent->GetFullName());
1425   Если (bIsValidHandle)
1427     Вызывает Objects.Add(Handle)
1432 Если (!Objects.IsEmpty())
1434   Вызывает PhysicsProxy->BulkSetChildToParent_External(Objects, ChildToParent, true)
```

<a id="sym-1344254"></a>

## UClusterUnionComponent::SetDisabled

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1438 · function

```
void UClusterUnionComponent::SetDisabled(const bool Disabled)
```

AST · строки 1438–1444

```
1440 Если (PhysicsProxy)
1442   Вызывает PhysicsProxy->SetDisabled_External(Disabled)
```

<a id="sym-1344255"></a>

## UClusterUnionComponent::GetDisabled

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1446 · function

```
bool UClusterUnionComponent::GetDisabled() const
```

AST · строки 1446–1454

```
1448 Если (PhysicsProxy)
1450   Возвращает PhysicsProxy->GetDisabled_External()
1453 Возвращает false
```

<a id="sym-1344256"></a>

## UClusterUnionComponent::SetGravityEnabled

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1456 · function

```
void UClusterUnionComponent::SetGravityEnabled(const bool Enabled)
```

AST · строки 1456–1462

```
1458 Если (PhysicsProxy)
1460   Вызывает PhysicsProxy->SetGravityEnabled_External(Enabled)
```

<a id="sym-1344257"></a>

## UClusterUnionComponent::GetGravityEnabled

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1464 · function

```
bool UClusterUnionComponent::GetGravityEnabled() const
```

AST · строки 1464–1472

```
1466 Если (PhysicsProxy)
1468   Возвращает PhysicsProxy->GetGravityEnabled_External()
1471 Возвращает false
```

<a id="sym-1344258"></a>

## UClusterUnionComponent::SetSleepType

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1474 · function

```
void UClusterUnionComponent::SetSleepType(const Chaos::ESleepType SleepType)
```

AST · строки 1474–1480

```
1476 Если (PhysicsProxy)
1478   Вызывает PhysicsProxy->SetSleepType_External(SleepType)
```

<a id="sym-1344259"></a>

## UClusterUnionComponent::GetSleepType

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1482 · function

```
Chaos::ESleepType UClusterUnionComponent::GetSleepType() const
```

AST · строки 1482–1490

```
1484 Если (PhysicsProxy)
1486   Возвращает PhysicsProxy->GetSleepType_External()
1489 Возвращает Chaos::ESleepType::MaterialSleep
```

<a id="sym-1344260"></a>

## UClusterUnionComponent::SetRigidState

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1492 · function

```
void UClusterUnionComponent::SetRigidState(const Chaos::EObjectStateType ObjectState)
```

AST · строки 1492–1500

```
1494 Если (PhysicsProxy)
1496   Вызывает PhysicsProxy->SetObjectState_External(ObjectState)
1497   Объявляет — const bool bIsDynamic = (ObjectState == Chaos::EObjectStateType::Dynamic || ObjectState == Chaos::EObjectStateType::Sleeping);
1498   Вызывает PhysicsProxy->SetIsAnchored_External(!bIsDynamic)
```

<a id="sym-1344261"></a>

## UClusterUnionComponent::GetRigidState

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1502 · function

```
Chaos::EObjectStateType UClusterUnionComponent::GetRigidState() const
```

AST · строки 1502–1510

```
1504 Если (PhysicsProxy)
1506   Возвращает PhysicsProxy->GetObjectState_External()
1509 Возвращает Chaos::EObjectStateType::Uninitialized
```

<a id="sym-1344262"></a>

## UClusterUnionComponent::SetSimulatePhysics

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1512 · function

```
void UClusterUnionComponent::SetSimulatePhysics(bool bSimulate)
```

Передаёт управление SetRigidState с аргументами bSimulate ? Chaos::EObjectStateType::Dynamic : Chaos::EObjectStateType::Kinematic. Сам вызов записан как отдельная инструкция.

AST · строки 1512–1515

```
1514 Вызывает SetRigidState(bSimulate ? Chaos::EObjectStateType::Dynamic : Chaos::EObjectStateType::Kinematic)
```

<a id="sym-1344263"></a>

## UClusterUnionComponent::WakeAllRigidBodies

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1517 · function

```
void UClusterUnionComponent::WakeAllRigidBodies()
```

AST · строки 1517–1523

```
1519 Если (PhysicsProxy)
1521   Вызывает PhysicsProxy->Wake_External()
```

<a id="sym-1344264"></a>

## UClusterUnionComponent::IsAnyRigidBodyAwake

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1525 · function

```
bool UClusterUnionComponent::IsAnyRigidBodyAwake()
```

AST · строки 1525–1531

```
1527 Объявляет — TArray<Chaos::FPhysicsObject*> PhysicsObjects = GetAllPhysicsObjects();
1528 Объявляет — FLockedReadPhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockRead(PhysicsObjects);
1530 Возвращает !Interface->AreAllSleeping(PhysicsObjects)
```

<a id="sym-1344265"></a>

## UClusterUnionComponent::SetMassOverrideInKg

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1533 · function

```
void UClusterUnionComponent::SetMassOverrideInKg(FName BoneName,float MassInKg,bool bOverrideMass)
```

AST · строки 1533–1539

```
1535 Если (PhysicsProxy)
1537   Вызывает PhysicsProxy->SetMass_External(MassInKg)
```

<a id="sym-1344266"></a>

## UClusterUnionComponent::LineTraceComponent

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1542 · function

```
bool UClusterUnionComponent::LineTraceComponent(TArray<FHitResult> & OutHit,const FVector Start,const FVector End,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams)
```

AST · строки 1542–1566

```
1544 Вызывает SCOPE_CYCLE_COUNTER(STAT_ClusterUnionComponentLineTraceComponentMulti)
1545 Вызывает OutHit.Reset()
1546 Если (AccelerationStructure)
1548   Вызывает FGenericRaycastPhysicsInterfaceUsingSpatialAcceleration<IExternalSpatialAcceleration>::RaycastMulti(*AccelerationStructure, GetWorld(), OutHit, Start, End, TraceChannel, Params, ResponseParams, ObjectParams)
1549   Возвращает !OutHit.IsEmpty()
1552 Вызывает VisitAllCurrentChildComponentsForCollision(TraceChannel, Params, ResponseParams, ObjectParams, [&Start, &End, TraceChannel, &Params, &ResponseParams, &ObjectParams, &OutHit](UPrimitiveComponent* Component) { FHitResult ComponentHit; if (Component->LineTraceComponent(ComponentHit, Start, End, TraceChannel, Params, ResponseParams, ObjectParams)) { OutHit.Add(ComponentHit); } return true; } )
1565 Возвращает !OutHit.IsEmpty()
```

<a id="sym-1344267"></a>

## UClusterUnionComponent::LineTraceComponent::__anonf48b461e0502

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1554 · function

```
UClusterUnionComponent::LineTraceComponent::__anonf48b461e0502(UPrimitiveComponent* Component)
```

Лямбда AST · строки 1554–1562

```
1553 Захват лямбды — [&Start, &End, TraceChannel, &Params, &ResponseParams, &ObjectParams, &OutHit]
1555 Объявляет — FHitResult ComponentHit;
1556 Если (Component->LineTraceComponent(ComponentHit, Start, End, TraceChannel, Params, ResponseParams, ObjectParams))
1558   Вызывает OutHit.Add(ComponentHit)
1561 Возвращает true
```

<a id="sym-1344268"></a>

## UClusterUnionComponent::SweepComponent

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1569 · function

```
bool UClusterUnionComponent::SweepComponent(TArray<FHitResult> & OutHit,const FVector Start,const FVector End,const FQuat & ShapeWorldRotation,const FPhysicsGeometry & Geometry,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams)
```

AST · строки 1569–1593

```
1571 Вызывает SCOPE_CYCLE_COUNTER(STAT_ClusterUnionComponentSweepComponentMulti)
1572 Вызывает OutHit.Reset()
1573 Если (AccelerationStructure)
1575   Вызывает FGenericGeomPhysicsInterfaceUsingSpatialAcceleration<IExternalSpatialAcceleration, FPhysicsGeometry>::GeomSweepMulti(*AccelerationStructure, GetWorld(), Geometry, ShapeWorldRotation, OutHit, Start, End, TraceChannel, Params, ResponseParams, ObjectParams)
1576   Возвращает !OutHit.IsEmpty()
1579 Вызывает VisitAllCurrentChildComponentsForCollision(TraceChannel, Params, ResponseParams, ObjectParams, [&Geometry, &Start, &End, &ShapeWorldRotation, TraceChannel, &Params, &ResponseParams, &ObjectParams, &OutHit](UPrimitiveComponent* Component) { FHitResult ComponentHit; if (Component->SweepComponent(ComponentHit, Start, End, ShapeWorldRotation, Geometry, TraceChannel, Params, ResponseParams, ObjectParams)) { OutHit.Add(ComponentHit); } return true; } )
1592 Возвращает !OutHit.IsEmpty()
```

<a id="sym-1344269"></a>

## UClusterUnionComponent::SweepComponent::__anonf48b461e0602

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1581 · function

```
UClusterUnionComponent::SweepComponent::__anonf48b461e0602(UPrimitiveComponent* Component)
```

Лямбда AST · строки 1581–1589

```
1580 Захват лямбды — [&Geometry, &Start, &End, &ShapeWorldRotation, TraceChannel, &Params, &ResponseParams, &ObjectParams, &OutHit]
1582 Объявляет — FHitResult ComponentHit;
1583 Если (Component->SweepComponent(ComponentHit, Start, End, ShapeWorldRotation, Geometry, TraceChannel, Params, ResponseParams, ObjectParams))
1585   Вызывает OutHit.Add(ComponentHit)
1588 Возвращает true
```

<a id="sym-1344270"></a>

## UClusterUnionComponent::LineTraceComponent

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1596 · function

```
bool UClusterUnionComponent::LineTraceComponent(FHitResult & OutHit,const FVector Start,const FVector End,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams)
```

AST · строки 1596–1624

```
1598 Вызывает SCOPE_CYCLE_COUNTER(STAT_ClusterUnionComponentLineTraceComponentSingle)
1600 Записывает в OutHit.Distance значение TNumericLimits<float>::Max()
1601 Если (AccelerationStructure)
1603   Вызывает FGenericRaycastPhysicsInterfaceUsingSpatialAcceleration<IExternalSpatialAcceleration>::RaycastSingle(*AccelerationStructure, GetWorld(), OutHit, Start, End, TraceChannel, Params, ResponseParams, ObjectParams)
1604   Возвращает OutHit.HasValidHitObjectHandle()
1607 Объявляет — bool bHasHit = false;
1609 Вызывает VisitAllCurrentChildComponentsForCollision(TraceChannel, Params, ResponseParams, ObjectParams, [&Start, &End, TraceChannel, &Params, &ResponseParams, &ObjectParams, &bHasHit, &OutHit](UPrimitiveComponent* Component) { FHitResult ComponentHit; if (Component->LineTraceComponent(ComponentHit, Start, End, TraceChannel, Params, ResponseParams, ObjectParams) && ComponentHit.Distance < OutHit.Distance) { bHasHit = true; OutHit = ComponentHit; } return true; } )
1623 Возвращает bHasHit
```

<a id="sym-1344271"></a>

## UClusterUnionComponent::LineTraceComponent::__anonf48b461e0702

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1611 · function

```
UClusterUnionComponent::LineTraceComponent::__anonf48b461e0702(UPrimitiveComponent* Component)
```

Лямбда AST · строки 1611–1620

```
1610 Захват лямбды — [&Start, &End, TraceChannel, &Params, &ResponseParams, &ObjectParams, &bHasHit, &OutHit]
1612 Объявляет — FHitResult ComponentHit;
1613 Если (Component->LineTraceComponent(ComponentHit, Start, End, TraceChannel, Params, ResponseParams, ObjectParams) && ComponentHit.Distance < OutHit.Distance)
1615   Записывает в bHasHit значение true
1616   Записывает в OutHit значение ComponentHit
1619 Возвращает true
```

<a id="sym-1344272"></a>

## UClusterUnionComponent::SweepComponent

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1627 · function

```
bool UClusterUnionComponent::SweepComponent(FHitResult & OutHit,const FVector Start,const FVector End,const FQuat & ShapeWorldRotation,const FPhysicsGeometry & Geometry,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams)
```

AST · строки 1627–1654

```
1629 Вызывает SCOPE_CYCLE_COUNTER(STAT_ClusterUnionComponentSweepComponentSingle)
1630 Записывает в OutHit.Distance значение TNumericLimits<float>::Max()
1631 Если (AccelerationStructure)
1633   Вызывает FGenericGeomPhysicsInterfaceUsingSpatialAcceleration<IExternalSpatialAcceleration, FPhysicsGeometry>::GeomSweepSingle(*AccelerationStructure, GetWorld(), Geometry, ShapeWorldRotation, OutHit, Start, End, TraceChannel, Params, ResponseParams, ObjectParams)
1634   Возвращает OutHit.HasValidHitObjectHandle()
1637 Объявляет — bool bHasHit = false;
1639 Вызывает VisitAllCurrentChildComponentsForCollision(TraceChannel, Params, ResponseParams, ObjectParams, [&Geometry, &Start, &End, &ShapeWorldRotation, TraceChannel, &Params, &ResponseParams, &ObjectParams, &bHasHit, &OutHit](UPrimitiveComponent* Component) { FHitResult ComponentHit; if (Component->SweepComponent(ComponentHit, Start, End, ShapeWorldRotation, Geometry, TraceChannel, Params, ResponseParams, ObjectParams) && ComponentHit.Distance < OutHit.Distance) { bHasHit = true; OutHit = ComponentHit; } return true; } )
1653 Возвращает bHasHit
```

<a id="sym-1344273"></a>

## UClusterUnionComponent::SweepComponent::__anonf48b461e0802

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1641 · function

```
UClusterUnionComponent::SweepComponent::__anonf48b461e0802(UPrimitiveComponent* Component)
```

Лямбда AST · строки 1641–1650

```
1640 Захват лямбды — [&Geometry, &Start, &End, &ShapeWorldRotation, TraceChannel, &Params, &ResponseParams, &ObjectParams, &bHasHit, &OutHit]
1642 Объявляет — FHitResult ComponentHit;
1643 Если (Component->SweepComponent(ComponentHit, Start, End, ShapeWorldRotation, Geometry, TraceChannel, Params, ResponseParams, ObjectParams) && ComponentHit.Distance < OutHit.Distance)
1645   Записывает в bHasHit значение true
1646   Записывает в OutHit значение ComponentHit
1649 Возвращает true
```

<a id="sym-1344274"></a>

## UClusterUnionComponent::OverlapComponentWithResult

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1657 · function

```
bool UClusterUnionComponent::OverlapComponentWithResult(const FVector & Pos,const FQuat & Rot,const FPhysicsGeometry & Geometry,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams,TArray<FOverlapResult> & OutOverlap) const
```

AST · строки 1657–1690

```
1659 Вызывает SCOPE_CYCLE_COUNTER(STAT_ClusterUnionComponentOverlapComponentWithResult)
1660 Если (AccelerationStructure)
1662   Вызывает FGenericGeomPhysicsInterfaceUsingSpatialAcceleration<IExternalSpatialAcceleration, FPhysicsGeometry>::GeomOverlapMulti(*AccelerationStructure, GetWorld(), Geometry, Pos, Rot, OutOverlap, TraceChannel, Params, ResponseParams, ObjectParams)
1663   Возвращает !OutOverlap.IsEmpty()
1666 Объявляет — bool bHasOverlap = false;
1668 Объявляет — FVector QueryHalfExtent = Geometry.BoundingBox().Extents();
1669 Объявляет — FBoxSphereBounds QueryBounds(FBox(-QueryHalfExtent, QueryHalfExtent));
1670 Записывает в QueryBounds значение QueryBounds.TransformBy(FTransform(Rot, Pos))
1672 Вызывает VisitAllCurrentChildComponentsForCollision(TraceChannel, Params, ResponseParams, ObjectParams, [&QueryBounds, &Geometry, &Pos, &Rot, TraceChannel, &Params, &ResponseParams, &ObjectParams, &bHasOverlap, &OutOverlap](UPrimitiveComponent* Component) { if (FBoxSphereBounds::SpheresIntersect(QueryBounds, Component->Bounds)) { TArray<FOverlapResult> SubOverlaps; if (Component->OverlapComponentWithResult(Pos, Rot, Geometry, TraceChannel, Params, ResponseParams, ObjectParams, SubOverlaps)) { bHasOverlap = true; OutOverlap.Append(SubOverlaps); } } return true; } )
1689 Возвращает bHasOverlap
```

<a id="sym-1344275"></a>

## UClusterUnionComponent::OverlapComponentWithResult::__anonf48b461e0902

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1674 · function

```
UClusterUnionComponent::OverlapComponentWithResult::__anonf48b461e0902(UPrimitiveComponent* Component)
```

Лямбда AST · строки 1674–1686

```
1673 Захват лямбды — [&QueryBounds, &Geometry, &Pos, &Rot, TraceChannel, &Params, &ResponseParams, &ObjectParams, &bHasOverlap, &OutOverlap]
1675 Если (FBoxSphereBounds::SpheresIntersect(QueryBounds, Component->Bounds))
1677   Объявляет — TArray<FOverlapResult> SubOverlaps;
1678   Если (Component->OverlapComponentWithResult(Pos, Rot, Geometry, TraceChannel, Params, ResponseParams, ObjectParams, SubOverlaps))
1680     Записывает в bHasOverlap значение true
1681     Вызывает OutOverlap.Append(SubOverlaps)
1685 Возвращает true
```

<a id="sym-1344276"></a>

## UClusterUnionComponent::ComponentOverlapComponentWithResultImpl

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1693 · function

```
bool UClusterUnionComponent::ComponentOverlapComponentWithResultImpl(const class UPrimitiveComponent * const PrimComp,const FVector & Pos,const FQuat & Rot,const FCollisionQueryParams & Params,TArray<FOverlapResult> & OutOverlap) const
```

AST · строки 1693–1750

```
1695 Вызывает SCOPE_CYCLE_COUNTER(STAT_ClusterUnionComponentComponentOverlapComponentWithResultImpl)
1696 Если (!PrimComp)
1698   Возвращает false
1701 Объявляет — bool bHasOverlap = false;
1702 Если (AccelerationStructure)
1704   Объявляет — TArray<Chaos::FPhysicsObjectHandle> InObjects = PrimComp->GetAllPhysicsObjects();
1705   Объявляет — FLockedReadPhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockRead(InObjects);
1706   Записывает в InObjects значение InObjects.FilterByPredicate( [&Interface](Chaos::FPhysicsObjectHandle Handle) { return !Interface->AreAllDisabled({ &Handle, 1 }); } )
1713   Вызывает Interface->VisitEveryShape(InObjects, [this, &bHasOverlap, &Pos, &Rot, &OutOverlap, &Params](const Chaos::FConstPhysicsObjectHandle Handle, Chaos::FShapeInstanceProxy* Shape) { if (Shape) { if (Chaos::FImplicitObjectPtr Geometry = Shape->GetGeometry()) { bHasOverlap |= FGenericGeomPhysicsInterfaceUsingSpatialAcceleration<IExternalSpatialAcceleration, FPhysicsGeometry>::GeomOverlapMulti(*AccelerationStructure, GetWorld(), *Geometry, Pos, Rot, OutOverlap, DefaultCollisionChannel, Params, FCollisionResponseParams::DefaultResponseParam, FCollisionObjectQueryParams::DefaultObjectQueryParam); } } return true; })
1727   Возвращает bHasOverlap
1730 Объявляет — FBoxSphereBounds QueryBounds = PrimComp->Bounds.TransformBy(FTransform(Rot, Pos));
1732 Вызывает VisitAllCurrentChildComponentsForCollision(DefaultCollisionChannel, Params, FCollisionResponseParams::DefaultResponseParam, FCollisionObjectQueryParams::DefaultObjectQueryParam, [&QueryBounds, PrimComp, &Pos, &Rot, &Params, &bHasOverlap, &OutOverlap](UPrimitiveComponent* Component) { if (FBoxSphereBounds::SpheresIntersect(QueryBounds, Component->Bounds)) { TArray<FOverlapResult> SubOverlaps; if (Component->ComponentOverlapComponentWithResult(PrimComp, Pos, Rot, Params, SubOverlaps)) { bHasOverlap = true; OutOverlap.Append(SubOverlaps); } } return true; } )
1749 Возвращает bHasOverlap
```

<a id="sym-1344277"></a>

## UClusterUnionComponent::ComponentOverlapComponentWithResultImpl::__anonf48b461e0a02

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1708 · function

```
UClusterUnionComponent::ComponentOverlapComponentWithResultImpl::__anonf48b461e0a02(Chaos::FPhysicsObjectHandle Handle)
```

Лямбда AST · строки 1708–1710

```
1707 Захват лямбды — [&Interface]
1709 Возвращает !Interface->AreAllDisabled({ &Handle, 1 })
```

<a id="sym-1344278"></a>

## UClusterUnionComponent::ComponentOverlapComponentWithResultImpl::__anonf48b461e0b02

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1715 · function

```
UClusterUnionComponent::ComponentOverlapComponentWithResultImpl::__anonf48b461e0b02(const Chaos::FConstPhysicsObjectHandle Handle, Chaos::FShapeInstanceProxy* Shape)
```

Лямбда AST · строки 1715–1725

```
1714 Захват лямбды — [this, &bHasOverlap, &Pos, &Rot, &OutOverlap, &Params]
1716 Если (Shape)
1718   Если (Chaos::FImplicitObjectPtr Geometry = Shape->GetGeometry())
1720     Обновляет bHasOverlap операцией |= с FGenericGeomPhysicsInterfaceUsingSpatialAcceleration<IExternalSpatialAcceleration, FPhysicsGeometry>::GeomOverlapMulti(*AccelerationStructure, GetWorld(), *Geometry, Pos, Rot, OutOverlap, DefaultCollisionChannel, Params, FCollisionResponseParams::DefaultResponseParam, FCollisionObjectQueryParams::DefaultObjectQueryParam)
1724 Возвращает true
```

<a id="sym-1344279"></a>

## UClusterUnionComponent::ComponentOverlapComponentWithResultImpl::__anonf48b461e0c02

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1734 · function

```
UClusterUnionComponent::ComponentOverlapComponentWithResultImpl::__anonf48b461e0c02(UPrimitiveComponent* Component)
```

Лямбда AST · строки 1734–1746

```
1733 Захват лямбды — [&QueryBounds, PrimComp, &Pos, &Rot, &Params, &bHasOverlap, &OutOverlap]
1735 Если (FBoxSphereBounds::SpheresIntersect(QueryBounds, Component->Bounds))
1737   Объявляет — TArray<FOverlapResult> SubOverlaps;
1738   Если (Component->ComponentOverlapComponentWithResult(PrimComp, Pos, Rot, Params, SubOverlaps))
1740     Записывает в bHasOverlap значение true
1741     Вызывает OutOverlap.Append(SubOverlaps)
1745 Возвращает true
```

<a id="sym-1344280"></a>

## UClusterUnionComponent::GetAllCurrentChildComponents

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1752 · function

```
TArray<UPrimitiveComponent * > UClusterUnionComponent::GetAllCurrentChildComponents() const
```

AST · строки 1752–1766

```
1754 Объявляет — TArray<UPrimitiveComponent*> Components;
1755 Вызывает Components.Reserve(PerComponentData.Num() + PendingComponentSync.Num())
1757 Вызывает VisitAllCurrentChildComponents( [&Components](UPrimitiveComponent* Component) { Components.Add(Component); return true; } )
1765 Возвращает Components
```

<a id="sym-1344281"></a>

## UClusterUnionComponent::GetAllCurrentChildComponents::__anonf48b461e0d02

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1759 · function

```
UClusterUnionComponent::GetAllCurrentChildComponents::__anonf48b461e0d02(UPrimitiveComponent* Component)
```

Лямбда AST · строки 1759–1762

```
1758 Захват лямбды — [&Components]
1760 Вызывает Components.Add(Component)
1761 Возвращает true
```

<a id="sym-1344282"></a>

## UClusterUnionComponent::GetAllCurrentActors

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1768 · function

```
TArray<AActor * > UClusterUnionComponent::GetAllCurrentActors() const
```

AST · строки 1768–1782

```
1770 Объявляет — TArray<AActor*> Actors;
1771 Вызывает Actors.Reserve(ActorToComponents.Num())
1773 Вызывает VisitAllCurrentActors( [&Actors](AActor* Actor) { Actors.Add(Actor); return true; } )
1781 Возвращает Actors
```

<a id="sym-1344283"></a>

## UClusterUnionComponent::GetAllCurrentActors::__anonf48b461e0e02

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1775 · function

```
UClusterUnionComponent::GetAllCurrentActors::__anonf48b461e0e02(AActor* Actor)
```

Лямбда AST · строки 1775–1778

```
1774 Захват лямбды — [&Actors]
1776 Вызывает Actors.Add(Actor)
1777 Возвращает true
```

<a id="sym-1344284"></a>

## UClusterUnionComponent::VisitAllCurrentChildComponents

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1784 · function

```
void UClusterUnionComponent::VisitAllCurrentChildComponents(const TFunction<bool (UPrimitiveComponent *)> & Lambda) const
```

AST · строки 1784–1807

```
1786 Перебор — for (const TPair<TObjectKey<UPrimitiveComponent>, FClusterUnionPendingAddData>& Kvp : PendingComponentSync)
1788   Если (UPrimitiveComponent* Component = Kvp.Key.ResolveObjectPtr(); Component && Component->HasValidPhysicsState())
1790     Если (!Lambda(Component))
1792       Завершает вызов без значения
1797 Перебор — for (const TPair<TObjectKey<UPrimitiveComponent>, FClusteredComponentData>& Kvp : PerComponentData)
1799   Если (UPrimitiveComponent* Component = Kvp.Key.ResolveObjectPtr(); Component && Component->HasValidPhysicsState() && !Kvp.Value.bPendingDeletion)
1801     Если (!Lambda(Component))
1803       Завершает вызов без значения
```

<a id="sym-1344285"></a>

## UClusterUnionComponent::VisitAllCurrentActors

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1809 · function

```
void UClusterUnionComponent::VisitAllCurrentActors(const TFunction<bool (AActor *)> & Lambda) const
```

AST · строки 1809–1821

```
1811 Перебор — for (const TPair<TObjectKey<AActor>, FClusteredActorData>& Kvp : ActorToComponents)
1813   Если (AActor* Actor = Kvp.Key.ResolveObjectPtr())
1815     Если (!Lambda(Actor))
1817       Завершает вызов без значения
```

<a id="sym-1344286"></a>

## UClusterUnionComponent::VisitAllCurrentChildComponentsForCollision

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1823 · function

```
void UClusterUnionComponent::VisitAllCurrentChildComponentsForCollision(ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams,const TFunction<bool (UPrimitiveComponent *)> & Lambda) const
```

AST · строки 1823–1868

```
1825 Объявляет — TSet<uint32> IgnoredActors;
1826 Вызывает IgnoredActors.Reserve(Params.GetIgnoredSourceObjects().Num())
1827 Перебор — for (uint32 Id : Params.GetIgnoredSourceObjects())
1829   Вызывает IgnoredActors.Add(Id)
1832 Объявляет — TSet<uint32> IgnoredComponents;
1833 Вызывает IgnoredComponents.Reserve(Params.GetIgnoredComponents().Num())
1834 Перебор — for (uint32 Id : Params.GetIgnoredComponents())
1836   Вызывает IgnoredComponents.Add(Id)
1839 Вызывает VisitAllCurrentChildComponents( [TraceChannel, &IgnoredActors, &IgnoredComponents, &Lambda](UPrimitiveComponent* Component) { if (Component) { // TODO: Support all the other filters that could exist here. if (IgnoredComponents.Contains(Component->GetUniqueID())) { return true; } if (AActor* Owner = Component->GetOwner()) { if (IgnoredActors.Contains(Owner->GetUniqueID())) { return true; } } if (Component->GetCollisionResponseToChannel(TraceChannel) == ECollisionResponse::ECR_Ignore) { return true; } Lambda(Component); } return true; } )
```

<a id="sym-1344287"></a>

## UClusterUnionComponent::VisitAllCurrentChildComponentsForCollision::__anonf48b461e0f02

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1841 · function

```
UClusterUnionComponent::VisitAllCurrentChildComponentsForCollision::__anonf48b461e0f02(UPrimitiveComponent* Component)
```

Лямбда AST · строки 1841–1866

```
1840 Захват лямбды — [TraceChannel, &IgnoredActors, &IgnoredComponents, &Lambda]
1842 Если (Component)
1845   Если (IgnoredComponents.Contains(Component->GetUniqueID()))
1847     Возвращает true
1850   Если (AActor* Owner = Component->GetOwner())
1852     Если (IgnoredActors.Contains(Owner->GetUniqueID()))
1854       Возвращает true
1858   Если (Component->GetCollisionResponseToChannel(TraceChannel) == ECollisionResponse::ECR_Ignore)
1860     Возвращает true
1863   Вызывает Lambda(Component)
1865 Возвращает true
```

<a id="sym-1344288"></a>

## UClusterUnionComponent::GetAddedBoneIdsForComponent

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1870 · function

```
TArray<int32> UClusterUnionComponent::GetAddedBoneIdsForComponent(UPrimitiveComponent * Component) const
```

AST · строки 1870–1889

```
1872 Если (const FClusteredComponentData* Data = PerComponentData.Find(Component))
1874   Объявляет — TArray<int32> BoneIDsArray;
1875   Вызывает GetBoneIDsFromComponentData(BoneIDsArray, *Data)
1877   Возвращает MoveTemp(BoneIDsArray)
1880 Если (const FClusterUnionPendingAddData* Data = PendingComponentSync.Find(Component))
1882   Объявляет — TArray<int32> BoneIDsArray;
1883   Вызывает GetBoneIDsFromComponentData(BoneIDsArray, *Data)
1885   Возвращает MoveTemp(BoneIDsArray)
1888 Возвращает {}
```

<a id="sym-1344289"></a>

## UClusterUnionComponent::AddReferencedObjects

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1891 · function

```
void UClusterUnionComponent::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 1891–1931

```
1893 Вызывает UPrimitiveComponent::AddReferencedObjects(InThis, Collector)
1895 Объявляет — UClusterUnionComponent* This = CastChecked<UClusterUnionComponent>(InThis);
1898 Объявляет — const UScriptStruct* ScriptStruct = FClusteredComponentData::StaticStruct();
1899 Перебор — for (TPair<TObjectKey<UPrimitiveComponent>, FClusteredComponentData>& Kvp : This->PerComponentData)
1901   Объявляет — TWeakObjectPtr<const UScriptStruct> ScriptStructPtr{ScriptStruct};
1902   Вызывает Collector.AddReferencedObjects(ScriptStructPtr, reinterpret_cast<void*>(&Kvp.Value), This, nullptr)
1907 Объявляет — const UScriptStruct* ScriptStruct = FClusteredActorData::StaticStruct();
1908 Перебор — for (TPair<TObjectKey<AActor>, FClusteredActorData>& Kvp : This->ActorToComponents)
1910   Объявляет — TWeakObjectPtr<const UScriptStruct> ScriptStructPtr{ScriptStruct};
1911   Вызывает Collector.AddReferencedObjects(ScriptStructPtr, reinterpret_cast<void*>(&Kvp.Value), This, nullptr)
1916 Объявляет — const UScriptStruct* ScriptStruct = FClusterUnionPendingAddData::StaticStruct();
1917 Перебор — for (TPair<TObjectKey<UPrimitiveComponent>, FClusterUnionPendingAddData>& Kvp : This->PendingComponentsToAdd)
1919   Объявляет — TWeakObjectPtr<const UScriptStruct> ScriptStructPtr{ScriptStruct};
1920   Вызывает Collector.AddReferencedObjects(ScriptStructPtr, reinterpret_cast<void*>(&Kvp.Value), This, nullptr)
1925 Объявляет — const UScriptStruct* ScriptStruct = FClusterUnionPendingAddData::StaticStruct();
1926 Перебор — for (TPair<TObjectKey<UPrimitiveComponent>, FClusterUnionPendingAddData>& Kvp : This->PendingComponentSync)
1928   Вызывает Collector.AddReferencedObjects(ObjectPtrWrap(ScriptStruct), reinterpret_cast<void*>(&Kvp.Value), This, nullptr)
```

<a id="sym-1344290"></a>

## UClusterUnionComponent::NumChildClusterComponents

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1933 · function

```
int32 UClusterUnionComponent::NumChildClusterComponents() const
```

AST · строки 1933–1936

```
1935 Возвращает PendingComponentSync.Num() + PerComponentData.Num()
```

<a id="sym-1344291"></a>

## UClusterUnionComponent::DoCustomNavigableGeometryExport

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1938 · function

```
bool UClusterUnionComponent::DoCustomNavigableGeometryExport(FNavigableGeometryExport & GeomExport) const
```

AST · строки 1938–1952

```
1940 Объявляет — bool bHasData = false;
1941 Вызывает VisitAllCurrentChildComponents( [&bHasData, &GeomExport](UPrimitiveComponent* Component) { if (Component) { bHasData |= Component->DoCustomNavigableGeometryExport(GeomExport); } return true; } )
1951 Возвращает bHasData
```

<a id="sym-1344292"></a>

## UClusterUnionComponent::DoCustomNavigableGeometryExport::__anonf48b461e1002

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1943 · function

```
UClusterUnionComponent::DoCustomNavigableGeometryExport::__anonf48b461e1002(UPrimitiveComponent* Component)
```

Лямбда AST · строки 1943–1949

```
1942 Захват лямбды — [&bHasData, &GeomExport]
1944 Если (Component)
1946   Обновляет bHasData операцией |= с Component->DoCustomNavigableGeometryExport(GeomExport)
1948 Возвращает true
```

<a id="sym-1344293"></a>

## UClusterUnionComponent::ChangeIfComponentBonesAreMainParticle

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1954 · function

```
void UClusterUnionComponent::ChangeIfComponentBonesAreMainParticle(UPrimitiveComponent * Component,const TArray<int32> & BoneIds,bool bIsMain)
```

AST · строки 1954–1968

```
1956 Если (!PhysicsProxy || BoneIds.IsEmpty() || !Component)
1958   Завершает вызов без значения
1961 Объявляет — TArray<Chaos::FPhysicsObjectHandle> PhysicsObjects = GetAllPhysicsObjectsById(Component, BoneIds);
1962 Если (PhysicsObjects.IsEmpty())
1964   Завершает вызов без значения
1967 Вызывает PhysicsProxy->ChangeMainParticleStatus_External(PhysicsObjects, bIsMain)
```

<a id="sym-1344294"></a>

## UClusterUnionComponent::FindChildPhysicsObjectByShapeIndex

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionComponent.cpp, строка 1970 · function

```
Chaos::FPhysicsObjectHandle UClusterUnionComponent::FindChildPhysicsObjectByShapeIndex(int32 Index) const
```

AST · строки 1970–1977

```
1972 Если (!PerShapeComponentBone.IsValidIndex(Index))
1974   Возвращает nullptr
1976 Возвращает PerShapeComponentBone[Index].Get()
```

<a id="sym-1344295"></a>

## UClusterUnionReplicatedProxyComponent::UClusterUnionReplicatedProxyComponent

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionReplicatedProxyComponent.cpp, строка 19 · function

```
UClusterUnionReplicatedProxyComponent::UClusterUnionReplicatedProxyComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–31

```
20 Инициализирует — : UActorComponent(ObjectInitializer)
22 Вызывает SetIsReplicatedByDefault(true)
24 Записывает в ParentClusterUnion значение nullptr
25 Записывает в ChildClusteredComponent значение nullptr
27 Записывает в bNetUpdateParentClusterUnion значение false
28 Записывает в bNetUpdateChildClusteredComponent значение false
29 Записывает в bNetUpdateParticleBoneIds значение false
30 Записывает в bNetUpdateParticleChildToParents значение false
```

<a id="sym-1344296"></a>

## UClusterUnionReplicatedProxyComponent::GetLifetimeReplicatedProps

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionReplicatedProxyComponent.cpp, строка 33 · function

```
void UClusterUnionReplicatedProxyComponent::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 33–44

```
35 Вызывает UActorComponent::GetLifetimeReplicatedProps(OutLifetimeProps)
37 Объявляет — FDoRepLifetimeParams Params;
38 Записывает в Params.bIsPushBased значение true
40 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(UClusterUnionReplicatedProxyComponent, ParentClusterUnion, Params)
41 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(UClusterUnionReplicatedProxyComponent, ChildClusteredComponent, Params)
42 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(UClusterUnionReplicatedProxyComponent, ParticleBoneIds, Params)
43 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(UClusterUnionReplicatedProxyComponent, ParticleChildToParents, Params)
```

<a id="sym-1344297"></a>

## UClusterUnionReplicatedProxyComponent::EndPlay

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionReplicatedProxyComponent.cpp, строка 46 · function

```
void UClusterUnionReplicatedProxyComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 46–63

```
48 Вызывает QUICK_SCOPE_CYCLE_COUNTER(UClusterUnionReplicatedProxyComponent_EndPlay)
50 Вызывает UActorComponent::EndPlay(EndPlayReason)
52 Вызывает MarkPendingDeletion()
54 Если (AActor* Owner = GetOwner(); Owner && DeferSetChildToParentHandle.IsValid())
56   Вызывает Owner->GetWorldTimerManager().ClearTimer(DeferSetChildToParentHandle)
59 Если (!GetOwner()->HasAuthority() && ParentClusterUnion.IsValid() && ChildClusteredComponent.IsValid())
61   Вызывает ParentClusterUnion->RemoveComponentFromCluster(ChildClusteredComponent.Get())
```

<a id="sym-1344298"></a>

## UClusterUnionReplicatedProxyComponent::SetParentClusterUnion

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionReplicatedProxyComponent.cpp, строка 65 · function

```
void UClusterUnionReplicatedProxyComponent::SetParentClusterUnion(UClusterUnionComponent * InComponent)
```

AST · строки 65–74

```
67 Если (ParentClusterUnion != InComponent)
69   Вызывает FlushNetDormancyIfNeeded()
71   Записывает в ParentClusterUnion значение InComponent
72   Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(UClusterUnionReplicatedProxyComponent, ParentClusterUnion, this)
```

<a id="sym-1344299"></a>

## UClusterUnionReplicatedProxyComponent::SetChildClusteredComponent

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionReplicatedProxyComponent.cpp, строка 76 · function

```
void UClusterUnionReplicatedProxyComponent::SetChildClusteredComponent(UPrimitiveComponent * InComponent)
```

AST · строки 76–85

```
78 Если (ChildClusteredComponent != InComponent)
80   Вызывает FlushNetDormancyIfNeeded()
82   Записывает в ChildClusteredComponent значение InComponent
83   Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(UClusterUnionReplicatedProxyComponent, ChildClusteredComponent, this)
```

<a id="sym-1344300"></a>

## UClusterUnionReplicatedProxyComponent::SetParticleBoneIds

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionReplicatedProxyComponent.cpp, строка 87 · function

```
void UClusterUnionReplicatedProxyComponent::SetParticleBoneIds(const TArray<int32> & InIds)
```

AST · строки 87–102

```
89 Если (ParticleBoneIds != InIds)
91   Вызывает FlushNetDormancyIfNeeded()
93   Записывает в ParticleBoneIds значение InIds
95   Вызывает ParticleChildToParents.Reset(InIds.Num())
96   Цикл — for (int32 Index = 0; Index < InIds.Num(); ++Index)
98     Вызывает ParticleChildToParents.Add(FTransform::Identity)
100   Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(UClusterUnionReplicatedProxyComponent, ParticleBoneIds, this)
```

<a id="sym-1344301"></a>

## UClusterUnionReplicatedProxyComponent::SetParticleChildToParent

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionReplicatedProxyComponent.cpp, строка 104 · function

```
void UClusterUnionReplicatedProxyComponent::SetParticleChildToParent(int32 BoneId,const FTransform & ChildToParent)
```

AST · строки 104–117

```
106 Объявляет — int32 Index = INDEX_NONE;
107 Если (ParticleBoneIds.Find(BoneId, Index))
109   Если (!ParticleChildToParents[Index].Equals(ChildToParent))
111     Вызывает FlushNetDormancyIfNeeded()
113     Записывает в ParticleChildToParents[Index] значение ChildToParent
114     Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(UClusterUnionReplicatedProxyComponent, ParticleChildToParents, this)
```

<a id="sym-1344302"></a>

## UClusterUnionReplicatedProxyComponent::OnRep_ParentClusterUnion

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionReplicatedProxyComponent.cpp, строка 119 · function

```
void UClusterUnionReplicatedProxyComponent::OnRep_ParentClusterUnion()
```

Выполняет присваивание bNetUpdateParentClusterUnion из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 119–122

```
121 Записывает в bNetUpdateParentClusterUnion значение true
```

<a id="sym-1344303"></a>

## UClusterUnionReplicatedProxyComponent::OnRep_ChildClusteredComponent

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionReplicatedProxyComponent.cpp, строка 124 · function

```
void UClusterUnionReplicatedProxyComponent::OnRep_ChildClusteredComponent()
```

Выполняет присваивание bNetUpdateChildClusteredComponent из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 124–127

```
126 Записывает в bNetUpdateChildClusteredComponent значение true
```

<a id="sym-1344304"></a>

## UClusterUnionReplicatedProxyComponent::OnRep_ParticleBoneIds

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionReplicatedProxyComponent.cpp, строка 129 · function

```
void UClusterUnionReplicatedProxyComponent::OnRep_ParticleBoneIds()
```

Выполняет присваивание bNetUpdateParticleBoneIds из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 129–132

```
131 Записывает в bNetUpdateParticleBoneIds значение true
```

<a id="sym-1344305"></a>

## UClusterUnionReplicatedProxyComponent::OnRep_ParticleChildToParents

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionReplicatedProxyComponent.cpp, строка 134 · function

```
void UClusterUnionReplicatedProxyComponent::OnRep_ParticleChildToParents()
```

Выполняет присваивание bNetUpdateParticleChildToParents из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 134–137

```
136 Записывает в bNetUpdateParticleChildToParents значение true
```

<a id="sym-1344306"></a>

## UClusterUnionReplicatedProxyComponent::PostRepNotifies

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionReplicatedProxyComponent.cpp, строка 139 · function

```
void UClusterUnionReplicatedProxyComponent::PostRepNotifies()
```

AST · строки 139–189

```
141 Вызывает QUICK_SCOPE_CYCLE_COUNTER(UClusterUnionReplicatedProxyComponent_PostRepNotifies)
143 Вызывает UActorComponent::PostRepNotifies()
145 Если (IsPendingDeletion())
147   Завершает вызов без значения
150 Объявляет — const bool bIsValid = ParentClusterUnion.IsValid() && ChildClusteredComponent.IsValid() && !ParticleBoneIds.IsEmpty();
151 Если (!bIsValid)
157   Объявляет — const bool bIsStillWaitingOnReplication = !bNetUpdateParentClusterUnion || !bNetUpdateChildClusteredComponent || !bNetUpdateParticleBoneIds || !bNetUpdateParticleChildToParents;
158   Если (!bIsStillWaitingOnReplication)
160     Если (UWorld* World = GetWorld())
162       Вызывает World->GetTimerManager().SetTimerForNextTick(this, &UClusterUnionReplicatedProxyComponent::PostRepNotifies)
165   Завершает вызов без значения
169 Объявляет — const bool bIsInitialReplication = bNetUpdateParentClusterUnion || bNetUpdateChildClusteredComponent || bNetUpdateParticleBoneIds;
170 Если (bIsInitialReplication)
172   Вызывает AddComponentToCluster()
174   Записывает в bNetUpdateParentClusterUnion значение false
175   Записывает в bNetUpdateChildClusteredComponent значение false
176   Записывает в bNetUpdateParticleBoneIds значение false
179 Если ((bNetUpdateParticleChildToParents || bIsInitialReplication) && ParticleBoneIds.Num() == ParticleChildToParents.Num())
183   Если (!DeferSetChildToParentHandle.IsValid())
185     Вызывает DeferSetChildToParentChildUntilClusteredComponentInParentUnion()
187   Записывает в bNetUpdateParticleChildToParents значение false
```

<a id="sym-1344307"></a>

## UClusterUnionReplicatedProxyComponent::FlushNetDormancyIfNeeded

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionReplicatedProxyComponent.cpp, строка 191 · function

```
void UClusterUnionReplicatedProxyComponent::FlushNetDormancyIfNeeded()
```

AST · строки 191–202

```
193 Если (!ClusterUnionCVars::ClusterUnionUseFlushNetDormancy)
195   Завершает вызов без значения
198 Если (AActor* Owner = GetOwner())
200   Вызывает Owner->FlushNetDormancy()
```

<a id="sym-1344308"></a>

## UClusterUnionReplicatedProxyComponent::ResetTransientState

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionReplicatedProxyComponent.cpp, строка 204 · function

```
void UClusterUnionReplicatedProxyComponent::ResetTransientState()
```

AST · строки 204–212

```
206 Вызывает LastSyncedBoneIds.Reset()
208 Если (AActor* Owner = GetOwner(); Owner && DeferSetChildToParentHandle.IsValid())
210   Вызывает Owner->GetWorldTimerManager().ClearTimer(DeferSetChildToParentHandle)
```

<a id="sym-1344309"></a>

## UClusterUnionReplicatedProxyComponent::AddComponentToCluster

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionReplicatedProxyComponent.cpp, строка 214 · function

```
void UClusterUnionReplicatedProxyComponent::AddComponentToCluster()
```

AST · строки 214–257

```
216 Если (!ParentClusterUnion.IsValid() || !ChildClusteredComponent.IsValid() || IsPendingDeletion())
218   Завершает вызов без значения
223 Объявляет — TSet<int32> NewBoneIdSet{ ParticleBoneIds };
225 Объявляет — TArray<int32> ToAdd;
226 Вызывает ToAdd.Reserve(NewBoneIdSet.Num())
228 Перебор — for (int32 BoneId : NewBoneIdSet)
230   Если (!LastSyncedBoneIds.Contains(BoneId))
232     Вызывает ToAdd.Add(BoneId)
236 Если (!ToAdd.IsEmpty())
238   Вызывает ParentClusterUnion->AddComponentToCluster(ChildClusteredComponent.Get(), ToAdd)
241 Объявляет — TArray<int32> ToRemove;
242 Вызывает ToRemove.Reserve(LastSyncedBoneIds.Num())
243 Перебор — for (int32 BoneId : LastSyncedBoneIds)
245   Если (!NewBoneIdSet.Contains(BoneId))
247     Вызывает ToRemove.Add(BoneId)
251 Если (!ToRemove.IsEmpty())
253   Вызывает ParentClusterUnion->RemoveComponentBonesFromCluster(ChildClusteredComponent.Get(), ToRemove)
256 Записывает в LastSyncedBoneIds значение NewBoneIdSet
```

<a id="sym-1344310"></a>

## UClusterUnionReplicatedProxyComponent::DeferSetChildToParentChildUntilClusteredComponentInParentUnion

Source/Runtime/Engine/Private/PhysicsEngine/ClusterUnionReplicatedProxyComponent.cpp, строка 259 · function

```
void UClusterUnionReplicatedProxyComponent::DeferSetChildToParentChildUntilClusteredComponentInParentUnion()
```

AST · строки 259–276

```
261 Если (!ParentClusterUnion.IsValid() || !ChildClusteredComponent.IsValid() || IsPendingDeletion())
263   Завершает вызов без значения
266 Вызывает DeferSetChildToParentHandle.Invalidate()
268 Если (ParentClusterUnion->IsComponentAdded(ChildClusteredComponent.Get()))
270   Вызывает ParentClusterUnion->ForceSetChildToParent(ChildClusteredComponent.Get(), ParticleBoneIds, ParticleChildToParents)
272 Иначе
272   Если (AActor* Owner = GetOwner())
274     Записывает в DeferSetChildToParentHandle значение Owner->GetWorldTimerManager().SetTimerForNextTick(this, &UClusterUnionReplicatedProxyComponent::DeferSetChildToParentChildUntilClusteredComponentInParentUnion)
```

<a id="sym-1344311"></a>

## CaptureOverlap

Source/Runtime/Engine/Private/PhysicsEngine/CollisionAnalyzerCapture.cpp, строка 12 · function

```
void CaptureOverlap(const UWorld * World,const FPhysicsGeometryCollection & PGeom,const FTransform & InGeomTransform,ECAQueryMode::Type QueryMode,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams,TArray<FOverlapResult> & Results,double CPUTime)
```

AST · строки 12–41

```
16 Если (bSkipCapture || !GCollisionAnalyzerIsRecording || !IsInGameThread())
18   Завершает вызов без значения
21 Объявляет — ECAQueryShape::Type QueryShape = ECAQueryShape::Sphere;
22 Объявляет — FVector Dims(0, 0, 0);
23 Объявляет — FQuat UseRot = InGeomTransform.GetRotation();
24 Вызывает ConvertGeometryCollection(PGeom, UseRot, QueryShape, Dims)
26 Объявляет — TArray<FHitResult> HitResults;
27 Перебор — for (const FOverlapResult& OverlapResult : Results)
29   Объявляет — FHitResult NewResult = FHitResult(0.f);
30   Записывает в NewResult.bBlockingHit значение OverlapResult.bBlockingHit
31   Записывает в NewResult.HitObjectHandle значение OverlapResult.OverlapObjectHandle
32   Записывает в NewResult.Component значение OverlapResult.Component
33   Записывает в NewResult.Item значение OverlapResult.GetItemIndex()
34   Вызывает HitResults.Add(NewResult)
37 Объявляет — TArray<FHitResult> TouchAllResults;
40 Вызывает FCollisionAnalyzerModule::Get()->CaptureQuery(InGeomTransform.GetTranslation(), FVector(0, 0, 0), UseRot, ECAQueryType::GeomOverlap, QueryShape, QueryMode, Dims, TraceChannel, Params, ResponseParams, ObjectParams, HitResults, TouchAllResults, CPUTime)
```

<a id="sym-1344312"></a>

## CaptureOverlap

Source/Runtime/Engine/Private/PhysicsEngine/CollisionAnalyzerCapture.cpp, строка 43 · function

```
void CaptureOverlap(const UWorld * World,const FCollisionShape & PGeom,const FTransform & InGeomTransform,ECAQueryMode::Type QueryMode,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams,TArray<FOverlapResult> & Results,double CPUTime)
```

AST · строки 43–72

```
47 Если (bSkipCapture || !GCollisionAnalyzerIsRecording || !IsInGameThread())
49   Завершает вызов без значения
52 Объявляет — ECAQueryShape::Type QueryShape = ECAQueryShape::Sphere;
53 Объявляет — FVector Dims(0, 0, 0);
54 Объявляет — FQuat UseRot = InGeomTransform.GetRotation();
55 Вызывает CollisionShapeToAnalyzerType(PGeom, QueryShape, Dims)
57 Объявляет — TArray<FHitResult> HitResults;
58 Перебор — for(const FOverlapResult& OverlapResult : Results)
60   Объявляет — FHitResult NewResult = FHitResult(0.f);
61   Записывает в NewResult.bBlockingHit значение OverlapResult.bBlockingHit
62   Записывает в NewResult.HitObjectHandle значение OverlapResult.OverlapObjectHandle
63   Записывает в NewResult.Component значение OverlapResult.Component
64   Записывает в NewResult.Item значение OverlapResult.GetItemIndex()
65   Вызывает HitResults.Add(NewResult)
68 Объявляет — TArray<FHitResult> TouchAllResults;
71 Вызывает FCollisionAnalyzerModule::Get()->CaptureQuery(InGeomTransform.GetTranslation(), FVector(0, 0, 0), UseRot, ECAQueryType::GeomOverlap, QueryShape, QueryMode, Dims, TraceChannel, Params, ResponseParams, ObjectParams, HitResults, TouchAllResults, CPUTime)
```

<a id="sym-1344313"></a>

## ConvertGeometryCollection

Source/Runtime/Engine/Private/PhysicsEngine/CollisionAnalyzerCapture.h, строка 22 · function

```
void ConvertGeometryCollection(const FPhysicsGeometryCollection & GeomCollection,FQuat & InOutRot,ECAQueryShape::Type & OutQueryShape,FVector & OutDims)
```

AST · строки 22–62

```
24 Записывает в OutQueryShape значение ECAQueryShape::Capsule
25 Записывает в OutDims значение FVector(0, 0, 0)
27 Выбор ветви — switch (GeomCollection.GetType())
29   Ветка ECollisionShapeType::Capsule
31     Записывает в OutQueryShape значение ECAQueryShape::Capsule
32     Объявляет — const auto& CapsuleGeom = GeomCollection.GetCapsuleGeometry();
33     Записывает в OutDims значение FVector(CapsuleGeom.GetRadiusf(), CapsuleGeom.GetRadiusf(), CapsuleGeom.GetHeightf() * 0.5f + CapsuleGeom.GetRadiusf())
34     Выходит из ближайшего цикла или switch — break;
37   Ветка ECollisionShapeType::Sphere
39     Записывает в OutQueryShape значение ECAQueryShape::Sphere
40     Объявляет — const auto& SphereGeom = GeomCollection.GetSphereGeometry();
41     Записывает в OutDims значение FVector(SphereGeom.GetRadiusf())
42     Выходит из ближайшего цикла или switch — break;
45   Ветка ECollisionShapeType::Box
47     Записывает в OutQueryShape значение ECAQueryShape::Box
48     Объявляет — const auto& BoxGeom = GeomCollection.GetBoxGeometry();
49     Записывает в OutDims значение FVector(BoxGeom.Extents() * 0.5f)
50     Выходит из ближайшего цикла или switch — break;
53   Ветка ECollisionShapeType::Convex
55     Записывает в OutQueryShape значение ECAQueryShape::Convex
56     Выходит из ближайшего цикла или switch — break;
59   Ветка default
60     Вызывает UE_LOGF(LogCollision, Warning, "CaptureGeomSweep: Unknown geom type.")
```

<a id="sym-1344314"></a>

## CollisionShapeToAnalyzerType

Source/Runtime/Engine/Private/PhysicsEngine/CollisionAnalyzerCapture.h, строка 64 · function

```
bool CollisionShapeToAnalyzerType(const FCollisionShape & InShape,ECAQueryShape::Type & OutType,FVector & OutDims)
```

AST · строки 64–93

```
66 Выбор ветви — switch(InShape.ShapeType)
68   Ветка ECollisionShape::Sphere
70     Записывает в OutType значение ECAQueryShape::Sphere
71     Записывает в OutDims значение FVector(InShape.GetSphereRadius())
72     Возвращает true
74   Ветка ECollisionShape::Capsule
76     Записывает в OutType значение ECAQueryShape::Capsule
77     Объявляет — const float CapsuleRadius = InShape.GetCapsuleRadius();
78     Записывает в OutDims значение FVector(CapsuleRadius, CapsuleRadius, InShape.GetCapsuleHalfHeight() + CapsuleRadius)
79     Возвращает true
81   Ветка ECollisionShape::Box
83     Записывает в OutType значение ECAQueryShape::Box
84     Записывает в OutDims значение InShape.GetBox()
85     Возвращает true
87   Ветка default
88     Выходит из ближайшего цикла или switch — break;
91 Вызывает UE_LOGF(LogCollision, Warning, "CaptureGeomSweep: Unknown geom type.")
92 Возвращает false
```

<a id="sym-1344315"></a>

## CaptureGeomSweep

Source/Runtime/Engine/Private/PhysicsEngine/CollisionAnalyzerCapture.h, строка 96 · function

```
void CaptureGeomSweep(const UWorld * World,const FVector & Start,const FVector & End,const FQuat & Rot,ECAQueryMode::Type QueryMode,const FCollisionShape & PGeom,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams,const TArray<FHitResult> & Results,double CPUTime)
```

AST · строки 96–117

```
98 Если (bSkipCapture || !GCollisionAnalyzerIsRecording || !IsInGameThread())
100   Завершает вызов без значения
104 Объявляет — ECAQueryShape::Type QueryShape;
105 Объявляет — FVector Dims(0, 0, 0);
106 Вызывает CollisionShapeToAnalyzerType(PGeom, QueryShape, Dims)
109 Записывает в bSkipCapture значение true
110 Объявляет — TArray<FHitResult> TouchAllResults;
111 Вызывает FPhysicsInterface::GeomSweepMulti(World, PGeom, Rot, TouchAllResults, Start, End, DefaultCollisionChannel, Params, ResponseParams, FCollisionObjectQueryParams(FCollisionObjectQueryParams::InitType::AllObjects))
113 Записывает в bSkipCapture значение false
116 Вызывает FCollisionAnalyzerModule::Get()->CaptureQuery(Start, End, Rot, ECAQueryType::GeomSweep, QueryShape, QueryMode, Dims, TraceChannel, Params, ResponseParams, ObjectParams, Results, TouchAllResults, CPUTime)
```

<a id="sym-1344316"></a>

## CaptureGeomSweep

Source/Runtime/Engine/Private/PhysicsEngine/CollisionAnalyzerCapture.h, строка 120 · function

```
void CaptureGeomSweep(const UWorld * World,const FVector & Start,const FVector & End,const FQuat & GeomRot,ECAQueryMode::Type QueryMode,const FPhysicsGeometryCollection & GeomCollection,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams,const TArray<FHitResult> & Results,double CPUTime)
```

AST · строки 120–142

```
122 Если (bSkipCapture || !GCollisionAnalyzerIsRecording || !IsInGameThread())
124   Завершает вызов без значения
128 Объявляет — ECAQueryShape::Type QueryShape = ECAQueryShape::Sphere;
129 Объявляет — FVector Dims(0, 0, 0);
130 Объявляет — FQuat UseRot = GeomRot;
131 Вызывает ConvertGeometryCollection(GeomCollection, UseRot, QueryShape, Dims)
134 Записывает в bSkipCapture значение true
135 Объявляет — TArray<FHitResult> TouchAllResults;
136 Вызывает FPhysicsInterface::GeomSweepMulti(World, GeomCollection, UseRot, TouchAllResults, Start, End, DefaultCollisionChannel, Params, ResponseParams, FCollisionObjectQueryParams(FCollisionObjectQueryParams::InitType::AllObjects))
138 Записывает в bSkipCapture значение false
141 Вызывает FCollisionAnalyzerModule::Get()->CaptureQuery(Start, End, UseRot, ECAQueryType::GeomSweep, QueryShape, QueryMode, Dims, TraceChannel, Params, ResponseParams, ObjectParams, Results, TouchAllResults, CPUTime)
```

<a id="sym-1344317"></a>

## CaptureRaycast

Source/Runtime/Engine/Private/PhysicsEngine/CollisionAnalyzerCapture.h, строка 145 · function

```
void CaptureRaycast(const UWorld * World,const FVector & Start,const FVector & End,ECAQueryMode::Type QueryMode,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams,const TArray<FHitResult> & Results,double CPUTime)
```

AST · строки 145–159

```
147 Если (bSkipCapture || !GCollisionAnalyzerIsRecording || !IsInGameThread())
149   Завершает вызов без значения
153 Записывает в bSkipCapture значение true
154 Объявляет — TArray<FHitResult> TouchAllResults;
155 Вызывает FPhysicsInterface::RaycastMulti(World, TouchAllResults, Start, End, DefaultCollisionChannel, Params, ResponseParams, FCollisionObjectQueryParams(FCollisionObjectQueryParams::InitType::AllObjects))
156 Записывает в bSkipCapture значение false
158 Вызывает FCollisionAnalyzerModule::Get()->CaptureQuery(Start, End, FQuat::Identity, ECAQueryType::Raycast, ECAQueryShape::Sphere, QueryMode, FVector(0, 0, 0), TraceChannel, Params, ResponseParams, ObjectParams, Results, TouchAllResults, CPUTime)
```

<a id="sym-1344318"></a>

## CaptureOverlap

Source/Runtime/Engine/Private/PhysicsEngine/CollisionAnalyzerCapture.h, строка 161 · prototype

```
void CaptureOverlap(const UWorld * World,const FPhysicsGeometryCollection & PGeom,const FTransform & InGeomTransform,ECAQueryMode::Type QueryMode,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams,TArray<FOverlapResult> & Results,double CPUTime)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344311)

<a id="sym-1344319"></a>

## CaptureOverlap

Source/Runtime/Engine/Private/PhysicsEngine/CollisionAnalyzerCapture.h, строка 163 · prototype

```
void CaptureOverlap(const UWorld * World,const FCollisionShape & PGeom,const FTransform & InGeomTransform,ECAQueryMode::Type QueryMode,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParams,const struct FCollisionObjectQueryParams & ObjectParams,TArray<FOverlapResult> & Results,double CPUTime)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344312)

<a id="sym-1344320"></a>

## ConvertToHitType

Source/Runtime/Engine/Private/PhysicsEngine/CollisionQueryFilterCallback.cpp, строка 11 · function

```
ECollisionQueryHitType ConvertToHitType(const Chaos::Filter::ENarrowFilterResult FilterResult)
```

AST · строки 11–20

```
13 Выбор ветви — switch (FilterResult)
15   Ветка Chaos::Filter::ENarrowFilterResult::None
15     Возвращает ECollisionQueryHitType::None
16   Ветка Chaos::Filter::ENarrowFilterResult::Overlap
16     Возвращает ECollisionQueryHitType::Touch
17   Ветка Chaos::Filter::ENarrowFilterResult::Block
17     Возвращает ECollisionQueryHitType::Block
18   Ветка default
18     Возвращает ECollisionQueryHitType::None
```

<a id="sym-1344321"></a>

## FCollisionQueryFilterCallback::CalcQueryHitType

Source/Runtime/Engine/Private/PhysicsEngine/CollisionQueryFilterCallback.cpp, строка 22 · function

```
ECollisionQueryHitType FCollisionQueryFilterCallback::CalcQueryHitType(const FQueryFilterData & QueryFilter,const FShapeFilterData & ShapeFilter,bool bPreFilter)
```

AST · строки 22–51

```
24 Объявляет — const ECollisionQueryHitType HitType = ConvertToHitType(QueryFilter.NarrowFilter(ShapeFilter));
25 Если (HitType == ECollisionQueryHitType::None)
27   Возвращает HitType
31 Объявляет — const FQueryFilterData::EQueryType QueryType = QueryFilter.GetQueryType();
32 Если (QueryType == FQueryFilterData::EQueryType::ObjectType)
36   Если (bPreFilter && QueryFilter.IsMultiQuery())
38     Возвращает ECollisionQueryHitType::Touch
41 Иначе
45   Если (QueryFilter.GetCollisionChannelIndex() == ECC_OverlapAll_Deprecated)
47     Возвращает ECollisionQueryHitType::Touch
50 Возвращает HitType
```

<a id="sym-1344322"></a>

## FCollisionQueryFilterCallback::PostFilter

Source/Runtime/Engine/Private/PhysicsEngine/CollisionQueryFilterCallback.cpp, строка 53 · function

```
ECollisionQueryHitType FCollisionQueryFilterCallback::PostFilter(const FQueryFilterData & FilterData,const ChaosInterface::FQueryHit & Hit)
```

Возвращает результат PostFilterImp с аргументами FilterData, Hit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает PostFilterImp(FilterData, Hit)
```

<a id="sym-1344323"></a>

## FCollisionQueryFilterCallback::PreFilter

Source/Runtime/Engine/Private/PhysicsEngine/CollisionQueryFilterCallback.cpp, строка 58 · function

```
ECollisionQueryHitType FCollisionQueryFilterCallback::PreFilter(const FQueryFilterData & FilterData,const Chaos::FPerShapeData & Shape,const Chaos::FGeometryParticle & Actor)
```

Возвращает результат PreFilterImp с аргументами FilterData, Shape, Actor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает PreFilterImp(FilterData, Shape, Actor)
```

<a id="sym-1344324"></a>

## FCollisionQueryFilterCallback::PostFilter

Source/Runtime/Engine/Private/PhysicsEngine/CollisionQueryFilterCallback.cpp, строка 63 · function

```
ECollisionQueryHitType FCollisionQueryFilterCallback::PostFilter(const FQueryFilterData & FilterData,const ChaosInterface::FPTQueryHit & Hit)
```

Возвращает результат PostFilterImp с аргументами FilterData, Hit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает PostFilterImp(FilterData, Hit)
```

<a id="sym-1344325"></a>

## FCollisionQueryFilterCallback::PreFilter

Source/Runtime/Engine/Private/PhysicsEngine/CollisionQueryFilterCallback.cpp, строка 68 · function

```
ECollisionQueryHitType FCollisionQueryFilterCallback::PreFilter(const FQueryFilterData & FilterData,const Chaos::FPerShapeData & Shape,const Chaos::FGeometryParticleHandle & Actor)
```

Возвращает результат PreFilterImp с аргументами FilterData, Shape, Actor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает PreFilterImp(FilterData, Shape, Actor)
```

<a id="sym-1344326"></a>

## FCollisionQueryFilterCallback::PreFilterBaseImp

Source/Runtime/Engine/Private/PhysicsEngine/CollisionQueryFilterCallback.cpp, строка 74 · function

```
ECollisionQueryHitType FCollisionQueryFilterCallback::PreFilterBaseImp(const FQueryFilterData & FilterData,const Chaos::FPerShapeData & Shape,const TParticle & Actor)
```

AST · строки 74–95

```
78 Если (!Shape.GetQueryEnabled())
80   Возвращает ECollisionQueryHitType::None
83 Объявляет — const FCombinedShapeFilterData CombinedShapeFilter = ChaosInterface::GetCombinedShapeFilterData(Shape);
85 Объявляет — FBodyInstance* BodyInstance = nullptr;
87 Если (std::is_same<TParticle, Chaos::FGeometryParticle>::value)
89   Ветка препроцессора — #if ENABLE_PREFILTER_LOGGING || DETECT_SQ_HITCHES
90     Записывает в BodyInstance значение ChaosInterface::GetUserData(Actor)
94 Возвращает PreFilterImp(FilterData, CombinedShapeFilter, BodyInstance)
```

<a id="sym-1344327"></a>

## FCollisionQueryFilterCallback::PreFilterImp

Source/Runtime/Engine/Private/PhysicsEngine/CollisionQueryFilterCallback.cpp, строка 97 · function

```
ECollisionQueryHitType FCollisionQueryFilterCallback::PreFilterImp(const FQueryFilterData & FilterData,const Chaos::FPerShapeData & Shape,const Chaos::FGeometryParticle & Actor)
```

Возвращает результат PreFilterBaseImp с аргументами FilterData, Shape, Actor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает PreFilterBaseImp(FilterData, Shape, Actor)
```

<a id="sym-1344328"></a>

## FCollisionQueryFilterCallback::PreFilterImp

Source/Runtime/Engine/Private/PhysicsEngine/CollisionQueryFilterCallback.cpp, строка 102 · function

```
ECollisionQueryHitType FCollisionQueryFilterCallback::PreFilterImp(const FQueryFilterData & FilterData,const Chaos::FPerShapeData & Shape,const Chaos::FGeometryParticleHandle & Actor)
```

Возвращает результат PreFilterBaseImp с аргументами FilterData, Shape, Actor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает PreFilterBaseImp(FilterData, Shape, Actor)
```

<a id="sym-1344329"></a>

## FCollisionQueryFilterCallback::PreFilterImp

Source/Runtime/Engine/Private/PhysicsEngine/CollisionQueryFilterCallback.cpp, строка 107 · function

```
ECollisionQueryHitType FCollisionQueryFilterCallback::PreFilterImp(const FQueryFilterData & FilterData,const FCombinedShapeFilterData & CombinedShapeFilter,const FBodyInstance * BodyInstance)
```

AST · строки 107–208

```
109 Ветка препроцессора — #if DETECT_SQ_HITCHES
110   Объявляет — FPreFilterRecord* PreFilterRecord = nullptr;
111   Если (bRecordHitches && (IsInGameThread() || FSQHitchRepeaterCVars::SQHitchDetectionForceNames))
113     Вызывает PreFilterHitchInfo.AddZeroed()
114     Записывает в PreFilterRecord значение &PreFilterHitchInfo[PreFilterHitchInfo.Num() - 1]
116     Если (BodyInstance)
118       Если (UPrimitiveComponent* OwnerComp = BodyInstance->OwnerComponent.Get())
120         Записывает в PreFilterRecord->OwnerComponentReadableName значение OwnerComp->GetReadableName()
126 Объявляет — const FInstanceData& ShapeInstanceData = CombinedShapeFilter.GetInstanceData();
127 Объявляет — const FShapeFilterData& ShapeFilter = CombinedShapeFilter.GetShapeFilterData();
129 Ветка препроцессора — #if ENABLE_PREFILTER_LOGGING
130   Объявляет — static bool bLoggingEnabled = false;
131   Если (bLoggingEnabled)
133     Если (BodyInstance && BodyInstance->OwnerComponent.IsValid())
135       Вызывает UE_LOG(LogCollision, Warning, TEXT("[PREFILTER] against %s[%s] : About to check "), (BodyInstance->OwnerComponent.Get()->GetOwner()) ? *BodyInstance->OwnerComponent.Get()->GetOwner()->GetName() : TEXT("NO OWNER"), *BodyInstance->OwnerComponent.Get()->GetName())
140     Вызывает UE_LOGF(LogCollision, Warning, "ShapeInstanceData : %ls", *ShapeInstanceData.ToString())
141     Вызывает UE_LOGF(LogCollision, Warning, "ShapeFilter : %ls", *ShapeFilter.ToString())
142     Вызывает UE_LOGF(LogCollision, Warning, "QueryFilter : %ls", *FilterData.ToString())
148 Объявляет — const Chaos::EFilterFlags ShapeFlags = ShapeFilter.GetFlags();
149 Объявляет — const Chaos::EFilterFlags QuerierFlags = FilterData.GetFlags();
150 Объявляет — const Chaos::EFilterFlags CommonFlags = ShapeFlags & QuerierFlags;
153 Если (!(CommonFlags & Chaos::EFilterFlags::SimpleCollision) && !(CommonFlags & Chaos::EFilterFlags::ComplexCollision))
155   Возвращает (PreFilterReturnValue = ECollisionQueryHitType::None)
158 Объявляет — ECollisionQueryHitType Result = FCollisionQueryFilterCallback::CalcQueryHitType(FilterData, ShapeFilter, true);
160 Если (Result == ECollisionQueryHitType::Touch && bIgnoreTouches)
162   Записывает в Result значение ECollisionQueryHitType::None
165 Если (Result == ECollisionQueryHitType::Block && bIgnoreBlocks)
167   Записывает в Result значение ECollisionQueryHitType::None
171 Если (Result != ECollisionQueryHitType::None)
174   Если (IgnoreActors.Contains(ShapeInstanceData.GetOwnerId()))
177     Записывает в Result значение ECollisionQueryHitType::None
180   Если (IgnoreComponents.Contains(ShapeInstanceData.GetComponentId()))
183     Записывает в Result значение ECollisionQueryHitType::None
187 Ветка препроцессора — #if ENABLE_PREFILTER_LOGGING
188   Если (bLoggingEnabled)
190     Объявляет — uint32 QuerierChannel = FilterData.GetCollisionChannelIndex();
191     Вызывает UE_LOGF(LogCollision, Log, "[PREFILTER] Result for Querier [CHANNEL: %d, FLAG: %x] [%d]", QuerierChannel, QuerierFlags, (int32)Result)
195 Если (bIsOverlapQuery && Result == ECollisionQueryHitType::Block)
197   Записывает в Result значение ECollisionQueryHitType::Touch
200 Ветка препроцессора — #if DETECT_SQ_HITCHES
201   Если (PreFilterRecord)
203     Записывает в PreFilterRecord->Result значение Result
207 Возвращает (PreFilterReturnValue = Result)
```

<a id="sym-1344330"></a>

## FCollisionQueryFilterCallback::PostFilterImp

Source/Runtime/Engine/Private/PhysicsEngine/CollisionQueryFilterCallback.cpp, строка 211 · function

```
ECollisionQueryHitType FCollisionQueryFilterCallback::PostFilterImp(const FQueryFilterData & FilterData,bool bIsOverlap)
```

AST · строки 211–232

```
213 Если (!bIsSweep)
215   Возвращает ECollisionQueryHitType::Block
217 Иначе
217   Если (bIsOverlap && bDiscardInitialOverlaps)
219     Возвращает ECollisionQueryHitType::None
221   Иначе
223     Если (bIsOverlap && PreFilterReturnValue == ECollisionQueryHitType::Block)
227       Возвращает ECollisionQueryHitType::Touch
230     Возвращает PreFilterReturnValue
```

<a id="sym-1344331"></a>

## FCollisionQueryFilterCallback::PostFilterImp

Source/Runtime/Engine/Private/PhysicsEngine/CollisionQueryFilterCallback.cpp, строка 234 · function

```
ECollisionQueryHitType FCollisionQueryFilterCallback::PostFilterImp(const FQueryFilterData & FilterData,const ChaosInterface::FQueryHit & Hit)
```

AST · строки 234–246

```
237 Если (!bIsSweep)
239   Возвращает ECollisionQueryHitType::None
242 Объявляет — const auto& SweepHit = static_cast<const ChaosInterface::FLocationHit&>(Hit);
243 Объявляет — const bool bIsOverlap = ChaosInterface::HadInitialOverlap(SweepHit);
245 Возвращает PostFilterImp(FilterData, bIsOverlap)
```

<a id="sym-1344332"></a>

## FCollisionQueryFilterCallback::PostFilterImp

Source/Runtime/Engine/Private/PhysicsEngine/CollisionQueryFilterCallback.cpp, строка 248 · function

```
ECollisionQueryHitType FCollisionQueryFilterCallback::PostFilterImp(const FQueryFilterData & FilterData,const ChaosInterface::FPTQueryHit & Hit)
```

AST · строки 248–260

```
251 Если (!bIsSweep)
253   Возвращает ECollisionQueryHitType::None
256 Объявляет — const auto& SweepHit = static_cast<const ChaosInterface::FPTLocationHit&>(Hit);
257 Объявляет — const bool bIsOverlap = ChaosInterface::HadInitialOverlap(SweepHit);
259 Возвращает PostFilterImp(FilterData, bIsOverlap)
```

<a id="sym-1344333"></a>

## FCollisionQueryFilterCallback::FCollisionQueryFilterCallback

Source/Runtime/Engine/Private/PhysicsEngine/CollisionQueryFilterCallback.h, строка 47 · function

```
FCollisionQueryFilterCallback::FCollisionQueryFilterCallback(const FCollisionQueryParams & InQueryParams,bool bInIsSweep)
```

AST · строки 47–60

```
48 Инициализирует — : IgnoreComponents(InQueryParams.GetIgnoredComponents()) , IgnoreActors(InQueryParams.GetIgnoredSourceObjects()) #if DETECT_SQ_HITCHES , bRecordHitches(false) #endif , bIsSweep(bInIsSweep)
55 Записывает в PreFilterReturnValue значение ECollisionQueryHitType::None
56 Записывает в bIsOverlapQuery значение false
57 Записывает в bIgnoreTouches значение InQueryParams.bIgnoreTouches
58 Записывает в bIgnoreBlocks значение InQueryParams.bIgnoreBlocks
59 Записывает в bDiscardInitialOverlaps значение !InQueryParams.bFindInitialOverlaps
```

<a id="sym-1344334"></a>

## FCollisionQueryFilterCallback::~FCollisionQueryFilterCallback

Source/Runtime/Engine/Private/PhysicsEngine/CollisionQueryFilterCallback.h, строка 61 · prototype

```
FCollisionQueryFilterCallback::~FCollisionQueryFilterCallback()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1344335"></a>

## FCollisionQueryFilterCallback::CalcQueryHitType

Source/Runtime/Engine/Private/PhysicsEngine/CollisionQueryFilterCallback.h, строка 63 · prototype

```
ECollisionQueryHitType FCollisionQueryFilterCallback::CalcQueryHitType(const FQueryFilterData & QueryFilter,const FShapeFilterData & ShapeFilter,bool bPreFilter=false)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344321)

<a id="sym-1344336"></a>

## FCollisionQueryFilterCallback::PostFilter

Source/Runtime/Engine/Private/PhysicsEngine/CollisionQueryFilterCallback.h, строка 65 · prototype

```
ECollisionQueryHitType FCollisionQueryFilterCallback::PostFilter(const FQueryFilterData & FilterData,const ChaosInterface::FQueryHit & Hit)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344322)

<a id="sym-1344337"></a>

## FCollisionQueryFilterCallback::PostFilter

Source/Runtime/Engine/Private/PhysicsEngine/CollisionQueryFilterCallback.h, строка 66 · prototype

```
ECollisionQueryHitType FCollisionQueryFilterCallback::PostFilter(const FQueryFilterData & FilterData,const ChaosInterface::FPTQueryHit & Hit)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344324)

<a id="sym-1344338"></a>

## FCollisionQueryFilterCallback::PreFilter

Source/Runtime/Engine/Private/PhysicsEngine/CollisionQueryFilterCallback.h, строка 68 · prototype

```
ECollisionQueryHitType FCollisionQueryFilterCallback::PreFilter(const FQueryFilterData & FilterData,const Chaos::FPerShapeData & Shape,const Chaos::FGeometryParticle & Actor)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344323)

<a id="sym-1344339"></a>

## FCollisionQueryFilterCallback::PreFilter

Source/Runtime/Engine/Private/PhysicsEngine/CollisionQueryFilterCallback.h, строка 69 · prototype

```
ECollisionQueryHitType FCollisionQueryFilterCallback::PreFilter(const FQueryFilterData & FilterData,const Chaos::FPerShapeData & Shape,const Chaos::FGeometryParticleHandle & Actor)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344325)

<a id="sym-1344340"></a>

## FCollisionQueryFilterCallback::PreFilterBaseImp

Source/Runtime/Engine/Private/PhysicsEngine/CollisionQueryFilterCallback.h, строка 87 · prototype

```
ECollisionQueryHitType FCollisionQueryFilterCallback::PreFilterBaseImp(const FQueryFilterData & FilterData,const Chaos::FPerShapeData & Shape,const TParticle & Actor)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344326)

<a id="sym-1344341"></a>

## FCollisionQueryFilterCallback::PreFilterImp

Source/Runtime/Engine/Private/PhysicsEngine/CollisionQueryFilterCallback.h, строка 89 · prototype

```
ECollisionQueryHitType FCollisionQueryFilterCallback::PreFilterImp(const FQueryFilterData & FilterData,const Chaos::FPerShapeData & Shape,const Chaos::FGeometryParticle & Actor)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344327)

<a id="sym-1344342"></a>

## FCollisionQueryFilterCallback::PreFilterImp

Source/Runtime/Engine/Private/PhysicsEngine/CollisionQueryFilterCallback.h, строка 90 · prototype

```
ECollisionQueryHitType FCollisionQueryFilterCallback::PreFilterImp(const FQueryFilterData & FilterData,const Chaos::FPerShapeData & Shape,const Chaos::FGeometryParticleHandle & Actor)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344328)

<a id="sym-1344343"></a>

## FCollisionQueryFilterCallback::PreFilterImp

Source/Runtime/Engine/Private/PhysicsEngine/CollisionQueryFilterCallback.h, строка 91 · prototype

```
ECollisionQueryHitType FCollisionQueryFilterCallback::PreFilterImp(const FQueryFilterData & FilterData,const FCombinedShapeFilterData & CombinedShapeFilterData,const FBodyInstance * BodyInstance)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344329)

<a id="sym-1344344"></a>

## FCollisionQueryFilterCallback::PostFilterImp

Source/Runtime/Engine/Private/PhysicsEngine/CollisionQueryFilterCallback.h, строка 93 · prototype

```
ECollisionQueryHitType FCollisionQueryFilterCallback::PostFilterImp(const FQueryFilterData & FilterData,bool bIsOverlap)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344330)

<a id="sym-1344345"></a>

## FCollisionQueryFilterCallback::PostFilterImp

Source/Runtime/Engine/Private/PhysicsEngine/CollisionQueryFilterCallback.h, строка 94 · prototype

```
ECollisionQueryHitType FCollisionQueryFilterCallback::PostFilterImp(const FQueryFilterData & FilterData,const ChaosInterface::FQueryHit & Hit)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344331)

<a id="sym-1344346"></a>

## FCollisionQueryFilterCallback::PostFilterImp

Source/Runtime/Engine/Private/PhysicsEngine/CollisionQueryFilterCallback.h, строка 95 · prototype

```
ECollisionQueryHitType FCollisionQueryFilterCallback::PostFilterImp(const FQueryFilterData & FilterData,const ChaosInterface::FPTQueryHit & Hit)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344332)

<a id="sym-1344347"></a>

## FCollisionStructure::FCollisionStructure

Source/Runtime/Engine/Private/PhysicsEngine/CollisionStructure.cpp, строка 8 · function

```
FCollisionStructure::FCollisionStructure()
```

AST · строки 8–11

```
9 Пустое тело функции.
```

<a id="sym-1344348"></a>

## FCollisionStructure::CreateCollisionEntry

Source/Runtime/Engine/Private/PhysicsEngine/CollisionStructure.cpp, строка 13 · function

```
int32 FCollisionStructure::CreateCollisionEntry(const FKAggregateGeom & InGeom,const FTransform & InTransform,const FCollisionFilterData & InQueryFilter,const FCollisionFilterData & InSimFilter)
```

AST · строки 13–39

```
15 Объявляет — int32 NewEntryIndex = INDEX_NONE;
17 Если (FreeList.Num() > 0)
19   Записывает в NewEntryIndex значение FreeList.Pop()
21 Иначе
23   Записывает в NewEntryIndex значение ValidFlag.AddUninitialized()
24   Вызывает Bounds.AddUninitialized()
25   Вызывает Geom.AddUninitialized()
26   Вызывает Transform.AddUninitialized()
27   Вызывает QueryFilter.AddUninitialized()
28   Вызывает SimFilter.AddUninitialized()
31 Записывает в ValidFlag[NewEntryIndex] значение true
32 Записывает в Geom[NewEntryIndex] значение InGeom
33 Записывает в Transform[NewEntryIndex] значение InTransform
34 Записывает в QueryFilter[NewEntryIndex] значение InQueryFilter
35 Записывает в SimFilter[NewEntryIndex] значение InSimFilter
36 Вызывает UpdateBounds(NewEntryIndex)
38 Возвращает NewEntryIndex
```

<a id="sym-1344349"></a>

## FCollisionStructure::DestroyCollisionEntry

Source/Runtime/Engine/Private/PhysicsEngine/CollisionStructure.cpp, строка 41 · function

```
void FCollisionStructure::DestroyCollisionEntry(int32 EntryIndex)
```

AST · строки 41–48

```
43 Если (EntryIsValid(EntryIndex))
45   Записывает в ValidFlag[EntryIndex] значение false
46   Вызывает FreeList.Add(EntryIndex)
```

<a id="sym-1344350"></a>

## FCollisionStructure::SetEntryTransform

Source/Runtime/Engine/Private/PhysicsEngine/CollisionStructure.cpp, строка 50 · function

```
void FCollisionStructure::SetEntryTransform(int32 EntryIndex,const FTransform & InTransform)
```

AST · строки 50–57

```
52 Если (EntryIsValid(EntryIndex))
54   Записывает в Transform[EntryIndex] значение InTransform
55   Вызывает UpdateBounds(EntryIndex)
```

<a id="sym-1344351"></a>

## FCollisionStructure::UpdateBounds

Source/Runtime/Engine/Private/PhysicsEngine/CollisionStructure.cpp, строка 59 · function

```
void FCollisionStructure::UpdateBounds(int32 EntryIndex)
```

AST · строки 59–63

```
61 Вызывает check(EntryIsValid(EntryIndex))
62 Записывает в Bounds[EntryIndex] значение Geom[EntryIndex].CalcAABB(Transform[EntryIndex])
```

<a id="sym-1344352"></a>

## FCollisionStructure::RaycastSingle

Source/Runtime/Engine/Private/PhysicsEngine/CollisionStructure.cpp, строка 65 · function

```
bool FCollisionStructure::RaycastSingle(const FVector & Start,const FVector & End,FHitResult & OutHit,const FCollisionFilterData & InQueryFilter)
```

AST · строки 65–92

```
67 Объявляет — bool bBlockingHit = false;
69 Объявляет — const FVector Delta = End - Start;
70 Объявляет — const float DeltaMag = Delta.Size();
71 Если (DeltaMag > UE_KINDA_SMALL_NUMBER)
73   Объявляет — const FVector OneOverDelta = Delta/ DeltaMag;
75   Объявляет — const int32 NumEntries = ValidFlag.Num();
76   Цикл — for (int32 EntryIdx = 0; EntryIdx < NumEntries; EntryIdx++)
79     Если (ValidFlag[EntryIdx])
82       Если (FMath::LineBoxIntersection(Bounds[EntryIdx], Start, End, Delta, OneOverDelta))
91 Возвращает bBlockingHit
```

<a id="sym-1344353"></a>

## FCollisionStructure::EntryIsValid

Source/Runtime/Engine/Private/PhysicsEngine/CollisionStructure.cpp, строка 95 · function

```
bool FCollisionStructure::EntryIsValid(int32 EntryIndex)
```

AST · строки 95–98

```
97 Возвращает ValidFlag.IsValidIndex(EntryIndex) && ValidFlag[EntryIndex]
```

<a id="sym-1344354"></a>

## FCollisionStructure::FCollisionStructure

Source/Runtime/Engine/Private/PhysicsEngine/CollisionStructure.h, строка 21 · prototype

```
FCollisionStructure::FCollisionStructure()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344347)

<a id="sym-1344355"></a>

## FCollisionStructure::~FCollisionStructure

Source/Runtime/Engine/Private/PhysicsEngine/CollisionStructure.h, строка 22 · function

```
FCollisionStructure::~FCollisionStructure()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1344356"></a>

## FCollisionStructure::CreateCollisionEntry

Source/Runtime/Engine/Private/PhysicsEngine/CollisionStructure.h, строка 25 · prototype

```
int32 FCollisionStructure::CreateCollisionEntry(const FKAggregateGeom & InGeom,const FTransform & InTransform,const FCollisionFilterData & InQueryFilter,const FCollisionFilterData & InSimFilter)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344348)

<a id="sym-1344357"></a>

## FCollisionStructure::DestroyCollisionEntry

Source/Runtime/Engine/Private/PhysicsEngine/CollisionStructure.h, строка 27 · prototype

```
void FCollisionStructure::DestroyCollisionEntry(int32 EntryIndex)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344349)

<a id="sym-1344358"></a>

## FCollisionStructure::SetEntryTransform

Source/Runtime/Engine/Private/PhysicsEngine/CollisionStructure.h, строка 29 · prototype

```
void FCollisionStructure::SetEntryTransform(int32 EntryIndex,const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344350)

<a id="sym-1344359"></a>

## FCollisionStructure::RaycastSingle

Source/Runtime/Engine/Private/PhysicsEngine/CollisionStructure.h, строка 31 · prototype

```
bool FCollisionStructure::RaycastSingle(const FVector & Start,const FVector & End,FHitResult & OutHit,const FCollisionFilterData & QueryFilter)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344352)

<a id="sym-1344360"></a>

## FCollisionStructure::EntryIsValid

Source/Runtime/Engine/Private/PhysicsEngine/CollisionStructure.h, строка 33 · prototype

```
bool FCollisionStructure::EntryIsValid(int32 EntryIndex)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344353)

<a id="sym-1344361"></a>

## FCollisionStructure::UpdateBounds

Source/Runtime/Engine/Private/PhysicsEngine/CollisionStructure.h, строка 37 · prototype

```
void FCollisionStructure::UpdateBounds(int32 EntryIndex)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344351)

<a id="sym-1344362"></a>

## FConstraintDrive::FConstraintDrive

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintDrives.cpp, строка 9 · function

```
FConstraintDrive::FConstraintDrive()
```

AST · строки 9–16

```
10 Инициализирует — : Stiffness(50.f) , Damping(1.f) , MaxForce(0.f) , bEnablePositionDrive(false) , bEnableVelocityDrive(false)
15 Пустое тело функции.
```

<a id="sym-1344363"></a>

## FLinearDriveConstraint::FLinearDriveConstraint

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintDrives.cpp, строка 18 · function

```
FLinearDriveConstraint::FLinearDriveConstraint()
```

AST · строки 18–22

```
19 Инициализирует — : PositionTarget(ForceInit) , VelocityTarget(ForceInit)
21 Пустое тело функции.
```

<a id="sym-1344364"></a>

## FAngularDriveConstraint::FAngularDriveConstraint

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintDrives.cpp, строка 24 · function

```
FAngularDriveConstraint::FAngularDriveConstraint()
```

AST · строки 24–29

```
25 Инициализирует — : OrientationTarget(ForceInit) , AngularVelocityTarget(ForceInit) , AngularDriveMode(EAngularDriveMode::SLERP)
28 Пустое тело функции.
```

<a id="sym-1344365"></a>

## FLinearDriveConstraint::SetLinearPositionDrive

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintDrives.cpp, строка 31 · function

```
void FLinearDriveConstraint::SetLinearPositionDrive(bool bEnableXDrive,bool bEnableYDrive,bool bEnableZDrive)
```

AST · строки 31–36

```
33 Записывает в XDrive.bEnablePositionDrive значение bEnableXDrive
34 Записывает в YDrive.bEnablePositionDrive значение bEnableYDrive
35 Записывает в ZDrive.bEnablePositionDrive значение bEnableZDrive
```

<a id="sym-1344366"></a>

## FLinearDriveConstraint::SetLinearVelocityDrive

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintDrives.cpp, строка 38 · function

```
void FLinearDriveConstraint::SetLinearVelocityDrive(bool bEnableXDrive,bool bEnableYDrive,bool bEnableZDrive)
```

AST · строки 38–43

```
40 Записывает в XDrive.bEnableVelocityDrive значение bEnableXDrive
41 Записывает в YDrive.bEnableVelocityDrive значение bEnableYDrive
42 Записывает в ZDrive.bEnableVelocityDrive значение bEnableZDrive
```

<a id="sym-1344367"></a>

## FAngularDriveConstraint::SetOrientationDriveTwistAndSwing

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintDrives.cpp, строка 45 · function

```
void FAngularDriveConstraint::SetOrientationDriveTwistAndSwing(bool InEnableTwistDrive,bool InEnableSwingDrive)
```

AST · строки 45–49

```
47 Записывает в SwingDrive.bEnablePositionDrive значение InEnableSwingDrive
48 Записывает в TwistDrive.bEnablePositionDrive значение InEnableTwistDrive
```

<a id="sym-1344368"></a>

## FAngularDriveConstraint::SetOrientationDriveSLERP

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintDrives.cpp, строка 51 · function

```
void FAngularDriveConstraint::SetOrientationDriveSLERP(bool InEnableSLERP)
```

Выполняет присваивание SlerpDrive.bEnablePositionDrive из InEnableSLERP. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–54

```
53 Записывает в SlerpDrive.bEnablePositionDrive значение InEnableSLERP
```

<a id="sym-1344369"></a>

## FAngularDriveConstraint::SetAngularVelocityDriveTwistAndSwing

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintDrives.cpp, строка 56 · function

```
void FAngularDriveConstraint::SetAngularVelocityDriveTwistAndSwing(bool InEnableTwistDrive,bool InEnableSwingDrive)
```

AST · строки 56–60

```
58 Записывает в SwingDrive.bEnableVelocityDrive значение InEnableSwingDrive
59 Записывает в TwistDrive.bEnableVelocityDrive значение InEnableTwistDrive
```

<a id="sym-1344370"></a>

## FAngularDriveConstraint::SetAngularVelocityDriveSLERP

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintDrives.cpp, строка 62 · function

```
void FAngularDriveConstraint::SetAngularVelocityDriveSLERP(bool InEnableSLERP)
```

Выполняет присваивание SlerpDrive.bEnableVelocityDrive из InEnableSLERP. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–65

```
64 Записывает в SlerpDrive.bEnableVelocityDrive значение InEnableSLERP
```

<a id="sym-1344371"></a>

## FConstraintDrive::SetDriveParams

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintDrives.cpp, строка 67 · function

```
void FConstraintDrive::SetDriveParams(float InStiffness,float InDamping,float InForceLimit)
```

AST · строки 67–72

```
69 Записывает в Stiffness значение InStiffness
70 Записывает в Damping значение InDamping
71 Записывает в MaxForce значение InForceLimit
```

<a id="sym-1344372"></a>

## FLinearDriveConstraint::SetDriveParams

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintDrives.cpp, строка 74 · function

```
void FLinearDriveConstraint::SetDriveParams(float InStiffness,float InDamping,float InForceLimit)
```

AST · строки 74–79

```
76 Вызывает XDrive.SetDriveParams(InStiffness, InDamping, InForceLimit)
77 Вызывает YDrive.SetDriveParams(InStiffness, InDamping, InForceLimit)
78 Вызывает ZDrive.SetDriveParams(InStiffness, InDamping, InForceLimit)
```

<a id="sym-1344373"></a>

## FLinearDriveConstraint::SetDriveParams

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintDrives.cpp, строка 81 · function

```
void FLinearDriveConstraint::SetDriveParams(const FVector & InStiffness,const FVector & InDamping,const FVector & InForceLimit)
```

AST · строки 81–86

```
83 Вызывает XDrive.SetDriveParams(InStiffness.X, InDamping.X, InForceLimit.X)
84 Вызывает YDrive.SetDriveParams(InStiffness.Y, InDamping.Y, InForceLimit.Y)
85 Вызывает ZDrive.SetDriveParams(InStiffness.Z, InDamping.Z, InForceLimit.Z)
```

<a id="sym-1344374"></a>

## FLinearDriveConstraint::GetDriveParams

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintDrives.cpp, строка 88 · function

```
void FLinearDriveConstraint::GetDriveParams(float & OutStiffness,float & OutDamping,float & OutForceLimit) const
```

AST · строки 88–94

```
91 Записывает в OutStiffness значение XDrive.Stiffness
92 Записывает в OutDamping значение XDrive.Damping
93 Записывает в OutForceLimit значение XDrive.MaxForce
```

<a id="sym-1344375"></a>

## FLinearDriveConstraint::GetDriveParams

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintDrives.cpp, строка 96 · function

```
void FLinearDriveConstraint::GetDriveParams(FVector & OutStiffness,FVector & OutDamping,FVector & OutForceLimit) const
```

AST · строки 96–101

```
98 Вызывает OutStiffness.Set(XDrive.Stiffness, YDrive.Stiffness, ZDrive.Stiffness)
99 Вызывает OutDamping.Set(XDrive.Damping, YDrive.Damping, ZDrive.Damping)
100 Вызывает OutForceLimit.Set(XDrive.MaxForce, YDrive.MaxForce, ZDrive.MaxForce)
```

<a id="sym-1344376"></a>

## FLinearDriveConstraint::SetAccelerationMode

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintDrives.cpp, строка 103 · function

```
void FLinearDriveConstraint::SetAccelerationMode(const bool bInAccelerationMode)
```

Выполняет присваивание bAccelerationMode из bInAccelerationMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 103–106

```
105 Записывает в bAccelerationMode значение bInAccelerationMode
```

<a id="sym-1344377"></a>

## FLinearDriveConstraint::GetAccelerationMode

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintDrives.cpp, строка 108 · function

```
bool FLinearDriveConstraint::GetAccelerationMode() const
```

AST · строки 108–111

```
110 Возвращает bAccelerationMode
```

<a id="sym-1344378"></a>

## FAngularDriveConstraint::SetAngularDriveMode

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintDrives.cpp, строка 113 · function

```
void FAngularDriveConstraint::SetAngularDriveMode(EAngularDriveMode::Type DriveMode)
```

Выполняет присваивание AngularDriveMode из DriveMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 113–116

```
115 Записывает в AngularDriveMode значение DriveMode
```

<a id="sym-1344379"></a>

## FAngularDriveConstraint::SetDriveParams

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintDrives.cpp, строка 118 · function

```
void FAngularDriveConstraint::SetDriveParams(float InStiffness,float InDamping,float InForceLimit)
```

AST · строки 118–123

```
120 Вызывает SwingDrive.SetDriveParams(InStiffness, InDamping, InForceLimit)
121 Вызывает TwistDrive.SetDriveParams(InStiffness, InDamping, InForceLimit)
122 Вызывает SlerpDrive.SetDriveParams(InStiffness, InDamping, InForceLimit)
```

<a id="sym-1344380"></a>

## FAngularDriveConstraint::SetDriveParams

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintDrives.cpp, строка 125 · function

```
void FAngularDriveConstraint::SetDriveParams(const FVector & InStiffness,const FVector & InDamping,const FVector & InForceLimit)
```

AST · строки 125–130

```
127 Вызывает SwingDrive.SetDriveParams(InStiffness.X, InDamping.X, InForceLimit.X)
128 Вызывает TwistDrive.SetDriveParams(InStiffness.Y, InDamping.Y, InForceLimit.Y)
129 Вызывает SlerpDrive.SetDriveParams(InStiffness.Z, InDamping.Z, InForceLimit.Z)
```

<a id="sym-1344381"></a>

## FAngularDriveConstraint::GetDriveParams

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintDrives.cpp, строка 132 · function

```
void FAngularDriveConstraint::GetDriveParams(float & OutStiffness,float & OutDamping,float & OutForceLimit) const
```

AST · строки 132–138

```
135 Записывает в OutStiffness значение SwingDrive.Stiffness
136 Записывает в OutDamping значение SwingDrive.Damping
137 Записывает в OutForceLimit значение SwingDrive.MaxForce
```

<a id="sym-1344382"></a>

## FAngularDriveConstraint::GetDriveParams

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintDrives.cpp, строка 140 · function

```
void FAngularDriveConstraint::GetDriveParams(FVector & OutStiffness,FVector & OutDamping,FVector & OutForceLimit) const
```

AST · строки 140–146

```
142 Вызывает OutStiffness.Set(SwingDrive.Stiffness, TwistDrive.Stiffness, TwistDrive.MaxForce)
143 Вызывает OutDamping.Set(SwingDrive.Damping, TwistDrive.Damping, TwistDrive.MaxForce)
144 Вызывает OutForceLimit.Set(SwingDrive.MaxForce, TwistDrive.Damping, TwistDrive.MaxForce)
```

<a id="sym-1344383"></a>

## FAngularDriveConstraint::SetAccelerationMode

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintDrives.cpp, строка 148 · function

```
void FAngularDriveConstraint::SetAccelerationMode(const bool bInAccelerationMode)
```

Выполняет присваивание bAccelerationMode из bInAccelerationMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 148–151

```
150 Записывает в bAccelerationMode значение bInAccelerationMode
```

<a id="sym-1344384"></a>

## FAngularDriveConstraint::GetAccelerationMode

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintDrives.cpp, строка 153 · function

```
bool FAngularDriveConstraint::GetAccelerationMode() const
```

AST · строки 153–156

```
155 Возвращает bAccelerationMode
```

<a id="sym-1344385"></a>

## RevolutionsToRads

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 62 · function

```
float RevolutionsToRads(const float Revolutions)
```

AST · строки 62–65

```
64 Возвращает Revolutions * 2.f * UE_PI
```

<a id="sym-1344386"></a>

## RevolutionsToRads

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 67 · function

```
FVector RevolutionsToRads(const FVector Revolutions)
```

AST · строки 67–70

```
69 Возвращает Revolutions * 2.f * UE_PI
```

<a id="sym-1344387"></a>

## CalculateRelativeBoneTransform

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 73 · function

```
FTransform CalculateRelativeBoneTransform(const FName ToBoneName,const FName FromBoneName,const FReferenceSkeleton & ReferenceSkeleton)
```

AST · строки 73–116

```
75 Объявляет — FTransform RelativeBoneTransform = FTransform::Identity;
77 Объявляет — const TArray<FTransform>& LocalPose = ReferenceSkeleton.GetRefBonePose();
78 Объявляет — int32 ToBoneAncestorIndex = ReferenceSkeleton.FindBoneIndex(ToBoneName);
79 Объявляет — int32 FromBoneAncestorIndex = ReferenceSkeleton.FindBoneIndex(FromBoneName);
81 Вызывает check(LocalPose.IsValidIndex(ToBoneAncestorIndex))
82 Вызывает check(LocalPose.IsValidIndex(FromBoneAncestorIndex))
84 Объявляет — FTransform ToCommonBasisTransform = FTransform::Identity;
85 Объявляет — FTransform FromCommonBasisTransform = FTransform::Identity;
88 Цикл с условием — while (LocalPose.IsValidIndex(ToBoneAncestorIndex) && LocalPose.IsValidIndex(FromBoneAncestorIndex))
90   Если (ToBoneAncestorIndex > FromBoneAncestorIndex)
92     Записывает в ToCommonBasisTransform значение ToCommonBasisTransform * LocalPose[ToBoneAncestorIndex]
93     Записывает в ToBoneAncestorIndex значение ReferenceSkeleton.GetParentIndex(ToBoneAncestorIndex)
95   Иначе
95     Если (FromBoneAncestorIndex > ToBoneAncestorIndex)
97       Записывает в FromCommonBasisTransform значение FromCommonBasisTransform * LocalPose[FromBoneAncestorIndex]
98       Записывает в FromBoneAncestorIndex значение ReferenceSkeleton.GetParentIndex(FromBoneAncestorIndex)
100     Иначе
103       Выходит из ближайшего цикла или switch — break;
107 Вызывает check(ToBoneAncestorIndex == FromBoneAncestorIndex)
110 Если (ToBoneAncestorIndex == FromBoneAncestorIndex)
112   Записывает в RelativeBoneTransform значение ToCommonBasisTransform.GetRelativeTransform(FromCommonBasisTransform)
115 Возвращает RelativeBoneTransform
```

<a id="sym-1344388"></a>

## FConstraintProfileProperties::SyncChangedConstraintProperties

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 119 · function

```
void FConstraintProfileProperties::SyncChangedConstraintProperties(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 119–176

```
121 Объявляет — static const FName StiffnessProperty = GET_MEMBER_NAME_CHECKED(FConstraintDrive, Stiffness);
122 Объявляет — static const FName MaxForceName = GET_MEMBER_NAME_CHECKED(FConstraintDrive, MaxForce);
123 Объявляет — static const FName DampingName = GET_MEMBER_NAME_CHECKED(FConstraintDrive, Damping);
125 Если (TDoubleLinkedList<FProperty*>::TDoubleLinkedListNode* PropertyNode = PropertyChangedEvent.PropertyChain.GetTail())
127   Если (TDoubleLinkedList<FProperty*>::TDoubleLinkedListNode* ParentProeprtyNode = PropertyNode->GetPrevNode())
129     Если (FProperty* Property = PropertyNode->GetValue())
131       Если (FProperty* ParentProperty = ParentProeprtyNode->GetValue())
133         Объявляет — const FName PropertyName = Property->GetFName();
134         Объявляет — const FName ParentPropertyName = ParentProperty->GetFName();
136         Если (ParentPropertyName == GET_MEMBER_NAME_CHECKED(FLinearDriveConstraint, XDrive))
138           Если (StiffnessProperty == PropertyName)
140             Записывает в LinearDrive.YDrive.Stiffness значение LinearDrive.XDrive.Stiffness
141             Записывает в LinearDrive.ZDrive.Stiffness значение LinearDrive.XDrive.Stiffness
143           Иначе
143             Если (MaxForceName == PropertyName)
145               Записывает в LinearDrive.YDrive.MaxForce значение LinearDrive.XDrive.MaxForce
146               Записывает в LinearDrive.ZDrive.MaxForce значение LinearDrive.XDrive.MaxForce
148             Иначе
148               Если (DampingName == PropertyName)
150                 Записывает в LinearDrive.YDrive.Damping значение LinearDrive.XDrive.Damping
151                 Записывает в LinearDrive.ZDrive.Damping значение LinearDrive.XDrive.Damping
154         Иначе
154           Если (ParentPropertyName == GET_MEMBER_NAME_CHECKED(FAngularDriveConstraint, SlerpDrive))
156             Если (StiffnessProperty == PropertyName)
158               Записывает в AngularDrive.SwingDrive.Stiffness значение AngularDrive.SlerpDrive.Stiffness
159               Записывает в AngularDrive.TwistDrive.Stiffness значение AngularDrive.SlerpDrive.Stiffness
161             Иначе
161               Если (MaxForceName == PropertyName)
163                 Записывает в AngularDrive.SwingDrive.MaxForce значение AngularDrive.SlerpDrive.MaxForce
164                 Записывает в AngularDrive.TwistDrive.MaxForce значение AngularDrive.SlerpDrive.MaxForce
166               Иначе
166                 Если (DampingName == PropertyName)
168                   Записывает в AngularDrive.SwingDrive.Damping значение AngularDrive.SlerpDrive.Damping
169                   Записывает в AngularDrive.TwistDrive.Damping значение AngularDrive.SlerpDrive.Damping
```

<a id="sym-1344389"></a>

## FConstraintProfileProperties::FConstraintProfileProperties

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 179 · function

```
FConstraintProfileProperties::FConstraintProfileProperties()
```

AST · строки 179–202

```
180 Инициализирует — : ProjectionLinearTolerance(5.f) , ProjectionAngularTolerance(180.f) , ProjectionLinearAlpha(1.0f) , ProjectionAngularAlpha(0.0f) , ShockPropagationAlpha(0.3f) , LinearBreakThreshold(300.f) , LinearPlasticityThreshold(0.1f) , AngularBreakThreshold(500.f) , AngularPlasticityThreshold(10.f) , ContactTransferScale(0.f) , bDisableCollision(false) , bParentDominates(false) , bEnableShockPropagation(false) , bEnableProjection(true) , bEnableMassConditioning(true) , bUseLinearJointSolver(true) , bAngularBreakable(false) , bAngularPlasticity(false) , bLinearBreakable(false) , bLinearPlasticity(false) , LinearPlasticityType(EConstraintPlasticityType::CCPT_Free)
201 Пустое тело функции.
```

<a id="sym-1344390"></a>

## FConstraintInstance::UpdateLinearLimit

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 204 · function

```
void FConstraintInstance::UpdateLinearLimit()
```

AST · строки 204–210

```
206 Вызывает FPhysicsInterface::ExecuteOnUnbrokenConstraintReadWrite(ConstraintHandle, [&](const FPhysicsConstraintHandle& InUnbrokenConstraint) { ProfileInstance.LinearLimit.UpdateLinearLimit_AssumesLocked(InUnbrokenConstraint, AverageMass, bScaleLinearLimits ? LastKnownScale : 1.0f); })
```

<a id="sym-1344391"></a>

## FConstraintInstance::UpdateLinearLimit::__anon0035eb5a0102

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 207 · function

```
FConstraintInstance::UpdateLinearLimit::__anon0035eb5a0102(const FPhysicsConstraintHandle& InUnbrokenConstraint)
```

Лямбда AST · строки 207–209

```
206 Захват лямбды — [&]
208 Вызывает ProfileInstance.LinearLimit.UpdateLinearLimit_AssumesLocked(InUnbrokenConstraint, AverageMass, bScaleLinearLimits ? LastKnownScale : 1.0f)
```

<a id="sym-1344392"></a>

## FConstraintInstance::UpdateAngularLimit

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 212 · function

```
void FConstraintInstance::UpdateAngularLimit()
```

AST · строки 212–219

```
214 Вызывает FPhysicsInterface::ExecuteOnUnbrokenConstraintReadWrite(ConstraintHandle, [&](const FPhysicsConstraintHandle& InUnbrokenConstraint) { ProfileInstance.ConeLimit.UpdateConeLimit_AssumesLocked(InUnbrokenConstraint, AverageMass); ProfileInstance.TwistLimit.UpdateTwistLimit_AssumesLocked(InUnbrokenConstraint, AverageMass); })
```

<a id="sym-1344393"></a>

## FConstraintInstance::UpdateAngularLimit::__anon0035eb5a0202

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 215 · function

```
FConstraintInstance::UpdateAngularLimit::__anon0035eb5a0202(const FPhysicsConstraintHandle& InUnbrokenConstraint)
```

Лямбда AST · строки 215–218

```
214 Захват лямбды — [&]
216 Вызывает ProfileInstance.ConeLimit.UpdateConeLimit_AssumesLocked(InUnbrokenConstraint, AverageMass)
217 Вызывает ProfileInstance.TwistLimit.UpdateTwistLimit_AssumesLocked(InUnbrokenConstraint, AverageMass)
```

<a id="sym-1344394"></a>

## FConstraintInstance::UpdateBreakable

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 221 · function

```
void FConstraintInstance::UpdateBreakable()
```

AST · строки 221–227

```
223 Вызывает FPhysicsInterface::ExecuteOnUnbrokenConstraintReadWrite(ConstraintHandle, [&](const FPhysicsConstraintHandle& InUnbrokenConstraint) { ProfileInstance.UpdateBreakable_AssumesLocked(InUnbrokenConstraint); })
```

<a id="sym-1344395"></a>

## FConstraintInstance::UpdateBreakable::__anon0035eb5a0302

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 224 · function

```
FConstraintInstance::UpdateBreakable::__anon0035eb5a0302(const FPhysicsConstraintHandle& InUnbrokenConstraint)
```

Лямбда AST · строки 224–226

```
223 Захват лямбды — [&]
225 Вызывает ProfileInstance.UpdateBreakable_AssumesLocked(InUnbrokenConstraint)
```

<a id="sym-1344396"></a>

## FConstraintProfileProperties::UpdateBreakable_AssumesLocked

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 229 · function

```
void FConstraintProfileProperties::UpdateBreakable_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef) const
```

AST · строки 229–235

```
231 Объявляет — const float LinearBreakForce = bLinearBreakable ? LinearBreakThreshold : UE_MAX_FLT;
232 Объявляет — const float AngularBreakForce = bAngularBreakable ? AngularBreakThreshold : UE_MAX_FLT;
234 Вызывает FPhysicsInterface::SetBreakForces_AssumesLocked(InConstraintRef, LinearBreakForce, AngularBreakForce)
```

<a id="sym-1344397"></a>

## FConstraintInstance::UpdatePlasticity

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 237 · function

```
void FConstraintInstance::UpdatePlasticity()
```

AST · строки 237–243

```
239 Вызывает FPhysicsInterface::ExecuteOnUnbrokenConstraintReadWrite(ConstraintHandle, [&](const FPhysicsConstraintHandle& InUnbrokenConstraint) { ProfileInstance.UpdatePlasticity_AssumesLocked(InUnbrokenConstraint); })
```

<a id="sym-1344398"></a>

## FConstraintInstance::UpdatePlasticity::__anon0035eb5a0402

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 240 · function

```
FConstraintInstance::UpdatePlasticity::__anon0035eb5a0402(const FPhysicsConstraintHandle& InUnbrokenConstraint)
```

Лямбда AST · строки 240–242

```
239 Захват лямбды — [&]
241 Вызывает ProfileInstance.UpdatePlasticity_AssumesLocked(InUnbrokenConstraint)
```

<a id="sym-1344399"></a>

## FConstraintInstance::UpdateContactTransferScale

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 245 · function

```
void FConstraintInstance::UpdateContactTransferScale()
```

AST · строки 245–251

```
247 Вызывает FPhysicsInterface::ExecuteOnUnbrokenConstraintReadWrite(ConstraintHandle, [&](const FPhysicsConstraintHandle& InConstraint) { ProfileInstance.UpdateContactTransferScale_AssumesLocked(InConstraint); })
```

<a id="sym-1344400"></a>

## FConstraintInstance::UpdateContactTransferScale::__anon0035eb5a0502

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 248 · function

```
FConstraintInstance::UpdateContactTransferScale::__anon0035eb5a0502(const FPhysicsConstraintHandle& InConstraint)
```

Лямбда AST · строки 248–250

```
247 Захват лямбды — [&]
249 Вызывает ProfileInstance.UpdateContactTransferScale_AssumesLocked(InConstraint)
```

<a id="sym-1344401"></a>

## FConstraintProfileProperties::UpdatePlasticity_AssumesLocked

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 253 · function

```
void FConstraintProfileProperties::UpdatePlasticity_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef) const
```

AST · строки 253–259

```
255 Объявляет — const float LinearPlasticityLimit = bLinearPlasticity ? LinearPlasticityThreshold : FLT_MAX;
256 Объявляет — const float AngularPlasticityLimit = bAngularPlasticity ? FMath::DegreesToRadians(AngularPlasticityThreshold) : UE_MAX_FLT;
258 Вызывает FPhysicsInterface::SetPlasticityLimits_AssumesLocked(InConstraintRef, LinearPlasticityLimit, AngularPlasticityLimit, LinearPlasticityType)
```

<a id="sym-1344402"></a>

## FConstraintProfileProperties::UpdateContactTransferScale_AssumesLocked

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 261 · function

```
void FConstraintProfileProperties::UpdateContactTransferScale_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef) const
```

Передаёт управление FPhysicsInterface::SetContactTransferScale_AssumesLocked с аргументами InConstraintRef, ContactTransferScale. Сам вызов записан как отдельная инструкция.

AST · строки 261–264

```
263 Вызывает FPhysicsInterface::SetContactTransferScale_AssumesLocked(InConstraintRef, ContactTransferScale)
```

<a id="sym-1344403"></a>

## FConstraintInstance::UpdateDriveTarget

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 266 · function

```
void FConstraintInstance::UpdateDriveTarget()
```

AST · строки 266–272

```
268 Вызывает FPhysicsInterface::ExecuteOnUnbrokenConstraintReadWrite(ConstraintHandle, [&](const FPhysicsConstraintHandle& InUnbrokenConstraint) { FPhysicsInterface::UpdateDriveTarget_AssumesLocked(InUnbrokenConstraint, ProfileInstance.LinearDrive, ProfileInstance.AngularDrive); })
```

<a id="sym-1344404"></a>

## FConstraintInstance::UpdateDriveTarget::__anon0035eb5a0602

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 269 · function

```
FConstraintInstance::UpdateDriveTarget::__anon0035eb5a0602(const FPhysicsConstraintHandle& InUnbrokenConstraint)
```

Лямбда AST · строки 269–271

```
268 Захват лямбды — [&]
270 Вызывает FPhysicsInterface::UpdateDriveTarget_AssumesLocked(InUnbrokenConstraint, ProfileInstance.LinearDrive, ProfileInstance.AngularDrive)
```

<a id="sym-1344405"></a>

## FConstraintInstance::CalculateDefaultParentTransform

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 276 · function

```
FTransform FConstraintInstance::CalculateDefaultParentTransform(const UPhysicsAsset * const PhysicsAsset) const
```

AST · строки 276–287

```
278 Если (PhysicsAsset)
280   Если (USkeletalMesh* const PreviewSkelMesh = PhysicsAsset->GetPreviewMesh())
282     Возвращает CalculateRelativeBoneTransform(ConstraintBone1, ConstraintBone2, PreviewSkelMesh->GetRefSkeleton())
286 Возвращает FTransform::Identity
```

<a id="sym-1344406"></a>

## FConstraintInstance::CalculateDefaultChildTransform

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 289 · function

```
FTransform FConstraintInstance::CalculateDefaultChildTransform() const
```

AST · строки 289–292

```
291 Возвращает FTransform::Identity
```

<a id="sym-1344407"></a>

## FConstraintInstance::SnapTransformsToDefault

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 294 · function

```
void FConstraintInstance::SnapTransformsToDefault(const EConstraintTransformComponentFlags SnapFlags,const UPhysicsAsset * const PhysicsAsset)
```

AST · строки 294–318

```
296 Объявляет — const FTransform ParentTransform = CalculateDefaultParentTransform(PhysicsAsset);
297 Объявляет — const FTransform ChildTransform = CalculateDefaultChildTransform();
299 Если (EnumHasAnyFlags(SnapFlags, EConstraintTransformComponentFlags::ChildPosition))
301   Вызывает SetRefPosition(EConstraintFrame::Frame1, ChildTransform.GetLocation())
304 Если (EnumHasAnyFlags(SnapFlags, EConstraintTransformComponentFlags::ChildRotation))
306   Вызывает SetRefOrientation(EConstraintFrame::Frame1, ChildTransform.GetUnitAxis(EAxis::X), ChildTransform.GetUnitAxis(EAxis::Y))
309 Если (EnumHasAnyFlags(SnapFlags, EConstraintTransformComponentFlags::ParentPosition))
311   Вызывает SetRefPosition(EConstraintFrame::Frame2, ParentTransform.GetLocation())
314 Если (EnumHasAnyFlags(SnapFlags, EConstraintTransformComponentFlags::ParentRotation))
316   Вызывает SetRefOrientation(EConstraintFrame::Frame2, ParentTransform.GetUnitAxis(EAxis::X), ParentTransform.GetUnitAxis(EAxis::Y))
```

<a id="sym-1344408"></a>

## FConstraintInstanceBase::FConstraintInstanceBase

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 323 · function

```
FConstraintInstanceBase::FConstraintInstanceBase()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 323–326

```
325 Вызывает Reset()
```

<a id="sym-1344409"></a>

## FConstraintInstanceBase::Reset

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 328 · function

```
void FConstraintInstanceBase::Reset()
```

AST · строки 328–333

```
330 Записывает в ConstraintIndex значение 0
331 Вызывает ConstraintHandle.Reset()
332 Записывает в PhysScene значение nullptr
```

<a id="sym-1344410"></a>

## FConstraintInstanceBase::SetConstraintBrokenDelegate

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 335 · function

```
void FConstraintInstanceBase::SetConstraintBrokenDelegate(FOnConstraintBroken InConstraintBrokenDelegate)
```

Выполняет присваивание OnConstraintBrokenDelegate из InConstraintBrokenDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 335–338

```
337 Записывает в OnConstraintBrokenDelegate значение InConstraintBrokenDelegate
```

<a id="sym-1344411"></a>

## FConstraintInstanceBase::SetConstraintViolatedDelegate

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 340 · function

```
void FConstraintInstanceBase::SetConstraintViolatedDelegate(FOnConstraintViolated InConstraintViolatedDelegate)
```

Выполняет присваивание OnConstraintViolatedDelegate из InConstraintViolatedDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 340–343

```
342 Записывает в OnConstraintViolatedDelegate значение InConstraintViolatedDelegate
```

<a id="sym-1344412"></a>

## FConstraintInstance::FConstraintInstance

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 347 · function

```
FConstraintInstance::FConstraintInstance()
```

AST · строки 347–420

```
348 Инициализирует — : FConstraintInstanceBase() , LastKnownScale(1.f) , AngularRotationOffset(ForceInitToZero) , bScaleLinearLimits(true) , AverageMass(0.f) , UserData(this) #if WITH_EDITORONLY_DATA , bDisableCollision_DEPRECATED(false) , bEnableProjection_DEPRECATED(true) , ProjectionLinearTolerance_DEPRECATED(5.f) , ProjectionAngularTolerance_DEPRECATED(180.f) , LinearXMotion_DEPRECATED(ACM_Locked) , LinearYMotion_DEPRECATED(ACM_Locked) , LinearZMotion_DEPRECATED(ACM_Locked) , LinearLimitSize_DEPRECATED(0.f) , bLinearLimitSoft_DEPRECATED(false) , LinearLimitStiffness_DEPRECATED(0.f) , LinearLimitDamping_DEPRECATED(0.f) , bLinearBreakable_DEPRECATED(false) , LinearBreakThreshold_DEPRECATED(300.f) , AngularSwing1Motion_DEPRECATED(ACM_Free) , AngularTwistMotion_DEPRECATED(ACM_Free) , AngularSwing2Motion_DEPRECATED(ACM_Free) , bSwingLimitSoft_DEPRECATED(true) , bTwistLimitSoft_DEPRECATED(true) , Swing1LimitAngle_DEPRECATED(45) , TwistLimitAngle_DEPRECATED(45) , Swing2LimitAngle_DEPRECATED(45) , SwingLimitStiffness_DEPRECATED(50) , SwingLimitDamping_DEPRECATED(5) , TwistLimitStiffness_DEPRECATED(50) , TwistLimitDamping_DEPRECATED(5) , bAngularBreakable_DEPRECATED(false) , AngularBreakThreshold_DEPRECATED(500.f) , bLinearXPositionDrive_DEPRECATED(false) , bLinearXVelocityDrive_DEPRECATED(false) , bLinearYPositionDrive_DEPRECATED(false) , bLinearYVelocityDrive_DEPRECATED(false) , bLinearZPositionDrive_DEPRECATED(false) , bLinearZVelocityDrive_DEPRECATED(false) , bLinearPositionDrive_DEPRECATED(false) , bLinearVelocityDrive_DEPRECATED(false) , LinearPositionTarget_DEPRECATED(ForceInit) , LinearVelocityTarget_DEPRECATED(ForceInit) , LinearDriveSpring_DEPRECATED(50.0f) , LinearDriveDamping_DEPRECATED(1.0f) , LinearDriveForceLimit_DEPRECATED(0) , bSwingPositionDrive_DEPRECATED(false) , bSwingVelocityDrive_DEPRECATED(false) , bTwistPositionDrive_DEPRECATED(false) , bTwistVelocityDrive_DEPRECATED(false) , bAngularSlerpDrive_DEPRECATED(false) , bAngularOrientationDrive_DEPRECATED(false) , bEnableSwingDrive_DEPRECATED(true) , bEnableTwistDrive_DEPRECATED(true) , bAngularVelocityDrive_DEPRECATED(false) , AngularPositionTarget_DEPRECATED(ForceInit) , AngularDriveMode_DEPRECATED(EAngularDriveMode::SLERP) , AngularOrientationTarget_DEPRECATED(ForceInit) , AngularVelocityTarget_DEPRECATED(ForceInit) , AngularDriveSpring_DEPRECATED(50.0f) , AngularDriveDamping_DEPRECATED(1.0f) , AngularDriveForceLimit_DEPRECATED(0)
413 Записывает в Pos1 значение FVector(0.0f, 0.0f, 0.0f)
414 Записывает в PriAxis1 значение FVector(1.0f, 0.0f, 0.0f)
415 Записывает в SecAxis1 значение FVector(0.0f, 1.0f, 0.0f)
417 Записывает в Pos2 значение FVector(0.0f, 0.0f, 0.0f)
418 Записывает в PriAxis2 значение FVector(1.0f, 0.0f, 0.0f)
419 Записывает в SecAxis2 значение FVector(0.0f, 1.0f, 0.0f)
```

<a id="sym-1344413"></a>

## FConstraintInstance::SetDisableCollision

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 422 · function

```
void FConstraintInstance::SetDisableCollision(bool InDisableCollision)
```

AST · строки 422–430

```
424 Записывает в ProfileInstance.bDisableCollision значение InDisableCollision
426 Вызывает FPhysicsInterface::ExecuteOnUnbrokenConstraintReadWrite(ConstraintHandle, [&](const FPhysicsConstraintHandle& InUnbrokenConstraint) { FPhysicsInterface::SetCollisionEnabled(InUnbrokenConstraint, !InDisableCollision); })
```

<a id="sym-1344414"></a>

## FConstraintInstance::SetDisableCollision::__anon0035eb5a0702

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 427 · function

```
FConstraintInstance::SetDisableCollision::__anon0035eb5a0702(const FPhysicsConstraintHandle& InUnbrokenConstraint)
```

Лямбда AST · строки 427–429

```
426 Захват лямбды — [&]
428 Вызывает FPhysicsInterface::SetCollisionEnabled(InUnbrokenConstraint, !InDisableCollision)
```

<a id="sym-1344415"></a>

## ComputeAverageMass_AssumesLocked

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 432 · function

```
float ComputeAverageMass_AssumesLocked(Chaos::FPhysicsObject * Body1,Chaos::FPhysicsObject * Body2)
```

AST · строки 432–457

```
434 Объявляет — float AverageMass = 0;
435 Объявляет — int NumDynamic = 0;
437 Объявляет — Chaos::FReadPhysicsObjectInterface_External Interface = FPhysicsObjectExternalInterface::GetRead_AssumesLocked();
439 Если (Interface.AreAllRigidBody({ &Body1, 1 }))
441   Обновляет AverageMass операцией += с Interface.GetMass({ &Body1, 1 })
442   Операция — ++NumDynamic
445 Если (Interface.AreAllRigidBody({ &Body2, 1 }))
447   Обновляет AverageMass операцией += с Interface.GetMass({ &Body2, 1 })
448   Операция — ++NumDynamic
451 Если (NumDynamic > 1)
453   Записывает в AverageMass значение AverageMass / NumDynamic
456 Возвращает AverageMass
```

<a id="sym-1344416"></a>

## GetActorRefs

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 459 · function

```
bool GetActorRefs(FBodyInstance * Body1,FBodyInstance * Body2,FPhysicsActorHandle & OutActorRef1,FPhysicsActorHandle & OutActorRef2,UObject * DebugOwner)
```

AST · строки 459–518

```
461 Объявляет — FPhysicsActorHandle ActorRef1 = Body1 ? Body1->GetPhysicsActor() : FPhysicsActorHandle();
462 Объявляет — FPhysicsActorHandle ActorRef2 = Body2 ? Body2->GetPhysicsActor() : FPhysicsActorHandle();
466 Объявляет — bool bActor1InvalidRigidBody = false;
467 Объявляет — bool bActor2InvalidRigidBody = false;
468 Вызывает FPhysicsCommand::ExecuteRead(ActorRef1, ActorRef2, [&bActor1InvalidRigidBody, &bActor2InvalidRigidBody, ActorRef1, ActorRef2](const FPhysicsActorHandle& ActorA, const FPhysicsActorHandle& ActorB) { bActor1InvalidRigidBody = !FPhysicsInterface::IsValid(ActorRef1) || !FPhysicsInterface::IsRigidBody(ActorRef1); bActor2InvalidRigidBody = !FPhysicsInterface::IsValid(ActorRef2) || !FPhysicsInterface::IsRigidBody(ActorRef2); })
473 Если (bActor1InvalidRigidBody && bActor2InvalidRigidBody)
475   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
476     Вызывает FMessageLog("PIE").Warning() ->AddToken(FTextToken::Create(LOCTEXT("TwoStaticBodiesWarningStart", "Constraint in"))) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("TwoStaticBodiesWarningOwner", "'{0}'"), FText::FromString(GetPathNameSafe(DebugOwner))))) ->AddToken(FTextToken::Create(LOCTEXT("TwoStaticBodiesWarningEnd", "attempting to create a joint between objects that are both static.  No joint created.")))
481   Возвращает false
484 Если (FPhysicsInterface::IsValid(ActorRef1) && FPhysicsInterface::IsValid(ActorRef2) && ActorRef1 == ActorRef2)
486   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
487     Объявляет — const UPrimitiveComponent* PrimComp = Body1 ? Body1->OwnerComponent.Get() : nullptr;
488     Вызывает FMessageLog("PIE").Warning() ->AddToken(FTextToken::Create(LOCTEXT("SameBodyWarningStart", "Constraint in"))) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("SameBodyWarningOwner", "'{0}'"), FText::FromString(GetPathNameSafe(DebugOwner))))) ->AddToken(FTextToken::Create(LOCTEXT("SameBodyWarningMid", "attempting to create a joint to the same body"))) ->AddToken(FUObjectToken::Create(PrimComp))
494   Возвращает false
498 Объявляет — bool bActor1ValidToSim = false;
499 Объявляет — bool bActor2ValidToSim = false;
500 Вызывает FPhysicsCommand::ExecuteRead(ActorRef1, ActorRef2, [&](const FPhysicsActorHandle& ActorA, const FPhysicsActorHandle& ActorB) { bActor1ValidToSim = !FPhysicsInterface::IsValid(ActorRef1) || FPhysicsInterface::CanSimulate_AssumesLocked(ActorRef1); bActor2ValidToSim = !FPhysicsInterface::IsValid(ActorRef2) || FPhysicsInterface::CanSimulate_AssumesLocked(ActorRef2); })
506 Если (!bActor1ValidToSim || !bActor2ValidToSim)
508   Записывает в OutActorRef1 значение FPhysicsActorHandle()
509   Записывает в OutActorRef2 значение FPhysicsActorHandle()
511   Возвращает false
514 Записывает в OutActorRef1 значение ActorRef1
515 Записывает в OutActorRef2 значение ActorRef2
517 Возвращает true
```

<a id="sym-1344417"></a>

## GetActorRefs::__anon0035eb5a0802

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 469 · function

```
GetActorRefs::__anon0035eb5a0802(const FPhysicsActorHandle& ActorA, const FPhysicsActorHandle& ActorB)
```

Лямбда AST · строки 469–472

```
468 Захват лямбды — [&bActor1InvalidRigidBody, &bActor2InvalidRigidBody, ActorRef1, ActorRef2]
470 Записывает в bActor1InvalidRigidBody значение !FPhysicsInterface::IsValid(ActorRef1) || !FPhysicsInterface::IsRigidBody(ActorRef1)
471 Записывает в bActor2InvalidRigidBody значение !FPhysicsInterface::IsValid(ActorRef2) || !FPhysicsInterface::IsRigidBody(ActorRef2)
```

<a id="sym-1344418"></a>

## GetActorRefs::__anon0035eb5a0902

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 501 · function

```
GetActorRefs::__anon0035eb5a0902(const FPhysicsActorHandle& ActorA, const FPhysicsActorHandle& ActorB)
```

Лямбда AST · строки 501–504

```
500 Захват лямбды — [&]
502 Записывает в bActor1ValidToSim значение !FPhysicsInterface::IsValid(ActorRef1) || FPhysicsInterface::CanSimulate_AssumesLocked(ActorRef1)
503 Записывает в bActor2ValidToSim значение !FPhysicsInterface::IsValid(ActorRef2) || FPhysicsInterface::CanSimulate_AssumesLocked(ActorRef2)
```

<a id="sym-1344419"></a>

## FConstraintInstance::CreateJoint_AssumesLocked

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 520 · function

```
bool FConstraintInstance::CreateJoint_AssumesLocked(Chaos::FPhysicsObject * Body1,Chaos::FPhysicsObject * Body2)
```

AST · строки 520–555

```
522 Вызывает LLM_SCOPE(ELLMTag::ChaosConstraint)
524 Объявляет — Chaos::FReadPhysicsObjectInterface_External Interface = FPhysicsObjectExternalInterface::GetRead_AssumesLocked();
526 Объявляет — FTransform Local1 = GetRefFrame(EConstraintFrame::Frame1);
527 Если (Interface.AreAllValid({ &Body1, 1 }))
529   Вызывает Local1.ScaleTranslation(FVector(LastKnownScale))
532 Вызывает checkf(Local1.IsValid() && !Local1.ContainsNaN(), TEXT("%s"), *Local1.ToString())
534 Объявляет — FTransform Local2 = GetRefFrame(EConstraintFrame::Frame2);
535 Если (Interface.AreAllValid({ &Body2, 1 }))
537   Вызывает Local2.ScaleTranslation(FVector(LastKnownScale))
540 Вызывает checkf(Local2.IsValid() && !Local2.ContainsNaN(), TEXT("%s"), *Local2.ToString())
542 Если (bEnableSkeletalMeshConstraints)
544   Записывает в ConstraintHandle значение FPhysicsInterface::CreateConstraint(Body1, Body2, Local1, Local2)
546 Если (!ConstraintHandle.IsValid())
548   Вызывает UE_LOGF(LogPhysics, Log, "FConstraintInstance::CreatePxJoint_AssumesLocked - Invalid 6DOF joint (%ls)", *JointName.ToString())
549   Возвращает false
552 Вызывает FPhysicsInterface::SetConstraintUserData(ConstraintHandle, &UserData)
554 Возвращает true
```

<a id="sym-1344420"></a>

## FConstraintProfileProperties::UpdateConstraintFlags_AssumesLocked

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 557 · function

```
void FConstraintProfileProperties::UpdateConstraintFlags_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef) const
```

AST · строки 557–569

```
559 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
560   Вызывает FPhysicsInterface::SetCanVisualize(InConstraintRef, true)
563 Вызывает FPhysicsInterface::SetCollisionEnabled(InConstraintRef, !bDisableCollision)
564 Вызывает FPhysicsInterface::SetProjectionEnabled_AssumesLocked(InConstraintRef, bEnableProjection, ProjectionLinearAlpha, ProjectionAngularAlpha, ProjectionLinearTolerance, ProjectionAngularTolerance)
565 Вызывает FPhysicsInterface::SetShockPropagationEnabled_AssumesLocked(InConstraintRef, bEnableShockPropagation, ShockPropagationAlpha)
566 Вызывает FPhysicsInterface::SetParentDominates_AssumesLocked(InConstraintRef, bParentDominates)
567 Вызывает FPhysicsInterface::SetMassConditioningEnabled_AssumesLocked(InConstraintRef, bEnableMassConditioning)
568 Вызывает FPhysicsInterface::SetUseLinearJointSolver_AssumesLocked(InConstraintRef, bUseLinearJointSolver)
```

<a id="sym-1344421"></a>

## FConstraintInstance::UpdateAverageMass_AssumesLocked

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 572 · function

```
void FConstraintInstance::UpdateAverageMass_AssumesLocked(Chaos::FPhysicsObject * Body1,Chaos::FPhysicsObject * Body2)
```

AST · строки 572–576

```
575 Записывает в AverageMass значение ComputeAverageMass_AssumesLocked(Body1, Body2)
```

<a id="sym-1344422"></a>

## FConstraintInstance::InitConstraint

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 581 · function

```
void FConstraintInstance::InitConstraint(FBodyInstance * Body1,FBodyInstance * Body2,float InScale,UObject * DebugOwner,FOnConstraintBroken InConstraintBrokenDelegate,FOnPlasticDeformation InPlasticDeformationDelegate)
```

AST · строки 581–593

```
583 Объявляет — FPhysicsActorHandle Actor1;
584 Объявляет — FPhysicsActorHandle Actor2;
586 Объявляет — const bool bValidActors = GetActorRefs(Body1, Body2, Actor1, Actor2, DebugOwner);
587 Если (!bValidActors)
589   Завершает вызов без значения
592 Вызывает InitConstraint(Actor1 ? Actor1->GetPhysicsObject() : nullptr, Actor2 ? Actor2->GetPhysicsObject() : nullptr, InScale, DebugOwner, InConstraintBrokenDelegate, InPlasticDeformationDelegate)
```

<a id="sym-1344423"></a>

## FConstraintInstance::InitConstraint

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 595 · function

```
void FConstraintInstance::InitConstraint(Chaos::FPhysicsObject * Body1,Chaos::FPhysicsObject * Body2,float InScale,UObject * DebugOwner,FOnConstraintBroken InConstraintBrokenDelegate,FOnPlasticDeformation InPlasticDeformationDelegate)
```

AST · строки 595–613

```
598 Объявляет — Chaos::FPhysicsObject* Bodies[2] = { Body1, Body2 };
599 Объявляет — FLockedReadPhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockRead({ Bodies, 2 });
601 Объявляет — const bool bBody1Valid = Interface->AreAllValid({ &Body1, 1 });
602 Объявляет — const bool bBody2Valid = Interface->AreAllValid({ &Body2, 1 });
603 Если (!bAllowKinematicKinematicConstraints && (!bBody1Valid || Interface->AreAllKinematic({ &Body1, 1 })) && (!bBody2Valid || Interface->AreAllKinematic({ &Body2, 1 })))
605   Завершает вызов без значения
609 Вызывает FPhysicsCommand::ExecuteWrite(Body1, Body2, [&](Chaos::FPhysicsObject* ActorA, Chaos::FPhysicsObject* ActorB) { InitConstraint_AssumesLocked(ActorA, ActorB, InScale, InConstraintBrokenDelegate, InPlasticDeformationDelegate); })
```

<a id="sym-1344424"></a>

## FConstraintInstance::InitConstraint::__anon0035eb5a0a02

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 610 · function

```
FConstraintInstance::InitConstraint::__anon0035eb5a0a02(Chaos::FPhysicsObject* ActorA, Chaos::FPhysicsObject* ActorB)
```

Лямбда AST · строки 610–612

```
609 Захват лямбды — [&]
611 Вызывает InitConstraint_AssumesLocked(ActorA, ActorB, InScale, InConstraintBrokenDelegate, InPlasticDeformationDelegate)
```

<a id="sym-1344425"></a>

## FConstraintInstance::InitConstraint_AssumesLocked

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 615 · function

```
void FConstraintInstance::InitConstraint_AssumesLocked(const FPhysicsActorHandle & ActorRef1,const FPhysicsActorHandle & ActorRef2,float InScale,FOnConstraintBroken InConstraintBrokenDelegate,FOnPlasticDeformation InPlasticDeformationDelegate)
```

AST · строки 615–620

```
617 Объявляет — Chaos::FPhysicsObject* Body1 = ActorRef1 ? ActorRef1->GetPhysicsObject() : nullptr;
618 Объявляет — Chaos::FPhysicsObject* Body2 = ActorRef2 ? ActorRef2->GetPhysicsObject() : nullptr;
619 Вызывает InitConstraint_AssumesLocked(Body1, Body2, InScale, InConstraintBrokenDelegate, InPlasticDeformationDelegate)
```

<a id="sym-1344426"></a>

## FConstraintInstance::InitConstraint_AssumesLocked

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 622 · function

```
void FConstraintInstance::InitConstraint_AssumesLocked(Chaos::FPhysicsObject * Body1,Chaos::FPhysicsObject * Body2,float InScale,FOnConstraintBroken InConstraintBrokenDelegate,FOnPlasticDeformation InPlasticDeformationDelegate)
```

AST · строки 622–664

```
624 Записывает в OnConstraintBrokenDelegate значение InConstraintBrokenDelegate
625 Записывает в OnPlasticDeformationDelegate значение InPlasticDeformationDelegate
626 Записывает в LastKnownScale значение InScale
628 Записывает в UserData значение FChaosUserData(this)
630 Объявляет — Chaos::FWritePhysicsObjectInterface_External Interface = FPhysicsObjectExternalInterface::GetWrite_AssumesLocked();
632 Объявляет — const bool bActor1WasAsleep = Interface.AreAllValid({ &Body1, 1 }) && Interface.AreAllSleeping({ &Body1, 1 });
633 Объявляет — const bool bActor2WasAsleep = Interface.AreAllValid({ &Body2, 1 }) && Interface.AreAllSleeping({ &Body2, 1 });
636 Если (ConstraintHandle.IsValid())
638   Вызывает TermConstraint()
641 Если (!CreateJoint_AssumesLocked(Body1, Body2))
643   Завершает вызов без значения
647 Вызывает UpdateAverageMass_AssumesLocked(Body1, Body2)
649 Вызывает ProfileInstance.Update_AssumesLocked(ConstraintHandle, AverageMass, bScaleLinearLimits ? LastKnownScale : 1.f, true)
652 Если (bActor1WasAsleep && bActor2WasAsleep)
654   Если (!Interface.AreAllKinematic({ &Body1, 1 }))
656     Вызывает Interface.PutToSleep({ &Body1, 1 })
659   Если (!Interface.AreAllKinematic({ &Body2, 1 }))
661     Вызывает Interface.PutToSleep({ &Body2, 1 })
```

<a id="sym-1344427"></a>

## FConstraintProfileProperties::Update_AssumesLocked

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 666 · function

```
void FConstraintProfileProperties::Update_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef,float AverageMass,float UseScale,bool InInitialize) const
```

AST · строки 666–682

```
669 Вызывает UpdateConstraintFlags_AssumesLocked(InConstraintRef)
672 Вызывает LinearLimit.UpdateLinearLimit_AssumesLocked(InConstraintRef, AverageMass, UseScale)
673 Вызывает ConeLimit.UpdateConeLimit_AssumesLocked(InConstraintRef, AverageMass)
674 Вызывает TwistLimit.UpdateTwistLimit_AssumesLocked(InConstraintRef, AverageMass)
676 Вызывает UpdateBreakable_AssumesLocked(InConstraintRef)
677 Вызывает UpdatePlasticity_AssumesLocked(InConstraintRef)
678 Вызывает UpdateContactTransferScale_AssumesLocked(InConstraintRef)
681 Вызывает FPhysicsInterface::UpdateDriveTarget_AssumesLocked(InConstraintRef, LinearDrive, AngularDrive, InInitialize)
```

<a id="sym-1344428"></a>

## FConstraintInstance::TermConstraint

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 684 · function

```
void FConstraintInstance::TermConstraint()
```

AST · строки 684–697

```
686 Если (!ConstraintHandle.IsValid())
688   Завершает вызов без значения
691 Объявляет — FPhysicsConstraintHandle PhysConstraint = GetPhysicsConstraintRef();
693 Вызывает FPhysicsCommand::ExecuteWrite(PhysConstraint, [&](const FPhysicsConstraintHandle& Constraint) { FPhysicsInterface::ReleaseConstraint(ConstraintHandle); })
```

<a id="sym-1344429"></a>

## FConstraintInstance::TermConstraint::__anon0035eb5a0b02

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 694 · function

```
FConstraintInstance::TermConstraint::__anon0035eb5a0b02(const FPhysicsConstraintHandle& Constraint)
```

Лямбда AST · строки 694–696

```
693 Захват лямбды — [&]
695 Вызывает FPhysicsInterface::ReleaseConstraint(ConstraintHandle)
```

<a id="sym-1344430"></a>

## FConstraintInstance::IsTerminated

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 699 · function

```
bool FConstraintInstance::IsTerminated() const
```

AST · строки 699–702

```
701 Возвращает !ConstraintHandle.IsValid()
```

<a id="sym-1344431"></a>

## FConstraintInstance::IsValidConstraintInstance

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 704 · function

```
bool FConstraintInstance::IsValidConstraintInstance() const
```

Возвращает результат ConstraintHandle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 704–707

```
706 Возвращает ConstraintHandle.IsValid()
```

<a id="sym-1344432"></a>

## FConstraintInstance::CopyProfilePropertiesFrom

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 709 · function

```
void FConstraintInstance::CopyProfilePropertiesFrom(const FConstraintProfileProperties & FromProperties)
```

AST · строки 709–717

```
711 Записывает в ProfileInstance значение FromProperties
713 Вызывает FPhysicsInterface::ExecuteOnUnbrokenConstraintReadWrite(ConstraintHandle, [&](const FPhysicsConstraintHandle& InUnbrokenConstraint) { ProfileInstance.Update_AssumesLocked(ConstraintHandle, AverageMass, bScaleLinearLimits ? LastKnownScale : 1.0f); })
```

<a id="sym-1344433"></a>

## FConstraintInstance::CopyProfilePropertiesFrom::__anon0035eb5a0c02

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 714 · function

```
FConstraintInstance::CopyProfilePropertiesFrom::__anon0035eb5a0c02(const FPhysicsConstraintHandle& InUnbrokenConstraint)
```

Лямбда AST · строки 714–716

```
713 Захват лямбды — [&]
715 Вызывает ProfileInstance.Update_AssumesLocked(ConstraintHandle, AverageMass, bScaleLinearLimits ? LastKnownScale : 1.0f)
```

<a id="sym-1344434"></a>

## FConstraintInstance::GetPhysicsConstraintRef

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 719 · function

```
const FPhysicsConstraintHandle & FConstraintInstance::GetPhysicsConstraintRef() const
```

Границы Ctags · строки 719–722

```
721 Возвращает ConstraintHandle
```

<a id="sym-1344435"></a>

## FConstraintInstance::SerializeState

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 724 · function

```
void FConstraintInstance::SerializeState(Chaos::FSerializedDataBuffer & OutSerializedState,Chaos::ESerializedDataContext DataContext)
```

AST · строки 724–731

```
726 Объявляет — const EPhysicsInterfaceScopedThreadContext LockContext = DataContext == Chaos::ESerializedDataContext::Internal ? EPhysicsInterfaceScopedThreadContext::Internal : EPhysicsInterfaceScopedThreadContext::External;
727 Вызывает FPhysicsCommand::ExecuteRead(ConstraintHandle, [&OutSerializedState, DataContext](const FPhysicsConstraintHandle& Constraint) { FChaosEngineInterface::SerializeConstraintStateToBuffer(Constraint, OutSerializedState, DataContext); }, LockContext)
```

<a id="sym-1344436"></a>

## FConstraintInstance::SerializeState::__anon0035eb5a0d02

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 728 · function

```
FConstraintInstance::SerializeState::__anon0035eb5a0d02(const FPhysicsConstraintHandle& Constraint)
```

Лямбда AST · строки 728–730

```
727 Захват лямбды — [&OutSerializedState, DataContext]
729 Вызывает FChaosEngineInterface::SerializeConstraintStateToBuffer(Constraint, OutSerializedState, DataContext)
```

<a id="sym-1344437"></a>

## FConstraintInstance::ApplySerializedState

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 733 · function

```
void FConstraintInstance::ApplySerializedState(Chaos::FSerializedDataBufferPtr && InSerializedState,Chaos::ESerializedDataContext DataContext)
```

AST · строки 733–740

```
735 Объявляет — const EPhysicsInterfaceScopedThreadContext LockContext = DataContext == Chaos::ESerializedDataContext::Internal ? EPhysicsInterfaceScopedThreadContext::Internal : EPhysicsInterfaceScopedThreadContext::External;
736 Вызывает FPhysicsCommand::ExecuteWrite(ConstraintHandle, [&InSerializedState, this, DataContext](const FPhysicsConstraintHandle& Constraint) { FChaosEngineInterface::ApplySerializedStateToConstraint(Constraint, MoveTemp(InSerializedState), DataContext); }, LockContext, EPhysicsInterfaceScopedTransactionMode::Normal)
```

<a id="sym-1344438"></a>

## FConstraintInstance::ApplySerializedState::__anon0035eb5a0e02

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 737 · function

```
FConstraintInstance::ApplySerializedState::__anon0035eb5a0e02(const FPhysicsConstraintHandle& Constraint)
```

Лямбда AST · строки 737–739

```
736 Захват лямбды — [&InSerializedState, this, DataContext]
738 Вызывает FChaosEngineInterface::ApplySerializedStateToConstraint(Constraint, MoveTemp(InSerializedState), DataContext)
```

<a id="sym-1344439"></a>

## FConstraintInstance::CopyConstraintGeometryFrom

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 742 · function

```
void FConstraintInstance::CopyConstraintGeometryFrom(const FConstraintInstance * FromInstance)
```

AST · строки 742–751

```
744 Записывает в Pos1 значение FromInstance->Pos1
745 Записывает в PriAxis1 значение FromInstance->PriAxis1
746 Записывает в SecAxis1 значение FromInstance->SecAxis1
748 Записывает в Pos2 значение FromInstance->Pos2
749 Записывает в PriAxis2 значение FromInstance->PriAxis2
750 Записывает в SecAxis2 значение FromInstance->SecAxis2
```

<a id="sym-1344440"></a>

## FConstraintInstance::CopyConstraintParamsFrom

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 753 · function

```
void FConstraintInstance::CopyConstraintParamsFrom(const FConstraintInstance * FromInstance)
```

AST · строки 753–760

```
755 Вызывает check(FromInstance->IsTerminated())
756 Вызывает check(IsTerminated())
757 Вызывает check(FromInstance->PhysScene == nullptr)
759 Записывает в *this значение *FromInstance
```

<a id="sym-1344441"></a>

## FConstraintInstance::CopyConstraintPhysicalPropertiesFrom

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 762 · function

```
void FConstraintInstance::CopyConstraintPhysicalPropertiesFrom(const FConstraintInstance * FromInstance,bool bKeepPosition,bool bKeepRotation)
```

AST · строки 762–790

```
764 Вызывает check(FromInstance)
766 Объявляет — FConstraintInstance OldInstance = *this;
767 Вызывает CopyConstraintParamsFrom(FromInstance)
770 Записывает в ConstraintIndex значение OldInstance.ConstraintIndex
771 Записывает в ConstraintHandle значение OldInstance.ConstraintHandle
772 Записывает в JointName значение OldInstance.JointName
773 Записывает в ConstraintBone1 значение OldInstance.ConstraintBone1
774 Записывает в ConstraintBone2 значение OldInstance.ConstraintBone2
776 Если (bKeepPosition)
778   Записывает в Pos1 значение OldInstance.Pos1
779   Записывает в Pos2 значение OldInstance.Pos2
782 Если (bKeepRotation)
784   Записывает в PriAxis1 значение OldInstance.PriAxis1
785   Записывает в SecAxis1 значение OldInstance.SecAxis1
786   Записывает в PriAxis2 значение OldInstance.PriAxis2
787   Записывает в SecAxis2 значение OldInstance.SecAxis2
788   Записывает в AngularRotationOffset значение OldInstance.AngularRotationOffset
```

<a id="sym-1344442"></a>

## FConstraintInstance::GetRefFrame

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 792 · function

```
FTransform FConstraintInstance::GetRefFrame(EConstraintFrame::Type Frame) const
```

AST · строки 792–812

```
794 Объявляет — FTransform Result;
796 Если (Frame == EConstraintFrame::Frame1)
798   Записывает в Result значение FTransform(PriAxis1, SecAxis1, PriAxis1 ^ SecAxis1, Pos1)
800 Иначе
802   Записывает в Result значение FTransform(PriAxis2, SecAxis2, PriAxis2 ^ SecAxis2, Pos2)
805 Объявляет — float Error = FMath::Abs( Result.GetDeterminant() - 1.0f );
806 Если (Error > 0.01f)
808   Вызывает UE_LOGF(LogPhysics, Warning, "FConstraintInstance::GetRefFrame : Contained scale.")
811 Возвращает Result
```

<a id="sym-1344443"></a>

## FConstraintInstance::SetRefFrame

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 814 · function

```
void FConstraintInstance::SetRefFrame(EConstraintFrame::Type Frame,const FTransform & RefFrame)
```

AST · строки 814–833

```
816 Если (Frame == EConstraintFrame::Frame1)
818   Записывает в Pos1 значение RefFrame.GetTranslation()
819   Записывает в PriAxis1 значение RefFrame.GetUnitAxis( EAxis::X )
820   Записывает в SecAxis1 значение RefFrame.GetUnitAxis( EAxis::Y )
822 Иначе
824   Записывает в Pos2 значение RefFrame.GetTranslation()
825   Записывает в PriAxis2 значение RefFrame.GetUnitAxis( EAxis::X )
826   Записывает в SecAxis2 значение RefFrame.GetUnitAxis( EAxis::Y )
829 Вызывает FPhysicsInterface::ExecuteOnUnbrokenConstraintReadWrite(ConstraintHandle, [&](const FPhysicsConstraintHandle& InUnbrokenConstraint) { FPhysicsInterface::SetLocalPose(InUnbrokenConstraint, RefFrame, Frame); })
```

<a id="sym-1344444"></a>

## FConstraintInstance::SetRefFrame::__anon0035eb5a0f02

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 830 · function

```
FConstraintInstance::SetRefFrame::__anon0035eb5a0f02(const FPhysicsConstraintHandle& InUnbrokenConstraint)
```

Лямбда AST · строки 830–832

```
829 Захват лямбды — [&]
831 Вызывает FPhysicsInterface::SetLocalPose(InUnbrokenConstraint, RefFrame, Frame)
```

<a id="sym-1344445"></a>

## FConstraintInstance::SetRefPosition

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 835 · function

```
void FConstraintInstance::SetRefPosition(EConstraintFrame::Type Frame,const FVector & RefPosition)
```

AST · строки 835–852

```
837 Если (Frame == EConstraintFrame::Frame1)
839   Записывает в Pos1 значение RefPosition
841 Иначе
843   Записывает в Pos2 значение RefPosition
846 Вызывает FPhysicsInterface::ExecuteOnUnbrokenConstraintReadWrite(ConstraintHandle, [&](const FPhysicsConstraintHandle& InUnbrokenConstraint) { FTransform LocalPose = FPhysicsInterface::GetLocalPose(InUnbrokenConstraint, Frame); LocalPose.SetLocation(RefPosition); FPhysicsInterface::SetLocalPose(InUnbrokenConstraint, LocalPose, Frame); })
```

<a id="sym-1344446"></a>

## FConstraintInstance::SetRefPosition::__anon0035eb5a1002

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 847 · function

```
FConstraintInstance::SetRefPosition::__anon0035eb5a1002(const FPhysicsConstraintHandle& InUnbrokenConstraint)
```

Лямбда AST · строки 847–851

```
846 Захват лямбды — [&]
848 Объявляет — FTransform LocalPose = FPhysicsInterface::GetLocalPose(InUnbrokenConstraint, Frame);
849 Вызывает LocalPose.SetLocation(RefPosition)
850 Вызывает FPhysicsInterface::SetLocalPose(InUnbrokenConstraint, LocalPose, Frame)
```

<a id="sym-1344447"></a>

## FConstraintInstance::SetRefOrientation

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 854 · function

```
void FConstraintInstance::SetRefOrientation(EConstraintFrame::Type Frame,const FVector & PriAxis,const FVector & SecAxis)
```

AST · строки 854–876

```
856 Объявляет — FVector RefPos;
858 Если (Frame == EConstraintFrame::Frame1)
860   Записывает в RefPos значение Pos1
861   Записывает в PriAxis1 значение PriAxis
862   Записывает в SecAxis1 значение SecAxis
864 Иначе
866   Записывает в RefPos значение Pos2
867   Записывает в PriAxis2 значение PriAxis
868   Записывает в SecAxis2 значение SecAxis
871 Вызывает FPhysicsInterface::ExecuteOnUnbrokenConstraintReadWrite(ConstraintHandle, [&](const FPhysicsConstraintHandle& InUnbrokenConstraint) { FTransform URefTransform = FTransform(PriAxis, SecAxis, PriAxis ^ SecAxis, RefPos); FPhysicsInterface::SetLocalPose(InUnbrokenConstraint, URefTransform, Frame); })
```

<a id="sym-1344448"></a>

## FConstraintInstance::SetRefOrientation::__anon0035eb5a1102

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 872 · function

```
FConstraintInstance::SetRefOrientation::__anon0035eb5a1102(const FPhysicsConstraintHandle& InUnbrokenConstraint)
```

Лямбда AST · строки 872–875

```
871 Захват лямбды — [&]
873 Объявляет — FTransform URefTransform = FTransform(PriAxis, SecAxis, PriAxis ^ SecAxis, RefPos);
874 Вызывает FPhysicsInterface::SetLocalPose(InUnbrokenConstraint, URefTransform, Frame)
```

<a id="sym-1344449"></a>

## FConstraintInstance::GetConstraintLocation

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 879 · function

```
FVector FConstraintInstance::GetConstraintLocation()
```

Возвращает результат FPhysicsInterface::GetLocation с аргументами ConstraintHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 879–882

```
881 Возвращает FPhysicsInterface::GetLocation(ConstraintHandle)
```

<a id="sym-1344450"></a>

## FConstraintInstance::GetConstraintForce

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 884 · function

```
void FConstraintInstance::GetConstraintForce(FVector & OutLinearForce,FVector & OutAngularForce)
```

AST · строки 884–889

```
886 Записывает в OutLinearForce значение FVector::ZeroVector
887 Записывает в OutAngularForce значение FVector::ZeroVector
888 Вызывает FPhysicsInterface::GetForce(ConstraintHandle, OutLinearForce, OutAngularForce)
```

<a id="sym-1344451"></a>

## FConstraintInstance::IsBroken

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 891 · function

```
bool FConstraintInstance::IsBroken()
```

Возвращает результат FPhysicsInterface::IsBroken с аргументами ConstraintHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 891–894

```
893 Возвращает FPhysicsInterface::IsBroken(ConstraintHandle)
```

<a id="sym-1344452"></a>

## FConstraintInstance::SetLinearPositionDrive

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 897 · function

```
void FConstraintInstance::SetLinearPositionDrive(bool bEnableXDrive,bool bEnableYDrive,bool bEnableZDrive)
```

AST · строки 897–905

```
899 Вызывает ProfileInstance.LinearDrive.SetLinearPositionDrive(bEnableXDrive, bEnableYDrive, bEnableZDrive)
901 Вызывает FPhysicsInterface::ExecuteOnUnbrokenConstraintReadWrite(ConstraintHandle, [this](const FPhysicsConstraintHandle& InUnbrokenConstraint) { FPhysicsInterface::UpdateLinearDrive_AssumesLocked(InUnbrokenConstraint, ProfileInstance.LinearDrive); })
```

<a id="sym-1344453"></a>

## FConstraintInstance::SetLinearPositionDrive::__anon0035eb5a1202

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 902 · function

```
FConstraintInstance::SetLinearPositionDrive::__anon0035eb5a1202(const FPhysicsConstraintHandle& InUnbrokenConstraint)
```

Лямбда AST · строки 902–904

```
901 Захват лямбды — [this]
903 Вызывает FPhysicsInterface::UpdateLinearDrive_AssumesLocked(InUnbrokenConstraint, ProfileInstance.LinearDrive)
```

<a id="sym-1344454"></a>

## FConstraintInstance::SetLinearVelocityDrive

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 908 · function

```
void FConstraintInstance::SetLinearVelocityDrive(bool bEnableXDrive,bool bEnableYDrive,bool bEnableZDrive)
```

AST · строки 908–916

```
910 Вызывает ProfileInstance.LinearDrive.SetLinearVelocityDrive(bEnableXDrive, bEnableYDrive, bEnableZDrive)
912 Вызывает FPhysicsInterface::ExecuteOnUnbrokenConstraintReadWrite(ConstraintHandle, [this](const FPhysicsConstraintHandle& InUnbrokenConstraint) { FPhysicsInterface::UpdateLinearDrive_AssumesLocked(InUnbrokenConstraint, ProfileInstance.LinearDrive); })
```

<a id="sym-1344455"></a>

## FConstraintInstance::SetLinearVelocityDrive::__anon0035eb5a1302

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 913 · function

```
FConstraintInstance::SetLinearVelocityDrive::__anon0035eb5a1302(const FPhysicsConstraintHandle& InUnbrokenConstraint)
```

Лямбда AST · строки 913–915

```
912 Захват лямбды — [this]
914 Вызывает FPhysicsInterface::UpdateLinearDrive_AssumesLocked(InUnbrokenConstraint, ProfileInstance.LinearDrive)
```

<a id="sym-1344456"></a>

## FConstraintInstance::SetOrientationDriveTwistAndSwing

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 918 · function

```
void FConstraintInstance::SetOrientationDriveTwistAndSwing(bool InEnableTwistDrive,bool InEnableSwingDrive)
```

AST · строки 918–926

```
920 Вызывает ProfileInstance.AngularDrive.SetOrientationDriveTwistAndSwing(InEnableTwistDrive, InEnableSwingDrive)
922 Вызывает FPhysicsInterface::ExecuteOnUnbrokenConstraintReadWrite(ConstraintHandle, [this](const FPhysicsConstraintHandle& InUnbrokenConstraint) { FPhysicsInterface::UpdateAngularDrive_AssumesLocked(InUnbrokenConstraint, ProfileInstance.AngularDrive); })
```

<a id="sym-1344457"></a>

## FConstraintInstance::SetOrientationDriveTwistAndSwing::__anon0035eb5a1402

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 923 · function

```
FConstraintInstance::SetOrientationDriveTwistAndSwing::__anon0035eb5a1402(const FPhysicsConstraintHandle& InUnbrokenConstraint)
```

Лямбда AST · строки 923–925

```
922 Захват лямбды — [this]
924 Вызывает FPhysicsInterface::UpdateAngularDrive_AssumesLocked(InUnbrokenConstraint, ProfileInstance.AngularDrive)
```

<a id="sym-1344458"></a>

## FConstraintInstance::GetOrientationDriveTwistAndSwing

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 928 · function

```
void FConstraintInstance::GetOrientationDriveTwistAndSwing(bool & bOutEnableTwistDrive,bool & bOutEnableSwingDrive)
```

AST · строки 928–932

```
930 Записывает в bOutEnableTwistDrive значение ProfileInstance.AngularDrive.TwistDrive.bEnablePositionDrive
931 Записывает в bOutEnableSwingDrive значение ProfileInstance.AngularDrive.SwingDrive.bEnablePositionDrive
```

<a id="sym-1344459"></a>

## FConstraintInstance::SetOrientationDriveSLERP

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 934 · function

```
void FConstraintInstance::SetOrientationDriveSLERP(bool InEnableSLERP)
```

AST · строки 934–942

```
936 Вызывает ProfileInstance.AngularDrive.SetOrientationDriveSLERP(InEnableSLERP)
938 Вызывает FPhysicsInterface::ExecuteOnUnbrokenConstraintReadWrite(ConstraintHandle, [this](const FPhysicsConstraintHandle& InUnbrokenConstraint) { FPhysicsInterface::UpdateAngularDrive_AssumesLocked(InUnbrokenConstraint, ProfileInstance.AngularDrive); })
```

<a id="sym-1344460"></a>

## FConstraintInstance::SetOrientationDriveSLERP::__anon0035eb5a1502

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 939 · function

```
FConstraintInstance::SetOrientationDriveSLERP::__anon0035eb5a1502(const FPhysicsConstraintHandle& InUnbrokenConstraint)
```

Лямбда AST · строки 939–941

```
938 Захват лямбды — [this]
940 Вызывает FPhysicsInterface::UpdateAngularDrive_AssumesLocked(InUnbrokenConstraint, ProfileInstance.AngularDrive)
```

<a id="sym-1344461"></a>

## FConstraintInstance::SetAngularVelocityDriveTwistAndSwing

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 945 · function

```
void FConstraintInstance::SetAngularVelocityDriveTwistAndSwing(bool bInEnableTwistDrive,bool bInEnableSwingDrive)
```

AST · строки 945–953

```
947 Вызывает ProfileInstance.AngularDrive.SetAngularVelocityDriveTwistAndSwing(bInEnableTwistDrive, bInEnableSwingDrive)
949 Вызывает FPhysicsInterface::ExecuteOnUnbrokenConstraintReadWrite(ConstraintHandle, [this](const FPhysicsConstraintHandle& InUnbrokenConstraint) { FPhysicsInterface::UpdateAngularDrive_AssumesLocked(InUnbrokenConstraint, ProfileInstance.AngularDrive); })
```

<a id="sym-1344462"></a>

## FConstraintInstance::SetAngularVelocityDriveTwistAndSwing::__anon0035eb5a1602

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 950 · function

```
FConstraintInstance::SetAngularVelocityDriveTwistAndSwing::__anon0035eb5a1602(const FPhysicsConstraintHandle& InUnbrokenConstraint)
```

Лямбда AST · строки 950–952

```
949 Захват лямбды — [this]
951 Вызывает FPhysicsInterface::UpdateAngularDrive_AssumesLocked(InUnbrokenConstraint, ProfileInstance.AngularDrive)
```

<a id="sym-1344463"></a>

## FConstraintInstance::GetAngularVelocityDriveTwistAndSwing

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 955 · function

```
void FConstraintInstance::GetAngularVelocityDriveTwistAndSwing(bool & bOutEnableTwistDrive,bool & bOutEnableSwingDrive)
```

AST · строки 955–959

```
957 Записывает в bOutEnableTwistDrive значение ProfileInstance.AngularDrive.TwistDrive.bEnableVelocityDrive
958 Записывает в bOutEnableSwingDrive значение ProfileInstance.AngularDrive.SwingDrive.bEnableVelocityDrive
```

<a id="sym-1344464"></a>

## FConstraintInstance::SetAngularVelocityDriveSLERP

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 962 · function

```
void FConstraintInstance::SetAngularVelocityDriveSLERP(bool bInEnableSLERP)
```

AST · строки 962–970

```
964 Вызывает ProfileInstance.AngularDrive.SetAngularVelocityDriveSLERP(bInEnableSLERP)
966 Вызывает FPhysicsInterface::ExecuteOnUnbrokenConstraintReadWrite(ConstraintHandle, [this](const FPhysicsConstraintHandle& InUnbrokenConstraint) { FPhysicsInterface::UpdateAngularDrive_AssumesLocked(InUnbrokenConstraint, ProfileInstance.AngularDrive); })
```

<a id="sym-1344465"></a>

## FConstraintInstance::SetAngularVelocityDriveSLERP::__anon0035eb5a1702

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 967 · function

```
FConstraintInstance::SetAngularVelocityDriveSLERP::__anon0035eb5a1702(const FPhysicsConstraintHandle& InUnbrokenConstraint)
```

Лямбда AST · строки 967–969

```
966 Захват лямбды — [this]
968 Вызывает FPhysicsInterface::UpdateAngularDrive_AssumesLocked(InUnbrokenConstraint, ProfileInstance.AngularDrive)
```

<a id="sym-1344466"></a>

## FConstraintInstance::SetAngularDriveMode

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 973 · function

```
void FConstraintInstance::SetAngularDriveMode(EAngularDriveMode::Type DriveMode)
```

AST · строки 973–981

```
975 Вызывает ProfileInstance.AngularDrive.SetAngularDriveMode(DriveMode)
977 Вызывает FPhysicsInterface::ExecuteOnUnbrokenConstraintReadWrite(ConstraintHandle, [this](const FPhysicsConstraintHandle& InUnbrokenConstraint) { FPhysicsInterface::UpdateAngularDrive_AssumesLocked(InUnbrokenConstraint, ProfileInstance.AngularDrive); })
```

<a id="sym-1344467"></a>

## FConstraintInstance::SetAngularDriveMode::__anon0035eb5a1802

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 978 · function

```
FConstraintInstance::SetAngularDriveMode::__anon0035eb5a1802(const FPhysicsConstraintHandle& InUnbrokenConstraint)
```

Лямбда AST · строки 978–980

```
977 Захват лямбды — [this]
979 Вызывает FPhysicsInterface::UpdateAngularDrive_AssumesLocked(InUnbrokenConstraint, ProfileInstance.AngularDrive)
```

<a id="sym-1344468"></a>

## FConstraintInstance::SetLinearPositionTarget

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 984 · function

```
void FConstraintInstance::SetLinearPositionTarget(const FVector & InPosTarget)
```

AST · строки 984–994

```
987 Если ( ProfileInstance.LinearDrive.PositionTarget == InPosTarget )
989   Завершает вызов без значения
992 Записывает в ProfileInstance.LinearDrive.PositionTarget значение InPosTarget
993 Вызывает FPhysicsInterface::SetDrivePosition(ConstraintHandle, InPosTarget)
```

<a id="sym-1344469"></a>

## FConstraintInstance::SetLinearVelocityTarget

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 997 · function

```
void FConstraintInstance::SetLinearVelocityTarget(const FVector & InVelTarget)
```

AST · строки 997–1007

```
1000 Если (ProfileInstance.LinearDrive.VelocityTarget == InVelTarget)
1002   Завершает вызов без значения
1005 Записывает в ProfileInstance.LinearDrive.VelocityTarget значение InVelTarget
1006 Вызывает FPhysicsInterface::SetDriveLinearVelocity(ConstraintHandle, InVelTarget)
```

<a id="sym-1344470"></a>

## FConstraintInstance::SetLinearDriveParams

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1010 · function

```
void FConstraintInstance::SetLinearDriveParams(float InSpring,float InDamping,float InForceLimit)
```

AST · строки 1010–1018

```
1012 Вызывает ProfileInstance.LinearDrive.SetDriveParams(InSpring, InDamping, InForceLimit)
1014 Вызывает FPhysicsInterface::ExecuteOnUnbrokenConstraintReadWrite(ConstraintHandle, [this](const FPhysicsConstraintHandle& InUnbrokenConstraint) { FPhysicsInterface::UpdateLinearDrive_AssumesLocked(InUnbrokenConstraint, ProfileInstance.LinearDrive); })
```

<a id="sym-1344471"></a>

## FConstraintInstance::SetLinearDriveParams::__anon0035eb5a1902

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1015 · function

```
FConstraintInstance::SetLinearDriveParams::__anon0035eb5a1902(const FPhysicsConstraintHandle& InUnbrokenConstraint)
```

Лямбда AST · строки 1015–1017

```
1014 Захват лямбды — [this]
1016 Вызывает FPhysicsInterface::UpdateLinearDrive_AssumesLocked(InUnbrokenConstraint, ProfileInstance.LinearDrive)
```

<a id="sym-1344472"></a>

## FConstraintInstance::SetLinearDriveParams

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1021 · function

```
void FConstraintInstance::SetLinearDriveParams(const FVector & InSpring,const FVector & InDamping,const FVector & InForceLimit)
```

AST · строки 1021–1029

```
1023 Вызывает ProfileInstance.LinearDrive.SetDriveParams(InSpring, InDamping, InForceLimit)
1025 Вызывает FPhysicsInterface::ExecuteOnUnbrokenConstraintReadWrite(ConstraintHandle, [this](const FPhysicsConstraintHandle& InUnbrokenConstraint) { FPhysicsInterface::UpdateLinearDrive_AssumesLocked(InUnbrokenConstraint, ProfileInstance.LinearDrive); })
```

<a id="sym-1344473"></a>

## FConstraintInstance::SetLinearDriveParams::__anon0035eb5a1a02

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1026 · function

```
FConstraintInstance::SetLinearDriveParams::__anon0035eb5a1a02(const FPhysicsConstraintHandle& InUnbrokenConstraint)
```

Лямбда AST · строки 1026–1028

```
1025 Захват лямбды — [this]
1027 Вызывает FPhysicsInterface::UpdateLinearDrive_AssumesLocked(InUnbrokenConstraint, ProfileInstance.LinearDrive)
```

<a id="sym-1344474"></a>

## FConstraintInstance::SetLinearDriveAccelerationMode

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1031 · function

```
void FConstraintInstance::SetLinearDriveAccelerationMode(const bool bAccelerationMode)
```

AST · строки 1031–1038

```
1033 Вызывает ProfileInstance.LinearDrive.SetAccelerationMode(bAccelerationMode)
1034 Вызывает FPhysicsInterface::ExecuteOnUnbrokenConstraintReadWrite(ConstraintHandle, [this](const FPhysicsConstraintHandle& InUnbrokenConstraint) { FPhysicsInterface::UpdateLinearDrive_AssumesLocked(InUnbrokenConstraint, ProfileInstance.LinearDrive); })
```

<a id="sym-1344475"></a>

## FConstraintInstance::SetLinearDriveAccelerationMode::__anon0035eb5a1b02

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1035 · function

```
FConstraintInstance::SetLinearDriveAccelerationMode::__anon0035eb5a1b02(const FPhysicsConstraintHandle& InUnbrokenConstraint)
```

Лямбда AST · строки 1035–1037

```
1034 Захват лямбды — [this]
1036 Вызывает FPhysicsInterface::UpdateLinearDrive_AssumesLocked(InUnbrokenConstraint, ProfileInstance.LinearDrive)
```

<a id="sym-1344476"></a>

## FConstraintInstance::GetLinearDriveParams

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1041 · function

```
void FConstraintInstance::GetLinearDriveParams(float & OutPositionStrength,float & OutVelocityStrength,float & OutForceLimit)
```

Передаёт управление ProfileInstance.LinearDrive.GetDriveParams с аргументами OutPositionStrength, OutVelocityStrength, OutForceLimit. Сам вызов записан как отдельная инструкция.

AST · строки 1041–1044

```
1043 Вызывает ProfileInstance.LinearDrive.GetDriveParams(OutPositionStrength, OutVelocityStrength, OutForceLimit)
```

<a id="sym-1344477"></a>

## FConstraintInstance::GetLinearDriveParams

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1047 · function

```
void FConstraintInstance::GetLinearDriveParams(FVector & OutPositionStrength,FVector & OutVelocityStrength,FVector & OutForceLimit)
```

Передаёт управление ProfileInstance.LinearDrive.GetDriveParams с аргументами OutPositionStrength, OutVelocityStrength, OutForceLimit. Сам вызов записан как отдельная инструкция.

AST · строки 1047–1050

```
1049 Вызывает ProfileInstance.LinearDrive.GetDriveParams(OutPositionStrength, OutVelocityStrength, OutForceLimit)
```

<a id="sym-1344478"></a>

## FConstraintInstance::SetAngularOrientationTarget

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1053 · function

```
void FConstraintInstance::SetAngularOrientationTarget(const FQuat & InOrientationTarget)
```

AST · строки 1053–1065

```
1055 Объявляет — FRotator OrientationTargetRot(InOrientationTarget);
1058 Если ( ProfileInstance.AngularDrive.OrientationTarget == OrientationTargetRot )
1060   Завершает вызов без значения
1063 Записывает в ProfileInstance.AngularDrive.OrientationTarget значение OrientationTargetRot
1064 Вызывает FPhysicsInterface::SetDriveOrientation(ConstraintHandle, InOrientationTarget)
```

<a id="sym-1344479"></a>

## FConstraintInstance::SetDriveParams

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1067 · function

```
void FConstraintInstance::SetDriveParams(const FVector & InLinearSpring,const FVector & InLinearDamping,const FVector & InForceLimit,const FVector & InAngularSpring,const FVector & InAngularDamping,const FVector & InTorqueLimit,EAngularDriveMode::Type InAngularDriveMode)
```

AST · строки 1067–1090

```
1072 Вызывает ProfileInstance.LinearDrive.SetDriveParams(InLinearSpring, InLinearDamping, InForceLimit)
1073 Вызывает ProfileInstance.LinearDrive.SetLinearPositionDrive( InLinearSpring.X != 0, InLinearSpring.Y != 0, InLinearSpring.Z != 0)
1075 Вызывает ProfileInstance.LinearDrive.SetLinearVelocityDrive( InLinearDamping.X != 0, InLinearDamping.Y != 0, InLinearDamping.Z != 0)
1078 Вызывает ProfileInstance.AngularDrive.SetDriveParams(InAngularSpring, InAngularDamping, InTorqueLimit)
1079 Вызывает ProfileInstance.AngularDrive.SetAngularDriveMode(InAngularDriveMode)
1080 Вызывает ProfileInstance.AngularDrive.SetOrientationDriveTwistAndSwing(InAngularSpring.Y != 0, InAngularSpring.X != 0)
1081 Вызывает ProfileInstance.AngularDrive.SetOrientationDriveSLERP(InAngularSpring.Z != 0)
1082 Вызывает ProfileInstance.AngularDrive.SetAngularVelocityDriveTwistAndSwing(InAngularDamping.Y != 0, InAngularDamping.X != 0)
1083 Вызывает ProfileInstance.AngularDrive.SetAngularVelocityDriveSLERP(InAngularDamping.Z != 0)
1085 Вызывает FPhysicsInterface::ExecuteOnUnbrokenConstraintReadWrite(ConstraintHandle, [this](const FPhysicsConstraintHandle& InUnbrokenConstraint) { FPhysicsInterface::UpdateLinearDrive_AssumesLocked(InUnbrokenConstraint, ProfileInstance.LinearDrive); FPhysicsInterface::UpdateAngularDrive_AssumesLocked(InUnbrokenConstraint, ProfileInstance.AngularDrive); })
```

<a id="sym-1344480"></a>

## FConstraintInstance::SetDriveParams::__anon0035eb5a1c02

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1086 · function

```
FConstraintInstance::SetDriveParams::__anon0035eb5a1c02(const FPhysicsConstraintHandle& InUnbrokenConstraint)
```

Лямбда AST · строки 1086–1089

```
1085 Захват лямбды — [this]
1087 Вызывает FPhysicsInterface::UpdateLinearDrive_AssumesLocked(InUnbrokenConstraint, ProfileInstance.LinearDrive)
1088 Вызывает FPhysicsInterface::UpdateAngularDrive_AssumesLocked(InUnbrokenConstraint, ProfileInstance.AngularDrive)
```

<a id="sym-1344481"></a>

## FConstraintInstance::GetCurrentSwing1

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1092 · function

```
float FConstraintInstance::GetCurrentSwing1() const
```

Возвращает результат FPhysicsInterface::GetCurrentSwing1 с аргументами ConstraintHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1092–1095

```
1094 Возвращает FPhysicsInterface::GetCurrentSwing1(ConstraintHandle)
```

<a id="sym-1344482"></a>

## FConstraintInstance::GetCurrentSwing2

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1097 · function

```
float FConstraintInstance::GetCurrentSwing2() const
```

Возвращает результат FPhysicsInterface::GetCurrentSwing2 с аргументами ConstraintHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1097–1100

```
1099 Возвращает FPhysicsInterface::GetCurrentSwing2(ConstraintHandle)
```

<a id="sym-1344483"></a>

## FConstraintInstance::GetCurrentTwist

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1102 · function

```
float FConstraintInstance::GetCurrentTwist() const
```

Возвращает результат FPhysicsInterface::GetCurrentTwist с аргументами ConstraintHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1102–1105

```
1104 Возвращает FPhysicsInterface::GetCurrentTwist(ConstraintHandle)
```

<a id="sym-1344484"></a>

## FConstraintInstance::SetAngularVelocityTarget

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1109 · function

```
void FConstraintInstance::SetAngularVelocityTarget(const FVector & InVelTarget)
```

AST · строки 1109–1119

```
1112 Если ( ProfileInstance.AngularDrive.AngularVelocityTarget == InVelTarget )
1114   Завершает вызов без значения
1117 Записывает в ProfileInstance.AngularDrive.AngularVelocityTarget значение InVelTarget
1118 Вызывает FPhysicsInterface::SetDriveAngularVelocity(ConstraintHandle, RevolutionsToRads(InVelTarget))
```

<a id="sym-1344485"></a>

## FConstraintInstance::SetAngularDriveParams

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1122 · function

```
void FConstraintInstance::SetAngularDriveParams(float InSpring,float InDamping,float InForceLimit)
```

AST · строки 1122–1130

```
1124 Вызывает ProfileInstance.AngularDrive.SetDriveParams(InSpring, InDamping, InForceLimit)
1126 Вызывает FPhysicsInterface::ExecuteOnUnbrokenConstraintReadWrite(ConstraintHandle, [&](const FPhysicsConstraintHandle& InUnbrokenConstraint) { FPhysicsInterface::UpdateAngularDrive_AssumesLocked(InUnbrokenConstraint, ProfileInstance.AngularDrive); })
```

<a id="sym-1344486"></a>

## FConstraintInstance::SetAngularDriveParams::__anon0035eb5a1d02

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1127 · function

```
FConstraintInstance::SetAngularDriveParams::__anon0035eb5a1d02(const FPhysicsConstraintHandle& InUnbrokenConstraint)
```

Лямбда AST · строки 1127–1129

```
1126 Захват лямбды — [&]
1128 Вызывает FPhysicsInterface::UpdateAngularDrive_AssumesLocked(InUnbrokenConstraint, ProfileInstance.AngularDrive)
```

<a id="sym-1344487"></a>

## FConstraintInstance::SetAngularDriveAccelerationMode

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1132 · function

```
void FConstraintInstance::SetAngularDriveAccelerationMode(const bool bAccelerationMode)
```

AST · строки 1132–1139

```
1134 Вызывает ProfileInstance.AngularDrive.SetAccelerationMode(bAccelerationMode)
1135 Вызывает FPhysicsInterface::ExecuteOnUnbrokenConstraintReadWrite(ConstraintHandle, [this](const FPhysicsConstraintHandle& InUnbrokenConstraint) { FPhysicsInterface::UpdateAngularDrive_AssumesLocked(InUnbrokenConstraint, ProfileInstance.AngularDrive); })
```

<a id="sym-1344488"></a>

## FConstraintInstance::SetAngularDriveAccelerationMode::__anon0035eb5a1e02

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1136 · function

```
FConstraintInstance::SetAngularDriveAccelerationMode::__anon0035eb5a1e02(const FPhysicsConstraintHandle& InUnbrokenConstraint)
```

Лямбда AST · строки 1136–1138

```
1135 Захват лямбды — [this]
1137 Вызывает FPhysicsInterface::UpdateAngularDrive_AssumesLocked(InUnbrokenConstraint, ProfileInstance.AngularDrive)
```

<a id="sym-1344489"></a>

## FConstraintInstance::GetAngularDriveParams

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1141 · function

```
void FConstraintInstance::GetAngularDriveParams(float & OutSpring,float & OutDamping,float & OutForceLimit) const
```

Передаёт управление ProfileInstance.AngularDrive.GetDriveParams с аргументами OutSpring, OutDamping, OutForceLimit. Сам вызов записан как отдельная инструкция.

AST · строки 1141–1144

```
1143 Вызывает ProfileInstance.AngularDrive.GetDriveParams(OutSpring, OutDamping, OutForceLimit)
```

<a id="sym-1344490"></a>

## FConstraintInstance::SetAngularDOFLimitScale

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1147 · function

```
void FConstraintInstance::SetAngularDOFLimitScale(float InSwing1LimitScale,float InSwing2LimitScale,float InTwistLimitScale)
```

AST · строки 1147–1195

```
1149 Вызывает FPhysicsInterface::ExecuteOnUnbrokenConstraintReadWrite(ConstraintHandle, [&](const FPhysicsConstraintHandle& InUnbrokenConstraint) { if ( ProfileInstance.ConeLimit.Swing1Motion == ACM_Limited || ProfileInstance.ConeLimit.Swing2Motion == ACM_Limited ) { if (ProfileInstance.ConeLimit.Swing1Motion == ACM_Limited) { FPhysicsInterface::SetAngularMotionLimitType_AssumesLocked(InUnbrokenConstraint, ELimitAxis::Swing1, ACM_Limited); } if (ProfileInstance.ConeLimit.Swing2Motion == ACM_Limited) { FPhysicsInterface::SetAngularMotionLimitType_AssumesLocked(InUnbrokenConstraint, ELimitAxis::Swing2, ACM_Limited); } //The limit values need to be clamped so it will be valid in PhysX float ZLimitAngle = FMath::ClampAngle(ProfileInstance.ConeLimit.Swing1LimitDegrees * InSwing1LimitScale, UE_KINDA_SMALL_NUMBER, 179.9999f) * (UE_PI/180.0f); float YLimitAngle = FMath::ClampAngle(ProfileInstance.ConeLimit.Swing2LimitDegrees * InSwing2LimitScale, UE_KINDA_SMALL_NUMBER, 179.9999f) * (UE_PI/180.0f); float LimitContactDistance = FMath::DegreesToRadians(FMath::Max(1.f, ProfileInstance.ConeLimit.ContactDistance * FMath::Min(InSwing1LimitScale, InSwing2LimitScale))); FPhysicsInterface::SetSwingLimit(ConstraintHandle, YLimitAngle, ZLimitAngle, LimitContactDistance); } if ( ProfileInstance.ConeLimit.Swing1Motion == ACM_Locked ) { FPhysicsInterface::SetAngularMotionLimitType_AssumesLocked(InUnbrokenConstraint, ELimitAxis::Swing1, ACM_Locked); } if ( ProfileInstance.ConeLimit.Swing2Motion == ACM_Locked ) { FPhysicsInterface::SetAngularMotionLimitType_AssumesLocked(InUnbrokenConstraint, ELimitAxis::Swing2, ACM_Locked); } if ( ProfileInstance.TwistLimit.TwistMotion == ACM_Limited ) { FPhysicsInterface::SetAngularMotionLimitType_AssumesLocked(InUnbrokenConstraint, ELimitAxis::Twist, ACM_Limited); const float TwistLimitRad = ProfileInstance.TwistLimit.TwistLimitDegrees * InTwistLimitScale * (UE_PI/180.0f); float LimitContactDistance = FMath::DegreesToRadians(FMath::Max(1.f, ProfileInstance.ConeLimit.ContactDistance * InTwistLimitScale)); FPhysicsInterface::SetTwistLimit(ConstraintHandle, -TwistLimitRad, TwistLimitRad, LimitContactDistance); } else if ( ProfileInstance.TwistLimit.TwistMotion == ACM_Locked ) { FPhysicsInterface::SetAngularMotionLimitType_AssumesLocked(InUnbrokenConstraint, ELimitAxis::Twist, ACM_Locked); } })
```

<a id="sym-1344491"></a>

## FConstraintInstance::SetAngularDOFLimitScale::__anon0035eb5a1f02

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1150 · function

```
FConstraintInstance::SetAngularDOFLimitScale::__anon0035eb5a1f02(const FPhysicsConstraintHandle& InUnbrokenConstraint)
```

Лямбда AST · строки 1150–1194

```
1149 Захват лямбды — [&]
1151 Если ( ProfileInstance.ConeLimit.Swing1Motion == ACM_Limited || ProfileInstance.ConeLimit.Swing2Motion == ACM_Limited )
1153   Если (ProfileInstance.ConeLimit.Swing1Motion == ACM_Limited)
1155     Вызывает FPhysicsInterface::SetAngularMotionLimitType_AssumesLocked(InUnbrokenConstraint, ELimitAxis::Swing1, ACM_Limited)
1158   Если (ProfileInstance.ConeLimit.Swing2Motion == ACM_Limited)
1160     Вызывает FPhysicsInterface::SetAngularMotionLimitType_AssumesLocked(InUnbrokenConstraint, ELimitAxis::Swing2, ACM_Limited)
1164   Объявляет — float ZLimitAngle = FMath::ClampAngle(ProfileInstance.ConeLimit.Swing1LimitDegrees * InSwing1LimitScale, UE_KINDA_SMALL_NUMBER, 179.9999f) * (UE_PI/180.0f);
1165   Объявляет — float YLimitAngle = FMath::ClampAngle(ProfileInstance.ConeLimit.Swing2LimitDegrees * InSwing2LimitScale, UE_KINDA_SMALL_NUMBER, 179.9999f) * (UE_PI/180.0f);
1166   Объявляет — float LimitContactDistance = FMath::DegreesToRadians(FMath::Max(1.f, ProfileInstance.ConeLimit.ContactDistance * FMath::Min(InSwing1LimitScale, InSwing2LimitScale)));
1168   Вызывает FPhysicsInterface::SetSwingLimit(ConstraintHandle, YLimitAngle, ZLimitAngle, LimitContactDistance)
1171 Если ( ProfileInstance.ConeLimit.Swing1Motion == ACM_Locked )
1173   Вызывает FPhysicsInterface::SetAngularMotionLimitType_AssumesLocked(InUnbrokenConstraint, ELimitAxis::Swing1, ACM_Locked)
1176 Если ( ProfileInstance.ConeLimit.Swing2Motion == ACM_Locked )
1178   Вызывает FPhysicsInterface::SetAngularMotionLimitType_AssumesLocked(InUnbrokenConstraint, ELimitAxis::Swing2, ACM_Locked)
1181 Если ( ProfileInstance.TwistLimit.TwistMotion == ACM_Limited )
1183   Вызывает FPhysicsInterface::SetAngularMotionLimitType_AssumesLocked(InUnbrokenConstraint, ELimitAxis::Twist, ACM_Limited)
1185   Объявляет — const float TwistLimitRad = ProfileInstance.TwistLimit.TwistLimitDegrees * InTwistLimitScale * (UE_PI/180.0f);
1186   Объявляет — float LimitContactDistance = FMath::DegreesToRadians(FMath::Max(1.f, ProfileInstance.ConeLimit.ContactDistance * InTwistLimitScale));
1188   Вызывает FPhysicsInterface::SetTwistLimit(ConstraintHandle, -TwistLimitRad, TwistLimitRad, LimitContactDistance)
1190 Иначе
1190   Если ( ProfileInstance.TwistLimit.TwistMotion == ACM_Locked )
1192     Вызывает FPhysicsInterface::SetAngularMotionLimitType_AssumesLocked(InUnbrokenConstraint, ELimitAxis::Twist, ACM_Locked)
```

<a id="sym-1344492"></a>

## FConstraintInstance::SetLinearLimitSize

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1198 · function

```
void FConstraintInstance::SetLinearLimitSize(float NewLimitSize)
```

AST · строки 1198–1205

```
1201 Вызывает FPhysicsInterface::ExecuteOnUnbrokenConstraintReadWrite(ConstraintHandle, [&](const FPhysicsConstraintHandle& InUnbrokenConstraint) { FPhysicsInterface::SetLinearLimit(ConstraintHandle, NewLimitSize); })
```

<a id="sym-1344493"></a>

## FConstraintInstance::SetLinearLimitSize::__anon0035eb5a2002

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1202 · function

```
FConstraintInstance::SetLinearLimitSize::__anon0035eb5a2002(const FPhysicsConstraintHandle& InUnbrokenConstraint)
```

Лямбда AST · строки 1202–1204

```
1201 Захват лямбды — [&]
1203 Вызывает FPhysicsInterface::SetLinearLimit(ConstraintHandle, NewLimitSize)
```

<a id="sym-1344494"></a>

## FConstraintInstance::Serialize

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1207 · function

```
bool FConstraintInstance::Serialize(FArchive & Ar)
```

AST · строки 1207–1212

```
1209 Вызывает Ar.UsingCustomVersion(FFrameworkObjectVersion::GUID)
1210 Вызывает Ar.UsingCustomVersion(FAnimPhysObjectVersion::GUID)
1211 Возвращает false
```

<a id="sym-1344495"></a>

## FConstraintInstance::PostSerialize

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1215 · function

```
void FConstraintInstance::PostSerialize(const FArchive & Ar)
```

AST · строки 1215–1348

```
1217 Если (Ar.IsLoading() && Ar.UEVer() < VER_UE4_FIXUP_STIFFNESS_AND_DAMPING_SCALE)
1219   Обновляет LinearLimitStiffness_DEPRECATED операцией /= с CVarConstraintAngularStiffnessScale.GetValueOnAnyThread()
1220   Обновляет SwingLimitStiffness_DEPRECATED операцией /= с CVarConstraintAngularStiffnessScale.GetValueOnAnyThread()
1221   Обновляет TwistLimitStiffness_DEPRECATED операцией /= с CVarConstraintAngularStiffnessScale.GetValueOnAnyThread()
1222   Обновляет LinearLimitDamping_DEPRECATED операцией /= с CVarConstraintAngularDampingScale.GetValueOnAnyThread()
1223   Обновляет SwingLimitDamping_DEPRECATED операцией /= с CVarConstraintAngularDampingScale.GetValueOnAnyThread()
1224   Обновляет TwistLimitDamping_DEPRECATED операцией /= с CVarConstraintAngularDampingScale.GetValueOnAnyThread()
1227 Если (Ar.IsLoading() && Ar.UEVer() < VER_UE4_FIXUP_MOTOR_UNITS)
1229   Обновляет AngularVelocityTarget_DEPRECATED операцией *= с 1.f / (2.f * UE_PI)
1232 Если (Ar.IsLoading() && Ar.UEVer() < VER_UE4_CONSTRAINT_INSTANCE_MOTOR_FLAGS)
1234   Записывает в bLinearXVelocityDrive_DEPRECATED значение LinearVelocityTarget_DEPRECATED.X != 0.f
1235   Записывает в bLinearYVelocityDrive_DEPRECATED значение LinearVelocityTarget_DEPRECATED.Y != 0.f
1236   Записывает в bLinearZVelocityDrive_DEPRECATED значение LinearVelocityTarget_DEPRECATED.Z != 0.f
1239 Если (Ar.IsLoading() && Ar.CustomVer(FFrameworkObjectVersion::GUID) < FFrameworkObjectVersion::ConstraintInstanceBehaviorParameters)
1242   Записывает в ProfileInstance.bDisableCollision значение bDisableCollision_DEPRECATED
1243   Записывает в ProfileInstance.bEnableProjection значение bEnableProjection_DEPRECATED
1244   Записывает в ProfileInstance.ProjectionLinearTolerance значение ProjectionLinearTolerance_DEPRECATED
1245   Записывает в ProfileInstance.ProjectionAngularTolerance значение ProjectionAngularTolerance_DEPRECATED
1246   Записывает в ProfileInstance.LinearLimit.XMotion значение LinearXMotion_DEPRECATED
1247   Записывает в ProfileInstance.LinearLimit.YMotion значение LinearYMotion_DEPRECATED
1248   Записывает в ProfileInstance.LinearLimit.ZMotion значение LinearZMotion_DEPRECATED
1249   Записывает в ProfileInstance.LinearLimit.Limit значение LinearLimitSize_DEPRECATED
1250   Записывает в ProfileInstance.LinearLimit.bSoftConstraint значение bLinearLimitSoft_DEPRECATED
1251   Записывает в ProfileInstance.LinearLimit.Stiffness значение LinearLimitStiffness_DEPRECATED
1252   Записывает в ProfileInstance.LinearLimit.Damping значение LinearLimitDamping_DEPRECATED
1253   Записывает в ProfileInstance.bLinearBreakable значение bLinearBreakable_DEPRECATED
1254   Записывает в ProfileInstance.LinearBreakThreshold значение LinearBreakThreshold_DEPRECATED
1255   Записывает в ProfileInstance.ConeLimit.Swing1Motion значение AngularSwing1Motion_DEPRECATED
1256   Записывает в ProfileInstance.TwistLimit.TwistMotion значение AngularTwistMotion_DEPRECATED
1257   Записывает в ProfileInstance.ConeLimit.Swing2Motion значение AngularSwing2Motion_DEPRECATED
1258   Записывает в ProfileInstance.ConeLimit.bSoftConstraint значение bSwingLimitSoft_DEPRECATED
1259   Записывает в ProfileInstance.TwistLimit.bSoftConstraint значение bTwistLimitSoft_DEPRECATED
1260   Записывает в ProfileInstance.ConeLimit.Swing1LimitDegrees значение Swing1LimitAngle_DEPRECATED
1261   Записывает в ProfileInstance.TwistLimit.TwistLimitDegrees значение TwistLimitAngle_DEPRECATED
1262   Записывает в ProfileInstance.ConeLimit.Swing2LimitDegrees значение Swing2LimitAngle_DEPRECATED
1263   Записывает в ProfileInstance.ConeLimit.Stiffness значение SwingLimitStiffness_DEPRECATED
1264   Записывает в ProfileInstance.ConeLimit.Damping значение SwingLimitDamping_DEPRECATED
1265   Записывает в ProfileInstance.TwistLimit.Stiffness значение TwistLimitStiffness_DEPRECATED
1266   Записывает в ProfileInstance.TwistLimit.Damping значение TwistLimitDamping_DEPRECATED
1267   Записывает в ProfileInstance.bAngularBreakable значение bAngularBreakable_DEPRECATED
1268   Записывает в ProfileInstance.AngularBreakThreshold значение AngularBreakThreshold_DEPRECATED
1272   Записывает в ProfileInstance.LinearDrive.XDrive.bEnablePositionDrive значение bLinearXPositionDrive_DEPRECATED && bLinearPositionDrive_DEPRECATED
1273   Записывает в ProfileInstance.LinearDrive.XDrive.bEnableVelocityDrive значение bLinearXVelocityDrive_DEPRECATED && bLinearVelocityDrive_DEPRECATED
1274   Записывает в ProfileInstance.LinearDrive.YDrive.bEnablePositionDrive значение bLinearYPositionDrive_DEPRECATED && bLinearPositionDrive_DEPRECATED
1275   Записывает в ProfileInstance.LinearDrive.YDrive.bEnableVelocityDrive значение bLinearYVelocityDrive_DEPRECATED && bLinearVelocityDrive_DEPRECATED
1276   Записывает в ProfileInstance.LinearDrive.ZDrive.bEnablePositionDrive значение bLinearZPositionDrive_DEPRECATED && bLinearPositionDrive_DEPRECATED
1277   Записывает в ProfileInstance.LinearDrive.ZDrive.bEnableVelocityDrive значение bLinearZVelocityDrive_DEPRECATED && bLinearVelocityDrive_DEPRECATED
1279   Записывает в ProfileInstance.LinearDrive.PositionTarget значение LinearPositionTarget_DEPRECATED
1280   Записывает в ProfileInstance.LinearDrive.VelocityTarget значение LinearVelocityTarget_DEPRECATED
1283   Записывает в ProfileInstance.LinearDrive.XDrive.Stiffness значение LinearDriveSpring_DEPRECATED
1284   Записывает в ProfileInstance.LinearDrive.YDrive.Stiffness значение LinearDriveSpring_DEPRECATED
1285   Записывает в ProfileInstance.LinearDrive.ZDrive.Stiffness значение LinearDriveSpring_DEPRECATED
1286   Записывает в ProfileInstance.LinearDrive.XDrive.Damping значение LinearDriveDamping_DEPRECATED
1287   Записывает в ProfileInstance.LinearDrive.YDrive.Damping значение LinearDriveDamping_DEPRECATED
1288   Записывает в ProfileInstance.LinearDrive.ZDrive.Damping значение LinearDriveDamping_DEPRECATED
1289   Записывает в ProfileInstance.LinearDrive.XDrive.MaxForce значение LinearDriveForceLimit_DEPRECATED
1290   Записывает в ProfileInstance.LinearDrive.YDrive.MaxForce значение LinearDriveForceLimit_DEPRECATED
1291   Записывает в ProfileInstance.LinearDrive.ZDrive.MaxForce значение LinearDriveForceLimit_DEPRECATED
1295   Записывает в ProfileInstance.AngularDrive.SwingDrive.bEnablePositionDrive значение bEnableSwingDrive_DEPRECATED && bAngularOrientationDrive_DEPRECATED
1296   Записывает в ProfileInstance.AngularDrive.SwingDrive.bEnableVelocityDrive значение bEnableSwingDrive_DEPRECATED && bAngularVelocityDrive_DEPRECATED
1297   Записывает в ProfileInstance.AngularDrive.TwistDrive.bEnablePositionDrive значение bEnableTwistDrive_DEPRECATED && bAngularOrientationDrive_DEPRECATED
1298   Записывает в ProfileInstance.AngularDrive.TwistDrive.bEnableVelocityDrive значение bEnableTwistDrive_DEPRECATED && bAngularVelocityDrive_DEPRECATED
1299   Записывает в ProfileInstance.AngularDrive.SlerpDrive.bEnablePositionDrive значение bAngularOrientationDrive_DEPRECATED
1300   Записывает в ProfileInstance.AngularDrive.SlerpDrive.bEnableVelocityDrive значение bAngularVelocityDrive_DEPRECATED
1302   Записывает в ProfileInstance.AngularDrive.AngularDriveMode значение AngularDriveMode_DEPRECATED
1303   Записывает в ProfileInstance.AngularDrive.OrientationTarget значение AngularOrientationTarget_DEPRECATED
1304   Записывает в ProfileInstance.AngularDrive.AngularVelocityTarget значение AngularVelocityTarget_DEPRECATED
1307   Записывает в ProfileInstance.AngularDrive.SwingDrive.Stiffness значение AngularDriveSpring_DEPRECATED
1308   Записывает в ProfileInstance.AngularDrive.TwistDrive.Stiffness значение AngularDriveSpring_DEPRECATED
1309   Записывает в ProfileInstance.AngularDrive.SlerpDrive.Stiffness значение AngularDriveSpring_DEPRECATED
1310   Записывает в ProfileInstance.AngularDrive.SwingDrive.Damping значение AngularDriveDamping_DEPRECATED
1311   Записывает в ProfileInstance.AngularDrive.TwistDrive.Damping значение AngularDriveDamping_DEPRECATED
1312   Записывает в ProfileInstance.AngularDrive.SlerpDrive.Damping значение AngularDriveDamping_DEPRECATED
1313   Записывает в ProfileInstance.AngularDrive.SwingDrive.MaxForce значение AngularDriveForceLimit_DEPRECATED
1314   Записывает в ProfileInstance.AngularDrive.TwistDrive.MaxForce значение AngularDriveForceLimit_DEPRECATED
1315   Записывает в ProfileInstance.AngularDrive.SlerpDrive.MaxForce значение AngularDriveForceLimit_DEPRECATED
1319 Если (Ar.IsLoading() && Ar.CustomVer(FAnimPhysObjectVersion::GUID) < FAnimPhysObjectVersion::TuneSoftLimitStiffnessAndDamping)
1322   Если (ProfileInstance.LinearLimit.Stiffness == 0.f && ProfileInstance.LinearLimit.Damping == 0.f)
1324     Записывает в ProfileInstance.LinearLimit.bSoftConstraint значение false
1327   Если (ProfileInstance.ConeLimit.Stiffness == 0.f && ProfileInstance.ConeLimit.Damping == 0.f)
1329     Записывает в ProfileInstance.ConeLimit.bSoftConstraint значение false
1332   Если (ProfileInstance.TwistLimit.Stiffness == 0.f && ProfileInstance.TwistLimit.Damping == 0.f)
1334     Записывает в ProfileInstance.TwistLimit.bSoftConstraint значение false
1338   Если (CVarConstraintAngularStiffnessScale.GetValueOnAnyThread() > 0.f)
1340     Обновляет ProfileInstance.LinearLimit.Stiffness операцией *= с CVarConstraintAngularStiffnessScale.GetValueOnAnyThread() / CVarConstraintLinearStiffnessScale.GetValueOnAnyThread()
1343   Если (CVarConstraintAngularDampingScale.GetValueOnAnyThread() > 0.f)
1345     Обновляет ProfileInstance.LinearLimit.Damping операцией *= с CVarConstraintAngularDampingScale.GetValueOnAnyThread() / CVarConstraintLinearDampingScale.GetValueOnAnyThread()
```

<a id="sym-1344496"></a>

## FConstraintInstance::Free

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1352 · function

```
void FConstraintInstance::Free(FConstraintInstance * Ptr)
```

AST · строки 1352–1356

```
1354 Вызывает Ptr->~FConstraintInstance()
1355 Вызывает FMemory::Free(Ptr)
```

<a id="sym-1344497"></a>

## FConstraintInstance::Alloc

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1357 · function

```
FConstraintInstance * FConstraintInstance::Alloc()
```

AST · строки 1357–1362

```
1359 Объявляет — void* Memory = FMemory::Malloc(sizeof(FConstraintInstance));
1360 Вызывает FMemory::Memzero(Memory, sizeof(FConstraintInstance))
1361 Возвращает new (Memory)FConstraintInstance()
```

<a id="sym-1344498"></a>

## FConstraintInstance::GetProjectionParams

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1364 · function

```
void FConstraintInstance::GetProjectionParams(float & ProjectionLinearAlpha,float & ProjectionAngularAlpha,float & ProjectionLinearTolerance,float & ProjectionAngularTolerance) const
```

AST · строки 1364–1370

```
1366 Записывает в ProjectionLinearAlpha значение ProfileInstance.ProjectionLinearAlpha
1367 Записывает в ProjectionAngularAlpha значение ProfileInstance.ProjectionAngularAlpha
1368 Записывает в ProjectionLinearTolerance значение ProfileInstance.ProjectionLinearTolerance
1369 Записывает в ProjectionAngularTolerance значение ProfileInstance.ProjectionAngularTolerance
```

<a id="sym-1344499"></a>

## FConstraintInstance::SetProjectionParams

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1372 · function

```
void FConstraintInstance::SetProjectionParams(bool bEnableProjection,float ProjectionLinearAlpha,float ProjectionAngularAlpha,float ProjectionLinearTolerance,float ProjectionAngularTolerance)
```

AST · строки 1372–1388

```
1374 Записывает в ProfileInstance.bEnableProjection значение bEnableProjection
1375 Записывает в ProfileInstance.ProjectionLinearAlpha значение ProjectionLinearAlpha
1376 Записывает в ProfileInstance.ProjectionAngularAlpha значение ProjectionAngularAlpha
1377 Записывает в ProfileInstance.ProjectionLinearTolerance значение ProjectionLinearTolerance
1378 Записывает в ProfileInstance.ProjectionAngularTolerance значение ProjectionAngularTolerance
1380 Вызывает FPhysicsCommand::ExecuteWrite(ConstraintHandle, [&](const FPhysicsConstraintHandle& Constraint) { const float LinearAlpha = bEnableProjection ? ProjectionLinearAlpha : 0.0f; const float AngularAlpha = bEnableProjection ? ProjectionAngularAlpha : 0.0f; const float TeleportDistance = bEnableProjection ? ProjectionLinearTolerance : -1.0f; const float TeleportAngle = bEnableProjection ? ProjectionAngularTolerance : -1.0f; FPhysicsInterface::SetProjectionEnabled_AssumesLocked(Constraint, bEnableProjection, LinearAlpha, AngularAlpha, TeleportDistance, TeleportAngle); })
```

<a id="sym-1344500"></a>

## FConstraintInstance::SetProjectionParams::__anon0035eb5a2102

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1381 · function

```
FConstraintInstance::SetProjectionParams::__anon0035eb5a2102(const FPhysicsConstraintHandle& Constraint)
```

Лямбда AST · строки 1381–1387

```
1380 Захват лямбды — [&]
1382 Объявляет — const float LinearAlpha = bEnableProjection ? ProjectionLinearAlpha : 0.0f;
1383 Объявляет — const float AngularAlpha = bEnableProjection ? ProjectionAngularAlpha : 0.0f;
1384 Объявляет — const float TeleportDistance = bEnableProjection ? ProjectionLinearTolerance : -1.0f;
1385 Объявляет — const float TeleportAngle = bEnableProjection ? ProjectionAngularTolerance : -1.0f;
1386 Вызывает FPhysicsInterface::SetProjectionEnabled_AssumesLocked(Constraint, bEnableProjection, LinearAlpha, AngularAlpha, TeleportDistance, TeleportAngle)
```

<a id="sym-1344501"></a>

## FConstraintInstance::GetShockPropagationAlpha

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1390 · function

```
float FConstraintInstance::GetShockPropagationAlpha() const
```

AST · строки 1390–1393

```
1392 Возвращает ProfileInstance.ShockPropagationAlpha
```

<a id="sym-1344502"></a>

## FConstraintInstance::SetShockPropagationParams

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1395 · function

```
void FConstraintInstance::SetShockPropagationParams(bool bEnableShockPropagation,float ShockPropagationAlpha)
```

AST · строки 1395–1403

```
1397 Записывает в ProfileInstance.bEnableShockPropagation значение bEnableShockPropagation
1398 Записывает в ProfileInstance.ShockPropagationAlpha значение ShockPropagationAlpha
1399 Вызывает FPhysicsCommand::ExecuteWrite(ConstraintHandle, [&](const FPhysicsConstraintHandle& Constraint) { FPhysicsInterface::SetShockPropagationEnabled_AssumesLocked(Constraint, bEnableShockPropagation, ShockPropagationAlpha); })
```

<a id="sym-1344503"></a>

## FConstraintInstance::SetShockPropagationParams::__anon0035eb5a2202

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1400 · function

```
FConstraintInstance::SetShockPropagationParams::__anon0035eb5a2202(const FPhysicsConstraintHandle& Constraint)
```

Лямбда AST · строки 1400–1402

```
1399 Захват лямбды — [&]
1401 Вызывает FPhysicsInterface::SetShockPropagationEnabled_AssumesLocked(Constraint, bEnableShockPropagation, ShockPropagationAlpha)
```

<a id="sym-1344504"></a>

## FConstraintInstance::EnableProjection

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1405 · function

```
void FConstraintInstance::EnableProjection()
```

Передаёт управление SetProjectionParams с аргументами true, ProfileInstance.ProjectionLinearAlpha, ProfileInstance.ProjectionAngularAlpha, ProfileInstance.ProjectionLinearTolerance, ProfileInstance.ProjectionAngularTolerance. Сам вызов записан как отдельная инструкция.

AST · строки 1405–1408

```
1407 Вызывает SetProjectionParams(true, ProfileInstance.ProjectionLinearAlpha, ProfileInstance.ProjectionAngularAlpha, ProfileInstance.ProjectionLinearTolerance, ProfileInstance.ProjectionAngularTolerance)
```

<a id="sym-1344505"></a>

## FConstraintInstance::DisableProjection

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1410 · function

```
void FConstraintInstance::DisableProjection()
```

Передаёт управление SetProjectionParams с аргументами false, ProfileInstance.ProjectionLinearAlpha, ProfileInstance.ProjectionAngularAlpha, ProfileInstance.ProjectionLinearTolerance, ProfileInstance.ProjectionAngularTolerance. Сам вызов записан как отдельная инструкция.

AST · строки 1410–1413

```
1412 Вызывает SetProjectionParams(false, ProfileInstance.ProjectionLinearAlpha, ProfileInstance.ProjectionAngularAlpha, ProfileInstance.ProjectionLinearTolerance, ProfileInstance.ProjectionAngularTolerance)
```

<a id="sym-1344506"></a>

## FConstraintInstance::EnableParentDominates

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1415 · function

```
void FConstraintInstance::EnableParentDominates()
```

Передаёт управление SetParentDominates с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 1415–1418

```
1417 Вызывает SetParentDominates(true)
```

<a id="sym-1344507"></a>

## FConstraintInstance::DisableParentDominates

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1420 · function

```
void FConstraintInstance::DisableParentDominates()
```

Передаёт управление SetParentDominates с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 1420–1423

```
1422 Вызывает SetParentDominates(false)
```

<a id="sym-1344508"></a>

## FConstraintInstance::SetParentDominates

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1425 · function

```
void FConstraintInstance::SetParentDominates(bool bParentDominates)
```

AST · строки 1425–1433

```
1427 Записывает в ProfileInstance.bParentDominates значение bParentDominates
1429 Вызывает FPhysicsCommand::ExecuteWrite(ConstraintHandle, [this, bParentDominates](const FPhysicsConstraintHandle& Constraint) { FPhysicsInterface::SetParentDominates_AssumesLocked(Constraint, bParentDominates); })
```

<a id="sym-1344509"></a>

## FConstraintInstance::SetParentDominates::__anon0035eb5a2302

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1430 · function

```
FConstraintInstance::SetParentDominates::__anon0035eb5a2302(const FPhysicsConstraintHandle& Constraint)
```

Лямбда AST · строки 1430–1432

```
1429 Захват лямбды — [this, bParentDominates]
1431 Вызывает FPhysicsInterface::SetParentDominates_AssumesLocked(Constraint, bParentDominates)
```

<a id="sym-1344510"></a>

## FConstraintInstance::EnableMassConditioning

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1435 · function

```
void FConstraintInstance::EnableMassConditioning()
```

AST · строки 1435–1442

```
1437 Записывает в ProfileInstance.bEnableMassConditioning значение true
1438 Вызывает FPhysicsCommand::ExecuteWrite(ConstraintHandle, [&](const FPhysicsConstraintHandle& Constraint) { FPhysicsInterface::SetMassConditioningEnabled_AssumesLocked(Constraint, true); })
```

<a id="sym-1344511"></a>

## FConstraintInstance::EnableMassConditioning::__anon0035eb5a2402

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1439 · function

```
FConstraintInstance::EnableMassConditioning::__anon0035eb5a2402(const FPhysicsConstraintHandle& Constraint)
```

Лямбда AST · строки 1439–1441

```
1438 Захват лямбды — [&]
1440 Вызывает FPhysicsInterface::SetMassConditioningEnabled_AssumesLocked(Constraint, true)
```

<a id="sym-1344512"></a>

## FConstraintInstance::DisableMassConditioning

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1444 · function

```
void FConstraintInstance::DisableMassConditioning()
```

AST · строки 1444–1451

```
1446 Записывает в ProfileInstance.bEnableMassConditioning значение false
1447 Вызывает FPhysicsCommand::ExecuteWrite(ConstraintHandle, [&](const FPhysicsConstraintHandle& Constraint) { FPhysicsInterface::SetMassConditioningEnabled_AssumesLocked(Constraint, false); })
```

<a id="sym-1344513"></a>

## FConstraintInstance::DisableMassConditioning::__anon0035eb5a2502

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1448 · function

```
FConstraintInstance::DisableMassConditioning::__anon0035eb5a2502(const FPhysicsConstraintHandle& Constraint)
```

Лямбда AST · строки 1448–1450

```
1447 Захват лямбды — [&]
1449 Вызывает FPhysicsInterface::SetMassConditioningEnabled_AssumesLocked(Constraint, false)
```

<a id="sym-1344514"></a>

## FConstraintInstanceAccessor::Get

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1453 · function

```
FConstraintInstance * FConstraintInstanceAccessor::Get() const
```

AST · строки 1453–1473

```
1455 Если (Owner.IsValid())
1457   Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(Owner.Get()))
1459     Возвращает SkeletalMeshComponent->GetConstraintInstanceByIndex(Index)
1461   Если (UPhysicsConstraintComponent* PhysicsConstraintComponent = Cast<UPhysicsConstraintComponent>(Owner.Get()))
1463     Возвращает &(PhysicsConstraintComponent->ConstraintInstance)
1465   Ветка препроцессора — #if WITH_EDITOR
1466     Если (UPhysicsAsset* PhysicsAsset = Cast<UPhysicsAsset>(Owner.Get()))
1468       Возвращает PhysicsAsset->GetConstraintInstanceByIndex(Index)
1472 Возвращает nullptr
```

<a id="sym-1344515"></a>

## FConstraintInstanceAccessor::Modify

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1475 · function

```
void FConstraintInstanceAccessor::Modify()
```

AST · строки 1475–1481

```
1477 Если (Owner.IsValid())
1479   Вызывает Owner->Modify()
```

<a id="sym-1344516"></a>

## DecomposeSwingTwist

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1487 · function

```
void DecomposeSwingTwist(const FQuat & InRot,FQuat & OutSwing,FQuat & OutTwist)
```

AST · строки 1487–1500

```
1489 Если (FMath::Square(InRot.X) > 1e-12)
1491   Записывает в OutTwist значение FQuat(InRot.X, 0.0, 0.0, InRot.W)
1492   Вызывает OutTwist.Normalize()
1494 Иначе
1496   Записывает в OutTwist значение FQuat::Identity
1498 Записывает в OutSwing значение InRot * OutTwist.Inverse()
1499 Вызывает OutSwing.Normalize()
```

<a id="sym-1344517"></a>

## ClampSwingLinear

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1505 · function

```
bool ClampSwingLinear(FQuat & RotSwing,double Swing1Limit,double Swing2Limit)
```

AST · строки 1505–1531

```
1507 Если (RotSwing.W >= 1.0 - 1e-6)
1509   Возвращает false
1512 Объявляет — FVector SwingAxis;
1513 Объявляет — double SwingAngle;
1514 Вызывает RotSwing.ToAxisAndAngle(SwingAxis, SwingAngle)
1516 Объявляет — const double EffSwing1 = SwingAngle * SwingAxis.Z;
1517 Объявляет — const double EffSwing2 = SwingAngle * SwingAxis.Y;
1519 Если (FMath::Abs(EffSwing1) <= Swing1Limit && FMath::Abs(EffSwing2) <= Swing2Limit)
1521   Возвращает false
1524 Объявляет — const double S1_Clamped = FMath::Clamp(EffSwing1, -Swing1Limit, Swing1Limit);
1525 Объявляет — const double S2_Clamped = FMath::Clamp(EffSwing2, -Swing2Limit, Swing2Limit);
1526 Объявляет — const double NewAngle = FMath::Sqrt(FMath::Square(S1_Clamped) + FMath::Square(S2_Clamped));
1527 Записывает в RotSwing значение NewAngle > 1e-6 ? FQuat(FVector(0.0, S2_Clamped / NewAngle, S1_Clamped / NewAngle), NewAngle) : FQuat::Identity
1530 Возвращает true
```

<a id="sym-1344518"></a>

## ClampSwingExact

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1537 · function

```
bool ClampSwingExact(FQuat & RotSwing,double Swing1Limit,double Swing2Limit)
```

AST · строки 1537–1557

```
1539 Объявляет — const double EffSwing1 = 4.0 * FMath::Atan2(RotSwing.Z, 1.0 + RotSwing.W);
1540 Объявляет — const double EffSwing2 = 4.0 * FMath::Atan2(RotSwing.Y, 1.0 + RotSwing.W);
1542 Если (FMath::Abs(EffSwing1) <= Swing1Limit && FMath::Abs(EffSwing2) <= Swing2Limit)
1544   Возвращает false
1547 Объявляет — const double S1_Clamped = FMath::Clamp(EffSwing1, -Swing1Limit, Swing1Limit);
1548 Объявляет — const double S2_Clamped = FMath::Clamp(EffSwing2, -Swing2Limit, Swing2Limit);
1549 Объявляет — const double t1 = FMath::Tan(S1_Clamped * 0.25);
1550 Объявляет — const double t2 = FMath::Tan(S2_Clamped * 0.25);
1551 Объявляет — const double T = t1 * t1 + t2 * t2;
1552 Объявляет — const double W_New = (1.0 - T) / (1.0 + T);
1553 Объявляет — const double Scale = 1.0 + W_New;
1554 Записывает в RotSwing значение FQuat(0.0, t2 * Scale, t1 * Scale, W_New)
1555 Вызывает RotSwing.Normalize()
1556 Возвращает true
```

<a id="sym-1344519"></a>

## FConstraintInstance::ClampDriveTargetToLimits

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1559 · function

```
FQuat FConstraintInstance::ClampDriveTargetToLimits(const FQuat & TargetRelRot,bool bExactSwingClamp) const
```

AST · строки 1559–1623

```
1561 Объявляет — using namespace Chaos;
1563 Объявляет — const bool bTwistLimited = GetAngularTwistMotion() == EAngularConstraintMotion::ACM_Limited;
1564 Объявляет — const bool bSwing1Limited = GetAngularSwing1Motion() == EAngularConstraintMotion::ACM_Limited;
1565 Объявляет — const bool bSwing2Limited = GetAngularSwing2Motion() == EAngularConstraintMotion::ACM_Limited;
1567 Если (!bTwistLimited && !bSwing1Limited && !bSwing2Limited)
1569   Возвращает TargetRelRot
1582 Объявляет — const FQuat Rot_ChildFrame = GetRefFrame(EConstraintFrame::Frame1).GetRotation();
1583 Объявляет — const FQuat Rot_ParentFrame = GetRefFrame(EConstraintFrame::Frame2).GetRotation();
1584 Объявляет — FQuat Rot_ChildRelParent = Rot_ParentFrame.Inverse() * TargetRelRot * Rot_ChildFrame;
1585 Вызывает Rot_ChildRelParent.Normalize()
1587 Объявляет — FQuat RotSwing_ChildRelParent, RotTwist_ChildRelParent;
1588 Вызывает DecomposeSwingTwist(Rot_ChildRelParent, RotSwing_ChildRelParent, RotTwist_ChildRelParent)
1590 Объявляет — bool bClamped = false;
1592 Если (bTwistLimited)
1594   Объявляет — const double TwistLimitRad = FMath::DegreesToRadians((double)GetAngularTwistLimit());
1595   Объявляет — const double TwistAngle = (double)FPBDJointUtilities::GetTwistAngle(FRotation3(RotTwist_ChildRelParent));
1596   Если (FMath::Abs(TwistAngle) > TwistLimitRad)
1598     Записывает в RotTwist_ChildRelParent значение FQuat(FVector::XAxisVector, FMath::Clamp(TwistAngle, -TwistLimitRad, TwistLimitRad))
1599     Записывает в bClamped значение true
1603 Если (bSwing1Limited || bSwing2Limited)
1605   Объявляет — const double Swing1Limit = bSwing1Limited ? FMath::DegreesToRadians((double)GetAngularSwing1Limit()) : (double)UE_BIG_NUMBER;
1607   Объявляет — const double Swing2Limit = bSwing2Limited ? FMath::DegreesToRadians((double)GetAngularSwing2Limit()) : (double)UE_BIG_NUMBER;
1610   Обновляет bClamped операцией |= с bExactSwingClamp ? ClampSwingExact(RotSwing_ChildRelParent, Swing1Limit, Swing2Limit) : ClampSwingLinear(RotSwing_ChildRelParent, Swing1Limit, Swing2Limit)
1615 Если (!bClamped)
1617   Возвращает TargetRelRot
1620 Объявляет — FQuat RotClamped_ChildRelParent = RotSwing_ChildRelParent * RotTwist_ChildRelParent;
1621 Вызывает RotClamped_ChildRelParent.Normalize()
1622 Возвращает Rot_ParentFrame * RotClamped_ChildRelParent * Rot_ChildFrame.Inverse()
```

<a id="sym-1344520"></a>

## FConstraintInstance::WidenLimitsForDriveTarget

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1625 · function

```
bool FConstraintInstance::WidenLimitsForDriveTarget(const FQuat & TargetRelRot,const FConstraintInstance & DefaultConstraint,float WidenMarginDegrees)
```

AST · строки 1625–1721

```
1630 Объявляет — using namespace Chaos;
1632 Объявляет — const bool bTwistLimited = DefaultConstraint.GetAngularTwistMotion() == EAngularConstraintMotion::ACM_Limited;
1633 Объявляет — const bool bSwing1Limited = DefaultConstraint.GetAngularSwing1Motion() == EAngularConstraintMotion::ACM_Limited;
1634 Объявляет — const bool bSwing2Limited = DefaultConstraint.GetAngularSwing2Motion() == EAngularConstraintMotion::ACM_Limited;
1636 Если (!bTwistLimited && !bSwing1Limited && !bSwing2Limited)
1638   Возвращает false
1642 Объявляет — const FQuat Rot_ChildFrame = GetRefFrame(EConstraintFrame::Frame1).GetRotation();
1643 Объявляет — const FQuat Rot_ParentFrame = GetRefFrame(EConstraintFrame::Frame2).GetRotation();
1644 Объявляет — FQuat Rot_ChildRelParent = Rot_ParentFrame.Inverse() * TargetRelRot * Rot_ChildFrame;
1645 Вызывает Rot_ChildRelParent.Normalize()
1647 Объявляет — FQuat RotSwing, RotTwist;
1648 Вызывает DecomposeSwingTwist(Rot_ChildRelParent, RotSwing, RotTwist)
1650 Если (RotSwing.W < 0.0f)
1652   Записывает в RotSwing значение FQuat(-RotSwing.X, -RotSwing.Y, -RotSwing.Z, -RotSwing.W)
1662 Объявляет — bool bWidened = false;
1664 Если (bTwistLimited)
1666   Объявляет — const float DefaultDeg = DefaultConstraint.GetAngularTwistLimit();
1667   Объявляет — const float TwistAngleDeg = FMath::Abs(FMath::RadiansToDegrees((float)FPBDJointUtilities::GetTwistAngle(FRotation3(RotTwist))));
1669   Объявляет — const float NeededDeg = TwistAngleDeg > DefaultDeg ? TwistAngleDeg + WidenMarginDegrees : DefaultDeg;
1671   Если (NeededDeg > DefaultDeg)
1673     Записывает в bWidened значение true
1675   Если (!FMath::IsNearlyEqual(GetAngularTwistLimit(), NeededDeg, 0.01f))
1677     Вызывает SetAngularTwistLimit(EAngularConstraintMotion::ACM_Limited, NeededDeg)
1681 Если (bSwing1Limited || bSwing2Limited)
1684   Объявляет — const float Swing1AngleDeg = FMath::Abs(FMath::RadiansToDegrees((float)(4.0 * FMath::Atan2((double)RotSwing.Z, 1.0 + (double)RotSwing.W))));
1686   Объявляет — const float Swing2AngleDeg = FMath::Abs(FMath::RadiansToDegrees((float)(4.0 * FMath::Atan2((double)RotSwing.Y, 1.0 + (double)RotSwing.W))));
1689   Если (bSwing1Limited)
1691     Объявляет — const float DefaultDeg = DefaultConstraint.GetAngularSwing1Limit();
1692     Объявляет — const float NeededDeg = Swing1AngleDeg > DefaultDeg ? Swing1AngleDeg + WidenMarginDegrees : DefaultDeg;
1694     Если (NeededDeg > DefaultDeg)
1696       Записывает в bWidened значение true
1698     Если (!FMath::IsNearlyEqual(GetAngularSwing1Limit(), NeededDeg, 0.01f))
1700       Вызывает SetAngularSwing1Limit(EAngularConstraintMotion::ACM_Limited, NeededDeg)
1704   Если (bSwing2Limited)
1706     Объявляет — const float DefaultDeg = DefaultConstraint.GetAngularSwing2Limit();
1707     Объявляет — const float NeededDeg = Swing2AngleDeg > DefaultDeg ? Swing2AngleDeg + WidenMarginDegrees : DefaultDeg;
1709     Если (NeededDeg > DefaultDeg)
1711       Записывает в bWidened значение true
1713     Если (!FMath::IsNearlyEqual(GetAngularSwing2Limit(), NeededDeg, 0.01f))
1715       Вызывает SetAngularSwing2Limit(EAngularConstraintMotion::ACM_Limited, NeededDeg)
1720 Возвращает bWidened
```

<a id="sym-1344521"></a>

## FConstraintInstance::RestoreAngularLimitsToDefault

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstance.cpp, строка 1723 · function

```
void FConstraintInstance::RestoreAngularLimitsToDefault(const FConstraintInstance & DefaultConstraint)
```

AST · строки 1723–1749

```
1725 Если (DefaultConstraint.GetAngularSwing1Motion() == EAngularConstraintMotion::ACM_Limited)
1727   Объявляет — const float DefaultDeg = DefaultConstraint.GetAngularSwing1Limit();
1728   Если (!FMath::IsNearlyEqual(GetAngularSwing1Limit(), DefaultDeg, 0.01f))
1730     Вызывает SetAngularSwing1Limit(EAngularConstraintMotion::ACM_Limited, DefaultDeg)
1733 Если (DefaultConstraint.GetAngularSwing2Motion() == EAngularConstraintMotion::ACM_Limited)
1735   Объявляет — const float DefaultDeg = DefaultConstraint.GetAngularSwing2Limit();
1736   Если (!FMath::IsNearlyEqual(GetAngularSwing2Limit(), DefaultDeg, 0.01f))
1738     Вызывает SetAngularSwing2Limit(EAngularConstraintMotion::ACM_Limited, DefaultDeg)
1741 Если (DefaultConstraint.GetAngularTwistMotion() == EAngularConstraintMotion::ACM_Limited)
1743   Объявляет — const float DefaultDeg = DefaultConstraint.GetAngularTwistLimit();
1744   Если (!FMath::IsNearlyEqual(GetAngularTwistLimit(), DefaultDeg, 0.01f))
1746     Вызывает SetAngularTwistLimit(EAngularConstraintMotion::ACM_Limited, DefaultDeg)
```

<a id="sym-1344522"></a>

## UConstraintInstanceBlueprintLibrary::GetAttachedBodyNames

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 13 · function

```
void UConstraintInstanceBlueprintLibrary::GetAttachedBodyNames(FConstraintInstanceAccessor & Accessor,FName & ParentBody,FName & ChildBody)
```

AST · строки 13–24

```
19 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
21   Записывает в ParentBody значение ConstraintInstance->GetParentBoneName()
22   Записывает в ChildBody значение ConstraintInstance->GetChildBoneName()
```

<a id="sym-1344523"></a>

## UConstraintInstanceBlueprintLibrary::SetDisableCollision

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 31 · function

```
void UConstraintInstanceBlueprintLibrary::SetDisableCollision(FConstraintInstanceAccessor & Accessor,bool bDisableCollision)
```

AST · строки 31–41

```
36 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
38   Вызывает Accessor.Modify()
39   Вызывает ConstraintInstance->SetDisableCollision(bDisableCollision)
```

<a id="sym-1344524"></a>

## UConstraintInstanceBlueprintLibrary::GetDisableCollsion

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 43 · function

```
bool UConstraintInstanceBlueprintLibrary::GetDisableCollsion(FConstraintInstanceAccessor & Accessor)
```

AST · строки 43–50

```
45 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
47   Возвращает ConstraintInstance->IsCollisionDisabled()
49 Возвращает true
```

<a id="sym-1344525"></a>

## UConstraintInstanceBlueprintLibrary::SetProjectionParams

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 52 · function

```
void UConstraintInstanceBlueprintLibrary::SetProjectionParams(FConstraintInstanceAccessor & Accessor,bool bEnableProjection,float ProjectionLinearAlpha,float ProjectionAngularAlpha)
```

AST · строки 52–68

```
60 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
62   Объявляет — const float ProjectionLinearTolerance = ConstraintInstance->ProfileInstance.ProjectionLinearTolerance;
63   Объявляет — const float ProjectionAngularTolerance = ConstraintInstance->ProfileInstance.ProjectionAngularTolerance;
65   Вызывает Accessor.Modify()
66   Вызывает ConstraintInstance->SetProjectionParams(bEnableProjection, ProjectionLinearAlpha, ProjectionAngularAlpha, ProjectionLinearTolerance, ProjectionAngularTolerance)
```

<a id="sym-1344526"></a>

## UConstraintInstanceBlueprintLibrary::GetProjectionParams

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 70 · function

```
void UConstraintInstanceBlueprintLibrary::GetProjectionParams(FConstraintInstanceAccessor & Accessor,bool & bEnableProjection,float & ProjectionLinearAlpha,float & ProjectionAngularAlpha)
```

AST · строки 70–91

```
78 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
80   Записывает в bEnableProjection значение ConstraintInstance->IsProjectionEnabled()
81   Объявляет — float ProjectionLinearTolerance = 0;
82   Объявляет — float ProjectionAngularTolerance = 0;
83   Вызывает ConstraintInstance->GetProjectionParams(ProjectionLinearAlpha, ProjectionAngularAlpha, ProjectionLinearTolerance, ProjectionAngularTolerance)
85 Иначе
87   Записывает в bEnableProjection значение false
88   Записывает в ProjectionLinearAlpha значение 0.0f
89   Записывает в ProjectionAngularAlpha значение 0.0f
```

<a id="sym-1344527"></a>

## UConstraintInstanceBlueprintLibrary::SetParentDominates

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 93 · function

```
void UConstraintInstanceBlueprintLibrary::SetParentDominates(FConstraintInstanceAccessor & Accessor,bool bParentDominates)
```

AST · строки 93–111

```
98 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
100   Вызывает Accessor.Modify()
102   Если (bParentDominates)
104     Вызывает ConstraintInstance->EnableParentDominates()
106   Иначе
108     Вызывает ConstraintInstance->DisableParentDominates()
```

<a id="sym-1344528"></a>

## UConstraintInstanceBlueprintLibrary::GetParentDominates

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 113 · function

```
bool UConstraintInstanceBlueprintLibrary::GetParentDominates(FConstraintInstanceAccessor & Accessor)
```

AST · строки 113–120

```
115 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
117   Возвращает ConstraintInstance->IsParentDominatesEnabled()
119 Возвращает false
```

<a id="sym-1344529"></a>

## UConstraintInstanceBlueprintLibrary::SetMassConditioningEnabled

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 123 · function

```
void UConstraintInstanceBlueprintLibrary::SetMassConditioningEnabled(FConstraintInstanceAccessor & Accessor,bool bEnableMassConditioning)
```

AST · строки 123–141

```
128 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
130   Вызывает Accessor.Modify()
132   Если (bEnableMassConditioning)
134     Вызывает ConstraintInstance->EnableMassConditioning()
136   Иначе
138     Вызывает ConstraintInstance->DisableMassConditioning()
```

<a id="sym-1344530"></a>

## UConstraintInstanceBlueprintLibrary::GetMassConditioningEnabled

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 143 · function

```
bool UConstraintInstanceBlueprintLibrary::GetMassConditioningEnabled(FConstraintInstanceAccessor & Accessor)
```

AST · строки 143–150

```
145 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
147   Возвращает ConstraintInstance->IsMassConditioningEnabled()
149 Возвращает false
```

<a id="sym-1344531"></a>

## UConstraintInstanceBlueprintLibrary::SetLinearLimits

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 158 · function

```
void UConstraintInstanceBlueprintLibrary::SetLinearLimits(FConstraintInstanceAccessor & Accessor,TEnumAsByte<ELinearConstraintMotion> XMotion,TEnumAsByte<ELinearConstraintMotion> YMotion,TEnumAsByte<ELinearConstraintMotion> ZMotion,float Limit)
```

AST · строки 158–171

```
166 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
168   Вызывает Accessor.Modify()
169   Вызывает ConstraintInstance->SetLinearLimits(XMotion, YMotion, ZMotion, Limit)
```

<a id="sym-1344532"></a>

## UConstraintInstanceBlueprintLibrary::GetLinearLimits

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 173 · function

```
void UConstraintInstanceBlueprintLibrary::GetLinearLimits(FConstraintInstanceAccessor & Accessor,TEnumAsByte<ELinearConstraintMotion> & XMotion,TEnumAsByte<ELinearConstraintMotion> & YMotion,TEnumAsByte<ELinearConstraintMotion> & ZMotion,float & Limit)
```

AST · строки 173–195

```
181 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
183   Записывает в XMotion значение ConstraintInstance->GetLinearXMotion()
184   Записывает в YMotion значение ConstraintInstance->GetLinearYMotion()
185   Записывает в ZMotion значение ConstraintInstance->GetLinearZMotion()
186   Записывает в Limit значение ConstraintInstance->GetLinearLimit()
188 Иначе
190   Записывает в XMotion значение ELinearConstraintMotion::LCM_Free
191   Записывает в YMotion значение ELinearConstraintMotion::LCM_Free
192   Записывает в ZMotion значение ELinearConstraintMotion::LCM_Free
193   Записывает в Limit значение 0.f
```

<a id="sym-1344533"></a>

## UConstraintInstanceBlueprintLibrary::SetLinearSoftLimitParams

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 197 · function

```
void UConstraintInstanceBlueprintLibrary::SetLinearSoftLimitParams(FConstraintInstanceAccessor & Accessor,bool bSoftLinearLimit,float LinearLimitStiffness,float LinearLimitDamping,float LinearLimitRestitution,float LinearLimitContactDistance)
```

AST · строки 197–211

```
206 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
208   Вызывает Accessor.Modify()
209   Вызывает ConstraintInstance->SetSoftLinearLimitParams(bSoftLinearLimit, LinearLimitStiffness, LinearLimitDamping, LinearLimitRestitution, LinearLimitContactDistance)
```

<a id="sym-1344534"></a>

## UConstraintInstanceBlueprintLibrary::GetLinearSoftLimitParams

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 213 · function

```
void UConstraintInstanceBlueprintLibrary::GetLinearSoftLimitParams(FConstraintInstanceAccessor & Accessor,bool & bSoftLinearLimit,float & LinearLimitStiffness,float & LinearLimitDamping,float & LinearLimitRestitution,float & LinearLimitContactDistance)
```

AST · строки 213–239

```
222 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
224   Записывает в bSoftLinearLimit значение ConstraintInstance->GetIsSoftLinearLimit()
225   Записывает в LinearLimitStiffness значение ConstraintInstance->GetSoftLinearLimitStiffness()
226   Записывает в LinearLimitDamping значение ConstraintInstance->GetSoftLinearLimitDamping()
227   Записывает в LinearLimitRestitution значение ConstraintInstance->GetSoftLinearLimitRestitution()
228   Записывает в LinearLimitContactDistance значение ConstraintInstance->GetSoftLinearLimitContactDistance()
230 Иначе
232   Записывает в bSoftLinearLimit значение false
233   Записывает в LinearLimitStiffness значение 0.
234   Записывает в LinearLimitDamping значение 0.
235   Записывает в LinearLimitRestitution значение 0.
236   Записывает в LinearLimitContactDistance значение 0.
```

<a id="sym-1344535"></a>

## UConstraintInstanceBlueprintLibrary::SetLinearBreakable

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 241 · function

```
void UConstraintInstanceBlueprintLibrary::SetLinearBreakable(FConstraintInstanceAccessor & Accessor,bool bLinearBreakable,float LinearBreakThreshold)
```

AST · строки 241–252

```
247 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
249   Вызывает Accessor.Modify()
250   Вызывает ConstraintInstance->SetLinearBreakable(bLinearBreakable, LinearBreakThreshold)
```

<a id="sym-1344536"></a>

## UConstraintInstanceBlueprintLibrary::GetLinearBreakable

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 254 · function

```
void UConstraintInstanceBlueprintLibrary::GetLinearBreakable(FConstraintInstanceAccessor & Accessor,bool & bLinearBreakable,float & LinearBreakThreshold)
```

AST · строки 254–270

```
260 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
262   Записывает в bLinearBreakable значение ConstraintInstance->IsLinearBreakable()
263   Записывает в LinearBreakThreshold значение ConstraintInstance->GetLinearBreakThreshold()
265 Иначе
267   Записывает в bLinearBreakable значение false
268   Записывает в LinearBreakThreshold значение 0.0f
```

<a id="sym-1344537"></a>

## UConstraintInstanceBlueprintLibrary::SetLinearPlasticity

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 272 · function

```
void UConstraintInstanceBlueprintLibrary::SetLinearPlasticity(FConstraintInstanceAccessor & Accessor,bool bLinearPlasticity,float LinearPlasticityThreshold,TEnumAsByte<EConstraintPlasticityType> PlasticityType)
```

AST · строки 272–284

```
279 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
281   Вызывает Accessor.Modify()
282   Вызывает ConstraintInstance->SetLinearPlasticity(bLinearPlasticity, LinearPlasticityThreshold,PlasticityType)
```

<a id="sym-1344538"></a>

## UConstraintInstanceBlueprintLibrary::GetLinearPlasticity

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 286 · function

```
void UConstraintInstanceBlueprintLibrary::GetLinearPlasticity(FConstraintInstanceAccessor & Accessor,bool & bLinearPlasticity,float & LinearPlasticityThreshold,TEnumAsByte<EConstraintPlasticityType> & PlasticityType)
```

AST · строки 286–305

```
293 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
295   Записывает в bLinearPlasticity значение ConstraintInstance->HasLinearPlasticity()
296   Записывает в LinearPlasticityThreshold значение ConstraintInstance->GetLinearPlasticityThreshold()
297   Записывает в PlasticityType значение ConstraintInstance->GetLinearPlasticityType()
299 Иначе
301   Записывает в bLinearPlasticity значение false
302   Записывает в LinearPlasticityThreshold значение 0.0f
303   Записывает в PlasticityType значение EConstraintPlasticityType::CCPT_Free
```

<a id="sym-1344539"></a>

## UConstraintInstanceBlueprintLibrary::SetContactTransferScale

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 313 · function

```
void UConstraintInstanceBlueprintLibrary::SetContactTransferScale(FConstraintInstanceAccessor & Accessor,float ContactTransferScale)
```

AST · строки 313–323

```
318 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
320   Вызывает Accessor.Modify()
321   Вызывает ConstraintInstance->SetContactTransferScale(ContactTransferScale)
```

<a id="sym-1344540"></a>

## UConstraintInstanceBlueprintLibrary::GetContactTransferScale

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 325 · function

```
void UConstraintInstanceBlueprintLibrary::GetContactTransferScale(FConstraintInstanceAccessor & Accessor,float & ContactTransferScale)
```

AST · строки 325–338

```
330 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
332   Записывает в ContactTransferScale значение ConstraintInstance->GetContactTransferScale()
334 Иначе
336   Записывает в ContactTransferScale значение 0.f
```

<a id="sym-1344541"></a>

## UConstraintInstanceBlueprintLibrary::SetAngularLimits

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 346 · function

```
void UConstraintInstanceBlueprintLibrary::SetAngularLimits(FConstraintInstanceAccessor & Accessor,TEnumAsByte<EAngularConstraintMotion> Swing1MotionType,float Swing1LimitAngle,TEnumAsByte<EAngularConstraintMotion> Swing2MotionType,float Swing2LimitAngle,TEnumAsByte<EAngularConstraintMotion> TwistMotionType,float TwistLimitAngle)
```

AST · строки 346–363

```
356 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
358   Вызывает Accessor.Modify()
359   Вызывает ConstraintInstance->SetAngularSwing1Limit(Swing1MotionType, Swing1LimitAngle)
360   Вызывает ConstraintInstance->SetAngularSwing2Limit(Swing2MotionType, Swing2LimitAngle)
361   Вызывает ConstraintInstance->SetAngularTwistLimit(TwistMotionType, TwistLimitAngle)
```

<a id="sym-1344542"></a>

## UConstraintInstanceBlueprintLibrary::GetAngularLimits

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 365 · function

```
void UConstraintInstanceBlueprintLibrary::GetAngularLimits(FConstraintInstanceAccessor & Accessor,TEnumAsByte<EAngularConstraintMotion> & Swing1MotionType,float & Swing1LimitAngle,TEnumAsByte<EAngularConstraintMotion> & Swing2MotionType,float & Swing2LimitAngle,TEnumAsByte<EAngularConstraintMotion> & TwistMotionType,float & TwistLimitAngle)
```

AST · строки 365–393

```
375 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
377   Записывает в Swing1MotionType значение ConstraintInstance->GetAngularSwing1Motion()
378   Записывает в Swing1LimitAngle значение ConstraintInstance->GetAngularSwing1Limit()
379   Записывает в Swing2MotionType значение ConstraintInstance->GetAngularSwing2Motion()
380   Записывает в Swing2LimitAngle значение ConstraintInstance->GetAngularSwing2Limit()
381   Записывает в TwistMotionType значение ConstraintInstance->GetAngularTwistMotion()
382   Записывает в TwistLimitAngle значение ConstraintInstance->GetAngularTwistLimit()
384 Иначе
386   Записывает в Swing1MotionType значение EAngularConstraintMotion::ACM_Free
387   Записывает в Swing1LimitAngle значение 0.0f
388   Записывает в Swing2MotionType значение EAngularConstraintMotion::ACM_Free
389   Записывает в Swing2LimitAngle значение 0.0f
390   Записывает в TwistMotionType значение EAngularConstraintMotion::ACM_Free
391   Записывает в TwistLimitAngle значение 0.0f
```

<a id="sym-1344543"></a>

## UConstraintInstanceBlueprintLibrary::SetAngularSoftSwingLimitParams

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 395 · function

```
void UConstraintInstanceBlueprintLibrary::SetAngularSoftSwingLimitParams(FConstraintInstanceAccessor & Accessor,bool bSoftSwingLimit,float SwingLimitStiffness,float SwingLimitDamping,float SwingLimitRestitution,float SwingLimitContactDistance)
```

AST · строки 395–409

```
404 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
406   Вызывает Accessor.Modify()
407   Вызывает ConstraintInstance->SetSoftSwingLimitParams(bSoftSwingLimit, SwingLimitStiffness, SwingLimitDamping, SwingLimitRestitution, SwingLimitContactDistance)
```

<a id="sym-1344544"></a>

## UConstraintInstanceBlueprintLibrary::GetAngularSoftSwingLimitParams

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 411 · function

```
void UConstraintInstanceBlueprintLibrary::GetAngularSoftSwingLimitParams(FConstraintInstanceAccessor & Accessor,bool & bSoftSwingLimit,float & SwingLimitStiffness,float & SwingLimitDamping,float & SwingLimitRestitution,float & SwingLimitContactDistance)
```

AST · строки 411–437

```
420 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
422   Записывает в bSoftSwingLimit значение ConstraintInstance->GetIsSoftSwingLimit()
423   Записывает в SwingLimitStiffness значение ConstraintInstance->GetSoftSwingLimitStiffness()
424   Записывает в SwingLimitDamping значение ConstraintInstance->GetSoftSwingLimitDamping()
425   Записывает в SwingLimitRestitution значение ConstraintInstance->GetSoftSwingLimitRestitution()
426   Записывает в SwingLimitContactDistance значение ConstraintInstance->GetSoftSwingLimitContactDistance()
428 Иначе
430   Записывает в bSoftSwingLimit значение false
431   Записывает в SwingLimitStiffness значение 0.
432   Записывает в SwingLimitDamping значение 0.
433   Записывает в SwingLimitRestitution значение 0.
434   Записывает в SwingLimitContactDistance значение 0.
```

<a id="sym-1344545"></a>

## UConstraintInstanceBlueprintLibrary::SetAngularSoftTwistLimitParams

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 439 · function

```
void UConstraintInstanceBlueprintLibrary::SetAngularSoftTwistLimitParams(FConstraintInstanceAccessor & Accessor,bool bSoftTwistLimit,float TwistLimitStiffness,float TwistLimitDamping,float TwistLimitRestitution,float TwistLimitContactDistance)
```

AST · строки 439–453

```
448 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
450   Вызывает Accessor.Modify()
451   Вызывает ConstraintInstance->SetSoftTwistLimitParams(bSoftTwistLimit, TwistLimitStiffness, TwistLimitDamping, TwistLimitRestitution, TwistLimitContactDistance)
```

<a id="sym-1344546"></a>

## UConstraintInstanceBlueprintLibrary::GetAngularSoftTwistLimitParams

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 455 · function

```
void UConstraintInstanceBlueprintLibrary::GetAngularSoftTwistLimitParams(FConstraintInstanceAccessor & Accessor,bool & bSoftTwistLimit,float & TwistLimitStiffness,float & TwistLimitDamping,float & TwistLimitRestitution,float & TwistLimitContactDistance)
```

AST · строки 455–481

```
464 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
466   Записывает в bSoftTwistLimit значение ConstraintInstance->GetIsSoftTwistLimit()
467   Записывает в TwistLimitStiffness значение ConstraintInstance->GetSoftTwistLimitStiffness()
468   Записывает в TwistLimitDamping значение ConstraintInstance->GetSoftTwistLimitDamping()
469   Записывает в TwistLimitRestitution значение ConstraintInstance->GetSoftTwistLimitRestitution()
470   Записывает в TwistLimitContactDistance значение ConstraintInstance->GetSoftTwistLimitContactDistance()
472 Иначе
474   Записывает в bSoftTwistLimit значение false
475   Записывает в TwistLimitStiffness значение 0.
476   Записывает в TwistLimitDamping значение 0.
477   Записывает в TwistLimitRestitution значение 0.
478   Записывает в TwistLimitContactDistance значение 0.
```

<a id="sym-1344547"></a>

## UConstraintInstanceBlueprintLibrary::SetAngularBreakable

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 483 · function

```
void UConstraintInstanceBlueprintLibrary::SetAngularBreakable(FConstraintInstanceAccessor & Accessor,bool bAngularBreakable,float AngularBreakThreshold)
```

AST · строки 483–494

```
489 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
491   Вызывает Accessor.Modify()
492   Вызывает ConstraintInstance->SetAngularBreakable(bAngularBreakable, AngularBreakThreshold)
```

<a id="sym-1344548"></a>

## UConstraintInstanceBlueprintLibrary::GetAngularBreakable

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 496 · function

```
void UConstraintInstanceBlueprintLibrary::GetAngularBreakable(FConstraintInstanceAccessor & Accessor,bool & bAngularBreakable,float & AngularBreakThreshold)
```

AST · строки 496–513

```
502 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
504   Записывает в bAngularBreakable значение ConstraintInstance->IsAngularBreakable()
505   Записывает в AngularBreakThreshold значение ConstraintInstance->GetAngularBreakThreshold()
507 Иначе
509   Записывает в bAngularBreakable значение false
510   Записывает в AngularBreakThreshold значение 0.0f
```

<a id="sym-1344549"></a>

## UConstraintInstanceBlueprintLibrary::SetAngularPlasticity

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 515 · function

```
void UConstraintInstanceBlueprintLibrary::SetAngularPlasticity(FConstraintInstanceAccessor & Accessor,bool bAngularPlasticity,float AngularPlasticityThreshold)
```

AST · строки 515–526

```
521 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
523   Вызывает Accessor.Modify()
524   Вызывает ConstraintInstance->SetAngularPlasticity(bAngularPlasticity, AngularPlasticityThreshold)
```

<a id="sym-1344550"></a>

## UConstraintInstanceBlueprintLibrary::GetAngularPlasticity

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 528 · function

```
void UConstraintInstanceBlueprintLibrary::GetAngularPlasticity(FConstraintInstanceAccessor & Accessor,bool & bAngularPlasticity,float & AngularPlasticityThreshold)
```

AST · строки 528–544

```
534 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
536   Записывает в bAngularPlasticity значение ConstraintInstance->HasAngularPlasticity()
537   Записывает в AngularPlasticityThreshold значение ConstraintInstance->GetAngularPlasticityThreshold()
539 Иначе
541   Записывает в bAngularPlasticity значение false
542   Записывает в AngularPlasticityThreshold значение 0.0f
```

<a id="sym-1344551"></a>

## UConstraintInstanceBlueprintLibrary::SetLinearPositionDrive

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 553 · function

```
void UConstraintInstanceBlueprintLibrary::SetLinearPositionDrive(FConstraintInstanceAccessor & Accessor,bool bEnableDriveX,bool bEnableDriveY,bool bEnableDriveZ)
```

AST · строки 553–565

```
560 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
562   Вызывает Accessor.Modify()
563   Вызывает ConstraintInstance->SetLinearPositionDrive(bEnableDriveX, bEnableDriveY, bEnableDriveZ)
```

<a id="sym-1344552"></a>

## UConstraintInstanceBlueprintLibrary::GetLinearPositionDrive

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 567 · function

```
void UConstraintInstanceBlueprintLibrary::GetLinearPositionDrive(FConstraintInstanceAccessor & Accessor,bool & bEnableDriveX,bool & bEnableDriveY,bool & bEnableDriveZ)
```

AST · строки 567–586

```
574 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
576   Записывает в bEnableDriveX значение ConstraintInstance->IsLinearPositionDriveXEnabled()
577   Записывает в bEnableDriveY значение ConstraintInstance->IsLinearPositionDriveYEnabled()
578   Записывает в bEnableDriveZ значение ConstraintInstance->IsLinearPositionDriveZEnabled()
580 Иначе
582   Записывает в bEnableDriveX значение false
583   Записывает в bEnableDriveY значение false
584   Записывает в bEnableDriveZ значение false
```

<a id="sym-1344553"></a>

## UConstraintInstanceBlueprintLibrary::SetLinearVelocityDrive

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 588 · function

```
void UConstraintInstanceBlueprintLibrary::SetLinearVelocityDrive(FConstraintInstanceAccessor & Accessor,bool bEnableDriveX,bool bEnableDriveY,bool bEnableDriveZ)
```

AST · строки 588–600

```
595 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
597   Вызывает Accessor.Modify()
598   Вызывает ConstraintInstance->SetLinearVelocityDrive(bEnableDriveX, bEnableDriveY, bEnableDriveZ)
```

<a id="sym-1344554"></a>

## UConstraintInstanceBlueprintLibrary::GetLinearVelocityDrive

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 602 · function

```
void UConstraintInstanceBlueprintLibrary::GetLinearVelocityDrive(FConstraintInstanceAccessor & Accessor,bool & bEnableDriveX,bool & bEnableDriveY,bool & bEnableDriveZ)
```

AST · строки 602–621

```
609 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
611   Записывает в bEnableDriveX значение ConstraintInstance->IsLinearVelocityDriveXEnabled()
612   Записывает в bEnableDriveY значение ConstraintInstance->IsLinearVelocityDriveYEnabled()
613   Записывает в bEnableDriveZ значение ConstraintInstance->IsLinearVelocityDriveZEnabled()
615 Иначе
617   Записывает в bEnableDriveX значение false
618   Записывает в bEnableDriveY значение false
619   Записывает в bEnableDriveZ значение false
```

<a id="sym-1344555"></a>

## UConstraintInstanceBlueprintLibrary::SetLinearPositionTarget

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 623 · function

```
void UConstraintInstanceBlueprintLibrary::SetLinearPositionTarget(FConstraintInstanceAccessor & Accessor,const FVector & InPosTarget)
```

AST · строки 623–633

```
628 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
630   Вызывает Accessor.Modify()
631   Вызывает ConstraintInstance->SetLinearPositionTarget(InPosTarget)
```

<a id="sym-1344556"></a>

## UConstraintInstanceBlueprintLibrary::GetLinearPositionTarget

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 635 · function

```
void UConstraintInstanceBlueprintLibrary::GetLinearPositionTarget(FConstraintInstanceAccessor & Accessor,FVector & OutPosTarget)
```

AST · строки 635–648

```
640 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
642   Записывает в OutPosTarget значение ConstraintInstance->GetLinearPositionTarget()
644 Иначе
646   Записывает в OutPosTarget значение FVector::ZeroVector
```

<a id="sym-1344557"></a>

## UConstraintInstanceBlueprintLibrary::SetLinearVelocityTarget

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 651 · function

```
void UConstraintInstanceBlueprintLibrary::SetLinearVelocityTarget(FConstraintInstanceAccessor & Accessor,const FVector & InVelTarget)
```

AST · строки 651–661

```
656 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
658   Вызывает Accessor.Modify()
659   Вызывает ConstraintInstance->SetLinearVelocityTarget(InVelTarget)
```

<a id="sym-1344558"></a>

## UConstraintInstanceBlueprintLibrary::GetLinearVelocityTarget

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 663 · function

```
void UConstraintInstanceBlueprintLibrary::GetLinearVelocityTarget(FConstraintInstanceAccessor & Accessor,FVector & OutVelTarget)
```

AST · строки 663–676

```
668 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
670   Записывает в OutVelTarget значение ConstraintInstance->GetLinearVelocityTarget()
672 Иначе
674   Записывает в OutVelTarget значение FVector::ZeroVector
```

<a id="sym-1344559"></a>

## UConstraintInstanceBlueprintLibrary::SetLinearDriveParams

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 678 · function

```
void UConstraintInstanceBlueprintLibrary::SetLinearDriveParams(FConstraintInstanceAccessor & Accessor,float PositionStrength,float VelocityStrength,float InForceLimit)
```

AST · строки 678–690

```
685 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
687   Вызывает Accessor.Modify()
688   Вызывает ConstraintInstance->SetLinearDriveParams(PositionStrength, VelocityStrength, InForceLimit)
```

<a id="sym-1344560"></a>

## UConstraintInstanceBlueprintLibrary::GetLinearDriveParams

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 692 · function

```
void UConstraintInstanceBlueprintLibrary::GetLinearDriveParams(FConstraintInstanceAccessor & Accessor,float & OutPositionStrength,float & OutVelocityStrength,float & OutForceLimit)
```

AST · строки 692–709

```
699 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
701   Вызывает ConstraintInstance->GetLinearDriveParams(OutPositionStrength, OutVelocityStrength, OutForceLimit)
703 Иначе
705   Записывает в OutPositionStrength значение 0.0f
706   Записывает в OutVelocityStrength значение 0.0f
707   Записывает в OutForceLimit значение 0.0f
```

<a id="sym-1344561"></a>

## UConstraintInstanceBlueprintLibrary::SetOrientationDriveTwistAndSwing

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 718 · function

```
void UConstraintInstanceBlueprintLibrary::SetOrientationDriveTwistAndSwing(FConstraintInstanceAccessor & Accessor,bool bEnableTwistDrive,bool bEnableSwingDrive)
```

AST · строки 718–729

```
724 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
726   Вызывает Accessor.Modify()
727   Вызывает ConstraintInstance->SetOrientationDriveTwistAndSwing(bEnableTwistDrive, bEnableSwingDrive)
```

<a id="sym-1344562"></a>

## UConstraintInstanceBlueprintLibrary::GetOrientationDriveTwistAndSwing

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 731 · function

```
void UConstraintInstanceBlueprintLibrary::GetOrientationDriveTwistAndSwing(FConstraintInstanceAccessor & Accessor,bool & bOutEnableTwistDrive,bool & bOutEnableSwingDrive)
```

AST · строки 731–746

```
737 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
739   Вызывает ConstraintInstance->GetOrientationDriveTwistAndSwing(bOutEnableTwistDrive, bOutEnableSwingDrive)
741 Иначе
743   Записывает в bOutEnableTwistDrive значение false
744   Записывает в bOutEnableSwingDrive значение false
```

<a id="sym-1344563"></a>

## UConstraintInstanceBlueprintLibrary::SetOrientationDriveSLERP

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 748 · function

```
void UConstraintInstanceBlueprintLibrary::SetOrientationDriveSLERP(FConstraintInstanceAccessor & Accessor,bool bEnableSLERP)
```

AST · строки 748–758

```
753 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
755   Вызывает Accessor.Modify()
756   Вызывает ConstraintInstance->SetOrientationDriveSLERP(bEnableSLERP)
```

<a id="sym-1344564"></a>

## UConstraintInstanceBlueprintLibrary::GetOrientationDriveSLERP

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 760 · function

```
void UConstraintInstanceBlueprintLibrary::GetOrientationDriveSLERP(FConstraintInstanceAccessor & Accessor,bool & bOutEnableSLERP)
```

AST · строки 760–773

```
765 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
767   Записывает в bOutEnableSLERP значение ConstraintInstance->GetOrientationDriveSLERP()
769 Иначе
771   Записывает в bOutEnableSLERP значение false
```

<a id="sym-1344565"></a>

## UConstraintInstanceBlueprintLibrary::SetAngularVelocityDriveTwistAndSwing

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 775 · function

```
void UConstraintInstanceBlueprintLibrary::SetAngularVelocityDriveTwistAndSwing(FConstraintInstanceAccessor & Accessor,bool bEnableTwistDrive,bool bEnableSwingDrive)
```

AST · строки 775–786

```
781 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
783   Вызывает Accessor.Modify()
784   Вызывает ConstraintInstance->SetAngularVelocityDriveTwistAndSwing(bEnableTwistDrive, bEnableSwingDrive)
```

<a id="sym-1344566"></a>

## UConstraintInstanceBlueprintLibrary::GetAngularVelocityDriveTwistAndSwing

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 788 · function

```
void UConstraintInstanceBlueprintLibrary::GetAngularVelocityDriveTwistAndSwing(FConstraintInstanceAccessor & Accessor,bool & bOutEnableTwistDrive,bool & bOutEnableSwingDrive)
```

AST · строки 788–803

```
794 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
796   Вызывает ConstraintInstance->GetAngularVelocityDriveTwistAndSwing(bOutEnableTwistDrive, bOutEnableSwingDrive)
798 Иначе
800   Записывает в bOutEnableTwistDrive значение false
801   Записывает в bOutEnableSwingDrive значение false
```

<a id="sym-1344567"></a>

## UConstraintInstanceBlueprintLibrary::SetAngularVelocityDriveSLERP

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 805 · function

```
void UConstraintInstanceBlueprintLibrary::SetAngularVelocityDriveSLERP(FConstraintInstanceAccessor & Accessor,bool bEnableSLERP)
```

AST · строки 805–815

```
810 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
812   Вызывает Accessor.Modify()
813   Вызывает ConstraintInstance->SetAngularVelocityDriveSLERP(bEnableSLERP)
```

<a id="sym-1344568"></a>

## UConstraintInstanceBlueprintLibrary::GetAngularVelocityDriveSLERP

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 817 · function

```
void UConstraintInstanceBlueprintLibrary::GetAngularVelocityDriveSLERP(FConstraintInstanceAccessor & Accessor,bool & bOutEnableSLERP)
```

AST · строки 817–830

```
822 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
824   Записывает в bOutEnableSLERP значение ConstraintInstance->GetAngularVelocityDriveSLERP()
826 Иначе
828   Записывает в bOutEnableSLERP значение false
```

<a id="sym-1344569"></a>

## UConstraintInstanceBlueprintLibrary::SetAngularDriveMode

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 832 · function

```
void UConstraintInstanceBlueprintLibrary::SetAngularDriveMode(FConstraintInstanceAccessor & Accessor,EAngularDriveMode::Type DriveMode)
```

AST · строки 832–842

```
837 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
839   Вызывает Accessor.Modify()
840   Вызывает ConstraintInstance->SetAngularDriveMode(DriveMode)
```

<a id="sym-1344570"></a>

## UConstraintInstanceBlueprintLibrary::GetAngularDriveMode

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 844 · function

```
void UConstraintInstanceBlueprintLibrary::GetAngularDriveMode(FConstraintInstanceAccessor & Accessor,TEnumAsByte<EAngularDriveMode::Type> & OutDriveMode)
```

AST · строки 844–858

```
849 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
851   Записывает в OutDriveMode значение ConstraintInstance->GetAngularDriveMode()
853 Иначе
855   Записывает в OutDriveMode значение EAngularDriveMode::Type::SLERP
```

<a id="sym-1344571"></a>

## UConstraintInstanceBlueprintLibrary::SetAngularOrientationTarget

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 860 · function

```
void UConstraintInstanceBlueprintLibrary::SetAngularOrientationTarget(FConstraintInstanceAccessor & Accessor,const FRotator & InPosTarget)
```

AST · строки 860–870

```
865 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
867   Вызывает Accessor.Modify()
868   Вызывает ConstraintInstance->SetAngularOrientationTarget(InPosTarget.Quaternion())
```

<a id="sym-1344572"></a>

## UConstraintInstanceBlueprintLibrary::GetAngularOrientationTarget

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 872 · function

```
void UConstraintInstanceBlueprintLibrary::GetAngularOrientationTarget(FConstraintInstanceAccessor & Accessor,FRotator & OutPosTarget)
```

AST · строки 872–885

```
877 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
879   Записывает в OutPosTarget значение ConstraintInstance->GetAngularOrientationTarget()
881 Иначе
883   Записывает в OutPosTarget значение FRotator::ZeroRotator
```

<a id="sym-1344573"></a>

## UConstraintInstanceBlueprintLibrary::SetAngularVelocityTarget

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 887 · function

```
void UConstraintInstanceBlueprintLibrary::SetAngularVelocityTarget(FConstraintInstanceAccessor & Accessor,const FVector & InVelTarget)
```

AST · строки 887–897

```
892 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
894   Вызывает Accessor.Modify()
895   Вызывает ConstraintInstance->SetAngularVelocityTarget(InVelTarget)
```

<a id="sym-1344574"></a>

## UConstraintInstanceBlueprintLibrary::GetAngularVelocityTarget

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 899 · function

```
void UConstraintInstanceBlueprintLibrary::GetAngularVelocityTarget(FConstraintInstanceAccessor & Accessor,FVector & OutVelTarget)
```

AST · строки 899–912

```
904 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
906   Записывает в OutVelTarget значение ConstraintInstance->GetAngularVelocityTarget()
908 Иначе
910   Записывает в OutVelTarget значение FVector::ZeroVector
```

<a id="sym-1344575"></a>

## UConstraintInstanceBlueprintLibrary::SetAngularDriveParams

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 914 · function

```
void UConstraintInstanceBlueprintLibrary::SetAngularDriveParams(FConstraintInstanceAccessor & Accessor,float PositionStrength,float VelocityStrength,float InForceLimit)
```

AST · строки 914–926

```
921 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
923   Вызывает Accessor.Modify()
924   Вызывает ConstraintInstance->SetAngularDriveParams(PositionStrength, VelocityStrength, InForceLimit)
```

<a id="sym-1344576"></a>

## UConstraintInstanceBlueprintLibrary::GetAngularDriveParams

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 928 · function

```
void UConstraintInstanceBlueprintLibrary::GetAngularDriveParams(FConstraintInstanceAccessor & Accessor,float & OutPositionStrength,float & OutVelocityStrength,float & OutForceLimit)
```

AST · строки 928–945

```
935 Если (FConstraintInstance* ConstraintInstance = Accessor.Get())
937   Вызывает ConstraintInstance->GetAngularDriveParams(OutPositionStrength, OutVelocityStrength, OutForceLimit)
939 Иначе
941   Записывает в OutPositionStrength значение 0.0f
942   Записывает в OutVelocityStrength значение 0.0f
943   Записывает в OutForceLimit значение 0.0f
```

<a id="sym-1344577"></a>

## UConstraintInstanceBlueprintLibrary::CopyParams

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintInstanceBlueprintLibrary.cpp, строка 947 · function

```
void UConstraintInstanceBlueprintLibrary::CopyParams(FConstraintInstanceAccessor & Accessor,FConstraintInstanceAccessor & SourceAccessor,bool bKeepPosition,bool bKeepRotation)
```

AST · строки 947–962

```
954 Объявляет — FConstraintInstance* Target = Accessor.Get();
955 Объявляет — FConstraintInstance* Source = SourceAccessor.Get();
957 Если (Target && Source)
959   Вызывает Accessor.Modify()
960   Вызывает Target->CopyConstraintPhysicalPropertiesFrom(Source, bKeepPosition, bKeepRotation)
```

<a id="sym-1344578"></a>

## SetLinearMovement_AssumesLocked

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintTypes.cpp, строка 15 · function

```
void SetLinearMovement_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef,PhysicsInterfaceTypes::ELimitAxis InAxis,ELinearConstraintMotion Motion,bool bLockLimitSize,bool bSkipSoftLimit)
```

AST · строки 15–30

```
17 Если (Motion == LCM_Locked || (Motion == LCM_Limited && bLockLimitSize))
19   Вызывает FPhysicsInterface::SetLinearMotionLimitType_AssumesLocked(InConstraintRef, InAxis, ELinearConstraintMotion::LCM_Locked)
21 Иначе
23   Вызывает FPhysicsInterface::SetLinearMotionLimitType_AssumesLocked(InConstraintRef, InAxis, Motion)
26 Если (bSkipSoftLimit && Motion == LCM_Limited)
28   Вызывает FPhysicsInterface::SetLinearMotionLimitType_AssumesLocked(InConstraintRef, InAxis, ELinearConstraintMotion::LCM_Free)
```

<a id="sym-1344579"></a>

## FConstraintBaseParams::FConstraintBaseParams

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintTypes.cpp, строка 33 · function

```
FConstraintBaseParams::FConstraintBaseParams()
```

AST · строки 33–41

```
34 Инициализирует — : Stiffness(50.f) , Damping(5.f) , Restitution(0.f) , ContactDistance(1.f) , bSoftConstraint(false)
39 Пустое тело функции.
```

<a id="sym-1344580"></a>

## FLinearConstraint::FLinearConstraint

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintTypes.cpp, строка 43 · function

```
FLinearConstraint::FLinearConstraint()
```

AST · строки 43–52

```
44 Инициализирует — : Limit(0.f) , XMotion(LCM_Locked) , YMotion(LCM_Locked) , ZMotion(LCM_Locked)
49 Записывает в ContactDistance значение 5.f
50 Записывает в Stiffness значение 0.f
51 Записывает в Damping значение 0.f
```

<a id="sym-1344581"></a>

## FConeConstraint::FConeConstraint

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintTypes.cpp, строка 54 · function

```
FConeConstraint::FConeConstraint()
```

AST · строки 54–62

```
55 Инициализирует — : Swing1LimitDegrees(45.f) , Swing2LimitDegrees(45.f) , Swing1Motion(ACM_Free) , Swing2Motion(ACM_Free)
60 Записывает в bSoftConstraint значение true
61 Записывает в ContactDistance значение 1.f
```

<a id="sym-1344582"></a>

## FTwistConstraint::FTwistConstraint

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintTypes.cpp, строка 64 · function

```
FTwistConstraint::FTwistConstraint()
```

AST · строки 64–70

```
65 Инициализирует — : TwistLimitDegrees(45) , TwistMotion(ACM_Free)
68 Записывает в bSoftConstraint значение true
69 Записывает в ContactDistance значение 1.f
```

<a id="sym-1344583"></a>

## ShouldSkipSoftLimits

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintTypes.cpp, строка 72 · function

```
bool ShouldSkipSoftLimits(float Stiffness,float Damping,float AverageMass)
```

AST · строки 72–75

```
74 Возвращает ((Stiffness * AverageMass) == 0.f && (Damping * AverageMass) == 0.f)
```

<a id="sym-1344584"></a>

## FLinearConstraint::UpdateLinearLimit_AssumesLocked

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintTypes.cpp, строка 77 · function

```
void FLinearConstraint::UpdateLinearLimit_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef,float AverageMass,float Scale) const
```

AST · строки 77–93

```
79 Объявляет — const float UseLimit = FMath::Max(Limit * Scale, UE_KINDA_SMALL_NUMBER);
80 Объявляет — const bool bLockLimitSize = (UseLimit < RB_MinSizeToLockDOF);
82 Объявляет — const bool bSkipSoft = bSoftConstraint && ShouldSkipSoftLimits(Stiffness, Damping, AverageMass);
84 Вызывает SetLinearMovement_AssumesLocked(InConstraintRef, PhysicsInterfaceTypes::ELimitAxis::X, XMotion, bLockLimitSize, bSkipSoft)
85 Вызывает SetLinearMovement_AssumesLocked(InConstraintRef, PhysicsInterfaceTypes::ELimitAxis::Y, YMotion, bLockLimitSize, bSkipSoft)
86 Вызывает SetLinearMovement_AssumesLocked(InConstraintRef, PhysicsInterfaceTypes::ELimitAxis::Z, ZMotion, bLockLimitSize, bSkipSoft)
89 Если (XMotion != LCM_Free || YMotion != LCM_Free || ZMotion != LCM_Free)
91   Вызывает FPhysicsInterface::UpdateLinearLimitParams_AssumesLocked(InConstraintRef, UseLimit, AverageMass, *this)
```

<a id="sym-1344585"></a>

## FConeConstraint::UpdateConeLimit_AssumesLocked

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintTypes.cpp, строка 95 · function

```
void FConeConstraint::UpdateConeLimit_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef,float AverageMass) const
```

AST · строки 95–106

```
97 Если (Swing1Motion == ACM_Limited || Swing2Motion == ACM_Limited)
99   Вызывает FPhysicsInterface::UpdateConeLimitParams_AssumesLocked(InConstraintRef, AverageMass, *this)
102 Объявляет — const bool bSkipSoftLimits = bSoftConstraint && ShouldSkipSoftLimits(Stiffness, Damping, AverageMass);
104 Вызывает FPhysicsInterface::SetAngularMotionLimitType_AssumesLocked(InConstraintRef, PhysicsInterfaceTypes::ELimitAxis::Swing1, (bSkipSoftLimits && Swing1Motion == ACM_Limited) ? EAngularConstraintMotion::ACM_Free : Swing1Motion.GetValue())
105 Вызывает FPhysicsInterface::SetAngularMotionLimitType_AssumesLocked(InConstraintRef, PhysicsInterfaceTypes::ELimitAxis::Swing2, (bSkipSoftLimits && Swing2Motion == ACM_Limited) ? EAngularConstraintMotion::ACM_Free : Swing2Motion.GetValue())
```

<a id="sym-1344586"></a>

## FTwistConstraint::UpdateTwistLimit_AssumesLocked

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintTypes.cpp, строка 108 · function

```
void FTwistConstraint::UpdateTwistLimit_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef,float AverageMass) const
```

AST · строки 108–117

```
110 Если (TwistMotion == ACM_Limited)
112   Вызывает FPhysicsInterface::UpdateTwistLimitParams_AssumesLocked(InConstraintRef, AverageMass, *this)
115 Объявляет — const bool bSkipSoftLimits = bSoftConstraint && ShouldSkipSoftLimits(Stiffness, Damping, AverageMass);
116 Вызывает FPhysicsInterface::SetAngularMotionLimitType_AssumesLocked(InConstraintRef, PhysicsInterfaceTypes::ELimitAxis::Twist, (bSkipSoftLimits && TwistMotion == ACM_Limited) ? EAngularConstraintMotion::ACM_Free : TwistMotion.GetValue())
```

<a id="sym-1344587"></a>

## ConstraintUtils::ConfigureAsHinge

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintUtils.cpp, строка 8 · function

```
void ConstraintUtils::ConfigureAsHinge(FConstraintInstance & ConstraintInstance,bool bOverwriteLimits)
```

AST · строки 8–27

```
10 Записывает в ConstraintInstance.ProfileInstance.LinearLimit.XMotion значение LCM_Locked
11 Записывает в ConstraintInstance.ProfileInstance.LinearLimit.YMotion значение LCM_Locked
12 Записывает в ConstraintInstance.ProfileInstance.LinearLimit.ZMotion значение LCM_Locked
14 Записывает в ConstraintInstance.ProfileInstance.ConeLimit.Swing1Motion значение ACM_Locked
15 Записывает в ConstraintInstance.ProfileInstance.ConeLimit.Swing2Motion значение ACM_Locked
16 Записывает в ConstraintInstance.ProfileInstance.TwistLimit.TwistMotion значение ACM_Free
18 Если (bOverwriteLimits)
20   Записывает в ConstraintInstance.ProfileInstance.ConeLimit.Swing1LimitDegrees значение 0.f
21   Записывает в ConstraintInstance.ProfileInstance.ConeLimit.Swing2LimitDegrees значение 0.f
22   Записывает в ConstraintInstance.ProfileInstance.TwistLimit.TwistLimitDegrees значение 45.f
25 Вызывает ConstraintInstance.UpdateLinearLimit()
26 Вызывает ConstraintInstance.UpdateAngularLimit()
```

<a id="sym-1344588"></a>

## ConstraintUtils::ConfigureAsPrismatic

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintUtils.cpp, строка 30 · function

```
void ConstraintUtils::ConfigureAsPrismatic(FConstraintInstance & ConstraintInstance,bool bOverwriteLimits)
```

AST · строки 30–48

```
32 Записывает в ConstraintInstance.ProfileInstance.LinearLimit.XMotion значение LCM_Free
33 Записывает в ConstraintInstance.ProfileInstance.LinearLimit.YMotion значение LCM_Locked
34 Записывает в ConstraintInstance.ProfileInstance.LinearLimit.ZMotion значение LCM_Locked
35 Записывает в ConstraintInstance.ProfileInstance.ConeLimit.Swing1Motion значение ACM_Locked
36 Записывает в ConstraintInstance.ProfileInstance.ConeLimit.Swing2Motion значение ACM_Locked
37 Записывает в ConstraintInstance.ProfileInstance.TwistLimit.TwistMotion значение ACM_Locked
39 Если (bOverwriteLimits)
41   Записывает в ConstraintInstance.ProfileInstance.ConeLimit.Swing1LimitDegrees значение 0.0f
42   Записывает в ConstraintInstance.ProfileInstance.ConeLimit.Swing2LimitDegrees значение 0.0f
43   Записывает в ConstraintInstance.ProfileInstance.TwistLimit.TwistLimitDegrees значение 0.0f
46 Вызывает ConstraintInstance.UpdateLinearLimit()
47 Вызывает ConstraintInstance.UpdateAngularLimit()
```

<a id="sym-1344589"></a>

## ConstraintUtils::ConfigureAsSkelJoint

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintUtils.cpp, строка 50 · function

```
void ConstraintUtils::ConfigureAsSkelJoint(FConstraintInstance & ConstraintInstance,bool bOverwriteLimits)
```

AST · строки 50–68

```
52 Записывает в ConstraintInstance.ProfileInstance.LinearLimit.XMotion значение LCM_Locked
53 Записывает в ConstraintInstance.ProfileInstance.LinearLimit.YMotion значение LCM_Locked
54 Записывает в ConstraintInstance.ProfileInstance.LinearLimit.ZMotion значение LCM_Locked
55 Записывает в ConstraintInstance.ProfileInstance.ConeLimit.Swing1Motion значение ACM_Limited
56 Записывает в ConstraintInstance.ProfileInstance.ConeLimit.Swing2Motion значение ACM_Limited
57 Записывает в ConstraintInstance.ProfileInstance.TwistLimit.TwistMotion значение ACM_Limited
59 Если (bOverwriteLimits)
61   Записывает в ConstraintInstance.ProfileInstance.ConeLimit.Swing1LimitDegrees значение 45.0f
62   Записывает в ConstraintInstance.ProfileInstance.ConeLimit.Swing2LimitDegrees значение 45.0f
63   Записывает в ConstraintInstance.ProfileInstance.TwistLimit.TwistLimitDegrees значение 15.0f
66 Вызывает ConstraintInstance.UpdateLinearLimit()
67 Вызывает ConstraintInstance.UpdateAngularLimit()
```

<a id="sym-1344590"></a>

## ConstraintUtils::ConfigureAsBallAndSocket

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintUtils.cpp, строка 70 · function

```
void ConstraintUtils::ConfigureAsBallAndSocket(FConstraintInstance & ConstraintInstance,bool bOverwriteLimits)
```

AST · строки 70–88

```
72 Записывает в ConstraintInstance.ProfileInstance.LinearLimit.XMotion значение LCM_Locked
73 Записывает в ConstraintInstance.ProfileInstance.LinearLimit.YMotion значение LCM_Locked
74 Записывает в ConstraintInstance.ProfileInstance.LinearLimit.ZMotion значение LCM_Locked
75 Записывает в ConstraintInstance.ProfileInstance.ConeLimit.Swing1Motion значение ACM_Free
76 Записывает в ConstraintInstance.ProfileInstance.ConeLimit.Swing2Motion значение ACM_Free
77 Записывает в ConstraintInstance.ProfileInstance.TwistLimit.TwistMotion значение ACM_Free
79 Если (bOverwriteLimits)
81   Записывает в ConstraintInstance.ProfileInstance.ConeLimit.Swing1LimitDegrees значение 0.0f
82   Записывает в ConstraintInstance.ProfileInstance.ConeLimit.Swing2LimitDegrees значение 0.0f
83   Записывает в ConstraintInstance.ProfileInstance.TwistLimit.TwistLimitDegrees значение 0.0f
86 Вызывает ConstraintInstance.UpdateLinearLimit()
87 Вызывает ConstraintInstance.UpdateAngularLimit()
```

<a id="sym-1344591"></a>

## ConstraintUtils::IsHinge

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintUtils.cpp, строка 90 · function

```
bool ConstraintUtils::IsHinge(const FConstraintInstance & ConstraintInstance)
```

AST · строки 90–101

```
92 Объявляет — int32 AngularDOF = 0;
93 Обновляет AngularDOF операцией += с ConstraintInstance.GetAngularSwing1Motion() != ACM_Locked ? 1 : 0
94 Обновляет AngularDOF операцией += с ConstraintInstance.GetAngularSwing2Motion() != ACM_Locked ? 1 : 0
95 Обновляет AngularDOF операцией += с ConstraintInstance.GetAngularTwistMotion() != ACM_Locked ? 1 : 0
97 Возвращает ConstraintInstance.GetLinearXMotion() == LCM_Locked && ConstraintInstance.GetLinearYMotion() == LCM_Locked && ConstraintInstance.GetLinearZMotion() == LCM_Locked && AngularDOF == 1
```

<a id="sym-1344592"></a>

## ConstraintUtils::IsPrismatic

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintUtils.cpp, строка 103 · function

```
bool ConstraintUtils::IsPrismatic(const FConstraintInstance & ConstraintInstance)
```

AST · строки 103–114

```
105 Объявляет — int32 LinearDOF = 0;
106 Обновляет LinearDOF операцией += с ConstraintInstance.GetLinearXMotion() != LCM_Locked ? 1 : 0
107 Обновляет LinearDOF операцией += с ConstraintInstance.GetLinearYMotion() != LCM_Locked ? 1 : 0
108 Обновляет LinearDOF операцией += с ConstraintInstance.GetLinearZMotion() != LCM_Locked ? 1 : 0
110 Возвращает LinearDOF > 0 && ConstraintInstance.GetAngularSwing1Motion() == ACM_Locked && ConstraintInstance.GetAngularSwing2Motion() == ACM_Locked && ConstraintInstance.GetAngularTwistMotion() == ACM_Locked
```

<a id="sym-1344593"></a>

## ConstraintUtils::IsSkelJoint

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintUtils.cpp, строка 116 · function

```
bool ConstraintUtils::IsSkelJoint(const FConstraintInstance & ConstraintInstance)
```

AST · строки 116–124

```
118 Возвращает ConstraintInstance.GetLinearXMotion() == LCM_Locked && ConstraintInstance.GetLinearYMotion() == LCM_Locked && ConstraintInstance.GetLinearZMotion() == LCM_Locked && ConstraintInstance.GetAngularSwing1Motion() == ACM_Limited && ConstraintInstance.GetAngularSwing2Motion() == ACM_Limited && ConstraintInstance.GetAngularTwistMotion() == ACM_Limited
```

<a id="sym-1344594"></a>

## ConstraintUtils::IsBallAndSocket

Source/Runtime/Engine/Private/PhysicsEngine/ConstraintUtils.cpp, строка 126 · function

```
bool ConstraintUtils::IsBallAndSocket(const FConstraintInstance & ConstraintInstance)
```

AST · строки 126–137

```
128 Объявляет — int32 AngularDOF = 0;
129 Обновляет AngularDOF операцией += с ConstraintInstance.GetAngularSwing1Motion() != ACM_Locked ? 1 : 0
130 Обновляет AngularDOF операцией += с ConstraintInstance.GetAngularSwing2Motion() != ACM_Locked ? 1 : 0
131 Обновляет AngularDOF операцией += с ConstraintInstance.GetAngularTwistMotion() != ACM_Locked ? 1 : 0
133 Возвращает ConstraintInstance.GetLinearXMotion() == LCM_Locked && ConstraintInstance.GetLinearYMotion() == LCM_Locked && ConstraintInstance.GetLinearZMotion() == LCM_Locked && AngularDOF > 1
```

<a id="sym-1344595"></a>

## UDefaultPhysicsQueryHandler::Overlap

Source/Runtime/Engine/Private/PhysicsEngine/DefaultPhysicsQueryHandler.cpp, строка 9 · function

```
bool UDefaultPhysicsQueryHandler::Overlap(const EQueryInfo InfoType,const EThreadQueryContext ThreadContext,const UWorld * World,const FOverlapQueryData & OverlapData,const FCommonQueryData & CommonData,TArray<FOverlapResult> & OutOverlaps)
```

Возвращает результат Chaos::Private::FQueryInterface_Internal::Overlap с аргументами InfoType, ThreadContext, World, OverlapData, CommonData, OutOverlaps. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает Chaos::Private::FQueryInterface_Internal::Overlap(InfoType, ThreadContext, World, OverlapData, CommonData, OutOverlaps)
```

<a id="sym-1344596"></a>

## UDefaultPhysicsQueryHandler::RaycastTest

Source/Runtime/Engine/Private/PhysicsEngine/DefaultPhysicsQueryHandler.cpp, строка 14 · function

```
bool UDefaultPhysicsQueryHandler::RaycastTest(const EThreadQueryContext ThreadContext,const UWorld * World,const FRayQueryData & RayData,const FCommonQueryData & CommonData,FHitResult & OutHits)
```

Возвращает результат Chaos::Private::FQueryInterface_Internal::RaycastTest с аргументами ThreadContext, World, RayData, CommonData, OutHits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает Chaos::Private::FQueryInterface_Internal::RaycastTest(ThreadContext, World, RayData, CommonData, OutHits)
```

<a id="sym-1344597"></a>

## UDefaultPhysicsQueryHandler::RaycastSingle

Source/Runtime/Engine/Private/PhysicsEngine/DefaultPhysicsQueryHandler.cpp, строка 19 · function

```
bool UDefaultPhysicsQueryHandler::RaycastSingle(const EThreadQueryContext ThreadContext,const UWorld * World,const FRayQueryData & RayData,const FCommonQueryData & CommonData,FHitResult & OutHits)
```

Возвращает результат Chaos::Private::FQueryInterface_Internal::RaycastSingle с аргументами ThreadContext, World, RayData, CommonData, OutHits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает Chaos::Private::FQueryInterface_Internal::RaycastSingle(ThreadContext, World, RayData, CommonData, OutHits)
```

<a id="sym-1344598"></a>

## UDefaultPhysicsQueryHandler::RaycastMulti

Source/Runtime/Engine/Private/PhysicsEngine/DefaultPhysicsQueryHandler.cpp, строка 24 · function

```
bool UDefaultPhysicsQueryHandler::RaycastMulti(const EThreadQueryContext ThreadContext,const UWorld * World,const FRayQueryData & RayData,const FCommonQueryData & CommonData,TArray<FHitResult> & OutHits)
```

Возвращает результат Chaos::Private::FQueryInterface_Internal::RaycastMulti с аргументами ThreadContext, World, RayData, CommonData, OutHits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает Chaos::Private::FQueryInterface_Internal::RaycastMulti(ThreadContext, World, RayData, CommonData, OutHits)
```

<a id="sym-1344599"></a>

## UDefaultPhysicsQueryHandler::SweepTest

Source/Runtime/Engine/Private/PhysicsEngine/DefaultPhysicsQueryHandler.cpp, строка 29 · function

```
bool UDefaultPhysicsQueryHandler::SweepTest(const EThreadQueryContext ThreadContext,const UWorld * World,const FSweepQueryData & SweepData,const FCommonQueryData & CommonData,FHitResult & OutHits)
```

Возвращает результат Chaos::Private::FQueryInterface_Internal::SweepTest с аргументами ThreadContext, World, SweepData, CommonData, OutHits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает Chaos::Private::FQueryInterface_Internal::SweepTest(ThreadContext, World, SweepData, CommonData, OutHits)
```

<a id="sym-1344600"></a>

## UDefaultPhysicsQueryHandler::SweepSingle

Source/Runtime/Engine/Private/PhysicsEngine/DefaultPhysicsQueryHandler.cpp, строка 34 · function

```
bool UDefaultPhysicsQueryHandler::SweepSingle(const EThreadQueryContext ThreadContext,const UWorld * World,const FSweepQueryData & SweepData,const FCommonQueryData & CommonData,FHitResult & OutHits)
```

Возвращает результат Chaos::Private::FQueryInterface_Internal::SweepSingle с аргументами ThreadContext, World, SweepData, CommonData, OutHits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает Chaos::Private::FQueryInterface_Internal::SweepSingle(ThreadContext, World, SweepData, CommonData, OutHits)
```

<a id="sym-1344601"></a>

## UDefaultPhysicsQueryHandler::SweepMulti

Source/Runtime/Engine/Private/PhysicsEngine/DefaultPhysicsQueryHandler.cpp, строка 39 · function

```
bool UDefaultPhysicsQueryHandler::SweepMulti(const EThreadQueryContext ThreadContext,const UWorld * World,const FSweepQueryData & SweepData,const FCommonQueryData & CommonData,TArray<FHitResult> & OutHits)
```

Возвращает результат Chaos::Private::FQueryInterface_Internal::SweepMulti с аргументами ThreadContext, World, SweepData, CommonData, OutHits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает Chaos::Private::FQueryInterface_Internal::SweepMulti(ThreadContext, World, SweepData, CommonData, OutHits)
```

<a id="sym-1344602"></a>

## FEnvironmentalCollisions::AppendCollisionDataFromEnvironment

Source/Runtime/Engine/Private/PhysicsEngine/EnvironmentalCollisions.cpp, строка 19 · function

```
void FEnvironmentalCollisions::AppendCollisionDataFromEnvironment(const USceneComponent * SceneComponent,FClothCollisionData & CollisionData)
```

AST · строки 19–369

```
23 Операция — struct FEnvironmentCollisionConfig { float Padding = 2.f; // Extra padding added to the bounds so that the collision can still be detected after being resolved float Thickness = 2.f; // Extra thickness added to edgy collision shapes (cubes & convexes) int32 MaxShapes = 32; // Limit the number of extracted shapes per component as these collisions are very expensive FEnvironmentCollisionConfig() { if (GConfig) { GConfig->GetFloat(TEXT("ClothSettings"), TEXT("EnvironmentCollisionPadding"), Padding, GEngineIni); GConfig->GetFloat(TEXT("ClothSettings"), TEXT("EnvironmentCollisionThickness"), Thickness, GEngineIni); GConfig->GetInt(TEXT("ClothSettings"), TEXT("EnvironmentCollisionMaxShapes"), MaxShapes, GEngineIni); } } }
39 Объявляет — static FEnvironmentCollisionConfig EnvironmentCollisionConfig;
41 Объявляет — TArray<FOverlapResult> Overlaps;
43 Объявляет — FCollisionObjectQueryParams ObjectParams;
45 Вызывает ObjectParams.AddObjectTypesToQuery(ECollisionChannel::ECC_WorldStatic)
47 Объявляет — FCollisionQueryParams Params(SCENE_QUERY_STAT(ClothOverlapComponents), false);
48 Объявляет — const FBoxSphereBounds PaddedBounds = SceneComponent->Bounds.ExpandBy(EnvironmentCollisionConfig.Padding);
50 Вызывает SceneComponent->GetWorld()->OverlapMultiByObjectType(Overlaps, PaddedBounds.Origin, FQuat::Identity, ObjectParams, FCollisionShape::MakeBox(PaddedBounds.BoxExtent), Params)
52 Цикл — for (int32 OverlapIdx = 0; OverlapIdx < Overlaps.Num(); ++OverlapIdx)
54   Объявляет — const TWeakObjectPtr<UPrimitiveComponent>& Component = Overlaps[OverlapIdx].Component;
55   Объявляет — const Chaos::FPhysicsObjectHandle PhysicsObject = Overlaps[OverlapIdx].PhysicsObject;
57   Объявляет — const UPrimitiveComponent* const ResolvedComponent = Component.Get();
63   Объявляет — const bool bUseResolvedComponent = ResolvedComponent && ResolvedComponent->BodyInstance.IsValidBodyInstance();
65   Объявляет — FBodyInstance* FallbackBodyInstance = nullptr;
66   Если (!bUseResolvedComponent && PhysicsObject)
68     Объявляет — const Chaos::FConstPhysicsObjectHandle ConstHandle = PhysicsObject;
69     Объявляет — IPhysicsProxyBase* Proxy = Chaos::FPhysicsObjectInterface::GetProxy({ &ConstHandle, 1 });
70     Если (Proxy)
72       Записывает в FallbackBodyInstance значение SceneComponent->GetWorld()->GetPhysicsScene()->GetBodyInstanceFromProxy(Proxy)
76   Объявляет — const FBodyInstance* const BodyInstToUse = bUseResolvedComponent ? &ResolvedComponent->BodyInstance : FallbackBodyInstance;
78   Если (!BodyInstToUse || !BodyInstToUse->IsValidBodyInstance())
80     Переходит к следующей итерации — continue;
83   Объявляет — const ECollisionChannel Channel = bUseResolvedComponent ? ResolvedComponent->GetCollisionObjectType() : FallbackBodyInstance->GetObjectType();
85   Если (Channel == ECollisionChannel::ECC_WorldStatic)
88     Объявляет — bool bSuccessfulRead = false;
90     Объявляет — FPhysicsActorHandle ActorRef = BodyInstToUse->GetPhysicsActorWeldRoot();
92     Объявляет — const FString OwnerDebugName = ResolvedComponent && ResolvedComponent->GetOwner() ? ResolvedComponent->GetOwner()->GetFName().ToString() : TEXT("Unknown (ISM instance)");
96     Объявляет — FTransform ClothComponentTransform = SceneComponent->GetComponentTransform();
97     Вызывает ClothComponentTransform.RemoveScaling()
99     Вызывает FPhysicsCommand::ExecuteRead(ActorRef, [&](const FPhysicsActorHandle& Actor) { // Get the transform directly from the PhysicsActor when not using the resolved component const FTransform ComponentToClothBaseTransform = bUseResolvedComponent ? ResolvedComponent->GetComponentTransform() * ClothComponentTransform.Inverse() : FPhysicsInterface::GetTransform_AssumesLocked(Actor) * ClothComponentTransform.Inverse(); TArray<FPhysicsShapeHandle> AllShapes; const int32 NumSyncShapes = BodyInstToUse->GetAllShapes_AssumesLocked(AllShapes); if (NumSyncShapes == 0 || NumSyncShapes > EnvironmentCollisionConfig.MaxShapes) { // Either no shapes or too complicated to consider return; } using namespace Chaos; const FReal Thickness = (FReal)EnvironmentCollisionConfig.Thickness; auto AddSphere = [&CollisionData](const FImplicitSphere3& ImplicitSphere, const FTransform& ComponentToClothTransform, const FVec3& Scale = FVec3::OneVector) { CollisionData.Spheres.Emplace( ImplicitSphere.GetRadiusf() * Scale.X, // Assumes uniform scale ComponentToClothTransform.TransformPosition(FVec3(ImplicitSphere.GetCenterf()))); }; auto AddBox = [&CollisionData, Thickness](const FImplicitBox3& ImplicitBox, const FTransform& ComponentToClothTransform, const FVec3& Scale = FVec3::OneVector) { CollisionData.Boxes.Emplace( ComponentToClothTransform.TransformPosition(ImplicitBox.GetCenter()), ComponentToClothTransform.GetRotation(), ImplicitBox.Extents() * Scale * (FReal)0.5 + Thickness); }; auto AddCapsule = [&CollisionData](const FImplicitCapsule3& ImplicitCapsule, const FTransform& ComponentToClothTransform, const FVec3& Scale = FVec3::OneVector) { const int32 BaseSphereIndex = CollisionData.Spheres.Num(); const FReal Radius = ImplicitCapsule.GetRadiusf() * Scale.X; // Assumes uniform scale const FReal HalfHeight = ImplicitCapsule.GetHeightf() * (FReal)0.5; const FVector TransformedAxis = ComponentToClothTransform.TransformVectorNoScale(FVec3(ImplicitCapsule.GetAxisf())); const FVector HalfSegment = TransformedAxis * HalfHeight * Scale.X; // Assumes uniform scale const FVector TransformedCenter = ComponentToClothTransform.TransformPosition(FVec3(ImplicitCapsule.GetCenterf())); CollisionData.Spheres.Emplace(Radius, TransformedCenter + HalfSegment); CollisionData.Spheres.Emplace(Radius, TransformedCenter - HalfSegment); CollisionData.SphereConnections.Emplace(BaseSphereIndex, BaseSphereIndex + 1); }; auto AddConvex = [&CollisionData, Thickness](const FImplicitConvex3& ImplicitConvex, const FMatrix& ComponentToClothMatrix, const FVec3* const Scale = nullptr) { TArray<FClothCollisionPrim_ConvexFace> Faces; const int32 NumPlanes = ImplicitConvex.NumPlanes(); Faces.SetNum(NumPlanes); TArray<FVector> SurfacePoints; const int32 NumSurfacePoints = ImplicitConvex.NumVertices(); SurfacePoints.SetNumUninitialized(NumSurfacePoints); TArray<TArray<int32, TInlineAllocator<4>>, TInlineAllocator<16>> PointFaces; PointFaces.SetNum(NumSurfacePoints); for (int32 FaceIndex = 0; FaceIndex < NumPlanes; ++FaceIndex) { const TPlaneConcrete<FReal, 3>& Plane = ImplicitConvex.GetPlane(FaceIndex); const FVec3& Normal = Plane.Normal(); const FVec3 Base = Plane.X() + Normal * (FReal)Thickness; Faces[FaceIndex].Plane = FPlane(FVector(Base), FVector(Normal)).TransformBy(ComponentToClothMatrix); const int32 NumFaceIndices = ImplicitConvex.NumPlaneVertices(FaceIndex); Faces[FaceIndex].Indices.SetNumUninitialized(NumFaceIndices); for (int32 Index = 0; Index < NumFaceIndices; ++Index) { const int32 PointIndex = ImplicitConvex.GetPlaneVertex(FaceIndex, Index); Faces[FaceIndex].Indices[Index] = PointIndex; if (ensure(PointFaces.IsValidIndex(PointIndex))) { PointFaces[PointIndex].Add(FaceIndex); } } } for (int32 PointIndex = 0; PointIndex < NumSurfacePoints; ++PointIndex) { if (ensure(PointFaces[PointIndex].Num() >= 3)) { const int32 Index0 = PointFaces[PointIndex][0]; const int32 Index1 = PointFaces[PointIndex][1]; const int32 Index2 = PointFaces[PointIndex][2]; if (!FMath::IntersectPlanes3(SurfacePoints[PointIndex], Faces[Index0].Plane, Faces[Index1].Plane, Faces[Index2].Plane)) { SurfacePoints[PointIndex] = ComponentToClothMatrix.TransformPosition(FVector(ImplicitConvex.GetVertex(PointIndex))); } } else { SurfacePoints[PointIndex] = ComponentToClothMatrix.TransformPosition(FVector(ImplicitConvex.GetVertex(PointIndex))); } } CollisionData.Convexes.Emplace(MoveTemp(Faces), MoveTemp(SurfacePoints)); }; bool bHasSimpleCollision = false; for (FPhysicsShapeHandle& ShapeHandle : AllShapes) { FTransform ComponentToClothTransform = ComponentToClothBaseTransform; const FImplicitObject* ImplicitObject = &ShapeHandle.GetGeometry(); EImplicitObjectType ImplicitType = ImplicitObject->GetType(); // Transformed implicits if (ImplicitType == ImplicitObjectType::Transformed) { const TImplicitObjectTransformed<FReal, 3>& ImplicitTransformed = ImplicitObject->GetObjectChecked<TImplicitObjectTransformed<FReal, 3>>(); ImplicitObject = ImplicitTransformed.GetTransformedObject(); ImplicitType = ImplicitObject->GetType(); ComponentToClothTransform = ImplicitTransformed.GetTransform() * ComponentToClothTransform; UE_LOGF(LogSkeletalMesh, Verbose, "Found transformed environmental collision"); } switch (ImplicitType) { // Base implicits case ImplicitObjectType::Sphere: { const FImplicitSphere3& ImplicitSphere = ImplicitObject->GetObjectChecked<FImplicitSphere3>();; AddSphere(ImplicitSphere, ComponentToClothTransform); } UE_LOGF(LogSkeletalMesh, Verbose, "Found Sphere cloth environmental collision in [%ls]", *OwnerDebugName); bHasSimpleCollision = true; break; case ImplicitObjectType::Box: { const FImplicitBox3& ImplicitBox = ImplicitObject->GetObjectChecked<FImplicitBox3>(); AddBox(ImplicitBox, ComponentToClothTransform); } UE_LOGF(LogSkeletalMesh, Verbose, "Found Box cloth environmental collision in [%ls]", *OwnerDebugName); bHasSimpleCollision = true; break; case ImplicitObjectType::Capsule: { const FImplicitCapsule3& ImplicitCapsule = ImplicitObject->GetObjectChecked<FImplicitCapsule3>(); AddCapsule(ImplicitCapsule, ComponentToClothTransform); UE_LOGF(LogSkeletalMesh, Verbose, "Found Capsule cloth environmental collision in [%ls]", *OwnerDebugName); bHasSimpleCollision = true; } break; case ImplicitObjectType::Convex: { const FImplicitConvex3& ImplicitConvex = ImplicitObject->GetObjectChecked<FImplicitConvex3>(); AddConvex(ImplicitConvex, ComponentToClothTransform.ToMatrixNoScale()); UE_LOGF(LogSkeletalMesh, Verbose, "Found Convex cloth environmental collision in [%ls]", *OwnerDebugName); bHasSimpleCollision = true; } break; // Instanced implicits case ImplicitObjectType::IsInstanced | ImplicitObjectType::Sphere: { const TImplicitObjectInstanced<FImplicitSphere3>& ImplicitInstanced = ImplicitObject->GetObjectChecked<TImplicitObjectInstanced<FImplicitSphere3>>(); check(ImplicitInstanced.Object()); const FImplicitSphere3& ImplicitSphere = *ImplicitInstanced.GetInstancedObject(); AddSphere(ImplicitSphere, ComponentToClothTransform); UE_LOGF(LogSkeletalMesh, Verbose, "Found Instanced Sphere cloth environmental collision in [%ls]", *OwnerDebugName); bHasSimpleCollision = true; } break; case ImplicitObjectType::IsInstanced | ImplicitObjectType::Box: { const TImplicitObjectInstanced<FImplicitBox3>& ImplicitInstanced = ImplicitObject->GetObjectChecked<TImplicitObjectInstanced<FImplicitBox3>>(); check(ImplicitInstanced.Object()); const FImplicitBox3& ImplicitBox = *ImplicitInstanced.GetInstancedObject(); AddBox(ImplicitBox, ComponentToClothTransform); UE_LOGF(LogSkeletalMesh, Verbose, "Found Instanced Box cloth environmental collision in [%ls]", *OwnerDebugName); bHasSimpleCollision = true; } break; case ImplicitObjectType::IsInstanced | ImplicitObjectType::Capsule: { const TImplicitObjectInstanced<FImplicitCapsule3>& ImplicitInstanced = ImplicitObject->GetObjectChecked<TImplicitObjectInstanced<FImplicitCapsule3>>(); check(ImplicitInstanced.Object()); const FImplicitCapsule3& ImplicitCapsule = *ImplicitInstanced.GetInstancedObject(); AddCapsule(ImplicitCapsule, ComponentToClothTransform); UE_LOGF(LogSkeletalMesh, Verbose, "Found Instanced Capsule cloth environmental collision in [%ls]", *OwnerDebugName); bHasSimpleCollision = true; } break; case ImplicitObjectType::IsInstanced | ImplicitObjectType::Convex: { const TImplicitObjectInstanced<FImplicitConvex3>& ImplicitInstanced = ImplicitObject->GetObjectChecked<TImplicitObjectInstanced<FImplicitConvex3>>(); check(ImplicitInstanced.Object()); const FImplicitConvex3& ImplicitConvex = *ImplicitInstanced.GetInstancedObject(); AddConvex(ImplicitConvex, ComponentToClothTransform.ToMatrixNoScale()); UE_LOGF(LogSkeletalMesh, Verbose, "Found Instanced Convex cloth environmental collision in [%ls]", *OwnerDebugName); bHasSimpleCollision = true; } break; // Scaled implicits case ImplicitObjectType::IsScaled | ImplicitObjectType::Sphere: { const TImplicitObjectScaled<FImplicitSphere3>& ImplicitScaled = ImplicitObject->GetObjectChecked<TImplicitObjectScaled<FImplicitSphere3>>(); check(ImplicitScaled.Object()); const FImplicitSphere3& ImplicitSphere = *ImplicitScaled.GetUnscaledObject(); ensure(FVector::DistSquared(ComponentToClothTransform.GetScale3D(), FVector(ImplicitScaled.GetScale())) < UE_KINDA_SMALL_NUMBER); AddSphere(ImplicitSphere, ComponentToClothTransform, ImplicitScaled.GetScale()); UE_LOGF(LogSkeletalMesh, Verbose, "Found Scaled Sphere cloth environmental collision in [%ls]", *OwnerDebugName); bHasSimpleCollision = true; } break; case ImplicitObjectType::IsScaled | ImplicitObjectType::Box: { const TImplicitObjectScaled<FImplicitBox3>& ImplicitScaled = ImplicitObject->GetObjectChecked<TImplicitObjectScaled<FImplicitBox3>>(); check(ImplicitScaled.Object()); const FImplicitBox3& ImplicitBox = *ImplicitScaled.GetUnscaledObject(); ensure(FVector::DistSquared(ComponentToClothTransform.GetScale3D(), FVector(ImplicitScaled.GetScale())) < UE_KINDA_SMALL_NUMBER); AddBox(ImplicitBox, ComponentToClothTransform, ImplicitScaled.GetScale()); UE_LOGF(LogSkeletalMesh, Verbose, "Found Scaled Box cloth environmental collision in [%ls]", *OwnerDebugName); bHasSimpleCollision = true; } break; case ImplicitObjectType::IsScaled | ImplicitObjectType::Capsule: { const TImplicitObjectScaled<FImplicitCapsule3>& ImplicitScaled = ImplicitObject->GetObjectChecked<TImplicitObjectScaled<FImplicitCapsule3>>(); check(ImplicitScaled.Object()); const FImplicitCapsule3& ImplicitCapsule = *ImplicitScaled.GetUnscaledObject(); ensure(FVector::DistSquared(ComponentToClothTransform.GetScale3D(), FVector(ImplicitScaled.GetScale())) < UE_KINDA_SMALL_NUMBER); AddCapsule(ImplicitCapsule, ComponentToClothTransform, ImplicitScaled.GetScale()); UE_LOGF(LogSkeletalMesh, Verbose, "Found Scaled Capsule cloth environmental collision in [%ls]", *OwnerDebugName); bHasSimpleCollision = true; } break; case ImplicitObjectType::IsScaled | ImplicitObjectType::Convex: { const TImplicitObjectScaled<FImplicitConvex3>& ImplicitScaled = ImplicitObject->GetObjectChecked<TImplicitObjectScaled<FImplicitConvex3>>(); check(ImplicitScaled.Object()); const FImplicitConvex3& ImplicitConvex = *ImplicitScaled.GetUnscaledObject(); ensure(FVector::DistSquared(ComponentToClothTransform.GetScale3D(), FVector(ImplicitScaled.GetScale())) < UE_KINDA_SMALL_NUMBER); AddConvex(ImplicitConvex, ComponentToClothTransform.ToMatrixWithScale()); UE_LOGF(LogSkeletalMesh, Verbose, "Found Scaled Convex cloth environmental collision in [%ls]", *OwnerDebugName); bHasSimpleCollision = true; } break; // Triangle mesh case ImplicitObjectType::TriangleMesh: case ImplicitObjectType::IsInstanced | ImplicitObjectType::TriangleMesh: case ImplicitObjectType::IsScaled | ImplicitObjectType::TriangleMesh: // TODO: We could eventually want to collide cloth against triangle meshes, // however the concept of simple vs complex shape might need to be clarified // as it currently iterates over all shape to discard the triangle mesh ones. UE_LOGF(LogSkeletalMesh, Verbose, "Found unusable Triangle Mesh cloth environmental collision in [%ls]", *OwnerDebugName); break; default: UE_LOGF(LogSkeletalMesh, Verbose, "Found unsupported collision type during environmental collision with the cloth in [%ls]", *OwnerDebugName); break; } } bSuccessfulRead = true; })
```

<a id="sym-1344603"></a>

## FEnvironmentalCollisions::AppendCollisionDataFromEnvironment::FEnvironmentCollisionConfig::FEnvironmentCollisionConfig

Source/Runtime/Engine/Private/PhysicsEngine/EnvironmentalCollisions.cpp, строка 29 · function

```
FEnvironmentalCollisions::AppendCollisionDataFromEnvironment::FEnvironmentCollisionConfig::FEnvironmentCollisionConfig()
```

AST · строки 29–37

```
31 Если (GConfig)
33   Вызывает GConfig->GetFloat(TEXT("ClothSettings"), TEXT("EnvironmentCollisionPadding"), Padding, GEngineIni)
34   Вызывает GConfig->GetFloat(TEXT("ClothSettings"), TEXT("EnvironmentCollisionThickness"), Thickness, GEngineIni)
35   Вызывает GConfig->GetInt(TEXT("ClothSettings"), TEXT("EnvironmentCollisionMaxShapes"), MaxShapes, GEngineIni)
```

<a id="sym-1344604"></a>

## FEnvironmentalCollisions::AppendCollisionDataFromEnvironment::__anonddb3b5810102

Source/Runtime/Engine/Private/PhysicsEngine/EnvironmentalCollisions.cpp, строка 100 · function

```
FEnvironmentalCollisions::AppendCollisionDataFromEnvironment::__anonddb3b5810102(const FPhysicsActorHandle& Actor)
```

Лямбда AST · строки 100–366

```
99 Захват лямбды — [&]
102 Объявляет — const FTransform ComponentToClothBaseTransform = bUseResolvedComponent ? ResolvedComponent->GetComponentTransform() * ClothComponentTransform.Inverse() : FPhysicsInterface::GetTransform_AssumesLocked(Actor) * ClothComponentTransform.Inverse();
104 Объявляет — TArray<FPhysicsShapeHandle> AllShapes;
105 Объявляет — const int32 NumSyncShapes = BodyInstToUse->GetAllShapes_AssumesLocked(AllShapes);
107 Если (NumSyncShapes == 0 || NumSyncShapes > EnvironmentCollisionConfig.MaxShapes)
110   Завершает вызов без значения
113 Объявляет — using namespace Chaos;
115 Объявляет — const FReal Thickness = (FReal)EnvironmentCollisionConfig.Thickness;
117 Объявляет — auto AddSphere = [&CollisionData](const FImplicitSphere3& ImplicitSphere, const FTransform& ComponentToClothTransform, const FVec3& Scale = FVec3::OneVector) { CollisionData.Spheres.Emplace( ImplicitSphere.GetRadiusf() * Scale.X, // Assumes uniform scale ComponentToClothTransform.TransformPosition(FVec3(ImplicitSphere.GetCenterf()))); };
124 Объявляет — auto AddBox = [&CollisionData, Thickness](const FImplicitBox3& ImplicitBox, const FTransform& ComponentToClothTransform, const FVec3& Scale = FVec3::OneVector) { CollisionData.Boxes.Emplace( ComponentToClothTransform.TransformPosition(ImplicitBox.GetCenter()), ComponentToClothTransform.GetRotation(), ImplicitBox.Extents() * Scale * (FReal)0.5 + Thickness); };
132 Объявляет — auto AddCapsule = [&CollisionData](const FImplicitCapsule3& ImplicitCapsule, const FTransform& ComponentToClothTransform, const FVec3& Scale = FVec3::OneVector) { const int32 BaseSphereIndex = CollisionData.Spheres.Num(); const FReal Radius = ImplicitCapsule.GetRadiusf() * Scale.X; // Assumes uniform scale const FReal HalfHeight = ImplicitCapsule.GetHeightf() * (FReal)0.5; const FVector TransformedAxis = ComponentToClothTransform.TransformVectorNoScale(FVec3(ImplicitCapsule.GetAxisf())); const FVector HalfSegment = TransformedAxis * HalfHeight * Scale.X; // Assumes uniform scale const FVector TransformedCenter = ComponentToClothTransform.TransformPosition(FVec3(ImplicitCapsule.GetCenterf())); CollisionData.Spheres.Emplace(Radius, TransformedCenter + HalfSegment); CollisionData.Spheres.Emplace(Radius, TransformedCenter - HalfSegment); CollisionData.SphereConnections.Emplace(BaseSphereIndex, BaseSphereIndex + 1); };
148 Объявляет — auto AddConvex = [&CollisionData, Thickness](const FImplicitConvex3& ImplicitConvex, const FMatrix& ComponentToClothMatrix, const FVec3* const Scale = nullptr) { TArray<FClothCollisionPrim_ConvexFace> Faces; const int32 NumPlanes = ImplicitConvex.NumPlanes(); Faces.SetNum(NumPlanes); TArray<FVector> SurfacePoints; const int32 NumSurfacePoints = ImplicitConvex.NumVertices(); SurfacePoints.SetNumUninitialized(NumSurfacePoints); TArray<TArray<int32, TInlineAllocator<4>>, TInlineAllocator<16>> PointFaces; PointFaces.SetNum(NumSurfacePoints); for (int32 FaceIndex = 0; FaceIndex < NumPlanes; ++FaceIndex) { const TPlaneConcrete<FReal, 3>& Plane = ImplicitConvex.GetPlane(FaceIndex); const FVec3& Normal = Plane.Normal(); const FVec3 Base = Plane.X() + Normal * (FReal)Thickness; Faces[FaceIndex].Plane = FPlane(FVector(Base), FVector(Normal)).TransformBy(ComponentToClothMatrix); const int32 NumFaceIndices = ImplicitConvex.NumPlaneVertices(FaceIndex); Faces[FaceIndex].Indices.SetNumUninitialized(NumFaceIndices); for (int32 Index = 0; Index < NumFaceIndices; ++Index) { const int32 PointIndex = ImplicitConvex.GetPlaneVertex(FaceIndex, Index); Faces[FaceIndex].Indices[Index] = PointIndex; if (ensure(PointFaces.IsValidIndex(PointIndex))) { PointFaces[PointIndex].Add(FaceIndex); } } } for (int32 PointIndex = 0; PointIndex < NumSurfacePoints; ++PointIndex) { if (ensure(PointFaces[PointIndex].Num() >= 3)) { const int32 Index0 = PointFaces[PointIndex][0]; const int32 Index1 = PointFaces[PointIndex][1]; const int32 Index2 = PointFaces[PointIndex][2]; if (!FMath::IntersectPlanes3(SurfacePoints[PointIndex], Faces[Index0].Plane, Faces[Index1].Plane, Faces[Index2].Plane)) { SurfacePoints[PointIndex] = ComponentToClothMatrix.TransformPosition(FVector(ImplicitConvex.GetVertex(PointIndex))); } } else { SurfacePoints[PointIndex] = ComponentToClothMatrix.TransformPosition(FVector(ImplicitConvex.GetVertex(PointIndex))); } } CollisionData.Convexes.Emplace(MoveTemp(Faces), MoveTemp(SurfacePoints)); };
206 Объявляет — bool bHasSimpleCollision = false;
208 Перебор — for (FPhysicsShapeHandle& ShapeHandle : AllShapes)
210   Объявляет — FTransform ComponentToClothTransform = ComponentToClothBaseTransform;
212   Объявляет — const FImplicitObject* ImplicitObject = &ShapeHandle.GetGeometry();
213   Объявляет — EImplicitObjectType ImplicitType = ImplicitObject->GetType();
216   Если (ImplicitType == ImplicitObjectType::Transformed)
218     Объявляет — const TImplicitObjectTransformed<FReal, 3>& ImplicitTransformed = ImplicitObject->GetObjectChecked<TImplicitObjectTransformed<FReal, 3>>();
219     Записывает в ImplicitObject значение ImplicitTransformed.GetTransformedObject()
220     Записывает в ImplicitType значение ImplicitObject->GetType()
222     Записывает в ComponentToClothTransform значение ImplicitTransformed.GetTransform() * ComponentToClothTransform
223     Вызывает UE_LOGF(LogSkeletalMesh, Verbose, "Found transformed environmental collision")
226   Выбор ветви — switch (ImplicitType)
229     Ветка ImplicitObjectType::Sphere
231       Объявляет — const FImplicitSphere3& ImplicitSphere = ImplicitObject->GetObjectChecked<FImplicitSphere3>();
231       Операция — ;
232       Вызывает AddSphere(ImplicitSphere, ComponentToClothTransform)
234       Вызывает UE_LOGF(LogSkeletalMesh, Verbose, "Found Sphere cloth environmental collision in [%ls]", *OwnerDebugName)
235       Записывает в bHasSimpleCollision значение true
236       Выходит из ближайшего цикла или switch — break;
237     Ветка ImplicitObjectType::Box
239       Объявляет — const FImplicitBox3& ImplicitBox = ImplicitObject->GetObjectChecked<FImplicitBox3>();
240       Вызывает AddBox(ImplicitBox, ComponentToClothTransform)
242       Вызывает UE_LOGF(LogSkeletalMesh, Verbose, "Found Box cloth environmental collision in [%ls]", *OwnerDebugName)
243       Записывает в bHasSimpleCollision значение true
244       Выходит из ближайшего цикла или switch — break;
245     Ветка ImplicitObjectType::Capsule
247       Объявляет — const FImplicitCapsule3& ImplicitCapsule = ImplicitObject->GetObjectChecked<FImplicitCapsule3>();
248       Вызывает AddCapsule(ImplicitCapsule, ComponentToClothTransform)
249       Вызывает UE_LOGF(LogSkeletalMesh, Verbose, "Found Capsule cloth environmental collision in [%ls]", *OwnerDebugName)
250       Записывает в bHasSimpleCollision значение true
252       Выходит из ближайшего цикла или switch — break;
253     Ветка ImplicitObjectType::Convex
255       Объявляет — const FImplicitConvex3& ImplicitConvex = ImplicitObject->GetObjectChecked<FImplicitConvex3>();
256       Вызывает AddConvex(ImplicitConvex, ComponentToClothTransform.ToMatrixNoScale())
257       Вызывает UE_LOGF(LogSkeletalMesh, Verbose, "Found Convex cloth environmental collision in [%ls]", *OwnerDebugName)
258       Записывает в bHasSimpleCollision значение true
260       Выходит из ближайшего цикла или switch — break;
263     Ветка ImplicitObjectType::IsInstanced | ImplicitObjectType::Sphere
265       Объявляет — const TImplicitObjectInstanced<FImplicitSphere3>& ImplicitInstanced = ImplicitObject->GetObjectChecked<TImplicitObjectInstanced<FImplicitSphere3>>();
266       Вызывает check(ImplicitInstanced.Object())
267       Объявляет — const FImplicitSphere3& ImplicitSphere = *ImplicitInstanced.GetInstancedObject();
268       Вызывает AddSphere(ImplicitSphere, ComponentToClothTransform)
269       Вызывает UE_LOGF(LogSkeletalMesh, Verbose, "Found Instanced Sphere cloth environmental collision in [%ls]", *OwnerDebugName)
270       Записывает в bHasSimpleCollision значение true
272       Выходит из ближайшего цикла или switch — break;
273     Ветка ImplicitObjectType::IsInstanced | ImplicitObjectType::Box
275       Объявляет — const TImplicitObjectInstanced<FImplicitBox3>& ImplicitInstanced = ImplicitObject->GetObjectChecked<TImplicitObjectInstanced<FImplicitBox3>>();
276       Вызывает check(ImplicitInstanced.Object())
277       Объявляет — const FImplicitBox3& ImplicitBox = *ImplicitInstanced.GetInstancedObject();
278       Вызывает AddBox(ImplicitBox, ComponentToClothTransform)
279       Вызывает UE_LOGF(LogSkeletalMesh, Verbose, "Found Instanced Box cloth environmental collision in [%ls]", *OwnerDebugName)
280       Записывает в bHasSimpleCollision значение true
282       Выходит из ближайшего цикла или switch — break;
283     Ветка ImplicitObjectType::IsInstanced | ImplicitObjectType::Capsule
285       Объявляет — const TImplicitObjectInstanced<FImplicitCapsule3>& ImplicitInstanced = ImplicitObject->GetObjectChecked<TImplicitObjectInstanced<FImplicitCapsule3>>();
286       Вызывает check(ImplicitInstanced.Object())
287       Объявляет — const FImplicitCapsule3& ImplicitCapsule = *ImplicitInstanced.GetInstancedObject();
288       Вызывает AddCapsule(ImplicitCapsule, ComponentToClothTransform)
289       Вызывает UE_LOGF(LogSkeletalMesh, Verbose, "Found Instanced Capsule cloth environmental collision in [%ls]", *OwnerDebugName)
290       Записывает в bHasSimpleCollision значение true
292       Выходит из ближайшего цикла или switch — break;
293     Ветка ImplicitObjectType::IsInstanced | ImplicitObjectType::Convex
295       Объявляет — const TImplicitObjectInstanced<FImplicitConvex3>& ImplicitInstanced = ImplicitObject->GetObjectChecked<TImplicitObjectInstanced<FImplicitConvex3>>();
296       Вызывает check(ImplicitInstanced.Object())
297       Объявляет — const FImplicitConvex3& ImplicitConvex = *ImplicitInstanced.GetInstancedObject();
298       Вызывает AddConvex(ImplicitConvex, ComponentToClothTransform.ToMatrixNoScale())
299       Вызывает UE_LOGF(LogSkeletalMesh, Verbose, "Found Instanced Convex cloth environmental collision in [%ls]", *OwnerDebugName)
300       Записывает в bHasSimpleCollision значение true
302       Выходит из ближайшего цикла или switch — break;
305     Ветка ImplicitObjectType::IsScaled | ImplicitObjectType::Sphere
307       Объявляет — const TImplicitObjectScaled<FImplicitSphere3>& ImplicitScaled = ImplicitObject->GetObjectChecked<TImplicitObjectScaled<FImplicitSphere3>>();
308       Вызывает check(ImplicitScaled.Object())
309       Объявляет — const FImplicitSphere3& ImplicitSphere = *ImplicitScaled.GetUnscaledObject();
310       Вызывает ensure(FVector::DistSquared(ComponentToClothTransform.GetScale3D(), FVector(ImplicitScaled.GetScale())) < UE_KINDA_SMALL_NUMBER)
311       Вызывает AddSphere(ImplicitSphere, ComponentToClothTransform, ImplicitScaled.GetScale())
312       Вызывает UE_LOGF(LogSkeletalMesh, Verbose, "Found Scaled Sphere cloth environmental collision in [%ls]", *OwnerDebugName)
313       Записывает в bHasSimpleCollision значение true
315       Выходит из ближайшего цикла или switch — break;
316     Ветка ImplicitObjectType::IsScaled | ImplicitObjectType::Box
318       Объявляет — const TImplicitObjectScaled<FImplicitBox3>& ImplicitScaled = ImplicitObject->GetObjectChecked<TImplicitObjectScaled<FImplicitBox3>>();
319       Вызывает check(ImplicitScaled.Object())
320       Объявляет — const FImplicitBox3& ImplicitBox = *ImplicitScaled.GetUnscaledObject();
321       Вызывает ensure(FVector::DistSquared(ComponentToClothTransform.GetScale3D(), FVector(ImplicitScaled.GetScale())) < UE_KINDA_SMALL_NUMBER)
322       Вызывает AddBox(ImplicitBox, ComponentToClothTransform, ImplicitScaled.GetScale())
323       Вызывает UE_LOGF(LogSkeletalMesh, Verbose, "Found Scaled Box cloth environmental collision in [%ls]", *OwnerDebugName)
324       Записывает в bHasSimpleCollision значение true
326       Выходит из ближайшего цикла или switch — break;
327     Ветка ImplicitObjectType::IsScaled | ImplicitObjectType::Capsule
329       Объявляет — const TImplicitObjectScaled<FImplicitCapsule3>& ImplicitScaled = ImplicitObject->GetObjectChecked<TImplicitObjectScaled<FImplicitCapsule3>>();
330       Вызывает check(ImplicitScaled.Object())
331       Объявляет — const FImplicitCapsule3& ImplicitCapsule = *ImplicitScaled.GetUnscaledObject();
332       Вызывает ensure(FVector::DistSquared(ComponentToClothTransform.GetScale3D(), FVector(ImplicitScaled.GetScale())) < UE_KINDA_SMALL_NUMBER)
333       Вызывает AddCapsule(ImplicitCapsule, ComponentToClothTransform, ImplicitScaled.GetScale())
334       Вызывает UE_LOGF(LogSkeletalMesh, Verbose, "Found Scaled Capsule cloth environmental collision in [%ls]", *OwnerDebugName)
335       Записывает в bHasSimpleCollision значение true
337       Выходит из ближайшего цикла или switch — break;
338     Ветка ImplicitObjectType::IsScaled | ImplicitObjectType::Convex
340       Объявляет — const TImplicitObjectScaled<FImplicitConvex3>& ImplicitScaled = ImplicitObject->GetObjectChecked<TImplicitObjectScaled<FImplicitConvex3>>();
341       Вызывает check(ImplicitScaled.Object())
342       Объявляет — const FImplicitConvex3& ImplicitConvex = *ImplicitScaled.GetUnscaledObject();
343       Вызывает ensure(FVector::DistSquared(ComponentToClothTransform.GetScale3D(), FVector(ImplicitScaled.GetScale())) < UE_KINDA_SMALL_NUMBER)
344       Вызывает AddConvex(ImplicitConvex, ComponentToClothTransform.ToMatrixWithScale())
345       Вызывает UE_LOGF(LogSkeletalMesh, Verbose, "Found Scaled Convex cloth environmental collision in [%ls]", *OwnerDebugName)
346       Записывает в bHasSimpleCollision значение true
348       Выходит из ближайшего цикла или switch — break;
351     Ветка ImplicitObjectType::TriangleMesh
352     Ветка ImplicitObjectType::IsInstanced | ImplicitObjectType::TriangleMesh
353     Ветка ImplicitObjectType::IsScaled | ImplicitObjectType::TriangleMesh
357       Вызывает UE_LOGF(LogSkeletalMesh, Verbose, "Found unusable Triangle Mesh cloth environmental collision in [%ls]", *OwnerDebugName)
358       Выходит из ближайшего цикла или switch — break;
360     Ветка default
361       Вызывает UE_LOGF(LogSkeletalMesh, Verbose, "Found unsupported collision type during environmental collision with the cloth in [%ls]", *OwnerDebugName)
362       Выходит из ближайшего цикла или switch — break;
365 Записывает в bSuccessfulRead значение true
```

<a id="sym-1344605"></a>

## FEnvironmentalCollisions::AppendCollisionDataFromEnvironment::__anonddb3b5810102::__anonddb3b5810202

Source/Runtime/Engine/Private/PhysicsEngine/EnvironmentalCollisions.cpp, строка 118 · function

```
FEnvironmentalCollisions::AppendCollisionDataFromEnvironment::__anonddb3b5810102::__anonddb3b5810202(const FImplicitSphere3& ImplicitSphere, const FTransform& ComponentToClothTransform, const FVec3& Scale = FVec3::OneVector)
```

Лямбда AST · строки 118–122

```
117 Захват лямбды — [&CollisionData]
119 Вызывает CollisionData.Spheres.Emplace( ImplicitSphere.GetRadiusf() * Scale.X, // Assumes uniform scale ComponentToClothTransform.TransformPosition(FVec3(ImplicitSphere.GetCenterf())))
```

<a id="sym-1344606"></a>

## FEnvironmentalCollisions::AppendCollisionDataFromEnvironment::__anonddb3b5810102::__anonddb3b5810302

Source/Runtime/Engine/Private/PhysicsEngine/EnvironmentalCollisions.cpp, строка 125 · function

```
FEnvironmentalCollisions::AppendCollisionDataFromEnvironment::__anonddb3b5810102::__anonddb3b5810302(const FImplicitBox3& ImplicitBox, const FTransform& ComponentToClothTransform, const FVec3& Scale = FVec3::OneVector)
```

Лямбда AST · строки 125–130

```
124 Захват лямбды — [&CollisionData, Thickness]
126 Вызывает CollisionData.Boxes.Emplace( ComponentToClothTransform.TransformPosition(ImplicitBox.GetCenter()), ComponentToClothTransform.GetRotation(), ImplicitBox.Extents() * Scale * (FReal)0.5 + Thickness)
```

<a id="sym-1344607"></a>

## FEnvironmentalCollisions::AppendCollisionDataFromEnvironment::__anonddb3b5810102::__anonddb3b5810402

Source/Runtime/Engine/Private/PhysicsEngine/EnvironmentalCollisions.cpp, строка 133 · function

```
FEnvironmentalCollisions::AppendCollisionDataFromEnvironment::__anonddb3b5810102::__anonddb3b5810402(const FImplicitCapsule3& ImplicitCapsule, const FTransform& ComponentToClothTransform, const FVec3& Scale = FVec3::OneVector)
```

Лямбда AST · строки 133–146

```
132 Захват лямбды — [&CollisionData]
134 Объявляет — const int32 BaseSphereIndex = CollisionData.Spheres.Num();
136 Объявляет — const FReal Radius = ImplicitCapsule.GetRadiusf() * Scale.X;
137 Объявляет — const FReal HalfHeight = ImplicitCapsule.GetHeightf() * (FReal)0.5;
138 Объявляет — const FVector TransformedAxis = ComponentToClothTransform.TransformVectorNoScale(FVec3(ImplicitCapsule.GetAxisf()));
139 Объявляет — const FVector HalfSegment = TransformedAxis * HalfHeight * Scale.X;
140 Объявляет — const FVector TransformedCenter = ComponentToClothTransform.TransformPosition(FVec3(ImplicitCapsule.GetCenterf()));
142 Вызывает CollisionData.Spheres.Emplace(Radius, TransformedCenter + HalfSegment)
143 Вызывает CollisionData.Spheres.Emplace(Radius, TransformedCenter - HalfSegment)
145 Вызывает CollisionData.SphereConnections.Emplace(BaseSphereIndex, BaseSphereIndex + 1)
```

<a id="sym-1344608"></a>

## FEnvironmentalCollisions::AppendCollisionDataFromEnvironment::__anonddb3b5810102::__anonddb3b5810502

Source/Runtime/Engine/Private/PhysicsEngine/EnvironmentalCollisions.cpp, строка 149 · function

```
FEnvironmentalCollisions::AppendCollisionDataFromEnvironment::__anonddb3b5810102::__anonddb3b5810502(const FImplicitConvex3& ImplicitConvex, const FMatrix& ComponentToClothMatrix, const FVec3* const Scale = nullptr)
```

Лямбда AST · строки 149–204

```
148 Захват лямбды — [&CollisionData, Thickness]
150 Объявляет — TArray<FClothCollisionPrim_ConvexFace> Faces;
151 Объявляет — const int32 NumPlanes = ImplicitConvex.NumPlanes();
152 Вызывает Faces.SetNum(NumPlanes)
154 Объявляет — TArray<FVector> SurfacePoints;
155 Объявляет — const int32 NumSurfacePoints = ImplicitConvex.NumVertices();
156 Вызывает SurfacePoints.SetNumUninitialized(NumSurfacePoints)
158 Объявляет — TArray<TArray<int32, TInlineAllocator<4>>, TInlineAllocator<16>> PointFaces;
159 Вызывает PointFaces.SetNum(NumSurfacePoints)
161 Цикл — for (int32 FaceIndex = 0; FaceIndex < NumPlanes; ++FaceIndex)
163   Объявляет — const TPlaneConcrete<FReal, 3>& Plane = ImplicitConvex.GetPlane(FaceIndex);
164   Объявляет — const FVec3& Normal = Plane.Normal();
165   Объявляет — const FVec3 Base = Plane.X() + Normal * (FReal)Thickness;
167   Записывает в Faces[FaceIndex].Plane значение FPlane(FVector(Base), FVector(Normal)).TransformBy(ComponentToClothMatrix)
169   Объявляет — const int32 NumFaceIndices = ImplicitConvex.NumPlaneVertices(FaceIndex);
170   Вызывает Faces[FaceIndex].Indices.SetNumUninitialized(NumFaceIndices)
172   Цикл — for (int32 Index = 0; Index < NumFaceIndices; ++Index)
174     Объявляет — const int32 PointIndex = ImplicitConvex.GetPlaneVertex(FaceIndex, Index);
175     Записывает в Faces[FaceIndex].Indices[Index] значение PointIndex
177     Если (ensure(PointFaces.IsValidIndex(PointIndex)))
179       Вызывает PointFaces[PointIndex].Add(FaceIndex)
184 Цикл — for (int32 PointIndex = 0; PointIndex < NumSurfacePoints; ++PointIndex)
186   Если (ensure(PointFaces[PointIndex].Num() >= 3))
188     Объявляет — const int32 Index0 = PointFaces[PointIndex][0];
189     Объявляет — const int32 Index1 = PointFaces[PointIndex][1];
190     Объявляет — const int32 Index2 = PointFaces[PointIndex][2];
192     Если (!FMath::IntersectPlanes3(SurfacePoints[PointIndex], Faces[Index0].Plane, Faces[Index1].Plane, Faces[Index2].Plane))
194       Записывает в SurfacePoints[PointIndex] значение ComponentToClothMatrix.TransformPosition(FVector(ImplicitConvex.GetVertex(PointIndex)))
197   Иначе
199     Записывает в SurfacePoints[PointIndex] значение ComponentToClothMatrix.TransformPosition(FVector(ImplicitConvex.GetVertex(PointIndex)))
203 Вызывает CollisionData.Convexes.Emplace(MoveTemp(Faces), MoveTemp(SurfacePoints))
```

<a id="sym-1344609"></a>

## UChaosBlueprintLibrary::GetEventRelayFromContext

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosBlueprintLibrary.cpp, строка 8 · function

```
const UChaosEventRelay * UChaosBlueprintLibrary::GetEventRelayFromContext(UObject * ContextObject)
```

AST · строки 8–19

```
10 Если (GEngine && ContextObject)
12   Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(ContextObject, EGetWorldErrorMode::ReturnNull);
13   Если (World)
15     Возвращает World->GetChaosEventRelay()
18 Возвращает nullptr
```

<a id="sym-1344610"></a>

## Chaos::Cooking::CopyUpdatedFaceRemapFromTriangleMesh

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosCooking.cpp, строка 16 · function

```
void Chaos::Cooking::CopyUpdatedFaceRemapFromTriangleMesh(const Chaos::FTriangleMeshImplicitObject & TriangleMesh,TArray<int32> & OutFaceRemap)
```

AST · строки 16–22

```
18 Цикл — for (int32 TriangleIndex = 0; TriangleIndex < OutFaceRemap.Num(); TriangleIndex++)
20   Записывает в OutFaceRemap[TriangleIndex] значение TriangleMesh.GetExternalFaceIndexFromInternal(TriangleIndex)
```

<a id="sym-1344611"></a>

## Chaos::Cooking::BuildSingleTrimesh

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosCooking.cpp, строка 24 · function

```
Chaos::FTriangleMeshImplicitObjectPtr Chaos::Cooking::BuildSingleTrimesh(const FTriMeshCollisionData & Desc,TArray<int32> & OutFaceRemap,TArray<int32> & OutVertexRemap)
```

AST · строки 24–163

```
26 Если (Desc.Vertices.Num() == 0)
28   Возвращает nullptr
31 Объявляет — TArray<FVector3f> FinalVerts = Desc.Vertices;
34 Объявляет — TArray<int32> FinalIndices;
35 Вызывает FinalIndices.Reserve(Desc.Indices.Num() * 3)
36 Перебор — for(const FTriIndices& Tri : Desc.Indices)
41   Вызывает FinalIndices.Add(Desc.bFlipNormals ? Tri.v1 : Tri.v0)
42   Вызывает FinalIndices.Add(Desc.bFlipNormals ? Tri.v0 : Tri.v1)
43   Вызывает FinalIndices.Add(Tri.v2)
46 Если (EnableMeshClean)
48   Вызывает Chaos::CleanTrimesh(FinalVerts, FinalIndices, &OutFaceRemap, &OutVertexRemap)
52 Объявляет — Chaos::FTriangleMeshImplicitObject::ParticlesType TriMeshParticles;
53 Вызывает TriMeshParticles.AddParticles(FinalVerts.Num())
55 Объявляет — const int32 NumVerts = FinalVerts.Num();
56 Цикл — for(int32 VertIndex = 0; VertIndex < NumVerts; ++VertIndex)
58   Вызывает TriMeshParticles.SetX(VertIndex, FinalVerts[VertIndex])
62 Объявляет — auto LambdaHelper = [&Desc, &FinalVerts, &FinalIndices, &TriMeshParticles, &OutFaceRemap, &OutVertexRemap](auto& Triangles) -> Chaos::FTriangleMeshImplicitObjectPtr { const int32 NumTriangles = FinalIndices.Num() / 3; bool bHasMaterials = Desc.MaterialIndices.Num() > 0; TArray<uint16> MaterialIndices; if(bHasMaterials) { MaterialIndices.Reserve(NumTriangles); } // Need to rebuild face remap array, in case there are any invalid triangles TArray<int32> OldFaceRemap = MoveTemp(OutFaceRemap); OutFaceRemap.Reserve(OldFaceRemap.Num()); Triangles.Reserve(NumTriangles); for(int32 TriangleIndex = 0; TriangleIndex < NumTriangles; ++TriangleIndex) { // Only add this triangle if it is valid const int32 BaseIndex = TriangleIndex * 3; const bool bIsValidTriangle = Chaos::FConvexBuilder::IsValidTriangle( FinalVerts[FinalIndices[BaseIndex]], FinalVerts[FinalIndices[BaseIndex + 1]], FinalVerts[FinalIndices[BaseIndex + 2]]); // TODO: Figure out a proper way to handle this. Could these edges get sewn together? Is this important? //if (ensureMsgf(bIsValidTriangle, TEXT("FChaosDerivedDataCooker::BuildTriangleMeshes(): Trimesh attempted cooked with invalid triangle!"))); if(bIsValidTriangle) { Triangles.Add(Chaos::TVector<int32, 3>(FinalIndices[BaseIndex], FinalIndices[BaseIndex + 1], FinalIndices[BaseIndex + 2])); if (!OldFaceRemap.IsEmpty()) { OutFaceRemap.Add(OldFaceRemap[TriangleIndex]); } if(bHasMaterials) { if(EnableMeshClean) { if(!ensure(OldFaceRemap.IsValidIndex(TriangleIndex))) { MaterialIndices.Empty(); bHasMaterials = false; } else { const int32 OriginalIndex = OldFaceRemap[TriangleIndex]; if(ensure(Desc.MaterialIndices.IsValidIndex(OriginalIndex))) { MaterialIndices.Add(Desc.MaterialIndices[OriginalIndex]); } else { MaterialIndices.Empty(); bHasMaterials = false; } } } else { if(ensure(Desc.MaterialIndices.IsValidIndex(TriangleIndex))) { MaterialIndices.Add(Desc.MaterialIndices[TriangleIndex]); } else { MaterialIndices.Empty(); bHasMaterials = false; } } } } } TUniquePtr<TArray<int32>> OutFaceRemapPtr = MakeUnique<TArray<int32>>(OutFaceRemap); TUniquePtr<TArray<int32>> OutVertexRemapPtr = Chaos::TriMeshPerPolySupport ? MakeUnique<TArray<int32>>(OutVertexRemap) : nullptr; Chaos::FTriangleMeshImplicitObject::FBuildSettings MeshBuildSettings; MeshBuildSettings.PerFaceBounds = Desc.bReducedMemoryRepresentation ? Chaos::FTrimeshBVH::EPerFaceBoundsRepresentation::Byte : Chaos::FTrimeshBVH::EPerFaceBoundsRepresentation::VectorizedFloat; constexpr bool bCullsBackFaceRaycast = false; Chaos::FTriangleMeshImplicitObjectPtr TriangleMesh( new Chaos::FTriangleMeshImplicitObject(MoveTemp(TriMeshParticles), MoveTemp(Triangles), MoveTemp(MaterialIndices), MoveTemp(OutFaceRemapPtr), MoveTemp(OutVertexRemapPtr), bCullsBackFaceRaycast, MeshBuildSettings)); // Propagate remapped indices from the FTriangleMeshImplicitObject back to the remap array CopyUpdatedFaceRemapFromTriangleMesh(*TriangleMesh.GetReference(), OutFaceRemap); return TriangleMesh; };
153 Если (FinalVerts.Num() < TNumericLimits<uint16>::Max())
155   Объявляет — TArray<Chaos::TVector<uint16, 3>> TrianglesSmallIdx;
156   Возвращает LambdaHelper(TrianglesSmallIdx)
158 Иначе
160   Объявляет — TArray<Chaos::TVector<int32, 3>> TrianglesLargeIdx;
161   Возвращает LambdaHelper(TrianglesLargeIdx)
```

<a id="sym-1344612"></a>

## Chaos::Cooking::BuildSingleTrimesh::__anon44f7eef50102

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosCooking.cpp, строка 63 · function

```
Chaos::FTriangleMeshImplicitObjectPtr Chaos::Cooking::BuildSingleTrimesh::__anon44f7eef50102(auto& Triangles)
```

Лямбда AST · строки 63–151

```
62 Захват лямбды — [&Desc, &FinalVerts, &FinalIndices, &TriMeshParticles, &OutFaceRemap, &OutVertexRemap]
64 Объявляет — const int32 NumTriangles = FinalIndices.Num() / 3;
65 Объявляет — bool bHasMaterials = Desc.MaterialIndices.Num() > 0;
66 Объявляет — TArray<uint16> MaterialIndices;
68 Если (bHasMaterials)
70   Вызывает MaterialIndices.Reserve(NumTriangles)
74 Объявляет — TArray<int32> OldFaceRemap = MoveTemp(OutFaceRemap);
75 Вызывает OutFaceRemap.Reserve(OldFaceRemap.Num())
77 Вызывает Triangles.Reserve(NumTriangles)
78 Цикл — for(int32 TriangleIndex = 0; TriangleIndex < NumTriangles; ++TriangleIndex)
81   Объявляет — const int32 BaseIndex = TriangleIndex * 3;
82   Объявляет — const bool bIsValidTriangle = Chaos::FConvexBuilder::IsValidTriangle( FinalVerts[FinalIndices[BaseIndex]], FinalVerts[FinalIndices[BaseIndex + 1]], FinalVerts[FinalIndices[BaseIndex + 2]]);
89   Если (bIsValidTriangle)
91     Вызывает Triangles.Add(Chaos::TVector<int32, 3>(FinalIndices[BaseIndex], FinalIndices[BaseIndex + 1], FinalIndices[BaseIndex + 2]))
92     Если (!OldFaceRemap.IsEmpty())
94       Вызывает OutFaceRemap.Add(OldFaceRemap[TriangleIndex])
97     Если (bHasMaterials)
99       Если (EnableMeshClean)
101         Если (!ensure(OldFaceRemap.IsValidIndex(TriangleIndex)))
103           Вызывает MaterialIndices.Empty()
104           Записывает в bHasMaterials значение false
106         Иначе
108           Объявляет — const int32 OriginalIndex = OldFaceRemap[TriangleIndex];
110           Если (ensure(Desc.MaterialIndices.IsValidIndex(OriginalIndex)))
112             Вызывает MaterialIndices.Add(Desc.MaterialIndices[OriginalIndex])
114           Иначе
116             Вызывает MaterialIndices.Empty()
117             Записывает в bHasMaterials значение false
121       Иначе
123         Если (ensure(Desc.MaterialIndices.IsValidIndex(TriangleIndex)))
125           Вызывает MaterialIndices.Add(Desc.MaterialIndices[TriangleIndex])
127         Иначе
129           Вызывает MaterialIndices.Empty()
130           Записывает в bHasMaterials значение false
138 Объявляет — TUniquePtr<TArray<int32>> OutFaceRemapPtr = MakeUnique<TArray<int32>>(OutFaceRemap);
139 Объявляет — TUniquePtr<TArray<int32>> OutVertexRemapPtr = Chaos::TriMeshPerPolySupport ? MakeUnique<TArray<int32>>(OutVertexRemap) : nullptr;
141 Объявляет — Chaos::FTriangleMeshImplicitObject::FBuildSettings MeshBuildSettings;
142 Записывает в MeshBuildSettings.PerFaceBounds значение Desc.bReducedMemoryRepresentation ? Chaos::FTrimeshBVH::EPerFaceBoundsRepresentation::Byte : Chaos::FTrimeshBVH::EPerFaceBoundsRepresentation::VectorizedFloat
143 Объявляет — constexpr bool bCullsBackFaceRaycast = false;
144 Объявляет — Chaos::FTriangleMeshImplicitObjectPtr TriangleMesh( new Chaos::FTriangleMeshImplicitObject(MoveTemp(TriMeshParticles), MoveTemp(Triangles), MoveTemp(MaterialIndices), MoveTemp(OutFaceRemapPtr), MoveTemp(OutVertexRemapPtr), bCullsBackFaceRaycast, MeshBuildSettings));
148 Вызывает CopyUpdatedFaceRemapFromTriangleMesh(*TriangleMesh.GetReference(), OutFaceRemap)
150 Возвращает TriangleMesh
```

<a id="sym-1344613"></a>

## Chaos::Cooking::BuildConvexMeshes

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosCooking.cpp, строка 165 · function

```
void Chaos::Cooking::BuildConvexMeshes(TArray<Chaos::FImplicitObjectPtr> & OutConvexMeshes,const FCookBodySetupInfo & InParams)
```

AST · строки 165–210

```
167 Объявляет — using namespace Chaos;
168 Объявляет — auto BuildConvexFromVerts = [](TArray<Chaos::FImplicitObjectPtr>& OutConvexes, const TArray<TArray<FVector>>& InMeshVerts, const bool bMirrored) { for(const TArray<FVector>& HullVerts : InMeshVerts) { const int32 NumHullVerts = HullVerts.Num(); if(NumHullVerts == 0) { continue; } // Calculate the margin to apply to the convex - it depends on overall dimensions FAABB3 Bounds = FAABB3::EmptyAABB(); for(int32 VertIndex = 0; VertIndex < NumHullVerts; ++VertIndex) { const FVector& HullVert = HullVerts[VertIndex]; Bounds.GrowToInclude(HullVert); } // Create the corner vertices for the convex TArray<FConvex::FVec3Type> ConvexVertices; ConvexVertices.SetNumZeroed(NumHullVerts); for(int32 VertIndex = 0; VertIndex < NumHullVerts; ++VertIndex) { const FVector& HullVert = HullVerts[VertIndex]; ConvexVertices[VertIndex] = FConvex::FVec3Type(bMirrored ? -HullVert.X : HullVert.X, HullVert.Y, HullVert.Z); } // Margin is always zero on convex shapes - they are intended to be instanced OutConvexes.Emplace(new Chaos::FConvex(ConvexVertices, 0.0f)); } };
201 Если (InParams.bCookNonMirroredConvex)
203   Вызывает BuildConvexFromVerts(OutConvexMeshes, InParams.NonMirroredConvexVertices, false)
206 Если (InParams.bCookMirroredConvex)
208   Вызывает BuildConvexFromVerts(OutConvexMeshes, InParams.MirroredConvexVertices, true)
```

<a id="sym-1344614"></a>

## Chaos::Cooking::BuildConvexMeshes::__anon44f7eef50202

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosCooking.cpp, строка 169 · function

```
Chaos::Cooking::BuildConvexMeshes::__anon44f7eef50202(TArray<Chaos::FImplicitObjectPtr>& OutConvexes, const TArray<TArray<FVector>>& InMeshVerts, const bool bMirrored)
```

Лямбда AST · строки 169–199

```
168 Захват лямбды — []
170 Перебор — for(const TArray<FVector>& HullVerts : InMeshVerts)
172   Объявляет — const int32 NumHullVerts = HullVerts.Num();
173   Если (NumHullVerts == 0)
175     Переходит к следующей итерации — continue;
179   Объявляет — FAABB3 Bounds = FAABB3::EmptyAABB();
180   Цикл — for(int32 VertIndex = 0; VertIndex < NumHullVerts; ++VertIndex)
182     Объявляет — const FVector& HullVert = HullVerts[VertIndex];
183     Вызывает Bounds.GrowToInclude(HullVert)
187   Объявляет — TArray<FConvex::FVec3Type> ConvexVertices;
188   Вызывает ConvexVertices.SetNumZeroed(NumHullVerts)
190   Цикл — for(int32 VertIndex = 0; VertIndex < NumHullVerts; ++VertIndex)
192     Объявляет — const FVector& HullVert = HullVerts[VertIndex];
193     Записывает в ConvexVertices[VertIndex] значение FConvex::FVec3Type(bMirrored ? -HullVert.X : HullVert.X, HullVert.Y, HullVert.Z)
197   Вызывает OutConvexes.Emplace(new Chaos::FConvex(ConvexVertices, 0.0f))
```

<a id="sym-1344615"></a>

## Chaos::Cooking::BuildTriangleMeshes

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosCooking.cpp, строка 212 · function

```
void Chaos::Cooking::BuildTriangleMeshes(TArray<Chaos::FTriangleMeshImplicitObjectPtr> & OutTriangleMeshes,TArray<int32> & OutFaceRemap,TArray<int32> & OutVertexRemap,const FCookBodySetupInfo & InParams)
```

AST · строки 212–363

```
214 Если (!InParams.bCookTriMesh)
216   Завершает вызов без значения
219 Объявляет — TArray<FVector3f> FinalVerts = InParams.TriangleMeshDesc.Vertices;
222 Объявляет — TArray<int32> FinalIndices;
223 Вызывает FinalIndices.Reserve(InParams.TriangleMeshDesc.Indices.Num() * 3)
224 Перебор — for(const FTriIndices& Tri : InParams.TriangleMeshDesc.Indices)
229   Вызывает FinalIndices.Add(InParams.TriangleMeshDesc.bFlipNormals ? Tri.v1 : Tri.v0)
230   Вызывает FinalIndices.Add(InParams.TriangleMeshDesc.bFlipNormals ? Tri.v0 : Tri.v1)
231   Вызывает FinalIndices.Add(Tri.v2)
234 Если (EnableMeshClean)
236   Вызывает Chaos::CleanTrimesh(FinalVerts, FinalIndices, &OutFaceRemap, &OutVertexRemap)
240 Объявляет — Chaos::FTriangleMeshImplicitObject::ParticlesType TriMeshParticles;
241 Вызывает TriMeshParticles.AddParticles(FinalVerts.Num())
243 Объявляет — const int32 NumVerts = FinalVerts.Num();
244 Цикл — for(int32 VertIndex = 0; VertIndex < NumVerts; ++VertIndex)
246   Вызывает TriMeshParticles.SetX(VertIndex, FinalVerts[VertIndex])
250 Объявляет — const int32 NumTriangles = FinalIndices.Num() / 3;
251 Объявляет — bool bHasMaterials = InParams.TriangleMeshDesc.MaterialIndices.Num() > 0;
252 Объявляет — TArray<uint16> MaterialIndices;
254 Объявляет — auto LambdaHelper = [&](auto& Triangles) { if(bHasMaterials) { MaterialIndices.Reserve(NumTriangles); } // Need to rebuild face remap array, in case there are any invalid triangles TArray<int32> OldFaceRemap = MoveTemp(OutFaceRemap); OutFaceRemap.Reserve(OldFaceRemap.Num()); Triangles.Reserve(NumTriangles); for(int32 TriangleIndex = 0; TriangleIndex < NumTriangles; ++TriangleIndex) { // Only add this triangle if it is valid const int32 BaseIndex = TriangleIndex * 3; const bool bIsValidTriangle = Chaos::FConvexBuilder::IsValidTriangle( FinalVerts[FinalIndices[BaseIndex]], FinalVerts[FinalIndices[BaseIndex + 1]], FinalVerts[FinalIndices[BaseIndex + 2]]); // TODO: Figure out a proper way to handle this. Could these edges get sewn together? Is this important? //if (ensureMsgf(bIsValidTriangle, TEXT("FChaosDerivedDataCooker::BuildTriangleMeshes(): Trimesh attempted cooked with invalid triangle!"))); if(bIsValidTriangle) { Triangles.Add(Chaos::TVector<int32, 3>(FinalIndices[BaseIndex], FinalIndices[BaseIndex + 1], FinalIndices[BaseIndex + 2])); if (OldFaceRemap.Num()) { OutFaceRemap.Add(OldFaceRemap[TriangleIndex]); } if(bHasMaterials) { if(EnableMeshClean) { if(!ensure(OldFaceRemap.IsValidIndex(TriangleIndex))) { MaterialIndices.Empty(); bHasMaterials = false; } else { const int32 OriginalIndex = OldFaceRemap[TriangleIndex]; if(ensure(InParams.TriangleMeshDesc.MaterialIndices.IsValidIndex(OriginalIndex))) { MaterialIndices.Add(InParams.TriangleMeshDesc.MaterialIndices[OriginalIndex]); } else { MaterialIndices.Empty(); bHasMaterials = false; } } } else { if(ensure(InParams.TriangleMeshDesc.MaterialIndices.IsValidIndex(TriangleIndex))) { MaterialIndices.Add(InParams.TriangleMeshDesc.MaterialIndices[TriangleIndex]); } else { MaterialIndices.Empty(); bHasMaterials = false; } } } } } // Keep the face remap if either related flag is true, to carry it through initial processing. (It will be stripped later from the cook helper's remap array if bSupportFaceRemap is false.) bool bNeedFaceRemapOnBVH = InParams.bSupportFaceRemap || InParams.bSupportFaceRemapOnMeshBVH; TUniquePtr<TArray<int32>> OutFaceRemapPtr = bNeedFaceRemapOnBVH ? MakeUnique<TArray<int32>>(OutFaceRemap) : nullptr; TUniquePtr<TArray<int32>> OutVertexRemapPtr = (InParams.bSupportVertexRemap && Chaos::TriMeshPerPolySupport) ? MakeUnique<TArray<int32>>(OutVertexRemap) : nullptr; if (!OutFaceRemapPtr) { OutFaceRemap.Empty(); } if (!OutVertexRemapPtr) { OutVertexRemap.Empty(); } Chaos::FTriangleMeshImplicitObject::FBuildSettings MeshBuildSettings; MeshBuildSettings.PerFaceBounds = InParams.TriangleMeshDesc.bReducedMemoryRepresentation ? Chaos::FTrimeshBVH::EPerFaceBoundsRepresentation::Byte : Chaos::FTrimeshBVH::EPerFaceBoundsRepresentation::VectorizedFloat; constexpr bool bCullsBackFaceRaycast = false; Chaos::FTriangleMeshImplicitObject* TriangleMesh = new Chaos::FTriangleMeshImplicitObject(MoveTemp(TriMeshParticles), MoveTemp(Triangles), MoveTemp(MaterialIndices), MoveTemp(OutFaceRemapPtr), MoveTemp(OutVertexRemapPtr), bCullsBackFaceRaycast, MeshBuildSettings); OutTriangleMeshes.Emplace(TriangleMesh); // Propagate remapped indices from the FTriangleMeshImplicitObject back to the remap array if (bNeedFaceRemapOnBVH) { CopyUpdatedFaceRemapFromTriangleMesh(*TriangleMesh, OutFaceRemap); } };
353 Если (FinalVerts.Num() < TNumericLimits<uint16>::Max())
355   Объявляет — TArray<Chaos::TVector<uint16, 3>> TrianglesSmallIdx;
356   Вызывает LambdaHelper(TrianglesSmallIdx)
358 Иначе
360   Объявляет — TArray<Chaos::TVector<int32, 3>> TrianglesLargeIdx;
361   Вызывает LambdaHelper(TrianglesLargeIdx)
```

<a id="sym-1344616"></a>

## Chaos::Cooking::BuildTriangleMeshes::__anon44f7eef50302

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosCooking.cpp, строка 255 · function

```
Chaos::Cooking::BuildTriangleMeshes::__anon44f7eef50302(auto& Triangles)
```

Лямбда AST · строки 255–351

```
254 Захват лямбды — [&]
256 Если (bHasMaterials)
258   Вызывает MaterialIndices.Reserve(NumTriangles)
262 Объявляет — TArray<int32> OldFaceRemap = MoveTemp(OutFaceRemap);
263 Вызывает OutFaceRemap.Reserve(OldFaceRemap.Num())
265 Вызывает Triangles.Reserve(NumTriangles)
266 Цикл — for(int32 TriangleIndex = 0; TriangleIndex < NumTriangles; ++TriangleIndex)
269   Объявляет — const int32 BaseIndex = TriangleIndex * 3;
270   Объявляет — const bool bIsValidTriangle = Chaos::FConvexBuilder::IsValidTriangle( FinalVerts[FinalIndices[BaseIndex]], FinalVerts[FinalIndices[BaseIndex + 1]], FinalVerts[FinalIndices[BaseIndex + 2]]);
277   Если (bIsValidTriangle)
279     Вызывает Triangles.Add(Chaos::TVector<int32, 3>(FinalIndices[BaseIndex], FinalIndices[BaseIndex + 1], FinalIndices[BaseIndex + 2]))
280     Если (OldFaceRemap.Num())
282       Вызывает OutFaceRemap.Add(OldFaceRemap[TriangleIndex])
285     Если (bHasMaterials)
287       Если (EnableMeshClean)
289         Если (!ensure(OldFaceRemap.IsValidIndex(TriangleIndex)))
291           Вызывает MaterialIndices.Empty()
292           Записывает в bHasMaterials значение false
294         Иначе
296           Объявляет — const int32 OriginalIndex = OldFaceRemap[TriangleIndex];
298           Если (ensure(InParams.TriangleMeshDesc.MaterialIndices.IsValidIndex(OriginalIndex)))
300             Вызывает MaterialIndices.Add(InParams.TriangleMeshDesc.MaterialIndices[OriginalIndex])
302           Иначе
304             Вызывает MaterialIndices.Empty()
305             Записывает в bHasMaterials значение false
309       Иначе
311         Если (ensure(InParams.TriangleMeshDesc.MaterialIndices.IsValidIndex(TriangleIndex)))
313           Вызывает MaterialIndices.Add(InParams.TriangleMeshDesc.MaterialIndices[TriangleIndex])
315         Иначе
317           Вызывает MaterialIndices.Empty()
318           Записывает в bHasMaterials значение false
328 Объявляет — bool bNeedFaceRemapOnBVH = InParams.bSupportFaceRemap || InParams.bSupportFaceRemapOnMeshBVH;
329 Объявляет — TUniquePtr<TArray<int32>> OutFaceRemapPtr = bNeedFaceRemapOnBVH ? MakeUnique<TArray<int32>>(OutFaceRemap) : nullptr;
330 Объявляет — TUniquePtr<TArray<int32>> OutVertexRemapPtr = (InParams.bSupportVertexRemap && Chaos::TriMeshPerPolySupport) ? MakeUnique<TArray<int32>>(OutVertexRemap) : nullptr;
331 Если (!OutFaceRemapPtr)
333   Вызывает OutFaceRemap.Empty()
335 Если (!OutVertexRemapPtr)
337   Вызывает OutVertexRemap.Empty()
339 Объявляет — Chaos::FTriangleMeshImplicitObject::FBuildSettings MeshBuildSettings;
340 Записывает в MeshBuildSettings.PerFaceBounds значение InParams.TriangleMeshDesc.bReducedMemoryRepresentation ? Chaos::FTrimeshBVH::EPerFaceBoundsRepresentation::Byte : Chaos::FTrimeshBVH::EPerFaceBoundsRepresentation::VectorizedFloat
341 Объявляет — constexpr bool bCullsBackFaceRaycast = false;
342 Объявляет — Chaos::FTriangleMeshImplicitObject* TriangleMesh = new Chaos::FTriangleMeshImplicitObject(MoveTemp(TriMeshParticles), MoveTemp(Triangles), MoveTemp(MaterialIndices), MoveTemp(OutFaceRemapPtr), MoveTemp(OutVertexRemapPtr), bCullsBackFaceRaycast, MeshBuildSettings);
344 Вызывает OutTriangleMeshes.Emplace(TriangleMesh)
347 Если (bNeedFaceRemapOnBVH)
349   Вызывает CopyUpdatedFaceRemapFromTriangleMesh(*TriangleMesh, OutFaceRemap)
```

<a id="sym-1344617"></a>

## Chaos::FCookHelper::FCookHelper

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosCooking.cpp, строка 366 · function

```
Chaos::FCookHelper::FCookHelper(UBodySetup * InSetup)
```

AST · строки 366–373

```
367 Инициализирует — : SourceSetup(InSetup) , bCanceled(false)
370 Вызывает check(SourceSetup)
371 Объявляет — EPhysXMeshCookFlags TempFlags = static_cast<EPhysXMeshCookFlags>(0);
372 Вызывает SourceSetup->GetCookInfo(CookInfo, TempFlags)
```

<a id="sym-1344618"></a>

## Chaos::FCookHelper::Cook

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosCooking.cpp, строка 375 · function

```
void Chaos::FCookHelper::Cook()
```

AST · строки 375–391

```
377 Если (bCanceled)
377   Завершает вызов без значения
379 Вызывает Cooking::BuildConvexMeshes(SimpleImplicits, CookInfo)
380 Вызывает Cooking::BuildTriangleMeshes(ComplexImplicits, FaceRemap, VertexRemap, CookInfo)
382 Если (CookInfo.bSupportUVFromHitResults)
384   Вызывает UVInfo.FillFromTriMesh(CookInfo.TriangleMeshDesc)
387 Если (!CookInfo.bSupportFaceRemap)
389   Вызывает FaceRemap.Empty()
```

<a id="sym-1344619"></a>

## Chaos::FCookHelper::CookAsync

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosCooking.cpp, строка 393 · function

```
void Chaos::FCookHelper::CookAsync(FSimpleDelegateGraphTask::FDelegate CompletionDelegate)
```

AST · строки 393–397

```
395 Вызывает Cook()
396 Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady(CompletionDelegate, GET_STATID(STAT_PhysXCooking), nullptr, ENamedThreads::GameThread)
```

<a id="sym-1344620"></a>

## Chaos::FCookHelper::HasWork

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosCooking.cpp, строка 399 · function

```
bool Chaos::FCookHelper::HasWork() const
```

AST · строки 399–402

```
401 Возвращает CookInfo.bCookTriMesh || CookInfo.bCookNonMirroredConvex || CookInfo.bCookMirroredConvex
```

<a id="sym-1344621"></a>

## FChaosDerivedDataCookerRefHolder::FChaosDerivedDataCookerRefHolder

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosDerivedData.cpp, строка 17 · function

```
FChaosDerivedDataCookerRefHolder::FChaosDerivedDataCookerRefHolder(FChaosDerivedDataCooker * InCooker)
```

AST · строки 17–20

```
18 Инициализирует — : Cooker(InCooker)
19 Пустое тело функции.
```

<a id="sym-1344622"></a>

## FChaosDerivedDataCookerRefHolder::AddReferencedObjects

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosDerivedData.cpp, строка 23 · function

```
void FChaosDerivedDataCookerRefHolder::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 23–29

```
25 Если (Cooker && Cooker->Setup)
27   Вызывает Collector.AddReferencedObject(Cooker->Setup)
```

<a id="sym-1344623"></a>

## FChaosDerivedDataCookerRefHolder::GetReferencerName

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosDerivedData.cpp, строка 30 · function

```
FString FChaosDerivedDataCookerRefHolder::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "ChaosDerivedDataCooker". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает TEXT("ChaosDerivedDataCooker")
```

<a id="sym-1344624"></a>

## FChaosDerivedDataCooker::GetPluginName

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosDerivedData.cpp, строка 40 · function

```
const TCHAR * FChaosDerivedDataCooker::GetPluginName() const
```

AST · строки 40–46

```
42 Ветка препроцессора — #if WITH_EDITOR
43   Объявляет — static UE::DerivedData::FCacheBucket LegacyBucket(TEXTVIEW("LegacyChaosGeometryData"), TEXTVIEW("BodySetup"));
45 Возвращает TEXT("ChaosGeometryData")
```

<a id="sym-1344625"></a>

## FChaosDerivedDataCooker::GetVersionString

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosDerivedData.cpp, строка 48 · function

```
const TCHAR * FChaosDerivedDataCooker::GetVersionString() const
```

AST · строки 48–55

```
54 Возвращает Chaos::ChaosVersionGUID
```

<a id="sym-1344626"></a>

## FChaosDerivedDataCooker::GetDebugContextString

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosDerivedData.cpp, строка 57 · function

```
FString FChaosDerivedDataCooker::GetDebugContextString() const
```

AST · строки 57–69

```
59 Если (Setup)
61   Объявляет — UObject* Outer = Setup->GetOuter();
62   Если (Outer)
64     Возвращает Outer->GetFullName()
68 Возвращает FDerivedDataPluginInterface::GetDebugContextString()
```

<a id="sym-1344627"></a>

## FChaosDerivedDataCooker::GetPluginSpecificCacheKeySuffix

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosDerivedData.cpp, строка 71 · function

```
FString FChaosDerivedDataCooker::GetPluginSpecificCacheKeySuffix() const
```

AST · строки 71–75

```
73 Вызывает GatherKeyData()
74 Возвращает PluginSpecificCacheKeySuffix
```

<a id="sym-1344628"></a>

## FChaosDerivedDataCooker::GatherKeyData

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosDerivedData.cpp, строка 77 · function

```
void FChaosDerivedDataCooker::GatherKeyData() const
```

AST · строки 77–102

```
79 Если (!PluginSpecificCacheKeySuffix.IsEmpty())
81   Завершает вызов без значения
84 Объявляет — FString SetupGeometryKey("INVALID");
86 Если (Setup)
88   Вызывает Setup->GetGeometryDDCKey(SetupGeometryKey)
91 Записывает в PluginSpecificCacheKeySuffix значение FString::Printf(TEXT("%s_%s_REAL%d"), *RequestedFormat.ToString(), *SetupGeometryKey, (int)sizeof(Chaos::FReal))
96 Ветка препроцессора — #if PLATFORM_CPU_ARM_FAMILY
100   Вызывает PluginSpecificCacheKeySuffix.Append(TEXT("_arm64"))
```

<a id="sym-1344629"></a>

## FChaosDerivedDataCooker::IsBuildThreadsafe

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosDerivedData.cpp, строка 104 · function

```
bool FChaosDerivedDataCooker::IsBuildThreadsafe() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 104–108

```
107 Возвращает false
```

<a id="sym-1344630"></a>

## FChaosDerivedDataCooker::Build

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosDerivedData.cpp, строка 110 · function

```
bool FChaosDerivedDataCooker::Build(TArray<uint8> & OutData)
```

AST · строки 110–134

```
112 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FChaosDerivedDataCooker::Build)
114 Объявляет — bool bSucceeded = false;
116 Если (Setup)
118   Объявляет — FMemoryWriter MemWriterAr(OutData);
119   Объявляет — Chaos::FChaosArchive Ar(MemWriterAr);
121   Объявляет — int32 PrecisionSize = (int32)sizeof(BuildPrecision);
123   Операция — Ar << PrecisionSize
125   Объявляет — Chaos::FCookHelper Cooker(Setup);
126   Вызывает Cooker.Cook()
128   Операция — Ar << Cooker.SimpleImplicits << Cooker.ComplexImplicits << Cooker.UVInfo << Cooker.FaceRemap
130   Записывает в bSucceeded значение true
133 Возвращает bSucceeded
```

<a id="sym-1344631"></a>

## FChaosDerivedDataCooker::FChaosDerivedDataCooker

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosDerivedData.cpp, строка 136 · function

```
FChaosDerivedDataCooker::FChaosDerivedDataCooker(UBodySetup * InSetup,FName InFormat,bool bInUseRefHolder)
```

AST · строки 136–144

```
137 Инициализирует — : Setup(InSetup) , RequestedFormat(InFormat)
140 Если (bInUseRefHolder)
142   Записывает в RefHolder значение MakeUnique<FChaosDerivedDataCookerRefHolder>(this)
```

<a id="sym-1344632"></a>

## FChaosDerivedDataCooker::GetPluginName

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosDerivedData.h, строка 47 · prototype

```
const TCHAR * FChaosDerivedDataCooker::GetPluginName() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344624)

Комментарий исходника

```
FDerivedDataPluginInterface Interface
```

<a id="sym-1344633"></a>

## FChaosDerivedDataCooker::GetVersionString

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosDerivedData.h, строка 48 · prototype

```
const TCHAR * FChaosDerivedDataCooker::GetVersionString() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344625)

<a id="sym-1344634"></a>

## FChaosDerivedDataCooker::GetPluginSpecificCacheKeySuffix

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosDerivedData.h, строка 49 · prototype

```
FString FChaosDerivedDataCooker::GetPluginSpecificCacheKeySuffix() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344627)

<a id="sym-1344635"></a>

## FChaosDerivedDataCooker::IsBuildThreadsafe

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosDerivedData.h, строка 50 · prototype

```
bool FChaosDerivedDataCooker::IsBuildThreadsafe() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344629)

<a id="sym-1344636"></a>

## FChaosDerivedDataCooker::Build

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosDerivedData.h, строка 51 · prototype

```
bool FChaosDerivedDataCooker::Build(TArray<uint8> & OutData)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344630)

<a id="sym-1344637"></a>

## FChaosDerivedDataCooker::GetDebugContextString

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosDerivedData.h, строка 52 · prototype

```
FString FChaosDerivedDataCooker::GetDebugContextString() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344626)

<a id="sym-1344638"></a>

## FChaosDerivedDataCooker::FChaosDerivedDataCooker

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosDerivedData.h, строка 55 · prototype

```
FChaosDerivedDataCooker::FChaosDerivedDataCooker(UBodySetup * InSetup,FName InFormat,bool bUseRefHolder=true)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344631)

<a id="sym-1344639"></a>

## FChaosDerivedDataCooker::GatherKeyData

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosDerivedData.h, строка 56 · prototype

```
void FChaosDerivedDataCooker::GatherKeyData() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344628)

<a id="sym-1344640"></a>

## FChaosDerivedDataCooker::CanBuild

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosDerivedData.h, строка 58 · function

```
bool FChaosDerivedDataCooker::CanBuild()
```

Результат определяет оператор != для левого операнда Setup и правого операнда nullptr.

AST · строки 58–61

```
60 Возвращает Setup != nullptr
```

<a id="sym-1344641"></a>

## FChaosDerivedDataReader::FChaosDerivedDataReader

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosDerivedDataReader.cpp, строка 10 · function

```
FChaosDerivedDataReader::FChaosDerivedDataReader(FBulkData * InBulkData)
```

AST · строки 10–46

```
11 Инициализирует — : bReadSuccessful(false)
13 Объявляет — const int32 DataTypeSize = sizeof(T);
15 Объявляет — uint8* DataPtr = (uint8*)InBulkData->LockReadOnly();
16 Объявляет — FBufferReader Ar(DataPtr, InBulkData->GetBulkDataSize(), false);
17 Объявляет — Chaos::FChaosArchive ChaosAr(Ar);
19 Объявляет — int32 SerializedDataSize = -1;
21 Операция — ChaosAr << SerializedDataSize
22 Вызывает Ar.UsingCustomVersion(FFortniteValkyrieBranchObjectVersion::GUID)
25 Если (SerializedDataSize != DataTypeSize)
28   Вызывает ensureMsgf(false, TEXT("Failed to load Chaos body setup bulk data. Expected fp precision to be width %d but it was %d"), DataTypeSize, SerializedDataSize)
30 Иначе
33   Вызывает LLM_SCOPE(ELLMTag::ChaosConvex)
34   Операция — ChaosAr << ConvexGeometries
38   Вызывает LLM_SCOPE(ELLMTag::ChaosTrimesh)
39   Операция — ChaosAr << TriMeshGeometries << UVInfo << FaceRemap
42   Записывает в bReadSuccessful значение true
45 Вызывает InBulkData->Unlock()
```

<a id="sym-1344642"></a>

## Chaos::FCleanMeshWrapper::GetPayload

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosDerivedDataUtil.cpp, строка 15 · function

```
TPayloadType Chaos::FCleanMeshWrapper::GetPayload(int32 Idx) const
```

AST · строки 15–15

```
15 Возвращает Idx
```

<a id="sym-1344643"></a>

## Chaos::FCleanMeshWrapper::HasBoundingBox

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosDerivedDataUtil.cpp, строка 17 · function

```
bool Chaos::FCleanMeshWrapper::HasBoundingBox() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 17–17

```
17 Возвращает true
```

<a id="sym-1344644"></a>

## Chaos::FCleanMeshWrapper::BoundingBox

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosDerivedDataUtil.cpp, строка 18 · function

```
FAABB3 Chaos::FCleanMeshWrapper::BoundingBox() const
```

Возвращает результат FAABB3 с аргументами Vert, Vert. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает FAABB3(Vert, Vert)
```

<a id="sym-1344645"></a>

## Chaos::CleanTrimesh

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosDerivedDataUtil.cpp, строка 21 · function

```
void Chaos::CleanTrimesh(TArray<FVector3f> & InOutVertices,TArray<int32> & InOutIndices,TArray<int32> * OutOptFaceRemap,TArray<int32> * OutOptVertexRemap)
```

AST · строки 21–192

```
23 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STATQ_CleanTrimesh)
24 Объявляет — TArray<FVector3f> LocalSourceVerts = InOutVertices;
25 Объявляет — TArray<int32> LocalSourceIndices = InOutIndices;
27 Объявляет — const int32 NumSourceVerts = LocalSourceVerts.Num();
28 Объявляет — const int32 NumSourceTriangles = LocalSourceIndices.Num() / 3;
30 Если (NumSourceVerts == 0 || (LocalSourceIndices.Num() % 3) != 0)
33   Завершает вызов без значения
37 Объявляет — TArray<FVector3f> LocalUniqueVerts;
39 Объявляет — TArray<int32> LocalUniqueIndices;
41 Объявляет — TArray<int32> LocalUniqueToSourceIndices;
43 Объявляет — TArray<int32> LocalVertexRemap;
45 Вызывает LocalUniqueVerts.Reserve(NumSourceVerts)
46 Вызывает LocalVertexRemap.AddUninitialized(NumSourceVerts)
48 Объявляет — auto ValidateTrianglesPre = [&InOutVertices](int32 A, int32 B, int32 C) -> bool { const FVector3f v0 = InOutVertices[A]; const FVector3f v1 = InOutVertices[B]; const FVector3f v2 = InOutVertices[C]; return v0 != v1 && v0 != v2 && v1 != v2; };
56 Объявляет — int32 NumBadTris = 0;
58 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STATQ_Validate)
59 Цикл — for(int32 SrcTriIndex = 0; SrcTriIndex < NumSourceTriangles; ++SrcTriIndex)
61   Объявляет — const int32 A = InOutIndices[SrcTriIndex * 3];
62   Объявляет — const int32 B = InOutIndices[SrcTriIndex * 3 + 1];
63   Объявляет — const int32 C = InOutIndices[SrcTriIndex * 3 + 2];
65   Если (!ValidateTrianglesPre(A, B, C))
67     Операция — ++NumBadTris
71 Вызывает UE_CLOGF(NumBadTris > 0, LogChaos, Display, "Input trimesh contains %d bad triangles.", NumBadTris)
73 Объявляет — float WeldThresholdSq = 0.0f;
75 Объявляет — TArray<FCleanMeshWrapper> WrapperVerts;
77 Цикл — for (int i = 0; i < LocalSourceVerts.Num(); ++i)
79   Вызывает WrapperVerts.Add(FCleanMeshWrapper{ (FVector)LocalSourceVerts[i] })
82 Объявляет — TAABBTree<int32, TAABBTreeLeafArray<int32>> Accel(WrapperVerts);
83 Объявляет — TSet<int32> NonUnique;
86 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STATQ_FindDuplicates)
87 Цикл — for(int32 SourceVertIndex = 0; SourceVertIndex < NumSourceVerts; ++SourceVertIndex)
89   Если (NonUnique.Contains(SourceVertIndex))
91     Переходит к следующей итерации — continue;
94   Объявляет — const FVector3f& SourceVert = LocalSourceVerts[SourceVertIndex];
96   Объявляет — TArray<int32> Duplicates = Accel.FindAllIntersections(FAABB3(SourceVert - WeldThresholdSq, SourceVert + WeldThresholdSq));
97   Вызывает ensure(Duplicates.Num() > 0)
100   Вызывает LocalUniqueVerts.Add(SourceVert)
101   Вызывает LocalUniqueToSourceIndices.Add(SourceVertIndex)
102   Записывает в LocalVertexRemap[SourceVertIndex] значение LocalUniqueVerts.Num() - 1
105   Перебор — for(int32 Idx : Duplicates)
107     Если (Idx != SourceVertIndex)
109       Вызывает ensure(Idx > SourceVertIndex)
110       Вызывает NonUnique.Add(Idx)
111       Записывает в LocalVertexRemap[Idx] значение LocalVertexRemap[SourceVertIndex]
118 Объявляет — auto ValidateTriangleIndices = [](int32 A, int32 B, int32 C) -> bool { return A != B && A != C && B != C; };
123 Объявляет — auto ValidateTriangleArea = [](const FVector3f& A, const FVector3f& B, const FVector3f& C) { const float AreaSq = FVector3f::CrossProduct(A - B, A - C).SizeSquared(); return AreaSq > UE_SMALL_NUMBER; };
130 Объявляет — int32 NumDiscardedTriangles_Welded = 0;
131 Объявляет — int32 NumDiscardedTriangles_Area = 0;
134 Объявляет — TArray<int32> LocalTriangleRemap;
135 Вызывает LocalTriangleRemap.Reserve(NumSourceTriangles)
138 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STATQ_Remap)
139 Цикл — for(int32 OriginalTriIndex = 0; OriginalTriIndex < NumSourceTriangles; ++OriginalTriIndex)
141   Объявляет — const int32 OrigAIndex = LocalSourceIndices[OriginalTriIndex * 3];
142   Объявляет — const int32 OrigBIndex = LocalSourceIndices[OriginalTriIndex * 3 + 1];
143   Объявляет — const int32 OrigCIndex = LocalSourceIndices[OriginalTriIndex * 3 + 2];
145   Объявляет — const int32 RemappedAIndex = LocalVertexRemap[OrigAIndex];
146   Объявляет — const int32 RemappedBIndex = LocalVertexRemap[OrigBIndex];
147   Объявляет — const int32 RemappedCIndex = LocalVertexRemap[OrigCIndex];
149   Объявляет — const FVector3f& A = LocalUniqueVerts[RemappedAIndex];
150   Объявляет — const FVector3f& B = LocalUniqueVerts[RemappedBIndex];
151   Объявляет — const FVector3f& C = LocalUniqueVerts[RemappedCIndex];
155   Объявляет — const bool bValidIndices = ValidateTriangleIndices(RemappedAIndex, RemappedBIndex, RemappedCIndex);
156   Объявляет — const bool bValidArea = ValidateTriangleArea(A, B, C);
157   Если (bValidIndices && bValidArea)
159     Вызывает LocalUniqueIndices.Add(RemappedAIndex)
160     Вызывает LocalUniqueIndices.Add(RemappedBIndex)
161     Вызывает LocalUniqueIndices.Add(RemappedCIndex)
162     Вызывает LocalTriangleRemap.Add(OriginalTriIndex)
164   Иначе
166     Если (!bValidIndices)
168       Операция — ++NumDiscardedTriangles_Welded
170     Иначе
170       Если (!bValidArea)
172         Операция — ++NumDiscardedTriangles_Area
178 Вызывает CHAOS_CLOG(NumDiscardedTriangles_Welded > 0, LogChaos, Warning, TEXT("Discarded %d welded triangles when cooking trimesh."), NumDiscardedTriangles_Welded)
179 Вызывает CHAOS_CLOG(NumDiscardedTriangles_Area > 0, LogChaos, Warning, TEXT("Discarded %d small triangles when cooking trimesh."), NumDiscardedTriangles_Area)
181 Записывает в InOutVertices значение LocalUniqueVerts
182 Записывает в InOutIndices значение LocalUniqueIndices
184 Если (OutOptFaceRemap)
186   Записывает в *OutOptFaceRemap значение LocalTriangleRemap
188 Если (OutOptVertexRemap)
190   Записывает в *OutOptVertexRemap значение LocalVertexRemap
```

<a id="sym-1344646"></a>

## Chaos::CleanTrimesh::__anon7a7a54260102

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosDerivedDataUtil.cpp, строка 49 · function

```
bool Chaos::CleanTrimesh::__anon7a7a54260102(int32 A, int32 B, int32 C)
```

Лямбда AST · строки 49–54

```
48 Захват лямбды — [&InOutVertices]
50 Объявляет — const FVector3f v0 = InOutVertices[A];
51 Объявляет — const FVector3f v1 = InOutVertices[B];
52 Объявляет — const FVector3f v2 = InOutVertices[C];
53 Возвращает v0 != v1 && v0 != v2 && v1 != v2
```

<a id="sym-1344647"></a>

## Chaos::CleanTrimesh::__anon7a7a54260202

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosDerivedDataUtil.cpp, строка 119 · function

```
bool Chaos::CleanTrimesh::__anon7a7a54260202(int32 A, int32 B, int32 C)
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — []
120 Возвращает A != B && A != C && B != C
```

<a id="sym-1344648"></a>

## Chaos::CleanTrimesh::__anon7a7a54260302

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosDerivedDataUtil.cpp, строка 124 · function

```
Chaos::CleanTrimesh::__anon7a7a54260302(const FVector3f& A, const FVector3f& B, const FVector3f& C)
```

Лямбда AST · строки 124–128

```
123 Захват лямбды — []
125 Объявляет — const float AreaSq = FVector3f::CrossProduct(A - B, A - C).SizeSquared();
127 Возвращает AreaSq > UE_SMALL_NUMBER
```

<a id="sym-1344649"></a>

## Chaos::CleanTrimesh

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosDerivedDataUtil.h, строка 9 · prototype

```
void Chaos::CleanTrimesh(TArray<FVector3f> & InOutVertices,TArray<int32> & InOutIndices,TArray<int32> * OutOptFaceRemap,TArray<int32> * OutOptVertexRemap)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344645)

<a id="sym-1344650"></a>

## UChaosEventRelay::UChaosEventRelay

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosEventRelay.cpp, строка 7 · function

```
UChaosEventRelay::UChaosEventRelay()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-1344651"></a>

## UChaosEventRelay::DispatchPhysicsCollisionEvents

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosEventRelay.cpp, строка 11 · function

```
void UChaosEventRelay::DispatchPhysicsCollisionEvents(const TArray<FCollisionChaosEvent> & CollisionEvents)
```

AST · строки 11–18

```
14 Если (OnCollisionEvent.IsBound())
16   Вызывает OnCollisionEvent.Broadcast(CollisionEvents)
```

<a id="sym-1344652"></a>

## UChaosEventRelay::DispatchPhysicsBreakEvents

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosEventRelay.cpp, строка 20 · function

```
void UChaosEventRelay::DispatchPhysicsBreakEvents(const TArray<FChaosBreakEvent> & BreakEvents)
```

AST · строки 20–26

```
22 Если (OnBreakEvent.IsBound())
24   Вызывает OnBreakEvent.Broadcast(BreakEvents)
```

<a id="sym-1344653"></a>

## UChaosEventRelay::DispatchPhysicsRemovalEvents

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosEventRelay.cpp, строка 28 · function

```
void UChaosEventRelay::DispatchPhysicsRemovalEvents(const TArray<FChaosRemovalEvent> & RemovalEvents)
```

AST · строки 28–34

```
30 Если (OnRemovalEvent.IsBound())
32   Вызывает OnRemovalEvent.Broadcast(RemovalEvents)
```

<a id="sym-1344654"></a>

## UChaosEventRelay::DispatchPhysicsCrumblingEvents

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosEventRelay.cpp, строка 36 · function

```
void UChaosEventRelay::DispatchPhysicsCrumblingEvents(const TArray<FChaosCrumblingEvent> & CrumblingEvents)
```

AST · строки 36–42

```
38 Если (OnCrumblingEvent.IsBound())
40   Вызывает OnCrumblingEvent.Broadcast(CrumblingEvents)
```

<a id="sym-1344655"></a>

## UChaosEventRelay::DispatchPhysicsTrailingEvents

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosEventRelay.cpp, строка 44 · function

```
void UChaosEventRelay::DispatchPhysicsTrailingEvents(const TArray<FChaosTrailingEvent> & TrailingEvents)
```

AST · строки 44–50

```
46 Если (OnTrailingEvent.IsBound())
48   Вызывает OnTrailingEvent.Broadcast(TrailingEvents)
```

<a id="sym-1344656"></a>

## FCollisionChaosEventBodyInfo::FCollisionChaosEventBodyInfo

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosEventType.cpp, строка 9 · function

```
FCollisionChaosEventBodyInfo::FCollisionChaosEventBodyInfo()
```

AST · строки 9–19

```
10 Инициализирует — : Velocity(FVector::ZeroVector) , DeltaVelocity(FVector::ZeroVector) , AngularVelocity(FVector::ZeroVector) , Mass(0.0) , PhysMaterial(nullptr) , Component(nullptr) , BodyIndex(0) , BoneName(NAME_None)
18 Пустое тело функции.
```

<a id="sym-1344657"></a>

## FCollisionChaosEvent::FCollisionChaosEvent

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosEventType.cpp, строка 21 · function

```
FCollisionChaosEvent::FCollisionChaosEvent()
```

AST · строки 21–27

```
22 Инициализирует — : Location(FVector::ZeroVector) , AccumulatedImpulse(FVector::ZeroVector) , Normal(FVector::ZeroVector) , PenetrationDepth(0.0)
26 Пустое тело функции.
```

<a id="sym-1344658"></a>

## FCollisionChaosEvent::FCollisionChaosEvent

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosEventType.cpp, строка 29 · function

```
FCollisionChaosEvent::FCollisionChaosEvent(const Chaos::FCollidingData & CollisionData)
```

AST · строки 29–45

```
30 Инициализирует — : Location(CollisionData.Location) , AccumulatedImpulse(CollisionData.AccumulatedImpulse) , Normal(CollisionData.Normal) , PenetrationDepth(CollisionData.PenetrationDepth)
35 Записывает в Body1.Velocity значение CollisionData.Velocity1
36 Записывает в Body1.DeltaVelocity значение CollisionData.DeltaVelocity1
37 Записывает в Body1.AngularVelocity значение CollisionData.AngularVelocity1
38 Записывает в Body1.Mass значение CollisionData.Mass1
40 Записывает в Body2.Velocity значение CollisionData.Velocity2
41 Записывает в Body2.DeltaVelocity значение CollisionData.DeltaVelocity2
42 Записывает в Body2.AngularVelocity значение CollisionData.AngularVelocity2
43 Записывает в Body2.Mass значение CollisionData.Mass2
```

<a id="sym-1344659"></a>

## FChaosBreakEvent::FChaosBreakEvent

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosEventType.cpp, строка 47 · function

```
FChaosBreakEvent::FChaosBreakEvent()
```

AST · строки 47–58

```
48 Инициализирует — : Component(nullptr) , Location(FVector::ZeroVector) , Orientation(FQuat::Identity) , Velocity(FVector::ZeroVector) , AngularVelocity(FVector::ZeroVector) , Extents(FVector::ZeroVector) , Mass(0.0f) , Index(INDEX_NONE) , bFromCrumble(false)
57 Пустое тело функции.
```

<a id="sym-1344660"></a>

## FChaosBreakEvent::FChaosBreakEvent

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosEventType.cpp, строка 60 · function

```
FChaosBreakEvent::FChaosBreakEvent(const Chaos::FBreakingData & BreakingData)
```

AST · строки 60–71

```
61 Инициализирует — : Component(nullptr) , Location(BreakingData.Location) , Orientation(BreakingData.Orientation) , Velocity(BreakingData.Velocity) , AngularVelocity(BreakingData.AngularVelocity) , Extents(BreakingData.BoundingBox.Extents()) , Mass(BreakingData.Mass) , Index(BreakingData.TransformGroupIndex) , bFromCrumble(BreakingData.bFromCrumble)
70 Пустое тело функции.
```

<a id="sym-1344661"></a>

## FChaosRemovalEvent::FChaosRemovalEvent

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosEventType.cpp, строка 73 · function

```
FChaosRemovalEvent::FChaosRemovalEvent()
```

AST · строки 73–78

```
74 Инициализирует — : Component(nullptr) , Location(FVector::ZeroVector) , Mass(0.0f)
77 Пустое тело функции.
```

<a id="sym-1344662"></a>

## ChaosInterface::GetMeshElements

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosInterfaceUtils.cpp, строка 37 · function

```
TArray<Chaos::TVec3<int32>> ChaosInterface::GetMeshElements(const PHYSX_MESH * PhysXMesh)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает check(false)
```

<a id="sym-1344663"></a>

## ChaosInterface::ConvertCollisionTraceFlag

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosInterfaceUtils.cpp, строка 42 · function

```
Chaos::EChaosCollisionTraceFlag ChaosInterface::ConvertCollisionTraceFlag(ECollisionTraceFlag Flag)
```

AST · строки 42–56

```
44 Если (Flag == ECollisionTraceFlag::CTF_UseDefault)
45   Возвращает Chaos::EChaosCollisionTraceFlag::Chaos_CTF_UseDefault
46 Если (Flag == ECollisionTraceFlag::CTF_UseSimpleAndComplex)
47   Возвращает Chaos::EChaosCollisionTraceFlag::Chaos_CTF_UseSimpleAndComplex
48 Если (Flag == ECollisionTraceFlag::CTF_UseSimpleAsComplex)
49   Возвращает Chaos::EChaosCollisionTraceFlag::Chaos_CTF_UseSimpleAsComplex
50 Если (Flag == ECollisionTraceFlag::CTF_UseComplexAsSimple)
51   Возвращает Chaos::EChaosCollisionTraceFlag::Chaos_CTF_UseComplexAsSimple
52 Если (Flag == ECollisionTraceFlag::CTF_MAX)
53   Возвращает Chaos::EChaosCollisionTraceFlag::Chaos_CTF_MAX
54 Вызывает ensure(false)
55 Возвращает Chaos::EChaosCollisionTraceFlag::Chaos_CTF_UseDefault
```

<a id="sym-1344664"></a>

## ChaosInterface::CreateGeometry

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosInterfaceUtils.cpp, строка 58 · function

```
void ChaosInterface::CreateGeometry(const FGeometryAddParams & InParams,TArray<TUniquePtr<Chaos::FImplicitObject>> & OutGeoms,Chaos::FShapesArray & OutShapes)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает check(false)
```

<a id="sym-1344665"></a>

## ChaosInterface::CreateGeometry

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosInterfaceUtils.cpp, строка 63 · function

```
void ChaosInterface::CreateGeometry(const FGeometryAddParams & InParams,TArray<Chaos::FImplicitObjectPtr> & OutGeoms,Chaos::FShapesArray & OutShapes)
```

AST · строки 63–332

```
65 Вызывает LLM_SCOPE(ELLMTag::ChaosGeometry)
66 Объявляет — const FVector& Scale = InParams.Scale;
67 Объявляет — TArray<Chaos::FImplicitObjectPtr>& Geoms = OutGeoms;
68 Объявляет — Chaos::FShapesArray& Shapes = OutShapes;
70 Объявляет — ECollisionTraceFlag CollisionTraceType = InParams.CollisionTraceType;
71 Если (CollisionTraceType == CTF_UseDefault)
73   Записывает в CollisionTraceType значение UPhysicsSettings::Get()->DefaultShapeComplexity
76 Объявляет — const FChaosSolverConfiguration& SolverOptions = UPhysicsSettingsCore::Get()->SolverOptions;
77 Объявляет — float CollisionMarginFraction = FMath::Max(0.0f, SolverOptions.CollisionMarginFraction);
78 Объявляет — float CollisionMarginMax = FMath::Max(0.0f, SolverOptions.CollisionMarginMax);
81 Если (Chaos_Collision_MarginFraction >= 0.0f)
83   Записывает в CollisionMarginFraction значение Chaos_Collision_MarginFraction
85 Если (Chaos_Collision_MarginMax >= 0.0f)
87   Записывает в CollisionMarginMax значение Chaos_Collision_MarginMax
91 Объявляет — const bool bMakeSimpleGeometry = (CollisionTraceType != CTF_UseComplexAsSimple) || (InParams.TriMeshGeometries.Num() == 0);
94 Объявляет — const int32 SimpleShapeCount = InParams.Geometry->SphereElems.Num() + InParams.Geometry->BoxElems.Num() + InParams.Geometry->SphylElems.Num() + InParams.Geometry->TaperedCapsuleElems.Num() + InParams.Geometry->ConvexElems.Num();
95 Объявляет — const bool bMakeComplexGeometry = (CollisionTraceType != CTF_UseSimpleAsComplex) || (SimpleShapeCount == 0);
97 Вызывает ensure(bMakeComplexGeometry || bMakeSimpleGeometry)
99 Объявляет — const int32 NumNewShapes = (bMakeSimpleGeometry ? SimpleShapeCount : 0) + (bMakeComplexGeometry ? InParams.TriMeshGeometries.Num() : 0);
100 Вызывает Shapes.Reserve(Shapes.Num() + NumNewShapes)
101 Вызывает Geoms.Reserve(Geoms.Num() + NumNewShapes)
103 Объявляет — auto NewShapeHelper = [&InParams, &CollisionTraceType](const Chaos::FImplicitObjectPtr& InGeom, int32 ShapeIdx, void* UserData, ECollisionEnabled::Type ShapeCollisionEnabled, bool bComplexShape = false) { TUniquePtr<Chaos::FPerShapeData> NewShape = Chaos::FShapeInstanceProxy::Make(ShapeIdx, InGeom); const FBodyCollisionFilterData& CollisionFilterData = InParams.CollisionData.CollisionFilterData; const Chaos::Filter::FShapeFilterData& ShapeFilterData = bComplexShape ? CollisionFilterData.ComplexShapeFilterData : CollisionFilterData.SimpleShapeFilterData; NewShape->SetShapeFilterData(ShapeFilterData); NewShape->SetFilterInstanceData(CollisionFilterData.FilterInstanceData); NewShape->SetCollisionTraceType(ConvertCollisionTraceFlag(CollisionTraceType)); NewShape->UpdateShapeBounds(InParams.WorldTransform); NewShape->SetUserData(UserData); // Combine shape and body collision-enabled using the same method as UpdatePhysicsFilterData, // but with the added nastiness of needing collision mode represented as bool flags. bool bEnableSim = InParams.CollisionData.CollisionFlags.bEnableSimCollisionSimple || InParams.CollisionData.CollisionFlags.bEnableSimCollisionComplex; bool bEnableQuery = InParams.CollisionData.CollisionFlags.bEnableQueryCollision; bool bEnableProbe = InParams.CollisionData.CollisionFlags.bEnableProbeCollision; const ECollisionEnabled::Type BodyCollisionEnabled = CollisionEnabledFromFlags(bEnableQuery, bEnableSim, bEnableProbe); const ECollisionEnabled::Type CombinedCollisionEnabled = CollisionEnabledIntersection(BodyCollisionEnabled, ShapeCollisionEnabled); CollisionEnabledToFlags(CombinedCollisionEnabled, bEnableQuery, bEnableSim, bEnableProbe); // Mirror behavior of FBodyInstance::BuildBodyCollisionFlags. // At the chaos level, if probe is enabled, we must also have sim. bEnableSim |= bEnableProbe; // Set the parameters on the shape NewShape->SetSimEnabled(bEnableSim); NewShape->SetQueryEnabled(bEnableQuery); NewShape->SetIsProbe(bEnableProbe); return NewShape; };
135 Если (bMakeSimpleGeometry)
137   Перебор — for (const FKSphereElem& SphereElem : InParams.Geometry->SphereElems)
139     Объявляет — const FKSphereElem ScaledSphereElem = SphereElem.GetFinalScaled(Scale, InParams.LocalTransform);
140     Объявляет — const float UseRadius = FMath::Max(ScaledSphereElem.Radius, UE_KINDA_SMALL_NUMBER);
141     Объявляет — auto ImplicitSphere = MakeImplicitObjectPtr<Chaos::TSphere<Chaos::FReal, 3>>(ScaledSphereElem.Center, UseRadius);
142     Объявляет — TUniquePtr<Chaos::FPerShapeData> NewShape = NewShapeHelper(ImplicitSphere, Shapes.Num(), (void*)SphereElem.GetUserData(), SphereElem.GetCollisionEnabled());
143     Вызывает Shapes.Emplace(MoveTemp(NewShape))
144     Вызывает Geoms.Emplace(MoveTemp(ImplicitSphere))
146   Перебор — for (const FKBoxElem& BoxElem : InParams.Geometry->BoxElems)
148     Объявляет — const FKBoxElem ScaledBoxElem = BoxElem.GetFinalScaled(Scale, InParams.LocalTransform);
149     Объявляет — const FTransform& BoxTransform = ScaledBoxElem.GetTransform();
150     Объявляет — Chaos::FVec3 HalfExtents = Chaos::FVec3(ScaledBoxElem.X * 0.5f, ScaledBoxElem.Y * 0.5f, ScaledBoxElem.Z * 0.5f);
152     Записывает в HalfExtents.X значение FMath::Max(HalfExtents.X, UE_KINDA_SMALL_NUMBER)
153     Записывает в HalfExtents.Y значение FMath::Max(HalfExtents.Y, UE_KINDA_SMALL_NUMBER)
154     Записывает в HalfExtents.Z значение FMath::Max(HalfExtents.Z, UE_KINDA_SMALL_NUMBER)
156     Объявляет — const Chaos::FReal CollisionMargin = FMath::Min(2.0f * HalfExtents.GetMin() * CollisionMarginFraction, CollisionMarginMax);
159     Объявляет — Chaos::FImplicitObjectPtr Implicit;
160     Если (!BoxTransform.GetRotation().IsIdentity())
162       Объявляет — auto ImplicitBox = MakeImplicitObjectPtr<Chaos::TBox<Chaos::FReal, 3>>(-HalfExtents, HalfExtents, CollisionMargin);
163       Записывает в Implicit значение MakeImplicitObjectPtr<Chaos::TImplicitObjectTransformed<Chaos::FReal, 3>>(MoveTemp(ImplicitBox), BoxTransform)
165     Иначе
167       Записывает в Implicit значение MakeImplicitObjectPtr<Chaos::TBox<Chaos::FReal, 3>>(BoxTransform.GetTranslation() - HalfExtents, BoxTransform.GetTranslation() + HalfExtents, CollisionMargin)
170     Объявляет — TUniquePtr<Chaos::FPerShapeData> NewShape = NewShapeHelper(Implicit,Shapes.Num(), (void*)BoxElem.GetUserData(), BoxElem.GetCollisionEnabled());
171     Вызывает Shapes.Emplace(MoveTemp(NewShape))
172     Вызывает Geoms.Emplace(MoveTemp(Implicit))
174   Перебор — for (const FKSphylElem& UnscaledSphyl : InParams.Geometry->SphylElems)
176     Объявляет — const FKSphylElem ScaledSphylElem = UnscaledSphyl.GetFinalScaled(Scale, InParams.LocalTransform);
177     Объявляет — Chaos::FReal HalfHeight = FMath::Max(ScaledSphylElem.Length * 0.5f, UE_KINDA_SMALL_NUMBER);
178     Объявляет — const Chaos::FReal Radius = FMath::Max(ScaledSphylElem.Radius, UE_KINDA_SMALL_NUMBER);
180     Объявляет — Chaos::FImplicitObjectPtr Object;
181     Если (HalfHeight < UE_KINDA_SMALL_NUMBER)
184       Записывает в Object значение MakeImplicitObjectPtr<Chaos::TSphere<Chaos::FReal, 3>>(ScaledSphylElem.Center, Radius)
186     Иначе
188       Объявляет — Chaos::FVec3 HalfExtents = ScaledSphylElem.Rotation.RotateVector(Chaos::FVec3(0, 0, HalfHeight));
189       Записывает в Object значение MakeImplicitObjectPtr<Chaos::FCapsule>(ScaledSphylElem.Center - HalfExtents, ScaledSphylElem.Center + HalfExtents, Radius)
192     Объявляет — TUniquePtr<Chaos::FPerShapeData> NewShape = NewShapeHelper(Object, Shapes.Num(), (void*)UnscaledSphyl.GetUserData(), UnscaledSphyl.GetCollisionEnabled());
193     Вызывает Shapes.Emplace(MoveTemp(NewShape))
194     Вызывает Geoms.Emplace(MoveTemp(Object))
196   Ветка препроцессора — #ifdef CREATE_STRAIGHT_CAPSULE_GEOMETRY_FOR_TAPERED_CAPSULES
197     Перебор — for (const FKTaperedCapsuleElem& UnscaledTaperedCapsule : InParams.Geometry->TaperedCapsuleElems)
199       Объявляет — const FKTaperedCapsuleElem ScaledTaperedCapsule = UnscaledTaperedCapsule.GetFinalScaled(Scale, InParams.LocalTransform);
200       Объявляет — Chaos::FReal HalfHeight = FMath::Max(ScaledTaperedCapsule.Length * 0.5f, UE_KINDA_SMALL_NUMBER);
201       Объявляет — const Chaos::FReal Radius0 = FMath::Max(ScaledTaperedCapsule.Radius0, UE_KINDA_SMALL_NUMBER);
202       Объявляет — const Chaos::FReal Radius1 = FMath::Max(ScaledTaperedCapsule.Radius1, UE_KINDA_SMALL_NUMBER);
204       Объявляет — Chaos::FImplicitObjectPtr Object;
205       Если (HalfHeight < UE_KINDA_SMALL_NUMBER)
208         Объявляет — const Chaos::FReal MaxRadius = FMath::Max(Radius0, Radius1);
209         Записывает в Object значение MakeImplicitObjectPtr<Chaos::TSphere<Chaos::FReal, 3>>(ScaledTaperedCapsule.Center, MaxRadius)
211       Иначе
213         Объявляет — Chaos::FVec3 HalfExtents = ScaledTaperedCapsule.Rotation.RotateVector(Chaos::FVec3(0, 0, HalfHeight));
214         Объявляет — const Chaos::FReal MeanRadius = 0.5f * (Radius0 + Radius1);
215         Записывает в Object значение MakeImplicitObjectPtr<Chaos::FCapsule>(ScaledTaperedCapsule.Center - HalfExtents, ScaledTaperedCapsule.Center + HalfExtents, MeanRadius)
218       Объявляет — TUniquePtr<Chaos::FPerShapeData> NewShape = NewShapeHelper(Object, Shapes.Num(), (void*)UnscaledTaperedCapsule.GetUserData(), UnscaledTaperedCapsule.GetCollisionEnabled());
219       Вызывает Shapes.Emplace(MoveTemp(NewShape))
220       Вызывает Geoms.Emplace(MoveTemp(Object))
222     Ветка препроцессора — #elif 0
223       Перебор — for (const FKTaperedCapsuleElem& TaperedCapsule : InParams.Geometry->TaperedCapsuleElems)
225         Вызывает ensure(FMath::IsNearlyEqual(Scale[0], Scale[1]) && FMath::IsNearlyEqual(Scale[1], Scale[2]))
226         Если (TaperedCapsule.Length == 0)
228           Объявляет — Chaos::TSphere<FReal, 3>* ImplicitSphere = new Chaos::TSphere<FReal, 3>(-half_extents, TaperedCapsule.Radius * Scale[0]);
229           Если (PhysicsProxy)
229             Вызывает PhysicsProxy->ImplicitObjects_GameThread.Add(ImplicitSphere)
230           Иначе
230             Если (OutOptShapes)
230               Вызывает OutOptShapes->Add({ ImplicitSphere,true,true,InActor })
232         Иначе
234           Объявляет — Chaos::FVec3 half_extents(0, 0, TaperedCapsule.Length / 2 * Scale[0]);
235           Объявляет — auto ImplicitCylinder = MakeUnique<Chaos::FCylinder>(-half_extents, half_extents, TaperedCapsule.Radius * Scale[0]);
236           Если (PhysicsProxy)
236             Вызывает PhysicsProxy->ImplicitObjects_GameThread.Add(MoveTemp(ImplicitSphere))
237           Иначе
237             Если (OutOptShapes)
237               Вызывает OutOptShapes->Add({ ImplicitSphere,true,true,InActor })
239           Объявляет — auto ImplicitSphereA = MakeUnique<Chaos::TSphere<FReal, 3>>(-half_extents, TaperedCapsule.Radius * Scale[0]);
240           Если (PhysicsProxy)
240             Вызывает PhysicsProxy->ImplicitObjects_GameThread.Add(MoveTemp(ImplicitSphereA))
241           Иначе
241             Если (OutOptShapes)
241               Вызывает OutOptShapes->Add({ ImplicitSphereA,true,true,InActor })
243           Объявляет — auto ImplicitSphereB = MakeUnique<Chaos::TSphere<FReal, 3>>(half_extents, TaperedCapsule.Radius * Scale[0]);
244           Если (PhysicsProxy)
244             Вызывает PhysicsProxy->ImplicitObjects_GameThread.Add(MoveTemp(ImplicitSphereB))
245           Иначе
245             Если (OutOptShapes)
245               Вызывает OutOptShapes->Add({ ImplicitSphereB,true,true,InActor })
249   Если (!InParams.Geometry->ConvexElems.IsEmpty())
252     Объявляет — FVector NetScale = Scale * InParams.LocalTransform.GetScale3D();
255     Записывает в NetScale.X значение FMath::Abs(NetScale.X) < UE_KINDA_SMALL_NUMBER ? UE_KINDA_SMALL_NUMBER : NetScale.X
256     Записывает в NetScale.Y значение FMath::Abs(NetScale.Y) < UE_KINDA_SMALL_NUMBER ? UE_KINDA_SMALL_NUMBER : NetScale.Y
257     Записывает в NetScale.Z значение FMath::Abs(NetScale.Z) < UE_KINDA_SMALL_NUMBER ? UE_KINDA_SMALL_NUMBER : NetScale.Z
259     Объявляет — const FVector NetScaleAbs = NetScale.GetAbs();
261     Объявляет — const FTransform ConvexTransform = FTransform(InParams.LocalTransform.GetRotation(), Scale * InParams.LocalTransform.GetTranslation(), FVector(1, 1, 1));
262     Объявляет — const bool bHasTranslationOrRotation = !ConvexTransform.GetTranslation().IsNearlyZero() || !ConvexTransform.GetRotation().IsIdentity();
263     Объявляет — const bool bNoScale = NetScale == FVector(1);
265     Перебор — for (const FKConvexElem& CollisionBody : InParams.Geometry->ConvexElems)
267       Если (const auto& ConvexImplicit = CollisionBody.GetChaosConvexMesh())
269         Объявляет — const FVector ScaledSize = (NetScaleAbs * CollisionBody.ElemBox.GetSize());
270         Объявляет — const Chaos::FReal CollisionMargin = FMath::Min<Chaos::FReal>(ScaledSize.GetMin() * CollisionMarginFraction, CollisionMarginMax);
274         Объявляет — Chaos::FImplicitObjectPtr Implicit;
275         Если (bNoScale)
277           Записывает в Implicit значение MakeImplicitObjectPtr<Chaos::TImplicitObjectInstanced<Chaos::FConvex>>(ConvexImplicit, CollisionMargin)
279         Иначе
281           Записывает в Implicit значение MakeImplicitObjectPtr<Chaos::TImplicitObjectScaled<Chaos::FConvex>>(ConvexImplicit, NetScale, CollisionMargin)
285         Если (bHasTranslationOrRotation)
287           Записывает в Implicit значение MakeImplicitObjectPtr<Chaos::TImplicitObjectTransformed<Chaos::FReal, 3>>(MoveTemp(Implicit), ConvexTransform)
290         Объявляет — TUniquePtr<Chaos::FPerShapeData> NewShape = NewShapeHelper(Implicit, Shapes.Num(), (void*)CollisionBody.GetUserData(), CollisionBody.GetCollisionEnabled());
291         Вызывает Shapes.Emplace(MoveTemp(NewShape))
292         Вызывает Geoms.Emplace(MoveTemp(Implicit))
298 Если (bMakeComplexGeometry)
300   Объявляет — const FTransform MeshTransform = FTransform(InParams.LocalTransform.GetRotation(), Scale * InParams.LocalTransform.GetTranslation(), FVector(1, 1, 1));
301   Объявляет — const bool bHasTranslationOrRotation = !MeshTransform.GetTranslation().IsNearlyZero() || !MeshTransform.GetRotation().IsIdentity();
304   Объявляет — FVector NetScale = Scale * InParams.LocalTransform.GetScale3D();
305   Объявляет — const bool bNoScale = FVector::PointsAreNear(NetScale, FVector(1), UE_KINDA_SMALL_NUMBER);
307   Перебор — for (auto& ChaosTriMesh : InParams.TriMeshGeometries)
309     Объявляет — Chaos::FImplicitObjectPtr Implicit;
310     Если (bNoScale)
312       Записывает в Implicit значение MakeImplicitObjectPtr<Chaos::TImplicitObjectInstanced<Chaos::FTriangleMeshImplicitObject>>(ChaosTriMesh)
314     Иначе
316       Записывает в Implicit значение MakeImplicitObjectPtr<Chaos::TImplicitObjectScaled<Chaos::FTriangleMeshImplicitObject>>(ChaosTriMesh, NetScale)
320     Если (bHasTranslationOrRotation)
322       Записывает в Implicit значение MakeImplicitObjectPtr<Chaos::TImplicitObjectTransformed<Chaos::FReal, 3>>(MoveTemp(Implicit), MeshTransform)
325     Вызывает ChaosTriMesh->SetCullsBackFaceRaycast(!InParams.bDoubleSided)
327     Объявляет — TUniquePtr<Chaos::FPerShapeData> NewShape = NewShapeHelper(Implicit,Shapes.Num(), nullptr, ECollisionEnabled::QueryAndPhysics, true);
328     Вызывает Shapes.Emplace(MoveTemp(NewShape))
329     Вызывает Geoms.Emplace(MoveTemp(Implicit))
```

<a id="sym-1344666"></a>

## ChaosInterface::CreateGeometry::__anonfa9898ed0102

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosInterfaceUtils.cpp, строка 104 · function

```
ChaosInterface::CreateGeometry::__anonfa9898ed0102(const Chaos::FImplicitObjectPtr& InGeom, int32 ShapeIdx, void* UserData, ECollisionEnabled::Type ShapeCollisionEnabled, bool bComplexShape = false)
```

Лямбда AST · строки 104–133

```
103 Захват лямбды — [&InParams, &CollisionTraceType]
105 Объявляет — TUniquePtr<Chaos::FPerShapeData> NewShape = Chaos::FShapeInstanceProxy::Make(ShapeIdx, InGeom);
106 Объявляет — const FBodyCollisionFilterData& CollisionFilterData = InParams.CollisionData.CollisionFilterData;
107 Объявляет — const Chaos::Filter::FShapeFilterData& ShapeFilterData = bComplexShape ? CollisionFilterData.ComplexShapeFilterData : CollisionFilterData.SimpleShapeFilterData;
108 Вызывает NewShape->SetShapeFilterData(ShapeFilterData)
109 Вызывает NewShape->SetFilterInstanceData(CollisionFilterData.FilterInstanceData)
110 Вызывает NewShape->SetCollisionTraceType(ConvertCollisionTraceFlag(CollisionTraceType))
111 Вызывает NewShape->UpdateShapeBounds(InParams.WorldTransform)
112 Вызывает NewShape->SetUserData(UserData)
116 Объявляет — bool bEnableSim = InParams.CollisionData.CollisionFlags.bEnableSimCollisionSimple || InParams.CollisionData.CollisionFlags.bEnableSimCollisionComplex;
117 Объявляет — bool bEnableQuery = InParams.CollisionData.CollisionFlags.bEnableQueryCollision;
118 Объявляет — bool bEnableProbe = InParams.CollisionData.CollisionFlags.bEnableProbeCollision;
119 Объявляет — const ECollisionEnabled::Type BodyCollisionEnabled = CollisionEnabledFromFlags(bEnableQuery, bEnableSim, bEnableProbe);
120 Объявляет — const ECollisionEnabled::Type CombinedCollisionEnabled = CollisionEnabledIntersection(BodyCollisionEnabled, ShapeCollisionEnabled);
121 Вызывает CollisionEnabledToFlags(CombinedCollisionEnabled, bEnableQuery, bEnableSim, bEnableProbe)
125 Обновляет bEnableSim операцией |= с bEnableProbe
128 Вызывает NewShape->SetSimEnabled(bEnableSim)
129 Вызывает NewShape->SetQueryEnabled(bEnableQuery)
130 Вызывает NewShape->SetIsProbe(bEnableProbe)
132 Возвращает NewShape
```

<a id="sym-1344667"></a>

## ChaosInterface::CalculateMassPropertiesFromShapeCollection

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosInterfaceUtils.cpp, строка 334 · function

```
void ChaosInterface::CalculateMassPropertiesFromShapeCollection(Chaos::FMassProperties & OutProperties,const TArray<FPhysicsShapeHandle> & InShapes,float InDensityKGPerCM)
```

AST · строки 334–343

```
336 Вызывает Chaos::CalculateMassPropertiesFromShapeCollection( OutProperties, InShapes.Num(), InDensityKGPerCM, TArray<bool>(), [&InShapes](int32 ShapeIndex) { return InShapes[ShapeIndex].Shape; } )
```

<a id="sym-1344668"></a>

## ChaosInterface::CalculateMassPropertiesFromShapeCollection::__anonfa9898ed0202

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosInterfaceUtils.cpp, строка 341 · function

```
ChaosInterface::CalculateMassPropertiesFromShapeCollection::__anonfa9898ed0202(int32 ShapeIndex)
```

Лямбда AST · строки 341–341

```
341 Захват лямбды — [&InShapes]
341 Возвращает InShapes[ShapeIndex].Shape
```

<a id="sym-1344669"></a>

## ChaosInterface::CalculateMassPropertiesFromShapeCollection

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosInterfaceUtils.cpp, строка 345 · function

```
void ChaosInterface::CalculateMassPropertiesFromShapeCollection(Chaos::FMassProperties & OutProperties,const Chaos::FShapesArray & InShapes,const TArray<bool> & bContributesToMass,float InDensityKGPerCM)
```

AST · строки 345–354

```
347 Вызывает Chaos::CalculateMassPropertiesFromShapeCollection( OutProperties, InShapes.Num(), InDensityKGPerCM, bContributesToMass, [&InShapes](int32 ShapeIndex) { return InShapes[ShapeIndex].Get(); } )
```

<a id="sym-1344670"></a>

## ChaosInterface::CalculateMassPropertiesFromShapeCollection::__anonfa9898ed0302

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosInterfaceUtils.cpp, строка 352 · function

```
ChaosInterface::CalculateMassPropertiesFromShapeCollection::__anonfa9898ed0302(int32 ShapeIndex)
```

Лямбда AST · строки 352–352

```
352 Захват лямбды — [&InShapes]
352 Возвращает InShapes[ShapeIndex].Get()
```

<a id="sym-1344671"></a>

## ChaosInterface::GetUserData

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosInterfaceWrapper.cpp, строка 12 · function

```
FBodyInstance * ChaosInterface::GetUserData(const Chaos::FGeometryParticle & Actor)
```

AST · строки 12–30

```
14 Объявляет — void* UserData = Actor.UserData();
15 Если (UserData)
17   Объявляет — FBodyInstance* BodyInstance = FChaosUserData::Get<FBodyInstance>(UserData);
18   Если (!BodyInstance)
21     Объявляет — FChaosUserEntityAppend* ChaosUserEntityAppend = FChaosUserData::Get<FChaosUserEntityAppend>(UserData);
22     Если (ChaosUserEntityAppend)
24       Записывает в BodyInstance значение FChaosUserData::Get<FBodyInstance>(ChaosUserEntityAppend->ChaosUserData)
27   Возвращает BodyInstance
29 Возвращает nullptr
```

<a id="sym-1344672"></a>

## ChaosInterface::GetUserData

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosInterfaceWrapper.cpp, строка 32 · function

```
UPhysicalMaterial * ChaosInterface::GetUserData(const Chaos::FChaosPhysicsMaterial & Material)
```

AST · строки 32–36

```
34 Объявляет — void* UserData = Material.UserData;
35 Возвращает UserData ? FChaosUserData::Get<UPhysicalMaterial>(UserData) : nullptr
```

<a id="sym-1344673"></a>

## ChaosInterface::GetPrimitiveComponentFromUserData

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosInterfaceWrapper.cpp, строка 38 · function

```
UPrimitiveComponent * ChaosInterface::GetPrimitiveComponentFromUserData(const Chaos::FGeometryParticle & Actor)
```

AST · строки 38–56

```
40 Объявляет — void* UserData = Actor.UserData();
41 Если (UserData)
43   Объявляет — UPrimitiveComponent* PrimitiveComponent = FChaosUserData::Get<UPrimitiveComponent>(UserData);
44   Если (!PrimitiveComponent)
47     Объявляет — FChaosUserEntityAppend* ChaosUserEntityAppend = FChaosUserData::Get<FChaosUserEntityAppend>(UserData);
48     Если (ChaosUserEntityAppend)
50       Записывает в PrimitiveComponent значение FChaosUserData::Get<UPrimitiveComponent>(ChaosUserEntityAppend->ChaosUserData)
53   Возвращает PrimitiveComponent
55 Возвращает nullptr
```

<a id="sym-1344674"></a>

## ChaosInterface::GetPhysicsObjectFromUserData

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosInterfaceWrapper.cpp, строка 58 · function

```
Chaos::FPhysicsObject * ChaosInterface::GetPhysicsObjectFromUserData(const Chaos::FGeometryParticle & Actor)
```

AST · строки 58–76

```
60 Объявляет — void* UserData = Actor.UserData();
61 Если (UserData)
63   Объявляет — Chaos::FPhysicsObject* PhysicsObject = FChaosUserData::Get<Chaos::FPhysicsObject>(UserData);
64   Если (!PhysicsObject)
67     Объявляет — FChaosUserEntityAppend* ChaosUserEntityAppend = FChaosUserData::Get<FChaosUserEntityAppend>(UserData);
68     Если (ChaosUserEntityAppend)
70       Записывает в PhysicsObject значение FChaosUserData::Get<Chaos::FPhysicsObject>(ChaosUserEntityAppend->ChaosUserData)
73   Возвращает PhysicsObject
75 Возвращает nullptr
```

<a id="sym-1344675"></a>

## ChaosInterface::HasValidUserData

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosInterfaceWrapper.cpp, строка 78 · function

```
bool ChaosInterface::HasValidUserData(const Chaos::FGeometryParticle & Actor)
```

AST · строки 78–86

```
80 Если (FChaosUserData* UserData = static_cast<FChaosUserData*>(Actor.UserData()))
82   Возвращает !UserData->Is<EChaosUserDataType::Invalid>()
85 Возвращает false
```

<a id="sym-1344676"></a>

## ChaosInterface::FScopedSceneReadLock::FScopedSceneReadLock

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosInterfaceWrapper.cpp, строка 88 · function

```
ChaosInterface::FScopedSceneReadLock::FScopedSceneReadLock(FPhysScene_Chaos & SceneIn)
```

AST · строки 88–95

```
89 Инициализирует — : Solver(SceneIn.GetSolver())
91 Если (Solver)
93   Вызывает Solver->GetExternalDataLock_External().ReadLock()
```

<a id="sym-1344677"></a>

## ChaosInterface::FScopedSceneReadLock::~FScopedSceneReadLock

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosInterfaceWrapper.cpp, строка 97 · function

```
ChaosInterface::FScopedSceneReadLock::~FScopedSceneReadLock()
```

AST · строки 97–103

```
99 Если (Solver)
101   Вызывает Solver->GetExternalDataLock_External().ReadUnlock()
```

<a id="sym-1344678"></a>

## __anon1f0b14e00111::GetSolverForActor

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosScopedSceneLock.cpp, строка 15 · function

```
Chaos::FPBDRigidsSolver * __anon1f0b14e00111::GetSolverForActor(const FPhysicsActorHandle & InActorHandle)
```

AST · строки 15–18

```
17 Возвращает InActorHandle->GetSolver<Chaos::FPBDRigidsSolver>()
```

<a id="sym-1344679"></a>

## FScopedSceneLock_Chaos::FScopedSceneLock_Chaos

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosScopedSceneLock.cpp, строка 21 · function

```
FScopedSceneLock_Chaos::FScopedSceneLock_Chaos(const FPhysicsActorHandle & InActorHandle,EPhysicsInterfaceScopedLockType InLockType)
```

AST · строки 21–26

```
22 Инициализирует — : LockType(InLockType)
24 Записывает в Solver значение GetSolverForActor(InActorHandle)
25 Вызывает LockScene()
```

<a id="sym-1344680"></a>

## FScopedSceneLock_Chaos::FScopedSceneLock_Chaos

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosScopedSceneLock.cpp, строка 28 · function

```
FScopedSceneLock_Chaos::FScopedSceneLock_Chaos(const FPhysicsActorHandle & InActorHandleA,const FPhysicsActorHandle & InActorHandleB,EPhysicsInterfaceScopedLockType InLockType)
```

AST · строки 28–50

```
29 Инициализирует — : LockType(InLockType)
31 Объявляет — FChaosScene* SceneA = GetSceneForActor(InActorHandleA);
32 Объявляет — FChaosScene* SceneB = GetSceneForActor(InActorHandleB);
33 Объявляет — FChaosScene* Scene = nullptr;
35 Если (SceneA == SceneB)
37   Записывает в Scene значение SceneA
39 Иначе
39   Если (!SceneA || !SceneB)
41     Записывает в Scene значение SceneA ? SceneA : SceneB
43   Иначе
45     Вызывает UE_LOGF(LogPhysics, Warning, "Attempted to aquire a physics scene lock for two paired actors that were not in the same scene. Skipping lock")
48 Записывает в Solver значение Scene ? Scene->GetSolver() : nullptr
49 Вызывает LockScene()
```

<a id="sym-1344681"></a>

## FScopedSceneLock_Chaos::FScopedSceneLock_Chaos

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosScopedSceneLock.cpp, строка 52 · function

```
FScopedSceneLock_Chaos::FScopedSceneLock_Chaos(FPhysicsActorHandle const * InActorHandle,EPhysicsInterfaceScopedLockType InLockType)
```

AST · строки 52–58

```
53 Инициализирует — : LockType(InLockType)
55 Объявляет — FChaosScene* Scene = GetSceneForActor(*InActorHandle);
56 Записывает в Solver значение Scene ? Scene->GetSolver() : nullptr
57 Вызывает LockScene()
```

<a id="sym-1344682"></a>

## FScopedSceneLock_Chaos::FScopedSceneLock_Chaos

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosScopedSceneLock.cpp, строка 60 · function

```
FScopedSceneLock_Chaos::FScopedSceneLock_Chaos(FPhysicsActorHandle const * InActorHandleA,FPhysicsActorHandle const * InActorHandleB,EPhysicsInterfaceScopedLockType InLockType)
```

AST · строки 60–82

```
61 Инициализирует — : LockType(InLockType)
63 Объявляет — FChaosScene* SceneA = (InActorHandleA != nullptr) ? GetSceneForActor(*InActorHandleA) : nullptr;
64 Объявляет — FChaosScene* SceneB = (InActorHandleB != nullptr) ? GetSceneForActor(*InActorHandleB) : nullptr;
65 Объявляет — FChaosScene* Scene = nullptr;
67 Если (SceneA == SceneB)
69   Записывает в Scene значение SceneA
71 Иначе
71   Если (!SceneA || !SceneB)
73     Записывает в Scene значение SceneA ? SceneA : SceneB
75   Иначе
77     Вызывает UE_LOGF(LogPhysics, Warning, "Attempted to aquire a physics scene lock for two paired actors that were not in the same scene. Skipping lock")
80 Записывает в Solver значение Scene ? Scene->GetSolver() : nullptr
81 Вызывает LockScene()
```

<a id="sym-1344683"></a>

## FScopedSceneLock_Chaos::FScopedSceneLock_Chaos

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosScopedSceneLock.cpp, строка 84 · function

```
FScopedSceneLock_Chaos::FScopedSceneLock_Chaos(FPhysicsConstraintHandle const * InConstraintHandle,EPhysicsInterfaceScopedLockType InLockType)
```

AST · строки 84–89

```
85 Инициализирует — : Solver(nullptr), LockType(InLockType)
88 Вызывает LockSceneForConstraint(InConstraintHandle)
```

<a id="sym-1344684"></a>

## FScopedSceneLock_Chaos::FScopedSceneLock_Chaos

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosScopedSceneLock.cpp, строка 91 · function

```
FScopedSceneLock_Chaos::FScopedSceneLock_Chaos(USkeletalMeshComponent * InSkelMeshComp,EPhysicsInterfaceScopedLockType InLockType)
```

AST · строки 91–110

```
92 Инициализирует — : LockType(InLockType)
94 Записывает в Solver значение nullptr
96 Если (InSkelMeshComp)
98   Перебор — for (FBodyInstance* BI : InSkelMeshComp->Bodies)
100     Объявляет — FChaosScene* Scene = GetSceneForActor(BI->GetPhysicsActor());
101     Если (Scene)
103       Записывает в Solver значение Scene->GetSolver()
104       Выходит из ближайшего цикла или switch — break;
109 Вызывает LockScene()
```

<a id="sym-1344685"></a>

## FScopedSceneLock_Chaos::FScopedSceneLock_Chaos

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosScopedSceneLock.cpp, строка 112 · function

```
FScopedSceneLock_Chaos::FScopedSceneLock_Chaos(Chaos::FPhysicsObjectHandle InObjectA,Chaos::FPhysicsObjectHandle InObjectB,EPhysicsInterfaceScopedLockType InLockType)
```

AST · строки 112–134

```
113 Инициализирует — : LockType(InLockType)
115 Объявляет — FChaosScene* SceneA = static_cast<FChaosScene*>(FPhysicsObjectExternalInterface::GetScene({ &InObjectA, 1 }));
116 Объявляет — FChaosScene* SceneB = static_cast<FChaosScene*>(FPhysicsObjectExternalInterface::GetScene({ &InObjectB, 1 }));
117 Объявляет — FChaosScene* Scene = nullptr;
119 Если (SceneA == SceneB)
121   Записывает в Scene значение SceneA
123 Иначе
123   Если (!SceneA || !SceneB)
125     Записывает в Scene значение SceneA ? SceneA : SceneB
127   Иначе
129     Вызывает UE_LOGF(LogPhysics, Warning, "Attempted to aquire a physics scene lock for two paired physics objects that were not in the same scene. Skipping lock")
132 Записывает в Solver значение Scene ? Scene->GetSolver() : nullptr
133 Вызывает LockScene()
```

<a id="sym-1344686"></a>

## FScopedSceneLock_Chaos::FScopedSceneLock_Chaos

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosScopedSceneLock.cpp, строка 136 · function

```
FScopedSceneLock_Chaos::FScopedSceneLock_Chaos(FChaosScene * InScene,EPhysicsInterfaceScopedLockType InLockType)
```

AST · строки 136–141

```
137 Инициализирует — : Solver(InScene ? InScene->GetSolver() : nullptr), LockType(InLockType)
140 Вызывает LockScene()
```

<a id="sym-1344687"></a>

## FScopedSceneLock_Chaos::FScopedSceneLock_Chaos

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosScopedSceneLock.cpp, строка 143 · function

```
FScopedSceneLock_Chaos::FScopedSceneLock_Chaos(FScopedSceneLock_Chaos && Other)
```

AST · строки 143–146

```
145 Записывает в *this значение MoveTemp(Other)
```

<a id="sym-1344688"></a>

## FScopedSceneLock_Chaos::operator =

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosScopedSceneLock.cpp, строка 148 · function

```
FScopedSceneLock_Chaos & FScopedSceneLock_Chaos::operator =(FScopedSceneLock_Chaos && Other)
```

Границы Ctags · строки 148–158

```
150 Записывает в Solver значение Other.Solver
151 Записывает в LockType значение Other.LockType
152 Записывает в ThreadContext значение Other.ThreadContext
153 Записывает в bHasLock значение Other.bHasLock
155 Записывает в Other.bHasLock значение false
156 Записывает в Other.Solver значение nullptr
157 Возвращает *this
```

<a id="sym-1344689"></a>

## FScopedSceneLock_Chaos::~FScopedSceneLock_Chaos

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosScopedSceneLock.cpp, строка 160 · function

```
FScopedSceneLock_Chaos::~FScopedSceneLock_Chaos()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 160–163

```
162 Вызывает Release()
```

<a id="sym-1344690"></a>

## FScopedSceneLock_Chaos::Release

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosScopedSceneLock.cpp, строка 165 · function

```
void FScopedSceneLock_Chaos::Release()
```

AST · строки 165–171

```
167 Если (bHasLock)
169   Вызывает UnlockScene()
```

<a id="sym-1344691"></a>

## FScopedSceneLock_Chaos::LockScene

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosScopedSceneLock.cpp, строка 173 · function

```
void FScopedSceneLock_Chaos::LockScene()
```

AST · строки 173–200

```
175 Объявляет — Chaos::FPhysSceneLock* SceneLock = GetSolverLock(Solver);
176 Если (!SceneLock)
178   Завершает вызов без значения
181 Выбор ветви — switch (LockType)
183   Ветка EPhysicsInterfaceScopedLockType::Read
184     Вызывает SceneLock->ReadLock()
185     Выходит из ближайшего цикла или switch — break;
186   Ветка EPhysicsInterfaceScopedLockType::Write
188     Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
189       Если (TransactionMode == EPhysicsInterfaceScopedTransactionMode::MultiServer && !Chaos::Private::FDstmScopedWriteLockInvalidationIgnore::WriteLocksInvalidationAreIgnored())
191         Вызывает UE::RemoteExecutor::TransactionRequiresMultiServerCommit(TEXT("Physics Write Lock"))
194     Вызывает SceneLock->WriteLock()
195     Выходит из ближайшего цикла или switch — break;
199 Записывает в bHasLock значение true
```

<a id="sym-1344692"></a>

## FScopedSceneLock_Chaos::UnlockScene

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosScopedSceneLock.cpp, строка 202 · function

```
void FScopedSceneLock_Chaos::UnlockScene()
```

AST · строки 202–221

```
204 Объявляет — Chaos::FPhysSceneLock* SceneLock = GetSolverLock(Solver);
205 Если (!SceneLock)
207   Завершает вызов без значения
210 Выбор ветви — switch (LockType)
212   Ветка EPhysicsInterfaceScopedLockType::Read
213     Вызывает SceneLock->ReadUnlock()
214     Выходит из ближайшего цикла или switch — break;
215   Ветка EPhysicsInterfaceScopedLockType::Write
216     Вызывает SceneLock->WriteUnlock()
217     Выходит из ближайшего цикла или switch — break;
220 Записывает в bHasLock значение false
```

<a id="sym-1344693"></a>

## FScopedSceneLock_Chaos::GetSceneForActor

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosScopedSceneLock.cpp, строка 223 · function

```
FChaosScene * FScopedSceneLock_Chaos::GetSceneForActor(const FPhysicsActorHandle & InActorHandle)
```

AST · строки 223–231

```
225 Если (InActorHandle)
227   Возвращает static_cast<FPhysScene*>(FChaosEngineInterface::GetCurrentScene(InActorHandle))
230 Возвращает nullptr
```

<a id="sym-1344694"></a>

## FScopedSceneLock_Chaos::GetSceneForActor

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosScopedSceneLock.cpp, строка 233 · function

```
FChaosScene * FScopedSceneLock_Chaos::GetSceneForActor(FPhysicsConstraintHandle const * InConstraintHandle)
```

AST · строки 233–247

```
235 Если (InConstraintHandle && InConstraintHandle->IsValid() && InConstraintHandle->Constraint->IsType(Chaos::EConstraintType::JointConstraintType))
237   Объявляет — Chaos::FJointConstraint* Constraint = static_cast<Chaos::FJointConstraint*>(InConstraintHandle->Constraint);
239   Объявляет — FConstraintInstanceBase* ConstraintInstance = (Constraint) ? FPhysicsUserData_Chaos::Get<FConstraintInstanceBase>(Constraint->GetUserData()) : nullptr;
240   Если (ConstraintInstance)
242     Возвращает ConstraintInstance->GetPhysicsScene()
246 Возвращает nullptr
```

<a id="sym-1344695"></a>

## FScopedSceneLock_Chaos::GetSolverLock

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosScopedSceneLock.cpp, строка 249 · function

```
Chaos::FPhysSceneLock * FScopedSceneLock_Chaos::GetSolverLock(Chaos::FPBDRigidsSolver * InSolver)
```

AST с фрагментами · строки 249–272

```
251 Если (!InSolver)
253   Возвращает nullptr
256 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
257   Выбор ветви — switch (ThreadContext)
259     Ветка EPhysicsInterfaceScopedThreadContext::Internal
260       Возвращает &InSolver->GetInternalDataLock()
261     Ветка EPhysicsInterfaceScopedThreadContext::External
262       Возвращает &InSolver->GetExternalDataLock_External()
263     Ветка default
265       Вызывает UE_LOGF(LogChaos, Fatal, "Unsupported thread context used.")
266       Возвращает nullptr
269   Ветка препроцессора — #else
270     Возвращает &InSolver->GetExternalDataLock_External()
```

<a id="sym-1344696"></a>

## FScopedSceneLock_Chaos::LockSceneForConstraint

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosScopedSceneLock.cpp, строка 274 · function

```
void FScopedSceneLock_Chaos::LockSceneForConstraint(FPhysicsConstraintHandle const * InConstraintHandle)
```

AST · строки 274–288

```
276 Если (InConstraintHandle)
278   Объявляет — FChaosScene* Scene = GetSceneForActor(InConstraintHandle);
279   Записывает в Solver значение Scene ? Scene->GetSolver() : nullptr
281 Ветка препроцессора — #if CHAOS_CHECKED
282   Если (!Solver)
284     Вызывает UE_LOGF(LogPhysics, Warning, "Failed to find Scene for constraint. Skipping lock")
287 Вызывает LockScene()
```

<a id="sym-1344697"></a>

## FScopedSceneLockWithContext_Chaos::FScopedSceneLockWithContext_Chaos

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosScopedSceneLock.cpp, строка 290 · function

```
FScopedSceneLockWithContext_Chaos::FScopedSceneLockWithContext_Chaos(const FPhysicsActorHandle & InActorHandle,EPhysicsInterfaceScopedLockType InLockType,EPhysicsInterfaceScopedThreadContext InThreadContext,EPhysicsInterfaceScopedTransactionMode InTransactionMode)
```

AST · строки 290–299

```
291 Инициализирует — : FScopedSceneLock_Chaos(InLockType)
293 Записывает в ThreadContext значение InThreadContext
294 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
295   Записывает в TransactionMode значение InTransactionMode
297 Записывает в Solver значение GetSolverForActor(InActorHandle)
298 Вызывает LockScene()
```

<a id="sym-1344698"></a>

## FScopedSceneLockWithContext_Chaos::FScopedSceneLockWithContext_Chaos

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosScopedSceneLock.cpp, строка 301 · function

```
FScopedSceneLockWithContext_Chaos::FScopedSceneLockWithContext_Chaos(FPhysicsConstraintHandle const * InConstraintHandle,EPhysicsInterfaceScopedLockType InLockType,EPhysicsInterfaceScopedThreadContext InThreadContext,EPhysicsInterfaceScopedTransactionMode InTransactionMode)
```

AST · строки 301–309

```
302 Инициализирует — : FScopedSceneLock_Chaos(InLockType)
304 Записывает в ThreadContext значение InThreadContext
305 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
306   Записывает в TransactionMode значение InTransactionMode
308 Вызывает LockSceneForConstraint(InConstraintHandle)
```

<a id="sym-1344699"></a>

## Chaos::Private::FDstmScopedWriteLockInvalidationIgnore::FDstmScopedWriteLockInvalidationIgnore

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosScopedSceneLock.cpp, строка 316 · function

```
Chaos::Private::FDstmScopedWriteLockInvalidationIgnore::FDstmScopedWriteLockInvalidationIgnore(bool bIgnore)
```

AST · строки 316–320

```
318 Записывает в bOldState значение bIgnoreWriteLockInvalidation
319 Записывает в bIgnoreWriteLockInvalidation значение bIgnore
```

<a id="sym-1344700"></a>

## Chaos::Private::FDstmScopedWriteLockInvalidationIgnore::~FDstmScopedWriteLockInvalidationIgnore

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosScopedSceneLock.cpp, строка 322 · function

```
Chaos::Private::FDstmScopedWriteLockInvalidationIgnore::~FDstmScopedWriteLockInvalidationIgnore()
```

Выполняет присваивание bIgnoreWriteLockInvalidation из bOldState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 322–325

```
324 Записывает в bIgnoreWriteLockInvalidation значение bOldState
```

<a id="sym-1344701"></a>

## Chaos::Private::FDstmScopedWriteLockInvalidationIgnore::WriteLocksInvalidationAreIgnored

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/ChaosScopedSceneLock.cpp, строка 327 · function

```
bool Chaos::Private::FDstmScopedWriteLockInvalidationIgnore::WriteLocksInvalidationAreIgnored()
```

AST · строки 327–330

```
329 Возвращает bIgnoreWriteLockInvalidation || UE::RemoteObject::Handle::IsTransactionallyPostMigratingObjects()
```

<a id="sym-1344702"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 32 · prototype

```
DEFINE_STAT(STAT_TotalPhysicsTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1344703"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 33 · prototype

```
DEFINE_STAT(STAT_NumCloths)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1344704"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 34 · prototype

```
DEFINE_STAT(STAT_NumClothVerts)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1344705"></a>

## GetGeometryType

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 67 · function

```
ECollisionShapeType GetGeometryType(const Chaos::FPerShapeData & Shape)
```

AST · строки 67–70

```
69 Возвращает ChaosInterface::GetType(*Shape.GetGeometry())
```

<a id="sym-1344706"></a>

## GetMaterialFromInternalFaceIndex

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 72 · function

```
Chaos::FChaosPhysicsMaterial * GetMaterialFromInternalFaceIndex(const FPhysicsShape & Shape,const FPhysicsActor & Actor,uint32 InternalFaceIndex)
```

AST · строки 72–96

```
74 Объявляет — const auto& Materials = Shape.GetMaterials();
75 Если (Materials.Num() > 0 && Actor.GetProxy())
77   Объявляет — Chaos::FPBDRigidsSolver* Solver = Actor.GetProxy()->GetSolver<Chaos::FPBDRigidsSolver>();
79   Если (ensure(Solver))
81     Если (Materials.Num() == 1)
83       Возвращает Solver->GetQueryMaterials_External().Get(Materials[0].InnerHandle)
86     Объявляет — uint8 Index = Shape.GetGeometry()->GetMaterialIndex(InternalFaceIndex);
88     Если (Materials.IsValidIndex(Index))
90       Возвращает Solver->GetQueryMaterials_External().Get(Materials[Index].InnerHandle)
95 Возвращает nullptr
```

<a id="sym-1344707"></a>

## GetMaterialFromInternalFaceIndexAndHitLocation

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 98 · function

```
Chaos::FChaosPhysicsMaterial * GetMaterialFromInternalFaceIndexAndHitLocation(const FPhysicsShape & Shape,const FPhysicsActor & Actor,uint32 InternalFaceIndex,const FVector & HitLocation)
```

AST · строки 98–171

```
100 Объявляет — using namespace ChaosInterface;
103 Вызывает SCOPE_CYCLE_COUNTER(STAT_QueryPhysicalMaterialMaskHit)
105 Если (Shape.GetMaterials().Num() > 0 && Actor.GetProxy())
107   Объявляет — Chaos::FPBDRigidsSolver* Solver = Actor.GetProxy()->GetSolver<Chaos::FPBDRigidsSolver>();
109   Если (ensure(Solver))
111     Если (Shape.GetMaterialMasks().Num() > 0)
113       Объявляет — UBodySetup* BodySetup = nullptr;
115       Если (const FBodyInstance* BodyInst = GetUserData(Actor))
117         Записывает в BodyInst значение FPhysicsInterface::ShapeToOriginalBodyInstance(BodyInst, &Shape)
118         Записывает в BodySetup значение BodyInst->GetBodySetup()
119         Объявляет — ECollisionShapeType GeomType = GetGeometryType(Shape);
121         Если (BodySetup && BodySetup->bSupportUVsAndFaceRemap && GetGeometryType(Shape) == ECollisionShapeType::Trimesh)
123           Объявляет — FVector Scale(1.0f, 1.0f, 1.0f);
124           Объявляет — const Chaos::FImplicitObject* Geometry = Shape.GetGeometry();
125           Если (const Chaos::TImplicitObjectScaled<Chaos::FTriangleMeshImplicitObject>* ScaledTrimesh = Chaos::TImplicitObjectScaled<Chaos::FTriangleMeshImplicitObject>::AsScaled(*Geometry))
127             Записывает в Scale значение ScaledTrimesh->GetScale()
131           Объявляет — Chaos::FRigidTransform3 ActorToWorld(Actor.X(), Actor.R(), Scale);
132           Объявляет — const FVector LocalHitPos = ActorToWorld.InverseTransformPosition(HitLocation);
134           Объявляет — uint8 Index = Shape.GetGeometry()->GetMaterialIndex(InternalFaceIndex);
135           Если (Shape.GetMaterialMasks().IsValidIndex(Index))
137             Объявляет — Chaos::FChaosPhysicsMaterialMask* Mask = nullptr;
139             Записывает в Mask значение Solver->GetQueryMaterialMasks_External().Get(Shape.GetMaterialMasks()[Index].InnerHandle)
142             Если (Mask && InternalFaceIndex < (uint32)BodySetup->FaceRemap.Num())
144               Объявляет — int32 RemappedFaceIndex = BodySetup->FaceRemap[InternalFaceIndex];
145               Объявляет — FVector2D UV;
148               Если (BodySetup->CalcUVAtLocation(LocalHitPos, RemappedFaceIndex, Mask->UVChannelIndex, UV))
150                 Объявляет — uint32 MapIdx = UPhysicalMaterialMask::GetPhysMatIndex(Mask->MaskData, Mask->SizeX, Mask->SizeY, Mask->AddressX, Mask->AddressY, UV.X, UV.Y);
151                 Объявляет — uint32 AdjustedMapIdx = Index * EPhysicalMaterialMaskColor::MAX + MapIdx;
152                 Если (Shape.GetMaterialMaskMaps().IsValidIndex(AdjustedMapIdx))
154                   Объявляет — uint32 MaterialIdx = Shape.GetMaterialMaskMaps()[AdjustedMapIdx];
155                   Если (Shape.GetMaterialMaskMapMaterials().IsValidIndex(MaterialIdx))
157                     Возвращает Solver->GetQueryMaterials_External().Get(Shape.GetMaterialMaskMapMaterials()[MaterialIdx].InnerHandle)
170 Возвращает GetMaterialFromInternalFaceIndex(Shape, Actor, InternalFaceIndex)
```

<a id="sym-1344708"></a>

## FPhysInterface_Chaos::FPhysInterface_Chaos

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 173 · function

```
FPhysInterface_Chaos::FPhysInterface_Chaos(const AWorldSettings * Settings)
```

AST · строки 173–176

```
174 Пустое тело функции.
```

<a id="sym-1344709"></a>

## FPhysInterface_Chaos::~FPhysInterface_Chaos

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 178 · function

```
FPhysInterface_Chaos::~FPhysInterface_Chaos()
```

AST · строки 178–180

```
179 Пустое тело функции.
```

<a id="sym-1344710"></a>

## FPhysInterface_Chaos::CreateMaterialMask

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 182 · function

```
FPhysicsMaterialMaskHandle FPhysInterface_Chaos::CreateMaterialMask(const UPhysicalMaterialMask * InMaterialMask)
```

AST · строки 182–187

```
184 Объявляет — Chaos::FMaterialMaskHandle NewHandle = Chaos::FPhysicalMaterialManager::Get().CreateMask();
185 Вызывает FPhysInterface_Chaos::UpdateMaterialMask(NewHandle, InMaterialMask)
186 Возвращает NewHandle
```

<a id="sym-1344711"></a>

## FPhysInterface_Chaos::UpdateMaterialMask

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 189 · function

```
void FPhysInterface_Chaos::UpdateMaterialMask(FPhysicsMaterialMaskHandle & InHandle,const UPhysicalMaterialMask * InMaterialMask)
```

AST · строки 189–200

```
191 Если (Chaos::FChaosPhysicsMaterialMask* MaterialMask = InHandle.Get())
193   Вызывает InMaterialMask->GenerateMaskData(MaterialMask->MaskData, MaterialMask->SizeX, MaterialMask->SizeY)
194   Записывает в MaterialMask->UVChannelIndex значение InMaterialMask->UVChannelIndex
195   Записывает в MaterialMask->AddressX значение static_cast<int32>(InMaterialMask->AddressX)
196   Записывает в MaterialMask->AddressY значение static_cast<int32>(InMaterialMask->AddressY)
199 Вызывает Chaos::FPhysicalMaterialManager::Get().UpdateMaterialMask(InHandle)
```

<a id="sym-1344712"></a>

## FPhysInterface_Chaos::GetCurrentSceneForComponent

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 202 · function

```
FPhysScene * FPhysInterface_Chaos::GetCurrentSceneForComponent(USceneComponent * InComponent)
```

AST · строки 202–224

```
204 Если (!InComponent)
206   Возвращает nullptr
209 Если (UPrimitiveComponent* PrimComp = Cast<UPrimitiveComponent>(InComponent))
211   Объявляет — FBodyInstance* BodyInstance = PrimComp->GetBodyInstance();
212   Если (BodyInstance && BodyInstance->GetPhysicsActorHandle())
214     Возвращает static_cast<FPhysScene*>(GetCurrentScene(BodyInstance->GetPhysicsActorHandle()))
218 Если (UWorld* ComponentWorld = InComponent->GetWorld())
220   Возвращает ComponentWorld->GetPhysicsScene()
223 Возвращает nullptr
```

<a id="sym-1344713"></a>

## FPhysInterface_Chaos::IsInScene

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 226 · function

```
bool FPhysInterface_Chaos::IsInScene(const FPhysicsActorHandle & InActorReference)
```

AST · строки 226–229

```
228 Возвращает (GetCurrentScene(InActorReference) != nullptr)
```

<a id="sym-1344714"></a>

## FPhysInterface_Chaos::FlushScene

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 231 · function

```
void FPhysInterface_Chaos::FlushScene(FPhysScene * InScene)
```

Передаёт управление InScene->Flush без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 231–234

```
233 Вызывает InScene->Flush()
```

<a id="sym-1344715"></a>

## ConvertMotionType

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 236 · function

```
Chaos::EJointMotionType ConvertMotionType(ELinearConstraintMotion InEngineType)
```

AST · строки 236–247

```
238 Если (InEngineType == ELinearConstraintMotion::LCM_Free)
239   Возвращает Chaos::EJointMotionType::Free
240 Иначе
240   Если (InEngineType == ELinearConstraintMotion::LCM_Limited)
241     Возвращает Chaos::EJointMotionType::Limited
242   Иначе
242     Если (InEngineType == ELinearConstraintMotion::LCM_Locked)
243       Возвращает Chaos::EJointMotionType::Locked
244     Иначе
245       Вызывает ensure(false)
246 Возвращает Chaos::EJointMotionType::Locked
```

<a id="sym-1344716"></a>

## FPhysInterface_Chaos::SetLinearMotionLimitType_AssumesLocked

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 249 · function

```
void FPhysInterface_Chaos::SetLinearMotionLimitType_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef,PhysicsInterfaceTypes::ELimitAxis InAxis,ELinearConstraintMotion InMotion)
```

AST · строки 249–273

```
251 Если (InConstraintRef.IsValid() && InConstraintRef.Constraint->IsType(Chaos::EConstraintType::JointConstraintType))
253   Если (Chaos::FJointConstraint* Constraint = static_cast<Chaos::FJointConstraint*>(InConstraintRef.Constraint))
255     Выбор ветви — switch (InAxis)
257       Ветка PhysicsInterfaceTypes::ELimitAxis::X
258         Вызывает Constraint->SetLinearMotionTypesX(ConvertMotionType(InMotion))
259         Выходит из ближайшего цикла или switch — break;
261       Ветка PhysicsInterfaceTypes::ELimitAxis::Y
262         Вызывает Constraint->SetLinearMotionTypesY(ConvertMotionType(InMotion))
263         Выходит из ближайшего цикла или switch — break;
265       Ветка PhysicsInterfaceTypes::ELimitAxis::Z
266         Вызывает Constraint->SetLinearMotionTypesZ(ConvertMotionType(InMotion))
267         Выходит из ближайшего цикла или switch — break;
268       Ветка default
269         Вызывает ensure(false)
```

<a id="sym-1344717"></a>

## ConvertMotionType

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 275 · function

```
Chaos::EJointMotionType ConvertMotionType(EAngularConstraintMotion InEngineType)
```

AST · строки 275–286

```
277 Если (InEngineType == EAngularConstraintMotion::ACM_Free)
278   Возвращает Chaos::EJointMotionType::Free
279 Иначе
279   Если (InEngineType == EAngularConstraintMotion::ACM_Limited)
280     Возвращает Chaos::EJointMotionType::Limited
281   Иначе
281     Если (InEngineType == EAngularConstraintMotion::ACM_Locked)
282       Возвращает Chaos::EJointMotionType::Locked
283     Иначе
284       Вызывает ensure(false)
285 Возвращает Chaos::EJointMotionType::Locked
```

<a id="sym-1344718"></a>

## FPhysInterface_Chaos::SetAngularMotionLimitType_AssumesLocked

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 289 · function

```
void FPhysInterface_Chaos::SetAngularMotionLimitType_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef,PhysicsInterfaceTypes::ELimitAxis InAxis,EAngularConstraintMotion InMotion)
```

AST · строки 289–318

```
292 Операция — static_assert(((int32)Chaos::EJointAngularConstraintIndex::Twist == 0), "EJointAngularConstraintIndex has changed");
293 Операция — static_assert(((int32)Chaos::EJointAngularConstraintIndex::Swing1 == 2), "EJointAngularConstraintIndex has changed");
294 Операция — static_assert(((int32)Chaos::EJointAngularConstraintIndex::Swing2 == 1), "EJointAngularConstraintIndex has changed");
296 Если (InConstraintRef.IsValid() && InConstraintRef.Constraint->IsType(Chaos::EConstraintType::JointConstraintType))
298   Если (Chaos::FJointConstraint* Constraint = static_cast<Chaos::FJointConstraint*>(InConstraintRef.Constraint))
300     Выбор ветви — switch (InAxis)
302       Ветка PhysicsInterfaceTypes::ELimitAxis::Twist
303         Вызывает Constraint->SetAngularMotionTypesX(ConvertMotionType(InMotion))
304         Выходит из ближайшего цикла или switch — break;
306       Ветка PhysicsInterfaceTypes::ELimitAxis::Swing1
307         Вызывает Constraint->SetAngularMotionTypesZ(ConvertMotionType(InMotion))
308         Выходит из ближайшего цикла или switch — break;
310       Ветка PhysicsInterfaceTypes::ELimitAxis::Swing2
311         Вызывает Constraint->SetAngularMotionTypesY(ConvertMotionType(InMotion))
312         Выходит из ближайшего цикла или switch — break;
313       Ветка default
314         Вызывает ensure(false)
```

<a id="sym-1344719"></a>

## FPhysInterface_Chaos::UpdateLinearLimitParams_AssumesLocked

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 320 · function

```
void FPhysInterface_Chaos::UpdateLinearLimitParams_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef,float InLimit,float InAverageMass,const FLinearConstraint & InParams)
```

AST · строки 320–336

```
322 Если (InConstraintRef.IsValid() && InConstraintRef.Constraint->IsType(Chaos::EConstraintType::JointConstraintType))
324   Если (Chaos::FJointConstraint* Constraint = static_cast<Chaos::FJointConstraint*>(InConstraintRef.Constraint))
326     Вызывает Constraint->SetLinearLimit(InLimit)
328     Вызывает Constraint->SetSoftLinearLimitsEnabled(InParams.bSoftConstraint)
329     Вызывает Constraint->SetSoftLinearStiffness(Chaos::ConstraintSettings::SoftLinearStiffnessScale() * InParams.Stiffness)
330     Вызывает Constraint->SetSoftLinearDamping(Chaos::ConstraintSettings::SoftLinearDampingScale() * InParams.Damping)
331     Вызывает Constraint->SetLinearContactDistance(InParams.ContactDistance)
332     Вызывает Constraint->SetLinearRestitution(InParams.Restitution)
```

<a id="sym-1344720"></a>

## FPhysInterface_Chaos::UpdateConeLimitParams_AssumesLocked

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 338 · function

```
void FPhysInterface_Chaos::UpdateConeLimitParams_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef,float InAverageMass,const FConeConstraint & InParams)
```

AST · строки 338–357

```
340 Если (InConstraintRef.IsValid() && InConstraintRef.Constraint->IsType(Chaos::EConstraintType::JointConstraintType))
342   Если (Chaos::FJointConstraint* Constraint = static_cast<Chaos::FJointConstraint*>(InConstraintRef.Constraint))
344     Объявляет — Chaos::FVec3 Limit = Constraint->GetAngularLimits();
345     Записывает в Limit[(int32)Chaos::EJointAngularConstraintIndex::Swing1] значение FMath::DegreesToRadians(InParams.Swing1LimitDegrees)
346     Записывает в Limit[(int32)Chaos::EJointAngularConstraintIndex::Swing2] значение FMath::DegreesToRadians(InParams.Swing2LimitDegrees)
347     Вызывает Constraint->SetAngularLimits(Limit)
349     Вызывает Constraint->SetSoftSwingLimitsEnabled(InParams.bSoftConstraint)
350     Вызывает Constraint->SetSoftSwingStiffness(Chaos::ConstraintSettings::SoftAngularStiffnessScale() * InParams.Stiffness)
351     Вызывает Constraint->SetSoftSwingDamping(Chaos::ConstraintSettings::SoftAngularDampingScale() * InParams.Damping)
352     Вызывает Constraint->SetSwingContactDistance(InParams.ContactDistance)
353     Вызывает Constraint->SetSwingRestitution(InParams.Restitution)
```

<a id="sym-1344721"></a>

## FPhysInterface_Chaos::UpdateTwistLimitParams_AssumesLocked

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 359 · function

```
void FPhysInterface_Chaos::UpdateTwistLimitParams_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef,float InAverageMass,const FTwistConstraint & InParams)
```

AST · строки 359–378

```
361 Если (InConstraintRef.IsValid() && InConstraintRef.Constraint->IsType(Chaos::EConstraintType::JointConstraintType))
363   Если (Chaos::FJointConstraint* Constraint = static_cast<Chaos::FJointConstraint*>(InConstraintRef.Constraint))
365     Объявляет — Chaos::FVec3 Limit = Constraint->GetAngularLimits();
366     Записывает в Limit[(int32)Chaos::EJointAngularConstraintIndex::Twist] значение FMath::DegreesToRadians(InParams.TwistLimitDegrees)
367     Вызывает Constraint->SetAngularLimits(Limit)
369     Вызывает Constraint->SetSoftTwistLimitsEnabled(InParams.bSoftConstraint)
370     Вызывает Constraint->SetSoftTwistStiffness(Chaos::ConstraintSettings::SoftAngularStiffnessScale() * InParams.Stiffness)
371     Вызывает Constraint->SetSoftTwistDamping(Chaos::ConstraintSettings::SoftAngularDampingScale() * InParams.Damping)
372     Вызывает Constraint->SetTwistContactDistance(InParams.ContactDistance)
373     Вызывает Constraint->SetTwistRestitution(InParams.Restitution)
```

<a id="sym-1344722"></a>

## FPhysInterface_Chaos::UpdateLinearDrive_AssumesLocked

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 380 · function

```
void FPhysInterface_Chaos::UpdateLinearDrive_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef,const FLinearDriveConstraint & InDriveParams,bool InInitialize)
```

AST · строки 380–421

```
382 Если (InConstraintRef.IsValid() && InConstraintRef.Constraint->IsType(Chaos::EConstraintType::JointConstraintType))
384   Если (Chaos::FJointConstraint* Constraint = static_cast<Chaos::FJointConstraint*>(InConstraintRef.Constraint))
386     Вызывает Constraint->SetLinearPositionDriveXEnabled(false)
387     Вызывает Constraint->SetLinearPositionDriveYEnabled(false)
388     Вызывает Constraint->SetLinearPositionDriveZEnabled(false)
390     Вызывает Constraint->SetLinearVelocityDriveXEnabled(false)
391     Вызывает Constraint->SetLinearVelocityDriveYEnabled(false)
392     Вызывает Constraint->SetLinearVelocityDriveZEnabled(false)
394     Объявляет — bool bPositionDriveEnabled = InDriveParams.IsPositionDriveEnabled();
395     Если (bPositionDriveEnabled)
397       Вызывает Constraint->SetLinearPositionDriveXEnabled(InDriveParams.XDrive.bEnablePositionDrive)
398       Вызывает Constraint->SetLinearPositionDriveYEnabled(InDriveParams.YDrive.bEnablePositionDrive)
399       Вызывает Constraint->SetLinearPositionDriveZEnabled(InDriveParams.ZDrive.bEnablePositionDrive)
400       Если (InInitialize || FMath::IsNearlyEqual(Constraint->GetLinearPlasticityLimit(), (Chaos::FReal)FLT_MAX))
402         Вызывает Constraint->SetLinearDrivePositionTarget(InDriveParams.PositionTarget)
406     Объявляет — bool bVelocityDriveEnabled = InDriveParams.IsVelocityDriveEnabled();
407     Если (bVelocityDriveEnabled)
409       Вызывает Constraint->SetLinearVelocityDriveXEnabled(InDriveParams.XDrive.bEnableVelocityDrive)
410       Вызывает Constraint->SetLinearVelocityDriveYEnabled(InDriveParams.YDrive.bEnableVelocityDrive)
411       Вызывает Constraint->SetLinearVelocityDriveZEnabled(InDriveParams.ZDrive.bEnableVelocityDrive)
412       Вызывает Constraint->SetLinearDriveVelocityTarget(InDriveParams.VelocityTarget)
415     Вызывает Constraint->SetLinearDriveForceMode(InDriveParams.bAccelerationMode ? Chaos::EJointForceMode::Acceleration : Chaos::EJointForceMode::Force)
416     Вызывает Constraint->SetLinearDriveStiffness(Chaos::ConstraintSettings::LinearDriveStiffnessScale() * Chaos::FVec3(InDriveParams.XDrive.Stiffness, InDriveParams.YDrive.Stiffness, InDriveParams.ZDrive.Stiffness))
417     Вызывает Constraint->SetLinearDriveDamping(Chaos::ConstraintSettings::LinearDriveDampingScale() * Chaos::FVec3(InDriveParams.XDrive.Damping, InDriveParams.YDrive.Damping, InDriveParams.ZDrive.Damping))
418     Вызывает Constraint->SetLinearDriveMaxForce(Chaos::FVec3(InDriveParams.XDrive.MaxForce, InDriveParams.YDrive.MaxForce, InDriveParams.ZDrive.MaxForce))
```

<a id="sym-1344723"></a>

## FPhysInterface_Chaos::UpdateAngularDrive_AssumesLocked

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 423 · function

```
void FPhysInterface_Chaos::UpdateAngularDrive_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef,const FAngularDriveConstraint & InDriveParams,bool InInitialize)
```

AST · строки 423–499

```
425 Если (InConstraintRef.IsValid() && InConstraintRef.Constraint->IsType(Chaos::EConstraintType::JointConstraintType))
427   Если (Chaos::FJointConstraint* Constraint = static_cast<Chaos::FJointConstraint*>(InConstraintRef.Constraint))
429     Вызывает Constraint->SetAngularSLerpPositionDriveEnabled(false)
430     Вызывает Constraint->SetAngularTwistPositionDriveEnabled(false)
431     Вызывает Constraint->SetAngularSwingPositionDriveEnabled(false)
433     Вызывает Constraint->SetAngularSLerpVelocityDriveEnabled(false)
434     Вызывает Constraint->SetAngularTwistVelocityDriveEnabled(false)
435     Вызывает Constraint->SetAngularSwingVelocityDriveEnabled(false)
437     Объявляет — bool bPositionDriveEnabled = InDriveParams.IsOrientationDriveEnabled();
438     Если (bPositionDriveEnabled)
440       Если (InDriveParams.AngularDriveMode == EAngularDriveMode::TwistAndSwing)
442         Вызывает Constraint->SetAngularTwistPositionDriveEnabled(InDriveParams.TwistDrive.bEnablePositionDrive)
443         Вызывает Constraint->SetAngularSwingPositionDriveEnabled(InDriveParams.SwingDrive.bEnablePositionDrive)
445       Иначе
447         Вызывает Constraint->SetAngularSLerpPositionDriveEnabled(InDriveParams.SlerpDrive.bEnablePositionDrive)
450       Если (InInitialize || FMath::IsNearlyEqual(Constraint->GetAngularPlasticityLimit(), (Chaos::FReal)FLT_MAX))
453         Вызывает Constraint->SetAngularDrivePositionTarget(Chaos::FRotation3(InDriveParams.OrientationTarget.Quaternion()))
457     Объявляет — bool bVelocityDriveEnabled = InDriveParams.IsVelocityDriveEnabled();
458     Если (bVelocityDriveEnabled)
460       Если (InDriveParams.AngularDriveMode == EAngularDriveMode::TwistAndSwing)
462         Вызывает Constraint->SetAngularTwistVelocityDriveEnabled(InDriveParams.TwistDrive.bEnableVelocityDrive)
463         Вызывает Constraint->SetAngularSwingVelocityDriveEnabled(InDriveParams.SwingDrive.bEnableVelocityDrive)
465       Иначе
467         Вызывает Constraint->SetAngularSLerpVelocityDriveEnabled(InDriveParams.SlerpDrive.bEnableVelocityDrive)
470       Если (!FMath::IsNearlyEqual(Constraint->GetAngularPlasticityLimit(), (Chaos::FReal)FLT_MAX))
473         Если (!Constraint->GetAngularDriveVelocityTarget().IsZero())
475           Вызывает Constraint->SetAngularDriveVelocityTarget(FVector(ForceInitToZero))
478       Иначе
480         Вызывает Constraint->SetAngularDriveVelocityTarget(InDriveParams.AngularVelocityTarget * 2.0f * UE_PI)
484     Вызывает Constraint->SetAngularDriveForceMode(InDriveParams.bAccelerationMode ? Chaos::EJointForceMode::Acceleration : Chaos::EJointForceMode::Force)
485     Если (InDriveParams.AngularDriveMode == EAngularDriveMode::TwistAndSwing)
487       Вызывает Constraint->SetAngularDriveStiffness(Chaos::ConstraintSettings::AngularDriveStiffnessScale() * Chaos::FVec3(InDriveParams.TwistDrive.Stiffness, InDriveParams.SwingDrive.Stiffness, InDriveParams.SwingDrive.Stiffness))
488       Вызывает Constraint->SetAngularDriveDamping(Chaos::ConstraintSettings::AngularDriveDampingScale() * Chaos::FVec3(InDriveParams.TwistDrive.Damping, InDriveParams.SwingDrive.Damping, InDriveParams.SwingDrive.Damping))
489       Вызывает Constraint->SetAngularDriveMaxTorque(Chaos::FVec3(InDriveParams.TwistDrive.MaxForce, InDriveParams.SwingDrive.MaxForce, InDriveParams.SwingDrive.MaxForce))
491     Иначе
493       Вызывает Constraint->SetAngularDriveStiffness(Chaos::ConstraintSettings::AngularDriveStiffnessScale() * Chaos::FVec3(InDriveParams.SlerpDrive.Stiffness))
494       Вызывает Constraint->SetAngularDriveDamping(Chaos::ConstraintSettings::AngularDriveDampingScale() * Chaos::FVec3(InDriveParams.SlerpDrive.Damping))
495       Вызывает Constraint->SetAngularDriveMaxTorque(Chaos::FVec3(InDriveParams.SlerpDrive.MaxForce, InDriveParams.SlerpDrive.MaxForce, InDriveParams.SlerpDrive.MaxForce))
```

<a id="sym-1344724"></a>

## FPhysInterface_Chaos::UpdateDriveTarget_AssumesLocked

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 501 · function

```
void FPhysInterface_Chaos::UpdateDriveTarget_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef,const FLinearDriveConstraint & InLinDrive,const FAngularDriveConstraint & InAngDrive,bool InInitialize)
```

AST · строки 501–508

```
503 Если (InConstraintRef.IsValid())
505   Вызывает UpdateLinearDrive_AssumesLocked(InConstraintRef, InLinDrive, InInitialize)
506   Вызывает UpdateAngularDrive_AssumesLocked(InConstraintRef, InAngDrive, InInitialize)
```

<a id="sym-1344725"></a>

## FPhysInterface_Chaos::ExecuteOnUnbrokenConstraintReadOnly

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 510 · function

```
bool FPhysInterface_Chaos::ExecuteOnUnbrokenConstraintReadOnly(const FPhysicsConstraintHandle & InConstraintRef,TFunctionRef<void (const FPhysicsConstraintHandle &)> Func)
```

AST · строки 510–519

```
512 Если (!IsBroken(InConstraintRef))
514   Объявляет — FScopedSceneLock_Chaos SceneLock(&InConstraintRef, EPhysicsInterfaceScopedLockType::Read);
515   Вызывает Func(InConstraintRef)
516   Возвращает true
518 Возвращает false
```

<a id="sym-1344726"></a>

## FPhysInterface_Chaos::ExecuteOnUnbrokenConstraintReadWrite

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 521 · function

```
bool FPhysInterface_Chaos::ExecuteOnUnbrokenConstraintReadWrite(const FPhysicsConstraintHandle & InConstraintRef,TFunctionRef<void (const FPhysicsConstraintHandle &)> Func)
```

AST · строки 521–530

```
523 Если (!IsBroken(InConstraintRef))
525   Объявляет — FScopedSceneLock_Chaos SceneLock(&InConstraintRef, EPhysicsInterfaceScopedLockType::Write);
526   Вызывает Func(InConstraintRef)
527   Возвращает true
529 Возвращает false
```

<a id="sym-1344727"></a>

## FPhysInterface_Chaos::ExecuteRead

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 532 · function

```
bool FPhysInterface_Chaos::ExecuteRead(const FPhysicsActorHandle & InActorReference,TFunctionRef<void (const FPhysicsActorHandle & Actor)> InCallable)
```

AST · строки 532–542

```
534 Если (InActorReference)
536   Объявляет — FScopedSceneLock_Chaos SceneLock(InActorReference, EPhysicsInterfaceScopedLockType::Read);
538   Вызывает InCallable(InActorReference)
539   Возвращает true
541 Возвращает false
```

<a id="sym-1344728"></a>

## FPhysInterface_Chaos::ExecuteRead

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 544 · function

```
bool FPhysInterface_Chaos::ExecuteRead(USkeletalMeshComponent * InMeshComponent,TFunctionRef<void ()> InCallable)
```

AST · строки 544–549

```
546 Объявляет — FScopedSceneLock_Chaos SceneLock(InMeshComponent, EPhysicsInterfaceScopedLockType::Read);
547 Вызывает InCallable()
548 Возвращает true
```

<a id="sym-1344729"></a>

## FPhysInterface_Chaos::ExecuteRead

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 551 · function

```
bool FPhysInterface_Chaos::ExecuteRead(const FPhysicsActorHandle & InActorReferenceA,const FPhysicsActorHandle & InActorReferenceB,TFunctionRef<void (const FPhysicsActorHandle & ActorA,const FPhysicsActorHandle & ActorB)> InCallable)
```

AST · строки 551–556

```
553 Объявляет — FScopedSceneLock_Chaos SceneLock(InActorReferenceA, InActorReferenceB, EPhysicsInterfaceScopedLockType::Read);
554 Вызывает InCallable(InActorReferenceA, InActorReferenceB)
555 Возвращает true
```

<a id="sym-1344730"></a>

## FPhysInterface_Chaos::ExecuteRead

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 558 · function

```
bool FPhysInterface_Chaos::ExecuteRead(const FPhysicsConstraintHandle & InConstraintRef,TFunctionRef<void (const FPhysicsConstraintHandle & Constraint)> InCallable)
```

AST · строки 558–568

```
560 Если (InConstraintRef.IsValid())
562   Объявляет — FScopedSceneLock_Chaos SceneLock(&InConstraintRef, EPhysicsInterfaceScopedLockType::Read);
563   Вызывает InCallable(InConstraintRef)
564   Возвращает true
567 Возвращает false
```

<a id="sym-1344731"></a>

## FPhysInterface_Chaos::ExecuteRead

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 570 · function

```
bool FPhysInterface_Chaos::ExecuteRead(FPhysScene * InScene,TFunctionRef<void ()> InCallable)
```

AST · строки 570–580

```
572 Если (InScene)
574   Объявляет — FScopedSceneLock_Chaos SceneLock(InScene, EPhysicsInterfaceScopedLockType::Read);
575   Вызывает InCallable()
576   Возвращает true
579 Возвращает false
```

<a id="sym-1344732"></a>

## FPhysInterface_Chaos::ExecuteRead

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 582 · function

```
bool FPhysInterface_Chaos::ExecuteRead(Chaos::FPhysicsObject * InObjectA,Chaos::FPhysicsObject * InObjectB,TFunctionRef<void (Chaos::FPhysicsObject * InObjectA,Chaos::FPhysicsObject * InObjectB)> InCallable)
```

AST · строки 582–587

```
584 Объявляет — FScopedSceneLock_Chaos SceneLock(InObjectA, InObjectB, EPhysicsInterfaceScopedLockType::Read);
585 Вызывает InCallable(InObjectA, InObjectB)
586 Возвращает true
```

<a id="sym-1344733"></a>

## FPhysInterface_Chaos::ExecuteWrite

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 589 · function

```
bool FPhysInterface_Chaos::ExecuteWrite(const FPhysicsActorHandle & InActorReference,TFunctionRef<void (const FPhysicsActorHandle & Actor)> InCallable)
```

AST · строки 589–599

```
591 Если (InActorReference)
593   Объявляет — FScopedSceneLock_Chaos SceneLock(InActorReference, EPhysicsInterfaceScopedLockType::Write);
594   Вызывает InCallable(InActorReference)
595   Возвращает true
598 Возвращает false
```

<a id="sym-1344734"></a>

## FPhysInterface_Chaos::ExecuteWrite

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 601 · function

```
bool FPhysInterface_Chaos::ExecuteWrite(FPhysicsActorHandle & InActorReference,TFunctionRef<void (FPhysicsActorHandle & Actor)> InCallable)
```

AST · строки 601–611

```
603 Если (InActorReference)
605   Объявляет — FScopedSceneLock_Chaos SceneLock(InActorReference, EPhysicsInterfaceScopedLockType::Write);
606   Вызывает InCallable(InActorReference)
607   Возвращает true
610 Возвращает false
```

<a id="sym-1344735"></a>

## FPhysInterface_Chaos::ExecuteWrite

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 613 · function

```
bool FPhysInterface_Chaos::ExecuteWrite(const FPhysicsActorHandle & InActorReferenceA,const FPhysicsActorHandle & InActorReferenceB,TFunctionRef<void (const FPhysicsActorHandle & ActorA,const FPhysicsActorHandle & ActorB)> InCallable)
```

AST · строки 613–618

```
615 Объявляет — FScopedSceneLock_Chaos SceneLock(InActorReferenceA, InActorReferenceB, EPhysicsInterfaceScopedLockType::Write);
616 Вызывает InCallable(InActorReferenceA, InActorReferenceB)
617 Возвращает true
```

<a id="sym-1344736"></a>

## FPhysInterface_Chaos::ExecuteWrite

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 620 · function

```
bool FPhysInterface_Chaos::ExecuteWrite(const FPhysicsConstraintHandle & InConstraintRef,TFunctionRef<void (const FPhysicsConstraintHandle & Constraint)> InCallable)
```

AST · строки 620–630

```
622 Если (InConstraintRef.IsValid())
624   Объявляет — FScopedSceneLock_Chaos SceneLock(&InConstraintRef, EPhysicsInterfaceScopedLockType::Write);
625   Вызывает InCallable(InConstraintRef)
626   Возвращает true
629 Возвращает false
```

<a id="sym-1344737"></a>

## FPhysInterface_Chaos::ExecuteWrite

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 632 · function

```
bool FPhysInterface_Chaos::ExecuteWrite(USkeletalMeshComponent * InMeshComponent,TFunctionRef<void ()> InCallable)
```

AST · строки 632–637

```
634 Объявляет — FScopedSceneLock_Chaos SceneLock(InMeshComponent, EPhysicsInterfaceScopedLockType::Write);
635 Вызывает InCallable()
636 Возвращает true
```

<a id="sym-1344738"></a>

## FPhysInterface_Chaos::ExecuteWrite

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 639 · function

```
bool FPhysInterface_Chaos::ExecuteWrite(FPhysScene * InScene,TFunctionRef<void ()> InCallable)
```

AST · строки 639–649

```
641 Если (InScene)
643   Объявляет — FScopedSceneLock_Chaos SceneLock(InScene, EPhysicsInterfaceScopedLockType::Write);
644   Вызывает InCallable()
645   Возвращает true
648 Возвращает false
```

<a id="sym-1344739"></a>

## FPhysInterface_Chaos::ExecuteWrite

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 651 · function

```
bool FPhysInterface_Chaos::ExecuteWrite(FPhysScene * InScene,TFunctionRef<void (FPhysScene * Scene)> InCallable)
```

AST · строки 651–661

```
653 Если (InScene)
655   Объявляет — FScopedSceneLock_Chaos SceneLock(InScene, EPhysicsInterfaceScopedLockType::Write);
656   Вызывает InCallable(InScene)
657   Возвращает true
660 Возвращает false
```

<a id="sym-1344740"></a>

## FPhysInterface_Chaos::ExecuteWrite

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 663 · function

```
bool FPhysInterface_Chaos::ExecuteWrite(Chaos::FPhysicsObject * InObjectA,Chaos::FPhysicsObject * InObjectB,TFunctionRef<void (Chaos::FPhysicsObject * InObjectA,Chaos::FPhysicsObject * InObjectB)> InCallable)
```

AST · строки 663–668

```
665 Объявляет — FScopedSceneLock_Chaos SceneLock(InObjectA, InObjectB, EPhysicsInterfaceScopedLockType::Write);
666 Вызывает InCallable(InObjectA, InObjectB)
667 Возвращает true
```

<a id="sym-1344741"></a>

## FPhysInterface_Chaos::ExecuteShapeWrite

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 670 · function

```
void FPhysInterface_Chaos::ExecuteShapeWrite(FBodyInstance * InInstance,FPhysicsShapeHandle & InShape,TFunctionRef<void (FPhysicsShapeHandle & InShape)> InCallable)
```

AST · строки 670–677

```
672 Если (InInstance && InShape.IsValid())
674   Объявляет — FScopedSceneLock_Chaos SceneLock(InInstance->GetPhysicsActor(), EPhysicsInterfaceScopedLockType::Write);
675   Вызывает InCallable(InShape)
```

<a id="sym-1344742"></a>

## FPhysInterface_Chaos::ExecuteWrite

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 680 · function

```
bool FPhysInterface_Chaos::ExecuteWrite(FPhysicsActorHandle & InActorReference,TFunctionRef<void (FPhysicsActorHandle & Actor)> InCallable,EPhysicsInterfaceScopedThreadContext ThreadContext,EPhysicsInterfaceScopedTransactionMode TransactionMode)
```

AST · строки 680–690

```
682 Если (InActorReference)
684   Объявляет — FScopedSceneLockWithContext_Chaos SceneLock(InActorReference, EPhysicsInterfaceScopedLockType::Write, ThreadContext, TransactionMode);
685   Вызывает InCallable(InActorReference)
686   Возвращает true
689 Возвращает false
```

<a id="sym-1344743"></a>

## FPhysInterface_Chaos::ExecuteRead

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 693 · function

```
bool FPhysInterface_Chaos::ExecuteRead(FPhysicsActorHandle & InActorReference,TFunctionRef<void (FPhysicsActorHandle & Actor)> InCallable,EPhysicsInterfaceScopedThreadContext ThreadContext)
```

AST · строки 693–703

```
695 Если (InActorReference)
697   Объявляет — FScopedSceneLockWithContext_Chaos SceneLock(InActorReference, EPhysicsInterfaceScopedLockType::Read, ThreadContext, EPhysicsInterfaceScopedTransactionMode::Normal);
698   Вызывает InCallable(InActorReference)
699   Возвращает true
702 Возвращает false
```

<a id="sym-1344744"></a>

## FPhysInterface_Chaos::ExecuteWrite

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 705 · function

```
bool FPhysInterface_Chaos::ExecuteWrite(const FPhysicsConstraintHandle & InConstraintRef,TFunctionRef<void (const FPhysicsConstraintHandle & Constraint)> InCallable,EPhysicsInterfaceScopedThreadContext ThreadContext,EPhysicsInterfaceScopedTransactionMode TransactionMode)
```

AST · строки 705–715

```
707 Если (InConstraintRef.IsValid())
709   Объявляет — FScopedSceneLockWithContext_Chaos SceneLock(&InConstraintRef, EPhysicsInterfaceScopedLockType::Write, ThreadContext, TransactionMode);
710   Вызывает InCallable(InConstraintRef)
711   Возвращает true
714 Возвращает false
```

<a id="sym-1344745"></a>

## FPhysInterface_Chaos::ExecuteRead

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 717 · function

```
bool FPhysInterface_Chaos::ExecuteRead(const FPhysicsConstraintHandle & InConstraintRef,TFunctionRef<void (const FPhysicsConstraintHandle & Constraint)> InCallable,EPhysicsInterfaceScopedThreadContext ThreadContext)
```

AST · строки 717–727

```
719 Если (InConstraintRef.IsValid())
721   Объявляет — FScopedSceneLockWithContext_Chaos SceneLock(&InConstraintRef, EPhysicsInterfaceScopedLockType::Read, ThreadContext, EPhysicsInterfaceScopedTransactionMode::Normal);
722   Вызывает InCallable(InConstraintRef)
723   Возвращает true
726 Возвращает false
```

<a id="sym-1344746"></a>

## FPhysInterface_Chaos::CreateShape

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 729 · function

```
FPhysicsShapeHandle FPhysInterface_Chaos::CreateShape(physx::PxGeometry * InGeom,bool bSimulation,bool bQuery,UPhysicalMaterial * InSimpleMaterial,TArray<UPhysicalMaterial * > * InComplexMaterials)
```

AST · строки 729–735

```
733 Объявляет — FPhysicsActorHandle NewActor = nullptr;
734 Возвращает { nullptr, NewActor }
```

<a id="sym-1344747"></a>

## FPhysInterface_Chaos::ShapeToOriginalBodyInstance

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 737 · function

```
const FBodyInstance * FPhysInterface_Chaos::ShapeToOriginalBodyInstance(const FBodyInstance * InCurrentInstance,const Chaos::FPerShapeData * InShape)
```

AST · строки 737–758

```
740 Вызывает check(InCurrentInstance)
741 Вызывает check(InShape)
743 Объявляет — const FBodyInstance* TargetInstance = InCurrentInstance->WeldParent ? InCurrentInstance->WeldParent : InCurrentInstance;
744 Объявляет — const FBodyInstance* OutInstance = TargetInstance;
746 Если (const TMap<FPhysicsShapeHandle, FBodyInstance::FWeldInfo>* WeldInfo = InCurrentInstance->GetCurrentWeldInfo())
748   Перебор — for (const TPair<FPhysicsShapeHandle, FBodyInstance::FWeldInfo>& Pair : *WeldInfo)
750     Если (Pair.Key.Shape == InShape)
752       Записывает в TargetInstance значение Pair.Value.ChildBI
757 Возвращает TargetInstance
```

<a id="sym-1344748"></a>

## FPhysInterface_Chaos::AddGeometry

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 762 · function

```
void FPhysInterface_Chaos::AddGeometry(const FPhysicsActorHandle & InActor,const FGeometryAddParams & InParams,TArray<FPhysicsShapeHandle> * OutOptShapes)
```

AST · строки 762–814

```
764 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPhysInterface_Chaos::AddGeometry)
765 Вызывает LLM_SCOPE(ELLMTag::ChaosGeometry)
769 Объявляет — TArray<Chaos::FImplicitObjectPtr> Geoms;
770 Объявляет — Chaos::FShapesArray Shapes;
771 Вызывает ChaosInterface::CreateGeometry(InParams, Geoms, Shapes)
773 Если (InActor && Geoms.Num())
775   Перебор — for (TUniquePtr<Chaos::FPerShapeData>& Shape : Shapes)
777     Объявляет — FPhysicsShapeHandle NewHandle(Shape.Get(), InActor);
778     Если (OutOptShapes)
780       Вызывает OutOptShapes->Add(NewHandle)
783     Вызывает FBodyInstance::ApplyMaterialToShape_AssumesLocked(NewHandle, InParams.SimpleMaterial, InParams.ComplexMaterials, &InParams.ComplexMaterialMasks)
793   Если (InActor->GetGameThreadAPI().GetGeometry())
797     Вызывает InActor->GetGameThreadAPI().MergeGeometry(MoveTemp(Geoms))
799   Иначе
805     Объявляет — Chaos::FImplicitObjectPtr Union = MakeImplicitObjectPtr<Chaos::FImplicitObjectUnion>(MoveTemp(Geoms));
806     Вызывает InActor->GetGameThreadAPI().SetGeometry(MoveTemp(Union))
812   Вызывает InActor->GetGameThreadAPI().MergeShapesArray(MoveTemp(Shapes))
```

<a id="sym-1344749"></a>

## FPhysInterface_Chaos::SetMaterials

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 816 · function

```
void FPhysInterface_Chaos::SetMaterials(const FPhysicsShapeHandle & InShape,const TArrayView<UPhysicalMaterial * > InMaterials)
```

AST · строки 816–828

```
819 Объявляет — TArray<Chaos::FMaterialHandle> NewMaterialHandles;
820 Вызывает NewMaterialHandles.Reserve(InMaterials.Num())
822 Перебор — for(UPhysicalMaterial* UnrealMaterial : InMaterials)
824   Вызывает NewMaterialHandles.Add(UnrealMaterial->GetPhysicsMaterial())
827 Вызывает InShape.Shape->SetMaterials(MoveTemp(NewMaterialHandles))
```

<a id="sym-1344750"></a>

## FPhysInterface_Chaos::SetMaterials

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 830 · function

```
void FPhysInterface_Chaos::SetMaterials(const FPhysicsShapeHandle & InShape,const TArrayView<UPhysicalMaterial * > InMaterials,const TArrayView<FPhysicalMaterialMaskParams> & InMaterialMasks)
```

AST · строки 830–899

```
832 Вызывает SetMaterials(InShape, InMaterials)
834 Если (InMaterialMasks.Num() > 0)
837   Объявляет — TArray<Chaos::FMaterialMaskHandle> NewMaterialMaskHandles;
838   Объявляет — TArray<uint32> NewMaterialMaskMaps;
839   Объявляет — TArray<Chaos::FMaterialHandle> NewMaterialMaskMaterialHandles;
841   Вызывает NewMaterialMaskHandles.Reserve(InMaterialMasks.Num())
842   Вызывает NewMaterialMaskMaps.Reserve(InMaterialMasks.Num() * EPhysicalMaterialMaskColor::MAX)
844   Объявляет — int MaskMapMatIdx = 0;
846   Перебор — for(FPhysicalMaterialMaskParams& MaterialMaskData : InMaterialMasks)
848     Если (MaterialMaskData.PhysicalMaterialMask && ensure(MaterialMaskData.PhysicalMaterialMap))
850       Вызывает NewMaterialMaskHandles.Add(MaterialMaskData.PhysicalMaterialMask->GetPhysicsMaterialMask())
851       Цикл — for(int i = 0; i < EPhysicalMaterialMaskColor::MAX; i++)
853         Если (UPhysicalMaterial* MapMat = MaterialMaskData.PhysicalMaterialMap->GetPhysicalMaterialFromMap(i))
855           Вызывает NewMaterialMaskMaps.Emplace(MaskMapMatIdx)
856           Операция — MaskMapMatIdx++
858         Иначе
860           Вызывает NewMaterialMaskMaps.Emplace(INDEX_NONE)
864     Иначе
866       Вызывает NewMaterialMaskHandles.Add(Chaos::FMaterialMaskHandle())
867       Цикл — for(int i = 0; i < EPhysicalMaterialMaskColor::MAX; i++)
869         Вызывает NewMaterialMaskMaps.Emplace(INDEX_NONE)
874   Если (MaskMapMatIdx > 0)
876     Вызывает NewMaterialMaskMaterialHandles.Reserve(MaskMapMatIdx)
878     Объявляет — uint32 Offset = 0;
880     Перебор — for (FPhysicalMaterialMaskParams& MaterialMaskData : InMaterialMasks)
882       Если (MaterialMaskData.PhysicalMaterialMask)
884         Цикл — for (int i = 0; i < EPhysicalMaterialMaskColor::MAX; i++)
886           Если (UPhysicalMaterial* MapMat = MaterialMaskData.PhysicalMaterialMap->GetPhysicalMaterialFromMap(i))
888             Вызывает NewMaterialMaskMaterialHandles.Add(MapMat->GetPhysicsMaterial())
895   Вызывает InShape.Shape->SetMaterialMasks(MoveTemp(NewMaterialMaskHandles))
896   Вызывает InShape.Shape->SetMaterialMaskMaps(MoveTemp(NewMaterialMaskMaps))
897   Вызывает InShape.Shape->SetMaterialMaskMapMaterials(MoveTemp(NewMaterialMaskMaterialHandles))
```

<a id="sym-1344751"></a>

## FinishSceneStat

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 901 · function

```
void FinishSceneStat()
```

AST · строки 901–903

```
902 Пустое тело функции.
```

<a id="sym-1344752"></a>

## FPhysInterface_Chaos::LineTrace_Geom

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 905 · function

```
bool FPhysInterface_Chaos::LineTrace_Geom(FHitResult & OutHit,const FBodyInstance * InInstance,const FVector & WorldStart,const FVector & WorldEnd,bool bTraceComplex,bool bExtractPhysMaterial)
```

AST · строки 905–1001

```
907 Объявляет — using namespace ChaosInterface;
910 Вызывает check(InInstance)
912 Записывает в OutHit.TraceStart значение WorldStart
913 Записывает в OutHit.TraceEnd значение WorldEnd
915 Объявляет — bool bHitSomething = false;
917 Объявляет — const FVector Delta = WorldEnd - WorldStart;
918 Объявляет — const float DeltaMag = Delta.Size();
919 Если (DeltaMag > UE_KINDA_SMALL_NUMBER)
923   Вызывает FPhysicsCommand::ExecuteRead(InInstance->GetPhysicsActor(), [&](const FPhysicsActorHandle& Actor) { // If we're welded then the target instance is actually our parent const FBodyInstance* TargetInstance = InInstance->WeldParent ? InInstance->WeldParent : InInstance; if(FPhysicsActorHandle RigidBody = TargetInstance->GetPhysicsActor()) { FRaycastHit BestHit; BestHit.Distance = FLT_MAX; // Get all the shapes from the actor PhysicsInterfaceTypes::FInlineShapeArray Shapes; const int32 NumShapes = FillInlineShapeArray_AssumesLocked(Shapes, Actor); const FTransform WorldTM(RigidBody->GetGameThreadAPI().R(), RigidBody->GetGameThreadAPI().X()); const FVector LocalStart = WorldTM.InverseTransformPositionNoScale(WorldStart); const FVector LocalDelta = WorldTM.InverseTransformVectorNoScale(Delta); // Iterate over each shape for (int32 ShapeIdx = 0; ShapeIdx < NumShapes; ShapeIdx++) { // #PHYS2 - SHAPES - Resolve this single cast case FPhysicsShapeReference_Chaos& ShapeRef = Shapes[ShapeIdx]; Chaos::FPerShapeData* Shape = ShapeRef.Shape; check(Shape); if (TargetInstance->IsShapeBoundToBody(ShapeRef) == false) { continue; } // Filter so we trace against the right kind of collision const Chaos::Filter::FShapeFilterData& ShapeFilter = Shape->GetShapeFilterData(); const bool bShapeIsComplex = ShapeFilter.HasFlag(Chaos::EFilterFlags::ComplexCollision); const bool bShapeIsSimple = ShapeFilter.HasFlag(Chaos::EFilterFlags::SimpleCollision); if ((bTraceComplex && bShapeIsComplex) || (!bTraceComplex && bShapeIsSimple)) { Chaos::FReal Distance; Chaos::FVec3 LocalPosition; Chaos::FVec3 LocalNormal; int32 FaceIndex; if (Shape->GetGeometry()->Raycast(LocalStart, LocalDelta / DeltaMag, DeltaMag, 0, Distance, LocalPosition, LocalNormal, FaceIndex)) { if (Distance < BestHit.Distance) { BestHit.Distance = Distance; BestHit.WorldNormal = LocalNormal; //will convert to world when best is chosen BestHit.WorldPosition = LocalPosition; BestHit.Shape = Shape; BestHit.Actor = Actor->GetParticle_LowLevel(); BestHit.FaceIndex = FaceIndex; } } } } if (BestHit.Distance < FLT_MAX) { BestHit.WorldNormal = WorldTM.TransformVectorNoScale(BestHit.WorldNormal); BestHit.WorldPosition = WorldTM.TransformPositionNoScale(BestHit.WorldPosition); SetFlags(BestHit, EHitFlags::Distance | EHitFlags::Normal | EHitFlags::Position); // Verify the hit is made by doing an overlap test. const Chaos::Filter::FQueryFilterData QueryFilter = Chaos::Filter::FQueryTraceFilterBuilder::BuildOverlapAll(); FTransform StartTM(WorldStart); const UWorld* World = InInstance->GetWorld(); ConvertQueryImpactHit(World, BestHit, OutHit, DeltaMag, QueryFilter, WorldStart, WorldEnd, nullptr, StartTM, true, bExtractPhysMaterial); bHitSomething = true; } } })
1000 Возвращает bHitSomething
```

<a id="sym-1344753"></a>

## FPhysInterface_Chaos::LineTrace_Geom::__anonb4fd2fbf0102

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 924 · function

```
FPhysInterface_Chaos::LineTrace_Geom::__anonb4fd2fbf0102(const FPhysicsActorHandle& Actor)
```

Лямбда AST · строки 924–996

```
923 Захват лямбды — [&]
926 Объявляет — const FBodyInstance* TargetInstance = InInstance->WeldParent ? InInstance->WeldParent : InInstance;
927 Если (FPhysicsActorHandle RigidBody = TargetInstance->GetPhysicsActor())
929   Объявляет — FRaycastHit BestHit;
930   Записывает в BestHit.Distance значение FLT_MAX
933   Объявляет — PhysicsInterfaceTypes::FInlineShapeArray Shapes;
934   Объявляет — const int32 NumShapes = FillInlineShapeArray_AssumesLocked(Shapes, Actor);
936   Объявляет — const FTransform WorldTM(RigidBody->GetGameThreadAPI().R(), RigidBody->GetGameThreadAPI().X());
937   Объявляет — const FVector LocalStart = WorldTM.InverseTransformPositionNoScale(WorldStart);
938   Объявляет — const FVector LocalDelta = WorldTM.InverseTransformVectorNoScale(Delta);
941   Цикл — for (int32 ShapeIdx = 0; ShapeIdx < NumShapes; ShapeIdx++)
944     Объявляет — FPhysicsShapeReference_Chaos& ShapeRef = Shapes[ShapeIdx];
945     Объявляет — Chaos::FPerShapeData* Shape = ShapeRef.Shape;
946     Вызывает check(Shape)
948     Если (TargetInstance->IsShapeBoundToBody(ShapeRef) == false)
950       Переходит к следующей итерации — continue;
954     Объявляет — const Chaos::Filter::FShapeFilterData& ShapeFilter = Shape->GetShapeFilterData();
955     Объявляет — const bool bShapeIsComplex = ShapeFilter.HasFlag(Chaos::EFilterFlags::ComplexCollision);
956     Объявляет — const bool bShapeIsSimple = ShapeFilter.HasFlag(Chaos::EFilterFlags::SimpleCollision);
957     Если ((bTraceComplex && bShapeIsComplex) || (!bTraceComplex && bShapeIsSimple))
960       Объявляет — Chaos::FReal Distance;
961       Объявляет — Chaos::FVec3 LocalPosition;
962       Объявляет — Chaos::FVec3 LocalNormal;
964       Объявляет — int32 FaceIndex;
965       Если (Shape->GetGeometry()->Raycast(LocalStart, LocalDelta / DeltaMag, DeltaMag, 0, Distance, LocalPosition, LocalNormal, FaceIndex))
967         Если (Distance < BestHit.Distance)
969           Записывает в BestHit.Distance значение Distance
970           Записывает в BestHit.WorldNormal значение LocalNormal
971           Записывает в BestHit.WorldPosition значение LocalPosition
972           Записывает в BestHit.Shape значение Shape
973           Записывает в BestHit.Actor значение Actor->GetParticle_LowLevel()
974           Записывает в BestHit.FaceIndex значение FaceIndex
980   Если (BestHit.Distance < FLT_MAX)
982     Записывает в BestHit.WorldNormal значение WorldTM.TransformVectorNoScale(BestHit.WorldNormal)
983     Записывает в BestHit.WorldPosition значение WorldTM.TransformPositionNoScale(BestHit.WorldPosition)
984     Вызывает SetFlags(BestHit, EHitFlags::Distance | EHitFlags::Normal | EHitFlags::Position)
987     Объявляет — const Chaos::Filter::FQueryFilterData QueryFilter = Chaos::Filter::FQueryTraceFilterBuilder::BuildOverlapAll();
989     Объявляет — FTransform StartTM(WorldStart);
990     Объявляет — const UWorld* World = InInstance->GetWorld();
992     Вызывает ConvertQueryImpactHit(World, BestHit, OutHit, DeltaMag, QueryFilter, WorldStart, WorldEnd, nullptr, StartTM, true, bExtractPhysMaterial)
993     Записывает в bHitSomething значение true
```

<a id="sym-1344754"></a>

## FPhysInterface_Chaos::Sweep_Geom

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 1003 · function

```
bool FPhysInterface_Chaos::Sweep_Geom(FHitResult & OutHit,const FBodyInstance * InInstance,const FVector & InStart,const FVector & InEnd,const FQuat & InShapeRotation,const FCollisionShape & InShape,bool bSweepComplex)
```

AST · строки 1003–1112

```
1005 Объявляет — using namespace ChaosInterface;
1007 Объявляет — bool bSweepHit = false;
1009 Если (InShape.IsNearlyZero())
1011   Записывает в bSweepHit значение LineTrace_Geom(OutHit, InInstance, InStart, InEnd, bSweepComplex)
1013 Иначе
1015   Записывает в OutHit.TraceStart значение InStart
1016   Записывает в OutHit.TraceEnd значение InEnd
1018   Объявляет — const FBodyInstance* TargetInstance = InInstance->WeldParent ? InInstance->WeldParent : InInstance;
1020   Вызывает FPhysicsCommand::ExecuteRead(TargetInstance->GetPhysicsActor(), [&](const FPhysicsActorHandle& Actor) { if (Actor) { FPhysicsShapeAdapter ShapeAdapter(InShapeRotation, InShape); const FVector Delta = InEnd - InStart; const float DeltaMag = Delta.Size(); const FTransform ActorTM(Actor->GetGameThreadAPI().R(), Actor->GetGameThreadAPI().X()); FTransform StartTM(ShapeAdapter.GetGeomOrientation(), InStart); const Chaos::FVec3 Dir = DeltaMag > 0 ? (Delta / DeltaMag) : Chaos::FVec3(1, 0, 0); FSweepHit Hit; Hit.Distance = TNumericLimits<float>::Max(); // Get all the shapes from the actor PhysicsInterfaceTypes::FInlineShapeArray Shapes; // #PHYS2 - SHAPES - Resolve this function to not use px stuff const int32 NumShapes = FillInlineShapeArray_AssumesLocked(Shapes, Actor); // #PHYS2 - Need a lock/execute here? // Iterate over each shape for (int32 ShapeIdx = 0; ShapeIdx < NumShapes; ShapeIdx++) { FPhysicsShapeReference_Chaos& ShapeRef = Shapes[ShapeIdx]; Chaos::FPerShapeData* Shape = ShapeRef.Shape; check(Shape); // Skip shapes not bound to this instance if (!TargetInstance->IsShapeBoundToBody(ShapeRef)) { continue; } // Filter so we trace against the right kind of collision const Chaos::Filter::FShapeFilterData& ShapeFilter = Shape->GetShapeFilterData(); const bool bShapeIsComplex = ShapeFilter.HasFlag(Chaos::EFilterFlags::ComplexCollision); const bool bShapeIsSimple = ShapeFilter.HasFlag(Chaos::EFilterFlags::SimpleCollision); if ((bSweepComplex && bShapeIsComplex) || (!bSweepComplex && bShapeIsSimple)) { //question: this is returning first result, is that valid? Keeping it the same as physx for now Chaos::FVec3 WorldPosition; Chaos::FVec3 WorldNormal; Chaos::FReal Distance; int32 FaceIdx; Chaos::FVec3 FaceNormal; // This is what it needs to be, update later... const FPhysicsGeometry& QueryGeometry = ShapeAdapter.GetGeometry(); const bool bShapeHit = Chaos::Utilities::CastHelper(QueryGeometry, ActorTM, [&](const auto& Downcast, const auto& FullActorTM) { return Chaos::SweepQuery(*Shape->GetGeometry(), FullActorTM, Downcast, StartTM, Dir, DeltaMag, Distance, WorldPosition, WorldNormal, FaceIdx, FaceNormal, 0.f, true); } ); // we should eventually have the Hit structure to use a Chaos::FReal equivalent instead; const float FloatDistance = static_cast<float>(Distance); if (bShapeHit && FloatDistance < Hit.Distance) { // we just like to make sure if the hit is made const Chaos::Filter::FQueryFilterData QueryFilter = Chaos::Filter::FQueryTraceFilterBuilder::BuildOverlapAll(); // we don't get Shape information when we access via PShape, so I filled it up
							Hit.Shape = Shape;
							Hit.Actor = ShapeRef.ActorRef ? ShapeRef.ActorRef->GetParticle_LowLevel() : nullptr;
							Hit.WorldPosition = WorldPosition;
							Hit.WorldNormal = WorldNormal;
							Hit.Distance = FloatDistance;
							Hit.FaceIndex = FaceIdx;
							Hit.FaceNormal = FaceNormal;

							// Always compute the best face index. This used to check for non-initial overlap hits, however there's no reason to do that as we should always have valid data. Hit.FaceIndex = FindFaceIndex(Hit, Dir); SetFlags(Hit, EHitFlags::Distance | EHitFlags::Normal | EHitFlags::Position | EHitFlags::FaceIndex); FTransform StartTransform(InStart); const UWorld* World = InInstance->GetWorld(); ConvertQueryImpactHit(World, Hit, OutHit, DeltaMag, QueryFilter, InStart, InEnd, &QueryGeometry, StartTransform, true, false); bSweepHit = true; } } } } })
1111 Возвращает bSweepHit
```

<a id="sym-1344755"></a>

## FPhysInterface_Chaos::Sweep_Geom::__anonb4fd2fbf0202

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 1021 · function

```
FPhysInterface_Chaos::Sweep_Geom::__anonb4fd2fbf0202(const FPhysicsActorHandle& Actor)
```

Лямбда AST · строки 1021–1108

```
1020 Захват лямбды — [&]
1022 Если (Actor)
1024   Объявляет — FPhysicsShapeAdapter ShapeAdapter(InShapeRotation, InShape);
1026   Объявляет — const FVector Delta = InEnd - InStart;
1027   Объявляет — const float DeltaMag = Delta.Size();
1029   Объявляет — const FTransform ActorTM(Actor->GetGameThreadAPI().R(), Actor->GetGameThreadAPI().X());
1031   Объявляет — FTransform StartTM(ShapeAdapter.GetGeomOrientation(), InStart);
1033   Объявляет — const Chaos::FVec3 Dir = DeltaMag > 0 ? (Delta / DeltaMag) : Chaos::FVec3(1, 0, 0);
1035   Объявляет — FSweepHit Hit;
1036   Записывает в Hit.Distance значение TNumericLimits<float>::Max()
1039   Объявляет — PhysicsInterfaceTypes::FInlineShapeArray Shapes;
1041   Объявляет — const int32 NumShapes = FillInlineShapeArray_AssumesLocked(Shapes, Actor);
1044   Цикл — for (int32 ShapeIdx = 0; ShapeIdx < NumShapes; ShapeIdx++)
1046     Объявляет — FPhysicsShapeReference_Chaos& ShapeRef = Shapes[ShapeIdx];
1047     Объявляет — Chaos::FPerShapeData* Shape = ShapeRef.Shape;
1048     Вызывает check(Shape)
1051     Если (!TargetInstance->IsShapeBoundToBody(ShapeRef))
1053       Переходит к следующей итерации — continue;
1057     Объявляет — const Chaos::Filter::FShapeFilterData& ShapeFilter = Shape->GetShapeFilterData();
1058     Объявляет — const bool bShapeIsComplex = ShapeFilter.HasFlag(Chaos::EFilterFlags::ComplexCollision);
1059     Объявляет — const bool bShapeIsSimple = ShapeFilter.HasFlag(Chaos::EFilterFlags::SimpleCollision);
1060     Если ((bSweepComplex && bShapeIsComplex) || (!bSweepComplex && bShapeIsSimple))
1063       Объявляет — Chaos::FVec3 WorldPosition;
1064       Объявляет — Chaos::FVec3 WorldNormal;
1065       Объявляет — Chaos::FReal Distance;
1066       Объявляет — int32 FaceIdx;
1067       Объявляет — Chaos::FVec3 FaceNormal;
1070       Объявляет — const FPhysicsGeometry& QueryGeometry = ShapeAdapter.GetGeometry();
1071       Объявляет — const bool bShapeHit = Chaos::Utilities::CastHelper(QueryGeometry, ActorTM, [&](const auto& Downcast, const auto& FullActorTM) { return Chaos::SweepQuery(*Shape->GetGeometry(), FullActorTM, Downcast, StartTM, Dir, DeltaMag, Distance, WorldPosition, WorldNormal, FaceIdx, FaceNormal, 0.f, true); } );
1079       Объявляет — const float FloatDistance = static_cast<float>(Distance);
1080       Если (bShapeHit && FloatDistance < Hit.Distance)
1083         Объявляет — const Chaos::Filter::FQueryFilterData QueryFilter = Chaos::Filter::FQueryTraceFilterBuilder::BuildOverlapAll();
1086         Записывает в Hit.Shape значение Shape
1087         Записывает в Hit.Actor значение ShapeRef.ActorRef ? ShapeRef.ActorRef->GetParticle_LowLevel() : nullptr
1088         Записывает в Hit.WorldPosition значение WorldPosition
1089         Записывает в Hit.WorldNormal значение WorldNormal
1090         Записывает в Hit.Distance значение FloatDistance
1091         Записывает в Hit.FaceIndex значение FaceIdx
1092         Записывает в Hit.FaceNormal значение FaceNormal
1095         Записывает в Hit.FaceIndex значение FindFaceIndex(Hit, Dir)
1097         Вызывает SetFlags(Hit, EHitFlags::Distance | EHitFlags::Normal | EHitFlags::Position | EHitFlags::FaceIndex)
1099         Объявляет — FTransform StartTransform(InStart);
1100         Объявляет — const UWorld* World = InInstance->GetWorld();
1102         Вызывает ConvertQueryImpactHit(World, Hit, OutHit, DeltaMag, QueryFilter, InStart, InEnd, &QueryGeometry, StartTransform, true, false)
1103         Записывает в bSweepHit значение true
```

<a id="sym-1344756"></a>

## FPhysInterface_Chaos::Sweep_Geom::__anonb4fd2fbf0202::__anonb4fd2fbf0302

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 1073 · function

```
FPhysInterface_Chaos::Sweep_Geom::__anonb4fd2fbf0202::__anonb4fd2fbf0302(const auto& Downcast, const auto& FullActorTM)
```

Лямбда AST · строки 1073–1075

```
1072 Захват лямбды — [&]
1074 Возвращает Chaos::SweepQuery(*Shape->GetGeometry(), FullActorTM, Downcast, StartTM, Dir, DeltaMag, Distance, WorldPosition, WorldNormal, FaceIdx, FaceNormal, 0.f, true)
```

<a id="sym-1344757"></a>

## Overlap_GeomInternal

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 1114 · function

```
bool Overlap_GeomInternal(const FBodyInstance * InInstance,const Chaos::FImplicitObject & InGeom,const FTransform & GeomTransform,FMTDResult * OutOptResult,bool bTraceComplex)
```

AST · строки 1114–1176

```
1116 Объявляет — const FBodyInstance* TargetInstance = InInstance->WeldParent ? InInstance->WeldParent : InInstance;
1117 Объявляет — FPhysicsActorHandle RigidBody = TargetInstance->GetPhysicsActor();
1119 Если (!RigidBody)
1121   Возвращает false
1125 Объявляет — PhysicsInterfaceTypes::FInlineShapeArray Shapes;
1126 Объявляет — const int32 NumShapes = FillInlineShapeArray_AssumesLocked(Shapes, RigidBody);
1128 Объявляет — const FTransform ActorTM(RigidBody->GetGameThreadAPI().R(), RigidBody->GetGameThreadAPI().X());
1130 Если (OutOptResult)
1132   Записывает в OutOptResult->Distance значение 0.0
1135 Объявляет — bool bHasOverlap = false;
1137 Цикл — for (int32 ShapeIdx = 0; ShapeIdx < NumShapes; ++ShapeIdx)
1139   Объявляет — FPhysicsShapeReference_Chaos& ShapeRef = Shapes[ShapeIdx];
1140   Объявляет — const Chaos::FPerShapeData* Shape = ShapeRef.Shape;
1141   Вызывает check(Shape)
1143   Объявляет — const Chaos::Filter::FShapeFilterData& ShapeFilter = Shape->GetShapeFilterData();
1144   Объявляет — const bool bShapeIsComplex = ShapeFilter.HasFlag(Chaos::EFilterFlags::ComplexCollision);
1145   Объявляет — const bool bShapeIsSimple = ShapeFilter.HasFlag(Chaos::EFilterFlags::SimpleCollision);
1146   Если ((bTraceComplex && bShapeIsComplex) || (!bTraceComplex && bShapeIsSimple))
1148     Если (TargetInstance->IsShapeBoundToBody(ShapeRef))
1150       Если (OutOptResult)
1152         Объявляет — Chaos::FMTDInfo MTDInfo;
1153         Если (Chaos::Utilities::CastHelper(InGeom, GeomTransform, [&](const auto& Downcast, const auto& FullGeomTransform) { return Chaos::OverlapQuery(*Shape->GetGeometry(), ActorTM, Downcast, FullGeomTransform, /*Thickness=*/0, &MTDInfo); }))
1155           Записывает в bHasOverlap значение true
1156           Если (MTDInfo.Penetration > OutOptResult->Distance)
1158             Записывает в OutOptResult->Distance значение MTDInfo.Penetration
1159             Записывает в OutOptResult->Direction значение MTDInfo.Normal
1163       Иначе
1165         Если (Chaos::Utilities::CastHelper(InGeom, GeomTransform, [&](const auto& Downcast, const auto& FullGeomTransform) { return Chaos::OverlapQuery(*Shape->GetGeometry(), ActorTM, Downcast, FullGeomTransform); }))
1167           Возвращает true
1175 Возвращает bHasOverlap
```

<a id="sym-1344758"></a>

## Overlap_GeomInternal::__anonb4fd2fbf0402

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 1153 · function

```
Overlap_GeomInternal::__anonb4fd2fbf0402(const auto& Downcast, const auto& FullGeomTransform)
```

Лямбда AST · строки 1153–1153

```
1153 Захват лямбды — [&]
1153 Возвращает Chaos::OverlapQuery(*Shape->GetGeometry(), ActorTM, Downcast, FullGeomTransform, /*Thickness=*/0, &MTDInfo)
```

<a id="sym-1344759"></a>

## Overlap_GeomInternal::__anonb4fd2fbf0502

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 1165 · function

```
Overlap_GeomInternal::__anonb4fd2fbf0502(const auto& Downcast, const auto& FullGeomTransform)
```

Лямбда AST · строки 1165–1165

```
1165 Захват лямбды — [&]
1165 Возвращает Chaos::OverlapQuery(*Shape->GetGeometry(), ActorTM, Downcast, FullGeomTransform)
```

<a id="sym-1344760"></a>

## FPhysInterface_Chaos::Overlap_Geom

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 1178 · function

```
bool FPhysInterface_Chaos::Overlap_Geom(const FBodyInstance * InBodyInstance,const FPhysicsGeometryCollection & InGeometry,const FTransform & InShapeTransform,FMTDResult * OutOptResult,bool bTraceComplex)
```

AST · строки 1178–1181

```
1180 Возвращает Overlap_GeomInternal(InBodyInstance, InGeometry.GetGeometry(), InShapeTransform, OutOptResult, bTraceComplex)
```

<a id="sym-1344761"></a>

## FPhysInterface_Chaos::Overlap_Geom

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 1183 · function

```
bool FPhysInterface_Chaos::Overlap_Geom(const FBodyInstance * InBodyInstance,const FCollisionShape & InCollisionShape,const FQuat & InShapeRotation,const FTransform & InShapeTransform,FMTDResult * OutOptResult,bool bTraceComplex)
```

AST · строки 1183–1187

```
1185 Объявляет — FPhysicsShapeAdapter Adaptor(InShapeRotation, InCollisionShape);
1186 Возвращает Overlap_GeomInternal(InBodyInstance, Adaptor.GetGeometry(), Adaptor.GetGeomPose(InShapeTransform.GetTranslation()), OutOptResult, bTraceComplex)
```

<a id="sym-1344762"></a>

## FPhysInterface_Chaos::GetSquaredDistanceToBody

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 1189 · function

```
bool FPhysInterface_Chaos::GetSquaredDistanceToBody(const FBodyInstance * InInstance,const FVector & InPoint,float & OutDistanceSquared,FVector * OutOptPointOnBody)
```

AST · строки 1189–1264

```
1191 Если (OutOptPointOnBody)
1193   Записывает в *OutOptPointOnBody значение InPoint
1194   Записывает в OutDistanceSquared значение 0.f
1197 Объявляет — float ReturnDistance = -1.f;
1198 Объявляет — float MinPhi = UE_BIG_NUMBER;
1199 Объявляет — bool bFoundValidBody = false;
1200 Объявляет — bool bEarlyOut = true;
1202 Объявляет — const FBodyInstance* UseBI = InInstance->WeldParent ? InInstance->WeldParent : InInstance;
1203 Объявляет — const FTransform BodyTM = UseBI->GetUnrealWorldTransform();
1204 Объявляет — const FVector LocalPoint = BodyTM.InverseTransformPositionNoScale(InPoint);
1206 Вызывает FPhysicsCommand::ExecuteRead(UseBI->GetPhysicsActor(), [&](const FPhysicsActorHandle& Actor) { bEarlyOut = false; TArray<FPhysicsShapeReference_Chaos> Shapes; UseBI->GetAllShapes_AssumesLocked(Shapes); for (const FPhysicsShapeReference_Chaos& Shape : Shapes) { if (!Shape.IsValid()) { continue; } if (InInstance->IsShapeBoundToBody(Shape) == false) //skip welded shapes that do not belong to us { continue; } ECollisionShapeType GeomType = FPhysicsInterface::GetShapeType(Shape); if (!Shape.GetGeometry().IsConvex()) { // Type unsupported for this function, but some other shapes will probably work. continue; } bFoundValidBody = true; Chaos::FVec3 Normal; const float Phi = Shape.Shape->GetGeometry()->PhiWithNormal(LocalPoint, Normal); if (Phi <= 0) { OutDistanceSquared = 0; if (OutOptPointOnBody) { *OutOptPointOnBody = InPoint; } break; } else if (Phi < MinPhi) { MinPhi = Phi; OutDistanceSquared = Phi * Phi; if (OutOptPointOnBody) { const Chaos::FVec3 LocalClosestPoint = LocalPoint - Phi * Normal; *OutOptPointOnBody = BodyTM.TransformPositionNoScale(LocalClosestPoint); } } } })
1258 Если (!bFoundValidBody && !bEarlyOut)
1260   Вызывает UE_LOGF(LogPhysics, Verbose, "GetDistanceToBody: Component (%ls) has no simple collision and cannot be queried for closest point.", InInstance->OwnerComponent.Get() ? *(InInstance->OwnerComponent->GetPathName()) : TEXT("NONE"))
1263 Возвращает bFoundValidBody
```

<a id="sym-1344763"></a>

## FPhysInterface_Chaos::GetSquaredDistanceToBody::__anonb4fd2fbf0602

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 1207 · function

```
FPhysInterface_Chaos::GetSquaredDistanceToBody::__anonb4fd2fbf0602(const FPhysicsActorHandle& Actor)
```

Лямбда AST · строки 1207–1256

```
1206 Захват лямбды — [&]
1208 Записывает в bEarlyOut значение false
1210 Объявляет — TArray<FPhysicsShapeReference_Chaos> Shapes;
1211 Вызывает UseBI->GetAllShapes_AssumesLocked(Shapes)
1212 Перебор — for (const FPhysicsShapeReference_Chaos& Shape : Shapes)
1214   Если (!Shape.IsValid())
1216     Переходит к следующей итерации — continue;
1219   Если (InInstance->IsShapeBoundToBody(Shape) == false)
1221     Переходит к следующей итерации — continue;
1224   Объявляет — ECollisionShapeType GeomType = FPhysicsInterface::GetShapeType(Shape);
1226   Если (!Shape.GetGeometry().IsConvex())
1229     Переходит к следующей итерации — continue;
1232   Записывает в bFoundValidBody значение true
1234   Объявляет — Chaos::FVec3 Normal;
1235   Объявляет — const float Phi = Shape.Shape->GetGeometry()->PhiWithNormal(LocalPoint, Normal);
1236   Если (Phi <= 0)
1238     Записывает в OutDistanceSquared значение 0
1239     Если (OutOptPointOnBody)
1241       Записывает в *OutOptPointOnBody значение InPoint
1243     Выходит из ближайшего цикла или switch — break;
1245   Иначе
1245     Если (Phi < MinPhi)
1247       Записывает в MinPhi значение Phi
1248       Записывает в OutDistanceSquared значение Phi * Phi
1249       Если (OutOptPointOnBody)
1251         Объявляет — const Chaos::FVec3 LocalClosestPoint = LocalPoint - Phi * Normal;
1252         Записывает в *OutOptPointOnBody значение BodyTM.TransformPositionNoScale(LocalClosestPoint)
```

<a id="sym-1344764"></a>

## GetTriangleMeshExternalFaceIndex

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 1266 · function

```
uint32 GetTriangleMeshExternalFaceIndex(const Chaos::FImplicitObject * Geom,uint32 InternalFaceIndex)
```

AST · строки 1266–1293

```
1268 Объявляет — using namespace Chaos;
1269 Объявляет — uint8 OuterType = Geom->GetType();
1270 Объявляет — uint8 InnerType = GetInnerType(OuterType);
1271 Если (ensure(InnerType == ImplicitObjectType::TriangleMesh))
1273   Объявляет — const FTriangleMeshImplicitObject* TriangleMesh = nullptr;
1275   Если (IsScaled(OuterType))
1277     Объявляет — const TImplicitObjectScaled<FTriangleMeshImplicitObject>& ScaledTriangleMesh = Geom->GetObjectChecked<TImplicitObjectScaled<FTriangleMeshImplicitObject>>();
1278     Записывает в TriangleMesh значение ScaledTriangleMesh.GetUnscaledObject()
1280   Иначе
1280     Если (IsInstanced(OuterType))
1282       Записывает в TriangleMesh значение Geom->GetObjectChecked<TImplicitObjectInstanced<FTriangleMeshImplicitObject>>().GetInstancedObject()
1284     Иначе
1286       Записывает в TriangleMesh значение &Geom->GetObjectChecked<FTriangleMeshImplicitObject>()
1289   Возвращает TriangleMesh->GetExternalFaceIndexFromInternal(InternalFaceIndex)
1292 Возвращает -1
```

<a id="sym-1344765"></a>

## GetTriangleMeshExternalFaceIndex

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 1295 · function

```
uint32 GetTriangleMeshExternalFaceIndex(const FPhysicsShape & Shape,uint32 InternalFaceIndex)
```

AST · строки 1295–1299

```
1298 Возвращает GetTriangleMeshExternalFaceIndex(Shape.GetLeafGeometry(), InternalFaceIndex)
```

<a id="sym-1344766"></a>

## FPhysInterface_Chaos::CalculateMassPropertiesFromShapeCollection

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysInterface_Chaos.cpp, строка 1301 · function

```
void FPhysInterface_Chaos::CalculateMassPropertiesFromShapeCollection(Chaos::FMassProperties & OutProperties,const TArray<FPhysicsShapeHandle> & InShapes,float InDensityKGPerCM)
```

Передаёт управление ChaosInterface::CalculateMassPropertiesFromShapeCollection с аргументами OutProperties,InShapes,InDensityKGPerCM. Сам вызов записан как отдельная инструкция.

AST · строки 1301–1304

```
1303 Вызывает ChaosInterface::CalculateMassPropertiesFromShapeCollection(OutProperties,InShapes,InDensityKGPerCM)
```

<a id="sym-1344767"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::FScopedDeferAsyncPhysicsStateJobs::FScopedDeferAsyncPhysicsStateJobs

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_AsyncPhysicsStateJobQueue.cpp, строка 28 · function

```
FPhysScene_AsyncPhysicsStateJobQueue::FScopedDeferAsyncPhysicsStateJobs::FScopedDeferAsyncPhysicsStateJobs(FPhysScene * InPhysScene)
```

Границы Ctags · строки 28–36

```
31 Если (PhysScene)
33   Вызывает check(IsInGameThread())
34   Вызывает PhysScene->GetOrCreateAsyncPhysicsStateJobQueue().BeginDeferringNewJobs()
```

<a id="sym-1344768"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::FScopedDeferAsyncPhysicsStateJobs::~FScopedDeferAsyncPhysicsStateJobs

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_AsyncPhysicsStateJobQueue.cpp, строка 38 · function

```
FPhysScene_AsyncPhysicsStateJobQueue::FScopedDeferAsyncPhysicsStateJobs::~FScopedDeferAsyncPhysicsStateJobs()
```

Границы Ctags · строки 38–45

```
40 Если (PhysScene)
42   Вызывает check(IsInGameThread())
43   Вызывает PhysScene->GetOrCreateAsyncPhysicsStateJobQueue().EndDeferringNewJobs()
```

<a id="sym-1344769"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::FPhysScene_AsyncPhysicsStateJobQueue

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_AsyncPhysicsStateJobQueue.cpp, строка 47 · function

```
FPhysScene_AsyncPhysicsStateJobQueue::FPhysScene_AsyncPhysicsStateJobQueue(FPhysScene * InPhysScene)
```

AST · строки 47–51

```
48 Инициализирует — : PhysScene(InPhysScene)
50 Вызывает PhysScene->GetOwningWorld()->OnAllLevelsChanged().AddRaw(this, &FPhysScene_AsyncPhysicsStateJobQueue::OnUpdateLevelStreamingDone)
```

<a id="sym-1344770"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::~FPhysScene_AsyncPhysicsStateJobQueue

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_AsyncPhysicsStateJobQueue.cpp, строка 53 · function

```
FPhysScene_AsyncPhysicsStateJobQueue::~FPhysScene_AsyncPhysicsStateJobQueue()
```

AST · строки 53–66

```
55 Вызывает PhysScene->GetOwningWorld()->OnAllLevelsChanged().RemoveAll(this)
57 Вызывает check(DeferNewJobsScopeCount == 0)
58 Если (!IsCompleted())
60   Вызывает Tick(true)
62 Вызывает check(IsCompleted())
64 Вызывает ensure(RootCounts.IsEmpty())
65 Вызывает RootCounts.Empty()
```

<a id="sym-1344771"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::AddJob

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_AsyncPhysicsStateJobQueue.cpp, строка 68 · function

```
void FPhysScene_AsyncPhysicsStateJobQueue::AddJob(const FJob & Job)
```

AST · строки 68–91

```
70 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPhysScene_AsyncPhysicsStateJobQueue::AddJob)
71 Вызывает check(IsInGameThread())
73 Записывает в Job.Owner значение this
74 Вызывает Job.OnPreExecute_GameThread()
76 Если (DeferNewJobsScopeCount > 0)
79   Вызывает checkSlow(!DeferredJobs.Contains(Job))
80   Вызывает DeferredJobs.Add(Job)
82 Иначе
84   Объявляет — FWriteScopeLock Lock(JobsLock);
88   Вызывает checkSlow(!JobsToExecute.Contains(Job) && !CompletedJobs.Contains(Job) && !(ExecutingJob == Job))
89   Вызывает JobsToExecute.Add(Job)
```

<a id="sym-1344772"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::RemoveJob

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_AsyncPhysicsStateJobQueue.cpp, строка 93 · function

```
void FPhysScene_AsyncPhysicsStateJobQueue::RemoveJob(const FJob & Job)
```

AST · строки 93–172

```
95 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPhysScene_AsyncPhysicsStateJobQueue::RemoveJob)
96 Вызывает check(IsInGameThread())
97 Вызывает check(Job.IsValid())
104 Объявляет — TOptional<FJob> FoundJob;
111 Объявляет — auto ExtractJob = [&Job, &FoundJob](TArray<FJob>& Jobs, bool bCapture = true) -> bool { int32 Index = INDEX_NONE; if (Jobs.Find(Job, Index)) { if (bCapture) { FoundJob = Jobs[Index]; } Jobs.RemoveAt(Index); return true; } return false; };
126 Объявляет — bool bWaitForJobToComplete = false;
128 Объявляет — FWriteScopeLock Lock(JobsLock);
131 Если (!ExtractJob(CompletedJobs))
134   Если (ExecutingJob == Job)
136     Записывает в FoundJob значение ExecutingJob
137     Записывает в bWaitForJobToComplete значение true
140   Иначе
140     Если (!ExtractJob(JobsToExecute))
142       Вызывает ExtractJob(DeferredJobs)
147 Если (FoundJob.IsSet())
149   Если (bWaitForJobToComplete)
152     Вызывает AsyncJobTask.Wait()
153     Объявляет — FWriteScopeLock Lock(JobsLock);
155     Если (!ExtractJob(CompletedJobs, /*bCapture*/ false))
158       Если (ExecutingJob == Job)
160         Объявляет — UE::FTimeout NeverTimeout(UE::FTimeout::Never());
161         Вызывает ExecutingJob->Execute(NeverTimeout)
162         Вызывает ExecutingJob.Reset()
163         Вызывает ExtractJob(JobsToExecute, /*bCapture*/ false)
168     Вызывает check(!(ExecutingJob == Job))
170   Вызывает FoundJob->OnPostExecute_GameThread()
```

<a id="sym-1344773"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::RemoveJob::__anonef75edb00102

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_AsyncPhysicsStateJobQueue.cpp, строка 112 · function

```
bool FPhysScene_AsyncPhysicsStateJobQueue::RemoveJob::__anonef75edb00102(TArray<FJob>& Jobs, bool bCapture = true)
```

Лямбда AST · строки 112–124

```
111 Захват лямбды — [&Job, &FoundJob]
113 Объявляет — int32 Index = INDEX_NONE;
114 Если (Jobs.Find(Job, Index))
116   Если (bCapture)
118     Записывает в FoundJob значение Jobs[Index]
120   Вызывает Jobs.RemoveAt(Index)
121   Возвращает true
123 Возвращает false
```

<a id="sym-1344774"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::AddReferencedObjects

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_AsyncPhysicsStateJobQueue.cpp, строка 174 · function

```
void FPhysScene_AsyncPhysicsStateJobQueue::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 174–183

```
176 Перебор — for (auto& Pair : RootCounts)
178   Если (TObjectPtr<UObject>& Object = Pair.Key)
180     Вызывает Collector.AddReferencedObject(Object)
```

<a id="sym-1344775"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::BeginDeferringNewJobs

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_AsyncPhysicsStateJobQueue.cpp, строка 185 · function

```
void FPhysScene_AsyncPhysicsStateJobQueue::BeginDeferringNewJobs()
```

AST · строки 185–189

```
187 Вызывает check(IsInGameThread())
188 Операция — ++DeferNewJobsScopeCount
```

<a id="sym-1344776"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::EndDeferringNewJobs

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_AsyncPhysicsStateJobQueue.cpp, строка 191 · function

```
void FPhysScene_AsyncPhysicsStateJobQueue::EndDeferringNewJobs()
```

AST · строки 191–202

```
193 Вызывает check(IsInGameThread())
194 Вызывает check(DeferNewJobsScopeCount > 0)
195 Операция — --DeferNewJobsScopeCount
197 Если (DeferNewJobsScopeCount == 0 && DeferredJobs.Num() > 0)
199   Объявляет — FWriteScopeLock Lock(JobsLock);
200   Вызывает JobsToExecute.Append(MoveTemp(DeferredJobs))
```

<a id="sym-1344777"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::IsCompleted

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_AsyncPhysicsStateJobQueue.cpp, строка 204 · function

```
bool FPhysScene_AsyncPhysicsStateJobQueue::IsCompleted() const
```

AST · строки 204–211

```
206 Объявляет — FReadScopeLock Lock(JobsLock);
207 Объявляет — const bool bNoAsyncJob = AsyncJobTask.IsCompleted() && JobsToExecute.IsEmpty() && !ExecutingJob.IsSet() && CompletedJobs.IsEmpty();
208 Объявляет — const bool bNoDeferredJob = (DeferNewJobsScopeCount == 0) && DeferredJobs.IsEmpty();
210 Возвращает bNoAsyncJob && bNoDeferredJob
```

<a id="sym-1344778"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::OnUpdateLevelStreamingDone

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_AsyncPhysicsStateJobQueue.cpp, строка 213 · function

```
void FPhysScene_AsyncPhysicsStateJobQueue::OnUpdateLevelStreamingDone()
```

AST · строки 213–218

```
215 Операция — ++GameThreadEpoch
217 Вызывает LaunchAsyncJobTask()
```

<a id="sym-1344779"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::LaunchAsyncJobTask

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_AsyncPhysicsStateJobQueue.cpp, строка 220 · function

```
void FPhysScene_AsyncPhysicsStateJobQueue::LaunchAsyncJobTask()
```

AST · строки 220–251

```
222 Если (!AsyncJobTask.IsCompleted())
224   Завершает вызов без значения
228 Объявляет — FReadScopeLock Lock(JobsLock);
229 Если (JobsToExecute.IsEmpty())
231   Завершает вызов без значения
236 Объявляет — float ExtraTimeMS = 0.f;
237 Если (Chaos::GAsyncPhysicsStateTaskTimeBudgetMS > 0.f && Chaos::GPriorityAsyncPhysicsStateTaskExtraTimeBudgetMS > 0.f)
239   Объявляет — const UWorld* World = PhysScene->GetOwningWorld();
240   Если (AWorldSettings* WorldSettings = World ? World->GetWorldSettings(false, false) : nullptr)
242     Если (WorldSettings->bHighPriorityLoading || WorldSettings->bHighPriorityLoadingLocal || (World && World->IsInSeamlessTravel()))
244       Записывает в ExtraTimeMS значение Chaos::GPriorityAsyncPhysicsStateTaskExtraTimeBudgetMS
249 Объявляет — double TimeBudgetSeconds = Chaos::GAsyncPhysicsStateTaskTimeBudgetMS > 0 ? (Chaos::GAsyncPhysicsStateTaskTimeBudgetMS + ExtraTimeMS)/1000 : MAX_dbl;
250 Записывает в AsyncJobTask значение UE::Tasks::Launch(UE_SOURCE_LOCATION, [this, TimeBudgetSeconds]() { ExecuteJobsAsync(TimeBudgetSeconds); }, UE::Tasks::ETaskPriority::BackgroundHigh)
```

<a id="sym-1344780"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::LaunchAsyncJobTask::__anonef75edb00202

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_AsyncPhysicsStateJobQueue.cpp, строка 250 · function

```
FPhysScene_AsyncPhysicsStateJobQueue::LaunchAsyncJobTask::__anonef75edb00202()
```

Лямбда AST · строки 250–250

```
250 Захват лямбды — [this, TimeBudgetSeconds]
250 Вызывает ExecuteJobsAsync(TimeBudgetSeconds)
```

<a id="sym-1344781"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::ExecuteJobsAsync

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_AsyncPhysicsStateJobQueue.cpp, строка 253 · function

```
void FPhysScene_AsyncPhysicsStateJobQueue::ExecuteJobsAsync(double TimeBudgetSeconds)
```

AST · строки 253–310

```
255 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPhysScene_AsyncPhysicsStateJobQueue::ExecuteJobsAsync)
256 Объявляет — UE::FTimeout Timeout(TimeBudgetSeconds - UsedAsyncTaskTimeBudgetSec);
257 Объявляет — bool bWorkRemaining = false;
259 Объявляет — int32 CompletedJobsCount = 0;
260 Объявляет — int32 Index = 0;
261 Тело цикла — do
263   Если (bIsBlocking)
265     Записывает в Timeout значение UE::FTimeout::Never()
267   Иначе
267     Если (TaskEpoch != GameThreadEpoch)
270       Записывает в TaskEpoch значение GameThreadEpoch
271       Записывает в Timeout значение UE::FTimeout(TimeBudgetSeconds)
272       Записывает в UsedAsyncTaskTimeBudgetSec значение 0
276   Объявляет — FWriteScopeLock Lock(JobsLock);
277   Если (!JobsToExecute.IsValidIndex(Index))
279     Выходит из ближайшего цикла или switch — break;
281   Вызывает check(!ExecutingJob.IsSet() || (ExecutingJob == JobsToExecute[Index]))
282   Записывает в ExecutingJob значение JobsToExecute[Index++]
285   Если (ExecutingJob->Execute(Timeout))
287     Объявляет — FWriteScopeLock Lock(JobsLock);
288     Вызывает CompletedJobs.Add(*ExecutingJob)
289     Вызывает ExecutingJob.Reset()
290     Операция — ++CompletedJobsCount
292   Иначе
294     Выходит из ближайшего цикла или switch — break;
297   Если (Timeout.IsExpired())
299     Выходит из ближайшего цикла или switch — break;
261 Условие продолжения — (true)
305 Объявляет — FWriteScopeLock Lock(JobsLock);
306 Вызывает JobsToExecute.RemoveAt(0, CompletedJobsCount)
309 Обновляет UsedAsyncTaskTimeBudgetSec операцией += с Timeout.GetElapsedSeconds()
```

<a id="sym-1344782"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::Tick

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_AsyncPhysicsStateJobQueue.cpp, строка 312 · function

```
void FPhysScene_AsyncPhysicsStateJobQueue::Tick(bool bWaitForCompletion)
```

AST · строки 312–360

```
314 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPhysScene_AsyncPhysicsStateJobQueue::Tick)
315 Вызывает check(IsInGameThread())
316 Если (IsCompleted())
318   Завершает вызов без значения
321 Объявляет — const bool bShouldWaitForCompletion = bWaitForCompletion || PhysScene->GetOwningWorld()->GetIsInBlockTillLevelStreamingCompleted() || PhysScene->GetOwningWorld()->GetShouldForceUnloadStreamingLevels() || PhysScene->GetOwningWorld()->IsBeingCleanedUp();
327 Если (bShouldWaitForCompletion)
330   Записывает в bIsBlocking значение true
331   Тело цикла — do
333     Вызывает LaunchAsyncJobTask()
334     Вызывает AsyncJobTask.Wait()
336     Объявляет — FReadScopeLock Lock(JobsLock);
337     Если (JobsToExecute.IsEmpty())
339       Выходит из ближайшего цикла или switch — break;
331   Условие продолжения — (true)
343   Записывает в bIsBlocking значение false
346 Объявляет — TArray<FJob> CompletedJobsCopy;
348 Объявляет — FWriteScopeLock Lock(JobsLock);
349 Записывает в CompletedJobsCopy значение MoveTemp(CompletedJobs)
352 Если (!CompletedJobsCopy.IsEmpty())
354   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPhysScene_AsyncPhysicsStateJobQueue::Tick_OnPostExecute_GameThread)
355   Перебор — for (const FJob& Job : CompletedJobsCopy)
357     Вызывает Job.OnPostExecute_GameThread()
```

<a id="sym-1344783"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::AddRootObject

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_AsyncPhysicsStateJobQueue.cpp, строка 362 · function

```
void FPhysScene_AsyncPhysicsStateJobQueue::AddRootObject(UObject * Obj)
```

AST · строки 362–369

```
364 Если (ensure(Obj))
366   Объявляет — int32& Count = RootCounts.FindOrAdd(Obj);
367   Операция — ++Count
```

<a id="sym-1344784"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::RemoveRootObject

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_AsyncPhysicsStateJobQueue.cpp, строка 371 · function

```
void FPhysScene_AsyncPhysicsStateJobQueue::RemoveRootObject(UObject * Obj)
```

AST · строки 371–386

```
373 Если (!ensure(Obj))
375   Завершает вызов без значения
377 Объявляет — int32* CountPtr = RootCounts.Find(Obj);
378 Если (ensure(CountPtr))
380   Операция — --(*CountPtr)
381   Если (*CountPtr <= 0)
383     Вызывает RootCounts.Remove(Obj)
```

<a id="sym-1344785"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::FJob::OnPreExecute_GameThread

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_AsyncPhysicsStateJobQueue.cpp, строка 388 · function

```
void FPhysScene_AsyncPhysicsStateJobQueue::FJob::OnPreExecute_GameThread() const
```

Границы Ctags · строки 388–426

```
390 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPhysScene_AsyncPhysicsStateJobQueue::OnPreExecute_GameThread)
392 Вызывает RootedInputs.Reset()
393 Выбор ветви — switch (Type)
395   Ветка EJobType::CreatePhysicsState
397     Если (GEnableDeferredPhysicsCreation)
399       Объявляет — TSet<UBodySetup*> UniqueBodySetups;
400       Вызывает Processor->CollectBodySetupsWithPhysicsMeshesToCreate(UniqueBodySetups)
401       Если (UniqueBodySetups.Num())
403         Объявляет — TArray<UBodySetup*> BodySetups = UniqueBodySetups.Array();
404         Вызывает ParallelFor(TEXT("CreatePhysicsMeshes.PF"), BodySetups.Num(), 1, [this, &BodySetups](int32 Index) { BodySetups[Index]->CreatePhysicsMeshes(); })
407     Вызывает Processor->OnAsyncCreatePhysicsStateBegin_GameThread(RootedInputs)
409     Выходит из ближайшего цикла или switch — break;
410   Ветка EJobType::DestroyPhysicsState
412     Вызывает Processor->OnAsyncDestroyPhysicsStateBegin_GameThread(RootedInputs)
414     Выходит из ближайшего цикла или switch — break;
418 Если (UObject* Obj = Processor->GetAsyncPhysicsStateObject())
420   Вызывает RootedInputs.Add(Obj)
422 Перебор — for (UObject* Obj : RootedInputs)
424   Вызывает Owner->AddRootObject(Obj)
```

<a id="sym-1344786"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::FJob::OnPreExecute_GameThread::__anonef75edb00302

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_AsyncPhysicsStateJobQueue.cpp, строка 404 · function

```
FPhysScene_AsyncPhysicsStateJobQueue::FJob::OnPreExecute_GameThread::__anonef75edb00302(int32 Index)
```

Лямбда AST · строки 404–404

```
404 Захват лямбды — [this, &BodySetups]
404 Вызывает BodySetups[Index]->CreatePhysicsMeshes()
```

<a id="sym-1344787"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::FJob::Execute

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_AsyncPhysicsStateJobQueue.cpp, строка 428 · function

```
bool FPhysScene_AsyncPhysicsStateJobQueue::FJob::Execute(UE::FTimeout & Timeout) const
```

Границы Ctags · строки 428–447

```
430 Если (IsValid())
432   Выбор ветви — switch (Type)
434     Ветка EJobType::CreatePhysicsState
436       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPhysScene_AsyncPhysicsStateJobQueue::CreatePhysicsState)
437       Возвращает Processor->OnAsyncCreatePhysicsState(Timeout)
439     Ветка EJobType::DestroyPhysicsState
441       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPhysScene_AsyncPhysicsStateJobQueue::DestroyPhysicsState)
442       Возвращает Processor->OnAsyncDestroyPhysicsState(Timeout)
446 Возвращает true
```

<a id="sym-1344788"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::FJob::OnPostExecute_GameThread

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_AsyncPhysicsStateJobQueue.cpp, строка 449 · function

```
void FPhysScene_AsyncPhysicsStateJobQueue::FJob::OnPostExecute_GameThread() const
```

Границы Ctags · строки 449–473

```
451 Если (IsValid())
453   Выбор ветви — switch (Type)
455     Ветка EJobType::CreatePhysicsState
457       Вызывает Processor->OnAsyncCreatePhysicsStateEnd_GameThread()
459       Выходит из ближайшего цикла или switch — break;
460     Ветка EJobType::DestroyPhysicsState
462       Вызывает Processor->OnAsyncDestroyPhysicsStateEnd_GameThread()
464       Выходит из ближайшего цикла или switch — break;
468 Перебор — for (UObject* Obj : RootedInputs)
470   Вызывает Owner->RemoveRootObject(Obj)
472 Вызывает RootedInputs.Reset()
```

<a id="sym-1344789"></a>

## FPhysSceneExecHandler::Exec_Runtime

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 100 · function

```
bool FPhysSceneExecHandler::Exec_Runtime(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 100–142

```
102 Ветка препроцессора — #if !UE_BUILD_SHIPPING
103   Если (FParse::Command(&Cmd, TEXT("LIST SQ")) && InWorld)
105     Объявляет — FPhysScene_Chaos* Scene = InWorld->GetPhysicsScene();
107     Если (!Scene)
109       Возвращает false
112     Вызывает Ar.Logf(TEXT("----- Begin SQ Listing ----------------------------------------"))
113     Вызывает Ar.Logf(TEXT("----- World SQ         ----------------------------------------"))
114     Вызывает Ar.Logf(TEXT("SQ Data for world %s"), *InWorld->GetName())
115     Вызывает Scene->GetSpacialAcceleration()->DumpStatsTo(Ar)
117     Вызывает Ar.Logf(TEXT("----- Cluster Union SQ ----------------------------------------"))
119     Цикл — for(TObjectIterator<UClusterUnionComponent> Iter; Iter; ++Iter)
121       Объявляет — UClusterUnionComponent* Union = *Iter;
122       Если (Union->GetWorld() != InWorld)
124         Переходит к следующей итерации — continue;
127       Вызывает Ar.Logf(TEXT("Inner Acceleration data for Cluster Union Component %s"), *Union->GetName())
128       Если (Union->GetSpatialAcceleration())
130         Вызывает Union->GetSpatialAcceleration()->DumpStatsTo(Ar)
132       Вызывает Ar.Logf(TEXT(""))
135     Вызывает Ar.Logf(TEXT("----- End SQ Listing   ----------------------------------------"))
137     Возвращает true
141 Возвращает false
```

<a id="sym-1344790"></a>

## FAsyncPhysicsTickCallback::OnPreSimulate_Internal

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 157 · function

```
void FAsyncPhysicsTickCallback::OnPreSimulate_Internal()
```

AST с фрагментами · строки 157–242

```
159 Объявляет — using namespace Chaos;
168 Объявляет — TArray<int32> CommandIndicesToRemove;
169 Вызывает CommandIndicesToRemove.Reserve(PendingCommands.Num())
171 Цикл — for (int32 Idx = 0; Idx < PendingCommands.Num(); ++Idx)
173   Объявляет — const int32 CurrentFrame = static_cast<FPBDRigidsSolver*>(GetSolver())->GetCurrentFrame();
175   Объявляет — const FPendingAsyncPhysicsCommand& PendingCommand = PendingCommands[Idx];
176   Объявляет — bool bRemove = PendingCommand.OwningObject.IsStale() || !PendingCommand.Command;
203   Если (!bRemove && PendingCommand.PhysicsStep <= CurrentFrame)
205     Вызывает PendingCommand.Command()
206     Записывает в bRemove значение true
210   Если (bRemove)
212     Вызывает CommandIndicesToRemove.Add(Idx)
216 Вызывает RemoveArrayItemsAtSortedIndices(PendingCommands, CommandIndicesToRemove)
218 Объявляет — const FReal DeltaTime = GetDeltaTime_Internal();
219 Объявляет — const FReal SimTime = GetSimTime_Internal();
222 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AsyncPhys_TickComponents)
223 Перебор — for(UActorComponent* Component : AsyncPhysicsTickComponents)
225   Вызывает check(Component && Component->IsActive())
227   Объявляет — FScopeCycleCounterUObject ComponentScope(Component);
228   Вызывает Component->AsyncPhysicsTickComponent(DeltaTime, SimTime)
233 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AsyncPhys_TickActors)
234 Перебор — for(AActor* Actor : AsyncPhysicsTickActors)
236   Вызывает check(Actor)
238   Объявляет — FScopeCycleCounterUObject ActorScope(Actor);
239   Вызывает Actor->AsyncPhysicsTickActor(DeltaTime, SimTime)
```

<a id="sym-1344791"></a>

## FAsyncPhysicsTickCallback::GetFNameForStatId

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 244 · function

```
FName FAsyncPhysicsTickCallback::GetFNameForStatId() const
```

AST · строки 244–248

```
246 Объявляет — const static FLazyName StaticName("FAsyncPhysicsTickCallback");
247 Возвращает StaticName
```

<a id="sym-1344792"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 251 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogFPhysScene_ChaosSolver,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1344793"></a>

## DumpHierarchyStats

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 253 · function

```
void DumpHierarchyStats(const TArray<FString> & Args)
```

AST · строки 253–267

```
255 Ветка препроцессора — #if !UE_BUILD_SHIPPING
256   Если (FChaosSolversModule* Module = FChaosSolversModule::GetModule())
258     Объявляет — int32 MaxElems = 0;
259     Вызывает Module->DumpHierarchyStats(&MaxElems)
261     Если (Args.Num() > 0 && Args[0] == TEXT("UPDATERENDER"))
263       Вызывает CVar_ChaosDrawHierarchyCellElementThresh->Set(MaxElems)
```

<a id="sym-1344794"></a>

## FSpacialDebugDraw::FSpacialDebugDraw

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 276 · function

```
FSpacialDebugDraw::FSpacialDebugDraw(UWorld * InWorld)
```

AST · строки 276–280

```
277 Инициализирует — : World(InWorld)
278 Пустое тело функции.
```

<a id="sym-1344795"></a>

## FSpacialDebugDraw::Box

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 282 · function

```
void FSpacialDebugDraw::Box(const Chaos::FAABB3 & InBox,const Chaos::FVec3 & InLinearColor,float InThickness)
```

AST · строки 282–286

```
285 Вызывает DrawDebugBox(World, InBox.Center(), InBox.Extents(), FQuat::Identity, FLinearColor(FVector(InLinearColor)).ToFColor(true), false, -1.0f, SDPG_Foreground, InThickness)
```

<a id="sym-1344796"></a>

## FSpacialDebugDraw::Line

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 289 · function

```
void FSpacialDebugDraw::Line(const Chaos::FVec3 & InBegin,const Chaos::FVec3 & InEnd,const Chaos::FVec3 & InLinearColor,float InThickness)
```

AST · строки 289–292

```
291 Вызывает DrawDebugLine(World, InBegin, InEnd, FLinearColor(FVector(InLinearColor)).ToFColor(true), false, -1.0f, SDPG_Foreground, InThickness)
```

<a id="sym-1344797"></a>

## FPhysicsThreadSyncCaller::DECLARE_MULTICAST_DELEGATE

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 303 · prototype

```
FPhysicsThreadSyncCaller::DECLARE_MULTICAST_DELEGATE(FOnUpdateWorldPause)
```

Явное объявление · строки 303–303

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUpdateWorldPause). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1344798"></a>

## FPhysicsThreadSyncCaller::FPhysicsThreadSyncCaller

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 307 · function

```
FPhysicsThreadSyncCaller::FPhysicsThreadSyncCaller()
```

AST · строки 307–313

```
309 Записывает в ChaosModule значение FChaosSolversModule::GetModule()
310 Вызывает check(ChaosModule)
312 Записывает в WorldCleanupHandle значение FWorldDelegates::OnPostWorldCleanup.AddRaw(this, &FPhysicsThreadSyncCaller::OnWorldDestroyed)
```

<a id="sym-1344799"></a>

## FPhysicsThreadSyncCaller::~FPhysicsThreadSyncCaller

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 315 · function

```
FPhysicsThreadSyncCaller::~FPhysicsThreadSyncCaller()
```

AST · строки 315–321

```
317 Если (WorldCleanupHandle.IsValid())
319   Вызывает FWorldDelegates::OnPostWorldCleanup.Remove(WorldCleanupHandle)
```

<a id="sym-1344800"></a>

## FPhysicsThreadSyncCaller::Tick

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 323 · function

```
void FPhysicsThreadSyncCaller::Tick(float DeltaTime)
```

AST · строки 323–338

```
325 Если (ChaosModule->IsPersistentTaskRunning())
327   Вызывает ChaosModule->SyncTask()
329   Ветка препроцессора — #if !UE_BUILD_SHIPPING
330     Вызывает DebugDrawSolvers()
334 Ветка препроцессора — #if CHAOS_WITH_PAUSABLE_SOLVER
336   Вызывает OnUpdateWorldPause.Broadcast()
```

<a id="sym-1344801"></a>

## FPhysicsThreadSyncCaller::GetStatId

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 340 · function

```
TStatId FPhysicsThreadSyncCaller::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами PhysicsThreadSync, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 340–343

```
342 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(PhysicsThreadSync, STATGROUP_Tickables)
```

<a id="sym-1344802"></a>

## FPhysicsThreadSyncCaller::IsTickableInEditor

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 345 · function

```
bool FPhysicsThreadSyncCaller::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 345–348

```
347 Возвращает false
```

<a id="sym-1344803"></a>

## FPhysicsThreadSyncCaller::OnWorldDestroyed

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 352 · function

```
void FPhysicsThreadSyncCaller::OnWorldDestroyed(UWorld * InWorld,bool bSessionEnded,bool bCleanupResources)
```

AST · строки 352–359

```
355 Если (ChaosModule->IsPersistentTaskRunning())
357   Вызывает ChaosModule->SyncTask(true)
```

<a id="sym-1344804"></a>

## FPhysicsThreadSyncCaller::DebugDrawSolvers

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 362 · function

```
void FPhysicsThreadSyncCaller::DebugDrawSolvers()
```

AST · строки 362–458

```
364 Объявляет — using namespace Chaos;
365 Объявляет — const bool bDrawHier = CVar_ChaosDrawHierarchyEnable.GetValueOnGameThread() != 0;
366 Объявляет — const bool bDrawCells = CVar_ChaosDrawHierarchyCells.GetValueOnGameThread() != 0;
367 Объявляет — const bool bDrawEmptyCells = CVar_ChaosDrawHierarchyDrawEmptyCells.GetValueOnGameThread() != 0;
368 Объявляет — const bool bDrawBounds = CVar_ChaosDrawHierarchyBounds.GetValueOnGameThread() != 0;
369 Объявляет — const bool bDrawObjectBounds = CVar_ChaosDrawHierarchyObjectBounds.GetValueOnGameThread() != 0;
371 Объявляет — UWorld* WorldPtr = nullptr;
372 Объявляет — const TIndirectArray<FWorldContext>& WorldContexts = GEngine->GetWorldContexts();
373 Перебор — for(const FWorldContext& Context : WorldContexts)
375   Объявляет — UWorld* TestWorld = Context.World();
376   Если (TestWorld && (Context.WorldType == EWorldType::Game || Context.WorldType == EWorldType::PIE))
378     Записывает в WorldPtr значение TestWorld
382 Если (!WorldPtr)
385   Завершает вызов без значения
388 Объявляет — FSpacialDebugDraw DrawInterface(WorldPtr);
390 Объявляет — const TArray<FPhysicsSolverBase*>& Solvers = ChaosModule->GetAllSolvers();
392 Перебор — for(FPhysicsSolverBase* Solver : Solvers)
394   Если (bDrawHier)
396     Ветка препроцессора — #if TODO_REIMPLEMENT_SPATIAL_ACCELERATION_ACCESS
397       Если (const ISpatialAcceleration<Chaos::FReal, 3>* SpatialAcceleration = Solver->GetSpatialAcceleration())
399         Вызывает SpatialAcceleration->DebugDraw(&DrawInterface)
400         Вызывает Solver->ReleaseSpatialAcceleration()
404     Ветка препроцессора — #if 0
405       Если (const Chaos::TBoundingVolume<FPBDRigidParticles>* BV = SpatialAcceleration->Cast<TBoundingVolume<FPBDRigidParticles>>())
408         Объявляет — const TUniformGrid<Chaos::FReal, 3>& Grid = BV->GetGrid();
410         Если (bDrawBounds)
412           Объявляет — const FVector Min = Grid.MinCorner();
413           Объявляет — const FVector Max = Grid.MaxCorner();
415           Вызывает DrawDebugBox(WorldPtr, (Min + Max) / 2, (Max - Min) / 2, FQuat::Identity, FColor::Cyan, false, -1.0f, SDPG_Foreground, 1.0f)
418         Если (bDrawObjectBounds)
420           Объявляет — const TArray<FAABB3>& Boxes = BV->GetWorldSpaceBoxes();
421           Перебор — for (const FAABB3& Box : Boxes)
423             Вызывает DrawDebugBox(WorldPtr, Box.Center(), Box.Extents() / 2.0f, FQuat::Identity, FColor::Cyan, false, -1.0f, SDPG_Foreground, 1.0f)
427         Если (bDrawCells)
430           Объявляет — const FVector CellExtent = Grid.Dx() * 0.95;
432           Объявляет — const TVec3<int32>& CellCount = Grid.Counts();
433           Цикл — for (int32 CellsX = 0; CellsX < CellCount[0]; ++CellsX)
435             Цикл — for (int32 CellsY = 0; CellsY < CellCount[1]; ++CellsY)
437               Цикл — for (int32 CellsZ = 0; CellsZ < CellCount[2]; ++CellsZ)
439                 Объявляет — const TArray<int32>& CellList = BV->GetElements()(CellsX, CellsY, CellsZ);
440                 Объявляет — const int32 NumEntries = CellList.Num();
442                 Объявляет — const Chaos::FReal TempFraction = FMath::Min<Chaos::FReal>(NumEntries / (Chaos::FReal)CVar_ChaosDrawHierarchyCellElementThresh.GetValueOnGameThread(), 1.0f);
444                 Объявляет — const FColor CellColor = FColor::MakeRedToGreenColorFromScalar(1.0f - TempFraction);
446                 Если (NumEntries > 0 || bDrawEmptyCells)
448                   Вызывает DrawDebugBox(WorldPtr, Grid.Location(TVec3<int32>(CellsX, CellsY, CellsZ)), CellExtent / 2.0f, FQuat::Identity, CellColor, false, -1.0f, SDPG_Foreground, 0.5f)
```

<a id="sym-1344805"></a>

## FPhysScene_ChaosPauseHandler::FPhysScene_ChaosPauseHandler

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 472 · function

```
FPhysScene_ChaosPauseHandler::FPhysScene_ChaosPauseHandler(FChaosSolversModule * InChaosModule)
```

AST · строки 472–482

```
473 Инициализирует — : ChaosModule(InChaosModule)
475 Вызывает check(InChaosModule)
477 Вызывает FEditorDelegates::BeginPIE.AddRaw(this, &FPhysScene_ChaosPauseHandler::ResumeSolvers)
478 Вызывает FEditorDelegates::EndPIE.AddRaw(this, &FPhysScene_ChaosPauseHandler::PauseSolvers)
479 Вызывает FEditorDelegates::PausePIE.AddRaw(this, &FPhysScene_ChaosPauseHandler::PauseSolvers)
480 Вызывает FEditorDelegates::ResumePIE.AddRaw(this, &FPhysScene_ChaosPauseHandler::ResumeSolvers)
481 Вызывает FEditorDelegates::SingleStepPIE.AddRaw(this, &FPhysScene_ChaosPauseHandler::SingleStepSolvers)
```

<a id="sym-1344806"></a>

## FPhysScene_ChaosPauseHandler::~FPhysScene_ChaosPauseHandler

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 484 · function

```
FPhysScene_ChaosPauseHandler::~FPhysScene_ChaosPauseHandler()
```

AST · строки 484–487

```
485 Пустое тело функции.
```

<a id="sym-1344807"></a>

## FPhysScene_ChaosPauseHandler::PauseSolvers

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 490 · function

```
void FPhysScene_ChaosPauseHandler::PauseSolvers(bool)
```

Передаёт управление ChaosModule->PauseSolvers без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 490–490

```
490 Вызывает ChaosModule->PauseSolvers()
```

<a id="sym-1344808"></a>

## FPhysScene_ChaosPauseHandler::ResumeSolvers

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 491 · function

```
void FPhysScene_ChaosPauseHandler::ResumeSolvers(bool)
```

Передаёт управление ChaosModule->ResumeSolvers без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 491–491

```
491 Вызывает ChaosModule->ResumeSolvers()
```

<a id="sym-1344809"></a>

## FPhysScene_ChaosPauseHandler::SingleStepSolvers

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 492 · function

```
void FPhysScene_ChaosPauseHandler::SingleStepSolvers(bool)
```

Передаёт управление ChaosModule->SingleStepSolvers без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 492–492

```
492 Вызывает ChaosModule->SingleStepSolvers()
```

<a id="sym-1344810"></a>

## CopyParticleData

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 500 · function

```
void CopyParticleData(Chaos::FPBDRigidParticles & ToParticles,const int32 ToIndex,Chaos::FPBDRigidParticles & FromParticles,const int32 FromIndex)
```

AST · строки 500–514

```
502 Вызывает ToParticles.SetX(ToIndex, FromParticles.GetX(FromIndex))
503 Вызывает ToParticles.SetR(ToIndex, FromParticles.GetR(FromIndex))
504 Вызывает ToParticles.SetV(ToIndex, FromParticles.GetV(FromIndex))
505 Вызывает ToParticles.SetW(ToIndex, FromParticles.GetW(FromIndex))
506 Записывает в ToParticles.M(ToIndex) значение FromParticles.M(FromIndex)
507 Записывает в ToParticles.InvM(ToIndex) значение FromParticles.InvM(FromIndex)
508 Записывает в ToParticles.I(ToIndex) значение FromParticles.I(FromIndex)
509 Записывает в ToParticles.InvI(ToIndex) значение FromParticles.InvI(FromIndex)
510 Вызывает ToParticles.SetGeometry(ToIndex, FromParticles.GetGeometry(FromIndex))
511 Записывает в ToParticles.CollisionParticles(ToIndex) значение MoveTemp(FromParticles.CollisionParticles(FromIndex))
512 Записывает в ToParticles.DisabledRef(ToIndex) значение FromParticles.Disabled(FromIndex)
513 Вызывает ToParticles.SetSleeping(ToIndex, FromParticles.Sleeping(FromIndex))
```

<a id="sym-1344811"></a>

## FPhysScenePendingComponentTransform_Chaos::FPhysScenePendingComponentTransform_Chaos

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 527 · function

```
FPhysScenePendingComponentTransform_Chaos::FPhysScenePendingComponentTransform_Chaos(UPrimitiveComponent * InOwningComp,const FVector & InNewTranslation,const FQuat & InNewRotation,const Chaos::EWakeEventEntry InWakeEvent)
```

AST · строки 527–533

```
528 Инициализирует — : NewTranslation(InNewTranslation) , NewRotation(InNewRotation) , OwningComp(InOwningComp) , bHasValidTransform(true) , WakeEvent(InWakeEvent)
533 Пустое тело функции.
```

<a id="sym-1344812"></a>

## FPhysScenePendingComponentTransform_Chaos::FPhysScenePendingComponentTransform_Chaos

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 535 · function

```
FPhysScenePendingComponentTransform_Chaos::FPhysScenePendingComponentTransform_Chaos(UPrimitiveComponent * InOwningComp,const Chaos::EWakeEventEntry InWakeEvent)
```

AST · строки 535–539

```
536 Инициализирует — : OwningComp(InOwningComp) , bHasValidTransform(false) , WakeEvent(InWakeEvent)
539 Пустое тело функции.
```

<a id="sym-1344813"></a>

## FPhysScene_Chaos::FPhysScene_Chaos

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 543 · function

```
FPhysScene_Chaos::FPhysScene_Chaos(AActor * InSolverActor,const FName & DebugName)
```

Границы Ctags · строки 543–603

```
569 Вызывает LLM_SCOPE(ELLMTag::ChaosScene)
571 Вызывает PhysicsProxyToComponentMap.Reset()
572 Вызывает ComponentToPhysicsProxyMap.Reset()
574 Ветка препроцессора — #if WITH_EDITOR
575   Если (!PhysScene_ChaosPauseHandler)
577     Записывает в PhysScene_ChaosPauseHandler значение MakeUnique<FPhysScene_ChaosPauseHandler>(ChaosModule)
581 Объявляет — Chaos::FEventManager* EventManager = SceneSolver->GetEventManager();
582 Вызывает EventManager->RegisterHandler<Chaos::FCollisionEventData>(Chaos::EEventType::Collision, this, &FPhysScene_Chaos::HandleCollisionEvents)
583 Вызывает EventManager->RegisterHandler<Chaos::FBreakingEventData>(Chaos::EEventType::Breaking, this, &FPhysScene_Chaos::HandleBreakingEvents)
584 Вызывает EventManager->RegisterHandler<Chaos::FRemovalEventData>(Chaos::EEventType::Removal, this, &FPhysScene_Chaos::HandleRemovalEvents)
585 Вызывает EventManager->RegisterHandler<Chaos::FCrumblingEventData>(Chaos::EEventType::Crumbling, this, &FPhysScene_Chaos::HandleCrumblingEvents)
586 Вызывает EventManager->RegisterHandler<Chaos::FTrailingEventData>(Chaos::EEventType::Trailing, this, &FPhysScene_Chaos::HandleTrailingEvents)
589 Ветка препроцессора — #if TODO_FIX_REFERENCES_TO_ADDARRAY
590   Записывает в BodyInstances значение MakeUnique<Chaos::TArrayCollectionArray<FBodyInstance*>>()
591   Вызывает Scene.GetSolver()->GetEvolution()->GetParticles().AddArray(BodyInstances.Get())
595 Вызывает CreatePhysicsReplication()
598 Вызывает CreatePhysicsReplicationLOD()
600 Вызывает FPhysicsDelegates::OnPhysSceneInit.Broadcast(this)
602 Записывает в ChaosEventRelay значение NewObject<UChaosEventRelay>()
```

<a id="sym-1344814"></a>

## FPhysScene_Chaos::~FPhysScene_Chaos

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 605 · function

```
FPhysScene_Chaos::~FPhysScene_Chaos()
```

AST · строки 605–629

```
607 Если (AsyncPhysicsTickCallback)
609   Вызывает SceneSolver->UnregisterAndFreeSimCallbackObject_External(AsyncPhysicsTickCallback)
613 Вызывает ProcessDeferredCreatePhysicsState()
616 Вызывает PhysicsReplication.Reset()
617 Вызывает PhysicsReplicationLOD.Reset()
618 Вызывает PhysicsReplicationCache.Reset()
619 Вызывает PhysicsReplicationQuantization.Reset()
621 Вызывает FPhysicsDelegates::OnPhysSceneTerm.Broadcast(this)
623 Ветка препроцессора — #if CHAOS_WITH_PAUSABLE_SOLVER
624   Если (SyncCaller)
626     Вызывает SyncCaller->OnUpdateWorldPause.RemoveAll(this)
```

<a id="sym-1344815"></a>

## FPhysScene_Chaos::IsOwningWorldEditor

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 632 · function

```
bool FPhysScene_Chaos::IsOwningWorldEditor() const
```

AST · строки 632–651

```
634 Объявляет — const UWorld* WorldPtr = GetOwningWorld();
635 Объявляет — const TIndirectArray<FWorldContext>& WorldContexts = GEngine->GetWorldContexts();
636 Перебор — for (const FWorldContext& Context : WorldContexts)
638   Если (WorldPtr)
640     Если (WorldPtr == Context.World())
642       Если (Context.WorldType == EWorldType::Editor)
644         Возвращает true
650 Возвращает false
```

<a id="sym-1344816"></a>

## FPhysScene_Chaos::GetSolverActor

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 654 · function

```
AActor * FPhysScene_Chaos::GetSolverActor() const
```

Возвращает результат SolverActor.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 654–657

```
656 Возвращает SolverActor.Get()
```

<a id="sym-1344817"></a>

## FPhysScene_Chaos::RegisterForCollisionEvents

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 659 · function

```
void FPhysScene_Chaos::RegisterForCollisionEvents(UPrimitiveComponent * Component)
```

AST · строки 659–663

```
661 Вызывает UE_CHAOS_ASYNC_INITBODY_WRITESCOPELOCK(CollisionEventRegistrationsLock)
662 Вызывает CollisionEventRegistrations.Add(Component)
```

<a id="sym-1344818"></a>

## FPhysScene_Chaos::UnRegisterForCollisionEvents

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 665 · function

```
void FPhysScene_Chaos::UnRegisterForCollisionEvents(UPrimitiveComponent * Component)
```

AST · строки 665–669

```
667 Вызывает UE_CHAOS_ASYNC_INITBODY_WRITESCOPELOCK(CollisionEventRegistrationsLock)
668 Вызывает CollisionEventRegistrations.Remove(Component)
```

<a id="sym-1344819"></a>

## FPhysScene_Chaos::RegisterForGlobalCollisionEvents

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 671 · function

```
void FPhysScene_Chaos::RegisterForGlobalCollisionEvents(UPrimitiveComponent * Component)
```

Передаёт управление GlobalCollisionEventRegistrations.Add с аргументами Component. Сам вызов записан как отдельная инструкция.

AST · строки 671–674

```
673 Вызывает GlobalCollisionEventRegistrations.Add(Component)
```

<a id="sym-1344820"></a>

## FPhysScene_Chaos::UnRegisterForGlobalCollisionEvents

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 676 · function

```
void FPhysScene_Chaos::UnRegisterForGlobalCollisionEvents(UPrimitiveComponent * Component)
```

Передаёт управление GlobalCollisionEventRegistrations.Remove с аргументами Component. Сам вызов записан как отдельная инструкция.

AST · строки 676–679

```
678 Вызывает GlobalCollisionEventRegistrations.Remove(Component)
```

<a id="sym-1344821"></a>

## FPhysScene_Chaos::RegisterForGlobalRemovalEvents

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 681 · function

```
void FPhysScene_Chaos::RegisterForGlobalRemovalEvents(UPrimitiveComponent * Component)
```

Передаёт управление GlobalRemovalEventRegistrations.Add с аргументами Component. Сам вызов записан как отдельная инструкция.

AST · строки 681–684

```
683 Вызывает GlobalRemovalEventRegistrations.Add(Component)
```

<a id="sym-1344822"></a>

## FPhysScene_Chaos::UnRegisterForGlobalRemovalEvents

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 686 · function

```
void FPhysScene_Chaos::UnRegisterForGlobalRemovalEvents(UPrimitiveComponent * Component)
```

Передаёт управление GlobalRemovalEventRegistrations.Remove с аргументами Component. Сам вызов записан как отдельная инструкция.

AST · строки 686–689

```
688 Вызывает GlobalRemovalEventRegistrations.Remove(Component)
```

<a id="sym-1344823"></a>

## AddPhysicsProxy

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 692 · function

```
void AddPhysicsProxy(ObjectType * InObject,Chaos::FPhysicsSolver * InSolver)
```

Передаёт управление ensure с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 692–695

```
694 Вызывает ensure(false)
```

<a id="sym-1344824"></a>

## FPhysScene_Chaos::AddObject

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 697 · function

```
void FPhysScene_Chaos::AddObject(UPrimitiveComponent * Component,FSkeletalMeshPhysicsProxy * InObject)
```

AST · строки 697–701

```
699 Вызывает AddToComponentMaps(Component, InObject)
700 Вызывает ensure(false)
```

<a id="sym-1344825"></a>

## FPhysScene_Chaos::AddObject

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 703 · function

```
void FPhysScene_Chaos::AddObject(UPrimitiveComponent * Component,FStaticMeshPhysicsProxy * InObject)
```

AST · строки 703–707

```
705 Вызывает AddToComponentMaps(Component, InObject)
706 Вызывает ensure(false)
```

<a id="sym-1344826"></a>

## FPhysScene_Chaos::AddObject

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 709 · function

```
void FPhysScene_Chaos::AddObject(UPrimitiveComponent * Component,Chaos::FSingleParticlePhysicsProxy * InObject)
```

AST · строки 709–713

```
711 Вызывает AddToComponentMaps(Component, InObject)
712 Вызывает ensure(false)
```

<a id="sym-1344827"></a>

## FPhysScene_Chaos::AddObject

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 715 · function

```
void FPhysScene_Chaos::AddObject(UPrimitiveComponent * Component,FGeometryCollectionPhysicsProxy * InObject)
```

AST · строки 715–721

```
717 Вызывает AddToComponentMaps(Component, InObject)
719 Объявляет — Chaos::FPhysicsSolver* Solver = GetSolver();
720 Вызывает Solver->RegisterObject(InObject)
```

<a id="sym-1344828"></a>

## FPhysScene_Chaos::AddObject

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 723 · function

```
void FPhysScene_Chaos::AddObject(UPrimitiveComponent * Component,Chaos::FClusterUnionPhysicsProxy * InObject)
```

AST · строки 723–729

```
725 Вызывает AddToComponentMaps(Component, InObject)
727 Объявляет — Chaos::FPhysicsSolver* Solver = GetSolver();
728 Вызывает Solver->RegisterObject(InObject)
```

<a id="sym-1344829"></a>

## RemovePhysicsProxy

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 732 · function

```
void RemovePhysicsProxy(ObjectType * InObject,Chaos::FPhysicsSolver * InSolver,FChaosSolversModule * InModule)
```

AST · строки 732–754

```
734 Вызывает check(IsInGameThread())
737 Объявляет — const bool bDedicatedThread = false;
740 Вызывает InSolver->EnqueueCommandImmediate([InSolver, InObject, bDedicatedThread]() { #if CHAOS_PARTICLEHANDLE_TODO InSolver->UnregisterObject(InObject); #endif InObject->OnRemoveFromScene(); if (!bDedicatedThread) { InObject->SyncBeforeDestroy(); delete InObject; } })
```

<a id="sym-1344830"></a>

## RemovePhysicsProxy::__anone218fcbc0102

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 741 · function

```
RemovePhysicsProxy::__anone218fcbc0102()
```

Лямбда AST · строки 741–753

```
740 Захват лямбды — [InSolver, InObject, bDedicatedThread]
742 Ветка препроцессора — #if CHAOS_PARTICLEHANDLE_TODO
743   Вызывает InSolver->UnregisterObject(InObject)
745 Вызывает InObject->OnRemoveFromScene()
747 Если (!bDedicatedThread)
749   Вызывает InObject->SyncBeforeDestroy()
750   Операция — delete InObject
```

<a id="sym-1344831"></a>

## FPhysScene_Chaos::RemoveObject

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 756 · function

```
void FPhysScene_Chaos::RemoveObject(FSkeletalMeshPhysicsProxy * InObject)
```

AST · строки 756–772

```
758 Вызывает ensure(false)
759 Ветка препроцессора — #if 0
760   Объявляет — Chaos::FPhysicsSolver* Solver = InObject->GetSolver();
761   Объявляет — const int32 NumRemoved = Solver->UnregisterObject(InObject);
763   Если (NumRemoved == 0)
765     Вызывает UE_LOGF(LogChaos, Warning, "Attempted to remove an object that wasn't found in its solver's gamethread storage - it's likely the solver has been mistakenly changed.")
768   Вызывает RemoveFromComponentMaps(InObject)
770   Вызывает RemovePhysicsProxy(InObject, Solver, ChaosModule)
```

<a id="sym-1344832"></a>

## FPhysScene_Chaos::RemoveObject

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 774 · function

```
void FPhysScene_Chaos::RemoveObject(FStaticMeshPhysicsProxy * InObject)
```

AST · строки 774–791

```
776 Вызывает ensure(false)
777 Ветка препроцессора — #if 0
778   Объявляет — Chaos::FPhysicsSolver* Solver = InObject->GetSolver();
780   Объявляет — const int32 NumRemoved = Solver->UnregisterObject(InObject);
782   Если (NumRemoved == 0)
784     Вызывает UE_LOGF(LogChaos, Warning, "Attempted to remove an object that wasn't found in its solver's gamethread storage - it's likely the solver has been mistakenly changed.")
787   Вызывает RemoveFromComponentMaps(InObject)
789   Вызывает RemovePhysicsProxy(InObject, Solver, ChaosModule)
```

<a id="sym-1344833"></a>

## FPhysScene_Chaos::RemoveObject

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 793 · function

```
void FPhysScene_Chaos::RemoveObject(Chaos::FSingleParticlePhysicsProxy * InObject)
```

AST · строки 793–810

```
795 Вызывает ensure(false)
796 Ветка препроцессора — #if 0
797   Объявляет — Chaos::FPhysicsSolver* Solver = InObject->GetSolver();
799   Объявляет — const int32 NumRemoved = Solver->UnregisterObject(InObject);
801   Если (NumRemoved == 0)
803     Вызывает UE_LOGF(LogChaos, Warning, "Attempted to remove an object that wasn't found in its solver's gamethread storage - it's likely the solver has been mistakenly changed.")
806   Вызывает RemoveFromComponentMaps(InObject)
808   Вызывает RemovePhysicsProxy(InObject, Solver, ChaosModule)
```

<a id="sym-1344834"></a>

## FPhysScene_Chaos::RemoveObject

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 812 · function

```
void FPhysScene_Chaos::RemoveObject(FGeometryCollectionPhysicsProxy * InObject)
```

AST · строки 812–835

```
814 Объявляет — Chaos::FPhysicsSolver* Solver = InObject->GetSolver<Chaos::FPhysicsSolver>();
816 Перебор — for (TUniquePtr<Chaos::TPBDRigidParticle<Chaos::FReal, 3>>& GTParticleUnique : InObject->GetUnorderedParticles_External())
818   Объявляет — Chaos::TPBDRigidParticle<Chaos::FReal, 3>* GTParticle = GTParticleUnique.Get();
819   Если (GTParticle != nullptr)
821     Вызывает RemoveActorFromAccelerationStructureImp(GTParticle)
822     Если (Solver)
824       Вызывает Solver->UpdateParticleInAccelerationStructure_External(GTParticle,Chaos::EPendingSpatialDataOperation::Delete)
829 Если (Solver)
831   Вызывает Solver->UnregisterObject(InObject)
834 Вызывает RemoveFromComponentMaps(InObject)
```

<a id="sym-1344835"></a>

## FPhysScene_Chaos::RemoveObject

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 837 · function

```
void FPhysScene_Chaos::RemoveObject(Chaos::FClusterUnionPhysicsProxy * InObject)
```

AST · строки 837–850

```
839 Объявляет — Chaos::FPhysicsSolver* Solver = InObject->GetSolver<Chaos::FPhysicsSolver>();
841 Вызывает RemoveActorFromAccelerationStructureImp(InObject->GetParticle_External())
843 Если (Solver)
845   Вызывает Solver->UpdateParticleInAccelerationStructure_External(InObject->GetParticle_External(), Chaos::EPendingSpatialDataOperation::Delete)
846   Вызывает Solver->UnregisterObject(InObject)
849 Вызывает RemoveFromComponentMaps(InObject)
```

<a id="sym-1344836"></a>

## FPhysScene_Chaos::PushPendingSerializedStateForObject

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 852 · function

```
void FPhysScene_Chaos::PushPendingSerializedStateForObject(UObject * InComponent,Chaos::FSerializedDataBufferPtr && InState)
```

AST · строки 852–858

```
854 Если (InComponent && ensure(InState))
856   Вызывает PendingMigratedPhysicsStateByComponent.Emplace(InComponent, MoveTemp(InState))
```

<a id="sym-1344837"></a>

## FPhysScene_Chaos::PopPendingSerializedStateForObject

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 860 · function

```
Chaos::FSerializedDataBufferPtr FPhysScene_Chaos::PopPendingSerializedStateForObject(UObject * InComponent)
```

AST · строки 860–871

```
862 Если (PendingMigratedPhysicsStateByComponent.IsEmpty())
864   Возвращает nullptr
867 Объявляет — Chaos::FSerializedDataBufferPtr FoundStateRef = nullptr;
868 Вызывает PendingMigratedPhysicsStateByComponent.RemoveAndCopyValue(InComponent, FoundStateRef)
870 Возвращает MoveTemp(FoundStateRef)
```

<a id="sym-1344838"></a>

## FPhysScene_Chaos::IsComponentMigrated

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 873 · function

```
bool FPhysScene_Chaos::IsComponentMigrated(UPrimitiveComponent * PrimComp) const
```

AST · строки 873–880

```
875 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
876   Возвращает MigratedPrimitiveComponentOwnerIds.Contains(TObjectPtr<AActor>(PrimComp->GetOwner()).GetRemoteId())
877   Ветка препроцессора — #else
878     Возвращает false
```

<a id="sym-1344839"></a>

## FPhysScene_Chaos::ResetComponentOwnerMigratedSet

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 882 · function

```
void FPhysScene_Chaos::ResetComponentOwnerMigratedSet()
```

Передаёт управление MigratedPrimitiveComponentOwnerIds.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 882–885

```
884 Вызывает MigratedPrimitiveComponentOwnerIds.Reset()
```

<a id="sym-1344840"></a>

## FPhysScene_Chaos::AddToComponentOwnerMigratedSet

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 887 · function

```
void FPhysScene_Chaos::AddToComponentOwnerMigratedSet(const FRemoteObjectId CompOwnerId)
```

Передаёт управление MigratedPrimitiveComponentOwnerIds.Add с аргументами CompOwnerId. Сам вызов записан как отдельная инструкция.

AST · строки 887–890

```
889 Вызывает MigratedPrimitiveComponentOwnerIds.Add(CompOwnerId)
```

<a id="sym-1344841"></a>

## FPhysScene_Chaos::RemoveFromComponentOwnerMigratedSet

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 892 · function

```
void FPhysScene_Chaos::RemoveFromComponentOwnerMigratedSet(const FRemoteObjectId CompOwnerId)
```

Передаёт управление MigratedPrimitiveComponentOwnerIds.Remove с аргументами CompOwnerId. Сам вызов записан как отдельная инструкция.

AST · строки 892–895

```
894 Вызывает MigratedPrimitiveComponentOwnerIds.Remove(CompOwnerId)
```

<a id="sym-1344842"></a>

## FPhysScene_Chaos::GetPhysicsReplication

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 898 · function

```
IPhysicsReplication * FPhysScene_Chaos::GetPhysicsReplication()
```

Возвращает результат PhysicsReplication.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 898–901

```
900 Возвращает PhysicsReplication.Get()
```

<a id="sym-1344843"></a>

## FPhysScene_Chaos::GetPhysicsReplication

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 903 · function

```
const IPhysicsReplication * FPhysScene_Chaos::GetPhysicsReplication() const
```

Возвращает результат PhysicsReplication.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 903–906

```
905 Возвращает PhysicsReplication.Get()
```

<a id="sym-1344844"></a>

## FPhysScene_Chaos::CreatePhysicsReplication

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 908 · function

```
IPhysicsReplication * FPhysScene_Chaos::CreatePhysicsReplication()
```

AST · строки 908–925

```
911 Записывает в PhysicsReplication значение nullptr
912 Если (PhysicsReplicationFactory.IsValid())
914   Записывает в PhysicsReplication значение PhysicsReplicationFactory->CreatePhysicsReplication(this)
918 Если (PhysicsReplication == nullptr)
920   Записывает в PhysicsReplication значение MakeUnique<FPhysicsReplication>(this)
924 Возвращает PhysicsReplication.Get()
```

<a id="sym-1344845"></a>

## FPhysScene_Chaos::GetPhysicsReplicationLOD

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 927 · function

```
IPhysicsReplicationLOD * FPhysScene_Chaos::GetPhysicsReplicationLOD()
```

Возвращает результат PhysicsReplicationLOD.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 927–930

```
929 Возвращает PhysicsReplicationLOD.Get()
```

<a id="sym-1344846"></a>

## FPhysScene_Chaos::CreatePhysicsReplicationLOD

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 932 · function

```
IPhysicsReplicationLOD * FPhysScene_Chaos::CreatePhysicsReplicationLOD()
```

AST · строки 932–948

```
934 Записывает в PhysicsReplicationLOD значение nullptr
935 Если (PhysicsReplicationFactory.IsValid())
937   Записывает в PhysicsReplicationLOD значение PhysicsReplicationFactory->CreatePhysicsReplicationLOD(this)
941 Если (PhysicsReplicationLOD == nullptr)
943   Записывает в PhysicsReplicationLOD значение MakeUnique<FPhysicsReplicationLOD>(this)
947 Возвращает PhysicsReplicationLOD.Get()
```

<a id="sym-1344847"></a>

## FPhysScene_Chaos::AddReferencedObjects

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 950 · function

```
void FPhysScene_Chaos::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 950–965

```
952 Вызывает Super::AddReferencedObjects(Collector)
953 Вызывает Collector.AddReferencedObject(ChaosEventRelay)
954 Ветка препроцессора — #if WITH_EDITOR
955   Вызывает UE_CHAOS_ASYNC_INITBODY_READSCOPELOCK(PhysicsProxyComponentMapsLock)
957   Перебор — for (TPair<IPhysicsProxyBase*, TWeakObjectPtr<UPrimitiveComponent>>& Pair : PhysicsProxyToComponentMap)
959     Если (TObjectPtr<UPrimitiveComponent> Component = Pair.Get<1>().Get())
961       Вызывает Collector.AddReferencedObject(Component)
```

<a id="sym-1344848"></a>

## FPhysScene_Chaos::GetOwningComponent

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 968 · function

```
UPrimitiveComponent * FPhysScene_Chaos::GetOwningComponent(const IPhysicsProxyBase * PhysicsProxy) const
```

AST · строки 968–980

```
970 Вызывает UE_CHAOS_ASYNC_INITBODY_READSCOPELOCK(PhysicsProxyComponentMapsLock)
971 Если (const TWeakObjectPtr<UPrimitiveComponent>* ComponentWeak = PhysicsProxyToComponentMap.Find(PhysicsProxy))
973   Объявляет — const TStrongObjectPtr<UPrimitiveComponent> StrongFoundComp = ComponentWeak->Pin();
974   Если (ensureAlwaysMsgf(StrongFoundComp.IsValid(), TEXT("GetOwningComponent found primitive component in map which has been garbage collected")))
976     Возвращает StrongFoundComp.Get()
979 Возвращает nullptr
```

<a id="sym-1344849"></a>

## FPhysScene_Chaos::GetBodyInstanceFromProxy

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 982 · function

```
FBodyInstance * FPhysScene_Chaos::GetBodyInstanceFromProxy(const IPhysicsProxyBase * PhysicsProxy) const
```

AST · строки 982–1002

```
984 Объявляет — FBodyInstance* BodyInstance = nullptr;
985 Если (PhysicsProxy)
987   Если (PhysicsProxy->GetType() == EPhysicsProxyType::SingleParticleProxy)
989     Объявляет — const Chaos::FRigidBodyHandle_External& RigidBodyHandle = static_cast<const Chaos::FSingleParticlePhysicsProxy*>(PhysicsProxy)->GetGameThreadAPI();
990     Записывает в BodyInstance значение ChaosInterface::GetUserData(*(static_cast<const Chaos::FSingleParticlePhysicsProxy*>(PhysicsProxy)->GetParticle_LowLevel()))
993   Если (BodyInstance == nullptr)
995     Если (UPrimitiveComponent* const OwningComponent = GetOwningComponent<UPrimitiveComponent>(PhysicsProxy))
997       Записывает в BodyInstance значение OwningComponent->GetBodyInstance()
1001 Возвращает BodyInstance
```

<a id="sym-1344850"></a>

## FPhysScene_Chaos::GetBodyInstanceFromProxyAndShape

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1004 · function

```
const FBodyInstance * FPhysScene_Chaos::GetBodyInstanceFromProxyAndShape(IPhysicsProxyBase * InProxy,int32 InShapeIndex) const
```

AST · строки 1004–1020

```
1006 Объявляет — const FBodyInstance* ProxyInstance = GetBodyInstanceFromProxy(InProxy);
1008 Если (ProxyInstance && InShapeIndex != INDEX_NONE)
1010   Объявляет — PhysicsInterfaceTypes::FInlineShapeArray ShapeHandles;
1011   Вызывает FPhysicsInterface::GetAllShapes_AssumedLocked(ProxyInstance->GetPhysicsActor(), ShapeHandles)
1013   Если (ShapeHandles.IsValidIndex(InShapeIndex))
1015     Записывает в ProxyInstance значение ProxyInstance->GetOriginalBodyInstance(ShapeHandles[InShapeIndex])
1019 Возвращает ProxyInstance
```

<a id="sym-1344851"></a>

## FPhysScene_Chaos::GetPendingCollisionForContactPair

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1022 · function

```
FCollisionNotifyInfo & FPhysScene_Chaos::GetPendingCollisionForContactPair(const void * P0,const void * P1,Chaos::FReal SolverTime,bool & bNewEntry)
```

Границы Ctags · строки 1022–1041

```
1024 Объявляет — const FUniqueContactPairKey Key = { P0, P1 };
1025 Цикл — for(TMultiMap<FUniqueContactPairKey, int32>::TConstKeyIterator It = ContactPairToPendingNotifyMap.CreateConstKeyIterator(Key); It; ++It)
1027   Объявляет — int32 ExistingIdx = It.Value();
1028   Если (FMath::IsNearlyEqual(PendingCollisionNotifies[ExistingIdx].SolverTime, SolverTime))
1031     Записывает в bNewEntry значение false
1032     Возвращает PendingCollisionNotifies[ExistingIdx]
1037 Записывает в bNewEntry значение true
1038 Объявляет — int32 NewIdx = PendingCollisionNotifies.AddZeroed();
1039 Вызывает ContactPairToPendingNotifyMap.Add(Key, NewIdx)
1040 Возвращает PendingCollisionNotifies[NewIdx]
```

<a id="sym-1344852"></a>

## FPhysScene_Chaos::HandleEachCollisionEvent

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1043 · function

```
void FPhysScene_Chaos::HandleEachCollisionEvent(const TArray<int32> & CollisionIndices,IPhysicsProxyBase * PhysicsProxy0,UPrimitiveComponent * const Comp0,Chaos::FCollisionDataArray const & CollisionData,Chaos::FReal MinDeltaVelocityThreshold)
```

AST · строки 1043–1131

```
1045 Перебор — for (int32 EncodedCollisionIdx : CollisionIndices)
1047   Объявляет — bool bSwapOrder;
1048   Объявляет — int32 CollisionIdx = Chaos::FEventManager::DecodeCollisionIndex(EncodedCollisionIdx, bSwapOrder);
1050   Объявляет — Chaos::FCollidingData const& CollisionDataItem = CollisionData[CollisionIdx];
1051   Объявляет — IPhysicsProxyBase* const PhysicsProxy1 = bSwapOrder ? CollisionDataItem.Proxy1 : CollisionDataItem.Proxy2;
1053   Если (PhysicsProxy1 == nullptr)
1055     Переходит к следующей итерации — continue;
1058   Объявляет — UPrimitiveComponent* const Comp1 = GetOwningComponent<UPrimitiveComponent>(PhysicsProxy1);
1059   Если (Comp1 == nullptr)
1061     Переходит к следующей итерации — continue;
1064   Объявляет — bool bNewEntry = false;
1065   Объявляет — FCollisionNotifyInfo& NotifyInfo = GetPendingCollisionForContactPair(PhysicsProxy0, PhysicsProxy1, CollisionDataItem.SolverTime, bNewEntry);
1068   Объявляет — const FVector NormalImpulse = FVector::DotProduct(CollisionDataItem.AccumulatedImpulse, CollisionDataItem.Normal) * CollisionDataItem.Normal;
1069   Объявляет — const FVector FrictionImpulse = FVector(CollisionDataItem.AccumulatedImpulse) - NormalImpulse;
1070   Обновляет NotifyInfo.RigidCollisionData.TotalNormalImpulse операцией += с NormalImpulse
1071   Обновляет NotifyInfo.RigidCollisionData.TotalFrictionImpulse операцией += с FrictionImpulse
1074   Объявляет — const FVector& DeltaVelocity1 = bSwapOrder ? CollisionDataItem.DeltaVelocity2 : CollisionDataItem.DeltaVelocity1;
1077   Объявляет — const FVector& DeltaVelocity2 = bSwapOrder ? CollisionDataItem.DeltaVelocity1 : CollisionDataItem.DeltaVelocity2;
1082   Объявляет — FRigidBodyContactInfo& NewContact = NotifyInfo.RigidCollisionData.ContactInfos.AddZeroed_GetRef();
1083   Записывает в NewContact.ContactNormal значение CollisionDataItem.Normal
1084   Записывает в NewContact.ContactPosition значение CollisionDataItem.Location
1085   Записывает в NewContact.ContactPenetration значение CollisionDataItem.PenetrationDepth
1086   Записывает в NewContact.bContactProbe значение CollisionDataItem.bProbe
1087   Записывает в NotifyInfo.RigidCollisionData.bIsVelocityDeltaUnderThreshold значение DeltaVelocity1.IsNearlyZero(MinDeltaVelocityThreshold) && DeltaVelocity2.IsNearlyZero(MinDeltaVelocityThreshold)
1091   Объявляет — const Chaos::FChaosPhysicsMaterial* InternalMat1 = CollisionDataItem.Mat1.Get();
1092   Объявляет — const Chaos::FChaosPhysicsMaterial* InternalMat2 = CollisionDataItem.Mat2.Get();
1094   Записывает в NewContact.PhysMaterial[0] значение InternalMat1 ? FPhysicsUserData::Get<UPhysicalMaterial>(InternalMat1->UserData) : nullptr
1095   Записывает в NewContact.PhysMaterial[1] значение InternalMat2 ? FPhysicsUserData::Get<UPhysicalMaterial>(InternalMat2->UserData) : nullptr
1097   Если (bSwapOrder)
1099     Вызывает NewContact.SwapOrder()
1102   Если (bNewEntry)
1105     Записывает в NotifyInfo.bCallEvent0 значение true
1108     Записывает в NotifyInfo.SolverTime значение CollisionDataItem.SolverTime
1110     Объявляет — const int32 ShapeIdx0 = bSwapOrder ? CollisionDataItem.ShapeIndex2 : CollisionDataItem.ShapeIndex1;
1111     Объявляет — const int32 ShapeIdx1 = bSwapOrder ? CollisionDataItem.ShapeIndex1 : CollisionDataItem.ShapeIndex2;
1113     Вызывает NotifyInfo.Info0.SetFrom(GetBodyInstanceFromProxyAndShape(PhysicsProxy0, ShapeIdx0), DeltaVelocity1)
1114     Вызывает NotifyInfo.Info1.SetFrom(GetBodyInstanceFromProxyAndShape(PhysicsProxy1, ShapeIdx1), DeltaVelocity2)
1117     Если (NotifyInfo.Info0.Component == nullptr)
1119       Записывает в NotifyInfo.Info0.Component значение Comp0
1120       Вызывает check(Comp0)
1121       Записывает в NotifyInfo.Info0.Actor значение Comp0->GetOwner()
1123     Если (NotifyInfo.Info1.Component == nullptr)
1125       Записывает в NotifyInfo.Info1.Component значение Comp1
1126       Вызывает check(Comp1)
1127       Записывает в NotifyInfo.Info1.Actor значение Comp1->GetOwner()
```

<a id="sym-1344853"></a>

## FPhysScene_Chaos::HandleCollisionEvents

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1133 · function

```
void FPhysScene_Chaos::HandleCollisionEvents(const Chaos::FCollisionEventData & Event)
```

AST · строки 1133–1193

```
1135 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_HandleCollisionEvents)
1136 Вызывает ContactPairToPendingNotifyMap.Reset()
1138 Объявляет — TMap<IPhysicsProxyBase*, TArray<int32>> const& PhysicsProxyToCollisionIndicesMap = Event.PhysicsProxyToCollisionIndices.PhysicsProxyToIndicesMap;
1139 Объявляет — Chaos::FCollisionDataArray const& CollisionData = Event.CollisionData.AllCollisionsArray;
1140 Объявляет — const Chaos::FReal MinDeltaVelocityThreshold = UPhysicsSettings::Get()->MinDeltaVelocityForHitEvents;
1141 Объявляет — int32 NumCollisions = CollisionData.Num();
1143 Если (NumCollisions > 0 && LastEventDispatchTime < Event.CollisionData.TimeCreated)
1145   Записывает в LastEventDispatchTime значение Event.CollisionData.TimeCreated
1147   Вызывает UE_CHAOS_ASYNC_INITBODY_READSCOPELOCK(CollisionEventRegistrationsLock)
1149   Если (PhysicsProxyToCollisionIndicesMap.Num() <= CollisionEventRegistrations.Num())
1151     Перебор — for (const TPair<IPhysicsProxyBase*, TArray<int32>>& Pair : PhysicsProxyToCollisionIndicesMap)
1153       Объявляет — IPhysicsProxyBase* PhysicsProxy0 = Pair.Key;
1154       Объявляет — const TArray<int32>& CollisionIndices = Pair.Value;
1156       Объявляет — UPrimitiveComponent* Comp0 = GetOwningComponent<UPrimitiveComponent>(PhysicsProxy0);
1158       Если (Comp0 != nullptr && CollisionEventRegistrations.Contains(Comp0))
1160         Вызывает HandleEachCollisionEvent(CollisionIndices, PhysicsProxy0, Comp0, CollisionData, MinDeltaVelocityThreshold)
1164   Иначе
1169     Перебор — for (UPrimitiveComponent* const Comp0 : CollisionEventRegistrations)
1171       Объявляет — const TArray<IPhysicsProxyBase*>* PhysicsProxyArray = GetOwnedPhysicsProxies(Comp0);
1173       Если (PhysicsProxyArray)
1175         Перебор — for (IPhysicsProxyBase* PhysicsProxy0 : *PhysicsProxyArray)
1177           Объявляет — TArray<int32> const* const CollisionIndices = PhysicsProxyToCollisionIndicesMap.Find(PhysicsProxy0);
1178           Если (CollisionIndices)
1180             Вызывает HandleEachCollisionEvent(*CollisionIndices, PhysicsProxy0, Comp0, CollisionData, MinDeltaVelocityThreshold)
1189 Вызывает DispatchPendingCollisionNotifies()
1191 Вызывает HandleGlobalCollisionEvent(CollisionData)
```

<a id="sym-1344854"></a>

## FPhysScene_Chaos::DispatchPendingCollisionNotifies

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1195 · function

```
void FPhysScene_Chaos::DispatchPendingCollisionNotifies()
```

AST · строки 1195–1219

```
1197 Объявляет — UWorld const* const OwningWorld = GetOwningWorld();
1200 Если (OwningWorld != nullptr && OwningWorld->PhysicsCollisionHandler != nullptr)
1202   Вызывает OwningWorld->PhysicsCollisionHandler->HandlePhysicsCollisions_AssumesLocked(PendingCollisionNotifies)
1206 Перебор — for (FCollisionNotifyInfo& NotifyInfo : PendingCollisionNotifies)
1208   Если (NotifyInfo.bCallEvent0)
1210     Если (AActor* Actor = NotifyInfo.Info0.Actor.Get())
1212       Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_DispatchPhysicsCollisionHit)
1213       Вызывает SCOPE_CYCLE_UOBJECT(NotifyActor, Actor)
1214       Вызывает Actor->DispatchPhysicsCollisionHit(NotifyInfo.Info0, NotifyInfo.Info1, NotifyInfo.RigidCollisionData)
1218 Вызывает PendingCollisionNotifies.Reset()
```

<a id="sym-1344855"></a>

## FPhysScene_Chaos::HandleGlobalCollisionEvent

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1221 · function

```
void FPhysScene_Chaos::HandleGlobalCollisionEvent(Chaos::FCollisionDataArray const & CollisionData)
```

AST · строки 1221–1292

```
1223 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_HandleGlobalCollisionEvents)
1224 Объявляет — TArray<FCollisionChaosEvent> CollisionEvents;
1225 Вызывает CollisionEvents.Reserve(CollisionData.Num())
1229 Перебор — for (const Chaos::FCollidingData& CollisionItem : CollisionData)
1231   Объявляет — UPrimitiveComponent* BodyPrimitive1 = GetOwningComponent<UPrimitiveComponent>(CollisionItem.Proxy1);
1232   Объявляет — UPrimitiveComponent* BodyPrimitive2 = GetOwningComponent<UPrimitiveComponent>(CollisionItem.Proxy2);
1234   Если (GlobalCollisionEventRegistrations.Contains(BodyPrimitive1) || GlobalCollisionEventRegistrations.Contains(BodyPrimitive2))
1236     Объявляет — FCollisionChaosEvent& CollisionEvent = CollisionEvents.Emplace_GetRef(CollisionItem);
1237     Записывает в CollisionEvent.Body1.Component значение BodyPrimitive1
1238     Записывает в CollisionEvent.Body2.Component значение BodyPrimitive2
1240     Объявляет — const Chaos::FChaosPhysicsMaterial* InternalMat1 = CollisionItem.Mat1.Get();
1241     Объявляет — const Chaos::FChaosPhysicsMaterial* InternalMat2 = CollisionItem.Mat2.Get();
1242     Записывает в CollisionEvent.Body1.PhysMaterial значение InternalMat1 ? FPhysicsUserData::Get<UPhysicalMaterial>(InternalMat1->UserData) : nullptr
1243     Записывает в CollisionEvent.Body2.PhysMaterial значение InternalMat2 ? FPhysicsUserData::Get<UPhysicalMaterial>(InternalMat2->UserData) : nullptr
1245     Если (BodyPrimitive1 && CollisionItem.Proxy1)
1247       Объявляет — const FBodyInstance* BodyInst1 = GetBodyInstanceFromProxyAndShape(CollisionItem.Proxy1, CollisionItem.ShapeIndex1);
1248       Если (BodyInst1 != nullptr)
1250         Записывает в CollisionEvent.Body1.BodyIndex значение BodyInst1->InstanceBodyIndex
1251         Если (UBodySetupCore* BodySetup1 = BodyInst1->BodySetup.Get())
1253           Записывает в CollisionEvent.Body1.BoneName значение BodySetup1->BoneName
1255         Иначе
1257           Записывает в CollisionEvent.Body1.BoneName значение NAME_None
1260       Иначе
1260         Если (CollisionItem.Proxy1->GetType() == EPhysicsProxyType::ClusterUnionProxy)
1262           Записывает в CollisionEvent.Body1.BodyIndex значение CollisionItem.ShapeIndex1
1266     Если (BodyPrimitive2 && CollisionItem.Proxy2)
1268       Объявляет — const FBodyInstance* BodyInst2 = GetBodyInstanceFromProxyAndShape(CollisionItem.Proxy2, CollisionItem.ShapeIndex2);
1269       Если (BodyInst2 != nullptr)
1271         Записывает в CollisionEvent.Body2.BodyIndex значение BodyInst2->InstanceBodyIndex
1272         Если (UBodySetupCore* BodySetup2 = BodyInst2->BodySetup.Get())
1274           Записывает в CollisionEvent.Body2.BoneName значение BodySetup2->BoneName
1276         Иначе
1278           Записывает в CollisionEvent.Body2.BoneName значение NAME_None
1281       Иначе
1281         Если (CollisionItem.Proxy2->GetType() == EPhysicsProxyType::ClusterUnionProxy)
1283           Записывает в CollisionEvent.Body2.BodyIndex значение CollisionItem.ShapeIndex2
1288 Если (CollisionEvents.Num() > 0)
1290   Вызывает ChaosEventRelay->DispatchPhysicsCollisionEvents(CollisionEvents)
```

<a id="sym-1344856"></a>

## FPhysScene_Chaos::HandleBreakingEvents

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1294 · function

```
void FPhysScene_Chaos::HandleBreakingEvents(const Chaos::FBreakingEventData & Event)
```

AST · строки 1294–1317

```
1296 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_HandleGlobalBreakingEvents)
1298 Если (Event.BreakingData.bHasGlobalEvent && LastBreakEventDispatchTime < Event.BreakingData.TimeCreated)
1300   Записывает в LastBreakEventDispatchTime значение Event.BreakingData.TimeCreated
1301   Объявляет — Chaos::FBreakingDataArray const& BreakingDataArray = Event.BreakingData.AllBreakingsArray;
1302   Объявляет — TArray<FChaosBreakEvent> PendingBreakEvents;
1303   Перебор — for (const Chaos::FBreakingData& BreakingData: BreakingDataArray)
1305     Если ((BreakingData.EmitterFlag & Chaos::EventEmitterFlag::GlobalDispatcher) && BreakingData.Proxy)
1307       Объявляет — UPrimitiveComponent* Comp = GetOwningComponent<UPrimitiveComponent>(BreakingData.Proxy);
1308       Объявляет — FChaosBreakEvent& BreakEvent = PendingBreakEvents.Emplace_GetRef(BreakingData);
1309       Записывает в BreakEvent.Component значение Comp
1312   Если (PendingBreakEvents.Num() > 0)
1314     Вызывает ChaosEventRelay->DispatchPhysicsBreakEvents(PendingBreakEvents)
```

<a id="sym-1344857"></a>

## FPhysScene_Chaos::HandleRemovalEvents

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1319 · function

```
void FPhysScene_Chaos::HandleRemovalEvents(const Chaos::FRemovalEventData & Event)
```

AST · строки 1319–1348

```
1321 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_HandleGlobalRemovalEvents)
1323 Объявляет — const float RemovalDataTimestamp = Event.RemovalData.TimeCreated;
1324 Если (RemovalDataTimestamp > LastRemovalEventDispatchTime)
1326   Записывает в LastRemovalEventDispatchTime значение RemovalDataTimestamp
1327   Объявляет — TArray<FChaosRemovalEvent> PendingRemovalEvents;
1328   Объявляет — Chaos::FRemovalDataArray const& RemovalData = Event.RemovalData.AllRemovalArray;
1329   Перебор — for (Chaos::FRemovalData const& RemovalDataItem : RemovalData)
1331     Если (RemovalDataItem.Proxy)
1333       Объявляет — UPrimitiveComponent* Comp = GetOwningComponent<UPrimitiveComponent>(RemovalDataItem.Proxy);
1334       Если (GlobalRemovalEventRegistrations.Contains(Comp))
1336         Объявляет — FChaosRemovalEvent& RemovalEvent = PendingRemovalEvents.AddZeroed_GetRef();
1337         Записывает в RemovalEvent.Component значение Comp
1338         Записывает в RemovalEvent.Location значение RemovalDataItem.Location
1339         Записывает в RemovalEvent.Mass значение RemovalDataItem.Mass
1343   Если (PendingRemovalEvents.Num() > 0)
1345     Вызывает ChaosEventRelay->DispatchPhysicsRemovalEvents(PendingRemovalEvents)
```

<a id="sym-1344858"></a>

## FPhysScene_Chaos::HandleCrumblingEvents

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1350 · function

```
void FPhysScene_Chaos::HandleCrumblingEvents(const Chaos::FCrumblingEventData & Event)
```

AST · строки 1350–1379

```
1352 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_HandleGlobalCrumblingEvents)
1354 Объявляет — const float CrumblingDataTimestamp = Event.CrumblingData.TimeCreated;
1355 Если (Event.CrumblingData.bHasGlobalEvent && CrumblingDataTimestamp > LastCrumblingEventDispatchTime)
1357   Записывает в LastCrumblingEventDispatchTime значение CrumblingDataTimestamp
1358   Объявляет — TArray<FChaosCrumblingEvent> PendingCrumblingEvent;
1359   Перебор — for (const Chaos::FCrumblingData& CrumblingDataItem : Event.CrumblingData.AllCrumblingsArray)
1361     Если ((CrumblingDataItem.EmitterFlag & Chaos::EventEmitterFlag::GlobalDispatcher) && CrumblingDataItem.Proxy)
1363       Объявляет — FChaosCrumblingEvent& CrumblingEvent = PendingCrumblingEvent.AddZeroed_GetRef();
1364       Записывает в CrumblingEvent.Component значение GetOwningComponent<UPrimitiveComponent>(CrumblingDataItem.Proxy)
1365       Записывает в CrumblingEvent.Location значение CrumblingDataItem.Location
1366       Записывает в CrumblingEvent.Orientation значение CrumblingDataItem.Orientation
1367       Записывает в CrumblingEvent.LinearVelocity значение CrumblingDataItem.LinearVelocity
1368       Записывает в CrumblingEvent.AngularVelocity значение CrumblingDataItem.AngularVelocity
1369       Записывает в CrumblingEvent.Mass значение static_cast<float>(CrumblingDataItem.Mass)
1370       Записывает в CrumblingEvent.LocalBounds значение FBox(CrumblingDataItem.LocalBounds.Min(), CrumblingDataItem.LocalBounds.Max())
1371       Записывает в CrumblingEvent.Children значение CrumblingDataItem.Children
1374   Если (PendingCrumblingEvent.Num() > 0)
1376     Вызывает ChaosEventRelay->DispatchPhysicsCrumblingEvents(PendingCrumblingEvent)
```

<a id="sym-1344859"></a>

## FPhysScene_Chaos::HandleTrailingEvents

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1381 · function

```
void FPhysScene_Chaos::HandleTrailingEvents(const Chaos::FTrailingEventData & Event)
```

AST · строки 1381–1410

```
1383 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_HandleGlobalTrailingEvents)
1385 Объявляет — const float TrailingDataTimestamp = Event.TrailingData.TimeCreated;
1386 Если (Event.TrailingData.bHasGlobalEvent && TrailingDataTimestamp > LastTrailingEventDispatchTime)
1388   Записывает в LastTrailingEventDispatchTime значение TrailingDataTimestamp
1389   Объявляет — TArray<FChaosTrailingEvent> PendingTrailingEvent;
1390   Перебор — for (const Chaos::FTrailingData& TrailingDataItem : Event.TrailingData.AllTrailingsArray)
1392     Если ((TrailingDataItem.EmitterFlag & Chaos::EventEmitterFlag::GlobalDispatcher) && TrailingDataItem.Proxy)
1394       Объявляет — FChaosTrailingEvent& TrailingEvent = PendingTrailingEvent.AddZeroed_GetRef();
1395       Записывает в TrailingEvent.Component значение GetOwningComponent<UPrimitiveComponent>(TrailingDataItem.Proxy)
1396       Записывает в TrailingEvent.Location значение TrailingDataItem.Location
1397       Записывает в TrailingEvent.Orientation значение TrailingDataItem.Orientation
1398       Записывает в TrailingEvent.LinearVelocity значение TrailingDataItem.Velocity
1399       Записывает в TrailingEvent.AngularVelocity значение TrailingDataItem.AngularVelocity
1400       Записывает в TrailingEvent.Mass значение static_cast<float>(TrailingDataItem.Mass)
1401       Записывает в TrailingEvent.LocalBounds значение FBox(TrailingDataItem.BoundingBox.Min(), TrailingDataItem.BoundingBox.Max())
1402       Записывает в TrailingEvent.Index значение TrailingDataItem.TransformGroupIndex
1405   Если (PendingTrailingEvent.Num() > 0)
1407     Вызывает ChaosEventRelay->DispatchPhysicsTrailingEvents(PendingTrailingEvent)
```

<a id="sym-1344860"></a>

## FPhysScene_Chaos::OnUpdateWorldPause

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1414 · function

```
void FPhysScene_Chaos::OnUpdateWorldPause()
```

AST · строки 1414–1451

```
1417 Объявляет — bool bIsPaused = false;
1418 Объявляет — const AActor* const Actor = GetSolverActor();
1419 Если (Actor)
1421   Объявляет — const UWorld* World = Actor->GetWorld();
1422   Если (World)
1428     Объявляет — const AWorldSettings* const Info = World->GetWorldSettings(/*bCheckStreamingPersistent=*/false, /*bChecked=*/false);
1429     Записывает в bIsPaused значение ((Info && Info->GetPauserPlayerState() && World->TimeSeconds >= World->PauseDelay) || (World->bRequestedBlockOnAsyncLoading && World->GetNetMode() == NM_Client) || (World && GEngine->ShouldCommitPendingMapChange(World)))
1435 Ветка препроцессора — #if TODO_REIMPLEMENT_SOLVER_PAUSING
1436   Если (bIsWorldPaused != bIsPaused)
1438     Записывает в bIsWorldPaused значение bIsPaused
1440     Объявляет — Chaos::IDispatcher* const PhysDispatcher = ChaosModule->GetDispatcher();
1441     Если (PhysDispatcher)
1443       Вызывает UE_LOGF(LogFPhysScene_ChaosSolver, Verbose, "FPhysScene_Chaos::OnUpdateWorldPause() pause status changed for actor %ls, bIsPaused = %d", Actor ? *Actor->GetName() : TEXT("None"), bIsPaused)
1444       Вызывает PhysDispatcher->EnqueueCommandImmediate(SceneSolver, [bIsPaused](Chaos::FPhysicsSolver* Solver) { Solver->SetPaused(bIsPaused); })
```

<a id="sym-1344861"></a>

## FPhysScene_Chaos::OnUpdateWorldPause::__anone218fcbc0202

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1445 · function

```
FPhysScene_Chaos::OnUpdateWorldPause::__anone218fcbc0202(Chaos::FPhysicsSolver* Solver)
```

Лямбда AST · строки 1445–1447

```
1444 Захват лямбды — [bIsPaused]
1446 Вызывает Solver->SetPaused(bIsPaused)
```

<a id="sym-1344862"></a>

## FPhysScene_Chaos::AddToComponentMaps

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1454 · function

```
void FPhysScene_Chaos::AddToComponentMaps(UPrimitiveComponent * Component,IPhysicsProxyBase * InObject)
```

AST · строки 1454–1473

```
1456 Если (Component != nullptr && InObject != nullptr)
1458   Вызывает UE_CHAOS_ASYNC_INITBODY_WRITESCOPELOCK(PhysicsProxyComponentMapsLock)
1459   Вызывает PhysicsProxyToComponentMap.Add(InObject, ObjectPtrWrap(Component))
1461   Объявляет — TArray<IPhysicsProxyBase*>* ProxyArray = ComponentToPhysicsProxyMap.Find(Component);
1462   Если (ProxyArray == nullptr)
1464     Объявляет — TArray<IPhysicsProxyBase*> NewProxyArray;
1465     Вызывает NewProxyArray.Add(InObject)
1466     Вызывает ComponentToPhysicsProxyMap.Add(Component, NewProxyArray)
1468   Иначе
1470     Вызывает ProxyArray->Add(InObject)
```

<a id="sym-1344863"></a>

## FPhysScene_Chaos::FReplicationCacheData::FReplicationCacheData

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1477 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FPhysScene_Chaos::FReplicationCacheData::FReplicationCacheData(UPrimitiveComponent * InRootComponent,Chaos::FReal InAccessTime)
```

Границы Ctags · строки 1477–1481

```
1481 Пустое тело функции.
```

<a id="sym-1344864"></a>

## FPhysScene_Chaos::GetStateFromReplicationCache

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1484 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const FRigidBodyState * FPhysScene_Chaos::GetStateFromReplicationCache(UPrimitiveComponent * RootComponent,int & ServerFrame)
```

AST · строки 1484–1495

```
1487 Вызывает CreatePhysicsReplicationCache()
1489 Если (Chaos::FPhysicsObjectHandle PhysicsObject = RootComponent->GetPhysicsObjectByName(NAME_None))
1491   Возвращает GetStateFromReplicationCache(PhysicsObject, ServerFrame)
1493 Записывает в ServerFrame значение 0
1494 Возвращает nullptr
```

<a id="sym-1344865"></a>

## FPhysScene_Chaos::GetStateFromReplicationCache

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1497 · function

```
const FRigidBodyState * FPhysScene_Chaos::GetStateFromReplicationCache(Chaos::FPhysicsObjectHandle PhysicsObject,int & ServerFrame)
```

AST · строки 1497–1502

```
1500 Вызывает CreatePhysicsReplicationCache()
1501 Возвращает PhysicsReplicationCache->GetStateFromReplicationCache(PhysicsObject, ServerFrame)
```

<a id="sym-1344866"></a>

## FPhysScene_Chaos::RegisterForReplicationCache

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1504 · function

```
void FPhysScene_Chaos::RegisterForReplicationCache(UPrimitiveComponent * RootComponent)
```

AST · строки 1504–1510

```
1507 Вызывает CreatePhysicsReplicationCache()
1509 Вызывает PhysicsReplicationCache->RegisterForReplicationCache(RootComponent)
```

<a id="sym-1344867"></a>

## FPhysScene_Chaos::CreatePhysicsReplicationQuantization

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1512 · function

```
void FPhysScene_Chaos::CreatePhysicsReplicationQuantization()
```

AST · строки 1512–1518

```
1514 Если (!PhysicsReplicationQuantization)
1516   Записывает в PhysicsReplicationQuantization значение MakeUnique<FPhysicsReplicationQuantization>(this)
```

<a id="sym-1344868"></a>

## FPhysScene_Chaos::CreatePhysicsReplicationCache

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1520 · function

```
void FPhysScene_Chaos::CreatePhysicsReplicationCache()
```

AST · строки 1520–1531

```
1524 Вызывает CreatePhysicsReplicationQuantization()
1526 Если (!PhysicsReplicationCache)
1528   Записывает в PhysicsReplicationCache значение MakeUnique<FPhysicsReplicationCache>(this)
1530 Вызывает check(PhysicsReplicationCache)
```

<a id="sym-1344869"></a>

## FPhysScene_Chaos::RemoveFromComponentMaps

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1533 · function

```
void FPhysScene_Chaos::RemoveFromComponentMaps(IPhysicsProxyBase * InObject)
```

AST · строки 1533–1558

```
1535 Вызывает UE_CHAOS_ASYNC_INITBODY_WRITESCOPELOCK(PhysicsProxyComponentMapsLock)
1536 Объявляет — const TWeakObjectPtr<UPrimitiveComponent>* ComponentWeak = PhysicsProxyToComponentMap.Find(InObject);
1537 Если (ComponentWeak)
1541   Если (UPrimitiveComponent* ComponentKey = Cast<UPrimitiveComponent>(ComponentWeak->Pin(true).Get()))
1543     Вызывает PendingMigratedPhysicsStateByComponent.Remove(ComponentKey)
1545     Объявляет — TArray<IPhysicsProxyBase*>* ProxyArray = ComponentToPhysicsProxyMap.Find(ComponentKey);
1546     Если (ProxyArray)
1548       Вызывает ProxyArray->RemoveSingleSwap(InObject, EAllowShrinking::No)
1549       Если (ProxyArray->Num() == 0)
1551         Вызывает ComponentToPhysicsProxyMap.Remove(ComponentKey)
1557 Вызывает PhysicsProxyToComponentMap.Remove(InObject)
```

<a id="sym-1344870"></a>

## FPhysScene_Chaos::OnWorldBeginPlay

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1560 · function

```
void FPhysScene_Chaos::OnWorldBeginPlay()
```

AST · строки 1560–1588

```
1562 Объявляет — Chaos::FPhysicsSolver* Solver = GetSolver();
1564 Ветка препроцессора — #if WITH_EDITOR
1565   Объявляет — const UWorld* WorldPtr = GetOwningWorld();
1566   Объявляет — const TIndirectArray<FWorldContext>& WorldContexts = GEngine->GetWorldContexts();
1567   Перебор — for (const FWorldContext& Context : WorldContexts)
1569     Если (Context.WorldType == EWorldType::Editor)
1571       Объявляет — UWorld* World = Context.World();
1572       Если (World)
1574         Объявляет — auto PhysScene = World->GetPhysicsScene();
1575         Если (PhysScene)
1577           Объявляет — auto InnerSolver = PhysScene->GetSolver();
1578           Если (InnerSolver)
1580             Вызывает InnerSolver->SetIsPaused_External(true)
```

<a id="sym-1344871"></a>

## FPhysScene_Chaos::OnWorldEndPlay

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1590 · function

```
void FPhysScene_Chaos::OnWorldEndPlay()
```

AST · строки 1590–1630

```
1592 Объявляет — Chaos::FPhysicsSolver* Solver = GetSolver();
1594 Ветка препроцессора — #if WITH_EDITOR
1595   Объявляет — const UWorld* WorldPtr = GetOwningWorld();
1596   Объявляет — const TIndirectArray<FWorldContext>& WorldContexts = GEngine->GetWorldContexts();
1597   Перебор — for (const FWorldContext& Context : WorldContexts)
1599     Если (Context.WorldType == EWorldType::Editor)
1601       Объявляет — UWorld* World = Context.World();
1602       Если (World)
1604         Объявляет — auto PhysScene = World->GetPhysicsScene();
1605         Если (PhysScene)
1607           Объявляет — auto InnerSolver = PhysScene->GetSolver();
1608           Если (InnerSolver)
1610             Вызывает InnerSolver->SetIsPaused_External(false)
1619   Перебор — for(UObject* Obj : PieModifiedObjects)
1621     Вызывает Obj->Modify()
1624   Вызывает PieModifiedObjects.Reset()
1627 Вызывает UE_CHAOS_ASYNC_INITBODY_WRITESCOPELOCK(PhysicsProxyComponentMapsLock)
1628 Вызывает PhysicsProxyToComponentMap.Reset()
1629 Вызывает ComponentToPhysicsProxyMap.Reset()
```

<a id="sym-1344872"></a>

## FPhysScene_Chaos::AddAggregateToScene

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1632 · function

```
void FPhysScene_Chaos::AddAggregateToScene(const FPhysicsAggregateHandle & InAggregate)
```

AST · строки 1632–1635

```
1633 Пустое тело функции.
```

<a id="sym-1344873"></a>

## FPhysScene_Chaos::SetOwningWorld

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1637 · function

```
void FPhysScene_Chaos::SetOwningWorld(UWorld * InOwningWorld)
```

AST · строки 1637–1648

```
1639 Записывает в Owner значение InOwningWorld
1641 Ветка препроцессора — #if WITH_EDITOR
1642   Если (IsOwningWorldEditor())
1644     Вызывает GetSolver()->SetIsPaused_External(false)
```

<a id="sym-1344874"></a>

## FPhysScene_Chaos::GetOwningWorld

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1650 · function

```
UWorld * FPhysScene_Chaos::GetOwningWorld()
```

AST · строки 1650–1653

```
1652 Возвращает Cast<UWorld>(Owner)
```

<a id="sym-1344875"></a>

## FPhysScene_Chaos::GetOwningWorld

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1655 · function

```
const UWorld * FPhysScene_Chaos::GetOwningWorld() const
```

AST · строки 1655–1658

```
1657 Возвращает Cast<const UWorld>(Owner)
```

<a id="sym-1344876"></a>

## FPhysScene_Chaos::RemoveBodyInstanceFromPendingLists_AssumesLocked

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1660 · function

```
void FPhysScene_Chaos::RemoveBodyInstanceFromPendingLists_AssumesLocked(FBodyInstance * BodyInstance,int32 SceneType)
```

AST · строки 1660–1663

```
1661 Пустое тело функции.
```

<a id="sym-1344877"></a>

## FPhysScene_Chaos::AddCustomPhysics_AssumesLocked

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1665 · function

```
void FPhysScene_Chaos::AddCustomPhysics_AssumesLocked(FBodyInstance * BodyInstance,FCalculateCustomPhysics & CalculateCustomPhysics)
```

Передаёт управление CalculateCustomPhysics.ExecuteIfBound с аргументами MDeltaTime, BodyInstance. Сам вызов записан как отдельная инструкция.

AST · строки 1665–1668

```
1667 Вызывает CalculateCustomPhysics.ExecuteIfBound(MDeltaTime, BodyInstance)
```

<a id="sym-1344878"></a>

## FPhysScene_Chaos::AddForce_AssumesLocked

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1670 · function

```
void FPhysScene_Chaos::AddForce_AssumesLocked(FBodyInstance * BodyInstance,const FVector & Force,bool bAllowSubstepping,bool bAccelChange)
```

AST · строки 1670–1673

```
1672 Вызывает FPhysicsInterface::AddForce_AssumesLocked(BodyInstance->GetPhysicsActor(), Force, bAllowSubstepping, bAccelChange)
```

<a id="sym-1344879"></a>

## FPhysScene_Chaos::AddForceAtPosition_AssumesLocked

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1675 · function

```
void FPhysScene_Chaos::AddForceAtPosition_AssumesLocked(FBodyInstance * BodyInstance,const FVector & Force,const FVector & Position,bool bAllowSubstepping,bool bIsLocalForce)
```

AST · строки 1675–1678

```
1677 Вызывает FPhysicsInterface::AddForceAtPosition_AssumesLocked(BodyInstance->GetPhysicsActor(), Force, Position, bAllowSubstepping, bIsLocalForce)
```

<a id="sym-1344880"></a>

## FPhysScene_Chaos::AddRadialForceToBody_AssumesLocked

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1680 · function

```
void FPhysScene_Chaos::AddRadialForceToBody_AssumesLocked(FBodyInstance * BodyInstance,const FVector & Origin,const float Radius,const float Strength,const uint8 Falloff,bool bAccelChange,bool bAllowSubstepping)
```

AST · строки 1680–1683

```
1682 Вызывает FPhysicsInterface::AddRadialForce_AssumesLocked(BodyInstance->GetPhysicsActor(), Origin, Radius, Strength, Falloff, bAccelChange, bAllowSubstepping)
```

<a id="sym-1344881"></a>

## FPhysScene_Chaos::ClearForces_AssumesLocked

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1685 · function

```
void FPhysScene_Chaos::ClearForces_AssumesLocked(FBodyInstance * BodyInstance,bool bAllowSubstepping)
```

AST · строки 1685–1692

```
1687 Объявляет — FPhysicsActorHandle Handle = BodyInstance->GetPhysicsActor();
1688 Если (ensure(FPhysicsInterface::IsValid(Handle)))
1690   Вызывает Handle->GetGameThreadAPI().ClearForces()
```

<a id="sym-1344882"></a>

## FPhysScene_Chaos::AddTorque_AssumesLocked

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1694 · function

```
void FPhysScene_Chaos::AddTorque_AssumesLocked(FBodyInstance * BodyInstance,const FVector & Torque,bool bAllowSubstepping,bool bAccelChange)
```

AST · строки 1694–1697

```
1696 Вызывает FPhysicsInterface::AddTorque_AssumesLocked(BodyInstance->GetPhysicsActor(), Torque, bAllowSubstepping, bAccelChange)
```

<a id="sym-1344883"></a>

## FPhysScene_Chaos::ClearTorques_AssumesLocked

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1699 · function

```
void FPhysScene_Chaos::ClearTorques_AssumesLocked(FBodyInstance * BodyInstance,bool bAllowSubstepping)
```

AST · строки 1699–1706

```
1701 Объявляет — FPhysicsActorHandle Handle = BodyInstance->GetPhysicsActor();
1702 Если (ensure(FPhysicsInterface::IsValid(Handle)))
1704   Вызывает Handle->GetGameThreadAPI().ClearTorques()
```

<a id="sym-1344884"></a>

## FPhysScene_Chaos::SetKinematicTarget_AssumesLocked

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1708 · function

```
void FPhysScene_Chaos::SetKinematicTarget_AssumesLocked(FBodyInstance * BodyInstance,const FTransform & TargetTM,bool bAllowSubstepping)
```

AST · строки 1708–1713

```
1712 Вызывает FPhysicsInterface::SetKinematicTarget_AssumesLocked(BodyInstance->GetPhysicsActor(), TargetTM)
```

<a id="sym-1344885"></a>

## FPhysScene_Chaos::GetKinematicTarget_AssumesLocked

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1715 · function

```
bool FPhysScene_Chaos::GetKinematicTarget_AssumesLocked(const FBodyInstance * BodyInstance,FTransform & OutTM) const
```

AST · строки 1715–1719

```
1717 Записывает в OutTM значение FPhysicsInterface::GetKinematicTarget_AssumesLocked(BodyInstance->GetPhysicsActor())
1718 Возвращает true
```

<a id="sym-1344886"></a>

## FPhysScene_Chaos::MarkForPreSimKinematicUpdate

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1722 · function

```
bool FPhysScene_Chaos::MarkForPreSimKinematicUpdate(USkeletalMeshComponent * InSkelComp,ETeleportType InTeleport,bool bNeedsSkinning)
```

AST · строки 1722–1765

```
1724 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1725   Объявляет — const bool bDeferredUpdate = CVar_ChaosUpdateKinematicsOnDeferredSkelMeshes.GetValueOnGameThread() != 0;
1726   Если (!bDeferredUpdate)
1728     Возвращает false
1733 Если (IsValid(InSkelComp))
1736   Если (InSkelComp->DeferredKinematicUpdateIndex != INDEX_NONE)
1738     Объявляет — FDeferredKinematicUpdateInfo& Info = DeferredKinematicUpdateSkelMeshes[InSkelComp->DeferredKinematicUpdateIndex].Value;
1741     Если (Info.TeleportType == ETeleportType::None && InTeleport == ETeleportType::TeleportPhysics)
1743       Записывает в Info.TeleportType значение ETeleportType::TeleportPhysics
1747     Если (bNeedsSkinning)
1749       Записывает в Info.bNeedsSkinning значение true
1753   Иначе
1756     Объявляет — FDeferredKinematicUpdateInfo Info;
1757     Записывает в Info.TeleportType значение InTeleport
1758     Записывает в Info.bNeedsSkinning значение bNeedsSkinning
1759     Записывает в InSkelComp->DeferredKinematicUpdateIndex значение DeferredKinematicUpdateSkelMeshes.Num()
1760     Вызывает DeferredKinematicUpdateSkelMeshes.Emplace(InSkelComp, Info)
1764 Возвращает true
```

<a id="sym-1344887"></a>

## FPhysScene_Chaos::ClearPreSimKinematicUpdate

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1767 · function

```
void FPhysScene_Chaos::ClearPreSimKinematicUpdate(USkeletalMeshComponent * InSkelComp)
```

AST · строки 1767–1782

```
1769 Если (InSkelComp != nullptr)
1771   Объявляет — const int32 DeferredKinematicUpdateIndex = InSkelComp->DeferredKinematicUpdateIndex;
1772   Если (DeferredKinematicUpdateIndex != INDEX_NONE)
1774     Если (USkeletalMeshComponent* SkelComp = DeferredKinematicUpdateSkelMeshes.Last().Key.Get())
1776       Записывает в SkelComp->DeferredKinematicUpdateIndex значение DeferredKinematicUpdateIndex
1778     Вызывает DeferredKinematicUpdateSkelMeshes.RemoveAtSwap(InSkelComp->DeferredKinematicUpdateIndex)
1779     Записывает в InSkelComp->DeferredKinematicUpdateIndex значение INDEX_NONE
```

<a id="sym-1344888"></a>

## GatherActorsAndTransforms

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1788 · function

```
void GatherActorsAndTransforms(USkeletalMeshComponent * SkelComp,const TArray<FTransform> & InComponentSpaceTransforms,ETeleportType Teleport,bool bNeedsSkinning,T_ACTORCONTAINER & KinematicUpdateActors,T_TRANSFORMCONTAINER & KinematicUpdateTransforms,T_ACTORCONTAINER & TeleportActors,T_TRANSFORMCONTAINER & TeleportTransforms)
```

AST · строки 1788–1837

```
1798 Объявляет — bool bTeleport = Teleport == ETeleportType::TeleportPhysics;
1799 Объявляет — const UPhysicsAsset* PhysicsAsset = SkelComp->GetPhysicsAsset();
1800 Объявляет — const FTransform& CurrentLocalToWorld = SkelComp->GetComponentTransform();
1801 Объявляет — const int32 NumBodies = SkelComp->Bodies.Num();
1802 Цикл — for (int32 i = 0; i < NumBodies; i++)
1804   Объявляет — FBodyInstance* BodyInst = SkelComp->Bodies[i];
1805   Объявляет — FPhysicsActorHandle ActorHandle = BodyInst->GetPhysicsActor();
1806   Если (bTeleport || !BodyInst->IsInstanceSimulatingPhysics())
1808     Объявляет — const int32 BoneIndex = BodyInst->InstanceBoneIndex;
1809     Если (BoneIndex != INDEX_NONE)
1811       Объявляет — const FTransform BoneTransform = InComponentSpaceTransforms[BoneIndex] * CurrentLocalToWorld;
1812       Если (!bTeleport)
1814         Вызывает KinematicUpdateActors.Add(ActorHandle)
1815         Вызывает KinematicUpdateTransforms.Add(BoneTransform)
1817       Иначе
1819         Вызывает TeleportActors.Add(ActorHandle)
1820         Вызывает TeleportTransforms.Add(BoneTransform)
1822       Если (!PhysicsAsset->SkeletalBodySetups[i]->bSkipScaleFromAnimation)
1824         Объявляет — const FVector& MeshScale3D = CurrentLocalToWorld.GetScale3D();
1825         Если (MeshScale3D.IsUniform())
1827           Вызывает BodyInst->UpdateBodyScale(BoneTransform.GetScale3D())
1829         Иначе
1831           Вызывает BodyInst->UpdateBodyScale(MeshScale3D)
```

<a id="sym-1344889"></a>

## ProcessTeleportActors

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1840 · function

```
void ProcessTeleportActors(FPhysScene_Chaos & Scene,const TArrayView<FPhysicsActorHandle> & ActorHandles,const TArrayView<FTransform> & Transforms)
```

AST · строки 1840–1857

```
1842 Объявляет — int32 NumActors = ActorHandles.Num();
1843 Если (NumActors > 0)
1845   Цикл — for (int32 ActorIndex = 0; ActorIndex < NumActors; ++ActorIndex)
1847     Объявляет — const FPhysicsActorHandle& ActorHandle = ActorHandles[ActorIndex];
1848     Объявляет — Chaos::FRigidBodyHandle_External& Body_External = ActorHandle->GetGameThreadAPI();
1849     Объявляет — const FTransform& ActorTransform = Transforms[ActorIndex];
1850     Вызывает Body_External.SetX(ActorTransform.GetLocation(), false)
1851     Вызывает Body_External.SetR(ActorTransform.GetRotation())
1852     Вызывает Body_External.UpdateShapeBounds()
1855   Вызывает Scene.UpdateActorsInAccelerationStructure(ActorHandles)
```

<a id="sym-1344890"></a>

## ProcessKinematicTargetActors

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1860 · function

```
void ProcessKinematicTargetActors(FPhysScene_Chaos & Scene,const TArrayView<FPhysicsActorHandle> & ActorHandles,const TArrayView<FTransform> & Transforms)
```

Передаёт управление ProcessTeleportActors с аргументами Scene, ActorHandles, Transforms. Сам вызов записан как отдельная инструкция.

AST · строки 1860–1864

```
1863 Вызывает ProcessTeleportActors(Scene, ActorHandles, Transforms)
```

<a id="sym-1344891"></a>

## FPhysScene_Chaos::DeferPhysicsStateCreation

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1866 · function

```
void FPhysScene_Chaos::DeferPhysicsStateCreation(UPrimitiveComponent * Component)
```

AST · строки 1866–1877

```
1868 Если (Component)
1870   Объявляет — UBodySetup* Setup = Component->GetBodySetup();
1871   Если (Setup)
1873     Вызывает DeferredCreatePhysicsStateComponents.Add(Component)
1874     Записывает в Component->DeferredCreatePhysicsStateScene значение this
```

<a id="sym-1344892"></a>

## FPhysScene_Chaos::RemoveDeferredPhysicsStateCreation

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1879 · function

```
void FPhysScene_Chaos::RemoveDeferredPhysicsStateCreation(UPrimitiveComponent * Component)
```

AST · строки 1879–1883

```
1881 Вызывает DeferredCreatePhysicsStateComponents.Remove(Component)
1882 Записывает в Component->DeferredCreatePhysicsStateScene значение nullptr
```

<a id="sym-1344893"></a>

## FPhysScene_Chaos::ProcessDeferredCreatePhysicsState

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1885 · function

```
void FPhysScene_Chaos::ProcessDeferredCreatePhysicsState()
```

AST с фрагментами · строки 1885–1925

```
1887 Вызывает SCOPE_CYCLE_COUNTER(STAT_ProcessDeferredCreatePhysicsState)
1888 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPhysScene_Chaos::ProcessDeferredCreatePhysicsState)
1892 Объявляет — TSet<UBodySetup*> UniqueBodySetups;
1893 Перебор — for (UPrimitiveComponent* PrimitiveComponent : DeferredCreatePhysicsStateComponents)
1895   Если (PrimitiveComponent->ShouldCreatePhysicsState())
1897     Объявляет — UBodySetup* Setup = PrimitiveComponent->GetBodySetup();
1898     Если (Setup)
1900       Вызывает UniqueBodySetups.Add(Setup)
1905 Объявляет — TArray<UBodySetup*> BodySetups = UniqueBodySetups.Array();
1906 Вызывает ParallelFor( TEXT("CreatePhysicsMeshes.PF"), BodySetups.Num(),1, [this, &BodySetups](int32 Index) { BodySetups[Index]->CreatePhysicsMeshes(); })
1912 Перебор — for (UPrimitiveComponent* PrimitiveComponent : DeferredCreatePhysicsStateComponents)
1914   Объявляет — const bool bPendingKill = PrimitiveComponent->GetOwner() && !IsValid(PrimitiveComponent->GetOwner());
1915   Если (!bPendingKill && PrimitiveComponent->ShouldCreatePhysicsState() && PrimitiveComponent->IsPhysicsStateCreated() == false)
1917     Вызывает PrimitiveComponent->OnCreatePhysicsState()
1918     Вызывает PrimitiveComponent->GlobalCreatePhysicsDelegate.Broadcast(PrimitiveComponent)
1921   Записывает в PrimitiveComponent->DeferredCreatePhysicsStateScene значение nullptr
1924 Вызывает DeferredCreatePhysicsStateComponents.Reset()
```

<a id="sym-1344894"></a>

## FPhysScene_Chaos::ProcessDeferredCreatePhysicsState::__anone218fcbc0302

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1907 · function

```
FPhysScene_Chaos::ProcessDeferredCreatePhysicsState::__anone218fcbc0302(int32 Index)
```

Лямбда AST · строки 1907–1909

```
1906 Захват лямбды — [this, &BodySetups]
1908 Вызывает BodySetups[Index]->CreatePhysicsMeshes()
```

<a id="sym-1344895"></a>

## FPhysScene_Chaos::SupportsAsyncPhysicsStateCreation

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1927 · function

```
bool FPhysScene_Chaos::SupportsAsyncPhysicsStateCreation()
```

AST · строки 1927–1930

```
1929 Возвращает Chaos::CVars::bEnableAsyncInitBody
```

<a id="sym-1344896"></a>

## FPhysScene_Chaos::SupportsAsyncPhysicsStateDestruction

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1932 · function

```
bool FPhysScene_Chaos::SupportsAsyncPhysicsStateDestruction()
```

Возвращает результат SupportsAsyncPhysicsStateCreation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1932–1935

```
1934 Возвращает SupportsAsyncPhysicsStateCreation()
```

<a id="sym-1344897"></a>

## FPhysScene_Chaos::GetOrCreateAsyncPhysicsStateJobQueue

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1937 · function

```
FPhysScene_AsyncPhysicsStateJobQueue & FPhysScene_Chaos::GetOrCreateAsyncPhysicsStateJobQueue()
```

Границы Ctags · строки 1937–1946

```
1939 Вызывает check(IsInGameThread())
1941 Если (!AsyncPhysicsStateJobQueue.IsValid())
1943   Записывает в AsyncPhysicsStateJobQueue значение MakeUnique<FPhysScene_AsyncPhysicsStateJobQueue>(this)
1945 Возвращает *AsyncPhysicsStateJobQueue.Get()
```

<a id="sym-1344898"></a>

## FPhysScene_Chaos::PushAsyncCreatePhysicsStateJob

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1948 · function

```
bool FPhysScene_Chaos::PushAsyncCreatePhysicsStateJob(IAsyncPhysicsStateProcessor * Processor)
```

AST · строки 1948–1961

```
1950 Если (SupportsAsyncPhysicsStateCreation())
1952   Вызывает check(IsInGameThread())
1953   Вызывает check(!Processor->IsAsyncPhysicsStateCreated())
1954   Вызывает check(Processor->AllowsAsyncPhysicsStateCreation())
1956   Вызывает GetOrCreateAsyncPhysicsStateJobQueue().AddJob({ Processor, FPhysScene_AsyncPhysicsStateJobQueue::EJobType::CreatePhysicsState })
1957   Возвращает true
1960 Возвращает false
```

<a id="sym-1344899"></a>

## FPhysScene_Chaos::PushAsyncDestroyPhysicsStateJob

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1963 · function

```
bool FPhysScene_Chaos::PushAsyncDestroyPhysicsStateJob(IAsyncPhysicsStateProcessor * Processor)
```

AST · строки 1963–1975

```
1965 Если (SupportsAsyncPhysicsStateDestruction())
1967   Вызывает check(IsInGameThread())
1968   Вызывает check(Processor->IsAsyncPhysicsStateCreated())
1969   Вызывает check(Processor->AllowsAsyncPhysicsStateDestruction())
1971   Вызывает GetOrCreateAsyncPhysicsStateJobQueue().AddJob({ Processor, FPhysScene_AsyncPhysicsStateJobQueue::EJobType::DestroyPhysicsState })
1972   Возвращает true
1974 Возвращает false
```

<a id="sym-1344900"></a>

## FPhysScene_Chaos::RemoveAsyncPhysicsStateJobs

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1977 · function

```
void FPhysScene_Chaos::RemoveAsyncPhysicsStateJobs(IAsyncPhysicsStateProcessor * Processor)
```

AST · строки 1977–1985

```
1979 Вызывает check(IsInGameThread())
1980 Если (AsyncPhysicsStateJobQueue.IsValid())
1982   Вызывает AsyncPhysicsStateJobQueue->RemoveJob({ Processor, FPhysScene_AsyncPhysicsStateJobQueue::EJobType::CreatePhysicsState })
1983   Вызывает AsyncPhysicsStateJobQueue->RemoveJob({ Processor, FPhysScene_AsyncPhysicsStateJobQueue::EJobType::DestroyPhysicsState })
```

<a id="sym-1344901"></a>

## FPhysScene_Chaos::ProcessAsyncPhysicsStateJobs

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1987 · function

```
void FPhysScene_Chaos::ProcessAsyncPhysicsStateJobs(bool bWaitForCompletion)
```

AST · строки 1987–1994

```
1989 Вызывает check(IsInGameThread())
1990 Если (AsyncPhysicsStateJobQueue.IsValid())
1992   Вызывает AsyncPhysicsStateJobQueue->Tick(bWaitForCompletion)
```

<a id="sym-1344902"></a>

## FPhysScene_Chaos::HasAsyncPhysicsStateJobs

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 1996 · function

```
bool FPhysScene_Chaos::HasAsyncPhysicsStateJobs() const
```

AST · строки 1996–2000

```
1998 Вызывает check(IsInGameThread())
1999 Возвращает (AsyncPhysicsStateJobQueue.IsValid() && !AsyncPhysicsStateJobQueue->IsCompleted())
```

<a id="sym-1344903"></a>

## FPhysScene_Chaos::UpdateKinematicsOnDeferredSkelMeshes

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 2004 · function

```
void FPhysScene_Chaos::UpdateKinematicsOnDeferredSkelMeshes()
```

AST · строки 2004–2245

```
2006 Вызывает SCOPE_CYCLE_COUNTER(STAT_UpdateKinematicsOnDeferredSkelMeshesChaos)
2009 Объявляет — TArray<int32, TInlineAllocator<64>> SkeletalMeshStartIndexArray;
2011 Объявляет — TArray<FPhysicsActorHandle, TInlineAllocator<64>>TeleportActorsPool;
2012 Объявляет — TArray<IPhysicsProxyBase*, TInlineAllocator<64>> ProxiesToDirty;
2014 Операция — struct BodyInstanceScalePair { FBodyInstance* BodyInstance; FVector Scale; }
2019 Объявляет — TQueue<BodyInstanceScalePair, EQueueMode::Mpsc> BodiesUpdatingScale;
2024 Вызывает SkeletalMeshStartIndexArray.Reserve(DeferredKinematicUpdateSkelMeshes.Num())
2026 Объявляет — int32 TotalBodies = 0;
2027 Перебор — for (const TPair<TWeakObjectPtr<USkeletalMeshComponent>, FDeferredKinematicUpdateInfo>& DeferredKinematicUpdate : DeferredKinematicUpdateSkelMeshes)
2029   Вызывает SkeletalMeshStartIndexArray.Add(TotalBodies)
2031   Если (USkeletalMeshComponent* SkelComp = DeferredKinematicUpdate.Key.Get())
2033     Если (!SkelComp->bEnablePerPolyCollision)
2035       Обновляет TotalBodies операцией += с SkelComp->Bodies.Num()
2041 Вызывает TeleportActorsPool.AddZeroed(TotalBodies)
2042 Вызывает ProxiesToDirty.Reserve(TotalBodies)
2047 Перебор — for (const TPair<TWeakObjectPtr<USkeletalMeshComponent>, FDeferredKinematicUpdateInfo>& DeferredKinematicUpdate : DeferredKinematicUpdateSkelMeshes)
2049   Объявляет — USkeletalMeshComponent* SkelComp = DeferredKinematicUpdate.Key.Get();
2050   Если (SkelComp == nullptr)
2052     Переходит к следующей итерации — continue;
2055   Объявляет — const FDeferredKinematicUpdateInfo& Info = DeferredKinematicUpdate.Value;
2057   Если (!SkelComp->bEnablePerPolyCollision)
2059     Объявляет — const int32 NumBodies = SkelComp->Bodies.Num();
2060     Цикл — for (int32 i = 0; i < NumBodies; i++)
2062       Объявляет — FBodyInstance* BodyInst = SkelComp->Bodies[i];
2063       Если (GKinematicDeferralCheckValidBodies && (BodyInst == nullptr || !BodyInst->IsValidBodyInstance()))
2065         Если (GKinematicDeferralLogInvalidBodies)
2067           Вызывает UE_LOGF(LogChaos, Warning, "\n" "Invalid FBodyInstance in FPhysScene_Chaos::UpdateKinematicsOnDeferredSkelMesh - Gathering Proxies\n" "SkeletalMesh: %ls\n" "OwningActor: %ls", *SkelComp->GetName(), *(SkelComp->GetOwner() ? SkelComp->GetOwner()->GetName() : FString("None")))
2074         Переходит к следующей итерации — continue;
2077       Объявляет — FPhysicsActorHandle ActorHandle = BodyInst->GetPhysicsActor();
2078       Если (GKinematicDeferralCheckValidBodies && (ActorHandle == nullptr || ActorHandle->GetSyncTimestamp() == nullptr || ActorHandle->GetMarkedDeleted()))
2080         Если (GKinematicDeferralLogInvalidBodies)
2082           Вызывает UE_LOGF(LogChaos, Warning, "\n" "Invalid FPhysicsActorHandle in FPhysScene_Chaos::UpdateKinematicsOnDeferredSkelMesh - Gathering Proxies\n" "SkeletalMesh: %ls\n" "OwningActor: %ls", *SkelComp->GetName(), *(SkelComp->GetOwner() ? SkelComp->GetOwner()->GetName() : FString("None")))
2089         Переходит к следующей итерации — continue;
2092       Если (!BodyInst->IsInstanceSimulatingPhysics() || Info.TeleportType != ETeleportType::None)
2094         Объявляет — const int32 BoneIndex = BodyInst->InstanceBoneIndex;
2095         Если (BoneIndex != INDEX_NONE)
2097           Объявляет — IPhysicsProxyBase* Proxy = ActorHandle;
2098           Если (Proxy && Proxy->GetDirtyIdx() == INDEX_NONE)
2100             Вызывает ProxiesToDirty.Add(Proxy)
2106   Иначе
2109     Вызывает SkelComp->UpdateKinematicBonesToAnim(SkelComp->GetComponentSpaceTransforms(), Info.TeleportType, Info.bNeedsSkinning, EAllowKinematicDeferral::DisallowDeferral)
2115 Если (ProxiesToDirty.Num() > 0)
2118   Объявляет — IPhysicsProxyBase* Proxy = ProxiesToDirty[0];
2119   Объявляет — auto* Solver = Proxy->GetSolver<Chaos::FPhysicsSolverBase>();
2120   Вызывает Solver->AddDirtyProxiesUnsafe(ProxiesToDirty)
2124 Вызывает Chaos::PhysicsParallelFor(DeferredKinematicUpdateSkelMeshes.Num(), [&](int32 Index) { const TPair<TWeakObjectPtr<USkeletalMeshComponent>, FDeferredKinematicUpdateInfo>& DeferredKinematicUpdate = DeferredKinematicUpdateSkelMeshes[Index]; USkeletalMeshComponent* SkelComp = DeferredKinematicUpdate.Key.Get(); if (SkelComp == nullptr) { return; } const FDeferredKinematicUpdateInfo& Info = DeferredKinematicUpdate.Value; SkelComp->DeferredKinematicUpdateIndex = INDEX_NONE; if (!SkelComp->bEnablePerPolyCollision) { const UPhysicsAsset* PhysicsAsset = SkelComp->GetPhysicsAsset(); const FTransform& CurrentLocalToWorld = SkelComp->GetComponentTransform(); const int32 NumBodies = SkelComp->Bodies.Num(); const TArray<FTransform>& ComponentSpaceTransforms = SkelComp->GetComponentSpaceTransforms(); const int32 ActorPoolStartIndex = SkeletalMeshStartIndexArray[Index]; for (int32 i = 0; i < NumBodies; i++) { FBodyInstance* BodyInst = SkelComp->Bodies[i]; if (GKinematicDeferralCheckValidBodies && (BodyInst == nullptr || !BodyInst->IsValidBodyInstance())) { if (GKinematicDeferralLogInvalidBodies) { UE_LOGF(LogChaos, Warning, "\n" "Invalid FBodyInstance in FPhysScene_Chaos::UpdateKinematicsOnDeferredSkelMesh - Add to Teleport Pool\n" "SkeletalMesh: %ls\n" "OwningActor: %ls", *SkelComp->GetName(), *(SkelComp->GetOwner() ? SkelComp->GetOwner()->GetName() : FString("None"))); } continue; } FPhysicsActorHandle ActorHandle = BodyInst->GetPhysicsActor(); if (GKinematicDeferralCheckValidBodies && (ActorHandle == nullptr || ActorHandle->GetSyncTimestamp() == nullptr || ActorHandle->GetMarkedDeleted())) { if (GKinematicDeferralLogInvalidBodies) { UE_LOGF(LogChaos, Warning, "\n" "Invalid FPhysicsActorHandle in FPhysScene_Chaos::UpdateKinematicsOnDeferredSkelMesh - Add to Teleport Pool\n" "SkeletalMesh: %ls\n" "OwningActor: %ls", *SkelComp->GetName(), *(SkelComp->GetOwner() ? SkelComp->GetOwner()->GetName() : FString("None"))); } continue; } Chaos::FRigidBodyHandle_External& Body_External = ActorHandle->GetGameThreadAPI(); if (!BodyInst->IsInstanceSimulatingPhysics() || Info.TeleportType != ETeleportType::None) { const int32 BoneIndex = BodyInst->InstanceBoneIndex; if (BoneIndex != INDEX_NONE) { if (ComponentSpaceTransforms.IsValidIndex(BoneIndex)) { const FTransform BoneTransform = ComponentSpaceTransforms[BoneIndex] * CurrentLocalToWorld; TeleportActorsPool[ActorPoolStartIndex + i] = ActorHandle; // TODO: Kinematic targets. Check Teleport type on FDeferredKinematicUpdateInfo and don't always teleport. Body_External.SetX(BoneTransform.GetLocation(), false); // only set dirty once in SetR Body_External.SetR(BoneTransform.GetRotation()); Body_External.UpdateShapeBounds(BoneTransform); if (!PhysicsAsset->SkeletalBodySetups[i]->bSkipScaleFromAnimation) { const FVector& MeshScale3D = CurrentLocalToWorld.GetScale3D(); if (MeshScale3D.IsUniform()) { BodiesUpdatingScale.Enqueue(BodyInstanceScalePair({ BodyInst, BoneTransform.GetScale3D() })); } else { BodiesUpdatingScale.Enqueue(BodyInstanceScalePair({ BodyInst, MeshScale3D })); } } } else { UE_LOGF(LogChaos,Log,"Bone Index %d out of bounds (%d Bones)", BoneIndex, ComponentSpaceTransforms.Num()); } } } } } })
2219 Объявляет — BodyInstanceScalePair BodyScalePair;
2220 Цикл с условием — while(BodiesUpdatingScale.Dequeue(BodyScalePair))
2224   Вызывает BodyScalePair.BodyInstance->UpdateBodyScale(BodyScalePair.Scale)
2237 Если (GKinematicDeferralUpdateExternalAccelerationStructure)
2239   Вызывает CopySolverAccelerationStructure()
2242 Вызывает UpdateActorsInAccelerationStructure(TeleportActorsPool)
2244 Вызывает DeferredKinematicUpdateSkelMeshes.Reset()
```

<a id="sym-1344904"></a>

## FPhysScene_Chaos::UpdateKinematicsOnDeferredSkelMeshes::__anone218fcbc0402

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 2125 · function

```
FPhysScene_Chaos::UpdateKinematicsOnDeferredSkelMeshes::__anone218fcbc0402(int32 Index)
```

Лямбда AST · строки 2125–2215

```
2124 Захват лямбды — [&]
2126 Объявляет — const TPair<TWeakObjectPtr<USkeletalMeshComponent>, FDeferredKinematicUpdateInfo>& DeferredKinematicUpdate = DeferredKinematicUpdateSkelMeshes[Index];
2127 Объявляет — USkeletalMeshComponent* SkelComp = DeferredKinematicUpdate.Key.Get();
2128 Если (SkelComp == nullptr)
2130   Завершает вызов без значения
2133 Объявляет — const FDeferredKinematicUpdateInfo& Info = DeferredKinematicUpdate.Value;
2135 Записывает в SkelComp->DeferredKinematicUpdateIndex значение INDEX_NONE
2137 Если (!SkelComp->bEnablePerPolyCollision)
2139   Объявляет — const UPhysicsAsset* PhysicsAsset = SkelComp->GetPhysicsAsset();
2140   Объявляет — const FTransform& CurrentLocalToWorld = SkelComp->GetComponentTransform();
2141   Объявляет — const int32 NumBodies = SkelComp->Bodies.Num();
2142   Объявляет — const TArray<FTransform>& ComponentSpaceTransforms = SkelComp->GetComponentSpaceTransforms();
2144   Объявляет — const int32 ActorPoolStartIndex = SkeletalMeshStartIndexArray[Index];
2145   Цикл — for (int32 i = 0; i < NumBodies; i++)
2147     Объявляет — FBodyInstance* BodyInst = SkelComp->Bodies[i];
2148     Если (GKinematicDeferralCheckValidBodies && (BodyInst == nullptr || !BodyInst->IsValidBodyInstance()))
2150       Если (GKinematicDeferralLogInvalidBodies)
2152         Вызывает UE_LOGF(LogChaos, Warning, "\n" "Invalid FBodyInstance in FPhysScene_Chaos::UpdateKinematicsOnDeferredSkelMesh - Add to Teleport Pool\n" "SkeletalMesh: %ls\n" "OwningActor: %ls", *SkelComp->GetName(), *(SkelComp->GetOwner() ? SkelComp->GetOwner()->GetName() : FString("None")))
2159       Переходит к следующей итерации — continue;
2162     Объявляет — FPhysicsActorHandle ActorHandle = BodyInst->GetPhysicsActor();
2163     Если (GKinematicDeferralCheckValidBodies && (ActorHandle == nullptr || ActorHandle->GetSyncTimestamp() == nullptr || ActorHandle->GetMarkedDeleted()))
2165       Если (GKinematicDeferralLogInvalidBodies)
2167         Вызывает UE_LOGF(LogChaos, Warning, "\n" "Invalid FPhysicsActorHandle in FPhysScene_Chaos::UpdateKinematicsOnDeferredSkelMesh - Add to Teleport Pool\n" "SkeletalMesh: %ls\n" "OwningActor: %ls", *SkelComp->GetName(), *(SkelComp->GetOwner() ? SkelComp->GetOwner()->GetName() : FString("None")))
2174       Переходит к следующей итерации — continue;
2177     Объявляет — Chaos::FRigidBodyHandle_External& Body_External = ActorHandle->GetGameThreadAPI();
2178     Если (!BodyInst->IsInstanceSimulatingPhysics() || Info.TeleportType != ETeleportType::None)
2180       Объявляет — const int32 BoneIndex = BodyInst->InstanceBoneIndex;
2181       Если (BoneIndex != INDEX_NONE)
2183         Если (ComponentSpaceTransforms.IsValidIndex(BoneIndex))
2185           Объявляет — const FTransform BoneTransform = ComponentSpaceTransforms[BoneIndex] * CurrentLocalToWorld;
2187           Записывает в TeleportActorsPool[ActorPoolStartIndex + i] значение ActorHandle
2190           Вызывает Body_External.SetX(BoneTransform.GetLocation(), false)
2191           Вызывает Body_External.SetR(BoneTransform.GetRotation())
2192           Вызывает Body_External.UpdateShapeBounds(BoneTransform)
2194           Если (!PhysicsAsset->SkeletalBodySetups[i]->bSkipScaleFromAnimation)
2196             Объявляет — const FVector& MeshScale3D = CurrentLocalToWorld.GetScale3D();
2197             Если (MeshScale3D.IsUniform())
2199               Вызывает BodiesUpdatingScale.Enqueue(BodyInstanceScalePair({ BodyInst, BoneTransform.GetScale3D() }))
2201             Иначе
2203               Вызывает BodiesUpdatingScale.Enqueue(BodyInstanceScalePair({ BodyInst, MeshScale3D }))
2207         Иначе
2209           Вызывает UE_LOGF(LogChaos,Log,"Bone Index %d out of bounds (%d Bones)", BoneIndex, ComponentSpaceTransforms.Num())
```

<a id="sym-1344905"></a>

## FPhysScene_Chaos::AddPendingOnConstraintBreak

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 2247 · function

```
void FPhysScene_Chaos::AddPendingOnConstraintBreak(FConstraintInstance * ConstraintInstance,int32 SceneType)
```

AST · строки 2247–2250

```
2248 Пустое тело функции.
```

<a id="sym-1344906"></a>

## FPhysScene_Chaos::AddPendingSleepingEvent

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 2252 · function

```
void FPhysScene_Chaos::AddPendingSleepingEvent(FBodyInstance * BI,ESleepEvent SleepEventType,int32 SceneType)
```

AST · строки 2252–2255

```
2253 Пустое тело функции.
```

<a id="sym-1344907"></a>

## FPhysScene_Chaos::GetPendingCollisionNotifies

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 2257 · function

```
TArray<FCollisionNotifyInfo> & FPhysScene_Chaos::GetPendingCollisionNotifies(int32 SceneType)
```

Границы Ctags · строки 2257–2260

```
2259 Возвращает MNotifies
```

<a id="sym-1344908"></a>

## FPhysScene_Chaos::SupportsOriginShifting

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 2262 · function

```
bool FPhysScene_Chaos::SupportsOriginShifting()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2262–2265

```
2264 Возвращает false
```

<a id="sym-1344909"></a>

## FPhysScene_Chaos::ApplyWorldOffset

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 2267 · function

```
void FPhysScene_Chaos::ApplyWorldOffset(FVector InOffset)
```

AST · строки 2267–2270

```
2269 Вызывает check(InOffset.Size() == 0)
```

<a id="sym-1344910"></a>

## FPhysScene_Chaos::OnStartFrame

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 2272 · function

```
float FPhysScene_Chaos::OnStartFrame(float InDeltaTime)
```

AST · строки 2272–2317

```
2274 Объявляет — using namespace Chaos;
2275 Объявляет — float UseDeltaTime = InDeltaTime;
2277 Вызывает SCOPE_CYCLE_COUNTER(STAT_Scene_StartFrame)
2279 Ветка препроцессора — #if WITH_EDITOR
2280   Если (IsOwningWorldEditor() && GetSolver())
2283     Вызывает GetSolver()->SetIsPaused_External(false)
2286     Если (!GetSolver()->IsStandaloneSolver())
2288       Записывает в UseDeltaTime значение 0.0f
2292 Вызывает ensure(DeferredCreatePhysicsStateComponents.Num() == 0)
2295 Если (GEnableKinematicDeferralStartPhysicsCondition == 0)
2298   Вызывает UpdateKinematicsOnDeferredSkelMeshes()
2301 Если (PhysicsReplication)
2303   Вызывает PhysicsReplication->Tick(UseDeltaTime)
2307 Если (GEnableKinematicDeferralStartPhysicsCondition)
2310   Вызывает UpdateKinematicsOnDeferredSkelMeshes()
2313 Вызывает OnPhysScenePreTick.Broadcast(this,UseDeltaTime)
2314 Вызывает OnPhysSceneStep.Broadcast(this,UseDeltaTime)
2316 Возвращает UseDeltaTime
```

<a id="sym-1344911"></a>

## FPhysScene_Chaos::HandleExecCommands

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 2319 · function

```
bool FPhysScene_Chaos::HandleExecCommands(const TCHAR * Cmd,FOutputDevice * Ar)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2319–2322

```
2321 Возвращает false
```

<a id="sym-1344912"></a>

## FPhysScene_Chaos::ListAwakeRigidBodies

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 2324 · function

```
void FPhysScene_Chaos::ListAwakeRigidBodies(bool bIncludeKinematic)
```

AST · строки 2324–2327

```
2325 Пустое тело функции.
```

<a id="sym-1344913"></a>

## FPhysScene_Chaos::GetNumAwakeBodies

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 2329 · function

```
int32 FPhysScene_Chaos::GetNumAwakeBodies() const
```

AST · строки 2329–2343

```
2331 Объявляет — int32 Count = 0;
2332 Ветка препроцессора — #if TODO_REIMPLEMENT_GET_RIGID_PARTICLES
2333   Объявляет — uint32 ParticlesSize = Solver->GetRigidParticles().Size();
2334   Цикл — for(uint32 ParticleIndex = 0; ParticleIndex < ParticlesSize; ++ParticleIndex)
2336     Если (!(SceneSolver->GetRigidParticles().Disabled(ParticleIndex) || SceneSolver->GetRigidParticles().Sleeping(ParticleIndex)))
2338       Операция — Count++
2342 Возвращает Count
```

<a id="sym-1344914"></a>

## FPhysScene_Chaos::StartAsync

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 2345 · function

```
void FPhysScene_Chaos::StartAsync()
```

AST · строки 2345–2348

```
2346 Пустое тело функции.
```

<a id="sym-1344915"></a>

## FPhysScene_Chaos::HasAsyncScene

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 2350 · function

```
bool FPhysScene_Chaos::HasAsyncScene() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2350–2353

```
2352 Возвращает false
```

<a id="sym-1344916"></a>

## FPhysScene_Chaos::SetPhysXTreeRebuildRate

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 2355 · function

```
void FPhysScene_Chaos::SetPhysXTreeRebuildRate(int32 RebuildRate)
```

AST · строки 2355–2358

```
2356 Пустое тело функции.
```

<a id="sym-1344917"></a>

## FPhysScene_Chaos::EnsureCollisionTreeIsBuilt

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 2360 · function

```
void FPhysScene_Chaos::EnsureCollisionTreeIsBuilt(UWorld * World)
```

AST · строки 2360–2363

```
2361 Пустое тело функции.
```

<a id="sym-1344918"></a>

## FPhysScene_Chaos::KillVisualDebugger

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 2365 · function

```
void FPhysScene_Chaos::KillVisualDebugger()
```

AST · строки 2365–2368

```
2366 Пустое тело функции.
```

<a id="sym-1344919"></a>

## UpdateAccelerationStructureFromGeometryCollectionProxy

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 2375 · function

```
void UpdateAccelerationStructureFromGeometryCollectionProxy(FGeometryCollectionPhysicsProxy & Proxy,Chaos::ISpatialAcceleration<Chaos::FAccelerationStructureHandle,Chaos::FReal,3> & SpatialAcceleration)
```

AST · строки 2375–2450

```
2377 Вызывает SCOPE_CYCLE_COUNTER(STAT_SyncBodiesGeometryCollectionPhysicsProxy)
2379 Объявляет — const bool bIsParentProxyNull = (Proxy.GetParentProxy() == nullptr);
2381 Объявляет — auto AreAllShapesQueryEnabled = [](Chaos::FPBDRigidParticle& Particle) -> bool { for (const TUniquePtr<Chaos::FPerShapeData>& ShapeData : Particle.ShapesArray()) { if (!ShapeData->GetCollisionData().bQueryCollision) { return false; } } return true; };
2393 Объявляет — auto GetParticleWorldBounds = [](Chaos::FPBDRigidParticle& Particle) -> Chaos::FAABB3 { const Chaos::FImplicitObjectRef Geometry = Particle.GetGeometry(); ensure(Geometry != nullptr); if ((Geometry != nullptr) && Geometry->HasBoundingBox()) { const Chaos::FRigidTransform3 ParticleWorldTransform(Particle.X(), Particle.R()); return Geometry->CalculateTransformedBounds(ParticleWorldTransform); } return Chaos::FAABB3(Particle.X(), Particle.X()); };
2407 Объявляет — const TArray<TUniquePtr<Chaos::FPBDRigidParticle>>& UnorderedGTParticles = Proxy.GetUnorderedParticles_External();
2408 Если (bIsParentProxyNull)
2410   Перебор — for (const TUniquePtr<Chaos::FPBDRigidParticle>& GTParticle : UnorderedGTParticles)
2412     Если (GTParticle)
2414       Объявляет — const Chaos::FSpatialAccelerationIdx SpatialIndex = GTParticle->SpatialIdx();
2421       Если (!GTParticle->Disabled() && AreAllShapesQueryEnabled(*GTParticle))
2423         Объявляет — const Chaos::FAccelerationStructureHandle AccelerationHandleForUpdate(GTParticle.Get());
2424         Объявляет — const Chaos::FAABB3 WorldBounds = GetParticleWorldBounds(*GTParticle);
2425         Вызывает SpatialAcceleration.UpdateElementIn(AccelerationHandleForUpdate, WorldBounds, true /* bHasBounds */, SpatialIndex)
2427       Иначе
2430         Объявляет — const Chaos::FAccelerationStructureHandle AccelerationHandleForRemove(GTParticle.Get(), false /*bUsePrefiltering*/);
2431         Вызывает SpatialAcceleration.RemoveElementFrom(AccelerationHandleForRemove, SpatialIndex)
2436 Иначе
2440   Перебор — for (const TUniquePtr<Chaos::FPBDRigidParticle>& GTParticle : UnorderedGTParticles)
2442     Если (GTParticle)
2445       Объявляет — const Chaos::FAccelerationStructureHandle AccelerationHandleForRemove(GTParticle.Get(), false /*bUsePrefiltering*/);
2446       Вызывает SpatialAcceleration.RemoveElementFrom(AccelerationHandleForRemove, GTParticle->SpatialIdx())
```

<a id="sym-1344920"></a>

## UpdateAccelerationStructureFromGeometryCollectionProxy::__anone218fcbc0502

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 2382 · function

```
bool UpdateAccelerationStructureFromGeometryCollectionProxy::__anone218fcbc0502(Chaos::FPBDRigidParticle& Particle)
```

Лямбда AST · строки 2382–2391

```
2381 Захват лямбды — []
2383 Перебор — for (const TUniquePtr<Chaos::FPerShapeData>& ShapeData : Particle.ShapesArray())
2385   Если (!ShapeData->GetCollisionData().bQueryCollision)
2387     Возвращает false
2390 Возвращает true
```

<a id="sym-1344921"></a>

## UpdateAccelerationStructureFromGeometryCollectionProxy::__anone218fcbc0602

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 2394 · function

```
Chaos::FAABB3 UpdateAccelerationStructureFromGeometryCollectionProxy::__anone218fcbc0602(Chaos::FPBDRigidParticle& Particle)
```

Лямбда AST · строки 2394–2405

```
2393 Захват лямбды — []
2395 Объявляет — const Chaos::FImplicitObjectRef Geometry = Particle.GetGeometry();
2396 Вызывает ensure(Geometry != nullptr)
2398 Если ((Geometry != nullptr) && Geometry->HasBoundingBox())
2400   Объявляет — const Chaos::FRigidTransform3 ParticleWorldTransform(Particle.X(), Particle.R());
2401   Возвращает Geometry->CalculateTransformedBounds(ParticleWorldTransform)
2404 Возвращает Chaos::FAABB3(Particle.X(), Particle.X())
```

<a id="sym-1344922"></a>

## FPhysScene_Chaos::OnSyncBodies

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 2452 · function

```
void FPhysScene_Chaos::OnSyncBodies(Chaos::FPhysicsSolverBase * Solver)
```

AST · строки 2452–2728

```
2454 Объявляет — using namespace Chaos;
2456 Операция — struct FDispatcher { FPhysScene_Chaos* Outer; FPhysScene* PhysScene; Chaos::FPhysicsSolverBase* Solver; TArray<FPhysScenePendingComponentTransform_Chaos> PendingTransforms; void operator()(FSingleParticlePhysicsProxy* Proxy) { SCOPE_CYCLE_COUNTER(STAT_SyncBodiesSingleParticlePhysicsProxy); FPBDRigidParticle* DirtyParticle = Proxy->GetRigidParticleUnsafe(); if (FBodyInstance* BodyInstance = ChaosInterface::GetUserData(*(Proxy->GetParticle_LowLevel()))) { SCOPE_CYCLE_UOBJECT(Component, GEmitSyncBodiesUObjectStats ? BodyInstance->OwnerComponent.Get() : nullptr); // Skip kinematics, unless they've been flagged to update following simulation
				if (!BodyInstance->bUpdateKinematicFromSimulation && BodyInstance->IsInstanceSimulatingPhysics() == false)
				{
					return;
				}

				if (UPrimitiveComponent* OwnerComponent = BodyInstance->OwnerComponent.Get())
				{
					bool bPendingMove = false;
					FRigidTransform3 NewTransform(DirtyParticle->X(), DirtyParticle->R());

					if (!NewTransform.EqualsNoScale(OwnerComponent->GetComponentTransform()))
					{
						if (BodyInstance->InstanceBodyIndex == INDEX_NONE)
						{

							bPendingMove = true;
							const FVector MoveBy = NewTransform.GetLocation() - OwnerComponent->GetComponentTransform().GetLocation();
							const FQuat NewRotation = NewTransform.GetRotation();
							PendingTransforms.Add(FPhysScenePendingComponentTransform_Chaos(OwnerComponent, MoveBy, NewRotation, Proxy->GetWakeEvent()));

						}

						if (bLockSceneOnlyToUpdateAcc)
						{
							FScopedSceneLock_Chaos SceneLock(PhysScene, EPhysicsInterfaceScopedLockType::Write);
							PhysScene->UpdateActorInAccelerationStructure(BodyInstance->GetPhysicsActor());
						}
						else
						{
							PhysScene->UpdateActorInAccelerationStructure(BodyInstance->GetPhysicsActor());
						}
						
					}

					if (Proxy->GetWakeEvent() != Chaos::EWakeEventEntry::None && !bPendingMove)
					{
						PendingTransforms.Add(FPhysScenePendingComponentTransform_Chaos(OwnerComponent, Proxy->GetWakeEvent()));
					}
					Proxy->ClearEvents();
				}
			}
		}

		void operator()(FJointConstraintPhysicsProxy* Proxy)
		{
			SCOPE_CYCLE_COUNTER(STAT_SyncBodiesJointConstraintPhysicsProxy);
			Chaos::FJointConstraint* Constraint = Proxy->GetConstraint();

			if (Constraint->GetOutputData().bIsBreaking)
			{
				if (FConstraintInstanceBase* ConstraintInstance = (Constraint) ? FPhysicsUserData_Chaos::Get<FConstraintInstanceBase>(Constraint->GetUserData()) : nullptr)
				{
					FConstraintBrokenDelegateWrapper CBD(ConstraintInstance);
					CBD.DispatchOnBroken();
				}

				Constraint->GetOutputData().bIsBreaking = false;
			}

			if (Constraint->GetOutputData().bIsViolating)
			{
				if (FConstraintInstanceBase* ConstraintInstance = (Constraint) ? FPhysicsUserData_Chaos::Get<FConstraintInstanceBase>(Constraint->GetUserData()) : nullptr)
				{
					FConstraintViolatedDelegateWrapper CVD(ConstraintInstance);
					CVD.DispatchOnViolated(Constraint->GetOutputData().LinearViolation, Constraint->GetOutputData().AngularViolation);
				}

				Constraint->GetOutputData().bIsViolating = false;
			}

			if (Constraint->GetOutputData().bDriveTargetChanged)
			{
				if (FConstraintInstanceBase* ConstraintInstance = (Constraint) ? FPhysicsUserData_Chaos::Get<FConstraintInstanceBase>(Constraint->GetUserData()) : nullptr)
				{
					FPlasticDeformationDelegateWrapper CPD(ConstraintInstance);
					CPD.DispatchPlasticDeformation();
				}

				Constraint->GetOutputData().bDriveTargetChanged = false;
			}
		}

		void operator()(FGeometryCollectionPhysicsProxy* Proxy)
		{
			if (Proxy && Outer->GetSpacialAcceleration())
			{
				if (bLockSceneOnlyToUpdateAcc)
				{
					FScopedSceneLock_Chaos SceneLock(PhysScene, EPhysicsInterfaceScopedLockType::Write);
					UpdateAccelerationStructureFromGeometryCollectionProxy(*Proxy, *Outer->GetSpacialAcceleration());
				}
				else
				{
					UpdateAccelerationStructureFromGeometryCollectionProxy(*Proxy, *Outer->GetSpacialAcceleration());
				}
			}
		}

		void operator()(FClusterUnionPhysicsProxy* Proxy)
		{
			SCOPE_CYCLE_COUNTER(STAT_SyncBodiesClusterUnionPhysicsProxy);
			FLockedWritePhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockWrite({});
			Chaos::FPhysicsObjectHandle Handle = Proxy->GetPhysicsObjectHandle();

			// Cluster unions should always have their owner be the cluster union component.
			FClusterUnionPhysicsProxy::FExternalParticle* DirtyParticle = Proxy->GetParticle_External();

			// Use the scene's GetOwningComponent rather than UserData since it's guaranteed to be safe and correspond to the GT state of the component.
			// i.e. if we destroy the component's physics state and then call sync bodies (not entirely impossible), we don't try to add the cluster union // back into the acceleration structure (since destroying the physics state already took it out). In that case, we could potentially end up with // a deleted cluster union particle in the SQ. if (UClusterUnionComponent* ParentComponent = Outer->GetOwningComponent<UClusterUnionComponent>(Proxy)) { const FRigidTransform3 NewTransform(DirtyParticle->X(), DirtyParticle->R()); bool bHasMoved = false; if (!NewTransform.EqualsNoScale(ParentComponent->GetComponentTransform())) { bHasMoved = true; const FVector MoveBy = NewTransform.GetLocation() - ParentComponent->GetComponentTransform().GetLocation(); PendingTransforms.Add(FPhysScenePendingComponentTransform_Chaos(ParentComponent, MoveBy, NewTransform.GetRotation(), DirtyParticle->GetWakeEvent())); } if (DirtyParticle->GetWakeEvent() != Chaos::EWakeEventEntry::None && !bHasMoved) { PendingTransforms.Add(FPhysScenePendingComponentTransform_Chaos(ParentComponent, DirtyParticle->GetWakeEvent())); } if (bHasMoved || !bGClusterUnionSyncBodiesMoveNewComponents) { ParentComponent->SyncClusterUnionFromProxy(NewTransform, nullptr); } else { // We must to call MoveComponent on any newly added component. The Cluster Union will take care of // that but only if it moved. If it did not move we need to handle it manually TArray<TTuple<UPrimitiveComponent*, FTransform>> NewComponents; ParentComponent->SyncClusterUnionFromProxy(NewTransform, &NewComponents); for (TTuple<UPrimitiveComponent*, FTransform>& NewComponentTuple : NewComponents) { UPrimitiveComponent* NewComponent = NewComponentTuple.Get<0>(); const FTransform& NewComponentTransform = NewComponentTuple.Get<1>(); const FVector NewComponentCurrentLocation = NewComponent->GetComponentLocation(); const FVector NewComponentDelta = NewComponentTransform.GetLocation() - NewComponentCurrentLocation; PendingTransforms.Add(FPhysScenePendingComponentTransform_Chaos(NewComponent, NewComponentDelta, NewComponentTransform.GetRotation(), DirtyParticle->GetWakeEvent())); } } // make sure we have at least a child to be added to the acceleration structure // this avoid the invalid bounds to cause the particle to be added to the global acceleration structure array bool bShouldBeInSQ = false; if (FImplicitObjectRef GeometryRef = DirtyParticle->GetGeometry()) { if (FImplicitObjectUnion* Union = GeometryRef->AsA<FImplicitObjectUnion>()) { bShouldBeInSQ = (Union->GetNumRootObjects() > 0); } } if (bLockSceneOnlyToUpdateAcc) { FScopedSceneLock_Chaos SceneLock(PhysScene, EPhysicsInterfaceScopedLockType::Write); if (bShouldBeInSQ) { Interface->AddToSpatialAcceleration({ &Handle, 1 }, Outer->GetSpacialAcceleration()); } else { Interface->RemoveFromSpatialAcceleration({ &Handle, 1 }, Outer->GetSpacialAcceleration()); } } else { if (bShouldBeInSQ) { Interface->AddToSpatialAcceleration({ &Handle, 1 }, Outer->GetSpacialAcceleration()); } else { Interface->RemoveFromSpatialAcceleration({ &Handle, 1 }, Outer->GetSpacialAcceleration()); } } DirtyParticle->ClearEvents(); } } }
2664 Объявляет — FDispatcher Dispatcher;
2665 Объявляет — auto ExecuteCallback = [this, Solver, &Dispatcher]() { if (bLockSceneOnlyToUpdateAcc) { Dispatcher.Outer = this; Dispatcher.PhysScene = this; Dispatcher.Solver = Solver; Solver->PullPhysicsStateForEachDirtyProxy_External(Dispatcher); } else { FPhysicsCommand::ExecuteWrite(this, [this, Solver, &Dispatcher](FPhysScene* PhysScene) { Dispatcher.Outer = this; Dispatcher.PhysScene = PhysScene; Dispatcher.Solver = Solver; Solver->PullPhysicsStateForEachDirtyProxy_External(Dispatcher); }); } };
2686 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE && UE_AUTORTFM
2687   Объявляет — static FName TransactionalDispatcherWorkName("FPhysScene_Chaos::OnSyncBodies-Dispatcher");
2688   Вызывает UE::RemoteExecutor::ExecuteTransactional(TransactionalDispatcherWorkName, ExecuteCallback)
2689   Ветка препроцессора — #else
2690     Вызывает ExecuteCallback()
2693 Перебор — for (const FPhysScenePendingComponentTransform_Chaos& ComponentTransform : Dispatcher.PendingTransforms)
2695   Объявляет — auto DoWorkCallback = [this, &ComponentTransform] { if (ComponentTransform.OwningComp != nullptr) { AActor* OwnerPtr = ComponentTransform.OwningComp->GetOwner(); if (ComponentTransform.bHasValidTransform) { ComponentTransform.OwningComp->MoveComponent(ComponentTransform.NewTranslation, ComponentTransform.NewRotation, false, NULL, MOVECOMP_SkipPhysicsMove); } if (IsValid(OwnerPtr)) { OwnerPtr->CheckStillInWorld(); } } if (ComponentTransform.OwningComp != nullptr) { if (ComponentTransform.WakeEvent != Chaos::EWakeEventEntry::None) { ComponentTransform.OwningComp->DispatchWakeEvents(ComponentTransform.WakeEvent == EWakeEventEntry::Awake ? ESleepEvent::SET_Wakeup : ESleepEvent::SET_Sleep, NAME_None); } } };
2721   Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE && UE_AUTORTFM
2722     Объявляет — static FName TransactionalWorkName("FPhysScene_Chaos::OnSyncBodies");
2723     Вызывает UE::RemoteExecutor::ExecuteTransactional(TransactionalWorkName, DoWorkCallback)
2724     Ветка препроцессора — #else
2725       Вызывает DoWorkCallback()
```

<a id="sym-1344923"></a>

## FPhysScene_Chaos::OnSyncBodies::FDispatcher::operator ()

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 2463 · function

```
void FPhysScene_Chaos::OnSyncBodies::FDispatcher::operator ()(FSingleParticlePhysicsProxy * Proxy)
```

AST · строки 2463–2514

```
2465 Вызывает SCOPE_CYCLE_COUNTER(STAT_SyncBodiesSingleParticlePhysicsProxy)
2466 Объявляет — FPBDRigidParticle* DirtyParticle = Proxy->GetRigidParticleUnsafe();
2468 Если (FBodyInstance* BodyInstance = ChaosInterface::GetUserData(*(Proxy->GetParticle_LowLevel())))
2470   Вызывает SCOPE_CYCLE_UOBJECT(Component, GEmitSyncBodiesUObjectStats ? BodyInstance->OwnerComponent.Get() : nullptr)
2473   Если (!BodyInstance->bUpdateKinematicFromSimulation && BodyInstance->IsInstanceSimulatingPhysics() == false)
2475     Завершает вызов без значения
2478   Если (UPrimitiveComponent* OwnerComponent = BodyInstance->OwnerComponent.Get())
2480     Объявляет — bool bPendingMove = false;
2481     Объявляет — FRigidTransform3 NewTransform(DirtyParticle->X(), DirtyParticle->R());
2483     Если (!NewTransform.EqualsNoScale(OwnerComponent->GetComponentTransform()))
2485       Если (BodyInstance->InstanceBodyIndex == INDEX_NONE)
2488         Записывает в bPendingMove значение true
2489         Объявляет — const FVector MoveBy = NewTransform.GetLocation() - OwnerComponent->GetComponentTransform().GetLocation();
2490         Объявляет — const FQuat NewRotation = NewTransform.GetRotation();
2491         Вызывает PendingTransforms.Add(FPhysScenePendingComponentTransform_Chaos(OwnerComponent, MoveBy, NewRotation, Proxy->GetWakeEvent()))
2495       Если (bLockSceneOnlyToUpdateAcc)
2497         Объявляет — FScopedSceneLock_Chaos SceneLock(PhysScene, EPhysicsInterfaceScopedLockType::Write);
2498         Вызывает PhysScene->UpdateActorInAccelerationStructure(BodyInstance->GetPhysicsActor())
2500       Иначе
2502         Вызывает PhysScene->UpdateActorInAccelerationStructure(BodyInstance->GetPhysicsActor())
2507     Если (Proxy->GetWakeEvent() != Chaos::EWakeEventEntry::None && !bPendingMove)
2509       Вызывает PendingTransforms.Add(FPhysScenePendingComponentTransform_Chaos(OwnerComponent, Proxy->GetWakeEvent()))
2511     Вызывает Proxy->ClearEvents()
```

<a id="sym-1344924"></a>

## FPhysScene_Chaos::OnSyncBodies::FDispatcher::operator ()

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 2516 · function

```
void FPhysScene_Chaos::OnSyncBodies::FDispatcher::operator ()(FJointConstraintPhysicsProxy * Proxy)
```

AST · строки 2516–2553

```
2518 Вызывает SCOPE_CYCLE_COUNTER(STAT_SyncBodiesJointConstraintPhysicsProxy)
2519 Объявляет — Chaos::FJointConstraint* Constraint = Proxy->GetConstraint();
2521 Если (Constraint->GetOutputData().bIsBreaking)
2523   Если (FConstraintInstanceBase* ConstraintInstance = (Constraint) ? FPhysicsUserData_Chaos::Get<FConstraintInstanceBase>(Constraint->GetUserData()) : nullptr)
2525     Объявляет — FConstraintBrokenDelegateWrapper CBD(ConstraintInstance);
2526     Вызывает CBD.DispatchOnBroken()
2529   Записывает в Constraint->GetOutputData().bIsBreaking значение false
2532 Если (Constraint->GetOutputData().bIsViolating)
2534   Если (FConstraintInstanceBase* ConstraintInstance = (Constraint) ? FPhysicsUserData_Chaos::Get<FConstraintInstanceBase>(Constraint->GetUserData()) : nullptr)
2536     Объявляет — FConstraintViolatedDelegateWrapper CVD(ConstraintInstance);
2537     Вызывает CVD.DispatchOnViolated(Constraint->GetOutputData().LinearViolation, Constraint->GetOutputData().AngularViolation)
2540   Записывает в Constraint->GetOutputData().bIsViolating значение false
2543 Если (Constraint->GetOutputData().bDriveTargetChanged)
2545   Если (FConstraintInstanceBase* ConstraintInstance = (Constraint) ? FPhysicsUserData_Chaos::Get<FConstraintInstanceBase>(Constraint->GetUserData()) : nullptr)
2547     Объявляет — FPlasticDeformationDelegateWrapper CPD(ConstraintInstance);
2548     Вызывает CPD.DispatchPlasticDeformation()
2551   Записывает в Constraint->GetOutputData().bDriveTargetChanged значение false
```

<a id="sym-1344925"></a>

## FPhysScene_Chaos::OnSyncBodies::FDispatcher::operator ()

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 2555 · function

```
void FPhysScene_Chaos::OnSyncBodies::FDispatcher::operator ()(FGeometryCollectionPhysicsProxy * Proxy)
```

AST · строки 2555–2569

```
2557 Если (Proxy && Outer->GetSpacialAcceleration())
2559   Если (bLockSceneOnlyToUpdateAcc)
2561     Объявляет — FScopedSceneLock_Chaos SceneLock(PhysScene, EPhysicsInterfaceScopedLockType::Write);
2562     Вызывает UpdateAccelerationStructureFromGeometryCollectionProxy(*Proxy, *Outer->GetSpacialAcceleration())
2564   Иначе
2566     Вызывает UpdateAccelerationStructureFromGeometryCollectionProxy(*Proxy, *Outer->GetSpacialAcceleration())
```

<a id="sym-1344926"></a>

## FPhysScene_Chaos::OnSyncBodies::FDispatcher::operator ()

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 2571 · function

```
void FPhysScene_Chaos::OnSyncBodies::FDispatcher::operator ()(FClusterUnionPhysicsProxy * Proxy)
```

AST · строки 2571–2661

```
2573 Вызывает SCOPE_CYCLE_COUNTER(STAT_SyncBodiesClusterUnionPhysicsProxy)
2574 Объявляет — FLockedWritePhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockWrite({});
2575 Объявляет — Chaos::FPhysicsObjectHandle Handle = Proxy->GetPhysicsObjectHandle();
2578 Объявляет — FClusterUnionPhysicsProxy::FExternalParticle* DirtyParticle = Proxy->GetParticle_External();
2584 Если (UClusterUnionComponent* ParentComponent = Outer->GetOwningComponent<UClusterUnionComponent>(Proxy))
2586   Объявляет — const FRigidTransform3 NewTransform(DirtyParticle->X(), DirtyParticle->R());
2588   Объявляет — bool bHasMoved = false;
2589   Если (!NewTransform.EqualsNoScale(ParentComponent->GetComponentTransform()))
2591     Записывает в bHasMoved значение true
2592     Объявляет — const FVector MoveBy = NewTransform.GetLocation() - ParentComponent->GetComponentTransform().GetLocation();
2593     Вызывает PendingTransforms.Add(FPhysScenePendingComponentTransform_Chaos(ParentComponent, MoveBy, NewTransform.GetRotation(), DirtyParticle->GetWakeEvent()))
2596   Если (DirtyParticle->GetWakeEvent() != Chaos::EWakeEventEntry::None && !bHasMoved)
2598     Вызывает PendingTransforms.Add(FPhysScenePendingComponentTransform_Chaos(ParentComponent, DirtyParticle->GetWakeEvent()))
2601   Если (bHasMoved || !bGClusterUnionSyncBodiesMoveNewComponents)
2603     Вызывает ParentComponent->SyncClusterUnionFromProxy(NewTransform, nullptr)
2605   Иначе
2609     Объявляет — TArray<TTuple<UPrimitiveComponent*, FTransform>> NewComponents;
2610     Вызывает ParentComponent->SyncClusterUnionFromProxy(NewTransform, &NewComponents)
2612     Перебор — for (TTuple<UPrimitiveComponent*, FTransform>& NewComponentTuple : NewComponents)
2614       Объявляет — UPrimitiveComponent* NewComponent = NewComponentTuple.Get<0>();
2615       Объявляет — const FTransform& NewComponentTransform = NewComponentTuple.Get<1>();
2616       Объявляет — const FVector NewComponentCurrentLocation = NewComponent->GetComponentLocation();
2617       Объявляет — const FVector NewComponentDelta = NewComponentTransform.GetLocation() - NewComponentCurrentLocation;
2619       Вызывает PendingTransforms.Add(FPhysScenePendingComponentTransform_Chaos(NewComponent, NewComponentDelta, NewComponentTransform.GetRotation(), DirtyParticle->GetWakeEvent()))
2625   Объявляет — bool bShouldBeInSQ = false;
2627   Если (FImplicitObjectRef GeometryRef = DirtyParticle->GetGeometry())
2629     Если (FImplicitObjectUnion* Union = GeometryRef->AsA<FImplicitObjectUnion>())
2631       Записывает в bShouldBeInSQ значение (Union->GetNumRootObjects() > 0)
2635   Если (bLockSceneOnlyToUpdateAcc)
2637     Объявляет — FScopedSceneLock_Chaos SceneLock(PhysScene, EPhysicsInterfaceScopedLockType::Write);
2638     Если (bShouldBeInSQ)
2640       Вызывает Interface->AddToSpatialAcceleration({ &Handle, 1 }, Outer->GetSpacialAcceleration())
2642     Иначе
2644       Вызывает Interface->RemoveFromSpatialAcceleration({ &Handle, 1 }, Outer->GetSpacialAcceleration())
2647   Иначе
2649     Если (bShouldBeInSQ)
2651       Вызывает Interface->AddToSpatialAcceleration({ &Handle, 1 }, Outer->GetSpacialAcceleration())
2653     Иначе
2655       Вызывает Interface->RemoveFromSpatialAcceleration({ &Handle, 1 }, Outer->GetSpacialAcceleration())
2659   Вызывает DirtyParticle->ClearEvents()
```

<a id="sym-1344927"></a>

## FPhysScene_Chaos::OnSyncBodies::__anone218fcbc0702

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 2666 · function

```
FPhysScene_Chaos::OnSyncBodies::__anone218fcbc0702()
```

Лямбда AST · строки 2666–2684

```
2665 Захват лямбды — [this, Solver, &Dispatcher]
2667 Если (bLockSceneOnlyToUpdateAcc)
2669   Записывает в Dispatcher.Outer значение this
2670   Записывает в Dispatcher.PhysScene значение this
2671   Записывает в Dispatcher.Solver значение Solver
2672   Вызывает Solver->PullPhysicsStateForEachDirtyProxy_External(Dispatcher)
2674 Иначе
2676   Вызывает FPhysicsCommand::ExecuteWrite(this, [this, Solver, &Dispatcher](FPhysScene* PhysScene) { Dispatcher.Outer = this; Dispatcher.PhysScene = PhysScene; Dispatcher.Solver = Solver; Solver->PullPhysicsStateForEachDirtyProxy_External(Dispatcher); })
```

<a id="sym-1344928"></a>

## FPhysScene_Chaos::OnSyncBodies::__anone218fcbc0702::__anone218fcbc0802

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 2677 · function

```
FPhysScene_Chaos::OnSyncBodies::__anone218fcbc0702::__anone218fcbc0802(FPhysScene* PhysScene)
```

Лямбда AST · строки 2677–2682

```
2676 Захват лямбды — [this, Solver, &Dispatcher]
2678 Записывает в Dispatcher.Outer значение this
2679 Записывает в Dispatcher.PhysScene значение PhysScene
2680 Записывает в Dispatcher.Solver значение Solver
2681 Вызывает Solver->PullPhysicsStateForEachDirtyProxy_External(Dispatcher)
```

<a id="sym-1344929"></a>

## FPhysScene_Chaos::OnSyncBodies::__anone218fcbc0902

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 2696 · function

```
FPhysScene_Chaos::OnSyncBodies::__anone218fcbc0902
```

Лямбда AST · строки 2696–2719

```
2695 Захват лямбды — [this, &ComponentTransform]
2697 Если (ComponentTransform.OwningComp != nullptr)
2699   Объявляет — AActor* OwnerPtr = ComponentTransform.OwningComp->GetOwner();
2701   Если (ComponentTransform.bHasValidTransform)
2703     Вызывает ComponentTransform.OwningComp->MoveComponent(ComponentTransform.NewTranslation, ComponentTransform.NewRotation, false, NULL, MOVECOMP_SkipPhysicsMove)
2706   Если (IsValid(OwnerPtr))
2708     Вызывает OwnerPtr->CheckStillInWorld()
2712 Если (ComponentTransform.OwningComp != nullptr)
2714   Если (ComponentTransform.WakeEvent != Chaos::EWakeEventEntry::None)
2716     Вызывает ComponentTransform.OwningComp->DispatchWakeEvents(ComponentTransform.WakeEvent == EWakeEventEntry::Awake ? ESleepEvent::SET_Wakeup : ESleepEvent::SET_Sleep, NAME_None)
```

<a id="sym-1344930"></a>

## FPhysScene_Chaos::AddSpringConstraint

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 2731 · function

```
FPhysicsConstraintHandle FPhysScene_Chaos::AddSpringConstraint(const TArray<TPair<FPhysicsActorHandle,FPhysicsActorHandle>> & Constraint)
```

Возвращает результат FPhysicsConstraintHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2731–2735

```
2734 Возвращает FPhysicsConstraintHandle()
```

<a id="sym-1344931"></a>

## FPhysScene_Chaos::RemoveSpringConstraint

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 2737 · function

```
void FPhysScene_Chaos::RemoveSpringConstraint(const FPhysicsConstraintHandle & Constraint)
```

AST · строки 2737–2740

```
2738 Пустое тело функции.
```

<a id="sym-1344932"></a>

## FConstraintBrokenDelegateWrapper::FConstraintBrokenDelegateWrapper

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 2742 · function

```
FConstraintBrokenDelegateWrapper::FConstraintBrokenDelegateWrapper(FConstraintInstanceBase * ConstraintInstance)
```

AST · строки 2742–2747

```
2743 Инициализирует — : OnConstraintBrokenDelegate(ConstraintInstance->OnConstraintBrokenDelegate) , ConstraintIndex(ConstraintInstance->ConstraintIndex)
2745 Пустое тело функции.
```

<a id="sym-1344933"></a>

## FConstraintBrokenDelegateWrapper::DispatchOnBroken

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 2749 · function

```
void FConstraintBrokenDelegateWrapper::DispatchOnBroken()
```

Передаёт управление OnConstraintBrokenDelegate.ExecuteIfBound с аргументами ConstraintIndex. Сам вызов записан как отдельная инструкция.

AST · строки 2749–2752

```
2751 Вызывает OnConstraintBrokenDelegate.ExecuteIfBound(ConstraintIndex)
```

<a id="sym-1344934"></a>

## FConstraintViolatedDelegateWrapper::FConstraintViolatedDelegateWrapper

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 2754 · function

```
FConstraintViolatedDelegateWrapper::FConstraintViolatedDelegateWrapper(FConstraintInstanceBase * ConstraintInstance)
```

AST · строки 2754–2757

```
2755 Инициализирует — : OnConstraintViolatedDelegate(ConstraintInstance->OnConstraintViolatedDelegate) , ConstraintIndex(ConstraintInstance->ConstraintIndex)
2757 Пустое тело функции.
```

<a id="sym-1344935"></a>

## FConstraintViolatedDelegateWrapper::DispatchOnViolated

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 2759 · function

```
void FConstraintViolatedDelegateWrapper::DispatchOnViolated(const float LinearViolation,const float AngularViolation)
```

Передаёт управление OnConstraintViolatedDelegate.ExecuteIfBound с аргументами ConstraintIndex, LinearViolation, AngularViolation. Сам вызов записан как отдельная инструкция.

AST · строки 2759–2762

```
2761 Вызывает OnConstraintViolatedDelegate.ExecuteIfBound(ConstraintIndex, LinearViolation, AngularViolation)
```

<a id="sym-1344936"></a>

## FPlasticDeformationDelegateWrapper::FPlasticDeformationDelegateWrapper

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 2764 · function

```
FPlasticDeformationDelegateWrapper::FPlasticDeformationDelegateWrapper(FConstraintInstanceBase * ConstraintInstance)
```

AST · строки 2764–2769

```
2765 Инициализирует — : OnPlasticDeformationDelegate(ConstraintInstance->OnPlasticDeformationDelegate) , ConstraintIndex(ConstraintInstance->ConstraintIndex)
2767 Пустое тело функции.
```

<a id="sym-1344937"></a>

## FPlasticDeformationDelegateWrapper::DispatchPlasticDeformation

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 2771 · function

```
void FPlasticDeformationDelegateWrapper::DispatchPlasticDeformation()
```

Передаёт управление OnPlasticDeformationDelegate.ExecuteIfBound с аргументами ConstraintIndex. Сам вызов записан как отдельная инструкция.

AST · строки 2771–2774

```
2773 Вызывает OnPlasticDeformationDelegate.ExecuteIfBound(ConstraintIndex)
```

<a id="sym-1344938"></a>

## FPhysScene_Chaos::ResimNFrames

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 2776 · function

```
void FPhysScene_Chaos::ResimNFrames(const int32 NumFramesRequested)
```

AST · строки 2776–2824

```
2780 Ветка препроцессора — #if 0
2781   Вызывает QUICK_SCOPE_CYCLE_COUNTER(ResimNFrames)
2782   Объявляет — using namespace Chaos;
2783   Объявляет — auto Solver = GetSolver();
2784   Если (FRewindData* RewindData = Solver->GetRewindData())
2786     Объявляет — const int32 FramesSaved = RewindData->GetFramesSaved() - 2;
2787     Объявляет — const int32 NumFrames = FMath::Min(NumFramesRequested,FramesSaved);
2788     Если (NumFrames > 0)
2790       Объявляет — const int32 LatestFrame = RewindData->CurrentFrame();
2791       Объявляет — const int32 FirstFrame = LatestFrame - NumFrames;
2792       Если (ensure(Solver->GetRewindData()->RewindToFrame(FirstFrame)))
2795         Объявляет — const auto PreThreading = Solver->GetThreadingMode();
2796         Вызывает Solver->SetThreadingMode_External(EThreadingModeTemp::SingleThread)
2797         Цикл — for(int Frame = FirstFrame; Frame < LatestFrame; ++Frame)
2799           Вызывает Solver->AdvanceAndDispatch_External(RewindData->GetDeltaTimeForFrame(Frame))
2800           Вызывает Solver->UpdateGameThreadStructures()
2803         Вызывает Solver->SetThreadingMode_External(PreThreading)
2805         Ветка препроцессора — #if !UE_BUILD_SHIPPING
2806           Объявляет — const TArray<FDesyncedParticleInfo> DesyncedParticles = Solver->GetRewindData()->ComputeDesyncInfo();
2807           Если (DesyncedParticles.Num())
2809             Вызывает UE_LOGF(LogChaos,Log,"Resim had %d desyncs",DesyncedParticles.Num())
2810             Перебор — for(const FDesyncedParticleInfo& Info : DesyncedParticles)
2812               Объявляет — const FBodyInstance* BI = ChaosInterface::GetUserData(Info.Particle);
2813               Объявляет — const FBox Bounds = BI->GetBodyBounds();
2814               Объявляет — FVector Center,Extents;
2815               Вызывает Bounds.GetCenterAndExtents(Center,Extents)
2816               Вызывает DrawDebugBox(GetOwningWorld(),Center,Extents,FQuat::Identity, Info.MostDesynced == ESyncState::HardDesync ? FColor::Red : FColor::Yellow, /*bPersistentLines=*/ false, /*LifeTime=*/ 3)
```

<a id="sym-1344939"></a>

## FPhysScene_Chaos::EnableAsyncPhysicsTickCallback

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 2826 · function

```
void FPhysScene_Chaos::EnableAsyncPhysicsTickCallback()
```

AST · строки 2826–2832

```
2828 Если (AsyncPhysicsTickCallback == nullptr)
2830   Записывает в AsyncPhysicsTickCallback значение SceneSolver->CreateAndRegisterSimCallbackObject_External<FAsyncPhysicsTickCallback>()
```

<a id="sym-1344940"></a>

## FPhysScene_Chaos::RegisterAsyncPhysicsTickComponent

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 2834 · function

```
void FPhysScene_Chaos::RegisterAsyncPhysicsTickComponent(UActorComponent * Component)
```

AST · строки 2834–2838

```
2836 Вызывает EnableAsyncPhysicsTickCallback()
2837 Вызывает AsyncPhysicsTickCallback->AsyncPhysicsTickComponents.Add(Component)
```

<a id="sym-1344941"></a>

## FPhysScene_Chaos::UnregisterAsyncPhysicsTickComponent

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 2840 · function

```
void FPhysScene_Chaos::UnregisterAsyncPhysicsTickComponent(UActorComponent * Component)
```

AST · строки 2840–2846

```
2842 Если (AsyncPhysicsTickCallback)
2844   Вызывает AsyncPhysicsTickCallback->AsyncPhysicsTickComponents.Remove(Component)
```

<a id="sym-1344942"></a>

## FPhysScene_Chaos::RegisterAsyncPhysicsTickActor

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 2848 · function

```
void FPhysScene_Chaos::RegisterAsyncPhysicsTickActor(AActor * Actor)
```

AST с фрагментами · строки 2848–2859

```
2850 Вызывает EnableAsyncPhysicsTickCallback()
2852 Объявляет — bool bAlreadyRegistered = false;
2853 Вызывает AsyncPhysicsTickCallback->AsyncPhysicsTickActors.Add(Actor, &bAlreadyRegistered)
2855 Если (!bAlreadyRegistered)
2857   Вызывает UE_LOG(LogChaos, Log, TEXT("RegisterAsyncPhysicsTickActor %s @ 0x%" SIZE_T_x_FMT), *AActor::GetDebugName(Actor), (SIZE_T)Actor)
```

<a id="sym-1344943"></a>

## FPhysScene_Chaos::UnregisterAsyncPhysicsTickActor

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 2861 · function

```
void FPhysScene_Chaos::UnregisterAsyncPhysicsTickActor(AActor * Actor)
```

AST с фрагментами · строки 2861–2872

```
2863 Если (AsyncPhysicsTickCallback)
2865   Если (AsyncPhysicsTickCallback->AsyncPhysicsTickActors.Contains(Actor))
2867     Вызывает UE_LOG(LogChaos, Log, TEXT("UnregisterAsyncPhysicsTickActor %s @ 0x%" SIZE_T_x_FMT), *AActor::GetDebugName(Actor), (SIZE_T)Actor)
2870   Вызывает AsyncPhysicsTickCallback->AsyncPhysicsTickActors.Remove(Actor)
```

<a id="sym-1344944"></a>

## FPhysScene_Chaos::EnqueueAsyncPhysicsCommand

Source/Runtime/Engine/Private/PhysicsEngine/Experimental/PhysScene_Chaos.cpp, строка 2874 · function

```
void FPhysScene_Chaos::EnqueueAsyncPhysicsCommand(int32 PhysicsStep,UObject * OwningObject,const TFunction<void ()> & Command,const bool bEnableResim)
```

AST · строки 2874–2878

```
2876 Вызывает EnableAsyncPhysicsTickCallback()
2877 Вызывает AsyncPhysicsTickCallback->PendingCommands.Add({ PhysicsStep, TWeakObjectPtr<UObject>(OwningObject), Command, bEnableResim })
```

<a id="sym-1344945"></a>

## FExternalSpatialAccelerationPayload::FExternalSpatialAccelerationPayload

Source/Runtime/Engine/Private/PhysicsEngine/ExternalSpatialAccelerationPayload.cpp, строка 14 · function

```
FExternalSpatialAccelerationPayload::FExternalSpatialAccelerationPayload()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-1344946"></a>

## FExternalSpatialAccelerationPayload::Initialize

Source/Runtime/Engine/Private/PhysicsEngine/ExternalSpatialAccelerationPayload.cpp, строка 18 · function

```
void FExternalSpatialAccelerationPayload::Initialize(TObjectKey<UPrimitiveComponent> InComponent,int32 InBoneId)
```

AST · строки 18–27

```
20 Записывает в Component значение InComponent
21 Записывает в BoneId значение InBoneId
23 Если (Chaos::FGeometryParticle* Particle = GetExternalGeometryParticle_ExternalThread())
25   Записывает в CachedUniqueIdx значение Particle->UniqueIdx()
```

<a id="sym-1344947"></a>

## FExternalSpatialAccelerationPayload::Initialize

Source/Runtime/Engine/Private/PhysicsEngine/ExternalSpatialAccelerationPayload.cpp, строка 30 · function

```
void FExternalSpatialAccelerationPayload::Initialize(TObjectKey<UPrimitiveComponent> InComponent,int32 InBoneId,const Chaos::FUniqueIdx & UniqueIdx)
```

AST · строки 30–35

```
32 Записывает в Component значение InComponent
33 Записывает в BoneId значение InBoneId
34 Записывает в CachedUniqueIdx значение UniqueIdx
```

<a id="sym-1344948"></a>

## FExternalSpatialAccelerationPayload::GetExternalGeometryParticle_ExternalThread

Source/Runtime/Engine/Private/PhysicsEngine/ExternalSpatialAccelerationPayload.cpp, строка 38 · function

```
Chaos::FGeometryParticle * FExternalSpatialAccelerationPayload::GetExternalGeometryParticle_ExternalThread() const
```

AST · строки 38–53

```
40 Если (UPrimitiveComponent* ValidComponent = Component.ResolveObjectPtr())
42   Если (!ValidComponent->HasValidPhysicsState())
44     Возвращает nullptr
47   Объявляет — Chaos::FPhysicsObjectHandle Handle = ValidComponent->GetPhysicsObjectById(BoneId);
48   Объявляет — FLockedReadPhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockRead(Handle);
49   Возвращает Interface->GetParticle(Handle)
52 Возвращает nullptr
```

<a id="sym-1344949"></a>

## FExternalSpatialAccelerationPayload::UniqueIdx

Source/Runtime/Engine/Private/PhysicsEngine/ExternalSpatialAccelerationPayload.cpp, строка 55 · function

```
Chaos::FUniqueIdx FExternalSpatialAccelerationPayload::UniqueIdx() const
```

AST · строки 55–58

```
57 Возвращает CachedUniqueIdx
```

<a id="sym-1344950"></a>

## FExternalSpatialAccelerationPayload::Serialize

Source/Runtime/Engine/Private/PhysicsEngine/ExternalSpatialAccelerationPayload.cpp, строка 60 · function

```
void FExternalSpatialAccelerationPayload::Serialize(Chaos::FChaosArchive & Ar)
```

AST · строки 60–63

```
61 Пустое тело функции.
```

<a id="sym-1344951"></a>

## FExternalSpatialAccelerationPayload::DebugDraw

Source/Runtime/Engine/Private/PhysicsEngine/ExternalSpatialAccelerationPayload.cpp, строка 66 · function

```
void FExternalSpatialAccelerationPayload::DebugDraw(const bool bExternal,const bool bHit) const
```

AST · строки 66–75

```
68 Если (bExternal)
70   Если (Chaos::FGeometryParticle* ExternalGeometryParticle = GetExternalGeometryParticle_ExternalThread())
72     Вызывает Chaos::DebugDraw::DrawParticleShapes(Chaos::FRigidTransform3(), ExternalGeometryParticle, bHit ? FColor::Red : FColor::Green)
```

<a id="sym-1344952"></a>

## GetTypeHash

Source/Runtime/Engine/Private/PhysicsEngine/ExternalSpatialAccelerationPayload.cpp, строка 78 · function

```
uint32 GetTypeHash(const FExternalSpatialAccelerationPayload & Payload)
```

AST · строки 78–83

```
80 Объявляет — const uint32 ComponentHash = GetTypeHash(Payload.Component);
81 Объявляет — const uint32 BoneIdHash = GetTypeHash(Payload.BoneId);
82 Возвращает HashCombine(ComponentHash, BoneIdHash)
```

<a id="sym-1344953"></a>

## ImmediatePhysics::CreateDefaultGeometry

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsAdapters.cpp, строка 30 · function

```
bool ImmediatePhysics::CreateDefaultGeometry(const FVector & Scale,Chaos::FReal & OutMass,Chaos::FVec3 & OutInertia,Chaos::FRigidTransform3 & OutCoMTransform,Chaos::FImplicitObjectPtr & OutGeom,TArray<TUniquePtr<Chaos::FPerShapeData>> & OutShapes)
```

AST · строки 30–51

```
32 Объявляет — using namespace Chaos;
34 Объявляет — const FReal Mass = 1.0f;
35 Объявляет — const FReal Radius = 1.0f * Scale.GetMax();
37 Объявляет — Chaos::FImplicitObjectPtr ImplicitSphere = MakeImplicitObjectPtr<Chaos::FImplicitSphere3>(FVec3(0), Radius);
38 Объявляет — TUniquePtr<FPerShapeData> NewShape = Chaos::FShapeInstance::Make(OutShapes.Num(), ImplicitSphere);
39 Вызывает NewShape->UpdateShapeBounds(FTransform::Identity)
40 Вызывает NewShape->SetUserData(nullptr)
41 Вызывает NewShape->SetQueryEnabled(false)
42 Вызывает NewShape->SetSimEnabled(false)
44 Записывает в OutMass значение Mass
45 Записывает в OutInertia значение Chaos::FSphere::GetInertiaTensor(Mass, Radius).GetDiagonal()
46 Записывает в OutCoMTransform значение FTransform::Identity
47 Вызывает OutShapes.Emplace(MoveTemp(NewShape))
48 Записывает в OutGeom значение MoveTemp(ImplicitSphere)
50 Возвращает true
```

<a id="sym-1344954"></a>

## ImmediatePhysics::CloneWrappedGeometry

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsAdapters.cpp, строка 55 · function

```
Chaos::FImplicitObjectPtr ImmediatePhysics::CloneWrappedGeometry(const Chaos::FImplicitObject * Geom,TArray<TUniquePtr<Chaos::FPerShapeData>> & OutShapes)
```

AST · строки 55–86

```
57 Объявляет — using namespace Chaos;
59 Объявляет — EImplicitObjectType GeomType = GetInnerType(Geom->GetCollisionType());
60 Объявляет — bool bIsInstanced = IsInstanced(Geom->GetCollisionType());
61 Объявляет — bool bIsScaled = IsScaled(Geom->GetCollisionType());
64 Если (GeomType == ImplicitObjectType::Transformed)
66   Объявляет — const TImplicitObjectTransformed<FReal, 3>* SrcTransformed = Geom->template GetObject<const TImplicitObjectTransformed<FReal, 3>>();
67   Если ((SrcTransformed != nullptr) && (SrcTransformed->GetTransformedObject()->GetType() == ImplicitObjectType::HeightField))
69     Объявляет — FImplicitObject* InnerGeom = const_cast<FImplicitObject*>(SrcTransformed->GetTransformedObject());
70     Возвращает MakeImplicitObjectPtr<Chaos::TImplicitObjectTransformed<FReal, 3, false>>(InnerGeom, SrcTransformed->GetTransform())
75 Если (bIsInstanced && (GeomType == ImplicitObjectType::TriangleMesh))
77   Объявляет — const TImplicitObjectInstanced<FTriangleMeshImplicitObject>* SrcInstanced = Geom->template GetObject<const TImplicitObjectInstanced<FTriangleMeshImplicitObject>>();
78   Если (SrcInstanced != nullptr)
80     Объявляет — const TImplicitObjectInstanced<FTriangleMeshImplicitObject>::ObjectType InnerGeom = SrcInstanced->Object();
81     Возвращает MakeImplicitObjectPtr<TImplicitObjectInstanced<FTriangleMeshImplicitObject>>(InnerGeom)
85 Возвращает nullptr
```

<a id="sym-1344955"></a>

## ImmediatePhysics::CloneWrappedGeometry

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsAdapters.cpp, строка 89 · function

```
bool ImmediatePhysics::CloneWrappedGeometry(const FBodyInstance * BodyInstance,EActorType ActorType,const FVector & Scale,Chaos::FReal & OutMass,Chaos::FVec3 & OutInertia,Chaos::FRigidTransform3 & OutCoMTransform,Chaos::FImplicitObjectPtr & OutGeom,TArray<TUniquePtr<Chaos::FPerShapeData>> & OutShapes)
```

AST · строки 89–105

```
92 Если ((BodyInstance != nullptr) && !BodyInstance->bSimulatePhysics && BodyInstance->GetPhysicsActor())
94   Записывает в OutMass значение 0.0f
95   Записывает в OutInertia значение FVector::ZeroVector
96   Записывает в OutCoMTransform значение FTransform::Identity
97   Записывает в OutGeom значение CloneWrappedGeometry(BodyInstance->GetPhysicsActor()->GetGameThreadAPI().GetGeometry(), OutShapes)
98   Если (OutGeom != nullptr)
100     Возвращает true
104 Возвращает CreateDefaultGeometry(Scale, OutMass, OutInertia, OutCoMTransform, OutGeom, OutShapes)
```

<a id="sym-1344956"></a>

## ImmediatePhysics::CreateGeometry

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsAdapters.cpp, строка 107 · function

```
bool ImmediatePhysics::CreateGeometry(const FBodyInstance * BodyInstance,EActorType ActorType,const FVector & Scale,Chaos::FReal & OutMass,Chaos::FVec3 & OutInertia,Chaos::FRigidTransform3 & OutCoMTransform,Chaos::FImplicitObjectPtr & OutGeom,TArray<TUniquePtr<Chaos::FPerShapeData>> & OutShapes)
```

AST · строки 107–195

```
109 Объявляет — using namespace Chaos;
111 Записывает в OutMass значение 0.0f
112 Записывает в OutInertia значение FVector::ZeroVector
113 Записывает в OutCoMTransform значение FTransform::Identity
117 Если ((BodyInstance == nullptr) || (BodyInstance->BodySetup == nullptr) || (BodyInstance->BodySetup->CollisionTraceFlag == ECollisionTraceFlag::CTF_UseComplexAsSimple))
119   Возвращает CloneWrappedGeometry(BodyInstance, ActorType, Scale, OutMass, OutInertia, OutCoMTransform, OutGeom, OutShapes)
122 Объявляет — UBodySetup* BodySetup = BodyInstance->GetBodySetup();
125 Объявляет — FBodyCollisionData BodyCollisionData;
127 Объявляет — const Chaos::Filter::FShapeFilterData ShapeFilterData = Chaos::Filter::FShapeFilterBuilder::BuildBlockAll(EFilterFlags::All);
128 Записывает в BodyCollisionData.CollisionFilterData.SimpleShapeFilterData значение ShapeFilterData
129 Записывает в BodyCollisionData.CollisionFilterData.ComplexShapeFilterData значение ShapeFilterData
130 Записывает в BodyCollisionData.CollisionFlags.bEnableSimCollisionSimple значение true
131 Записывает в BodyCollisionData.CollisionFlags.bEnableQueryCollision значение false
133 Вызывает BodyInstance->BuildBodyCollisionFlags(BodyCollisionData.CollisionFlags, BodyInstance->GetCollisionEnabled(), BodyInstance->BodySetup->GetCollisionTraceFlag() == CTF_UseComplexAsSimple)
135 Объявляет — FGeometryAddParams AddParams;
136 Записывает в AddParams.bDoubleSided значение BodySetup->bDoubleSidedGeometry
137 Записывает в AddParams.CollisionData значение BodyCollisionData
138 Записывает в AddParams.CollisionTraceType значение BodySetup->GetCollisionTraceFlag()
139 Записывает в AddParams.Scale значение Scale
142 Записывает в AddParams.LocalTransform значение FTransform::Identity
143 Записывает в AddParams.WorldTransform значение BodyInstance->GetUnrealWorldTransform()
144 Записывает в AddParams.Geometry значение &BodySetup->AggGeom
145 Записывает в AddParams.TriMeshGeometries значение MakeArrayView(BodySetup->TriMeshGeometries)
147 Объявляет — TArray<Chaos::FImplicitObjectPtr> Geoms;
148 Объявляет — FShapesArray Shapes;
149 Вызывает ChaosInterface::CreateGeometry(AddParams, Geoms, Shapes)
151 Если (Geoms.Num() == 0)
153   Возвращает false
156 Если (ActorType == EActorType::DynamicActor)
160   Объявляет — TArray<bool> bContributesToMass;
161   Вызывает bContributesToMass.Reserve(Shapes.Num())
162   Цикл — for (int32 ShapeIndex = 0; ShapeIndex < Shapes.Num(); ++ShapeIndex)
164     Объявляет — const TUniquePtr<FPerShapeData>& Shape = Shapes[ShapeIndex];
165     Объявляет — const FKShapeElem* ShapeElem = FChaosUserData::Get<FKShapeElem>(Shape->GetUserData());
166     Объявляет — bool bHasMass = ShapeElem && ShapeElem->GetContributeToMass();
167     Вызывает bContributesToMass.Add(bHasMass)
172   Объявляет — const bool bInertaScaleIncludeMass = true;
173   Объявляет — FMassProperties MassProperties = BodyUtils::ComputeMassProperties(BodyInstance, Shapes, bContributesToMass, FTransform::Identity, bInertaScaleIncludeMass);
174   Записывает в OutMass значение MassProperties.Mass
175   Записывает в OutInertia значение MassProperties.InertiaTensor.GetDiagonal()
176   Записывает в OutCoMTransform значение FTransform(MassProperties.RotationOfMass, MassProperties.CenterOfMass)
180 Если (Geoms.Num() == 1)
182   Записывает в OutGeom значение MoveTemp(Geoms[0])
184 Иначе
186   Записывает в OutGeom значение MakeImplicitObjectPtr<FImplicitObjectUnion>(MoveTemp(Geoms))
189 Перебор — for (TUniquePtr<FPerShapeData>& Shape : Shapes)
191   Вызывает OutShapes.Emplace(MoveTemp(Shape))
194 Возвращает true
```

<a id="sym-1344957"></a>

## ImmediatePhysics::MakeStaticActorSetup

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsAdapters.cpp, строка 197 · function

```
FActorSetup ImmediatePhysics::MakeStaticActorSetup(const FBodyInstance * InBodyInstance,const FTransform & InTransform)
```

Возвращает результат MakeActorSetup с аргументами EActorType::StaticActor, InBodyInstance, InTransform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–200

```
199 Возвращает MakeActorSetup(EActorType::StaticActor, InBodyInstance, InTransform)
```

<a id="sym-1344958"></a>

## ImmediatePhysics::MakeKinematicActorSetup

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsAdapters.cpp, строка 202 · function

```
FActorSetup ImmediatePhysics::MakeKinematicActorSetup(const FBodyInstance * InBodyInstance,const FTransform & InTransform)
```

Возвращает результат MakeActorSetup с аргументами EActorType::KinematicActor, InBodyInstance, InTransform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–205

```
204 Возвращает MakeActorSetup(EActorType::KinematicActor, InBodyInstance, InTransform)
```

<a id="sym-1344959"></a>

## ImmediatePhysics::MakeDynamicActorSetup

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsAdapters.cpp, строка 207 · function

```
FActorSetup ImmediatePhysics::MakeDynamicActorSetup(const FBodyInstance * InBodyInstance,const FTransform & InTransform)
```

Возвращает результат MakeActorSetup с аргументами EActorType::DynamicActor, InBodyInstance, InTransform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–210

```
209 Возвращает MakeActorSetup(EActorType::DynamicActor, InBodyInstance, InTransform)
```

<a id="sym-1344960"></a>

## ImmediatePhysics::MakeActorSetup

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsAdapters.cpp, строка 212 · function

```
FActorSetup ImmediatePhysics::MakeActorSetup(EActorType InActorType,const FBodyInstance * InBodyInstance,const FTransform & InTransform)
```

AST · строки 212–262

```
214 Объявляет — FActorSetup ActorSetup;
215 Записывает в ActorSetup.ActorType значение InActorType
216 Записывает в ActorSetup.Transform значение InTransform
218 Объявляет — Chaos::FReal BodyMass = 0.0f;
219 Объявляет — Chaos::FVec3 BodyInertia = Chaos::FVec3::OneVector;
220 Объявляет — Chaos::FRigidTransform3 BodyCoMTransform = Chaos::FRigidTransform3::Identity;
221 Объявляет — Chaos::FImplicitObjectPtr BodyGeom;
222 Объявляет — TArray<TUniquePtr<Chaos::FPerShapeData>> BodyShapes;
223 Объявляет — bool bHasGeometry = CreateGeometry(InBodyInstance, InActorType, InTransform.GetScale3D(), BodyMass, BodyInertia, BodyCoMTransform, BodyGeom, BodyShapes);
224 Если (!bHasGeometry)
226   Возвращает MoveTemp(ActorSetup)
229 Записывает в ActorSetup.Geometry значение MoveTemp(BodyGeom)
230 Записывает в ActorSetup.Shapes значение MoveTemp(BodyShapes)
231 Записывает в ActorSetup.Material значение MakeUnique<Chaos::FChaosPhysicsMaterial>()
233 Записывает в ActorSetup.Mass значение BodyMass
234 Записывает в ActorSetup.Inertia значение BodyInertia
235 Записывает в ActorSetup.CoMTransform значение BodyCoMTransform
237 Если (InBodyInstance != nullptr)
239   Записывает в ActorSetup.LinearDamping значение InBodyInstance->LinearDamping
240   Записывает в ActorSetup.AngularDamping значение InBodyInstance->AngularDamping
242   Записывает в ActorSetup.CollisionEnabled значение InBodyInstance->GetCollisionEnabled()
243   Записывает в ActorSetup.GravityGroupIndex значение InBodyInstance->GravityGroupIndex
244   Записывает в ActorSetup.bInertiaConditioningEnabled значение InBodyInstance->IsInertiaConditioningEnabled()
245   Записывает в ActorSetup.bEnableGravity значение InBodyInstance->bEnableGravity
246   Записывает в ActorSetup.bUpdateKinematicFromSimulation значение InBodyInstance->bUpdateKinematicFromSimulation
247   Записывает в ActorSetup.bGyroscopicTorqueEnabled значение InBodyInstance->bGyroscopicTorqueEnabled
251   Если (IsInGameThread())
253     Если (UPhysicalMaterial* SimplePhysMat = InBodyInstance->GetSimplePhysicalMaterial())
255       Записывает в ActorSetup.Material->Friction значение SimplePhysMat->Friction
256       Записывает в ActorSetup.Material->Restitution значение SimplePhysMat->Restitution
261 Возвращает MoveTemp(ActorSetup)
```

<a id="sym-1344961"></a>

## ImmediatePhysics::ConvertToJointMotionType

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsAdapters.cpp, строка 272 · function

```
Chaos::EJointMotionType ImmediatePhysics::ConvertToJointMotionType(ELinearConstraintMotion InType)
```

AST · строки 272–281

```
274 Выбор ветви — switch (InType)
276   Ветка ELinearConstraintMotion::LCM_Free
276     Возвращает Chaos::EJointMotionType::Free
277   Ветка ELinearConstraintMotion::LCM_Limited
277     Возвращает Chaos::EJointMotionType::Limited
278   Ветка ELinearConstraintMotion::LCM_Locked
278     Возвращает Chaos::EJointMotionType::Locked
279   Ветка default
279     Вызывает ensure(false)
279     Возвращает Chaos::EJointMotionType::Locked
```

<a id="sym-1344962"></a>

## ImmediatePhysics::ConvertToJointMotionType

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsAdapters.cpp, строка 283 · function

```
Chaos::EJointMotionType ImmediatePhysics::ConvertToJointMotionType(EAngularConstraintMotion InType)
```

AST · строки 283–292

```
285 Выбор ветви — switch (InType)
287   Ветка EAngularConstraintMotion::ACM_Free
287     Возвращает Chaos::EJointMotionType::Free
288   Ветка EAngularConstraintMotion::ACM_Limited
288     Возвращает Chaos::EJointMotionType::Limited
289   Ветка EAngularConstraintMotion::ACM_Locked
289     Возвращает Chaos::EJointMotionType::Locked
290   Ветка default
290     Вызывает ensure(false)
290     Возвращает Chaos::EJointMotionType::Locked
```

<a id="sym-1344963"></a>

## ImmediatePhysics::ConvertToPlasticityType

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsAdapters.cpp, строка 294 · function

```
Chaos::EPlasticityType ImmediatePhysics::ConvertToPlasticityType(EConstraintPlasticityType InType)
```

AST · строки 294–303

```
296 Выбор ветви — switch (InType)
298   Ветка EConstraintPlasticityType::CCPT_Free
298     Возвращает Chaos::EPlasticityType::Free
299   Ветка EConstraintPlasticityType::CCPT_Shrink
299     Возвращает Chaos::EPlasticityType::Shrink
300   Ветка EConstraintPlasticityType::CCPT_Grow
300     Возвращает Chaos::EPlasticityType::Grow
301   Ветка default
301     Возвращает Chaos::EPlasticityType::Free
```

<a id="sym-1344964"></a>

## ImmediatePhysics::UpdateJointSettingsFromLinearConstraint

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsAdapters.cpp, строка 305 · function

```
void ImmediatePhysics::UpdateJointSettingsFromLinearConstraint(const FLinearConstraint & Constraint,Chaos::FPBDJointSettings & JointSettings)
```

AST · строки 305–335

```
307 Объявляет — using namespace Chaos;
309 Записывает в JointSettings.LinearMotionTypes[0] значение ConvertToJointMotionType(Constraint.XMotion)
310 Записывает в JointSettings.LinearMotionTypes[1] значение ConvertToJointMotionType(Constraint.YMotion)
311 Записывает в JointSettings.LinearMotionTypes[2] значение ConvertToJointMotionType(Constraint.ZMotion)
313 Записывает в JointSettings.LinearLimit значение Constraint.Limit
314 Записывает в JointSettings.bSoftLinearLimitsEnabled значение Constraint.bSoftConstraint
316 Записывает в JointSettings.SoftLinearStiffness значение Chaos::ConstraintSettings::SoftLinearStiffnessScale() * Constraint.Stiffness
318 Записывает в JointSettings.SoftLinearDamping значение Chaos::ConstraintSettings::SoftLinearDampingScale() * Constraint.Damping
320 Записывает в JointSettings.LinearRestitution значение Constraint.Restitution
321 Записывает в JointSettings.LinearContactDistance значение Constraint.ContactDistance
325 Если (JointSettings.LinearLimit < RB_MinSizeToLockDOF)
327   Цикл — for (int32 AxisIndex = 0; AxisIndex < 3; ++AxisIndex)
329     Если (JointSettings.LinearMotionTypes[AxisIndex] == EJointMotionType::Limited)
331       Записывает в JointSettings.LinearMotionTypes[AxisIndex] значение EJointMotionType::Locked
```

<a id="sym-1344965"></a>

## ImmediatePhysics::UpdateJointSettingsFromConeConstraint

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsAdapters.cpp, строка 339 · function

```
void ImmediatePhysics::UpdateJointSettingsFromConeConstraint(const FConeConstraint & Constraint,Chaos::FPBDJointSettings & JointSettings)
```

AST · строки 339–357

```
341 Записывает в JointSettings.AngularMotionTypes[(int32)Chaos::EJointAngularConstraintIndex::Swing1] значение ConvertToJointMotionType(Constraint.Swing1Motion)
342 Записывает в JointSettings.AngularMotionTypes[(int32)Chaos::EJointAngularConstraintIndex::Swing2] значение ConvertToJointMotionType(Constraint.Swing2Motion)
344 Записывает в JointSettings.AngularLimits[(int32)Chaos::EJointAngularConstraintIndex::Swing1] значение FMath::DegreesToRadians(Constraint.Swing1LimitDegrees)
345 Записывает в JointSettings.AngularLimits[(int32)Chaos::EJointAngularConstraintIndex::Swing2] значение FMath::DegreesToRadians(Constraint.Swing2LimitDegrees)
347 Записывает в JointSettings.bSoftSwingLimitsEnabled значение Constraint.bSoftConstraint
349 Записывает в JointSettings.SoftSwingStiffness значение Chaos::ConstraintSettings::SoftAngularStiffnessScale() * Constraint.Stiffness
351 Записывает в JointSettings.SoftSwingDamping значение Chaos::ConstraintSettings::SoftAngularDampingScale() * Constraint.Damping
354 Записывает в JointSettings.SwingRestitution значение Constraint.Restitution
356 Записывает в JointSettings.SwingContactDistance значение Constraint.ContactDistance
```

<a id="sym-1344966"></a>

## ImmediatePhysics::UpdateJointSettingsFromTwistConstraint

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsAdapters.cpp, строка 359 · function

```
void ImmediatePhysics::UpdateJointSettingsFromTwistConstraint(const FTwistConstraint & Constraint,Chaos::FPBDJointSettings & JointSettings)
```

AST · строки 359–370

```
361 Записывает в JointSettings.AngularMotionTypes[(int32)Chaos::EJointAngularConstraintIndex::Twist] значение ConvertToJointMotionType(Constraint.TwistMotion)
362 Записывает в JointSettings.AngularLimits[(int32)Chaos::EJointAngularConstraintIndex::Twist] значение FMath::DegreesToRadians(Constraint.TwistLimitDegrees)
363 Записывает в JointSettings.bSoftTwistLimitsEnabled значение Constraint.bSoftConstraint
364 Записывает в JointSettings.SoftTwistStiffness значение Chaos::ConstraintSettings::SoftAngularStiffnessScale() * Constraint.Stiffness
366 Записывает в JointSettings.SoftTwistDamping значение Chaos::ConstraintSettings::SoftAngularDampingScale() * Constraint.Damping
368 Записывает в JointSettings.TwistRestitution значение Constraint.Restitution
369 Записывает в JointSettings.TwistContactDistance значение Constraint.ContactDistance
```

<a id="sym-1344967"></a>

## ImmediatePhysics::UpdateJointSettingsFromConstraintProfile

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsAdapters.cpp, строка 373 · function

```
void ImmediatePhysics::UpdateJointSettingsFromConstraintProfile(const FConstraintProfileProperties & Profile,Chaos::FPBDJointSettings & JointSettings)
```

AST · строки 373–422

```
375 Объявляет — using namespace Chaos;
377 Записывает в JointSettings.Stiffness значение ConstraintSettings::JointStiffness()
378 Записывает в JointSettings.LinearProjection значение Profile.bEnableProjection ? Profile.ProjectionLinearAlpha : 0.0f
379 Записывает в JointSettings.AngularProjection значение Profile.bEnableProjection ? Profile.ProjectionAngularAlpha : 0.0f
380 Записывает в JointSettings.ShockPropagation значение Profile.bEnableShockPropagation ? Profile.ShockPropagationAlpha : 0.0f
381 Записывает в JointSettings.TeleportDistance значение Profile.bEnableProjection ? Profile.ProjectionLinearTolerance : -1.0f
382 Записывает в JointSettings.TeleportAngle значение Profile.bEnableProjection ? FMath::DegreesToRadians(Profile.ProjectionAngularTolerance) : -1.0f
384 Записывает в JointSettings.ParentInvMassScale значение Profile.bParentDominates ? (FReal)0 : (FReal)1
386 Записывает в JointSettings.bCollisionEnabled значение !Profile.bDisableCollision
387 Записывает в JointSettings.bProjectionEnabled значение Profile.bEnableProjection
388 Записывает в JointSettings.bShockPropagationEnabled значение Profile.bEnableShockPropagation
389 Записывает в JointSettings.bMassConditioningEnabled значение Profile.bEnableMassConditioning
391 Записывает в JointSettings.bUseLinearSolver значение Profile.bUseLinearJointSolver
392 Если (RBANForceJointSolverType >= 0)
394   Записывает в JointSettings.bUseLinearSolver значение (RBANForceJointSolverType == 0)
397 Вызывает UpdateJointSettingsFromLinearConstraint(Profile.LinearLimit, JointSettings)
398 Вызывает UpdateJointSettingsFromConeConstraint(Profile.ConeLimit, JointSettings)
399 Вызывает UpdateJointSettingsFromTwistConstraint(Profile.TwistLimit, JointSettings)
401 Записывает в JointSettings.LinearSoftForceMode значение (ConstraintSettings::SoftLinearForceMode() == 0) ? EJointForceMode::Acceleration : EJointForceMode::Force
403 Записывает в JointSettings.AngularSoftForceMode значение (ConstraintSettings::SoftAngularForceMode() == 0) ? EJointForceMode::Acceleration : EJointForceMode::Force
406 Вызывает UpdateJointSettingsFromLinearDriveConstraint(Profile.LinearDrive, JointSettings)
407 Вызывает UpdateJointSettingsFromAngularDriveConstraint(Profile.AngularDrive, JointSettings)
409 Записывает в JointSettings.LinearBreakForce значение Profile.bLinearBreakable ? ConstraintSettings::LinearBreakScale() * Profile.LinearBreakThreshold : FLT_MAX
411 Записывает в JointSettings.LinearPlasticityLimit значение Profile.bLinearPlasticity ? FMath::Clamp((float)Profile.LinearPlasticityThreshold, 0.0f, 1.0f) : FLT_MAX
413 Записывает в JointSettings.LinearPlasticityType значение ConvertToPlasticityType(Profile.LinearPlasticityType)
416 Записывает в JointSettings.AngularBreakTorque значение Profile.bAngularBreakable ? ConstraintSettings::AngularBreakScale() * Profile.AngularBreakThreshold : FLT_MAX
418 Записывает в JointSettings.AngularPlasticityLimit значение Profile.bAngularPlasticity ? FMath::Clamp((float)Profile.AngularPlasticityThreshold, 0.0f, 1.0f) : FLT_MAX
419 Операция — ;
421 Записывает в JointSettings.ContactTransferScale значение Profile.ContactTransferScale
```

<a id="sym-1344968"></a>

## ImmediatePhysics::MakeJointSetup

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsAdapters.cpp, строка 425 · function

```
FJointSetup ImmediatePhysics::MakeJointSetup(const FConstraintInstance * InConstraintInstance,FActorHandle * InActor1,FActorHandle * InActor2)
```

AST · строки 425–464

```
427 Объявляет — using namespace Chaos;
429 Объявляет — FJointSetup JointSetup;
430 Записывает в JointSetup.Actor1 значение InActor1
431 Записывает в JointSetup.Actor2 значение InActor2
433 Если (InConstraintInstance != nullptr)
435   Вызывает UpdateJointSettingsFromConstraintProfile(InConstraintInstance->ProfileInstance, JointSetup.ConstraintSettings)
436   Объявляет — FReal JointScale = InConstraintInstance->GetLastKnownScale();
437   Записывает в JointSetup.ConstraintSettings.ConnectorTransforms[0] значение InConstraintInstance->GetRefFrame(EConstraintFrame::Frame1)
438   Записывает в JointSetup.ConstraintSettings.ConnectorTransforms[1] значение InConstraintInstance->GetRefFrame(EConstraintFrame::Frame2)
439   Вызывает JointSetup.ConstraintSettings.ConnectorTransforms[0].ScaleTranslation(JointScale)
440   Вызывает JointSetup.ConstraintSettings.ConnectorTransforms[1].ScaleTranslation(JointScale)
442   Вызывает JointSetup.ConstraintSettings.Sanitize()
444 Иначе
447   Объявляет — FTransform Actor1Transform = (InActor1 != nullptr) ? InActor1->GetWorldTransform() : FTransform::Identity;
448   Объявляет — FTransform Actor2Transform = (InActor2 != nullptr) ? InActor2->GetWorldTransform() : FTransform::Identity;
449   Записывает в JointSetup.ConstraintSettings.ConnectorTransforms[0] значение Actor2Transform.GetRelativeTransform(Actor1Transform)
450   Записывает в JointSetup.ConstraintSettings.ConnectorTransforms[1] значение FRigidTransform3()
451   Записывает в JointSetup.ConstraintSettings.LinearMotionTypes значение { EJointMotionType::Limited, EJointMotionType::Limited, EJointMotionType::Limited }
452   Записывает в JointSetup.ConstraintSettings.LinearLimit значение 0.1f
453   Записывает в JointSetup.ConstraintSettings.SoftLinearStiffness значение 500.0f
454   Записывает в JointSetup.ConstraintSettings.SoftLinearDamping значение 100.0f
455   Записывает в JointSetup.ConstraintSettings.bSoftLinearLimitsEnabled значение true
456   Записывает в JointSetup.ConstraintSettings.LinearSoftForceMode значение EJointForceMode::Acceleration
457   Записывает в JointSetup.ConstraintSettings.LinearProjection значение 0.0f
458   Записывает в JointSetup.ConstraintSettings.AngularProjection значение 0.0f
459   Записывает в JointSetup.ConstraintSettings.TeleportDistance значение -1.0f
460   Записывает в JointSetup.ConstraintSettings.TeleportAngle значение -1.0f
463 Возвращает JointSetup
```

<a id="sym-1344969"></a>

## ImmediatePhysics::UpdateJointSettingsFromLinearDriveConstraint

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsAdapters.cpp, строка 466 · function

```
void ImmediatePhysics::UpdateJointSettingsFromLinearDriveConstraint(const FLinearDriveConstraint & LinearDriveConstraint,Chaos::FPBDJointSettings & JointSettings)
```

AST · строки 466–491

```
468 Объявляет — using namespace Chaos;
470 Записывает в JointSettings.LinearDrivePositionTarget значение LinearDriveConstraint.PositionTarget
471 Записывает в JointSettings.LinearDriveVelocityTarget значение LinearDriveConstraint.VelocityTarget
472 Записывает в JointSettings.bLinearPositionDriveEnabled[0] значение LinearDriveConstraint.XDrive.bEnablePositionDrive
473 Записывает в JointSettings.bLinearPositionDriveEnabled[1] значение LinearDriveConstraint.YDrive.bEnablePositionDrive
474 Записывает в JointSettings.bLinearPositionDriveEnabled[2] значение LinearDriveConstraint.ZDrive.bEnablePositionDrive
475 Записывает в JointSettings.bLinearVelocityDriveEnabled[0] значение LinearDriveConstraint.XDrive.bEnableVelocityDrive
476 Записывает в JointSettings.bLinearVelocityDriveEnabled[1] значение LinearDriveConstraint.YDrive.bEnableVelocityDrive
477 Записывает в JointSettings.bLinearVelocityDriveEnabled[2] значение LinearDriveConstraint.ZDrive.bEnableVelocityDrive
479 Записывает в JointSettings.LinearDriveForceMode значение EJointForceMode::Acceleration
480 Записывает в JointSettings.LinearDriveStiffness значение Chaos::ConstraintSettings::LinearDriveStiffnessScale() * FVec3( LinearDriveConstraint.XDrive.Stiffness, LinearDriveConstraint.YDrive.Stiffness, LinearDriveConstraint.ZDrive.Stiffness)
484 Записывает в JointSettings.LinearDriveDamping значение Chaos::ConstraintSettings::LinearDriveDampingScale() * FVec3( LinearDriveConstraint.XDrive.Damping, LinearDriveConstraint.YDrive.Damping, LinearDriveConstraint.ZDrive.Damping)
488 Записывает в JointSettings.LinearDriveMaxForce[0] значение LinearDriveConstraint.XDrive.MaxForce
489 Записывает в JointSettings.LinearDriveMaxForce[1] значение LinearDriveConstraint.YDrive.MaxForce
490 Записывает в JointSettings.LinearDriveMaxForce[2] значение LinearDriveConstraint.ZDrive.MaxForce
```

<a id="sym-1344970"></a>

## ImmediatePhysics::UpdateJointSettingsFromAngularDriveConstraint

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsAdapters.cpp, строка 493 · function

```
void ImmediatePhysics::UpdateJointSettingsFromAngularDriveConstraint(const FAngularDriveConstraint & AngularDriveConstraint,Chaos::FPBDJointSettings & JointSettings)
```

AST · строки 493–537

```
496 Объявляет — using namespace Chaos;
498 Записывает в JointSettings.AngularDrivePositionTarget значение FQuat(AngularDriveConstraint.OrientationTarget)
499 Записывает в JointSettings.AngularDriveVelocityTarget значение AngularDriveConstraint.AngularVelocityTarget * UE_TWO_PI
501 Записывает в JointSettings.AngularDriveForceMode значение EJointForceMode::Acceleration
502 Если (AngularDriveConstraint.AngularDriveMode == EAngularDriveMode::SLERP)
504   Записывает в JointSettings.AngularDriveStiffness значение FVec3( ConstraintSettings::AngularDriveStiffnessScale() * AngularDriveConstraint.SlerpDrive.Stiffness)
506   Записывает в JointSettings.AngularDriveDamping значение FVec3( ConstraintSettings::AngularDriveDampingScale() * AngularDriveConstraint.SlerpDrive.Damping)
508   Записывает в JointSettings.AngularDriveMaxTorque значение FVec3( AngularDriveConstraint.SlerpDrive.MaxForce)
510   Записывает в JointSettings.bAngularSLerpPositionDriveEnabled значение AngularDriveConstraint.SlerpDrive.bEnablePositionDrive
511   Записывает в JointSettings.bAngularSLerpVelocityDriveEnabled значение AngularDriveConstraint.SlerpDrive.bEnableVelocityDrive
512   Записывает в JointSettings.bAngularTwistPositionDriveEnabled значение false
513   Записывает в JointSettings.bAngularTwistVelocityDriveEnabled значение false
514   Записывает в JointSettings.bAngularSwingPositionDriveEnabled значение false
515   Записывает в JointSettings.bAngularSwingVelocityDriveEnabled значение false
517 Иначе
519   Записывает в JointSettings.AngularDriveStiffness значение ConstraintSettings::AngularDriveStiffnessScale() * FVec3( AngularDriveConstraint.TwistDrive.Stiffness, AngularDriveConstraint.SwingDrive.Stiffness, AngularDriveConstraint.SwingDrive.Stiffness)
523   Записывает в JointSettings.AngularDriveDamping значение ConstraintSettings::AngularDriveDampingScale() * FVec3( AngularDriveConstraint.TwistDrive.Damping, AngularDriveConstraint.SwingDrive.Damping, AngularDriveConstraint.SwingDrive.Damping)
527   Записывает в JointSettings.AngularDriveMaxTorque[0] значение AngularDriveConstraint.TwistDrive.MaxForce
528   Записывает в JointSettings.AngularDriveMaxTorque[1] значение AngularDriveConstraint.SwingDrive.MaxForce
529   Записывает в JointSettings.AngularDriveMaxTorque[2] значение AngularDriveConstraint.SwingDrive.MaxForce
530   Записывает в JointSettings.bAngularSLerpPositionDriveEnabled значение false
531   Записывает в JointSettings.bAngularSLerpVelocityDriveEnabled значение false
532   Записывает в JointSettings.bAngularTwistPositionDriveEnabled значение AngularDriveConstraint.TwistDrive.bEnablePositionDrive
533   Записывает в JointSettings.bAngularTwistVelocityDriveEnabled значение AngularDriveConstraint.TwistDrive.bEnableVelocityDrive
534   Записывает в JointSettings.bAngularSwingPositionDriveEnabled значение AngularDriveConstraint.SwingDrive.bEnablePositionDrive
535   Записывает в JointSettings.bAngularSwingVelocityDriveEnabled значение AngularDriveConstraint.SwingDrive.bEnableVelocityDrive
```

<a id="sym-1344971"></a>

## ImmediatePhysics_Chaos::FActorSetup::FActorSetup

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.cpp, строка 16 · function

```
ImmediatePhysics_Chaos::FActorSetup::FActorSetup()
```

AST · строки 16–34

```
17 Инициализирует — : Transform(FTransform::Identity) , Geometry{} , Shapes{} , Material{} , Mass(1.0) , Inertia(FVector::OneVector) , CoMTransform(FTransform::Identity) , LinearDamping(0.0) , AngularDamping(0.0) , ActorType(EActorType::KinematicActor) , CollisionEnabled(ECollisionEnabled::PhysicsOnly) , GravityGroupIndex(0) , bInertiaConditioningEnabled(true) , bEnableGravity(true) , bUpdateKinematicFromSimulation(true) , bGyroscopicTorqueEnabled(false)
33 Пустое тело функции.
```

<a id="sym-1344972"></a>

## ImmediatePhysics_Chaos::FActorSetup::FActorSetup

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.cpp, строка 36 · function

```
ImmediatePhysics_Chaos::FActorSetup::FActorSetup(FActorSetup && R)
```

AST · строки 36–54

```
37 Инициализирует — : Transform(R.Transform) , Geometry(R.Geometry) , Shapes(MoveTemp(R.Shapes)) , Material(MoveTemp(R.Material)) , Mass(R.Mass) , Inertia(R.Inertia) , CoMTransform(R.CoMTransform) , LinearDamping(R.LinearDamping) , AngularDamping(R.AngularDamping) , ActorType(R.ActorType) , CollisionEnabled(R.CollisionEnabled) , GravityGroupIndex(R.GravityGroupIndex) , bInertiaConditioningEnabled(R.bInertiaConditioningEnabled) , bEnableGravity(R.bEnableGravity) , bUpdateKinematicFromSimulation(R.bUpdateKinematicFromSimulation) , bGyroscopicTorqueEnabled(R.bGyroscopicTorqueEnabled)
53 Пустое тело функции.
```

<a id="sym-1344973"></a>

## ImmediatePhysics_Chaos::FActorSetup::~FActorSetup

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.cpp, строка 56 · function

```
ImmediatePhysics_Chaos::FActorSetup::~FActorSetup()
```

AST · строки 56–58

```
57 Пустое тело функции.
```

<a id="sym-1344974"></a>

## ImmediatePhysics_Chaos::FActorHandle::CreateParticleHandle

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.cpp, строка 64 · function

```
void ImmediatePhysics_Chaos::FActorHandle::CreateParticleHandle(FActorSetup && ActorSetup)
```

AST · строки 64–136

```
67 Объявляет — using namespace Chaos;
69 Выбор ветви — switch (ActorSetup.ActorType)
71   Ветка EActorType::StaticActor
72     Записывает в ParticleHandle значение Particles.CreateStaticParticles(1, nullptr, FGeometryParticleParameters())[0]
73     Выходит из ближайшего цикла или switch — break;
74   Ветка EActorType::KinematicActor
75     Записывает в ParticleHandle значение Particles.CreateKinematicParticles(1, nullptr, FKinematicGeometryParticleParameters())[0]
76     Выходит из ближайшего цикла или switch — break;
77   Ветка EActorType::DynamicActor
78     Записывает в ParticleHandle значение Particles.CreateDynamicParticles(1, nullptr, FPBDRigidParticleParameters())[0]
79     Выходит из ближайшего цикла или switch — break;
82 Если (ParticleHandle != nullptr)
84   Вызывает SetWorldTransform(ActorSetup.Transform)
86   Вызывает ParticleHandle->SetGeometry(ActorSetup.Geometry)
91   Объявляет — const Chaos::Filter::FShapeFilterData ShapeFilter = Chaos::Filter::FShapeFilterBuilder::BuildBlockAll(Chaos::EFilterFlags::All);
93   Объявляет — FCollisionData CollisionData;
94   Вызывает CollisionData.SetShapeFilterData(ShapeFilter)
95   Записывает в CollisionData.bSimCollision значение 1
96   Записывает в CollisionData.bQueryCollision значение 0
97   Перебор — for (const TUniquePtr<FPerShapeData>& Shape : ParticleHandle->ShapesArray())
99     Вызывает Shape->SetCollisionData(CollisionData)
102   Если (ParticleHandle->GetGeometry() && ParticleHandle->GetGeometry()->HasBoundingBox())
104     Вызывает ParticleHandle->SetHasBounds(true)
105     Вызывает ParticleHandle->SetLocalBounds(ParticleHandle->GetGeometry()->BoundingBox())
106     Вызывает ParticleHandle->UpdateWorldSpaceState(FRigidTransform3(ParticleHandle->GetX(), ParticleHandle->GetR()), FVec3(0))
109   Если (FKinematicGeometryParticleHandle* Kinematic = ParticleHandle->CastToKinematicParticle())
111     Вызывает Kinematic->SetVf(FVector3f::ZeroVector)
112     Вызывает Kinematic->SetWf(FVector3f::ZeroVector)
115   Объявляет — FPBDRigidParticleHandle* Dynamic = ParticleHandle->CastToRigidParticle();
116   Если (Dynamic && Dynamic->ObjectState() == EObjectStateType::Dynamic)
118     Объявляет — FReal MassInv = (ActorSetup.Mass > 0.0f) ? 1.0f / ActorSetup.Mass : 0.0f;
119     Объявляет — FVec3 InertiaInv = (ActorSetup.Mass > 0.0f) ? ActorSetup.Inertia.Reciprocal() : FVec3::ZeroVector;
120     Вызывает Dynamic->SetM(ActorSetup.Mass)
121     Вызывает Dynamic->SetInvM(MassInv)
122     Вызывает Dynamic->SetCenterOfMass(ActorSetup.CoMTransform.GetTranslation())
123     Вызывает Dynamic->SetRotationOfMass(ActorSetup.CoMTransform.GetRotation())
124     Вызывает Dynamic->SetI(TVec3<FRealSingle>(ActorSetup.Inertia.X, ActorSetup.Inertia.Y, ActorSetup.Inertia.Z))
125     Вызывает Dynamic->SetInvI(TVec3<FRealSingle>(InertiaInv.X, InertiaInv.Y, InertiaInv.Z))
126     Вызывает Dynamic->SetInertiaConditioningEnabled(ActorSetup.bInertiaConditioningEnabled)
127     Вызывает Dynamic->SetLinearEtherDrag(ActorSetup.LinearDamping)
128     Вызывает Dynamic->SetAngularEtherDrag(ActorSetup.AngularDamping)
129     Вызывает Dynamic->SetGravityEnabled(ActorSetup.bEnableGravity)
130     Вызывает Dynamic->SetGravityGroupIndex(ActorSetup.GravityGroupIndex)
131     Вызывает Dynamic->SetUpdateKinematicFromSimulation(ActorSetup.bUpdateKinematicFromSimulation)
132     Вызывает Dynamic->SetGyroscopicTorqueEnabled(ActorSetup.bGyroscopicTorqueEnabled)
133     Вызывает Dynamic->SetDisabled(true)
```

<a id="sym-1344975"></a>

## ImmediatePhysics_Chaos::FActorHandle::FActorHandle

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.cpp, строка 142 · function

```
ImmediatePhysics_Chaos::FActorHandle::FActorHandle(Chaos::FPBDRigidsSOAs & InParticles,Chaos::TArrayCollectionArray<Chaos::FVec3> & InParticlePrevXs,Chaos::TArrayCollectionArray<Chaos::FRotation3> & InParticlePrevRs,FActorSetup && ActorSetup)
```

AST · строки 142–153

```
147 Инициализирует — : Particles(InParticles) , ParticleHandle(nullptr) , ParticlePrevXs(InParticlePrevXs) , ParticlePrevRs(InParticlePrevRs)
152 Вызывает CreateParticleHandle(MoveTemp(ActorSetup))
```

<a id="sym-1344976"></a>

## ImmediatePhysics_Chaos::FActorHandle::~FActorHandle

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.cpp, строка 155 · function

```
ImmediatePhysics_Chaos::FActorHandle::~FActorHandle()
```

AST · строки 155–162

```
157 Если (ParticleHandle != nullptr)
159   Вызывает Particles.DestroyParticle(ParticleHandle)
160   Записывает в ParticleHandle значение nullptr
```

<a id="sym-1344977"></a>

## ImmediatePhysics_Chaos::FActorHandle::Handle

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.cpp, строка 164 · function

```
Chaos::FGenericParticleHandle ImmediatePhysics_Chaos::FActorHandle::Handle() const
```

AST · строки 164–167

```
166 Возвращает { ParticleHandle }
```

<a id="sym-1344978"></a>

## ImmediatePhysics_Chaos::FActorHandle::GetParticle

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.cpp, строка 169 · function

```
Chaos::FGeometryParticleHandle * ImmediatePhysics_Chaos::FActorHandle::GetParticle()
```

AST · строки 169–172

```
171 Возвращает ParticleHandle
```

<a id="sym-1344979"></a>

## ImmediatePhysics_Chaos::FActorHandle::GetParticle

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.cpp, строка 174 · function

```
const Chaos::FGeometryParticleHandle * ImmediatePhysics_Chaos::FActorHandle::GetParticle() const
```

AST · строки 174–177

```
176 Возвращает ParticleHandle
```

<a id="sym-1344980"></a>

## ImmediatePhysics_Chaos::FActorHandle::GetEnabled

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.cpp, строка 179 · function

```
bool ImmediatePhysics_Chaos::FActorHandle::GetEnabled() const
```

AST · строки 179–183

```
181 Объявляет — const Chaos::FConstGenericParticleHandle Particle = ParticleHandle;
182 Возвращает !Particle->Disabled()
```

<a id="sym-1344981"></a>

## ImmediatePhysics_Chaos::FActorHandle::SetEnabled

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.cpp, строка 185 · function

```
void ImmediatePhysics_Chaos::FActorHandle::SetEnabled(bool bEnabled)
```

AST · строки 185–192

```
187 Объявляет — Chaos::FPBDRigidParticleHandle* Dynamic = ParticleHandle->CastToRigidParticle();
188 Если (Dynamic && Dynamic->ObjectState() == Chaos::EObjectStateType::Dynamic)
190   Вызывает Dynamic->SetDisabled(!bEnabled)
```

<a id="sym-1344982"></a>

## ImmediatePhysics_Chaos::FActorHandle::GetHasCollision

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.cpp, строка 194 · function

```
bool ImmediatePhysics_Chaos::FActorHandle::GetHasCollision() const
```

Возвращает результат ParticleHandle->HasCollision без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает ParticleHandle->HasCollision()
```

<a id="sym-1344983"></a>

## ImmediatePhysics_Chaos::FActorHandle::SetHasCollision

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.cpp, строка 199 · function

```
void ImmediatePhysics_Chaos::FActorHandle::SetHasCollision(bool bCollision)
```

Передаёт управление ParticleHandle->SetHasCollision с аргументами bCollision. Сам вызов записан как отдельная инструкция.

AST · строки 199–202

```
201 Вызывает ParticleHandle->SetHasCollision(bCollision)
```

<a id="sym-1344984"></a>

## ImmediatePhysics_Chaos::FActorHandle::InitWorldTransform

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.cpp, строка 204 · function

```
void ImmediatePhysics_Chaos::FActorHandle::InitWorldTransform(const FTransform & WorldTM)
```

AST · строки 204–220

```
206 Объявляет — using namespace Chaos;
208 Вызывает SetWorldTransform(WorldTM)
210 Если (FKinematicGeometryParticleHandle* Kinematic = ParticleHandle->CastToKinematicParticle())
212   Вызывает Kinematic->SetVf(FVec3f(0))
213   Вызывает Kinematic->SetWf(FVec3f(0))
214   Вызывает Kinematic->KinematicTarget().Clear()
219 Вызывает ParticleHandle->UpdateWorldSpaceState(FRigidTransform3(ParticleHandle->GetX(), ParticleHandle->GetR()), FVec3(0))
```

<a id="sym-1344985"></a>

## ImmediatePhysics_Chaos::FActorHandle::SetWorldTransform

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.cpp, строка 222 · function

```
void ImmediatePhysics_Chaos::FActorHandle::SetWorldTransform(const FTransform & WorldTM)
```

AST · строки 222–237

```
224 Объявляет — using namespace Chaos;
226 Вызывает ParticleHandle->SetX(WorldTM.GetTranslation())
227 Вызывает ParticleHandle->SetR(WorldTM.GetRotation())
229 Объявляет — FPBDRigidParticleHandle* Dynamic = ParticleHandle->CastToRigidParticle();
230 Если (Dynamic && Dynamic->ObjectState() == Chaos::EObjectStateType::Dynamic)
232   Вызывает Dynamic->SetP(Dynamic->GetX())
233   Вызывает Dynamic->SetQf(Dynamic->GetRf())
234   Записывает в Dynamic->AuxilaryValue(ParticlePrevXs) значение Dynamic->GetP()
235   Записывает в Dynamic->AuxilaryValue(ParticlePrevRs) значение Dynamic->GetQ()
```

<a id="sym-1344986"></a>

## ImmediatePhysics_Chaos::FActorHandle::SetIsKinematic

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.cpp, строка 239 · function

```
bool ImmediatePhysics_Chaos::FActorHandle::SetIsKinematic(bool bKinematic)
```

AST · строки 239–273

```
241 Объявляет — using namespace Chaos;
243 Если (ParticleHandle == nullptr)
245   Возвращает false
248 Объявляет — EParticleType CurrentParticleType = ParticleHandle->GetParticleType();
250 Если (CurrentParticleType == EParticleType::Kinematic && bKinematic)
252   Возвращает true
254 Если (CurrentParticleType == EParticleType::Rigid)
256   Если (FPBDRigidParticleHandle* Dynamic = ParticleHandle->CastToRigidParticle())
259     Если (Dynamic->ObjectState() != EObjectStateType::Kinematic && bKinematic)
261       Вызывает Dynamic->SetObjectStateLowLevel(EObjectStateType::Kinematic)
262       Возвращает true
264     Иначе
264       Если (Dynamic->ObjectState() == EObjectStateType::Kinematic && !bKinematic)
266         Вызывает Dynamic->SetObjectStateLowLevel(EObjectStateType::Dynamic)
267         Возвращает true
269     Возвращает true
272 Возвращает false
```

<a id="sym-1344987"></a>

## ImmediatePhysics_Chaos::FActorHandle::GetIsKinematic

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.cpp, строка 275 · function

```
bool ImmediatePhysics_Chaos::FActorHandle::GetIsKinematic() const
```

AST · строки 275–278

```
277 Возвращает Handle()->IsKinematic()
```

<a id="sym-1344988"></a>

## ImmediatePhysics_Chaos::FActorHandle::GetKinematicTarget

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.cpp, строка 280 · function

```
const FKinematicTarget & ImmediatePhysics_Chaos::FActorHandle::GetKinematicTarget() const
```

Границы Ctags · строки 280–284

```
282 Вызывает check(ParticleHandle->CastToKinematicParticle())
283 Возвращает ParticleHandle->CastToKinematicParticle()->KinematicTarget()
```

<a id="sym-1344989"></a>

## ImmediatePhysics_Chaos::FActorHandle::GetKinematicTarget

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.cpp, строка 286 · function

```
FKinematicTarget & ImmediatePhysics_Chaos::FActorHandle::GetKinematicTarget()
```

Границы Ctags · строки 286–290

```
288 Вызывает check(ParticleHandle->CastToKinematicParticle())
289 Возвращает ParticleHandle->CastToKinematicParticle()->KinematicTarget()
```

<a id="sym-1344990"></a>

## ImmediatePhysics_Chaos::FActorHandle::SetKinematicTarget

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.cpp, строка 292 · function

```
void ImmediatePhysics_Chaos::FActorHandle::SetKinematicTarget(const FTransform & WorldTM)
```

AST · строки 292–304

```
294 Объявляет — using namespace Chaos;
296 Если (ensure(GetIsKinematic()))
298   Объявляет — FGenericParticleHandle GenericHandle(ParticleHandle);
299   Объявляет — FTransform ParticleTransform = FParticleUtilities::ActorWorldToParticleWorld(GenericHandle, WorldTM);
301   Вызывает GetKinematicTarget().SetTargetMode(ParticleTransform)
```

<a id="sym-1344991"></a>

## ImmediatePhysics_Chaos::FActorHandle::HasKinematicTarget

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.cpp, строка 306 · function

```
bool ImmediatePhysics_Chaos::FActorHandle::HasKinematicTarget() const
```

AST · строки 306–313

```
308 Если (GetIsKinematic())
310   Возвращает GetKinematicTarget().GetMode() == Chaos::EKinematicTargetMode::Position
312 Возвращает false
```

<a id="sym-1344992"></a>

## ImmediatePhysics_Chaos::FActorHandle::IsSimulated

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.cpp, строка 315 · function

```
bool ImmediatePhysics_Chaos::FActorHandle::IsSimulated() const
```

AST · строки 315–318

```
317 Возвращает ParticleHandle->CastToRigidParticle() != nullptr && ParticleHandle->ObjectState() == Chaos::EObjectStateType::Dynamic
```

<a id="sym-1344993"></a>

## ImmediatePhysics_Chaos::FActorHandle::CouldBeDynamic

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.cpp, строка 320 · function

```
bool ImmediatePhysics_Chaos::FActorHandle::CouldBeDynamic() const
```

AST · строки 320–323

```
322 Возвращает ParticleHandle->CastToRigidParticle() != nullptr
```

<a id="sym-1344994"></a>

## ImmediatePhysics_Chaos::FActorHandle::SetUpdateKinematicFromSimulation

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.cpp, строка 325 · function

```
void ImmediatePhysics_Chaos::FActorHandle::SetUpdateKinematicFromSimulation(bool bUpdateKinematicFromSimulation)
```

AST · строки 325–332

```
327 Объявляет — using namespace Chaos;
328 Если (FPBDRigidParticleHandle* Rigid = Handle()->CastToRigidParticle())
330   Вызывает Rigid->SetUpdateKinematicFromSimulation(bUpdateKinematicFromSimulation)
```

<a id="sym-1344995"></a>

## ImmediatePhysics_Chaos::FActorHandle::GetUpdateKinematicFromSimulation

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.cpp, строка 334 · function

```
bool ImmediatePhysics_Chaos::FActorHandle::GetUpdateKinematicFromSimulation() const
```

AST · строки 334–342

```
336 Объявляет — using namespace Chaos;
337 Если (const FPBDRigidParticleHandle* Rigid = Handle()->CastToRigidParticle())
339   Возвращает Rigid->UpdateKinematicFromSimulation()
341 Возвращает false
```

<a id="sym-1344996"></a>

## ImmediatePhysics_Chaos::FActorHandle::IsGravityEnabled

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.cpp, строка 344 · function

```
bool ImmediatePhysics_Chaos::FActorHandle::IsGravityEnabled() const
```

AST · строки 344–352

```
346 Объявляет — using namespace Chaos;
347 Если (FPBDRigidParticleHandle* Rigid = Handle()->CastToRigidParticle())
349   Возвращает IsSimulated() && Rigid->GravityEnabled()
351 Возвращает false
```

<a id="sym-1344997"></a>

## ImmediatePhysics_Chaos::FActorHandle::SetGravityEnabled

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.cpp, строка 354 · function

```
void ImmediatePhysics_Chaos::FActorHandle::SetGravityEnabled(bool bEnable)
```

AST · строки 354–361

```
356 Объявляет — using namespace Chaos;
357 Если (FPBDRigidParticleHandle* Rigid = Handle()->CastToRigidParticle())
359   Вызывает Rigid->SetGravityEnabled(bEnable)
```

<a id="sym-1344998"></a>

## ImmediatePhysics_Chaos::FActorHandle::GetWorldTransform

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.cpp, строка 363 · function

```
FTransform ImmediatePhysics_Chaos::FActorHandle::GetWorldTransform() const
```

AST · строки 363–368

```
365 Объявляет — using namespace Chaos;
367 Возвращает FParticleUtilities::GetActorWorldTransform(FGenericParticleHandle(ParticleHandle))
```

<a id="sym-1344999"></a>

## ImmediatePhysics_Chaos::FActorHandle::SetLinearVelocity

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.cpp, строка 370 · function

```
void ImmediatePhysics_Chaos::FActorHandle::SetLinearVelocity(const FVector & NewLinearVelocity)
```

AST · строки 370–378

```
372 Объявляет — using namespace Chaos;
374 Если (FKinematicGeometryParticleHandle* KinematicParticleHandle = ParticleHandle->CastToKinematicParticle())
376   Вызывает KinematicParticleHandle->SetV(NewLinearVelocity)
```

<a id="sym-1345000"></a>

## ImmediatePhysics_Chaos::FActorHandle::GetLinearVelocity

Source/Runtime/Engine/Private/PhysicsEngine/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.cpp, строка 380 · function

```
FVector ImmediatePhysics_Chaos::FActorHandle::GetLinearVelocity() const
```

AST · строки 380–383

```
382 Возвращает Handle()->V()
```

