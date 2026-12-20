# Записи 1511001–1512000

[По модулям](README.md) · [Предыдущий том](symbols-1511.md) · [Следующий том](symbols-1513.md)

<a id="sym-1511001"></a>

## ChaosInterface::FSceneQueryCommonParams::FSceneQueryCommonParams

Source/Runtime/PhysicsCore/Private/SceneQueryCommonParams.cpp, строка 7 · function

```
ChaosInterface::FSceneQueryCommonParams::FSceneQueryCommonParams(ICollisionQueryFilterCallback & InQueryCallback)
```

AST · строки 7–10

```
8 Инициализирует — : QueryCallback(&InQueryCallback)
9 Пустое тело функции.
```

<a id="sym-1511002"></a>

## ChaosInterface::FSceneQueryCommonParams::FSceneQueryCommonParams

Source/Runtime/PhysicsCore/Private/SceneQueryCommonParams.cpp, строка 12 · function

```
ChaosInterface::FSceneQueryCommonParams::FSceneQueryCommonParams(ICollisionQueryFilterCallback & InQueryCallback,const FQueryFilterData & InFilterData,FChaosQueryFlags InFlags,const FQueryDebugParams & InDebugParams)
```

AST · строки 12–18

```
13 Инициализирует — : FilterData(InFilterData) , Flags(InFlags) , DebugParams(InDebugParams) , QueryCallback(&InQueryCallback)
17 Пустое тело функции.
```

<a id="sym-1511003"></a>

## ChaosInterface::FSceneQueryCommonParams::FSceneQueryCommonParams

Source/Runtime/PhysicsCore/Private/SceneQueryCommonParams.cpp, строка 20 · function

```
ChaosInterface::FSceneQueryCommonParams::FSceneQueryCommonParams(ICollisionQueryFilterCallback & InQueryCallback,const FQueryFilterData & InFilterData,EQueryFlags InFlags,const FQueryDebugParams & InDebugParams)
```

AST · строки 20–23

```
21 Инициализирует — : FSceneQueryCommonParams(InQueryCallback, InFilterData, U2CQueryFlags(InFlags), InDebugParams)
22 Пустое тело функции.
```

<a id="sym-1511004"></a>

## ChaosInterface::FSceneQueryCommonParams::FSceneQueryCommonParams

Source/Runtime/PhysicsCore/Private/SceneQueryCommonParams.cpp, строка 26 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS ChaosInterface::FSceneQueryCommonParams::FSceneQueryCommonParams(ICollisionQueryFilterCallback & InQueryCallback,const FChaosQueryFilterData & InFilterData,const FQueryDebugParams & InDebugParams)
```

AST · строки 26–38

```
27 Инициализирует — : DebugParams(InDebugParams) , QueryCallback(&InQueryCallback)
30 Объявляет — FCollisionFilterData CollisionFilterData;
31 Записывает в CollisionFilterData.Word0 значение InFilterData.data.word0
32 Записывает в CollisionFilterData.Word1 значение InFilterData.data.word1
33 Записывает в CollisionFilterData.Word2 значение InFilterData.data.word2
34 Записывает в CollisionFilterData.Word3 значение InFilterData.data.word3
36 Записывает в FilterData значение Chaos::Filter::FQueryFilterBuilder::BuildFromLegacyQueryFilter(CollisionFilterData)
37 Записывает в Flags значение InFilterData.flags
```

<a id="sym-1511005"></a>

## ChaosInterface::FSceneQueryCommonParams::GetQueryCallback

Source/Runtime/PhysicsCore/Private/SceneQueryCommonParams.cpp, строка 41 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS ICollisionQueryFilterCallback & ChaosInterface::FSceneQueryCommonParams::GetQueryCallback() const
```

Границы Ctags · строки 41–44

```
43 Возвращает *QueryCallback
```

<a id="sym-1511006"></a>

## FBodyInstanceCore::GENERATED_USTRUCT_BODY

Source/Runtime/PhysicsCore/Public/BodyInstanceCore.h, строка 17 · prototype

```
FBodyInstanceCore::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1511007"></a>

## FBodyInstanceCore::FBodyInstanceCore

Source/Runtime/PhysicsCore/Public/BodyInstanceCore.h, строка 22 · prototype

```
FBodyInstanceCore::FBodyInstanceCore()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510624)

<a id="sym-1511008"></a>

## FBodyInstanceCore::ShouldInstanceSimulatingPhysics

Source/Runtime/PhysicsCore/Public/BodyInstanceCore.h, строка 69 · prototype

```
bool FBodyInstanceCore::ShouldInstanceSimulatingPhysics() const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510625)

Комментарий исходника

```
Should Simulate Physics *
```

<a id="sym-1511009"></a>

## UBodySetupCore::GetCollisionTraceFlag

Source/Runtime/PhysicsCore/Public/BodySetupCore.h, строка 23 · prototype

```
TEnumAsByte<enum ECollisionTraceFlag> UBodySetupCore::GetCollisionTraceFlag() const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510630)

<a id="sym-1511010"></a>

## LexToString

Source/Runtime/PhysicsCore/Public/BodySetupEnums.h, строка 47 · prototype

```
const TCHAR * LexToString(ECollisionTraceFlag Enum)
```

Комментарий исходника

```
Helpers to convert enum to string
```

<a id="sym-1511011"></a>

## LexToString

Source/Runtime/PhysicsCore/Public/BodySetupEnums.h, строка 48 · prototype

```
const TCHAR * LexToString(EPhysicsType Enum)
```

Реализация для этой записи пока не установлена.

<a id="sym-1511012"></a>

## LexToString

Source/Runtime/PhysicsCore/Public/BodySetupEnums.h, строка 49 · prototype

```
const TCHAR * LexToString(EBodyCollisionResponse::Type Enum)
```

Реализация для этой записи пока не установлена.

<a id="sym-1511013"></a>

## Chaos::ConstraintSettings::ConstraintSettings

Source/Runtime/PhysicsCore/Public/Chaos/ChaosConstraintSettings.h, строка 17 · function

```
Chaos::ConstraintSettings::ConstraintSettings()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1511014"></a>

## Chaos::ConstraintSettings::JointStiffness

Source/Runtime/PhysicsCore/Public/Chaos/ChaosConstraintSettings.h, строка 20 · prototype

```
FReal Chaos::ConstraintSettings::JointStiffness()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510631)

<a id="sym-1511015"></a>

## Chaos::ConstraintSettings::LinearDriveStiffnessScale

Source/Runtime/PhysicsCore/Public/Chaos/ChaosConstraintSettings.h, строка 21 · prototype

```
FReal Chaos::ConstraintSettings::LinearDriveStiffnessScale()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510632)

<a id="sym-1511016"></a>

## Chaos::ConstraintSettings::LinearDriveDampingScale

Source/Runtime/PhysicsCore/Public/Chaos/ChaosConstraintSettings.h, строка 22 · prototype

```
FReal Chaos::ConstraintSettings::LinearDriveDampingScale()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510633)

<a id="sym-1511017"></a>

## Chaos::ConstraintSettings::AngularDriveStiffnessScale

Source/Runtime/PhysicsCore/Public/Chaos/ChaosConstraintSettings.h, строка 23 · prototype

```
FReal Chaos::ConstraintSettings::AngularDriveStiffnessScale()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510634)

<a id="sym-1511018"></a>

## Chaos::ConstraintSettings::AngularDriveDampingScale

Source/Runtime/PhysicsCore/Public/Chaos/ChaosConstraintSettings.h, строка 24 · prototype

```
FReal Chaos::ConstraintSettings::AngularDriveDampingScale()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510635)

<a id="sym-1511019"></a>

## Chaos::ConstraintSettings::SoftLinearForceMode

Source/Runtime/PhysicsCore/Public/Chaos/ChaosConstraintSettings.h, строка 26 · prototype

```
int Chaos::ConstraintSettings::SoftLinearForceMode()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510636)

<a id="sym-1511020"></a>

## Chaos::ConstraintSettings::SoftLinearStiffnessScale

Source/Runtime/PhysicsCore/Public/Chaos/ChaosConstraintSettings.h, строка 27 · prototype

```
FReal Chaos::ConstraintSettings::SoftLinearStiffnessScale()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510637)

<a id="sym-1511021"></a>

## Chaos::ConstraintSettings::SoftLinearDampingScale

Source/Runtime/PhysicsCore/Public/Chaos/ChaosConstraintSettings.h, строка 28 · prototype

```
FReal Chaos::ConstraintSettings::SoftLinearDampingScale()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510638)

<a id="sym-1511022"></a>

## Chaos::ConstraintSettings::SoftAngularForceMode

Source/Runtime/PhysicsCore/Public/Chaos/ChaosConstraintSettings.h, строка 30 · prototype

```
int Chaos::ConstraintSettings::SoftAngularForceMode()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510639)

<a id="sym-1511023"></a>

## Chaos::ConstraintSettings::SoftAngularStiffnessScale

Source/Runtime/PhysicsCore/Public/Chaos/ChaosConstraintSettings.h, строка 31 · prototype

```
FReal Chaos::ConstraintSettings::SoftAngularStiffnessScale()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510640)

<a id="sym-1511024"></a>

## Chaos::ConstraintSettings::SoftAngularDampingScale

Source/Runtime/PhysicsCore/Public/Chaos/ChaosConstraintSettings.h, строка 32 · prototype

```
FReal Chaos::ConstraintSettings::SoftAngularDampingScale()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510641)

<a id="sym-1511025"></a>

## Chaos::ConstraintSettings::LinearBreakScale

Source/Runtime/PhysicsCore/Public/Chaos/ChaosConstraintSettings.h, строка 34 · prototype

```
FReal Chaos::ConstraintSettings::LinearBreakScale()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510642)

<a id="sym-1511026"></a>

## Chaos::ConstraintSettings::AngularBreakScale

Source/Runtime/PhysicsCore/Public/Chaos/ChaosConstraintSettings.h, строка 35 · prototype

```
FReal Chaos::ConstraintSettings::AngularBreakScale()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510643)

<a id="sym-1511027"></a>

## FPhysicsAggregateReference_Chaos::IsValid

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 243 · function

```
bool FPhysicsAggregateReference_Chaos::IsValid() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 243–243

```
243 Возвращает false
```

<a id="sym-1511028"></a>

## FPhysicsConstraintReference_Chaos::FPhysicsConstraintReference_Chaos

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 249 · function

```
FPhysicsConstraintReference_Chaos::FPhysicsConstraintReference_Chaos()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 249–249

```
249 Вызывает Reset()
```

<a id="sym-1511029"></a>

## FPhysicsConstraintReference_Chaos::Reset

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 250 · function

```
void FPhysicsConstraintReference_Chaos::Reset()
```

Выполняет присваивание Constraint из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 250–250

```
250 Записывает в Constraint значение nullptr
```

<a id="sym-1511030"></a>

## FPhysicsConstraintReference_Chaos::IsValid

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 252 · prototype

```
bool FPhysicsConstraintReference_Chaos::IsValid() const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510644)

<a id="sym-1511031"></a>

## FPhysicsConstraintReference_Chaos::operator ->

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 256 · function

```
Chaos::FConstraintBase * FPhysicsConstraintReference_Chaos::operator ->()
```

AST · строки 256–256

```
256 Возвращает Constraint
```

<a id="sym-1511032"></a>

## FPhysicsConstraintReference_Chaos::operator ->

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 257 · function

```
const Chaos::FConstraintBase * FPhysicsConstraintReference_Chaos::operator ->() const
```

AST · строки 257–257

```
257 Возвращает Constraint
```

<a id="sym-1511033"></a>

## FPhysicsShapeReference_Chaos::FPhysicsShapeReference_Chaos

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 266 · function

```
FPhysicsShapeReference_Chaos::FPhysicsShapeReference_Chaos()
```

AST · строки 266–267

```
267 Инициализирует — : Shape(nullptr), ActorRef()
267 Пустое тело функции.
```

<a id="sym-1511034"></a>

## FPhysicsShapeReference_Chaos::FPhysicsShapeReference_Chaos

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 268 · function

```
FPhysicsShapeReference_Chaos::FPhysicsShapeReference_Chaos(Chaos::FPerShapeData * ShapeIn,const FPhysicsActorHandle & ActorRefIn)
```

AST · строки 268–269

```
269 Инициализирует — : Shape(ShapeIn), ActorRef(ActorRefIn)
269 Пустое тело функции.
```

<a id="sym-1511035"></a>

## FPhysicsShapeReference_Chaos::IsValid

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 271 · function

```
bool FPhysicsShapeReference_Chaos::IsValid() const
```

AST · строки 271–271

```
271 Возвращает (Shape != nullptr)
```

<a id="sym-1511036"></a>

## FPhysicsShapeReference_Chaos::Equals

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 272 · function

```
bool FPhysicsShapeReference_Chaos::Equals(const FPhysicsShapeReference_Chaos & Other) const
```

Результат определяет оператор == для левого операнда Shape и правого операнда Other.Shape.

AST · строки 272–272

```
272 Возвращает Shape == Other.Shape
```

<a id="sym-1511037"></a>

## FPhysicsShapeReference_Chaos::operator ==

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 273 · function

```
bool FPhysicsShapeReference_Chaos::operator ==(const FPhysicsShapeReference_Chaos & Other) const
```

Возвращает результат Equals с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–273

```
273 Возвращает Equals(Other)
```

<a id="sym-1511038"></a>

## FPhysicsShapeReference_Chaos::GetGeometry

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 274 · prototype

```
const Chaos::FImplicitObject & FPhysicsShapeReference_Chaos::GetGeometry() const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510645)

<a id="sym-1511039"></a>

## GetTypeHash

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 279 · function

```
uint32 GetTypeHash(const FPhysicsShapeReference_Chaos & InShapeReference)
```

Возвращает результат PointerHash с аргументами InShapeReference.Shape. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–282

```
281 Возвращает PointerHash(InShapeReference.Shape)
```

<a id="sym-1511040"></a>

## FPhysicsShapeAdapter_Chaos::FPhysicsShapeAdapter_Chaos

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 288 · prototype

```
FPhysicsShapeAdapter_Chaos::FPhysicsShapeAdapter_Chaos(const FQuat & Rot,const FCollisionShape & CollisionShape)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510659)

<a id="sym-1511041"></a>

## FPhysicsShapeAdapter_Chaos::~FPhysicsShapeAdapter_Chaos

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 289 · prototype

```
FPhysicsShapeAdapter_Chaos::~FPhysicsShapeAdapter_Chaos()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510660)

<a id="sym-1511042"></a>

## FPhysicsShapeAdapter_Chaos::GetGeometry

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 291 · prototype

```
const FPhysicsGeometry & FPhysicsShapeAdapter_Chaos::GetGeometry() const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510661)

<a id="sym-1511043"></a>

## FPhysicsShapeAdapter_Chaos::GetGeomPose

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 292 · prototype

```
FTransform FPhysicsShapeAdapter_Chaos::GetGeomPose(const FVector & Pos) const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510662)

<a id="sym-1511044"></a>

## FPhysicsShapeAdapter_Chaos::GetGeomOrientation

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 293 · prototype

```
const FQuat & FPhysicsShapeAdapter_Chaos::GetGeomOrientation() const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510663)

<a id="sym-1511045"></a>

## FPhysicsGeometryCollection_Chaos::FPhysicsGeometryCollection_Chaos

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 306 · prototype

```
FPhysicsGeometryCollection_Chaos::FPhysicsGeometryCollection_Chaos()
```

Явное объявление · строки 306–306

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1511046"></a>

## FPhysicsGeometryCollection_Chaos::FPhysicsGeometryCollection_Chaos

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 309 · prototype

```
FPhysicsGeometryCollection_Chaos::FPhysicsGeometryCollection_Chaos(const FPhysicsGeometryCollection_Chaos & Copy)
```

Явное объявление · строки 309–309

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1511047"></a>

## FPhysicsGeometryCollection_Chaos::operator =

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 310 · prototype

```
FPhysicsGeometryCollection_Chaos & FPhysicsGeometryCollection_Chaos::operator =(const FPhysicsGeometryCollection_Chaos & Copy)
```

Явное объявление · строки 310–310

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1511048"></a>

## FPhysicsGeometryCollection_Chaos::FPhysicsGeometryCollection_Chaos

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 311 · prototype

```
FPhysicsGeometryCollection_Chaos::FPhysicsGeometryCollection_Chaos(FPhysicsGeometryCollection_Chaos && Steal)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510647)

<a id="sym-1511049"></a>

## FPhysicsGeometryCollection_Chaos::operator =

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 312 · prototype

```
FPhysicsGeometryCollection_Chaos & FPhysicsGeometryCollection_Chaos::operator =(FPhysicsGeometryCollection_Chaos && Steal)
```

Явное объявление · строки 312–312

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1511050"></a>

## FPhysicsGeometryCollection_Chaos::~FPhysicsGeometryCollection_Chaos

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 313 · prototype

```
FPhysicsGeometryCollection_Chaos::~FPhysicsGeometryCollection_Chaos()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510646)

<a id="sym-1511051"></a>

## FPhysicsGeometryCollection_Chaos::GetType

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 315 · prototype

```
ECollisionShapeType FPhysicsGeometryCollection_Chaos::GetType() const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510648)

<a id="sym-1511052"></a>

## FPhysicsGeometryCollection_Chaos::GetGeometry

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 316 · prototype

```
const Chaos::FImplicitObject & FPhysicsGeometryCollection_Chaos::GetGeometry() const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510649)

<a id="sym-1511053"></a>

## FPhysicsGeometryCollection_Chaos::GetBoxGeometry

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 317 · prototype

```
const Chaos::TBox<Chaos::FReal,3> & FPhysicsGeometryCollection_Chaos::GetBoxGeometry() const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510652)

<a id="sym-1511054"></a>

## FPhysicsGeometryCollection_Chaos::GetSphereGeometry

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 318 · prototype

```
const Chaos::FSphere & FPhysicsGeometryCollection_Chaos::GetSphereGeometry() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1511055"></a>

## FPhysicsGeometryCollection_Chaos::GetCapsuleGeometry

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 319 · prototype

```
const Chaos::FCapsule & FPhysicsGeometryCollection_Chaos::GetCapsuleGeometry() const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510654)

<a id="sym-1511056"></a>

## FPhysicsGeometryCollection_Chaos::GetConvexGeometry

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 320 · prototype

```
const Chaos::FConvex & FPhysicsGeometryCollection_Chaos::GetConvexGeometry() const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510655)

<a id="sym-1511057"></a>

## FPhysicsGeometryCollection_Chaos::GetTriMeshGeometry

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 321 · prototype

```
const Chaos::FTriangleMeshImplicitObject & FPhysicsGeometryCollection_Chaos::GetTriMeshGeometry() const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510656)

<a id="sym-1511058"></a>

## FPhysicsGeometryCollection_Chaos::FPhysicsGeometryCollection_Chaos

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 325 · prototype

```
FPhysicsGeometryCollection_Chaos::FPhysicsGeometryCollection_Chaos(const FPhysicsShapeReference_Chaos & InShape)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510657)

<a id="sym-1511059"></a>

## FPhysicsGeometryCollection_Chaos::FPhysicsGeometryCollection_Chaos

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 326 · prototype

```
FPhysicsGeometryCollection_Chaos::FPhysicsGeometryCollection_Chaos(const FPhysicsGeometry & InGeom)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510658)

<a id="sym-1511060"></a>

## FChaosEngineInterface::~FChaosEngineInterface

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 349 · prototype

```
FChaosEngineInterface::~FChaosEngineInterface()
```

Явное объявление · строки 349–349

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1511061"></a>

## FChaosEngineInterface::CreateActor

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 351 · prototype

```
void FChaosEngineInterface::CreateActor(const FActorCreationParams & InParams,FPhysicsActorHandle & Handle,UObject * InOwner=nullptr)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510854)

<a id="sym-1511062"></a>

## FChaosEngineInterface::ReleaseActor

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 352 · prototype

```
void FChaosEngineInterface::ReleaseActor(FPhysicsActorHandle & InActorReference,FChaosScene * InScene=nullptr,bool bNeverDeferRelease=false)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510855)

<a id="sym-1511063"></a>

## FChaosEngineInterface::IsValid

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 354 · function

```
bool FChaosEngineInterface::IsValid(const FPhysicsActorHandle & Handle)
```

Результат определяет оператор != для левого операнда Handle и правого операнда nullptr.

AST · строки 354–354

```
354 Возвращает Handle != nullptr
```

<a id="sym-1511064"></a>

## FChaosEngineInterface::AddActorToSolver

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 355 · prototype

```
void FChaosEngineInterface::AddActorToSolver(const FPhysicsActorHandle & Handle,Chaos::FPhysicsSolver * Solver)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510664)

<a id="sym-1511065"></a>

## FChaosEngineInterface::RemoveActorFromSolver

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 356 · prototype

```
void FChaosEngineInterface::RemoveActorFromSolver(const FPhysicsActorHandle & Handle,Chaos::FPhysicsSolver * Solver)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510665)

<a id="sym-1511066"></a>

## FChaosEngineInterface::SetGlobalPose_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 358 · prototype

```
void FChaosEngineInterface::SetGlobalPose_AssumesLocked(const FPhysicsActorHandle & InActorReference,const FTransform & InNewPose,bool bAutoWake=true)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510857)

<a id="sym-1511067"></a>

## FChaosEngineInterface::SetKinematicTarget_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 359 · prototype

```
void FChaosEngineInterface::SetKinematicTarget_AssumesLocked(const FPhysicsActorHandle & InActorReference,const FTransform & InNewTarget)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510859)

<a id="sym-1511068"></a>

## FChaosEngineInterface::GetCurrentScene

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 361 · prototype

```
FChaosScene * FChaosEngineInterface::GetCurrentScene(const FPhysicsActorHandle & InHandle)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510856)

<a id="sym-1511069"></a>

## FChaosEngineInterface::CreateMaterial

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 363 · prototype

```
FPhysicsMaterialHandle FChaosEngineInterface::CreateMaterial(const UPhysicalMaterial * InMaterial)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510671)

<a id="sym-1511070"></a>

## FChaosEngineInterface::UpdateMaterial

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 364 · prototype

```
void FChaosEngineInterface::UpdateMaterial(FPhysicsMaterialHandle & InHandle,UPhysicalMaterial * InMaterial)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510672)

<a id="sym-1511071"></a>

## FChaosEngineInterface::ReleaseMaterial

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 365 · prototype

```
void FChaosEngineInterface::ReleaseMaterial(FPhysicsMaterialHandle & InHandle)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510673)

<a id="sym-1511072"></a>

## FChaosEngineInterface::SetUserData

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 366 · prototype

```
void FChaosEngineInterface::SetUserData(FPhysicsMaterialHandle & InHandle,void * InUserData)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510675)

<a id="sym-1511073"></a>

## FChaosEngineInterface::ReleaseMaterialMask

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 368 · prototype

```
void FChaosEngineInterface::ReleaseMaterialMask(FPhysicsMaterialMaskHandle & InHandle)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510676)

<a id="sym-1511074"></a>

## FChaosEngineInterface::CreateAggregate

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 370 · prototype

```
FPhysicsAggregateReference_Chaos FChaosEngineInterface::CreateAggregate(int32 MaxBodies)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510666)

<a id="sym-1511075"></a>

## FChaosEngineInterface::ReleaseAggregate

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 371 · prototype

```
void FChaosEngineInterface::ReleaseAggregate(FPhysicsAggregateReference_Chaos & InAggregate)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510667)

<a id="sym-1511076"></a>

## FChaosEngineInterface::GetNumActorsInAggregate

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 372 · prototype

```
int32 FChaosEngineInterface::GetNumActorsInAggregate(const FPhysicsAggregateReference_Chaos & InAggregate)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510668)

<a id="sym-1511077"></a>

## FChaosEngineInterface::AddActorToAggregate_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 373 · prototype

```
void FChaosEngineInterface::AddActorToAggregate_AssumesLocked(const FPhysicsAggregateReference_Chaos & InAggregate,const FPhysicsActorHandle & InActor)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510669)

<a id="sym-1511078"></a>

## FChaosEngineInterface::GetNumShapes

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 375 · prototype

```
int32 FChaosEngineInterface::GetNumShapes(const FPhysicsActorHandle & InHandle)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510678)

<a id="sym-1511079"></a>

## FChaosEngineInterface::ReleaseShape

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 377 · prototype

```
void FChaosEngineInterface::ReleaseShape(const FPhysicsShapeHandle & InShape)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510679)

<a id="sym-1511080"></a>

## FChaosEngineInterface::AttachShape

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 379 · prototype

```
void FChaosEngineInterface::AttachShape(const FPhysicsActorHandle & InActor,const FPhysicsShapeHandle & InNewShape)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510680)

<a id="sym-1511081"></a>

## FChaosEngineInterface::DetachShape

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 380 · prototype

```
void FChaosEngineInterface::DetachShape(const FPhysicsActorHandle & InActor,FPhysicsShapeHandle & InShape,bool bWakeTouching=true)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510681)

<a id="sym-1511082"></a>

## FChaosEngineInterface::SetSmoothEdgeCollisionsEnabled_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 382 · prototype

```
void FChaosEngineInterface::SetSmoothEdgeCollisionsEnabled_AssumesLocked(const FPhysicsActorHandle & InActor,const bool bSmoothEdgeCollisionsEnabled)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510682)

<a id="sym-1511083"></a>

## FChaosEngineInterface::AddDisabledCollisionsFor_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 384 · prototype

```
void FChaosEngineInterface::AddDisabledCollisionsFor_AssumesLocked(const TMap<FPhysicsActorHandle,TArray<FPhysicsActorHandle>> & InMap)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510683)

<a id="sym-1511084"></a>

## FChaosEngineInterface::RemoveDisabledCollisionsFor_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 385 · prototype

```
void FChaosEngineInterface::RemoveDisabledCollisionsFor_AssumesLocked(TArray<FPhysicsActorHandle> & InPhysicsActors)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510684)

<a id="sym-1511085"></a>

## FChaosEngineInterface::SetDisabled

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 387 · prototype

```
void FChaosEngineInterface::SetDisabled(const FPhysicsActorHandle & InPhysicsActor,bool bSetDisabled)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510685)

<a id="sym-1511086"></a>

## FChaosEngineInterface::IsDisabled

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 388 · prototype

```
bool FChaosEngineInterface::IsDisabled(const FPhysicsActorHandle & InPhysicsActor)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510686)

<a id="sym-1511087"></a>

## FChaosEngineInterface::SetActorUserData_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 390 · prototype

```
void FChaosEngineInterface::SetActorUserData_AssumesLocked(const FPhysicsActorHandle & InActorReference,FPhysicsUserData * InUserData)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510687)

<a id="sym-1511088"></a>

## FChaosEngineInterface::IsRigidBody

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 392 · prototype

```
bool FChaosEngineInterface::IsRigidBody(const FPhysicsActorHandle & InActorReference)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510688)

<a id="sym-1511089"></a>

## FChaosEngineInterface::IsDynamic

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 393 · prototype

```
bool FChaosEngineInterface::IsDynamic(const FPhysicsActorHandle & InActorReference)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510689)

<a id="sym-1511090"></a>

## FChaosEngineInterface::IsStatic

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 394 · prototype

```
bool FChaosEngineInterface::IsStatic(const FPhysicsActorHandle & InActorReference)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510690)

<a id="sym-1511091"></a>

## FChaosEngineInterface::IsKinematic

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 395 · prototype

```
bool FChaosEngineInterface::IsKinematic(const FPhysicsActorHandle & InActorReference)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510691)

<a id="sym-1511092"></a>

## FChaosEngineInterface::IsKinematic_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 396 · prototype

```
bool FChaosEngineInterface::IsKinematic_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510692)

<a id="sym-1511093"></a>

## FChaosEngineInterface::IsSleeping

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 397 · prototype

```
bool FChaosEngineInterface::IsSleeping(const FPhysicsActorHandle & InActorReference)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510693)

<a id="sym-1511094"></a>

## FChaosEngineInterface::IsCcdEnabled

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 398 · prototype

```
bool FChaosEngineInterface::IsCcdEnabled(const FPhysicsActorHandle & InActorReference)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510694)

<a id="sym-1511095"></a>

## FChaosEngineInterface::HasSyncSceneData

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 400 · function

```
bool FChaosEngineInterface::HasSyncSceneData(const FPhysicsActorHandle & InHandle)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 400–400

```
400 Возвращает true
```

<a id="sym-1511096"></a>

## FChaosEngineInterface::HasAsyncSceneData

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 401 · function

```
bool FChaosEngineInterface::HasAsyncSceneData(const FPhysicsActorHandle & InHandle)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 401–401

```
401 Возвращает false
```

<a id="sym-1511097"></a>

## FChaosEngineInterface::IsInScene

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 402 · prototype

```
bool FChaosEngineInterface::IsInScene(const FPhysicsActorHandle & InActorReference)
```

Реализация для этой записи пока не установлена.

<a id="sym-1511098"></a>

## FChaosEngineInterface::GetAllShapes_AssumedLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 404 · prototype

```
int32 FChaosEngineInterface::GetAllShapes_AssumedLocked(const FPhysicsActorHandle & InActorHandle,TArray<FPhysicsShapeReference_Chaos,FDefaultAllocator> & OutShapes)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510852)

<a id="sym-1511099"></a>

## FChaosEngineInterface::GetAllShapes_AssumedLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 405 · prototype

```
int32 FChaosEngineInterface::GetAllShapes_AssumedLocked(const FPhysicsActorHandle & InActorHandle,PhysicsInterfaceTypes::FInlineShapeArray & OutShapes)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510853)

<a id="sym-1511100"></a>

## FChaosEngineInterface::CanSimulate_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 407 · prototype

```
bool FChaosEngineInterface::CanSimulate_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510695)

<a id="sym-1511101"></a>

## FChaosEngineInterface::GetMass_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 408 · prototype

```
float FChaosEngineInterface::GetMass_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510696)

<a id="sym-1511102"></a>

## FChaosEngineInterface::SetSendsSleepNotifies_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 410 · prototype

```
void FChaosEngineInterface::SetSendsSleepNotifies_AssumesLocked(const FPhysicsActorHandle & InActorReference,bool bSendSleepNotifies)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510697)

<a id="sym-1511103"></a>

## FChaosEngineInterface::ClearWakeEvent_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 411 · prototype

```
void FChaosEngineInterface::ClearWakeEvent_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510698)

<a id="sym-1511104"></a>

## FChaosEngineInterface::PutToSleep_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 412 · prototype

```
void FChaosEngineInterface::PutToSleep_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510699)

<a id="sym-1511105"></a>

## FChaosEngineInterface::WakeUp_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 413 · prototype

```
void FChaosEngineInterface::WakeUp_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510700)

<a id="sym-1511106"></a>

## FChaosEngineInterface::SetIsKinematic_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 415 · prototype

```
void FChaosEngineInterface::SetIsKinematic_AssumesLocked(const FPhysicsActorHandle & InActorReference,bool bIsKinematic)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510701)

<a id="sym-1511107"></a>

## FChaosEngineInterface::SetCcdEnabled_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 416 · prototype

```
void FChaosEngineInterface::SetCcdEnabled_AssumesLocked(const FPhysicsActorHandle & InActorReference,bool bIsCcdEnabled)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510702)

<a id="sym-1511108"></a>

## FChaosEngineInterface::SetMACDEnabled_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 417 · prototype

```
void FChaosEngineInterface::SetMACDEnabled_AssumesLocked(const FPhysicsActorHandle & InActorReference,bool bIsMACDEnabled)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510703)

<a id="sym-1511109"></a>

## FChaosEngineInterface::SetPartialIslandSleepAllowed_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 418 · prototype

```
void FChaosEngineInterface::SetPartialIslandSleepAllowed_AssumesLocked(const FPhysicsActorHandle & InActorReference,bool bIsPartialIslandSleepAllowed)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510704)

<a id="sym-1511110"></a>

## FChaosEngineInterface::SetPositionSolverIterationCount_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 419 · prototype

```
void FChaosEngineInterface::SetPositionSolverIterationCount_AssumesLocked(const FPhysicsActorHandle & InActorReference,int32 PositionSolverIterationCount)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510705)

<a id="sym-1511111"></a>

## FChaosEngineInterface::SetVelocitySolverIterationCount_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 420 · prototype

```
void FChaosEngineInterface::SetVelocitySolverIterationCount_AssumesLocked(const FPhysicsActorHandle & InActorReference,int32 VelocitySolverIterationCount)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510706)

<a id="sym-1511112"></a>

## FChaosEngineInterface::SetProjectionSolverIterationCount_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 421 · prototype

```
void FChaosEngineInterface::SetProjectionSolverIterationCount_AssumesLocked(const FPhysicsActorHandle & InActorReference,int32 ProjectionSolverIterationCount)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510707)

<a id="sym-1511113"></a>

## FChaosEngineInterface::SetIgnoreAnalyticCollisions_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 422 · prototype

```
void FChaosEngineInterface::SetIgnoreAnalyticCollisions_AssumesLocked(const FPhysicsActorHandle & InActorReference,bool bIsCcdEnabled)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510708)

<a id="sym-1511114"></a>

## FChaosEngineInterface::GetGlobalPose_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 424 · prototype

```
FTransform FChaosEngineInterface::GetGlobalPose_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510709)

<a id="sym-1511115"></a>

## FChaosEngineInterface::GetTransform_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 426 · prototype

```
FTransform FChaosEngineInterface::GetTransform_AssumesLocked(const FPhysicsActorHandle & InRef,bool bForceGlobalPose=false)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510710)

<a id="sym-1511116"></a>

## FChaosEngineInterface::HasKinematicTarget_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 428 · prototype

```
bool FChaosEngineInterface::HasKinematicTarget_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510711)

<a id="sym-1511117"></a>

## FChaosEngineInterface::GetKinematicTarget_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 429 · prototype

```
FTransform FChaosEngineInterface::GetKinematicTarget_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510712)

<a id="sym-1511118"></a>

## FChaosEngineInterface::GetLinearVelocity_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 431 · prototype

```
FVector FChaosEngineInterface::GetLinearVelocity_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510713)

<a id="sym-1511119"></a>

## FChaosEngineInterface::SetLinearVelocity_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 432 · prototype

```
void FChaosEngineInterface::SetLinearVelocity_AssumesLocked(const FPhysicsActorHandle & InActorReference,const FVector & InNewVelocity,bool bAutoWake=true)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510714)

<a id="sym-1511120"></a>

## FChaosEngineInterface::GetAngularVelocity_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 434 · prototype

```
FVector FChaosEngineInterface::GetAngularVelocity_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510715)

<a id="sym-1511121"></a>

## FChaosEngineInterface::SetAngularVelocity_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 435 · prototype

```
void FChaosEngineInterface::SetAngularVelocity_AssumesLocked(const FPhysicsActorHandle & InActorReference,const FVector & InNewVelocity,bool bAutoWake=true)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510716)

<a id="sym-1511122"></a>

## FChaosEngineInterface::GetMaxAngularVelocity_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 436 · prototype

```
float FChaosEngineInterface::GetMaxAngularVelocity_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510717)

<a id="sym-1511123"></a>

## FChaosEngineInterface::GetMaxLinearVelocity_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 437 · prototype

```
float FChaosEngineInterface::GetMaxLinearVelocity_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510718)

<a id="sym-1511124"></a>

## FChaosEngineInterface::SetMaxAngularVelocity_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 438 · prototype

```
void FChaosEngineInterface::SetMaxAngularVelocity_AssumesLocked(const FPhysicsActorHandle & InActorReference,float InMaxAngularVelocityRadians)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510719)

<a id="sym-1511125"></a>

## FChaosEngineInterface::SetMaxLinearVelocity_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 439 · prototype

```
void FChaosEngineInterface::SetMaxLinearVelocity_AssumesLocked(const FPhysicsActorHandle & InActorReference,float InMaxLinearVelocity)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510720)

<a id="sym-1511126"></a>

## FChaosEngineInterface::GetMaxDepenetrationVelocity_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 441 · prototype

```
float FChaosEngineInterface::GetMaxDepenetrationVelocity_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510721)

<a id="sym-1511127"></a>

## FChaosEngineInterface::SetMaxDepenetrationVelocity_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 442 · prototype

```
void FChaosEngineInterface::SetMaxDepenetrationVelocity_AssumesLocked(const FPhysicsActorHandle & InActorReference,float InMaxDepenetrationVelocity)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510722)

<a id="sym-1511128"></a>

## FChaosEngineInterface::GetWorldVelocityAtPoint_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 444 · prototype

```
FVector FChaosEngineInterface::GetWorldVelocityAtPoint_AssumesLocked(const FPhysicsActorHandle & InActorReference,const FVector & InPoint)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510723)

<a id="sym-1511129"></a>

## FChaosEngineInterface::GetWorldVelocityAtPoint_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 445 · prototype

```
FVector FChaosEngineInterface::GetWorldVelocityAtPoint_AssumesLocked(const Chaos::FRigidBodyHandle_Internal * InActorReference,const FVector & InPoint)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510724)

<a id="sym-1511130"></a>

## FChaosEngineInterface::GetComTransform_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 447 · prototype

```
FTransform FChaosEngineInterface::GetComTransform_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510725)

<a id="sym-1511131"></a>

## FChaosEngineInterface::GetComTransformLocal_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 448 · prototype

```
FTransform FChaosEngineInterface::GetComTransformLocal_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510726)

<a id="sym-1511132"></a>

## FChaosEngineInterface::SetComTransformLocal_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 449 · prototype

```
void FChaosEngineInterface::SetComTransformLocal_AssumesLocked(const FPhysicsActorHandle & InActorReference,const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510727)

<a id="sym-1511133"></a>

## FChaosEngineInterface::GetLocalInertiaTensor_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 451 · prototype

```
FVector FChaosEngineInterface::GetLocalInertiaTensor_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510728)

<a id="sym-1511134"></a>

## FChaosEngineInterface::SetLocalInertiaTensor_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 452 · prototype

```
void FChaosEngineInterface::SetLocalInertiaTensor_AssumesLocked(const FPhysicsActorHandle & InActorReference,const FVector & InInertiaTensor)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510729)

<a id="sym-1511135"></a>

## FChaosEngineInterface::GetBounds_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 453 · prototype

```
FBox FChaosEngineInterface::GetBounds_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510730)

<a id="sym-1511136"></a>

## FChaosEngineInterface::GetBounds_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 454 · prototype

```
FBox FChaosEngineInterface::GetBounds_AssumesLocked(const FPhysicsActorHandle & InActorReference,const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510731)

<a id="sym-1511137"></a>

## FChaosEngineInterface::GetBoundsLocal_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 455 · prototype

```
FBox FChaosEngineInterface::GetBoundsLocal_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510732)

<a id="sym-1511138"></a>

## FChaosEngineInterface::SetLinearDamping_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 457 · prototype

```
void FChaosEngineInterface::SetLinearDamping_AssumesLocked(const FPhysicsActorHandle & InActorReference,float InDamping)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510733)

<a id="sym-1511139"></a>

## FChaosEngineInterface::SetAngularDamping_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 458 · prototype

```
void FChaosEngineInterface::SetAngularDamping_AssumesLocked(const FPhysicsActorHandle & InActorReference,float InDamping)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510734)

<a id="sym-1511140"></a>

## FChaosEngineInterface::AddForce_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 460 · prototype

```
void FChaosEngineInterface::AddForce_AssumesLocked(const FPhysicsActorHandle & InActorReference,const FVector & Force,bool bAllowSubstepping,bool bAccelChange,bool bIsInternal=false)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510753)

<a id="sym-1511141"></a>

## FChaosEngineInterface::AddForceAtPosition_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 461 · prototype

```
void FChaosEngineInterface::AddForceAtPosition_AssumesLocked(const FPhysicsActorHandle & InActorReference,const FVector & Force,const FVector & Position,bool bAllowSubstepping,bool bIsLocalForce=false,bool bIsInternal=false)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510754)

<a id="sym-1511142"></a>

## FChaosEngineInterface::AddRadialForce_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 462 · prototype

```
void FChaosEngineInterface::AddRadialForce_AssumesLocked(const FPhysicsActorHandle & InActorReference,const FVector & Origin,const float Radius,const float Strength,const uint8 Falloff,bool bAccelChange,bool bAllowSubstepping,bool bIsInternal=false)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510755)

<a id="sym-1511143"></a>

## FChaosEngineInterface::AddTorque_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 463 · prototype

```
void FChaosEngineInterface::AddTorque_AssumesLocked(const FPhysicsActorHandle & InActorReference,const FVector & Torque,bool bAllowSubstepping,bool bAccelChange,bool bIsInternal=false)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510756)

<a id="sym-1511144"></a>

## FChaosEngineInterface::AddImpulse_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 465 · prototype

```
void FChaosEngineInterface::AddImpulse_AssumesLocked(const FPhysicsActorHandle & InActorReference,const FVector & InForce,bool bIsInternal=false)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510746)

<a id="sym-1511145"></a>

## FChaosEngineInterface::AddAngularImpulseInRadians_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 466 · prototype

```
void FChaosEngineInterface::AddAngularImpulseInRadians_AssumesLocked(const FPhysicsActorHandle & InActorReference,const FVector & InTorque,bool bIsInternal=false)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510747)

<a id="sym-1511146"></a>

## FChaosEngineInterface::AddVelocity_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 467 · prototype

```
void FChaosEngineInterface::AddVelocity_AssumesLocked(const FPhysicsActorHandle & InActorReference,const FVector & InForce,bool bIsInternal=false)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510748)

<a id="sym-1511147"></a>

## FChaosEngineInterface::AddAngularVelocityInRadians_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 468 · prototype

```
void FChaosEngineInterface::AddAngularVelocityInRadians_AssumesLocked(const FPhysicsActorHandle & InActorReference,const FVector & InTorque,bool bIsInternal=false)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510749)

<a id="sym-1511148"></a>

## FChaosEngineInterface::AddImpulseAtLocation_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 469 · prototype

```
void FChaosEngineInterface::AddImpulseAtLocation_AssumesLocked(const FPhysicsActorHandle & InActorReference,const FVector & InImpulse,const FVector & InLocation,bool bIsInternal=false)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510750)

<a id="sym-1511149"></a>

## FChaosEngineInterface::AddVelocityChangeImpulseAtLocation_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 470 · prototype

```
void FChaosEngineInterface::AddVelocityChangeImpulseAtLocation_AssumesLocked(const FPhysicsActorHandle & InActorReference,const FVector & InVelocityDelta,const FVector & InLocation,bool bIsInternal=false)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510751)

<a id="sym-1511150"></a>

## FChaosEngineInterface::AddRadialImpulse_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 471 · prototype

```
void FChaosEngineInterface::AddRadialImpulse_AssumesLocked(const FPhysicsActorHandle & InActorReference,const FVector & InOrigin,float InRadius,float InStrength,ERadialImpulseFalloff InFalloff,bool bInVelChange,bool bIsInternal=false)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510752)

<a id="sym-1511151"></a>

## FChaosEngineInterface::IsGravityEnabled_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 473 · prototype

```
bool FChaosEngineInterface::IsGravityEnabled_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510757)

<a id="sym-1511152"></a>

## FChaosEngineInterface::SetGravityEnabled_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 474 · prototype

```
void FChaosEngineInterface::SetGravityEnabled_AssumesLocked(const FPhysicsActorHandle & InActorReference,bool bEnabled)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510758)

<a id="sym-1511153"></a>

## FChaosEngineInterface::GetGravityGroupIndex_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 475 · prototype

```
int32 FChaosEngineInterface::GetGravityGroupIndex_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510759)

<a id="sym-1511154"></a>

## FChaosEngineInterface::SetGravityGroupIndex_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 476 · prototype

```
void FChaosEngineInterface::SetGravityGroupIndex_AssumesLocked(const FPhysicsActorHandle & InActorReference,uint32 Index)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510760)

<a id="sym-1511155"></a>

## FChaosEngineInterface::GetUpdateKinematicFromSimulation_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 478 · prototype

```
bool FChaosEngineInterface::GetUpdateKinematicFromSimulation_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510761)

<a id="sym-1511156"></a>

## FChaosEngineInterface::SetUpdateKinematicFromSimulation_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 479 · prototype

```
void FChaosEngineInterface::SetUpdateKinematicFromSimulation_AssumesLocked(const FPhysicsActorHandle & InActorReference,bool bUpdateKinematicFromSimulation)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510762)

<a id="sym-1511157"></a>

## FChaosEngineInterface::GetGyroscopicTorqueEnabled_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 481 · prototype

```
bool FChaosEngineInterface::GetGyroscopicTorqueEnabled_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510763)

<a id="sym-1511158"></a>

## FChaosEngineInterface::SetGyroscopicTorqueEnabled_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 482 · prototype

```
void FChaosEngineInterface::SetGyroscopicTorqueEnabled_AssumesLocked(const FPhysicsActorHandle & InActorReference,bool bGyroscopicTorqueEnabled)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510764)

<a id="sym-1511159"></a>

## FChaosEngineInterface::SetOneWayInteraction_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 484 · prototype

```
void FChaosEngineInterface::SetOneWayInteraction_AssumesLocked(const FPhysicsActorHandle & InHandle,bool InOneWayInteraction)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510765)

<a id="sym-1511160"></a>

## FChaosEngineInterface::GetSleepEnergyThreshold_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 486 · prototype

```
float FChaosEngineInterface::GetSleepEnergyThreshold_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510766)

<a id="sym-1511161"></a>

## FChaosEngineInterface::SetSleepEnergyThreshold_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 487 · prototype

```
void FChaosEngineInterface::SetSleepEnergyThreshold_AssumesLocked(const FPhysicsActorHandle & InActorReference,float InEnergyThreshold)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510767)

<a id="sym-1511162"></a>

## FChaosEngineInterface::SetSleepThresholdMultiplier_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 489 · prototype

```
void FChaosEngineInterface::SetSleepThresholdMultiplier_AssumesLocked(const FPhysicsActorHandle & InActorReference,float ThresholdMultiplier)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510768)

<a id="sym-1511163"></a>

## FChaosEngineInterface::SetMass_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 491 · prototype

```
void FChaosEngineInterface::SetMass_AssumesLocked(const FPhysicsActorHandle & InHandle,float InMass)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510769)

<a id="sym-1511164"></a>

## FChaosEngineInterface::SetMassSpaceInertiaTensor_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 492 · prototype

```
void FChaosEngineInterface::SetMassSpaceInertiaTensor_AssumesLocked(const FPhysicsActorHandle & InHandle,const FVector & InTensor)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510770)

<a id="sym-1511165"></a>

## FChaosEngineInterface::SetComLocalPose_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 493 · prototype

```
void FChaosEngineInterface::SetComLocalPose_AssumesLocked(const FPhysicsActorHandle & InHandle,const FTransform & InComLocalPose)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510771)

<a id="sym-1511166"></a>

## FChaosEngineInterface::IsInertiaConditioningEnabled_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 495 · prototype

```
bool FChaosEngineInterface::IsInertiaConditioningEnabled_AssumesLocked(const FPhysicsActorHandle & InActorReference)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510772)

<a id="sym-1511167"></a>

## FChaosEngineInterface::SetInertiaConditioningEnabled_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 496 · prototype

```
void FChaosEngineInterface::SetInertiaConditioningEnabled_AssumesLocked(const FPhysicsActorHandle & InActorReference,bool bEnabled)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510773)

<a id="sym-1511168"></a>

## FChaosEngineInterface::GetStabilizationEnergyThreshold_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 498 · prototype

```
float FChaosEngineInterface::GetStabilizationEnergyThreshold_AssumesLocked(const FPhysicsActorHandle & InHandle)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510777)

<a id="sym-1511169"></a>

## FChaosEngineInterface::SetStabilizationEnergyThreshold_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 499 · prototype

```
void FChaosEngineInterface::SetStabilizationEnergyThreshold_AssumesLocked(const FPhysicsActorHandle & InHandle,float InThreshold)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510778)

<a id="sym-1511170"></a>

## FChaosEngineInterface::SetSolverPositionIterationCount_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 500 · prototype

```
void FChaosEngineInterface::SetSolverPositionIterationCount_AssumesLocked(const FPhysicsActorHandle & InHandle,int32 InSolverIterationCount)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510779)

<a id="sym-1511171"></a>

## FChaosEngineInterface::SetSolverVelocityIterationCount_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 501 · prototype

```
void FChaosEngineInterface::SetSolverVelocityIterationCount_AssumesLocked(const FPhysicsActorHandle & InHandle,int32 InSolverIterationCount)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510780)

<a id="sym-1511172"></a>

## FChaosEngineInterface::SetSolverProjectionIterationCount_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 502 · prototype

```
void FChaosEngineInterface::SetSolverProjectionIterationCount_AssumesLocked(const FPhysicsActorHandle & InHandle,int32 InSolverIterationCount)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510781)

<a id="sym-1511173"></a>

## FChaosEngineInterface::GetWakeCounter_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 503 · prototype

```
float FChaosEngineInterface::GetWakeCounter_AssumesLocked(const FPhysicsActorHandle & InHandle)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510782)

<a id="sym-1511174"></a>

## FChaosEngineInterface::SetWakeCounter_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 504 · prototype

```
void FChaosEngineInterface::SetWakeCounter_AssumesLocked(const FPhysicsActorHandle & InHandle,float InWakeCounter)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510783)

<a id="sym-1511175"></a>

## FChaosEngineInterface::SetInitialized_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 506 · prototype

```
void FChaosEngineInterface::SetInitialized_AssumesLocked(const FPhysicsActorHandle & InHandle,bool InInitialized)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510784)

<a id="sym-1511176"></a>

## FChaosEngineInterface::GetResourceSizeEx

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 508 · prototype

```
SIZE_T FChaosEngineInterface::GetResourceSizeEx(const FPhysicsActorHandle & InActorRef)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510785)

<a id="sym-1511177"></a>

## FChaosEngineInterface::CreateConstraint

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 510 · prototype

```
FPhysicsConstraintHandle FChaosEngineInterface::CreateConstraint(Chaos::FPhysicsObject * Body1,Chaos::FPhysicsObject * Body2,const FTransform & InLocalFrame1,const FTransform & InLocalFrame2)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510786)

<a id="sym-1511178"></a>

## FChaosEngineInterface::CreateConstraint

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 511 · prototype

```
FPhysicsConstraintHandle FChaosEngineInterface::CreateConstraint(const FPhysicsActorHandle & InActorRef1,const FPhysicsActorHandle & InActorRef2,const FTransform & InLocalFrame1,const FTransform & InLocalFrame2)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510787)

<a id="sym-1511179"></a>

## FChaosEngineInterface::CreateSuspension

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 513 · prototype

```
FPhysicsConstraintHandle FChaosEngineInterface::CreateSuspension(Chaos::FPhysicsObject * Body,const FVector & InLocalFrame)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510789)

<a id="sym-1511180"></a>

## FChaosEngineInterface::CreateSuspension

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 514 · prototype

```
FPhysicsConstraintHandle FChaosEngineInterface::CreateSuspension(const FPhysicsActorHandle & InActorRef,const FVector & InLocalFrame)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510788)

<a id="sym-1511181"></a>

## FChaosEngineInterface::SetConstraintUserData

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 515 · prototype

```
void FChaosEngineInterface::SetConstraintUserData(const FPhysicsConstraintHandle & InConstraintRef,void * InUserData)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510790)

<a id="sym-1511182"></a>

## FChaosEngineInterface::ReleaseConstraint

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 516 · prototype

```
void FChaosEngineInterface::ReleaseConstraint(FPhysicsConstraintHandle & InConstraintRef)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510791)

<a id="sym-1511183"></a>

## FChaosEngineInterface::GetLocalPose

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 518 · prototype

```
FTransform FChaosEngineInterface::GetLocalPose(const FPhysicsConstraintHandle & InConstraintRef,EConstraintFrame::Type InFrame)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510792)

<a id="sym-1511184"></a>

## FChaosEngineInterface::GetGlobalPose

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 519 · prototype

```
FTransform FChaosEngineInterface::GetGlobalPose(const FPhysicsConstraintHandle & InConstraintRef,EConstraintFrame::Type InFrame)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510794)

<a id="sym-1511185"></a>

## FChaosEngineInterface::GetLocation

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 520 · prototype

```
FVector FChaosEngineInterface::GetLocation(const FPhysicsConstraintHandle & InConstraintRef)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510795)

<a id="sym-1511186"></a>

## FChaosEngineInterface::GetForce

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 521 · prototype

```
void FChaosEngineInterface::GetForce(const FPhysicsConstraintHandle & InConstraintRef,FVector & OutLinForce,FVector & OutAngForce)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510796)

<a id="sym-1511187"></a>

## FChaosEngineInterface::GetDriveLinearVelocity

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 522 · prototype

```
void FChaosEngineInterface::GetDriveLinearVelocity(const FPhysicsConstraintHandle & InConstraintRef,FVector & OutLinVelocity)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510797)

<a id="sym-1511188"></a>

## FChaosEngineInterface::GetDriveAngularVelocity

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 523 · prototype

```
void FChaosEngineInterface::GetDriveAngularVelocity(const FPhysicsConstraintHandle & InConstraintRef,FVector & OutAngVelocity)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510798)

<a id="sym-1511189"></a>

## FChaosEngineInterface::GetCurrentSwing1

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 525 · prototype

```
float FChaosEngineInterface::GetCurrentSwing1(const FPhysicsConstraintHandle & InConstraintRef)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510800)

<a id="sym-1511190"></a>

## FChaosEngineInterface::GetCurrentSwing2

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 526 · prototype

```
float FChaosEngineInterface::GetCurrentSwing2(const FPhysicsConstraintHandle & InConstraintRef)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510801)

<a id="sym-1511191"></a>

## FChaosEngineInterface::GetCurrentTwist

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 527 · prototype

```
float FChaosEngineInterface::GetCurrentTwist(const FPhysicsConstraintHandle & InConstraintRef)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510802)

<a id="sym-1511192"></a>

## FChaosEngineInterface::SetCanVisualize

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 529 · prototype

```
void FChaosEngineInterface::SetCanVisualize(const FPhysicsConstraintHandle & InConstraintRef,bool bInCanVisualize)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510803)

<a id="sym-1511193"></a>

## FChaosEngineInterface::SetCollisionEnabled

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 530 · prototype

```
void FChaosEngineInterface::SetCollisionEnabled(const FPhysicsConstraintHandle & InConstraintRef,bool bInCollisionEnabled)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510804)

<a id="sym-1511194"></a>

## FChaosEngineInterface::SetProjectionEnabled_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 531 · prototype

```
void FChaosEngineInterface::SetProjectionEnabled_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef,bool bInProjectionEnabled,float InLinearAlpha=1.0f,float InAngularAlpha=0.0f,float InLinearTolerance=0.0f,float InAngularToleranceDeg=0.0f)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510805)

<a id="sym-1511195"></a>

## FChaosEngineInterface::SetShockPropagationEnabled_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 532 · prototype

```
void FChaosEngineInterface::SetShockPropagationEnabled_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef,bool bInShockPropagationEnabled,float InShockPropagationAlpha)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510806)

<a id="sym-1511196"></a>

## FChaosEngineInterface::SetParentDominates_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 533 · prototype

```
void FChaosEngineInterface::SetParentDominates_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef,bool bInParentDominates)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510807)

<a id="sym-1511197"></a>

## FChaosEngineInterface::SetMassConditioningEnabled_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 534 · prototype

```
void FChaosEngineInterface::SetMassConditioningEnabled_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef,bool bInMassConditioningEnabled)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510808)

<a id="sym-1511198"></a>

## FChaosEngineInterface::SetUseLinearJointSolver_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 535 · prototype

```
void FChaosEngineInterface::SetUseLinearJointSolver_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef,bool bInUseLinearJointSolver)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510809)

<a id="sym-1511199"></a>

## FChaosEngineInterface::SetBreakForces_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 536 · prototype

```
void FChaosEngineInterface::SetBreakForces_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef,float InLinearBreakForce,float InAngularBreakForce)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510810)

<a id="sym-1511200"></a>

## FChaosEngineInterface::SetViolationCallbackThresholds_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 537 · prototype

```
void FChaosEngineInterface::SetViolationCallbackThresholds_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef,float InLinearBreakViolation,float InAngularBreakViolation)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510811)

<a id="sym-1511201"></a>

## FChaosEngineInterface::SetPlasticityLimits_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 538 · prototype

```
void FChaosEngineInterface::SetPlasticityLimits_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef,float InLinearPlasticityLimit,float InAngularPlasticityLimit,EConstraintPlasticityType InLinearPlasticityType)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510812)

<a id="sym-1511202"></a>

## FChaosEngineInterface::SetContactTransferScale_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 539 · prototype

```
void FChaosEngineInterface::SetContactTransferScale_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef,float InContactTransferScale)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510813)

<a id="sym-1511203"></a>

## FChaosEngineInterface::SetLocalPose

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 540 · prototype

```
void FChaosEngineInterface::SetLocalPose(const FPhysicsConstraintHandle & InConstraintRef,const FTransform & InPose,EConstraintFrame::Type InFrame)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510814)

<a id="sym-1511204"></a>

## FChaosEngineInterface::SetDrivePosition

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 542 · prototype

```
void FChaosEngineInterface::SetDrivePosition(const FPhysicsConstraintHandle & InConstraintRef,const FVector & InPosition)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510815)

<a id="sym-1511205"></a>

## FChaosEngineInterface::SetDriveOrientation

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 543 · prototype

```
void FChaosEngineInterface::SetDriveOrientation(const FPhysicsConstraintHandle & InConstraintRef,const FQuat & InOrientation)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510816)

<a id="sym-1511206"></a>

## FChaosEngineInterface::SetDriveLinearVelocity

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 544 · prototype

```
void FChaosEngineInterface::SetDriveLinearVelocity(const FPhysicsConstraintHandle & InConstraintRef,const FVector & InLinVelocity)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510817)

<a id="sym-1511207"></a>

## FChaosEngineInterface::SetDriveAngularVelocity

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 545 · prototype

```
void FChaosEngineInterface::SetDriveAngularVelocity(const FPhysicsConstraintHandle & InConstraintRef,const FVector & InAngVelocity)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510818)

<a id="sym-1511208"></a>

## FChaosEngineInterface::SetTwistLimit

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 547 · prototype

```
void FChaosEngineInterface::SetTwistLimit(const FPhysicsConstraintHandle & InConstraintRef,float InLowerLimit,float InUpperLimit,float InContactDistance)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510819)

<a id="sym-1511209"></a>

## FChaosEngineInterface::SetSwingLimit

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 548 · prototype

```
void FChaosEngineInterface::SetSwingLimit(const FPhysicsConstraintHandle & InConstraintRef,float InYLimit,float InZLimit,float InContactDistance)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510820)

<a id="sym-1511210"></a>

## FChaosEngineInterface::SetLinearLimit

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 549 · prototype

```
void FChaosEngineInterface::SetLinearLimit(const FPhysicsConstraintHandle & InConstraintRef,float InLimit)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510821)

<a id="sym-1511211"></a>

## FChaosEngineInterface::IsBroken

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 551 · prototype

```
bool FChaosEngineInterface::IsBroken(const FPhysicsConstraintHandle & InConstraintRef)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510822)

<a id="sym-1511212"></a>

## FChaosEngineInterface::SetGeometry

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 553 · prototype

```
void FChaosEngineInterface::SetGeometry(FPhysicsShapeHandle & InShape,Chaos::FImplicitObjectPtr && InGeometry)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510823)

<a id="sym-1511213"></a>

## FChaosEngineInterface::SetGeometry

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 556 · function

```
void FChaosEngineInterface::SetGeometry(FPhysicsShapeHandle & InShape,TUniquePtr<Chaos::FImplicitObject> && InGeometry)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 556–556

```
556 Вызывает check(false)
```

<a id="sym-1511214"></a>

## FChaosEngineInterface::GetSimulationFilter

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 558 · prototype

```
FCollisionFilterData FChaosEngineInterface::GetSimulationFilter(const FPhysicsShapeHandle & InShape)
```

Реализация для этой записи пока не установлена.

<a id="sym-1511215"></a>

## FChaosEngineInterface::GetQueryFilter

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 559 · prototype

```
FCollisionFilterData FChaosEngineInterface::GetQueryFilter(const FPhysicsShapeHandle & InShape)
```

Реализация для этой записи пока не установлена.

<a id="sym-1511216"></a>

## FChaosEngineInterface::GetShapeFilterData

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 560 · prototype

```
Chaos::Filter::FShapeFilterData FChaosEngineInterface::GetShapeFilterData(const FPhysicsShapeHandle & InShape)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510830)

<a id="sym-1511217"></a>

## FChaosEngineInterface::GetFilterInstanceData

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 561 · prototype

```
Chaos::Filter::FInstanceData FChaosEngineInterface::GetFilterInstanceData(const FPhysicsShapeHandle & InShape)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510831)

<a id="sym-1511218"></a>

## FChaosEngineInterface::GetCombinedShapeFilterData

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 562 · prototype

```
Chaos::Filter::FCombinedShapeFilterData FChaosEngineInterface::GetCombinedShapeFilterData(const FPhysicsShapeHandle & InShape)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510832)

<a id="sym-1511219"></a>

## FChaosEngineInterface::IsSimulationShape

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 563 · prototype

```
bool FChaosEngineInterface::IsSimulationShape(const FPhysicsShapeHandle & InShape)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510838)

<a id="sym-1511220"></a>

## FChaosEngineInterface::IsQueryShape

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 564 · prototype

```
bool FChaosEngineInterface::IsQueryShape(const FPhysicsShapeHandle & InShape)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510839)

<a id="sym-1511221"></a>

## FChaosEngineInterface::GetShapeType

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 565 · prototype

```
ECollisionShapeType FChaosEngineInterface::GetShapeType(const FPhysicsShapeHandle & InShape)
```

Реализация для этой записи пока не установлена.

<a id="sym-1511222"></a>

## FChaosEngineInterface::GetLocalTransform

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 566 · prototype

```
FTransform FChaosEngineInterface::GetLocalTransform(const FPhysicsShapeHandle & InShape)
```

Реализация для этой записи пока не установлена.

<a id="sym-1511223"></a>

## FChaosEngineInterface::GetUserData

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 569 · prototype

```
void * FChaosEngineInterface::GetUserData(const FPhysicsShapeHandle & InShape)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510677)

<a id="sym-1511224"></a>

## FChaosEngineInterface::SetUserData

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 570 · prototype

```
void FChaosEngineInterface::SetUserData(const FPhysicsShapeHandle & InShape,void * InUserData)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510674)

<a id="sym-1511225"></a>

## FChaosEngineInterface::CloneShape

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 571 · prototype

```
FPhysicsShapeHandle FChaosEngineInterface::CloneShape(const FPhysicsShapeHandle & InShape)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510824)

<a id="sym-1511226"></a>

## FChaosEngineInterface::GetGeometryCollection

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 572 · prototype

```
FPhysicsGeometryCollection_Chaos FChaosEngineInterface::GetGeometryCollection(const FPhysicsShapeHandle & InShape)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510825)

<a id="sym-1511227"></a>

## FChaosEngineInterface::GetGeometryCollection

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 573 · prototype

```
FPhysicsGeometryCollection_Chaos FChaosEngineInterface::GetGeometryCollection(const FPhysicsGeometry & InShape)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510826)

<a id="sym-1511228"></a>

## FChaosEngineInterface::SetMaskFilter

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 577 · prototype

```
void FChaosEngineInterface::SetMaskFilter(const FPhysicsShapeHandle & InShape,FMaskFilter InFilter)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510827)

Комментарий исходника

```
@todo(mlentine): Which of these do we need to support?
Set the mask filter of a shape, which is an extra level of filtering during collision detection / query for extra channels like "Blue Team" and "Red Team"
```

<a id="sym-1511229"></a>

## FChaosEngineInterface::SetSimulationFilter

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 578 · prototype

```
void FChaosEngineInterface::SetSimulationFilter(const FPhysicsShapeHandle & InShape,const FCollisionFilterData & InFilter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1511230"></a>

## FChaosEngineInterface::SetQueryFilter

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 579 · prototype

```
void FChaosEngineInterface::SetQueryFilter(const FPhysicsShapeHandle & InShape,const FCollisionFilterData & InFilter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1511231"></a>

## FChaosEngineInterface::SetShapeFilterData

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 580 · prototype

```
void FChaosEngineInterface::SetShapeFilterData(const FPhysicsShapeHandle & InShape,const Chaos::Filter::FShapeFilterData & InFilter)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510835)

<a id="sym-1511232"></a>

## FChaosEngineInterface::SetFilterInstanceData

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 581 · prototype

```
void FChaosEngineInterface::SetFilterInstanceData(const FPhysicsShapeHandle & InShape,const Chaos::Filter::FInstanceData & InFilter)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510836)

<a id="sym-1511233"></a>

## FChaosEngineInterface::SetCombinedShapeFilterData

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 582 · prototype

```
void FChaosEngineInterface::SetCombinedShapeFilterData(const FPhysicsShapeHandle & InShape,const Chaos::Filter::FCombinedShapeFilterData & InFilter)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2076](symbols-1511.md#sym-1510833) · [строка 2083](symbols-1511.md#sym-1510834)

<a id="sym-1511234"></a>

## FChaosEngineInterface::SetIsSimulationShape

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 583 · prototype

```
void FChaosEngineInterface::SetIsSimulationShape(const FPhysicsShapeHandle & InShape,bool bIsSimShape)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510774)

<a id="sym-1511235"></a>

## FChaosEngineInterface::SetIsProbeShape

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 584 · prototype

```
void FChaosEngineInterface::SetIsProbeShape(const FPhysicsShapeHandle & InShape,bool bIsProbeShape)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510775)

<a id="sym-1511236"></a>

## FChaosEngineInterface::SetIsQueryShape

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 585 · prototype

```
void FChaosEngineInterface::SetIsQueryShape(const FPhysicsShapeHandle & InShape,bool bIsQueryShape)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510776)

<a id="sym-1511237"></a>

## FChaosEngineInterface::SetLocalTransform

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 586 · prototype

```
void FChaosEngineInterface::SetLocalTransform(const FPhysicsShapeHandle & InShape,const FTransform & NewLocalTransform)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510842)

<a id="sym-1511238"></a>

## FChaosEngineInterface::SerializeParticleStateToBuffer

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 588 · prototype

```
UE_INTERNAL void FChaosEngineInterface::SerializeParticleStateToBuffer(const FPhysicsActorHandle & InActorHandle,Chaos::FSerializedDataBuffer & OutSerializedData,Chaos::ESerializedDataContext DataContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1511239"></a>

## FChaosEngineInterface::ApplySerializedStateToParticle

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 589 · prototype

```
UE_INTERNAL void FChaosEngineInterface::ApplySerializedStateToParticle(const FPhysicsActorHandle & InActorHandle,TUniquePtr<Chaos::FSerializedDataBuffer> && InSerializedData,Chaos::ESerializedDataContext DataContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1511240"></a>

## FChaosEngineInterface::SerializeConstraintStateToBuffer

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 591 · prototype

```
UE_INTERNAL void FChaosEngineInterface::SerializeConstraintStateToBuffer(const FPhysicsConstraintHandle & ConstraintHandle,Chaos::FSerializedDataBuffer & OutSerializedData,Chaos::ESerializedDataContext DataContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1511241"></a>

## FChaosEngineInterface::ApplySerializedStateToConstraint

Source/Runtime/PhysicsCore/Public/Chaos/ChaosEngineInterface.h, строка 592 · prototype

```
UE_INTERNAL void FChaosEngineInterface::ApplySerializedStateToConstraint(const FPhysicsConstraintHandle & ConstraintHandle,Chaos::FSerializedDataBufferPtr && InSerializedData,Chaos::ESerializedDataContext DataContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1511242"></a>

## UChaosPhysicalMaterial::CopyTo

Source/Runtime/PhysicsCore/Public/Chaos/ChaosPhysicalMaterial.h, строка 27 · prototype

```
void UChaosPhysicalMaterial::CopyTo(Chaos::FChaosPhysicsMaterial & Mat) const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510870)

Комментарий исходника

```
Update the values in \p Mat to reflect the values in this \c UObject.
```

<a id="sym-1511243"></a>

## FChaosSceneCallbackInput::Reset

Source/Runtime/PhysicsCore/Public/Chaos/ChaosScene.h, строка 72 · function

```
void FChaosSceneCallbackInput::Reset()
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-1511244"></a>

## FChaosSceneSimCallback::OnPreSimulate_Internal

Source/Runtime/PhysicsCore/Public/Chaos/ChaosScene.h, строка 77 · prototype

```
void FChaosSceneSimCallback::OnPreSimulate_Internal()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510886)

<a id="sym-1511245"></a>

## FChaosSceneSimCallback::GetFNameForStatId

Source/Runtime/PhysicsCore/Public/Chaos/ChaosScene.h, строка 78 · prototype

```
FName FChaosSceneSimCallback::GetFNameForStatId() const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510887)

<a id="sym-1511246"></a>

## FChaosScene::FChaosScene

Source/Runtime/PhysicsCore/Public/Chaos/ChaosScene.h, строка 90 · prototype

```
FChaosScene::FChaosScene(UObject * OwnerPtr,Chaos::FReal InAsyncDt,const FName & DebugName=NAME_None)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510873)

<a id="sym-1511247"></a>

## FChaosScene::~FChaosScene

Source/Runtime/PhysicsCore/Public/Chaos/ChaosScene.h, строка 96 · prototype

```
FChaosScene::~FChaosScene()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510874)

<a id="sym-1511248"></a>

## FChaosScene::GetSolver

Source/Runtime/PhysicsCore/Public/Chaos/ChaosScene.h, строка 101 · function

```
Chaos::FPhysicsSolver * FChaosScene::GetSolver() const
```

AST · строки 101–101

```
101 Возвращает SceneSolver
```

<a id="sym-1511249"></a>

## FChaosScene::AddReferencedObjects

Source/Runtime/PhysicsCore/Public/Chaos/ChaosScene.h, строка 105 · prototype

```
void FChaosScene::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510875)

Комментарий исходника

```
FGCObject Interface ///////////////////////////////////////////////////
```

<a id="sym-1511250"></a>

## FChaosScene::GetReferencerName

Source/Runtime/PhysicsCore/Public/Chaos/ChaosScene.h, строка 106 · function

```
FString FChaosScene::GetReferencerName() const
```

AST · строки 106–109

```
108 Возвращает "FChaosScene"
```

<a id="sym-1511251"></a>

## FChaosScene::GetSpacialAcceleration

Source/Runtime/PhysicsCore/Public/Chaos/ChaosScene.h, строка 113 · prototype

```
const Chaos::ISpatialAcceleration<Chaos::FAccelerationStructureHandle,Chaos::FReal,3> * FChaosScene::GetSpacialAcceleration() const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510877)

<a id="sym-1511252"></a>

## FChaosScene::GetSpacialAcceleration

Source/Runtime/PhysicsCore/Public/Chaos/ChaosScene.h, строка 114 · prototype

```
Chaos::ISpatialAcceleration<Chaos::FAccelerationStructureHandle,Chaos::FReal,3> * FChaosScene::GetSpacialAcceleration()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510878)

<a id="sym-1511253"></a>

## FChaosScene::AddActorsToScene_AssumesLocked

Source/Runtime/PhysicsCore/Public/Chaos/ChaosScene.h, строка 116 · prototype

```
void FChaosScene::AddActorsToScene_AssumesLocked(TArray<FPhysicsActorHandle> & InHandles,const bool bImmediate=true)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510885)

<a id="sym-1511254"></a>

## FChaosScene::RemoveActorFromAccelerationStructure

Source/Runtime/PhysicsCore/Public/Chaos/ChaosScene.h, строка 117 · prototype

```
void FChaosScene::RemoveActorFromAccelerationStructure(FPhysicsActorHandle Actor)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510881)

<a id="sym-1511255"></a>

## FChaosScene::RemoveActorFromAccelerationStructureImp

Source/Runtime/PhysicsCore/Public/Chaos/ChaosScene.h, строка 118 · prototype

```
void FChaosScene::RemoveActorFromAccelerationStructureImp(Chaos::FGeometryParticle * Particle)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510882)

<a id="sym-1511256"></a>

## FChaosScene::UpdateActorsInAccelerationStructure

Source/Runtime/PhysicsCore/Public/Chaos/ChaosScene.h, строка 119 · prototype

```
void FChaosScene::UpdateActorsInAccelerationStructure(const TArrayView<FPhysicsActorHandle> & Actors)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510884)

<a id="sym-1511257"></a>

## FChaosScene::UpdateActorInAccelerationStructure

Source/Runtime/PhysicsCore/Public/Chaos/ChaosScene.h, строка 120 · prototype

```
void FChaosScene::UpdateActorInAccelerationStructure(const FPhysicsActorHandle & Actor)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510883)

<a id="sym-1511258"></a>

## FChaosScene::WaitPhysScenes

Source/Runtime/PhysicsCore/Public/Chaos/ChaosScene.h, строка 122 · prototype

```
void FChaosScene::WaitPhysScenes()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510902)

<a id="sym-1511259"></a>

## FChaosScene::CopySolverAccelerationStructure

Source/Runtime/PhysicsCore/Public/Chaos/ChaosScene.h, строка 128 · prototype

```
void FChaosScene::CopySolverAccelerationStructure()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510879)

Комментарий исходника

```
Copies the acceleration structure out of the solver, does no thread safety checking so ensure calls
to this are made at appropriate sync points if required
```

<a id="sym-1511260"></a>

## FChaosScene::Flush

Source/Runtime/PhysicsCore/Public/Chaos/ChaosScene.h, строка 135 · prototype

```
void FChaosScene::Flush()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510880)

Комментарий исходника

```
Flushes all pending global, task and solver command queues and refreshes the spatial acceleration
for the scene. Required when querying against a currently non-running scene to ensure the scene
is correctly represented
```

<a id="sym-1511261"></a>

## FChaosScene::AddPieModifiedObject

Source/Runtime/PhysicsCore/Public/Chaos/ChaosScene.h, строка 137 · prototype

```
void FChaosScene::AddPieModifiedObject(UObject * InObj)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510876)

<a id="sym-1511262"></a>

## FChaosScene::StartFrame

Source/Runtime/PhysicsCore/Public/Chaos/ChaosScene.h, строка 140 · prototype

```
void FChaosScene::StartFrame()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510890)

<a id="sym-1511263"></a>

## FChaosScene::SetUpForFrame

Source/Runtime/PhysicsCore/Public/Chaos/ChaosScene.h, строка 141 · prototype

```
void FChaosScene::SetUpForFrame(const FVector * NewGrav,float InDeltaSeconds,float InMinPhysicsDeltaTime,float InMaxPhysicsDeltaTime,float InMaxSubstepDeltaTime,int32 InMaxSubsteps,bool bSubstepping)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510889)

<a id="sym-1511264"></a>

## FChaosScene::EndFrame

Source/Runtime/PhysicsCore/Public/Chaos/ChaosScene.h, строка 142 · prototype

```
void FChaosScene::EndFrame()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510900)

<a id="sym-1511265"></a>

## FChaosScene::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/PhysicsCore/Public/Chaos/ChaosScene.h, строка 144 · prototype

```
FChaosScene::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPhysScenePostTick,FChaosScene *)
```

Явное объявление · строки 144–144

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPhysScenePostTick,FChaosScene *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1511266"></a>

## FChaosScene::KillSafeAsyncTasks

Source/Runtime/PhysicsCore/Public/Chaos/ChaosScene.h, строка 147 · prototype

```
void FChaosScene::KillSafeAsyncTasks()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510892)

<a id="sym-1511267"></a>

## FChaosScene::WaitSolverTasks

Source/Runtime/PhysicsCore/Public/Chaos/ChaosScene.h, строка 148 · prototype

```
void FChaosScene::WaitSolverTasks()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510893)

<a id="sym-1511268"></a>

## FChaosScene::AreAnyTasksPending

Source/Runtime/PhysicsCore/Public/Chaos/ChaosScene.h, строка 149 · prototype

```
bool FChaosScene::AreAnyTasksPending() const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510894)

<a id="sym-1511269"></a>

## FChaosScene::BeginDestroy

Source/Runtime/PhysicsCore/Public/Chaos/ChaosScene.h, строка 150 · prototype

```
void FChaosScene::BeginDestroy()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510895)

<a id="sym-1511270"></a>

## FChaosScene::IsCompletionEventComplete

Source/Runtime/PhysicsCore/Public/Chaos/ChaosScene.h, строка 151 · prototype

```
bool FChaosScene::IsCompletionEventComplete() const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510896)

<a id="sym-1511271"></a>

## FChaosScene::GetCompletionEvents

Source/Runtime/PhysicsCore/Public/Chaos/ChaosScene.h, строка 152 · prototype

```
FGraphEventArray FChaosScene::GetCompletionEvents()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510903)

<a id="sym-1511272"></a>

## FChaosScene::SetNetworkDeltaTimeScale

Source/Runtime/PhysicsCore/Public/Chaos/ChaosScene.h, строка 154 · function

```
void FChaosScene::SetNetworkDeltaTimeScale(float InDeltaTimeScale)
```

Выполняет присваивание MNetworkDeltaTimeScale из InDeltaTimeScale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 154–154

```
154 Записывает в MNetworkDeltaTimeScale значение InDeltaTimeScale
```

<a id="sym-1511273"></a>

## FChaosScene::GetNetworkDeltaTimeScale

Source/Runtime/PhysicsCore/Public/Chaos/ChaosScene.h, строка 155 · function

```
float FChaosScene::GetNetworkDeltaTimeScale() const
```

AST · строки 155–155

```
155 Возвращает MNetworkDeltaTimeScale
```

<a id="sym-1511274"></a>

## FChaosScene::OnStartFrame

Source/Runtime/PhysicsCore/Public/Chaos/ChaosScene.h, строка 177 · function

```
float FChaosScene::OnStartFrame(float InDeltaTime)
```

AST · строки 177–177

```
177 Возвращает InDeltaTime
```

<a id="sym-1511275"></a>

## FChaosScene::OnSyncBodies

Source/Runtime/PhysicsCore/Public/Chaos/ChaosScene.h, строка 178 · prototype

```
void FChaosScene::OnSyncBodies(Chaos::FPhysicsSolverBase * Solver)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510891)

<a id="sym-1511276"></a>

## FChaosScene::GetPhysicsSolvers

Source/Runtime/PhysicsCore/Public/Chaos/ChaosScene.h, строка 188 · prototype

```
TArray<Chaos::FPhysicsSolverBase * > FChaosScene::GetPhysicsSolvers() const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510899)

Комментарий исходника

```
Get all the physics solvers with the same owner
```

<a id="sym-1511277"></a>

## FChaosScene::SetGravity

Source/Runtime/PhysicsCore/Public/Chaos/ChaosScene.h, строка 190 · prototype

```
void FChaosScene::SetGravity(const Chaos::FVec3 & Acceleration)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510888)

<a id="sym-1511278"></a>

## FChaosScene::SyncBodies

Source/Runtime/PhysicsCore/Public/Chaos/ChaosScene.h, строка 193 · prototype

```
void FChaosScene::SyncBodies(TSolver * Solver)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510897)

<a id="sym-1511279"></a>

## FChaosScene::GetChaosVDContextData

Source/Runtime/PhysicsCore/Public/Chaos/ChaosScene.h, строка 205 · function

```
FChaosVDContext & FChaosScene::GetChaosVDContextData()
```

Границы Ctags · строки 205–208

```
207 Возвращает CVDContextData
```

<a id="sym-1511280"></a>

## FChaosScene::GetDebugDrawScene

Source/Runtime/PhysicsCore/Public/Chaos/ChaosScene.h, строка 213 · function

```
const ChaosDD::Private::FChaosDDScenePtr & FChaosScene::GetDebugDrawScene() const
```

Границы Ctags · строки 213–216

```
215 Возвращает CDDScene
```

<a id="sym-1511281"></a>

## FChaosScene::SetDebugDrawScene

Source/Runtime/PhysicsCore/Public/Chaos/ChaosScene.h, строка 218 · prototype

```
void FChaosScene::SetDebugDrawScene(const ChaosDD::Private::FChaosDDScenePtr & CDDScene)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510904)

<a id="sym-1511282"></a>

## FChaosUserDefinedEntity::FChaosUserDefinedEntity

Source/Runtime/PhysicsCore/Public/Chaos/ChaosUserEntity.h, строка 11 · prototype

```
FChaosUserDefinedEntity::FChaosUserDefinedEntity()
```

Явное объявление · строки 11–11

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1511283"></a>

## FChaosUserDefinedEntity::FChaosUserDefinedEntity

Source/Runtime/PhysicsCore/Public/Chaos/ChaosUserEntity.h, строка 12 · function

```
FChaosUserDefinedEntity::FChaosUserDefinedEntity(FName InEntityTypeName)
```

AST · строки 12–12

```
12 Инициализирует — : EntityTypeName(InEntityTypeName)
12 Пустое тело функции.
```

<a id="sym-1511284"></a>

## FChaosUserDefinedEntity::~FChaosUserDefinedEntity

Source/Runtime/PhysicsCore/Public/Chaos/ChaosUserEntity.h, строка 13 · prototype

```
FChaosUserDefinedEntity::~FChaosUserDefinedEntity()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1511285"></a>

## FChaosUserDefinedEntity::GetEntityTypeName

Source/Runtime/PhysicsCore/Public/Chaos/ChaosUserEntity.h, строка 15 · function

```
FName FChaosUserDefinedEntity::GetEntityTypeName()
```

AST · строки 15–17

```
16 Возвращает EntityTypeName
```

<a id="sym-1511286"></a>

## FChaosUserDefinedEntity::GetOwnerObject

Source/Runtime/PhysicsCore/Public/Chaos/ChaosUserEntity.h, строка 20 · prototype

```
TWeakObjectPtr<UObject> FChaosUserDefinedEntity::GetOwnerObject()
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511287"></a>

## FChaosUserEntityAppend::FChaosUserEntityAppend

Source/Runtime/PhysicsCore/Public/Chaos/ChaosUserEntity.h, строка 29 · function

```
FChaosUserEntityAppend::FChaosUserEntityAppend()
```

AST · строки 29–36

```
30 Инициализирует — : FChaosUserData() , ChaosUserData(nullptr) , UserDefinedEntity(nullptr)
34 Записывает в Type значение EChaosUserDataType::ChaosUserEntity
35 Записывает в Payload значение this
```

<a id="sym-1511288"></a>

## FChaosUserEntityAppend::GetOwnerObject

Source/Runtime/PhysicsCore/Public/Chaos/ChaosUserEntity.h, строка 42 · function

```
TWeakObjectPtr<UObject> FChaosUserEntityAppend::GetOwnerObject()
```

AST · строки 42–49

```
44 Если (UserDefinedEntity != nullptr)
46   Возвращает UserDefinedEntity->GetOwnerObject()
48 Возвращает TWeakObjectPtr<UObject>()
```

<a id="sym-1511289"></a>

## ChaosInterface::FPhysicsRaycastInputAdapater::FPhysicsRaycastInputAdapater

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 41 · function

```
ChaosInterface::FPhysicsRaycastInputAdapater::FPhysicsRaycastInputAdapater(const FVector & InStart,const FVector & InDir,const EHitFlags InFlags)
```

AST · строки 41–47

```
42 Инициализирует — : Start(InStart) , Dir(InDir) , OutputFlags(InFlags)
45 Пустое тело функции.
```

<a id="sym-1511290"></a>

## ChaosInterface::FPhysicsSweepInputAdapater::FPhysicsSweepInputAdapater

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 56 · function

```
ChaosInterface::FPhysicsSweepInputAdapater::FPhysicsSweepInputAdapater(const FTransform & InStartTM,const FVector & InDir,const EHitFlags InFlags)
```

AST · строки 56–62

```
57 Инициализирует — : StartTM(InStartTM) , Dir(InDir) , OutputFlags(InFlags)
60 Пустое тело функции.
```

<a id="sym-1511291"></a>

## ChaosInterface::FPhysicsOverlapInputAdapater::FPhysicsOverlapInputAdapater

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 71 · function

```
ChaosInterface::FPhysicsOverlapInputAdapater::FPhysicsOverlapInputAdapater(const FTransform & InPose)
```

AST · строки 71–75

```
72 Инициализирует — : GeomPose(InPose)
73 Пустое тело функции.
```

<a id="sym-1511292"></a>

## ChaosInterface::FQueryDebugParams::FQueryDebugParams

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 83 · function

```
ChaosInterface::FQueryDebugParams::FQueryDebugParams()
```

AST · строки 83–85

```
84 Инициализирует — : bDebugQuery(false) , bExternalQuery(true)
85 Пустое тело функции.
```

<a id="sym-1511293"></a>

## ChaosInterface::FQueryDebugParams::IsDebugQuery

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 88 · function

```
bool ChaosInterface::FQueryDebugParams::IsDebugQuery() const
```

AST · строки 88–88

```
88 Возвращает bDebugQuery
```

<a id="sym-1511294"></a>

## ChaosInterface::FQueryDebugParams::IsExternalQuery

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 89 · function

```
bool ChaosInterface::FQueryDebugParams::IsExternalQuery() const
```

AST · строки 89–89

```
89 Возвращает bExternalQuery
```

<a id="sym-1511295"></a>

## ChaosInterface::GetQueryFilterData

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 98 · prototype

```
FCollisionFilterData ChaosInterface::GetQueryFilterData(const Chaos::FPerShapeData & Shape)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510864)

<a id="sym-1511296"></a>

## ChaosInterface::GetSimulationFilterData

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 99 · prototype

```
FCollisionFilterData ChaosInterface::GetSimulationFilterData(const Chaos::FPerShapeData & Shape)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510865)

<a id="sym-1511297"></a>

## ChaosInterface::GetShapeFilterData

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 100 · prototype

```
Chaos::Filter::FShapeFilterData ChaosInterface::GetShapeFilterData(const Chaos::FPerShapeData & Shape)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510866)

<a id="sym-1511298"></a>

## ChaosInterface::GetFilterInstanceData

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 101 · prototype

```
Chaos::Filter::FInstanceData ChaosInterface::GetFilterInstanceData(const Chaos::FPerShapeData & Shape)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510867)

<a id="sym-1511299"></a>

## ChaosInterface::GetCombinedShapeFilterData

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 102 · prototype

```
Chaos::Filter::FCombinedShapeFilterData ChaosInterface::GetCombinedShapeFilterData(const Chaos::FPerShapeData & Shape)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510868)

<a id="sym-1511300"></a>

## ChaosInterface::GetImplicitType

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 105 · prototype

```
ECollisionShapeType ChaosInterface::GetImplicitType(const Chaos::FImplicitObject & InGeometry)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510861)

<a id="sym-1511301"></a>

## ChaosInterface::GetType

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 107 · function

```
ECollisionShapeType ChaosInterface::GetType(const Chaos::FImplicitObject & InGeometry)
```

Возвращает результат GetImplicitType с аргументами InGeometry. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает GetImplicitType(InGeometry)
```

<a id="sym-1511302"></a>

## ChaosInterface::GetRadius

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 112 · prototype

```
Chaos::FReal ChaosInterface::GetRadius(const Chaos::FCapsule & InCapsule)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510862)

<a id="sym-1511303"></a>

## ChaosInterface::GetHalfHeight

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 114 · prototype

```
Chaos::FReal ChaosInterface::GetHalfHeight(const Chaos::FCapsule & InCapsule)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510863)

<a id="sym-1511304"></a>

## ChaosInterface::HadInitialOverlap

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 117 · function

```
bool ChaosInterface::HadInitialOverlap(const FLocationHit & Hit)
```

AST · строки 117–120

```
119 Возвращает Hit.Distance <= 0.f
```

<a id="sym-1511305"></a>

## ChaosInterface::HadInitialOverlap

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 122 · function

```
bool ChaosInterface::HadInitialOverlap(const FPTLocationHit & Hit)
```

AST · строки 122–125

```
124 Возвращает Hit.Distance <= 0.f
```

<a id="sym-1511306"></a>

## ChaosInterface::GetShape

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 127 · function

```
const Chaos::FPerShapeData * ChaosInterface::GetShape(const FActorShape & Hit)
```

AST · строки 127–130

```
129 Возвращает Hit.Shape
```

<a id="sym-1511307"></a>

## ChaosInterface::GetShape

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 132 · function

```
const Chaos::FPerShapeData * ChaosInterface::GetShape(const FPTActorShape & Hit)
```

AST · строки 132–135

```
134 Возвращает Hit.Shape
```

<a id="sym-1511308"></a>

## ChaosInterface::GetActor

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 137 · function

```
Chaos::FGeometryParticle * ChaosInterface::GetActor(const FActorShape & Hit)
```

AST · строки 137–140

```
139 Возвращает Hit.Actor
```

<a id="sym-1511309"></a>

## ChaosInterface::GetActor

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 142 · function

```
Chaos::FGeometryParticleHandle * ChaosInterface::GetActor(const FPTActorShape & Hit)
```

AST · строки 142–145

```
144 Возвращает Hit.Actor
```

<a id="sym-1511310"></a>

## ChaosInterface::GetDistance

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 147 · function

```
Chaos::FReal ChaosInterface::GetDistance(const FLocationHit & Hit)
```

AST · строки 147–150

```
149 Возвращает Hit.Distance
```

<a id="sym-1511311"></a>

## ChaosInterface::GetDistance

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 152 · function

```
Chaos::FReal ChaosInterface::GetDistance(const FPTLocationHit & Hit)
```

AST · строки 152–155

```
154 Возвращает Hit.Distance
```

<a id="sym-1511312"></a>

## ChaosInterface::GetPosition

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 157 · function

```
FVector ChaosInterface::GetPosition(const FLocationHit & Hit)
```

AST · строки 157–160

```
159 Возвращает Hit.WorldPosition
```

<a id="sym-1511313"></a>

## ChaosInterface::GetPosition

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 162 · function

```
FVector ChaosInterface::GetPosition(const FPTLocationHit & Hit)
```

AST · строки 162–165

```
164 Возвращает Hit.WorldPosition
```

<a id="sym-1511314"></a>

## ChaosInterface::GetNormal

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 167 · function

```
FVector ChaosInterface::GetNormal(const FLocationHit & Hit)
```

AST · строки 167–170

```
169 Возвращает Hit.WorldNormal
```

<a id="sym-1511315"></a>

## ChaosInterface::GetNormal

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 172 · function

```
FVector ChaosInterface::GetNormal(const FPTLocationHit & Hit)
```

AST · строки 172–175

```
174 Возвращает Hit.WorldNormal
```

<a id="sym-1511316"></a>

## ChaosInterface::GetFlags

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 177 · function

```
FHitFlags ChaosInterface::GetFlags(const FLocationHit & Hit)
```

AST · строки 177–180

```
179 Возвращает Hit.Flags
```

<a id="sym-1511317"></a>

## ChaosInterface::GetFlags

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 182 · function

```
FHitFlags ChaosInterface::GetFlags(const FPTLocationHit & Hit)
```

AST · строки 182–185

```
184 Возвращает Hit.Flags
```

<a id="sym-1511318"></a>

## ChaosInterface::SetFlags

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 188 · function

```
void ChaosInterface::SetFlags(FLocationHit & Hit,FHitFlags Flags)
```

Выполняет присваивание Hit.Flags из Flags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 188–191

```
190 Записывает в Hit.Flags значение Flags
```

<a id="sym-1511319"></a>

## ChaosInterface::SetFlags

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 193 · function

```
void ChaosInterface::SetFlags(FPTLocationHit & Hit,FHitFlags Flags)
```

Выполняет присваивание Hit.Flags из Flags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 193–196

```
195 Записывает в Hit.Flags значение Flags
```

<a id="sym-1511320"></a>

## ChaosInterface::GetInternalFaceIndex

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 198 · function

```
uint32 ChaosInterface::GetInternalFaceIndex(const FQueryHit & Hit)
```

AST · строки 198–201

```
200 Возвращает Hit.FaceIndex
```

<a id="sym-1511321"></a>

## ChaosInterface::GetInternalFaceIndex

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 203 · function

```
uint32 ChaosInterface::GetInternalFaceIndex(const FPTQueryHit & Hit)
```

AST · строки 203–206

```
205 Возвращает Hit.FaceIndex
```

<a id="sym-1511322"></a>

## ChaosInterface::SetInternalFaceIndex

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 208 · function

```
void ChaosInterface::SetInternalFaceIndex(FQueryHit & Hit,uint32 FaceIndex)
```

Выполняет присваивание Hit.FaceIndex из FaceIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 208–211

```
210 Записывает в Hit.FaceIndex значение FaceIndex
```

<a id="sym-1511323"></a>

## ChaosInterface::SetInternalFaceIndex

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 213 · function

```
void ChaosInterface::SetInternalFaceIndex(FPTQueryHit & Hit,uint32 FaceIndex)
```

Выполняет присваивание Hit.FaceIndex из FaceIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 213–216

```
215 Записывает в Hit.FaceIndex значение FaceIndex
```

<a id="sym-1511324"></a>

## ChaosInterface::GetInvalidPhysicsFaceIndex

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 219 · function

```
uint32 ChaosInterface::GetInvalidPhysicsFaceIndex()
```

AST · строки 219–222

```
221 Возвращает 0xffffffff
```

<a id="sym-1511325"></a>

## ChaosInterface::GetTriangleMeshExternalFaceIndex

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 224 · function

```
uint32 ChaosInterface::GetTriangleMeshExternalFaceIndex(const FDummyPhysType & Shape,uint32 InternalFaceIndex)
```

Возвращает результат GetInvalidPhysicsFaceIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает GetInvalidPhysicsFaceIndex()
```

<a id="sym-1511326"></a>

## ChaosInterface::GetGlobalPose

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 229 · function

```
FTransform ChaosInterface::GetGlobalPose(const FDummyPhysActor & RigidActor)
```

AST · строки 229–232

```
231 Возвращает FTransform::Identity
```

<a id="sym-1511327"></a>

## ChaosInterface::GetNumShapes

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 234 · function

```
uint32 ChaosInterface::GetNumShapes(const FDummyPhysActor & RigidActor)
```

AST · строки 234–237

```
236 Возвращает 0
```

<a id="sym-1511328"></a>

## ChaosInterface::GetShapes

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 239 · function

```
void ChaosInterface::GetShapes(const FDummyPhysActor & RigidActor,Chaos::FImplicitObject ** ShapesBuffer,uint32 NumShapes)
```

AST · строки 239–242

```
240 Пустое тело функции.
```

<a id="sym-1511329"></a>

## ChaosInterface::SetActor

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 244 · function

```
void ChaosInterface::SetActor(FDummyPhysType & Hit,FDummyPhysActor * Actor)
```

AST · строки 244–247

```
245 Пустое тело функции.
```

<a id="sym-1511330"></a>

## ChaosInterface::SetShape

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 249 · function

```
void ChaosInterface::SetShape(FDummyPhysType & Hit,Chaos::FImplicitObject * Shape)
```

AST · строки 249–252

```
250 Пустое тело функции.
```

<a id="sym-1511331"></a>

## ChaosInterface::GetBlock

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 255 · function

```
HitType * ChaosInterface::GetBlock(FSQHitBuffer<HitType> & Callback)
```

Возвращает результат Callback.GetBlock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–258

```
257 Возвращает Callback.GetBlock()
```

<a id="sym-1511332"></a>

## ChaosInterface::GetHasBlock

Source/Runtime/PhysicsCore/Public/ChaosInterfaceWrapperCore.h, строка 261 · function

```
bool ChaosInterface::GetHasBlock(const FSQHitBuffer<HitType> & Callback)
```

Возвращает результат Callback.HasBlockingHit без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–264

```
263 Возвращает Callback.HasBlockingHit()
```

<a id="sym-1511333"></a>

## Chaos::VisualDebugger::TraceHelpers::FillCVDHitDataHelper

Source/Runtime/PhysicsCore/Public/ChaosVDSQVisitorHelpers.h, строка 37 · prototype

```
void Chaos::VisualDebugger::TraceHelpers::FillCVDHitDataHelper(THitType & Hit,ECollisionQueryHitType HitType,FChaosVDQueryVisitStep & InOutVisitData)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511335)

<a id="sym-1511334"></a>

## Chaos::VisualDebugger::TraceHelpers::FillCVDQueryVisitData

Source/Runtime/PhysicsCore/Public/ChaosVDSQVisitorHelpers.h, строка 38 · function

```
void Chaos::VisualDebugger::TraceHelpers::FillCVDQueryVisitData(FChaosVDQueryVisitStep & InOutVisitData,EChaosVDSceneQueryVisitorType Type,const FTransform & ParticleTransform,int32 ParticleIndex,int32 ShapeIndex,const Chaos::FQueryFastData * CurData)
```

AST · строки 38–63

```
40 Если (!FChaosVisualDebuggerTrace::IsTracing())
42   Завершает вызов без значения
45 Записывает в InOutVisitData.Type значение Type
46 Записывает в InOutVisitData.ParticleTransform значение ParticleTransform
47 Записывает в InOutVisitData.ParticleIndex значение ParticleIndex
48 Записывает в InOutVisitData.ShapeIndex значение ShapeIndex
50 Если (CurData)
52   Записывает в InOutVisitData.QueryFastData.Dir значение CurData->Dir
53   Записывает в InOutVisitData.QueryFastData.InvDir значение CurData->InvDir
54   Записывает в InOutVisitData.QueryFastData.CurrentLength значение CurData->CurrentLength
55   Записывает в InOutVisitData.QueryFastData.InvCurrentLength значение CurData->InvCurrentLength
56   Записывает в InOutVisitData.QueryFastData.bParallel0 значение CurData->bParallel[0]
57   Записывает в InOutVisitData.QueryFastData.bParallel1 значение CurData->bParallel[1]
58   Записывает в InOutVisitData.QueryFastData.bParallel2 значение CurData->bParallel[2]
59   Вызывает InOutVisitData.QueryFastData.MarkAsValid()
62 Вызывает InOutVisitData.MarkAsValid()
```

<a id="sym-1511335"></a>

## Chaos::VisualDebugger::TraceHelpers::FillCVDHitDataHelper

Source/Runtime/PhysicsCore/Public/ChaosVDSQVisitorHelpers.h, строка 66 · function

```
void Chaos::VisualDebugger::TraceHelpers::FillCVDHitDataHelper(THitType & Hit,ECollisionQueryHitType HitType,FChaosVDQueryVisitStep & InOutVisitData)
```

AST · строки 66–90

```
68 Если (!FChaosVisualDebuggerTrace::IsTracing())
70   Завершает вызов без значения
73 Если (std::is_base_of_v<ChaosInterface::FLocationHit, THitType> || std::is_base_of_v<ChaosInterface::FPTLocationHit, THitType>)
75   Записывает в InOutVisitData.HitData.Distance значение Hit.Distance
76   Записывает в InOutVisitData.HitData.WorldPosition значение Hit.WorldPosition
77   Записывает в InOutVisitData.HitData.WorldNormal значение Hit.WorldNormal
78   Записывает в InOutVisitData.HitData.Flags значение static_cast<uint16>(Hit.Flags.HitFlags)
79   Записывает в InOutVisitData.HitData.FaceIdx значение Hit.FaceIndex
82 Если (std::is_base_of_v<ChaosInterface::FQueryHit, THitType> || std::is_base_of_v<ChaosInterface::FPTQueryHit, THitType>)
84   Записывает в InOutVisitData.HitData.FaceNormal значение Hit.FaceNormal
87 Записывает в InOutVisitData.HitType значение static_cast<EChaosVDCollisionQueryHitType>(HitType)
89 Вызывает InOutVisitData.HitData.MarkAsValid()
```

<a id="sym-1511336"></a>

## ICollisionQueryFilterCallback::~ICollisionQueryFilterCallback

Source/Runtime/PhysicsCore/Public/CollisionQueryFilterCallbackCore.h, строка 29 · prototype

```
ICollisionQueryFilterCallback::~ICollisionQueryFilterCallback()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1511337"></a>

## ICollisionQueryFilterCallback::PreFilter

Source/Runtime/PhysicsCore/Public/CollisionQueryFilterCallbackCore.h, строка 31 · prototype

```
ECollisionQueryHitType ICollisionQueryFilterCallback::PreFilter(const FQueryFilterData & FilterData,const Chaos::FPerShapeData & Shape,const Chaos::FGeometryParticle & Actor)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511338"></a>

## ICollisionQueryFilterCallback::PreFilter

Source/Runtime/PhysicsCore/Public/CollisionQueryFilterCallbackCore.h, строка 32 · prototype

```
ECollisionQueryHitType ICollisionQueryFilterCallback::PreFilter(const FQueryFilterData & FilterData,const Chaos::FPerShapeData & Shape,const Chaos::FGeometryParticleHandle & Actor)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511339"></a>

## ICollisionQueryFilterCallback::PostFilter

Source/Runtime/PhysicsCore/Public/CollisionQueryFilterCallbackCore.h, строка 34 · prototype

```
ECollisionQueryHitType ICollisionQueryFilterCallback::PostFilter(const FQueryFilterData & FilterData,const ChaosInterface::FQueryHit & Hit)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511340"></a>

## ICollisionQueryFilterCallback::PostFilter

Source/Runtime/PhysicsCore/Public/CollisionQueryFilterCallbackCore.h, строка 35 · prototype

```
ECollisionQueryHitType ICollisionQueryFilterCallback::PostFilter(const FQueryFilterData & FilterData,const ChaosInterface::FPTQueryHit & Hit)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511341"></a>

## FBlockAllCollisionQueryFilterCallback::~FBlockAllCollisionQueryFilterCallback

Source/Runtime/PhysicsCore/Public/CollisionQueryFilterCallbackCore.h, строка 41 · prototype

```
FBlockAllCollisionQueryFilterCallback::~FBlockAllCollisionQueryFilterCallback()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1511342"></a>

## FBlockAllCollisionQueryFilterCallback::PreFilter

Source/Runtime/PhysicsCore/Public/CollisionQueryFilterCallbackCore.h, строка 43 · function

```
ECollisionQueryHitType FBlockAllCollisionQueryFilterCallback::PreFilter(const FQueryFilterData & FilterData,const Chaos::FPerShapeData & Shape,const Chaos::FGeometryParticle & Actor)
```

AST · строки 43–43

```
43 Возвращает ECollisionQueryHitType::Block
```

<a id="sym-1511343"></a>

## FBlockAllCollisionQueryFilterCallback::PreFilter

Source/Runtime/PhysicsCore/Public/CollisionQueryFilterCallbackCore.h, строка 44 · function

```
ECollisionQueryHitType FBlockAllCollisionQueryFilterCallback::PreFilter(const FQueryFilterData & FilterData,const Chaos::FPerShapeData & Shape,const Chaos::FGeometryParticleHandle & Actor)
```

AST · строки 44–44

```
44 Возвращает ECollisionQueryHitType::Block
```

<a id="sym-1511344"></a>

## FBlockAllCollisionQueryFilterCallback::PostFilter

Source/Runtime/PhysicsCore/Public/CollisionQueryFilterCallbackCore.h, строка 46 · function

```
ECollisionQueryHitType FBlockAllCollisionQueryFilterCallback::PostFilter(const FQueryFilterData & FilterData,const ChaosInterface::FQueryHit & Hit)
```

AST · строки 46–46

```
46 Возвращает ECollisionQueryHitType::Block
```

<a id="sym-1511345"></a>

## FBlockAllCollisionQueryFilterCallback::PostFilter

Source/Runtime/PhysicsCore/Public/CollisionQueryFilterCallbackCore.h, строка 47 · function

```
ECollisionQueryHitType FBlockAllCollisionQueryFilterCallback::PostFilter(const FQueryFilterData & FilterData,const ChaosInterface::FPTQueryHit & Hit)
```

AST · строки 47–47

```
47 Возвращает ECollisionQueryHitType::Block
```

<a id="sym-1511346"></a>

## FOverlapAllCollisionQueryFilterCallback::~FOverlapAllCollisionQueryFilterCallback

Source/Runtime/PhysicsCore/Public/CollisionQueryFilterCallbackCore.h, строка 53 · prototype

```
FOverlapAllCollisionQueryFilterCallback::~FOverlapAllCollisionQueryFilterCallback()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1511347"></a>

## FOverlapAllCollisionQueryFilterCallback::PreFilter

Source/Runtime/PhysicsCore/Public/CollisionQueryFilterCallbackCore.h, строка 55 · function

```
ECollisionQueryHitType FOverlapAllCollisionQueryFilterCallback::PreFilter(const FQueryFilterData & FilterData,const Chaos::FPerShapeData & Shape,const Chaos::FGeometryParticle & Actor)
```

AST · строки 55–55

```
55 Возвращает ECollisionQueryHitType::Touch
```

<a id="sym-1511348"></a>

## FOverlapAllCollisionQueryFilterCallback::PreFilter

Source/Runtime/PhysicsCore/Public/CollisionQueryFilterCallbackCore.h, строка 56 · function

```
ECollisionQueryHitType FOverlapAllCollisionQueryFilterCallback::PreFilter(const FQueryFilterData & FilterData,const Chaos::FPerShapeData & Shape,const Chaos::FGeometryParticleHandle & Actor)
```

AST · строки 56–56

```
56 Возвращает ECollisionQueryHitType::Touch
```

<a id="sym-1511349"></a>

## FOverlapAllCollisionQueryFilterCallback::PostFilter

Source/Runtime/PhysicsCore/Public/CollisionQueryFilterCallbackCore.h, строка 58 · function

```
ECollisionQueryHitType FOverlapAllCollisionQueryFilterCallback::PostFilter(const FQueryFilterData & FilterData,const ChaosInterface::FQueryHit & Hit)
```

AST · строки 58–58

```
58 Возвращает ECollisionQueryHitType::Touch
```

<a id="sym-1511350"></a>

## FOverlapAllCollisionQueryFilterCallback::PostFilter

Source/Runtime/PhysicsCore/Public/CollisionQueryFilterCallbackCore.h, строка 59 · function

```
ECollisionQueryHitType FOverlapAllCollisionQueryFilterCallback::PostFilter(const FQueryFilterData & FilterData,const ChaosInterface::FPTQueryHit & Hit)
```

AST · строки 59–59

```
59 Возвращает ECollisionQueryHitType::Touch
```

<a id="sym-1511351"></a>

## ICollisionQueryFilterCallbackBase::~ICollisionQueryFilterCallbackBase

Source/Runtime/PhysicsCore/Public/CollisionQueryFilterCallbackCore.h, строка 67 · prototype

```
ICollisionQueryFilterCallbackBase::~ICollisionQueryFilterCallbackBase()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1511352"></a>

## ICollisionQueryFilterCallbackBase::PostFilter

Source/Runtime/PhysicsCore/Public/CollisionQueryFilterCallbackCore.h, строка 68 · prototype

```
ECollisionQueryHitType ICollisionQueryFilterCallbackBase::PostFilter(const FCollisionFilterData & FilterData,const ChaosInterface::FQueryHit & Hit)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511353"></a>

## ICollisionQueryFilterCallbackBase::PreFilter

Source/Runtime/PhysicsCore/Public/CollisionQueryFilterCallbackCore.h, строка 69 · prototype

```
ECollisionQueryHitType ICollisionQueryFilterCallbackBase::PreFilter(const FCollisionFilterData & FilterData,const Chaos::FPerShapeData & Shape,const Chaos::FGeometryParticle & Actor)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511354"></a>

## ICollisionQueryFilterCallbackBase::PostFilter

Source/Runtime/PhysicsCore/Public/CollisionQueryFilterCallbackCore.h, строка 71 · prototype

```
ECollisionQueryHitType ICollisionQueryFilterCallbackBase::PostFilter(const FCollisionFilterData & FilterData,const ChaosInterface::FPTQueryHit & Hit)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511355"></a>

## ICollisionQueryFilterCallbackBase::PreFilter

Source/Runtime/PhysicsCore/Public/CollisionQueryFilterCallbackCore.h, строка 72 · prototype

```
ECollisionQueryHitType ICollisionQueryFilterCallbackBase::PreFilter(const FCollisionFilterData & FilterData,const Chaos::FPerShapeData & Shape,const Chaos::FGeometryParticleHandle & Actor)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511356"></a>

## ICollisionQueryFilterCallbackBase::GetLegacyFilterData

Source/Runtime/PhysicsCore/Public/CollisionQueryFilterCallbackCore.h, строка 75 · function

```
FCollisionFilterData ICollisionQueryFilterCallbackBase::GetLegacyFilterData(const FQueryFilterData & FilterData)
```

Возвращает результат Chaos::Filter::FQueryFilterBuilder::GetLegacyQueryFilter с аргументами FilterData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает Chaos::Filter::FQueryFilterBuilder::GetLegacyQueryFilter(FilterData)
```

<a id="sym-1511357"></a>

## ICollisionQueryFilterCallbackBase::PostFilter

Source/Runtime/PhysicsCore/Public/CollisionQueryFilterCallbackCore.h, строка 80 · function

```
ECollisionQueryHitType ICollisionQueryFilterCallbackBase::PostFilter(const FQueryFilterData & FilterData,const ChaosInterface::FQueryHit & Hit)
```

AST · строки 80–83

```
82 Возвращает PostFilter(GetLegacyFilterData(FilterData), Hit)
```

<a id="sym-1511358"></a>

## ICollisionQueryFilterCallbackBase::PreFilter

Source/Runtime/PhysicsCore/Public/CollisionQueryFilterCallbackCore.h, строка 85 · function

```
ECollisionQueryHitType ICollisionQueryFilterCallbackBase::PreFilter(const FQueryFilterData & FilterData,const Chaos::FPerShapeData & Shape,const Chaos::FGeometryParticle & Actor)
```

AST · строки 85–88

```
87 Возвращает PreFilter(GetLegacyFilterData(FilterData), Shape, Actor)
```

<a id="sym-1511359"></a>

## ICollisionQueryFilterCallbackBase::PostFilter

Source/Runtime/PhysicsCore/Public/CollisionQueryFilterCallbackCore.h, строка 90 · function

```
ECollisionQueryHitType ICollisionQueryFilterCallbackBase::PostFilter(const FQueryFilterData & FilterData,const ChaosInterface::FPTQueryHit & Hit)
```

AST · строки 90–93

```
92 Возвращает PostFilter(GetLegacyFilterData(FilterData), Hit)
```

<a id="sym-1511360"></a>

## ICollisionQueryFilterCallbackBase::PreFilter

Source/Runtime/PhysicsCore/Public/CollisionQueryFilterCallbackCore.h, строка 95 · function

```
ECollisionQueryHitType ICollisionQueryFilterCallbackBase::PreFilter(const FQueryFilterData & FilterData,const Chaos::FPerShapeData & Shape,const Chaos::FGeometryParticleHandle & Actor)
```

AST · строки 95–98

```
97 Возвращает PreFilter(GetLegacyFilterData(FilterData), Shape, Actor)
```

<a id="sym-1511361"></a>

## FBlockAllQueryCallback::~FBlockAllQueryCallback

Source/Runtime/PhysicsCore/Public/CollisionQueryFilterCallbackCore.h, строка 104 · prototype

```
FBlockAllQueryCallback::~FBlockAllQueryCallback()
```

Явное объявление · строки 104–104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1511362"></a>

## FBlockAllQueryCallback::PostFilter

Source/Runtime/PhysicsCore/Public/CollisionQueryFilterCallbackCore.h, строка 105 · function

```
ECollisionQueryHitType FBlockAllQueryCallback::PostFilter(const FCollisionFilterData & FilterData,const ChaosInterface::FQueryHit & Hit)
```

AST · строки 105–105

```
105 Возвращает ECollisionQueryHitType::Block
```

<a id="sym-1511363"></a>

## FBlockAllQueryCallback::PreFilter

Source/Runtime/PhysicsCore/Public/CollisionQueryFilterCallbackCore.h, строка 106 · function

```
ECollisionQueryHitType FBlockAllQueryCallback::PreFilter(const FCollisionFilterData & FilterData,const Chaos::FPerShapeData & Shape,const Chaos::FGeometryParticle & Actor)
```

AST · строки 106–106

```
106 Возвращает ECollisionQueryHitType::Block
```

<a id="sym-1511364"></a>

## FBlockAllQueryCallback::PostFilter

Source/Runtime/PhysicsCore/Public/CollisionQueryFilterCallbackCore.h, строка 108 · function

```
ECollisionQueryHitType FBlockAllQueryCallback::PostFilter(const FCollisionFilterData & FilterData,const ChaosInterface::FPTQueryHit & Hit)
```

AST · строки 108–108

```
108 Возвращает ECollisionQueryHitType::Block
```

<a id="sym-1511365"></a>

## FBlockAllQueryCallback::PreFilter

Source/Runtime/PhysicsCore/Public/CollisionQueryFilterCallbackCore.h, строка 109 · function

```
ECollisionQueryHitType FBlockAllQueryCallback::PreFilter(const FCollisionFilterData & FilterData,const Chaos::FPerShapeData & Shape,const Chaos::FGeometryParticleHandle & Actor)
```

AST · строки 109–109

```
109 Возвращает ECollisionQueryHitType::Block
```

<a id="sym-1511366"></a>

## FOverlapAllQueryCallback::~FOverlapAllQueryCallback

Source/Runtime/PhysicsCore/Public/CollisionQueryFilterCallbackCore.h, строка 115 · prototype

```
FOverlapAllQueryCallback::~FOverlapAllQueryCallback()
```

Явное объявление · строки 115–115

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1511367"></a>

## FOverlapAllQueryCallback::PostFilter

Source/Runtime/PhysicsCore/Public/CollisionQueryFilterCallbackCore.h, строка 116 · function

```
ECollisionQueryHitType FOverlapAllQueryCallback::PostFilter(const FCollisionFilterData & FilterData,const ChaosInterface::FQueryHit & Hit)
```

AST · строки 116–116

```
116 Возвращает ECollisionQueryHitType::Touch
```

<a id="sym-1511368"></a>

## FOverlapAllQueryCallback::PreFilter

Source/Runtime/PhysicsCore/Public/CollisionQueryFilterCallbackCore.h, строка 117 · function

```
ECollisionQueryHitType FOverlapAllQueryCallback::PreFilter(const FCollisionFilterData & FilterData,const Chaos::FPerShapeData & Shape,const Chaos::FGeometryParticle & Actor)
```

AST · строки 117–117

```
117 Возвращает ECollisionQueryHitType::Touch
```

<a id="sym-1511369"></a>

## FOverlapAllQueryCallback::PostFilter

Source/Runtime/PhysicsCore/Public/CollisionQueryFilterCallbackCore.h, строка 119 · function

```
ECollisionQueryHitType FOverlapAllQueryCallback::PostFilter(const FCollisionFilterData & FilterData,const ChaosInterface::FPTQueryHit & Hit)
```

AST · строки 119–119

```
119 Возвращает ECollisionQueryHitType::Touch
```

<a id="sym-1511370"></a>

## FOverlapAllQueryCallback::PreFilter

Source/Runtime/PhysicsCore/Public/CollisionQueryFilterCallbackCore.h, строка 120 · function

```
ECollisionQueryHitType FOverlapAllQueryCallback::PreFilter(const FCollisionFilterData & FilterData,const Chaos::FPerShapeData & Shape,const Chaos::FGeometryParticleHandle & Actor)
```

AST · строки 120–120

```
120 Возвращает ECollisionQueryHitType::Touch
```

<a id="sym-1511371"></a>

## FCollisionShape::MinBoxExtent

Source/Runtime/PhysicsCore/Public/CollisionShape.h, строка 24 · function

```
float FCollisionShape::MinBoxExtent()
```

AST · строки 24–24

```
24 Возвращает UE_KINDA_SMALL_NUMBER
```

<a id="sym-1511372"></a>

## FCollisionShape::MinSphereRadius

Source/Runtime/PhysicsCore/Public/CollisionShape.h, строка 25 · function

```
float FCollisionShape::MinSphereRadius()
```

AST · строки 25–25

```
25 Возвращает UE_KINDA_SMALL_NUMBER
```

<a id="sym-1511373"></a>

## FCollisionShape::MinCapsuleRadius

Source/Runtime/PhysicsCore/Public/CollisionShape.h, строка 26 · function

```
float FCollisionShape::MinCapsuleRadius()
```

AST · строки 26–26

```
26 Возвращает UE_KINDA_SMALL_NUMBER
```

<a id="sym-1511374"></a>

## FCollisionShape::MinCapsuleAxisHalfHeight

Source/Runtime/PhysicsCore/Public/CollisionShape.h, строка 27 · function

```
float FCollisionShape::MinCapsuleAxisHalfHeight()
```

AST · строки 27–27

```
27 Возвращает UE_KINDA_SMALL_NUMBER
```

<a id="sym-1511375"></a>

## FCollisionShape::FCollisionShape

Source/Runtime/PhysicsCore/Public/CollisionShape.h, строка 51 · function

```
FCollisionShape::FCollisionShape()
```

Выполняет присваивание ShapeType из ECollisionShape::Line. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–54

```
53 Записывает в ShapeType значение ECollisionShape::Line
```

<a id="sym-1511376"></a>

## FCollisionShape::IsLine

Source/Runtime/PhysicsCore/Public/CollisionShape.h, строка 57 · function

```
bool FCollisionShape::IsLine() const
```

Результат определяет оператор == для левого операнда ShapeType и правого операнда ECollisionShape::Line.

AST · строки 57–60

```
59 Возвращает ShapeType == ECollisionShape::Line
```

<a id="sym-1511377"></a>

## FCollisionShape::IsBox

Source/Runtime/PhysicsCore/Public/CollisionShape.h, строка 63 · function

```
bool FCollisionShape::IsBox() const
```

Результат определяет оператор == для левого операнда ShapeType и правого операнда ECollisionShape::Box.

AST · строки 63–66

```
65 Возвращает ShapeType == ECollisionShape::Box
```

<a id="sym-1511378"></a>

## FCollisionShape::IsSphere

Source/Runtime/PhysicsCore/Public/CollisionShape.h, строка 69 · function

```
bool FCollisionShape::IsSphere() const
```

Результат определяет оператор == для левого операнда ShapeType и правого операнда ECollisionShape::Sphere.

AST · строки 69–72

```
71 Возвращает ShapeType == ECollisionShape::Sphere
```

<a id="sym-1511379"></a>

## FCollisionShape::IsCapsule

Source/Runtime/PhysicsCore/Public/CollisionShape.h, строка 75 · function

```
bool FCollisionShape::IsCapsule() const
```

Результат определяет оператор == для левого операнда ShapeType и правого операнда ECollisionShape::Capsule.

AST · строки 75–78

```
77 Возвращает ShapeType == ECollisionShape::Capsule
```

<a id="sym-1511380"></a>

## FCollisionShape::SetBox

Source/Runtime/PhysicsCore/Public/CollisionShape.h, строка 81 · function

```
void FCollisionShape::SetBox(const FVector3f & HalfExtent)
```

AST · строки 81–87

```
83 Записывает в ShapeType значение ECollisionShape::Box
84 Записывает в Box.HalfExtentX значение HalfExtent.X
85 Записывает в Box.HalfExtentY значение HalfExtent.Y
86 Записывает в Box.HalfExtentZ значение HalfExtent.Z
```

<a id="sym-1511381"></a>

## FCollisionShape::SetSphere

Source/Runtime/PhysicsCore/Public/CollisionShape.h, строка 90 · function

```
void FCollisionShape::SetSphere(const float Radius)
```

AST · строки 90–94

```
92 Записывает в ShapeType значение ECollisionShape::Sphere
93 Записывает в Sphere.Radius значение Radius
```

<a id="sym-1511382"></a>

## FCollisionShape::SetCapsule

Source/Runtime/PhysicsCore/Public/CollisionShape.h, строка 97 · function

```
void FCollisionShape::SetCapsule(const float Radius,const float HalfHeight)
```

AST · строки 97–102

```
99 Записывает в ShapeType значение ECollisionShape::Capsule
100 Записывает в Capsule.Radius значение Radius
101 Записывает в Capsule.HalfHeight значение HalfHeight
```

<a id="sym-1511383"></a>

## FCollisionShape::SetCapsule

Source/Runtime/PhysicsCore/Public/CollisionShape.h, строка 105 · function

```
void FCollisionShape::SetCapsule(const FVector3f & Extent)
```

AST · строки 105–110

```
107 Записывает в ShapeType значение ECollisionShape::Capsule
108 Записывает в Capsule.Radius значение FMath::Max(Extent.X, Extent.Y)
109 Записывает в Capsule.HalfHeight значение Extent.Z
```

<a id="sym-1511384"></a>

## FCollisionShape::SetShape

Source/Runtime/PhysicsCore/Public/CollisionShape.h, строка 113 · function

```
void FCollisionShape::SetShape(const ECollisionShape::Type InShapeType,const FVector & Extent)
```

AST · строки 113–136

```
115 Выбор ветви — switch (InShapeType)
117   Ветка ECollisionShape::Box
119     Вызывает SetBox(FVector3f(Extent))
121     Выходит из ближайшего цикла или switch — break;
122   Ветка ECollisionShape::Sphere
124     Вызывает SetSphere(static_cast<float>(Extent[0]))
126     Выходит из ближайшего цикла или switch — break;
127   Ветка ECollisionShape::Capsule
129     Вызывает SetCapsule(FVector3f(Extent))
131     Выходит из ближайшего цикла или switch — break;
132   Ветка ECollisionShape::Line
133   Ветка default
134     Записывает в ShapeType значение InShapeType
```

<a id="sym-1511385"></a>

## FCollisionShape::IsNearlyZero

Source/Runtime/PhysicsCore/Public/CollisionShape.h, строка 139 · function

```
bool FCollisionShape::IsNearlyZero() const
```

AST · строки 139–159

```
141 Выбор ветви — switch (ShapeType)
143   Ветка ECollisionShape::Box
145     Возвращает (Box.HalfExtentX <= FCollisionShape::MinBoxExtent() && Box.HalfExtentY <= FCollisionShape::MinBoxExtent() && Box.HalfExtentZ <= FCollisionShape::MinBoxExtent())
147   Ветка ECollisionShape::Sphere
149     Возвращает (Sphere.Radius <= FCollisionShape::MinSphereRadius())
151   Ветка ECollisionShape::Capsule
154     Возвращает (Capsule.Radius <= FCollisionShape::MinCapsuleRadius())
158 Возвращает true
```

<a id="sym-1511386"></a>

## FCollisionShape::GetExtent

Source/Runtime/PhysicsCore/Public/CollisionShape.h, строка 162 · function

```
FVector FCollisionShape::GetExtent() const
```

AST · строки 162–182

```
164 Выбор ветви — switch (ShapeType)
166   Ветка ECollisionShape::Box
168     Возвращает FVector(Box.HalfExtentX, Box.HalfExtentY, Box.HalfExtentZ)
170   Ветка ECollisionShape::Sphere
172     Возвращает FVector(Sphere.Radius, Sphere.Radius, Sphere.Radius)
174   Ветка ECollisionShape::Capsule
177     Возвращает FVector(Capsule.Radius, Capsule.Radius, Capsule.HalfHeight)
181 Возвращает FVector::ZeroVector
```

<a id="sym-1511387"></a>

## FCollisionShape::GetCapsuleAxisHalfLength

Source/Runtime/PhysicsCore/Public/CollisionShape.h, строка 185 · function

```
float FCollisionShape::GetCapsuleAxisHalfLength() const
```

AST · строки 185–189

```
187 Вызывает ensure(ShapeType == ECollisionShape::Capsule)
188 Возвращает FMath::Max<float>(Capsule.HalfHeight - Capsule.Radius, FCollisionShape::FCollisionShape::MinCapsuleAxisHalfHeight())
```

<a id="sym-1511388"></a>

## FCollisionShape::GetBox

Source/Runtime/PhysicsCore/Public/CollisionShape.h, строка 192 · function

```
FVector FCollisionShape::GetBox() const
```

Возвращает результат FVector с аргументами Box.HalfExtentX, Box.HalfExtentY, Box.HalfExtentZ. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–195

```
194 Возвращает FVector(Box.HalfExtentX, Box.HalfExtentY, Box.HalfExtentZ)
```

<a id="sym-1511389"></a>

## FCollisionShape::GetSphereRadius

Source/Runtime/PhysicsCore/Public/CollisionShape.h, строка 198 · function

```
const float FCollisionShape::GetSphereRadius() const
```

AST · строки 198–201

```
200 Возвращает Sphere.Radius
```

<a id="sym-1511390"></a>

## FCollisionShape::GetCapsuleRadius

Source/Runtime/PhysicsCore/Public/CollisionShape.h, строка 204 · function

```
const float FCollisionShape::GetCapsuleRadius() const
```

AST · строки 204–207

```
206 Возвращает Capsule.Radius
```

<a id="sym-1511391"></a>

## FCollisionShape::GetCapsuleHalfHeight

Source/Runtime/PhysicsCore/Public/CollisionShape.h, строка 210 · function

```
const float FCollisionShape::GetCapsuleHalfHeight() const
```

AST · строки 210–213

```
212 Возвращает Capsule.HalfHeight
```

<a id="sym-1511392"></a>

## FCollisionShape::Inflate

Source/Runtime/PhysicsCore/Public/CollisionShape.h, строка 215 · function

```
FCollisionShape FCollisionShape::Inflate(const float Inflation) const
```

AST · строки 215–254

```
217 Объявляет — FCollisionShape InflatedShape;
219 Если (Inflation == 0.f)
221   Записывает в InflatedShape значение *this
223 Иначе
226   Выбор ветви — switch (ShapeType)
228     Ветка ECollisionShape::Box
230       Объявляет — const FVector3f InflatedExtent = FVector3f(Box.HalfExtentX + Inflation, Box.HalfExtentY + Inflation, Box.HalfExtentZ + Inflation).ComponentMax(FVector3f::ZeroVector);
231       Вызывает InflatedShape.SetBox(InflatedExtent)
233       Выходит из ближайшего цикла или switch — break;
234     Ветка ECollisionShape::Sphere
236       Вызывает InflatedShape.SetSphere(FMath::Max(Sphere.Radius + Inflation, 0))
238       Выходит из ближайшего цикла или switch — break;
239     Ветка ECollisionShape::Capsule
241       Вызывает InflatedShape.SetCapsule(FMath::Max(Capsule.Radius + Inflation, 0), FMath::Max(Capsule.HalfHeight + Inflation, 0))
243       Выходит из ближайшего цикла или switch — break;
244     Ветка ECollisionShape::Line
245     Ветка default
248       Записывает в InflatedShape значение *this
253 Возвращает InflatedShape
```

<a id="sym-1511393"></a>

## FCollisionShape::ToString

Source/Runtime/PhysicsCore/Public/CollisionShape.h, строка 256 · function

```
FString FCollisionShape::ToString() const
```

AST · строки 256–278

```
258 Выбор ветви — switch (ShapeType)
260   Ветка ECollisionShape::Box
262     Возвращает FString::Printf(TEXT("Box=(X=%3.3f Y=%3.3f Z=%3.3f)"), Box.HalfExtentX, Box.HalfExtentY, Box.HalfExtentZ)
264   Ветка ECollisionShape::Sphere
266     Возвращает FString::Printf(TEXT("Sphere=(Radius=%3.3f)"), Sphere.Radius)
268   Ветка ECollisionShape::Capsule
270     Возвращает FString::Printf(TEXT("Capsule=(Radius=%3.3f HalfHeight=%3.3f)"), Capsule.Radius, Capsule.HalfHeight)
272   Ветка ECollisionShape::Line
273   Ветка default
275     Возвращает TEXT("Line")
```

<a id="sym-1511394"></a>

## FCollisionShape::MakeBox

Source/Runtime/PhysicsCore/Public/CollisionShape.h, строка 284 · function

```
FCollisionShape FCollisionShape::MakeBox(const FVector & BoxHalfExtent)
```

AST · строки 284–289

```
286 Объявляет — FCollisionShape BoxShape;
287 Вызывает BoxShape.SetBox(FVector3f(BoxHalfExtent))
288 Возвращает BoxShape
```

<a id="sym-1511395"></a>

## FCollisionShape::MakeBox

Source/Runtime/PhysicsCore/Public/CollisionShape.h, строка 292 · function

```
FCollisionShape FCollisionShape::MakeBox(const FVector3f & BoxHalfExtent)
```

AST · строки 292–297

```
294 Объявляет — FCollisionShape BoxShape;
295 Вызывает BoxShape.SetBox(BoxHalfExtent)
296 Возвращает BoxShape
```

<a id="sym-1511396"></a>

## FCollisionShape::MakeSphere

Source/Runtime/PhysicsCore/Public/CollisionShape.h, строка 300 · function

```
FCollisionShape FCollisionShape::MakeSphere(const float SphereRadius)
```

AST · строки 300–305

```
302 Объявляет — FCollisionShape SphereShape;
303 Вызывает SphereShape.SetSphere(SphereRadius)
304 Возвращает SphereShape
```

<a id="sym-1511397"></a>

## FCollisionShape::MakeCapsule

Source/Runtime/PhysicsCore/Public/CollisionShape.h, строка 308 · function

```
FCollisionShape FCollisionShape::MakeCapsule(const float CapsuleRadius,const float CapsuleHalfHeight)
```

AST · строки 308–313

```
310 Объявляет — FCollisionShape CapsuleShape;
311 Вызывает CapsuleShape.SetCapsule(CapsuleRadius, CapsuleHalfHeight)
312 Возвращает CapsuleShape
```

<a id="sym-1511398"></a>

## FCollisionShape::MakeCapsule

Source/Runtime/PhysicsCore/Public/CollisionShape.h, строка 316 · function

```
FCollisionShape FCollisionShape::MakeCapsule(const FVector & Extent)
```

AST · строки 316–321

```
318 Объявляет — FCollisionShape CapsuleShape;
319 Вызывает CapsuleShape.SetCapsule(FVector3f(Extent))
320 Возвращает CapsuleShape
```

<a id="sym-1511399"></a>

## FTriIndices::FTriIndices

Source/Runtime/PhysicsCore/Public/Interface_CollisionDataProviderCore.h, строка 14 · function

```
FTriIndices::FTriIndices()
```

AST · строки 14–19

```
15 Инициализирует — : v0(0) , v1(0) , v2(0)
18 Пустое тело функции.
```

<a id="sym-1511400"></a>

## operator <<

Source/Runtime/PhysicsCore/Public/Interface_CollisionDataProviderCore.h, строка 23 · prototype

```
void operator <<(class FArchive & Ar,FTriIndices & TriIndices)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510933)

<a id="sym-1511401"></a>

## FTriMeshCollisionData::FTriMeshCollisionData

Source/Runtime/PhysicsCore/Public/Interface_CollisionDataProviderCore.h, строка 56 · function

```
FTriMeshCollisionData::FTriMeshCollisionData()
```

AST · строки 56–63

```
57 Инициализирует — : bFlipNormals(false) , bDeformableMesh(false) , bFastCook(false) , bDisableActiveEdgePrecompute(false) , bReducedMemoryRepresentation(false)
62 Пустое тело функции.
```

<a id="sym-1511402"></a>

## operator <<

Source/Runtime/PhysicsCore/Public/Interface_CollisionDataProviderCore.h, строка 67 · prototype

```
void operator <<(class FArchive & Ar,FTriMeshCollisionData & TriMeshCollisionData)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510934)

<a id="sym-1511403"></a>

## FPhysTestSerializer::FPhysTestSerializer

Source/Runtime/PhysicsCore/Public/PhysTestSerializer.h, строка 39 · prototype

```
FPhysTestSerializer::FPhysTestSerializer()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510906)

<a id="sym-1511404"></a>

## FPhysTestSerializer::FPhysTestSerializer

Source/Runtime/PhysicsCore/Public/PhysTestSerializer.h, строка 40 · prototype

```
FPhysTestSerializer::FPhysTestSerializer(const FPhysTestSerializer & Other)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1511405"></a>

## FPhysTestSerializer::FPhysTestSerializer

Source/Runtime/PhysicsCore/Public/PhysTestSerializer.h, строка 41 · prototype

```
FPhysTestSerializer::FPhysTestSerializer(FPhysTestSerializer && Other)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1511406"></a>

## FPhysTestSerializer::operator =

Source/Runtime/PhysicsCore/Public/PhysTestSerializer.h, строка 42 · prototype

```
FPhysTestSerializer & FPhysTestSerializer::operator =(const FPhysTestSerializer &)
```

Явное объявление · строки 42–42

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1511407"></a>

## FPhysTestSerializer::operator =

Source/Runtime/PhysicsCore/Public/PhysTestSerializer.h, строка 43 · prototype

```
FPhysTestSerializer & FPhysTestSerializer::operator =(FPhysTestSerializer &&)
```

Явное объявление · строки 43–43

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1511408"></a>

## FPhysTestSerializer::Serialize

Source/Runtime/PhysicsCore/Public/PhysTestSerializer.h, строка 46 · prototype

```
void FPhysTestSerializer::Serialize(Chaos::FChaosArchive & Ar)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510909)

<a id="sym-1511409"></a>

## FPhysTestSerializer::Serialize

Source/Runtime/PhysicsCore/Public/PhysTestSerializer.h, строка 47 · prototype

```
void FPhysTestSerializer::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510908)

<a id="sym-1511410"></a>

## FPhysTestSerializer::Serialize

Source/Runtime/PhysicsCore/Public/PhysTestSerializer.h, строка 48 · prototype

```
void FPhysTestSerializer::Serialize(const TCHAR * FilePrefix)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510907)

<a id="sym-1511411"></a>

## FPhysTestSerializer::SetPhysicsData

Source/Runtime/PhysicsCore/Public/PhysTestSerializer.h, строка 51 · prototype

```
void FPhysTestSerializer::SetPhysicsData(Chaos::FPBDRigidsEvolution & ChaosEvolution)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510910)

Комментарий исходника

```
Set the data from an external source. This will obliterate any existing data. Make sure you are not holding on to old internal data as it will go away
```

<a id="sym-1511412"></a>

## FPhysTestSerializer::GetChaosContext

Source/Runtime/PhysicsCore/Public/PhysTestSerializer.h, строка 53 · function

```
const Chaos::FChaosArchiveContext * FPhysTestSerializer::GetChaosContext() const
```

AST · строки 53–56

```
55 Возвращает &ChaosContext.Get()
```

<a id="sym-1511413"></a>

## FPhysTestSerializer::CaptureSQ

Source/Runtime/PhysicsCore/Public/PhysTestSerializer.h, строка 61 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FSQCapture & FPhysTestSerializer::CaptureSQ()
```

Границы Ctags · строки 61–66

```
63 Вызывает ensure(!SQCapture)
64 Записывает в SQCapture значение TUniquePtr<FSQCapture>(new FSQCapture(*this))
65 Возвращает *SQCapture
```

<a id="sym-1511414"></a>

## FPhysTestSerializer::GetSQCapture

Source/Runtime/PhysicsCore/Public/PhysTestSerializer.h, строка 69 · function

```
const FSQCapture * FPhysTestSerializer::GetSQCapture()
```

AST · строки 69–80

```
71 Если (SQCapture)
74   Вызывает GetChaosData()
75   Ветка препроцессора — #if 0
76     Вызывает SQCapture->CreateChaosDataFromPhysX()
79 Возвращает SQCapture.Get()
```

<a id="sym-1511415"></a>

## FPhysTestSerializer::GetChaosData

Source/Runtime/PhysicsCore/Public/PhysTestSerializer.h, строка 84 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS Chaos::FPBDRigidsEvolution * FPhysTestSerializer::GetChaosData()
```

AST · строки 84–95

```
86 Ветка препроцессора — #if 0
87   Если (!bChaosDataReady)
89     Вызывает ensure(!bDiskDataIsChaos)
91     Вызывает CreateChaosData()
94 Возвращает ChaosEvolution.Get()
```

<a id="sym-1511416"></a>

## FPhysTestSerializer::FArchiveWithExternalContext::FArchiveWithExternalContext

Source/Runtime/PhysicsCore/Public/PhysTestSerializer.h, строка 108 · function

```
FPhysTestSerializer::FArchiveWithExternalContext::FArchiveWithExternalContext(FArchive & ArIn)
```

AST · строки 108–111

```
109 Инициализирует — : FChaosArchive(ArIn)
110 Пустое тело функции.
```

<a id="sym-1511417"></a>

## FPhysTestSerializer::FArchiveWithExternalContext::FArchiveWithExternalContext

Source/Runtime/PhysicsCore/Public/PhysTestSerializer.h, строка 113 · function

```
FPhysTestSerializer::FArchiveWithExternalContext::FArchiveWithExternalContext(FArchive & ArIn,const TSharedRef<Chaos::FChaosArchiveContext> & InExternalSharedContext)
```

AST · строки 113–116

```
114 Инициализирует — : FChaosArchive(ArIn, InExternalSharedContext)
115 Пустое тело функции.
```

<a id="sym-1511418"></a>

## FPhysicalMaterialStrength::FPhysicalMaterialStrength

Source/Runtime/PhysicsCore/Public/PhysicalMaterials/PhysicalMaterial.h, строка 36 · prototype

```
GENERATED_USTRUCT_BODY () FPhysicalMaterialStrength::FPhysicalMaterialStrength()
```

Реализация для этой записи пока не установлена.

<a id="sym-1511419"></a>

## FPhysicalMaterialDamageModifier::FPhysicalMaterialDamageModifier

Source/Runtime/PhysicsCore/Public/PhysicalMaterials/PhysicalMaterial.h, строка 69 · prototype

```
GENERATED_USTRUCT_BODY () FPhysicalMaterialDamageModifier::FPhysicalMaterialDamageModifier()
```

Реализация для этой записи пока не установлена.

<a id="sym-1511420"></a>

## UPhysicalMaterial::~UPhysicalMaterial

Source/Runtime/PhysicsCore/Public/PhysicalMaterials/PhysicalMaterial.h, строка 107 · prototype

```
UPhysicalMaterial::~UPhysicalMaterial()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510921)

<a id="sym-1511421"></a>

## UPhysicalMaterial::UPhysicalMaterial

Source/Runtime/PhysicsCore/Public/PhysicalMaterials/PhysicalMaterial.h, строка 108 · prototype

```
UPhysicalMaterial::UPhysicalMaterial(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510920)

<a id="sym-1511422"></a>

## UPhysicalMaterial::PostEditChangeProperty

Source/Runtime/PhysicsCore/Public/PhysicalMaterials/PhysicalMaterial.h, строка 225 · prototype

```
void UPhysicalMaterial::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510922)

<a id="sym-1511423"></a>

## UPhysicalMaterial::RebuildPhysicalMaterials

Source/Runtime/PhysicsCore/Public/PhysicalMaterials/PhysicalMaterial.h, строка 226 · prototype

```
void UPhysicalMaterial::RebuildPhysicalMaterials()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510923)

<a id="sym-1511424"></a>

## UPhysicalMaterial::PostLoad

Source/Runtime/PhysicsCore/Public/PhysicalMaterials/PhysicalMaterial.h, строка 228 · prototype

```
void UPhysicalMaterial::PostLoad()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510925)

<a id="sym-1511425"></a>

## UPhysicalMaterial::FinishDestroy

Source/Runtime/PhysicsCore/Public/PhysicalMaterials/PhysicalMaterial.h, строка 229 · prototype

```
void UPhysicalMaterial::FinishDestroy()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510926)

<a id="sym-1511426"></a>

## UPhysicalMaterial::Serialize

Source/Runtime/PhysicsCore/Public/PhysicalMaterials/PhysicalMaterial.h, строка 232 · prototype

```
void UPhysicalMaterial::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510924)

<a id="sym-1511427"></a>

## UPhysicalMaterial::GetPhysicsMaterial

Source/Runtime/PhysicsCore/Public/PhysicalMaterials/PhysicalMaterial.h, строка 235 · prototype

```
FPhysicsMaterialHandle & UPhysicalMaterial::GetPhysicsMaterial()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510928)

Комментарий исходника

```
Get the physics-interface derived version of this material
```

<a id="sym-1511428"></a>

## UPhysicalMaterial::SetEngineDefaultPhysMaterial

Source/Runtime/PhysicsCore/Public/PhysicalMaterials/PhysicalMaterial.h, строка 237 · prototype

```
void UPhysicalMaterial::SetEngineDefaultPhysMaterial(UPhysicalMaterial * Material)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510929)

<a id="sym-1511429"></a>

## UPhysicalMaterial::SetEngineDefaultDestructiblePhysMaterial

Source/Runtime/PhysicsCore/Public/PhysicalMaterials/PhysicalMaterial.h, строка 239 · prototype

```
void UPhysicalMaterial::SetEngineDefaultDestructiblePhysMaterial(UPhysicalMaterial * Material)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510930)

<a id="sym-1511430"></a>

## UPhysicalMaterial::DetermineSurfaceType

Source/Runtime/PhysicsCore/Public/PhysicalMaterials/PhysicalMaterial.h, строка 242 · prototype

```
EPhysicalSurface UPhysicalMaterial::DetermineSurfaceType(UPhysicalMaterial const * PhysicalMaterial)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510931)

Комментарий исходника

```
Determine Material Type from input PhysicalMaterial *
```

<a id="sym-1511431"></a>

## UPhysicalMaterial::EnsurePhysicsMaterialCreated

Source/Runtime/PhysicsCore/Public/PhysicalMaterials/PhysicalMaterial.h, строка 246 · prototype

```
void UPhysicalMaterial::EnsurePhysicsMaterialCreated()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510927)

<a id="sym-1511432"></a>

## UDEPRECATED_PhysicalMaterialPropertyBase::IsAsset

Source/Runtime/PhysicsCore/Public/PhysicalMaterials/PhysicalMaterialPropertyBase.h, строка 37 · function

```
bool UDEPRECATED_PhysicalMaterialPropertyBase::IsAsset() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–37

```
37 Возвращает false
```

<a id="sym-1511433"></a>

## UDEPRECATED_PhysicalMaterialPropertyBase::ConvertToSurfaceType

Source/Runtime/PhysicsCore/Public/PhysicalMaterials/PhysicalMaterialPropertyBase.h, строка 41 · function

```
EPhysicalSurface UDEPRECATED_PhysicalMaterialPropertyBase::ConvertToSurfaceType()
```

AST · строки 41–41

```
41 Возвращает SurfaceType_Default
```

<a id="sym-1511434"></a>

## UDEPRECATED_PhysicalMaterialPropertyBase::GetSurfaceType

Source/Runtime/PhysicsCore/Public/PhysicalMaterials/PhysicalMaterialPropertyBase.h, строка 45 · function

```
EPhysicalSurface UDEPRECATED_PhysicalMaterialPropertyBase::GetSurfaceType(int32 Value)
```

AST · строки 45–50

```
48 Вызывает check (Value < SurfaceType_Max)
49 Возвращает (EPhysicalSurface)Value
```

<a id="sym-1511435"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/PhysicsCore/Public/PhysicsCore.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPhysicsCore,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1511436"></a>

## PhysDLLHelper::LoadPhysXModules

Source/Runtime/PhysicsCore/Public/PhysicsInitialization.h, строка 13 · prototype

```
bool PhysDLLHelper::LoadPhysXModules(bool bLoadCooking)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510914)

Комментарий исходника

```
Load the required modules for PhysX
```

<a id="sym-1511437"></a>

## PhysDLLHelper::UnloadPhysXModules

Source/Runtime/PhysicsCore/Public/PhysicsInitialization.h, строка 18 · prototype

```
void PhysDLLHelper::UnloadPhysXModules()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510915)

Комментарий исходника

```
Unload the required modules for PhysX
```

<a id="sym-1511438"></a>

## InitGamePhysCore

Source/Runtime/PhysicsCore/Public/PhysicsInitialization.h, строка 21 · prototype

```
bool InitGamePhysCore()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510936)

<a id="sym-1511439"></a>

## TermGamePhysCore

Source/Runtime/PhysicsCore/Public/PhysicsInitialization.h, строка 22 · prototype

```
void TermGamePhysCore()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510937)

<a id="sym-1511440"></a>

## DefaultPhysicsActorHandle

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceDeclaresCore.h, строка 100 · function

```
FPhysicsActorHandle DefaultPhysicsActorHandle()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 100–100

```
100 Возвращает nullptr
```

<a id="sym-1511441"></a>

## FActorCreationParams::FActorCreationParams

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 15 · function

```
FActorCreationParams::FActorCreationParams()
```

AST · строки 15–25

```
16 Инициализирует — : Scene(nullptr) , InitialTM(FTransform::Identity) , bStatic(false) , bQueryOnly(false) , bEnableGravity(false) , bUpdateKinematicFromSimulation(false) , bSimulatePhysics(false) , bStartAwake(true) , DebugName(nullptr)
25 Пустое тело функции.
```

<a id="sym-1511442"></a>

## FBodyCollisionFilterData::FBodyCollisionFilterData

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 65 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FBodyCollisionFilterData::FBodyCollisionFilterData()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1511443"></a>

## FBodyCollisionFilterData::FBodyCollisionFilterData

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 66 · prototype

```
FBodyCollisionFilterData::FBodyCollisionFilterData(const FBodyCollisionFilterData &)
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1511444"></a>

## FBodyCollisionFilterData::FBodyCollisionFilterData

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 67 · prototype

```
FBodyCollisionFilterData::FBodyCollisionFilterData(FBodyCollisionFilterData &&)
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1511445"></a>

## FBodyCollisionFilterData::operator =

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 69 · prototype

```
FBodyCollisionFilterData & FBodyCollisionFilterData::operator =(const FBodyCollisionFilterData &)
```

Явное объявление · строки 69–69

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1511446"></a>

## FBodyCollisionFilterData::operator =

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 70 · prototype

```
FBodyCollisionFilterData & FBodyCollisionFilterData::operator =(FBodyCollisionFilterData &&)
```

Явное объявление · строки 70–70

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1511447"></a>

## FBodyCollisionFlags::FBodyCollisionFlags

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 87 · function

```
FBodyCollisionFlags::FBodyCollisionFlags()
```

AST · строки 87–93

```
88 Инициализирует — : bEnableSimCollisionSimple(false) , bEnableSimCollisionComplex(false) , bEnableQueryCollision(false) , bEnableProbeCollision(false)
92 Пустое тело функции.
```

<a id="sym-1511448"></a>

## SetupNonUniformHelper

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 109 · function

```
void SetupNonUniformHelper(FVector InScale3D,double & OutMinScale,double & OutMinScaleAbs,FVector & OutScale3DAbs)
```

AST · строки 109–130

```
113 Если (InScale3D.IsNearlyZero())
116   Записывает в InScale3D значение FVector(0.1f)
119 Записывает в OutScale3DAbs значение InScale3D.GetAbs()
120 Записывает в OutMinScaleAbs значение OutScale3DAbs.GetMin()
122 Записывает в OutMinScale значение FMath::Max3(InScale3D.X, InScale3D.Y, InScale3D.Z) < 0.f ? -OutMinScaleAbs : OutMinScaleAbs
124 Если (FMath::IsNearlyZero(OutMinScale))
127   Записывает в OutMinScale значение 0.1f
128   Записывает в OutMinScaleAbs значение 0.1f
```

<a id="sym-1511449"></a>

## SetupNonUniformHelper

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 132 · function

```
void SetupNonUniformHelper(FVector InScale3D,float & OutMinScale,float & OutMinScaleAbs,FVector & OutScale3DAbs)
```

AST · строки 132–138

```
134 Объявляет — double OutMinScaleD, OutMinScaleAbsD;
135 Вызывает SetupNonUniformHelper(InScale3D, OutMinScaleD, OutMinScaleAbsD, OutScale3DAbs)
136 Записывает в OutMinScale значение static_cast<float>(OutMinScaleD)
137 Записывает в OutMinScaleAbs значение static_cast<float>(OutMinScaleAbsD)
```

<a id="sym-1511450"></a>

## CalcMeshNegScaleCompensation

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 142 · function

```
bool CalcMeshNegScaleCompensation(const FVector & InScale3D,FTransform & OutTransform)
```

AST · строки 142–177

```
144 Записывает в OutTransform значение FTransform::Identity
146 Если (InScale3D.Y > 0.f)
148   Если (InScale3D.Z > 0.f)
152   Иначе
155     Вызывает OutTransform.SetRotation(FQuat(FVector(0.0f, 1.0f, 0.0f), UE_PI))
159 Иначе
161   Если (InScale3D.Z > 0.f)
165     Вызывает OutTransform.SetRotation(FQuat(FVector(0.0f, 0.0f, 1.0f), UE_PI))
167   Иначе
171     Вызывает OutTransform.SetRotation(FQuat(FVector(1.0f, 0.0f, 0.0f), UE_PI))
176 Возвращает (InScale3D.X * InScale3D.Y * InScale3D.Z) < 0.f
```

<a id="sym-1511451"></a>

## FChaosUserData::FChaosUserData

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 225 · function

```
FChaosUserData::FChaosUserData()
```

AST · строки 225–225

```
225 Инициализирует — :Type(EChaosUserDataType::Invalid), Payload(nullptr)
225 Пустое тело функции.
```

<a id="sym-1511452"></a>

## FChaosUserData::FChaosUserData

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 226 · function

```
FChaosUserData::FChaosUserData(FBodyInstance * InPayload)
```

AST · строки 226–226

```
226 Инициализирует — :Type(EChaosUserDataType::BodyInstance), Payload(InPayload)
226 Пустое тело функции.
```

<a id="sym-1511453"></a>

## FChaosUserData::FChaosUserData

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 227 · function

```
FChaosUserData::FChaosUserData(UPhysicalMaterial * InPayload)
```

AST · строки 227–227

```
227 Инициализирует — :Type(EChaosUserDataType::PhysicalMaterial), Payload(InPayload)
227 Пустое тело функции.
```

<a id="sym-1511454"></a>

## FChaosUserData::FChaosUserData

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 228 · function

```
FChaosUserData::FChaosUserData(FPhysScene * InPayload)
```

AST · строки 228–228

```
228 Инициализирует — :Type(EChaosUserDataType::PhysScene), Payload(InPayload)
228 Пустое тело функции.
```

<a id="sym-1511455"></a>

## FChaosUserData::FChaosUserData

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 229 · function

```
FChaosUserData::FChaosUserData(FConstraintInstance * InPayload)
```

AST · строки 229–229

```
229 Инициализирует — :Type(EChaosUserDataType::ConstraintInstance), Payload(InPayload)
229 Пустое тело функции.
```

<a id="sym-1511456"></a>

## FChaosUserData::FChaosUserData

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 230 · function

```
FChaosUserData::FChaosUserData(UPrimitiveComponent * InPayload)
```

AST · строки 230–230

```
230 Инициализирует — :Type(EChaosUserDataType::PrimitiveComponent), Payload(InPayload)
230 Пустое тело функции.
```

<a id="sym-1511457"></a>

## FChaosUserData::FChaosUserData

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 231 · function

```
FChaosUserData::FChaosUserData(FKShapeElem * InPayload)
```

AST · строки 231–231

```
231 Инициализирует — :Type(EChaosUserDataType::AggShape), Payload(InPayload)
231 Пустое тело функции.
```

<a id="sym-1511458"></a>

## FChaosUserData::FChaosUserData

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 232 · function

```
FChaosUserData::FChaosUserData(Chaos::FPhysicsObject * InPayload)
```

AST · строки 232–232

```
232 Инициализирует — :Type(EChaosUserDataType::PhysicsObject), Payload(InPayload)
232 Пустое тело функции.
```

<a id="sym-1511459"></a>

## FChaosUserData::FChaosUserData

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 233 · function

```
FChaosUserData::FChaosUserData(FChaosUserEntityAppend * InPayload)
```

AST · строки 233–233

```
233 Инициализирует — :Type(EChaosUserDataType::ChaosUserEntity), Payload(InPayload)
233 Пустое тело функции.
```

<a id="sym-1511460"></a>

## FChaosUserData::FChaosUserData

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 234 · function

```
FChaosUserData::FChaosUserData(FCustomChaosPayload * InPayload)
```

AST · строки 234–234

```
234 Инициализирует — :Type(EChaosUserDataType::CustomPayload), Payload(InPayload)
234 Пустое тело функции.
```

<a id="sym-1511461"></a>

## FChaosUserData::Get

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 236 · prototype

```
T * FChaosUserData::Get(void * UserData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1511462"></a>

## FChaosUserData::Set

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 237 · prototype

```
void FChaosUserData::Set(void * UserData,T * Payload)
```

Реализация для этой записи пока не установлена.

<a id="sym-1511463"></a>

## FChaosUserData::IsGarbage

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 240 · function

```
bool FChaosUserData::IsGarbage(void * UserData)
```

AST · строки 240–240

```
240 Возвращает ((FChaosUserData*)UserData)->Type < EChaosUserDataType::Invalid || ((FChaosUserData*)UserData)->Type > EChaosUserDataType::CustomPayload
```

<a id="sym-1511464"></a>

## FChaosUserData::Is

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 243 · function

```
bool FChaosUserData::Is() const
```

Результат определяет оператор == для левого операнда Type и правого операнда UserDataType.

AST · строки 243–243

```
243 Возвращает Type == UserDataType
```

<a id="sym-1511465"></a>

## FChaosUserData::Get

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 249 · function

```
FBodyInstance * FChaosUserData::Get(void * UserData)
```

AST · строки 249–249

```
249 Если (!UserData || ((FChaosUserData*)UserData)->Type != EChaosUserDataType::BodyInstance)
249   Возвращает nullptr
249 Возвращает (FBodyInstance*)((FChaosUserData*)UserData)->Payload
```

<a id="sym-1511466"></a>

## FChaosUserData::Get

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 250 · function

```
UPhysicalMaterial * FChaosUserData::Get(void * UserData)
```

AST · строки 250–250

```
250 Если (!UserData || ((FChaosUserData*)UserData)->Type != EChaosUserDataType::PhysicalMaterial)
250   Возвращает nullptr
250 Возвращает (UPhysicalMaterial*)((FChaosUserData*)UserData)->Payload
```

<a id="sym-1511467"></a>

## FChaosUserData::Get

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 251 · function

```
FPhysScene * FChaosUserData::Get(void * UserData)
```

AST · строки 251–251

```
251 Если (!UserData || ((FChaosUserData*)UserData)->Type != EChaosUserDataType::PhysScene)
251   Возвращает nullptr
251 Возвращает (FPhysScene*)((FChaosUserData*)UserData)->Payload
```

<a id="sym-1511468"></a>

## FChaosUserData::Get

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 252 · function

```
FConstraintInstance * FChaosUserData::Get(void * UserData)
```

AST · строки 252–252

```
252 Если (!UserData || ((FChaosUserData*)UserData)->Type != EChaosUserDataType::ConstraintInstance)
252   Возвращает nullptr
252 Возвращает (FConstraintInstance*)((FChaosUserData*)UserData)->Payload
```

<a id="sym-1511469"></a>

## FChaosUserData::Get

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 253 · function

```
UPrimitiveComponent * FChaosUserData::Get(void * UserData)
```

AST · строки 253–253

```
253 Если (!UserData || ((FChaosUserData*)UserData)->Type != EChaosUserDataType::PrimitiveComponent)
253   Возвращает nullptr
253 Возвращает (UPrimitiveComponent*)((FChaosUserData*)UserData)->Payload
```

<a id="sym-1511470"></a>

## FChaosUserData::Get

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 254 · function

```
FKShapeElem * FChaosUserData::Get(void * UserData)
```

AST · строки 254–254

```
254 Если (!UserData || ((FChaosUserData*)UserData)->Type != EChaosUserDataType::AggShape)
254   Возвращает nullptr
254 Возвращает (FKShapeElem*)((FChaosUserData*)UserData)->Payload
```

<a id="sym-1511471"></a>

## FChaosUserData::Get

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 255 · function

```
Chaos::FPhysicsObject * FChaosUserData::Get(void * UserData)
```

AST · строки 255–255

```
255 Если (!UserData || ((FChaosUserData*)UserData)->Type != EChaosUserDataType::PhysicsObject)
255   Возвращает nullptr
255 Возвращает (Chaos::FPhysicsObject*)((FChaosUserData*)UserData)->Payload
```

<a id="sym-1511472"></a>

## FChaosUserData::Get

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 256 · function

```
FChaosUserEntityAppend * FChaosUserData::Get(void * UserData)
```

AST · строки 256–256

```
256 Если (!UserData || ((FChaosUserData*)UserData)->Type != EChaosUserDataType::ChaosUserEntity)
256   Возвращает nullptr
256 Возвращает (FChaosUserEntityAppend*)((FChaosUserData*)UserData)->Payload
```

<a id="sym-1511473"></a>

## FChaosUserData::Get

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 257 · function

```
FCustomChaosPayload * FChaosUserData::Get(void * UserData)
```

AST · строки 257–257

```
257 Если (!UserData || ((FChaosUserData*)UserData)->Type != EChaosUserDataType::CustomPayload)
257   Возвращает nullptr
257 Возвращает (FCustomChaosPayload*)((FChaosUserData*)UserData)->Payload
```

<a id="sym-1511474"></a>

## FChaosUserData::Set

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 259 · function

```
void FChaosUserData::Set(void * UserData,FBodyInstance * Payload)
```

AST · строки 259–259

```
259 Вызывает check(UserData)
259 Записывает в ((FChaosUserData*)UserData)->Type значение EChaosUserDataType::BodyInstance
259 Записывает в ((FChaosUserData*)UserData)->Payload значение Payload
```

<a id="sym-1511475"></a>

## FChaosUserData::Set

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 260 · function

```
void FChaosUserData::Set(void * UserData,UPhysicalMaterial * Payload)
```

AST · строки 260–260

```
260 Вызывает check(UserData)
260 Записывает в ((FChaosUserData*)UserData)->Type значение EChaosUserDataType::PhysicalMaterial
260 Записывает в ((FChaosUserData*)UserData)->Payload значение Payload
```

<a id="sym-1511476"></a>

## FChaosUserData::Set

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 261 · function

```
void FChaosUserData::Set(void * UserData,FPhysScene * Payload)
```

AST · строки 261–261

```
261 Вызывает check(UserData)
261 Записывает в ((FChaosUserData*)UserData)->Type значение EChaosUserDataType::PhysScene
261 Записывает в ((FChaosUserData*)UserData)->Payload значение Payload
```

<a id="sym-1511477"></a>

## FChaosUserData::Set

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 262 · function

```
void FChaosUserData::Set(void * UserData,FConstraintInstance * Payload)
```

AST · строки 262–262

```
262 Вызывает check(UserData)
262 Записывает в ((FChaosUserData*)UserData)->Type значение EChaosUserDataType::ConstraintInstance
262 Записывает в ((FChaosUserData*)UserData)->Payload значение Payload
```

<a id="sym-1511478"></a>

## FChaosUserData::Set

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 263 · function

```
void FChaosUserData::Set(void * UserData,UPrimitiveComponent * Payload)
```

AST · строки 263–263

```
263 Вызывает check(UserData)
263 Записывает в ((FChaosUserData*)UserData)->Type значение EChaosUserDataType::PrimitiveComponent
263 Записывает в ((FChaosUserData*)UserData)->Payload значение Payload
```

<a id="sym-1511479"></a>

## FChaosUserData::Set

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 264 · function

```
void FChaosUserData::Set(void * UserData,FKShapeElem * Payload)
```

AST · строки 264–264

```
264 Вызывает check(UserData)
264 Записывает в ((FChaosUserData*)UserData)->Type значение EChaosUserDataType::AggShape
264 Записывает в ((FChaosUserData*)UserData)->Payload значение Payload
```

<a id="sym-1511480"></a>

## FChaosUserData::Set

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 265 · function

```
void FChaosUserData::Set(void * UserData,Chaos::FPhysicsObject * Payload)
```

AST · строки 265–265

```
265 Вызывает check(UserData)
265 Записывает в ((FChaosUserData*)UserData)->Type значение EChaosUserDataType::PhysicsObject
265 Записывает в ((FChaosUserData*)UserData)->Payload значение Payload
```

<a id="sym-1511481"></a>

## FChaosUserData::Set

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 266 · function

```
void FChaosUserData::Set(void * UserData,FChaosUserEntityAppend * Payload)
```

AST · строки 266–266

```
266 Вызывает check(UserData)
266 Записывает в ((FChaosUserData*)UserData)->Type значение EChaosUserDataType::ChaosUserEntity
266 Записывает в ((FChaosUserData*)UserData)->Payload значение Payload
```

<a id="sym-1511482"></a>

## FChaosUserData::Set

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 267 · function

```
void FChaosUserData::Set(void * UserData,FCustomChaosPayload * Payload)
```

AST · строки 267–267

```
267 Вызывает check(UserData)
267 Записывает в ((FChaosUserData*)UserData)->Type значение EChaosUserDataType::CustomPayload
267 Записывает в ((FChaosUserData*)UserData)->Payload значение Payload
```

<a id="sym-1511483"></a>

## FChaosFilterData::FChaosFilterData

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 271 · function

```
FChaosFilterData::FChaosFilterData()
```

AST · строки 271–274

```
273 Записывает в word0 значение word1 = word2 = word3 = 0
```

<a id="sym-1511484"></a>

## FChaosFilterData::FChaosFilterData

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 276 · function

```
FChaosFilterData::FChaosFilterData(uint32 w0,uint32 w1,uint32 w2,uint32 w3)
```

Границы Ctags · строки 276–276

```
276 Пустое тело функции.
```

<a id="sym-1511485"></a>

## FChaosFilterData::Reset

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 278 · function

```
void FChaosFilterData::Reset()
```

AST · строки 278–281

```
280 Записывает в *this значение FChaosFilterData()
```

<a id="sym-1511486"></a>

## FChaosFilterData::operator ==

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 283 · function

```
bool FChaosFilterData::operator ==(const FChaosFilterData & Other) const
```

AST · строки 283–286

```
285 Возвращает Other.word0 == word0 && Other.word1 == word1 && Other.word2 == word2 && Other.word3 == word3
```

<a id="sym-1511487"></a>

## FChaosFilterData::operator !=

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 288 · function

```
bool FChaosFilterData::operator !=(const FChaosFilterData & Other) const
```

AST · строки 288–291

```
290 Возвращает !(Other == *this)
```

<a id="sym-1511488"></a>

## ChaosFlags::ChaosFlags

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 329 · prototype

```
ChaosFlags::ChaosFlags(void)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511524)

<a id="sym-1511489"></a>

## ChaosFlags::ChaosFlags

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 330 · prototype

```
ChaosFlags::ChaosFlags(enumtype e)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511525)

<a id="sym-1511490"></a>

## ChaosFlags::ChaosFlags

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 331 · prototype

```
ChaosFlags::ChaosFlags(const ChaosFlags<enumtype,storagetype> & f)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511526)

<a id="sym-1511491"></a>

## ChaosFlags::ChaosFlags

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 332 · prototype

```
ChaosFlags::ChaosFlags(storagetype b)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511527)

<a id="sym-1511492"></a>

## ChaosFlags::isSet

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 334 · prototype

```
bool ChaosFlags::isSet(enumtype e) const
```

[Разбор связанной реализации](symbols-1512.md#sym-1511528)

<a id="sym-1511493"></a>

## ChaosFlags::set

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 335 · prototype

```
ChaosFlags<enumtype,storagetype> & ChaosFlags::set(enumtype e)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511529)

<a id="sym-1511494"></a>

## ChaosFlags::operator ==

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 336 · prototype

```
bool ChaosFlags::operator ==(enumtype e) const
```

[Разбор связанной реализации](symbols-1512.md#sym-1511530)

<a id="sym-1511495"></a>

## ChaosFlags::operator ==

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 337 · prototype

```
bool ChaosFlags::operator ==(const ChaosFlags<enumtype,storagetype> & f) const
```

[Разбор связанной реализации](symbols-1512.md#sym-1511531)

<a id="sym-1511496"></a>

## ChaosFlags::operator ==

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 338 · prototype

```
bool ChaosFlags::operator ==(bool b) const
```

[Разбор связанной реализации](symbols-1512.md#sym-1511532)

<a id="sym-1511497"></a>

## ChaosFlags::operator !=

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 339 · prototype

```
bool ChaosFlags::operator !=(enumtype e) const
```

[Разбор связанной реализации](symbols-1512.md#sym-1511533)

<a id="sym-1511498"></a>

## ChaosFlags::operator !=

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 340 · prototype

```
bool ChaosFlags::operator !=(const ChaosFlags<enumtype,storagetype> & f) const
```

[Разбор связанной реализации](symbols-1512.md#sym-1511534)

<a id="sym-1511499"></a>

## ChaosFlags::operator =

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 342 · prototype

```
ChaosFlags<enumtype,storagetype> & ChaosFlags::operator =(const ChaosFlags<enumtype,storagetype> & f)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511536)

<a id="sym-1511500"></a>

## ChaosFlags::operator =

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 343 · prototype

```
ChaosFlags<enumtype,storagetype> & ChaosFlags::operator =(enumtype e)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511535)

<a id="sym-1511501"></a>

## ChaosFlags::operator |=

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 345 · prototype

```
ChaosFlags<enumtype,storagetype> & ChaosFlags::operator |=(enumtype e)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511537)

<a id="sym-1511502"></a>

## ChaosFlags::operator |=

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 346 · prototype

```
ChaosFlags<enumtype,storagetype> & ChaosFlags::operator |=(const ChaosFlags<enumtype,storagetype> & f)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511538)

<a id="sym-1511503"></a>

## ChaosFlags::operator |

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 347 · prototype

```
ChaosFlags<enumtype,storagetype> ChaosFlags::operator |(enumtype e) const
```

[Разбор связанной реализации](symbols-1512.md#sym-1511539)

<a id="sym-1511504"></a>

## ChaosFlags::operator |

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 348 · prototype

```
ChaosFlags<enumtype,storagetype> ChaosFlags::operator |(const ChaosFlags<enumtype,storagetype> & f) const
```

[Разбор связанной реализации](symbols-1512.md#sym-1511540)

<a id="sym-1511505"></a>

## ChaosFlags::operator &=

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 350 · prototype

```
ChaosFlags<enumtype,storagetype> & ChaosFlags::operator &=(enumtype e)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511541)

<a id="sym-1511506"></a>

## ChaosFlags::operator &=

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 351 · prototype

```
ChaosFlags<enumtype,storagetype> & ChaosFlags::operator &=(const ChaosFlags<enumtype,storagetype> & f)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511542)

<a id="sym-1511507"></a>

## ChaosFlags::operator &

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 352 · prototype

```
ChaosFlags<enumtype,storagetype> ChaosFlags::operator &(enumtype e) const
```

[Разбор связанной реализации](symbols-1512.md#sym-1511543)

<a id="sym-1511508"></a>

## ChaosFlags::operator &

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 353 · prototype

```
ChaosFlags<enumtype,storagetype> ChaosFlags::operator &(const ChaosFlags<enumtype,storagetype> & f) const
```

[Разбор связанной реализации](symbols-1512.md#sym-1511544)

<a id="sym-1511509"></a>

## ChaosFlags::operator ^=

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 355 · prototype

```
ChaosFlags<enumtype,storagetype> & ChaosFlags::operator ^=(enumtype e)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511545)

<a id="sym-1511510"></a>

## ChaosFlags::operator ^=

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 356 · prototype

```
ChaosFlags<enumtype,storagetype> & ChaosFlags::operator ^=(const ChaosFlags<enumtype,storagetype> & f)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511546)

<a id="sym-1511511"></a>

## ChaosFlags::operator ^

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 357 · prototype

```
ChaosFlags<enumtype,storagetype> ChaosFlags::operator ^(enumtype e) const
```

[Разбор связанной реализации](symbols-1512.md#sym-1511547)

<a id="sym-1511512"></a>

## ChaosFlags::operator ^

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 358 · prototype

```
ChaosFlags<enumtype,storagetype> ChaosFlags::operator ^(const ChaosFlags<enumtype,storagetype> & f) const
```

[Разбор связанной реализации](symbols-1512.md#sym-1511548)

<a id="sym-1511513"></a>

## ChaosFlags::operator ~

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 360 · prototype

```
ChaosFlags<enumtype,storagetype> ChaosFlags::operator ~(void) const
```

[Разбор связанной реализации](symbols-1512.md#sym-1511549)

<a id="sym-1511514"></a>

## ChaosFlags::operator bool

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 362 · prototype

```
ChaosFlags::operator bool(void) const
```

[Разбор связанной реализации](symbols-1512.md#sym-1511550)

<a id="sym-1511515"></a>

## ChaosFlags::operator uint8_t

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 363 · prototype

```
ChaosFlags::operator uint8_t(void) const
```

[Разбор связанной реализации](symbols-1512.md#sym-1511551)

<a id="sym-1511516"></a>

## ChaosFlags::operator uint16_t

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 364 · prototype

```
ChaosFlags::operator uint16_t(void) const
```

[Разбор связанной реализации](symbols-1512.md#sym-1511552)

<a id="sym-1511517"></a>

## ChaosFlags::operator uint32_t

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 365 · prototype

```
ChaosFlags::operator uint32_t(void) const
```

[Разбор связанной реализации](symbols-1512.md#sym-1511553)

<a id="sym-1511518"></a>

## ChaosFlags::clear

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 367 · prototype

```
void ChaosFlags::clear(enumtype e)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511554)

<a id="sym-1511519"></a>

## operator &

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 370 · function

```
ChaosFlags<enumtype,storagetype> operator &(enumtype a,ChaosFlags<enumtype,storagetype> & b)
```

AST · строки 370–375

```
372 Объявляет — ChaosFlags<enumtype, storagetype> out;
373 Записывает в out.mBits значение a & b.mBits
374 Возвращает out
```

<a id="sym-1511520"></a>

## U2CQueryFlags

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 383 · function

```
FChaosQueryFlags U2CQueryFlags(FQueryFlags Flags)
```

AST · строки 383–407

```
385 Объявляет — uint16 Result = 0;
386 Если (Flags & EQueryFlags::PreFilter)
388   Обновляет Result операцией |= с FChaosQueryFlag::ePREFILTER
391 Если (Flags & EQueryFlags::PostFilter)
393   Обновляет Result операцией |= с FChaosQueryFlag::ePOSTFILTER
396 Если (Flags & EQueryFlags::AnyHit)
398   Обновляет Result операцией |= с FChaosQueryFlag::eANY_HIT
401 Если (Flags & EQueryFlags::SkipNarrowPhase)
403   Обновляет Result операцией |= с FChaosQueryFlag::eSKIPNARROWPHASE
406 Возвращает (FChaosQueryFlags)Result
```

<a id="sym-1511521"></a>

## FChaosQueryFilterData::FChaosQueryFilterData

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 412 · function

```
FChaosQueryFilterData::FChaosQueryFilterData()
```

AST · строки 412–412

```
412 Инициализирует — : flags(FChaosQueryFlag::eDYNAMIC | FChaosQueryFlag::eSTATIC), clientId(0)
412 Пустое тело функции.
```

<a id="sym-1511522"></a>

## FChaosQueryFilterData::FChaosQueryFilterData

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 414 · function

```
FChaosQueryFilterData::FChaosQueryFilterData(const FChaosFilterData & fd,FChaosQueryFlags f)
```

AST · строки 414–414

```
414 Инициализирует — : data(fd), flags(f), clientId(0)
414 Пустое тело функции.
```

<a id="sym-1511523"></a>

## FChaosQueryFilterData::FChaosQueryFilterData

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 416 · function

```
FChaosQueryFilterData::FChaosQueryFilterData(FChaosQueryFlags f)
```

AST · строки 416–416

```
416 Инициализирует — : flags(f), clientId(0)
416 Пустое тело функции.
```

<a id="sym-1511524"></a>

## ChaosFlags::ChaosFlags

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 425 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS ChaosFlags::ChaosFlags(void)
```

Выполняет присваивание mBits из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 425–428

```
427 Записывает в mBits значение 0
```

<a id="sym-1511525"></a>

## ChaosFlags::ChaosFlags

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 431 · function

```
ChaosFlags::ChaosFlags(enumtype e)
```

AST · строки 431–434

```
433 Записывает в mBits значение static_cast<storagetype>(e)
```

<a id="sym-1511526"></a>

## ChaosFlags::ChaosFlags

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 437 · function

```
ChaosFlags::ChaosFlags(const ChaosFlags<enumtype,storagetype> & f)
```

Выполняет присваивание mBits из f.mBits. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 437–440

```
439 Записывает в mBits значение f.mBits
```

<a id="sym-1511527"></a>

## ChaosFlags::ChaosFlags

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 443 · function

```
ChaosFlags::ChaosFlags(storagetype b)
```

Выполняет присваивание mBits из b. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 443–446

```
445 Записывает в mBits значение b
```

<a id="sym-1511528"></a>

## ChaosFlags::isSet

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 449 · function

```
bool ChaosFlags::isSet(enumtype e) const
```

AST · строки 449–452

```
451 Возвращает (mBits & static_cast<storagetype>(e)) == static_cast<storagetype>(e)
```

<a id="sym-1511529"></a>

## ChaosFlags::set

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 455 · function

```
ChaosFlags<enumtype,storagetype> & ChaosFlags::set(enumtype e)
```

Границы Ctags · строки 455–459

```
457 Записывает в mBits значение static_cast<storagetype>(e)
458 Возвращает *this
```

<a id="sym-1511530"></a>

## ChaosFlags::operator ==

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 462 · function

```
bool ChaosFlags::operator ==(enumtype e) const
```

AST · строки 462–465

```
464 Возвращает mBits == static_cast<storagetype>(e)
```

<a id="sym-1511531"></a>

## ChaosFlags::operator ==

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 468 · function

```
bool ChaosFlags::operator ==(const ChaosFlags<enumtype,storagetype> & f) const
```

Результат определяет оператор == для левого операнда mBits и правого операнда f.mBits.

AST · строки 468–471

```
470 Возвращает mBits == f.mBits
```

<a id="sym-1511532"></a>

## ChaosFlags::operator ==

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 474 · function

```
bool ChaosFlags::operator ==(bool b) const
```

AST · строки 474–477

```
476 Возвращает bool(*this) == b
```

<a id="sym-1511533"></a>

## ChaosFlags::operator !=

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 480 · function

```
bool ChaosFlags::operator !=(enumtype e) const
```

AST · строки 480–483

```
482 Возвращает mBits != static_cast<storagetype>(e)
```

<a id="sym-1511534"></a>

## ChaosFlags::operator !=

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 486 · function

```
bool ChaosFlags::operator !=(const ChaosFlags<enumtype,storagetype> & f) const
```

Результат определяет оператор != для левого операнда mBits и правого операнда f.mBits.

AST · строки 486–489

```
488 Возвращает mBits != f.mBits
```

<a id="sym-1511535"></a>

## ChaosFlags::operator =

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 492 · function

```
ChaosFlags<enumtype,storagetype> & ChaosFlags::operator =(enumtype e)
```

Границы Ctags · строки 492–496

```
494 Записывает в mBits значение static_cast<storagetype>(e)
495 Возвращает *this
```

<a id="sym-1511536"></a>

## ChaosFlags::operator =

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 499 · function

```
ChaosFlags<enumtype,storagetype> & ChaosFlags::operator =(const ChaosFlags<enumtype,storagetype> & f)
```

Границы Ctags · строки 499–503

```
501 Записывает в mBits значение f.mBits
502 Возвращает *this
```

<a id="sym-1511537"></a>

## ChaosFlags::operator |=

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 506 · function

```
ChaosFlags<enumtype,storagetype> & ChaosFlags::operator |=(enumtype e)
```

Границы Ctags · строки 506–510

```
508 Обновляет mBits операцией |= с static_cast<storagetype>(e)
509 Возвращает *this
```

<a id="sym-1511538"></a>

## ChaosFlags::operator |=

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 514 · function

```
ChaosFlags<enumtype,storagetype> & ChaosFlags::operator |=(const ChaosFlags<enumtype,storagetype> & f)
```

AST · строки 514–518

```
516 Обновляет mBits операцией |= с f.mBits
517 Возвращает *this
```

<a id="sym-1511539"></a>

## ChaosFlags::operator |

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 521 · function

```
ChaosFlags<enumtype,storagetype> ChaosFlags::operator |(enumtype e) const
```

Границы Ctags · строки 521–526

```
523 Объявляет — ChaosFlags<enumtype, storagetype> out(*this);
524 Обновляет out операцией |= с e
525 Возвращает out
```

<a id="sym-1511540"></a>

## ChaosFlags::operator |

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 530 · function

```
ChaosFlags<enumtype,storagetype> ChaosFlags::operator |(const ChaosFlags<enumtype,storagetype> & f) const
```

AST · строки 530–535

```
532 Объявляет — ChaosFlags<enumtype, storagetype> out(*this);
533 Обновляет out операцией |= с f
534 Возвращает out
```

<a id="sym-1511541"></a>

## ChaosFlags::operator &=

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 538 · function

```
ChaosFlags<enumtype,storagetype> & ChaosFlags::operator &=(enumtype e)
```

Границы Ctags · строки 538–542

```
540 Обновляет mBits операцией &= с static_cast<storagetype>(e)
541 Возвращает *this
```

<a id="sym-1511542"></a>

## ChaosFlags::operator &=

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 546 · function

```
ChaosFlags<enumtype,storagetype> & ChaosFlags::operator &=(const ChaosFlags<enumtype,storagetype> & f)
```

AST · строки 546–550

```
548 Обновляет mBits операцией &= с f.mBits
549 Возвращает *this
```

<a id="sym-1511543"></a>

## ChaosFlags::operator &

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 553 · function

```
ChaosFlags<enumtype,storagetype> ChaosFlags::operator &(enumtype e) const
```

Границы Ctags · строки 553–558

```
555 Объявляет — ChaosFlags<enumtype, storagetype> out = *this;
556 Обновляет out.mBits операцией &= с static_cast<storagetype>(e)
557 Возвращает out
```

<a id="sym-1511544"></a>

## ChaosFlags::operator &

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 562 · function

```
ChaosFlags<enumtype,storagetype> ChaosFlags::operator &(const ChaosFlags<enumtype,storagetype> & f) const
```

AST · строки 562–567

```
564 Объявляет — ChaosFlags<enumtype, storagetype> out = *this;
565 Обновляет out.mBits операцией &= с f.mBits
566 Возвращает out
```

<a id="sym-1511545"></a>

## ChaosFlags::operator ^=

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 570 · function

```
ChaosFlags<enumtype,storagetype> & ChaosFlags::operator ^=(enumtype e)
```

Границы Ctags · строки 570–574

```
572 Обновляет mBits операцией ^= с static_cast<storagetype>(e)
573 Возвращает *this
```

<a id="sym-1511546"></a>

## ChaosFlags::operator ^=

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 578 · function

```
ChaosFlags<enumtype,storagetype> & ChaosFlags::operator ^=(const ChaosFlags<enumtype,storagetype> & f)
```

AST · строки 578–582

```
580 Обновляет mBits операцией ^= с f.mBits
581 Возвращает *this
```

<a id="sym-1511547"></a>

## ChaosFlags::operator ^

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 585 · function

```
ChaosFlags<enumtype,storagetype> ChaosFlags::operator ^(enumtype e) const
```

Границы Ctags · строки 585–590

```
587 Объявляет — ChaosFlags<enumtype, storagetype> out = *this;
588 Обновляет out.mBits операцией ^= с static_cast<storagetype>(e)
589 Возвращает out
```

<a id="sym-1511548"></a>

## ChaosFlags::operator ^

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 594 · function

```
ChaosFlags<enumtype,storagetype> ChaosFlags::operator ^(const ChaosFlags<enumtype,storagetype> & f) const
```

AST · строки 594–599

```
596 Объявляет — ChaosFlags<enumtype, storagetype> out = *this;
597 Обновляет out.mBits операцией ^= с f.mBits
598 Возвращает out
```

<a id="sym-1511549"></a>

## ChaosFlags::operator ~

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 602 · function

```
ChaosFlags<enumtype,storagetype> ChaosFlags::operator ~(void) const
```

Границы Ctags · строки 602–607

```
604 Объявляет — ChaosFlags<enumtype, storagetype> out;
605 Записывает в out.mBits значение storagetype(~mBits)
606 Возвращает out
```

<a id="sym-1511550"></a>

## ChaosFlags::operator bool

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 610 · function

```
ChaosFlags::operator bool(void) const
```

Выбирает возвращаемое выражение по условию mBits. При истинном условии вычисляется true, при ложном — false.

Границы Ctags · строки 610–613

```
612 Возвращает mBits ? true : false
```

<a id="sym-1511551"></a>

## ChaosFlags::operator uint8_t

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 616 · function

```
ChaosFlags::operator uint8_t(void) const
```

Границы Ctags · строки 616–619

```
618 Возвращает static_cast<uint8_t>(mBits)
```

<a id="sym-1511552"></a>

## ChaosFlags::operator uint16_t

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 622 · function

```
ChaosFlags::operator uint16_t(void) const
```

Границы Ctags · строки 622–625

```
624 Возвращает static_cast<uint16_t>(mBits)
```

<a id="sym-1511553"></a>

## ChaosFlags::operator uint32_t

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 628 · function

```
ChaosFlags::operator uint32_t(void) const
```

Границы Ctags · строки 628–631

```
630 Возвращает static_cast<uint32_t>(mBits)
```

<a id="sym-1511554"></a>

## ChaosFlags::clear

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceTypesCore.h, строка 634 · function

```
void ChaosFlags::clear(enumtype e)
```

AST · строки 634–637

```
636 Обновляет mBits операцией &= с ~static_cast<storagetype>(e)
```

<a id="sym-1511555"></a>

## C2UFilterData

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceUtilsCore.h, строка 13 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_INTERNAL FCollisionFilterData C2UFilterData(const FChaosFilterData & FilterData)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 27](symbols-1511.md#sym-1510940)

<a id="sym-1511556"></a>

## U2CFilterData

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceUtilsCore.h, строка 14 · prototype

```
UE_INTERNAL FChaosFilterData U2CFilterData(const FCollisionFilterData & FilterData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1511557"></a>

## ToUnrealFilterData

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceUtilsCore.h, строка 16 · prototype

```
UE_INTERNAL FCollisionFilterData ToUnrealFilterData(const FChaosFilterData & FilterData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1511558"></a>

## FindFaceIndex

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceUtilsCore.h, строка 21 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS uint32 FindFaceIndex(const FHitLocation & PHit,const FVector & UnitDirection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1511559"></a>

## FindFaceIndex

Source/Runtime/PhysicsCore/Public/PhysicsInterfaceUtilsCore.h, строка 22 · prototype

```
uint32 FindFaceIndex(const ChaosInterface::FPTLocationHit & PHit,const FVector & UnitDirection)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510943)

<a id="sym-1511560"></a>

## PhysicsObjectPhysicsCoreInterface::GetScene

Source/Runtime/PhysicsCore/Public/PhysicsObjectPhysicsCoreInterface.h, строка 13 · prototype

```
FChaosScene * PhysicsObjectPhysicsCoreInterface::GetScene(TArrayView<const Chaos::FConstPhysicsObjectHandle> InObjects)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510944)

<a id="sym-1511561"></a>

## PhysicsObjectPhysicsCoreInterface::GetScene

Source/Runtime/PhysicsCore/Public/PhysicsObjectPhysicsCoreInterface.h, строка 14 · prototype

```
FChaosScene * PhysicsObjectPhysicsCoreInterface::GetScene(const Chaos::FConstPhysicsObjectHandle InObject)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510945)

<a id="sym-1511562"></a>

## FPhysicsDelegatesCore::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/PhysicsCore/Public/PhysicsPublicCore.h, строка 13 · prototype

```
FPhysicsDelegatesCore::DECLARE_MULTICAST_DELEGATE_OneParam(FOnUpdatePhysXMaterial,UPhysicalMaterial *)
```

Явное объявление · строки 13–13

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUpdatePhysXMaterial,UPhysicalMaterial *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1511563"></a>

## UPhysicsSettingsCore::Get

Source/Runtime/PhysicsCore/Public/PhysicsSettingsCore.h, строка 125 · prototype

```
UPhysicsSettingsCore * UPhysicsSettingsCore::Get()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510947)

<a id="sym-1511564"></a>

## UPhysicsSettingsCore::PostInitProperties

Source/Runtime/PhysicsCore/Public/PhysicsSettingsCore.h, строка 127 · prototype

```
void UPhysicsSettingsCore::PostInitProperties()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510949)

<a id="sym-1511565"></a>

## UPhysicsSettingsCore::SetDefaultSettings

Source/Runtime/PhysicsCore/Public/PhysicsSettingsCore.h, строка 130 · prototype

```
void UPhysicsSettingsCore::SetDefaultSettings(UPhysicsSettingsCore * InSettings)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510946)

<a id="sym-1511566"></a>

## FChaosSQAccelerator::FChaosSQAccelerator

Source/Runtime/PhysicsCore/Public/SQAccelerator.h, строка 42 · prototype

```
FChaosSQAccelerator::FChaosSQAccelerator(const Chaos::ISpatialAcceleration<Chaos::FAccelerationStructureHandle,Chaos::FReal,3> & InSpatialAcceleration)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510955)

<a id="sym-1511567"></a>

## FChaosSQAccelerator::~FChaosSQAccelerator

Source/Runtime/PhysicsCore/Public/SQAccelerator.h, строка 43 · prototype

```
FChaosSQAccelerator::~FChaosSQAccelerator()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1511568"></a>

## FChaosSQAccelerator::Raycast

Source/Runtime/PhysicsCore/Public/SQAccelerator.h, строка 45 · prototype

```
void FChaosSQAccelerator::Raycast(const FVector & Start,const FVector & Dir,const float DeltaMagnitude,ChaosInterface::FSQHitBuffer<ChaosInterface::FRaycastHit> & HitBuffer,EHitFlags OutputFlags,const ChaosInterface::FSceneQueryCommonParams & CommonParams) const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510957)

<a id="sym-1511569"></a>

## FChaosSQAccelerator::Raycast

Source/Runtime/PhysicsCore/Public/SQAccelerator.h, строка 46 · prototype

```
void FChaosSQAccelerator::Raycast(const FVector & Start,const FVector & Dir,const float DeltaMagnitude,ChaosInterface::FSQHitBuffer<ChaosInterface::FPTRaycastHit> & HitBuffer,EHitFlags OutputFlags,const ChaosInterface::FSceneQueryCommonParams & CommonParams) const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510958)

<a id="sym-1511570"></a>

## FChaosSQAccelerator::Sweep

Source/Runtime/PhysicsCore/Public/SQAccelerator.h, строка 48 · prototype

```
void FChaosSQAccelerator::Sweep(const Chaos::FImplicitObject & QueryGeom,const FTransform & StartTM,const FVector & Dir,const float DeltaMagnitude,ChaosInterface::FSQHitBuffer<ChaosInterface::FSweepHit> & HitBuffer,EHitFlags OutputFlags,const ChaosInterface::FSceneQueryCommonParams & CommonParams) const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510959)

<a id="sym-1511571"></a>

## FChaosSQAccelerator::Sweep

Source/Runtime/PhysicsCore/Public/SQAccelerator.h, строка 49 · prototype

```
void FChaosSQAccelerator::Sweep(const Chaos::FImplicitObject & QueryGeom,const FTransform & StartTM,const FVector & Dir,const float DeltaMagnitude,ChaosInterface::FSQHitBuffer<ChaosInterface::FPTSweepHit> & HitBuffer,EHitFlags OutputFlags,const ChaosInterface::FSceneQueryCommonParams & CommonParams) const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510961)

<a id="sym-1511572"></a>

## FChaosSQAccelerator::Overlap

Source/Runtime/PhysicsCore/Public/SQAccelerator.h, строка 51 · prototype

```
void FChaosSQAccelerator::Overlap(const Chaos::FImplicitObject & QueryGeom,const FTransform & GeomPose,ChaosInterface::FSQHitBuffer<ChaosInterface::FOverlapHit> & HitBuffer,const ChaosInterface::FSceneQueryCommonParams & CommonParams) const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510963)

<a id="sym-1511573"></a>

## FChaosSQAccelerator::Overlap

Source/Runtime/PhysicsCore/Public/SQAccelerator.h, строка 52 · prototype

```
void FChaosSQAccelerator::Overlap(const Chaos::FImplicitObject & QueryGeom,const FTransform & GeomPose,ChaosInterface::FSQHitBuffer<ChaosInterface::FPTOverlapHit> & HitBuffer,const ChaosInterface::FSceneQueryCommonParams & CommonParams) const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510965)

<a id="sym-1511574"></a>

## FChaosSQAccelerator::Raycast

Source/Runtime/PhysicsCore/Public/SQAccelerator.h, строка 57 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FChaosSQAccelerator::Raycast(const FVector & Start,const FVector & Dir,const float DeltaMagnitude,ChaosInterface::FSQHitBuffer<ChaosInterface::FRaycastHit> & HitBuffer,EHitFlags OutputFlags,const ChaosInterface::FQueryFilterData & QueryFilterData,ICollisionQueryFilterCallbackBase & QueryCallback,const ChaosInterface::FQueryDebugParams & DebugParams={}) const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510967)

<a id="sym-1511575"></a>

## FChaosSQAccelerator::Raycast

Source/Runtime/PhysicsCore/Public/SQAccelerator.h, строка 59 · prototype

```
void FChaosSQAccelerator::Raycast(const FVector & Start,const FVector & Dir,const float DeltaMagnitude,ChaosInterface::FSQHitBuffer<ChaosInterface::FPTRaycastHit> & HitBuffer,EHitFlags OutputFlags,const ChaosInterface::FQueryFilterData & QueryFilterData,ICollisionQueryFilterCallbackBase & QueryCallback,const ChaosInterface::FQueryDebugParams & DebugParams={}) const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510968)

<a id="sym-1511576"></a>

## FChaosSQAccelerator::Sweep

Source/Runtime/PhysicsCore/Public/SQAccelerator.h, строка 62 · prototype

```
void FChaosSQAccelerator::Sweep(const Chaos::FImplicitObject & QueryGeom,const FTransform & StartTM,const FVector & Dir,const float DeltaMagnitude,ChaosInterface::FSQHitBuffer<ChaosInterface::FSweepHit> & HitBuffer,EHitFlags OutputFlags,const ChaosInterface::FQueryFilterData & QueryFilterData,ICollisionQueryFilterCallbackBase & QueryCallback,const ChaosInterface::FQueryDebugParams & DebugParams={}) const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510969)

<a id="sym-1511577"></a>

## FChaosSQAccelerator::Sweep

Source/Runtime/PhysicsCore/Public/SQAccelerator.h, строка 64 · prototype

```
void FChaosSQAccelerator::Sweep(const Chaos::FImplicitObject & QueryGeom,const FTransform & StartTM,const FVector & Dir,const float DeltaMagnitude,ChaosInterface::FSQHitBuffer<ChaosInterface::FPTSweepHit> & HitBuffer,EHitFlags OutputFlags,const ChaosInterface::FQueryFilterData & QueryFilterData,ICollisionQueryFilterCallbackBase & QueryCallback,const ChaosInterface::FQueryDebugParams & DebugParams={}) const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510971)

<a id="sym-1511578"></a>

## FChaosSQAccelerator::Overlap

Source/Runtime/PhysicsCore/Public/SQAccelerator.h, строка 67 · prototype

```
void FChaosSQAccelerator::Overlap(const Chaos::FImplicitObject & QueryGeom,const FTransform & GeomPose,ChaosInterface::FSQHitBuffer<ChaosInterface::FOverlapHit> & HitBuffer,const ChaosInterface::FQueryFilterData & QueryFilterData,ICollisionQueryFilterCallbackBase & QueryCallback,const ChaosInterface::FQueryDebugParams & DebugParams={}) const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510973)

<a id="sym-1511579"></a>

## FChaosSQAccelerator::Overlap

Source/Runtime/PhysicsCore/Public/SQAccelerator.h, строка 69 · prototype

```
void FChaosSQAccelerator::Overlap(const Chaos::FImplicitObject & QueryGeom,const FTransform & GeomPose,ChaosInterface::FSQHitBuffer<ChaosInterface::FPTOverlapHit> & HitBuffer,const ChaosInterface::FQueryFilterData & QueryFilterData,ICollisionQueryFilterCallbackBase & QueryCallback,const ChaosInterface::FQueryDebugParams & DebugParams={}) const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510975)

<a id="sym-1511580"></a>

## FChaosSQAccelerator::RaycastImp

Source/Runtime/PhysicsCore/Public/SQAccelerator.h, строка 76 · prototype

```
void FChaosSQAccelerator::RaycastImp(const FVector & Start,const FVector & Dir,const float DeltaMagnitude,ChaosInterface::FSQHitBuffer<TRaycastHit> & HitBuffer,EHitFlags OutputFlags,const ChaosInterface::FSceneQueryCommonParams & CommonParams) const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510956)

<a id="sym-1511581"></a>

## ISQAccelerator::~ISQAccelerator

Source/Runtime/PhysicsCore/Public/SQAccelerator.h, строка 87 · prototype

```
ISQAccelerator::~ISQAccelerator()
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1511582"></a>

## ISQAccelerator::Raycast

Source/Runtime/PhysicsCore/Public/SQAccelerator.h, строка 88 · prototype

```
void ISQAccelerator::Raycast(const FVector & Start,const FVector & Dir,const float DeltaMagnitude,FPhysicsHitCallback<FHitRaycast> & HitBuffer,EHitFlags OutputFlags,const ChaosInterface::FQueryFilterData & QueryFilterData,ICollisionQueryFilterCallbackBase & QueryCallback) const
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511583"></a>

## ISQAccelerator::Sweep

Source/Runtime/PhysicsCore/Public/SQAccelerator.h, строка 89 · prototype

```
void ISQAccelerator::Sweep(const FPhysicsGeometry & QueryGeom,const FTransform & StartTM,const FVector & Dir,const float DeltaMagnitude,FPhysicsHitCallback<FHitSweep> & HitBuffer,EHitFlags OutputFlags,const ChaosInterface::FQueryFilterData & QueryFilterData,ICollisionQueryFilterCallbackBase & QueryCallback) const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511584"></a>

## ISQAccelerator::Overlap

Source/Runtime/PhysicsCore/Public/SQAccelerator.h, строка 90 · prototype

```
void ISQAccelerator::Overlap(const FPhysicsGeometry & QueryGeom,const FTransform & GeomPose,FPhysicsHitCallback<FHitOverlap> & HitBuffer,const ChaosInterface::FQueryFilterData & QueryFilterData,ICollisionQueryFilterCallbackBase & QueryCallback) const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511585"></a>

## FSQAcceleratorUnion::Raycast

Source/Runtime/PhysicsCore/Public/SQAccelerator.h, строка 97 · prototype

```
void FSQAcceleratorUnion::Raycast(const FVector & Start,const FVector & Dir,const float DeltaMagnitude,FPhysicsHitCallback<FHitRaycast> & HitBuffer,EHitFlags OutputFlags,const ChaosInterface::FQueryFilterData & QueryFilterData,ICollisionQueryFilterCallbackBase & QueryCallback) const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510950)

<a id="sym-1511586"></a>

## FSQAcceleratorUnion::Sweep

Source/Runtime/PhysicsCore/Public/SQAccelerator.h, строка 98 · prototype

```
void FSQAcceleratorUnion::Sweep(const FPhysicsGeometry & QueryGeom,const FTransform & StartTM,const FVector & Dir,const float DeltaMagnitude,FPhysicsHitCallback<FHitSweep> & HitBuffer,EHitFlags OutputFlags,const ChaosInterface::FQueryFilterData & QueryFilterData,ICollisionQueryFilterCallbackBase & QueryCallback) const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510951)

<a id="sym-1511587"></a>

## FSQAcceleratorUnion::Overlap

Source/Runtime/PhysicsCore/Public/SQAccelerator.h, строка 99 · prototype

```
void FSQAcceleratorUnion::Overlap(const FPhysicsGeometry & QueryGeom,const FTransform & GeomPose,FPhysicsHitCallback<FHitOverlap> & HitBuffer,const ChaosInterface::FQueryFilterData & QueryFilterData,ICollisionQueryFilterCallbackBase & QueryCallback) const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510952)

<a id="sym-1511588"></a>

## FSQAcceleratorUnion::AddSQAccelerator

Source/Runtime/PhysicsCore/Public/SQAccelerator.h, строка 101 · prototype

```
void FSQAcceleratorUnion::AddSQAccelerator(ISQAccelerator * InAccelerator)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510953)

<a id="sym-1511589"></a>

## FSQAcceleratorUnion::RemoveSQAccelerator

Source/Runtime/PhysicsCore/Public/SQAccelerator.h, строка 102 · prototype

```
void FSQAcceleratorUnion::RemoveSQAccelerator(ISQAccelerator * AcceleratorToRemove)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510954)

<a id="sym-1511590"></a>

## FSQCapture::~FSQCapture

Source/Runtime/PhysicsCore/Public/SQCapture.h, строка 43 · prototype

```
FSQCapture::~FSQCapture()
```

[Разбор связанной реализации](symbols-1511.md#sym-1510984)

<a id="sym-1511591"></a>

## FSQCapture::FSQCapture

Source/Runtime/PhysicsCore/Public/SQCapture.h, строка 44 · prototype

```
FSQCapture::FSQCapture(const FSQCapture &)
```

Явное объявление · строки 44–44

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1511592"></a>

## FSQCapture::operator =

Source/Runtime/PhysicsCore/Public/SQCapture.h, строка 45 · prototype

```
FSQCapture & FSQCapture::operator =(const FSQCapture &)
```

Явное объявление · строки 45–45

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1511593"></a>

## FSQCapture::StartCaptureChaosSweep

Source/Runtime/PhysicsCore/Public/SQCapture.h, строка 54 · prototype

```
void FSQCapture::StartCaptureChaosSweep(const Chaos::FPBDRigidsEvolution & Evolution,const Chaos::FImplicitObject & InQueryGeom,const FTransform & InStartTM,const FVector & InDir,float InDeltaMag,FHitFlags InOutputFlags,const ChaosInterface::FQueryFilterData & QueryFilter,const FCollisionFilterData & FilterData,ICollisionQueryFilterCallbackBase & Callback)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510989)

<a id="sym-1511594"></a>

## FSQCapture::EndCaptureChaosSweep

Source/Runtime/PhysicsCore/Public/SQCapture.h, строка 55 · prototype

```
void FSQCapture::EndCaptureChaosSweep(const ChaosInterface::FSQHitBuffer<ChaosInterface::FSweepHit> & Results)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510990)

<a id="sym-1511595"></a>

## FSQCapture::StartCaptureChaosRaycast

Source/Runtime/PhysicsCore/Public/SQCapture.h, строка 57 · prototype

```
void FSQCapture::StartCaptureChaosRaycast(const Chaos::FPBDRigidsEvolution & Evolution,const FVector & InStartPoint,const FVector & InDir,float InDeltaMag,FHitFlags InOutputFlags,const ChaosInterface::FQueryFilterData & QueryFilter,const FCollisionFilterData & FilterData,ICollisionQueryFilterCallbackBase & Callback)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510991)

<a id="sym-1511596"></a>

## FSQCapture::EndCaptureChaosRaycast

Source/Runtime/PhysicsCore/Public/SQCapture.h, строка 58 · prototype

```
void FSQCapture::EndCaptureChaosRaycast(const ChaosInterface::FSQHitBuffer<ChaosInterface::FRaycastHit> & Results)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510992)

<a id="sym-1511597"></a>

## FSQCapture::StartCaptureChaosOverlap

Source/Runtime/PhysicsCore/Public/SQCapture.h, строка 60 · prototype

```
void FSQCapture::StartCaptureChaosOverlap(const Chaos::FPBDRigidsEvolution & Evolution,const Chaos::FImplicitObject & InQueryGeom,const FTransform & InStartTM,const ChaosInterface::FQueryFilterData & QueryFilter,const FCollisionFilterData & FilterData,ICollisionQueryFilterCallbackBase & Callback)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510993)

<a id="sym-1511598"></a>

## FSQCapture::EndCaptureChaosOverlap

Source/Runtime/PhysicsCore/Public/SQCapture.h, строка 61 · prototype

```
void FSQCapture::EndCaptureChaosOverlap(const ChaosInterface::FSQHitBuffer<ChaosInterface::FOverlapHit> & Results)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510994)

<a id="sym-1511599"></a>

## FSQCapture::GetFilterResult

Source/Runtime/PhysicsCore/Public/SQCapture.h, строка 63 · prototype

```
ECollisionQueryHitType FSQCapture::GetFilterResult(const Chaos::FPerShapeData * Shape,const Chaos::FGeometryParticle * Actor) const
```

[Разбор связанной реализации](symbols-1511.md#sym-1510997)

<a id="sym-1511600"></a>

## FSQCapture::FSQCapture

Source/Runtime/PhysicsCore/Public/SQCapture.h, строка 95 · prototype

```
FSQCapture::FSQCapture(FPhysTestSerializer & OwningPhysSerializer)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510983)

<a id="sym-1511601"></a>

## FSQCapture::Serialize

Source/Runtime/PhysicsCore/Public/SQCapture.h, строка 96 · prototype

```
void FSQCapture::Serialize(Chaos::FChaosArchive & Ar)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510988)

<a id="sym-1511602"></a>

## FSQCapture::CaptureChaosFilterResults

Source/Runtime/PhysicsCore/Public/SQCapture.h, строка 105 · prototype

```
void FSQCapture::CaptureChaosFilterResults(const Chaos::FPBDRigidsEvolution & Evolution,const FCollisionFilterData & FilterData,ICollisionQueryFilterCallbackBase & Callback)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510995)

<a id="sym-1511603"></a>

## FSQCapture::SerializeChaosBuffers

Source/Runtime/PhysicsCore/Public/SQCapture.h, строка 110 · prototype

```
void FSQCapture::SerializeChaosBuffers(Chaos::FChaosArchive & Ar,int32 Version,ChaosInterface::FSQHitBuffer<THit> & ChaosBuffer)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510987)

<a id="sym-1511604"></a>

## FSQCapture::SerializeChaosActorToShapeHitsArray

Source/Runtime/PhysicsCore/Public/SQCapture.h, строка 112 · prototype

```
void FSQCapture::SerializeChaosActorToShapeHitsArray(Chaos::FChaosArchive & Ar)
```

[Разбор связанной реализации](symbols-1511.md#sym-1510986)

<a id="sym-1511605"></a>

## SQPerfComparisonHelper

Source/Runtime/PhysicsCore/Public/SQVerifier.h, строка 22 · function

```
SQPerfComparisonHelper(const FString & TestName,FPhysTestSerializer & Serializer,bool bEnsureOnMismatch=false)
```

AST · строки 22–94

```
24 Объявляет — using namespace Chaos;
25 Объявляет — uint32 PhysXSum = 0;
26 Объявляет — uint32 ChaosSum = 0;
27 Объявляет — double NumIterations = bHasPhysX ? 100 : 10000;
28 Объявляет — FPendingSpatialDataQueue Empty;
31 Объявляет — const FSQCapture& CapturedSQ = *Serializer.GetSQCapture();
32 Выбор ветви — switch (CapturedSQ.SQType)
34   Ветка FSQCapture::ESQType::Raycast
36     Объявляет — ISpatialAccelerationCollection<FAccelerationStructureHandle, FReal, 3>* Accelerator = nullptr;
37     Вызывает Serializer.GetChaosData()->UpdateExternalAccelerationStructure_External(Accelerator, Empty)
38     Объявляет — FChaosSQAccelerator SQAccelerator(*Accelerator);
39     Цикл — for (double i = 0; i < NumIterations; ++i)
41       Объявляет — auto ChaosHitBuffer = MakeUnique<ChaosInterface::FSQHitBuffer<ChaosInterface::FRaycastHit>>();
42       Объявляет — uint32 StartTime = FPlatformTime::Cycles();
43       Вызывает SQAccelerator.Raycast(CapturedSQ.StartPoint, CapturedSQ.Dir, CapturedSQ.DeltaMag, *ChaosHitBuffer, CapturedSQ.OutputFlags.HitFlags, CapturedSQ.QueryFilterData, *CapturedSQ.FilterCallback)
44       Обновляет ChaosSum операцией += с FPlatformTime::Cycles() - StartTime
46     Выходит из ближайшего цикла или switch — break;
48   Ветка FSQCapture::ESQType::Sweep
50     Объявляет — ISpatialAccelerationCollection<FAccelerationStructureHandle, FReal, 3>* Accelerator = nullptr;
51     Вызывает Serializer.GetChaosData()->UpdateExternalAccelerationStructure_External(Accelerator, Empty)
52     Объявляет — FChaosSQAccelerator SQAccelerator(*Accelerator);
53     Цикл — for (double i = 0; i < NumIterations; ++i)
55       Объявляет — auto ChaosHitBuffer = MakeUnique<ChaosInterface::FSQHitBuffer<ChaosInterface::FSweepHit>>();
56       Объявляет — uint32 StartTime = FPlatformTime::Cycles();
57       Вызывает SQAccelerator.Sweep(*CapturedSQ.ChaosImplicitGeometry, CapturedSQ.StartTM, CapturedSQ.Dir, CapturedSQ.DeltaMag, *ChaosHitBuffer, CapturedSQ.OutputFlags.HitFlags, CapturedSQ.QueryFilterData, *CapturedSQ.FilterCallback)
58       Обновляет ChaosSum операцией += с FPlatformTime::Cycles() - StartTime
60     Выходит из ближайшего цикла или switch — break;
62   Ветка FSQCapture::ESQType::Overlap
64     Объявляет — ISpatialAccelerationCollection<FAccelerationStructureHandle, FReal, 3>* Accelerator = nullptr;
65     Вызывает Serializer.GetChaosData()->UpdateExternalAccelerationStructure_External(Accelerator, Empty)
66     Объявляет — FChaosSQAccelerator SQAccelerator(*Accelerator);
67     Цикл — for (double i = 0; i < NumIterations; ++i)
69       Объявляет — auto ChaosHitBuffer = MakeUnique<ChaosInterface::FSQHitBuffer<ChaosInterface::FOverlapHit>>();
70       Объявляет — uint32 StartTime = FPlatformTime::Cycles();
71       Вызывает SQAccelerator.Overlap(*CapturedSQ.ChaosImplicitGeometry, CapturedSQ.StartTM, *ChaosHitBuffer, CapturedSQ.QueryFilterData, *CapturedSQ.FilterCallback)
72       Обновляет ChaosSum операцией += с FPlatformTime::Cycles() - StartTime
74     Выходит из ближайшего цикла или switch — break;
78 Объявляет — float ChaosMs = FPlatformTime::ToMilliseconds(ChaosSum);
79 Объявляет — float ChaosAvgUs = (ChaosMs * 1000) / NumIterations;
81 Объявляет — float PhysXMs = FPlatformTime::ToMilliseconds(PhysXSum);
82 Объявляет — float PhysXAvgUs = (PhysXMs * 1000) / NumIterations;
85 Если (bHasPhysX)
87   Вызывает UE_LOGF(LogPhysicsCore, Warning, "Perf Test:%ls\nPhysX:%f(us), Chaos:%f(us)", *TestName, PhysXAvgUs, ChaosAvgUs)
89 Иначе
91   Вызывает UE_LOGF(LogPhysicsCore, Warning, "Perf Test:%ls\nChaos:%f(us), Total:%f(ms)", *TestName, ChaosAvgUs, ChaosMs)
```

<a id="sym-1511606"></a>

## SQValidityHelper

Source/Runtime/PhysicsCore/Public/SQVerifier.h, строка 219 · function

```
bool SQValidityHelper(FPhysTestSerializer & Serializer)
```

AST · строки 219–283

```
221 Объявляет — using namespace Chaos;
223 Объявляет — bool bTestPassed = true;
224 Объявляет — const float DistanceTolerance = 1e-1f;
225 Объявляет — const float NormalTolerance = 1e-2f;
226 Объявляет — FPendingSpatialDataQueue Empty;
228 Объявляет — const FSQCapture& CapturedSQ = *Serializer.GetSQCapture();
229 Выбор ветви — switch (CapturedSQ.SQType)
231   Ветка FSQCapture::ESQType::Raycast
233     Объявляет — ChaosInterface::FSQHitBuffer<ChaosInterface::FRaycastHit> ChaosHitBuffer;
234     Объявляет — ISpatialAccelerationCollection<FAccelerationStructureHandle, FReal, 3>* Accelerator = nullptr;
236     Вызывает Serializer.GetChaosData()->UpdateExternalAccelerationStructure_External(Accelerator, Empty)
237     Объявляет — FChaosSQAccelerator SQAccelerator(*Accelerator);
238     Вызывает SQAccelerator.Raycast(CapturedSQ.StartPoint, CapturedSQ.Dir, CapturedSQ.DeltaMag, ChaosHitBuffer, CapturedSQ.OutputFlags.HitFlags, CapturedSQ.QueryFilterData, *CapturedSQ.FilterCallback)
240     Объявляет — const bool bHasBlockingHit = ChaosHitBuffer.HasBlockingHit();
241     Объявляет — const int32 NumHits = ChaosHitBuffer.GetNumHits();
242     Цикл — for (int32 Idx = 0; Idx < NumHits; ++Idx)
246     Выходит из ближайшего цикла или switch — break;
248   Ветка FSQCapture::ESQType::Sweep
250     Объявляет — ChaosInterface::FSQHitBuffer<ChaosInterface::FSweepHit> ChaosHitBuffer;
251     Объявляет — ISpatialAccelerationCollection<FAccelerationStructureHandle, FReal, 3>* Accelerator = nullptr;
252     Вызывает Serializer.GetChaosData()->UpdateExternalAccelerationStructure_External(Accelerator, Empty)
253     Объявляет — FChaosSQAccelerator SQAccelerator(*Accelerator);
254     Вызывает SQAccelerator.Sweep(*CapturedSQ.ChaosImplicitGeometry, CapturedSQ.StartTM, CapturedSQ.Dir, CapturedSQ.DeltaMag, ChaosHitBuffer, CapturedSQ.OutputFlags.HitFlags, CapturedSQ.QueryFilterData, *CapturedSQ.FilterCallback)
256     Объявляет — const bool bHasBlockingHit = ChaosHitBuffer.HasBlockingHit();
257     Объявляет — const int32 NumHits = ChaosHitBuffer.GetNumHits();
258     Цикл — for (int32 Idx = 0; Idx < NumHits; ++Idx)
260       Объявляет — ChaosInterface::FSweepHit& Hit = ChaosHitBuffer.GetHits()[Idx];
262       Если (!HadInitialOverlap(Hit))
264         Объявляет — const int32 FaceIdx = FindFaceIndex(Hit, CapturedSQ.Dir);
265         Обновляет bTestPassed операцией |= с (FaceIdx != INDEX_NONE)
269     Выходит из ближайшего цикла или switch — break;
271   Ветка FSQCapture::ESQType::Overlap
273     Объявляет — ChaosInterface::FSQHitBuffer<ChaosInterface::FOverlapHit> ChaosHitBuffer;
274     Объявляет — ISpatialAccelerationCollection<FAccelerationStructureHandle, FReal, 3>* Accelerator = nullptr;
275     Вызывает Serializer.GetChaosData()->UpdateExternalAccelerationStructure_External(Accelerator, Empty)
276     Объявляет — FChaosSQAccelerator SQAccelerator(*Accelerator);
277     Вызывает SQAccelerator.Overlap(*CapturedSQ.ChaosImplicitGeometry, CapturedSQ.StartTM, ChaosHitBuffer, CapturedSQ.QueryFilterData, *CapturedSQ.FilterCallback)
278     Выходит из ближайшего цикла или switch — break;
282 Возвращает bTestPassed
```

<a id="sym-1511607"></a>

## FillHitHelper

Source/Runtime/PhysicsCore/Public/SQVisitor.h, строка 30 · function

```
void FillHitHelper(TLocationHit & Hit,const Chaos::FReal Distance,const FVector & WorldPosition,const FVector & WorldNormal,int32 FaceIdx,bool bComputeMTD)
```

AST · строки 30–40

```
32 Если (std::is_base_of_v<ChaosInterface::FLocationHit, TLocationHit> || std::is_base_of_v<ChaosInterface::FPTLocationHit, TLocationHit>)
34   Записывает в Hit.Distance значение Distance
35   Записывает в Hit.WorldPosition значение WorldPosition
36   Записывает в Hit.WorldNormal значение WorldNormal
37   Записывает в Hit.Flags значение Distance > 0.f || bComputeMTD ? EHitFlags::Distance | EHitFlags::Normal | EHitFlags::Position : EHitFlags::Distance | EHitFlags::FaceIndex
38   Записывает в Hit.FaceIndex значение FaceIdx
```

<a id="sym-1511608"></a>

## TSQVisitor::TSQVisitor

Source/Runtime/PhysicsCore/Public/SQVisitor.h, строка 48 · function

```
TSQVisitor::TSQVisitor(const FVector & InStartPoint,const FVector & InDir,ChaosInterface::FSQHitBuffer<THitType> & InHitBuffer,EHitFlags InOutputFlags,const ChaosInterface::FSceneQueryCommonParams & InCommonParams)
```

AST · строки 48–64

```
50 Инициализирует — : StartPoint(InStartPoint) , Dir(InDir) , OutputFlags(InOutputFlags) , bAnyHit(false) , DebugParams(InCommonParams.DebugParams) , HitFaceNormal(Chaos::FVec3::ZeroVector) , HitBuffer(InHitBuffer) , QueryFlags(InCommonParams.Flags) , QueryFilterData(InCommonParams.FilterData) , QueryCallback(InCommonParams.GetQueryCallback()) , QueryCenter(StartTM.GetLocation())
62 Записывает в QueryGeomWorldBounds значение FAABB3(QueryCenter, QueryCenter)
63 Записывает в bAnyHit значение QueryFlags & FChaosQueryFlag::eANY_HIT
```

<a id="sym-1511609"></a>

## TSQVisitor::TSQVisitor

Source/Runtime/PhysicsCore/Public/SQVisitor.h, строка 68 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TSQVisitor::TSQVisitor(const FVector & InStartPoint,const FVector & InDir,ChaosInterface::FSQHitBuffer<THitType> & InHitBuffer,EHitFlags InOutputFlags,const ChaosInterface::FQueryFilterData & InQueryFilterData,ICollisionQueryFilterCallbackBase & InQueryCallback,const ChaosInterface::FQueryDebugParams & InDebugParams)
```

AST · строки 68–72

```
70 Инициализирует — : TSQVisitor(InStartPoint, InDir, InHitBuffer, InOutputFlags, ChaosInterface::FSceneQueryCommonParams(InQueryCallback, InQueryFilterData, InDebugParams))
71 Пустое тело функции.
```

<a id="sym-1511610"></a>

## TSQVisitor::TSQVisitor

Source/Runtime/PhysicsCore/Public/SQVisitor.h, строка 75 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS TSQVisitor::TSQVisitor(const FTransform & InStartTM,const FVector & InDir,ChaosInterface::FSQHitBuffer<THitType> & InHitBuffer,EHitFlags InOutputFlags,const QueryGeometryType & InQueryGeom,const FAABB3 & InQueryGeomWorldBounds,const ChaosInterface::FSceneQueryCommonParams & InCommonParams)
```

AST · строки 75–93

```
77 Инициализирует — : Dir(InDir) , OutputFlags(InOutputFlags) , bAnyHit(false) , DebugParams(InCommonParams.DebugParams) , HitFaceNormal(Chaos::FVec3::ZeroVector) , HitBuffer(InHitBuffer) , QueryFlags(InCommonParams.Flags) , QueryFilterData(InCommonParams.FilterData) , QueryGeom(&InQueryGeom) , QueryCallback(InCommonParams.GetQueryCallback()) , StartTM(InStartTM) , QueryGeomWorldBounds(InQueryGeomWorldBounds) , QueryCenter(InQueryGeomWorldBounds.Center())
91 Записывает в bAnyHit значение QueryFlags & FChaosQueryFlag::eANY_HIT
```

<a id="sym-1511611"></a>

## TSQVisitor::TSQVisitor

Source/Runtime/PhysicsCore/Public/SQVisitor.h, строка 97 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TSQVisitor::TSQVisitor(const FTransform & InStartTM,const FVector & InDir,ChaosInterface::FSQHitBuffer<THitType> & InHitBuffer,EHitFlags InOutputFlags,const ChaosInterface::FQueryFilterData & InQueryFilterData,ICollisionQueryFilterCallbackBase & InQueryCallback,const QueryGeometryType & InQueryGeom,const FAABB3 & InQueryGeomWorldBounds,const ChaosInterface::FQueryDebugParams & InDebugParams)
```

AST · строки 97–101

```
99 Инициализирует — : TSQVisitor(InStartTM, InDir, InHitBuffer, InOutputFlags, InQueryGeom, InQueryGeomWorldBounds, ChaosInterface::FSceneQueryCommonParams(InQueryCallback, InQueryFilterData, InDebugParams))
100 Пустое тело функции.
```

<a id="sym-1511612"></a>

## TSQVisitor::TSQVisitor

Source/Runtime/PhysicsCore/Public/SQVisitor.h, строка 104 · function

```
TSQVisitor::TSQVisitor(const FTransform & InStartTM,const FVector & InDir,ChaosInterface::FSQHitBuffer<THitType> & InHitBuffer,EHitFlags InOutputFlags,const ChaosInterface::FQueryFilterData & InQueryFilterData,ICollisionQueryFilterCallbackBase & InQueryCallback,const QueryGeometryType & InQueryGeom,const ChaosInterface::FQueryDebugParams & InDebugParams)
```

AST · строки 104–108

```
106 Инициализирует — : TSQVisitor(InStartTM, InDir, InHitBuffer, InOutputFlags, InQueryFilterData, InQueryCallback, InQueryGeom, InQueryGeom.CalculateTransformedBounds(InStartTM), InDebugParams)
107 Пустое тело функции.
```

<a id="sym-1511613"></a>

## TSQVisitor::TSQVisitor

Source/Runtime/PhysicsCore/Public/SQVisitor.h, строка 111 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS TSQVisitor::TSQVisitor(const FTransform & InWorldTM,ChaosInterface::FSQHitBuffer<THitType> & InHitBuffer,const QueryGeometryType & InQueryGeom,const FAABB3 & InQueryGeomWorldBounds,const ChaosInterface::FSceneQueryCommonParams & InCommonParams)
```

AST · строки 111–127

```
113 Инициализирует — : bAnyHit(false) , DebugParams(InCommonParams.DebugParams) , HitFaceNormal(Chaos::FVec3::ZeroVector) , HitBuffer(InHitBuffer) , QueryFlags(InCommonParams.Flags) , QueryFilterData(InCommonParams.FilterData) , QueryGeom(&InQueryGeom) , QueryCallback(InCommonParams.GetQueryCallback()) , StartTM(InWorldTM) , QueryGeomWorldBounds(InQueryGeomWorldBounds) , QueryCenter(InQueryGeomWorldBounds.Center())
125 Записывает в bAnyHit значение QueryFlags & FChaosQueryFlag::eANY_HIT
```

<a id="sym-1511614"></a>

## TSQVisitor::TSQVisitor

Source/Runtime/PhysicsCore/Public/SQVisitor.h, строка 131 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TSQVisitor::TSQVisitor(const FTransform & InWorldTM,ChaosInterface::FSQHitBuffer<THitType> & InHitBuffer,const ChaosInterface::FQueryFilterData & InQueryFilterData,ICollisionQueryFilterCallbackBase & InQueryCallback,const QueryGeometryType & InQueryGeom,const FAABB3 & InQueryGeomWorldBounds,const ChaosInterface::FQueryDebugParams & InDebugParams)
```

AST · строки 131–135

```
133 Инициализирует — : TSQVisitor(InWorldTM, InHitBuffer, InQueryGeom, InQueryGeomWorldBounds, ChaosInterface::FSceneQueryCommonParams(InQueryCallback, InQueryFilterData, InDebugParams))
134 Пустое тело функции.
```

<a id="sym-1511615"></a>

## TSQVisitor::TSQVisitor

Source/Runtime/PhysicsCore/Public/SQVisitor.h, строка 138 · function

```
TSQVisitor::TSQVisitor(const FTransform & InWorldTM,ChaosInterface::FSQHitBuffer<THitType> & InHitBuffer,const ChaosInterface::FQueryFilterData & InQueryFilterData,ICollisionQueryFilterCallbackBase & InQueryCallback,const QueryGeometryType & InQueryGeom,const ChaosInterface::FQueryDebugParams & InDebugParams)
```

AST · строки 138–142

```
140 Инициализирует — : TSQVisitor(InWorldTM, InHitBuffer, InQueryFilterData, InQueryCallback, InQueryGeom, InQueryGeom.CalculateTransformedBounds(InWorldTM), InDebugParams)
141 Пустое тело функции.
```

<a id="sym-1511616"></a>

## TSQVisitor::~TSQVisitor

Source/Runtime/PhysicsCore/Public/SQVisitor.h, строка 145 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS TSQVisitor::~TSQVisitor()
```

Явное объявление · строки 145–145

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1511617"></a>

## TSQVisitor::Raycast

Source/Runtime/PhysicsCore/Public/SQVisitor.h, строка 147 · function

```
bool TSQVisitor::Raycast(const Chaos::TSpatialVisitorData<TPayload> & Instance,Chaos::FQueryFastData & CurData)
```

AST · строки 147–150

```
149 Возвращает Visit<ESQType::Raycast>(Instance, &CurData)
```

<a id="sym-1511618"></a>

## TSQVisitor::Sweep

Source/Runtime/PhysicsCore/Public/SQVisitor.h, строка 152 · function

```
bool TSQVisitor::Sweep(const Chaos::TSpatialVisitorData<TPayload> & Instance,Chaos::FQueryFastData & CurData)
```

AST · строки 152–155

```
154 Возвращает Visit<ESQType::Sweep>(Instance, &CurData)
```

<a id="sym-1511619"></a>

## TSQVisitor::Overlap

Source/Runtime/PhysicsCore/Public/SQVisitor.h, строка 157 · function

```
bool TSQVisitor::Overlap(const Chaos::TSpatialVisitorData<TPayload> & Instance)
```

AST · строки 157–160

```
159 Возвращает Visit<ESQType::Overlap>(Instance, nullptr)
```

<a id="sym-1511620"></a>

## TSQVisitor::PrePreFilter

Source/Runtime/PhysicsCore/Public/SQVisitor.h, строка 162 · function

```
bool TSQVisitor::PrePreFilter(const TPayload & Payload) const
```

Возвращает результат Payload.PrePreFilter с аргументами QueryFilterData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает Payload.PrePreFilter(QueryFilterData)
```

<a id="sym-1511621"></a>

## TSQVisitor::GetQueryPayload

Source/Runtime/PhysicsCore/Public/SQVisitor.h, строка 168 · function

```
const void * TSQVisitor::GetQueryPayload() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 168–171

```
170 Возвращает nullptr
```

<a id="sym-1511622"></a>

## TSQVisitor::HasBlockingHit

Source/Runtime/PhysicsCore/Public/SQVisitor.h, строка 173 · function

```
bool TSQVisitor::HasBlockingHit() const
```

Возвращает результат HitBuffer.HasBlockingHit без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает HitBuffer.HasBlockingHit()
```

<a id="sym-1511623"></a>

## TSQVisitor::GetPayloadForThread

Source/Runtime/PhysicsCore/Public/SQVisitor.h, строка 187 · function

```
TGeometryType * TSQVisitor::GetPayloadForThread(const TPayload & Payload)
```

AST · строки 187–201

```
189 Если (bGTData)
191   Возвращает Payload.GetExternalGeometryParticle_ExternalThread()
193 Иначе
193   Если (TPayload::bHasPayloadOnInternalThread)
195     Возвращает Payload.GetGeometryParticleHandle_PhysicsThread()
197   Иначе
199     Возвращает nullptr
```

<a id="sym-1511624"></a>

## TSQVisitor::Visit

Source/Runtime/PhysicsCore/Public/SQVisitor.h, строка 204 · function

```
bool TSQVisitor::Visit(const Chaos::TSpatialVisitorData<TPayload> & Instance,Chaos::FQueryFastData * CurData)
```

AST · строки 204–476

```
207 Объявляет — TPayload Payload = Instance.Payload;
210 Объявляет — using namespace Chaos;
211 Объявляет — TGeometryType* GeometryParticle = GetPayloadForThread(Payload);
213 Если (!GeometryParticle)
217   Вызывает ensure(bGTData)
219   Возвращает true
223 Если (bGTData)
225   Если (!(GeometryParticle->UniqueIdx() == Payload.UniqueIdx()))
227     Вызывает UE_LOGF(LogChaos, Warning, "Query Dangling handle detected on game Thread. Payload Id: %d, Particle Id: %d", Payload.UniqueIdx().Idx, GeometryParticle->UniqueIdx().Idx)
228     Вызывает ensureMsgf(false, TEXT("Query dangling handle detected on game Thread. Payload Id: %d, Particle Id: %d"), Payload.UniqueIdx().Idx, GeometryParticle->UniqueIdx().Idx)
229     Возвращает true
232 Иначе
234   Если (GeometryParticle->GetHandleIdx() == INDEX_NONE || !(GeometryParticle->UniqueIdx() == Payload.UniqueIdx()))
236     Вызывает UE_LOGF(LogChaos, Warning, "Query Dangling handle detected on Physics Thread. Payload Id: %d, Particle Id: %d", Payload.UniqueIdx().Idx, GeometryParticle->UniqueIdx().Idx)
237     Вызывает ensureMsgf(false, TEXT("Query dangling handle detected on Physics Thread. Payload Id: %d, Particle Id: %d"), Payload.UniqueIdx().Idx, GeometryParticle->UniqueIdx().Idx)
238     Возвращает true
242 Объявляет — const FShapesArray& Shapes = GeometryParticle->ShapesArray();
244 Объявляет — const bool bTestShapeBounds = Shapes.Num() > 1;
245 Объявляет — bool bContinue = true;
247 Объявляет — const FRigidTransform3 ActorTM(GeometryParticle->GetX(), GeometryParticle->GetR());
249 Ветка препроцессора — #if CHAOS_DEBUG_DRAW
250   Объявляет — bool bAllShapesIgnoredInPrefilter = true;
251   Объявляет — bool bHitBufferIncreased = false;
254 Цикл — for (int32 ShapeIndex = 0; ShapeIndex < Shapes.Num(); ++ShapeIndex)
256   Объявляет — const TUniquePtr<FPerShapeData>& Shape = Shapes[ShapeIndex];
258   Объявляет — const FImplicitObject* Geom = Shape->GetGeometry();
260   Вызывает CVD_TRACE_SCOPED_SCENE_QUERY_VISIT_HELPER(EChaosVDSceneQueryVisitorType::NarrowPhase, ActorTM, Payload.UniqueIdx().Idx, ShapeIndex, CurData)
262   Если (bTestShapeBounds)
264     Объявляет — FAABB3 InflatedWorldBounds;
265     Если (SQ == ESQType::Raycast)
267       Записывает в InflatedWorldBounds значение Shape->GetWorldSpaceShapeBounds()
269     Иначе
272       Объявляет — const FVec3 WorldHalfExtent = QueryGeomWorldBounds.Extents() * 0.5f;
274       Записывает в InflatedWorldBounds значение FAABB3(Shape->GetWorldSpaceShapeBounds().Min() - WorldHalfExtent, Shape->GetWorldSpaceShapeBounds().Max() + WorldHalfExtent)
277     Если (SQ != ESQType::Overlap)
280       Объявляет — Chaos::FReal TmpTime, TmpExitTime;
281       Объявляет — const FVec3 InflatedBoundsTraceStart = SQ == ESQType::Raycast ? StartPoint : QueryGeomWorldBounds.Center();
282       Если (!InflatedWorldBounds.RaycastFast(InflatedBoundsTraceStart, CurData->Dir, CurData->InvDir, CurData->bParallel, CurData->CurrentLength, CurData->InvCurrentLength, TmpTime, TmpExitTime))
284         Вызывает CVD_SET_SQ_SHAPE_REJECT_REASON(EChaosVDSQVisitRejectReason::FailedFastBoundTest)
285         Переходит к следующей итерации — continue;
288     Иначе
290       Если (!InflatedWorldBounds.Contains(QueryCenter))
292         Вызывает CVD_SET_SQ_SHAPE_REJECT_REASON(EChaosVDSQVisitRejectReason::FailedFastBoundTest)
293         Переходит к следующей итерации — continue;
299   Объявляет — ECollisionQueryHitType HitType = QueryFlags & FChaosQueryFlag::ePREFILTER ? QueryCallback.PreFilter(QueryFilterData, *Shape, *GeometryParticle) : ECollisionQueryHitType::Block;
301   Если (HitType != ECollisionQueryHitType::None)
303     Ветка препроцессора — #if CHAOS_DEBUG_DRAW
304       Записывает в bAllShapesIgnoredInPrefilter значение false
308     Объявляет — THitType Hit;
309     Записывает в Hit.Actor значение GeometryParticle
310     Записывает в Hit.Shape значение Shape.Get()
312     Объявляет — bool bHit = false;
314     Объявляет — FVec3 WorldPosition{ 0.0f }, WorldNormal{0.0f};
315     Объявляет — Chaos::FReal Distance = 0;
316     Объявляет — int32 FaceIdx = INDEX_NONE;
317     Объявляет — FVec3 FaceNormal = FVec3::ZeroVector;
318     Объявляет — const bool bComputeMTD = !!((uint16)(OutputFlags.HitFlags & EHitFlags::MTD));
320     Если (SQ == ESQType::Raycast)
322       Объявляет — FVec3 LocalNormal;
323       Объявляет — FVec3 LocalPosition;
325       Объявляет — const FVec3 DirLocal = ActorTM.InverseTransformVectorNoScale(Dir);
326       Объявляет — const FVec3 StartLocal = ActorTM.InverseTransformPositionNoScale(StartPoint);
327       Записывает в bHit значение Geom->Raycast(StartLocal, DirLocal, CurData->CurrentLength, /*Thickness=*/0.0, Distance, LocalPosition, LocalNormal, FaceIdx)
328       Если (bHit)
330         Записывает в WorldPosition значение ActorTM.TransformPositionNoScale(LocalPosition)
331         Записывает в WorldNormal значение ActorTM.TransformVectorNoScale(LocalNormal)
334     Иначе
334       Если (SQ == ESQType::Sweep && ensure(QueryGeom))
336         Записывает в bHit значение SweepQuery(*Geom, ActorTM, *QueryGeom, StartTM, CurData->Dir, CurData->CurrentLength, Distance, WorldPosition, WorldNormal, FaceIdx, FaceNormal, 0.f, bComputeMTD)
338       Иначе
338         Если (SQ == ESQType::Overlap && ensure(QueryGeom))
340           Если (bComputeMTD)
342             Объявляет — FMTDInfo MTDInfo;
343             Записывает в bHit значение OverlapQuery(*Geom, ActorTM, *QueryGeom, StartTM, /*Thickness=*/0, &MTDInfo)
344             Если (bHit)
346               Записывает в WorldNormal значение MTDInfo.Normal
347               Записывает в WorldPosition значение MTDInfo.Position
348               Записывает в Distance значение -MTDInfo.Penetration
351           Иначе
353             Записывает в bHit значение OverlapQuery(*Geom, ActorTM, *QueryGeom, StartTM, /*Thickness=*/0)
357     Если (bHit)
361       Объявляет — bool bAcceptHit = true;
362       Если (SQ == ESQType::Sweep && std::is_same_v<THitType, ChaosInterface::FSweepHit>)
364         Объявляет — const THitType* CurrentHit = HitBuffer.GetCurrentHit();
365         Объявляет — bool bIsCoLocatedHit = false;
366         Если (FaceIdx != INDEX_NONE || !FaceNormal.IsNearlyZero())
368           Если (CurrentHit)
370             Объявляет — constexpr static FReal CoLocationEpsilon = 1e-6;
371             Объявляет — const FReal DistDelta = FMath::Abs(Distance - CurrentHit->Distance);
373             Если (DistDelta < CoLocationEpsilon && !HitFaceNormal.IsNearlyZero())
375               Записывает в bIsCoLocatedHit значение true
377               Объявляет — const FReal OldDot = FVec3::DotProduct(CurData->Dir, HitFaceNormal);
378               Объявляет — const FReal NewDot = FVec3::DotProduct(CurData->Dir, FaceNormal);
380               Если (NewDot < OldDot)
383                 Записывает в HitFaceNormal значение FaceNormal
385               Иначе
387                 Вызывает CVD_SET_SQ_SHAPE_REJECT_REASON(EChaosVDSQVisitRejectReason::ColocatedHitHasWorseNormal)
389                 Записывает в bAcceptHit значение false
394           Если (bAcceptHit)
397             Записывает в HitFaceNormal значение FaceNormal
403         Если (CurrentHit != nullptr && !bIsCoLocatedHit && CurrentHit->Distance < Distance)
405           Записывает в bAcceptHit значение false
409       Если (bAcceptHit)
411         Вызывает FillHitHelper(Hit, Distance, WorldPosition, WorldNormal, FaceIdx, bComputeMTD)
413         Если (std::is_base_of_v<ChaosInterface::FQueryHit, THitType> || std::is_base_of_v<ChaosInterface::FPTQueryHit, THitType>)
415           Записывает в Hit.FaceNormal значение HitFaceNormal
418         Записывает в HitType значение QueryFlags & FChaosQueryFlag::ePOSTFILTER ? QueryCallback.PostFilter(QueryFilterData, Hit) : HitType
420         Если (HitType != ECollisionQueryHitType::None)
423           Объявляет — const bool bBlocker = (HitType == ECollisionQueryHitType::Block || bAnyHit || HitBuffer.WantsSingleResult());
424           Вызывает HitBuffer.InsertHit(Hit, bBlocker)
426           Вызывает CVD_FILL_HIT_DATA_HELPER(Hit, HitType)
428           Ветка препроцессора — #if CHAOS_DEBUG_DRAW
429             Записывает в bHitBufferIncreased значение true
432           Если (bBlocker && SQ != ESQType::Overlap)
435             Вызывает CurData->SetLength(FMath::Max((FReal)0., Distance))
438             Если (CurData->CurrentLength == 0 && (SQ == ESQType::Raycast))
440               Записывает в bContinue значение false
441               Выходит из ближайшего цикла или switch — break;
445           Если (bAnyHit)
447             Записывает в bContinue значение false
448             Выходит из ближайшего цикла или switch — break;
451         Иначе
453           Вызывает CVD_SET_SQ_SHAPE_REJECT_REASON(EChaosVDSQVisitRejectReason::PostFilter)
457     Иначе
459       Вызывает CVD_SET_SQ_SHAPE_REJECT_REASON(EChaosVDSQVisitRejectReason::NoHit)
462   Иначе
464     Вызывает CVD_SET_SQ_SHAPE_REJECT_REASON(EChaosVDSQVisitRejectReason::PreFilter)
468 Ветка препроцессора — #if CHAOS_DEBUG_DRAW
469   Если (DebugParams.IsDebugQuery() && ChaosSQDrawDebugVisitorQueries)
471     Вызывает DebugDraw<SQ>(Instance, CurData, bAllShapesIgnoredInPrefilter, bHitBufferIncreased)
475 Возвращает bContinue
```

<a id="sym-1511625"></a>

## TSQVisitor::DebugDrawPayloadImpl

Source/Runtime/PhysicsCore/Public/SQVisitor.h, строка 480 · function

```
void TSQVisitor::DebugDrawPayloadImpl(const TPayload & Payload,const bool bExternal,const bool bHit,decltype(& TPayload::DebugDraw) )
```

Передаёт управление Payload.DebugDraw с аргументами bExternal, bHit. Сам вызов записан как отдельная инструкция.

AST · строки 480–483

```
482 Вызывает Payload.DebugDraw(bExternal, bHit)
```

<a id="sym-1511626"></a>

## TSQVisitor::DebugDrawPayloadImpl

Source/Runtime/PhysicsCore/Public/SQVisitor.h, строка 484 · function

```
void TSQVisitor::DebugDrawPayloadImpl(const TPayload & Payload,const bool bExternal,const bool bHit,...)
```

AST · строки 484–485

```
485 Пустое тело функции.
```

<a id="sym-1511627"></a>

## TSQVisitor::DebugDrawPayload

Source/Runtime/PhysicsCore/Public/SQVisitor.h, строка 486 · function

```
void TSQVisitor::DebugDrawPayload(const TPayload & Payload,const bool bExternal,const bool bHit)
```

Передаёт управление DebugDrawPayloadImpl с аргументами Payload, bExternal, bHit, 0. Сам вызов записан как отдельная инструкция.

AST · строки 486–489

```
488 Вызывает DebugDrawPayloadImpl(Payload, bExternal, bHit, 0)
```

<a id="sym-1511628"></a>

## TSQVisitor::DebugDraw

Source/Runtime/PhysicsCore/Public/SQVisitor.h, строка 492 · function

```
void TSQVisitor::DebugDraw(const Chaos::TSpatialVisitorData<TPayload> & Instance,const Chaos::FQueryFastData * CurData,const bool bPrefiltered,const bool bHit)
```

AST · строки 492–513

```
494 Если (SQ == ESQType::Raycast)
496   Объявляет — const FVector EndPoint = StartPoint + (Dir * CurData->CurrentLength);
497   Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugDirectionalArrow(StartPoint, EndPoint, 5.f, bHit ? FColor::Red : FColor::Green)
499 Иначе
499   Если (SQ == ESQType::Overlap)
501     Вызывает Chaos::DebugDraw::DrawShape(StartTM, QueryGeom, nullptr, bHit ? FColor::Red : FColor::Green, 0.0f)
504 Если (Instance.bHasBounds)
506   Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugBox(Instance.Bounds.Center(), Instance.Bounds.Extents(), FQuat::Identity, bHit ? FColor(100, 50, 50) : FColor(50, 100, 50), false, -1.f, 0, 0.f)
509 Если (!bPrefiltered)
511   Вызывает DebugDrawPayload(Instance.Payload, DebugParams.bExternalQuery, bHit)
```

<a id="sym-1511629"></a>

## TBPVisitor::TBPVisitor

Source/Runtime/PhysicsCore/Public/SQVisitor.h, строка 538 · function

```
TBPVisitor::TBPVisitor(const FTransform & InWorldTM,ChaosInterface::FSQHitBuffer<THitType> & InHitBuffer,const QueryGeometryType & InQueryGeom,const ChaosInterface::FSceneQueryCommonParams & InCommonParams)
```

AST · строки 538–551

```
540 Инициализирует — : HalfExtents(InQueryGeom.BoundingBox().Extents() * 0.5) , bAnyHit(false) , DebugParams(InCommonParams.DebugParams) , HitBuffer(InHitBuffer) , QueryFlags(InCommonParams.Flags) , QueryFilterData(InCommonParams.FilterData) , QueryGeom(&InQueryGeom) , QueryCallback(InCommonParams.GetQueryCallback()) , StartTM(InWorldTM)
550 Записывает в bAnyHit значение QueryFlags & FPhysicsQueryFlag::eANY_HIT
```

<a id="sym-1511630"></a>

## TBPVisitor::TBPVisitor

Source/Runtime/PhysicsCore/Public/SQVisitor.h, строка 555 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TBPVisitor::TBPVisitor(const FTransform & InWorldTM,ChaosInterface::FSQHitBuffer<THitType> & InHitBuffer,const ChaosInterface::FQueryFilterData & InQueryFilterData,ICollisionQueryFilterCallbackBase & InQueryCallback,const QueryGeometryType & InQueryGeom,const ChaosInterface::FQueryDebugParams & InDebugParams)
```

AST · строки 555–559

```
557 Инициализирует — : TBPVisitor(InWorldTM, InHitBuffer, InQueryGeom, ChaosInterface::FSceneQueryCommonParams(InQueryCallback, InQueryFilterData, InDebugParams))
558 Пустое тело функции.
```

<a id="sym-1511631"></a>

## TBPVisitor::~TBPVisitor

Source/Runtime/PhysicsCore/Public/SQVisitor.h, строка 562 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS TBPVisitor::~TBPVisitor()
```

Явное объявление · строки 562–562

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1511632"></a>

## TBPVisitor::Overlap

Source/Runtime/PhysicsCore/Public/SQVisitor.h, строка 564 · function

```
bool TBPVisitor::Overlap(const Chaos::TSpatialVisitorData<TPayload> & Instance)
```

AST · строки 564–567

```
566 Возвращает Visit<ESQType::Overlap>(Instance, nullptr)
```

<a id="sym-1511633"></a>

## TBPVisitor::Raycast

Source/Runtime/PhysicsCore/Public/SQVisitor.h, строка 569 · function

```
bool TBPVisitor::Raycast(const Chaos::TSpatialVisitorData<TPayload> & Instance,Chaos::FQueryFastData & CurData)
```

AST · строки 569–573

```
571 Вызывает ensure(false)
572 Возвращает false
```

<a id="sym-1511634"></a>

## TBPVisitor::Sweep

Source/Runtime/PhysicsCore/Public/SQVisitor.h, строка 575 · function

```
bool TBPVisitor::Sweep(const Chaos::TSpatialVisitorData<TPayload> & Instance,Chaos::FQueryFastData & CurData)
```

AST · строки 575–579

```
577 Вызывает ensure(false)
578 Возвращает false
```

<a id="sym-1511635"></a>

## TBPVisitor::PrePreFilter

Source/Runtime/PhysicsCore/Public/SQVisitor.h, строка 581 · function

```
bool TBPVisitor::PrePreFilter(const TPayload & Payload) const
```

Возвращает результат Payload.PrePreFilter с аргументами QueryFilterData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 581–584

```
583 Возвращает Payload.PrePreFilter(QueryFilterData)
```

<a id="sym-1511636"></a>

## TBPVisitor::GetQueryPayload

Source/Runtime/PhysicsCore/Public/SQVisitor.h, строка 587 · function

```
const void * TBPVisitor::GetQueryPayload() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 587–590

```
589 Возвращает nullptr
```

<a id="sym-1511637"></a>

## TBPVisitor::GetPayloadForThread

Source/Runtime/PhysicsCore/Public/SQVisitor.h, строка 601 · function

```
TGeometryType * TBPVisitor::GetPayloadForThread(const TPayload & Payload)
```

AST · строки 601–615

```
603 Если (bGTData)
605   Возвращает Payload.GetExternalGeometryParticle_ExternalThread()
607 Иначе
607   Если (TPayload::bHasPayloadOnInternalThread)
609     Возвращает Payload.GetGeometryParticleHandle_PhysicsThread()
611   Иначе
613     Возвращает nullptr
```

<a id="sym-1511638"></a>

## TBPVisitor::Visit

Source/Runtime/PhysicsCore/Public/SQVisitor.h, строка 618 · function

```
bool TBPVisitor::Visit(const Chaos::TSpatialVisitorData<TPayload> & Instance,Chaos::FQueryFastData * CurData)
```

AST · строки 618–663

```
620 Объявляет — bool bContinue = true;
621 Объявляет — TPayload Payload = Instance.Payload;
623 Объявляет — using namespace Chaos;
624 Объявляет — TGeometryType* GeometryParticle = GetPayloadForThread(Payload);
625 Если (!GeometryParticle)
629   Вызывает ensure(bGTData)
630   Возвращает true
632 Объявляет — const FShapesArray& Shapes = GeometryParticle->ShapesArray();
633 Объявляет — THitType Hit;
634 Записывает в Hit.Actor значение GeometryParticle
636 Цикл — for (int32 ShapeIndex = 0; ShapeIndex < Shapes.Num(); ++ShapeIndex)
638   Объявляет — const TUniquePtr<FPerShapeData>& Shape = Shapes[ShapeIndex];
640   Вызывает CVD_TRACE_SCOPED_SCENE_QUERY_VISIT_HELPER(EChaosVDSceneQueryVisitorType::BroadPhase, FTransform(GeometryParticle->GetR(), GeometryParticle->GetX()), Payload.UniqueIdx().Idx, ShapeIndex, CurData)
642   Объявляет — ECollisionQueryHitType HitType = QueryFlags & FPhysicsQueryFlag::ePREFILTER ? QueryCallback.PreFilter(QueryFilterData, *Shape, *GeometryParticle) : ECollisionQueryHitType::Block;
643   Если (HitType != ECollisionQueryHitType::None)
645     Объявляет — const bool bBlocker = (HitType == ECollisionQueryHitType::Block || bAnyHit || HitBuffer.WantsSingleResult());
646     Записывает в Hit.Shape значение Shape.Get()
647     Вызывает HitBuffer.InsertHit(Hit, bBlocker)
649     Вызывает CVD_FILL_HIT_DATA_HELPER(Hit, HitType)
651     Если (bAnyHit)
653       Записывает в bContinue значение false
655     Выходит из ближайшего цикла или switch — break;
657   Иначе
659     Вызывает CVD_SET_SQ_SHAPE_REJECT_REASON(EChaosVDSQVisitRejectReason::PreFilter)
662 Возвращает bContinue
```

<a id="sym-1511639"></a>

## SweepHelper

Source/Runtime/PhysicsCore/Public/SQVisitor.h, строка 681 · function

```
void SweepHelper(const QueryGeomType & QueryGeom,const Chaos::ISpatialAcceleration<TPayload,Chaos::FReal,3> & SpatialAcceleration,const FTransform & StartTM,const FVector & Dir,const float DeltaMagnitude,ChaosInterface::FSQHitBuffer<TSweepHit> & HitBuffer,EHitFlags OutputFlags,const ChaosInterface::FSceneQueryCommonParams & InCommonParams)
```

AST · строки 681–702

```
683 Объявляет — using namespace Chaos;
684 Объявляет — using namespace ChaosInterface;
686 Объявляет — const FAABB3 Bounds = QueryGeom.CalculateTransformedBounds(StartTM);
688 Объявляет — const bool bIsValid = !Bounds.Min().ContainsNaN() && !Bounds.Max().ContainsNaN();
689 Если (ensure(bIsValid))
691   Объявляет — TSQVisitor<QueryGeomType, TPayload, TSweepHit, std::is_same<TSweepHit, FSweepHit>::value> SweepVisitor(StartTM, Dir, HitBuffer, OutputFlags, QueryGeom, Bounds, InCommonParams);
693   Вызывает HitBuffer.IncFlushCount()
697   Объявляет — const FVector HalfExtents = Bounds.Extents() * 0.5f;
698   Вызывает SpatialAcceleration.Sweep(Bounds.GetCenter(), Dir, DeltaMagnitude, HalfExtents, SweepVisitor)
700   Вызывает HitBuffer.DecFlushCount()
```

<a id="sym-1511640"></a>

## OverlapHelper

Source/Runtime/PhysicsCore/Public/SQVisitor.h, строка 706 · function

```
void OverlapHelper(const QueryGeomType & QueryGeom,const Chaos::ISpatialAcceleration<TPayload,Chaos::FReal,3> & SpatialAcceleration,const FTransform & GeomPose,ChaosInterface::FSQHitBuffer<TOverlapHit> & HitBuffer,const ChaosInterface::FSceneQueryCommonParams & InCommonParams)
```

AST · строки 706–733

```
708 Объявляет — using namespace Chaos;
709 Объявляет — using namespace ChaosInterface;
711 Объявляет — const FAABB3 Bounds = QueryGeom.CalculateTransformedBounds(GeomPose);
713 Объявляет — const bool bIsValid = !Bounds.Min().ContainsNaN() && !Bounds.Max().ContainsNaN();
714 Если (ensure(bIsValid))
716   Вызывает HitBuffer.IncFlushCount()
718   Объявляет — bool bSkipNarrowPhase = InCommonParams.Flags & FPhysicsQueryFlag::eSKIPNARROWPHASE;
720   Объявляет — constexpr bool bGTData = std::is_same<TOverlapHit, FOverlapHit>::value;
721   Если (bSkipNarrowPhase)
723     Объявляет — TBPVisitor<QueryGeomType, TPayload, TOverlapHit, bGTData> OverlapVisitor(GeomPose, HitBuffer, QueryGeom, InCommonParams);
724     Вызывает SpatialAcceleration.Overlap(Bounds, OverlapVisitor)
726   Иначе
728     Объявляет — TSQVisitor<QueryGeomType, TPayload, TOverlapHit, bGTData> OverlapVisitor(GeomPose, HitBuffer, QueryGeom, Bounds, InCommonParams);
729     Вызывает SpatialAcceleration.Overlap(Bounds, OverlapVisitor)
731   Вызывает HitBuffer.DecFlushCount()
```

<a id="sym-1511641"></a>

## SweepHelper

Source/Runtime/PhysicsCore/Public/SQVisitor.h, строка 738 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void SweepHelper(const QueryGeomType & QueryGeom,const Chaos::ISpatialAcceleration<TPayload,Chaos::FReal,3> & SpatialAcceleration,const FTransform & StartTM,const FVector & Dir,const float DeltaMagnitude,ChaosInterface::FSQHitBuffer<TSweepHit> & HitBuffer,EHitFlags OutputFlags,const ChaosInterface::FQueryFilterData & QueryFilterData,ICollisionQueryFilterCallbackBase & QueryCallback,const ChaosInterface::FQueryDebugParams & DebugParams)
```

AST · строки 738–742

```
740 Объявляет — const ChaosInterface::FSceneQueryCommonParams CommonParams(QueryCallback, QueryFilterData, DebugParams);
741 Вызывает SweepHelper(QueryGeom, SpatialAcceleration, StartTM, Dir, DeltaMagnitude, HitBuffer, OutputFlags, CommonParams)
```

<a id="sym-1511642"></a>

## OverlapHelper

Source/Runtime/PhysicsCore/Public/SQVisitor.h, строка 746 · function

```
void OverlapHelper(const QueryGeomType & QueryGeom,const Chaos::ISpatialAcceleration<TPayload,Chaos::FReal,3> & SpatialAcceleration,const FTransform & GeomPose,ChaosInterface::FSQHitBuffer<TOverlapHit> & HitBuffer,const ChaosInterface::FQueryFilterData & QueryFilterData,ICollisionQueryFilterCallbackBase & QueryCallback,const ChaosInterface::FQueryDebugParams & DebugParams)
```

AST · строки 746–750

```
748 Объявляет — const ChaosInterface::FSceneQueryCommonParams CommonParams(QueryCallback, QueryFilterData, DebugParams);
749 Вызывает OverlapHelper(QueryGeom, SpatialAcceleration, GeomPose, HitBuffer, CommonParams)
```

<a id="sym-1511643"></a>

## ChaosInterface::FSceneQueryCommonParams::FSceneQueryCommonParams

Source/Runtime/PhysicsCore/Public/SceneQueryCommonParams.h, строка 17 · prototype

```
ChaosInterface::FSceneQueryCommonParams::FSceneQueryCommonParams(ICollisionQueryFilterCallback & InQueryCallback)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511001)

<a id="sym-1511644"></a>

## ChaosInterface::FSceneQueryCommonParams::FSceneQueryCommonParams

Source/Runtime/PhysicsCore/Public/SceneQueryCommonParams.h, строка 18 · prototype

```
ChaosInterface::FSceneQueryCommonParams::FSceneQueryCommonParams(ICollisionQueryFilterCallback & InQueryCallback,const FQueryFilterData & InFilterData,FChaosQueryFlags InFlags,const FQueryDebugParams & InDebugParams={})
```

[Разбор связанной реализации](symbols-1512.md#sym-1511002)

<a id="sym-1511645"></a>

## ChaosInterface::FSceneQueryCommonParams::FSceneQueryCommonParams

Source/Runtime/PhysicsCore/Public/SceneQueryCommonParams.h, строка 19 · prototype

```
ChaosInterface::FSceneQueryCommonParams::FSceneQueryCommonParams(ICollisionQueryFilterCallback & InQueryCallback,const FQueryFilterData & InFilterData,EQueryFlags InFlags,const FQueryDebugParams & InDebugParams={})
```

[Разбор связанной реализации](symbols-1512.md#sym-1511003)

<a id="sym-1511646"></a>

## ChaosInterface::FSceneQueryCommonParams::FSceneQueryCommonParams

Source/Runtime/PhysicsCore/Public/SceneQueryCommonParams.h, строка 23 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_INTERNAL ChaosInterface::FSceneQueryCommonParams::FSceneQueryCommonParams(ICollisionQueryFilterCallback & InQueryCallback,const FChaosQueryFilterData & InFilterData,const FQueryDebugParams & InDebugParams={})
```

Комментарий исходника

```
Temporary constructor for deprecated code.
```

<a id="sym-1511647"></a>

## ChaosInterface::FSceneQueryCommonParams::GetQueryCallback

Source/Runtime/PhysicsCore/Public/SceneQueryCommonParams.h, строка 26 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS ICollisionQueryFilterCallback & ChaosInterface::FSceneQueryCommonParams::GetQueryCallback() const
```

[Разбор связанной реализации](symbols-1512.md#sym-1511005)

<a id="sym-1511648"></a>

## __anon4475ac210111::GetCurrentLocalClockCorrectionSeconds

Source/Runtime/PlatformThirdPartyHelpers/PosixShim/Private/PosixShimDefault.cpp, строка 14 · function

```
std::atomic<time_t> & __anon4475ac210111::GetCurrentLocalClockCorrectionSeconds()
```

Границы Ctags · строки 14–18

```
16 Объявляет — static std::atomic<time_t> LocalClockCorrectionSeconds(0);
17 Возвращает LocalClockCorrectionSeconds
```

<a id="sym-1511649"></a>

## SetPosixShimUTCServerTime

Source/Runtime/PlatformThirdPartyHelpers/PosixShim/Private/PosixShimDefault.cpp, строка 21 · function

```
void SetPosixShimUTCServerTime(const FDateTime UTCServerTime)
```

AST · строки 21–27

```
23 Объявляет — const time_t LocalUtcTimeSeconds = time(nullptr);
24 Объявляет — const time_t LocalClockCorrectionAmountSeconds = UTCServerTime.ToUnixTimestamp() - LocalUtcTimeSeconds;
26 Вызывает GetCurrentLocalClockCorrectionSeconds().store(LocalClockCorrectionAmountSeconds)
```

<a id="sym-1511650"></a>

## UE_epoch_time_offset

Source/Runtime/PlatformThirdPartyHelpers/PosixShim/Private/PosixShimDefault.cpp, строка 29 · function

```
time_t UE_epoch_time_offset()
```

AST · строки 29–32

```
31 Возвращает GetCurrentLocalClockCorrectionSeconds().load()
```

<a id="sym-1511651"></a>

## FPosixShimModule::StartupModule

Source/Runtime/PlatformThirdPartyHelpers/PosixShim/Private/PosixShimModule.cpp, строка 10 · prototype

```
void FPosixShimModule::StartupModule()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511654)

Комментарий исходника

```
IModuleInterface Interface
```

<a id="sym-1511652"></a>

## FPosixShimModule::ShutdownModule

Source/Runtime/PlatformThirdPartyHelpers/PosixShim/Private/PosixShimModule.cpp, строка 11 · prototype

```
void FPosixShimModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511655)

<a id="sym-1511653"></a>

## IMPLEMENT_MODULE

Source/Runtime/PlatformThirdPartyHelpers/PosixShim/Private/PosixShimModule.cpp, строка 14 · prototype

```
IMPLEMENT_MODULE(FPosixShimModule,PosixShim)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1511654"></a>

## FPosixShimModule::StartupModule

Source/Runtime/PlatformThirdPartyHelpers/PosixShim/Private/PosixShimModule.cpp, строка 16 · function

```
void FPosixShimModule::StartupModule()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-1511655"></a>

## FPosixShimModule::ShutdownModule

Source/Runtime/PlatformThirdPartyHelpers/PosixShim/Private/PosixShimModule.cpp, строка 20 · function

```
void FPosixShimModule::ShutdownModule()
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-1511656"></a>

## SetPosixShimUTCServerTime

Source/Runtime/PlatformThirdPartyHelpers/PosixShim/Public/PosixShim.h, строка 15 · prototype

```
void SetPosixShimUTCServerTime(const FDateTime UTCServerTime)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511649)

Комментарий исходника

```
Sets the current UTC server time.  This value should be set from a trusted-to-be-roughly-correct source, and
should be updated from time to time.

@param UTCServerTime The new server time
```

<a id="sym-1511657"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Portal/LauncherCheck/Private/LauncherCheckModule.cpp, строка 24 · prototype

```
DEFINE_LOG_CATEGORY(LogLauncherCheck)
```

[Одноимённые определения макроса](macros.md#macro-422)

Комментарий исходника

```
Log categories for LauncherCheck module
```

<a id="sym-1511658"></a>

## FLauncherCheckModule::IsEnabled

Source/Runtime/Portal/LauncherCheck/Private/LauncherCheckModule.cpp, строка 39 · function

```
bool FLauncherCheckModule::IsEnabled() const
```

AST · строки 39–42

```
41 Возвращает FParse::Param(FCommandLine::Get(), TEXT("NoEpicPortal")) == false && FParse::Param(FCommandLine::Get(), TEXT("q")) == false
```

<a id="sym-1511659"></a>

## FLauncherCheckModule::WasRanFromLauncher

Source/Runtime/Portal/LauncherCheck/Private/LauncherCheckModule.cpp, строка 48 · function

```
bool FLauncherCheckModule::WasRanFromLauncher() const
```

AST · строки 48–53

```
52 Возвращает !IsEnabled() || FParse::Param(FCommandLine::Get(), TEXT("EpicPortal"))
```

<a id="sym-1511660"></a>

## FLauncherCheckModule::RunLauncher

Source/Runtime/Portal/LauncherCheck/Private/LauncherCheckModule.cpp, строка 55 · function

```
bool FLauncherCheckModule::RunLauncher(ELauncherAction Action,FString Payload=FString ()) const
```

AST · строки 55–88

```
57 Объявляет — ILauncherPlatform* LauncherPlatform = FLauncherPlatformModule::Get();
58 Если (LauncherPlatform != nullptr)
61   Объявляет — FOpenLauncherOptions LauncherOptions;
62   Записывает в LauncherOptions.LauncherRelativeUrl значение TEXT("apps")
63   Обновляет LauncherOptions.LauncherRelativeUrl операцией /= с FLauncherMisc::GetEncodedExePath()
64   Выбор ветви — switch (Action)
66     Ветка ELauncherAction::AppLaunch
67       Обновляет LauncherOptions.LauncherRelativeUrl операцией += с TEXT("?action=launch")
68       Выходит из ближайшего цикла или switch — break;
69     Ветка ELauncherAction::AppUpdateCheck
70       Обновляет LauncherOptions.LauncherRelativeUrl операцией += с TEXT("?action=updatecheck")
71       Выходит из ближайшего цикла или switch — break;
72     Ветка ELauncherAction::AppInstaller
73       Обновляет LauncherOptions.LauncherRelativeUrl операцией += с TEXT("?action=installer")
74       Выходит из ближайшего цикла или switch — break;
75     Ветка ELauncherAction::AppVerifyInstallation
76       Обновляет LauncherOptions.LauncherRelativeUrl операцией += с TEXT("?action=verify")
77       Выходит из ближайшего цикла или switch — break;
78   Операция — ;
81   Если (Payload.StartsWith(TEXT("%26")))
83     Вызывает LauncherOptions.LauncherRelativeUrl.Append(MoveTemp(Payload))
85   Возвращает LauncherPlatform->OpenLauncher(LauncherOptions)
87 Возвращает false
```

<a id="sym-1511661"></a>

## FLauncherCheckModule::StartupModule

Source/Runtime/Portal/LauncherCheck/Private/LauncherCheckModule.cpp, строка 94 · function

```
void FLauncherCheckModule::StartupModule()
```

Передаёт управление FLauncherPlatformModule::Get без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает FLauncherPlatformModule::Get()
```

<a id="sym-1511662"></a>

## FLauncherCheckModule::ShutdownModule

Source/Runtime/Portal/LauncherCheck/Private/LauncherCheckModule.cpp, строка 99 · function

```
void FLauncherCheckModule::ShutdownModule()
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-1511663"></a>

## FLauncherCheckModule::WasRanFromLauncher

Source/Runtime/Portal/LauncherCheck/Private/LauncherCheckModule.cpp, строка 111 · function

```
bool FLauncherCheckModule::WasRanFromLauncher() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 111–114

```
113 Возвращает true
```

<a id="sym-1511664"></a>

## FLauncherCheckModule::RunLauncher

Source/Runtime/Portal/LauncherCheck/Private/LauncherCheckModule.cpp, строка 116 · function

```
bool FLauncherCheckModule::RunLauncher(ELauncherAction Action,FString Payload=FString ()) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 116–119

```
118 Возвращает false
```

<a id="sym-1511665"></a>

## IMPLEMENT_MODULE

Source/Runtime/Portal/LauncherCheck/Private/LauncherCheckModule.cpp, строка 125 · prototype

```
IMPLEMENT_MODULE(FLauncherCheckModule,LauncherCheck)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1511666"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Portal/LauncherCheck/Public/ILauncherCheckModule.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLauncherCheck,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Log categories
```

<a id="sym-1511667"></a>

## ILauncherCheckModule::Get

Source/Runtime/Portal/LauncherCheck/Public/ILauncherCheckModule.h, строка 39 · function

```
ILauncherCheckModule & ILauncherCheckModule::Get()
```

Границы Ctags · строки 39–42

```
41 Возвращает FModuleManager::LoadModuleChecked<ILauncherCheckModule>("LauncherCheck")
```

<a id="sym-1511668"></a>

## ILauncherCheckModule::WasRanFromLauncher

Source/Runtime/Portal/LauncherCheck/Public/ILauncherCheckModule.h, строка 49 · prototype

```
bool ILauncherCheckModule::WasRanFromLauncher() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511669"></a>

## ILauncherCheckModule::RunLauncher

Source/Runtime/Portal/LauncherCheck/Public/ILauncherCheckModule.h, строка 58 · prototype

```
bool ILauncherCheckModule::RunLauncher(ELauncherAction Action,FString Payload=FString ()) const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511670"></a>

## ILauncherCheckModule::~ILauncherCheckModule

Source/Runtime/Portal/LauncherCheck/Public/ILauncherCheckModule.h, строка 63 · prototype

```
ILauncherCheckModule::~ILauncherCheckModule()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1511671"></a>

## FLauncherMisc::GetEncodedExePath

Source/Runtime/Portal/LauncherPlatform/Private/ILauncherPlatform.cpp, строка 9 · function

```
FString FLauncherMisc::GetEncodedExePath()
```

AST · строки 9–34

```
11 Объявляет — FString EncodedExePath;
13 Объявляет — static const TCHAR* Delims[] = { TEXT("/") };
14 Объявляет — static const int32 NumDelims = UE_ARRAY_COUNT(Delims);
17 Объявляет — FString ExePath = FPlatformProcess::BaseDir();
20 Записывает в ExePath значение FPaths::ConvertRelativePathToFull(ExePath)
21 Вызывает ExePath.ReplaceInline(TEXT("\\"), TEXT("/"))
24 Объявляет — TArray<FString> ExeFolders;
25 Вызывает ExePath.ParseIntoArray(ExeFolders, Delims, NumDelims)
26 Перебор — for (const FString& ExeFolder : ExeFolders)
28   Обновляет EncodedExePath операцией /= с FPlatformHttp::UrlEncode(ExeFolder)
31 Обновляет EncodedExePath операцией /= с TEXT("")
33 Возвращает EncodedExePath
```

<a id="sym-1511672"></a>

## IMPLEMENT_MODULE

Source/Runtime/Portal/LauncherPlatform/Private/LauncherPlatformModule.cpp, строка 12 · prototype

```
IMPLEMENT_MODULE(FLauncherPlatformModule,LauncherPlatform)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1511673"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Portal/LauncherPlatform/Private/LauncherPlatformModule.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(LogLauncherPlatform)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1511674"></a>

## FLauncherPlatformModule::StartupModule

Source/Runtime/Portal/LauncherPlatform/Private/LauncherPlatformModule.cpp, строка 15 · function

```
void FLauncherPlatformModule::StartupModule()
```

AST · строки 15–18

```
17 Записывает в LauncherPlatform значение new FLauncherPlatform()
```

<a id="sym-1511675"></a>

## FLauncherPlatformModule::ShutdownModule

Source/Runtime/Portal/LauncherPlatform/Private/LauncherPlatformModule.cpp, строка 20 · function

```
void FLauncherPlatformModule::ShutdownModule()
```

AST · строки 20–27

```
22 Если (LauncherPlatform != NULL)
24   Операция — delete LauncherPlatform
25   Записывает в LauncherPlatform значение NULL
```

<a id="sym-1511676"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Portal/LauncherPlatform/Private/LauncherPlatformPrivatePCH.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLauncherPlatform,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1511677"></a>

## FLauncherPlatformLinux::CanOpenLauncher

Source/Runtime/Portal/LauncherPlatform/Private/Linux/LauncherPlatformLinux.cpp, строка 5 · function

```
bool FLauncherPlatformLinux::CanOpenLauncher(bool Install)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 5–9

```
8 Возвращает false
```

<a id="sym-1511678"></a>

## FLauncherPlatformLinux::OpenLauncher

Source/Runtime/Portal/LauncherPlatform/Private/Linux/LauncherPlatformLinux.cpp, строка 11 · function

```
bool FLauncherPlatformLinux::OpenLauncher(const FOpenLauncherOptions & Options)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 11–15

```
14 Возвращает true
```

<a id="sym-1511679"></a>

## FLauncherPlatformLinux::CanOpenLauncher

Source/Runtime/Portal/LauncherPlatform/Private/Linux/LauncherPlatformLinux.h, строка 12 · prototype

```
bool FLauncherPlatformLinux::CanOpenLauncher(bool Install)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511677)

Комментарий исходника

```
ILauncherPlatform Implementation
```

<a id="sym-1511680"></a>

## FLauncherPlatformLinux::OpenLauncher

Source/Runtime/Portal/LauncherPlatform/Private/Linux/LauncherPlatformLinux.h, строка 13 · prototype

```
bool FLauncherPlatformLinux::OpenLauncher(const FOpenLauncherOptions & Options)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511678)

<a id="sym-1511681"></a>

## FLauncherPlatformMac::CanOpenLauncher

Source/Runtime/Portal/LauncherPlatform/Private/Mac/LauncherPlatformMac.cpp, строка 8 · function

```
bool FLauncherPlatformMac::CanOpenLauncher(bool Install)
```

AST · строки 8–12

```
10 Объявляет — FString Path;
11 Возвращает IsLauncherInstalled() || (Install && GetLauncherInstallerPath(Path))
```

<a id="sym-1511682"></a>

## FLauncherPlatformMac::OpenLauncher

Source/Runtime/Portal/LauncherPlatform/Private/Mac/LauncherPlatformMac.cpp, строка 14 · function

```
bool FLauncherPlatformMac::OpenLauncher(const FOpenLauncherOptions & Options)
```

AST с фрагментами · строки 14–53

```
16 Объявляет — FString LauncherUriRequest = Options.GetLauncherUriRequest();
19 Объявляет — NSArray* RunningLaunchers = [NSRunningApplication runningApplicationsWithBundleIdentifier: @"com.epicgames.EpicGamesLauncher"];
20 Если ([RunningLaunchers count] == 0)
22   Обновляет RunningLaunchers операцией = [NSRunningApplication runningApplicationsWithBundleIdentifier: @ с "com.epicgames.UnrealEngineLauncher"
25 Если ([RunningLaunchers count] > 0)
27   Объявляет — NSRunningApplication* Launcher = [RunningLaunchers objectAtIndex: 0];
28   Если ( !Launcher.hidden || Options.bInstall )
30     Фрагмент с неоднозначным синтаксисом — [Launcher activateWithOptions : NSApplicationActivateAllWindows]
30     Операция — ;
31     Объявляет — FString Error;
32     Вызывает FPlatformProcess::LaunchURL(*LauncherUriRequest, nullptr, &Error)
34   Возвращает true
37 Если (IsLauncherInstalled())
39   Объявляет — FString Error;
40   Вызывает FPlatformProcess::LaunchURL(*LauncherUriRequest, nullptr, &Error)
41   Возвращает true
45 Объявляет — FString InstallerPath;
46 Если (GetLauncherInstallerPath(InstallerPath))
48   Вызывает FPlatformProcess::LaunchFileInDefaultExternalApplication(*InstallerPath)
49   Возвращает true
52 Возвращает false
```

<a id="sym-1511683"></a>

## FLauncherPlatformMac::IsLauncherInstalled

Source/Runtime/Portal/LauncherPlatform/Private/Mac/LauncherPlatformMac.cpp, строка 55 · function

```
bool FLauncherPlatformMac::IsLauncherInstalled() const
```

AST с фрагментами · строки 55–66

```
58 Объявляет — NSWorkspace* Workspace = [NSWorkspace sharedWorkspace]; NSURL* Path = [Workspace URLForApplicationWithBundleIdentifier:@"com.epicgames.EpicGamesLauncher"];
60 Если ( Path )
62   Возвращает true
65 Возвращает false
```

<a id="sym-1511684"></a>

## FLauncherPlatformMac::GetLauncherInstallerPath

Source/Runtime/Portal/LauncherPlatform/Private/Mac/LauncherPlatformMac.cpp, строка 68 · function

```
bool FLauncherPlatformMac::GetLauncherInstallerPath(FString & OutInstallerPath) const
```

AST · строки 68–84

```
71 Объявляет — FString InstallerPath = FPaths::ConvertRelativePathToFull(FPaths::Combine(*FPaths::EngineDir(), TEXT("Extras/UnrealEngineLauncher/EpicGamesLauncher.dmg")));
72 Если (FPaths::FileExists(InstallerPath))
74   Записывает в OutInstallerPath значение InstallerPath
75   Возвращает true
77 Записывает в InstallerPath значение FPaths::ConvertRelativePathToFull(FPaths::Combine(*FPaths::EngineDir(), TEXT("Extras/UnrealEngineLauncher/UnrealEngine.dmg")))
78 Если (FPaths::FileExists(InstallerPath))
80   Записывает в OutInstallerPath значение InstallerPath
81   Возвращает true
83 Возвращает false
```

<a id="sym-1511685"></a>

## FLauncherPlatformMac::CanOpenLauncher

Source/Runtime/Portal/LauncherPlatform/Private/Mac/LauncherPlatformMac.h, строка 12 · prototype

```
bool FLauncherPlatformMac::CanOpenLauncher(bool Install)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511681)

Комментарий исходника

```
ILauncherPlatform Implementation
```

<a id="sym-1511686"></a>

## FLauncherPlatformMac::OpenLauncher

Source/Runtime/Portal/LauncherPlatform/Private/Mac/LauncherPlatformMac.h, строка 13 · prototype

```
bool FLauncherPlatformMac::OpenLauncher(const FOpenLauncherOptions & Options)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511682)

<a id="sym-1511687"></a>

## FLauncherPlatformMac::IsLauncherInstalled

Source/Runtime/Portal/LauncherPlatform/Private/Mac/LauncherPlatformMac.h, строка 16 · prototype

```
bool FLauncherPlatformMac::IsLauncherInstalled() const
```

[Разбор связанной реализации](symbols-1512.md#sym-1511683)

<a id="sym-1511688"></a>

## FLauncherPlatformMac::GetLauncherInstallerPath

Source/Runtime/Portal/LauncherPlatform/Private/Mac/LauncherPlatformMac.h, строка 17 · prototype

```
bool FLauncherPlatformMac::GetLauncherInstallerPath(FString & OutInstallerPath) const
```

[Разбор связанной реализации](symbols-1512.md#sym-1511684)

<a id="sym-1511689"></a>

## FLauncherPlatformWindows::CanOpenLauncher

Source/Runtime/Portal/LauncherPlatform/Private/Windows/LauncherPlatformWindows.cpp, строка 9 · function

```
bool FLauncherPlatformWindows::CanOpenLauncher(bool Install)
```

AST · строки 9–14

```
12 Объявляет — FString Path;
13 Возвращает IsLauncherInstalled() || (Install && GetLauncherInstallerPath(Path))
```

<a id="sym-1511690"></a>

## FLauncherPlatformWindows::OpenLauncher

Source/Runtime/Portal/LauncherPlatform/Private/Windows/LauncherPlatformWindows.cpp, строка 16 · function

```
bool FLauncherPlatformWindows::OpenLauncher(const FOpenLauncherOptions & Options)
```

AST · строки 16–40

```
19 Объявляет — FString InstallerPath;
20 Если (IsLauncherInstalled())
22   Объявляет — FString LauncherUriRequest = Options.GetLauncherUriRequest();
24   Объявляет — FString Error;
25   Вызывает FPlatformProcess::LaunchURL(*LauncherUriRequest, nullptr, &Error)
26   Если (!Error.IsEmpty())
28     Вызывает UE_LOGF(LogLauncherPlatform, Warning, "FPlatformProcess::LaunchURL had an error: %ls", *Error)
30   Возвращает true
33 Иначе
33   Если (Options.bInstall && GetLauncherInstallerPath(InstallerPath))
35     Вызывает FPlatformProcess::LaunchFileInDefaultExternalApplication(*InstallerPath)
36     Возвращает true
39 Возвращает false
```

<a id="sym-1511691"></a>

## FLauncherPlatformWindows::IsLauncherInstalled

Source/Runtime/Portal/LauncherPlatform/Private/Windows/LauncherPlatformWindows.cpp, строка 42 · function

```
bool FLauncherPlatformWindows::IsLauncherInstalled() const
```

AST · строки 42–54

```
44 Объявляет — bool bRes = false;
46 Объявляет — HKEY hKey;
47 Если (RegOpenKeyEx(HKEY_CLASSES_ROOT, TEXT("com.epicgames.launcher"), 0, KEY_READ, &hKey) == ERROR_SUCCESS)
49   Вызывает RegCloseKey(hKey)
50   Записывает в bRes значение true
53 Возвращает bRes
```

<a id="sym-1511692"></a>

## FLauncherPlatformWindows::GetLauncherInstallerPath

Source/Runtime/Portal/LauncherPlatform/Private/Windows/LauncherPlatformWindows.cpp, строка 56 · function

```
bool FLauncherPlatformWindows::GetLauncherInstallerPath(FString & OutInstallerPath)
```

AST · строки 56–66

```
58 Объявляет — FString InstallerPath = FPaths::ConvertRelativePathToFull(FPaths::Combine(*FPaths::EngineDir(), TEXT("Extras/UnrealEngineLauncher/EpicGamesLauncherInstaller.msi")));
59 Если (FPaths::FileExists(InstallerPath))
61   Записывает в OutInstallerPath значение InstallerPath
62   Возвращает true
65 Возвращает false
```

<a id="sym-1511693"></a>

## FLauncherPlatformWindows::CanOpenLauncher

Source/Runtime/Portal/LauncherPlatform/Private/Windows/LauncherPlatformWindows.h, строка 12 · prototype

```
bool FLauncherPlatformWindows::CanOpenLauncher(bool Install)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511689)

Комментарий исходника

```
ILauncherPlatform Implementation
```

<a id="sym-1511694"></a>

## FLauncherPlatformWindows::OpenLauncher

Source/Runtime/Portal/LauncherPlatform/Private/Windows/LauncherPlatformWindows.h, строка 13 · prototype

```
bool FLauncherPlatformWindows::OpenLauncher(const FOpenLauncherOptions & Options)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511690)

<a id="sym-1511695"></a>

## FLauncherPlatformWindows::IsLauncherInstalled

Source/Runtime/Portal/LauncherPlatform/Private/Windows/LauncherPlatformWindows.h, строка 16 · prototype

```
bool FLauncherPlatformWindows::IsLauncherInstalled() const
```

[Разбор связанной реализации](symbols-1512.md#sym-1511691)

<a id="sym-1511696"></a>

## FLauncherPlatformWindows::GetLauncherInstallerPath

Source/Runtime/Portal/LauncherPlatform/Private/Windows/LauncherPlatformWindows.h, строка 17 · prototype

```
bool FLauncherPlatformWindows::GetLauncherInstallerPath(FString & OutInstallerPath)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511692)

<a id="sym-1511697"></a>

## FOpenLauncherOptions::FOpenLauncherOptions

Source/Runtime/Portal/LauncherPlatform/Public/ILauncherPlatform.h, строка 10 · function

```
FOpenLauncherOptions::FOpenLauncherOptions()
```

AST · строки 10–10

```
10 Пустое тело функции.
```

<a id="sym-1511698"></a>

## FOpenLauncherOptions::FOpenLauncherOptions

Source/Runtime/Portal/LauncherPlatform/Public/ILauncherPlatform.h, строка 12 · function

```
FOpenLauncherOptions::FOpenLauncherOptions(FString InLauncherRelativeUrl)
```

AST · строки 12–19

```
13 Инициализирует — : LauncherRelativeUrl(InLauncherRelativeUrl)
15 Если ( !LauncherRelativeUrl.IsEmpty() )
17   Записывает в bSilent значение false
```

<a id="sym-1511699"></a>

## FOpenLauncherOptions::FOpenLauncherOptions

Source/Runtime/Portal/LauncherPlatform/Public/ILauncherPlatform.h, строка 21 · function

```
FOpenLauncherOptions::FOpenLauncherOptions(bool DoInstall,FString InLauncherRelativeUrl)
```

AST · строки 21–29

```
22 Инициализирует — : bInstall(DoInstall) , LauncherRelativeUrl(InLauncherRelativeUrl)
25 Если ( !LauncherRelativeUrl.IsEmpty() || bInstall )
27   Записывает в bSilent значение false
```

<a id="sym-1511700"></a>

## FOpenLauncherOptions::GetLauncherUriRequest

Source/Runtime/Portal/LauncherPlatform/Public/ILauncherPlatform.h, строка 31 · function

```
FString FOpenLauncherOptions::GetLauncherUriRequest() const
```

AST · строки 31–71

```
33 Объявляет — FString LauncherUriRequest;
34 Объявляет — int RunningAppTimeout = 60;
36 Вызывает GConfig->GetInt(TEXT("LauncherPlatform"), TEXT("RunningAppTimeout"), RunningAppTimeout, GEngineIni)
38 Если ( LauncherRelativeUrl.IsEmpty() )
40   Записывает в LauncherUriRequest значение TEXT("com.epicgames.launcher:")
42 Иначе
44   Записывает в LauncherUriRequest значение FString::Printf(TEXT("com.epicgames.launcher://%s"), *LauncherRelativeUrl)
48 Если (LauncherUriRequest.Contains("?"))
50   Обновляет LauncherUriRequest операцией += с TEXT("&")
52 Иначе
54   Обновляет LauncherUriRequest операцией += с TEXT("?")
56 Обновляет LauncherUriRequest операцией += с FString::Printf(TEXT("runningapptimeout=%d"), RunningAppTimeout)
59 Если ( bSilent )
61   Обновляет LauncherUriRequest операцией += с TEXT("&silent=true")
65 Если (!Action.IsEmpty())
67   Обновляет LauncherUriRequest операцией += с FString::Printf(TEXT("&action=%s"), *Action)
70 Возвращает LauncherUriRequest
```

<a id="sym-1511701"></a>

## ILauncherPlatform::~ILauncherPlatform

Source/Runtime/Portal/LauncherPlatform/Public/ILauncherPlatform.h, строка 86 · prototype

```
ILauncherPlatform::~ILauncherPlatform()
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1511702"></a>

## ILauncherPlatform::CanOpenLauncher

Source/Runtime/Portal/LauncherPlatform/Public/ILauncherPlatform.h, строка 94 · prototype

```
bool ILauncherPlatform::CanOpenLauncher(bool Install)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511703"></a>

## ILauncherPlatform::OpenLauncher

Source/Runtime/Portal/LauncherPlatform/Public/ILauncherPlatform.h, строка 104 · prototype

```
bool ILauncherPlatform::OpenLauncher(const FOpenLauncherOptions & Options)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511704"></a>

## FLauncherMisc::GetEncodedExePath

Source/Runtime/Portal/LauncherPlatform/Public/ILauncherPlatform.h, строка 111 · prototype

```
FString FLauncherMisc::GetEncodedExePath()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511671)

Комментарий исходника

```
Return url encoded full path of currently running executable.
```

<a id="sym-1511705"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Portal/LauncherPlatform/Public/LauncherPlatformModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLauncherPlatform,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1511706"></a>

## FLauncherPlatformModule::StartupModule

Source/Runtime/Portal/LauncherPlatform/Public/LauncherPlatformModule.h, строка 13 · prototype

```
void FLauncherPlatformModule::StartupModule()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511674)

<a id="sym-1511707"></a>

## FLauncherPlatformModule::ShutdownModule

Source/Runtime/Portal/LauncherPlatform/Public/LauncherPlatformModule.h, строка 14 · prototype

```
void FLauncherPlatformModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511675)

<a id="sym-1511708"></a>

## FLauncherPlatformModule::Get

Source/Runtime/Portal/LauncherPlatform/Public/LauncherPlatformModule.h, строка 16 · function

```
ILauncherPlatform * FLauncherPlatformModule::Get()
```

AST · строки 16–20

```
18 Объявляет — FLauncherPlatformModule& LauncherPlatformModule = FModuleManager::Get().LoadModuleChecked<FLauncherPlatformModule>("LauncherPlatform");
19 Возвращает LauncherPlatformModule.GetSingleton()
```

<a id="sym-1511709"></a>

## FLauncherPlatformModule::GetSingleton

Source/Runtime/Portal/LauncherPlatform/Public/LauncherPlatformModule.h, строка 23 · function

```
ILauncherPlatform * FLauncherPlatformModule::GetSingleton() const
```

AST · строки 23–23

```
23 Возвращает LauncherPlatform
```

<a id="sym-1511710"></a>

## FPortalMessagesModule::StartupModule

Source/Runtime/Portal/Messages/Private/PortalMessagesModule.cpp, строка 17 · function

```
void FPortalMessagesModule::StartupModule()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1511711"></a>

## FPortalMessagesModule::ShutdownModule

Source/Runtime/Portal/Messages/Private/PortalMessagesModule.cpp, строка 18 · function

```
void FPortalMessagesModule::ShutdownModule()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-1511712"></a>

## FPortalMessagesModule::SupportsDynamicReloading

Source/Runtime/Portal/Messages/Private/PortalMessagesModule.cpp, строка 20 · function

```
bool FPortalMessagesModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–23

```
22 Возвращает true
```

<a id="sym-1511713"></a>

## IMPLEMENT_MODULE

Source/Runtime/Portal/Messages/Private/PortalMessagesModule.cpp, строка 27 · prototype

```
IMPLEMENT_MODULE(FPortalMessagesModule,PortalMessages)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1511714"></a>

## FPortalApplicationWindowNavigateToRequest::GENERATED_USTRUCT_BODY

Source/Runtime/Portal/Messages/Public/PortalApplicationWindowMessages.h, строка 13 · prototype

```
FPortalApplicationWindowNavigateToRequest::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1511715"></a>

## FPortalApplicationWindowNavigateToRequest::FPortalApplicationWindowNavigateToRequest

Source/Runtime/Portal/Messages/Public/PortalApplicationWindowMessages.h, строка 18 · function

```
FPortalApplicationWindowNavigateToRequest::FPortalApplicationWindowNavigateToRequest()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-1511716"></a>

## FPortalApplicationWindowNavigateToRequest::FPortalApplicationWindowNavigateToRequest

Source/Runtime/Portal/Messages/Public/PortalApplicationWindowMessages.h, строка 19 · function

```
FPortalApplicationWindowNavigateToRequest::FPortalApplicationWindowNavigateToRequest(const FString & InUrl)
```

AST · строки 19–21

```
20 Инициализирует — : Url(InUrl)
21 Пустое тело функции.
```

<a id="sym-1511717"></a>

## FPortalApplicationWindowNavigateToResponse::GENERATED_USTRUCT_BODY

Source/Runtime/Portal/Messages/Public/PortalApplicationWindowMessages.h, строка 29 · prototype

```
FPortalApplicationWindowNavigateToResponse::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1511718"></a>

## FPortalApplicationWindowNavigateToResponse::FPortalApplicationWindowNavigateToResponse

Source/Runtime/Portal/Messages/Public/PortalApplicationWindowMessages.h, строка 34 · function

```
FPortalApplicationWindowNavigateToResponse::FPortalApplicationWindowNavigateToResponse()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1511719"></a>

## FPortalApplicationWindowNavigateToResponse::FPortalApplicationWindowNavigateToResponse

Source/Runtime/Portal/Messages/Public/PortalApplicationWindowMessages.h, строка 35 · function

```
FPortalApplicationWindowNavigateToResponse::FPortalApplicationWindowNavigateToResponse(bool InResult)
```

AST · строки 35–37

```
36 Инициализирует — : Result(InResult)
37 Пустое тело функции.
```

<a id="sym-1511720"></a>

## FPortalPackageInstallerInstallRequest::GENERATED_USTRUCT_BODY

Source/Runtime/Portal/Messages/Public/PortalPackageInstallerMessages.h, строка 16 · prototype

```
FPortalPackageInstallerInstallRequest::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1511721"></a>

## FPortalPackageInstallerInstallRequest::FPortalPackageInstallerInstallRequest

Source/Runtime/Portal/Messages/Public/PortalPackageInstallerMessages.h, строка 27 · function

```
FPortalPackageInstallerInstallRequest::FPortalPackageInstallerInstallRequest()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1511722"></a>

## FPortalPackageInstallerInstallRequest::FPortalPackageInstallerInstallRequest

Source/Runtime/Portal/Messages/Public/PortalPackageInstallerMessages.h, строка 28 · function

```
FPortalPackageInstallerInstallRequest::FPortalPackageInstallerInstallRequest(const FString & InAppName,const FString & InBuildLabel,const FString & InDestinationPath)
```

AST · строки 28–32

```
29 Инициализирует — : AppName(InAppName) , BuildLabel(InBuildLabel) , DestinationPath(InDestinationPath)
32 Пустое тело функции.
```

<a id="sym-1511723"></a>

## FPortalPackageInstallerInstallResponse::GENERATED_USTRUCT_BODY

Source/Runtime/Portal/Messages/Public/PortalPackageInstallerMessages.h, строка 40 · prototype

```
FPortalPackageInstallerInstallResponse::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1511724"></a>

## FPortalPackageInstallerInstallResponse::FPortalPackageInstallerInstallResponse

Source/Runtime/Portal/Messages/Public/PortalPackageInstallerMessages.h, строка 45 · function

```
FPortalPackageInstallerInstallResponse::FPortalPackageInstallerInstallResponse()
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1511725"></a>

## FPortalPackageInstallerInstallResponse::FPortalPackageInstallerInstallResponse

Source/Runtime/Portal/Messages/Public/PortalPackageInstallerMessages.h, строка 46 · function

```
FPortalPackageInstallerInstallResponse::FPortalPackageInstallerInstallResponse(bool InResult)
```

AST · строки 46–48

```
47 Инициализирует — : Result(InResult)
48 Пустое тело функции.
```

<a id="sym-1511726"></a>

## FPortalPackageInstallerUninstallRequest::GENERATED_USTRUCT_BODY

Source/Runtime/Portal/Messages/Public/PortalPackageInstallerMessages.h, строка 56 · prototype

```
FPortalPackageInstallerUninstallRequest::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1511727"></a>

## FPortalPackageInstallerUninstallRequest::FPortalPackageInstallerUninstallRequest

Source/Runtime/Portal/Messages/Public/PortalPackageInstallerMessages.h, строка 70 · function

```
FPortalPackageInstallerUninstallRequest::FPortalPackageInstallerUninstallRequest()
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-1511728"></a>

## FPortalPackageInstallerUninstallRequest::FPortalPackageInstallerUninstallRequest

Source/Runtime/Portal/Messages/Public/PortalPackageInstallerMessages.h, строка 71 · function

```
FPortalPackageInstallerUninstallRequest::FPortalPackageInstallerUninstallRequest(const FString & InAppName,const FString & InBuildLabel,const FString & InInstallationPath,bool InRemoveUserFiles)
```

AST · строки 71–76

```
72 Инициализирует — : AppName(InAppName) , BuildLabel(InBuildLabel) , InstallationPath(InInstallationPath) , RemoveUserFiles(InRemoveUserFiles)
76 Пустое тело функции.
```

<a id="sym-1511729"></a>

## FPortalPackageInstallerUninstallResponse::GENERATED_USTRUCT_BODY

Source/Runtime/Portal/Messages/Public/PortalPackageInstallerMessages.h, строка 84 · prototype

```
FPortalPackageInstallerUninstallResponse::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1511730"></a>

## FPortalPackageInstallerUninstallResponse::FPortalPackageInstallerUninstallResponse

Source/Runtime/Portal/Messages/Public/PortalPackageInstallerMessages.h, строка 89 · function

```
FPortalPackageInstallerUninstallResponse::FPortalPackageInstallerUninstallResponse()
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-1511731"></a>

## FPortalPackageInstallerUninstallResponse::FPortalPackageInstallerUninstallResponse

Source/Runtime/Portal/Messages/Public/PortalPackageInstallerMessages.h, строка 90 · function

```
FPortalPackageInstallerUninstallResponse::FPortalPackageInstallerUninstallResponse(bool InResult)
```

AST · строки 90–92

```
91 Инициализирует — : Result(InResult)
92 Пустое тело функции.
```

<a id="sym-1511732"></a>

## FPortalUserLoginPromptUserForSignInRequest::FPortalUserLoginPromptUserForSignInRequest

Source/Runtime/Portal/Messages/Public/PortalUserLoginMessages.h, строка 15 · function

```
GENERATED_USTRUCT_BODY () FPortalUserLoginPromptUserForSignInRequest::FPortalUserLoginPromptUserForSignInRequest()
```

AST · строки 15–16

```
16 Пустое тело функции.
```

<a id="sym-1511733"></a>

## FPortalUserLoginPromptUserForSignInResponse::GENERATED_USTRUCT_BODY

Source/Runtime/Portal/Messages/Public/PortalUserLoginMessages.h, строка 24 · prototype

```
FPortalUserLoginPromptUserForSignInResponse::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1511734"></a>

## FPortalUserLoginPromptUserForSignInResponse::FPortalUserLoginPromptUserForSignInResponse

Source/Runtime/Portal/Messages/Public/PortalUserLoginMessages.h, строка 29 · function

```
FPortalUserLoginPromptUserForSignInResponse::FPortalUserLoginPromptUserForSignInResponse()
```

AST · строки 29–31

```
30 Инициализирует — : Result(false)
31 Пустое тело функции.
```

<a id="sym-1511735"></a>

## FPortalUserLoginPromptUserForSignInResponse::FPortalUserLoginPromptUserForSignInResponse

Source/Runtime/Portal/Messages/Public/PortalUserLoginMessages.h, строка 33 · function

```
FPortalUserLoginPromptUserForSignInResponse::FPortalUserLoginPromptUserForSignInResponse(bool InResult)
```

AST · строки 33–35

```
34 Инициализирует — : Result(InResult)
35 Пустое тело функции.
```

<a id="sym-1511736"></a>

## FPortalUserGetUserDetailsRequest::FPortalUserGetUserDetailsRequest

Source/Runtime/Portal/Messages/Public/PortalUserMessages.h, строка 16 · function

```
GENERATED_USTRUCT_BODY () FPortalUserGetUserDetailsRequest::FPortalUserGetUserDetailsRequest()
```

AST · строки 16–17

```
17 Пустое тело функции.
```

<a id="sym-1511737"></a>

## FPortalUserGetUserDetailsResponse::GENERATED_USTRUCT_BODY

Source/Runtime/Portal/Messages/Public/PortalUserMessages.h, строка 25 · prototype

```
FPortalUserGetUserDetailsResponse::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1511738"></a>

## FPortalUserGetUserDetailsResponse::FPortalUserGetUserDetailsResponse

Source/Runtime/Portal/Messages/Public/PortalUserMessages.h, строка 30 · function

```
FPortalUserGetUserDetailsResponse::FPortalUserGetUserDetailsResponse()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1511739"></a>

## FPortalUserGetUserDetailsResponse::FPortalUserGetUserDetailsResponse

Source/Runtime/Portal/Messages/Public/PortalUserMessages.h, строка 31 · function

```
FPortalUserGetUserDetailsResponse::FPortalUserGetUserDetailsResponse(const FPortalUserDetails & InResult)
```

AST · строки 31–33

```
32 Инициализирует — : Result(InResult)
33 Пустое тело функции.
```

<a id="sym-1511740"></a>

## FPortalUserIsEntitledToItemRequest::GENERATED_USTRUCT_BODY

Source/Runtime/Portal/Messages/Public/PortalUserMessages.h, строка 42 · prototype

```
FPortalUserIsEntitledToItemRequest::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1511741"></a>

## FPortalUserIsEntitledToItemRequest::FPortalUserIsEntitledToItemRequest

Source/Runtime/Portal/Messages/Public/PortalUserMessages.h, строка 50 · function

```
FPortalUserIsEntitledToItemRequest::FPortalUserIsEntitledToItemRequest()
```

AST · строки 50–51

```
51 Пустое тело функции.
```

<a id="sym-1511742"></a>

## FPortalUserIsEntitledToItemRequest::FPortalUserIsEntitledToItemRequest

Source/Runtime/Portal/Messages/Public/PortalUserMessages.h, строка 53 · function

```
FPortalUserIsEntitledToItemRequest::FPortalUserIsEntitledToItemRequest(const FString & InItemId,EEntitlementCacheLevelRequest InCacheLevel)
```

AST · строки 53–58

```
56 Инициализирует — : ItemId(InItemId) , CacheLevel(InCacheLevel)
58 Пустое тело функции.
```

<a id="sym-1511743"></a>

## FPortalUserIsEntitledToItemResponse::GENERATED_USTRUCT_BODY

Source/Runtime/Portal/Messages/Public/PortalUserMessages.h, строка 65 · prototype

```
FPortalUserIsEntitledToItemResponse::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1511744"></a>

## FPortalUserIsEntitledToItemResponse::FPortalUserIsEntitledToItemResponse

Source/Runtime/Portal/Messages/Public/PortalUserMessages.h, строка 70 · function

```
FPortalUserIsEntitledToItemResponse::FPortalUserIsEntitledToItemResponse()
```

AST · строки 70–71

```
71 Пустое тело функции.
```

<a id="sym-1511745"></a>

## FPortalUserIsEntitledToItemResponse::FPortalUserIsEntitledToItemResponse

Source/Runtime/Portal/Messages/Public/PortalUserMessages.h, строка 73 · function

```
FPortalUserIsEntitledToItemResponse::FPortalUserIsEntitledToItemResponse(const FPortalUserIsEntitledToItemResult & InResult)
```

AST · строки 73–75

```
74 Инициализирует — : Result(InResult)
75 Пустое тело функции.
```

<a id="sym-1511746"></a>

## FPortalUserLoginProxy::~FPortalUserLoginProxy

Source/Runtime/Portal/Proxies/Private/Account/PortalUserLoginProxy.cpp, строка 12 · function

```
FPortalUserLoginProxy::~FPortalUserLoginProxy()
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-1511747"></a>

## FPortalUserLoginProxy::IsAvailable

Source/Runtime/Portal/Proxies/Private/Account/PortalUserLoginProxy.cpp, строка 14 · function

```
bool FPortalUserLoginProxy::IsAvailable() const
```

Возвращает результат RpcClient->IsConnected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает RpcClient->IsConnected()
```

<a id="sym-1511748"></a>

## FPortalUserLoginProxy::PromptUserForSignIn

Source/Runtime/Portal/Proxies/Private/Account/PortalUserLoginProxy.cpp, строка 21 · function

```
TAsyncResult<bool> FPortalUserLoginProxy::PromptUserForSignIn()
```

AST · строки 21–24

```
23 Возвращает RpcClient->Call<FPortalUserLoginPromptUserForSignIn>()
```

<a id="sym-1511749"></a>

## FPortalUserLoginProxy::FPortalUserLoginProxy

Source/Runtime/Portal/Proxies/Private/Account/PortalUserLoginProxy.cpp, строка 29 · function

```
FPortalUserLoginProxy::FPortalUserLoginProxy(const TSharedRef<IMessageRpcClient> & InRpcClient)
```

AST · строки 29–31

```
30 Инициализирует — : RpcClient(InRpcClient)
31 Пустое тело функции.
```

<a id="sym-1511750"></a>

## FPortalUserLoginProxyFactory::Create

Source/Runtime/Portal/Proxies/Private/Account/PortalUserLoginProxy.cpp, строка 41 · function

```
TSharedRef<IPortalService> FPortalUserLoginProxyFactory::Create(const TSharedRef<IMessageRpcClient> & RpcClient)
```

AST · строки 41–44

```
43 Возвращает MakeShareable(new FPortalUserLoginProxy(RpcClient))
```

<a id="sym-1511751"></a>

## FPortalUserLoginProxyFactory::Create

Source/Runtime/Portal/Proxies/Private/Account/PortalUserLoginProxy.h, строка 11 · prototype

```
TSharedRef<IPortalService> FPortalUserLoginProxyFactory::Create(const TSharedRef<IMessageRpcClient> & RpcClient)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511750)

<a id="sym-1511752"></a>

## FPortalUserProxy::~FPortalUserProxy

Source/Runtime/Portal/Proxies/Private/Account/PortalUserProxy.cpp, строка 12 · function

```
FPortalUserProxy::~FPortalUserProxy()
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-1511753"></a>

## FPortalUserProxy::IsAvailable

Source/Runtime/Portal/Proxies/Private/Account/PortalUserProxy.cpp, строка 14 · function

```
bool FPortalUserProxy::IsAvailable() const
```

Возвращает результат RpcClient->IsConnected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает RpcClient->IsConnected()
```

<a id="sym-1511754"></a>

## FPortalUserProxy::GetUserDetails

Source/Runtime/Portal/Proxies/Private/Account/PortalUserProxy.cpp, строка 21 · function

```
TAsyncResult<FPortalUserDetails> FPortalUserProxy::GetUserDetails()
```

AST · строки 21–24

```
23 Возвращает RpcClient->Call<FPortalUserGetUserDetails>()
```

<a id="sym-1511755"></a>

## FPortalUserProxy::IsEntitledToItem

Source/Runtime/Portal/Proxies/Private/Account/PortalUserProxy.cpp, строка 26 · function

```
TAsyncResult<FPortalUserIsEntitledToItemResult> FPortalUserProxy::IsEntitledToItem(const FString & ItemId,EEntitlementCacheLevelRequest CacheLevel)
```

AST · строки 26–29

```
28 Возвращает RpcClient->Call<FPortalUserIsEntitledToItem>(ItemId, CacheLevel)
```

<a id="sym-1511756"></a>

## FPortalUserProxy::FPortalUserProxy

Source/Runtime/Portal/Proxies/Private/Account/PortalUserProxy.cpp, строка 33 · function

```
FPortalUserProxy::FPortalUserProxy(const TSharedRef<IMessageRpcClient> & InRpcClient)
```

AST · строки 33–35

```
34 Инициализирует — : RpcClient(InRpcClient)
35 Пустое тело функции.
```

<a id="sym-1511757"></a>

## FPortalUserProxyFactory::Create

Source/Runtime/Portal/Proxies/Private/Account/PortalUserProxy.cpp, строка 44 · function

```
TSharedRef<IPortalService> FPortalUserProxyFactory::Create(const TSharedRef<IMessageRpcClient> & RpcClient)
```

AST · строки 44–47

```
46 Возвращает MakeShareable(new FPortalUserProxy(RpcClient))
```

<a id="sym-1511758"></a>

## FPortalUserProxyFactory::Create

Source/Runtime/Portal/Proxies/Private/Account/PortalUserProxy.h, строка 11 · prototype

```
TSharedRef<IPortalService> FPortalUserProxyFactory::Create(const TSharedRef<IMessageRpcClient> & RpcClient)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511757)

<a id="sym-1511759"></a>

## FPortalApplicationWindowProxy::~FPortalApplicationWindowProxy

Source/Runtime/Portal/Proxies/Private/Application/PortalApplicationWindowProxy.cpp, строка 12 · function

```
FPortalApplicationWindowProxy::~FPortalApplicationWindowProxy()
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-1511760"></a>

## FPortalApplicationWindowProxy::IsAvailable

Source/Runtime/Portal/Proxies/Private/Application/PortalApplicationWindowProxy.cpp, строка 14 · function

```
bool FPortalApplicationWindowProxy::IsAvailable() const
```

Возвращает результат RpcClient->IsConnected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает RpcClient->IsConnected()
```

<a id="sym-1511761"></a>

## FPortalApplicationWindowProxy::NavigateTo

Source/Runtime/Portal/Proxies/Private/Application/PortalApplicationWindowProxy.cpp, строка 21 · function

```
TAsyncResult<bool> FPortalApplicationWindowProxy::NavigateTo(const FString & Url)
```

AST · строки 21–24

```
23 Возвращает RpcClient->Call<FPortalApplicationWindowNavigateTo>(Url)
```

<a id="sym-1511762"></a>

## FPortalApplicationWindowProxy::FPortalApplicationWindowProxy

Source/Runtime/Portal/Proxies/Private/Application/PortalApplicationWindowProxy.cpp, строка 28 · function

```
FPortalApplicationWindowProxy::FPortalApplicationWindowProxy(const TSharedRef<IMessageRpcClient> & InRpcClient)
```

AST · строки 28–30

```
29 Инициализирует — : RpcClient(InRpcClient)
30 Пустое тело функции.
```

<a id="sym-1511763"></a>

## FPortalApplicationWindowProxyFactory::Create

Source/Runtime/Portal/Proxies/Private/Application/PortalApplicationWindowProxy.cpp, строка 40 · function

```
TSharedRef<IPortalService> FPortalApplicationWindowProxyFactory::Create(const TSharedRef<IMessageRpcClient> & RpcClient)
```

AST · строки 40–43

```
42 Возвращает MakeShareable(new FPortalApplicationWindowProxy(RpcClient))
```

<a id="sym-1511764"></a>

## FPortalApplicationWindowProxyFactory::Create

Source/Runtime/Portal/Proxies/Private/Application/PortalApplicationWindowProxy.h, строка 11 · prototype

```
TSharedRef<IPortalService> FPortalApplicationWindowProxyFactory::Create(const TSharedRef<IMessageRpcClient> & RpcClient)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511763)

<a id="sym-1511765"></a>

## FPortalPackageInstallerProxy::FPortalPackageInstallerProxy

Source/Runtime/Portal/Proxies/Private/Package/PortalPackageInstallerProxy.h, строка 15 · function

```
FPortalPackageInstallerProxy::FPortalPackageInstallerProxy(const TSharedRef<IMessageRpcClient> & InRpc)
```

AST · строки 15–17

```
16 Инициализирует — : RpcClient(InRpc)
17 Пустое тело функции.
```

<a id="sym-1511766"></a>

## FPortalPackageInstallerProxy::~FPortalPackageInstallerProxy

Source/Runtime/Portal/Proxies/Private/Package/PortalPackageInstallerProxy.h, строка 19 · prototype

```
FPortalPackageInstallerProxy::~FPortalPackageInstallerProxy()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1511767"></a>

## FPortalPackageInstallerProxy::Install

Source/Runtime/Portal/Proxies/Private/Package/PortalPackageInstallerProxy.h, строка 23 · function

```
TAsyncResult<bool> FPortalPackageInstallerProxy::Install(const FString & Path,const FString & AppName,const FString & BuildLabel)
```

AST · строки 23–26

```
25 Возвращает RpcClient->Call<FPortalPackageInstallerInstall>(Path, AppName, BuildLabel)
```

<a id="sym-1511768"></a>

## FPortalPackageInstallerProxy::Uninstall

Source/Runtime/Portal/Proxies/Private/Package/PortalPackageInstallerProxy.h, строка 28 · function

```
TAsyncResult<bool> FPortalPackageInstallerProxy::Uninstall(const FString & Path,const FString & AppName,const FString & BuildLabel,bool RemoveUserFiles)
```

AST · строки 28–31

```
30 Возвращает RpcClient->Call<FPortalPackageInstallerUninstall>(Path, AppName, BuildLabel, RemoveUserFiles)
```

<a id="sym-1511769"></a>

## FPortalProxiesModule::StartupModule

Source/Runtime/Portal/Proxies/Private/PortalProxiesModule.cpp, строка 28 · function

```
void FPortalProxiesModule::StartupModule()
```

AST · строки 28–33

```
30 Вызывает ApplicationWindow_SupportedServiceNames.Add(TNameOf<IPortalApplicationWindow>::GetName())
31 Вызывает PortalUser_SupportedServiceNames.Add(TNameOf<IPortalUser>::GetName())
32 Вызывает PortalUserLogin_SupportedServiceNames.Add(TNameOf<IPortalUserLogin>::GetName())
```

<a id="sym-1511770"></a>

## FPortalProxiesModule::ShutdownModule

Source/Runtime/Portal/Proxies/Private/PortalProxiesModule.cpp, строка 34 · function

```
void FPortalProxiesModule::ShutdownModule()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1511771"></a>

## FPortalProxiesModule::SupportsDynamicReloading

Source/Runtime/Portal/Proxies/Private/PortalProxiesModule.cpp, строка 36 · function

```
bool FPortalProxiesModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–39

```
38 Возвращает false
```

<a id="sym-1511772"></a>

## FPortalProxiesModule::GetService

Source/Runtime/Portal/Proxies/Private/PortalProxiesModule.cpp, строка 45 · function

```
TSharedPtr<IPortalService> FPortalProxiesModule::GetService(const FString & ServiceName,const TSharedRef<FTypeContainer> & Dependencies)
```

AST · строки 45–70

```
47 Объявляет — TSharedPtr<IMessageRpcClient> RpcClient = Dependencies->GetInstance<IMessageRpcClient>();
49 Если (!RpcClient.IsValid())
51   Возвращает nullptr
54 Если (ApplicationWindow_SupportedServiceNames.Contains(ServiceName))
56   Возвращает FPortalApplicationWindowProxyFactory::Create(RpcClient.ToSharedRef())
58 Иначе
58   Если (PortalUser_SupportedServiceNames.Contains(ServiceName))
60     Возвращает FPortalUserProxyFactory::Create(RpcClient.ToSharedRef())
62   Иначе
62     Если (PortalUserLogin_SupportedServiceNames.Contains(ServiceName))
64       Возвращает FPortalUserLoginProxyFactory::Create(RpcClient.ToSharedRef())
69 Возвращает nullptr
```

<a id="sym-1511773"></a>

## IMPLEMENT_MODULE

Source/Runtime/Portal/Proxies/Private/PortalProxiesModule.cpp, строка 81 · prototype

```
IMPLEMENT_MODULE(FPortalProxiesModule,PortalProxies)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1511774"></a>

## FPortalRpcLocatorImpl::~FPortalRpcLocatorImpl

Source/Runtime/Portal/Rpc/Private/PortalRpcLocator.cpp, строка 21 · function

```
FPortalRpcLocatorImpl::~FPortalRpcLocatorImpl()
```

Передаёт управление FTSTicker::RemoveTicker с аргументами TickerHandle. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает FTSTicker::RemoveTicker(TickerHandle)
```

<a id="sym-1511775"></a>

## FPortalRpcLocatorImpl::GetServerAddress

Source/Runtime/Portal/Rpc/Private/PortalRpcLocator.cpp, строка 30 · function

```
const FMessageAddress & FPortalRpcLocatorImpl::GetServerAddress() const
```

Границы Ctags · строки 30–33

```
32 Возвращает ServerAddress
```

<a id="sym-1511776"></a>

## FPortalRpcLocatorImpl::OnServerLocated

Source/Runtime/Portal/Rpc/Private/PortalRpcLocator.cpp, строка 35 · function

```
FSimpleDelegate & FPortalRpcLocatorImpl::OnServerLocated()
```

Границы Ctags · строки 35–38

```
37 Возвращает ServerLocatedDelegate
```

<a id="sym-1511777"></a>

## FPortalRpcLocatorImpl::OnServerLost

Source/Runtime/Portal/Rpc/Private/PortalRpcLocator.cpp, строка 40 · function

```
FSimpleDelegate & FPortalRpcLocatorImpl::OnServerLost()
```

Границы Ctags · строки 40–43

```
42 Возвращает ServerLostDelegate
```

<a id="sym-1511778"></a>

## FPortalRpcLocatorImpl::HandleMessage

Source/Runtime/Portal/Rpc/Private/PortalRpcLocator.cpp, строка 47 · function

```
void FPortalRpcLocatorImpl::HandleMessage(const FPortalRpcServer & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 47–58

```
49 Записывает в LastServerResponse значение FDateTime::UtcNow()
51 Объявляет — FMessageAddress NewServerAddress;
53 Если (FMessageAddress::Parse(Message.ServerAddress, NewServerAddress) && (NewServerAddress != ServerAddress))
55   Записывает в ServerAddress значение NewServerAddress
56   Вызывает ServerLocatedDelegate.ExecuteIfBound()
```

<a id="sym-1511779"></a>

## FPortalRpcLocatorImpl::HandleTicker

Source/Runtime/Portal/Rpc/Private/PortalRpcLocator.cpp, строка 60 · function

```
bool FPortalRpcLocatorImpl::HandleTicker(float DeltaTime)
```

AST · строки 60–74

```
62 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FPortalRpcLocatorImple_HandleTicker)
64 Если (ServerAddress.IsValid() && ((FDateTime::UtcNow() - LastServerResponse).GetTotalSeconds() > PORTAL_RPC_LOCATE_TIMEOUT))
66   Вызывает ServerAddress.Invalidate()
67   Вызывает ServerLostDelegate.ExecuteIfBound()
71 Вызывает MessageEndpoint->Publish(FMessageEndpoint::MakeMessage<FPortalRpcLocateServer>(FGuid(), EngineVersion, MacAddress, UserId), EMessageScope::Network)
73 Возвращает true
```

<a id="sym-1511780"></a>

## FPortalRpcLocatorImpl::FPortalRpcLocatorImpl

Source/Runtime/Portal/Rpc/Private/PortalRpcLocator.cpp, строка 77 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FPortalRpcLocatorImpl::FPortalRpcLocatorImpl()
```

AST · строки 77–91

```
78 Инициализирует — : EngineVersion(FEngineVersion::Current().ToString()) , MacAddress(FPlatformMisc::GetMacAddressString()) , UserId(FPlatformProcess::UserName(false)) , LastServerResponse(FDateTime::MinValue())
83 Записывает в MessageEndpoint значение FMessageEndpoint::Builder("FPortalRpcLocator") .Handling<FPortalRpcServer>(this, &FPortalRpcLocatorImpl::HandleMessage)
87 Если (MessageEndpoint)
89   Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FPortalRpcLocatorImpl::HandleTicker), PORTAL_RPC_LOCATE_INTERVAL)
```

<a id="sym-1511781"></a>

## FPortalRpcLocatorFactory::Create

Source/Runtime/Portal/Rpc/Private/PortalRpcLocator.cpp, строка 122 · function

```
TSharedRef<IPortalRpcLocator> FPortalRpcLocatorFactory::Create()
```

AST · строки 122–125

```
124 Возвращает MakeShareable(new FPortalRpcLocatorImpl())
```

<a id="sym-1511782"></a>

## FPortalRpcLocatorFactory::Create

Source/Runtime/Portal/Rpc/Private/PortalRpcLocator.h, строка 11 · prototype

```
TSharedRef<IPortalRpcLocator> FPortalRpcLocatorFactory::Create()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511781)

<a id="sym-1511783"></a>

## FPortalRpcLocateServer::GENERATED_USTRUCT_BODY

Source/Runtime/Portal/Rpc/Private/PortalRpcMessages.h, строка 14 · prototype

```
FPortalRpcLocateServer::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1511784"></a>

## FPortalRpcLocateServer::FPortalRpcLocateServer

Source/Runtime/Portal/Rpc/Private/PortalRpcMessages.h, строка 33 · function

```
FPortalRpcLocateServer::FPortalRpcLocateServer()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1511785"></a>

## FPortalRpcLocateServer::FPortalRpcLocateServer

Source/Runtime/Portal/Rpc/Private/PortalRpcMessages.h, строка 36 · function

```
FPortalRpcLocateServer::FPortalRpcLocateServer(const FGuid & InProductId,const FString & InProductVersion,const FString & InHostMacAddress,const FString & InHostUserId)
```

AST · строки 36–41

```
37 Инициализирует — : ProductId(InProductId) , ProductVersion(InProductVersion) , HostMacAddress(InHostMacAddress) , HostUserId(InHostUserId)
41 Пустое тело функции.
```

<a id="sym-1511786"></a>

## FPortalRpcServer::GENERATED_USTRUCT_BODY

Source/Runtime/Portal/Rpc/Private/PortalRpcMessages.h, строка 48 · prototype

```
FPortalRpcServer::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1511787"></a>

## FPortalRpcServer::FPortalRpcServer

Source/Runtime/Portal/Rpc/Private/PortalRpcMessages.h, строка 55 · function

```
FPortalRpcServer::FPortalRpcServer()
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1511788"></a>

## FPortalRpcServer::FPortalRpcServer

Source/Runtime/Portal/Rpc/Private/PortalRpcMessages.h, строка 58 · function

```
FPortalRpcServer::FPortalRpcServer(const FString & InServerAddress)
```

AST · строки 58–60

```
59 Инициализирует — : ServerAddress(InServerAddress)
60 Пустое тело функции.
```

<a id="sym-1511789"></a>

## FPortalRpcModule::StartupModule

Source/Runtime/Portal/Rpc/Private/PortalRpcModule.cpp, строка 16 · function

```
void FPortalRpcModule::StartupModule()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1511790"></a>

## FPortalRpcModule::ShutdownModule

Source/Runtime/Portal/Rpc/Private/PortalRpcModule.cpp, строка 17 · function

```
void FPortalRpcModule::ShutdownModule()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1511791"></a>

## FPortalRpcModule::SupportsDynamicReloading

Source/Runtime/Portal/Rpc/Private/PortalRpcModule.cpp, строка 19 · function

```
bool FPortalRpcModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 19–22

```
21 Возвращает false
```

<a id="sym-1511792"></a>

## FPortalRpcModule::CreateLocator

Source/Runtime/Portal/Rpc/Private/PortalRpcModule.cpp, строка 26 · function

```
TSharedRef<IPortalRpcLocator> FPortalRpcModule::CreateLocator()
```

Возвращает результат FPortalRpcLocatorFactory::Create без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает FPortalRpcLocatorFactory::Create()
```

<a id="sym-1511793"></a>

## FPortalRpcModule::CreateResponder

Source/Runtime/Portal/Rpc/Private/PortalRpcModule.cpp, строка 31 · function

```
TSharedRef<IPortalRpcResponder> FPortalRpcModule::CreateResponder()
```

Возвращает результат FPortalRpcResponderFactory::Create без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает FPortalRpcResponderFactory::Create()
```

<a id="sym-1511794"></a>

## FPortalRpcModule::CreateServer

Source/Runtime/Portal/Rpc/Private/PortalRpcModule.cpp, строка 36 · function

```
TSharedRef<IPortalRpcServer> FPortalRpcModule::CreateServer()
```

Возвращает результат FPortalRpcServerFactory::Create без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает FPortalRpcServerFactory::Create()
```

<a id="sym-1511795"></a>

## IMPLEMENT_MODULE

Source/Runtime/Portal/Rpc/Private/PortalRpcModule.cpp, строка 43 · prototype

```
IMPLEMENT_MODULE(FPortalRpcModule,PortalRpc)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1511796"></a>

## FPortalRpcResponderImpl::~FPortalRpcResponderImpl

Source/Runtime/Portal/Rpc/Private/PortalRpcResponder.cpp, строка 17 · function

```
FPortalRpcResponderImpl::~FPortalRpcResponderImpl()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1511797"></a>

## FPortalRpcResponderImpl::OnLookup

Source/Runtime/Portal/Rpc/Private/PortalRpcResponder.cpp, строка 22 · function

```
FOnPortalRpcLookup & FPortalRpcResponderImpl::OnLookup()
```

Границы Ctags · строки 22–25

```
24 Возвращает LookupDelegate
```

<a id="sym-1511798"></a>

## FPortalRpcResponderImpl::FPortalRpcResponderImpl

Source/Runtime/Portal/Rpc/Private/PortalRpcResponder.cpp, строка 29 · function

```
FPortalRpcResponderImpl::FPortalRpcResponderImpl(const FString & InMyHostMacAddress,const FString & InMyHostUserId)
```

AST · строки 29–42

```
32 Инициализирует — : MyHostMacAddress(InMyHostMacAddress) , MyHostUserId(InMyHostUserId)
35 Записывает в MessageEndpoint значение FMessageEndpoint::Builder("FPortalRpcResponder") .Handling<FPortalRpcLocateServer>(this, &FPortalRpcResponderImpl::HandleMessage)
38 Если (MessageEndpoint.IsValid())
40   Вызывает MessageEndpoint->Subscribe<FPortalRpcLocateServer>()
```

<a id="sym-1511799"></a>

## FPortalRpcResponderImpl::HandleMessage

Source/Runtime/Portal/Rpc/Private/PortalRpcResponder.cpp, строка 46 · function

```
void FPortalRpcResponderImpl::HandleMessage(const FPortalRpcLocateServer & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 46–70

```
48 Если (!LookupDelegate.IsBound())
50   Завершает вызов без значения
53 Если (Message.HostMacAddress != MyHostMacAddress && Message.HostUserId != MyHostUserId)
55   Завершает вызов без значения
58 Объявляет — const FString ProductKey = Message.ProductId.ToString() + Message.ProductVersion;
59 Объявляет — TSharedPtr<IPortalRpcServer> Server = Servers.FindRef(ProductKey);
61 Если (!Server.IsValid())
63   Записывает в Server значение LookupDelegate.Execute(ProductKey)
66 Если (Server.IsValid())
68   Вызывает Server->ConnectTo(Context->GetSender())
```

<a id="sym-1511800"></a>

## FPortalRpcResponderFactory::Create

Source/Runtime/Portal/Rpc/Private/PortalRpcResponder.cpp, строка 90 · function

```
TSharedRef<IPortalRpcResponder> FPortalRpcResponderFactory::Create()
```

AST с фрагментами · строки 90–99

```
95 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FString Identifier = FPlatformMisc::GetMacAddressString();
97 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return MakeShareable(new FPortalRpcResponderImpl(Identifier, FPlatformProcess::UserName(false)));
```

<a id="sym-1511801"></a>

## FPortalRpcResponderFactory::Create

Source/Runtime/Portal/Rpc/Private/PortalRpcResponder.h, строка 11 · prototype

```
TSharedRef<IPortalRpcResponder> FPortalRpcResponderFactory::Create()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511800)

<a id="sym-1511802"></a>

## FPortalRpcServerImpl::ConnectTo

Source/Runtime/Portal/Rpc/Private/PortalRpcServer.cpp, строка 15 · function

```
void FPortalRpcServerImpl::ConnectTo(const FMessageAddress & Address) const
```

AST · строки 15–18

```
17 Вызывает MessageEndpoint->Send(FMessageEndpoint::MakeMessage<FPortalRpcServer>(GetAddress().ToString()), Address)
```

<a id="sym-1511803"></a>

## FPortalRpcServerImpl::GetMessageServer

Source/Runtime/Portal/Rpc/Private/PortalRpcServer.cpp, строка 20 · function

```
IMessageRpcServer * FPortalRpcServerImpl::GetMessageServer()
```

AST · строки 20–23

```
22 Возвращает static_cast<IMessageRpcServer*>(this)
```

<a id="sym-1511804"></a>

## FPortalRpcServerImpl::~FPortalRpcServerImpl

Source/Runtime/Portal/Rpc/Private/PortalRpcServer.cpp, строка 27 · function

```
FPortalRpcServerImpl::~FPortalRpcServerImpl()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1511805"></a>

## FPortalRpcServerImpl::FPortalRpcServerImpl

Source/Runtime/Portal/Rpc/Private/PortalRpcServer.cpp, строка 31 · function

```
FPortalRpcServerImpl::FPortalRpcServerImpl()
```

AST · строки 31–33

```
32 Инициализирует — : FMessageRpcServer()
33 Пустое тело функции.
```

<a id="sym-1511806"></a>

## FPortalRpcServerFactory::Create

Source/Runtime/Portal/Rpc/Private/PortalRpcServer.cpp, строка 40 · function

```
TSharedRef<IPortalRpcServer> FPortalRpcServerFactory::Create()
```

AST · строки 40–43

```
42 Возвращает MakeShareable(new FPortalRpcServerImpl())
```

<a id="sym-1511807"></a>

## FPortalRpcServerFactory::Create

Source/Runtime/Portal/Rpc/Private/PortalRpcServer.h, строка 11 · prototype

```
TSharedRef<IPortalRpcServer> FPortalRpcServerFactory::Create()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511806)

<a id="sym-1511808"></a>

## IPortalRpcLocator::GetServerAddress

Source/Runtime/Portal/Rpc/Public/IPortalRpcLocator.h, строка 22 · prototype

```
const FMessageAddress & IPortalRpcLocator::GetServerAddress() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511809"></a>

## IPortalRpcLocator::OnServerLocated

Source/Runtime/Portal/Rpc/Public/IPortalRpcLocator.h, строка 32 · prototype

```
FSimpleDelegate & IPortalRpcLocator::OnServerLocated()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511810"></a>

## IPortalRpcLocator::OnServerLost

Source/Runtime/Portal/Rpc/Public/IPortalRpcLocator.h, строка 40 · prototype

```
FSimpleDelegate & IPortalRpcLocator::OnServerLost()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511811"></a>

## IPortalRpcLocator::~IPortalRpcLocator

Source/Runtime/Portal/Rpc/Public/IPortalRpcLocator.h, строка 45 · prototype

```
IPortalRpcLocator::~IPortalRpcLocator()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1511812"></a>

## IPortalRpcModule::CreateLocator

Source/Runtime/Portal/Rpc/Public/IPortalRpcModule.h, строка 19 · prototype

```
TSharedRef<IPortalRpcLocator> IPortalRpcModule::CreateLocator()
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511813"></a>

## IPortalRpcModule::CreateResponder

Source/Runtime/Portal/Rpc/Public/IPortalRpcModule.h, строка 20 · prototype

```
TSharedRef<IPortalRpcResponder> IPortalRpcModule::CreateResponder()
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511814"></a>

## IPortalRpcModule::CreateServer

Source/Runtime/Portal/Rpc/Public/IPortalRpcModule.h, строка 21 · prototype

```
TSharedRef<IPortalRpcServer> IPortalRpcModule::CreateServer()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511815"></a>

## IPortalRpcResponder::OnLookup

Source/Runtime/Portal/Rpc/Public/IPortalRpcResponder.h, строка 19 · prototype

```
FOnPortalRpcLookup & IPortalRpcResponder::OnLookup()
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511816"></a>

## IPortalRpcResponder::~IPortalRpcResponder

Source/Runtime/Portal/Rpc/Public/IPortalRpcResponder.h, строка 24 · prototype

```
IPortalRpcResponder::~IPortalRpcResponder()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1511817"></a>

## IPortalRpcServer::ConnectTo

Source/Runtime/Portal/Rpc/Public/IPortalRpcServer.h, строка 20 · prototype

```
void IPortalRpcServer::ConnectTo(const FMessageAddress & Address) const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511818"></a>

## IPortalRpcServer::GetMessageServer

Source/Runtime/Portal/Rpc/Public/IPortalRpcServer.h, строка 22 · prototype

```
IMessageRpcServer * IPortalRpcServer::GetMessageServer()
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511819"></a>

## IPortalRpcServer::~IPortalRpcServer

Source/Runtime/Portal/Rpc/Public/IPortalRpcServer.h, строка 27 · prototype

```
IPortalRpcServer::~IPortalRpcServer()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1511820"></a>

## FPortalServiceLocatorImpl::~FPortalServiceLocatorImpl

Source/Runtime/Portal/Services/Private/PortalServiceLocator.cpp, строка 14 · function

```
FPortalServiceLocatorImpl::~FPortalServiceLocatorImpl()
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-1511821"></a>

## FPortalServiceLocatorImpl::Configure

Source/Runtime/Portal/Services/Private/PortalServiceLocator.cpp, строка 20 · function

```
void FPortalServiceLocatorImpl::Configure(const FString & ServiceName,const FWildcardString & ProductId,const FName & ServiceModule)
```

AST · строки 20–30

```
22 Объявляет — TArray<FConfigEntry>& Entries = Configuration.FindOrAdd(ServiceName);
23 Объявляет — FConfigEntry Entry;
25 Записывает в Entry.ProductId значение ProductId
26 Записывает в Entry.ServiceModule значение ServiceModule
29 Вызывает Entries.Add(Entry)
```

<a id="sym-1511822"></a>

## FPortalServiceLocatorImpl::GetService

Source/Runtime/Portal/Services/Private/PortalServiceLocator.cpp, строка 32 · function

```
TSharedPtr<IPortalService> FPortalServiceLocatorImpl::GetService(const FString & ServiceName,const FString & ProductId)
```

AST · строки 32–64

```
34 Объявляет — TArray<FConfigEntry>& Entries = Configuration.FindOrAdd(ServiceName);
36 Перебор — for (FConfigEntry& Entry : Entries)
38   Если (!Entry.ProductId.IsMatch(ProductId))
40     Переходит к следующей итерации — continue;
43   Если (Entry.ServiceInstance.IsValid())
45     Возвращает Entry.ServiceInstance
48   Объявляет — auto ServiceProvider = FModuleManager::LoadModulePtr<IPortalServiceProvider>(Entry.ServiceModule);
50   Если (ServiceProvider == nullptr)
52     Переходит к следующей итерации — continue;
55   Записывает в Entry.ServiceInstance значение ServiceProvider->GetService(ServiceName, ServiceDependencies.ToSharedRef())
57   Если (Entry.ServiceInstance.IsValid())
59     Возвращает Entry.ServiceInstance
63 Возвращает nullptr
```

<a id="sym-1511823"></a>

## FPortalServiceLocatorImpl::FPortalServiceLocatorImpl

Source/Runtime/Portal/Services/Private/PortalServiceLocator.cpp, строка 73 · function

```
FPortalServiceLocatorImpl::FPortalServiceLocatorImpl(const TSharedRef<FTypeContainer> & InServiceDependencies)
```

AST · строки 73–75

```
74 Инициализирует — : ServiceDependencies(InServiceDependencies)
75 Пустое тело функции.
```

<a id="sym-1511824"></a>

## FPortalServiceLocatorFactory::Create

Source/Runtime/Portal/Services/Private/PortalServiceLocator.cpp, строка 96 · function

```
TSharedRef<IPortalServiceLocator> FPortalServiceLocatorFactory::Create(const TSharedRef<FTypeContainer> & ServiceDependencies)
```

AST · строки 96–99

```
98 Возвращает MakeShareable(new FPortalServiceLocatorImpl(ServiceDependencies))
```

<a id="sym-1511825"></a>

## FPortalServiceLocatorFactory::Create

Source/Runtime/Portal/Services/Private/PortalServiceLocator.h, строка 12 · prototype

```
TSharedRef<IPortalServiceLocator> FPortalServiceLocatorFactory::Create(const TSharedRef<FTypeContainer> & ServiceDependencies)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511824)

<a id="sym-1511826"></a>

## FPortalServicesModule::~FPortalServicesModule

Source/Runtime/Portal/Services/Private/PortalServicesModule.cpp, строка 18 · function

```
FPortalServicesModule::~FPortalServicesModule()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-1511827"></a>

## FPortalServicesModule::CreateLocator

Source/Runtime/Portal/Services/Private/PortalServicesModule.cpp, строка 24 · function

```
TSharedRef<IPortalServiceLocator> FPortalServicesModule::CreateLocator(const TSharedRef<FTypeContainer> & ServiceDependencies)
```

Возвращает результат FPortalServiceLocatorFactory::Create с аргументами ServiceDependencies. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает FPortalServiceLocatorFactory::Create(ServiceDependencies)
```

<a id="sym-1511828"></a>

## FPortalServicesModule::StartupModule

Source/Runtime/Portal/Services/Private/PortalServicesModule.cpp, строка 33 · function

```
void FPortalServicesModule::StartupModule()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1511829"></a>

## FPortalServicesModule::ShutdownModule

Source/Runtime/Portal/Services/Private/PortalServicesModule.cpp, строка 34 · function

```
void FPortalServicesModule::ShutdownModule()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1511830"></a>

## FPortalServicesModule::SupportsDynamicReloading

Source/Runtime/Portal/Services/Private/PortalServicesModule.cpp, строка 35 · function

```
bool FPortalServicesModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-1511831"></a>

## IMPLEMENT_MODULE

Source/Runtime/Portal/Services/Private/PortalServicesModule.cpp, строка 39 · prototype

```
IMPLEMENT_MODULE(FPortalServicesModule,PortalServices)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1511832"></a>

## FPortalUserDetails::GENERATED_USTRUCT_BODY

Source/Runtime/Portal/Services/Public/Account/IPortalUser.h, строка 16 · prototype

```
FPortalUserDetails::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1511833"></a>

## FPortalUserDetails::FPortalUserDetails

Source/Runtime/Portal/Services/Public/Account/IPortalUser.h, строка 34 · function

```
FPortalUserDetails::FPortalUserDetails()
```

AST · строки 34–39

```
35 Инициализирует — : DisplayName() , Email() , RealName() , IsSignedIn(false)
39 Пустое тело функции.
```

<a id="sym-1511834"></a>

## FPortalUserIsEntitledToItemResult::GENERATED_USTRUCT_BODY

Source/Runtime/Portal/Services/Public/Account/IPortalUser.h, строка 90 · prototype

```
FPortalUserIsEntitledToItemResult::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1511835"></a>

## FPortalUserIsEntitledToItemResult::FPortalUserIsEntitledToItemResult

Source/Runtime/Portal/Services/Public/Account/IPortalUser.h, строка 104 · function

```
FPortalUserIsEntitledToItemResult::FPortalUserIsEntitledToItemResult()
```

AST · строки 104–108

```
105 Инициализирует — : ItemId() , IsEntitled(false) , RetrievedFromCacheLevel(EEntitlementCacheLevelRetrieved::None)
108 Пустое тело функции.
```

<a id="sym-1511836"></a>

## FPortalUserIsEntitledToItemResult::FPortalUserIsEntitledToItemResult

Source/Runtime/Portal/Services/Public/Account/IPortalUser.h, строка 110 · function

```
FPortalUserIsEntitledToItemResult::FPortalUserIsEntitledToItemResult(const FString & InItemId,const bool InIsEntitled,const EEntitlementCacheLevelRetrieved InRetrievedFromCacheLevel)
```

AST · строки 110–117

```
114 Инициализирует — : ItemId(InItemId) , IsEntitled(InIsEntitled) , RetrievedFromCacheLevel(InRetrievedFromCacheLevel)
117 Пустое тело функции.
```

<a id="sym-1511837"></a>

## IPortalUser::GetUserDetails

Source/Runtime/Portal/Services/Public/Account/IPortalUser.h, строка 132 · prototype

```
TAsyncResult<FPortalUserDetails> IPortalUser::GetUserDetails()
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511838"></a>

## IPortalUser::IsEntitledToItem

Source/Runtime/Portal/Services/Public/Account/IPortalUser.h, строка 148 · prototype

```
TAsyncResult<FPortalUserIsEntitledToItemResult> IPortalUser::IsEntitledToItem(const FString & ItemId,EEntitlementCacheLevelRequest CacheLevel)
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511839"></a>

## IPortalUser::~IPortalUser

Source/Runtime/Portal/Services/Public/Account/IPortalUser.h, строка 152 · prototype

```
IPortalUser::~IPortalUser()
```

Явное объявление · строки 152–152

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1511840"></a>

## Expose_TNameOf

Source/Runtime/Portal/Services/Public/Account/IPortalUser.h, строка 155 · prototype

```
Expose_TNameOf(IPortalUser)
```

[Одноимённые определения макроса](macros.md#macro-532)

<a id="sym-1511841"></a>

## IPortalUserLogin::PromptUserForSignIn

Source/Runtime/Portal/Services/Public/Account/IPortalUserLogin.h, строка 28 · prototype

```
TAsyncResult<bool> IPortalUserLogin::PromptUserForSignIn()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511842"></a>

## IPortalUserLogin::~IPortalUserLogin

Source/Runtime/Portal/Services/Public/Account/IPortalUserLogin.h, строка 33 · prototype

```
IPortalUserLogin::~IPortalUserLogin()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1511843"></a>

## Expose_TNameOf

Source/Runtime/Portal/Services/Public/Account/IPortalUserLogin.h, строка 36 · prototype

```
Expose_TNameOf(IPortalUserLogin)
```

[Одноимённые определения макроса](macros.md#macro-532)

<a id="sym-1511844"></a>

## IPortalApplicationWindow::NavigateTo

Source/Runtime/Portal/Services/Public/Application/IPortalApplicationWindow.h, строка 21 · prototype

```
TAsyncResult<bool> IPortalApplicationWindow::NavigateTo(const FString & Url)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511845"></a>

## IPortalApplicationWindow::~IPortalApplicationWindow

Source/Runtime/Portal/Services/Public/Application/IPortalApplicationWindow.h, строка 26 · prototype

```
IPortalApplicationWindow::~IPortalApplicationWindow()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1511846"></a>

## Expose_TNameOf

Source/Runtime/Portal/Services/Public/Application/IPortalApplicationWindow.h, строка 28 · prototype

```
Expose_TNameOf(IPortalApplicationWindow)
```

[Одноимённые определения макроса](macros.md#macro-532)

<a id="sym-1511847"></a>

## IPortalService::~IPortalService

Source/Runtime/Portal/Services/Public/IPortalService.h, строка 11 · prototype

```
IPortalService::~IPortalService()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1511848"></a>

## IPortalService::IsAvailable

Source/Runtime/Portal/Services/Public/IPortalService.h, строка 13 · prototype

```
bool IPortalService::IsAvailable() const
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511849"></a>

## IPortalServiceLocator::Configure

Source/Runtime/Portal/Services/Public/IPortalServiceLocator.h, строка 28 · prototype

```
void IPortalServiceLocator::Configure(const FString & ServiceName,const FWildcardString & ProductId,const FName & ServiceModule)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511850"></a>

## IPortalServiceLocator::GetService

Source/Runtime/Portal/Services/Public/IPortalServiceLocator.h, строка 40 · function

```
TSharedPtr<ServiceType> IPortalServiceLocator::GetService(const FString & ProductId=TEXT (""))
```

AST · строки 40–43

```
42 Возвращает StaticCastSharedPtr<ServiceType>(GetService(TNameOf<ServiceType>::GetName(), ProductId))
```

<a id="sym-1511851"></a>

## IPortalServiceLocator::GetServiceRef

Source/Runtime/Portal/Services/Public/IPortalServiceLocator.h, строка 56 · function

```
TSharedRef<ServiceType> IPortalServiceLocator::GetServiceRef(const FString & ProductId=TEXT (""))
```

AST · строки 56–59

```
58 Возвращает GetService<ServiceType>(ProductId).ToSharedRef()
```

<a id="sym-1511852"></a>

## IPortalServiceLocator::GetService

Source/Runtime/Portal/Services/Public/IPortalServiceLocator.h, строка 69 · prototype

```
TSharedPtr<IPortalService> IPortalServiceLocator::GetService(const FString & ServiceName,const FString & ProductId)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511853"></a>

## IPortalServiceLocator::~IPortalServiceLocator

Source/Runtime/Portal/Services/Public/IPortalServiceLocator.h, строка 74 · prototype

```
IPortalServiceLocator::~IPortalServiceLocator()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1511854"></a>

## IPortalServiceProvider::GetService

Source/Runtime/Portal/Services/Public/IPortalServiceProvider.h, строка 22 · prototype

```
TSharedPtr<IPortalService> IPortalServiceProvider::GetService(const FString & ServiceName,const TSharedRef<FTypeContainer> & Dependencies)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511855"></a>

## IPortalServicesModule::CreateLocator

Source/Runtime/Portal/Services/Public/IPortalServicesModule.h, строка 22 · prototype

```
TSharedRef<IPortalServiceLocator> IPortalServicesModule::CreateLocator(const TSharedRef<FTypeContainer> & ServiceDependencies)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511856"></a>

## IPortalServicesModule::~IPortalServicesModule

Source/Runtime/Portal/Services/Public/IPortalServicesModule.h, строка 27 · prototype

```
IPortalServicesModule::~IPortalServicesModule()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1511857"></a>

## IPortalPackageInstaller::Install

Source/Runtime/Portal/Services/Public/Package/IPortalPackageInstaller.h, строка 25 · prototype

```
TAsyncResult<bool> IPortalPackageInstaller::Install(const FString & Path,const FString & AppName,const FString & BuildLabel)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511858"></a>

## IPortalPackageInstaller::Uninstall

Source/Runtime/Portal/Services/Public/Package/IPortalPackageInstaller.h, строка 37 · prototype

```
TAsyncResult<bool> IPortalPackageInstaller::Uninstall(const FString & Path,const FString & AppName,const FString & BuildLabel,bool RemoveUserFiles)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511859"></a>

## IPortalPackageInstaller::~IPortalPackageInstaller

Source/Runtime/Portal/Services/Public/Package/IPortalPackageInstaller.h, строка 42 · prototype

```
IPortalPackageInstaller::~IPortalPackageInstaller()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1511860"></a>

## FBuildPatchServicesPreLoadManagerBase::FBuildPatchServicesPreLoadManagerBase

Source/Runtime/PreLoadScreen/Private/BuildPatchServicesPreLoadManager.cpp, строка 7 · function

```
FBuildPatchServicesPreLoadManagerBase::FBuildPatchServicesPreLoadManagerBase()
```

AST · строки 7–11

```
8 Инициализирует — : bPatchingStarted(false) , bPatchingFinished(false)
10 Пустое тело функции.
```

<a id="sym-1511861"></a>

## FBuildPatchServicesPreLoadManagerBase::Init

Source/Runtime/PreLoadScreen/Private/BuildPatchServicesPreLoadManager.cpp, строка 13 · function

```
void FBuildPatchServicesPreLoadManagerBase::Init()
```

AST · строки 13–20

```
15 Записывает в bPatchingStarted значение false
16 Записывает в bPatchingFinished значение false
18 Вызывает ContentBuildInstaller.Reset()
19 Записывает в BuildPatchServicesModule значение &FModuleManager::LoadModuleChecked<IBuildPatchServicesModule>(TEXT("BuildPatchServices"))
```

<a id="sym-1511862"></a>

## FBuildPatchServicesPreLoadManagerBase::IsDone

Source/Runtime/PreLoadScreen/Private/BuildPatchServicesPreLoadManager.cpp, строка 23 · function

```
bool FBuildPatchServicesPreLoadManagerBase::IsDone() const
```

AST · строки 23–26

```
25 Возвращает bPatchingFinished
```

<a id="sym-1511863"></a>

## FBuildPatchServicesPreLoadManagerBase::StartBuildPatchServices

Source/Runtime/PreLoadScreen/Private/BuildPatchServicesPreLoadManager.cpp, строка 28 · function

```
void FBuildPatchServicesPreLoadManagerBase::StartBuildPatchServices(BuildPatchServices::FBuildInstallerConfiguration Settings)
```

AST · строки 28–45

```
30 Записывает в bPatchingStarted значение true
32 Если (ensureAlwaysMsgf(BuildPatchServicesModule, TEXT("FBuildPatchServicesPreLoadManager not initialized before install!")))
35   Объявляет — FBuildPatchInstallerDelegate BuildPatchInstallerDelegate = FBuildPatchInstallerDelegate::CreateRaw(this, &FBuildPatchServicesPreLoadManagerBase::OnContentBuildInstallerComplete);
36   Записывает в ContentBuildInstaller значение BuildPatchServicesModule->CreateBuildInstaller(MoveTemp(Settings), MoveTemp(BuildPatchInstallerDelegate))
37   Вызывает ContentBuildInstaller->StartInstallation()
40 Иначе
42   Записывает в bPatchingFinished значение true
43   Вызывает OnBuildPatchCompletedDelegate.Broadcast(false)
```

<a id="sym-1511864"></a>

## FBuildPatchServicesPreLoadManagerBase::OnContentBuildInstallerComplete

Source/Runtime/PreLoadScreen/Private/BuildPatchServicesPreLoadManager.cpp, строка 47 · function

```
void FBuildPatchServicesPreLoadManagerBase::OnContentBuildInstallerComplete(const IBuildInstallerRef & Installer)
```

AST · строки 47–51

```
49 Записывает в bPatchingFinished значение true
50 Вызывает OnBuildPatchCompletedDelegate.Broadcast(Installer->CompletedSuccessfully())
```

<a id="sym-1511865"></a>

## FBuildPatchServicesPreLoadManagerBase::PauseBuildPatchInstall

Source/Runtime/PreLoadScreen/Private/BuildPatchServicesPreLoadManager.cpp, строка 53 · function

```
void FBuildPatchServicesPreLoadManagerBase::PauseBuildPatchInstall()
```

AST · строки 53–59

```
55 Если (ContentBuildInstaller.IsValid() && !ContentBuildInstaller->IsPaused())
57   Вызывает ContentBuildInstaller->TogglePauseInstall()
```

<a id="sym-1511866"></a>

## FBuildPatchServicesPreLoadManagerBase::ResumeBuildPatchInstall

Source/Runtime/PreLoadScreen/Private/BuildPatchServicesPreLoadManager.cpp, строка 61 · function

```
void FBuildPatchServicesPreLoadManagerBase::ResumeBuildPatchInstall()
```

AST · строки 61–67

```
63 Если (ContentBuildInstaller.IsValid() && ContentBuildInstaller->IsPaused())
65   Вызывает ContentBuildInstaller->TogglePauseInstall()
```

<a id="sym-1511867"></a>

## FBuildPatchServicesPreLoadManagerBase::CancelBuildPatchInstall

Source/Runtime/PreLoadScreen/Private/BuildPatchServicesPreLoadManager.cpp, строка 69 · function

```
void FBuildPatchServicesPreLoadManagerBase::CancelBuildPatchInstall()
```

AST · строки 69–75

```
71 Если (ContentBuildInstaller.IsValid())
73   Вызывает ContentBuildInstaller->CancelInstall()
```

<a id="sym-1511868"></a>

## FBuildPatchServicesPreLoadManagerBase::GetStatusText

Source/Runtime/PreLoadScreen/Private/BuildPatchServicesPreLoadManager.cpp, строка 77 · function

```
const FText & FBuildPatchServicesPreLoadManagerBase::GetStatusText() const
```

Границы Ctags · строки 77–119

```
80 Объявляет — static const FText Queued = LOCTEXT("StatusText.Queued", "Queued");
81 Объявляет — static const FText Initializing = LOCTEXT("StatusText.Initializing", "Initializing");
82 Объявляет — static const FText Resuming = LOCTEXT("StatusText.Resuming", "Resuming");
83 Объявляет — static const FText Downloading = LOCTEXT("StatusText.Downloading", "Downloading");
84 Объявляет — static const FText Installing = LOCTEXT("StatusText.Installing", "Installing");
85 Объявляет — static const FText BuildVerification = LOCTEXT("StatusText.BuildVerification", "Verifying");
86 Объявляет — static const FText CleanUp = LOCTEXT("StatusText.CleanUp", "Cleaning up");
87 Объявляет — static const FText PrerequisitesInstall = LOCTEXT("StatusText.PrerequisitesInstall", "Prerequisites");
88 Объявляет — static const FText Completed = LOCTEXT("StatusText.Complete", "Complete");
89 Объявляет — static const FText Paused = LOCTEXT("StatusText.Paused", "Paused");
91 Объявляет — const BuildPatchServices::EBuildPatchState State = (ContentBuildInstaller.IsValid() ? ContentBuildInstaller->GetState() : BuildPatchServices::EBuildPatchState::Initializing);
93 Выбор ветви — switch (State)
95   Ветка BuildPatchServices::EBuildPatchState::Queued
96     Возвращает Queued
97   Ветка BuildPatchServices::EBuildPatchState::Resuming
98     Возвращает Resuming
99   Ветка BuildPatchServices::EBuildPatchState::Downloading
100     Возвращает Downloading
101   Ветка BuildPatchServices::EBuildPatchState::Installing
102   Ветка BuildPatchServices::EBuildPatchState::MovingToInstall
103   Ветка BuildPatchServices::EBuildPatchState::SettingAttributes
104     Возвращает Installing
105   Ветка BuildPatchServices::EBuildPatchState::BuildVerification
106     Возвращает BuildVerification
107   Ветка BuildPatchServices::EBuildPatchState::CleanUp
108     Возвращает CleanUp
109   Ветка BuildPatchServices::EBuildPatchState::PrerequisitesInstall
110     Возвращает PrerequisitesInstall
111   Ветка BuildPatchServices::EBuildPatchState::Completed
112     Возвращает Completed
113   Ветка BuildPatchServices::EBuildPatchState::Paused
114     Возвращает Paused
115   Ветка BuildPatchServices::EBuildPatchState::Initializing
116   Ветка default
117     Возвращает Initializing
```

<a id="sym-1511869"></a>

## FPreLoadScreenBase::InitSettingsFromConfig

Source/Runtime/PreLoadScreen/Private/PreLoadScreenBase.cpp, строка 10 · function

```
void FPreLoadScreenBase::InitSettingsFromConfig(const FString & ConfigFileName)
```

AST · строки 10–101

```
12 Вызывает SCOPED_BOOT_TIMING("FPreLoadScreenBase::InitSettingsFromConfig")
14 Объявляет — const FString UIConfigSection = "PreLoadScreen.UISettings";
17 Объявляет — FString PluginContentDir;
18 Перебор — for (TSharedRef<IPlugin> Plugin : IPluginManager::Get().GetEnabledPlugins())
20   Если (Plugin->CanContainContent() && (Plugin->GetName().Equals(PluginName, ESearchCase::IgnoreCase)))
22     Записывает в PluginContentDir значение Plugin->GetContentDir()
23     Выходит из ближайшего цикла или switch — break;
26 Вызывает FPreLoadSettingsContainerBase::Get().SetPluginContentDir(PluginContentDir)
28 Объявляет — FConfigFile* Config = GConfig->FindConfigFileWithBaseName(*ConfigFileName);
29 Если (ensureAlwaysMsgf(Config, TEXT("Unable to find .ini file for %s"), *ConfigFileName))
31   Объявляет — FPreLoadSettingsContainerBase* SettingsContainer = &FPreLoadSettingsContainerBase::Get();
34   Объявляет — float TimeToDisplayEachBackground = 5.0f;
35   Вызывает Config->GetFloat(*UIConfigSection, TEXT("TimeToDisplayEachBackground"), TimeToDisplayEachBackground)
36   Записывает в FPreLoadSettingsContainerBase::Get().TimeToDisplayEachBackground значение TimeToDisplayEachBackground
39   Объявляет — float TimeToUpdateDownloadedDataSize = 0.0f;
40   Вызывает Config->GetFloat(*UIConfigSection, TEXT("TimeToUpdateDownloadedDataSize"), TimeToUpdateDownloadedDataSize)
41   Записывает в FPreLoadSettingsContainerBase::Get().TimeToUpdateDownloadedDataSize значение TimeToUpdateDownloadedDataSize
44   Объявляет — float TimeToRecheckNotificationsPermission = 1.0f;
45   Вызывает Config->GetFloat(*UIConfigSection, TEXT("TimeToRecheckNotificationsPermission"), TimeToRecheckNotificationsPermission)
46   Записывает в FPreLoadSettingsContainerBase::Get().TimeToRecheckNotificationsPermission значение TimeToRecheckNotificationsPermission
49   Объявляет — float TimeToShowNotificationsPermissionModal = 2.0f;
50   Вызывает Config->GetFloat(*UIConfigSection, TEXT("TimeToShowNotificationsPermissionModal"), TimeToShowNotificationsPermissionModal)
51   Записывает в FPreLoadSettingsContainerBase::Get().TimeToShowNotificationsPermissionModal значение TimeToShowNotificationsPermissionModal
54   Объявляет — TArray<FString> LoadingGroups;
55   Вызывает Config->GetArray(*UIConfigSection, TEXT("LoadingGroups"), LoadingGroups)
56   Вызывает SettingsContainer->ParseLoadingGroups(LoadingGroups)
59   Объявляет — TArray<FString> CustomImageBrushes;
60   Вызывает Config->GetArray(*UIConfigSection, TEXT("CustomImageBrushes"), CustomImageBrushes)
61   Перебор — for (const FString& BrushConfigEntry : CustomImageBrushes)
63     Вызывает SettingsContainer->ParseBrushConfigEntry(BrushConfigEntry)
67   Объявляет — TArray<FString> CustomLocalizedTexts;
68   Вызывает Config->GetArray(*UIConfigSection, TEXT("LocalizedText"), CustomLocalizedTexts)
69   Перебор — for (const FString& LocTextConfigEntry : CustomLocalizedTexts)
71     Вызывает SettingsContainer->ParseLocalizedTextConfigString(LocTextConfigEntry)
75   Объявляет — TArray<FString> CustomScreenGroupings;
76   Вызывает Config->GetArray(*UIConfigSection, TEXT("ScreenGroupings"), CustomScreenGroupings)
77   Перебор — for (const FString& ScreenGroupingEntry : CustomScreenGroupings)
79     Вызывает SettingsContainer->ParseScreenGroupingConfigString(ScreenGroupingEntry)
83   Объявляет — TArray<FString> CustomFonts;
84   Вызывает Config->GetArray(*UIConfigSection, TEXT("CustomFont"), CustomFonts)
85   Перебор — for (const FString& FontEntry : CustomFonts)
87     Вызывает SettingsContainer->ParseFontConfigEntry(FontEntry)
90   Объявляет — TArray<FString> ScreenOrders;
91   Вызывает Config->GetArray(*UIConfigSection, TEXT("ScreenOrders"), ScreenOrders)
93   Если (ScreenOrders.Num() == 0)
95     Вызывает Config->GetArray(*UIConfigSection, TEXT("ScreenDisplayOrder"), ScreenOrders)
97   Вызывает SettingsContainer->ParseAllScreenOrderEntries(LoadingGroups, ScreenOrders)
99   Вызывает SettingsContainer->PerformInitialAssetLoad()
```

<a id="sym-1511870"></a>

## FPreLoadScreenBase::CleanUp

Source/Runtime/PreLoadScreen/Private/PreLoadScreenBase.cpp, строка 103 · function

```
void FPreLoadScreenBase::CleanUp()
```

AST · строки 103–105

```
104 Пустое тело функции.
```

<a id="sym-1511871"></a>

## FPreLoadScreenBase::IsDone

Source/Runtime/PreLoadScreen/Private/PreLoadScreenBase.cpp, строка 107 · function

```
bool FPreLoadScreenBase::IsDone() const
```

AST · строки 107–117

```
109 Если (GetPreLoadScreenType() == EPreLoadScreenTypes::EngineLoadingScreen)
111   Возвращает bIsEngineLoadingFinished
113 Иначе
115   Возвращает !GetWidget().IsValid()
```

<a id="sym-1511872"></a>

## IMPLEMENT_MODULE

Source/Runtime/PreLoadScreen/Private/PreLoadScreenManager.cpp, строка 33 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,PreLoadScreen)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1511873"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/PreLoadScreen/Private/PreLoadScreenManager.cpp, строка 35 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPreLoadScreenManager,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1511874"></a>

## FPreLoadScreenManager::bRenderingEnabled

Source/Runtime/PreLoadScreen/Private/PreLoadScreenManager.cpp, строка 38 · prototype

```
std::atomic<bool> FPreLoadScreenManager::bRenderingEnabled(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1511875"></a>

## FPreLoadScreenManager::Get

Source/Runtime/PreLoadScreen/Private/PreLoadScreenManager.cpp, строка 43 · function

```
FPreLoadScreenManager * FPreLoadScreenManager::Get()
```

Возвращает результат Instance.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает Instance.Get()
```

<a id="sym-1511876"></a>

## FPreLoadScreenManager::Create

Source/Runtime/PreLoadScreen/Private/PreLoadScreenManager.cpp, строка 48 · function

```
void FPreLoadScreenManager::Create()
```

AST · строки 48–56

```
50 Вызывает check(IsInGameThread())
52 Если (!Instance.IsValid() && ArePreLoadScreensEnabled())
54   Записывает в Instance значение TUniquePtr<FPreLoadScreenManager, FPreLoadScreenManager::FPreLoadScreenManagerDelete>(new FPreLoadScreenManager)
```

<a id="sym-1511877"></a>

## FPreLoadScreenManager::Destroy

Source/Runtime/PreLoadScreen/Private/PreLoadScreenManager.cpp, строка 58 · function

```
void FPreLoadScreenManager::Destroy()
```

AST · строки 58–67

```
60 Вызывает check(IsInGameThread())
62 Если (Instance.IsValid())
64   Вызывает Instance->CleanUpResources()
65   Вызывает Instance.Reset()
```

<a id="sym-1511878"></a>

## FPreLoadScreenManager::FPreLoadScreenManager

Source/Runtime/PreLoadScreen/Private/PreLoadScreenManager.cpp, строка 69 · function

```
FPreLoadScreenManager::FPreLoadScreenManager()
```

AST · строки 69–79

```
70 Инициализирует — : ActivePreLoadScreenIndex(-1) , LastTickTime(0.0) , bInitialized(false) , SyncMechanism(nullptr) , bIsResponsibleForRendering(false) , bHasRenderPreLoadScreenFrame_RenderThread(false) , LastRenderTickTime(0.0) , OriginalSlateSleepVariableValue(0.f) , bIsEngineLoadingComplete(false)
79 Пустое тело функции.
```

<a id="sym-1511879"></a>

## FPreLoadScreenManager::OnRequestExit

Source/Runtime/PreLoadScreen/Private/PreLoadScreenManager.cpp, строка 81 · function

```
void FPreLoadScreenManager::OnRequestExit()
```

AST · строки 81–87

```
83 Если (Instance.IsValid() && ArePreLoadScreensEnabled())
85   Вызывает RequestEngineExit(TEXT("Window closed during preload"))
```

<a id="sym-1511880"></a>

## FPreLoadScreenManager::Initialize

Source/Runtime/PreLoadScreen/Private/PreLoadScreenManager.cpp, строка 89 · function

```
void FPreLoadScreenManager::Initialize(FSlateRenderer & InSlateRenderer)
```

AST · строки 89–128

```
91 Вызывает check(IsInGameThread())
93 Если (bInitialized || !ArePreLoadScreensEnabled())
95   Завершает вызов без значения
98 Записывает в bInitialized значение true
101 Если (!FPlatformProperties::RequiresCookedData() && GShaderCompilingManager)
103   Объявляет — TArray<int32> ShaderMapIds;
104   Вызывает ShaderMapIds.Add(GlobalShaderMapId)
105   Вызывает GShaderCompilingManager->FinishCompilation(TEXT("Global"), ShaderMapIds)
108 Если (FApp::CanEverRender())
111   Объявляет — UGameEngine* GameEngine = Cast<UGameEngine>(GEngine);
112   Объявляет — TSharedRef<SWindow> GameWindow = (GameEngine && GameEngine->GameViewportWindow.IsValid()) ? GameEngine->GameViewportWindow.Pin().ToSharedRef() : UGameEngine::CreateGameWindow();
114   Записывает в VirtualRenderWindow значение SNew(SVirtualWindow) .Size(GameWindow->GetClientSizeInScreen())
118   Записывает в MainWindow значение GameWindow
120   Записывает в WidgetRenderer значение MakeShared<FPreLoadSlateWidgetRenderer, ESPMode::ThreadSafe>(GameWindow, VirtualRenderWindow, &InSlateRenderer)
123 Записывает в LastRenderTickTime значение FPlatformTime::Seconds()
124 Записывает в LastTickTime значение FPlatformTime::Seconds()
127 Вызывает FSlateApplication::Get().SetExitRequestedHandler(FSimpleDelegate::CreateStatic(&FPreLoadScreenManager::OnRequestExit))
```

<a id="sym-1511881"></a>

## FPreLoadScreenManager::RegisterPreLoadScreen

Source/Runtime/PreLoadScreen/Private/PreLoadScreenManager.cpp, строка 130 · function

```
void FPreLoadScreenManager::RegisterPreLoadScreen(const TSharedPtr<IPreLoadScreen> & PreLoadScreen)
```

AST · строки 130–135

```
132 Вызывает check(IsInGameThread())
134 Вызывает PreLoadScreens.Add(PreLoadScreen)
```

<a id="sym-1511882"></a>

## FPreLoadScreenManager::UnRegisterPreLoadScreen

Source/Runtime/PreLoadScreen/Private/PreLoadScreenManager.cpp, строка 137 · function

```
void FPreLoadScreenManager::UnRegisterPreLoadScreen(const TSharedPtr<IPreLoadScreen> & PreLoadScreen)
```

AST · строки 137–164

```
139 Вызывает check(IsInGameThread())
141 Если (PreLoadScreen.IsValid())
143   Объявляет — const int32 IndexOf = PreLoadScreens.IndexOfByKey(PreLoadScreen);
144   Если (PreLoadScreens.IsValidIndex(IndexOf))
146     Если (IndexOf == ActivePreLoadScreenIndex)
148       Вызывает ensureMsgf(false, TEXT("Can't remove an active preloadscreen."))
149       Завершает вызов без значения
152     Объявляет — TSharedPtr<IPreLoadScreen> PreviousActivePreLoadScreen = PreLoadScreens.IsValidIndex(ActivePreLoadScreenIndex) ? PreLoadScreens[ActivePreLoadScreenIndex] : nullptr;
155     Вызывает PreLoadScreen->CleanUp()
156     Вызывает PreLoadScreens.RemoveAtSwap(IndexOf)
158     Если (PreviousActivePreLoadScreen)
160       Записывает в ActivePreLoadScreenIndex значение PreLoadScreens.IndexOfByKey(PreviousActivePreLoadScreen)
```

<a id="sym-1511883"></a>

## FPreLoadScreenManager::PlayFirstPreLoadScreen

Source/Runtime/PreLoadScreen/Private/PreLoadScreenManager.cpp, строка 166 · function

```
bool FPreLoadScreenManager::PlayFirstPreLoadScreen(EPreLoadScreenTypes PreLoadScreenTypeToPlay)
```

AST · строки 166–177

```
168 Цикл — for (int32 PreLoadScreenIndex = 0; PreLoadScreenIndex < PreLoadScreens.Num(); ++PreLoadScreenIndex)
170   Если (PreLoadScreens[PreLoadScreenIndex]->GetPreLoadScreenType() == PreLoadScreenTypeToPlay)
172     Вызывает PlayPreLoadScreenAtIndex(PreLoadScreenIndex)
173     Возвращает true
176 Возвращает false
```

<a id="sym-1511884"></a>

## FPreLoadScreenManager::PlayPreLoadScreenAtIndex

Source/Runtime/PreLoadScreen/Private/PreLoadScreenManager.cpp, строка 179 · function

```
void FPreLoadScreenManager::PlayPreLoadScreenAtIndex(int32 Index)
```

AST · строки 179–232

```
181 Вызывает check(IsInGameThread())
183 Если (IsEngineExitRequested())
187   Завершает вызов без значения
190 Если (ArePreLoadScreensEnabled())
192   Если (ensureAlwaysMsgf(!HasValidActivePreLoadScreen(), TEXT("Call to FPreLoadScreenManager::PlayPreLoadScreenAtIndex when something is already playing.")))
194     Записывает в ActivePreLoadScreenIndex значение Index
195     Если (HasValidActivePreLoadScreen())
197       Объявляет — FScopeLock PreloadScreenLock(&ActivePreloadScreenCriticalSection);
198       Записывает в FPreLoadScreenManager::ActivePreloadScreen значение PreLoadScreens[ActivePreLoadScreenIndex]
201     Если (ensureAlwaysMsgf(HasValidActivePreLoadScreen(), TEXT("Call to FPreLoadScreenManager::PlayPreLoadScreenAtIndex with an invalid index! Nothing will play!")))
203       Объявляет — IPreLoadScreen* ActiveScreen = GetActivePreLoadScreen();
204       Если (ActiveScreen->GetPreLoadScreenType() == EPreLoadScreenTypes::EarlyStartupScreen)
206         Вызывает HandleEarlyStartupPlay()
208       Иначе
208         Если (ActiveScreen->GetPreLoadScreenType() == EPreLoadScreenTypes::EngineLoadingScreen)
210           Вызывает HandleEngineLoadingPlay()
212         Иначе
212           Если (ActiveScreen->GetPreLoadScreenType() == EPreLoadScreenTypes::CustomSplashScreen)
214             Вызывает HandleCustomSplashScreenPlay()
216           Иначе
218             Вызывает UE_LOGF(LogPreLoadScreenManager, Fatal, "Attempting to play an Active PreLoadScreen type that hasn't been implemented inside of PreLoadScreenmanager!")
221     Иначе
224       Объявляет — FScopeLock PreloadScreenLock(&ActivePreloadScreenCriticalSection);
225       Вызывает FPreLoadScreenManager::ActivePreloadScreen.Reset()
228       Записывает в ActivePreLoadScreenIndex значение INDEX_NONE
```

<a id="sym-1511885"></a>

## FPreLoadScreenManager::PlayPreLoadScreenWithTag

Source/Runtime/PreLoadScreen/Private/PreLoadScreenManager.cpp, строка 234 · function

```
bool FPreLoadScreenManager::PlayPreLoadScreenWithTag(FName InTag)
```

AST · строки 234–245

```
236 Цикл — for (int32 PreLoadScreenIndex = 0; PreLoadScreenIndex < PreLoadScreens.Num(); ++PreLoadScreenIndex)
238   Если (PreLoadScreens[PreLoadScreenIndex]->GetPreLoadScreenTag() == InTag)
240     Вызывает PlayPreLoadScreenAtIndex(PreLoadScreenIndex)
241     Возвращает true
244 Возвращает false
```

<a id="sym-1511886"></a>

## FPreLoadScreenManager::HandleEarlyStartupPlay

Source/Runtime/PreLoadScreen/Private/PreLoadScreenManager.cpp, строка 247 · function

```
void FPreLoadScreenManager::HandleEarlyStartupPlay()
```

AST · строки 247–292

```
249 Если (ensureAlwaysMsgf(HasActivePreLoadScreenType(EPreLoadScreenTypes::EarlyStartupScreen), TEXT("Invalid Active PreLoadScreen!")))
251   Объявляет — IPreLoadScreen* PreLoadScreen = GetActivePreLoadScreen();
252   Если (PreLoadScreen)
254     Вызывает SCOPED_BOOT_TIMING("FPreLoadScreenManager::HandleEarlyStartupPlay()")
256     Вызывает PreLoadScreen->OnPlay(MainWindow)
259     Объявляет — TSharedPtr<SWindow> MainWindowPtr = MainWindow.Pin();
260     Если (MainWindowPtr.IsValid() && PreLoadScreen->GetWidget().IsValid())
262       Вызывает MainWindowPtr->SetContent(PreLoadScreen->GetWidget().ToSharedRef())
266     Объявляет — bool bDidDisableScreensaver = false;
267     Если (FPlatformApplicationMisc::IsScreensaverEnabled())
269       Записывает в bDidDisableScreensaver значение FPlatformApplicationMisc::ControlScreensaver(FGenericPlatformApplicationMisc::EScreenSaverAction::Disable)
272     Вызывает FPlatformMisc::HidePlatformStartupScreen()
275     Вызывает SCOPED_BOOT_TIMING("FPreLoadScreenManager::EarlyPlayFrameTick()")
278     Цикл с условием — while (!PreLoadScreen->IsDone() && !IsEngineExitRequested())
280       Вызывает EarlyPlayFrameTick()
284     Если (bDidDisableScreensaver)
286       Вызывает FPlatformApplicationMisc::ControlScreensaver(FGenericPlatformApplicationMisc::EScreenSaverAction::Enable)
289     Вызывает StopPreLoadScreen()
```

<a id="sym-1511887"></a>

## FPreLoadScreenManager::HandleEngineLoadingPlay

Source/Runtime/PreLoadScreen/Private/PreLoadScreenManager.cpp, строка 294 · function

```
void FPreLoadScreenManager::HandleEngineLoadingPlay()
```

AST · строки 294–345

```
296 Если (ensureAlwaysMsgf(HasActivePreLoadScreenType(EPreLoadScreenTypes::EngineLoadingScreen), TEXT("Invalid Active PreLoadScreen!")))
298   Объявляет — IPreLoadScreen* PreLoadScreen = GetActivePreLoadScreen();
299   Если (PreLoadScreen)
301     Объявляет — TSharedPtr<SWindow> MainWindowPtr = MainWindow.Pin();
302     Вызывает PreLoadScreen->OnPlay(MainWindowPtr)
305     Объявляет — TOptional<UE::Slate::FDeprecateVector2DResult> NewScreenSize;
307     Если (PreLoadScreen->GetWidget().IsValid() && VirtualRenderWindow.IsValid())
309       Вызывает VirtualRenderWindow->SetContent(PreLoadScreen->GetWidget().ToSharedRef())
311       Если (MainWindowPtr.IsValid())
313         Объявляет — const UE::Slate::FDeprecateVector2DResult CurrentScreenSize = MainWindowPtr->GetClientSizeInScreen();
314         Если (VirtualRenderWindow->GetClientSizeInScreen() != CurrentScreenSize)
316           Вызывает NewScreenSize.Emplace(CurrentScreenSize)
317           Вызывает VirtualRenderWindow->SetCachedSize(CurrentScreenSize)
323     Если (!bIsResponsibleForRendering && PreLoadScreen->ShouldRender())
325       Записывает в bIsResponsibleForRendering значение true
326       Вызывает IsResponsibleForRenderingDelegate.Broadcast(bIsResponsibleForRendering)
328       Если (NewScreenSize.IsSet() && FSlateApplication::IsInitialized() && MainWindowPtr.IsValid())
331         Вызывает FSlateApplication::Get().GetRenderer()->UpdateFullscreenState(MainWindowPtr.ToSharedRef(), (uint32)NewScreenSize.GetValue().X, (uint32)NewScreenSize.GetValue().Y)
336   Если (WidgetRenderer.IsValid())
338     Если (SyncMechanism == nullptr)
340       Записывает в SyncMechanism значение new FPreLoadScreenSlateSynchMechanism(WidgetRenderer)
341       Вызывает SyncMechanism->Initialize()
```

<a id="sym-1511888"></a>

## FPreLoadScreenManager::HandleCustomSplashScreenPlay

Source/Runtime/PreLoadScreen/Private/PreLoadScreenManager.cpp, строка 347 · function

```
void FPreLoadScreenManager::HandleCustomSplashScreenPlay()
```

AST · строки 347–385

```
349 Если (ensureAlwaysMsgf(HasActivePreLoadScreenType(EPreLoadScreenTypes::CustomSplashScreen), TEXT("Invalid Active PreLoadScreen!")))
351   Объявляет — IPreLoadScreen* PreLoadScreen = GetActivePreLoadScreen();
352   Если (PreLoadScreen && MainWindow.IsValid())
354     Вызывает SCOPED_BOOT_TIMING("FPreLoadScreenManager::HandleCustomSplashScreenPlay()")
356     Вызывает PreLoadScreen->OnPlay(MainWindow.Pin())
358     Если (PreLoadScreen->GetWidget().IsValid())
360       Вызывает MainWindow.Pin()->SetContent(PreLoadScreen->GetWidget().ToSharedRef())
363     Объявляет — bool bDidDisableScreensaver = false;
364     Если (FPlatformApplicationMisc::IsScreensaverEnabled())
366       Записывает в bDidDisableScreensaver значение FPlatformApplicationMisc::ControlScreensaver(FGenericPlatformApplicationMisc::EScreenSaverAction::Disable)
369     Вызывает FPlatformMisc::HidePlatformStartupScreen()
370     Вызывает FPlatformMisc::PlatformHandleSplashScreen(false)
372     Цикл с условием — while (!PreLoadScreen->IsDone())
374       Вызывает EarlyPlayFrameTick()
377     Если (bDidDisableScreensaver)
379       Вызывает FPlatformApplicationMisc::ControlScreensaver(FGenericPlatformApplicationMisc::EScreenSaverAction::Enable)
382     Вызывает StopPreLoadScreen()
```

<a id="sym-1511889"></a>

## FPreLoadScreenManager::StaticRenderTick_RenderThread

Source/Runtime/PreLoadScreen/Private/PreLoadScreenManager.cpp, строка 387 · function

```
void FPreLoadScreenManager::StaticRenderTick_RenderThread(FRHICommandListImmediate & RHICmdList)
```

AST · строки 387–396

```
389 Вызывает LLM_SCOPE(ELLMTag::RenderingThreadMemory)
390 Вызывает check(IsInRenderingThread())
392 Если (ensure(FPreLoadScreenManager::Get()))
394   Вызывает FPreLoadScreenManager::Get()->RenderTick_RenderThread(RHICmdList)
```

<a id="sym-1511890"></a>

## FPreLoadScreenManager::RenderTick_RenderThread

Source/Runtime/PreLoadScreen/Private/PreLoadScreenManager.cpp, строка 398 · function

```
void FPreLoadScreenManager::RenderTick_RenderThread(FRHICommandListImmediate & RHICmdList)
```

AST · строки 398–419

```
401 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
402 Объявляет — float DeltaTime = static_cast<float>(CurrentTime - LastRenderTickTime);
403 Записывает в LastRenderTickTime значение CurrentTime
405 Объявляет — FScopeLock PreloadScreenLock(&ActivePreloadScreenCriticalSection);
406 Объявляет — TSharedPtr<IPreLoadScreen> PinnedActivePreloadScreen = FPreLoadScreenManager::ActivePreloadScreen.Pin();
409 Если (PinnedActivePreloadScreen && bRenderingEnabled)
411   Если (MainWindow.IsValid() && VirtualRenderWindow.IsValid() && !PinnedActivePreloadScreen->IsDone())
413     Операция — GFrameNumberRenderThread++
414     Вызывает PinnedActivePreloadScreen->RenderTick(RHICmdList, DeltaTime)
415     Вызывает RHICmdList.EndFrame()
416     Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources)
```

<a id="sym-1511891"></a>

## FPreLoadScreenManager::HasRegisteredPreLoadScreenType

Source/Runtime/PreLoadScreen/Private/PreLoadScreenManager.cpp, строка 421 · function

```
bool FPreLoadScreenManager::HasRegisteredPreLoadScreenType(EPreLoadScreenTypes PreLoadScreenTypeToCheck) const
```

AST · строки 421–433

```
423 Объявляет — bool HasMatchingRegisteredScreen = false;
424 Перебор — for (const TSharedPtr<IPreLoadScreen>& Screen : PreLoadScreens)
426   Если (Screen.IsValid() && (Screen->GetPreLoadScreenType() == PreLoadScreenTypeToCheck))
428     Записывает в HasMatchingRegisteredScreen значение true
432 Возвращает HasMatchingRegisteredScreen
```

<a id="sym-1511892"></a>

## FPreLoadScreenManager::HasActivePreLoadScreenType

Source/Runtime/PreLoadScreen/Private/PreLoadScreenManager.cpp, строка 435 · function

```
bool FPreLoadScreenManager::HasActivePreLoadScreenType(EPreLoadScreenTypes PreLoadScreenTypeToCheck) const
```

AST · строки 435–438

```
437 Возвращает (HasValidActivePreLoadScreen() && (GetActivePreLoadScreen()->GetPreLoadScreenType() == PreLoadScreenTypeToCheck))
```

<a id="sym-1511893"></a>

## FPreLoadScreenManager::HasValidActivePreLoadScreen

Source/Runtime/PreLoadScreen/Private/PreLoadScreenManager.cpp, строка 440 · function

```
bool FPreLoadScreenManager::HasValidActivePreLoadScreen() const
```

AST · строки 440–444

```
442 Объявляет — IPreLoadScreen* PreLoadScreen = nullptr;
443 Возвращает (PreLoadScreens.IsValidIndex(ActivePreLoadScreenIndex) && PreLoadScreens[ActivePreLoadScreenIndex].IsValid())
```

<a id="sym-1511894"></a>

## FPreLoadScreenManager::GetActivePreLoadScreen

Source/Runtime/PreLoadScreen/Private/PreLoadScreenManager.cpp, строка 446 · function

```
IPreLoadScreen * FPreLoadScreenManager::GetActivePreLoadScreen()
```

AST · строки 446–449

```
448 Возвращает HasValidActivePreLoadScreen() ? PreLoadScreens[ActivePreLoadScreenIndex].Get() : nullptr
```

<a id="sym-1511895"></a>

## FPreLoadScreenManager::GetActivePreLoadScreen

Source/Runtime/PreLoadScreen/Private/PreLoadScreenManager.cpp, строка 451 · function

```
const IPreLoadScreen * FPreLoadScreenManager::GetActivePreLoadScreen() const
```

AST · строки 451–454

```
453 Возвращает HasValidActivePreLoadScreen() ? PreLoadScreens[ActivePreLoadScreenIndex].Get() : nullptr
```

<a id="sym-1511896"></a>

## FPreLoadScreenManager::HasActivePreLoadScreenTypeForEarlyStartup

Source/Runtime/PreLoadScreen/Private/PreLoadScreenManager.cpp, строка 456 · function

```
bool FPreLoadScreenManager::HasActivePreLoadScreenTypeForEarlyStartup() const
```

AST · строки 456–459

```
458 Возвращает HasActivePreLoadScreenType(EPreLoadScreenTypes::EarlyStartupScreen) || HasActivePreLoadScreenType(EPreLoadScreenTypes::CustomSplashScreen)
```

<a id="sym-1511897"></a>

## FPreLoadScreenManager::EarlyPlayFrameTick

Source/Runtime/PreLoadScreen/Private/PreLoadScreenManager.cpp, строка 461 · function

```
void FPreLoadScreenManager::EarlyPlayFrameTick()
```

AST · строки 461–468

```
463 Если (ensureAlwaysMsgf(HasActivePreLoadScreenTypeForEarlyStartup(), TEXT("EarlyPlayFrameTick called without a valid EarlyPreLoadScreen!")))
465   Вызывает GameLogicFrameTick()
466   Вызывает EarlyPlayRenderFrameTick()
```

<a id="sym-1511898"></a>

## FPreLoadScreenManager::GameLogicFrameTick

Source/Runtime/PreLoadScreen/Private/PreLoadScreenManager.cpp, строка 470 · function

```
void FPreLoadScreenManager::GameLogicFrameTick()
```

AST · строки 470–516

```
472 Объявляет — IPreLoadScreen* ActivePreLoadScreen = GetActivePreLoadScreen();
473 Если (ensureAlwaysMsgf(ActivePreLoadScreen, TEXT("Invalid Active PreLoadScreen during GameLogicFameTick!")))
476   Объявляет — const float SleepTime = ActivePreLoadScreen ? ActivePreLoadScreen->GetAddedTickDelay() : 0.f;
477   Если (SleepTime > 0)
479     Вызывает FPlatformProcess::Sleep(SleepTime)
482   Объявляет — double CurrentTime = FPlatformTime::Seconds();
483   Объявляет — float DeltaTime = static_cast<float>(CurrentTime - LastTickTime);
484   Записывает в LastTickTime значение CurrentTime
488   Объявляет — const float MaxTickTime = 5.0;
489   Записывает в DeltaTime значение FMath::Min(DeltaTime, MaxTickTime)
492   Вызывает FTaskGraphInterface::Get().ProcessThreadUntilIdle(ENamedThreads::GameThread)
493   Вызывает FTSTicker::GetCoreTicker().Tick(DeltaTime)
494   Вызывает FThreadManager::Get().Tick()
497   Вызывает PlatformSpecificGameLogicFrameTick()
500   Вызывает ActivePreLoadScreen->Tick(DeltaTime)
503   Вызывает FPlatformApplicationMisc::PumpMessages(true)
505   Вызывает FSlateApplication::Get().PollGameDeviceState()
507   Вызывает FSlateApplication::Get().FinishedInputThisFrame()
509   Вызывает FSlateApplication::Get().GetPlatformApplication()->Tick(DeltaTime)
512   Операция — GFrameCounter++
514   Вызывает UE::Stats::FStats::AdvanceFrame(false)
```

<a id="sym-1511899"></a>

## FPreLoadScreenManager::PlatformSpecificGameLogicFrameTick

Source/Runtime/PreLoadScreen/Private/PreLoadScreenManager.cpp, строка 518 · function

```
void FPreLoadScreenManager::PlatformSpecificGameLogicFrameTick()
```

AST · строки 518–527

```
520 Ветка препроцессора — #if PLATFORM_ANDROID
521   Вызывает Android_PlatformSpecificGameLogicFrameTick()
524 Ветка препроцессора — #if PLATFORM_IOS
525   Вызывает IOS_PlatformSpecificGameLogicFrameTick()
```

<a id="sym-1511900"></a>

## FPreLoadScreenManager::EnableRendering

Source/Runtime/PreLoadScreen/Private/PreLoadScreenManager.cpp, строка 529 · function

```
void FPreLoadScreenManager::EnableRendering(bool bEnabled)
```

Выполняет присваивание bRenderingEnabled из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 529–532

```
531 Записывает в bRenderingEnabled значение bEnabled
```

<a id="sym-1511901"></a>

## FPreLoadScreenManager::EarlyPlayRenderFrameTick

Source/Runtime/PreLoadScreen/Private/PreLoadScreenManager.cpp, строка 534 · function

```
void FPreLoadScreenManager::EarlyPlayRenderFrameTick()
```

AST · строки 534–596

```
536 Если (!bRenderingEnabled || !FSlateApplication::IsInitialized())
540   Вызывает FPlatformProcess::Sleep(0)
541   Завершает вызов без значения
544 Объявляет — IPreLoadScreen* ActivePreLoadScreen = PreLoadScreens[ActivePreLoadScreenIndex].Get();
545 Если (ensureAlwaysMsgf(ActivePreLoadScreen, TEXT("Invalid Active PreLoadScreen during EarlyPlayRenderFrameTick!")))
547   Объявляет — bool bIsResponsibleForRendering_Local = true;
548   Если (!ActivePreLoadScreen->ShouldRender())
550     Записывает в bIsResponsibleForRendering_Local значение false
553   Если (bIsResponsibleForRendering_Local != bIsResponsibleForRendering)
555     Записывает в bIsResponsibleForRendering значение bIsResponsibleForRendering_Local
556     Вызывает IsResponsibleForRenderingDelegate.Broadcast(bIsResponsibleForRendering)
559   Если (bIsResponsibleForRendering_Local)
561     Объявляет — FSlateApplication& SlateApp = FSlateApplication::Get();
562     Объявляет — float SlateDeltaTime = SlateApp.GetDeltaTime();
565     Вызывает ENQUEUE_RENDER_COMMAND(BeginPreLoadScreenFrame)( [this, SlateDeltaTime](FRHICommandListImmediate& RHICmdList) { FScopeLock PreloadScreenLock(&ActivePreloadScreenCriticalSection); TSharedPtr<IPreLoadScreen> PinnedActivePreloadScreen = FPreLoadScreenManager::ActivePreloadScreen.Pin(); // this is still valid because we do a FlushRenderingCommands in StopPreLoadScreen if (FPreLoadScreenManager::bRenderingEnabled && PinnedActivePreloadScreen && !bHasRenderPreLoadScreenFrame_RenderThread) { GFrameNumberRenderThread++; bHasRenderPreLoadScreenFrame_RenderThread = true; PinnedActivePreloadScreen->RenderTick(RHICmdList, SlateDeltaTime); } })
581     Вызывает SlateApp.Tick()
584     Вызывает SlateApp.GetRenderer()->Sync()
586     Вызывает ENQUEUE_RENDER_COMMAND(FinishPreLoadScreenFrame)( [this](FRHICommandListImmediate& RHICmdList) { // this is still valid because we do a FlushRenderingCommands in StopPreLoadScreen bHasRenderPreLoadScreenFrame_RenderThread = false; RHICmdList.EndFrame(); RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources); })
```

<a id="sym-1511902"></a>

## FPreLoadScreenManager::EarlyPlayRenderFrameTick::__anon9e5e2a4b0102

Source/Runtime/PreLoadScreen/Private/PreLoadScreenManager.cpp, строка 567 · function

```
FPreLoadScreenManager::EarlyPlayRenderFrameTick::__anon9e5e2a4b0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 567–579

```
566 Захват лямбды — [this, SlateDeltaTime]
568 Объявляет — FScopeLock PreloadScreenLock(&ActivePreloadScreenCriticalSection);
569 Объявляет — TSharedPtr<IPreLoadScreen> PinnedActivePreloadScreen = FPreLoadScreenManager::ActivePreloadScreen.Pin();
572 Если (FPreLoadScreenManager::bRenderingEnabled && PinnedActivePreloadScreen && !bHasRenderPreLoadScreenFrame_RenderThread)
574   Операция — GFrameNumberRenderThread++
576   Записывает в bHasRenderPreLoadScreenFrame_RenderThread значение true
577   Вызывает PinnedActivePreloadScreen->RenderTick(RHICmdList, SlateDeltaTime)
```

<a id="sym-1511903"></a>

## FPreLoadScreenManager::EarlyPlayRenderFrameTick::__anon9e5e2a4b0202

Source/Runtime/PreLoadScreen/Private/PreLoadScreenManager.cpp, строка 588 · function

```
FPreLoadScreenManager::EarlyPlayRenderFrameTick::__anon9e5e2a4b0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 588–593

```
587 Захват лямбды — [this]
590 Записывает в bHasRenderPreLoadScreenFrame_RenderThread значение false
591 Вызывает RHICmdList.EndFrame()
592 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources)
```

<a id="sym-1511904"></a>

## FPreLoadScreenManager::StopPreLoadScreen

Source/Runtime/PreLoadScreen/Private/PreLoadScreenManager.cpp, строка 598 · function

```
void FPreLoadScreenManager::StopPreLoadScreen()
```

AST · строки 598–611

```
600 Вызывает check(IsInGameThread())
602 Если (HasValidActivePreLoadScreen())
604   Если (ensureMsgf(HasActivePreLoadScreenTypeForEarlyStartup(), TEXT("WaitForEngineLoadingScreenToFinish should be called when using an EngineLoadingScreen.")))
606     Вызывает HandleStopPreLoadScreen()
609   Вызывает FlushRenderingCommands()
```

<a id="sym-1511905"></a>

## FPreLoadScreenManager::HandleStopPreLoadScreen

Source/Runtime/PreLoadScreen/Private/PreLoadScreenManager.cpp, строка 613 · function

```
void FPreLoadScreenManager::HandleStopPreLoadScreen()
```

AST · строки 613–638

```
616 Если (HasValidActivePreLoadScreen())
618   Вызывает PreLoadScreens[ActivePreLoadScreenIndex]->OnStop()
622 Объявляет — FScopeLock PreloadScreenLock(&ActivePreloadScreenCriticalSection);
623 Вызывает FPreLoadScreenManager::ActivePreloadScreen.Reset()
626 Записывает в ActivePreLoadScreenIndex значение -1
629 Если (MainWindow.IsValid())
631   Вызывает MainWindow.Pin()->SetContent(SNullWidget::NullWidget)
633 Если (VirtualRenderWindow.IsValid())
635   Вызывает VirtualRenderWindow->SetContent(SNullWidget::NullWidget)
```

<a id="sym-1511906"></a>

## FPreLoadScreenManager::PassPreLoadScreenWindowBackToGame

Source/Runtime/PreLoadScreen/Private/PreLoadScreenManager.cpp, строка 640 · function

```
void FPreLoadScreenManager::PassPreLoadScreenWindowBackToGame() const
```

AST · строки 640–654

```
642 Если (IsUsingMainWindow())
644   Объявляет — UGameEngine* GameEngine = Cast<UGameEngine>(GEngine);
645   Если (MainWindow.IsValid() && GameEngine)
647     Записывает в GameEngine->GameViewportWindow значение MainWindow
649   Иначе
651     Вызывает UE_LOGF(LogPreLoadScreenManager, Warning, "FPreLoadScreenManager::PassLoadingScreenWindowBackToGame failed.  No Window")
```

<a id="sym-1511907"></a>

## FPreLoadScreenManager::IsUsingMainWindow

Source/Runtime/PreLoadScreen/Private/PreLoadScreenManager.cpp, строка 656 · function

```
bool FPreLoadScreenManager::IsUsingMainWindow() const
```

Возвращает результат MainWindow.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 656–659

```
658 Возвращает MainWindow.IsValid()
```

<a id="sym-1511908"></a>

## FPreLoadScreenManager::GetRenderWindow

Source/Runtime/PreLoadScreen/Private/PreLoadScreenManager.cpp, строка 661 · function

```
TSharedPtr<SWindow> FPreLoadScreenManager::GetRenderWindow()
```

AST · строки 661–664

```
663 Возвращает MainWindow.IsValid() ? MainWindow.Pin() : nullptr
```

<a id="sym-1511909"></a>

## FPreLoadScreenManager::WaitForEngineLoadingScreenToFinish

Source/Runtime/PreLoadScreen/Private/PreLoadScreenManager.cpp, строка 666 · function

```
void FPreLoadScreenManager::WaitForEngineLoadingScreenToFinish()
```

AST · строки 666–703

```
668 Вызывает check(IsInGameThread())
673 Если (HasActivePreLoadScreenType(EPreLoadScreenTypes::EngineLoadingScreen))
675   Объявляет — IPreLoadScreen* ActivePreLoadScreen = GetActivePreLoadScreen();
678   Если (ActivePreLoadScreen)
680     Объявляет — TSharedPtr<SWidget> Widget = ActivePreLoadScreen->GetWidget();
681     Если (Widget.IsValid())
683       Вызывает FSlateApplication::Get().SetAllUserFocus(Widget)
687   Цикл с условием — while (ActivePreLoadScreen && !ActivePreLoadScreen->IsDone())
689     Вызывает GameLogicFrameTick()
694 Если (SyncMechanism != nullptr)
696   Вызывает SyncMechanism->DestroySlateThread()
698   Операция — delete SyncMechanism
699   Записывает в SyncMechanism значение nullptr
702 Вызывает HandleStopPreLoadScreen()
```

<a id="sym-1511910"></a>

## FPreLoadScreenManager::SetEngineLoadingComplete

Source/Runtime/PreLoadScreen/Private/PreLoadScreenManager.cpp, строка 705 · function

```
void FPreLoadScreenManager::SetEngineLoadingComplete(bool IsEngineLoadingFinished)
```

AST · строки 705–714

```
707 Записывает в bIsEngineLoadingComplete значение IsEngineLoadingFinished
709 Объявляет — IPreLoadScreen* PreLoadScreen = GetActivePreLoadScreen();
710 Если (PreLoadScreen)
712   Вызывает PreLoadScreen->SetEngineLoadingFinished(IsEngineLoadingFinished)
```

<a id="sym-1511911"></a>

## FPreLoadScreenManager::ArePreLoadScreensEnabled

Source/Runtime/PreLoadScreen/Private/PreLoadScreenManager.cpp, строка 716 · function

```
bool FPreLoadScreenManager::ArePreLoadScreensEnabled()
```

AST · строки 716–725

```
718 Объявляет — bool bEnabled = !GIsEditor && !IsRunningDedicatedServer() && !IsRunningCommandlet() && GUseThreadedRendering;
720 Ветка препроцессора — #if !UE_BUILD_SHIPPING
721   Обновляет bEnabled операцией &= с !FParse::Param(FCommandLine::Get(), TEXT("NoLoadingScreen"))
724 Возвращает bEnabled
```

<a id="sym-1511912"></a>

## FPreLoadScreenManager::CleanUpResources

Source/Runtime/PreLoadScreen/Private/PreLoadScreenManager.cpp, строка 727 · function

```
void FPreLoadScreenManager::CleanUpResources()
```

AST · строки 727–757

```
731 Объявляет — bool bHasActiPreLoadScreen = HasValidActivePreLoadScreen();
732 Вызывает ensureMsgf(!bHasActiPreLoadScreen, TEXT("StopPreLoadScreen or WaitForEngineLoadingScreenToFinish (if EngineLoadingScreen) should be called before we destroy the Screen Manager."))
734 Если (SyncMechanism)
736   Вызывает SyncMechanism->DestroySlateThread()
737   Операция — delete SyncMechanism
738   Записывает в SyncMechanism значение nullptr
741 Перебор — for (TSharedPtr<IPreLoadScreen>& PreLoadScreen : PreLoadScreens)
743   Если (PreLoadScreen.IsValid())
745     Вызывает PreLoadScreen->CleanUp()
748   Вызывает PreLoadScreen.Reset()
751 Вызывает OnPreLoadScreenManagerCleanUp.Broadcast()
756 Вызывает BeginCleanup(&FPreLoadSettingsContainerBase::Get())
```

<a id="sym-1511913"></a>

## FPreLoadScreenManager::Android_PlatformSpecificGameLogicFrameTick

Source/Runtime/PreLoadScreen/Private/PreLoadScreenManager.cpp, строка 760 · function

```
void FPreLoadScreenManager::Android_PlatformSpecificGameLogicFrameTick()
```

AST · строки 760–766

```
762 Ветка препроцессора — #if USE_ANDROID_EVENTS
764   Вызывает FAppEventManager::GetInstance()->Tick()
```

<a id="sym-1511914"></a>

## FPreLoadScreenManager::IOS_PlatformSpecificGameLogicFrameTick

Source/Runtime/PreLoadScreen/Private/PreLoadScreenManager.cpp, строка 770 · function

```
void FPreLoadScreenManager::IOS_PlatformSpecificGameLogicFrameTick()
```

AST с фрагментами · строки 770–774

```
773 Фрагмент с неоднозначным синтаксисом — [FAppleAsyncTask ProcessAsyncTasks]
773 Операция — ;
```

<a id="sym-1511915"></a>

## FPreLoadSettingsContainerBase::~FPreLoadSettingsContainerBase

Source/Runtime/PreLoadScreen/Private/PreLoadSettingsContainer.cpp, строка 18 · function

```
FPreLoadSettingsContainerBase::~FPreLoadSettingsContainerBase()
```

AST · строки 18–31

```
20 Перебор — for (auto& KVPair : BrushResources)
22   Вызывает FSlateApplication::Get().GetRenderer()->ReleaseDynamicResource(*KVPair.Value)
23   Операция — delete KVPair.Value
25 Вызывает BrushResources.Empty()
26 Вызывает LocalizedTextResources.Empty()
27 Вызывает FontResources.Empty()
28 Вызывает ScreenGroupings.Empty()
30 Записывает в Instance значение nullptr
```

<a id="sym-1511916"></a>

## FPreLoadSettingsContainerBase::AddReferencedObjects

Source/Runtime/PreLoadScreen/Private/PreLoadSettingsContainer.cpp, строка 33 · function

```
void FPreLoadSettingsContainerBase::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 33–39

```
35 Перебор — for (auto& KVPair : BrushResources)
37   Вызывает KVPair.Value->AddReferencedObjects(Collector)
```

<a id="sym-1511917"></a>

## FPreLoadSettingsContainerBase::IsValidBrushConfig

Source/Runtime/PreLoadScreen/Private/PreLoadSettingsContainer.cpp, строка 41 · function

```
bool FPreLoadSettingsContainerBase::IsValidBrushConfig(TArray<FString> & SplitConfigEntry)
```

AST · строки 41–44

```
43 Возвращает (SplitConfigEntry.Num() == 4)
```

<a id="sym-1511918"></a>

## FPreLoadSettingsContainerBase::ParseBrushConfigEntry

Source/Runtime/PreLoadScreen/Private/PreLoadSettingsContainer.cpp, строка 46 · function

```
void FPreLoadSettingsContainerBase::ParseBrushConfigEntry(const FString & ConfigEntry)
```

AST · строки 46–107

```
48 Если (ensureAlwaysMsgf(!ConfigEntry.IsEmpty(), TEXT("Attempt to parse empty ConfigEntry!")))
50   Объявляет — bool bWasValidEntry = true;
52   Объявляет — TArray<FString> BrushComponents;
53   Вызывает ConfigEntry.ParseIntoArray(BrushComponents, TEXT("("), true)
55   Объявляет — TArray<FString> BasicBrushComponents;
56   Вызывает BrushComponents[0].ParseIntoArray(BasicBrushComponents, TEXT(","), true)
58   Объявляет — TArray<FString> LoadingGroupIdentifiers;
60   Если (BrushComponents.Num() == 1)
62     Вызывает LoadingGroupIdentifiers.Add(DefaultInitialLoadingGroupIdentifier)
64   Иначе
64     Если (BrushComponents.Num() == 2)
66       Объявляет — TArray<FString> LoadingIdentifiersForBrush;
67       Вызывает BrushComponents[1].ParseIntoArray(LoadingIdentifiersForBrush, TEXT(","), true)
69       Перебор — for (FString LoadingIdentifier : LoadingIdentifiersForBrush)
71         Вызывает LoadingIdentifier.TrimStartAndEndInline()
72         Вызывает LoadingIdentifier.RemoveFromStart("(")
73         Вызывает LoadingIdentifier.RemoveFromEnd(")")
74         Вызывает LoadingIdentifier.RemoveFromEnd(")")
76         Вызывает LoadingGroupIdentifiers.Add(LoadingIdentifier)
81   Записывает в bWasValidEntry значение bWasValidEntry && (LoadingGroupIdentifiers.Num() > 0) && IsValidBrushConfig(BasicBrushComponents)
83   Если (ensureAlwaysMsgf(bWasValidEntry, TEXT("Invalid Custom Brush in config. Exptected Format: +CustomImageBrushes=(Identifier,Filename,Width,Height,LoadGroupIdentifier) or +CustomImageBrushes=(Identifier,Filename,Width,Height). Config Entry: %s"), *ConfigEntry))
86     Объявляет — FString Identifier = BasicBrushComponents[0];
87     Вызывает Identifier.TrimStartAndEndInline()
88     Вызывает Identifier.RemoveFromStart("(")
90     Объявляет — FString FilePath = ConvertIfPluginRelativeContentPath(BasicBrushComponents[1]);
92     Объявляет — float Width = FCString::Atof(*BasicBrushComponents[2]);
93     Объявляет — float Height = FCString::Atof(*BasicBrushComponents[3]);
95     Объявляет — FCustomBrushDefine NewBrushDefine(Identifier, FilePath, FVector2D(Width, Height));
97     Перебор — for (const FString& LoadingGroupIdentifier : LoadingGroupIdentifiers)
99       Объявляет — FCustomBrushLoadingGroup* FoundBrushLoadingGroup = BrushLoadingGroups.Find(*LoadingGroupIdentifier);
100       Если (ensureAlwaysMsgf((FoundBrushLoadingGroup != nullptr), TEXT("LoadingGroup not found for parsed LoadingGroupIdentifier %s. Config Entry: %s"), *LoadingGroupIdentifier, *ConfigEntry))
102         Вызывает FoundBrushLoadingGroup->CustomBrushDefinesToLoad.Add(NewBrushDefine)
```

<a id="sym-1511919"></a>

## FPreLoadSettingsContainerBase::IsValidFontConfigString

Source/Runtime/PreLoadScreen/Private/PreLoadSettingsContainer.cpp, строка 109 · function

```
bool FPreLoadSettingsContainerBase::IsValidFontConfigString(TArray<FString> & SplitConfigEntry)
```

AST · строки 109–112

```
111 Возвращает (SplitConfigEntry.Num() == 3)
```

<a id="sym-1511920"></a>

## FPreLoadSettingsContainerBase::ParseFontConfigEntry

Source/Runtime/PreLoadScreen/Private/PreLoadSettingsContainer.cpp, строка 114 · function

```
void FPreLoadSettingsContainerBase::ParseFontConfigEntry(const FString & SplitConfigEntry)
```

AST · строки 114–139

```
116 Объявляет — TArray<FString> FontComponents;
117 Вызывает SplitConfigEntry.ParseIntoArray(FontComponents, TEXT(","), true)
118 Если (ensureAlwaysMsgf(IsValidFontConfigString(FontComponents), TEXT("Invalid Font Entry in config: Expected Format: +CustomFont=(FontIdentifier, Language, FileName) Config Entry: %s"), *SplitConfigEntry))
120   Объявляет — FString Identifier = FontComponents[0];
121   Вызывает Identifier.TrimStartAndEndInline()
122   Вызывает Identifier.RemoveFromStart("(")
124   Объявляет — FString Language = FontComponents[1];
125   Вызывает Language.TrimStartAndEndInline()
127   Объявляет — FString FilePath = FontComponents[2];
128   Вызывает FilePath.TrimStartAndEndInline()
129   Вызывает FilePath.RemoveFromEnd(TEXT(")"))
132   Если (FilePath != UseSystemFontOverride)
134     Записывает в FilePath значение ConvertIfPluginRelativeContentPath(FilePath)
137   Вызывает BuildCustomFont(Identifier, Language, FilePath)
```

<a id="sym-1511921"></a>

## FPreLoadSettingsContainerBase::ParseLoadingGroups

Source/Runtime/PreLoadScreen/Private/PreLoadSettingsContainer.cpp, строка 141 · function

```
void FPreLoadSettingsContainerBase::ParseLoadingGroups(TArray<FString> & LoadingGroupIdentifiers)
```

AST · строки 141–157

```
144 Если (LoadingGroupIdentifiers.Num() == 0)
146   Вызывает ScreenOrderByLoadingGroups.FindOrAdd(*DefaultInitialLoadingGroupIdentifier)
147   Вызывает BrushLoadingGroups.FindOrAdd(*DefaultInitialLoadingGroupIdentifier)
149 Иначе
151   Перебор — for (const FString& LoadingGroupIdentifier : LoadingGroupIdentifiers)
153     Вызывает ScreenOrderByLoadingGroups.FindOrAdd(*LoadingGroupIdentifier)
154     Вызывает BrushLoadingGroups.FindOrAdd(*LoadingGroupIdentifier)
```

<a id="sym-1511922"></a>

## FPreLoadSettingsContainerBase::ParseAllScreenOrderEntries

Source/Runtime/PreLoadScreen/Private/PreLoadSettingsContainer.cpp, строка 159 · function

```
void FPreLoadSettingsContainerBase::ParseAllScreenOrderEntries(TArray<FString> & LoadingGroupsEntries,TArray<FString> & ScreenOrderEntries)
```

AST · строки 159–165

```
161 Перебор — for (const FString& ScreenOrderEntry : ScreenOrderEntries)
163   Вызывает ParseScreenOrderConfigString(ScreenOrderEntry)
```

<a id="sym-1511923"></a>

## FPreLoadSettingsContainerBase::ParseScreenOrderConfigString

Source/Runtime/PreLoadScreen/Private/PreLoadSettingsContainer.cpp, строка 167 · function

```
void FPreLoadSettingsContainerBase::ParseScreenOrderConfigString(const FString & ScreenOrderEntry)
```

AST · строки 167–213

```
169 Объявляет — TArray<FString> ScreenOrderComponents;
170 Вызывает ScreenOrderEntry.ParseIntoArray(ScreenOrderComponents, TEXT(","), true)
172 Объявляет — FString LoadingGroupIdentifier;
173 Объявляет — FString ScreenGroupingIdentifier;
176 Если (ScreenOrderComponents.Num() == 1)
179   Записывает в LoadingGroupIdentifier значение DefaultInitialLoadingGroupIdentifier
180   Записывает в ScreenGroupingIdentifier значение ScreenOrderComponents[0]
182 Иначе
182   Если (ScreenOrderComponents.Num() == 2)
184     Записывает в LoadingGroupIdentifier значение ScreenOrderComponents[0]
185     Записывает в ScreenGroupingIdentifier значение ScreenOrderComponents[1]
187   Иначе
189     Вызывает ensureAlwaysMsgf(false, TEXT("Invalid ScreenOrder config entry! Expected format is either +ScreenOrders=(LoadingGroupsIdentifier,ScreenGroupingsIdentifier) or +ScreenOrders=(ScreenGroupingsIdentifier). Found: %s"), *ScreenOrderEntry)
190     Завершает вызов без значения
194 Вызывает LoadingGroupIdentifier.RemoveSpacesInline()
195 Вызывает LoadingGroupIdentifier.RemoveFromStart("(")
196 Вызывает ScreenGroupingIdentifier.RemoveSpacesInline()
197 Вызывает ScreenGroupingIdentifier.RemoveFromStart("(")
198 Вызывает ScreenGroupingIdentifier.RemoveFromEnd(")")
200 Если (ensureAlwaysMsgf((!LoadingGroupIdentifier.IsEmpty() && !ScreenGroupingIdentifier.IsEmpty()), TEXT("No valid Loading Group Identifier or ScreenGroupingIdentifier found for ScreenOrderEntry! %s"), *ScreenOrderEntry))
202   Объявляет — FScreenOrderByLoadingGroup* FoundLoadingGroup = ScreenOrderByLoadingGroups.Find(*LoadingGroupIdentifier);
203   Объявляет — FScreenGroupingBase* FoundScreenGrouping = ScreenGroupings.Find(*ScreenGroupingIdentifier);
205   Если (ensureAlwaysMsgf((FoundLoadingGroup != nullptr), TEXT("Did not find LoadingGroup definition for LoadingGroup %s for entry  %s"), *LoadingGroupIdentifier, *ScreenOrderEntry))
207     Если (ensureAlwaysMsgf((FoundScreenGrouping != nullptr), TEXT("Did not find ScreenGrouping definition for ScreenGrouping %s for entry  %s"), *ScreenGroupingIdentifier, *ScreenOrderEntry))
209       Вызывает FoundLoadingGroup->ScreenGroupings.Add(*ScreenGroupingIdentifier)
```

<a id="sym-1511924"></a>

## FPreLoadSettingsContainerBase::PerformInitialAssetLoad

Source/Runtime/PreLoadScreen/Private/PreLoadSettingsContainer.cpp, строка 215 · function

```
void FPreLoadSettingsContainerBase::PerformInitialAssetLoad()
```

AST · строки 215–223

```
218 Объявляет — FCustomBrushLoadingGroup* FoundDefaultLoadingGroup = BrushLoadingGroups.Find(*DefaultInitialLoadingGroupIdentifier);
219 Если (FoundDefaultLoadingGroup != nullptr)
221   Вызывает LoadGrouping(*DefaultInitialLoadingGroupIdentifier)
```

<a id="sym-1511925"></a>

## FPreLoadSettingsContainerBase::LoadGrouping

Source/Runtime/PreLoadScreen/Private/PreLoadSettingsContainer.cpp, строка 225 · function

```
void FPreLoadSettingsContainerBase::LoadGrouping(FName Identifier)
```

AST · строки 225–238

```
227 Объявляет — FCustomBrushLoadingGroup* FoundBrushLoadingGroup = BrushLoadingGroups.Find(*Identifier.ToString());
228 Если (ensureAlwaysMsgf((FoundBrushLoadingGroup != nullptr), TEXT("Could not find LoadGrouping for identifier:%s"), *Identifier.ToString()))
231   Записывает в CurrentLoadGroup значение Identifier
233   Перебор — for (FCustomBrushDefine& BrushDefine : FoundBrushLoadingGroup->CustomBrushDefinesToLoad)
235     Вызывает CreateCustomSlateImageBrush(BrushDefine.BrushIdentifier, BrushDefine.FilePath, BrushDefine.Size)
```

<a id="sym-1511926"></a>

## FPreLoadSettingsContainerBase::BuildCustomFont

Source/Runtime/PreLoadScreen/Private/PreLoadSettingsContainer.cpp, строка 240 · function

```
void FPreLoadSettingsContainerBase::BuildCustomFont(const FString & FontIdentifier,const FString & Language,const FString & FilePath)
```

AST · строки 240–362

```
242 Объявляет — const bool bIsUsingSystemFont = (FilePath == UseSystemFontOverride);
245 Если (bIsUsingSystemFont)
247   Вызывает BuildSystemFontFile()
251 Объявляет — TSharedPtr<FStandaloneCompositeFont>& FontToBuild = FontResources.FindOrAdd(*FontIdentifier);
252 Если (!FontToBuild.IsValid())
254   Записывает в FontToBuild значение MakeShared<FStandaloneCompositeFont>()
257 Если (ensureAlwaysMsgf(FontToBuild.IsValid(), TEXT("Error creating custom font!")))
260   Объявляет — FString FilePathToUse = bIsUsingSystemFont ? GetSystemFontFilePath() : FilePath;
263   Если (Language.Equals(TEXT("en")))
265     Вызывает FontToBuild->DefaultTypeface.AppendFont(*FontIdentifier, FilePathToUse, EFontHinting::Default, EFontLoadingPolicy::LazyLoad)
268   Иначе
270     Объявляет — TArray<EUnicodeBlockRange> BlockRangesForLanguage;
272     Если (Language.Equals(TEXT("ar"), ESearchCase::IgnoreCase))
274       Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::Arabic)
275       Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::ArabicExtendedA)
276       Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::ArabicMathematicalAlphabeticSymbols)
277       Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::ArabicPresentationFormsA)
278       Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::ArabicPresentationFormsB)
279       Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::ArabicSupplement)
282     Иначе
282       Если (Language.Equals(TEXT("ja"), ESearchCase::IgnoreCase))
284         Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::CJKCompatibility)
285         Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::CJKCompatibilityForms)
286         Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::CJKCompatibilityIdeographs)
287         Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::CJKCompatibilityIdeographsSupplement)
288         Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::CJKRadicalsSupplement)
289         Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::CJKStrokes)
290         Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::CJKSymbolsAndPunctuation)
291         Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::CJKUnifiedIdeographs)
292         Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::CJKUnifiedIdeographsExtensionA)
293         Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::CJKUnifiedIdeographsExtensionB)
294         Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::CJKUnifiedIdeographsExtensionC)
295         Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::CJKUnifiedIdeographsExtensionD)
296         Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::CJKUnifiedIdeographsExtensionE)
297         Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::EnclosedCJKLettersAndMonths)
298         Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::Hiragana)
299         Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::Katakana)
300         Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::KatakanaPhoneticExtensions)
301         Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::Kanbun)
302         Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::HalfwidthAndFullwidthForms)
305       Иначе
305         Если (Language.Equals(TEXT("ko"), ESearchCase::IgnoreCase))
307           Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::HangulJamo)
308           Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::HangulJamoExtendedA)
309           Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::HangulJamoExtendedB)
310           Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::HangulCompatibilityJamo)
311           Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::HangulSyllables)
314         Иначе
314           Если (Language.Equals(TEXT("zh-hans"), ESearchCase::IgnoreCase))
316             Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::CJKCompatibility)
317             Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::CJKCompatibilityForms)
318             Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::CJKCompatibilityIdeographs)
319             Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::CJKCompatibilityIdeographsSupplement)
320             Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::CJKRadicalsSupplement)
321             Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::CJKStrokes)
322             Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::CJKSymbolsAndPunctuation)
323             Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::CJKUnifiedIdeographs)
324             Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::CJKUnifiedIdeographsExtensionA)
325             Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::CJKUnifiedIdeographsExtensionB)
326             Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::CJKUnifiedIdeographsExtensionC)
327             Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::CJKUnifiedIdeographsExtensionD)
328             Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::CJKUnifiedIdeographsExtensionE)
329             Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::EnclosedCJKLettersAndMonths)
332           Иначе
332             Если (Language.Equals(TEXT("zh-hant"), ESearchCase::IgnoreCase))
334               Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::CJKCompatibility)
335               Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::CJKCompatibilityForms)
336               Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::CJKCompatibilityIdeographs)
337               Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::CJKCompatibilityIdeographsSupplement)
338               Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::CJKRadicalsSupplement)
339               Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::CJKStrokes)
340               Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::CJKSymbolsAndPunctuation)
341               Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::CJKUnifiedIdeographs)
342               Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::CJKUnifiedIdeographsExtensionA)
343               Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::CJKUnifiedIdeographsExtensionB)
344               Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::CJKUnifiedIdeographsExtensionC)
345               Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::CJKUnifiedIdeographsExtensionD)
346               Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::CJKUnifiedIdeographsExtensionE)
347               Вызывает BlockRangesForLanguage.Add(EUnicodeBlockRange::EnclosedCJKLettersAndMonths)
351     Объявляет — FCompositeSubFont& SubFont = FontToBuild->SubTypefaces[FontToBuild->SubTypefaces.AddDefaulted()];
352     Вызывает SubFont.Cultures.Append(Language)
353     Перебор — for (EUnicodeBlockRange& BlockRange : BlockRangesForLanguage)
355       Вызывает SubFont.CharacterRanges.Add(FUnicodeBlockRange::GetUnicodeBlockRange(BlockRange).GetRange())
359     Вызывает SubFont.Typeface.AppendFont(*FontIdentifier, FilePathToUse, EFontHinting::Default, EFontLoadingPolicy::LazyLoad)
```

<a id="sym-1511927"></a>

## FPreLoadSettingsContainerBase::GetSystemFontFilePath

Source/Runtime/PreLoadScreen/Private/PreLoadSettingsContainer.cpp, строка 364 · function

```
const FString FPreLoadSettingsContainerBase::GetSystemFontFilePath() const
```

AST · строки 364–367

```
366 Возвращает FPaths::EngineIntermediateDir() / TEXT("DefaultSystemFont.ttf")
```

<a id="sym-1511928"></a>

## FPreLoadSettingsContainerBase::BuildSystemFontFile

Source/Runtime/PreLoadScreen/Private/PreLoadSettingsContainer.cpp, строка 369 · function

```
bool FPreLoadSettingsContainerBase::BuildSystemFontFile()
```

AST · строки 369–382

```
371 Если (!HasCreatedSystemFontFile)
373   Объявляет — const TArray<uint8> FontBytes = FPlatformMisc::GetSystemFontBytes();
374   Если (FontBytes.Num() > 0)
376     Записывает в HasCreatedSystemFontFile значение FFileHelper::SaveArrayToFile(FontBytes, *GetSystemFontFilePath())
380 Вызывает ensureAlwaysMsgf(HasCreatedSystemFontFile, TEXT("Failed to create system font!"))
381 Возвращает HasCreatedSystemFontFile
```

<a id="sym-1511929"></a>

## FPreLoadSettingsContainerBase::IsValidLocalizedTextConfigString

Source/Runtime/PreLoadScreen/Private/PreLoadSettingsContainer.cpp, строка 384 · function

```
bool FPreLoadSettingsContainerBase::IsValidLocalizedTextConfigString(TArray<FString> & SplitConfigEntry)
```

AST · строки 384–387

```
386 Возвращает (SplitConfigEntry.Num() >= 4)
```

<a id="sym-1511930"></a>

## FPreLoadSettingsContainerBase::ParseLocalizedTextConfigString

Source/Runtime/PreLoadScreen/Private/PreLoadSettingsContainer.cpp, строка 389 · function

```
void FPreLoadSettingsContainerBase::ParseLocalizedTextConfigString(const FString & ConfigEntry)
```

AST · строки 389–430

```
391 Объявляет — TArray<FString> LocalizedTextComponents;
392 Вызывает ConfigEntry.ParseIntoArray(LocalizedTextComponents, TEXT(","), true)
393 Если (ensureAlwaysMsgf(IsValidLocalizedTextConfigString(LocalizedTextComponents), TEXT("Invalid Localized Text Entry in config: Expected Format: +LocalizedText=(TextIdentifier, NSLOCTEXT(Namespace, Key, Localized Text) or +LocalizedText=(TextIdentifier, Namespace, Key, Text) Config Entry: %s"), *ConfigEntry))
396   Объявляет — FString Identifier = LocalizedTextComponents[0];
397   Вызывает Identifier.TrimStartAndEndInline()
398   Вызывает Identifier.RemoveFromStart("(")
401   Объявляет — FString LocNameSpace = LocalizedTextComponents[1];
402   Вызывает LocNameSpace.TrimStartAndEndInline()
403   Вызывает LocNameSpace.RemoveFromStart("NSLOCTEXT(")
404   Вызывает LocNameSpace.RemoveFromStart("\"")
405   Вызывает LocNameSpace.RemoveFromEnd("\"")
408   Объявляет — FString LocIdentifier = LocalizedTextComponents[2];
409   Вызывает LocIdentifier.TrimStartAndEndInline()
410   Вызывает LocIdentifier.RemoveFromStart("\"")
411   Вызывает LocIdentifier.RemoveFromEnd("\"")
414   Объявляет — TArray<FString> LocInitialValueArray;
415   Цикл — for (int32 i = 3; i < LocalizedTextComponents.Num(); ++i)
417     Вызывает LocInitialValueArray.Add(LocalizedTextComponents[i])
420   Объявляет — FString LocInitialValue = FString::Join(LocInitialValueArray, TEXT(","));
421   Вызывает LocInitialValue.TrimStartAndEndInline()
422   Вызывает LocInitialValue.RemoveFromStart("\"")
423   Вызывает LocInitialValue.RemoveFromEnd(")")
424   Вызывает LocInitialValue.RemoveFromEnd(")")
425   Вызывает LocInitialValue.RemoveFromEnd("\"")
428   Вызывает AddLocalizedText(Identifier, FText::AsLocalizable_Advanced(MoveTemp(LocNameSpace), MoveTemp(LocIdentifier), MoveTemp(LocInitialValue)))
```

<a id="sym-1511931"></a>

## FPreLoadSettingsContainerBase::IsValidScreenGrooupingConfigString

Source/Runtime/PreLoadScreen/Private/PreLoadSettingsContainer.cpp, строка 432 · function

```
bool FPreLoadSettingsContainerBase::IsValidScreenGrooupingConfigString(TArray<FString> & SplitConfigEntry)
```

AST · строки 432–435

```
434 Возвращает (SplitConfigEntry.Num() == 4)
```

<a id="sym-1511932"></a>

## FPreLoadSettingsContainerBase::ParseScreenGroupingConfigString

Source/Runtime/PreLoadScreen/Private/PreLoadSettingsContainer.cpp, строка 437 · function

```
void FPreLoadSettingsContainerBase::ParseScreenGroupingConfigString(const FString & ConfigEntry)
```

AST · строки 437–460

```
439 Объявляет — TArray<FString> ScreenGroupingComponents;
440 Вызывает ConfigEntry.ParseIntoArray(ScreenGroupingComponents, TEXT(","), true)
442 Если (ensureAlwaysMsgf(IsValidScreenGrooupingConfigString(ScreenGroupingComponents), TEXT("Invalid ScreenGrouping Entry in config: Expected Format: +ScreenGrouping(ScreenIdentifier, Brush Identifier, Text Identifier, Font Size) Config Entry: %s"), *ConfigEntry))
445   Объявляет — FString GroupIdentifier = ScreenGroupingComponents[0];
446   Вызывает GroupIdentifier.TrimStartAndEndInline()
447   Вызывает GroupIdentifier.RemoveFromStart("(")
449   Объявляет — FString BrushIdentifier = ScreenGroupingComponents[1];
450   Вызывает BrushIdentifier.TrimStartAndEndInline()
452   Объявляет — FString TextIdentifier = ScreenGroupingComponents[2];
453   Вызывает TextIdentifier.TrimStartAndEndInline()
455   Объявляет — float FontSize = FCString::Atof(*ScreenGroupingComponents[3]);
457   Объявляет — FScreenGroupingBase NewGrouping(BrushIdentifier, TextIdentifier, FontSize);
458   Вызывает AddScreenGrouping(GroupIdentifier, NewGrouping)
```

<a id="sym-1511933"></a>

## FPreLoadSettingsContainerBase::ConvertIfPluginRelativeContentPath

Source/Runtime/PreLoadScreen/Private/PreLoadSettingsContainer.cpp, строка 462 · function

```
FString FPreLoadSettingsContainerBase::ConvertIfPluginRelativeContentPath(const FString & FilePath)
```

AST · строки 462–472

```
464 Объявляет — FString ReturnPath = FilePath.TrimStartAndEnd();
465 Если (!FPaths::FileExists(ReturnPath))
467   Записывает в ReturnPath значение PluginContentDir / ReturnPath
470 Вызывает ensureAlwaysMsgf(FPaths::FileExists(ReturnPath), TEXT("Can not find specified file %s"), *ReturnPath)
471 Возвращает ReturnPath
```

<a id="sym-1511934"></a>

## FPreLoadSettingsContainerBase::SetShouldLoadBrushes

Source/Runtime/PreLoadScreen/Private/PreLoadSettingsContainer.cpp, строка 474 · function

```
void FPreLoadSettingsContainerBase::SetShouldLoadBrushes(bool bInShouldLoadBrushes)
```

Выполняет присваивание bShouldLoadBrushes из bInShouldLoadBrushes. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 474–477

```
476 Записывает в bShouldLoadBrushes значение bInShouldLoadBrushes
```

<a id="sym-1511935"></a>

## FPreLoadSettingsContainerBase::CreateCustomSlateImageBrush

Source/Runtime/PreLoadScreen/Private/PreLoadSettingsContainer.cpp, строка 479 · function

```
void FPreLoadSettingsContainerBase::CreateCustomSlateImageBrush(const FString & Identifier,const FString & TexturePath,const FVector2D & ImageDimensions)
```

AST · строки 479–492

```
481 Если (bShouldLoadBrushes)
483   Вызывает BrushResources.FindOrAdd(*Identifier, new FSlateDynamicImageBrush(*TexturePath, ImageDimensions))
486   Вызывает FSlateApplication::Get().GetRenderer()->GenerateDynamicImageResource(*TexturePath)
488 Иначе
490   Вызывает BrushResources.FindOrAdd(*Identifier, new FSlateDynamicImageBrush(NAME_None, ImageDimensions))
```

<a id="sym-1511936"></a>

## FPreLoadSettingsContainerBase::AddLocalizedText

Source/Runtime/PreLoadScreen/Private/PreLoadSettingsContainer.cpp, строка 494 · function

```
void FPreLoadSettingsContainerBase::AddLocalizedText(const FString & Identifier,FText LocalizedText)
```

Передаёт управление LocalizedTextResources.Add с аргументами *Identifier, LocalizedText. Сам вызов записан как отдельная инструкция.

AST · строки 494–497

```
496 Вызывает LocalizedTextResources.Add(*Identifier, LocalizedText)
```

<a id="sym-1511937"></a>

## FPreLoadSettingsContainerBase::AddScreenGrouping

Source/Runtime/PreLoadScreen/Private/PreLoadSettingsContainer.cpp, строка 499 · function

```
void FPreLoadSettingsContainerBase::AddScreenGrouping(const FString & Identifier,FScreenGroupingBase & ScreenGrouping)
```

Передаёт управление ScreenGroupings.Add с аргументами *Identifier, ScreenGrouping. Сам вызов записан как отдельная инструкция.

AST · строки 499–502

```
501 Вызывает ScreenGroupings.Add(*Identifier, ScreenGrouping)
```

<a id="sym-1511938"></a>

## FPreLoadSettingsContainerBase::GetBrush

Source/Runtime/PreLoadScreen/Private/PreLoadSettingsContainer.cpp, строка 504 · function

```
const FSlateDynamicImageBrush * FPreLoadSettingsContainerBase::GetBrush(const FString & Identifier)
```

AST · строки 504–508

```
506 Объявляет — const FSlateDynamicImageBrush*const* FoundBrush = BrushResources.Find(*Identifier);
507 Возвращает FoundBrush ? *FoundBrush : nullptr
```

<a id="sym-1511939"></a>

## FPreLoadSettingsContainerBase::GetLocalizedText

Source/Runtime/PreLoadScreen/Private/PreLoadSettingsContainer.cpp, строка 510 · function

```
FText FPreLoadSettingsContainerBase::GetLocalizedText(const FString & Identifier)
```

AST · строки 510–514

```
512 Объявляет — const FText* FoundText = LocalizedTextResources.Find(*Identifier);
513 Возвращает FoundText ? *FoundText : FText::GetEmpty()
```

<a id="sym-1511940"></a>

## FPreLoadSettingsContainerBase::GetFont

Source/Runtime/PreLoadScreen/Private/PreLoadSettingsContainer.cpp, строка 516 · function

```
TSharedPtr<FCompositeFont> FPreLoadSettingsContainerBase::GetFont(const FString & Identifier)
```

AST · строки 516–520

```
518 Объявляет — TSharedPtr<FStandaloneCompositeFont>* FoundFontPointer = FontResources.Find(*Identifier);
519 Возвращает FoundFontPointer ? *FoundFontPointer : TSharedPtr<FStandaloneCompositeFont>()
```

<a id="sym-1511941"></a>

## FPreLoadSettingsContainerBase::GetScreenGrouping

Source/Runtime/PreLoadScreen/Private/PreLoadSettingsContainer.cpp, строка 522 · function

```
FPreLoadSettingsContainerBase::FScreenGroupingBase * FPreLoadSettingsContainerBase::GetScreenGrouping(const FString & Identifier)
```

Возвращает результат ScreenGroupings.Find с аргументами *Identifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 522–525

```
524 Возвращает ScreenGroupings.Find(*Identifier)
```

<a id="sym-1511942"></a>

## FPreLoadSettingsContainerBase::GetScreenAtIndex

Source/Runtime/PreLoadScreen/Private/PreLoadSettingsContainer.cpp, строка 527 · function

```
const FPreLoadSettingsContainerBase::FScreenGroupingBase * FPreLoadSettingsContainerBase::GetScreenAtIndex(int index) const
```

AST · строки 527–530

```
529 Возвращает IsValidScreenIndex(index) ? ScreenGroupings.Find(ScreenOrderByLoadingGroups.Find(CurrentLoadGroup)->ScreenGroupings[index]) : nullptr
```

<a id="sym-1511943"></a>

## FPreLoadSettingsContainerBase::IsValidScreenIndex

Source/Runtime/PreLoadScreen/Private/PreLoadSettingsContainer.cpp, строка 532 · function

```
bool FPreLoadSettingsContainerBase::IsValidScreenIndex(int index) const
```

AST · строки 532–535

```
534 Возвращает (!CurrentLoadGroup.IsNone() && CurrentLoadGroup.IsValid() && (ScreenOrderByLoadingGroups.Find(CurrentLoadGroup) != nullptr)) ? ScreenOrderByLoadingGroups.Find(CurrentLoadGroup)->ScreenGroupings.IsValidIndex(index) : false
```

<a id="sym-1511944"></a>

## FPreLoadScreenSlateThreadTask::Init

Source/Runtime/PreLoadScreen/Private/PreLoadSlateThreading.cpp, строка 22 · function

```
bool FPreLoadScreenSlateThreadTask::Init()
```

AST · строки 22–31

```
26 Объявляет — const int32 PreviousValue = FPlatformAtomics::InterlockedCompareExchange((int32*)&GSlateLoadingThreadId, FPlatformTLS::GetCurrentThreadId(), 0);
28 Объявляет — bool bSuccess = PreviousValue == 0;
29 Вызывает ensureMsgf(bSuccess, TEXT("Only one system can use the SlateThread at the same time. PreLoadScreen is not compatible with GetMoviePlayer."))
30 Возвращает bSuccess
```

<a id="sym-1511945"></a>

## FPreLoadScreenSlateThreadTask::Run

Source/Runtime/PreLoadScreen/Private/PreLoadSlateThreading.cpp, строка 33 · function

```
uint32 FPreLoadScreenSlateThreadTask::Run()
```

AST · строки 33–41

```
35 Объявляет — FTaskTagScope Scope(ETaskTag::ESlateThread);
36 Вызывает check(GSlateLoadingThreadId == FPlatformTLS::GetCurrentThreadId())
38 Вызывает SyncMechanism->RunMainLoop_SlateThread()
40 Возвращает 0
```

<a id="sym-1511946"></a>

## FPreLoadScreenSlateThreadTask::Exit

Source/Runtime/PreLoadScreen/Private/PreLoadSlateThreading.cpp, строка 43 · function

```
void FPreLoadScreenSlateThreadTask::Exit()
```

AST · строки 43–49

```
46 Объявляет — const int32 CurrentThreadId = FPlatformTLS::GetCurrentThreadId();
47 Объявляет — const int32 PreviousThreadId = FPlatformAtomics::InterlockedCompareExchange((int32*)&GSlateLoadingThreadId, 0, CurrentThreadId);
48 Вызывает check(PreviousThreadId == CurrentThreadId)
```

<a id="sym-1511947"></a>

## FPreLoadSlateWidgetRenderer::FPreLoadSlateWidgetRenderer

Source/Runtime/PreLoadScreen/Private/PreLoadSlateThreading.cpp, строка 51 · function

```
FPreLoadSlateWidgetRenderer::FPreLoadSlateWidgetRenderer(TSharedPtr<SWindow> InMainWindow,TSharedPtr<SVirtualWindow> InVirtualRenderWindow,FSlateRenderer * InRenderer)
```

AST · строки 51–57

```
52 Инициализирует — : MainWindow(InMainWindow.Get()) , VirtualRenderWindow(InVirtualRenderWindow.ToSharedRef()) , SlateRenderer(InRenderer)
56 Записывает в HittestGrid значение MakeShareable(new FHittestGrid)
```

<a id="sym-1511948"></a>

## FPreLoadSlateWidgetRenderer::DrawWindow

Source/Runtime/PreLoadScreen/Private/PreLoadSlateThreading.cpp, строка 59 · function

```
void FPreLoadSlateWidgetRenderer::DrawWindow(float DeltaTime)
```

AST · строки 59–113

```
63 Если (IsEngineExitRequested())
65   Завершает вызов без значения
69 Если (ensure(FSlateApplication::IsInitialized()))
71   Объявляет — FSlateRenderer* MainSlateRenderer = FSlateApplication::Get().GetRenderer();
72   Объявляет — FScopeLock ScopeLock(MainSlateRenderer->GetResourceCriticalSection());
74   Объявляет — const FVector2D DrawSize = VirtualRenderWindow->GetClientSizeInScreen();
76   Вызывает FSlateApplication::Get().Tick(ESlateTickType::Time)
78   Объявляет — const float Scale = 1.0f;
79   Объявляет — FGeometry WindowGeometry = FGeometry::MakeRoot(DrawSize, FSlateLayoutTransform(Scale));
81   Вызывает VirtualRenderWindow->SlatePrepass(WindowGeometry.Scale)
83   Объявляет — FSlateRect ClipRect = WindowGeometry.GetLayoutBoundingRect();
85   Вызывает HittestGrid->SetHittestArea(VirtualRenderWindow->GetPositionInScreen(), VirtualRenderWindow->GetViewportSize())
86   Вызывает HittestGrid->Clear()
90   Объявляет — FSlateRenderer::FScopedAcquireDrawBuffer ScopedDrawBuffer{ *SlateRenderer };
91   Объявляет — FSlateWindowElementList& WindowElementList = ScopedDrawBuffer.GetDrawBuffer().AddWindowElementList(VirtualRenderWindow);
93   Вызывает WindowElementList.SetRenderTargetWindow(MainWindow)
95   Объявляет — int32 MaxLayerId = 0;
97   Объявляет — FPaintArgs PaintArgs(nullptr, *HittestGrid, FVector2D::ZeroVector, FSlateApplication::Get().GetCurrentTime(), FSlateApplication::Get().GetDeltaTime());
100   Записывает в MaxLayerId значение VirtualRenderWindow->Paint( PaintArgs, WindowGeometry, ClipRect, WindowElementList, 0, FWidgetStyle(), VirtualRenderWindow->IsEnabled())
109   Вызывает SlateRenderer->DrawWindows(ScopedDrawBuffer.GetDrawBuffer())
110   Записывает в ScopedDrawBuffer.GetDrawBuffer().ViewOffset значение FVector2D::ZeroVector
```

<a id="sym-1511949"></a>

## FPreLoadScreenSlateSynchMechanism::FPreLoadScreenSlateSynchMechanism

Source/Runtime/PreLoadScreen/Private/PreLoadSlateThreading.cpp, строка 116 · function

```
FPreLoadScreenSlateSynchMechanism::FPreLoadScreenSlateSynchMechanism(TSharedPtr<FPreLoadSlateWidgetRenderer,ESPMode::ThreadSafe> InWidgetRenderer)
```

AST · строки 116–123

```
117 Инициализирует — : bIsRunningSlateMainLoop(false) , SlateLoadingThread(nullptr) , SlateRunnableTask(nullptr) , SleepEvent(nullptr) , WidgetRenderer(InWidgetRenderer)
122 Пустое тело функции.
```

<a id="sym-1511950"></a>

## FPreLoadScreenSlateSynchMechanism::~FPreLoadScreenSlateSynchMechanism

Source/Runtime/PreLoadScreen/Private/PreLoadSlateThreading.cpp, строка 125 · function

```
FPreLoadScreenSlateSynchMechanism::~FPreLoadScreenSlateSynchMechanism()
```

AST · строки 125–134

```
127 Вызывает DestroySlateThread()
129 Если (FSlateApplication::IsInitialized())
131   Вызывает FSlateApplication::Get().OnWindowBeingDestroyed().RemoveAll(this)
132   Вызывает FSlateApplication::Get().OnPreShutdown().RemoveAll(this)
```

<a id="sym-1511951"></a>

## FPreLoadScreenSlateSynchMechanism::Initialize

Source/Runtime/PreLoadScreen/Private/PreLoadSlateThreading.cpp, строка 136 · function

```
void FPreLoadScreenSlateSynchMechanism::Initialize()
```

AST · строки 136–159

```
138 Вызывает check(IsInGameThread())
141 Если (ensure(FSlateApplication::IsInitialized() && bIsRunningSlateMainLoop == 0))
144   Вызывает FSlateApplication::Get().OnPreShutdown().AddRaw(this, &FPreLoadScreenSlateSynchMechanism::DestroySlateThread)
145   Вызывает FSlateApplication::Get().OnWindowBeingDestroyed().AddRaw(this, &FPreLoadScreenSlateSynchMechanism::HandleWindowBeingDestroyed)
147   Записывает в bIsRunningSlateMainLoop значение true
148   Вызывает check(SlateLoadingThread == nullptr)
150   Объявляет — TStringBuilder<32> ThreadName;
151   Вызывает ThreadName.Append(TEXT("SlateLoadingThread"))
152   Вызывает ThreadName.Appendf(TEXT("%d"), LoadingThreadInstanceCounter.Load())
153   Операция — LoadingThreadInstanceCounter++
155   Записывает в SleepEvent значение FGenericPlatformProcess::GetSynchEventFromPool(false)
156   Записывает в SlateRunnableTask значение new FPreLoadScreenSlateThreadTask(*this)
157   Записывает в SlateLoadingThread значение FRunnableThread::Create(SlateRunnableTask, ThreadName.GetData())
```

<a id="sym-1511952"></a>

## FPreLoadScreenSlateSynchMechanism::DestroySlateThread

Source/Runtime/PreLoadScreen/Private/PreLoadSlateThreading.cpp, строка 161 · function

```
void FPreLoadScreenSlateSynchMechanism::DestroySlateThread()
```

AST · строки 161–178

```
163 Вызывает check(IsInGameThread())
165 Если (bIsRunningSlateMainLoop)
167   Вызывает check(SlateLoadingThread != nullptr)
168   Записывает в bIsRunningSlateMainLoop значение false
169   Вызывает SleepEvent->Trigger()
170   Вызывает SlateLoadingThread->WaitForCompletion()
172   Вызывает FGenericPlatformProcess::ReturnSynchEventToPool(SleepEvent)
173   Операция — delete SlateLoadingThread
174   Операция — delete SlateRunnableTask
175   Записывает в SlateLoadingThread значение nullptr
176   Записывает в SlateRunnableTask значение nullptr
```

<a id="sym-1511953"></a>

## FPreLoadScreenSlateSynchMechanism::HandleWindowBeingDestroyed

Source/Runtime/PreLoadScreen/Private/PreLoadSlateThreading.cpp, строка 180 · function

```
void FPreLoadScreenSlateSynchMechanism::HandleWindowBeingDestroyed(const SWindow & WindowBeingDestroyed)
```

AST · строки 180–189

```
182 Вызывает check(IsInGameThread())
184 Если (WidgetRenderer && WidgetRenderer->GetMainWindow_GameThread() == &WindowBeingDestroyed)
187   Вызывает DestroySlateThread()
```

<a id="sym-1511954"></a>

## FPreLoadScreenSlateSynchMechanism::IsSlateMainLoopRunning_AnyThread

Source/Runtime/PreLoadScreen/Private/PreLoadSlateThreading.cpp, строка 191 · function

```
bool FPreLoadScreenSlateSynchMechanism::IsSlateMainLoopRunning_AnyThread() const
```

AST · строки 191–194

```
193 Возвращает bIsRunningSlateMainLoop && !IsEngineExitRequested()
```

<a id="sym-1511955"></a>

## FPreLoadScreenSlateSynchMechanism::RunMainLoop_SlateThread

Source/Runtime/PreLoadScreen/Private/PreLoadSlateThreading.cpp, строка 196 · function

```
void FPreLoadScreenSlateSynchMechanism::RunMainLoop_SlateThread()
```

AST с фрагментами · строки 196–266

```
198 Объявляет — double LastTime = FPlatformTime::Seconds();
199 Объявляет — bool bManualReset = false;
200 Объявляет — FEvent* EnqueueRenderEvent = FGenericPlatformProcess::GetSynchEventFromPool(bManualReset);
202 Цикл с условием — while (IsSlateMainLoopRunning_AnyThread())
205   Фрагмент с неоднозначным синтаксисом — checkCode( const int32 CurrentThreadId = FPlatformTLS::GetCurrentThreadId(); const int32 PreviousThreadId = FPlatformAtomics::InterlockedCompareExchange((int32*)&GSlateLoadingThreadId, CurrentThreadId, CurrentThreadId); check(PreviousThreadId == CurrentThreadId) )
209   Операция — ;
211   Объявляет — double CurrentTime = FPlatformTime::Seconds();
212   Объявляет — double DeltaTime = CurrentTime - LastTime;
215   Объявляет — const double MaxTickRate = 1.0 / 60.0f;
216   Объявляет — double TimeToWait = MaxTickRate - DeltaTime;
218   Если (TimeToWait > 0.0)
220     Вызывает SleepEvent->Wait(FTimespan::FromSeconds(TimeToWait))
221     Записывает в CurrentTime значение FPlatformTime::Seconds()
222     Записывает в DeltaTime значение CurrentTime - LastTime
224   Записывает в LastTime значение CurrentTime
227   Объявляет — bool bRenderCommandEnqeued = false;
228   Если (IsSlateMainLoopRunning_AnyThread())
232     Если (GDynamicRHI && !GDynamicRHI->RHIIsRenderingSuspended())
234       Если (IsSlateMainLoopRunning_AnyThread() && FPreLoadScreenManager::bRenderingEnabled)
236         Вызывает WidgetRenderer->DrawWindow(static_cast<float>(DeltaTime))
238         Записывает в bRenderCommandEnqeued значение true
241         Объявляет — FPreLoadScreenSlateSynchMechanism* SyncMech = this;
242         Вызывает ENQUEUE_RENDER_COMMAND(PreLoadScreenRenderTick)( [SyncMech, EnqueueRenderEvent](FRHICommandListImmediate& RHICmdList) { if (SyncMech->IsSlateMainLoopRunning_AnyThread()) { FPreLoadScreenManager::StaticRenderTick_RenderThread(RHICmdList); } EnqueueRenderEvent->Trigger(); } )
257   Если (bRenderCommandEnqeued)
261     Вызывает EnqueueRenderEvent->Wait()
265 Вызывает FGenericPlatformProcess::ReturnSynchEventToPool(EnqueueRenderEvent)
```

<a id="sym-1511956"></a>

## FPreLoadScreenSlateSynchMechanism::RunMainLoop_SlateThread::__anon8ffa20ff0102

Source/Runtime/PreLoadScreen/Private/PreLoadSlateThreading.cpp, строка 244 · function

```
FPreLoadScreenSlateSynchMechanism::RunMainLoop_SlateThread::__anon8ffa20ff0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 244–251

```
243 Захват лямбды — [SyncMech, EnqueueRenderEvent]
245 Если (SyncMech->IsSlateMainLoopRunning_AnyThread())
247   Вызывает FPreLoadScreenManager::StaticRenderTick_RenderThread(RHICmdList)
250 Вызывает EnqueueRenderEvent->Trigger()
```

<a id="sym-1511957"></a>

## SSimplePreLoadScreenWidget::Construct

Source/Runtime/PreLoadScreen/Private/SimplePreLoadScreenWidget.cpp, строка 14 · function

```
void SSimplePreLoadScreenWidget::Construct(const FArguments & InArgs)
```

AST · строки 14–82

```
16 Записывает в TimeToDisplayEachBackground значение FPreLoadSettingsContainerBase::Get().TimeToDisplayEachBackground
18 Операция — ChildSlot [ SNew(SDPIScaler) .DPIScale(this, &SSimplePreLoadScreenWidget::GetDPIScale) [ SNew(SOverlay) +SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SOverlay) //Background Display +SOverlay::Slot() [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) [ SNew(SImage) .Image(this, &SSimplePreLoadScreenWidget::GetCurrentBackgroundImage) ] ] //Simple Text Display +SOverlay::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(.82f) [ //Empty space waster just to take up most of the screen SNew(SBox) ] //Text display on the bottom center of the screen + SVerticalBox::Slot() .FillHeight(.18f) [ SNew(SBox) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(FMargin(50.f,5.f)) [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) [ SNew(STextBlock) .Justification(ETextJustify::Center) .Font(this, &SSimplePreLoadScreenWidget::GetTextFont) .Text(this, &SSimplePreLoadScreenWidget::GetCurrentScreenText) .ColorAndOpacity(FColor::White) ] ] ] ] ] ] ] ]
```

<a id="sym-1511958"></a>

## SSimplePreLoadScreenWidget::GetCurrentBackgroundImage

Source/Runtime/PreLoadScreen/Private/SimplePreLoadScreenWidget.cpp, строка 85 · function

```
const FSlateBrush * SSimplePreLoadScreenWidget::GetCurrentBackgroundImage() const
```

AST · строки 85–92

```
87 Объявляет — FScopeLock ScopeLock(&BackgroundImageCrit);
89 Объявляет — const FPreLoadSettingsContainerBase::FScreenGroupingBase* CurrentScreenIdentifier = FPreLoadSettingsContainerBase::Get().GetScreenAtIndex(CurrentBackgroundImage);
90 Объявляет — const FString& BackgroundBrushIdentifier = CurrentScreenIdentifier ? CurrentScreenIdentifier->ScreenBackgroundIdentifer : TEXT("");
91 Возвращает FPreLoadSettingsContainerBase::Get().GetBrush(BackgroundBrushIdentifier)
```

<a id="sym-1511959"></a>

## SSimplePreLoadScreenWidget::GetCurrentScreenText

Source/Runtime/PreLoadScreen/Private/SimplePreLoadScreenWidget.cpp, строка 94 · function

```
FText SSimplePreLoadScreenWidget::GetCurrentScreenText() const
```

AST · строки 94–100

```
96 Объявляет — FScopeLock ScopeLock(&BackgroundImageCrit);
97 Объявляет — const FPreLoadSettingsContainerBase::FScreenGroupingBase* CurrentScreenIdentifier = FPreLoadSettingsContainerBase::Get().GetScreenAtIndex(CurrentBackgroundImage);
98 Объявляет — const FString& TextIdentifier = CurrentScreenIdentifier ? CurrentScreenIdentifier->TextIdentifier : TEXT("");
99 Возвращает FPreLoadSettingsContainerBase::Get().GetLocalizedText(TextIdentifier)
```

<a id="sym-1511960"></a>

## SSimplePreLoadScreenWidget::GetTextFont

Source/Runtime/PreLoadScreen/Private/SimplePreLoadScreenWidget.cpp, строка 102 · function

```
FSlateFontInfo SSimplePreLoadScreenWidget::GetTextFont() const
```

AST · строки 102–108

```
104 Объявляет — const FPreLoadSettingsContainerBase::FScreenGroupingBase* CurrentScreenIdentifier = FPreLoadSettingsContainerBase::Get().GetScreenAtIndex(CurrentBackgroundImage);
105 Объявляет — const float FontSize = CurrentScreenIdentifier ? CurrentScreenIdentifier->FontSize : 0.0f;
107 Возвращает GetFontInfo("Main-new", FontSize)
```

<a id="sym-1511961"></a>

## SSimplePreLoadScreenWidget::GetFontInfo

Source/Runtime/PreLoadScreen/Private/SimplePreLoadScreenWidget.cpp, строка 110 · function

```
FSlateFontInfo SSimplePreLoadScreenWidget::GetFontInfo(const FString & FontName,float FontSize) const
```

AST · строки 110–113

```
112 Возвращает FSlateFontInfo(FPreLoadSettingsContainerBase::Get().GetFont(FontName), FontSize)
```

<a id="sym-1511962"></a>

## FBuildPatchServicesPreLoadManagerBase::FBuildPatchServicesPreLoadManagerBase

Source/Runtime/PreLoadScreen/Public/BuildPatchServicesPreLoadManager.h, строка 22 · prototype

```
FBuildPatchServicesPreLoadManagerBase::FBuildPatchServicesPreLoadManagerBase()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511860)

<a id="sym-1511963"></a>

## FBuildPatchServicesPreLoadManagerBase::~FBuildPatchServicesPreLoadManagerBase

Source/Runtime/PreLoadScreen/Public/BuildPatchServicesPreLoadManager.h, строка 23 · prototype

```
FBuildPatchServicesPreLoadManagerBase::~FBuildPatchServicesPreLoadManagerBase()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1511964"></a>

## FBuildPatchServicesPreLoadManagerBase::Init

Source/Runtime/PreLoadScreen/Public/BuildPatchServicesPreLoadManager.h, строка 25 · prototype

```
void FBuildPatchServicesPreLoadManagerBase::Init()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511861)

<a id="sym-1511965"></a>

## FBuildPatchServicesPreLoadManagerBase::StartBuildPatchServices

Source/Runtime/PreLoadScreen/Public/BuildPatchServicesPreLoadManager.h, строка 28 · prototype

```
void FBuildPatchServicesPreLoadManagerBase::StartBuildPatchServices(BuildPatchServices::FBuildInstallerConfiguration Settings)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511863)

Комментарий исходника

```
Setup BPT with everything now loaded
```

<a id="sym-1511966"></a>

## FBuildPatchServicesPreLoadManagerBase::OnContentBuildInstallerComplete

Source/Runtime/PreLoadScreen/Public/BuildPatchServicesPreLoadManager.h, строка 31 · prototype

```
void FBuildPatchServicesPreLoadManagerBase::OnContentBuildInstallerComplete(const IBuildInstallerRef & Installer)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511864)

Комментарий исходника

```
BPT finished
```

<a id="sym-1511967"></a>

## FBuildPatchServicesPreLoadManagerBase::IsDone

Source/Runtime/PreLoadScreen/Public/BuildPatchServicesPreLoadManager.h, строка 33 · prototype

```
bool FBuildPatchServicesPreLoadManagerBase::IsDone() const
```

[Разбор связанной реализации](symbols-1512.md#sym-1511862)

<a id="sym-1511968"></a>

## FBuildPatchServicesPreLoadManagerBase::GetDownloadSize

Source/Runtime/PreLoadScreen/Public/BuildPatchServicesPreLoadManager.h, строка 35 · function

```
int64 FBuildPatchServicesPreLoadManagerBase::GetDownloadSize()
```

AST · строки 35–35

```
35 Возвращает ContentBuildInstaller.IsValid() ? ContentBuildInstaller->GetTotalDownloadRequired() : 0
```

<a id="sym-1511969"></a>

## FBuildPatchServicesPreLoadManagerBase::GetDownloadProgress

Source/Runtime/PreLoadScreen/Public/BuildPatchServicesPreLoadManager.h, строка 36 · function

```
int64 FBuildPatchServicesPreLoadManagerBase::GetDownloadProgress()
```

AST · строки 36–36

```
36 Возвращает ContentBuildInstaller.IsValid() ? ContentBuildInstaller->GetTotalDownloaded() : 0
```

<a id="sym-1511970"></a>

## FBuildPatchServicesPreLoadManagerBase::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/PreLoadScreen/Public/BuildPatchServicesPreLoadManager.h, строка 38 · prototype

```
FBuildPatchServicesPreLoadManagerBase::DECLARE_MULTICAST_DELEGATE_OneParam(FOnBuildPatchCompleted,bool)
```

Явное объявление · строки 38–38

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnBuildPatchCompleted,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1511971"></a>

## FBuildPatchServicesPreLoadManagerBase::PauseBuildPatchInstall

Source/Runtime/PreLoadScreen/Public/BuildPatchServicesPreLoadManager.h, строка 41 · prototype

```
void FBuildPatchServicesPreLoadManagerBase::PauseBuildPatchInstall()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511865)

<a id="sym-1511972"></a>

## FBuildPatchServicesPreLoadManagerBase::ResumeBuildPatchInstall

Source/Runtime/PreLoadScreen/Public/BuildPatchServicesPreLoadManager.h, строка 42 · prototype

```
void FBuildPatchServicesPreLoadManagerBase::ResumeBuildPatchInstall()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511866)

<a id="sym-1511973"></a>

## FBuildPatchServicesPreLoadManagerBase::CancelBuildPatchInstall

Source/Runtime/PreLoadScreen/Public/BuildPatchServicesPreLoadManager.h, строка 43 · prototype

```
void FBuildPatchServicesPreLoadManagerBase::CancelBuildPatchInstall()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511867)

<a id="sym-1511974"></a>

## FBuildPatchServicesPreLoadManagerBase::GetProgressPercent

Source/Runtime/PreLoadScreen/Public/BuildPatchServicesPreLoadManager.h, строка 45 · function

```
float FBuildPatchServicesPreLoadManagerBase::GetProgressPercent() const
```

AST · строки 45–45

```
45 Возвращает ContentBuildInstaller.IsValid() ? ContentBuildInstaller->GetUpdateProgress() : 0.0f
```

<a id="sym-1511975"></a>

## FBuildPatchServicesPreLoadManagerBase::GetDownloadHealth

Source/Runtime/PreLoadScreen/Public/BuildPatchServicesPreLoadManager.h, строка 46 · function

```
EBuildPatchDownloadHealth FBuildPatchServicesPreLoadManagerBase::GetDownloadHealth() const
```

AST · строки 46–46

```
46 Возвращает ContentBuildInstaller.IsValid() ? ContentBuildInstaller->GetDownloadHealth() : EBuildPatchDownloadHealth::NUM_Values
```

<a id="sym-1511976"></a>

## FBuildPatchServicesPreLoadManagerBase::GetStatusText

Source/Runtime/PreLoadScreen/Public/BuildPatchServicesPreLoadManager.h, строка 47 · prototype

```
const FText & FBuildPatchServicesPreLoadManagerBase::GetStatusText() const
```

[Разбор связанной реализации](symbols-1512.md#sym-1511868)

<a id="sym-1511977"></a>

## FBuildPatchServicesPreLoadManagerBase::GetState

Source/Runtime/PreLoadScreen/Public/BuildPatchServicesPreLoadManager.h, строка 48 · function

```
BuildPatchServices::EBuildPatchState FBuildPatchServicesPreLoadManagerBase::GetState() const
```

AST · строки 48–48

```
48 Возвращает ContentBuildInstaller.IsValid() ? ContentBuildInstaller->GetState() : BuildPatchServices::EBuildPatchState::Initializing
```

<a id="sym-1511978"></a>

## FBuildPatchServicesPreLoadManagerBase::GetErrorMessageBody

Source/Runtime/PreLoadScreen/Public/BuildPatchServicesPreLoadManager.h, строка 50 · function

```
FText FBuildPatchServicesPreLoadManagerBase::GetErrorMessageBody() const
```

AST · строки 50–50

```
50 Возвращает ContentBuildInstaller.IsValid() ? ContentBuildInstaller->GetErrorText() : FText()
```

<a id="sym-1511979"></a>

## FBuildPatchServicesPreLoadManagerBase::GetErrorType

Source/Runtime/PreLoadScreen/Public/BuildPatchServicesPreLoadManager.h, строка 51 · function

```
EBuildPatchInstallError FBuildPatchServicesPreLoadManagerBase::GetErrorType() const
```

AST · строки 51–51

```
51 Возвращает ContentBuildInstaller.IsValid() ? ContentBuildInstaller->GetErrorType() : EBuildPatchInstallError::NoError
```

<a id="sym-1511980"></a>

## FBuildPatchServicesPreLoadManagerBase::GetErrorCode

Source/Runtime/PreLoadScreen/Public/BuildPatchServicesPreLoadManager.h, строка 52 · function

```
FString FBuildPatchServicesPreLoadManagerBase::GetErrorCode() const
```

AST · строки 52–52

```
52 Возвращает ContentBuildInstaller.IsValid() ? ContentBuildInstaller->GetErrorCode() : TEXT("U")
```

<a id="sym-1511981"></a>

## FBuildPatchServicesPreLoadManagerBase::IsActive

Source/Runtime/PreLoadScreen/Public/BuildPatchServicesPreLoadManager.h, строка 54 · function

```
bool FBuildPatchServicesPreLoadManagerBase::IsActive()
```

AST · строки 54–60

```
56 Возвращает (ContentBuildInstaller.IsValid() && !ContentBuildInstaller->IsComplete() && !ContentBuildInstaller->HasError() && ContentBuildInstaller->GetState() > BuildPatchServices::EBuildPatchState::Resuming)
```

<a id="sym-1511982"></a>

## FBuildPatchServicesPreLoadManagerBase::GetInstaller

Source/Runtime/PreLoadScreen/Public/BuildPatchServicesPreLoadManager.h, строка 62 · function

```
IBuildInstallerPtr FBuildPatchServicesPreLoadManagerBase::GetInstaller()
```

AST · строки 62–62

```
62 Возвращает ContentBuildInstaller
```

<a id="sym-1511983"></a>

## IPreLoadScreen::~IPreLoadScreen

Source/Runtime/PreLoadScreen/Public/PreLoadScreen.h, строка 22 · prototype

```
IPreLoadScreen::~IPreLoadScreen()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1511984"></a>

## IPreLoadScreen::Init

Source/Runtime/PreLoadScreen/Public/PreLoadScreen.h, строка 24 · prototype

```
void IPreLoadScreen::Init()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511985"></a>

## IPreLoadScreen::Tick

Source/Runtime/PreLoadScreen/Public/PreLoadScreen.h, строка 27 · prototype

```
void IPreLoadScreen::Tick(float DeltaTime)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511986"></a>

## IPreLoadScreen::GetAddedTickDelay

Source/Runtime/PreLoadScreen/Public/PreLoadScreen.h, строка 33 · prototype

```
float IPreLoadScreen::GetAddedTickDelay()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511987"></a>

## IPreLoadScreen::ShouldRender

Source/Runtime/PreLoadScreen/Public/PreLoadScreen.h, строка 36 · prototype

```
bool IPreLoadScreen::ShouldRender() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511988"></a>

## IPreLoadScreen::RenderTick

Source/Runtime/PreLoadScreen/Public/PreLoadScreen.h, строка 42 · prototype

```
void IPreLoadScreen::RenderTick(FRHICommandListImmediate & RHICmdList,float DeltaTime)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511989"></a>

## IPreLoadScreen::OnPlay

Source/Runtime/PreLoadScreen/Public/PreLoadScreen.h, строка 45 · prototype

```
void IPreLoadScreen::OnPlay(TWeakPtr<SWindow> TargetWindow)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511990"></a>

## IPreLoadScreen::OnStop

Source/Runtime/PreLoadScreen/Public/PreLoadScreen.h, строка 48 · prototype

```
void IPreLoadScreen::OnStop()
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511991"></a>

## IPreLoadScreen::IsDone

Source/Runtime/PreLoadScreen/Public/PreLoadScreen.h, строка 54 · prototype

```
bool IPreLoadScreen::IsDone() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511992"></a>

## IPreLoadScreen::CleanUp

Source/Runtime/PreLoadScreen/Public/PreLoadScreen.h, строка 56 · prototype

```
void IPreLoadScreen::CleanUp()
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511993"></a>

## IPreLoadScreen::GetPreLoadScreenType

Source/Runtime/PreLoadScreen/Public/PreLoadScreen.h, строка 63 · prototype

```
EPreLoadScreenTypes IPreLoadScreen::GetPreLoadScreenType() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511994"></a>

## IPreLoadScreen::GetPreLoadScreenTag

Source/Runtime/PreLoadScreen/Public/PreLoadScreen.h, строка 69 · prototype

```
FName IPreLoadScreen::GetPreLoadScreenTag() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511995"></a>

## IPreLoadScreen::SetEngineLoadingFinished

Source/Runtime/PreLoadScreen/Public/PreLoadScreen.h, строка 72 · prototype

```
void IPreLoadScreen::SetEngineLoadingFinished(bool IsEngineLoadingFinished)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511996"></a>

## IPreLoadScreen::GetWidget

Source/Runtime/PreLoadScreen/Public/PreLoadScreen.h, строка 74 · prototype

```
const TSharedPtr<const SWidget> IPreLoadScreen::GetWidget() const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511997"></a>

## IPreLoadScreen::GetWidget

Source/Runtime/PreLoadScreen/Public/PreLoadScreen.h, строка 75 · prototype

```
TSharedPtr<SWidget> IPreLoadScreen::GetWidget()
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1511998"></a>

## FPreLoadScreenBase::Tick

Source/Runtime/PreLoadScreen/Public/PreLoadScreenBase.h, строка 15 · function

```
void FPreLoadScreenBase::Tick(float DeltaTime)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-1511999"></a>

## FPreLoadScreenBase::ShouldRender

Source/Runtime/PreLoadScreen/Public/PreLoadScreenBase.h, строка 16 · function

```
bool FPreLoadScreenBase::ShouldRender() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 16–16

```
16 Возвращает true
```

<a id="sym-1512000"></a>

## FPreLoadScreenBase::RenderTick

Source/Runtime/PreLoadScreen/Public/PreLoadScreenBase.h, строка 17 · function

```
void FPreLoadScreenBase::RenderTick(FRHICommandListImmediate & RHICmdList,float DeltaTime)
```

Границы Ctags · строки 17–17

```
17 Пустое тело функции.
```

