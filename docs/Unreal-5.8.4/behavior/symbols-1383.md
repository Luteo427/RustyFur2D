# Записи 1382001–1383000

[По модулям](README.md) · [Предыдущий том](symbols-1382.md) · [Следующий том](symbols-1384.md)

<a id="sym-1382001"></a>

## FPhysicsReplicationCache::GetStateFromReplicationCache

Source/Runtime/Engine/Public/Physics/PhysicsReplicationCache.h, строка 26 · prototype

```
const FRigidBodyState * FPhysicsReplicationCache::GetStateFromReplicationCache(UPrimitiveComponent * RootComponent,int32 & OutSolverFrame)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345973)

Комментарий исходника

```
Get cached state for replication
```

<a id="sym-1382002"></a>

## FPhysicsReplicationCache::GetStateFromReplicationCache

Source/Runtime/Engine/Public/Physics/PhysicsReplicationCache.h, строка 29 · prototype

```
const FRigidBodyState * FPhysicsReplicationCache::GetStateFromReplicationCache(Chaos::FPhysicsObjectHandle PhysicsObject,int32 & OutSolverFrame)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345974)

Комментарий исходника

```
Get cached state for replication
```

<a id="sym-1382003"></a>

## FPhysicsReplicationCache::RegisterForReplicationCache

Source/Runtime/Engine/Public/Physics/PhysicsReplicationCache.h, строка 32 · prototype

```
void FPhysicsReplicationCache::RegisterForReplicationCache(UPrimitiveComponent * RootComponent)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345976)

Комментарий исходника

```
Register a component for physics replication state caching, the component will unregister automatically if cache is not accessed within time limit set by CVar: np2.ReplicationCache.LingerForNSeconds
```

<a id="sym-1382004"></a>

## FPhysicsReplicationCache::UnregisterForReplicationCache

Source/Runtime/Engine/Public/Physics/PhysicsReplicationCache.h, строка 35 · prototype

```
void FPhysicsReplicationCache::UnregisterForReplicationCache(UPrimitiveComponent * RootComponent)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345977)

Комментарий исходника

```
Unregister a component from physics replication state caching
```

<a id="sym-1382005"></a>

## FPhysicsReplicationCache::ProcessAsyncOutput

Source/Runtime/Engine/Public/Physics/PhysicsReplicationCache.h, строка 39 · prototype

```
void FPhysicsReplicationCache::ProcessAsyncOutput()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345975)

Комментарий исходника

```
Process marshaled data from the physics thread
```

<a id="sym-1382006"></a>

## FPhysicsReplicationCacheAsyncInput::Reset

Source/Runtime/Engine/Public/Physics/PhysicsReplicationCache.h, строка 62 · function

```
void FPhysicsReplicationCacheAsyncInput::Reset()
```

AST · строки 62–66

```
64 Вызывает AccessedObjects.Reset()
65 Вызывает UnregisterObjects.Reset()
```

<a id="sym-1382007"></a>

## FPhysicsReplicationCacheAsyncOutput::Reset

Source/Runtime/Engine/Public/Physics/PhysicsReplicationCache.h, строка 76 · function

```
void FPhysicsReplicationCacheAsyncOutput::Reset()
```

Выполняет присваивание SolverFrame из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 76–79

```
78 Записывает в SolverFrame значение 0
```

<a id="sym-1382008"></a>

## FPhysicsReplicationCacheData::FPhysicsReplicationCacheData

Source/Runtime/Engine/Public/Physics/PhysicsReplicationCache.h, строка 90 · function

```
FPhysicsReplicationCacheData::FPhysicsReplicationCacheData()
```

AST · строки 90–91

```
91 Пустое тело функции.
```

<a id="sym-1382009"></a>

## FPhysicsReplicationCacheData::SetAccessTime

Source/Runtime/Engine/Public/Physics/PhysicsReplicationCache.h, строка 93 · function

```
void FPhysicsReplicationCacheData::SetAccessTime(double Time)
```

Выполняет присваивание AccessTime из Time. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 93–93

```
93 Записывает в AccessTime значение Time
```

<a id="sym-1382010"></a>

## FPhysicsReplicationCacheData::GetAccessTime

Source/Runtime/Engine/Public/Physics/PhysicsReplicationCache.h, строка 94 · function

```
const double FPhysicsReplicationCacheData::GetAccessTime() const
```

AST · строки 94–94

```
94 Возвращает AccessTime
```

<a id="sym-1382011"></a>

## FPhysicsReplicationCacheData::GetState

Source/Runtime/Engine/Public/Physics/PhysicsReplicationCache.h, строка 95 · function

```
FRigidBodyState & FPhysicsReplicationCacheData::GetState()
```

Границы Ctags · строки 95–95

```
95 Возвращает StateData
```

<a id="sym-1382012"></a>

## FPhysicsReplicationCacheAsync::OnPreSimulate_Internal

Source/Runtime/Engine/Public/Physics/PhysicsReplicationCache.h, строка 108 · prototype

```
void FPhysicsReplicationCacheAsync::OnPreSimulate_Internal()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345978)

<a id="sym-1382013"></a>

## FPhysicsReplicationCacheAsync::OnPostSolve_Internal

Source/Runtime/Engine/Public/Physics/PhysicsReplicationCache.h, строка 109 · prototype

```
void FPhysicsReplicationCacheAsync::OnPostSolve_Internal()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345979)

<a id="sym-1382014"></a>

## FPhysicsReplicationCacheAsync::OnPhysicsObjectUnregistered_Internal

Source/Runtime/Engine/Public/Physics/PhysicsReplicationCache.h, строка 112 · prototype

```
void FPhysicsReplicationCacheAsync::OnPhysicsObjectUnregistered_Internal(Chaos::FConstPhysicsObjectHandle PhysicsObject)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345980)

Комментарий исходника

```
Callback when a physics object is removed
```

<a id="sym-1382015"></a>

## FPhysicsReplicationCacheAsync::ProcessAsyncInputs

Source/Runtime/Engine/Public/Physics/PhysicsReplicationCache.h, строка 115 · prototype

```
void FPhysicsReplicationCacheAsync::ProcessAsyncInputs()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345981)

Комментарий исходника

```
Process incoming async input data from GameThread, register and unregister particles to/from cache
```

<a id="sym-1382016"></a>

## FPhysicsReplicationCacheAsync::PopulateReplicationCache_Internal

Source/Runtime/Engine/Public/Physics/PhysicsReplicationCache.h, строка 118 · prototype

```
void FPhysicsReplicationCacheAsync::PopulateReplicationCache_Internal()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345982)

Комментарий исходника

```
Populate replication cache by iterating over particles and populating async output with data
```

<a id="sym-1382017"></a>

## FQuantizationProfile::HasAnyAxis

Source/Runtime/Engine/Public/Physics/PhysicsReplicationQuantization.h, строка 52 · function

```
bool FQuantizationProfile::HasAnyAxis() const
```

AST · строки 52–58

```
54 Возвращает Location.Scale != 0 || LinearVelocity.Scale != 0 || AngularVelocity.Scale != 0 || RotationMode != ERotationMode::None
```

<a id="sym-1382018"></a>

## VectorQuantizationToGrid

Source/Runtime/Engine/Public/Physics/PhysicsReplicationQuantization.h, строка 65 · prototype

```
FQuantizationAxisGrid VectorQuantizationToGrid(EVectorQuantization Q)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346007)

Комментарий исходника

```
EVectorQuantization to FQuantizationAxisGrid
 Returns Scale=0 for the engine default RoundWholeNumber so default tier actors are skipped
```

<a id="sym-1382019"></a>

## MakeAxisGrid

Source/Runtime/Engine/Public/Physics/PhysicsReplicationQuantization.h, строка 68 · prototype

```
FQuantizationAxisGrid MakeAxisGrid(double Precision,double MaxAbsRange)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346009)

Комментарий исходника

```
Get a FQuantizationAxisGrid with the bit size calculated based in the precision wanted and max absolute range
```

<a id="sym-1382020"></a>

## BuildProfileFromActor

Source/Runtime/Engine/Public/Physics/PhysicsReplicationQuantization.h, строка 71 · prototype

```
FQuantizationProfile BuildProfileFromActor(const AActor * Actor)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346010)

Комментарий исходника

```
Get FQuantizationProfile for AActor based on FRepMovement. Returns an empty profile (HasAnyAxis() == false) for actors with engine defaults
```

<a id="sym-1382021"></a>

## CanonicalizeQuatForLog

Source/Runtime/Engine/Public/Physics/PhysicsReplicationQuantization.h, строка 79 · function

```
FQuat CanonicalizeQuatForLog(const FQuat & Q)
```

AST · строки 79–89

```
83 Объявляет — bool bFlip = false;
84 Если (Q.W < 0.0)
84   Записывает в bFlip значение true
85 Иначе
85   Если (Q.W == 0.0 && Q.X < 0.0)
85     Записывает в bFlip значение true
86   Иначе
86     Если (Q.W == 0.0 && Q.X == 0.0 && Q.Y < 0.0)
86       Записывает в bFlip значение true
87     Иначе
87       Если (Q.W == 0.0 && Q.X == 0.0 && Q.Y == 0.0 && Q.Z < 0.0)
87         Записывает в bFlip значение true
88 Возвращает bFlip ? FQuat(-Q.X, -Q.Y, -Q.Z, -Q.W) : Q
```

<a id="sym-1382022"></a>

## FPhysicsReplicationQuantization::FPhysicsReplicationQuantization

Source/Runtime/Engine/Public/Physics/PhysicsReplicationQuantization.h, строка 94 · prototype

```
FPhysicsReplicationQuantization::FPhysicsReplicationQuantization(FPhysScene_Chaos * InPhysicsScene)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346016)

<a id="sym-1382023"></a>

## FPhysicsReplicationQuantization::~FPhysicsReplicationQuantization

Source/Runtime/Engine/Public/Physics/PhysicsReplicationQuantization.h, строка 95 · prototype

```
FPhysicsReplicationQuantization::~FPhysicsReplicationQuantization()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346017)

<a id="sym-1382024"></a>

## FPhysicsReplicationQuantization::RegisterActor

Source/Runtime/Engine/Public/Physics/PhysicsReplicationQuantization.h, строка 98 · prototype

```
void FPhysicsReplicationQuantization::RegisterActor(AActor * Actor)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346021)

Комментарий исходника

```
Register an actor's primary physics body using a profile derived from FRepMovement
```

<a id="sym-1382025"></a>

## FPhysicsReplicationQuantization::RefreshActor

Source/Runtime/Engine/Public/Physics/PhysicsReplicationQuantization.h, строка 101 · prototype

```
void FPhysicsReplicationQuantization::RefreshActor(AActor * Actor)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346022)

Комментарий исходника

```
Re derive the profile and overwrite the existing registration
```

<a id="sym-1382026"></a>

## FPhysicsReplicationQuantization::UnregisterActor

Source/Runtime/Engine/Public/Physics/PhysicsReplicationQuantization.h, строка 104 · prototype

```
void FPhysicsReplicationQuantization::UnregisterActor(AActor * Actor)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346023)

Комментарий исходника

```
Unregister an actor's primary physics body
```

<a id="sym-1382027"></a>

## FPhysicsReplicationQuantization::RegisterCustomProfile

Source/Runtime/Engine/Public/Physics/PhysicsReplicationQuantization.h, строка 110 · prototype

```
void FPhysicsReplicationQuantization::RegisterCustomProfile(Chaos::FConstPhysicsObjectHandle Handle,const FQuantizationProfile & Profile,const FString & DebugName=FString ())
```

[Разбор связанной реализации](symbols-1347.md#sym-1346024)

Комментарий исходника

```
Register an explicit profile against a physics object handle. For callers using
 non FRepMovement replication paths who need to match their own wire grid.
 DebugName is used in PT log lines so client and server entries can be matched
 cross process. Pass a name that is stable on both ends
```

<a id="sym-1382028"></a>

## FPhysicsReplicationQuantization::RefreshCustomProfile

Source/Runtime/Engine/Public/Physics/PhysicsReplicationQuantization.h, строка 113 · prototype

```
void FPhysicsReplicationQuantization::RefreshCustomProfile(Chaos::FConstPhysicsObjectHandle Handle,const FQuantizationProfile & Profile,const FString & DebugName=FString ())
```

[Разбор связанной реализации](symbols-1347.md#sym-1346025)

Комментарий исходника

```
Re push an explicit profile (overwrites)
```

<a id="sym-1382029"></a>

## FPhysicsReplicationQuantization::UnregisterHandle

Source/Runtime/Engine/Public/Physics/PhysicsReplicationQuantization.h, строка 116 · prototype

```
void FPhysicsReplicationQuantization::UnregisterHandle(Chaos::FConstPhysicsObjectHandle Handle)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346026)

Комментарий исходника

```
Unregister a handle registered via RegisterCustomProfile
```

<a id="sym-1382030"></a>

## FPhysicsReplicationQuantization::GetAsync

Source/Runtime/Engine/Public/Physics/PhysicsReplicationQuantization.h, строка 119 · function

```
FPhysicsReplicationQuantizationAsync * FPhysicsReplicationQuantization::GetAsync() const
```

AST · строки 119–119

```
119 Возвращает AsyncCallback
```

<a id="sym-1382031"></a>

## FPhysicsReplicationQuantization::GetActorHandle

Source/Runtime/Engine/Public/Physics/PhysicsReplicationQuantization.h, строка 122 · prototype

```
Chaos::FConstPhysicsObjectHandle FPhysicsReplicationQuantization::GetActorHandle(AActor * Actor) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346020)

<a id="sym-1382032"></a>

## FPhysicsReplicationQuantization::OnPhysScenePreTick

Source/Runtime/Engine/Public/Physics/PhysicsReplicationQuantization.h, строка 125 · prototype

```
void FPhysicsReplicationQuantization::OnPhysScenePreTick(FPhysScene_Chaos * Scene,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346018)

Комментарий исходника

```
Per tick refresh of bIsServer onto the AsyncInput.
```

<a id="sym-1382033"></a>

## FPhysicsReplicationQuantization::PushPerTickStateIfChanged

Source/Runtime/Engine/Public/Physics/PhysicsReplicationQuantization.h, строка 127 · prototype

```
void FPhysicsReplicationQuantization::PushPerTickStateIfChanged()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346019)

<a id="sym-1382034"></a>

## UE::PhysicsReplicationQuantization::NotifyComponentPhysicsState

Source/Runtime/Engine/Public/Physics/PhysicsReplicationQuantization.h, строка 145 · prototype

```
void UE::PhysicsReplicationQuantization::NotifyComponentPhysicsState(UPrimitiveComponent * Self,bool bRegister)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346027)

Комментарий исходника

```
Component lifecycle helper called from primitive component physics state create
 and destroy paths. Self must be the actor's root primitive component
```

<a id="sym-1382035"></a>

## UE::PhysicsReplicationQuantization::GetAsyncFromSolver

Source/Runtime/Engine/Public/Physics/PhysicsReplicationQuantization.h, строка 148 · prototype

```
FPhysicsReplicationQuantizationAsync * UE::PhysicsReplicationQuantization::GetAsyncFromSolver(Chaos::FPhysicsSolverBase * Solver)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346028)

Комментарий исходника

```
Get the PT side async callback for PhysicsReplicationQuantization
```

<a id="sym-1382036"></a>

## UE::PhysicsReplicationQuantization::IsHandleManaged_Internal

Source/Runtime/Engine/Public/Physics/PhysicsReplicationQuantization.h, строка 151 · prototype

```
bool UE::PhysicsReplicationQuantization::IsHandleManaged_Internal(Chaos::FPhysicsSolverBase * Solver,Chaos::FConstPhysicsObjectHandle Handle)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346029)

Комментарий исходника

```
PT thread safe query to check if a physics object is handled by PhysicsReplicationQuantization
```

<a id="sym-1382037"></a>

## UE::PhysicsReplicationQuantization::VerifyTargetOnGrid_Internal

Source/Runtime/Engine/Public/Physics/PhysicsReplicationQuantization.h, строка 154 · prototype

```
bool UE::PhysicsReplicationQuantization::VerifyTargetOnGrid_Internal(Chaos::FPhysicsSolverBase * Solver,Chaos::FConstPhysicsObjectHandle Handle,int32 ServerFrame,const FVector & TargetPosition,const FQuat & TargetRotation,const FVector & TargetLinVel,const FVector & TargetAngVelDeg)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346031)

Комментарий исходника

```
Verify a network-received target state's quantization against the registered quantization for the physics object
```

<a id="sym-1382038"></a>

## UE::PhysicsReplicationQuantization::ForceSnapAllRegistered_Internal

Source/Runtime/Engine/Public/Physics/PhysicsReplicationQuantization.h, строка 164 · prototype

```
void UE::PhysicsReplicationQuantization::ForceSnapAllRegistered_Internal(Chaos::FPhysicsSolverBase * Solver,bool bIncludeCurrentXR=true)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346030)

Комментарий исходника

```
Force a quantization pass on all registered particle
```

<a id="sym-1382039"></a>

## FQuantizationAsyncInput::Reset

Source/Runtime/Engine/Public/Physics/PhysicsReplicationQuantization.h, строка 184 · function

```
void FQuantizationAsyncInput::Reset()
```

AST · строки 184–189

```
186 Вызывает Adds.Reset()
187 Вызывает Removes.Reset()
188 Вызывает SetIsServer.Reset()
```

<a id="sym-1382040"></a>

## FQuantizationAsyncOutput::Reset

Source/Runtime/Engine/Public/Physics/PhysicsReplicationQuantization.h, строка 194 · function

```
void FQuantizationAsyncOutput::Reset()
```

AST · строки 194–194

```
194 Пустое тело функции.
```

<a id="sym-1382041"></a>

## FPhysicsReplicationQuantizationAsync::IsHandleManaged_Internal

Source/Runtime/Engine/Public/Physics/PhysicsReplicationQuantization.h, строка 211 · prototype

```
bool FPhysicsReplicationQuantizationAsync::IsHandleManaged_Internal(Chaos::FConstPhysicsObjectHandle Handle) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346032)

Комментарий исходника

```
True if the handle is registered and quantization is enabled
```

<a id="sym-1382042"></a>

## FPhysicsReplicationQuantizationAsync::IsHandleRegistered_Internal

Source/Runtime/Engine/Public/Physics/PhysicsReplicationQuantization.h, строка 214 · prototype

```
bool FPhysicsReplicationQuantizationAsync::IsHandleRegistered_Internal(Chaos::FConstPhysicsObjectHandle Handle) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346033)

Комментарий исходника

```
True if the handle is present in the internal profile map
```

<a id="sym-1382043"></a>

## FPhysicsReplicationQuantizationAsync::VerifyTargetOnGrid_Internal

Source/Runtime/Engine/Public/Physics/PhysicsReplicationQuantization.h, строка 219 · prototype

```
bool FPhysicsReplicationQuantizationAsync::VerifyTargetOnGrid_Internal(Chaos::FConstPhysicsObjectHandle Handle,int32 ServerFrame,const FVector & TargetPosition,const FQuat & TargetRotation,const FVector & TargetLinVel,const FVector & TargetAngVelDeg)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346037)

Комментарий исходника

```
Verifies a received target state's P, Q, V, W components against the quantization grids we assume for this handle
 Returns true if all checked axis classes are Verified or deferred
 Returns false if any axis detected a mismatch in quantization
```

<a id="sym-1382044"></a>

## FPhysicsReplicationQuantizationAsync::ForceSnapAllRegistered_Internal

Source/Runtime/Engine/Public/Physics/PhysicsReplicationQuantization.h, строка 227 · prototype

```
void FPhysicsReplicationQuantizationAsync::ForceSnapAllRegistered_Internal(bool bIncludeCurrentXR,bool bAllowLogging,int32 FrameLabelDelta=0)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346047)

Комментарий исходника

```
Snap every registered particle's PQVW state to the quantization grid
 @param bIncludeCurrentXR: also snap X and R
 @param FrameLabelDelta: added to the solver's CurrentFrame when stamping log lines
     Pass minus one from a pre step caller (FirstPreResimStep) so the log represents "end of step N minus 1", matching a call in PostSolve.
```

<a id="sym-1382045"></a>

## FPhysicsReplicationQuantizationAsync::NotifySlotPreRemove_Internal

Source/Runtime/Engine/Public/Physics/PhysicsReplicationQuantization.h, строка 231 · prototype

```
void FPhysicsReplicationQuantizationAsync::NotifySlotPreRemove_Internal(Chaos::FConstPhysicsObjectHandle Handle)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346039)

Комментарий исходника

```
Called by ProcessAsyncInputs or OnPhysicsObjectUnregistered_Internal before a slot is removed.
```

<a id="sym-1382046"></a>

## FPhysicsReplicationQuantizationAsync::OnPreSimulate_Internal

Source/Runtime/Engine/Public/Physics/PhysicsReplicationQuantization.h, строка 235 · prototype

```
void FPhysicsReplicationQuantizationAsync::OnPreSimulate_Internal()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346042)

Комментарий исходника

```
PreSimulate processes Adds and Removes early so any other PostSolve callback that
queries IsHandleManaged_Internal sees current registration state for the same step.
```

<a id="sym-1382047"></a>

## FPhysicsReplicationQuantizationAsync::FirstPreResimStep_Internal

Source/Runtime/Engine/Public/Physics/PhysicsReplicationQuantization.h, строка 239 · prototype

```
void FPhysicsReplicationQuantizationAsync::FirstPreResimStep_Internal(int32 PhysicsStep)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346043)

Комментарий исходника

```
Fires after FRewindData::ApplyTargets has injected the cached server target onto the particle and BEFORE the resim's AdvanceSolver runs any other sim callback.
We quantize registered particles at this point due to floating point inconsistencies when converting R and W in the network serialize flow
```

<a id="sym-1382048"></a>

## FPhysicsReplicationQuantizationAsync::OnPostSolve_Internal

Source/Runtime/Engine/Public/Physics/PhysicsReplicationQuantization.h, строка 242 · prototype

```
void FPhysicsReplicationQuantizationAsync::OnPostSolve_Internal()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346044)

Комментарий исходника

```
PostSolve performs the actual quantization on each registered handle.
```

<a id="sym-1382049"></a>

## FPhysicsReplicationQuantizationAsync::OnPhysicsObjectUnregistered_Internal

Source/Runtime/Engine/Public/Physics/PhysicsReplicationQuantization.h, строка 244 · prototype

```
void FPhysicsReplicationQuantizationAsync::OnPhysicsObjectUnregistered_Internal(Chaos::FConstPhysicsObjectHandle PhysicsObject)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346045)

<a id="sym-1382050"></a>

## FPhysicsReplicationQuantizationAsync::ProcessAsyncInputs

Source/Runtime/Engine/Public/Physics/PhysicsReplicationQuantization.h, строка 246 · prototype

```
void FPhysicsReplicationQuantizationAsync::ProcessAsyncInputs()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346041)

<a id="sym-1382051"></a>

## FPhysicsReplicationQuantizationAsync::EmitCallerHeaderLog_Internal

Source/Runtime/Engine/Public/Physics/PhysicsReplicationQuantization.h, строка 248 · prototype

```
void FPhysicsReplicationQuantizationAsync::EmitCallerHeaderLog_Internal(const TCHAR * CallerName,int32 FrameLabelDelta=0)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346046)

<a id="sym-1382052"></a>

## Chaos::FQueryShape::IsConvexShape

Source/Runtime/Engine/Public/Physics/SceneQueryData.h, строка 38 · function

```
bool Chaos::FQueryShape::IsConvexShape() const
```

AST · строки 38–41

```
40 Возвращает !ConvexData.IsEmpty()
```

<a id="sym-1382053"></a>

## FSimpleSuspensionSpringParams::FSimpleSuspensionSpringParams

Source/Runtime/Engine/Public/Physics/SimpleSuspension.h, строка 12 · function

```
FSimpleSuspensionSpringParams::FSimpleSuspensionSpringParams()
```

AST · строки 12–17

```
13 Инициализирует — : Stiffness(0.f) , Damping(0.f) , Length(0.f) , Mass(0.f)
17 Пустое тело функции.
```

<a id="sym-1382054"></a>

## FSimpleSuspensionParams::FSimpleSuspensionParams

Source/Runtime/Engine/Public/Physics/SimpleSuspension.h, строка 27 · function

```
FSimpleSuspensionParams::FSimpleSuspensionParams()
```

AST · строки 27–33

```
28 Инициализирует — : LocalCenterOfMass(FVector::ZeroVector) , LocalSuspensionNormal(FVector::UpVector) , LocalGroundDistance(0.f) , NaturalFrequency(10.f) , DampingRatio(.1f)
33 Пустое тело функции.
```

<a id="sym-1382055"></a>

## FSimpleSuspensionState::FSimpleSuspensionState

Source/Runtime/Engine/Public/Physics/SimpleSuspension.h, строка 46 · function

```
FSimpleSuspensionState::FSimpleSuspensionState()
```

AST · строки 46–51

```
47 Инициализирует — : TotalForce(FVector::ZeroVector) , TotalTorqueRad(FVector::ZeroVector) , WorldCenterOfMass(FVector::ZeroVector) , WorldSuspensionNormal(FVector::UpVector)
51 Пустое тело функции.
```

<a id="sym-1382056"></a>

## __anon58bc3bd40102

Source/Runtime/Engine/Public/Physics/SimpleSuspension.h, строка 66 · function

```
__anon58bc3bd40102(const FVector& RayBegin, const FVector& RayEnd, const int32 SpringIndex, FVector& OutRayHitLocation, FVector& OutRayHitNormal)
```

Лямбда AST · строки 66–83

```
65 Захват лямбды — []
68 Объявляет — const FVector Norm = FVector::UpVector;
69 Объявляет — const FVector Diff = RayEnd - RayBegin;
70 Объявляет — const FVector::FReal ProjA = FVector::DotProduct(RayBegin, Norm);
71 Объявляет — const FVector::FReal ProjDiff = FVector::DotProduct(Diff, Norm);
72 Если (FMath::Abs(ProjDiff) > UE_SMALL_NUMBER)
74   Объявляет — const FVector::FReal Lambda = -ProjA / ProjDiff;
75   Если (Lambda > 0.f && Lambda <= 1.f)
77     Записывает в OutRayHitLocation значение RayBegin + (Lambda * Diff)
78     Записывает в OutRayHitNormal значение Norm
79     Возвращает true
82 Возвращает false
```

<a id="sym-1382057"></a>

## FSimpleSuspension::FSimpleSuspension

Source/Runtime/Engine/Public/Physics/SimpleSuspension.h, строка 87 · function

```
FSimpleSuspension::FSimpleSuspension()
```

AST · строки 87–88

```
88 Пустое тело функции.
```

<a id="sym-1382058"></a>

## FSimpleSuspension::FSimpleSuspension

Source/Runtime/Engine/Public/Physics/SimpleSuspension.h, строка 90 · function

```
FSimpleSuspension::FSimpleSuspension(const FSimpleSuspensionParams & SuspensionParams)
```

Передаёт управление Setup с аргументами SuspensionParams. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает Setup(SuspensionParams)
```

<a id="sym-1382059"></a>

## FSimpleSuspension::Setup

Source/Runtime/Engine/Public/Physics/SimpleSuspension.h, строка 99 · prototype

```
void FSimpleSuspension::Setup(const FSimpleSuspensionParams & InSuspensionParams)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346093)

Комментарий исходника

```
Take full set of parameters. They might be invalid, who cares.
```

<a id="sym-1382060"></a>

## FSimpleSuspension::Setup

Source/Runtime/Engine/Public/Physics/SimpleSuspension.h, строка 103 · prototype

```
void FSimpleSuspension::Setup(const FSimpleSuspensionParams & InSuspensionParams,const float TotalMass,const float Gravity)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346094)

Комментарий исходника

```
Copy in a full set of parameters, and then compute the spring params
and overwrite whatever we got for that
```

<a id="sym-1382061"></a>

## FSimpleSuspension::ComputeSpringParams

Source/Runtime/Engine/Public/Physics/SimpleSuspension.h, строка 106 · prototype

```
void FSimpleSuspension::ComputeSpringParams(const float TotalMass,const float Gravity)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346095)

Комментарий исходника

```
Compute sprung masses, stiffnesses, damping, etc.
```

<a id="sym-1382062"></a>

## FSimpleSuspension::Update

Source/Runtime/Engine/Public/Physics/SimpleSuspension.h, строка 111 · prototype

```
void FSimpleSuspension::Update(const FTransform & LocalToWorld,const FVector & LinearVelocity,const FVector & AngularVelocityRad,const FSimpleSuspensionRaycast & RaycastFunction=SimpleSuspensionRaycastGroundPlane)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346096)

Комментарий исходника

```
Compute suspension compressions, individual spring forces, and
the total force that the suspension system wants to apply to the
body. Actual application of this force must be done by someone else.
```

<a id="sym-1382063"></a>

## FSimpleSuspensionHelpers::ComputeSprungMasses

Source/Runtime/Engine/Public/Physics/SimpleSuspension.h, строка 134 · prototype

```
bool FSimpleSuspensionHelpers::ComputeSprungMasses(const TArray<FVector> & MassSpringPositions,const float TotalMass,TArray<float> & OutSprungMasses,FString * ErrMsg=nullptr)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346098)

Комментарий исходника

```
Compute the distribution of the mass of a body among springs.
This method assumes that spring positions are given relative
to the center of mass of the body, and that gravity occurs
in the local -Z direction.

Returns true if it was able to find a valid mass configuration.
If only one or two springs are included, then a valid
configuration may not result in a stable suspension system -
a bicycle or pogostick, for example, which is not perfectly centered
may have a valid sprung mass configuration without being stable.
```

<a id="sym-1382064"></a>

## FSimpleSuspensionHelpers::ComputeSprungMasses

Source/Runtime/Engine/Public/Physics/SimpleSuspension.h, строка 139 · prototype

```
bool FSimpleSuspensionHelpers::ComputeSprungMasses(const TArray<FVector> & LocalSpringPositions,const FVector & LocalCenterOfMass,const float TotalMass,TArray<float> & OutSprungMasses,FString * ErrMsg=nullptr)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346099)

Комментарий исходника

```
Same as above, but allows the caller to specify spring locations
in a local space which is not necessarily originated at the center
of mass.
```

<a id="sym-1382065"></a>

## FSimpleSuspensionHelpers::ComputeSingleAxisLambda

Source/Runtime/Engine/Public/Physics/SimpleSuspension.h, строка 142 · prototype

```
bool FSimpleSuspensionHelpers::ComputeSingleAxisLambda(const FVector::FReal AxisDot,const FVector::FReal SumAxis,const uint32 Count,TArray<FVector::FReal,TFixedAllocator<2>> & Lambdas,FString * ErrMsg=nullptr)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346097)

Комментарий исходника

```
Calculates the Lambdas in the single axis case
```

<a id="sym-1382066"></a>

## FSimpleSuspensionHelpers::ComputeSpringNaturalFrequencyAndDampingRatio

Source/Runtime/Engine/Public/Physics/SimpleSuspension.h, строка 146 · prototype

```
void FSimpleSuspensionHelpers::ComputeSpringNaturalFrequencyAndDampingRatio(const float SprungMass,const float SpringStiffness,const float SpringDamping,float & OutNaturalFrequency,float & OutDampingRatio)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346100)

Комментарий исходника

```
Given a sprung mass and a spring stiffness, compute the natural
frequency of the spring
```

<a id="sym-1382067"></a>

## FSimpleSuspensionHelpers::ComputeSpringStiffness

Source/Runtime/Engine/Public/Physics/SimpleSuspension.h, строка 150 · prototype

```
float FSimpleSuspensionHelpers::ComputeSpringStiffness(const float SprungMass,const float NaturalFrequency)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346101)

Комментарий исходника

```
Given a sprung mass (not just a sprung mass percent!), a desired
natural frequency, compute the stiffness of the spring.
```

<a id="sym-1382068"></a>

## FSimpleSuspensionHelpers::ComputeSpringDamping

Source/Runtime/Engine/Public/Physics/SimpleSuspension.h, строка 155 · prototype

```
float FSimpleSuspensionHelpers::ComputeSpringDamping(const float SprungMass,const float NaturalFrequency,const float DampingRatio)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346102)

Комментарий исходника

```
Given a sprung mass (not just a sprung mass percent!), a desired
natural frequency, and a damping ratio, compute the damping
coefficient of the spring.
```

<a id="sym-1382069"></a>

## FSimpleSuspensionHelpers::ComputeSpringCriticalDamping

Source/Runtime/Engine/Public/Physics/SimpleSuspension.h, строка 159 · prototype

```
float FSimpleSuspensionHelpers::ComputeSpringCriticalDamping(const float SprungMass,const float NaturalFrequency)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346103)

Комментарий исходника

```
Given a sprung mass and a natural frequency, return the damping
coefficient which will critically damp the spring.
```

<a id="sym-1382070"></a>

## FSimpleSuspensionHelpers::ComputeSpringRestLength

Source/Runtime/Engine/Public/Physics/SimpleSuspension.h, строка 163 · prototype

```
float FSimpleSuspensionHelpers::ComputeSpringRestLength(const float SpringStiffness,const float SprungMass,const float SuspendedLength,const float Gravity)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346104)

Комментарий исходника

```
Based on spring stiffness, gravity, and the desired length of the
spring at rest under load, compute its uncompressed rest-length
```

<a id="sym-1382071"></a>

## FSimpleSuspensionHelpers::ComputeSpringParams

Source/Runtime/Engine/Public/Physics/SimpleSuspension.h, строка 166 · prototype

```
void FSimpleSuspensionHelpers::ComputeSpringParams(const TArray<FVector> & LocalSuspensionOrigins,const FVector & LocalCenterOfMass,const float TotalMass,const FVector & LocalSuspensionNormal,const float LocalGroundDistance,const float NaturalFrequency,const float DampingRatio,const float Gravity,TArray<FSimpleSuspensionSpringParams> & OutSpringParams)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346105)

Комментарий исходника

```
Compute an array of FSimpleSupportParams objects
```

<a id="sym-1382072"></a>

## FSimpleSuspensionHelpers::ComputeSpringParams

Source/Runtime/Engine/Public/Physics/SimpleSuspension.h, строка 169 · prototype

```
void FSimpleSuspensionHelpers::ComputeSpringParams(const FSimpleSuspensionParams & SuspensionParams,const float TotalMass,const float Gravity,TArray<FSimpleSuspensionSpringParams> & OutSpringParams)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346106)

Комментарий исходника

```
Compute an array of FSimpleSupportParams objects, based on data from a SuspensionParams object
```

<a id="sym-1382073"></a>

## FSimpleSuspensionHelpers::ComputeWorldSuspensionCoordinates

Source/Runtime/Engine/Public/Physics/SimpleSuspension.h, строка 175 · prototype

```
void FSimpleSuspensionHelpers::ComputeWorldSuspensionCoordinates(const FVector & LocalCenterOfMass,const FVector & LocalSuspensionNormal,const TArray<FVector> & LocalSuspensionOrigins,const FTransform & LocalToWorld,FVector & OutWorldCenterOfMass,FVector & OutWorldSuspensionNormal,TArray<FVector> & OutWorldSuspensionOrigins)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346107)

<a id="sym-1382074"></a>

## FSimpleSuspensionHelpers::ComputeWorldSuspensionCoordinates

Source/Runtime/Engine/Public/Physics/SimpleSuspension.h, строка 177 · prototype

```
void FSimpleSuspensionHelpers::ComputeWorldSuspensionCoordinates(const FSimpleSuspensionParams & SuspensionParams,const FTransform & LocalToWorld,FSimpleSuspensionState & OutSuspensionState)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346108)

<a id="sym-1382075"></a>

## FSimpleSuspensionHelpers::ComputeSuspensionDisplacements

Source/Runtime/Engine/Public/Physics/SimpleSuspension.h, строка 182 · prototype

```
void FSimpleSuspensionHelpers::ComputeSuspensionDisplacements(const TArray<FVector> WorldSuspensionOrigins,const TArray<FSimpleSuspensionSpringParams> & SpringParams,const FVector & WorldSuspensionNormal,const FSimpleSuspensionRaycast & RaycastFunction,TArray<float> & OutSpringDisplacements)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346109)

Комментарий исходника

```
Perform raycasts to compute spring displacements. This helper
doesn't know about "world", so it takes a lambda. Consumers of
this class may just want to do this themselves to avoid this
```

<a id="sym-1382076"></a>

## FSimpleSuspensionHelpers::ComputeSuspensionDisplacements

Source/Runtime/Engine/Public/Physics/SimpleSuspension.h, строка 184 · prototype

```
void FSimpleSuspensionHelpers::ComputeSuspensionDisplacements(const FSimpleSuspensionParams & SuspensionParams,const FSimpleSuspensionRaycast & RaycastFunction,FSimpleSuspensionState InOutSuspensionState)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346110)

<a id="sym-1382077"></a>

## FSimpleSuspensionHelpers::ComputeSpringForce

Source/Runtime/Engine/Public/Physics/SimpleSuspension.h, строка 187 · prototype

```
float FSimpleSuspensionHelpers::ComputeSpringForce(const float SpringStiffness,const float SpringDamping,const float SpringDisplacement,const float SpringVelocity)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346111)

Комментарий исходника

```
Compute the total force that a spring ought to apply
```

<a id="sym-1382078"></a>

## FSimpleSuspensionHelpers::ComputeSuspensionForces

Source/Runtime/Engine/Public/Physics/SimpleSuspension.h, строка 193 · prototype

```
void FSimpleSuspensionHelpers::ComputeSuspensionForces(const FVector & LinearVelocity,const FVector & AngularVelocityRad,const FVector & WorldCenterOfMass,const FVector & WorldSuspensionNormal,const TArray<FVector> WorldSuspensionOrigins,const TArray<FSimpleSuspensionSpringParams> & SpringParams,const TArray<float> & SpringDisplacements,FVector & OutTotalForce,FVector & OutTotalTorque,TArray<float> & OutSpringForces)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346112)

Комментарий исходника

```
Based on the current state of the system, compute the total force
and torque that the suspension system wants to apply to the
suspended body, as well as the spring force magnitudes of each
support.
```

<a id="sym-1382079"></a>

## FSimpleSuspensionHelpers::ComputeSuspensionForces

Source/Runtime/Engine/Public/Physics/SimpleSuspension.h, строка 195 · prototype

```
void FSimpleSuspensionHelpers::ComputeSuspensionForces(const FVector & LinearVelocity,const FVector & AngularVelocityRad,const FSimpleSuspensionState & SuspensionState,const TArray<FSimpleSuspensionSpringParams> & SpringParams,FSimpleSuspensionState & OutSuspensionState)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346113)

<a id="sym-1382080"></a>

## FSimpleSuspensionHelpers::IntegrateSpring

Source/Runtime/Engine/Public/Physics/SimpleSuspension.h, строка 198 · prototype

```
void FSimpleSuspensionHelpers::IntegrateSpring(const float DeltaTime,const float SpringDisplacement,const float SpringVelocity,const FSimpleSuspensionSpringParams & SpringParams,const float SprungMass,float & OutNewSpringDisplacement,float & OutNewSpringVelocity)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346114)

Комментарий исходника

```
Integrate a single spring.
```

<a id="sym-1382081"></a>

## FSimpleSuspensionHelpers::IntegrateSprings

Source/Runtime/Engine/Public/Physics/SimpleSuspension.h, строка 202 · prototype

```
void FSimpleSuspensionHelpers::IntegrateSprings(const float DeltaTime,const TArray<float> & SpringDisplacements,const TArray<float> & SpringVelocities,const TArray<FSimpleSuspensionSpringParams> & SuspensionParams,const TArray<float> & SprungMasses,TArray<float> & OutNewSpringDisplacements,TArray<float> & OutNewSpringVelocities)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346115)

Комментарий исходника

```
Performs a fully implicit damped spring integration to compute next
positions and velocities.
```

<a id="sym-1382082"></a>

## FSimpleSuspensionHelpers::ErrCheck

Source/Runtime/Engine/Public/Physics/SimpleSuspension.h, строка 206 · prototype

```
bool FSimpleSuspensionHelpers::ErrCheck(const bool bCondition,const FString & Message,FString * ErrMsg)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346116)

<a id="sym-1382083"></a>

## FPhysicsTestHelpers::GetWorld

Source/Runtime/Engine/Public/Physics/Tests/PhysicsTestHelpers.h, строка 10 · function

```
UWorld * FPhysicsTestHelpers::GetWorld()
```

AST · строки 10–19

```
12 Ветка препроцессора — #if WITH_EDITOR
13   Если (GIsEditor)
15     Возвращает GWorld
18 Возвращает GEngine->GetWorldContexts()[0].World()
```

<a id="sym-1382084"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/Engine/Public/PhysicsPublic.h, строка 38 · prototype

```
DECLARE_DELEGATE_TwoParams(FCalculateCustomPhysics,float,FBodyInstance *)
```

Явное объявление · строки 38–38

```
Объявляет одноадресный делегат. Аргументы объявления — (FCalculateCustomPhysics,float,FBodyInstance *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1382085"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/Engine/Public/PhysicsPublic.h, строка 45 · prototype

```
DECLARE_DELEGATE_TwoParams(FCalculateCustomProjection,const FBodyInstance *,FTransform &)
```

Явное объявление · строки 45–45

```
Объявляет одноадресный делегат. Аргументы объявления — (FCalculateCustomProjection,const FBodyInstance *,FTransform &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1382086"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/PhysicsPublic.h, строка 48 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FRecalculatedMassProperties,FBodyInstance *)
```

Явное объявление · строки 48–48

```
Объявляет многоадресный делегат. Аргументы объявления — (FRecalculatedMassProperties,FBodyInstance *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1382087"></a>

## FRigidBodyCollisionInfo::FRigidBodyCollisionInfo

Source/Runtime/Engine/Public/PhysicsPublic.h, строка 78 · function

```
FRigidBodyCollisionInfo::FRigidBodyCollisionInfo()
```

AST · строки 78–81

```
78 Инициализирует — : BodyIndex(INDEX_NONE), BoneName(NAME_None)
81 Пустое тело функции.
```

<a id="sym-1382088"></a>

## FRigidBodyCollisionInfo::SetFrom

Source/Runtime/Engine/Public/PhysicsPublic.h, строка 84 · prototype

```
void FRigidBodyCollisionInfo::SetFrom(const FBodyInstance * BodyInst,const FVector & InDeltaVelocity=FVector::ZeroVector)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345602)

Комментарий исходника

```
Utility to set up the body collision info from an FBodyInstance
```

<a id="sym-1382089"></a>

## FRigidBodyCollisionInfo::GetBodyInstance

Source/Runtime/Engine/Public/PhysicsPublic.h, строка 86 · prototype

```
FBodyInstance * FRigidBodyCollisionInfo::GetBodyInstance() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345603)

Комментарий исходника

```
Get body instance
```

<a id="sym-1382090"></a>

## FCollisionNotifyInfo::FCollisionNotifyInfo

Source/Runtime/Engine/Public/PhysicsPublic.h, строка 109 · function

```
FCollisionNotifyInfo::FCollisionNotifyInfo()
```

AST · строки 109–113

```
109 Инициализирует — : bCallEvent0(false), bCallEvent1(false), SolverTime((Chaos::FReal)0.0)
113 Пустое тело функции.
```

<a id="sym-1382091"></a>

## FCollisionNotifyInfo::IsValidForNotify

Source/Runtime/Engine/Public/PhysicsPublic.h, строка 116 · prototype

```
bool FCollisionNotifyInfo::IsValidForNotify() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345604)

Комментарий исходника

```
Check that is is valid to call a notification for this entry. Looks at the IsValid() flags on both Actors.
```

<a id="sym-1382092"></a>

## FPhysCommandHandler::~FPhysCommandHandler

Source/Runtime/Engine/Public/PhysicsPublic.h, строка 139 · prototype

```
FPhysCommandHandler::~FPhysCommandHandler()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345439)

<a id="sym-1382093"></a>

## FPhysCommandHandler::Flush

Source/Runtime/Engine/Public/PhysicsPublic.h, строка 142 · prototype

```
void FPhysCommandHandler::Flush()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345440)

Комментарий исходника

```
Executes pending commands and clears buffer *
```

<a id="sym-1382094"></a>

## FPhysCommandHandler::HasPendingCommands

Source/Runtime/Engine/Public/PhysicsPublic.h, строка 143 · prototype

```
bool FPhysCommandHandler::HasPendingCommands()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345441)

<a id="sym-1382095"></a>

## FPhysCommandHandler::ExecuteCommands

Source/Runtime/Engine/Public/PhysicsPublic.h, строка 158 · prototype

```
void FPhysCommandHandler::ExecuteCommands()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345442)

Комментарий исходника

```
Execute all enqueued commands
```

<a id="sym-1382096"></a>

## FPhysCommandHandler::EnqueueCommand

Source/Runtime/Engine/Public/PhysicsPublic.h, строка 161 · prototype

```
void FPhysCommandHandler::EnqueueCommand(const FPhysPendingCommand & Command)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345443)

Комментарий исходника

```
Enqueue a command to the double buffer
```

<a id="sym-1382097"></a>

## ClearForces_AssumesLocked

Source/Runtime/Engine/Public/PhysicsPublic.h, строка 168 · prototype

```
void ClearForces_AssumesLocked(FBodyInstance * BodyInstance,bool bAllowSubstepping)
```

Комментарий исходника

```
Clears all linear forces on the body
```

<a id="sym-1382098"></a>

## ClearTorques_AssumesLocked

Source/Runtime/Engine/Public/PhysicsPublic.h, строка 172 · prototype

```
void ClearTorques_AssumesLocked(FBodyInstance * BodyInstance,bool bAllowSubstepping)
```

Комментарий исходника

```
Clears all torques on the body
```

<a id="sym-1382099"></a>

## PhysSingleThreadedMode

Source/Runtime/Engine/Public/PhysicsPublic.h, строка 177 · function

```
bool PhysSingleThreadedMode()
```

AST · строки 177–184

```
179 Если (IsRunningDedicatedServer() || !FApp::ShouldUseThreadingForPerformance() || FPlatformMisc::NumberOfCores() < 3 || !FPlatformProcess::SupportsMultithreading() || FParse::Param(FCommandLine::Get(), TEXT("SingleThreadedPhysics")))
181   Возвращает true
183 Возвращает false
```

<a id="sym-1382100"></a>

## operator <<

Source/Runtime/Engine/Public/PhysicsPublic.h, строка 192 · function

```
FArchive & operator <<(FArchive & Ar,FKCachedConvexDataElement & S)
```

Границы Ctags · строки 192–196

```
194 Вызывает S.ConvexElementData.BulkSerialize(Ar)
195 Возвращает Ar
```

<a id="sym-1382101"></a>

## operator <<

Source/Runtime/Engine/Public/PhysicsPublic.h, строка 205 · function

```
FArchive & operator <<(FArchive & Ar,FKCachedConvexData & S)
```

Границы Ctags · строки 205–209

```
207 Операция — Ar << S.CachedConvexElements
208 Возвращает Ar
```

<a id="sym-1382102"></a>

## operator <<

Source/Runtime/Engine/Public/PhysicsPublic.h, строка 217 · function

```
FArchive & operator <<(FArchive & Ar,FKCachedPerTriData & S)
```

Границы Ctags · строки 217–221

```
219 Вызывает S.CachedPerTriData.BulkSerialize(Ar)
220 Возвращает Ar
```

<a id="sym-1382103"></a>

## FKConvexGeomRenderInfo::FKConvexGeomRenderInfo

Source/Runtime/Engine/Public/PhysicsPublic.h, строка 231 · prototype

```
FKConvexGeomRenderInfo::FKConvexGeomRenderInfo()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345492)

<a id="sym-1382104"></a>

## FKConvexGeomRenderInfo::HasValidGeometry

Source/Runtime/Engine/Public/PhysicsPublic.h, строка 234 · prototype

```
bool FKConvexGeomRenderInfo::HasValidGeometry()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345493)

Комментарий исходника

```
Util to see if this render info has some valid geometry to render.
```

<a id="sym-1382105"></a>

## InitGamePhys

Source/Runtime/Engine/Public/PhysicsPublic.h, строка 237 · prototype

```
bool InitGamePhys()
```

Реализация для этой записи пока не установлена.

<a id="sym-1382106"></a>

## TermGamePhys

Source/Runtime/Engine/Public/PhysicsPublic.h, строка 238 · prototype

```
void TermGamePhys()
```

Реализация для этой записи пока не установлена.

<a id="sym-1382107"></a>

## DeferredPhysResourceCleanup

Source/Runtime/Engine/Public/PhysicsPublic.h, строка 241 · prototype

```
void DeferredPhysResourceCleanup()
```

Комментарий исходника

```
Perform any deferred cleanup of resources (GPhysXPendingKillConvex etc)
```

<a id="sym-1382108"></a>

## FindBodyTransform

Source/Runtime/Engine/Public/PhysicsPublic.h, строка 244 · prototype

```
FTransform FindBodyTransform(AActor * Actor,FName BoneName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1382109"></a>

## FindBodyBox

Source/Runtime/Engine/Public/PhysicsPublic.h, строка 245 · prototype

```
FBox FindBodyBox(AActor * Actor,FName BoneName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1382110"></a>

## FPhysicsDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/PhysicsPublic.h, строка 252 · prototype

```
FPhysicsDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPhysicsAssetChanged,const UPhysicsAsset *)
```

Явное объявление · строки 252–252

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPhysicsAssetChanged,const UPhysicsAsset *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1382111"></a>

## FPhysicsDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/PhysicsPublic.h, строка 255 · prototype

```
FPhysicsDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPhysSceneInit,FPhysScene *)
```

Явное объявление · строки 255–255

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPhysSceneInit,FPhysScene *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1382112"></a>

## FPhysicsDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/PhysicsPublic.h, строка 258 · prototype

```
FPhysicsDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPhysSceneTerm,FPhysScene *)
```

Явное объявление · строки 258–258

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPhysSceneTerm,FPhysScene *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1382113"></a>

## FPhysicsDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/PhysicsPublic.h, строка 261 · prototype

```
FPhysicsDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPhysDispatchNotifications,FPhysScene *)
```

Явное объявление · строки 261–261

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPhysDispatchNotifications,FPhysScene *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1382114"></a>

## FPhysicsRepAsyncInputData::FPhysicsRepAsyncInputData

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 80 · function

```
FPhysicsRepAsyncInputData::FPhysicsRepAsyncInputData(Chaos::FConstPhysicsObjectHandle POHandle)
```

AST · строки 80–84

```
81 Инициализирует — : Proxy(nullptr) , PhysicsObject(POHandle) , RepMode(EPhysicsReplicationMode::Default)
84 Пустое тело функции.
```

<a id="sym-1382115"></a>

## FPhysicsReplicationAsyncInput::Reset

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 94 · function

```
void FPhysicsReplicationAsyncInput::Reset()
```

AST · строки 94–99

```
96 Вызывает InputData.Reset()
97 Записывает в NetworkPhysicsTickOffsetAssigned значение false
98 Записывает в NetworkPhysicsTickOffset значение 0
```

<a id="sym-1382116"></a>

## FReplicatedPhysicsTargetAsync::FReplicatedPhysicsTargetAsync

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 104 · function

```
FReplicatedPhysicsTargetAsync::FReplicatedPhysicsTargetAsync()
```

AST · строки 104–127

```
105 Инициализирует — : TargetState() , AccumulatedErrorSeconds(0.0f) , TickCount(0) , ServerFrame(INDEX_NONE) , FrameOffset(0) , ReceiveFrame(INDEX_NONE) , ReceiveInterval(5) , AverageReceiveInterval(5.0f) , RepMode(EPhysicsReplicationMode::Default) , RepModeOverride(EPhysicsReplicationMode::Default) , PrevPosTarget() , PrevRotTarget() , PrevPos() , PrevLinVel() , AccumulatedSleepSeconds(0.0f) , bAllowTargetAltering(false) , WaitForServerFrame(INDEX_NONE) , SimDecayTimeScale(1.0f) , LastLODFrame(INDEX_NONE) , PrevTickCountCached(0) , bPrevAllowTargetAlteringCached(false) , bFrameOffsetCorrectedCached(false)
127 Пустое тело функции.
```

<a id="sym-1382117"></a>

## FReplicatedPhysicsTargetAsync::IsWaiting

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 183 · function

```
const bool FReplicatedPhysicsTargetAsync::IsWaiting() const
```

Результат определяет оператор > для левого операнда WaitForServerFrame и правого операнда INDEX_NONE.

AST · строки 183–183

```
183 Возвращает WaitForServerFrame > INDEX_NONE
```

<a id="sym-1382118"></a>

## FReplicatedPhysicsTargetAsync::SetWaiting

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 186 · function

```
void FReplicatedPhysicsTargetAsync::SetWaiting(int32 InWaitForServerFrame,EPhysicsReplicationMode InRepModeOverride)
```

AST · строки 186–190

```
188 Вызывает SetWaiting(InWaitForServerFrame)
189 Записывает в RepModeOverride значение InRepModeOverride
```

<a id="sym-1382119"></a>

## FReplicatedPhysicsTargetAsync::SetWaiting

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 193 · function

```
void FReplicatedPhysicsTargetAsync::SetWaiting(int32 InWaitForServerFrame)
```

AST · строки 193–197

```
195 Записывает в RepModeOverride значение RepMode
196 Записывает в WaitForServerFrame значение InWaitForServerFrame
```

<a id="sym-1382120"></a>

## FReplicatedPhysicsTargetAsync::UpdateWaiting

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 200 · function

```
void FReplicatedPhysicsTargetAsync::UpdateWaiting(int32 InServerFrame)
```

AST · строки 200–206

```
202 Если (InServerFrame > WaitForServerFrame)
204   Вызывает SetWaiting(INDEX_NONE)
```

<a id="sym-1382121"></a>

## FPhysicsReplicationAsync::GetFNameForStatId

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 215 · prototype

```
FName FPhysicsReplicationAsync::GetFNameForStatId() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345964)

<a id="sym-1382122"></a>

## FPhysicsReplicationAsync::OnPostInitialize_Internal

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 216 · prototype

```
void FPhysicsReplicationAsync::OnPostInitialize_Internal()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345938)

<a id="sym-1382123"></a>

## FPhysicsReplicationAsync::OnPreSimulate_Internal

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 217 · prototype

```
void FPhysicsReplicationAsync::OnPreSimulate_Internal()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345940)

<a id="sym-1382124"></a>

## FPhysicsReplicationAsync::OnPostIntegrate_Internal

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 218 · prototype

```
void FPhysicsReplicationAsync::OnPostIntegrate_Internal()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345941)

<a id="sym-1382125"></a>

## FPhysicsReplicationAsync::OnPostSolve_Internal

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 219 · prototype

```
void FPhysicsReplicationAsync::OnPostSolve_Internal()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345943)

<a id="sym-1382126"></a>

## FPhysicsReplicationAsync::OnPhysicsObjectUnregistered_Internal

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 220 · prototype

```
void FPhysicsReplicationAsync::OnPhysicsObjectUnregistered_Internal(Chaos::FConstPhysicsObjectHandle PhysicsObject)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345933)

<a id="sym-1382127"></a>

## FPhysicsReplicationAsync::ApplyTargetStatesAsync

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 222 · prototype

```
void FPhysicsReplicationAsync::ApplyTargetStatesAsync(const float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345949)

<a id="sym-1382128"></a>

## FPhysicsReplicationAsync::ApplyTargetStatesAsync

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 224 · function

```
void FPhysicsReplicationAsync::ApplyTargetStatesAsync(const float DeltaSeconds,const FPhysicsRepErrorCorrectionData & ErrorCorrection,const TArray<FPhysicsRepAsyncInputData> & TargetStates)
```

Передаёт управление ApplyTargetStatesAsync с аргументами DeltaSeconds. Сам вызов записан как отдельная инструкция.

AST · строки 224–224

```
224 Вызывает ApplyTargetStatesAsync(DeltaSeconds)
```

<a id="sym-1382129"></a>

## FPhysicsReplicationAsync::DefaultReplication_DEPRECATED

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 227 · prototype

```
void FPhysicsReplicationAsync::DefaultReplication_DEPRECATED(Chaos::FRigidBodyHandle_Internal * Handle,const FPhysicsRepAsyncInputData & State,const float DeltaSeconds,const FPhysicsRepErrorCorrectionData & ErrorCorrection)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345954)

Комментарий исходника

```
Replication functions
```

<a id="sym-1382130"></a>

## FPhysicsReplicationAsync::DefaultReplication

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 228 · prototype

```
bool FPhysicsReplicationAsync::DefaultReplication(Chaos::FPBDRigidParticleHandle * Handle,FReplicatedPhysicsTargetAsync & Target,const float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345955)

<a id="sym-1382131"></a>

## FPhysicsReplicationAsync::PredictiveInterpolation

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 229 · prototype

```
bool FPhysicsReplicationAsync::PredictiveInterpolation(Chaos::FPBDRigidParticleHandle * Handle,FReplicatedPhysicsTargetAsync & Target,const float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345956)

<a id="sym-1382132"></a>

## FPhysicsReplicationAsync::ResimulationReplication

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 230 · prototype

```
bool FPhysicsReplicationAsync::ResimulationReplication(Chaos::FPBDRigidParticleHandle * Handle,FReplicatedPhysicsTargetAsync & Target,const float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345962)

<a id="sym-1382133"></a>

## FPhysicsReplicationAsync::RegisterSettings

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 234 · prototype

```
void FPhysicsReplicationAsync::RegisterSettings(Chaos::FConstPhysicsObjectHandle PhysicsObject,TWeakPtr<const FNetworkPhysicsSettingsData> InSettings)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345934)

Комментарий исходника

```
~ Begin IPhysicsReplicationAsync interface
```

<a id="sym-1382134"></a>

## FPhysicsReplicationAsync::AddResimulationRequest_Internal

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 235 · prototype

```
void FPhysicsReplicationAsync::AddResimulationRequest_Internal(const float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345939)

<a id="sym-1382135"></a>

## FPhysicsReplicationAsync::GetNetworkPhysicsTickOffset_Internal

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 237 · function

```
int32 FPhysicsReplicationAsync::GetNetworkPhysicsTickOffset_Internal() const
```

AST · строки 237–237

```
237 Возвращает NetworkPhysicsTickOffset
```

<a id="sym-1382136"></a>

## FPhysicsReplicationAsync::FindOrAddParticleSimDecaySettings

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 239 · prototype

```
TWeakPtr<FParticleSimDecaySettings> FPhysicsReplicationAsync::FindOrAddParticleSimDecaySettings(Chaos::FConstPhysicsObjectHandle PhysicsObject)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345935)

<a id="sym-1382137"></a>

## FPhysicsReplicationAsync::RemoveParticleSimDecaySettings

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 240 · prototype

```
void FPhysicsReplicationAsync::RemoveParticleSimDecaySettings(Chaos::FConstPhysicsObjectHandle PhysicsObject)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345936)

<a id="sym-1382138"></a>

## FPhysicsReplicationAsync::AddObjectToReplication

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 265 · prototype

```
FReplicatedPhysicsTargetAsync * FPhysicsReplicationAsync::AddObjectToReplication(Chaos::FConstPhysicsObjectHandle PhysicsObject)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345944)

<a id="sym-1382139"></a>

## FPhysicsReplicationAsync::RemoveObjectFromReplication

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 266 · prototype

```
void FPhysicsReplicationAsync::RemoveObjectFromReplication(Chaos::FConstPhysicsObjectHandle PhysicsObject)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345945)

<a id="sym-1382140"></a>

## FPhysicsReplicationAsync::UpdateAsyncTarget

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 267 · prototype

```
void FPhysicsReplicationAsync::UpdateAsyncTarget(const FPhysicsRepAsyncInputData & Input,Chaos::FPBDRigidsSolver * RigidsSolver)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345947)

<a id="sym-1382141"></a>

## FPhysicsReplicationAsync::UpdateRewindDataTarget

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 268 · prototype

```
void FPhysicsReplicationAsync::UpdateRewindDataTarget(const FPhysicsRepAsyncInputData & Input)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345946)

<a id="sym-1382142"></a>

## FPhysicsReplicationAsync::CacheResimInteractions

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 269 · prototype

```
void FPhysicsReplicationAsync::CacheResimInteractions()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345948)

<a id="sym-1382143"></a>

## FPhysicsReplicationAsync::FetchObjectSettings

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 271 · prototype

```
void FPhysicsReplicationAsync::FetchObjectSettings(Chaos::FConstPhysicsObjectHandle PhysicsObject)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345937)

Комментарий исходника

```
Sets SettingsCurrent to either the objects custom settings or to the default settings
```

<a id="sym-1382144"></a>

## FPhysicsReplicationAsync::UsePhysicsReplicationLOD

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 272 · prototype

```
bool FPhysicsReplicationAsync::UsePhysicsReplicationLOD()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345965)

<a id="sym-1382145"></a>

## FPhysicsReplicationAsync::CheckTargetResimValidity

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 273 · prototype

```
void FPhysicsReplicationAsync::CheckTargetResimValidity(FReplicatedPhysicsTargetAsync & Target)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345951)

<a id="sym-1382146"></a>

## FPhysicsReplicationAsync::ApplyPhysicsReplicationLOD

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 274 · prototype

```
void FPhysicsReplicationAsync::ApplyPhysicsReplicationLOD(Chaos::FConstPhysicsObjectHandle PhysicsObjectHandle,FReplicatedPhysicsTargetAsync & Target,const uint32 LODFlags)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345953)

<a id="sym-1382147"></a>

## FPhysicsReplicationAsync::DebugDrawReplicationMode

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 275 · prototype

```
void FPhysicsReplicationAsync::DebugDrawReplicationMode(Chaos::FConstPhysicsObjectHandle PhysicsObjectHandle,const FReplicatedPhysicsTargetAsync & Target)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345963)

<a id="sym-1382148"></a>

## FPhysicsReplicationAsync::ShouldResimulateParticle

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 278 · prototype

```
bool FPhysicsReplicationAsync::ShouldResimulateParticle(const Chaos::FPBDRigidParticleHandle * Handle,const FReplicatedPhysicsTargetAsync & Target,const float DeltaSeconds) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345961)

Комментарий исходника

```
Check if we have to resimulate the particle or not
```

<a id="sym-1382149"></a>

## FPhysicsReplicationAsync::IsTargetValidForResim

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 281 · prototype

```
bool FPhysicsReplicationAsync::IsTargetValidForResim(const FReplicatedPhysicsTargetAsync & Target) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345960)

Комментарий исходника

```
Check if a target is valid for resimulation or not
```

<a id="sym-1382150"></a>

## FPhysicsReplicationAsync::GetOrEnableRewindData

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 284 · prototype

```
Chaos::FRewindData * FPhysicsReplicationAsync::GetOrEnableRewindData(Chaos::FPBDRigidsSolver * RigidsSolver)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345952)

Комментарий исходника

```
Returns RewindData if it already exists, otherwise enables RewindCapture (when network physics prediction and a fixed timestep are in use) and returns the freshly enabled instance. Returns nullptr if neither conditions allow enabling.
```

<a id="sym-1382151"></a>

## FPhysicsReplicationAsync::ExtrapolateTarget

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 287 · prototype

```
void FPhysicsReplicationAsync::ExtrapolateTarget(FReplicatedPhysicsTargetAsync & Target,const int32 ExtrapolateFrames,const float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345958)

Комментарий исходника

```
Static function to extrapolate a target for N ticks using X DeltaSeconds
```

<a id="sym-1382152"></a>

## FPhysicsReplicationAsync::ExtrapolateTarget

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 289 · prototype

```
void FPhysicsReplicationAsync::ExtrapolateTarget(FReplicatedPhysicsTargetAsync & Target,const float ExtrapolationTime)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345959)

Комментарий исходника

```
Static function to extrapolate a target for N Seconds
```

<a id="sym-1382153"></a>

## FPhysicsReplicationAsync::Setup

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 292 · function

```
void FPhysicsReplicationAsync::Setup(FRigidBodyErrorCorrection ErrorCorrection)
```

Выполняет присваивание ErrorCorrectionDefault из ErrorCorrection. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 292–295

```
294 Записывает в ErrorCorrectionDefault значение ErrorCorrection
```

<a id="sym-1382154"></a>

## FReplicatedPhysicsTarget::FReplicatedPhysicsTarget

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 304 · function

```
FReplicatedPhysicsTarget::FReplicatedPhysicsTarget(Chaos::FConstPhysicsObjectHandle POHandle=nullptr)
```

AST · строки 304–309

```
305 Инициализирует — : ArrivedTimeSeconds(0.0f) , AccumulatedErrorSeconds(0.0f) , ServerFrame(0) , PhysicsObject(POHandle)
309 Пустое тело функции.
```

<a id="sym-1382155"></a>

## FPhysicsReplication::FPhysicsReplication

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 344 · prototype

```
FPhysicsReplication::FPhysicsReplication(FPhysScene * PhysScene)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345920)

<a id="sym-1382156"></a>

## FPhysicsReplication::~FPhysicsReplication

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 345 · prototype

```
FPhysicsReplication::~FPhysicsReplication()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345921)

<a id="sym-1382157"></a>

## FPhysicsReplication::ShouldSkipPhysicsReplication

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 348 · prototype

```
bool FPhysicsReplication::ShouldSkipPhysicsReplication()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345966)

Комментарий исходника

```
Helper method so the Skip Replication CVar can be check elsewhere (including game extensions to this class)
```

<a id="sym-1382158"></a>

## FPhysicsReplication::Tick

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 351 · prototype

```
void FPhysicsReplication::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345926)

Комментарий исходника

```
Tick and update all body states according to replicated targets
```

<a id="sym-1382159"></a>

## FPhysicsReplication::SetReplicatedTarget

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 354 · prototype

```
void FPhysicsReplication::SetReplicatedTarget(UPrimitiveComponent * Component,FName BoneName,const FRigidBodyState & ReplicatedTarget,int32 ServerFrame)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345922)

Комментарий исходника

```
Sets the latest replicated target for a body instance
```

<a id="sym-1382160"></a>

## FPhysicsReplication::SetReplicatedTarget

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 356 · prototype

```
void FPhysicsReplication::SetReplicatedTarget(Chaos::FConstPhysicsObjectHandle PhysicsObject,const FRigidBodyState & ReplicatedTarget,int32 ServerFrame,EPhysicsReplicationMode ReplicationMode=EPhysicsReplicationMode::Default)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345923)

<a id="sym-1382161"></a>

## FPhysicsReplication::RemoveReplicatedTarget

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 359 · prototype

```
void FPhysicsReplication::RemoveReplicatedTarget(UPrimitiveComponent * Component)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345924)

Комментарий исходника

```
Remove the replicated target
```

<a id="sym-1382162"></a>

## FPhysicsReplication::RemoveReplicatedTarget

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 362 · prototype

```
void FPhysicsReplication::RemoveReplicatedTarget(Chaos::FConstPhysicsObjectHandle PhysicsObject)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345925)

Комментарий исходника

```
Remove the replicated target
```

<a id="sym-1382163"></a>

## FPhysicsReplication::GetNetworkPhysicsTickOffset

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 364 · function

```
int32 FPhysicsReplication::GetNetworkPhysicsTickOffset() const
```

AST · строки 364–364

```
364 Возвращает NetworkPhysicsTickOffset
```

<a id="sym-1382164"></a>

## FPhysicsReplication::OnTick

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 369 · prototype

```
void FPhysicsReplication::OnTick(float DeltaSeconds,TMap<TWeakObjectPtr<UPrimitiveComponent>,FReplicatedPhysicsTarget> & ComponentsToTargets)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345927)

Комментарий исходника

```
Update the physics body state given a set of replicated targets
```

<a id="sym-1382165"></a>

## FPhysicsReplication::OnTargetRestored

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 370 · function

```
void FPhysicsReplication::OnTargetRestored(TWeakObjectPtr<UPrimitiveComponent> Component,const FReplicatedPhysicsTarget & Target)
```

AST · строки 370–370

```
370 Пустое тело функции.
```

<a id="sym-1382166"></a>

## FPhysicsReplication::OnSetReplicatedTarget

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 371 · function

```
void FPhysicsReplication::OnSetReplicatedTarget(UPrimitiveComponent * Component,FName BoneName,const FRigidBodyState & ReplicatedTarget,int32 ServerFrame,FReplicatedPhysicsTarget & Target)
```

AST · строки 371–371

```
371 Пустое тело функции.
```

<a id="sym-1382167"></a>

## FPhysicsReplication::ApplyRigidBodyState

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 374 · prototype

```
bool FPhysicsReplication::ApplyRigidBodyState(float DeltaSeconds,FBodyInstance * BI,FReplicatedPhysicsTarget & PhysicsTarget,const FRigidBodyErrorCorrection & ErrorCorrection,const float PingSecondsOneWay,int32 LocalFrame,int32 NumPredictedFrames)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345929)

Комментарий исходника

```
Called when a dynamic rigid body receives a physics update
```

<a id="sym-1382168"></a>

## FPhysicsReplication::ApplyRigidBodyState

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 375 · prototype

```
bool FPhysicsReplication::ApplyRigidBodyState(float DeltaSeconds,FBodyInstance * BI,FReplicatedPhysicsTarget & PhysicsTarget,const FRigidBodyErrorCorrection & ErrorCorrection,const float PingSecondsOneWay,bool * bDidHardSnap=nullptr)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345930)

<a id="sym-1382169"></a>

## FPhysicsReplication::GetOwningWorld

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 377 · prototype

```
UWorld * FPhysicsReplication::GetOwningWorld()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345967)

<a id="sym-1382170"></a>

## FPhysicsReplication::GetOwningWorld

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 378 · prototype

```
const UWorld * FPhysicsReplication::GetOwningWorld() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345968)

<a id="sym-1382171"></a>

## FPhysicsReplication::GetLocalPing

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 383 · prototype

```
float FPhysicsReplication::GetLocalPing() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345969)

Комментарий исходника

```
Get the ping from this machine to the server
```

<a id="sym-1382172"></a>

## FPhysicsReplication::GetOwnerPing

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 386 · prototype

```
float FPhysicsReplication::GetOwnerPing(const AActor * const Owner,const FReplicatedPhysicsTarget & Target) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345970)

Комментарий исходника

```
Get the ping from
```

<a id="sym-1382173"></a>

## FPhysicsReplication::PrepareAsyncData_External

Source/Runtime/Engine/Public/PhysicsReplication.h, строка 402 · prototype

```
void FPhysicsReplication::PrepareAsyncData_External(const FRigidBodyErrorCorrection & ErrorCorrection)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345932)

<a id="sym-1382174"></a>

## FParticleSimDecaySettings::SetDynamicSettings

Source/Runtime/Engine/Public/PhysicsReplicationInterface.h, строка 31 · function

```
void FParticleSimDecaySettings::SetDynamicSettings(const bool bInUseDynamicTimeScale,const float InDynamicBase,const float InDynamicMin,const float InDynamicMax)
```

AST · строки 31–37

```
33 Записывает в bUseDynamicTimeScale значение bInUseDynamicTimeScale
34 Записывает в DynamicBase значение FMath::Clamp(InDynamicBase, 0.0f, 1.0f)
35 Записывает в DynamicMin значение FMath::Clamp(InDynamicMin, 0.0f, 1.0f)
36 Записывает в DynamicMax значение FMath::Clamp(InDynamicMax, 0.0f, 1.0f)
```

<a id="sym-1382175"></a>

## IPhysicsReplication::~IPhysicsReplication

Source/Runtime/Engine/Public/PhysicsReplicationInterface.h, строка 43 · prototype

```
IPhysicsReplication::~IPhysicsReplication()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1382176"></a>

## IPhysicsReplication::Tick

Source/Runtime/Engine/Public/PhysicsReplicationInterface.h, строка 45 · function

```
void IPhysicsReplication::Tick(float DeltaSeconds)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1382177"></a>

## IPhysicsReplication::SetReplicatedTarget

Source/Runtime/Engine/Public/PhysicsReplicationInterface.h, строка 47 · prototype

```
void IPhysicsReplication::SetReplicatedTarget(UPrimitiveComponent * Component,FName BoneName,const FRigidBodyState & ReplicatedTarget,int32 ServerFrame)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1382178"></a>

## IPhysicsReplication::RemoveReplicatedTarget

Source/Runtime/Engine/Public/PhysicsReplicationInterface.h, строка 49 · prototype

```
void IPhysicsReplication::RemoveReplicatedTarget(UPrimitiveComponent * Component)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1382179"></a>

## IPhysicsReplication::GetNetworkPhysicsTickOffset

Source/Runtime/Engine/Public/PhysicsReplicationInterface.h, строка 52 · function

```
int32 IPhysicsReplication::GetNetworkPhysicsTickOffset() const
```

AST · строки 52–52

```
52 Возвращает 0
```

<a id="sym-1382180"></a>

## IPhysicsReplicationAsync::~IPhysicsReplicationAsync

Source/Runtime/Engine/Public/PhysicsReplicationInterface.h, строка 58 · prototype

```
IPhysicsReplicationAsync::~IPhysicsReplicationAsync()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1382181"></a>

## IPhysicsReplicationAsync::RegisterSettings

Source/Runtime/Engine/Public/PhysicsReplicationInterface.h, строка 61 · function

```
void IPhysicsReplicationAsync::RegisterSettings(Chaos::FConstPhysicsObjectHandle PhysicsObject,FNetworkPhysicsSettingsAsync InSettings)
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-1382182"></a>

## IPhysicsReplicationAsync::RegisterSettings

Source/Runtime/Engine/Public/PhysicsReplicationInterface.h, строка 63 · prototype

```
void IPhysicsReplicationAsync::RegisterSettings(Chaos::FConstPhysicsObjectHandle PhysicsObject,TWeakPtr<const FNetworkPhysicsSettingsData> InSettings)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1382183"></a>

## IPhysicsReplicationAsync::AddResimulationRequest_Internal

Source/Runtime/Engine/Public/PhysicsReplicationInterface.h, строка 66 · prototype

```
void IPhysicsReplicationAsync::AddResimulationRequest_Internal(const float DeltaSeconds)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1382184"></a>

## IPhysicsReplicationAsync::GetNetworkPhysicsTickOffset_Internal

Source/Runtime/Engine/Public/PhysicsReplicationInterface.h, строка 69 · function

```
int32 IPhysicsReplicationAsync::GetNetworkPhysicsTickOffset_Internal() const
```

AST · строки 69–69

```
69 Возвращает 0
```

<a id="sym-1382185"></a>

## IPhysicsReplicationAsync::FindOrAddParticleSimDecaySettings

Source/Runtime/Engine/Public/PhysicsReplicationInterface.h, строка 72 · function

```
TWeakPtr<FParticleSimDecaySettings> IPhysicsReplicationAsync::FindOrAddParticleSimDecaySettings(Chaos::FConstPhysicsObjectHandle PhysicsObject)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 72–72

```
72 Возвращает nullptr
```

<a id="sym-1382186"></a>

## IPhysicsReplicationAsync::RemoveParticleSimDecaySettings

Source/Runtime/Engine/Public/PhysicsReplicationInterface.h, строка 75 · function

```
void IPhysicsReplicationAsync::RemoveParticleSimDecaySettings(Chaos::FConstPhysicsObjectHandle PhysicsObject)
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-1382187"></a>

## FPhysicsReplicationLOD::FPhysicsReplicationLOD

Source/Runtime/Engine/Public/PhysicsReplicationLOD.h, строка 34 · prototype

```
FPhysicsReplicationLOD::FPhysicsReplicationLOD(FPhysScene * PhysScene)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345983)

<a id="sym-1382188"></a>

## FPhysicsReplicationLOD::~FPhysicsReplicationLOD

Source/Runtime/Engine/Public/PhysicsReplicationLOD.h, строка 36 · prototype

```
FPhysicsReplicationLOD::~FPhysicsReplicationLOD()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345984)

<a id="sym-1382189"></a>

## FPhysicsReplicationLOD::SetEnabled

Source/Runtime/Engine/Public/PhysicsReplicationLOD.h, строка 40 · prototype

```
void FPhysicsReplicationLOD::SetEnabled(const bool bInEnabled)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345985)

<a id="sym-1382190"></a>

## FPhysicsReplicationLOD::IsEnabled

Source/Runtime/Engine/Public/PhysicsReplicationLOD.h, строка 41 · prototype

```
bool FPhysicsReplicationLOD::IsEnabled() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345986)

<a id="sym-1382191"></a>

## FPhysicsReplicationLOD::RegisterFocalPoint_External

Source/Runtime/Engine/Public/PhysicsReplicationLOD.h, строка 44 · prototype

```
void FPhysicsReplicationLOD::RegisterFocalPoint_External(const UPrimitiveComponent * Component,FName BoneName=NAME_None)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345987)

Комментарий исходника

```
Register a components physics object as a Focal Particle in LOD
```

<a id="sym-1382192"></a>

## FPhysicsReplicationLOD::UnregisterFocalPoint_External

Source/Runtime/Engine/Public/PhysicsReplicationLOD.h, строка 46 · prototype

```
void FPhysicsReplicationLOD::UnregisterFocalPoint_External(const UPrimitiveComponent * Component,FName BoneName=NAME_None)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345988)

Комментарий исходника

```
Unregister a components physics object as a Focal Particle in LOD
```

<a id="sym-1382193"></a>

## FPhysicsReplicationLOD::RegisterFocalPoint_External

Source/Runtime/Engine/Public/PhysicsReplicationLOD.h, строка 49 · prototype

```
void FPhysicsReplicationLOD::RegisterFocalPoint_External(Chaos::FConstPhysicsObjectHandle PhysicsObject)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345989)

Комментарий исходника

```
Register PhysicsObject as a Focal Particle in LOD
```

<a id="sym-1382194"></a>

## FPhysicsReplicationLOD::UnregisterFocalPoint_External

Source/Runtime/Engine/Public/PhysicsReplicationLOD.h, строка 51 · prototype

```
void FPhysicsReplicationLOD::UnregisterFocalPoint_External(Chaos::FConstPhysicsObjectHandle PhysicsObject)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345990)

Комментарий исходника

```
Unregister PhysicsObject as a Focal Particle in LOD
```

<a id="sym-1382195"></a>

## FPhysicsReplicationLOD::GetPhysicsReplicationLOD_Internal

Source/Runtime/Engine/Public/PhysicsReplicationLOD.h, строка 54 · prototype

```
IPhysicsReplicationLODAsync * FPhysicsReplicationLOD::GetPhysicsReplicationLOD_Internal()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345991)

Комментарий исходника

```
Get the PhysicsThread instance of the PhysicsReplicationLOD
```

<a id="sym-1382196"></a>

## FPhysicsReplicationLODAsyncInput::Reset

Source/Runtime/Engine/Public/PhysicsReplicationLOD.h, строка 74 · function

```
void FPhysicsReplicationLODAsyncInput::Reset()
```

AST · строки 74–79

```
76 Вызывает bEnabled.Reset()
77 Вызывает PhysicsObjectsToRegister.Reset()
78 Вызывает PhysicsObjectsToUnregister.Reset()
```

<a id="sym-1382197"></a>

## FPhysicsReplicationLODAsync::FPhysicsReplicationLODAsync

Source/Runtime/Engine/Public/PhysicsReplicationLOD.h, строка 93 · function

```
FPhysicsReplicationLODAsync::FPhysicsReplicationLODAsync()
```

AST · строки 93–105

```
94 Инициализирует — : bEnabled(false) , DefaultSettings() , LodData() , FocalParticles() , ParticlesInFocalIslands() , CachedIslandLodData() , ParticleIslands() , IslandParticles() , IslandAABB() , ParticleAABB()
104 Пустое тело функции.
```

<a id="sym-1382198"></a>

## FPhysicsReplicationLODAsync::~FPhysicsReplicationLODAsync

Source/Runtime/Engine/Public/PhysicsReplicationLOD.h, строка 107 · prototype

```
FPhysicsReplicationLODAsync::~FPhysicsReplicationLODAsync()
```

Явное объявление · строки 107–107

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1382199"></a>

## FPhysicsReplicationLODAsync::OnPostInitialize_Internal

Source/Runtime/Engine/Public/PhysicsReplicationLOD.h, строка 110 · prototype

```
void FPhysicsReplicationLODAsync::OnPostInitialize_Internal()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345993)

<a id="sym-1382200"></a>

## FPhysicsReplicationLODAsync::ProcessInputs_Internal

Source/Runtime/Engine/Public/PhysicsReplicationLOD.h, строка 111 · prototype

```
void FPhysicsReplicationLODAsync::ProcessInputs_Internal(int32 PhysicsStep)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345994)

<a id="sym-1382201"></a>

## FPhysicsReplicationLODAsync::OnPreSimulate_Internal

Source/Runtime/Engine/Public/PhysicsReplicationLOD.h, строка 112 · prototype

```
void FPhysicsReplicationLODAsync::OnPreSimulate_Internal()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345998)

<a id="sym-1382202"></a>

## FPhysicsReplicationLODAsync::OnPostSolve_Internal

Source/Runtime/Engine/Public/PhysicsReplicationLOD.h, строка 113 · prototype

```
void FPhysicsReplicationLODAsync::OnPostSolve_Internal()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345995)

<a id="sym-1382203"></a>

## FPhysicsReplicationLODAsync::OnPhysicsObjectUnregistered_Internal

Source/Runtime/Engine/Public/PhysicsReplicationLOD.h, строка 114 · prototype

```
void FPhysicsReplicationLODAsync::OnPhysicsObjectUnregistered_Internal(Chaos::FConstPhysicsObjectHandle PhysicsObject)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345999)

<a id="sym-1382204"></a>

## FPhysicsReplicationLODAsync::IsEnabled

Source/Runtime/Engine/Public/PhysicsReplicationLOD.h, строка 118 · prototype

```
bool FPhysicsReplicationLODAsync::IsEnabled() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345992)

<a id="sym-1382205"></a>

## FPhysicsReplicationLODAsync::RegisterFocalPoint_Internal

Source/Runtime/Engine/Public/PhysicsReplicationLOD.h, строка 121 · prototype

```
void FPhysicsReplicationLODAsync::RegisterFocalPoint_Internal(Chaos::FConstPhysicsObjectHandle PhysicsObject)
```

[Разбор связанной реализации](symbols-1346.md#sym-1346000)

Комментарий исходника

```
Register PhysicsObject as a Focal Particle in LOD
```

<a id="sym-1382206"></a>

## FPhysicsReplicationLODAsync::UnregisterFocalPoint_Internal

Source/Runtime/Engine/Public/PhysicsReplicationLOD.h, строка 123 · prototype

```
void FPhysicsReplicationLODAsync::UnregisterFocalPoint_Internal(Chaos::FConstPhysicsObjectHandle PhysicsObject)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346001)

Комментарий исходника

```
Unregister PhysicsObject as a Focal Particle in LOD
```

<a id="sym-1382207"></a>

## FPhysicsReplicationLODAsync::GetLODData_Internal

Source/Runtime/Engine/Public/PhysicsReplicationLOD.h, строка 128 · prototype

```
FPhysicsRepLodData * FPhysicsReplicationLODAsync::GetLODData_Internal(Chaos::FConstPhysicsObjectHandle PhysicsObject,const uint32 LODFlags=EPhysicsReplicationLODFlags::LODFlag_All)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346002)

Комментарий исходника

```
Receive the LOD data for @param PhysicsObject, based on its relation to registered Focal Particles in LOD.
NOTE: @param PhysicsObject will no be manipulated by the LOD, the returning FPhysicsRepLodData has data and recommendation that can be used by the caller.
@param LODFlags is of type EPhysicsReplicationLODFlags
```

<a id="sym-1382208"></a>

## FPhysicsReplicationLODAsync::ConsumeAsyncInput

Source/Runtime/Engine/Public/PhysicsReplicationLOD.h, строка 131 · prototype

```
void FPhysicsReplicationLODAsync::ConsumeAsyncInput()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345997)

<a id="sym-1382209"></a>

## FPhysicsReplicationLODAsync::CacheParticlesInFocalIslands

Source/Runtime/Engine/Public/PhysicsReplicationLOD.h, строка 132 · prototype

```
void FPhysicsReplicationLODAsync::CacheParticlesInFocalIslands()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345996)

<a id="sym-1382210"></a>

## FPhysicsReplicationLODAsync::PerformIslandLOD

Source/Runtime/Engine/Public/PhysicsReplicationLOD.h, строка 134 · prototype

```
bool FPhysicsReplicationLODAsync::PerformIslandLOD(const Chaos::FGeometryParticleHandle & ParticleHandle,const uint32 LODFlags)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346003)

<a id="sym-1382211"></a>

## FPhysicsReplicationLODAsync::PerformDistanceLOD

Source/Runtime/Engine/Public/PhysicsReplicationLOD.h, строка 135 · prototype

```
bool FPhysicsReplicationLODAsync::PerformDistanceLOD(const Chaos::FGeometryParticleHandle & ParticleHandle,const uint32 LODFlags)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346004)

<a id="sym-1382212"></a>

## IPhysicsReplicationLOD::~IPhysicsReplicationLOD

Source/Runtime/Engine/Public/PhysicsReplicationLODInterface.h, строка 15 · prototype

```
IPhysicsReplicationLOD::~IPhysicsReplicationLOD()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1382213"></a>

## IPhysicsReplicationLOD::SetEnabled

Source/Runtime/Engine/Public/PhysicsReplicationLODInterface.h, строка 17 · prototype

```
void IPhysicsReplicationLOD::SetEnabled(const bool bInEnabled)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1382214"></a>

## IPhysicsReplicationLOD::IsEnabled

Source/Runtime/Engine/Public/PhysicsReplicationLODInterface.h, строка 18 · prototype

```
bool IPhysicsReplicationLOD::IsEnabled() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1382215"></a>

## IPhysicsReplicationLOD::RegisterFocalPoint_External

Source/Runtime/Engine/Public/PhysicsReplicationLODInterface.h, строка 20 · prototype

```
void IPhysicsReplicationLOD::RegisterFocalPoint_External(const UPrimitiveComponent * Component,FName BoneName=NAME_None)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1382216"></a>

## IPhysicsReplicationLOD::UnregisterFocalPoint_External

Source/Runtime/Engine/Public/PhysicsReplicationLODInterface.h, строка 21 · prototype

```
void IPhysicsReplicationLOD::UnregisterFocalPoint_External(const UPrimitiveComponent * Component,FName BoneName=NAME_None)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1382217"></a>

## IPhysicsReplicationLOD::RegisterFocalPoint_External

Source/Runtime/Engine/Public/PhysicsReplicationLODInterface.h, строка 22 · prototype

```
void IPhysicsReplicationLOD::RegisterFocalPoint_External(Chaos::FConstPhysicsObjectHandle PhysicsObject)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1382218"></a>

## IPhysicsReplicationLOD::UnregisterFocalPoint_External

Source/Runtime/Engine/Public/PhysicsReplicationLODInterface.h, строка 23 · prototype

```
void IPhysicsReplicationLOD::UnregisterFocalPoint_External(Chaos::FConstPhysicsObjectHandle PhysicsObject)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1382219"></a>

## IPhysicsReplicationLOD::GetPhysicsReplicationLOD_Internal

Source/Runtime/Engine/Public/PhysicsReplicationLODInterface.h, строка 25 · prototype

```
IPhysicsReplicationLODAsync * IPhysicsReplicationLOD::GetPhysicsReplicationLOD_Internal()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1382220"></a>

## FPhysicsRepLodData::FPhysicsRepLodData

Source/Runtime/Engine/Public/PhysicsReplicationLODInterface.h, строка 30 · function

```
FPhysicsRepLodData::FPhysicsRepLodData()
```

AST · строки 30–35

```
31 Инициализирует — : DataAssigned(false) , AlignedTime(0.0f) , AlignedFrame(0) , bKinematic(false)
35 Пустое тело функции.
```

<a id="sym-1382221"></a>

## FPhysicsRepLodData::Reset

Source/Runtime/Engine/Public/PhysicsReplicationLODInterface.h, строка 42 · function

```
void FPhysicsRepLodData::Reset()
```

AST · строки 42–48

```
44 Записывает в DataAssigned значение false
45 Записывает в AlignedTime значение 0.0f
46 Записывает в AlignedFrame значение 0
47 Записывает в bKinematic значение false
```

<a id="sym-1382222"></a>

## IPhysicsReplicationLODAsync::~IPhysicsReplicationLODAsync

Source/Runtime/Engine/Public/PhysicsReplicationLODInterface.h, строка 54 · prototype

```
IPhysicsReplicationLODAsync::~IPhysicsReplicationLODAsync()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1382223"></a>

## IPhysicsReplicationLODAsync::IsEnabled

Source/Runtime/Engine/Public/PhysicsReplicationLODInterface.h, строка 56 · prototype

```
bool IPhysicsReplicationLODAsync::IsEnabled() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1382224"></a>

## IPhysicsReplicationLODAsync::RegisterFocalPoint_Internal

Source/Runtime/Engine/Public/PhysicsReplicationLODInterface.h, строка 58 · prototype

```
void IPhysicsReplicationLODAsync::RegisterFocalPoint_Internal(Chaos::FConstPhysicsObjectHandle PhysicsObject)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1382225"></a>

## IPhysicsReplicationLODAsync::UnregisterFocalPoint_Internal

Source/Runtime/Engine/Public/PhysicsReplicationLODInterface.h, строка 59 · prototype

```
void IPhysicsReplicationLODAsync::UnregisterFocalPoint_Internal(Chaos::FConstPhysicsObjectHandle PhysicsObject)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1382226"></a>

## IPhysicsReplicationLODAsync::GetLODData_Internal

Source/Runtime/Engine/Public/PhysicsReplicationLODInterface.h, строка 61 · prototype

```
FPhysicsRepLodData * IPhysicsReplicationLODAsync::GetLODData_Internal(Chaos::FConstPhysicsObjectHandle PhysicsObject,const uint32 LODFlags=UINT_MAX)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1382227"></a>

## FPhysxUserData::FPhysxUserData

Source/Runtime/Engine/Public/PhysxUserData.h, строка 43 · function

```
FPhysxUserData::FPhysxUserData()
```

AST · строки 43–43

```
43 Инициализирует — :Type(EPhysxUserDataType::Invalid), Payload(nullptr)
43 Пустое тело функции.
```

<a id="sym-1382228"></a>

## FPhysxUserData::FPhysxUserData

Source/Runtime/Engine/Public/PhysxUserData.h, строка 44 · function

```
FPhysxUserData::FPhysxUserData(FBodyInstance * InPayload)
```

AST · строки 44–44

```
44 Инициализирует — :Type(EPhysxUserDataType::BodyInstance), Payload(InPayload)
44 Пустое тело функции.
```

<a id="sym-1382229"></a>

## FPhysxUserData::FPhysxUserData

Source/Runtime/Engine/Public/PhysxUserData.h, строка 45 · function

```
FPhysxUserData::FPhysxUserData(UPhysicalMaterial * InPayload)
```

AST · строки 45–45

```
45 Инициализирует — :Type(EPhysxUserDataType::PhysicalMaterial), Payload(InPayload)
45 Пустое тело функции.
```

<a id="sym-1382230"></a>

## FPhysxUserData::FPhysxUserData

Source/Runtime/Engine/Public/PhysxUserData.h, строка 46 · function

```
FPhysxUserData::FPhysxUserData(FPhysScene * InPayload)
```

AST · строки 46–46

```
46 Инициализирует — :Type(EPhysxUserDataType::PhysScene), Payload(InPayload)
46 Пустое тело функции.
```

<a id="sym-1382231"></a>

## FPhysxUserData::FPhysxUserData

Source/Runtime/Engine/Public/PhysxUserData.h, строка 47 · function

```
FPhysxUserData::FPhysxUserData(FConstraintInstance * InPayload)
```

AST · строки 47–47

```
47 Инициализирует — :Type(EPhysxUserDataType::ConstraintInstance), Payload(InPayload)
47 Пустое тело функции.
```

<a id="sym-1382232"></a>

## FPhysxUserData::FPhysxUserData

Source/Runtime/Engine/Public/PhysxUserData.h, строка 48 · function

```
FPhysxUserData::FPhysxUserData(UPrimitiveComponent * InPayload)
```

AST · строки 48–48

```
48 Инициализирует — :Type(EPhysxUserDataType::PrimitiveComponent), Payload(InPayload)
48 Пустое тело функции.
```

<a id="sym-1382233"></a>

## FPhysxUserData::FPhysxUserData

Source/Runtime/Engine/Public/PhysxUserData.h, строка 49 · function

```
FPhysxUserData::FPhysxUserData(FKShapeElem * InPayload)
```

AST · строки 49–49

```
49 Инициализирует — :Type(EPhysxUserDataType::AggShape), Payload(InPayload)
49 Пустое тело функции.
```

<a id="sym-1382234"></a>

## FPhysxUserData::FPhysxUserData

Source/Runtime/Engine/Public/PhysxUserData.h, строка 50 · function

```
FPhysxUserData::FPhysxUserData(FCustomPhysXPayload * InPayload)
```

AST · строки 50–50

```
50 Инициализирует — :Type(EPhysxUserDataType::CustomPayload), Payload(InPayload)
50 Пустое тело функции.
```

<a id="sym-1382235"></a>

## FPhysxUserData::Get

Source/Runtime/Engine/Public/PhysxUserData.h, строка 52 · prototype

```
T * FPhysxUserData::Get(void * UserData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1382236"></a>

## FPhysxUserData::Set

Source/Runtime/Engine/Public/PhysxUserData.h, строка 53 · prototype

```
void FPhysxUserData::Set(void * UserData,T * Payload)
```

Реализация для этой записи пока не установлена.

<a id="sym-1382237"></a>

## FPhysxUserData::IsGarbage

Source/Runtime/Engine/Public/PhysxUserData.h, строка 56 · function

```
bool FPhysxUserData::IsGarbage(void * UserData)
```

AST · строки 56–56

```
56 Возвращает ((FPhysxUserData*)UserData)->Type < EPhysxUserDataType::Invalid || ((FPhysxUserData*)UserData)->Type > EPhysxUserDataType::CustomPayload
```

<a id="sym-1382238"></a>

## FPhysxUserData::Get

Source/Runtime/Engine/Public/PhysxUserData.h, строка 59 · function

```
FBodyInstance * FPhysxUserData::Get(void * UserData)
```

AST · строки 59–59

```
59 Если (!UserData || ((FPhysxUserData*)UserData)->Type != EPhysxUserDataType::BodyInstance)
59   Возвращает nullptr
59 Возвращает (FBodyInstance*)((FPhysxUserData*)UserData)->Payload
```

<a id="sym-1382239"></a>

## FPhysxUserData::Get

Source/Runtime/Engine/Public/PhysxUserData.h, строка 60 · function

```
UPhysicalMaterial * FPhysxUserData::Get(void * UserData)
```

AST · строки 60–60

```
60 Если (!UserData || ((FPhysxUserData*)UserData)->Type != EPhysxUserDataType::PhysicalMaterial)
60   Возвращает nullptr
60 Возвращает (UPhysicalMaterial*)((FPhysxUserData*)UserData)->Payload
```

<a id="sym-1382240"></a>

## FPhysxUserData::Get

Source/Runtime/Engine/Public/PhysxUserData.h, строка 61 · function

```
FPhysScene * FPhysxUserData::Get(void * UserData)
```

AST · строки 61–61

```
61 Если (!UserData || ((FPhysxUserData*)UserData)->Type != EPhysxUserDataType::PhysScene)
61   Возвращает nullptr
61 Возвращает (FPhysScene*)((FPhysxUserData*)UserData)->Payload
```

<a id="sym-1382241"></a>

## FPhysxUserData::Get

Source/Runtime/Engine/Public/PhysxUserData.h, строка 62 · function

```
FConstraintInstance * FPhysxUserData::Get(void * UserData)
```

AST · строки 62–62

```
62 Если (!UserData || ((FPhysxUserData*)UserData)->Type != EPhysxUserDataType::ConstraintInstance)
62   Возвращает nullptr
62 Возвращает (FConstraintInstance*)((FPhysxUserData*)UserData)->Payload
```

<a id="sym-1382242"></a>

## FPhysxUserData::Get

Source/Runtime/Engine/Public/PhysxUserData.h, строка 63 · function

```
UPrimitiveComponent * FPhysxUserData::Get(void * UserData)
```

AST · строки 63–63

```
63 Если (!UserData || ((FPhysxUserData*)UserData)->Type != EPhysxUserDataType::PrimitiveComponent)
63   Возвращает nullptr
63 Возвращает (UPrimitiveComponent*)((FPhysxUserData*)UserData)->Payload
```

<a id="sym-1382243"></a>

## FPhysxUserData::Get

Source/Runtime/Engine/Public/PhysxUserData.h, строка 64 · function

```
FKShapeElem * FPhysxUserData::Get(void * UserData)
```

AST · строки 64–64

```
64 Если (!UserData || ((FPhysxUserData*)UserData)->Type != EPhysxUserDataType::AggShape)
64   Возвращает nullptr
64 Возвращает (FKShapeElem*)((FPhysxUserData*)UserData)->Payload
```

<a id="sym-1382244"></a>

## FPhysxUserData::Get

Source/Runtime/Engine/Public/PhysxUserData.h, строка 65 · function

```
FCustomPhysXPayload * FPhysxUserData::Get(void * UserData)
```

AST · строки 65–65

```
65 Если (!UserData || ((FPhysxUserData*)UserData)->Type != EPhysxUserDataType::CustomPayload)
65   Возвращает nullptr
65 Возвращает (FCustomPhysXPayload*)((FPhysxUserData*)UserData)->Payload
```

<a id="sym-1382245"></a>

## FPhysxUserData::Set

Source/Runtime/Engine/Public/PhysxUserData.h, строка 67 · function

```
void FPhysxUserData::Set(void * UserData,FBodyInstance * Payload)
```

AST · строки 67–67

```
67 Вызывает check(UserData)
67 Записывает в ((FPhysxUserData*)UserData)->Type значение EPhysxUserDataType::BodyInstance
67 Записывает в ((FPhysxUserData*)UserData)->Payload значение Payload
```

<a id="sym-1382246"></a>

## FPhysxUserData::Set

Source/Runtime/Engine/Public/PhysxUserData.h, строка 68 · function

```
void FPhysxUserData::Set(void * UserData,UPhysicalMaterial * Payload)
```

AST · строки 68–68

```
68 Вызывает check(UserData)
68 Записывает в ((FPhysxUserData*)UserData)->Type значение EPhysxUserDataType::PhysicalMaterial
68 Записывает в ((FPhysxUserData*)UserData)->Payload значение Payload
```

<a id="sym-1382247"></a>

## FPhysxUserData::Set

Source/Runtime/Engine/Public/PhysxUserData.h, строка 69 · function

```
void FPhysxUserData::Set(void * UserData,FPhysScene * Payload)
```

AST · строки 69–69

```
69 Вызывает check(UserData)
69 Записывает в ((FPhysxUserData*)UserData)->Type значение EPhysxUserDataType::PhysScene
69 Записывает в ((FPhysxUserData*)UserData)->Payload значение Payload
```

<a id="sym-1382248"></a>

## FPhysxUserData::Set

Source/Runtime/Engine/Public/PhysxUserData.h, строка 70 · function

```
void FPhysxUserData::Set(void * UserData,FConstraintInstance * Payload)
```

AST · строки 70–70

```
70 Вызывает check(UserData)
70 Записывает в ((FPhysxUserData*)UserData)->Type значение EPhysxUserDataType::ConstraintInstance
70 Записывает в ((FPhysxUserData*)UserData)->Payload значение Payload
```

<a id="sym-1382249"></a>

## FPhysxUserData::Set

Source/Runtime/Engine/Public/PhysxUserData.h, строка 71 · function

```
void FPhysxUserData::Set(void * UserData,UPrimitiveComponent * Payload)
```

AST · строки 71–71

```
71 Вызывает check(UserData)
71 Записывает в ((FPhysxUserData*)UserData)->Type значение EPhysxUserDataType::PrimitiveComponent
71 Записывает в ((FPhysxUserData*)UserData)->Payload значение Payload
```

<a id="sym-1382250"></a>

## FPhysxUserData::Set

Source/Runtime/Engine/Public/PhysxUserData.h, строка 72 · function

```
void FPhysxUserData::Set(void * UserData,FKShapeElem * Payload)
```

AST · строки 72–72

```
72 Вызывает check(UserData)
72 Записывает в ((FPhysxUserData*)UserData)->Type значение EPhysxUserDataType::AggShape
72 Записывает в ((FPhysxUserData*)UserData)->Payload значение Payload
```

<a id="sym-1382251"></a>

## FPhysxUserData::Set

Source/Runtime/Engine/Public/PhysxUserData.h, строка 73 · function

```
void FPhysxUserData::Set(void * UserData,FCustomPhysXPayload * Payload)
```

AST · строки 73–73

```
73 Вызывает check(UserData)
73 Записывает в ((FPhysxUserData*)UserData)->Type значение EPhysxUserDataType::CustomPayload
73 Записывает в ((FPhysxUserData*)UserData)->Payload значение Payload
```

<a id="sym-1382252"></a>

## FPlanarReflectionRenderTarget::FPlanarReflectionRenderTarget

Source/Runtime/Engine/Public/PlanarReflectionSceneProxy.h, строка 25 · function

```
FPlanarReflectionRenderTarget::FPlanarReflectionRenderTarget(FIntPoint InSize)
```

AST · строки 25–27

```
25 Инициализирует — : Size(InSize)
27 Пустое тело функции.
```

<a id="sym-1382253"></a>

## FPlanarReflectionRenderTarget::InitRHI

Source/Runtime/Engine/Public/PlanarReflectionSceneProxy.h, строка 29 · function

```
void FPlanarReflectionRenderTarget::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 29–50

```
32 Объявляет — FSamplerStateInitializerRHI SamplerStateInitializer ( SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp );
39 Записывает в SamplerStateRHI значение GetOrCreateSamplerState(SamplerStateInitializer)
41 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("FPlanarReflectionRenderTarget")) .SetExtent(GetSizeXY()) .SetFormat(PF_FloatRGBA) .SetClearValue(FClearValueBinding::Black) .SetFlags(ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::ShaderResource) .SetInitialState(ERHIAccess::SRVMask);
49 Записывает в RenderTargetTextureRHI значение TextureRHI = RHICmdList.CreateTexture(Desc)
```

<a id="sym-1382254"></a>

## FPlanarReflectionRenderTarget::GetSizeXY

Source/Runtime/Engine/Public/PlanarReflectionSceneProxy.h, строка 52 · function

```
FIntPoint FPlanarReflectionRenderTarget::GetSizeXY() const
```

AST · строки 52–52

```
52 Возвращает Size
```

<a id="sym-1382255"></a>

## FPlanarReflectionRenderTarget::GetSizeX

Source/Runtime/Engine/Public/PlanarReflectionSceneProxy.h, строка 55 · function

```
uint32 FPlanarReflectionRenderTarget::GetSizeX() const
```

AST · строки 55–58

```
57 Возвращает Size.X
```

<a id="sym-1382256"></a>

## FPlanarReflectionRenderTarget::GetSizeY

Source/Runtime/Engine/Public/PlanarReflectionSceneProxy.h, строка 60 · function

```
uint32 FPlanarReflectionRenderTarget::GetSizeY() const
```

AST · строки 60–63

```
62 Возвращает Size.Y
```

<a id="sym-1382257"></a>

## FPlanarReflectionRenderTarget::GetDisplayGamma

Source/Runtime/Engine/Public/PlanarReflectionSceneProxy.h, строка 65 · function

```
float FPlanarReflectionRenderTarget::GetDisplayGamma() const
```

AST · строки 65–65

```
65 Возвращает 1.0f
```

<a id="sym-1382258"></a>

## FPlanarReflectionRenderTarget::GetFriendlyName

Source/Runtime/Engine/Public/PlanarReflectionSceneProxy.h, строка 67 · function

```
FString FPlanarReflectionRenderTarget::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "FPlanarReflectionRenderTarget". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает TEXT("FPlanarReflectionRenderTarget")
```

<a id="sym-1382259"></a>

## FPlanarReflectionRenderTarget::GetGPUMask

Source/Runtime/Engine/Public/PlanarReflectionSceneProxy.h, строка 69 · function

```
FRHIGPUMask FPlanarReflectionRenderTarget::GetGPUMask(FRHICommandListImmediate & RHICmdList) const
```

AST · строки 69–72

```
71 Возвращает ActiveGPUMask
```

<a id="sym-1382260"></a>

## FPlanarReflectionRenderTarget::SetActiveGPUMask

Source/Runtime/Engine/Public/PlanarReflectionSceneProxy.h, строка 75 · function

```
void FPlanarReflectionRenderTarget::SetActiveGPUMask(FRHIGPUMask InGPUMask)
```

AST · строки 75–79

```
77 Вызывает check(IsInRenderingThread())
78 Записывает в ActiveGPUMask значение InGPUMask
```

<a id="sym-1382261"></a>

## FPlanarReflectionSceneProxy::FPlanarReflectionSceneProxy

Source/Runtime/Engine/Public/PlanarReflectionSceneProxy.h, строка 91 · prototype

```
FPlanarReflectionSceneProxy::FPlanarReflectionSceneProxy(UPlanarReflectionComponent * Component)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346243)

<a id="sym-1382262"></a>

## FPlanarReflectionSceneProxy::UpdateTransform

Source/Runtime/Engine/Public/PlanarReflectionSceneProxy.h, строка 93 · function

```
void FPlanarReflectionSceneProxy::UpdateTransform(const FMatrix & NewTransform)
```

AST · строки 93–117

```
96 Записывает в PlanarReflectionOrigin значение NewTransform.TransformPosition(FVector::ZeroVector)
97 Записывает в ReflectionPlane значение FPlane(PlanarReflectionOrigin, NewTransform.TransformVector(FVector(0, 0, 1)))
100 Объявляет — const float MeshExtent = 2000.0f;
101 Объявляет — FVector LocalExtent(MeshExtent, MeshExtent, DistanceFromPlaneFadeEnd);
102 Объявляет — FBox LocalBounds(-LocalExtent, LocalExtent);
103 Записывает в WorldBounds значение LocalBounds.TransformBy(NewTransform)
105 Объявляет — const FVector XAxis = NewTransform.TransformVector(FVector(1, 0, 0));
106 Объявляет — const FVector::FReal XAxisLength = XAxis.Size();
107 Записывает в PlanarReflectionXAxis значение FVector4(XAxis / FMath::Max(XAxisLength, UE_DELTA), XAxisLength * MeshExtent)
109 Объявляет — const FVector YAxis = NewTransform.TransformVector(FVector(0, 1, 0));
110 Объявляет — const FVector::FReal YAxisLength = YAxis.Size();
111 Записывает в PlanarReflectionYAxis значение FVector4(YAxis / FMath::Max(YAxisLength, UE_DELTA), YAxisLength * MeshExtent)
113 Объявляет — const FMirrorMatrix MirrorMatrix(ReflectionPlane);
115 Объявляет — const FMatrix InverseTransposeMirrorMatrix4x4 = MirrorMatrix.TransposeAdjoint();
116 Вызывает InverseTransposeMirrorMatrix.SetMatrix(InverseTransposeMirrorMatrix4x4)
```

<a id="sym-1382263"></a>

## FPlanarReflectionSceneProxy::ApplyWorldOffset

Source/Runtime/Engine/Public/PlanarReflectionSceneProxy.h, строка 119 · function

```
void FPlanarReflectionSceneProxy::ApplyWorldOffset(const FVector & InOffset)
```

AST · строки 119–124

```
121 Записывает в WorldBounds значение WorldBounds.ShiftBy(InOffset)
122 Обновляет PlanarReflectionOrigin операцией += с InOffset
123 Записывает в ReflectionPlane значение FPlane(PlanarReflectionOrigin, ReflectionPlane /*Normal*/)
```

<a id="sym-1382264"></a>

## IPlatformFeaturesModule::Get

Source/Runtime/Engine/Public/PlatformFeatures.h, строка 20 · function

```
IPlatformFeaturesModule & IPlatformFeaturesModule::Get()
```

Границы Ctags · строки 20–39

```
22 Объявляет — static IPlatformFeaturesModule* StaticModule = NULL;
24 Если (!StaticModule)
26   Объявляет — const TCHAR* PlatformModuleName = FPlatformMisc::GetPlatformFeaturesModuleName();
27   Если (PlatformModuleName)
29     Записывает в StaticModule значение &FModuleManager::LoadModuleChecked<IPlatformFeaturesModule>(PlatformModuleName)
31   Иначе
34     Записывает в StaticModule значение new IPlatformFeaturesModule
38 Возвращает *StaticModule
```

<a id="sym-1382265"></a>

## IPlatformFeaturesModule::GetSaveGameSystem

Source/Runtime/Engine/Public/PlatformFeatures.h, строка 41 · prototype

```
class:ISaveGameSystem * IPlatformFeaturesModule::GetSaveGameSystem()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346246)

<a id="sym-1382266"></a>

## IPlatformFeaturesModule::GetStreamingSystem

Source/Runtime/Engine/Public/PlatformFeatures.h, строка 43 · prototype

```
class:IDVRStreamingSystem * IPlatformFeaturesModule::GetStreamingSystem()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346247)

<a id="sym-1382267"></a>

## IPlatformFeaturesModule::GetUniqueAppId

Source/Runtime/Engine/Public/PlatformFeatures.h, строка 45 · prototype

```
FString IPlatformFeaturesModule::GetUniqueAppId()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346248)

<a id="sym-1382268"></a>

## IPlatformFeaturesModule::GetVideoRecordingSystem

Source/Runtime/Engine/Public/PlatformFeatures.h, строка 47 · prototype

```
IVideoRecordingSystem * IPlatformFeaturesModule::GetVideoRecordingSystem()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346249)

<a id="sym-1382269"></a>

## IPlatformFeaturesModule::SetScreenshotEnableState

Source/Runtime/Engine/Public/PlatformFeatures.h, строка 49 · prototype

```
void IPlatformFeaturesModule::SetScreenshotEnableState(bool bEnabled)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346250)

<a id="sym-1382270"></a>

## UPluginBlueprintLibrary::GetAdditionalPluginSearchPaths

Source/Runtime/Engine/Public/PluginBlueprintLibrary.h, строка 31 · prototype

```
TArray<FString> UPluginBlueprintLibrary::GetAdditionalPluginSearchPaths()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346814)

Комментарий исходника

```
Get the list of extra directories that are recursively searched for
plugins (aside from the engine and project plugin directories).

@return The additional filesystem plugin search paths.
```

<a id="sym-1382271"></a>

## UPluginBlueprintLibrary::GetAdditionalProjectPluginSearchPaths

Source/Runtime/Engine/Public/PluginBlueprintLibrary.h, строка 40 · prototype

```
const TArray<FString> & UPluginBlueprintLibrary::GetAdditionalProjectPluginSearchPaths()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346815)

Комментарий исходника

```
Get the list of extra directories added by the project that are
recursively searched for plugins.

@return The additional project filesystem plugin search paths.
```

<a id="sym-1382272"></a>

## UPluginBlueprintLibrary::GetEnabledPluginNames

Source/Runtime/Engine/Public/PluginBlueprintLibrary.h, строка 48 · prototype

```
TArray<FString> UPluginBlueprintLibrary::GetEnabledPluginNames()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346816)

Комментарий исходника

```
Get the names of all enabled plugins.

@return The names of all enabled plugins.
```

<a id="sym-1382273"></a>

## UPluginBlueprintLibrary::GetPluginNameForObjectPath

Source/Runtime/Engine/Public/PluginBlueprintLibrary.h, строка 60 · prototype

```
bool UPluginBlueprintLibrary::GetPluginNameForObjectPath(const FSoftObjectPath & ObjectPath,FString & OutPluginName)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346817)

Комментарий исходника

```
Get the name of the plugin containing an object.

@param ObjectPath - Path to the object
@param OutPluginName - Name of the plugin containing the object, if found

@return true if the object is contained within a plugin and the plugin
        name was stored in OutPluginName, or false otherwise
```

<a id="sym-1382274"></a>

## UPluginBlueprintLibrary::GetPluginDescriptorFilePath

Source/Runtime/Engine/Public/PluginBlueprintLibrary.h, строка 74 · prototype

```
bool UPluginBlueprintLibrary::GetPluginDescriptorFilePath(const FString & PluginName,FString & OutFilePath)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346818)

Комментарий исходника

```
Get the filesystem path to a plugin's descriptor.

@param PluginName - Name of the plugin
@param OutFilePath - Filesystem path to the plugin's descriptor, if found

@return true if the named plugin was found and the plugin descriptor
        filesystem path was stored in OutFilePath, or false otherwise
```

<a id="sym-1382275"></a>

## UPluginBlueprintLibrary::GetPluginBaseDir

Source/Runtime/Engine/Public/PluginBlueprintLibrary.h, строка 88 · prototype

```
bool UPluginBlueprintLibrary::GetPluginBaseDir(const FString & PluginName,FString & OutBaseDir)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346819)

Комментарий исходника

```
Get the filesystem path to a plugin's base directory.

@param PluginName - Name of the plugin
@param OutBaseDir - Filesystem path to the plugin's base directory, if found

@return true if the named plugin was found and the plugin base directory
        filesystem path was stored in OutBaseDir, or false otherwise
```

<a id="sym-1382276"></a>

## UPluginBlueprintLibrary::GetPluginContentDir

Source/Runtime/Engine/Public/PluginBlueprintLibrary.h, строка 102 · prototype

```
bool UPluginBlueprintLibrary::GetPluginContentDir(const FString & PluginName,FString & OutContentDir)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346820)

Комментарий исходника

```
Get the filesystem path to a plugin's content directory.

@param PluginName - Name of the plugin
@param OutContentDir - Filesystem path to the plugin's content directory, if found

@return true if the named plugin was found and the plugin content
        directory filesystem path was stored in OutContentDir, or false otherwise
```

<a id="sym-1382277"></a>

## UPluginBlueprintLibrary::GetPluginMountedAssetPath

Source/Runtime/Engine/Public/PluginBlueprintLibrary.h, строка 116 · prototype

```
bool UPluginBlueprintLibrary::GetPluginMountedAssetPath(const FString & PluginName,FString & OutAssetPath)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346821)

Комментарий исходника

```
Get the virtual root path for assets in a plugin.

@param PluginName - Name of the plugin
@param OutAssetPath - Virtual root path for the plugin's assets, if found

@return true if the named plugin was found and the plugin's virtual
        root path was stored in OutAssetPath, or false otherwise
```

<a id="sym-1382278"></a>

## UPluginBlueprintLibrary::GetPluginVersion

Source/Runtime/Engine/Public/PluginBlueprintLibrary.h, строка 130 · prototype

```
bool UPluginBlueprintLibrary::GetPluginVersion(const FString & PluginName,int32 & OutVersion)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346822)

Комментарий исходника

```
Get the version number of a plugin.

@param PluginName - Name of the plugin
@param OutVersion - Version number of the plugin, if found

@return true if the named plugin was found and the plugin's version
        number was stored in OutVersion, or false otherwise
```

<a id="sym-1382279"></a>

## UPluginBlueprintLibrary::GetPluginVersionName

Source/Runtime/Engine/Public/PluginBlueprintLibrary.h, строка 142 · prototype

```
bool UPluginBlueprintLibrary::GetPluginVersionName(const FString & PluginName,FString & OutVersionName)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346823)

Комментарий исходника

```
Get the version name of a plugin.

@param PluginName - Name of the plugin
@param OutVersionName - Version name of the plugin, if found

@return true if the named plugin was found and the plugin's version
        name was stored in OutVersionName, or false otherwise
```

<a id="sym-1382280"></a>

## UPluginBlueprintLibrary::GetPluginDescription

Source/Runtime/Engine/Public/PluginBlueprintLibrary.h, строка 156 · prototype

```
bool UPluginBlueprintLibrary::GetPluginDescription(const FString & PluginName,FString & OutDescription)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346824)

Комментарий исходника

```
Get the description of a plugin.

@param PluginName - Name of the plugin
@param OutDescription - Description of the plugin, if found

@return true if the named plugin was found and the plugin's description
        was stored in OutDescription, or false otherwise
```

<a id="sym-1382281"></a>

## UPluginBlueprintLibrary::GetPluginEditorCustomVirtualPath

Source/Runtime/Engine/Public/PluginBlueprintLibrary.h, строка 170 · prototype

```
bool UPluginBlueprintLibrary::GetPluginEditorCustomVirtualPath(const FString & PluginName,FString & OutVirtualPath)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346825)

Комментарий исходника

```
Get the editor custom virtual path of a plugin.

@param PluginName - Name of the plugin
@param OutVirtualPath - Editor custom virtual path of the plugin, if found

@return true if the named plugin was found and the plugin's editor
        custom virtual path was stored in OutVirtualPath, or false otherwise
```

<a id="sym-1382282"></a>

## UPluginBlueprintLibrary::IsPluginMounted

Source/Runtime/Engine/Public/PluginBlueprintLibrary.h, строка 182 · prototype

```
bool UPluginBlueprintLibrary::IsPluginMounted(const FString & PluginName)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346826)

Комментарий исходника

```
Determine whether a plugin is mounted.

@param PluginName - Name of the plugin

@return true if the named plugin is mounted, or false otherwise
```

<a id="sym-1382283"></a>

## FPointLightSceneProxy::FPointLightSceneProxy

Source/Runtime/Engine/Public/PointLightSceneProxy.h, строка 34 · prototype

```
FPointLightSceneProxy::FPointLightSceneProxy(const UPointLightComponent * Component)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346827)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1382284"></a>

## FPointLightSceneProxy::FPointLightSceneProxy

Source/Runtime/Engine/Public/PointLightSceneProxy.h, строка 35 · prototype

```
FPointLightSceneProxy::FPointLightSceneProxy(const FPointLightSceneProxyDesc & LightDesc)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346828)

<a id="sym-1382285"></a>

## FPointLightSceneProxy::GetSourceRadius

Source/Runtime/Engine/Public/PointLightSceneProxy.h, строка 38 · prototype

```
float FPointLightSceneProxy::GetSourceRadius() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346829)

Комментарий исходника

```
~Begin FLightSceneProxy Interface
```

<a id="sym-1382286"></a>

## FPointLightSceneProxy::IsInverseSquared

Source/Runtime/Engine/Public/PointLightSceneProxy.h, строка 39 · prototype

```
bool FPointLightSceneProxy::IsInverseSquared() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346830)

<a id="sym-1382287"></a>

## FPointLightSceneProxy::GetLightShaderParameters

Source/Runtime/Engine/Public/PointLightSceneProxy.h, строка 40 · prototype

```
void FPointLightSceneProxy::GetLightShaderParameters(FLightRenderParameters & LightParameters,uint32 Flags=0) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346831)

<a id="sym-1382288"></a>

## FPointLightSceneProxy::GetWholeSceneProjectedShadowInitializer

Source/Runtime/Engine/Public/PointLightSceneProxy.h, строка 41 · prototype

```
bool FPointLightSceneProxy::GetWholeSceneProjectedShadowInitializer(const FSceneViewFamily & ViewFamily,TArray<FWholeSceneProjectedShadowInitializer,TInlineAllocator<6>> & OutInitializers) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346832)

<a id="sym-1382289"></a>

## FPointLightSceneProxy::GetPerObjectProjectedShadowProjectionPoint

Source/Runtime/Engine/Public/PointLightSceneProxy.h, строка 45 · prototype

```
FVector FPointLightSceneProxy::GetPerObjectProjectedShadowProjectionPoint(const FBoxSphereBounds & SubjectBounds) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346833)

Комментарий исходника

```
~Begin FLocalLightSceneProxy Interface
```

<a id="sym-1382290"></a>

## FPointLightSceneProxyDesc::FPointLightSceneProxyDesc

Source/Runtime/Engine/Public/PointLightSceneProxyDesc.h, строка 11 · prototype

```
FPointLightSceneProxyDesc::FPointLightSceneProxyDesc()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1382291"></a>

## FPointLightSceneProxyDesc::~FPointLightSceneProxyDesc

Source/Runtime/Engine/Public/PointLightSceneProxyDesc.h, строка 12 · prototype

```
FPointLightSceneProxyDesc::~FPointLightSceneProxyDesc()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1382292"></a>

## FPointLightSceneProxyDesc::Serialize

Source/Runtime/Engine/Public/PointLightSceneProxyDesc.h, строка 13 · prototype

```
void FPointLightSceneProxyDesc::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346834)

<a id="sym-1382293"></a>

## TVolumeLightingSample::TVolumeLightingSample

Source/Runtime/Engine/Public/PrecomputedLightVolume.h, строка 41 · function

```
TVolumeLightingSample::TVolumeLightingSample()
```

AST · строки 41–47

```
41 Инициализирует — : Position(FVector(0, 0, 0)), Radius(0), PackedSkyBentNormal(FColor(127, 127, 255)), DirectionalLightShadowing(1)
46 Пустое тело функции.
```

<a id="sym-1382294"></a>

## TVolumeLightingSample::TVolumeLightingSample

Source/Runtime/Engine/Public/PrecomputedLightVolume.h, строка 49 · prototype

```
TVolumeLightingSample::TVolumeLightingSample(const TVolumeLightingSample<2> & Other)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1347.md#sym-1346908) · [вариант 2](symbols-1347.md#sym-1346909)

<a id="sym-1382295"></a>

## TVolumeLightingSample::TVolumeLightingSample

Source/Runtime/Engine/Public/PrecomputedLightVolume.h, строка 50 · prototype

```
TVolumeLightingSample::TVolumeLightingSample(const TVolumeLightingSample<3> & Other)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1347.md#sym-1346910) · [вариант 2](symbols-1347.md#sym-1346911)

<a id="sym-1382296"></a>

## TVolumeLightingSample::SetPackedSkyBentNormal

Source/Runtime/Engine/Public/PrecomputedLightVolume.h, строка 52 · function

```
void TVolumeLightingSample::SetPackedSkyBentNormal(FVector InSkyBentNormal)
```

AST · строки 52–55

```
54 Записывает в PackedSkyBentNormal значение FColor(FMath::TruncToInt((InSkyBentNormal.X * .5f + .5f) * 255.0f), FMath::TruncToInt((InSkyBentNormal.Y * .5f + .5f) * 255.0f), FMath::TruncToInt((InSkyBentNormal.Z * .5f + .5f) * 255.0f))
```

<a id="sym-1382297"></a>

## TVolumeLightingSample::GetSkyBentNormalUnpacked

Source/Runtime/Engine/Public/PrecomputedLightVolume.h, строка 57 · function

```
FVector TVolumeLightingSample::GetSkyBentNormalUnpacked() const
```

Возвращает результат FVector с аргументами PackedSkyBentNormal.R / 255.0f * 2.0f - 1.0f, PackedSkyBentNormal.G / 255.0f * 2.0f - 1.0f, PackedSkyBentNormal.B / 255.0f * 2.0f - 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает FVector(PackedSkyBentNormal.R / 255.0f * 2.0f - 1.0f, PackedSkyBentNormal.G / 255.0f * 2.0f - 1.0f, PackedSkyBentNormal.B / 255.0f * 2.0f - 1.0f)
```

<a id="sym-1382298"></a>

## FLightVolumeOctreeSemantics::GetBoundingBox

Source/Runtime/Engine/Public/PrecomputedLightVolume.h, строка 76 · function

```
const float * FLightVolumeOctreeSemantics::GetBoundingBox(const FVolumeLightingSample & Sample)
```

AST · строки 76–82

```
78 Вызывает FPlatformMisc::Prefetch( &Sample, PLATFORM_CACHE_LINE_SIZE )
80 Операция — static_assert(STRUCT_OFFSET(FVolumeLightingSample, Position) + 3 * sizeof(float) == STRUCT_OFFSET(FVolumeLightingSample, Radius), "FVolumeLightingSample radius must follow position.");
81 Возвращает &Sample.Position.X
```

<a id="sym-1382299"></a>

## FLightVolumeOctreeSemantics::SetElementId

Source/Runtime/Engine/Public/PrecomputedLightVolume.h, строка 84 · function

```
void FLightVolumeOctreeSemantics::SetElementId(const FVolumeLightingSample & Element,FOctreeElementId2 Id)
```

AST · строки 84–86

```
85 Пустое тело функции.
```

<a id="sym-1382300"></a>

## FLightVolumeOctreeSemantics::ApplyOffset

Source/Runtime/Engine/Public/PrecomputedLightVolume.h, строка 88 · function

```
void FLightVolumeOctreeSemantics::ApplyOffset(FVolumeLightingSample & Element,FVector Offset)
```

AST · строки 88–91

```
90 Обновляет Element.Position операцией += с FVector3f(Offset)
```

<a id="sym-1382301"></a>

## FPrecomputedLightVolumeData::FPrecomputedLightVolumeData

Source/Runtime/Engine/Public/PrecomputedLightVolume.h, строка 101 · prototype

```
FPrecomputedLightVolumeData::FPrecomputedLightVolumeData()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346914)

<a id="sym-1382302"></a>

## FPrecomputedLightVolumeData::~FPrecomputedLightVolumeData

Source/Runtime/Engine/Public/PrecomputedLightVolume.h, строка 102 · prototype

```
FPrecomputedLightVolumeData::~FPrecomputedLightVolumeData()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346915)

<a id="sym-1382303"></a>

## FPrecomputedLightVolumeData::Initialize

Source/Runtime/Engine/Public/PrecomputedLightVolume.h, строка 108 · prototype

```
void FPrecomputedLightVolumeData::Initialize(const FBox & NewBounds)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346921)

Комментарий исходника

```
Frees any previous samples, prepares the volume to have new samples added.
```

<a id="sym-1382304"></a>

## FPrecomputedLightVolumeData::AddHighQualityLightingSample

Source/Runtime/Engine/Public/PrecomputedLightVolume.h, строка 111 · prototype

```
void FPrecomputedLightVolumeData::AddHighQualityLightingSample(const FVolumeLightingSample & NewHighQualitySample)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346922)

Комментарий исходника

```
Adds a high quality lighting sample.
```

<a id="sym-1382305"></a>

## FPrecomputedLightVolumeData::AddLowQualityLightingSample

Source/Runtime/Engine/Public/PrecomputedLightVolume.h, строка 114 · prototype

```
void FPrecomputedLightVolumeData::AddLowQualityLightingSample(const FVolumeLightingSample & NewLowQualitySample)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346923)

Комментарий исходника

```
Adds a low quality lighting sample.
```

<a id="sym-1382306"></a>

## FPrecomputedLightVolumeData::FinalizeSamples

Source/Runtime/Engine/Public/PrecomputedLightVolume.h, строка 117 · prototype

```
void FPrecomputedLightVolumeData::FinalizeSamples()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346924)

Комментарий исходника

```
Shrinks the octree and updates memory stats.
```

<a id="sym-1382307"></a>

## FPrecomputedLightVolumeData::InvalidateLightingCache

Source/Runtime/Engine/Public/PrecomputedLightVolume.h, строка 120 · prototype

```
void FPrecomputedLightVolumeData::InvalidateLightingCache()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346925)

Комментарий исходника

```
Invalidates anything produced by the last lighting build.
```

<a id="sym-1382308"></a>

## FPrecomputedLightVolumeData::GetAllocatedBytes

Source/Runtime/Engine/Public/PrecomputedLightVolume.h, строка 122 · prototype

```
SIZE_T FPrecomputedLightVolumeData::GetAllocatedBytes() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346926)

<a id="sym-1382309"></a>

## FPrecomputedLightVolumeData::IsInitialized

Source/Runtime/Engine/Public/PrecomputedLightVolume.h, строка 124 · function

```
bool FPrecomputedLightVolumeData::IsInitialized() const
```

AST · строки 124–127

```
126 Возвращает bInitialized
```

<a id="sym-1382310"></a>

## FPrecomputedLightVolumeData::GetBounds

Source/Runtime/Engine/Public/PrecomputedLightVolume.h, строка 129 · function

```
FBox & FPrecomputedLightVolumeData::GetBounds()
```

Границы Ctags · строки 129–132

```
131 Возвращает Bounds
```

<a id="sym-1382311"></a>

## FPrecomputedLightVolume::FPrecomputedLightVolume

Source/Runtime/Engine/Public/PrecomputedLightVolume.h, строка 154 · prototype

```
FPrecomputedLightVolume::FPrecomputedLightVolume()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346927)

<a id="sym-1382312"></a>

## FPrecomputedLightVolume::~FPrecomputedLightVolume

Source/Runtime/Engine/Public/PrecomputedLightVolume.h, строка 155 · prototype

```
FPrecomputedLightVolume::~FPrecomputedLightVolume()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346928)

<a id="sym-1382313"></a>

## FPrecomputedLightVolume::AddToScene

Source/Runtime/Engine/Public/PrecomputedLightVolume.h, строка 157 · prototype

```
void FPrecomputedLightVolume::AddToScene(class FSceneInterface * Scene,class UMapBuildDataRegistry * Registry,FGuid LevelBuildDataId)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346929)

<a id="sym-1382314"></a>

## FPrecomputedLightVolume::RemoveFromScene

Source/Runtime/Engine/Public/PrecomputedLightVolume.h, строка 159 · prototype

```
void FPrecomputedLightVolume::RemoveFromScene(FSceneInterface * Scene)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346931)

<a id="sym-1382315"></a>

## FPrecomputedLightVolume::SetData

Source/Runtime/Engine/Public/PrecomputedLightVolume.h, строка 161 · prototype

```
void FPrecomputedLightVolume::SetData(const FPrecomputedLightVolumeData * NewData,FSceneInterface * Scene)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346932)

<a id="sym-1382316"></a>

## FPrecomputedLightVolume::InterpolateIncidentRadiancePoint

Source/Runtime/Engine/Public/PrecomputedLightVolume.h, строка 164 · prototype

```
void FPrecomputedLightVolume::InterpolateIncidentRadiancePoint(const FVector & Position,float & AccumulatedWeight,float & AccumulatedDirectionalLightShadowing,FSHVectorRGB3 & AccumulatedIncidentRadiance,FVector & SkyBentNormal) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346933)

Комментарий исходника

```
Interpolates incident radiance to Position.
```

<a id="sym-1382317"></a>

## FPrecomputedLightVolume::InterpolateIncidentRadianceBlock

Source/Runtime/Engine/Public/PrecomputedLightVolume.h, строка 172 · prototype

```
void FPrecomputedLightVolume::InterpolateIncidentRadianceBlock(const FBoxCenterAndExtent & BoundingBox,const FIntVector & QueryCellDimensions,const FIntVector & DestCellDimensions,const FIntVector & DestCellPosition,TArray<float> & AccumulatedWeights,TArray<FSHVectorRGB2> & AccumulatedIncidentRadiance) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346935)

Комментарий исходника

```
Interpolates incident radiance to Position.
```

<a id="sym-1382318"></a>

## FPrecomputedLightVolume::DebugDrawSamples

Source/Runtime/Engine/Public/PrecomputedLightVolume.h, строка 180 · prototype

```
void FPrecomputedLightVolume::DebugDrawSamples(class FPrimitiveDrawInterface * PDI,bool bDrawDirectionalShadowing) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346937)

<a id="sym-1382319"></a>

## FPrecomputedLightVolume::IntersectBounds

Source/Runtime/Engine/Public/PrecomputedLightVolume.h, строка 182 · prototype

```
bool FPrecomputedLightVolume::IntersectBounds(const FBoxSphereBounds & InBounds) const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346939)

<a id="sym-1382320"></a>

## FPrecomputedLightVolume::GetAllocatedBytes

Source/Runtime/Engine/Public/PrecomputedLightVolume.h, строка 184 · prototype

```
SIZE_T FPrecomputedLightVolume::GetAllocatedBytes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1382321"></a>

## FPrecomputedLightVolume::IsAddedToScene

Source/Runtime/Engine/Public/PrecomputedLightVolume.h, строка 186 · function

```
bool FPrecomputedLightVolume::IsAddedToScene() const
```

AST · строки 186–189

```
188 Возвращает bAddedToScene
```

<a id="sym-1382322"></a>

## FPrecomputedLightVolume::GetNodeLevelExtent

Source/Runtime/Engine/Public/PrecomputedLightVolume.h, строка 191 · function

```
double FPrecomputedLightVolume::GetNodeLevelExtent(int32 Level) const
```

Возвращает результат OctreeForRendering->GetNodeLevelExtent с аргументами Level. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–194

```
193 Возвращает OctreeForRendering->GetNodeLevelExtent(Level)
```

<a id="sym-1382323"></a>

## FPrecomputedLightVolume::ApplyWorldOffset

Source/Runtime/Engine/Public/PrecomputedLightVolume.h, строка 196 · prototype

```
void FPrecomputedLightVolume::ApplyWorldOffset(const FVector & InOffset)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346940)

<a id="sym-1382324"></a>

## FPrecomputedLightVolume::IsUsingHighQualityLightMap

Source/Runtime/Engine/Public/PrecomputedLightVolume.h, строка 199 · function

```
bool FPrecomputedLightVolume::IsUsingHighQualityLightMap() const
```

AST · строки 199–202

```
201 Возвращает OctreeForRendering == &Data->HighQualityLightmapOctree
```

<a id="sym-1382325"></a>

## FVolumetricLightmapDataLayer::FVolumetricLightmapDataLayer

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 28 · function

```
FVolumetricLightmapDataLayer::FVolumetricLightmapDataLayer()
```

AST · строки 28–32

```
28 Инициализирует — : DataSize(0), Format(PF_Unknown), bNeedsCPUAccess(false)
32 Пустое тело функции.
```

<a id="sym-1382326"></a>

## FVolumetricLightmapDataLayer::GetResourceBulkData

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 36 · function

```
const void * FVolumetricLightmapDataLayer::GetResourceBulkData() const
```

Возвращает результат Data.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает Data.GetData()
```

<a id="sym-1382327"></a>

## FVolumetricLightmapDataLayer::GetResourceBulkDataSize

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 41 · function

```
uint32 FVolumetricLightmapDataLayer::GetResourceBulkDataSize() const
```

AST · строки 41–44

```
43 Возвращает Data.Num() * Data.GetTypeSize()
```

<a id="sym-1382328"></a>

## FVolumetricLightmapDataLayer::Discard

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 46 · function

```
void FVolumetricLightmapDataLayer::Discard()
```

AST · строки 46–52

```
48 Если (!bNeedsCPUAccess)
50   Вызывает Data.Empty()
```

<a id="sym-1382329"></a>

## FVolumetricLightmapDataLayer::Resize

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 54 · function

```
void FVolumetricLightmapDataLayer::Resize(int32 NewSize)
```

AST · строки 54–59

```
56 Вызывает Data.Empty(NewSize)
57 Вызывает Data.AddZeroed(NewSize)
58 Записывает в DataSize значение NewSize
```

<a id="sym-1382330"></a>

## FVolumetricLightmapDataLayer::CreateTexture

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 61 · prototype

```
void FVolumetricLightmapDataLayer::CreateTexture(FRHICommandListBase & RHICmdList,FIntVector Dimensions)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346943)

<a id="sym-1382331"></a>

## FVolumetricLightmapDataLayer::CreateTargetTexture

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 62 · prototype

```
void FVolumetricLightmapDataLayer::CreateTargetTexture(FRHICommandListBase & RHICmdList,FIntVector Dimensions)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346944)

<a id="sym-1382332"></a>

## FVolumetricLightmapDataLayer::CreateUAV

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 63 · prototype

```
void FVolumetricLightmapDataLayer::CreateUAV(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346947)

<a id="sym-1382333"></a>

## FVolumetricLightmapDataLayer::CreateTexture

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 66 · prototype

```
void FVolumetricLightmapDataLayer::CreateTexture(FIntVector Dimensions)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346945)

<a id="sym-1382334"></a>

## FVolumetricLightmapDataLayer::CreateTargetTexture

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 68 · prototype

```
void FVolumetricLightmapDataLayer::CreateTargetTexture(FIntVector Dimensions)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346946)

<a id="sym-1382335"></a>

## FVolumetricLightmapBrickData::GetMinimumVoxelSize

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 92 · prototype

```
int32 FVolumetricLightmapBrickData::GetMinimumVoxelSize() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346952)

<a id="sym-1382336"></a>

## FVolumetricLightmapBrickData::ReleaseRHI

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 94 · function

```
void FVolumetricLightmapBrickData::ReleaseRHI()
```

AST · строки 94–115

```
96 Вызывает AmbientVector.Texture.SafeRelease()
98 Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(SHCoefficients); i++)
100   Вызывает SHCoefficients[i].Texture.SafeRelease()
103 Вызывает SkyBentNormal.Texture.SafeRelease()
104 Вызывает DirectionalLightShadowing.Texture.SafeRelease()
106 Вызывает AmbientVector.UAV.SafeRelease()
108 Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(SHCoefficients); i++)
110   Вызывает SHCoefficients[i].UAV.SafeRelease()
113 Вызывает SkyBentNormal.UAV.SafeRelease()
114 Вызывает DirectionalLightShadowing.UAV.SafeRelease()
```

<a id="sym-1382337"></a>

## FVolumetricLightmapBrickData::GetAllocatedBytes

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 117 · function

```
SIZE_T FVolumetricLightmapBrickData::GetAllocatedBytes() const
```

AST · строки 117–127

```
119 Объявляет — SIZE_T NumBytes = AmbientVector.DataSize + SkyBentNormal.DataSize + DirectionalLightShadowing.DataSize;
121 Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(SHCoefficients); i++)
123   Обновляет NumBytes операцией += с SHCoefficients[i].DataSize
126 Возвращает NumBytes
```

<a id="sym-1382338"></a>

## FVolumetricLightmapBrickData::SetNeedsCPUAccess

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 129 · function

```
void FVolumetricLightmapBrickData::SetNeedsCPUAccess(bool InAccess)
```

AST · строки 129–140

```
131 Записывает в AmbientVector.bNeedsCPUAccess значение InAccess
133 Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(SHCoefficients); i++)
135   Записывает в SHCoefficients[i].bNeedsCPUAccess значение InAccess
138 Записывает в SkyBentNormal.bNeedsCPUAccess значение InAccess
139 Записывает в DirectionalLightShadowing.bNeedsCPUAccess значение InAccess
```

<a id="sym-1382339"></a>

## FPrecomputedVolumetricLightmapData::FPrecomputedVolumetricLightmapData

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 151 · prototype

```
FPrecomputedVolumetricLightmapData::FPrecomputedVolumetricLightmapData()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346953)

<a id="sym-1382340"></a>

## FPrecomputedVolumetricLightmapData::~FPrecomputedVolumetricLightmapData

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 152 · prototype

```
FPrecomputedVolumetricLightmapData::~FPrecomputedVolumetricLightmapData()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346954)

<a id="sym-1382341"></a>

## FPrecomputedVolumetricLightmapData::InitializeOnImport

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 157 · prototype

```
void FPrecomputedVolumetricLightmapData::InitializeOnImport(const FBox & NewBounds,int32 InBrickSize)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346955)

<a id="sym-1382342"></a>

## FPrecomputedVolumetricLightmapData::FinalizeImport

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 158 · prototype

```
void FPrecomputedVolumetricLightmapData::FinalizeImport()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346956)

<a id="sym-1382343"></a>

## FPrecomputedVolumetricLightmapData::InitRHI

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 160 · prototype

```
void FPrecomputedVolumetricLightmapData::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346957)

<a id="sym-1382344"></a>

## FPrecomputedVolumetricLightmapData::ReleaseRHI

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 161 · prototype

```
void FPrecomputedVolumetricLightmapData::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346960)

<a id="sym-1382345"></a>

## FPrecomputedVolumetricLightmapData::InitRHIForSubLevelResources

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 163 · prototype

```
void FPrecomputedVolumetricLightmapData::InitRHIForSubLevelResources(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346958)

<a id="sym-1382346"></a>

## FPrecomputedVolumetricLightmapData::InitRHIForSubLevelResources

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 165 · prototype

```
void FPrecomputedVolumetricLightmapData::InitRHIForSubLevelResources()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346959)

<a id="sym-1382347"></a>

## FPrecomputedVolumetricLightmapData::ReleaseRHIForSubLevelResources

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 166 · prototype

```
void FPrecomputedVolumetricLightmapData::ReleaseRHIForSubLevelResources()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346961)

<a id="sym-1382348"></a>

## FPrecomputedVolumetricLightmapData::HandleDataMovementInAtlas

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 169 · function

```
void FPrecomputedVolumetricLightmapData::HandleDataMovementInAtlas(int32 OldOffset,int32 NewOffset)
```

AST · строки 169–172

```
171 Вызывает HandleDataMovementInAtlas(FRHICommandListImmediate::Get(), OldOffset, NewOffset)
```

<a id="sym-1382349"></a>

## FPrecomputedVolumetricLightmapData::HandleDataMovementInAtlas

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 174 · prototype

```
void FPrecomputedVolumetricLightmapData::HandleDataMovementInAtlas(FRHIComputeCommandList & RHICmdList,int32 OldOffset,int32 NewOffset)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346962)

<a id="sym-1382350"></a>

## FPrecomputedVolumetricLightmapData::AddToSceneData

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 176 · prototype

```
void FPrecomputedVolumetricLightmapData::AddToSceneData(FRHICommandListImmediate & RHICmdList,FPrecomputedVolumetricLightmapData * SceneData)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346964)

<a id="sym-1382351"></a>

## FPrecomputedVolumetricLightmapData::AddToSceneData

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 179 · function

```
void FPrecomputedVolumetricLightmapData::AddToSceneData(FPrecomputedVolumetricLightmapData * SceneData)
```

AST · строки 179–182

```
181 Вызывает AddToSceneData(FRHICommandListImmediate::Get(), SceneData)
```

<a id="sym-1382352"></a>

## FPrecomputedVolumetricLightmapData::RemoveFromSceneData

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 184 · prototype

```
void FPrecomputedVolumetricLightmapData::RemoveFromSceneData(FRHICommandListImmediate & RHICmdList,FPrecomputedVolumetricLightmapData * SceneData,int32 PersistentLevelBrickDataBaseOffset)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346965)

<a id="sym-1382353"></a>

## FPrecomputedVolumetricLightmapData::RemoveFromSceneData

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 187 · function

```
void FPrecomputedVolumetricLightmapData::RemoveFromSceneData(FPrecomputedVolumetricLightmapData * SceneData,int32 PersistentLevelBrickDataBaseOffset)
```

AST · строки 187–190

```
189 Вызывает RemoveFromSceneData(FRHICommandListImmediate::Get(), SceneData, PersistentLevelBrickDataBaseOffset)
```

<a id="sym-1382354"></a>

## FPrecomputedVolumetricLightmapData::GetAllocatedBytes

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 192 · prototype

```
SIZE_T FPrecomputedVolumetricLightmapData::GetAllocatedBytes() const
```

[Разбор связанной реализации](symbols-1347.md#sym-1346966)

<a id="sym-1382355"></a>

## FPrecomputedVolumetricLightmapData::GetBounds

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 194 · function

```
const FBox & FPrecomputedVolumetricLightmapData::GetBounds() const
```

Границы Ctags · строки 194–197

```
196 Возвращает Bounds
```

<a id="sym-1382356"></a>

## FPrecomputedVolumetricLightmap::FPrecomputedVolumetricLightmap

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 246 · prototype

```
FPrecomputedVolumetricLightmap::FPrecomputedVolumetricLightmap()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346967)

<a id="sym-1382357"></a>

## FPrecomputedVolumetricLightmap::~FPrecomputedVolumetricLightmap

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 247 · prototype

```
FPrecomputedVolumetricLightmap::~FPrecomputedVolumetricLightmap()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346968)

<a id="sym-1382358"></a>

## FPrecomputedVolumetricLightmap::AddToScene

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 249 · prototype

```
void FPrecomputedVolumetricLightmap::AddToScene(class FSceneInterface * Scene,class UMapBuildDataRegistry * Registry,FGuid LevelBuildDataId,bool bIsPersistentLevel)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346969)

<a id="sym-1382359"></a>

## FPrecomputedVolumetricLightmap::AddToScene

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 250 · prototype

```
void FPrecomputedVolumetricLightmap::AddToScene(class FSceneInterface * Scene,class UMapBuildDataRegistry * Registry,FPrecomputedVolumetricLightmapData * NewData,bool bIsPersistentLevel)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346970)

<a id="sym-1382360"></a>

## FPrecomputedVolumetricLightmap::RemoveFromScene

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 252 · prototype

```
void FPrecomputedVolumetricLightmap::RemoveFromScene(FSceneInterface * Scene)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346972)

<a id="sym-1382361"></a>

## FPrecomputedVolumetricLightmap::SetData

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 254 · prototype

```
void FPrecomputedVolumetricLightmap::SetData(FRHICommandListBase & RHICmdList,FPrecomputedVolumetricLightmapData * NewData,FSceneInterface * Scene)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346973)

<a id="sym-1382362"></a>

## FPrecomputedVolumetricLightmap::IsAddedToScene

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 256 · function

```
bool FPrecomputedVolumetricLightmap::IsAddedToScene() const
```

AST · строки 256–259

```
258 Возвращает bAddedToScene
```

<a id="sym-1382363"></a>

## FPrecomputedVolumetricLightmap::ApplyWorldOffset

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 261 · prototype

```
void FPrecomputedVolumetricLightmap::ApplyWorldOffset(const FVector & InOffset)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346974)

<a id="sym-1382364"></a>

## ConvertToLinearColor

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 278 · function

```
FLinearColor ConvertToLinearColor(T InColor)
```

Возвращает результат FLinearColor с аргументами InColor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–281

```
280 Возвращает FLinearColor(InColor)
```

<a id="sym-1382365"></a>

## ConvertFromLinearColor

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 284 · function

```
T ConvertFromLinearColor(const FLinearColor & InColor)
```

Возвращает результат T с аргументами InColor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–287

```
286 Возвращает T(InColor)
```

<a id="sym-1382366"></a>

## ConvertToLinearColor

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 290 · function

```
FLinearColor ConvertToLinearColor(FColor InColor)
```

Возвращает результат InColor.ReinterpretAsLinear без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–293

```
292 Возвращает InColor.ReinterpretAsLinear()
```

<a id="sym-1382367"></a>

## ConvertFromLinearColor

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 296 · function

```
FColor ConvertFromLinearColor(const FLinearColor & InColor)
```

Возвращает результат InColor.QuantizeRound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–299

```
298 Возвращает InColor.QuantizeRound()
```

<a id="sym-1382368"></a>

## ConvertToLinearColor

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 302 · function

```
FLinearColor ConvertToLinearColor(FFloat3Packed InColor)
```

Возвращает результат InColor.ToLinearColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает InColor.ToLinearColor()
```

<a id="sym-1382369"></a>

## ConvertFromLinearColor

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 308 · function

```
FFloat3Packed ConvertFromLinearColor(const FLinearColor & InColor)
```

Возвращает результат FFloat3Packed с аргументами InColor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 308–311

```
310 Возвращает FFloat3Packed(InColor)
```

<a id="sym-1382370"></a>

## ConvertToLinearColor

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 314 · function

```
FLinearColor ConvertToLinearColor(FFixedRGBASigned8 InColor)
```

Возвращает результат InColor.ToLinearColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 314–317

```
316 Возвращает InColor.ToLinearColor()
```

<a id="sym-1382371"></a>

## ConvertFromLinearColor

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 320 · function

```
FFixedRGBASigned8 ConvertFromLinearColor(const FLinearColor & InColor)
```

Возвращает результат FFixedRGBASigned8 с аргументами InColor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–323

```
322 Возвращает FFixedRGBASigned8(InColor)
```

<a id="sym-1382372"></a>

## ConvertFromLinearColor

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 326 · function

```
uint8 ConvertFromLinearColor(const FLinearColor & InColor)
```

AST · строки 326–329

```
328 Возвращает (uint8)FMath::Clamp<int32>(FMath::RoundToInt(InColor.R * MAX_uint8), 0, MAX_uint8)
```

<a id="sym-1382373"></a>

## ConvertToLinearColor

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 332 · function

```
FLinearColor ConvertToLinearColor(uint8 InColor)
```

AST · строки 332–336

```
334 Объявляет — const float Scale = 1.0f / MAX_uint8;
335 Возвращает FLinearColor(InColor * Scale, 0, 0, 0)
```

<a id="sym-1382374"></a>

## FilteredVolumeLookup

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 341 · function

```
FLinearColor FilteredVolumeLookup(FVector Coordinate,FIntVector DataDimensions,const VoxelDataType * Data)
```

AST · строки 341–383

```
343 Объявляет — FVector CoordinateFraction(FMath::Frac(Coordinate.X), FMath::Frac(Coordinate.Y), FMath::Frac(Coordinate.Z));
344 Объявляет — FIntVector FilterNeighborSize(CoordinateFraction.X > GPointFilteringThreshold ? 2 : 1, CoordinateFraction.Y > GPointFilteringThreshold ? 2 : 1, CoordinateFraction.Z > GPointFilteringThreshold ? 2 : 1);
345 Объявляет — FIntVector CoordinateInt000(Coordinate);
347 Объявляет — FLinearColor FilteredValue(0, 0, 0, 0);
348 Объявляет — FVector FilterWeight(1.0f, 1.0f, 1.0f);
350 Цикл — for (int32 Z = 0; Z < FilterNeighborSize.Z; Z++)
352   Если (FilterNeighborSize.Z > 1)
354     Записывает в FilterWeight.Z значение (Z == 0 ? 1.0f - CoordinateFraction.Z : CoordinateFraction.Z)
357   Цикл — for (int32 Y = 0; Y < FilterNeighborSize.Y; Y++)
359     Если (FilterNeighborSize.Y > 1)
361       Записывает в FilterWeight.Y значение (Y == 0 ? 1.0f - CoordinateFraction.Y : CoordinateFraction.Y)
364     Цикл — for (int32 X = 0; X < FilterNeighborSize.X; X++)
366       Если (FilterNeighborSize.X > 1)
368         Записывает в FilterWeight.X значение (X == 0 ? 1.0f - CoordinateFraction.X : CoordinateFraction.X)
371       Объявляет — FIntVector CoordinateInt = CoordinateInt000 + FIntVector(X, Y, Z);
372       Записывает в CoordinateInt.X значение FMath::Clamp(CoordinateInt.X, 0, DataDimensions.X - 1)
373       Записывает в CoordinateInt.Y значение FMath::Clamp(CoordinateInt.Y, 0, DataDimensions.Y - 1)
374       Записывает в CoordinateInt.Z значение FMath::Clamp(CoordinateInt.Z, 0, DataDimensions.Z - 1)
375       Объявляет — const int32 LinearIndex = ((CoordinateInt.Z * DataDimensions.Y) + CoordinateInt.Y) * DataDimensions.X + CoordinateInt.X;
377       Обновляет FilteredValue операцией += с ConvertToLinearColor<VoxelDataType>(Data[LinearIndex]) * FilterWeight.X * FilterWeight.Y * FilterWeight.Z
382 Возвращает FilteredValue
```

<a id="sym-1382375"></a>

## FilteredVolumeLookupReconverted

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 386 · function

```
VoxelDataType FilteredVolumeLookupReconverted(FVector Coordinate,FIntVector DataDimensions,const VoxelDataType * Data)
```

AST · строки 386–402

```
388 Объявляет — FVector CoordinateFraction(FMath::Frac(Coordinate.X), FMath::Frac(Coordinate.Y), FMath::Frac(Coordinate.Z));
389 Объявляет — FIntVector FilterNeighborSize(CoordinateFraction.X > GPointFilteringThreshold ? 2 : 1, CoordinateFraction.Y > GPointFilteringThreshold ? 2 : 1, CoordinateFraction.Z > GPointFilteringThreshold ? 2 : 1);
391 Если (FilterNeighborSize.X == 1 && FilterNeighborSize.Y == 1 && FilterNeighborSize.Z == 1)
393   Объявляет — FIntVector CoordinateInt000(Coordinate);
394   Объявляет — const int32 LinearIndex = ((CoordinateInt000.Z * DataDimensions.Y) + CoordinateInt000.Y) * DataDimensions.X + CoordinateInt000.X;
395   Возвращает Data[LinearIndex]
397 Иначе
399   Объявляет — FLinearColor FilteredValue = FilteredVolumeLookup<VoxelDataType>(Coordinate, DataDimensions, Data);
400   Возвращает ConvertFromLinearColor<VoxelDataType>(FilteredValue)
```

<a id="sym-1382376"></a>

## NearestVolumeLookup

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 405 · function

```
VoxelDataType NearestVolumeLookup(FVector Coordinate,FIntVector DataDimensions,const VoxelDataType * Data)
```

AST · строки 405–410

```
407 Объявляет — FIntVector NearestCoordinateInt(FMath::RoundToInt(Coordinate.X), FMath::RoundToInt(Coordinate.Y), FMath::RoundToInt(Coordinate.Z));
408 Объявляет — const int32 LinearIndex = ((NearestCoordinateInt.Z * DataDimensions.Y) + NearestCoordinateInt.Y) * DataDimensions.X + NearestCoordinateInt.X;
409 Возвращает Data[LinearIndex]
```

<a id="sym-1382377"></a>

## ComputeIndirectionCoordinate

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 412 · prototype

```
FVector ComputeIndirectionCoordinate(FVector LookupPosition,const FBox & VolumeBounds,FIntVector IndirectionTextureDimensions)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346975)

<a id="sym-1382378"></a>

## SampleIndirectionTexture

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 414 · prototype

```
void SampleIndirectionTexture(FVector IndirectionDataSourceCoordinate,FIntVector IndirectionTextureDimensions,const uint8 * IndirectionTextureData,FIntVector & OutIndirectionBrickOffset,int32 & OutIndirectionBrickSize)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346976)

<a id="sym-1382379"></a>

## SampleIndirectionTextureWithSubLevel

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 421 · prototype

```
void SampleIndirectionTextureWithSubLevel(FVector IndirectionDataSourceCoordinate,FIntVector IndirectionTextureDimensions,const uint8 * IndirectionTextureData,const TArray<uint8> & CPUSubLevelIndirectionTable,FIntVector & OutIndirectionBrickOffset,int32 & OutIndirectionBrickSize,int32 & OutSubLevelIndex)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346977)

<a id="sym-1382380"></a>

## ComputeBrickTextureCoordinate

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 430 · prototype

```
FVector ComputeBrickTextureCoordinate(FVector IndirectionDataSourceCoordinate,FIntVector IndirectionBrickOffset,int32 IndirectionBrickSize,int32 BrickSize)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346978)

<a id="sym-1382381"></a>

## FRemoveSubLevelBricksCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 438 · prototype

```
FRemoveSubLevelBricksCS::DECLARE_GLOBAL_SHADER(FRemoveSubLevelBricksCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1382382"></a>

## FRemoveSubLevelBricksCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 439 · prototype

```
FRemoveSubLevelBricksCS::SHADER_USE_PARAMETER_STRUCT(FRemoveSubLevelBricksCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1382383"></a>

## FRemoveSubLevelBricksCS::ShouldCompilePermutation

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 441 · prototype

```
bool FRemoveSubLevelBricksCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346979)

<a id="sym-1382384"></a>

## FCopyResidentBricksCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 454 · prototype

```
FCopyResidentBricksCS::DECLARE_GLOBAL_SHADER(FCopyResidentBricksCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1382385"></a>

## FCopyResidentBricksCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 455 · prototype

```
FCopyResidentBricksCS::SHADER_USE_PARAMETER_STRUCT(FCopyResidentBricksCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1382386"></a>

## FCopyResidentBricksCS::ShouldCompilePermutation

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 460 · prototype

```
bool FCopyResidentBricksCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346980)

<a id="sym-1382387"></a>

## FCopyResidentBrickSHCoefficientsCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 477 · prototype

```
FCopyResidentBrickSHCoefficientsCS::DECLARE_GLOBAL_SHADER(FCopyResidentBrickSHCoefficientsCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1382388"></a>

## FCopyResidentBrickSHCoefficientsCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 478 · prototype

```
FCopyResidentBrickSHCoefficientsCS::SHADER_USE_PARAMETER_STRUCT(FCopyResidentBrickSHCoefficientsCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1382389"></a>

## FCopyResidentBrickSHCoefficientsCS::ShouldCompilePermutation

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 480 · prototype

```
bool FCopyResidentBrickSHCoefficientsCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346981)

<a id="sym-1382390"></a>

## FPatchIndirectionTextureCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 492 · prototype

```
FPatchIndirectionTextureCS::DECLARE_GLOBAL_SHADER(FPatchIndirectionTextureCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1382391"></a>

## FPatchIndirectionTextureCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 493 · prototype

```
FPatchIndirectionTextureCS::SHADER_USE_PARAMETER_STRUCT(FPatchIndirectionTextureCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1382392"></a>

## FPatchIndirectionTextureCS::ShouldCompilePermutation

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 495 · prototype

```
bool FPatchIndirectionTextureCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346982)

<a id="sym-1382393"></a>

## FMoveWholeIndirectionTextureCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 507 · prototype

```
FMoveWholeIndirectionTextureCS::DECLARE_GLOBAL_SHADER(FMoveWholeIndirectionTextureCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1382394"></a>

## FMoveWholeIndirectionTextureCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 508 · prototype

```
FMoveWholeIndirectionTextureCS::SHADER_USE_PARAMETER_STRUCT(FMoveWholeIndirectionTextureCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1382395"></a>

## FMoveWholeIndirectionTextureCS::ShouldCompilePermutation

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 510 · prototype

```
bool FMoveWholeIndirectionTextureCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346983)

<a id="sym-1382396"></a>

## FVolumetricLightmapBrickTextureSet::Initialize

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 526 · function

```
void FVolumetricLightmapBrickTextureSet::Initialize(FIntVector InBrickDataDimensions,VolumetricLightmapBrickDataType & BrickData)
```

AST · строки 526–558

```
528 Объявляет — FRHICommandListBase& RHICmdList = FRHICommandListImmediate::Get();
530 Записывает в BrickDataDimensions значение InBrickDataDimensions
532 Записывает в AmbientVector.Format значение BrickData.AmbientVector.Format
533 Записывает в SkyBentNormal.Format значение BrickData.SkyBentNormal.Format
534 Записывает в DirectionalLightShadowing.Format значение BrickData.DirectionalLightShadowing.Format
536 Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(SHCoefficients); i++)
538   Записывает в SHCoefficients[i].Format значение BrickData.SHCoefficients[i].Format
541 Вызывает AmbientVector.CreateTargetTexture(RHICmdList, BrickDataDimensions)
542 Вызывает AmbientVector.CreateUAV(RHICmdList)
544 Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(SHCoefficients); i++)
546   Вызывает SHCoefficients[i].CreateTargetTexture(RHICmdList, BrickDataDimensions)
547   Вызывает SHCoefficients[i].CreateUAV(RHICmdList)
550 Если (BrickData.SkyBentNormal.Texture.IsValid())
552   Вызывает SkyBentNormal.CreateTargetTexture(RHICmdList, BrickDataDimensions)
553   Вызывает SkyBentNormal.CreateUAV(RHICmdList)
556 Вызывает DirectionalLightShadowing.CreateTargetTexture(RHICmdList, BrickDataDimensions)
557 Вызывает DirectionalLightShadowing.CreateUAV(RHICmdList)
```

<a id="sym-1382397"></a>

## FVolumetricLightmapBrickTextureSet::Release

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 560 · function

```
void FVolumetricLightmapBrickTextureSet::Release()
```

AST · строки 560–577

```
562 Вызывает AmbientVector.Texture.SafeRelease()
563 Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(SHCoefficients); i++)
565   Вызывает SHCoefficients[i].Texture.SafeRelease()
567 Вызывает SkyBentNormal.Texture.SafeRelease()
568 Вызывает DirectionalLightShadowing.Texture.SafeRelease()
570 Вызывает AmbientVector.UAV.SafeRelease()
571 Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(SHCoefficients); i++)
573   Вызывает SHCoefficients[i].UAV.SafeRelease()
575 Вызывает SkyBentNormal.UAV.SafeRelease()
576 Вызывает DirectionalLightShadowing.UAV.SafeRelease()
```

<a id="sym-1382398"></a>

## FVolumetricLightmapBrickAtlas::FVolumetricLightmapBrickAtlas

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 583 · prototype

```
FVolumetricLightmapBrickAtlas::FVolumetricLightmapBrickAtlas()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346984)

<a id="sym-1382399"></a>

## FVolumetricLightmapBrickAtlas::ReleaseRHI

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 587 · prototype

```
void FVolumetricLightmapBrickAtlas::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1347.md#sym-1346990)

<a id="sym-1382400"></a>

## FVolumetricLightmapBrickAtlas::Insert

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 600 · prototype

```
void FVolumetricLightmapBrickAtlas::Insert(FRHICommandListImmediate & RHICmdList,int32 Index,FPrecomputedVolumetricLightmapData * Data)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346986)

<a id="sym-1382401"></a>

## FVolumetricLightmapBrickAtlas::Remove

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 601 · prototype

```
void FVolumetricLightmapBrickAtlas::Remove(FRHICommandListImmediate & RHICmdList,FPrecomputedVolumetricLightmapData * Data)
```

[Разбор связанной реализации](symbols-1347.md#sym-1346988)

<a id="sym-1382402"></a>

## FVolumetricLightmapBrickAtlas::Insert

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 604 · function

```
void FVolumetricLightmapBrickAtlas::Insert(int32 Index,FPrecomputedVolumetricLightmapData * Data)
```

AST · строки 604–607

```
606 Вызывает Insert(FRHICommandListImmediate::Get(), Index, Data)
```

<a id="sym-1382403"></a>

## FVolumetricLightmapBrickAtlas::Remove

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmap.h, строка 610 · function

```
void FVolumetricLightmapBrickAtlas::Remove(FPrecomputedVolumetricLightmapData * Data)
```

AST · строки 610–613

```
612 Вызывает Remove(FRHICommandListImmediate::Get(), Data)
```

<a id="sym-1382404"></a>

## FVolumetricLightmapGridManager::FVolumetricLightmapGridManager

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmapStreaming.h, строка 23 · prototype

```
FVolumetricLightmapGridManager::FVolumetricLightmapGridManager(UWorld * InWorld,FVolumetricLightMapGridDesc * Grid)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347005)

<a id="sym-1382405"></a>

## FVolumetricLightmapGridManager::~FVolumetricLightmapGridManager

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmapStreaming.h, строка 24 · prototype

```
FVolumetricLightmapGridManager::~FVolumetricLightmapGridManager()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347006)

<a id="sym-1382406"></a>

## FVolumetricLightmapGridManager::UpdateBounds

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmapStreaming.h, строка 26 · prototype

```
void FVolumetricLightmapGridManager::UpdateBounds(const FBox & Bounds)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347016)

<a id="sym-1382407"></a>

## FVolumetricLightmapGridManager::ProcessRequests

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmapStreaming.h, строка 27 · prototype

```
int32 FVolumetricLightmapGridManager::ProcessRequests()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347019)

<a id="sym-1382408"></a>

## FVolumetricLightmapGridManager::RemoveFromScene

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmapStreaming.h, строка 28 · prototype

```
void FVolumetricLightmapGridManager::RemoveFromScene(class FSceneInterface * InScene)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347012)

<a id="sym-1382409"></a>

## FVolumetricLightmapGridManager::WaitForPendingRequest

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmapStreaming.h, строка 29 · prototype

```
int32 FVolumetricLightmapGridManager::WaitForPendingRequest(float Timelimit)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347008)

<a id="sym-1382410"></a>

## FVolumetricLightmapGridManager::GetNumPendingRequests

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmapStreaming.h, строка 30 · prototype

```
int32 FVolumetricLightmapGridManager::GetNumPendingRequests()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347007)

<a id="sym-1382411"></a>

## FVolumetricLightmapGridManager::RequestVolumetricLightMapCell

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmapStreaming.h, строка 64 · prototype

```
void FVolumetricLightmapGridManager::RequestVolumetricLightMapCell(FCellRequest & CellRequest)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347013)

<a id="sym-1382412"></a>

## FVolumetricLightmapGridManager::ReleaseCellData

Source/Runtime/Engine/Public/PrecomputedVolumetricLightmapStreaming.h, строка 65 · prototype

```
void FVolumetricLightmapGridManager::ReleaseCellData(FLoadedCellData * LoadedCell,FSceneInterface * InScene)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347010)

<a id="sym-1382413"></a>

## FPreviewScene::ConstructionValues::ConstructionValues

Source/Runtime/Engine/Public/PreviewScene.h, строка 23 · function

```
FPreviewScene::ConstructionValues::ConstructionValues()
```

AST · строки 23–37

```
24 Инициализирует — : LightRotation(-40.f,-67.5f,0.f) , SkyBrightness(1.0f) , LightBrightness(UE_PI) , bDefaultLighting(true) , bAllowAudioPlayback(false) , bForceMipsResident(true) , bCreatePhysicsScene(true) , bShouldSimulatePhysics(false) , bTransactional(true) , bEditor(true) , bForceUseMovementComponentInNonGameWorld(false) , bAllowLumenPrimitiveTrackingInPreviewWorld(false)
36 Пустое тело функции.
```

<a id="sym-1382414"></a>

## FPreviewScene::ConstructionValues::SetCreateDefaultLighting

Source/Runtime/Engine/Public/PreviewScene.h, строка 55 · function

```
ConstructionValues & FPreviewScene::ConstructionValues::SetCreateDefaultLighting(const bool bDefault)
```

Границы Ctags · строки 55–55

```
55 Записывает в bDefaultLighting значение bDefault
55 Возвращает *this
```

<a id="sym-1382415"></a>

## FPreviewScene::ConstructionValues::SetLightRotation

Source/Runtime/Engine/Public/PreviewScene.h, строка 56 · function

```
ConstructionValues & FPreviewScene::ConstructionValues::SetLightRotation(const FRotator & Rotation)
```

Границы Ctags · строки 56–56

```
56 Записывает в LightRotation значение Rotation
56 Возвращает *this
```

<a id="sym-1382416"></a>

## FPreviewScene::ConstructionValues::SetSkyBrightness

Source/Runtime/Engine/Public/PreviewScene.h, строка 57 · function

```
ConstructionValues & FPreviewScene::ConstructionValues::SetSkyBrightness(const float Brightness)
```

Границы Ctags · строки 57–57

```
57 Записывает в SkyBrightness значение Brightness
57 Возвращает *this
```

<a id="sym-1382417"></a>

## FPreviewScene::ConstructionValues::SetLightBrightness

Source/Runtime/Engine/Public/PreviewScene.h, строка 58 · function

```
ConstructionValues & FPreviewScene::ConstructionValues::SetLightBrightness(const float Brightness)
```

Границы Ctags · строки 58–58

```
58 Записывает в LightBrightness значение Brightness
58 Возвращает *this
```

<a id="sym-1382418"></a>

## FPreviewScene::ConstructionValues::AllowAudioPlayback

Source/Runtime/Engine/Public/PreviewScene.h, строка 60 · function

```
ConstructionValues & FPreviewScene::ConstructionValues::AllowAudioPlayback(const bool bAllow)
```

Границы Ctags · строки 60–60

```
60 Записывает в bAllowAudioPlayback значение bAllow
60 Возвращает *this
```

<a id="sym-1382419"></a>

## FPreviewScene::ConstructionValues::SetForceMipsResident

Source/Runtime/Engine/Public/PreviewScene.h, строка 61 · function

```
ConstructionValues & FPreviewScene::ConstructionValues::SetForceMipsResident(const bool bForce)
```

Границы Ctags · строки 61–61

```
61 Записывает в bForceMipsResident значение bForce
61 Возвращает *this
```

<a id="sym-1382420"></a>

## FPreviewScene::ConstructionValues::SetCreatePhysicsScene

Source/Runtime/Engine/Public/PreviewScene.h, строка 62 · function

```
ConstructionValues & FPreviewScene::ConstructionValues::SetCreatePhysicsScene(const bool bCreate)
```

Границы Ctags · строки 62–62

```
62 Записывает в bCreatePhysicsScene значение bCreate
62 Возвращает *this
```

<a id="sym-1382421"></a>

## FPreviewScene::ConstructionValues::ShouldSimulatePhysics

Source/Runtime/Engine/Public/PreviewScene.h, строка 63 · function

```
ConstructionValues & FPreviewScene::ConstructionValues::ShouldSimulatePhysics(const bool bInShouldSimulatePhysics)
```

Границы Ctags · строки 63–63

```
63 Записывает в bShouldSimulatePhysics значение bInShouldSimulatePhysics
63 Возвращает *this
```

<a id="sym-1382422"></a>

## FPreviewScene::ConstructionValues::SetTransactional

Source/Runtime/Engine/Public/PreviewScene.h, строка 64 · function

```
ConstructionValues & FPreviewScene::ConstructionValues::SetTransactional(const bool bInTransactional)
```

Границы Ctags · строки 64–64

```
64 Записывает в bTransactional значение bInTransactional
64 Возвращает *this
```

<a id="sym-1382423"></a>

## FPreviewScene::ConstructionValues::SetEditor

Source/Runtime/Engine/Public/PreviewScene.h, строка 65 · function

```
ConstructionValues & FPreviewScene::ConstructionValues::SetEditor(const bool bInEditor)
```

Границы Ctags · строки 65–65

```
65 Записывает в bEditor значение bInEditor
65 Возвращает *this
```

<a id="sym-1382424"></a>

## FPreviewScene::ConstructionValues::ForceUseMovementComponentInNonGameWorld

Source/Runtime/Engine/Public/PreviewScene.h, строка 66 · function

```
ConstructionValues & FPreviewScene::ConstructionValues::ForceUseMovementComponentInNonGameWorld(const bool bInForceUseMovementComponentInNonGameWorld)
```

Границы Ctags · строки 66–66

```
66 Записывает в bForceUseMovementComponentInNonGameWorld значение bInForceUseMovementComponentInNonGameWorld
66 Возвращает *this
```

<a id="sym-1382425"></a>

## FPreviewScene::ConstructionValues::AllowLumenPrimitiveTrackingInPreviewWorld

Source/Runtime/Engine/Public/PreviewScene.h, строка 67 · function

```
ConstructionValues & FPreviewScene::ConstructionValues::AllowLumenPrimitiveTrackingInPreviewWorld(const bool bInAllowLumenPrimitiveTrackingInPreviewWorld)
```

Границы Ctags · строки 67–67

```
67 Записывает в bAllowLumenPrimitiveTrackingInPreviewWorld значение bInAllowLumenPrimitiveTrackingInPreviewWorld
67 Возвращает *this
```

<a id="sym-1382426"></a>

## FPreviewScene::ConstructionValues::SetDefaultGameMode

Source/Runtime/Engine/Public/PreviewScene.h, строка 69 · function

```
ConstructionValues & FPreviewScene::ConstructionValues::SetDefaultGameMode(TSubclassOf<class AGameModeBase> GameMode)
```

Границы Ctags · строки 69–69

```
69 Записывает в DefaultGameMode значение GameMode
69 Возвращает *this
```

<a id="sym-1382427"></a>

## FPreviewScene::ConstructionValues::SetOwningGameInstance

Source/Runtime/Engine/Public/PreviewScene.h, строка 70 · function

```
ConstructionValues & FPreviewScene::ConstructionValues::SetOwningGameInstance(class UGameInstance * InGameInstance)
```

Границы Ctags · строки 70–70

```
70 Записывает в OwningGameInstance значение InGameInstance
70 Возвращает *this
```

<a id="sym-1382428"></a>

## FPreviewScene::FPreviewScene

Source/Runtime/Engine/Public/PreviewScene.h, строка 74 · prototype

```
FPreviewScene::FPreviewScene(ConstructionValues CVS=ConstructionValues ())
```

Комментарий исходника

```
for physical correct light computations we multiply diffuse and specular lights by PI (see LABEL_RealEnergy)
```

<a id="sym-1382429"></a>

## FPreviewScene::~FPreviewScene

Source/Runtime/Engine/Public/PreviewScene.h, строка 75 · prototype

```
FPreviewScene::~FPreviewScene()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347021)

<a id="sym-1382430"></a>

## FPreviewScene::AddComponent

Source/Runtime/Engine/Public/PreviewScene.h, строка 80 · prototype

```
void FPreviewScene::AddComponent(class UActorComponent * Component,const FTransform & LocalToWorld,bool bAttachToRoot=false)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347023)

Комментарий исходника

```
Adds a component to the preview scene.  This attaches the component to the scene, and takes ownership of it.
```

<a id="sym-1382431"></a>

## FPreviewScene::RemoveComponent

Source/Runtime/Engine/Public/PreviewScene.h, строка 85 · prototype

```
void FPreviewScene::RemoveComponent(class UActorComponent * Component)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347024)

Комментарий исходника

```
Removes a component from the preview scene.  This detaches the component from the scene, and returns ownership of it.
```

<a id="sym-1382432"></a>

## FPreviewScene::AddReferencedObjects

Source/Runtime/Engine/Public/PreviewScene.h, строка 88 · prototype

```
void FPreviewScene::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347025)

Комментарий исходника

```
Serializer.
```

<a id="sym-1382433"></a>

## FPreviewScene::GetReferencerName

Source/Runtime/Engine/Public/PreviewScene.h, строка 89 · prototype

```
FString FPreviewScene::GetReferencerName() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347026)

<a id="sym-1382434"></a>

## FPreviewScene::GetWorld

Source/Runtime/Engine/Public/PreviewScene.h, строка 92 · function

```
UWorld * FPreviewScene::GetWorld() const
```

AST · строки 92–92

```
92 Возвращает PreviewWorld
```

<a id="sym-1382435"></a>

## FPreviewScene::GetScene

Source/Runtime/Engine/Public/PreviewScene.h, строка 93 · function

```
FSceneInterface * FPreviewScene::GetScene() const
```

AST · строки 93–93

```
93 Возвращает PreviewWorld->Scene
```

<a id="sym-1382436"></a>

## FPreviewScene::IsInitialized

Source/Runtime/Engine/Public/PreviewScene.h, строка 94 · function

```
bool FPreviewScene::IsInitialized() const
```

Результат определяет оператор != для левого операнда PreviewWorld и правого операнда nullptr.

AST · строки 94–94

```
94 Возвращает PreviewWorld != nullptr
```

<a id="sym-1382437"></a>

## FPreviewScene::GetLineBatcher

Source/Runtime/Engine/Public/PreviewScene.h, строка 97 · function

```
class:ULineBatchComponent * FPreviewScene::GetLineBatcher() const
```

AST · строки 97–97

```
97 Возвращает LineBatcher
```

<a id="sym-1382438"></a>

## FPreviewScene::ClearLineBatcher

Source/Runtime/Engine/Public/PreviewScene.h, строка 99 · prototype

```
void FPreviewScene::ClearLineBatcher()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347028)

Комментарий исходника

```
Clean out the line batcher each frame
```

<a id="sym-1382439"></a>

## FPreviewScene::UpdateCaptureContents

Source/Runtime/Engine/Public/PreviewScene.h, строка 102 · prototype

```
void FPreviewScene::UpdateCaptureContents()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347027)

Комментарий исходника

```
Update sky and reflection captures
```

<a id="sym-1382440"></a>

## FPreviewScene::GetLightDirection

Source/Runtime/Engine/Public/PreviewScene.h, строка 104 · prototype

```
FRotator FPreviewScene::GetLightDirection()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347029)

<a id="sym-1382441"></a>

## FPreviewScene::SetLightDirection

Source/Runtime/Engine/Public/PreviewScene.h, строка 105 · prototype

```
void FPreviewScene::SetLightDirection(const FRotator & InLightDir)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347030)

<a id="sym-1382442"></a>

## FPreviewScene::SetLightBrightness

Source/Runtime/Engine/Public/PreviewScene.h, строка 106 · prototype

```
void FPreviewScene::SetLightBrightness(float LightBrightness)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347031)

<a id="sym-1382443"></a>

## FPreviewScene::SetLightColor

Source/Runtime/Engine/Public/PreviewScene.h, строка 107 · prototype

```
void FPreviewScene::SetLightColor(const FColor & LightColor)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347032)

<a id="sym-1382444"></a>

## FPreviewScene::SetSkyBrightness

Source/Runtime/Engine/Public/PreviewScene.h, строка 109 · prototype

```
void FPreviewScene::SetSkyBrightness(float SkyBrightness)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347033)

<a id="sym-1382445"></a>

## FPreviewScene::SetSkyCubemap

Source/Runtime/Engine/Public/PreviewScene.h, строка 110 · prototype

```
void FPreviewScene::SetSkyCubemap(class UTextureCube * Cubemap)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347034)

<a id="sym-1382446"></a>

## FPreviewScene::GetBackgroundColor

Source/Runtime/Engine/Public/PreviewScene.h, строка 113 · prototype

```
FLinearColor FPreviewScene::GetBackgroundColor() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347037)

Комментарий исходника

```
Get the background color we use by default
```

<a id="sym-1382447"></a>

## FPreviewScene::LoadSettings

Source/Runtime/Engine/Public/PreviewScene.h, строка 116 · prototype

```
void FPreviewScene::LoadSettings(const TCHAR * Section)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347035)

Комментарий исходника

```
Load/Save settings to the config, specifying the key
```

<a id="sym-1382448"></a>

## FPreviewScene::SaveSettings

Source/Runtime/Engine/Public/PreviewScene.h, строка 117 · prototype

```
void FPreviewScene::SaveSettings(const TCHAR * Section)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347036)

<a id="sym-1382449"></a>

## FPreviewScene::Uninitialize

Source/Runtime/Engine/Public/PreviewScene.h, строка 123 · prototype

```
void FPreviewScene::Uninitialize()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347022)

<a id="sym-1382450"></a>

## FPrimitiveComponentHelper::GetUsedMaterialPropertyDesc

Source/Runtime/Engine/Public/PrimitiveComponentHelper.h, строка 23 · prototype

```
FPrimitiveMaterialPropertyDescriptor FPrimitiveComponentHelper::GetUsedMaterialPropertyDesc(const T & Component,EShaderPlatform InShaderPlatform)
```

[Разбор связанной реализации](symbols-1383.md#sym-1382453)

<a id="sym-1382451"></a>

## FPrimitiveComponentHelper::GetNavigationData

Source/Runtime/Engine/Public/PrimitiveComponentHelper.h, строка 26 · prototype

```
void FPrimitiveComponentHelper::GetNavigationData(const T & Component,FNavigationRelevantData & OutData)
```

[Разбор связанной реализации](symbols-1383.md#sym-1382454)

<a id="sym-1382452"></a>

## FPrimitiveComponentHelper::AddNavigationModifier

Source/Runtime/Engine/Public/PrimitiveComponentHelper.h, строка 29 · prototype

```
void FPrimitiveComponentHelper::AddNavigationModifier(const T & Component,FNavigationRelevantData & OutData)
```

[Разбор связанной реализации](symbols-1383.md#sym-1382455)

<a id="sym-1382453"></a>

## FPrimitiveComponentHelper::GetUsedMaterialPropertyDesc

Source/Runtime/Engine/Public/PrimitiveComponentHelper.h, строка 33 · function

```
FPrimitiveMaterialPropertyDescriptor FPrimitiveComponentHelper::GetUsedMaterialPropertyDesc(const T & Component,EShaderPlatform InShaderPlatform)
```

AST · строки 33–75

```
35 Объявляет — FPrimitiveMaterialPropertyDescriptor Result;
36 Объявляет — TArray<UMaterialInterface*> UsedMaterials;
37 Вызывает Component.GetUsedMaterials(UsedMaterials)
39 Объявляет — const bool bUseTessellation = UseNaniteTessellation();
41 Перебор — for (const UMaterialInterface* MaterialInterface : UsedMaterials)
43   Если (MaterialInterface)
45     Объявляет — FMaterialRelevance MaterialRelevance = MaterialInterface->GetRelevance_Concurrent(InShaderPlatform);
47     Записывает в Result.bAnyMaterialHasWorldPositionOffset значение Result.bAnyMaterialHasWorldPositionOffset || MaterialRelevance.bUsesWorldPositionOffset
49     Если (MaterialInterface->HasPixelAnimation() && IsOpaqueOrMaskedBlendMode(MaterialInterface->GetBlendMode()))
51       Записывает в Result.bAnyMaterialHasPixelAnimation значение true
54     Если (bUseTessellation && MaterialRelevance.bUsesDisplacement)
56       Объявляет — FDisplacementScaling DisplacementScaling = MaterialInterface->GetDisplacementScaling();
58       Объявляет — const float MinDisplacement = (0.0f - DisplacementScaling.Center) * DisplacementScaling.Magnitude;
59       Объявляет — const float MaxDisplacement = (1.0f - DisplacementScaling.Center) * DisplacementScaling.Magnitude;
61       Записывает в Result.MinMaxMaterialDisplacement.X значение FMath::Min(Result.MinMaxMaterialDisplacement.X, MinDisplacement)
62       Записывает в Result.MinMaxMaterialDisplacement.Y значение FMath::Max(Result.MinMaxMaterialDisplacement.Y, MaxDisplacement)
65     Записывает в Result.MaxWorldPositionOffsetDisplacement значение FMath::Max(Result.MaxWorldPositionOffsetDisplacement, MaterialInterface->GetMaxWorldPositionOffsetDisplacement())
67     Объявляет — const FMaterialCachedExpressionData& CachedMaterialData = MaterialInterface->GetCachedExpressionData();
69     Записывает в Result.bAnyMaterialHasPerInstanceRandom значение Result.bAnyMaterialHasPerInstanceRandom || CachedMaterialData.bHasPerInstanceRandom
70     Записывает в Result.bAnyMaterialHasPerInstanceCustomData значение Result.bAnyMaterialHasPerInstanceCustomData || CachedMaterialData.bHasPerInstanceCustomData
74 Возвращает Result
```

<a id="sym-1382454"></a>

## FPrimitiveComponentHelper::GetNavigationData

Source/Runtime/Engine/Public/PrimitiveComponentHelper.h, строка 78 · function

```
void FPrimitiveComponentHelper::GetNavigationData(const T & Component,FNavigationRelevantData & OutData)
```

Передаёт управление FPrimitiveComponentHelper::AddNavigationModifier с аргументами Component, OutData. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает FPrimitiveComponentHelper::AddNavigationModifier(Component, OutData)
```

<a id="sym-1382455"></a>

## FPrimitiveComponentHelper::AddNavigationModifier

Source/Runtime/Engine/Public/PrimitiveComponentHelper.h, строка 84 · function

```
void FPrimitiveComponentHelper::AddNavigationModifier(const T & Component,FNavigationRelevantData & OutData)
```

AST · строки 84–93

```
86 Если (Component.bFillCollisionUnderneathForNavmesh || Component.bRasterizeAsFilledConvexVolume)
88   Объявляет — FCompositeNavModifier CompositeNavModifier;
89   Вызывает CompositeNavModifier.SetFillCollisionUnderneathForNavmesh(Component.bFillCollisionUnderneathForNavmesh)
90   Вызывает CompositeNavModifier.SetRasterizeAsFilledConvexVolume(Component.bRasterizeAsFilledConvexVolume)
91   Вызывает OutData.Modifiers.Add(CompositeNavModifier)
```

<a id="sym-1382456"></a>

## FPrimitiveComponentId::FPrimitiveComponentId

Source/Runtime/Engine/Public/PrimitiveComponentId.h, строка 15 · function

```
FPrimitiveComponentId::FPrimitiveComponentId()
```

AST · строки 15–16

```
15 Инициализирует — : PrimIDValue(0)
16 Пустое тело функции.
```

<a id="sym-1382457"></a>

## FPrimitiveComponentId::IsValid

Source/Runtime/Engine/Public/PrimitiveComponentId.h, строка 18 · function

```
bool FPrimitiveComponentId::IsValid() const
```

Результат определяет оператор > для левого операнда PrimIDValue и правого операнда 0.

AST · строки 18–21

```
20 Возвращает PrimIDValue > 0
```

<a id="sym-1382458"></a>

## FPrimitiveComponentId::operator ==

Source/Runtime/Engine/Public/PrimitiveComponentId.h, строка 23 · function

```
bool FPrimitiveComponentId::operator ==(FPrimitiveComponentId OtherId) const
```

Результат определяет оператор == для левого операнда PrimIDValue и правого операнда OtherId.PrimIDValue.

AST · строки 23–26

```
25 Возвращает PrimIDValue == OtherId.PrimIDValue
```

<a id="sym-1382459"></a>

## FPrimitiveComponentId::operator !=

Source/Runtime/Engine/Public/PrimitiveComponentId.h, строка 28 · function

```
bool FPrimitiveComponentId::operator !=(FPrimitiveComponentId OtherId) const
```

Результат определяет оператор != для левого операнда PrimIDValue и правого операнда OtherId.PrimIDValue.

AST · строки 28–31

```
30 Возвращает PrimIDValue != OtherId.PrimIDValue
```

<a id="sym-1382460"></a>

## GetTypeHash

Source/Runtime/Engine/Public/PrimitiveComponentId.h, строка 33 · function

```
uint32 GetTypeHash(FPrimitiveComponentId Id)
```

Возвращает результат GetTypeHash с аргументами Id.PrimIDValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает GetTypeHash(Id.PrimIDValue)
```

<a id="sym-1382461"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Public/PrimitiveDirtyState.h, строка 22 · prototype

```
ENUM_CLASS_FLAGS(EPrimitiveDirtyState)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1382462"></a>

## FPrimitiveDrawInterface::FPrimitiveDrawInterface

Source/Runtime/Engine/Public/PrimitiveDrawInterface.h, строка 25 · function

```
FPrimitiveDrawInterface::FPrimitiveDrawInterface(const FSceneView * InView)
```

AST · строки 25–27

```
25 Инициализирует — : View(InView)
27 Пустое тело функции.
```

<a id="sym-1382463"></a>

## FPrimitiveDrawInterface::~FPrimitiveDrawInterface

Source/Runtime/Engine/Public/PrimitiveDrawInterface.h, строка 29 · prototype

```
FPrimitiveDrawInterface::~FPrimitiveDrawInterface()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1382464"></a>

## FPrimitiveDrawInterface::IsHitTesting

Source/Runtime/Engine/Public/PrimitiveDrawInterface.h, строка 31 · prototype

```
bool FPrimitiveDrawInterface::IsHitTesting()
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1382465"></a>

## FPrimitiveDrawInterface::SetHitProxy

Source/Runtime/Engine/Public/PrimitiveDrawInterface.h, строка 32 · prototype

```
void FPrimitiveDrawInterface::SetHitProxy(HHitProxy * HitProxy)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1382466"></a>

## FPrimitiveDrawInterface::RegisterDynamicResource

Source/Runtime/Engine/Public/PrimitiveDrawInterface.h, строка 34 · prototype

```
void FPrimitiveDrawInterface::RegisterDynamicResource(FDynamicPrimitiveResource * DynamicResource)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1382467"></a>

## FPrimitiveDrawInterface::AddReserveLines

Source/Runtime/Engine/Public/PrimitiveDrawInterface.h, строка 36 · prototype

```
void FPrimitiveDrawInterface::AddReserveLines(uint8 DepthPriorityGroup,int32 NumLines,bool bDepthBiased=false,bool bThickLines=false)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1382468"></a>

## FPrimitiveDrawInterface::DrawSprite

Source/Runtime/Engine/Public/PrimitiveDrawInterface.h, строка 38 · prototype

```
void FPrimitiveDrawInterface::DrawSprite(const FVector & Position,float SizeX,float SizeY,const FTexture * Sprite,const FLinearColor & Color,uint8 DepthPriorityGroup,float U,float UL,float V,float VL,uint8 BlendMode=1,float OpacityMaskRefVal=.5f)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1382469"></a>

## FPrimitiveDrawInterface::DrawLine

Source/Runtime/Engine/Public/PrimitiveDrawInterface.h, строка 54 · prototype

```
void FPrimitiveDrawInterface::DrawLine(const FVector & Start,const FVector & End,const FLinearColor & Color,uint8 DepthPriorityGroup,float Thickness=0.0f,float DepthBias=0.0f,bool bScreenSpace=false)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1382470"></a>

## FPrimitiveDrawInterface::DrawTranslucentLine

Source/Runtime/Engine/Public/PrimitiveDrawInterface.h, строка 65 · prototype

```
void FPrimitiveDrawInterface::DrawTranslucentLine(const FVector & Start,const FVector & End,const FLinearColor & Color,uint8 DepthPriorityGroup,float Thickness=0.0f,float DepthBias=0.0f,bool bScreenSpace=false)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1382471"></a>

## FPrimitiveDrawInterface::DrawPoint

Source/Runtime/Engine/Public/PrimitiveDrawInterface.h, строка 75 · prototype

```
void FPrimitiveDrawInterface::DrawPoint(const FVector & Position,const FLinearColor & Color,float PointSize,uint8 DepthPriorityGroup)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1382472"></a>

## FPrimitiveDrawInterface::DrawMesh

Source/Runtime/Engine/Public/PrimitiveDrawInterface.h, строка 88 · prototype

```
int32 FPrimitiveDrawInterface::DrawMesh(const FMeshBatch & Mesh)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1382473"></a>

## DrawPlane10x10

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 20 · prototype

```
void DrawPlane10x10(class FPrimitiveDrawInterface * PDI,const FMatrix & ObjectToWorld,float Radii,FVector2D UVMin,FVector2D UVMax,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriority)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347167)

Комментарий исходника

```
10x10 tessellated plane at x=-1..1 y=-1...1 z=0
```

<a id="sym-1382474"></a>

## DrawTriangle

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 23 · prototype

```
void DrawTriangle(class FPrimitiveDrawInterface * PDI,const FVector & A,const FVector & B,const FVector & C,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriorityGroup)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347168)

Комментарий исходника

```
draw simple triangle with material
```

<a id="sym-1382475"></a>

## DrawBox

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 24 · prototype

```
void DrawBox(class FPrimitiveDrawInterface * PDI,const FMatrix & BoxToWorld,const FVector & Radii,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriority)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347170)

<a id="sym-1382476"></a>

## DrawSphere

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 25 · prototype

```
void DrawSphere(class FPrimitiveDrawInterface * PDI,const FVector & Center,const FRotator & Orientation,const FVector & Radii,int32 NumSides,int32 NumRings,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriority,bool bDisableBackfaceCulling=false)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347175)

<a id="sym-1382477"></a>

## DrawCone

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 26 · prototype

```
void DrawCone(class FPrimitiveDrawInterface * PDI,const FMatrix & ConeToWorld,float Angle1,float Angle2,uint32 NumSides,bool bDrawSideLines,const FLinearColor & SideLineColor,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriority)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347178)

<a id="sym-1382478"></a>

## DrawCylinder

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 28 · prototype

```
void DrawCylinder(class FPrimitiveDrawInterface * PDI,const FVector & Base,const FVector & XAxis,const FVector & YAxis,const FVector & ZAxis,double Radius,double HalfHeight,uint32 Sides,const FMaterialRenderProxy * MaterialInstance,uint8 DepthPriority)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347189)

<a id="sym-1382479"></a>

## DrawCylinder

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 31 · prototype

```
void DrawCylinder(class FPrimitiveDrawInterface * PDI,const FMatrix & CylToWorld,const FVector & Base,const FVector & XAxis,const FVector & YAxis,const FVector & ZAxis,double Radius,double HalfHeight,uint32 Sides,const FMaterialRenderProxy * MaterialInstance,uint8 DepthPriority)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347190)

<a id="sym-1382480"></a>

## DrawCylinder

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 35 · prototype

```
void DrawCylinder(class FPrimitiveDrawInterface * PDI,const FVector & Start,const FVector & End,double Radius,int32 Sides,const FMaterialRenderProxy * MaterialInstance,uint8 DepthPriority)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347191)

Комментарий исходника

```
Draws a cylinder along the axis from Start to End
```

<a id="sym-1382481"></a>

## GetBoxMesh

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 38 · prototype

```
void GetBoxMesh(const FMatrix & BoxToWorld,const FVector & Radii,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriority,int32 ViewIndex,FMeshElementCollector & Collector,HHitProxy * HitProxy=nullptr)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347169)

<a id="sym-1382482"></a>

## GetOrientedHalfSphereMesh

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 39 · prototype

```
void GetOrientedHalfSphereMesh(const FVector & Center,const FRotator & Orientation,const FVector & Radii,int32 NumSides,int32 NumRings,float StartAngle,float EndAngle,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriority,bool bDisableBackfaceCulling,int32 ViewIndex,FMeshElementCollector & Collector,bool bUseSelectionOutline=false,HHitProxy * HitProxy=nullptr)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347171)

<a id="sym-1382483"></a>

## GetHalfSphereMesh

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 41 · prototype

```
void GetHalfSphereMesh(const FVector & Center,const FVector & Radii,int32 NumSides,int32 NumRings,float StartAngle,float EndAngle,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriority,bool bDisableBackfaceCulling,int32 ViewIndex,FMeshElementCollector & Collector,bool bUseSelectionOutline=false,HHitProxy * HitProxy=nullptr)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347172)

<a id="sym-1382484"></a>

## GetSphereMesh

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 43 · prototype

```
void GetSphereMesh(const FVector & Center,const FVector & Radii,int32 NumSides,int32 NumRings,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriority,bool bDisableBackfaceCulling,int32 ViewIndex,FMeshElementCollector & Collector)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347173)

<a id="sym-1382485"></a>

## GetSphereMesh

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 45 · prototype

```
void GetSphereMesh(const FVector & Center,const FVector & Radii,int32 NumSides,int32 NumRings,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriority,bool bDisableBackfaceCulling,int32 ViewIndex,FMeshElementCollector & Collector,bool bUseSelectionOutline,HHitProxy * HitProxy)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347174)

<a id="sym-1382486"></a>

## GetDiscMesh

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 48 · prototype

```
void GetDiscMesh(const FVector & Center,const FVector & XAxis,const FVector & YAxis,double Radius,int32 Sides,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriority,int32 ViewIndex,FMeshElementCollector & Collector,HHitProxy * HitProxy=nullptr)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347180)

<a id="sym-1382487"></a>

## GetDiscMesh

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 50 · prototype

```
void GetDiscMesh(const FMatrix & ToWorld,const FVector & Center,const FVector & XAxis,const FVector & YAxis,double Radius,int32 Sides,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriority,int32 ViewIndex,FMeshElementCollector & Collector,HHitProxy * HitProxy=nullptr)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347181)

<a id="sym-1382488"></a>

## GetCylinderMesh

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 53 · prototype

```
void GetCylinderMesh(const FVector & Base,const FVector & XAxis,const FVector & YAxis,const FVector & ZAxis,double Radius,double HalfHeight,int32 Sides,const FMaterialRenderProxy * MaterialInstance,uint8 DepthPriority,int32 ViewIndex,FMeshElementCollector & Collector,HHitProxy * HitProxy=nullptr)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347185)

<a id="sym-1382489"></a>

## GetCylinderMesh

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 55 · prototype

```
void GetCylinderMesh(const FMatrix & CylToWorld,const FVector & Base,const FVector & XAxis,const FVector & YAxis,const FVector & ZAxis,double Radius,double HalfHeight,uint32 Sides,const FMaterialRenderProxy * MaterialInstance,uint8 DepthPriority,int32 ViewIndex,FMeshElementCollector & Collector,HHitProxy * HitProxy=nullptr)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347186)

<a id="sym-1382490"></a>

## GetCylinderMesh

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 58 · prototype

```
void GetCylinderMesh(const FVector & Start,const FVector & End,double Radius,int32 Sides,const FMaterialRenderProxy * MaterialInstance,uint8 DepthPriority,int32 ViewIndex,FMeshElementCollector & Collector,HHitProxy * HitProxy=nullptr)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347184)

Комментарий исходника

```
Draws a cylinder along the axis from Start to End
```

<a id="sym-1382491"></a>

## GetConeMesh

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 61 · prototype

```
void GetConeMesh(const FMatrix & LocalToWorld,float AngleWidth,float AngleHeight,uint32 NumSides,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriority,int32 ViewIndex,FMeshElementCollector & Collector,HHitProxy * HitProxy=nullptr)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347187)

<a id="sym-1382492"></a>

## GetCapsuleMesh

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 63 · prototype

```
void GetCapsuleMesh(const FVector & Origin,const FVector & XAxis,const FVector & YAxis,const FVector & ZAxis,const FLinearColor & Color,double Radius,double HalfHeight,int32 NumSides,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriority,bool bDisableBackfaceCulling,int32 ViewIndex,FMeshElementCollector & Collector,HHitProxy * HitProxy=nullptr)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347188)

<a id="sym-1382493"></a>

## DrawTorus

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 85 · prototype

```
void DrawTorus(FPrimitiveDrawInterface * PDI,const FMatrix & Transform,const FVector & XAxis,const FVector & YAxis,double OuterRadius,double InnerRadius,int32 OuterSegments,int32 InnerSegments,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriority,bool bPartial,float Angle,bool bEndCaps)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347192)

Комментарий исходника

```
Draws a torus using triangles.

@param	PDI						Draw interface.
@param	Transform				Generic transform to apply (ex. a local-to-world transform).
@param	XAxis					Normalized X alignment axis.
@param	YAxis					Normalized Y alignment axis.
@param	OuterRadius				Radius of the torus center-line. Viewed from above, the outside of the torus has a radius 
                                 of OuterRadius + InnerRadius and the hole of the torus has a radius of OuterRadius - InnerRadius.
@param	InnerRadius				Radius of the torus's cylinder.
@param	OuterSegments			Numbers of segment divisions for outer circle.
@param	InnerSegments			Numbers of segment divisions for inner circle.
@param	MaterialRenderProxy		Material to use for render
@param	DepthPriority			Depth priority for the circle.
@param	bPartial				Whether full or partial torus should be rendered.
@param	Angle					If partial, angle in radians of the arc clockwise beginning at the XAxis.
@param	bEndCaps				If partial, whether the ends should be capped with triangles.
```

<a id="sym-1382494"></a>

## DrawTorus

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 107 · prototype

```
void DrawTorus(FPrimitiveDrawInterface * PDI,const FMatrix & Transform,const FVector & XAxis,const FVector & YAxis,FColor Color,double OuterRadius,double InnerRadius,int32 OuterSegments,int32 InnerSegments,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriority,bool bPartial,float Angle,bool bEndCaps)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347193)

Комментарий исходника

```
Draws a torus using triangles.

@param	PDI						Draw interface.
@param	Transform				Generic transform to apply (ex. a local-to-world transform).
@param	XAxis					Normalized X alignment axis.
@param	YAxis					Normalized Y alignment axis.
@param	Color					Color of the circle.
@param	OuterRadius				Radius of the torus center-line. Viewed from above, the outside of the torus has a radius 
                                 of OuterRadius + InnerRadius and the hole of the torus has a radius of OuterRadius - InnerRadius.
@param	InnerRadius				Radius of the torus's cylinder.
@param	OuterSegments			Numbers of segment divisions for outer circle.
@param	InnerSegments			Numbers of segment divisions for inner circle.
@param	MaterialRenderProxy		Material to use for render
@param	DepthPriority			Depth priority for the circle.
@param	bPartial				Whether full or partial torus should be rendered.
@param	Angle					If partial, angle in radians of the arc clockwise beginning at the XAxis.
@param	bEndCaps				If partial, whether the ends should be capped with triangles.
```

<a id="sym-1382495"></a>

## DrawDisc

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 123 · prototype

```
void DrawDisc(class FPrimitiveDrawInterface * PDI,const FVector & Base,const FVector & XAxis,const FVector & YAxis,FColor Color,double Radius,int32 NumSides,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriority)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347194)

Комментарий исходника

```
Draws a circle using triangles.

@param	PDI						Draw interface.
@param	Base					Center of the circle.
@param	XAxis					X alignment axis to draw along.
@param	YAxis					Y alignment axis to draw along.
@param	Color					Color of the circle.
@param	Radius					Radius of the circle.
@param	NumSides				Numbers of sides that the circle has.
@param	MaterialRenderProxy		Material to use for render 
@param	DepthPriority			Depth priority for the circle.
```

<a id="sym-1382496"></a>

## DrawRectangleMesh

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 138 · prototype

```
void DrawRectangleMesh(FPrimitiveDrawInterface * PDI,const FVector & Center,const FVector & XAxis,const FVector & YAxis,FColor Color,float Width,float Height,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriority)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347200)

Комментарий исходника

```
Draws a rectangle using triangles.

@param	PDI						Draw interface.
@param	Center					Center of the rectangle.
@param	XAxis					Normalized X alignment axis.
@param	YAxis					Normalized Y alignment axis.
@param	Color					Color of the circle.
@param	Width					Width of rectangle along the X dimension.
@param	Height					Height of rectangle along the Y dimension.
@param	MaterialRenderProxy		Material to use for render
@param	DepthPriority			Depth priority for the rectangle.
```

<a id="sym-1382497"></a>

## DrawFlatArrow

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 167 · prototype

```
void DrawFlatArrow(class FPrimitiveDrawInterface * PDI,const FVector & Base,const FVector & XAxis,const FVector & YAxis,FColor Color,float Length,int32 Width,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriority,float Thickness=0.0f)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347195)

Комментарий исходника

```
x-axis is from point 0 to point 2
y-axis is from point 0 to point 1
6
/\
/  \
/    \
4_2  3_5
|  |
0__1
```

<a id="sym-1382498"></a>

## DrawWireBox

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 180 · prototype

```
void DrawWireBox(class FPrimitiveDrawInterface * PDI,const FBox & Box,const FLinearColor & Color,uint8 DepthPriority,float Thickness=0.0f,float DepthBias=0.0f,bool bScreenSpace=false)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347196)

Комментарий исходника

```
Draws a wireframe box.

@param	PDI				Draw interface.
@param	Box				The FBox to use for drawing.
@param	Color			Color of the box.
@param	DepthPriority	Depth priority for the circle.
@param	Thickness		Thickness of the lines comprising the box
```

<a id="sym-1382499"></a>

## DrawWireBox

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 181 · prototype

```
void DrawWireBox(class FPrimitiveDrawInterface * PDI,const FMatrix & Matrix,const FBox & Box,const FLinearColor & Color,uint8 DepthPriority,float Thickness=0.0f,float DepthBias=0.0f,bool bScreenSpace=false)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347197)

<a id="sym-1382500"></a>

## DrawArc

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 197 · prototype

```
void DrawArc(FPrimitiveDrawInterface * PDI,const FVector Base,const FVector X,const FVector Y,const float MinAngle,const float MaxAngle,const double Radius,const int32 Sections,const FLinearColor & Color,uint8 DepthPriority)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347199)

Комментарий исходника

```
Draws an arc using lines.

@param	PDI				Draw interface.
@param	Base			Center of the circle.
@param	X				Normalized axis from one point to the center
@param	Y				Normalized axis from other point to the center
@param   MinAngle        The minimum angle
@param   MaxAngle        The maximum angle
@param   Radius          Radius of the arc
@param	Sections		Numbers of sides that the circle has.
@param	Color			Color of the circle.
@param	DepthPriority	Depth priority for the circle.
```

<a id="sym-1382501"></a>

## DrawRectangle

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 213 · prototype

```
void DrawRectangle(FPrimitiveDrawInterface * PDI,const FVector & Center,const FVector & XAxis,const FVector & YAxis,FColor Color,float Width,float Height,uint8 DepthPriority,float Thickness=0.0f,float DepthBias=0.0f,bool bScreenSpace=false)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347201)

Комментарий исходника

```
Draws a rectangle using lines.

@param	PDI						Draw interface.
@param	Center					Center of the rectangle.
@param	XAxis					Normalized X alignment axis.
@param	YAxis					Normalized Y alignment axis.
@param	Color					Color of the circle.
@param	Width					Width of rectangle along the X dimension.
@param	Height					Height of rectangle along the Y dimension.
@param	MaterialRenderProxy		Material to use for render
@param	DepthPriority			Depth priority for the rectangle.
@param	Thickness				Thickness of the lines comprising the rectangle.
```

<a id="sym-1382502"></a>

## DrawWireSphere

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 227 · prototype

```
void DrawWireSphere(class FPrimitiveDrawInterface * PDI,const FVector & Base,const FLinearColor & Color,double Radius,int32 NumSides,uint8 DepthPriority,float Thickness=0.0f,float DepthBias=0.0f,bool bScreenSpace=false)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347202)

Комментарий исходника

```
Draws a sphere using circles.

@param	PDI				Draw interface.
@param	Base			Center of the sphere.
@param	Color			Color of the sphere.
@param	Radius			Radius of the sphere.
@param	NumSides		Numbers of sides that the circle has.
@param	DepthPriority	Depth priority for the circle.
@param	Thickness		Thickness of the lines comprising the sphere
```

<a id="sym-1382503"></a>

## DrawWireSphere

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 228 · prototype

```
void DrawWireSphere(class FPrimitiveDrawInterface * PDI,const FTransform & Transform,const FLinearColor & Color,double Radius,int32 NumSides,uint8 DepthPriority,float Thickness=0.0f,float DepthBias=0.0f,bool bScreenSpace=false)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347204)

<a id="sym-1382504"></a>

## DrawWireSphereAutoSides

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 240 · prototype

```
void DrawWireSphereAutoSides(class FPrimitiveDrawInterface * PDI,const FVector & Base,const FLinearColor & Color,double Radius,uint8 DepthPriority,float Thickness=0.0f,float DepthBias=0.0f,bool bScreenSpace=false)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347203)

Комментарий исходника

```
Draws a sphere using circles, automatically calculating a reasonable number of sides

@param	PDI				Draw interface.
@param	Base			Center of the sphere.
@param	Color			Color of the sphere.
@param	Radius			Radius of the sphere.
@param	DepthPriority	Depth priority for the circle.
@param	Thickness		Thickness of the lines comprising the sphere
```

<a id="sym-1382505"></a>

## DrawWireSphereAutoSides

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 241 · prototype

```
void DrawWireSphereAutoSides(class FPrimitiveDrawInterface * PDI,const FTransform & Transform,const FLinearColor & Color,double Radius,uint8 DepthPriority,float Thickness=0.0f,float DepthBias=0.0f,bool bScreenSpace=false)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347205)

<a id="sym-1382506"></a>

## DrawCircle

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 256 · prototype

```
void DrawCircle(class FPrimitiveDrawInterface * PDI,const FVector & Base,const FVector & X,const FVector & Y,const FLinearColor & Color,double Radius,int32 NumSides,uint8 DepthPriority,float Thickness=0.0f,float DepthBias=0.0f,bool bScreenSpace=false)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347198)

Комментарий исходника

```
Draws a wireframe circle.

@param	PDI				Draw interface.
@param	Center			Center of the circle.
@param	X				X alignment axis to draw along.
@param	Y				Y alignment axis to draw along.
@param	Color			Color of the cylinder.
@param	Radius			Radius of the cylinder.
@param	NumSides		Numbers of sides that the cylinder has.
@param	DepthPriority	Depth priority for the cylinder.
@param	Thickness		Thickness of the lines comprising the circle
```

<a id="sym-1382507"></a>

## DrawWireCylinder

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 273 · prototype

```
void DrawWireCylinder(class FPrimitiveDrawInterface * PDI,const FVector & Base,const FVector & X,const FVector & Y,const FVector & Z,const FLinearColor & Color,double Radius,double HalfHeight,int32 NumSides,uint8 DepthPriority,float Thickness=0.0f,float DepthBias=0.0f,bool bScreenSpace=false)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347206)

Комментарий исходника

```
Draws a wireframe cylinder.

@param	PDI				Draw interface.
@param	Base			Center pointer of the base of the cylinder.
@param	X				X alignment axis to draw along.
@param	Y				Y alignment axis to draw along.
@param	Z				Z alignment axis to draw along.
@param	Color			Color of the cylinder.
@param	Radius			Radius of the cylinder.
@param	HalfHeight		Half of the height of the cylinder.
@param	NumSides		Numbers of sides that the cylinder has.
@param	DepthPriority	Depth priority for the cylinder.
@param	Thickness		Thickness of the lines comprising the cylinder
```

<a id="sym-1382508"></a>

## DrawWireCapsule

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 290 · prototype

```
void DrawWireCapsule(class FPrimitiveDrawInterface * PDI,const FVector & Base,const FVector & X,const FVector & Y,const FVector & Z,const FLinearColor & Color,double Radius,double HalfHeight,int32 NumSides,uint8 DepthPriority,float Thickness=0.0f,float DepthBias=0.0f,bool bScreenSpace=false)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347208)

Комментарий исходника

```
Draws a wireframe capsule.

@param	PDI				Draw interface.
@param	Base			Center pointer of the base of the cylinder.
@param	X				X alignment axis to draw along.
@param	Y				Y alignment axis to draw along.
@param	Z				Z alignment axis to draw along.
@param	Color			Color of the cylinder.
@param	Radius			Radius of the cylinder.
@param	HalfHeight		Half of the height of the cylinder.
@param	NumSides		Numbers of sides that the cylinder has.
@param	DepthPriority	Depth priority for the cylinder.
@param	Thickness		Thickness of the lines comprising the cylinder
```

<a id="sym-1382509"></a>

## DrawWireChoppedCone

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 307 · prototype

```
void DrawWireChoppedCone(class FPrimitiveDrawInterface * PDI,const FVector & Base,const FVector & X,const FVector & Y,const FVector & Z,const FLinearColor & Color,double Radius,double TopRadius,double HalfHeight,int32 NumSides,uint8 DepthPriority)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347212)

Комментарий исходника

```
Draws a wireframe chopped cone (cylinder with independent top and bottom radius).

@param	PDI				Draw interface.
@param	Base			Center pointer of the base of the cone.
@param	X				X alignment axis to draw along.
@param	Y				Y alignment axis to draw along.
@param	Z				Z alignment axis to draw along.
@param	Color			Color of the cone.
@param	Radius			Radius of the cone at the bottom.
@param	TopRadius		Radius of the cone at the top.
@param	HalfHeight		Half of the height of the cone.
@param	NumSides		Numbers of sides that the cone has.
@param	DepthPriority	Depth priority for the cone.
```

<a id="sym-1382510"></a>

## DrawWireCone

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 322 · prototype

```
void DrawWireCone(class FPrimitiveDrawInterface * PDI,TArray<FVector> & Verts,const FMatrix & Transform,double ConeLength,double ConeAngle,int32 ConeSides,const FLinearColor & Color,uint8 DepthPriority,float Thickness=0.0f,float DepthBias=0.0f,bool bScreenSpace=false)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347210)

Комментарий исходника

```
Draws a wireframe cone

@param	PDI				Draw interface.
@param	Transform		Generic transform to apply (ex. a local-to-world transform).
@param	ConeLength		Pre-transform distance from apex to the perimeter of the cone base.  The Radius of the base is ConeLength * sin(ConeAngle).
@param	ConeAngle		Angle of the cone in degrees. This is 1/2 the cone aperture.
@param	ConeSides		Numbers of sides that the cone has.
@param	Color			Color of the cone.
@param	DepthPriority	Depth priority for the cone.
@param	Verts			Out param, the positions of the verts at the cone base.
@param	Thickness		Thickness of the lines comprising the cone
```

<a id="sym-1382511"></a>

## DrawWireCone

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 323 · prototype

```
void DrawWireCone(class FPrimitiveDrawInterface * PDI,TArray<FVector> & Verts,const FTransform & Transform,double ConeLength,double ConeAngle,int32 ConeSides,const FLinearColor & Color,uint8 DepthPriority,float Thickness=0.0f,float DepthBias=0.0f,bool bScreenSpace=false)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347209)

<a id="sym-1382512"></a>

## DrawWireSphereCappedCone

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 338 · prototype

```
void DrawWireSphereCappedCone(FPrimitiveDrawInterface * PDI,const FTransform & Transform,double ConeLength,double ConeAngle,int32 ConeSides,int32 ArcFrequency,int32 CapSegments,const FLinearColor & Color,uint8 DepthPriority)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347211)

Комментарий исходника

```
Draws a wireframe cone with a arcs on the cap

@param	PDI				Draw interface.
@param	Transform		Generic transform to apply (ex. a local-to-world transform).
@param	ConeLength		Pre-transform distance from apex to the perimeter of the cone base.  The Radius of the base is ConeLength * sin(ConeAngle).
@param	ConeAngle		Angle of the cone in degrees. This is 1/2 the cone aperture.
@param	ConeSides		Numbers of sides that the cone has.
@param   ArcFrequency    How frequently to draw an arc (1 means every vertex, 2 every 2nd etc.)
@param	CapSegments		How many lines to use to make the arc
@param	Color			Color of the cone.
@param	DepthPriority	Depth priority for the cone.
```

<a id="sym-1382513"></a>

## DrawOrientedWireBox

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 353 · prototype

```
void DrawOrientedWireBox(class FPrimitiveDrawInterface * PDI,const FVector & Base,const FVector & X,const FVector & Y,const FVector & Z,FVector Extent,const FLinearColor & Color,uint8 DepthPriority,float Thickness=0.0f,float DepthBias=0.0f,bool bScreenSpace=false)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347213)

Комментарий исходника

```
Draws an oriented box.

@param	PDI				Draw interface.
@param	Base			Center point of the box.
@param	X				X alignment axis to draw along.
@param	Y				Y alignment axis to draw along.
@param	Z				Z alignment axis to draw along.
@param	Color			Color of the box.
@param	Extent			Vector with the half-sizes of the box.
@param	DepthPriority	Depth priority for the cone.
@param	Thickness		Thickness of the lines comprising the box
```

<a id="sym-1382514"></a>

## DrawDirectionalArrow

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 366 · prototype

```
void DrawDirectionalArrow(class FPrimitiveDrawInterface * PDI,const FMatrix & ArrowToWorld,const FLinearColor & InColor,float Length,float ArrowSize,uint8 DepthPriority,float Thickness=0.0f)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347216)

Комментарий исходника

```
Draws a directional arrow (starting at ArrowToWorld.Origin and continuing for Length units in the X direction of ArrowToWorld).

@param	PDI				Draw interface.
@param	ArrowToWorld	Transform matrix for the arrow.
@param	InColor			Color of the arrow.
@param	Length			Length of the arrow
@param	ArrowSize		Size of the arrow head.
@param	DepthPriority	Depth priority for the arrow.
@param	Thickness		Thickness of the lines comprising the arrow
```

<a id="sym-1382515"></a>

## DrawConnectedArrow

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 380 · prototype

```
void DrawConnectedArrow(class FPrimitiveDrawInterface * PDI,const FMatrix & ArrowToWorld,const FLinearColor & Color,float ArrowHeight,float ArrowWidth,uint8 DepthPriority,float Thickness=0.5f,int32 NumSpokes=6)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347217)

Комментарий исходника

```
Draws a directional arrow with connected spokes.

@param	PDI				Draw interface.
@param	ArrowToWorld	Transform matrix for the arrow.
@param	Color			Color of the arrow.
@param	ArrowHeight		Height of the the arrow head.
@param	ArrowWidth		Width of the arrow head.
@param	DepthPriority	Depth priority for the arrow.
@param	Thickness		Thickness of the lines used to draw the arrow.
@param	NumSpokes		Number of spokes used to make the arrow head.
```

<a id="sym-1382516"></a>

## DrawWireStar

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 391 · prototype

```
void DrawWireStar(class FPrimitiveDrawInterface * PDI,const FVector & Position,float Size,const FLinearColor & Color,uint8 DepthPriority)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347218)

Комментарий исходника

```
Draws a axis-aligned 3 line star.

@param	PDI				Draw interface.
@param	Position		Position of the star.
@param	Size			Size of the star
@param	InColor			Color of the arrow.
@param	DepthPriority	Depth priority for the star.
```

<a id="sym-1382517"></a>

## DrawDashedLine

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 403 · prototype

```
void DrawDashedLine(class FPrimitiveDrawInterface * PDI,const FVector & Start,const FVector & End,const FLinearColor & Color,double DashSize,uint8 DepthPriority,float DepthBias=0.0f)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347219)

Комментарий исходника

```
Draws a dashed line.

@param	PDI				Draw interface.
@param	Start			Start position of the line.
@param	End				End position of the line.
@param	Color			Color of the arrow.
@param	DashSize		Size of each of the dashes that makes up the line.
@param	DepthPriority	Depth priority for the line.
```

<a id="sym-1382518"></a>

## DrawWireDiamond

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 415 · prototype

```
void DrawWireDiamond(class FPrimitiveDrawInterface * PDI,const FMatrix & DiamondMatrix,float Size,const FLinearColor & InColor,uint8 DepthPriority,float Thickness=0.0f)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347220)

Комментарий исходника

```
Draws a wireframe diamond.

@param	PDI				Draw interface.
@param	DiamondMatrix	Transform Matrix for the diamond.
@param	Size			Size of the diamond.
@param	InColor			Color of the diamond.
@param	DepthPriority	Depth priority for the diamond.
@param	Thickness		How thick to draw diamond lines
```

<a id="sym-1382519"></a>

## DrawCoordinateSystem

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 427 · prototype

```
void DrawCoordinateSystem(FPrimitiveDrawInterface * PDI,FVector const & AxisLoc,FRotator const & AxisRot,float Scale,uint8 DepthPriority,float Thickness=0.0f)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347214)

Комментарий исходника

```
Draws a coordinate system (Red for X axis, Green for Y axis, Blue for Z axis).

@param	PDI				Draw interface.
@param	AxisLoc			Location of the coordinate system.
@param	AxisRot			Location of the coordinate system.
@param	Scale			Scale for the axis lines.
@param	DepthPriority	Depth priority coordinate system.
@param	Thickness		How thick to draw the axis lines
```

<a id="sym-1382520"></a>

## DrawCoordinateSystem

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 440 · prototype

```
void DrawCoordinateSystem(FPrimitiveDrawInterface * PDI,FVector const & AxisLoc,FRotator const & AxisRot,float Scale,const FLinearColor & InColor,uint8 DepthPriority,float Thickness=0.0f)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347215)

Комментарий исходника

```
Draws a coordinate system with a fixed color.

@param	PDI				Draw interface.
@param	AxisLoc			Location of the coordinate system.
@param	AxisRot			Location of the coordinate system.
@param	Scale			Scale for the axis lines.
@param	InColor			Color of the axis lines.
@param	DepthPriority	Depth priority coordinate system.
@param	Thickness		How thick to draw the axis lines
```

<a id="sym-1382521"></a>

## DrawFrustumWireframe

Source/Runtime/Engine/Public/PrimitiveDrawingUtils.h, строка 449 · prototype

```
void DrawFrustumWireframe(FPrimitiveDrawInterface * PDI,const FMatrix & WorldToFrustum,FColor Color,uint8 DepthPriority)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323878)

Комментарий исходника

```
Draws a wireframe of the bounds of a frustum as defined by a transform from clip-space into world-space.
@param PDI - The interface to draw the wireframe.
@param FrustumToWorld - A transform from clip-space to world-space that defines the frustum.
@param Color - The color to draw the wireframe with.
@param DepthPriority - The depth priority group to draw the wireframe with.
```

<a id="sym-1382522"></a>

## FPrimitiveSceneDesc::GetFullName

Source/Runtime/Engine/Public/PrimitiveSceneDesc.h, строка 49 · function

```
FString FPrimitiveSceneDesc::GetFullName()
```

Возвращает результат PrimitiveUObject->GetFullName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает PrimitiveUObject->GetFullName()
```

<a id="sym-1382523"></a>

## FPrimitiveSceneDesc::GetName

Source/Runtime/Engine/Public/PrimitiveSceneDesc.h, строка 50 · function

```
FString FPrimitiveSceneDesc::GetName()
```

Возвращает результат PrimitiveUObject->GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает PrimitiveUObject->GetName()
```

<a id="sym-1382524"></a>

## FPrimitiveSceneDesc::IsUnreachable

Source/Runtime/Engine/Public/PrimitiveSceneDesc.h, строка 52 · function

```
bool FPrimitiveSceneDesc::IsUnreachable()
```

AST · строки 52–52

```
52 Возвращает bIsUnreachable
```

<a id="sym-1382525"></a>

## FPrimitiveSceneDesc::ShouldRecreateProxyOnUpdateTransform

Source/Runtime/Engine/Public/PrimitiveSceneDesc.h, строка 53 · function

```
bool FPrimitiveSceneDesc::ShouldRecreateProxyOnUpdateTransform()
```

AST · строки 53–53

```
53 Возвращает bRecreateProxyOnUpdateTransform
```

<a id="sym-1382526"></a>

## FPrimitiveSceneDesc::GetAttachmentCounter

Source/Runtime/Engine/Public/PrimitiveSceneDesc.h, строка 55 · function

```
FAttachmentCounter * FPrimitiveSceneDesc::GetAttachmentCounter() const
```

AST · строки 55–55

```
55 Возвращает PrimitiveSceneData ? &PrimitiveSceneData->AttachmentCounter : nullptr
```

<a id="sym-1382527"></a>

## FPrimitiveSceneDesc::GetPrimitiveSceneId

Source/Runtime/Engine/Public/PrimitiveSceneDesc.h, строка 56 · function

```
FPrimitiveComponentId FPrimitiveSceneDesc::GetPrimitiveSceneId() const
```

AST · строки 56–56

```
56 Возвращает PrimitiveSceneData->PrimitiveSceneId
```

<a id="sym-1382528"></a>

## FPrimitiveSceneDesc::GetLODParentId

Source/Runtime/Engine/Public/PrimitiveSceneDesc.h, строка 57 · function

```
FPrimitiveComponentId FPrimitiveSceneDesc::GetLODParentId() const
```

AST · строки 57–57

```
57 Возвращает LodParentComponentId
```

<a id="sym-1382529"></a>

## FPrimitiveSceneDesc::GetLightingAttachmentId

Source/Runtime/Engine/Public/PrimitiveSceneDesc.h, строка 58 · function

```
FPrimitiveComponentId FPrimitiveSceneDesc::GetLightingAttachmentId() const
```

AST · строки 58–58

```
58 Возвращает LightingAttachmentComponentId
```

<a id="sym-1382530"></a>

## FPrimitiveSceneDesc::SetLODParentId

Source/Runtime/Engine/Public/PrimitiveSceneDesc.h, строка 60 · function

```
void FPrimitiveSceneDesc::SetLODParentId(FPrimitiveComponentId Id)
```

Выполняет присваивание LodParentComponentId из Id. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–60

```
60 Записывает в LodParentComponentId значение Id
```

<a id="sym-1382531"></a>

## FPrimitiveSceneDesc::SetLightingAttachmentId

Source/Runtime/Engine/Public/PrimitiveSceneDesc.h, строка 61 · function

```
void FPrimitiveSceneDesc::SetLightingAttachmentId(FPrimitiveComponentId Id)
```

Выполняет присваивание LightingAttachmentComponentId из Id. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–61

```
61 Записывает в LightingAttachmentComponentId значение Id
```

<a id="sym-1382532"></a>

## FPrimitiveSceneDesc::GetLastSubmitTime

Source/Runtime/Engine/Public/PrimitiveSceneDesc.h, строка 64 · function

```
double FPrimitiveSceneDesc::GetLastSubmitTime()
```

AST · строки 64–64

```
64 Возвращает 0.0
```

<a id="sym-1382533"></a>

## FPrimitiveSceneDesc::SetLastSubmitTime

Source/Runtime/Engine/Public/PrimitiveSceneDesc.h, строка 67 · function

```
void FPrimitiveSceneDesc::SetLastSubmitTime(double InSubmitTime)
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-1382534"></a>

## FPrimitiveSceneDesc::GetMobility

Source/Runtime/Engine/Public/PrimitiveSceneDesc.h, строка 69 · function

```
EComponentMobility::Type FPrimitiveSceneDesc::GetMobility()
```

AST · строки 69–69

```
69 Возвращает Mobility
```

<a id="sym-1382535"></a>

## FPrimitiveSceneDesc::GetRenderMatrix

Source/Runtime/Engine/Public/PrimitiveSceneDesc.h, строка 70 · function

```
FMatrix FPrimitiveSceneDesc::GetRenderMatrix()
```

AST · строки 70–70

```
70 Возвращает RenderMatrix
```

<a id="sym-1382536"></a>

## FPrimitiveSceneDesc::GetRenderMatrix

Source/Runtime/Engine/Public/PrimitiveSceneDesc.h, строка 71 · function

```
const FMatrix & FPrimitiveSceneDesc::GetRenderMatrix() const
```

Границы Ctags · строки 71–71

```
71 Возвращает RenderMatrix
```

<a id="sym-1382537"></a>

## FPrimitiveSceneDesc::GetActorPositionForRenderer

Source/Runtime/Engine/Public/PrimitiveSceneDesc.h, строка 72 · function

```
FVector FPrimitiveSceneDesc::GetActorPositionForRenderer()
```

AST · строки 72–72

```
72 Возвращает AttachmentRootPosition
```

<a id="sym-1382538"></a>

## FPrimitiveSceneDesc::GetWorld

Source/Runtime/Engine/Public/PrimitiveSceneDesc.h, строка 76 · function

```
UWorld * FPrimitiveSceneDesc::GetWorld()
```

AST · строки 76–76

```
76 Возвращает World
```

<a id="sym-1382539"></a>

## FPrimitiveSceneDesc::GetBounds

Source/Runtime/Engine/Public/PrimitiveSceneDesc.h, строка 80 · function

```
FBoxSphereBounds FPrimitiveSceneDesc::GetBounds()
```

AST · строки 80–80

```
80 Возвращает Bounds
```

<a id="sym-1382540"></a>

## FPrimitiveSceneDesc::GetLocalBounds

Source/Runtime/Engine/Public/PrimitiveSceneDesc.h, строка 81 · function

```
FBoxSphereBounds FPrimitiveSceneDesc::GetLocalBounds()
```

AST · строки 81–81

```
81 Возвращает LocalBounds
```

<a id="sym-1382541"></a>

## FPrimitiveSceneDesc::GetSceneProxy

Source/Runtime/Engine/Public/PrimitiveSceneDesc.h, строка 83 · function

```
FPrimitiveSceneProxy * FPrimitiveSceneDesc::GetSceneProxy() const
```

AST · строки 83–90

```
85 Если (PrimitiveSceneData)
87   Возвращает PrimitiveSceneData->SceneProxy
89 Возвращает SceneProxy
```

<a id="sym-1382542"></a>

## FPrimitiveSceneDesc::GetSceneProxyDesc

Source/Runtime/Engine/Public/PrimitiveSceneDesc.h, строка 92 · function

```
FPrimitiveSceneProxyDesc * FPrimitiveSceneDesc::GetSceneProxyDesc()
```

AST · строки 92–92

```
92 Возвращает ProxyDesc
```

<a id="sym-1382543"></a>

## FPrimitiveSceneDesc::GetSceneData

Source/Runtime/Engine/Public/PrimitiveSceneDesc.h, строка 93 · function

```
FPrimitiveSceneInfoData & FPrimitiveSceneDesc::GetSceneData()
```

Границы Ctags · строки 93–93

```
93 Возвращает *PrimitiveSceneData
```

<a id="sym-1382544"></a>

## FPrimitiveSceneDesc::ReleaseSceneProxy

Source/Runtime/Engine/Public/PrimitiveSceneDesc.h, строка 95 · function

```
void FPrimitiveSceneDesc::ReleaseSceneProxy()
```

AST · строки 95–102

```
97 Записывает в SceneProxy значение nullptr
98 Если (PrimitiveSceneData)
100   Записывает в PrimitiveSceneData->SceneProxy значение nullptr
```

<a id="sym-1382545"></a>

## FPrimitiveSceneDesc::GetPrimitiveComponentInterface

Source/Runtime/Engine/Public/PrimitiveSceneDesc.h, строка 104 · function

```
IPrimitiveComponent * FPrimitiveSceneDesc::GetPrimitiveComponentInterface()
```

AST · строки 104–104

```
104 Возвращает PrimitiveComponentInterface
```

<a id="sym-1382546"></a>

## FPrimitiveSceneDesc::GetPrimitiveComponentInterface

Source/Runtime/Engine/Public/PrimitiveSceneDesc.h, строка 105 · function

```
const IPrimitiveComponent * FPrimitiveSceneDesc::GetPrimitiveComponentInterface() const
```

AST · строки 105–105

```
105 Возвращает PrimitiveComponentInterface
```

<a id="sym-1382547"></a>

## FPrimitiveSceneDesc::GetOutermost

Source/Runtime/Engine/Public/PrimitiveSceneDesc.h, строка 107 · function

```
UPackage * FPrimitiveSceneDesc::GetOutermost() const
```

Возвращает результат PrimitiveUObject->GetOutermost без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает PrimitiveUObject->GetOutermost()
```

<a id="sym-1382548"></a>

## FInstancedStaticMeshSceneDesc::FInstancedStaticMeshSceneDesc

Source/Runtime/Engine/Public/PrimitiveSceneDesc.h, строка 112 · function

```
FInstancedStaticMeshSceneDesc::FInstancedStaticMeshSceneDesc(FPrimitiveSceneDesc & InPrimitiveSceneDesc)
```

AST · строки 112–115

```
112 Инициализирует — : PrimitiveSceneDesc(InPrimitiveSceneDesc)
114 Пустое тело функции.
```

<a id="sym-1382549"></a>

## FInstancedStaticMeshSceneDesc::operator FPrimitiveSceneDesc*

Source/Runtime/Engine/Public/PrimitiveSceneDesc.h, строка 117 · function

```
FInstancedStaticMeshSceneDesc::operator FPrimitiveSceneDesc*()
```

Применяет унарный оператор & к PrimitiveSceneDesc и возвращает результат.

Границы Ctags · строки 117–117

```
117 Возвращает &PrimitiveSceneDesc
```

<a id="sym-1382550"></a>

## FInstancedStaticMeshSceneDesc::GetSceneProxy

Source/Runtime/Engine/Public/PrimitiveSceneDesc.h, строка 118 · function

```
FPrimitiveSceneProxy * FInstancedStaticMeshSceneDesc::GetSceneProxy()
```

Возвращает результат PrimitiveSceneDesc.GetSceneProxy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–118

```
118 Возвращает PrimitiveSceneDesc.GetSceneProxy()
```

<a id="sym-1382551"></a>

## FInstancedStaticMeshSceneDesc::GetBounds

Source/Runtime/Engine/Public/PrimitiveSceneDesc.h, строка 119 · function

```
FBoxSphereBounds FInstancedStaticMeshSceneDesc::GetBounds()
```

Возвращает результат PrimitiveSceneDesc.GetBounds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает PrimitiveSceneDesc.GetBounds()
```

<a id="sym-1382552"></a>

## FInstancedStaticMeshSceneDesc::GetLocalBounds

Source/Runtime/Engine/Public/PrimitiveSceneDesc.h, строка 120 · function

```
FBoxSphereBounds FInstancedStaticMeshSceneDesc::GetLocalBounds()
```

Возвращает результат PrimitiveSceneDesc.GetLocalBounds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает PrimitiveSceneDesc.GetLocalBounds()
```

<a id="sym-1382553"></a>

## FInstancedStaticMeshSceneDesc::GetStaticMesh

Source/Runtime/Engine/Public/PrimitiveSceneDesc.h, строка 128 · function

```
UStaticMesh * FInstancedStaticMeshSceneDesc::GetStaticMesh()
```

AST · строки 128–128

```
128 Вызывает check(StaticMesh)
128 Возвращает StaticMesh
```

<a id="sym-1382554"></a>

## FAttachmentCounter::UE_NONCOPYABLE

Source/Runtime/Engine/Public/PrimitiveSceneInfoData.h, строка 22 · prototype

```
FAttachmentCounter::UE_NONCOPYABLE(FAttachmentCounter)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1382555"></a>

## FAttachmentCounter::FAttachmentCounter

Source/Runtime/Engine/Public/PrimitiveSceneInfoData.h, строка 24 · prototype

```
AUTORTFM_OPEN FAttachmentCounter::FAttachmentCounter()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1382556"></a>

## FAttachmentCounter::Increment

Source/Runtime/Engine/Public/PrimitiveSceneInfoData.h, строка 27 · function

```
void FAttachmentCounter::Increment()
```

AST с фрагментами · строки 27–40

```
31 Операция — UE_AUTORTFM_OPEN { Payload->Payload++; }
36 Вложенное определение — UE_AUTORTFM_ONABORT(this)
39 Операция — ;
```

<a id="sym-1382557"></a>

## FAttachmentCounter::Decrement

Source/Runtime/Engine/Public/PrimitiveSceneInfoData.h, строка 42 · function

```
void FAttachmentCounter::Decrement()
```

AST · строки 42–47

```
45 Вызывает AutoRTFM::UnreachableIfClosed("Should only be decremented on the render thread in the open")
46 Операция — Payload->Payload--
```

<a id="sym-1382558"></a>

## FAttachmentCounter::GetValue

Source/Runtime/Engine/Public/PrimitiveSceneInfoData.h, строка 49 · function

```
int32 FAttachmentCounter::GetValue() const
```

AST с фрагментами · строки 49–59

```
51 Объявляет — int32 Result = 0;
53 Операция — UE_AUTORTFM_OPEN { Result = Payload->Payload; }
58 Возвращает Result
```

<a id="sym-1382559"></a>

## FAttachmentCounter::Increment

Source/Runtime/Engine/Public/PrimitiveSceneInfoData.h, строка 75 · function

```
void FAttachmentCounter::Increment()
```

AST · строки 75–79

```
78 Операция — Payload++
```

<a id="sym-1382560"></a>

## FAttachmentCounter::Decrement

Source/Runtime/Engine/Public/PrimitiveSceneInfoData.h, строка 81 · function

```
void FAttachmentCounter::Decrement()
```

AST · строки 81–85

```
84 Операция — Payload--
```

<a id="sym-1382561"></a>

## FAttachmentCounter::GetValue

Source/Runtime/Engine/Public/PrimitiveSceneInfoData.h, строка 87 · function

```
int32 FAttachmentCounter::GetValue() const
```

AST · строки 87–90

```
89 Возвращает Payload
```

<a id="sym-1382562"></a>

## FPrimitiveSceneInfoData::SetLastRenderTime

Source/Runtime/Engine/Public/PrimitiveSceneInfoData.h, строка 159 · prototype

```
void FPrimitiveSceneInfoData::SetLastRenderTime(float InLastRenderTime,bool bUpdateLastRenderTimeOnScreen) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347229)

<a id="sym-1382563"></a>

## FPrimitiveSceneInfoData::GetLastRenderTime

Source/Runtime/Engine/Public/PrimitiveSceneInfoData.h, строка 161 · function

```
float FPrimitiveSceneInfoData::GetLastRenderTime() const
```

AST с фрагментами · строки 161–166

```
163 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return LastRenderTime.load(std::memory_order_relaxed);
165 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1382564"></a>

## FPrimitiveSceneInfoData::SetLastRenderTime

Source/Runtime/Engine/Public/PrimitiveSceneInfoData.h, строка 168 · function

```
void FPrimitiveSceneInfoData::SetLastRenderTime(float InTime) const
```

AST с фрагментами · строки 168–173

```
170 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS LastRenderTime.store(InTime, std::memory_order_relaxed);
172 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1382565"></a>

## FPrimitiveSceneInfoData::GetLastRenderTimeOnScreen

Source/Runtime/Engine/Public/PrimitiveSceneInfoData.h, строка 175 · function

```
float FPrimitiveSceneInfoData::GetLastRenderTimeOnScreen() const
```

AST с фрагментами · строки 175–180

```
177 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return LastRenderTimeOnScreen.load(std::memory_order_relaxed);
179 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1382566"></a>

## FPrimitiveSceneInfoData::SetLastRenderTimeOnScreen

Source/Runtime/Engine/Public/PrimitiveSceneInfoData.h, строка 182 · function

```
void FPrimitiveSceneInfoData::SetLastRenderTimeOnScreen(float InTime) const
```

AST с фрагментами · строки 182–187

```
184 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS LastRenderTimeOnScreen.store(InTime, std::memory_order_relaxed);
186 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1382567"></a>

## FPrimitiveSceneInfoData::FPrimitiveSceneInfoData

Source/Runtime/Engine/Public/PrimitiveSceneInfoData.h, строка 196 · function

```
FPrimitiveSceneInfoData::FPrimitiveSceneInfoData()
```

AST · строки 196–200

```
197 Инициализирует — : bAlwaysVisible(false)
199 Записывает в PrimitiveSceneId.PrimIDValue значение AutoRTFM::Open([] { return NextPrimitiveId.Increment(); })
```

<a id="sym-1382568"></a>

## FPrimitiveSceneInfoData::FPrimitiveSceneInfoData::__anon578bf10e0102

Source/Runtime/Engine/Public/PrimitiveSceneInfoData.h, строка 199 · function

```
FPrimitiveSceneInfoData::FPrimitiveSceneInfoData::__anon578bf10e0102
```

Лямбда AST · строки 199–199

```
199 Захват лямбды — []
199 Возвращает NextPrimitiveId.Increment()
```

<a id="sym-1382569"></a>

## FDesiredLODLevel::CreateFixed

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 70 · function

```
FDesiredLODLevel FDesiredLODLevel::CreateFixed(uint8 LOD)
```

Возвращает результат FDesiredLODLevel с аргументами LOD, EType::Fixed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает FDesiredLODLevel(LOD, EType::Fixed)
```

<a id="sym-1382570"></a>

## FDesiredLODLevel::CreateFirst

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 75 · function

```
FDesiredLODLevel FDesiredLODLevel::CreateFirst(uint8 LOD)
```

Возвращает результат FDesiredLODLevel с аргументами LOD, EType::First. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает FDesiredLODLevel(LOD, EType::First)
```

<a id="sym-1382571"></a>

## FDesiredLODLevel::FDesiredLODLevel

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 80 · function

```
FDesiredLODLevel::FDesiredLODLevel(uint8 InLOD,EType InType)
```

AST · строки 80–83

```
81 Инициализирует — : LOD(InLOD) , Type(InType)
83 Пустое тело функции.
```

<a id="sym-1382572"></a>

## FDesiredLODLevel::IsFixed

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 85 · function

```
bool FDesiredLODLevel::IsFixed() const
```

Результат определяет оператор == для левого операнда Type и правого операнда EType::Fixed.

AST · строки 85–85

```
85 Возвращает Type == EType::Fixed
```

<a id="sym-1382573"></a>

## FDesiredLODLevel::IsFirst

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 86 · function

```
bool FDesiredLODLevel::IsFirst() const
```

Результат определяет оператор == для левого операнда Type и правого операнда EType::First.

AST · строки 86–86

```
86 Возвращает Type == EType::First
```

<a id="sym-1382574"></a>

## FSimpleLightId::FSimpleLightId

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 101 · function

```
FSimpleLightId::FSimpleLightId()
```

AST · строки 101–104

```
102 Инициализирует — : LocalId(INDEX_NONE) , SourcePrimitiveId(INDEX_NONE)
104 Пустое тело функции.
```

<a id="sym-1382575"></a>

## FSimpleLightId::FSimpleLightId

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 106 · function

```
FSimpleLightId::FSimpleLightId(int32 InLocalId,int32 InSourcePrimitiveId)
```

AST · строки 106–109

```
107 Инициализирует — : LocalId(InLocalId) , SourcePrimitiveId(InSourcePrimitiveId)
109 Пустое тело функции.
```

<a id="sym-1382576"></a>

## FSimpleLightId::operator ==

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 111 · function

```
bool FSimpleLightId::operator ==(FSimpleLightId Other) const
```

Результат определяет оператор == для левого операнда Other.Packed и правого операнда Packed.

AST · строки 111–114

```
113 Возвращает Other.Packed == Packed
```

<a id="sym-1382577"></a>

## FSimpleLightId::IsValid

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 116 · function

```
bool FSimpleLightId::IsValid() const
```

AST · строки 116–119

```
118 Возвращает LocalId != INDEX_NONE && SourcePrimitiveId != INDEX_NONE
```

<a id="sym-1382578"></a>

## GetTypeHash

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 122 · function

```
uint32 GetTypeHash(FSimpleLightId In)
```

Возвращает результат GetTypeHash с аргументами In.Packed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает GetTypeHash(In.Packed)
```

<a id="sym-1382579"></a>

## FSimpleLightArray::GetViewDependentData

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 182 · function

```
const FSimpleLightPerViewEntry & FSimpleLightArray::GetViewDependentData(int32 LightIndex,int32 ViewIndex,int32 NumViews) const
```

Границы Ctags · строки 182–199

```
185 Если (InstanceData.Num() == PerViewData.Num())
187   Вызывает check(InstancePerViewDataIndices.Num() == 0)
188   Возвращает PerViewData[LightIndex]
190 Иначе
192   Вызывает check(InstancePerViewDataIndices.Num() == InstanceData.Num())
195   Объявляет — FSimpleLightInstacePerViewIndexData PerViewIndex = InstancePerViewDataIndices[LightIndex];
196   Объявляет — const int32 PerViewDataIndex = PerViewIndex.PerViewIndex + ( PerViewIndex.bHasPerViewData ? ViewIndex : 0 );
197   Возвращает PerViewData[PerViewDataIndex]
```

<a id="sym-1382580"></a>

## FHeightfieldComponentDescription::FHeightfieldComponentDescription

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 217 · function

```
FHeightfieldComponentDescription::FHeightfieldComponentDescription(const FMatrix & InLocalToWorld,uint32 InGPUSceneInstanceIndex)
```

AST · строки 217–221

```
217 Инициализирует — : LocalToWorld(InLocalToWorld), GPUSceneInstanceIndex(InGPUSceneInstanceIndex), VisibilityChannel(-1)
221 Пустое тело функции.
```

<a id="sym-1382581"></a>

## ShouldOptimizedWPOAffectNonNaniteShaderSelection

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 224 · prototype

```
bool ShouldOptimizedWPOAffectNonNaniteShaderSelection()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347238)

<a id="sym-1382582"></a>

## IsAllowingApproximateOcclusionQueries

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 225 · prototype

```
bool IsAllowingApproximateOcclusionQueries()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347237)

<a id="sym-1382583"></a>

## CacheShadowDepthsFromPrimitivesUsingWPO

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 226 · prototype

```
bool CacheShadowDepthsFromPrimitivesUsingWPO()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347239)

<a id="sym-1382584"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 268 · prototype

```
ENUM_CLASS_FLAGS(ERayTracingPrimitiveFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1382585"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 285 · prototype

```
ENUM_CLASS_FLAGS(ERayTracingProxyType)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1382586"></a>

## FPrimitiveSceneProxy::FPrimitiveSceneProxy

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 296 · prototype

```
FPrimitiveSceneProxy::FPrimitiveSceneProxy(const UPrimitiveComponent * InComponent,FName ResourceName=NAME_None)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347256)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1382587"></a>

## FPrimitiveSceneProxy::FPrimitiveSceneProxy

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 297 · prototype

```
FPrimitiveSceneProxy::FPrimitiveSceneProxy(const FPrimitiveSceneProxyDesc & InDesc,FName ResourceName=NAME_None)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347257)

<a id="sym-1382588"></a>

## FPrimitiveSceneProxy::FPrimitiveSceneProxy

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 300 · prototype

```
FPrimitiveSceneProxy::FPrimitiveSceneProxy()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347251)

Комментарий исходника

```
Remaining constructors, and assignment operators.
```

<a id="sym-1382589"></a>

## FPrimitiveSceneProxy::FPrimitiveSceneProxy

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 301 · prototype

```
FPrimitiveSceneProxy::FPrimitiveSceneProxy(FPrimitiveSceneProxy const &)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347252)

<a id="sym-1382590"></a>

## FPrimitiveSceneProxy::FPrimitiveSceneProxy

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 302 · prototype

```
FPrimitiveSceneProxy::FPrimitiveSceneProxy(FPrimitiveSceneProxy &&)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347253)

<a id="sym-1382591"></a>

## FPrimitiveSceneProxy::operator =

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 303 · prototype

```
FPrimitiveSceneProxy & FPrimitiveSceneProxy::operator =(const FPrimitiveSceneProxy &)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347254)

<a id="sym-1382592"></a>

## FPrimitiveSceneProxy::operator =

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 304 · prototype

```
FPrimitiveSceneProxy & FPrimitiveSceneProxy::operator =(FPrimitiveSceneProxy &&)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347255)

<a id="sym-1382593"></a>

## FPrimitiveSceneProxy::~FPrimitiveSceneProxy

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 306 · prototype

```
FPrimitiveSceneProxy::~FPrimitiveSceneProxy()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347261)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-1382594"></a>

## FPrimitiveSceneProxy::GetTypeHash

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 309 · prototype

```
SIZE_T FPrimitiveSceneProxy::GetTypeHash() const
```

Явное объявление · строки 309–309

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1382595"></a>

## FPrimitiveSceneProxy::SetSelection_GameThread

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 317 · prototype

```
void FPrimitiveSceneProxy::SetSelection_GameThread(const bool bInParentSelected,const bool bInIndividuallySelected=false)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347281)

Комментарий исходника

```
Updates selection for the primitive proxy. This simply sends a message to the rendering thread to call SetSelection_RenderThread.
This is called in the game thread as selection is toggled.
@param bInParentSelected - true if the parent actor is selected in the editor
@param bInIndividuallySelected - true if the component is selected in the editor directly
```

<a id="sym-1382596"></a>

## FPrimitiveSceneProxy::SetLevelInstanceEditingState_GameThread

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 324 · prototype

```
void FPrimitiveSceneProxy::SetLevelInstanceEditingState_GameThread(const bool bInEditingState)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347284)

Комментарий исходника

```
Updates the LevelInstance editing state for the primitive proxy. This simply sends a message to the rendering thread to call SetLevelInstanceEditingState_RenderThread.
This is called in the game thread when the object enters/leaves LevelInstance levels.
@param bInEditingState - true if the parent actor belongs to an editing LevelInstance sublevel
```

<a id="sym-1382597"></a>

## FPrimitiveSceneProxy::SetHovered_GameThread

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 331 · prototype

```
void FPrimitiveSceneProxy::SetHovered_GameThread(const bool bInHovered)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347297)

Комментарий исходника

```
Updates hover state for the primitive proxy. This simply sends a message to the rendering thread to call SetHovered_RenderThread.
This is called in the game thread as hover state changes
@param bInHovered - true if the parent actor is hovered
```

<a id="sym-1382598"></a>

## FPrimitiveSceneProxy::SetLightingChannels_GameThread

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 336 · prototype

```
void FPrimitiveSceneProxy::SetLightingChannels_GameThread(FLightingChannels LightingChannels)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347299)

Комментарий исходника

```
Updates the lighting channels for the primitive proxy.
```

<a id="sym-1382599"></a>

## FPrimitiveSceneProxy::SetHiddenEdViews_GameThread

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 341 · prototype

```
void FPrimitiveSceneProxy::SetHiddenEdViews_GameThread(uint64 InHiddenEditorViews)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347309)

Комментарий исходника

```
Updates the hidden editor view visibility map on the game thread which just enqueues a command on the render thread
```

<a id="sym-1382600"></a>

## FPrimitiveSceneProxy::SetIsBeingMovedByEditor_GameThread

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 347 · prototype

```
void FPrimitiveSceneProxy::SetIsBeingMovedByEditor_GameThread(bool bIsBeingMoved)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347312)

Комментарий исходника

```
Enqueue and update for the render thread to notify it that the editor is currently moving the owning component with gizmos.
```

<a id="sym-1382601"></a>

## FPrimitiveSceneProxy::SetSelectionOverride_GameThread

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 352 · prototype

```
void FPrimitiveSceneProxy::SetSelectionOverride_GameThread(bool bForceSelection)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347314)

Комментарий исходника

```
Force the proxy to render as though it is selected. Shows outlines and overlays.
```

<a id="sym-1382602"></a>

## FPrimitiveSceneProxy::SetSelectionOutlineColorIndex_GameThread

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 357 · prototype

```
void FPrimitiveSceneProxy::SetSelectionOutlineColorIndex_GameThread(uint8 ColorIndex)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347316)

Комментарий исходника

```
Enqueue updated selection outline color for the render thread to use.
```

<a id="sym-1382603"></a>

## FPrimitiveSceneProxy::SetOverlayColor_GameThread

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 362 · prototype

```
void FPrimitiveSceneProxy::SetOverlayColor_GameThread(FColor OverlayColor)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347318)

Комментарий исходника

```
Enqueue updated overlay color for the render thread to use.
```

<a id="sym-1382604"></a>

## FPrimitiveSceneProxy::SetPrimitiveColor_GameThread

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 369 · prototype

```
void FPrimitiveSceneProxy::SetPrimitiveColor_GameThread(const FLinearColor & InPrimitiveColor)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347320)

Комментарий исходника

```
Enqueue and update for the render thread to notify it that the primitive color changed.
```

<a id="sym-1382605"></a>

## FPrimitiveSceneProxy::ResetSceneVelocity_GameThread

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 373 · prototype

```
void FPrimitiveSceneProxy::ResetSceneVelocity_GameThread()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347322)

Комментарий исходника

```
Enqueue and update for the render thread to remove the velocity data for this component from the scene.
```

<a id="sym-1382606"></a>

## FPrimitiveSceneProxy::SetEvaluateWorldPositionOffset_GameThread

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 376 · prototype

```
void FPrimitiveSceneProxy::SetEvaluateWorldPositionOffset_GameThread(bool bEvaluate)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347324)

Комментарий исходника

```
Enqueue updated setting for evaluation of World Position Offset.
```

<a id="sym-1382607"></a>

## FPrimitiveSceneProxy::SetWorldPositionOffsetDisableDistance_GameThread

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 378 · function

```
void FPrimitiveSceneProxy::SetWorldPositionOffsetDisableDistance_GameThread(int32 NewValue)
```

AST · строки 378–378

```
378 Пустое тело функции.
```

<a id="sym-1382608"></a>

## FPrimitiveSceneProxy::SetInstanceCullDistance_RenderThread

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 380 · function

```
void FPrimitiveSceneProxy::SetInstanceCullDistance_RenderThread(float StartCullDistance,float EndCullDistance)
```

AST · строки 380–380

```
380 Пустое тело функции.
```

<a id="sym-1382609"></a>

## FPrimitiveSceneProxy::IsShown

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 383 · prototype

```
bool FPrimitiveSceneProxy::IsShown(const FSceneView * View) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347330)

Комментарий исходника

```
@return True if the primitive is visible in the given View.
```

<a id="sym-1382610"></a>

## FPrimitiveSceneProxy::IsShadowCast

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 386 · prototype

```
bool FPrimitiveSceneProxy::IsShadowCast(const FSceneView * View) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347331)

Комментарий исходника

```
@return True if the primitive is casting a shadow.
```

<a id="sym-1382611"></a>

## FPrimitiveSceneProxy::RenderBounds

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 389 · prototype

```
void FPrimitiveSceneProxy::RenderBounds(FPrimitiveDrawInterface * PDI,const FEngineShowFlags & EngineShowFlags,const FBoxSphereBounds & Bounds,bool bRenderInEditor) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347333)

Комментарий исходника

```
Helper for components that want to render bounds.
```

<a id="sym-1382612"></a>

## FPrimitiveSceneProxy::VerifyUsedMaterial

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 392 · prototype

```
bool FPrimitiveSceneProxy::VerifyUsedMaterial(const class FMaterialRenderProxy * MaterialRenderProxy) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347334)

Комментарий исходника

```
Verifies that a material used for rendering was present in the component's GetUsedMaterials list.
```

<a id="sym-1382613"></a>

## FPrimitiveSceneProxy::GetLOD

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 395 · function

```
int32 FPrimitiveSceneProxy::GetLOD(const FSceneView * View) const
```

AST · строки 395–395

```
395 Возвращает INDEX_NONE
```

<a id="sym-1382614"></a>

## FPrimitiveSceneProxy::CreateHitProxies

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 415 · prototype

```
HHitProxy * FPrimitiveSceneProxy::CreateHitProxies(UPrimitiveComponent * Component,TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347262)

Комментарий исходника

```
Creates the hit proxies are used when DrawDynamicElements is called.
Called in the game thread.
@param OutHitProxies - Hit proxes which are created should be added to this array.
@return The hit proxy to use by default for elements drawn by DrawDynamicElements.
```

<a id="sym-1382615"></a>

## FPrimitiveSceneProxy::CreateHitProxies

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 423 · prototype

```
HHitProxy * FPrimitiveSceneProxy::CreateHitProxies(IPrimitiveComponent * ComponentInterface,TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347263)

Комментарий исходника

```
Creates the hit proxies are used when DrawDynamicElements is called.
Called in the game thread.
@param OutHitProxies - Hit proxes which are created should be added to this array.
@return The hit proxy to use by default for elements drawn by DrawDynamicElements.
```

<a id="sym-1382616"></a>

## FPrimitiveSceneProxy::GetCustomHitProxyIdBuffer

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 432 · function

```
const FColorVertexBuffer * FPrimitiveSceneProxy::GetCustomHitProxyIdBuffer() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 432–432

```
432 Возвращает nullptr
```

<a id="sym-1382617"></a>

## FPrimitiveSceneProxy::DrawStaticElements

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 439 · function

```
void FPrimitiveSceneProxy::DrawStaticElements(FStaticPrimitiveDrawInterface * PDI)
```

AST · строки 439–439

```
439 Пустое тело функции.
```

<a id="sym-1382618"></a>

## FPrimitiveSceneProxy::GetMeshDescription

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 442 · function

```
void FPrimitiveSceneProxy::GetMeshDescription(int32 LODIndex,TArray<FMeshBatch> & OutMeshElements) const
```

AST · строки 442–442

```
442 Пустое тело функции.
```

<a id="sym-1382619"></a>

## FPrimitiveSceneProxy::GetShadowShapes

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 445 · function

```
void FPrimitiveSceneProxy::GetShadowShapes(FVector PreViewTranslation,TArray<FCapsuleShape3f> & OutCapsuleShapes) const
```

AST · строки 445–445

```
445 Пустое тело функции.
```

<a id="sym-1382620"></a>

## FPrimitiveSceneProxy::IsCullingReversedByComponent

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 447 · function

```
bool FPrimitiveSceneProxy::IsCullingReversedByComponent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 447–447

```
447 Возвращает false
```

<a id="sym-1382621"></a>

## FPrimitiveSceneProxy::IsRayTracingRelevant

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 451 · function

```
bool FPrimitiveSceneProxy::IsRayTracingRelevant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 451–451

```
451 Возвращает false
```

<a id="sym-1382622"></a>

## FPrimitiveSceneProxy::IsRayTracingStaticRelevant

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 452 · function

```
bool FPrimitiveSceneProxy::IsRayTracingStaticRelevant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 452–452

```
452 Возвращает false
```

<a id="sym-1382623"></a>

## FPrimitiveSceneProxy::HasRayTracingRepresentation

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 455 · function

```
bool FPrimitiveSceneProxy::HasRayTracingRepresentation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 455–455

```
455 Возвращает false
```

<a id="sym-1382624"></a>

## FPrimitiveSceneProxy::GetDynamicRayTracingInstances

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 458 · function

```
void FPrimitiveSceneProxy::GetDynamicRayTracingInstances(class FRayTracingInstanceCollector & Collector)
```

AST · строки 458–458

```
458 Пустое тело функции.
```

<a id="sym-1382625"></a>

## FPrimitiveSceneProxy::GetStaticRayTracingGeometries

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 460 · function

```
TArray<FRayTracingGeometry * > FPrimitiveSceneProxy::GetStaticRayTracingGeometries() const
```

AST · строки 460–460

```
460 Возвращает {}
```

<a id="sym-1382626"></a>

## FPrimitiveSceneProxy::GetRayTracingPrimitiveFlags

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 462 · prototype

```
ERayTracingPrimitiveFlags FPrimitiveSceneProxy::GetRayTracingPrimitiveFlags()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347341)

<a id="sym-1382627"></a>

## FPrimitiveSceneProxy::GetStaticRayTracingInstances

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 463 · prototype

```
void FPrimitiveSceneProxy::GetStaticRayTracingInstances(struct FStaticRayTracingInstances & OutRayTracingInstances)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347342)

<a id="sym-1382628"></a>

## FPrimitiveSceneProxy::GetCachedRayTracingInstance

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 470 · prototype

```
ERayTracingPrimitiveFlags FPrimitiveSceneProxy::GetCachedRayTracingInstance(struct FRayTracingInstance & OutRayTracingInstance)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347343)

Комментарий исходника

```
Gathers static ray tracing primitives from this proxy. 
Fields of the instances can be partially filled, depending on what is desired to be cached, which is described in the returned flags
```

<a id="sym-1382629"></a>

## FPrimitiveSceneProxy::GetCoarseMeshStreamingHandle

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 476 · function

```
Nanite::CoarseMeshStreamingHandle FPrimitiveSceneProxy::GetCoarseMeshStreamingHandle() const
```

AST · строки 476–476

```
476 Возвращает INDEX_NONE
```

<a id="sym-1382630"></a>

## FPrimitiveSceneProxy::GetRayTracingGeometryGroupHandle

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 479 · function

```
RayTracing::FGeometryGroupHandle FPrimitiveSceneProxy::GetRayTracingGeometryGroupHandle() const
```

AST · строки 479–479

```
479 Возвращает {}
```

<a id="sym-1382631"></a>

## FPrimitiveSceneProxy::GetRayTracingProxyType

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 482 · prototype

```
ERayTracingProxyType FPrimitiveSceneProxy::GetRayTracingProxyType() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347344)

Комментарий исходника

```
@return The handle of the ray tracing geometry group used by this primitive
```

<a id="sym-1382632"></a>

## FPrimitiveSceneProxy::GetRaytracingVFAttributeData

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 484 · function

```
FRaytracingVFAttributeData FPrimitiveSceneProxy::GetRaytracingVFAttributeData(const FSceneView * View)
```

AST · строки 484–484

```
484 Возвращает {}
```

<a id="sym-1382633"></a>

## FPrimitiveSceneProxy::GetStreamableRenderAssetInfo

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 487 · function

```
void FPrimitiveSceneProxy::GetStreamableRenderAssetInfo(const FBoxSphereBounds & PrimitiveBounds,TArray<struct FStreamingRenderAssetPrimitiveInfo> & StreamableRenderAssets) const
```

AST · строки 487–487

```
487 Вызывает check(IsSupportingStreamableRenderAssetsGathering())
```

<a id="sym-1382634"></a>

## FPrimitiveSceneProxy::IsSupportingStreamableRenderAssetsGathering

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 488 · function

```
bool FPrimitiveSceneProxy::IsSupportingStreamableRenderAssetsGathering() const
```

AST · строки 488–488

```
488 Возвращает bImplementsStreamableAssetGathering
```

<a id="sym-1382635"></a>

## FPrimitiveSceneProxy::CanApplyStreamableRenderAssetScaleFactor

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 489 · function

```
bool FPrimitiveSceneProxy::CanApplyStreamableRenderAssetScaleFactor() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 489–489

```
489 Возвращает false
```

<a id="sym-1382636"></a>

## FPrimitiveSceneProxy::IsForceMipStreaming

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 490 · function

```
bool FPrimitiveSceneProxy::IsForceMipStreaming() const
```

AST · строки 490–490

```
490 Возвращает bForceMipStreaming
```

<a id="sym-1382637"></a>

## FPrimitiveSceneProxy::GetDynamicMeshElements

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 504 · function

```
void FPrimitiveSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,class FMeshElementCollector & Collector) const
```

AST · строки 504–504

```
504 Пустое тело функции.
```

<a id="sym-1382638"></a>

## FPrimitiveSceneProxy::GetMeshCardRepresentation

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 506 · function

```
const class FCardRepresentationData * FPrimitiveSceneProxy::GetMeshCardRepresentation() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 506–506

```
506 Возвращает nullptr
```

<a id="sym-1382639"></a>

## FPrimitiveSceneProxy::GetMeshCardsToWorld

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 508 · prototype

```
FMatrix FPrimitiveSceneProxy::GetMeshCardsToWorld(int32 InstanceIndex) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347265)

<a id="sym-1382640"></a>

## FPrimitiveSceneProxy::ApplyViewDependentMeshArguments

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 516 · function

```
void FPrimitiveSceneProxy::ApplyViewDependentMeshArguments(const FSceneView & View,FMeshBatch & ViewDependentMeshBatch) const
```

Границы Ctags · строки 516–516

```
516 Пустое тело функции.
```

<a id="sym-1382641"></a>

## FPrimitiveSceneProxy::GetOcclusionQueries

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 523 · function

```
const TArray<FBoxSphereBounds> * FPrimitiveSceneProxy::GetOcclusionQueries(const FSceneView * View) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 523–526

```
525 Возвращает nullptr
```

<a id="sym-1382642"></a>

## FPrimitiveSceneProxy::AcceptOcclusionResults

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 534 · function

```
void FPrimitiveSceneProxy::AcceptOcclusionResults(const FSceneView * View,TArray<bool> * Results,int32 ResultsStart,int32 NumResults)
```

AST · строки 534–534

```
534 Пустое тело функции.
```

<a id="sym-1382643"></a>

## FPrimitiveSceneProxy::GetViewRelevance

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 542 · prototype

```
FPrimitiveViewRelevance FPrimitiveSceneProxy::GetViewRelevance(const FSceneView * View) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347266)

Комментарий исходника

```
Determines the relevance of this primitive's elements to the given view.
Called in the rendering thread.
@param View - The view to determine relevance for.
@return The relevance of the primitive's elements to the view.
```

<a id="sym-1382644"></a>

## FPrimitiveSceneProxy::GatherSimpleLights

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 545 · function

```
void FPrimitiveSceneProxy::GatherSimpleLights(const FSceneViewFamily & ViewFamily,FSimpleLightArray & OutParticleLights) const
```

AST · строки 545–545

```
545 Пустое тело функции.
```

<a id="sym-1382645"></a>

## FPrimitiveSceneProxy::GetLightRelevance

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 554 · function

```
void FPrimitiveSceneProxy::GetLightRelevance(const FLightSceneProxy * LightSceneProxy,bool & bDynamic,bool & bRelevant,bool & bLightMapped,bool & bShadowMapped) const
```

AST · строки 554–561

```
557 Записывает в bDynamic значение true
558 Записывает в bRelevant значение true
559 Записывает в bLightMapped значение false
560 Записывает в bShadowMapped значение false
```

<a id="sym-1382646"></a>

## FPrimitiveSceneProxy::GetDistanceFieldAtlasData

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 563 · function

```
void FPrimitiveSceneProxy::GetDistanceFieldAtlasData(const class FDistanceFieldVolumeData * & OutDistanceFieldData,float & SelfShadowBias) const
```

AST · строки 563–567

```
565 Записывает в OutDistanceFieldData значение nullptr
566 Записывает в SelfShadowBias значение 0
```

<a id="sym-1382647"></a>

## FPrimitiveSceneProxy::HeightfieldHasPendingStreaming

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 569 · function

```
bool FPrimitiveSceneProxy::HeightfieldHasPendingStreaming() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 569–569

```
569 Возвращает false
```

<a id="sym-1382648"></a>

## FPrimitiveSceneProxy::StaticMeshHasPendingStreaming

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 571 · function

```
bool FPrimitiveSceneProxy::StaticMeshHasPendingStreaming() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 571–571

```
571 Возвращает false
```

<a id="sym-1382649"></a>

## FPrimitiveSceneProxy::GetHeightfieldRepresentation

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 573 · function

```
void FPrimitiveSceneProxy::GetHeightfieldRepresentation(UTexture2D * & OutHeightmapTexture,UTexture2D * & OutVisibilityTexture,FHeightfieldComponentDescription & OutDescription) const
```

AST · строки 573–577

```
575 Записывает в OutHeightmapTexture значение nullptr
576 Записывает в OutVisibilityTexture значение nullptr
```

<a id="sym-1382650"></a>

## FPrimitiveSceneProxy::GetSourceLandscapeComponentIds

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 579 · function

```
TConstArrayView<FPrimitiveComponentId> FPrimitiveSceneProxy::GetSourceLandscapeComponentIds() const
```

AST · строки 579–579

```
579 Возвращает {}
```

<a id="sym-1382651"></a>

## FPrimitiveSceneProxy::CreateRenderThreadResources

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 586 · function

```
void FPrimitiveSceneProxy::CreateRenderThreadResources(FRHICommandListBase & RHICmdList)
```

AST · строки 586–586

```
586 Пустое тело функции.
```

<a id="sym-1382652"></a>

## FPrimitiveSceneProxy::DestroyRenderThreadResources

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 593 · function

```
void FPrimitiveSceneProxy::DestroyRenderThreadResources()
```

AST · строки 593–593

```
593 Пустое тело функции.
```

<a id="sym-1382653"></a>

## FPrimitiveSceneProxy::OnDetachLight

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 598 · function

```
void FPrimitiveSceneProxy::OnDetachLight(const FLightSceneInfo * Light)
```

AST · строки 598–600

```
599 Пустое тело функции.
```

<a id="sym-1382654"></a>

## FPrimitiveSceneProxy::OnTransformChanged

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 606 · function

```
void FPrimitiveSceneProxy::OnTransformChanged(FRHICommandListBase & RHICmdList)
```

AST · строки 606–606

```
606 Пустое тело функции.
```

<a id="sym-1382655"></a>

## FPrimitiveSceneProxy::CanBeOccluded

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 611 · function

```
bool FPrimitiveSceneProxy::CanBeOccluded() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 611–614

```
613 Возвращает true
```

<a id="sym-1382656"></a>

## FPrimitiveSceneProxy::AllowInstanceCullingOcclusionQueries

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 620 · function

```
bool FPrimitiveSceneProxy::AllowInstanceCullingOcclusionQueries() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 620–623

```
622 Возвращает false
```

<a id="sym-1382657"></a>

## FPrimitiveSceneProxy::CanSkipRedundantTransformUpdates

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 629 · function

```
bool FPrimitiveSceneProxy::CanSkipRedundantTransformUpdates() const
```

AST с фрагментами · строки 629–634

```
631 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return bCanSkipRedundantTransformUpdates;
633 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1382658"></a>

## FPrimitiveSceneProxy::SetCanSkipRedundantTransformUpdates

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 640 · function

```
void FPrimitiveSceneProxy::SetCanSkipRedundantTransformUpdates(bool bCanSkip)
```

AST с фрагментами · строки 640–645

```
642 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bCanSkipRedundantTransformUpdates = bCanSkip;
644 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1382659"></a>

## FPrimitiveSceneProxy::IsUsingDistanceCullFade

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 650 · function

```
bool FPrimitiveSceneProxy::IsUsingDistanceCullFade() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 650–653

```
652 Возвращает false
```

<a id="sym-1382660"></a>

## FPrimitiveSceneProxy::HasSubprimitiveOcclusionQueries

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 658 · function

```
bool FPrimitiveSceneProxy::HasSubprimitiveOcclusionQueries() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 658–661

```
660 Возвращает false
```

<a id="sym-1382661"></a>

## FPrimitiveSceneProxy::ShowInBSPSplitViewmode

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 663 · function

```
bool FPrimitiveSceneProxy::ShowInBSPSplitViewmode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 663–666

```
665 Возвращает false
```

<a id="sym-1382662"></a>

## FPrimitiveSceneProxy::GetStaticDepthPriorityGroup

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 672 · function

```
ESceneDepthPriorityGroup FPrimitiveSceneProxy::GetStaticDepthPriorityGroup() const
```

AST · строки 672–676

```
674 Вызывает check(!HasViewDependentDPG())
675 Возвращает (ESceneDepthPriorityGroup)StaticDepthPriorityGroup
```

<a id="sym-1382663"></a>

## FPrimitiveSceneProxy::GetDepthPriorityGroup

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 684 · prototype

```
ESceneDepthPriorityGroup FPrimitiveSceneProxy::GetDepthPriorityGroup(const FSceneView * View) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347326)

Комментарий исходника

```
Determines the DPG to render the primitive in for the given view.
May be called regardless of the result of HasViewDependentDPG.
@param View - The view to determine the primitive's DPG for.
@return The DPG the primitive should be rendered in for the given view.
```

<a id="sym-1382664"></a>

## FPrimitiveSceneProxy::GetMemoryFootprint

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 687 · prototype

```
uint32 FPrimitiveSceneProxy::GetMemoryFootprint(void) const
```

Явное объявление · строки 687–687

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1382665"></a>

## FPrimitiveSceneProxy::GetAllocatedSize

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 688 · function

```
SIZE_T FPrimitiveSceneProxy::GetAllocatedSize(void) const
```

AST · строки 688–688

```
688 Возвращает ( Owners.GetAllocatedSize() )
```

<a id="sym-1382666"></a>

## FPrimitiveSceneProxy::SetCollisionEnabled_GameThread

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 695 · prototype

```
void FPrimitiveSceneProxy::SetCollisionEnabled_GameThread(const bool bNewEnabled)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347327)

Комментарий исходника

```
Set the collision flag on the scene proxy to enable/disable collision drawing

@param const bool bNewEnabled new state for collision drawing
```

<a id="sym-1382667"></a>

## FPrimitiveSceneProxy::SetCollisionEnabled_RenderThread

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 702 · prototype

```
void FPrimitiveSceneProxy::SetCollisionEnabled_RenderThread(const bool bNewEnabled)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347329)

Комментарий исходника

```
Set the collision flag on the scene proxy to enable/disable collision drawing (RENDER THREAD)

@param const bool bNewEnabled new state for collision drawing
```

<a id="sym-1382668"></a>

## FPrimitiveSceneProxy::SetCustomDepthEnabled_GameThread

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 709 · prototype

```
void FPrimitiveSceneProxy::SetCustomDepthEnabled_GameThread(const bool bInRenderCustomDepth)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347286)

Комментарий исходника

```
Set the custom depth enabled flag

@param the new value
```

<a id="sym-1382669"></a>

## FPrimitiveSceneProxy::SetCustomDepthEnabled_RenderThread

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 716 · prototype

```
void FPrimitiveSceneProxy::SetCustomDepthEnabled_RenderThread(const bool bInRenderCustomDepth)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347288)

Комментарий исходника

```
Set the custom depth enabled flag (RENDER THREAD)

@param the new value
```

<a id="sym-1382670"></a>

## FPrimitiveSceneProxy::SetCustomDepthStencilValue_GameThread

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 723 · prototype

```
void FPrimitiveSceneProxy::SetCustomDepthStencilValue_GameThread(const int32 InCustomDepthStencilValue)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347290)

Комментарий исходника

```
Set the custom depth stencil value

@param the new value
```

<a id="sym-1382671"></a>

## FPrimitiveSceneProxy::SetCustomDepthStencilValue_RenderThread

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 730 · prototype

```
void FPrimitiveSceneProxy::SetCustomDepthStencilValue_RenderThread(const int32 InCustomDepthStencilValue)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347292)

Комментарий исходника

```
Set the custom depth stencil value (RENDER THREAD)

@param the new value
```

<a id="sym-1382672"></a>

## FPrimitiveSceneProxy::SetDistanceFieldSelfShadowBias_RenderThread

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 732 · prototype

```
void FPrimitiveSceneProxy::SetDistanceFieldSelfShadowBias_RenderThread(float NewBias)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347293)

<a id="sym-1382673"></a>

## FPrimitiveSceneProxy::SetDrawDistance_RenderThread

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 734 · prototype

```
void FPrimitiveSceneProxy::SetDrawDistance_RenderThread(float MinDrawDistance,float MaxDrawDistance,float VirtualTextureMaxDrawDistance)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347294)

<a id="sym-1382674"></a>

## FPrimitiveSceneProxy::GetScene

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 737 · function

```
FSceneInterface & FPrimitiveSceneProxy::GetScene() const
```

Границы Ctags · строки 737–737

```
737 Возвращает *Scene
```

<a id="sym-1382675"></a>

## FPrimitiveSceneProxy::GetPrimitiveComponentId

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 738 · function

```
FPrimitiveComponentId FPrimitiveSceneProxy::GetPrimitiveComponentId() const
```

AST · строки 738–738

```
738 Возвращает PrimitiveComponentId
```

<a id="sym-1382676"></a>

## FPrimitiveSceneProxy::GetPrimitiveSceneInfo

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 739 · function

```
FPrimitiveSceneInfo * FPrimitiveSceneProxy::GetPrimitiveSceneInfo() const
```

AST · строки 739–739

```
739 Возвращает PrimitiveSceneInfo
```

<a id="sym-1382677"></a>

## FPrimitiveSceneProxy::GetLocalToWorld

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 740 · function

```
const FMatrix & FPrimitiveSceneProxy::GetLocalToWorld() const
```

Границы Ctags · строки 740–740

```
740 Возвращает LocalToWorld
```

<a id="sym-1382678"></a>

## FPrimitiveSceneProxy::IsLocalToWorldDeterminantNegative

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 741 · function

```
bool FPrimitiveSceneProxy::IsLocalToWorldDeterminantNegative() const
```

AST · строки 741–741

```
741 Возвращает bIsLocalToWorldDeterminantNegative
```

<a id="sym-1382679"></a>

## FPrimitiveSceneProxy::GetBounds

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 742 · function

```
const FBoxSphereBounds & FPrimitiveSceneProxy::GetBounds() const
```

Границы Ctags · строки 742–742

```
742 Возвращает Bounds
```

<a id="sym-1382680"></a>

## FPrimitiveSceneProxy::GetLocalBounds

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 743 · function

```
const FBoxSphereBounds & FPrimitiveSceneProxy::GetLocalBounds() const
```

Границы Ctags · строки 743–743

```
743 Возвращает LocalBounds
```

<a id="sym-1382681"></a>

## FPrimitiveSceneProxy::GetPreSkinnedLocalBounds

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 744 · prototype

```
void FPrimitiveSceneProxy::GetPreSkinnedLocalBounds(FBoxSphereBounds & OutBounds) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347295)

<a id="sym-1382682"></a>

## FPrimitiveSceneProxy::GetOwnerName

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 745 · function

```
FName FPrimitiveSceneProxy::GetOwnerName() const
```

AST · строки 745–745

```
745 Возвращает OwnerName
```

<a id="sym-1382683"></a>

## FPrimitiveSceneProxy::GetResourceName

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 746 · function

```
FName FPrimitiveSceneProxy::GetResourceName() const
```

AST · строки 746–746

```
746 Возвращает ResourceName
```

<a id="sym-1382684"></a>

## FPrimitiveSceneProxy::GetLevelName

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 747 · function

```
FName FPrimitiveSceneProxy::GetLevelName() const
```

AST · строки 747–747

```
747 Возвращает LevelName
```

<a id="sym-1382685"></a>

## FPrimitiveSceneProxy::GetStatId

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 748 · function

```
TStatId FPrimitiveSceneProxy::GetStatId() const
```

AST · строки 748–751

```
750 Возвращает StatId
```

<a id="sym-1382686"></a>

## FPrimitiveSceneProxy::GetMinDrawDistance

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 752 · function

```
float FPrimitiveSceneProxy::GetMinDrawDistance() const
```

AST · строки 752–752

```
752 Возвращает MinDrawDistance
```

<a id="sym-1382687"></a>

## FPrimitiveSceneProxy::GetMaxDrawDistance

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 753 · function

```
float FPrimitiveSceneProxy::GetMaxDrawDistance() const
```

AST · строки 753–753

```
753 Возвращает MaxDrawDistance
```

<a id="sym-1382688"></a>

## FPrimitiveSceneProxy::GetVisibilityId

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 754 · function

```
int32 FPrimitiveSceneProxy::GetVisibilityId() const
```

AST · строки 754–754

```
754 Возвращает VisibilityId
```

<a id="sym-1382689"></a>

## FPrimitiveSceneProxy::GetTranslucencySortPriority

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 755 · function

```
int16 FPrimitiveSceneProxy::GetTranslucencySortPriority() const
```

AST · строки 755–755

```
755 Возвращает TranslucencySortPriority
```

<a id="sym-1382690"></a>

## FPrimitiveSceneProxy::GetTranslucencySortDistanceOffset

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 756 · function

```
float FPrimitiveSceneProxy::GetTranslucencySortDistanceOffset() const
```

AST · строки 756–756

```
756 Возвращает TranslucencySortDistanceOffset
```

<a id="sym-1382691"></a>

## FPrimitiveSceneProxy::GetVirtualTextureLodBias

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 758 · function

```
int32 FPrimitiveSceneProxy::GetVirtualTextureLodBias() const
```

AST · строки 758–758

```
758 Возвращает VirtualTextureLodBias
```

<a id="sym-1382692"></a>

## FPrimitiveSceneProxy::GetVirtualTextureCullMips

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 759 · function

```
int32 FPrimitiveSceneProxy::GetVirtualTextureCullMips() const
```

AST · строки 759–759

```
759 Возвращает VirtualTextureCullMips
```

<a id="sym-1382693"></a>

## FPrimitiveSceneProxy::GetVirtualTextureMinCoverage

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 760 · function

```
int32 FPrimitiveSceneProxy::GetVirtualTextureMinCoverage() const
```

AST · строки 760–760

```
760 Возвращает VirtualTextureMinCoverage
```

<a id="sym-1382694"></a>

## FPrimitiveSceneProxy::GetRuntimeVirtualTextureIds

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 761 · function

```
const TArray<int32> & FPrimitiveSceneProxy::GetRuntimeVirtualTextureIds() const
```

Границы Ctags · строки 761–761

```
761 Возвращает RuntimeVirtualTextures
```

<a id="sym-1382695"></a>

## FPrimitiveSceneProxy::IsMovable

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 763 · function

```
bool FPrimitiveSceneProxy::IsMovable() const
```

AST · строки 763–767

```
766 Возвращает Mobility == EComponentMobility::Movable || Mobility == EComponentMobility::Stationary
```

<a id="sym-1382696"></a>

## FPrimitiveSceneProxy::IsOftenMoving

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 769 · function

```
bool FPrimitiveSceneProxy::IsOftenMoving() const
```

Результат определяет оператор == для левого операнда Mobility и правого операнда EComponentMobility::Movable.

AST · строки 769–769

```
769 Возвращает Mobility == EComponentMobility::Movable
```

<a id="sym-1382697"></a>

## FPrimitiveSceneProxy::IsMeshShapeOftenMoving

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 771 · function

```
bool FPrimitiveSceneProxy::IsMeshShapeOftenMoving() const
```

AST · строки 771–774

```
773 Возвращает Mobility == EComponentMobility::Movable || !bGoodCandidateForCachedShadowmap
```

<a id="sym-1382698"></a>

## FPrimitiveSceneProxy::GetLightmapType

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 776 · function

```
ELightmapType FPrimitiveSceneProxy::GetLightmapType() const
```

AST · строки 776–776

```
776 Возвращает LightmapType
```

<a id="sym-1382699"></a>

## FPrimitiveSceneProxy::IsStatic

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 777 · function

```
bool FPrimitiveSceneProxy::IsStatic() const
```

Результат определяет оператор == для левого операнда Mobility и правого операнда EComponentMobility::Static.

AST · строки 777–777

```
777 Возвращает Mobility == EComponentMobility::Static
```

<a id="sym-1382700"></a>

## FPrimitiveSceneProxy::IsSelectable

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 778 · function

```
bool FPrimitiveSceneProxy::IsSelectable() const
```

AST · строки 778–778

```
778 Возвращает bSelectable
```

<a id="sym-1382701"></a>

## FPrimitiveSceneProxy::IsParentSelected

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 779 · function

```
bool FPrimitiveSceneProxy::IsParentSelected() const
```

AST · строки 779–779

```
779 Возвращает bParentSelected
```

<a id="sym-1382702"></a>

## FPrimitiveSceneProxy::IsIndividuallySelected

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 780 · function

```
bool FPrimitiveSceneProxy::IsIndividuallySelected() const
```

AST · строки 780–780

```
780 Возвращает bIndividuallySelected
```

<a id="sym-1382703"></a>

## FPrimitiveSceneProxy::IsEditingLevelInstanceChild

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 781 · function

```
bool FPrimitiveSceneProxy::IsEditingLevelInstanceChild() const
```

AST · строки 781–781

```
781 Возвращает bLevelInstanceEditingState
```

<a id="sym-1382704"></a>

## FPrimitiveSceneProxy::IsSelected

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 782 · function

```
bool FPrimitiveSceneProxy::IsSelected() const
```

AST · строки 782–782

```
782 Возвращает IsParentSelected() || IsIndividuallySelected()
```

<a id="sym-1382705"></a>

## FPrimitiveSceneProxy::WantsEditorEffects

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 783 · function

```
bool FPrimitiveSceneProxy::WantsEditorEffects() const
```

AST · строки 783–783

```
783 Возвращает bWantsEditorEffects
```

<a id="sym-1382706"></a>

## FPrimitiveSceneProxy::WantsSelectionOutline

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 784 · function

```
bool FPrimitiveSceneProxy::WantsSelectionOutline() const
```

AST · строки 784–784

```
784 Возвращает bWantsSelectionOutline
```

<a id="sym-1382707"></a>

## FPrimitiveSceneProxy::ShouldRenderCustomDepth

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 785 · prototype

```
bool FPrimitiveSceneProxy::ShouldRenderCustomDepth() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347236)

<a id="sym-1382708"></a>

## FPrimitiveSceneProxy::IsVisibleInSceneCaptureOnly

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 786 · function

```
bool FPrimitiveSceneProxy::IsVisibleInSceneCaptureOnly() const
```

AST · строки 786–786

```
786 Возвращает bVisibleInSceneCaptureOnly
```

<a id="sym-1382709"></a>

## FPrimitiveSceneProxy::IsHiddenInSceneCapture

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 787 · function

```
bool FPrimitiveSceneProxy::IsHiddenInSceneCapture() const
```

AST · строки 787–787

```
787 Возвращает bHiddenInSceneCapture
```

<a id="sym-1382710"></a>

## FPrimitiveSceneProxy::GetCustomDepthStencilValue

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 788 · function

```
uint8 FPrimitiveSceneProxy::GetCustomDepthStencilValue() const
```

AST · строки 788–788

```
788 Возвращает CustomDepthStencilValue
```

<a id="sym-1382711"></a>

## FPrimitiveSceneProxy::GetStencilWriteMask

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 789 · function

```
EStencilMask FPrimitiveSceneProxy::GetStencilWriteMask() const
```

AST · строки 789–789

```
789 Возвращает CustomDepthStencilWriteMask
```

<a id="sym-1382712"></a>

## FPrimitiveSceneProxy::GetLightingChannelMask

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 790 · function

```
uint8 FPrimitiveSceneProxy::GetLightingChannelMask() const
```

AST · строки 790–790

```
790 Возвращает LightingChannelMask
```

<a id="sym-1382713"></a>

## FPrimitiveSceneProxy::GetLightingChannelStencilValue

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 791 · function

```
uint8 FPrimitiveSceneProxy::GetLightingChannelStencilValue() const
```

AST · строки 791–795

```
794 Возвращает (LightingChannelMask & 0x6) | (~LightingChannelMask & 0x1)
```

<a id="sym-1382714"></a>

## FPrimitiveSceneProxy::IsVisibleInReflectionCaptures

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 796 · function

```
bool FPrimitiveSceneProxy::IsVisibleInReflectionCaptures() const
```

AST · строки 796–796

```
796 Возвращает bVisibleInReflectionCaptures
```

<a id="sym-1382715"></a>

## FPrimitiveSceneProxy::IsVisibleInRealTimeSkyCaptures

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 797 · function

```
bool FPrimitiveSceneProxy::IsVisibleInRealTimeSkyCaptures() const
```

AST · строки 797–797

```
797 Возвращает bVisibleInRealTimeSkyCaptures
```

<a id="sym-1382716"></a>

## FPrimitiveSceneProxy::IsVisibleInRayTracing

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 798 · function

```
bool FPrimitiveSceneProxy::IsVisibleInRayTracing() const
```

AST · строки 798–798

```
798 Возвращает bVisibleInRayTracing
```

<a id="sym-1382717"></a>

## FPrimitiveSceneProxy::IsVisibleInReflections

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 799 · function

```
bool FPrimitiveSceneProxy::IsVisibleInReflections() const
```

AST · строки 799–799

```
799 Возвращает bVisibleInReflections
```

<a id="sym-1382718"></a>

## FPrimitiveSceneProxy::IsVisibleInLumenScene

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 800 · function

```
bool FPrimitiveSceneProxy::IsVisibleInLumenScene() const
```

AST · строки 800–800

```
800 Возвращает bVisibleInLumenScene
```

<a id="sym-1382719"></a>

## FPrimitiveSceneProxy::IsOpaqueOrMasked

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 801 · function

```
bool FPrimitiveSceneProxy::IsOpaqueOrMasked() const
```

AST · строки 801–801

```
801 Возвращает bOpaqueOrMasked
```

<a id="sym-1382720"></a>

## FPrimitiveSceneProxy::SupportsMaterialCache

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 802 · function

```
bool FPrimitiveSceneProxy::SupportsMaterialCache() const
```

AST · строки 802–802

```
802 Возвращает bSupportsMaterialCache
```

<a id="sym-1382721"></a>

## FPrimitiveSceneProxy::ShouldRenderInMainPass

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 803 · function

```
bool FPrimitiveSceneProxy::ShouldRenderInMainPass() const
```

AST · строки 803–803

```
803 Возвращает bRenderInMainPass
```

<a id="sym-1382722"></a>

## FPrimitiveSceneProxy::ShouldRenderInDepthPass

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 804 · function

```
bool FPrimitiveSceneProxy::ShouldRenderInDepthPass() const
```

AST · строки 804–804

```
804 Возвращает bRenderInMainPass || bRenderInDepthPass
```

<a id="sym-1382723"></a>

## FPrimitiveSceneProxy::SupportsParallelGDME

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 805 · function

```
bool FPrimitiveSceneProxy::SupportsParallelGDME() const
```

AST · строки 805–805

```
805 Возвращает bSupportsParallelGDME
```

<a id="sym-1382724"></a>

## FPrimitiveSceneProxy::SinglePassGDME

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 806 · function

```
bool FPrimitiveSceneProxy::SinglePassGDME() const
```

AST · строки 806–806

```
806 Возвращает bSinglePassGDME
```

<a id="sym-1382725"></a>

## FPrimitiveSceneProxy::SupportsParallelGDRTI

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 807 · function

```
bool FPrimitiveSceneProxy::SupportsParallelGDRTI() const
```

AST · строки 807–807

```
807 Возвращает bSupportsParallelGDRTI
```

<a id="sym-1382726"></a>

## FPrimitiveSceneProxy::IsCollisionEnabled

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 808 · function

```
bool FPrimitiveSceneProxy::IsCollisionEnabled() const
```

AST · строки 808–808

```
808 Возвращает bCollisionEnabled
```

<a id="sym-1382727"></a>

## FPrimitiveSceneProxy::IsHovered

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 809 · function

```
bool FPrimitiveSceneProxy::IsHovered() const
```

AST · строки 809–809

```
809 Возвращает bHovered
```

<a id="sym-1382728"></a>

## FPrimitiveSceneProxy::IsOwnedBy

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 810 · function

```
bool FPrimitiveSceneProxy::IsOwnedBy(const FSceneViewOwner & Owner) const
```

Возвращает результат Owner.IsPartOf с аргументами Owners. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 810–810

```
810 Возвращает Owner.IsPartOf(Owners)
```

<a id="sym-1382729"></a>

## FPrimitiveSceneProxy::HasViewDependentDPG

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 811 · function

```
bool FPrimitiveSceneProxy::HasViewDependentDPG() const
```

AST · строки 811–811

```
811 Возвращает bUseViewOwnerDepthPriorityGroup
```

<a id="sym-1382730"></a>

## FPrimitiveSceneProxy::HasStaticLighting

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 812 · function

```
bool FPrimitiveSceneProxy::HasStaticLighting() const
```

AST · строки 812–812

```
812 Возвращает bStaticLighting
```

<a id="sym-1382731"></a>

## FPrimitiveSceneProxy::NeedsUnbuiltPreviewLighting

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 813 · function

```
bool FPrimitiveSceneProxy::NeedsUnbuiltPreviewLighting() const
```

AST · строки 813–813

```
813 Возвращает bNeedsUnbuiltPreviewLighting
```

<a id="sym-1382732"></a>

## FPrimitiveSceneProxy::CastsStaticShadow

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 814 · function

```
bool FPrimitiveSceneProxy::CastsStaticShadow() const
```

AST · строки 814–814

```
814 Возвращает bCastStaticShadow
```

<a id="sym-1382733"></a>

## FPrimitiveSceneProxy::CastsDynamicShadow

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 815 · function

```
bool FPrimitiveSceneProxy::CastsDynamicShadow() const
```

AST · строки 815–815

```
815 Возвращает bCastDynamicShadow
```

<a id="sym-1382734"></a>

## FPrimitiveSceneProxy::IsEmissiveLightSource

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 816 · function

```
bool FPrimitiveSceneProxy::IsEmissiveLightSource() const
```

AST · строки 816–816

```
816 Возвращает bEmissiveLightSource
```

<a id="sym-1382735"></a>

## FPrimitiveSceneProxy::WritesVirtualTexture

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 817 · function

```
bool FPrimitiveSceneProxy::WritesVirtualTexture() const
```

AST · строки 817–817

```
817 Возвращает bSupportsRuntimeVirtualTexture && RuntimeVirtualTextures.Num() > 0
```

<a id="sym-1382736"></a>

## FPrimitiveSceneProxy::AffectsDynamicIndirectLighting

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 818 · function

```
bool FPrimitiveSceneProxy::AffectsDynamicIndirectLighting() const
```

AST · строки 818–818

```
818 Возвращает bAffectDynamicIndirectLighting
```

<a id="sym-1382737"></a>

## FPrimitiveSceneProxy::AffectsDistanceFieldLighting

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 819 · function

```
bool FPrimitiveSceneProxy::AffectsDistanceFieldLighting() const
```

AST · строки 819–819

```
819 Возвращает bAffectDistanceFieldLighting
```

<a id="sym-1382738"></a>

## FPrimitiveSceneProxy::AffectsIndirectLightingWhileHidden

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 820 · function

```
bool FPrimitiveSceneProxy::AffectsIndirectLightingWhileHidden() const
```

AST · строки 820–820

```
820 Возвращает bAffectIndirectLightingWhileHidden
```

<a id="sym-1382739"></a>

## FPrimitiveSceneProxy::GetIndirectLightingCacheQuality

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 821 · function

```
EIndirectLightingCacheQuality FPrimitiveSceneProxy::GetIndirectLightingCacheQuality() const
```

AST · строки 821–821

```
821 Возвращает IndirectLightingCacheQuality
```

<a id="sym-1382740"></a>

## FPrimitiveSceneProxy::CastsVolumetricTranslucentShadow

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 822 · function

```
bool FPrimitiveSceneProxy::CastsVolumetricTranslucentShadow() const
```

AST · строки 822–822

```
822 Возвращает bCastVolumetricTranslucentShadow
```

<a id="sym-1382741"></a>

## FPrimitiveSceneProxy::CastsContactShadow

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 823 · function

```
bool FPrimitiveSceneProxy::CastsContactShadow() const
```

AST · строки 823–823

```
823 Возвращает bCastContactShadow
```

<a id="sym-1382742"></a>

## FPrimitiveSceneProxy::CastsDeepShadow

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 824 · function

```
bool FPrimitiveSceneProxy::CastsDeepShadow() const
```

AST · строки 824–824

```
824 Возвращает bCastDeepShadow
```

<a id="sym-1382743"></a>

## FPrimitiveSceneProxy::CastsCapsuleDirectShadow

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 825 · function

```
bool FPrimitiveSceneProxy::CastsCapsuleDirectShadow() const
```

AST · строки 825–825

```
825 Возвращает bCastCapsuleDirectShadow
```

<a id="sym-1382744"></a>

## FPrimitiveSceneProxy::CastsDynamicIndirectShadow

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 826 · function

```
bool FPrimitiveSceneProxy::CastsDynamicIndirectShadow() const
```

AST · строки 826–826

```
826 Возвращает bCastsDynamicIndirectShadow
```

<a id="sym-1382745"></a>

## FPrimitiveSceneProxy::GetDynamicIndirectShadowMinVisibility

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 827 · function

```
float FPrimitiveSceneProxy::GetDynamicIndirectShadowMinVisibility() const
```

AST · строки 827–827

```
827 Возвращает DynamicIndirectShadowMinVisibility
```

<a id="sym-1382746"></a>

## FPrimitiveSceneProxy::CastsHiddenShadow

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 828 · function

```
bool FPrimitiveSceneProxy::CastsHiddenShadow() const
```

AST · строки 828–828

```
828 Возвращает bCastHiddenShadow
```

<a id="sym-1382747"></a>

## FPrimitiveSceneProxy::CastsShadowAsTwoSided

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 829 · function

```
bool FPrimitiveSceneProxy::CastsShadowAsTwoSided() const
```

AST · строки 829–829

```
829 Возвращает bCastShadowAsTwoSided
```

<a id="sym-1382748"></a>

## FPrimitiveSceneProxy::CastsSelfShadowOnly

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 830 · function

```
bool FPrimitiveSceneProxy::CastsSelfShadowOnly() const
```

AST · строки 830–830

```
830 Возвращает bSelfShadowOnly
```

<a id="sym-1382749"></a>

## FPrimitiveSceneProxy::CastsInsetShadow

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 831 · function

```
bool FPrimitiveSceneProxy::CastsInsetShadow() const
```

AST · строки 831–831

```
831 Возвращает bCastInsetShadow
```

<a id="sym-1382750"></a>

## FPrimitiveSceneProxy::CastsCinematicShadow

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 832 · function

```
bool FPrimitiveSceneProxy::CastsCinematicShadow() const
```

AST · строки 832–832

```
832 Возвращает bCastCinematicShadow
```

<a id="sym-1382751"></a>

## FPrimitiveSceneProxy::CastsFarShadow

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 833 · function

```
bool FPrimitiveSceneProxy::CastsFarShadow() const
```

AST · строки 833–833

```
833 Возвращает bCastFarShadow
```

<a id="sym-1382752"></a>

## FPrimitiveSceneProxy::LightAttachmentsAsGroup

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 834 · function

```
bool FPrimitiveSceneProxy::LightAttachmentsAsGroup() const
```

AST · строки 834–834

```
834 Возвращает bLightAttachmentsAsGroup
```

<a id="sym-1382753"></a>

## FPrimitiveSceneProxy::UseSingleSampleShadowFromStationaryLights

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 835 · prototype

```
bool FPrimitiveSceneProxy::UseSingleSampleShadowFromStationaryLights() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347276)

<a id="sym-1382754"></a>

## FPrimitiveSceneProxy::StaticElementsAlwaysUseProxyPrimitiveUniformBuffer

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 836 · function

```
bool FPrimitiveSceneProxy::StaticElementsAlwaysUseProxyPrimitiveUniformBuffer() const
```

AST · строки 836–836

```
836 Возвращает bStaticElementsAlwaysUseProxyPrimitiveUniformBuffer
```

<a id="sym-1382755"></a>

## FPrimitiveSceneProxy::DoesVFRequirePrimitiveUniformBuffer

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 837 · function

```
bool FPrimitiveSceneProxy::DoesVFRequirePrimitiveUniformBuffer() const
```

AST · строки 837–837

```
837 Возвращает bVFRequiresPrimitiveUniformBuffer
```

<a id="sym-1382756"></a>

## FPrimitiveSceneProxy::IsInstanceDataGPUOnly

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 840 · prototype

```
bool FPrimitiveSceneProxy::IsInstanceDataGPUOnly() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347277)

Комментарий исходника

```
Whether instance data only exists in the GPU Scene (instance data not present in CPU memory).
```

<a id="sym-1382757"></a>

## FPrimitiveSceneProxy::DoesMeshBatchesUseSceneInstanceCount

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 847 · function

```
bool FPrimitiveSceneProxy::DoesMeshBatchesUseSceneInstanceCount() const
```

AST · строки 847–847

```
847 Возвращает bDoesMeshBatchesUseSceneInstanceCount
```

<a id="sym-1382758"></a>

## FPrimitiveSceneProxy::ShouldUseAsOccluder

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 849 · function

```
bool FPrimitiveSceneProxy::ShouldUseAsOccluder() const
```

AST · строки 849–849

```
849 Возвращает bUseAsOccluder
```

<a id="sym-1382759"></a>

## FPrimitiveSceneProxy::AllowApproximateOcclusion

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 850 · function

```
bool FPrimitiveSceneProxy::AllowApproximateOcclusion() const
```

AST · строки 850–850

```
850 Возвращает bAllowApproximateOcclusion
```

<a id="sym-1382760"></a>

## FPrimitiveSceneProxy::Holdout

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 851 · function

```
bool FPrimitiveSceneProxy::Holdout() const
```

AST · строки 851–851

```
851 Возвращает bHoldout
```

<a id="sym-1382761"></a>

## FPrimitiveSceneProxy::IsSplineMesh

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 852 · function

```
bool FPrimitiveSceneProxy::IsSplineMesh() const
```

AST · строки 852–852

```
852 Возвращает bSplineMesh
```

<a id="sym-1382762"></a>

## FPrimitiveSceneProxy::IsSkinnedMesh

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 853 · function

```
bool FPrimitiveSceneProxy::IsSkinnedMesh() const
```

AST · строки 853–853

```
853 Возвращает bSkinnedMesh
```

<a id="sym-1382763"></a>

## FPrimitiveSceneProxy::IsFirstPerson

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 854 · function

```
bool FPrimitiveSceneProxy::IsFirstPerson() const
```

AST · строки 854–854

```
854 Возвращает bIsFirstPerson
```

<a id="sym-1382764"></a>

## FPrimitiveSceneProxy::IsFirstPersonWorldSpaceRepresentation

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 855 · function

```
bool FPrimitiveSceneProxy::IsFirstPersonWorldSpaceRepresentation() const
```

AST · строки 855–855

```
855 Возвращает bIsFirstPersonWorldSpaceRepresentation
```

<a id="sym-1382765"></a>

## FPrimitiveSceneProxy::IsOwnerNoSee

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 856 · function

```
bool FPrimitiveSceneProxy::IsOwnerNoSee() const
```

AST · строки 856–856

```
856 Возвращает bOwnerNoSee
```

<a id="sym-1382766"></a>

## FPrimitiveSceneProxy::IsOnlyOwnerSee

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 857 · function

```
bool FPrimitiveSceneProxy::IsOnlyOwnerSee() const
```

AST · строки 857–857

```
857 Возвращает bOnlyOwnerSee
```

<a id="sym-1382767"></a>

## FPrimitiveSceneProxy::GetUniformBuffer

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 859 · function

```
FRHIUniformBuffer * FPrimitiveSceneProxy::GetUniformBuffer() const
```

Возвращает результат UniformBuffer.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 859–862

```
861 Возвращает UniformBuffer.GetReference()
```

<a id="sym-1382768"></a>

## FPrimitiveSceneProxy::HasPerInstanceHitProxies

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 864 · function

```
bool FPrimitiveSceneProxy::HasPerInstanceHitProxies() const
```

AST · строки 864–864

```
864 Возвращает bHasPerInstanceHitProxies
```

<a id="sym-1382769"></a>

## FPrimitiveSceneProxy::GetSelectionOutlineColorIndex

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 867 · function

```
uint8 FPrimitiveSceneProxy::GetSelectionOutlineColorIndex() const
```

AST · строки 867–867

```
867 Возвращает SelectionOutlineColorIndex
```

<a id="sym-1382770"></a>

## FPrimitiveSceneProxy::GetOverlayColor

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 868 · function

```
FColor FPrimitiveSceneProxy::GetOverlayColor() const
```

AST · строки 868–868

```
868 Возвращает OverlayColor
```

<a id="sym-1382771"></a>

## FPrimitiveSceneProxy::UseEditorCompositing

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 871 · prototype

```
bool FPrimitiveSceneProxy::UseEditorCompositing(const FSceneView * View) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347278)

<a id="sym-1382772"></a>

## FPrimitiveSceneProxy::GetActorPosition

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 872 · function

```
const FVector & FPrimitiveSceneProxy::GetActorPosition() const
```

Границы Ctags · строки 872–872

```
872 Возвращает ActorPosition
```

<a id="sym-1382773"></a>

## FPrimitiveSceneProxy::ReceivesDecals

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 873 · function

```
const bool FPrimitiveSceneProxy::ReceivesDecals() const
```

AST · строки 873–873

```
873 Возвращает bReceivesDecals
```

<a id="sym-1382774"></a>

## FPrimitiveSceneProxy::WillEverBeLit

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 874 · function

```
bool FPrimitiveSceneProxy::WillEverBeLit() const
```

AST · строки 874–874

```
874 Возвращает bWillEverBeLit
```

<a id="sym-1382775"></a>

## FPrimitiveSceneProxy::HasValidSettingsForStaticLighting

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 875 · function

```
bool FPrimitiveSceneProxy::HasValidSettingsForStaticLighting() const
```

AST · строки 875–875

```
875 Возвращает bHasValidSettingsForStaticLighting
```

<a id="sym-1382776"></a>

## FPrimitiveSceneProxy::SupportsDistanceFieldRepresentation

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 876 · function

```
bool FPrimitiveSceneProxy::SupportsDistanceFieldRepresentation() const
```

AST · строки 876–876

```
876 Возвращает bSupportsDistanceFieldRepresentation
```

<a id="sym-1382777"></a>

## FPrimitiveSceneProxy::SupportsHeightfieldRepresentation

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 877 · function

```
bool FPrimitiveSceneProxy::SupportsHeightfieldRepresentation() const
```

AST · строки 877–877

```
877 Возвращает bSupportsHeightfieldRepresentation
```

<a id="sym-1382778"></a>

## FPrimitiveSceneProxy::IsLumenHeightfield

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 878 · function

```
bool FPrimitiveSceneProxy::IsLumenHeightfield() const
```

AST · строки 878–878

```
878 Возвращает bLumenHeightfield
```

<a id="sym-1382779"></a>

## FPrimitiveSceneProxy::IsLandscapeProxy

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 879 · function

```
bool FPrimitiveSceneProxy::IsLandscapeProxy() const
```

AST · строки 879–879

```
879 Возвращает bIsLandscapeProxy
```

<a id="sym-1382780"></a>

## FPrimitiveSceneProxy::IsLandscapeNaniteProxy

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 880 · function

```
bool FPrimitiveSceneProxy::IsLandscapeNaniteProxy() const
```

AST · строки 880–880

```
880 Возвращает bIsLandscapeNaniteProxy
```

<a id="sym-1382781"></a>

## FPrimitiveSceneProxy::IsCompatibleWithLumenCardSharing

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 881 · function

```
bool FPrimitiveSceneProxy::IsCompatibleWithLumenCardSharing() const
```

AST · строки 881–881

```
881 Возвращает bCompatibleWithLumenCardSharing
```

<a id="sym-1382782"></a>

## FPrimitiveSceneProxy::SupportsInstanceDataBuffer

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 882 · function

```
bool FPrimitiveSceneProxy::SupportsInstanceDataBuffer() const
```

Результат определяет оператор != для левого операнда InstanceSceneDataBuffersInternal и правого операнда nullptr.

AST · строки 882–882

```
882 Возвращает InstanceSceneDataBuffersInternal != nullptr
```

<a id="sym-1382783"></a>

## FPrimitiveSceneProxy::SupportsSortedTriangles

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 883 · function

```
bool FPrimitiveSceneProxy::SupportsSortedTriangles() const
```

AST · строки 883–883

```
883 Возвращает bSupportsSortedTriangles
```

<a id="sym-1382784"></a>

## FPrimitiveSceneProxy::TreatAsBackgroundForOcclusion

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 884 · function

```
bool FPrimitiveSceneProxy::TreatAsBackgroundForOcclusion() const
```

AST · строки 884–884

```
884 Возвращает bTreatAsBackgroundForOcclusion
```

<a id="sym-1382785"></a>

## FPrimitiveSceneProxy::ShouldNotifyOnWorldAddRemove

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 885 · function

```
bool FPrimitiveSceneProxy::ShouldNotifyOnWorldAddRemove() const
```

AST · строки 885–885

```
885 Возвращает bShouldNotifyOnWorldAddRemove
```

<a id="sym-1382786"></a>

## FPrimitiveSceneProxy::IsForceHidden

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 886 · function

```
bool FPrimitiveSceneProxy::IsForceHidden() const
```

AST · строки 886–886

```
886 Возвращает bForceHidden
```

<a id="sym-1382787"></a>

## FPrimitiveSceneProxy::ShouldReceiveMobileCSMShadows

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 887 · function

```
bool FPrimitiveSceneProxy::ShouldReceiveMobileCSMShadows() const
```

AST · строки 887–887

```
887 Возвращает bReceiveMobileCSMShadows
```

<a id="sym-1382788"></a>

## FPrimitiveSceneProxy::IsRayTracingFarField

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 888 · function

```
bool FPrimitiveSceneProxy::IsRayTracingFarField() const
```

AST · строки 888–888

```
888 Возвращает bRayTracingFarField
```

<a id="sym-1382789"></a>

## FPrimitiveSceneProxy::GetRayTracingGroupId

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 889 · function

```
int32 FPrimitiveSceneProxy::GetRayTracingGroupId() const
```

AST · строки 889–889

```
889 Возвращает RayTracingGroupId
```

<a id="sym-1382790"></a>

## FPrimitiveSceneProxy::GetRayTracingGroupCullingPriority

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 890 · function

```
uint8 FPrimitiveSceneProxy::GetRayTracingGroupCullingPriority() const
```

AST · строки 890–890

```
890 Возвращает RayTracingGroupCullingPriority
```

<a id="sym-1382791"></a>

## FPrimitiveSceneProxy::EvaluateWorldPositionOffset

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 894 · function

```
bool FPrimitiveSceneProxy::EvaluateWorldPositionOffset() const
```

AST · строки 894–894

```
894 Возвращает bEvaluateWorldPositionOffset
```

<a id="sym-1382792"></a>

## FPrimitiveSceneProxy::AnyMaterialHasWorldPositionOffset

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 895 · function

```
bool FPrimitiveSceneProxy::AnyMaterialHasWorldPositionOffset() const
```

AST · строки 895–895

```
895 Возвращает bAnyMaterialHasWorldPositionOffset
```

<a id="sym-1382793"></a>

## FPrimitiveSceneProxy::AnyMaterialAlwaysEvaluatesWorldPositionOffset

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 896 · function

```
bool FPrimitiveSceneProxy::AnyMaterialAlwaysEvaluatesWorldPositionOffset() const
```

AST · строки 896–896

```
896 Возвращает bAnyMaterialAlwaysEvaluatesWorldPositionOffset
```

<a id="sym-1382794"></a>

## FPrimitiveSceneProxy::AnyMaterialHasPixelAnimation

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 897 · function

```
bool FPrimitiveSceneProxy::AnyMaterialHasPixelAnimation() const
```

AST · строки 897–897

```
897 Возвращает bAnyMaterialHasPixelAnimation
```

<a id="sym-1382795"></a>

## FPrimitiveSceneProxy::AnyMaterialUsesTemporalResponsiveness

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 898 · function

```
bool FPrimitiveSceneProxy::AnyMaterialUsesTemporalResponsiveness() const
```

AST · строки 898–898

```
898 Возвращает bAnyMaterialUsesTemporalResponsiveness
```

<a id="sym-1382796"></a>

## FPrimitiveSceneProxy::AnyMaterialUsesMotionVectorWorldOffset

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 899 · function

```
bool FPrimitiveSceneProxy::AnyMaterialUsesMotionVectorWorldOffset() const
```

AST · строки 899–899

```
899 Возвращает bAnyMaterialUsesMotionVectorWorldOffset
```

<a id="sym-1382797"></a>

## FPrimitiveSceneProxy::GetMaxWorldPositionOffsetExtent

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 900 · function

```
float FPrimitiveSceneProxy::GetMaxWorldPositionOffsetExtent() const
```

AST · строки 900–908

```
902 Если ((EvaluateWorldPositionOffset() && AnyMaterialHasWorldPositionOffset()) || AnyMaterialAlwaysEvaluatesWorldPositionOffset())
905   Возвращает MaxWPOExtent
907 Возвращает 0.0f
```

<a id="sym-1382798"></a>

## FPrimitiveSceneProxy::GetMinMaxMaterialDisplacement

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 910 · function

```
const FVector2f & FPrimitiveSceneProxy::GetMinMaxMaterialDisplacement() const
```

Границы Ctags · строки 910–913

```
912 Возвращает MinMaxMaterialDisplacement
```

<a id="sym-1382799"></a>

## FPrimitiveSceneProxy::GetAbsMaxDisplacement

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 915 · function

```
float FPrimitiveSceneProxy::GetAbsMaxDisplacement() const
```

AST · строки 915–920

```
918 Объявляет — const float AbsMaxMaterialDisplacement = FMath::Max(-GetMinMaxMaterialDisplacement().X, GetMinMaxMaterialDisplacement().Y);
919 Возвращает GetMaxWorldPositionOffsetExtent() + AbsMaxMaterialDisplacement
```

<a id="sym-1382800"></a>

## FPrimitiveSceneProxy::HasDynamicTransform

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 923 · function

```
bool FPrimitiveSceneProxy::HasDynamicTransform() const
```

AST · строки 923–923

```
923 Возвращает IsMovable() || bIsBeingMovedByEditor
```

<a id="sym-1382801"></a>

## FPrimitiveSceneProxy::DrawsVelocity

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 925 · function

```
bool FPrimitiveSceneProxy::DrawsVelocity() const
```

AST · строки 925–925

```
925 Возвращает HasDynamicTransform() || bAlwaysHasVelocity || AnyMaterialHasPixelAnimation() || bHasWorldPositionOffsetVelocity || AnyMaterialUsesTemporalResponsiveness() || AnyMaterialUsesMotionVectorWorldOffset()
```

<a id="sym-1382802"></a>

## FPrimitiveSceneProxy::AlwaysHasVelocity

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 927 · function

```
bool FPrimitiveSceneProxy::AlwaysHasVelocity() const
```

AST · строки 927–927

```
927 Возвращает bAlwaysHasVelocity || AnyMaterialHasPixelAnimation() || (bHasWorldPositionOffsetVelocity && EvaluateWorldPositionOffset()) || AnyMaterialUsesTemporalResponsiveness() || AnyMaterialUsesMotionVectorWorldOffset()
```

<a id="sym-1382803"></a>

## FPrimitiveSceneProxy::GetNumUncachedStaticLightingInteractions

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 930 · function

```
int32 FPrimitiveSceneProxy::GetNumUncachedStaticLightingInteractions()
```

AST · строки 930–930

```
930 Возвращает NumUncachedStaticLightingInteractions
```

<a id="sym-1382804"></a>

## FPrimitiveSceneProxy::SetUsedMaterialForVerification

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 933 · prototype

```
void FPrimitiveSceneProxy::SetUsedMaterialForVerification(const TArray<UMaterialInterface * > & InUsedMaterialsForVerification)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347260)

Комментарий исходника

```
This function exist only to perform an update of the UsedMaterialsForVerification on the render thread
```

<a id="sym-1382805"></a>

## FPrimitiveSceneProxy::GetWireframeColor

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 937 · function

```
FLinearColor FPrimitiveSceneProxy::GetWireframeColor() const
```

AST · строки 937–937

```
937 Возвращает WireframeColor
```

<a id="sym-1382806"></a>

## FPrimitiveSceneProxy::GetPrimitiveColor

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 938 · function

```
FLinearColor FPrimitiveSceneProxy::GetPrimitiveColor() const
```

AST · строки 938–938

```
938 Возвращает PrimitiveColor
```

<a id="sym-1382807"></a>

## FPrimitiveSceneProxy::SetWireframeColor

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 939 · function

```
void FPrimitiveSceneProxy::SetWireframeColor(const FLinearColor & InWireframeColor)
```

Выполняет присваивание WireframeColor из InWireframeColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 939–939

```
939 Записывает в WireframeColor значение InWireframeColor
```

<a id="sym-1382808"></a>

## FPrimitiveSceneProxy::SetPrimitiveColor

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 940 · function

```
void FPrimitiveSceneProxy::SetPrimitiveColor(const FLinearColor & InPrimitiveColor)
```

Выполняет присваивание PrimitiveColor из InPrimitiveColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 940–940

```
940 Записывает в PrimitiveColor значение InPrimitiveColor
```

<a id="sym-1382809"></a>

## FPrimitiveSceneProxy::GetWireframeColor

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 942 · function

```
FLinearColor FPrimitiveSceneProxy::GetWireframeColor() const
```

AST · строки 942–942

```
942 Возвращает FLinearColor::White
```

<a id="sym-1382810"></a>

## FPrimitiveSceneProxy::GetPrimitiveColor

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 943 · function

```
FLinearColor FPrimitiveSceneProxy::GetPrimitiveColor() const
```

AST · строки 943–943

```
943 Возвращает FLinearColor::White
```

<a id="sym-1382811"></a>

## FPrimitiveSceneProxy::SetWireframeColor

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 944 · function

```
void FPrimitiveSceneProxy::SetWireframeColor(const FLinearColor & InWireframeColor)
```

AST · строки 944–944

```
944 Пустое тело функции.
```

<a id="sym-1382812"></a>

## FPrimitiveSceneProxy::SetPrimitiveColor

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 945 · function

```
void FPrimitiveSceneProxy::SetPrimitiveColor(const FLinearColor & InPrimitiveColor)
```

AST · строки 945–945

```
945 Пустое тело функции.
```

<a id="sym-1382813"></a>

## FPrimitiveSceneProxy::IsDetailMesh

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 952 · function

```
bool FPrimitiveSceneProxy::IsDetailMesh() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 952–955

```
954 Возвращает false
```

<a id="sym-1382814"></a>

## FPrimitiveSceneProxy::GetSkinningSceneExtensionProxy

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 957 · function

```
FSkinningSceneExtensionProxy * FPrimitiveSceneProxy::GetSkinningSceneExtensionProxy() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 957–960

```
959 Возвращает nullptr
```

<a id="sym-1382815"></a>

## FPrimitiveSceneProxy::IsNaniteMesh

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 965 · function

```
bool FPrimitiveSceneProxy::IsNaniteMesh() const
```

AST · строки 965–968

```
967 Возвращает bIsNaniteMesh
```

<a id="sym-1382816"></a>

## FPrimitiveSceneProxy::IsAlwaysVisible

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 973 · function

```
bool FPrimitiveSceneProxy::IsAlwaysVisible() const
```

AST · строки 973–976

```
975 Возвращает bIsAlwaysVisible
```

<a id="sym-1382817"></a>

## FPrimitiveSceneProxy::IsHeterogeneousVolume

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 981 · function

```
bool FPrimitiveSceneProxy::IsHeterogeneousVolume() const
```

AST · строки 981–984

```
983 Возвращает bIsHeterogeneousVolume
```

<a id="sym-1382818"></a>

## FPrimitiveSceneProxy::SupportsGPUScene

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 989 · function

```
bool FPrimitiveSceneProxy::SupportsGPUScene() const
```

AST · строки 989–992

```
991 Возвращает bSupportsGPUScene
```

<a id="sym-1382819"></a>

## FPrimitiveSceneProxy::HasDeformableMesh

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 998 · function

```
bool FPrimitiveSceneProxy::HasDeformableMesh() const
```

AST · строки 998–1001

```
1000 Возвращает bHasDeformableMesh
```

<a id="sym-1382820"></a>

## FPrimitiveSceneProxy::HasCustomOcclusionBounds

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1008 · function

```
bool FPrimitiveSceneProxy::HasCustomOcclusionBounds() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1008–1011

```
1010 Возвращает false
```

<a id="sym-1382821"></a>

## FPrimitiveSceneProxy::GetCustomOcclusionBounds

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1018 · function

```
FBoxSphereBounds FPrimitiveSceneProxy::GetCustomOcclusionBounds() const
```

AST · строки 1018–1022

```
1020 Вызывает checkf(false, TEXT("GetCustomOcclusionBounds> Should not be called on base scene proxy!"))
1021 Возвращает GetBounds()
```

<a id="sym-1382822"></a>

## FPrimitiveSceneProxy::HasDistanceFieldRepresentation

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1024 · function

```
bool FPrimitiveSceneProxy::HasDistanceFieldRepresentation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1024–1027

```
1026 Возвращает false
```

<a id="sym-1382823"></a>

## FPrimitiveSceneProxy::HasDynamicIndirectShadowCasterRepresentation

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1029 · function

```
bool FPrimitiveSceneProxy::HasDynamicIndirectShadowCasterRepresentation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1029–1032

```
1031 Возвращает false
```

<a id="sym-1382824"></a>

## FPrimitiveSceneProxy::GetInstanceDrawDistanceMinMax

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1040 · function

```
bool FPrimitiveSceneProxy::GetInstanceDrawDistanceMinMax(FVector2f & OutDistanceMinMax) const
```

AST · строки 1040–1044

```
1042 Записывает в OutDistanceMinMax значение FVector2f(0.0f)
1043 Возвращает false
```

<a id="sym-1382825"></a>

## FPrimitiveSceneProxy::GetInstancingFadeOutParams

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1049 · function

```
bool FPrimitiveSceneProxy::GetInstancingFadeOutParams(FVector2f & OutInstancingFadeOutParams) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1049–1052

```
1051 Возвращает false
```

<a id="sym-1382826"></a>

## FPrimitiveSceneProxy::GetInstanceWorldPositionOffsetDisableDistance

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1060 · function

```
bool FPrimitiveSceneProxy::GetInstanceWorldPositionOffsetDisableDistance(float & OutWPODisableDistance) const
```

AST · строки 1060–1064

```
1062 Записывает в OutWPODisableDistance значение 0.0f
1063 Возвращает false
```

<a id="sym-1382827"></a>

## FPrimitiveSceneProxy::GetAnimationMinScreenSize

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1069 · function

```
float FPrimitiveSceneProxy::GetAnimationMinScreenSize() const
```

AST · строки 1069–1069

```
1069 Возвращает -1.0f
```

<a id="sym-1382828"></a>

## FPrimitiveSceneProxy::GetRenderCurveResourceData

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1071 · function

```
FRenderCurveResourceData * FPrimitiveSceneProxy::GetRenderCurveResourceData()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1071–1074

```
1073 Возвращает nullptr
```

<a id="sym-1382829"></a>

## FPrimitiveSceneProxy::DrawArc

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1079 · prototype

```
void FPrimitiveSceneProxy::DrawArc(FPrimitiveDrawInterface * PDI,const FVector & Start,const FVector & End,const float Height,const uint32 Segments,const FLinearColor & Color,uint8 DepthPriorityGroup,const float Thickness=0.0f,const bool bScreenSpace=false)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347335)

Комментарий исходника

```
Drawing helper. Draws nice bouncy line.
```

<a id="sym-1382830"></a>

## FPrimitiveSceneProxy::DrawArrowHead

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1082 · prototype

```
void FPrimitiveSceneProxy::DrawArrowHead(FPrimitiveDrawInterface * PDI,const FVector & Tip,const FVector & Origin,const float Size,const FLinearColor & Color,uint8 DepthPriorityGroup,const float Thickness=0.0f,const bool bScreenSpace=false)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347336)

<a id="sym-1382831"></a>

## FPrimitiveSceneProxy::ApplyWorldOffset

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1091 · prototype

```
void FPrimitiveSceneProxy::ApplyWorldOffset(FRHICommandListBase & RHICmdList,FVector InOffset)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347274)

Комментарий исходника

```
Shifts primitive position and all relevant data by an arbitrary delta.
Called on world origin changes
@param InOffset - The delta to shift by
```

<a id="sym-1382832"></a>

## FPrimitiveSceneProxy::ApplyLateUpdateTransform

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1097 · prototype

```
void FPrimitiveSceneProxy::ApplyLateUpdateTransform(FRHICommandListBase & RHICmdList,const FMatrix & LateUpdateTransform)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347275)

Комментарий исходника

```
Applies a "late in the frame" adjustment to the proxy's existing transform
@param LateUpdateTransform - The post-transform to be applied to the LocalToWorld matrix
```

<a id="sym-1382833"></a>

## FPrimitiveSceneProxy::UpdateUniformBuffer

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1102 · prototype

```
void FPrimitiveSceneProxy::UpdateUniformBuffer(FRHICommandList & RHICmdList)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347268)

Комментарий исходника

```
Updates the primitive proxy's uniform buffer.
```

<a id="sym-1382834"></a>

## FPrimitiveSceneProxy::BuildUniformShaderParameters

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1107 · prototype

```
void FPrimitiveSceneProxy::BuildUniformShaderParameters(FPrimitiveUniformShaderParametersBuilder & Builder) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347269)

Комментарий исходника

```
Apply the unform shader parameter settings for the proxy to the builder.
```

<a id="sym-1382835"></a>

## FPrimitiveSceneProxy::FDebugMassData::DrawDebugMass

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1119 · prototype

```
void FPrimitiveSceneProxy::FDebugMassData::DrawDebugMass(class FPrimitiveDrawInterface * PDI,const FTransform & ElemTM) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347302)

<a id="sym-1382836"></a>

## FPrimitiveSceneProxy::SetDebugMassData

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1125 · prototype

```
void FPrimitiveSceneProxy::SetDebugMassData(const TArray<FDebugMassData> & InDebugMassData)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347279)

Комментарий исходника

```
Sets the primitive proxy's mass space to component space. Useful for debugging physics center of mass and inertia tensor
```

<a id="sym-1382837"></a>

## FPrimitiveSceneProxy::GetMeshDrawCommandStatsCategory

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1129 · function

```
FName FPrimitiveSceneProxy::GetMeshDrawCommandStatsCategory() const
```

AST · строки 1129–1129

```
1129 Возвращает MeshDrawCommandStatsCategory
```

<a id="sym-1382838"></a>

## FPrimitiveSceneProxy::GetLCIs

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1136 · function

```
void FPrimitiveSceneProxy::GetLCIs(FLCIArray & LCIs)
```

AST · строки 1136–1136

```
1136 Пустое тело функции.
```

<a id="sym-1382839"></a>

## FPrimitiveSceneProxy::GetPrimitiveDistance

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1146 · prototype

```
bool FPrimitiveSceneProxy::GetPrimitiveDistance(int32 LODIndex,int32 SectionIndex,const FVector & ViewOrigin,float & PrimitiveDistance) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347337)

Комментарий исходника

```
Get primitive distance to view origin for a given LOD-section.
@param LODIndex					LOD index (INDEX_NONE for all) 
@param ElementIndex				Element index (INDEX_NONE for all)
@param PrimitiveDistance (OUT)	LOD-section distance to view
@return							Whether distance was computed or not
```

<a id="sym-1382840"></a>

## FPrimitiveSceneProxy::GetMeshUVDensities

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1155 · prototype

```
bool FPrimitiveSceneProxy::GetMeshUVDensities(int32 LODIndex,int32 SectionIndex,FVector4 & WorldUVDensities) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347338)

Комментарий исходника

```
Get mesh UV density for a LOD-section.
@param LODIndex					LOD index (INDEX_NONE for all) 
@param ElementIndex				Element index (INDEX_NONE for all)
@param WorldUVDensities (OUT)	UV density in world units for each UV channel
@return							Whether the densities were computed or not.
```

<a id="sym-1382841"></a>

## FPrimitiveSceneProxy::GetMaterialTextureScales

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1166 · prototype

```
bool FPrimitiveSceneProxy::GetMaterialTextureScales(int32 LODIndex,int32 SectionIndex,const class FMaterialRenderProxy * MaterialRenderProxy,FVector4f * OneOverScales,FIntVector4 * UVChannelIndices) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347339)

Комментарий исходника

```
Get mesh UV density for a LOD-section.
@param LODIndex					LOD index (INDEX_NONE for all) 
@param ElementIndex				Element index (INDEX_NONE for all)
@param MaterialRenderProxy		Material bound to that LOD-section
@param OneOverScales (OUT)		One over the texture scales (array size = TEXSTREAM_MAX_NUM_TEXTURES_PER_MATERIAL / 4)
@param UVChannelIndices (OUT)	The related index for each (array size = TEXSTREAM_MAX_NUM_TEXTURES_PER_MATERIAL / 4)
@return							Whether scales were computed or not.
```

<a id="sym-1382842"></a>

## FPrimitiveSceneProxy::GetLightMapResolution

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1172 · function

```
int32 FPrimitiveSceneProxy::GetLightMapResolution() const
```

AST · строки 1172–1172

```
1172 Возвращает 0
```

<a id="sym-1382843"></a>

## FPrimitiveSceneProxy::GetLightMapCoordinateIndex

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1177 · function

```
int32 FPrimitiveSceneProxy::GetLightMapCoordinateIndex() const
```

AST · строки 1177–1177

```
1177 Возвращает INDEX_NONE
```

<a id="sym-1382844"></a>

## FPrimitiveSceneProxy::IsDrawnInGame

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1180 · function

```
bool FPrimitiveSceneProxy::IsDrawnInGame() const
```

AST · строки 1180–1180

```
1180 Возвращает DrawInGame
```

<a id="sym-1382845"></a>

## FPrimitiveSceneProxy::SetDrawnInGame_RenderThread

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1183 · function

```
void FPrimitiveSceneProxy::SetDrawnInGame_RenderThread(bool bInDrawInGame)
```

AST · строки 1183–1183

```
1183 Пустое тело функции.
```

<a id="sym-1382846"></a>

## FPrimitiveSceneProxy::SetIsDrawn_RenderThread

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1189 · prototype

```
void FPrimitiveSceneProxy::SetIsDrawn_RenderThread(bool bIsDrawn)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347289)

Комментарий исходника

```
Set the DrawInGame and the DrawInEditor flags, from the render thread.
@param bIsDrawn		The new value.
```

<a id="sym-1382847"></a>

## FPrimitiveSceneProxy::IsDrawnInEditor

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1192 · function

```
bool FPrimitiveSceneProxy::IsDrawnInEditor() const
```

AST · строки 1192–1192

```
1192 Возвращает DrawInEditor
```

<a id="sym-1382848"></a>

## FPrimitiveSceneProxy::GetCurrentFirstLODIdx_RenderThread

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1194 · function

```
uint8 FPrimitiveSceneProxy::GetCurrentFirstLODIdx_RenderThread() const
```

AST · строки 1194–1194

```
1194 Возвращает 0
```

<a id="sym-1382849"></a>

## FPrimitiveSceneProxy::GetStreamingLODWantedDeficit

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1198 · function

```
uint8 FPrimitiveSceneProxy::GetStreamingLODWantedDeficit() const
```

AST · строки 1198–1198

```
1198 Возвращает 0
```

<a id="sym-1382850"></a>

## FPrimitiveSceneProxy::GetDesiredLODLevel_RenderThread

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1201 · function

```
FDesiredLODLevel FPrimitiveSceneProxy::GetDesiredLODLevel_RenderThread(const FSceneView * View) const
```

Возвращает результат FDesiredLODLevel::CreateFirst с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1201–1201

```
1201 Возвращает FDesiredLODLevel::CreateFirst(0)
```

<a id="sym-1382851"></a>

## FPrimitiveSceneProxy::GetLodScreenSizeScale

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1204 · function

```
float FPrimitiveSceneProxy::GetLodScreenSizeScale() const
```

AST · строки 1204–1204

```
1204 Возвращает 1.f
```

<a id="sym-1382852"></a>

## FPrimitiveSceneProxy::GetGpuLodInstanceRadius

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1207 · function

```
float FPrimitiveSceneProxy::GetGpuLodInstanceRadius() const
```

AST · строки 1207–1207

```
1207 Возвращает 0.f
```

<a id="sym-1382853"></a>

## FPrimitiveSceneProxy::GetMeshPaintTextureDescriptor

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1210 · function

```
FUintVector2 FPrimitiveSceneProxy::GetMeshPaintTextureDescriptor() const
```

Возвращает результат FUintVector2 с аргументами 0, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1210–1210

```
1210 Возвращает FUintVector2(0, 0)
```

<a id="sym-1382854"></a>

## FPrimitiveSceneProxy::GetMaterialCacheDescriptor

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1213 · prototype

```
uint32 FPrimitiveSceneProxy::GetMaterialCacheDescriptor() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347303)

Комментарий исходника

```
Get the descriptor of the material cache, may be invalid if none allocated
```

<a id="sym-1382855"></a>

## FPrimitiveSceneProxy::GetCustomPrimitiveData

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1219 · function

```
const FCustomPrimitiveData * FPrimitiveSceneProxy::GetCustomPrimitiveData() const
```

Применяет унарный оператор & к CustomPrimitiveData и возвращает результат.

AST · строки 1219–1219

```
1219 Возвращает &CustomPrimitiveData
```

<a id="sym-1382856"></a>

## FPrimitiveSceneProxy::GetShadowCacheInvalidationBehavior

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1221 · function

```
EShadowCacheInvalidationBehavior FPrimitiveSceneProxy::GetShadowCacheInvalidationBehavior() const
```

AST · строки 1221–1221

```
1221 Возвращает ShadowCacheInvalidationBehavior
```

<a id="sym-1382857"></a>

## FPrimitiveSceneProxy::HasInstanceDataBuffers

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1229 · function

```
bool FPrimitiveSceneProxy::HasInstanceDataBuffers() const
```

Результат определяет оператор != для левого операнда InstanceSceneDataBuffersInternal и правого операнда nullptr.

AST · строки 1229–1229

```
1229 Возвращает InstanceSceneDataBuffersInternal != nullptr
```

<a id="sym-1382858"></a>

## FPrimitiveSceneProxy::GetInstanceSceneDataBuffers

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1235 · prototype

```
const FInstanceSceneDataBuffers * FPrimitiveSceneProxy::GetInstanceSceneDataBuffers(EInstanceBufferAccessFlags AccessFlags=EInstanceBufferAccessFlags::SynchronizeUpdateTask) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347304)

Комментарий исходника

```
Get the instance data view, which may be null for uninstanced primitives. The pointer must be kept valid for as long as the proxy lives, as a copy is cached in FPrimitiveSceneInfo.
```

<a id="sym-1382859"></a>

## FPrimitiveSceneProxy::GetInstanceDataUpdateTaskInfo

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1242 · function

```
FInstanceDataUpdateTaskInfo * FPrimitiveSceneProxy::GetInstanceDataUpdateTaskInfo() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1242–1242

```
1242 Возвращает nullptr
```

<a id="sym-1382860"></a>

## FPrimitiveSceneProxy::GetInstanceDataHeader

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1246 · prototype

```
FInstanceDataBufferHeader FPrimitiveSceneProxy::GetInstanceDataHeader() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347305)

<a id="sym-1382861"></a>

## FPrimitiveSceneProxy::BoostPrecachedPSORequestsOnDraw

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1249 · prototype

```
void FPrimitiveSceneProxy::BoostPrecachedPSORequestsOnDraw()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347340)

<a id="sym-1382862"></a>

## FPrimitiveSceneProxy::SetupInstanceSceneDataBuffers

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1253 · prototype

```
void FPrimitiveSceneProxy::SetupInstanceSceneDataBuffers(const FInstanceSceneDataBuffers * InInstanceSceneDataBuffers)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347306)

<a id="sym-1382863"></a>

## FPrimitiveSceneProxy::UpdateVisibleInLumenScene

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1256 · prototype

```
void FPrimitiveSceneProxy::UpdateVisibleInLumenScene()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347332)

Комментарий исходника

```
Updates bVisibleInLumen, which indicated whether a primitive should be tracked by Lumen scene. Checks if primitive can be ray traced and if it can by captured by surface cache.
```

<a id="sym-1382864"></a>

## FPrimitiveSceneProxy::IsRuntimeVirtualTextureOnly

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1259 · function

```
bool FPrimitiveSceneProxy::IsRuntimeVirtualTextureOnly() const
```

AST · строки 1259–1259

```
1259 Возвращает bVirtualTextureMainPassDrawNever
```

<a id="sym-1382865"></a>

## FPrimitiveSceneProxy::DrawInRuntimeVirtualTextureOnly

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1262 · prototype

```
bool FPrimitiveSceneProxy::DrawInRuntimeVirtualTextureOnly(bool bEditor) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347307)

Комментарий исходника

```
Returns true if a primitive should currently be hidden because it is drawn only to the runtime virtual texture. The result can depend on the current scene state.
```

<a id="sym-1382866"></a>

## FPrimitiveSceneProxy::OverrideOwnerName

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1265 · function

```
void FPrimitiveSceneProxy::OverrideOwnerName(FName InOwnerName)
```

Выполняет присваивание OwnerName из InOwnerName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1265–1268

```
1267 Записывает в OwnerName значение InOwnerName
```

<a id="sym-1382867"></a>

## FPrimitiveSceneProxy::OnLevelAddedToWorld_RenderThread

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1275 · prototype

```
void FPrimitiveSceneProxy::OnLevelAddedToWorld_RenderThread()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347258)

Комментарий исходника

```
Called to notify the proxy that the level has been fully added to
the world and the primitive will now be rendered.
Only called if bShouldNotifyOnWorldAddRemove is set to true.
```

<a id="sym-1382868"></a>

## FPrimitiveSceneProxy::OnLevelRemovedFromWorld_RenderThread

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1282 · prototype

```
void FPrimitiveSceneProxy::OnLevelRemovedFromWorld_RenderThread()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347259)

Комментарий исходника

```
Called to notify the proxy that the level has been fully removed from
the world and the primitive will not be rendered.
Only called if bShouldNotifyOnWorldAddRemove is set to true.
```

<a id="sym-1382869"></a>

## FPrimitiveSceneProxy::SetForceHidden

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1284 · function

```
void FPrimitiveSceneProxy::SetForceHidden(bool bForceHiddenIn)
```

AST · строки 1284–1291

```
1286 Если (bForceHidden != bForceHiddenIn)
1288   Записывает в bForceHidden значение bForceHiddenIn
1289   Вызывает OnForceHiddenChanged()
```

<a id="sym-1382870"></a>

## FPrimitiveSceneProxy::OnForceHiddenChanged

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1293 · function

```
void FPrimitiveSceneProxy::OnForceHiddenChanged()
```

AST · строки 1293–1293

```
1293 Пустое тело функции.
```

<a id="sym-1382871"></a>

## FPrimitiveSceneProxy::EnableGPUSceneSupportFlags

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1298 · prototype

```
void FPrimitiveSceneProxy::EnableGPUSceneSupportFlags()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347308)

Комментарий исходника

```
Call during setup to set flags to indicate GPU-Scene support for the proxy if GPU-Scene is enabled & supported for the current feature level.
```

<a id="sym-1382872"></a>

## FPrimitiveSceneProxy::BuildUniformShaderParametersInternal

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1305 · prototype

```
void FPrimitiveSceneProxy::BuildUniformShaderParametersInternal(FPrimitiveUniformShaderParametersBuilder & Builder) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347270)

Комментарий исходника

```
Internally used function that sets up the parameters that are not handled by the Scene BuildPrimitiveUniformShaderParameters_RenderThread implementations.
In general, this should not be expanded on, as the data representation should be kept internal in the renderer.
```

<a id="sym-1382873"></a>

## FPrimitiveSceneProxy::GetSSAMPrimitiveHandle

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1311 · function

```
FSSAMPrimitiveHandle FPrimitiveSceneProxy::GetSSAMPrimitiveHandle() const
```

AST · строки 1311–1311

```
1311 Возвращает SSAMPrimitiveHandle
```

<a id="sym-1382874"></a>

## FPrimitiveSceneProxy::SetTransform

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1825 · prototype

```
void FPrimitiveSceneProxy::SetTransform(FRHICommandListBase & RHICmdList,const FMatrix & InLocalToWorld,const FBoxSphereBounds & InBounds,const FBoxSphereBounds & InLocalBounds,FVector InActorPosition)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347271)

Комментарий исходника

```
Updates the primitive proxy's cached transforms, and calls OnUpdateTransform to notify it of the change.
Called in the thread that owns the proxy; game or rendering.
@param InLocalToWorld - The new local to world transform of the primitive.
@param InBounds - The new bounds of the primitive.
@param InLocalBounds - The local space bounds of the primitive.
```

<a id="sym-1382875"></a>

## FPrimitiveSceneProxy::WouldSetTransformBeRedundant_AnyThread

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1828 · prototype

```
bool FPrimitiveSceneProxy::WouldSetTransformBeRedundant_AnyThread(const FMatrix & InLocalToWorld,const FBoxSphereBounds & InBounds,const FBoxSphereBounds & InLocalBounds,const FVector & InActorPosition) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347273)

<a id="sym-1382876"></a>

## FPrimitiveSceneProxy::CreateUniformBuffer

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1830 · prototype

```
void FPrimitiveSceneProxy::CreateUniformBuffer()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347267)

<a id="sym-1382877"></a>

## FPrimitiveSceneProxy::SetHiddenEdViews_RenderThread

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1833 · prototype

```
void FPrimitiveSceneProxy::SetHiddenEdViews_RenderThread(uint64 InHiddenEditorViews)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347311)

Комментарий исходника

```
Updates the hidden editor view visibility map on the render thread
```

<a id="sym-1382878"></a>

## FPrimitiveSceneProxy::UpdateInstances_RenderThread

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1848 · prototype

```
void FPrimitiveSceneProxy::UpdateInstances_RenderThread(FRHICommandListBase & RHICmdList,const FBoxSphereBounds & InBounds,const FBoxSphereBounds & InLocalBounds)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347272)

Комментарий исходника

```
Called on the render thread for a proxy that has an instance data update, the buffers are updated asynchronously so it is unclear what this should do, except update legacy data if needed.
@param InBounds - Primitive world space bounds.
@param InLocalBounds - Primitive local space bounds.
```

<a id="sym-1382879"></a>

## FPrimitiveSceneProxy::SetSelection_RenderThread

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1851 · prototype

```
void FPrimitiveSceneProxy::SetSelection_RenderThread(const bool bInParentSelected,const bool bInIndividuallySelected)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347280)

Комментарий исходника

```
Updates selection for the primitive proxy. This is called in the rendering thread by SetSelection_GameThread.
```

<a id="sym-1382880"></a>

## FPrimitiveSceneProxy::SetLevelInstanceEditingState_RenderThread

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1854 · prototype

```
void FPrimitiveSceneProxy::SetLevelInstanceEditingState_RenderThread(const bool bInLevelInstanceEditingState)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347283)

Комментарий исходника

```
Updates LevelInstance editing state for the primitive proxy. This is called in the rendering thread.
```

<a id="sym-1382881"></a>

## FPrimitiveSceneProxy::SetHovered_RenderThread

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1857 · prototype

```
void FPrimitiveSceneProxy::SetHovered_RenderThread(const bool bInHovered)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347296)

Комментарий исходника

```
Updates hover state for the primitive proxy. This is called in the rendering thread by SetHovered_GameThread.
```

<a id="sym-1382882"></a>

## FPrimitiveSceneProxy::OnEvaluateWorldPositionOffsetChanged_RenderThread

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1860 · function

```
void FPrimitiveSceneProxy::OnEvaluateWorldPositionOffsetChanged_RenderThread()
```

AST · строки 1860–1860

```
1860 Пустое тело функции.
```

<a id="sym-1382883"></a>

## FPrimitiveSceneProxy::PadInstanceLocalBounds

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1862 · prototype

```
FRenderBounds FPrimitiveSceneProxy::PadInstanceLocalBounds(const FRenderBounds & InBounds)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347301)

<a id="sym-1382884"></a>

## SupportsCachingMeshDrawCommands

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1868 · prototype

```
bool SupportsCachingMeshDrawCommands(const FMeshBatch & MeshBatch)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347240)

Комментарий исходника

```
Returns if specified mesh command can be cached, or needs to be recreated every frame.
```

<a id="sym-1382885"></a>

## SupportsCachingMeshDrawCommands

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1874 · prototype

```
bool SupportsCachingMeshDrawCommands(const FMeshBatch & MeshBatch,ERHIFeatureLevel::Type FeatureLevel)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347241)

Комментарий исходника

```
Returns if specified mesh command can be cached, or needs to be recreated every frame; this is a slightly slower version
used for materials with external textures that need invalidating their PSOs.
```

<a id="sym-1382886"></a>

## SupportsNaniteRendering

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1879 · prototype

```
bool SupportsNaniteRendering(const FVertexFactory * RESTRICT VertexFactory,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347242)

Комментарий исходника

```
Returns if specified mesh can be rendered via Nanite.
```

<a id="sym-1382887"></a>

## SupportsNaniteRendering

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1881 · prototype

```
bool SupportsNaniteRendering(const FVertexFactory * RESTRICT VertexFactory,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,const class FMaterialRenderProxy * MaterialRenderProxy,ERHIFeatureLevel::Type FeatureLevel)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347243)

<a id="sym-1382888"></a>

## SupportsNaniteRendering

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1883 · prototype

```
bool SupportsNaniteRendering(const class FVertexFactoryType * RESTRICT VertexFactoryType,const class FMaterial & Material,ERHIFeatureLevel::Type FeatureLevel)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347244)

<a id="sym-1382889"></a>

## IsParallelGatherDynamicMeshElementsEnabled

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1886 · prototype

```
bool IsParallelGatherDynamicMeshElementsEnabled()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347233)

Комментарий исходника

```
Whether scene proxies will have GetDynamicMeshElements called in parallel.
```

<a id="sym-1382890"></a>

## IsParallelGatherDynamicRayTracingInstancesEnabled

Source/Runtime/Engine/Public/PrimitiveSceneProxy.h, строка 1889 · prototype

```
bool IsParallelGatherDynamicRayTracingInstancesEnabled()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347235)

Комментарий исходника

```
Whether scene proxies will have GetDynamicRayTracingInstances called in parallel.
```

<a id="sym-1382891"></a>

## FPrimitiveSceneProxyDesc::FPrimitiveSceneProxyDesc

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 13 · prototype

```
FPrimitiveSceneProxyDesc::FPrimitiveSceneProxyDesc()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347345)

<a id="sym-1382892"></a>

## FPrimitiveSceneProxyDesc::FPrimitiveSceneProxyDesc

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 14 · prototype

```
FPrimitiveSceneProxyDesc::FPrimitiveSceneProxyDesc(const UPrimitiveComponent *)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347250)

<a id="sym-1382893"></a>

## FPrimitiveSceneProxyDesc::~FPrimitiveSceneProxyDesc

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 15 · prototype

```
FPrimitiveSceneProxyDesc::~FPrimitiveSceneProxyDesc()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347346)

<a id="sym-1382894"></a>

## FPrimitiveSceneProxyDesc::InitializeFromPrimitiveComponent

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 17 · prototype

```
void FPrimitiveSceneProxyDesc::InitializeFromPrimitiveComponent(const UPrimitiveComponent *)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347347)

<a id="sym-1382895"></a>

## FPrimitiveSceneProxyDesc::IsVisible

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 147 · function

```
bool FPrimitiveSceneProxyDesc::IsVisible() const
```

AST · строки 147–150

```
149 Возвращает bIsVisible
```

<a id="sym-1382896"></a>

## FPrimitiveSceneProxyDesc::IsVisibleEditor

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 152 · function

```
bool FPrimitiveSceneProxyDesc::IsVisibleEditor() const
```

AST · строки 152–155

```
154 Возвращает bIsVisibleEditor
```

<a id="sym-1382897"></a>

## FPrimitiveSceneProxyDesc::ShouldRenderSelected

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 157 · function

```
bool FPrimitiveSceneProxyDesc::ShouldRenderSelected() const
```

AST · строки 157–160

```
159 Возвращает bShouldRenderSelected
```

<a id="sym-1382898"></a>

## FPrimitiveSceneProxyDesc::IsComponentIndividuallySelected

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 162 · function

```
bool FPrimitiveSceneProxyDesc::IsComponentIndividuallySelected() const
```

AST · строки 162–165

```
164 Возвращает bIndividuallySelected
```

<a id="sym-1382899"></a>

## FPrimitiveSceneProxyDesc::GetStaticDepthPriorityGroup

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 167 · function

```
ESceneDepthPriorityGroup FPrimitiveSceneProxyDesc::GetStaticDepthPriorityGroup() const
```

AST · строки 167–170

```
169 Возвращает DepthPriorityGroup
```

<a id="sym-1382900"></a>

## FPrimitiveSceneProxyDesc::HasStaticLighting

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 172 · function

```
bool FPrimitiveSceneProxyDesc::HasStaticLighting() const
```

AST · строки 172–175

```
174 Возвращает bHasStaticLighting
```

<a id="sym-1382901"></a>

## FPrimitiveSceneProxyDesc::IsCollisionEnabled

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 177 · function

```
bool FPrimitiveSceneProxyDesc::IsCollisionEnabled() const
```

AST · строки 177–180

```
179 Возвращает bCollisionEnabled
```

<a id="sym-1382902"></a>

## FPrimitiveSceneProxyDesc::IsPrecomputedLightingValid

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 182 · function

```
bool FPrimitiveSceneProxyDesc::IsPrecomputedLightingValid() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 182–185

```
184 Возвращает false
```

<a id="sym-1382903"></a>

## FPrimitiveSceneProxyDesc::HasValidSettingsForStaticLighting

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 187 · function

```
bool FPrimitiveSceneProxyDesc::HasValidSettingsForStaticLighting() const
```

AST · строки 187–190

```
189 Возвращает bHasValidSettingsForStaticLighting
```

<a id="sym-1382904"></a>

## FPrimitiveSceneProxyDesc::GetShadowIndirectOnly

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 192 · function

```
bool FPrimitiveSceneProxyDesc::GetShadowIndirectOnly() const
```

AST · строки 192–195

```
194 Возвращает bShadowIndirectOnly
```

<a id="sym-1382905"></a>

## FPrimitiveSceneProxyDesc::GetLevelInstanceEditingState

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 197 · function

```
bool FPrimitiveSceneProxyDesc::GetLevelInstanceEditingState() const
```

AST · строки 197–200

```
199 Возвращает bLevelInstanceEditingState
```

<a id="sym-1382906"></a>

## FPrimitiveSceneProxyDesc::IsHidden

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 202 · function

```
bool FPrimitiveSceneProxyDesc::IsHidden() const
```

AST · строки 202–205

```
204 Возвращает bIsHidden
```

<a id="sym-1382907"></a>

## FPrimitiveSceneProxyDesc::IsOwnerEditorOnly

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 207 · function

```
bool FPrimitiveSceneProxyDesc::IsOwnerEditorOnly() const
```

AST · строки 207–210

```
209 Возвращает bIsOwnerEditorOnly
```

<a id="sym-1382908"></a>

## FPrimitiveSceneProxyDesc::UsePSOPrecacheFallbackMaterial

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 212 · function

```
bool FPrimitiveSceneProxyDesc::UsePSOPrecacheFallbackMaterial() const
```

AST · строки 212–215

```
214 Возвращает bUsePSOPrecacheFallbackMaterial
```

<a id="sym-1382909"></a>

## FPrimitiveSceneProxyDesc::SupportsWorldPositionOffsetVelocity

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 217 · function

```
bool FPrimitiveSceneProxyDesc::SupportsWorldPositionOffsetVelocity() const
```

AST · строки 217–220

```
219 Возвращает bSupportsWorldPositionOffsetVelocity
```

<a id="sym-1382910"></a>

## FPrimitiveSceneProxyDesc::IsFirstPersonRelevant

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 222 · function

```
bool FPrimitiveSceneProxyDesc::IsFirstPersonRelevant() const
```

AST · строки 222–225

```
224 Возвращает bIsFirstPerson || bIsFirstPersonWorldSpaceRepresentation
```

<a id="sym-1382911"></a>

## FPrimitiveSceneProxyDesc::GetRayTracingGroupId

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 227 · function

```
int32 FPrimitiveSceneProxyDesc::GetRayTracingGroupId() const
```

AST · строки 227–230

```
229 Возвращает RayTracingGroupId
```

<a id="sym-1382912"></a>

## FPrimitiveSceneProxyDesc::GetScene

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 232 · function

```
FSceneInterface * FPrimitiveSceneProxyDesc::GetScene() const
```

AST · строки 232–235

```
234 Возвращает Scene
```

<a id="sym-1382913"></a>

## FPrimitiveSceneProxyDesc::GetCustomPrimitiveData

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 237 · function

```
const FCustomPrimitiveData & FPrimitiveSceneProxyDesc::GetCustomPrimitiveData() const
```

Границы Ctags · строки 237–241

```
239 Вызывает check(CustomPrimitiveData)
240 Возвращает *CustomPrimitiveData
```

<a id="sym-1382914"></a>

## FPrimitiveSceneProxyDesc::GetRuntimeVirtualTextures

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 243 · function

```
TArrayView<URuntimeVirtualTexture * > FPrimitiveSceneProxyDesc::GetRuntimeVirtualTextures() const
```

AST · строки 243–246

```
245 Возвращает RuntimeVirtualTextures
```

<a id="sym-1382915"></a>

## FPrimitiveSceneProxyDesc::GetVirtualTextureRenderPassType

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 248 · function

```
ERuntimeVirtualTextureMainPassType FPrimitiveSceneProxyDesc::GetVirtualTextureRenderPassType() const
```

AST · строки 248–251

```
250 Возвращает VirtualTextureRenderPassType
```

<a id="sym-1382916"></a>

## FPrimitiveSceneProxyDesc::GetVirtualTextureMainPassMaxDrawDistance

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 253 · function

```
float FPrimitiveSceneProxyDesc::GetVirtualTextureMainPassMaxDrawDistance() const
```

AST · строки 253–256

```
255 Возвращает VirtualTextureMainPassMaxDrawDistance
```

<a id="sym-1382917"></a>

## FPrimitiveSceneProxyDesc::AdditionalStatObject

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 258 · function

```
const UObject * FPrimitiveSceneProxyDesc::AdditionalStatObject() const
```

AST · строки 258–261

```
260 Возвращает AdditionalStatObjectPtr
```

<a id="sym-1382918"></a>

## FPrimitiveSceneProxyDesc::GetStatID

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 263 · function

```
TStatId FPrimitiveSceneProxyDesc::GetStatID(bool bForDeferredUse=false) const
```

AST · строки 263–266

```
265 Возвращает StatId
```

<a id="sym-1382919"></a>

## FPrimitiveSceneProxyDesc::GetPrimitiveComponentInterface

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 268 · function

```
const IPrimitiveComponent * FPrimitiveSceneProxyDesc::GetPrimitiveComponentInterface() const
```

AST · строки 268–271

```
270 Возвращает PrimitiveComponentInterface
```

<a id="sym-1382920"></a>

## FPrimitiveSceneProxyDesc::GetWorld

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 273 · function

```
UWorld * FPrimitiveSceneProxyDesc::GetWorld() const
```

AST · строки 273–277

```
275 Вызывает check(World)
276 Возвращает World
```

<a id="sym-1382921"></a>

## FPrimitiveSceneProxyDesc::GetPrimitiveSceneId

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 279 · function

```
FPrimitiveComponentId FPrimitiveSceneProxyDesc::GetPrimitiveSceneId() const
```

AST · строки 279–282

```
281 Возвращает ComponentId
```

<a id="sym-1382922"></a>

## FPrimitiveSceneProxyDesc::GetOwner

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 284 · function

```
UObject * FPrimitiveSceneProxyDesc::GetOwner() const
```

AST · строки 284–287

```
286 Возвращает Owner
```

<a id="sym-1382923"></a>

## FPrimitiveSceneProxyDesc::GetOwner

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 290 · function

```
T * FPrimitiveSceneProxyDesc::GetOwner() const
```

AST · строки 290–293

```
292 Возвращает Cast<T>(GetOwner())
```

<a id="sym-1382924"></a>

## FPrimitiveSceneProxyDesc::GetLevel

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 295 · function

```
ULevel * FPrimitiveSceneProxyDesc::GetLevel() const
```

AST · строки 295–298

```
297 Возвращает Owner ? Owner->GetTypedOuter<ULevel>() : nullptr
```

<a id="sym-1382925"></a>

## FPrimitiveSceneProxyDesc::GetPathName

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 300 · function

```
FString FPrimitiveSceneProxyDesc::GetPathName() const
```

Возвращает результат Component->GetPathName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–303

```
302 Возвращает Component->GetPathName()
```

<a id="sym-1382926"></a>

## FPrimitiveSceneProxyDesc::IsHiddenEd

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 306 · function

```
bool FPrimitiveSceneProxyDesc::IsHiddenEd() const
```

AST · строки 306–309

```
308 Возвращает bIsHiddenEd
```

<a id="sym-1382927"></a>

## FPrimitiveSceneProxyDesc::GetHiddenEditorViews

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 311 · function

```
uint64 FPrimitiveSceneProxyDesc::GetHiddenEditorViews() const
```

AST · строки 311–314

```
313 Возвращает HiddenEditorViews
```

<a id="sym-1382928"></a>

## FPrimitiveSceneProxyDesc::IsOwnedByFoliage

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 316 · function

```
bool FPrimitiveSceneProxyDesc::IsOwnedByFoliage() const
```

AST · строки 316–319

```
318 Возвращает bIsOwnedByFoliage
```

<a id="sym-1382929"></a>

## FPrimitiveSceneProxyDesc::GetMeshDrawCommandStatsCategory

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 323 · function

```
FName FPrimitiveSceneProxyDesc::GetMeshDrawCommandStatsCategory() const
```

AST · строки 323–326

```
325 Возвращает MeshDrawCommandStatsCategory
```

<a id="sym-1382930"></a>

## FPrimitiveSceneProxyDesc::GetUsedMaterials

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 329 · prototype

```
void FPrimitiveSceneProxyDesc::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials=false) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347349)

<a id="sym-1382931"></a>

## FPrimitiveSceneProxyDesc::SetPSOPrecacheComponentData

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 331 · prototype

```
void FPrimitiveSceneProxyDesc::SetPSOPrecacheComponentData(const FPSOPrecacheComponentData & PrecacheComponentData)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347350)

<a id="sym-1382932"></a>

## FPrimitiveSceneProxyDesc::IsStaticMeshFirstPersonRelevant

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 334 · function

```
bool FPrimitiveSceneProxyDesc::IsStaticMeshFirstPersonRelevant() const
```

Возвращает результат IsFirstPersonRelevant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–337

```
336 Возвращает IsFirstPersonRelevant()
```

<a id="sym-1382933"></a>

## FPrimitiveSceneProxyDesc::GetComponentLevel

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 340 · function

```
ULevel * FPrimitiveSceneProxyDesc::GetComponentLevel() const
```

Возвращает результат GetLevel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 340–343

```
342 Возвращает GetLevel()
```

<a id="sym-1382934"></a>

## FPrimitiveSceneProxyDesc::ShouldRenderProxyFallbackToDefaultMaterial

Source/Runtime/Engine/Public/PrimitiveSceneProxyDesc.h, строка 346 · function

```
bool FPrimitiveSceneProxyDesc::ShouldRenderProxyFallbackToDefaultMaterial() const
```

Возвращает результат UsePSOPrecacheFallbackMaterial без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 346–349

```
348 Возвращает UsePSOPrecacheFallbackMaterial()
```

<a id="sym-1382935"></a>

## FPrimitiveSceneShaderData::FPrimitiveSceneShaderData

Source/Runtime/Engine/Public/PrimitiveSceneShaderData.h, строка 20 · function

```
FPrimitiveSceneShaderData::FPrimitiveSceneShaderData()
```

AST · строки 20–24

```
21 Инициализирует — : Data(InPlace, NoInit)
23 Вызывает Setup(GetIdentityPrimitiveParameters())
```

<a id="sym-1382936"></a>

## FPrimitiveSceneShaderData::FPrimitiveSceneShaderData

Source/Runtime/Engine/Public/PrimitiveSceneShaderData.h, строка 26 · function

```
FPrimitiveSceneShaderData::FPrimitiveSceneShaderData(const FPrimitiveUniformShaderParameters & PrimitiveUniformShaderParameters)
```

AST · строки 26–30

```
27 Инициализирует — : Data(InPlace, NoInit)
29 Вызывает Setup(PrimitiveUniformShaderParameters)
```

<a id="sym-1382937"></a>

## FPrimitiveSceneShaderData::FPrimitiveSceneShaderData

Source/Runtime/Engine/Public/PrimitiveSceneShaderData.h, строка 32 · prototype

```
FPrimitiveSceneShaderData::FPrimitiveSceneShaderData(const FPrimitiveSceneProxy * RESTRICT Proxy)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347357)

<a id="sym-1382938"></a>

## FPrimitiveSceneShaderData::BuildDataFromProxy

Source/Runtime/Engine/Public/PrimitiveSceneShaderData.h, строка 37 · prototype

```
void FPrimitiveSceneShaderData::BuildDataFromProxy(const FPrimitiveSceneProxy * RESTRICT Proxy,FVector4f * RESTRICT OutData)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347358)

Комментарий исходника

```
Directly construct the data from the proxy into an output array, removing the need to construct an intermediate.
```

<a id="sym-1382939"></a>

## FPrimitiveSceneShaderData::Setup

Source/Runtime/Engine/Public/PrimitiveSceneShaderData.h, строка 41 · prototype

```
void FPrimitiveSceneShaderData::Setup(const FPrimitiveUniformShaderParameters & PrimitiveUniformShaderParameters,FVector4f * RESTRICT OutData)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347364)

<a id="sym-1382940"></a>

## FPrimitiveSceneShaderData::Setup

Source/Runtime/Engine/Public/PrimitiveSceneShaderData.h, строка 43 · prototype

```
void FPrimitiveSceneShaderData::Setup(const FPrimitiveUniformShaderParameters & PrimitiveUniformShaderParameters)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347365)

<a id="sym-1382941"></a>

## FSinglePrimitiveStructured::FSinglePrimitiveStructured

Source/Runtime/Engine/Public/PrimitiveSceneShaderData.h, строка 49 · function

```
FSinglePrimitiveStructured::FSinglePrimitiveStructured()
```

AST · строки 49–50

```
50 Пустое тело функции.
```

<a id="sym-1382942"></a>

## FSinglePrimitiveStructured::InitRHI

Source/Runtime/Engine/Public/PrimitiveSceneShaderData.h, строка 52 · prototype

```
void FSinglePrimitiveStructured::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347355)

<a id="sym-1382943"></a>

## FSinglePrimitiveStructured::ReleaseRHI

Source/Runtime/Engine/Public/PrimitiveSceneShaderData.h, строка 54 · function

```
void FSinglePrimitiveStructured::ReleaseRHI()
```

AST · строки 54–60

```
56 Вызывает SkyIrradianceEnvironmentMapRHI.SafeRelease()
57 Вызывает SkyIrradianceEnvironmentMapSRV.SafeRelease()
58 Вызывает PrimitiveSceneDataTextureRHI.SafeRelease()
59 Вызывает PrimitiveSceneDataTextureSRV.SafeRelease()
```

<a id="sym-1382944"></a>

## FSinglePrimitiveStructured::UploadToGPU

Source/Runtime/Engine/Public/PrimitiveSceneShaderData.h, строка 62 · prototype

```
void FSinglePrimitiveStructured::UploadToGPU(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347356)

<a id="sym-1382945"></a>

## SHADER_PARAMETER

Source/Runtime/Engine/Public/PrimitiveUniformShaderParameters.h, строка 19 · prototype

```
FPrimitiveUniformShaderParameters, SHADER_PARAMETER(uint32,Flags)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1382946"></a>

## GetIdentityPrimitiveParameters

Source/Runtime/Engine/Public/PrimitiveUniformShaderParameters.h, строка 84 · prototype

```
FPrimitiveUniformShaderParameters GetIdentityPrimitiveParameters()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347367)

<a id="sym-1382947"></a>

## FIdentityPrimitiveUniformBuffer::InitContents

Source/Runtime/Engine/Public/PrimitiveUniformShaderParameters.h, строка 92 · function

```
void FIdentityPrimitiveUniformBuffer::InitContents()
```

AST · строки 92–95

```
94 Вызывает SetContents(FRenderResource::GetImmediateCommandList(), GetIdentityPrimitiveParameters())
```

<a id="sym-1382948"></a>

## FPrimitiveUniformShaderParametersBuilder::Defaults

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 20 · function

```
FPrimitiveUniformShaderParametersBuilder & FPrimitiveUniformShaderParametersBuilder::Defaults()
```

Границы Ctags · строки 20–100

```
22 Записывает в ObjectRadius значение 0.0f
25 Записывает в bCastShadow значение true
26 Записывает в bCastContactShadow значение true
27 Записывает в bEvaluateWorldPositionOffset значение true
28 Записывает в bVisibleInGame значение true
29 Записывает в bVisibleInEditor значение true
30 Записывает в bVisibleInMainPass значение true
31 Записывает в bVisibleInReflectionCaptures значение true
32 Записывает в bVisibleInRealTimeSkyCaptures значение true
33 Записывает в bVisibleInRayTracing значение true
34 Записывает в bVisibleInLumenScene значение true
37 Записывает в bReceivesDecals значение false
38 Записывает в bUseSingleSampleShadowFromStationaryLights значение false
39 Записывает в bUseVolumetricLightmap значение false
40 Записывает в bOutputVelocity значение false
41 Записывает в bHasRayTracingRepresentation значение false
42 Записывает в bHasCapsuleRepresentation значение false
43 Записывает в bHasPreSkinnedLocalBounds значение false
44 Записывает в bHasPreviousLocalToWorld значение false
45 Записывает в bHasInstanceLocalBounds значение false
46 Записывает в bCastHiddenShadow значение false
47 Записывает в bVisibleInSceneCaptureOnly значение false
48 Записывает в bHiddenInSceneCapture значение false
49 Записывает в bForceHidden значение false
50 Записывает в bHasInstanceDrawDistanceCull значение false
51 Записывает в bHasWPODisableDistance значение false
52 Записывает в bHasAlwaysEvaluateWPOMaterials значение false
53 Записывает в bReverseCulling значение false
54 Записывает в bHoldout значение false
55 Записывает в bDisableMaterialInvalidations значение false
56 Записывает в bSplineMesh значение false
57 Записывает в bSkinnedMesh значение false
58 Записывает в bAllowInstanceCullingOcclusionQueries значение false
59 Записывает в bHasPixelAnimation значение false
60 Записывает в bRayTracingFarField значение false
61 Записывает в bRayTracingHasGroupId значение false
62 Записывает в bHasPerClusterDisplacementFallbackRaster значение false
63 Записывает в bIsFirstPerson значение false
64 Записывает в bEnableObjectWorldPositionFix значение false
66 Записывает в Parameters.MaxWPOExtent значение 0.0f
67 Записывает в Parameters.MinMaterialDisplacement значение 0.0f
68 Записывает в Parameters.MaxMaterialDisplacement значение 0.0f
71 Записывает в Parameters.WireframeAndPrimitiveColor значение FVector2f(FMath::AsFloat(0xFFFFFF00), FMath::AsFloat(0xFFFFFF00))
74 Записывает в Parameters.LightmapDataIndex значение 0
75 Записывает в Parameters.LightmapUVIndex значение INDEX_NONE
76 Записывает в Parameters.SingleCaptureIndex значение INDEX_NONE
77 Записывает в Parameters.PersistentPrimitiveIndex значение INDEX_NONE
78 Записывает в Parameters.PrimitiveComponentId значение ~uint32(0u)
81 Записывает в Parameters.NaniteResourceID значение INDEX_NONE
82 Записывает в Parameters.NaniteHierarchyOffset значение INDEX_NONE
83 Записывает в Parameters.NaniteAssemblyTransformOffset значение INDEX_NONE
84 Записывает в Parameters.PackedNaniteFlags значение 0
85 Записывает в Parameters.NaniteRayTracingDataOffset значение INDEX_NONE
88 Записывает в Parameters.InstanceSceneDataOffset значение INDEX_NONE
89 Записывает в Parameters.NumInstanceSceneDataEntries значение 0
90 Записывает в Parameters.InstancePayloadDataOffset значение INDEX_NONE
91 Записывает в Parameters.InstancePayloadDataStride значение 0
92 Записывает в Parameters.InstancePayloadExtensionSize значение 0
94 Записывает в Parameters.MeshPaintTextureDescriptor значение FUintVector2(0, 0)
95 Записывает в Parameters.MaterialCacheDescriptor значение 0
97 Записывает в LightingChannels значение GetDefaultLightingChannelMask()
99 Возвращает CustomPrimitiveData(nullptr)
```

<a id="sym-1382949"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 108 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD(bool,ReceivesDecals)
```

[Одноимённые определения макроса](macros.md#macro-1656)

<a id="sym-1382950"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 109 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD(bool,HasRayTracingRepresentation)
```

[Одноимённые определения макроса](macros.md#macro-1656)

<a id="sym-1382951"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 110 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD(bool,HasCapsuleRepresentation)
```

[Одноимённые определения макроса](macros.md#macro-1656)

<a id="sym-1382952"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 111 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD(bool,HasInstanceLocalBounds)
```

[Одноимённые определения макроса](macros.md#macro-1656)

<a id="sym-1382953"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 112 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD(bool,CastContactShadow)
```

[Одноимённые определения макроса](macros.md#macro-1656)

<a id="sym-1382954"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 113 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD(bool,CastHiddenShadow)
```

[Одноимённые определения макроса](macros.md#macro-1656)

<a id="sym-1382955"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 114 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD(bool,CastShadow)
```

[Одноимённые определения макроса](macros.md#macro-1656)

<a id="sym-1382956"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 115 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD(bool,UseSingleSampleShadowFromStationaryLights)
```

[Одноимённые определения макроса](macros.md#macro-1656)

<a id="sym-1382957"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 116 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD(bool,UseVolumetricLightmap)
```

[Одноимённые определения макроса](macros.md#macro-1656)

<a id="sym-1382958"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 117 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD(bool,OutputVelocity)
```

[Одноимённые определения макроса](macros.md#macro-1656)

<a id="sym-1382959"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 118 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD(bool,EvaluateWorldPositionOffset)
```

[Одноимённые определения макроса](macros.md#macro-1656)

<a id="sym-1382960"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 119 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD(bool,VisibleInGame)
```

[Одноимённые определения макроса](macros.md#macro-1656)

<a id="sym-1382961"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 120 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD(bool,VisibleInEditor)
```

[Одноимённые определения макроса](macros.md#macro-1656)

<a id="sym-1382962"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 121 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD(bool,ReverseCulling)
```

[Одноимённые определения макроса](macros.md#macro-1656)

<a id="sym-1382963"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 122 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD(bool,VisibleInMainPass)
```

[Одноимённые определения макроса](macros.md#macro-1656)

<a id="sym-1382964"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 123 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD(bool,VisibleInReflectionCaptures)
```

[Одноимённые определения макроса](macros.md#macro-1656)

<a id="sym-1382965"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 124 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD(bool,VisibleInRealTimeSkyCaptures)
```

[Одноимённые определения макроса](macros.md#macro-1656)

<a id="sym-1382966"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 125 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD(bool,VisibleInRayTracing)
```

[Одноимённые определения макроса](macros.md#macro-1656)

<a id="sym-1382967"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 126 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD(bool,VisibleInLumenScene)
```

[Одноимённые определения макроса](macros.md#macro-1656)

<a id="sym-1382968"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 127 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD(bool,VisibleInSceneCaptureOnly)
```

[Одноимённые определения макроса](macros.md#macro-1656)

<a id="sym-1382969"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 128 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD(bool,HiddenInSceneCapture)
```

[Одноимённые определения макроса](macros.md#macro-1656)

<a id="sym-1382970"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 129 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD(bool,ForceHidden)
```

[Одноимённые определения макроса](macros.md#macro-1656)

<a id="sym-1382971"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 130 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD(bool,Holdout)
```

[Одноимённые определения макроса](macros.md#macro-1656)

<a id="sym-1382972"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 131 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD(bool,DisableMaterialInvalidations)
```

[Одноимённые определения макроса](macros.md#macro-1656)

<a id="sym-1382973"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 132 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD(bool,SplineMesh)
```

[Одноимённые определения макроса](macros.md#macro-1656)

<a id="sym-1382974"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 133 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD(bool,SkinnedMesh)
```

[Одноимённые определения макроса](macros.md#macro-1656)

<a id="sym-1382975"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 134 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD(bool,AllowInstanceCullingOcclusionQueries)
```

[Одноимённые определения макроса](macros.md#macro-1656)

<a id="sym-1382976"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 135 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD(bool,HasAlwaysEvaluateWPOMaterials)
```

[Одноимённые определения макроса](macros.md#macro-1656)

<a id="sym-1382977"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 136 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD(bool,HasPixelAnimation)
```

[Одноимённые определения макроса](macros.md#macro-1656)

<a id="sym-1382978"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 137 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD(bool,RayTracingFarField)
```

[Одноимённые определения макроса](macros.md#macro-1656)

<a id="sym-1382979"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 138 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD(bool,RayTracingHasGroupId)
```

[Одноимённые определения макроса](macros.md#macro-1656)

<a id="sym-1382980"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 139 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD(bool,HasPerClusterDisplacementFallbackRaster)
```

[Одноимённые определения макроса](macros.md#macro-1656)

<a id="sym-1382981"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 140 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD(bool,IsFirstPerson)
```

[Одноимённые определения макроса](macros.md#macro-1656)

<a id="sym-1382982"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 141 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_FLAG_METHOD(bool,EnableObjectWorldPositionFix)
```

[Одноимённые определения макроса](macros.md#macro-1656)

<a id="sym-1382983"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 143 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_METHOD(uint32,InstanceSceneDataOffset)
```

[Одноимённые определения макроса](macros.md#macro-1657)

<a id="sym-1382984"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 144 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_METHOD(uint32,NumInstanceSceneDataEntries)
```

[Одноимённые определения макроса](macros.md#macro-1657)

<a id="sym-1382985"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 145 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_METHOD(uint32,InstancePayloadDataOffset)
```

[Одноимённые определения макроса](macros.md#macro-1657)

<a id="sym-1382986"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 146 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_METHOD(uint32,InstancePayloadDataStride)
```

[Одноимённые определения макроса](macros.md#macro-1657)

<a id="sym-1382987"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 147 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_METHOD(uint32,InstancePayloadExtensionSize)
```

[Одноимённые определения макроса](macros.md#macro-1657)

<a id="sym-1382988"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 148 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_METHOD(int32,SingleCaptureIndex)
```

[Одноимённые определения макроса](macros.md#macro-1657)

<a id="sym-1382989"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 149 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_METHOD(int32,PersistentPrimitiveIndex)
```

[Одноимённые определения макроса](macros.md#macro-1657)

<a id="sym-1382990"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 150 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_METHOD(uint32,PrimitiveComponentId)
```

[Одноимённые определения макроса](macros.md#macro-1657)

<a id="sym-1382991"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 151 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_METHOD(uint32,NaniteResourceID)
```

[Одноимённые определения макроса](macros.md#macro-1657)

<a id="sym-1382992"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 152 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_METHOD(uint32,NaniteHierarchyOffset)
```

[Одноимённые определения макроса](macros.md#macro-1657)

<a id="sym-1382993"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 153 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_METHOD(uint32,NaniteRayTracingDataOffset)
```

[Одноимённые определения макроса](macros.md#macro-1657)

<a id="sym-1382994"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 154 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_METHOD(uint32,LightmapUVIndex)
```

[Одноимённые определения макроса](macros.md#macro-1657)

<a id="sym-1382995"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 155 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_METHOD(uint32,LightmapDataIndex)
```

[Одноимённые определения макроса](macros.md#macro-1657)

<a id="sym-1382996"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 156 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_METHOD(float,MaterialDisplacementFadeOutSize)
```

[Одноимённые определения макроса](macros.md#macro-1657)

<a id="sym-1382997"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 157 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_METHOD(FUintVector2,MeshPaintTextureDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-1657)

<a id="sym-1382998"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 158 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_METHOD(uint32,MaterialCacheDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-1657)

<a id="sym-1382999"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 159 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_METHOD(float,AnimationMinScreenSize)
```

[Одноимённые определения макроса](macros.md#macro-1657)

<a id="sym-1383000"></a>

## FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_METHOD

Source/Runtime/Engine/Public/PrimitiveUniformShaderParametersBuilder.h, строка 160 · prototype

```
FPrimitiveUniformShaderParametersBuilder::PRIMITIVE_UNIFORM_BUILDER_METHOD(FVector2f,InstancingFadeOutParams)
```

[Одноимённые определения макроса](macros.md#macro-1657)

