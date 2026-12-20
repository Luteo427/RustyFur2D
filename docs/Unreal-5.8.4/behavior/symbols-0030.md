# Записи 29001–30000

[По модулям](README.md) · [Предыдущий том](symbols-0029.md) · [Следующий том](symbols-0031.md)

<a id="sym-29001"></a>

## FMassLookAtFragment::ResetMainLookAt

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtFragments.h, строка 69 · function

```
void FMassLookAtFragment::ResetMainLookAt()
```

AST · строки 69–76

```
71 Записывает в MainTargetLocation значение FVector::ZeroVector
72 Записывает в Direction значение FVector::ForwardVector
73 Вызывает TrackedEntity.Reset()
74 Записывает в LastSeenActionID значение 0
75 Записывает в LookAtMode значение EMassLookAtMode::LookForward
```

<a id="sym-29002"></a>

## FMassLookAtFragment::ResetSystemicLookAt

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtFragments.h, строка 79 · function

```
void FMassLookAtFragment::ResetSystemicLookAt()
```

AST · строки 79–100

```
81 Если (OverrideState == EOverrideState::ActiveSystemicOnly || OverrideState == EOverrideState::OverridenSystemic || OverrideState == EOverrideState::PendingSystemicReactivation)
85   Вызывает ResetGaze()
89   Если (OverrideState == EOverrideState::ActiveSystemicOnly || OverrideState == EOverrideState::PendingSystemicReactivation)
92     Вызывает ResetMainLookAt()
93     Записывает в OverrideState значение EOverrideState::AllDisabled
95   Иначе
97     Записывает в OverrideState значение EOverrideState::ActiveOverrideOnly
```

<a id="sym-29003"></a>

## FMassLookAtRequestFragment::FMassLookAtRequestFragment

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtFragments.h, строка 211 · prototype

```
FMassLookAtRequestFragment::FMassLookAtRequestFragment()
```

Явное объявление · строки 211–211

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-29004"></a>

## FMassLookAtRequestFragment::FMassLookAtRequestFragment

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtFragments.h, строка 212 · function

```
FMassLookAtRequestFragment::FMassLookAtRequestFragment(const FMassEntityHandle ViewerEntity,const FMassLookAtPriority Priority,const EMassLookAtMode Mode)
```

AST · строки 212–217

```
213 Инициализирует — : ViewerEntity(ViewerEntity) , Priority(Priority) , LookAtMode(Mode)
216 Пустое тело функции.
```

<a id="sym-29005"></a>

## FMassLookAtRequestFragment::FMassLookAtRequestFragment

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtFragments.h, строка 219 · function

```
FMassLookAtRequestFragment::FMassLookAtRequestFragment(const FMassEntityHandle ViewerEntity,const FMassLookAtPriority Priority,const EMassLookAtMode Mode,const FMassEntityHandle Target,const EMassLookAtInterpolationSpeed InterpolationSpeed,const float CustomInterpolationSpeed)
```

AST · строки 219–231

```
226 Инициализирует — : FMassLookAtRequestFragment(ViewerEntity, Priority, Mode)
228 Записывает в TargetEntity значение Target
229 Записывает в this->InterpolationSpeed значение InterpolationSpeed
230 Записывает в this->CustomInterpolationSpeed значение CustomInterpolationSpeed
```

<a id="sym-29006"></a>

## LexToString

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtFragments.h, строка 251 · function

```
FString LexToString(const FMassLookAtRequestFragment & Fragment)
```

AST · строки 251–264

```
253 Если (Fragment.LookAtMode == EMassLookAtMode::LookAtEntity)
255   Возвращает FString::Printf(TEXT("Priority = %d Mode = %s Target = [%s]") , Fragment.Priority.Get() , *UEnum::GetValueAsString(Fragment.LookAtMode) , *LexToString(Fragment.TargetEntity))
261 Возвращает FString::Printf(TEXT("Priority=%d Mode=%s") , Fragment.Priority.Get() , *UEnum::GetValueAsString(Fragment.LookAtMode))
```

<a id="sym-29007"></a>

## FMassLookAtTrajectoryPoint::Set

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtFragments.h, строка 299 · function

```
void FMassLookAtTrajectoryPoint::Set(const FVector InPosition,const FVector2D InTangent,const float InDistanceAlongLane)
```

AST · строки 299–304

```
301 Записывает в Position значение InPosition
302 Вызывает Tangent.Set(InTangent)
303 Вызывает DistanceAlongLane.Set(InDistanceAlongLane)
```

<a id="sym-29008"></a>

## FMassLookAtTrajectoryFragment::FMassLookAtTrajectoryFragment

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtFragments.h, строка 321 · prototype

```
FMassLookAtTrajectoryFragment::FMassLookAtTrajectoryFragment()
```

Явное объявление · строки 321–321

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-29009"></a>

## FMassLookAtTrajectoryFragment::Reset

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtFragments.h, строка 325 · function

```
void FMassLookAtTrajectoryFragment::Reset()
```

Выполняет присваивание NumPoints из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 325–328

```
327 Записывает в NumPoints значение 0
```

<a id="sym-29010"></a>

## FMassLookAtTrajectoryFragment::AddPoint

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtFragments.h, строка 330 · function

```
bool FMassLookAtTrajectoryFragment::AddPoint(const FVector Position,const FVector2D Tangent,const float DistanceAlongLane)
```

AST · строки 330–339

```
332 Если (NumPoints < MaxPoints)
334   Объявляет — FMassLookAtTrajectoryPoint& Point = Points[NumPoints++];
335   Вызывает Point.Set(Position, Tangent, DistanceAlongLane)
336   Возвращает true
338 Возвращает false
```

<a id="sym-29011"></a>

## FMassLookAtTrajectoryFragment::GetPointAtDistanceExtrapolated

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtFragments.h, строка 341 · prototype

```
UE_API FVector FMassLookAtTrajectoryFragment::GetPointAtDistanceExtrapolated(const float DistanceAlongPath) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28786)

<a id="sym-29012"></a>

## UMassLookAtProcessor::UMassLookAtProcessor

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtProcessors.h, строка 31 · prototype

```
UMassLookAtProcessor::UMassLookAtProcessor()
```

[Разбор связанной реализации](symbols-0029.md#sym-28789)

<a id="sym-29013"></a>

## UMassLookAtProcessor::ConfigureQueries

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtProcessors.h, строка 35 · prototype

```
void UMassLookAtProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0029.md#sym-28790)

<a id="sym-29014"></a>

## UMassLookAtProcessor::Execute

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtProcessors.h, строка 36 · prototype

```
void UMassLookAtProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0029.md#sym-28791)

<a id="sym-29015"></a>

## UMassLookAtProcessor::FindNewGazeTarget

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtProcessors.h, строка 39 · prototype

```
void UMassLookAtProcessor::FindNewGazeTarget(const UMassNavigationSubsystem & MassNavSystem,const UMassLookAtSubsystem & LookAtSystem,const FMassEntityManager & EntityManager,const double CurrentTime,const FTransform & Transform,FMassEntityHandle Entity,FMassLookAtFragment & LookAt) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28793)

Комментарий исходника

```
Selects a nearby target if possible or use a random fixed direction
```

<a id="sym-29016"></a>

## UMassLookAtProcessor::UpdateLookAtTrajectory

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtProcessors.h, строка 48 · prototype

```
void UMassLookAtProcessor::UpdateLookAtTrajectory(const FTransform & Transform,const FMassZoneGraphLaneLocationFragment & ZoneGraphLocation,const FMassLookAtTrajectoryFragment & LookAtTrajectory,const bool bDisplayDebug,FMassLookAtFragment & LookAt) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28795)

Комментарий исходника

```
Updates look direction based on look at trajectory.
```

<a id="sym-29017"></a>

## UMassLookAtProcessor::UpdateLookAtTrackedEntity

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtProcessors.h, строка 52 · prototype

```
void UMassLookAtProcessor::UpdateLookAtTrackedEntity(const FMassEntityManager & EntityManager,const FTransform & Transform,const bool bDisplayDebug,FMassLookAtFragment & LookAt) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28796)

Комментарий исходника

```
Updates look at based on tracked entity.
```

<a id="sym-29018"></a>

## UMassLookAtProcessor::UpdateGazeTrackedEntity

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtProcessors.h, строка 55 · prototype

```
bool UMassLookAtProcessor::UpdateGazeTrackedEntity(const FMassEntityManager & EntityManager,const FTransform & Transform,const bool bDisplayDebug,FMassLookAtFragment & LookAt) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28797)

Комментарий исходника

```
Updates gaze based on tracked entity.
```

<a id="sym-29019"></a>

## UMassLookAtProcessor::BuildTrajectory

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtProcessors.h, строка 58 · prototype

```
void UMassLookAtProcessor::BuildTrajectory(const UZoneGraphSubsystem & ZoneGraphSubsystem,const FMassZoneGraphLaneLocationFragment & LaneLocation,const FMassZoneGraphShortPathFragment & ShortPath,const FMassEntityHandle Entity,const bool bDisplayDebug,FMassLookAtTrajectoryFragment & LookAtTrajectory)
```

[Разбор связанной реализации](symbols-0029.md#sym-28798)

Комментарий исходника

```
Builds look at trajectory along the current path.
```

<a id="sym-29020"></a>

## UMassLookAtTargetGridProcessor::UMassLookAtTargetGridProcessor

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtProcessors.h, строка 92 · prototype

```
UMassLookAtTargetGridProcessor::UMassLookAtTargetGridProcessor()
```

[Разбор связанной реализации](symbols-0029.md#sym-28799)

<a id="sym-29021"></a>

## UMassLookAtTargetGridProcessor::ConfigureQueries

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtProcessors.h, строка 96 · prototype

```
void UMassLookAtTargetGridProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0029.md#sym-28800)

<a id="sym-29022"></a>

## UMassLookAtTargetGridProcessor::Execute

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtProcessors.h, строка 97 · prototype

```
void UMassLookAtTargetGridProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0029.md#sym-28801)

<a id="sym-29023"></a>

## UMassLookAtTargetRemoverProcessor::UMassLookAtTargetRemoverProcessor

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtProcessors.h, строка 110 · prototype

```
UMassLookAtTargetRemoverProcessor::UMassLookAtTargetRemoverProcessor()
```

[Разбор связанной реализации](symbols-0029.md#sym-28805)

<a id="sym-29024"></a>

## UMassLookAtTargetRemoverProcessor::ConfigureQueries

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtProcessors.h, строка 113 · prototype

```
void UMassLookAtTargetRemoverProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0029.md#sym-28806)

<a id="sym-29025"></a>

## UMassLookAtTargetRemoverProcessor::Execute

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtProcessors.h, строка 114 · prototype

```
void UMassLookAtTargetRemoverProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0029.md#sym-28807)

<a id="sym-29026"></a>

## UMassLookAtRequestInitializer::UMassLookAtRequestInitializer

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtProcessors.h, строка 125 · prototype

```
UMassLookAtRequestInitializer::UMassLookAtRequestInitializer()
```

[Разбор связанной реализации](symbols-0029.md#sym-28809)

<a id="sym-29027"></a>

## UMassLookAtRequestInitializer::ConfigureQueries

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtProcessors.h, строка 128 · prototype

```
void UMassLookAtRequestInitializer::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0029.md#sym-28810)

<a id="sym-29028"></a>

## UMassLookAtRequestInitializer::Execute

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtProcessors.h, строка 129 · prototype

```
void UMassLookAtRequestInitializer::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0029.md#sym-28811)

<a id="sym-29029"></a>

## UMassLookAtRequestDeinitializer::UMassLookAtRequestDeinitializer

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtProcessors.h, строка 142 · prototype

```
UMassLookAtRequestDeinitializer::UMassLookAtRequestDeinitializer()
```

[Разбор связанной реализации](symbols-0029.md#sym-28813)

<a id="sym-29030"></a>

## UMassLookAtRequestDeinitializer::ConfigureQueries

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtProcessors.h, строка 145 · prototype

```
void UMassLookAtRequestDeinitializer::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0029.md#sym-28814)

<a id="sym-29031"></a>

## UMassLookAtRequestDeinitializer::Execute

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtProcessors.h, строка 146 · prototype

```
void UMassLookAtRequestDeinitializer::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0029.md#sym-28815)

<a id="sym-29032"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtSettings.h, строка 9 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnMassLookAtPrioritiesChanged)
```

Явное объявление · строки 9–9

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMassLookAtPrioritiesChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-29033"></a>

## UMassLookAtSettings::UMassLookAtSettings

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtSettings.h, строка 19 · prototype

```
UMassLookAtSettings::UMassLookAtSettings(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0029.md#sym-28817)

<a id="sym-29034"></a>

## UMassLookAtSettings::PostEditChangeChainProperty

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtSettings.h, строка 22 · prototype

```
void UMassLookAtSettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0029.md#sym-28818)

<a id="sym-29035"></a>

## UMassLookAtSettings::GetValidPriorityInfos

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtSettings.h, строка 25 · prototype

```
void UMassLookAtSettings::GetValidPriorityInfos(TArray<FMassLookAtPriorityInfo> & OutInfos) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28819)

<a id="sym-29036"></a>

## UMassLookAtSettings::GetDefaultTargetLocationOffset

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtSettings.h, строка 28 · function

```
FVector UMassLookAtSettings::GetDefaultTargetLocationOffset() const
```

AST · строки 28–31

```
30 Возвращает DefaultTargetLocationOffset
```

<a id="sym-29037"></a>

## UMassLookAtSettings::GetTargetHeightRatio

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtSettings.h, строка 39 · function

```
double UMassLookAtSettings::GetTargetHeightRatio() const
```

AST · строки 39–42

```
41 Возвращает TargetHeightRatio
```

<a id="sym-29038"></a>

## UMassLookAtSettings::GetFixedOffsetFromTargetHeight

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtSettings.h, строка 49 · function

```
double UMassLookAtSettings::GetFixedOffsetFromTargetHeight() const
```

AST · строки 49–52

```
51 Возвращает FixedOffsetFromTargetHeight
```

<a id="sym-29039"></a>

## FMassLookAtRequestHandle::FMassLookAtRequestHandle

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtSubsystem.h, строка 18 · prototype

```
FMassLookAtRequestHandle::FMassLookAtRequestHandle()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-29040"></a>

## FMassLookAtRequestHandle::FMassLookAtRequestHandle

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtSubsystem.h, строка 20 · function

```
FMassLookAtRequestHandle::FMassLookAtRequestHandle(const FMassEntityHandle & Request,const FMassEntityHandle & Target,const bool bTargetEntityOwnedByRequest)
```

AST · строки 20–25

```
21 Инициализирует — : Request(Request) , Target(Target) , bTargetEntityOwnedByRequest(bTargetEntityOwnedByRequest)
24 Пустое тело функции.
```

<a id="sym-29041"></a>

## UMassLookAtSubsystem::CreateLookAtPositionRequest

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtSubsystem.h, строка 68 · prototype

```
UE_API FMassLookAtRequestHandle UMassLookAtSubsystem::CreateLookAtPositionRequest(AActor * ViewerActor,FMassLookAtPriority Priority,FVector TargetLocation,EMassLookAtInterpolationSpeed InterpolationSpeed=EMassLookAtInterpolationSpeed::Regular,float CustomInterpolationSpeed=1.5f) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28827)

Комментарий исходника

```
Creates a new LookAt request using the provided parameters for the mass entity associated to 'ViewerActor', if any.
@param ViewerActor Actor associated to the mass entity that needs to perform the LookAt
@param Priority Priority assigned to the request that will influence selected request when multiple requests are sent to the same entity
@param TargetLocation Static location used as target
@param InterpolationSpeed Optional parameter to use predefined interpolation speed
@param CustomInterpolationSpeed Optional parameter to specify a custom interpolation speed when 'InterpolationSpeed' is set to EMassLookAtInterpolationSpeed::Custom
Method will log an error if it fails (e.g., no associated mass entity).
```

<a id="sym-29042"></a>

## UMassLookAtSubsystem::CreateLookAtActorRequest

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtSubsystem.h, строка 85 · prototype

```
UE_API FMassLookAtRequestHandle UMassLookAtSubsystem::CreateLookAtActorRequest(AActor * ViewerActor,FMassLookAtPriority Priority,AActor * TargetActor,EMassLookAtInterpolationSpeed InterpolationSpeed=EMassLookAtInterpolationSpeed::Regular,float CustomInterpolationSpeed=1.5f) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28829)

Комментарий исходника

```
Creates a new LookAt request using the provided parameters for the mass entity associated to 'ViewerActor', if any.
@param ViewerActor Actor associated to the mass entity that needs to perform the LookAt
@param Priority Priority assigned to the request that will influence selected request when multiple requests are sent to the same entity
@param TargetActor Actor used as reference for the target location. If the actor has an associated mass entity then the target
location will be updated during the request lifetime. Otherwise, the actor location will be used to create a LookAt using a static target location
@param InterpolationSpeed Optional parameter to use predefined interpolation speed
@param CustomInterpolationSpeed Optional parameter to specify a custom interpolation speed when 'InterpolationSpeed' is set to EMassLookAtInterpolationSpeed::Custom
Method will log an error if it fails (e.g., no associated mass entity for viewer)
```

<a id="sym-29043"></a>

## UMassLookAtSubsystem::DeleteRequest

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtSubsystem.h, строка 96 · prototype

```
UE_API void UMassLookAtSubsystem::DeleteRequest(FMassLookAtRequestHandle RequestHandle) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28831)

Комментарий исходника

```
Removes given request from the active LookAt requests.
Method will log an error if it fails (e.g., invalid request handle).
```

<a id="sym-29044"></a>

## UMassLookAtSubsystem::RegisterRequests

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtSubsystem.h, строка 104 · prototype

```
UE_API void UMassLookAtSubsystem::RegisterRequests(const FMassExecutionContext & InContext,TArray<FRequest> && InRequests)
```

[Разбор связанной реализации](symbols-0029.md#sym-28835)

Комментарий исходника

```
Appends the provided requests to the active ones, then updates the LookAt fragments
of the referenced entity if required.
@param InContext Context that is used to push deferred commands
@param InRequests List of new request to register
```

<a id="sym-29045"></a>

## UMassLookAtSubsystem::UnregisterRequests

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtSubsystem.h, строка 112 · prototype

```
UE_API void UMassLookAtSubsystem::UnregisterRequests(const FMassExecutionContext & InContext,TConstArrayView<FMassEntityHandle> InRequests)
```

[Разбор связанной реализации](symbols-0029.md#sym-28836)

Комментарий исходника

```
Unregisters the provided requests from the list of active ones, then updates the LookAt fragments
of the referenced entity if required.
@param InContext Context that is used to push deferred commands
@param InRequests List of request to unregister
```

<a id="sym-29046"></a>

## UMassLookAtSubsystem::AddTarget

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtSubsystem.h, строка 121 · function

```
UE::Mass::LookAt::FTargetHashGrid2D::FCellLocation UMassLookAtSubsystem::AddTarget(const FMassEntityHandle InEntity,const FMassLookAtTargetFragment & InTarget,const FBox & InBounds)
```

AST · строки 121–125

```
123 Вызывает UE_MT_SCOPED_WRITE_ACCESS(TargetGridAccessDetector)
124 Возвращает TargetGrid.Add(UE::Mass::LookAt::FTargetHashGrid2D::ItemIDType{InEntity, InTarget.Priority.Get()}, InBounds)
```

<a id="sym-29047"></a>

## UMassLookAtSubsystem::MoveTarget

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtSubsystem.h, строка 134 · function

```
UE::Mass::LookAt::FTargetHashGrid2D::FCellLocation UMassLookAtSubsystem::MoveTarget(const FMassEntityHandle InEntity,const FMassLookAtTargetFragment & InTarget,const FBox & InNewBounds)
```

AST · строки 134–138

```
136 Вызывает UE_MT_SCOPED_WRITE_ACCESS(TargetGridAccessDetector)
137 Возвращает TargetGrid.Move(UE::Mass::LookAt::FTargetHashGrid2D::ItemIDType{InEntity, InTarget.Priority.Get()}, InTarget.CellLocation, InNewBounds)
```

<a id="sym-29048"></a>

## UMassLookAtSubsystem::BatchMoveTarget

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtSubsystem.h, строка 145 · function

```
void UMassLookAtSubsystem::BatchMoveTarget(const TArrayView<TTuple<const FMassEntityHandle,FMassLookAtTargetFragment &,const FBox>> InUpdates)
```

AST · строки 145–157

```
147 Вызывает UE_MT_SCOPED_WRITE_ACCESS(TargetGridAccessDetector)
148 Объявляет — TArray<UE::Mass::LookAt::FTargetHashGrid2D::FCellLocation> UpdatedLocations;
149 Вызывает UpdatedLocations.Reserve(InUpdates.Num())
150 Перебор — for (TTuple<const FMassEntityHandle, FMassLookAtTargetFragment&, const FBox>& UpdateInfo : InUpdates)
152   Записывает в UpdateInfo.Get<1>().CellLocation значение TargetGrid.Move( /*Item*/UE::Mass::LookAt::FTargetHashGrid2D::ItemIDType{UpdateInfo.Get<0>(), UpdateInfo.Get<1>().Priority.Get()}, /*OldCellLocation*/UpdateInfo.Get<1>().CellLocation, /*NewBounds*/UpdateInfo.Get<2>())
```

<a id="sym-29049"></a>

## UMassLookAtSubsystem::RemoveTarget

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtSubsystem.h, строка 164 · function

```
void UMassLookAtSubsystem::RemoveTarget(const FMassEntityHandle InEntity,const FMassLookAtTargetFragment & InTarget)
```

AST · строки 164–168

```
166 Вызывает UE_MT_SCOPED_WRITE_ACCESS(TargetGridAccessDetector)
167 Вызывает TargetGrid.Remove(UE::Mass::LookAt::FTargetHashGrid2D::ItemIDType{InEntity, InTarget.Priority.Get()}, InTarget.CellLocation)
```

<a id="sym-29050"></a>

## UMassLookAtSubsystem::Query

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtSubsystem.h, строка 176 · function

```
bool UMassLookAtSubsystem::Query(const FBox & InQueryBox,OutT & OutEntities) const
```

AST · строки 176–181

```
178 Вызывает UE_MT_SCOPED_READ_ACCESS(TargetGridAccessDetector)
179 Вызывает TargetGrid.Query(InQueryBox, OutEntities)
180 Возвращает OutEntities.Num() > 0
```

<a id="sym-29051"></a>

## UMassLookAtSubsystem::DebugGetRegisteredTargetCount

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtSubsystem.h, строка 184 · function

```
int32 UMassLookAtSubsystem::DebugGetRegisteredTargetCount() const
```

AST · строки 184–187

```
186 Возвращает TargetGrid.GetItems().Num()
```

<a id="sym-29052"></a>

## UMassLookAtSubsystem::DebugGetRequestArchetype

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtSubsystem.h, строка 190 · function

```
const FMassArchetypeHandle & UMassLookAtSubsystem::DebugGetRequestArchetype() const
```

Границы Ctags · строки 190–193

```
192 Возвращает RequestArchetype
```

<a id="sym-29053"></a>

## UMassLookAtSubsystem::DebugGetTargetArchetype

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtSubsystem.h, строка 196 · function

```
const FMassArchetypeHandle & UMassLookAtSubsystem::DebugGetTargetArchetype() const
```

Границы Ctags · строки 196–199

```
198 Возвращает TargetArchetype
```

<a id="sym-29054"></a>

## UMassLookAtSubsystem::DebugGetRequestsString

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtSubsystem.h, строка 203 · prototype

```
UE_API FString UMassLookAtSubsystem::DebugGetRequestsString(FMassEntityHandle InEntity) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28839)

Комментарий исходника

```
@return String detailing all requests registered for a given entity.
```

<a id="sym-29055"></a>

## UMassLookAtSubsystem::Initialize

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtSubsystem.h, строка 208 · prototype

```
UE_API void UMassLookAtSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0029.md#sym-28833)

<a id="sym-29056"></a>

## UMassLookAtSubsystem::GetStatId

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtSubsystem.h, строка 209 · prototype

```
UE_API TStatId UMassLookAtSubsystem::GetStatId() const
```

[Разбор связанной реализации](symbols-0029.md#sym-28834)

<a id="sym-29057"></a>

## UMassLookAtSubsystem::UpdateLookAts

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtSubsystem.h, строка 217 · prototype

```
UE_API void UMassLookAtSubsystem::UpdateLookAts(const FMassExecutionContext & Context,TConstArrayView<int32> DirtyViewers)
```

[Разбор связанной реализации](symbols-0029.md#sym-28837)

Комментарий исходника

```
Called after registering/unregistering requests to update the LookAtFragment of all viewer entities
referenced in those requests
```

<a id="sym-29058"></a>

## UMassLookAtSubsystem::UE_MT_DECLARE_RW_ACCESS_DETECTOR

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtSubsystem.h, строка 245 · prototype

```
UMassLookAtSubsystem::UE_MT_DECLARE_RW_ACCESS_DETECTOR(RequestsAccessDetector)
```

[Одноимённые определения макроса](macros.md#macro-1949)

Комментарий исходника

```
Multithread access detector to detect threading issues with any list of requests
```

<a id="sym-29059"></a>

## UMassLookAtSubsystem::UE_MT_DECLARE_RW_ACCESS_DETECTOR

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtSubsystem.h, строка 251 · prototype

```
UMassLookAtSubsystem::UE_MT_DECLARE_RW_ACCESS_DETECTOR(TargetGridAccessDetector)
```

[Одноимённые определения макроса](macros.md#macro-1949)

Комментарий исходника

```
Multithread access detector to detect threading issues with the hash grid
```

<a id="sym-29060"></a>

## UMassLookAtTargetTrait::BuildTemplate

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtTargetTrait.h, строка 19 · prototype

```
void UMassLookAtTargetTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28840)

<a id="sym-29061"></a>

## UMassLookAtTrait::BuildTemplate

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtTrait.h, строка 18 · prototype

```
void UMassLookAtTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28842)

<a id="sym-29062"></a>

## UE::Mass::LookAt::FTargetHashGridItem::FTargetHashGridItem

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtTypes.h, строка 19 · function

```
UE::Mass::LookAt::FTargetHashGridItem::FTargetHashGridItem(const FMassEntityHandle & TargetEntity,const uint8 Priority)
```

AST · строки 19–23

```
20 Инициализирует — : TargetEntity(TargetEntity) , Priority(Priority)
22 Пустое тело функции.
```

<a id="sym-29063"></a>

## UE::Mass::LookAt::FTargetHashGridItem::operator ==

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtTypes.h, строка 25 · function

```
bool UE::Mass::LookAt::FTargetHashGridItem::operator ==(const FTargetHashGridItem & RHS) const
```

Результат определяет оператор == для левого операнда TargetEntity и правого операнда RHS.TargetEntity.

AST · строки 25–29

```
28 Возвращает TargetEntity == RHS.TargetEntity
```

<a id="sym-29064"></a>

## UE::Mass::LookAt::FTargetHashGridItem::operator !=

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtTypes.h, строка 31 · function

```
bool UE::Mass::LookAt::FTargetHashGridItem::operator !=(const FTargetHashGridItem & RHS) const
```

AST · строки 31–34

```
33 Возвращает !(*this == RHS)
```

<a id="sym-29065"></a>

## FMassLookAtPriority::FMassLookAtPriority

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtTypes.h, строка 75 · prototype

```
FMassLookAtPriority::FMassLookAtPriority()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-29066"></a>

## FMassLookAtPriority::FMassLookAtPriority

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtTypes.h, строка 77 · function

```
FMassLookAtPriority::FMassLookAtPriority(const uint8 InBit)
```

AST · строки 77–81

```
78 Инициализирует — : Value(InBit)
80 Вызывает check(InBit <= static_cast<uint8>(EMassLookAtPriorities::MaxPriorities))
```

<a id="sym-29067"></a>

## FMassLookAtPriority::Set

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtTypes.h, строка 83 · function

```
void FMassLookAtPriority::Set(const uint8 InBit)
```

AST · строки 83–87

```
85 Вызывает check(InBit <= static_cast<uint8>(EMassLookAtPriorities::MaxPriorities))
86 Записывает в Value значение InBit
```

<a id="sym-29068"></a>

## FMassLookAtPriority::Get

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtTypes.h, строка 89 · function

```
uint8 FMassLookAtPriority::Get() const
```

AST · строки 89–92

```
91 Возвращает Value
```

<a id="sym-29069"></a>

## FMassLookAtPriority::Reset

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtTypes.h, строка 94 · function

```
void FMassLookAtPriority::Reset()
```

Выполняет присваивание Value из NoneValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 94–97

```
96 Записывает в Value значение NoneValue
```

<a id="sym-29070"></a>

## FMassLookAtPriority::IsValid

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtTypes.h, строка 99 · function

```
bool FMassLookAtPriority::IsValid() const
```

Результат определяет оператор != для левого операнда Value и правого операнда NoneValue.

AST · строки 99–102

```
101 Возвращает Value != NoneValue
```

<a id="sym-29071"></a>

## FMassLookAtPriority::operator ==

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtTypes.h, строка 104 · function

```
bool FMassLookAtPriority::operator ==(const FMassLookAtPriority & RHS) const
```

Результат определяет оператор == для левого операнда Value и правого операнда RHS.Value.

AST · строки 104–107

```
106 Возвращает Value == RHS.Value
```

<a id="sym-29072"></a>

## FMassLookAtPriority::operator !=

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtTypes.h, строка 109 · function

```
bool FMassLookAtPriority::operator !=(const FMassLookAtPriority & RHS) const
```

Результат определяет оператор != для левого операнда Value и правого операнда RHS.Value.

AST · строки 109–112

```
111 Возвращает Value != RHS.Value
```

<a id="sym-29073"></a>

## FMassLookAtPriorityInfo::IsValid

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtTypes.h, строка 129 · function

```
bool FMassLookAtPriorityInfo::IsValid() const
```

AST · строки 129–132

```
131 Возвращает !Name.IsNone() && Priority.IsValid()
```

<a id="sym-29074"></a>

## FMassStateTreeDependency::FMassStateTreeDependency

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeDependency.h, строка 16 · prototype

```
FMassStateTreeDependency::FMassStateTreeDependency()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-29075"></a>

## FMassStateTreeDependency::FMassStateTreeDependency

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeDependency.h, строка 17 · function

```
FMassStateTreeDependency::FMassStateTreeDependency(TNotNull<const UStruct * > InType,EMassFragmentAccess InAccess)
```

AST · строки 17–20

```
18 Инициализирует — : Type(InType) , Access(InAccess)
20 Пустое тело функции.
```

<a id="sym-29076"></a>

## UE::MassBehavior::FStateTreeDependencyBuilder::FStateTreeDependencyBuilder

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeDependency.h, строка 53 · prototype

```
UE::MassBehavior::FStateTreeDependencyBuilder::FStateTreeDependencyBuilder(TArray<FMassStateTreeDependency> & Dependencies)
```

[Разбор связанной реализации](symbols-0029.md#sym-28843)

<a id="sym-29077"></a>

## UE::MassBehavior::FStateTreeDependencyBuilder::AddReadOnly

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeDependency.h, строка 57 · function

```
FStateTreeDependencyBuilder & UE::MassBehavior::FStateTreeDependencyBuilder::AddReadOnly()
```

Границы Ctags · строки 57–61

```
59 Вызывает Add(T::StaticClass(), EAccessType::ReadOnly)
60 Возвращает *this
```

<a id="sym-29078"></a>

## UE::MassBehavior::FStateTreeDependencyBuilder::AddReadOnly

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeDependency.h, строка 65 · function

```
FStateTreeDependencyBuilder & UE::MassBehavior::FStateTreeDependencyBuilder::AddReadOnly()
```

Границы Ctags · строки 65–69

```
67 Вызывает Add(T::StaticStruct(), EAccessType::ReadOnly)
68 Возвращает *this
```

<a id="sym-29079"></a>

## UE::MassBehavior::FStateTreeDependencyBuilder::AddReadOnly

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeDependency.h, строка 73 · function

```
FStateTreeDependencyBuilder & UE::MassBehavior::FStateTreeDependencyBuilder::AddReadOnly(const T &)
```

Границы Ctags · строки 73–77

```
75 Вызывает Add(T::DataType::StaticClass(), EAccessType::ReadOnly)
76 Возвращает *this
```

<a id="sym-29080"></a>

## UE::MassBehavior::FStateTreeDependencyBuilder::AddReadOnly

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeDependency.h, строка 81 · function

```
FStateTreeDependencyBuilder & UE::MassBehavior::FStateTreeDependencyBuilder::AddReadOnly(const T &)
```

Границы Ctags · строки 81–85

```
83 Вызывает Add(T::DataType::StaticStruct(), EAccessType::ReadOnly)
84 Возвращает *this
```

<a id="sym-29081"></a>

## UE::MassBehavior::FStateTreeDependencyBuilder::AddReadWrite

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeDependency.h, строка 89 · function

```
FStateTreeDependencyBuilder & UE::MassBehavior::FStateTreeDependencyBuilder::AddReadWrite()
```

Границы Ctags · строки 89–93

```
91 Вызывает Add(T::StaticClass(), EAccessType::ReadWrite)
92 Возвращает *this
```

<a id="sym-29082"></a>

## UE::MassBehavior::FStateTreeDependencyBuilder::AddReadWrite

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeDependency.h, строка 97 · function

```
FStateTreeDependencyBuilder & UE::MassBehavior::FStateTreeDependencyBuilder::AddReadWrite()
```

Границы Ctags · строки 97–101

```
99 Вызывает Add(T::StaticStruct(), EAccessType::ReadWrite)
100 Возвращает *this
```

<a id="sym-29083"></a>

## UE::MassBehavior::FStateTreeDependencyBuilder::AddReadWrite

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeDependency.h, строка 105 · function

```
FStateTreeDependencyBuilder & UE::MassBehavior::FStateTreeDependencyBuilder::AddReadWrite(const T &)
```

Границы Ctags · строки 105–109

```
107 Вызывает Add(T::DataType::StaticClass(), EAccessType::ReadWrite)
108 Возвращает *this
```

<a id="sym-29084"></a>

## UE::MassBehavior::FStateTreeDependencyBuilder::AddReadWrite

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeDependency.h, строка 113 · function

```
FStateTreeDependencyBuilder & UE::MassBehavior::FStateTreeDependencyBuilder::AddReadWrite(const T &)
```

Границы Ctags · строки 113–117

```
115 Вызывает Add(T::DataType::StaticStruct(), EAccessType::ReadWrite)
116 Возвращает *this
```

<a id="sym-29085"></a>

## UE::MassBehavior::FStateTreeDependencyBuilder::Add

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeDependency.h, строка 120 · prototype

```
void UE::MassBehavior::FStateTreeDependencyBuilder::Add(TNotNull<const UStruct * > Struct,EAccessType Access)
```

Комментарий исходника

```
Add a dependency for a specific type.
```

<a id="sym-29086"></a>

## UE::MassBehavior::FStateTreeDependencyBuilder::GetDependencies

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeDependency.h, строка 123 · function

```
const TConstArrayView<FMassStateTreeDependency> UE::MassBehavior::FStateTreeDependencyBuilder::GetDependencies() const
```

AST · строки 123–126

```
125 Возвращает Dependencies
```

<a id="sym-29087"></a>

## FMassExecutionExtension::GetInstanceDescription

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeExecutionContext.h, строка 24 · prototype

```
FString FMassExecutionExtension::GetInstanceDescription(const FContextParameters & Context) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28852)

<a id="sym-29088"></a>

## FMassExecutionExtension::OnLinkedStateTreeOverridesSet

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeExecutionContext.h, строка 25 · prototype

```
void FMassExecutionExtension::OnLinkedStateTreeOverridesSet(const FContextParameters & Context,const FStateTreeReferenceOverrides & Overrides)
```

[Разбор связанной реализации](symbols-0029.md#sym-28853)

<a id="sym-29089"></a>

## FMassStateTreeExecutionContext::FMassStateTreeExecutionContext

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeExecutionContext.h, строка 36 · prototype

```
FMassStateTreeExecutionContext::FMassStateTreeExecutionContext(UObject & InOwner,const UStateTree & InStateTree,FStateTreeInstanceData & InInstanceData,FMassExecutionContext & InContext)
```

[Разбор связанной реализации](symbols-0029.md#sym-28848)

<a id="sym-29090"></a>

## FMassStateTreeExecutionContext::FMassStateTreeExecutionContext

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeExecutionContext.h, строка 42 · function

```
FMassStateTreeExecutionContext::FMassStateTreeExecutionContext(UObject & InOwner,const UStateTree & InStateTree,FStateTreeInstanceData & InInstanceData,FMassEntityManager & InEntityManager,UMassSignalSubsystem & InSignalSubsystem,FMassExecutionContext & InContext)
```

AST · строки 42–50

```
48 Инициализирует — : FMassStateTreeExecutionContext(InOwner, InStateTree, InInstanceData, InContext)
49 Пустое тело функции.
```

<a id="sym-29091"></a>

## FMassStateTreeExecutionContext::Start

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeExecutionContext.h, строка 53 · prototype

```
EStateTreeRunStatus FMassStateTreeExecutionContext::Start()
```

[Разбор связанной реализации](symbols-0029.md#sym-28849)

Комментарий исходника

```
Start executing.
```

<a id="sym-29092"></a>

## FMassStateTreeExecutionContext::Start

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeExecutionContext.h, строка 54 · prototype

```
EStateTreeRunStatus FMassStateTreeExecutionContext::Start(const FInstancedPropertyBag * InitialParameters,int32 RandomSeed=-1)
```

[Разбор связанной реализации](symbols-0029.md#sym-28850)

<a id="sym-29093"></a>

## FMassStateTreeExecutionContext::GetEntityManager

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeExecutionContext.h, строка 56 · function

```
FMassEntityManager & FMassStateTreeExecutionContext::GetEntityManager() const
```

Границы Ctags · строки 56–59

```
58 Возвращает GetMassEntityExecutionContext().GetEntityManagerChecked()
```

<a id="sym-29094"></a>

## FMassStateTreeExecutionContext::GetMassEntityExecutionContext

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeExecutionContext.h, строка 61 · function

```
FMassExecutionContext & FMassStateTreeExecutionContext::GetMassEntityExecutionContext() const
```

Границы Ctags · строки 61–64

```
63 Возвращает *MassEntityExecutionContext
```

<a id="sym-29095"></a>

## FMassStateTreeExecutionContext::GetEntity

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeExecutionContext.h, строка 66 · function

```
FMassEntityHandle FMassStateTreeExecutionContext::GetEntity() const
```

AST · строки 66–69

```
68 Возвращает Entity
```

<a id="sym-29096"></a>

## FMassStateTreeExecutionContext::SetEntity

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeExecutionContext.h, строка 71 · prototype

```
void FMassStateTreeExecutionContext::SetEntity(const FMassEntityHandle InEntity)
```

[Разбор связанной реализации](symbols-0029.md#sym-28851)

<a id="sym-29097"></a>

## FMassStateTreeExecutionContext::BeginDelayedTransition

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeExecutionContext.h, строка 74 · prototype

```
void FMassStateTreeExecutionContext::BeginDelayedTransition(const FStateTreeTransitionDelayedState & DelayedState)
```

[Разбор связанной реализации](symbols-0029.md#sym-28854)

<a id="sym-29098"></a>

## FMassStateTreeInstanceFragment::FMassStateTreeInstanceFragment

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeFragments.h, строка 15 · prototype

```
FMassStateTreeInstanceFragment::FMassStateTreeInstanceFragment()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-29099"></a>

## FMassStateTreeSharedFragment::FMassStateTreeSharedFragment

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeFragments.h, строка 30 · prototype

```
FMassStateTreeSharedFragment::FMassStateTreeSharedFragment()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-29100"></a>

## UMassStateTreeFragmentDestructor::UMassStateTreeFragmentDestructor

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeProcessors.h, строка 30 · prototype

```
UMassStateTreeFragmentDestructor::UMassStateTreeFragmentDestructor()
```

[Разбор связанной реализации](symbols-0029.md#sym-28859)

<a id="sym-29101"></a>

## UMassStateTreeFragmentDestructor::InitializeInternal

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeProcessors.h, строка 33 · prototype

```
void UMassStateTreeFragmentDestructor::InitializeInternal(UObject & Owner,const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0029.md#sym-28860)

<a id="sym-29102"></a>

## UMassStateTreeFragmentDestructor::ConfigureQueries

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeProcessors.h, строка 34 · prototype

```
void UMassStateTreeFragmentDestructor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0029.md#sym-28861)

<a id="sym-29103"></a>

## UMassStateTreeFragmentDestructor::Execute

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeProcessors.h, строка 35 · prototype

```
void UMassStateTreeFragmentDestructor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0029.md#sym-28862)

<a id="sym-29104"></a>

## UMassStateTreeActivationProcessor::UMassStateTreeActivationProcessor

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeProcessors.h, строка 58 · prototype

```
UMassStateTreeActivationProcessor::UMassStateTreeActivationProcessor()
```

[Разбор связанной реализации](symbols-0029.md#sym-28865)

<a id="sym-29105"></a>

## UMassStateTreeActivationProcessor::ConfigureQueries

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeProcessors.h, строка 60 · prototype

```
void UMassStateTreeActivationProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0029.md#sym-28866)

<a id="sym-29106"></a>

## UMassStateTreeActivationProcessor::Execute

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeProcessors.h, строка 61 · prototype

```
void UMassStateTreeActivationProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0029.md#sym-28867)

<a id="sym-29107"></a>

## UMassStateTreeProcessor::UMassStateTreeProcessor

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeProcessors.h, строка 77 · prototype

```
UMassStateTreeProcessor::UMassStateTreeProcessor(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0029.md#sym-28870)

<a id="sym-29108"></a>

## UMassStateTreeProcessor::SetExecutionRequirements

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeProcessors.h, строка 84 · prototype

```
void UMassStateTreeProcessor::SetExecutionRequirements(const FMassFragmentRequirements & FragmentRequirements,const FMassSubsystemRequirements & SubsystemRequirements)
```

[Разбор связанной реализации](symbols-0029.md#sym-28881)

Комментарий исходника

```
Called to configure dynamic processor's additional requirements that will ensure its located
properly within Mass's processing graph. Calling this function is allowed only until the
processor is Initialized. The function will ensure that's the case.
```

<a id="sym-29109"></a>

## UMassStateTreeProcessor::AddHandledStateTree

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeProcessors.h, строка 89 · prototype

```
void UMassStateTreeProcessor::AddHandledStateTree(TNotNull<const UStateTree * > StateTree)
```

[Разбор связанной реализации](symbols-0029.md#sym-28883)

Комментарий исходника

```
Adds StateTree to the collection of the assets this specific processor instance will handle.
```

<a id="sym-29110"></a>

## UMassStateTreeProcessor::InitializeInternal

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeProcessors.h, строка 92 · prototype

```
void UMassStateTreeProcessor::InitializeInternal(UObject & Owner,const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0029.md#sym-28871)

<a id="sym-29111"></a>

## UMassStateTreeProcessor::ConfigureQueries

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeProcessors.h, строка 93 · prototype

```
void UMassStateTreeProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0029.md#sym-28872)

<a id="sym-29112"></a>

## UMassStateTreeProcessor::SignalEntities

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeProcessors.h, строка 94 · prototype

```
void UMassStateTreeProcessor::SignalEntities(FMassEntityManager & EntityManager,FMassExecutionContext & Context,FMassSignalNameLookup & EntitySignals)
```

[Разбор связанной реализации](symbols-0029.md#sym-28873)

<a id="sym-29113"></a>

## UMassStateTreeProcessor::ExportRequirements

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeProcessors.h, строка 96 · prototype

```
void UMassStateTreeProcessor::ExportRequirements(FMassExecutionRequirements & OutRequirements) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28882)

<a id="sym-29114"></a>

## UMassStateTreeSchema::GetDependencies

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeSchema.h, строка 21 · prototype

```
const TArray<FMassStateTreeDependency> & UMassStateTreeSchema::GetDependencies() const
```

[Разбор связанной реализации](symbols-0030.md#sym-29119)

Комментарий исходника

```
Fetches a read-only view of the Mass-relevant requirements of the associated StateTee
```

<a id="sym-29115"></a>

## UMassStateTreeSchema::AllowQueuedCompilation

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeSchema.h, строка 24 · function

```
bool UMassStateTreeSchema::AllowQueuedCompilation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–28

```
27 Возвращает false
```

<a id="sym-29116"></a>

## UMassStateTreeSchema::IsStructAllowed

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeSchema.h, строка 32 · prototype

```
UE_API bool UMassStateTreeSchema::IsStructAllowed(const UScriptStruct * InScriptStruct) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28885)

<a id="sym-29117"></a>

## UMassStateTreeSchema::IsExternalItemAllowed

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeSchema.h, строка 33 · prototype

```
UE_API bool UMassStateTreeSchema::IsExternalItemAllowed(const UStruct & InStruct) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28886)

<a id="sym-29118"></a>

## UMassStateTreeSchema::Link

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeSchema.h, строка 34 · prototype

```
UE_API bool UMassStateTreeSchema::Link(FStateTreeLinker & Linker)
```

[Разбор связанной реализации](symbols-0029.md#sym-28887)

<a id="sym-29119"></a>

## UMassStateTreeSchema::GetDependencies

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeSchema.h, строка 49 · function

```
const TArray<FMassStateTreeDependency> & UMassStateTreeSchema::GetDependencies() const
```

Границы Ctags · строки 49–52

```
51 Возвращает Dependencies
```

<a id="sym-29120"></a>

## UMassStateTreeSubsystem::Initialize

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeSubsystem.h, строка 49 · prototype

```
UE_API void UMassStateTreeSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0029.md#sym-28890)

Комментарий исходника

```
USubsystem BEGIN
```

<a id="sym-29121"></a>

## UMassStateTreeSubsystem::AllocateInstanceData

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeSubsystem.h, строка 58 · prototype

```
UE_API FMassStateTreeInstanceHandle UMassStateTreeSubsystem::AllocateInstanceData(const UStateTree * StateTree)
```

[Разбор связанной реализации](symbols-0029.md#sym-28891)

Комментарий исходника

```
Allocates new instance data for specified StateTree.
@param StateTree StateTree to allocated the data for.
@return Handle to the data.
```

<a id="sym-29122"></a>

## UMassStateTreeSubsystem::FreeInstanceData

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeSubsystem.h, строка 64 · prototype

```
UE_API void UMassStateTreeSubsystem::FreeInstanceData(const FMassStateTreeInstanceHandle Handle)
```

[Разбор связанной реализации](symbols-0029.md#sym-28892)

Комментарий исходника

```
Frees instance data.
@param Handle Instance data handle to free.
```

<a id="sym-29123"></a>

## UMassStateTreeSubsystem::GetInstanceData

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeSubsystem.h, строка 67 · function

```
FStateTreeInstanceData * UMassStateTreeSubsystem::GetInstanceData(const FMassStateTreeInstanceHandle Handle)
```

AST · строки 67–71

```
69 Вызывает UE_MT_SCOPED_READ_ACCESS(InstanceDataMTDetector)
70 Возвращает IsValidHandle(Handle) ? &InstanceDataArray[Handle.GetIndex()].InstanceData : nullptr
```

<a id="sym-29124"></a>

## UMassStateTreeSubsystem::IsValidHandle

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeSubsystem.h, строка 74 · function

```
bool UMassStateTreeSubsystem::IsValidHandle(const FMassStateTreeInstanceHandle Handle) const
```

AST · строки 74–78

```
76 Вызывает UE_MT_SCOPED_READ_ACCESS(InstanceDataMTDetector)
77 Возвращает InstanceDataArray.IsValidIndex(Handle.GetIndex()) && InstanceDataArray[Handle.GetIndex()].Generation == Handle.GetGeneration()
```

<a id="sym-29125"></a>

## UMassStateTreeSubsystem::CreateProcessorForStateTree

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeSubsystem.h, строка 86 · prototype

```
UE_API void UMassStateTreeSubsystem::CreateProcessorForStateTree(TNotNull<const UStateTree * > StateTree)
```

[Разбор связанной реализации](symbols-0029.md#sym-28893)

Комментарий исходника

```
Gathers Mass-relevant processing requirements from StateTree and spawns
a dynamic processor to handle entities using this given asset
```

<a id="sym-29126"></a>

## UMassStateTreeSubsystem::UE_MT_DECLARE_TS_RW_ACCESS_DETECTOR

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeSubsystem.h, строка 99 · prototype

```
UMassStateTreeSubsystem::UE_MT_DECLARE_TS_RW_ACCESS_DETECTOR(InstanceDataMTDetector)
```

[Одноимённые определения макроса](macros.md#macro-1951)

Комментарий исходника

```
Multithread access detector to prevent attempts to allocate new instance data
from multiple threads, which is not supported by the current implementation.
@see AllocateInstanceData, FreeInstanceData, CreateProcessorForStateTree
@todo Instance data creation needs to be refactored in order to allow parallelization of StateTree activations
```

<a id="sym-29127"></a>

## UMassStateTreeTrait::BuildTemplate

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeTrait.h, строка 22 · prototype

```
UE_API void UMassStateTreeTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28894)

<a id="sym-29128"></a>

## UMassStateTreeTrait::ValidateTemplate

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeTrait.h, строка 23 · prototype

```
UE_API bool UMassStateTreeTrait::ValidateTemplate(const FMassEntityTemplateBuildContext & BuildContext,const UWorld & World,FAdditionalTraitRequirements & OutTraitRequirements) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28895)

<a id="sym-29129"></a>

## FMassStateTreeEvaluatorBase::GetDependencies

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeTypes.h, строка 54 · function

```
void FMassStateTreeEvaluatorBase::GetDependencies(UE::MassBehavior::FStateTreeDependencyBuilder & Builder) const
```

AST · строки 54–56

```
55 Пустое тело функции.
```

<a id="sym-29130"></a>

## FMassStateTreeTaskBase::GetDependencies

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeTypes.h, строка 71 · function

```
void FMassStateTreeTaskBase::GetDependencies(UE::MassBehavior::FStateTreeDependencyBuilder & Builder) const
```

AST · строки 71–73

```
72 Пустое тело функции.
```

<a id="sym-29131"></a>

## FMassStateTreeConditionBase::GetDependencies

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeTypes.h, строка 88 · function

```
void FMassStateTreeConditionBase::GetDependencies(UE::MassBehavior::FStateTreeDependencyBuilder & Builder) const
```

AST · строки 88–90

```
89 Пустое тело функции.
```

<a id="sym-29132"></a>

## FMassStateTreePropertyFunctionBase::GetDependencies

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeTypes.h, строка 105 · function

```
void FMassStateTreePropertyFunctionBase::GetDependencies(UE::MassBehavior::FStateTreeDependencyBuilder & Builder) const
```

AST · строки 105–107

```
106 Пустое тело функции.
```

<a id="sym-29133"></a>

## FMassStateTreeInstanceHandle::FMassStateTreeInstanceHandle

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeTypes.h, строка 115 · prototype

```
FMassStateTreeInstanceHandle::FMassStateTreeInstanceHandle()
```

Явное объявление · строки 115–115

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-29134"></a>

## FMassStateTreeInstanceHandle::Make

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeTypes.h, строка 118 · function

```
FMassStateTreeInstanceHandle FMassStateTreeInstanceHandle::Make(const int32 InIndex,const int32 InGeneration)
```

Возвращает результат FMassStateTreeInstanceHandle с аргументами InIndex, InGeneration. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–118

```
118 Возвращает FMassStateTreeInstanceHandle(InIndex, InGeneration)
```

<a id="sym-29135"></a>

## FMassStateTreeInstanceHandle::GetIndex

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeTypes.h, строка 121 · function

```
int32 FMassStateTreeInstanceHandle::GetIndex() const
```

AST · строки 121–121

```
121 Возвращает Index
```

<a id="sym-29136"></a>

## FMassStateTreeInstanceHandle::GetGeneration

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeTypes.h, строка 124 · function

```
int32 FMassStateTreeInstanceHandle::GetGeneration() const
```

AST · строки 124–124

```
124 Возвращает Generation
```

<a id="sym-29137"></a>

## FMassStateTreeInstanceHandle::IsValid

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeTypes.h, строка 127 · function

```
bool FMassStateTreeInstanceHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Index и правого операнда INDEX_NONE.

AST · строки 127–127

```
127 Возвращает Index != INDEX_NONE
```

<a id="sym-29138"></a>

## FMassStateTreeInstanceHandle::FMassStateTreeInstanceHandle

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassStateTreeTypes.h, строка 130 · function

```
FMassStateTreeInstanceHandle::FMassStateTreeInstanceHandle(const int32 InIndex,const int32 InGeneration)
```

AST · строки 130–130

```
130 Инициализирует — : Index(InIndex), Generation(InGeneration)
130 Пустое тело функции.
```

<a id="sym-29139"></a>

## FMassZoneGraphAnnotationVariableTickChunkFragment::UpdateChunk

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassZoneGraphAnnotationFragments.h, строка 27 · prototype

```
bool FMassZoneGraphAnnotationVariableTickChunkFragment::UpdateChunk(FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0029.md#sym-28896)

Комментарий исходника

```
Update the ticking frequency of the chunk and return if this chunk should be process this frame
```

<a id="sym-29140"></a>

## UMassZoneGraphAnnotationTagsInitializer::UMassZoneGraphAnnotationTagsInitializer

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassZoneGraphAnnotationProcessors.h, строка 26 · prototype

```
UE_API UMassZoneGraphAnnotationTagsInitializer::UMassZoneGraphAnnotationTagsInitializer()
```

[Разбор связанной реализации](symbols-0029.md#sym-28897)

<a id="sym-29141"></a>

## UMassZoneGraphAnnotationTagsInitializer::ConfigureQueries

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassZoneGraphAnnotationProcessors.h, строка 29 · prototype

```
UE_API void UMassZoneGraphAnnotationTagsInitializer::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0029.md#sym-28898)

<a id="sym-29142"></a>

## UMassZoneGraphAnnotationTagsInitializer::Execute

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassZoneGraphAnnotationProcessors.h, строка 30 · prototype

```
UE_API void UMassZoneGraphAnnotationTagsInitializer::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0029.md#sym-28899)

<a id="sym-29143"></a>

## UMassZoneGraphAnnotationTagUpdateProcessor::UMassZoneGraphAnnotationTagUpdateProcessor

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassZoneGraphAnnotationProcessors.h, строка 44 · prototype

```
UE_API UMassZoneGraphAnnotationTagUpdateProcessor::UMassZoneGraphAnnotationTagUpdateProcessor()
```

[Разбор связанной реализации](symbols-0029.md#sym-28901)

<a id="sym-29144"></a>

## UMassZoneGraphAnnotationTagUpdateProcessor::InitializeInternal

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassZoneGraphAnnotationProcessors.h, строка 47 · prototype

```
UE_API void UMassZoneGraphAnnotationTagUpdateProcessor::InitializeInternal(UObject & Owner,const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0029.md#sym-28902)

<a id="sym-29145"></a>

## UMassZoneGraphAnnotationTagUpdateProcessor::ConfigureQueries

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassZoneGraphAnnotationProcessors.h, строка 48 · prototype

```
UE_API void UMassZoneGraphAnnotationTagUpdateProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0029.md#sym-28903)

<a id="sym-29146"></a>

## UMassZoneGraphAnnotationTagUpdateProcessor::Execute

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassZoneGraphAnnotationProcessors.h, строка 49 · prototype

```
UE_API void UMassZoneGraphAnnotationTagUpdateProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0029.md#sym-28904)

<a id="sym-29147"></a>

## UMassZoneGraphAnnotationTagUpdateProcessor::UpdateAnnotationTags

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassZoneGraphAnnotationProcessors.h, строка 51 · prototype

```
UE_API void UMassZoneGraphAnnotationTagUpdateProcessor::UpdateAnnotationTags(UZoneGraphAnnotationSubsystem & ZoneGraphAnnotationSubsystem,FMassZoneGraphAnnotationFragment & AnnotationTags,const FMassZoneGraphLaneLocationFragment & LaneLocation,FMassEntityHandle Entity)
```

[Разбор связанной реализации](symbols-0029.md#sym-28906)

<a id="sym-29148"></a>

## UMassZoneGraphAnnotationTagUpdateProcessor::SignalEntities

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassZoneGraphAnnotationProcessors.h, строка 53 · prototype

```
UE_API void UMassZoneGraphAnnotationTagUpdateProcessor::SignalEntities(FMassEntityManager & EntityManager,FMassExecutionContext & Context,FMassSignalNameLookup &)
```

[Разбор связанной реализации](symbols-0029.md#sym-28907)

<a id="sym-29149"></a>

## UMassZoneGraphAnnotationTrait::BuildTemplate

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassZoneGraphAnnotationTrait.h, строка 16 · prototype

```
UE_API void UMassZoneGraphAnnotationTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28909)

<a id="sym-29150"></a>

## FMassClaimSmartObjectTask::FMassClaimSmartObjectTask

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassClaimSmartObjectTask.h, строка 54 · prototype

```
FMassClaimSmartObjectTask::FMassClaimSmartObjectTask()
```

[Разбор связанной реализации](symbols-0029.md#sym-28910)

<a id="sym-29151"></a>

## FMassClaimSmartObjectTask::Link

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassClaimSmartObjectTask.h, строка 57 · prototype

```
bool FMassClaimSmartObjectTask::Link(FStateTreeLinker & Linker)
```

[Разбор связанной реализации](symbols-0029.md#sym-28911)

<a id="sym-29152"></a>

## FMassClaimSmartObjectTask::GetInstanceDataType

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassClaimSmartObjectTask.h, строка 58 · function

```
const UStruct * FMassClaimSmartObjectTask::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-29153"></a>

## FMassClaimSmartObjectTask::EnterState

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassClaimSmartObjectTask.h, строка 59 · prototype

```
EStateTreeRunStatus FMassClaimSmartObjectTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28913)

<a id="sym-29154"></a>

## FMassClaimSmartObjectTask::ExitState

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassClaimSmartObjectTask.h, строка 60 · prototype

```
void FMassClaimSmartObjectTask::ExitState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28914)

<a id="sym-29155"></a>

## FMassClaimSmartObjectTask::Tick

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassClaimSmartObjectTask.h, строка 61 · prototype

```
EStateTreeRunStatus FMassClaimSmartObjectTask::Tick(FStateTreeExecutionContext & Context,const float DeltaTime) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28915)

<a id="sym-29156"></a>

## FMassClaimSmartObjectTask::GetDependencies

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassClaimSmartObjectTask.h, строка 62 · prototype

```
void FMassClaimSmartObjectTask::GetDependencies(UE::MassBehavior::FStateTreeDependencyBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28912)

<a id="sym-29157"></a>

## FMassFindSmartObjectTargetTask::Link

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassFindSmartObjectTargetTask.h, строка 55 · prototype

```
UE_API bool FMassFindSmartObjectTargetTask::Link(FStateTreeLinker & Linker)
```

[Разбор связанной реализации](symbols-0029.md#sym-28916)

<a id="sym-29158"></a>

## FMassFindSmartObjectTargetTask::GetInstanceDataType

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassFindSmartObjectTargetTask.h, строка 56 · function

```
const UStruct * FMassFindSmartObjectTargetTask::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-29159"></a>

## FMassFindSmartObjectTargetTask::EnterState

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassFindSmartObjectTargetTask.h, строка 60 · prototype

```
UE_API EStateTreeRunStatus FMassFindSmartObjectTargetTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28917)

<a id="sym-29160"></a>

## FMassFindSmartObjectTask::FMassFindSmartObjectTask

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassFindSmartObjectTask.h, строка 58 · prototype

```
FMassFindSmartObjectTask::FMassFindSmartObjectTask()
```

[Разбор связанной реализации](symbols-0029.md#sym-28918)

<a id="sym-29161"></a>

## FMassFindSmartObjectTask::Link

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassFindSmartObjectTask.h, строка 61 · prototype

```
bool FMassFindSmartObjectTask::Link(FStateTreeLinker & Linker)
```

[Разбор связанной реализации](symbols-0029.md#sym-28919)

<a id="sym-29162"></a>

## FMassFindSmartObjectTask::GetInstanceDataType

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassFindSmartObjectTask.h, строка 62 · function

```
const UStruct * FMassFindSmartObjectTask::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-29163"></a>

## FMassFindSmartObjectTask::ExitState

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassFindSmartObjectTask.h, строка 63 · prototype

```
void FMassFindSmartObjectTask::ExitState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28921)

<a id="sym-29164"></a>

## FMassFindSmartObjectTask::StateCompleted

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassFindSmartObjectTask.h, строка 64 · prototype

```
void FMassFindSmartObjectTask::StateCompleted(FStateTreeExecutionContext & Context,const EStateTreeRunStatus CompletionStatus,const FStateTreeActiveStates & CompletedActiveStates) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28922)

<a id="sym-29165"></a>

## FMassFindSmartObjectTask::Tick

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassFindSmartObjectTask.h, строка 65 · prototype

```
EStateTreeRunStatus FMassFindSmartObjectTask::Tick(FStateTreeExecutionContext & Context,const float DeltaTime) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28923)

<a id="sym-29166"></a>

## FMassFindSmartObjectTask::GetDependencies

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassFindSmartObjectTask.h, строка 66 · prototype

```
void FMassFindSmartObjectTask::GetDependencies(UE::MassBehavior::FStateTreeDependencyBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28920)

<a id="sym-29167"></a>

## FMassLookAtTask::Link

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassLookAtTask.h, строка 47 · prototype

```
UE_API bool FMassLookAtTask::Link(FStateTreeLinker & Linker)
```

[Разбор связанной реализации](symbols-0029.md#sym-28924)

<a id="sym-29168"></a>

## FMassLookAtTask::GetInstanceDataType

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassLookAtTask.h, строка 48 · function

```
const UStruct * FMassLookAtTask::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-29169"></a>

## FMassLookAtTask::EnterState

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassLookAtTask.h, строка 53 · prototype

```
UE_API EStateTreeRunStatus FMassLookAtTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28927)

<a id="sym-29170"></a>

## FMassLookAtTask::ExitState

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassLookAtTask.h, строка 54 · prototype

```
UE_API void FMassLookAtTask::ExitState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28928)

<a id="sym-29171"></a>

## FMassLookAtTask::Tick

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassLookAtTask.h, строка 55 · prototype

```
UE_API EStateTreeRunStatus FMassLookAtTask::Tick(FStateTreeExecutionContext & Context,const float DeltaTime) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28929)

<a id="sym-29172"></a>

## FMassLookAtTask::GetDependencies

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassLookAtTask.h, строка 56 · prototype

```
UE_API void FMassLookAtTask::GetDependencies(UE::MassBehavior::FStateTreeDependencyBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28925)

<a id="sym-29173"></a>

## FMassLookAtTask::TryActivateSystemicLookAt

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassLookAtTask.h, строка 58 · prototype

```
bool FMassLookAtTask::TryActivateSystemicLookAt(const FStateTreeExecutionContext & Context,const FInstanceDataType & InstanceData,FMassLookAtFragment & Fragment) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28926)

<a id="sym-29174"></a>

## FMassNavMeshAnimateTask::Link

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassNavMeshAnimateTask.h, строка 39 · prototype

```
UE_API bool FMassNavMeshAnimateTask::Link(FStateTreeLinker & Linker)
```

[Разбор связанной реализации](symbols-0029.md#sym-28930)

<a id="sym-29175"></a>

## FMassNavMeshAnimateTask::GetInstanceDataType

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassNavMeshAnimateTask.h, строка 41 · function

```
const UStruct * FMassNavMeshAnimateTask::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-29176"></a>

## FMassNavMeshAnimateTask::EnterState

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassNavMeshAnimateTask.h, строка 46 · prototype

```
UE_API EStateTreeRunStatus FMassNavMeshAnimateTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28931)

<a id="sym-29177"></a>

## FMassNavMeshAnimateTask::Tick

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassNavMeshAnimateTask.h, строка 47 · prototype

```
UE_API EStateTreeRunStatus FMassNavMeshAnimateTask::Tick(FStateTreeExecutionContext & Context,const float DeltaTime) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28932)

<a id="sym-29178"></a>

## FMassNavMeshFindReachablePointTask::Link

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassNavMeshFindReachablePointTask.h, строка 42 · prototype

```
bool FMassNavMeshFindReachablePointTask::Link(FStateTreeLinker & Linker)
```

[Разбор связанной реализации](symbols-0029.md#sym-28933)

<a id="sym-29179"></a>

## FMassNavMeshFindReachablePointTask::GetInstanceDataType

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassNavMeshFindReachablePointTask.h, строка 43 · function

```
const UStruct * FMassNavMeshFindReachablePointTask::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-29180"></a>

## FMassNavMeshFindReachablePointTask::EnterState

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassNavMeshFindReachablePointTask.h, строка 47 · prototype

```
EStateTreeRunStatus FMassNavMeshFindReachablePointTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28934)

<a id="sym-29181"></a>

## FMassNavMeshPathFollowTask::Link

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassNavMeshPathfollowTask.h, строка 61 · prototype

```
UE_API bool FMassNavMeshPathFollowTask::Link(FStateTreeLinker & Linker)
```

[Разбор связанной реализации](symbols-0029.md#sym-28935)

<a id="sym-29182"></a>

## FMassNavMeshPathFollowTask::GetInstanceDataType

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassNavMeshPathfollowTask.h, строка 62 · function

```
const UStruct * FMassNavMeshPathFollowTask::GetInstanceDataType() const
```

Возвращает результат FMassNavMeshPathFollowTaskInstanceData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает FMassNavMeshPathFollowTaskInstanceData::StaticStruct()
```

<a id="sym-29183"></a>

## FMassNavMeshPathFollowTask::RequestPath

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassNavMeshPathfollowTask.h, строка 64 · prototype

```
UE_API bool FMassNavMeshPathFollowTask::RequestPath(FStateTreeExecutionContext & Context,const FMassTargetLocation & InTargetLocation) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28936)

<a id="sym-29184"></a>

## FMassNavMeshPathFollowTask::UpdateShortPath

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassNavMeshPathfollowTask.h, строка 65 · prototype

```
UE_API bool FMassNavMeshPathFollowTask::UpdateShortPath(FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28937)

<a id="sym-29185"></a>

## FMassNavMeshPathFollowTask::EnterState

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassNavMeshPathfollowTask.h, строка 67 · prototype

```
UE_API EStateTreeRunStatus FMassNavMeshPathFollowTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28938)

<a id="sym-29186"></a>

## FMassNavMeshPathFollowTask::Tick

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassNavMeshPathfollowTask.h, строка 68 · prototype

```
UE_API EStateTreeRunStatus FMassNavMeshPathFollowTask::Tick(FStateTreeExecutionContext & Context,const float DeltaTime) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28939)

<a id="sym-29187"></a>

## FMassNavMeshStandTask::Link

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassNavMeshStandTask.h, строка 42 · prototype

```
UE_API bool FMassNavMeshStandTask::Link(FStateTreeLinker & Linker)
```

[Разбор связанной реализации](symbols-0029.md#sym-28940)

<a id="sym-29188"></a>

## FMassNavMeshStandTask::GetInstanceDataType

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassNavMeshStandTask.h, строка 44 · function

```
const UStruct * FMassNavMeshStandTask::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-29189"></a>

## FMassNavMeshStandTask::EnterState

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassNavMeshStandTask.h, строка 49 · prototype

```
UE_API EStateTreeRunStatus FMassNavMeshStandTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28941)

<a id="sym-29190"></a>

## FMassNavMeshStandTask::Tick

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassNavMeshStandTask.h, строка 50 · prototype

```
UE_API EStateTreeRunStatus FMassNavMeshStandTask::Tick(FStateTreeExecutionContext & Context,const float DeltaTime) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28942)

<a id="sym-29191"></a>

## FMassUseSmartObjectTask::FMassUseSmartObjectTask

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassUseSmartObjectTask.h, строка 42 · prototype

```
FMassUseSmartObjectTask::FMassUseSmartObjectTask()
```

[Разбор связанной реализации](symbols-0029.md#sym-28943)

<a id="sym-29192"></a>

## FMassUseSmartObjectTask::Link

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassUseSmartObjectTask.h, строка 45 · prototype

```
bool FMassUseSmartObjectTask::Link(FStateTreeLinker & Linker)
```

[Разбор связанной реализации](symbols-0029.md#sym-28944)

<a id="sym-29193"></a>

## FMassUseSmartObjectTask::GetInstanceDataType

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassUseSmartObjectTask.h, строка 46 · function

```
const UStruct * FMassUseSmartObjectTask::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-29194"></a>

## FMassUseSmartObjectTask::EnterState

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassUseSmartObjectTask.h, строка 47 · prototype

```
EStateTreeRunStatus FMassUseSmartObjectTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28946)

<a id="sym-29195"></a>

## FMassUseSmartObjectTask::ExitState

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassUseSmartObjectTask.h, строка 48 · prototype

```
void FMassUseSmartObjectTask::ExitState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28947)

<a id="sym-29196"></a>

## FMassUseSmartObjectTask::StateCompleted

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassUseSmartObjectTask.h, строка 49 · prototype

```
void FMassUseSmartObjectTask::StateCompleted(FStateTreeExecutionContext & Context,const EStateTreeRunStatus CompletionStatus,const FStateTreeActiveStates & CompletedActiveStates) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28948)

<a id="sym-29197"></a>

## FMassUseSmartObjectTask::Tick

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassUseSmartObjectTask.h, строка 50 · prototype

```
EStateTreeRunStatus FMassUseSmartObjectTask::Tick(FStateTreeExecutionContext & Context,const float DeltaTime) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28949)

<a id="sym-29198"></a>

## FMassUseSmartObjectTask::GetDependencies

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassUseSmartObjectTask.h, строка 51 · prototype

```
void FMassUseSmartObjectTask::GetDependencies(UE::MassBehavior::FStateTreeDependencyBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28945)

<a id="sym-29199"></a>

## FMassZoneGraphFindEscapeTarget::FMassZoneGraphFindEscapeTarget

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassZoneGraphFindEscapeTarget.h, строка 39 · prototype

```
UE_API FMassZoneGraphFindEscapeTarget::FMassZoneGraphFindEscapeTarget()
```

[Разбор связанной реализации](symbols-0029.md#sym-28950)

<a id="sym-29200"></a>

## FMassZoneGraphFindEscapeTarget::Link

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassZoneGraphFindEscapeTarget.h, строка 42 · prototype

```
UE_API bool FMassZoneGraphFindEscapeTarget::Link(FStateTreeLinker & Linker)
```

[Разбор связанной реализации](symbols-0029.md#sym-28951)

<a id="sym-29201"></a>

## FMassZoneGraphFindEscapeTarget::GetInstanceDataType

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassZoneGraphFindEscapeTarget.h, строка 43 · function

```
const UStruct * FMassZoneGraphFindEscapeTarget::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-29202"></a>

## FMassZoneGraphFindEscapeTarget::EnterState

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassZoneGraphFindEscapeTarget.h, строка 44 · prototype

```
UE_API EStateTreeRunStatus FMassZoneGraphFindEscapeTarget::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28953)

<a id="sym-29203"></a>

## FMassZoneGraphFindEscapeTarget::GetDependencies

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassZoneGraphFindEscapeTarget.h, строка 45 · prototype

```
UE_API void FMassZoneGraphFindEscapeTarget::GetDependencies(UE::MassBehavior::FStateTreeDependencyBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28952)

<a id="sym-29204"></a>

## FMassZoneGraphFindSmartObjectTarget::Link

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassZoneGraphFindSmartObjectTarget.h, строка 44 · prototype

```
UE_API bool FMassZoneGraphFindSmartObjectTarget::Link(FStateTreeLinker & Linker)
```

[Разбор связанной реализации](symbols-0029.md#sym-28954)

<a id="sym-29205"></a>

## FMassZoneGraphFindSmartObjectTarget::GetInstanceDataType

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassZoneGraphFindSmartObjectTarget.h, строка 45 · function

```
const UStruct * FMassZoneGraphFindSmartObjectTarget::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-29206"></a>

## FMassZoneGraphFindSmartObjectTarget::EnterState

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassZoneGraphFindSmartObjectTarget.h, строка 46 · prototype

```
UE_API EStateTreeRunStatus FMassZoneGraphFindSmartObjectTarget::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28956)

<a id="sym-29207"></a>

## FMassZoneGraphFindSmartObjectTarget::GetDependencies

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassZoneGraphFindSmartObjectTarget.h, строка 47 · prototype

```
UE_API void FMassZoneGraphFindSmartObjectTarget::GetDependencies(UE::MassBehavior::FStateTreeDependencyBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28955)

<a id="sym-29208"></a>

## FMassZoneGraphTargetLocation::Reset

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassZoneGraphPathFollowTask.h, строка 34 · function

```
void FMassZoneGraphTargetLocation::Reset()
```

AST · строки 34–44

```
36 Вызывает LaneHandle.Reset()
37 Вызывает NextLaneHandle.Reset()
38 Записывает в NextExitLinkType значение EZoneLaneLinkType::None
39 Записывает в bMoveReverse значение false
40 Записывает в TargetDistance значение 0.0f
41 Вызывает EndOfPathPosition.Reset()
42 Вызывает AnticipationDistance.Set(50.0f)
43 Записывает в EndOfPathIntent значение EMassMovementAction::Move
```

<a id="sym-29209"></a>

## FMassZoneGraphPathFollowTask::Link

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassZoneGraphPathFollowTask.h, строка 100 · prototype

```
UE_API bool FMassZoneGraphPathFollowTask::Link(FStateTreeLinker & Linker)
```

[Разбор связанной реализации](symbols-0029.md#sym-28957)

<a id="sym-29210"></a>

## FMassZoneGraphPathFollowTask::GetInstanceDataType

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassZoneGraphPathFollowTask.h, строка 101 · function

```
const UStruct * FMassZoneGraphPathFollowTask::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-29211"></a>

## FMassZoneGraphPathFollowTask::EnterState

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassZoneGraphPathFollowTask.h, строка 102 · prototype

```
UE_API EStateTreeRunStatus FMassZoneGraphPathFollowTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28960)

<a id="sym-29212"></a>

## FMassZoneGraphPathFollowTask::Tick

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassZoneGraphPathFollowTask.h, строка 103 · prototype

```
UE_API EStateTreeRunStatus FMassZoneGraphPathFollowTask::Tick(FStateTreeExecutionContext & Context,const float DeltaTime) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28961)

<a id="sym-29213"></a>

## FMassZoneGraphPathFollowTask::GetDependencies

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassZoneGraphPathFollowTask.h, строка 104 · prototype

```
UE_API void FMassZoneGraphPathFollowTask::GetDependencies(UE::MassBehavior::FStateTreeDependencyBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28958)

<a id="sym-29214"></a>

## FMassZoneGraphPathFollowTask::RequestPath

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassZoneGraphPathFollowTask.h, строка 106 · prototype

```
UE_API bool FMassZoneGraphPathFollowTask::RequestPath(FMassStateTreeExecutionContext & Context,const FMassZoneGraphTargetLocation & TargetLocation) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28959)

<a id="sym-29215"></a>

## FMassZoneGraphStandTask::Link

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassZoneGraphStandTask.h, строка 48 · prototype

```
UE_API bool FMassZoneGraphStandTask::Link(FStateTreeLinker & Linker)
```

[Разбор связанной реализации](symbols-0029.md#sym-28962)

<a id="sym-29216"></a>

## FMassZoneGraphStandTask::GetInstanceDataType

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassZoneGraphStandTask.h, строка 49 · function

```
const UStruct * FMassZoneGraphStandTask::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-29217"></a>

## FMassZoneGraphStandTask::EnterState

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassZoneGraphStandTask.h, строка 50 · prototype

```
UE_API EStateTreeRunStatus FMassZoneGraphStandTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28964)

<a id="sym-29218"></a>

## FMassZoneGraphStandTask::Tick

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassZoneGraphStandTask.h, строка 51 · prototype

```
UE_API EStateTreeRunStatus FMassZoneGraphStandTask::Tick(FStateTreeExecutionContext & Context,const float DeltaTime) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28965)

<a id="sym-29219"></a>

## FMassZoneGraphStandTask::GetDependencies

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Tasks/MassZoneGraphStandTask.h, строка 52 · prototype

```
UE_API void FMassZoneGraphStandTask::GetDependencies(UE::MassBehavior::FStateTreeDependencyBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28963)

<a id="sym-29220"></a>

## IMPLEMENT_MODULE

Plugins/AI/MassAI/Source/MassAIBehaviorEditor/Private/MassAIBehaviorEditorModule.cpp, строка 11 · function

```
IMPLEMENT_MODULE(FMassAIBehaviorEditorModule,MassAIBehaviorEditor)
```

Границы Ctags · строки 11–20

```
16 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
18 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(TEXT("MassLookAtPriority"), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FMassLookAtPriorityDetails::MakeInstance))
19 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(TEXT("MassLookAtPriorityInfo"), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FMassLookAtPriorityInfoDetails::MakeInstance))
```

<a id="sym-29221"></a>

## FMassAIBehaviorEditorModule::ShutdownModule

Plugins/AI/MassAI/Source/MassAIBehaviorEditor/Private/MassAIBehaviorEditorModule.cpp, строка 22 · function

```
void FMassAIBehaviorEditorModule::ShutdownModule()
```

AST · строки 22–30

```
24 Если (FModuleManager::Get().IsModuleLoaded(TEXT("PropertyEditor")))
26   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
27   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(TEXT("MassLookAtPriority"))
28   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(TEXT("MassLookAtPriorityInfo"))
```

<a id="sym-29222"></a>

## FMassAIBehaviorEditorModule::StartupModule

Plugins/AI/MassAI/Source/MassAIBehaviorEditor/Private/MassAIBehaviorEditorModule.h, строка 13 · prototype

```
UE_API void FMassAIBehaviorEditorModule::StartupModule()
```

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-29223"></a>

## FMassAIBehaviorEditorModule::ShutdownModule

Plugins/AI/MassAI/Source/MassAIBehaviorEditor/Private/MassAIBehaviorEditorModule.h, строка 14 · prototype

```
UE_API void FMassAIBehaviorEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0030.md#sym-29221)

<a id="sym-29224"></a>

## FMassLookAtPriorityDetails::MakeInstance

Plugins/AI/MassAI/Source/MassAIBehaviorEditor/Private/MassLookAtPriorityDetails.cpp, строка 15 · function

```
TSharedRef<IPropertyTypeCustomization> FMassLookAtPriorityDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FMassLookAtPriorityDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает MakeShareable(new FMassLookAtPriorityDetails)
```

<a id="sym-29225"></a>

## FMassLookAtPriorityDetails::CustomizeHeader

Plugins/AI/MassAI/Source/MassAIBehaviorEditor/Private/MassLookAtPriorityDetails.cpp, строка 20 · function

```
void FMassLookAtPriorityDetails::CustomizeHeader(const TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 20–57

```
23 Объявляет — constexpr TCHAR PriorityValueName[](TEXT("Value"));
24 Записывает в PriorityValueProperty значение StructPropertyHandle->GetChildHandle(PriorityValueName)
25 Вызывает checkf(PriorityValueProperty, TEXT("Unable to find property called '%s' in FMassLookAtPriority." " Make sure this code matches the property name and that the property is exposed to the editor."), PriorityValueName)
29 Вызывает CachePriorityInfos()
30 Вызывает UMassLookAtSettings::OnMassLookAtPrioritiesChanged.AddSP(this, &FMassLookAtPriorityDetails::CachePriorityInfos)
32 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(200.0f) [ SNew(SComboButton) .OnGetMenuContent(this, &FMassLookAtPriorityDetails::OnGetComboContent) .ContentPadding(FMargin(2.0f, 0.0f)) .ButtonContent() [ SNew(SHorizontalBox) // Description + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(6.0f, 2.0f)) [ SNew(STextBlock) .Text(this, &FMassLookAtPriorityDetails::GetDescription) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ] ] ]
```

<a id="sym-29226"></a>

## FMassLookAtPriorityDetails::CustomizeChildren

Plugins/AI/MassAI/Source/MassAIBehaviorEditor/Private/MassLookAtPriorityDetails.cpp, строка 59 · function

```
void FMassLookAtPriorityDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 59–61

```
60 Пустое тело функции.
```

<a id="sym-29227"></a>

## FMassLookAtPriorityDetails::CachePriorityInfos

Plugins/AI/MassAI/Source/MassAIBehaviorEditor/Private/MassLookAtPriorityDetails.cpp, строка 63 · function

```
void FMassLookAtPriorityDetails::CachePriorityInfos()
```

AST · строки 63–70

```
65 Вызывает PriorityInfos.Reset()
66 Если (const UMassLookAtSettings* Settings = GetDefault<UMassLookAtSettings>())
68   Вызывает Settings->GetValidPriorityInfos(PriorityInfos)
```

<a id="sym-29228"></a>

## FMassLookAtPriorityDetails::GetDescription

Plugins/AI/MassAI/Source/MassAIBehaviorEditor/Private/MassLookAtPriorityDetails.cpp, строка 72 · function

```
FText FMassLookAtPriorityDetails::GetDescription() const
```

AST · строки 72–96

```
74 Объявляет — uint8 Priority = 0;
75 Объявляет — const FPropertyAccess::Result Result = PriorityValueProperty->GetValue(Priority);
76 Если (Result == FPropertyAccess::Success)
78   Объявляет — FText Name = LOCTEXT("NameEmpty", "(not set)");
79   Перебор — for (const FMassLookAtPriorityInfo& Info : PriorityInfos)
81     Если (Info.Priority.Get() == Priority)
83       Записывает в Name значение FText::FromName(Info.Name)
84       Выходит из ближайшего цикла или switch — break;
87   Возвращает Name
90 Если (Result == FPropertyAccess::MultipleValues)
92   Возвращает LOCTEXT("MultipleSelected", "(Multiple Selected)")
95 Возвращает FText::GetEmpty()
```

<a id="sym-29229"></a>

## FMassLookAtPriorityDetails::OnGetComboContent

Plugins/AI/MassAI/Source/MassAIBehaviorEditor/Private/MassLookAtPriorityDetails.cpp, строка 98 · function

```
TSharedRef<SWidget> FMassLookAtPriorityDetails::OnGetComboContent() const
```

AST · строки 98–134

```
100 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
102 Объявляет — FUIAction EditPrioritiesItemAction(FExecuteAction::CreateSPLambda(this, [] { // Go to settings to edit priorities const UMassLookAtSettings* Settings = GetDefault<UMassLookAtSettings>(); FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer(Settings->GetContainerName(), Settings->GetCategoryName(), Settings->GetSectionName()); }));
109 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("EditPriorities", "Edit Priorities..."), TAttribute<FText>(), FSlateIcon(), EditPrioritiesItemAction)
110 Вызывает MenuBuilder.AddMenuSeparator()
112 Перебор — for (const FMassLookAtPriorityInfo& Info : PriorityInfos)
114   Объявляет — const uint8 PriorityValue = Info.Priority.Get();
115   Объявляет — FUIAction BitItemAction(FExecuteAction::CreateLambda([PriorityValueProperty = PriorityValueProperty, PriorityValue] { PriorityValueProperty->SetValue(PriorityValue); }));
120   Объявляет — TSharedRef<SWidget> Widgets = SNew(SHorizontalBox) // Description + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(6.0f, 2.0f)) [ SNew(STextBlock) .Text(FText::FromName(Info.Name)) ];
130   Вызывает MenuBuilder.AddMenuEntry(BitItemAction, Widgets)
133 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-29230"></a>

## FMassLookAtPriorityDetails::OnGetComboContent::__anon594b6da10102

Plugins/AI/MassAI/Source/MassAIBehaviorEditor/Private/MassLookAtPriorityDetails.cpp, строка 103 · function

```
FMassLookAtPriorityDetails::OnGetComboContent::__anon594b6da10102
```

Лямбда AST · строки 103–107

```
102 Захват лямбды — []
105 Объявляет — const UMassLookAtSettings* Settings = GetDefault<UMassLookAtSettings>();
106 Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer(Settings->GetContainerName(), Settings->GetCategoryName(), Settings->GetSectionName())
```

<a id="sym-29231"></a>

## FMassLookAtPriorityDetails::OnGetComboContent::__anon594b6da10202

Plugins/AI/MassAI/Source/MassAIBehaviorEditor/Private/MassLookAtPriorityDetails.cpp, строка 116 · function

```
FMassLookAtPriorityDetails::OnGetComboContent::__anon594b6da10202
```

Лямбда AST · строки 116–118

```
115 Захват лямбды — [PriorityValueProperty = PriorityValueProperty, PriorityValue]
117 Вызывает PriorityValueProperty->SetValue(PriorityValue)
```

<a id="sym-29232"></a>

## FMassLookAtPriorityDetails::MakeInstance

Plugins/AI/MassAI/Source/MassAIBehaviorEditor/Private/MassLookAtPriorityDetails.h, строка 17 · prototype

```
TSharedRef<IPropertyTypeCustomization> FMassLookAtPriorityDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0030.md#sym-29224)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-29233"></a>

## FMassLookAtPriorityDetails::CustomizeHeader

Plugins/AI/MassAI/Source/MassAIBehaviorEditor/Private/MassLookAtPriorityDetails.h, строка 20 · prototype

```
void FMassLookAtPriorityDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0030.md#sym-29225)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization interface
```

<a id="sym-29234"></a>

## FMassLookAtPriorityDetails::CustomizeChildren

Plugins/AI/MassAI/Source/MassAIBehaviorEditor/Private/MassLookAtPriorityDetails.h, строка 21 · prototype

```
void FMassLookAtPriorityDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0030.md#sym-29226)

<a id="sym-29235"></a>

## FMassLookAtPriorityDetails::GetDescription

Plugins/AI/MassAI/Source/MassAIBehaviorEditor/Private/MassLookAtPriorityDetails.h, строка 27 · prototype

```
FText FMassLookAtPriorityDetails::GetDescription() const
```

[Разбор связанной реализации](symbols-0030.md#sym-29228)

Комментарий исходника

```
@return Description for the current priority value
```

<a id="sym-29236"></a>

## FMassLookAtPriorityDetails::OnGetComboContent

Plugins/AI/MassAI/Source/MassAIBehaviorEditor/Private/MassLookAtPriorityDetails.h, строка 30 · prototype

```
TSharedRef<SWidget> FMassLookAtPriorityDetails::OnGetComboContent() const
```

[Разбор связанной реализации](symbols-0030.md#sym-29229)

Комментарий исходника

```
Builds the priority drop down
```

<a id="sym-29237"></a>

## FMassLookAtPriorityDetails::CachePriorityInfos

Plugins/AI/MassAI/Source/MassAIBehaviorEditor/Private/MassLookAtPriorityDetails.h, строка 33 · prototype

```
void FMassLookAtPriorityDetails::CachePriorityInfos()
```

[Разбор связанной реализации](symbols-0030.md#sym-29227)

Комментарий исходника

```
Cache priority values from MassLookAtSetting into 'PriorityInfos'
```

<a id="sym-29238"></a>

## FMassLookAtPriorityInfoDetails::~FMassLookAtPriorityInfoDetails

Plugins/AI/MassAI/Source/MassAIBehaviorEditor/Private/MassLookAtPriorityInfoDetails.cpp, строка 11 · function

```
FMassLookAtPriorityInfoDetails::~FMassLookAtPriorityInfoDetails()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-29239"></a>

## FMassLookAtPriorityInfoDetails::MakeInstance

Plugins/AI/MassAI/Source/MassAIBehaviorEditor/Private/MassLookAtPriorityInfoDetails.cpp, строка 15 · function

```
TSharedRef<IPropertyTypeCustomization> FMassLookAtPriorityInfoDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FMassLookAtPriorityInfoDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает MakeShareable(new FMassLookAtPriorityInfoDetails)
```

<a id="sym-29240"></a>

## FMassLookAtPriorityInfoDetails::CustomizeHeader

Plugins/AI/MassAI/Source/MassAIBehaviorEditor/Private/MassLookAtPriorityInfoDetails.cpp, строка 20 · function

```
void FMassLookAtPriorityInfoDetails::CustomizeHeader(const TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 20–55

```
22 Записывает в NameProperty значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMassLookAtPriorityInfo, Name))
23 Записывает в PriorityProperty значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMassLookAtPriorityInfo, Priority))
25 Операция — HeaderRow .WholeRowContent() [ SNew(SHorizontalBox) // Priority value + SHorizontalBox::Slot() .FillWidth(0.1f) .MaxWidth(30.0f) .VAlign(VAlign_Center) .Padding(FMargin(6.0f, 2.0f)) [ SNew(STextBlock) .Text(this, &FMassLookAtPriorityInfoDetails::GetPriorityDescription) .Font(IDetailLayoutBuilder::GetDetailFont()) ] // Description + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(FMargin(6.0f, 2.0f)) [ NameProperty->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .Padding(FMargin(12.0f, 0.0f)) .HAlign(HAlign_Right) [ StructPropertyHandle->CreateDefaultPropertyButtonWidgets() ] ]
```

<a id="sym-29241"></a>

## FMassLookAtPriorityInfoDetails::CustomizeChildren

Plugins/AI/MassAI/Source/MassAIBehaviorEditor/Private/MassLookAtPriorityInfoDetails.cpp, строка 57 · function

```
void FMassLookAtPriorityInfoDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 57–60

```
58 Пустое тело функции.
```

<a id="sym-29242"></a>

## FMassLookAtPriorityInfoDetails::GetPriorityDescription

Plugins/AI/MassAI/Source/MassAIBehaviorEditor/Private/MassLookAtPriorityInfoDetails.cpp, строка 62 · function

```
FText FMassLookAtPriorityInfoDetails::GetPriorityDescription() const
```

AST · строки 62–97

```
64 Если (!PriorityProperty.IsValid())
66   Возвращает FText::GetEmpty()
69 Объявляет — FMassLookAtPriority Value;
70 Объявляет — bool bValueSet = false;
72 Объявляет — TArray<void*> RawData;
73 Вызывает PriorityProperty->AccessRawData(RawData)
74 Перебор — for (void* Data : RawData)
76   Если (Data)
78     Объявляет — FMassLookAtPriority CurValue = *static_cast<FMassLookAtPriority*>(Data);
79     Если (!bValueSet)
81       Записывает в bValueSet значение true
82       Записывает в Value значение CurValue
84     Иначе
84       Если (CurValue != Value)
87         Возвращает FText::GetEmpty()
92 Если (Value.IsValid())
94   Возвращает FText::AsNumber(Value.Get())
96 Возвращает FText::GetEmpty()
```

<a id="sym-29243"></a>

## FMassLookAtPriorityInfoDetails::MakeInstance

Plugins/AI/MassAI/Source/MassAIBehaviorEditor/Private/MassLookAtPriorityInfoDetails.h, строка 18 · prototype

```
TSharedRef<IPropertyTypeCustomization> FMassLookAtPriorityInfoDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0030.md#sym-29239)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-29244"></a>

## FMassLookAtPriorityInfoDetails::CustomizeHeader

Plugins/AI/MassAI/Source/MassAIBehaviorEditor/Private/MassLookAtPriorityInfoDetails.h, строка 21 · prototype

```
void FMassLookAtPriorityInfoDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0030.md#sym-29240)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization interface
```

<a id="sym-29245"></a>

## FMassLookAtPriorityInfoDetails::CustomizeChildren

Plugins/AI/MassAI/Source/MassAIBehaviorEditor/Private/MassLookAtPriorityInfoDetails.h, строка 22 · prototype

```
void FMassLookAtPriorityInfoDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0030.md#sym-29241)

<a id="sym-29246"></a>

## FMassLookAtPriorityInfoDetails::GetPriorityDescription

Plugins/AI/MassAI/Source/MassAIBehaviorEditor/Private/MassLookAtPriorityInfoDetails.h, строка 27 · prototype

```
FText FMassLookAtPriorityInfoDetails::GetPriorityDescription() const
```

[Разбор связанной реализации](symbols-0030.md#sym-29242)

<a id="sym-29247"></a>

## UE::Mass::Debug::GetEntityFromActor

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 36 · function

```
FMassEntityHandle UE::Mass::Debug::GetEntityFromActor(const AActor & Actor,const UMassAgentComponent * & OutMassAgentComponent)
```

AST · строки 36–49

```
38 Объявляет — FMassEntityHandle EntityHandle;
39 Если (const UMassAgentComponent* AgentComp = Actor.FindComponentByClass<UMassAgentComponent>())
41   Записывает в EntityHandle значение AgentComp->GetEntityHandle()
42   Записывает в OutMassAgentComponent значение AgentComp
44 Иначе
44   Если (UMassActorSubsystem* ActorSubsystem = UWorld::GetSubsystem<UMassActorSubsystem>(Actor.GetWorld()))
46     Записывает в EntityHandle значение ActorSubsystem->GetEntityHandleFromActor(&Actor)
48 Возвращает EntityHandle
```

<a id="sym-29248"></a>

## UE::Mass::Debug::GetBestEntity

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 51 · function

```
FMassEntityHandle UE::Mass::Debug::GetBestEntity(const FVector ViewLocation,const FVector ViewDirection,const TConstArrayView<FMassEntityHandle> Entities,const TConstArrayView<FVector> Locations,const bool bLimitAngle,const FVector::FReal MaxScanDistance)
```

AST · строки 51–88

```
54 Объявляет — constexpr FVector::FReal MinViewDirDot = 0.707;
55 Объявляет — const FVector::FReal MaxScanDistanceSq = MaxScanDistance * MaxScanDistance;
57 Вызывает checkf(Entities.Num() == Locations.Num(), TEXT("Both Entities and Locations lists are expected to be of the same size: %d vs %d"), Entities.Num(), Locations.Num())
59 Объявляет — FVector::FReal BestScore = bLimitAngle ? MinViewDirDot : (-1. - KINDA_SMALL_NUMBER);
60 Объявляет — FMassEntityHandle BestEntity;
62 Цикл — for (int i = 0; i < Entities.Num(); ++i)
64   Если (Entities[i].IsSet() == false)
66     Переходит к следующей итерации — continue;
69   Объявляет — const FVector DirToEntity = (Locations[i] - ViewLocation);
70   Объявляет — const FVector::FReal DistToEntitySq = DirToEntity.SizeSquared();
71   Если (DistToEntitySq > MaxScanDistanceSq)
73     Переходит к следующей итерации — continue;
76   Объявляет — const FVector::FReal Distance = FMath::Sqrt(DistToEntitySq);
77   Объявляет — const FVector DirToEntityNormal = (FMath::IsNearlyZero(DistToEntitySq)) ? ViewDirection : (DirToEntity / Distance);
78   Объявляет — const FVector::FReal ViewDot = FVector::DotProduct(ViewDirection, DirToEntityNormal);
79   Объявляет — const FVector::FReal Score = ViewDot * 0.1 * (1. - Distance / MaxScanDistance);
80   Если (ViewDot > BestScore)
82     Записывает в BestScore значение ViewDot
83     Записывает в BestEntity значение Entities[i]
87 Возвращает BestEntity
```

<a id="sym-29249"></a>

## FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 110 · function

```
FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass()
```

AST · строки 110–184

```
112 Записывает в CachedDebugActor значение nullptr
113 Записывает в bShowOnlyWithDebugActor значение false
116 Записывает в bShowArchetypes значение false
117 Записывает в bShowShapes значение false
118 Записывает в bShowAgentFragments значение false
119 Записывает в bPickEntity значение false
120 Записывает в bShowEntityDetails значение false
121 Записывает в bShowNearEntityOverview значение true
122 Записывает в bShowNearEntityAvoidance значение false
123 Записывает в bShowNearEntityPath значение false
124 Записывает в bShowEntityLookAt значение false
125 Записывает в bMarkEntityBeingDebugged значение true
126 Записывает в bDebugLocalEntityManager значение false
127 Записывает в bShowViewers значение false
129 Вызывает BindKeyPress(EKeys::A.GetFName(), FGameplayDebuggerInputModifier::Shift, this, &FGameplayDebuggerCategory_Mass::OnToggleArchetypes, EGameplayDebuggerInputMode::Replicated)
130 Вызывает BindKeyPress(EKeys::S.GetFName(), FGameplayDebuggerInputModifier::Shift, this, &FGameplayDebuggerCategory_Mass::OnToggleShapes, EGameplayDebuggerInputMode::Replicated)
131 Вызывает BindKeyPress(EKeys::G.GetFName(), FGameplayDebuggerInputModifier::Shift, this, &FGameplayDebuggerCategory_Mass::OnToggleAgentFragments, EGameplayDebuggerInputMode::Replicated)
132 Вызывает BindKeyPress(EKeys::P.GetFName(), FGameplayDebuggerInputModifier::Shift, this, &FGameplayDebuggerCategory_Mass::OnPickEntity, EGameplayDebuggerInputMode::Replicated)
133 Вызывает BindKeyPress(EKeys::D.GetFName(), FGameplayDebuggerInputModifier::Shift, this, &FGameplayDebuggerCategory_Mass::OnToggleEntityDetails, EGameplayDebuggerInputMode::Replicated)
134 Вызывает BindKeyPress(EKeys::O.GetFName(), FGameplayDebuggerInputModifier::Shift, this, &FGameplayDebuggerCategory_Mass::OnToggleNearEntityOverview, EGameplayDebuggerInputMode::Replicated)
135 Вызывает BindKeyPress(EKeys::V.GetFName(), FGameplayDebuggerInputModifier::Shift, this, &FGameplayDebuggerCategory_Mass::OnToggleNearEntityAvoidance, EGameplayDebuggerInputMode::Replicated)
136 Вызывает BindKeyPress(EKeys::N.GetFName(), FGameplayDebuggerInputModifier::Shift, this, &FGameplayDebuggerCategory_Mass::OnToggleNearEntityPath, EGameplayDebuggerInputMode::Replicated)
137 Вызывает BindKeyPress(EKeys::K.GetFName(), FGameplayDebuggerInputModifier::Shift, this, &FGameplayDebuggerCategory_Mass::OnToggleEntityLookAt, EGameplayDebuggerInputMode::Replicated)
138 Вызывает BindKeyPress(EKeys::E.GetFName(), FGameplayDebuggerInputModifier::Shift, this, &FGameplayDebuggerCategory_Mass::OnCycleEntityDescription, EGameplayDebuggerInputMode::Replicated)
139 Записывает в ToggleDebugLocalEntityManagerInputIndex значение GetNumInputHandlers()
140 Вызывает BindKeyPress(EKeys::L.GetFName(), FGameplayDebuggerInputModifier::Shift, this, &FGameplayDebuggerCategory_Mass::OnToggleDebugLocalEntityManager, EGameplayDebuggerInputMode::Local)
141 Вызывает BindKeyPress(EKeys::Add.GetFName(), FGameplayDebuggerInputModifier::Shift, this, &FGameplayDebuggerCategory_Mass::OnIncreaseSearchRange, EGameplayDebuggerInputMode::Replicated)
142 Вызывает BindKeyPress(EKeys::Subtract.GetFName(), FGameplayDebuggerInputModifier::Shift, this, &FGameplayDebuggerCategory_Mass::OnDecreaseSearchRange, EGameplayDebuggerInputMode::Replicated)
143 Записывает в TogglePickedActorAsViewerInputIndex значение GetNumInputHandlers()
144 Вызывает BindKeyPress(EKeys::U.GetFName(), FGameplayDebuggerInputModifier::Ctrl, this, &FGameplayDebuggerCategory_Mass::OnTogglePickedActorAsViewer, EGameplayDebuggerInputMode::Replicated)
145 Записывает в ToggleDrawViewersInputIndex значение GetNumInputHandlers()
146 Вызывает BindKeyPress(EKeys::U.GetFName(), FGameplayDebuggerInputModifier::Shift, this, &FGameplayDebuggerCategory_Mass::OnToggleDrawViewers, EGameplayDebuggerInputMode::Replicated)
147 Записывает в ClearViewersInputIndex значение GetNumInputHandlers()
148 Вызывает BindKeyPress(EKeys::U.GetFName(), FGameplayDebuggerInputModifier::Shift + FGameplayDebuggerInputModifier::Ctrl, this, &FGameplayDebuggerCategory_Mass::OnClearActorViewers, EGameplayDebuggerInputMode::Replicated)
150 Если (ConsoleCommands.Num() == 0)
152   Вызывает ConsoleCommands.Emplace(TEXT("gdt.mass.ToggleArchetypes"), TEXT(""), FConsoleCommandWithWorldDelegate::CreateLambda([](UWorld* InWorld) { OnToggleArchetypesBroadcast.Broadcast(InWorld); }))
153   Вызывает ConsoleCommands.Emplace(TEXT("gdt.mass.ToggleShapes"), TEXT(""), FConsoleCommandWithWorldDelegate::CreateLambda([](UWorld* InWorld) { OnToggleShapesBroadcast.Broadcast(InWorld); }))
154   Вызывает ConsoleCommands.Emplace(TEXT("gdt.mass.ToggleAgentFragments"), TEXT(""), FConsoleCommandWithWorldDelegate::CreateLambda([](UWorld* InWorld) { OnToggleAgentFragmentsBroadcast.Broadcast(InWorld); }))
155   Вызывает ConsoleCommands.Emplace(TEXT("gdt.mass.PickEntity"), TEXT(""), FConsoleCommandWithWorldDelegate::CreateLambda([](UWorld* InWorld) { OnPickEntityBroadcast.Broadcast(InWorld); }))
156   Вызывает ConsoleCommands.Emplace(TEXT("gdt.mass.ToggleEntityDetails"), TEXT(""), FConsoleCommandWithWorldDelegate::CreateLambda([](UWorld* InWorld) { OnToggleEntityDetailsBroadcast.Broadcast(InWorld); }))
157   Вызывает ConsoleCommands.Emplace(TEXT("gdt.mass.ToggleNearEntityOverview"), TEXT(""), FConsoleCommandWithWorldDelegate::CreateLambda([](UWorld* InWorld) { OnToggleNearEntityOverviewBroadcast.Broadcast(InWorld); }))
158   Вызывает ConsoleCommands.Emplace(TEXT("gdt.mass.ToggleNearEntityAvoidance"), TEXT(""), FConsoleCommandWithWorldDelegate::CreateLambda([](UWorld* InWorld) { OnToggleNearEntityAvoidanceBroadcast.Broadcast(InWorld); }))
159   Вызывает ConsoleCommands.Emplace(TEXT("gdt.mass.ToggleNearEntityPath"), TEXT(""), FConsoleCommandWithWorldDelegate::CreateLambda([](UWorld* InWorld) { OnToggleNearEntityPathBroadcast.Broadcast(InWorld); }))
160   Вызывает ConsoleCommands.Emplace(TEXT("gdt.mass.ToggleEntityLookAt"), TEXT(""), FConsoleCommandWithWorldDelegate::CreateLambda([](UWorld* InWorld) { OnToggleEntityLookAtBroadcast.Broadcast(InWorld); }))
161   Вызывает ConsoleCommands.Emplace(TEXT("gdt.mass.CycleEntityDescriptionVerbosity"), TEXT(""), FConsoleCommandWithWorldDelegate::CreateLambda([](UWorld* InWorld) { OnCycleEntityDescriptionBroadcast.Broadcast(InWorld); }))
162   Вызывает ConsoleCommands.Emplace(TEXT("gdt.mass.ToggleDebugLocalEntityManager"), TEXT(""), FConsoleCommandWithWorldDelegate::CreateLambda([](UWorld* InWorld) { OnToggleDebugLocalEntityManagerBroadcast.Broadcast(InWorld); }))
163   Вызывает ConsoleCommands.Emplace(TEXT("gdt.mass.TogglePickedActorAsViewer"), TEXT(""), FConsoleCommandWithWorldDelegate::CreateLambda([](UWorld* InWorld) { OnTogglePickedActorAsViewerBroadcast.Broadcast(InWorld); }))
164   Вызывает ConsoleCommands.Emplace(TEXT("gdt.mass.ToggleDrawViewers"), TEXT(""), FConsoleCommandWithWorldDelegate::CreateLambda([](UWorld* InWorld) { OnToggleDrawViewersBroadcast.Broadcast(InWorld); }))
165   Вызывает ConsoleCommands.Emplace(TEXT("gdt.mass.ClearActorViewers"), TEXT(""), FConsoleCommandWithWorldDelegate::CreateLambda([](UWorld* InWorld) { OnClearActorViewersBroadcast.Broadcast(InWorld); }))
168 Вызывает ConsoleCommandHandles.Add(FDelegateHandlePair(&OnToggleArchetypesBroadcast, OnToggleArchetypesBroadcast.AddLambda([this](UWorld* InWorld) { if (InWorld == GetWorldFromReplicator()) { OnToggleArchetypes(); }})))
169 Вызывает ConsoleCommandHandles.Add(FDelegateHandlePair(&OnToggleShapesBroadcast, OnToggleShapesBroadcast.AddLambda([this](UWorld* InWorld) { if (InWorld == GetWorldFromReplicator()) { OnToggleShapes(); }})))
170 Вызывает ConsoleCommandHandles.Add(FDelegateHandlePair(&OnToggleAgentFragmentsBroadcast, OnToggleAgentFragmentsBroadcast.AddLambda([this](UWorld* InWorld) { if (InWorld == GetWorldFromReplicator()) { OnToggleAgentFragments(); }})))
171 Вызывает ConsoleCommandHandles.Add(FDelegateHandlePair(&OnPickEntityBroadcast, OnPickEntityBroadcast.AddLambda([this](UWorld* InWorld) { if (InWorld == GetWorldFromReplicator()) { OnPickEntity(); }})))
172 Вызывает ConsoleCommandHandles.Add(FDelegateHandlePair(&OnToggleEntityDetailsBroadcast, OnToggleEntityDetailsBroadcast.AddLambda([this](UWorld* InWorld) { if (InWorld == GetWorldFromReplicator()) { OnToggleEntityDetails(); }})))
173 Вызывает ConsoleCommandHandles.Add(FDelegateHandlePair(&OnToggleNearEntityOverviewBroadcast, OnToggleNearEntityOverviewBroadcast.AddLambda([this](UWorld* InWorld) { if (InWorld == GetWorldFromReplicator()) { OnToggleNearEntityOverview(); }})))
174 Вызывает ConsoleCommandHandles.Add(FDelegateHandlePair(&OnToggleNearEntityAvoidanceBroadcast, OnToggleNearEntityAvoidanceBroadcast.AddLambda([this](UWorld* InWorld) { if (InWorld == GetWorldFromReplicator()) { OnToggleNearEntityAvoidance(); }})))
175 Вызывает ConsoleCommandHandles.Add(FDelegateHandlePair(&OnToggleNearEntityPathBroadcast, OnToggleNearEntityPathBroadcast.AddLambda([this](UWorld* InWorld) { if (InWorld == GetWorldFromReplicator()) { OnToggleNearEntityPath(); }})))
176 Вызывает ConsoleCommandHandles.Add(FDelegateHandlePair(&OnToggleEntityLookAtBroadcast, OnToggleEntityLookAtBroadcast.AddLambda([this](UWorld* InWorld) { if (InWorld == GetWorldFromReplicator()) { OnToggleEntityLookAt(); }})))
177 Вызывает ConsoleCommandHandles.Add(FDelegateHandlePair(&OnCycleEntityDescriptionBroadcast, OnCycleEntityDescriptionBroadcast.AddLambda([this](UWorld* InWorld) { if (InWorld == GetWorldFromReplicator()) { OnCycleEntityDescription(); }})))
178 Вызывает ConsoleCommandHandles.Add(FDelegateHandlePair(&OnToggleDebugLocalEntityManagerBroadcast, OnToggleDebugLocalEntityManagerBroadcast.AddLambda([this](UWorld* InWorld) { if (InWorld == GetWorldFromReplicator()) { OnToggleDebugLocalEntityManager(); }})))
179 Вызывает ConsoleCommandHandles.Add(FDelegateHandlePair(&OnTogglePickedActorAsViewerBroadcast, OnTogglePickedActorAsViewerBroadcast.AddLambda([this](UWorld* InWorld) { if (InWorld == GetWorldFromReplicator()) { OnTogglePickedActorAsViewer(); }})))
180 Вызывает ConsoleCommandHandles.Add(FDelegateHandlePair(&OnToggleDrawViewersBroadcast, OnToggleDrawViewersBroadcast.AddLambda([this](UWorld* InWorld) { if (InWorld == GetWorldFromReplicator()) { OnToggleDrawViewers(); }})))
181 Вызывает ConsoleCommandHandles.Add(FDelegateHandlePair(&OnClearActorViewersBroadcast, OnClearActorViewersBroadcast.AddLambda([this](UWorld* InWorld) { if (InWorld == GetWorldFromReplicator()) { OnClearActorViewers(); }})))
183 Записывает в OnEntitySelectedHandle значение FMassDebugger::OnEntitySelectedDelegate.AddRaw(this, &FGameplayDebuggerCategory_Mass::OnEntitySelected)
```

<a id="sym-29250"></a>

## FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c910102

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 152 · function

```
FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c910102(UWorld* InWorld)
```

Лямбда AST · строки 152–152

```
152 Захват лямбды — []
152 Вызывает OnToggleArchetypesBroadcast.Broadcast(InWorld)
```

<a id="sym-29251"></a>

## FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c910202

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 153 · function

```
FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c910202(UWorld* InWorld)
```

Лямбда AST · строки 153–153

```
153 Захват лямбды — []
153 Вызывает OnToggleShapesBroadcast.Broadcast(InWorld)
```

<a id="sym-29252"></a>

## FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c910302

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 154 · function

```
FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c910302(UWorld* InWorld)
```

Лямбда AST · строки 154–154

```
154 Захват лямбды — []
154 Вызывает OnToggleAgentFragmentsBroadcast.Broadcast(InWorld)
```

<a id="sym-29253"></a>

## FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c910402

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 155 · function

```
FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c910402(UWorld* InWorld)
```

Лямбда AST · строки 155–155

```
155 Захват лямбды — []
155 Вызывает OnPickEntityBroadcast.Broadcast(InWorld)
```

<a id="sym-29254"></a>

## FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c910502

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 156 · function

```
FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c910502(UWorld* InWorld)
```

Лямбда AST · строки 156–156

```
156 Захват лямбды — []
156 Вызывает OnToggleEntityDetailsBroadcast.Broadcast(InWorld)
```

<a id="sym-29255"></a>

## FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c910602

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 157 · function

```
FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c910602(UWorld* InWorld)
```

Лямбда AST · строки 157–157

```
157 Захват лямбды — []
157 Вызывает OnToggleNearEntityOverviewBroadcast.Broadcast(InWorld)
```

<a id="sym-29256"></a>

## FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c910702

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 158 · function

```
FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c910702(UWorld* InWorld)
```

Лямбда AST · строки 158–158

```
158 Захват лямбды — []
158 Вызывает OnToggleNearEntityAvoidanceBroadcast.Broadcast(InWorld)
```

<a id="sym-29257"></a>

## FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c910802

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 159 · function

```
FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c910802(UWorld* InWorld)
```

Лямбда AST · строки 159–159

```
159 Захват лямбды — []
159 Вызывает OnToggleNearEntityPathBroadcast.Broadcast(InWorld)
```

<a id="sym-29258"></a>

## FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c910902

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 160 · function

```
FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c910902(UWorld* InWorld)
```

Лямбда AST · строки 160–160

```
160 Захват лямбды — []
160 Вызывает OnToggleEntityLookAtBroadcast.Broadcast(InWorld)
```

<a id="sym-29259"></a>

## FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c910a02

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 161 · function

```
FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c910a02(UWorld* InWorld)
```

Лямбда AST · строки 161–161

```
161 Захват лямбды — []
161 Вызывает OnCycleEntityDescriptionBroadcast.Broadcast(InWorld)
```

<a id="sym-29260"></a>

## FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c910b02

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 162 · function

```
FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c910b02(UWorld* InWorld)
```

Лямбда AST · строки 162–162

```
162 Захват лямбды — []
162 Вызывает OnToggleDebugLocalEntityManagerBroadcast.Broadcast(InWorld)
```

<a id="sym-29261"></a>

## FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c910c02

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 163 · function

```
FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c910c02(UWorld* InWorld)
```

Лямбда AST · строки 163–163

```
163 Захват лямбды — []
163 Вызывает OnTogglePickedActorAsViewerBroadcast.Broadcast(InWorld)
```

<a id="sym-29262"></a>

## FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c910d02

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 164 · function

```
FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c910d02(UWorld* InWorld)
```

Лямбда AST · строки 164–164

```
164 Захват лямбды — []
164 Вызывает OnToggleDrawViewersBroadcast.Broadcast(InWorld)
```

<a id="sym-29263"></a>

## FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c910e02

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 165 · function

```
FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c910e02(UWorld* InWorld)
```

Лямбда AST · строки 165–165

```
165 Захват лямбды — []
165 Вызывает OnClearActorViewersBroadcast.Broadcast(InWorld)
```

<a id="sym-29264"></a>

## FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c910f02

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 168 · function

```
FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c910f02(UWorld* InWorld)
```

Лямбда AST · строки 168–168

```
168 Захват лямбды — [this]
168 Если (InWorld == GetWorldFromReplicator())
168   Вызывает OnToggleArchetypes()
```

<a id="sym-29265"></a>

## FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c911002

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 169 · function

```
FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c911002(UWorld* InWorld)
```

Лямбда AST · строки 169–169

```
169 Захват лямбды — [this]
169 Если (InWorld == GetWorldFromReplicator())
169   Вызывает OnToggleShapes()
```

<a id="sym-29266"></a>

## FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c911102

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 170 · function

```
FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c911102(UWorld* InWorld)
```

Лямбда AST · строки 170–170

```
170 Захват лямбды — [this]
170 Если (InWorld == GetWorldFromReplicator())
170   Вызывает OnToggleAgentFragments()
```

<a id="sym-29267"></a>

## FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c911202

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 171 · function

```
FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c911202(UWorld* InWorld)
```

Лямбда AST · строки 171–171

```
171 Захват лямбды — [this]
171 Если (InWorld == GetWorldFromReplicator())
171   Вызывает OnPickEntity()
```

<a id="sym-29268"></a>

## FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c911302

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 172 · function

```
FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c911302(UWorld* InWorld)
```

Лямбда AST · строки 172–172

```
172 Захват лямбды — [this]
172 Если (InWorld == GetWorldFromReplicator())
172   Вызывает OnToggleEntityDetails()
```

<a id="sym-29269"></a>

## FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c911402

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 173 · function

```
FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c911402(UWorld* InWorld)
```

Лямбда AST · строки 173–173

```
173 Захват лямбды — [this]
173 Если (InWorld == GetWorldFromReplicator())
173   Вызывает OnToggleNearEntityOverview()
```

<a id="sym-29270"></a>

## FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c911502

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 174 · function

```
FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c911502(UWorld* InWorld)
```

Лямбда AST · строки 174–174

```
174 Захват лямбды — [this]
174 Если (InWorld == GetWorldFromReplicator())
174   Вызывает OnToggleNearEntityAvoidance()
```

<a id="sym-29271"></a>

## FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c911602

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 175 · function

```
FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c911602(UWorld* InWorld)
```

Лямбда AST · строки 175–175

```
175 Захват лямбды — [this]
175 Если (InWorld == GetWorldFromReplicator())
175   Вызывает OnToggleNearEntityPath()
```

<a id="sym-29272"></a>

## FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c911702

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 176 · function

```
FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c911702(UWorld* InWorld)
```

Лямбда AST · строки 176–176

```
176 Захват лямбды — [this]
176 Если (InWorld == GetWorldFromReplicator())
176   Вызывает OnToggleEntityLookAt()
```

<a id="sym-29273"></a>

## FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c911802

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 177 · function

```
FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c911802(UWorld* InWorld)
```

Лямбда AST · строки 177–177

```
177 Захват лямбды — [this]
177 Если (InWorld == GetWorldFromReplicator())
177   Вызывает OnCycleEntityDescription()
```

<a id="sym-29274"></a>

## FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c911902

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 178 · function

```
FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c911902(UWorld* InWorld)
```

Лямбда AST · строки 178–178

```
178 Захват лямбды — [this]
178 Если (InWorld == GetWorldFromReplicator())
178   Вызывает OnToggleDebugLocalEntityManager()
```

<a id="sym-29275"></a>

## FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c911a02

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 179 · function

```
FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c911a02(UWorld* InWorld)
```

Лямбда AST · строки 179–179

```
179 Захват лямбды — [this]
179 Если (InWorld == GetWorldFromReplicator())
179   Вызывает OnTogglePickedActorAsViewer()
```

<a id="sym-29276"></a>

## FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c911b02

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 180 · function

```
FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c911b02(UWorld* InWorld)
```

Лямбда AST · строки 180–180

```
180 Захват лямбды — [this]
180 Если (InWorld == GetWorldFromReplicator())
180   Вызывает OnToggleDrawViewers()
```

<a id="sym-29277"></a>

## FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c911c02

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 181 · function

```
FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass::__anon5bab7c911c02(UWorld* InWorld)
```

Лямбда AST · строки 181–181

```
181 Захват лямбды — [this]
181 Если (InWorld == GetWorldFromReplicator())
181   Вызывает OnClearActorViewers()
```

<a id="sym-29278"></a>

## FGameplayDebuggerCategory_Mass::~FGameplayDebuggerCategory_Mass

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 186 · function

```
FGameplayDebuggerCategory_Mass::~FGameplayDebuggerCategory_Mass()
```

AST · строки 186–195

```
188 Вызывает FMassDebugger::OnEntitySelectedDelegate.Remove(OnEntitySelectedHandle)
190 Перебор — for (FDelegateHandlePair& Pair : ConsoleCommandHandles)
192   Вызывает CA_ASSUME(Pair.Key)
193   Вызывает Pair.Key->Remove(Pair.Value)
```

<a id="sym-29279"></a>

## FGameplayDebuggerCategory_Mass::SetCachedEntity

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 197 · function

```
void FGameplayDebuggerCategory_Mass::SetCachedEntity(const FMassEntityHandle Entity,const FMassEntityManager & EntityManager)
```

AST · строки 197–203

```
199 Если (CachedEntity != Entity)
201   Вызывает FMassDebugger::SelectEntity(EntityManager, Entity)
```

<a id="sym-29280"></a>

## FGameplayDebuggerCategory_Mass::OnEntitySelected

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 205 · function

```
void FGameplayDebuggerCategory_Mass::OnEntitySelected(const FMassEntityManager & EntityManager,const FMassEntityHandle EntityHandle)
```

AST · строки 205–227

```
207 Объявляет — UWorld* World = EntityManager.GetWorld();
208 Если (World != GetWorldFromReplicator())
211   Завершает вызов без значения
214 Объявляет — AActor* BestActor = nullptr;
215 Если (EntityHandle.IsSet() && World)
217   Если (const UMassActorSubsystem* ActorSubsystem = World->GetSubsystem<UMassActorSubsystem>())
219     Записывает в BestActor значение ActorSubsystem->GetActorFromHandle(EntityHandle)
223 Записывает в CachedEntity значение EntityHandle
224 Записывает в CachedDebugActor значение BestActor
225 Вызывает check(GetReplicator())
226 Вызывает GetReplicator()->SetDebugActor(BestActor)
```

<a id="sym-29281"></a>

## FGameplayDebuggerCategory_Mass::ClearCachedEntity

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 229 · function

```
void FGameplayDebuggerCategory_Mass::ClearCachedEntity()
```

AST · строки 229–232

```
231 Записывает в CachedEntity значение FMassEntityHandle()
```

<a id="sym-29282"></a>

## FGameplayDebuggerCategory_Mass::PickEntity

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 234 · function

```
void FGameplayDebuggerCategory_Mass::PickEntity(const FVector & ViewLocation,const FVector & ViewDirection,const UWorld & World,FMassEntityManager & EntityManager,const bool bLimitAngle)
```

AST · строки 234–268

```
236 Объявляет — FMassEntityHandle BestEntity;
239 Если (UE::Mass::Debug::HasDebugEntities() && !UE::Mass::Debug::IsDebuggingSingleEntity())
241   Объявляет — TArray<FMassEntityHandle> Entities;
242   Объявляет — TArray<FVector> Locations;
243   Вызывает UE::Mass::Debug::GetDebugEntitiesAndLocations(EntityManager, Entities, Locations)
244   Записывает в BestEntity значение UE::Mass::Debug::GetBestEntity(ViewLocation, ViewDirection, Entities, Locations, bLimitAngle, SearchRange)
246 Иначе
248   Объявляет — TArray<FMassEntityHandle> Entities;
249   Объявляет — TArray<FVector> Locations;
250   Объявляет — FMassExecutionContext ExecutionContext(EntityManager);
251   Объявляет — FMassEntityQuery Query(EntityManager.AsShared());
252   Вызывает Query.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
253   Вызывает Query.ForEachEntityChunk(ExecutionContext, [&Entities, &Locations](FMassExecutionContext& Context) { Entities.Append(Context.GetEntities().GetData(), Context.GetEntities().Num()); TConstArrayView<FTransformFragment> InLocations = Context.GetFragmentView<FTransformFragment>(); Locations.Reserve(Locations.Num() + InLocations.Num()); for (const FTransformFragment& TransformFragment : InLocations) { Locations.Add(TransformFragment.GetTransform().GetLocation()); } })
264   Записывает в BestEntity значение UE::Mass::Debug::GetBestEntity(ViewLocation, ViewDirection, Entities, Locations, bLimitAngle, SearchRange)
267 Вызывает SetCachedEntity(BestEntity, EntityManager)
```

<a id="sym-29283"></a>

## FGameplayDebuggerCategory_Mass::PickEntity::__anon5bab7c911d02

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 254 · function

```
FGameplayDebuggerCategory_Mass::PickEntity::__anon5bab7c911d02(FMassExecutionContext& Context)
```

Лямбда AST · строки 254–262

```
253 Захват лямбды — [&Entities, &Locations]
255 Вызывает Entities.Append(Context.GetEntities().GetData(), Context.GetEntities().Num())
256 Объявляет — TConstArrayView<FTransformFragment> InLocations = Context.GetFragmentView<FTransformFragment>();
257 Вызывает Locations.Reserve(Locations.Num() + InLocations.Num())
258 Перебор — for (const FTransformFragment& TransformFragment : InLocations)
260   Вызывает Locations.Add(TransformFragment.GetTransform().GetLocation())
```

<a id="sym-29284"></a>

## FGameplayDebuggerCategory_Mass::MakeInstance

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 270 · function

```
TSharedRef<FGameplayDebuggerCategory> FGameplayDebuggerCategory_Mass::MakeInstance()
```

AST · строки 270–273

```
272 Возвращает MakeShareable(new FGameplayDebuggerCategory_Mass())
```

<a id="sym-29285"></a>

## FGameplayDebuggerCategory_Mass::CollectData

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 275 · function

```
void FGameplayDebuggerCategory_Mass::CollectData(APlayerController * OwnerPC,AActor * DebugActor)
```

AST · строки 275–988

```
277 Объявляет — constexpr float ViewerCylinderMarkLength = 1500.f;
278 Объявляет — constexpr float ViewerCylinderMarkLRadius = 30.f;
280 Если (bAllowLocalDataCollection)
282   Вызывает ResetReplicatedData()
286 Если (IsCategoryAuth() != IsCategoryLocal())
288   Вызывает AddTextLine(FString::Printf(TEXT("Source: {yellow}%s{white}"), bDebugLocalEntityManager ? TEXT("LOCAL") : TEXT("REMOTE")))
291 Объявляет — const UWorld* World = GetDataWorld(OwnerPC, DebugActor);
292 Вызывает check(World)
294 Объявляет — UMassEntitySubsystem* EntitySubsystem = UWorld::GetSubsystem<UMassEntitySubsystem>(World);
295 Если (EntitySubsystem == nullptr)
297   Вызывает AddTextLine(FString::Printf(TEXT("{Red}EntitySubsystem instance is missing")))
298   Завершает вызов без значения
300 Объявляет — FMassEntityManager& EntityManager = EntitySubsystem->GetMutableEntityManager();
301 Объявляет — const UMassLookAtSubsystem* LookAtSubsystem = World->GetSubsystem<UMassLookAtSubsystem>();
302 Объявляет — const UMassDebuggerSubsystem* Debugger = World->GetSubsystem<UMassDebuggerSubsystem>();
304 Объявляет — const UMassAgentComponent* AgentComp = nullptr;
306 Если (bAllowLocalDataCollection)
308   Записывает в DebugActor значение CachedDebugActor.GetEvenIfUnreachable()
311 Если (DebugActor)
313   Объявляет — const FMassEntityHandle EntityHandle = UE::Mass::Debug::GetEntityFromActor(*DebugActor, AgentComp);
314   Вызывает SetCachedEntity(EntityHandle, EntityManager)
315   Записывает в CachedDebugActor значение DebugActor
317 Иначе
317   Если (CachedDebugActor.Get())
319     Вызывает ClearCachedEntity()
320     Записывает в CachedDebugActor значение nullptr
322 Если (CachedEntity.IsValid() == true && EntityManager.IsEntityValid(CachedEntity) == false)
324   Вызывает ClearCachedEntity()
327 Объявляет — FVector ViewLocation = FVector::ZeroVector;
328 Объявляет — FVector ViewDirection = FVector::ForwardVector;
329 Если (GetViewPoint(OwnerPC, ViewLocation, ViewDirection))
333   Если (bPickEntity)
335     Вызывает PickEntity(ViewLocation, ViewDirection, *World, EntityManager)
336     Записывает в bPickEntity значение false
339   Иначе
339     Если (CachedDebugActor == nullptr && UE::Mass::Debug::HasDebugEntities() && UE::Mass::Debug::IsDebuggingEntity(CachedEntity) == false && UE::Mass::Debug::IsDebuggingSingleEntity() == false)
343       Вызывает PickEntity(ViewLocation, ViewDirection, *World, EntityManager, /*bLimitAngle=*/false)
347 Вызывает AddTextLine(FString::Printf(TEXT("{Green}Entities count active{grey}/all: {white}%d{grey}/%d"), EntityManager.DebugGetEntityCount(), EntityManager.DebugGetEntityCount()))
348 Вызывает AddTextLine(FString::Printf(TEXT("{Green}Registered Archetypes count: {white}%d {green}data ver: {white}%d"), EntityManager.DebugGetArchetypesCount(), EntityManager.GetArchetypeDataVersion()))
350 Вызывает AddTextLine(FString::Printf(TEXT("{Green}Search range: {White}%.0f"), SearchRange))
352 Объявляет — const FTransformFragment* TransformFragment = nullptr;
353 Если (CachedEntity.IsValid())
355   Вызывает AddTextLine(FString::Printf(TEXT("{Green}Entity: {White}%s"), *CachedEntity.DebugGetDescription()))
356   Записывает в TransformFragment значение EntityManager.GetFragmentDataPtr<FTransformFragment>(CachedEntity)
357   Если (TransformFragment)
359     Вызывает AddTextLine(FString::Printf(TEXT("{Green}Distance: {White}%.0f"), FVector::Distance(TransformFragment->GetTransform().GetLocation(), ViewLocation)))
363 Если (UE::Mass::Debug::HasDebugEntities())
365   Объявляет — int32 RangeBegin, RangeEnd;
366   Вызывает UE::Mass::Debug::GetDebugEntitiesRange(RangeBegin, RangeEnd)
368   Если (RangeBegin != RangeEnd)
370     Вызывает AddTextLine(FString::Printf(TEXT("{Green}Debugged entity range: {orange}%d-%d"), RangeBegin, RangeEnd))
374 Если (bShowArchetypes)
376   Объявляет — FStringOutputDevice Ar;
377   Вызывает Ar.SetAutoEmitLineTerminator(true)
378   Вызывает EntityManager.DebugPrintArchetypes(Ar, /*bIncludeEmpty*/false)
380   Вызывает AddTextLine(Ar)
383 Если (bShowViewers)
385   Если (UMassLODSubsystem* LODSubsystem = World->GetSubsystem<UMassLODSubsystem>())
387     Перебор — for (const FViewerInfo& Viewer : LODSubsystem->GetViewers())
389       Вызывает AddShape(FGameplayDebuggerShape::MakeCylinder(Viewer.Location, ViewerCylinderMarkLRadius, ViewerCylinderMarkLength, FColor::Blue))
394 Если (CachedEntity.IsSet() && bMarkEntityBeingDebugged && TransformFragment)
396   Объявляет — const FVector Location = TransformFragment->GetTransform().GetLocation();
397   Вызывает AddShape(FGameplayDebuggerShape::MakeBox(Location, FVector(8,8,500), FColor::Purple, FString::Printf(TEXT("[%s]"), *CachedEntity.DebugGetDescription())))
398   Вызывает AddShape(FGameplayDebuggerShape::MakePoint(Location, 10, FColor::Purple))
401 Если (CachedEntity.IsSet() && Debugger)
403   Вызывает AddTextLine(Debugger->GetSelectedEntityInfo())
407 Если (bShowShapes && Debugger)
410   Вызывает Debugger->ForEachShape(EMassEntityDebugShape::Box, [this](const UMassDebuggerSubsystem::FShapeDesc& Desc) { AddShape(FGameplayDebuggerShape::MakeBox(Desc.Location, FVector(Desc.Size), FColor::Blue)); })
418   Объявляет — static const float Tan025Rad = FMath::Tan(0.25f);
419   Вызывает Debugger->ForEachShape(EMassEntityDebugShape::Cone, [this](const UMassDebuggerSubsystem::FShapeDesc& Desc) { AddShape(FGameplayDebuggerShape::MakeCone(Desc.Location, FVector::UpVector, Desc.Size / Tan025Rad, FColor::Orange)); })
425   Вызывает Debugger->ForEachShape(EMassEntityDebugShape::Cylinder, [this](const UMassDebuggerSubsystem::FShapeDesc& Desc) { AddShape(FGameplayDebuggerShape::MakeCylinder(Desc.Location, Desc.Size, Desc.Size * 2, FColor::Yellow)); })
431   Вызывает Debugger->ForEachShape(EMassEntityDebugShape::Capsule, [this](const UMassDebuggerSubsystem::FShapeDesc& Desc) { AddShape(FGameplayDebuggerShape::MakeCapsule(Desc.Location, Desc.Size, Desc.Size * 2, FColor::Green)); })
437 Если (bShowAgentFragments)
439   Если (CachedEntity.IsSet())
443     Если (EntityManager.IsEntityActive(CachedEntity))
445       Вызывает AddTextLine(FString::Printf(TEXT("{Green}Type: {White}%s"), (AgentComp == nullptr) ? TEXT("N/A") : AgentComp->IsPuppet() ? TEXT("PUPPET") : TEXT("AGENT")))
447       Если (bShowEntityDetails)
449         Объявляет — FStringOutputDevice FragmentsDesc;
450         Вызывает FragmentsDesc.SetAutoEmitLineTerminator(true)
451         Объявляет — const TCHAR* PrefixToRemove = TEXT("DataFragment_");
452         Вызывает FMassDebugger::OutputEntityDescription(FragmentsDesc, EntityManager, CachedEntity, PrefixToRemove)
453         Вызывает AddTextLine(FString::Printf(TEXT("{Green}Fragments:\n{White}%s"), *FragmentsDesc))
455       Иначе
457         Объявляет — const FMassArchetypeHandle Archetype = EntityManager.GetArchetypeForEntity(CachedEntity);
458         Объявляет — const FMassArchetypeCompositionDescriptor& Composition = EntityManager.GetArchetypeComposition(Archetype);
460         Объявляет — auto DescriptionBuilder = [](const TArray<FName>& ItemNames) -> FString { constexpr int ColumnsCount = 2; FString Description; int ColumnIndex = 0; for (const FName Name : ItemNames) { if (++ColumnIndex >= ColumnsCount) { ColumnIndex = 0; Description += TEXT("\n"); } Description += FString::Printf(TEXT("%s,\t"), *Name.ToString()); } return Description; };
476         Объявляет — TArray<FName> ItemNames;
477         Вызывает Composition.Get<FMassTagBitSet>().DebugGetIndividualNames(ItemNames)
478         Вызывает AddTextLine(FString::Printf(TEXT("{Green}Tags:{White}%s"), *DescriptionBuilder(ItemNames)))
480         Вызывает ItemNames.Reset()
481         Вызывает Composition.Get<FMassFragmentBitSet>().DebugGetIndividualNames(ItemNames)
482         Вызывает AddTextLine(FString::Printf(TEXT("{Green}Fragments:{White}%s"), *DescriptionBuilder(ItemNames)))
484         Вызывает ItemNames.Reset()
485         Вызывает Composition.Get<FMassChunkFragmentBitSet>().DebugGetIndividualNames(ItemNames)
486         Вызывает AddTextLine(FString::Printf(TEXT("{Green}Chunk Fragments:{White}%s"), *DescriptionBuilder(ItemNames)))
488         Вызывает ItemNames.Reset()
489         Вызывает Composition.Get<FMassSharedFragmentBitSet>().DebugGetIndividualNames(ItemNames)
490         Вызывает AddTextLine(FString::Printf(TEXT("{Green}Shared Fragments:{White}%s"), *DescriptionBuilder(ItemNames)))
492         Вызывает ItemNames.Reset()
493         Вызывает Composition.Get<FMassConstSharedFragmentBitSet>().DebugGetIndividualNames(ItemNames)
494         Вызывает AddTextLine(FString::Printf(TEXT("{Green}Const Shared Fragments:{White}%s"), *DescriptionBuilder(ItemNames)))
497       Если (TransformFragment)
499         Объявляет — constexpr float CapsuleRadius = 50.f;
500         Вызывает AddShape(FGameplayDebuggerShape::MakeCapsule(TransformFragment->GetTransform().GetLocation() + 2.f * CapsuleRadius * FVector::UpVector, CapsuleRadius, CapsuleRadius * 2.f, FColor::Orange))
503     Иначе
505       Вызывает CachedEntity.Reset()
508   Иначе
510     Вызывает AddTextLine(FString::Printf(TEXT("{Green}Entity: {Red}INACTIVE")))
514 Вызывает NearEntityDescriptions.Reset()
515 Если (bShowNearEntityOverview && OwnerPC)
517   Объявляет — FMassEntityQuery EntityQuery(EntityManager.AsShared());
518   Вызывает EntityQuery.AddRequirement<FMassStateTreeInstanceFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
519   Вызывает EntityQuery.AddConstSharedRequirement<FMassStateTreeSharedFragment>(EMassFragmentPresence::Optional)
520   Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
521   Вызывает EntityQuery.AddRequirement<FAgentRadiusFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
522   Вызывает EntityQuery.AddRequirement<FMassSteeringFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
523   Вызывает EntityQuery.AddRequirement<FMassStandingSteeringFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
524   Вызывает EntityQuery.AddRequirement<FMassGhostLocationFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
525   Вызывает EntityQuery.AddRequirement<FMassVelocityFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
526   Вызывает EntityQuery.AddRequirement<FMassDesiredMovementFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
527   Вызывает EntityQuery.AddRequirement<FMassForceFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
528   Вызывает EntityQuery.AddRequirement<FMassMoveTargetFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
529   Вызывает EntityQuery.AddRequirement<FMassLookAtFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
530   Вызывает EntityQuery.AddRequirement<FMassLookAtTargetFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
531   Вызывает EntityQuery.AddRequirement<FMassSimulationLODFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
532   Вызывает EntityQuery.AddRequirement<FMassZoneGraphShortPathFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
533   Вызывает EntityQuery.AddRequirement<FMassNavMeshShortPathFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
534   Вызывает EntityQuery.AddRequirement<FMassNavMeshCachedPathFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
535   Вызывает EntityQuery.AddRequirement<FMassSmartObjectUserFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
536   Вызывает EntityQuery.AddTagRequirement<FMassOffLODTag>(EMassFragmentPresence::Optional)
538   Объявляет — const double CurrentTime = World->GetTimeSeconds();
540   Объявляет — UMassStateTreeSubsystem* MassStateTreeSubsystem = World->GetSubsystem<UMassStateTreeSubsystem>();
541   Объявляет — USmartObjectSubsystem* SmartObjectSubsystem = World->GetSubsystem<USmartObjectSubsystem>();
543   Если (MassStateTreeSubsystem && SmartObjectSubsystem)
545     Объявляет — FMassExecutionContext Context(EntityManager, 0.0f);
547     Вызывает EntityQuery.ForEachEntityChunk(Context, [this, MassStateTreeSubsystem, SmartObjectSubsystem, LookAtSubsystem, ViewLocation, ViewDirection, CurrentTime](FMassExecutionContext& Context) { FMassEntityManager& EntityManager = Context.GetEntityManagerChecked(); const int32 NumEntities = Context.GetNumEntities(); const TConstArrayView<FMassStateTreeInstanceFragment> StateTreeInstanceList = Context.GetFragmentView<FMassStateTreeInstanceFragment>(); const TConstArrayView<FTransformFragment> TransformList = Context.GetFragmentView<FTransformFragment>(); const TConstArrayView<FAgentRadiusFragment> RadiusList = Context.GetFragmentView<FAgentRadiusFragment>(); const TConstArrayView<FMassSteeringFragment> SteeringList = Context.GetFragmentView<FMassSteeringFragment>(); const TConstArrayView<FMassStandingSteeringFragment> StandingSteeringList = Context.GetFragmentView<FMassStandingSteeringFragment>(); const TConstArrayView<FMassGhostLocationFragment> GhostList = Context.GetFragmentView<FMassGhostLocationFragment>(); const TConstArrayView<FMassVelocityFragment> VelocityList = Context.GetFragmentView<FMassVelocityFragment>(); const TConstArrayView<FMassDesiredMovementFragment> DesiredMovementList = Context.GetFragmentView<FMassDesiredMovementFragment>(); const TConstArrayView<FMassForceFragment> ForceList = Context.GetFragmentView<FMassForceFragment>(); const TConstArrayView<FMassMoveTargetFragment> MoveTargetList = Context.GetFragmentView<FMassMoveTargetFragment>(); const TConstArrayView<FMassLookAtFragment> LookAtList = Context.GetFragmentView<FMassLookAtFragment>(); const TConstArrayView<FMassLookAtTargetFragment> LookAtTargetList = Context.GetFragmentView<FMassLookAtTargetFragment>(); const TConstArrayView<FMassSimulationLODFragment> SimLODList = Context.GetFragmentView<FMassSimulationLODFragment>(); const TConstArrayView<FMassZoneGraphShortPathFragment> ZoneGraphShortPathList = Context.GetFragmentView<FMassZoneGraphShortPathFragment>(); const TConstArrayView<FMassNavMeshShortPathFragment> NavMeshShortPathList = Context.GetFragmentView<FMassNavMeshShortPathFragment>(); const TConstArrayView<FMassNavMeshCachedPathFragment> NavMeshPathList = Context.GetFragmentView<FMassNavMeshCachedPathFragment>(); const TConstArrayView<FMassSmartObjectUserFragment> SOUserList = Context.GetFragmentView<FMassSmartObjectUserFragment>(); const bool bHasForce = (ForceList.Num() > 0); const bool bHasGhostLocation = (GhostList.Num() > 0); const bool bHasLOD = (SimLODList.Num() > 0); const bool bHasLookAt = (LookAtList.Num() > 0); const bool bHasMoveTarget = (MoveTargetList.Num() > 0); const bool bHasRadius = (RadiusList.Num() > 0); const bool bHasSOUser = (SOUserList.Num() > 0); const bool bHasStandingSteering = (StandingSteeringList.Num() > 0); const bool bHasStateTree = (StateTreeInstanceList.Num() > 0); const bool bHasSteering = (SteeringList.Num() > 0); const bool bHasVelocity = (VelocityList.Num() > 0); const bool bHasDesiredMovement = (DesiredMovementList.Num() > 0); const bool bHasNavMeshShortPaths = (NavMeshShortPathList.Num() > 0); const bool bHasNavMeshPaths = (NavMeshPathList.Num() > 0); const UGameplayDebuggerUserSettings* Settings = GetDefault<UGameplayDebuggerUserSettings>(); const FVector::FReal MaxViewDistance = Settings->MaxViewDistance; const FVector::FReal MinViewDirDot = FMath::Cos(FMath::DegreesToRadians(Settings->MaxViewAngle)); for (int32 EntityIndex = 0; EntityIndex < NumEntities; ++EntityIndex) { FMassEntityHandle Entity = Context.GetEntity(EntityIndex); const FTransformFragment& Transform = TransformList[EntityIndex]; const FVector EntityLocation = Transform.GetTransform().GetLocation(); // Cull entities const FVector DirToEntity = EntityLocation - ViewLocation; const FVector::FReal DistanceToEntitySq = DirToEntity.SquaredLength(); if (DistanceToEntitySq > FMath::Square(MaxViewDistance)) { continue; } const FVector::FReal ViewDot = FVector::DotProduct(DirToEntity.GetSafeNormal(), ViewDirection); if (ViewDot < MinViewDirDot) { continue; } // Draw entity position and orientation. const FVector ZBaseOffset(0, 0, 20); const FVector ZDeltaOffset(0, 0, 1); FVector BasePos = EntityLocation + ZBaseOffset; const FVector EntityForward = Transform.GetTransform().GetRotation().GetForwardVector(); constexpr float DebugShapeRadius = 10.f; if (bHasRadius) { AddShape(FGameplayDebuggerShape::MakeCircle(BasePos, FVector::UpVector, RadiusList[EntityIndex].Radius, FColor::White)); AddShape(FGameplayDebuggerShape::MakeSegment(BasePos, BasePos + EntityForward * RadiusList[EntityIndex].Radius, FColor::White)); } else { AddShape(FGameplayDebuggerShape::MakeCircle(BasePos, FVector::UpVector, DebugShapeRadius, FColor::Red)); AddShape(FGameplayDebuggerShape::MakeSegment(BasePos, BasePos + EntityForward * DebugShapeRadius, FColor::Red)); } if (bHasVelocity) { // Velocity target BasePos += ZDeltaOffset; AddShape(FGameplayDebuggerShape::MakeArrow(BasePos, BasePos + VelocityList[EntityIndex].Value, 10.0f, 2.0f, FColor::Yellow)); } if (bHasSteering) { // Steering target BasePos += ZDeltaOffset; AddShape(FGameplayDebuggerShape::MakeArrow(BasePos, BasePos + SteeringList[EntityIndex].DesiredVelocity, 10.0f, 1.0f, FColorList::Pink)); } // Look at if (bShowEntityLookAt && bHasLookAt) { constexpr FVector::FReal LookArrowLength = 100.; constexpr float TargetArrowHeadSize = 10.f; constexpr float TargetArrowThickness = 1.f; constexpr float LookArrowHeadSize = 20.f; constexpr float LookArrowThickness = 2.f; FVector LookAtBasePos = EntityLocation; // Apply the offset for the entity looking at something if (LookAtTargetList.Num()) { LookAtBasePos += LookAtTargetList[EntityIndex].Offset; } else { const FVector TargetOffset = GetDefault<UMassLookAtSettings>()->GetDefaultTargetLocationOffset(); LookAtBasePos += TargetOffset.IsZero() ? FVector(0, 0, 160) : TargetOffset; } const FMassLookAtFragment& LookAt = LookAtList[EntityIndex]; const FVector WorldLookDirection = Transform.GetTransform().TransformVector(LookAt.Direction); bool bLookArrowDrawn = false; if (LookAt.LookAtMode == EMassLookAtMode::LookAtEntity && EntityManager.IsEntityValid(LookAt.TrackedEntity)) { // Target location is expected to include its own offset FVector TargetPosition = LookAt.MainTargetLocation; AddShape(FGameplayDebuggerShape::MakeCircle(TargetPosition, FVector::UpVector, bHasRadius ? RadiusList[EntityIndex].Radius : DebugShapeRadius, FColor::Red)); AddShape(FGameplayDebuggerShape::MakeArrow(LookAtBasePos, TargetPosition, TargetArrowHeadSize, TargetArrowThickness, FColor::Red)); const FVector::FReal TargetDistance = FMath::Max(LookArrowLength, FVector::DotProduct(WorldLookDirection, TargetPosition - LookAtBasePos)); AddShape(FGameplayDebuggerShape::MakeArrow(LookAtBasePos, LookAtBasePos + WorldLookDirection * TargetDistance, LookArrowHeadSize, LookArrowThickness, FColorList::LightGrey)); bLookArrowDrawn = true; } if (LookAt.bRandomGazeEntities && EntityManager.IsEntityValid(LookAt.GazeTrackedEntity)) { // Target location is expected to include its own offset FVector TargetPosition = LookAt.GazeTargetLocation; AddShape(FGameplayDebuggerShape::MakeCircle(TargetPosition, FVector::UpVector, bHasRadius ? RadiusList[EntityIndex].Radius : DebugShapeRadius, FColorList::Goldenrod)); AddShape(FGameplayDebuggerShape::MakeArrow(LookAtBasePos, TargetPosition, TargetArrowHeadSize, TargetArrowThickness, FColorList::Goldenrod)); } if (!bLookArrowDrawn) { AddShape(FGameplayDebuggerShape::MakeArrow(LookAtBasePos, LookAtBasePos + WorldLookDirection * LookArrowLength, LookArrowHeadSize, LookArrowThickness, FColor::Turquoise)); } } // SmartObject if (bHasSOUser) { const FMassSmartObjectUserFragment& SOUser = SOUserList[EntityIndex]; if (SOUser.InteractionHandle.IsValid()) { const FTransform SlotTransform = SmartObjectSubsystem->GetSlotTransform(SOUser.InteractionHandle).Get(FTransform::Identity); const FVector SlotLocation = SlotTransform.GetLocation(); AddShape(FGameplayDebuggerShape::MakeSegment(EntityLocation + ZBaseOffset, SlotLocation + ZBaseOffset, 3.0f, FColorList::Orange)); } } // Desired velocity if (bHasDesiredMovement) { BasePos += ZDeltaOffset; const FVector& DesiredVelocity = DesiredMovementList[EntityIndex].DesiredVelocity; AddShape(FGameplayDebuggerShape::MakeArrow(BasePos, BasePos + DesiredVelocity, 10.0f, 2.0f, FColor::Blue)); } const bool bIsLODOff = Context.DoesArchetypeHaveTag<FMassOffLODTag>(); if (bIsLODOff) { // Draw a slightly bigger circle than the entity radius. AddShape(FGameplayDebuggerShape::MakeCircle(BasePos+FVector(0,0,1), FVector::UpVector, bHasRadius ? RadiusList[EntityIndex].Radius + 5 : DebugShapeRadius + 5, FColor::Purple)); } // Path if (bShowNearEntityPath && bHasMoveTarget && bHasRadius) { // Move target const FMassMoveTargetFragment& MoveTarget = MoveTargetList[EntityIndex]; const FVector MoveBasePos = MoveTarget.Center + ZBaseOffset + ZDeltaOffset; AddShape(FGameplayDebuggerShape::MakeCircle(MoveBasePos, FVector::UpVector, 5.0f, FColorList::MediumVioletRed)); AddShape(FGameplayDebuggerShape::MakeArrow(MoveBasePos, MoveBasePos + MoveTarget.Forward * RadiusList[EntityIndex].Radius, 10.0f, 1.0f, FColorList::MediumVioletRed)); if (!ZoneGraphShortPathList.IsEmpty()) { const FMassZoneGraphShortPathFragment& ShortPath = ZoneGraphShortPathList[EntityIndex]; for (uint8 PointIndex = 0; PointIndex < ShortPath.NumPoints - 1; PointIndex++) { const FMassZoneGraphPathPoint& CurrPoint = ShortPath.Points[PointIndex]; const FMassZoneGraphPathPoint& NextPoint = ShortPath.Points[PointIndex + 1]; AddShape(FGameplayDebuggerShape::MakeSegment(CurrPoint.Position + ZBaseOffset, NextPoint.Position + ZBaseOffset, /*Thickness*/3.f, FColorList::Grey)); } for (uint8 PointIndex = 0; PointIndex < ShortPath.NumPoints; PointIndex++) { const FMassZoneGraphPathPoint& CurrPoint = ShortPath.Points[PointIndex]; const FVector CurrBase = CurrPoint.Position + ZBaseOffset; // Lane tangents AddShape(FGameplayDebuggerShape::MakeSegment(CurrBase, CurrBase + CurrPoint.Tangent.GetVector() * 50.f, /*Thickness*/1.f, FColorList::LightGrey)); } } if (bHasNavMeshShortPaths && Entity == CachedEntity) { const FMassNavMeshShortPathFragment& ShortPath = NavMeshShortPathList[EntityIndex]; FColor CorridorColor = FColorList::Yellow; if (bHasNavMeshPaths) { const FMassNavMeshCachedPathFragment& Path = NavMeshPathList[EntityIndex]; CorridorColor = Path.PathSource == EMassNavigationPathSource::NavMesh ? FColorList::Cyan : (Path.PathSource == EMassNavigationPathSource::Spline) ? FColorList::Blue : FColorList::Black; } for (uint8 PointIndex = 0; PointIndex < ShortPath.NumPoints - 1; PointIndex++) { const FMassNavMeshPathPoint& CurrPoint = ShortPath.Points[PointIndex]; const FMassNavMeshPathPoint& NextPoint = ShortPath.Points[PointIndex + 1]; AddShape(FGameplayDebuggerShape::MakeSegment(CurrPoint.Position + ZBaseOffset, NextPoint.Position + ZBaseOffset, /*Thickness*/3.f, FColorList::GreenYellow)); AddShape(FGameplayDebuggerShape::MakeSegment(CurrPoint.Left + ZBaseOffset, NextPoint.Left + ZBaseOffset, /*Thickness*/2.f, CorridorColor)); AddShape(FGameplayDebuggerShape::MakeSegment(CurrPoint.Right + ZBaseOffset, NextPoint.Right + ZBaseOffset, /*Thickness*/2.f, CorridorColor)); } for (uint8 PointIndex = 0; PointIndex < ShortPath.NumPoints; PointIndex++) { const FMassNavMeshPathPoint& CurrPoint = ShortPath.Points[PointIndex]; const FVector CurrBase = CurrPoint.Position + ZBaseOffset; // Path tangents AddShape(FGameplayDebuggerShape::MakeSegment(CurrBase, CurrBase + CurrPoint.Tangent.GetVector() * 50.f, /*Thickness*/1.f, FColorList::LightGrey)); } } } if (bShowNearEntityAvoidance && bHasMoveTarget && bHasRadius && bHasGhostLocation) { const FMassMoveTargetFragment& MoveTarget = MoveTargetList[EntityIndex]; const FAgentRadiusFragment& Radius = RadiusList[EntityIndex]; const FMassGhostLocationFragment& Ghost = GhostList[EntityIndex]; // Standing avoidance. if (Ghost.IsValid(MoveTarget.GetCurrentActionID())) { FVector GhostBasePos = Ghost.Location + ZBaseOffset; AddShape(FGameplayDebuggerShape::MakeCircle(GhostBasePos, FVector::UpVector, Radius.Radius, FColorList::LightGrey)); GhostBasePos += FVector(0,0,5); AddShape(FGameplayDebuggerShape::MakeArrow(GhostBasePos, GhostBasePos + Ghost.Velocity, 10.0f, 2.0f, FColorList::LightGrey)); if (bHasStandingSteering) { const FVector GhostTargetBasePos = StandingSteeringList[EntityIndex].TargetLocation + FVector(0.0f, 0.0f, 25.0f); AddShape(FGameplayDebuggerShape::MakeCircle(GhostTargetBasePos, FVector::UpVector, Radius.Radius * 0.75f, FColorList::Orange)); } } } // Status if (EntityDescriptionVerbosity >= EEntityDescriptionVerbosity::Minimal && DistanceToEntitySq < FMath::Square(MaxViewDistance * 0.5f)) { FString Status; // Entity name Status += TEXT("{orange}"); Status += Entity.DebugGetDescription(); if (EntityDescriptionVerbosity >= EEntityDescriptionVerbosity::Full) { // LOD if (bHasLOD) { Status += TEXT(" {white}LOD "); switch (SimLODList[EntityIndex].LOD) { case EMassLOD::High: Status += TEXT("High"); break; case EMassLOD::Medium: Status += TEXT("Med"); break; case EMassLOD::Low: Status += TEXT("Low"); break; case EMassLOD::Off: Status += TEXT("Off"); break; default: Status += TEXT("?"); break; } } Status += TEXT("\n"); // StateTree if (bHasStateTree) { // Current StateTree task // Optional shared fragment is expected to be present for entities with a StateTree instance const FMassStateTreeSharedFragment& SharedStateTree = Context.GetConstSharedFragment<FMassStateTreeSharedFragment>(); if (const UStateTree* StateTree = SharedStateTree.StateTree) { if (FStateTreeInstanceData* InstanceData = MassStateTreeSubsystem->GetInstanceData(StateTreeInstanceList[EntityIndex].InstanceHandle)) { FStateTreeReadOnlyExecutionContext StateTreeContext(MassStateTreeSubsystem, StateTree, *InstanceData); Status += StateTreeContext.GetActiveStateName(); Status += FString::Printf(TEXT("  {yellow}%d{white}\n"), StateTreeContext.GetStateChangeCount()); } else { Status += TEXT("{red}<No StateTree instance>{white}\n"); } } } // Movement info if (bHasMoveTarget) { const FMassMoveTargetFragment& MoveTarget = MoveTargetList[EntityIndex]; if (bHasVelocity && bHasForce) { Status += FString::Printf(TEXT("{yellow}%s/%03d {lightgrey}Speed:{white}%.1f {lightgrey}Force:{white}%.1f\n"), *UEnum::GetDisplayValueAsText(MoveTarget.GetCurrentAction()).ToString(), MoveTarget.GetCurrentActionID(), VelocityList[EntityIndex].Value.Length(), ForceList[EntityIndex].Value.Length()); } Status += FString::Printf(TEXT("{pink}-> %s {white}Dist: %.1f\n"), *UEnum::GetDisplayValueAsText(MoveTarget.IntentAtGoal).ToString(), MoveTarget.DistanceToGoal); } if (bShowNearEntityPath && bHasNavMeshShortPaths) { // Display more movement info const FMassNavMeshShortPathFragment ShortPath = NavMeshShortPathList[EntityIndex]; if (ShortPath.bInitialized) { Status += FString::Printf(TEXT("ShortPath: %i pts, progress: %0.f\n%s (%s) %s\n"), ShortPath.NumPoints, ShortPath.MoveTargetProgressDistance, ShortPath.bDone ? TEXT("{green}done{yellow}") : TEXT("{yellow}in progress"), ShortPath.bPartialResult ? TEXT("{yellow}partial") : TEXT("{yellow}final"), ShortPath.bDone && !ShortPath.bPartialResult ? TEXT("{green}PATH COMPLETED") : TEXT("")); } } // LookAt if (bShowEntityLookAt && bHasLookAt) { const FMassLookAtFragment& LookAt = LookAtList[EntityIndex]; const double RemainingTime = LookAt.GazeDuration - (CurrentTime - LookAt.GazeStartTime); Status += FString::Printf(TEXT("{turquoise}%s/%s {lightgrey}%.1f\n"), *UEnum::GetDisplayValueAsText(LookAt.LookAtMode).ToString(), *UEnum::GetDisplayValueAsText(LookAt.RandomGazeMode).ToString(), RemainingTime); if (LookAtSubsystem != nullptr) { Status += FString::Printf(TEXT("{lightgrey}%s\n"), *LookAtSubsystem->DebugGetRequestsString(Entity)); } } } if (!Status.IsEmpty()) { BasePos += FVector(0,0,50); constexpr FVector::FReal ViewWeight = 0.6f; // Higher the number the more the view angle affects the score. const FVector::FReal ViewScale = 1. - (ViewDot / MinViewDirDot); // Zero at center of screen NearEntityDescriptions.Emplace(static_cast<float>(DistanceToEntitySq * ((1. - ViewWeight) + ViewScale * ViewWeight)), BasePos, Status); } } } })
915   Если (bShowNearEntityAvoidance)
917     Объявляет — FMassEntityQuery EntityColliderQuery(EntityManager.AsShared());
918     Вызывает EntityColliderQuery.AddRequirement<FMassAvoidanceColliderFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
919     Вызывает EntityColliderQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
920     Вызывает EntityColliderQuery.AddRequirement<FAgentRadiusFragment>(EMassFragmentAccess::ReadOnly)
921     Объявляет — FMassExecutionContext Context(EntityManager, 0.f);
922     Вызывает EntityColliderQuery.ForEachEntityChunk(Context, [this, ViewLocation, ViewDirection](const FMassExecutionContext& Context) { const int32 NumEntities = Context.GetNumEntities(); const TConstArrayView<FTransformFragment> TransformList = Context.GetFragmentView<FTransformFragment>(); const TConstArrayView<FMassAvoidanceColliderFragment> CollidersList = Context.GetFragmentView<FMassAvoidanceColliderFragment>(); const TConstArrayView<FAgentRadiusFragment> RadiiList = Context.GetFragmentView<FAgentRadiusFragment>(); const bool bHasCollider = (CollidersList.Num() > 0); for (int32 EntityIndex = 0; EntityIndex < NumEntities; ++EntityIndex) { const FTransformFragment& Transform = TransformList[EntityIndex]; const FVector EntityLocation = Transform.GetTransform().GetLocation(); const FVector EntityForward = Transform.GetTransform().GetRotation().GetForwardVector(); FVector BasePos = EntityLocation + FVector(0.0f ,0.0f ,25.0f ); // Cull entities if (!IsLocationInViewCone(ViewLocation, ViewDirection, EntityLocation)) { continue; } // Display colliders if (bHasCollider) { const FMassAvoidanceColliderFragment& Collider = CollidersList[EntityIndex]; if (Collider.Type == EMassColliderType::Circle) { AddShape(FGameplayDebuggerShape::MakeCircle(BasePos, FVector::UpVector, Collider.GetCircleCollider().Radius, FColor::Blue)); } else if (Collider.Type == EMassColliderType::Pill) { const FMassPillCollider& Pill = Collider.GetPillCollider(); AddShape(FGameplayDebuggerShape::MakeCircle(BasePos + Pill.HalfLength * EntityForward, FVector::UpVector, Pill.Radius, FColor::Blue)); AddShape(FGameplayDebuggerShape::MakeCircle(BasePos - Pill.HalfLength * EntityForward, FVector::UpVector, Pill.Radius, FColor::Blue)); } } else { // Fallback on radius const FAgentRadiusFragment& RadiusFragment = RadiiList[EntityIndex]; AddShape(FGameplayDebuggerShape::MakeCircle(BasePos + FVector(0,0,2), FVector::UpVector, RadiusFragment.Radius, FColor::Orange)); } } })
971   Вызывает NearEntityDescriptions.Sort([](const FEntityDescription& LHS, const FEntityDescription& RHS){ return LHS.Score < RHS.Score; })
972   Объявляет — constexpr int32 MaxLabels = 15;
973   Если (NearEntityDescriptions.Num() > MaxLabels)
975     Вызывает NearEntityDescriptions.RemoveAt(MaxLabels, NearEntityDescriptions.Num() - MaxLabels)
979 Если (const UMassLookAtSubsystem* MassLookAtSubsystem = World->GetSubsystem<UMassLookAtSubsystem>())
981   Вызывает AddTextLine(FString::Printf(TEXT("%d LookAt targets"), MassLookAtSubsystem->DebugGetRegisteredTargetCount()))
984 Если (const UMassActorSubsystem* ActorSubsystem = World->GetSubsystem<UMassActorSubsystem>())
986   Вызывает AddTextLine(FString::Printf(TEXT("%d actor/entity pairs"), ActorSubsystem->DebugGetRegisteredActorCount()))
```

<a id="sym-29286"></a>

## FGameplayDebuggerCategory_Mass::CollectData::__anon5bab7c911e02

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 411 · function

```
FGameplayDebuggerCategory_Mass::CollectData::__anon5bab7c911e02(const UMassDebuggerSubsystem::FShapeDesc& Desc)
```

Лямбда AST · строки 411–413

```
410 Захват лямбды — [this]
412 Вызывает AddShape(FGameplayDebuggerShape::MakeBox(Desc.Location, FVector(Desc.Size), FColor::Blue))
```

<a id="sym-29287"></a>

## FGameplayDebuggerCategory_Mass::CollectData::__anon5bab7c911f02

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 420 · function

```
FGameplayDebuggerCategory_Mass::CollectData::__anon5bab7c911f02(const UMassDebuggerSubsystem::FShapeDesc& Desc)
```

Лямбда AST · строки 420–422

```
419 Захват лямбды — [this]
421 Вызывает AddShape(FGameplayDebuggerShape::MakeCone(Desc.Location, FVector::UpVector, Desc.Size / Tan025Rad, FColor::Orange))
```

<a id="sym-29288"></a>

## FGameplayDebuggerCategory_Mass::CollectData::__anon5bab7c912002

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 426 · function

```
FGameplayDebuggerCategory_Mass::CollectData::__anon5bab7c912002(const UMassDebuggerSubsystem::FShapeDesc& Desc)
```

Лямбда AST · строки 426–428

```
425 Захват лямбды — [this]
427 Вызывает AddShape(FGameplayDebuggerShape::MakeCylinder(Desc.Location, Desc.Size, Desc.Size * 2, FColor::Yellow))
```

<a id="sym-29289"></a>

## FGameplayDebuggerCategory_Mass::CollectData::__anon5bab7c912102

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 432 · function

```
FGameplayDebuggerCategory_Mass::CollectData::__anon5bab7c912102(const UMassDebuggerSubsystem::FShapeDesc& Desc)
```

Лямбда AST · строки 432–434

```
431 Захват лямбды — [this]
433 Вызывает AddShape(FGameplayDebuggerShape::MakeCapsule(Desc.Location, Desc.Size, Desc.Size * 2, FColor::Green))
```

<a id="sym-29290"></a>

## FGameplayDebuggerCategory_Mass::CollectData::__anon5bab7c912202

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 460 · function

```
FString FGameplayDebuggerCategory_Mass::CollectData::__anon5bab7c912202(const TArray<FName>& ItemNames)
```

Лямбда AST · строки 460–474

```
460 Захват лямбды — []
461 Объявляет — constexpr int ColumnsCount = 2;
462 Объявляет — FString Description;
463 Объявляет — int ColumnIndex = 0;
464 Перебор — for (const FName Name : ItemNames)
466   Если (++ColumnIndex >= ColumnsCount)
468     Записывает в ColumnIndex значение 0
469     Обновляет Description операцией += с TEXT("\n")
471   Обновляет Description операцией += с FString::Printf(TEXT("%s,\t"), *Name.ToString())
473 Возвращает Description
```

<a id="sym-29291"></a>

## FGameplayDebuggerCategory_Mass::CollectData::__anon5bab7c912302

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 548 · function

```
FGameplayDebuggerCategory_Mass::CollectData::__anon5bab7c912302(FMassExecutionContext& Context)
```

Лямбда AST · строки 548–912

```
547 Захват лямбды — [this, MassStateTreeSubsystem, SmartObjectSubsystem, LookAtSubsystem, ViewLocation, ViewDirection, CurrentTime]
549 Объявляет — FMassEntityManager& EntityManager = Context.GetEntityManagerChecked();
551 Объявляет — const int32 NumEntities = Context.GetNumEntities();
552 Объявляет — const TConstArrayView<FMassStateTreeInstanceFragment> StateTreeInstanceList = Context.GetFragmentView<FMassStateTreeInstanceFragment>();
553 Объявляет — const TConstArrayView<FTransformFragment> TransformList = Context.GetFragmentView<FTransformFragment>();
554 Объявляет — const TConstArrayView<FAgentRadiusFragment> RadiusList = Context.GetFragmentView<FAgentRadiusFragment>();
555 Объявляет — const TConstArrayView<FMassSteeringFragment> SteeringList = Context.GetFragmentView<FMassSteeringFragment>();
556 Объявляет — const TConstArrayView<FMassStandingSteeringFragment> StandingSteeringList = Context.GetFragmentView<FMassStandingSteeringFragment>();
557 Объявляет — const TConstArrayView<FMassGhostLocationFragment> GhostList = Context.GetFragmentView<FMassGhostLocationFragment>();
558 Объявляет — const TConstArrayView<FMassVelocityFragment> VelocityList = Context.GetFragmentView<FMassVelocityFragment>();
559 Объявляет — const TConstArrayView<FMassDesiredMovementFragment> DesiredMovementList = Context.GetFragmentView<FMassDesiredMovementFragment>();
560 Объявляет — const TConstArrayView<FMassForceFragment> ForceList = Context.GetFragmentView<FMassForceFragment>();
561 Объявляет — const TConstArrayView<FMassMoveTargetFragment> MoveTargetList = Context.GetFragmentView<FMassMoveTargetFragment>();
562 Объявляет — const TConstArrayView<FMassLookAtFragment> LookAtList = Context.GetFragmentView<FMassLookAtFragment>();
563 Объявляет — const TConstArrayView<FMassLookAtTargetFragment> LookAtTargetList = Context.GetFragmentView<FMassLookAtTargetFragment>();
564 Объявляет — const TConstArrayView<FMassSimulationLODFragment> SimLODList = Context.GetFragmentView<FMassSimulationLODFragment>();
565 Объявляет — const TConstArrayView<FMassZoneGraphShortPathFragment> ZoneGraphShortPathList = Context.GetFragmentView<FMassZoneGraphShortPathFragment>();
566 Объявляет — const TConstArrayView<FMassNavMeshShortPathFragment> NavMeshShortPathList = Context.GetFragmentView<FMassNavMeshShortPathFragment>();
567 Объявляет — const TConstArrayView<FMassNavMeshCachedPathFragment> NavMeshPathList = Context.GetFragmentView<FMassNavMeshCachedPathFragment>();
568 Объявляет — const TConstArrayView<FMassSmartObjectUserFragment> SOUserList = Context.GetFragmentView<FMassSmartObjectUserFragment>();
570 Объявляет — const bool bHasForce = (ForceList.Num() > 0);
571 Объявляет — const bool bHasGhostLocation = (GhostList.Num() > 0);
572 Объявляет — const bool bHasLOD = (SimLODList.Num() > 0);
573 Объявляет — const bool bHasLookAt = (LookAtList.Num() > 0);
574 Объявляет — const bool bHasMoveTarget = (MoveTargetList.Num() > 0);
575 Объявляет — const bool bHasRadius = (RadiusList.Num() > 0);
576 Объявляет — const bool bHasSOUser = (SOUserList.Num() > 0);
577 Объявляет — const bool bHasStandingSteering = (StandingSteeringList.Num() > 0);
578 Объявляет — const bool bHasStateTree = (StateTreeInstanceList.Num() > 0);
579 Объявляет — const bool bHasSteering = (SteeringList.Num() > 0);
580 Объявляет — const bool bHasVelocity = (VelocityList.Num() > 0);
581 Объявляет — const bool bHasDesiredMovement = (DesiredMovementList.Num() > 0);
582 Объявляет — const bool bHasNavMeshShortPaths = (NavMeshShortPathList.Num() > 0);
583 Объявляет — const bool bHasNavMeshPaths = (NavMeshPathList.Num() > 0);
585 Объявляет — const UGameplayDebuggerUserSettings* Settings = GetDefault<UGameplayDebuggerUserSettings>();
586 Объявляет — const FVector::FReal MaxViewDistance = Settings->MaxViewDistance;
587 Объявляет — const FVector::FReal MinViewDirDot = FMath::Cos(FMath::DegreesToRadians(Settings->MaxViewAngle));
589 Цикл — for (int32 EntityIndex = 0; EntityIndex < NumEntities; ++EntityIndex)
591   Объявляет — FMassEntityHandle Entity = Context.GetEntity(EntityIndex);
592   Объявляет — const FTransformFragment& Transform = TransformList[EntityIndex];
593   Объявляет — const FVector EntityLocation = Transform.GetTransform().GetLocation();
596   Объявляет — const FVector DirToEntity = EntityLocation - ViewLocation;
597   Объявляет — const FVector::FReal DistanceToEntitySq = DirToEntity.SquaredLength();
598   Если (DistanceToEntitySq > FMath::Square(MaxViewDistance))
600     Переходит к следующей итерации — continue;
602   Объявляет — const FVector::FReal ViewDot = FVector::DotProduct(DirToEntity.GetSafeNormal(), ViewDirection);
603   Если (ViewDot < MinViewDirDot)
605     Переходит к следующей итерации — continue;
609   Объявляет — const FVector ZBaseOffset(0, 0, 20);
610   Объявляет — const FVector ZDeltaOffset(0, 0, 1);
611   Объявляет — FVector BasePos = EntityLocation + ZBaseOffset;
612   Объявляет — const FVector EntityForward = Transform.GetTransform().GetRotation().GetForwardVector();
613   Объявляет — constexpr float DebugShapeRadius = 10.f;
615   Если (bHasRadius)
617     Вызывает AddShape(FGameplayDebuggerShape::MakeCircle(BasePos, FVector::UpVector, RadiusList[EntityIndex].Radius, FColor::White))
618     Вызывает AddShape(FGameplayDebuggerShape::MakeSegment(BasePos, BasePos + EntityForward * RadiusList[EntityIndex].Radius, FColor::White))
620   Иначе
622     Вызывает AddShape(FGameplayDebuggerShape::MakeCircle(BasePos, FVector::UpVector, DebugShapeRadius, FColor::Red))
623     Вызывает AddShape(FGameplayDebuggerShape::MakeSegment(BasePos, BasePos + EntityForward * DebugShapeRadius, FColor::Red))
626   Если (bHasVelocity)
629     Обновляет BasePos операцией += с ZDeltaOffset
630     Вызывает AddShape(FGameplayDebuggerShape::MakeArrow(BasePos, BasePos + VelocityList[EntityIndex].Value, 10.0f, 2.0f, FColor::Yellow))
633   Если (bHasSteering)
636     Обновляет BasePos операцией += с ZDeltaOffset
637     Вызывает AddShape(FGameplayDebuggerShape::MakeArrow(BasePos, BasePos + SteeringList[EntityIndex].DesiredVelocity, 10.0f, 1.0f, FColorList::Pink))
641   Если (bShowEntityLookAt && bHasLookAt)
643     Объявляет — constexpr FVector::FReal LookArrowLength = 100.;
644     Объявляет — constexpr float TargetArrowHeadSize = 10.f;
645     Объявляет — constexpr float TargetArrowThickness = 1.f;
646     Объявляет — constexpr float LookArrowHeadSize = 20.f;
647     Объявляет — constexpr float LookArrowThickness = 2.f;
649     Объявляет — FVector LookAtBasePos = EntityLocation;
652     Если (LookAtTargetList.Num())
654       Обновляет LookAtBasePos операцией += с LookAtTargetList[EntityIndex].Offset
656     Иначе
658       Объявляет — const FVector TargetOffset = GetDefault<UMassLookAtSettings>()->GetDefaultTargetLocationOffset();
659       Обновляет LookAtBasePos операцией += с TargetOffset.IsZero() ? FVector(0, 0, 160) : TargetOffset
662     Объявляет — const FMassLookAtFragment& LookAt = LookAtList[EntityIndex];
663     Объявляет — const FVector WorldLookDirection = Transform.GetTransform().TransformVector(LookAt.Direction);
664     Объявляет — bool bLookArrowDrawn = false;
665     Если (LookAt.LookAtMode == EMassLookAtMode::LookAtEntity && EntityManager.IsEntityValid(LookAt.TrackedEntity))
668       Объявляет — FVector TargetPosition = LookAt.MainTargetLocation;
669       Вызывает AddShape(FGameplayDebuggerShape::MakeCircle(TargetPosition, FVector::UpVector, bHasRadius ? RadiusList[EntityIndex].Radius : DebugShapeRadius, FColor::Red))
670       Вызывает AddShape(FGameplayDebuggerShape::MakeArrow(LookAtBasePos, TargetPosition, TargetArrowHeadSize, TargetArrowThickness, FColor::Red))
672       Объявляет — const FVector::FReal TargetDistance = FMath::Max(LookArrowLength, FVector::DotProduct(WorldLookDirection, TargetPosition - LookAtBasePos));
673       Вызывает AddShape(FGameplayDebuggerShape::MakeArrow(LookAtBasePos, LookAtBasePos + WorldLookDirection * TargetDistance, LookArrowHeadSize, LookArrowThickness, FColorList::LightGrey))
674       Записывает в bLookArrowDrawn значение true
677     Если (LookAt.bRandomGazeEntities && EntityManager.IsEntityValid(LookAt.GazeTrackedEntity))
680       Объявляет — FVector TargetPosition = LookAt.GazeTargetLocation;
681       Вызывает AddShape(FGameplayDebuggerShape::MakeCircle(TargetPosition, FVector::UpVector, bHasRadius ? RadiusList[EntityIndex].Radius : DebugShapeRadius, FColorList::Goldenrod))
682       Вызывает AddShape(FGameplayDebuggerShape::MakeArrow(LookAtBasePos, TargetPosition, TargetArrowHeadSize, TargetArrowThickness, FColorList::Goldenrod))
685     Если (!bLookArrowDrawn)
687       Вызывает AddShape(FGameplayDebuggerShape::MakeArrow(LookAtBasePos, LookAtBasePos + WorldLookDirection * LookArrowLength, LookArrowHeadSize, LookArrowThickness, FColor::Turquoise))
692   Если (bHasSOUser)
694     Объявляет — const FMassSmartObjectUserFragment& SOUser = SOUserList[EntityIndex];
695     Если (SOUser.InteractionHandle.IsValid())
697       Объявляет — const FTransform SlotTransform = SmartObjectSubsystem->GetSlotTransform(SOUser.InteractionHandle).Get(FTransform::Identity);
698       Объявляет — const FVector SlotLocation = SlotTransform.GetLocation();
699       Вызывает AddShape(FGameplayDebuggerShape::MakeSegment(EntityLocation + ZBaseOffset, SlotLocation + ZBaseOffset, 3.0f, FColorList::Orange))
704   Если (bHasDesiredMovement)
706     Обновляет BasePos операцией += с ZDeltaOffset
707     Объявляет — const FVector& DesiredVelocity = DesiredMovementList[EntityIndex].DesiredVelocity;
708     Вызывает AddShape(FGameplayDebuggerShape::MakeArrow(BasePos, BasePos + DesiredVelocity, 10.0f, 2.0f, FColor::Blue))
711   Объявляет — const bool bIsLODOff = Context.DoesArchetypeHaveTag<FMassOffLODTag>();
712   Если (bIsLODOff)
715     Вызывает AddShape(FGameplayDebuggerShape::MakeCircle(BasePos+FVector(0,0,1), FVector::UpVector, bHasRadius ? RadiusList[EntityIndex].Radius + 5 : DebugShapeRadius + 5, FColor::Purple))
720   Если (bShowNearEntityPath && bHasMoveTarget && bHasRadius)
723     Объявляет — const FMassMoveTargetFragment& MoveTarget = MoveTargetList[EntityIndex];
724     Объявляет — const FVector MoveBasePos = MoveTarget.Center + ZBaseOffset + ZDeltaOffset;
725     Вызывает AddShape(FGameplayDebuggerShape::MakeCircle(MoveBasePos, FVector::UpVector, 5.0f, FColorList::MediumVioletRed))
726     Вызывает AddShape(FGameplayDebuggerShape::MakeArrow(MoveBasePos, MoveBasePos + MoveTarget.Forward * RadiusList[EntityIndex].Radius, 10.0f, 1.0f, FColorList::MediumVioletRed))
729     Если (!ZoneGraphShortPathList.IsEmpty())
731       Объявляет — const FMassZoneGraphShortPathFragment& ShortPath = ZoneGraphShortPathList[EntityIndex];
733       Цикл — for (uint8 PointIndex = 0; PointIndex < ShortPath.NumPoints - 1; PointIndex++)
735         Объявляет — const FMassZoneGraphPathPoint& CurrPoint = ShortPath.Points[PointIndex];
736         Объявляет — const FMassZoneGraphPathPoint& NextPoint = ShortPath.Points[PointIndex + 1];
737         Вызывает AddShape(FGameplayDebuggerShape::MakeSegment(CurrPoint.Position + ZBaseOffset, NextPoint.Position + ZBaseOffset, /*Thickness*/3.f, FColorList::Grey))
740       Цикл — for (uint8 PointIndex = 0; PointIndex < ShortPath.NumPoints; PointIndex++)
742         Объявляет — const FMassZoneGraphPathPoint& CurrPoint = ShortPath.Points[PointIndex];
743         Объявляет — const FVector CurrBase = CurrPoint.Position + ZBaseOffset;
745         Вызывает AddShape(FGameplayDebuggerShape::MakeSegment(CurrBase, CurrBase + CurrPoint.Tangent.GetVector() * 50.f, /*Thickness*/1.f, FColorList::LightGrey))
749     Если (bHasNavMeshShortPaths && Entity == CachedEntity)
751       Объявляет — const FMassNavMeshShortPathFragment& ShortPath = NavMeshShortPathList[EntityIndex];
753       Объявляет — FColor CorridorColor = FColorList::Yellow;
754       Если (bHasNavMeshPaths)
756         Объявляет — const FMassNavMeshCachedPathFragment& Path = NavMeshPathList[EntityIndex];
757         Записывает в CorridorColor значение Path.PathSource == EMassNavigationPathSource::NavMesh ? FColorList::Cyan : (Path.PathSource == EMassNavigationPathSource::Spline) ? FColorList::Blue : FColorList::Black
760       Цикл — for (uint8 PointIndex = 0; PointIndex < ShortPath.NumPoints - 1; PointIndex++)
762         Объявляет — const FMassNavMeshPathPoint& CurrPoint = ShortPath.Points[PointIndex];
763         Объявляет — const FMassNavMeshPathPoint& NextPoint = ShortPath.Points[PointIndex + 1];
764         Вызывает AddShape(FGameplayDebuggerShape::MakeSegment(CurrPoint.Position + ZBaseOffset, NextPoint.Position + ZBaseOffset, /*Thickness*/3.f, FColorList::GreenYellow))
765         Вызывает AddShape(FGameplayDebuggerShape::MakeSegment(CurrPoint.Left + ZBaseOffset, NextPoint.Left + ZBaseOffset, /*Thickness*/2.f, CorridorColor))
766         Вызывает AddShape(FGameplayDebuggerShape::MakeSegment(CurrPoint.Right + ZBaseOffset, NextPoint.Right + ZBaseOffset, /*Thickness*/2.f, CorridorColor))
769       Цикл — for (uint8 PointIndex = 0; PointIndex < ShortPath.NumPoints; PointIndex++)
771         Объявляет — const FMassNavMeshPathPoint& CurrPoint = ShortPath.Points[PointIndex];
772         Объявляет — const FVector CurrBase = CurrPoint.Position + ZBaseOffset;
774         Вызывает AddShape(FGameplayDebuggerShape::MakeSegment(CurrBase, CurrBase + CurrPoint.Tangent.GetVector() * 50.f, /*Thickness*/1.f, FColorList::LightGrey))
779   Если (bShowNearEntityAvoidance && bHasMoveTarget && bHasRadius && bHasGhostLocation)
781     Объявляет — const FMassMoveTargetFragment& MoveTarget = MoveTargetList[EntityIndex];
782     Объявляет — const FAgentRadiusFragment& Radius = RadiusList[EntityIndex];
783     Объявляет — const FMassGhostLocationFragment& Ghost = GhostList[EntityIndex];
786     Если (Ghost.IsValid(MoveTarget.GetCurrentActionID()))
788       Объявляет — FVector GhostBasePos = Ghost.Location + ZBaseOffset;
789       Вызывает AddShape(FGameplayDebuggerShape::MakeCircle(GhostBasePos, FVector::UpVector, Radius.Radius, FColorList::LightGrey))
790       Обновляет GhostBasePos операцией += с FVector(0,0,5)
791       Вызывает AddShape(FGameplayDebuggerShape::MakeArrow(GhostBasePos, GhostBasePos + Ghost.Velocity, 10.0f, 2.0f, FColorList::LightGrey))
793       Если (bHasStandingSteering)
795         Объявляет — const FVector GhostTargetBasePos = StandingSteeringList[EntityIndex].TargetLocation + FVector(0.0f, 0.0f, 25.0f);
796         Вызывает AddShape(FGameplayDebuggerShape::MakeCircle(GhostTargetBasePos, FVector::UpVector, Radius.Radius * 0.75f, FColorList::Orange))
802   Если (EntityDescriptionVerbosity >= EEntityDescriptionVerbosity::Minimal && DistanceToEntitySq < FMath::Square(MaxViewDistance * 0.5f))
805     Объявляет — FString Status;
808     Обновляет Status операцией += с TEXT("{orange}")
809     Обновляет Status операцией += с Entity.DebugGetDescription()
811     Если (EntityDescriptionVerbosity >= EEntityDescriptionVerbosity::Full)
814       Если (bHasLOD)
816         Обновляет Status операцией += с TEXT(" {white}LOD ")
817         Выбор ветви — switch (SimLODList[EntityIndex].LOD)
819           Ветка EMassLOD::High
820             Обновляет Status операцией += с TEXT("High")
821             Выходит из ближайшего цикла или switch — break;
822           Ветка EMassLOD::Medium
823             Обновляет Status операцией += с TEXT("Med")
824             Выходит из ближайшего цикла или switch — break;
825           Ветка EMassLOD::Low
826             Обновляет Status операцией += с TEXT("Low")
827             Выходит из ближайшего цикла или switch — break;
828           Ветка EMassLOD::Off
829             Обновляет Status операцией += с TEXT("Off")
830             Выходит из ближайшего цикла или switch — break;
831           Ветка default
832             Обновляет Status операцией += с TEXT("?")
833             Выходит из ближайшего цикла или switch — break;
836       Обновляет Status операцией += с TEXT("\n")
839       Если (bHasStateTree)
843         Объявляет — const FMassStateTreeSharedFragment& SharedStateTree = Context.GetConstSharedFragment<FMassStateTreeSharedFragment>();
844         Если (const UStateTree* StateTree = SharedStateTree.StateTree)
846           Если (FStateTreeInstanceData* InstanceData = MassStateTreeSubsystem->GetInstanceData(StateTreeInstanceList[EntityIndex].InstanceHandle))
848             Объявляет — FStateTreeReadOnlyExecutionContext StateTreeContext(MassStateTreeSubsystem, StateTree, *InstanceData);
849             Обновляет Status операцией += с StateTreeContext.GetActiveStateName()
850             Обновляет Status операцией += с FString::Printf(TEXT("  {yellow}%d{white}\n"), StateTreeContext.GetStateChangeCount())
852           Иначе
854             Обновляет Status операцией += с TEXT("{red}<No StateTree instance>{white}\n")
860       Если (bHasMoveTarget)
862         Объявляет — const FMassMoveTargetFragment& MoveTarget = MoveTargetList[EntityIndex];
863         Если (bHasVelocity && bHasForce)
865           Обновляет Status операцией += с FString::Printf(TEXT("{yellow}%s/%03d {lightgrey}Speed:{white}%.1f {lightgrey}Force:{white}%.1f\n"), *UEnum::GetDisplayValueAsText(MoveTarget.GetCurrentAction()).ToString(), MoveTarget.GetCurrentActionID(), VelocityList[EntityIndex].Value.Length(), ForceList[EntityIndex].Value.Length())
869         Обновляет Status операцией += с FString::Printf(TEXT("{pink}-> %s {white}Dist: %.1f\n"), *UEnum::GetDisplayValueAsText(MoveTarget.IntentAtGoal).ToString(), MoveTarget.DistanceToGoal)
873       Если (bShowNearEntityPath && bHasNavMeshShortPaths)
876         Объявляет — const FMassNavMeshShortPathFragment ShortPath = NavMeshShortPathList[EntityIndex];
877         Если (ShortPath.bInitialized)
879           Обновляет Status операцией += с FString::Printf(TEXT("ShortPath: %i pts, progress: %0.f\n%s (%s) %s\n"), ShortPath.NumPoints, ShortPath.MoveTargetProgressDistance, ShortPath.bDone ? TEXT("{green}done{yellow}") : TEXT("{yellow}in progress"), ShortPath.bPartialResult ? TEXT("{yellow}partial") : TEXT("{yellow}final"), ShortPath.bDone && !ShortPath.bPartialResult ? TEXT("{green}PATH COMPLETED") : TEXT(""))
889       Если (bShowEntityLookAt && bHasLookAt)
891         Объявляет — const FMassLookAtFragment& LookAt = LookAtList[EntityIndex];
892         Объявляет — const double RemainingTime = LookAt.GazeDuration - (CurrentTime - LookAt.GazeStartTime);
893         Обновляет Status операцией += с FString::Printf(TEXT("{turquoise}%s/%s {lightgrey}%.1f\n"), *UEnum::GetDisplayValueAsText(LookAt.LookAtMode).ToString(), *UEnum::GetDisplayValueAsText(LookAt.RandomGazeMode).ToString(), RemainingTime)
896         Если (LookAtSubsystem != nullptr)
898           Обновляет Status операцией += с FString::Printf(TEXT("{lightgrey}%s\n"), *LookAtSubsystem->DebugGetRequestsString(Entity))
903     Если (!Status.IsEmpty())
905       Обновляет BasePos операцией += с FVector(0,0,50)
906       Объявляет — constexpr FVector::FReal ViewWeight = 0.6f;
907       Объявляет — const FVector::FReal ViewScale = 1. - (ViewDot / MinViewDirDot);
908       Вызывает NearEntityDescriptions.Emplace(static_cast<float>(DistanceToEntitySq * ((1. - ViewWeight) + ViewScale * ViewWeight)), BasePos, Status)
```

<a id="sym-29292"></a>

## FGameplayDebuggerCategory_Mass::CollectData::__anon5bab7c912402

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 923 · function

```
FGameplayDebuggerCategory_Mass::CollectData::__anon5bab7c912402(const FMassExecutionContext& Context)
```

Лямбда AST · строки 923–967

```
922 Захват лямбды — [this, ViewLocation, ViewDirection]
924 Объявляет — const int32 NumEntities = Context.GetNumEntities();
925 Объявляет — const TConstArrayView<FTransformFragment> TransformList = Context.GetFragmentView<FTransformFragment>();
926 Объявляет — const TConstArrayView<FMassAvoidanceColliderFragment> CollidersList = Context.GetFragmentView<FMassAvoidanceColliderFragment>();
927 Объявляет — const TConstArrayView<FAgentRadiusFragment> RadiiList = Context.GetFragmentView<FAgentRadiusFragment>();
929 Объявляет — const bool bHasCollider = (CollidersList.Num() > 0);
931 Цикл — for (int32 EntityIndex = 0; EntityIndex < NumEntities; ++EntityIndex)
933   Объявляет — const FTransformFragment& Transform = TransformList[EntityIndex];
934   Объявляет — const FVector EntityLocation = Transform.GetTransform().GetLocation();
935   Объявляет — const FVector EntityForward = Transform.GetTransform().GetRotation().GetForwardVector();
937   Объявляет — FVector BasePos = EntityLocation + FVector(0.0f ,0.0f ,25.0f );
940   Если (!IsLocationInViewCone(ViewLocation, ViewDirection, EntityLocation))
942     Переходит к следующей итерации — continue;
946   Если (bHasCollider)
948     Объявляет — const FMassAvoidanceColliderFragment& Collider = CollidersList[EntityIndex];
949     Если (Collider.Type == EMassColliderType::Circle)
951       Вызывает AddShape(FGameplayDebuggerShape::MakeCircle(BasePos, FVector::UpVector, Collider.GetCircleCollider().Radius, FColor::Blue))
953     Иначе
953       Если (Collider.Type == EMassColliderType::Pill)
955         Объявляет — const FMassPillCollider& Pill = Collider.GetPillCollider();
956         Вызывает AddShape(FGameplayDebuggerShape::MakeCircle(BasePos + Pill.HalfLength * EntityForward, FVector::UpVector, Pill.Radius, FColor::Blue))
957         Вызывает AddShape(FGameplayDebuggerShape::MakeCircle(BasePos - Pill.HalfLength * EntityForward, FVector::UpVector, Pill.Radius, FColor::Blue))
960   Иначе
963     Объявляет — const FAgentRadiusFragment& RadiusFragment = RadiiList[EntityIndex];
964     Вызывает AddShape(FGameplayDebuggerShape::MakeCircle(BasePos + FVector(0,0,2), FVector::UpVector, RadiusFragment.Radius, FColor::Orange))
```

<a id="sym-29293"></a>

## FGameplayDebuggerCategory_Mass::CollectData::__anon5bab7c912502

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 971 · function

```
FGameplayDebuggerCategory_Mass::CollectData::__anon5bab7c912502(const FEntityDescription& LHS, const FEntityDescription& RHS)
```

Лямбда AST · строки 971–971

```
971 Захват лямбды — []
971 Возвращает LHS.Score < RHS.Score
```

<a id="sym-29294"></a>

## FGameplayDebuggerCategory_Mass::DrawData

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 990 · function

```
void FGameplayDebuggerCategory_Mass::DrawData(APlayerController * OwnerPC,FGameplayDebuggerCanvasContext & CanvasContext)
```

AST · строки 990–1103

```
992 Вызывает CanvasContext.Printf(TEXT("\n[{yellow}%s{white}] %s Archetypes"), *GetInputHandlerDescription(0), bShowArchetypes ? TEXT("Hide") : TEXT("Show"))
993 Вызывает CanvasContext.Printf(TEXT("[{yellow}%s{white}] %s Shapes"), *GetInputHandlerDescription(1), bShowShapes ? TEXT("Hide") : TEXT("Show"))
994 Вызывает CanvasContext.Printf(TEXT("[{yellow}%s{white}] %s Agent Fragments"), *GetInputHandlerDescription(2), bShowAgentFragments ? TEXT("Hide") : TEXT("Show"))
995 Если (bShowAgentFragments)
997   Вызывает CanvasContext.Printf(TEXT("[{yellow}%s{white}] %s Entity Details"), *GetInputHandlerDescription(4), bShowEntityDetails ? TEXT("Hide") : TEXT("Show"))
999 Иначе
1001   Вызывает CanvasContext.Printf(TEXT("{grey}[%s] Entity Details [enable Agent Fragments]{white}"), *GetInputHandlerDescription(4))
1003 Вызывает CanvasContext.Printf(TEXT("[{yellow}%s{white}] Pick Entity"), *GetInputHandlerDescription(3))
1004 Вызывает CanvasContext.Printf(TEXT("[{yellow}%s{white}] Toggle Picked Actor as Viewer"), *GetInputHandlerDescription(TogglePickedActorAsViewerInputIndex))
1005 Вызывает CanvasContext.Printf(TEXT("[{yellow}%s{white}] %s LOD Viewers"), *GetInputHandlerDescription(ToggleDrawViewersInputIndex), bShowViewers ? TEXT("Hide") : TEXT("Show"))
1006 Вызывает CanvasContext.Printf(TEXT("[{yellow}%s{white}] Reset Actor LOD Viewers"), *GetInputHandlerDescription(ClearViewersInputIndex))
1007 Вызывает CanvasContext.Printf(TEXT("[{yellow}%s{white}] %s Entity Overview"), *GetInputHandlerDescription(5), bShowNearEntityOverview ? TEXT("Hide") : TEXT("Show"))
1008 Вызывает CanvasContext.Printf(TEXT("[{yellow}%s{white}] %s Entity Avoidance"), *GetInputHandlerDescription(6), bShowNearEntityAvoidance ? TEXT("Hide") : TEXT("Show"))
1009 Вызывает CanvasContext.Printf(TEXT("[{yellow}%s{white}] %s Entity Path"), *GetInputHandlerDescription(7), bShowNearEntityPath ? TEXT("Hide") : TEXT("Show"))
1010 Вызывает CanvasContext.Printf(TEXT("[{yellow}%s{white}] %s Entity LookAt"), *GetInputHandlerDescription(8), bShowEntityLookAt ? TEXT("Hide") : TEXT("Show"))
1012 Выбор ветви — switch (EntityDescriptionVerbosity)
1014   Ветка EEntityDescriptionVerbosity::Hidden
1014     Вызывает CanvasContext.Printf(TEXT("[{yellow}%s{white}] Cycle Description Verbosity (none)"), *GetInputHandlerDescription(9))
1014     Выходит из ближайшего цикла или switch — break;
1015   Ветка EEntityDescriptionVerbosity::Minimal
1015     Вызывает CanvasContext.Printf(TEXT("[{yellow}%s{white}] Cycle Description Verbosity (minimal)"), *GetInputHandlerDescription(9))
1015     Выходит из ближайшего цикла или switch — break;
1016   Ветка EEntityDescriptionVerbosity::Full
1016     Операция — [[fallthrough]];
1017   Ветка EEntityDescriptionVerbosity::Max
1017     Вызывает CanvasContext.Printf(TEXT("[{yellow}%s{white}] Cycle Description Verbosity (full)"), *GetInputHandlerDescription(9))
1017     Выходит из ближайшего цикла или switch — break;
1020 Если (IsCategoryLocal() && !IsCategoryAuth())
1023   Вызывает CanvasContext.Printf(TEXT("[{yellow}%s{white}] Toggle Local/Remote debugging"), *GetInputHandlerDescription(ToggleDebugLocalEntityManagerInputIndex))
1026 Операция — struct FEntityLayoutRect { FVector2D Min = FVector2D::ZeroVector; FVector2D Max = FVector2D::ZeroVector; int32 Index = INDEX_NONE; float Alpha = 1.0f; }
1034 Объявляет — TArray<FEntityLayoutRect> Layout;
1037 Объявляет — constexpr int32 MaxDesc = 20;
1038 Объявляет — const int32 NumDescs = FMath::Min(NearEntityDescriptions.Num(), MaxDesc);
1041 Цикл — for (int32 Index = 0; Index < NumDescs; Index++)
1043   Объявляет — const FEntityDescription& Desc = NearEntityDescriptions[Index];
1044   Если (Desc.Description.Len() && CanvasContext.IsLocationVisible(Desc.Location))
1046     Объявляет — float SizeX = 0, SizeY = 0;
1047     Объявляет — const FVector2D ScreenLocation = CanvasContext.ProjectLocation(Desc.Location);
1048     Вызывает CanvasContext.MeasureString(Desc.Description, SizeX, SizeY)
1050     Объявляет — FEntityLayoutRect Rect;
1051     Записывает в Rect.Min значение ScreenLocation + FVector2D(0, -SizeY * 0.5f)
1052     Записывает в Rect.Max значение Rect.Min + FVector2D(SizeX, SizeY)
1053     Записывает в Rect.Index значение Index
1054     Записывает в Rect.Alpha значение 0.0f
1057     Объявляет — const FVector::FReal Area = FMath::Max(0.0, Rect.Max.X - Rect.Min.X) * FMath::Max(0.0, Rect.Max.Y - Rect.Min.Y);
1058     Объявляет — const FVector::FReal InvArea = Area > KINDA_SMALL_NUMBER ? 1.0 / Area : 0.0;
1059     Объявляет — FVector::FReal Coverage = 0.0;
1061     Перебор — for (const FEntityLayoutRect& Other : Layout)
1064       Объявляет — const FVector::FReal MinX = FMath::Max(Rect.Min.X, Other.Min.X);
1065       Объявляет — const FVector::FReal MinY = FMath::Max(Rect.Min.Y, Other.Min.Y);
1066       Объявляет — const FVector::FReal MaxX = FMath::Min(Rect.Max.X, Other.Max.X);
1067       Объявляет — const FVector::FReal MaxY = FMath::Min(Rect.Max.Y, Other.Max.Y);
1070       Объявляет — const FVector::FReal IntersectingArea = FMath::Max(0.0, MaxX - MinX) * FMath::Max(0.0, MaxY - MinY);
1071       Обновляет Coverage операцией += с (IntersectingArea * InvArea) * Other.Alpha
1074     Записывает в Rect.Alpha значение FloatCastChecked<float>(FMath::Square(1.0 - FMath::Min(Coverage, 1.0)), UE::LWC::DefaultFloatPrecision)
1076     Если (Rect.Alpha > KINDA_SMALL_NUMBER)
1078       Вызывает Layout.Add(Rect)
1084 Объявляет — const FVector2D Padding(5, 5);
1085 Цикл — for (int32 Index = Layout.Num() - 1; Index >= 0; Index--)
1087   Объявляет — const FEntityLayoutRect& Rect = Layout[Index];
1088   Объявляет — const FEntityDescription& Desc = NearEntityDescriptions[Rect.Index];
1090   Объявляет — const FVector2D BackgroundPosition(Rect.Min - Padding);
1091   Объявляет — FCanvasTileItem Background(Rect.Min - Padding, Rect.Max - Rect.Min + Padding * 2.0f, FLinearColor(0.0f, 0.0f, 0.0f, 0.35f * Rect.Alpha));
1092   Записывает в Background.BlendMode значение SE_BLEND_TranslucentAlphaOnly
1093   Вызывает CanvasContext.DrawItem(Background , FloatCastChecked<float>(BackgroundPosition.X, UE::LWC::DefaultFloatPrecision) , FloatCastChecked<float>(BackgroundPosition.Y, UE::LWC::DefaultFloatPrecision))
1097   Вызывает CanvasContext.PrintAt(FloatCastChecked<float>(Rect.Min.X, UE::LWC::DefaultFloatPrecision) , FloatCastChecked<float>(Rect.Min.Y, UE::LWC::DefaultFloatPrecision) , FColor::White, Rect.Alpha, Desc.Description)
1102 Вызывает FGameplayDebuggerCategory::DrawData(OwnerPC, CanvasContext)
```

<a id="sym-29295"></a>

## FGameplayDebuggerCategory_Mass::OnToggleDebugLocalEntityManager

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 1105 · function

```
void FGameplayDebuggerCategory_Mass::OnToggleDebugLocalEntityManager()
```

AST · строки 1105–1128

```
1109 Если (IsCategoryAuth())
1111   Завершает вызов без значения
1114 Вызывает ResetReplicatedData()
1115 Записывает в bDebugLocalEntityManager значение !bDebugLocalEntityManager
1116 Записывает в bAllowLocalDataCollection значение bDebugLocalEntityManager
1118 Объявляет — const EGameplayDebuggerInputMode NewInputMode = bDebugLocalEntityManager ? EGameplayDebuggerInputMode::Local : EGameplayDebuggerInputMode::Replicated;
1119 Цикл — for (int32 HandlerIndex = 0; HandlerIndex < GetNumInputHandlers(); ++HandlerIndex)
1121   Если (HandlerIndex != ToggleDebugLocalEntityManagerInputIndex)
1123     Записывает в GetInputHandler(HandlerIndex).Mode значение NewInputMode
1127 Вызывает CachedEntity.Reset()
```

<a id="sym-29296"></a>

## FGameplayDebuggerCategory_Mass::OnIncreaseSearchRange

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 1130 · function

```
void FGameplayDebuggerCategory_Mass::OnIncreaseSearchRange()
```

AST · строки 1130–1133

```
1132 Записывает в SearchRange значение FMath::Clamp(SearchRange * SearchRangeChangeScale, MinSearchRange, MaxSearchRange)
```

<a id="sym-29297"></a>

## FGameplayDebuggerCategory_Mass::OnDecreaseSearchRange

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 1135 · function

```
void FGameplayDebuggerCategory_Mass::OnDecreaseSearchRange()
```

AST · строки 1135–1138

```
1137 Записывает в SearchRange значение FMath::Clamp(SearchRange / SearchRangeChangeScale, MinSearchRange, MaxSearchRange)
```

<a id="sym-29298"></a>

## FGameplayDebuggerCategory_Mass::OnTogglePickedActorAsViewer

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 1140 · function

```
void FGameplayDebuggerCategory_Mass::OnTogglePickedActorAsViewer()
```

AST · строки 1140–1158

```
1142 Если (AActor* DebugActor = CachedDebugActor.Get())
1144   Объявляет — UWorld* World = GetWorldFromReplicator();
1145   Если (UMassLODSubsystem* LODSubsystem = World->GetSubsystem<UMassLODSubsystem>())
1147     Объявляет — FMassViewerHandle ViewerHandle = LODSubsystem->GetViewerHandleFromActor(*DebugActor);
1148     Если (ViewerHandle.IsValid() == false)
1150       Вызывает LODSubsystem->RegisterActorViewer(*DebugActor)
1152     Иначе
1154       Вызывает LODSubsystem->UnregisterActorViewer(*DebugActor)
```

<a id="sym-29299"></a>

## FGameplayDebuggerCategory_Mass::OnClearActorViewers

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 1160 · function

```
void FGameplayDebuggerCategory_Mass::OnClearActorViewers()
```

AST · строки 1160–1167

```
1162 Объявляет — UWorld* World = GetWorldFromReplicator();
1163 Если (UMassLODSubsystem* LODSubsystem = World->GetSubsystem<UMassLODSubsystem>())
1165   Вызывает LODSubsystem->DebugUnregisterActorViewer()
```

<a id="sym-29300"></a>

## FGameplayDebuggerCategory_Mass::PickEntity

Plugins/AI/MassAI/Source/MassAIDebug/Private/GameplayDebuggerCategory_Mass.cpp, строка 1172 · function

```
void FGameplayDebuggerCategory_Mass::PickEntity(const APlayerController & OwnerPC,const UWorld & World,FMassEntityManager & EntityManager,const bool bLimitAngle)
```

AST · строки 1172–1179

```
1174 Объявляет — FVector ViewLocation = FVector::ZeroVector;
1175 Объявляет — FVector ViewDirection = FVector::ForwardVector;
1176 Вызывает ensureMsgf(GetViewPoint(&OwnerPC, ViewLocation, ViewDirection), TEXT("GetViewPoint is expected to always succeed when passing a valid controller."))
1178 Вызывает PickEntity(ViewLocation, ViewDirection, World, EntityManager, bLimitAngle)
```

<a id="sym-29301"></a>

## FMassAIDebug::StartupModule

Plugins/AI/MassAI/Source/MassAIDebug/Private/MassAIDebugModule.cpp, строка 15 · prototype

```
void FMassAIDebug::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-29302"></a>

## FMassAIDebug::ShutdownModule

Plugins/AI/MassAI/Source/MassAIDebug/Private/MassAIDebugModule.cpp, строка 16 · prototype

```
void FMassAIDebug::ShutdownModule()
```

[Разбор связанной реализации](symbols-0030.md#sym-29304)

<a id="sym-29303"></a>

## IMPLEMENT_MODULE

Plugins/AI/MassAI/Source/MassAIDebug/Private/MassAIDebugModule.cpp, строка 19 · function

```
IMPLEMENT_MODULE(FMassAIDebug,MassAIDebug)
```

Границы Ctags · строки 19–28

```
23 Ветка препроцессора — #if WITH_GAMEPLAY_DEBUGGER && WITH_MASSGAMEPLAY_DEBUG
24   Объявляет — IGameplayDebugger& GameplayDebuggerModule = IGameplayDebugger::Get();
25   Вызывает GameplayDebuggerModule.RegisterCategory("Mass", IGameplayDebugger::FOnGetCategory::CreateStatic(&FGameplayDebuggerCategory_Mass::MakeInstance), EGameplayDebuggerCategoryState::EnabledInGameAndSimulate)
26   Вызывает GameplayDebuggerModule.NotifyCategoriesChanged()
```

<a id="sym-29304"></a>

## FMassAIDebug::ShutdownModule

Plugins/AI/MassAI/Source/MassAIDebug/Private/MassAIDebugModule.cpp, строка 30 · function

```
void FMassAIDebug::ShutdownModule()
```

AST · строки 30–40

```
32 Ветка препроцессора — #if WITH_GAMEPLAY_DEBUGGER && WITH_MASSGAMEPLAY_DEBUG
33   Если (IGameplayDebugger::IsAvailable())
35     Объявляет — IGameplayDebugger& GameplayDebuggerModule = IGameplayDebugger::Get();
36     Вызывает GameplayDebuggerModule.UnregisterCategory("Mass")
37     Вызывает GameplayDebuggerModule.NotifyCategoriesChanged()
```

<a id="sym-29305"></a>

## UMassDebugStateTreeProcessor::UMassDebugStateTreeProcessor

Plugins/AI/MassAI/Source/MassAIDebug/Private/MassDebugStateTreeProcessor.cpp, строка 19 · function

```
UMassDebugStateTreeProcessor::UMassDebugStateTreeProcessor()
```

AST · строки 19–27

```
20 Инициализирует — : EntityQuery(*this)
22 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::Behavior
23 Вызывает ExecutionOrder.ExecuteAfter.Add(TEXT("MassStateTreeProcessor"))
26 Записывает в bRequiresGameThreadExecution значение true
```

<a id="sym-29306"></a>

## UMassDebugStateTreeProcessor::ConfigureQueries

Plugins/AI/MassAI/Source/MassAIDebug/Private/MassDebugStateTreeProcessor.cpp, строка 29 · function

```
void UMassDebugStateTreeProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 29–34

```
31 Вызывает EntityQuery.AddRequirement<FMassStateTreeInstanceFragment>(EMassFragmentAccess::ReadOnly)
32 Вызывает EntityQuery.AddConstSharedRequirement<FMassStateTreeSharedFragment>()
33 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
```

<a id="sym-29307"></a>

## UMassDebugStateTreeProcessor::Execute

Plugins/AI/MassAI/Source/MassAIDebug/Private/MassDebugStateTreeProcessor.cpp, строка 36 · function

```
void UMassDebugStateTreeProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 36–122

```
38 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
39   Объявляет — UWorld* World = GetWorld();
40   Если (World == nullptr)
42     Завершает вызов без значения
45   Объявляет — UMassDebuggerSubsystem* Debugger = World->GetSubsystem<UMassDebuggerSubsystem>();
46   Если (Debugger == nullptr)
48     Завершает вызов без значения
51   Объявляет — UMassStateTreeSubsystem* MassStateTreeSubsystem = World->GetSubsystem<UMassStateTreeSubsystem>();
52   Если (MassStateTreeSubsystem == nullptr)
54     Завершает вызов без значения
57   Если (!Debugger->GetSelectedEntity().IsSet() && !UE::Mass::Debug::HasDebugEntities())
59     Завершает вызов без значения
62   Вызывает QUICK_SCOPE_CYCLE_COUNTER(UMassDebugStateTreeProcessor_Run)
63   Вызывает EntityQuery.ForEachEntityChunk(Context, [this, Debugger, MassStateTreeSubsystem](FMassExecutionContext& Context) { const FMassEntityHandle SelectedEntity = Debugger->GetSelectedEntity(); const TConstArrayView<FMassStateTreeInstanceFragment> StateTreeInstanceList = Context.GetFragmentView<FMassStateTreeInstanceFragment>(); const FMassStateTreeSharedFragment& SharedStateTree = Context.GetConstSharedFragment<FMassStateTreeSharedFragment>(); const TConstArrayView<FTransformFragment> TransformList = Context.GetFragmentView<FTransformFragment>(); const UStateTree* StateTree = SharedStateTree.StateTree; // Not reporting error since this processor is a debug tool if (StateTree == nullptr) { return; } for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { const FMassEntityHandle Entity = Context.GetEntity(EntityIt); if (Entity != SelectedEntity && !UE::Mass::Debug::IsDebuggingEntity(Entity)) { continue; } const FMassStateTreeInstanceFragment& StateTreeInstance = StateTreeInstanceList[EntityIt]; FStateTreeInstanceData* InstanceData = MassStateTreeSubsystem->GetInstanceData(StateTreeInstance.InstanceHandle); if (InstanceData == nullptr) { continue; } if (Entity == SelectedEntity) { FStateTreeReadOnlyExecutionContext StateTreeContext(MassStateTreeSubsystem, StateTree, *InstanceData); #if WITH_GAMEPLAY_DEBUGGER Debugger->AppendSelectedEntityInfo(StateTreeContext.GetDebugInfoString()); #endif // WITH_GAMEPLAY_DEBUGGER } FColor EntityColor = FColor::White; const bool bDisplayDebug = UE::Mass::Debug::IsDebuggingEntity(Entity, &EntityColor); if (bDisplayDebug) { const FTransformFragment& Transform = TransformList[EntityIt]; const FVector ZOffset(0,0,50); const FVector Position = Transform.GetTransform().GetLocation() + ZOffset; FStateTreeReadOnlyExecutionContext StateTreeContext(MassStateTreeSubsystem, StateTree, *InstanceData); // State UE_VLOG_SEGMENT_THICK(this, LogStateTree, Log, Position, Position + FVector(0,0,50), EntityColor, /*Thickness*/ 2, TEXT("%s %s"), *Entity.DebugGetDescription(), *StateTreeContext.GetActiveStateName()); } } })
```

<a id="sym-29308"></a>

## UMassDebugStateTreeProcessor::Execute::__anon54d24fb70102

Plugins/AI/MassAI/Source/MassAIDebug/Private/MassDebugStateTreeProcessor.cpp, строка 64 · function

```
UMassDebugStateTreeProcessor::Execute::__anon54d24fb70102(FMassExecutionContext& Context)
```

Лямбда AST · строки 64–120

```
63 Захват лямбды — [this, Debugger, MassStateTreeSubsystem]
65 Объявляет — const FMassEntityHandle SelectedEntity = Debugger->GetSelectedEntity();
66 Объявляет — const TConstArrayView<FMassStateTreeInstanceFragment> StateTreeInstanceList = Context.GetFragmentView<FMassStateTreeInstanceFragment>();
67 Объявляет — const FMassStateTreeSharedFragment& SharedStateTree = Context.GetConstSharedFragment<FMassStateTreeSharedFragment>();
68 Объявляет — const TConstArrayView<FTransformFragment> TransformList = Context.GetFragmentView<FTransformFragment>();
70 Объявляет — const UStateTree* StateTree = SharedStateTree.StateTree;
73 Если (StateTree == nullptr)
75   Завершает вызов без значения
78 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
80   Объявляет — const FMassEntityHandle Entity = Context.GetEntity(EntityIt);
82   Если (Entity != SelectedEntity && !UE::Mass::Debug::IsDebuggingEntity(Entity))
84     Переходит к следующей итерации — continue;
87   Объявляет — const FMassStateTreeInstanceFragment& StateTreeInstance = StateTreeInstanceList[EntityIt];
89   Объявляет — FStateTreeInstanceData* InstanceData = MassStateTreeSubsystem->GetInstanceData(StateTreeInstance.InstanceHandle);
90   Если (InstanceData == nullptr)
92     Переходит к следующей итерации — continue;
95   Если (Entity == SelectedEntity)
97     Объявляет — FStateTreeReadOnlyExecutionContext StateTreeContext(MassStateTreeSubsystem, StateTree, *InstanceData);
99     Ветка препроцессора — #if WITH_GAMEPLAY_DEBUGGER
100       Вызывает Debugger->AppendSelectedEntityInfo(StateTreeContext.GetDebugInfoString())
104   Объявляет — FColor EntityColor = FColor::White;
105   Объявляет — const bool bDisplayDebug = UE::Mass::Debug::IsDebuggingEntity(Entity, &EntityColor);
106   Если (bDisplayDebug)
108     Объявляет — const FTransformFragment& Transform = TransformList[EntityIt];
110     Объявляет — const FVector ZOffset(0,0,50);
111     Объявляет — const FVector Position = Transform.GetTransform().GetLocation() + ZOffset;
113     Объявляет — FStateTreeReadOnlyExecutionContext StateTreeContext(MassStateTreeSubsystem, StateTree, *InstanceData);
116     Вызывает UE_VLOG_SEGMENT_THICK(this, LogStateTree, Log, Position, Position + FVector(0,0,50), EntityColor, /*Thickness*/ 2, TEXT("%s %s"), *Entity.DebugGetDescription(), *StateTreeContext.GetActiveStateName())
```

<a id="sym-29309"></a>

## FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass

Plugins/AI/MassAI/Source/MassAIDebug/Public/GameplayDebuggerCategory_Mass.h, строка 27 · prototype

```
FGameplayDebuggerCategory_Mass::FGameplayDebuggerCategory_Mass()
```

[Разбор связанной реализации](symbols-0030.md#sym-29249)

<a id="sym-29310"></a>

## FGameplayDebuggerCategory_Mass::~FGameplayDebuggerCategory_Mass

Plugins/AI/MassAI/Source/MassAIDebug/Public/GameplayDebuggerCategory_Mass.h, строка 28 · prototype

```
FGameplayDebuggerCategory_Mass::~FGameplayDebuggerCategory_Mass()
```

[Разбор связанной реализации](symbols-0030.md#sym-29278)

<a id="sym-29311"></a>

## FGameplayDebuggerCategory_Mass::MakeInstance

Plugins/AI/MassAI/Source/MassAIDebug/Public/GameplayDebuggerCategory_Mass.h, строка 30 · prototype

```
TSharedRef<FGameplayDebuggerCategory> FGameplayDebuggerCategory_Mass::MakeInstance()
```

[Разбор связанной реализации](symbols-0030.md#sym-29284)

<a id="sym-29312"></a>

## FGameplayDebuggerCategory_Mass::CollectData

Plugins/AI/MassAI/Source/MassAIDebug/Public/GameplayDebuggerCategory_Mass.h, строка 33 · prototype

```
void FGameplayDebuggerCategory_Mass::CollectData(APlayerController * OwnerPC,AActor * DebugActor)
```

[Разбор связанной реализации](symbols-0030.md#sym-29285)

<a id="sym-29313"></a>

## FGameplayDebuggerCategory_Mass::DrawData

Plugins/AI/MassAI/Source/MassAIDebug/Public/GameplayDebuggerCategory_Mass.h, строка 34 · prototype

```
void FGameplayDebuggerCategory_Mass::DrawData(APlayerController * OwnerPC,FGameplayDebuggerCanvasContext & CanvasContext)
```

[Разбор связанной реализации](symbols-0030.md#sym-29294)

<a id="sym-29314"></a>

## FGameplayDebuggerCategory_Mass::SetCachedEntity

Plugins/AI/MassAI/Source/MassAIDebug/Public/GameplayDebuggerCategory_Mass.h, строка 36 · prototype

```
void FGameplayDebuggerCategory_Mass::SetCachedEntity(const FMassEntityHandle Entity,const FMassEntityManager & EntityManager)
```

[Разбор связанной реализации](symbols-0030.md#sym-29279)

<a id="sym-29315"></a>

## FGameplayDebuggerCategory_Mass::OnToggleArchetypes

Plugins/AI/MassAI/Source/MassAIDebug/Public/GameplayDebuggerCategory_Mass.h, строка 38 · function

```
void FGameplayDebuggerCategory_Mass::OnToggleArchetypes()
```

AST · строки 38–41

```
40 Записывает в bShowArchetypes значение !bShowArchetypes
```

<a id="sym-29316"></a>

## FGameplayDebuggerCategory_Mass::OnToggleShapes

Plugins/AI/MassAI/Source/MassAIDebug/Public/GameplayDebuggerCategory_Mass.h, строка 43 · function

```
void FGameplayDebuggerCategory_Mass::OnToggleShapes()
```

AST · строки 43–46

```
45 Записывает в bShowShapes значение !bShowShapes
```

<a id="sym-29317"></a>

## FGameplayDebuggerCategory_Mass::OnToggleAgentFragments

Plugins/AI/MassAI/Source/MassAIDebug/Public/GameplayDebuggerCategory_Mass.h, строка 48 · function

```
void FGameplayDebuggerCategory_Mass::OnToggleAgentFragments()
```

AST · строки 48–51

```
50 Записывает в bShowAgentFragments значение !bShowAgentFragments
```

<a id="sym-29318"></a>

## FGameplayDebuggerCategory_Mass::OnPickEntity

Plugins/AI/MassAI/Source/MassAIDebug/Public/GameplayDebuggerCategory_Mass.h, строка 53 · function

```
void FGameplayDebuggerCategory_Mass::OnPickEntity()
```

Выполняет присваивание bPickEntity из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–56

```
55 Записывает в bPickEntity значение true
```

<a id="sym-29319"></a>

## FGameplayDebuggerCategory_Mass::OnToggleEntityDetails

Plugins/AI/MassAI/Source/MassAIDebug/Public/GameplayDebuggerCategory_Mass.h, строка 58 · function

```
void FGameplayDebuggerCategory_Mass::OnToggleEntityDetails()
```

AST · строки 58–61

```
60 Записывает в bShowEntityDetails значение !bShowEntityDetails
```

<a id="sym-29320"></a>

## FGameplayDebuggerCategory_Mass::OnToggleNearEntityOverview

Plugins/AI/MassAI/Source/MassAIDebug/Public/GameplayDebuggerCategory_Mass.h, строка 63 · function

```
void FGameplayDebuggerCategory_Mass::OnToggleNearEntityOverview()
```

AST · строки 63–66

```
65 Записывает в bShowNearEntityOverview значение !bShowNearEntityOverview
```

<a id="sym-29321"></a>

## FGameplayDebuggerCategory_Mass::OnToggleNearEntityAvoidance

Plugins/AI/MassAI/Source/MassAIDebug/Public/GameplayDebuggerCategory_Mass.h, строка 68 · function

```
void FGameplayDebuggerCategory_Mass::OnToggleNearEntityAvoidance()
```

AST · строки 68–71

```
70 Записывает в bShowNearEntityAvoidance значение !bShowNearEntityAvoidance
```

<a id="sym-29322"></a>

## FGameplayDebuggerCategory_Mass::OnToggleNearEntityPath

Plugins/AI/MassAI/Source/MassAIDebug/Public/GameplayDebuggerCategory_Mass.h, строка 72 · function

```
void FGameplayDebuggerCategory_Mass::OnToggleNearEntityPath()
```

AST · строки 72–75

```
74 Записывает в bShowNearEntityPath значение !bShowNearEntityPath
```

<a id="sym-29323"></a>

## FGameplayDebuggerCategory_Mass::OnToggleEntityLookAt

Plugins/AI/MassAI/Source/MassAIDebug/Public/GameplayDebuggerCategory_Mass.h, строка 77 · function

```
void FGameplayDebuggerCategory_Mass::OnToggleEntityLookAt()
```

AST · строки 77–80

```
79 Записывает в bShowEntityLookAt значение !bShowEntityLookAt
```

<a id="sym-29324"></a>

## FGameplayDebuggerCategory_Mass::OnCycleEntityDescription

Plugins/AI/MassAI/Source/MassAIDebug/Public/GameplayDebuggerCategory_Mass.h, строка 82 · function

```
void FGameplayDebuggerCategory_Mass::OnCycleEntityDescription()
```

AST · строки 82–86

```
84 Записывает в EntityDescriptionVerbosity значение static_cast<EEntityDescriptionVerbosity>( (static_cast<uint8>(EntityDescriptionVerbosity) + 1) % static_cast<uint8>(EEntityDescriptionVerbosity::Max))
```

<a id="sym-29325"></a>

## FGameplayDebuggerCategory_Mass::OnToggleDebugLocalEntityManager

Plugins/AI/MassAI/Source/MassAIDebug/Public/GameplayDebuggerCategory_Mass.h, строка 88 · prototype

```
void FGameplayDebuggerCategory_Mass::OnToggleDebugLocalEntityManager()
```

[Разбор связанной реализации](symbols-0030.md#sym-29295)

<a id="sym-29326"></a>

## FGameplayDebuggerCategory_Mass::OnIncreaseSearchRange

Plugins/AI/MassAI/Source/MassAIDebug/Public/GameplayDebuggerCategory_Mass.h, строка 89 · prototype

```
void FGameplayDebuggerCategory_Mass::OnIncreaseSearchRange()
```

[Разбор связанной реализации](symbols-0030.md#sym-29296)

<a id="sym-29327"></a>

## FGameplayDebuggerCategory_Mass::OnDecreaseSearchRange

Plugins/AI/MassAI/Source/MassAIDebug/Public/GameplayDebuggerCategory_Mass.h, строка 90 · prototype

```
void FGameplayDebuggerCategory_Mass::OnDecreaseSearchRange()
```

[Разбор связанной реализации](symbols-0030.md#sym-29297)

<a id="sym-29328"></a>

## FGameplayDebuggerCategory_Mass::OnTogglePickedActorAsViewer

Plugins/AI/MassAI/Source/MassAIDebug/Public/GameplayDebuggerCategory_Mass.h, строка 91 · prototype

```
void FGameplayDebuggerCategory_Mass::OnTogglePickedActorAsViewer()
```

[Разбор связанной реализации](symbols-0030.md#sym-29298)

<a id="sym-29329"></a>

## FGameplayDebuggerCategory_Mass::OnToggleDrawViewers

Plugins/AI/MassAI/Source/MassAIDebug/Public/GameplayDebuggerCategory_Mass.h, строка 92 · function

```
void FGameplayDebuggerCategory_Mass::OnToggleDrawViewers()
```

AST · строки 92–95

```
94 Записывает в bShowViewers значение !bShowViewers
```

<a id="sym-29330"></a>

## FGameplayDebuggerCategory_Mass::OnClearActorViewers

Plugins/AI/MassAI/Source/MassAIDebug/Public/GameplayDebuggerCategory_Mass.h, строка 97 · prototype

```
void FGameplayDebuggerCategory_Mass::OnClearActorViewers()
```

[Разбор связанной реализации](symbols-0030.md#sym-29299)

<a id="sym-29331"></a>

## FGameplayDebuggerCategory_Mass::PickEntity

Plugins/AI/MassAI/Source/MassAIDebug/Public/GameplayDebuggerCategory_Mass.h, строка 99 · prototype

```
void FGameplayDebuggerCategory_Mass::PickEntity(const FVector & ViewLocation,const FVector & ViewDirection,const UWorld & World,FMassEntityManager & EntityManager,const bool bLimitAngle=true)
```

[Разбор связанной реализации](symbols-0030.md#sym-29282)

<a id="sym-29332"></a>

## FGameplayDebuggerCategory_Mass::PickEntity

Plugins/AI/MassAI/Source/MassAIDebug/Public/GameplayDebuggerCategory_Mass.h, строка 102 · prototype

```
void FGameplayDebuggerCategory_Mass::PickEntity(const APlayerController & OwnerPC,const UWorld & World,FMassEntityManager & EntityManager,const bool bLimitAngle=true)
```

[Разбор связанной реализации](symbols-0030.md#sym-29300)

<a id="sym-29333"></a>

## FGameplayDebuggerCategory_Mass::OnEntitySelected

Plugins/AI/MassAI/Source/MassAIDebug/Public/GameplayDebuggerCategory_Mass.h, строка 104 · prototype

```
void FGameplayDebuggerCategory_Mass::OnEntitySelected(const FMassEntityManager & EntityManager,const FMassEntityHandle EntityHandle)
```

[Разбор связанной реализации](symbols-0030.md#sym-29280)

<a id="sym-29334"></a>

## FGameplayDebuggerCategory_Mass::ClearCachedEntity

Plugins/AI/MassAI/Source/MassAIDebug/Public/GameplayDebuggerCategory_Mass.h, строка 105 · prototype

```
void FGameplayDebuggerCategory_Mass::ClearCachedEntity()
```

[Разбор связанной реализации](symbols-0030.md#sym-29281)

<a id="sym-29335"></a>

## FGameplayDebuggerCategory_Mass::FEntityDescription::FEntityDescription

Plugins/AI/MassAI/Source/MassAIDebug/Public/GameplayDebuggerCategory_Mass.h, строка 140 · prototype

```
FGameplayDebuggerCategory_Mass::FEntityDescription::FEntityDescription()
```

Явное объявление · строки 140–140

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-29336"></a>

## FGameplayDebuggerCategory_Mass::FEntityDescription::FEntityDescription

Plugins/AI/MassAI/Source/MassAIDebug/Public/GameplayDebuggerCategory_Mass.h, строка 141 · function

```
FGameplayDebuggerCategory_Mass::FEntityDescription::FEntityDescription(const float InScore,const FVector & InLocation,const FString & InDescription)
```

AST · строки 141–141

```
141 Инициализирует — : Score(InScore), Location(InLocation), Description(InDescription)
141 Пустое тело функции.
```

<a id="sym-29337"></a>

## FGameplayDebuggerCategory_Mass::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/AI/MassAI/Source/MassAIDebug/Public/GameplayDebuggerCategory_Mass.h, строка 150 · prototype

```
FGameplayDebuggerCategory_Mass::DECLARE_MULTICAST_DELEGATE_OneParam(FOnConsoleCommandBroadcastDelegate,UWorld *)
```

Явное объявление · строки 150–150

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConsoleCommandBroadcastDelegate,UWorld *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-29338"></a>

## IMassAIDebugModule::Get

Plugins/AI/MassAI/Source/MassAIDebug/Public/IMassAIDebugModule.h, строка 25 · function

```
IMassAIDebugModule & IMassAIDebugModule::Get()
```

Границы Ctags · строки 25–28

```
27 Возвращает FModuleManager::LoadModuleChecked<IMassAIDebugModule>( "MassAIDebug" )
```

<a id="sym-29339"></a>

## IMassAIDebugModule::IsAvailable

Plugins/AI/MassAI/Source/MassAIDebug/Public/IMassAIDebugModule.h, строка 35 · function

```
bool IMassAIDebugModule::IsAvailable()
```

AST · строки 35–38

```
37 Возвращает FModuleManager::Get().IsModuleLoaded( "MassAIDebug" )
```

<a id="sym-29340"></a>

## UMassDebugStateTreeProcessor::UMassDebugStateTreeProcessor

Plugins/AI/MassAI/Source/MassAIDebug/Public/MassDebugStateTreeProcessor.h, строка 21 · prototype

```
UE_API UMassDebugStateTreeProcessor::UMassDebugStateTreeProcessor()
```

[Разбор связанной реализации](symbols-0030.md#sym-29305)

<a id="sym-29341"></a>

## UMassDebugStateTreeProcessor::ConfigureQueries

Plugins/AI/MassAI/Source/MassAIDebug/Public/MassDebugStateTreeProcessor.h, строка 23 · prototype

```
UE_API void UMassDebugStateTreeProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0030.md#sym-29306)

<a id="sym-29342"></a>

## UMassDebugStateTreeProcessor::Execute

Plugins/AI/MassAI/Source/MassAIDebug/Public/MassDebugStateTreeProcessor.h, строка 24 · prototype

```
UE_API void UMassDebugStateTreeProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0030.md#sym-29307)

<a id="sym-29343"></a>

## FMassAIReplicationModule::StartupModule

Plugins/AI/MassAI/Source/MassAIReplication/Private/MassAIReplicationModule.cpp, строка 10 · prototype

```
void FMassAIReplicationModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-29344"></a>

## FMassAIReplicationModule::ShutdownModule

Plugins/AI/MassAI/Source/MassAIReplication/Private/MassAIReplicationModule.cpp, строка 11 · prototype

```
void FMassAIReplicationModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0030.md#sym-29346)

<a id="sym-29345"></a>

## IMPLEMENT_MODULE

Plugins/AI/MassAI/Source/MassAIReplication/Private/MassAIReplicationModule.cpp, строка 14 · function

```
IMPLEMENT_MODULE(FMassAIReplicationModule,MassAIReplication)
```

Границы Ctags · строки 14–21

```
19 Пустое тело функции.
```

<a id="sym-29346"></a>

## FMassAIReplicationModule::ShutdownModule

Plugins/AI/MassAI/Source/MassAIReplication/Private/MassAIReplicationModule.cpp, строка 24 · function

```
void FMassAIReplicationModule::ShutdownModule()
```

AST · строки 24–28

```
25 Пустое тело функции.
```

<a id="sym-29347"></a>

## FMassReplicationProcessorPathHandler::AddRequirements

Plugins/AI/MassAI/Source/MassAIReplication/Private/MassReplicationPathHandlers.cpp, строка 15 · function

```
void FMassReplicationProcessorPathHandler::AddRequirements(FMassEntityQuery & InQuery)
```

AST · строки 15–20

```
17 Вызывает InQuery.AddRequirement<FMassZoneGraphPathRequestFragment>(EMassFragmentAccess::ReadWrite)
18 Вызывает InQuery.AddRequirement<FMassMoveTargetFragment>(EMassFragmentAccess::ReadWrite)
19 Вызывает InQuery.AddRequirement<FMassZoneGraphLaneLocationFragment>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-29348"></a>

## FMassReplicationProcessorPathHandler::CacheFragmentViews

Plugins/AI/MassAI/Source/MassAIReplication/Private/MassReplicationPathHandlers.cpp, строка 22 · function

```
void FMassReplicationProcessorPathHandler::CacheFragmentViews(FMassExecutionContext & ExecContext)
```

AST · строки 22–27

```
24 Записывает в PathRequestList значение ExecContext.GetMutableFragmentView<FMassZoneGraphPathRequestFragment>()
25 Записывает в MoveTargetList значение ExecContext.GetMutableFragmentView<FMassMoveTargetFragment>()
26 Записывает в LaneLocationList значение ExecContext.GetMutableFragmentView<FMassZoneGraphLaneLocationFragment>()
```

<a id="sym-29349"></a>

## FMassReplicationProcessorPathHandler::AddEntity

Plugins/AI/MassAI/Source/MassAIReplication/Private/MassReplicationPathHandlers.cpp, строка 29 · function

```
void FMassReplicationProcessorPathHandler::AddEntity(const int32 EntityIdx,FReplicatedAgentPathData & InOutReplicatedPathData) const
```

AST · строки 29–36

```
31 Объявляет — const FMassZoneGraphPathRequestFragment& RequestFragment = PathRequestList[EntityIdx];
32 Объявляет — const FMassMoveTargetFragment& MoveTargetFragment = MoveTargetList[EntityIdx];
33 Объявляет — const FMassZoneGraphLaneLocationFragment& LaneLocationFragment = LaneLocationList[EntityIdx];
35 Записывает в InOutReplicatedPathData значение FReplicatedAgentPathData(RequestFragment, MoveTargetFragment, LaneLocationFragment)
```

<a id="sym-29350"></a>

## FReplicatedAgentPathData::FReplicatedAgentPathData

Plugins/AI/MassAI/Source/MassAIReplication/Private/MassReplicationPathHandlers.cpp, строка 38 · function

```
FReplicatedAgentPathData::FReplicatedAgentPathData(const FMassZoneGraphPathRequestFragment & RequestFragment,const FMassMoveTargetFragment & MoveTargetFragment,const FMassZoneGraphLaneLocationFragment & LaneLocationFragment)
```

AST · строки 38–55

```
43 Записывает в ActionID значение MoveTargetFragment.GetCurrentActionID()
44 Записывает в Action значение MoveTargetFragment.GetCurrentAction()
45 Записывает в ActionServerStartTime значение MoveTargetFragment.GetCurrentActionStartTime()
46 Записывает в DesiredSpeed значение MoveTargetFragment.DesiredSpeed
49 Записывает в LaneHandle значение LaneLocationFragment.LaneHandle
50 Записывает в DistanceAlongLane значение LaneLocationFragment.DistanceAlongLane
51 Записывает в LaneLength значение LaneLocationFragment.LaneLength
54 Записывает в PathRequest значение RequestFragment.PathRequest
```

<a id="sym-29351"></a>

## FReplicatedAgentPathData::InitEntity

Plugins/AI/MassAI/Source/MassAIReplication/Private/MassReplicationPathHandlers.cpp, строка 57 · function

```
void FReplicatedAgentPathData::InitEntity(const UWorld & InWorld,const FMassEntityView & InEntityView,FMassZoneGraphLaneLocationFragment & OutLaneLocation,FMassMoveTargetFragment & OutMoveTarget,FMassZoneGraphPathRequestFragment & OutActionRequest) const
```

AST · строки 57–97

```
63 Объявляет — const FMassEntityHandle Entity = InEntityView.GetEntity();
65 Объявляет — const UZoneGraphSubsystem* ZoneGraphSubsystem = InWorld.GetSubsystem<UZoneGraphSubsystem>();
66 Объявляет — const UMassSimulationSubsystem* SimulationSubsystem = InWorld.GetSubsystem<UMassSimulationSubsystem>();
67 Если (ZoneGraphSubsystem == nullptr || SimulationSubsystem == nullptr)
69   Вызывает UE_CVLOG(ZoneGraphSubsystem == nullptr, &InWorld, LogMassNavigation, Error, TEXT("Entity [%s] no ZoneGraphSubsystem to process request %s"), *Entity.DebugGetDescription(), *PathRequest.ToString())
71   Вызывает UE_CVLOG(SimulationSubsystem == nullptr, &InWorld, LogMassNavigation, Error, TEXT("Entity [%s] no MassSimulationSubsystem to process request %s"), *Entity.DebugGetDescription(), *PathRequest.ToString())
73   Завершает вызов без значения
76 Вызывает UE_VLOG(SimulationSubsystem, LogMassNavigation, Log, TEXT("%s InitEntity"), *Entity.DebugGetDescription())
79 Записывает в OutLaneLocation.LaneHandle значение LaneHandle
80 Записывает в OutLaneLocation.DistanceAlongLane значение DistanceAlongLane
81 Записывает в OutLaneLocation.LaneLength значение LaneLength
84 Объявляет — FZoneGraphLaneLocation LaneLocation;
85 Вызывает ZoneGraphSubsystem->CalculateLocationAlongLane(LaneHandle, DistanceAlongLane, LaneLocation)
86 Записывает в OutMoveTarget.DesiredSpeed значение DesiredSpeed
87 Записывает в OutMoveTarget.Center значение LaneLocation.Position
88 Записывает в OutMoveTarget.Forward значение LaneLocation.Tangent
89 Записывает в OutMoveTarget.DistanceToGoal значение 0.0f
90 Записывает в OutMoveTarget.EntityDistanceToGoal значение FMassMoveTargetFragment::UnsetDistance
91 Записывает в OutMoveTarget.SlackRadius значение 0.0f
94 Записывает в OutActionRequest.PathRequest значение PathRequest
96 Вызывает ApplyToEntity(InWorld, InEntityView)
```

<a id="sym-29352"></a>

## FReplicatedAgentPathData::ApplyToEntity

Plugins/AI/MassAI/Source/MassAIReplication/Private/MassReplicationPathHandlers.cpp, строка 99 · function

```
void FReplicatedAgentPathData::ApplyToEntity(const UWorld & InWorld,const FMassEntityView & InEntityView) const
```

AST · строки 99–156

```
101 Объявляет — const FMassEntityHandle Entity = InEntityView.GetEntity();
102 Объявляет — FMassMoveTargetFragment& MoveTarget = InEntityView.GetFragmentData<FMassMoveTargetFragment>();
103 Если (MoveTarget.GetCurrentActionID() == ActionID)
105   Завершает вызов без значения
108 Объявляет — const UZoneGraphSubsystem* ZoneGraphSubsystem = InWorld.GetSubsystem<UZoneGraphSubsystem>();
109 Объявляет — const UMassSimulationSubsystem* SimulationSubsystem = InWorld.GetSubsystem<UMassSimulationSubsystem>();
110 Если (ZoneGraphSubsystem == nullptr || SimulationSubsystem == nullptr)
112   Вызывает UE_CVLOG(ZoneGraphSubsystem == nullptr, &InWorld, LogMassNavigation, Error, TEXT("Entity [%s] no ZoneGraphSubsystem to process request %s"), *Entity.DebugGetDescription(), *PathRequest.ToString())
114   Вызывает UE_CVLOG(SimulationSubsystem == nullptr, &InWorld, LogMassNavigation, Error, TEXT("Entity [%s] no MassSimulationSubsystem to process request %s"), *Entity.DebugGetDescription(), *PathRequest.ToString())
116   Завершает вызов без значения
119 Вызывает UE_VLOG(SimulationSubsystem, LogMassNavigation, Log, TEXT("Entity [%s] apply replicated data to entity"), *Entity.DebugGetDescription())
121 Объявляет — FMassZoneGraphShortPathFragment& ShortPath = InEntityView.GetFragmentData<FMassZoneGraphShortPathFragment>();
122 Объявляет — FMassZoneGraphCachedLaneFragment& CachedLane = InEntityView.GetFragmentData<FMassZoneGraphCachedLaneFragment>();
123 Объявляет — FMassZoneGraphLaneLocationFragment& LaneLocation = InEntityView.GetFragmentData<FMassZoneGraphLaneLocationFragment>();
124 Объявляет — const FAgentRadiusFragment& AgentRadius = InEntityView.GetFragmentData<FAgentRadiusFragment>();
126 Вызывает MoveTarget.CreateReplicatedAction(Action, ActionID, InWorld.GetTimeSeconds(), ActionServerStartTime)
127 Записывает в MoveTarget.DesiredSpeed значение DesiredSpeed
130 Если (LaneLocation.LaneHandle != LaneHandle)
132   Вызывает UE_VLOG(SimulationSubsystem, LogMassNavigation, Verbose, TEXT("Entity [%s] Force lane location from %s - %.1f to %s - %.1f to build similar path."), *Entity.DebugGetDescription(), *LaneLocation.LaneHandle.ToString(), LaneLocation.DistanceAlongLane, *LaneHandle.ToString(), DistanceAlongLane)
137   Записывает в LaneLocation.LaneHandle значение LaneHandle
138   Записывает в LaneLocation.DistanceAlongLane значение DistanceAlongLane
139   Записывает в LaneLocation.LaneLength значение LaneLength
142 Выбор ветви — switch (Action)
144   Ветка EMassMovementAction::Stand
145     Вызывает UE::MassNavigation::ActivateActionStand(InWorld, SimulationSubsystem, Entity, *ZoneGraphSubsystem, LaneLocation, DesiredSpeed.Get(), MoveTarget, ShortPath, CachedLane)
146     Выходит из ближайшего цикла или switch — break;
147   Ветка EMassMovementAction::Move
148     Вызывает UE::MassNavigation::ActivateActionMove(InWorld, SimulationSubsystem, Entity, *ZoneGraphSubsystem, LaneLocation, PathRequest, AgentRadius.Radius, DesiredSpeed.Get(), MoveTarget, ShortPath, CachedLane)
149     Выходит из ближайшего цикла или switch — break;
150   Ветка EMassMovementAction::Animate
151     Вызывает UE::MassNavigation::ActivateActionAnimate(InWorld, SimulationSubsystem, Entity, MoveTarget)
152     Выходит из ближайшего цикла или switch — break;
153   Ветка default
154     Вызывает ensureMsgf(false, TEXT("Unhandled action type: %s"), *UEnum::GetValueAsString(Action))
```

<a id="sym-29353"></a>

## IMassAIReplicationModule::Get

Plugins/AI/MassAI/Source/MassAIReplication/Public/IMassAIReplicationModule.h, строка 25 · function

```
IMassAIReplicationModule & IMassAIReplicationModule::Get()
```

Границы Ctags · строки 25–28

```
27 Возвращает FModuleManager::LoadModuleChecked<IMassAIReplicationModule>( "MassAIReplication" )
```

<a id="sym-29354"></a>

## IMassAIReplicationModule::IsAvailable

Plugins/AI/MassAI/Source/MassAIReplication/Public/IMassAIReplicationModule.h, строка 35 · function

```
bool IMassAIReplicationModule::IsAvailable()
```

AST · строки 35–38

```
37 Возвращает FModuleManager::Get().IsModuleLoaded( "MassAIReplication" )
```

<a id="sym-29355"></a>

## FReplicatedAgentPathData::FReplicatedAgentPathData

Plugins/AI/MassAI/Source/MassAIReplication/Public/MassReplicationPathHandlers.h, строка 28 · prototype

```
FReplicatedAgentPathData::FReplicatedAgentPathData()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-29356"></a>

## FReplicatedAgentPathData::FReplicatedAgentPathData

Plugins/AI/MassAI/Source/MassAIReplication/Public/MassReplicationPathHandlers.h, строка 29 · prototype

```
UE_API FReplicatedAgentPathData::FReplicatedAgentPathData(const FMassZoneGraphPathRequestFragment & RequestFragment,const FMassMoveTargetFragment & MoveTargetFragment,const FMassZoneGraphLaneLocationFragment & LaneLocationFragment)
```

[Разбор связанной реализации](symbols-0030.md#sym-29350)

<a id="sym-29357"></a>

## FReplicatedAgentPathData::InitEntity

Plugins/AI/MassAI/Source/MassAIReplication/Public/MassReplicationPathHandlers.h, строка 33 · prototype

```
UE_API void FReplicatedAgentPathData::InitEntity(const UWorld & InWorld,const FMassEntityView & InEntityView,FMassZoneGraphLaneLocationFragment & OutLaneLocation,FMassMoveTargetFragment & OutMoveTarget,FMassZoneGraphPathRequestFragment & OutActionRequest) const
```

[Разбор связанной реализации](symbols-0030.md#sym-29351)

<a id="sym-29358"></a>

## FReplicatedAgentPathData::ApplyToEntity

Plugins/AI/MassAI/Source/MassAIReplication/Public/MassReplicationPathHandlers.h, строка 39 · prototype

```
UE_API void FReplicatedAgentPathData::ApplyToEntity(const UWorld & InWorld,const FMassEntityView & InEntityView) const
```

[Разбор связанной реализации](symbols-0030.md#sym-29352)

<a id="sym-29359"></a>

## TMassClientBubblePathHandler::TMassClientBubblePathHandler

Plugins/AI/MassAI/Source/MassAIReplication/Public/MassReplicationPathHandlers.h, строка 81 · function

```
TMassClientBubblePathHandler::TMassClientBubblePathHandler(TClientBubbleHandlerBase<AgentArrayItem> & InOwnerHandler)
```

AST · строки 81–83

```
82 Инициализирует — : OwnerHandler(InOwnerHandler)
83 Пустое тело функции.
```

<a id="sym-29360"></a>

## TMassClientBubblePathHandler::SetBubblePathData

Plugins/AI/MassAI/Source/MassAIReplication/Public/MassReplicationPathHandlers.h, строка 87 · prototype

```
void TMassClientBubblePathHandler::SetBubblePathData(const FMassReplicatedAgentHandle Handle,const FMassZoneGraphPathRequestFragment & PathRequest,const FMassMoveTargetFragment & MoveTargetFragment,const FMassZoneGraphLaneLocationFragment & LaneLocationFragment)
```

[Разбор связанной реализации](symbols-0030.md#sym-29366)

Комментарий исходника

```
Sets the path data in the client bubble on the server
```

<a id="sym-29361"></a>

## TMassClientBubblePathHandler::AddRequirementsForSpawnQuery

Plugins/AI/MassAI/Source/MassAIReplication/Public/MassReplicationPathHandlers.h, строка 98 · prototype

```
void TMassClientBubblePathHandler::AddRequirementsForSpawnQuery(FMassEntityQuery & InQuery)
```

[Разбор связанной реализации](symbols-0030.md#sym-29367)

Комментарий исходника

```
When entities are spawned in Mass by the replication system on the client, a spawn query is used to set the data on the spawned entities.
The following functions are used to configure the query and then set that data for path following.
```

<a id="sym-29362"></a>

## TMassClientBubblePathHandler::CacheFragmentViewsForSpawnQuery

Plugins/AI/MassAI/Source/MassAIReplication/Public/MassReplicationPathHandlers.h, строка 99 · prototype

```
void TMassClientBubblePathHandler::CacheFragmentViewsForSpawnQuery(FMassExecutionContext & InExecContext)
```

[Разбор связанной реализации](symbols-0030.md#sym-29368)

<a id="sym-29363"></a>

## TMassClientBubblePathHandler::ClearFragmentViewsForSpawnQuery

Plugins/AI/MassAI/Source/MassAIReplication/Public/MassReplicationPathHandlers.h, строка 100 · prototype

```
void TMassClientBubblePathHandler::ClearFragmentViewsForSpawnQuery()
```

[Разбор связанной реализации](symbols-0030.md#sym-29369)

<a id="sym-29364"></a>

## TMassClientBubblePathHandler::SetSpawnedEntityData

Plugins/AI/MassAI/Source/MassAIReplication/Public/MassReplicationPathHandlers.h, строка 102 · prototype

```
void TMassClientBubblePathHandler::SetSpawnedEntityData(const FMassEntityView & EntityView,const FReplicatedAgentPathData & ReplicatedPathData,const int32 EntityIdx) const
```

[Разбор связанной реализации](symbols-0030.md#sym-29370)

<a id="sym-29365"></a>

## TMassClientBubblePathHandler::SetModifiedEntityData

Plugins/AI/MassAI/Source/MassAIReplication/Public/MassReplicationPathHandlers.h, строка 105 · prototype

```
void TMassClientBubblePathHandler::SetModifiedEntityData(const FMassEntityView & EntityView,const FReplicatedAgentPathData & ReplicatedPathData) const
```

[Разбор связанной реализации](symbols-0030.md#sym-29371)

Комментарий исходника

```
Call this when an Entity that has already been spawned is modified on the client
```

<a id="sym-29366"></a>

## TMassClientBubblePathHandler::SetBubblePathData

Plugins/AI/MassAI/Source/MassAIReplication/Public/MassReplicationPathHandlers.h, строка 118 · function

```
void TMassClientBubblePathHandler::SetBubblePathData(const FMassReplicatedAgentHandle Handle,const FMassZoneGraphPathRequestFragment & PathRequestFragment,const FMassMoveTargetFragment & MoveTargetFragment,const FMassZoneGraphLaneLocationFragment & LaneLocationFragment)
```

AST · строки 118–136

```
123 Объявляет — AgentArrayItem& Item = OwnerHandler.GetAgentItem(Handle);
125 Вызывает checkf(Item.Agent.GetNetID().IsValid(), TEXT("Pos should not be updated on FCrowdFastArrayItem's that have an Invalid ID! First Add the Agent!"))
128 Объявляет — FReplicatedAgentPathData& ReplicatedPath = Item.Agent.GetReplicatedPathDataMutable();
130 Если (ReplicatedPath.ActionID != MoveTargetFragment.GetCurrentActionID())
132   Записывает в ReplicatedPath значение FReplicatedAgentPathData(PathRequestFragment, MoveTargetFragment, LaneLocationFragment)
134   Вызывает OwnerHandler.MarkItemDirty(Item)
```

<a id="sym-29367"></a>

## TMassClientBubblePathHandler::AddRequirementsForSpawnQuery

Plugins/AI/MassAI/Source/MassAIReplication/Public/MassReplicationPathHandlers.h, строка 141 · function

```
void TMassClientBubblePathHandler::AddRequirementsForSpawnQuery(FMassEntityQuery & InQuery)
```

AST · строки 141–146

```
143 Вызывает InQuery.AddRequirement<FMassZoneGraphPathRequestFragment>(EMassFragmentAccess::ReadWrite)
144 Вызывает InQuery.AddRequirement<FMassMoveTargetFragment>(EMassFragmentAccess::ReadWrite)
145 Вызывает InQuery.AddRequirement<FMassZoneGraphLaneLocationFragment>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-29368"></a>

## TMassClientBubblePathHandler::CacheFragmentViewsForSpawnQuery

Plugins/AI/MassAI/Source/MassAIReplication/Public/MassReplicationPathHandlers.h, строка 151 · function

```
void TMassClientBubblePathHandler::CacheFragmentViewsForSpawnQuery(FMassExecutionContext & InExecContext)
```

AST · строки 151–156

```
153 Записывает в PathRequestList значение InExecContext.GetMutableFragmentView<FMassZoneGraphPathRequestFragment>()
154 Записывает в MoveTargetList значение InExecContext.GetMutableFragmentView<FMassMoveTargetFragment>()
155 Записывает в LaneLocationList значение InExecContext.GetMutableFragmentView<FMassZoneGraphLaneLocationFragment>()
```

<a id="sym-29369"></a>

## TMassClientBubblePathHandler::ClearFragmentViewsForSpawnQuery

Plugins/AI/MassAI/Source/MassAIReplication/Public/MassReplicationPathHandlers.h, строка 161 · function

```
void TMassClientBubblePathHandler::ClearFragmentViewsForSpawnQuery()
```

AST · строки 161–166

```
163 Записывает в LaneLocationList значение TArrayView<FMassZoneGraphLaneLocationFragment>()
164 Записывает в MoveTargetList значение TArrayView<FMassMoveTargetFragment>()
165 Записывает в PathRequestList значение TArrayView<FMassZoneGraphPathRequestFragment>()
```

<a id="sym-29370"></a>

## TMassClientBubblePathHandler::SetSpawnedEntityData

Plugins/AI/MassAI/Source/MassAIReplication/Public/MassReplicationPathHandlers.h, строка 171 · function

```
void TMassClientBubblePathHandler::SetSpawnedEntityData(const FMassEntityView & EntityView,const FReplicatedAgentPathData & ReplicatedPathData,const int32 EntityIdx) const
```

AST · строки 171–176

```
173 Объявляет — UWorld* World = OwnerHandler.GetWorld();
174 Вызывает check(World)
175 Вызывает ReplicatedPathData.InitEntity(*World, EntityView, LaneLocationList[EntityIdx], MoveTargetList[EntityIdx], PathRequestList[EntityIdx])
```

<a id="sym-29371"></a>

## TMassClientBubblePathHandler::SetModifiedEntityData

Plugins/AI/MassAI/Source/MassAIReplication/Public/MassReplicationPathHandlers.h, строка 181 · function

```
void TMassClientBubblePathHandler::SetModifiedEntityData(const FMassEntityView & EntityView,const FReplicatedAgentPathData & ReplicatedPathData) const
```

AST · строки 181–186

```
183 Объявляет — UWorld* World = OwnerHandler.GetWorld();
184 Вызывает check(World)
185 Вызывает ReplicatedPathData.ApplyToEntity(*World, EntityView)
```

<a id="sym-29372"></a>

## FMassReplicationProcessorPathHandler::AddRequirements

Plugins/AI/MassAI/Source/MassAIReplication/Public/MassReplicationPathHandlers.h, строка 198 · prototype

```
UE_API void FMassReplicationProcessorPathHandler::AddRequirements(FMassEntityQuery & InQuery)
```

[Разбор связанной реализации](symbols-0030.md#sym-29347)

Комментарий исходника

```
Adds the requirements for the path following to the query.
```

<a id="sym-29373"></a>

## FMassReplicationProcessorPathHandler::CacheFragmentViews

Plugins/AI/MassAI/Source/MassAIReplication/Public/MassReplicationPathHandlers.h, строка 201 · prototype

```
UE_API void FMassReplicationProcessorPathHandler::CacheFragmentViews(FMassExecutionContext & ExecContext)
```

[Разбор связанной реализации](symbols-0030.md#sym-29348)

Комментарий исходника

```
Cache any component views you want to, this will get called before we iterate through entities.
```

<a id="sym-29374"></a>

## FMassReplicationProcessorPathHandler::AddEntity

Plugins/AI/MassAI/Source/MassAIReplication/Public/MassReplicationPathHandlers.h, строка 208 · prototype

```
UE_API void FMassReplicationProcessorPathHandler::AddEntity(const int32 EntityIdx,FReplicatedAgentPathData & InOUtReplicatedPathData) const
```

[Разбор связанной реализации](symbols-0030.md#sym-29349)

Комментарий исходника

```
Set the replicated path data when we are adding an entity to the client bubble.
@param EntityIdx the index of the entity in fragment views that have been cached.
@param InOUtReplicatedPathData the data to set.
```

<a id="sym-29375"></a>

## FMassReplicationProcessorPathHandler::ModifyEntity

Plugins/AI/MassAI/Source/MassAIReplication/Public/MassReplicationPathHandlers.h, строка 218 · prototype

```
void FMassReplicationProcessorPathHandler::ModifyEntity(const FMassReplicatedAgentHandle Handle,const int32 EntityIdx,TMassClientBubblePathHandler<AgentArrayItem> & BubblePathHandler,bool bLastClient)
```

[Разбор связанной реализации](symbols-0030.md#sym-29376)

Комментарий исходника

```
Set the replicated path data when we are modifying an entity that already exists in the client bubble.
@param Handle to the agent in the TMassClientBubbleHandler (that TMassClientBubblePathHandler is a member variable of).
@param EntityIdx the index of the entity in fragment views that have been cached.
@param BubblePathHandler handler to actually set the data in the client bubble
@param bLastClient means it safe to reset any dirtiness
```

<a id="sym-29376"></a>

## FMassReplicationProcessorPathHandler::ModifyEntity

Plugins/AI/MassAI/Source/MassAIReplication/Public/MassReplicationPathHandlers.h, строка 226 · function

```
void FMassReplicationProcessorPathHandler::ModifyEntity(const FMassReplicatedAgentHandle Handle,const int32 EntityIdx,TMassClientBubblePathHandler<AgentArrayItem> & BubblePathHandler,bool bLastClient)
```

AST · строки 226–240

```
228 Объявляет — const FMassZoneGraphPathRequestFragment& PathRequest = PathRequestList[EntityIdx];
229 Объявляет — FMassMoveTargetFragment& MoveTargetFragment = MoveTargetList[EntityIdx];
230 Объявляет — const FMassZoneGraphLaneLocationFragment& LaneLocationFragment = LaneLocationList[EntityIdx];
232 Если (MoveTargetFragment.GetNetDirty())
234   Вызывает BubblePathHandler.SetBubblePathData(Handle, PathRequest, MoveTargetFragment, LaneLocationFragment)
235   Если (bLastClient)
237     Вызывает MoveTargetFragment.ResetNetDirty()
```

<a id="sym-29377"></a>

## IMassAITestSuiteModule::Get

Plugins/AI/MassAI/Source/MassAITestSuite/Public/MassAITestSuiteModule.h, строка 24 · function

```
IMassAITestSuiteModule & IMassAITestSuiteModule::Get()
```

Границы Ctags · строки 24–27

```
26 Возвращает FModuleManager::LoadModuleChecked<IMassAITestSuiteModule>("MassAITestSuite")
```

<a id="sym-29378"></a>

## IMassAITestSuiteModule::IsAvailable

Plugins/AI/MassAI/Source/MassAITestSuite/Public/MassAITestSuiteModule.h, строка 34 · function

```
bool IMassAITestSuiteModule::IsAvailable()
```

AST · строки 34–37

```
36 Возвращает FModuleManager::Get().IsModuleLoaded("MassAITestSuite")
```

<a id="sym-29379"></a>

## UMassNavMeshNavigationBoundaryProcessor::UMassNavMeshNavigationBoundaryProcessor

Plugins/AI/MassAI/Source/MassNavMeshNavigation/Private/MassNavMeshNavigationBoundaryProcessor.cpp, строка 16 · function

```
UMassNavMeshNavigationBoundaryProcessor::UMassNavMeshNavigationBoundaryProcessor()
```

AST · строки 16–23

```
17 Инициализирует — : EntityQuery(*this)
19 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
21 Записывает в bAutoRegisterWithProcessingPhases значение true
22 Вызывает ExecutionOrder.ExecuteBefore.Add(UE::Mass::ProcessorGroupNames::Avoidance)
```

<a id="sym-29380"></a>

## UMassNavMeshNavigationBoundaryProcessor::ConfigureQueries

Plugins/AI/MassAI/Source/MassNavMeshNavigation/Private/MassNavMeshNavigationBoundaryProcessor.cpp, строка 25 · function

```
void UMassNavMeshNavigationBoundaryProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 25–32

```
27 Вызывает EntityQuery.AddRequirement<FMassNavMeshShortPathFragment>(EMassFragmentAccess::ReadOnly)
28 Вызывает EntityQuery.AddRequirement<FMassMoveTargetFragment>(EMassFragmentAccess::ReadOnly)
30 Вызывает EntityQuery.AddRequirement<FMassNavMeshBoundaryFragment>(EMassFragmentAccess::ReadWrite)
31 Вызывает EntityQuery.AddRequirement<FMassNavigationEdgesFragment>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-29381"></a>

## UMassNavMeshNavigationBoundaryProcessor::Execute

Plugins/AI/MassAI/Source/MassNavMeshNavigation/Private/MassNavMeshNavigationBoundaryProcessor.cpp, строка 34 · function

```
void UMassNavMeshNavigationBoundaryProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 34–111

```
36 Вызывает QUICK_SCOPE_CYCLE_COUNTER(UMassNavMeshNavigationBoundaryProcessor)
38 Вызывает EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { TConstArrayView<FMassNavMeshShortPathFragment> ShortPathList = Context.GetFragmentView<FMassNavMeshShortPathFragment>(); TConstArrayView<FMassMoveTargetFragment> MovementTargetList = Context.GetFragmentView<FMassMoveTargetFragment>(); TArrayView<FMassNavMeshBoundaryFragment> NavmeshBoundaryList = Context.GetMutableFragmentView<FMassNavMeshBoundaryFragment>(); TArrayView<FMassNavigationEdgesFragment> EdgesList = Context.GetMutableFragmentView<FMassNavigationEdgesFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { const FMassNavMeshShortPathFragment& ShortPath = ShortPathList[EntityIt]; const FMassMoveTargetFragment& MovementTarget = MovementTargetList[EntityIt]; FMassNavMeshBoundaryFragment& NavmeshBoundary = NavmeshBoundaryList[EntityIt]; FMassNavigationEdgesFragment& Edges = EdgesList[EntityIt]; const FMassEntityHandle Entity = Context.GetEntity(EntityIt); // First check if we moved enough for an update. const FVector::FReal DeltaDistSquared = FVector::DistSquared(MovementTarget.Center, NavmeshBoundary.LastUpdatePosition); constexpr FVector::FReal UpdateDistanceThresholdSquared = FMath::Square(50.); bool bDisplayDebug = false; #if WITH_MASSGAMEPLAY_DEBUG FColor EntityColor = FColor::Black; bDisplayDebug = UE::Mass::Debug::IsDebuggingEntity(Entity, &EntityColor); if (bDisplayDebug) { // Draw LastUpdatePosition const FVector ZOffset(0,0,10); constexpr float Radius = 5.f; UE_VLOG_WIRECIRCLE(this, LogMassNavMeshNavigation, Verbose, NavmeshBoundary.LastUpdatePosition + ZOffset, FVector(0,0,1), Radius, FColor::Blue, TEXT("Boundary update")); } #endif // WITH_MASSGAMEPLAY_DEBUG if (DeltaDistSquared < UpdateDistanceThresholdSquared) { // Not moved enough continue; } NavmeshBoundary.LastUpdatePosition = MovementTarget.Center; Edges.AvoidanceEdges.Reset(); if (ShortPath.NumPoints < 2) { // Nothing to do continue; } // Make environment edges from the short path. Edges.bExtrudedEdges = true; for (int32 Index = 0; Index+1 < ShortPath.NumPoints && 2*Index < Edges.MaxEdgesCount; Index++) { const FMassNavMeshPathPoint& Portal = ShortPath.Points[Index]; const FMassNavMeshPathPoint& NextPortal = ShortPath.Points[Index+1]; // If the points are too close, just ignore the edges. if (!(NextPortal.Left - Portal.Left).IsNearlyZero()) { // Left side: reverse start and end to keep the normal inside. Edges.AvoidanceEdges.Add(FNavigationAvoidanceEdge(NextPortal.Left, Portal.Left)); } if (!(Portal.Right - NextPortal.Right).IsNearlyZero()) { Edges.AvoidanceEdges.Add(FNavigationAvoidanceEdge(Portal.Right, NextPortal.Right)); } } } })
```

<a id="sym-29382"></a>

## UMassNavMeshNavigationBoundaryProcessor::Execute::__anon0b2779b60102

Plugins/AI/MassAI/Source/MassNavMeshNavigation/Private/MassNavMeshNavigationBoundaryProcessor.cpp, строка 39 · function

```
UMassNavMeshNavigationBoundaryProcessor::Execute::__anon0b2779b60102(FMassExecutionContext& Context)
```

Лямбда AST · строки 39–110

```
38 Захват лямбды — [this]
40 Объявляет — TConstArrayView<FMassNavMeshShortPathFragment> ShortPathList = Context.GetFragmentView<FMassNavMeshShortPathFragment>();
41 Объявляет — TConstArrayView<FMassMoveTargetFragment> MovementTargetList = Context.GetFragmentView<FMassMoveTargetFragment>();
43 Объявляет — TArrayView<FMassNavMeshBoundaryFragment> NavmeshBoundaryList = Context.GetMutableFragmentView<FMassNavMeshBoundaryFragment>();
44 Объявляет — TArrayView<FMassNavigationEdgesFragment> EdgesList = Context.GetMutableFragmentView<FMassNavigationEdgesFragment>();
46 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
48   Объявляет — const FMassNavMeshShortPathFragment& ShortPath = ShortPathList[EntityIt];
49   Объявляет — const FMassMoveTargetFragment& MovementTarget = MovementTargetList[EntityIt];
50   Объявляет — FMassNavMeshBoundaryFragment& NavmeshBoundary = NavmeshBoundaryList[EntityIt];
51   Объявляет — FMassNavigationEdgesFragment& Edges = EdgesList[EntityIt];
53   Объявляет — const FMassEntityHandle Entity = Context.GetEntity(EntityIt);
56   Объявляет — const FVector::FReal DeltaDistSquared = FVector::DistSquared(MovementTarget.Center, NavmeshBoundary.LastUpdatePosition);
57   Объявляет — constexpr FVector::FReal UpdateDistanceThresholdSquared = FMath::Square(50.);
59   Объявляет — bool bDisplayDebug = false;
60   Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
61     Объявляет — FColor EntityColor = FColor::Black;
62     Записывает в bDisplayDebug значение UE::Mass::Debug::IsDebuggingEntity(Entity, &EntityColor)
64     Если (bDisplayDebug)
67       Объявляет — const FVector ZOffset(0,0,10);
68       Объявляет — constexpr float Radius = 5.f;
69       Вызывает UE_VLOG_WIRECIRCLE(this, LogMassNavMeshNavigation, Verbose, NavmeshBoundary.LastUpdatePosition + ZOffset, FVector(0,0,1), Radius, FColor::Blue, TEXT("Boundary update"))
74   Если (DeltaDistSquared < UpdateDistanceThresholdSquared)
77     Переходит к следующей итерации — continue;
80   Записывает в NavmeshBoundary.LastUpdatePosition значение MovementTarget.Center
81   Вызывает Edges.AvoidanceEdges.Reset()
83   Если (ShortPath.NumPoints < 2)
86     Переходит к следующей итерации — continue;
90   Записывает в Edges.bExtrudedEdges значение true
91   Цикл — for (int32 Index = 0; Index+1 < ShortPath.NumPoints && 2*Index < Edges.MaxEdgesCount; Index++)
93     Объявляет — const FMassNavMeshPathPoint& Portal = ShortPath.Points[Index];
94     Объявляет — const FMassNavMeshPathPoint& NextPortal = ShortPath.Points[Index+1];
98     Если (!(NextPortal.Left - Portal.Left).IsNearlyZero())
101       Вызывает Edges.AvoidanceEdges.Add(FNavigationAvoidanceEdge(NextPortal.Left, Portal.Left))
104     Если (!(Portal.Right - NextPortal.Right).IsNearlyZero())
106       Вызывает Edges.AvoidanceEdges.Add(FNavigationAvoidanceEdge(Portal.Right, NextPortal.Right))
```

<a id="sym-29383"></a>

## FMassNavMeshShortPathFragment::RequestShortPath

Plugins/AI/MassAI/Source/MassNavMeshNavigation/Private/MassNavMeshNavigationFragments.cpp, строка 11 · function

```
bool FMassNavMeshShortPathFragment::RequestShortPath(const TSharedPtr<FNavCorridor> & NavCorridor,const int32 InNavCorridorStartIndex,const uint8 InNumLeadingPoints,const float InEndReachedDistance)
```

AST · строки 11–75

```
14 Вызывает Reset()
15 Записывает в EndReachedDistance значение InEndReachedDistance
17 Объявляет — TArray<FNavCorridorPortal>& NavCorridorPortals = NavCorridor->Portals;
18 Объявляет — int32 PortalNum = NavCorridorPortals.Num();
21 Цикл — for(; NumPoints < MaxPoints && (InNavCorridorStartIndex + NumPoints) < PortalNum; NumPoints++)
23   Объявляет — const FNavCorridorPortal& SourcePortal = NavCorridorPortals[InNavCorridorStartIndex + NumPoints];
25   Объявляет — FMassNavMeshPathPoint& Point = Points[NumPoints];
26   Записывает в Point.Left значение SourcePortal.Left
27   Записывает в Point.Right значение SourcePortal.Right
28   Записывает в Point.Position значение SourcePortal.Location
31 Вызывает checkf(NumPoints >= 2, TEXT("Path should have at least 2 points at this stage, has %d."), NumPoints)
34 Объявляет — const int32 LastNavPathIndex = PortalNum-1;
35 Если (InNavCorridorStartIndex + (NumPoints-1) < LastNavPathIndex)
37   Записывает в bPartialResult значение true
38   Вызывает ensure(NumPoints == MaxPoints)
42 Объявляет — float PathDistance = 0.f;
43 Вызывает Points[0].Distance.Set(PathDistance)
44 Записывает в Points[0].Tangent значение FMassSnorm8Vector2D((Points[1].Position - Points[0].Position).GetSafeNormal())
46 Цикл — for (uint8 PointIndex = 1; PointIndex < NumPoints; PointIndex++)
48   Объявляет — FMassNavMeshPathPoint& PrevPoint = Points[PointIndex - 1];
49   Объявляет — FMassNavMeshPathPoint& Point = Points[PointIndex];
50   Объявляет — const FVector& PrevPosition = PrevPoint.Position;
51   Объявляет — const FVector& Position = Point.Position;
52   Объявляет — const float DeltaDistance = FloatCastChecked<float>(FVector::Dist(PrevPosition, Position), UE::LWC::DefaultFloatPrecision);
53   Обновляет PathDistance операцией += с DeltaDistance
54   Вызывает Point.Distance.Set(PathDistance)
57   Если (PointIndex + 1 < NumPoints)
59     Объявляет — FMassNavMeshPathPoint& NextPoint = Points[PointIndex + 1];
60     Записывает в Point.Tangent значение FMassSnorm8Vector2D(0.5 * ((Point.Position - PrevPoint.Position).GetSafeNormal() + (NextPoint.Position - Point.Position).GetSafeNormal()))
62   Иначе
65     Записывает в Point.Tangent значение FMassSnorm8Vector2D((Point.Position - PrevPoint.Position).GetSafeNormal())
70 Записывает в MoveTargetProgressDistance значение Points[InNumLeadingPoints].Distance.Get()
72 Записывает в bInitialized значение true
74 Возвращает true
```

<a id="sym-29384"></a>

## FMassNavMeshNavigationModule::StartupModule

Plugins/AI/MassAI/Source/MassNavMeshNavigation/Private/MassNavMeshNavigationModule.cpp, строка 8 · prototype

```
void FMassNavMeshNavigationModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-29385"></a>

## FMassNavMeshNavigationModule::ShutdownModule

Plugins/AI/MassAI/Source/MassNavMeshNavigation/Private/MassNavMeshNavigationModule.cpp, строка 9 · prototype

```
void FMassNavMeshNavigationModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0030.md#sym-29387)

<a id="sym-29386"></a>

## IMPLEMENT_MODULE

Plugins/AI/MassAI/Source/MassNavMeshNavigation/Private/MassNavMeshNavigationModule.cpp, строка 12 · function

```
IMPLEMENT_MODULE(FMassNavMeshNavigationModule,MassNavMeshNavigation)
```

Границы Ctags · строки 12–18

```
16 Пустое тело функции.
```

<a id="sym-29387"></a>

## FMassNavMeshNavigationModule::ShutdownModule

Plugins/AI/MassAI/Source/MassNavMeshNavigation/Private/MassNavMeshNavigationModule.cpp, строка 21 · function

```
void FMassNavMeshNavigationModule::ShutdownModule()
```

AST · строки 21–25

```
22 Пустое тело функции.
```

<a id="sym-29388"></a>

## UMassNavMeshPathFollowProcessor::UMassNavMeshPathFollowProcessor

Plugins/AI/MassAI/Source/MassNavMeshNavigation/Private/MassNavMeshNavigationProcessors.cpp, строка 18 · function

```
UMassNavMeshPathFollowProcessor::UMassNavMeshPathFollowProcessor()
```

AST · строки 18–24

```
19 Инициализирует — : EntityQuery_Conditional(*this)
21 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
22 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::Tasks
23 Вызывает ExecutionOrder.ExecuteBefore.Add(UE::Mass::ProcessorGroupNames::Avoidance)
```

<a id="sym-29389"></a>

## UMassNavMeshPathFollowProcessor::InitializeInternal

Plugins/AI/MassAI/Source/MassNavMeshNavigation/Private/MassNavMeshNavigationProcessors.cpp, строка 26 · function

```
void UMassNavMeshPathFollowProcessor::InitializeInternal(UObject & Owner,const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 26–30

```
28 Вызывает Super::InitializeInternal(Owner, EntityManager)
29 Записывает в SignalSubsystem значение UWorld::GetSubsystem<UMassSignalSubsystem>(Owner.GetWorld())
```

<a id="sym-29390"></a>

## UMassNavMeshPathFollowProcessor::ConfigureQueries

Plugins/AI/MassAI/Source/MassNavMeshNavigation/Private/MassNavMeshNavigationProcessors.cpp, строка 32 · function

```
void UMassNavMeshPathFollowProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 32–41

```
34 Вызывает EntityQuery_Conditional.AddRequirement<FMassNavMeshShortPathFragment>(EMassFragmentAccess::ReadWrite)
35 Вызывает EntityQuery_Conditional.AddRequirement<FMassMoveTargetFragment>(EMassFragmentAccess::ReadWrite)
36 Вызывает EntityQuery_Conditional.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
39 Вызывает EntityQuery_Conditional.AddRequirement<FMassSimulationLODFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
40 Вызывает EntityQuery_Conditional.AddRequirement<FMassSimulationVariableTickFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
```

<a id="sym-29391"></a>

## UMassNavMeshPathFollowProcessor::CheckEndOfPathReached

Plugins/AI/MassAI/Source/MassNavMeshNavigation/Private/MassNavMeshNavigationProcessors.cpp, строка 43 · function

```
void UMassNavMeshPathFollowProcessor::CheckEndOfPathReached(FMassNavMeshShortPathFragment & ShortPath,const FVector & EntityLocation,const uint8 EndPointIndex,const FMassEntityHandle & Entity,bool bDisplayDebug)
```

AST · строки 43–77

```
46 Вызывает ensure(!ShortPath.bPartialResult)
52 Объявляет — const float DistanceToEndSquared = (EntityLocation - ShortPath.Points[EndPointIndex].Position).SquaredLength();
53 Если (DistanceToEndSquared < FMath::Square(ShortPath.EndReachedDistance))
55   Вызывает UE_CVLOG_UELOG(bDisplayDebug, this, LogMassNavMeshNavigation, Log, TEXT("Entity [%s]   Finished path follow on short path, end of path."), *Entity.DebugGetDescription())
57   Записывает в ShortPath.bDone значение true
58   Завершает вызов без значения
62 Если (ShortPath.MoveTargetProgressDistance > ShortPath.Points[EndPointIndex-1].Distance.Get())
64   Объявляет — const float SegmentSize = ShortPath.Points[EndPointIndex].Distance.Get() - ShortPath.Points[EndPointIndex-1].Distance.Get();
65   Объявляет — const FVector PreviousPointLocation = ShortPath.Points[EndPointIndex-1].Position;
66   Объявляет — const FVector PathDir = (ShortPath.Points[EndPointIndex].Position - PreviousPointLocation).GetSafeNormal();
68   Объявляет — const FVector RelativeLocation = EntityLocation - PreviousPointLocation;
69   Объявляет — const float ProjectionOnSegment = RelativeLocation.Dot(PathDir);
70   Если (ProjectionOnSegment > (SegmentSize - ShortPath.EndReachedDistance))
72     Вызывает UE_CVLOG_UELOG(bDisplayDebug, this, LogMassNavMeshNavigation, Log, TEXT("Entity [%s]   Finished path follow on short path, end of path. Segment %i-%i"), *Entity.DebugGetDescription(), EndPointIndex-1, EndPointIndex)
74     Записывает в ShortPath.bDone значение true
```

<a id="sym-29392"></a>

## UMassNavMeshPathFollowProcessor::Execute

Plugins/AI/MassAI/Source/MassNavMeshNavigation/Private/MassNavMeshNavigationProcessors.cpp, строка 79 · function

```
void UMassNavMeshPathFollowProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 79–329

```
81 Если (!SignalSubsystem)
83   Завершает вызов без значения
86 Объявляет — TArray<FMassEntityHandle> EntitiesToSignalPathDone;
88 Вызывает EntityQuery_Conditional.ForEachEntityChunk(Context, [this, &EntitiesToSignalPathDone](FMassExecutionContext& Context) { const TArrayView<FMassNavMeshShortPathFragment> ShortPathList = Context.GetMutableFragmentView<FMassNavMeshShortPathFragment>(); const TArrayView<FMassMoveTargetFragment> MoveTargetList = Context.GetMutableFragmentView<FMassMoveTargetFragment>(); const TConstArrayView<FTransformFragment> TransformList = Context.GetFragmentView<FTransformFragment>(); // @todo: validate LOD and variable ticking const TConstArrayView<FMassSimulationLODFragment> SimLODList = Context.GetFragmentView<FMassSimulationLODFragment>(); const bool bHasLOD = (SimLODList.Num() > 0); const TConstArrayView<FMassSimulationVariableTickFragment> SimVariableTickList = Context.GetFragmentView<FMassSimulationVariableTickFragment>(); const float WorldDeltaTime = Context.GetDeltaTimeSeconds(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { FMassNavMeshShortPathFragment& ShortPath = ShortPathList[EntityIt]; FMassMoveTargetFragment& MoveTarget = MoveTargetList[EntityIt]; const FMassEntityHandle Entity = Context.GetEntity(EntityIt); bool bDisplayDebug = false; #if WITH_MASSGAMEPLAY_DEBUG // this will result in bDisplayDebug == false and disabling of all the vlogs below bDisplayDebug = UE::Mass::Debug::IsDebuggingEntity(Entity); #endif // WITH_MASSGAMEPLAY_DEBUG // Must have at least two points to interpolate. if (MoveTarget.GetCurrentAction() == EMassMovementAction::Move && ShortPath.NumPoints >= 2) { UE_CVLOG_UELOG(bDisplayDebug, this, LogMassNavMeshNavigation, Verbose, TEXT("Entity [%s] Updating navmesh path following"), *Entity.DebugGetDescription()); const bool bWasDone = ShortPath.IsDone(); // Note: this should be in sync with the logic in apply velocity. const bool bHasSteering = (bHasLOD == false) || (SimLODList[EntityIt].LOD != EMassLOD::Off); if (!bHasSteering || !MoveTarget.bSteeringFallingBehind) { // Update progress ShortPath.MoveTargetProgressDistance += MoveTarget.DesiredSpeed.Get() * WorldDeltaTime; } if (!bWasDone) { const FTransformFragment& TransformFragment = TransformList[EntityIt]; const FVector EntityLocation = TransformFragment.GetTransform().GetLocation(); const uint8 LastIndex = ShortPath.NumPoints - 1; // Point index on the short path where we should update the path. const uint8 UpdatePointIndex = ShortPath.bPartialResult ? (ShortPath.NumPoints - ShortPath.NumPointsBeyondUpdate) : LastIndex; // If the shortpath is partial, it's expected to be full, meaning MaxPoints-NumPointsBeyondUpdate >= 1 so the check below must be valid.
					check(UpdatePointIndex >= 1);

					// Update entity progress on path (EntityDistanceToGoal)
					uint8 ClosestSegmentIndex = 0;
					float ClosestDistanceSquare = FLT_MAX;
					for (uint8 PointIndex = 0; PointIndex < UpdatePointIndex && PointIndex+1 <= LastIndex; PointIndex++)
					{
						// Project on closest segment
						const float DistanceSquared = FMath::PointDistToSegmentSquared(EntityLocation, ShortPath.Points[PointIndex].Position, ShortPath.Points[PointIndex+1].Position);
						if (DistanceSquared < ClosestDistanceSquare)
						{
							ClosestDistanceSquare = DistanceSquared;
							ClosestSegmentIndex = PointIndex;
						}
					}

					const FMassNavMeshPathPoint& PointA = ShortPath.Points[ClosestSegmentIndex];
					const FMassNavMeshPathPoint& PointB = ShortPath.Points[ClosestSegmentIndex+1];
					const float DistanceOnClosestSegment = FMath::Max(0.f, (EntityLocation - PointA.Position).Dot((PointB.Position - PointA.Position).GetSafeNormal()));
					const float EntityProgress = ShortPath.Points[ClosestSegmentIndex].Distance.Get() + DistanceOnClosestSegment;
					MoveTarget.EntityDistanceToGoal = FMath::Max(0.f, ShortPath.Points[UpdatePointIndex].Distance.Get() - EntityProgress);
					
#if WITH_MASSGAMEPLAY_DEBUG
					UE_CVLOG_UELOG(bDisplayDebug, this, LogMassNavMeshNavigation, Verbose, TEXT("Entity [%s]   ProgressDistance: %.2f, UpdatePointIndex: %i, EntityDistanceToGoal: %.2f, bPartialResult: %i"),
						*Entity.DebugGetDescription(), ShortPath.MoveTargetProgressDistance, UpdatePointIndex, MoveTarget.EntityDistanceToGoal, ShortPath.bPartialResult);

					if (bDisplayDebug)
					{
						// Display update point
						const FVector ZOffset(0,0,20);
						UE_VLOG_CIRCLE(this, LogMassNavMeshNavigation, Display, ShortPath.Points[UpdatePointIndex].Position + ZOffset,
							FVector(0,0,1), /*Radius*/10.f, FColor::Green, TEXT("%i"), UpdatePointIndex);

						// Display entity progress
						const float DistanceAB = FMath::Max(PointB.Distance.Get() - PointA.Distance.Get(), KINDA_SMALL_NUMBER);
						const float T = (EntityProgress - ShortPath.Points[ClosestSegmentIndex].Distance.Get()) / DistanceAB;
						const FVector ProjectedEntityPosition = FMath::Lerp(PointA.Position, PointB.Position, T);
						UE_VLOG_SEGMENT(this, LogMassNavMeshNavigation, Display, EntityLocation + ZOffset, ProjectedEntityPosition + ZOffset, FColor::Silver, TEXT(""));
						UE_VLOG_CIRCLE(this, LogMassNavMeshNavigation, Display, ProjectedEntityPosition + ZOffset,
							FVector(0,0,1), /*Radius*/10.f, FColor::Silver, TEXT(""));
					}
#endif // WITH_MASSGAMEPLAY_DEBUG

					if (ShortPath.MoveTargetProgressDistance <= 0.0f)
					{
						// Before the start of the path
						MoveTarget.Center = ShortPath.Points[0].Position;
						MoveTarget.Forward = ShortPath.Points[0].Tangent.GetVector();
						MoveTarget.DistanceToGoal = ShortPath.Points[UpdatePointIndex].Distance.Get();

						UE_CVLOG_UELOG(bDisplayDebug, this, LogMassNavMeshNavigation, Log,
							TEXT("Entity [%s]   before start of path. EntityDistanceToGoal: %.1f, DistanceToGoal: %.1f."),
							*Entity.DebugGetDescription(),
							MoveTarget.EntityDistanceToGoal,
							MoveTarget.DistanceToGoal);
					}
					else if (ShortPath.MoveTargetProgressDistance <= ShortPath.Points[UpdatePointIndex].Distance.Get())
					{
						// Along the path, interpolate.
						uint8 PointIndex = 0;
						while (PointIndex < (ShortPath.NumPoints - 2))
						{
							const FMassNavMeshPathPoint& NextPoint = ShortPath.Points[PointIndex + 1];
							if (ShortPath.MoveTargetProgressDistance <= NextPoint.Distance.Get())
							{
								break;
							}
							PointIndex++;
						}
						const FMassNavMeshPathPoint& CurrPoint = ShortPath.Points[PointIndex];
						const FMassNavMeshPathPoint& NextPoint = ShortPath.Points[PointIndex + 1];

						const float SegmentDistanceDelta = FMath::Max(NextPoint.Distance.Get() - CurrPoint.Distance.Get(), KINDA_SMALL_NUMBER);
						const float T = (ShortPath.MoveTargetProgressDistance - CurrPoint.Distance.Get()) / SegmentDistanceDelta;

						// Set move target location using the new progress distance.
						MoveTarget.Center = FMath::Lerp(CurrPoint.Position, NextPoint.Position, T);
						MoveTarget.Forward = FMath::Lerp(CurrPoint.Tangent.GetVector(), NextPoint.Tangent.GetVector(), T).GetSafeNormal();
						MoveTarget.DistanceToGoal = ShortPath.Points[UpdatePointIndex].Distance.Get() - FMath::Lerp(CurrPoint.Distance.Get(), NextPoint.Distance.Get(), T);

						UE_CVLOG_UELOG(bDisplayDebug, this, LogMassNavMeshNavigation, Verbose, TEXT("Entity [%s]   Distance to goal on short path: %.1f."),
							*Entity.DebugGetDescription(), MoveTarget.DistanceToGoal);

						if (!ShortPath.bPartialResult)
						{
							// Last section of the path, wait for the steering to complete the movement.
							UE_CVLOG_UELOG(bDisplayDebug, this, LogMassNavMeshNavigation, Log,
								TEXT("Entity [%s]   Waiting to reach the end of path."), *Entity.DebugGetDescription());

							CheckEndOfPathReached(ShortPath, EntityLocation, UpdatePointIndex, Entity, bDisplayDebug);
						}
					}
					else
					{
						// Update point reached.
						MoveTarget.Center = ShortPath.Points[UpdatePointIndex].Position;
						MoveTarget.Forward = ShortPath.Points[UpdatePointIndex].Tangent.GetVector();
						MoveTarget.DistanceToGoal = 0.f;

						if (ShortPath.bPartialResult)
						{
							UE_CVLOG_UELOG(bDisplayDebug, this, LogMassNavMeshNavigation, Log,
								TEXT("Entity [%s]   Finished path follow on short path."), *Entity.DebugGetDescription());

							ShortPath.bDone = true;
						}
						else
						{
							// Last section of the path, wait for the steering to complete the movement.
							UE_CVLOG_UELOG(bDisplayDebug, this, LogMassNavMeshNavigation, Log,
								TEXT("Entity [%s]   Waiting to reach the end of path."), *Entity.DebugGetDescription());
							
							CheckEndOfPathReached(ShortPath, EntityLocation, UpdatePointIndex, Entity, bDisplayDebug);
						}
					}
				}

				const bool bIsDone = ShortPath.IsDone();

				// Signal path done.
				if (!bWasDone && bIsDone)
				{
					UE_CVLOG_UELOG(bDisplayDebug, this, LogMassNavMeshNavigation, Log, TEXT("Entity [%s]   Signaling 'path done'."), *Entity.DebugGetDescription());
					EntitiesToSignalPathDone.Add(Entity);
				}

#if WITH_MASSGAMEPLAY_DEBUG
				if (bDisplayDebug)
				{
					const FColor EntityColor = UE::Mass::Debug::GetEntityDebugColor(Entity);

					const FVector ZOffset(0,0,10);
					FLinearColor MixColor(EntityColor);
					MixColor += FColor::White;
					MixColor /= 2;
					const FColor LightEntityColor = MixColor.ToFColorSRGB();

					FLinearColor BorderMixColor(EntityColor);
					BorderMixColor += FColor::Black;
					BorderMixColor /= 2;
					const FColor DarkEntityColor = BorderMixColor.ToFColorSRGB();

					// Draw path
					for (uint8 PointIndex = 0; PointIndex < ShortPath.NumPoints - 1; PointIndex++)
					{
						const FMassNavMeshPathPoint& CurrPoint = ShortPath.Points[PointIndex];
						const FMassNavMeshPathPoint& NextPoint = ShortPath.Points[PointIndex + 1];
						UE_VLOG_SEGMENT_THICK(this, LogMassNavMeshNavigation, Display, CurrPoint.Position + ZOffset, NextPoint.Position + ZOffset, EntityColor, /*Thickness*/3, TEXT(""));
						UE_VLOG_SEGMENT_THICK(this, LogMassNavMeshNavigation, Display, CurrPoint.Left + ZOffset, NextPoint.Left + ZOffset, DarkEntityColor, /*Thickness*/2, TEXT(""));
						UE_VLOG_SEGMENT_THICK(this, LogMassNavMeshNavigation, Display, CurrPoint.Right + ZOffset, NextPoint.Right + ZOffset, DarkEntityColor, /*Thickness*/2, TEXT(""));
					}

					// Draw point indices
					for (uint8 PointIndex = 0; PointIndex < ShortPath.NumPoints; PointIndex++)
					{
						const FMassNavMeshPathPoint& CurrPoint = ShortPath.Points[PointIndex];
						UE_VLOG_CIRCLE(this, LogMassNavMeshNavigation, Display, CurrPoint.Position + ZOffset, FVector(0,0,1), /*Radius*/4.f, EntityColor, TEXT("%i"), PointIndex);
					}

					// Draw tangents
					for (uint8 PointIndex = 0; PointIndex < ShortPath.NumPoints; PointIndex++)
					{
						const FMassNavMeshPathPoint& CurrPoint = ShortPath.Points[PointIndex];
						const FVector CurrBase = CurrPoint.Position + ZOffset + FVector(0,0,1);
						UE_VLOG_SEGMENT_THICK(this, LogMassNavMeshNavigation, Verbose, CurrBase, CurrBase + CurrPoint.Tangent.GetVector() * 100.0f, LightEntityColor, /*Thickness*/1, TEXT(""));
					}

					// Draw MoveTarget
					constexpr float Radius = 20.f;
					UE_VLOG_CIRCLE(this, LogMassNavMeshNavigation, Display, MoveTarget.Center + ZOffset, FVector(0,0,1), Radius, LightEntityColor,
						TEXT("IntentAtGoal: %s"), *UEnum::GetDisplayValueAsText(MoveTarget.IntentAtGoal).ToString());

					// Draw tolerance distance at end (shown as a circle instead of an infinite perpendicular line)
					if (!ShortPath.bPartialResult)
					{
						const float EndRadius = ShortPath.EndReachedDistance;
						UE_VLOG_WIRECIRCLE(this, LogMassNavMeshNavigation, Display, ShortPath.Points[ShortPath.NumPoints-1].Position + ZOffset,
							FVector(0,0,1), EndRadius, FColor::Black, TEXT("End")); } } #endif // WITH_MASSGAMEPLAY_DEBUG } } })
325 Если (EntitiesToSignalPathDone.Num())
327   Вызывает SignalSubsystem->SignalEntities(UE::Mass::Signals::FollowPointPathDone, EntitiesToSignalPathDone)
```

<a id="sym-29393"></a>

## UMassNavMeshPathFollowProcessor::Execute::__anoncdb23fe50102

Plugins/AI/MassAI/Source/MassNavMeshNavigation/Private/MassNavMeshNavigationProcessors.cpp, строка 89 · function

```
UMassNavMeshPathFollowProcessor::Execute::__anoncdb23fe50102(FMassExecutionContext& Context)
```

Лямбда AST · строки 89–323

```
88 Захват лямбды — [this, &EntitiesToSignalPathDone]
90 Объявляет — const TArrayView<FMassNavMeshShortPathFragment> ShortPathList = Context.GetMutableFragmentView<FMassNavMeshShortPathFragment>();
91 Объявляет — const TArrayView<FMassMoveTargetFragment> MoveTargetList = Context.GetMutableFragmentView<FMassMoveTargetFragment>();
92 Объявляет — const TConstArrayView<FTransformFragment> TransformList = Context.GetFragmentView<FTransformFragment>();
95 Объявляет — const TConstArrayView<FMassSimulationLODFragment> SimLODList = Context.GetFragmentView<FMassSimulationLODFragment>();
96 Объявляет — const bool bHasLOD = (SimLODList.Num() > 0);
98 Объявляет — const TConstArrayView<FMassSimulationVariableTickFragment> SimVariableTickList = Context.GetFragmentView<FMassSimulationVariableTickFragment>();
99 Объявляет — const float WorldDeltaTime = Context.GetDeltaTimeSeconds();
101 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
103   Объявляет — FMassNavMeshShortPathFragment& ShortPath = ShortPathList[EntityIt];
104   Объявляет — FMassMoveTargetFragment& MoveTarget = MoveTargetList[EntityIt];
105   Объявляет — const FMassEntityHandle Entity = Context.GetEntity(EntityIt);
107   Объявляет — bool bDisplayDebug = false;
108   Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG // this will result in bDisplayDebug == false and disabling of all the vlogs below
109     Записывает в bDisplayDebug значение UE::Mass::Debug::IsDebuggingEntity(Entity)
113   Если (MoveTarget.GetCurrentAction() == EMassMovementAction::Move && ShortPath.NumPoints >= 2)
115     Вызывает UE_CVLOG_UELOG(bDisplayDebug, this, LogMassNavMeshNavigation, Verbose, TEXT("Entity [%s] Updating navmesh path following"), *Entity.DebugGetDescription())
118     Объявляет — const bool bWasDone = ShortPath.IsDone();
121     Объявляет — const bool bHasSteering = (bHasLOD == false) || (SimLODList[EntityIt].LOD != EMassLOD::Off);
123     Если (!bHasSteering || !MoveTarget.bSteeringFallingBehind)
126       Обновляет ShortPath.MoveTargetProgressDistance операцией += с MoveTarget.DesiredSpeed.Get() * WorldDeltaTime
129     Если (!bWasDone)
131       Объявляет — const FTransformFragment& TransformFragment = TransformList[EntityIt];
132       Объявляет — const FVector EntityLocation = TransformFragment.GetTransform().GetLocation();
134       Объявляет — const uint8 LastIndex = ShortPath.NumPoints - 1;
137       Объявляет — const uint8 UpdatePointIndex = ShortPath.bPartialResult ? (ShortPath.NumPoints - ShortPath.NumPointsBeyondUpdate) : LastIndex;
140       Вызывает check(UpdatePointIndex >= 1)
143       Объявляет — uint8 ClosestSegmentIndex = 0;
144       Объявляет — float ClosestDistanceSquare = FLT_MAX;
145       Цикл — for (uint8 PointIndex = 0; PointIndex < UpdatePointIndex && PointIndex+1 <= LastIndex; PointIndex++)
148         Объявляет — const float DistanceSquared = FMath::PointDistToSegmentSquared(EntityLocation, ShortPath.Points[PointIndex].Position, ShortPath.Points[PointIndex+1].Position);
149         Если (DistanceSquared < ClosestDistanceSquare)
151           Записывает в ClosestDistanceSquare значение DistanceSquared
152           Записывает в ClosestSegmentIndex значение PointIndex
156       Объявляет — const FMassNavMeshPathPoint& PointA = ShortPath.Points[ClosestSegmentIndex];
157       Объявляет — const FMassNavMeshPathPoint& PointB = ShortPath.Points[ClosestSegmentIndex+1];
158       Объявляет — const float DistanceOnClosestSegment = FMath::Max(0.f, (EntityLocation - PointA.Position).Dot((PointB.Position - PointA.Position).GetSafeNormal()));
159       Объявляет — const float EntityProgress = ShortPath.Points[ClosestSegmentIndex].Distance.Get() + DistanceOnClosestSegment;
160       Записывает в MoveTarget.EntityDistanceToGoal значение FMath::Max(0.f, ShortPath.Points[UpdatePointIndex].Distance.Get() - EntityProgress)
162       Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
163         Вызывает UE_CVLOG_UELOG(bDisplayDebug, this, LogMassNavMeshNavigation, Verbose, TEXT("Entity [%s]   ProgressDistance: %.2f, UpdatePointIndex: %i, EntityDistanceToGoal: %.2f, bPartialResult: %i"), *Entity.DebugGetDescription(), ShortPath.MoveTargetProgressDistance, UpdatePointIndex, MoveTarget.EntityDistanceToGoal, ShortPath.bPartialResult)
166         Если (bDisplayDebug)
169           Объявляет — const FVector ZOffset(0,0,20);
170           Вызывает UE_VLOG_CIRCLE(this, LogMassNavMeshNavigation, Display, ShortPath.Points[UpdatePointIndex].Position + ZOffset, FVector(0,0,1), /*Radius*/10.f, FColor::Green, TEXT("%i"), UpdatePointIndex)
174           Объявляет — const float DistanceAB = FMath::Max(PointB.Distance.Get() - PointA.Distance.Get(), KINDA_SMALL_NUMBER);
175           Объявляет — const float T = (EntityProgress - ShortPath.Points[ClosestSegmentIndex].Distance.Get()) / DistanceAB;
176           Объявляет — const FVector ProjectedEntityPosition = FMath::Lerp(PointA.Position, PointB.Position, T);
177           Вызывает UE_VLOG_SEGMENT(this, LogMassNavMeshNavigation, Display, EntityLocation + ZOffset, ProjectedEntityPosition + ZOffset, FColor::Silver, TEXT(""))
178           Вызывает UE_VLOG_CIRCLE(this, LogMassNavMeshNavigation, Display, ProjectedEntityPosition + ZOffset, FVector(0,0,1), /*Radius*/10.f, FColor::Silver, TEXT(""))
183       Если (ShortPath.MoveTargetProgressDistance <= 0.0f)
186         Записывает в MoveTarget.Center значение ShortPath.Points[0].Position
187         Записывает в MoveTarget.Forward значение ShortPath.Points[0].Tangent.GetVector()
188         Записывает в MoveTarget.DistanceToGoal значение ShortPath.Points[UpdatePointIndex].Distance.Get()
190         Вызывает UE_CVLOG_UELOG(bDisplayDebug, this, LogMassNavMeshNavigation, Log, TEXT("Entity [%s]   before start of path. EntityDistanceToGoal: %.1f, DistanceToGoal: %.1f."), *Entity.DebugGetDescription(), MoveTarget.EntityDistanceToGoal, MoveTarget.DistanceToGoal)
196       Иначе
196         Если (ShortPath.MoveTargetProgressDistance <= ShortPath.Points[UpdatePointIndex].Distance.Get())
199           Объявляет — uint8 PointIndex = 0;
200           Цикл с условием — while (PointIndex < (ShortPath.NumPoints - 2))
202             Объявляет — const FMassNavMeshPathPoint& NextPoint = ShortPath.Points[PointIndex + 1];
203             Если (ShortPath.MoveTargetProgressDistance <= NextPoint.Distance.Get())
205               Выходит из ближайшего цикла или switch — break;
207             Операция — PointIndex++
209           Объявляет — const FMassNavMeshPathPoint& CurrPoint = ShortPath.Points[PointIndex];
210           Объявляет — const FMassNavMeshPathPoint& NextPoint = ShortPath.Points[PointIndex + 1];
212           Объявляет — const float SegmentDistanceDelta = FMath::Max(NextPoint.Distance.Get() - CurrPoint.Distance.Get(), KINDA_SMALL_NUMBER);
213           Объявляет — const float T = (ShortPath.MoveTargetProgressDistance - CurrPoint.Distance.Get()) / SegmentDistanceDelta;
216           Записывает в MoveTarget.Center значение FMath::Lerp(CurrPoint.Position, NextPoint.Position, T)
217           Записывает в MoveTarget.Forward значение FMath::Lerp(CurrPoint.Tangent.GetVector(), NextPoint.Tangent.GetVector(), T).GetSafeNormal()
218           Записывает в MoveTarget.DistanceToGoal значение ShortPath.Points[UpdatePointIndex].Distance.Get() - FMath::Lerp(CurrPoint.Distance.Get(), NextPoint.Distance.Get(), T)
220           Вызывает UE_CVLOG_UELOG(bDisplayDebug, this, LogMassNavMeshNavigation, Verbose, TEXT("Entity [%s]   Distance to goal on short path: %.1f."), *Entity.DebugGetDescription(), MoveTarget.DistanceToGoal)
223           Если (!ShortPath.bPartialResult)
226             Вызывает UE_CVLOG_UELOG(bDisplayDebug, this, LogMassNavMeshNavigation, Log, TEXT("Entity [%s]   Waiting to reach the end of path."), *Entity.DebugGetDescription())
229             Вызывает CheckEndOfPathReached(ShortPath, EntityLocation, UpdatePointIndex, Entity, bDisplayDebug)
232         Иначе
235           Записывает в MoveTarget.Center значение ShortPath.Points[UpdatePointIndex].Position
236           Записывает в MoveTarget.Forward значение ShortPath.Points[UpdatePointIndex].Tangent.GetVector()
237           Записывает в MoveTarget.DistanceToGoal значение 0.f
239           Если (ShortPath.bPartialResult)
241             Вызывает UE_CVLOG_UELOG(bDisplayDebug, this, LogMassNavMeshNavigation, Log, TEXT("Entity [%s]   Finished path follow on short path."), *Entity.DebugGetDescription())
244             Записывает в ShortPath.bDone значение true
246           Иначе
249             Вызывает UE_CVLOG_UELOG(bDisplayDebug, this, LogMassNavMeshNavigation, Log, TEXT("Entity [%s]   Waiting to reach the end of path."), *Entity.DebugGetDescription())
252             Вызывает CheckEndOfPathReached(ShortPath, EntityLocation, UpdatePointIndex, Entity, bDisplayDebug)
257     Объявляет — const bool bIsDone = ShortPath.IsDone();
260     Если (!bWasDone && bIsDone)
262       Вызывает UE_CVLOG_UELOG(bDisplayDebug, this, LogMassNavMeshNavigation, Log, TEXT("Entity [%s]   Signaling 'path done'."), *Entity.DebugGetDescription())
263       Вызывает EntitiesToSignalPathDone.Add(Entity)
266     Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
267       Если (bDisplayDebug)
269         Объявляет — const FColor EntityColor = UE::Mass::Debug::GetEntityDebugColor(Entity);
271         Объявляет — const FVector ZOffset(0,0,10);
272         Объявляет — FLinearColor MixColor(EntityColor);
273         Обновляет MixColor операцией += с FColor::White
274         Обновляет MixColor операцией /= с 2
275         Объявляет — const FColor LightEntityColor = MixColor.ToFColorSRGB();
277         Объявляет — FLinearColor BorderMixColor(EntityColor);
278         Обновляет BorderMixColor операцией += с FColor::Black
279         Обновляет BorderMixColor операцией /= с 2
280         Объявляет — const FColor DarkEntityColor = BorderMixColor.ToFColorSRGB();
283         Цикл — for (uint8 PointIndex = 0; PointIndex < ShortPath.NumPoints - 1; PointIndex++)
285           Объявляет — const FMassNavMeshPathPoint& CurrPoint = ShortPath.Points[PointIndex];
286           Объявляет — const FMassNavMeshPathPoint& NextPoint = ShortPath.Points[PointIndex + 1];
287           Вызывает UE_VLOG_SEGMENT_THICK(this, LogMassNavMeshNavigation, Display, CurrPoint.Position + ZOffset, NextPoint.Position + ZOffset, EntityColor, /*Thickness*/3, TEXT(""))
288           Вызывает UE_VLOG_SEGMENT_THICK(this, LogMassNavMeshNavigation, Display, CurrPoint.Left + ZOffset, NextPoint.Left + ZOffset, DarkEntityColor, /*Thickness*/2, TEXT(""))
289           Вызывает UE_VLOG_SEGMENT_THICK(this, LogMassNavMeshNavigation, Display, CurrPoint.Right + ZOffset, NextPoint.Right + ZOffset, DarkEntityColor, /*Thickness*/2, TEXT(""))
293         Цикл — for (uint8 PointIndex = 0; PointIndex < ShortPath.NumPoints; PointIndex++)
295           Объявляет — const FMassNavMeshPathPoint& CurrPoint = ShortPath.Points[PointIndex];
296           Вызывает UE_VLOG_CIRCLE(this, LogMassNavMeshNavigation, Display, CurrPoint.Position + ZOffset, FVector(0,0,1), /*Radius*/4.f, EntityColor, TEXT("%i"), PointIndex)
300         Цикл — for (uint8 PointIndex = 0; PointIndex < ShortPath.NumPoints; PointIndex++)
302           Объявляет — const FMassNavMeshPathPoint& CurrPoint = ShortPath.Points[PointIndex];
303           Объявляет — const FVector CurrBase = CurrPoint.Position + ZOffset + FVector(0,0,1);
304           Вызывает UE_VLOG_SEGMENT_THICK(this, LogMassNavMeshNavigation, Verbose, CurrBase, CurrBase + CurrPoint.Tangent.GetVector() * 100.0f, LightEntityColor, /*Thickness*/1, TEXT(""))
308         Объявляет — constexpr float Radius = 20.f;
309         Вызывает UE_VLOG_CIRCLE(this, LogMassNavMeshNavigation, Display, MoveTarget.Center + ZOffset, FVector(0,0,1), Radius, LightEntityColor, TEXT("IntentAtGoal: %s"), *UEnum::GetDisplayValueAsText(MoveTarget.IntentAtGoal).ToString())
313         Если (!ShortPath.bPartialResult)
315           Объявляет — const float EndRadius = ShortPath.EndReachedDistance;
316           Вызывает UE_VLOG_WIRECIRCLE(this, LogMassNavMeshNavigation, Display, ShortPath.Points[ShortPath.NumPoints-1].Position + ZOffset, FVector(0,0,1), EndRadius, FColor::Black, TEXT("End"))
```

<a id="sym-29394"></a>

## UMassNavMeshNavigationTrait::BuildTemplate

Plugins/AI/MassAI/Source/MassNavMeshNavigation/Private/MassNavMeshNavigationTrait.cpp, строка 12 · function

```
void UMassNavMeshNavigationTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

AST · строки 12–23

```
14 Вызывает BuildContext.RequireFragment<FMassMoveTargetFragment>()
16 Вызывает BuildContext.AddFragment<FAgentRadiusFragment>()
17 Вызывает BuildContext.AddFragment<FAgentHeightFragment>()
19 Вызывает BuildContext.AddFragment<FMassNavMeshCachedPathFragment>()
20 Вызывает BuildContext.AddFragment<FMassNavMeshShortPathFragment>()
22 Вызывает BuildContext.AddFragment<FMassNavMeshBoundaryFragment>()
```

<a id="sym-29395"></a>

## DEFINE_LOG_CATEGORY

Plugins/AI/MassAI/Source/MassNavMeshNavigation/Private/MassNavMeshNavigationTypes.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogMassNavMeshNavigation)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-29396"></a>

## UE::MassNavigation::ActivateActionStand

Plugins/AI/MassAI/Source/MassNavMeshNavigation/Private/MassNavMeshNavigationUtils.cpp, строка 11 · function

```
bool UE::MassNavigation::ActivateActionStand(const UObject * Requester,const FMassEntityHandle Entity,const float DesiredSpeed,FMassMoveTargetFragment & InOutMoveTarget,FMassNavMeshShortPathFragment & OutShortPath)
```

AST · строки 11–34

```
17 Вызывает OutShortPath.Reset()
18 Записывает в InOutMoveTarget.DistanceToGoal значение 0.f
19 Записывает в InOutMoveTarget.EntityDistanceToGoal значение FMassMoveTargetFragment::UnsetDistance
20 Вызывает InOutMoveTarget.DesiredSpeed.Set(0.f)
22 Если (!ensureMsgf(InOutMoveTarget.GetCurrentAction() == EMassMovementAction::Stand, TEXT("Expecting action 'Stand': Invalid action %s."), *UEnum::GetDisplayValueAsText(InOutMoveTarget.GetCurrentAction()).ToString()))
25   Возвращает false
28 Записывает в InOutMoveTarget.IntentAtGoal значение EMassMovementAction::Stand
29 Вызывает InOutMoveTarget.DesiredSpeed.Set(DesiredSpeed)
31 Вызывает UE_VLOG_UELOG(Requester, LogMassNavigation, Log, TEXT("Entity [%s] successfully requested %s."), *Entity.DebugGetDescription(), *InOutMoveTarget.ToString())
33 Возвращает true
```

<a id="sym-29397"></a>

## UE::MassNavigation::ActivateActionAnimate

Plugins/AI/MassAI/Source/MassNavMeshNavigation/Private/MassNavMeshNavigationUtils.cpp, строка 36 · function

```
bool UE::MassNavigation::ActivateActionAnimate(const UObject * Requester,const FMassEntityHandle Entity,FMassMoveTargetFragment & MoveTarget)
```

AST · строки 36–54

```
40 Записывает в MoveTarget.DistanceToGoal значение 0.f
41 Записывает в MoveTarget.EntityDistanceToGoal значение FMassMoveTargetFragment::UnsetDistance
42 Вызывает MoveTarget.DesiredSpeed.Set(0.f)
44 Если (!ensureMsgf(MoveTarget.GetCurrentAction() == EMassMovementAction::Animate, TEXT("Expecting action 'Animate': Invalid action %u"), EnumToUnderlyingType(MoveTarget.GetCurrentAction())))
46   Возвращает false
49 Записывает в MoveTarget.IntentAtGoal значение EMassMovementAction::Stand
51 Вызывает UE_VLOG_UELOG(Requester, LogMassNavigation, Log, TEXT("Entity [%s] successfully requested %s"), *Entity.DebugGetDescription(), *MoveTarget.ToString())
53 Возвращает true
```

<a id="sym-29398"></a>

## IMassNavMeshNavigationModule::Get

Plugins/AI/MassAI/Source/MassNavMeshNavigation/Public/IMassNavMeshNavigationModule.h, строка 24 · function

```
IMassNavMeshNavigationModule & IMassNavMeshNavigationModule::Get()
```

Границы Ctags · строки 24–27

```
26 Возвращает FModuleManager::LoadModuleChecked<IMassNavMeshNavigationModule>( "MassNavMeshNavigation" )
```

<a id="sym-29399"></a>

## IMassNavMeshNavigationModule::IsAvailable

Plugins/AI/MassAI/Source/MassNavMeshNavigation/Public/IMassNavMeshNavigationModule.h, строка 34 · function

```
bool IMassNavMeshNavigationModule::IsAvailable()
```

AST · строки 34–37

```
36 Возвращает FModuleManager::Get().IsModuleLoaded( "MassNavMeshNavigation" )
```

<a id="sym-29400"></a>

## UMassNavMeshNavigationBoundaryProcessor::UMassNavMeshNavigationBoundaryProcessor

Plugins/AI/MassAI/Source/MassNavMeshNavigation/Public/MassNavMeshNavigationBoundaryProcessor.h, строка 18 · prototype

```
UE_API UMassNavMeshNavigationBoundaryProcessor::UMassNavMeshNavigationBoundaryProcessor()
```

[Разбор связанной реализации](symbols-0030.md#sym-29379)

<a id="sym-29401"></a>

## UMassNavMeshNavigationBoundaryProcessor::ConfigureQueries

Plugins/AI/MassAI/Source/MassNavMeshNavigation/Public/MassNavMeshNavigationBoundaryProcessor.h, строка 21 · prototype

```
UE_API void UMassNavMeshNavigationBoundaryProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0030.md#sym-29380)

<a id="sym-29402"></a>

## UMassNavMeshNavigationBoundaryProcessor::Execute

Plugins/AI/MassAI/Source/MassNavMeshNavigation/Public/MassNavMeshNavigationBoundaryProcessor.h, строка 22 · prototype

```
UE_API void UMassNavMeshNavigationBoundaryProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0030.md#sym-29381)

<a id="sym-29403"></a>

## FMassNavMeshShortPathFragment::FMassNavMeshShortPathFragment

Plugins/AI/MassAI/Source/MassNavMeshNavigation/Public/MassNavMeshNavigationFragments.h, строка 44 · prototype

```
FMassNavMeshShortPathFragment::FMassNavMeshShortPathFragment()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-29404"></a>

## FMassNavMeshShortPathFragment::Reset

Plugins/AI/MassAI/Source/MassNavMeshNavigation/Public/MassNavMeshNavigationFragments.h, строка 52 · function

```
void FMassNavMeshShortPathFragment::Reset()
```

AST · строки 52–61

```
54 Записывает в MoveTargetProgressDistance значение 0.f
55 Записывает в EndReachedDistance значение 20.f
56 Записывает в NumPoints значение 0
57 Записывает в EndOfPathIntent значение EMassMovementAction::Stand
58 Записывает в bPartialResult значение false
59 Записывает в bDone значение false
60 Записывает в bInitialized значение false
```

<a id="sym-29405"></a>

## FMassNavMeshShortPathFragment::IsDone

Plugins/AI/MassAI/Source/MassNavMeshNavigation/Public/MassNavMeshNavigationFragments.h, строка 64 · function

```
bool FMassNavMeshShortPathFragment::IsDone() const
```

AST · строки 64–67

```
66 Возвращает NumPoints == 0 || bDone
```

<a id="sym-29406"></a>

## FMassNavMeshShortPathFragment::RequestShortPath

Plugins/AI/MassAI/Source/MassNavMeshNavigation/Public/MassNavMeshNavigationFragments.h, строка 70 · prototype

```
UE_API bool FMassNavMeshShortPathFragment::RequestShortPath(const TSharedPtr<FNavCorridor> & InCorridor,const int32 InNavCorridorStartIndex,const uint8 InNumLeadingPoints,const float InEndReachedDistance)
```

[Разбор связанной реализации](symbols-0030.md#sym-29383)

Комментарий исходника

```
Fill Points from Corridor.
```

<a id="sym-29407"></a>

## UMassNavMeshPathFollowProcessor::UMassNavMeshPathFollowProcessor

Plugins/AI/MassAI/Source/MassNavMeshNavigation/Public/MassNavMeshNavigationProcessors.h, строка 21 · prototype

```
UE_API UMassNavMeshPathFollowProcessor::UMassNavMeshPathFollowProcessor()
```

[Разбор связанной реализации](symbols-0030.md#sym-29388)

<a id="sym-29408"></a>

## UMassNavMeshPathFollowProcessor::ConfigureQueries

Plugins/AI/MassAI/Source/MassNavMeshNavigation/Public/MassNavMeshNavigationProcessors.h, строка 23 · prototype

```
UE_API void UMassNavMeshPathFollowProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0030.md#sym-29390)

<a id="sym-29409"></a>

## UMassNavMeshPathFollowProcessor::InitializeInternal

Plugins/AI/MassAI/Source/MassNavMeshNavigation/Public/MassNavMeshNavigationProcessors.h, строка 24 · prototype

```
UE_API void UMassNavMeshPathFollowProcessor::InitializeInternal(UObject & Owner,const TSharedRef<FMassEntityManager> &)
```

[Разбор связанной реализации](symbols-0030.md#sym-29389)

<a id="sym-29410"></a>

## UMassNavMeshPathFollowProcessor::Execute

Plugins/AI/MassAI/Source/MassNavMeshNavigation/Public/MassNavMeshNavigationProcessors.h, строка 25 · prototype

```
UE_API void UMassNavMeshPathFollowProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0030.md#sym-29392)

<a id="sym-29411"></a>

## UMassNavMeshPathFollowProcessor::CheckEndOfPathReached

Plugins/AI/MassAI/Source/MassNavMeshNavigation/Public/MassNavMeshNavigationProcessors.h, строка 29 · prototype

```
void UMassNavMeshPathFollowProcessor::CheckEndOfPathReached(FMassNavMeshShortPathFragment & ShortPath,const FVector & EntityLocation,const uint8 EndPointIndex,const FMassEntityHandle & Entity,bool bDisplayDebug)
```

[Разбор связанной реализации](symbols-0030.md#sym-29391)

Комментарий исходника

```
Check if entity reached end of path and mark as done if threshold is met.
```

<a id="sym-29412"></a>

## UMassNavMeshNavigationTrait::BuildTemplate

Plugins/AI/MassAI/Source/MassNavMeshNavigation/Public/MassNavMeshNavigationTrait.h, строка 16 · prototype

```
UE_API void UMassNavMeshNavigationTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

[Разбор связанной реализации](symbols-0030.md#sym-29394)

<a id="sym-29413"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/AI/MassAI/Source/MassNavMeshNavigation/Public/MassNavMeshNavigationTypes.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMassNavMeshNavigation,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-29414"></a>

## UE::MassNavigation::ActivateActionStand

Plugins/AI/MassAI/Source/MassNavMeshNavigation/Public/MassNavMeshNavigationUtils.h, строка 14 · prototype

```
bool UE::MassNavigation::ActivateActionStand(const UObject * Requester,const FMassEntityHandle Entity,const float DesiredSpeed,FMassMoveTargetFragment & InOutMoveTarget,FMassNavMeshShortPathFragment & OutShortPath)
```

[Разбор связанной реализации](symbols-0030.md#sym-29396)

<a id="sym-29415"></a>

## UE::MassNavigation::ActivateActionAnimate

Plugins/AI/MassAI/Source/MassNavMeshNavigation/Public/MassNavMeshNavigationUtils.h, строка 17 · prototype

```
bool UE::MassNavigation::ActivateActionAnimate(const UObject * Requester,const FMassEntityHandle Entity,FMassMoveTargetFragment & MoveTarget)
```

[Разбор связанной реализации](symbols-0030.md#sym-29397)

<a id="sym-29416"></a>

## DEFINE_LOG_CATEGORY

Plugins/AI/MassAI/Source/MassNavigation/Private/MassAvoidanceProcessors.cpp, строка 24 · prototype

```
DEFINE_LOG_CATEGORY(LogAvoidance)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-29417"></a>

## DEFINE_LOG_CATEGORY

Plugins/AI/MassAI/Source/MassNavigation/Private/MassAvoidanceProcessors.cpp, строка 25 · prototype

```
DEFINE_LOG_CATEGORY(LogAvoidanceVelocities)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-29418"></a>

## DEFINE_LOG_CATEGORY

Plugins/AI/MassAI/Source/MassNavigation/Private/MassAvoidanceProcessors.cpp, строка 26 · prototype

```
DEFINE_LOG_CATEGORY(LogAvoidanceAgents)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-29419"></a>

## DEFINE_LOG_CATEGORY

Plugins/AI/MassAI/Source/MassNavigation/Private/MassAvoidanceProcessors.cpp, строка 27 · prototype

```
DEFINE_LOG_CATEGORY(LogAvoidanceObstacles)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-29420"></a>

## UE::MassAvoidance::FindCloseObstacles

Plugins/AI/MassAI/Source/MassNavigation/Private/MassAvoidanceProcessors.cpp, строка 53 · function

```
void UE::MassAvoidance::FindCloseObstacles(const FVector & Center,const FVector::FReal SearchRadius,const FNavigationObstacleHashGrid2D & AvoidanceObstacleGrid,TArray<FMassNavigationObstacleItem,TFixedAllocator<MaxObstacleResults>> & OutCloseEntities,const int32 MaxResults)
```

AST · строки 53–112

```
56 Вызывает OutCloseEntities.Reset()
57 Объявляет — const FVector Extent(SearchRadius, SearchRadius, 0.);
58 Объявляет — const FBox QueryBox = FBox(Center - Extent, Center + Extent);
60 Операция — struct FSortingCell { int32 X; int32 Y; int32 Level; FVector::FReal SqDist; }
67 Объявляет — TArray<FSortingCell, TInlineAllocator<64>> Cells;
68 Объявляет — const FVector QueryCenter = QueryBox.GetCenter();
70 Цикл — for (int32 Level = 0; Level < AvoidanceObstacleGrid.NumLevels; Level++)
72   Объявляет — const FVector::FReal CellSize = AvoidanceObstacleGrid.GetCellSize(Level);
73   Объявляет — const FNavigationObstacleHashGrid2D::FCellRect Rect = AvoidanceObstacleGrid.CalcQueryBounds(QueryBox, Level);
76   Цикл — for (int64 Y = Rect.MinY; Y <= Rect.MaxY; Y++)
78     Цикл — for (int64 X = Rect.MinX; X <= Rect.MaxX; X++)
80       Объявляет — const FVector::FReal CenterX = (X + 0.5) * CellSize;
81       Объявляет — const FVector::FReal CenterY = (Y + 0.5) * CellSize;
82       Объявляет — const FVector::FReal DX = CenterX - QueryCenter.X;
83       Объявляет — const FVector::FReal DY = CenterY - QueryCenter.Y;
84       Объявляет — const FVector::FReal SqDist = DX * DX + DY * DY;
85       Объявляет — FSortingCell SortCell;
86       Записывает в SortCell.X значение X
87       Записывает в SortCell.Y значение Y
88       Записывает в SortCell.Level значение Level
89       Записывает в SortCell.SqDist значение SqDist
90       Вызывает Cells.Add(SortCell)
95 Вызывает Cells.Sort([](const FSortingCell& A, const FSortingCell& B) { return A.SqDist < B.SqDist; })
97 Перебор — for (const FSortingCell& SortedCell : Cells)
99   Если (const FNavigationObstacleHashGrid2D::FCell* Cell = AvoidanceObstacleGrid.FindCell(SortedCell.X, SortedCell.Y, SortedCell.Level))
101     Объявляет — const TSparseArray<FNavigationObstacleHashGrid2D::FItem>& Items = AvoidanceObstacleGrid.GetItems();
102     Цикл — for (int32 Idx = Cell->First; Idx != INDEX_NONE; Idx = Items[Idx].Next)
104       Вызывает OutCloseEntities.Add(Items[Idx].ID)
105       Если (OutCloseEntities.Num() >= MaxResults)
107         Завершает вызов без значения
```

<a id="sym-29421"></a>

## UE::MassAvoidance::FindCloseObstacles::__anon683177db0102

Plugins/AI/MassAI/Source/MassNavigation/Private/MassAvoidanceProcessors.cpp, строка 95 · function

```
UE::MassAvoidance::FindCloseObstacles::__anon683177db0102(const FSortingCell& A, const FSortingCell& B)
```

Лямбда AST · строки 95–95

```
95 Захват лямбды — []
95 Возвращает A.SqDist < B.SqDist
```

<a id="sym-29422"></a>

## UE::MassAvoidance::ComputeClosestPointOfApproach

Plugins/AI/MassAI/Source/MassNavigation/Private/MassAvoidanceProcessors.cpp, строка 115 · function

```
FVector::FReal UE::MassAvoidance::ComputeClosestPointOfApproach(const FVector2D Pos,const FVector2D Vel,const FVector::FReal Rad,const FVector2D SegStart,const FVector2D SegEnd,const FVector::FReal TimeHoriz)
```

AST · строки 115–146

```
117 Объявляет — const FVector2D SegDir = SegEnd - SegStart;
118 Объявляет — const FVector2D RelPos = Pos - SegStart;
119 Объявляет — const FVector::FReal VelSq = FVector2D::DotProduct(Vel, Vel);
120 Объявляет — const FVector::FReal SegDirSq = FVector2D::DotProduct(SegDir, SegDir);
121 Объявляет — const FVector::FReal DirVelSq = FVector2D::DotProduct(SegDir, Vel);
122 Объявляет — const FVector::FReal DirRelPosSq = FVector2D::DotProduct(SegDir, RelPos);
123 Объявляет — const FVector::FReal VelRelPosSq = FVector2D::DotProduct(Vel, RelPos);
124 Объявляет — const FVector::FReal RelPosSq = FVector2D::DotProduct(RelPos, RelPos);
125 Объявляет — const FVector::FReal A = SegDirSq * VelSq - DirVelSq * DirVelSq;
126 Объявляет — const FVector::FReal B = SegDirSq * VelRelPosSq - DirRelPosSq * DirVelSq;
127 Объявляет — const FVector::FReal C = SegDirSq * RelPosSq - DirRelPosSq * DirRelPosSq - FMath::Square(Rad) * SegDirSq;
128 Объявляет — const FVector::FReal H = FMath::Max(0., B*B - A*C);
129 Объявляет — const FVector::FReal T = FMath::Abs(A) > SMALL_NUMBER ? (-B - FMath::Sqrt(H)) / A : 0.;
130 Объявляет — const FVector::FReal Y = DirRelPosSq + T * DirVelSq;
132 Если (Y > 0. && Y < SegDirSq)
134   Возвращает FMath::Clamp(T, 0., TimeHoriz)
136 Иначе
139   Объявляет — const FVector2D CapRelPos = (Y <= 0.) ? RelPos : Pos - SegEnd;
140   Объявляет — const FVector::FReal Cb = FVector2D::DotProduct(Vel, CapRelPos);
141   Объявляет — const FVector::FReal Cc = FVector2D::DotProduct(CapRelPos, CapRelPos) - FMath::Square(Rad);
142   Объявляет — const FVector::FReal Ch = FMath::Max(0., Cb * Cb - VelSq * Cc);
143   Объявляет — const FVector::FReal T1 = VelSq > SMALL_NUMBER ? (-Cb - FMath::Sqrt(Ch)) / VelSq : 0.;
144   Возвращает FMath::Clamp(T1, 0., TimeHoriz)
```

<a id="sym-29423"></a>

## UE::MassAvoidance::ComputeClosestPointOfApproach

Plugins/AI/MassAI/Source/MassNavigation/Private/MassAvoidanceProcessors.cpp, строка 148 · function

```
FVector::FReal UE::MassAvoidance::ComputeClosestPointOfApproach(const FVector RelPos,const FVector RelVel,const FVector::FReal TotalRadius,const FVector::FReal TimeHoriz)
```

AST · строки 148–159

```
151 Объявляет — const FVector::FReal A = FVector::DotProduct(RelVel, RelVel);
152 Объявляет — const FVector::FReal Inv2A = A > SMALL_NUMBER ? 1. / (2. * A) : 0.;
153 Объявляет — const FVector::FReal B = FMath::Min(0., 2. * FVector::DotProduct(RelVel, RelPos));
154 Объявляет — const FVector::FReal C = FVector::DotProduct(RelPos, RelPos) - FMath::Square(TotalRadius);
156 Объявляет — const FVector::FReal Discr = FMath::Sqrt(FMath::Max(0., B * B - 4. * A * C));
157 Объявляет — const FVector::FReal T = (-B - Discr) * Inv2A;
158 Возвращает FMath::Clamp(T, 0., TimeHoriz)
```

<a id="sym-29424"></a>

## UE::MassAvoidance::DebugDrawVelocity

Plugins/AI/MassAI/Source/MassNavigation/Private/MassAvoidanceProcessors.cpp, строка 215 · function

```
void UE::MassAvoidance::DebugDrawVelocity(const FDebugContext & Context,const FVector & Start,const FVector & End,const FColor & Color)
```

AST · строки 215–244

```
218 Если (!Context.ShouldLogEntity())
220   Завершает вызов без значения
223 Объявляет — constexpr float Thickness = 3.f;
224 Объявляет — constexpr FVector::FReal Pointyness = 1.8;
225 Объявляет — const FVector Line = End - Start;
226 Объявляет — const FVector UnitV = Line.GetSafeNormal();
227 Объявляет — const FVector Perp = FVector::CrossProduct(UnitV, FVector::UpVector);
228 Объявляет — const FVector Left = Perp - (Pointyness * UnitV);
229 Объявляет — const FVector Right = -Perp - (Pointyness * UnitV);
230 Объявляет — const FVector::FReal HeadSize = 0.08 * Line.Size();
231 Объявляет — const UObject* LogOwner = Context.GetLogOwner();
232 Вызывает UE_VLOG_SEGMENT_THICK(LogOwner, Context.Category, Log, Start, End, Color, (int16)Thickness, TEXT(""))
233 Вызывает UE_VLOG_SEGMENT_THICK(LogOwner, Context.Category, Log, End, End + HeadSize * Left, Color, (int16)Thickness, TEXT(""))
234 Вызывает UE_VLOG_SEGMENT_THICK(LogOwner, Context.Category, Log, End, End + HeadSize * Right, Color, (int16)Thickness, TEXT(""))
235 Вызывает UE_VLOG_SEGMENT_THICK(LogOwner, Context.Category, Log, End + HeadSize * Left, End + HeadSize * Right, Color, (int16)Thickness, TEXT(""))
237 Если (UseDrawDebugHelper() && Context.World)
239   Вызывает DrawDebugLine(Context.World, Start, End, Color, /*bPersistent=*/ false, /*LifeTime =*/ -1.f, /*DepthPriority =*/ 0, Thickness)
240   Вызывает DrawDebugLine(Context.World, End, End + HeadSize * Left, Color, /*bPersistent=*/ false, /*LifeTime =*/ -1.f, /*DepthPriority =*/ 0, Thickness)
241   Вызывает DrawDebugLine(Context.World, End, End + HeadSize * Right, Color, /*bPersistent=*/ false, /*LifeTime =*/ -1.f, /*DepthPriority =*/ 0, Thickness)
242   Вызывает DrawDebugLine(Context.World, End + HeadSize * Left, End + HeadSize * Right, Color, /*bPersistent=*/ false, /*LifeTime =*/ -1.f, /*DepthPriority =*/ 0, Thickness)
```

<a id="sym-29425"></a>

## UE::MassAvoidance::DebugDrawForce

Plugins/AI/MassAI/Source/MassNavigation/Private/MassAvoidanceProcessors.cpp, строка 246 · function

```
void UE::MassAvoidance::DebugDrawForce(const FDebugContext & Context,const FVector & Start,const FVector & End,const FColor & Color,const float Thickness,const FString & Text=FString ())
```

Передаёт управление DebugDrawArrow с аргументами Context, Start, End, Color, /*HeadSize*/4.f, Thickness, Text. Сам вызов записан как отдельная инструкция.

AST · строки 246–249

```
248 Вызывает DebugDrawArrow(Context, Start, End, Color, /*HeadSize*/4.f, Thickness, Text)
```

<a id="sym-29426"></a>

## UE::MassAvoidance::DebugDrawSummedForce

Plugins/AI/MassAI/Source/MassNavigation/Private/MassAvoidanceProcessors.cpp, строка 251 · function

```
void UE::MassAvoidance::DebugDrawSummedForce(const FDebugContext & Context,const FVector & Start,const FVector & End,const FColor & Color)
```

AST · строки 251–254

```
253 Вызывает DebugDrawArrow(Context, Start + FVector(0.,0.,1.), End + FVector(0., 0., 1.), Color, /*HeadSize*/8.f, SummedForcesThickness)
```

<a id="sym-29427"></a>

## UE::MassAvoidance::DebugDrawHitPosition

Plugins/AI/MassAI/Source/MassNavigation/Private/MassAvoidanceProcessors.cpp, строка 256 · function

```
void UE::MassAvoidance::DebugDrawHitPosition(const FDebugContext & Context,const FVector & Location,const FVector & Velocity,const FVector::FReal CPA,const FVector::FReal Radius,const FColor Color)
```

AST · строки 256–272

```
259 Если (!Context.ShouldLogEntity())
261   Завершает вызов без значения
264 Объявляет — const FVector HitPosition = Location + (Velocity * CPA);
265 Объявляет — const FVector LeftOffset = Radius * UE::MassNavigation::GetLeftDirection(Velocity.GetSafeNormal(), FVector::UpVector);
266 Вызывает UE::MassAvoidance::DebugDrawLine(Context, Location + UE::MassAvoidance::DebugAgentHeightOffset + LeftOffset, HitPosition + UE::MassAvoidance::DebugAgentHeightOffset + LeftOffset, Color, /*Thickness*/1.5f)
268 Вызывает UE::MassAvoidance::DebugDrawLine(Context, Location + UE::MassAvoidance::DebugAgentHeightOffset - LeftOffset, HitPosition + UE::MassAvoidance::DebugAgentHeightOffset - LeftOffset, Color, /*Thickness*/1.5f)
270 Вызывает UE::MassAvoidance::DebugDrawCylinder(Context, HitPosition, HitPosition + UE::MassAvoidance::DebugAgentHeightOffset, Radius, Color)
```

<a id="sym-29428"></a>

## UMassMovingAvoidanceProcessor::UMassMovingAvoidanceProcessor

Plugins/AI/MassAI/Source/MassNavigation/Private/MassAvoidanceProcessors.cpp, строка 282 · function

```
UMassMovingAvoidanceProcessor::UMassMovingAvoidanceProcessor()
```

AST · строки 282–289

```
283 Инициализирует — : EntityQuery(*this)
285 Записывает в bAutoRegisterWithProcessingPhases значение true
286 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
287 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::Avoidance
288 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::LOD)
```

<a id="sym-29429"></a>

## UMassMovingAvoidanceProcessor::ConfigureQueries

Plugins/AI/MassAI/Source/MassNavigation/Private/MassAvoidanceProcessors.cpp, строка 291 · function

```
void UMassMovingAvoidanceProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 291–319

```
293 Вызывает EntityQuery.AddRequirement<FMassForceFragment>(EMassFragmentAccess::ReadWrite)
294 Вызывает EntityQuery.AddRequirement<FMassDesiredMovementFragment>(EMassFragmentAccess::ReadWrite, EMassFragmentPresence::Optional)
295 Вызывает EntityQuery.AddRequirement<FMassNavigationEdgesFragment>(EMassFragmentAccess::ReadOnly)
296 Вызывает EntityQuery.AddRequirement<FMassMoveTargetFragment>(EMassFragmentAccess::ReadOnly)
297 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
298 Вызывает EntityQuery.AddRequirement<FMassVelocityFragment>(EMassFragmentAccess::ReadOnly)
299 Вызывает EntityQuery.AddRequirement<FAgentRadiusFragment>(EMassFragmentAccess::ReadOnly)
300 Вызывает EntityQuery.AddRequirement<FMassAvoidanceEntitiesToIgnoreFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
301 Вызывает EntityQuery.AddTagRequirement<FMassMediumLODTag>(EMassFragmentPresence::None)
302 Вызывает EntityQuery.AddTagRequirement<FMassLowLODTag>(EMassFragmentPresence::None)
303 Вызывает EntityQuery.AddTagRequirement<FMassOffLODTag>(EMassFragmentPresence::None)
304 Вызывает EntityQuery.AddTagRequirement<FMassAvoidancePreventBackwardMovementTag>(EMassFragmentPresence::Optional)
305 Вызывает EntityQuery.AddConstSharedRequirement<FMassMovingAvoidanceParameters>(EMassFragmentPresence::All)
306 Вызывает EntityQuery.AddConstSharedRequirement<FMassMovementParameters>(EMassFragmentPresence::All)
307 Вызывает EntityQuery.AddSubsystemRequirement<UMassNavigationSubsystem>(EMassFragmentAccess::ReadOnly)
310 Вызывает EntityQuery.AddIndirectFragmentRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
311 Вызывает EntityQuery.AddIndirectFragmentRequirement<FMassVelocityFragment>(EMassFragmentAccess::ReadOnly)
312 Вызывает EntityQuery.AddIndirectFragmentRequirement<FMassMoveTargetFragment>(EMassFragmentAccess::ReadOnly)
313 Вызывает EntityQuery.AddIndirectFragmentRequirement<FMassAvoidanceColliderFragment>(EMassFragmentAccess::ReadOnly)
314 Вызывает EntityQuery.AddIndirectFragmentRequirement<FAgentRadiusFragment>(EMassFragmentAccess::ReadOnly)
316 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
317   Вызывает EntityQuery.DebugEnableEntityOwnerLogging()
```

<a id="sym-29430"></a>

## UMassMovingAvoidanceProcessor::Execute

Plugins/AI/MassAI/Source/MassNavigation/Private/MassAvoidanceProcessors.cpp, строка 321 · function

```
void UMassMovingAvoidanceProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 321–1103

```
323 Вызывает QUICK_SCOPE_CYCLE_COUNTER(UMassMovingAvoidanceProcessor)
325 Объявляет — UWorld* DebugDrawWorld = UE::Mass::Debug::GetDebugDrawWorld(Context);
326 Объявляет — UWorld* World = Context.GetWorld();
327 Вызывает check(World)
328 Объявляет — const double CurrentTime = World->GetTimeSeconds();
329 Объявляет — const float DeltaTime = Context.GetDeltaTimeSeconds();
331 Вызывает EntityQuery.ForEachEntityChunk(Context, [FallbackLogOwner = this, &EntityManager, DebugDrawWorld, CurrentTime, DeltaTime](FMassExecutionContext& Context) { const UMassNavigationSubsystem* NavigationSubsystem = Context.GetSubsystem<UMassNavigationSubsystem>(); if (!NavigationSubsystem) { return; } const TArrayView<FMassForceFragment> ForceList = Context.GetMutableFragmentView<FMassForceFragment>(); const TArrayView<FMassDesiredMovementFragment> DesiredMovementList = Context.GetMutableFragmentView<FMassDesiredMovementFragment>(); const bool bHasDesiredMovementFragments = !DesiredMovementList.IsEmpty(); const TConstArrayView<FMassNavigationEdgesFragment> NavEdgesList = Context.GetFragmentView<FMassNavigationEdgesFragment>(); const TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>(); const TConstArrayView<FMassVelocityFragment> VelocityList = Context.GetFragmentView<FMassVelocityFragment>(); const TConstArrayView<FAgentRadiusFragment> RadiusList = Context.GetFragmentView<FAgentRadiusFragment>(); const TConstArrayView<FMassAvoidanceEntitiesToIgnoreFragment> EntitiesToIgnoreList = Context.GetFragmentView<FMassAvoidanceEntitiesToIgnoreFragment>(); const TConstArrayView<FMassMoveTargetFragment> MoveTargetList = Context.GetFragmentView<FMassMoveTargetFragment>(); const FMassMovingAvoidanceParameters& MovingAvoidanceParams = Context.GetConstSharedFragment<FMassMovingAvoidanceParameters>(); const FMassMovementParameters& MovementParams = Context.GetConstSharedFragment<FMassMovementParameters>(); const bool bPreventBackwardMovement = Context.DoesArchetypeHaveTag<FMassAvoidancePreventBackwardMovementTag>(); const FVector::FReal InvPredictiveAvoidanceTime = 1. / MovingAvoidanceParams.PredictiveAvoidanceTime; const FVector::FReal InvEnvironmentPredictiveAvoidanceTime = 1. / MovingAvoidanceParams.EnvironmentPredictiveAvoidanceTime; // Arrays used to store close obstacles TArray<FMassNavigationObstacleItem, TFixedAllocator<UE::MassAvoidance::MaxObstacleResults>> CloseEntities; // Used for storing sorted list or nearest obstacles. struct FSortedObstacle { FVector LocationCached; FVector Forward; FMassNavigationObstacleItem ObstacleItem; FVector::FReal SqDist; }; TArray<FSortedObstacle, TFixedAllocator<UE::MassAvoidance::MaxObstacleResults>> ClosestObstacles; // Potential contact between agent and environment. struct FEnvironmentContact { FVector Position = FVector::ZeroVector; FVector Normal = FVector::ZeroVector; FVector::FReal Distance = 0.; // Distance from agent center to contact position bool bAlongTheEdge = false; bool bBehindTheEdge = false; }; TArray<FEnvironmentContact, TInlineAllocator<16>> Contacts; // Describes collider to avoid, collected from neighbour obstacles. struct FCollider { FVector Location = FVector::ZeroVector; FVector Velocity = FVector::ZeroVector; float Radius = 0.f; bool bCanAvoid = true; bool bIsMoving = false; }; TArray<FCollider, TInlineAllocator<16>> Colliders; for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { // @todo: this check should eventually be part of the query (i.e. only handle moving agents). const FMassMoveTargetFragment& MoveTarget = MoveTargetList[EntityIt]; if (MoveTarget.GetCurrentAction() == EMassMovementAction::Animate || MoveTarget.GetCurrentAction() == EMassMovementAction::Stand) { continue; } FMassEntityHandle Entity = Context.GetEntity(EntityIt); const FMassNavigationEdgesFragment& NavEdges = NavEdgesList[EntityIt]; const FTransformFragment& Location = LocationList[EntityIt]; const FMassVelocityFragment& Velocity = VelocityList[EntityIt]; const FAgentRadiusFragment& RadiusFragment = RadiusList[EntityIt]; TConstArrayView<FMassEntityHandle> EntitiesToIgnore = EntitiesToIgnoreList.IsEmpty() ? TConstArrayView<FMassEntityHandle>() : EntitiesToIgnoreList[EntityIt].EntitiesToIgnore; FMassForceFragment& Force = ForceList[EntityIt]; // Smaller steering max accel makes the steering more "calm" but less opportunistic, may not find solution, or gets stuck. // Max contact accel should be quite a big bigger than steering so that collision response is firm. const FVector::FReal MaxSteerAccel = MovementParams.MaxAcceleration; const FVector::FReal MaximumSpeed = MovementParams.MaxSpeed; const FVector AgentLocation = Location.GetTransform().GetTranslation(); const FVector AgentVelocity = FVector(Velocity.Value.X, Velocity.Value.Y, 0.); const FVector::FReal AgentRadius = RadiusFragment.Radius; FVector SteeringForce = Force.Value; // Near start and end fades are used to subdue the avoidance at the start and end of the path. FVector::FReal NearStartFade = 1.; FVector::FReal NearEndFade = 1.; if (MoveTarget.GetPreviousAction() != EMassMovementAction::Move) { // Fade in avoidance when transitioning from other than move action. // I.e. the standing behavior may move the agents so close to each, // and that causes the separation to push them out quickly when avoidance is activated. NearStartFade = FMath::Min((CurrentTime - MoveTarget.GetCurrentActionStartTime()) / MovingAvoidanceParams.StartOfPathDuration, 1.); } if (MoveTarget.IntentAtGoal == EMassMovementAction::Stand) { // Estimate approach based on current desired speed. const FVector::FReal ApproachDistance = FMath::Max<FVector::FReal>(1., MovingAvoidanceParams.EndOfPathDuration * MoveTarget.DesiredSpeed.Get()); NearEndFade = FMath::Clamp(MoveTarget.DistanceToGoal / ApproachDistance, 0., 1.); } const FVector::FReal NearStartScaling = FMath::Lerp<FVector::FReal>(MovingAvoidanceParams.StartOfPathAvoidanceScale, 1., NearStartFade); const FVector::FReal NearEndScaling = FMath::Lerp<FVector::FReal>(MovingAvoidanceParams.EndOfPathAvoidanceScale, 1., NearEndFade); #if WITH_MASSGAMEPLAY_DEBUG const UE::MassAvoidance::FDebugContext BaseDebugContext(Context, FallbackLogOwner, LogAvoidance, DebugDrawWorld, Entity, EntityIt); const UE::MassAvoidance::FDebugContext VelocitiesDebugContext(Context, FallbackLogOwner, LogAvoidanceVelocities, DebugDrawWorld, Entity, EntityIt); const UE::MassAvoidance::FDebugContext ObstacleDebugContext(Context, FallbackLogOwner, LogAvoidanceObstacles, DebugDrawWorld, Entity, EntityIt); const UE::MassAvoidance::FDebugContext AgentDebugContext(Context, FallbackLogOwner, LogAvoidanceAgents, DebugDrawWorld, Entity, EntityIt); FColor EntityColor = FColor::White; if (BaseDebugContext.ShouldLogEntity(&EntityColor)) { // Draw agent const FString Text = FString::Printf(TEXT("%i"), Entity.Index); DebugDrawCylinder(BaseDebugContext, AgentLocation, AgentLocation + UE::MassAvoidance::DebugAgentHeightOffset, (AgentRadius+1.), UE::MassAvoidance::CurrentAgentColor, Text); // Draw agent center DebugDrawSphere(BaseDebugContext, AgentLocation, 10.f, UE::MassAvoidance::CurrentAgentColor); // Draw circle for agent in LogMassNavigation. const FVector ZOffset(0,0,25); UE_VLOG_WIRECIRCLE_THICK(FallbackLogOwner, LogMassNavigation, Log, AgentLocation + ZOffset, FVector::UpVector, AgentRadius, EntityColor, /*Thickness*/4, TEXT("%s"), *Entity.DebugGetDescription(), TEXT("%s"), *Entity.DebugGetDescription()); // Draw current velocity (black) UE::MassAvoidance::DebugDrawVelocity(VelocitiesDebugContext, AgentLocation + UE::MassAvoidance::DebugInputForceHeight, AgentLocation + UE::MassAvoidance::DebugInputForceHeight + AgentVelocity, UE::MassAvoidance::VelocityColor); // Draw initial steering force DebugDrawArrow(BaseDebugContext, AgentLocation + UE::MassAvoidance::DebugInputForceHeight, AgentLocation + UE::MassAvoidance:: DebugInputForceHeight + SteeringForce, UE::MassAvoidance::CurrentAgentColor, UE::MassAvoidance::SteeringArrowHeadSize, UE::MassAvoidance::SteeringThickness); // Draw center DebugDrawSphere(BaseDebugContext, AgentLocation, /*Radius*/2.f, UE::MassAvoidance::CurrentAgentColor); } #endif // WITH_MASSGAMEPLAY_DEBUG FVector OldSteeringForce = FVector::ZeroVector; ////////////////////////////////////////////////////////////////////////// // Environment avoidance. // if (!MoveTarget.bOffBoundaries && UE::MassAvoidance::Tweakables::bEnableEnvironmentAvoidance) { const FVector::FReal EnvironmentSeparationAgentRadius = (RadiusFragment.Radius * MovingAvoidanceParams.SeparationRadiusScale) - (NavEdges.bExtrudedEdges ? AgentRadius : 0); const FVector::FReal EnvironmentPredictiveAvoidanceAgentRadius = (RadiusFragment.Radius * MovingAvoidanceParams.PredictiveAvoidanceRadiusScale) - (NavEdges.bExtrudedEdges ? AgentRadius : 0); const FVector DesiredAcceleration = UE::MassNavigation::ClampVector(SteeringForce, MaxSteerAccel); const FVector DesiredVelocity = UE::MassNavigation::ClampVector(AgentVelocity + DesiredAcceleration * DeltaTime, MaximumSpeed); #if WITH_MASSGAMEPLAY_DEBUG // Draw desired velocity (yellow) UE::MassAvoidance::DebugDrawVelocity(VelocitiesDebugContext, AgentLocation + UE::MassAvoidance::DebugInputForceHeight, AgentLocation + UE::MassAvoidance::DebugInputForceHeight + DesiredVelocity, UE::MassAvoidance::DesiredVelocityColor); #endif // WITH_MASSGAMEPLAY_DEBUG OldSteeringForce = SteeringForce; Contacts.Reset(); const FVector::FReal AgentRadiusForEnvironment = NavEdges.bExtrudedEdges ? 0 : AgentRadius; int32 EdgeIndex = 0; // Collect potential contacts between agent and environment edges (obstacles). for (const FNavigationAvoidanceEdge& Edge : NavEdges.AvoidanceEdges) { const FVector EdgeDiff = Edge.End - Edge.Start; FVector EdgeDir = FVector::ZeroVector; FVector::FReal EdgeLength = 0.; EdgeDiff.ToDirectionAndLength(EdgeDir, EdgeLength); const FVector EdgeStartToAgent = AgentLocation - Edge.Start; const FVector::FReal DistAlongEdge = FVector::DotProduct(EdgeDir, EdgeStartToAgent); const FVector::FReal DistAwayFromEdge = FVector::DotProduct(Edge.LeftDir, EdgeStartToAgent); FVector ConPos = FVector::ZeroVector; // contact position on edge bool bBehindTheEdge = false; bool bAlongTheEdge = false; if (DistAwayFromEdge < 0) { bBehindTheEdge = true; if (DistAlongEdge < 0) { // Start corner ConPos = Edge.Start; } else if (DistAlongEdge > EdgeLength) { // End corner ConPos = Edge.End; } else { // Directly behind the edge bAlongTheEdge = true; ConPos = Edge.Start + EdgeDir * DistAlongEdge; } } else { // In front of the edge if (DistAlongEdge < 0) { // Start corner ConPos = Edge.Start; } else if (DistAlongEdge > EdgeLength) { // End corner ConPos = Edge.End; } else { // Directly in front of the edge bAlongTheEdge = true; ConPos = Edge.Start + EdgeDir * DistAlongEdge; } } // Add new contact FEnvironmentContact Contact; Contact.Position = ConPos; Contact.Normal = Edge.LeftDir; Contact.Distance = DistAwayFromEdge; Contact.bAlongTheEdge = bAlongTheEdge; Contact.bBehindTheEdge = bBehindTheEdge; Contacts.Add(Contact); #if WITH_MASSGAMEPLAY_DEBUG if (UE::MassAvoidance::Tweakables::bEnableDetailedDebug && ObstacleDebugContext.ShouldLogEntity()) { if (bAlongTheEdge) { // Draw active edges FVector ZOffset = FVector(0., 0., 7.); DebugDrawLine(ObstacleDebugContext, ZOffset + Edge.Start, ZOffset + Edge.End, FColor::Yellow, /*Thickness=*/3.f, /*bPersistent*/false, *LexToString(EdgeIndex)); // Draw environment separation distance const FVector SeparationOffset = MovingAvoidanceParams.EnvironmentSeparationDistance * Edge.LeftDir; DebugDrawLine(ObstacleDebugContext, ZOffset + Edge.Start + SeparationOffset, ZOffset + Edge.End + SeparationOffset, FColor::Yellow, /*Thickness=*/1.f); } if (bBehindTheEdge) { // Draw inactive eges FVector Offset = FVector(0., 0., 9.); DebugDrawLine(ObstacleDebugContext, Offset + Edge.Start, Offset + Edge.End, FColor::Silver, /*Thickness=*/2.f); } } #endif // WITH_MASSGAMEPLAY_DEBUG // Skip predictive avoidance when behind the edge. if (!bBehindTheEdge) { // Avoid edges #if WITH_MASSGAMEPLAY_DEBUG if (UE::MassAvoidance::Tweakables::bEnableDetailedDebug && ObstacleDebugContext.ShouldLogEntity()) { // Draw environment predictive avoidance distance FVector ZOffset = FVector(0., 0., 7.); const FVector AvoidanceOffset = MovingAvoidanceParams.EnvironmentPredictiveAvoidanceDistance * Edge.LeftDir; DebugDrawLine(ObstacleDebugContext, ZOffset + Edge.Start + AvoidanceOffset, ZOffset + Edge.End + AvoidanceOffset, UE::MassAvoidance::ObstacleAvoidForceColor, /*Thickness=*/1.f); } #endif // WITH_MASSGAMEPLAY_DEBUG const FVector::FReal CPA = UE::MassAvoidance::ComputeClosestPointOfApproach( FVector2D(AgentLocation), FVector2D(DesiredVelocity), AgentRadiusForEnvironment, FVector2D(Edge.Start), FVector2D(Edge.End), MovingAvoidanceParams.EnvironmentPredictiveAvoidanceTime); const FVector HitAgentPos = AgentLocation + DesiredVelocity * CPA; const FVector::FReal EdgeT = UE::MassNavigation::ProjectPtSeg(FVector2D(HitAgentPos), FVector2D(Edge.Start), FVector2D(Edge.End)); const FVector HitObPos = FMath::Lerp(Edge.Start, Edge.End, EdgeT); // Calculate penetration at CPA FVector AvoidRelPos = HitAgentPos - HitObPos; AvoidRelPos.Z = 0.; // @todo AT: ignore the z component for now until we clamp the height of obstacles const FVector::FReal AvoidDist = AvoidRelPos.Size(); const FVector AvoidNormal = AvoidDist > UE_KINDA_SMALL_NUMBER ? (AvoidRelPos / AvoidDist) : Edge.LeftDir; const FVector::FReal AvoidPen = (EnvironmentPredictiveAvoidanceAgentRadius + MovingAvoidanceParams.EnvironmentPredictiveAvoidanceDistance) - AvoidDist; FVector::FReal AvoidMag = 1.; if (MovingAvoidanceParams.EnvironmentPredictiveAvoidanceDistance != 0.) { AvoidMag = FMath::Square(FMath::Clamp(AvoidPen / MovingAvoidanceParams.EnvironmentPredictiveAvoidanceDistance, 0., 1.)); } const FVector::FReal AvoidMagDist = 1. + FMath::Square(1. - CPA * InvEnvironmentPredictiveAvoidanceTime); // Predictive avoidance against environment is tuned down towards the end of the path const FVector AvoidForce = AvoidNormal * AvoidMag * AvoidMagDist * MovingAvoidanceParams.EnvironmentPredictiveAvoidanceStiffness * NearEndScaling; SteeringForce += AvoidForce; #if WITH_MASSGAMEPLAY_DEBUG if (!AvoidForce.IsNearlyZero()) { if (UE::MassAvoidance::Tweakables::bEnableDetailedDebug) { // Draw contact normal DebugDrawArrow(ObstacleDebugContext, ConPos, ConPos + (Contact.Distance * Contact.Normal), UE::MassAvoidance::ObstacleContactNormalColor, /*HeadSize=*/ 5.f); DebugDrawSphere(ObstacleDebugContext, ConPos, 2.5f, UE::MassAvoidance::ObstacleContactNormalColor); } // Draw future hit pos with edge DebugDrawSphere(ObstacleDebugContext, HitAgentPos, 1.f, UE::MassAvoidance::ObstacleAvoidForceColor); DebugDrawCircle(ObstacleDebugContext, HitAgentPos, AgentRadius, UE::MassAvoidance::ObstacleAvoidForceColor); DebugDrawLine(ObstacleDebugContext, AgentLocation, HitAgentPos, UE::MassAvoidance::ObstacleAvoidForceColor); // Draw individual predictive obstacle avoidance forces UE::MassAvoidance::DebugDrawForce(ObstacleDebugContext, HitObPos, HitObPos + AvoidForce, UE::MassAvoidance::ObstacleAvoidForceColor, UE::MassAvoidance::AvoidThickness); } #endif // WITH_MASSGAMEPLAY_DEBUG } EdgeIndex++; } // edge loop #if WITH_MASSGAMEPLAY_DEBUG // Draw total steering force to avoid obstacles const FVector EnvironmentAvoidSteeringForce = SteeringForce - OldSteeringForce; UE::MassAvoidance::DebugDrawSummedForce(ObstacleDebugContext, AgentLocation + UE::MassAvoidance::DebugAgentAvoidHeightOffset, AgentLocation + UE::MassAvoidance::DebugAgentAvoidHeightOffset + EnvironmentAvoidSteeringForce, UE::MassAvoidance::ObstacleAvoidForceColor); if (UE::MassAvoidance::Tweakables::bEnableDetailedDebug) { // Draw all contact points for (const FEnvironmentContact& Contact : Contacts) { DebugDrawSphere(ObstacleDebugContext, Contact.Position + FVector(0.f, 0.f, Contact.bBehindTheEdge ? 10.f : 0.f), 5.f, Contact.bBehindTheEdge ? FColor::Black: FColor::Cyan); } } #endif // WITH_MASSGAMEPLAY_DEBUG // Process contacts to add edge separation force const FVector SteeringForceBeforeSeparation = SteeringForce; const FVector::FReal ValidBehindDistance = MovingAvoidanceParams.EnvironmentSeparationBehindEdgeDistanceScale * AgentRadius; for (const FEnvironmentContact& Contact : Contacts) { if (Contact.bAlongTheEdge && Contact.Distance > -ValidBehindDistance) { // Separation force (stay away from obstacles if possible) const FVector::FReal SeparationPenalty = (EnvironmentSeparationAgentRadius + MovingAvoidanceParams.EnvironmentSeparationDistance) - Contact.Distance; FVector::FReal SeparationMag; const FVector::FReal BehindDistanceThreshold = 0.25*AgentRadius; if (Contact.Distance < -BehindDistanceThreshold) { // Far behind the edge, use a big magnitude to trump other forces. SeparationMag = 10.; } else if (MovingAvoidanceParams.EnvironmentSeparationDistance != 0.) { SeparationMag = UE::MassNavigation::Smooth(FMath::Clamp(SeparationPenalty / MovingAvoidanceParams.EnvironmentSeparationDistance, 0., 1.)); } else { SeparationMag = 1.; } const FVector SeparationForce = Contact.Normal * MovingAvoidanceParams.EnvironmentSeparationStiffness * SeparationMag; SteeringForce += SeparationForce; #if WITH_MASSGAMEPLAY_DEBUG UE_VLOG(ObstacleDebugContext.GetLogOwner(), ObstacleDebugContext.Category, Log, TEXT("EnvironmentSeparationAgentRadius: %f, EnvironmentSeparationDistanc: %f, Distance: %f, SeparationPenalty: %f, SeparationMag: %f, SeparationForce: %s"), EnvironmentSeparationAgentRadius, MovingAvoidanceParams.EnvironmentSeparationDistance, Contact.Distance, SeparationPenalty, SeparationMag, *SeparationForce.ToCompactString() ); // Draw contact normal if (!SeparationForce.IsNearlyZero()) { // Draw individual separation forces const FVector ZOffset = FVector(0., 0., 7.); UE::MassAvoidance::DebugDrawForce(ObstacleDebugContext, Contact.Position + ZOffset, Contact.Position + SeparationForce + ZOffset, UE::MassAvoidance::ObstacleSeparationForceColor, UE::MassAvoidance::SeparationThickness); } #endif // WITH_MASSGAMEPLAY_DEBUG } } #if WITH_MASSGAMEPLAY_DEBUG // Draw total steering force to separate from close edges const FVector TotalSeparationForce = SteeringForce - SteeringForceBeforeSeparation; UE::MassAvoidance::DebugDrawSummedForce(ObstacleDebugContext, AgentLocation + UE::MassAvoidance::DebugAgentSeparationHeightOffset, AgentLocation + UE::MassAvoidance::DebugAgentSeparationHeightOffset + TotalSeparationForce, UE::MassAvoidance::ObstacleSeparationForceColor); // Display close obstacle edges if (ObstacleDebugContext.ShouldLogEntity()) { for (const FNavigationAvoidanceEdge& Edge : NavEdges.AvoidanceEdges) { FVector Offset = FVector(0., 0., 5.); DebugDrawLine(ObstacleDebugContext, Offset + Edge.Start, Offset + Edge.End, UE::MassAvoidance::ObstacleColor, /*Thickness=*/2.f); const FVector Middle = Offset + 0.5f * (Edge.Start + Edge.End); DebugDrawArrow(ObstacleDebugContext, Middle, Middle + 10. * Edge.LeftDir, UE::MassAvoidance::ObstacleColor, /*HeadSize=*/2.f); } } #endif // WITH_MASSGAMEPLAY_DEBUG } ////////////////////////////////////////////////////////////////////////// // Avoid close agents const FVector::FReal SeparationAgentRadius = RadiusFragment.Radius * MovingAvoidanceParams.SeparationRadiusScale; const FVector::FReal PredictiveAvoidanceAgentRadius = RadiusFragment.Radius * MovingAvoidanceParams.PredictiveAvoidanceRadiusScale; // Update desired velocity based on avoidance so far. const FVector DesAcc = UE::MassNavigation::ClampVector(SteeringForce, MaxSteerAccel); const FVector DesVel = UE::MassNavigation::ClampVector(AgentVelocity + DesAcc * DeltaTime, MaximumSpeed); // Find close obstacles const FNavigationObstacleHashGrid2D& AvoidanceObstacleGrid = NavigationSubsystem->GetObstacleGrid(); UE::MassAvoidance::FindCloseObstacles(AgentLocation, MovingAvoidanceParams.ObstacleDetectionDistance, AvoidanceObstacleGrid, CloseEntities, UE::MassAvoidance::MaxObstacleResults); // Remove unwanted and find the closests in the CloseEntities const FVector::FReal DistanceCutOffSqr = FMath::Square(MovingAvoidanceParams.ObstacleDetectionDistance); ClosestObstacles.Reset(); for (const FNavigationObstacleHashGrid2D::ItemIDType OtherEntity : CloseEntities) { // Skip self if (OtherEntity.Entity == Entity) { continue; } // Skip invalid entities. if (!EntityManager.IsEntityValid(OtherEntity.Entity)) { UE_LOGF(LogAvoidanceObstacles, VeryVerbose, "Close entity is invalid, skipped."); continue; } // Skip too far const FTransform& Transform = EntityManager.GetFragmentDataChecked<FTransformFragment>(OtherEntity.Entity).GetTransform(); const FVector OtherLocation = Transform.GetLocation(); const FVector::FReal SqDist = FVector::DistSquared(AgentLocation, OtherLocation); if (SqDist > DistanceCutOffSqr) { continue; } // Skip entities to ignore if (UNLIKELY(!EntitiesToIgnore.IsEmpty()) && EntitiesToIgnore.Contains(OtherEntity.Entity)) { continue; } FSortedObstacle Obstacle; Obstacle.LocationCached = OtherLocation; Obstacle.Forward = Transform.GetRotation().GetForwardVector(); Obstacle.ObstacleItem = OtherEntity; Obstacle.SqDist = SqDist; ClosestObstacles.Add(Obstacle); } ClosestObstacles.Sort([](const FSortedObstacle& A, const FSortedObstacle& B) { return A.SqDist < B.SqDist; }); // Compute forces OldSteeringForce = SteeringForce; FVector TotalAgentSeparationForce = FVector::ZeroVector; // Fill collider list from close agents Colliders.Reset(); for (int32 Index = 0; Index < ClosestObstacles.Num(); Index++) { constexpr int32 MaxColliders = 6; if (Colliders.Num() >= MaxColliders) { break; } FSortedObstacle& Obstacle = ClosestObstacles[Index]; FMassEntityView OtherEntityView(EntityManager, Obstacle.ObstacleItem.Entity); const FMassVelocityFragment* OtherVelocityFragment = OtherEntityView.GetFragmentDataPtr<FMassVelocityFragment>(); const FVector OtherVelocity = OtherVelocityFragment != nullptr ? OtherVelocityFragment->Value : FVector::ZeroVector; // Get velocity from FAvoidanceComponent // @todo: this is heavy fragment to access, see if we could handle this differently. const FMassMoveTargetFragment* OtherMoveTarget = OtherEntityView.GetFragmentDataPtr<FMassMoveTargetFragment>(); const bool bCanAvoid = OtherMoveTarget != nullptr; const bool bOtherIsMoving = OtherMoveTarget ? OtherMoveTarget->GetCurrentAction() == EMassMovementAction::Move : true; // Assume moving if other does not have move target. // Check for colliders data if (EnumHasAnyFlags(Obstacle.ObstacleItem.ItemFlags, EMassNavigationObstacleFlags::HasColliderData)) { if (const FMassAvoidanceColliderFragment* ColliderFragment = OtherEntityView.GetFragmentDataPtr<FMassAvoidanceColliderFragment>()) { if (ColliderFragment->Type == EMassColliderType::Circle) { const FMassCircleCollider Circle = ColliderFragment->GetCircleCollider(); FCollider& Collider = Colliders.Add_GetRef(FCollider{}); Collider.Velocity = OtherVelocity; Collider.bCanAvoid = bCanAvoid; Collider.bIsMoving = bOtherIsMoving; Collider.Radius = Circle.Radius; Collider.Location = Obstacle.LocationCached; } else if (ColliderFragment->Type == EMassColliderType::Pill) { const FMassPillCollider Pill = ColliderFragment->GetPillCollider(); FCollider& Collider = Colliders.Add_GetRef(FCollider{}); Collider.Velocity = OtherVelocity; Collider.bCanAvoid = bCanAvoid; Collider.bIsMoving = bOtherIsMoving; Collider.Radius = Pill.Radius; Collider.Location = Obstacle.LocationCached + (Pill.HalfLength * Obstacle.Forward); if (Colliders.Num() < MaxColliders) { FCollider& Collider2 = Colliders.Add_GetRef(FCollider{}); Collider2.Velocity = OtherVelocity; Collider2.bCanAvoid = bCanAvoid; Collider2.bIsMoving = bOtherIsMoving; Collider2.Radius = Pill.Radius; Collider2.Location = Obstacle.LocationCached + (-Pill.HalfLength * Obstacle.Forward); } } } } else { FCollider& Collider = Colliders.Add_GetRef(FCollider{}); Collider.Location = Obstacle.LocationCached; Collider.Velocity = OtherVelocity; Collider.Radius = OtherEntityView.GetFragmentData<FAgentRadiusFragment>().Radius; Collider.bCanAvoid = bCanAvoid; Collider.bIsMoving = bOtherIsMoving; } } // Process colliders for avoidance for (const FCollider& Collider : Colliders) { bool bHasForcedNormal = false; FVector ForcedNormal = FVector::ZeroVector; if (Collider.bCanAvoid == false) { // If the other obstacle cannot avoid us, try to avoid the local minima they create between the wall and their collider. // If the space between edge and collider is less than MinClearance, make the agent to avoid the gap. const FVector::FReal MinClearance = 2. * AgentRadius * MovingAvoidanceParams.StaticObstacleClearanceScale; // Find the maximum distance from edges that are too close. FVector::FReal MaxDist = -1.; FVector ClosestPoint = FVector::ZeroVector; for (const FNavigationAvoidanceEdge& Edge : NavEdges.AvoidanceEdges) { const FVector Point = FMath::ClosestPointOnSegment(Collider.Location, Edge.Start, Edge.End); const FVector Offset = Collider.Location - Point; if (FVector::DotProduct(Offset, Edge.LeftDir) < 0.) { // Behind the edge, ignore. continue; } const FVector::FReal OffsetLength = Offset.Length(); const bool bTooNarrow = (OffsetLength - Collider.Radius) < MinClearance; if (bTooNarrow) { if (OffsetLength > MaxDist) { MaxDist = OffsetLength; ClosestPoint = Point; } } } if (MaxDist != -1.) { // Set up forced normal to avoid the gap between collider and edge. ForcedNormal = (Collider.Location - ClosestPoint).GetSafeNormal(); bHasForcedNormal = true; } } FVector RelPos = AgentLocation - Collider.Location; RelPos.Z = 0.; // we assume we work on a flat plane for now const FVector RelVel = DesVel - Collider.Velocity; const FVector::FReal ConDist = RelPos.Size(); const FVector ConNorm = ConDist > 0. ? RelPos / ConDist : FVector::ForwardVector; FVector SeparationNormal = ConNorm; if (bHasForcedNormal) { // The more head on the collisions is, the more we should avoid towards the forced direction. const FVector RelVelNorm = RelVel.GetSafeNormal(); const FVector::FReal Blend = FMath::Max(0., -FVector::DotProduct(ConNorm, RelVelNorm)); SeparationNormal = FMath::Lerp(ConNorm, ForcedNormal, Blend).GetSafeNormal(); } // Care less about standing agents so that we can push through standing crowd. const FVector::FReal StandingScaling = Collider.bIsMoving ? 1. : MovingAvoidanceParams.StandingObstacleAvoidanceScale; // Separation force (stay away from agents if possible) const FVector::FReal PenSep = (SeparationAgentRadius + Collider.Radius + MovingAvoidanceParams.ObstacleSeparationDistance) - ConDist; const FVector::FReal SeparationMag = FMath::Square(FMath::Clamp(PenSep / MovingAvoidanceParams.ObstacleSeparationDistance, 0., 1.)); const FVector SepForce = SeparationNormal * MovingAvoidanceParams.ObstacleSeparationStiffness; const FVector SeparationForce = SepForce * SeparationMag * StandingScaling; SteeringForce += SeparationForce; TotalAgentSeparationForce += SeparationForce; // Calculate the closest point of approach based on relative agent positions and velocities. const FVector::FReal CPA = UE::MassAvoidance::ComputeClosestPointOfApproach(RelPos, RelVel, PredictiveAvoidanceAgentRadius + Collider.Radius, MovingAvoidanceParams.PredictiveAvoidanceTime); // Calculate penetration at CPA const FVector AvoidRelPos = RelPos + RelVel * CPA; const FVector::FReal AvoidDist = AvoidRelPos.Size(); const FVector AvoidConNormal = AvoidDist > UE_KINDA_SMALL_NUMBER ? (AvoidRelPos / AvoidDist) : FVector::ForwardVector; FVector AvoidNormal = AvoidConNormal; if (bHasForcedNormal) { // The more head on the predicted collisions is, the more we should avoid towards the forced direction. const FVector RelVelNorm = RelVel.GetSafeNormal(); const FVector::FReal Blend = FMath::Max(0., -FVector::DotProduct(AvoidConNormal, RelVelNorm)); AvoidNormal = FMath::Lerp(AvoidConNormal, ForcedNormal, Blend).GetSafeNormal(); } const FVector::FReal AvoidPenetration = (PredictiveAvoidanceAgentRadius + Collider.Radius + MovingAvoidanceParams.PredictiveAvoidanceDistance) - AvoidDist; // Based on future agents distance const FVector::FReal AvoidMag = FMath::Square(FMath::Clamp(AvoidPenetration / MovingAvoidanceParams.PredictiveAvoidanceDistance, 0., 1.)); const FVector::FReal AvoidMagDist = (1. - (CPA * InvPredictiveAvoidanceTime)); // No clamp, CPA is between 0 and PredictiveAvoidanceTime const FVector AvoidForce = AvoidNormal * AvoidMag * AvoidMagDist * MovingAvoidanceParams.ObstaclePredictiveAvoidanceStiffness * StandingScaling; SteeringForce += AvoidForce; #if WITH_MASSGAMEPLAY_DEBUG // Display close agent UE::MassAvoidance::DebugDrawCylinder(AgentDebugContext, Collider.Location, Collider.Location + UE::MassAvoidance::DebugLowCylinderOffset, Collider.Radius, UE::MassAvoidance::AgentsColor); if (bHasForcedNormal) { UE::MassAvoidance::DebugDrawCylinder(BaseDebugContext, Collider.Location, Collider.Location + UE::MassAvoidance::DebugAgentHeightOffset, Collider.Radius, FColor::Red); } // Draw agent contact separation force if (!SeparationForce.IsNearlyZero()) { UE::MassAvoidance::DebugDrawForce(AgentDebugContext, Collider.Location + UE::MassAvoidance::DebugAgentSeparationHeightOffset, Collider.Location + UE::MassAvoidance::DebugAgentSeparationHeightOffset + SeparationForce, Collider.bIsMoving ? UE::MassAvoidance::AgentSeparationForceColor : UE::MassAvoidance::AgentsNotMovingSeparationColor, UE::MassAvoidance::SeparationThickness); } if (UE::MassAvoidance::Tweakables::bEnableDetailedDebug) { UE::MassAvoidance::DebugDrawCircle(AgentDebugContext, Collider.Location, Collider.Radius + MovingAvoidanceParams.PredictiveAvoidanceDistance, UE::MassAvoidance::AgentsColor); UE::MassAvoidance::DebugDrawCircle(AgentDebugContext, Collider.Location, Collider.Radius + MovingAvoidanceParams.ObstacleSeparationDistance, UE::MassAvoidance::AgentSeparationForceColor); } if (AvoidForce.Size() > 0.) { // Draw agent vs agent hit positions UE::MassAvoidance::DebugDrawHitPosition(AgentDebugContext, AgentLocation, DesVel, CPA, PredictiveAvoidanceAgentRadius, UE::MassAvoidance::CurrentAgentColor); // Draw collider hit position const FColor ColliderColor = Collider.bIsMoving ? UE::MassAvoidance::AgentsColor : UE::MassAvoidance::AgentsNotMovingColor; UE::MassAvoidance::DebugDrawHitPosition(AgentDebugContext, Collider.Location, Collider.Velocity, CPA, Collider.Radius, ColliderColor); const FVector OtherHitPosition = Collider.Location + (Collider.Velocity * CPA); UE::MassAvoidance::DebugDrawCylinder(AgentDebugContext, Collider.Location, Collider.Location + UE::MassAvoidance::DebugAgentHeightOffset, AgentRadius, ColliderColor); // Draw agent avoid force UE::MassAvoidance::DebugDrawForce(AgentDebugContext, OtherHitPosition + UE::MassAvoidance::DebugAgentAvoidHeightOffset, OtherHitPosition + UE::MassAvoidance::DebugAgentAvoidHeightOffset + AvoidForce, UE::MassAvoidance::AgentAvoidForceColor, UE::MassAvoidance::AvoidThickness); } #endif // WITH_MASSGAMEPLAY_DEBUG } // close entities loop // Only scale the added avoidance force (ignoring the original steering force) and apply it back into the steering force. FVector AccumulatedAvoidanceForce = SteeringForce - Force.Value; AccumulatedAvoidanceForce *= NearStartScaling * NearEndScaling; SteeringForce = Force.Value + AccumulatedAvoidanceForce; // Make sure that the avoidance force will not bring the desired velocity backward. if (bPreventBackwardMovement && bHasDesiredMovementFragments) { FMassDesiredMovementFragment& DesiredMovement = DesiredMovementList[EntityIt]; const FVector TempDesiredVelocity = DesiredMovement.DesiredVelocity + (UE::MassNavigation::ClampVector(SteeringForce, MaxSteerAccel) * DeltaTime); const FVector PredictedDesiredVelocity = TempDesiredVelocity.GetClampedToMaxSize(MovementParams.MaxSpeed); constexpr FVector::FReal Cos45 = 0.707; const FVector::FReal Dot = PredictedDesiredVelocity.GetSafeNormal().Dot(MoveTarget.Forward); if (Dot < Cos45) { // That force would bring the DesiredVelocity in an unwanted range. // Ignore it, but keep the component in the direction of movement. const FVector::FReal ForwardComponent = FMath::Abs(SteeringForce.Dot(MoveTarget.Forward)); SteeringForce = ForwardComponent * MoveTarget.Forward; } // Snap small speeds to 0. constexpr FVector::FReal MinSpeed = 20; const bool bSlowing = PredictedDesiredVelocity.SizeSquared() < DesiredMovement.DesiredVelocity.SizeSquared(); if (bSlowing && PredictedDesiredVelocity.Size() < MinSpeed) { DesiredMovement.DesiredVelocity = FVector::ZeroVector; SteeringForce = FVector::ZeroVector; } } Force.Value = UE::MassNavigation::ClampVector(SteeringForce, MaxSteerAccel); // Assume unit mass #if WITH_MASSGAMEPLAY_DEBUG const FVector AgentAvoidSteeringForce = SteeringForce - OldSteeringForce; // Draw total steering force to separate agents UE::MassAvoidance::DebugDrawSummedForce(AgentDebugContext, AgentLocation + UE::MassAvoidance::DebugAgentSeparationHeightOffset, AgentLocation + UE::MassAvoidance::DebugAgentSeparationHeightOffset + TotalAgentSeparationForce, UE::MassAvoidance::AgentSeparationForceColor); // Draw total steering force to avoid agents UE::MassAvoidance::DebugDrawSummedForce(AgentDebugContext, AgentLocation + UE::MassAvoidance::DebugAgentAvoidHeightOffset, AgentLocation + UE::MassAvoidance::DebugAgentAvoidHeightOffset + AgentAvoidSteeringForce, UE::MassAvoidance::AgentAvoidForceColor); // Draw final steering force adding UE::MassAvoidance::DebugDrawArrow(BaseDebugContext, AgentLocation + UE::MassAvoidance::DebugOutputForcesHeight, AgentLocation + UE::MassAvoidance::DebugOutputForcesHeight + Force.Value, UE::MassAvoidance::FinalSteeringForceColor, UE::MassAvoidance::SteeringArrowHeadSize, UE::MassAvoidance::SteeringThickness); #endif // WITH_MASSGAMEPLAY_DEBUG } })
```

<a id="sym-29431"></a>

## UMassMovingAvoidanceProcessor::Execute::__anon683177db0202

Plugins/AI/MassAI/Source/MassNavigation/Private/MassAvoidanceProcessors.cpp, строка 332 · function

```
UMassMovingAvoidanceProcessor::Execute::__anon683177db0202(FMassExecutionContext& Context)
```

Лямбда AST · строки 332–1102

```
331 Захват лямбды — [FallbackLogOwner = this, &EntityManager, DebugDrawWorld, CurrentTime, DeltaTime]
333 Объявляет — const UMassNavigationSubsystem* NavigationSubsystem = Context.GetSubsystem<UMassNavigationSubsystem>();
334 Если (!NavigationSubsystem)
336   Завершает вызов без значения
338 Объявляет — const TArrayView<FMassForceFragment> ForceList = Context.GetMutableFragmentView<FMassForceFragment>();
339 Объявляет — const TArrayView<FMassDesiredMovementFragment> DesiredMovementList = Context.GetMutableFragmentView<FMassDesiredMovementFragment>();
340 Объявляет — const bool bHasDesiredMovementFragments = !DesiredMovementList.IsEmpty();
341 Объявляет — const TConstArrayView<FMassNavigationEdgesFragment> NavEdgesList = Context.GetFragmentView<FMassNavigationEdgesFragment>();
342 Объявляет — const TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>();
343 Объявляет — const TConstArrayView<FMassVelocityFragment> VelocityList = Context.GetFragmentView<FMassVelocityFragment>();
344 Объявляет — const TConstArrayView<FAgentRadiusFragment> RadiusList = Context.GetFragmentView<FAgentRadiusFragment>();
345 Объявляет — const TConstArrayView<FMassAvoidanceEntitiesToIgnoreFragment> EntitiesToIgnoreList = Context.GetFragmentView<FMassAvoidanceEntitiesToIgnoreFragment>();
346 Объявляет — const TConstArrayView<FMassMoveTargetFragment> MoveTargetList = Context.GetFragmentView<FMassMoveTargetFragment>();
347 Объявляет — const FMassMovingAvoidanceParameters& MovingAvoidanceParams = Context.GetConstSharedFragment<FMassMovingAvoidanceParameters>();
348 Объявляет — const FMassMovementParameters& MovementParams = Context.GetConstSharedFragment<FMassMovementParameters>();
349 Объявляет — const bool bPreventBackwardMovement = Context.DoesArchetypeHaveTag<FMassAvoidancePreventBackwardMovementTag>();
351 Объявляет — const FVector::FReal InvPredictiveAvoidanceTime = 1. / MovingAvoidanceParams.PredictiveAvoidanceTime;
352 Объявляет — const FVector::FReal InvEnvironmentPredictiveAvoidanceTime = 1. / MovingAvoidanceParams.EnvironmentPredictiveAvoidanceTime;
355 Объявляет — TArray<FMassNavigationObstacleItem, TFixedAllocator<UE::MassAvoidance::MaxObstacleResults>> CloseEntities;
358 Операция — struct FSortedObstacle { FVector LocationCached; FVector Forward; FMassNavigationObstacleItem ObstacleItem; FVector::FReal SqDist; }
365 Объявляет — TArray<FSortedObstacle, TFixedAllocator<UE::MassAvoidance::MaxObstacleResults>> ClosestObstacles;
368 Операция — struct FEnvironmentContact { FVector Position = FVector::ZeroVector; FVector Normal = FVector::ZeroVector; FVector::FReal Distance = 0.; // Distance from agent center to contact position bool bAlongTheEdge = false; bool bBehindTheEdge = false; }
376 Объявляет — TArray<FEnvironmentContact, TInlineAllocator<16>> Contacts;
379 Операция — struct FCollider { FVector Location = FVector::ZeroVector; FVector Velocity = FVector::ZeroVector; float Radius = 0.f; bool bCanAvoid = true; bool bIsMoving = false; }
387 Объявляет — TArray<FCollider, TInlineAllocator<16>> Colliders;
389 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
392   Объявляет — const FMassMoveTargetFragment& MoveTarget = MoveTargetList[EntityIt];
393   Если (MoveTarget.GetCurrentAction() == EMassMovementAction::Animate || MoveTarget.GetCurrentAction() == EMassMovementAction::Stand)
395     Переходит к следующей итерации — continue;
398   Объявляет — FMassEntityHandle Entity = Context.GetEntity(EntityIt);
399   Объявляет — const FMassNavigationEdgesFragment& NavEdges = NavEdgesList[EntityIt];
400   Объявляет — const FTransformFragment& Location = LocationList[EntityIt];
401   Объявляет — const FMassVelocityFragment& Velocity = VelocityList[EntityIt];
402   Объявляет — const FAgentRadiusFragment& RadiusFragment = RadiusList[EntityIt];
404   Объявляет — TConstArrayView<FMassEntityHandle> EntitiesToIgnore = EntitiesToIgnoreList.IsEmpty() ? TConstArrayView<FMassEntityHandle>() : EntitiesToIgnoreList[EntityIt].EntitiesToIgnore;
409   Объявляет — FMassForceFragment& Force = ForceList[EntityIt];
413   Объявляет — const FVector::FReal MaxSteerAccel = MovementParams.MaxAcceleration;
414   Объявляет — const FVector::FReal MaximumSpeed = MovementParams.MaxSpeed;
416   Объявляет — const FVector AgentLocation = Location.GetTransform().GetTranslation();
417   Объявляет — const FVector AgentVelocity = FVector(Velocity.Value.X, Velocity.Value.Y, 0.);
419   Объявляет — const FVector::FReal AgentRadius = RadiusFragment.Radius;
421   Объявляет — FVector SteeringForce = Force.Value;
424   Объявляет — FVector::FReal NearStartFade = 1.;
425   Объявляет — FVector::FReal NearEndFade = 1.;
427   Если (MoveTarget.GetPreviousAction() != EMassMovementAction::Move)
432     Записывает в NearStartFade значение FMath::Min((CurrentTime - MoveTarget.GetCurrentActionStartTime()) / MovingAvoidanceParams.StartOfPathDuration, 1.)
435   Если (MoveTarget.IntentAtGoal == EMassMovementAction::Stand)
438     Объявляет — const FVector::FReal ApproachDistance = FMath::Max<FVector::FReal>(1., MovingAvoidanceParams.EndOfPathDuration * MoveTarget.DesiredSpeed.Get());
439     Записывает в NearEndFade значение FMath::Clamp(MoveTarget.DistanceToGoal / ApproachDistance, 0., 1.)
442   Объявляет — const FVector::FReal NearStartScaling = FMath::Lerp<FVector::FReal>(MovingAvoidanceParams.StartOfPathAvoidanceScale, 1., NearStartFade);
443   Объявляет — const FVector::FReal NearEndScaling = FMath::Lerp<FVector::FReal>(MovingAvoidanceParams.EndOfPathAvoidanceScale, 1., NearEndFade);
445   Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
446     Объявляет — const UE::MassAvoidance::FDebugContext BaseDebugContext(Context, FallbackLogOwner, LogAvoidance, DebugDrawWorld, Entity, EntityIt);
447     Объявляет — const UE::MassAvoidance::FDebugContext VelocitiesDebugContext(Context, FallbackLogOwner, LogAvoidanceVelocities, DebugDrawWorld, Entity, EntityIt);
448     Объявляет — const UE::MassAvoidance::FDebugContext ObstacleDebugContext(Context, FallbackLogOwner, LogAvoidanceObstacles, DebugDrawWorld, Entity, EntityIt);
449     Объявляет — const UE::MassAvoidance::FDebugContext AgentDebugContext(Context, FallbackLogOwner, LogAvoidanceAgents, DebugDrawWorld, Entity, EntityIt);
451     Объявляет — FColor EntityColor = FColor::White;
452     Если (BaseDebugContext.ShouldLogEntity(&EntityColor))
455       Объявляет — const FString Text = FString::Printf(TEXT("%i"), Entity.Index);
456       Вызывает DebugDrawCylinder(BaseDebugContext, AgentLocation, AgentLocation + UE::MassAvoidance::DebugAgentHeightOffset, (AgentRadius+1.), UE::MassAvoidance::CurrentAgentColor, Text)
460       Вызывает DebugDrawSphere(BaseDebugContext, AgentLocation, 10.f, UE::MassAvoidance::CurrentAgentColor)
463       Объявляет — const FVector ZOffset(0,0,25);
464       Вызывает UE_VLOG_WIRECIRCLE_THICK(FallbackLogOwner, LogMassNavigation, Log, AgentLocation + ZOffset, FVector::UpVector, AgentRadius, EntityColor, /*Thickness*/4, TEXT("%s"), *Entity.DebugGetDescription(), TEXT("%s"), *Entity.DebugGetDescription())
468       Вызывает UE::MassAvoidance::DebugDrawVelocity(VelocitiesDebugContext, AgentLocation + UE::MassAvoidance::DebugInputForceHeight, AgentLocation + UE::MassAvoidance::DebugInputForceHeight + AgentVelocity, UE::MassAvoidance::VelocityColor)
472       Вызывает DebugDrawArrow(BaseDebugContext, AgentLocation + UE::MassAvoidance::DebugInputForceHeight, AgentLocation + UE::MassAvoidance:: DebugInputForceHeight + SteeringForce, UE::MassAvoidance::CurrentAgentColor, UE::MassAvoidance::SteeringArrowHeadSize, UE::MassAvoidance::SteeringThickness)
477       Вызывает DebugDrawSphere(BaseDebugContext, AgentLocation, /*Radius*/2.f, UE::MassAvoidance::CurrentAgentColor)
481   Объявляет — FVector OldSteeringForce = FVector::ZeroVector;
487   Если (!MoveTarget.bOffBoundaries && UE::MassAvoidance::Tweakables::bEnableEnvironmentAvoidance)
489     Объявляет — const FVector::FReal EnvironmentSeparationAgentRadius = (RadiusFragment.Radius * MovingAvoidanceParams.SeparationRadiusScale) - (NavEdges.bExtrudedEdges ? AgentRadius : 0);
490     Объявляет — const FVector::FReal EnvironmentPredictiveAvoidanceAgentRadius = (RadiusFragment.Radius * MovingAvoidanceParams.PredictiveAvoidanceRadiusScale) - (NavEdges.bExtrudedEdges ? AgentRadius : 0);
492     Объявляет — const FVector DesiredAcceleration = UE::MassNavigation::ClampVector(SteeringForce, MaxSteerAccel);
493     Объявляет — const FVector DesiredVelocity = UE::MassNavigation::ClampVector(AgentVelocity + DesiredAcceleration * DeltaTime, MaximumSpeed);
495     Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
497       Вызывает UE::MassAvoidance::DebugDrawVelocity(VelocitiesDebugContext, AgentLocation + UE::MassAvoidance::DebugInputForceHeight, AgentLocation + UE::MassAvoidance::DebugInputForceHeight + DesiredVelocity, UE::MassAvoidance::DesiredVelocityColor)
501     Записывает в OldSteeringForce значение SteeringForce
502     Вызывает Contacts.Reset()
504     Объявляет — const FVector::FReal AgentRadiusForEnvironment = NavEdges.bExtrudedEdges ? 0 : AgentRadius;
506     Объявляет — int32 EdgeIndex = 0;
509     Перебор — for (const FNavigationAvoidanceEdge& Edge : NavEdges.AvoidanceEdges)
511       Объявляет — const FVector EdgeDiff = Edge.End - Edge.Start;
512       Объявляет — FVector EdgeDir = FVector::ZeroVector;
513       Объявляет — FVector::FReal EdgeLength = 0.;
514       Вызывает EdgeDiff.ToDirectionAndLength(EdgeDir, EdgeLength)
516       Объявляет — const FVector EdgeStartToAgent = AgentLocation - Edge.Start;
517       Объявляет — const FVector::FReal DistAlongEdge = FVector::DotProduct(EdgeDir, EdgeStartToAgent);
518       Объявляет — const FVector::FReal DistAwayFromEdge = FVector::DotProduct(Edge.LeftDir, EdgeStartToAgent);
520       Объявляет — FVector ConPos = FVector::ZeroVector;
521       Объявляет — bool bBehindTheEdge = false;
522       Объявляет — bool bAlongTheEdge = false;
524       Если (DistAwayFromEdge < 0)
526         Записывает в bBehindTheEdge значение true
528         Если (DistAlongEdge < 0)
531           Записывает в ConPos значение Edge.Start
533         Иначе
533           Если (DistAlongEdge > EdgeLength)
536             Записывает в ConPos значение Edge.End
538           Иначе
541             Записывает в bAlongTheEdge значение true
542             Записывает в ConPos значение Edge.Start + EdgeDir * DistAlongEdge
545       Иначе
548         Если (DistAlongEdge < 0)
551           Записывает в ConPos значение Edge.Start
553         Иначе
553           Если (DistAlongEdge > EdgeLength)
556             Записывает в ConPos значение Edge.End
558           Иначе
561             Записывает в bAlongTheEdge значение true
562             Записывает в ConPos значение Edge.Start + EdgeDir * DistAlongEdge
567       Объявляет — FEnvironmentContact Contact;
568       Записывает в Contact.Position значение ConPos
569       Записывает в Contact.Normal значение Edge.LeftDir
570       Записывает в Contact.Distance значение DistAwayFromEdge
571       Записывает в Contact.bAlongTheEdge значение bAlongTheEdge
572       Записывает в Contact.bBehindTheEdge значение bBehindTheEdge
573       Вызывает Contacts.Add(Contact)
575       Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
576         Если (UE::MassAvoidance::Tweakables::bEnableDetailedDebug && ObstacleDebugContext.ShouldLogEntity())
578           Если (bAlongTheEdge)
581             Объявляет — FVector ZOffset = FVector(0., 0., 7.);
582             Вызывает DebugDrawLine(ObstacleDebugContext, ZOffset + Edge.Start, ZOffset + Edge.End, FColor::Yellow, /*Thickness=*/3.f, /*bPersistent*/false, *LexToString(EdgeIndex))
586             Объявляет — const FVector SeparationOffset = MovingAvoidanceParams.EnvironmentSeparationDistance * Edge.LeftDir;
587             Вызывает DebugDrawLine(ObstacleDebugContext, ZOffset + Edge.Start + SeparationOffset, ZOffset + Edge.End + SeparationOffset, FColor::Yellow, /*Thickness=*/1.f)
590           Если (bBehindTheEdge)
593             Объявляет — FVector Offset = FVector(0., 0., 9.);
594             Вызывает DebugDrawLine(ObstacleDebugContext, Offset + Edge.Start, Offset + Edge.End, FColor::Silver, /*Thickness=*/2.f)
600       Если (!bBehindTheEdge)
604         Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
605           Если (UE::MassAvoidance::Tweakables::bEnableDetailedDebug && ObstacleDebugContext.ShouldLogEntity())
608             Объявляет — FVector ZOffset = FVector(0., 0., 7.);
609             Объявляет — const FVector AvoidanceOffset = MovingAvoidanceParams.EnvironmentPredictiveAvoidanceDistance * Edge.LeftDir;
610             Вызывает DebugDrawLine(ObstacleDebugContext, ZOffset + Edge.Start + AvoidanceOffset, ZOffset + Edge.End + AvoidanceOffset, UE::MassAvoidance::ObstacleAvoidForceColor, /*Thickness=*/1.f)
615         Объявляет — const FVector::FReal CPA = UE::MassAvoidance::ComputeClosestPointOfApproach( FVector2D(AgentLocation), FVector2D(DesiredVelocity), AgentRadiusForEnvironment, FVector2D(Edge.Start), FVector2D(Edge.End), MovingAvoidanceParams.EnvironmentPredictiveAvoidanceTime);
618         Объявляет — const FVector HitAgentPos = AgentLocation + DesiredVelocity * CPA;
619         Объявляет — const FVector::FReal EdgeT = UE::MassNavigation::ProjectPtSeg(FVector2D(HitAgentPos), FVector2D(Edge.Start), FVector2D(Edge.End));
620         Объявляет — const FVector HitObPos = FMath::Lerp(Edge.Start, Edge.End, EdgeT);
623         Объявляет — FVector AvoidRelPos = HitAgentPos - HitObPos;
624         Записывает в AvoidRelPos.Z значение 0.
625         Объявляет — const FVector::FReal AvoidDist = AvoidRelPos.Size();
626         Объявляет — const FVector AvoidNormal = AvoidDist > UE_KINDA_SMALL_NUMBER ? (AvoidRelPos / AvoidDist) : Edge.LeftDir;
628         Объявляет — const FVector::FReal AvoidPen = (EnvironmentPredictiveAvoidanceAgentRadius + MovingAvoidanceParams.EnvironmentPredictiveAvoidanceDistance) - AvoidDist;
629         Объявляет — FVector::FReal AvoidMag = 1.;
631         Если (MovingAvoidanceParams.EnvironmentPredictiveAvoidanceDistance != 0.)
633           Записывает в AvoidMag значение FMath::Square(FMath::Clamp(AvoidPen / MovingAvoidanceParams.EnvironmentPredictiveAvoidanceDistance, 0., 1.))
636         Объявляет — const FVector::FReal AvoidMagDist = 1. + FMath::Square(1. - CPA * InvEnvironmentPredictiveAvoidanceTime);
639         Объявляет — const FVector AvoidForce = AvoidNormal * AvoidMag * AvoidMagDist * MovingAvoidanceParams.EnvironmentPredictiveAvoidanceStiffness * NearEndScaling;
641         Обновляет SteeringForce операцией += с AvoidForce
643         Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
644           Если (!AvoidForce.IsNearlyZero())
646             Если (UE::MassAvoidance::Tweakables::bEnableDetailedDebug)
649               Вызывает DebugDrawArrow(ObstacleDebugContext, ConPos, ConPos + (Contact.Distance * Contact.Normal), UE::MassAvoidance::ObstacleContactNormalColor, /*HeadSize=*/ 5.f)
650               Вызывает DebugDrawSphere(ObstacleDebugContext, ConPos, 2.5f, UE::MassAvoidance::ObstacleContactNormalColor)
654             Вызывает DebugDrawSphere(ObstacleDebugContext, HitAgentPos, 1.f, UE::MassAvoidance::ObstacleAvoidForceColor)
655             Вызывает DebugDrawCircle(ObstacleDebugContext, HitAgentPos, AgentRadius, UE::MassAvoidance::ObstacleAvoidForceColor)
656             Вызывает DebugDrawLine(ObstacleDebugContext, AgentLocation, HitAgentPos, UE::MassAvoidance::ObstacleAvoidForceColor)
659             Вызывает UE::MassAvoidance::DebugDrawForce(ObstacleDebugContext, HitObPos, HitObPos + AvoidForce, UE::MassAvoidance::ObstacleAvoidForceColor, UE::MassAvoidance::AvoidThickness)
665       Операция — EdgeIndex++
669     Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
671       Объявляет — const FVector EnvironmentAvoidSteeringForce = SteeringForce - OldSteeringForce;
672       Вызывает UE::MassAvoidance::DebugDrawSummedForce(ObstacleDebugContext, AgentLocation + UE::MassAvoidance::DebugAgentAvoidHeightOffset, AgentLocation + UE::MassAvoidance::DebugAgentAvoidHeightOffset + EnvironmentAvoidSteeringForce, UE::MassAvoidance::ObstacleAvoidForceColor)
677       Если (UE::MassAvoidance::Tweakables::bEnableDetailedDebug)
680         Перебор — for (const FEnvironmentContact& Contact : Contacts)
682           Вызывает DebugDrawSphere(ObstacleDebugContext, Contact.Position + FVector(0.f, 0.f, Contact.bBehindTheEdge ? 10.f : 0.f), 5.f, Contact.bBehindTheEdge ? FColor::Black: FColor::Cyan)
689     Объявляет — const FVector SteeringForceBeforeSeparation = SteeringForce;
691     Объявляет — const FVector::FReal ValidBehindDistance = MovingAvoidanceParams.EnvironmentSeparationBehindEdgeDistanceScale * AgentRadius;
693     Перебор — for (const FEnvironmentContact& Contact : Contacts)
695       Если (Contact.bAlongTheEdge && Contact.Distance > -ValidBehindDistance)
698         Объявляет — const FVector::FReal SeparationPenalty = (EnvironmentSeparationAgentRadius + MovingAvoidanceParams.EnvironmentSeparationDistance) - Contact.Distance;
700         Объявляет — FVector::FReal SeparationMag;
702         Объявляет — const FVector::FReal BehindDistanceThreshold = 0.25*AgentRadius;
703         Если (Contact.Distance < -BehindDistanceThreshold)
706           Записывает в SeparationMag значение 10.
708         Иначе
708           Если (MovingAvoidanceParams.EnvironmentSeparationDistance != 0.)
710             Записывает в SeparationMag значение UE::MassNavigation::Smooth(FMath::Clamp(SeparationPenalty / MovingAvoidanceParams.EnvironmentSeparationDistance, 0., 1.))
712           Иначе
714             Записывает в SeparationMag значение 1.
716         Объявляет — const FVector SeparationForce = Contact.Normal * MovingAvoidanceParams.EnvironmentSeparationStiffness * SeparationMag;
718         Обновляет SteeringForce операцией += с SeparationForce
720         Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
721           Вызывает UE_VLOG(ObstacleDebugContext.GetLogOwner(), ObstacleDebugContext.Category, Log, TEXT("EnvironmentSeparationAgentRadius: %f, EnvironmentSeparationDistanc: %f, Distance: %f, SeparationPenalty: %f, SeparationMag: %f, SeparationForce: %s"), EnvironmentSeparationAgentRadius, MovingAvoidanceParams.EnvironmentSeparationDistance, Contact.Distance, SeparationPenalty, SeparationMag, *SeparationForce.ToCompactString() )
731           Если (!SeparationForce.IsNearlyZero())
734             Объявляет — const FVector ZOffset = FVector(0., 0., 7.);
735             Вызывает UE::MassAvoidance::DebugDrawForce(ObstacleDebugContext, Contact.Position + ZOffset, Contact.Position + SeparationForce + ZOffset, UE::MassAvoidance::ObstacleSeparationForceColor, UE::MassAvoidance::SeparationThickness)
743     Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
745       Объявляет — const FVector TotalSeparationForce = SteeringForce - SteeringForceBeforeSeparation;
746       Вызывает UE::MassAvoidance::DebugDrawSummedForce(ObstacleDebugContext, AgentLocation + UE::MassAvoidance::DebugAgentSeparationHeightOffset, AgentLocation + UE::MassAvoidance::DebugAgentSeparationHeightOffset + TotalSeparationForce, UE::MassAvoidance::ObstacleSeparationForceColor)
752       Если (ObstacleDebugContext.ShouldLogEntity())
754         Перебор — for (const FNavigationAvoidanceEdge& Edge : NavEdges.AvoidanceEdges)
756           Объявляет — FVector Offset = FVector(0., 0., 5.);
757           Вызывает DebugDrawLine(ObstacleDebugContext, Offset + Edge.Start, Offset + Edge.End, UE::MassAvoidance::ObstacleColor, /*Thickness=*/2.f)
759           Объявляет — const FVector Middle = Offset + 0.5f * (Edge.Start + Edge.End);
760           Вызывает DebugDrawArrow(ObstacleDebugContext, Middle, Middle + 10. * Edge.LeftDir, UE::MassAvoidance::ObstacleColor, /*HeadSize=*/2.f)
768   Объявляет — const FVector::FReal SeparationAgentRadius = RadiusFragment.Radius * MovingAvoidanceParams.SeparationRadiusScale;
769   Объявляет — const FVector::FReal PredictiveAvoidanceAgentRadius = RadiusFragment.Radius * MovingAvoidanceParams.PredictiveAvoidanceRadiusScale;
772   Объявляет — const FVector DesAcc = UE::MassNavigation::ClampVector(SteeringForce, MaxSteerAccel);
773   Объявляет — const FVector DesVel = UE::MassNavigation::ClampVector(AgentVelocity + DesAcc * DeltaTime, MaximumSpeed);
776   Объявляет — const FNavigationObstacleHashGrid2D& AvoidanceObstacleGrid = NavigationSubsystem->GetObstacleGrid();
778   Вызывает UE::MassAvoidance::FindCloseObstacles(AgentLocation, MovingAvoidanceParams.ObstacleDetectionDistance, AvoidanceObstacleGrid, CloseEntities, UE::MassAvoidance::MaxObstacleResults)
782   Объявляет — const FVector::FReal DistanceCutOffSqr = FMath::Square(MovingAvoidanceParams.ObstacleDetectionDistance);
783   Вызывает ClosestObstacles.Reset()
784   Перебор — for (const FNavigationObstacleHashGrid2D::ItemIDType OtherEntity : CloseEntities)
787     Если (OtherEntity.Entity == Entity)
789       Переходит к следующей итерации — continue;
793     Если (!EntityManager.IsEntityValid(OtherEntity.Entity))
795       Вызывает UE_LOGF(LogAvoidanceObstacles, VeryVerbose, "Close entity is invalid, skipped.")
796       Переходит к следующей итерации — continue;
800     Объявляет — const FTransform& Transform = EntityManager.GetFragmentDataChecked<FTransformFragment>(OtherEntity.Entity).GetTransform();
801     Объявляет — const FVector OtherLocation = Transform.GetLocation();
803     Объявляет — const FVector::FReal SqDist = FVector::DistSquared(AgentLocation, OtherLocation);
804     Если (SqDist > DistanceCutOffSqr)
806       Переходит к следующей итерации — continue;
810     Если (UNLIKELY(!EntitiesToIgnore.IsEmpty()) && EntitiesToIgnore.Contains(OtherEntity.Entity))
812       Переходит к следующей итерации — continue;
815     Объявляет — FSortedObstacle Obstacle;
816     Записывает в Obstacle.LocationCached значение OtherLocation
817     Записывает в Obstacle.Forward значение Transform.GetRotation().GetForwardVector()
818     Записывает в Obstacle.ObstacleItem значение OtherEntity
819     Записывает в Obstacle.SqDist значение SqDist
820     Вызывает ClosestObstacles.Add(Obstacle)
822   Вызывает ClosestObstacles.Sort([](const FSortedObstacle& A, const FSortedObstacle& B) { return A.SqDist < B.SqDist; })
825   Записывает в OldSteeringForce значение SteeringForce
826   Объявляет — FVector TotalAgentSeparationForce = FVector::ZeroVector;
829   Вызывает Colliders.Reset()
830   Цикл — for (int32 Index = 0; Index < ClosestObstacles.Num(); Index++)
832     Объявляет — constexpr int32 MaxColliders = 6;
833     Если (Colliders.Num() >= MaxColliders)
835       Выходит из ближайшего цикла или switch — break;
838     Объявляет — FSortedObstacle& Obstacle = ClosestObstacles[Index];
839     Объявляет — FMassEntityView OtherEntityView(EntityManager, Obstacle.ObstacleItem.Entity);
841     Объявляет — const FMassVelocityFragment* OtherVelocityFragment = OtherEntityView.GetFragmentDataPtr<FMassVelocityFragment>();
842     Объявляет — const FVector OtherVelocity = OtherVelocityFragment != nullptr ? OtherVelocityFragment->Value : FVector::ZeroVector;
845     Объявляет — const FMassMoveTargetFragment* OtherMoveTarget = OtherEntityView.GetFragmentDataPtr<FMassMoveTargetFragment>();
846     Объявляет — const bool bCanAvoid = OtherMoveTarget != nullptr;
847     Объявляет — const bool bOtherIsMoving = OtherMoveTarget ? OtherMoveTarget->GetCurrentAction() == EMassMovementAction::Move : true;
850     Если (EnumHasAnyFlags(Obstacle.ObstacleItem.ItemFlags, EMassNavigationObstacleFlags::HasColliderData))
852       Если (const FMassAvoidanceColliderFragment* ColliderFragment = OtherEntityView.GetFragmentDataPtr<FMassAvoidanceColliderFragment>())
854         Если (ColliderFragment->Type == EMassColliderType::Circle)
856           Объявляет — const FMassCircleCollider Circle = ColliderFragment->GetCircleCollider();
858           Объявляет — FCollider& Collider = Colliders.Add_GetRef(FCollider{});
859           Записывает в Collider.Velocity значение OtherVelocity
860           Записывает в Collider.bCanAvoid значение bCanAvoid
861           Записывает в Collider.bIsMoving значение bOtherIsMoving
862           Записывает в Collider.Radius значение Circle.Radius
863           Записывает в Collider.Location значение Obstacle.LocationCached
865         Иначе
865           Если (ColliderFragment->Type == EMassColliderType::Pill)
867             Объявляет — const FMassPillCollider Pill = ColliderFragment->GetPillCollider();
869             Объявляет — FCollider& Collider = Colliders.Add_GetRef(FCollider{});
870             Записывает в Collider.Velocity значение OtherVelocity
871             Записывает в Collider.bCanAvoid значение bCanAvoid
872             Записывает в Collider.bIsMoving значение bOtherIsMoving
873             Записывает в Collider.Radius значение Pill.Radius
874             Записывает в Collider.Location значение Obstacle.LocationCached + (Pill.HalfLength * Obstacle.Forward)
876             Если (Colliders.Num() < MaxColliders)
878               Объявляет — FCollider& Collider2 = Colliders.Add_GetRef(FCollider{});
879               Записывает в Collider2.Velocity значение OtherVelocity
880               Записывает в Collider2.bCanAvoid значение bCanAvoid
881               Записывает в Collider2.bIsMoving значение bOtherIsMoving
882               Записывает в Collider2.Radius значение Pill.Radius
883               Записывает в Collider2.Location значение Obstacle.LocationCached + (-Pill.HalfLength * Obstacle.Forward)
888     Иначе
890       Объявляет — FCollider& Collider = Colliders.Add_GetRef(FCollider{});
891       Записывает в Collider.Location значение Obstacle.LocationCached
892       Записывает в Collider.Velocity значение OtherVelocity
893       Записывает в Collider.Radius значение OtherEntityView.GetFragmentData<FAgentRadiusFragment>().Radius
894       Записывает в Collider.bCanAvoid значение bCanAvoid
895       Записывает в Collider.bIsMoving значение bOtherIsMoving
900   Перебор — for (const FCollider& Collider : Colliders)
902     Объявляет — bool bHasForcedNormal = false;
903     Объявляет — FVector ForcedNormal = FVector::ZeroVector;
905     Если (Collider.bCanAvoid == false)
909       Объявляет — const FVector::FReal MinClearance = 2. * AgentRadius * MovingAvoidanceParams.StaticObstacleClearanceScale;
912       Объявляет — FVector::FReal MaxDist = -1.;
913       Объявляет — FVector ClosestPoint = FVector::ZeroVector;
914       Перебор — for (const FNavigationAvoidanceEdge& Edge : NavEdges.AvoidanceEdges)
916         Объявляет — const FVector Point = FMath::ClosestPointOnSegment(Collider.Location, Edge.Start, Edge.End);
917         Объявляет — const FVector Offset = Collider.Location - Point;
918         Если (FVector::DotProduct(Offset, Edge.LeftDir) < 0.)
921           Переходит к следующей итерации — continue;
924         Объявляет — const FVector::FReal OffsetLength = Offset.Length();
925         Объявляет — const bool bTooNarrow = (OffsetLength - Collider.Radius) < MinClearance;
926         Если (bTooNarrow)
928           Если (OffsetLength > MaxDist)
930             Записывает в MaxDist значение OffsetLength
931             Записывает в ClosestPoint значение Point
936       Если (MaxDist != -1.)
939         Записывает в ForcedNormal значение (Collider.Location - ClosestPoint).GetSafeNormal()
940         Записывает в bHasForcedNormal значение true
944     Объявляет — FVector RelPos = AgentLocation - Collider.Location;
945     Записывает в RelPos.Z значение 0.
946     Объявляет — const FVector RelVel = DesVel - Collider.Velocity;
947     Объявляет — const FVector::FReal ConDist = RelPos.Size();
948     Объявляет — const FVector ConNorm = ConDist > 0. ? RelPos / ConDist : FVector::ForwardVector;
950     Объявляет — FVector SeparationNormal = ConNorm;
951     Если (bHasForcedNormal)
954       Объявляет — const FVector RelVelNorm = RelVel.GetSafeNormal();
955       Объявляет — const FVector::FReal Blend = FMath::Max(0., -FVector::DotProduct(ConNorm, RelVelNorm));
956       Записывает в SeparationNormal значение FMath::Lerp(ConNorm, ForcedNormal, Blend).GetSafeNormal()
960     Объявляет — const FVector::FReal StandingScaling = Collider.bIsMoving ? 1. : MovingAvoidanceParams.StandingObstacleAvoidanceScale;
963     Объявляет — const FVector::FReal PenSep = (SeparationAgentRadius + Collider.Radius + MovingAvoidanceParams.ObstacleSeparationDistance) - ConDist;
964     Объявляет — const FVector::FReal SeparationMag = FMath::Square(FMath::Clamp(PenSep / MovingAvoidanceParams.ObstacleSeparationDistance, 0., 1.));
965     Объявляет — const FVector SepForce = SeparationNormal * MovingAvoidanceParams.ObstacleSeparationStiffness;
966     Объявляет — const FVector SeparationForce = SepForce * SeparationMag * StandingScaling;
968     Обновляет SteeringForce операцией += с SeparationForce
969     Обновляет TotalAgentSeparationForce операцией += с SeparationForce
972     Объявляет — const FVector::FReal CPA = UE::MassAvoidance::ComputeClosestPointOfApproach(RelPos, RelVel, PredictiveAvoidanceAgentRadius + Collider.Radius, MovingAvoidanceParams.PredictiveAvoidanceTime);
975     Объявляет — const FVector AvoidRelPos = RelPos + RelVel * CPA;
976     Объявляет — const FVector::FReal AvoidDist = AvoidRelPos.Size();
977     Объявляет — const FVector AvoidConNormal = AvoidDist > UE_KINDA_SMALL_NUMBER ? (AvoidRelPos / AvoidDist) : FVector::ForwardVector;
979     Объявляет — FVector AvoidNormal = AvoidConNormal;
980     Если (bHasForcedNormal)
983       Объявляет — const FVector RelVelNorm = RelVel.GetSafeNormal();
984       Объявляет — const FVector::FReal Blend = FMath::Max(0., -FVector::DotProduct(AvoidConNormal, RelVelNorm));
985       Записывает в AvoidNormal значение FMath::Lerp(AvoidConNormal, ForcedNormal, Blend).GetSafeNormal()
988     Объявляет — const FVector::FReal AvoidPenetration = (PredictiveAvoidanceAgentRadius + Collider.Radius + MovingAvoidanceParams.PredictiveAvoidanceDistance) - AvoidDist;
989     Объявляет — const FVector::FReal AvoidMag = FMath::Square(FMath::Clamp(AvoidPenetration / MovingAvoidanceParams.PredictiveAvoidanceDistance, 0., 1.));
990     Объявляет — const FVector::FReal AvoidMagDist = (1. - (CPA * InvPredictiveAvoidanceTime));
991     Объявляет — const FVector AvoidForce = AvoidNormal * AvoidMag * AvoidMagDist * MovingAvoidanceParams.ObstaclePredictiveAvoidanceStiffness * StandingScaling;
993     Обновляет SteeringForce операцией += с AvoidForce
995     Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
997       Вызывает UE::MassAvoidance::DebugDrawCylinder(AgentDebugContext, Collider.Location, Collider.Location + UE::MassAvoidance::DebugLowCylinderOffset, Collider.Radius, UE::MassAvoidance::AgentsColor)
1000       Если (bHasForcedNormal)
1002         Вызывает UE::MassAvoidance::DebugDrawCylinder(BaseDebugContext, Collider.Location, Collider.Location + UE::MassAvoidance::DebugAgentHeightOffset, Collider.Radius, FColor::Red)
1007       Если (!SeparationForce.IsNearlyZero())
1009         Вызывает UE::MassAvoidance::DebugDrawForce(AgentDebugContext, Collider.Location + UE::MassAvoidance::DebugAgentSeparationHeightOffset, Collider.Location + UE::MassAvoidance::DebugAgentSeparationHeightOffset + SeparationForce, Collider.bIsMoving ? UE::MassAvoidance::AgentSeparationForceColor : UE::MassAvoidance::AgentsNotMovingSeparationColor, UE::MassAvoidance::SeparationThickness)
1016       Если (UE::MassAvoidance::Tweakables::bEnableDetailedDebug)
1018         Вызывает UE::MassAvoidance::DebugDrawCircle(AgentDebugContext, Collider.Location, Collider.Radius + MovingAvoidanceParams.PredictiveAvoidanceDistance, UE::MassAvoidance::AgentsColor)
1019         Вызывает UE::MassAvoidance::DebugDrawCircle(AgentDebugContext, Collider.Location, Collider.Radius + MovingAvoidanceParams.ObstacleSeparationDistance, UE::MassAvoidance::AgentSeparationForceColor)
1022       Если (AvoidForce.Size() > 0.)
1025         Вызывает UE::MassAvoidance::DebugDrawHitPosition(AgentDebugContext, AgentLocation, DesVel, CPA, PredictiveAvoidanceAgentRadius, UE::MassAvoidance::CurrentAgentColor)
1028         Объявляет — const FColor ColliderColor = Collider.bIsMoving ? UE::MassAvoidance::AgentsColor : UE::MassAvoidance::AgentsNotMovingColor;
1029         Вызывает UE::MassAvoidance::DebugDrawHitPosition(AgentDebugContext, Collider.Location, Collider.Velocity, CPA, Collider.Radius, ColliderColor)
1031         Объявляет — const FVector OtherHitPosition = Collider.Location + (Collider.Velocity * CPA);
1033         Вызывает UE::MassAvoidance::DebugDrawCylinder(AgentDebugContext, Collider.Location, Collider.Location + UE::MassAvoidance::DebugAgentHeightOffset, AgentRadius, ColliderColor)
1037         Вызывает UE::MassAvoidance::DebugDrawForce(AgentDebugContext, OtherHitPosition + UE::MassAvoidance::DebugAgentAvoidHeightOffset, OtherHitPosition + UE::MassAvoidance::DebugAgentAvoidHeightOffset + AvoidForce, UE::MassAvoidance::AgentAvoidForceColor, UE::MassAvoidance::AvoidThickness)
1046   Объявляет — FVector AccumulatedAvoidanceForce = SteeringForce - Force.Value;
1047   Обновляет AccumulatedAvoidanceForce операцией *= с NearStartScaling * NearEndScaling
1048   Записывает в SteeringForce значение Force.Value + AccumulatedAvoidanceForce
1051   Если (bPreventBackwardMovement && bHasDesiredMovementFragments)
1053     Объявляет — FMassDesiredMovementFragment& DesiredMovement = DesiredMovementList[EntityIt];
1055     Объявляет — const FVector TempDesiredVelocity = DesiredMovement.DesiredVelocity + (UE::MassNavigation::ClampVector(SteeringForce, MaxSteerAccel) * DeltaTime);
1056     Объявляет — const FVector PredictedDesiredVelocity = TempDesiredVelocity.GetClampedToMaxSize(MovementParams.MaxSpeed);
1058     Объявляет — constexpr FVector::FReal Cos45 = 0.707;
1059     Объявляет — const FVector::FReal Dot = PredictedDesiredVelocity.GetSafeNormal().Dot(MoveTarget.Forward);
1060     Если (Dot < Cos45)
1064       Объявляет — const FVector::FReal ForwardComponent = FMath::Abs(SteeringForce.Dot(MoveTarget.Forward));
1065       Записывает в SteeringForce значение ForwardComponent * MoveTarget.Forward
1069     Объявляет — constexpr FVector::FReal MinSpeed = 20;
1070     Объявляет — const bool bSlowing = PredictedDesiredVelocity.SizeSquared() < DesiredMovement.DesiredVelocity.SizeSquared();
1071     Если (bSlowing && PredictedDesiredVelocity.Size() < MinSpeed)
1073       Записывает в DesiredMovement.DesiredVelocity значение FVector::ZeroVector
1074       Записывает в SteeringForce значение FVector::ZeroVector
1078   Записывает в Force.Value значение UE::MassNavigation::ClampVector(SteeringForce, MaxSteerAccel)
1080   Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
1081     Объявляет — const FVector AgentAvoidSteeringForce = SteeringForce - OldSteeringForce;
1084     Вызывает UE::MassAvoidance::DebugDrawSummedForce(AgentDebugContext, AgentLocation + UE::MassAvoidance::DebugAgentSeparationHeightOffset, AgentLocation + UE::MassAvoidance::DebugAgentSeparationHeightOffset + TotalAgentSeparationForce, UE::MassAvoidance::AgentSeparationForceColor)
1090     Вызывает UE::MassAvoidance::DebugDrawSummedForce(AgentDebugContext, AgentLocation + UE::MassAvoidance::DebugAgentAvoidHeightOffset, AgentLocation + UE::MassAvoidance::DebugAgentAvoidHeightOffset + AgentAvoidSteeringForce, UE::MassAvoidance::AgentAvoidForceColor)
1096     Вызывает UE::MassAvoidance::DebugDrawArrow(BaseDebugContext, AgentLocation + UE::MassAvoidance::DebugOutputForcesHeight, AgentLocation + UE::MassAvoidance::DebugOutputForcesHeight + Force.Value, UE::MassAvoidance::FinalSteeringForceColor, UE::MassAvoidance::SteeringArrowHeadSize, UE::MassAvoidance::SteeringThickness)
```

<a id="sym-29432"></a>

## UMassMovingAvoidanceProcessor::Execute::__anon683177db0202::__anon683177db0302

Plugins/AI/MassAI/Source/MassNavigation/Private/MassAvoidanceProcessors.cpp, строка 822 · function

```
UMassMovingAvoidanceProcessor::Execute::__anon683177db0202::__anon683177db0302(const FSortedObstacle& A, const FSortedObstacle& B)
```

Лямбда AST · строки 822–822

```
822 Захват лямбды — []
822 Возвращает A.SqDist < B.SqDist
```

<a id="sym-29433"></a>

## UMassStandingAvoidanceProcessor::UMassStandingAvoidanceProcessor

Plugins/AI/MassAI/Source/MassNavigation/Private/MassAvoidanceProcessors.cpp, строка 1108 · function

```
UMassStandingAvoidanceProcessor::UMassStandingAvoidanceProcessor()
```

AST · строки 1108–1115

```
1109 Инициализирует — : EntityQuery(*this)
1111 Записывает в bAutoRegisterWithProcessingPhases значение true
1112 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
1113 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::Avoidance
1114 Вызывает ExecutionOrder.ExecuteAfter.Add(TEXT("MassMovingAvoidanceProcessor"))
```

<a id="sym-29434"></a>

## UMassStandingAvoidanceProcessor::ConfigureQueries

Plugins/AI/MassAI/Source/MassNavigation/Private/MassAvoidanceProcessors.cpp, строка 1117 · function

```
void UMassStandingAvoidanceProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 1117–1140

```
1119 Вызывает EntityQuery.AddRequirement<FMassGhostLocationFragment>(EMassFragmentAccess::ReadWrite)
1120 Вызывает EntityQuery.AddRequirement<FMassNavigationEdgesFragment>(EMassFragmentAccess::ReadOnly)
1121 Вызывает EntityQuery.AddRequirement<FMassMoveTargetFragment>(EMassFragmentAccess::ReadOnly)
1122 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
1123 Вызывает EntityQuery.AddRequirement<FAgentRadiusFragment>(EMassFragmentAccess::ReadOnly)
1124 Вызывает EntityQuery.AddRequirement<FMassAvoidanceEntitiesToIgnoreFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
1125 Вызывает EntityQuery.AddTagRequirement<FMassMediumLODTag>(EMassFragmentPresence::None)
1126 Вызывает EntityQuery.AddTagRequirement<FMassLowLODTag>(EMassFragmentPresence::None)
1127 Вызывает EntityQuery.AddTagRequirement<FMassOffLODTag>(EMassFragmentPresence::None)
1128 Вызывает EntityQuery.AddConstSharedRequirement<FMassStandingAvoidanceParameters>(EMassFragmentPresence::All)
1129 Вызывает EntityQuery.AddSubsystemRequirement<UMassNavigationSubsystem>(EMassFragmentAccess::ReadOnly)
1132 Вызывает EntityQuery.AddIndirectFragmentRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
1133 Вызывает EntityQuery.AddIndirectFragmentRequirement<FAgentRadiusFragment>(EMassFragmentAccess::ReadOnly)
1134 Вызывает EntityQuery.AddIndirectFragmentRequirement<FMassMoveTargetFragment>(EMassFragmentAccess::ReadOnly)
1135 Вызывает EntityQuery.AddIndirectFragmentRequirement<FMassGhostLocationFragment>(EMassFragmentAccess::ReadOnly)
1137 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
1138   Вызывает EntityQuery.DebugEnableEntityOwnerLogging()
```

<a id="sym-29435"></a>

## UMassStandingAvoidanceProcessor::Execute

Plugins/AI/MassAI/Source/MassNavigation/Private/MassAvoidanceProcessors.cpp, строка 1142 · function

```
void UMassStandingAvoidanceProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 1142–1410

```
1144 Вызывает QUICK_SCOPE_CYCLE_COUNTER(UMassStandingAvoidanceProcessor)
1146 Объявляет — UWorld* DebugDrawWorld = UE::Mass::Debug::GetDebugDrawWorld(Context);
1149 Вызывает EntityQuery.ForEachEntityChunk(Context, [FallbackLogOwner = this, &EntityManager, DebugDrawWorld](FMassExecutionContext& Context) { const UMassNavigationSubsystem* NavigationSubsystem = Context.GetSubsystem<UMassNavigationSubsystem>(); if (!NavigationSubsystem) { return; } const float DeltaTime = Context.GetDeltaTimeSeconds(); const TArrayView<FMassGhostLocationFragment> GhostList = Context.GetMutableFragmentView<FMassGhostLocationFragment>(); const TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>(); const TConstArrayView<FAgentRadiusFragment> RadiusList = Context.GetFragmentView<FAgentRadiusFragment>(); const TConstArrayView<FMassAvoidanceEntitiesToIgnoreFragment> EntitiesToIgnoreList = Context.GetFragmentView<FMassAvoidanceEntitiesToIgnoreFragment>(); const TConstArrayView<FMassMoveTargetFragment> MoveTargetList = Context.GetFragmentView<FMassMoveTargetFragment>(); const FMassStandingAvoidanceParameters& StandingParams = Context.GetConstSharedFragment<FMassStandingAvoidanceParameters>(); const FVector::FReal GhostSeparationDistance = StandingParams.GhostSeparationDistance; const FVector::FReal GhostSeparationStiffness = StandingParams.GhostSeparationStiffness; const FVector::FReal MovingSeparationDistance = StandingParams.GhostSeparationDistance * StandingParams.MovingObstacleAvoidanceScale; const FVector::FReal MovingSeparationStiffness = StandingParams.GhostSeparationStiffness * StandingParams.MovingObstacleAvoidanceScale; // Arrays used to store close agents TArray<FMassNavigationObstacleItem, TFixedAllocator<UE::MassAvoidance::MaxObstacleResults>> CloseEntities; struct FSortedObstacle { FSortedObstacle() = default; FSortedObstacle(const FMassEntityHandle InEntity, const FVector InLocation, const FVector InForward, const FVector::FReal InDistSq) : Entity(InEntity) , Location(InLocation) , Forward(InForward) , DistSq(InDistSq) {} FMassEntityHandle Entity; FVector Location = FVector::ZeroVector; FVector Forward = FVector::ForwardVector; FVector::FReal DistSq = 0.; }; TArray<FSortedObstacle, TFixedAllocator<UE::MassAvoidance::MaxObstacleResults>> ClosestObstacles; for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { // @todo: this check should eventually be part of the query. const FMassMoveTargetFragment& MoveTarget = MoveTargetList[EntityIt]; if (MoveTarget.GetCurrentAction() != EMassMovementAction::Stand) { continue; } FMassGhostLocationFragment& Ghost = GhostList[EntityIt]; // Skip if the ghost is not valid for this movement action yet. if (Ghost.IsValid(MoveTarget.GetCurrentActionID()) == false) { continue; } const FTransformFragment& Location = LocationList[EntityIt]; const FAgentRadiusFragment& Radius = RadiusList[EntityIt]; TConstArrayView<FMassEntityHandle> EntitiesToIgnore = EntitiesToIgnoreList.IsEmpty() ? TConstArrayView<FMassEntityHandle>() : EntitiesToIgnoreList[EntityIt].EntitiesToIgnore; FMassEntityHandle Entity = Context.GetEntity(EntityIt); const FVector AgentLocation = Location.GetTransform().GetTranslation(); const FVector::FReal AgentRadius = Radius.Radius; // Steer ghost to move target. const FVector::FReal SteerK = 1. / StandingParams.GhostSteeringReactionTime; constexpr FVector::FReal SteeringMinDistance = 1.; // Do not bother to steer if the distance is less than this. FVector SteerDirection = FVector::ZeroVector; FVector Delta = MoveTarget.Center - Ghost.Location; Delta.Z = 0.; const FVector::FReal Distance = Delta.Size(); FVector::FReal SpeedFade = 0.; if (Distance > SteeringMinDistance) { SteerDirection = Delta / Distance; SpeedFade = FMath::Clamp(Distance / FMath::Max(KINDA_SMALL_NUMBER, StandingParams.GhostStandSlowdownRadius), 0., 1.); } const FVector GhostDesiredVelocity = SteerDirection * StandingParams.GhostMaxSpeed * SpeedFade; FVector GhostSteeringForce = SteerK * (GhostDesiredVelocity - Ghost.Velocity); // Goal force // Find close obstacles // @todo: optimize FindCloseObstacles() and cache results. We're intentionally using agent location here, to allow to share the results with moving avoidance.
			const FNavigationObstacleHashGrid2D& ObstacleGrid = NavigationSubsystem->GetObstacleGrid();
			UE::MassAvoidance::FindCloseObstacles(AgentLocation, StandingParams.GhostObstacleDetectionDistance, ObstacleGrid, CloseEntities, UE::MassAvoidance::MaxObstacleResults);

			// Remove unwanted and find the closest in the CloseEntities
			const FVector::FReal DistanceCutOffSqr = FMath::Square(StandingParams.GhostObstacleDetectionDistance);
			ClosestObstacles.Reset();
			for (const FNavigationObstacleHashGrid2D::ItemIDType OtherEntity : CloseEntities)
			{
				// Skip self
				if (OtherEntity.Entity == Entity)
				{
					continue;
				}

				// Skip invalid entities.
				if (!EntityManager.IsEntityValid(OtherEntity.Entity))
				{
					UE_LOGF(LogAvoidanceObstacles, VeryVerbose, "Close entity is invalid, skipped.");
					continue;
				}

				// Skip too far
				const FTransformFragment& OtherTransform = EntityManager.GetFragmentDataChecked<FTransformFragment>(OtherEntity.Entity);
				const FVector OtherLocation = OtherTransform.GetTransform().GetLocation();
				const FVector::FReal DistSq = FVector::DistSquared(AgentLocation, OtherLocation);
				if (DistSq > DistanceCutOffSqr)
				{
					continue;
				}

				// Skip entities to ignore
				if (UNLIKELY(!EntitiesToIgnore.IsEmpty()) && EntitiesToIgnore.Contains(OtherEntity.Entity))
				{
					continue;
				}
				
				ClosestObstacles.Emplace(OtherEntity.Entity, OtherLocation, OtherTransform.GetTransform().GetRotation().GetForwardVector(), DistSq);
			}
			ClosestObstacles.Sort([](const FSortedObstacle& A, const FSortedObstacle& B) { return A.DistSq < B.DistSq; });

			const FVector::FReal GhostRadius = AgentRadius * StandingParams.GhostSeparationRadiusScale;

#if WITH_MASSGAMEPLAY_DEBUG
			const UE::MassAvoidance::FDebugContext AgentDebugContext(Context, FallbackLogOwner, LogAvoidanceAgents, DebugDrawWorld, Entity, EntityIt);

			// Draw entity
			UE::MassAvoidance::DebugDrawCylinder(AgentDebugContext, AgentLocation, AgentLocation + UE::MassAvoidance::DebugAgentHeightOffset,
				AgentRadius, UE::MassAvoidance::CurrentAgentColor);

			// Draw ghost
			UE::MassAvoidance::DebugDrawCylinder(AgentDebugContext, Ghost.Location, Ghost.Location + UE::MassAvoidance::DebugAgentHeightOffset,
				AgentRadius, UE::MassAvoidance::GhostColor);
#endif // WITH_MASSGAMEPLAY_DEBUG
			
			// Compute forces
			constexpr int32 MaxCloseObstacleTreated = 6;
			const int32 NumCloseObstacles = FMath::Min(ClosestObstacles.Num(), MaxCloseObstacleTreated);
			for (int32 Index = 0; Index < NumCloseObstacles; Index++)
			{
				FSortedObstacle& OtherAgent = ClosestObstacles[Index];
				FMassEntityView OtherEntityView(EntityManager, OtherAgent.Entity);

				const FVector::FReal OtherRadius = OtherEntityView.GetFragmentData<FAgentRadiusFragment>().Radius;
				const FVector::FReal TotalRadius = GhostRadius + OtherRadius;

#if WITH_MASSGAMEPLAY_DEBUG
				// Draw other agent
				UE::MassAvoidance::DebugDrawCylinder(AgentDebugContext, OtherAgent.Location, OtherAgent.Location + UE::MassAvoidance::DebugAgentHeightOffset,
					OtherRadius, UE::MassAvoidance::AgentsColor);
#endif // WITH_MASSGAMEPLAY_DEBUG
				
				// @todo: this is heavy fragment to access, see if we could handle this differently.
				const FMassMoveTargetFragment* OtherMoveTarget = OtherEntityView.GetFragmentDataPtr<FMassMoveTargetFragment>();
				const FMassGhostLocationFragment* OtherGhost = OtherEntityView.GetFragmentDataPtr<FMassGhostLocationFragment>();

				const bool bOtherHasGhost = OtherMoveTarget != nullptr && OtherGhost != nullptr
											&& OtherMoveTarget->GetCurrentAction() == EMassMovementAction::Stand
											&& OtherGhost->IsValid(OtherMoveTarget->GetCurrentActionID());

				// If other has ghost active, avoid that, else avoid the actual agent.
				if (bOtherHasGhost)
				{
					// Avoid the other agent more, when it is further away from its goal location.
					const FVector::FReal OtherDistanceToGoal = FVector::Distance(OtherGhost->Location, OtherMoveTarget->Center);
					const FVector::FReal OtherSteerFade = FMath::Clamp(OtherDistanceToGoal / StandingParams.GhostToTargetMaxDeviation, 0., 1.);
					const FVector::FReal SeparationStiffness = FMath::Lerp(GhostSeparationStiffness, MovingSeparationStiffness, OtherSteerFade);

					// Ghost separation
					FVector RelPos = Ghost.Location - OtherGhost->Location;
					RelPos.Z = 0.; // we assume we work on a flat plane for now
					const FVector::FReal ConDist = RelPos.Size();
					const FVector ConNorm = ConDist > 0. ? RelPos / ConDist : FVector::ForwardVector;

					// Separation force (stay away from obstacles if possible)
					const FVector::FReal PenSep = (TotalRadius + GhostSeparationDistance) - ConDist;
					const FVector::FReal SeparationMag = UE::MassNavigation::Smooth(FMath::Clamp(PenSep / GhostSeparationDistance, 0., 1.));
					const FVector SeparationForce = ConNorm * SeparationStiffness * SeparationMag;

					GhostSteeringForce += SeparationForce;

#if WITH_MASSGAMEPLAY_DEBUG					
					// Draw agent avoid force
					UE::MassAvoidance::DebugDrawForce(AgentDebugContext,
						Ghost.Location + UE::MassAvoidance::DebugAgentHeightOffset,
						Ghost.Location + UE::MassAvoidance::DebugAgentHeightOffset + SeparationForce,
						UE::MassAvoidance::AgentAvoidForceColor, UE::MassAvoidance::AvoidThickness);
#endif // WITH_MASSGAMEPLAY_DEBUG
				}
				else
				{
					// Avoid more when the avoidance other is in front,
					const FVector DirToOther = (OtherAgent.Location - Ghost.Location).GetSafeNormal();
					const FVector::FReal DirectionalFade = FMath::Square(FMath::Max(0., FVector::DotProduct(MoveTarget.Forward, DirToOther)));
					const FVector::FReal DirectionScale = FMath::Lerp(StandingParams.MovingObstacleDirectionalScale, 1., DirectionalFade);

					// Treat the other agent as a 2D capsule protruding towards forward.
 					const FVector OtherBasePosition = OtherAgent.Location;
					const FVector OtherPersonalSpacePosition = OtherAgent.Location + OtherAgent.Forward * OtherRadius * StandingParams.MovingObstaclePersonalSpaceScale * DirectionScale;
					const FVector OtherLocation = FMath::ClosestPointOnSegment(Ghost.Location, OtherBasePosition, OtherPersonalSpacePosition);

					FVector RelPos = Ghost.Location - OtherLocation;
					RelPos.Z = 0.;
					const FVector::FReal ConDist = RelPos.Size();
					const FVector ConNorm = ConDist > 0. ? RelPos / ConDist : FVector::ForwardVector;

					// Separation force (stay away from obstacles if possible)
					const FVector::FReal PenSep = (TotalRadius + MovingSeparationDistance) - ConDist;
					const FVector::FReal SeparationMag = UE::MassNavigation::Smooth(FMath::Clamp(PenSep / MovingSeparationDistance, 0., 1.));
					const FVector SeparationForce = ConNorm * MovingSeparationStiffness * SeparationMag;

					GhostSteeringForce += SeparationForce;

#if WITH_MASSGAMEPLAY_DEBUG
					// Draw agent avoid force
					UE::MassAvoidance::DebugDrawForce(AgentDebugContext,
						OtherBasePosition + UE::MassAvoidance::DebugAgentHeightOffset,
						OtherBasePosition + UE::MassAvoidance::DebugAgentHeightOffset + SeparationForce,
						UE::MassAvoidance::AgentAvoidForceColor, UE::MassAvoidance::AvoidThickness);
#endif // WITH_MASSGAMEPLAY_DEBUG
				}
			}

			GhostSteeringForce.Z = 0.;
			GhostSteeringForce = UE::MassNavigation::ClampVector(GhostSteeringForce, StandingParams.GhostMaxAcceleration); // Assume unit mass

#if WITH_MASSGAMEPLAY_DEBUG
			// Draw total steering force
			UE::MassAvoidance::DebugDrawSummedForce(AgentDebugContext,
				AgentLocation + UE::MassAvoidance::DebugAgentHeightOffset,
				AgentLocation + UE::MassAvoidance::DebugAgentHeightOffset + GhostSteeringForce,
				UE::MassAvoidance::GhostSteeringForceColor);
#endif // WITH_MASSGAMEPLAY_DEBUG
			
			Ghost.Velocity += GhostSteeringForce * DeltaTime;
			Ghost.Velocity.Z = 0.;
			
			// Damping
			FMath::ExponentialSmoothingApprox(Ghost.Velocity, FVector::ZeroVector, DeltaTime, StandingParams.GhostVelocityDampingTime);
			
			Ghost.Location += Ghost.Velocity * DeltaTime;

			// Don't let the ghost location too far from move target center. const FVector DirToCenter = Ghost.Location - MoveTarget.Center; const FVector::FReal DistToCenter = DirToCenter.Length(); if (DistToCenter > StandingParams.GhostToTargetMaxDeviation) { Ghost.Location = MoveTarget.Center + DirToCenter * (StandingParams.GhostToTargetMaxDeviation / DistToCenter); } } })
```

<a id="sym-29436"></a>

## UMassStandingAvoidanceProcessor::Execute::__anon683177db0402

Plugins/AI/MassAI/Source/MassNavigation/Private/MassAvoidanceProcessors.cpp, строка 1150 · function

```
UMassStandingAvoidanceProcessor::Execute::__anon683177db0402(FMassExecutionContext& Context)
```

Лямбда AST · строки 1150–1408

```
1149 Захват лямбды — [FallbackLogOwner = this, &EntityManager, DebugDrawWorld]
1151 Объявляет — const UMassNavigationSubsystem* NavigationSubsystem = Context.GetSubsystem<UMassNavigationSubsystem>();
1152 Если (!NavigationSubsystem)
1154   Завершает вызов без значения
1156 Объявляет — const float DeltaTime = Context.GetDeltaTimeSeconds();
1158 Объявляет — const TArrayView<FMassGhostLocationFragment> GhostList = Context.GetMutableFragmentView<FMassGhostLocationFragment>();
1159 Объявляет — const TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>();
1160 Объявляет — const TConstArrayView<FAgentRadiusFragment> RadiusList = Context.GetFragmentView<FAgentRadiusFragment>();
1161 Объявляет — const TConstArrayView<FMassAvoidanceEntitiesToIgnoreFragment> EntitiesToIgnoreList = Context.GetFragmentView<FMassAvoidanceEntitiesToIgnoreFragment>();
1162 Объявляет — const TConstArrayView<FMassMoveTargetFragment> MoveTargetList = Context.GetFragmentView<FMassMoveTargetFragment>();
1163 Объявляет — const FMassStandingAvoidanceParameters& StandingParams = Context.GetConstSharedFragment<FMassStandingAvoidanceParameters>();
1165 Объявляет — const FVector::FReal GhostSeparationDistance = StandingParams.GhostSeparationDistance;
1166 Объявляет — const FVector::FReal GhostSeparationStiffness = StandingParams.GhostSeparationStiffness;
1168 Объявляет — const FVector::FReal MovingSeparationDistance = StandingParams.GhostSeparationDistance * StandingParams.MovingObstacleAvoidanceScale;
1169 Объявляет — const FVector::FReal MovingSeparationStiffness = StandingParams.GhostSeparationStiffness * StandingParams.MovingObstacleAvoidanceScale;
1172 Объявляет — TArray<FMassNavigationObstacleItem, TFixedAllocator<UE::MassAvoidance::MaxObstacleResults>> CloseEntities;
1174 Операция — struct FSortedObstacle { FSortedObstacle() = default; FSortedObstacle(const FMassEntityHandle InEntity, const FVector InLocation, const FVector InForward, const FVector::FReal InDistSq) : Entity(InEntity) , Location(InLocation) , Forward(InForward) , DistSq(InDistSq) {} FMassEntityHandle Entity; FVector Location = FVector::ZeroVector; FVector Forward = FVector::ForwardVector; FVector::FReal DistSq = 0.; }
1189 Объявляет — TArray<FSortedObstacle, TFixedAllocator<UE::MassAvoidance::MaxObstacleResults>> ClosestObstacles;
1191 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
1194   Объявляет — const FMassMoveTargetFragment& MoveTarget = MoveTargetList[EntityIt];
1195   Если (MoveTarget.GetCurrentAction() != EMassMovementAction::Stand)
1197     Переходит к следующей итерации — continue;
1200   Объявляет — FMassGhostLocationFragment& Ghost = GhostList[EntityIt];
1202   Если (Ghost.IsValid(MoveTarget.GetCurrentActionID()) == false)
1204     Переходит к следующей итерации — continue;
1207   Объявляет — const FTransformFragment& Location = LocationList[EntityIt];
1208   Объявляет — const FAgentRadiusFragment& Radius = RadiusList[EntityIt];
1210   Объявляет — TConstArrayView<FMassEntityHandle> EntitiesToIgnore = EntitiesToIgnoreList.IsEmpty() ? TConstArrayView<FMassEntityHandle>() : EntitiesToIgnoreList[EntityIt].EntitiesToIgnore;
1215   Объявляет — FMassEntityHandle Entity = Context.GetEntity(EntityIt);
1216   Объявляет — const FVector AgentLocation = Location.GetTransform().GetTranslation();
1217   Объявляет — const FVector::FReal AgentRadius = Radius.Radius;
1220   Объявляет — const FVector::FReal SteerK = 1. / StandingParams.GhostSteeringReactionTime;
1221   Объявляет — constexpr FVector::FReal SteeringMinDistance = 1.;
1223   Объявляет — FVector SteerDirection = FVector::ZeroVector;
1224   Объявляет — FVector Delta = MoveTarget.Center - Ghost.Location;
1225   Записывает в Delta.Z значение 0.
1226   Объявляет — const FVector::FReal Distance = Delta.Size();
1227   Объявляет — FVector::FReal SpeedFade = 0.;
1228   Если (Distance > SteeringMinDistance)
1230     Записывает в SteerDirection значение Delta / Distance
1231     Записывает в SpeedFade значение FMath::Clamp(Distance / FMath::Max(KINDA_SMALL_NUMBER, StandingParams.GhostStandSlowdownRadius), 0., 1.)
1234   Объявляет — const FVector GhostDesiredVelocity = SteerDirection * StandingParams.GhostMaxSpeed * SpeedFade;
1235   Объявляет — FVector GhostSteeringForce = SteerK * (GhostDesiredVelocity - Ghost.Velocity);
1239   Объявляет — const FNavigationObstacleHashGrid2D& ObstacleGrid = NavigationSubsystem->GetObstacleGrid();
1240   Вызывает UE::MassAvoidance::FindCloseObstacles(AgentLocation, StandingParams.GhostObstacleDetectionDistance, ObstacleGrid, CloseEntities, UE::MassAvoidance::MaxObstacleResults)
1243   Объявляет — const FVector::FReal DistanceCutOffSqr = FMath::Square(StandingParams.GhostObstacleDetectionDistance);
1244   Вызывает ClosestObstacles.Reset()
1245   Перебор — for (const FNavigationObstacleHashGrid2D::ItemIDType OtherEntity : CloseEntities)
1248     Если (OtherEntity.Entity == Entity)
1250       Переходит к следующей итерации — continue;
1254     Если (!EntityManager.IsEntityValid(OtherEntity.Entity))
1256       Вызывает UE_LOGF(LogAvoidanceObstacles, VeryVerbose, "Close entity is invalid, skipped.")
1257       Переходит к следующей итерации — continue;
1261     Объявляет — const FTransformFragment& OtherTransform = EntityManager.GetFragmentDataChecked<FTransformFragment>(OtherEntity.Entity);
1262     Объявляет — const FVector OtherLocation = OtherTransform.GetTransform().GetLocation();
1263     Объявляет — const FVector::FReal DistSq = FVector::DistSquared(AgentLocation, OtherLocation);
1264     Если (DistSq > DistanceCutOffSqr)
1266       Переходит к следующей итерации — continue;
1270     Если (UNLIKELY(!EntitiesToIgnore.IsEmpty()) && EntitiesToIgnore.Contains(OtherEntity.Entity))
1272       Переходит к следующей итерации — continue;
1275     Вызывает ClosestObstacles.Emplace(OtherEntity.Entity, OtherLocation, OtherTransform.GetTransform().GetRotation().GetForwardVector(), DistSq)
1277   Вызывает ClosestObstacles.Sort([](const FSortedObstacle& A, const FSortedObstacle& B) { return A.DistSq < B.DistSq; })
1279   Объявляет — const FVector::FReal GhostRadius = AgentRadius * StandingParams.GhostSeparationRadiusScale;
1281   Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
1282     Объявляет — const UE::MassAvoidance::FDebugContext AgentDebugContext(Context, FallbackLogOwner, LogAvoidanceAgents, DebugDrawWorld, Entity, EntityIt);
1285     Вызывает UE::MassAvoidance::DebugDrawCylinder(AgentDebugContext, AgentLocation, AgentLocation + UE::MassAvoidance::DebugAgentHeightOffset, AgentRadius, UE::MassAvoidance::CurrentAgentColor)
1289     Вызывает UE::MassAvoidance::DebugDrawCylinder(AgentDebugContext, Ghost.Location, Ghost.Location + UE::MassAvoidance::DebugAgentHeightOffset, AgentRadius, UE::MassAvoidance::GhostColor)
1294   Объявляет — constexpr int32 MaxCloseObstacleTreated = 6;
1295   Объявляет — const int32 NumCloseObstacles = FMath::Min(ClosestObstacles.Num(), MaxCloseObstacleTreated);
1296   Цикл — for (int32 Index = 0; Index < NumCloseObstacles; Index++)
1298     Объявляет — FSortedObstacle& OtherAgent = ClosestObstacles[Index];
1299     Объявляет — FMassEntityView OtherEntityView(EntityManager, OtherAgent.Entity);
1301     Объявляет — const FVector::FReal OtherRadius = OtherEntityView.GetFragmentData<FAgentRadiusFragment>().Radius;
1302     Объявляет — const FVector::FReal TotalRadius = GhostRadius + OtherRadius;
1304     Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
1306       Вызывает UE::MassAvoidance::DebugDrawCylinder(AgentDebugContext, OtherAgent.Location, OtherAgent.Location + UE::MassAvoidance::DebugAgentHeightOffset, OtherRadius, UE::MassAvoidance::AgentsColor)
1311     Объявляет — const FMassMoveTargetFragment* OtherMoveTarget = OtherEntityView.GetFragmentDataPtr<FMassMoveTargetFragment>();
1312     Объявляет — const FMassGhostLocationFragment* OtherGhost = OtherEntityView.GetFragmentDataPtr<FMassGhostLocationFragment>();
1314     Объявляет — const bool bOtherHasGhost = OtherMoveTarget != nullptr && OtherGhost != nullptr && OtherMoveTarget->GetCurrentAction() == EMassMovementAction::Stand && OtherGhost->IsValid(OtherMoveTarget->GetCurrentActionID());
1319     Если (bOtherHasGhost)
1322       Объявляет — const FVector::FReal OtherDistanceToGoal = FVector::Distance(OtherGhost->Location, OtherMoveTarget->Center);
1323       Объявляет — const FVector::FReal OtherSteerFade = FMath::Clamp(OtherDistanceToGoal / StandingParams.GhostToTargetMaxDeviation, 0., 1.);
1324       Объявляет — const FVector::FReal SeparationStiffness = FMath::Lerp(GhostSeparationStiffness, MovingSeparationStiffness, OtherSteerFade);
1327       Объявляет — FVector RelPos = Ghost.Location - OtherGhost->Location;
1328       Записывает в RelPos.Z значение 0.
1329       Объявляет — const FVector::FReal ConDist = RelPos.Size();
1330       Объявляет — const FVector ConNorm = ConDist > 0. ? RelPos / ConDist : FVector::ForwardVector;
1333       Объявляет — const FVector::FReal PenSep = (TotalRadius + GhostSeparationDistance) - ConDist;
1334       Объявляет — const FVector::FReal SeparationMag = UE::MassNavigation::Smooth(FMath::Clamp(PenSep / GhostSeparationDistance, 0., 1.));
1335       Объявляет — const FVector SeparationForce = ConNorm * SeparationStiffness * SeparationMag;
1337       Обновляет GhostSteeringForce операцией += с SeparationForce
1339       Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
1341         Вызывает UE::MassAvoidance::DebugDrawForce(AgentDebugContext, Ghost.Location + UE::MassAvoidance::DebugAgentHeightOffset, Ghost.Location + UE::MassAvoidance::DebugAgentHeightOffset + SeparationForce, UE::MassAvoidance::AgentAvoidForceColor, UE::MassAvoidance::AvoidThickness)
1347     Иначе
1350       Объявляет — const FVector DirToOther = (OtherAgent.Location - Ghost.Location).GetSafeNormal();
1351       Объявляет — const FVector::FReal DirectionalFade = FMath::Square(FMath::Max(0., FVector::DotProduct(MoveTarget.Forward, DirToOther)));
1352       Объявляет — const FVector::FReal DirectionScale = FMath::Lerp(StandingParams.MovingObstacleDirectionalScale, 1., DirectionalFade);
1355       Объявляет — const FVector OtherBasePosition = OtherAgent.Location;
1356       Объявляет — const FVector OtherPersonalSpacePosition = OtherAgent.Location + OtherAgent.Forward * OtherRadius * StandingParams.MovingObstaclePersonalSpaceScale * DirectionScale;
1357       Объявляет — const FVector OtherLocation = FMath::ClosestPointOnSegment(Ghost.Location, OtherBasePosition, OtherPersonalSpacePosition);
1359       Объявляет — FVector RelPos = Ghost.Location - OtherLocation;
1360       Записывает в RelPos.Z значение 0.
1361       Объявляет — const FVector::FReal ConDist = RelPos.Size();
1362       Объявляет — const FVector ConNorm = ConDist > 0. ? RelPos / ConDist : FVector::ForwardVector;
1365       Объявляет — const FVector::FReal PenSep = (TotalRadius + MovingSeparationDistance) - ConDist;
1366       Объявляет — const FVector::FReal SeparationMag = UE::MassNavigation::Smooth(FMath::Clamp(PenSep / MovingSeparationDistance, 0., 1.));
1367       Объявляет — const FVector SeparationForce = ConNorm * MovingSeparationStiffness * SeparationMag;
1369       Обновляет GhostSteeringForce операцией += с SeparationForce
1371       Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
1373         Вызывает UE::MassAvoidance::DebugDrawForce(AgentDebugContext, OtherBasePosition + UE::MassAvoidance::DebugAgentHeightOffset, OtherBasePosition + UE::MassAvoidance::DebugAgentHeightOffset + SeparationForce, UE::MassAvoidance::AgentAvoidForceColor, UE::MassAvoidance::AvoidThickness)
1381   Записывает в GhostSteeringForce.Z значение 0.
1382   Записывает в GhostSteeringForce значение UE::MassNavigation::ClampVector(GhostSteeringForce, StandingParams.GhostMaxAcceleration)
1384   Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
1386     Вызывает UE::MassAvoidance::DebugDrawSummedForce(AgentDebugContext, AgentLocation + UE::MassAvoidance::DebugAgentHeightOffset, AgentLocation + UE::MassAvoidance::DebugAgentHeightOffset + GhostSteeringForce, UE::MassAvoidance::GhostSteeringForceColor)
1392   Обновляет Ghost.Velocity операцией += с GhostSteeringForce * DeltaTime
1393   Записывает в Ghost.Velocity.Z значение 0.
1396   Вызывает FMath::ExponentialSmoothingApprox(Ghost.Velocity, FVector::ZeroVector, DeltaTime, StandingParams.GhostVelocityDampingTime)
1398   Обновляет Ghost.Location операцией += с Ghost.Velocity * DeltaTime
1401   Объявляет — const FVector DirToCenter = Ghost.Location - MoveTarget.Center;
1402   Объявляет — const FVector::FReal DistToCenter = DirToCenter.Length();
1403   Если (DistToCenter > StandingParams.GhostToTargetMaxDeviation)
1405     Записывает в Ghost.Location значение MoveTarget.Center + DirToCenter * (StandingParams.GhostToTargetMaxDeviation / DistToCenter)
```

<a id="sym-29437"></a>

## UMassStandingAvoidanceProcessor::Execute::__anon683177db0402::FSortedObstacle::FSortedObstacle

Plugins/AI/MassAI/Source/MassNavigation/Private/MassAvoidanceProcessors.cpp, строка 1176 · prototype

```
UMassStandingAvoidanceProcessor::Execute::__anon683177db0402::FSortedObstacle::FSortedObstacle()
```

Явное объявление · строки 1176–1176

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-29438"></a>

## UMassStandingAvoidanceProcessor::Execute::__anon683177db0402::FSortedObstacle::FSortedObstacle

Plugins/AI/MassAI/Source/MassNavigation/Private/MassAvoidanceProcessors.cpp, строка 1177 · function

```
UMassStandingAvoidanceProcessor::Execute::__anon683177db0402::FSortedObstacle::FSortedObstacle(const FMassEntityHandle InEntity,const FVector InLocation,const FVector InForward,const FVector::FReal InDistSq)
```

AST · строки 1177–1182

```
1178 Инициализирует — : Entity(InEntity) , Location(InLocation) , Forward(InForward) , DistSq(InDistSq)
1182 Пустое тело функции.
```

<a id="sym-29439"></a>

## UMassStandingAvoidanceProcessor::Execute::__anon683177db0402::__anon683177db0502

Plugins/AI/MassAI/Source/MassNavigation/Private/MassAvoidanceProcessors.cpp, строка 1277 · function

```
UMassStandingAvoidanceProcessor::Execute::__anon683177db0402::__anon683177db0502(const FSortedObstacle& A, const FSortedObstacle& B)
```

Лямбда AST · строки 1277–1277

```
1277 Захват лямбды — []
1277 Возвращает A.DistSq < B.DistSq
```

<a id="sym-29440"></a>

## UMassObstacleAvoidanceTrait::BuildTemplate

Plugins/AI/MassAI/Source/MassNavigation/Private/MassAvoidanceTrait.cpp, строка 15 · function

```
void UMassObstacleAvoidanceTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

AST · строки 15–33

```
17 Объявляет — FMassEntityManager& EntityManager = UE::Mass::Utils::GetEntityManagerChecked(World);
19 Вызывает BuildContext.RequireFragment<FAgentRadiusFragment>()
20 Вызывает BuildContext.AddFragment<FMassNavigationEdgesFragment>()
21 Вызывает BuildContext.RequireFragment<FTransformFragment>()
22 Вызывает BuildContext.RequireFragment<FMassVelocityFragment>()
23 Вызывает BuildContext.RequireFragment<FMassForceFragment>()
24 Вызывает BuildContext.RequireFragment<FMassMoveTargetFragment>()
26 Объявляет — const FMassMovingAvoidanceParameters MovingValidated = MovingParameters.GetValidated();
27 Объявляет — const FConstSharedStruct MovingFragment = EntityManager.GetOrCreateConstSharedFragment(MovingValidated);
28 Вызывает BuildContext.AddConstSharedFragment(MovingFragment)
30 Объявляет — const FMassStandingAvoidanceParameters StandingValidated = StandingParameters.GetValidated();
31 Объявляет — const FConstSharedStruct StandingFragment = EntityManager.GetOrCreateConstSharedFragment(StandingValidated);
32 Вызывает BuildContext.AddConstSharedFragment(StandingFragment)
```

<a id="sym-29441"></a>

## UE::MassNavigation::Debug::UseDrawDebugHelper

Plugins/AI/MassAI/Source/MassNavigation/Private/MassNavigationDebug.cpp, строка 25 · function

```
bool UE::MassNavigation::Debug::UseDrawDebugHelper()
```

AST · строки 25–28

```
27 Возвращает Tweakables::bUseDrawDebugHelpers
```

<a id="sym-29442"></a>

## UE::MassNavigation::Debug::ShouldLogEverythingWhenRecording

Plugins/AI/MassAI/Source/MassNavigation/Private/MassNavigationDebug.cpp, строка 30 · function

```
bool UE::MassNavigation::Debug::ShouldLogEverythingWhenRecording()
```

AST · строки 30–33

```
32 Возвращает Tweakables::bLogEverythingWhenRecording
```

<a id="sym-29443"></a>

## UE::MassNavigation::Debug::DebugDrawLine

Plugins/AI/MassAI/Source/MassNavigation/Private/MassNavigationDebug.cpp, строка 35 · function

```
void UE::MassNavigation::Debug::DebugDrawLine(const FDebugContext & Context,const FVector & Start,const FVector & End,const FColor & Color,const float Thickness,const bool bPersistent,const FString & Text)
```

AST · строки 35–48

```
37 Если (!Context.ShouldLogEntity())
39   Завершает вызов без значения
42 Вызывает UE_VLOG_SEGMENT_THICK(Context.GetLogOwner(), Context.Category, Log, Start, End, Color, (int16)Thickness, TEXT("%s"), *Text)
44 Если (UseDrawDebugHelper() && Context.World)
46   Вызывает DrawDebugLine(Context.World, Start, End, Color, bPersistent, /*LifeTime =*/ -1.f, /*DepthPriority =*/ 0, Thickness)
```

<a id="sym-29444"></a>

## UE::MassNavigation::Debug::DebugDrawArrow

Plugins/AI/MassAI/Source/MassNavigation/Private/MassNavigationDebug.cpp, строка 50 · function

```
void UE::MassNavigation::Debug::DebugDrawArrow(const FDebugContext & Context,const FVector & Start,const FVector & End,const FColor & Color,const float HeadSize,const float Thickness,const FString & Text)
```

AST · строки 50–76

```
53 Если (!Context.ShouldLogEntity())
55   Завершает вызов без значения
58 Объявляет — const UObject* LogOwner = Context.GetLogOwner();
60 Объявляет — constexpr FVector::FReal Pointyness = 1.8;
61 Объявляет — const FVector Line = End - Start;
62 Объявляет — const FVector UnitV = Line.GetSafeNormal();
63 Объявляет — const FVector Perp = FVector::CrossProduct(UnitV, FVector::UpVector);
64 Объявляет — const FVector Left = Perp - (Pointyness*UnitV);
65 Объявляет — const FVector Right = -Perp - (Pointyness*UnitV);
66 Вызывает UE_VLOG_SEGMENT_THICK(LogOwner, Context.Category, Log, Start, End, Color, (int16)Thickness, TEXT("%s"), *Text)
67 Вызывает UE_VLOG_SEGMENT_THICK(LogOwner, Context.Category, Log, End, End + HeadSize * Left, Color, (int16)Thickness, TEXT(""))
68 Вызывает UE_VLOG_SEGMENT_THICK(LogOwner, Context.Category, Log, End, End + HeadSize * Right, Color, (int16)Thickness, TEXT(""))
70 Если (UseDrawDebugHelper() && Context.World)
72   Вызывает DrawDebugLine(Context.World, Start, End, Color, /*bPersistent=*/ false, /*LifeTime =*/ -1.f, /*DepthPriority =*/ 0, Thickness)
73   Вызывает DrawDebugLine(Context.World, End, End + HeadSize * Left, Color, /*bPersistent=*/ false, /*LifeTime =*/ -1.f, /*DepthPriority =*/ 0, Thickness)
74   Вызывает DrawDebugLine(Context.World, End, End + HeadSize * Right, Color, /*bPersistent=*/ false, /*LifeTime =*/ -1.f, /*DepthPriority =*/ 0, Thickness)
```

<a id="sym-29445"></a>

## UE::MassNavigation::Debug::DebugDrawSphere

Plugins/AI/MassAI/Source/MassNavigation/Private/MassNavigationDebug.cpp, строка 78 · function

```
void UE::MassNavigation::Debug::DebugDrawSphere(const FDebugContext & Context,const FVector & Center,const FVector::FReal InRadius,const FColor & Color,const FString & Text)
```

AST · строки 78–92

```
80 Если (!Context.ShouldLogEntity())
82   Завершает вызов без значения
85 Объявляет — const float Radius = static_cast<float>(InRadius);
86 Вызывает UE_VLOG_LOCATION(Context.GetLogOwner(), Context.Category, Log, Center, Radius, Color, TEXT("%s"), *Text)
88 Если (UseDrawDebugHelper() && Context.World)
90   Вызывает DrawDebugSphere(Context.World, Center, Radius, /*Segments = */16, Color)
```

<a id="sym-29446"></a>

## UE::MassNavigation::Debug::DebugDrawBox

Plugins/AI/MassAI/Source/MassNavigation/Private/MassNavigationDebug.cpp, строка 94 · function

```
void UE::MassNavigation::Debug::DebugDrawBox(const FDebugContext & Context,const FBox & Box,const FColor & Color,const FString & Text)
```

AST · строки 94–107

```
96 Если (!Context.ShouldLogEntity())
98   Завершает вызов без значения
101 Вызывает UE_VLOG_BOX(Context.GetLogOwner(), Context.Category, Log, Box, Color, TEXT("%s"), *Text)
103 Если (UseDrawDebugHelper() && Context.World)
105   Вызывает DrawDebugBox(Context.World, Box.GetCenter(), Box.GetExtent(), Color)
```

<a id="sym-29447"></a>

## UE::MassNavigation::Debug::DebugDrawCylinder

Plugins/AI/MassAI/Source/MassNavigation/Private/MassNavigationDebug.cpp, строка 109 · function

```
void UE::MassNavigation::Debug::DebugDrawCylinder(const FDebugContext & Context,const FVector & Bottom,const FVector & Top,const FVector::FReal InRadius,const FColor & Color,const FString & Text)
```

AST · строки 109–123

```
111 Если (!Context.ShouldLogEntity())
113   Завершает вызов без значения
116 Объявляет — const float Radius = static_cast<float>(InRadius);
117 Вызывает UE_VLOG_CYLINDER(Context.GetLogOwner(), Context.Category, Log, Bottom, Top, Radius, Color, TEXT("%s"), *Text)
119 Если (UseDrawDebugHelper() && Context.World)
121   Вызывает DrawDebugCylinder(Context.World, Bottom, Top, Radius, /*Segments = */24, Color)
```

<a id="sym-29448"></a>

## UE::MassNavigation::Debug::DebugDrawCircle

Plugins/AI/MassAI/Source/MassNavigation/Private/MassNavigationDebug.cpp, строка 125 · function

```
void UE::MassNavigation::Debug::DebugDrawCircle(const FDebugContext & Context,const FVector & Bottom,const FVector::FReal InRadius,const FColor & Color,const FString & Text)
```

AST · строки 125–139

```
127 Если (!Context.ShouldLogEntity())
129   Завершает вызов без значения
132 Объявляет — const float Radius = static_cast<float>(InRadius);
133 Вызывает UE_VLOG_CIRCLE_THICK(Context.GetLogOwner(), Context.Category, Log, Bottom, FVector(0,0,1), Radius, Color, /*Thickness*/2, TEXT("%s"), *Text)
135 Если (UseDrawDebugHelper() && Context.World)
137   Вызывает DrawDebugCircle(Context.World, Bottom, InRadius, /*Segments = */24, Color)
```

<a id="sym-29449"></a>

## FMassMoveTargetFragment::CreateNewAction

Plugins/AI/MassAI/Source/MassNavigation/Private/MassNavigationFragments.cpp, строка 11 · function

```
void FMassMoveTargetFragment::CreateNewAction(const EMassMovementAction InAction,const UWorld & InWorld)
```

AST · строки 11–22

```
13 Вызывает ensureMsgf(InWorld.GetNetMode() != NM_Client, TEXT("This version of SetDesiredAction should only be called on the authority."))
14 Записывает в CurrentAction значение InAction
15 Операция — CurrentActionID++
16 Записывает в CurrentActionWorldStartTime значение InWorld.TimeSeconds
18 Объявляет — const AGameStateBase* GameState = InWorld.GetGameState();
19 Записывает в CurrentActionServerStartTime значение GameState != nullptr ? GameState->GetServerWorldTimeSeconds() : CurrentActionWorldStartTime
21 Вызывает MarkNetDirty()
```

<a id="sym-29450"></a>

## FMassMoveTargetFragment::CreateReplicatedAction

Plugins/AI/MassAI/Source/MassNavigation/Private/MassNavigationFragments.cpp, строка 24 · function

```
void FMassMoveTargetFragment::CreateReplicatedAction(const EMassMovementAction InAction,const uint16 InActionID,const double InWorldStartTime,const double InServerStartTime)
```

AST · строки 24–30

```
26 Записывает в CurrentAction значение InAction
27 Записывает в CurrentActionID значение InActionID
28 Записывает в CurrentActionWorldStartTime значение InWorldStartTime
29 Записывает в CurrentActionServerStartTime значение InServerStartTime
```

<a id="sym-29451"></a>

## FMassMoveTargetFragment::ToString

Plugins/AI/MassAI/Source/MassNavigation/Private/MassNavigationFragments.cpp, строка 32 · function

```
FString FMassMoveTargetFragment::ToString() const
```

AST · строки 32–40

```
34 Возвращает FString::Printf(TEXT("ActionID:%d Action:%s StartTime: World:%.1f Server:%.1f DesiredSpeed:%.1f "), CurrentActionID, *UEnum::GetValueAsString(CurrentAction), CurrentActionWorldStartTime, CurrentActionServerStartTime, DesiredSpeed.Get())
```

<a id="sym-29452"></a>

## FMassNavigationModule::StartupModule

Plugins/AI/MassAI/Source/MassNavigation/Private/MassNavigationModule.cpp, строка 11 · prototype

```
void FMassNavigationModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-29453"></a>

## FMassNavigationModule::ShutdownModule

Plugins/AI/MassAI/Source/MassNavigation/Private/MassNavigationModule.cpp, строка 12 · prototype

```
void FMassNavigationModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0030.md#sym-29455)

<a id="sym-29454"></a>

## IMPLEMENT_MODULE

Plugins/AI/MassAI/Source/MassNavigation/Private/MassNavigationModule.cpp, строка 15 · function

```
IMPLEMENT_MODULE(FMassNavigationModule,MassNavigation)
```

Границы Ctags · строки 15–21

```
19 Пустое тело функции.
```

<a id="sym-29455"></a>

## FMassNavigationModule::ShutdownModule

Plugins/AI/MassAI/Source/MassNavigation/Private/MassNavigationModule.cpp, строка 24 · function

```
void FMassNavigationModule::ShutdownModule()
```

AST · строки 24–28

```
25 Пустое тело функции.
```

<a id="sym-29456"></a>

## UMassNavigationObstacleTrait::BuildTemplate

Plugins/AI/MassAI/Source/MassNavigation/Private/MassNavigationObstacleTrait.cpp, строка 9 · function

```
void UMassNavigationObstacleTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

AST · строки 9–15

```
11 Вызывает BuildContext.RequireFragment<FTransformFragment>()
12 Вызывает BuildContext.RequireFragment<FAgentRadiusFragment>()
14 Вызывает BuildContext.AddFragment<FMassNavigationObstacleGridCellLocationFragment>()
```

<a id="sym-29457"></a>

## UMassOffLODNavigationProcessor::UMassOffLODNavigationProcessor

Plugins/AI/MassAI/Source/MassNavigation/Private/MassNavigationProcessors.cpp, строка 23 · function

```
UMassOffLODNavigationProcessor::UMassOffLODNavigationProcessor()
```

AST · строки 23–29

```
24 Инициализирует — : EntityQuery_Conditional(*this)
26 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
27 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::Movement
28 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::Avoidance)
```

<a id="sym-29458"></a>

## UMassOffLODNavigationProcessor::ConfigureQueries

Plugins/AI/MassAI/Source/MassNavigation/Private/MassNavigationProcessors.cpp, строка 31 · function

```
void UMassOffLODNavigationProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 31–38

```
33 Вызывает EntityQuery_Conditional.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadWrite)
34 Вызывает EntityQuery_Conditional.AddRequirement<FMassMoveTargetFragment>(EMassFragmentAccess::ReadOnly)
35 Вызывает EntityQuery_Conditional.AddTagRequirement<FMassOffLODTag>(EMassFragmentPresence::All)
36 Вызывает EntityQuery_Conditional.AddChunkRequirement<FMassSimulationVariableTickChunkFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
37 Вызывает EntityQuery_Conditional.SetChunkFilter(&FMassSimulationVariableTickChunkFragment::ShouldTickChunkThisFrame)
```

<a id="sym-29459"></a>

## UMassOffLODNavigationProcessor::Execute

Plugins/AI/MassAI/Source/MassNavigation/Private/MassNavigationProcessors.cpp, строка 40 · function

```
void UMassOffLODNavigationProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 40–64

```
43 Вызывает EntityQuery_Conditional.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { #if WITH_MASSGAMEPLAY_DEBUG if (UE::MassMovement::bFreezeMovement) { return; } #endif // WITH_MASSGAMEPLAY_DEBUG const TArrayView<FTransformFragment> LocationList = Context.GetMutableFragmentView<FTransformFragment>(); const TConstArrayView<FMassMoveTargetFragment> MoveTargetList = Context.GetFragmentView<FMassMoveTargetFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { FTransform& CurrentTransform = LocationList[EntityIt].GetMutableTransform(); const FMassMoveTargetFragment& MoveTarget = MoveTargetList[EntityIt]; // Snap position to move target directly CurrentTransform.SetLocation(MoveTarget.Center); } })
```

<a id="sym-29460"></a>

## UMassOffLODNavigationProcessor::Execute::__anon914ac0610102

Plugins/AI/MassAI/Source/MassNavigation/Private/MassNavigationProcessors.cpp, строка 44 · function

```
UMassOffLODNavigationProcessor::Execute::__anon914ac0610102(FMassExecutionContext& Context)
```

Лямбда AST · строки 44–63

```
43 Захват лямбды — [this]
45 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
46   Если (UE::MassMovement::bFreezeMovement)
48     Завершает вызов без значения
52 Объявляет — const TArrayView<FTransformFragment> LocationList = Context.GetMutableFragmentView<FTransformFragment>();
53 Объявляет — const TConstArrayView<FMassMoveTargetFragment> MoveTargetList = Context.GetFragmentView<FMassMoveTargetFragment>();
55 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
57   Объявляет — FTransform& CurrentTransform = LocationList[EntityIt].GetMutableTransform();
58   Объявляет — const FMassMoveTargetFragment& MoveTarget = MoveTargetList[EntityIt];
61   Вызывает CurrentTransform.SetLocation(MoveTarget.Center)
```

<a id="sym-29461"></a>

## UMassNavigationSmoothHeightProcessor::UMassNavigationSmoothHeightProcessor

Plugins/AI/MassAI/Source/MassNavigation/Private/MassNavigationProcessors.cpp, строка 71 · function

```
UMassNavigationSmoothHeightProcessor::UMassNavigationSmoothHeightProcessor()
```

AST · строки 71–76

```
72 Инициализирует — : EntityQuery(*this)
74 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
75 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::Movement)
```

<a id="sym-29462"></a>

## UMassNavigationSmoothHeightProcessor::ConfigureQueries

Plugins/AI/MassAI/Source/MassNavigation/Private/MassNavigationProcessors.cpp, строка 78 · function

```
void UMassNavigationSmoothHeightProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 78–84

```
80 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadWrite)
81 Вызывает EntityQuery.AddRequirement<FMassMoveTargetFragment>(EMassFragmentAccess::ReadOnly)
82 Вызывает EntityQuery.AddTagRequirement<FMassOffLODTag>(EMassFragmentPresence::None)
83 Вызывает EntityQuery.AddConstSharedRequirement<FMassMovementParameters>(EMassFragmentPresence::All)
```

<a id="sym-29463"></a>

## UMassNavigationSmoothHeightProcessor::Execute

Plugins/AI/MassAI/Source/MassNavigation/Private/MassNavigationProcessors.cpp, строка 86 · function

```
void UMassNavigationSmoothHeightProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 86–117

```
89 Вызывает EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { #if WITH_MASSGAMEPLAY_DEBUG if (UE::MassMovement::bFreezeMovement) { return; } #endif // WITH_MASSGAMEPLAY_DEBUG const float DeltaTime = Context.GetDeltaTimeSeconds(); const FMassMovementParameters& MovementParams = Context.GetConstSharedFragment<FMassMovementParameters>(); const TArrayView<FTransformFragment> LocationList = Context.GetMutableFragmentView<FTransformFragment>(); const TConstArrayView<FMassMoveTargetFragment> MoveTargetList = Context.GetFragmentView<FMassMoveTargetFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { FTransform& CurrentTransform = LocationList[EntityIt].GetMutableTransform(); const FMassMoveTargetFragment& MoveTarget = MoveTargetList[EntityIt]; if (MoveTarget.GetCurrentAction() == EMassMovementAction::Move || MoveTarget.GetCurrentAction() == EMassMovementAction::Stand) { // Set height smoothly to follow current move targets height. FVector CurrentLocation = CurrentTransform.GetLocation(); FMath::ExponentialSmoothingApprox(CurrentLocation.Z, MoveTarget.Center.Z, DeltaTime, MovementParams.HeightSmoothingTime); CurrentTransform.SetLocation(CurrentLocation); } } })
```

<a id="sym-29464"></a>

## UMassNavigationSmoothHeightProcessor::Execute::__anon914ac0610202

Plugins/AI/MassAI/Source/MassNavigation/Private/MassNavigationProcessors.cpp, строка 90 · function

```
UMassNavigationSmoothHeightProcessor::Execute::__anon914ac0610202(FMassExecutionContext& Context)
```

Лямбда AST · строки 90–116

```
89 Захват лямбды — [this]
91 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
92   Если (UE::MassMovement::bFreezeMovement)
94     Завершает вызов без значения
97 Объявляет — const float DeltaTime = Context.GetDeltaTimeSeconds();
99 Объявляет — const FMassMovementParameters& MovementParams = Context.GetConstSharedFragment<FMassMovementParameters>();
100 Объявляет — const TArrayView<FTransformFragment> LocationList = Context.GetMutableFragmentView<FTransformFragment>();
101 Объявляет — const TConstArrayView<FMassMoveTargetFragment> MoveTargetList = Context.GetFragmentView<FMassMoveTargetFragment>();
103 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
105   Объявляет — FTransform& CurrentTransform = LocationList[EntityIt].GetMutableTransform();
106   Объявляет — const FMassMoveTargetFragment& MoveTarget = MoveTargetList[EntityIt];
108   Если (MoveTarget.GetCurrentAction() == EMassMovementAction::Move || MoveTarget.GetCurrentAction() == EMassMovementAction::Stand)
111     Объявляет — FVector CurrentLocation = CurrentTransform.GetLocation();
112     Вызывает FMath::ExponentialSmoothingApprox(CurrentLocation.Z, MoveTarget.Center.Z, DeltaTime, MovementParams.HeightSmoothingTime)
113     Вызывает CurrentTransform.SetLocation(CurrentLocation)
```

<a id="sym-29465"></a>

## UMassMoveTargetFragmentInitializer::UMassMoveTargetFragmentInitializer

Plugins/AI/MassAI/Source/MassNavigation/Private/MassNavigationProcessors.cpp, строка 123 · function

```
UMassMoveTargetFragmentInitializer::UMassMoveTargetFragmentInitializer()
```

AST · строки 123–128

```
124 Инициализирует — : InitializerQuery(*this)
126 Вызывает ObservedTypes.Add(FMassMoveTargetFragment::StaticStruct())
127 Записывает в ObservedOperations значение EMassObservedOperationFlags::Add
```

<a id="sym-29466"></a>

## UMassMoveTargetFragmentInitializer::ConfigureQueries

Plugins/AI/MassAI/Source/MassNavigation/Private/MassNavigationProcessors.cpp, строка 130 · function

```
void UMassMoveTargetFragmentInitializer::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 130–134

```
132 Вызывает InitializerQuery.AddRequirement<FMassMoveTargetFragment>(EMassFragmentAccess::ReadWrite)
133 Вызывает InitializerQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
```

<a id="sym-29467"></a>

## UMassMoveTargetFragmentInitializer::Execute

Plugins/AI/MassAI/Source/MassNavigation/Private/MassNavigationProcessors.cpp, строка 136 · function

```
void UMassMoveTargetFragmentInitializer::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 136–155

```
138 Вызывает InitializerQuery.ForEachEntityChunk(Context, [](FMassExecutionContext& Context) { const TArrayView<FMassMoveTargetFragment> MoveTargetList = Context.GetMutableFragmentView<FMassMoveTargetFragment>(); const TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { FMassMoveTargetFragment& MoveTarget = MoveTargetList[EntityIt]; const FTransformFragment& Location = LocationList[EntityIt]; MoveTarget.Center = Location.GetTransform().GetLocation(); MoveTarget.Forward = Location.GetTransform().GetRotation().Vector(); MoveTarget.DistanceToGoal = 0.0f; MoveTarget.EntityDistanceToGoal = FMassMoveTargetFragment::UnsetDistance; MoveTarget.SlackRadius = 0.0f; } })
```

<a id="sym-29468"></a>

## UMassMoveTargetFragmentInitializer::Execute::__anon914ac0610302

Plugins/AI/MassAI/Source/MassNavigation/Private/MassNavigationProcessors.cpp, строка 139 · function

```
UMassMoveTargetFragmentInitializer::Execute::__anon914ac0610302(FMassExecutionContext& Context)
```

Лямбда AST · строки 139–154

```
138 Захват лямбды — []
140 Объявляет — const TArrayView<FMassMoveTargetFragment> MoveTargetList = Context.GetMutableFragmentView<FMassMoveTargetFragment>();
141 Объявляет — const TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>();
143 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
145   Объявляет — FMassMoveTargetFragment& MoveTarget = MoveTargetList[EntityIt];
146   Объявляет — const FTransformFragment& Location = LocationList[EntityIt];
148   Записывает в MoveTarget.Center значение Location.GetTransform().GetLocation()
149   Записывает в MoveTarget.Forward значение Location.GetTransform().GetRotation().Vector()
150   Записывает в MoveTarget.DistanceToGoal значение 0.0f
151   Записывает в MoveTarget.EntityDistanceToGoal значение FMassMoveTargetFragment::UnsetDistance
152   Записывает в MoveTarget.SlackRadius значение 0.0f
```

<a id="sym-29469"></a>

## UMassNavigationObstacleGridProcessor::UMassNavigationObstacleGridProcessor

Plugins/AI/MassAI/Source/MassNavigation/Private/MassNavigationProcessors.cpp, строка 161 · function

```
UMassNavigationObstacleGridProcessor::UMassNavigationObstacleGridProcessor()
```

AST · строки 161–165

```
163 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
164 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::Movement)
```

<a id="sym-29470"></a>

## UMassNavigationObstacleGridProcessor::ConfigureQueries

Plugins/AI/MassAI/Source/MassNavigation/Private/MassNavigationProcessors.cpp, строка 167 · function

```
void UMassNavigationObstacleGridProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 167–191

```
169 Объявляет — FMassEntityQuery BaseEntityQuery(EntityManager);
170 Вызывает BaseEntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
171 Вызывает BaseEntityQuery.AddRequirement<FAgentRadiusFragment>(EMassFragmentAccess::ReadOnly)
172 Вызывает BaseEntityQuery.AddRequirement<FMassNavigationObstacleGridCellLocationFragment>(EMassFragmentAccess::ReadWrite)
173 Вызывает BaseEntityQuery.AddSubsystemRequirement<UMassNavigationSubsystem>(EMassFragmentAccess::ReadWrite)
175 Записывает в AddToGridEntityQuery значение BaseEntityQuery
176 Вызывает AddToGridEntityQuery.AddRequirement<FMassAvoidanceColliderFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
177 Вызывает AddToGridEntityQuery.AddTagRequirement<FMassOffLODTag>(EMassFragmentPresence::None)
178 Вызывает AddToGridEntityQuery.AddTagRequirement<FMassInNavigationObstacleGridTag>(EMassFragmentPresence::None)
179 Вызывает AddToGridEntityQuery.RegisterWithProcessor(*this)
181 Записывает в UpdateGridEntityQuery значение BaseEntityQuery
182 Вызывает UpdateGridEntityQuery.AddRequirement<FMassAvoidanceColliderFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
183 Вызывает UpdateGridEntityQuery.AddTagRequirement<FMassOffLODTag>(EMassFragmentPresence::None)
184 Вызывает UpdateGridEntityQuery.AddTagRequirement<FMassInNavigationObstacleGridTag>(EMassFragmentPresence::All)
185 Вызывает UpdateGridEntityQuery.RegisterWithProcessor(*this)
187 Записывает в RemoveFromGridEntityQuery значение BaseEntityQuery
188 Вызывает RemoveFromGridEntityQuery.AddTagRequirement<FMassOffLODTag>(EMassFragmentPresence::All)
189 Вызывает RemoveFromGridEntityQuery.AddTagRequirement<FMassInNavigationObstacleGridTag>(EMassFragmentPresence::All)
190 Вызывает RemoveFromGridEntityQuery.RegisterWithProcessor(*this)
```

<a id="sym-29471"></a>

## UMassNavigationObstacleGridProcessor::Execute

Plugins/AI/MassAI/Source/MassNavigation/Private/MassNavigationProcessors.cpp, строка 193 · function

```
void UMassNavigationObstacleGridProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 193–270

```
196 Вызывает AddToGridEntityQuery.ForEachEntityChunk(Context, [this, &EntityManager](FMassExecutionContext& Context) { FNavigationObstacleHashGrid2D& HashGrid = Context.GetMutableSubsystemChecked<UMassNavigationSubsystem>().GetObstacleGridMutable(); TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>(); TConstArrayView<FAgentRadiusFragment> RadiiList = Context.GetFragmentView<FAgentRadiusFragment>(); TArrayView<FMassNavigationObstacleGridCellLocationFragment> NavigationObstacleCellLocationList = Context.GetMutableFragmentView<FMassNavigationObstacleGridCellLocationFragment>(); const bool bHasColliderData = Context.GetFragmentView<FMassAvoidanceColliderFragment>().Num() > 0; for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { // Add to the grid const FVector NewPos = LocationList[EntityIt].GetTransform().GetLocation(); const float Radius = RadiiList[EntityIt].Radius; FMassNavigationObstacleItem ObstacleItem; ObstacleItem.Entity = Context.GetEntity(EntityIt); ObstacleItem.ItemFlags |= bHasColliderData ? EMassNavigationObstacleFlags::HasColliderData : EMassNavigationObstacleFlags::None; const FBox NewBounds(NewPos - FVector(Radius, Radius, 0.f), NewPos + FVector(Radius, Radius, 0.f)); NavigationObstacleCellLocationList[EntityIt].CellLoc = HashGrid.Add(ObstacleItem, NewBounds); Context.Defer().AddTag<FMassInNavigationObstacleGridTag>(ObstacleItem.Entity); } })
222 Вызывает UpdateGridEntityQuery.ForEachEntityChunk(Context, [this, &EntityManager](FMassExecutionContext& Context) { FNavigationObstacleHashGrid2D& HashGrid = Context.GetMutableSubsystemChecked<UMassNavigationSubsystem>().GetObstacleGridMutable(); TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>(); TConstArrayView<FAgentRadiusFragment> RadiiList = Context.GetFragmentView<FAgentRadiusFragment>(); TArrayView<FMassNavigationObstacleGridCellLocationFragment> NavigationObstacleCellLocationList = Context.GetMutableFragmentView<FMassNavigationObstacleGridCellLocationFragment>(); const bool bHasColliderData = Context.GetFragmentView<FMassAvoidanceColliderFragment>().Num() > 0; for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { // Update position in grid const FVector NewPos = LocationList[EntityIt].GetTransform().GetLocation(); const float Radius = RadiiList[EntityIt].Radius; FMassNavigationObstacleItem ObstacleItem; ObstacleItem.Entity = Context.GetEntity(EntityIt); ObstacleItem.ItemFlags |= bHasColliderData ? EMassNavigationObstacleFlags::HasColliderData : EMassNavigationObstacleFlags::None; const FBox NewBounds(NewPos - FVector(Radius, Radius, 0.f), NewPos + FVector(Radius, Radius, 0.f)); NavigationObstacleCellLocationList[EntityIt].CellLoc = HashGrid.Move(ObstacleItem, NavigationObstacleCellLocationList[EntityIt].CellLoc, NewBounds); #if WITH_MASSGAMEPLAY_DEBUG && 0 const FDebugContext BaseDebugContext(this, LogAvoidance, nullptr, ObstacleItem.Entity); if (DebugIsSelected(ObstacleItem.Entity)) { FBox Box = MovementSubsystem->GetGridMutable().CalcCellBounds(AvoidanceObstacleCellLocationList[EntityIt].CellLoc); Box.Max.Z += 200.f; DebugDrawBox(BaseDebugContext, Box, FColor::Yellow); } #endif // WITH_MASSGAMEPLAY_DEBUG } })
255 Вызывает RemoveFromGridEntityQuery.ForEachEntityChunk(Context, [this, &EntityManager](FMassExecutionContext& Context) { FNavigationObstacleHashGrid2D& HashGrid = Context.GetMutableSubsystemChecked<UMassNavigationSubsystem>().GetObstacleGridMutable(); TArrayView<FMassNavigationObstacleGridCellLocationFragment> AvoidanceObstacleCellLocationList = Context.GetMutableFragmentView<FMassNavigationObstacleGridCellLocationFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { FMassNavigationObstacleItem ObstacleItem; ObstacleItem.Entity = Context.GetEntity(EntityIt); HashGrid.Remove(ObstacleItem, AvoidanceObstacleCellLocationList[EntityIt].CellLoc); AvoidanceObstacleCellLocationList[EntityIt].CellLoc = FNavigationObstacleHashGrid2D::FCellLocation(); Context.Defer().RemoveTag<FMassInNavigationObstacleGridTag>(ObstacleItem.Entity); } })
```

<a id="sym-29472"></a>

## UMassNavigationObstacleGridProcessor::Execute::__anon914ac0610402

Plugins/AI/MassAI/Source/MassNavigation/Private/MassNavigationProcessors.cpp, строка 197 · function

```
UMassNavigationObstacleGridProcessor::Execute::__anon914ac0610402(FMassExecutionContext& Context)
```

Лямбда AST · строки 197–220

```
196 Захват лямбды — [this, &EntityManager]
198 Объявляет — FNavigationObstacleHashGrid2D& HashGrid = Context.GetMutableSubsystemChecked<UMassNavigationSubsystem>().GetObstacleGridMutable();
200 Объявляет — TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>();
201 Объявляет — TConstArrayView<FAgentRadiusFragment> RadiiList = Context.GetFragmentView<FAgentRadiusFragment>();
202 Объявляет — TArrayView<FMassNavigationObstacleGridCellLocationFragment> NavigationObstacleCellLocationList = Context.GetMutableFragmentView<FMassNavigationObstacleGridCellLocationFragment>();
203 Объявляет — const bool bHasColliderData = Context.GetFragmentView<FMassAvoidanceColliderFragment>().Num() > 0;
205 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
208   Объявляет — const FVector NewPos = LocationList[EntityIt].GetTransform().GetLocation();
209   Объявляет — const float Radius = RadiiList[EntityIt].Radius;
211   Объявляет — FMassNavigationObstacleItem ObstacleItem;
212   Записывает в ObstacleItem.Entity значение Context.GetEntity(EntityIt)
213   Обновляет ObstacleItem.ItemFlags операцией |= с bHasColliderData ? EMassNavigationObstacleFlags::HasColliderData : EMassNavigationObstacleFlags::None
215   Объявляет — const FBox NewBounds(NewPos - FVector(Radius, Radius, 0.f), NewPos + FVector(Radius, Radius, 0.f));
216   Записывает в NavigationObstacleCellLocationList[EntityIt].CellLoc значение HashGrid.Add(ObstacleItem, NewBounds)
218   Вызывает Context.Defer().AddTag<FMassInNavigationObstacleGridTag>(ObstacleItem.Entity)
```

<a id="sym-29473"></a>

## UMassNavigationObstacleGridProcessor::Execute::__anon914ac0610502

Plugins/AI/MassAI/Source/MassNavigation/Private/MassNavigationProcessors.cpp, строка 223 · function

```
UMassNavigationObstacleGridProcessor::Execute::__anon914ac0610502(FMassExecutionContext& Context)
```

Лямбда AST · строки 223–253

```
222 Захват лямбды — [this, &EntityManager]
224 Объявляет — FNavigationObstacleHashGrid2D& HashGrid = Context.GetMutableSubsystemChecked<UMassNavigationSubsystem>().GetObstacleGridMutable();
226 Объявляет — TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>();
227 Объявляет — TConstArrayView<FAgentRadiusFragment> RadiiList = Context.GetFragmentView<FAgentRadiusFragment>();
228 Объявляет — TArrayView<FMassNavigationObstacleGridCellLocationFragment> NavigationObstacleCellLocationList = Context.GetMutableFragmentView<FMassNavigationObstacleGridCellLocationFragment>();
229 Объявляет — const bool bHasColliderData = Context.GetFragmentView<FMassAvoidanceColliderFragment>().Num() > 0;
231 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
234   Объявляет — const FVector NewPos = LocationList[EntityIt].GetTransform().GetLocation();
235   Объявляет — const float Radius = RadiiList[EntityIt].Radius;
236   Объявляет — FMassNavigationObstacleItem ObstacleItem;
237   Записывает в ObstacleItem.Entity значение Context.GetEntity(EntityIt)
238   Обновляет ObstacleItem.ItemFlags операцией |= с bHasColliderData ? EMassNavigationObstacleFlags::HasColliderData : EMassNavigationObstacleFlags::None
240   Объявляет — const FBox NewBounds(NewPos - FVector(Radius, Radius, 0.f), NewPos + FVector(Radius, Radius, 0.f));
241   Записывает в NavigationObstacleCellLocationList[EntityIt].CellLoc значение HashGrid.Move(ObstacleItem, NavigationObstacleCellLocationList[EntityIt].CellLoc, NewBounds)
243   Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG && 0
244     Объявляет — const FDebugContext BaseDebugContext(this, LogAvoidance, nullptr, ObstacleItem.Entity);
245     Если (DebugIsSelected(ObstacleItem.Entity))
247       Объявляет — FBox Box = MovementSubsystem->GetGridMutable().CalcCellBounds(AvoidanceObstacleCellLocationList[EntityIt].CellLoc);
248       Обновляет Box.Max.Z операцией += с 200.f
249       Вызывает DebugDrawBox(BaseDebugContext, Box, FColor::Yellow)
```

<a id="sym-29474"></a>

## UMassNavigationObstacleGridProcessor::Execute::__anon914ac0610602

Plugins/AI/MassAI/Source/MassNavigation/Private/MassNavigationProcessors.cpp, строка 256 · function

```
UMassNavigationObstacleGridProcessor::Execute::__anon914ac0610602(FMassExecutionContext& Context)
```

Лямбда AST · строки 256–269

```
255 Захват лямбды — [this, &EntityManager]
257 Объявляет — FNavigationObstacleHashGrid2D& HashGrid = Context.GetMutableSubsystemChecked<UMassNavigationSubsystem>().GetObstacleGridMutable();
259 Объявляет — TArrayView<FMassNavigationObstacleGridCellLocationFragment> AvoidanceObstacleCellLocationList = Context.GetMutableFragmentView<FMassNavigationObstacleGridCellLocationFragment>();
260 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
262   Объявляет — FMassNavigationObstacleItem ObstacleItem;
263   Записывает в ObstacleItem.Entity значение Context.GetEntity(EntityIt)
264   Вызывает HashGrid.Remove(ObstacleItem, AvoidanceObstacleCellLocationList[EntityIt].CellLoc)
265   Записывает в AvoidanceObstacleCellLocationList[EntityIt].CellLoc значение FNavigationObstacleHashGrid2D::FCellLocation()
267   Вызывает Context.Defer().RemoveTag<FMassInNavigationObstacleGridTag>(ObstacleItem.Entity)
```

<a id="sym-29475"></a>

## UMassNavigationObstacleRemoverProcessor::UMassNavigationObstacleRemoverProcessor

Plugins/AI/MassAI/Source/MassNavigation/Private/MassNavigationProcessors.cpp, строка 275 · function

```
UMassNavigationObstacleRemoverProcessor::UMassNavigationObstacleRemoverProcessor()
```

AST · строки 275–281

```
276 Инициализирует — : EntityQuery(*this)
278 Вызывает ObservedTypes.Add(FMassNavigationObstacleGridCellLocationFragment::StaticStruct())
279 Записывает в ObservedOperations значение EMassObservedOperationFlags::Remove
280 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
```

<a id="sym-29476"></a>

## UMassNavigationObstacleRemoverProcessor::ConfigureQueries

Plugins/AI/MassAI/Source/MassNavigation/Private/MassNavigationProcessors.cpp, строка 283 · function

```
void UMassNavigationObstacleRemoverProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 283–287

```
285 Вызывает EntityQuery.AddRequirement<FMassNavigationObstacleGridCellLocationFragment>(EMassFragmentAccess::ReadWrite)
286 Вызывает EntityQuery.AddSubsystemRequirement<UMassNavigationSubsystem>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-29477"></a>

## UMassNavigationObstacleRemoverProcessor::Execute

Plugins/AI/MassAI/Source/MassNavigation/Private/MassNavigationProcessors.cpp, строка 289 · function

```
void UMassNavigationObstacleRemoverProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 289–303

```
291 Вызывает EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { FNavigationObstacleHashGrid2D& HashGrid = Context.GetMutableSubsystemChecked<UMassNavigationSubsystem>().GetObstacleGridMutable(); const TArrayView<FMassNavigationObstacleGridCellLocationFragment> AvoidanceObstacleCellLocationList = Context.GetMutableFragmentView<FMassNavigationObstacleGridCellLocationFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { FMassNavigationObstacleItem ObstacleItem; ObstacleItem.Entity = Context.GetEntity(EntityIt); HashGrid.Remove(ObstacleItem, AvoidanceObstacleCellLocationList[EntityIt].CellLoc); } })
```

<a id="sym-29478"></a>

## UMassNavigationObstacleRemoverProcessor::Execute::__anon914ac0610702

Plugins/AI/MassAI/Source/MassNavigation/Private/MassNavigationProcessors.cpp, строка 292 · function

```
UMassNavigationObstacleRemoverProcessor::Execute::__anon914ac0610702(FMassExecutionContext& Context)
```

Лямбда AST · строки 292–302

```
291 Захват лямбды — [this]
293 Объявляет — FNavigationObstacleHashGrid2D& HashGrid = Context.GetMutableSubsystemChecked<UMassNavigationSubsystem>().GetObstacleGridMutable();
294 Объявляет — const TArrayView<FMassNavigationObstacleGridCellLocationFragment> AvoidanceObstacleCellLocationList = Context.GetMutableFragmentView<FMassNavigationObstacleGridCellLocationFragment>();
296 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
298   Объявляет — FMassNavigationObstacleItem ObstacleItem;
299   Записывает в ObstacleItem.Entity значение Context.GetEntity(EntityIt)
300   Вызывает HashGrid.Remove(ObstacleItem, AvoidanceObstacleCellLocationList[EntityIt].CellLoc)
```

<a id="sym-29479"></a>

## UMassNavigationSubsystem::UMassNavigationSubsystem

Plugins/AI/MassAI/Source/MassNavigation/Private/MassNavigationSubsystem.cpp, строка 12 · function

```
UMassNavigationSubsystem::UMassNavigationSubsystem()
```

AST · строки 12–15

```
13 Инициализирует — : AvoidanceObstacleGrid(250.f)
14 Пустое тело функции.
```

<a id="sym-29480"></a>

## UMassNavigationSubsystem::Initialize

Plugins/AI/MassAI/Source/MassNavigation/Private/MassNavigationSubsystem.cpp, строка 17 · function

```
void UMassNavigationSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 17–23

```
19 Вызывает Super::Initialize(Collection)
20 Вызывает Collection.InitializeDependency<UMassSimulationSubsystem>()
22 Вызывает OverrideSubsystemTraits<UMassNavigationSubsystem>(Collection)
```

<a id="sym-29481"></a>

## DEFINE_LOG_CATEGORY

Plugins/AI/MassAI/Source/MassNavigation/Private/MassNavigationTypes.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogMassNavigation)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-29482"></a>

## DEFINE_LOG_CATEGORY

Plugins/AI/MassAI/Source/MassNavigation/Private/MassNavigationTypes.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogMassNavigationObstacle)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-29483"></a>

## UMassSmoothOrientationProcessor::UMassSmoothOrientationProcessor

Plugins/AI/MassAI/Source/MassNavigation/Private/MassSmoothOrientationProcessors.cpp, строка 20 · function

```
UMassSmoothOrientationProcessor::UMassSmoothOrientationProcessor()
```

AST · строки 20–26

```
21 Инициализирует — : HighResEntityQuery(*this) , LowResEntityQuery_Conditional(*this)
24 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
25 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::Movement
```

<a id="sym-29484"></a>

## UMassSmoothOrientationProcessor::ConfigureQueries

Plugins/AI/MassAI/Source/MassNavigation/Private/MassSmoothOrientationProcessors.cpp, строка 28 · function

```
void UMassSmoothOrientationProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 28–41

```
30 Вызывает HighResEntityQuery.AddRequirement<FMassMoveTargetFragment>(EMassFragmentAccess::ReadOnly)
31 Вызывает HighResEntityQuery.AddRequirement<FMassDesiredMovementFragment>(EMassFragmentAccess::ReadWrite)
32 Вызывает HighResEntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadWrite)
33 Вызывает HighResEntityQuery.AddTagRequirement<FMassOffLODTag>(EMassFragmentPresence::None)
34 Вызывает HighResEntityQuery.AddConstSharedRequirement<FMassSmoothOrientationParameters>(EMassFragmentPresence::All)
36 Вызывает LowResEntityQuery_Conditional.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadWrite)
37 Вызывает LowResEntityQuery_Conditional.AddRequirement<FMassMoveTargetFragment>(EMassFragmentAccess::ReadOnly)
38 Вызывает LowResEntityQuery_Conditional.AddTagRequirement<FMassOffLODTag>(EMassFragmentPresence::All)
39 Вызывает LowResEntityQuery_Conditional.AddChunkRequirement<FMassSimulationVariableTickChunkFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
40 Вызывает LowResEntityQuery_Conditional.SetChunkFilter(&FMassSimulationVariableTickChunkFragment::ShouldTickChunkThisFrame)
```

<a id="sym-29485"></a>

## UMassSmoothOrientationProcessor::Execute

Plugins/AI/MassAI/Source/MassNavigation/Private/MassSmoothOrientationProcessors.cpp, строка 43 · function

```
void UMassSmoothOrientationProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 43–135

```
47 Объявляет — const float DeltaTime = FMath::Min(0.1f, Context.GetDeltaTimeSeconds());
50 Вызывает QUICK_SCOPE_CYCLE_COUNTER(HighRes)
52 Вызывает HighResEntityQuery.ForEachEntityChunk(Context, [this, DeltaTime](FMassExecutionContext& Context) { const FMassSmoothOrientationParameters& OrientationParams = Context.GetConstSharedFragment<FMassSmoothOrientationParameters>(); const TConstArrayView<FMassMoveTargetFragment> MoveTargetList = Context.GetFragmentView<FMassMoveTargetFragment>(); const TArrayView<FTransformFragment> LocationList = Context.GetMutableFragmentView<FTransformFragment>(); const TArrayView<FMassDesiredMovementFragment> DesiredMovementList = Context.GetMutableFragmentView<FMassDesiredMovementFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { const FMassMoveTargetFragment& MoveTarget = MoveTargetList[EntityIt]; // Do not touch transform at all when animating if (MoveTarget.GetCurrentAction() == EMassMovementAction::Animate) { continue; } FMassDesiredMovementFragment& DesiredMovement = DesiredMovementList[EntityIt]; FTransform& CurrentTransform = LocationList[EntityIt].GetMutableTransform(); const FVector CurrentForward = CurrentTransform.GetRotation().GetForwardVector(); const FVector::FReal CurrentHeading = UE::MassNavigation::GetYawFromDirection(CurrentForward); const float EndOfPathAnticipationDistance = OrientationParams.EndOfPathDuration * MoveTarget.DesiredSpeed.Get(); FVector::FReal MoveTargetWeight = 0.5; FVector::FReal VelocityWeight = 0.5; if (MoveTarget.GetCurrentAction() == EMassMovementAction::Move) { if (MoveTarget.IntentAtGoal == EMassMovementAction::Stand && MoveTarget.DistanceToGoal < EndOfPathAnticipationDistance) { // Fade towards the movement target direction at the end of the path. const float Fade = FMath::Square(FMath::Clamp(MoveTarget.DistanceToGoal / EndOfPathAnticipationDistance, 0.0f, 1.0f)); // zero at end of the path MoveTargetWeight = FMath::Lerp(OrientationParams.Standing.MoveTargetWeight, OrientationParams.Moving.MoveTargetWeight, Fade); VelocityWeight = FMath::Lerp(OrientationParams.Standing.VelocityWeight, OrientationParams.Moving.VelocityWeight, Fade); } else { MoveTargetWeight = OrientationParams.Moving.MoveTargetWeight; VelocityWeight = OrientationParams.Moving.VelocityWeight; } } else // Stand { MoveTargetWeight = OrientationParams.Standing.MoveTargetWeight; VelocityWeight = OrientationParams.Standing.VelocityWeight; } const FVector::FReal VelocityHeading = UE::MassNavigation::GetYawFromDirection(DesiredMovement.DesiredVelocity); const FVector::FReal MovementHeading = UE::MassNavigation::GetYawFromDirection(MoveTarget.Forward); const FVector::FReal Ratio = MoveTargetWeight / (MoveTargetWeight + VelocityWeight); const FVector::FReal DesiredHeading = UE::MassNavigation::LerpAngle(VelocityHeading, MovementHeading,Ratio); DesiredMovement.DesiredFacing = FQuat(FVector::UpVector, DesiredHeading); const FVector::FReal NewHeading = UE::MassNavigation::ExponentialSmoothingAngle(CurrentHeading, DesiredHeading, DeltaTime, OrientationParams.OrientationSmoothingTime); FQuat Rotation(FVector::UpVector, NewHeading); CurrentTransform.SetRotation(Rotation); } })
118 Вызывает QUICK_SCOPE_CYCLE_COUNTER(LowRes)
120 Вызывает LowResEntityQuery_Conditional.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { const TArrayView<FTransformFragment> LocationList = Context.GetMutableFragmentView<FTransformFragment>(); const TConstArrayView<FMassMoveTargetFragment> MoveTargetList = Context.GetFragmentView<FMassMoveTargetFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { FTransform& CurrentTransform = LocationList[EntityIt].GetMutableTransform(); const FMassMoveTargetFragment& MoveTarget = MoveTargetList[EntityIt]; // Snap position to move target directly CurrentTransform.SetRotation(FQuat::FindBetweenNormals(FVector::ForwardVector, MoveTarget.Forward)); } })
```

<a id="sym-29486"></a>

## UMassSmoothOrientationProcessor::Execute::__anona928d3770102

Plugins/AI/MassAI/Source/MassNavigation/Private/MassSmoothOrientationProcessors.cpp, строка 53 · function

```
UMassSmoothOrientationProcessor::Execute::__anona928d3770102(FMassExecutionContext& Context)
```

Лямбда AST · строки 53–114

```
52 Захват лямбды — [this, DeltaTime]
54 Объявляет — const FMassSmoothOrientationParameters& OrientationParams = Context.GetConstSharedFragment<FMassSmoothOrientationParameters>();
56 Объявляет — const TConstArrayView<FMassMoveTargetFragment> MoveTargetList = Context.GetFragmentView<FMassMoveTargetFragment>();
57 Объявляет — const TArrayView<FTransformFragment> LocationList = Context.GetMutableFragmentView<FTransformFragment>();
58 Объявляет — const TArrayView<FMassDesiredMovementFragment> DesiredMovementList = Context.GetMutableFragmentView<FMassDesiredMovementFragment>();
60 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
62   Объявляет — const FMassMoveTargetFragment& MoveTarget = MoveTargetList[EntityIt];
65   Если (MoveTarget.GetCurrentAction() == EMassMovementAction::Animate)
67     Переходит к следующей итерации — continue;
70   Объявляет — FMassDesiredMovementFragment& DesiredMovement = DesiredMovementList[EntityIt];
71   Объявляет — FTransform& CurrentTransform = LocationList[EntityIt].GetMutableTransform();
72   Объявляет — const FVector CurrentForward = CurrentTransform.GetRotation().GetForwardVector();
73   Объявляет — const FVector::FReal CurrentHeading = UE::MassNavigation::GetYawFromDirection(CurrentForward);
75   Объявляет — const float EndOfPathAnticipationDistance = OrientationParams.EndOfPathDuration * MoveTarget.DesiredSpeed.Get();
77   Объявляет — FVector::FReal MoveTargetWeight = 0.5;
78   Объявляет — FVector::FReal VelocityWeight = 0.5;
80   Если (MoveTarget.GetCurrentAction() == EMassMovementAction::Move)
82     Если (MoveTarget.IntentAtGoal == EMassMovementAction::Stand && MoveTarget.DistanceToGoal < EndOfPathAnticipationDistance)
85       Объявляет — const float Fade = FMath::Square(FMath::Clamp(MoveTarget.DistanceToGoal / EndOfPathAnticipationDistance, 0.0f, 1.0f));
87       Записывает в MoveTargetWeight значение FMath::Lerp(OrientationParams.Standing.MoveTargetWeight, OrientationParams.Moving.MoveTargetWeight, Fade)
88       Записывает в VelocityWeight значение FMath::Lerp(OrientationParams.Standing.VelocityWeight, OrientationParams.Moving.VelocityWeight, Fade)
90     Иначе
92       Записывает в MoveTargetWeight значение OrientationParams.Moving.MoveTargetWeight
93       Записывает в VelocityWeight значение OrientationParams.Moving.VelocityWeight
96   Иначе
98     Записывает в MoveTargetWeight значение OrientationParams.Standing.MoveTargetWeight
99     Записывает в VelocityWeight значение OrientationParams.Standing.VelocityWeight
102   Объявляет — const FVector::FReal VelocityHeading = UE::MassNavigation::GetYawFromDirection(DesiredMovement.DesiredVelocity);
103   Объявляет — const FVector::FReal MovementHeading = UE::MassNavigation::GetYawFromDirection(MoveTarget.Forward);
105   Объявляет — const FVector::FReal Ratio = MoveTargetWeight / (MoveTargetWeight + VelocityWeight);
106   Объявляет — const FVector::FReal DesiredHeading = UE::MassNavigation::LerpAngle(VelocityHeading, MovementHeading,Ratio);
107   Записывает в DesiredMovement.DesiredFacing значение FQuat(FVector::UpVector, DesiredHeading)
109   Объявляет — const FVector::FReal NewHeading = UE::MassNavigation::ExponentialSmoothingAngle(CurrentHeading, DesiredHeading, DeltaTime, OrientationParams.OrientationSmoothingTime);
111   Объявляет — FQuat Rotation(FVector::UpVector, NewHeading);
112   Вызывает CurrentTransform.SetRotation(Rotation)
```

<a id="sym-29487"></a>

## UMassSmoothOrientationProcessor::Execute::__anona928d3770202

Plugins/AI/MassAI/Source/MassNavigation/Private/MassSmoothOrientationProcessors.cpp, строка 121 · function

```
UMassSmoothOrientationProcessor::Execute::__anona928d3770202(FMassExecutionContext& Context)
```

Лямбда AST · строки 121–133

```
120 Захват лямбды — [this]
122 Объявляет — const TArrayView<FTransformFragment> LocationList = Context.GetMutableFragmentView<FTransformFragment>();
123 Объявляет — const TConstArrayView<FMassMoveTargetFragment> MoveTargetList = Context.GetFragmentView<FMassMoveTargetFragment>();
125 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
127   Объявляет — FTransform& CurrentTransform = LocationList[EntityIt].GetMutableTransform();
128   Объявляет — const FMassMoveTargetFragment& MoveTarget = MoveTargetList[EntityIt];
131   Вызывает CurrentTransform.SetRotation(FQuat::FindBetweenNormals(FVector::ForwardVector, MoveTarget.Forward))
```

<a id="sym-29488"></a>

## UMassSmoothOrientationTrait::BuildTemplate

Plugins/AI/MassAI/Source/MassNavigation/Private/MassSmoothOrientationTrait.cpp, строка 13 · function

```
void UMassSmoothOrientationTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

AST · строки 13–23

```
15 Объявляет — FMassEntityManager& EntityManager = UE::Mass::Utils::GetEntityManagerChecked(World);
17 Вызывает BuildContext.RequireFragment<FMassMoveTargetFragment>()
18 Вызывает BuildContext.RequireFragment<FMassVelocityFragment>()
19 Вызывает BuildContext.RequireFragment<FTransformFragment>()
21 Объявляет — const FConstSharedStruct OrientationFragment = EntityManager.GetOrCreateConstSharedFragment(Orientation);
22 Вызывает BuildContext.AddConstSharedFragment(OrientationFragment)
```

<a id="sym-29489"></a>

## UE::MassNavigation::CalcDirectionalSpeedScale

Plugins/AI/MassAI/Source/MassNavigation/Private/MassSteeringProcessors.cpp, строка 26 · function

```
FVector::FReal UE::MassNavigation::CalcDirectionalSpeedScale(const FVector ForwardDirection,const FVector SteerDirection)
```

AST · строки 26–45

```
29 Объявляет — constexpr FVector::FReal ForwardSpeedScale = 1.;
30 Объявляет — constexpr FVector::FReal BackwardSpeedScale = 0.25;
31 Объявляет — constexpr FVector::FReal SideSpeedScale = 0.5;
33 Объявляет — const FVector LeftDirection = FVector::CrossProduct(ForwardDirection, FVector::UpVector);
34 Объявляет — const FVector::FReal DirX = FVector::DotProduct(LeftDirection, SteerDirection);
35 Объявляет — const FVector::FReal DirY = FVector::DotProduct(ForwardDirection, SteerDirection);
39 Объявляет — constexpr FVector::FReal SideA = SideSpeedScale;
40 Объявляет — const FVector::FReal SideB = DirY > 0. ? ForwardSpeedScale : BackwardSpeedScale;
41 Объявляет — const FVector::FReal Disc = FMath::Square(SideA) * FMath::Square(DirY) + FMath::Square(SideB) * FMath::Square(DirX);
42 Объявляет — const FVector::FReal Speed = (Disc > SMALL_NUMBER) ? (SideA * SideB / FMath::Sqrt(Disc)) : 0.;
44 Возвращает Speed
```

<a id="sym-29490"></a>

## UE::MassNavigation::ArrivalSpeedEnvelope

Plugins/AI/MassAI/Source/MassNavigation/Private/MassSteeringProcessors.cpp, строка 48 · function

```
FVector::FReal UE::MassNavigation::ArrivalSpeedEnvelope(const FVector::FReal NormalizedDistance)
```

Возвращает результат FMath::Sqrt с аргументами NormalizedDistance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает FMath::Sqrt(NormalizedDistance)
```

<a id="sym-29491"></a>

## UMassSteerToMoveTargetProcessor::UMassSteerToMoveTargetProcessor

Plugins/AI/MassAI/Source/MassNavigation/Private/MassSteeringProcessors.cpp, строка 58 · function

```
UMassSteerToMoveTargetProcessor::UMassSteerToMoveTargetProcessor()
```

AST · строки 58–64

```
59 Инициализирует — : EntityQuery(*this)
61 Записывает в ExecutionFlags значение int32(EProcessorExecutionFlags::AllNetModes)
62 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::Tasks)
63 Вызывает ExecutionOrder.ExecuteBefore.Add(UE::Mass::ProcessorGroupNames::Avoidance)
```

<a id="sym-29492"></a>

## UMassSteerToMoveTargetProcessor::ConfigureQueries

Plugins/AI/MassAI/Source/MassNavigation/Private/MassSteeringProcessors.cpp, строка 66 · function

```
void UMassSteerToMoveTargetProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 66–88

```
68 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
69 Вызывает EntityQuery.AddRequirement<FMassVelocityFragment>(EMassFragmentAccess::ReadOnly)
70 Вызывает EntityQuery.AddRequirement<FMassMoveTargetFragment>(EMassFragmentAccess::ReadWrite)
71 Вызывает EntityQuery.AddRequirement<FMassSteeringFragment>(EMassFragmentAccess::ReadWrite)
72 Вызывает EntityQuery.AddRequirement<FMassStandingSteeringFragment>(EMassFragmentAccess::ReadWrite)
73 Вызывает EntityQuery.AddRequirement<FMassGhostLocationFragment>(EMassFragmentAccess::ReadWrite)
74 Вызывает EntityQuery.AddRequirement<FMassForceFragment>(EMassFragmentAccess::ReadWrite)
75 Вызывает EntityQuery.AddRequirement<FMassDesiredMovementFragment>(EMassFragmentAccess::ReadWrite)
76 Вызывает EntityQuery.AddConstSharedRequirement<FMassMovementParameters>(EMassFragmentPresence::All)
77 Вызывает EntityQuery.AddConstSharedRequirement<FMassMovingSteeringParameters>(EMassFragmentPresence::All)
78 Вызывает EntityQuery.AddConstSharedRequirement<FMassStandingSteeringParameters>(EMassFragmentPresence::All)
79 Вызывает EntityQuery.AddTagRequirement<FMassSteerToMoveTargetPreventSlowdownTag>(EMassFragmentPresence::Optional)
81 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
82   Вызывает EntityQuery.DebugEnableEntityOwnerLogging()
86 Вызывает EntityQuery.AddTagRequirement<FMassOffLODTag>(EMassFragmentPresence::None)
87 Вызывает EntityQuery.AddTagRequirement<FMassCodeDrivenMovementTag>(EMassFragmentPresence::Optional)
```

<a id="sym-29493"></a>

## UMassSteerToMoveTargetProcessor::Execute

Plugins/AI/MassAI/Source/MassNavigation/Private/MassSteeringProcessors.cpp, строка 90 · function

```
void UMassSteerToMoveTargetProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 90–437

```
92 Объявляет — UWorld* DebugDrawWorld = UE::Mass::Debug::GetDebugDrawWorld(Context);
94 Вызывает EntityQuery.ForEachEntityChunk(Context, [FallbackLogOwner = this, DebugDrawWorld](FMassExecutionContext& Context) { const TConstArrayView<FTransformFragment> TransformList = Context.GetFragmentView<FTransformFragment>(); const TConstArrayView<FMassVelocityFragment> VelocityList = Context.GetFragmentView<FMassVelocityFragment>(); const TArrayView<FMassMoveTargetFragment> MoveTargetList = Context.GetMutableFragmentView<FMassMoveTargetFragment>(); const TArrayView<FMassDesiredMovementFragment> MovementList = Context.GetMutableFragmentView<FMassDesiredMovementFragment>(); const TArrayView<FMassForceFragment> ForceList = Context.GetMutableFragmentView<FMassForceFragment>(); const TArrayView<FMassSteeringFragment> SteeringList = Context.GetMutableFragmentView<FMassSteeringFragment>(); const TArrayView<FMassStandingSteeringFragment> StandingSteeringList = Context.GetMutableFragmentView<FMassStandingSteeringFragment>(); const TArrayView<FMassGhostLocationFragment> GhostList = Context.GetMutableFragmentView<FMassGhostLocationFragment>(); const FMassMovementParameters& MovementParams = Context.GetConstSharedFragment<FMassMovementParameters>(); const FMassMovingSteeringParameters& MovingSteeringParams = Context.GetConstSharedFragment<FMassMovingSteeringParameters>(); const FMassStandingSteeringParameters& StandingSteeringParams = Context.GetConstSharedFragment<FMassStandingSteeringParameters>(); const bool bIsCodeDriven = Context.DoesArchetypeHaveTag<FMassCodeDrivenMovementTag>(); const bool bPreventSteeringSlowdown = Context.DoesArchetypeHaveTag<FMassSteerToMoveTargetPreventSlowdownTag>(); const FVector::FReal SteerK = 1. / MovingSteeringParams.ReactionTime; const float DeltaTime = Context.GetDeltaTimeSeconds(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { const FTransformFragment& TransformFragment = TransformList[EntityIt]; const FMassVelocityFragment& VelocityFragment = VelocityList[EntityIt]; FMassSteeringFragment& Steering = SteeringList[EntityIt]; FMassStandingSteeringFragment& StandingSteering = StandingSteeringList[EntityIt]; FMassGhostLocationFragment& Ghost = GhostList[EntityIt]; FMassMoveTargetFragment& MoveTarget = MoveTargetList[EntityIt]; FMassForceFragment& Force = ForceList[EntityIt]; FMassDesiredMovementFragment& DesiredMovement = MovementList[EntityIt]; const FMassEntityHandle Entity = Context.GetEntity(EntityIt); const FTransform& Transform = TransformFragment.GetTransform();; FVector::FReal SlowdownScale = 1; // Calculate velocity for steering. const FVector CurrentLocation = Transform.GetLocation(); const FVector CurrentForward = Transform.GetRotation().GetForwardVector(); const FVector::FReal LookAheadDistance = FMath::Max(1.0f, MovingSteeringParams.LookAheadTime * MoveTarget.DesiredSpeed.Get()); #if WITH_MASSGAMEPLAY_DEBUG UE::MassNavigation::Debug::FDebugContext NavigationDebugContext(Context, FallbackLogOwner, LogMassNavigation, DebugDrawWorld, Entity, EntityIt); const bool bDisplayDebug = NavigationDebugContext.ShouldLogEntity(); const UObject* LogOwner = NavigationDebugContext.GetLogOwner(); #endif if (MoveTarget.GetCurrentAction() == EMassMovementAction::Move) { // Tune down avoidance and speed when arriving at goal. FVector::FReal ArrivalFade = 1.; if (MoveTarget.IntentAtGoal == EMassMovementAction::Stand) { ArrivalFade = FMath::Clamp(MoveTarget.DistanceToGoal / LookAheadDistance, 0., 1.); } const FVector::FReal SteeringPredictionDistance = LookAheadDistance * ArrivalFade; // Steer towards and along the move target. const FVector TargetSide = FVector::CrossProduct(MoveTarget.Forward, FVector::UpVector); const FVector Delta = CurrentLocation - MoveTarget.Center; const FVector::FReal ForwardOffset = FVector::DotProduct(MoveTarget.Forward, Delta); // Calculate steering direction. When far away from the line defined by TargetPosition and TargetTangent, // the steering direction is towards the line, the close we get, the more it aligns with the line. const FVector::FReal SidewaysOffset = FVector::DotProduct(TargetSide, Delta); const FVector::FReal SteerForward = FMath::Sqrt(FMath::Max(0., FMath::Square(SteeringPredictionDistance) - FMath::Square(SidewaysOffset))); // The Max() here makes the steering directions behind the TargetPosition to steer towards it directly. FVector SteerTarget = MoveTarget.Center + MoveTarget.Forward * FMath::Clamp(ForwardOffset + SteerForward, 0., SteeringPredictionDistance); FVector SteerDirection = SteerTarget - CurrentLocation; SteerDirection.Z = 0.; const FVector::FReal DistanceToSteerTarget = SteerDirection.Length(); if (DistanceToSteerTarget > KINDA_SMALL_NUMBER) { SteerDirection *= 1. / DistanceToSteerTarget; } #if WITH_MASSGAMEPLAY_DEBUG if (bDisplayDebug) { // Display SteerDirection const FVector ZOffset(0,0,25); UE_VLOG_SEGMENT_THICK(LogOwner, LogMassNavigation, Log, CurrentLocation + ZOffset, CurrentLocation + ZOffset + 100.*SteerDirection, FColor::Red, /*Thickness*/2, TEXT("SteerDirection")); } #endif //WITH_MASSGAMEPLAY_DEBUG FVector::FReal DesiredSpeed = MoveTarget.DesiredSpeed.Get(); // When being animation driven, animation has authority over the movement, so it might be useful to disable // this catchup mechanic to avoid subtle speed variations affecting animation. if (MovingSteeringParams.bAllowSpeedVariance) { const FVector::FReal DirSpeedScale = UE::MassNavigation::CalcDirectionalSpeedScale(CurrentForward, SteerDirection); DesiredSpeed *= DirSpeedScale; // Control speed based relation to the forward axis of the move target. FVector::FReal CatchupDesiredSpeed = DesiredSpeed; if (ForwardOffset < 0.) { // Falling behind, catch up const FVector::FReal T = FMath::Min(-ForwardOffset / LookAheadDistance, 1.); CatchupDesiredSpeed = FMath::Lerp(DesiredSpeed, MovementParams.MaxSpeed, T); } else if (ForwardOffset > 0.) { // Ahead, slow down. const FVector::FReal T = FMath::Min(ForwardOffset / LookAheadDistance, 1.); CatchupDesiredSpeed = FMath::Lerp(DesiredSpeed, DesiredSpeed * 0., 1. - FMath::Square(1. - T)); } // Control speed based on distance to move target. This allows to catch up even if speed above reaches zero. const FVector::FReal DeviantSpeed = FMath::Min(FMath::Abs(SidewaysOffset) / LookAheadDistance, 1.) * DesiredSpeed; DesiredSpeed = FMath::Max(CatchupDesiredSpeed, DeviantSpeed); } // Slow down towards the end of path. if (MoveTarget.IntentAtGoal == EMassMovementAction::Stand) { const FVector::FReal NormalizedDistanceToSteerTarget = FMath::Clamp(DistanceToSteerTarget / LookAheadDistance, 0., 1.); DesiredSpeed *= UE::MassNavigation::ArrivalSpeedEnvelope(FMath::Max(ArrivalFade, NormalizedDistanceToSteerTarget)); } constexpr FVector::FReal FallingBehindScale = 0.8; if (MoveTarget.EntityDistanceToGoal != FMassMoveTargetFragment::UnsetDistance) { MoveTarget.bSteeringFallingBehind = (MoveTarget.EntityDistanceToGoal - MoveTarget.DistanceToGoal) > LookAheadDistance * FallingBehindScale; } else { // If EntityDistanceToGoal is not available, use ForwardOffset. MoveTarget.bSteeringFallingBehind = ForwardOffset < -LookAheadDistance * FallingBehindScale; } // @todo: This current completely overrides steering, we probably should have one processor that resets the steering at the beginning of the frame. Steering.DesiredVelocity = SteerDirection * DesiredSpeed; // Important: we want steering force to be stable against noisy velocity, so we use // the difference between current desired velocity and target desired velocity. // We dont want to read the actual agent velocity directly since this can create a feedback loop for animated characters Force.Value = SteerK * (Steering.DesiredVelocity - DesiredMovement.DesiredVelocity); // Goal force // Apply only if DesiredVelocity is above or equal to DefaultDesiredSpeed, else we want the steering force to slow us down to the desired speed. if (bPreventSteeringSlowdown && DesiredMovement.DesiredVelocity.Size() <= MovementParams.DefaultDesiredSpeed) { const FVector::FReal DistanceToMoveTarget = FVector::Dist(CurrentLocation, MoveTarget.Center); const FVector::FReal ExtraDistance = FMath::Max(0, DistanceToMoveTarget - (1.1*LookAheadDistance)); // Multiplied by 1.1 to add some buffer SlowdownScale = 1 - FMath::Clamp(ExtraDistance/MovingSteeringParams.SteeringPreventSlowdownAttenuationDistance, 0, 1); // Make sure the steering force does not reduce DesiredMovement.DesiredVelocity. const FVector DesiredVelocityNormal = DesiredMovement.DesiredVelocity.GetSafeNormal(); const FVector::FReal ProjectedForceSize = Force.Value.Dot(DesiredVelocityNormal); if (ProjectedForceSize < 0) { // The force is slowing the entity, avoid that. Force.Value += SlowdownScale * FMath::Abs(ProjectedForceSize) * DesiredVelocityNormal; } } } else if (MoveTarget.GetCurrentAction() == EMassMovementAction::Stand) { // Calculate unique target move threshold so that different agents react a bit differently. const FVector::FReal PerEntityScale = UE::RandomSequence::FRand(Entity.Index); const FVector::FReal TargetMoveThreshold = StandingSteeringParams.TargetMoveThreshold * (1. - StandingSteeringParams.TargetMoveThresholdVariance + PerEntityScale * StandingSteeringParams.TargetMoveThresholdVariance * 2.); if (Ghost.LastSeenActionID != MoveTarget.GetCurrentActionID()) { // Reset when action changes. @todo: should reset only when move->stand? Ghost.Location = MoveTarget.Center; Ghost.Velocity = FVector::ZeroVector; Ghost.LastSeenActionID = MoveTarget.GetCurrentActionID(); StandingSteering.TargetLocation = MoveTarget.Center; StandingSteering.TrackedTargetSpeed = 0.0f; StandingSteering.bIsUpdatingTarget = false; StandingSteering.TargetSelectionCooldown = StandingSteeringParams.TargetSelectionCooldown * FMath::RandRange(1.f - StandingSteeringParams.TargetSelectionCooldownVariance, 1.f + StandingSteeringParams.TargetSelectionCooldownVariance); StandingSteering.bEnteredFromMoveAction = MoveTarget.GetPreviousAction() == EMassMovementAction::Move; } StandingSteering.TargetSelectionCooldown = FMath::Max(0.0f, StandingSteering.TargetSelectionCooldown - DeltaTime); if (!StandingSteering.bIsUpdatingTarget) { // Update the move target if enough time has passed and the target has moved. if (StandingSteering.TargetSelectionCooldown <= 0.0f && FVector::DistSquared(StandingSteering.TargetLocation, Ghost.Location) > FMath::Square(TargetMoveThreshold)) { StandingSteering.TargetLocation = Ghost.Location; StandingSteering.TrackedTargetSpeed = 0.0f; StandingSteering.bIsUpdatingTarget = true; StandingSteering.bEnteredFromMoveAction = false; } } else { // Updating target StandingSteering.TargetLocation = Ghost.Location; const FVector::FReal GhostSpeed = Ghost.Velocity.Length(); if (GhostSpeed > (StandingSteering.TrackedTargetSpeed * StandingSteeringParams.TargetSpeedHysteresisScale)) { const FVector::FReal TrackedTargetSpeed = FMath::Max(StandingSteering.TrackedTargetSpeed, GhostSpeed); StandingSteering.TrackedTargetSpeed = static_cast<float>(TrackedTargetSpeed); } else { // Speed is dropping, we have found the peak change, stop updating the target and start cooldown. StandingSteering.TargetSelectionCooldown = StandingSteeringParams.TargetSelectionCooldown * FMath::RandRange(1.0f - StandingSteeringParams.TargetSelectionCooldownVariance, 1.0f + StandingSteeringParams.TargetSelectionCooldownVariance); StandingSteering.bIsUpdatingTarget = false; } } // Move directly towards the move target when standing. FVector SteerDirection = FVector::ZeroVector; FVector::FReal DesiredSpeed = 0.; FVector Delta = StandingSteering.TargetLocation - CurrentLocation; Delta.Z = 0.; const FVector::FReal Distance = Delta.Size(); if (Distance > StandingSteeringParams.DeadZoneRadius) { #if WITH_MASSGAMEPLAY_DEBUG if (bDisplayDebug) { UE_VLOG_UELOG(LogOwner, LogMassNavigation, Verbose, TEXT("Standing steering: out of deadzone (Distance: %.2f)"), Distance); } #endif SteerDirection = Delta / Distance; if (StandingSteering.bEnteredFromMoveAction) { // If the current steering target is from approaching a move target, use the same speed logic as movement to ensure smooth transition. const FVector::FReal Range = FMath::Max(1., LookAheadDistance - StandingSteeringParams.DeadZoneRadius); const FVector::FReal SpeedFade = FMath::Clamp((Distance - StandingSteeringParams.DeadZoneRadius) / Range, 0., 1.); DesiredSpeed = MoveTarget.DesiredSpeed.Get() * UE::MassNavigation::CalcDirectionalSpeedScale(CurrentForward, SteerDirection) * UE::MassNavigation::ArrivalSpeedEnvelope(SpeedFade); } else { const FVector::FReal Range = FMath::Max(1., LookAheadDistance - StandingSteeringParams.DeadZoneRadius); const FVector::FReal SpeedFade = FMath::Clamp((Distance - StandingSteeringParams.DeadZoneRadius) / Range, 0., 1.); // Not using the directional scaling so that the steps we take to avoid are done quickly, and the behavior is reactive. DesiredSpeed = MoveTarget.DesiredSpeed.Get() * UE::MassNavigation::ArrivalSpeedEnvelope(SpeedFade); } // @todo: This current completely overrides steering, we probably should have one processor that resets the steering at the beginning of the frame. Steering.DesiredVelocity = SteerDirection * DesiredSpeed; Force.Value = SteerK * (Steering.DesiredVelocity - DesiredMovement.DesiredVelocity); // Goal force Force.Value = Force.Value.GetClampedToMaxSize(MovementParams.MaxAcceleration); } else { // When reached destination, clamp small desired velocities to zero to avoid tiny drifting. if (DesiredMovement.DesiredVelocity.SquaredLength() < FMath::Square(StandingSteeringParams.LowSpeedThreshold)) { DesiredMovement.DesiredVelocity = FVector::ZeroVector; Force.Value = FVector::ZeroVector; } } MoveTarget.bSteeringFallingBehind = false; } else if (MoveTarget.GetCurrentAction() == EMassMovementAction::Animate) { Steering.Reset(); MoveTarget.bSteeringFallingBehind = false; Force.Value = FVector::ZeroVector; if (bIsCodeDriven) { // Stop all movement when animating. DesiredMovement.DesiredVelocity = FVector::ZeroVector; } else { // Animation driven, sync desired movement to animation Steering.DesiredVelocity = VelocityFragment.Value; DesiredMovement.DesiredVelocity = VelocityFragment.Value; if (!DesiredMovement.DesiredVelocity.IsNearlyZero()) { DesiredMovement.DesiredFacing = FQuat(DesiredMovement.DesiredVelocity.Rotation()); } } } #if WITH_MASSGAMEPLAY_DEBUG FColor EntityColor = FColor::White; if (bDisplayDebug) { const FVector ZOffset(0,0,25); const FColor LightEntityColor = UE::MassNavigation::Debug::MixColors(EntityColor, FColor::White); const FVector MoveTargetCenter = MoveTarget.Center + ZOffset; // Display MoveTarget location UE_VLOG_CIRCLE_THICK(LogOwner, LogMassNavigation, Log, MoveTargetCenter, FVector::UpVector, 5.f, EntityColor, /*Thickness*/2, TEXT("MoveTarget\ngoal: %s"), *UEnum::GetDisplayValueAsText(MoveTarget.IntentAtGoal).ToString()); // Display ghost location UE_VLOG_CIRCLE_THICK(LogOwner, LogMassNavigation, Log, Ghost.Location, FVector::UpVector, 5.f, FColor::Silver, /*Thickness*/2, TEXT("Ghost")); // Display MoveTarget orientation UE_VLOG_SEGMENT_THICK(LogOwner, LogMassNavigation, Log, MoveTargetCenter, MoveTargetCenter + MoveTarget.Forward * 100, EntityColor, /*Thickness*/1, TEXT("MoveTarget\nforward")); // Display MoveTarget - current location relation if (MoveTarget.DesiredSpeed.Get() > 0.f && FVector::Dist2D(CurrentLocation, MoveTarget.Center) > LookAheadDistance * 1.5f) { UE_VLOG_SEGMENT_THICK(LogOwner, LogMassNavigation, Log, MoveTargetCenter, CurrentLocation + ZOffset, FColor::Red, /*Thickness*/1, TEXT("LOST")); } else { UE_VLOG_SEGMENT_THICK(LogOwner, LogMassNavigation, Log, MoveTargetCenter, CurrentLocation + ZOffset, LightEntityColor, /*Thickness*/1, TEXT("")); } // Display DesiredMovement DesiredVelocity UE_VLOG_SEGMENT_THICK(LogOwner, LogMassNavigation, Log, CurrentLocation + ZOffset, CurrentLocation + ZOffset + DesiredMovement.DesiredVelocity, FColor::Yellow, /*Thickness*/4, TEXT("Mvt DesiredVelocity %.1f"), DesiredMovement.DesiredVelocity.Length()); // Display Steering internal DesiredVelocity UE_VLOG_SEGMENT_THICK(LogOwner, LogMassNavigation, Log, CurrentLocation + ZOffset + FVector(0,0,2), CurrentLocation + Steering.DesiredVelocity + ZOffset + FVector(0,0,2), FColor::Orange, /*Thickness*/4, TEXT("Steering DesiredVelocity %.1f"), Steering.DesiredVelocity.Length()); // Display Force UE_VLOG_SEGMENT_THICK(LogOwner, LogMassNavigation, Log, CurrentLocation + ZOffset, CurrentLocation + Force.Value + ZOffset, FColor::Emerald, /*Thickness*/4, TEXT("Steering Force %.1f"), Force.Value.Length()); // Display slowdown scale as a bigger circle when near 0. constexpr FVector::FReal SlowdownScaleDisplayThreshold = 0.95; if (SlowdownScale < SlowdownScaleDisplayThreshold) { UE_VLOG_CIRCLE_THICK(FallbackLogOwner, LogMassNavigation, Log, CurrentLocation, FVector::UpVector, (1-SlowdownScale)*100, FColor::Red, /*Thickness*/2, TEXT("Slowdown scale: %.0f"), SlowdownScale); } } #endif // WITH_MASSGAMEPLAY_DEBUG } })
```

<a id="sym-29494"></a>

## UMassSteerToMoveTargetProcessor::Execute::__anonbc1e2ad20102

Plugins/AI/MassAI/Source/MassNavigation/Private/MassSteeringProcessors.cpp, строка 95 · function

```
UMassSteerToMoveTargetProcessor::Execute::__anonbc1e2ad20102(FMassExecutionContext& Context)
```

Лямбда AST · строки 95–436

```
94 Захват лямбды — [FallbackLogOwner = this, DebugDrawWorld]
96 Объявляет — const TConstArrayView<FTransformFragment> TransformList = Context.GetFragmentView<FTransformFragment>();
97 Объявляет — const TConstArrayView<FMassVelocityFragment> VelocityList = Context.GetFragmentView<FMassVelocityFragment>();
98 Объявляет — const TArrayView<FMassMoveTargetFragment> MoveTargetList = Context.GetMutableFragmentView<FMassMoveTargetFragment>();
99 Объявляет — const TArrayView<FMassDesiredMovementFragment> MovementList = Context.GetMutableFragmentView<FMassDesiredMovementFragment>();
100 Объявляет — const TArrayView<FMassForceFragment> ForceList = Context.GetMutableFragmentView<FMassForceFragment>();
101 Объявляет — const TArrayView<FMassSteeringFragment> SteeringList = Context.GetMutableFragmentView<FMassSteeringFragment>();
102 Объявляет — const TArrayView<FMassStandingSteeringFragment> StandingSteeringList = Context.GetMutableFragmentView<FMassStandingSteeringFragment>();
103 Объявляет — const TArrayView<FMassGhostLocationFragment> GhostList = Context.GetMutableFragmentView<FMassGhostLocationFragment>();
104 Объявляет — const FMassMovementParameters& MovementParams = Context.GetConstSharedFragment<FMassMovementParameters>();
105 Объявляет — const FMassMovingSteeringParameters& MovingSteeringParams = Context.GetConstSharedFragment<FMassMovingSteeringParameters>();
106 Объявляет — const FMassStandingSteeringParameters& StandingSteeringParams = Context.GetConstSharedFragment<FMassStandingSteeringParameters>();
107 Объявляет — const bool bIsCodeDriven = Context.DoesArchetypeHaveTag<FMassCodeDrivenMovementTag>();
108 Объявляет — const bool bPreventSteeringSlowdown = Context.DoesArchetypeHaveTag<FMassSteerToMoveTargetPreventSlowdownTag>();
110 Объявляет — const FVector::FReal SteerK = 1. / MovingSteeringParams.ReactionTime;
111 Объявляет — const float DeltaTime = Context.GetDeltaTimeSeconds();
113 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
115   Объявляет — const FTransformFragment& TransformFragment = TransformList[EntityIt];
116   Объявляет — const FMassVelocityFragment& VelocityFragment = VelocityList[EntityIt];
117   Объявляет — FMassSteeringFragment& Steering = SteeringList[EntityIt];
118   Объявляет — FMassStandingSteeringFragment& StandingSteering = StandingSteeringList[EntityIt];
119   Объявляет — FMassGhostLocationFragment& Ghost = GhostList[EntityIt];
120   Объявляет — FMassMoveTargetFragment& MoveTarget = MoveTargetList[EntityIt];
121   Объявляет — FMassForceFragment& Force = ForceList[EntityIt];
122   Объявляет — FMassDesiredMovementFragment& DesiredMovement = MovementList[EntityIt];
123   Объявляет — const FMassEntityHandle Entity = Context.GetEntity(EntityIt);
125   Объявляет — const FTransform& Transform = TransformFragment.GetTransform();
125   Операция — ;
127   Объявляет — FVector::FReal SlowdownScale = 1;
130   Объявляет — const FVector CurrentLocation = Transform.GetLocation();
131   Объявляет — const FVector CurrentForward = Transform.GetRotation().GetForwardVector();
133   Объявляет — const FVector::FReal LookAheadDistance = FMath::Max(1.0f, MovingSteeringParams.LookAheadTime * MoveTarget.DesiredSpeed.Get());
135   Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
136     Объявляет — UE::MassNavigation::Debug::FDebugContext NavigationDebugContext(Context, FallbackLogOwner, LogMassNavigation, DebugDrawWorld, Entity, EntityIt);
137     Объявляет — const bool bDisplayDebug = NavigationDebugContext.ShouldLogEntity();
138     Объявляет — const UObject* LogOwner = NavigationDebugContext.GetLogOwner();
141   Если (MoveTarget.GetCurrentAction() == EMassMovementAction::Move)
144     Объявляет — FVector::FReal ArrivalFade = 1.;
145     Если (MoveTarget.IntentAtGoal == EMassMovementAction::Stand)
147       Записывает в ArrivalFade значение FMath::Clamp(MoveTarget.DistanceToGoal / LookAheadDistance, 0., 1.)
149     Объявляет — const FVector::FReal SteeringPredictionDistance = LookAheadDistance * ArrivalFade;
152     Объявляет — const FVector TargetSide = FVector::CrossProduct(MoveTarget.Forward, FVector::UpVector);
153     Объявляет — const FVector Delta = CurrentLocation - MoveTarget.Center;
155     Объявляет — const FVector::FReal ForwardOffset = FVector::DotProduct(MoveTarget.Forward, Delta);
159     Объявляет — const FVector::FReal SidewaysOffset = FVector::DotProduct(TargetSide, Delta);
160     Объявляет — const FVector::FReal SteerForward = FMath::Sqrt(FMath::Max(0., FMath::Square(SteeringPredictionDistance) - FMath::Square(SidewaysOffset)));
163     Объявляет — FVector SteerTarget = MoveTarget.Center + MoveTarget.Forward * FMath::Clamp(ForwardOffset + SteerForward, 0., SteeringPredictionDistance);
165     Объявляет — FVector SteerDirection = SteerTarget - CurrentLocation;
166     Записывает в SteerDirection.Z значение 0.
167     Объявляет — const FVector::FReal DistanceToSteerTarget = SteerDirection.Length();
168     Если (DistanceToSteerTarget > KINDA_SMALL_NUMBER)
170       Обновляет SteerDirection операцией *= с 1. / DistanceToSteerTarget
173     Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
174       Если (bDisplayDebug)
177         Объявляет — const FVector ZOffset(0,0,25);
178         Вызывает UE_VLOG_SEGMENT_THICK(LogOwner, LogMassNavigation, Log, CurrentLocation + ZOffset, CurrentLocation + ZOffset + 100.*SteerDirection, FColor::Red, /*Thickness*/2, TEXT("SteerDirection"))
183     Объявляет — FVector::FReal DesiredSpeed = MoveTarget.DesiredSpeed.Get();
187     Если (MovingSteeringParams.bAllowSpeedVariance)
189       Объявляет — const FVector::FReal DirSpeedScale = UE::MassNavigation::CalcDirectionalSpeedScale(CurrentForward, SteerDirection);
190       Обновляет DesiredSpeed операцией *= с DirSpeedScale
193       Объявляет — FVector::FReal CatchupDesiredSpeed = DesiredSpeed;
194       Если (ForwardOffset < 0.)
197         Объявляет — const FVector::FReal T = FMath::Min(-ForwardOffset / LookAheadDistance, 1.);
198         Записывает в CatchupDesiredSpeed значение FMath::Lerp(DesiredSpeed, MovementParams.MaxSpeed, T)
200       Иначе
200         Если (ForwardOffset > 0.)
203           Объявляет — const FVector::FReal T = FMath::Min(ForwardOffset / LookAheadDistance, 1.);
204           Записывает в CatchupDesiredSpeed значение FMath::Lerp(DesiredSpeed, DesiredSpeed * 0., 1. - FMath::Square(1. - T))
208       Объявляет — const FVector::FReal DeviantSpeed = FMath::Min(FMath::Abs(SidewaysOffset) / LookAheadDistance, 1.) * DesiredSpeed;
210       Записывает в DesiredSpeed значение FMath::Max(CatchupDesiredSpeed, DeviantSpeed)
214     Если (MoveTarget.IntentAtGoal == EMassMovementAction::Stand)
216       Объявляет — const FVector::FReal NormalizedDistanceToSteerTarget = FMath::Clamp(DistanceToSteerTarget / LookAheadDistance, 0., 1.);
217       Обновляет DesiredSpeed операцией *= с UE::MassNavigation::ArrivalSpeedEnvelope(FMath::Max(ArrivalFade, NormalizedDistanceToSteerTarget))
220     Объявляет — constexpr FVector::FReal FallingBehindScale = 0.8;
221     Если (MoveTarget.EntityDistanceToGoal != FMassMoveTargetFragment::UnsetDistance)
223       Записывает в MoveTarget.bSteeringFallingBehind значение (MoveTarget.EntityDistanceToGoal - MoveTarget.DistanceToGoal) > LookAheadDistance * FallingBehindScale
225     Иначе
228       Записывает в MoveTarget.bSteeringFallingBehind значение ForwardOffset < -LookAheadDistance * FallingBehindScale
232     Записывает в Steering.DesiredVelocity значение SteerDirection * DesiredSpeed
237     Записывает в Force.Value значение SteerK * (Steering.DesiredVelocity - DesiredMovement.DesiredVelocity)
240     Если (bPreventSteeringSlowdown && DesiredMovement.DesiredVelocity.Size() <= MovementParams.DefaultDesiredSpeed)
242       Объявляет — const FVector::FReal DistanceToMoveTarget = FVector::Dist(CurrentLocation, MoveTarget.Center);
243       Объявляет — const FVector::FReal ExtraDistance = FMath::Max(0, DistanceToMoveTarget - (1.1*LookAheadDistance));
244       Записывает в SlowdownScale значение 1 - FMath::Clamp(ExtraDistance/MovingSteeringParams.SteeringPreventSlowdownAttenuationDistance, 0, 1)
247       Объявляет — const FVector DesiredVelocityNormal = DesiredMovement.DesiredVelocity.GetSafeNormal();
248       Объявляет — const FVector::FReal ProjectedForceSize = Force.Value.Dot(DesiredVelocityNormal);
249       Если (ProjectedForceSize < 0)
252         Обновляет Force.Value операцией += с SlowdownScale * FMath::Abs(ProjectedForceSize) * DesiredVelocityNormal
256   Иначе
256     Если (MoveTarget.GetCurrentAction() == EMassMovementAction::Stand)
259       Объявляет — const FVector::FReal PerEntityScale = UE::RandomSequence::FRand(Entity.Index);
260       Объявляет — const FVector::FReal TargetMoveThreshold = StandingSteeringParams.TargetMoveThreshold * (1. - StandingSteeringParams.TargetMoveThresholdVariance + PerEntityScale * StandingSteeringParams.TargetMoveThresholdVariance * 2.);
262       Если (Ghost.LastSeenActionID != MoveTarget.GetCurrentActionID())
265         Записывает в Ghost.Location значение MoveTarget.Center
266         Записывает в Ghost.Velocity значение FVector::ZeroVector
267         Записывает в Ghost.LastSeenActionID значение MoveTarget.GetCurrentActionID()
269         Записывает в StandingSteering.TargetLocation значение MoveTarget.Center
270         Записывает в StandingSteering.TrackedTargetSpeed значение 0.0f
271         Записывает в StandingSteering.bIsUpdatingTarget значение false
272         Записывает в StandingSteering.TargetSelectionCooldown значение StandingSteeringParams.TargetSelectionCooldown * FMath::RandRange(1.f - StandingSteeringParams.TargetSelectionCooldownVariance, 1.f + StandingSteeringParams.TargetSelectionCooldownVariance)
273         Записывает в StandingSteering.bEnteredFromMoveAction значение MoveTarget.GetPreviousAction() == EMassMovementAction::Move
276       Записывает в StandingSteering.TargetSelectionCooldown значение FMath::Max(0.0f, StandingSteering.TargetSelectionCooldown - DeltaTime)
278       Если (!StandingSteering.bIsUpdatingTarget)
281         Если (StandingSteering.TargetSelectionCooldown <= 0.0f && FVector::DistSquared(StandingSteering.TargetLocation, Ghost.Location) > FMath::Square(TargetMoveThreshold))
284           Записывает в StandingSteering.TargetLocation значение Ghost.Location
285           Записывает в StandingSteering.TrackedTargetSpeed значение 0.0f
286           Записывает в StandingSteering.bIsUpdatingTarget значение true
287           Записывает в StandingSteering.bEnteredFromMoveAction значение false
290       Иначе
293         Записывает в StandingSteering.TargetLocation значение Ghost.Location
294         Объявляет — const FVector::FReal GhostSpeed = Ghost.Velocity.Length();
296         Если (GhostSpeed > (StandingSteering.TrackedTargetSpeed * StandingSteeringParams.TargetSpeedHysteresisScale))
298           Объявляет — const FVector::FReal TrackedTargetSpeed = FMath::Max(StandingSteering.TrackedTargetSpeed, GhostSpeed);
299           Записывает в StandingSteering.TrackedTargetSpeed значение static_cast<float>(TrackedTargetSpeed)
301         Иначе
304           Записывает в StandingSteering.TargetSelectionCooldown значение StandingSteeringParams.TargetSelectionCooldown * FMath::RandRange(1.0f - StandingSteeringParams.TargetSelectionCooldownVariance, 1.0f + StandingSteeringParams.TargetSelectionCooldownVariance)
305           Записывает в StandingSteering.bIsUpdatingTarget значение false
310       Объявляет — FVector SteerDirection = FVector::ZeroVector;
311       Объявляет — FVector::FReal DesiredSpeed = 0.;
313       Объявляет — FVector Delta = StandingSteering.TargetLocation - CurrentLocation;
314       Записывает в Delta.Z значение 0.
315       Объявляет — const FVector::FReal Distance = Delta.Size();
316       Если (Distance > StandingSteeringParams.DeadZoneRadius)
318         Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
319           Если (bDisplayDebug)
321             Вызывает UE_VLOG_UELOG(LogOwner, LogMassNavigation, Verbose, TEXT("Standing steering: out of deadzone (Distance: %.2f)"), Distance)
325         Записывает в SteerDirection значение Delta / Distance
326         Если (StandingSteering.bEnteredFromMoveAction)
329           Объявляет — const FVector::FReal Range = FMath::Max(1., LookAheadDistance - StandingSteeringParams.DeadZoneRadius);
330           Объявляет — const FVector::FReal SpeedFade = FMath::Clamp((Distance - StandingSteeringParams.DeadZoneRadius) / Range, 0., 1.);
331           Записывает в DesiredSpeed значение MoveTarget.DesiredSpeed.Get() * UE::MassNavigation::CalcDirectionalSpeedScale(CurrentForward, SteerDirection) * UE::MassNavigation::ArrivalSpeedEnvelope(SpeedFade)
333         Иначе
335           Объявляет — const FVector::FReal Range = FMath::Max(1., LookAheadDistance - StandingSteeringParams.DeadZoneRadius);
336           Объявляет — const FVector::FReal SpeedFade = FMath::Clamp((Distance - StandingSteeringParams.DeadZoneRadius) / Range, 0., 1.);
338           Записывает в DesiredSpeed значение MoveTarget.DesiredSpeed.Get() * UE::MassNavigation::ArrivalSpeedEnvelope(SpeedFade)
342         Записывает в Steering.DesiredVelocity значение SteerDirection * DesiredSpeed
343         Записывает в Force.Value значение SteerK * (Steering.DesiredVelocity - DesiredMovement.DesiredVelocity)
344         Записывает в Force.Value значение Force.Value.GetClampedToMaxSize(MovementParams.MaxAcceleration)
346       Иначе
349         Если (DesiredMovement.DesiredVelocity.SquaredLength() < FMath::Square(StandingSteeringParams.LowSpeedThreshold))
351           Записывает в DesiredMovement.DesiredVelocity значение FVector::ZeroVector
352           Записывает в Force.Value значение FVector::ZeroVector
356       Записывает в MoveTarget.bSteeringFallingBehind значение false
358     Иначе
358       Если (MoveTarget.GetCurrentAction() == EMassMovementAction::Animate)
360         Вызывает Steering.Reset()
361         Записывает в MoveTarget.bSteeringFallingBehind значение false
362         Записывает в Force.Value значение FVector::ZeroVector
364         Если (bIsCodeDriven)
367           Записывает в DesiredMovement.DesiredVelocity значение FVector::ZeroVector
369         Иначе
372           Записывает в Steering.DesiredVelocity значение VelocityFragment.Value
373           Записывает в DesiredMovement.DesiredVelocity значение VelocityFragment.Value
374           Если (!DesiredMovement.DesiredVelocity.IsNearlyZero())
376             Записывает в DesiredMovement.DesiredFacing значение FQuat(DesiredMovement.DesiredVelocity.Rotation())
381   Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
382     Объявляет — FColor EntityColor = FColor::White;
383     Если (bDisplayDebug)
385       Объявляет — const FVector ZOffset(0,0,25);
387       Объявляет — const FColor LightEntityColor = UE::MassNavigation::Debug::MixColors(EntityColor, FColor::White);
389       Объявляет — const FVector MoveTargetCenter = MoveTarget.Center + ZOffset;
392       Вызывает UE_VLOG_CIRCLE_THICK(LogOwner, LogMassNavigation, Log, MoveTargetCenter, FVector::UpVector, 5.f, EntityColor, /*Thickness*/2, TEXT("MoveTarget\ngoal: %s"), *UEnum::GetDisplayValueAsText(MoveTarget.IntentAtGoal).ToString())
396       Вызывает UE_VLOG_CIRCLE_THICK(LogOwner, LogMassNavigation, Log, Ghost.Location, FVector::UpVector, 5.f, FColor::Silver, /*Thickness*/2, TEXT("Ghost"))
399       Вызывает UE_VLOG_SEGMENT_THICK(LogOwner, LogMassNavigation, Log, MoveTargetCenter, MoveTargetCenter + MoveTarget.Forward * 100, EntityColor, /*Thickness*/1, TEXT("MoveTarget\nforward"))
403       Если (MoveTarget.DesiredSpeed.Get() > 0.f && FVector::Dist2D(CurrentLocation, MoveTarget.Center) > LookAheadDistance * 1.5f)
405         Вызывает UE_VLOG_SEGMENT_THICK(LogOwner, LogMassNavigation, Log, MoveTargetCenter, CurrentLocation + ZOffset, FColor::Red, /*Thickness*/1, TEXT("LOST"))
407       Иначе
409         Вызывает UE_VLOG_SEGMENT_THICK(LogOwner, LogMassNavigation, Log, MoveTargetCenter, CurrentLocation + ZOffset, LightEntityColor, /*Thickness*/1, TEXT(""))
413       Вызывает UE_VLOG_SEGMENT_THICK(LogOwner, LogMassNavigation, Log, CurrentLocation + ZOffset, CurrentLocation + ZOffset + DesiredMovement.DesiredVelocity, FColor::Yellow, /*Thickness*/4, TEXT("Mvt DesiredVelocity %.1f"), DesiredMovement.DesiredVelocity.Length())
417       Вызывает UE_VLOG_SEGMENT_THICK(LogOwner, LogMassNavigation, Log, CurrentLocation + ZOffset + FVector(0,0,2), CurrentLocation + Steering.DesiredVelocity + ZOffset + FVector(0,0,2), FColor::Orange, /*Thickness*/4, TEXT("Steering DesiredVelocity %.1f"), Steering.DesiredVelocity.Length())
422       Вызывает UE_VLOG_SEGMENT_THICK(LogOwner, LogMassNavigation, Log, CurrentLocation + ZOffset, CurrentLocation + Force.Value + ZOffset, FColor::Emerald, /*Thickness*/4, TEXT("Steering Force %.1f"), Force.Value.Length())
426       Объявляет — constexpr FVector::FReal SlowdownScaleDisplayThreshold = 0.95;
427       Если (SlowdownScale < SlowdownScaleDisplayThreshold)
429         Вызывает UE_VLOG_CIRCLE_THICK(FallbackLogOwner, LogMassNavigation, Log, CurrentLocation, FVector::UpVector, (1-SlowdownScale)*100, FColor::Red, /*Thickness*/2, TEXT("Slowdown scale: %.0f"), SlowdownScale)
```

<a id="sym-29495"></a>

## UMassSteeringTrait::BuildTemplate

Plugins/AI/MassAI/Source/MassNavigation/Private/MassSteeringTrait.cpp, строка 15 · function

```
void UMassSteeringTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

AST · строки 15–34

```
17 Объявляет — FMassEntityManager& EntityManager = UE::Mass::Utils::GetEntityManagerChecked(World);
19 Вызывает BuildContext.RequireFragment<FAgentRadiusFragment>()
20 Вызывает BuildContext.RequireFragment<FTransformFragment>()
21 Вызывает BuildContext.RequireFragment<FMassVelocityFragment>()
22 Вызывает BuildContext.RequireFragment<FMassForceFragment>()
24 Вызывает BuildContext.AddFragment<FMassMoveTargetFragment>()
25 Вызывает BuildContext.AddFragment<FMassSteeringFragment>()
26 Вызывает BuildContext.AddFragment<FMassStandingSteeringFragment>()
27 Вызывает BuildContext.AddFragment<FMassGhostLocationFragment>()
29 Объявляет — const FConstSharedStruct MovingSteeringFragment = EntityManager.GetOrCreateConstSharedFragment(MovingSteering);
30 Вызывает BuildContext.AddConstSharedFragment(MovingSteeringFragment)
32 Объявляет — const FConstSharedStruct StandingSteeringFragment = EntityManager.GetOrCreateConstSharedFragment(StandingSteering);
33 Вызывает BuildContext.AddConstSharedFragment(StandingSteeringFragment)
```

<a id="sym-29496"></a>

## FMassMovingAvoidanceParameters::GetValidated

Plugins/AI/MassAI/Source/MassNavigation/Public/Avoidance/MassAvoidanceFragments.h, строка 18 · function

```
FMassMovingAvoidanceParameters FMassMovingAvoidanceParameters::GetValidated() const
```

AST · строки 18–32

```
20 Объявляет — FMassMovingAvoidanceParameters Copy = *this;
21 Записывает в Copy.PredictiveAvoidanceTime значение FMath::Max(Copy.PredictiveAvoidanceTime, KINDA_SMALL_NUMBER)
22 Записывает в Copy.EnvironmentPredictiveAvoidanceTime значение FMath::Max(Copy.EnvironmentPredictiveAvoidanceTime, KINDA_SMALL_NUMBER)
23 Записывает в Copy.ObstacleSeparationDistance значение FMath::Max(Copy.ObstacleSeparationDistance, KINDA_SMALL_NUMBER)
24 Записывает в Copy.PredictiveAvoidanceDistance значение FMath::Max(Copy.PredictiveAvoidanceDistance, KINDA_SMALL_NUMBER)
25 Записывает в Copy.EnvironmentPredictiveAvoidanceDistance значение FMath::Max(Copy.EnvironmentPredictiveAvoidanceDistance, KINDA_SMALL_NUMBER)
26 Записывает в Copy.EnvironmentSeparationDistance значение FMath::Max(Copy.EnvironmentSeparationDistance, KINDA_SMALL_NUMBER)
27 Записывает в Copy.EnvironmentSeparationBehindEdgeDistanceScale значение FMath::Max(Copy.EnvironmentSeparationBehindEdgeDistanceScale, KINDA_SMALL_NUMBER)
28 Записывает в Copy.StartOfPathDuration значение FMath::Max(Copy.StartOfPathDuration, KINDA_SMALL_NUMBER)
29 Записывает в Copy.EndOfPathDuration значение FMath::Max(Copy.EndOfPathDuration, KINDA_SMALL_NUMBER)
31 Возвращает Copy
```

<a id="sym-29497"></a>

## FMassStandingAvoidanceParameters::GetValidated

Plugins/AI/MassAI/Source/MassNavigation/Public/Avoidance/MassAvoidanceFragments.h, строка 122 · function

```
FMassStandingAvoidanceParameters FMassStandingAvoidanceParameters::GetValidated() const
```

AST · строки 122–129

```
124 Объявляет — FMassStandingAvoidanceParameters Copy = *this;
126 Записывает в Copy.GhostSteeringReactionTime значение FMath::Max(Copy.GhostSteeringReactionTime, KINDA_SMALL_NUMBER)
128 Возвращает Copy
```

<a id="sym-29498"></a>

## FNavigationAvoidanceEdge::FNavigationAvoidanceEdge

Plugins/AI/MassAI/Source/MassNavigation/Public/Avoidance/MassAvoidanceFragments.h, строка 186 · function

```
FNavigationAvoidanceEdge::FNavigationAvoidanceEdge(const FVector InStart,const FVector InEnd)
```

AST · строки 186–191

```
188 Записывает в Start значение InStart
189 Записывает в End значение InEnd
190 Записывает в LeftDir значение FVector::CrossProduct((End - Start), FVector::UpVector).GetSafeNormal()
```

<a id="sym-29499"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/AI/MassAI/Source/MassNavigation/Public/Avoidance/MassAvoidanceProcessors.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAvoidance,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-29500"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/AI/MassAI/Source/MassNavigation/Public/Avoidance/MassAvoidanceProcessors.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAvoidanceVelocities,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-29501"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/AI/MassAI/Source/MassNavigation/Public/Avoidance/MassAvoidanceProcessors.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAvoidanceAgents,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-29502"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/AI/MassAI/Source/MassNavigation/Public/Avoidance/MassAvoidanceProcessors.h, строка 14 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAvoidanceObstacles,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-29503"></a>

## UMassMovingAvoidanceProcessor::UMassMovingAvoidanceProcessor

Plugins/AI/MassAI/Source/MassNavigation/Public/Avoidance/MassAvoidanceProcessors.h, строка 25 · prototype

```
UE_API UMassMovingAvoidanceProcessor::UMassMovingAvoidanceProcessor()
```

[Разбор связанной реализации](symbols-0030.md#sym-29428)

<a id="sym-29504"></a>

## UMassMovingAvoidanceProcessor::ConfigureQueries

Plugins/AI/MassAI/Source/MassNavigation/Public/Avoidance/MassAvoidanceProcessors.h, строка 28 · prototype

```
UE_API void UMassMovingAvoidanceProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0030.md#sym-29429)

<a id="sym-29505"></a>

## UMassMovingAvoidanceProcessor::Execute

Plugins/AI/MassAI/Source/MassNavigation/Public/Avoidance/MassAvoidanceProcessors.h, строка 29 · prototype

```
UE_API void UMassMovingAvoidanceProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0030.md#sym-29430)

<a id="sym-29506"></a>

## UMassStandingAvoidanceProcessor::UMassStandingAvoidanceProcessor

Plugins/AI/MassAI/Source/MassNavigation/Public/Avoidance/MassAvoidanceProcessors.h, строка 42 · prototype

```
UE_API UMassStandingAvoidanceProcessor::UMassStandingAvoidanceProcessor()
```

[Разбор связанной реализации](symbols-0030.md#sym-29433)

<a id="sym-29507"></a>

## UMassStandingAvoidanceProcessor::ConfigureQueries

Plugins/AI/MassAI/Source/MassNavigation/Public/Avoidance/MassAvoidanceProcessors.h, строка 45 · prototype

```
UE_API void UMassStandingAvoidanceProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0030.md#sym-29434)

<a id="sym-29508"></a>

## UMassStandingAvoidanceProcessor::Execute

Plugins/AI/MassAI/Source/MassNavigation/Public/Avoidance/MassAvoidanceProcessors.h, строка 46 · prototype

```
UE_API void UMassStandingAvoidanceProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0030.md#sym-29435)

<a id="sym-29509"></a>

## UMassObstacleAvoidanceTrait::BuildTemplate

Plugins/AI/MassAI/Source/MassNavigation/Public/Avoidance/MassAvoidanceTrait.h, строка 18 · prototype

```
UE_API void UMassObstacleAvoidanceTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

[Разбор связанной реализации](symbols-0030.md#sym-29440)

<a id="sym-29510"></a>

## UMassNavigationObstacleTrait::BuildTemplate

Plugins/AI/MassAI/Source/MassNavigation/Public/Avoidance/MassNavigationObstacleTrait.h, строка 16 · prototype

```
UE_API void UMassNavigationObstacleTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

[Разбор связанной реализации](symbols-0030.md#sym-29456)

<a id="sym-29511"></a>

## IMassNavigationModule::Get

Plugins/AI/MassAI/Source/MassNavigation/Public/IMassNavigationModule.h, строка 25 · function

```
IMassNavigationModule & IMassNavigationModule::Get()
```

Границы Ctags · строки 25–28

```
27 Возвращает FModuleManager::LoadModuleChecked<IMassNavigationModule>( "MassNavigation" )
```

<a id="sym-29512"></a>

## IMassNavigationModule::IsAvailable

Plugins/AI/MassAI/Source/MassNavigation/Public/IMassNavigationModule.h, строка 35 · function

```
bool IMassNavigationModule::IsAvailable()
```

AST · строки 35–38

```
37 Возвращает FModuleManager::Get().IsModuleLoaded( "MassNavigation" )
```

<a id="sym-29513"></a>

## UE::MassNavigation::Debug::ShouldLogEverythingWhenRecording

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationDebug.h, строка 16 · prototype

```
bool UE::MassNavigation::Debug::ShouldLogEverythingWhenRecording()
```

[Разбор связанной реализации](symbols-0030.md#sym-29442)

Комментарий исходника

```
If true, will log all debug draw events regardless of debug entity selection if the visual log recorder is activated
```

<a id="sym-29514"></a>

## UE::MassNavigation::Debug::FDebugContext::FDebugContext

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationDebug.h, строка 20 · function

```
UE::MassNavigation::Debug::FDebugContext::FDebugContext(const FMassExecutionContext & Context,const UObject * InFallbackLogOwner,const FLogCategoryBase & InCategory,const UWorld * InWorld,const FMassEntityHandle InEntity,int32 InEntityIndex)
```

AST · строки 20–27

```
21 Инициализирует — : LogContext(Context, ShouldLogEverythingWhenRecording()) , FallbackLogOwner(InFallbackLogOwner) , Category(InCategory) , World(InWorld) , Entity(InEntity) , EntityIndex(InEntityIndex)
27 Пустое тело функции.
```

<a id="sym-29515"></a>

## UE::MassNavigation::Debug::FDebugContext::FDebugContext

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationDebug.h, строка 29 · function

```
UE::MassNavigation::Debug::FDebugContext::FDebugContext(const FMassExecutionContext & Context,const UObject * InFallbackLogOwner,const FLogCategoryBase & InCategory,const FMassEntityHandle InEntity,int32 InEntityIndex)
```

AST · строки 29–36

```
30 Инициализирует — : LogContext(Context, ShouldLogEverythingWhenRecording()) , FallbackLogOwner(InFallbackLogOwner) , Category(InCategory) , World(Mass::Debug::GetDebugDrawWorld(Context)) , Entity(InEntity) , EntityIndex(InEntityIndex)
36 Пустое тело функции.
```

<a id="sym-29516"></a>

## UE::MassNavigation::Debug::FDebugContext::GetLogOwner

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationDebug.h, строка 38 · function

```
const UObject * UE::MassNavigation::Debug::FDebugContext::GetLogOwner() const
```

Возвращает результат LogContext.GetLogOwner с аргументами EntityIndex, FallbackLogOwner. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает LogContext.GetLogOwner(EntityIndex, FallbackLogOwner)
```

<a id="sym-29517"></a>

## UE::MassNavigation::Debug::FDebugContext::ShouldLogEntity

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationDebug.h, строка 43 · function

```
bool UE::MassNavigation::Debug::FDebugContext::ShouldLogEntity(FColor * OutEntityColor=nullptr) const
```

Возвращает результат LogContext.ShouldLogEntity с аргументами EntityIndex, OutEntityColor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает LogContext.ShouldLogEntity(EntityIndex, OutEntityColor)
```

<a id="sym-29518"></a>

## UE::MassNavigation::Debug::UseDrawDebugHelper

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationDebug.h, строка 60 · prototype

```
bool UE::MassNavigation::Debug::UseDrawDebugHelper()
```

[Разбор связанной реализации](symbols-0030.md#sym-29441)

<a id="sym-29519"></a>

## UE::MassNavigation::Debug::DebugIsSelected

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationDebug.h, строка 61 · prototype

```
bool UE::MassNavigation::Debug::DebugIsSelected(const FMassEntityHandle Entity)
```

Реализация для этой записи пока не установлена.

<a id="sym-29520"></a>

## UE::MassNavigation::Debug::DebugDrawLine

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationDebug.h, строка 63 · prototype

```
void UE::MassNavigation::Debug::DebugDrawLine(const FDebugContext & Context,const FVector & Start,const FVector & End,const FColor & Color,const float Thickness=0.f,const bool bPersistent=false,const FString & Text=FString ())
```

[Разбор связанной реализации](symbols-0030.md#sym-29443)

<a id="sym-29521"></a>

## UE::MassNavigation::Debug::DebugDrawArrow

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationDebug.h, строка 66 · prototype

```
void UE::MassNavigation::Debug::DebugDrawArrow(const FDebugContext & Context,const FVector & Start,const FVector & End,const FColor & Color,const float HeadSize=8.f,const float Thickness=1.5f,const FString & Text=FString ())
```

[Разбор связанной реализации](symbols-0030.md#sym-29444)

<a id="sym-29522"></a>

## UE::MassNavigation::Debug::DebugDrawSphere

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationDebug.h, строка 69 · prototype

```
void UE::MassNavigation::Debug::DebugDrawSphere(const FDebugContext & Context,const FVector & Center,const FVector::FReal InRadius,const FColor & Color,const FString & Text=FString ())
```

[Разбор связанной реализации](symbols-0030.md#sym-29445)

<a id="sym-29523"></a>

## UE::MassNavigation::Debug::DebugDrawBox

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationDebug.h, строка 72 · prototype

```
void UE::MassNavigation::Debug::DebugDrawBox(const FDebugContext & Context,const FBox & Box,const FColor & Color,const FString & Text=FString ())
```

[Разбор связанной реализации](symbols-0030.md#sym-29446)

<a id="sym-29524"></a>

## UE::MassNavigation::Debug::DebugDrawCylinder

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationDebug.h, строка 74 · prototype

```
void UE::MassNavigation::Debug::DebugDrawCylinder(const FDebugContext & Context,const FVector & Bottom,const FVector & Top,const FVector::FReal InRadius,const FColor & Color,const FString & Text=FString ())
```

[Разбор связанной реализации](symbols-0030.md#sym-29447)

<a id="sym-29525"></a>

## UE::MassNavigation::Debug::DebugDrawCircle

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationDebug.h, строка 77 · prototype

```
void UE::MassNavigation::Debug::DebugDrawCircle(const FDebugContext & Context,const FVector & Bottom,const FVector::FReal InRadius,const FColor & Color,const FString & Text=FString ())
```

[Разбор связанной реализации](symbols-0030.md#sym-29448)

<a id="sym-29526"></a>

## UE::MassNavigation::Debug::MixColors

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationDebug.h, строка 80 · function

```
FColor UE::MassNavigation::Debug::MixColors(const FColor ColorA,const FColor ColorB)
```

AST · строки 80–87

```
82 Объявляет — const int32 R = ((int32)ColorA.R + (int32)ColorB.R) / 2;
83 Объявляет — const int32 G = ((int32)ColorA.G + (int32)ColorB.G) / 2;
84 Объявляет — const int32 B = ((int32)ColorA.B + (int32)ColorB.B) / 2;
85 Объявляет — const int32 A = ((int32)ColorA.A + (int32)ColorB.A) / 2;
86 Возвращает FColor((uint8)R, (uint8)G, (uint8)B, (uint8)A)
```

<a id="sym-29527"></a>

## FMassMoveTargetFragment::FMassMoveTargetFragment

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationFragments.h, строка 22 · function

```
FMassMoveTargetFragment::FMassMoveTargetFragment()
```

AST · строки 22–22

```
22 Инициализирует — : bNetDirty(false), bOffBoundaries(false), bSteeringFallingBehind(false)
22 Пустое тело функции.
```

<a id="sym-29528"></a>

## FMassMoveTargetFragment::CreateNewAction

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationFragments.h, строка 25 · prototype

```
void FMassMoveTargetFragment::CreateNewAction(const EMassMovementAction InAction,const UWorld & InWorld)
```

[Разбор связанной реализации](symbols-0030.md#sym-29449)

Комментарий исходника

```
To setup current action from the authoritative world
```

<a id="sym-29529"></a>

## FMassMoveTargetFragment::CreateReplicatedAction

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationFragments.h, строка 28 · prototype

```
void FMassMoveTargetFragment::CreateReplicatedAction(const EMassMovementAction InAction,const uint16 InActionID,const double InWorldStartTime,const double InServerStartTime)
```

[Разбор связанной реализации](symbols-0030.md#sym-29450)

Комментарий исходника

```
To setup current action from replicated data
```

<a id="sym-29530"></a>

## FMassMoveTargetFragment::MarkNetDirty

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationFragments.h, строка 30 · function

```
void FMassMoveTargetFragment::MarkNetDirty()
```

Выполняет присваивание bNetDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–30

```
30 Записывает в bNetDirty значение true
```

<a id="sym-29531"></a>

## FMassMoveTargetFragment::GetNetDirty

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationFragments.h, строка 31 · function

```
bool FMassMoveTargetFragment::GetNetDirty() const
```

AST · строки 31–31

```
31 Возвращает bNetDirty
```

<a id="sym-29532"></a>

## FMassMoveTargetFragment::ResetNetDirty

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationFragments.h, строка 32 · function

```
void FMassMoveTargetFragment::ResetNetDirty()
```

Выполняет присваивание bNetDirty из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в bNetDirty значение false
```

<a id="sym-29533"></a>

## FMassMoveTargetFragment::ToString

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationFragments.h, строка 35 · prototype

```
FString FMassMoveTargetFragment::ToString() const
```

[Разбор связанной реализации](symbols-0030.md#sym-29451)

<a id="sym-29534"></a>

## FMassMoveTargetFragment::GetPreviousAction

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationFragments.h, строка 37 · function

```
EMassMovementAction FMassMoveTargetFragment::GetPreviousAction() const
```

AST · строки 37–37

```
37 Возвращает PreviousAction
```

<a id="sym-29535"></a>

## FMassMoveTargetFragment::GetCurrentAction

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationFragments.h, строка 38 · function

```
EMassMovementAction FMassMoveTargetFragment::GetCurrentAction() const
```

AST · строки 38–38

```
38 Возвращает CurrentAction
```

<a id="sym-29536"></a>

## FMassMoveTargetFragment::GetCurrentActionStartTime

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationFragments.h, строка 39 · function

```
double FMassMoveTargetFragment::GetCurrentActionStartTime() const
```

AST · строки 39–39

```
39 Возвращает CurrentActionWorldStartTime
```

<a id="sym-29537"></a>

## FMassMoveTargetFragment::GetCurrentActionServerStartTime

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationFragments.h, строка 40 · function

```
double FMassMoveTargetFragment::GetCurrentActionServerStartTime() const
```

AST · строки 40–40

```
40 Возвращает CurrentActionServerStartTime
```

<a id="sym-29538"></a>

## FMassMoveTargetFragment::GetCurrentActionID

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationFragments.h, строка 41 · function

```
uint16 FMassMoveTargetFragment::GetCurrentActionID() const
```

AST · строки 41–41

```
41 Возвращает CurrentActionID
```

<a id="sym-29539"></a>

## FMassGhostLocationFragment::IsValid

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationFragments.h, строка 99 · function

```
bool FMassGhostLocationFragment::IsValid(const uint16 CurrentActionID) const
```

Результат определяет оператор == для левого операнда LastSeenActionID и правого операнда CurrentActionID.

AST · строки 99–102

```
101 Возвращает LastSeenActionID == CurrentActionID
```

<a id="sym-29540"></a>

## FMassCircleCollider::FMassCircleCollider

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationFragments.h, строка 131 · prototype

```
FMassCircleCollider::FMassCircleCollider()
```

Явное объявление · строки 131–131

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-29541"></a>

## FMassCircleCollider::FMassCircleCollider

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationFragments.h, строка 132 · function

```
FMassCircleCollider::FMassCircleCollider(const float Radius)
```

AST · строки 132–132

```
132 Инициализирует — : Radius(Radius)
132 Пустое тело функции.
```

<a id="sym-29542"></a>

## FMassPillCollider::FMassPillCollider

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationFragments.h, строка 138 · prototype

```
FMassPillCollider::FMassPillCollider()
```

Явное объявление · строки 138–138

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-29543"></a>

## FMassPillCollider::FMassPillCollider

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationFragments.h, строка 139 · function

```
FMassPillCollider::FMassPillCollider(const float Radius,const float HalfLength)
```

AST · строки 139–139

```
139 Инициализирует — : Radius(Radius), HalfLength(HalfLength)
139 Пустое тело функции.
```

<a id="sym-29544"></a>

## FMassAvoidanceColliderFragment::FMassAvoidanceColliderFragment

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationFragments.h, строка 150 · function

```
FMassAvoidanceColliderFragment::FMassAvoidanceColliderFragment()
```

AST · строки 150–155

```
152 Записывает в Type значение EMassColliderType::Circle
153 Записывает в Data[0] значение 0.f
154 Записывает в Data[1] значение 0.f
```

<a id="sym-29545"></a>

## FMassAvoidanceColliderFragment::FMassAvoidanceColliderFragment

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationFragments.h, строка 157 · function

```
FMassAvoidanceColliderFragment::FMassAvoidanceColliderFragment(const FMassCircleCollider & Circle)
```

AST · строки 157–162

```
159 Записывает в Type значение EMassColliderType::Circle
160 Записывает в Data[0] значение Circle.Radius
161 Записывает в Data[1] значение 0.f
```

<a id="sym-29546"></a>

## FMassAvoidanceColliderFragment::FMassAvoidanceColliderFragment

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationFragments.h, строка 164 · function

```
FMassAvoidanceColliderFragment::FMassAvoidanceColliderFragment(const FMassPillCollider & Pill)
```

AST · строки 164–169

```
166 Записывает в Type значение EMassColliderType::Pill
167 Записывает в Data[0] значение Pill.Radius
168 Записывает в Data[1] значение Pill.HalfLength
```

<a id="sym-29547"></a>

## FMassAvoidanceColliderFragment::GetCircleCollider

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationFragments.h, строка 171 · function

```
FMassCircleCollider FMassAvoidanceColliderFragment::GetCircleCollider() const
```

AST · строки 171–175

```
173 Вызывает check(Type == EMassColliderType::Circle)
174 Возвращает FMassCircleCollider(Data[0])
```

<a id="sym-29548"></a>

## FMassAvoidanceColliderFragment::GetPillCollider

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationFragments.h, строка 177 · function

```
FMassPillCollider FMassAvoidanceColliderFragment::GetPillCollider() const
```

AST · строки 177–181

```
179 Вызывает check(Type == EMassColliderType::Pill)
180 Возвращает FMassPillCollider(Data[0], Data[1])
```

<a id="sym-29549"></a>

## UMassOffLODNavigationProcessor::UMassOffLODNavigationProcessor

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationProcessors.h, строка 23 · prototype

```
UE_API UMassOffLODNavigationProcessor::UMassOffLODNavigationProcessor()
```

[Разбор связанной реализации](symbols-0030.md#sym-29457)

<a id="sym-29550"></a>

## UMassOffLODNavigationProcessor::ConfigureQueries

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationProcessors.h, строка 26 · prototype

```
UE_API void UMassOffLODNavigationProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0030.md#sym-29458)

<a id="sym-29551"></a>

## UMassOffLODNavigationProcessor::Execute

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationProcessors.h, строка 27 · prototype

```
UE_API void UMassOffLODNavigationProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0030.md#sym-29459)

<a id="sym-29552"></a>

## UMassNavigationSmoothHeightProcessor::UMassNavigationSmoothHeightProcessor

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationProcessors.h, строка 43 · prototype

```
UE_API UMassNavigationSmoothHeightProcessor::UMassNavigationSmoothHeightProcessor()
```

[Разбор связанной реализации](symbols-0030.md#sym-29461)

<a id="sym-29553"></a>

## UMassNavigationSmoothHeightProcessor::ConfigureQueries

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationProcessors.h, строка 46 · prototype

```
UE_API void UMassNavigationSmoothHeightProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0030.md#sym-29462)

<a id="sym-29554"></a>

## UMassNavigationSmoothHeightProcessor::Execute

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationProcessors.h, строка 47 · prototype

```
UE_API void UMassNavigationSmoothHeightProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0030.md#sym-29463)

<a id="sym-29555"></a>

## UMassMoveTargetFragmentInitializer::UMassMoveTargetFragmentInitializer

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationProcessors.h, строка 61 · prototype

```
UE_API UMassMoveTargetFragmentInitializer::UMassMoveTargetFragmentInitializer()
```

[Разбор связанной реализации](symbols-0030.md#sym-29465)

<a id="sym-29556"></a>

## UMassMoveTargetFragmentInitializer::ConfigureQueries

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationProcessors.h, строка 64 · prototype

```
UE_API void UMassMoveTargetFragmentInitializer::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0030.md#sym-29466)

<a id="sym-29557"></a>

## UMassMoveTargetFragmentInitializer::Execute

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationProcessors.h, строка 65 · prototype

```
UE_API void UMassMoveTargetFragmentInitializer::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0030.md#sym-29467)

<a id="sym-29558"></a>

## UMassNavigationObstacleGridProcessor::UMassNavigationObstacleGridProcessor

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationProcessors.h, строка 77 · prototype

```
UE_API UMassNavigationObstacleGridProcessor::UMassNavigationObstacleGridProcessor()
```

[Разбор связанной реализации](symbols-0030.md#sym-29469)

<a id="sym-29559"></a>

## UMassNavigationObstacleGridProcessor::ConfigureQueries

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationProcessors.h, строка 80 · prototype

```
UE_API void UMassNavigationObstacleGridProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0030.md#sym-29470)

<a id="sym-29560"></a>

## UMassNavigationObstacleGridProcessor::Execute

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationProcessors.h, строка 81 · prototype

```
UE_API void UMassNavigationObstacleGridProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0030.md#sym-29471)

<a id="sym-29561"></a>

## UMassNavigationObstacleRemoverProcessor::UMassNavigationObstacleRemoverProcessor

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationProcessors.h, строка 95 · prototype

```
UMassNavigationObstacleRemoverProcessor::UMassNavigationObstacleRemoverProcessor()
```

[Разбор связанной реализации](symbols-0030.md#sym-29475)

<a id="sym-29562"></a>

## UMassNavigationObstacleRemoverProcessor::ConfigureQueries

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationProcessors.h, строка 98 · prototype

```
UE_API void UMassNavigationObstacleRemoverProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0030.md#sym-29476)

<a id="sym-29563"></a>

## UMassNavigationObstacleRemoverProcessor::Execute

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationProcessors.h, строка 99 · prototype

```
UE_API void UMassNavigationObstacleRemoverProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0030.md#sym-29477)

<a id="sym-29564"></a>

## FMassNavigationObstacleItem::operator ==

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationSubsystem.h, строка 24 · function

```
bool FMassNavigationObstacleItem::operator ==(const FMassNavigationObstacleItem & Other) const
```

Результат определяет оператор == для левого операнда Entity и правого операнда Other.Entity.

AST · строки 24–27

```
26 Возвращает Entity == Other.Entity
```

<a id="sym-29565"></a>

## UMassNavigationSubsystem::UMassNavigationSubsystem

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationSubsystem.h, строка 41 · prototype

```
UMassNavigationSubsystem::UMassNavigationSubsystem()
```

[Разбор связанной реализации](symbols-0030.md#sym-29479)

<a id="sym-29566"></a>

## UMassNavigationSubsystem::GetObstacleGrid

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationSubsystem.h, строка 43 · function

```
const FNavigationObstacleHashGrid2D & UMassNavigationSubsystem::GetObstacleGrid() const
```

Границы Ctags · строки 43–43

```
43 Возвращает AvoidanceObstacleGrid
```

<a id="sym-29567"></a>

## UMassNavigationSubsystem::GetObstacleGridMutable

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationSubsystem.h, строка 44 · function

```
FNavigationObstacleHashGrid2D & UMassNavigationSubsystem::GetObstacleGridMutable()
```

Границы Ctags · строки 44–44

```
44 Возвращает AvoidanceObstacleGrid
```

<a id="sym-29568"></a>

## UMassNavigationSubsystem::Initialize

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationSubsystem.h, строка 48 · prototype

```
void UMassNavigationSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0030.md#sym-29480)

Комментарий исходника

```
USubsystem BEGIN
```

<a id="sym-29569"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationTypes.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMassNavigation,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-29570"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationTypes.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMassNavigationObstacle,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-29571"></a>

## FMassTargetLocation::Reset

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationTypes.h, строка 39 · function

```
void FMassTargetLocation::Reset()
```

AST · строки 39–44

```
41 Вызывает EndOfPathPosition.Reset()
42 Вызывает EndOfPathRotation.Reset()
43 Записывает в EndOfPathIntent значение EMassMovementAction::Move
```

<a id="sym-29572"></a>

## UE::MassNavigation::GetYawFromQuat

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationUtils.h, строка 12 · function

```
FQuat::FReal UE::MassNavigation::GetYawFromQuat(const FQuat Rotation)
```

AST · строки 12–17

```
14 Объявляет — const FQuat::FReal YawY = 2. * (Rotation.W * Rotation.Z + Rotation.X * Rotation.Y);
15 Объявляет — const FQuat::FReal YawX = (1. - 2. * (FMath::Square(Rotation.Y) + FMath::Square(Rotation.Z)));
16 Возвращает FMath::Atan2(YawY, YawX)
```

<a id="sym-29573"></a>

## UE::MassNavigation::GetYawFromDirection

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationUtils.h, строка 19 · function

```
FVector::FReal UE::MassNavigation::GetYawFromDirection(const FVector Direction)
```

Возвращает результат FMath::Atan2 с аргументами Direction.Y, Direction.X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает FMath::Atan2(Direction.Y, Direction.X)
```

<a id="sym-29574"></a>

## UE::MassNavigation::WrapAngle

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationUtils.h, строка 25 · function

```
FVector::FReal UE::MassNavigation::WrapAngle(const FVector::FReal Angle)
```

AST · строки 25–31

```
27 Объявляет — FVector::FReal WrappedAngle = FMath::Fmod(Angle, UE_DOUBLE_PI*2.);
28 Записывает в WrappedAngle значение (WrappedAngle > UE_DOUBLE_PI) ? WrappedAngle - UE_DOUBLE_PI * 2. : WrappedAngle
29 Записывает в WrappedAngle значение (WrappedAngle < -UE_DOUBLE_PI) ? WrappedAngle + UE_DOUBLE_PI * 2. : WrappedAngle
30 Возвращает WrappedAngle
```

<a id="sym-29575"></a>

## UE::MassNavigation::LerpAngle

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationUtils.h, строка 34 · function

```
FVector::FReal UE::MassNavigation::LerpAngle(const FVector::FReal AngleA,const FVector::FReal AngleB,const FVector::FReal T)
```

AST · строки 34–38

```
36 Объявляет — const FVector::FReal DeltaAngle = WrapAngle(AngleB - AngleA);
37 Возвращает AngleA + DeltaAngle * T
```

<a id="sym-29576"></a>

## UE::MassNavigation::ExponentialSmoothingAngle

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationUtils.h, строка 41 · function

```
FVector::FReal UE::MassNavigation::ExponentialSmoothingAngle(const FVector::FReal Angle,const FVector::FReal TargetAngle,const FVector::FReal DeltaTime,const FVector::FReal SmoothingTime)
```

AST · строки 41–51

```
44 Если (SmoothingTime < KINDA_SMALL_NUMBER)
46   Возвращает TargetAngle
48 Объявляет — const FVector::FReal A = DeltaTime / SmoothingTime;
49 Объявляет — const FVector::FReal Exp = FMath::InvExpApprox(A);
50 Возвращает TargetAngle + WrapAngle(Angle - TargetAngle) * Exp
```

<a id="sym-29577"></a>

## UE::MassNavigation::ClampVector

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationUtils.h, строка 54 · function

```
FVector UE::MassNavigation::ClampVector(const FVector Vec,const FVector::FReal Mag)
```

AST · строки 54–61

```
56 Объявляет — const FVector::FReal Len = Vec.SizeSquared();
57 Если (Len > FMath::Square(Mag))
58   Возвращает Vec * Mag / FMath::Sqrt(Len)
60 Возвращает Vec
```

<a id="sym-29578"></a>

## UE::MassNavigation::ProjectPtSeg

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationUtils.h, строка 64 · function

```
FVector::FReal UE::MassNavigation::ProjectPtSeg(const FVector2D Point,const FVector2D Start,const FVector2D End)
```

AST · строки 64–82

```
66 Объявляет — const FVector2D Seg = End - Start;
67 Объявляет — const FVector2D Dir = Point - Start;
68 Объявляет — const FVector::FReal SegSizeSquared = Seg.SizeSquared();
69 Объявляет — const FVector::FReal SegDirDot = FVector2D::DotProduct(Seg, Dir);
71 Если (SegDirDot < 0.)
73   Возвращает 0.
76 Если (SegDirDot > SegSizeSquared)
78   Возвращает 1.
81 Возвращает SegSizeSquared > 0. ? (SegDirDot / SegSizeSquared) : 0.
```

<a id="sym-29579"></a>

## UE::MassNavigation::Smooth

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationUtils.h, строка 85 · function

```
float UE::MassNavigation::Smooth(const float X)
```

AST · строки 85–88

```
87 Возвращает X * X * (3.f - 2.f * X)
```

<a id="sym-29580"></a>

## UE::MassNavigation::Smooth

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationUtils.h, строка 91 · function

```
double UE::MassNavigation::Smooth(const double X)
```

AST · строки 91–94

```
93 Возвращает X * X * (3. - 2. * X)
```

<a id="sym-29581"></a>

## UE::MassNavigation::GetLeftDirection

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationUtils.h, строка 97 · function

```
FVector UE::MassNavigation::GetLeftDirection(const FVector Forward,const FVector Up)
```

AST · строки 97–100

```
99 Возвращает FVector::CrossProduct(Forward, Up).GetSafeNormal()
```

<a id="sym-29582"></a>

## UE::MassNavigation::ComputeMiterNormal

Plugins/AI/MassAI/Source/MassNavigation/Public/MassNavigationUtils.h, строка 103 · function

```
FVector UE::MassNavigation::ComputeMiterNormal(const FVector NormalA,const FVector NormalB)
```

AST · строки 103–113

```
105 Объявляет — FVector Mid = 0.5 * (NormalA + NormalB);
106 Объявляет — const FVector::FReal MidSquared = FVector::DotProduct(Mid, Mid);
107 Если (MidSquared > KINDA_SMALL_NUMBER)
109   Объявляет — const FVector::FReal Scale = FMath::Min(1. / MidSquared, 20.);
110   Обновляет Mid операцией *= с Scale
112 Возвращает Mid
```

<a id="sym-29583"></a>

## FMassSmoothOrientationWeights::FMassSmoothOrientationWeights

Plugins/AI/MassAI/Source/MassNavigation/Public/SmoothOrientation/MassSmoothOrientationFragments.h, строка 17 · prototype

```
FMassSmoothOrientationWeights::FMassSmoothOrientationWeights()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-29584"></a>

## FMassSmoothOrientationWeights::FMassSmoothOrientationWeights

Plugins/AI/MassAI/Source/MassNavigation/Public/SmoothOrientation/MassSmoothOrientationFragments.h, строка 19 · function

```
FMassSmoothOrientationWeights::FMassSmoothOrientationWeights(const float InMoveTargetWeight,const float InVelocityWeight)
```

AST · строки 19–23

```
20 Инициализирует — : MoveTargetWeight(InMoveTargetWeight) , VelocityWeight(InVelocityWeight)
22 Пустое тело функции.
```

<a id="sym-29585"></a>

## UMassSmoothOrientationProcessor::UMassSmoothOrientationProcessor

Plugins/AI/MassAI/Source/MassNavigation/Public/SmoothOrientation/MassSmoothOrientationProcessors.h, строка 20 · prototype

```
UE_API UMassSmoothOrientationProcessor::UMassSmoothOrientationProcessor()
```

[Разбор связанной реализации](symbols-0030.md#sym-29483)

<a id="sym-29586"></a>

## UMassSmoothOrientationProcessor::ConfigureQueries

Plugins/AI/MassAI/Source/MassNavigation/Public/SmoothOrientation/MassSmoothOrientationProcessors.h, строка 23 · prototype

```
UE_API void UMassSmoothOrientationProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0030.md#sym-29484)

<a id="sym-29587"></a>

## UMassSmoothOrientationProcessor::Execute

Plugins/AI/MassAI/Source/MassNavigation/Public/SmoothOrientation/MassSmoothOrientationProcessors.h, строка 24 · prototype

```
UE_API void UMassSmoothOrientationProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0030.md#sym-29485)

<a id="sym-29588"></a>

## UMassSmoothOrientationTrait::BuildTemplate

Plugins/AI/MassAI/Source/MassNavigation/Public/SmoothOrientation/MassSmoothOrientationTrait.h, строка 17 · prototype

```
UE_API void UMassSmoothOrientationTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

[Разбор связанной реализации](symbols-0030.md#sym-29488)

<a id="sym-29589"></a>

## FMassSteeringFragment::Reset

Plugins/AI/MassAI/Source/MassNavigation/Public/Steering/MassSteeringFragments.h, строка 20 · function

```
void FMassSteeringFragment::Reset()
```

Выполняет присваивание DesiredVelocity из FVector::ZeroVector. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 20–23

```
22 Записывает в DesiredVelocity значение FVector::ZeroVector
```

<a id="sym-29590"></a>

## UMassSteerToMoveTargetProcessor::UMassSteerToMoveTargetProcessor

Plugins/AI/MassAI/Source/MassNavigation/Public/Steering/MassSteeringProcessors.h, строка 21 · prototype

```
UMassSteerToMoveTargetProcessor::UMassSteerToMoveTargetProcessor()
```

[Разбор связанной реализации](symbols-0030.md#sym-29491)

<a id="sym-29591"></a>

## UMassSteerToMoveTargetProcessor::ConfigureQueries

Plugins/AI/MassAI/Source/MassNavigation/Public/Steering/MassSteeringProcessors.h, строка 23 · prototype

```
void UMassSteerToMoveTargetProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0030.md#sym-29492)

<a id="sym-29592"></a>

## UMassSteerToMoveTargetProcessor::Execute

Plugins/AI/MassAI/Source/MassNavigation/Public/Steering/MassSteeringProcessors.h, строка 24 · prototype

```
void UMassSteerToMoveTargetProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0030.md#sym-29493)

<a id="sym-29593"></a>

## UMassSteeringTrait::BuildTemplate

Plugins/AI/MassAI/Source/MassNavigation/Public/Steering/MassSteeringTrait.h, строка 18 · prototype

```
UE_API void UMassSteeringTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

[Разбор связанной реализации](symbols-0030.md#sym-29495)

<a id="sym-29594"></a>

## IMPLEMENT_MODULE

Plugins/AI/MassAI/Source/MassNavigationEditor/Private/MassNavigationEditorModule.cpp, строка 11 · function

```
IMPLEMENT_MODULE(FMassNavigationEditorModule,MassNavigationEditor)
```

Границы Ctags · строки 11–17

```
16 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
```

<a id="sym-29595"></a>

## FMassNavigationEditorModule::ShutdownModule

Plugins/AI/MassAI/Source/MassNavigationEditor/Private/MassNavigationEditorModule.cpp, строка 19 · function

```
void FMassNavigationEditorModule::ShutdownModule()
```

AST · строки 19–28

```
21 Вызывает UToolMenus::UnRegisterStartupCallback(this)
22 Вызывает UToolMenus::UnregisterOwner(this)
24 Если (FModuleManager::Get().IsModuleLoaded(TEXT("PropertyEditor")))
26   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
```

<a id="sym-29596"></a>

## FMassNavigationTestingSceneProxy::FMassNavigationTestingSceneProxy

Plugins/AI/MassAI/Source/MassNavigationEditor/Private/MassNavigationTestingActor.cpp, строка 19 · function

```
FMassNavigationTestingSceneProxy::FMassNavigationTestingSceneProxy(const UPrimitiveComponent & InComponent)
```

AST · строки 19–23

```
20 Инициализирует — : FDebugRenderSceneProxy(&InComponent)
22 Записывает в DrawType значение WireMesh
```

<a id="sym-29597"></a>

## FMassNavigationTestingSceneProxy::GetTypeHash

Plugins/AI/MassAI/Source/MassNavigationEditor/Private/MassNavigationTestingActor.cpp, строка 25 · function

```
SIZE_T FMassNavigationTestingSceneProxy::GetTypeHash() const
```

AST · строки 25–29

```
27 Объявляет — static size_t UniquePointer;
28 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-29598"></a>

## FMassNavigationTestingSceneProxy::GetViewRelevance

Plugins/AI/MassAI/Source/MassNavigationEditor/Private/MassNavigationTestingActor.cpp, строка 31 · function

```
FPrimitiveViewRelevance FMassNavigationTestingSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 31–39

```
33 Объявляет — FPrimitiveViewRelevance Result;
34 Записывает в Result.bDrawRelevance значение IsShown(View)
35 Записывает в Result.bDynamicRelevance значение true
36 Записывает в Result.bShadowRelevance значение IsShadowCast(View)
37 Записывает в Result.bEditorPrimitiveRelevance значение UseEditorCompositing(View)
38 Возвращает Result
```

<a id="sym-29599"></a>

## FMassNavigationTestingSceneProxy::GetMemoryFootprint

Plugins/AI/MassAI/Source/MassNavigationEditor/Private/MassNavigationTestingActor.cpp, строка 41 · function

```
uint32 FMassNavigationTestingSceneProxy::GetMemoryFootprint(void) const
```

AST · строки 41–44

```
43 Возвращает sizeof(*this) + FDebugRenderSceneProxy::GetAllocatedSize()
```

<a id="sym-29600"></a>

## UMassNavigationTestingComponent::UMassNavigationTestingComponent

Plugins/AI/MassAI/Source/MassNavigationEditor/Private/MassNavigationTestingActor.cpp, строка 51 · function

```
UMassNavigationTestingComponent::UMassNavigationTestingComponent(const FObjectInitializer & ObjectInitialize)
```

AST · строки 51–55

```
52 Инициализирует — : Super(ObjectInitialize)
54 Записывает в SearchExtent значение FVector(150.0f)
```

<a id="sym-29601"></a>

## UMassNavigationTestingComponent::PostEditChangeProperty

Plugins/AI/MassAI/Source/MassNavigationEditor/Private/MassNavigationTestingActor.cpp, строка 58 · function

```
void UMassNavigationTestingComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 58–62

```
60 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
61 Вызывает UpdateTests()
```

<a id="sym-29602"></a>

## UMassNavigationTestingComponent::OnRegister

Plugins/AI/MassAI/Source/MassNavigationEditor/Private/MassNavigationTestingActor.cpp, строка 65 · function

```
void UMassNavigationTestingComponent::OnRegister()
```

AST · строки 65–78

```
67 Вызывает Super::OnRegister()
68 Ветка препроцессора — #if WITH_EDITOR
70   Записывает в OnDataChangedHandle значение UE::ZoneGraphDelegates::OnZoneGraphDataBuildDone.AddUObject(this, &UMassNavigationTestingComponent::OnZoneGraphDataBuildDone)
72 Записывает в OnDataAddedHandle значение UE::ZoneGraphDelegates::OnPostZoneGraphDataAdded.AddUObject(this, &UMassNavigationTestingComponent::OnZoneGraphDataChanged)
73 Записывает в OnDataRemovedHandle значение UE::ZoneGraphDelegates::OnPreZoneGraphDataRemoved.AddUObject(this, &UMassNavigationTestingComponent::OnZoneGraphDataChanged)
75 Записывает в ZoneGraph значение UWorld::GetSubsystem<UZoneGraphSubsystem>(GetWorld())
77 Вызывает UpdateTests()
```

<a id="sym-29603"></a>

## UMassNavigationTestingComponent::OnUnregister

Plugins/AI/MassAI/Source/MassNavigationEditor/Private/MassNavigationTestingActor.cpp, строка 80 · function

```
void UMassNavigationTestingComponent::OnUnregister()
```

AST · строки 80–88

```
82 Вызывает Super::OnUnregister()
83 Ветка препроцессора — #if WITH_EDITOR
84   Вызывает UE::ZoneGraphDelegates::OnZoneGraphDataBuildDone.Remove(OnDataChangedHandle)
86 Вызывает UE::ZoneGraphDelegates::OnPostZoneGraphDataAdded.Remove(OnDataAddedHandle)
87 Вызывает UE::ZoneGraphDelegates::OnPreZoneGraphDataRemoved.Remove(OnDataRemovedHandle)
```

<a id="sym-29604"></a>

## UMassNavigationTestingComponent::OnZoneGraphDataChanged

Plugins/AI/MassAI/Source/MassNavigationEditor/Private/MassNavigationTestingActor.cpp, строка 90 · function

```
void UMassNavigationTestingComponent::OnZoneGraphDataChanged(const AZoneGraphData * ZoneGraphData)
```

AST · строки 90–99

```
93 Если (ZoneGraphData == nullptr || ZoneGraphData->GetWorld() != GetWorld())
95   Завершает вызов без значения
98 Вызывает UpdateTests()
```

<a id="sym-29605"></a>

## UMassNavigationTestingComponent::OnZoneGraphDataBuildDone

Plugins/AI/MassAI/Source/MassNavigationEditor/Private/MassNavigationTestingActor.cpp, строка 102 · function

```
void UMassNavigationTestingComponent::OnZoneGraphDataBuildDone(const struct FZoneGraphBuildData & BuildData)
```

Передаёт управление UpdateTests без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает UpdateTests()
```

<a id="sym-29606"></a>

## UMassNavigationTestingComponent::CalcBounds

Plugins/AI/MassAI/Source/MassNavigationEditor/Private/MassNavigationTestingActor.cpp, строка 108 · function

```
FBoxSphereBounds UMassNavigationTestingComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 108–112

```
110 Объявляет — const FVector ActorPosition = LocalToWorld.GetTranslation();
111 Возвращает FBox(ActorPosition - SearchExtent, ActorPosition + SearchExtent)
```

<a id="sym-29607"></a>

## UMassNavigationTestingComponent::UpdateTests

Plugins/AI/MassAI/Source/MassNavigationEditor/Private/MassNavigationTestingActor.cpp, строка 114 · function

```
void UMassNavigationTestingComponent::UpdateTests()
```

AST · строки 114–179

```
116 Если (!ZoneGraph)
118   Завершает вызов без значения
121 Объявляет — const FVector WorldPosition = GetOwner()->GetActorLocation();
124 Объявляет — float DistanceSqr = 0.0f;
125 Если (PinnedLane.IsValid())
127   Вызывает ZoneGraph->FindNearestLocationOnLane(LaneLocation.LaneHandle, FBox(WorldPosition - SearchExtent, WorldPosition + SearchExtent), LaneLocation, DistanceSqr)
129 Иначе
131   Вызывает ZoneGraph->FindNearestLane(FBox(WorldPosition - SearchExtent, WorldPosition + SearchExtent), QueryFilter, LaneLocation, DistanceSqr)
134 Вызывает CachedLane.Reset()
135 Вызывает ShortPaths.Reset()
137 Вызывает GoalLaneLocation.Reset()
139 Если (LaneLocation.IsValid())
141   Объявляет — const FVector GoalWorldPosition = WorldPosition + GoalPosition;
142   Вызывает ZoneGraph->FindNearestLocationOnLane(LaneLocation.LaneHandle, FBox(GoalWorldPosition - SearchExtent, GoalWorldPosition + SearchExtent), GoalLaneLocation, DistanceSqr)
144   Если (const FZoneGraphStorage* ZoneStorage = ZoneGraph->GetZoneGraphStorage(LaneLocation.LaneHandle.DataHandle))
146     Объявляет — constexpr float InflateDistance = 200.0f;
147     Вызывает CachedLane.CacheLaneData(*ZoneStorage, LaneLocation.LaneHandle, LaneLocation.DistanceAlongLane, GoalLaneLocation.DistanceAlongLane, InflateDistance)
150     Объявляет — FZoneGraphShortPathRequest PathRequest;
151     Записывает в PathRequest.bMoveReverse значение GoalLaneLocation.DistanceAlongLane < LaneLocation.DistanceAlongLane
152     Записывает в PathRequest.TargetDistance значение GoalLaneLocation.DistanceAlongLane
153     Если (bHasSpecificEndPoint)
155       Записывает в PathRequest.EndOfPathPosition значение GoalWorldPosition
157     Вызывает PathRequest.AnticipationDistance.Set(AnticipationDistance)
159     Записывает в PathRequest.StartPosition значение WorldPosition
160     Объявляет — float StartDistanceAlongPath = LaneLocation.DistanceAlongLane;
161     Цикл — for (int32 Iter = 0; Iter < 5; Iter++)
163       Объявляет — FMassZoneGraphShortPathFragment& ShortPath = ShortPaths.AddDefaulted_GetRef();
164       Вызывает ShortPath.RequestPath(CachedLane, PathRequest, StartDistanceAlongPath, AgentRadius)
166       Если (ShortPath.NumPoints == 0 || !ShortPath.bPartialResult)
168         Выходит из ближайшего цикла или switch — break;
172       Записывает в PathRequest.StartPosition значение ShortPath.Points[ShortPath.NumPoints - 1].Position
173       Записывает в StartDistanceAlongPath значение ShortPath.Points[ShortPath.NumPoints - 1].DistanceAlongLane.Get()
178 Вызывает MarkRenderStateDirty()
```

<a id="sym-29608"></a>

## UMassNavigationTestingComponent::PinLane

Plugins/AI/MassAI/Source/MassNavigationEditor/Private/MassNavigationTestingActor.cpp, строка 181 · function

```
void UMassNavigationTestingComponent::PinLane()
```

AST · строки 181–188

```
183 Если (LaneLocation.IsValid())
185   Записывает в PinnedLane значение LaneLocation.LaneHandle
187 Вызывает UpdateTests()
```

<a id="sym-29609"></a>

## UMassNavigationTestingComponent::ClearPinnedLane

Plugins/AI/MassAI/Source/MassNavigationEditor/Private/MassNavigationTestingActor.cpp, строка 190 · function

```
void UMassNavigationTestingComponent::ClearPinnedLane()
```

AST · строки 190–194

```
192 Вызывает PinnedLane.Reset()
193 Вызывает UpdateTests()
```

<a id="sym-29610"></a>

## UMassNavigationTestingComponent::CreateDebugSceneProxy

Plugins/AI/MassAI/Source/MassNavigationEditor/Private/MassNavigationTestingActor.cpp, строка 198 · function

```
FDebugRenderSceneProxy * UMassNavigationTestingComponent::CreateDebugSceneProxy()
```

AST · строки 198–292

```
200 Объявляет — FMassNavigationTestingSceneProxy* DebugProxy = new FMassNavigationTestingSceneProxy(*this);
202 Объявляет — const FTransform& ActorTransform = GetOwner()->GetActorTransform();
203 Объявляет — const FVector Center = ActorTransform.GetLocation();
204 Объявляет — const FVector Goal = Center + GoalPosition;
206 Объявляет — static constexpr float TickSize = 25.0f;
208 Вызывает DebugProxy->Boxes.Emplace(FBox(Center - SearchExtent, Center + SearchExtent), FColorList::SkyBlue)
210 Вызывает DebugProxy->Lines.Emplace(Center + FVector(-TickSize, 0, 0), Center + FVector(TickSize, 0, 0), FColorList::SkyBlue)
211 Вызывает DebugProxy->Lines.Emplace(Center + FVector(0, -TickSize, 0), Center + FVector(0, TickSize, 0), FColorList::SkyBlue)
212 Вызывает DebugProxy->Lines.Emplace(Center + FVector(0, 0, -TickSize), Center + FVector(0, 0, TickSize), FColorList::SkyBlue)
214 Вызывает DebugProxy->Lines.Emplace(Goal + FVector(-TickSize, 0, 0), Goal + FVector(TickSize, 0, 0), FColorList::YellowGreen)
215 Вызывает DebugProxy->Lines.Emplace(Goal + FVector(0, -TickSize, 0), Goal + FVector(0, TickSize, 0), FColorList::YellowGreen)
216 Вызывает DebugProxy->Lines.Emplace(Goal + FVector(0, 0, -TickSize), Goal + FVector(0, 0, TickSize), FColorList::YellowGreen)
218 Объявляет — const FVector ZOffset(0,0,10);
219 Объявляет — const FVector ZOffsetPath(0,0,20);
221 Если (LaneLocation.IsValid())
223   Вызывает DebugProxy->Lines.Emplace(LaneLocation.Position - LaneLocation.Up * TickSize, LaneLocation.Position + LaneLocation.Up * TickSize * 3.0f, FColorList::SkyBlue)
224   Вызывает DebugProxy->Lines.Emplace(Center, LaneLocation.Position, FColorList::SkyBlue)
227 Если (GoalLaneLocation.IsValid())
229   Вызывает DebugProxy->Lines.Emplace(GoalLaneLocation.Position - GoalLaneLocation.Up * TickSize, GoalLaneLocation.Position + GoalLaneLocation.Up * TickSize * 3.0f, FColorList::YellowGreen)
230   Вызывает DebugProxy->Lines.Emplace(Goal, GoalLaneLocation.Position, FColorList::YellowGreen)
233 Если (CachedLane.NumPoints > 1)
235   Объявляет — const float LeftSpace = CachedLane.LaneWidth.Get() * 0.5f + CachedLane.LaneLeftSpace.Get() - AgentRadius;
236   Объявляет — const float RightSpace = CachedLane.LaneWidth.Get() * 0.5f + CachedLane.LaneRightSpace.Get() - AgentRadius;
238   Цикл — for (uint8 PointIndex = 0; PointIndex < CachedLane.NumPoints - 1; PointIndex++)
240     Вызывает DebugProxy->Lines.Emplace(CachedLane.LanePoints[PointIndex] + ZOffset, CachedLane.LanePoints[PointIndex + 1] + ZOffset, FColorList::Grey, 4.0f)
243     Объявляет — const FVector StartTangent = CachedLane.LaneTangentVectors[PointIndex].GetVector();
244     Объявляет — const FVector StartLeftDir = FVector::CrossProduct(StartTangent, FVector::UpVector);
245     Объявляет — const FVector StartLeftPos = CachedLane.LanePoints[PointIndex] + ZOffset + StartLeftDir * LeftSpace;
246     Объявляет — const FVector StartRightPos = CachedLane.LanePoints[PointIndex] + ZOffset + StartLeftDir * -RightSpace;
248     Объявляет — const FVector EndTangent = CachedLane.LaneTangentVectors[PointIndex + 1].GetVector();
249     Объявляет — const FVector EndLeftDir = FVector::CrossProduct(EndTangent, FVector::UpVector);
250     Объявляет — const FVector EndLeftPos = CachedLane.LanePoints[PointIndex + 1] + ZOffset + EndLeftDir * LeftSpace;
251     Объявляет — const FVector EndRightPos = CachedLane.LanePoints[PointIndex + 1] + ZOffset + EndLeftDir * -RightSpace;
253     Вызывает DebugProxy->Lines.Emplace(StartLeftPos, EndLeftPos, FColorList::LightGrey, 1.0f)
254     Вызывает DebugProxy->Lines.Emplace(StartRightPos, EndRightPos, FColorList::LightGrey, 1.0f)
256     Если (PointIndex == 0)
258       Вызывает DebugProxy->Lines.Emplace(StartLeftPos, StartRightPos, FColorList::LightGrey, 1.0f)
260     Иначе
260       Если (PointIndex == (CachedLane.NumPoints - 1))
262         Вызывает DebugProxy->Lines.Emplace(EndLeftPos, EndRightPos, FColorList::LightGrey, 1.0f)
268 Цикл — for (int32 PathIndex = 0; PathIndex < ShortPaths.Num(); PathIndex++)
270   Объявляет — const FMassZoneGraphShortPathFragment& ShortPath = ShortPaths[PathIndex];
271   Объявляет — const FColor PathColor = (PathIndex & 1) ? FColor::Orange : FColor::Emerald;
273   Если (ShortPath.NumPoints > 1)
275     Цикл — for (uint8 PointIndex = 0; PointIndex < ShortPath.NumPoints; PointIndex++)
277       Объявляет — const FVector Position = ShortPath.Points[PointIndex].Position + ZOffsetPath;
278       Объявляет — const FVector LeftDir = FVector::CrossProduct(ShortPath.Points[PointIndex].Tangent.GetVector(), FVector::UpVector);
280       Вызывает DebugProxy->Lines.Emplace(Position - LeftDir * TickSize, Position + LeftDir * TickSize, PathColor, 2.0f)
281       Вызывает DebugProxy->Texts.Emplace(FString::Printf(TEXT("%d"), (int32)PointIndex), Position, PathColor)
284     Цикл — for (uint8 PointIndex = 0; PointIndex < ShortPath.NumPoints - 1; PointIndex++)
286       Вызывает DebugProxy->Lines.Emplace(ShortPath.Points[PointIndex].Position + ZOffsetPath, ShortPath.Points[PointIndex + 1].Position + ZOffsetPath, PathColor, 4.0f)
291 Возвращает DebugProxy
```

<a id="sym-29611"></a>

## AMassNavigationTestingActor::AMassNavigationTestingActor

Plugins/AI/MassAI/Source/MassNavigationEditor/Private/MassNavigationTestingActor.cpp, строка 298 · function

```
AMassNavigationTestingActor::AMassNavigationTestingActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 298–305

```
299 Инициализирует — : Super(ObjectInitializer)
301 Записывает в DebugComp значение CreateDefaultSubobject<UMassNavigationTestingComponent>(TEXT("DebugComp"))
302 Записывает в RootComponent значение DebugComp
304 Вызывает SetCanBeDamaged(false)
```

<a id="sym-29612"></a>

## AMassNavigationTestingActor::PostEditMove

Plugins/AI/MassAI/Source/MassNavigationEditor/Private/MassNavigationTestingActor.cpp, строка 308 · function

```
void AMassNavigationTestingActor::PostEditMove(bool bFinished)
```

AST · строки 308–314

```
310 Если (DebugComp)
312   Вызывает DebugComp->UpdateTests()
```

<a id="sym-29613"></a>

## AMassNavigationTestingActor::PinLane

Plugins/AI/MassAI/Source/MassNavigationEditor/Private/MassNavigationTestingActor.cpp, строка 317 · function

```
void AMassNavigationTestingActor::PinLane()
```

AST · строки 317–323

```
319 Если (DebugComp)
321   Вызывает DebugComp->PinLane()
```

<a id="sym-29614"></a>

## AMassNavigationTestingActor::ClearPinnedLane

Plugins/AI/MassAI/Source/MassNavigationEditor/Private/MassNavigationTestingActor.cpp, строка 325 · function

```
void AMassNavigationTestingActor::ClearPinnedLane()
```

AST · строки 325–331

```
327 Если (DebugComp)
329   Вызывает DebugComp->ClearPinnedLane()
```

<a id="sym-29615"></a>

## FMassNavigationTestingSceneProxy::FMassNavigationTestingSceneProxy

Plugins/AI/MassAI/Source/MassNavigationEditor/Private/MassNavigationTestingActor.h, строка 23 · prototype

```
UE_API FMassNavigationTestingSceneProxy::FMassNavigationTestingSceneProxy(const UPrimitiveComponent & InComponent)
```

[Разбор связанной реализации](symbols-0030.md#sym-29596)

<a id="sym-29616"></a>

## FMassNavigationTestingSceneProxy::GetTypeHash

Plugins/AI/MassAI/Source/MassNavigationEditor/Private/MassNavigationTestingActor.h, строка 25 · prototype

```
UE_API SIZE_T FMassNavigationTestingSceneProxy::GetTypeHash() const
```

[Разбор связанной реализации](symbols-0030.md#sym-29597)

<a id="sym-29617"></a>

## FMassNavigationTestingSceneProxy::GetViewRelevance

Plugins/AI/MassAI/Source/MassNavigationEditor/Private/MassNavigationTestingActor.h, строка 26 · prototype

```
UE_API FPrimitiveViewRelevance FMassNavigationTestingSceneProxy::GetViewRelevance(const FSceneView * View) const
```

[Разбор связанной реализации](symbols-0030.md#sym-29598)

<a id="sym-29618"></a>

## FMassNavigationTestingSceneProxy::GetMemoryFootprint

Plugins/AI/MassAI/Source/MassNavigationEditor/Private/MassNavigationTestingActor.h, строка 27 · prototype

```
UE_API uint32 FMassNavigationTestingSceneProxy::GetMemoryFootprint(void) const
```

[Разбор связанной реализации](symbols-0030.md#sym-29599)

<a id="sym-29619"></a>

## UMassNavigationTestingComponent::UMassNavigationTestingComponent

Plugins/AI/MassAI/Source/MassNavigationEditor/Private/MassNavigationTestingActor.h, строка 37 · prototype

```
UE_API UMassNavigationTestingComponent::UMassNavigationTestingComponent(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0030.md#sym-29600)

<a id="sym-29620"></a>

## UMassNavigationTestingComponent::PostEditChangeProperty

Plugins/AI/MassAI/Source/MassNavigationEditor/Private/MassNavigationTestingActor.h, строка 40 · prototype

```
UE_API void UMassNavigationTestingComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0030.md#sym-29601)

<a id="sym-29621"></a>

## UMassNavigationTestingComponent::OnRegister

Plugins/AI/MassAI/Source/MassNavigationEditor/Private/MassNavigationTestingActor.h, строка 43 · prototype

```
UE_API void UMassNavigationTestingComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0030.md#sym-29602)

<a id="sym-29622"></a>

## UMassNavigationTestingComponent::OnUnregister

Plugins/AI/MassAI/Source/MassNavigationEditor/Private/MassNavigationTestingActor.h, строка 44 · prototype

```
UE_API void UMassNavigationTestingComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0030.md#sym-29603)

<a id="sym-29623"></a>

## UMassNavigationTestingComponent::CalcBounds

Plugins/AI/MassAI/Source/MassNavigationEditor/Private/MassNavigationTestingActor.h, строка 46 · prototype

```
UE_API FBoxSphereBounds UMassNavigationTestingComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0030.md#sym-29606)

<a id="sym-29624"></a>

## UMassNavigationTestingComponent::CreateDebugSceneProxy

Plugins/AI/MassAI/Source/MassNavigationEditor/Private/MassNavigationTestingActor.h, строка 49 · prototype

```
UE_API FDebugRenderSceneProxy * UMassNavigationTestingComponent::CreateDebugSceneProxy()
```

[Разбор связанной реализации](symbols-0030.md#sym-29610)

<a id="sym-29625"></a>

## UMassNavigationTestingComponent::UpdateTests

Plugins/AI/MassAI/Source/MassNavigationEditor/Private/MassNavigationTestingActor.h, строка 52 · prototype

```
UE_API void UMassNavigationTestingComponent::UpdateTests()
```

[Разбор связанной реализации](symbols-0030.md#sym-29607)

<a id="sym-29626"></a>

## UMassNavigationTestingComponent::PinLane

Plugins/AI/MassAI/Source/MassNavigationEditor/Private/MassNavigationTestingActor.h, строка 53 · prototype

```
UE_API void UMassNavigationTestingComponent::PinLane()
```

[Разбор связанной реализации](symbols-0030.md#sym-29608)

<a id="sym-29627"></a>

## UMassNavigationTestingComponent::ClearPinnedLane

Plugins/AI/MassAI/Source/MassNavigationEditor/Private/MassNavigationTestingActor.h, строка 54 · prototype

```
UE_API void UMassNavigationTestingComponent::ClearPinnedLane()
```

[Разбор связанной реализации](symbols-0030.md#sym-29609)

<a id="sym-29628"></a>

## UMassNavigationTestingComponent::OnZoneGraphDataBuildDone

Plugins/AI/MassAI/Source/MassNavigationEditor/Private/MassNavigationTestingActor.h, строка 59 · prototype

```
UE_API void UMassNavigationTestingComponent::OnZoneGraphDataBuildDone(const struct FZoneGraphBuildData & BuildData)
```

[Разбор связанной реализации](symbols-0030.md#sym-29605)

<a id="sym-29629"></a>

## UMassNavigationTestingComponent::OnZoneGraphDataChanged

Plugins/AI/MassAI/Source/MassNavigationEditor/Private/MassNavigationTestingActor.h, строка 61 · prototype

```
UE_API void UMassNavigationTestingComponent::OnZoneGraphDataChanged(const AZoneGraphData * ZoneGraphData)
```

[Разбор связанной реализации](symbols-0030.md#sym-29604)

<a id="sym-29630"></a>

## AMassNavigationTestingActor::AMassNavigationTestingActor

Plugins/AI/MassAI/Source/MassNavigationEditor/Private/MassNavigationTestingActor.h, строка 108 · prototype

```
UE_API AMassNavigationTestingActor::AMassNavigationTestingActor(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0030.md#sym-29611)

<a id="sym-29631"></a>

## AMassNavigationTestingActor::PostEditMove

Plugins/AI/MassAI/Source/MassNavigationEditor/Private/MassNavigationTestingActor.h, строка 111 · prototype

```
UE_API void AMassNavigationTestingActor::PostEditMove(bool bFinished)
```

[Разбор связанной реализации](symbols-0030.md#sym-29612)

<a id="sym-29632"></a>

## AMassNavigationTestingActor::PinLane

Plugins/AI/MassAI/Source/MassNavigationEditor/Private/MassNavigationTestingActor.h, строка 115 · prototype

```
UE_API void AMassNavigationTestingActor::PinLane()
```

[Разбор связанной реализации](symbols-0030.md#sym-29613)

<a id="sym-29633"></a>

## AMassNavigationTestingActor::ClearPinnedLane

Plugins/AI/MassAI/Source/MassNavigationEditor/Private/MassNavigationTestingActor.h, строка 118 · prototype

```
UE_API void AMassNavigationTestingActor::ClearPinnedLane()
```

[Разбор связанной реализации](symbols-0030.md#sym-29614)

<a id="sym-29634"></a>

## FMassNavigationEditorModule::StartupModule

Plugins/AI/MassAI/Source/MassNavigationEditor/Public/MassNavigationEditorModule.h, строка 20 · prototype

```
void FMassNavigationEditorModule::StartupModule()
```

Комментарий исходника

```
Begin IModuleInterface
```

<a id="sym-29635"></a>

## FMassNavigationEditorModule::ShutdownModule

Plugins/AI/MassAI/Source/MassNavigationEditor/Public/MassNavigationEditorModule.h, строка 21 · prototype

```
void FMassNavigationEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0030.md#sym-29595)

<a id="sym-29636"></a>

## UE::MassNavigation::ZoneGraphPath::FCachedLaneSegmentIterator::FCachedLaneSegmentIterator

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Private/MassZoneGraphNavigationFragments.cpp, строка 14 · function

```
UE::MassNavigation::ZoneGraphPath::FCachedLaneSegmentIterator::FCachedLaneSegmentIterator(const FMassZoneGraphCachedLaneFragment & InCachedLane,const float DistanceAlongPath,const bool bInMoveReverse)
```

AST · строки 14–22

```
15 Инициализирует — : CachedLane(InCachedLane) , SegmentInc(bInMoveReverse ? -1 : 1) , bMoveReverse(bInMoveReverse)
19 Вызывает check(CachedLane.NumPoints >= 2)
20 Записывает в CurrentSegment значение CachedLane.FindSegmentIndexAtDistance(DistanceAlongPath)
21 Записывает в LastSegment значение bInMoveReverse ? 0 : ((int32)CachedLane.NumPoints - 2)
```

<a id="sym-29637"></a>

## UE::MassNavigation::ZoneGraphPath::FCachedLaneSegmentIterator::HasReachedDistance

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Private/MassZoneGraphNavigationFragments.cpp, строка 24 · function

```
bool UE::MassNavigation::ZoneGraphPath::FCachedLaneSegmentIterator::HasReachedDistance(const float Distance) const
```

AST · строки 24–49

```
26 Если (CurrentSegment == LastSegment)
28   Возвращает true
31 Если (bMoveReverse)
33   Объявляет — const float SegStartDistance = CachedLane.LanePointProgressions[CurrentSegment].Get();
34   Если (Distance > SegStartDistance)
36     Возвращает true
39 Иначе
41   Объявляет — const float SegEndDistance = CachedLane.LanePointProgressions[CurrentSegment + 1].Get();
42   Если (Distance < SegEndDistance)
44     Возвращает true
48 Возвращает false
```

<a id="sym-29638"></a>

## UE::MassNavigation::ZoneGraphPath::FCachedLaneSegmentIterator::Next

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Private/MassZoneGraphNavigationFragments.cpp, строка 51 · function

```
void UE::MassNavigation::ZoneGraphPath::FCachedLaneSegmentIterator::Next()
```

AST · строки 51–57

```
53 Если (CurrentSegment != LastSegment)
55   Обновляет CurrentSegment операцией += с SegmentInc
```

<a id="sym-29639"></a>

## FMassZoneGraphCachedLaneFragment::CacheLaneData

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Private/MassZoneGraphNavigationFragments.cpp, строка 68 · function

```
void FMassZoneGraphCachedLaneFragment::CacheLaneData(const FZoneGraphStorage & ZoneGraphStorage,const FZoneGraphLaneHandle CurrentLaneHandle,const float CurrentDistanceAlongLane,const float TargetDistanceAlongLane,const float InflateDistance)
```

AST · строки 68–158

```
71 Объявляет — const FZoneLaneData& Lane = ZoneGraphStorage.Lanes[CurrentLaneHandle.Index];
73 Объявляет — const float StartDistance = FMath::Min(CurrentDistanceAlongLane, TargetDistanceAlongLane);
74 Объявляет — const float EndDistance = FMath::Max(CurrentDistanceAlongLane, TargetDistanceAlongLane);
75 Объявляет — const float CurrentLaneLength = ZoneGraphStorage.LanePointProgressions[Lane.PointsEnd - 1];
78 Объявляет — const float InflatedStartDistance = FMath::Max(0.0f, StartDistance - InflateDistance);
79 Объявляет — const float InflatedEndDistance = FMath::Min(EndDistance + InflateDistance, CurrentLaneLength);
80 Если (LaneHandle == CurrentLaneHandle && NumPoints > 0 && InflatedStartDistance >= LanePointProgressions[0].Get() && InflatedEndDistance <= LanePointProgressions[NumPoints - 1].Get())
85   Завершает вызов без значения
88 Вызывает Reset()
89 Операция — CacheID++
91 Записывает в LaneHandle значение CurrentLaneHandle
92 Записывает в LaneWidth значение FMassInt16Real(Lane.Width)
93 Записывает в LaneLength значение CurrentLaneLength
95 Объявляет — const int32 LaneNumPoints = Lane.PointsEnd - Lane.PointsBegin;
96 Если (LaneNumPoints <= (int32)MaxPoints)
99   Записывает в NumPoints значение (uint8)LaneNumPoints
100   Цикл — for (int32 Index = 0; Index < (int32)NumPoints; Index++)
102     Записывает в LanePoints[Index] значение ZoneGraphStorage.LanePoints[Lane.PointsBegin + Index]
103     Записывает в LaneTangentVectors[Index] значение FMassSnorm8Vector2D(FVector2D(ZoneGraphStorage.LaneTangentVectors[Lane.PointsBegin + Index]))
104     Записывает в LanePointProgressions[Index] значение FMassInt16Real10(ZoneGraphStorage.LanePointProgressions[Lane.PointsBegin + Index])
107 Иначе
110   Объявляет — int32 StartSegmentIndex = 0;
111   Объявляет — int32 EndSegmentIndex = 0;
112   Вызывает UE::ZoneGraph::Query::CalculateLaneSegmentIndexAtDistance(ZoneGraphStorage, CurrentLaneHandle, StartDistance, StartSegmentIndex)
113   Вызывает UE::ZoneGraph::Query::CalculateLaneSegmentIndexAtDistance(ZoneGraphStorage, CurrentLaneHandle, EndDistance, EndSegmentIndex)
116   Если ((StartSegmentIndex - 1) >= Lane.PointsBegin && (StartDistance - InflateDistance) < ZoneGraphStorage.LanePointProgressions[StartSegmentIndex])
118     Операция — StartSegmentIndex--
121   Если ((EndSegmentIndex + 1) < (Lane.PointsEnd - 2) && (EndDistance + InflateDistance) > ZoneGraphStorage.LanePointProgressions[EndSegmentIndex + 1])
123     Операция — EndSegmentIndex++
126   Записывает в NumPoints значение (uint8)FMath::Min((EndSegmentIndex - StartSegmentIndex) + 2, (int32)MaxPoints)
128   Цикл — for (int32 Index = 0; Index < (int32)NumPoints; Index++)
130     Вызывает check((StartSegmentIndex + Index) >= Lane.PointsBegin && (StartSegmentIndex + Index) < Lane.PointsEnd)
131     Записывает в LanePoints[Index] значение ZoneGraphStorage.LanePoints[StartSegmentIndex + Index]
132     Записывает в LaneTangentVectors[Index] значение FMassSnorm8Vector2D(FVector2D(ZoneGraphStorage.LaneTangentVectors[StartSegmentIndex + Index]))
133     Записывает в LanePointProgressions[Index] значение FMassInt16Real10(ZoneGraphStorage.LanePointProgressions[StartSegmentIndex + Index])
138 Объявляет — TArray<FZoneGraphLinkedLane> LinkedLanes;
139 Вызывает UE::ZoneGraph::Query::GetLinkedLanes(ZoneGraphStorage, CurrentLaneHandle, EZoneLaneLinkType::Adjacent, EZoneLaneLinkFlags::Left|EZoneLaneLinkFlags::Right, EZoneLaneLinkFlags::None, LinkedLanes)
141 Объявляет — float AdjacentLeftWidth = 0.0f;
142 Объявляет — float AdjacentRightWidth = 0.0f;
143 Перебор — for (const FZoneGraphLinkedLane& LinkedLane : LinkedLanes)
145   Если (LinkedLane.HasFlags(EZoneLaneLinkFlags::Left))
147     Объявляет — const FZoneLaneData& AdjacentLane = ZoneGraphStorage.Lanes[LinkedLane.DestLane.Index];
148     Обновляет AdjacentLeftWidth операцией += с AdjacentLane.Width
150   Иначе
150     Если (LinkedLane.HasFlags(EZoneLaneLinkFlags::Right))
152       Объявляет — const FZoneLaneData& AdjacentLane = ZoneGraphStorage.Lanes[LinkedLane.DestLane.Index];
153       Обновляет AdjacentRightWidth операцией += с AdjacentLane.Width
156 Записывает в LaneLeftSpace значение FMassInt16Real(AdjacentLeftWidth)
157 Записывает в LaneRightSpace значение FMassInt16Real(AdjacentRightWidth)
```

<a id="sym-29640"></a>

## FMassZoneGraphShortPathFragment::RequestPath

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Private/MassZoneGraphNavigationFragments.cpp, строка 161 · function

```
bool FMassZoneGraphShortPathFragment::RequestPath(const FMassZoneGraphCachedLaneFragment & CachedLane,const FZoneGraphShortPathRequest & Request,const float InCurrentDistanceAlongLane,const float AgentRadius)
```

AST · строки 161–441

```
163 Вызывает Reset()
165 Если (CachedLane.NumPoints < 2)
167   Возвращает false
172 Операция — static_assert(std::is_same_v<decltype(FMassZoneGraphPathPoint::Distance), FMassInt16Real>, "Assuming FMassZoneGraphPathPoint::Distance is quantized to 10 units.");
173 Объявляет — const float LaneLengthQuantized = FMath::CeilToFloat(CachedLane.LaneLength / 10.0f) * 10.0f;
175 Объявляет — static constexpr float Epsilon = 0.1f;
176 Вызывает ensureMsgf(InCurrentDistanceAlongLane >= -Epsilon && InCurrentDistanceAlongLane <= (LaneLengthQuantized + Epsilon), TEXT("Current distance %f should be within the lane bounds 0.0 - %f"), InCurrentDistanceAlongLane, LaneLengthQuantized)
178 Объявляет — const float CurrentDistanceAlongLane = FMath::Min(InCurrentDistanceAlongLane, CachedLane.LaneLength);
181 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
182   Записывает в DebugLaneHandle значение CachedLane.LaneHandle
185 Записывает в bMoveReverse значение Request.bMoveReverse
186 Записывает в EndOfPathIntent значение Request.EndOfPathIntent
187 Записывает в bPartialResult значение false
189 Объявляет — const float DeflatedLaneHalfWidth = FMath::Max(0.0f, CachedLane.LaneWidth.Get() - AgentRadius) * 0.5f;
190 Объявляет — const float DeflatedLaneLeft = DeflatedLaneHalfWidth + CachedLane.LaneLeftSpace.Get();
191 Объявляет — const float DeflatedLaneRight = DeflatedLaneHalfWidth + CachedLane.LaneRightSpace.Get();
193 Объявляет — const float TargetDistanceAlongLane = FMath::Clamp(Request.TargetDistance, 0.0f, CachedLane.LaneLength);
194 Объявляет — const float MinDistanceAlongLane = FMath::Min(CurrentDistanceAlongLane, TargetDistanceAlongLane);
195 Объявляет — const float MaxDistanceAlongLane = FMath::Max(CurrentDistanceAlongLane, TargetDistanceAlongLane);
197 Объявляет — const float TangentSign = Request.bMoveReverse ? -1.0f : 1.0f;
200 Объявляет — constexpr float OffLaneCapSlop = 10.0f;
201 Объявляет — constexpr float OffLaneEdgeSlop = 1.0f;
204 Объявляет — FVector StartLanePosition;
205 Объявляет — FVector StartLaneTangent;
206 Вызывает CachedLane.GetPointAndTangentAtDistance(CurrentDistanceAlongLane, StartLanePosition, StartLaneTangent)
207 Объявляет — float StartDistanceAlongPath = CurrentDistanceAlongLane;
209 Объявляет — FVector StartPosition = Request.StartPosition;
211 Объявляет — const FVector StartDelta = StartPosition - StartLanePosition;
212 Объявляет — const FVector StartLeftDir = FVector::CrossProduct(StartLaneTangent, FVector::UpVector);
213 Объявляет — float StartLaneOffset = FloatCastChecked<float>(FVector::DotProduct(StartLeftDir, StartDelta), UE::LWC::DefaultFloatPrecision);
214 Объявляет — float StartLaneForwardOffset = FloatCastChecked<float>(FVector::DotProduct(StartLaneTangent, StartDelta) * TangentSign, UE::LWC::DefaultFloatPrecision);
216 Объявляет — const bool bStartOffLane = StartLaneForwardOffset < -OffLaneCapSlop || StartLaneOffset < -(DeflatedLaneRight + OffLaneEdgeSlop) || StartLaneOffset > (DeflatedLaneLeft + OffLaneEdgeSlop);
219 Записывает в StartLaneOffset значение FMath::Clamp(StartLaneOffset, -DeflatedLaneRight, DeflatedLaneLeft)
221 Если (bStartOffLane)
224   Объявляет — const float StartForwardOffset = FMath::Clamp(Request.AnticipationDistance.Get() + StartLaneForwardOffset, 0.0f, Request.AnticipationDistance.Get());
225   Обновляет StartDistanceAlongPath операцией += с StartForwardOffset * TangentSign
229 Объявляет — const bool bHasEndOfPathPoint = Request.bIsEndOfPathPositionSet;
230 Объявляет — float EndDistanceAlongPath = TargetDistanceAlongLane;
231 Объявляет — FVector EndLanePosition = FVector::ZeroVector;
232 Объявляет — FVector EndLaneTangent = FVector::ZeroVector;
233 Объявляет — bool bEndOffLane = false;
234 Объявляет — float EndLaneOffset = StartLaneOffset;
236 Если (bHasEndOfPathPoint)
239   Вызывает CachedLane.GetPointAndTangentAtDistance(TargetDistanceAlongLane, EndLanePosition, EndLaneTangent)
240   Объявляет — const FVector EndPosition = Request.EndOfPathPosition;
241   Объявляет — const FVector EndDelta = EndPosition - EndLanePosition;
242   Объявляет — const FVector LeftDir = FVector::CrossProduct(EndLaneTangent, FVector::UpVector);
243   Записывает в EndLaneOffset значение FloatCastChecked<float>(FVector::DotProduct(LeftDir, EndDelta), UE::LWC::DefaultFloatPrecision)
244   Объявляет — const float EndLaneForwardOffset = FloatCastChecked<float>(FVector::DotProduct(EndLaneTangent, EndDelta) * TangentSign, UE::LWC::DefaultFloatPrecision);
246   Записывает в bEndOffLane значение EndLaneForwardOffset > OffLaneCapSlop || EndLaneOffset < -(DeflatedLaneRight + OffLaneEdgeSlop) || EndLaneOffset > (DeflatedLaneLeft + OffLaneEdgeSlop)
249   Записывает в EndLaneOffset значение FMath::Clamp(EndLaneOffset, -DeflatedLaneRight, DeflatedLaneLeft)
252   Объявляет — const float EndForwardOffset = FMath::Clamp(Request.AnticipationDistance.Get() - EndLaneForwardOffset, 0.0f, Request.AnticipationDistance.Get());
253   Обновляет EndDistanceAlongPath операцией -= с EndForwardOffset * TangentSign
257 Объявляет — const float HalfwayDistanceAlongLane = FMath::Clamp((StartDistanceAlongPath + EndDistanceAlongPath) * 0.5f, MinDistanceAlongLane, MaxDistanceAlongLane);
259 Если (Request.bMoveReverse)
261   Записывает в StartDistanceAlongPath значение FMath::Clamp(StartDistanceAlongPath, HalfwayDistanceAlongLane, MaxDistanceAlongLane)
262   Записывает в EndDistanceAlongPath значение FMath::Clamp(EndDistanceAlongPath, MinDistanceAlongLane, HalfwayDistanceAlongLane)
264 Иначе
266   Записывает в StartDistanceAlongPath значение FMath::Clamp(StartDistanceAlongPath, MinDistanceAlongLane, HalfwayDistanceAlongLane)
267   Записывает в EndDistanceAlongPath значение FMath::Clamp(EndDistanceAlongPath, HalfwayDistanceAlongLane, MaxDistanceAlongLane)
271 Объявляет — const float MidPathMoveDistance = FMath::Abs(EndDistanceAlongPath - StartDistanceAlongPath);
272 Объявляет — const bool bHasMidPath = MidPathMoveDistance > KINDA_SMALL_NUMBER;
275 Если (!bHasEndOfPathPoint)
278   Объявляет — constexpr float MaxLaneOffsetSlope = 1.0f / 10.0f;
279   Объявляет — const float MaxOffset = MidPathMoveDistance * MaxLaneOffsetSlope;
280   Объявляет — const float LaneOffset = FMath::Clamp(Request.EndOfPathOffset.Get(), -MaxOffset, MaxOffset);
281   Записывает в EndLaneOffset значение FMath::Clamp(EndLaneOffset + LaneOffset, -DeflatedLaneRight, DeflatedLaneLeft)
285 Если (bStartOffLane)
287   Объявляет — FMassZoneGraphPathPoint& StartPoint = Points[NumPoints++];
288   Записывает в StartPoint.DistanceAlongLane значение FMassInt16Real10(CurrentDistanceAlongLane)
289   Записывает в StartPoint.Position значение Request.StartPosition
290   Записывает в StartPoint.Tangent значение FMassSnorm8Vector2D(StartLaneTangent * TangentSign)
291   Записывает в StartPoint.bOffLane значение true
292   Записывает в StartPoint.bIsLaneExtrema значение false
295   Вызывает CachedLane.GetPointAndTangentAtDistance(StartDistanceAlongPath, StartLanePosition, StartLaneTangent)
296   Объявляет — const FVector LeftDir = FVector::CrossProduct(StartLaneTangent, FVector::UpVector);
297   Записывает в StartPosition значение StartLanePosition + LeftDir * StartLaneOffset
300   Объявляет — const FVector DirToClampedPoint = StartPosition - StartPoint.Position;
301   Записывает в StartPoint.Tangent значение FMassSnorm8Vector2D(DirToClampedPoint.GetSafeNormal())
306 Если (!bStartOffLane || bHasMidPath)
309   Объявляет — FMassZoneGraphPathPoint& Point = Points[NumPoints++];
310   Записывает в Point.DistanceAlongLane значение FMassInt16Real10(StartDistanceAlongPath)
311   Записывает в Point.Position значение StartPosition
312   Записывает в Point.Tangent значение FMassSnorm8Vector2D(StartLaneTangent * TangentSign)
313   Записывает в Point.bOffLane значение false
314   Записывает в Point.bIsLaneExtrema значение false
318 Объявляет — const float InvDistanceRange = 1.0f / (EndDistanceAlongPath - StartDistanceAlongPath);
319 Объявляет — float PrevDistanceAlongLane = StartDistanceAlongPath;
321 Объявляет — UE::MassNavigation::ZoneGraphPath::FCachedLaneSegmentIterator SegmentIterator(CachedLane, StartDistanceAlongPath, Request.bMoveReverse);
322 Цикл с условием — while (!SegmentIterator.HasReachedDistance(EndDistanceAlongPath))
325   Объявляет — const int32 CurrentSegmentEndPointIndex = SegmentIterator.CurrentSegment + (SegmentIterator.bMoveReverse ? 0 : 1);
326   Объявляет — const float DistanceAlongLane = CachedLane.LanePointProgressions[CurrentSegmentEndPointIndex].Get();
328   Если (FMath::IsNearlyEqual(PrevDistanceAlongLane, DistanceAlongLane) == false)
330     Если (NumPoints < MaxPoints)
332       Объявляет — const FVector& LanePosition = CachedLane.LanePoints[CurrentSegmentEndPointIndex];
333       Объявляет — const FVector LaneTangent = CachedLane.LaneTangentVectors[CurrentSegmentEndPointIndex].GetVector();
335       Объявляет — const float LaneOffsetT = (DistanceAlongLane - StartDistanceAlongPath) * InvDistanceRange;
336       Объявляет — const float LaneOffset = FMath::Lerp(StartLaneOffset, EndLaneOffset, LaneOffsetT);
337       Объявляет — const FVector LeftDir = FVector::CrossProduct(LaneTangent, FVector::UpVector);
339       Объявляет — FMassZoneGraphPathPoint& Point = Points[NumPoints++];
340       Записывает в Point.DistanceAlongLane значение FMassInt16Real10(DistanceAlongLane)
341       Записывает в Point.Position значение LanePosition + LeftDir * LaneOffset
342       Записывает в Point.Tangent значение FMassSnorm8Vector2D(LaneTangent * TangentSign)
343       Записывает в Point.bOffLane значение false
344       Записывает в Point.bIsLaneExtrema значение false
346       Записывает в PrevDistanceAlongLane значение DistanceAlongLane
348     Иначе
350       Записывает в bPartialResult значение true
351       Выходит из ближайшего цикла или switch — break;
355   Вызывает SegmentIterator.Next()
360 Если (!bHasEndOfPathPoint || bHasMidPath)
362   Если (NumPoints < MaxPoints)
365     Объявляет — FVector LanePosition;
366     Объявляет — FVector LaneTangent;
367     Вызывает CachedLane.InterpolatePointAndTangentOnSegment(SegmentIterator.CurrentSegment, EndDistanceAlongPath, LanePosition, LaneTangent)
369     Объявляет — const float LaneOffset = EndLaneOffset;
370     Объявляет — const FVector LeftDir = FVector::CrossProduct(LaneTangent, FVector::UpVector);
372     Объявляет — FMassZoneGraphPathPoint& Point = Points[NumPoints++];
373     Записывает в Point.DistanceAlongLane значение FMassInt16Real10(EndDistanceAlongPath)
374     Записывает в Point.Position значение LanePosition + LeftDir * LaneOffset
375     Записывает в Point.Tangent значение FMassSnorm8Vector2D(LaneTangent * TangentSign)
376     Записывает в Point.bOffLane значение false
377     Записывает в Point.bIsLaneExtrema значение !Request.bIsEndOfPathPositionSet && CachedLane.IsDistanceAtLaneExtrema(EndDistanceAlongPath)
379   Иначе
381     Записывает в bPartialResult значение true
385 Вызывает checkf(NumPoints >= 1, TEXT("Path should have at least 1 point at this stage but has none."))
388 Если (bHasEndOfPathPoint)
390   Если (NumPoints < MaxPoints)
392     Объявляет — const FVector EndPosition = Request.EndOfPathPosition;
395     Объявляет — const FVector EndDirection = (Request.bIsEndOfPathDirectionSet) ? Request.EndOfPathDirection.Get() : (EndPosition - Points[NumPoints-1].Position).GetSafeNormal();
399     Объявляет — FMassZoneGraphPathPoint& Point = Points[NumPoints++];
400     Записывает в Point.DistanceAlongLane значение FMassInt16Real10(TargetDistanceAlongLane)
401     Записывает в Point.Position значение EndPosition
402     Записывает в Point.Tangent значение FMassSnorm8Vector2D(EndDirection)
403     Записывает в Point.bOffLane значение bEndOffLane
404     Записывает в Point.bIsLaneExtrema значение false
406   Иначе
408     Записывает в bPartialResult значение true
412 Вызывает checkf(NumPoints >= 2, TEXT("Path should have at least 2 points at this stage, has %d."), NumPoints)
415 Объявляет — float PathDistance = 0.0f;
416 Вызывает Points[0].Distance.Set(PathDistance)
417 Цикл — for (uint8 PointIndex = 1; PointIndex < NumPoints; PointIndex++)
419   Объявляет — FMassZoneGraphPathPoint& PrevPoint = Points[PointIndex - 1];
420   Объявляет — FMassZoneGraphPathPoint& Point = Points[PointIndex];
421   Объявляет — const FVector PrevPosition = PrevPoint.Position;
422   Объявляет — const FVector Position = Point.Position;
423   Объявляет — const float DeltaDistance = FloatCastChecked<float>(FVector::Dist(PrevPosition, Position), UE::LWC::DefaultFloatPrecision);
424   Обновляет PathDistance операцией += с DeltaDistance
425   Вызывает Point.Distance.Set(PathDistance)
429 Если (!bPartialResult && Request.NextLaneHandle.IsValid())
431   Объявляет — const FMassZoneGraphPathPoint& LastPoint = Points[NumPoints - 1];
433   Если (Request.NextExitLinkType == EZoneLaneLinkType::Adjacent || LastPoint.bIsLaneExtrema)
435     Записывает в NextLaneHandle значение Request.NextLaneHandle
436     Записывает в NextExitLinkType значение Request.NextExitLinkType
440 Возвращает true
```

<a id="sym-29641"></a>

## FMassZoneGraphShortPathFragment::RequestStand

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Private/MassZoneGraphNavigationFragments.cpp, строка 443 · function

```
bool FMassZoneGraphShortPathFragment::RequestStand(const FMassZoneGraphCachedLaneFragment & CachedLane,const float CurrentDistanceAlongLane,const FVector & CurrentPosition)
```

AST · строки 443–490

```
445 Вызывает Reset()
447 Если (CachedLane.NumPoints < 2)
449   Возвращает false
452 Объявляет — static constexpr float Epsilon = 0.1f;
453 Вызывает check(CurrentDistanceAlongLane >= -Epsilon && CurrentDistanceAlongLane <= (CachedLane.LaneLength + Epsilon))
456 Объявляет — FVector CurrentLanePosition;
457 Объявляет — FVector CurrentLaneTangent;
458 Вызывает CachedLane.GetPointAndTangentAtDistance(CurrentDistanceAlongLane, CurrentLanePosition, CurrentLaneTangent)
461 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
462   Записывает в DebugLaneHandle значение CachedLane.LaneHandle
464 Записывает в bMoveReverse значение false
465 Записывает в EndOfPathIntent значение EMassMovementAction::Stand
466 Записывает в bPartialResult значение false
469 Объявляет — const FVector StartMoveOffset = CurrentPosition - CurrentLanePosition;
471 Объявляет — FMassZoneGraphPathPoint& StartPoint = Points[NumPoints];
472 Записывает в StartPoint.DistanceAlongLane значение FMassInt16Real10(CurrentDistanceAlongLane)
473 Записывает в StartPoint.Position значение CurrentPosition
474 Записывает в StartPoint.Tangent значение FMassSnorm8Vector2D(CurrentLaneTangent)
475 Записывает в StartPoint.bOffLane значение false
476 Записывает в StartPoint.bIsLaneExtrema значение false
477 Записывает в StartPoint.Distance значение FMassInt16Real(0.0f)
478 Операция — NumPoints++
480 Объявляет — FMassZoneGraphPathPoint& EndPoint = Points[NumPoints];
481 Записывает в EndPoint.DistanceAlongLane значение FMassInt16Real10(CurrentDistanceAlongLane)
482 Записывает в EndPoint.Position значение CurrentPosition
483 Записывает в EndPoint.Tangent значение FMassSnorm8Vector2D(CurrentLaneTangent)
484 Записывает в EndPoint.bOffLane значение false
485 Записывает в EndPoint.bIsLaneExtrema значение false
486 Записывает в EndPoint.Distance значение FMassInt16Real(0.0f)
487 Операция — NumPoints++
489 Возвращает true
```

<a id="sym-29642"></a>

## FMassZoneGraphNavigationModule::StartupModule

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Private/MassZoneGraphNavigationModule.cpp, строка 10 · prototype

```
void FMassZoneGraphNavigationModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-29643"></a>

## FMassZoneGraphNavigationModule::ShutdownModule

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Private/MassZoneGraphNavigationModule.cpp, строка 11 · prototype

```
void FMassZoneGraphNavigationModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0030.md#sym-29645)

<a id="sym-29644"></a>

## IMPLEMENT_MODULE

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Private/MassZoneGraphNavigationModule.cpp, строка 14 · function

```
IMPLEMENT_MODULE(FMassZoneGraphNavigationModule,MassZoneGraphNavigation)
```

Границы Ctags · строки 14–20

```
18 Пустое тело функции.
```

<a id="sym-29645"></a>

## FMassZoneGraphNavigationModule::ShutdownModule

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Private/MassZoneGraphNavigationModule.cpp, строка 23 · function

```
void FMassZoneGraphNavigationModule::ShutdownModule()
```

AST · строки 23–27

```
24 Пустое тело функции.
```

<a id="sym-29646"></a>

## UMassZoneGraphLocationInitializer::UMassZoneGraphLocationInitializer

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Private/MassZoneGraphNavigationProcessors.cpp, строка 29 · function

```
UMassZoneGraphLocationInitializer::UMassZoneGraphLocationInitializer()
```

AST · строки 29–35

```
30 Инициализирует — : EntityQuery(*this)
32 Вызывает ObservedTypes.Add(FMassZoneGraphLaneLocationFragment::StaticStruct())
33 Записывает в ObservedOperations значение EMassObservedOperationFlags::Add
34 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
```

<a id="sym-29647"></a>

## UMassZoneGraphLocationInitializer::ConfigureQueries

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Private/MassZoneGraphNavigationProcessors.cpp, строка 37 · function

```
void UMassZoneGraphLocationInitializer::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 37–44

```
39 Вызывает EntityQuery.AddRequirement<FMassZoneGraphLaneLocationFragment>(EMassFragmentAccess::ReadWrite)
40 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
41 Вызывает EntityQuery.AddRequirement<FMassMoveTargetFragment>(EMassFragmentAccess::ReadWrite)
42 Вызывает EntityQuery.AddConstSharedRequirement<FMassZoneGraphNavigationParameters>(EMassFragmentPresence::All)
43 Вызывает EntityQuery.AddSubsystemRequirement<UZoneGraphSubsystem>(EMassFragmentAccess::ReadOnly)
```

<a id="sym-29648"></a>

## UMassZoneGraphLocationInitializer::Execute

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Private/MassZoneGraphNavigationProcessors.cpp, строка 46 · function

```
void UMassZoneGraphLocationInitializer::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 46–97

```
48 Вызывает EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { const UZoneGraphSubsystem& ZoneGraphSubsystem = Context.GetSubsystemChecked<UZoneGraphSubsystem>(); const TArrayView<FMassZoneGraphLaneLocationFragment> LaneLocationList = Context.GetMutableFragmentView<FMassZoneGraphLaneLocationFragment>(); const TArrayView<FMassMoveTargetFragment> MoveTargetList = Context.GetMutableFragmentView<FMassMoveTargetFragment>(); const TConstArrayView<FTransformFragment> TransformList = Context.GetFragmentView<FTransformFragment>(); const FMassZoneGraphNavigationParameters& NavigationParams = Context.GetConstSharedFragment<FMassZoneGraphNavigationParameters>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { const FTransformFragment& Transform = TransformList[EntityIt]; const FVector& AgentLocation = Transform.GetTransform().GetLocation(); FMassMoveTargetFragment& MoveTarget = MoveTargetList[EntityIt]; FMassZoneGraphLaneLocationFragment& LaneLocation = LaneLocationList[EntityIt]; const FVector QuerySize(NavigationParams.QueryRadius); const FBox QueryBounds(AgentLocation - QuerySize, AgentLocation + QuerySize); FZoneGraphLaneLocation NearestLane; float NearestLaneDistSqr = 0; if (ZoneGraphSubsystem.FindNearestLane(QueryBounds, NavigationParams.LaneFilter, NearestLane, NearestLaneDistSqr)) { const FZoneGraphStorage* ZoneGraphStorage = ZoneGraphSubsystem.GetZoneGraphStorage(NearestLane.LaneHandle.DataHandle); check(ZoneGraphStorage); // Assume valid storage since we just got result. LaneLocation.LaneHandle = NearestLane.LaneHandle; LaneLocation.DistanceAlongLane = NearestLane.DistanceAlongLane; UE::ZoneGraph::Query::GetLaneLength(*ZoneGraphStorage, LaneLocation.LaneHandle, LaneLocation.LaneLength); MoveTarget.Center = AgentLocation; MoveTarget.Forward = NearestLane.Tangent; } else { LaneLocation.LaneHandle.Reset(); LaneLocation.DistanceAlongLane = 0.0f; LaneLocation.LaneLength = 0.0f; MoveTarget.Center = AgentLocation; MoveTarget.Forward = FVector::ForwardVector; } MoveTarget.DistanceToGoal = 0.0f; MoveTarget.EntityDistanceToGoal = FMassMoveTargetFragment::UnsetDistance; MoveTarget.SlackRadius = 0.0f; } })
```

<a id="sym-29649"></a>

## UMassZoneGraphLocationInitializer::Execute::__anon55f0ae9d0102

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Private/MassZoneGraphNavigationProcessors.cpp, строка 49 · function

```
UMassZoneGraphLocationInitializer::Execute::__anon55f0ae9d0102(FMassExecutionContext& Context)
```

Лямбда AST · строки 49–96

```
48 Захват лямбды — [this]
50 Объявляет — const UZoneGraphSubsystem& ZoneGraphSubsystem = Context.GetSubsystemChecked<UZoneGraphSubsystem>();
52 Объявляет — const TArrayView<FMassZoneGraphLaneLocationFragment> LaneLocationList = Context.GetMutableFragmentView<FMassZoneGraphLaneLocationFragment>();
53 Объявляет — const TArrayView<FMassMoveTargetFragment> MoveTargetList = Context.GetMutableFragmentView<FMassMoveTargetFragment>();
54 Объявляет — const TConstArrayView<FTransformFragment> TransformList = Context.GetFragmentView<FTransformFragment>();
55 Объявляет — const FMassZoneGraphNavigationParameters& NavigationParams = Context.GetConstSharedFragment<FMassZoneGraphNavigationParameters>();
57 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
59   Объявляет — const FTransformFragment& Transform = TransformList[EntityIt];
60   Объявляет — const FVector& AgentLocation = Transform.GetTransform().GetLocation();
61   Объявляет — FMassMoveTargetFragment& MoveTarget = MoveTargetList[EntityIt];
62   Объявляет — FMassZoneGraphLaneLocationFragment& LaneLocation = LaneLocationList[EntityIt];
64   Объявляет — const FVector QuerySize(NavigationParams.QueryRadius);
65   Объявляет — const FBox QueryBounds(AgentLocation - QuerySize, AgentLocation + QuerySize);
67   Объявляет — FZoneGraphLaneLocation NearestLane;
68   Объявляет — float NearestLaneDistSqr = 0;
70   Если (ZoneGraphSubsystem.FindNearestLane(QueryBounds, NavigationParams.LaneFilter, NearestLane, NearestLaneDistSqr))
72     Объявляет — const FZoneGraphStorage* ZoneGraphStorage = ZoneGraphSubsystem.GetZoneGraphStorage(NearestLane.LaneHandle.DataHandle);
73     Вызывает check(ZoneGraphStorage)
75     Записывает в LaneLocation.LaneHandle значение NearestLane.LaneHandle
76     Записывает в LaneLocation.DistanceAlongLane значение NearestLane.DistanceAlongLane
77     Вызывает UE::ZoneGraph::Query::GetLaneLength(*ZoneGraphStorage, LaneLocation.LaneHandle, LaneLocation.LaneLength)
79     Записывает в MoveTarget.Center значение AgentLocation
80     Записывает в MoveTarget.Forward значение NearestLane.Tangent
82   Иначе
84     Вызывает LaneLocation.LaneHandle.Reset()
85     Записывает в LaneLocation.DistanceAlongLane значение 0.0f
86     Записывает в LaneLocation.LaneLength значение 0.0f
88     Записывает в MoveTarget.Center значение AgentLocation
89     Записывает в MoveTarget.Forward значение FVector::ForwardVector
92   Записывает в MoveTarget.DistanceToGoal значение 0.0f
93   Записывает в MoveTarget.EntityDistanceToGoal значение FMassMoveTargetFragment::UnsetDistance
94   Записывает в MoveTarget.SlackRadius значение 0.0f
```

<a id="sym-29650"></a>

## UMassZoneGraphPathFollowProcessor::UMassZoneGraphPathFollowProcessor

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Private/MassZoneGraphNavigationProcessors.cpp, строка 103 · function

```
UMassZoneGraphPathFollowProcessor::UMassZoneGraphPathFollowProcessor()
```

AST · строки 103–109

```
104 Инициализирует — : EntityQuery_Conditional(*this)
106 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
107 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::Tasks
108 Вызывает ExecutionOrder.ExecuteBefore.Add(UE::Mass::ProcessorGroupNames::Avoidance)
```

<a id="sym-29651"></a>

## UMassZoneGraphPathFollowProcessor::ConfigureQueries

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Private/MassZoneGraphNavigationProcessors.cpp, строка 111 · function

```
void UMassZoneGraphPathFollowProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 111–129

```
113 Вызывает ProcessorRequirements.AddSubsystemRequirement<UMassSignalSubsystem>(EMassFragmentAccess::ReadWrite)
115 Вызывает EntityQuery_Conditional.AddRequirement<FMassZoneGraphShortPathFragment>(EMassFragmentAccess::ReadWrite)
116 Вызывает EntityQuery_Conditional.AddRequirement<FMassZoneGraphLaneLocationFragment>(EMassFragmentAccess::ReadWrite)
117 Вызывает EntityQuery_Conditional.AddRequirement<FMassMoveTargetFragment>(EMassFragmentAccess::ReadWrite)
118 Вызывает EntityQuery_Conditional.AddRequirement<FMassSimulationLODFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
119 Вызывает EntityQuery_Conditional.AddRequirement<FMassSimulationVariableTickFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
121 Вызывает EntityQuery_Conditional.AddChunkRequirement<FMassSimulationVariableTickChunkFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
122 Вызывает EntityQuery_Conditional.SetChunkFilter(&FMassSimulationVariableTickChunkFragment::ShouldTickChunkThisFrame)
124 Вызывает EntityQuery_Conditional.AddSubsystemRequirement<UZoneGraphSubsystem>(EMassFragmentAccess::ReadOnly)
126 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
127   Вызывает EntityQuery_Conditional.DebugEnableEntityOwnerLogging()
```

<a id="sym-29652"></a>

## UMassZoneGraphPathFollowProcessor::Execute

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Private/MassZoneGraphNavigationProcessors.cpp, строка 131 · function

```
void UMassZoneGraphPathFollowProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 131–401

```
133 Объявляет — UMassSignalSubsystem* SignalSubsystem = Context.GetMutableSubsystem<UMassSignalSubsystem>();
134 Если (!SignalSubsystem)
136   Завершает вызов без значения
139 Объявляет — UWorld* DebugDrawWorld = UE::Mass::Debug::GetDebugDrawWorld(Context);
141 Объявляет — TArray<FMassEntityHandle> EntitiesToSignalPathDone;
142 Объявляет — TArray<FMassEntityHandle> EntitiesToSignalLaneChanged;
144 Вызывает EntityQuery_Conditional.ForEachEntityChunk(Context, [FallbackLogOwner = this, &EntitiesToSignalPathDone, &EntitiesToSignalLaneChanged, DebugDrawWorld](FMassExecutionContext& Context) { const UZoneGraphSubsystem& ZoneGraphSubsystem = Context.GetSubsystemChecked<UZoneGraphSubsystem>(); const TArrayView<FMassZoneGraphShortPathFragment> ShortPathList = Context.GetMutableFragmentView<FMassZoneGraphShortPathFragment>(); const TArrayView<FMassZoneGraphLaneLocationFragment> LaneLocationList = Context.GetMutableFragmentView<FMassZoneGraphLaneLocationFragment>(); const TArrayView<FMassMoveTargetFragment> MoveTargetList = Context.GetMutableFragmentView<FMassMoveTargetFragment>(); const TConstArrayView<FMassSimulationLODFragment> SimLODList = Context.GetFragmentView<FMassSimulationLODFragment>(); const bool bHasLOD = (SimLODList.Num() > 0); const TConstArrayView<FMassSimulationVariableTickFragment> SimVariableTickList = Context.GetFragmentView<FMassSimulationVariableTickFragment>(); const bool bHasVariableTick = (SimVariableTickList.Num() > 0); const float WorldDeltaTime = Context.GetDeltaTimeSeconds(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { FMassZoneGraphShortPathFragment& ShortPath = ShortPathList[EntityIt]; FMassZoneGraphLaneLocationFragment& LaneLocation = LaneLocationList[EntityIt]; FMassMoveTargetFragment& MoveTarget = MoveTargetList[EntityIt]; const FMassEntityHandle Entity = Context.GetEntity(EntityIt); const float DeltaTime = bHasVariableTick ? SimVariableTickList[EntityIt].DeltaTime : WorldDeltaTime; bool bDisplayDebug = false; const UObject* LogOwner = nullptr; #if WITH_MASSGAMEPLAY_DEBUG // this will result in bDisplayDebug == false and disabling of all the vlogs below const UE::MassNavigation::Debug::FDebugContext NavigationDebugContext(Context, FallbackLogOwner, LogMassNavigation, DebugDrawWorld, Entity, EntityIt); bDisplayDebug = NavigationDebugContext.ShouldLogEntity(); LogOwner = NavigationDebugContext.GetLogOwner(); if (bDisplayDebug) { UE_VLOG(LogOwner, LogMassNavigation, Log, TEXT("Entity [%s] Updating path following"), *Entity.DebugGetDescription()); } #endif // WITH_MASSGAMEPLAY_DEBUG // Must have at least two points to interpolate. if (MoveTarget.GetCurrentAction() == EMassMovementAction::Move && ShortPath.NumPoints >= 2) { const bool bWasDone = ShortPath.IsDone(); // Note: this should be in sync with the logic in apply velocity. const bool bHasSteering = (bHasLOD == false) || (SimLODList[EntityIt].LOD != EMassLOD::Off); if (!bHasSteering || !MoveTarget.bSteeringFallingBehind) { // Update progress ShortPath.ProgressDistance += MoveTarget.DesiredSpeed.Get() * DeltaTime; } // @todo MassMovement: Ideally we would carry over any left over distance to the next path, especially when dealing with larger timesteps. // @todo MassMovement: Feedback current movement progress back to ShortPath.DesiredSpeed. if (!bWasDone) { const uint8 LastPointIndex = ShortPath.NumPoints - 1; #if WITH_MASSGAMEPLAY_DEBUG ensureMsgf(LaneLocation.LaneHandle == ShortPath.DebugLaneHandle, TEXT("Short path lane should match current lane location.")); #endif // WITH_MASSGAMEPLAY_DEBUG if (ShortPath.ProgressDistance <= 0.0f) { // Requested time before the start of the path LaneLocation.DistanceAlongLane = ShortPath.Points[0].DistanceAlongLane.Get(); MoveTarget.Center = ShortPath.Points[0].Position; MoveTarget.Forward = ShortPath.Points[0].Tangent.GetVector(); MoveTarget.DistanceToGoal = ShortPath.Points[LastPointIndex].Distance.Get(); MoveTarget.bOffBoundaries = ShortPath.Points[0].bOffLane; UE_CVLOG(bDisplayDebug, LogOwner, LogMassNavigation, Verbose, TEXT("Entity [%s] before start of lane %s at distance %.1f. Distance to goal: %.1f. Off Boundaries: %s"), *Entity.DebugGetDescription(), *LaneLocation.LaneHandle.ToString(), LaneLocation.DistanceAlongLane, MoveTarget.DistanceToGoal, *LexToString((bool)MoveTarget.bOffBoundaries)); } else if (ShortPath.ProgressDistance <= ShortPath.Points[LastPointIndex].Distance.Get()) { // Requested time along the path, interpolate. uint8 PointIndex = 0; while (PointIndex < (ShortPath.NumPoints - 2)) { const FMassZoneGraphPathPoint& NextPoint = ShortPath.Points[PointIndex + 1]; if (ShortPath.ProgressDistance <= NextPoint.Distance.Get()) { break; } PointIndex++; } const FMassZoneGraphPathPoint& CurrPoint = ShortPath.Points[PointIndex]; const FMassZoneGraphPathPoint& NextPoint = ShortPath.Points[PointIndex + 1]; const float T = (ShortPath.ProgressDistance - CurrPoint.Distance.Get()) / (NextPoint.Distance.Get() - CurrPoint.Distance.Get()); LaneLocation.DistanceAlongLane = FMath::Min(FMath::Lerp(CurrPoint.DistanceAlongLane.Get(), NextPoint.DistanceAlongLane.Get(), T), LaneLocation.LaneLength); MoveTarget.Center = FMath::Lerp(CurrPoint.Position, NextPoint.Position, T); MoveTarget.Forward = FMath::Lerp(CurrPoint.Tangent.GetVector(), NextPoint.Tangent.GetVector(), T).GetSafeNormal(); MoveTarget.DistanceToGoal = ShortPath.Points[LastPointIndex].Distance.Get() - FMath::Lerp(CurrPoint.Distance.Get(), NextPoint.Distance.Get(), T); MoveTarget.bOffBoundaries = CurrPoint.bOffLane || NextPoint.bOffLane; UE_CVLOG(bDisplayDebug, LogOwner, LogMassNavigation, Verbose, TEXT("Entity [%s] along lane %s at distance %.1f. Distance to goal: %.1f. Off Boundaries: %s"), *Entity.DebugGetDescription(), *LaneLocation.LaneHandle.ToString(), LaneLocation.DistanceAlongLane, MoveTarget.DistanceToGoal, *LexToString((bool)MoveTarget.bOffBoundaries)); } else { // Requested time after the end of the path, clamp to lane length in case quantization overshoots. LaneLocation.DistanceAlongLane = FMath::Min(ShortPath.Points[LastPointIndex].DistanceAlongLane.Get(), LaneLocation.LaneLength); MoveTarget.Center = ShortPath.Points[LastPointIndex].Position; MoveTarget.Forward = ShortPath.Points[LastPointIndex].Tangent.GetVector(); MoveTarget.DistanceToGoal = 0.0f; MoveTarget.bOffBoundaries = ShortPath.Points[LastPointIndex].bOffLane; UE_CVLOG(bDisplayDebug, LogOwner, LogMassNavigation, Log, TEXT("Entity [%s] Finished path follow on lane %s at distance %f. Off Boundaries: %s"), *Entity.DebugGetDescription(), *LaneLocation.LaneHandle.ToString(), LaneLocation.DistanceAlongLane, *LexToString((bool)MoveTarget.bOffBoundaries)); if (bDisplayDebug) { UE_VLOG(LogOwner, LogMassNavigation, Log, TEXT("Entity [%s] End of path."), *Entity.DebugGetDescription()); } // Check to see if need advance to next lane. if (ShortPath.NextLaneHandle.IsValid()) { const FZoneGraphStorage* ZoneGraphStorage = ZoneGraphSubsystem.GetZoneGraphStorage(LaneLocation.LaneHandle.DataHandle); if (ZoneGraphStorage != nullptr) { if (ShortPath.NextExitLinkType == EZoneLaneLinkType::Outgoing) { float NewLaneLength = 0.f; UE::ZoneGraph::Query::GetLaneLength(*ZoneGraphStorage, ShortPath.NextLaneHandle, NewLaneLength); UE_CVLOG(bDisplayDebug, LogOwner, LogMassNavigation, Log, TEXT("Entity [%s] Switching to OUTGOING lane %s -> %s, new distance %f."), *Entity.DebugGetDescription(), *LaneLocation.LaneHandle.ToString(), *ShortPath.NextLaneHandle.ToString(), 0.f); // update lane location LaneLocation.LaneHandle = ShortPath.NextLaneHandle; LaneLocation.LaneLength = NewLaneLength; LaneLocation.DistanceAlongLane = 0.0f; } else if (ShortPath.NextExitLinkType == EZoneLaneLinkType::Incoming) { float NewLaneLength = 0.f; UE::ZoneGraph::Query::GetLaneLength(*ZoneGraphStorage, ShortPath.NextLaneHandle, NewLaneLength); UE_CVLOG(bDisplayDebug, LogOwner, LogMassNavigation, Log, TEXT("Entity [%s] Switching to INCOMING lane %s -> %s, new distance %f."), *Entity.DebugGetDescription(), *LaneLocation.LaneHandle.ToString(), *ShortPath.NextLaneHandle.ToString(), NewLaneLength); // update lane location LaneLocation.LaneHandle = ShortPath.NextLaneHandle; LaneLocation.LaneLength = NewLaneLength; LaneLocation.DistanceAlongLane = NewLaneLength; } else if (ShortPath.NextExitLinkType == EZoneLaneLinkType::Adjacent) { FZoneGraphLaneLocation NewLocation; float DistanceSqr; if (UE::ZoneGraph::Query::FindNearestLocationOnLane(*ZoneGraphStorage, ShortPath.NextLaneHandle, MoveTarget.Center, std::numeric_limits<float>::infinity(), NewLocation, DistanceSqr)) { float NewLaneLength = 0.f; UE::ZoneGraph::Query::GetLaneLength(*ZoneGraphStorage, ShortPath.NextLaneHandle, NewLaneLength); UE_CVLOG(bDisplayDebug, LogOwner, LogMassNavigation, Log, TEXT("Entity [%s] Switching to ADJACENT lane %s -> %s, new distance %f."), *Entity.DebugGetDescription(), *LaneLocation.LaneHandle.ToString(), *ShortPath.NextLaneHandle.ToString(), NewLocation.DistanceAlongLane); // update lane location LaneLocation.LaneHandle = ShortPath.NextLaneHandle; LaneLocation.LaneLength = NewLaneLength; LaneLocation.DistanceAlongLane = NewLocation.DistanceAlongLane; MoveTarget.Forward = NewLocation.Tangent; } else { UE_CVLOG(bDisplayDebug, LogOwner, LogMassNavigation, Error, TEXT("Entity [%s] Failed to switch to ADJACENT lane %s -> %s."), *Entity.DebugGetDescription(), *LaneLocation.LaneHandle.ToString(), *ShortPath.NextLaneHandle.ToString()); } } else { ensureMsgf(false, TEXT("Unhandle NextExitLinkType type %s"), *UEnum::GetValueAsString(ShortPath.NextExitLinkType)); } // Signal lane changed. EntitiesToSignalLaneChanged.Add(Entity); } else { UE_CVLOG(bDisplayDebug, LogOwner, LogMassNavigation, Error, TEXT("Entity [%s] Could not find ZoneGraph storage for lane %s."), *Entity.DebugGetDescription(), *LaneLocation.LaneHandle.ToString()); } } else { UE_CVLOG(bDisplayDebug, LogOwner, LogMassNavigation, Log, TEXT("Entity [%s] Next lane not defined."), *Entity.DebugGetDescription()); } ShortPath.bDone = true; } } const bool bIsDone = ShortPath.IsDone(); // Signal path done. if (!bWasDone && bIsDone) { EntitiesToSignalPathDone.Add(Entity); } #if WITH_MASSGAMEPLAY_DEBUG if (bDisplayDebug) { const FColor EntityColor = UE::Mass::Debug::GetEntityDebugColor(Entity); const FVector ZOffset(0,0,25); const FColor LightEntityColor = UE::MassNavigation::Debug::MixColors(EntityColor, FColor::White); for (uint8 PointIndex = 0; PointIndex < ShortPath.NumPoints - 1; PointIndex++) { const FMassZoneGraphPathPoint& CurrPoint = ShortPath.Points[PointIndex]; const FMassZoneGraphPathPoint& NextPoint = ShortPath.Points[PointIndex + 1]; // Path UE_VLOG_SEGMENT_THICK(LogOwner, LogMassNavigation, Display, CurrPoint.Position + ZOffset, NextPoint.Position + ZOffset, EntityColor, /*Thickness*/3, TEXT("")); } for (uint8 PointIndex = 0; PointIndex < ShortPath.NumPoints; PointIndex++) { const FMassZoneGraphPathPoint& CurrPoint = ShortPath.Points[PointIndex]; const FVector CurrBase = CurrPoint.Position + ZOffset; // Lane tangents UE_VLOG_SEGMENT_THICK(LogOwner, LogMassNavigation, Display, CurrBase, CurrBase + CurrPoint.Tangent.GetVector() * 100.0f, LightEntityColor, /*Thickness*/1, TEXT("")); } if (ShortPath.NumPoints > 0 && ShortPath.NextLaneHandle.IsValid()) { const FMassZoneGraphPathPoint& LastPoint = ShortPath.Points[ShortPath.NumPoints - 1]; const FVector CurrBase = LastPoint.Position + ZOffset; UE_VLOG_SEGMENT_THICK(LogOwner, LogMassNavigation, Display, CurrBase, CurrBase + FVector(0,0,100), FColor::Red, /*Thickness*/3, TEXT("Next: %s"), *ShortPath.NextLaneHandle.ToString()); } } #endif // WITH_MASSGAMEPLAY_DEBUG } } })
393 Если (EntitiesToSignalPathDone.Num())
395   Вызывает SignalSubsystem->SignalEntities(UE::Mass::Signals::FollowPointPathDone, EntitiesToSignalPathDone)
397 Если (EntitiesToSignalLaneChanged.Num())
399   Вызывает SignalSubsystem->SignalEntities(UE::Mass::Signals::CurrentLaneChanged, EntitiesToSignalLaneChanged)
```

<a id="sym-29653"></a>

## UMassZoneGraphPathFollowProcessor::Execute::__anon55f0ae9d0202

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Private/MassZoneGraphNavigationProcessors.cpp, строка 145 · function

```
UMassZoneGraphPathFollowProcessor::Execute::__anon55f0ae9d0202(FMassExecutionContext& Context)
```

Лямбда AST · строки 145–391

```
144 Захват лямбды — [FallbackLogOwner = this, &EntitiesToSignalPathDone, &EntitiesToSignalLaneChanged, DebugDrawWorld]
146 Объявляет — const UZoneGraphSubsystem& ZoneGraphSubsystem = Context.GetSubsystemChecked<UZoneGraphSubsystem>();
148 Объявляет — const TArrayView<FMassZoneGraphShortPathFragment> ShortPathList = Context.GetMutableFragmentView<FMassZoneGraphShortPathFragment>();
149 Объявляет — const TArrayView<FMassZoneGraphLaneLocationFragment> LaneLocationList = Context.GetMutableFragmentView<FMassZoneGraphLaneLocationFragment>();
150 Объявляет — const TArrayView<FMassMoveTargetFragment> MoveTargetList = Context.GetMutableFragmentView<FMassMoveTargetFragment>();
151 Объявляет — const TConstArrayView<FMassSimulationLODFragment> SimLODList = Context.GetFragmentView<FMassSimulationLODFragment>();
152 Объявляет — const bool bHasLOD = (SimLODList.Num() > 0);
153 Объявляет — const TConstArrayView<FMassSimulationVariableTickFragment> SimVariableTickList = Context.GetFragmentView<FMassSimulationVariableTickFragment>();
154 Объявляет — const bool bHasVariableTick = (SimVariableTickList.Num() > 0);
155 Объявляет — const float WorldDeltaTime = Context.GetDeltaTimeSeconds();
157 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
159   Объявляет — FMassZoneGraphShortPathFragment& ShortPath = ShortPathList[EntityIt];
160   Объявляет — FMassZoneGraphLaneLocationFragment& LaneLocation = LaneLocationList[EntityIt];
161   Объявляет — FMassMoveTargetFragment& MoveTarget = MoveTargetList[EntityIt];
162   Объявляет — const FMassEntityHandle Entity = Context.GetEntity(EntityIt);
163   Объявляет — const float DeltaTime = bHasVariableTick ? SimVariableTickList[EntityIt].DeltaTime : WorldDeltaTime;
165   Объявляет — bool bDisplayDebug = false;
166   Объявляет — const UObject* LogOwner = nullptr;
167   Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG // this will result in bDisplayDebug == false and disabling of all the vlogs below
168     Объявляет — const UE::MassNavigation::Debug::FDebugContext NavigationDebugContext(Context, FallbackLogOwner, LogMassNavigation, DebugDrawWorld, Entity, EntityIt);
169     Записывает в bDisplayDebug значение NavigationDebugContext.ShouldLogEntity()
170     Записывает в LogOwner значение NavigationDebugContext.GetLogOwner()
171     Если (bDisplayDebug)
173       Вызывает UE_VLOG(LogOwner, LogMassNavigation, Log, TEXT("Entity [%s] Updating path following"), *Entity.DebugGetDescription())
178   Если (MoveTarget.GetCurrentAction() == EMassMovementAction::Move && ShortPath.NumPoints >= 2)
180     Объявляет — const bool bWasDone = ShortPath.IsDone();
183     Объявляет — const bool bHasSteering = (bHasLOD == false) || (SimLODList[EntityIt].LOD != EMassLOD::Off);
185     Если (!bHasSteering || !MoveTarget.bSteeringFallingBehind)
188       Обновляет ShortPath.ProgressDistance операцией += с MoveTarget.DesiredSpeed.Get() * DeltaTime
194     Если (!bWasDone)
196       Объявляет — const uint8 LastPointIndex = ShortPath.NumPoints - 1;
197       Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
198         Вызывает ensureMsgf(LaneLocation.LaneHandle == ShortPath.DebugLaneHandle, TEXT("Short path lane should match current lane location."))
201       Если (ShortPath.ProgressDistance <= 0.0f)
204         Записывает в LaneLocation.DistanceAlongLane значение ShortPath.Points[0].DistanceAlongLane.Get()
206         Записывает в MoveTarget.Center значение ShortPath.Points[0].Position
207         Записывает в MoveTarget.Forward значение ShortPath.Points[0].Tangent.GetVector()
208         Записывает в MoveTarget.DistanceToGoal значение ShortPath.Points[LastPointIndex].Distance.Get()
209         Записывает в MoveTarget.bOffBoundaries значение ShortPath.Points[0].bOffLane
211         Вызывает UE_CVLOG(bDisplayDebug, LogOwner, LogMassNavigation, Verbose, TEXT("Entity [%s] before start of lane %s at distance %.1f. Distance to goal: %.1f. Off Boundaries: %s"), *Entity.DebugGetDescription(), *LaneLocation.LaneHandle.ToString(), LaneLocation.DistanceAlongLane, MoveTarget.DistanceToGoal, *LexToString((bool)MoveTarget.bOffBoundaries))
218       Иначе
218         Если (ShortPath.ProgressDistance <= ShortPath.Points[LastPointIndex].Distance.Get())
221           Объявляет — uint8 PointIndex = 0;
222           Цикл с условием — while (PointIndex < (ShortPath.NumPoints - 2))
224             Объявляет — const FMassZoneGraphPathPoint& NextPoint = ShortPath.Points[PointIndex + 1];
225             Если (ShortPath.ProgressDistance <= NextPoint.Distance.Get())
227               Выходит из ближайшего цикла или switch — break;
229             Операция — PointIndex++
232           Объявляет — const FMassZoneGraphPathPoint& CurrPoint = ShortPath.Points[PointIndex];
233           Объявляет — const FMassZoneGraphPathPoint& NextPoint = ShortPath.Points[PointIndex + 1];
234           Объявляет — const float T = (ShortPath.ProgressDistance - CurrPoint.Distance.Get()) / (NextPoint.Distance.Get() - CurrPoint.Distance.Get());
236           Записывает в LaneLocation.DistanceAlongLane значение FMath::Min(FMath::Lerp(CurrPoint.DistanceAlongLane.Get(), NextPoint.DistanceAlongLane.Get(), T), LaneLocation.LaneLength)
238           Записывает в MoveTarget.Center значение FMath::Lerp(CurrPoint.Position, NextPoint.Position, T)
239           Записывает в MoveTarget.Forward значение FMath::Lerp(CurrPoint.Tangent.GetVector(), NextPoint.Tangent.GetVector(), T).GetSafeNormal()
240           Записывает в MoveTarget.DistanceToGoal значение ShortPath.Points[LastPointIndex].Distance.Get() - FMath::Lerp(CurrPoint.Distance.Get(), NextPoint.Distance.Get(), T)
241           Записывает в MoveTarget.bOffBoundaries значение CurrPoint.bOffLane || NextPoint.bOffLane
243           Вызывает UE_CVLOG(bDisplayDebug, LogOwner, LogMassNavigation, Verbose, TEXT("Entity [%s] along lane %s at distance %.1f. Distance to goal: %.1f. Off Boundaries: %s"), *Entity.DebugGetDescription(), *LaneLocation.LaneHandle.ToString(), LaneLocation.DistanceAlongLane, MoveTarget.DistanceToGoal, *LexToString((bool)MoveTarget.bOffBoundaries))
250         Иначе
253           Записывает в LaneLocation.DistanceAlongLane значение FMath::Min(ShortPath.Points[LastPointIndex].DistanceAlongLane.Get(), LaneLocation.LaneLength)
255           Записывает в MoveTarget.Center значение ShortPath.Points[LastPointIndex].Position
256           Записывает в MoveTarget.Forward значение ShortPath.Points[LastPointIndex].Tangent.GetVector()
257           Записывает в MoveTarget.DistanceToGoal значение 0.0f
258           Записывает в MoveTarget.bOffBoundaries значение ShortPath.Points[LastPointIndex].bOffLane
260           Вызывает UE_CVLOG(bDisplayDebug, LogOwner, LogMassNavigation, Log, TEXT("Entity [%s] Finished path follow on lane %s at distance %f. Off Boundaries: %s"), *Entity.DebugGetDescription(), *LaneLocation.LaneHandle.ToString(), LaneLocation.DistanceAlongLane, *LexToString((bool)MoveTarget.bOffBoundaries))
263           Если (bDisplayDebug)
265             Вызывает UE_VLOG(LogOwner, LogMassNavigation, Log, TEXT("Entity [%s] End of path."), *Entity.DebugGetDescription())
269           Если (ShortPath.NextLaneHandle.IsValid())
271             Объявляет — const FZoneGraphStorage* ZoneGraphStorage = ZoneGraphSubsystem.GetZoneGraphStorage(LaneLocation.LaneHandle.DataHandle);
272             Если (ZoneGraphStorage != nullptr)
274               Если (ShortPath.NextExitLinkType == EZoneLaneLinkType::Outgoing)
276                 Объявляет — float NewLaneLength = 0.f;
277                 Вызывает UE::ZoneGraph::Query::GetLaneLength(*ZoneGraphStorage, ShortPath.NextLaneHandle, NewLaneLength)
279                 Вызывает UE_CVLOG(bDisplayDebug, LogOwner, LogMassNavigation, Log, TEXT("Entity [%s] Switching to OUTGOING lane %s -> %s, new distance %f."), *Entity.DebugGetDescription(), *LaneLocation.LaneHandle.ToString(), *ShortPath.NextLaneHandle.ToString(), 0.f)
283                 Записывает в LaneLocation.LaneHandle значение ShortPath.NextLaneHandle
284                 Записывает в LaneLocation.LaneLength значение NewLaneLength
285                 Записывает в LaneLocation.DistanceAlongLane значение 0.0f
287               Иначе
287                 Если (ShortPath.NextExitLinkType == EZoneLaneLinkType::Incoming)
289                   Объявляет — float NewLaneLength = 0.f;
290                   Вызывает UE::ZoneGraph::Query::GetLaneLength(*ZoneGraphStorage, ShortPath.NextLaneHandle, NewLaneLength)
292                   Вызывает UE_CVLOG(bDisplayDebug, LogOwner, LogMassNavigation, Log, TEXT("Entity [%s] Switching to INCOMING lane %s -> %s, new distance %f."), *Entity.DebugGetDescription(), *LaneLocation.LaneHandle.ToString(), *ShortPath.NextLaneHandle.ToString(), NewLaneLength)
296                   Записывает в LaneLocation.LaneHandle значение ShortPath.NextLaneHandle
297                   Записывает в LaneLocation.LaneLength значение NewLaneLength
298                   Записывает в LaneLocation.DistanceAlongLane значение NewLaneLength
300                 Иначе
300                   Если (ShortPath.NextExitLinkType == EZoneLaneLinkType::Adjacent)
302                     Объявляет — FZoneGraphLaneLocation NewLocation;
303                     Объявляет — float DistanceSqr;
304                     Если (UE::ZoneGraph::Query::FindNearestLocationOnLane(*ZoneGraphStorage, ShortPath.NextLaneHandle, MoveTarget.Center, std::numeric_limits<float>::infinity(), NewLocation, DistanceSqr))
306                       Объявляет — float NewLaneLength = 0.f;
307                       Вызывает UE::ZoneGraph::Query::GetLaneLength(*ZoneGraphStorage, ShortPath.NextLaneHandle, NewLaneLength)
309                       Вызывает UE_CVLOG(bDisplayDebug, LogOwner, LogMassNavigation, Log, TEXT("Entity [%s] Switching to ADJACENT lane %s -> %s, new distance %f."), *Entity.DebugGetDescription(), *LaneLocation.LaneHandle.ToString(), *ShortPath.NextLaneHandle.ToString(), NewLocation.DistanceAlongLane)
313                       Записывает в LaneLocation.LaneHandle значение ShortPath.NextLaneHandle
314                       Записывает в LaneLocation.LaneLength значение NewLaneLength
315                       Записывает в LaneLocation.DistanceAlongLane значение NewLocation.DistanceAlongLane
317                       Записывает в MoveTarget.Forward значение NewLocation.Tangent
319                     Иначе
321                       Вызывает UE_CVLOG(bDisplayDebug, LogOwner, LogMassNavigation, Error, TEXT("Entity [%s] Failed to switch to ADJACENT lane %s -> %s."), *Entity.DebugGetDescription(), *LaneLocation.LaneHandle.ToString(), *ShortPath.NextLaneHandle.ToString())
325                   Иначе
327                     Вызывает ensureMsgf(false, TEXT("Unhandle NextExitLinkType type %s"), *UEnum::GetValueAsString(ShortPath.NextExitLinkType))
331               Вызывает EntitiesToSignalLaneChanged.Add(Entity)
333             Иначе
335               Вызывает UE_CVLOG(bDisplayDebug, LogOwner, LogMassNavigation, Error, TEXT("Entity [%s] Could not find ZoneGraph storage for lane %s."), *Entity.DebugGetDescription(), *LaneLocation.LaneHandle.ToString())
339           Иначе
341             Вызывает UE_CVLOG(bDisplayDebug, LogOwner, LogMassNavigation, Log, TEXT("Entity [%s] Next lane not defined."), *Entity.DebugGetDescription())
344           Записывает в ShortPath.bDone значение true
348     Объявляет — const bool bIsDone = ShortPath.IsDone();
351     Если (!bWasDone && bIsDone)
353       Вызывает EntitiesToSignalPathDone.Add(Entity)
356     Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
357       Если (bDisplayDebug)
359         Объявляет — const FColor EntityColor = UE::Mass::Debug::GetEntityDebugColor(Entity);
361         Объявляет — const FVector ZOffset(0,0,25);
362         Объявляет — const FColor LightEntityColor = UE::MassNavigation::Debug::MixColors(EntityColor, FColor::White);
364         Цикл — for (uint8 PointIndex = 0; PointIndex < ShortPath.NumPoints - 1; PointIndex++)
366           Объявляет — const FMassZoneGraphPathPoint& CurrPoint = ShortPath.Points[PointIndex];
367           Объявляет — const FMassZoneGraphPathPoint& NextPoint = ShortPath.Points[PointIndex + 1];
370           Вызывает UE_VLOG_SEGMENT_THICK(LogOwner, LogMassNavigation, Display, CurrPoint.Position + ZOffset, NextPoint.Position + ZOffset, EntityColor, /*Thickness*/3, TEXT(""))
373         Цикл — for (uint8 PointIndex = 0; PointIndex < ShortPath.NumPoints; PointIndex++)
375           Объявляет — const FMassZoneGraphPathPoint& CurrPoint = ShortPath.Points[PointIndex];
376           Объявляет — const FVector CurrBase = CurrPoint.Position + ZOffset;
378           Вызывает UE_VLOG_SEGMENT_THICK(LogOwner, LogMassNavigation, Display, CurrBase, CurrBase + CurrPoint.Tangent.GetVector() * 100.0f, LightEntityColor, /*Thickness*/1, TEXT(""))
381         Если (ShortPath.NumPoints > 0 && ShortPath.NextLaneHandle.IsValid())
383           Объявляет — const FMassZoneGraphPathPoint& LastPoint = ShortPath.Points[ShortPath.NumPoints - 1];
384           Объявляет — const FVector CurrBase = LastPoint.Position + ZOffset;
385           Вызывает UE_VLOG_SEGMENT_THICK(LogOwner, LogMassNavigation, Display, CurrBase, CurrBase + FVector(0,0,100), FColor::Red, /*Thickness*/3, TEXT("Next: %s"), *ShortPath.NextLaneHandle.ToString())
```

<a id="sym-29654"></a>

## UMassZoneGraphLaneCacheBoundaryProcessor::UMassZoneGraphLaneCacheBoundaryProcessor

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Private/MassZoneGraphNavigationProcessors.cpp, строка 408 · function

```
UMassZoneGraphLaneCacheBoundaryProcessor::UMassZoneGraphLaneCacheBoundaryProcessor()
```

AST · строки 408–416

```
409 Инициализирует — : EntityQuery(*this)
411 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
413 Записывает в bAutoRegisterWithProcessingPhases значение true
414 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::LOD)
415 Вызывает ExecutionOrder.ExecuteBefore.Add(UE::Mass::ProcessorGroupNames::Avoidance)
```

<a id="sym-29655"></a>

## UMassZoneGraphLaneCacheBoundaryProcessor::ConfigureQueries

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Private/MassZoneGraphNavigationProcessors.cpp, строка 418 · function

```
void UMassZoneGraphLaneCacheBoundaryProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 418–430

```
420 Вызывает EntityQuery.AddRequirement<FMassZoneGraphCachedLaneFragment>(EMassFragmentAccess::ReadOnly)
421 Вызывает EntityQuery.AddRequirement<FMassMoveTargetFragment>(EMassFragmentAccess::ReadOnly)
422 Вызывает EntityQuery.AddRequirement<FMassZoneGraphLaneLocationFragment>(EMassFragmentAccess::ReadOnly)
423 Вызывает EntityQuery.AddRequirement<FMassLaneCacheBoundaryFragment>(EMassFragmentAccess::ReadWrite)
424 Вызывает EntityQuery.AddRequirement<FMassNavigationEdgesFragment>(EMassFragmentAccess::ReadWrite)
425 Вызывает EntityQuery.AddTagRequirement<FMassOffLODTag>(EMassFragmentPresence::None)
427 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
428   Вызывает EntityQuery.DebugEnableEntityOwnerLogging()
```

<a id="sym-29656"></a>

## UMassZoneGraphLaneCacheBoundaryProcessor::Execute

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Private/MassZoneGraphNavigationProcessors.cpp, строка 432 · function

```
void UMassZoneGraphLaneCacheBoundaryProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 432–600

```
434 Вызывает QUICK_SCOPE_CYCLE_COUNTER(MassLaneCacheBoundaryProcessor)
436 Объявляет — UWorld* DebugDrawWorld = UE::Mass::Debug::GetDebugDrawWorld(Context);
438 Вызывает EntityQuery.ForEachEntityChunk(Context, [FallbackLogOwner = this, DebugDrawWorld](FMassExecutionContext& Context) { TConstArrayView<FMassZoneGraphCachedLaneFragment> CachedLaneList = Context.GetFragmentView<FMassZoneGraphCachedLaneFragment>(); TConstArrayView<FMassZoneGraphLaneLocationFragment> LaneLocationList = Context.GetFragmentView<FMassZoneGraphLaneLocationFragment>(); TConstArrayView<FMassMoveTargetFragment> MovementTargetList = Context.GetFragmentView<FMassMoveTargetFragment>(); TArrayView<FMassLaneCacheBoundaryFragment> LaneCacheBoundaryList = Context.GetMutableFragmentView<FMassLaneCacheBoundaryFragment>(); TArrayView<FMassNavigationEdgesFragment> EdgesList = Context.GetMutableFragmentView<FMassNavigationEdgesFragment>(); TArray<FZoneGraphLinkedLane> LinkedLanes; LinkedLanes.Reserve(4); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { const FMassZoneGraphCachedLaneFragment& CachedLane = CachedLaneList[EntityIt]; const FMassZoneGraphLaneLocationFragment& LaneLocation = LaneLocationList[EntityIt]; const FMassMoveTargetFragment& MovementTarget = MovementTargetList[EntityIt]; FMassNavigationEdgesFragment& Edges = EdgesList[EntityIt]; FMassLaneCacheBoundaryFragment& LaneCacheBoundary = LaneCacheBoundaryList[EntityIt]; const FMassEntityHandle Entity = Context.GetEntity(EntityIt); // First check if we moved enough for an update const FVector::FReal DeltaDistSquared = FVector::DistSquared(MovementTarget.Center, LaneCacheBoundary.LastUpdatePosition); const FVector::FReal UpdateDistanceThresholdSquared = FMath::Square(50.); #if WITH_MASSGAMEPLAY_DEBUG && WITH_ZONEGRAPH_DEBUG_DETAILED const UE::MassNavigation::Debug::FDebugContext ObstacleDebugContext(Context, FallbackLogOwner, LogAvoidanceObstacles, DebugDrawWorld, Entity, EntityIt); if (ObstacleDebugContext.ShouldLogEntity()) { DebugDrawSphere(ObstacleDebugContext, LaneCacheBoundary.LastUpdatePosition, /*Radius=*/10.f, FColor(128,128,128)); DebugDrawSphere(ObstacleDebugContext, MovementTarget.Center, /*Radius=*/10.f, FColor(255,255,255)); } #endif if (DeltaDistSquared < UpdateDistanceThresholdSquared && CachedLane.CacheID == LaneCacheBoundary.LastUpdateCacheID) { // Not moved enough continue; } LaneCacheBoundary.LastUpdatePosition = MovementTarget.Center; LaneCacheBoundary.LastUpdateCacheID = CachedLane.CacheID; // If we are skipping the update we don't want to reset the edges, we just want to execute up to the display of the lane. Edges.AvoidanceEdges.Reset(); if (CachedLane.NumPoints < 2) { // Nothing to do continue; } #if WITH_MASSGAMEPLAY_DEBUG && WITH_ZONEGRAPH_DEBUG_DETAILED DebugDrawSphere(ObstacleDebugContext, MovementTarget.Center, /*Radius=*/100.f, FColor(128,128,128)); #endif // WITH_MASSGAMEPLAY_DEBUG const float HalfWidth = 0.5f * CachedLane.LaneWidth.Get(); static const int32 MaxPoints = 4; FVector Points[MaxPoints]; FVector SegmentDirections[MaxPoints]; FVector SegmentNormals[MaxPoints]; FVector MiterDirections[MaxPoints]; const int32 CurrentSegment = CachedLane.FindSegmentIndexAtDistance(LaneLocation.DistanceAlongLane); const int32 FirstSegment = FMath::Max(0, CurrentSegment - 1); // Segment should always be <= CachedLane.NumPoints - 2 const int32 LastSegment = FMath::Min(CurrentSegment + 1, (int32)CachedLane.NumPoints - 2); // CachedLane.NumPoints - 1 is the lane last point, CachedLane.NumPoints - 2 is the lane last segment const int32 NumPoints = (LastSegment - FirstSegment + 1) + 1; // NumPoint = NumSegment + 1 check(NumPoints >= 2); check(NumPoints <= MaxPoints); // Get points for (int32 Index = 0; Index < NumPoints; Index++) { Points[Index] = CachedLane.LanePoints[FirstSegment + Index]; } // Calculate segment direction and normal. Normal points to left, away from the segment. for (int32 Index = 0; Index < NumPoints - 1; Index++) { SegmentDirections[Index] = (Points[Index + 1] - Points[Index]).GetSafeNormal(); SegmentNormals[Index] = UE::MassNavigation::GetLeftDirection(SegmentDirections[Index], FVector::UpVector); } // Last point inherits the direction from the last segment. SegmentDirections[NumPoints - 1] = SegmentDirections[NumPoints - 2]; SegmentNormals[NumPoints - 1] = SegmentNormals[NumPoints - 2]; // Calculate miter directions at inner corners. // Note, mitered direction is average of the adjacent edge left directions, and scaled so that the expanded edges are parallel to the stem. // First and last point dont have adjacent segments, and not mitered. MiterDirections[0] = SegmentNormals[0]; MiterDirections[NumPoints - 1] = SegmentNormals[NumPoints - 1]; for (int32 Index = 1; Index < NumPoints - 1; Index++) { MiterDirections[Index] = UE::MassNavigation::ComputeMiterNormal(SegmentNormals[Index - 1], SegmentNormals[Index]); } // Compute left and right positions from lane width and miter directions. const float LeftWidth = HalfWidth + CachedLane.LaneLeftSpace.Get(); const float RightWidth = HalfWidth + CachedLane.LaneRightSpace.Get(); FVector LeftPositions[MaxPoints]; FVector RightPositions[MaxPoints]; for (int32 Index = 0; Index < NumPoints; Index++) { const FVector MiterDir = MiterDirections[Index]; LeftPositions[Index] = Points[Index] + LeftWidth * MiterDir; RightPositions[Index] = Points[Index] - RightWidth * MiterDir; } int32 NumLeftPositions = NumPoints; int32 NumRightPositions = NumPoints; #if WITH_MASSGAMEPLAY_DEBUG && WITH_ZONEGRAPH_DEBUG_DETAILED if (ObstacleDebugContext.ShouldLogEntity()) { float Radius = 2.f; for (int32 Index = 0; Index < NumPoints; Index++) { if (Index < NumPoints - 1) { DebugDrawLine(ObstacleDebugContext, Points[Index], Points[Index + 1], FColor::Blue, /*Thickness=*/6.f); } DebugDrawSphere(ObstacleDebugContext, Points[Index], Radius, FColor::Blue); DebugDrawSphere(ObstacleDebugContext, LeftPositions[Index], Radius, FColor::Green); DebugDrawSphere(ObstacleDebugContext, RightPositions[Index], Radius, FColor::Red); Radius += 4.f; } } #endif //WITH_MASSGAMEPLAY_DEBUG // Remove edges crossing when there are 3 edges. if (NumPoints == 4) { FVector Intersection = FVector::ZeroVector; if (FMath::SegmentIntersection2D(LeftPositions[0], LeftPositions[1], LeftPositions[2], LeftPositions[3], Intersection)) { LeftPositions[1] = Intersection; LeftPositions[2] = LeftPositions[3]; NumLeftPositions--; } Intersection = FVector::ZeroVector; if (FMath::SegmentIntersection2D(RightPositions[0], RightPositions[1], RightPositions[2], RightPositions[3], Intersection)) { RightPositions[1] = Intersection; RightPositions[2] = RightPositions[3]; NumRightPositions--; } } // Add edges for (int32 Index = 0; Index < NumLeftPositions - 1; Index++) { Edges.AvoidanceEdges.Add(FNavigationAvoidanceEdge(LeftPositions[Index + 1], LeftPositions[Index])); // Left side: reverse start and end to keep the normal inside. } for (int32 Index = 0; Index < NumRightPositions - 1; Index++) { Edges.AvoidanceEdges.Add(FNavigationAvoidanceEdge(RightPositions[Index], RightPositions[Index + 1])); } } })
```

<a id="sym-29657"></a>

## UMassZoneGraphLaneCacheBoundaryProcessor::Execute::__anon55f0ae9d0302

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Private/MassZoneGraphNavigationProcessors.cpp, строка 439 · function

```
UMassZoneGraphLaneCacheBoundaryProcessor::Execute::__anon55f0ae9d0302(FMassExecutionContext& Context)
```

Лямбда AST · строки 439–599

```
438 Захват лямбды — [FallbackLogOwner = this, DebugDrawWorld]
440 Объявляет — TConstArrayView<FMassZoneGraphCachedLaneFragment> CachedLaneList = Context.GetFragmentView<FMassZoneGraphCachedLaneFragment>();
441 Объявляет — TConstArrayView<FMassZoneGraphLaneLocationFragment> LaneLocationList = Context.GetFragmentView<FMassZoneGraphLaneLocationFragment>();
442 Объявляет — TConstArrayView<FMassMoveTargetFragment> MovementTargetList = Context.GetFragmentView<FMassMoveTargetFragment>();
443 Объявляет — TArrayView<FMassLaneCacheBoundaryFragment> LaneCacheBoundaryList = Context.GetMutableFragmentView<FMassLaneCacheBoundaryFragment>();
444 Объявляет — TArrayView<FMassNavigationEdgesFragment> EdgesList = Context.GetMutableFragmentView<FMassNavigationEdgesFragment>();
446 Объявляет — TArray<FZoneGraphLinkedLane> LinkedLanes;
447 Вызывает LinkedLanes.Reserve(4)
449 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
451   Объявляет — const FMassZoneGraphCachedLaneFragment& CachedLane = CachedLaneList[EntityIt];
452   Объявляет — const FMassZoneGraphLaneLocationFragment& LaneLocation = LaneLocationList[EntityIt];
453   Объявляет — const FMassMoveTargetFragment& MovementTarget = MovementTargetList[EntityIt];
454   Объявляет — FMassNavigationEdgesFragment& Edges = EdgesList[EntityIt];
455   Объявляет — FMassLaneCacheBoundaryFragment& LaneCacheBoundary = LaneCacheBoundaryList[EntityIt];
456   Объявляет — const FMassEntityHandle Entity = Context.GetEntity(EntityIt);
459   Объявляет — const FVector::FReal DeltaDistSquared = FVector::DistSquared(MovementTarget.Center, LaneCacheBoundary.LastUpdatePosition);
460   Объявляет — const FVector::FReal UpdateDistanceThresholdSquared = FMath::Square(50.);
462   Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG && WITH_ZONEGRAPH_DEBUG_DETAILED
463     Объявляет — const UE::MassNavigation::Debug::FDebugContext ObstacleDebugContext(Context, FallbackLogOwner, LogAvoidanceObstacles, DebugDrawWorld, Entity, EntityIt);
464     Если (ObstacleDebugContext.ShouldLogEntity())
466       Вызывает DebugDrawSphere(ObstacleDebugContext, LaneCacheBoundary.LastUpdatePosition, /*Radius=*/10.f, FColor(128,128,128))
467       Вызывает DebugDrawSphere(ObstacleDebugContext, MovementTarget.Center, /*Radius=*/10.f, FColor(255,255,255))
471   Если (DeltaDistSquared < UpdateDistanceThresholdSquared && CachedLane.CacheID == LaneCacheBoundary.LastUpdateCacheID)
474     Переходит к следующей итерации — continue;
477   Записывает в LaneCacheBoundary.LastUpdatePosition значение MovementTarget.Center
478   Записывает в LaneCacheBoundary.LastUpdateCacheID значение CachedLane.CacheID
481   Вызывает Edges.AvoidanceEdges.Reset()
482   Если (CachedLane.NumPoints < 2)
485     Переходит к следующей итерации — continue;
489   Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG && WITH_ZONEGRAPH_DEBUG_DETAILED
490     Вызывает DebugDrawSphere(ObstacleDebugContext, MovementTarget.Center, /*Radius=*/100.f, FColor(128,128,128))
493   Объявляет — const float HalfWidth = 0.5f * CachedLane.LaneWidth.Get();
495   Объявляет — static const int32 MaxPoints = 4;
496   Объявляет — FVector Points[MaxPoints];
497   Объявляет — FVector SegmentDirections[MaxPoints];
498   Объявляет — FVector SegmentNormals[MaxPoints];
499   Объявляет — FVector MiterDirections[MaxPoints];
501   Объявляет — const int32 CurrentSegment = CachedLane.FindSegmentIndexAtDistance(LaneLocation.DistanceAlongLane);
502   Объявляет — const int32 FirstSegment = FMath::Max(0, CurrentSegment - 1);
503   Объявляет — const int32 LastSegment = FMath::Min(CurrentSegment + 1, (int32)CachedLane.NumPoints - 2);
504   Объявляет — const int32 NumPoints = (LastSegment - FirstSegment + 1) + 1;
505   Вызывает check(NumPoints >= 2)
506   Вызывает check(NumPoints <= MaxPoints)
509   Цикл — for (int32 Index = 0; Index < NumPoints; Index++)
511     Записывает в Points[Index] значение CachedLane.LanePoints[FirstSegment + Index]
515   Цикл — for (int32 Index = 0; Index < NumPoints - 1; Index++)
517     Записывает в SegmentDirections[Index] значение (Points[Index + 1] - Points[Index]).GetSafeNormal()
518     Записывает в SegmentNormals[Index] значение UE::MassNavigation::GetLeftDirection(SegmentDirections[Index], FVector::UpVector)
522   Записывает в SegmentDirections[NumPoints - 1] значение SegmentDirections[NumPoints - 2]
523   Записывает в SegmentNormals[NumPoints - 1] значение SegmentNormals[NumPoints - 2]
528   Записывает в MiterDirections[0] значение SegmentNormals[0]
529   Записывает в MiterDirections[NumPoints - 1] значение SegmentNormals[NumPoints - 1]
530   Цикл — for (int32 Index = 1; Index < NumPoints - 1; Index++)
532     Записывает в MiterDirections[Index] значение UE::MassNavigation::ComputeMiterNormal(SegmentNormals[Index - 1], SegmentNormals[Index])
536   Объявляет — const float LeftWidth = HalfWidth + CachedLane.LaneLeftSpace.Get();
537   Объявляет — const float RightWidth = HalfWidth + CachedLane.LaneRightSpace.Get();
538   Объявляет — FVector LeftPositions[MaxPoints];
539   Объявляет — FVector RightPositions[MaxPoints];
540   Цикл — for (int32 Index = 0; Index < NumPoints; Index++)
542     Объявляет — const FVector MiterDir = MiterDirections[Index];
543     Записывает в LeftPositions[Index] значение Points[Index] + LeftWidth * MiterDir
544     Записывает в RightPositions[Index] значение Points[Index] - RightWidth * MiterDir
546   Объявляет — int32 NumLeftPositions = NumPoints;
547   Объявляет — int32 NumRightPositions = NumPoints;
550   Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG && WITH_ZONEGRAPH_DEBUG_DETAILED
551     Если (ObstacleDebugContext.ShouldLogEntity())
553       Объявляет — float Radius = 2.f;
554       Цикл — for (int32 Index = 0; Index < NumPoints; Index++)
556         Если (Index < NumPoints - 1)
558           Вызывает DebugDrawLine(ObstacleDebugContext, Points[Index], Points[Index + 1], FColor::Blue, /*Thickness=*/6.f)
560         Вызывает DebugDrawSphere(ObstacleDebugContext, Points[Index], Radius, FColor::Blue)
561         Вызывает DebugDrawSphere(ObstacleDebugContext, LeftPositions[Index], Radius, FColor::Green)
562         Вызывает DebugDrawSphere(ObstacleDebugContext, RightPositions[Index], Radius, FColor::Red)
563         Обновляет Radius операцией += с 4.f
569   Если (NumPoints == 4)
571     Объявляет — FVector Intersection = FVector::ZeroVector;
572     Если (FMath::SegmentIntersection2D(LeftPositions[0], LeftPositions[1], LeftPositions[2], LeftPositions[3], Intersection))
574       Записывает в LeftPositions[1] значение Intersection
575       Записывает в LeftPositions[2] значение LeftPositions[3]
576       Операция — NumLeftPositions--
579     Записывает в Intersection значение FVector::ZeroVector
580     Если (FMath::SegmentIntersection2D(RightPositions[0], RightPositions[1], RightPositions[2], RightPositions[3], Intersection))
582       Записывает в RightPositions[1] значение Intersection
583       Записывает в RightPositions[2] значение RightPositions[3]
584       Операция — NumRightPositions--
589   Цикл — for (int32 Index = 0; Index < NumLeftPositions - 1; Index++)
591     Вызывает Edges.AvoidanceEdges.Add(FNavigationAvoidanceEdge(LeftPositions[Index + 1], LeftPositions[Index]))
594   Цикл — for (int32 Index = 0; Index < NumRightPositions - 1; Index++)
596     Вызывает Edges.AvoidanceEdges.Add(FNavigationAvoidanceEdge(RightPositions[Index], RightPositions[Index + 1]))
```

<a id="sym-29658"></a>

## UMassZoneGraphNavigationTrait::BuildTemplate

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Private/MassZoneGraphNavigationTrait.cpp, строка 14 · function

```
void UMassZoneGraphNavigationTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

AST · строки 14–31

```
16 Объявляет — FMassEntityManager& EntityManager = UE::Mass::Utils::GetEntityManagerChecked(World);
18 Вызывает BuildContext.RequireFragment<FAgentRadiusFragment>()
19 Вызывает BuildContext.RequireFragment<FTransformFragment>()
20 Вызывает BuildContext.RequireFragment<FMassVelocityFragment>()
21 Вызывает BuildContext.RequireFragment<FMassMoveTargetFragment>()
23 Вызывает BuildContext.AddFragment<FMassZoneGraphLaneLocationFragment>()
24 Вызывает BuildContext.AddFragment<FMassZoneGraphPathRequestFragment>()
25 Вызывает BuildContext.AddFragment<FMassZoneGraphShortPathFragment>()
26 Вызывает BuildContext.AddFragment<FMassZoneGraphCachedLaneFragment>()
27 Вызывает BuildContext.AddFragment<FMassLaneCacheBoundaryFragment>()
29 Объявляет — const FConstSharedStruct ZGMovementParamsFragment = EntityManager.GetOrCreateConstSharedFragment(NavigationParameters);
30 Вызывает BuildContext.AddConstSharedFragment(ZGMovementParamsFragment)
```

<a id="sym-29659"></a>

## UE::MassNavigation::ActivateActionMove

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Private/MassZoneGraphNavigationUtils.cpp, строка 15 · function

```
bool UE::MassNavigation::ActivateActionMove(const UWorld & World,const UObject * Requester,const FMassEntityHandle Entity,const UZoneGraphSubsystem & ZoneGraphSubsystem,const FMassZoneGraphLaneLocationFragment & LaneLocation,const FZoneGraphShortPathRequest & PathRequest,const float AgentRadius,const float DesiredSpeed,FMassMoveTargetFragment & InOutMoveTarget,FMassZoneGraphShortPathFragment & OutShortPath,FMassZoneGraphCachedLaneFragment & OutCachedLane)
```

AST · строки 15–78

```
27 Вызывает OutShortPath.Reset()
28 Вызывает OutCachedLane.Reset()
29 Записывает в InOutMoveTarget.DistanceToGoal значение 0.0f
30 Записывает в InOutMoveTarget.EntityDistanceToGoal значение FMassMoveTargetFragment::UnsetDistance
31 Вызывает InOutMoveTarget.DesiredSpeed.Set(0.0f)
33 Если (!ensureMsgf(InOutMoveTarget.GetCurrentAction() == EMassMovementAction::Move, TEXT("Expecting action 'Move': Invalid action %u"), EnumToUnderlyingType(InOutMoveTarget.GetCurrentAction())))
35   Возвращает false
38 Объявляет — const FZoneGraphStorage* ZoneGraphStorage = ZoneGraphSubsystem.GetZoneGraphStorage(LaneLocation.LaneHandle.DataHandle);
39 Если (ZoneGraphStorage == nullptr)
41   Вызывает UE_VLOG(Requester, LogMassNavigation, Error, TEXT("Entity [%s] move request failed: missing ZoneGraph Storage for current lane %s."), *Entity.DebugGetDescription(), *LaneLocation.LaneHandle.ToString())
44   Возвращает false
47 Записывает в InOutMoveTarget.IntentAtGoal значение EMassMovementAction::Stand
48 Вызывает InOutMoveTarget.DesiredSpeed.Set(DesiredSpeed)
50 Вызывает OutCachedLane.CacheLaneData(*ZoneGraphStorage, LaneLocation.LaneHandle, LaneLocation.DistanceAlongLane, PathRequest.TargetDistance, InflateDistance)
51 Если (OutShortPath.RequestPath(OutCachedLane, PathRequest, LaneLocation.DistanceAlongLane, AgentRadius))
53   Записывает в InOutMoveTarget.IntentAtGoal значение OutShortPath.EndOfPathIntent
54   Записывает в InOutMoveTarget.DistanceToGoal значение (OutShortPath.NumPoints > 0) ? OutShortPath.Points[OutShortPath.NumPoints - 1].DistanceAlongLane.Get() : 0.0f
55   Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
56     Вызывает UE_CVLOG(UE::Mass::Debug::IsDebuggingEntity(Entity), Requester, LogMassNavigation, Log, TEXT("Move %s, on lane %s, from %.1fcm to %.1fcm, next lane %s."), PathRequest.bMoveReverse ? TEXT("reverse") : TEXT("forward"), *LaneLocation.LaneHandle.ToString(), LaneLocation.DistanceAlongLane, PathRequest.TargetDistance, *PathRequest.NextLaneHandle.ToString())
68 Иначе
70   Вызывает UE_VLOG(Requester, LogMassNavigation, Error, TEXT("Entity [%s] move request failed: unable to request path on lane %s."), *Entity.DebugGetDescription(), *LaneLocation.LaneHandle.ToString())
73   Возвращает false
76 Вызывает UE_VLOG(Requester, LogMassNavigation, Log, TEXT("Entity [%s] successfully requested %s"), *Entity.DebugGetDescription(), *InOutMoveTarget.ToString())
77 Возвращает true
```

<a id="sym-29660"></a>

## UE::MassNavigation::ActivateActionStand

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Private/MassZoneGraphNavigationUtils.cpp, строка 80 · function

```
bool UE::MassNavigation::ActivateActionStand(const UWorld & World,const UObject * Requester,const FMassEntityHandle Entity,const UZoneGraphSubsystem & ZoneGraphSubsystem,const FMassZoneGraphLaneLocationFragment & LaneLocation,const float DesiredSpeed,FMassMoveTargetFragment & MoveTarget,FMassZoneGraphShortPathFragment & ShortPath,FMassZoneGraphCachedLaneFragment & CachedLane)
```

AST · строки 80–110

```
90 Вызывает ShortPath.Reset()
91 Вызывает CachedLane.Reset()
92 Записывает в MoveTarget.DistanceToGoal значение 0.0f
93 Записывает в MoveTarget.EntityDistanceToGoal значение FMassMoveTargetFragment::UnsetDistance
94 Вызывает MoveTarget.DesiredSpeed.Set(0.0f)
96 Если (!ensureMsgf(MoveTarget.GetCurrentAction() == EMassMovementAction::Stand, TEXT("Expecting action 'Stand': Invalid action %u"), EnumToUnderlyingType(MoveTarget.GetCurrentAction())))
98   Возвращает false
101 Объявляет — const FZoneGraphStorage* ZoneGraphStorage = ZoneGraphSubsystem.GetZoneGraphStorage(LaneLocation.LaneHandle.DataHandle);
103 Записывает в MoveTarget.IntentAtGoal значение EMassMovementAction::Stand
104 Вызывает MoveTarget.DesiredSpeed.Set(DesiredSpeed)
106 Вызывает CachedLane.CacheLaneData(*ZoneGraphStorage, LaneLocation.LaneHandle, LaneLocation.DistanceAlongLane, LaneLocation.DistanceAlongLane, InflateDistance)
108 Вызывает UE_VLOG(Requester, LogMassNavigation, Log, TEXT("Entity [%s] successfully requested %s"), *Entity.DebugGetDescription(), *MoveTarget.ToString())
109 Возвращает true
```

<a id="sym-29661"></a>

## UE::MassNavigation::ActivateActionAnimate

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Private/MassZoneGraphNavigationUtils.cpp, строка 112 · function

```
bool UE::MassNavigation::ActivateActionAnimate(const UWorld & World,const UObject * Requester,const FMassEntityHandle Entity,FMassMoveTargetFragment & MoveTarget)
```

AST · строки 112–130

```
117 Записывает в MoveTarget.DistanceToGoal значение 0.0f
118 Записывает в MoveTarget.EntityDistanceToGoal значение FMassMoveTargetFragment::UnsetDistance
119 Вызывает MoveTarget.DesiredSpeed.Set(0.0f)
121 Если (!ensureMsgf(MoveTarget.GetCurrentAction() == EMassMovementAction::Animate, TEXT("Expecting action 'Animate': Invalid action %u"), EnumToUnderlyingType(MoveTarget.GetCurrentAction())))
123   Возвращает false
126 Записывает в MoveTarget.IntentAtGoal значение EMassMovementAction::Stand
128 Вызывает UE_VLOG(Requester, LogMassNavigation, Log, TEXT("Entity [%s] successfully requested %s"), *Entity.DebugGetDescription(), *MoveTarget.ToString())
129 Возвращает true
```

<a id="sym-29662"></a>

## IMassZoneGraphNavigationModule::Get

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Public/IMassZoneGraphNavigationModule.h, строка 25 · function

```
IMassZoneGraphNavigationModule & IMassZoneGraphNavigationModule::Get()
```

Границы Ctags · строки 25–28

```
27 Возвращает FModuleManager::LoadModuleChecked<IMassZoneGraphNavigationModule>( "MassZoneGraphNavigation" )
```

<a id="sym-29663"></a>

## IMassZoneGraphNavigationModule::IsAvailable

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Public/IMassZoneGraphNavigationModule.h, строка 35 · function

```
bool IMassZoneGraphNavigationModule::IsAvailable()
```

AST · строки 35–38

```
37 Возвращает FModuleManager::Get().IsModuleLoaded( "MassZoneGraphNavigation" )
```

<a id="sym-29664"></a>

## FMassZoneGraphCachedLaneFragment::Reset

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Public/MassZoneGraphNavigationFragments.h, строка 65 · function

```
void FMassZoneGraphCachedLaneFragment::Reset()
```

AST · строки 65–71

```
67 Вызывает LaneHandle.Reset()
68 Записывает в LaneLength значение 0.0f
69 Записывает в LaneWidth значение FMassInt16Real(0.0f)
70 Записывает в NumPoints значение 0
```

<a id="sym-29665"></a>

## FMassZoneGraphCachedLaneFragment::CacheLaneData

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Public/MassZoneGraphNavigationFragments.h, строка 74 · prototype

```
UE_API void FMassZoneGraphCachedLaneFragment::CacheLaneData(const FZoneGraphStorage & ZoneGraphStorage,const FZoneGraphLaneHandle CurrentLaneHandle,const float CurrentDistanceAlongLane,const float TargetDistanceAlongLane,const float InflateDistance)
```

[Разбор связанной реализации](symbols-0030.md#sym-29639)

Комментарий исходника

```
Caches portion of a lane from ZoneGraph.
```

<a id="sym-29666"></a>

## FMassZoneGraphCachedLaneFragment::FindSegmentIndexAtDistance

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Public/MassZoneGraphNavigationFragments.h, строка 77 · function

```
int32 FMassZoneGraphCachedLaneFragment::FindSegmentIndexAtDistance(const float DistanceAlongPath) const
```

AST · строки 77–90

```
79 Объявляет — int32 SegmentIndex = 0;
80 Цикл с условием — while (SegmentIndex < ((int32)NumPoints - 2))
82   Если (DistanceAlongPath < LanePointProgressions[SegmentIndex + 1].Get())
84     Выходит из ближайшего цикла или switch — break;
86   Операция — SegmentIndex++
89 Возвращает SegmentIndex
```

<a id="sym-29667"></a>

## FMassZoneGraphCachedLaneFragment::GetInterpolationTimeOnSegment

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Public/MassZoneGraphNavigationFragments.h, строка 92 · function

```
float FMassZoneGraphCachedLaneFragment::GetInterpolationTimeOnSegment(const int32 SegmentIndex,const float DistanceAlongPath) const
```

AST · строки 92–100

```
94 Вызывает check(SegmentIndex >= 0 && SegmentIndex <= (int32)NumPoints - 2)
95 Объявляет — const float StartDistance = LanePointProgressions[SegmentIndex].Get();
96 Объявляет — const float EndDistance = LanePointProgressions[SegmentIndex + 1].Get();
97 Объявляет — const float SegLength = EndDistance - StartDistance;
98 Объявляет — const float InvSegLength = SegLength > KINDA_SMALL_NUMBER ? 1.0f / SegLength : 0.0f;
99 Возвращает FMath::Clamp((DistanceAlongPath - StartDistance) * InvSegLength, 0.0f, 1.0f)
```

<a id="sym-29668"></a>

## FMassZoneGraphCachedLaneFragment::InterpolatePointAndTangentOnSegment

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Public/MassZoneGraphNavigationFragments.h, строка 102 · function

```
void FMassZoneGraphCachedLaneFragment::InterpolatePointAndTangentOnSegment(const int32 SegmentIndex,const float DistanceAlongPath,FVector & OutPoint,FVector & OutTangent) const
```

AST · строки 102–107

```
104 Объявляет — const float T = GetInterpolationTimeOnSegment(SegmentIndex, DistanceAlongPath);
105 Записывает в OutPoint значение FMath::Lerp(LanePoints[SegmentIndex], LanePoints[SegmentIndex + 1], T)
106 Записывает в OutTangent значение FVector(FMath::Lerp(LaneTangentVectors[SegmentIndex].Get(), LaneTangentVectors[SegmentIndex + 1].Get(), T), 0.0f)
```

<a id="sym-29669"></a>

## FMassZoneGraphCachedLaneFragment::InterpolatePointOnSegment

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Public/MassZoneGraphNavigationFragments.h, строка 109 · function

```
FVector FMassZoneGraphCachedLaneFragment::InterpolatePointOnSegment(const int32 SegmentIndex,const float DistanceAlongPath) const
```

AST · строки 109–113

```
111 Объявляет — const float T = GetInterpolationTimeOnSegment(SegmentIndex, DistanceAlongPath);
112 Возвращает FMath::Lerp(LanePoints[SegmentIndex], LanePoints[SegmentIndex + 1], T)
```

<a id="sym-29670"></a>

## FMassZoneGraphCachedLaneFragment::GetPointAndTangentAtDistance

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Public/MassZoneGraphNavigationFragments.h, строка 115 · function

```
void FMassZoneGraphCachedLaneFragment::GetPointAndTangentAtDistance(const float DistanceAlongPath,FVector & OutPoint,FVector & OutTangent) const
```

AST · строки 115–132

```
117 Если (NumPoints == 0)
119   Записывает в OutPoint значение FVector::ZeroVector
120   Записывает в OutTangent значение FVector::ForwardVector
121   Завершает вызов без значения
123 Если (NumPoints == 1)
125   Записывает в OutPoint значение LanePoints[0]
126   Записывает в OutTangent значение FVector(LaneTangentVectors[0].Get(), 0.0f)
127   Завершает вызов без значения
130 Объявляет — const int32 SegmentIndex = FindSegmentIndexAtDistance(DistanceAlongPath);
131 Вызывает InterpolatePointAndTangentOnSegment(SegmentIndex, DistanceAlongPath, OutPoint, OutTangent)
```

<a id="sym-29671"></a>

## FMassZoneGraphCachedLaneFragment::GetPointAtDistance

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Public/MassZoneGraphNavigationFragments.h, строка 134 · function

```
FVector FMassZoneGraphCachedLaneFragment::GetPointAtDistance(const float DistanceAlongPath) const
```

AST · строки 134–147

```
136 Если (NumPoints == 0)
138   Возвращает FVector::ZeroVector
140 Если (NumPoints == 1)
142   Возвращает LanePoints[0]
145 Объявляет — const int32 SegmentIndex = FindSegmentIndexAtDistance(DistanceAlongPath);
146 Возвращает InterpolatePointOnSegment(SegmentIndex, DistanceAlongPath)
```

<a id="sym-29672"></a>

## FMassZoneGraphCachedLaneFragment::IsDistanceAtLaneExtrema

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Public/MassZoneGraphNavigationFragments.h, строка 149 · function

```
bool FMassZoneGraphCachedLaneFragment::IsDistanceAtLaneExtrema(const float Distance) const
```

AST · строки 149–153

```
151 Объявляет — static constexpr float Epsilon = 0.1f;
152 Возвращает Distance <= Epsilon || (Distance - LaneLength) >= -Epsilon
```

<a id="sym-29673"></a>

## FMassZoneGraphShortPathFragment::FMassZoneGraphShortPathFragment

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Public/MassZoneGraphNavigationFragments.h, строка 218 · prototype

```
FMassZoneGraphShortPathFragment::FMassZoneGraphShortPathFragment()
```

Явное объявление · строки 218–218

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-29674"></a>

## FMassZoneGraphShortPathFragment::Reset

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Public/MassZoneGraphNavigationFragments.h, строка 222 · function

```
void FMassZoneGraphShortPathFragment::Reset()
```

AST · строки 222–235

```
224 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
225   Вызывает DebugLaneHandle.Reset()
227 Вызывает NextLaneHandle.Reset()
228 Записывает в NextExitLinkType значение EZoneLaneLinkType::None
229 Записывает в ProgressDistance значение 0.0f
230 Записывает в NumPoints значение 0
231 Записывает в bMoveReverse значение false
232 Записывает в EndOfPathIntent значение EMassMovementAction::Stand
233 Записывает в bPartialResult значение false
234 Записывает в bDone значение false
```

<a id="sym-29675"></a>

## FMassZoneGraphShortPathFragment::RequestPath

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Public/MassZoneGraphNavigationFragments.h, строка 238 · prototype

```
UE_API bool FMassZoneGraphShortPathFragment::RequestPath(const FMassZoneGraphCachedLaneFragment & CachedLane,const FZoneGraphShortPathRequest & Request,const float CurrentDistanceAlongLane,const float AgentRadius)
```

[Разбор связанной реализации](symbols-0030.md#sym-29640)

Комментарий исходника

```
Requests path along the current lane
```

<a id="sym-29676"></a>

## FMassZoneGraphShortPathFragment::RequestStand

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Public/MassZoneGraphNavigationFragments.h, строка 241 · prototype

```
UE_API bool FMassZoneGraphShortPathFragment::RequestStand(const FMassZoneGraphCachedLaneFragment & CachedLane,const float CurrentDistanceAlongLane,const FVector & CurrentPosition)
```

[Разбор связанной реализации](symbols-0030.md#sym-29641)

Комментарий исходника

```
Requests path to stand at current position.
```

<a id="sym-29677"></a>

## FMassZoneGraphShortPathFragment::IsDone

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Public/MassZoneGraphNavigationFragments.h, строка 243 · function

```
bool FMassZoneGraphShortPathFragment::IsDone() const
```

AST · строки 243–247

```
246 Возвращает NumPoints == 0 || bDone
```

<a id="sym-29678"></a>

## UMassZoneGraphLocationInitializer::UMassZoneGraphLocationInitializer

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Public/MassZoneGraphNavigationProcessors.h, строка 24 · prototype

```
UE_API UMassZoneGraphLocationInitializer::UMassZoneGraphLocationInitializer()
```

[Разбор связанной реализации](symbols-0030.md#sym-29646)

<a id="sym-29679"></a>

## UMassZoneGraphLocationInitializer::ConfigureQueries

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Public/MassZoneGraphNavigationProcessors.h, строка 27 · prototype

```
UE_API void UMassZoneGraphLocationInitializer::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0030.md#sym-29647)

<a id="sym-29680"></a>

## UMassZoneGraphLocationInitializer::Execute

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Public/MassZoneGraphNavigationProcessors.h, строка 28 · prototype

```
UE_API void UMassZoneGraphLocationInitializer::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0030.md#sym-29648)

<a id="sym-29681"></a>

## UMassZoneGraphPathFollowProcessor::UMassZoneGraphPathFollowProcessor

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Public/MassZoneGraphNavigationProcessors.h, строка 42 · prototype

```
UE_API UMassZoneGraphPathFollowProcessor::UMassZoneGraphPathFollowProcessor()
```

[Разбор связанной реализации](symbols-0030.md#sym-29650)

<a id="sym-29682"></a>

## UMassZoneGraphPathFollowProcessor::ConfigureQueries

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Public/MassZoneGraphNavigationProcessors.h, строка 44 · prototype

```
UE_API void UMassZoneGraphPathFollowProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0030.md#sym-29651)

<a id="sym-29683"></a>

## UMassZoneGraphPathFollowProcessor::Execute

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Public/MassZoneGraphNavigationProcessors.h, строка 45 · prototype

```
UE_API void UMassZoneGraphPathFollowProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0030.md#sym-29652)

<a id="sym-29684"></a>

## UMassZoneGraphLaneCacheBoundaryProcessor::UMassZoneGraphLaneCacheBoundaryProcessor

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Public/MassZoneGraphNavigationProcessors.h, строка 58 · prototype

```
UE_API UMassZoneGraphLaneCacheBoundaryProcessor::UMassZoneGraphLaneCacheBoundaryProcessor()
```

[Разбор связанной реализации](symbols-0030.md#sym-29654)

<a id="sym-29685"></a>

## UMassZoneGraphLaneCacheBoundaryProcessor::ConfigureQueries

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Public/MassZoneGraphNavigationProcessors.h, строка 61 · prototype

```
UE_API void UMassZoneGraphLaneCacheBoundaryProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0030.md#sym-29655)

<a id="sym-29686"></a>

## UMassZoneGraphLaneCacheBoundaryProcessor::Execute

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Public/MassZoneGraphNavigationProcessors.h, строка 62 · prototype

```
UE_API void UMassZoneGraphLaneCacheBoundaryProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0030.md#sym-29656)

<a id="sym-29687"></a>

## UMassZoneGraphNavigationTrait::BuildTemplate

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Public/MassZoneGraphNavigationTrait.h, строка 18 · prototype

```
UE_API void UMassZoneGraphNavigationTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

[Разбор связанной реализации](symbols-0030.md#sym-29658)

<a id="sym-29688"></a>

## FZoneGraphShortPathRequest::FZoneGraphShortPathRequest

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Public/MassZoneGraphNavigationTypes.h, строка 16 · function

```
FZoneGraphShortPathRequest::FZoneGraphShortPathRequest()
```

AST · строки 16–21

```
17 Инициализирует — : bMoveReverse(false) , bIsEndOfPathPositionSet(false) , bIsEndOfPathDirectionSet(false)
20 Пустое тело функции.
```

<a id="sym-29689"></a>

## FZoneGraphShortPathRequest::ToString

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Public/MassZoneGraphNavigationTypes.h, строка 23 · function

```
FString FZoneGraphShortPathRequest::ToString() const
```

AST · строки 23–30

```
25 Возвращает FString::Printf(TEXT("%s to distance %.1f Next lane: %s of type %s. End of path intent:%s"), bMoveReverse ? TEXT("forward") : TEXT("reverse"), TargetDistance, NextLaneHandle.IsValid() ? *NextLaneHandle.ToString() : TEXT("unset"), NextLaneHandle.IsValid() ? *UEnum::GetValueAsString(NextExitLinkType) : TEXT("Unset"), *UEnum::GetValueAsString(EndOfPathIntent))
```

<a id="sym-29690"></a>

## UE::MassNavigation::ActivateActionMove

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Public/MassZoneGraphNavigationUtils.h, строка 22 · prototype

```
bool UE::MassNavigation::ActivateActionMove(const UWorld & World,const UObject * Requester,const FMassEntityHandle Entity,const UZoneGraphSubsystem & ZoneGraphSubsystem,const FMassZoneGraphLaneLocationFragment & LaneLocation,const FZoneGraphShortPathRequest & PathRequest,const float AgentRadius,const float DesiredSpeed,FMassMoveTargetFragment & InOutMoveTarget,FMassZoneGraphShortPathFragment & OutShortPath,FMassZoneGraphCachedLaneFragment & OutCachedLane)
```

[Разбор связанной реализации](symbols-0030.md#sym-29659)

<a id="sym-29691"></a>

## UE::MassNavigation::ActivateActionStand

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Public/MassZoneGraphNavigationUtils.h, строка 34 · prototype

```
bool UE::MassNavigation::ActivateActionStand(const UWorld & World,const UObject * Requester,const FMassEntityHandle Entity,const UZoneGraphSubsystem & ZoneGraphSubsystem,const FMassZoneGraphLaneLocationFragment & LaneLocation,const float DesiredSpeed,FMassMoveTargetFragment & MoveTarget,FMassZoneGraphShortPathFragment & ShortPath,FMassZoneGraphCachedLaneFragment & CachedLane)
```

[Разбор связанной реализации](symbols-0030.md#sym-29660)

<a id="sym-29692"></a>

## UE::MassNavigation::ActivateActionAnimate

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/Public/MassZoneGraphNavigationUtils.h, строка 44 · prototype

```
bool UE::MassNavigation::ActivateActionAnimate(const UWorld & World,const UObject * Requester,const FMassEntityHandle Entity,FMassMoveTargetFragment & MoveTarget)
```

[Разбор связанной реализации](symbols-0030.md#sym-29661)

<a id="sym-29693"></a>

## UE::Mass::Crowd::DebugDrawReplicatedAgent

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdBubble.cpp, строка 19 · function

```
void UE::Mass::Crowd::DebugDrawReplicatedAgent(FMassEntityHandle Entity,const FMassEntityManager & EntityManager)
```

AST · строки 19–61

```
21 Объявляет — static const FVector DebugCylinderHeight = FVector(0.f, 0.f, 200.f);
22 Объявляет — static constexpr float DebugCylinderRadius = 50.f;
24 Объявляет — const FMassEntityView EntityView(EntityManager, Entity);
26 Объявляет — const FTransformFragment& TransformFragment = EntityView.GetFragmentData<FTransformFragment>();
27 Объявляет — const FMassNetworkIDFragment& NetworkIDFragment = EntityView.GetFragmentData<FMassNetworkIDFragment>();
29 Объявляет — const FVector& Pos = TransformFragment.GetTransform().GetLocation();
30 Объявляет — const uint32 NetworkID = NetworkIDFragment.NetID.GetValue();
33 Объявляет — const uint32 InitialColor = NetworkID * 20001;
35 Объявляет — const uint8 NetworkIdMod3 = NetworkID % 3;
36 Объявляет — FColor DebugCylinderColor;
39 Если (NetworkIdMod3 == 0)
41   Записывает в DebugCylinderColor значение FColor(InitialColor % 256, InitialColor / 256 % 256, InitialColor / 256 / 256 % 256)
43 Иначе
43   Если (NetworkIdMod3 == 1)
45     Записывает в DebugCylinderColor значение FColor(InitialColor / 256 / 256 % 256, InitialColor % 256, InitialColor / 256 % 256)
47   Иначе
49     Записывает в DebugCylinderColor значение FColor(InitialColor / 256 % 256, InitialColor / 256 / 256 % 256, InitialColor % 256)
52 Объявляет — const UWorld* World = EntityManager.GetWorld();
53 Если (World != nullptr && World->GetNetMode() == NM_Client)
55   Вызывает DrawDebugCylinder(World, Pos, Pos + 0.5f * DebugCylinderHeight, DebugCylinderRadius, /*segments = */24, DebugCylinderColor)
57 Иначе
59   Вызывает DrawDebugCylinder(World, Pos + 0.5f * DebugCylinderHeight, Pos + DebugCylinderHeight, DebugCylinderRadius, /*segments = */24, DebugCylinderColor)
```

<a id="sym-29694"></a>

## FMassCrowdClientBubbleHandler::DebugValidateBubbleOnServer

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdBubble.cpp, строка 66 · function

```
void FMassCrowdClientBubbleHandler::DebugValidateBubbleOnServer()
```

AST · строки 66–90

```
68 Вызывает Super::DebugValidateBubbleOnServer()
70 Ветка препроцессора — #if UE_REPLICATION_COMPILE_SERVER_CODE
71   Если (UE::Mass::Crowd::bDebugReplicationPositions)
73     Объявляет — const FMassEntityManager& EntityManager = Serializer->GetEntityManagerChecked();
76     Объявляет — const int32 MaxAgentsDraw = FMath::Min(UE::Mass::Crowd::MaxAgentsDraw, (*Agents).Num());
78     Цикл — for (int32 Idx = 0; Idx < MaxAgentsDraw; ++Idx)
80       Объявляет — const FCrowdFastArrayItem& CrowdItem = (*Agents)[Idx];
82       Объявляет — const FMassAgentLookupData& LookupData = AgentLookupArray[CrowdItem.GetHandle().GetIndex()];
84       Вызывает check(LookupData.Entity.IsSet())
86       Вызывает UE::Mass::Crowd::DebugDrawReplicatedAgent(LookupData.Entity, EntityManager)
```

<a id="sym-29695"></a>

## FMassCrowdClientBubbleHandler::DebugValidateBubbleOnClient

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdBubble.cpp, строка 94 · function

```
void FMassCrowdClientBubbleHandler::DebugValidateBubbleOnClient()
```

AST · строки 94–119

```
96 Вызывает Super::DebugValidateBubbleOnClient()
98 Если (UE::Mass::Crowd::bDebugReplicationPositions)
100   Объявляет — const FMassEntityManager& EntityManager = Serializer->GetEntityManagerChecked();
102   Объявляет — UMassReplicationSubsystem* ReplicationSubsystem = Serializer->GetReplicationSubsystem();
103   Вызывает check(ReplicationSubsystem)
106   Объявляет — const int32 MaxAgentsDraw = FMath::Min(UE::Mass::Crowd::MaxAgentsDraw, (*Agents).Num());
108   Цикл — for (int32 Idx = 0; Idx < MaxAgentsDraw; ++Idx)
110     Объявляет — const FCrowdFastArrayItem& CrowdItem = (*Agents)[Idx];
112     Объявляет — const FMassReplicationEntityInfo* EntityInfo = ReplicationSubsystem->FindMassEntityInfo(CrowdItem.Agent.GetNetID());
114     Вызывает check(EntityInfo->Entity.IsSet())
116     Вызывает UE::Mass::Crowd::DebugDrawReplicatedAgent(EntityInfo->Entity, EntityManager)
```

<a id="sym-29696"></a>

## FMassCrowdClientBubbleHandler::PostReplicatedAdd

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdBubble.cpp, строка 123 · function

```
void FMassCrowdClientBubbleHandler::PostReplicatedAdd(const TArrayView<int32> AddedIndices,int32 FinalSize)
```

AST · строки 123–152

```
125 Объявляет — auto AddRequirementsForSpawnQuery = [this](FMassEntityQuery& InQuery) { PathHandler.AddRequirementsForSpawnQuery(InQuery); TransformHandler.AddRequirementsForSpawnQuery(InQuery); };
131 Объявляет — auto CacheFragmentViewsForSpawnQuery = [this](FMassExecutionContext& InExecContext) { PathHandler.CacheFragmentViewsForSpawnQuery(InExecContext); TransformHandler.CacheFragmentViewsForSpawnQuery(InExecContext); };
137 Объявляет — auto SetSpawnedEntityData = [this](const FMassEntityView& EntityView, const FReplicatedCrowdAgent& ReplicatedEntity, const int32 EntityIdx) { PathHandler.SetSpawnedEntityData(EntityView, ReplicatedEntity.GetReplicatedPathData(), EntityIdx); TransformHandler.SetSpawnedEntityData(EntityIdx, ReplicatedEntity.GetReplicatedPositionYawData()); };
143 Объявляет — auto SetModifiedEntityData = [this](const FMassEntityView& EntityView, const FReplicatedCrowdAgent& Item) { PostReplicatedChangeEntity(EntityView, Item); };
148 Вызывает PostReplicatedAddHelper(AddedIndices, AddRequirementsForSpawnQuery, CacheFragmentViewsForSpawnQuery, SetSpawnedEntityData, SetModifiedEntityData)
150 Вызывает PathHandler.ClearFragmentViewsForSpawnQuery()
151 Вызывает TransformHandler.ClearFragmentViewsForSpawnQuery()
```

<a id="sym-29697"></a>

## FMassCrowdClientBubbleHandler::PostReplicatedAdd::__anond78cc98d0102

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdBubble.cpp, строка 126 · function

```
FMassCrowdClientBubbleHandler::PostReplicatedAdd::__anond78cc98d0102(FMassEntityQuery& InQuery)
```

Лямбда AST · строки 126–129

```
125 Захват лямбды — [this]
127 Вызывает PathHandler.AddRequirementsForSpawnQuery(InQuery)
128 Вызывает TransformHandler.AddRequirementsForSpawnQuery(InQuery)
```

<a id="sym-29698"></a>

## FMassCrowdClientBubbleHandler::PostReplicatedAdd::__anond78cc98d0202

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdBubble.cpp, строка 132 · function

```
FMassCrowdClientBubbleHandler::PostReplicatedAdd::__anond78cc98d0202(FMassExecutionContext& InExecContext)
```

Лямбда AST · строки 132–135

```
131 Захват лямбды — [this]
133 Вызывает PathHandler.CacheFragmentViewsForSpawnQuery(InExecContext)
134 Вызывает TransformHandler.CacheFragmentViewsForSpawnQuery(InExecContext)
```

<a id="sym-29699"></a>

## FMassCrowdClientBubbleHandler::PostReplicatedAdd::__anond78cc98d0302

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdBubble.cpp, строка 138 · function

```
FMassCrowdClientBubbleHandler::PostReplicatedAdd::__anond78cc98d0302(const FMassEntityView& EntityView, const FReplicatedCrowdAgent& ReplicatedEntity, const int32 EntityIdx)
```

Лямбда AST · строки 138–141

```
137 Захват лямбды — [this]
139 Вызывает PathHandler.SetSpawnedEntityData(EntityView, ReplicatedEntity.GetReplicatedPathData(), EntityIdx)
140 Вызывает TransformHandler.SetSpawnedEntityData(EntityIdx, ReplicatedEntity.GetReplicatedPositionYawData())
```

<a id="sym-29700"></a>

## FMassCrowdClientBubbleHandler::PostReplicatedAdd::__anond78cc98d0402

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdBubble.cpp, строка 144 · function

```
FMassCrowdClientBubbleHandler::PostReplicatedAdd::__anond78cc98d0402(const FMassEntityView& EntityView, const FReplicatedCrowdAgent& Item)
```

Лямбда AST · строки 144–146

```
143 Захват лямбды — [this]
145 Вызывает PostReplicatedChangeEntity(EntityView, Item)
```

<a id="sym-29701"></a>

## FMassCrowdClientBubbleHandler::FMassCrowdClientBubbleHandler::PostReplicatedChange

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdBubble.cpp, строка 156 · function

```
void FMassCrowdClientBubbleHandler::FMassCrowdClientBubbleHandler::PostReplicatedChange(const TArrayView<int32> ChangedIndices,int32 FinalSize)
```

Границы Ctags · строки 156–164

```
158 Объявляет — auto SetModifiedEntityData = [this](const FMassEntityView& EntityView, const FReplicatedCrowdAgent& Item) { PostReplicatedChangeEntity(EntityView, Item); };
163 Вызывает PostReplicatedChangeHelper(ChangedIndices, SetModifiedEntityData)
```

<a id="sym-29702"></a>

## FMassCrowdClientBubbleHandler::FMassCrowdClientBubbleHandler::PostReplicatedChange::__anond78cc98d0502

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdBubble.cpp, строка 159 · function

```
FMassCrowdClientBubbleHandler::FMassCrowdClientBubbleHandler::PostReplicatedChange::__anond78cc98d0502(const FMassEntityView& EntityView, const FReplicatedCrowdAgent& Item)
```

Лямбда AST · строки 159–161

```
158 Захват лямбды — [this]
160 Вызывает PostReplicatedChangeEntity(EntityView, Item)
```

<a id="sym-29703"></a>

## FMassCrowdClientBubbleHandler::PostReplicatedChangeEntity

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdBubble.cpp, строка 168 · function

```
void FMassCrowdClientBubbleHandler::PostReplicatedChangeEntity(const FMassEntityView & EntityView,const FReplicatedCrowdAgent & Item) const
```

AST · строки 168–173

```
170 Вызывает PathHandler.SetModifiedEntityData(EntityView, Item.GetReplicatedPathData())
```

<a id="sym-29704"></a>

## AMassCrowdClientBubbleInfo::AMassCrowdClientBubbleInfo

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdBubble.cpp, строка 176 · function

```
AMassCrowdClientBubbleInfo::AMassCrowdClientBubbleInfo(const FObjectInitializer & ObjectInitializer)
```

AST · строки 176–180

```
177 Инициализирует — : Super(ObjectInitializer)
179 Вызывает Serializers.Add(&CrowdSerializer)
```

<a id="sym-29705"></a>

## AMassCrowdClientBubbleInfo::GetLifetimeReplicatedProps

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdBubble.cpp, строка 182 · function

```
void AMassCrowdClientBubbleInfo::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 182–191

```
184 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
186 Объявляет — FDoRepLifetimeParams SharedParams;
187 Записывает в SharedParams.bIsPushBased значение true
190 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(AMassCrowdClientBubbleInfo, CrowdSerializer, SharedParams)
```

<a id="sym-29706"></a>

## UZoneGraphCloseCrowdLaneTest::OnLaneLocationUpdated

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdLaneClosingTest.cpp, строка 10 · function

```
void UZoneGraphCloseCrowdLaneTest::OnLaneLocationUpdated(const FZoneGraphLaneLocation & PrevLaneLocation,const FZoneGraphLaneLocation & NextLaneLocation)
```

AST · строки 10–30

```
12 Если (CrowdSubsystem == nullptr)
14   Завершает вызов без значения
18 Если (PrevLaneLocation.IsValid() && CrowdSubsystem->HasCrowdDataForZoneGraph(PrevLaneLocation.LaneHandle.DataHandle))
20   Вызывает CrowdSubsystem->SetLaneState(PrevLaneLocation.LaneHandle, PrevLaneState)
23 Если (NextLaneLocation.IsValid() && CrowdSubsystem->HasCrowdDataForZoneGraph(NextLaneLocation.LaneHandle.DataHandle))
25   Записывает в PrevLaneState значение CrowdSubsystem->GetLaneState(NextLaneLocation.LaneHandle)
26   Вызывает CrowdSubsystem->SetLaneState(NextLaneLocation.LaneHandle, LaneState)
29 Записывает в LaneLocation значение NextLaneLocation
```

<a id="sym-29707"></a>

## UZoneGraphCloseCrowdLaneTest::Draw

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdLaneClosingTest.cpp, строка 32 · function

```
void UZoneGraphCloseCrowdLaneTest::Draw(FPrimitiveDrawInterface * PDI) const
```

AST · строки 32–58

```
34 Если (!LaneLocation.IsValid())
36   Завершает вызов без значения
39 Объявляет — const FZoneGraphStorage* Storage = OwnerComponent->GetZoneGraphStorage(LaneLocation.LaneHandle);
40 Если (Storage != nullptr)
42   Объявляет — TArray<FZoneGraphLaneHandle> Lanes;
43   Вызывает Lanes.Push(LaneLocation.LaneHandle)
45   Объявляет — FColor Color = FColor::White;
46   Выбор ветви — switch (LaneState)
48     Ветка ECrowdLaneState::Opened
48       Записывает в Color значение FColor::Emerald
48       Выходит из ближайшего цикла или switch — break;
49     Ветка ECrowdLaneState::Closed
49       Записывает в Color значение FColor::Red
49       Выходит из ближайшего цикла или switch — break;
50     Ветка default
51       Вызывает ensureMsgf(false, TEXT("Unhandled lane state %d"), (int32)LaneState)
52       Выходит из ближайшего цикла или switch — break;
55   Объявляет — static constexpr float LaneLineThickness = 25.0f;
56   Вызывает UE::ZoneGraph::RenderingUtilities::DrawLanes(*Storage, PDI, Lanes, Color, LaneLineThickness)
```

<a id="sym-29708"></a>

## UZoneGraphCloseCrowdLaneTest::OnOwnerSet

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdLaneClosingTest.cpp, строка 60 · function

```
void UZoneGraphCloseCrowdLaneTest::OnOwnerSet()
```

AST · строки 60–69

```
62 Если (OwnerComponent == nullptr)
64   Записывает в CrowdSubsystem значение nullptr
65   Завершает вызов без значения
68 Записывает в CrowdSubsystem значение UWorld::GetSubsystem<UMassCrowdSubsystem>(OwnerComponent->GetWorld())
```

<a id="sym-29709"></a>

## UMassCrowdLaneDataRenderingComponent::OnRegister

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdLaneDataRenderingComponent.cpp, строка 18 · function

```
void UMassCrowdLaneDataRenderingComponent::OnRegister()
```

AST · строки 18–43

```
20 Вызывает Super::OnRegister()
22 Если (GetWorld()->IsGameWorld())
24   Записывает в DebugTextDrawingDelegateHandle значение UDebugDrawService::Register(TEXT("Navigation"), FDebugDrawDelegate::CreateUObject(this, &UMassCrowdLaneDataRenderingComponent::DebugDrawOnCanvas))
27   Если (UMassCrowdSubsystem* MassCrowdSubsystem = UWorld::GetSubsystem<UMassCrowdSubsystem>(GetWorld()))
29     Записывает в OnLaneStateChangedDelegateHandle значение MassCrowdSubsystem->DebugOnMassCrowdLaneStateChanged.AddLambda([this]() { MarkRenderStateDirty(); })
36 Ветка препроцессора — #if WITH_EDITOR
38   Записывает в OnLaneRenderSettingsChangedDelegateHandle значение GetDefault<UMassCrowdSettings>()->OnMassCrowdLaneRenderSettingsChanged.AddLambda([this]() { MarkRenderStateDirty(); })
```

<a id="sym-29710"></a>

## UMassCrowdLaneDataRenderingComponent::OnRegister::__anonf16295cc0102

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdLaneDataRenderingComponent.cpp, строка 30 · function

```
UMassCrowdLaneDataRenderingComponent::OnRegister::__anonf16295cc0102()
```

Лямбда AST · строки 30–32

```
29 Захват лямбды — [this]
31 Вызывает MarkRenderStateDirty()
```

<a id="sym-29711"></a>

## UMassCrowdLaneDataRenderingComponent::OnRegister::__anonf16295cc0202

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdLaneDataRenderingComponent.cpp, строка 39 · function

```
UMassCrowdLaneDataRenderingComponent::OnRegister::__anonf16295cc0202()
```

Лямбда AST · строки 39–41

```
38 Захват лямбды — [this]
40 Вызывает MarkRenderStateDirty()
```

<a id="sym-29712"></a>

## UMassCrowdLaneDataRenderingComponent::OnUnregister

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdLaneDataRenderingComponent.cpp, строка 45 · function

```
void UMassCrowdLaneDataRenderingComponent::OnUnregister()
```

AST · строки 45–59

```
47 Вызывает UDebugDrawService::Unregister(DebugTextDrawingDelegateHandle)
49 Если (UMassCrowdSubsystem* MassCrowdSubsystem = UWorld::GetSubsystem<UMassCrowdSubsystem>(GetWorld()))
51   Вызывает MassCrowdSubsystem->DebugOnMassCrowdLaneStateChanged.Remove(OnLaneStateChangedDelegateHandle)
54 Ветка препроцессора — #if WITH_EDITOR
55   Вызывает GetDefault<UMassCrowdSettings>()->OnMassCrowdLaneDataSettingsChanged.Remove(OnLaneRenderSettingsChangedDelegateHandle)
58 Вызывает Super::OnUnregister()
```

<a id="sym-29713"></a>

## UMassCrowdLaneDataRenderingComponent::CreateSceneProxy

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdLaneDataRenderingComponent.cpp, строка 61 · function

```
FPrimitiveSceneProxy * UMassCrowdLaneDataRenderingComponent::CreateSceneProxy()
```

AST · строки 61–188

```
63 Операция — class FMassCrowdLaneDataSceneProxy final : public FZoneGraphSceneProxy { public: friend class UCrowdLaneDataRenderComponent; virtual SIZE_T GetTypeHash() const override { static size_t UniquePointer; return reinterpret_cast<size_t>(&UniquePointer); } FMassCrowdLaneDataSceneProxy(const UMassCrowdLaneDataRenderingComponent& InComponent, const AZoneGraphData& ZoneGraph) : FZoneGraphSceneProxy(InComponent, ZoneGraph) , Component(&InComponent) { const UZoneGraphSubsystem* ZoneGraphSubsystem = UWorld::GetSubsystem<UZoneGraphSubsystem>(Component->GetWorld()); const UMassCrowdSubsystem* MassCrowdSubsystem = UWorld::GetSubsystem<UMassCrowdSubsystem>(Component->GetWorld()); const UMassCrowdSettings* Settings = GetDefault<UMassCrowdSettings>(); checkf(Settings, TEXT("Settings default object is always expected to be valid")); // The subsystems could be removed during world tear down if (ZoneGraphSubsystem == nullptr || MassCrowdSubsystem == nullptr) { return; } const FZoneGraphStorage& Storage = ZoneGraph.GetStorage(); // Make sure we still have lane data since we can end up here when Crowd subsystem has already been torn down. if (!MassCrowdSubsystem->HasCrowdDataForZoneGraph(Storage.DataHandle)) { return; } // Nothing to render if none of these options are enabled if (!(Settings->bDisplayStates || Settings->bDisplayDensities)) { return; } const FZoneGraphTag CrowdTag = Settings->CrowdTag; const float LaneThickness = Settings->LaneBaseLineThickness; const float IntersectionLaneThickness = Settings->IntersectionLaneScaleFactor * LaneThickness; const FVector Offset(0.f, 0.f, Settings->LaneRenderZOffset); const float LaneDensityThickness = Settings->LaneDensityScaleFactor * LaneThickness; const float IntersectionLaneDensityThickness = Settings->LaneDensityScaleFactor * IntersectionLaneThickness; const FVector LaneDensityOffset = 0.9f * Offset; auto AddLinesForLane = [this](const FZoneGraphStorage& Storage, const FZoneLaneData& Lane, const FColor Color, const float LineThickness, const FVector& Offset) { const FVector OffsetZ(0.f, 0.f, 0.1f); FVector PrevPoint = Storage.LanePoints[Lane.PointsBegin] + Offset; for (int32 PointIdx = Lane.PointsBegin + 1; PointIdx < Lane.PointsEnd; PointIdx++) { const FVector Point = Storage.LanePoints[PointIdx] + Offset; Lines.Add(FDebugRenderSceneProxy::FDebugLine(PrevPoint + OffsetZ, Point + OffsetZ, Color, LineThickness)); PrevPoint = Point; } }; for (int i = 0; i < Storage.Zones.Num(); i++) { const FZoneData& Zone = Storage.Zones[i]; for (int32 LaneIndex = Zone.LanesBegin; LaneIndex < Zone.LanesEnd; ++LaneIndex) { const FZoneLaneData& Lane = Storage.Lanes[LaneIndex]; // Render only lanes used by the crowd if (!Lane.Tags.Contains(CrowdTag)) { continue; } const FZoneGraphLaneHandle LaneHandle(LaneIndex, Storage.DataHandle); const FCrowdBranchingLaneData* BranchingLaneData = MassCrowdSubsystem->GetCrowdBranchingLaneData(LaneHandle); const bool bIsBranchingLane = BranchingLaneData != nullptr; // states if (Settings->bDisplayStates) { TOptional<FZoneGraphCrowdLaneData> LaneData = MassCrowdSubsystem->GetCrowdLaneData(LaneHandle); const bool bIsOpened = LaneData.IsSet() ? LaneData.GetValue().GetState() == ECrowdLaneState::Opened : true; AddLinesForLane(Storage, Lane, bIsOpened ? Settings->OpenedLaneColor : Settings->ClosedLaneColor, bIsBranchingLane ? IntersectionLaneThickness : LaneThickness, Offset); } // densities if (Settings->bDisplayDensities) { const FZoneGraphTagMask& LaneTagMask = Storage.Lanes[LaneHandle.Index].Tags; const uint32 LaneMask = LaneTagMask.GetValue(); const FZoneGraphTagMask LaneDensityMask(bIsBranchingLane ? BranchingLaneData->DensityMask : (LaneMask & MassCrowdSubsystem->GetDensityMask().GetValue())); if (LaneDensityMask.GetValue()) { const FMassCrowdLaneDensityDesc* Descriptor = Settings->GetLaneDensities().FindByPredicate( [LaneDensityMask](const FMassCrowdLaneDensityDesc& Desc){ return LaneDensityMask.Contains(Desc.Tag);}); if (Descriptor != nullptr) { AddLinesForLane(Storage, Lane, Descriptor->RenderColor, bIsBranchingLane ? IntersectionLaneDensityThickness : LaneDensityThickness, LaneDensityOffset); } } } } } } virtual FPrimitiveViewRelevance GetViewRelevance(const FSceneView* View) const override { // Disable dependency on Navigation show flag FGuardValue_Bitfield(const_cast<FSceneViewFamily*>(View->Family)->EngineShowFlags.Navigation, true); return FZoneGraphSceneProxy::GetViewRelevance(View); } private: const UMassCrowdLaneDataRenderingComponent* Component; }
186 Объявляет — AZoneGraphData* ZoneGraph = Cast<AZoneGraphData>(GetOwner());
187 Возвращает ZoneGraph ? new FMassCrowdLaneDataSceneProxy(*this, *ZoneGraph) : nullptr
```

<a id="sym-29714"></a>

## UMassCrowdLaneDataRenderingComponent::CreateSceneProxy::FMassCrowdLaneDataSceneProxy::GetTypeHash

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdLaneDataRenderingComponent.cpp, строка 68 · function

```
SIZE_T UMassCrowdLaneDataRenderingComponent::CreateSceneProxy::FMassCrowdLaneDataSceneProxy::GetTypeHash() const
```

AST · строки 68–72

```
70 Объявляет — static size_t UniquePointer;
71 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-29715"></a>

## UMassCrowdLaneDataRenderingComponent::CreateSceneProxy::FMassCrowdLaneDataSceneProxy::FMassCrowdLaneDataSceneProxy

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdLaneDataRenderingComponent.cpp, строка 74 · function

```
UMassCrowdLaneDataRenderingComponent::CreateSceneProxy::FMassCrowdLaneDataSceneProxy::FMassCrowdLaneDataSceneProxy(const UMassCrowdLaneDataRenderingComponent & InComponent,const AZoneGraphData & ZoneGraph)
```

AST · строки 74–173

```
75 Инициализирует — : FZoneGraphSceneProxy(InComponent, ZoneGraph) , Component(&InComponent)
78 Объявляет — const UZoneGraphSubsystem* ZoneGraphSubsystem = UWorld::GetSubsystem<UZoneGraphSubsystem>(Component->GetWorld());
79 Объявляет — const UMassCrowdSubsystem* MassCrowdSubsystem = UWorld::GetSubsystem<UMassCrowdSubsystem>(Component->GetWorld());
80 Объявляет — const UMassCrowdSettings* Settings = GetDefault<UMassCrowdSettings>();
81 Вызывает checkf(Settings, TEXT("Settings default object is always expected to be valid"))
84 Если (ZoneGraphSubsystem == nullptr || MassCrowdSubsystem == nullptr)
86   Завершает вызов без значения
89 Объявляет — const FZoneGraphStorage& Storage = ZoneGraph.GetStorage();
91 Если (!MassCrowdSubsystem->HasCrowdDataForZoneGraph(Storage.DataHandle))
93   Завершает вызов без значения
97 Если (!(Settings->bDisplayStates || Settings->bDisplayDensities))
99   Завершает вызов без значения
102 Объявляет — const FZoneGraphTag CrowdTag = Settings->CrowdTag;
103 Объявляет — const float LaneThickness = Settings->LaneBaseLineThickness;
104 Объявляет — const float IntersectionLaneThickness = Settings->IntersectionLaneScaleFactor * LaneThickness;
105 Объявляет — const FVector Offset(0.f, 0.f, Settings->LaneRenderZOffset);
107 Объявляет — const float LaneDensityThickness = Settings->LaneDensityScaleFactor * LaneThickness;
108 Объявляет — const float IntersectionLaneDensityThickness = Settings->LaneDensityScaleFactor * IntersectionLaneThickness;
109 Объявляет — const FVector LaneDensityOffset = 0.9f * Offset;
111 Объявляет — auto AddLinesForLane = [this](const FZoneGraphStorage& Storage, const FZoneLaneData& Lane, const FColor Color, const float LineThickness, const FVector& Offset) { const FVector OffsetZ(0.f, 0.f, 0.1f); FVector PrevPoint = Storage.LanePoints[Lane.PointsBegin] + Offset; for (int32 PointIdx = Lane.PointsBegin + 1; PointIdx < Lane.PointsEnd; PointIdx++) { const FVector Point = Storage.LanePoints[PointIdx] + Offset; Lines.Add(FDebugRenderSceneProxy::FDebugLine(PrevPoint + OffsetZ, Point + OffsetZ, Color, LineThickness)); PrevPoint = Point; } };
123 Цикл — for (int i = 0; i < Storage.Zones.Num(); i++)
125   Объявляет — const FZoneData& Zone = Storage.Zones[i];
127   Цикл — for (int32 LaneIndex = Zone.LanesBegin; LaneIndex < Zone.LanesEnd; ++LaneIndex)
129     Объявляет — const FZoneLaneData& Lane = Storage.Lanes[LaneIndex];
131     Если (!Lane.Tags.Contains(CrowdTag))
133       Переходит к следующей итерации — continue;
136     Объявляет — const FZoneGraphLaneHandle LaneHandle(LaneIndex, Storage.DataHandle);
137     Объявляет — const FCrowdBranchingLaneData* BranchingLaneData = MassCrowdSubsystem->GetCrowdBranchingLaneData(LaneHandle);
138     Объявляет — const bool bIsBranchingLane = BranchingLaneData != nullptr;
141     Если (Settings->bDisplayStates)
143       Объявляет — TOptional<FZoneGraphCrowdLaneData> LaneData = MassCrowdSubsystem->GetCrowdLaneData(LaneHandle);
144       Объявляет — const bool bIsOpened = LaneData.IsSet() ? LaneData.GetValue().GetState() == ECrowdLaneState::Opened : true;
146       Вызывает AddLinesForLane(Storage, Lane, bIsOpened ? Settings->OpenedLaneColor : Settings->ClosedLaneColor, bIsBranchingLane ? IntersectionLaneThickness : LaneThickness, Offset)
152     Если (Settings->bDisplayDensities)
154       Объявляет — const FZoneGraphTagMask& LaneTagMask = Storage.Lanes[LaneHandle.Index].Tags;
155       Объявляет — const uint32 LaneMask = LaneTagMask.GetValue();
156       Объявляет — const FZoneGraphTagMask LaneDensityMask(bIsBranchingLane ? BranchingLaneData->DensityMask : (LaneMask & MassCrowdSubsystem->GetDensityMask().GetValue()));
158       Если (LaneDensityMask.GetValue())
160         Объявляет — const FMassCrowdLaneDensityDesc* Descriptor = Settings->GetLaneDensities().FindByPredicate( [LaneDensityMask](const FMassCrowdLaneDensityDesc& Desc){ return LaneDensityMask.Contains(Desc.Tag);});
163         Если (Descriptor != nullptr)
165           Вызывает AddLinesForLane(Storage, Lane, Descriptor->RenderColor, bIsBranchingLane ? IntersectionLaneDensityThickness : LaneDensityThickness, LaneDensityOffset)
```

<a id="sym-29716"></a>

## UMassCrowdLaneDataRenderingComponent::CreateSceneProxy::FMassCrowdLaneDataSceneProxy::FMassCrowdLaneDataSceneProxy::__anonf16295cc0302

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdLaneDataRenderingComponent.cpp, строка 112 · function

```
UMassCrowdLaneDataRenderingComponent::CreateSceneProxy::FMassCrowdLaneDataSceneProxy::FMassCrowdLaneDataSceneProxy::__anonf16295cc0302(const FZoneGraphStorage& Storage, const FZoneLaneData& Lane, const FColor Color, const float LineThickness, const FVector& Offset)
```

Лямбда AST · строки 112–121

```
111 Захват лямбды — [this]
113 Объявляет — const FVector OffsetZ(0.f, 0.f, 0.1f);
114 Объявляет — FVector PrevPoint = Storage.LanePoints[Lane.PointsBegin] + Offset;
115 Цикл — for (int32 PointIdx = Lane.PointsBegin + 1; PointIdx < Lane.PointsEnd; PointIdx++)
117   Объявляет — const FVector Point = Storage.LanePoints[PointIdx] + Offset;
118   Вызывает Lines.Add(FDebugRenderSceneProxy::FDebugLine(PrevPoint + OffsetZ, Point + OffsetZ, Color, LineThickness))
119   Записывает в PrevPoint значение Point
```

<a id="sym-29717"></a>

## UMassCrowdLaneDataRenderingComponent::CreateSceneProxy::FMassCrowdLaneDataSceneProxy::FMassCrowdLaneDataSceneProxy::__anonf16295cc0402

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdLaneDataRenderingComponent.cpp, строка 161 · function

```
UMassCrowdLaneDataRenderingComponent::CreateSceneProxy::FMassCrowdLaneDataSceneProxy::FMassCrowdLaneDataSceneProxy::__anonf16295cc0402(const FMassCrowdLaneDensityDesc& Desc)
```

Лямбда AST · строки 161–161

```
161 Захват лямбды — [LaneDensityMask]
161 Возвращает LaneDensityMask.Contains(Desc.Tag)
```

<a id="sym-29718"></a>

## UMassCrowdLaneDataRenderingComponent::CreateSceneProxy::FMassCrowdLaneDataSceneProxy::GetViewRelevance

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdLaneDataRenderingComponent.cpp, строка 175 · function

```
FPrimitiveViewRelevance UMassCrowdLaneDataRenderingComponent::CreateSceneProxy::FMassCrowdLaneDataSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 175–180

```
178 Вызывает FGuardValue_Bitfield(const_cast<FSceneViewFamily*>(View->Family)->EngineShowFlags.Navigation, true)
179 Возвращает FZoneGraphSceneProxy::GetViewRelevance(View)
```

<a id="sym-29719"></a>

## UMassCrowdLaneDataRenderingComponent::CalcBounds

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdLaneDataRenderingComponent.cpp, строка 190 · function

```
FBoxSphereBounds UMassCrowdLaneDataRenderingComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 190–194

```
192 Объявляет — const AZoneGraphData* ZoneGraphData = Cast<AZoneGraphData>(GetOwner());
193 Возвращает FBoxSphereBounds(ZoneGraphData != nullptr ? ZoneGraphData->GetBounds() : FBox(ForceInit))
```

<a id="sym-29720"></a>

## UMassCrowdLaneDataRenderingComponent::DebugDrawOnCanvas

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdLaneDataRenderingComponent.cpp, строка 196 · function

```
void UMassCrowdLaneDataRenderingComponent::DebugDrawOnCanvas(UCanvas * Canvas,APlayerController *) const
```

AST · строки 196–276

```
198 Объявляет — const UMassCrowdSubsystem* MassCrowdSubsystem = UWorld::GetSubsystem<UMassCrowdSubsystem>(GetWorld());
200 Если (MassCrowdSubsystem == nullptr)
202   Завершает вызов без значения
205 Объявляет — const UMassCrowdSettings* Settings = GetDefault<UMassCrowdSettings>();
206 Вызывает checkf(Settings, TEXT("Settings default object is always expected to be valid"))
207 Если (!Settings->bDisplayTrackingData)
209   Завершает вызов без значения
212 Объявляет — const AZoneGraphData* ZoneGraphData = Cast<AZoneGraphData>(GetOwner());
213 Объявляет — const FZoneGraphStorage& ZoneStorage = ZoneGraphData->GetStorage();
216 Если (!MassCrowdSubsystem->HasCrowdDataForZoneGraph(ZoneStorage.DataHandle))
218   Завершает вызов без значения
221 Объявляет — const FSceneView* View = Canvas->SceneView;
222 Объявляет — TGuardValue<FColor> ColorGuard(Canvas->DrawColor, FColor::White);
223 Объявляет — const UFont* Font = GEngine->GetSmallFont();
224 Объявляет — const FZoneGraphTag CrowdTag = Settings->CrowdTag;
227 Объявляет — const float MaxDrawDistance = CachedMaxDrawDistance > 0 ? CachedMaxDrawDistance : FLT_MAX;
228 Объявляет — const FZoneGraphSceneProxy::FDrawDistances Distances = FZoneGraphSceneProxy::GetDrawDistances(MinDrawDistance, MaxDrawDistance);
229 Объявляет — const FVector Origin = View->ViewMatrices.GetViewOrigin();
231 Перебор — for (const FZoneData& Zone : ZoneStorage.Zones)
233   Объявляет — const FZoneGraphSceneProxy::FZoneVisibility DrawInfo = FZoneGraphSceneProxy::CalculateZoneVisibility(Distances, Origin, Zone.Bounds.GetCenter());
234   Если (!DrawInfo.bVisible || !DrawInfo.bDetailsVisible)
236     Переходит к следующей итерации — continue;
239   Цикл — for (int32 LaneIdx = Zone.LanesBegin; LaneIdx < Zone.LanesEnd; LaneIdx++)
241     Объявляет — const FZoneLaneData& Lane = ZoneStorage.Lanes[LaneIdx];
243     Если (!Lane.Tags.Contains(CrowdTag))
245       Переходит к следующей итерации — continue;
248     Объявляет — const FZoneGraphLaneHandle LaneHandle(LaneIdx, ZoneStorage.DataHandle);
249     Объявляет — const FCrowdWaitAreaData* WaitAreaData = MassCrowdSubsystem->GetCrowdWaitingAreaData(LaneHandle);
250     Объявляет — const FCrowdTrackingLaneData* TrackingLaneData = MassCrowdSubsystem->GetCrowdTrackingLaneData(LaneHandle);
251     Если (WaitAreaData == nullptr && TrackingLaneData == nullptr)
253       Переходит к следующей итерации — continue;
255     Вызывает checkf(TrackingLaneData != nullptr, TEXT("Tracking can exist without wait area data but not the opposite"))
257     Объявляет — FZoneGraphLaneLocation CenterLoc;
258     Вызывает UE::ZoneGraph::Query::CalculateLocationAlongLaneFromRatio(ZoneStorage, LaneIdx, 0.5f, CenterLoc)
259     Объявляет — const FVector Location = FVector(GetComponentTransform().TransformPosition(CenterLoc.Position));
260     Объявляет — const FVector ScreenLoc = Canvas->Project(Location);
262     Если (WaitAreaData != nullptr)
264       Вызывает Canvas->DrawText(Font, FString::Printf(TEXT("        %d/%d"), TrackingLaneData->NumEntitiesOnLane, WaitAreaData->GetNumSlots()) , FloatCastChecked<float>(ScreenLoc.X, UE::LWC::DefaultFloatPrecision) , FloatCastChecked<float>(ScreenLoc.Y, UE::LWC::DefaultFloatPrecision))
268     Иначе
270       Вызывает Canvas->DrawText(Font, FString::Printf(TEXT(" %d"), TrackingLaneData->NumEntitiesOnLane) , FloatCastChecked<float>(ScreenLoc.X, UE::LWC::DefaultFloatPrecision) , FloatCastChecked<float>(ScreenLoc.Y, UE::LWC::DefaultFloatPrecision))
```

<a id="sym-29721"></a>

## UMassCrowdMemberTrait::BuildTemplate

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdMemberTrait.cpp, строка 9 · function

```
void UMassCrowdMemberTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

AST · строки 9–13

```
11 Вызывает BuildContext.AddTag<FMassCrowdTag>()
12 Вызывает BuildContext.AddFragment<FMassCrowdLaneTrackingFragment>()
```

<a id="sym-29722"></a>

## FMassCrowdModule::StartupModule

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdModule.cpp, строка 8 · prototype

```
void FMassCrowdModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-29723"></a>

## FMassCrowdModule::ShutdownModule

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdModule.cpp, строка 9 · prototype

```
void FMassCrowdModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0030.md#sym-29725)

<a id="sym-29724"></a>

## IMPLEMENT_MODULE

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdModule.cpp, строка 12 · function

```
IMPLEMENT_MODULE(IMassCrowdModule,MassCrowd)
```

Границы Ctags · строки 12–17

```
15 Пустое тело функции.
```

<a id="sym-29725"></a>

## FMassCrowdModule::ShutdownModule

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdModule.cpp, строка 19 · function

```
void FMassCrowdModule::ShutdownModule()
```

AST · строки 19–23

```
20 Пустое тело функции.
```

<a id="sym-29726"></a>

## UMassCrowdLaneTrackingSignalProcessor::UMassCrowdLaneTrackingSignalProcessor

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdNavigationProcessor.cpp, строка 23 · function

```
UMassCrowdLaneTrackingSignalProcessor::UMassCrowdLaneTrackingSignalProcessor()
```

Передаёт управление ExecutionOrder.ExecuteBefore.Add с аргументами UE::Mass::ProcessorGroupNames::Behavior. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает ExecutionOrder.ExecuteBefore.Add(UE::Mass::ProcessorGroupNames::Behavior)
```

<a id="sym-29727"></a>

## UMassCrowdLaneTrackingSignalProcessor::ConfigureQueries

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdNavigationProcessor.cpp, строка 28 · function

```
void UMassCrowdLaneTrackingSignalProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 28–34

```
30 Вызывает EntityQuery.AddTagRequirement<FMassCrowdTag>(EMassFragmentPresence::All)
31 Вызывает EntityQuery.AddRequirement<FMassCrowdLaneTrackingFragment>(EMassFragmentAccess::ReadWrite)
32 Вызывает EntityQuery.AddRequirement<FMassZoneGraphLaneLocationFragment>(EMassFragmentAccess::ReadOnly)
33 Вызывает EntityQuery.AddSubsystemRequirement<UMassCrowdSubsystem>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-29728"></a>

## UMassCrowdLaneTrackingSignalProcessor::InitializeInternal

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdNavigationProcessor.cpp, строка 36 · function

```
void UMassCrowdLaneTrackingSignalProcessor::InitializeInternal(UObject & Owner,const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 36–42

```
38 Вызывает Super::InitializeInternal(Owner, EntityManager)
40 Объявляет — UMassSignalSubsystem* SignalSubsystem = UWorld::GetSubsystem<UMassSignalSubsystem>(Owner.GetWorld());
41 Вызывает SubscribeToSignal(*SignalSubsystem, UE::Mass::Signals::CurrentLaneChanged)
```

<a id="sym-29729"></a>

## UMassCrowdLaneTrackingSignalProcessor::SignalEntities

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdNavigationProcessor.cpp, строка 44 · function

```
void UMassCrowdLaneTrackingSignalProcessor::SignalEntities(FMassEntityManager & EntityManager,FMassExecutionContext & Context,FMassSignalNameLookup &)
```

AST · строки 44–63

```
46 Вызывает EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { UMassCrowdSubsystem& MassCrowdSubsystem = Context.GetMutableSubsystemChecked<UMassCrowdSubsystem>(); const TConstArrayView<FMassZoneGraphLaneLocationFragment> LaneLocationList = Context.GetFragmentView<FMassZoneGraphLaneLocationFragment>(); const TArrayView<FMassCrowdLaneTrackingFragment> LaneTrackingList = Context.GetMutableFragmentView<FMassCrowdLaneTrackingFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { const FMassZoneGraphLaneLocationFragment& LaneLocation = LaneLocationList[EntityIt]; FMassCrowdLaneTrackingFragment& LaneTracking = LaneTrackingList[EntityIt]; if (LaneTracking.TrackedLaneHandle != LaneLocation.LaneHandle) { MassCrowdSubsystem.OnEntityLaneChanged(Context.GetEntity(EntityIt), LaneTracking.TrackedLaneHandle, LaneLocation.LaneHandle); LaneTracking.TrackedLaneHandle = LaneLocation.LaneHandle; } } })
```

<a id="sym-29730"></a>

## UMassCrowdLaneTrackingSignalProcessor::SignalEntities::__anonffc31af10102

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdNavigationProcessor.cpp, строка 47 · function

```
UMassCrowdLaneTrackingSignalProcessor::SignalEntities::__anonffc31af10102(FMassExecutionContext& Context)
```

Лямбда AST · строки 47–62

```
46 Захват лямбды — [this]
48 Объявляет — UMassCrowdSubsystem& MassCrowdSubsystem = Context.GetMutableSubsystemChecked<UMassCrowdSubsystem>();
49 Объявляет — const TConstArrayView<FMassZoneGraphLaneLocationFragment> LaneLocationList = Context.GetFragmentView<FMassZoneGraphLaneLocationFragment>();
50 Объявляет — const TArrayView<FMassCrowdLaneTrackingFragment> LaneTrackingList = Context.GetMutableFragmentView<FMassCrowdLaneTrackingFragment>();
52 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
54   Объявляет — const FMassZoneGraphLaneLocationFragment& LaneLocation = LaneLocationList[EntityIt];
55   Объявляет — FMassCrowdLaneTrackingFragment& LaneTracking = LaneTrackingList[EntityIt];
56   Если (LaneTracking.TrackedLaneHandle != LaneLocation.LaneHandle)
58     Вызывает MassCrowdSubsystem.OnEntityLaneChanged(Context.GetEntity(EntityIt), LaneTracking.TrackedLaneHandle, LaneLocation.LaneHandle)
59     Записывает в LaneTracking.TrackedLaneHandle значение LaneLocation.LaneHandle
```

<a id="sym-29731"></a>

## UMassCrowdLaneTrackingDestructor::UMassCrowdLaneTrackingDestructor

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdNavigationProcessor.cpp, строка 68 · function

```
UMassCrowdLaneTrackingDestructor::UMassCrowdLaneTrackingDestructor()
```

AST · строки 68–74

```
69 Инициализирует — : EntityQuery(*this)
71 Записывает в ExecutionFlags значение (int32)(EProcessorExecutionFlags::Standalone | EProcessorExecutionFlags::Server)
72 Вызывает ObservedTypes.Add(FMassCrowdLaneTrackingFragment::StaticStruct())
73 Записывает в ObservedOperations значение EMassObservedOperationFlags::Remove
```

<a id="sym-29732"></a>

## UMassCrowdLaneTrackingDestructor::ConfigureQueries

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdNavigationProcessor.cpp, строка 76 · function

```
void UMassCrowdLaneTrackingDestructor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 76–81

```
78 Вызывает EntityQuery.AddTagRequirement<FMassCrowdTag>(EMassFragmentPresence::All)
79 Вызывает EntityQuery.AddRequirement<FMassCrowdLaneTrackingFragment>(EMassFragmentAccess::ReadOnly)
80 Вызывает EntityQuery.AddSubsystemRequirement<UMassCrowdSubsystem>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-29733"></a>

## UMassCrowdLaneTrackingDestructor::Execute

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdNavigationProcessor.cpp, строка 83 · function

```
void UMassCrowdLaneTrackingDestructor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 83–99

```
85 Вызывает EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { UMassCrowdSubsystem& MassCrowdSubsystem = Context.GetMutableSubsystemChecked<UMassCrowdSubsystem>(); const TConstArrayView<FMassCrowdLaneTrackingFragment> LaneTrackingList = Context.GetFragmentView<FMassCrowdLaneTrackingFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { const FMassCrowdLaneTrackingFragment& LaneTracking = LaneTrackingList[EntityIt]; if (LaneTracking.TrackedLaneHandle.IsValid()) { MassCrowdSubsystem.OnEntityLaneChanged(Context.GetEntity(EntityIt), LaneTracking.TrackedLaneHandle, FZoneGraphLaneHandle()); } } })
```

<a id="sym-29734"></a>

## UMassCrowdLaneTrackingDestructor::Execute::__anonffc31af10202

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdNavigationProcessor.cpp, строка 86 · function

```
UMassCrowdLaneTrackingDestructor::Execute::__anonffc31af10202(FMassExecutionContext& Context)
```

Лямбда AST · строки 86–98

```
85 Захват лямбды — [this]
87 Объявляет — UMassCrowdSubsystem& MassCrowdSubsystem = Context.GetMutableSubsystemChecked<UMassCrowdSubsystem>();
88 Объявляет — const TConstArrayView<FMassCrowdLaneTrackingFragment> LaneTrackingList = Context.GetFragmentView<FMassCrowdLaneTrackingFragment>();
90 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
92   Объявляет — const FMassCrowdLaneTrackingFragment& LaneTracking = LaneTrackingList[EntityIt];
93   Если (LaneTracking.TrackedLaneHandle.IsValid())
95     Вызывает MassCrowdSubsystem.OnEntityLaneChanged(Context.GetEntity(EntityIt), LaneTracking.TrackedLaneHandle, FZoneGraphLaneHandle())
```

<a id="sym-29735"></a>

## UMassCrowdDynamicObstacleProcessor::UMassCrowdDynamicObstacleProcessor

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdNavigationProcessor.cpp, строка 105 · function

```
UMassCrowdDynamicObstacleProcessor::UMassCrowdDynamicObstacleProcessor()
```

AST · строки 105–111

```
106 Инициализирует — : EntityQuery_Conditional(*this)
108 Записывает в bAutoRegisterWithProcessingPhases значение true
110 Вызывает ExecutionOrder.ExecuteBefore.Add(UE::Mass::ProcessorGroupNames::UpdateAnnotationTags)
```

<a id="sym-29736"></a>

## UMassCrowdDynamicObstacleProcessor::InitializeInternal

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdNavigationProcessor.cpp, строка 113 · function

```
void UMassCrowdDynamicObstacleProcessor::InitializeInternal(UObject & Owner,const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 113–119

```
115 Вызывает Super::InitializeInternal(Owner, EntityManager)
117 Записывает в ZoneGraphAnnotationSubsystem значение UWorld::GetSubsystem<UZoneGraphAnnotationSubsystem>(Owner.GetWorld())
118 Вызывает checkf(ZoneGraphAnnotationSubsystem != nullptr, TEXT("UZoneGraphAnnotationSubsystem is mandatory when using this processor."))
```

<a id="sym-29737"></a>

## UMassCrowdDynamicObstacleProcessor::ConfigureQueries

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdNavigationProcessor.cpp, строка 121 · function

```
void UMassCrowdDynamicObstacleProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 121–130

```
123 Вызывает EntityQuery_Conditional.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
124 Вызывает EntityQuery_Conditional.AddRequirement<FMassVelocityFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
125 Вызывает EntityQuery_Conditional.AddRequirement<FAgentRadiusFragment>(EMassFragmentAccess::ReadOnly)
126 Вызывает EntityQuery_Conditional.AddRequirement<FMassCrowdObstacleFragment>(EMassFragmentAccess::ReadWrite)
127 Вызывает EntityQuery_Conditional.AddRequirement<FMassSimulationVariableTickFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
128 Вызывает EntityQuery_Conditional.AddChunkRequirement<FMassSimulationVariableTickChunkFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
129 Вызывает EntityQuery_Conditional.SetChunkFilter(&FMassSimulationVariableTickChunkFragment::ShouldTickChunkThisFrame)
```

<a id="sym-29738"></a>

## UMassCrowdDynamicObstacleProcessor::Execute

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdNavigationProcessor.cpp, строка 132 · function

```
void UMassCrowdDynamicObstacleProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 132–222

```
134 Объявляет — UWorld* World = EntityManager.GetWorld();
135 Объявляет — const UMassCrowdSettings* CrowdSettings = GetDefault<UMassCrowdSettings>();
136 Вызывает checkf(CrowdSettings, TEXT("Settings default object is always expected to be valid"))
138 Вызывает EntityQuery_Conditional.ForEachEntityChunk(Context, [this, World, CrowdSettings](FMassExecutionContext& Context) { const TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>(); const TConstArrayView<FMassVelocityFragment> VelocityList = Context.GetFragmentView<FMassVelocityFragment>(); const TConstArrayView<FAgentRadiusFragment> RadiusList = Context.GetFragmentView<FAgentRadiusFragment>(); const TArrayView<FMassCrowdObstacleFragment> ObstacleDataList = Context.GetMutableFragmentView<FMassCrowdObstacleFragment>(); const TConstArrayView<FMassSimulationVariableTickFragment> SimVariableTickList = Context.GetFragmentView<FMassSimulationVariableTickFragment>(); const bool bHasVelocity = VelocityList.Num() > 0; const bool bHasVariableTick = (SimVariableTickList.Num() > 0); const float WorldDeltaTime = Context.GetDeltaTimeSeconds(); const float ObstacleMovingDistanceTolerance = CrowdSettings->ObstacleMovingDistanceTolerance; const float ObstacleStoppingSpeedTolerance = CrowdSettings->ObstacleStoppingSpeedTolerance; const float ObstacleTimeToStop = CrowdSettings->ObstacleTimeToStop; const float ObstacleEffectRadius = CrowdSettings->ObstacleEffectRadius; for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { // @todo: limit update frequency, this does not need to occur every frame const FVector Position = LocationList[EntityIt].GetTransform().GetLocation(); const float Radius = RadiusList[EntityIt].Radius; FMassCrowdObstacleFragment& Obstacle = ObstacleDataList[EntityIt]; const float DeltaTime = FMath::Max(KINDA_SMALL_NUMBER, bHasVariableTick ? SimVariableTickList[EntityIt].DeltaTime : WorldDeltaTime); UE_VLOG_LOCATION(this, LogMassNavigationObstacle, Display, Position, Radius, Obstacle.bIsMoving ? FColor::Green : FColor::Red, TEXT("")); if (Obstacle.bIsMoving) { // Calculate current speed based on velocity or last known position. const FVector::FReal CurrentSpeed = bHasVelocity ? VelocityList[EntityIt].Value.Length() : (FVector::Dist(Position, Obstacle.LastPosition) / DeltaTime); // Update position while moving, the stop logic will use the last position while check if the obstacles moves again. Obstacle.LastPosition = Position; // Keep track how long the obstacle has been almost stationary. if (CurrentSpeed < ObstacleStoppingSpeedTolerance) { Obstacle.TimeSinceStopped += DeltaTime; } else { Obstacle.TimeSinceStopped = 0.0f; } // If the obstacle has been almost stationary for a while, mark it as obstacle. if (Obstacle.TimeSinceStopped > ObstacleTimeToStop) { ensureMsgf(Obstacle.LaneObstacleID.IsValid() == false, TEXT("Obstacle should not have been set.")); Obstacle.bIsMoving = false; Obstacle.LaneObstacleID = FMassLaneObstacleID::GetNextUniqueID(); // Add an obstacle disturbance. FZoneGraphObstacleDisturbanceArea Disturbance; Disturbance.Position = Obstacle.LastPosition; Disturbance.Radius = ObstacleEffectRadius; Disturbance.ObstacleRadius = Radius; Disturbance.ObstacleID = Obstacle.LaneObstacleID; Disturbance.Action = EZoneGraphObstacleDisturbanceAreaAction::Add; ZoneGraphAnnotationSubsystem->SendEvent(Disturbance); } } else { Obstacle.TimeSinceStopped += DeltaTime; // If the obstacle moves outside movement tolerance, mark it as moving, and remove it as obstacle. if (FVector::Dist(Position, Obstacle.LastPosition) > ObstacleMovingDistanceTolerance) { ensureMsgf(Obstacle.LaneObstacleID.IsValid(), TEXT("Obstacle should have been set.")); FZoneGraphObstacleDisturbanceArea Disturbance; Disturbance.ObstacleID = Obstacle.LaneObstacleID; Disturbance.Action = EZoneGraphObstacleDisturbanceAreaAction::Remove; ZoneGraphAnnotationSubsystem->SendEvent(Disturbance); Obstacle.bIsMoving = true; Obstacle.TimeSinceStopped = 0.0f; Obstacle.LaneObstacleID = FMassLaneObstacleID(); } } } })
```

<a id="sym-29739"></a>

## UMassCrowdDynamicObstacleProcessor::Execute::__anonffc31af10302

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdNavigationProcessor.cpp, строка 139 · function

```
UMassCrowdDynamicObstacleProcessor::Execute::__anonffc31af10302(FMassExecutionContext& Context)
```

Лямбда AST · строки 139–221

```
138 Захват лямбды — [this, World, CrowdSettings]
140 Объявляет — const TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>();
141 Объявляет — const TConstArrayView<FMassVelocityFragment> VelocityList = Context.GetFragmentView<FMassVelocityFragment>();
142 Объявляет — const TConstArrayView<FAgentRadiusFragment> RadiusList = Context.GetFragmentView<FAgentRadiusFragment>();
143 Объявляет — const TArrayView<FMassCrowdObstacleFragment> ObstacleDataList = Context.GetMutableFragmentView<FMassCrowdObstacleFragment>();
144 Объявляет — const TConstArrayView<FMassSimulationVariableTickFragment> SimVariableTickList = Context.GetFragmentView<FMassSimulationVariableTickFragment>();
146 Объявляет — const bool bHasVelocity = VelocityList.Num() > 0;
147 Объявляет — const bool bHasVariableTick = (SimVariableTickList.Num() > 0);
148 Объявляет — const float WorldDeltaTime = Context.GetDeltaTimeSeconds();
150 Объявляет — const float ObstacleMovingDistanceTolerance = CrowdSettings->ObstacleMovingDistanceTolerance;
151 Объявляет — const float ObstacleStoppingSpeedTolerance = CrowdSettings->ObstacleStoppingSpeedTolerance;
152 Объявляет — const float ObstacleTimeToStop = CrowdSettings->ObstacleTimeToStop;
153 Объявляет — const float ObstacleEffectRadius = CrowdSettings->ObstacleEffectRadius;
155 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
158   Объявляет — const FVector Position = LocationList[EntityIt].GetTransform().GetLocation();
159   Объявляет — const float Radius = RadiusList[EntityIt].Radius;
160   Объявляет — FMassCrowdObstacleFragment& Obstacle = ObstacleDataList[EntityIt];
161   Объявляет — const float DeltaTime = FMath::Max(KINDA_SMALL_NUMBER, bHasVariableTick ? SimVariableTickList[EntityIt].DeltaTime : WorldDeltaTime);
163   Вызывает UE_VLOG_LOCATION(this, LogMassNavigationObstacle, Display, Position, Radius, Obstacle.bIsMoving ? FColor::Green : FColor::Red, TEXT(""))
165   Если (Obstacle.bIsMoving)
168     Объявляет — const FVector::FReal CurrentSpeed = bHasVelocity ? VelocityList[EntityIt].Value.Length() : (FVector::Dist(Position, Obstacle.LastPosition) / DeltaTime);
171     Записывает в Obstacle.LastPosition значение Position
174     Если (CurrentSpeed < ObstacleStoppingSpeedTolerance)
176       Обновляет Obstacle.TimeSinceStopped операцией += с DeltaTime
178     Иначе
180       Записывает в Obstacle.TimeSinceStopped значение 0.0f
184     Если (Obstacle.TimeSinceStopped > ObstacleTimeToStop)
186       Вызывает ensureMsgf(Obstacle.LaneObstacleID.IsValid() == false, TEXT("Obstacle should not have been set."))
188       Записывает в Obstacle.bIsMoving значение false
189       Записывает в Obstacle.LaneObstacleID значение FMassLaneObstacleID::GetNextUniqueID()
192       Объявляет — FZoneGraphObstacleDisturbanceArea Disturbance;
193       Записывает в Disturbance.Position значение Obstacle.LastPosition
194       Записывает в Disturbance.Radius значение ObstacleEffectRadius
195       Записывает в Disturbance.ObstacleRadius значение Radius
196       Записывает в Disturbance.ObstacleID значение Obstacle.LaneObstacleID
197       Записывает в Disturbance.Action значение EZoneGraphObstacleDisturbanceAreaAction::Add
198       Вызывает ZoneGraphAnnotationSubsystem->SendEvent(Disturbance)
201   Иначе
203     Обновляет Obstacle.TimeSinceStopped операцией += с DeltaTime
206     Если (FVector::Dist(Position, Obstacle.LastPosition) > ObstacleMovingDistanceTolerance)
208       Вызывает ensureMsgf(Obstacle.LaneObstacleID.IsValid(), TEXT("Obstacle should have been set."))
210       Объявляет — FZoneGraphObstacleDisturbanceArea Disturbance;
211       Записывает в Disturbance.ObstacleID значение Obstacle.LaneObstacleID
212       Записывает в Disturbance.Action значение EZoneGraphObstacleDisturbanceAreaAction::Remove
213       Вызывает ZoneGraphAnnotationSubsystem->SendEvent(Disturbance)
215       Записывает в Obstacle.bIsMoving значение true
216       Записывает в Obstacle.TimeSinceStopped значение 0.0f
217       Записывает в Obstacle.LaneObstacleID значение FMassLaneObstacleID()
```

<a id="sym-29740"></a>

## UMassCrowdDynamicObstacleInitializer::UMassCrowdDynamicObstacleInitializer

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdNavigationProcessor.cpp, строка 227 · function

```
UMassCrowdDynamicObstacleInitializer::UMassCrowdDynamicObstacleInitializer()
```

AST · строки 227–233

```
228 Инициализирует — : EntityQuery(*this)
230 Записывает в ExecutionFlags значение (int32)(EProcessorExecutionFlags::Standalone | EProcessorExecutionFlags::Server)
231 Вызывает ObservedTypes.Add(FMassCrowdObstacleFragment::StaticStruct())
232 Записывает в ObservedOperations значение EMassObservedOperationFlags::Add
```

<a id="sym-29741"></a>

## UMassCrowdDynamicObstacleInitializer::ConfigureQueries

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdNavigationProcessor.cpp, строка 235 · function

```
void UMassCrowdDynamicObstacleInitializer::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 235–239

```
237 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
238 Вызывает EntityQuery.AddRequirement<FMassCrowdObstacleFragment>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-29742"></a>

## UMassCrowdDynamicObstacleInitializer::Execute

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdNavigationProcessor.cpp, строка 241 · function

```
void UMassCrowdDynamicObstacleInitializer::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 241–260

```
243 Объявляет — UWorld* World = EntityManager.GetWorld();
245 Вызывает EntityQuery.ForEachEntityChunk(Context, [World](FMassExecutionContext& Context) { const TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>(); const TArrayView<FMassCrowdObstacleFragment> ObstacleDataList = Context.GetMutableFragmentView<FMassCrowdObstacleFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { const FVector Position = LocationList[EntityIt].GetTransform().GetLocation(); FMassCrowdObstacleFragment& Obstacle = ObstacleDataList[EntityIt]; Obstacle.LastPosition = Position; Obstacle.TimeSinceStopped = 0.0f; Obstacle.bIsMoving = true; } })
```

<a id="sym-29743"></a>

## UMassCrowdDynamicObstacleInitializer::Execute::__anonffc31af10402

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdNavigationProcessor.cpp, строка 246 · function

```
UMassCrowdDynamicObstacleInitializer::Execute::__anonffc31af10402(FMassExecutionContext& Context)
```

Лямбда AST · строки 246–259

```
245 Захват лямбды — [World]
247 Объявляет — const TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>();
248 Объявляет — const TArrayView<FMassCrowdObstacleFragment> ObstacleDataList = Context.GetMutableFragmentView<FMassCrowdObstacleFragment>();
250 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
252   Объявляет — const FVector Position = LocationList[EntityIt].GetTransform().GetLocation();
253   Объявляет — FMassCrowdObstacleFragment& Obstacle = ObstacleDataList[EntityIt];
255   Записывает в Obstacle.LastPosition значение Position
256   Записывает в Obstacle.TimeSinceStopped значение 0.0f
257   Записывает в Obstacle.bIsMoving значение true
```

<a id="sym-29744"></a>

## UMassCrowdDynamicObstacleDeinitializer::UMassCrowdDynamicObstacleDeinitializer

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdNavigationProcessor.cpp, строка 266 · function

```
UMassCrowdDynamicObstacleDeinitializer::UMassCrowdDynamicObstacleDeinitializer()
```

AST · строки 266–272

```
267 Инициализирует — : EntityQuery(*this)
269 Записывает в ExecutionFlags значение (int32)(EProcessorExecutionFlags::Standalone | EProcessorExecutionFlags::Server)
270 Вызывает ObservedTypes.Add(FMassCrowdObstacleFragment::StaticStruct())
271 Записывает в ObservedOperations значение EMassObservedOperationFlags::Remove
```

<a id="sym-29745"></a>

## UMassCrowdDynamicObstacleDeinitializer::InitializeInternal

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdNavigationProcessor.cpp, строка 274 · function

```
void UMassCrowdDynamicObstacleDeinitializer::InitializeInternal(UObject & Owner,const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 274–282

```
276 Вызывает Super::InitializeInternal(Owner, EntityManager)
278 Объявляет — UWorld* World = Owner.GetWorld();
279 Записывает в ZoneGraphAnnotationSubsystem значение UWorld::GetSubsystem<UZoneGraphAnnotationSubsystem>(World)
280 Вызывает checkf(ZoneGraphAnnotationSubsystem != nullptr || (World && World->WorldType == EWorldType::Inactive) , TEXT("UZoneGraphAnnotationSubsystem is mandatory when using this processor."))
```

<a id="sym-29746"></a>

## UMassCrowdDynamicObstacleDeinitializer::ConfigureQueries

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdNavigationProcessor.cpp, строка 284 · function

```
void UMassCrowdDynamicObstacleDeinitializer::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 284–287

```
286 Вызывает EntityQuery.AddRequirement<FMassCrowdObstacleFragment>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-29747"></a>

## UMassCrowdDynamicObstacleDeinitializer::Execute

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdNavigationProcessor.cpp, строка 289 · function

```
void UMassCrowdDynamicObstacleDeinitializer::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 289–311

```
291 Вызывает EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { const TArrayView<FMassCrowdObstacleFragment> ObstacleDataList = Context.GetMutableFragmentView<FMassCrowdObstacleFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { FMassCrowdObstacleFragment& Obstacle = ObstacleDataList[EntityIt]; if (Obstacle.LaneObstacleID.IsValid()) { FZoneGraphObstacleDisturbanceArea Disturbance; Disturbance.ObstacleID = Obstacle.LaneObstacleID; Disturbance.Action = EZoneGraphObstacleDisturbanceAreaAction::Remove; ZoneGraphAnnotationSubsystem->SendEvent(Disturbance); // Reset obstacle Obstacle = FMassCrowdObstacleFragment(); } } })
```

<a id="sym-29748"></a>

## UMassCrowdDynamicObstacleDeinitializer::Execute::__anonffc31af10502

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdNavigationProcessor.cpp, строка 292 · function

```
UMassCrowdDynamicObstacleDeinitializer::Execute::__anonffc31af10502(FMassExecutionContext& Context)
```

Лямбда AST · строки 292–310

```
291 Захват лямбды — [this]
293 Объявляет — const TArrayView<FMassCrowdObstacleFragment> ObstacleDataList = Context.GetMutableFragmentView<FMassCrowdObstacleFragment>();
295 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
297   Объявляет — FMassCrowdObstacleFragment& Obstacle = ObstacleDataList[EntityIt];
299   Если (Obstacle.LaneObstacleID.IsValid())
301     Объявляет — FZoneGraphObstacleDisturbanceArea Disturbance;
302     Записывает в Disturbance.ObstacleID значение Obstacle.LaneObstacleID
303     Записывает в Disturbance.Action значение EZoneGraphObstacleDisturbanceAreaAction::Remove
304     Вызывает ZoneGraphAnnotationSubsystem->SendEvent(Disturbance)
307     Записывает в Obstacle значение FMassCrowdObstacleFragment()
```

<a id="sym-29749"></a>

## UMassCrowdReplicator::AddRequirements

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdReplicator.cpp, строка 12 · function

```
void UMassCrowdReplicator::AddRequirements(FMassEntityQuery & EntityQuery)
```

AST · строки 12–16

```
14 Вызывает FMassReplicationProcessorPositionYawHandler::AddRequirements(EntityQuery)
15 Вызывает FMassReplicationProcessorPathHandler::AddRequirements(EntityQuery)
```

<a id="sym-29750"></a>

## UMassCrowdReplicator::ProcessClientReplication

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdReplicator.cpp, строка 18 · function

```
void UMassCrowdReplicator::ProcessClientReplication(FMassExecutionContext & Context,FMassReplicationContext & ReplicationContext)
```

AST · строки 18–65

```
20 Ветка препроцессора — #if UE_REPLICATION_COMPILE_SERVER_CODE
22   Объявляет — FMassReplicationProcessorPathHandler PathHandler;
23   Объявляет — FMassReplicationProcessorPositionYawHandler PositionYawHandler;
24   Объявляет — FMassReplicationSharedFragment* RepSharedFrag = nullptr;
26   Объявляет — auto CacheViewsCallback = [&RepSharedFrag, &PathHandler, &PositionYawHandler](FMassExecutionContext& Context) { PathHandler.CacheFragmentViews(Context); PositionYawHandler.CacheFragmentViews(Context); RepSharedFrag = &Context.GetMutableSharedFragment<FMassReplicationSharedFragment>(); check(RepSharedFrag); };
34   Объявляет — auto AddEntityCallback = [&RepSharedFrag, &PathHandler, &PositionYawHandler](FMassExecutionContext& Context, const int32 EntityIdx, FReplicatedCrowdAgent& InReplicatedAgent, const FMassClientHandle ClientHandle)->FMassReplicatedAgentHandle { AMassCrowdClientBubbleInfo& CrowdBubbleInfo = RepSharedFrag->GetTypedClientBubbleInfoChecked<AMassCrowdClientBubbleInfo>(ClientHandle); PathHandler.AddEntity(EntityIdx, InReplicatedAgent.GetReplicatedPathDataMutable()); PositionYawHandler.AddEntity(EntityIdx, InReplicatedAgent.GetReplicatedPositionYawDataMutable()); return CrowdBubbleInfo.GetCrowdSerializer().Bubble.AddAgent(Context.GetEntity(EntityIdx), InReplicatedAgent); };
44   Объявляет — auto ModifyEntityCallback = [&RepSharedFrag, &PathHandler](FMassExecutionContext& Context, const int32 EntityIdx, const EMassLOD::Type LOD, const double Time, const FMassReplicatedAgentHandle Handle, const FMassClientHandle ClientHandle) { AMassCrowdClientBubbleInfo& CrowdBubbleInfo = RepSharedFrag->GetTypedClientBubbleInfoChecked<AMassCrowdClientBubbleInfo>(ClientHandle); FMassCrowdClientBubbleHandler& Bubble = CrowdBubbleInfo.GetCrowdSerializer().Bubble; const bool bLastClient = RepSharedFrag->CachedClientHandles.Last() == ClientHandle; PathHandler.ModifyEntity<FCrowdFastArrayItem>(Handle, EntityIdx, Bubble.GetPathHandlerMutable(), bLastClient); // Don't call the PositionYawHandler here as we currently only replicate the position and yaw when we add an entity to Mass };
56   Объявляет — auto RemoveEntityCallback = [&RepSharedFrag](FMassExecutionContext& Context, const FMassReplicatedAgentHandle Handle, const FMassClientHandle ClientHandle) { AMassCrowdClientBubbleInfo& CrowdBubbleInfo = RepSharedFrag->GetTypedClientBubbleInfoChecked<AMassCrowdClientBubbleInfo>(ClientHandle); CrowdBubbleInfo.GetCrowdSerializer().Bubble.RemoveAgentChecked(Handle); };
63   Вызывает CalculateClientReplication<FCrowdFastArrayItem>(Context, ReplicationContext, CacheViewsCallback, AddEntityCallback, ModifyEntityCallback, RemoveEntityCallback)
```

<a id="sym-29751"></a>

## UMassCrowdReplicator::ProcessClientReplication::__anond44ecbf60102

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdReplicator.cpp, строка 27 · function

```
UMassCrowdReplicator::ProcessClientReplication::__anond44ecbf60102(FMassExecutionContext& Context)
```

Лямбда AST · строки 27–32

```
26 Захват лямбды — [&RepSharedFrag, &PathHandler, &PositionYawHandler]
28 Вызывает PathHandler.CacheFragmentViews(Context)
29 Вызывает PositionYawHandler.CacheFragmentViews(Context)
30 Записывает в RepSharedFrag значение &Context.GetMutableSharedFragment<FMassReplicationSharedFragment>()
31 Вызывает check(RepSharedFrag)
```

<a id="sym-29752"></a>

## UMassCrowdReplicator::ProcessClientReplication::__anond44ecbf60202

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdReplicator.cpp, строка 35 · function

```
FMassReplicatedAgentHandle UMassCrowdReplicator::ProcessClientReplication::__anond44ecbf60202(FMassExecutionContext& Context, const int32 EntityIdx, FReplicatedCrowdAgent& InReplicatedAgent, const FMassClientHandle ClientHandle)
```

Лямбда AST · строки 35–42

```
34 Захват лямбды — [&RepSharedFrag, &PathHandler, &PositionYawHandler]
36 Объявляет — AMassCrowdClientBubbleInfo& CrowdBubbleInfo = RepSharedFrag->GetTypedClientBubbleInfoChecked<AMassCrowdClientBubbleInfo>(ClientHandle);
38 Вызывает PathHandler.AddEntity(EntityIdx, InReplicatedAgent.GetReplicatedPathDataMutable())
39 Вызывает PositionYawHandler.AddEntity(EntityIdx, InReplicatedAgent.GetReplicatedPositionYawDataMutable())
41 Возвращает CrowdBubbleInfo.GetCrowdSerializer().Bubble.AddAgent(Context.GetEntity(EntityIdx), InReplicatedAgent)
```

<a id="sym-29753"></a>

## UMassCrowdReplicator::ProcessClientReplication::__anond44ecbf60302

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdReplicator.cpp, строка 45 · function

```
UMassCrowdReplicator::ProcessClientReplication::__anond44ecbf60302(FMassExecutionContext& Context, const int32 EntityIdx, const EMassLOD::Type LOD, const double Time, const FMassReplicatedAgentHandle Handle, const FMassClientHandle ClientHandle)
```

Лямбда AST · строки 45–54

```
44 Захват лямбды — [&RepSharedFrag, &PathHandler]
46 Объявляет — AMassCrowdClientBubbleInfo& CrowdBubbleInfo = RepSharedFrag->GetTypedClientBubbleInfoChecked<AMassCrowdClientBubbleInfo>(ClientHandle);
48 Объявляет — FMassCrowdClientBubbleHandler& Bubble = CrowdBubbleInfo.GetCrowdSerializer().Bubble;
50 Объявляет — const bool bLastClient = RepSharedFrag->CachedClientHandles.Last() == ClientHandle;
51 Вызывает PathHandler.ModifyEntity<FCrowdFastArrayItem>(Handle, EntityIdx, Bubble.GetPathHandlerMutable(), bLastClient)
```

<a id="sym-29754"></a>

## UMassCrowdReplicator::ProcessClientReplication::__anond44ecbf60402

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdReplicator.cpp, строка 57 · function

```
UMassCrowdReplicator::ProcessClientReplication::__anond44ecbf60402(FMassExecutionContext& Context, const FMassReplicatedAgentHandle Handle, const FMassClientHandle ClientHandle)
```

Лямбда AST · строки 57–61

```
56 Захват лямбды — [&RepSharedFrag]
58 Объявляет — AMassCrowdClientBubbleInfo& CrowdBubbleInfo = RepSharedFrag->GetTypedClientBubbleInfoChecked<AMassCrowdClientBubbleInfo>(ClientHandle);
60 Вызывает CrowdBubbleInfo.GetCrowdSerializer().Bubble.RemoveAgentChecked(Handle)
```

<a id="sym-29755"></a>

## UMassCrowdRepresentationActorManagement::SetActorEnabled

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdRepresentationActorManagement.cpp, строка 14 · function

```
void UMassCrowdRepresentationActorManagement::SetActorEnabled(const EMassActorEnabledType EnabledType,AActor & Actor,const int32 EntityIdx,FMassCommandBuffer & CommandBuffer) const
```

AST · строки 14–71

```
16 Вызывает Super::SetActorEnabled(EnabledType, Actor, EntityIdx, CommandBuffer)
18 Объявляет — const bool bEnabled = EnabledType != EMassActorEnabledType::Disabled;
20 Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = Actor.FindComponentByClass<USkeletalMeshComponent>();
21 Если (SkeletalMeshComponent)
24   Вызывает SkeletalMeshComponent->SetVisibility(bEnabled)
25   Вызывает SkeletalMeshComponent->SetComponentTickEnabled(bEnabled)
26   Объявляет — const TArray<USceneComponent*>& AttachedChildren = SkeletalMeshComponent->GetAttachChildren();
27   Если (AttachedChildren.Num() > 0)
29     Объявляет — TInlineComponentArray<USceneComponent*, NumInlinedActorComponents> ComponentStack;
31     Вызывает ComponentStack.Append(AttachedChildren)
32     Цикл с условием — while (ComponentStack.Num() > 0)
34       Объявляет — USceneComponent* const CurrentComp = ComponentStack.Pop(EAllowShrinking::No);
35       Если (CurrentComp)
37         Вызывает ComponentStack.Append(CurrentComp->GetAttachChildren())
38         Вызывает CurrentComp->SetVisibility(bEnabled)
39         Если (bEnabled)
42           Вызывает CurrentComp->SetComponentTickEnabled(CurrentComp->PrimaryComponentTick.bStartWithTickEnabled)
44         Иначе
46           Вызывает CurrentComp->SetComponentTickEnabled(false)
54 Объявляет — ACharacter* Character = Cast<ACharacter>(&Actor);
55 Объявляет — UCharacterMovementComponent* MovementComp = Character != nullptr ? Character->GetCharacterMovement() : nullptr;
56 Если (MovementComp != nullptr)
58   Вызывает MovementComp->SetComponentTickEnabled(bEnabled)
64 Если (UMassAgentComponent* AgentComp = Actor.FindComponentByClass<UMassAgentComponent>())
66   Если (AgentComp->IsPuppet())
68     Вызывает AgentComp->PausePuppet(!bEnabled)
```

<a id="sym-29756"></a>

## UMassCrowdRepresentationActorManagement::GetOrSpawnActor

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdRepresentationActorManagement.cpp, строка 73 · function

```
AActor * UMassCrowdRepresentationActorManagement::GetOrSpawnActor(UMassRepresentationSubsystem & RepresentationSubsystem,FMassEntityManager & EntityManager,const FMassEntityHandle MassAgent,const FTransform & Transform,const int16 TemplateActorIndex,FMassActorSpawnRequestHandle & SpawnRequestHandle,const float Priority) const
```

AST · строки 73–88

```
77 Объявляет — FTransform RootTransform = Transform;
79 Если (const AActor* DefaultActor = RepresentationSubsystem.GetTemplateActorClass(TemplateActorIndex).GetDefaultObject())
81   Если (const UCapsuleComponent* CapsuleComp = DefaultActor->FindComponentByClass<UCapsuleComponent>())
83     Вызывает RootTransform.AddToTranslation(FVector(0.0f, 0.0f, CapsuleComp->GetScaledCapsuleHalfHeight()))
87 Возвращает Super::GetOrSpawnActor(RepresentationSubsystem, EntityManager, MassAgent, RootTransform, TemplateActorIndex, SpawnRequestHandle, Priority)
```

<a id="sym-29757"></a>

## UMassCrowdRepresentationActorManagement::TeleportActor

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdRepresentationActorManagement.cpp, строка 90 · function

```
void UMassCrowdRepresentationActorManagement::TeleportActor(const FTransform & Transform,AActor & Actor,FMassCommandBuffer & CommandBuffer) const
```

AST · строки 90–111

```
92 Объявляет — FTransform RootTransform = Transform;
94 Если (const UCapsuleComponent* CapsuleComp = Actor.FindComponentByClass<UCapsuleComponent>())
96   Объявляет — const FVector HalfHeight(0.0f, 0.0f, CapsuleComp->GetScaledCapsuleHalfHeight());
97   Вызывает RootTransform.AddToTranslation(HalfHeight)
98   Объявляет — const FVector RootLocation = RootTransform.GetLocation();
99   Объявляет — const FVector SweepOffset(0.0f, 0.0f, 20.0f);
100   Объявляет — const FVector Start = RootLocation + SweepOffset;
101   Объявляет — const FVector End = RootLocation - SweepOffset;
102   Объявляет — FCollisionQueryParams Params;
103   Вызывает Params.AddIgnoredActor(&Actor)
104   Объявляет — FHitResult OutHit;
105   Если (Actor.GetWorld()->SweepSingleByChannel(OutHit, Start, End, Transform.GetRotation(), CapsuleComp->GetCollisionObjectType(), CapsuleComp->GetCollisionShape(), Params))
107     Вызывает RootTransform.SetLocation(OutHit.Location)
110 Вызывает Super::TeleportActor(RootTransform, Actor, CommandBuffer)
```

<a id="sym-29758"></a>

## UMassCrowdRepresentationSubsystem::Initialize

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdRepresentationSubsystem.cpp, строка 9 · function

```
void UMassCrowdRepresentationSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 9–16

```
11 Вызывает Collection.InitializeDependency(UMassCrowdSpawnerSubsystem::StaticClass())
13 Вызывает Super::Initialize(Collection)
15 Записывает в ActorSpawnerSubsystem значение UWorld::GetSubsystem<UMassCrowdSpawnerSubsystem>(GetWorld())
```

<a id="sym-29759"></a>

## UMassCrowdServerRepresentationLODProcessor::UMassCrowdServerRepresentationLODProcessor

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdServerRepresentationLODProcessor.cpp, строка 20 · function

```
UMassCrowdServerRepresentationLODProcessor::UMassCrowdServerRepresentationLODProcessor()
```

AST · строки 20–37

```
21 Инициализирует — : EntityQuery(*this)
23 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::Server
25 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::LOD
26 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::LODCollector)
28 Записывает в LODDistance[EMassLOD::High] значение 0.0f
29 Записывает в LODDistance[EMassLOD::Medium] значение 5000.0f
30 Записывает в LODDistance[EMassLOD::Low] значение 5000.0f
31 Записывает в LODDistance[EMassLOD::Off] значение 5000.0f
33 Записывает в LODMaxCount[EMassLOD::High] значение 50
34 Записывает в LODMaxCount[EMassLOD::Medium] значение 0
35 Записывает в LODMaxCount[EMassLOD::Low] значение 0
36 Записывает в LODMaxCount[EMassLOD::Off] значение INT_MAX
```

<a id="sym-29760"></a>

## UMassCrowdServerRepresentationLODProcessor::ConfigureQueries

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdServerRepresentationLODProcessor.cpp, строка 39 · function

```
void UMassCrowdServerRepresentationLODProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 39–47

```
41 Вызывает EntityQuery.AddTagRequirement<FMassCrowdTag>(EMassFragmentPresence::All)
42 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
43 Вызывает EntityQuery.AddRequirement<FMassViewerInfoFragment>(EMassFragmentAccess::ReadOnly)
44 Вызывает EntityQuery.AddRequirement<FMassRepresentationLODFragment>(EMassFragmentAccess::ReadWrite)
46 Вызывает ProcessorRequirements.AddSubsystemRequirement<UMassLODSubsystem>(EMassFragmentAccess::ReadOnly)
```

<a id="sym-29761"></a>

## UMassCrowdServerRepresentationLODProcessor::InitializeInternal

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdServerRepresentationLODProcessor.cpp, строка 49 · function

```
void UMassCrowdServerRepresentationLODProcessor::InitializeInternal(UObject & InOwner,const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 49–54

```
51 Вызывает LODCalculator.Initialize(LODDistance, BufferHysteresisOnDistancePercentage / 100.0f, LODMaxCount)
53 Вызывает Super::InitializeInternal(InOwner, EntityManager)
```

<a id="sym-29762"></a>

## UMassCrowdServerRepresentationLODProcessor::Execute

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdServerRepresentationLODProcessor.cpp, строка 56 · function

```
void UMassCrowdServerRepresentationLODProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST с фрагментами · строки 56–105

```
58 Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(CrowdServerRepresentationLOD) const
60 Объявляет — UMassLODSubsystem& LODSubsystem = Context.GetSubsystemChecked<UMassLODSubsystem>();
61 Объявляет — const TArray<FViewerInfo>& Viewers = LODSubsystem.GetViewers();
62 Вызывает LODCalculator.PrepareExecution(Viewers)
65 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CalculateLOD)
67 Вызывает EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { const TConstArrayView<FMassViewerInfoFragment> ViewersInfoList = Context.GetFragmentView<FMassViewerInfoFragment>(); const TArrayView<FMassRepresentationLODFragment> RepresentationLODFragments = Context.GetMutableFragmentView<FMassRepresentationLODFragment>(); LODCalculator.CalculateLOD(Context, ViewersInfoList, RepresentationLODFragments); })
76 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AdjustDistancesAndLODFromCount)
78 Если (LODCalculator.AdjustDistancesFromCount())
80   Вызывает EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { const TConstArrayView<FMassViewerInfoFragment> ViewersInfoList = Context.GetFragmentView<FMassViewerInfoFragment>(); const TArrayView<FMassRepresentationLODFragment> RepresentationLODFragments = Context.GetMutableFragmentView<FMassRepresentationLODFragment>(); LODCalculator.AdjustLODFromCount(Context, ViewersInfoList, RepresentationLODFragments); })
89 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
91   Если (UE::MassCrowd::bDebugCrowdServerRepresentationLOD)
93     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DebugDisplayLOD)
94     Если (UWorld* DebugDrawingWorld = UE::Mass::Debug::GetDebugDrawWorld(Context))
96       Вызывает EntityQuery.ForEachEntityChunk(Context, [this, DebugDrawingWorld](FMassExecutionContext& Context) { const TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>(); const TConstArrayView<FMassRepresentationLODFragment> RepresentationLODFragments = Context.GetFragmentView<FMassRepresentationLODFragment>(); LODCalculator.DebugDisplayLOD(Context, RepresentationLODFragments, LocationList, DebugDrawingWorld); })
```

<a id="sym-29763"></a>

## UMassCrowdServerRepresentationLODProcessor::Execute::__anon8b990cea0102

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdServerRepresentationLODProcessor.cpp, строка 68 · function

```
UMassCrowdServerRepresentationLODProcessor::Execute::__anon8b990cea0102(FMassExecutionContext& Context)
```

Лямбда AST · строки 68–72

```
67 Захват лямбды — [this]
69 Объявляет — const TConstArrayView<FMassViewerInfoFragment> ViewersInfoList = Context.GetFragmentView<FMassViewerInfoFragment>();
70 Объявляет — const TArrayView<FMassRepresentationLODFragment> RepresentationLODFragments = Context.GetMutableFragmentView<FMassRepresentationLODFragment>();
71 Вызывает LODCalculator.CalculateLOD(Context, ViewersInfoList, RepresentationLODFragments)
```

<a id="sym-29764"></a>

## UMassCrowdServerRepresentationLODProcessor::Execute::__anon8b990cea0202

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdServerRepresentationLODProcessor.cpp, строка 81 · function

```
UMassCrowdServerRepresentationLODProcessor::Execute::__anon8b990cea0202(FMassExecutionContext& Context)
```

Лямбда AST · строки 81–85

```
80 Захват лямбды — [this]
82 Объявляет — const TConstArrayView<FMassViewerInfoFragment> ViewersInfoList = Context.GetFragmentView<FMassViewerInfoFragment>();
83 Объявляет — const TArrayView<FMassRepresentationLODFragment> RepresentationLODFragments = Context.GetMutableFragmentView<FMassRepresentationLODFragment>();
84 Вызывает LODCalculator.AdjustLODFromCount(Context, ViewersInfoList, RepresentationLODFragments)
```

<a id="sym-29765"></a>

## UMassCrowdServerRepresentationLODProcessor::Execute::__anon8b990cea0302

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdServerRepresentationLODProcessor.cpp, строка 97 · function

```
UMassCrowdServerRepresentationLODProcessor::Execute::__anon8b990cea0302(FMassExecutionContext& Context)
```

Лямбда AST · строки 97–101

```
96 Захват лямбды — [this, DebugDrawingWorld]
98 Объявляет — const TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>();
99 Объявляет — const TConstArrayView<FMassRepresentationLODFragment> RepresentationLODFragments = Context.GetFragmentView<FMassRepresentationLODFragment>();
100 Вызывает LODCalculator.DebugDisplayLOD(Context, RepresentationLODFragments, LocationList, DebugDrawingWorld)
```

<a id="sym-29766"></a>

## UMassCrowdServerRepresentationProcessor::UMassCrowdServerRepresentationProcessor

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdServerRepresentationProcessor.cpp, строка 9 · function

```
UMassCrowdServerRepresentationProcessor::UMassCrowdServerRepresentationProcessor()
```

AST · строки 9–17

```
11 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::Server
13 Записывает в bAutoRegisterWithProcessingPhases значение true
14 Записывает в bRequiresGameThreadExecution значение true
16 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::LOD)
```

<a id="sym-29767"></a>

## UMassCrowdServerRepresentationProcessor::ConfigureQueries

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdServerRepresentationProcessor.cpp, строка 19 · function

```
void UMassCrowdServerRepresentationProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 19–23

```
21 Вызывает Super::ConfigureQueries(EntityManager)
22 Вызывает EntityQuery.AddTagRequirement<FMassCrowdTag>(EMassFragmentPresence::All)
```

<a id="sym-29768"></a>

## UMassCrowdServerRepresentationTrait::UMassCrowdServerRepresentationTrait

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdServerRepresentationTrait.cpp, строка 14 · function

```
UMassCrowdServerRepresentationTrait::UMassCrowdServerRepresentationTrait()
```

AST · строки 14–26

```
16 Записывает в Params.RepresentationActorManagementClass значение UMassCrowdRepresentationActorManagement::StaticClass()
17 Записывает в Params.LODRepresentation[EMassLOD::High] значение EMassRepresentationType::HighResSpawnedActor
18 Записывает в Params.LODRepresentation[EMassLOD::Medium] значение EMassRepresentationType::None
19 Записывает в Params.LODRepresentation[EMassLOD::Low] значение EMassRepresentationType::None
20 Записывает в Params.LODRepresentation[EMassLOD::Off] значение EMassRepresentationType::None
21 Записывает в Params.bKeepLowResActors значение false
22 Записывает в Params.bKeepActorExtraFrame значение false
23 Записывает в Params.bSpreadFirstVisualizationUpdate значение false
24 Записывает в Params.WorldPartitionGridNameContainingCollision значение NAME_None
25 Записывает в Params.NotVisibleUpdateRate значение 0.5f
```

<a id="sym-29769"></a>

## UMassCrowdServerRepresentationTrait::BuildTemplate

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdServerRepresentationTrait.cpp, строка 28 · function

```
void UMassCrowdServerRepresentationTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

AST · строки 28–66

```
31 Если (!World.IsNetMode(NM_DedicatedServer) && !BuildContext.IsInspectingData())
33   Завершает вызов без значения
36 Вызывает BuildContext.RequireFragment<FMassViewerInfoFragment>()
37 Вызывает BuildContext.RequireFragment<FTransformFragment>()
38 Вызывает BuildContext.RequireFragment<FMassActorFragment>()
40 Объявляет — FMassEntityManager& EntityManager = UE::Mass::Utils::GetEntityManagerChecked(World);
42 Объявляет — UMassCrowdRepresentationSubsystem* RepresentationSubsystem = World.GetSubsystem<UMassCrowdRepresentationSubsystem>();
43 Вызывает check(RepresentationSubsystem || BuildContext.IsInspectingData())
45 Объявляет — FMassRepresentationSubsystemSharedFragment SubsystemSharedFragment;
46 Записывает в SubsystemSharedFragment.RepresentationSubsystem значение RepresentationSubsystem
47 Объявляет — FSharedStruct SubsystemFragment = EntityManager.GetOrCreateSharedFragment(SubsystemSharedFragment);
48 Вызывает BuildContext.AddSharedFragment(SubsystemFragment)
50 Объявляет — FConstSharedStruct ParamsFragment = EntityManager.GetOrCreateConstSharedFragment(Params);
51 Вызывает ParamsFragment.Get<const FMassRepresentationParameters>().ComputeCachedValues()
52 Вызывает BuildContext.AddConstSharedFragment(ParamsFragment)
54 Объявляет — FMassRepresentationFragment& RepresentationFragment = BuildContext.AddFragment_GetRef<FMassRepresentationFragment>();
55 Записывает в RepresentationFragment.StaticMeshDescHandle значение FStaticMeshInstanceVisualizationDescHandle()
56 Если (!BuildContext.IsInspectingData())
58   Записывает в RepresentationFragment.HighResTemplateActorIndex значение TemplateActor.Get() ? RepresentationSubsystem->FindOrAddTemplateActor(TemplateActor.Get()) : INDEX_NONE
60 Записывает в RepresentationFragment.LowResTemplateActorIndex значение INDEX_NONE
62 Вызывает BuildContext.AddFragment<FMassRepresentationLODFragment>()
65 Вызывает BuildContext.AddChunkFragment<FMassVisualizationChunkFragment>()
```

<a id="sym-29770"></a>

## UMassCrowdSettings::PostEditChangeChainProperty

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdSettings.cpp, строка 8 · function

```
void UMassCrowdSettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 8–46

```
10 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
12 Объявляет — FProperty* Property = PropertyChangedEvent.Property;
13 Объявляет — FProperty* MemberProperty = nullptr;
14 Если (PropertyChangedEvent.PropertyChain.GetActiveMemberNode())
16   Записывает в MemberProperty значение PropertyChangedEvent.PropertyChain.GetActiveMemberNode()->GetValue()
19 Если (MemberProperty != nullptr && Property != nullptr)
21   Объявляет — const FName MemberPropertyName = MemberProperty->GetFName();
22   Объявляет — const FName PropertyName = Property->GetFName();
23   Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UMassCrowdSettings, LaneDensities) || MemberPropertyName == GET_MEMBER_NAME_CHECKED(UMassCrowdSettings, CrowdTag) || MemberPropertyName == GET_MEMBER_NAME_CHECKED(UMassCrowdSettings, CrossingTag) || MemberPropertyName == GET_MEMBER_NAME_CHECKED(UMassCrowdSettings, SlotSize) || MemberPropertyName == GET_MEMBER_NAME_CHECKED(UMassCrowdSettings, SlotOffset))
29     Вызывает OnMassCrowdLaneDataSettingsChanged.Broadcast()
32   Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UMassCrowdSettings, LaneBaseLineThickness) || MemberPropertyName == GET_MEMBER_NAME_CHECKED(UMassCrowdSettings, LaneRenderZOffset) || MemberPropertyName == GET_MEMBER_NAME_CHECKED(UMassCrowdSettings, IntersectionLaneScaleFactor) || MemberPropertyName == GET_MEMBER_NAME_CHECKED(UMassCrowdSettings, LaneDensityScaleFactor) || MemberPropertyName == GET_MEMBER_NAME_CHECKED(UMassCrowdSettings, OpenedLaneColor) || MemberPropertyName == GET_MEMBER_NAME_CHECKED(UMassCrowdSettings, ClosedLaneColor) || MemberPropertyName == GET_MEMBER_NAME_CHECKED(UMassCrowdSettings, bDisplayTrackingData) || MemberPropertyName == GET_MEMBER_NAME_CHECKED(UMassCrowdSettings, bDisplayStates) || MemberPropertyName == GET_MEMBER_NAME_CHECKED(UMassCrowdSettings, bDisplayDensities) || (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UMassCrowdSettings, LaneDensities) && PropertyName == GET_MEMBER_NAME_CHECKED(FMassCrowdLaneDensityDesc, RenderColor)))
43     Вызывает OnMassCrowdLaneRenderSettingsChanged.Broadcast()
```

<a id="sym-29771"></a>

## UE::MassCrowdDebug::__anon1b3e48100102

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdSubsystem.cpp, строка 33 · function

```
UE::MassCrowdDebug::__anon1b3e48100102(UWorld* World)
```

Лямбда AST · строки 33–38

```
32 Захват лямбды — []
34 Если (UMassCrowdSubsystem* MassCrowdSubsystem = World != nullptr ? World->GetSubsystem<UMassCrowdSubsystem>() : nullptr)
36   Вызывает MassCrowdSubsystem->RebuildLaneData()
```

<a id="sym-29772"></a>

## UMassCrowdSubsystem::Initialize

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdSubsystem.cpp, строка 46 · function

```
void UMassCrowdSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 46–91

```
48 Вызывает Super::Initialize(Collection)
50 Вызывает Collection.InitializeDependency<UMassSimulationSubsystem>()
51 Записывает в ZoneGraphSubsystem значение Collection.InitializeDependency<UZoneGraphSubsystem>()
52 Записывает в ZoneGraphAnnotationSubsystem значение Collection.InitializeDependency<UZoneGraphAnnotationSubsystem>()
55 Записывает в MassCrowdSettings значение GetDefault<UMassCrowdSettings>()
59 Вызывает UpdateDensityMask()
62 Перебор — for (const FRegisteredZoneGraphData& Registered : ZoneGraphSubsystem->GetRegisteredZoneGraphData())
64   Если (Registered.bInUse && Registered.ZoneGraphData != nullptr)
66     Вызывает PostZoneGraphDataAdded(Registered.ZoneGraphData)
70 Записывает в OnPostZoneGraphDataAddedHandle значение UE::ZoneGraphDelegates::OnPostZoneGraphDataAdded.AddUObject(this, &UMassCrowdSubsystem::PostZoneGraphDataAdded)
71 Записывает в OnPreZoneGraphDataRemovedHandle значение UE::ZoneGraphDelegates::OnPreZoneGraphDataRemoved.AddUObject(this, &UMassCrowdSubsystem::PreZoneGraphDataRemoved)
73 Ветка препроцессора — #if WITH_EDITOR
75   Записывает в OnMassCrowdSettingsChangedHandle значение MassCrowdSettings->OnMassCrowdLaneDataSettingsChanged.AddLambda([this]() { UpdateDensityMask(); RebuildLaneData(); })
81   Записывает в OnZoneGraphDataBuildDoneHandle значение UE::ZoneGraphDelegates::OnZoneGraphDataBuildDone.AddLambda([this](const FZoneGraphBuildData& /*BuildData*/) { UpdateDensityMask(); RebuildLaneData(); })
88 Вызывает HandleLateCreation()
90 Вызывает OverrideSubsystemTraits<UMassCrowdSubsystem>(Collection)
```

<a id="sym-29773"></a>

## UMassCrowdSubsystem::Initialize::__anon1b3e48100202

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdSubsystem.cpp, строка 76 · function

```
UMassCrowdSubsystem::Initialize::__anon1b3e48100202()
```

Лямбда AST · строки 76–79

```
75 Захват лямбды — [this]
77 Вызывает UpdateDensityMask()
78 Вызывает RebuildLaneData()
```

<a id="sym-29774"></a>

## UMassCrowdSubsystem::Initialize::__anon1b3e48100302

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdSubsystem.cpp, строка 82 · function

```
UMassCrowdSubsystem::Initialize::__anon1b3e48100302(const FZoneGraphBuildData& )
```

Лямбда AST · строки 82–85

```
81 Захват лямбды — [this]
83 Вызывает UpdateDensityMask()
84 Вызывает RebuildLaneData()
```

<a id="sym-29775"></a>

## UMassCrowdSubsystem::Deinitialize

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdSubsystem.cpp, строка 93 · function

```
void UMassCrowdSubsystem::Deinitialize()
```

AST · строки 93–106

```
95 Ветка препроцессора — #if WITH_EDITOR
96   Вызывает checkf(MassCrowdSettings, TEXT("UMassCrowdSettings CDO should have been cached in Initialize"))
97   Вызывает MassCrowdSettings->OnMassCrowdLaneDataSettingsChanged.Remove(OnMassCrowdSettingsChangedHandle)
99   Вызывает UE::ZoneGraphDelegates::OnZoneGraphDataBuildDone.Remove(OnZoneGraphDataBuildDoneHandle)
102 Вызывает UE::ZoneGraphDelegates::OnPostZoneGraphDataAdded.Remove(OnPostZoneGraphDataAddedHandle)
103 Вызывает UE::ZoneGraphDelegates::OnPreZoneGraphDataRemoved.Remove(OnPreZoneGraphDataRemovedHandle)
105 Вызывает Super::Deinitialize()
```

<a id="sym-29776"></a>

## UMassCrowdSubsystem::PostInitialize

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdSubsystem.cpp, строка 108 · function

```
void UMassCrowdSubsystem::PostInitialize()
```

AST · строки 108–116

```
110 Вызывает Super::PostInitialize()
112 Объявляет — UMassReplicationSubsystem* ReplicationSubsystem = UWorld::GetSubsystem<UMassReplicationSubsystem>(GetWorld());
114 Вызывает check(ReplicationSubsystem)
115 Вызывает ReplicationSubsystem->RegisterBubbleInfoClass(AMassCrowdClientBubbleInfo::StaticClass())
```

<a id="sym-29777"></a>

## UMassCrowdSubsystem::PostZoneGraphDataAdded

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdSubsystem.cpp, строка 118 · function

```
void UMassCrowdSubsystem::PostZoneGraphDataAdded(const AZoneGraphData * ZoneGraphData)
```

AST · строки 118–146

```
120 Объявляет — const UWorld* World = GetWorld();
123 Если (ZoneGraphData == nullptr || ZoneGraphData->GetWorld() != World)
125   Завершает вызов без значения
128 Объявляет — const FString WorldName = World->GetName();
130 Объявляет — const FZoneGraphStorage& Storage = ZoneGraphData->GetStorage();
131 Объявляет — const int32 Index = Storage.DataHandle.Index;
133 Вызывает UE_VLOG_UELOG(this, LogMassNavigation, Verbose, TEXT("%s adding data %d/%d"), *WorldName, Storage.DataHandle.Index, Storage.DataHandle.Generation)
135 Если (Index >= RegisteredLaneData.Num())
137   Вызывает RegisteredLaneData.SetNum(Index + 1)
140 Объявляет — FRegisteredCrowdLaneData& LaneData = RegisteredLaneData[Index];
141 Если (LaneData.DataHandle != Storage.DataHandle)
144   Вызывает BuildLaneData(LaneData, Storage)
```

<a id="sym-29778"></a>

## UMassCrowdSubsystem::PreZoneGraphDataRemoved

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdSubsystem.cpp, строка 148 · function

```
void UMassCrowdSubsystem::PreZoneGraphDataRemoved(const AZoneGraphData * ZoneGraphData)
```

AST · строки 148–166

```
151 Если (ZoneGraphData == nullptr || ZoneGraphData->GetWorld() != GetWorld())
153   Завершает вызов без значения
156 Объявляет — const FZoneGraphStorage& Storage = ZoneGraphData->GetStorage();
157 Объявляет — const int32 Index = Storage.DataHandle.Index;
159 Если (!RegisteredLaneData.IsValidIndex(Index))
161   Завершает вызов без значения
164 Объявляет — FRegisteredCrowdLaneData& LaneData = RegisteredLaneData[Index];
165 Вызывает LaneData.Reset()
```

<a id="sym-29779"></a>

## UMassCrowdSubsystem::BuildLaneData

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdSubsystem.cpp, строка 168 · function

```
void UMassCrowdSubsystem::BuildLaneData(FRegisteredCrowdLaneData & LaneData,const FZoneGraphStorage & Storage)
```

AST · строки 168–222

```
170 Записывает в LaneData.DataHandle значение Storage.DataHandle
171 Вызывает LaneData.CrowdLaneDataArray.Reset(Storage.Lanes.Num())
172 Вызывает LaneData.CrowdLaneDataArray.SetNum(Storage.Lanes.Num())
176 Объявляет — const FZoneGraphTag CrowdTag = MassCrowdSettings->CrowdTag;
177 Объявляет — const FZoneGraphTag CrossingTag = MassCrowdSettings->CrossingTag;
179 Вызывает checkf(ZoneGraphAnnotationSubsystem != nullptr, TEXT("ZoneGraphAnnotationSubsystem should be initialized from the subsystem collection dependencies."))
181 Объявляет — TArray<FZoneGraphLinkedLane> Links;
182 Цикл — for (int32 LaneIndex = 0; LaneIndex < Storage.Lanes.Num(); ++LaneIndex)
184   Объявляет — const FZoneLaneData& ZoneLaneData = Storage.Lanes[LaneIndex];
185   Если (!ZoneLaneData.Tags.Contains(CrowdTag))
187     Переходит к следующей итерации — continue;
190   Вызывает UE::ZoneGraph::Query::GetLinkedLanes(Storage, LaneIndex, EZoneLaneLinkType::Incoming, EZoneLaneLinkFlags::All, EZoneLaneLinkFlags::None, Links)
193   Если (ZoneLaneData.Tags.Contains(CrossingTag))
195     Вызывает CreateTrackingData(LaneIndex, Storage)
198     Вызывает ZoneGraphAnnotationSubsystem->SendEvent(FZoneGraphCrowdLaneStateChangeEvent({LaneIndex, Storage.DataHandle}, ECrowdLaneState::Closed))
200     Объявляет — const int32 WaitAreaIndex = LaneData.WaitAreas.AddDefaulted();
201     Объявляет — FCrowdWaitAreaData& WaitingArea = LaneData.WaitAreas[WaitAreaIndex];
202     Вызывает CreateWaitSlots(LaneIndex, WaitingArea, Storage)
203     Перебор — for (const FZoneGraphLinkedLane& Link : Links)
205       Объявляет — FCrowdTrackingLaneData& TrackingData = CreateTrackingData(Link.DestLane.Index, Storage);
206       Записывает в TrackingData.WaitAreaIndex значение WaitAreaIndex
208       Вызывает WaitingArea.ConnectedLanes.Add(Link.DestLane)
213   Объявляет — const bool bRequiresBranchingData = (Links.Num() > 1);
214   Если (bRequiresBranchingData)
216     Перебор — for (const FZoneGraphLinkedLane& Link : Links)
218       Вызывает CreateBranchingData(Link.DestLane.Index, Storage)
```

<a id="sym-29780"></a>

## UMassCrowdSubsystem::GetCrowdLaneData

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdSubsystem.cpp, строка 224 · function

```
TOptional<FZoneGraphCrowdLaneData> UMassCrowdSubsystem::GetCrowdLaneData(const FZoneGraphLaneHandle LaneHandle) const
```

AST · строки 224–232

```
226 Объявляет — TOptional<FZoneGraphCrowdLaneData> LaneData;
227 Если (const FZoneGraphCrowdLaneData* MutableLaneData = const_cast<UMassCrowdSubsystem*>(this)->GetMutableCrowdLaneData(LaneHandle))
229   Записывает в LaneData значение *MutableLaneData
231 Возвращает LaneData
```

<a id="sym-29781"></a>

## UMassCrowdSubsystem::GetMutableCrowdLaneData

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdSubsystem.cpp, строка 234 · function

```
FZoneGraphCrowdLaneData * UMassCrowdSubsystem::GetMutableCrowdLaneData(const FZoneGraphLaneHandle LaneHandle)
```

AST · строки 234–254

```
236 Если (!ensureMsgf(LaneHandle.IsValid(), TEXT("Invalid lane handle: returning an invalid entry.")))
238   Возвращает nullptr
241 Объявляет — const int32 Index = LaneHandle.DataHandle.Index;
242 Если (!ensureMsgf(RegisteredLaneData.IsValidIndex(Index), TEXT("Invalid lane handle index: returning an invalid entry.")))
244   Возвращает nullptr
247 Объявляет — FRegisteredCrowdLaneData& LaneData = RegisteredLaneData[Index];
248 Если (!ensureMsgf(LaneData.DataHandle == LaneHandle.DataHandle, TEXT("Mismatching data handle: returning an invalid entry.")))
250   Возвращает nullptr
253 Возвращает &(LaneData.CrowdLaneDataArray[LaneHandle.Index])
```

<a id="sym-29782"></a>

## UMassCrowdSubsystem::GetCrowdTrackingLaneData

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdSubsystem.cpp, строка 256 · function

```
const FCrowdTrackingLaneData * UMassCrowdSubsystem::GetCrowdTrackingLaneData(const FZoneGraphLaneHandle LaneHandle) const
```

AST · строки 256–266

```
258 Если (!ensureMsgf(LaneHandle.IsValid(), TEXT("Invalid lane handle: returning a null entry.")))
260   Возвращает nullptr
263 Вызывает checkf(RegisteredLaneData.IsValidIndex(LaneHandle.DataHandle.Index), TEXT("Storage must have been allocated before creating lane data"))
264 Объявляет — const FRegisteredCrowdLaneData& CrowdLaneData = RegisteredLaneData[LaneHandle.DataHandle.Index];
265 Возвращает CrowdLaneData.LaneToTrackingDataLookup.Find(LaneHandle.Index)
```

<a id="sym-29783"></a>

## UMassCrowdSubsystem::GetCrowdBranchingLaneData

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdSubsystem.cpp, строка 268 · function

```
const FCrowdBranchingLaneData * UMassCrowdSubsystem::GetCrowdBranchingLaneData(const FZoneGraphLaneHandle LaneHandle) const
```

AST · строки 268–278

```
270 Если (!ensureMsgf(LaneHandle.IsValid(), TEXT("Invalid lane handle: returning a null entry.")))
272   Возвращает nullptr
275 Вызывает checkf(RegisteredLaneData.IsValidIndex(LaneHandle.DataHandle.Index), TEXT("Storage must have been allocated before creating lane data"))
276 Объявляет — const FRegisteredCrowdLaneData& CrowdLaneData = RegisteredLaneData[LaneHandle.DataHandle.Index];
277 Возвращает CrowdLaneData.LaneToBranchingDataLookup.Find(LaneHandle.Index)
```

<a id="sym-29784"></a>

## UMassCrowdSubsystem::GetCrowdWaitingAreaData

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdSubsystem.cpp, строка 280 · function

```
const FCrowdWaitAreaData * UMassCrowdSubsystem::GetCrowdWaitingAreaData(const FZoneGraphLaneHandle LaneHandle) const
```

AST · строки 280–292

```
282 Если (!ensureMsgf(LaneHandle.IsValid(), TEXT("Invalid lane handle: returning a null entry.")))
284   Возвращает nullptr
287 Вызывает checkf(RegisteredLaneData.IsValidIndex(LaneHandle.DataHandle.Index), TEXT("Storage must have been allocated before creating lane data"))
288 Объявляет — const FRegisteredCrowdLaneData& CrowdLaneData = RegisteredLaneData[LaneHandle.DataHandle.Index];
289 Объявляет — const FCrowdTrackingLaneData* TrackingData = CrowdLaneData.LaneToTrackingDataLookup.Find(LaneHandle.Index);
291 Возвращает (TrackingData && TrackingData->WaitAreaIndex != INDEX_NONE) ? &CrowdLaneData.WaitAreas[TrackingData->WaitAreaIndex] : nullptr
```

<a id="sym-29785"></a>

## UMassCrowdSubsystem::RebuildLaneData

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdSubsystem.cpp, строка 295 · function

```
void UMassCrowdSubsystem::RebuildLaneData()
```

AST · строки 295–321

```
297 Если (ZoneGraphSubsystem == nullptr)
299   Вызывает UE_VLOG_UELOG(this, LogMassNavigation, Warning, TEXT("%s called before ZoneGraphSubsystem is set. Nothing to do."), ANSI_TO_TCHAR(__FUNCTION__))
300   Завершает вызов без значения
301 Операция — ;
303 Объявляет — UWorld* World = GetWorld();
304 Если (World != nullptr && World->IsGameWorld())
306   Вызывает UE_VLOG_UELOG(this, LogMassNavigation, Warning, TEXT("%s is not supported on game world since data is in use."), ANSI_TO_TCHAR(__FUNCTION__))
307   Завершает вызов без значения
310 Перебор — for (FRegisteredCrowdLaneData& LaneData : RegisteredLaneData)
312   Вызывает LaneData.LaneToTrackingDataLookup.Reset()
313   Вызывает LaneData.LaneToBranchingDataLookup.Reset()
314   Вызывает LaneData.WaitAreas.Reset()
315   Объявляет — const FZoneGraphStorage* Storage = ZoneGraphSubsystem->GetZoneGraphStorage(LaneData.DataHandle);
316   Если (Storage)
318     Вызывает BuildLaneData(LaneData, *Storage)
```

<a id="sym-29786"></a>

## UMassCrowdSubsystem::HasCrowdDataForZoneGraph

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdSubsystem.cpp, строка 324 · function

```
bool UMassCrowdSubsystem::HasCrowdDataForZoneGraph(const FZoneGraphDataHandle DataHandle) const
```

AST · строки 324–344

```
326 Если (!DataHandle.IsValid())
328   Возвращает false
331 Объявляет — const int32 Index = DataHandle.Index;
332 Если (!RegisteredLaneData.IsValidIndex(Index))
334   Возвращает false
337 Объявляет — const FRegisteredCrowdLaneData& LaneData = RegisteredLaneData[Index];
338 Если (LaneData.DataHandle != DataHandle)
340   Возвращает false
343 Возвращает true
```

<a id="sym-29787"></a>

## UMassCrowdSubsystem::GetCrowdData

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdSubsystem.cpp, строка 346 · function

```
const FRegisteredCrowdLaneData * UMassCrowdSubsystem::GetCrowdData(const FZoneGraphDataHandle DataHandle) const
```

AST · строки 346–368

```
348 Если (!ensureMsgf(DataHandle.IsValid(), TEXT("Requesting crowd data using an invalid handle.")))
350   Возвращает nullptr
353 Объявляет — const int32 Index = DataHandle.Index;
354 Если (!ensureMsgf(RegisteredLaneData.IsValidIndex(Index), TEXT("Requesting crowd data from a valid handle but associated data was not generated (e.g. Graph registration was not processed).")))
357   Возвращает nullptr
360 Объявляет — const FRegisteredCrowdLaneData& LanesData = RegisteredLaneData[Index];
361 Если (!ensureMsgf(LanesData.DataHandle == DataHandle, TEXT("Mismatch between the graph handle stored in the associated crowd data and the provided handle (e.g. inconsistent registration/unregistration).")))
364   Возвращает nullptr
367 Возвращает &LanesData
```

<a id="sym-29788"></a>

## UMassCrowdSubsystem::OnEntityLaneChanged

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdSubsystem.cpp, строка 370 · function

```
void UMassCrowdSubsystem::OnEntityLaneChanged(const FMassEntityHandle Entity,const FZoneGraphLaneHandle PreviousLaneHandle,const FZoneGraphLaneHandle CurrentLaneHandle)
```

AST · строки 370–407

```
372 Объявляет — const bool bPreviousLocationValid = PreviousLaneHandle.IsValid();
373 Объявляет — const bool bCurrentLocationValid = CurrentLaneHandle.IsValid();
375 Если (!bPreviousLocationValid && !bCurrentLocationValid)
377   Завершает вызов без значения
380 Объявляет — const int32 DataIndex = bPreviousLocationValid ? PreviousLaneHandle.DataHandle.Index : CurrentLaneHandle.DataHandle.Index;
381 Вызывает checkf(RegisteredLaneData.IsValidIndex(DataIndex), TEXT("Storage must have been allocated before creating lane data"))
382 Объявляет — FRegisteredCrowdLaneData& CrowdLaneData = RegisteredLaneData[DataIndex];
384 Если (bPreviousLocationValid)
386   Объявляет — const int32 PrevLaneIndex = PreviousLaneHandle.Index;
388   Если (FCrowdTrackingLaneData* PreviousTrackingLaneData = CrowdLaneData.LaneToTrackingDataLookup.Find(PrevLaneIndex))
390     Вызывает OnExitTrackedLane(Entity, PrevLaneIndex, *PreviousTrackingLaneData)
393   Вызывает UE_VLOG_UELOG(this, LogMassNavigation, Verbose, TEXT("Entity [%s] exits lane %d"), *Entity.DebugGetDescription(), PrevLaneIndex)
396 Если (bCurrentLocationValid)
398   Объявляет — const int32 CurLaneIndex = CurrentLaneHandle.Index;
400   Если (FCrowdTrackingLaneData* CurrentTrackingLaneData = CrowdLaneData.LaneToTrackingDataLookup.Find(CurLaneIndex))
402     Вызывает OnEnterTrackedLane(Entity, CurLaneIndex, *CurrentTrackingLaneData)
405   Вызывает UE_VLOG_UELOG(this, LogMassNavigation, Verbose, TEXT("Entity [%s] enters lane %d"), *Entity.DebugGetDescription(), CurLaneIndex)
```

<a id="sym-29789"></a>

## UMassCrowdSubsystem::GetDensityWeight

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdSubsystem.cpp, строка 409 · function

```
float UMassCrowdSubsystem::GetDensityWeight(const FZoneGraphLaneHandle LaneHandle,const FZoneGraphTagMask LaneTagMask) const
```

AST · строки 409–429

```
411 Объявляет — const FCrowdBranchingLaneData* BranchingLaneData = GetCrowdBranchingLaneData(LaneHandle);
412 Объявляет — const uint32 LaneMask = LaneTagMask.GetValue();
413 Объявляет — const FZoneGraphTagMask LaneDensityMask((BranchingLaneData != nullptr) ? BranchingLaneData->DensityMask : (LaneMask & DensityMask.GetValue()));
415 Объявляет — float Weight = FMassCrowdLaneDensityDesc::DefaultWeight;
416 Если (LaneDensityMask.GetValue())
418   Перебор — for (const FMassCrowdLaneDensityDesc& DensityDescriptor : MassCrowdSettings->GetLaneDensities())
420     Если (LaneDensityMask.Contains(DensityDescriptor.Tag))
422       Записывает в Weight значение DensityDescriptor.Weight
423       Выходит из ближайшего цикла или switch — break;
428 Возвращает Weight
```

<a id="sym-29790"></a>

## UMassCrowdSubsystem::GetLaneState

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdSubsystem.cpp, строка 431 · function

```
ECrowdLaneState UMassCrowdSubsystem::GetLaneState(const FZoneGraphLaneHandle LaneHandle) const
```

AST · строки 431–435

```
433 Объявляет — const TOptional<FZoneGraphCrowdLaneData> LaneData = GetCrowdLaneData(LaneHandle);
434 Возвращает LaneData.IsSet() ? LaneData.GetValue().GetState() : ECrowdLaneState::Opened
```

<a id="sym-29791"></a>

## UMassCrowdSubsystem::SetLaneState

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdSubsystem.cpp, строка 437 · function

```
bool UMassCrowdSubsystem::SetLaneState(const FZoneGraphLaneHandle LaneHandle,ECrowdLaneState NewState)
```

AST · строки 437–459

```
439 Если (!LaneHandle.IsValid())
441   Вызывает UE_VLOG_UELOG(this, LogMassNavigation, Warning, TEXT("Trying to set lane state %s on an invalid lane %s\n"), *UEnum::GetValueAsString(NewState), *LaneHandle.ToString())
442   Возвращает false
445 Объявляет — FZoneGraphCrowdLaneData* CrowdLaneData = GetMutableCrowdLaneData(LaneHandle);
446 Объявляет — const bool bSuccess = CrowdLaneData != nullptr;
447 Если (bSuccess)
449   Вызывает CrowdLaneData->SetState(NewState)
451   Вызывает checkf(ZoneGraphAnnotationSubsystem != nullptr, TEXT("ZoneGraphAnnotationSubsystem should be initialized from the subsystem collection dependencies."))
452   Вызывает ZoneGraphAnnotationSubsystem->SendEvent(FZoneGraphCrowdLaneStateChangeEvent(LaneHandle, NewState))
454   Ветка препроцессора — #if !UE_BUILD_SHIPPING && !UE_BUILD_TEST
455     Вызывает DebugOnMassCrowdLaneStateChanged.Broadcast()
458 Возвращает bSuccess
```

<a id="sym-29792"></a>

## UMassCrowdSubsystem::CreateTrackingData

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdSubsystem.cpp, строка 461 · function

```
FCrowdTrackingLaneData & UMassCrowdSubsystem::CreateTrackingData(const int32 LaneIndex,const FZoneGraphStorage & ZoneGraphStorage)
```

Границы Ctags · строки 461–466

```
463 Вызывает checkf(RegisteredLaneData.IsValidIndex(ZoneGraphStorage.DataHandle.Index), TEXT("Storage must have been allocated before creating lane data"))
464 Объявляет — FRegisteredCrowdLaneData& CrowdLaneData = RegisteredLaneData[ZoneGraphStorage.DataHandle.Index];
465 Возвращает CrowdLaneData.LaneToTrackingDataLookup.Add(LaneIndex)
```

<a id="sym-29793"></a>

## UMassCrowdSubsystem::CreateBranchingData

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdSubsystem.cpp, строка 468 · function

```
FCrowdBranchingLaneData & UMassCrowdSubsystem::CreateBranchingData(const int32 LaneIndex,const FZoneGraphStorage & ZoneGraphStorage)
```

Границы Ctags · строки 468–485

```
470 Вызывает checkf(RegisteredLaneData.IsValidIndex(ZoneGraphStorage.DataHandle.Index), TEXT("Storage must have been allocated before creating lane data"))
471 Объявляет — FRegisteredCrowdLaneData& CrowdLaneData = RegisteredLaneData[ZoneGraphStorage.DataHandle.Index];
472 Объявляет — FCrowdBranchingLaneData& NewWaitingData = CrowdLaneData.LaneToBranchingDataLookup.Add(LaneIndex);
476 Объявляет — TArray<FZoneGraphLinkedLane> Links;
477 Вызывает UE::ZoneGraph::Query::GetLinkedLanes(ZoneGraphStorage, LaneIndex, EZoneLaneLinkType::Outgoing, EZoneLaneLinkFlags::All, EZoneLaneLinkFlags::None, Links)
478 Если (Links.Num() == 1)
480   Объявляет — const uint32 LinkLaneMask = ZoneGraphStorage.Lanes[Links[0].DestLane.Index].Tags.GetValue();
481   Записывает в NewWaitingData.DensityMask значение LinkLaneMask & DensityMask.GetValue()
484 Возвращает NewWaitingData
```

<a id="sym-29794"></a>

## UMassCrowdSubsystem::CreateWaitSlots

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdSubsystem.cpp, строка 487 · function

```
void UMassCrowdSubsystem::CreateWaitSlots(const int32 CrossingLaneIndex,FCrowdWaitAreaData & WaitArea,const FZoneGraphStorage & ZoneGraphStorage)
```

AST · строки 487–537

```
489 Вызывает checkf(RegisteredLaneData.IsValidIndex(ZoneGraphStorage.DataHandle.Index), TEXT("Storage must have been allocated before creating lane data"))
492 Объявляет — TArray<FZoneGraphLinkedLane> Links;
493 Вызывает UE::ZoneGraph::Query::GetLinkedLanes(ZoneGraphStorage, CrossingLaneIndex, EZoneLaneLinkType::Adjacent, EZoneLaneLinkFlags::Left | EZoneLaneLinkFlags::Right, EZoneLaneLinkFlags::None, Links)
495 Объявляет — const FZoneLaneData& CrossingLane = ZoneGraphStorage.Lanes[CrossingLaneIndex];
497 Объявляет — float SpaceLeft = CrossingLane.Width * 0.5f;
498 Объявляет — float SpaceRight = CrossingLane.Width * 0.5f;
500 Перебор — for (const FZoneGraphLinkedLane& Link : Links)
502   Объявляет — const FZoneLaneData& AdjacentLane = ZoneGraphStorage.Lanes[Link.DestLane.Index];
503   Если (Link.HasFlags(EZoneLaneLinkFlags::Left))
505     Обновляет SpaceLeft операцией += с AdjacentLane.Width
507   Иначе
509     Обновляет SpaceRight операцией += с AdjacentLane.Width
513 Объявляет — const float TotalSpace = SpaceLeft + SpaceRight;
516 Вызывает checkf(MassCrowdSettings, TEXT("UMassCrowdSettings CDO should have been cached in Initialize"))
517 Объявляет — const float SlotSize = (float)MassCrowdSettings->SlotSize;
518 Объявляет — const int32 NumSlots = FMath::Max((SlotSize > 0 ? FMath::RoundToInt(TotalSpace / SlotSize) : 1), 1);
520 Объявляет — const FVector Forward = ZoneGraphStorage.LaneTangentVectors[CrossingLane.PointsBegin];
521 Объявляет — const FVector Up = ZoneGraphStorage.LaneUpVectors[CrossingLane.PointsBegin];
522 Объявляет — const FVector Left = FVector::CrossProduct(Forward, Up);
523 Объявляет — const FVector Base = ZoneGraphStorage.LanePoints[CrossingLane.PointsBegin] - Forward * MassCrowdSettings->SlotOffset;
525 Вызывает WaitArea.Slots.Reserve(NumSlots)
526 Цикл — for (int32 SlotIndex = 0; SlotIndex < NumSlots; SlotIndex++)
528   Объявляет — const float U = (SlotIndex + 0.5f) / (float)NumSlots;
529   Объявляет — FCrowdWaitSlot& Slot = WaitArea.Slots.AddDefaulted_GetRef();
530   Записывает в Slot.Forward значение Forward
532   Записывает в Slot.Position значение Base - Left * (SpaceRight + SlotSize/2 - TotalSpace * U * 0.75f) - Forward * ((SlotIndex & 1) * SlotSize*0.5f)
533   Записывает в Slot.Radius значение SlotSize * 0.5f
536 Записывает в WaitArea.NumFreeSlots значение NumSlots
```

<a id="sym-29795"></a>

## UMassCrowdSubsystem::UpdateDensityMask

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdSubsystem.cpp, строка 539 · function

```
void UMassCrowdSubsystem::UpdateDensityMask()
```

AST · строки 539–548

```
541 Вызывает check(MassCrowdSettings)
542 Записывает в DensityMask значение FZoneGraphTagMask::None
543 Объявляет — const TArray<FMassCrowdLaneDensityDesc>& Densities = MassCrowdSettings->GetLaneDensities();
544 Перебор — for (const FMassCrowdLaneDensityDesc& DensityDesc : Densities)
546   Вызывает DensityMask.Add(DensityDesc.Tag)
```

<a id="sym-29796"></a>

## UMassCrowdSubsystem::OnEnterTrackedLane

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdSubsystem.cpp, строка 550 · function

```
void UMassCrowdSubsystem::OnEnterTrackedLane(const FMassEntityHandle Entity,const int32 LaneIndex,FCrowdTrackingLaneData & TrackingData)
```

AST · строки 550–555

```
552 Операция — ++TrackingData.NumEntitiesOnLane
554 Вызывает UE_VLOG_UELOG(this, LogMassNavigation, Verbose, TEXT("[%s] enters lane %d. Num entities on lane: %d"), *Entity.DebugGetDescription(), LaneIndex, TrackingData.NumEntitiesOnLane)
```

<a id="sym-29797"></a>

## UMassCrowdSubsystem::OnExitTrackedLane

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdSubsystem.cpp, строка 557 · function

```
void UMassCrowdSubsystem::OnExitTrackedLane(const FMassEntityHandle Entity,const int32 LaneIndex,FCrowdTrackingLaneData & TrackingData)
```

AST · строки 557–563

```
559 Вызывает ensureMsgf(TrackingData.NumEntitiesOnLane >= 1, TEXT("OnExitTrackedLane should not be called more often than OnEnterTrackedLane"))
560 Операция — --TrackingData.NumEntitiesOnLane
562 Вызывает UE_VLOG_UELOG(this, LogMassNavigation, Verbose, TEXT("[%s] exits lane %d. Num entities on lane: %d"), *Entity.DebugGetDescription(), LaneIndex, TrackingData.NumEntitiesOnLane)
```

<a id="sym-29798"></a>

## UMassCrowdSubsystem::AcquireWaitingSlot

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdSubsystem.cpp, строка 565 · function

```
int32 UMassCrowdSubsystem::AcquireWaitingSlot(const FMassEntityHandle Entity,const FVector & EntityPosition,const FZoneGraphLaneHandle LaneHandle,FVector & OutSlotPosition,FVector & OutSlotDirection)
```

AST · строки 565–639

```
568 Если (!LaneHandle.IsValid())
570   Возвращает INDEX_NONE
573 Вызывает checkf(RegisteredLaneData.IsValidIndex(LaneHandle.DataHandle.Index), TEXT("Storage must have been allocated before creating lane data"))
574 Объявляет — FRegisteredCrowdLaneData& CrowdLaneData = RegisteredLaneData[LaneHandle.DataHandle.Index];
576 Объявляет — int32 BestSlotIndex = INDEX_NONE;
577 Объявляет — FVector BestSlotPosition = FVector::ZeroVector;
578 Объявляет — FVector BestSlotForward = FVector::ForwardVector;
580 Объявляет — const FCrowdTrackingLaneData* TrackingData = CrowdLaneData.LaneToTrackingDataLookup.Find(LaneHandle.Index);
581 Если (TrackingData && TrackingData->WaitAreaIndex != INDEX_NONE)
583   Объявляет — FCrowdWaitAreaData& WaitArea = CrowdLaneData.WaitAreas[TrackingData->WaitAreaIndex];
585   Если (!WaitArea.IsFull())
587     Вызывает check(WaitArea.NumFreeSlots > 0)
591     Объявляет — FVector::FReal BestDistanceSq = 0.;
592     Цикл — for (int32 SlotIndex = 0; SlotIndex < WaitArea.Slots.Num(); SlotIndex++)
594       Объявляет — const FCrowdWaitSlot& Slot = WaitArea.Slots[SlotIndex];
595       Если (!Slot.bOccupied)
597         Объявляет — const FVector::FReal DistanceToSlotSq = FVector::DistSquared(EntityPosition, Slot.Position);
598         Если (DistanceToSlotSq > BestDistanceSq)
600           Записывает в BestDistanceSq значение DistanceToSlotSq
601           Записывает в BestSlotPosition значение Slot.Position
602           Записывает в BestSlotForward значение Slot.Forward
603           Записывает в BestSlotIndex значение SlotIndex
608     Если (BestSlotIndex != INDEX_NONE)
610       Записывает в WaitArea.Slots[BestSlotIndex].bOccupied значение true
611       Операция — WaitArea.NumFreeSlots--
615     Если (WaitArea.IsFull())
617       Перебор — for (const FZoneGraphLaneHandle ConnectedLaneHandle : WaitArea.ConnectedLanes)
619         Если (const FZoneGraphCrowdLaneData* LaneData = GetMutableCrowdLaneData(ConnectedLaneHandle))
621           Вызывает checkf(ZoneGraphAnnotationSubsystem != nullptr, TEXT("ZoneGraphAnnotationSubsystem should be initialized from the subsystem collection dependencies."))
625           Вызывает ZoneGraphAnnotationSubsystem->SendEvent(FZoneGraphCrowdLaneStateChangeEvent(ConnectedLaneHandle, LaneData->GetState()))
632 Если (BestSlotIndex != INDEX_NONE)
634   Записывает в OutSlotPosition значение BestSlotPosition
635   Записывает в OutSlotDirection значение BestSlotForward
638 Возвращает BestSlotIndex
```

<a id="sym-29799"></a>

## UMassCrowdSubsystem::ReleaseWaitingSlot

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdSubsystem.cpp, строка 641 · function

```
void UMassCrowdSubsystem::ReleaseWaitingSlot(const FMassEntityHandle Entity,const FZoneGraphLaneHandle LaneHandle,const int32 SlotIndex)
```

AST с фрагментами · строки 641–695

```
643 Если (!LaneHandle.IsValid())
645   Завершает вызов без значения
648 Вызывает checkf(RegisteredLaneData.IsValidIndex(LaneHandle.DataHandle.Index), TEXT("Storage must have been allocated before creating lane data"))
649 Объявляет — FRegisteredCrowdLaneData& CrowdLaneData = RegisteredLaneData[LaneHandle.DataHandle.Index];
651 Объявляет — const FCrowdTrackingLaneData* TrackingData = CrowdLaneData.LaneToTrackingDataLookup.Find(LaneHandle.Index);
653 Если (TrackingData && TrackingData->WaitAreaIndex != INDEX_NONE)
655   Объявляет — FCrowdWaitAreaData& WaitArea = CrowdLaneData.WaitAreas[TrackingData->WaitAreaIndex];
657   Если (!WaitArea.Slots.IsValidIndex(SlotIndex))
659     Вызывает UE_VLOG_UELOG(this, LogMassNavigation, Error, TEXT("%s Trying to release invalid slot index %d (max %d) on lane %d"), *Entity.DebugGetDescription(), SlotIndex, WaitArea.Slots.Num(), LaneHandle.Index)
661     Завершает вызов без значения
664   Объявляет — const bool bWasFull = WaitArea.IsFull();
666   Если (WaitArea.Slots[SlotIndex].bOccupied == false)
668     Вызывает UE_VLOG_UELOG(this, LogMassNavigation, Error, TEXT("%s Trying to release already released waiting slot %d on lane %d"), *Entity.DebugGetDescription(), SlotIndex, LaneHandle.Index)
671   Иначе
673     Записывает в WaitArea.Slots[SlotIndex].bOccupied значение false
674     Операция — WaitArea.NumFreeSlots++
676     Вызывает check(WaitArea.NumFreeSlots <= WaitArea.Slots.Num())
680   Если (bWasFull)
682     Перебор — for (const FZoneGraphLaneHandle ConnectedLaneHandle : WaitArea.ConnectedLanes)
684       Если (const FZoneGraphCrowdLaneData* LaneData = GetMutableCrowdLaneData(ConnectedLaneHandle))
686         Вызывает checkf(ZoneGraphAnnotationSubsystem != nullptr, TEXT("ZoneGraphAnnotationSubsystem should be initialized from the subsystem collection dependencies."))
690         Вызывает ZoneGraphAnnotationSubsystem->SendEvent(FZoneGraphCrowdLaneStateChangeEvent(ConnectedLaneHandle, LaneData->GetState()))
```

<a id="sym-29800"></a>

## UMassCrowdVisualizationLODProcessor::UMassCrowdVisualizationLODProcessor

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdVisualizationLODProcessor.cpp, строка 35 · function

```
UMassCrowdVisualizationLODProcessor::UMassCrowdVisualizationLODProcessor()
```

AST · строки 35–43

```
37 Записывает в bAutoRegisterWithProcessingPhases значение true
39 Записывает в ExecutionFlags значение (int32)(EProcessorExecutionFlags::Client | EProcessorExecutionFlags::Standalone)
41 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::LOD
42 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::LODCollector)
```

<a id="sym-29801"></a>

## UMassCrowdVisualizationLODProcessor::ConfigureQueries

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdVisualizationLODProcessor.cpp, строка 45 · function

```
void UMassCrowdVisualizationLODProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 45–55

```
47 Вызывает Super::ConfigureQueries(EntityManager)
49 Вызывает CloseEntityQuery.AddTagRequirement<FMassCrowdTag>(EMassFragmentPresence::All)
50 Вызывает CloseEntityAdjustDistanceQuery.AddTagRequirement<FMassCrowdTag>(EMassFragmentPresence::All)
51 Вызывает FarEntityQuery.AddTagRequirement<FMassCrowdTag>(EMassFragmentPresence::All)
52 Вызывает DebugEntityQuery.AddTagRequirement<FMassCrowdTag>(EMassFragmentPresence::All)
54 Записывает в FilterTag значение FMassCrowdTag::StaticStruct()
```

<a id="sym-29802"></a>

## UMassCrowdVisualizationLODProcessor::Execute

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdVisualizationLODProcessor.cpp, строка 57 · function

```
void UMassCrowdVisualizationLODProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST с фрагментами · строки 57–107

```
59 Вызывает ForceOffLOD((bool)UE::MassCrowd::GCrowdTurnOffVisualization)
61 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CrowdVisualizationLOD)
63 Вызывает Super::Execute(EntityManager, Context)
65 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
66   Если (UE::MassCrowd::bDebugCrowdVisualizationLOD)
68     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DebugDisplayLOD)
70     Если (UWorld* DebugDrawingWorld = UE::Mass::Debug::GetDebugDrawWorld(Context))
72       Вызывает DebugEntityQuery.ForEachEntityChunk(Context, [DebugDrawingWorld](FMassExecutionContext& Context) { FMassVisualizationLODSharedFragment& LODSharedFragment = Context.GetMutableSharedFragment<FMassVisualizationLODSharedFragment>(); const TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>(); const TConstArrayView<FMassRepresentationLODFragment> VisualizationLODList = Context.GetFragmentView<FMassRepresentationLODFragment>(); LODSharedFragment.LODCalculator.DebugDisplayLOD(Context, VisualizationLODList, LocationList, DebugDrawingWorld); })
83 Если (UE::MassCrowd::bDebugShowISMUnderSpecifiedRange > 0)
85   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ShowISMUnderSpecifiedRange)
86   Если (UWorld* DebugDrawingWorld = UE::Mass::Debug::GetDebugDrawWorld(Context))
88     Вызывает DebugEntityQuery.ForEachEntityChunk(Context, [DebugDrawingWorld](FMassExecutionContext& Context) { const TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>(); const TConstArrayView<FMassRepresentationFragment> RepresentationFragmentList = Context.GetFragmentView<FMassRepresentationFragment>(); const TConstArrayView<FMassViewerInfoFragment> LODInfoFragmentList = Context.GetFragmentView<FMassViewerInfoFragment>(); const float SpecifiedRangeSquaredCentimeters = static_cast<float>(FMath::Square(UE::MassCrowd::bDebugShowISMUnderSpecifiedRange * 100)); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { const FMassRepresentationFragment& RepresentationFragment = RepresentationFragmentList[EntityIt]; const FMassViewerInfoFragment& LODInfoFragment = LODInfoFragmentList[EntityIt]; if (UE::Mass::Representation::IsValidMeshRepresentation(RepresentationFragment.CurrentRepresentation) && SpecifiedRangeSquaredCentimeters > LODInfoFragment.ClosestViewerDistanceSq) { const FTransformFragment& EntityLocation = LocationList[EntityIt]; DrawDebugSolidBox(DebugDrawingWorld, EntityLocation.GetTransform().GetLocation() + FVector(0.0f, 0.0f, 150.0f), FVector(50.0f), FColor::Red); } } })
```

<a id="sym-29803"></a>

## UMassCrowdVisualizationLODProcessor::Execute::__anone6c17e920102

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdVisualizationLODProcessor.cpp, строка 73 · function

```
UMassCrowdVisualizationLODProcessor::Execute::__anone6c17e920102(FMassExecutionContext& Context)
```

Лямбда AST · строки 73–78

```
72 Захват лямбды — [DebugDrawingWorld]
74 Объявляет — FMassVisualizationLODSharedFragment& LODSharedFragment = Context.GetMutableSharedFragment<FMassVisualizationLODSharedFragment>();
75 Объявляет — const TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>();
76 Объявляет — const TConstArrayView<FMassRepresentationLODFragment> VisualizationLODList = Context.GetFragmentView<FMassRepresentationLODFragment>();
77 Вызывает LODSharedFragment.LODCalculator.DebugDisplayLOD(Context, VisualizationLODList, LocationList, DebugDrawingWorld)
```

<a id="sym-29804"></a>

## UMassCrowdVisualizationLODProcessor::Execute::__anone6c17e920202

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdVisualizationLODProcessor.cpp, строка 89 · function

```
UMassCrowdVisualizationLODProcessor::Execute::__anone6c17e920202(FMassExecutionContext& Context)
```

Лямбда AST · строки 89–104

```
88 Захват лямбды — [DebugDrawingWorld]
90 Объявляет — const TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>();
91 Объявляет — const TConstArrayView<FMassRepresentationFragment> RepresentationFragmentList = Context.GetFragmentView<FMassRepresentationFragment>();
92 Объявляет — const TConstArrayView<FMassViewerInfoFragment> LODInfoFragmentList = Context.GetFragmentView<FMassViewerInfoFragment>();
93 Объявляет — const float SpecifiedRangeSquaredCentimeters = static_cast<float>(FMath::Square(UE::MassCrowd::bDebugShowISMUnderSpecifiedRange * 100));
94 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
96   Объявляет — const FMassRepresentationFragment& RepresentationFragment = RepresentationFragmentList[EntityIt];
97   Объявляет — const FMassViewerInfoFragment& LODInfoFragment = LODInfoFragmentList[EntityIt];
98   Если (UE::Mass::Representation::IsValidMeshRepresentation(RepresentationFragment.CurrentRepresentation) && SpecifiedRangeSquaredCentimeters > LODInfoFragment.ClosestViewerDistanceSq)
100     Объявляет — const FTransformFragment& EntityLocation = LocationList[EntityIt];
101     Вызывает DrawDebugSolidBox(DebugDrawingWorld, EntityLocation.GetTransform().GetLocation() + FVector(0.0f, 0.0f, 150.0f), FVector(50.0f), FColor::Red)
```

<a id="sym-29805"></a>

## UMassCrowdLODCollectorProcessor::UMassCrowdLODCollectorProcessor

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdVisualizationLODProcessor.cpp, строка 112 · function

```
UMassCrowdLODCollectorProcessor::UMassCrowdLODCollectorProcessor()
```

Выполняет присваивание bAutoRegisterWithProcessingPhases из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 112–115

```
114 Записывает в bAutoRegisterWithProcessingPhases значение true
```

<a id="sym-29806"></a>

## UMassCrowdLODCollectorProcessor::ConfigureQueries

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdVisualizationLODProcessor.cpp, строка 117 · function

```
void UMassCrowdLODCollectorProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 117–125

```
119 Вызывает Super::ConfigureQueries(EntityManager)
121 Вызывает EntityQuery_VisibleRangeAndOnLOD.AddTagRequirement<FMassCrowdTag>(EMassFragmentPresence::All)
122 Вызывает EntityQuery_VisibleRangeOnly.AddTagRequirement<FMassCrowdTag>(EMassFragmentPresence::All)
123 Вызывает EntityQuery_OnLODOnly.AddTagRequirement<FMassCrowdTag>(EMassFragmentPresence::All)
124 Вызывает EntityQuery_NotVisibleRangeAndOffLOD.AddTagRequirement<FMassCrowdTag>(EMassFragmentPresence::All)
```

<a id="sym-29807"></a>

## UMassCrowdVisualizationProcessor::UMassCrowdVisualizationProcessor

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdVisualizationProcessor.cpp, строка 20 · function

```
UMassCrowdVisualizationProcessor::UMassCrowdVisualizationProcessor()
```

AST · строки 20–29

```
22 Записывает в ExecutionFlags значение (int32)(EProcessorExecutionFlags::Client | EProcessorExecutionFlags::Standalone)
24 Записывает в bAutoRegisterWithProcessingPhases значение true
26 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::LOD)
28 Записывает в bRequiresGameThreadExecution значение true
```

<a id="sym-29808"></a>

## UMassCrowdVisualizationProcessor::ConfigureQueries

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdVisualizationProcessor.cpp, строка 31 · function

```
void UMassCrowdVisualizationProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 31–35

```
33 Вызывает Super::ConfigureQueries(EntityManager)
34 Вызывает EntityQuery.AddTagRequirement<FMassCrowdTag>(EMassFragmentPresence::All)
```

<a id="sym-29809"></a>

## UMassDebugCrowdVisualizationProcessor::UMassDebugCrowdVisualizationProcessor

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdVisualizationProcessor.cpp, строка 40 · function

```
UMassDebugCrowdVisualizationProcessor::UMassDebugCrowdVisualizationProcessor()
```

AST · строки 40–49

```
41 Инициализирует — : EntityQuery(*this)
43 Записывает в ExecutionFlags значение (int32)(EProcessorExecutionFlags::Client | EProcessorExecutionFlags::Standalone)
45 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::LOD)
46 Вызывает ExecutionOrder.ExecuteAfter.Add(UMassCrowdVisualizationProcessor::StaticClass()->GetFName())
48 Записывает в bRequiresGameThreadExecution значение true
```

<a id="sym-29810"></a>

## UMassDebugCrowdVisualizationProcessor::ConfigureQueries

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdVisualizationProcessor.cpp, строка 51 · function

```
void UMassDebugCrowdVisualizationProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 51–59

```
53 Вызывает EntityQuery.AddTagRequirement<FMassCrowdTag>(EMassFragmentPresence::All)
55 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
56 Вызывает EntityQuery.AddRequirement<FMassRepresentationFragment>(EMassFragmentAccess::ReadWrite)
57 Вызывает EntityQuery.AddRequirement<FMassActorFragment>(EMassFragmentAccess::ReadWrite)
58 Вызывает EntityQuery.RequireMutatingWorldAccess()
```

<a id="sym-29811"></a>

## UMassDebugCrowdVisualizationProcessor::InitializeInternal

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdVisualizationProcessor.cpp, строка 61 · function

```
void UMassDebugCrowdVisualizationProcessor::InitializeInternal(UObject & Owner,const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 61–67

```
63 Вызывает Super::InitializeInternal(Owner, EntityManager)
65 Записывает в World значение Owner.GetWorld()
66 Вызывает check(World)
```

<a id="sym-29812"></a>

## UMassDebugCrowdVisualizationProcessor::Execute

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdVisualizationProcessor.cpp, строка 69 · function

```
void UMassDebugCrowdVisualizationProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST с фрагментами · строки 69–101

```
71 Если (UE::MassCrowd::bDebugCrowdVisualType)
73   Вызывает check(World)
75   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DebugDisplayVisualType)
77   Вызывает EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { const TConstArrayView<FMassRepresentationFragment> VisualizationList = Context.GetFragmentView<FMassRepresentationFragment>(); const TConstArrayView<FMassActorFragment> ActorList = Context.GetFragmentView<FMassActorFragment>(); const TConstArrayView<FTransformFragment> EntityLocationList = Context.GetFragmentView<FTransformFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { const FTransformFragment& EntityLocation = EntityLocationList[EntityIt]; const FMassRepresentationFragment& Visualization = VisualizationList[EntityIt]; const FMassActorFragment& ActorInfo = ActorList[EntityIt]; const int32 RepresentationTypeIdx = (int32)Visualization.CurrentRepresentation; // Show replicated actors if (ActorInfo.IsValid() && !ActorInfo.IsOwnedByMass()) { DrawDebugBox(World, EntityLocation.GetTransform().GetLocation() + FVector(0.0f, 0.0f, 120.0f), FVector(25.0f), UE::Mass::Representation::RepresentationTypeColors[RepresentationTypeIdx]); } else { DrawDebugSolidBox(World, EntityLocation.GetTransform().GetLocation() + FVector(0.0f, 0.0f, 120.0f), FVector(25.0f), UE::Mass::Representation::RepresentationTypeColors[RepresentationTypeIdx]); } } })
```

<a id="sym-29813"></a>

## UMassDebugCrowdVisualizationProcessor::Execute::__anon24a835b30102

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdVisualizationProcessor.cpp, строка 78 · function

```
UMassDebugCrowdVisualizationProcessor::Execute::__anon24a835b30102(FMassExecutionContext& Context)
```

Лямбда AST · строки 78–99

```
77 Захват лямбды — [this]
79 Объявляет — const TConstArrayView<FMassRepresentationFragment> VisualizationList = Context.GetFragmentView<FMassRepresentationFragment>();
80 Объявляет — const TConstArrayView<FMassActorFragment> ActorList = Context.GetFragmentView<FMassActorFragment>();
81 Объявляет — const TConstArrayView<FTransformFragment> EntityLocationList = Context.GetFragmentView<FTransformFragment>();
83 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
85   Объявляет — const FTransformFragment& EntityLocation = EntityLocationList[EntityIt];
86   Объявляет — const FMassRepresentationFragment& Visualization = VisualizationList[EntityIt];
87   Объявляет — const FMassActorFragment& ActorInfo = ActorList[EntityIt];
88   Объявляет — const int32 RepresentationTypeIdx = (int32)Visualization.CurrentRepresentation;
90   Если (ActorInfo.IsValid() && !ActorInfo.IsOwnedByMass())
92     Вызывает DrawDebugBox(World, EntityLocation.GetTransform().GetLocation() + FVector(0.0f, 0.0f, 120.0f), FVector(25.0f), UE::Mass::Representation::RepresentationTypeColors[RepresentationTypeIdx])
94   Иначе
96     Вызывает DrawDebugSolidBox(World, EntityLocation.GetTransform().GetLocation() + FVector(0.0f, 0.0f, 120.0f), FVector(25.0f), UE::Mass::Representation::RepresentationTypeColors[RepresentationTypeIdx])
```

<a id="sym-29814"></a>

## UMassCrowdVisualizationTrait::UMassCrowdVisualizationTrait

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdVisualizationTrait.cpp, строка 11 · function

```
UMassCrowdVisualizationTrait::UMassCrowdVisualizationTrait()
```

AST · строки 11–47

```
14 Записывает в RepresentationSubsystemClass значение UMassCrowdRepresentationSubsystem::StaticClass()
15 Записывает в Params.RepresentationActorManagementClass значение UMassCrowdRepresentationActorManagement::StaticClass()
16 Записывает в Params.LODRepresentation[EMassLOD::High] значение EMassRepresentationType::HighResSpawnedActor
17 Записывает в Params.LODRepresentation[EMassLOD::Medium] значение EMassRepresentationType::LowResSpawnedActor
18 Записывает в Params.LODRepresentation[EMassLOD::Low] значение EMassRepresentationType::StaticMeshInstance
19 Записывает в Params.LODRepresentation[EMassLOD::Off] значение EMassRepresentationType::None
21 Записывает в Params.bKeepLowResActors значение true
22 Записывает в Params.bKeepActorExtraFrame значение true
23 Записывает в Params.bSpreadFirstVisualizationUpdate значение false
24 Записывает в Params.WorldPartitionGridNameContainingCollision значение NAME_None
25 Записывает в Params.NotVisibleUpdateRate значение 0.5f
27 Записывает в LODParams.BaseLODDistance[EMassLOD::High] значение 0.f
28 Записывает в LODParams.BaseLODDistance[EMassLOD::Medium] значение 500.f
29 Записывает в LODParams.BaseLODDistance[EMassLOD::Low] значение 1000.f
30 Записывает в LODParams.BaseLODDistance[EMassLOD::Off] значение 5000.f
32 Записывает в LODParams.VisibleLODDistance[EMassLOD::High] значение 0.f
33 Записывает в LODParams.VisibleLODDistance[EMassLOD::Medium] значение 1000.f
34 Записывает в LODParams.VisibleLODDistance[EMassLOD::Low] значение 5000.f
35 Записывает в LODParams.VisibleLODDistance[EMassLOD::Off] значение 10000.f
37 Записывает в LODParams.LODMaxCount[EMassLOD::High] значение 10
38 Записывает в LODParams.LODMaxCount[EMassLOD::Medium] значение 20
39 Записывает в LODParams.LODMaxCount[EMassLOD::Low] значение 500
40 Записывает в LODParams.LODMaxCount[EMassLOD::Off] значение TNumericLimits<int32>::Max()
42 Записывает в LODParams.BufferHysteresisOnDistancePercentage значение 20.0f
43 Записывает в LODParams.DistanceToFrustum значение 0.0f
44 Записывает в LODParams.DistanceToFrustumHysteresis значение 0.0f
46 Записывает в LODParams.FilterTag значение FMassCrowdTag::StaticStruct()
```

<a id="sym-29815"></a>

## UMassCrowdVisualizationTrait::BuildTemplate

Plugins/AI/MassCrowd/Source/MassCrowd/Private/MassCrowdVisualizationTrait.cpp, строка 49 · function

```
void UMassCrowdVisualizationTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

AST · строки 49–55

```
52 Вызывает Super::BuildTemplate(BuildContext, World)
54 Вызывает BuildContext.RequireTag<FMassCrowdTag>()
```

<a id="sym-29816"></a>

## FMassCrowdClaimWaitSlotTask::FMassCrowdClaimWaitSlotTask

Plugins/AI/MassCrowd/Source/MassCrowd/Private/Tasks/MassCrowdClaimWaitSlotTask.cpp, строка 13 · function

```
FMassCrowdClaimWaitSlotTask::FMassCrowdClaimWaitSlotTask()
```

Выполняет присваивание bShouldStateChangeOnReselect из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 13–17

```
16 Записывает в bShouldStateChangeOnReselect значение false
```

<a id="sym-29817"></a>

## FMassCrowdClaimWaitSlotTask::Link

Plugins/AI/MassCrowd/Source/MassCrowd/Private/Tasks/MassCrowdClaimWaitSlotTask.cpp, строка 19 · function

```
bool FMassCrowdClaimWaitSlotTask::Link(FStateTreeLinker & Linker)
```

AST · строки 19–26

```
21 Вызывает Linker.LinkExternalData(LocationHandle)
22 Вызывает Linker.LinkExternalData(MoveTargetHandle)
23 Вызывает Linker.LinkExternalData(CrowdSubsystemHandle)
25 Возвращает true
```

<a id="sym-29818"></a>

## FMassCrowdClaimWaitSlotTask::GetDependencies

Plugins/AI/MassCrowd/Source/MassCrowd/Private/Tasks/MassCrowdClaimWaitSlotTask.cpp, строка 28 · function

```
void FMassCrowdClaimWaitSlotTask::GetDependencies(UE::MassBehavior::FStateTreeDependencyBuilder & Builder) const
```

AST · строки 28–33

```
30 Вызывает Builder.AddReadOnly<FMassZoneGraphLaneLocationFragment>()
31 Вызывает Builder.AddReadOnly<FMassMoveTargetFragment>()
32 Вызывает Builder.AddReadWrite(CrowdSubsystemHandle)
```

<a id="sym-29819"></a>

## FMassCrowdClaimWaitSlotTask::EnterState

Plugins/AI/MassCrowd/Source/MassCrowd/Private/Tasks/MassCrowdClaimWaitSlotTask.cpp, строка 35 · function

```
EStateTreeRunStatus FMassCrowdClaimWaitSlotTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 35–69

```
37 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
39 Объявляет — const FMassStateTreeExecutionContext& MassContext = static_cast<FMassStateTreeExecutionContext&>(Context);
40 Объявляет — const FMassEntityHandle Entity = MassContext.GetEntity();
42 Объявляет — const FMassZoneGraphLaneLocationFragment& LaneLocation = Context.GetExternalData(LocationHandle);
43 Объявляет — const FMassMoveTargetFragment& MoveTarget = Context.GetExternalData(MoveTargetHandle);
44 Объявляет — UMassCrowdSubsystem& CrowdSubsystem = Context.GetExternalData(CrowdSubsystemHandle);
46 Объявляет — FVector SlotPosition = FVector::ZeroVector;
47 Объявляет — FVector SlotDirection = FVector::ForwardVector;
48 Записывает в InstanceData.WaitingSlotIndex значение CrowdSubsystem.AcquireWaitingSlot(Entity, MoveTarget.Center, LaneLocation.LaneHandle, SlotPosition, SlotDirection)
49 Если (InstanceData.WaitingSlotIndex == INDEX_NONE)
52   Возвращает EStateTreeRunStatus::Failed
55 Записывает в InstanceData.AcquiredLane значение LaneLocation.LaneHandle
57 Записывает в InstanceData.WaitSlotLocation.LaneHandle значение LaneLocation.LaneHandle
58 Записывает в InstanceData.WaitSlotLocation.NextExitLinkType значение EZoneLaneLinkType::None
59 Вызывает InstanceData.WaitSlotLocation.NextLaneHandle.Reset()
60 Записывает в InstanceData.WaitSlotLocation.bMoveReverse значение false
61 Записывает в InstanceData.WaitSlotLocation.EndOfPathIntent значение EMassMovementAction::Stand
62 Записывает в InstanceData.WaitSlotLocation.EndOfPathPosition значение SlotPosition
63 Записывает в InstanceData.WaitSlotLocation.EndOfPathDirection значение SlotDirection
64 Записывает в InstanceData.WaitSlotLocation.TargetDistance значение LaneLocation.LaneLength
66 Вызывает InstanceData.WaitSlotLocation.AnticipationDistance.Set(100.f)
68 Возвращает EStateTreeRunStatus::Running
```

<a id="sym-29820"></a>

## FMassCrowdClaimWaitSlotTask::ExitState

Plugins/AI/MassCrowd/Source/MassCrowd/Private/Tasks/MassCrowdClaimWaitSlotTask.cpp, строка 71 · function

```
void FMassCrowdClaimWaitSlotTask::ExitState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 71–88

```
73 Объявляет — const FMassStateTreeExecutionContext& MassContext = static_cast<FMassStateTreeExecutionContext&>(Context);
74 Объявляет — const FMassEntityHandle Entity = MassContext.GetEntity();
76 Объявляет — UMassCrowdSubsystem& CrowdSubsystem = Context.GetExternalData(CrowdSubsystemHandle);
78 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
80 Если (InstanceData.WaitingSlotIndex != INDEX_NONE)
82   Вызывает CrowdSubsystem.ReleaseWaitingSlot(Entity, InstanceData.AcquiredLane, InstanceData.WaitingSlotIndex)
85 Записывает в InstanceData.WaitingSlotIndex значение INDEX_NONE
86 Вызывает InstanceData.AcquiredLane.Reset()
87 Вызывает InstanceData.WaitSlotLocation.Reset()
```

<a id="sym-29821"></a>

## FMassZoneGraphFindWanderTarget::FMassZoneGraphFindWanderTarget

Plugins/AI/MassCrowd/Source/MassCrowd/Private/Tasks/MassZoneGraphFindWanderTarget.cpp, строка 19 · function

```
FMassZoneGraphFindWanderTarget::FMassZoneGraphFindWanderTarget()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-29822"></a>

## FMassZoneGraphFindWanderTarget::Link

Plugins/AI/MassCrowd/Source/MassCrowd/Private/Tasks/MassZoneGraphFindWanderTarget.cpp, строка 23 · function

```
bool FMassZoneGraphFindWanderTarget::Link(FStateTreeLinker & Linker)
```

AST · строки 23–31

```
25 Вызывает Linker.LinkExternalData(LocationHandle)
26 Вызывает Linker.LinkExternalData(ZoneGraphSubsystemHandle)
27 Вызывает Linker.LinkExternalData(ZoneGraphAnnotationSubsystemHandle)
28 Вызывает Linker.LinkExternalData(MassCrowdSubsystemHandle)
30 Возвращает true
```

<a id="sym-29823"></a>

## FMassZoneGraphFindWanderTarget::GetDependencies

Plugins/AI/MassCrowd/Source/MassCrowd/Private/Tasks/MassZoneGraphFindWanderTarget.cpp, строка 33 · function

```
void FMassZoneGraphFindWanderTarget::GetDependencies(UE::MassBehavior::FStateTreeDependencyBuilder & Builder) const
```

AST · строки 33–39

```
35 Вызывает Builder.AddReadOnly(LocationHandle)
36 Вызывает Builder.AddReadOnly(ZoneGraphSubsystemHandle)
37 Вызывает Builder.AddReadOnly(ZoneGraphAnnotationSubsystemHandle)
38 Вызывает Builder.AddReadOnly(MassCrowdSubsystemHandle)
```

<a id="sym-29824"></a>

## FMassZoneGraphFindWanderTarget::EnterState

Plugins/AI/MassCrowd/Source/MassCrowd/Private/Tasks/MassZoneGraphFindWanderTarget.cpp, строка 41 · function

```
EStateTreeRunStatus FMassZoneGraphFindWanderTarget::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 41–163

```
43 Объявляет — const FMassStateTreeExecutionContext& MassContext = static_cast<FMassStateTreeExecutionContext&>(Context);
45 Объявляет — const FMassZoneGraphLaneLocationFragment& LaneLocation = Context.GetExternalData(LocationHandle);
46 Объявляет — const UZoneGraphSubsystem& ZoneGraphSubsystem = Context.GetExternalData(ZoneGraphSubsystemHandle);
47 Объявляет — const UZoneGraphAnnotationSubsystem& ZoneGraphAnnotationSubsystem = Context.GetExternalData(ZoneGraphAnnotationSubsystemHandle);
48 Объявляет — const UMassCrowdSubsystem& MassCrowdSubsystem = Context.GetExternalData(MassCrowdSubsystemHandle);
50 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
52 Объявляет — bool bDisplayDebug = false;
53 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
54   Записывает в bDisplayDebug значение UE::Mass::Debug::IsDebuggingEntity(MassContext.GetEntity())
57 Если (!LaneLocation.LaneHandle.IsValid())
59   Вызывает MASSBEHAVIOR_LOG(Error, TEXT("Invalid lane location."))
60   Возвращает EStateTreeRunStatus::Failed
63 Объявляет — const FZoneGraphStorage* ZoneGraphStorage = ZoneGraphSubsystem.GetZoneGraphStorage(LaneLocation.LaneHandle.DataHandle);
64 Если (!ZoneGraphStorage)
66   Вызывает MASSBEHAVIOR_LOG(Error, TEXT("Missing ZoneGraph Storage for current lane %s."), *LaneLocation.LaneHandle.ToString())
67   Возвращает EStateTreeRunStatus::Failed
70 Объявляет — const float MoveDistance = GetDefault<UMassCrowdSettings>()->GetMoveDistance();
72 Записывает в InstanceData.WanderTargetLocation.LaneHandle значение LaneLocation.LaneHandle
73 Записывает в InstanceData.WanderTargetLocation.TargetDistance значение LaneLocation.DistanceAlongLane + MoveDistance
74 Записывает в InstanceData.WanderTargetLocation.NextExitLinkType значение EZoneLaneLinkType::None
75 Вызывает InstanceData.WanderTargetLocation.NextLaneHandle.Reset()
76 Записывает в InstanceData.WanderTargetLocation.bMoveReverse значение false
77 Записывает в InstanceData.WanderTargetLocation.EndOfPathIntent значение EMassMovementAction::Move
79 Если (bDisplayDebug)
81   Вызывает MASSBEHAVIOR_LOG(Log, TEXT("Find wander target."))
84 Объявляет — EStateTreeRunStatus Status = EStateTreeRunStatus::Running;
87 Если (InstanceData.WanderTargetLocation.TargetDistance > LaneLocation.LaneLength)
89   Записывает в InstanceData.WanderTargetLocation.TargetDistance значение FMath::Min(InstanceData.WanderTargetLocation.TargetDistance, LaneLocation.LaneLength)
91   Операция — typedef TTuple<const FZoneGraphLinkedLane, const float> FBranchingCandidate;
92   Объявляет — TArray<FBranchingCandidate, TInlineAllocator<8>> Candidates;
93   Объявляет — float CombinedWeight = 0.f;
95   Объявляет — auto FindCandidates = [this, &ZoneGraphAnnotationSubsystem, &MassCrowdSubsystem, ZoneGraphStorage, LaneLocation, &Candidates, &CombinedWeight](const EZoneLaneLinkType Type)-> bool { TArray<FZoneGraphLinkedLane> LinkedLanes; UE::ZoneGraph::Query::GetLinkedLanes(*ZoneGraphStorage, LaneLocation.LaneHandle, Type, EZoneLaneLinkFlags::All, EZoneLaneLinkFlags::None, LinkedLanes); for (const FZoneGraphLinkedLane& LinkedLane : LinkedLanes) { // Apply tag filter const FZoneGraphTagMask BehaviorTags = ZoneGraphAnnotationSubsystem.GetAnnotationTags(LinkedLane.DestLane); if (!AllowedAnnotationTags.Pass(BehaviorTags)) { continue; } // Add new candidate with its selection weight based on density const FZoneGraphTagMask& LaneTagMask = ZoneGraphStorage->Lanes[LinkedLane.DestLane.Index].Tags; const float Weight = MassCrowdSubsystem.GetDensityWeight(LinkedLane.DestLane, LaneTagMask); CombinedWeight += Weight; Candidates.Add(MakeTuple(LinkedLane, CombinedWeight)); } return !Candidates.IsEmpty(); };
119   Если (FindCandidates(EZoneLaneLinkType::Outgoing))
121     Записывает в InstanceData.WanderTargetLocation.NextExitLinkType значение EZoneLaneLinkType::Outgoing
123   Иначе
128     Записывает в InstanceData.WanderTargetLocation.TargetDistance значение LaneLocation.DistanceAlongLane
131     Если (FindCandidates(EZoneLaneLinkType::Adjacent))
135       Записывает в InstanceData.WanderTargetLocation.NextExitLinkType значение EZoneLaneLinkType::Adjacent
139   Если (Candidates.IsEmpty())
142     Вызывает InstanceData.WanderTargetLocation.Reset()
143     Записывает в Status значение EStateTreeRunStatus::Failed
145   Иначе
148     Объявляет — const float Rand = FMath::RandRange(0.f, CombinedWeight);
149     Перебор — for (const FBranchingCandidate& Candidate : Candidates)
151       Объявляет — const float CandidateCombinedWeight = Candidate.Get<1>();
152       Если (Rand < CandidateCombinedWeight)
154         Объявляет — const FZoneGraphLinkedLane& LinkedLane = Candidate.Get<0>();
155         Записывает в InstanceData.WanderTargetLocation.NextLaneHandle значение LinkedLane.DestLane
156         Выходит из ближайшего цикла или switch — break;
162 Возвращает Status
```

<a id="sym-29825"></a>

## FMassZoneGraphFindWanderTarget::EnterState::__anond67de3ae0102

Plugins/AI/MassCrowd/Source/MassCrowd/Private/Tasks/MassZoneGraphFindWanderTarget.cpp, строка 96 · function

```
bool FMassZoneGraphFindWanderTarget::EnterState::__anond67de3ae0102(const EZoneLaneLinkType Type)
```

Лямбда AST · строки 96–117

```
95 Захват лямбды — [this, &ZoneGraphAnnotationSubsystem, &MassCrowdSubsystem, ZoneGraphStorage, LaneLocation, &Candidates, &CombinedWeight]
97 Объявляет — TArray<FZoneGraphLinkedLane> LinkedLanes;
98 Вызывает UE::ZoneGraph::Query::GetLinkedLanes(*ZoneGraphStorage, LaneLocation.LaneHandle, Type, EZoneLaneLinkFlags::All, EZoneLaneLinkFlags::None, LinkedLanes)
100 Перебор — for (const FZoneGraphLinkedLane& LinkedLane : LinkedLanes)
103   Объявляет — const FZoneGraphTagMask BehaviorTags = ZoneGraphAnnotationSubsystem.GetAnnotationTags(LinkedLane.DestLane);
104   Если (!AllowedAnnotationTags.Pass(BehaviorTags))
106     Переходит к следующей итерации — continue;
110   Объявляет — const FZoneGraphTagMask& LaneTagMask = ZoneGraphStorage->Lanes[LinkedLane.DestLane.Index].Tags;
111   Объявляет — const float Weight = MassCrowdSubsystem.GetDensityWeight(LinkedLane.DestLane, LaneTagMask);
112   Обновляет CombinedWeight операцией += с Weight
113   Вызывает Candidates.Add(MakeTuple(LinkedLane, CombinedWeight))
116 Возвращает !Candidates.IsEmpty()
```

<a id="sym-29826"></a>

## UZoneGraphCrowdLaneAnnotations::PostSubsystemsInitialized

Plugins/AI/MassCrowd/Source/MassCrowd/Private/ZoneGraphCrowdLaneAnnotations.cpp, строка 20 · function

```
void UZoneGraphCrowdLaneAnnotations::PostSubsystemsInitialized()
```

AST · строки 20–26

```
22 Вызывает Super::PostSubsystemsInitialized()
24 Записывает в CrowdSubsystem значение UWorld::GetSubsystem<UMassCrowdSubsystem>(GetWorld())
25 Вызывает checkf(CrowdSubsystem, TEXT("Expecting MassCrowdSubsystem to be present."))
```

<a id="sym-29827"></a>

## UZoneGraphCrowdLaneAnnotations::GetAnnotationTags

Plugins/AI/MassCrowd/Source/MassCrowd/Private/ZoneGraphCrowdLaneAnnotations.cpp, строка 28 · function

```
FZoneGraphTagMask UZoneGraphCrowdLaneAnnotations::GetAnnotationTags() const
```

AST · строки 28–35

```
30 Объявляет — FZoneGraphTagMask AllTags;
31 Вызывает AllTags.Add(CloseLaneTag)
32 Вызывает AllTags.Add(WaitingLaneTag)
34 Возвращает AllTags
```

<a id="sym-29828"></a>

## UZoneGraphCrowdLaneAnnotations::HandleEvents

Plugins/AI/MassCrowd/Source/MassCrowd/Private/ZoneGraphCrowdLaneAnnotations.cpp, строка 37 · function

```
void UZoneGraphCrowdLaneAnnotations::HandleEvents(const FInstancedStructContainer & Events)
```

AST · строки 37–46

```
39 Перебор — for (FConstStructView Event : Events)
41   Если (const FZoneGraphCrowdLaneStateChangeEvent* const StateChangeEvent = Event.GetPtr<const FZoneGraphCrowdLaneStateChangeEvent>())
43     Вызывает StateChangeEvents.Add(*StateChangeEvent)
```

<a id="sym-29829"></a>

## UZoneGraphCrowdLaneAnnotations::TickAnnotation

Plugins/AI/MassCrowd/Source/MassCrowd/Private/ZoneGraphCrowdLaneAnnotations.cpp, строка 48 · function

```
void UZoneGraphCrowdLaneAnnotations::TickAnnotation(const float DeltaTime,FZoneGraphAnnotationTagContainer & AnnotationTagContainer)
```

AST · строки 48–96

```
50 Если (!CloseLaneTag.IsValid())
52   Завершает вызов без значения
55 Объявляет — FZoneGraphTagMask AllTags;
56 Вызывает AllTags.Add(CloseLaneTag)
57 Вызывает AllTags.Add(WaitingLaneTag)
60 Перебор — for (const FZoneGraphCrowdLaneStateChangeEvent& Event : StateChangeEvents)
62   Если (Event.Lane.IsValid())
64     Объявляет — TArrayView<FZoneGraphTagMask> LaneTags = AnnotationTagContainer.GetMutableAnnotationTagsForData(Event.Lane.DataHandle);
65     Объявляет — FZoneGraphTagMask& LaneTagMask = LaneTags[Event.Lane.Index];
67     Вызывает LaneTagMask.Remove(AllTags)
69     Если (Event.State == ECrowdLaneState::Closed)
71       Объявляет — const FCrowdWaitAreaData* WaitArea = CrowdSubsystem->GetCrowdWaitingAreaData(Event.Lane);
73       Если (WaitArea && !WaitArea->IsFull())
75         Вызывает LaneTagMask.Add(WaitingLaneTag)
77       Иначе
79         Вызывает LaneTagMask.Add(CloseLaneTag)
83   Иначе
85     Вызывает UE_VLOG_UELOG(this, LogMassNavigation, Warning, TEXT("Trying to set lane state %s on an invalid lane %s\n"), *UEnum::GetValueAsString(Event.State), *Event.Lane.ToString())
88 Вызывает StateChangeEvents.Reset()
90 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
91   Если (bEnableDebugDrawing)
93     Вызывает MarkRenderStateDirty()
```

<a id="sym-29830"></a>

## UZoneGraphCrowdLaneAnnotations::DebugDraw

Plugins/AI/MassCrowd/Source/MassCrowd/Private/ZoneGraphCrowdLaneAnnotations.cpp, строка 99 · function

```
void UZoneGraphCrowdLaneAnnotations::DebugDraw(FZoneGraphAnnotationSceneProxy * DebugProxy)
```

AST · строки 99–199

```
101 Объявляет — UZoneGraphSubsystem* ZoneGraph = UWorld::GetSubsystem<UZoneGraphSubsystem>(GetWorld());
102 Объявляет — UZoneGraphAnnotationSubsystem* ZoneGraphAnnotationSubsystem = UWorld::GetSubsystem<UZoneGraphAnnotationSubsystem>(GetWorld());
103 Если (!ZoneGraph || !ZoneGraphAnnotationSubsystem)
105   Завершает вызов без значения
108 Объявляет — const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>();
109 Вызывает check(ZoneGraphSettings)
111 Объявляет — static const FVector ZOffset(0, 0, 35.0f);
112 Объявляет — static const FLinearColor WaitingColor(FColor(255, 196, 0));
113 Объявляет — static const FLinearColor ClosedColor(FColor(255, 61, 0));
115 Объявляет — FZoneGraphTagMask AllTags;
116 Вызывает AllTags.Add(CloseLaneTag)
117 Вызывает AllTags.Add(WaitingLaneTag)
119 Объявляет — FVector ViewLocation = FVector::ZeroVector;
120 Объявляет — FRotator ViewRotation = FRotator::ZeroRotator;
121 Вызывает GetFirstViewPoint(ViewLocation, ViewRotation)
123 Объявляет — const float DrawDistance = GetMaxDebugDrawDistance();
124 Объявляет — const float DrawDistanceSq = FMath::Square(DrawDistance);
126 Перебор — for (const FRegisteredCrowdLaneData& RegisteredLaneData : CrowdSubsystem->RegisteredLaneData)
128   Объявляет — const FZoneGraphStorage* ZoneStorage = ZoneGraph->GetZoneGraphStorage(RegisteredLaneData.DataHandle);
129   Если (ZoneStorage == nullptr)
131     Переходит к следующей итерации — continue;
134   Перебор — for (const FZoneData& Zone : ZoneStorage->Zones)
136     Объявляет — const FVector::FReal DistanceSq = FVector::DistSquared(ViewLocation, Zone.Bounds.GetCenter());
137     Если (DistanceSq > DrawDistanceSq)
139       Переходит к следующей итерации — continue;
142     Цикл — for (int32 LaneIdx = Zone.LanesBegin; LaneIdx < Zone.LanesEnd; LaneIdx++)
144       Объявляет — const FZoneGraphCrowdLaneData& LaneData = RegisteredLaneData.CrowdLaneDataArray[LaneIdx];
145       Если (LaneData.GetState() == ECrowdLaneState::Closed)
147         Объявляет — const FZoneGraphLaneHandle LaneHandle(LaneIdx, RegisteredLaneData.DataHandle);
149         Объявляет — FLinearColor Color = ClosedColor;
151         Объявляет — const FCrowdWaitAreaData* WaitArea = CrowdSubsystem->GetCrowdWaitingAreaData(LaneHandle);
152         Если (WaitArea && !WaitArea->IsFull())
154           Записывает в Color значение WaitingColor
157         Вызывает UE::ZoneGraph::RenderingUtilities::AppendLane(DebugProxy, *ZoneStorage, LaneHandle, Color.ToFColor(/*sRGB*/true), 4.0f, ZOffset)
162   Объявляет — auto AppendCircleXY = [DebugProxy](const FVector& Center, const float Radius, const FColor Color, const float LineThickness) { static int32 NumDivs = 16; FVector PrevPoint; for (int32 Index = 0; Index <= NumDivs; Index++) { const float Angle = (float)Index / (float)NumDivs * PI * 2.0f; float DirX, DirY; FMath::SinCos(&DirX, &DirY, Angle); const FVector Dir(DirX, DirY, 0.0f); const FVector Point = Center + Dir * Radius; if (Index > 0) { DebugProxy->Lines.Emplace(PrevPoint, Point, Color, LineThickness); } PrevPoint = Point; } };
182   Объявляет — const FColor SlotColor = FColor::Orange;
183   Перебор — for (const FCrowdWaitAreaData& WaitArea : RegisteredLaneData.WaitAreas)
185     Если (WaitArea.Slots.Num() > 0)
187       Объявляет — const FVector::FReal DistanceSq = FVector::DistSquared(ViewLocation, WaitArea.Slots[0].Position);
188       Если (DistanceSq < DrawDistanceSq)
190         Перебор — for (const FCrowdWaitSlot& Slot : WaitArea.Slots)
192           Вызывает AppendCircleXY(Slot.Position + ZOffset, Slot.Radius, SlotColor, 1.0f)
193           Вызывает DebugProxy->Lines.Emplace(Slot.Position + ZOffset, Slot.Position + Slot.Forward * Slot.Radius + ZOffset, SlotColor, 4.0f)
```

<a id="sym-29831"></a>

## UZoneGraphCrowdLaneAnnotations::DebugDraw::__anon31b18ec90102

Plugins/AI/MassCrowd/Source/MassCrowd/Private/ZoneGraphCrowdLaneAnnotations.cpp, строка 163 · function

```
UZoneGraphCrowdLaneAnnotations::DebugDraw::__anon31b18ec90102(const FVector& Center, const float Radius, const FColor Color, const float LineThickness)
```

Лямбда AST · строки 163–180

```
162 Захват лямбды — [DebugProxy]
164 Объявляет — static int32 NumDivs = 16;
166 Объявляет — FVector PrevPoint;
167 Цикл — for (int32 Index = 0; Index <= NumDivs; Index++)
169   Объявляет — const float Angle = (float)Index / (float)NumDivs * PI * 2.0f;
170   Объявляет — float DirX, DirY;
171   Вызывает FMath::SinCos(&DirX, &DirY, Angle)
172   Объявляет — const FVector Dir(DirX, DirY, 0.0f);
173   Объявляет — const FVector Point = Center + Dir * Radius;
174   Если (Index > 0)
176     Вызывает DebugProxy->Lines.Emplace(PrevPoint, Point, Color, LineThickness)
178   Записывает в PrevPoint значение Point
```

<a id="sym-29832"></a>

## UZoneGraphCrowdLaneAnnotations::DebugDrawCanvas

Plugins/AI/MassCrowd/Source/MassCrowd/Private/ZoneGraphCrowdLaneAnnotations.cpp, строка 201 · function

```
void UZoneGraphCrowdLaneAnnotations::DebugDrawCanvas(UCanvas * Canvas,APlayerController *)
```

AST · строки 201–321

```
203 Если (!bEnableDebugDrawing)
205   Завершает вызов без значения
208 Объявляет — const FColor OldDrawColor = Canvas->DrawColor;
209 Объявляет — const UFont* RenderFont = GEngine->GetSmallFont();
211 Объявляет — const FFontRenderInfo FontInfo = Canvas->CreateFontRenderInfo(/*bClipText*/true, /*bEnableShadow*/true);
213 Вызывает Canvas->SetDrawColor(FColor::White)
214 Объявляет — static const FVector ZOffset(0, 0, 35.0f);
216 Объявляет — UZoneGraphSubsystem* ZoneGraph = UWorld::GetSubsystem<UZoneGraphSubsystem>(GetWorld());
217 Объявляет — UZoneGraphAnnotationSubsystem* ZoneGraphAnnotationSubsystem = UWorld::GetSubsystem<UZoneGraphAnnotationSubsystem>(GetWorld());
218 Если (!ZoneGraph)
220   Завершает вызов без значения
223 Если (Canvas->SceneView == nullptr)
225   Завершает вызов без значения
228 Объявляет — const FVector ViewLocation = Canvas->SceneView->ViewLocation;
229 Объявляет — const float DrawDistance = GetMaxDebugDrawDistance() * 0.25f;
230 Объявляет — const FVector::FReal DrawDistanceSq = FMath::Square(DrawDistance);
232 Объявляет — auto InFrustum = [Canvas](const FVector& Location) { return Canvas->SceneView->ViewFrustum.IntersectBox(Location, FVector::ZeroVector); };
237 Перебор — for (const FRegisteredCrowdLaneData& RegisteredLaneData : CrowdSubsystem->RegisteredLaneData)
239   Объявляет — const FZoneGraphStorage* ZoneStorage = RegisteredLaneData.DataHandle.IsValid() ? ZoneGraph->GetZoneGraphStorage(RegisteredLaneData.DataHandle) : nullptr;
240   Если (ZoneStorage == nullptr)
242     Переходит к следующей итерации — continue;
245   Перебор — for (const FZoneData& Zone : ZoneStorage->Zones)
247     Объявляет — const FVector::FReal DistanceSq = FVector::DistSquared(ViewLocation, Zone.Bounds.GetCenter());
248     Если (DistanceSq > DrawDistanceSq)
250       Переходит к следующей итерации — continue;
253     Цикл — for (int32 LaneIdx = Zone.LanesBegin; LaneIdx < Zone.LanesEnd; LaneIdx++)
255       Объявляет — const FZoneGraphLaneHandle LaneHandle(LaneIdx, RegisteredLaneData.DataHandle);
257       Объявляет — FZoneGraphLaneLocation CenterLoc;
258       Вызывает UE::ZoneGraph::Query::CalculateLocationAlongLaneFromRatio(*ZoneStorage, LaneIdx, 0.5f, CenterLoc)
260       Если (!InFrustum(CenterLoc.Position))
262         Переходит к следующей итерации — continue;
265       Объявляет — const FVector ScreenLoc = Canvas->Project(CenterLoc.Position, /*bClampToNearPlane*/false);
268       Если (bDisplayTags)
270         Объявляет — const FZoneGraphTagMask Mask = ZoneGraphAnnotationSubsystem->GetAnnotationTags(LaneHandle);
271         Вызывает Canvas->DrawText(RenderFont, FString::Printf(TEXT("%s\n0x%08X"), *UE::ZoneGraph::Helpers::GetTagMaskString(Mask, TEXT(", ")), Mask.GetValue()) , FloatCastChecked<float>(ScreenLoc.X, UE::LWC::DefaultFloatPrecision) , FloatCastChecked<float>(ScreenLoc.Y, UE::LWC::DefaultFloatPrecision) , /*XScale*/1.0f, /*YScale*/1.0f, FontInfo)
278       Если (const FCrowdTrackingLaneData* TrackingData = RegisteredLaneData.LaneToTrackingDataLookup.Find(LaneIdx))
280         Если (TrackingData->NumEntitiesOnLane > 0)
282           Вызывает Canvas->DrawText(RenderFont, FString::Printf(TEXT("Num Entities: %d"), TrackingData->NumEntitiesOnLane) , FloatCastChecked<float>(ScreenLoc.X, UE::LWC::DefaultFloatPrecision) , FloatCastChecked<float>(ScreenLoc.Y + 20, UE::LWC::DefaultFloatPrecision) , /*XScale*/1.0f, /*YScale*/1.0f, FontInfo)
292   Перебор — for (const FCrowdWaitAreaData& WaitArea : RegisteredLaneData.WaitAreas)
294     Если (WaitArea.Slots.Num() > 0)
296       Объявляет — const FVector::FReal DistanceSq = FVector::DistSquared(ViewLocation, WaitArea.Slots[0].Position);
297       Если (DistanceSq < DrawDistanceSq)
299         Перебор — for (const FCrowdWaitSlot& Slot : WaitArea.Slots)
301           Если (Slot.bOccupied)
303             Если (!InFrustum(Slot.Position + ZOffset))
305               Переходит к следующей итерации — continue;
308             Объявляет — const FVector ScreenLoc = Canvas->Project(Slot.Position + ZOffset);
309             Вызывает Canvas->DrawText(RenderFont, TEXT("OCCUPIED") , FloatCastChecked<float>(ScreenLoc.X, UE::LWC::DefaultFloatPrecision) , FloatCastChecked<float>(ScreenLoc.Y, UE::LWC::DefaultFloatPrecision) , /*XScale*/1.0f, /*YScale*/1.0f, FontInfo)
320 Вызывает Canvas->SetDrawColor(OldDrawColor)
```

<a id="sym-29833"></a>

## UZoneGraphCrowdLaneAnnotations::DebugDrawCanvas::__anon31b18ec90202

Plugins/AI/MassCrowd/Source/MassCrowd/Private/ZoneGraphCrowdLaneAnnotations.cpp, строка 233 · function

```
UZoneGraphCrowdLaneAnnotations::DebugDrawCanvas::__anon31b18ec90202(const FVector& Location)
```

Лямбда AST · строки 233–235

```
232 Захват лямбды — [Canvas]
234 Возвращает Canvas->SceneView->ViewFrustum.IntersectBox(Location, FVector::ZeroVector)
```

<a id="sym-29834"></a>

## IMassCrowdModule::Get

Plugins/AI/MassCrowd/Source/MassCrowd/Public/IMassCrowdModule.h, строка 25 · function

```
IMassCrowdModule & IMassCrowdModule::Get()
```

Границы Ctags · строки 25–28

```
27 Возвращает FModuleManager::LoadModuleChecked<IMassCrowdModule>( "MassCrowd" )
```

<a id="sym-29835"></a>

## IMassCrowdModule::IsAvailable

Plugins/AI/MassCrowd/Source/MassCrowd/Public/IMassCrowdModule.h, строка 35 · function

```
bool IMassCrowdModule::IsAvailable()
```

AST · строки 35–38

```
37 Возвращает FModuleManager::Get().IsModuleLoaded( "MassCrowd" )
```

<a id="sym-29836"></a>

## FMassCrowdClientBubbleHandler::FMassCrowdClientBubbleHandler

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdBubble.h, строка 24 · function

```
FMassCrowdClientBubbleHandler::FMassCrowdClientBubbleHandler()
```

AST · строки 24–27

```
25 Инициализирует — : PathHandler(*this) , TransformHandler(*this)
27 Пустое тело функции.
```

<a id="sym-29837"></a>

## FMassCrowdClientBubbleHandler::GetPathHandler

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdBubble.h, строка 30 · function

```
const FMassClientBubblePathHandler & FMassCrowdClientBubbleHandler::GetPathHandler() const
```

Границы Ctags · строки 30–30

```
30 Возвращает PathHandler
```

<a id="sym-29838"></a>

## FMassCrowdClientBubbleHandler::GetPathHandlerMutable

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdBubble.h, строка 31 · function

```
FMassClientBubblePathHandler & FMassCrowdClientBubbleHandler::GetPathHandlerMutable()
```

Границы Ctags · строки 31–31

```
31 Возвращает PathHandler
```

<a id="sym-29839"></a>

## FMassCrowdClientBubbleHandler::GetTransformHandler

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdBubble.h, строка 33 · function

```
const FMassClientBubbleTransformHandler & FMassCrowdClientBubbleHandler::GetTransformHandler() const
```

Границы Ctags · строки 33–33

```
33 Возвращает TransformHandler
```

<a id="sym-29840"></a>

## FMassCrowdClientBubbleHandler::GetTransformHandlerMutable

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdBubble.h, строка 34 · function

```
FMassClientBubbleTransformHandler & FMassCrowdClientBubbleHandler::GetTransformHandlerMutable()
```

Границы Ctags · строки 34–34

```
34 Возвращает TransformHandler
```

<a id="sym-29841"></a>

## FMassCrowdClientBubbleHandler::PostReplicatedAdd

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdBubble.h, строка 40 · prototype

```
UE_API void FMassCrowdClientBubbleHandler::PostReplicatedAdd(const TArrayView<int32> AddedIndices,int32 FinalSize)
```

[Разбор связанной реализации](symbols-0030.md#sym-29696)

<a id="sym-29842"></a>

## FMassCrowdClientBubbleHandler::PostReplicatedChange

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdBubble.h, строка 41 · prototype

```
UE_API void FMassCrowdClientBubbleHandler::PostReplicatedChange(const TArrayView<int32> ChangedIndices,int32 FinalSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-29843"></a>

## FMassCrowdClientBubbleHandler::PostReplicatedChangeEntity

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdBubble.h, строка 43 · prototype

```
UE_API void FMassCrowdClientBubbleHandler::PostReplicatedChangeEntity(const FMassEntityView & EntityView,const FReplicatedCrowdAgent & Item) const
```

[Разбор связанной реализации](symbols-0030.md#sym-29703)

<a id="sym-29844"></a>

## FMassCrowdClientBubbleHandler::DebugValidateBubbleOnServer

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdBubble.h, строка 47 · prototype

```
UE_API void FMassCrowdClientBubbleHandler::DebugValidateBubbleOnServer()
```

[Разбор связанной реализации](symbols-0030.md#sym-29694)

<a id="sym-29845"></a>

## FMassCrowdClientBubbleHandler::DebugValidateBubbleOnClient

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdBubble.h, строка 48 · prototype

```
UE_API void FMassCrowdClientBubbleHandler::DebugValidateBubbleOnClient()
```

[Разбор связанной реализации](symbols-0030.md#sym-29695)

<a id="sym-29846"></a>

## FMassCrowdClientBubbleSerializer::FMassCrowdClientBubbleSerializer

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdBubble.h, строка 61 · function

```
FMassCrowdClientBubbleSerializer::FMassCrowdClientBubbleSerializer()
```

Передаёт управление Bubble.Initialize с аргументами Crowd, *this. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает Bubble.Initialize(Crowd, *this)
```

<a id="sym-29847"></a>

## FMassCrowdClientBubbleSerializer::NetDeltaSerialize

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdBubble.h, строка 66 · function

```
bool FMassCrowdClientBubbleSerializer::NetDeltaSerialize(FNetDeltaSerializeInfo & DeltaParams)
```

AST · строки 66–69

```
68 Возвращает FFastArraySerializer::FastArrayDeltaSerialize<FCrowdFastArrayItem, FMassCrowdClientBubbleSerializer>(Crowd, DeltaParams, *this)
```

<a id="sym-29848"></a>

## AMassCrowdClientBubbleInfo::AMassCrowdClientBubbleInfo

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdBubble.h, строка 102 · prototype

```
UE_API AMassCrowdClientBubbleInfo::AMassCrowdClientBubbleInfo(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0030.md#sym-29704)

<a id="sym-29849"></a>

## AMassCrowdClientBubbleInfo::GetCrowdSerializer

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdBubble.h, строка 104 · function

```
FMassCrowdClientBubbleSerializer & AMassCrowdClientBubbleInfo::GetCrowdSerializer()
```

Границы Ctags · строки 104–104

```
104 Возвращает CrowdSerializer
```

<a id="sym-29850"></a>

## AMassCrowdClientBubbleInfo::GetLifetimeReplicatedProps

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdBubble.h, строка 107 · prototype

```
UE_API void AMassCrowdClientBubbleInfo::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-0030.md#sym-29705)

<a id="sym-29851"></a>

## UZoneGraphCloseCrowdLaneTest::OnLaneLocationUpdated

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdLaneClosingTest.h, строка 17 · prototype

```
void UZoneGraphCloseCrowdLaneTest::OnLaneLocationUpdated(const FZoneGraphLaneLocation & PrevLaneLocation,const FZoneGraphLaneLocation & NextLaneLocation)
```

[Разбор связанной реализации](symbols-0030.md#sym-29706)

<a id="sym-29852"></a>

## UZoneGraphCloseCrowdLaneTest::Draw

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdLaneClosingTest.h, строка 18 · prototype

```
void UZoneGraphCloseCrowdLaneTest::Draw(FPrimitiveDrawInterface * PDI) const
```

[Разбор связанной реализации](symbols-0030.md#sym-29707)

<a id="sym-29853"></a>

## UZoneGraphCloseCrowdLaneTest::OnOwnerSet

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdLaneClosingTest.h, строка 19 · prototype

```
void UZoneGraphCloseCrowdLaneTest::OnOwnerSet()
```

[Разбор связанной реализации](symbols-0030.md#sym-29708)

<a id="sym-29854"></a>

## UMassCrowdLaneDataRenderingComponent::UMassCrowdLaneDataRenderingComponent

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdLaneDataRenderingComponent.h, строка 20 · prototype

```
UMassCrowdLaneDataRenderingComponent::UMassCrowdLaneDataRenderingComponent()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-29855"></a>

## UMassCrowdLaneDataRenderingComponent::CreateSceneProxy

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdLaneDataRenderingComponent.h, строка 24 · prototype

```
UE_API FPrimitiveSceneProxy * UMassCrowdLaneDataRenderingComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0030.md#sym-29713)

<a id="sym-29856"></a>

## UMassCrowdLaneDataRenderingComponent::OnRegister

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdLaneDataRenderingComponent.h, строка 25 · prototype

```
UE_API void UMassCrowdLaneDataRenderingComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0030.md#sym-29709)

<a id="sym-29857"></a>

## UMassCrowdLaneDataRenderingComponent::OnUnregister

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdLaneDataRenderingComponent.h, строка 26 · prototype

```
UE_API void UMassCrowdLaneDataRenderingComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0030.md#sym-29712)

<a id="sym-29858"></a>

## UMassCrowdLaneDataRenderingComponent::CalcBounds

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdLaneDataRenderingComponent.h, строка 27 · prototype

```
UE_API FBoxSphereBounds UMassCrowdLaneDataRenderingComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0030.md#sym-29719)

<a id="sym-29859"></a>

## UMassCrowdLaneDataRenderingComponent::DebugDrawOnCanvas

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdLaneDataRenderingComponent.h, строка 28 · prototype

```
UE_API void UMassCrowdLaneDataRenderingComponent::DebugDrawOnCanvas(UCanvas * Canvas,APlayerController *) const
```

[Разбор связанной реализации](symbols-0030.md#sym-29720)

<a id="sym-29860"></a>

## UMassCrowdMemberTrait::BuildTemplate

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdMemberTrait.h, строка 19 · prototype

```
UE_API void UMassCrowdMemberTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

[Разбор связанной реализации](symbols-0030.md#sym-29721)

<a id="sym-29861"></a>

## UMassCrowdLaneTrackingSignalProcessor::UMassCrowdLaneTrackingSignalProcessor

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdNavigationProcessor.h, строка 21 · prototype

```
UE_API UMassCrowdLaneTrackingSignalProcessor::UMassCrowdLaneTrackingSignalProcessor()
```

[Разбор связанной реализации](symbols-0030.md#sym-29726)

<a id="sym-29862"></a>

## UMassCrowdLaneTrackingSignalProcessor::InitializeInternal

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdNavigationProcessor.h, строка 24 · prototype

```
UE_API void UMassCrowdLaneTrackingSignalProcessor::InitializeInternal(UObject & Owner,const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0030.md#sym-29728)

<a id="sym-29863"></a>

## UMassCrowdLaneTrackingSignalProcessor::ConfigureQueries

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdNavigationProcessor.h, строка 25 · prototype

```
UE_API void UMassCrowdLaneTrackingSignalProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0030.md#sym-29727)

<a id="sym-29864"></a>

## UMassCrowdLaneTrackingSignalProcessor::SignalEntities

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdNavigationProcessor.h, строка 26 · prototype

```
UE_API void UMassCrowdLaneTrackingSignalProcessor::SignalEntities(FMassEntityManager & EntityManager,FMassExecutionContext & Context,FMassSignalNameLookup &)
```

[Разбор связанной реализации](symbols-0030.md#sym-29729)

<a id="sym-29865"></a>

## UMassCrowdLaneTrackingDestructor::UMassCrowdLaneTrackingDestructor

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdNavigationProcessor.h, строка 36 · prototype

```
UE_API UMassCrowdLaneTrackingDestructor::UMassCrowdLaneTrackingDestructor()
```

[Разбор связанной реализации](symbols-0030.md#sym-29731)

<a id="sym-29866"></a>

## UMassCrowdLaneTrackingDestructor::ConfigureQueries

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdNavigationProcessor.h, строка 39 · prototype

```
UE_API void UMassCrowdLaneTrackingDestructor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0030.md#sym-29732)

<a id="sym-29867"></a>

## UMassCrowdLaneTrackingDestructor::Execute

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdNavigationProcessor.h, строка 40 · prototype

```
UE_API void UMassCrowdLaneTrackingDestructor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0030.md#sym-29733)

<a id="sym-29868"></a>

## UMassCrowdDynamicObstacleProcessor::UMassCrowdDynamicObstacleProcessor

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdNavigationProcessor.h, строка 52 · prototype

```
UE_API UMassCrowdDynamicObstacleProcessor::UMassCrowdDynamicObstacleProcessor()
```

[Разбор связанной реализации](symbols-0030.md#sym-29735)

<a id="sym-29869"></a>

## UMassCrowdDynamicObstacleProcessor::InitializeInternal

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdNavigationProcessor.h, строка 55 · prototype

```
UE_API void UMassCrowdDynamicObstacleProcessor::InitializeInternal(UObject & Owner,const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0030.md#sym-29736)

<a id="sym-29870"></a>

## UMassCrowdDynamicObstacleProcessor::ConfigureQueries

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdNavigationProcessor.h, строка 56 · prototype

```
UE_API void UMassCrowdDynamicObstacleProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0030.md#sym-29737)

<a id="sym-29871"></a>

## UMassCrowdDynamicObstacleProcessor::Execute

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdNavigationProcessor.h, строка 57 · prototype

```
UE_API void UMassCrowdDynamicObstacleProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0030.md#sym-29738)

<a id="sym-29872"></a>

## UMassCrowdDynamicObstacleProcessor::OnStop

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdNavigationProcessor.h, строка 59 · prototype

```
UE_API void UMassCrowdDynamicObstacleProcessor::OnStop(FMassCrowdObstacleFragment & OutObstacle,const float Radius)
```

Реализация для этой записи пока не установлена.

<a id="sym-29873"></a>

## UMassCrowdDynamicObstacleProcessor::OnMove

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdNavigationProcessor.h, строка 60 · prototype

```
UE_API void UMassCrowdDynamicObstacleProcessor::OnMove(FMassCrowdObstacleFragment & OutObstacle)
```

Реализация для этой записи пока не установлена.

<a id="sym-29874"></a>

## UMassCrowdDynamicObstacleInitializer::UMassCrowdDynamicObstacleInitializer

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdNavigationProcessor.h, строка 75 · prototype

```
UE_API UMassCrowdDynamicObstacleInitializer::UMassCrowdDynamicObstacleInitializer()
```

[Разбор связанной реализации](symbols-0030.md#sym-29740)

<a id="sym-29875"></a>

## UMassCrowdDynamicObstacleInitializer::ConfigureQueries

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdNavigationProcessor.h, строка 78 · prototype

```
UE_API void UMassCrowdDynamicObstacleInitializer::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0030.md#sym-29741)

<a id="sym-29876"></a>

## UMassCrowdDynamicObstacleInitializer::Execute

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdNavigationProcessor.h, строка 79 · prototype

```
UE_API void UMassCrowdDynamicObstacleInitializer::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0030.md#sym-29742)

<a id="sym-29877"></a>

## UMassCrowdDynamicObstacleDeinitializer::UMassCrowdDynamicObstacleDeinitializer

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdNavigationProcessor.h, строка 91 · prototype

```
UE_API UMassCrowdDynamicObstacleDeinitializer::UMassCrowdDynamicObstacleDeinitializer()
```

[Разбор связанной реализации](symbols-0030.md#sym-29744)

<a id="sym-29878"></a>

## UMassCrowdDynamicObstacleDeinitializer::InitializeInternal

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdNavigationProcessor.h, строка 94 · prototype

```
UE_API void UMassCrowdDynamicObstacleDeinitializer::InitializeInternal(UObject & Owner,const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0030.md#sym-29745)

<a id="sym-29879"></a>

## UMassCrowdDynamicObstacleDeinitializer::ConfigureQueries

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdNavigationProcessor.h, строка 95 · prototype

```
UE_API void UMassCrowdDynamicObstacleDeinitializer::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0030.md#sym-29746)

<a id="sym-29880"></a>

## UMassCrowdDynamicObstacleDeinitializer::Execute

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdNavigationProcessor.h, строка 96 · prototype

```
UE_API void UMassCrowdDynamicObstacleDeinitializer::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0030.md#sym-29747)

<a id="sym-29881"></a>

## FReplicatedCrowdAgent::GetReplicatedPathData

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdReplicatedAgent.h, строка 17 · function

```
const FReplicatedAgentPathData & FReplicatedCrowdAgent::GetReplicatedPathData() const
```

Границы Ctags · строки 17–17

```
17 Возвращает Path
```

<a id="sym-29882"></a>

## FReplicatedCrowdAgent::GetReplicatedPathDataMutable

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdReplicatedAgent.h, строка 20 · function

```
FReplicatedAgentPathData & FReplicatedCrowdAgent::GetReplicatedPathDataMutable()
```

Границы Ctags · строки 20–20

```
20 Возвращает Path
```

<a id="sym-29883"></a>

## FReplicatedCrowdAgent::GetReplicatedPositionYawData

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdReplicatedAgent.h, строка 22 · function

```
const FReplicatedAgentPositionYawData & FReplicatedCrowdAgent::GetReplicatedPositionYawData() const
```

Границы Ctags · строки 22–22

```
22 Возвращает PositionYaw
```

<a id="sym-29884"></a>

## FReplicatedCrowdAgent::GetReplicatedPositionYawDataMutable

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdReplicatedAgent.h, строка 25 · function

```
FReplicatedAgentPositionYawData & FReplicatedCrowdAgent::GetReplicatedPositionYawDataMutable()
```

Границы Ctags · строки 25–25

```
25 Возвращает PositionYaw
```

<a id="sym-29885"></a>

## FCrowdFastArrayItem::FCrowdFastArrayItem

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdReplicatedAgent.h, строка 41 · prototype

```
FCrowdFastArrayItem::FCrowdFastArrayItem()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-29886"></a>

## FCrowdFastArrayItem::FCrowdFastArrayItem

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdReplicatedAgent.h, строка 42 · function

```
FCrowdFastArrayItem::FCrowdFastArrayItem(const FReplicatedCrowdAgent & InAgent,const FMassReplicatedAgentHandle InHandle)
```

AST · строки 42–45

```
43 Инициализирует — : FMassFastArrayItemBase(InHandle) , Agent(InAgent)
45 Пустое тело функции.
```

<a id="sym-29887"></a>

## UMassCrowdReplicator::AddRequirements

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdReplicator.h, строка 21 · prototype

```
UE_API void UMassCrowdReplicator::AddRequirements(FMassEntityQuery & EntityQuery)
```

[Разбор связанной реализации](symbols-0030.md#sym-29749)

Комментарий исходника

```
Overridden to add specific entity query requirements for replication.
Usually we add replication processor handler requirements.
```

<a id="sym-29888"></a>

## UMassCrowdReplicator::ProcessClientReplication

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdReplicator.h, строка 27 · prototype

```
UE_API void UMassCrowdReplicator::ProcessClientReplication(FMassExecutionContext & Context,FMassReplicationContext & ReplicationContext)
```

[Разбор связанной реализации](symbols-0030.md#sym-29750)

Комментарий исходника

```
Overridden to process the client replication.
This methods should call CalculateClientReplication with the appropriate callback implementation.
```

<a id="sym-29889"></a>

## UMassCrowdRepresentationActorManagement::SetActorEnabled

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdRepresentationActorManagement.h, строка 28 · prototype

```
UE_API void UMassCrowdRepresentationActorManagement::SetActorEnabled(const EMassActorEnabledType EnabledType,AActor & Actor,const int32 EntityIdx,FMassCommandBuffer & CommandBuffer) const
```

[Разбор связанной реализации](symbols-0030.md#sym-29755)

Комментарий исходника

```
Enable/disable a spawned actor
@param EnabledType is the type of enabling to do on this actor
@param Actor is the actual actor to perform enabling type on
@param EntityIdx is the entity index currently processing
@param Context is the current Mass execution context
```

<a id="sym-29890"></a>

## UMassCrowdRepresentationActorManagement::GetOrSpawnActor

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdRepresentationActorManagement.h, строка 42 · prototype

```
UE_API AActor * UMassCrowdRepresentationActorManagement::GetOrSpawnActor(UMassRepresentationSubsystem & RepresentationSubsystem,FMassEntityManager & EntityManager,const FMassEntityHandle MassAgent,const FTransform & Transform,const int16 TemplateActorIndex,FMassActorSpawnRequestHandle & SpawnRequestHandle,const float Priority) const
```

[Разбор связанной реализации](symbols-0030.md#sym-29756)

Комментарий исходника

```
Returns an actor of the template type and setup fragments values from it
@param RepresentationSubsystem to use to get or spawn the actor
@param EntitySubsystem associated to the mass agent
@param MassAgent is the handle to the associated mass agent
@param ActorInfo is the fragment where we are going to store the actor pointer
@param Transform is the spatial information about where to spawn the actor
@param TemplateActorIndex is the index of the type fetched with UMassRepresentationSubsystem::FindOrAddTemplateActor()
@param SpawnRequestHandle (in/out) In: previously requested spawn Out: newly requested spawn
@param Priority of this spawn request in comparison with the others, lower value means higher priority
@return the actor spawned
```

<a id="sym-29891"></a>

## UMassCrowdRepresentationActorManagement::TeleportActor

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdRepresentationActorManagement.h, строка 53 · prototype

```
UE_API void UMassCrowdRepresentationActorManagement::TeleportActor(const FTransform & Transform,AActor & Actor,FMassCommandBuffer & CommandBuffer) const
```

[Разбор связанной реализации](symbols-0030.md#sym-29757)

Комментарий исходника

```
Teleports the actor at the specified transform by preserving its velocity and without collision.
The destination will be adjusted to fit an existing capsule.
@param Transform is the new actor's transform 
@param Actor is the actual actor to teleport
@param Context is the current Mass execution context
```

<a id="sym-29892"></a>

## UMassCrowdRepresentationSubsystem::Initialize

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdRepresentationSubsystem.h, строка 20 · prototype

```
UE_API void UMassCrowdRepresentationSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0030.md#sym-29758)

Комментарий исходника

```
USubsystem BEGIN
```

<a id="sym-29893"></a>

## UMassCrowdServerRepresentationLODProcessor::UMassCrowdServerRepresentationLODProcessor

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdServerRepresentationLODProcessor.h, строка 21 · prototype

```
UMassCrowdServerRepresentationLODProcessor::UMassCrowdServerRepresentationLODProcessor()
```

[Разбор связанной реализации](symbols-0030.md#sym-29759)

<a id="sym-29894"></a>

## UMassCrowdServerRepresentationLODProcessor::ConfigureQueries

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdServerRepresentationLODProcessor.h, строка 25 · prototype

```
void UMassCrowdServerRepresentationLODProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0030.md#sym-29760)

<a id="sym-29895"></a>

## UMassCrowdServerRepresentationLODProcessor::InitializeInternal

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdServerRepresentationLODProcessor.h, строка 26 · prototype

```
void UMassCrowdServerRepresentationLODProcessor::InitializeInternal(UObject & InOwner,const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0030.md#sym-29761)

<a id="sym-29896"></a>

## UMassCrowdServerRepresentationLODProcessor::Execute

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdServerRepresentationLODProcessor.h, строка 27 · prototype

```
void UMassCrowdServerRepresentationLODProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0030.md#sym-29762)

<a id="sym-29897"></a>

## UMassCrowdServerRepresentationProcessor::UMassCrowdServerRepresentationProcessor

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdServerRepresentationProcessor.h, строка 20 · prototype

```
UE_API UMassCrowdServerRepresentationProcessor::UMassCrowdServerRepresentationProcessor()
```

[Разбор связанной реализации](symbols-0030.md#sym-29766)

<a id="sym-29898"></a>

## UMassCrowdServerRepresentationProcessor::ConfigureQueries

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdServerRepresentationProcessor.h, строка 23 · prototype

```
UE_API void UMassCrowdServerRepresentationProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0030.md#sym-29767)

Комментарий исходника

```
Configure the owned FMassEntityQuery instances to express processor's requirements
```

<a id="sym-29899"></a>

## UMassCrowdServerRepresentationTrait::UMassCrowdServerRepresentationTrait

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdServerRepresentationTrait.h, строка 19 · prototype

```
UMassCrowdServerRepresentationTrait::UMassCrowdServerRepresentationTrait()
```

[Разбор связанной реализации](symbols-0030.md#sym-29768)

<a id="sym-29900"></a>

## UMassCrowdServerRepresentationTrait::BuildTemplate

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdServerRepresentationTrait.h, строка 23 · prototype

```
void UMassCrowdServerRepresentationTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

[Разбор связанной реализации](symbols-0030.md#sym-29769)

<a id="sym-29901"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdSettings.h, строка 13 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnMassCrowdLaneDataSettingsChanged)
```

Явное объявление · строки 13–13

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMassCrowdLaneDataSettingsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-29902"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdSettings.h, строка 15 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnMassCrowdLaneRenderSettingsChanged)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMassCrowdLaneRenderSettingsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-29903"></a>

## UMassCrowdSettings::GetLaneDensities

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdSettings.h, строка 57 · function

```
const TArray<FMassCrowdLaneDensityDesc> & UMassCrowdSettings::GetLaneDensities() const
```

Границы Ctags · строки 57–57

```
57 Возвращает LaneDensities
```

<a id="sym-29904"></a>

## UMassCrowdSettings::GetMoveDistance

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdSettings.h, строка 58 · function

```
float UMassCrowdSettings::GetMoveDistance() const
```

AST · строки 58–61

```
60 Возвращает FMath::Max(0.0f, MoveDistance + FMath::RandRange(-MoveDistanceRandomDeviation, MoveDistanceRandomDeviation))
```

<a id="sym-29905"></a>

## UMassCrowdSettings::PostEditChangeChainProperty

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdSettings.h, строка 139 · prototype

```
UE_API void UMassCrowdSettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0030.md#sym-29770)

<a id="sym-29906"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdSubsystem.h, строка 21 · prototype

```
DECLARE_MULTICAST_DELEGATE(FDebugOnMassCrowdLaneStateChanged)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FDebugOnMassCrowdLaneStateChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-29907"></a>

## FRegisteredCrowdLaneData::Reset

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdSubsystem.h, строка 37 · function

```
void FRegisteredCrowdLaneData::Reset()
```

AST · строки 37–44

```
39 Вызывает CrowdLaneDataArray.Reset()
40 Вызывает DataHandle.Reset()
41 Вызывает LaneToTrackingDataLookup.Reset()
42 Вызывает LaneToBranchingDataLookup.Reset()
43 Вызывает WaitAreas.Reset()
```

<a id="sym-29908"></a>

## UMassCrowdSubsystem::RebuildLaneData

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdSubsystem.h, строка 76 · prototype

```
void UMassCrowdSubsystem::RebuildLaneData()
```

[Разбор связанной реализации](symbols-0030.md#sym-29785)

Комментарий исходника

```
Clears and rebuilds all lane and intersection data for registered zone graphs using the current settings.
```

<a id="sym-29909"></a>

## UMassCrowdSubsystem::HasCrowdDataForZoneGraph

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdSubsystem.h, строка 80 · prototype

```
bool UMassCrowdSubsystem::HasCrowdDataForZoneGraph(const FZoneGraphDataHandle DataHandle) const
```

[Разбор связанной реализации](symbols-0030.md#sym-29786)

Комментарий исходника

```
@return true if the Crowd subsystem has lane data for specified graph.
```

<a id="sym-29910"></a>

## UMassCrowdSubsystem::GetCrowdData

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdSubsystem.h, строка 88 · prototype

```
const FRegisteredCrowdLaneData * UMassCrowdSubsystem::GetCrowdData(const FZoneGraphDataHandle DataHandle) const
```

[Разбор связанной реализации](symbols-0030.md#sym-29787)

Комментарий исходника

```
Returns the readonly runtime data associated to a given zone graph.
@param DataHandle A valid handle of the zone graph used to retrieve the runtime crowd data
@return Runtime data associated to the zone graph if available; nullptr otherwise
@note Method will ensure if DataHandle is invalid or if associated data doesn't exist. Should call HasCrowdDataForZoneGraph first.
```

<a id="sym-29911"></a>

## UMassCrowdSubsystem::GetCrowdLaneData

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdSubsystem.h, строка 95 · prototype

```
TOptional<FZoneGraphCrowdLaneData> UMassCrowdSubsystem::GetCrowdLaneData(const FZoneGraphLaneHandle LaneHandle) const
```

[Разбор связанной реализации](symbols-0030.md#sym-29780)

Комментарий исходника

```
Returns the readonly runtime data associated to a given zone graph lane.
@param LaneHandle A valid lane handle used to retrieve the runtime data; ensure if handle is invalid
@return Runtime data associated to the lane (if available)
```

<a id="sym-29912"></a>

## UMassCrowdSubsystem::GetCrowdTrackingLaneData

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdSubsystem.h, строка 102 · prototype

```
const FCrowdTrackingLaneData * UMassCrowdSubsystem::GetCrowdTrackingLaneData(const FZoneGraphLaneHandle LaneHandle) const
```

[Разбор связанной реализации](symbols-0030.md#sym-29782)

Комментарий исходника

```
Returns the entity tracking runtime data associated to a given zone graph lane.
@param LaneHandle A valid lane handle used to retrieve the associated tracking data; ensure if handle is invalid
@return Runtime data associated to the lane (nullptr if provided handle is invalid or no data is associated to that lane)
```

<a id="sym-29913"></a>

## UMassCrowdSubsystem::GetCrowdBranchingLaneData

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdSubsystem.h, строка 109 · prototype

```
const FCrowdBranchingLaneData * UMassCrowdSubsystem::GetCrowdBranchingLaneData(const FZoneGraphLaneHandle LaneHandle) const
```

[Разбор связанной реализации](symbols-0030.md#sym-29783)

Комментарий исходника

```
Returns the branching data associated to a given zone graph lane.
@param LaneHandle A valid lane handle used to retrieve the associated data; ensure if handle is invalid
@return Branching data associated to the lane (nullptr if provided handle is invalid or no data is associated to that lane)
```

<a id="sym-29914"></a>

## UMassCrowdSubsystem::GetCrowdWaitingAreaData

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdSubsystem.h, строка 116 · prototype

```
const FCrowdWaitAreaData * UMassCrowdSubsystem::GetCrowdWaitingAreaData(const FZoneGraphLaneHandle LaneHandle) const
```

[Разбор связанной реализации](symbols-0030.md#sym-29784)

Комментарий исходника

```
Returns the waiting area runtime data associated to a given zone graph lane.
@param LaneHandle A valid lane handle used to retrieve the associated intersection data; ensure if handle is invalid
@return Runtime data associated to the lane (nullptr if provided handle is invalid or no data is associated to that lane)
```

<a id="sym-29915"></a>

## UMassCrowdSubsystem::GetLaneState

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdSubsystem.h, строка 123 · prototype

```
ECrowdLaneState UMassCrowdSubsystem::GetLaneState(const FZoneGraphLaneHandle LaneHandle) const
```

[Разбор связанной реализации](symbols-0030.md#sym-29790)

Комментарий исходника

```
Return the current state of a lane.
@param LaneHandle A valid lane handle used to retrieve the runtime data and change the lane state; ensure if handle is invalid
@return The state of the lane
```

<a id="sym-29916"></a>

## UMassCrowdSubsystem::SetLaneState

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdSubsystem.h, строка 131 · prototype

```
bool UMassCrowdSubsystem::SetLaneState(const FZoneGraphLaneHandle LaneHandle,ECrowdLaneState NewState)
```

[Разбор связанной реализации](symbols-0030.md#sym-29791)

Комментарий исходника

```
Changes the state of a lane.
@param LaneHandle A valid lane handle used to retrieve the runtime data and change the lane state; ensure if handle is invalid
@param NewState The new state of the lane
@return True if the state was successfully changed or was already in the right state; false if handle is invalid
```

<a id="sym-29917"></a>

## UMassCrowdSubsystem::GetDensityMask

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdSubsystem.h, строка 134 · function

```
FZoneGraphTagMask UMassCrowdSubsystem::GetDensityMask() const
```

AST · строки 134–134

```
134 Возвращает DensityMask
```

<a id="sym-29918"></a>

## UMassCrowdSubsystem::AcquireWaitingSlot

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdSubsystem.h, строка 145 · prototype

```
int32 UMassCrowdSubsystem::AcquireWaitingSlot(const FMassEntityHandle Entity,const FVector & EntityPosition,const FZoneGraphLaneHandle LaneHandle,FVector & OutSlotPosition,FVector & OutSlotDirection)
```

[Разбор связанной реализации](symbols-0030.md#sym-29798)

Комментарий исходника

```
Acquires a slot from a specified waiting lane. Nearest vacant slot to EntityPosition is returned. 
@param Entity Requesting entity
@param EntityPosition Position of the entity.
@param LaneHandle A handle to a lane with waiting data.
@param OutSlotPosition Position associated to the acquired slot.
@param OutSlotDirection Facing direction associated to the acquire slot.
@return Index of the slot, or INDEX_NONE if no slots are available or if the lane is not a waiting lane.
```

<a id="sym-29919"></a>

## UMassCrowdSubsystem::ReleaseWaitingSlot

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdSubsystem.h, строка 154 · prototype

```
void UMassCrowdSubsystem::ReleaseWaitingSlot(const FMassEntityHandle Entity,const FZoneGraphLaneHandle LaneHandle,const int32 SlotIndex)
```

[Разбор связанной реализации](symbols-0030.md#sym-29799)

Комментарий исходника

```
Releases previously acquired slot from a specified waiting lane.
@param Entity Requesting entity
@param LaneHandle A handle to a lane with waiting data.
@param SlotIndex Index of the previously acquired slot.
```

<a id="sym-29920"></a>

## UMassCrowdSubsystem::OnEntityLaneChanged

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdSubsystem.h, строка 162 · prototype

```
void UMassCrowdSubsystem::OnEntityLaneChanged(const FMassEntityHandle Entity,const FZoneGraphLaneHandle PreviousLaneHandle,const FZoneGraphLaneHandle CurrentLaneHandle)
```

[Разбор связанной реализации](symbols-0030.md#sym-29788)

Комментарий исходника

```
Callback from the lane tracker processor to indicates a mass entity changing lane.
@param Entity The mass entity
@param PreviousLaneHandle Last frame lane handle (can be invalid)
@param CurrentLaneHandle Current frame lane handle (can be invalid)
```

<a id="sym-29921"></a>

## UMassCrowdSubsystem::GetDensityWeight

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdSubsystem.h, строка 165 · prototype

```
float UMassCrowdSubsystem::GetDensityWeight(const FZoneGraphLaneHandle LaneHandle,const FZoneGraphTagMask LaneTagMask) const
```

[Разбор связанной реализации](symbols-0030.md#sym-29789)

Комментарий исходника

```
Returns the weight for lane selection that is associated to the given lane based on its density tag.
```

<a id="sym-29922"></a>

## UMassCrowdSubsystem::UpdateDensityMask

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdSubsystem.h, строка 172 · prototype

```
void UMassCrowdSubsystem::UpdateDensityMask()
```

[Разбор связанной реализации](symbols-0030.md#sym-29795)

<a id="sym-29923"></a>

## UMassCrowdSubsystem::Initialize

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdSubsystem.h, строка 175 · prototype

```
void UMassCrowdSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0030.md#sym-29772)

Комментарий исходника

```
USubsystem BEGIN
```

<a id="sym-29924"></a>

## UMassCrowdSubsystem::PostInitialize

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdSubsystem.h, строка 176 · prototype

```
void UMassCrowdSubsystem::PostInitialize()
```

[Разбор связанной реализации](symbols-0030.md#sym-29776)

<a id="sym-29925"></a>

## UMassCrowdSubsystem::Deinitialize

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdSubsystem.h, строка 177 · prototype

```
void UMassCrowdSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0030.md#sym-29775)

<a id="sym-29926"></a>

## UMassCrowdSubsystem::PostZoneGraphDataAdded

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdSubsystem.h, строка 180 · prototype

```
void UMassCrowdSubsystem::PostZoneGraphDataAdded(const AZoneGraphData * ZoneGraphData)
```

[Разбор связанной реализации](symbols-0030.md#sym-29777)

<a id="sym-29927"></a>

## UMassCrowdSubsystem::PreZoneGraphDataRemoved

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdSubsystem.h, строка 181 · prototype

```
void UMassCrowdSubsystem::PreZoneGraphDataRemoved(const AZoneGraphData * ZoneGraphData)
```

[Разбор связанной реализации](symbols-0030.md#sym-29778)

<a id="sym-29928"></a>

## UMassCrowdSubsystem::GetMutableCrowdLaneData

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdSubsystem.h, строка 188 · prototype

```
FZoneGraphCrowdLaneData * UMassCrowdSubsystem::GetMutableCrowdLaneData(const FZoneGraphLaneHandle LaneHandle)
```

[Разбор связанной реализации](symbols-0030.md#sym-29781)

Комментарий исходника

```
Returns the modifiable runtime data associated to a given zone graph lane.
@param LaneHandle A valid lane handle used to retrieve the runtime data; ensure if handle is invalid
@return Runtime data associated to the lane if available; nullptr otherwise
```

<a id="sym-29929"></a>

## UMassCrowdSubsystem::BuildLaneData

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdSubsystem.h, строка 195 · prototype

```
void UMassCrowdSubsystem::BuildLaneData(FRegisteredCrowdLaneData & LaneData,const FZoneGraphStorage & Storage)
```

[Разбор связанной реализации](symbols-0030.md#sym-29779)

Комментарий исходника

```
Populates the crowd lane data array with all existing lane in the zone graph.
Also creates some extra data for lanes that could be used to wait in case of
temporarily closed lane (e.g. intersection crossings).
```

<a id="sym-29930"></a>

## UMassCrowdSubsystem::OnEnterTrackedLane

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdSubsystem.h, строка 203 · prototype

```
void UMassCrowdSubsystem::OnEnterTrackedLane(const FMassEntityHandle Entity,const int32 LaneIndex,FCrowdTrackingLaneData & TrackingData)
```

[Разбор связанной реализации](symbols-0030.md#sym-29796)

Комментарий исходника

```
Callback to keep count of entities currently on a given lane.
@param Entity The entity entering the lane
@param LaneIndex Index of the lane
@param TrackingData Runtime state associated to the lane
```

<a id="sym-29931"></a>

## UMassCrowdSubsystem::OnExitTrackedLane

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdSubsystem.h, строка 211 · prototype

```
void UMassCrowdSubsystem::OnExitTrackedLane(const FMassEntityHandle Entity,const int32 LaneIndex,FCrowdTrackingLaneData & TrackingData)
```

[Разбор связанной реализации](symbols-0030.md#sym-29797)

Комментарий исходника

```
Callback to keep count of entities currently on a given lane.
@param Entity The entity exiting the lane
@param LaneIndex Index of the lane
@param TrackingData Runtime state associated to the lane
```

<a id="sym-29932"></a>

## UMassCrowdSubsystem::CreateTrackingData

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdSubsystem.h, строка 219 · prototype

```
FCrowdTrackingLaneData & UMassCrowdSubsystem::CreateTrackingData(const int32 LaneIndex,const FZoneGraphStorage & ZoneGraphStorage)
```

[Разбор связанной реализации](symbols-0030.md#sym-29792)

Комментарий исходника

```
Creates and initializes the occupancy data of a lane.
@param LaneIndex Index of the source zone graph lane
@param ZoneGraphStorage ZoneGraph data storage to extract lane information from
@return The newly created structure holding occupancy data associated to the zone graph lane
```

<a id="sym-29933"></a>

## UMassCrowdSubsystem::CreateBranchingData

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdSubsystem.h, строка 227 · prototype

```
FCrowdBranchingLaneData & UMassCrowdSubsystem::CreateBranchingData(const int32 LaneIndex,const FZoneGraphStorage & ZoneGraphStorage)
```

[Разбор связанной реализации](symbols-0030.md#sym-29793)

Комментарий исходника

```
Creates dedicated structure to hold data of a branching lane.
@param LaneIndex Index of the source zone graph lane
@param ZoneGraphStorage ZoneGraph data storage to extract lane information from
@return The newly created structure holding specific data of a branching lane
```

<a id="sym-29934"></a>

## UMassCrowdSubsystem::CreateWaitSlots

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdSubsystem.h, строка 229 · prototype

```
void UMassCrowdSubsystem::CreateWaitSlots(const int32 CrossingLaneIndex,FCrowdWaitAreaData & WaitArea,const FZoneGraphStorage & ZoneGraphStorage)
```

[Разбор связанной реализации](symbols-0030.md#sym-29794)

<a id="sym-29935"></a>

## FCrowdWaitAreaData::Reset

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdTypes.h, строка 82 · function

```
void FCrowdWaitAreaData::Reset()
```

AST · строки 82–86

```
84 Вызывает Slots.Reset()
85 Записывает в NumFreeSlots значение 0
```

<a id="sym-29936"></a>

## FCrowdWaitAreaData::IsFull

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdTypes.h, строка 88 · function

```
bool FCrowdWaitAreaData::IsFull() const
```

Результат определяет оператор == для левого операнда NumFreeSlots и правого операнда 0.

AST · строки 88–88

```
88 Возвращает NumFreeSlots == 0
```

<a id="sym-29937"></a>

## FCrowdWaitAreaData::GetNumSlots

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdTypes.h, строка 89 · function

```
int32 FCrowdWaitAreaData::GetNumSlots() const
```

Возвращает результат Slots.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает Slots.Num()
```

<a id="sym-29938"></a>

## FCrowdWaitAreaData::GetNumFreeSlots

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdTypes.h, строка 90 · function

```
int32 FCrowdWaitAreaData::GetNumFreeSlots() const
```

AST · строки 90–90

```
90 Возвращает NumFreeSlots
```

<a id="sym-29939"></a>

## FCrowdWaitAreaData::GetNumOccupiedSlots

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdTypes.h, строка 91 · function

```
int32 FCrowdWaitAreaData::GetNumOccupiedSlots() const
```

AST · строки 91–91

```
91 Возвращает Slots.Num() - NumFreeSlots
```

<a id="sym-29940"></a>

## FZoneGraphCrowdLaneData::GetState

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdTypes.h, строка 120 · function

```
ECrowdLaneState FZoneGraphCrowdLaneData::GetState() const
```

AST · строки 120–120

```
120 Возвращает State
```

<a id="sym-29941"></a>

## FZoneGraphCrowdLaneData::SetState

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdTypes.h, строка 121 · function

```
void FZoneGraphCrowdLaneData::SetState(ECrowdLaneState Value)
```

Выполняет присваивание State из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–121

```
121 Записывает в State значение Value
```

<a id="sym-29942"></a>

## UMassCrowdVisualizationLODProcessor::UMassCrowdVisualizationLODProcessor

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdVisualizationLODProcessor.h, строка 19 · prototype

```
UE_API UMassCrowdVisualizationLODProcessor::UMassCrowdVisualizationLODProcessor()
```

[Разбор связанной реализации](symbols-0030.md#sym-29800)

<a id="sym-29943"></a>

## UMassCrowdVisualizationLODProcessor::ConfigureQueries

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdVisualizationLODProcessor.h, строка 22 · prototype

```
UE_API void UMassCrowdVisualizationLODProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0030.md#sym-29801)

<a id="sym-29944"></a>

## UMassCrowdVisualizationLODProcessor::Execute

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdVisualizationLODProcessor.h, строка 23 · prototype

```
UE_API void UMassCrowdVisualizationLODProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0030.md#sym-29802)

<a id="sym-29945"></a>

## UMassCrowdLODCollectorProcessor::UMassCrowdLODCollectorProcessor

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdVisualizationLODProcessor.h, строка 34 · prototype

```
UE_API UMassCrowdLODCollectorProcessor::UMassCrowdLODCollectorProcessor()
```

[Разбор связанной реализации](symbols-0030.md#sym-29805)

<a id="sym-29946"></a>

## UMassCrowdLODCollectorProcessor::ConfigureQueries

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdVisualizationLODProcessor.h, строка 37 · prototype

```
UE_API void UMassCrowdLODCollectorProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0030.md#sym-29806)

<a id="sym-29947"></a>

## UMassCrowdVisualizationProcessor::UMassCrowdVisualizationProcessor

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdVisualizationProcessor.h, строка 18 · prototype

```
UE_API UMassCrowdVisualizationProcessor::UMassCrowdVisualizationProcessor()
```

[Разбор связанной реализации](symbols-0030.md#sym-29807)

<a id="sym-29948"></a>

## UMassCrowdVisualizationProcessor::ConfigureQueries

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdVisualizationProcessor.h, строка 23 · prototype

```
UE_API void UMassCrowdVisualizationProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0030.md#sym-29808)

Комментарий исходника

```
Configure the owned FMassEntityQuery instances to express processor's requirements
```

<a id="sym-29949"></a>

## UMassDebugCrowdVisualizationProcessor::UMassDebugCrowdVisualizationProcessor

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdVisualizationProcessor.h, строка 34 · prototype

```
UE_API UMassDebugCrowdVisualizationProcessor::UMassDebugCrowdVisualizationProcessor()
```

[Разбор связанной реализации](symbols-0030.md#sym-29809)

<a id="sym-29950"></a>

## UMassDebugCrowdVisualizationProcessor::ConfigureQueries

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdVisualizationProcessor.h, строка 39 · prototype

```
UE_API void UMassDebugCrowdVisualizationProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0030.md#sym-29810)

Комментарий исходника

```
Configure the owned FMassEntityQuery instances to express processor's requirements
```

<a id="sym-29951"></a>

## UMassDebugCrowdVisualizationProcessor::InitializeInternal

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdVisualizationProcessor.h, строка 41 · prototype

```
UE_API void UMassDebugCrowdVisualizationProcessor::InitializeInternal(UObject & Owner,const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0030.md#sym-29811)

<a id="sym-29952"></a>

## UMassDebugCrowdVisualizationProcessor::Execute

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdVisualizationProcessor.h, строка 48 · prototype

```
UE_API void UMassDebugCrowdVisualizationProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0030.md#sym-29812)

Комментарий исходника

```
Execution method for this processor
@param EntitySubsystem is the system to execute the lambdas on each entity chunk
@param Context is the execution context to be passed when executing the lambdas
```

<a id="sym-29953"></a>

## UMassCrowdVisualizationTrait::UMassCrowdVisualizationTrait

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdVisualizationTrait.h, строка 15 · prototype

```
UE_API UMassCrowdVisualizationTrait::UMassCrowdVisualizationTrait()
```

[Разбор связанной реализации](symbols-0030.md#sym-29814)

<a id="sym-29954"></a>

## UMassCrowdVisualizationTrait::BuildTemplate

Plugins/AI/MassCrowd/Source/MassCrowd/Public/MassCrowdVisualizationTrait.h, строка 17 · prototype

```
UE_API void UMassCrowdVisualizationTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

[Разбор связанной реализации](symbols-0030.md#sym-29815)

<a id="sym-29955"></a>

## FMassCrowdClaimWaitSlotTask::FMassCrowdClaimWaitSlotTask

Plugins/AI/MassCrowd/Source/MassCrowd/Public/Tasks/MassCrowdClaimWaitSlotTask.h, строка 44 · prototype

```
UE_API FMassCrowdClaimWaitSlotTask::FMassCrowdClaimWaitSlotTask()
```

[Разбор связанной реализации](symbols-0030.md#sym-29816)

<a id="sym-29956"></a>

## FMassCrowdClaimWaitSlotTask::Link

Plugins/AI/MassCrowd/Source/MassCrowd/Public/Tasks/MassCrowdClaimWaitSlotTask.h, строка 47 · prototype

```
UE_API bool FMassCrowdClaimWaitSlotTask::Link(FStateTreeLinker & Linker)
```

[Разбор связанной реализации](symbols-0030.md#sym-29817)

<a id="sym-29957"></a>

## FMassCrowdClaimWaitSlotTask::GetInstanceDataType

Plugins/AI/MassCrowd/Source/MassCrowd/Public/Tasks/MassCrowdClaimWaitSlotTask.h, строка 48 · function

```
const UStruct * FMassCrowdClaimWaitSlotTask::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-29958"></a>

## FMassCrowdClaimWaitSlotTask::EnterState

Plugins/AI/MassCrowd/Source/MassCrowd/Public/Tasks/MassCrowdClaimWaitSlotTask.h, строка 49 · prototype

```
UE_API EStateTreeRunStatus FMassCrowdClaimWaitSlotTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0030.md#sym-29819)

<a id="sym-29959"></a>

## FMassCrowdClaimWaitSlotTask::ExitState

Plugins/AI/MassCrowd/Source/MassCrowd/Public/Tasks/MassCrowdClaimWaitSlotTask.h, строка 50 · prototype

```
UE_API void FMassCrowdClaimWaitSlotTask::ExitState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0030.md#sym-29820)

<a id="sym-29960"></a>

## FMassCrowdClaimWaitSlotTask::GetDependencies

Plugins/AI/MassCrowd/Source/MassCrowd/Public/Tasks/MassCrowdClaimWaitSlotTask.h, строка 51 · prototype

```
UE_API void FMassCrowdClaimWaitSlotTask::GetDependencies(UE::MassBehavior::FStateTreeDependencyBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0030.md#sym-29818)

<a id="sym-29961"></a>

## FMassZoneGraphFindWanderTarget::FMassZoneGraphFindWanderTarget

Plugins/AI/MassCrowd/Source/MassCrowd/Public/Tasks/MassZoneGraphFindWanderTarget.h, строка 40 · prototype

```
UE_API FMassZoneGraphFindWanderTarget::FMassZoneGraphFindWanderTarget()
```

[Разбор связанной реализации](symbols-0030.md#sym-29821)

<a id="sym-29962"></a>

## FMassZoneGraphFindWanderTarget::Link

Plugins/AI/MassCrowd/Source/MassCrowd/Public/Tasks/MassZoneGraphFindWanderTarget.h, строка 43 · prototype

```
UE_API bool FMassZoneGraphFindWanderTarget::Link(FStateTreeLinker & Linker)
```

[Разбор связанной реализации](symbols-0030.md#sym-29822)

<a id="sym-29963"></a>

## FMassZoneGraphFindWanderTarget::GetInstanceDataType

Plugins/AI/MassCrowd/Source/MassCrowd/Public/Tasks/MassZoneGraphFindWanderTarget.h, строка 44 · function

```
const UStruct * FMassZoneGraphFindWanderTarget::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-29964"></a>

## FMassZoneGraphFindWanderTarget::EnterState

Plugins/AI/MassCrowd/Source/MassCrowd/Public/Tasks/MassZoneGraphFindWanderTarget.h, строка 45 · prototype

```
UE_API EStateTreeRunStatus FMassZoneGraphFindWanderTarget::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0030.md#sym-29824)

<a id="sym-29965"></a>

## FMassZoneGraphFindWanderTarget::GetDependencies

Plugins/AI/MassCrowd/Source/MassCrowd/Public/Tasks/MassZoneGraphFindWanderTarget.h, строка 46 · prototype

```
UE_API void FMassZoneGraphFindWanderTarget::GetDependencies(UE::MassBehavior::FStateTreeDependencyBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0030.md#sym-29823)

<a id="sym-29966"></a>

## FZoneGraphCrowdLaneStateChangeEvent::FZoneGraphCrowdLaneStateChangeEvent

Plugins/AI/MassCrowd/Source/MassCrowd/Public/ZoneGraphCrowdLaneAnnotations.h, строка 19 · prototype

```
FZoneGraphCrowdLaneStateChangeEvent::FZoneGraphCrowdLaneStateChangeEvent()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-29967"></a>

## FZoneGraphCrowdLaneStateChangeEvent::FZoneGraphCrowdLaneStateChangeEvent

Plugins/AI/MassCrowd/Source/MassCrowd/Public/ZoneGraphCrowdLaneAnnotations.h, строка 20 · function

```
FZoneGraphCrowdLaneStateChangeEvent::FZoneGraphCrowdLaneStateChangeEvent(const FZoneGraphLaneHandle LaneHandle,const ECrowdLaneState NewState)
```

AST · строки 20–21

```
21 Инициализирует — : Lane(LaneHandle), State(NewState)
21 Пустое тело функции.
```

<a id="sym-29968"></a>

## UZoneGraphCrowdLaneAnnotations::PostSubsystemsInitialized

Plugins/AI/MassCrowd/Source/MassCrowd/Public/ZoneGraphCrowdLaneAnnotations.h, строка 41 · prototype

```
UE_API void UZoneGraphCrowdLaneAnnotations::PostSubsystemsInitialized()
```

[Разбор связанной реализации](symbols-0030.md#sym-29826)

<a id="sym-29969"></a>

## UZoneGraphCrowdLaneAnnotations::GetAnnotationTags

Plugins/AI/MassCrowd/Source/MassCrowd/Public/ZoneGraphCrowdLaneAnnotations.h, строка 42 · prototype

```
UE_API FZoneGraphTagMask UZoneGraphCrowdLaneAnnotations::GetAnnotationTags() const
```

[Разбор связанной реализации](symbols-0030.md#sym-29827)

<a id="sym-29970"></a>

## UZoneGraphCrowdLaneAnnotations::HandleEvents

Plugins/AI/MassCrowd/Source/MassCrowd/Public/ZoneGraphCrowdLaneAnnotations.h, строка 43 · prototype

```
UE_API void UZoneGraphCrowdLaneAnnotations::HandleEvents(const FInstancedStructContainer & Events)
```

[Разбор связанной реализации](symbols-0030.md#sym-29828)

<a id="sym-29971"></a>

## UZoneGraphCrowdLaneAnnotations::TickAnnotation

Plugins/AI/MassCrowd/Source/MassCrowd/Public/ZoneGraphCrowdLaneAnnotations.h, строка 44 · prototype

```
UE_API void UZoneGraphCrowdLaneAnnotations::TickAnnotation(const float DeltaTime,FZoneGraphAnnotationTagContainer & AnnotationTagContainer)
```

[Разбор связанной реализации](symbols-0030.md#sym-29829)

<a id="sym-29972"></a>

## UZoneGraphCrowdLaneAnnotations::DebugDraw

Plugins/AI/MassCrowd/Source/MassCrowd/Public/ZoneGraphCrowdLaneAnnotations.h, строка 47 · prototype

```
UE_API void UZoneGraphCrowdLaneAnnotations::DebugDraw(FZoneGraphAnnotationSceneProxy * DebugProxy)
```

[Разбор связанной реализации](symbols-0030.md#sym-29830)

<a id="sym-29973"></a>

## UZoneGraphCrowdLaneAnnotations::DebugDrawCanvas

Plugins/AI/MassCrowd/Source/MassCrowd/Public/ZoneGraphCrowdLaneAnnotations.h, строка 48 · prototype

```
UE_API void UZoneGraphCrowdLaneAnnotations::DebugDrawCanvas(UCanvas * Canvas,APlayerController *)
```

[Разбор связанной реализации](symbols-0030.md#sym-29832)

<a id="sym-29974"></a>

## UAnimBoneCompressionCodec_ACL::PopulateDDCKey

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACL.h, строка 33 · prototype

```
void UAnimBoneCompressionCodec_ACL::PopulateDDCKey(const UE::Anim::Compression::FAnimDDCKeyArgs & KeyArgs,FArchive & Ar)
```

[Разбор связанной реализации](symbols-0031.md#sym-30119)

Комментарий исходника

```

UAnimBoneCompressionCodec implementation
```

<a id="sym-29975"></a>

## UAnimBoneCompressionCodec_ACL::GetCompressionSettings

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACL.h, строка 36 · prototype

```
void UAnimBoneCompressionCodec_ACL::GetCompressionSettings(const class ITargetPlatform * TargetPlatform,acl::compression_settings & OutSettings) const
```

[Разбор связанной реализации](symbols-0031.md#sym-30118)

Комментарий исходника

```
UAnimBoneCompressionCodec_ACLBase implementation
```

<a id="sym-29976"></a>

## UAnimBoneCompressionCodec_ACL::GetOptimizationTargets

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACL.h, строка 37 · function

```
TArray<class USkeletalMesh * > UAnimBoneCompressionCodec_ACL::GetOptimizationTargets() const
```

AST · строки 37–37

```
37 Возвращает OptimizationTargets
```

<a id="sym-29977"></a>

## UAnimBoneCompressionCodec_ACL::DecompressPose

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACL.h, строка 41 · prototype

```
void UAnimBoneCompressionCodec_ACL::DecompressPose(FAnimSequenceDecompressionContext & DecompContext,const BoneTrackArray & RotationPairs,const BoneTrackArray & TranslationPairs,const BoneTrackArray & ScalePairs,TArrayView<FTransform> & OutAtoms) const
```

[Разбор связанной реализации](symbols-0031.md#sym-30120)

Комментарий исходника

```
UAnimBoneCompressionCodec implementation
```

<a id="sym-29978"></a>

## UAnimBoneCompressionCodec_ACL::DecompressPose

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACL.h, строка 42 · prototype

```
void UAnimBoneCompressionCodec_ACL::DecompressPose(FAnimSequenceDecompressionContext & DecompContext,const UE::Anim::FAnimPoseDecompressionData & DecompressionData) const
```

[Разбор связанной реализации](symbols-0031.md#sym-30121)

<a id="sym-29979"></a>

## UAnimBoneCompressionCodec_ACL::DecompressBone

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACL.h, строка 43 · prototype

```
void UAnimBoneCompressionCodec_ACL::DecompressBone(FAnimSequenceDecompressionContext & DecompContext,int32 TrackIndex,FTransform & OutAtom) const
```

[Разбор связанной реализации](symbols-0031.md#sym-30122)

<a id="sym-29980"></a>

## FACLCompressedAnimDataBase::SerializeCompressedData

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACLBase.h, строка 31 · prototype

```
void FACLCompressedAnimDataBase::SerializeCompressedData(UObject * DataOwner,FArchive & Ar)
```

Комментарий исходника

```
ICompressedAnimData implementation
```

<a id="sym-29981"></a>

## FACLCompressedAnimData::GetCompressedTracks

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACLBase.h, строка 39 · function

```
const acl::compressed_tracks * FACLCompressedAnimData::GetCompressedTracks() const
```

AST · строки 39–39

```
39 Возвращает acl::make_compressed_tracks(CompressedByteStream.GetData())
```

<a id="sym-29982"></a>

## FACLCompressedAnimData::Bind

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACLBase.h, строка 42 · function

```
void FACLCompressedAnimData::Bind(const TArrayView<uint8> BulkData)
```

Выполняет присваивание CompressedByteStream из BulkData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–42

```
42 Записывает в CompressedByteStream значение BulkData
```

<a id="sym-29983"></a>

## FACLCompressedAnimData::GetApproxCompressedSize

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACLBase.h, строка 43 · function

```
int64 FACLCompressedAnimData::GetApproxCompressedSize() const
```

Возвращает результат CompressedByteStream.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает CompressedByteStream.Num()
```

<a id="sym-29984"></a>

## FACLCompressedAnimData::IsValid

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACLBase.h, строка 44 · prototype

```
bool FACLCompressedAnimData::IsValid() const
```

[Разбор связанной реализации](symbols-0031.md#sym-30124)

<a id="sym-29985"></a>

## UAnimBoneCompressionCodec_ACLBase::IsHighFidelity

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACLBase.h, строка 75 · prototype

```
bool UAnimBoneCompressionCodec_ACLBase::IsHighFidelity(const FCompressibleAnimData & CompressibleAnimData) const
```

[Разбор связанной реализации](symbols-0031.md#sym-30126)

Комментарий исходника

```
UAnimBoneCompressionCodec implementation
```

<a id="sym-29986"></a>

## UAnimBoneCompressionCodec_ACLBase::Compress

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACLBase.h, строка 76 · prototype

```
bool UAnimBoneCompressionCodec_ACLBase::Compress(const FCompressibleAnimData & CompressibleAnimData,FCompressibleAnimDataResult & OutResult)
```

[Разбор связанной реализации](symbols-0031.md#sym-30131)

<a id="sym-29987"></a>

## UAnimBoneCompressionCodec_ACLBase::PopulateDDCKey

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACLBase.h, строка 77 · prototype

```
void UAnimBoneCompressionCodec_ACLBase::PopulateDDCKey(const UE::Anim::Compression::FAnimDDCKeyArgs & KeyArgs,FArchive & Ar)
```

[Разбор связанной реализации](symbols-0031.md#sym-30132)

<a id="sym-29988"></a>

## UAnimBoneCompressionCodec_ACLBase::EstimateCompressionMemoryUsage

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACLBase.h, строка 78 · prototype

```
int64 UAnimBoneCompressionCodec_ACLBase::EstimateCompressionMemoryUsage(const UAnimSequence & AnimSequence) const
```

[Разбор связанной реализации](symbols-0031.md#sym-30133)

<a id="sym-29989"></a>

## UAnimBoneCompressionCodec_ACLBase::PostCompression

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACLBase.h, строка 81 · function

```
void UAnimBoneCompressionCodec_ACLBase::PostCompression(const FCompressibleAnimData & CompressibleAnimData,FCompressibleAnimDataResult & OutResult) const
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-29990"></a>

## UAnimBoneCompressionCodec_ACLBase::GetCompressionSettings

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACLBase.h, строка 82 · prototype

```
void UAnimBoneCompressionCodec_ACLBase::GetCompressionSettings(const class ITargetPlatform * TargetPlatform,acl::compression_settings & OutSettings) const
```

Явное объявление · строки 82–82

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-29991"></a>

## UAnimBoneCompressionCodec_ACLBase::GetOptimizationTargets

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACLBase.h, строка 83 · function

```
TArray<class USkeletalMesh * > UAnimBoneCompressionCodec_ACLBase::GetOptimizationTargets() const
```

AST · строки 83–83

```
83 Возвращает TArray<class USkeletalMesh*>()
```

<a id="sym-29992"></a>

## UAnimBoneCompressionCodec_ACLBase::AllocateAnimData

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACLBase.h, строка 87 · prototype

```
TUniquePtr<ICompressedAnimData> UAnimBoneCompressionCodec_ACLBase::AllocateAnimData() const
```

[Разбор связанной реализации](symbols-0031.md#sym-30134)

Комментарий исходника

```
UAnimBoneCompressionCodec implementation
```

<a id="sym-29993"></a>

## UAnimBoneCompressionCodec_ACLBase::ByteSwapIn

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACLBase.h, строка 88 · prototype

```
void UAnimBoneCompressionCodec_ACLBase::ByteSwapIn(ICompressedAnimData & AnimData,TArrayView<uint8> CompressedData,FMemoryReader & MemoryStream) const
```

[Разбор связанной реализации](symbols-0031.md#sym-30135)

<a id="sym-29994"></a>

## UAnimBoneCompressionCodec_ACLBase::ByteSwapOut

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACLBase.h, строка 89 · prototype

```
void UAnimBoneCompressionCodec_ACLBase::ByteSwapOut(ICompressedAnimData & AnimData,TArrayView<uint8> CompressedData,FMemoryWriter & MemoryStream) const
```

[Разбор связанной реализации](symbols-0031.md#sym-30136)

<a id="sym-29995"></a>

## UAnimBoneCompressionCodec_ACLCustom::PopulateDDCKey

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACLCustom.h, строка 45 · prototype

```
void UAnimBoneCompressionCodec_ACLCustom::PopulateDDCKey(const UE::Anim::Compression::FAnimDDCKeyArgs & KeyArgs,FArchive & Ar)
```

[Разбор связанной реализации](symbols-0031.md#sym-30139)

Комментарий исходника

```
UAnimBoneCompressionCodec implementation
```

<a id="sym-29996"></a>

## UAnimBoneCompressionCodec_ACLCustom::GetCompressionSettings

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACLCustom.h, строка 48 · prototype

```
void UAnimBoneCompressionCodec_ACLCustom::GetCompressionSettings(const class ITargetPlatform * TargetPlatform,acl::compression_settings & OutSettings) const
```

[Разбор связанной реализации](symbols-0031.md#sym-30138)

Комментарий исходника

```
UAnimBoneCompressionCodec_ACLBase implementation
```

<a id="sym-29997"></a>

## UAnimBoneCompressionCodec_ACLCustom::GetOptimizationTargets

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACLCustom.h, строка 49 · function

```
TArray<class USkeletalMesh * > UAnimBoneCompressionCodec_ACLCustom::GetOptimizationTargets() const
```

AST · строки 49–49

```
49 Возвращает OptimizationTargets
```

<a id="sym-29998"></a>

## UAnimBoneCompressionCodec_ACLCustom::DecompressPose

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACLCustom.h, строка 53 · prototype

```
void UAnimBoneCompressionCodec_ACLCustom::DecompressPose(FAnimSequenceDecompressionContext & DecompContext,const BoneTrackArray & RotationPairs,const BoneTrackArray & TranslationPairs,const BoneTrackArray & ScalePairs,TArrayView<FTransform> & OutAtoms) const
```

[Разбор связанной реализации](symbols-0031.md#sym-30140)

Комментарий исходника

```
UAnimBoneCompressionCodec implementation
```

<a id="sym-29999"></a>

## UAnimBoneCompressionCodec_ACLCustom::DecompressBone

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACLCustom.h, строка 54 · prototype

```
void UAnimBoneCompressionCodec_ACLCustom::DecompressBone(FAnimSequenceDecompressionContext & DecompContext,int32 TrackIndex,FTransform & OutAtom) const
```

[Разбор связанной реализации](symbols-0031.md#sym-30141)

<a id="sym-30000"></a>

## FACLDatabaseCompressedAnimData::GetCompressedTracks

Plugins/Animation/ACLPlugin/Source/ACLPlugin/Classes/AnimBoneCompressionCodec_ACLDatabase.h, строка 38 · function

```
const acl::compressed_tracks * FACLDatabaseCompressedAnimData::GetCompressedTracks() const
```

AST · строки 38–38

```
38 Возвращает acl::make_compressed_tracks(CompressedClip.GetData())
```

