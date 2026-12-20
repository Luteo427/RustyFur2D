# Записи 1380001–1381000

[По модулям](README.md) · [Предыдущий том](symbols-1380.md) · [Следующий том](symbols-1382.md)

<a id="sym-1380001"></a>

## FObjectEditorUtils::IsVariableCategoryHiddenFromClass

Source/Runtime/Engine/Public/ObjectEditorUtils.h, строка 92 · prototype

```
bool FObjectEditorUtils::IsVariableCategoryHiddenFromClass(const FProperty * InVariable,const UClass * Class)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340837)

Комментарий исходника

```
Query if a the category a variable belongs to is flagged as hidden from the given class.

@param	InVariable	Property to check
@param	InClass		Class to check hidden if the function is hidden in

@return	true if the functions category is hidden in the specified class.
```

<a id="sym-1380002"></a>

## FObjectEditorUtils::GetClassDevelopmentStatus

Source/Runtime/Engine/Public/ObjectEditorUtils.h, строка 102 · prototype

```
void FObjectEditorUtils::GetClassDevelopmentStatus(UClass * Class,bool & bIsExperimental,bool & bIsEarlyAccess,FString & MostDerivedClassName)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340838)

Комментарий исходника

```
Get the classes development status and return if it's either experimental or early access.

@param Class the class to inspect.
@param bIsExperimental [out] value indicating if the class is experimental.
@param bIsEarlyAccess [out] value indicating if the class is early access.
@param MostDerivedClassName [out] The name of the most derived class that is marked as experimental or early access (or empty string)
```

<a id="sym-1380003"></a>

## FObjectEditorUtils::IsStructExperimentalForValkyrie

Source/Runtime/Engine/Public/ObjectEditorUtils.h, строка 109 · prototype

```
bool FObjectEditorUtils::IsStructExperimentalForValkyrie(const UStruct & Struct)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340839)

Комментарий исходника

```
Check if this struct is experimental for Valkyrie
@param Struct the struct to inspect
@return true if it is experimental, otherwise false
```

<a id="sym-1380004"></a>

## FObjectEditorUtils::IsStructValkyrieDeprecatedForValkyrie

Source/Runtime/Engine/Public/ObjectEditorUtils.h, строка 116 · prototype

```
bool FObjectEditorUtils::IsStructValkyrieDeprecatedForValkyrie(const UStruct & Struct)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340840)

Комментарий исходника

```
Check if this struct is deprecated for Valkyrie
@param Struct the struct to inspect
@return true if it is deprecated, otherwise false
```

<a id="sym-1380005"></a>

## FObjectEditorUtils::MigratePropertyValue

Source/Runtime/Engine/Public/ObjectEditorUtils.h, строка 128 · prototype

```
bool FObjectEditorUtils::MigratePropertyValue(UObject * SourceObject,FProperty * SourceProperty,UObject * DestinationObject,FProperty * DestinationProperty)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340842)

Комментарий исходника

```
Copy the value of a property from source object to a destination object.

@param	SourceObject		The object to copy the property value from.
@param	SourceProperty		The property on the SourceObject to copy the value from.
@param	DestinationObject	The object to copy the property value to.
@param	DestinationProperty	The property on the DestinationObject to copy the value to.

@return true if the value was successfully migrated.
```

<a id="sym-1380006"></a>

## FObjectEditorUtils::MigratePropertyValue

Source/Runtime/Engine/Public/ObjectEditorUtils.h, строка 141 · function

```
bool FObjectEditorUtils::MigratePropertyValue(SourceType * SourceObject,FName SourcePropertyName,DestinationType * DestinationObject,FName DestinationPropertyName)
```

AST · строки 141–147

```
143 Объявляет — FProperty* SourceProperty = FindFieldChecked<FProperty>(SourceType::StaticClass(), SourcePropertyName);
144 Объявляет — FProperty* DestinationProperty = FindFieldChecked<FProperty>(DestinationType::StaticClass(), DestinationPropertyName);
146 Возвращает FObjectEditorUtils::MigratePropertyValue(SourceObject, SourceProperty, DestinationObject, DestinationProperty)
```

<a id="sym-1380007"></a>

## FObjectEditorUtils::SetPropertyValue

Source/Runtime/Engine/Public/ObjectEditorUtils.h, строка 158 · function

```
bool FObjectEditorUtils::SetPropertyValue(ObjectType * Object,FName PropertyName,ValueType Value)
```

AST · строки 158–188

```
161 Объявляет — FProperty* Property = FindFieldChecked<FProperty>(ObjectType::StaticClass(), PropertyName);
164 Объявляет — ValueType* SourceAddr = Property->ContainerPtrToValuePtr<ValueType>(Object);
166 Если ( SourceAddr == NULL )
168   Возвращает false
171 Если ( !Object->HasAnyFlags(RF_ClassDefaultObject) )
173   Объявляет — FEditPropertyChain PropertyChain;
174   Вызывает PropertyChain.AddHead(Property)
175   Вызывает Object->PreEditChange(PropertyChain)
179 Записывает в *SourceAddr значение Value
181 Если ( !Object->HasAnyFlags(RF_ClassDefaultObject) )
183   Объявляет — FPropertyChangedEvent PropertyEvent(Property);
184   Вызывает Object->PostEditChangeProperty(PropertyEvent)
187 Возвращает true
```

<a id="sym-1380008"></a>

## FObjectEditorUtils::GetTypedWeakObjectPtrs

Source/Runtime/Engine/Public/ObjectEditorUtils.h, строка 192 · function

```
TArray<TWeakObjectPtr<T>> FObjectEditorUtils::GetTypedWeakObjectPtrs(const TArray<UObject * > & InObjects)
```

AST · строки 192–203

```
194 Вызывает check(InObjects.Num() > 0)
196 Объявляет — TArray<TWeakObjectPtr<T>> TypedObjects;
197 Цикл — for(auto ObjIt = InObjects.CreateConstIterator(); ObjIt; ++ObjIt)
199   Вызывает TypedObjects.Add(CastChecked<T>(*ObjIt))
202 Возвращает TypedObjects
```

<a id="sym-1380009"></a>

## FObjectPropertyTrace::Init

Source/Runtime/Engine/Public/ObjectPropertyTrace.h, строка 21 · prototype

```
void FObjectPropertyTrace::Init()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340865)

Комментарий исходника

```
Initialize object property tracing
```

<a id="sym-1380010"></a>

## FObjectPropertyTrace::Destroy

Source/Runtime/Engine/Public/ObjectPropertyTrace.h, строка 24 · prototype

```
void FObjectPropertyTrace::Destroy()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340867)

Комментарий исходника

```
Shut down object property tracing
```

<a id="sym-1380011"></a>

## FObjectPropertyTrace::IsEnabled

Source/Runtime/Engine/Public/ObjectPropertyTrace.h, строка 27 · prototype

```
bool FObjectPropertyTrace::IsEnabled()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340868)

Комментарий исходника

```
Check whether object property tracing is enabled
```

<a id="sym-1380012"></a>

## FObjectPropertyTrace::ToggleObjectRegistration

Source/Runtime/Engine/Public/ObjectPropertyTrace.h, строка 30 · prototype

```
void FObjectPropertyTrace::ToggleObjectRegistration(const UObject * InObject)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340869)

Комментарий исходника

```
Toggle registration for a UObject being traced by the system
```

<a id="sym-1380013"></a>

## FObjectPropertyTrace::RegisterObject

Source/Runtime/Engine/Public/ObjectPropertyTrace.h, строка 33 · prototype

```
void FObjectPropertyTrace::RegisterObject(const UObject * InObject)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340870)

Комментарий исходника

```
Register a UObject to be traced by the system
```

<a id="sym-1380014"></a>

## FObjectPropertyTrace::UnregisterObject

Source/Runtime/Engine/Public/ObjectPropertyTrace.h, строка 36 · prototype

```
void FObjectPropertyTrace::UnregisterObject(const UObject * InObject)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340871)

Комментарий исходника

```
Unregister a UObject to be traced by the system
```

<a id="sym-1380015"></a>

## FObjectPropertyTrace::IsObjectRegistered

Source/Runtime/Engine/Public/ObjectPropertyTrace.h, строка 39 · prototype

```
bool FObjectPropertyTrace::IsObjectRegistered(const UObject * InObject)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340872)

Комментарий исходника

```
Check whether an object is registered
```

<a id="sym-1380016"></a>

## UObjectTraceWorldSubsystem::UObjectTraceWorldSubsystem

Source/Runtime/Engine/Public/ObjectTrace.h, строка 19 · function

```
UObjectTraceWorldSubsystem::UObjectTraceWorldSubsystem()
```

AST · строки 19–21

```
20 Инициализирует — : FrameIndex(0), RecordingIndex(0), ElapsedTime(0.0)
21 Пустое тело функции.
```

<a id="sym-1380017"></a>

## UObjectTraceWorldSubsystem::ShouldCreateSubsystem

Source/Runtime/Engine/Public/ObjectTrace.h, строка 24 · function

```
bool UObjectTraceWorldSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–27

```
26 Возвращает false
```

<a id="sym-1380018"></a>

## FObjectTrace::Init

Source/Runtime/Engine/Public/ObjectTrace.h, строка 51 · prototype

```
void FObjectTrace::Init()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340883)

Комментарий исходника

```
Initialize object tracing
```

<a id="sym-1380019"></a>

## FObjectTrace::Destroy

Source/Runtime/Engine/Public/ObjectTrace.h, строка 54 · prototype

```
void FObjectTrace::Destroy()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340884)

Комментарий исходника

```
Shut down object tracing
```

<a id="sym-1380020"></a>

## FObjectTrace::Reset

Source/Runtime/Engine/Public/ObjectTrace.h, строка 57 · prototype

```
void FObjectTrace::Reset()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340885)

Комментарий исходника

```
Reset Caches so a new trace can be started
```

<a id="sym-1380021"></a>

## FObjectTrace::OutputType

Source/Runtime/Engine/Public/ObjectTrace.h, строка 60 · prototype

```
void FObjectTrace::OutputType(const UStruct * InType)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340897)

Комментарий исходника

```
Helper function to output an type (class or struct)
```

<a id="sym-1380022"></a>

## FObjectTrace::OutputClass

Source/Runtime/Engine/Public/ObjectTrace.h, строка 64 · function

```
void FObjectTrace::OutputClass(const UClass * InClass)
```

Передаёт управление OutputType с аргументами InClass. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает OutputType(InClass)
```

<a id="sym-1380023"></a>

## FObjectTrace::OutputObject

Source/Runtime/Engine/Public/ObjectTrace.h, строка 70 · prototype

```
bool FObjectTrace::OutputObject(const UObject * InObject,UObject * InUserDefinedOuter=nullptr)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340901)

Комментарий исходника

```
Helper function to output an object
```

<a id="sym-1380024"></a>

## FObjectTrace::OutputInstance

Source/Runtime/Engine/Public/ObjectTrace.h, строка 73 · prototype

```
void FObjectTrace::OutputInstance(const UObject * InOuterObject,uint64 InInstanceId,uint64 InOuterId,UStruct * InType,const FString & InName,const FString & InPathName=FString ())
```

[Разбор связанной реализации](symbols-1341.md#sym-1340900)

Комментарий исходника

```
Helper function to output an "object instance" which is not an actual UObject
```

<a id="sym-1380025"></a>

## FObjectTrace::OutputObjectTransform

Source/Runtime/Engine/Public/ObjectTrace.h, строка 76 · prototype

```
void FObjectTrace::OutputObjectTransform(const UObject * InObject,const FTransform & InTransform,ETeleportType InTeleportType)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340902)

Комментарий исходника

```
Helper function to output an object transform
```

<a id="sym-1380026"></a>

## FObjectTrace::OutputObjectLifetimeBegin

Source/Runtime/Engine/Public/ObjectTrace.h, строка 79 · prototype

```
void FObjectTrace::OutputObjectLifetimeBegin(const UObject * InObject,UObject * InUserDefinedOuter=nullptr)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340904)

Комментарий исходника

```
Helper function to output object creation event
```

<a id="sym-1380027"></a>

## FObjectTrace::OutputInstanceLifetimeEnd

Source/Runtime/Engine/Public/ObjectTrace.h, строка 82 · prototype

```
void FObjectTrace::OutputInstanceLifetimeEnd(const UObject * InOuterObject,uint64 InInstanceId)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340905)

Комментарий исходника

```
Helper function to output object destruction event
```

<a id="sym-1380028"></a>

## FObjectTrace::OutputObjectLifetimeEnd

Source/Runtime/Engine/Public/ObjectTrace.h, строка 85 · prototype

```
void FObjectTrace::OutputObjectLifetimeEnd(const UObject * InObject)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340906)

Комментарий исходника

```
Helper function to output object destruction event
```

<a id="sym-1380029"></a>

## FObjectTrace::OutputView

Source/Runtime/Engine/Public/ObjectTrace.h, строка 88 · prototype

```
void FObjectTrace::OutputView(const UObject * InPlayer,const FSceneView * InView)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340898)

Комментарий исходника

```
Helper function to output camera information for a player
```

<a id="sym-1380030"></a>

## FObjectTrace::OutputObjectEvent

Source/Runtime/Engine/Public/ObjectTrace.h, строка 91 · prototype

```
void FObjectTrace::OutputObjectEvent(const UObject * InObject,const TCHAR * InEvent)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340903)

Комментарий исходника

```
Helper function to output an object event
```

<a id="sym-1380031"></a>

## FObjectTrace::OutputPawnPossess

Source/Runtime/Engine/Public/ObjectTrace.h, строка 94 · prototype

```
void FObjectTrace::OutputPawnPossess(const UObject * InController,const UObject * InPawn)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340907)

Комментарий исходника

```
Helper function to output controller attach event
```

<a id="sym-1380032"></a>

## FObjectTrace::AllocateInstanceId

Source/Runtime/Engine/Public/ObjectTrace.h, строка 97 · prototype

```
uint64 FObjectTrace::AllocateInstanceId()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340886)

Комментарий исходника

```
Helper function to allocate a new object Id
```

<a id="sym-1380033"></a>

## FObjectTrace::GetObjectId

Source/Runtime/Engine/Public/ObjectTrace.h, строка 100 · prototype

```
uint64 FObjectTrace::GetObjectId(const UObject * InObject)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340887)

Комментарий исходника

```
Helper function to get an object ID from a UObject
```

<a id="sym-1380034"></a>

## FObjectTrace::GetObjectFromId

Source/Runtime/Engine/Public/ObjectTrace.h, строка 103 · prototype

```
UObject * FObjectTrace::GetObjectFromId(uint64 id)
```

[Разбор связанной реализации](symbols-1381.md#sym-1380043)

Комментарий исходника

```
Helper function to get the UObject from an ObjectId, if the UObject still exists
```

<a id="sym-1380035"></a>

## FObjectTrace::GetObjectWorldTickCounter

Source/Runtime/Engine/Public/ObjectTrace.h, строка 106 · prototype

```
uint16 FObjectTrace::GetObjectWorldTickCounter(const UObject * InObject)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340896)

Комментарий исходника

```
Helper function to get an object's world's tick counter
```

<a id="sym-1380036"></a>

## FObjectTrace::ResetWorldElapsedTime

Source/Runtime/Engine/Public/ObjectTrace.h, строка 109 · prototype

```
void FObjectTrace::ResetWorldElapsedTime(const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340890)

Комментарий исходника

```
reset the world elapsed time to 0
```

<a id="sym-1380037"></a>

## FObjectTrace::GetWorldElapsedTime

Source/Runtime/Engine/Public/ObjectTrace.h, строка 112 · prototype

```
double FObjectTrace::GetWorldElapsedTime(const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340891)

Комментарий исходника

```
Helper function to get a world's elapsed time
```

<a id="sym-1380038"></a>

## FObjectTrace::GetObjectWorldElapsedTime

Source/Runtime/Engine/Public/ObjectTrace.h, строка 115 · prototype

```
double FObjectTrace::GetObjectWorldElapsedTime(const UObject * InObject)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340892)

Комментарий исходника

```
Helper function to get an object's world's elapsed time
```

<a id="sym-1380039"></a>

## FObjectTrace::SetWorldRecordingIndex

Source/Runtime/Engine/Public/ObjectTrace.h, строка 118 · prototype

```
void FObjectTrace::SetWorldRecordingIndex(const UWorld * World,uint16 Index)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340893)

Комментарий исходника

```
Helper function to set a world's recording index
```

<a id="sym-1380040"></a>

## FObjectTrace::GetWorldRecordingIndex

Source/Runtime/Engine/Public/ObjectTrace.h, строка 121 · prototype

```
uint16 FObjectTrace::GetWorldRecordingIndex(const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340894)

Комментарий исходника

```
Helper function to get a world's recording index
```

<a id="sym-1380041"></a>

## FObjectTrace::GetObjectWorldRecordingIndex

Source/Runtime/Engine/Public/ObjectTrace.h, строка 124 · prototype

```
uint16 FObjectTrace::GetObjectWorldRecordingIndex(const UObject * InObject)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340895)

Комментарий исходника

```
Helper function to get an object's world's recording index
```

<a id="sym-1380042"></a>

## FObjectTrace::OutputWorld

Source/Runtime/Engine/Public/ObjectTrace.h, строка 127 · prototype

```
void FObjectTrace::OutputWorld(const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340908)

Комментарий исходника

```
Helper function to output a world
```

<a id="sym-1380043"></a>

## FObjectTrace::GetObjectFromId

Source/Runtime/Engine/Public/ObjectTrace.h, строка 208 · function

```
UObject * FObjectTrace::GetObjectFromId(uint64 id)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 208–211

```
210 Возвращает nullptr
```

<a id="sym-1380044"></a>

## AccumulatePSOMetrics

Source/Runtime/Engine/Public/PSOMetrics.h, строка 15 · prototype

```
void AccumulatePSOMetrics(float CompilationDuration)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340967)

Комментарий исходника

```
Accumulate PSO metric is called for each individual PSO compilation.
At the moment only IOS and Android platforms will call this.
```

<a id="sym-1380045"></a>

## GetPSOCompilationMetrics

Source/Runtime/Engine/Public/PSOMetrics.h, строка 18 · prototype

```
void GetPSOCompilationMetrics(float & DurationSum,int & Count)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340968)

Комментарий исходника

```
retrieves the current metrics and set it to zero
```

<a id="sym-1380046"></a>

## FPSOPrecacheParams::FPSOPrecacheParams

Source/Runtime/Engine/Public/PSOPrecache.h, строка 31 · function

```
FPSOPrecacheParams::FPSOPrecacheParams()
```

AST · строки 31–58

```
33 Записывает в PrimitiveType значение (uint8)PT_TriangleList
34 Записывает в bDefaultMaterial значение false
35 Записывает в bCanvasMaterial значение false
36 Записывает в bSplineMesh значение false
37 Записывает в bSkinnedMesh значение false
38 Записывает в bRenderInMainPass значение true
39 Записывает в bRenderInDepthPass значение true
40 Записывает в bStaticLighting значение true
41 Записывает в bCastShadow значение true
42 Записывает в bRenderCustomDepth значение false
43 Записывает в bAffectDynamicIndirectLighting значение true
44 Записывает в bReverseCulling значение false
45 Записывает в bDisableBackFaceCulling значение false
46 Записывает в bCastShadowAsTwoSided значение false
47 Записывает в bForceLODModel значение false
48 Записывает в Mobility значение (uint8)EComponentMobility::Static
49 Записывает в bAnyMaterialHasWorldPositionOffset значение false
50 Записывает в StencilWriteMask значение (uint8)EStencilMask::SM_Default
51 Записывает в BasePassPixelFormat значение (uint16)PF_Unknown
52 Записывает в bHasWPODistance значение false
53 Записывает в bHasPixelDistance значение false
54 Записывает в bIgnoreMaskMaterial значение false
55 Записывает в bRequireRTDynamicGeometryUpdate значение false
57 Записывает в Unused значение 0
```

<a id="sym-1380047"></a>

## FPSOPrecacheParams::operator ==

Source/Runtime/Engine/Public/PSOPrecache.h, строка 60 · function

```
bool FPSOPrecacheParams::operator ==(const FPSOPrecacheParams & Other) const
```

Результат определяет оператор == для левого операнда Data и правого операнда Other.Data.

AST · строки 60–63

```
62 Возвращает Data == Other.Data
```

<a id="sym-1380048"></a>

## FPSOPrecacheParams::operator !=

Source/Runtime/Engine/Public/PSOPrecache.h, строка 65 · function

```
bool FPSOPrecacheParams::operator !=(const FPSOPrecacheParams & rhs) const
```

AST · строки 65–68

```
67 Возвращает !(*this == rhs)
```

<a id="sym-1380049"></a>

## GetTypeHash

Source/Runtime/Engine/Public/PSOPrecache.h, строка 70 · function

```
uint32 GetTypeHash(const FPSOPrecacheParams & Params)
```

Возвращает результат GetTypeHash с аргументами Params.Data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает GetTypeHash(Params.Data)
```

<a id="sym-1380050"></a>

## FPSOPrecacheParams::SetMobility

Source/Runtime/Engine/Public/PSOPrecache.h, строка 75 · function

```
void FPSOPrecacheParams::SetMobility(EComponentMobility::Type InMobility)
```

AST · строки 75–78

```
77 Записывает в Mobility значение (uint8)InMobility
```

<a id="sym-1380051"></a>

## FPSOPrecacheParams::GetMobility

Source/Runtime/Engine/Public/PSOPrecache.h, строка 80 · function

```
TEnumAsByte<EComponentMobility::Type> FPSOPrecacheParams::GetMobility() const
```

AST · строки 80–83

```
82 Возвращает TEnumAsByte<EComponentMobility::Type>((EComponentMobility::Type)Mobility)
```

<a id="sym-1380052"></a>

## FPSOPrecacheParams::IsMoveable

Source/Runtime/Engine/Public/PSOPrecache.h, строка 85 · function

```
bool FPSOPrecacheParams::IsMoveable() const
```

AST · строки 85–88

```
87 Возвращает Mobility == EComponentMobility::Movable || Mobility == EComponentMobility::Stationary
```

<a id="sym-1380053"></a>

## FPSOPrecacheParams::SetStencilWriteMask

Source/Runtime/Engine/Public/PSOPrecache.h, строка 90 · function

```
void FPSOPrecacheParams::SetStencilWriteMask(EStencilMask InStencilMask)
```

AST · строки 90–93

```
92 Записывает в StencilWriteMask значение (uint8)InStencilMask
```

<a id="sym-1380054"></a>

## FPSOPrecacheParams::GetStencilWriteMask

Source/Runtime/Engine/Public/PSOPrecache.h, строка 95 · function

```
TEnumAsByte<EStencilMask> FPSOPrecacheParams::GetStencilWriteMask() const
```

AST · строки 95–98

```
97 Возвращает TEnumAsByte<EStencilMask>((EStencilMask)StencilWriteMask)
```

<a id="sym-1380055"></a>

## FPSOPrecacheParams::SetBassPixelFormat

Source/Runtime/Engine/Public/PSOPrecache.h, строка 100 · function

```
void FPSOPrecacheParams::SetBassPixelFormat(EPixelFormat InBasePassPixelFormat)
```

AST · строки 100–103

```
102 Записывает в BasePassPixelFormat значение (uint16)InBasePassPixelFormat
```

<a id="sym-1380056"></a>

## FPSOPrecacheParams::GetBassPixelFormat

Source/Runtime/Engine/Public/PSOPrecache.h, строка 105 · function

```
EPixelFormat FPSOPrecacheParams::GetBassPixelFormat() const
```

AST · строки 105–108

```
107 Возвращает (EPixelFormat)BasePassPixelFormat
```

<a id="sym-1380057"></a>

## FPSOPrecacheVertexFactoryData::FPSOPrecacheVertexFactoryData

Source/Runtime/Engine/Public/PSOPrecache.h, строка 162 · prototype

```
FPSOPrecacheVertexFactoryData::FPSOPrecacheVertexFactoryData()
```

Явное объявление · строки 162–162

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1380058"></a>

## FPSOPrecacheVertexFactoryData::FPSOPrecacheVertexFactoryData

Source/Runtime/Engine/Public/PSOPrecache.h, строка 163 · function

```
FPSOPrecacheVertexFactoryData::FPSOPrecacheVertexFactoryData(const FVertexFactoryType * InVertexFactoryType)
```

AST · строки 163–163

```
163 Инициализирует — : VertexFactoryType(InVertexFactoryType), CustomDefaultVertexDeclaration(nullptr)
163 Пустое тело функции.
```

<a id="sym-1380059"></a>

## FPSOPrecacheVertexFactoryData::FPSOPrecacheVertexFactoryData

Source/Runtime/Engine/Public/PSOPrecache.h, строка 164 · prototype

```
FPSOPrecacheVertexFactoryData::FPSOPrecacheVertexFactoryData(const FVertexFactoryType * InVertexFactoryType,const FVertexDeclarationElementList & ElementList)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340981)

<a id="sym-1380060"></a>

## FPSOPrecacheVertexFactoryData::operator ==

Source/Runtime/Engine/Public/PSOPrecache.h, строка 171 · function

```
bool FPSOPrecacheVertexFactoryData::operator ==(const FPSOPrecacheVertexFactoryData & Other) const
```

AST · строки 171–174

```
173 Возвращает VertexFactoryType == Other.VertexFactoryType && CustomDefaultVertexDeclaration == Other.CustomDefaultVertexDeclaration
```

<a id="sym-1380061"></a>

## FPSOPrecacheVertexFactoryData::operator !=

Source/Runtime/Engine/Public/PSOPrecache.h, строка 176 · function

```
bool FPSOPrecacheVertexFactoryData::operator !=(const FPSOPrecacheVertexFactoryData & rhs) const
```

AST · строки 176–179

```
178 Возвращает !(*this == rhs)
```

<a id="sym-1380062"></a>

## GetTypeHash

Source/Runtime/Engine/Public/PSOPrecache.h, строка 181 · function

```
uint32 GetTypeHash(const FPSOPrecacheVertexFactoryData & Params)
```

AST · строки 181–184

```
183 Возвращает HashCombine(PointerHash(Params.VertexFactoryType), PointerHash(Params.CustomDefaultVertexDeclaration))
```

<a id="sym-1380063"></a>

## AddMaterialInterfacePSOPrecacheParamsToList

Source/Runtime/Engine/Public/PSOPrecache.h, строка 201 · prototype

```
void AddMaterialInterfacePSOPrecacheParamsToList(const FMaterialInterfacePSOPrecacheParams & EntryToAdd,FMaterialInterfacePSOPrecacheParamsList & List)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340982)

<a id="sym-1380064"></a>

## FShaderPreloadData::FShaderPreloadData

Source/Runtime/Engine/Public/PSOPrecache.h, строка 205 · prototype

```
FShaderPreloadData::FShaderPreloadData()
```

Явное объявление · строки 205–205

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1380065"></a>

## FShaderPreloadData::FShaderPreloadData

Source/Runtime/Engine/Public/PSOPrecache.h, строка 207 · function

```
FShaderPreloadData::FShaderPreloadData(const TShaderRef<FShader> & InShader)
```

Передаёт управление Shaders.Emplace с аргументами InShader. Сам вызов записан как отдельная инструкция.

AST · строки 207–210

```
209 Вызывает Shaders.Emplace(InShader)
```

<a id="sym-1380066"></a>

## FShaderPreloadData::FShaderPreloadData

Source/Runtime/Engine/Public/PSOPrecache.h, строка 212 · function

```
FShaderPreloadData::FShaderPreloadData(TArray<TShaderRef<FShader>,TInlineAllocator<3>> && InShaders)
```

AST · строки 212–215

```
213 Инициализирует — : Shaders(MoveTemp(InShaders))
214 Пустое тело функции.
```

<a id="sym-1380067"></a>

## GetPSOPrecacheMode

Source/Runtime/Engine/Public/PSOPrecache.h, строка 227 · prototype

```
EPSOPrecacheMode GetPSOPrecacheMode()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340973)

<a id="sym-1380068"></a>

## FPSOPrecacheData::SetComputeShader

Source/Runtime/Engine/Public/PSOPrecache.h, строка 256 · function

```
bool FPSOPrecacheData::SetComputeShader(const TShaderRef<FShader> & InComputeShader)
```

AST · строки 256–272

```
258 Если (GetPSOPrecacheMode() == EPSOPrecacheMode::PreloadShader)
260   Вызывает ShaderPreloadData.Shaders.Emplace(InComputeShader)
262 Иначе
264   Объявляет — FRHIComputeShader* ComputeShaderRHI = InComputeShader.GetComputeShader(false);
265   Если (!ComputeShaderRHI)
267     Возвращает false
269   Записывает в ComputeInitializer значение FComputePipelineStateInitializer(ComputeShaderRHI, InComputeShader.GetSpecializationConstants())
271 Возвращает true
```

<a id="sym-1380069"></a>

## FMaterialPSOPrecacheParams::operator ==

Source/Runtime/Engine/Public/PSOPrecache.h, строка 289 · function

```
bool FMaterialPSOPrecacheParams::operator ==(const FMaterialPSOPrecacheParams & Other) const
```

AST · строки 289–295

```
291 Возвращает FeatureLevel == Other.FeatureLevel && Material == Other.Material && VertexFactoryData == Other.VertexFactoryData && PrecachePSOParams == Other.PrecachePSOParams
```

<a id="sym-1380070"></a>

## FMaterialPSOPrecacheParams::operator !=

Source/Runtime/Engine/Public/PSOPrecache.h, строка 297 · function

```
bool FMaterialPSOPrecacheParams::operator !=(const FMaterialPSOPrecacheParams & rhs) const
```

AST · строки 297–300

```
299 Возвращает !(*this == rhs)
```

<a id="sym-1380071"></a>

## GetTypeHash

Source/Runtime/Engine/Public/PSOPrecache.h, строка 302 · function

```
uint32 GetTypeHash(const FMaterialPSOPrecacheParams & Params)
```

AST · строки 302–306

```
304 Возвращает HashCombine(GetTypeHash(Params.FeatureLevel), HashCombine(PointerHash(Params.Material), HashCombine(GetTypeHash(Params.VertexFactoryData), GetTypeHash(Params.PrecachePSOParams))))
```

<a id="sym-1380072"></a>

## FGlobalPSOCollectorManager::GetPSOCollectorCount

Source/Runtime/Engine/Public/PSOPrecache.h, строка 322 · function

```
int32 FGlobalPSOCollectorManager::GetPSOCollectorCount()
```

AST · строки 322–322

```
322 Возвращает PSOCollectorCount
```

<a id="sym-1380073"></a>

## FGlobalPSOCollectorManager::GetCollectFunction

Source/Runtime/Engine/Public/PSOPrecache.h, строка 323 · function

```
GlobalPSOCollectorFunction FGlobalPSOCollectorManager::GetCollectFunction(int32 Index)
```

AST · строки 323–327

```
325 Вызывает check(Index < MaxPSOCollectorCount)
326 Возвращает PSOCollectors[Index].CollectFunction
```

<a id="sym-1380074"></a>

## FGlobalPSOCollectorManager::GetName

Source/Runtime/Engine/Public/PSOPrecache.h, строка 328 · function

```
const TCHAR * FGlobalPSOCollectorManager::GetName(int32 Index)
```

AST · строки 328–336

```
330 Если (Index == INDEX_NONE)
332   Возвращает TEXT("Unknown")
334 Вызывает check(Index < MaxPSOCollectorCount)
335 Возвращает PSOCollectors[Index].Name
```

<a id="sym-1380075"></a>

## FGlobalPSOCollectorManager::GetIndex

Source/Runtime/Engine/Public/PSOPrecache.h, строка 337 · prototype

```
int32 FGlobalPSOCollectorManager::GetIndex(const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340984)

<a id="sym-1380076"></a>

## FRegisterGlobalPSOCollectorFunction::FRegisterGlobalPSOCollectorFunction

Source/Runtime/Engine/Public/PSOPrecache.h, строка 360 · function

```
FRegisterGlobalPSOCollectorFunction::FRegisterGlobalPSOCollectorFunction(GlobalPSOCollectorFunction InCollectFunction,const TCHAR * InName)
```

AST · строки 360–368

```
362 Записывает в Index значение FGlobalPSOCollectorManager::PSOCollectorCount
363 Вызывает check(Index < FGlobalPSOCollectorManager::MaxPSOCollectorCount)
365 Записывает в FGlobalPSOCollectorManager::PSOCollectors[Index].CollectFunction значение InCollectFunction
366 Записывает в FGlobalPSOCollectorManager::PSOCollectors[Index].Name значение InName
367 Операция — FGlobalPSOCollectorManager::PSOCollectorCount++
```

<a id="sym-1380077"></a>

## FRegisterGlobalPSOCollectorFunction::~FRegisterGlobalPSOCollectorFunction

Source/Runtime/Engine/Public/PSOPrecache.h, строка 370 · function

```
FRegisterGlobalPSOCollectorFunction::~FRegisterGlobalPSOCollectorFunction()
```

AST · строки 370–374

```
372 Записывает в FGlobalPSOCollectorManager::PSOCollectors[Index].CollectFunction значение nullptr
373 Записывает в FGlobalPSOCollectorManager::PSOCollectors[Index].Name значение nullptr
```

<a id="sym-1380078"></a>

## FRegisterGlobalPSOCollectorFunction::GetIndex

Source/Runtime/Engine/Public/PSOPrecache.h, строка 376 · function

```
int32 FRegisterGlobalPSOCollectorFunction::GetIndex() const
```

AST · строки 376–376

```
376 Возвращает Index
```

<a id="sym-1380079"></a>

## IsComponentPSOPrecachingEnabled

Source/Runtime/Engine/Public/PSOPrecache.h, строка 387 · prototype

```
bool IsComponentPSOPrecachingEnabled()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340975)

Комментарий исходника

```
Precaching PSOs for components?
```

<a id="sym-1380080"></a>

## IsResourcePSOPrecachingEnabled

Source/Runtime/Engine/Public/PSOPrecache.h, строка 392 · prototype

```
bool IsResourcePSOPrecachingEnabled()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340976)

Комментарий исходника

```
Precaching PSOs for resources?
```

<a id="sym-1380081"></a>

## ShouldBoostPSOPrecachePriorityOnDraw

Source/Runtime/Engine/Public/PSOPrecache.h, строка 397 · prototype

```
bool ShouldBoostPSOPrecachePriorityOnDraw()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340977)

Комментарий исходника

```
Boost drawn PSO precache request priority
```

<a id="sym-1380082"></a>

## IsPSOShaderPreloadingEnabled

Source/Runtime/Engine/Public/PSOPrecache.h, строка 402 · prototype

```
bool IsPSOShaderPreloadingEnabled()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340974)

Комментарий исходника

```
Dynamically preload shaders
```

<a id="sym-1380083"></a>

## BoostPrecachedPSORequestsOnDraw

Source/Runtime/Engine/Public/PSOPrecache.h, строка 407 · prototype

```
void BoostPrecachedPSORequestsOnDraw(const class FPrimitiveSceneInfo * SceneInfo)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340980)

Комментарий исходника

```
Boost the primitive's precache PSO jobs to highest priority.
```

<a id="sym-1380084"></a>

## PrecachePSO

Source/Runtime/Engine/Public/PSOPrecache.h, строка 412 · prototype

```
bool PrecachePSO(const FGraphicsPipelineStateInitializer & GraphicsPSO)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340992)

Комментарий исходника

```
Precache graphics PSO and return true if PSO is fully precached
```

<a id="sym-1380085"></a>

## PrecachePSO

Source/Runtime/Engine/Public/PSOPrecache.h, строка 417 · prototype

```
bool PrecachePSO(const FComputePipelineStateInitializer & ComputePSO)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340993)

Комментарий исходника

```
Precache compute PSO and return true if PSO is fully precached
```

<a id="sym-1380086"></a>

## RequestPrecachePSOs

Source/Runtime/Engine/Public/PSOPrecache.h, строка 422 · prototype

```
FPSOPrecacheRequestResultArray RequestPrecachePSOs(EPSOPrecacheType PSOPrecacheType,const FPSOPrecacheDataArray & PSOInitializers)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340985)

Комментарий исходника

```
Start the actual async PSO precache request from the given list of initializers
```

<a id="sym-1380087"></a>

## GetPSOPrecacheProxyCreationStrategy

Source/Runtime/Engine/Public/PSOPrecacheComponent.h, строка 30 · prototype

```
EPSOPrecacheProxyCreationStrategy GetPSOPrecacheProxyCreationStrategy(int32 OverrideValue=-1)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340978)

<a id="sym-1380088"></a>

## ProxyCreationWhenPSOReady

Source/Runtime/Engine/Public/PSOPrecacheComponent.h, строка 36 · prototype

```
bool ProxyCreationWhenPSOReady()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340979)

Комментарий исходника

```
Delay component proxy creation when it's requested PSOs are still precaching
```

<a id="sym-1380089"></a>

## FPSOPrecacheComponentData::Reset

Source/Runtime/Engine/Public/PSOPrecacheComponent.h, строка 40 · function

```
void FPSOPrecacheComponentData::Reset()
```

AST · строки 40–47

```
42 Ветка препроцессора — #if UE_WITH_PSO_PRECACHING
43   Записывает в bPSOPrecacheCalled значение false
44   Записывает в PSOPrecacheRequestPriority значение EPSOPrecachePriority::Medium
45   Вызывает MaterialPSOPrecacheRequestIDs.Empty()
```

<a id="sym-1380090"></a>

## FPSOPrecacheComponentData::IsPSOPrecaching

Source/Runtime/Engine/Public/PSOPrecacheComponent.h, строка 49 · function

```
bool FPSOPrecacheComponentData::IsPSOPrecaching() const
```

AST · строки 49–56

```
51 Ветка препроцессора — #if UE_WITH_PSO_PRECACHING
52   Возвращает LatestPSOPrecacheJobSetCompleted != LatestPSOPrecacheJobSet
53   Ветка препроцессора — #else
54     Возвращает false
```

<a id="sym-1380091"></a>

## FPSOPrecacheComponentData::IsPSOPrecacheCalled

Source/Runtime/Engine/Public/PSOPrecacheComponent.h, строка 58 · function

```
bool FPSOPrecacheComponentData::IsPSOPrecacheCalled() const
```

AST · строки 58–65

```
60 Ветка препроцессора — #if UE_WITH_PSO_PRECACHING
61   Возвращает bPSOPrecacheCalled
62   Ветка препроцессора — #else
63     Возвращает false
```

<a id="sym-1380092"></a>

## FPSOPrecacheComponentData::GetMaterialPSOPrecacheRequestIDs

Source/Runtime/Engine/Public/PSOPrecacheComponent.h, строка 68 · function

```
const TArray<FMaterialPSOPrecacheRequestID> & FPSOPrecacheComponentData::GetMaterialPSOPrecacheRequestIDs() const
```

Границы Ctags · строки 68–71

```
70 Возвращает MaterialPSOPrecacheRequestIDs
```

<a id="sym-1380093"></a>

## FPSOPrecacheComponentData::SetLatestJobSetCompleted

Source/Runtime/Engine/Public/PSOPrecacheComponent.h, строка 73 · function

```
void FPSOPrecacheComponentData::SetLatestJobSetCompleted(int32 JobSetThatJustCompleted)
```

AST · строки 73–77

```
75 Объявляет — int32 CurrJobSetCompleted = LatestPSOPrecacheJobSetCompleted.load();
76 Цикл с условием — while (CurrJobSetCompleted < JobSetThatJustCompleted && !LatestPSOPrecacheJobSetCompleted.compare_exchange_weak(CurrJobSetCompleted, JobSetThatJustCompleted))
```

<a id="sym-1380094"></a>

## FPSOPrecacheComponentData::UsePSOPrecacheFallbackMaterial

Source/Runtime/Engine/Public/PSOPrecacheComponent.h, строка 80 · function

```
bool FPSOPrecacheComponentData::UsePSOPrecacheFallbackMaterial() const
```

AST · строки 80–87

```
82 Ветка препроцессора — #if UE_WITH_PSO_PRECACHING
83   Возвращает IsPSOPrecaching() && GetPSOPrecacheProxyCreationStrategy() == EPSOPrecacheProxyCreationStrategy::UseFallbackMaterialUntilPSOPrecached
84   Ветка препроцессора — #else
85     Возвращает false
```

<a id="sym-1380095"></a>

## FPSOPrecacheComponentData::SetMaterialPSOPrecacheData

Source/Runtime/Engine/Public/PSOPrecacheComponent.h, строка 91 · prototype

```
void FPSOPrecacheComponentData::SetMaterialPSOPrecacheData(ComponentType * Component,TArray<FMaterialPSOPrecacheRequestID> & InMaterialPSOPrecacheRequestIDs,const FGraphEventArray & PSOPrecacheCompileEvents,PrecachedFinishedCallback InCallback)
```

[Разбор связанной реализации](symbols-1381.md#sym-1380104)

Комментарий исходника

```
Set all the PSO precaching data and mark as precached - will also kick task to run when precaching is done and given callback will be executed then when the component is still valid
```

<a id="sym-1380096"></a>

## FPSOPrecacheComponentData::CheckPSOPrecachingAndBoostPriority

Source/Runtime/Engine/Public/PSOPrecacheComponent.h, строка 94 · prototype

```
bool FPSOPrecacheComponentData::CheckPSOPrecachingAndBoostPriority(EPSOPrecachePriority NewPSOPrecachePriority)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340986)

Комментарий исходника

```
Check if PSOs are still compiling, and if so, boost them to requested priority
```

<a id="sym-1380097"></a>

## TPSOWeakPtrTraits::Make

Source/Runtime/Engine/Public/PSOPrecacheComponent.h, строка 125 · function

```
WeakType TPSOWeakPtrTraits::Make(T * Ptr)
```

Возвращает результат WeakType с аргументами Ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–125

```
125 Возвращает WeakType(Ptr)
```

<a id="sym-1380098"></a>

## TPSOWeakPtrTraits::Get

Source/Runtime/Engine/Public/PSOPrecacheComponent.h, строка 126 · function

```
T * TPSOWeakPtrTraits::Get(const WeakType & W)
```

Возвращает результат W.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает W.Get()
```

<a id="sym-1380099"></a>

## FPSOPrecacheFinishedTask::FPSOPrecacheFinishedTask

Source/Runtime/Engine/Public/PSOPrecacheComponent.h, строка 134 · function

```
FPSOPrecacheFinishedTask::FPSOPrecacheFinishedTask(ComponentType * Component,int32 InJobSetThatJustCompleted,PrecachedFinishedOnComponentCallback InCallback)
```

AST · строки 134–139

```
135 Инициализирует — : WeakComponent(TPSOWeakPtrTraits<ComponentType>::Make(Component)), JobSetThatJustCompleted(InJobSetThatJustCompleted), Callback(InCallback)
138 Пустое тело функции.
```

<a id="sym-1380100"></a>

## FPSOPrecacheFinishedTask::GetStatId

Source/Runtime/Engine/Public/PSOPrecacheComponent.h, строка 141 · function

```
TStatId FPSOPrecacheFinishedTask::GetStatId()
```

Возвращает результат TStatId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–141

```
141 Возвращает TStatId()
```

<a id="sym-1380101"></a>

## FPSOPrecacheFinishedTask::GetDesiredThread

Source/Runtime/Engine/Public/PSOPrecacheComponent.h, строка 142 · function

```
ENamedThreads::Type FPSOPrecacheFinishedTask::GetDesiredThread()
```

AST · строки 142–142

```
142 Возвращает ENamedThreads::GameThread
```

<a id="sym-1380102"></a>

## FPSOPrecacheFinishedTask::GetSubsequentsMode

Source/Runtime/Engine/Public/PSOPrecacheComponent.h, строка 143 · function

```
ESubsequentsMode::Type FPSOPrecacheFinishedTask::GetSubsequentsMode()
```

AST · строки 143–143

```
143 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1380103"></a>

## FPSOPrecacheFinishedTask::DoTask

Source/Runtime/Engine/Public/PSOPrecacheComponent.h, строка 145 · function

```
void FPSOPrecacheFinishedTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 145–155

```
147 Если (ComponentType* Component = TPSOWeakPtrTraits<ComponentType>::Get(WeakComponent))
149   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_PSOPrecacheFinishedTask)
150   Объявляет — FPSOPrecacheComponentData& PSOPrecacheComponentData = Component->GetPSOPrecacheComponentData();
151   Вызывает PSOPrecacheComponentData.SetLatestJobSetCompleted(JobSetThatJustCompleted)
153   Вызывает Callback()
```

<a id="sym-1380104"></a>

## FPSOPrecacheComponentData::SetMaterialPSOPrecacheData

Source/Runtime/Engine/Public/PSOPrecacheComponent.h, строка 165 · function

```
void FPSOPrecacheComponentData::SetMaterialPSOPrecacheData(ComponentType * Component,TArray<FMaterialPSOPrecacheRequestID> & InMaterialPSOPrecacheRequestIDs,const FGraphEventArray & PSOPrecacheCompileEvents,PrecachedFinishedCallback InCallback)
```

AST · строки 165–192

```
171 Ветка препроцессора — #if UE_WITH_PSO_PRECACHING
172   Записывает в MaterialPSOPrecacheRequestIDs значение MoveTemp(InMaterialPSOPrecacheRequestIDs)
173   Записывает в bPSOPrecacheCalled значение true
177   Если (GetPSOPrecacheProxyCreationStrategy() != EPSOPrecacheProxyCreationStrategy::AlwaysCreate)
179     Объявляет — int32 NewJobID = LatestPSOPrecacheJobSet + 1;
180     Записывает в LatestPSOPrecacheJobSet значение NewJobID
181     Если (!PSOPrecacheCompileEvents.IsEmpty())
183       Вызывает TGraphTask<FPSOPrecacheFinishedTask<ComponentType, PrecachedFinishedCallback>>::CreateTask(&PSOPrecacheCompileEvents).ConstructAndDispatchWhenReady(Component, NewJobID, InCallback)
185     Иначе
188       Записывает в LatestPSOPrecacheJobSetCompleted значение NewJobID
```

<a id="sym-1380105"></a>

## IPSOCollector::IPSOCollector

Source/Runtime/Engine/Public/PSOPrecacheMaterial.h, строка 27 · function

```
IPSOCollector::IPSOCollector(int32 InPSOCollectorIndex)
```

AST · строки 27–27

```
27 Инициализирует — : PSOCollectorIndex(InPSOCollectorIndex)
27 Пустое тело функции.
```

<a id="sym-1380106"></a>

## IPSOCollector::~IPSOCollector

Source/Runtime/Engine/Public/PSOPrecacheMaterial.h, строка 28 · prototype

```
IPSOCollector::~IPSOCollector()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1380107"></a>

## IPSOCollector::CollectPSOInitializers

Source/Runtime/Engine/Public/PSOPrecacheMaterial.h, строка 31 · prototype

```
void IPSOCollector::CollectPSOInitializers(const FSceneTexturesConfig & SceneTexturesConfig,const FMaterial & Material,const FPSOPrecacheVertexFactoryData & VertexFactoryData,const FPSOPrecacheParams & PreCacheParams,TArray<FPSOPrecacheData> & PSOInitializers)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380108"></a>

## FPSOCollectorCreateManager::GetPSOCollectorCount

Source/Runtime/Engine/Public/PSOPrecacheMaterial.h, строка 50 · function

```
int32 FPSOCollectorCreateManager::GetPSOCollectorCount(EShadingPath ShadingPath)
```

AST · строки 50–50

```
50 Возвращает PSOCollectorCount[(uint32)ShadingPath]
```

<a id="sym-1380109"></a>

## FPSOCollectorCreateManager::GetCreateFunction

Source/Runtime/Engine/Public/PSOPrecacheMaterial.h, строка 51 · function

```
PSOCollectorCreateFunction FPSOCollectorCreateManager::GetCreateFunction(EShadingPath ShadingPath,int32 Index)
```

AST · строки 51–56

```
53 Вызывает check(Index < MaxPSOCollectorCount)
54 Объявляет — uint32 ShadingPathIdx = (uint32)ShadingPath;
55 Возвращает PSOCollectors[ShadingPathIdx][Index].CreateFunction
```

<a id="sym-1380110"></a>

## FPSOCollectorCreateManager::GetName

Source/Runtime/Engine/Public/PSOPrecacheMaterial.h, строка 57 · function

```
const TCHAR * FPSOCollectorCreateManager::GetName(EShadingPath ShadingPath,int32 Index)
```

AST · строки 57–66

```
59 Если (Index == INDEX_NONE)
61   Возвращает TEXT("Unknown")
63 Вызывает check(Index < MaxPSOCollectorCount)
64 Объявляет — uint32 ShadingPathIdx = (uint32)ShadingPath;
65 Возвращает PSOCollectors[ShadingPathIdx][Index].Name
```

<a id="sym-1380111"></a>

## FPSOCollectorCreateManager::GetIndex

Source/Runtime/Engine/Public/PSOPrecacheMaterial.h, строка 67 · prototype

```
int32 FPSOCollectorCreateManager::GetIndex(EShadingPath ShadingPath,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340994)

<a id="sym-1380112"></a>

## FRegisterPSOCollectorCreateFunction::FRegisterPSOCollectorCreateFunction

Source/Runtime/Engine/Public/PSOPrecacheMaterial.h, строка 90 · function

```
FRegisterPSOCollectorCreateFunction::FRegisterPSOCollectorCreateFunction(PSOCollectorCreateFunction InCreateFunction,EShadingPath InShadingPath,const TCHAR * InName)
```

AST · строки 90–101

```
91 Инициализирует — : ShadingPath(InShadingPath)
93 Объявляет — uint32 ShadingPathIdx = (uint32)ShadingPath;
95 Записывает в Index значение FPSOCollectorCreateManager::PSOCollectorCount[ShadingPathIdx]
96 Вызывает check(Index < FPSOCollectorCreateManager::MaxPSOCollectorCount)
98 Записывает в FPSOCollectorCreateManager::PSOCollectors[ShadingPathIdx][Index].CreateFunction значение InCreateFunction
99 Записывает в FPSOCollectorCreateManager::PSOCollectors[ShadingPathIdx][Index].Name значение InName
100 Операция — FPSOCollectorCreateManager::PSOCollectorCount[ShadingPathIdx]++
```

<a id="sym-1380113"></a>

## FRegisterPSOCollectorCreateFunction::~FRegisterPSOCollectorCreateFunction

Source/Runtime/Engine/Public/PSOPrecacheMaterial.h, строка 103 · function

```
FRegisterPSOCollectorCreateFunction::~FRegisterPSOCollectorCreateFunction()
```

AST · строки 103–108

```
105 Объявляет — uint32 ShadingPathIdx = (uint32)ShadingPath;
106 Записывает в FPSOCollectorCreateManager::PSOCollectors[ShadingPathIdx][Index].CreateFunction значение nullptr
107 Записывает в FPSOCollectorCreateManager::PSOCollectors[ShadingPathIdx][Index].Name значение nullptr
```

<a id="sym-1380114"></a>

## FRegisterPSOCollectorCreateFunction::GetIndex

Source/Runtime/Engine/Public/PSOPrecacheMaterial.h, строка 110 · function

```
int32 FRegisterPSOCollectorCreateFunction::GetIndex() const
```

AST · строки 110–110

```
110 Возвращает Index
```

<a id="sym-1380115"></a>

## PrecacheMaterialPSOs

Source/Runtime/Engine/Public/PSOPrecacheMaterial.h, строка 120 · prototype

```
void PrecacheMaterialPSOs(const FMaterialInterfacePSOPrecacheParamsList & PSOPrecacheParamsList,TArray<FMaterialPSOPrecacheRequestID> & OutMaterialPSOPrecacheRequestIDs,FGraphEventArray & OutGraphEvents)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341039)

Комментарий исходника

```
Precache all PSOs for the given material data.
```

<a id="sym-1380116"></a>

## PrecacheMaterialPSOs

Source/Runtime/Engine/Public/PSOPrecacheMaterial.h, строка 125 · prototype

```
FMaterialPSOPrecacheRequestID PrecacheMaterialPSOs(const FMaterialPSOPrecacheParams & MaterialPSOPrecacheParams,EPSOPrecachePriority Priority,FGraphEventArray & GraphEvents)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341041)

Комментарий исходника

```
Precache all PSOs for the given material and parameters.
```

<a id="sym-1380117"></a>

## PreloadMaterialShaderMap

Source/Runtime/Engine/Public/PSOPrecacheMaterial.h, строка 130 · prototype

```
void PreloadMaterialShaderMap(const FMaterial * Material,FGraphEventArray & OutGraphEvents)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341040)

Комментарий исходника

```
Preload all shaders for the given material data.
```

<a id="sym-1380118"></a>

## ReleasePSOPrecacheData

Source/Runtime/Engine/Public/PSOPrecacheMaterial.h, строка 135 · prototype

```
void ReleasePSOPrecacheData(const TArray<FMaterialPSOPrecacheRequestID> & MaterialPSORequestIDs)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341042)

Комментарий исходника

```
Release PSO material request data
```

<a id="sym-1380119"></a>

## BoostPSOPriority

Source/Runtime/Engine/Public/PSOPrecacheMaterial.h, строка 140 · prototype

```
void BoostPSOPriority(EPSOPrecachePriority NewPri,const TArray<FMaterialPSOPrecacheRequestID> & MaterialPSORequestIDs)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341048)

Комментарий исходника

```
Boost priority for all the PSOs still compiling for the request material request IDs
```

<a id="sym-1380120"></a>

## BoostPSOPriorityOnDraw

Source/Runtime/Engine/Public/PSOPrecacheMaterial.h, строка 145 · prototype

```
void BoostPSOPriorityOnDraw(const TArray<FMaterialPSOPrecacheRequestID> & MaterialPSORequestIDs)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341046)

Комментарий исходника

```
Boost priority to highest when the PSOs are required for drawing.
```

<a id="sym-1380121"></a>

## ClearMaterialPSORequests

Source/Runtime/Engine/Public/PSOPrecacheMaterial.h, строка 150 · prototype

```
void ClearMaterialPSORequests()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341049)

Комментарий исходника

```
Invalidate & clear all the current material PSO requests
```

<a id="sym-1380122"></a>

## KeepPrecachedPSOsInMemoryForActiveMaterials

Source/Runtime/Engine/Public/PSOPrecacheMaterial.h, строка 155 · prototype

```
bool KeepPrecachedPSOsInMemoryForActiveMaterials()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341050)

Комментарий исходника

```
Check if all precached PSOs for active materials need to be kept in memory
```

<a id="sym-1380123"></a>

## GetMaterialPSOPrecacheParams

Source/Runtime/Engine/Public/PSOPrecacheMaterial.h, строка 160 · prototype

```
FMaterialPSOPrecacheParams GetMaterialPSOPrecacheParams(FMaterialPSOPrecacheRequestID RequestID)
```

Комментарий исходника

```
Get original FMaterialPSOPrecacheParams from precache request
```

<a id="sym-1380124"></a>

## GetMaterialPSOPrecacheData

Source/Runtime/Engine/Public/PSOPrecacheMaterial.h, строка 165 · prototype

```
FPSOPrecacheDataArray GetMaterialPSOPrecacheData(FMaterialPSOPrecacheRequestID RequestID)
```

Комментарий исходника

```
Get original FPSOPrecacheDataArray from precache request
```

<a id="sym-1380125"></a>

## DumpPSOPrecacheMaterialStats

Source/Runtime/Engine/Public/PSOPrecacheMaterial.h, строка 170 · prototype

```
void DumpPSOPrecacheMaterialStats()
```

Комментарий исходника

```
Dump material PSO precache data to CSV file
```

<a id="sym-1380126"></a>

## GetPSOPrecacheMaterialCompileTime

Source/Runtime/Engine/Public/PSOPrecacheMaterial.h, строка 175 · prototype

```
uint64 GetPSOPrecacheMaterialCompileTime(const TCHAR * InPassName,const TCHAR * InVertexFactoryName)
```

Комментарий исходника

```
Get the total compile time for all material based PSOs for given pass and/or vertex factory name (if nullptr then collected for all passes and/or vertex factory types)
```

<a id="sym-1380127"></a>

## FPSOPrecacheSettings::FPSOPrecacheSettings

Source/Runtime/Engine/Public/PSOPrecacheSettings.h, строка 25 · function

```
FPSOPrecacheSettings::FPSOPrecacheSettings()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1380128"></a>

## UPSOPrecacheSettingsManager::GetSettings

Source/Runtime/Engine/Public/PSOPrecacheSettings.h, строка 152 · prototype

```
const FPSOPrecacheSettings & UPSOPrecacheSettingsManager::GetSettings()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341061)

<a id="sym-1380129"></a>

## UPSOPrecacheSettingsManager::SetupFallbackMaterial

Source/Runtime/Engine/Public/PSOPrecacheSettings.h, строка 154 · prototype

```
void UPSOPrecacheSettingsManager::SetupFallbackMaterial()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341063)

<a id="sym-1380130"></a>

## UPSOPrecacheSettingsManager::GetFallbackMaterial

Source/Runtime/Engine/Public/PSOPrecacheSettings.h, строка 155 · prototype

```
UMaterial * UPSOPrecacheSettingsManager::GetFallbackMaterial()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341064)

<a id="sym-1380131"></a>

## ConditionalBreakOnPSOPrecacheMaterial

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 27 · prototype

```
void ConditionalBreakOnPSOPrecacheMaterial(const FMaterial & Material,int32 PSOCollectorIndex)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341066)

Комментарий исходника

```
Conditional break when PSO precaching a specific material - used for debugging PSO misses
```

<a id="sym-1380132"></a>

## ConditionalBreakOnPSOPrecacheShader

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 32 · prototype

```
void ConditionalBreakOnPSOPrecacheShader(const FGraphicsPipelineStateInitializer & GraphicsPSOInitializer)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341067)

Комментарий исходника

```
Conditional break when PSO precaching a specific shader - used for debugging PSO misses
```

<a id="sym-1380133"></a>

## ConditionalBreakOnPSOPrecacheShader

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 33 · prototype

```
void ConditionalBreakOnPSOPrecacheShader(const FComputePipelineStateInitializer & ComputeInitializer)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341069)

<a id="sym-1380134"></a>

## ConditionalBreakOnPSOPrecacheShader

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 36 · function

```
void ConditionalBreakOnPSOPrecacheShader(FRHIComputeShader * ComputeShader)
```

AST · строки 36–40

```
38 Объявляет — FComputePipelineStateInitializer Initializer(ComputeShader);
39 Вызывает ConditionalBreakOnPSOPrecacheShader(Initializer)
```

<a id="sym-1380135"></a>

## LogPSOMissInfo

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 55 · prototype

```
void LogPSOMissInfo(const FGraphicsPipelineStateInitializer & GraphicsPSOInitializer,EPSOPrecacheMissType MissType,EPSOPrecacheResult PrecacheResult,const FMaterial * Material,const FVertexFactoryType * VFType,const FPrimitiveSceneProxy * PrimitiveSceneProxy,EPSOPrecacheType PSOPrecacheType,int32 PSOCollectorIndex,uint64 ShadersOnlyPSOInitializerHash)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341123)

Комментарий исходника

```
Log PSO miss information to give optional detailed information on what's causing the miss compared to what's already precached
```

<a id="sym-1380136"></a>

## LogPSOMissInfo

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 69 · prototype

```
void LogPSOMissInfo(const FRHIComputeShader & ComputeShader,EPSOPrecacheResult PrecacheResult,const FMaterial * Material,EPSOPrecacheType PSOPrecacheType,int32 PSOCollectorIndex)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341124)

Комментарий исходника

```
Log PSO miss information to logg with optional detailed information on what's causing the miss compared to what's already precached
```

<a id="sym-1380137"></a>

## PSOCollectorStats::GetPrecachingValidationMode

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 88 · prototype

```
EPSOPrecacheValidationMode PSOCollectorStats::GetPrecachingValidationMode()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341072)

<a id="sym-1380138"></a>

## PSOCollectorStats::IsPrecachingValidationEnabled

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 89 · prototype

```
bool PSOCollectorStats::IsPrecachingValidationEnabled()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341073)

<a id="sym-1380139"></a>

## PSOCollectorStats::IsFullPrecachingValidationEnabled

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 90 · prototype

```
bool PSOCollectorStats::IsFullPrecachingValidationEnabled()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341074)

<a id="sym-1380140"></a>

## PSOCollectorStats::GetPSOPrecacheStateHash

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 95 · function

```
uint64 PSOCollectorStats::GetPSOPrecacheStateHash(const FGraphicsPipelineStateInitializer & GraphicsPSOInitializer)
```

AST · строки 95–99

```
97 Вызывает check(GraphicsPSOInitializer.StatePrecachePSOHash != 0)
98 Возвращает GraphicsPSOInitializer.StatePrecachePSOHash
```

<a id="sym-1380141"></a>

## PSOCollectorStats::GetPSOPrecacheHash

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 105 · prototype

```
uint64 PSOCollectorStats::GetPSOPrecacheHash(const FGraphicsPipelineStateInitializer & GraphicsPSOInitializer)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341095)

Комментарий исходника

```
Compute the hash of a graphics PSO initializer to be used by PSO precaching validation.
```

<a id="sym-1380142"></a>

## PSOCollectorStats::GetPSOPrecacheHash

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 110 · prototype

```
uint64 PSOCollectorStats::GetPSOPrecacheHash(const FComputePipelineStateInitializer & ComputeInitializer)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341096)

Комментарий исходника

```
Compute the hash of a compute shader to be used by PSO precaching validation.
```

<a id="sym-1380143"></a>

## PSOCollectorStats::GetPSOPrecacheHash

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 113 · function

```
uint64 PSOCollectorStats::GetPSOPrecacheHash(FRHIComputeShader & ComputeShader)
```

AST · строки 113–117

```
115 Объявляет — FComputePipelineStateInitializer ComputeInitializer(&ComputeShader);
116 Возвращает GetPSOPrecacheHash(ComputeInitializer)
```

<a id="sym-1380144"></a>

## PSOCollectorStats::GetShadersOnlyInitializer

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 122 · prototype

```
FGraphicsPipelineStateInitializer PSOCollectorStats::GetShadersOnlyInitializer(const FGraphicsPipelineStateInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341097)

Комментарий исходника

```
Create a shaders-only initializer where all state except for shaders is removed from the given initializer.
```

<a id="sym-1380145"></a>

## PSOCollectorStats::CheckFullPipelineStateInCache

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 127 · prototype

```
void PSOCollectorStats::CheckFullPipelineStateInCache(const FGraphicsPipelineStateInitializer & Initializer,EPSOPrecacheResult PSOPrecacheResult,const FMaterialRenderProxy * MaterialRenderProxy,const FVertexFactoryType * VFType,const FPrimitiveSceneProxy * PrimitiveSceneProxy,int32 PSOCollectorIndex)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341098)

Комментарий исходника

```
Check if the full PSO is precached and if not output information on what state is missing
```

<a id="sym-1380146"></a>

## PSOCollectorStats::CheckFullPipelineStateInCache

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 138 · prototype

```
void PSOCollectorStats::CheckFullPipelineStateInCache(const FGraphicsPipelineStateInitializer & Initializer,EPSOPrecacheResult PSOPrecacheResult,const FMaterial * Material,const FVertexFactoryType * VFType,const FPrimitiveSceneProxy * PrimitiveSceneProxy,int32 PSOCollectorIndex)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341099)

Комментарий исходника

```
Check if the full PSO is precached and if not output information on what state is missing
```

<a id="sym-1380147"></a>

## PSOCollectorStats::CheckComputePipelineStateInCache

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 149 · prototype

```
void PSOCollectorStats::CheckComputePipelineStateInCache(const FComputePipelineStateInitializer & ComputeInitializer,EPSOPrecacheResult PSOPrecacheResult,const FMaterialRenderProxy * Material,int32 PSOCollectorIndex)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341100)

Комментарий исходника

```
Check if the compute PSO is precached and if not output information on what state is missing
```

<a id="sym-1380148"></a>

## PSOCollectorStats::CheckGlobalComputePipelineStateInCache

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 158 · prototype

```
void PSOCollectorStats::CheckGlobalComputePipelineStateInCache(const FComputePipelineStateInitializer & ComputeInitializer)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341101)

Комментарий исходника

```
Check if the global compute PSO is precached and if not output information on what state is missing
```

<a id="sym-1380149"></a>

## PSOCollectorStats::CheckComputePipelineStateInCache

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 161 · function

```
void PSOCollectorStats::CheckComputePipelineStateInCache(FRHIComputeShader & ComputeShader,EPSOPrecacheResult PSOPrecacheResult,const FMaterialRenderProxy * Material,int32 PSOCollectorIndex)
```

AST · строки 161–169

```
167 Объявляет — FComputePipelineStateInitializer ComputeInitializer(&ComputeShader);
168 Вызывает CheckComputePipelineStateInCache(ComputeInitializer, PSOPrecacheResult, Material, PSOCollectorIndex)
```

<a id="sym-1380150"></a>

## PSOCollectorStats::CheckGlobalGraphicsPipelineStateInCache

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 174 · prototype

```
void PSOCollectorStats::CheckGlobalGraphicsPipelineStateInCache(const FGraphicsPipelineStateInitializer & Initializer,int32 GlobalPSOCollectorIndex)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341102)

Комментарий исходника

```
Check if the global graphics PSO is precached and if not output information on what state is missing
```

<a id="sym-1380151"></a>

## PSOCollectorStats::UpdateCSVStats

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 180 · prototype

```
void PSOCollectorStats::UpdateCSVStats(EPSOPrecacheResult PSOPrecacheResult)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341103)

Комментарий исходника

```
Update the CSV stats
```

<a id="sym-1380152"></a>

## PSOCollectorStats::UpdateGlobalStats

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 185 · prototype

```
void PSOCollectorStats::UpdateGlobalStats(EPSOPrecacheType PSOPrecacheType,const FPSOPrecacheData & PrecacheData)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341104)

Комментарий исходника

```
Update the global tracking stats
```

<a id="sym-1380153"></a>

## PSOCollectorStats::FPrecacheUsageData::FPrecacheUsageData

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 206 · function

```
PSOCollectorStats::FPrecacheUsageData::FPrecacheUsageData(FName StatFName=FName ())
```

AST · строки 206–210

```
207 Инициализирует — : StatFName(StatFName)
209 Вызывает Empty()
```

<a id="sym-1380154"></a>

## PSOCollectorStats::FPrecacheUsageData::GetTotalCount

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 212 · function

```
uint64 PSOCollectorStats::FPrecacheUsageData::GetTotalCount() const
```

Возвращает результат FPlatformAtomics::AtomicRead с аргументами &Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–215

```
214 Возвращает FPlatformAtomics::AtomicRead(&Count)
```

<a id="sym-1380155"></a>

## PSOCollectorStats::FPrecacheUsageData::GetTotalMeshPassCount

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 216 · prototype

```
uint64 PSOCollectorStats::FPrecacheUsageData::GetTotalMeshPassCount()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341077)

<a id="sym-1380156"></a>

## PSOCollectorStats::FPrecacheUsageData::GetTotalGlobalCount

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 217 · prototype

```
uint64 PSOCollectorStats::FPrecacheUsageData::GetTotalGlobalCount()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341078)

<a id="sym-1380157"></a>

## PSOCollectorStats::FPrecacheUsageData::Empty

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 219 · prototype

```
void PSOCollectorStats::FPrecacheUsageData::Empty()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341075)

<a id="sym-1380158"></a>

## PSOCollectorStats::FPrecacheUsageData::UpdateStats

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 221 · prototype

```
void PSOCollectorStats::FPrecacheUsageData::UpdateStats(EPSOPrecacheType PrecacheType,int32 PSOCollectorIndex,const FVertexFactoryType * VFType)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341076)

<a id="sym-1380159"></a>

## PSOCollectorStats::FPrecacheUsageData::ShouldRecordFullStats

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 223 · function

```
bool PSOCollectorStats::FPrecacheUsageData::ShouldRecordFullStats(EPSOPrecacheType PrecacheType,int32 PSOCollectorIndex,const FVertexFactoryType * VFType) const
```

AST · строки 223–233

```
225 Если (PrecacheType == EPSOPrecacheType::MeshPass)
227   Возвращает IsFullPrecachingValidationEnabled() && ((PSOCollectorIndex != INDEX_NONE && PSOCollectorIndex < FPSOCollectorCreateManager::MaxPSOCollectorCount) || VFType != nullptr)
229 Иначе
231   Возвращает IsFullPrecachingValidationEnabled() && PSOCollectorIndex != INDEX_NONE && PSOCollectorIndex < FGlobalPSOCollectorManager::MaxPSOCollectorCount
```

<a id="sym-1380160"></a>

## PSOCollectorStats::FPrecacheStats::FPrecacheStats

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 255 · function

```
PSOCollectorStats::FPrecacheStats::FPrecacheStats(FName UntrackedStatFName=FName (),FName MissStatFName=FName (),FName HitStatFName=FName (),FName UsedStatFName=FName (),FName TooLateStatFName=FName ())
```

AST · строки 255–262

```
256 Инициализирует — : UsageData(UsedStatFName) , HitData(HitStatFName) , MissData(MissStatFName) , TooLateData(TooLateStatFName) , UntrackedData(UntrackedStatFName)
261 Пустое тело функции.
```

<a id="sym-1380161"></a>

## PSOCollectorStats::FPrecacheStats::Empty

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 264 · function

```
void PSOCollectorStats::FPrecacheStats::Empty()
```

AST · строки 264–272

```
266 Вызывает PrecacheData.Empty()
267 Вызывает UsageData.Empty()
268 Вызывает HitData.Empty()
269 Вызывает MissData.Empty()
270 Вызывает TooLateData.Empty()
271 Вызывает UntrackedData.Empty()
```

<a id="sym-1380162"></a>

## PSOCollectorStats::FPrecacheStatsCollector::FPrecacheStatsCollector

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 285 · function

```
PSOCollectorStats::FPrecacheStatsCollector::FPrecacheStatsCollector(FName UntrackedStatFName=FName (),FName MissStatFName=FName (),FName HitStatFName=FName (),FName UsedStatFName=FName (),FName TooLateStatFName=FName ())
```

AST · строки 285–288

```
286 Инициализирует — : Stats(UntrackedStatFName, MissStatFName, HitStatFName, UsedStatFName, TooLateStatFName)
287 Пустое тело функции.
```

<a id="sym-1380163"></a>

## PSOCollectorStats::FPrecacheStatsCollector::ResetStats

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 290 · function

```
void PSOCollectorStats::FPrecacheStatsCollector::ResetStats()
```

Передаёт управление Stats.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 290–293

```
292 Вызывает Stats.Empty()
```

<a id="sym-1380164"></a>

## PSOCollectorStats::FPrecacheStatsCollector::GetStats

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 295 · function

```
FPrecacheStats & PSOCollectorStats::FPrecacheStatsCollector::GetStats()
```

Границы Ctags · строки 295–295

```
295 Возвращает Stats
```

<a id="sym-1380165"></a>

## PSOCollectorStats::FPrecacheStatsCollector::GetStats

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 296 · function

```
const FPrecacheStats & PSOCollectorStats::FPrecacheStatsCollector::GetStats() const
```

Границы Ctags · строки 296–296

```
296 Возвращает Stats
```

<a id="sym-1380166"></a>

## PSOCollectorStats::FPrecacheStatsCollector::AddStateToCache

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 299 · function

```
bool PSOCollectorStats::FPrecacheStatsCollector::AddStateToCache(EPSOPrecacheType PrecacheType,const TPrecacheState & PrecacheState,uint64 HashFn (const TPrecacheState &),const FMaterial * Material,int32 PSOCollectorIndex,const FVertexFactoryType * VertexFactoryType)
```

AST · строки 299–333

```
301 Если (!IsPrecachingValidationEnabled())
303   Возвращает false
306 Объявляет — uint64 PrecacheStateHash = HashFn(PrecacheState);
309 Объявляет — bool bUpdateStats = false;
311 Объявляет — FScopeLock Lock(&StateMapLock);
313 Объявляет — FShaderStateUsage* Value = HashedStateMap.FindOrAdd(PrecacheStateHash, FShaderStateUsage());
314 Если (!Value->bPrecached)
316   Записывает в Value->bPrecached значение true
317   Записывает в bUpdateStats значение true
319   Ветка препроцессора — #if PSO_PRECACHING_TRACKING
320     Записывает в Value->MaterialName значение Material ? Material->GetAssetName() : FString("Unknown")
321     Записывает в Value->PSOCollectorIndex значение PSOCollectorIndex
322     Записывает в Value->VertexFactoryType значение VertexFactoryType
327 Если (bUpdateStats)
329   Вызывает Stats.PrecacheData.UpdateStats(PrecacheType, PSOCollectorIndex, VertexFactoryType)
332 Возвращает bUpdateStats
```

<a id="sym-1380167"></a>

## PSOCollectorStats::FPrecacheStatsCollector::CheckStateInCache

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 336 · function

```
bool PSOCollectorStats::FPrecacheStatsCollector::CheckStateInCache(EPSOPrecacheType PrecacheType,const TPrecacheState & PrecacheState,uint64 HashFn (const TPrecacheState &),int32 PSOCollectorIndex,const FVertexFactoryType * VertexFactoryType,EPSOPrecacheResult & InOutPrecacheResult)
```

AST · строки 336–346

```
338 Если (!IsPrecachingValidationEnabled())
340   Записывает в InOutPrecacheResult значение EPSOPrecacheResult::Unknown
341   Возвращает false
344 Объявляет — uint64 PrecacheStateHash = HashFn(PrecacheState);
345 Возвращает CheckStateInCacheByHash(PrecacheType, PrecacheStateHash, PSOCollectorIndex, VertexFactoryType, InOutPrecacheResult)
```

<a id="sym-1380168"></a>

## PSOCollectorStats::FPrecacheStatsCollector::CheckStateInCacheByHash

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 348 · function

```
bool PSOCollectorStats::FPrecacheStatsCollector::CheckStateInCacheByHash(EPSOPrecacheType PrecacheType,const uint64 PrecacheStateHash,int32 PSOCollectorIndex,const FVertexFactoryType * VertexFactoryType,EPSOPrecacheResult & InOutPrecacheResult)
```

AST · строки 348–358

```
350 Если (!IsPrecachingValidationEnabled())
352   Записывает в InOutPrecacheResult значение EPSOPrecacheResult::Unknown
353   Возвращает false
356 Объявляет — bool bTracked = IsStateTracked(PrecacheType, PSOCollectorIndex, VertexFactoryType);
357 Возвращает UpdatePrecacheStats(PrecacheType, PrecacheStateHash, PSOCollectorIndex, VertexFactoryType, bTracked, InOutPrecacheResult)
```

<a id="sym-1380169"></a>

## PSOCollectorStats::FPrecacheStatsCollector::IsPrecached

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 360 · prototype

```
bool PSOCollectorStats::FPrecacheStatsCollector::IsPrecached(uint64 PrecacheStateHash)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341081)

<a id="sym-1380170"></a>

## PSOCollectorStats::FPrecacheStatsCollector::IsUsed

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 361 · prototype

```
bool PSOCollectorStats::FPrecacheStatsCollector::IsUsed(uint64 PrecacheStateHash)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341082)

<a id="sym-1380171"></a>

## PSOCollectorStats::FPrecacheStatsCollector::GetPrecacheData

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 363 · prototype

```
bool PSOCollectorStats::FPrecacheStatsCollector::GetPrecacheData(uint64 PrecacheStateHash,FString & OutMaterialName,int32 & OutPSOCollectorIndex,const FVertexFactoryType * & OutVertexFactoryType)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341083)

<a id="sym-1380172"></a>

## PSOCollectorStats::FPrecacheStatsCollector::IsStateTracked

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 366 · prototype

```
bool PSOCollectorStats::FPrecacheStatsCollector::IsStateTracked(EPSOPrecacheType PrecacheType,int32 PSOCollectorIndex,const FVertexFactoryType * VertexFactoryType)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341079)

<a id="sym-1380173"></a>

## PSOCollectorStats::FPrecacheStatsCollector::UpdatePrecacheStats

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 370 · prototype

```
bool PSOCollectorStats::FPrecacheStatsCollector::UpdatePrecacheStats(EPSOPrecacheType PrecacheType,uint64 PrecacheHash,int32 PSOCollectorIndex,const FVertexFactoryType * VertexFactoryType,bool bTracked,EPSOPrecacheResult & InOutPrecacheResult)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341080)

<a id="sym-1380174"></a>

## PSOCollectorStats::GetShadersOnlyPSOPrecacheStatsCollector

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 378 · prototype

```
FPrecacheStatsCollector & PSOCollectorStats::GetShadersOnlyPSOPrecacheStatsCollector()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341087)

<a id="sym-1380175"></a>

## PSOCollectorStats::GetMinimalPSOPrecacheStatsCollector

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 379 · prototype

```
FPrecacheStatsCollector & PSOCollectorStats::GetMinimalPSOPrecacheStatsCollector()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341088)

<a id="sym-1380176"></a>

## PSOCollectorStats::GetFullPSOPrecacheStatsCollector

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 380 · prototype

```
FPrecacheStatsCollector & PSOCollectorStats::GetFullPSOPrecacheStatsCollector()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341089)

<a id="sym-1380177"></a>

## PSOCollectorStats::DumpPSOPrecacheValidationStats

Source/Runtime/Engine/Public/PSOPrecacheValidation.h, строка 382 · prototype

```
void PSOCollectorStats::DumpPSOPrecacheValidationStats()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341130)

<a id="sym-1380178"></a>

## IPackedLevelActorBuilder::IPackedLevelActorBuilder

Source/Runtime/Engine/Public/PackedLevelActor/IPackedLevelActorBuilder.h, строка 20 · function

```
IPackedLevelActorBuilder::IPackedLevelActorBuilder(FPackedLevelActorBuilder & InOwner)
```

AST · строки 20–20

```
20 Инициализирует — : Owner(InOwner)
20 Пустое тело функции.
```

<a id="sym-1380179"></a>

## IPackedLevelActorBuilder::~IPackedLevelActorBuilder

Source/Runtime/Engine/Public/PackedLevelActor/IPackedLevelActorBuilder.h, строка 21 · prototype

```
IPackedLevelActorBuilder::~IPackedLevelActorBuilder()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1380180"></a>

## IPackedLevelActorBuilder::GetID

Source/Runtime/Engine/Public/PackedLevelActor/IPackedLevelActorBuilder.h, строка 22 · prototype

```
FPackedLevelActorBuilderID IPackedLevelActorBuilder::GetID() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380181"></a>

## IPackedLevelActorBuilder::GetPackClusters

Source/Runtime/Engine/Public/PackedLevelActor/IPackedLevelActorBuilder.h, строка 23 · prototype

```
void IPackedLevelActorBuilder::GetPackClusters(FPackedLevelActorBuilderContext & InContext,AActor * InActor) const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380182"></a>

## IPackedLevelActorBuilder::PackActors

Source/Runtime/Engine/Public/PackedLevelActor/IPackedLevelActorBuilder.h, строка 24 · prototype

```
uint32 IPackedLevelActorBuilder::PackActors(FPackedLevelActorBuilderContext & InBuilder,const FPackedLevelActorBuilderClusterID & InClusterID,const TArray<UActorComponent * > & InComponents) const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380183"></a>

## APackedLevelActor::APackedLevelActor

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActor.h, строка 30 · prototype

```
APackedLevelActor::APackedLevelActor()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341280)

<a id="sym-1380184"></a>

## APackedLevelActor::IsLoadingEnabled

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActor.h, строка 32 · prototype

```
bool APackedLevelActor::IsLoadingEnabled() const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341282)

<a id="sym-1380185"></a>

## APackedLevelActor::Serialize

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActor.h, строка 34 · prototype

```
void APackedLevelActor::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341281)

<a id="sym-1380186"></a>

## APackedLevelActor::GetDetailsFilterTypes

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActor.h, строка 36 · prototype

```
EWorldPartitionActorFilterType APackedLevelActor::GetDetailsFilterTypes() const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341285)

<a id="sym-1380187"></a>

## APackedLevelActor::GetLoadingFilterTypes

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActor.h, строка 37 · prototype

```
EWorldPartitionActorFilterType APackedLevelActor::GetLoadingFilterTypes() const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341286)

<a id="sym-1380188"></a>

## APackedLevelActor::OnFilterChanged

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActor.h, строка 38 · prototype

```
void APackedLevelActor::OnFilterChanged()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341290)

<a id="sym-1380189"></a>

## APackedLevelActor::SetShouldLoadForPacking

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActor.h, строка 39 · function

```
void APackedLevelActor::SetShouldLoadForPacking(bool bInLoadForPacking)
```

Выполняет присваивание bLoadForPacking из bInLoadForPacking. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–39

```
39 Записывает в bLoadForPacking значение bInLoadForPacking
```

<a id="sym-1380190"></a>

## APackedLevelActor::ShouldLoadForPacking

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActor.h, строка 40 · prototype

```
bool APackedLevelActor::ShouldLoadForPacking() const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341291)

<a id="sym-1380191"></a>

## APackedLevelActor::SupportsPartialEditorLoading

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActor.h, строка 42 · function

```
bool APackedLevelActor::SupportsPartialEditorLoading() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–42

```
42 Возвращает false
```

<a id="sym-1380192"></a>

## APackedLevelActor::SupportsPropertyOverrides

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActor.h, строка 43 · function

```
bool APackedLevelActor::SupportsPropertyOverrides() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–43

```
43 Возвращает false
```

<a id="sym-1380193"></a>

## APackedLevelActor::CreateClassActorDesc

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActor.h, строка 45 · prototype

```
TUniquePtr<class FWorldPartitionActorDesc> APackedLevelActor::CreateClassActorDesc() const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341293)

<a id="sym-1380194"></a>

## APackedLevelActor::CreateOrUpdateBlueprint

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActor.h, строка 48 · function

```
bool APackedLevelActor::CreateOrUpdateBlueprint(ALevelInstance * InLevelInstance,TSoftObjectPtr<UBlueprint> InBlueprintAsset,bool bCheckoutAndSave=true,bool bPromptForSave=true)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 48–48

```
48 Возвращает false
```

<a id="sym-1380195"></a>

## APackedLevelActor::CreateOrUpdateBlueprint

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActor.h, строка 50 · function

```
bool APackedLevelActor::CreateOrUpdateBlueprint(TSoftObjectPtr<UWorld> InWorldAsset,TSoftObjectPtr<UBlueprint> InBlueprintAsset,bool bCheckoutAndSave=true,bool bPromptForSave=true)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 50–50

```
50 Возвращает false
```

<a id="sym-1380196"></a>

## APackedLevelActor::UpdateBlueprint

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActor.h, строка 52 · function

```
void APackedLevelActor::UpdateBlueprint(UBlueprint * InBlueprint,bool bCheckoutAndSave=true)
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1380197"></a>

## APackedLevelActor::GetPackedComponentTag

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActor.h, строка 54 · prototype

```
FName APackedLevelActor::GetPackedComponentTag()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341294)

<a id="sym-1380198"></a>

## APackedLevelActor::PostLoad

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActor.h, строка 56 · prototype

```
void APackedLevelActor::PostLoad()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341283)

<a id="sym-1380199"></a>

## APackedLevelActor::UpdateLevelInstanceFromWorldAsset

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActor.h, строка 57 · prototype

```
void APackedLevelActor::UpdateLevelInstanceFromWorldAsset()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341295)

<a id="sym-1380200"></a>

## APackedLevelActor::OnCommit

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActor.h, строка 58 · prototype

```
void APackedLevelActor::OnCommit(bool bChanged)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341299)

<a id="sym-1380201"></a>

## APackedLevelActor::OnCommitChild

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActor.h, строка 59 · prototype

```
void APackedLevelActor::OnCommitChild(bool bChanged)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341297)

<a id="sym-1380202"></a>

## APackedLevelActor::OnEdit

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActor.h, строка 60 · prototype

```
void APackedLevelActor::OnEdit()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341298)

<a id="sym-1380203"></a>

## APackedLevelActor::OnEditChild

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActor.h, строка 61 · prototype

```
void APackedLevelActor::OnEditChild()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341296)

<a id="sym-1380204"></a>

## APackedLevelActor::CanEditChange

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActor.h, строка 63 · prototype

```
bool APackedLevelActor::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341301)

<a id="sym-1380205"></a>

## APackedLevelActor::SetPackedVersion

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActor.h, строка 65 · function

```
void APackedLevelActor::SetPackedVersion(const FGuid & InVersion)
```

Выполняет присваивание PackedVersion из InVersion. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–65

```
65 Записывает в PackedVersion значение InVersion
```

<a id="sym-1380206"></a>

## APackedLevelActor::GetPackedHash

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActor.h, строка 67 · function

```
uint32 APackedLevelActor::GetPackedHash() const
```

AST · строки 67–67

```
67 Возвращает PackedHash
```

<a id="sym-1380207"></a>

## APackedLevelActor::SetPackedHash

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActor.h, строка 68 · function

```
void APackedLevelActor::SetPackedHash(uint32 InHash)
```

Выполняет присваивание PackedHash из InHash. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 68–68

```
68 Записывает в PackedHash значение InHash
```

<a id="sym-1380208"></a>

## APackedLevelActor::IsHiddenEd

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActor.h, строка 70 · prototype

```
bool APackedLevelActor::IsHiddenEd() const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341300)

<a id="sym-1380209"></a>

## APackedLevelActor::DestroyPackedComponents

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActor.h, строка 72 · prototype

```
void APackedLevelActor::DestroyPackedComponents()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341303)

<a id="sym-1380210"></a>

## APackedLevelActor::GetPackedComponents

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActor.h, строка 73 · prototype

```
void APackedLevelActor::GetPackedComponents(TArray<UActorComponent * > & OutPackedComponents) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341302)

<a id="sym-1380211"></a>

## APackedLevelActor::GetDefaultRuntimeBehavior

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActor.h, строка 75 · function

```
ELevelInstanceRuntimeBehavior APackedLevelActor::GetDefaultRuntimeBehavior() const
```

AST · строки 75–75

```
75 Возвращает ELevelInstanceRuntimeBehavior::None
```

<a id="sym-1380212"></a>

## APackedLevelActor::RerunConstructionScripts

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActor.h, строка 77 · prototype

```
void APackedLevelActor::RerunConstructionScripts()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341284)

<a id="sym-1380213"></a>

## APackedLevelActor::IsRootBlueprint

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActor.h, строка 79 · prototype

```
bool APackedLevelActor::IsRootBlueprint(UClass * InClass)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341288)

<a id="sym-1380214"></a>

## APackedLevelActor::IsRootBlueprintTemplate

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActor.h, строка 80 · prototype

```
bool APackedLevelActor::IsRootBlueprintTemplate() const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341287)

<a id="sym-1380215"></a>

## APackedLevelActor::GetRootBlueprint

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActor.h, строка 81 · prototype

```
UBlueprint * APackedLevelActor::GetRootBlueprint() const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341289)

<a id="sym-1380216"></a>

## APackedLevelActor::AddPackedComponent

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActor.h, строка 84 · function

```
T * APackedLevelActor::AddPackedComponent(TSubclassOf<T> ComponentClass)
```

AST · строки 84–92

```
86 Вызывает Modify()
87 Объявляет — FName NewComponentName = *FComponentEditorUtils::GenerateValidVariableName(ComponentClass, this);
88 Объявляет — T* NewComponent = NewObject<T>(this, ComponentClass, NewComponentName, RF_Transactional);
89 Вызывает AddInstanceComponent(NewComponent)
90 Вызывает NewComponent->ComponentTags.Add(GetPackedComponentTag())
91 Возвращает NewComponent
```

<a id="sym-1380217"></a>

## APackedLevelActor::ShouldCookWorldAsset

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActor.h, строка 105 · function

```
bool APackedLevelActor::ShouldCookWorldAsset() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 105–105

```
105 Возвращает false
```

<a id="sym-1380218"></a>

## DEFINE_ACTORDESC_TYPE

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActor.h, строка 113 · prototype

```
DEFINE_ACTORDESC_TYPE(APackedLevelActor,FPackedLevelActorDesc)
```

[Одноимённые определения макроса](macros.md#macro-388)

<a id="sym-1380219"></a>

## FPackedLevelActorBuilder::FPackedLevelActorBuilder

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorBuilder.h, строка 30 · prototype

```
FPackedLevelActorBuilder::FPackedLevelActorBuilder()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341306)

<a id="sym-1380220"></a>

## FPackedLevelActorBuilder::CreateDefaultBuilder

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorBuilder.h, строка 32 · prototype

```
TSharedPtr<FPackedLevelActorBuilder> FPackedLevelActorBuilder::CreateDefaultBuilder()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341310)

<a id="sym-1380221"></a>

## FPackedLevelActorBuilder::PackActor

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorBuilder.h, строка 35 · prototype

```
bool FPackedLevelActorBuilder::PackActor(APackedLevelActor * InPackedLevelActor,ILevelInstanceInterface * InLevelInstanceToPack)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341313)

Комментарий исходника

```
Packs InPackedLevelActor using InLevelInstanceToPack as its source level actor
```

<a id="sym-1380222"></a>

## FPackedLevelActorBuilder::PackActor

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorBuilder.h, строка 37 · prototype

```
bool FPackedLevelActorBuilder::PackActor(APackedLevelActor * InPackedLevelActor)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341312)

Комментарий исходника

```
Packs InPackedLevelActor using itself as the source level actor
```

<a id="sym-1380223"></a>

## FPackedLevelActorBuilder::PackActor

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorBuilder.h, строка 39 · prototype

```
bool FPackedLevelActorBuilder::PackActor(APackedLevelActor * InPackedLevelActor,TSoftObjectPtr<UWorld> InWorldAsset)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341318)

Комментарий исходника

```
Packs InPackedLevelActor using InWorldAsset as the source level
```

<a id="sym-1380224"></a>

## FPackedLevelActorBuilder::CreateOrUpdateBlueprint

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorBuilder.h, строка 42 · prototype

```
bool FPackedLevelActorBuilder::CreateOrUpdateBlueprint(ILevelInstanceInterface * InLevelInstance,TSoftObjectPtr<UBlueprint> InBlueprintAsset,bool bCheckoutAndSave=true,bool bPromptForSave=true)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341321)

Комментарий исходника

```
Creates/Updates a APackedLevelActor Blueprint from InLevelInstance (will overwrite existing asset or show a dialog if InBlueprintAsset is null)
```

<a id="sym-1380225"></a>

## FPackedLevelActorBuilder::CreateOrUpdateBlueprint

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorBuilder.h, строка 44 · prototype

```
bool FPackedLevelActorBuilder::CreateOrUpdateBlueprint(TSoftObjectPtr<UWorld> InWorldAsset,TSoftObjectPtr<UBlueprint> InBlueprintAsset,bool bCheckoutAndSave=true,bool bPromptForSave=true)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341320)

Комментарий исходника

```
Creates/Updates a APackedLeveInstance Blueprint from InWorldAsset (will overwrite existing asset or show a dialog if InBlueprintAsset is null)
```

<a id="sym-1380226"></a>

## FPackedLevelActorBuilder::UpdateBlueprint

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorBuilder.h, строка 46 · prototype

```
void FPackedLevelActorBuilder::UpdateBlueprint(UBlueprint * Blueprint,bool bCheckoutAndSave=true)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341319)

Комментарий исходника

```
Update existing Blueprint
```

<a id="sym-1380227"></a>

## FPackedLevelActorBuilder::GetPackedBPPrefix

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorBuilder.h, строка 48 · prototype

```
const FString & FPackedLevelActorBuilder::GetPackedBPPrefix()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341307)

<a id="sym-1380228"></a>

## FPackedLevelActorBuilder::CreatePackedLevelActorBlueprintWithDialog

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorBuilder.h, строка 50 · prototype

```
UBlueprint * FPackedLevelActorBuilder::CreatePackedLevelActorBlueprintWithDialog(TSoftObjectPtr<UBlueprint> InBlueprintAsset,TSoftObjectPtr<UWorld> InWorldAsset,bool bInCompile)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341308)

Комментарий исходника

```
Creates a new APackedLevelActor Blueprint using InPackagePath/InAssetName as hint for path. Prompts the user to input the final asset name.
```

<a id="sym-1380229"></a>

## FPackedLevelActorBuilder::CreatePackedLevelActorBlueprint

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorBuilder.h, строка 52 · prototype

```
UBlueprint * FPackedLevelActorBuilder::CreatePackedLevelActorBlueprint(TSoftObjectPtr<UBlueprint> InBlueprintAsset,TSoftObjectPtr<UWorld> InWorldAsset,bool bInCompile)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341309)

Комментарий исходника

```
Creates a new APackedLevelActor Blueprint using InPackagePath/InAssetName
```

<a id="sym-1380230"></a>

## FPackedLevelActorBuilder::AddBuilder

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorBuilder.h, строка 55 · function

```
void FPackedLevelActorBuilder::AddBuilder()
```

AST · строки 55–59

```
57 Вызывает check(!Builders.Contains(T::BuilderID))
58 Вызывает Builders.Add(T::BuilderID, MakeUnique<T>(*this))
```

<a id="sym-1380231"></a>

## FPackedLevelActorBuilder::ClusterActor

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorBuilder.h, строка 61 · prototype

```
void FPackedLevelActorBuilder::ClusterActor(FPackedLevelActorBuilderContext & InContext,AActor * InActor)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341311)

<a id="sym-1380232"></a>

## FPackedLevelActorBuilder::PackActor

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorBuilder.h, строка 63 · prototype

```
bool FPackedLevelActorBuilder::PackActor(FPackedLevelActorBuilderContext & InContext)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341314)

<a id="sym-1380233"></a>

## FPackedLevelActorBuilder::CreateOrUpdateBlueprintFromPacked

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorBuilder.h, строка 66 · prototype

```
bool FPackedLevelActorBuilder::CreateOrUpdateBlueprintFromPacked(APackedLevelActor * InPackedActor,TSoftObjectPtr<UBlueprint> InBlueprintAsset,bool bCheckoutAndSave,bool bPromptForSave)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341323)

Комментарий исходника

```
Create/Updates a APackedLevelActor Blueprint from InPackedActor (will overwrite existing asset or show a dialog if InBlueprintAsset is null)
```

<a id="sym-1380234"></a>

## FPackedLevelActorBuilder::CreateOrUpdateBlueprintFromUnpacked

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorBuilder.h, строка 68 · prototype

```
bool FPackedLevelActorBuilder::CreateOrUpdateBlueprintFromUnpacked(ILevelInstanceInterface * InLevelInstance,TSoftObjectPtr<UBlueprint> InBlueprintAsset,bool bCheckoutAndSave,bool bPromptForSave)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341322)

Комментарий исходника

```
Creates/Updates a APackedLevelActor Blueprint from InLevelInstance (will overwrite existing asset or show a dialog if InBlueprintAsset is null)
```

<a id="sym-1380235"></a>

## FPackedLevelActorBuilder::CreateTransientLevelInstanceForPacking

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorBuilder.h, строка 70 · prototype

```
ALevelInstance * FPackedLevelActorBuilder::CreateTransientLevelInstanceForPacking(TSoftObjectPtr<UWorld> InWorldAsset,const FVector & InLocation,const FRotator & InRotator,const FWorldPartitionActorFilter & InFilter)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341317)

Комментарий исходника

```
Creates and loads a ALevelInstance so it can be used for packing
```

<a id="sym-1380236"></a>

## FPackedLevelActorBuilder::FPackedLevelActorBuilder

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorBuilder.h, строка 72 · prototype

```
FPackedLevelActorBuilder::FPackedLevelActorBuilder(const FPackedLevelActorBuilder &)
```

Явное объявление · строки 72–72

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1380237"></a>

## FPackedLevelActorBuilder::operator =

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorBuilder.h, строка 73 · prototype

```
FPackedLevelActorBuilder & FPackedLevelActorBuilder::operator =(const FPackedLevelActorBuilder &)
```

Явное объявление · строки 73–73

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1380238"></a>

## FPackedLevelActorBuilderContext::FPackedLevelActorBuilderContext

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorBuilder.h, строка 89 · function

```
FPackedLevelActorBuilderContext::FPackedLevelActorBuilderContext(APackedLevelActor * InPackedLevelActor,ILevelInstanceInterface * InLevelInstanceToPack,const TSet<UClass * > & InClassDiscards)
```

AST · строки 89–90

```
90 Инициализирует — : ClassDiscards(InClassDiscards), PackedLevelActor(InPackedLevelActor), LevelInstanceToPack(InLevelInstanceToPack), RelativePivotTransform(FTransform::Identity)
90 Пустое тело функции.
```

<a id="sym-1380239"></a>

## FPackedLevelActorBuilderContext::FindOrAddCluster

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorBuilder.h, строка 93 · prototype

```
void FPackedLevelActorBuilderContext::FindOrAddCluster(FPackedLevelActorBuilderClusterID && InClusterID,UActorComponent * InComponent=nullptr)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341304)

Комментарий исходника

```
Interface for IPackedLevelActorBuilder's to use
```

<a id="sym-1380240"></a>

## FPackedLevelActorBuilderContext::DiscardActor

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorBuilder.h, строка 94 · prototype

```
void FPackedLevelActorBuilderContext::DiscardActor(AActor * InActor)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341305)

<a id="sym-1380241"></a>

## FPackedLevelActorBuilderContext::Report

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorBuilder.h, строка 95 · prototype

```
void FPackedLevelActorBuilderContext::Report(FMessageLog & Log) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341316)

<a id="sym-1380242"></a>

## FPackedLevelActorBuilderContext::GetClusters

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorBuilder.h, строка 97 · function

```
const TMap<FPackedLevelActorBuilderClusterID,TArray<UActorComponent * >> & FPackedLevelActorBuilderContext::GetClusters() const
```

Границы Ctags · строки 97–97

```
97 Возвращает Clusters
```

<a id="sym-1380243"></a>

## FPackedLevelActorBuilderContext::SetRelativePivotTransform

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorBuilder.h, строка 99 · function

```
void FPackedLevelActorBuilderContext::SetRelativePivotTransform(const FTransform & InRelativePivotTransform)
```

Выполняет присваивание RelativePivotTransform из InRelativePivotTransform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 99–99

```
99 Записывает в RelativePivotTransform значение InRelativePivotTransform
```

<a id="sym-1380244"></a>

## FPackedLevelActorBuilderContext::GetRelativePivotTransform

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorBuilder.h, строка 100 · function

```
const FTransform FPackedLevelActorBuilderContext::GetRelativePivotTransform() const
```

AST · строки 100–100

```
100 Возвращает RelativePivotTransform
```

<a id="sym-1380245"></a>

## FPackedLevelActorBuilderContext::ShouldPackComponent

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorBuilder.h, строка 102 · prototype

```
bool FPackedLevelActorBuilderContext::ShouldPackComponent(UActorComponent * InActorComponent) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341315)

<a id="sym-1380246"></a>

## FPackedLevelActorBuilderContext::GetPackedLevelActor

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorBuilder.h, строка 104 · function

```
APackedLevelActor * FPackedLevelActorBuilderContext::GetPackedLevelActor() const
```

AST · строки 104–104

```
104 Возвращает PackedLevelActor
```

<a id="sym-1380247"></a>

## FPackedLevelActorBuilderContext::GetLevelInstanceToPack

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorBuilder.h, строка 105 · function

```
ILevelInstanceInterface * FPackedLevelActorBuilderContext::GetLevelInstanceToPack() const
```

AST · строки 105–105

```
105 Возвращает LevelInstanceToPack
```

<a id="sym-1380248"></a>

## FPackedLevelActorBuilderCluster::FPackedLevelActorBuilderCluster

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorTypes.h, строка 19 · function

```
FPackedLevelActorBuilderCluster::FPackedLevelActorBuilderCluster(FPackedLevelActorBuilderID InBuilderID)
```

AST · строки 19–20

```
20 Инициализирует — : BuilderID(InBuilderID)
20 Пустое тело функции.
```

<a id="sym-1380249"></a>

## FPackedLevelActorBuilderCluster::~FPackedLevelActorBuilderCluster

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorTypes.h, строка 21 · prototype

```
FPackedLevelActorBuilderCluster::~FPackedLevelActorBuilderCluster()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1380250"></a>

## FPackedLevelActorBuilderCluster::GetBuilderID

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorTypes.h, строка 23 · function

```
FPackedLevelActorBuilderID FPackedLevelActorBuilderCluster::GetBuilderID() const
```

AST · строки 23–23

```
23 Возвращает BuilderID
```

<a id="sym-1380251"></a>

## FPackedLevelActorBuilderCluster::ComputeHash

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorTypes.h, строка 25 · function

```
uint32 FPackedLevelActorBuilderCluster::ComputeHash() const
```

Возвращает результат FCrc::TypeCrc32 с аргументами BuilderID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает FCrc::TypeCrc32(BuilderID)
```

<a id="sym-1380252"></a>

## FPackedLevelActorBuilderCluster::Equals

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorTypes.h, строка 30 · function

```
bool FPackedLevelActorBuilderCluster::Equals(const FPackedLevelActorBuilderCluster & Other) const
```

Результат определяет оператор == для левого операнда BuilderID и правого операнда Other.BuilderID.

AST · строки 30–33

```
32 Возвращает BuilderID == Other.BuilderID
```

<a id="sym-1380253"></a>

## FPackedLevelActorBuilderCluster::FPackedLevelActorBuilderCluster

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorTypes.h, строка 36 · prototype

```
FPackedLevelActorBuilderCluster::FPackedLevelActorBuilderCluster(const FPackedLevelActorBuilderCluster &)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1380254"></a>

## FPackedLevelActorBuilderCluster::operator =

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorTypes.h, строка 37 · prototype

```
FPackedLevelActorBuilderCluster & FPackedLevelActorBuilderCluster::operator =(const FPackedLevelActorBuilderCluster &)
```

Явное объявление · строки 37–37

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1380255"></a>

## FPackedLevelActorBuilderClusterID::FPackedLevelActorBuilderClusterID

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorTypes.h, строка 45 · function

```
FPackedLevelActorBuilderClusterID::FPackedLevelActorBuilderClusterID()
```

AST · строки 45–47

```
45 Инициализирует — : Hash(0)
46 Пустое тело функции.
```

<a id="sym-1380256"></a>

## FPackedLevelActorBuilderClusterID::FPackedLevelActorBuilderClusterID

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorTypes.h, строка 49 · function

```
FPackedLevelActorBuilderClusterID::FPackedLevelActorBuilderClusterID(FPackedLevelActorBuilderClusterID && Other)
```

AST · строки 49–52

```
50 Инициализирует — : Hash(Other.Hash), Data(MoveTemp(Other.Data))
51 Пустое тело функции.
```

<a id="sym-1380257"></a>

## FPackedLevelActorBuilderClusterID::FPackedLevelActorBuilderClusterID

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorTypes.h, строка 54 · function

```
FPackedLevelActorBuilderClusterID::FPackedLevelActorBuilderClusterID(TUniquePtr<FPackedLevelActorBuilderCluster> && InData)
```

AST · строки 54–58

```
55 Инициализирует — : Data(MoveTemp(InData))
57 Записывает в Hash значение Data->ComputeHash()
```

<a id="sym-1380258"></a>

## FPackedLevelActorBuilderClusterID::operator ==

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorTypes.h, строка 60 · function

```
bool FPackedLevelActorBuilderClusterID::operator ==(const FPackedLevelActorBuilderClusterID & Other) const
```

AST · строки 60–63

```
62 Возвращает (Hash == Other.Hash) && Data->Equals(*Other.Data)
```

<a id="sym-1380259"></a>

## FPackedLevelActorBuilderClusterID::operator !=

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorTypes.h, строка 65 · function

```
bool FPackedLevelActorBuilderClusterID::operator !=(const FPackedLevelActorBuilderClusterID & Other) const
```

AST · строки 65–68

```
67 Возвращает !(*this == Other)
```

<a id="sym-1380260"></a>

## FPackedLevelActorBuilderClusterID::GetHash

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorTypes.h, строка 70 · function

```
uint32 FPackedLevelActorBuilderClusterID::GetHash() const
```

AST · строки 70–70

```
70 Возвращает Hash
```

<a id="sym-1380261"></a>

## FPackedLevelActorBuilderClusterID::GetBuilderID

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorTypes.h, строка 72 · function

```
FPackedLevelActorBuilderID FPackedLevelActorBuilderClusterID::GetBuilderID() const
```

Возвращает результат Data->GetBuilderID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает Data->GetBuilderID()
```

<a id="sym-1380262"></a>

## GetTypeHash

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorTypes.h, строка 74 · function

```
uint32 GetTypeHash(const FPackedLevelActorBuilderClusterID & ID)
```

Возвращает результат ID.GetHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает ID.GetHash()
```

<a id="sym-1380263"></a>

## FPackedLevelActorBuilderClusterID::GetData

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorTypes.h, строка 79 · function

```
FPackedLevelActorBuilderCluster * FPackedLevelActorBuilderClusterID::GetData() const
```

Возвращает результат Data.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает Data.Get()
```

<a id="sym-1380264"></a>

## FPackedLevelActorBuilderClusterID::FPackedLevelActorBuilderClusterID

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorTypes.h, строка 85 · prototype

```
FPackedLevelActorBuilderClusterID::FPackedLevelActorBuilderClusterID(const FPackedLevelActorBuilderClusterID &)
```

Явное объявление · строки 85–85

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1380265"></a>

## FPackedLevelActorBuilderClusterID::operator =

Source/Runtime/Engine/Public/PackedLevelActor/PackedLevelActorTypes.h, строка 86 · prototype

```
FPackedLevelActorBuilderClusterID & FPackedLevelActorBuilderClusterID::operator =(const FPackedLevelActorBuilderClusterID &)
```

Явное объявление · строки 86–86

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1380266"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/PacketHandlers/StatelessConnectHandlerComponent.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogHandshake,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1380267"></a>

## UE::Net::ENUM_CLASS_FLAGS

Source/Runtime/Engine/Public/PacketHandlers/StatelessConnectHandlerComponent.h, строка 72 · prototype

```
UE::Net::ENUM_CLASS_FLAGS(EHandshakePacketModifier)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1380268"></a>

## UE::Net::FStatelessHandshakeFailureInfo::FStatelessHandshakeFailureInfo

Source/Runtime/Engine/Public/PacketHandlers/StatelessConnectHandlerComponent.h, строка 101 · prototype

```
UE::Net::FStatelessHandshakeFailureInfo::FStatelessHandshakeFailureInfo()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341349)

<a id="sym-1380269"></a>

## StatelessConnectHandlerComponent::FCommonSendToClientParams::FCommonSendToClientParams

Source/Runtime/Engine/Public/PacketHandlers/StatelessConnectHandlerComponent.h, строка 140 · prototype

```
StatelessConnectHandlerComponent::FCommonSendToClientParams::FCommonSendToClientParams(const TSharedPtr<const FInternetAddr> & InClientAddress,EHandshakeVersion InHandshakeVersion,uint32 InClientID)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341350)

<a id="sym-1380270"></a>

## StatelessConnectHandlerComponent::StatelessConnectHandlerComponent

Source/Runtime/Engine/Public/PacketHandlers/StatelessConnectHandlerComponent.h, строка 147 · prototype

```
StatelessConnectHandlerComponent::StatelessConnectHandlerComponent()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341352)

Комментарий исходника

```
Base constructor
```

<a id="sym-1380271"></a>

## StatelessConnectHandlerComponent::CountBytes

Source/Runtime/Engine/Public/PacketHandlers/StatelessConnectHandlerComponent.h, строка 149 · prototype

```
void StatelessConnectHandlerComponent::CountBytes(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341353)

<a id="sym-1380272"></a>

## StatelessConnectHandlerComponent::IsValid

Source/Runtime/Engine/Public/PacketHandlers/StatelessConnectHandlerComponent.h, строка 151 · function

```
bool StatelessConnectHandlerComponent::IsValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 151–151

```
151 Возвращает true
```

<a id="sym-1380273"></a>

## StatelessConnectHandlerComponent::NotifyHandshakeBegin

Source/Runtime/Engine/Public/PacketHandlers/StatelessConnectHandlerComponent.h, строка 153 · prototype

```
void StatelessConnectHandlerComponent::NotifyHandshakeBegin()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341354)

<a id="sym-1380274"></a>

## StatelessConnectHandlerComponent::InitFromConnectionless

Source/Runtime/Engine/Public/PacketHandlers/StatelessConnectHandlerComponent.h, строка 161 · prototype

```
void StatelessConnectHandlerComponent::InitFromConnectionless(StatelessConnectHandlerComponent * InConnectionlessHandler)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341367)

Комментарий исходника

```
Initializes a serverside UNetConnection-associated StatelessConnect,
from the connectionless StatelessConnect that negotiated the handshake.

@param InConnectionlessHandler	The connectionless StatelessConnect we're initializing from
```

<a id="sym-1380275"></a>

## StatelessConnectHandlerComponent::SetHandshakeFailureCallback

Source/Runtime/Engine/Public/PacketHandlers/StatelessConnectHandlerComponent.h, строка 168 · prototype

```
void StatelessConnectHandlerComponent::SetHandshakeFailureCallback(FHandshakeFailureFunc && InHandshakeFailureFunc)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341368)

Комментарий исходника

```
Set a callback for notifying of handshake failure (clientside only).

@param InHandshakeFailureFunc	The callback to use for notification.
```

<a id="sym-1380276"></a>

## StatelessConnectHandlerComponent::SupportsParallelConnectionOutgoing

Source/Runtime/Engine/Public/PacketHandlers/StatelessConnectHandlerComponent.h, строка 176 · prototype

```
bool StatelessConnectHandlerComponent::SupportsParallelConnectionOutgoing() const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341369)

Комментарий исходника

```
Whether or not this HandlerComponent supports running its Outgoing logic on multiple separate connections simultaneously.
Any accesses on a per-connection basis are safe, but writing to Global/NetDriver properties are not

@return	Whether or not the above is supported
```

<a id="sym-1380277"></a>

## StatelessConnectHandlerComponent::SendInitialPacket

Source/Runtime/Engine/Public/PacketHandlers/StatelessConnectHandlerComponent.h, строка 184 · prototype

```
void StatelessConnectHandlerComponent::SendInitialPacket(EHandshakeVersion HandshakeVersion)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341355)

Комментарий исходника

```
Constructs and sends the initial handshake packet, from the client to the server

@param HandshakeVersion	The handshake format version to use when sending
```

<a id="sym-1380278"></a>

## StatelessConnectHandlerComponent::SendConnectChallenge

Source/Runtime/Engine/Public/PacketHandlers/StatelessConnectHandlerComponent.h, строка 192 · prototype

```
void StatelessConnectHandlerComponent::SendConnectChallenge(FCommonSendToClientParams CommonParams,uint8 ClientSentHandshakePacketCount)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341356)

Комментарий исходника

```
Constructs and sends the server response to the initial connect packet, from the server to the client.

@param CommonParams						Common parameters for 'Send*' functions to clients
@param ClientSentHandshakePacketCount	The number of handshake packets the client has sent (for debugging/packet-analysis)
```

<a id="sym-1380279"></a>

## StatelessConnectHandlerComponent::SendChallengeResponse

Source/Runtime/Engine/Public/PacketHandlers/StatelessConnectHandlerComponent.h, строка 202 · prototype

```
void StatelessConnectHandlerComponent::SendChallengeResponse(EHandshakeVersion HandshakeVersion,uint8 InSecretId,double InTimestamp,uint8 InCookie[COOKIE_BYTE_SIZE])
```

[Разбор связанной реализации](symbols-1342.md#sym-1341357)

Комментарий исходника

```
Constructs and sends the handshake challenge response packet, from the client to the server

@param HandshakeVersion	The handshake format version to use when sending
@param InSecretId		Which of the two server HandshakeSecret values this uses
@param InTimestamp		The timestamp value to send
@param InCookie			The cookie value to send
```

<a id="sym-1380280"></a>

## StatelessConnectHandlerComponent::SendChallengeAck

Source/Runtime/Engine/Public/PacketHandlers/StatelessConnectHandlerComponent.h, строка 211 · prototype

```
void StatelessConnectHandlerComponent::SendChallengeAck(FCommonSendToClientParams CommonParams,uint8 ClientSentHandshakePacketCount,uint8 InCookie[COOKIE_BYTE_SIZE])
```

[Разбор связанной реализации](symbols-1342.md#sym-1341358)

Комментарий исходника

```
Constructs and sends the server ack to a successful challenge response, from the server to the client.

@param CommonParams						Common parameters for 'Send*' functions to clients
@param ClientSentHandshakePacketCount	The number of handshake packets the client has sent (for debugging/packet-analysis)
@param InCookie							The cookie value to send
```

<a id="sym-1380281"></a>

## StatelessConnectHandlerComponent::SendRestartHandshakeRequest

Source/Runtime/Engine/Public/PacketHandlers/StatelessConnectHandlerComponent.h, строка 218 · prototype

```
void StatelessConnectHandlerComponent::SendRestartHandshakeRequest(FCommonSendToClientParams CommonParams)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341359)

Комментарий исходника

```
Constructs and sends a request to resend the cookie, from the server to the client.

@param CommonParams	Common parameters for 'Send*' functions to clients
```

<a id="sym-1380282"></a>

## StatelessConnectHandlerComponent::SendVersionUpgradeMessage

Source/Runtime/Engine/Public/PacketHandlers/StatelessConnectHandlerComponent.h, строка 225 · prototype

```
void StatelessConnectHandlerComponent::SendVersionUpgradeMessage(FCommonSendToClientParams CommonParams)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341360)

Комментарий исходника

```
Constructs and sends a stateless handshake level NMT_Upgrade message

@param CommonParams	Common parameters for 'Send*' functions to clients
```

<a id="sym-1380283"></a>

## StatelessConnectHandlerComponent::BeginHandshakePacket

Source/Runtime/Engine/Public/PacketHandlers/StatelessConnectHandlerComponent.h, строка 238 · prototype

```
void StatelessConnectHandlerComponent::BeginHandshakePacket(FBitWriter & HandshakePacket,EHandshakePacketType HandshakePacketType,EHandshakeVersion HandshakeVersion,uint8 SentHandshakePacketCount_LocalOrRemote,uint32 ClientID,EHandshakePacketModifier HandshakePacketModifier=EHandshakePacketModifier::None)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341361)

Комментарий исходника

```
Writes out the base/common parameters for all handshake packets, both to server and client

@param HandshakePacket							The handshake packet being written.
@param HandshakePacketType						The type of handshake packet.
@param HandshakeVersion							The handshake format version to use when sending.
@param SentHandshakePacketCount_LocalOrRemote	The number of handshake packets sent (for debugging/packet-analysis).
@param ClientID									The client-specified connection id.
@param HandshakePacketModifier					Flags/modifiers affecting how the packet will be handled.
```

<a id="sym-1380284"></a>

## StatelessConnectHandlerComponent::SendToServer

Source/Runtime/Engine/Public/PacketHandlers/StatelessConnectHandlerComponent.h, строка 250 · prototype

```
void StatelessConnectHandlerComponent::SendToServer(EHandshakeVersion HandshakeVersion,EHandshakePacketType PacketType,FBitWriter & Packet)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341362)

Комментарий исходника

```
Sends a packet from the client to the server.

@param HandshakeVersion		The handshake format version to use when sending.
@param PacketType			The type of handshake packet.
@param Packet				The handshake packet being written.
```

<a id="sym-1380285"></a>

## StatelessConnectHandlerComponent::SendToClient

Source/Runtime/Engine/Public/PacketHandlers/StatelessConnectHandlerComponent.h, строка 259 · prototype

```
void StatelessConnectHandlerComponent::SendToClient(FCommonSendToClientParams CommonParams,EHandshakePacketType PacketType,FBitWriter & Packet)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341363)

Комментарий исходника

```
Sends a packet from the server to a client.

@param CommonParams			Common parameters for 'Send*' functions to clients.
@param PacketType			The type of handshake packet.
@param Packet				The handshake packet being written.
```

<a id="sym-1380286"></a>

## StatelessConnectHandlerComponent::CapHandshakePacket

Source/Runtime/Engine/Public/PacketHandlers/StatelessConnectHandlerComponent.h, строка 268 · prototype

```
void StatelessConnectHandlerComponent::CapHandshakePacket(FBitWriter & HandshakePacket,EHandshakeVersion HandshakeVersion)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341364)

Комментарий исходника

```
Pads the handshake packet, to match the PacketBitAlignment of the PacketHandler, so that it will parse correctly.

@param HandshakePacket	The handshake packet to be aligned.
@param HandshakeVersion	The handshake format version to use when sending
```

<a id="sym-1380287"></a>

## StatelessConnectHandlerComponent::HasPassedChallenge

Source/Runtime/Engine/Public/PacketHandlers/StatelessConnectHandlerComponent.h, строка 277 · function

```
bool StatelessConnectHandlerComponent::HasPassedChallenge(const TSharedPtr<const FInternetAddr> & Address,bool & bOutRestartedHandshake) const
```

AST · строки 277–282

```
279 Записывает в bOutRestartedHandshake значение bRestartedHandshake
281 Возвращает (LastChallengeSuccessAddress.IsValid() && Address.IsValid()) ? *LastChallengeSuccessAddress == *Address : false
```

<a id="sym-1380288"></a>

## StatelessConnectHandlerComponent::GetChallengeSequence

Source/Runtime/Engine/Public/PacketHandlers/StatelessConnectHandlerComponent.h, строка 291 · function

```
void StatelessConnectHandlerComponent::GetChallengeSequence(int32 & OutServerSequence,int32 & OutClientSequence) const
```

AST · строки 291–295

```
293 Записывает в OutServerSequence значение LastServerSequence
294 Записывает в OutClientSequence значение LastClientSequence
```

<a id="sym-1380289"></a>

## StatelessConnectHandlerComponent::DoesRestartedHandshakeMatch

Source/Runtime/Engine/Public/PacketHandlers/StatelessConnectHandlerComponent.h, строка 303 · function

```
bool StatelessConnectHandlerComponent::DoesRestartedHandshakeMatch(StatelessConnectHandlerComponent & NetConnComponent) const
```

AST · строки 303–306

```
305 Возвращает FMemory::Memcmp(AuthorisedCookie, NetConnComponent.AuthorisedCookie, COOKIE_BYTE_SIZE) == 0
```

<a id="sym-1380290"></a>

## StatelessConnectHandlerComponent::ResetChallengeData

Source/Runtime/Engine/Public/PacketHandlers/StatelessConnectHandlerComponent.h, строка 311 · function

```
void StatelessConnectHandlerComponent::ResetChallengeData()
```

AST · строки 311–318

```
313 Записывает в LastChallengeSuccessAddress значение nullptr
314 Записывает в bRestartedHandshake значение false
315 Записывает в LastServerSequence значение 0
316 Записывает в LastClientSequence значение 0
317 Вызывает FMemory::Memzero(AuthorisedCookie, COOKIE_BYTE_SIZE)
```

<a id="sym-1380291"></a>

## StatelessConnectHandlerComponent::SetDriver

Source/Runtime/Engine/Public/PacketHandlers/StatelessConnectHandlerComponent.h, строка 326 · prototype

```
void StatelessConnectHandlerComponent::SetDriver(UNetDriver * InDriver)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341365)

Комментарий исходника

```
Sets the net driver this handler is associated with

@param InDriver	The net driver to set
```

<a id="sym-1380292"></a>

## StatelessConnectHandlerComponent::Initialize

Source/Runtime/Engine/Public/PacketHandlers/StatelessConnectHandlerComponent.h, строка 330 · prototype

```
void StatelessConnectHandlerComponent::Initialize()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341366)

<a id="sym-1380293"></a>

## StatelessConnectHandlerComponent::Incoming

Source/Runtime/Engine/Public/PacketHandlers/StatelessConnectHandlerComponent.h, строка 332 · prototype

```
void StatelessConnectHandlerComponent::Incoming(FBitReader & Packet)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341370)

<a id="sym-1380294"></a>

## StatelessConnectHandlerComponent::Outgoing

Source/Runtime/Engine/Public/PacketHandlers/StatelessConnectHandlerComponent.h, строка 334 · prototype

```
void StatelessConnectHandlerComponent::Outgoing(FBitWriter & Packet,FOutPacketTraits & Traits)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341372)

<a id="sym-1380295"></a>

## StatelessConnectHandlerComponent::IncomingConnectionless

Source/Runtime/Engine/Public/PacketHandlers/StatelessConnectHandlerComponent.h, строка 336 · prototype

```
void StatelessConnectHandlerComponent::IncomingConnectionless(FIncomingPacketRef PacketRef)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341373)

<a id="sym-1380296"></a>

## StatelessConnectHandlerComponent::CanReadUnaligned

Source/Runtime/Engine/Public/PacketHandlers/StatelessConnectHandlerComponent.h, строка 338 · function

```
bool StatelessConnectHandlerComponent::CanReadUnaligned() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 338–341

```
340 Возвращает true
```

<a id="sym-1380297"></a>

## StatelessConnectHandlerComponent::GetReservedPacketBits

Source/Runtime/Engine/Public/PacketHandlers/StatelessConnectHandlerComponent.h, строка 343 · prototype

```
int32 StatelessConnectHandlerComponent::GetReservedPacketBits() const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341379)

<a id="sym-1380298"></a>

## StatelessConnectHandlerComponent::Tick

Source/Runtime/Engine/Public/PacketHandlers/StatelessConnectHandlerComponent.h, строка 345 · prototype

```
void StatelessConnectHandlerComponent::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341381)

<a id="sym-1380299"></a>

## StatelessConnectHandlerComponent::FParsedHandshakeData::FParsedHandshakeData

Source/Runtime/Engine/Public/PacketHandlers/StatelessConnectHandlerComponent.h, строка 389 · prototype

```
StatelessConnectHandlerComponent::FParsedHandshakeData::FParsedHandshakeData()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341351)

<a id="sym-1380300"></a>

## StatelessConnectHandlerComponent::ParseHandshakePacket

Source/Runtime/Engine/Public/PacketHandlers/StatelessConnectHandlerComponent.h, строка 400 · prototype

```
bool StatelessConnectHandlerComponent::ParseHandshakePacket(FBitReader & Packet,FParsedHandshakeData & OutResult) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341374)

Комментарий исходника

```
Parses an incoming handshake packet (does not parse the handshake bit though)

@param Packet		The packet the handshake is being parsed from
@param OutResult		The parsed handshake data, if successful
@return				Whether or not the handshake packet was parsed successfully
```

<a id="sym-1380301"></a>

## StatelessConnectHandlerComponent::ParseHandshakePacketOriginal

Source/Runtime/Engine/Public/PacketHandlers/StatelessConnectHandlerComponent.h, строка 402 · prototype

```
bool StatelessConnectHandlerComponent::ParseHandshakePacketOriginal(FBitReader & Packet,FParsedHandshakeData & OutResult) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341375)

<a id="sym-1380302"></a>

## StatelessConnectHandlerComponent::CheckVersion

Source/Runtime/Engine/Public/PacketHandlers/StatelessConnectHandlerComponent.h, строка 411 · prototype

```
bool StatelessConnectHandlerComponent::CheckVersion(const FParsedHandshakeData & HandshakeData,EHandshakeVersion & OutTargetVersion) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341376)

Комментарий исходника

```
Checks the handshake protocol version and Network CL version for incoming handshake packets, serverside

@param HandshakeData		The packet handshake data
@param OutTargetVersion	The target handshake protocol version to use, for the new connection
@return					Whether or not the checks successfully validated that the version is correct, and that communication can continue
```

<a id="sym-1380303"></a>

## StatelessConnectHandlerComponent::GenerateCookie

Source/Runtime/Engine/Public/PacketHandlers/StatelessConnectHandlerComponent.h, строка 421 · prototype

```
void StatelessConnectHandlerComponent::GenerateCookie(const TSharedPtr<const FInternetAddr> & ClientAddress,uint8 SecretId,double Timestamp,uint8 (& OutCookie)[COOKIE_BYTE_SIZE]) const
```

Комментарий исходника

```
Takes the client address plus server timestamp, and outputs a deterministic cookie value

@param ClientAddress		The address of the client, including port
@param SecretId			Which of the two HandshakeSecret values the cookie will be based on
@param TimeStamp			The serverside timestamp
@param OutCookie			Outputs the generated cookie value.
```

<a id="sym-1380304"></a>

## StatelessConnectHandlerComponent::UpdateSecret

Source/Runtime/Engine/Public/PacketHandlers/StatelessConnectHandlerComponent.h, строка 426 · prototype

```
void StatelessConnectHandlerComponent::UpdateSecret()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341378)

Комментарий исходника

```
Generates a new HandshakeSecret value
```

<a id="sym-1380305"></a>

## StatelessConnectHandlerComponent::GetAdjustedSizeBits

Source/Runtime/Engine/Public/PacketHandlers/StatelessConnectHandlerComponent.h, строка 431 · prototype

```
int32 StatelessConnectHandlerComponent::GetAdjustedSizeBits(int32 InSizeBits,EHandshakeVersion HandshakeVersion) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341380)

Комментарий исходника

```
Calculate the adjusted predefined packet size, based on MagicHeader
```

<a id="sym-1380306"></a>

## StatelessConnectHandlerComponent::TrackValidationLogs

Source/Runtime/Engine/Public/PacketHandlers/StatelessConnectHandlerComponent.h, строка 439 · prototype

```
bool StatelessConnectHandlerComponent::TrackValidationLogs()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341382)

Комментарий исходника

```
Tracks logs for invalid Session ID's, Connection ID's or Magic Header's, and limits the number of these logs

@return		Whether or not logging is currently allowed
```

<a id="sym-1380307"></a>

## FMaterialParameterCollectionInstanceResource::GameThread_UpdateContents

Source/Runtime/Engine/Public/ParameterCollection.h, строка 33 · prototype

```
void FMaterialParameterCollectionInstanceResource::GameThread_UpdateContents(const FGuid & InId,const TArray<FVector4f> & Data,const FName & InOwnerName,bool bRecreateUniformBuffer)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338886)

Комментарий исходника

```
Update the contents of the uniform buffer, called from the game thread. 
bRecreateUniformBuffer must be false if any components have their rendering state created which might reference this!
The calling code is responsible for issuing a FGlobalComponentRecreateRenderStateContext before modifying.  Otherwise cached mesh draw commands will be left with a dangling pointer.
```

<a id="sym-1380308"></a>

## FMaterialParameterCollectionInstanceResource::GameThread_Destroy

Source/Runtime/Engine/Public/ParameterCollection.h, строка 36 · prototype

```
void FMaterialParameterCollectionInstanceResource::GameThread_Destroy()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338888)

Комментарий исходника

```
Destroy, called from the game thread.
```

<a id="sym-1380309"></a>

## FMaterialParameterCollectionInstanceResource::GetId

Source/Runtime/Engine/Public/ParameterCollection.h, строка 38 · function

```
FGuid FMaterialParameterCollectionInstanceResource::GetId() const
```

AST · строки 38–41

```
40 Возвращает Id
```

<a id="sym-1380310"></a>

## FMaterialParameterCollectionInstanceResource::GetOwnerName

Source/Runtime/Engine/Public/ParameterCollection.h, строка 43 · function

```
FName FMaterialParameterCollectionInstanceResource::GetOwnerName() const
```

AST · строки 43–46

```
45 Возвращает OwnerName
```

<a id="sym-1380311"></a>

## FMaterialParameterCollectionInstanceResource::GetUniformBuffer

Source/Runtime/Engine/Public/ParameterCollection.h, строка 48 · function

```
FRHIUniformBuffer * FMaterialParameterCollectionInstanceResource::GetUniformBuffer() const
```

AST · строки 48–51

```
50 Возвращает UniformBuffer
```

<a id="sym-1380312"></a>

## FMaterialParameterCollectionInstanceResource::FMaterialParameterCollectionInstanceResource

Source/Runtime/Engine/Public/ParameterCollection.h, строка 53 · prototype

```
FMaterialParameterCollectionInstanceResource::FMaterialParameterCollectionInstanceResource()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338891)

<a id="sym-1380313"></a>

## FMaterialParameterCollectionInstanceResource::~FMaterialParameterCollectionInstanceResource

Source/Runtime/Engine/Public/ParameterCollection.h, строка 56 · prototype

```
FMaterialParameterCollectionInstanceResource::~FMaterialParameterCollectionInstanceResource()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338892)

<a id="sym-1380314"></a>

## FMaterialParameterCollectionInstanceResource::UpdateContents

Source/Runtime/Engine/Public/ParameterCollection.h, строка 68 · prototype

```
void FMaterialParameterCollectionInstanceResource::UpdateContents(const FGuid & InId,const TArray<FVector4f> & Data,const FName & InOwnerName,bool bRecreateUniformBuffer)
```

[Разбор связанной реализации](symbols-1339.md#sym-1338893)

<a id="sym-1380315"></a>

## ParseExecCommands::ParseExecCmds

Source/Runtime/Engine/Public/ParseExecCommands.h, строка 10 · prototype

```
TArray<FString> ParseExecCommands::ParseExecCmds(const FString & Line)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341390)

<a id="sym-1380316"></a>

## ParseExecCommands::ParseExecCmdsFromCommandLine

Source/Runtime/Engine/Public/ParseExecCommands.h, строка 11 · prototype

```
TArray<FString> ParseExecCommands::ParseExecCmdsFromCommandLine(const FString & InKey)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341391)

<a id="sym-1380317"></a>

## ParseExecCommands::QueueDeferredCommands

Source/Runtime/Engine/Public/ParseExecCommands.h, строка 12 · prototype

```
void ParseExecCommands::QueueDeferredCommands(const TArray<FString> & CommandArray)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341392)

<a id="sym-1380318"></a>

## ParseExecCommands::QueueDeferredCommands

Source/Runtime/Engine/Public/ParseExecCommands.h, строка 13 · prototype

```
void ParseExecCommands::QueueDeferredCommands(const FString & Line)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341393)

<a id="sym-1380319"></a>

## FParticleBeamTrailVertexFactory::DECLARE_VERTEX_FACTORY_TYPE

Source/Runtime/Engine/Public/ParticleBeamTrailVertexFactory.h, строка 34 · prototype

```
FParticleBeamTrailVertexFactory::DECLARE_VERTEX_FACTORY_TYPE(FParticleBeamTrailVertexFactory)
```

[Одноимённые определения макроса](macros.md#macro-385)

<a id="sym-1380320"></a>

## FParticleBeamTrailVertexFactory::FParticleBeamTrailVertexFactory

Source/Runtime/Engine/Public/ParticleBeamTrailVertexFactory.h, строка 39 · function

```
FParticleBeamTrailVertexFactory::FParticleBeamTrailVertexFactory(EParticleVertexFactoryType InType,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 39–45

```
40 Инициализирует — : FParticleVertexFactoryBase(InType, InFeatureLevel) , IndexBuffer(nullptr) , FirstIndex(0) , OutTriangleCount(0) , bUsesDynamicParameter(true)
45 Пустое тело функции.
```

<a id="sym-1380321"></a>

## FParticleBeamTrailVertexFactory::FParticleBeamTrailVertexFactory

Source/Runtime/Engine/Public/ParticleBeamTrailVertexFactory.h, строка 47 · function

```
FParticleBeamTrailVertexFactory::FParticleBeamTrailVertexFactory(ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 47–53

```
48 Инициализирует — : FParticleVertexFactoryBase(PVFT_MAX, InFeatureLevel) , IndexBuffer(nullptr) , FirstIndex(0) , OutTriangleCount(0) , bUsesDynamicParameter(true)
53 Пустое тело функции.
```

<a id="sym-1380322"></a>

## FParticleBeamTrailVertexFactory::ShouldCompilePermutation

Source/Runtime/Engine/Public/ParticleBeamTrailVertexFactory.h, строка 58 · prototype

```
bool FParticleBeamTrailVertexFactory::ShouldCompilePermutation(const FVertexFactoryShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341728)

Комментарий исходника

```
Should we cache the material's shadertype on this platform with this vertex factory?
```

<a id="sym-1380323"></a>

## FParticleBeamTrailVertexFactory::ModifyCompilationEnvironment

Source/Runtime/Engine/Public/ParticleBeamTrailVertexFactory.h, строка 63 · prototype

```
void FParticleBeamTrailVertexFactory::ModifyCompilationEnvironment(const FVertexFactoryShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341729)

Комментарий исходника

```
Can be overridden by FVertexFactory subclasses to modify their compile environment just before compilation occurs.
```

<a id="sym-1380324"></a>

## FParticleBeamTrailVertexFactory::GetPSOPrecacheVertexFetchElements

Source/Runtime/Engine/Public/ParticleBeamTrailVertexFactory.h, строка 68 · prototype

```
void FParticleBeamTrailVertexFactory::GetPSOPrecacheVertexFetchElements(EVertexInputStreamType VertexInputStreamType,FVertexDeclarationElementList & Elements)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341730)

Комментарий исходника

```
Get vertex elements used when during PSO precaching materials using this vertex factory type
```

<a id="sym-1380325"></a>

## FParticleBeamTrailVertexFactory::GetPSOPrecacheVertexDeclaration

Source/Runtime/Engine/Public/ParticleBeamTrailVertexFactory.h, строка 69 · prototype

```
FRHIVertexDeclaration * FParticleBeamTrailVertexFactory::GetPSOPrecacheVertexDeclaration(bool bUsesDynamicParameter)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341731)

<a id="sym-1380326"></a>

## FParticleBeamTrailVertexFactory::InitRHI

Source/Runtime/Engine/Public/ParticleBeamTrailVertexFactory.h, строка 72 · prototype

```
void FParticleBeamTrailVertexFactory::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341732)

Комментарий исходника

```
FRenderResource interface.
```

<a id="sym-1380327"></a>

## FParticleBeamTrailVertexFactory::SetBeamTrailUniformBuffer

Source/Runtime/Engine/Public/ParticleBeamTrailVertexFactory.h, строка 77 · function

```
void FParticleBeamTrailVertexFactory::SetBeamTrailUniformBuffer(FParticleBeamTrailUniformBufferRef InSpriteUniformBuffer)
```

Выполняет присваивание BeamTrailUniformBuffer из InSpriteUniformBuffer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–80

```
79 Записывает в BeamTrailUniformBuffer значение InSpriteUniformBuffer
```

<a id="sym-1380328"></a>

## FParticleBeamTrailVertexFactory::GetBeamTrailUniformBuffer

Source/Runtime/Engine/Public/ParticleBeamTrailVertexFactory.h, строка 85 · function

```
FParticleBeamTrailUniformBufferRef FParticleBeamTrailVertexFactory::GetBeamTrailUniformBuffer()
```

AST · строки 85–88

```
87 Возвращает BeamTrailUniformBuffer
```

<a id="sym-1380329"></a>

## FParticleBeamTrailVertexFactory::SetVertexBuffer

Source/Runtime/Engine/Public/ParticleBeamTrailVertexFactory.h, строка 93 · prototype

```
void FParticleBeamTrailVertexFactory::SetVertexBuffer(const FVertexBuffer * InBuffer,uint32 StreamOffset,uint32 Stride)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341733)

Комментарий исходника

```
Set the source vertex buffer.
```

<a id="sym-1380330"></a>

## FParticleBeamTrailVertexFactory::SetDynamicParameterBuffer

Source/Runtime/Engine/Public/ParticleBeamTrailVertexFactory.h, строка 98 · prototype

```
void FParticleBeamTrailVertexFactory::SetDynamicParameterBuffer(const FVertexBuffer * InDynamicParameterBuffer,uint32 StreamOffset,uint32 Stride)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341734)

Комментарий исходника

```
Set the source vertex buffer that contains particle dynamic parameter data.
```

<a id="sym-1380331"></a>

## FParticleBeamTrailVertexFactory::SetUsesDynamicParameter

Source/Runtime/Engine/Public/ParticleBeamTrailVertexFactory.h, строка 99 · function

```
void FParticleBeamTrailVertexFactory::SetUsesDynamicParameter(bool bInUsesDynamicParameter)
```

Выполняет присваивание bUsesDynamicParameter из bInUsesDynamicParameter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 99–102

```
101 Записывает в bUsesDynamicParameter значение bInUsesDynamicParameter
```

<a id="sym-1380332"></a>

## FParticleBeamTrailVertexFactory::GetIndexBuffer

Source/Runtime/Engine/Public/ParticleBeamTrailVertexFactory.h, строка 104 · function

```
FIndexBuffer * & FParticleBeamTrailVertexFactory::GetIndexBuffer()
```

Границы Ctags · строки 104–107

```
106 Возвращает IndexBuffer
```

<a id="sym-1380333"></a>

## FParticleBeamTrailVertexFactory::GetFirstIndex

Source/Runtime/Engine/Public/ParticleBeamTrailVertexFactory.h, строка 109 · function

```
uint32 & FParticleBeamTrailVertexFactory::GetFirstIndex()
```

Границы Ctags · строки 109–112

```
111 Возвращает FirstIndex
```

<a id="sym-1380334"></a>

## FParticleBeamTrailVertexFactory::GetOutTriangleCount

Source/Runtime/Engine/Public/ParticleBeamTrailVertexFactory.h, строка 114 · function

```
int32 & FParticleBeamTrailVertexFactory::GetOutTriangleCount()
```

Границы Ctags · строки 114–117

```
116 Возвращает OutTriangleCount
```

<a id="sym-1380335"></a>

## IParticleEmitterInstanceOwner::GetAsyncComponentToWorld

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 31 · prototype

```
const FTransform & IParticleEmitterInstanceOwner::GetAsyncComponentToWorld() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380336"></a>

## IParticleEmitterInstanceOwner::GetDistributionData

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 33 · prototype

```
UObject * IParticleEmitterInstanceOwner::GetDistributionData() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380337"></a>

## IParticleEmitterInstanceOwner::GetComponentTransform

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 34 · prototype

```
const FTransform & IParticleEmitterInstanceOwner::GetComponentTransform() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380338"></a>

## IParticleEmitterInstanceOwner::GetComponentRotation

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 35 · prototype

```
FRotator IParticleEmitterInstanceOwner::GetComponentRotation() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380339"></a>

## IParticleEmitterInstanceOwner::GetComponentToWorld

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 36 · prototype

```
const FTransform & IParticleEmitterInstanceOwner::GetComponentToWorld() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380340"></a>

## IParticleEmitterInstanceOwner::GetBounds

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 37 · prototype

```
const FBoxSphereBounds & IParticleEmitterInstanceOwner::GetBounds() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380341"></a>

## IParticleEmitterInstanceOwner::GetWeakWorld

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 38 · prototype

```
TWeakObjectPtr<UWorld> IParticleEmitterInstanceOwner::GetWeakWorld() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380342"></a>

## IParticleEmitterInstanceOwner::HasWorld

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 39 · prototype

```
bool IParticleEmitterInstanceOwner::HasWorld() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380343"></a>

## IParticleEmitterInstanceOwner::HasWorldSettings

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 40 · prototype

```
bool IParticleEmitterInstanceOwner::HasWorldSettings() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380344"></a>

## IParticleEmitterInstanceOwner::IsGameWorld

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 41 · prototype

```
bool IParticleEmitterInstanceOwner::IsGameWorld() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380345"></a>

## IParticleEmitterInstanceOwner::GetWorldTimeSeconds

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 42 · prototype

```
float IParticleEmitterInstanceOwner::GetWorldTimeSeconds() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380346"></a>

## IParticleEmitterInstanceOwner::GetWorldEffectiveTimeDilation

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 43 · prototype

```
float IParticleEmitterInstanceOwner::GetWorldEffectiveTimeDilation() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380347"></a>

## IParticleEmitterInstanceOwner::GetWorldOriginLocation

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 44 · prototype

```
FIntVector IParticleEmitterInstanceOwner::GetWorldOriginLocation() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380348"></a>

## IParticleEmitterInstanceOwner::GetScene

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 45 · prototype

```
FSceneInterface * IParticleEmitterInstanceOwner::GetScene() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380349"></a>

## IParticleEmitterInstanceOwner::GetFloatParameter

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 46 · prototype

```
bool IParticleEmitterInstanceOwner::GetFloatParameter(const FName InName,float & OutFloat)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380350"></a>

## IParticleEmitterInstanceOwner::GetLWCTile

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 47 · prototype

```
const FVector3f & IParticleEmitterInstanceOwner::GetLWCTile() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380351"></a>

## IParticleEmitterInstanceOwner::GetName

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 48 · prototype

```
FString IParticleEmitterInstanceOwner::GetName() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380352"></a>

## IParticleEmitterInstanceOwner::GetFullName

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 49 · prototype

```
FString IParticleEmitterInstanceOwner::GetFullName() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380353"></a>

## IParticleEmitterInstanceOwner::GetPathName

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 50 · prototype

```
FString IParticleEmitterInstanceOwner::GetPathName() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380354"></a>

## IParticleEmitterInstanceOwner::IsActive

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 51 · prototype

```
bool IParticleEmitterInstanceOwner::IsActive() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380355"></a>

## IParticleEmitterInstanceOwner::IsValidLowLevel

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 52 · prototype

```
bool IParticleEmitterInstanceOwner::IsValidLowLevel() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380356"></a>

## IParticleEmitterInstanceOwner::GetAsyncInstanceParameters

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 53 · prototype

```
TArrayView<const FParticleSysParam> IParticleEmitterInstanceOwner::GetAsyncInstanceParameters()
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380357"></a>

## IParticleEmitterInstanceOwner::GetCurrentDetailMode

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 54 · prototype

```
int32 IParticleEmitterInstanceOwner::GetCurrentDetailMode() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380358"></a>

## IParticleEmitterInstanceOwner::GetCurrentLODIndex

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 55 · prototype

```
int32 IParticleEmitterInstanceOwner::GetCurrentLODIndex() const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380359"></a>

## IParticleEmitterInstanceOwner::GetPartSysVelocity

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 56 · prototype

```
const FVector & IParticleEmitterInstanceOwner::GetPartSysVelocity() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380360"></a>

## IParticleEmitterInstanceOwner::GetOldPosition

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 57 · prototype

```
const FVector & IParticleEmitterInstanceOwner::GetOldPosition() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380361"></a>

## IParticleEmitterInstanceOwner::GetFXSystem

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 58 · prototype

```
FFXSystem * IParticleEmitterInstanceOwner::GetFXSystem() const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380362"></a>

## IParticleEmitterInstanceOwner::GetTemplate

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 59 · prototype

```
const UParticleSystem * IParticleEmitterInstanceOwner::GetTemplate() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380363"></a>

## IParticleEmitterInstanceOwner::GetInstanceParameters

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 60 · prototype

```
TArrayView<const FParticleSysParam> IParticleEmitterInstanceOwner::GetInstanceParameters() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380364"></a>

## IParticleEmitterInstanceOwner::GetEmitterInstances

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 61 · prototype

```
TArrayView<FParticleEmitterInstance * > IParticleEmitterInstanceOwner::GetEmitterInstances() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380365"></a>

## IParticleEmitterInstanceOwner::GetEmitterMaterials

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 62 · prototype

```
TArrayView<TObjectPtr<UMaterialInterface>> IParticleEmitterInstanceOwner::GetEmitterMaterials() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380366"></a>

## IParticleEmitterInstanceOwner::GetSceneProxy

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 63 · prototype

```
FPrimitiveSceneProxy * IParticleEmitterInstanceOwner::GetSceneProxy() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380367"></a>

## IParticleEmitterInstanceOwner::GetIsWarmingUp

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 64 · prototype

```
bool IParticleEmitterInstanceOwner::GetIsWarmingUp() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380368"></a>

## IParticleEmitterInstanceOwner::GetJustRegistered

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 65 · prototype

```
bool IParticleEmitterInstanceOwner::GetJustRegistered() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380369"></a>

## IParticleEmitterInstanceOwner::GetWarmupTime

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 66 · prototype

```
float IParticleEmitterInstanceOwner::GetWarmupTime() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380370"></a>

## IParticleEmitterInstanceOwner::GetEmitterDelay

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 67 · prototype

```
float IParticleEmitterInstanceOwner::GetEmitterDelay() const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380371"></a>

## IParticleEmitterInstanceOwner::GetRandomStream

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 68 · prototype

```
FRandomStream & IParticleEmitterInstanceOwner::GetRandomStream()
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380372"></a>

## IParticleEmitterInstanceOwner::SetComponentToWorld

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 70 · prototype

```
void IParticleEmitterInstanceOwner::SetComponentToWorld(const FTransform & NewComponentToWorld)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380373"></a>

## IParticleEmitterInstanceOwner::DeactivateNextTick

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 71 · prototype

```
void IParticleEmitterInstanceOwner::DeactivateNextTick()
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380374"></a>

## IParticleEmitterInstanceOwner::AsComponent

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 73 · prototype

```
UParticleSystemComponent * IParticleEmitterInstanceOwner::AsComponent() const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380375"></a>

## IParticleEmitterInstanceOwner::ReportEventSpawn

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 75 · prototype

```
void IParticleEmitterInstanceOwner::ReportEventSpawn(const FName InEventName,const float InEmitterTime,const FVector InLocation,const FVector InVelocity,const TArray<class UParticleModuleEventSendToGame * > & InEventData)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380376"></a>

## IParticleEmitterInstanceOwner::ReportEventDeath

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 76 · prototype

```
void IParticleEmitterInstanceOwner::ReportEventDeath(const FName InEventName,const float InEmitterTime,const FVector InLocation,const FVector InVelocity,const TArray<class UParticleModuleEventSendToGame * > & InEventData,const float InParticleTime)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380377"></a>

## IParticleEmitterInstanceOwner::ReportEventCollision

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 77 · prototype

```
void IParticleEmitterInstanceOwner::ReportEventCollision(const FName InEventName,const float InEmitterTime,const FVector InLocation,const FVector InDirection,const FVector InVelocity,const TArray<class UParticleModuleEventSendToGame * > & InEventData,const float InParticleTime,const FVector InNormal,const float InTime,const int32 InItem,const FName InBoneName,UPhysicalMaterial * PhysMat)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380378"></a>

## IParticleEmitterInstanceOwner::ReportEventBurst

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 78 · prototype

```
void IParticleEmitterInstanceOwner::ReportEventBurst(const FName InEventName,const float InEmitterTime,const int32 ParticleCount,const FVector InLocation,const TArray<class UParticleModuleEventSendToGame * > & InEventData)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380379"></a>

## IParticleEmitterInstanceOwner::GetSpawnEvents

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 80 · prototype

```
TArrayView<FParticleEventSpawnData> IParticleEmitterInstanceOwner::GetSpawnEvents() const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380380"></a>

## IParticleEmitterInstanceOwner::GetDeathEvents

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 81 · prototype

```
TArrayView<FParticleEventDeathData> IParticleEmitterInstanceOwner::GetDeathEvents() const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380381"></a>

## IParticleEmitterInstanceOwner::GetCollisionEvents

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 82 · prototype

```
TArrayView<FParticleEventCollideData> IParticleEmitterInstanceOwner::GetCollisionEvents() const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380382"></a>

## IParticleEmitterInstanceOwner::GetBurstEvents

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 83 · prototype

```
TArrayView<FParticleEventBurstData> IParticleEmitterInstanceOwner::GetBurstEvents() const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380383"></a>

## IParticleEmitterInstanceOwner::GetKismetEvents

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 84 · prototype

```
TArrayView<FParticleEventKismetData> IParticleEmitterInstanceOwner::GetKismetEvents() const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380384"></a>

## IParticleEmitterInstanceOwner::~IParticleEmitterInstanceOwner

Source/Runtime/Engine/Public/ParticleEmitterInstanceOwner.h, строка 87 · prototype

```
IParticleEmitterInstanceOwner::~IParticleEmitterInstanceOwner()
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1380385"></a>

## FParticleEmitterBuildInfo::FParticleEmitterBuildInfo

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 212 · prototype

```
FParticleEmitterBuildInfo::FParticleEmitterBuildInfo()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341909)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1380386"></a>

## FParticleEmitterInstanceFixLayout::~FParticleEmitterInstanceFixLayout

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 218 · prototype

```
FParticleEmitterInstanceFixLayout::~FParticleEmitterInstanceFixLayout()
```

Явное объявление · строки 218–218

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1380387"></a>

## FParticleEmitterInstance::FParticleEmitterInstance

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 364 · prototype

```
FParticleEmitterInstance::FParticleEmitterInstance(IParticleEmitterInstanceOwner & InComponent)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341910)

Комментарий исходника

```
Constructor
```

<a id="sym-1380388"></a>

## FParticleEmitterInstance::~FParticleEmitterInstance

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 367 · prototype

```
FParticleEmitterInstance::~FParticleEmitterInstance()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341911)

Комментарий исходника

```
Destructor
```

<a id="sym-1380389"></a>

## FParticleEmitterInstance::PreDestructorCall

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 370 · prototype

```
void FParticleEmitterInstance::PreDestructorCall()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341912)

<a id="sym-1380390"></a>

## FParticleEmitterInstance::InitParameters

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 374 · prototype

```
void FParticleEmitterInstance::InitParameters(UParticleEmitter * InTemplate)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341913)

<a id="sym-1380391"></a>

## FParticleEmitterInstance::Init

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 375 · prototype

```
void FParticleEmitterInstance::Init()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341914)

<a id="sym-1380392"></a>

## FParticleEmitterInstance::Resize

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 384 · prototype

```
bool FParticleEmitterInstance::Resize(int32 NewMaxActiveParticles,bool bSetMaxActiveCount=true)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341916)

Комментарий исходника

```
Ensures enough memory is allocated for the requested number of particles.

@param NewMaxActiveParticles		The number of particles for which memory must be allocated.
@param bSetMaxActiveCount		If true, update the peak active particles for this LOD.
@returns bool					true if memory is allocated for at least NewMaxActiveParticles.
```

<a id="sym-1380393"></a>

## FParticleEmitterInstance::Tick

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 386 · prototype

```
void FParticleEmitterInstance::Tick(float DeltaTime,bool bSuppressSpawning)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341917)

<a id="sym-1380394"></a>

## FParticleEmitterInstance::CheckEmitterFinished

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 387 · prototype

```
void FParticleEmitterInstance::CheckEmitterFinished()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341918)

<a id="sym-1380395"></a>

## FParticleEmitterInstance::FakeBursts

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 390 · prototype

```
void FParticleEmitterInstance::FakeBursts()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341955)

Комментарий исходника

```
Advances the bursts as though they were fired with out actually firing them.
```

<a id="sym-1380396"></a>

## FParticleEmitterInstance::Tick_EmitterTimeSetup

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 400 · prototype

```
float FParticleEmitterInstance::Tick_EmitterTimeSetup(float DeltaTime,UParticleLODLevel * CurrentLODLevel)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341919)

Комментарий исходника

```
Tick sub-function that handles EmitterTime setup, looping, etc.

@param	DeltaTime			The current time slice
@param	CurrentLODLevel		The current LOD level for the instance

@return	float				The EmitterDelay
```

<a id="sym-1380397"></a>

## FParticleEmitterInstance::Tick_SpawnParticles

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 411 · prototype

```
float FParticleEmitterInstance::Tick_SpawnParticles(float DeltaTime,UParticleLODLevel * CurrentLODLevel,bool bSuppressSpawning,bool bFirstTime)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341920)

Комментарий исходника

```
Tick sub-function that handles spawning of particles

@param	DeltaTime			The current time slice
@param	CurrentLODLevel		The current LOD level for the instance
@param	bSuppressSpawning	true if spawning has been suppressed on the owning particle system component
@param	bFirstTime			true if this is the first time the instance has been ticked

@return	float				The SpawnFraction remaining
```

<a id="sym-1380398"></a>

## FParticleEmitterInstance::Tick_ModuleUpdate

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 418 · prototype

```
void FParticleEmitterInstance::Tick_ModuleUpdate(float DeltaTime,UParticleLODLevel * CurrentLODLevel)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341921)

Комментарий исходника

```
Tick sub-function that handles module updates

@param	DeltaTime			The current time slice
@param	CurrentLODLevel		The current LOD level for the instance
```

<a id="sym-1380399"></a>

## FParticleEmitterInstance::Tick_ModulePostUpdate

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 425 · prototype

```
void FParticleEmitterInstance::Tick_ModulePostUpdate(float DeltaTime,UParticleLODLevel * CurrentLODLevel)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341922)

Комментарий исходника

```
Tick sub-function that handles module post updates

@param	DeltaTime			The current time slice
@param	CurrentLODLevel		The current LOD level for the instance
```

<a id="sym-1380400"></a>

## FParticleEmitterInstance::Tick_ModuleFinalUpdate

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 432 · prototype

```
void FParticleEmitterInstance::Tick_ModuleFinalUpdate(float DeltaTime,UParticleLODLevel * CurrentLODLevel)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341923)

Комментарий исходника

```
Tick sub-function that handles module FINAL updates

@param	DeltaTime			The current time slice
@param	CurrentLODLevel		The current LOD level for the instance
```

<a id="sym-1380401"></a>

## FParticleEmitterInstance::SetCurrentLODIndex

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 440 · prototype

```
void FParticleEmitterInstance::SetCurrentLODIndex(int32 InLODIndex,bool bInFullyProcess)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341924)

Комментарий исходника

```
Set the LOD to the given index

@param	InLODIndex			The index of the LOD to set as current
@param	bInFullyProcess		If true, process burst lists, etc.
```

<a id="sym-1380402"></a>

## FParticleEmitterInstance::Rewind

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 442 · prototype

```
void FParticleEmitterInstance::Rewind()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341925)

<a id="sym-1380403"></a>

## FParticleEmitterInstance::GetBoundingBox

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 443 · prototype

```
FBox FParticleEmitterInstance::GetBoundingBox()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341926)

<a id="sym-1380404"></a>

## FParticleEmitterInstance::UpdateBoundingBox

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 444 · prototype

```
void FParticleEmitterInstance::UpdateBoundingBox(float DeltaTime)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341929)

<a id="sym-1380405"></a>

## FParticleEmitterInstance::ForceUpdateBoundingBox

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 445 · prototype

```
void FParticleEmitterInstance::ForceUpdateBoundingBox()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341930)

<a id="sym-1380406"></a>

## FParticleEmitterInstance::RequiredBytes

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 446 · prototype

```
uint32 FParticleEmitterInstance::RequiredBytes()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341931)

<a id="sym-1380407"></a>

## FParticleEmitterInstance::GetModuleDataOffset

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 448 · prototype

```
uint32 FParticleEmitterInstance::GetModuleDataOffset(UParticleModule * Module)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341932)

Комментарий исходника

```
Get offset for particle payload data for a particular module
```

<a id="sym-1380408"></a>

## FParticleEmitterInstance::GetModuleInstanceData

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 450 · prototype

```
uint8 * FParticleEmitterInstance::GetModuleInstanceData(UParticleModule * Module)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341933)

Комментарий исходника

```
Get pointer to emitter instance payload data for a particular module
```

<a id="sym-1380409"></a>

## FParticleEmitterInstance::GetModuleRandomSeedInstanceData

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 452 · prototype

```
FParticleRandomSeedInstancePayload * FParticleEmitterInstance::GetModuleRandomSeedInstanceData(UParticleModule * Module)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341934)

Комментарий исходника

```
Get pointer to emitter instance random seed payload data for a particular module
```

<a id="sym-1380410"></a>

## FParticleEmitterInstance::GetTypeDataModuleInstanceData

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 453 · prototype

```
uint8 * FParticleEmitterInstance::GetTypeDataModuleInstanceData()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341935)

<a id="sym-1380411"></a>

## FParticleEmitterInstance::CalculateParticleStride

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 454 · prototype

```
uint32 FParticleEmitterInstance::CalculateParticleStride(uint32 ParticleSize)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341936)

<a id="sym-1380412"></a>

## FParticleEmitterInstance::ResetBurstList

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 455 · prototype

```
void FParticleEmitterInstance::ResetBurstList()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341937)

<a id="sym-1380413"></a>

## FParticleEmitterInstance::GetCurrentBurstRateOffset

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 456 · prototype

```
float FParticleEmitterInstance::GetCurrentBurstRateOffset(float & DeltaTime,int32 & Burst)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341938)

<a id="sym-1380414"></a>

## FParticleEmitterInstance::ResetParticleParameters

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 457 · prototype

```
void FParticleEmitterInstance::ResetParticleParameters(float DeltaTime)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341939)

<a id="sym-1380415"></a>

## FParticleEmitterInstance::CalculateOrbitOffset

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 458 · prototype

```
void FParticleEmitterInstance::CalculateOrbitOffset(FOrbitChainModuleInstancePayload & Payload,FVector & AccumOffset,FVector & AccumRotation,FVector & AccumRotationRate,float DeltaTime,FVector & Result,FMatrix & RotationMat)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341940)

<a id="sym-1380416"></a>

## FParticleEmitterInstance::UpdateOrbitData

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 461 · prototype

```
void FParticleEmitterInstance::UpdateOrbitData(float DeltaTime)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341941)

<a id="sym-1380417"></a>

## FParticleEmitterInstance::ParticlePrefetch

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 462 · prototype

```
void FParticleEmitterInstance::ParticlePrefetch()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341942)

<a id="sym-1380418"></a>

## FParticleEmitterInstance::Spawn

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 469 · prototype

```
float FParticleEmitterInstance::Spawn(float DeltaTime)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341944)

Комментарий исходника

```
Spawn particles for this emitter instance
@param	DeltaTime		The time slice to spawn over
@return	float			The leftover fraction of spawning
```

<a id="sym-1380419"></a>

## FParticleEmitterInstance::SpawnParticles

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 481 · prototype

```
void FParticleEmitterInstance::SpawnParticles(int32 Count,float StartTime,float Increment,const FVector & InitialLocation,const FVector & InitialVelocity,struct FParticleEventInstancePayload * EventPayload)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341946)

Комментарий исходника

```
Spawn the indicated number of particles.

@param Count The number of particles to spawn.
@param StartTime			The local emitter time at which to begin spawning particles.
@param Increment			The time delta between spawned particles.
@param InitialLocation	The initial location of spawned particles.
@param InitialVelocity	The initial velocity of spawned particles.
@param EventPayload		Event generator payload if events should be triggered.
```

<a id="sym-1380420"></a>

## FParticleEmitterInstance::ForceSpawn

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 493 · prototype

```
void FParticleEmitterInstance::ForceSpawn(float DeltaTime,int32 InSpawnCount,int32 InBurstCount,FVector & InLocation,FVector & InVelocity)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341949)

Комментарий исходника

```
Spawn/burst the given particles...

@param	DeltaTime		The time slice to spawn over.
@param	InSpawnCount	The number of particles to forcibly spawn.
@param	InBurstCount	The number of particles to forcibly burst.
@param	InLocation		The location to spawn at.
@param	InVelocity		OPTIONAL velocity to have the particle inherit.
```

<a id="sym-1380421"></a>

## FParticleEmitterInstance::CheckSpawnCount

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 494 · prototype

```
void FParticleEmitterInstance::CheckSpawnCount(int32 InNewCount,int32 InMaxCount)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341943)

<a id="sym-1380422"></a>

## FParticleEmitterInstance::PreSpawn

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 503 · prototype

```
void FParticleEmitterInstance::PreSpawn(FBaseParticle * Particle,const FVector & InitialLocation,const FVector & InitialVelocity)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341950)

Комментарий исходника

```
Handle any pre-spawning actions required for particles

@param Particle			The particle being spawned.
@param InitialLocation	The initial location of the particle.
@param InitialVelocity	The initial velocity of the particle.
```

<a id="sym-1380423"></a>

## FParticleEmitterInstance::PostSpawn

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 512 · prototype

```
void FParticleEmitterInstance::PostSpawn(FBaseParticle * Particle,float InterpolationPercentage,float SpawnTime)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341952)

Комментарий исходника

```
Handle any post-spawning actions required by the instance

@param	Particle					The particle that was spawned
@param	InterpolationPercentage		The percentage of the time slice it was spawned at
@param	SpawnTIme					The time it was spawned at
```

<a id="sym-1380424"></a>

## FParticleEmitterInstance::HasCompleted

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 514 · prototype

```
bool FParticleEmitterInstance::HasCompleted()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341951)

<a id="sym-1380425"></a>

## FParticleEmitterInstance::KillParticles

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 515 · prototype

```
void FParticleEmitterInstance::KillParticles()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341953)

<a id="sym-1380426"></a>

## FParticleEmitterInstance::KillParticle

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 521 · prototype

```
void FParticleEmitterInstance::KillParticle(int32 Index)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341954)

Комментарий исходника

```
Kill the particle at the given instance

@param	Index		The index of the particle to kill.
```

<a id="sym-1380427"></a>

## FParticleEmitterInstance::KillParticlesForced

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 528 · prototype

```
void FParticleEmitterInstance::KillParticlesForced(bool bFireEvents=false)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341956)

Комментарий исходника

```
Force kill all particles in the emitter.

@param	bFireEvents		If true, fire events for the particles being killed.
```

<a id="sym-1380428"></a>

## FParticleEmitterInstance::SetHaltSpawning

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 531 · function

```
void FParticleEmitterInstance::SetHaltSpawning(bool bInHaltSpawning)
```

Выполняет присваивание bHaltSpawning из bInHaltSpawning. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 531–534

```
533 Записывает в bHaltSpawning значение bInHaltSpawning
```

<a id="sym-1380429"></a>

## FParticleEmitterInstance::SetHaltSpawningExternal

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 537 · function

```
void FParticleEmitterInstance::SetHaltSpawningExternal(bool bInHaltSpawning)
```

Выполняет присваивание bHaltSpawningExternal из bInHaltSpawning. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 537–540

```
539 Записывает в bHaltSpawningExternal значение bInHaltSpawning
```

<a id="sym-1380430"></a>

## FParticleEmitterInstance::SetFakeBurstWhenSpawningSupressed

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 542 · function

```
void FParticleEmitterInstance::SetFakeBurstWhenSpawningSupressed(bool bInFakeBurstsWhenSpawningSupressed)
```

Выполняет присваивание bFakeBurstsWhenSpawningSupressed из bInFakeBurstsWhenSpawningSupressed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 542–545

```
544 Записывает в bFakeBurstsWhenSpawningSupressed значение bInFakeBurstsWhenSpawningSupressed
```

<a id="sym-1380431"></a>

## FParticleEmitterInstance::GetOrbitPayloadOffset

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 548 · prototype

```
int32 FParticleEmitterInstance::GetOrbitPayloadOffset()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341927)

Комментарий исходника

```
Get the offset of the orbit payload.
```

<a id="sym-1380432"></a>

## FParticleEmitterInstance::GetParticleLocationWithOrbitOffset

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 551 · prototype

```
FVector FParticleEmitterInstance::GetParticleLocationWithOrbitOffset(FBaseParticle * Particle)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341928)

Комментарий исходника

```
Get the position of the particle taking orbit in to account.
```

<a id="sym-1380433"></a>

## FParticleEmitterInstance::GetParticle

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 553 · prototype

```
FBaseParticle * FParticleEmitterInstance::GetParticle(int32 Index)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341957)

<a id="sym-1380434"></a>

## FParticleEmitterInstance::GetParticleDirectIndex

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 562 · function

```
int32 FParticleEmitterInstance::GetParticleDirectIndex(int32 InIndex)
```

AST · строки 562–569

```
564 Если (InIndex < MaxActiveParticles)
566   Возвращает ParticleIndices[InIndex]
568 Возвращает -1
```

<a id="sym-1380435"></a>

## FParticleEmitterInstance::GetParticleDirect

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 577 · prototype

```
FBaseParticle * FParticleEmitterInstance::GetParticleDirect(int32 InDirectIndex)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341958)

Комментарий исходника

```
Get the particle at the given direct index

@param	InDirectIndex		The direct index of the particle of interest

@return	FBaseParticle*		The particle, if valid index was given; NULL otherwise
```

<a id="sym-1380436"></a>

## FParticleEmitterInstance::SetupEmitterDuration

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 582 · prototype

```
void FParticleEmitterInstance::SetupEmitterDuration()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341959)

Комментарий исходника

```
Calculates the emitter duration for the instance.
```

<a id="sym-1380437"></a>

## FParticleEmitterInstance::HasActiveParticles

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 589 · function

```
bool FParticleEmitterInstance::HasActiveParticles()
```

Результат определяет оператор > для левого операнда ActiveParticles и правого операнда 0.

AST · строки 589–592

```
591 Возвращает ActiveParticles > 0
```

<a id="sym-1380438"></a>

## FParticleEmitterInstance::IsDynamicDataRequired

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 599 · prototype

```
bool FParticleEmitterInstance::IsDynamicDataRequired(UParticleLODLevel * CurrentLODLevel)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341960)

Комментарий исходника

```
Checks some common values for GetDynamicData validity

@return	bool		true if GetDynamicData should continue, false if it should return NULL
```

<a id="sym-1380439"></a>

## FParticleEmitterInstance::GetDynamicData

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 604 · function

```
FDynamicEmitterDataBase * FParticleEmitterInstance::GetDynamicData(bool bSelected,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 604–607

```
606 Возвращает NULL
```

<a id="sym-1380440"></a>

## FParticleEmitterInstance::GetReplayData

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 614 · function

```
FDynamicEmitterReplayDataBase * FParticleEmitterInstance::GetReplayData()
```

AST · строки 614–617

```
616 Возвращает NULL
```

<a id="sym-1380441"></a>

## FParticleEmitterInstance::GetAllocatedSize

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 625 · function

```
void FParticleEmitterInstance::GetAllocatedSize(int32 & OutNum,int32 & OutMax)
```

AST · строки 625–629

```
627 Записывает в OutNum значение 0
628 Записывает в OutMax значение 0
```

<a id="sym-1380442"></a>

## FParticleEmitterInstance::GetResourceSizeEx

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 632 · function

```
void FParticleEmitterInstance::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 632–634

```
633 Пустое тело функции.
```

<a id="sym-1380443"></a>

## FParticleEmitterInstance::ProcessParticleEvents

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 639 · prototype

```
void FParticleEmitterInstance::ProcessParticleEvents(float DeltaTime,bool bSuppressSpawning)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341961)

Комментарий исходника

```
Process received events.
```

<a id="sym-1380444"></a>

## FParticleEmitterInstance::OnDeactivateSystem

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 644 · function

```
void FParticleEmitterInstance::OnDeactivateSystem()
```

AST · строки 644–646

```
645 Пустое тело функции.
```

<a id="sym-1380445"></a>

## FParticleEmitterInstance::GetMeshRotationOffset

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 651 · function

```
int32 FParticleEmitterInstance::GetMeshRotationOffset() const
```

AST · строки 651–654

```
653 Возвращает 0
```

<a id="sym-1380446"></a>

## FParticleEmitterInstance::IsMeshRotationActive

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 659 · function

```
bool FParticleEmitterInstance::IsMeshRotationActive() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 659–662

```
661 Возвращает false
```

<a id="sym-1380447"></a>

## FParticleEmitterInstance::SetMeshMaterials

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 668 · function

```
void FParticleEmitterInstance::SetMeshMaterials(const TArray<UMaterialInterface * > & InMaterials)
```

AST · строки 668–670

```
669 Пустое тело функции.
```

<a id="sym-1380448"></a>

## FParticleEmitterInstance::GatherMaterialRelevance

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 678 · prototype

```
void FParticleEmitterInstance::GatherMaterialRelevance(FMaterialRelevance * OutMaterialRelevance,const UParticleLODLevel * LODLevel,ERHIFeatureLevel::Type InFeatureLevel) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341963)

Комментарий исходника

```
Gathers material relevance flags for this emitter instance.
@param OutMaterialRelevance - Pointer to where material relevance flags will be stored.
@param LODLevel - The LOD level for which to compute material relevance flags.
```

<a id="sym-1380449"></a>

## FParticleEmitterInstance::GatherMaterialRelevance

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 679 · prototype

```
void FParticleEmitterInstance::GatherMaterialRelevance(FMaterialRelevance * OutMaterialRelevance,const UParticleLODLevel * LODLevel,EShaderPlatform InShaderPlatform) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341964)

<a id="sym-1380450"></a>

## FParticleEmitterInstance::OnEmitterInstanceKilled

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 684 · function

```
void FParticleEmitterInstance::OnEmitterInstanceKilled(FParticleEmitterInstance * Instance)
```

AST · строки 684–687

```
685 Пустое тело функции.
```

<a id="sym-1380451"></a>

## FParticleEmitterInstance::SetBeamEndPoint

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 690 · function

```
void FParticleEmitterInstance::SetBeamEndPoint(FVector NewEndPoint)
```

Границы Ctags · строки 690–690

```
690 Пустое тело функции.
```

<a id="sym-1380452"></a>

## FParticleEmitterInstance::SetBeamSourcePoint

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 691 · function

```
void FParticleEmitterInstance::SetBeamSourcePoint(FVector NewSourcePoint,int32 SourceIndex)
```

Границы Ctags · строки 691–691

```
691 Пустое тело функции.
```

<a id="sym-1380453"></a>

## FParticleEmitterInstance::SetBeamSourceTangent

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 692 · function

```
void FParticleEmitterInstance::SetBeamSourceTangent(FVector NewTangentPoint,int32 SourceIndex)
```

Границы Ctags · строки 692–692

```
692 Пустое тело функции.
```

<a id="sym-1380454"></a>

## FParticleEmitterInstance::SetBeamSourceStrength

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 693 · function

```
void FParticleEmitterInstance::SetBeamSourceStrength(float NewSourceStrength,int32 SourceIndex)
```

Границы Ctags · строки 693–693

```
693 Пустое тело функции.
```

<a id="sym-1380455"></a>

## FParticleEmitterInstance::SetBeamTargetPoint

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 694 · function

```
void FParticleEmitterInstance::SetBeamTargetPoint(FVector NewTargetPoint,int32 TargetIndex)
```

Границы Ctags · строки 694–694

```
694 Пустое тело функции.
```

<a id="sym-1380456"></a>

## FParticleEmitterInstance::SetBeamTargetTangent

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 695 · function

```
void FParticleEmitterInstance::SetBeamTargetTangent(FVector NewTangentPoint,int32 TargetIndex)
```

Границы Ctags · строки 695–695

```
695 Пустое тело функции.
```

<a id="sym-1380457"></a>

## FParticleEmitterInstance::SetBeamTargetStrength

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 696 · function

```
void FParticleEmitterInstance::SetBeamTargetStrength(float NewTargetStrength,int32 TargetIndex)
```

Границы Ctags · строки 696–696

```
696 Пустое тело функции.
```

<a id="sym-1380458"></a>

## FParticleEmitterInstance::GetBeamEndPoint

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 699 · function

```
bool FParticleEmitterInstance::GetBeamEndPoint(FVector & OutEndPoint) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 699–699

```
699 Возвращает false
```

<a id="sym-1380459"></a>

## FParticleEmitterInstance::GetBeamSourcePoint

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 700 · function

```
bool FParticleEmitterInstance::GetBeamSourcePoint(int32 SourceIndex,FVector & OutSourcePoint) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 700–700

```
700 Возвращает false
```

<a id="sym-1380460"></a>

## FParticleEmitterInstance::GetBeamSourceTangent

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 701 · function

```
bool FParticleEmitterInstance::GetBeamSourceTangent(int32 SourceIndex,FVector & OutTangentPoint) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 701–701

```
701 Возвращает false
```

<a id="sym-1380461"></a>

## FParticleEmitterInstance::GetBeamSourceStrength

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 702 · function

```
bool FParticleEmitterInstance::GetBeamSourceStrength(int32 SourceIndex,float & OutSourceStrength) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 702–702

```
702 Возвращает false
```

<a id="sym-1380462"></a>

## FParticleEmitterInstance::GetBeamTargetPoint

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 703 · function

```
bool FParticleEmitterInstance::GetBeamTargetPoint(int32 TargetIndex,FVector & OutTargetPoint) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 703–703

```
703 Возвращает false
```

<a id="sym-1380463"></a>

## FParticleEmitterInstance::GetBeamTargetTangent

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 704 · function

```
bool FParticleEmitterInstance::GetBeamTargetTangent(int32 TargetIndex,FVector & OutTangentPoint) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 704–704

```
704 Возвращает false
```

<a id="sym-1380464"></a>

## FParticleEmitterInstance::GetBeamTargetStrength

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 705 · function

```
bool FParticleEmitterInstance::GetBeamTargetStrength(int32 TargetIndex,float & OutTargetStrength) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 705–705

```
705 Возвращает false
```

<a id="sym-1380465"></a>

## FParticleEmitterInstance::ApplyWorldOffset

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 708 · prototype

```
void FParticleEmitterInstance::ApplyWorldOffset(FVector InOffset,bool bWorldShift)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341965)

Комментарий исходника

```
Called on world origin changes
```

<a id="sym-1380466"></a>

## FParticleEmitterInstance::IsTrailEmitter

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 710 · function

```
bool FParticleEmitterInstance::IsTrailEmitter() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 710–710

```
710 Возвращает false
```

<a id="sym-1380467"></a>

## FParticleEmitterInstance::BeginTrail

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 715 · function

```
void FParticleEmitterInstance::BeginTrail()
```

AST · строки 715–715

```
715 Пустое тело функции.
```

<a id="sym-1380468"></a>

## FParticleEmitterInstance::EndTrail

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 720 · function

```
void FParticleEmitterInstance::EndTrail()
```

AST · строки 720–720

```
720 Пустое тело функции.
```

<a id="sym-1380469"></a>

## FParticleEmitterInstance::SetTrailSourceData

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 730 · function

```
void FParticleEmitterInstance::SetTrailSourceData(FName InFirstSocketName,FName InSecondSocketName,ETrailWidthMode InWidthMode,float InWidth)
```

AST · строки 730–730

```
730 Пустое тело функции.
```

<a id="sym-1380470"></a>

## FParticleEmitterInstance::Tick_MaterialOverrides

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 736 · prototype

```
void FParticleEmitterInstance::Tick_MaterialOverrides(int32 EmitterIndex)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341966)

Комментарий исходника

```
Ticks the emitter's material overrides.
@return True if there were material overrides. Otherwise revert to default behaviour.
```

<a id="sym-1380471"></a>

## FParticleEmitterInstance::UseLocalSpace

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 741 · prototype

```
bool FParticleEmitterInstance::UseLocalSpace()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341967)

Комментарий исходника

```
True if this emitter emits in local space
```

<a id="sym-1380472"></a>

## FParticleEmitterInstance::GetScreenAlignmentAndScale

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 746 · prototype

```
void FParticleEmitterInstance::GetScreenAlignmentAndScale(int32 & OutScreenAlign,FVector & OutScale)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341968)

Комментарий исходника

```
returns the screen alignment and scale of the component.
```

<a id="sym-1380473"></a>

## FParticleEmitterInstance::FillReplayData

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 757 · prototype

```
bool FParticleEmitterInstance::FillReplayData(FDynamicEmitterReplayDataBase & OutData)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341962)

Комментарий исходника

```
Captures dynamic replay data for this particle system.

@param	OutData		[Out] Data will be copied here

@return Returns true if successful
```

<a id="sym-1380474"></a>

## FParticleEmitterInstance::UpdateTransforms

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 762 · prototype

```
void FParticleEmitterInstance::UpdateTransforms()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341915)

Комментарий исходника

```
Updates all internal transforms.
```

<a id="sym-1380475"></a>

## FParticleEmitterInstance::GetCurrentLODLevelChecked

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 767 · prototype

```
class:UParticleLODLevel * FParticleEmitterInstance::GetCurrentLODLevelChecked()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341948)

Комментарий исходника

```
Retrieves the current LOD level and asserts that it is valid.
```

<a id="sym-1380476"></a>

## FParticleEmitterInstance::GetCurrentMaterial

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 772 · prototype

```
UMaterialInterface * FParticleEmitterInstance::GetCurrentMaterial()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341976)

Комментарий исходника

```
Get the current material to render with.
```

<a id="sym-1380477"></a>

## FParticleEmitterInstance::FixupParticleIndices

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 778 · prototype

```
void FParticleEmitterInstance::FixupParticleIndices()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341945)

Комментарий исходника

```
Fixup particle indices to only have valid entries.
```

<a id="sym-1380478"></a>

## FScopeCycleCounterEmitter::FScopeCycleCounterEmitter

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 789 · function

```
FScopeCycleCounterEmitter::FScopeCycleCounterEmitter(const T * Object)
```

AST · строки 789–799

```
791 Если (Object)
793   Объявляет — TStatId SpriteStatId = Object->SpriteTemplate->GetStatID();
794   Если (FThreadStats::IsCollectingData(SpriteStatId))
796     Вызывает Start(SpriteStatId)
```

<a id="sym-1380479"></a>

## FScopeCycleCounterEmitter::FScopeCycleCounterEmitter

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 804 · function

```
FScopeCycleCounterEmitter::FScopeCycleCounterEmitter(const T * Object,TStatId OtherStat)
```

AST · строки 804–814

```
806 Если (FThreadStats::IsCollectingData(OtherStat) && Object)
808   Объявляет — TStatId StatId = Object->SpriteTemplate->GetStatID();
809   Если (!StatId.IsNone())
811     Вызывает Start(StatId)
```

<a id="sym-1380480"></a>

## FScopeCycleCounterEmitter::~FScopeCycleCounterEmitter

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 818 · function

```
FScopeCycleCounterEmitter::~FScopeCycleCounterEmitter()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 818–821

```
820 Вызывает Stop()
```

<a id="sym-1380481"></a>

## FScopeCycleCounterEmitter::FScopeCycleCounterEmitter

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 826 · function

```
FScopeCycleCounterEmitter::FScopeCycleCounterEmitter(const FParticleEmitterInstance * Object)
```

AST · строки 826–828

```
827 Пустое тело функции.
```

<a id="sym-1380482"></a>

## FScopeCycleCounterEmitter::FScopeCycleCounterEmitter

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 829 · function

```
FScopeCycleCounterEmitter::FScopeCycleCounterEmitter(const FParticleEmitterInstance * Object,TStatId OtherStat)
```

AST · строки 829–831

```
830 Пустое тело функции.
```

<a id="sym-1380483"></a>

## FParticleSpriteEmitterInstance::FParticleSpriteEmitterInstance

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 841 · prototype

```
FParticleSpriteEmitterInstance::FParticleSpriteEmitterInstance(IParticleEmitterInstanceOwner & InComponent)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341969)

Комментарий исходника

```
Constructor
```

<a id="sym-1380484"></a>

## FParticleSpriteEmitterInstance::~FParticleSpriteEmitterInstance

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 844 · prototype

```
FParticleSpriteEmitterInstance::~FParticleSpriteEmitterInstance()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341970)

Комментарий исходника

```
Destructor
```

<a id="sym-1380485"></a>

## FParticleSpriteEmitterInstance::GetDynamicData

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 849 · prototype

```
FDynamicEmitterDataBase * FParticleSpriteEmitterInstance::GetDynamicData(bool bSelected,ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341971)

Комментарий исходника

```
Retrieves the dynamic data for the emitter
```

<a id="sym-1380486"></a>

## FParticleSpriteEmitterInstance::GetReplayData

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 856 · prototype

```
FDynamicEmitterReplayDataBase * FParticleSpriteEmitterInstance::GetReplayData()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341972)

Комментарий исходника

```
Retrieves replay data for the emitter

@return	The replay data, or NULL on failure
```

<a id="sym-1380487"></a>

## FParticleSpriteEmitterInstance::GetAllocatedSize

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 864 · prototype

```
void FParticleSpriteEmitterInstance::GetAllocatedSize(int32 & OutNum,int32 & OutMax)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341973)

Комментарий исходника

```
Retrieve the allocated size of this instance.

@param	OutNum			The size of this instance
@param	OutMax			The maximum size of this instance
```

<a id="sym-1380488"></a>

## FParticleSpriteEmitterInstance::GetResourceSizeEx

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 872 · prototype

```
void FParticleSpriteEmitterInstance::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341974)

Комментарий исходника

```
Returns the size of the object/ resource for display to artists/ LDs in the Editor.

@param	Mode	Specifies which resource size should be displayed. ( see EResourceSizeMode::Type )
@return  Size of resource as to be displayed to artists/ LDs in the Editor.
```

<a id="sym-1380489"></a>

## FParticleSpriteEmitterInstance::FillReplayData

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 883 · prototype

```
bool FParticleSpriteEmitterInstance::FillReplayData(FDynamicEmitterReplayDataBase & OutData)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341975)

Комментарий исходника

```
Captures dynamic replay data for this particle system.

@param	OutData		[Out] Data will be copied here

@return Returns true if successful
```

<a id="sym-1380490"></a>

## FParticleMeshEmitterInstance::FParticleMeshEmitterInstance

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 901 · prototype

```
FParticleMeshEmitterInstance::FParticleMeshEmitterInstance(IParticleEmitterInstanceOwner & InComponent)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341977)

Комментарий исходника

```
Constructor
```

<a id="sym-1380491"></a>

## FParticleMeshEmitterInstance::InitParameters

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 903 · prototype

```
void FParticleMeshEmitterInstance::InitParameters(UParticleEmitter * InTemplate)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341978)

<a id="sym-1380492"></a>

## FParticleMeshEmitterInstance::Init

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 904 · prototype

```
void FParticleMeshEmitterInstance::Init()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341979)

<a id="sym-1380493"></a>

## FParticleMeshEmitterInstance::Resize

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 905 · prototype

```
bool FParticleMeshEmitterInstance::Resize(int32 NewMaxActiveParticles,bool bSetMaxActiveCount=true)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341980)

<a id="sym-1380494"></a>

## FParticleMeshEmitterInstance::Tick

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 906 · prototype

```
void FParticleMeshEmitterInstance::Tick(float DeltaTime,bool bSuppressSpawning)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341981)

<a id="sym-1380495"></a>

## FParticleMeshEmitterInstance::UpdateBoundingBox

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 907 · prototype

```
void FParticleMeshEmitterInstance::UpdateBoundingBox(float DeltaTime)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341983)

<a id="sym-1380496"></a>

## FParticleMeshEmitterInstance::RequiredBytes

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 908 · prototype

```
uint32 FParticleMeshEmitterInstance::RequiredBytes()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341984)

<a id="sym-1380497"></a>

## FParticleMeshEmitterInstance::PostSpawn

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 909 · prototype

```
void FParticleMeshEmitterInstance::PostSpawn(FBaseParticle * Particle,float InterpolationPercentage,float SpawnTime)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341985)

<a id="sym-1380498"></a>

## FParticleMeshEmitterInstance::GetDynamicData

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 910 · prototype

```
FDynamicEmitterDataBase * FParticleMeshEmitterInstance::GetDynamicData(bool bSelected,ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341987)

<a id="sym-1380499"></a>

## FParticleMeshEmitterInstance::IsDynamicDataRequired

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 911 · prototype

```
bool FParticleMeshEmitterInstance::IsDynamicDataRequired(UParticleLODLevel * CurrentLODLevel)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341986)

<a id="sym-1380500"></a>

## FParticleMeshEmitterInstance::Tick_MaterialOverrides

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 913 · prototype

```
void FParticleMeshEmitterInstance::Tick_MaterialOverrides(int32 EmitterIndex)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341982)

<a id="sym-1380501"></a>

## FParticleMeshEmitterInstance::GetReplayData

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 920 · prototype

```
FDynamicEmitterReplayDataBase * FParticleMeshEmitterInstance::GetReplayData()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341988)

Комментарий исходника

```
Retrieves replay data for the emitter

@return	The replay data, or NULL on failure
```

<a id="sym-1380502"></a>

## FParticleMeshEmitterInstance::GetAllocatedSize

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 928 · prototype

```
void FParticleMeshEmitterInstance::GetAllocatedSize(int32 & OutNum,int32 & OutMax)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341989)

Комментарий исходника

```
Retrieve the allocated size of this instance.

@param	OutNum			The size of this instance
@param	OutMax			The maximum size of this instance
```

<a id="sym-1380503"></a>

## FParticleMeshEmitterInstance::GetResourceSizeEx

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 936 · prototype

```
void FParticleMeshEmitterInstance::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341990)

Комментарий исходника

```
Returns the size of the object/ resource for display to artists/ LDs in the Editor.

@param	Mode	Specifies which resource size should be displayed. ( see EResourceSizeMode::Type )
@return  Size of resource as to be displayed to artists/ LDs in the Editor.
```

<a id="sym-1380504"></a>

## FParticleMeshEmitterInstance::GetMeshRotationOffset

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 941 · function

```
int32 FParticleMeshEmitterInstance::GetMeshRotationOffset() const
```

AST · строки 941–944

```
943 Возвращает MeshRotationOffset
```

<a id="sym-1380505"></a>

## FParticleMeshEmitterInstance::IsMeshRotationActive

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 949 · function

```
bool FParticleMeshEmitterInstance::IsMeshRotationActive() const
```

AST · строки 949–952

```
951 Возвращает MeshRotationActive
```

<a id="sym-1380506"></a>

## FParticleMeshEmitterInstance::SetMeshMaterials

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 958 · prototype

```
void FParticleMeshEmitterInstance::SetMeshMaterials(const TArray<UMaterialInterface * > & InMaterials)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341991)

Комментарий исходника

```
Sets the materials with which mesh particles should be rendered.
@param InMaterials - The materials.
```

<a id="sym-1380507"></a>

## FParticleMeshEmitterInstance::GatherMaterialRelevance

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 966 · prototype

```
void FParticleMeshEmitterInstance::GatherMaterialRelevance(FMaterialRelevance * OutMaterialRelevance,const UParticleLODLevel * LODLevel,ERHIFeatureLevel::Type InFeatureLevel) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341992)

Комментарий исходника

```
Gathers material relevance flags for this emitter instance.
@param OutMaterialRelevance - Pointer to where material relevance flags will be stored.
@param LODLevel - The LOD level for which to compute material relevance flags.
```

<a id="sym-1380508"></a>

## FParticleMeshEmitterInstance::GatherMaterialRelevance

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 967 · prototype

```
void FParticleMeshEmitterInstance::GatherMaterialRelevance(FMaterialRelevance * OutMaterialRelevance,const UParticleLODLevel * LODLevel,EShaderPlatform InShaderPlatform) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341993)

<a id="sym-1380509"></a>

## FParticleMeshEmitterInstance::GetMeshMaterials

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 973 · prototype

```
void FParticleMeshEmitterInstance::GetMeshMaterials(TArray<UMaterialInterface *,TInlineAllocator<2>> & OutMaterials,const UParticleLODLevel * LODLevel,ERHIFeatureLevel::Type InFeatureLevel,bool bLogWarnings=false) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341994)

Комментарий исходника

```
Gets the materials applied to each section of a mesh.
```

<a id="sym-1380510"></a>

## FParticleMeshEmitterInstance::GetMeshMaterials

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 974 · prototype

```
void FParticleMeshEmitterInstance::GetMeshMaterials(TArray<UMaterialInterface *,TInlineAllocator<2>> & OutMaterials,const UParticleLODLevel * LODLevel,bool bLogWarnings=false) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341995)

<a id="sym-1380511"></a>

## FParticleMeshEmitterInstance::FillReplayData

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 985 · prototype

```
bool FParticleMeshEmitterInstance::FillReplayData(FDynamicEmitterReplayDataBase & OutData)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341996)

Комментарий исходника

```
Captures dynamic replay data for this particle system.

@param	OutData		[Out] Data will be copied here

@return Returns true if successful
```

<a id="sym-1380512"></a>

## FParticleBeam2EmitterInstance::FParticleBeam2EmitterInstance

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1047 · prototype

```
FParticleBeam2EmitterInstance::FParticleBeam2EmitterInstance(IParticleEmitterInstanceOwner & InComponent)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341619)

Комментарий исходника

```
Constructor
```

<a id="sym-1380513"></a>

## FParticleBeam2EmitterInstance::~FParticleBeam2EmitterInstance

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1050 · prototype

```
FParticleBeam2EmitterInstance::~FParticleBeam2EmitterInstance()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341620)

Комментарий исходника

```
Destructor
```

<a id="sym-1380514"></a>

## FParticleBeam2EmitterInstance::SetBeamEndPoint

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1053 · prototype

```
void FParticleBeam2EmitterInstance::SetBeamEndPoint(FVector NewEndPoint)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341621)

Комментарий исходника

```
Beam interface.
```

<a id="sym-1380515"></a>

## FParticleBeam2EmitterInstance::SetBeamSourcePoint

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1054 · prototype

```
void FParticleBeam2EmitterInstance::SetBeamSourcePoint(FVector NewSourcePoint,int32 SourceIndex)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341622)

<a id="sym-1380516"></a>

## FParticleBeam2EmitterInstance::SetBeamSourceTangent

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1055 · prototype

```
void FParticleBeam2EmitterInstance::SetBeamSourceTangent(FVector NewTangentPoint,int32 SourceIndex)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341623)

<a id="sym-1380517"></a>

## FParticleBeam2EmitterInstance::SetBeamSourceStrength

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1056 · prototype

```
void FParticleBeam2EmitterInstance::SetBeamSourceStrength(float NewSourceStrength,int32 SourceIndex)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341624)

<a id="sym-1380518"></a>

## FParticleBeam2EmitterInstance::SetBeamTargetPoint

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1057 · prototype

```
void FParticleBeam2EmitterInstance::SetBeamTargetPoint(FVector NewTargetPoint,int32 TargetIndex)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341625)

<a id="sym-1380519"></a>

## FParticleBeam2EmitterInstance::SetBeamTargetTangent

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1058 · prototype

```
void FParticleBeam2EmitterInstance::SetBeamTargetTangent(FVector NewTangentPoint,int32 TargetIndex)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341626)

<a id="sym-1380520"></a>

## FParticleBeam2EmitterInstance::SetBeamTargetStrength

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1059 · prototype

```
void FParticleBeam2EmitterInstance::SetBeamTargetStrength(float NewTargetStrength,int32 TargetIndex)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341627)

<a id="sym-1380521"></a>

## FParticleBeam2EmitterInstance::ApplyWorldOffset

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1060 · prototype

```
void FParticleBeam2EmitterInstance::ApplyWorldOffset(FVector InOffset,bool bWorldShift)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341635)

<a id="sym-1380522"></a>

## FParticleBeam2EmitterInstance::GetBeamEndPoint

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1062 · prototype

```
bool FParticleBeam2EmitterInstance::GetBeamEndPoint(FVector & OutEndPoint) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341628)

<a id="sym-1380523"></a>

## FParticleBeam2EmitterInstance::GetBeamSourcePoint

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1063 · prototype

```
bool FParticleBeam2EmitterInstance::GetBeamSourcePoint(int32 SourceIndex,FVector & OutSourcePoint) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341629)

<a id="sym-1380524"></a>

## FParticleBeam2EmitterInstance::GetBeamSourceTangent

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1064 · prototype

```
bool FParticleBeam2EmitterInstance::GetBeamSourceTangent(int32 SourceIndex,FVector & OutTangentPoint) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341630)

<a id="sym-1380525"></a>

## FParticleBeam2EmitterInstance::GetBeamSourceStrength

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1065 · prototype

```
bool FParticleBeam2EmitterInstance::GetBeamSourceStrength(int32 SourceIndex,float & OutSourceStrength) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341631)

<a id="sym-1380526"></a>

## FParticleBeam2EmitterInstance::GetBeamTargetPoint

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1066 · prototype

```
bool FParticleBeam2EmitterInstance::GetBeamTargetPoint(int32 TargetIndex,FVector & OutTargetPoint) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341632)

<a id="sym-1380527"></a>

## FParticleBeam2EmitterInstance::GetBeamTargetTangent

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1067 · prototype

```
bool FParticleBeam2EmitterInstance::GetBeamTargetTangent(int32 TargetIndex,FVector & OutTangentPoint) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341633)

<a id="sym-1380528"></a>

## FParticleBeam2EmitterInstance::GetBeamTargetStrength

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1068 · prototype

```
bool FParticleBeam2EmitterInstance::GetBeamTargetStrength(int32 TargetIndex,float & OutTargetStrength) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341634)

<a id="sym-1380529"></a>

## FParticleBeam2EmitterInstance::InitParameters

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1070 · prototype

```
void FParticleBeam2EmitterInstance::InitParameters(UParticleEmitter * InTemplate)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341636)

<a id="sym-1380530"></a>

## FParticleBeam2EmitterInstance::Init

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1071 · prototype

```
void FParticleBeam2EmitterInstance::Init()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341637)

<a id="sym-1380531"></a>

## FParticleBeam2EmitterInstance::Tick

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1072 · prototype

```
void FParticleBeam2EmitterInstance::Tick(float DeltaTime,bool bSuppressSpawning)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341638)

<a id="sym-1380532"></a>

## FParticleBeam2EmitterInstance::Tick_ModulePostUpdate

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1079 · prototype

```
void FParticleBeam2EmitterInstance::Tick_ModulePostUpdate(float DeltaTime,UParticleLODLevel * CurrentLODLevel)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341639)

Комментарий исходника

```
Tick sub-function that handles module post updates

@param	DeltaTime			The current time slice
@param	CurrentLODLevel		The current LOD level for the instance
```

<a id="sym-1380533"></a>

## FParticleBeam2EmitterInstance::SetCurrentLODIndex

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1087 · prototype

```
void FParticleBeam2EmitterInstance::SetCurrentLODIndex(int32 InLODIndex,bool bInFullyProcess)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341640)

Комментарий исходника

```
Set the LOD to the given index

@param	InLODIndex			The index of the LOD to set as current
@param	bInFullyProcess		If true, process burst lists, etc.
```

<a id="sym-1380534"></a>

## FParticleBeam2EmitterInstance::PostSpawn

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1096 · prototype

```
void FParticleBeam2EmitterInstance::PostSpawn(FBaseParticle * Particle,float InterpolationPercentage,float SpawnTime)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341645)

Комментарий исходника

```
Handle any post-spawning actions required by the instance

@param	Particle					The particle that was spawned
@param	InterpolationPercentage		The percentage of the time slice it was spawned at
@param	SpawnTIme					The time it was spawned at
```

<a id="sym-1380535"></a>

## FParticleBeam2EmitterInstance::UpdateBoundingBox

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1098 · prototype

```
void FParticleBeam2EmitterInstance::UpdateBoundingBox(float DeltaTime)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341641)

<a id="sym-1380536"></a>

## FParticleBeam2EmitterInstance::ForceUpdateBoundingBox

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1099 · prototype

```
void FParticleBeam2EmitterInstance::ForceUpdateBoundingBox()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341642)

<a id="sym-1380537"></a>

## FParticleBeam2EmitterInstance::RequiredBytes

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1100 · prototype

```
uint32 FParticleBeam2EmitterInstance::RequiredBytes()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341643)

<a id="sym-1380538"></a>

## FParticleBeam2EmitterInstance::SpawnBeamParticles

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1101 · prototype

```
float FParticleBeam2EmitterInstance::SpawnBeamParticles(float OldLeftover,float Rate,float DeltaTime,int32 Burst=0,float BurstTime=0.0f)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341644)

<a id="sym-1380539"></a>

## FParticleBeam2EmitterInstance::KillParticles

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1102 · prototype

```
void FParticleBeam2EmitterInstance::KillParticles()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341646)

<a id="sym-1380540"></a>

## FParticleBeam2EmitterInstance::SetupBeamModifierModulesOffsets

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1107 · prototype

```
void FParticleBeam2EmitterInstance::SetupBeamModifierModulesOffsets()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341647)

Комментарий исходника

```
Setup the offsets to the BeamModifier modules...
This must be done after the base Init call as that inserts modules into the offset map.
```

<a id="sym-1380541"></a>

## FParticleBeam2EmitterInstance::ResolveSource

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1108 · prototype

```
void FParticleBeam2EmitterInstance::ResolveSource()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341648)

<a id="sym-1380542"></a>

## FParticleBeam2EmitterInstance::ResolveTarget

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1109 · prototype

```
void FParticleBeam2EmitterInstance::ResolveTarget()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341649)

<a id="sym-1380543"></a>

## FParticleBeam2EmitterInstance::DetermineVertexAndTriangleCount

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1110 · prototype

```
void FParticleBeam2EmitterInstance::DetermineVertexAndTriangleCount()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341650)

<a id="sym-1380544"></a>

## FParticleBeam2EmitterInstance::GetDynamicData

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1115 · prototype

```
FDynamicEmitterDataBase * FParticleBeam2EmitterInstance::GetDynamicData(bool bSelected,ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341651)

Комментарий исходника

```
Retrieves the dynamic data for the emitter
```

<a id="sym-1380545"></a>

## FParticleBeam2EmitterInstance::GetReplayData

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1122 · prototype

```
FDynamicEmitterReplayDataBase * FParticleBeam2EmitterInstance::GetReplayData()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341652)

Комментарий исходника

```
Retrieves replay data for the emitter

@return	The replay data, or NULL on failure
```

<a id="sym-1380546"></a>

## FParticleBeam2EmitterInstance::GetAllocatedSize

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1130 · prototype

```
void FParticleBeam2EmitterInstance::GetAllocatedSize(int32 & OutNum,int32 & OutMax)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341653)

Комментарий исходника

```
Retrieve the allocated size of this instance.

@param	OutNum			The size of this instance
@param	OutMax			The maximum size of this instance
```

<a id="sym-1380547"></a>

## FParticleBeam2EmitterInstance::GetResourceSizeEx

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1138 · prototype

```
void FParticleBeam2EmitterInstance::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341654)

Комментарий исходника

```
Returns the size of the object/ resource for display to artists/ LDs in the Editor.

@param	Mode	Specifies which resource size should be displayed. ( see EResourceSizeMode::Type )
@return	Size of resource as to be displayed to artists/ LDs in the Editor.
```

<a id="sym-1380548"></a>

## FParticleBeam2EmitterInstance::OnEmitterInstanceKilled

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1143 · function

```
void FParticleBeam2EmitterInstance::OnEmitterInstanceKilled(FParticleEmitterInstance * Instance)
```

AST · строки 1143–1153

```
1145 Если (SourceEmitter == Instance)
1147   Записывает в SourceEmitter значение NULL
1149 Если (TargetEmitter == Instance)
1151   Записывает в TargetEmitter значение NULL
```

<a id="sym-1380549"></a>

## FParticleBeam2EmitterInstance::GetCurrentMaterial

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1159 · prototype

```
UMaterialInterface * FParticleBeam2EmitterInstance::GetCurrentMaterial()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341656)

Комментарий исходника

```
Get the current material to render with.
```

<a id="sym-1380550"></a>

## FParticleBeam2EmitterInstance::FillReplayData

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1168 · prototype

```
bool FParticleBeam2EmitterInstance::FillReplayData(FDynamicEmitterReplayDataBase & OutData)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341655)

Комментарий исходника

```
Captures dynamic replay data for this particle system.

@param	OutData		[Out] Data will be copied here

@return Returns true if successful
```

<a id="sym-1380551"></a>

## FParticleTrailsEmitterInstance_Base::SetStartIndex

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1216 · function

```
void FParticleTrailsEmitterInstance_Base::SetStartIndex(int32 TrailIndex,int32 ParticleIndex)
```

AST · строки 1216–1224

```
1218 Записывает в CurrentStartIndices[TrailIndex] значение ParticleIndex
1219 Если (CurrentEndIndices[TrailIndex] == ParticleIndex)
1221   Записывает в CurrentEndIndices[TrailIndex] значение INDEX_NONE
1223 Вызывает CheckIndices(TrailIndex)
```

<a id="sym-1380552"></a>

## FParticleTrailsEmitterInstance_Base::GetTrailStart

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1226 · function

```
void FParticleTrailsEmitterInstance_Base::GetTrailStart(const int32 TrailIdx,int32 & OutStartIndex,TrailDataType * & OutTrailData,FBaseParticle * & OutParticle)
```

AST · строки 1226–1240

```
1228 Если (TrailIdx != INDEX_NONE)
1230   Записывает в OutStartIndex значение CurrentStartIndices[TrailIdx]
1231   Если (OutStartIndex != INDEX_NONE)
1233     Вызывает DECLARE_PARTICLE_PTR(CheckParticle, ParticleData + ParticleStride * OutStartIndex)
1234     Объявляет — TrailDataType* CheckTrailData = ((TrailDataType*)((uint8*)CheckParticle + TypeDataOffset));
1235     Вызывает check(TRAIL_EMITTER_IS_START(CheckTrailData->Flags))
1236     Записывает в OutTrailData значение CheckTrailData
1237     Записывает в OutParticle значение CheckParticle
```

<a id="sym-1380553"></a>

## FParticleTrailsEmitterInstance_Base::GetTrailEnd

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1242 · function

```
void FParticleTrailsEmitterInstance_Base::GetTrailEnd(const int32 TrailIdx,int32 & OutEndIndex,TrailDataType * & OutTrailData,FBaseParticle * & OutParticle)
```

AST · строки 1242–1256

```
1244 Если (TrailIdx != INDEX_NONE)
1246   Записывает в OutEndIndex значение CurrentEndIndices[TrailIdx]
1247   Если (OutEndIndex != INDEX_NONE)
1249     Вызывает DECLARE_PARTICLE_PTR(CheckParticle, ParticleData + ParticleStride * OutEndIndex)
1250     Объявляет — TrailDataType* CheckTrailData = ((TrailDataType*)((uint8*)CheckParticle + TypeDataOffset));
1251     Вызывает check(TRAIL_EMITTER_IS_END(CheckTrailData->Flags))
1252     Записывает в OutTrailData значение CheckTrailData
1253     Записывает в OutParticle значение CheckParticle
```

<a id="sym-1380554"></a>

## FParticleTrailsEmitterInstance_Base::SetEndIndex

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1259 · function

```
void FParticleTrailsEmitterInstance_Base::SetEndIndex(int32 TrailIndex,int32 ParticleIndex)
```

AST · строки 1259–1267

```
1261 Записывает в CurrentEndIndices[TrailIndex] значение ParticleIndex
1262 Если (CurrentStartIndices[TrailIndex] == ParticleIndex)
1264   Записывает в CurrentStartIndices[TrailIndex] значение INDEX_NONE
1266 Вызывает CheckIndices(TrailIndex)
```

<a id="sym-1380555"></a>

## FParticleTrailsEmitterInstance_Base::SetDeadIndex

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1269 · function

```
void FParticleTrailsEmitterInstance_Base::SetDeadIndex(int32 TrailIndex,int32 ParticleIndex)
```

AST · строки 1269–1281

```
1271 Если (CurrentStartIndices[TrailIndex] == ParticleIndex)
1273   Записывает в CurrentStartIndices[TrailIndex] значение INDEX_NONE
1276 Если (CurrentEndIndices[TrailIndex] == ParticleIndex)
1278   Записывает в CurrentEndIndices[TrailIndex] значение INDEX_NONE
1280 Вызывает CheckIndices(TrailIndex)
```

<a id="sym-1380556"></a>

## FParticleTrailsEmitterInstance_Base::ClearIndices

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1283 · function

```
void FParticleTrailsEmitterInstance_Base::ClearIndices(int32 TrailIndex,int32 ParticleIndex)
```

AST · строки 1283–1287

```
1285 Вызывает SetDeadIndex(TrailIndex, ParticleIndex)
1286 Вызывает CheckIndices(TrailIndex)
```

<a id="sym-1380557"></a>

## FParticleTrailsEmitterInstance_Base::CheckIndices

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1289 · function

```
void FParticleTrailsEmitterInstance_Base::CheckIndices(int32 TrailIdx)
```

AST · строки 1289–1306

```
1291 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1292   Если (CurrentEndIndices[TrailIdx] != INDEX_NONE)
1294     Вызывает DECLARE_PARTICLE_PTR(EndParticle, ParticleData + ParticleStride * CurrentEndIndices[TrailIdx])
1295     Объявляет — FTrailsBaseTypeDataPayload* EndTrailData = ((FTrailsBaseTypeDataPayload*)((uint8*)EndParticle + TypeDataOffset));
1296     Вызывает check(TRAIL_EMITTER_IS_END(EndTrailData->Flags))
1299   Если (CurrentStartIndices[TrailIdx] != INDEX_NONE)
1301     Вызывает DECLARE_PARTICLE_PTR(StartParticle, ParticleData + ParticleStride * CurrentStartIndices[TrailIdx])
1302     Объявляет — FTrailsBaseTypeDataPayload* StartTrailData = ((FTrailsBaseTypeDataPayload*)((uint8*)StartParticle + TypeDataOffset));
1303     Вызывает check(TRAIL_EMITTER_IS_START(StartTrailData->Flags))
```

<a id="sym-1380558"></a>

## FParticleTrailsEmitterInstance_Base::CheckAllIndices

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1308 · function

```
void FParticleTrailsEmitterInstance_Base::CheckAllIndices()
```

AST · строки 1308–1328

```
1310 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1311   Цикл — for (uint32 TrailIdx = 0; TrailIdx < 128; TrailIdx++)
1313     Если (CurrentEndIndices[TrailIdx] != INDEX_NONE)
1315       Вызывает DECLARE_PARTICLE_PTR(EndParticle, ParticleData + ParticleStride * CurrentEndIndices[TrailIdx])
1316       Объявляет — FRibbonTypeDataPayload* EndTrailData = ((FRibbonTypeDataPayload*)((uint8*)EndParticle + TypeDataOffset));
1317       Вызывает check(TRAIL_EMITTER_IS_END(EndTrailData->Flags))
1320     Если (CurrentStartIndices[TrailIdx] != INDEX_NONE)
1322       Вызывает DECLARE_PARTICLE_PTR(StartParticle, ParticleData + ParticleStride * CurrentStartIndices[TrailIdx])
1323       Объявляет — FRibbonTypeDataPayload* StartTrailData = ((FRibbonTypeDataPayload*)((uint8*)StartParticle + TypeDataOffset));
1324       Вызывает check(TRAIL_EMITTER_IS_START(StartTrailData->Flags))
```

<a id="sym-1380559"></a>

## FParticleTrailsEmitterInstance_Base::GetTrailStart

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1332 · function

```
void FParticleTrailsEmitterInstance_Base::GetTrailStart(const int32 TrailIdx,int32 & OutStartIndex,TrailDataType * & OutTrailData,FBaseParticle * & OutParticle)
```

AST · строки 1332–1350

```
1334 Цикл — for (int32 FindTrailIdx = 0; FindTrailIdx < ActiveParticles; FindTrailIdx++)
1336   Объявляет — int32 CheckIndex = ParticleIndices[FindTrailIdx];
1337   Вызывает DECLARE_PARTICLE_PTR(CheckParticle, ParticleData + ParticleStride * CheckIndex)
1338   Объявляет — TrailDataType* CheckTrailData = ((TrailDataType*)((uint8*)CheckParticle + TypeDataOffset));
1339   Если (TRAIL_EMITTER_IS_START(CheckTrailData->Flags))
1341     Если (CheckTrailData->TrailIndex == TrailIdx)
1343       Записывает в OutStartIndex значение CheckIndex
1344       Записывает в OutParticle значение CheckParticle
1345       Записывает в OutTrailData значение CheckTrailData
1346       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1380560"></a>

## FParticleTrailsEmitterInstance_Base::GetTrailEnd

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1351 · function

```
void FParticleTrailsEmitterInstance_Base::GetTrailEnd(const int32 TrailIdx,int32 & OutEndIndex,TrailDataType * & OutTrailData,FBaseParticle * & OutParticle)
```

AST · строки 1351–1369

```
1353 Цикл — for (int32 FindTrailIdx = 0; FindTrailIdx < ActiveParticles; FindTrailIdx++)
1355   Объявляет — int32 CheckIndex = ParticleIndices[FindTrailIdx];
1356   Вызывает DECLARE_PARTICLE_PTR(CheckParticle, ParticleData + ParticleStride * CheckIndex)
1357   Объявляет — TrailDataType* CheckTrailData = ((TrailDataType*)((uint8*)CheckParticle + TypeDataOffset));
1358   Если (TRAIL_EMITTER_IS_END(CheckTrailData->Flags))
1360     Если (CheckTrailData->TrailIndex == TrailIdx)
1362       Записывает в OutEndIndex значение CheckIndex
1363       Записывает в OutParticle значение CheckParticle
1364       Записывает в OutTrailData значение CheckTrailData
1365       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1380561"></a>

## FParticleTrailsEmitterInstance_Base::SetStartIndex

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1370 · function

```
void FParticleTrailsEmitterInstance_Base::SetStartIndex(int32 TrailIndex,int32 ParticleIndex)
```

AST · строки 1370–1370

```
1370 Пустое тело функции.
```

<a id="sym-1380562"></a>

## FParticleTrailsEmitterInstance_Base::SetEndIndex

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1371 · function

```
void FParticleTrailsEmitterInstance_Base::SetEndIndex(int32 TrailIndex,int32 ParticleIndex)
```

AST · строки 1371–1371

```
1371 Пустое тело функции.
```

<a id="sym-1380563"></a>

## FParticleTrailsEmitterInstance_Base::SetDeadIndex

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1372 · function

```
void FParticleTrailsEmitterInstance_Base::SetDeadIndex(int32 TrailIndex,int32 ParticleIndex)
```

AST · строки 1372–1372

```
1372 Пустое тело функции.
```

<a id="sym-1380564"></a>

## FParticleTrailsEmitterInstance_Base::ClearIndices

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1373 · function

```
void FParticleTrailsEmitterInstance_Base::ClearIndices(int32 TrailIndex,int32 ParticleIndex)
```

AST · строки 1373–1373

```
1373 Пустое тело функции.
```

<a id="sym-1380565"></a>

## FParticleTrailsEmitterInstance_Base::CheckIndices

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1374 · function

```
void FParticleTrailsEmitterInstance_Base::CheckIndices(int32 TrailIdx)
```

AST · строки 1374–1374

```
1374 Пустое тело функции.
```

<a id="sym-1380566"></a>

## FParticleTrailsEmitterInstance_Base::CheckAllIndices

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1375 · function

```
void FParticleTrailsEmitterInstance_Base::CheckAllIndices()
```

AST · строки 1375–1375

```
1375 Пустое тело функции.
```

<a id="sym-1380567"></a>

## FParticleTrailsEmitterInstance_Base::DumpCircularTrailsSpam

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1379 · prototype

```
void FParticleTrailsEmitterInstance_Base::DumpCircularTrailsSpam()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343503)

<a id="sym-1380568"></a>

## FParticleTrailsEmitterInstance_Base::CheckForCircularTrail

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1381 · function

```
bool FParticleTrailsEmitterInstance_Base::CheckForCircularTrail(FBaseParticle * StartParticle,FBaseParticle * CheckParticle)
```

AST · строки 1381–1389

```
1383 Если (StartParticle == CheckParticle)
1385   Вызывает DumpCircularTrailsSpam()
1386   Возвращает true
1388 Возвращает false
```

<a id="sym-1380569"></a>

## FParticleTrailsEmitterInstance_Base::CheckForCircularTrail

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1391 · function

```
bool FParticleTrailsEmitterInstance_Base::CheckForCircularTrail(FBaseParticle * StartParticle,FBaseParticle * CheckParticle)
```

Результат определяет оператор == для левого операнда StartParticle и правого операнда CheckParticle.

AST · строки 1391–1391

```
1391 Возвращает StartParticle == CheckParticle
```

<a id="sym-1380570"></a>

## FParticleTrailsEmitterInstance_Base::FParticleTrailsEmitterInstance_Base

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1395 · function

```
FParticleTrailsEmitterInstance_Base::FParticleTrailsEmitterInstance_Base(IParticleEmitterInstanceOwner & InComponent)
```

AST · строки 1395–1419

```
1395 Инициализирует — : FParticleEmitterInstance(InComponent) , VertexCount(0) , TriangleCount(0) , TrailCount(0) , MaxTrailCount(0) , RunningTime(0.0f) , LastTickTime(0.0f) , bDeadTrailsOnDeactivate(false) , bFirstUpdate(true) , bEnableInactiveTimeTracking(false)
1407 Вызывает TrailSpawnTimes.Empty()
1408 Вызывает LastSpawnTime.Empty()
1409 Вызывает SourceDistanceTraveled.Empty()
1410 Вызывает TiledUDistanceTraveled.Empty()
1412 Цикл — for (int32 TrailIdx = 0; TrailIdx < 128; TrailIdx++)
1414   Ветка препроцессора — #if ENABLE_TRAILS_START_END_INDEX_OPTIMIZATION
1415     Записывает в CurrentStartIndices[TrailIdx] значение INDEX_NONE
1416     Записывает в CurrentEndIndices[TrailIdx] значение INDEX_NONE
```

<a id="sym-1380571"></a>

## FParticleTrailsEmitterInstance_Base::~FParticleTrailsEmitterInstance_Base

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1422 · prototype

```
FParticleTrailsEmitterInstance_Base::~FParticleTrailsEmitterInstance_Base()
```

Явное объявление · строки 1422–1422

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1380572"></a>

## FParticleTrailsEmitterInstance_Base::Init

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1424 · prototype

```
void FParticleTrailsEmitterInstance_Base::Init()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343440)

<a id="sym-1380573"></a>

## FParticleTrailsEmitterInstance_Base::InitParameters

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1425 · prototype

```
void FParticleTrailsEmitterInstance_Base::InitParameters(UParticleEmitter * InTemplate)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343441)

<a id="sym-1380574"></a>

## FParticleTrailsEmitterInstance_Base::Tick

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1426 · prototype

```
void FParticleTrailsEmitterInstance_Base::Tick(float DeltaTime,bool bSuppressSpawning)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343442)

<a id="sym-1380575"></a>

## FParticleTrailsEmitterInstance_Base::AddParticleHelper

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1428 · prototype

```
bool FParticleTrailsEmitterInstance_Base::AddParticleHelper(int32 InTrailIdx,int32 StartParticleIndex,FTrailsBaseTypeDataPayload * StartTrailData,int32 ParticleIndex,FTrailsBaseTypeDataPayload * TrailData)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343458)

<a id="sym-1380576"></a>

## FParticleTrailsEmitterInstance_Base::Tick_RecalculateTangents

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1438 · prototype

```
void FParticleTrailsEmitterInstance_Base::Tick_RecalculateTangents(float DeltaTime,UParticleLODLevel * CurrentLODLevel)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343443)

Комментарий исходника

```
Tick sub-function that handles recalculation of tangents

@param	DeltaTime			The current time slice
@param	CurrentLODLevel		The current LOD level for the instance
```

<a id="sym-1380577"></a>

## FParticleTrailsEmitterInstance_Base::UpdateBoundingBox

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1439 · prototype

```
void FParticleTrailsEmitterInstance_Base::UpdateBoundingBox(float DeltaTime)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343444)

<a id="sym-1380578"></a>

## FParticleTrailsEmitterInstance_Base::ForceUpdateBoundingBox

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1440 · prototype

```
void FParticleTrailsEmitterInstance_Base::ForceUpdateBoundingBox()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343445)

<a id="sym-1380579"></a>

## FParticleTrailsEmitterInstance_Base::KillParticles

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1441 · prototype

```
void FParticleTrailsEmitterInstance_Base::KillParticles()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343447)

<a id="sym-1380580"></a>

## FParticleTrailsEmitterInstance_Base::KillParticles

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1449 · prototype

```
void FParticleTrailsEmitterInstance_Base::KillParticles(int32 InTrailIdx,int32 InKillCount)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343448)

Комментарий исходника

```
Kill the given number of particles from the end of the trail.

@param	InTrailIdx		The trail to kill particles in.
@param	InKillCount		The number of particles to kill off.
```

<a id="sym-1380581"></a>

## FParticleTrailsEmitterInstance_Base::SetupTrailModules

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1451 · function

```
void FParticleTrailsEmitterInstance_Base::SetupTrailModules()
```

Границы Ctags · строки 1451–1451

```
1451 Пустое тело функции.
```

<a id="sym-1380582"></a>

## FParticleTrailsEmitterInstance_Base::UpdateSourceData

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1452 · prototype

```
void FParticleTrailsEmitterInstance_Base::UpdateSourceData(float DeltaTime,bool bFirstTime)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343446)

<a id="sym-1380583"></a>

## FParticleTrailsEmitterInstance_Base::OnDeactivateSystem

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1459 · prototype

```
void FParticleTrailsEmitterInstance_Base::OnDeactivateSystem()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343449)

Комментарий исходника

```
Called when the particle system is deactivating...
```

<a id="sym-1380584"></a>

## FParticleTrailsEmitterInstance_Base::GetCurrentMaterial

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1465 · prototype

```
UMaterialInterface * FParticleTrailsEmitterInstance_Base::GetCurrentMaterial()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343451)

Комментарий исходника

```
Get the current material to render with.
```

<a id="sym-1380585"></a>

## FParticleTrailsEmitterInstance_Base::GetParticleInTrail

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1494 · prototype

```
bool FParticleTrailsEmitterInstance_Base::GetParticleInTrail(bool bSkipStartingParticle,FBaseParticle * InStartingFromParticle,FTrailsBaseTypeDataPayload * InStartingTrailData,EGetTrailDirection InGetDirection,EGetTrailParticleOption InGetOption,FBaseParticle * & OutParticle,FTrailsBaseTypeDataPayload * & OutTrailData)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343450)

Комментарий исходника

```
Retrieve the particle in the trail that meets the given criteria

@param	bSkipStartingParticle		If true, don't check the starting particle for meeting the criteria
@param	InStartingFromParticle		The starting point for the search.
@param	InStartingTrailData			The trail data for the starting point.
@param	InGetDirection				Direction to search the trail.
@param	InGetOption					Options for defining the type of particle.
@param	OutParticle					The particle that meets the criteria.
@param	OutTrailData				The trail data of the particle that meets the criteria.

@return	bool						true if found, false if not.
```

<a id="sym-1380586"></a>

## FParticleTrailsEmitterInstance_Base::PrintParticleData

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1504 · function

```
void FParticleTrailsEmitterInstance_Base::PrintParticleData(FBaseParticle * Particle,FTrailsBaseTypeDataPayload * TrailData,int32 CurrentIndex,int32 TrailIndex)
```

AST · строки 1504–1504

```
1504 Пустое тело функции.
```

<a id="sym-1380587"></a>

## FParticleTrailsEmitterInstance_Base::PrintAllActiveParticles

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1506 · function

```
void FParticleTrailsEmitterInstance_Base::PrintAllActiveParticles()
```

AST · строки 1506–1506

```
1506 Пустое тело функции.
```

<a id="sym-1380588"></a>

## FParticleTrailsEmitterInstance_Base::PrintTrails

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1508 · function

```
void FParticleTrailsEmitterInstance_Base::PrintTrails()
```

AST · строки 1508–1508

```
1508 Пустое тело функции.
```

<a id="sym-1380589"></a>

## FParticleRibbonEmitterInstance::FParticleRibbonEmitterInstance

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1571 · prototype

```
FParticleRibbonEmitterInstance::FParticleRibbonEmitterInstance(IParticleEmitterInstanceOwner & InComponent)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343452)

Комментарий исходника

```
Constructor
```

<a id="sym-1380590"></a>

## FParticleRibbonEmitterInstance::~FParticleRibbonEmitterInstance

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1574 · prototype

```
FParticleRibbonEmitterInstance::~FParticleRibbonEmitterInstance()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343453)

Комментарий исходника

```
Destructor
```

<a id="sym-1380591"></a>

## FParticleRibbonEmitterInstance::InitParameters

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1576 · prototype

```
void FParticleRibbonEmitterInstance::InitParameters(UParticleEmitter * InTemplate)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343454)

<a id="sym-1380592"></a>

## FParticleRibbonEmitterInstance::Tick_RecalculateTangents

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1584 · prototype

```
void FParticleRibbonEmitterInstance::Tick_RecalculateTangents(float DeltaTime,UParticleLODLevel * CurrentLODLevel)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343456)

Комментарий исходника

```
Tick sub-function that handles recalculation of tangents

@param	DeltaTime			The current time slice
@param	CurrentLODLevel		The current LOD level for the instance
```

<a id="sym-1380593"></a>

## FParticleRibbonEmitterInstance::GetSpawnPerUnitAmount

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1586 · prototype

```
bool FParticleRibbonEmitterInstance::GetSpawnPerUnitAmount(float DeltaTime,int32 InTrailIdx,int32 & OutCount,float & OutRate)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343457)

<a id="sym-1380594"></a>

## FParticleRibbonEmitterInstance::GetParticleLifetimeAndSize

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1597 · prototype

```
void FParticleRibbonEmitterInstance::GetParticleLifetimeAndSize(int32 InTrailIdx,const FBaseParticle * InParticle,bool bInNoLivingParticles,float & OutOneOverMaxLifetime,float & OutSize)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343459)

Комментарий исходника

```
Get the lifetime and size for a particle being added to the given trail

@param	InTrailIdx				The index of the trail the particle is being added to
@param	InParticle				The particle that is being added
@param	bInNoLivingParticles	true if there are no particles in the trail, false if there already are
@param	OutOneOverMaxLifetime	The OneOverMaxLifetime value to use for the particle
@param	OutSize					The Size value to use for the particle
```

<a id="sym-1380595"></a>

## FParticleRibbonEmitterInstance::Spawn

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1604 · prototype

```
float FParticleRibbonEmitterInstance::Spawn(float DeltaTime)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343460)

Комментарий исходника

```
Spawn particles for this emitter instance
@param	DeltaTime		The time slice to spawn over
@return	float			The leftover fraction of spawning
```

<a id="sym-1380596"></a>

## FParticleRibbonEmitterInstance::Spawn_Source

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1613 · prototype

```
bool FParticleRibbonEmitterInstance::Spawn_Source(float DeltaTime)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343461)

Комментарий исходника

```
Spawn source-based ribbon particles.

@param	DeltaTime			The current time slice

@return	bool				true if SpawnRate should be processed.
```

<a id="sym-1380597"></a>

## FParticleRibbonEmitterInstance::Spawn_RateAndBurst

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1621 · prototype

```
float FParticleRibbonEmitterInstance::Spawn_RateAndBurst(float DeltaTime)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343462)

Комментарий исходника

```
Spawn ribbon particles from SpawnRate and Burst settings.

@param	DeltaimTime			The current time slice

@return	float				The spawnfraction left over from this time slice
```

<a id="sym-1380598"></a>

## FParticleRibbonEmitterInstance::SetupTrailModules

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1623 · prototype

```
void FParticleRibbonEmitterInstance::SetupTrailModules()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343463)

<a id="sym-1380599"></a>

## FParticleRibbonEmitterInstance::ResolveSource

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1624 · prototype

```
void FParticleRibbonEmitterInstance::ResolveSource()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343464)

<a id="sym-1380600"></a>

## FParticleRibbonEmitterInstance::UpdateSourceData

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1625 · prototype

```
void FParticleRibbonEmitterInstance::UpdateSourceData(float DeltaTime,bool bFirstTime)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343465)

<a id="sym-1380601"></a>

## FParticleRibbonEmitterInstance::ResolveSourcePoint

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1628 · prototype

```
bool FParticleRibbonEmitterInstance::ResolveSourcePoint(int32 InTrailIdx,FVector & OutPosition,FQuat & OutRotation,FVector & OutUp,FVector & OutTangent,float & OutTangentStrength)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343466)

Комментарий исходника

```
Update the start particles of the trail, if needed
virtual void UpdateStartParticles(float DeltaTime, bool bFirstTime);
```

<a id="sym-1380602"></a>

## FParticleRibbonEmitterInstance::DetermineVertexAndTriangleCount

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1631 · prototype

```
void FParticleRibbonEmitterInstance::DetermineVertexAndTriangleCount()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343467)

Комментарий исходника

```
Determine the number of vertices and triangles in each trail
```

<a id="sym-1380603"></a>

## FParticleRibbonEmitterInstance::IsDynamicDataRequired

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1638 · prototype

```
bool FParticleRibbonEmitterInstance::IsDynamicDataRequired(UParticleLODLevel * CurrentLODLevel)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343468)

Комментарий исходника

```
Checks some common values for GetDynamicData validity

@return	bool		true if GetDynamicData should continue, false if it should return NULL
```

<a id="sym-1380604"></a>

## FParticleRibbonEmitterInstance::GetDynamicData

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1643 · prototype

```
FDynamicEmitterDataBase * FParticleRibbonEmitterInstance::GetDynamicData(bool bSelected,ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343469)

Комментарий исходника

```
Retrieves the dynamic data for the emitter
```

<a id="sym-1380605"></a>

## FParticleRibbonEmitterInstance::GetReplayData

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1650 · prototype

```
FDynamicEmitterReplayDataBase * FParticleRibbonEmitterInstance::GetReplayData()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343470)

Комментарий исходника

```
Retrieves replay data for the emitter

@return	The replay data, or NULL on failure
```

<a id="sym-1380606"></a>

## FParticleRibbonEmitterInstance::GetAllocatedSize

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1658 · prototype

```
void FParticleRibbonEmitterInstance::GetAllocatedSize(int32 & OutNum,int32 & OutMax)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343471)

Комментарий исходника

```
Retrieve the allocated size of this instance.

@param	OutNum			The size of this instance
@param	OutMax			The maximum size of this instance
```

<a id="sym-1380607"></a>

## FParticleRibbonEmitterInstance::GetResourceSizeEx

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1666 · prototype

```
void FParticleRibbonEmitterInstance::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343472)

Комментарий исходника

```
Returns the size of the object/ resource for display to artists/ LDs in the Editor.

@param	Mode	Specifies which resource size should be displayed. ( see EResourceSizeMode::Type )
@return  Size of resource as to be displayed to artists/ LDs in the Editor.
```

<a id="sym-1380608"></a>

## FParticleRibbonEmitterInstance::OnEmitterInstanceKilled

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1671 · function

```
void FParticleRibbonEmitterInstance::OnEmitterInstanceKilled(FParticleEmitterInstance * Instance)
```

AST · строки 1671–1677

```
1673 Если (SourceEmitter == Instance)
1675   Записывает в SourceEmitter значение NULL
```

<a id="sym-1380609"></a>

## FParticleRibbonEmitterInstance::ApplyWorldOffset

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1680 · prototype

```
void FParticleRibbonEmitterInstance::ApplyWorldOffset(FVector InOffset,bool bWorldShift)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343474)

Комментарий исходника

```
Called on world origin changes
```

<a id="sym-1380610"></a>

## FParticleRibbonEmitterInstance::FillReplayData

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1691 · prototype

```
bool FParticleRibbonEmitterInstance::FillReplayData(FDynamicEmitterReplayDataBase & OutData)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343473)

Комментарий исходника

```
Captures dynamic replay data for this particle system.

@param	OutData		[Out] Data will be copied here

@return Returns true if successful
```

<a id="sym-1380611"></a>

## FParticleAnimTrailEmitterInstance::FParticleAnimTrailEmitterInstance

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1753 · prototype

```
FParticleAnimTrailEmitterInstance::FParticleAnimTrailEmitterInstance(IParticleEmitterInstanceOwner & InComponent)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343475)

Комментарий исходника

```
Constructor
```

<a id="sym-1380612"></a>

## FParticleAnimTrailEmitterInstance::~FParticleAnimTrailEmitterInstance

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1756 · prototype

```
FParticleAnimTrailEmitterInstance::~FParticleAnimTrailEmitterInstance()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343476)

Комментарий исходника

```
Destructor
```

<a id="sym-1380613"></a>

## FParticleAnimTrailEmitterInstance::InitParameters

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1758 · prototype

```
void FParticleAnimTrailEmitterInstance::InitParameters(UParticleEmitter * InTemplate)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343477)

<a id="sym-1380614"></a>

## FParticleAnimTrailEmitterInstance::RecalculateTangentAndInterpolationParam

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1770 · prototype

```
void FParticleAnimTrailEmitterInstance::RecalculateTangentAndInterpolationParam(FBaseParticle * PrevParticle,FAnimTrailTypeDataPayload * PrevTrailData,FBaseParticle * CurrParticle,FAnimTrailTypeDataPayload * CurrTrailData,FBaseParticle * NextParticle,FAnimTrailTypeDataPayload * NextTrailData)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343478)

Комментарий исходника

```
Helper function for recalculating tangents and the spline interpolation parameter...

@param	PrevParticle		The previous particle in the trail
@param	PrevTrailData		The payload of the previous particle in the trail
@param	CurrParticle		The current particle in the trail
@param	CurrTrailData		The payload of the current particle in the trail
@param	NextParticle		The next particle in the trail
@param	NextTrailData		The payload of the next particle in the trail
```

<a id="sym-1380615"></a>

## FParticleAnimTrailEmitterInstance::Tick_RecalculateTangents

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1781 · prototype

```
void FParticleAnimTrailEmitterInstance::Tick_RecalculateTangents(float DeltaTime,UParticleLODLevel * CurrentLODLevel)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343479)

Комментарий исходника

```
Tick sub-function that handles recalculation of tangents

@param	DeltaTime			The current time slice
@param	CurrentLODLevel		The current LOD level for the instance
```

<a id="sym-1380616"></a>

## FParticleAnimTrailEmitterInstance::GetSpawnPerUnitAmount

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1783 · prototype

```
bool FParticleAnimTrailEmitterInstance::GetSpawnPerUnitAmount(float DeltaTime,int32 InTrailIdx,int32 & OutCount,float & OutRate)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343480)

<a id="sym-1380617"></a>

## FParticleAnimTrailEmitterInstance::Spawn

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1790 · prototype

```
float FParticleAnimTrailEmitterInstance::Spawn(float DeltaTime)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343483)

Комментарий исходника

```
Spawn particles for this emitter instance
@param	DeltaTime		The time slice to spawn over
@return	float			The leftover fraction of spawning
```

<a id="sym-1380618"></a>

## FParticleAnimTrailEmitterInstance::SetupTrailModules

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1792 · prototype

```
void FParticleAnimTrailEmitterInstance::SetupTrailModules()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343484)

<a id="sym-1380619"></a>

## FParticleAnimTrailEmitterInstance::ResolveSource

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1793 · prototype

```
void FParticleAnimTrailEmitterInstance::ResolveSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-1380620"></a>

## FParticleAnimTrailEmitterInstance::UpdateSourceData

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1794 · prototype

```
void FParticleAnimTrailEmitterInstance::UpdateSourceData(float DeltaTime,bool bFirstTime)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343485)

<a id="sym-1380621"></a>

## FParticleAnimTrailEmitterInstance::UpdateBoundingBox

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1796 · prototype

```
void FParticleAnimTrailEmitterInstance::UpdateBoundingBox(float DeltaTime)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343486)

<a id="sym-1380622"></a>

## FParticleAnimTrailEmitterInstance::ForceUpdateBoundingBox

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1797 · prototype

```
void FParticleAnimTrailEmitterInstance::ForceUpdateBoundingBox()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343487)

<a id="sym-1380623"></a>

## FParticleAnimTrailEmitterInstance::DetermineVertexAndTriangleCount

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1800 · prototype

```
void FParticleAnimTrailEmitterInstance::DetermineVertexAndTriangleCount()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343488)

Комментарий исходника

```
Determine the number of vertices and triangles in each trail
```

<a id="sym-1380624"></a>

## FParticleAnimTrailEmitterInstance::HasCompleted

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1802 · prototype

```
bool FParticleAnimTrailEmitterInstance::HasCompleted()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343489)

<a id="sym-1380625"></a>

## FParticleAnimTrailEmitterInstance::GetDynamicData

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1806 · prototype

```
FDynamicEmitterDataBase * FParticleAnimTrailEmitterInstance::GetDynamicData(bool bSelected,ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343490)

Комментарий исходника

```
Retrieves the dynamic data for the emitter
```

<a id="sym-1380626"></a>

## FParticleAnimTrailEmitterInstance::GetReplayData

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1813 · prototype

```
FDynamicEmitterReplayDataBase * FParticleAnimTrailEmitterInstance::GetReplayData()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343491)

Комментарий исходника

```
Retrieves replay data for the emitter

@return	The replay data, or NULL on failure
```

<a id="sym-1380627"></a>

## FParticleAnimTrailEmitterInstance::GetAllocatedSize

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1821 · prototype

```
void FParticleAnimTrailEmitterInstance::GetAllocatedSize(int32 & OutNum,int32 & OutMax)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343492)

Комментарий исходника

```
Retrieve the allocated size of this instance.

@param	OutNum			The size of this instance
@param	OutMax			The maximum size of this instance
```

<a id="sym-1380628"></a>

## FParticleAnimTrailEmitterInstance::GetResourceSizeEx

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1829 · prototype

```
void FParticleAnimTrailEmitterInstance::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343493)

Комментарий исходника

```
Returns the size of the object/ resource for display to artists/ LDs in the Editor.

@param	Mode	Specifies which resource size should be displayed. ( see EResourceSizeMode::Type )
@return  Size of resource as to be displayed to artists/ LDs in the Editor.
```

<a id="sym-1380629"></a>

## FParticleAnimTrailEmitterInstance::IsTrailEmitter

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1831 · function

```
bool FParticleAnimTrailEmitterInstance::IsTrailEmitter() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1831–1831

```
1831 Возвращает true
```

<a id="sym-1380630"></a>

## FParticleAnimTrailEmitterInstance::BeginTrail

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1836 · prototype

```
void FParticleAnimTrailEmitterInstance::BeginTrail()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343494)

Комментарий исходника

```
Begins the trail.
```

<a id="sym-1380631"></a>

## FParticleAnimTrailEmitterInstance::EndTrail

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1841 · prototype

```
void FParticleAnimTrailEmitterInstance::EndTrail()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343495)

Комментарий исходника

```
Ends the trail.
```

<a id="sym-1380632"></a>

## FParticleAnimTrailEmitterInstance::SetTrailSourceData

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1851 · prototype

```
void FParticleAnimTrailEmitterInstance::SetTrailSourceData(FName InFirstSocketName,FName InSecondSocketName,ETrailWidthMode InWidthMode,float InWidth)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343496)

Комментарий исходника

```
Sets the date that defines this trail.

@param	InFirstSocketName	The name of the first socket for the trail.
@param	InSecondSocketName	The name of the second socket for the trail.
@param	InWidthMode			How the width value is applied to the trail.
@param	InWidth				The width of the trail.
```

<a id="sym-1380633"></a>

## FParticleAnimTrailEmitterInstance::IsTrailActive

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1853 · prototype

```
bool FParticleAnimTrailEmitterInstance::IsTrailActive() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343497)

<a id="sym-1380634"></a>

## FParticleAnimTrailEmitterInstance::SetTrailDebugData

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1864 · prototype

```
void FParticleAnimTrailEmitterInstance::SetTrailDebugData(bool bInRenderGeometry,bool bInRenderSpawnPoints,bool bInRenderTessellation,bool bInRenderTangents)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343498)

Комментарий исходника

```
Sets various debug variables for trails.

@param	bRenderGeometry		When true, the trails geometry is rendered.
@param	bRenderSpawnPoints	When true, the trails spawn points are rendered.
@param	bRenderTessellation	When true, the trails tessellated points are rendered.
@param	bRenderTangents		When true, the trails tangents are rendered.
```

<a id="sym-1380635"></a>

## FParticleAnimTrailEmitterInstance::FillReplayData

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1876 · prototype

```
bool FParticleAnimTrailEmitterInstance::FillReplayData(FDynamicEmitterReplayDataBase & OutData)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343499)

Комментарий исходника

```
Captures dynamic replay data for this particle system.

@param	OutData		[Out] Data will be copied here

@return Returns true if successful
```

<a id="sym-1380636"></a>

## FParticleAnimTrailEmitterInstance::SpawnParticle

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1883 · prototype

```
void FParticleAnimTrailEmitterInstance::SpawnParticle(int32 & StartParticleIndex,const struct FAnimTrailParticleSpawnParams & Params)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343482)

Комментарий исходника

```
Helper to spawn a trail particle during SpawnParticles(). 
@param	StartParticleIndex	Index of the particle at the start of the trail. Is altered in the function.
@param	Params			Various parameters for spawning.
```

<a id="sym-1380637"></a>

## FParticleAnimTrailEmitterInstance::PrintParticleData

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1886 · prototype

```
void FParticleAnimTrailEmitterInstance::PrintParticleData(FBaseParticle * Particle,FTrailsBaseTypeDataPayload * TrailData,int32 CurrentIndex,int32 TrailIndex)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343500)

Комментарий исходника

```
Prints out info for a single particle.
```

<a id="sym-1380638"></a>

## FParticleAnimTrailEmitterInstance::PrintAllActiveParticles

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1888 · prototype

```
void FParticleAnimTrailEmitterInstance::PrintAllActiveParticles()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343501)

Комментарий исходника

```
Prints out info for all active particles.
```

<a id="sym-1380639"></a>

## FParticleAnimTrailEmitterInstance::PrintTrails

Source/Runtime/Engine/Public/ParticleEmitterInstances.h, строка 1890 · prototype

```
void FParticleAnimTrailEmitterInstance::PrintTrails()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343502)

Комментарий исходника

```
Traverses all trails and prints out debugging info.
```

<a id="sym-1380640"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/ParticleHelper.h, строка 38 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogParticles,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1380641"></a>

## Particle_SetColorFromVector

Source/Runtime/Engine/Public/ParticleHelper.h, строка 126 · function

```
void Particle_SetColorFromVector(const FVector3f & InColorVec,const float InAlpha,FLinearColor & OutColor)
```

AST · строки 126–132

```
128 Записывает в OutColor.R значение InColorVec.X
129 Записывает в OutColor.G значение InColorVec.Y
130 Записывает в OutColor.B значение InColorVec.Z
131 Записывает в OutColor.A значение InAlpha
```

<a id="sym-1380642"></a>

## FBeamParticleModifierPayloadData::UpdatePosition

Source/Runtime/Engine/Public/ParticleHelper.h, строка 697 · function

```
void FBeamParticleModifierPayloadData::UpdatePosition(FVector & Value)
```

AST · строки 697–710

```
699 Если (bModifyPosition == true)
701   Если (bScalePosition == false)
703     Обновляет Value операцией += с Position
705   Иначе
707     Обновляет Value операцией *= с Position
```

<a id="sym-1380643"></a>

## FBeamParticleModifierPayloadData::UpdateTangent

Source/Runtime/Engine/Public/ParticleHelper.h, строка 712 · function

```
void FBeamParticleModifierPayloadData::UpdateTangent(FVector & Value,bool bAbsolute)
```

AST · строки 712–737

```
714 Если (bModifyTangent == true)
716   Объявляет — FVector ModTangent;
717   Если (bAbsolute == false)
720     Объявляет — const FQuat RotQuat = FQuat::FindBetweenNormals(FVector(1.0f, 0.0f, 0.0f), Value);
721     Записывает в ModTangent значение RotQuat.RotateVector(Tangent)
723   Иначе
725     Записывает в ModTangent значение Tangent
728   Если (bScaleTangent == false)
730     Обновляет Value операцией += с ModTangent
732   Иначе
734     Обновляет Value операцией *= с ModTangent
```

<a id="sym-1380644"></a>

## FBeamParticleModifierPayloadData::UpdateStrength

Source/Runtime/Engine/Public/ParticleHelper.h, строка 739 · function

```
void FBeamParticleModifierPayloadData::UpdateStrength(float & Value)
```

AST · строки 739–752

```
741 Если (bModifyStrength == true)
743   Если (bScaleStrength == false)
745     Обновляет Value операцией += с Strength
747   Иначе
749     Обновляет Value операцией *= с Strength
```

<a id="sym-1380645"></a>

## TPreallocatedArrayProxy::TPreallocatedArrayProxy

Source/Runtime/Engine/Public/ParticleHelper.h, строка 859 · function

```
TPreallocatedArrayProxy::TPreallocatedArrayProxy()
```

AST · строки 859–862

```
859 Инициализирует — : ArrayMax(0), Array(NULL)
862 Пустое тело функции.
```

<a id="sym-1380646"></a>

## TPreallocatedArrayProxy::TPreallocatedArrayProxy

Source/Runtime/Engine/Public/ParticleHelper.h, строка 868 · function

```
TPreallocatedArrayProxy::TPreallocatedArrayProxy(uint8 * ArrayStart,int32 ArraySize)
```

AST · строки 868–871

```
868 Инициализирует — : ArrayMax( ArraySize ), Array( (ElementType*) ArrayStart )
871 Пустое тело функции.
```

<a id="sym-1380647"></a>

## TPreallocatedArrayProxy::operator []

Source/Runtime/Engine/Public/ParticleHelper.h, строка 874 · function

```
ElementType & TPreallocatedArrayProxy::operator [](int32 Index)
```

Границы Ctags · строки 874–878

```
876 Вызывает check((Index >= 0) & ((Index < ArrayMax) | ((Index == 0) & (ArrayMax == 0))))
877 Возвращает Array[Index]
```

<a id="sym-1380648"></a>

## TPreallocatedArrayProxy::operator []

Source/Runtime/Engine/Public/ParticleHelper.h, строка 881 · function

```
const ElementType & TPreallocatedArrayProxy::operator [](int32 Index) const
```

Границы Ctags · строки 881–885

```
883 Вызывает check((Index >= 0) & ((Index < ArrayMax) | ((Index == 0) & (ArrayMax == 0))))
884 Возвращает Array[Index]
```

<a id="sym-1380649"></a>

## TPreallocatedArrayProxy::Find

Source/Runtime/Engine/Public/ParticleHelper.h, строка 892 · function

```
int32 TPreallocatedArrayProxy::Find(const ElementType & Item) const
```

AST с фрагментами · строки 892–903

```
894 Объявляет — const ElementType* const RESTRICT DataEnd = Array + ArrayMax;
895 Цикл — for(const ElementType* RESTRICT Data = Array; Data < DataEnd; ++Data)
897   Если ( *Data==Item )
899     Возвращает (int32)(Data - Array)
902 Возвращает INDEX_NONE
```

<a id="sym-1380650"></a>

## TPreallocatedArrayProxy::Contains

Source/Runtime/Engine/Public/ParticleHelper.h, строка 910 · function

```
bool TPreallocatedArrayProxy::Contains(const ElementType & Item) const
```

AST · строки 910–913

```
912 Возвращает ( Find(Item) != INDEX_NONE )
```

<a id="sym-1380651"></a>

## TPreallocatedArrayProxy::Num

Source/Runtime/Engine/Public/ParticleHelper.h, строка 915 · function

```
int32 TPreallocatedArrayProxy::Num() const
```

AST · строки 915–918

```
917 Возвращает ArrayMax
```

<a id="sym-1380652"></a>

## GetDynamicValueFromPayload

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1015 · function

```
void GetDynamicValueFromPayload(int32 InDynamicPayloadOffset,const FBaseParticle & InParticle,FVector4f & OutDynamicData)
```

AST · строки 1015–1023

```
1017 Вызывает checkSlow(InDynamicPayloadOffset > 0)
1018 Объявляет — const FEmitterDynamicParameterPayload* DynPayload = ((const FEmitterDynamicParameterPayload*)((uint8*)(&InParticle) + InDynamicPayloadOffset));
1019 Записывает в OutDynamicData.X значение DynPayload->DynamicParameterValue[0]
1020 Записывает в OutDynamicData.Y значение DynPayload->DynamicParameterValue[1]
1021 Записывает в OutDynamicData.Z значение DynPayload->DynamicParameterValue[2]
1022 Записывает в OutDynamicData.W значение DynPayload->DynamicParameterValue[3]
```

<a id="sym-1380653"></a>

## FParticleOrder::FParticleOrder

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1053 · function

```
FParticleOrder::FParticleOrder(int32 InParticleIndex,float InZ)
```

AST · строки 1053–1056

```
1053 Инициализирует — : ParticleIndex(InParticleIndex), Z(InZ)
1056 Пустое тело функции.
```

<a id="sym-1380654"></a>

## FParticleOrder::FParticleOrder

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1058 · function

```
FParticleOrder::FParticleOrder(int32 InParticleIndex,uint32 InC)
```

AST · строки 1058–1061

```
1058 Инициализирует — : ParticleIndex(InParticleIndex), C(InC)
1061 Пустое тело функции.
```

<a id="sym-1380655"></a>

## FAsyncBufferFillData::FAsyncBufferFillData

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1093 · function

```
FAsyncBufferFillData::FAsyncBufferFillData()
```

AST · строки 1093–1097

```
1096 Вызывает FMemory::Memzero(this,sizeof(FAsyncBufferFillData))
```

<a id="sym-1380656"></a>

## FAsyncBufferFillData::~FAsyncBufferFillData

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1099 · function

```
FAsyncBufferFillData::~FAsyncBufferFillData()
```

AST · строки 1099–1102

```
1101 Вызывает FMemory::Memzero(this,sizeof(FAsyncBufferFillData))
```

<a id="sym-1380657"></a>

## FParticleDataContainer::FParticleDataContainer

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1139 · function

```
FParticleDataContainer::FParticleDataContainer()
```

AST · строки 1139–1146

```
1140 Инициализирует — : MemBlockSize(0) , ParticleDataNumBytes(0) , ParticleIndicesNumShorts(0) , ParticleData(nullptr) , ParticleIndices(nullptr)
1145 Пустое тело функции.
```

<a id="sym-1380658"></a>

## FParticleDataContainer::~FParticleDataContainer

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1147 · function

```
FParticleDataContainer::~FParticleDataContainer()
```

Передаёт управление Free без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1147–1150

```
1149 Вызывает Free()
```

<a id="sym-1380659"></a>

## FParticleDataContainer::Alloc

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1151 · prototype

```
void FParticleDataContainer::Alloc(int32 InParticleDataNumBytes,int32 InParticleIndicesNumShorts)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341907)

<a id="sym-1380660"></a>

## FParticleDataContainer::Free

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1152 · prototype

```
void FParticleDataContainer::Free()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341908)

<a id="sym-1380661"></a>

## FMacroUVOverride::FMacroUVOverride

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1157 · function

```
FMacroUVOverride::FMacroUVOverride()
```

AST · строки 1157–1157

```
1157 Инициализирует — : bOverride(false), Radius(0.f), Position(0.f,0.f,0.f)
1157 Пустое тело функции.
```

<a id="sym-1380662"></a>

## operator <<

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1163 · function

```
FArchive & operator <<(FArchive & Ar,FMacroUVOverride & O)
```

Границы Ctags · строки 1163–1169

```
1165 Операция — Ar << O.bOverride
1166 Операция — Ar << O.Radius
1167 Операция — Ar << O.Position
1168 Возвращает Ar
```

<a id="sym-1380663"></a>

## FDynamicEmitterReplayDataBase::FDynamicEmitterReplayDataBase

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1193 · function

```
FDynamicEmitterReplayDataBase::FDynamicEmitterReplayDataBase()
```

AST · строки 1193–1200

```
1194 Инициализирует — : eEmitterType( DET_Unknown ), ActiveParticleCount( 0 ), ParticleStride( 0 ), Scale( FVector3f( 1.0f ) ), SortMode(0)
1199 Пустое тело функции.
```

<a id="sym-1380664"></a>

## FDynamicEmitterReplayDataBase::~FDynamicEmitterReplayDataBase

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1202 · prototype

```
FDynamicEmitterReplayDataBase::~FDynamicEmitterReplayDataBase()
```

Явное объявление · строки 1202–1202

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1380665"></a>

## FDynamicEmitterReplayDataBase::Serialize

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1205 · function

```
void FDynamicEmitterReplayDataBase::Serialize(FArchive & Ar)
```

AST · строки 1205–1255

```
1207 Объявляет — int32 EmitterTypeAsInt = eEmitterType;
1208 Операция — Ar << EmitterTypeAsInt
1209 Записывает в eEmitterType значение static_cast< EDynamicEmitterType >( EmitterTypeAsInt )
1211 Операция — Ar << ActiveParticleCount
1212 Операция — Ar << ParticleStride
1214 Объявляет — TArray<uint8> ParticleData;
1215 Объявляет — TArray<uint16> ParticleIndices;
1217 Если (!Ar.IsLoading() && !Ar.IsObjectReferenceCollector())
1219   Если (DataContainer.ParticleDataNumBytes)
1221     Вызывает ParticleData.AddUninitialized(DataContainer.ParticleDataNumBytes)
1222     Вызывает FMemory::Memcpy(ParticleData.GetData(), DataContainer.ParticleData, DataContainer.ParticleDataNumBytes)
1224   Если (DataContainer.ParticleIndicesNumShorts)
1226     Вызывает ParticleIndices.AddUninitialized(DataContainer.ParticleIndicesNumShorts)
1227     Вызывает FMemory::Memcpy(ParticleIndices.GetData(), DataContainer.ParticleIndices, DataContainer.ParticleIndicesNumShorts * sizeof(uint16))
1231 Операция — Ar << ParticleData
1232 Операция — Ar << ParticleIndices
1234 Если (Ar.IsLoading())
1236   Вызывает DataContainer.Free()
1237   Если (ParticleData.Num())
1239     Вызывает DataContainer.Alloc(ParticleData.Num(), ParticleIndices.Num())
1240     Вызывает FMemory::Memcpy(DataContainer.ParticleData, ParticleData.GetData(), DataContainer.ParticleDataNumBytes)
1241     Если (DataContainer.ParticleIndicesNumShorts)
1243       Вызывает FMemory::Memcpy(DataContainer.ParticleIndices, ParticleIndices.GetData(), DataContainer.ParticleIndicesNumShorts * sizeof(uint16))
1246   Иначе
1248     Вызывает check(!ParticleIndices.Num())
1252 Операция — Ar << Scale
1253 Операция — Ar << SortMode
1254 Операция — Ar << MacroUVOverride
```

<a id="sym-1380666"></a>

## FDynamicEmitterDataBase::FDynamicEmitterDataBase

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1264 · prototype

```
FDynamicEmitterDataBase::FDynamicEmitterDataBase(const class UParticleModuleRequired * RequiredModule)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342001)

<a id="sym-1380667"></a>

## FDynamicEmitterDataBase::~FDynamicEmitterDataBase

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1266 · prototype

```
FDynamicEmitterDataBase::~FDynamicEmitterDataBase()
```

Явное объявление · строки 1266–1266

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1380668"></a>

## FDynamicEmitterDataBase::operator new

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1269 · prototype

```
void * FDynamicEmitterDataBase::operator new(size_t Size)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341997)

Комментарий исходника

```
Custom new/delete with recycling
```

<a id="sym-1380669"></a>

## FDynamicEmitterDataBase::operator delete

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1270 · prototype

```
void FDynamicEmitterDataBase::operator delete(void * RawMemory,size_t Size)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341998)

<a id="sym-1380670"></a>

## FDynamicEmitterDataBase::UpdateRenderThreadResourcesEmitter

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1277 · function

```
void FDynamicEmitterDataBase::UpdateRenderThreadResourcesEmitter(const FParticleSystemSceneProxy * InOwnerProxy)
```

AST · строки 1277–1279

```
1278 Пустое тело функции.
```

<a id="sym-1380671"></a>

## FDynamicEmitterDataBase::ReleaseRenderThreadResources

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1286 · function

```
void FDynamicEmitterDataBase::ReleaseRenderThreadResources(const FParticleSystemSceneProxy * InOwnerProxy)
```

AST · строки 1286–1288

```
1287 Пустое тело функции.
```

<a id="sym-1380672"></a>

## FDynamicEmitterDataBase::GetDynamicMeshElementsEmitter

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1290 · function

```
void FDynamicEmitterDataBase::GetDynamicMeshElementsEmitter(const FParticleSystemSceneProxy * Proxy,const FSceneView * View,const FSceneViewFamily & ViewFamily,int32 ViewIndex,FMeshElementCollector & Collector) const
```

AST · строки 1290–1290

```
1290 Пустое тело функции.
```

<a id="sym-1380673"></a>

## FDynamicEmitterDataBase::GetMaterialRenderProxy

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1299 · prototype

```
const FMaterialRenderProxy * FDynamicEmitterDataBase::GetMaterialRenderProxy()
```

Явное объявление · строки 1299–1299

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380674"></a>

## FDynamicEmitterDataBase::GatherSimpleLights

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1302 · function

```
void FDynamicEmitterDataBase::GatherSimpleLights(const FParticleSystemSceneProxy * Proxy,const FSceneViewFamily & ViewFamily,FSimpleLightArray & OutParticleLights) const
```

AST · строки 1302–1302

```
1302 Пустое тело функции.
```

<a id="sym-1380675"></a>

## FDynamicEmitterDataBase::GetSource

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1305 · prototype

```
const FDynamicEmitterReplayDataBase & FDynamicEmitterDataBase::GetSource() const
```

Явное объявление · строки 1305–1305

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380676"></a>

## FDynamicEmitterDataBase::GetMacroUVOverride

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1308 · function

```
const FMacroUVOverride & FDynamicEmitterDataBase::GetMacroUVOverride() const
```

Границы Ctags · строки 1308–1308

```
1308 Возвращает GetSource().MacroUVOverride
```

<a id="sym-1380677"></a>

## FDynamicSpriteEmitterReplayDataBase::FDynamicSpriteEmitterReplayDataBase

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1352 · prototype

```
FDynamicSpriteEmitterReplayDataBase::FDynamicSpriteEmitterReplayDataBase()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342002)

Комментарий исходника

```
Constructor
```

<a id="sym-1380678"></a>

## FDynamicSpriteEmitterReplayDataBase::~FDynamicSpriteEmitterReplayDataBase

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1353 · prototype

```
FDynamicSpriteEmitterReplayDataBase::~FDynamicSpriteEmitterReplayDataBase()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342003)

<a id="sym-1380679"></a>

## FDynamicSpriteEmitterReplayDataBase::Serialize

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1356 · prototype

```
void FDynamicSpriteEmitterReplayDataBase::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342004)

Комментарий исходника

```
Serialization
```

<a id="sym-1380680"></a>

## FDynamicSpriteEmitterDataBase::FDynamicSpriteEmitterDataBase

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1363 · function

```
FDynamicSpriteEmitterDataBase::FDynamicSpriteEmitterDataBase(const UParticleModuleRequired * RequiredModule)
```

AST · строки 1363–1368

```
1363 Инициализирует — : FDynamicEmitterDataBase(RequiredModule), bUsesDynamicParameter( false )
1367 Записывает в MaterialResource значение nullptr
```

<a id="sym-1380681"></a>

## FDynamicSpriteEmitterDataBase::~FDynamicSpriteEmitterDataBase

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1370 · prototype

```
FDynamicSpriteEmitterDataBase::~FDynamicSpriteEmitterDataBase()
```

Явное объявление · строки 1370–1370

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1380682"></a>

## FDynamicSpriteEmitterDataBase::GetMaterialRenderProxy

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1379 · function

```
const FMaterialRenderProxy * FDynamicSpriteEmitterDataBase::GetMaterialRenderProxy()
```

AST · строки 1379–1382

```
1381 Возвращает MaterialResource
```

<a id="sym-1380683"></a>

## FDynamicSpriteEmitterDataBase::SortSpriteParticles

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1397 · prototype

```
void FDynamicSpriteEmitterDataBase::SortSpriteParticles(int32 SortMode,bool bLocalSpace,int32 ParticleCount,const uint8 * ParticleData,int32 ParticleStride,const uint16 * ParticleIndices,const FSceneView * View,const FMatrix & LocalToWorld,FParticleOrder * ParticleOrder) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343364)

Комментарий исходника

```
Sort the given sprite particles

@param	SorceMode			The sort mode to utilize (EParticleSortMode)
@param	bLocalSpace			true if the emitter is using local space
@param	ParticleCount		The number of particles
@param	ParticleData		The actual particle data
@param	ParticleStride		The stride between entries in the ParticleData array
@param	ParticleIndices		Indirect index list into ParticleData
@param	View				The scene view being rendered
@param	LocalToWorld		The local to world transform of the component rendering the emitter
@param	ParticleOrder		The array to fill in with ordered indices
```

<a id="sym-1380684"></a>

## FDynamicSpriteEmitterDataBase::GetDynamicVertexStride

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1404 · function

```
int32 FDynamicSpriteEmitterDataBase::GetDynamicVertexStride(ERHIFeatureLevel::Type) const
```

AST · строки 1404–1408

```
1406 Вызывает checkf(0, TEXT("GetDynamicVertexStride MUST be overridden"))
1407 Возвращает 0
```

<a id="sym-1380685"></a>

## FDynamicSpriteEmitterDataBase::GetDynamicParameterVertexStride

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1413 · function

```
int32 FDynamicSpriteEmitterDataBase::GetDynamicParameterVertexStride() const
```

AST · строки 1413–1417

```
1415 Вызывает checkf(0, TEXT("GetDynamicParameterVertexStride MUST be overridden"))
1416 Возвращает 0
```

<a id="sym-1380686"></a>

## FDynamicSpriteEmitterDataBase::GetSourceData

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1422 · function

```
const FDynamicSpriteEmitterReplayDataBase * FDynamicSpriteEmitterDataBase::GetSourceData() const
```

AST · строки 1422–1426

```
1424 Вызывает checkf(0, TEXT("GetSourceData MUST be overridden"))
1425 Возвращает NULL
```

<a id="sym-1380687"></a>

## FDynamicSpriteEmitterDataBase::GetIndexAllocInfo

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1431 · function

```
void FDynamicSpriteEmitterDataBase::GetIndexAllocInfo(int32 & OutNumIndices,int32 & OutStride) const
```

AST · строки 1431–1434

```
1433 Вызывает checkf(0, TEXT("GetIndexAllocInfo is not valid for this class."))
```

<a id="sym-1380688"></a>

## FDynamicSpriteEmitterDataBase::RenderDebug

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1444 · prototype

```
void FDynamicSpriteEmitterDataBase::RenderDebug(const FParticleSystemSceneProxy * Proxy,FPrimitiveDrawInterface * PDI,const FSceneView * View,bool bCrosses) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343365)

Комментарий исходника

```
Debug rendering

@param	Proxy		The primitive scene proxy for the emitter.
@param	PDI			The primitive draw interface to render with
@param	View		The scene view being rendered
@param	bCrosses	If true, render Crosses at particle position; false, render points
```

<a id="sym-1380689"></a>

## FDynamicSpriteEmitterDataBase::DoBufferFill

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1446 · function

```
void FDynamicSpriteEmitterDataBase::DoBufferFill(FAsyncBufferFillData & Me) const
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 1446–1450

```
1449 Вызывает check(0)
```

<a id="sym-1380690"></a>

## FDynamicSpriteEmitterDataBase::BuildViewFillData

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1461 · prototype

```
void FDynamicSpriteEmitterDataBase::BuildViewFillData(const FParticleSystemSceneProxy * Proxy,const FSceneView * InView,int32 InVertexCount,int32 InVertexSize,int32 InDynamicParameterVertexSize,FGlobalDynamicIndexBuffer & DynamicIndexBuffer,FGlobalDynamicVertexBuffer & DynamicVertexBuffer,FGlobalDynamicVertexBufferAllocation & DynamicVertexAllocation,FGlobalDynamicIndexBufferAllocation & DynamicIndexAllocation,FGlobalDynamicVertexBufferAllocation * DynamicParameterAllocation,FAsyncBufferFillData & Data) const
```

Комментарий исходника

```
Set up an buffer for async filling

@param	Proxy					The primitive scene proxy for the emitter.
@param	InView					View for this buffer
@param	InVertexCount			Count of verts for this buffer
@param	InVertexSize			Stride of these verts, only used for verification
@param	InDynamicParameterVertexStride	Stride of the dynamic parameter
```

<a id="sym-1380691"></a>

## FDynamicSpriteEmitterReplayData::FDynamicSpriteEmitterReplayData

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1485 · function

```
FDynamicSpriteEmitterReplayData::FDynamicSpriteEmitterReplayData()
```

AST · строки 1485–1487

```
1486 Пустое тело функции.
```

<a id="sym-1380692"></a>

## FDynamicSpriteEmitterReplayData::Serialize

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1491 · function

```
void FDynamicSpriteEmitterReplayData::Serialize(FArchive & Ar)
```

Передаёт управление FDynamicSpriteEmitterReplayDataBase::Serialize с аргументами  Ar . Сам вызов записан как отдельная инструкция.

AST · строки 1491–1497

```
1494 Вызывает FDynamicSpriteEmitterReplayDataBase::Serialize( Ar )
```

<a id="sym-1380693"></a>

## FDynamicSpriteEmitterData::FDynamicSpriteEmitterData

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1504 · function

```
FDynamicSpriteEmitterData::FDynamicSpriteEmitterData(const UParticleModuleRequired * RequiredModule)
```

AST · строки 1504–1507

```
1504 Инициализирует — : FDynamicSpriteEmitterDataBase(RequiredModule)
1506 Пустое тело функции.
```

<a id="sym-1380694"></a>

## FDynamicSpriteEmitterData::~FDynamicSpriteEmitterData

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1509 · prototype

```
FDynamicSpriteEmitterData::~FDynamicSpriteEmitterData()
```

Явное объявление · строки 1509–1509

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1380695"></a>

## FDynamicSpriteEmitterData::Init

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1512 · prototype

```
void FDynamicSpriteEmitterData::Init(bool bInSelected)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343367)

Комментарий исходника

```
Initialize this emitter's dynamic rendering data, called after source data has been filled in
```

<a id="sym-1380696"></a>

## FDynamicSpriteEmitterData::GetDynamicVertexStride

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1517 · function

```
int32 FDynamicSpriteEmitterData::GetDynamicVertexStride(ERHIFeatureLevel::Type InFeatureLevel) const
```

Возвращает результат sizeof с аргументами FParticleSpriteVertex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1517–1520

```
1519 Возвращает sizeof(FParticleSpriteVertex)
```

<a id="sym-1380697"></a>

## FDynamicSpriteEmitterData::GetDynamicParameterVertexStride

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1525 · function

```
int32 FDynamicSpriteEmitterData::GetDynamicParameterVertexStride() const
```

Возвращает результат sizeof с аргументами FParticleVertexDynamicParameter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1525–1528

```
1527 Возвращает sizeof(FParticleVertexDynamicParameter)
```

<a id="sym-1380698"></a>

## FDynamicSpriteEmitterData::GetSourceData

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1533 · function

```
const FDynamicSpriteEmitterReplayDataBase * FDynamicSpriteEmitterData::GetSourceData() const
```

Применяет унарный оператор & к Source и возвращает результат.

AST · строки 1533–1536

```
1535 Возвращает &Source
```

<a id="sym-1380699"></a>

## FDynamicSpriteEmitterData::GetVertexAndIndexData

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1551 · prototype

```
bool FDynamicSpriteEmitterData::GetVertexAndIndexData(void * VertexData,void * DynamicParameterVertexData,void * FillIndexData,FParticleOrder * ParticleOrder,const FVector & InCameraPosition,const FMatrix & InLocalToWorld,uint32 InstanceFactor) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343370)

Комментарий исходника

```
Retrieve the vertex and (optional) index required to render this emitter.
Render-thread only

@param	VertexData			The memory to fill the vertex data into
@param	FillIndexData		The index data to fill in
@param	ParticleOrder		The (optional) particle ordering to use
@param	InCameraPosition	The position of the camera in world space.
@param	InLocalToWorld		Transform from local to world space.
@param	InstanceFactor		The factor to duplicate instances by.

@return	bool			true if successful, false if failed
```

<a id="sym-1380700"></a>

## FDynamicSpriteEmitterData::GatherSimpleLights

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1554 · prototype

```
void FDynamicSpriteEmitterData::GatherSimpleLights(const FParticleSystemSceneProxy * Proxy,const FSceneViewFamily & ViewFamily,FSimpleLightArray & OutParticleLights) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343372)

Комментарий исходника

```
Gathers simple lights for this emitter.
```

<a id="sym-1380701"></a>

## FDynamicSpriteEmitterData::GetDynamicMeshElementsEmitter

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1556 · prototype

```
void FDynamicSpriteEmitterData::GetDynamicMeshElementsEmitter(const FParticleSystemSceneProxy * Proxy,const FSceneView * View,const FSceneViewFamily & ViewFamily,int32 ViewIndex,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343375)

<a id="sym-1380702"></a>

## FDynamicSpriteEmitterData::UpdateRenderThreadResourcesEmitter

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1565 · prototype

```
void FDynamicSpriteEmitterData::UpdateRenderThreadResourcesEmitter(const FParticleSystemSceneProxy * InOwnerProxy)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343376)

Комментарий исходника

```
Create the render thread resources for this emitter data

@param	InOwnerProxy	The proxy that owns this dynamic emitter data

@return	bool			true if successful, false if failed
```

<a id="sym-1380703"></a>

## FDynamicSpriteEmitterData::GetSource

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1568 · function

```
const FDynamicEmitterReplayDataBase & FDynamicSpriteEmitterData::GetSource() const
```

Границы Ctags · строки 1568–1571

```
1570 Возвращает Source
```

<a id="sym-1380704"></a>

## FDynamicMeshEmitterReplayData::FDynamicMeshEmitterReplayData

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1598 · function

```
FDynamicMeshEmitterReplayData::FDynamicMeshEmitterReplayData()
```

AST · строки 1598–1610

```
1598 Инициализирует — : SubUVInterpMethod( 0 ), SubUVDataOffset( 0 ), SubImages_Horizontal( 0 ), SubImages_Vertical( 0 ), bScaleUV( false ), MeshRotationOffset( 0 ), MeshMotionBlurOffset( 0 ), MeshAlignment( 0 ), bMeshRotationActive( false ), LockedAxis(1.0f, 0.0f, 0.0f)
1609 Пустое тело функции.
```

<a id="sym-1380705"></a>

## FDynamicMeshEmitterReplayData::Serialize

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1614 · function

```
void FDynamicMeshEmitterReplayData::Serialize(FArchive & Ar)
```

AST · строки 1614–1629

```
1617 Вызывает FDynamicSpriteEmitterReplayDataBase::Serialize( Ar )
1619 Операция — Ar << SubUVInterpMethod
1620 Операция — Ar << SubUVDataOffset
1621 Операция — Ar << SubImages_Horizontal
1622 Операция — Ar << SubImages_Vertical
1623 Операция — Ar << bScaleUV
1624 Операция — Ar << MeshRotationOffset
1625 Операция — Ar << MeshMotionBlurOffset
1626 Операция — Ar << MeshAlignment
1627 Операция — Ar << bMeshRotationActive
1628 Операция — Ar << LockedAxis
```

<a id="sym-1380706"></a>

## FDynamicMeshEmitterData::FDynamicMeshEmitterData

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1637 · prototype

```
FDynamicMeshEmitterData::FDynamicMeshEmitterData(const UParticleModuleRequired * RequiredModule)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343377)

<a id="sym-1380707"></a>

## FDynamicMeshEmitterData::~FDynamicMeshEmitterData

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1639 · prototype

```
FDynamicMeshEmitterData::~FDynamicMeshEmitterData()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343378)

<a id="sym-1380708"></a>

## FDynamicMeshEmitterData::GetMeshLODIndexFromProxy

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1641 · prototype

```
uint32 FDynamicMeshEmitterData::GetMeshLODIndexFromProxy(const FParticleSystemSceneProxy * InOwnerProxy) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343384)

<a id="sym-1380709"></a>

## FDynamicMeshEmitterData::Init

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1643 · prototype

```
void FDynamicMeshEmitterData::Init(bool bInSelected,const FParticleMeshEmitterInstance * InEmitterInstance,UStaticMesh * InStaticMesh,bool InUseStaticMeshLODs,float InLODSizeScale,ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343379)

Комментарий исходника

```
Initialize this emitter's dynamic rendering data, called after source data has been filled in
```

<a id="sym-1380710"></a>

## FDynamicMeshEmitterData::UpdateRenderThreadResourcesEmitter

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1657 · prototype

```
void FDynamicMeshEmitterData::UpdateRenderThreadResourcesEmitter(const FParticleSystemSceneProxy * InOwnerProxy)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343380)

Комментарий исходника

```
Create the render thread resources for this emitter data

@param	InOwnerProxy	The proxy that owns this dynamic emitter data

@return	bool			true if successful, false if failed
```

<a id="sym-1380711"></a>

## FDynamicMeshEmitterData::ReleaseRenderThreadResources

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1666 · prototype

```
void FDynamicMeshEmitterData::ReleaseRenderThreadResources(const FParticleSystemSceneProxy * InOwnerProxy)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343381)

Комментарий исходника

```
Release the render thread resources for this emitter data

@param	InOwnerProxy	The proxy that owns this dynamic emitter data

@return	bool			true if successful, false if failed
```

<a id="sym-1380712"></a>

## FDynamicMeshEmitterData::GetDynamicMeshElementsEmitter

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1668 · prototype

```
void FDynamicMeshEmitterData::GetDynamicMeshElementsEmitter(const FParticleSystemSceneProxy * Proxy,const FSceneView * View,const FSceneViewFamily & ViewFamily,int32 ViewIndex,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343385)

<a id="sym-1380713"></a>

## FDynamicMeshEmitterData::GetInstanceData

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1681 · prototype

```
void FDynamicMeshEmitterData::GetInstanceData(void * InstanceData,void * DynamicParameterData,void * PrevTransformBuffer,const FParticleSystemSceneProxy * Proxy,const FSceneView * View,uint32 InstanceFactor) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343390)

Комментарий исходника

```
Retrieve the instance data required to render this emitter.
Render-thread only

@param	InstanceData            The memory to fill the vertex data into
@param	DynamicParameterData    The memory to fill the vertex dynamic parameter data into
@param	PrevTransformBuffer     The memory to fill the vertex prev transform data into. May be null
@param	Proxy                   The scene proxy for the particle system that owns this emitter
@param	View                    The scene view being rendered
@param	InstanceFactor			The factor to duplicate instances by
```

<a id="sym-1380714"></a>

## FDynamicMeshEmitterData::GetParticleTransform

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1691 · prototype

```
void FDynamicMeshEmitterData::GetParticleTransform(const FBaseParticle & InParticle,const FParticleSystemSceneProxy * Proxy,const FSceneView * View,FMatrix & OutTransformMat) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343387)

Комментарий исходника

```
Helper function for retrieving the particle transform.

@param	InParticle					The particle being processed
 @param	Proxy					    The scene proxy for the particle system that owns this emitter
@param	View						The scene view being rendered
@param	OutTransform				The InstanceToWorld transform matrix for the particle
```

<a id="sym-1380715"></a>

## FDynamicMeshEmitterData::GetParticlePrevTransform

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1693 · prototype

```
void FDynamicMeshEmitterData::GetParticlePrevTransform(const FBaseParticle & InParticle,const FParticleSystemSceneProxy * Proxy,const FSceneView * View,FMatrix & OutTransformMat) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343388)

<a id="sym-1380716"></a>

## FDynamicMeshEmitterData::CalculateParticleTransform

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1695 · prototype

```
void FDynamicMeshEmitterData::CalculateParticleTransform(const FMatrix & ProxyLocalToWorld,const FVector & ParticleLocation,float ParticleRotation,const FVector3f & ParticleVelocity,const FVector3f & ParticleSize,const FVector3f & ParticlePayloadInitialOrientation,const FVector3f & ParticlePayloadRotation,const FVector & ParticlePayloadCameraOffset,const FVector3f & ParticlePayloadOrbitOffset,const FVector & ViewOrigin,const FVector3f & ViewDirection,FMatrix & OutTransformMat) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343389)

<a id="sym-1380717"></a>

## FDynamicMeshEmitterData::GatherSimpleLights

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1711 · prototype

```
void FDynamicMeshEmitterData::GatherSimpleLights(const FParticleSystemSceneProxy * Proxy,const FSceneViewFamily & ViewFamily,FSimpleLightArray & OutParticleLights) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343386)

Комментарий исходника

```
Gathers simple lights for this emitter.
```

<a id="sym-1380718"></a>

## FDynamicMeshEmitterData::GetDynamicVertexStride

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1716 · function

```
int32 FDynamicMeshEmitterData::GetDynamicVertexStride(ERHIFeatureLevel::Type) const
```

Возвращает результат sizeof с аргументами FMeshParticleInstanceVertex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1716–1719

```
1718 Возвращает sizeof(FMeshParticleInstanceVertex)
```

<a id="sym-1380719"></a>

## FDynamicMeshEmitterData::GetDynamicParameterVertexStride

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1721 · function

```
int32 FDynamicMeshEmitterData::GetDynamicParameterVertexStride() const
```

Возвращает результат sizeof с аргументами FMeshParticleInstanceVertexDynamicParameter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1721–1724

```
1723 Возвращает sizeof(FMeshParticleInstanceVertexDynamicParameter)
```

<a id="sym-1380720"></a>

## FDynamicMeshEmitterData::GetSourceData

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1729 · function

```
const FDynamicSpriteEmitterReplayDataBase * FDynamicMeshEmitterData::GetSourceData() const
```

Применяет унарный оператор & к Source и возвращает результат.

AST · строки 1729–1732

```
1731 Возвращает &Source
```

<a id="sym-1380721"></a>

## FDynamicMeshEmitterData::SetupVertexFactory

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1737 · prototype

```
void FDynamicMeshEmitterData::SetupVertexFactory(FRHICommandListBase & RHICmdList,FMeshParticleVertexFactory * InVertexFactory,const FStaticMeshLODResources & LODResources,uint32 LODIdx) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343392)

Комментарий исходника

```
Initialize this emitter's vertex factory with the vertex buffers from the mesh's rendering data.
```

<a id="sym-1380722"></a>

## FDynamicMeshEmitterData::GetSource

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1740 · function

```
const FDynamicEmitterReplayDataBase & FDynamicMeshEmitterData::GetSource() const
```

Границы Ctags · строки 1740–1743

```
1742 Возвращает Source
```

<a id="sym-1380723"></a>

## FDynamicBeam2EmitterReplayData::FDynamicBeam2EmitterReplayData

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1834 · function

```
FDynamicBeam2EmitterReplayData::FDynamicBeam2EmitterReplayData()
```

AST · строки 1834–1872

```
1835 Инициализирует — : VertexCount(0) , IndexCount(0) , IndexStride(0) , TrianglesPerSheet() , UpVectorStepSize(0) , BeamDataOffset(-1) , InterpolatedPointsOffset(-1) , NoiseRateOffset(-1) , NoiseDeltaTimeOffset(-1) , TargetNoisePointsOffset(-1) , NextNoisePointsOffset(-1) , TaperValuesOffset(-1) , NoiseDistanceScaleOffset(-1) , bLowFreqNoise_Enabled( false ) , bHighFreqNoise_Enabled( false ) , bSmoothNoise_Enabled( false ) , bUseSource( false ) , bUseTarget( false ) , bTargetNoise( false ) , Sheets(1) , Frequency(1) , NoiseTessellation(1) , NoiseRangeScale(1) , NoiseTangentStrength( 0.0f ) , NoiseSpeed( 0.0f, 0.0f, 0.0f ) , NoiseLockTime( 0.0f ) , NoiseLockRadius( 0.0f ) , NoiseTension( 0.0f ) , TextureTile(0) , TextureTileDistance(0) , TaperMethod(0) , InterpolationPoints(0) , bRenderGeometry(true) , bRenderDirectLine(false) , bRenderLines(false) , bRenderTessellation(false)
1871 Пустое тело функции.
```

<a id="sym-1380724"></a>

## FDynamicBeam2EmitterReplayData::Serialize

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1876 · function

```
void FDynamicBeam2EmitterReplayData::Serialize(FArchive & Ar)
```

AST · строки 1876–1921

```
1879 Вызывает FDynamicSpriteEmitterReplayDataBase::Serialize( Ar )
1881 Операция — Ar << VertexCount
1882 Операция — Ar << IndexCount
1883 Операция — Ar << IndexStride
1885 Операция — Ar << TrianglesPerSheet
1886 Операция — Ar << UpVectorStepSize
1887 Операция — Ar << BeamDataOffset
1888 Операция — Ar << InterpolatedPointsOffset
1889 Операция — Ar << NoiseRateOffset
1890 Операция — Ar << NoiseDeltaTimeOffset
1891 Операция — Ar << TargetNoisePointsOffset
1892 Операция — Ar << NextNoisePointsOffset
1893 Операция — Ar << TaperValuesOffset
1894 Операция — Ar << NoiseDistanceScaleOffset
1896 Операция — Ar << bLowFreqNoise_Enabled
1897 Операция — Ar << bHighFreqNoise_Enabled
1898 Операция — Ar << bSmoothNoise_Enabled
1899 Операция — Ar << bUseSource
1900 Операция — Ar << bUseTarget
1901 Операция — Ar << bTargetNoise
1902 Операция — Ar << Sheets
1903 Операция — Ar << Frequency
1904 Операция — Ar << NoiseTessellation
1905 Операция — Ar << NoiseRangeScale
1906 Операция — Ar << NoiseTangentStrength
1907 Операция — Ar << NoiseSpeed
1908 Операция — Ar << NoiseLockTime
1909 Операция — Ar << NoiseLockRadius
1910 Операция — Ar << NoiseTension
1912 Операция — Ar << TextureTile
1913 Операция — Ar << TextureTileDistance
1914 Операция — Ar << TaperMethod
1915 Операция — Ar << InterpolationPoints
1917 Операция — Ar << bRenderGeometry
1918 Операция — Ar << bRenderDirectLine
1919 Операция — Ar << bRenderLines
1920 Операция — Ar << bRenderTessellation
```

<a id="sym-1380725"></a>

## FDynamicBeam2EmitterData::FDynamicBeam2EmitterData

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1934 · function

```
FDynamicBeam2EmitterData::FDynamicBeam2EmitterData(const UParticleModuleRequired * RequiredModule)
```

AST · строки 1934–1939

```
1935 Инициализирует — : FDynamicSpriteEmitterDataBase(RequiredModule) , LastFramePreRendered(-1)
1938 Пустое тело функции.
```

<a id="sym-1380726"></a>

## FDynamicBeam2EmitterData::~FDynamicBeam2EmitterData

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1941 · prototype

```
FDynamicBeam2EmitterData::~FDynamicBeam2EmitterData()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343393)

<a id="sym-1380727"></a>

## FDynamicBeam2EmitterData::Init

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1944 · prototype

```
void FDynamicBeam2EmitterData::Init(bool bInSelected)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343394)

Комментарий исходника

```
Initialize this emitter's dynamic rendering data, called after source data has been filled in
```

<a id="sym-1380728"></a>

## FDynamicBeam2EmitterData::GetDynamicMeshElementsEmitter

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1947 · prototype

```
void FDynamicBeam2EmitterData::GetDynamicMeshElementsEmitter(const FParticleSystemSceneProxy * Proxy,const FSceneView * View,const FSceneViewFamily & ViewFamily,int32 ViewIndex,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343399)

<a id="sym-1380729"></a>

## FDynamicBeam2EmitterData::RenderDirectLine

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1950 · prototype

```
void FDynamicBeam2EmitterData::RenderDirectLine(const FParticleSystemSceneProxy * Proxy,FPrimitiveDrawInterface * PDI,const FSceneView * View) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343400)

Комментарий исходника

```
Debugging functions
```

<a id="sym-1380730"></a>

## FDynamicBeam2EmitterData::RenderLines

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1951 · prototype

```
void FDynamicBeam2EmitterData::RenderLines(const FParticleSystemSceneProxy * Proxy,FPrimitiveDrawInterface * PDI,const FSceneView * View) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343401)

<a id="sym-1380731"></a>

## FDynamicBeam2EmitterData::RenderDebug

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1953 · prototype

```
void FDynamicBeam2EmitterData::RenderDebug(const FParticleSystemSceneProxy * Proxy,FPrimitiveDrawInterface * PDI,const FSceneView * View,bool bCrosses) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343402)

<a id="sym-1380732"></a>

## FDynamicBeam2EmitterData::FillIndexData

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1956 · prototype

```
int32 FDynamicBeam2EmitterData::FillIndexData(struct FAsyncBufferFillData & Data) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343405)

Комментарий исходника

```
Data fill functions
```

<a id="sym-1380733"></a>

## FDynamicBeam2EmitterData::FillVertexData_NoNoise

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1957 · prototype

```
int32 FDynamicBeam2EmitterData::FillVertexData_NoNoise(struct FAsyncBufferFillData & Data) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343406)

<a id="sym-1380734"></a>

## FDynamicBeam2EmitterData::FillData_Noise

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1958 · prototype

```
int32 FDynamicBeam2EmitterData::FillData_Noise(struct FAsyncBufferFillData & Data) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343407)

<a id="sym-1380735"></a>

## FDynamicBeam2EmitterData::FillData_InterpolatedNoise

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1959 · prototype

```
int32 FDynamicBeam2EmitterData::FillData_InterpolatedNoise(struct FAsyncBufferFillData & Data) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343408)

<a id="sym-1380736"></a>

## FDynamicBeam2EmitterData::GetSource

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1962 · function

```
const FDynamicEmitterReplayDataBase & FDynamicBeam2EmitterData::GetSource() const
```

Границы Ctags · строки 1962–1965

```
1964 Возвращает Source
```

<a id="sym-1380737"></a>

## FDynamicBeam2EmitterData::DoBufferFill

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1968 · prototype

```
void FDynamicBeam2EmitterData::DoBufferFill(FAsyncBufferFillData & Me) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343395)

Комментарий исходника

```
Perform the actual work of filling the buffer
```

<a id="sym-1380738"></a>

## FDynamicBeam2EmitterData::GetDynamicVertexStride

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1973 · function

```
int32 FDynamicBeam2EmitterData::GetDynamicVertexStride(ERHIFeatureLevel::Type) const
```

Возвращает результат sizeof с аргументами FParticleBeamTrailVertex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1973–1976

```
1975 Возвращает sizeof(FParticleBeamTrailVertex)
```

<a id="sym-1380739"></a>

## FDynamicBeam2EmitterData::GetDynamicParameterVertexStride

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1981 · function

```
int32 FDynamicBeam2EmitterData::GetDynamicParameterVertexStride() const
```

Возвращает результат sizeof с аргументами FParticleBeamTrailVertexDynamicParameter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1981–1984

```
1983 Возвращает sizeof(FParticleBeamTrailVertexDynamicParameter)
```

<a id="sym-1380740"></a>

## FDynamicBeam2EmitterData::GetIndexAllocInfo

Source/Runtime/Engine/Public/ParticleHelper.h, строка 1989 · prototype

```
void FDynamicBeam2EmitterData::GetIndexAllocInfo(int32 & OutNumIndices,int32 & OutStride) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343403)

Комментарий исходника

```
Gets the information required for allocating this emitters indices from the global index array.
```

<a id="sym-1380741"></a>

## FDynamicTrailsEmitterReplayData::FDynamicTrailsEmitterReplayData

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2015 · function

```
FDynamicTrailsEmitterReplayData::FDynamicTrailsEmitterReplayData()
```

AST · строки 2015–2025

```
2016 Инициализирует — : PrimitiveCount(0) , VertexCount(0) , IndexCount(0) , IndexStride(0) , TrailDataOffset(-1) , MaxActiveParticleCount(0) , TrailCount(1) , Sheets(1)
2024 Пустое тело функции.
```

<a id="sym-1380742"></a>

## FDynamicTrailsEmitterReplayData::Serialize

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2028 · function

```
void FDynamicTrailsEmitterReplayData::Serialize(FArchive & Ar)
```

AST · строки 2028–2043

```
2031 Вызывает FDynamicSpriteEmitterReplayDataBase::Serialize( Ar )
2033 Операция — Ar << PrimitiveCount
2034 Операция — Ar << VertexCount
2035 Операция — Ar << IndexCount
2036 Операция — Ar << IndexStride
2038 Операция — Ar << TrailDataOffset
2040 Операция — Ar << MaxActiveParticleCount
2041 Операция — Ar << TrailCount
2042 Операция — Ar << Sheets
```

<a id="sym-1380743"></a>

## FDynamicRibbonEmitterReplayData::FDynamicRibbonEmitterReplayData

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2053 · function

```
FDynamicRibbonEmitterReplayData::FDynamicRibbonEmitterReplayData()
```

AST · строки 2053–2057

```
2054 Инициализирует — : FDynamicTrailsEmitterReplayData() , MaxTessellationBetweenParticles(0)
2056 Пустое тело функции.
```

<a id="sym-1380744"></a>

## FDynamicRibbonEmitterReplayData::Serialize

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2060 · function

```
void FDynamicRibbonEmitterReplayData::Serialize(FArchive & Ar)
```

AST · строки 2060–2065

```
2063 Вызывает FDynamicTrailsEmitterReplayData::Serialize( Ar )
2064 Операция — Ar << MaxTessellationBetweenParticles
```

<a id="sym-1380745"></a>

## FDynamicTrailsEmitterData::FDynamicTrailsEmitterData

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2071 · function

```
FDynamicTrailsEmitterData::FDynamicTrailsEmitterData(const UParticleModuleRequired * RequiredModule)
```

AST · строки 2071–2084

```
2071 Инициализирует — : FDynamicSpriteEmitterDataBase(RequiredModule) , LastFramePreRendered(-1) , bClipSourceSegement(false) , bRenderGeometry(true) , bRenderParticles(false) , bRenderTangents(false) , bRenderTessellation(false) , bTextureTileDistance(false) , DistanceTessellationStepSize(12.5f) , TangentTessellationScalar(25.0f) , TextureTileDistance(0.0f)
2083 Пустое тело функции.
```

<a id="sym-1380746"></a>

## FDynamicTrailsEmitterData::~FDynamicTrailsEmitterData

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2086 · prototype

```
FDynamicTrailsEmitterData::~FDynamicTrailsEmitterData()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343409)

<a id="sym-1380747"></a>

## FDynamicTrailsEmitterData::Init

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2089 · prototype

```
void FDynamicTrailsEmitterData::Init(bool bInSelected)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343410)

Комментарий исходника

```
Initialize this emitter's dynamic rendering data, called after source data has been filled in
```

<a id="sym-1380748"></a>

## FDynamicTrailsEmitterData::GetDynamicMeshElementsEmitter

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2091 · prototype

```
void FDynamicTrailsEmitterData::GetDynamicMeshElementsEmitter(const FParticleSystemSceneProxy * Proxy,const FSceneView * View,const FSceneViewFamily & ViewFamily,int32 ViewIndex,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343411)

<a id="sym-1380749"></a>

## FDynamicTrailsEmitterData::RenderDebug

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2093 · prototype

```
void FDynamicTrailsEmitterData::RenderDebug(const FParticleSystemSceneProxy * Proxy,FPrimitiveDrawInterface * PDI,const FSceneView * View,bool bCrosses) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343412)

<a id="sym-1380750"></a>

## FDynamicTrailsEmitterData::FillIndexData

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2096 · prototype

```
int32 FDynamicTrailsEmitterData::FillIndexData(struct FAsyncBufferFillData & Data) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343414)

Комментарий исходника

```
Data fill functions
```

<a id="sym-1380751"></a>

## FDynamicTrailsEmitterData::FillVertexData

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2097 · prototype

```
int32 FDynamicTrailsEmitterData::FillVertexData(struct FAsyncBufferFillData & Data) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343415)

<a id="sym-1380752"></a>

## FDynamicTrailsEmitterData::GetSource

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2100 · function

```
const FDynamicEmitterReplayDataBase & FDynamicTrailsEmitterData::GetSource() const
```

Границы Ctags · строки 2100–2104

```
2102 Вызывает check(SourcePointer)
2103 Возвращает *SourcePointer
```

<a id="sym-1380753"></a>

## FDynamicTrailsEmitterData::GetSourceData

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2106 · function

```
const FDynamicTrailsEmitterReplayData * FDynamicTrailsEmitterData::GetSourceData() const
```

AST · строки 2106–2110

```
2108 Вызывает check(SourcePointer)
2109 Возвращает SourcePointer
```

<a id="sym-1380754"></a>

## FDynamicTrailsEmitterData::DoBufferFill

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2112 · function

```
void FDynamicTrailsEmitterData::DoBufferFill(FAsyncBufferFillData & Me) const
```

AST · строки 2112–2121

```
2114 Если ( Me.VertexCount <= 0 || Me.IndexCount <= 0 || Me.VertexData == NULL || Me.IndexData == NULL )
2116   Завершает вызов без значения
2119 Вызывает FillIndexData(Me)
2120 Вызывает FillVertexData(Me)
```

<a id="sym-1380755"></a>

## FDynamicTrailsEmitterData::GetDynamicVertexStride

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2126 · function

```
int32 FDynamicTrailsEmitterData::GetDynamicVertexStride(ERHIFeatureLevel::Type) const
```

Возвращает результат sizeof с аргументами FParticleBeamTrailVertex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2126–2129

```
2128 Возвращает sizeof(FParticleBeamTrailVertex)
```

<a id="sym-1380756"></a>

## FDynamicTrailsEmitterData::GetDynamicParameterVertexStride

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2134 · function

```
int32 FDynamicTrailsEmitterData::GetDynamicParameterVertexStride() const
```

Возвращает результат sizeof с аргументами FParticleBeamTrailVertexDynamicParameter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2134–2137

```
2136 Возвращает sizeof(FParticleBeamTrailVertexDynamicParameter)
```

<a id="sym-1380757"></a>

## FDynamicTrailsEmitterData::GetIndexAllocInfo

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2142 · prototype

```
void FDynamicTrailsEmitterData::GetIndexAllocInfo(int32 & OutNumIndices,int32 & OutStride) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343413)

Комментарий исходника

```
Gets the number of indices to be allocated for this emitter.
```

<a id="sym-1380758"></a>

## FDynamicRibbonEmitterData::FDynamicRibbonEmitterData

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2163 · function

```
FDynamicRibbonEmitterData::FDynamicRibbonEmitterData(const UParticleModuleRequired * RequiredModule)
```

AST · строки 2163–2166

```
2163 Инициализирует — : FDynamicTrailsEmitterData(RequiredModule)
2165 Пустое тело функции.
```

<a id="sym-1380759"></a>

## FDynamicRibbonEmitterData::~FDynamicRibbonEmitterData

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2168 · prototype

```
FDynamicRibbonEmitterData::~FDynamicRibbonEmitterData()
```

Явное объявление · строки 2168–2168

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1380760"></a>

## FDynamicRibbonEmitterData::Init

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2171 · prototype

```
void FDynamicRibbonEmitterData::Init(bool bInSelected)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343416)

Комментарий исходника

```
Initialize this emitter's dynamic rendering data, called after source data has been filled in
```

<a id="sym-1380761"></a>

## FDynamicRibbonEmitterData::RenderDebug

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2173 · prototype

```
void FDynamicRibbonEmitterData::RenderDebug(const FParticleSystemSceneProxy * Proxy,FPrimitiveDrawInterface * PDI,const FSceneView * View,bool bCrosses) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343417)

<a id="sym-1380762"></a>

## FDynamicRibbonEmitterData::FillVertexData

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2176 · prototype

```
int32 FDynamicRibbonEmitterData::FillVertexData(struct FAsyncBufferFillData & Data) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343418)

Комментарий исходника

```
Data fill functions
```

<a id="sym-1380763"></a>

## FDynamicRibbonEmitterData::GetSourceData

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2181 · function

```
const FDynamicRibbonEmitterReplayData * FDynamicRibbonEmitterData::GetSourceData() const
```

Применяет унарный оператор & к Source и возвращает результат.

AST · строки 2181–2184

```
2183 Возвращает &Source
```

<a id="sym-1380764"></a>

## FDynamicAnimTrailEmitterData::FDynamicAnimTrailEmitterData

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2200 · function

```
FDynamicAnimTrailEmitterData::FDynamicAnimTrailEmitterData(const UParticleModuleRequired * RequiredModule)
```

AST · строки 2200–2203

```
2200 Инициализирует — : FDynamicTrailsEmitterData(RequiredModule)
2202 Пустое тело функции.
```

<a id="sym-1380765"></a>

## FDynamicAnimTrailEmitterData::~FDynamicAnimTrailEmitterData

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2205 · prototype

```
FDynamicAnimTrailEmitterData::~FDynamicAnimTrailEmitterData()
```

Явное объявление · строки 2205–2205

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1380766"></a>

## FDynamicAnimTrailEmitterData::Init

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2208 · prototype

```
void FDynamicAnimTrailEmitterData::Init(bool bInSelected)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343419)

Комментарий исходника

```
Initialize this emitter's dynamic rendering data, called after source data has been filled in
```

<a id="sym-1380767"></a>

## FDynamicAnimTrailEmitterData::RenderDebug

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2210 · prototype

```
void FDynamicAnimTrailEmitterData::RenderDebug(const FParticleSystemSceneProxy * Proxy,FPrimitiveDrawInterface * PDI,const FSceneView * View,bool bCrosses) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343427)

<a id="sym-1380768"></a>

## FDynamicAnimTrailEmitterData::FillVertexData

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2213 · prototype

```
int32 FDynamicAnimTrailEmitterData::FillVertexData(struct FAsyncBufferFillData & Data) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343428)

Комментарий исходника

```
Data fill functions
```

<a id="sym-1380769"></a>

## FParticleDynamicData::FParticleDynamicData

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2231 · function

```
FParticleDynamicData::FParticleDynamicData()
```

AST · строки 2231–2234

```
2232 Инициализирует — : DynamicEmitterDataArray()
2233 Пустое тело функции.
```

<a id="sym-1380770"></a>

## FParticleDynamicData::~FParticleDynamicData

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2236 · function

```
FParticleDynamicData::~FParticleDynamicData()
```

Передаёт управление ClearEmitterDataArray без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2236–2239

```
2238 Вызывает ClearEmitterDataArray()
```

<a id="sym-1380771"></a>

## FParticleDynamicData::operator new

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2242 · prototype

```
void * FParticleDynamicData::operator new(size_t Size)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341999)

Комментарий исходника

```
Custom new/delete with recycling
```

<a id="sym-1380772"></a>

## FParticleDynamicData::operator delete

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2243 · prototype

```
void FParticleDynamicData::operator delete(void * RawMemory,size_t Size)
```

[Разбор связанной реализации](symbols-1342.md#sym-1342000)

<a id="sym-1380773"></a>

## FParticleDynamicData::ClearEmitterDataArray

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2245 · function

```
void FParticleDynamicData::ClearEmitterDataArray()
```

AST · строки 2245–2253

```
2247 Цикл — for (int32 Index = 0; Index < DynamicEmitterDataArray.Num(); Index++)
2249   Объявляет — FDynamicEmitterDataBase* Data = DynamicEmitterDataArray[Index];
2250   Операция — delete Data
2252 Вызывает DynamicEmitterDataArray.Reset()
```

<a id="sym-1380774"></a>

## FParticleDynamicData::GetMemoryFootprint

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2255 · function

```
uint32 FParticleDynamicData::GetMemoryFootprint(void) const
```

AST · строки 2255–2255

```
2255 Возвращает ( sizeof( *this ) + DynamicEmitterDataArray.GetAllocatedSize() )
```

<a id="sym-1380775"></a>

## FParticleMemoryStatManager::ResetParticleMemoryMaxValues

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2330 · prototype

```
void FParticleMemoryStatManager::ResetParticleMemoryMaxValues()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342276)

<a id="sym-1380776"></a>

## FParticleMemoryStatManager::DumpParticleMemoryStats

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2332 · prototype

```
void FParticleMemoryStatManager::DumpParticleMemoryStats(FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342277)

<a id="sym-1380777"></a>

## FParticleMemoryStatManager::UpdateStats

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2337 · prototype

```
void FParticleMemoryStatManager::UpdateStats()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342278)

Комментарий исходника

```
Update the stats for all particle system components
```

<a id="sym-1380778"></a>

## FNullDynamicParameterVertexBuffer::InitRHI

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2348 · function

```
void FNullDynamicParameterVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 2348–2364

```
2351 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(TEXT("FNullDynamicParameterVertexBuffer"), sizeof(FParticleVertexDynamicParameter)) .AddUsage(EBufferUsageFlags::Static) .SetInitialState(ERHIAccess::VertexOrIndexBuffer) .SetInitActionInitializer();
2357 Объявляет — FParticleVertexDynamicParameter Value;
2358 Записывает в Value.DynamicValue[0] значение Value.DynamicValue[1] = Value.DynamicValue[2] = Value.DynamicValue[3] = 1.0f
2360 Объявляет — FRHIBufferInitializer Initializer = RHICmdList.CreateBufferInitializer(CreateDesc);
2361 Вызывает Initializer.WriteData(&Value, sizeof(Value))
2363 Записывает в VertexBufferRHI значение Initializer.Finalize()
```

<a id="sym-1380779"></a>

## GetParticleBaseSize

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2370 · function

```
FVector3f GetParticleBaseSize(const FBaseParticle & Particle,bool bKeepFlipScale=false)
```

AST · строки 2370–2373

```
2372 Возвращает bKeepFlipScale ? Particle.BaseSize : FVector3f(FMath::Abs(Particle.BaseSize.X), FMath::Abs(Particle.BaseSize.Y), FMath::Abs(Particle.BaseSize.Z))
```

<a id="sym-1380780"></a>

## GetParticleSizeWithUVFlipInSign

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2375 · function

```
FVector2D GetParticleSizeWithUVFlipInSign(const FBaseParticle & Particle,const FVector2D & ScaledSize)
```

Возвращает результат FVector2D с аргументами  Particle.BaseSize.X >= 0.0f ? ScaledSize.X : -ScaledSize.X, Particle.BaseSize.Y >= 0.0f ? ScaledSize.Y : -ScaledSize.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2375–2380

```
2377 Возвращает FVector2D( Particle.BaseSize.X >= 0.0f ? ScaledSize.X : -ScaledSize.X, Particle.BaseSize.Y >= 0.0f ? ScaledSize.Y : -ScaledSize.Y)
```

<a id="sym-1380781"></a>

## FParticleResetContext::AddTemplate

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2421 · prototype

```
void FParticleResetContext::AddTemplate(class UParticleSystem * Template)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343301)

<a id="sym-1380782"></a>

## FParticleResetContext::AddTemplate

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2422 · prototype

```
void FParticleResetContext::AddTemplate(class UParticleModule * Module)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343302)

<a id="sym-1380783"></a>

## FParticleResetContext::AddTemplate

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2423 · prototype

```
void FParticleResetContext::AddTemplate(class UParticleEmitter * Emitter)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343303)

<a id="sym-1380784"></a>

## FParticleResetContext::~FParticleResetContext

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2424 · prototype

```
FParticleResetContext::~FParticleResetContext()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343304)

<a id="sym-1380785"></a>

## FParticleSystemCustomVersion::FParticleSystemCustomVersion

Source/Runtime/Engine/Public/ParticleHelper.h, строка 2446 · function

```
FParticleSystemCustomVersion::FParticleSystemCustomVersion()
```

AST · строки 2446–2446

```
2446 Пустое тело функции.
```

<a id="sym-1380786"></a>

## FParticleTexCoordVertexBuffer::InitRHI

Source/Runtime/Engine/Public/ParticleResources.h, строка 23 · prototype

```
void FParticleTexCoordVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342986)

<a id="sym-1380787"></a>

## FParticleEightTexCoordVertexBuffer::InitRHI

Source/Runtime/Engine/Public/ParticleResources.h, строка 32 · prototype

```
void FParticleEightTexCoordVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342987)

<a id="sym-1380788"></a>

## FParticleIndexBuffer::InitRHI

Source/Runtime/Engine/Public/ParticleResources.h, строка 43 · prototype

```
void FParticleIndexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342988)

<a id="sym-1380789"></a>

## FSixTriangleParticleIndexBuffer::InitRHI

Source/Runtime/Engine/Public/ParticleResources.h, строка 52 · prototype

```
void FSixTriangleParticleIndexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342989)

<a id="sym-1380790"></a>

## FParticleScratchVertexBuffer::GetShaderParam

Source/Runtime/Engine/Public/ParticleResources.h, строка 69 · prototype

```
FParticleShaderParamRef FParticleScratchVertexBuffer::GetShaderParam()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342991)

<a id="sym-1380791"></a>

## FParticleScratchVertexBuffer::GetBufferParam

Source/Runtime/Engine/Public/ParticleResources.h, строка 70 · prototype

```
FParticleBufferParamRef FParticleScratchVertexBuffer::GetBufferParam()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342992)

<a id="sym-1380792"></a>

## FParticleScratchVertexBuffer::InitRHI

Source/Runtime/Engine/Public/ParticleResources.h, строка 72 · prototype

```
void FParticleScratchVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1343.md#sym-1342990)

<a id="sym-1380793"></a>

## FParticleScratchVertexBuffer::ReleaseRHI

Source/Runtime/Engine/Public/ParticleResources.h, строка 73 · prototype

```
void FParticleScratchVertexBuffer::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1343.md#sym-1342993)

<a id="sym-1380794"></a>

## FParticleSystemSceneProxyDesc::FParticleSystemSceneProxyDesc

Source/Runtime/Engine/Public/ParticleSystemSceneProxy.h, строка 19 · prototype

```
FParticleSystemSceneProxyDesc::FParticleSystemSceneProxyDesc()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341394)

<a id="sym-1380795"></a>

## FParticleSystemSceneProxyDesc::FParticleSystemSceneProxyDesc

Source/Runtime/Engine/Public/ParticleSystemSceneProxy.h, строка 20 · prototype

```
FParticleSystemSceneProxyDesc::FParticleSystemSceneProxyDesc(UParticleSystemComponent & Component,FParticleDynamicData * InDynamicData,bool InbCanBeOccluded)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341395)

<a id="sym-1380796"></a>

## FParticleSystemSceneProxyDesc::GetUsedMaterials

Source/Runtime/Engine/Public/ParticleSystemSceneProxy.h, строка 31 · prototype

```
void FParticleSystemSceneProxyDesc::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials=false) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341396)

<a id="sym-1380797"></a>

## FParticleSystemSceneProxy::GetTypeHash

Source/Runtime/Engine/Public/ParticleSystemSceneProxy.h, строка 39 · prototype

```
SIZE_T FParticleSystemSceneProxy::GetTypeHash() const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341398)

<a id="sym-1380798"></a>

## FParticleSystemSceneProxy::FParticleSystemSceneProxy

Source/Runtime/Engine/Public/ParticleSystemSceneProxy.h, строка 42 · prototype

```
FParticleSystemSceneProxy::FParticleSystemSceneProxy(const FParticleSystemSceneProxyDesc & Desc)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341397)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1380799"></a>

## FParticleSystemSceneProxy::~FParticleSystemSceneProxy

Source/Runtime/Engine/Public/ParticleSystemSceneProxy.h, строка 43 · prototype

```
FParticleSystemSceneProxy::~FParticleSystemSceneProxy()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341399)

<a id="sym-1380800"></a>

## FParticleSystemSceneProxy::CanBeOccluded

Source/Runtime/Engine/Public/ParticleSystemSceneProxy.h, строка 46 · function

```
bool FParticleSystemSceneProxy::CanBeOccluded() const
```

AST · строки 46–49

```
48 Возвращает bCanBeOccluded ? !MaterialRelevance.bDisableDepthTest : false
```

<a id="sym-1380801"></a>

## FParticleSystemSceneProxy::HasCustomOcclusionBounds

Source/Runtime/Engine/Public/ParticleSystemSceneProxy.h, строка 56 · function

```
bool FParticleSystemSceneProxy::HasCustomOcclusionBounds() const
```

AST · строки 56–59

```
58 Возвращает bCanBeOccluded ? bHasCustomOcclusionBounds : FPrimitiveSceneProxy::HasCustomOcclusionBounds()
```

<a id="sym-1380802"></a>

## FParticleSystemSceneProxy::GetCustomOcclusionBounds

Source/Runtime/Engine/Public/ParticleSystemSceneProxy.h, строка 66 · function

```
FBoxSphereBounds FParticleSystemSceneProxy::GetCustomOcclusionBounds() const
```

AST · строки 66–69

```
68 Возвращает bCanBeOccluded ? OcclusionBounds.TransformBy(GetLocalToWorld()) : FPrimitiveSceneProxy::GetCustomOcclusionBounds()
```

<a id="sym-1380803"></a>

## FParticleSystemSceneProxy::GetDynamicMeshElements

Source/Runtime/Engine/Public/ParticleSystemSceneProxy.h, строка 71 · prototype

```
void FParticleSystemSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341401)

<a id="sym-1380804"></a>

## FParticleSystemSceneProxy::GetViewRelevance

Source/Runtime/Engine/Public/ParticleSystemSceneProxy.h, строка 72 · prototype

```
FPrimitiveViewRelevance FParticleSystemSceneProxy::GetViewRelevance(const FSceneView * View) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341411)

<a id="sym-1380805"></a>

## FParticleSystemSceneProxy::OnTransformChanged

Source/Runtime/Engine/Public/ParticleSystemSceneProxy.h, строка 73 · prototype

```
void FParticleSystemSceneProxy::OnTransformChanged(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341412)

<a id="sym-1380806"></a>

## FParticleSystemSceneProxy::GatherSimpleLights

Source/Runtime/Engine/Public/ParticleSystemSceneProxy.h, строка 76 · prototype

```
void FParticleSystemSceneProxy::GatherSimpleLights(const FSceneViewFamily & ViewFamily,FSimpleLightArray & OutParticleLights) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341414)

Комментарий исходника

```
Gathers simple lights for this emitter.
```

<a id="sym-1380807"></a>

## FParticleSystemSceneProxy::CreateRenderThreadResources

Source/Runtime/Engine/Public/ParticleSystemSceneProxy.h, строка 82 · prototype

```
void FParticleSystemSceneProxy::CreateRenderThreadResources(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341402)

Комментарий исходника

```
Called when the rendering thread adds the proxy to the scene.
This function allows for generating renderer-side resources.
```

<a id="sym-1380808"></a>

## FParticleSystemSceneProxy::ReleaseRenderThreadResources

Source/Runtime/Engine/Public/ParticleSystemSceneProxy.h, строка 87 · prototype

```
void FParticleSystemSceneProxy::ReleaseRenderThreadResources()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341403)

Комментарий исходника

```
Called when the rendering thread removes the dynamic data from the scene.
```

<a id="sym-1380809"></a>

## FParticleSystemSceneProxy::UpdateData

Source/Runtime/Engine/Public/ParticleSystemSceneProxy.h, строка 89 · prototype

```
void FParticleSystemSceneProxy::UpdateData(FParticleDynamicData * NewDynamicData)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341406)

<a id="sym-1380810"></a>

## FParticleSystemSceneProxy::UpdateData_RenderThread

Source/Runtime/Engine/Public/ParticleSystemSceneProxy.h, строка 90 · prototype

```
void FParticleSystemSceneProxy::UpdateData_RenderThread(FParticleDynamicData * NewDynamicData)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341408)

<a id="sym-1380811"></a>

## FParticleSystemSceneProxy::GetDynamicData

Source/Runtime/Engine/Public/ParticleSystemSceneProxy.h, строка 92 · function

```
FParticleDynamicData * FParticleSystemSceneProxy::GetDynamicData()
```

AST · строки 92–95

```
94 Возвращает DynamicData
```

<a id="sym-1380812"></a>

## FParticleSystemSceneProxy::GetLastDynamicData

Source/Runtime/Engine/Public/ParticleSystemSceneProxy.h, строка 97 · function

```
FParticleDynamicData * FParticleSystemSceneProxy::GetLastDynamicData()
```

AST · строки 97–100

```
99 Возвращает LastDynamicData
```

<a id="sym-1380813"></a>

## FParticleSystemSceneProxy::SetLastDynamicData

Source/Runtime/Engine/Public/ParticleSystemSceneProxy.h, строка 102 · function

```
void FParticleSystemSceneProxy::SetLastDynamicData(FParticleDynamicData * InLastDynamicData)
```

Выполняет присваивание LastDynamicData из InLastDynamicData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 102–105

```
104 Записывает в LastDynamicData значение InLastDynamicData
```

<a id="sym-1380814"></a>

## FParticleSystemSceneProxy::GetMemoryFootprint

Source/Runtime/Engine/Public/ParticleSystemSceneProxy.h, строка 107 · function

```
uint32 FParticleSystemSceneProxy::GetMemoryFootprint(void) const
```

AST · строки 107–107

```
107 Возвращает ( sizeof( *this ) + GetAllocatedSize() )
```

<a id="sym-1380815"></a>

## FParticleSystemSceneProxy::GetAllocatedSize

Source/Runtime/Engine/Public/ParticleSystemSceneProxy.h, строка 108 · function

```
uint32 FParticleSystemSceneProxy::GetAllocatedSize(void) const
```

AST · строки 108–113

```
110 Объявляет — uint32 AdditionalSize = (uint32)FPrimitiveSceneProxy::GetAllocatedSize();
112 Возвращает ( AdditionalSize )
```

<a id="sym-1380816"></a>

## FParticleSystemSceneProxy::DetermineLODDistance

Source/Runtime/Engine/Public/ParticleSystemSceneProxy.h, строка 116 · prototype

```
void FParticleSystemSceneProxy::DetermineLODDistance(const FSceneView * View,int32 FrameNumber)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341409)

Комментарий исходника

```
@param FrameNumber from ViewFamily.FrameNumber
```

<a id="sym-1380817"></a>

## FParticleSystemSceneProxy::UpdateWorldSpacePrimitiveUniformBuffer

Source/Runtime/Engine/Public/ParticleSystemSceneProxy.h, строка 123 · prototype

```
void FParticleSystemSceneProxy::UpdateWorldSpacePrimitiveUniformBuffer(FRHICommandListBase & RHICmdList) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341413)

Комментарий исходника

```
Called by dynamic emitter data during initialization to make sure the
world space primitive uniform buffer is up-to-date.
Only called in the rendering thread.
```

<a id="sym-1380818"></a>

## FParticleSystemSceneProxy::GetObjectPositionAndScale

Source/Runtime/Engine/Public/ParticleSystemSceneProxy.h, строка 126 · prototype

```
void FParticleSystemSceneProxy::GetObjectPositionAndScale(const FSceneView & View,FVector2D & ObjectNDCPosition,FVector2D & ObjectMacroUVScales) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341410)

Комментарий исходника

```
Object position in post projection space.
```

<a id="sym-1380819"></a>

## FParticleSystemSceneProxy::GetWorldToLocal

Source/Runtime/Engine/Public/ParticleSystemSceneProxy.h, строка 130 · function

```
FMatrix FParticleSystemSceneProxy::GetWorldToLocal() const
```

AST · строки 130–130

```
130 Возвращает GetLocalToWorld().Inverse()
```

<a id="sym-1380820"></a>

## FParticleSystemSceneProxy::GetCastShadow

Source/Runtime/Engine/Public/ParticleSystemSceneProxy.h, строка 131 · function

```
bool FParticleSystemSceneProxy::GetCastShadow() const
```

AST · строки 131–131

```
131 Возвращает bCastShadow
```

<a id="sym-1380821"></a>

## FParticleSystemSceneProxy::GetMaterialRelevance

Source/Runtime/Engine/Public/ParticleSystemSceneProxy.h, строка 132 · function

```
const FMaterialRelevance & FParticleSystemSceneProxy::GetMaterialRelevance() const
```

Границы Ctags · строки 132–135

```
134 Возвращает MaterialRelevance
```

<a id="sym-1380822"></a>

## FParticleSystemSceneProxy::GetPendingLODDistance

Source/Runtime/Engine/Public/ParticleSystemSceneProxy.h, строка 136 · function

```
float FParticleSystemSceneProxy::GetPendingLODDistance() const
```

AST · строки 136–136

```
136 Возвращает PendingLODDistance
```

<a id="sym-1380823"></a>

## FParticleSystemSceneProxy::SetVisualizeLODIndex

Source/Runtime/Engine/Public/ParticleSystemSceneProxy.h, строка 137 · function

```
void FParticleSystemSceneProxy::SetVisualizeLODIndex(int32 InVisualizeLODIndex)
```

Выполняет присваивание VisualizeLODIndex из InVisualizeLODIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 137–137

```
137 Записывает в VisualizeLODIndex значение InVisualizeLODIndex
```

<a id="sym-1380824"></a>

## FParticleSystemSceneProxy::GetVisualizeLODIndex

Source/Runtime/Engine/Public/ParticleSystemSceneProxy.h, строка 138 · function

```
int32 FParticleSystemSceneProxy::GetVisualizeLODIndex() const
```

AST · строки 138–138

```
138 Возвращает VisualizeLODIndex
```

<a id="sym-1380825"></a>

## FParticleSystemSceneProxy::GetWorldSpacePrimitiveUniformBuffer

Source/Runtime/Engine/Public/ParticleSystemSceneProxy.h, строка 140 · function

```
FRHIUniformBuffer * FParticleSystemSceneProxy::GetWorldSpacePrimitiveUniformBuffer() const
```

Возвращает результат WorldSpacePrimitiveUniformBuffer.GetUniformBufferRHI без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–140

```
140 Возвращает WorldSpacePrimitiveUniformBuffer.GetUniformBufferRHI()
```

<a id="sym-1380826"></a>

## FParticleSystemSceneProxy::GetDeselectedWireframeMatInst

Source/Runtime/Engine/Public/ParticleSystemSceneProxy.h, строка 142 · function

```
const FColoredMaterialRenderProxy * FParticleSystemSceneProxy::GetDeselectedWireframeMatInst() const
```

AST · строки 142–142

```
142 Возвращает DeselectedWireframeMaterialInstance
```

<a id="sym-1380827"></a>

## FParticleSystemSceneProxy::GetPooledMeshBatch

Source/Runtime/Engine/Public/ParticleSystemSceneProxy.h, строка 145 · prototype

```
FMeshBatch * FParticleSystemSceneProxy::GetPooledMeshBatch()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341400)

Комментарий исходника

```
Gets a mesh batch from the pool.
```

<a id="sym-1380828"></a>

## FParticleSystemSceneProxy::GetFeatureLevel

Source/Runtime/Engine/Public/ParticleSystemSceneProxy.h, строка 150 · function

```
ERHIFeatureLevel::Type FParticleSystemSceneProxy::GetFeatureLevel() const
```

AST · строки 150–150

```
150 Возвращает FeatureLevel
```

<a id="sym-1380829"></a>

## FParticleSystemSceneProxy::CreateRenderThreadResourcesForEmitterData

Source/Runtime/Engine/Public/ParticleSystemSceneProxy.h, строка 156 · prototype

```
void FParticleSystemSceneProxy::CreateRenderThreadResourcesForEmitterData()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341404)

Комментарий исходника

```
Allows dynamic emitter data to create render thread resources.
```

<a id="sym-1380830"></a>

## FParticleSystemSceneProxy::ReleaseRenderThreadResourcesForEmitterData

Source/Runtime/Engine/Public/ParticleSystemSceneProxy.h, строка 161 · prototype

```
void FParticleSystemSceneProxy::ReleaseRenderThreadResourcesForEmitterData()
```

[Разбор связанной реализации](symbols-1342.md#sym-1341405)

Комментарий исходника

```
Allows dynamic emitter data to release render thread resources.
```

<a id="sym-1380831"></a>

## FParticleVertexFactoryBase::FParticleVertexFactoryBase

Source/Runtime/Engine/Public/ParticleVertexFactory.h, строка 33 · function

```
FParticleVertexFactoryBase::FParticleVertexFactoryBase(ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 33–36

```
34 Инициализирует — : FVertexFactory(InFeatureLevel)
35 Пустое тело функции.
```

<a id="sym-1380832"></a>

## FParticleVertexFactoryBase::FParticleVertexFactoryBase

Source/Runtime/Engine/Public/ParticleVertexFactory.h, строка 39 · function

```
FParticleVertexFactoryBase::FParticleVertexFactoryBase(EParticleVertexFactoryType Type,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 39–42

```
40 Инициализирует — : FVertexFactory(InFeatureLevel)
41 Пустое тело функции.
```

<a id="sym-1380833"></a>

## FParticleVertexFactoryBase::ModifyCompilationEnvironment

Source/Runtime/Engine/Public/ParticleVertexFactory.h, строка 44 · function

```
void FParticleVertexFactoryBase::ModifyCompilationEnvironment(const FVertexFactoryShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 44–48

```
46 Вызывает FVertexFactory::ModifyCompilationEnvironment(Parameters, OutEnvironment)
47 Вызывает OutEnvironment.SetDefine(TEXT("PARTICLE_FACTORY"),TEXT("1"))
```

<a id="sym-1380834"></a>

## FParticleVertexFactoryBase::GetParticleFactoryType

Source/Runtime/Engine/Public/ParticleVertexFactory.h, строка 51 · function

```
EParticleVertexFactoryType FParticleVertexFactoryBase::GetParticleFactoryType() const
```

AST · строки 51–54

```
53 Возвращает ParticleFactoryType
```

<a id="sym-1380835"></a>

## FParticleVertexFactoryBase::SetParticleFactoryType

Source/Runtime/Engine/Public/ParticleVertexFactory.h, строка 56 · function

```
void FParticleVertexFactoryBase::SetParticleFactoryType(EParticleVertexFactoryType InType)
```

Выполняет присваивание ParticleFactoryType из InType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–59

```
58 Записывает в ParticleFactoryType значение InType
```

<a id="sym-1380836"></a>

## FParticleVertexFactoryBase::GetFeatureLevel

Source/Runtime/Engine/Public/ParticleVertexFactory.h, строка 61 · function

```
ERHIFeatureLevel::Type FParticleVertexFactoryBase::GetFeatureLevel() const
```

AST · строки 61–61

```
61 Вызывает check(HasValidFeatureLevel())
61 Возвращает FRenderResource::GetFeatureLevel()
```

<a id="sym-1380837"></a>

## FParticleSpriteVertexFactory::DECLARE_VERTEX_FACTORY_TYPE

Source/Runtime/Engine/Public/ParticleVertexFactory.h, строка 96 · prototype

```
FParticleSpriteVertexFactory::DECLARE_VERTEX_FACTORY_TYPE(FParticleSpriteVertexFactory)
```

[Одноимённые определения макроса](macros.md#macro-385)

<a id="sym-1380838"></a>

## FParticleSpriteVertexFactory::FParticleSpriteVertexFactory

Source/Runtime/Engine/Public/ParticleVertexFactory.h, строка 101 · function

```
FParticleSpriteVertexFactory::FParticleSpriteVertexFactory(EParticleVertexFactoryType InType,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 101–109

```
102 Инициализирует — : FParticleVertexFactoryBase(InType, InFeatureLevel), NumVertsInInstanceBuffer(0), NumCutoutVerticesPerFrame(0), CutoutGeometrySRV(nullptr), bCustomAlignment(false), bUsesDynamicParameter(true), DynamicParameterStride(0)
109 Пустое тело функции.
```

<a id="sym-1380839"></a>

## FParticleSpriteVertexFactory::FParticleSpriteVertexFactory

Source/Runtime/Engine/Public/ParticleVertexFactory.h, строка 111 · function

```
FParticleSpriteVertexFactory::FParticleSpriteVertexFactory(ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 111–119

```
112 Инициализирует — : FParticleVertexFactoryBase(PVFT_MAX, InFeatureLevel), NumVertsInInstanceBuffer(0), NumCutoutVerticesPerFrame(0), CutoutGeometrySRV(nullptr), bCustomAlignment(false), bUsesDynamicParameter(true), DynamicParameterStride(0)
119 Пустое тело функции.
```

<a id="sym-1380840"></a>

## FParticleSpriteVertexFactory::InitRHI

Source/Runtime/Engine/Public/ParticleVertexFactory.h, строка 122 · prototype

```
void FParticleSpriteVertexFactory::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343549)

Комментарий исходника

```
FRenderResource interface.
```

<a id="sym-1380841"></a>

## FParticleSpriteVertexFactory::RendersPrimitivesAsCameraFacingSprites

Source/Runtime/Engine/Public/ParticleVertexFactory.h, строка 124 · function

```
bool FParticleSpriteVertexFactory::RendersPrimitivesAsCameraFacingSprites() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 124–124

```
124 Возвращает true
```

<a id="sym-1380842"></a>

## FParticleSpriteVertexFactory::ShouldCompilePermutation

Source/Runtime/Engine/Public/ParticleVertexFactory.h, строка 129 · prototype

```
bool FParticleSpriteVertexFactory::ShouldCompilePermutation(const FVertexFactoryShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343545)

Комментарий исходника

```
Should we cache the material's shadertype on this platform with this vertex factory?
```

<a id="sym-1380843"></a>

## FParticleSpriteVertexFactory::ModifyCompilationEnvironment

Source/Runtime/Engine/Public/ParticleVertexFactory.h, строка 134 · prototype

```
void FParticleSpriteVertexFactory::ModifyCompilationEnvironment(const FVertexFactoryShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343546)

Комментарий исходника

```
Can be overridden by FVertexFactory subclasses to modify their compile environment just before compilation occurs.
```

<a id="sym-1380844"></a>

## FParticleSpriteVertexFactory::GetPSOPrecacheVertexFetchElements

Source/Runtime/Engine/Public/ParticleVertexFactory.h, строка 139 · prototype

```
void FParticleSpriteVertexFactory::GetPSOPrecacheVertexFetchElements(EVertexInputStreamType VertexInputStreamType,FVertexDeclarationElementList & Elements)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343547)

Комментарий исходника

```
Get vertex elements used when during PSO precaching materials using this vertex factory type
```

<a id="sym-1380845"></a>

## FParticleSpriteVertexFactory::GetPSOPrecacheVertexDeclaration

Source/Runtime/Engine/Public/ParticleVertexFactory.h, строка 140 · prototype

```
FRHIVertexDeclaration * FParticleSpriteVertexFactory::GetPSOPrecacheVertexDeclaration(bool bUsesDynamicParameter)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343548)

<a id="sym-1380846"></a>

## FParticleSpriteVertexFactory::SetInstanceBuffer

Source/Runtime/Engine/Public/ParticleVertexFactory.h, строка 145 · prototype

```
void FParticleSpriteVertexFactory::SetInstanceBuffer(const FVertexBuffer * InInstanceBuffer,uint32 StreamOffset,uint32 Stride)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343551)

Комментарий исходника

```
Set the source vertex buffer that contains particle instance data.
```

<a id="sym-1380847"></a>

## FParticleSpriteVertexFactory::SetTexCoordBuffer

Source/Runtime/Engine/Public/ParticleVertexFactory.h, строка 147 · prototype

```
void FParticleSpriteVertexFactory::SetTexCoordBuffer(const FVertexBuffer * InTexCoordBuffer)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343552)

<a id="sym-1380848"></a>

## FParticleSpriteVertexFactory::SetNumVertsInInstanceBuffer

Source/Runtime/Engine/Public/ParticleVertexFactory.h, строка 149 · function

```
void FParticleSpriteVertexFactory::SetNumVertsInInstanceBuffer(int32 InNumVertsInInstanceBuffer)
```

Выполняет присваивание NumVertsInInstanceBuffer из InNumVertsInInstanceBuffer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 149–152

```
151 Записывает в NumVertsInInstanceBuffer значение InNumVertsInInstanceBuffer
```

<a id="sym-1380849"></a>

## FParticleSpriteVertexFactory::SetDynamicParameterBuffer

Source/Runtime/Engine/Public/ParticleVertexFactory.h, строка 157 · prototype

```
void FParticleSpriteVertexFactory::SetDynamicParameterBuffer(const FVertexBuffer * InDynamicParameterBuffer,uint32 StreamOffset,uint32 Stride)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343553)

Комментарий исходника

```
Set the source vertex buffer that contains particle dynamic parameter data.
```

<a id="sym-1380850"></a>

## FParticleSpriteVertexFactory::SetUsesDynamicParameter

Source/Runtime/Engine/Public/ParticleVertexFactory.h, строка 158 · function

```
void FParticleSpriteVertexFactory::SetUsesDynamicParameter(bool bInUsesDynamicParameter,uint32 Stride)
```

AST · строки 158–162

```
160 Записывает в bUsesDynamicParameter значение bInUsesDynamicParameter
161 Записывает в DynamicParameterStride значение Stride
```

<a id="sym-1380851"></a>

## FParticleSpriteVertexFactory::SetSpriteUniformBuffer

Source/Runtime/Engine/Public/ParticleVertexFactory.h, строка 167 · function

```
void FParticleSpriteVertexFactory::SetSpriteUniformBuffer(const FParticleSpriteUniformBufferRef & InSpriteUniformBuffer)
```

Выполняет присваивание SpriteUniformBuffer из InSpriteUniformBuffer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 167–170

```
169 Записывает в SpriteUniformBuffer значение InSpriteUniformBuffer
```

<a id="sym-1380852"></a>

## FParticleSpriteVertexFactory::GetSpriteUniformBuffer

Source/Runtime/Engine/Public/ParticleVertexFactory.h, строка 175 · function

```
FRHIUniformBuffer * FParticleSpriteVertexFactory::GetSpriteUniformBuffer()
```

AST · строки 175–178

```
177 Возвращает SpriteUniformBuffer
```

<a id="sym-1380853"></a>

## FParticleSpriteVertexFactory::SetCutoutParameters

Source/Runtime/Engine/Public/ParticleVertexFactory.h, строка 180 · function

```
void FParticleSpriteVertexFactory::SetCutoutParameters(int32 InNumCutoutVerticesPerFrame,FRHIShaderResourceView * InCutoutGeometrySRV)
```

AST · строки 180–184

```
182 Записывает в NumCutoutVerticesPerFrame значение InNumCutoutVerticesPerFrame
183 Записывает в CutoutGeometrySRV значение InCutoutGeometrySRV
```

<a id="sym-1380854"></a>

## FParticleSpriteVertexFactory::GetNumCutoutVerticesPerFrame

Source/Runtime/Engine/Public/ParticleVertexFactory.h, строка 186 · function

```
int32 FParticleSpriteVertexFactory::GetNumCutoutVerticesPerFrame() const
```

AST · строки 186–186

```
186 Возвращает NumCutoutVerticesPerFrame
```

<a id="sym-1380855"></a>

## FParticleSpriteVertexFactory::GetCutoutGeometrySRV

Source/Runtime/Engine/Public/ParticleVertexFactory.h, строка 187 · function

```
FRHIShaderResourceView * FParticleSpriteVertexFactory::GetCutoutGeometrySRV() const
```

AST · строки 187–187

```
187 Возвращает CutoutGeometrySRV
```

<a id="sym-1380856"></a>

## FParticleSpriteVertexFactory::SetCustomAlignment

Source/Runtime/Engine/Public/ParticleVertexFactory.h, строка 189 · function

```
void FParticleSpriteVertexFactory::SetCustomAlignment(bool bAlign)
```

Выполняет присваивание bCustomAlignment из bAlign. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 189–192

```
191 Записывает в bCustomAlignment значение bAlign
```

<a id="sym-1380857"></a>

## FParticleSpriteVertexFactory::GetCustomAlignment

Source/Runtime/Engine/Public/ParticleVertexFactory.h, строка 194 · function

```
bool FParticleSpriteVertexFactory::GetCustomAlignment()
```

AST · строки 194–197

```
196 Возвращает bCustomAlignment
```

<a id="sym-1380858"></a>

## FParticleSpriteVertexFactory::InitStreams

Source/Runtime/Engine/Public/ParticleVertexFactory.h, строка 201 · prototype

```
void FParticleSpriteVertexFactory::InitStreams()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343550)

Комментарий исходника

```
Initialize streams for this vertex factory.
```

<a id="sym-1380859"></a>

## QualityLevelProperty::QualityLevelToFName

Source/Runtime/Engine/Public/PerQualityLevelProperties.h, строка 47 · prototype

```
FName QualityLevelProperty::QualityLevelToFName(int32 QL)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343721)

<a id="sym-1380860"></a>

## QualityLevelProperty::FNameToQualityLevel

Source/Runtime/Engine/Public/PerQualityLevelProperties.h, строка 48 · prototype

```
int32 QualityLevelProperty::FNameToQualityLevel(FName QL)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343722)

<a id="sym-1380861"></a>

## QualityLevelProperty::ConvertQualityLevelData

Source/Runtime/Engine/Public/PerQualityLevelProperties.h, строка 50 · prototype

```
TMap<int32,_ValueType> QualityLevelProperty::ConvertQualityLevelData(const TMap<EPerQualityLevels,_ValueType> & Data)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343719)

<a id="sym-1380862"></a>

## QualityLevelProperty::ConvertQualtiyLevelData

Source/Runtime/Engine/Public/PerQualityLevelProperties.h, строка 53 · function

```
TMap<int32,_ValueType> QualityLevelProperty::ConvertQualtiyLevelData(const TMap<EPerQualityLevels,_ValueType> & Data)
```

Возвращает результат ConvertQualityLevelData с аргументами Data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает ConvertQualityLevelData(Data)
```

<a id="sym-1380863"></a>

## QualityLevelProperty::ConvertQualityLevelData

Source/Runtime/Engine/Public/PerQualityLevelProperties.h, строка 58 · prototype

```
TMap<EPerQualityLevels,_ValueType> QualityLevelProperty::ConvertQualityLevelData(const TMap<int32,_ValueType> & Data)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343720)

<a id="sym-1380864"></a>

## QualityLevelProperty::ConvertQualtiyLevelData

Source/Runtime/Engine/Public/PerQualityLevelProperties.h, строка 61 · function

```
TMap<EPerQualityLevels,_ValueType> QualityLevelProperty::ConvertQualtiyLevelData(const TMap<int32,_ValueType> & Data)
```

Возвращает результат ConvertQualityLevelData с аргументами Data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает ConvertQualityLevelData(Data)
```

<a id="sym-1380865"></a>

## QualityLevelProperty::GetEnginePlatformsForPlatformOrGroupName

Source/Runtime/Engine/Public/PerQualityLevelProperties.h, строка 74 · prototype

```
TArray<FName> QualityLevelProperty::GetEnginePlatformsForPlatformOrGroupName(const FString & InPlatformName)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343723)

<a id="sym-1380866"></a>

## QualityLevelProperty::PerPlatformOverrideMapping

Source/Runtime/Engine/Public/PerQualityLevelProperties.h, строка 75 · prototype

```
FSupportedQualityLevelArray QualityLevelProperty::PerPlatformOverrideMapping(FString & InPlatformName,UObject * RequestingAsset=nullptr)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343724)

<a id="sym-1380867"></a>

## FPerQualityLevelProperty::FPerQualityLevelProperty

Source/Runtime/Engine/Public/PerQualityLevelProperties.h, строка 85 · function

```
FPerQualityLevelProperty::FPerQualityLevelProperty()
```

AST · строки 85–87

```
86 Пустое тело функции.
```

<a id="sym-1380868"></a>

## FPerQualityLevelProperty::~FPerQualityLevelProperty

Source/Runtime/Engine/Public/PerQualityLevelProperties.h, строка 88 · prototype

```
FPerQualityLevelProperty::~FPerQualityLevelProperty()
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1380869"></a>

## FPerQualityLevelProperty::GetValueForQualityLevel

Source/Runtime/Engine/Public/PerQualityLevelProperties.h, строка 90 · function

```
_ValueType FPerQualityLevelProperty::GetValueForQualityLevel(int32 QualityLevel) const
```

AST · строки 90–108

```
92 Объявляет — const _StructType* This = StaticCast<const _StructType*>(this);
93 Если (This->PerQuality.Num() == 0 || QualityLevel < 0)
95   Возвращает This->Default
98 Объявляет — _ValueType* Value = (_ValueType*)This->PerQuality.Find(QualityLevel);
100 Если (Value)
102   Возвращает *Value
104 Иначе
106   Возвращает This->Default
```

<a id="sym-1380870"></a>

## FPerQualityLevelProperty::GetValueForPlatform

Source/Runtime/Engine/Public/PerQualityLevelProperties.h, строка 111 · prototype

```
int32 FPerQualityLevelProperty::GetValueForPlatform(const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343728)

<a id="sym-1380871"></a>

## FPerQualityLevelProperty::GetSupportedQualityLevels

Source/Runtime/Engine/Public/PerQualityLevelProperties.h, строка 112 · prototype

```
FSupportedQualityLevelArray FPerQualityLevelProperty::GetSupportedQualityLevels(const TCHAR * InPlatformName=nullptr) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343729)

<a id="sym-1380872"></a>

## FPerQualityLevelProperty::StripQualityLevelForCooking

Source/Runtime/Engine/Public/PerQualityLevelProperties.h, строка 113 · prototype

```
void FPerQualityLevelProperty::StripQualityLevelForCooking(const TCHAR * InPlatformName=nullptr)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343731)

<a id="sym-1380873"></a>

## FPerQualityLevelProperty::StripQualtiyLevelForCooking

Source/Runtime/Engine/Public/PerQualityLevelProperties.h, строка 115 · function

```
void FPerQualityLevelProperty::StripQualtiyLevelForCooking(const TCHAR * InPlatformName=nullptr)
```

Передаёт управление StripQualityLevelForCooking с аргументами InPlatformName. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает StripQualityLevelForCooking(InPlatformName)
```

<a id="sym-1380874"></a>

## FPerQualityLevelProperty::IsQualityLevelValid

Source/Runtime/Engine/Public/PerQualityLevelProperties.h, строка 119 · prototype

```
bool FPerQualityLevelProperty::IsQualityLevelValid(int32 QualityLevel) const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343733)

<a id="sym-1380875"></a>

## FPerQualityLevelProperty::ConvertQualityLevelData

Source/Runtime/Engine/Public/PerQualityLevelProperties.h, строка 120 · prototype

```
void FPerQualityLevelProperty::ConvertQualityLevelData(const TMap<FName,_ValueType> & PlatformData,const TMultiMap<FName,FName> & PerPlatformToQualityLevel,_ValueType Default)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 431](symbols-1344.md#sym-1343734) · [строка 124](symbols-1381.md#sym-1380876)

<a id="sym-1380876"></a>

## FPerQualityLevelProperty::ConvertQualtiyLevelData

Source/Runtime/Engine/Public/PerQualityLevelProperties.h, строка 122 · function

```
void FPerQualityLevelProperty::ConvertQualtiyLevelData(TMap<FName,_ValueType> & PlatformData,TMultiMap<FName,FName> & PerPlatformToQualityLevel,_ValueType Default)
```

Передаёт управление ConvertQualityLevelData с аргументами PlatformData, PerPlatformToQualityLevel, Default. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает ConvertQualityLevelData(PlatformData, PerPlatformToQualityLevel, Default)
```

<a id="sym-1380877"></a>

## FPerQualityLevelProperty::ConvertQualityLevelDataUsingCVar

Source/Runtime/Engine/Public/PerQualityLevelProperties.h, строка 128 · prototype

```
void FPerQualityLevelProperty::ConvertQualityLevelDataUsingCVar(const TMap<FName,_ValueType> & PlatformData,_ValueType Default,bool bRequireAllPlatformsKnown)
```

Комментарий исходника

```
Use the CVar set by SetQualityLevelCVarForCooking to convert from PlatformData.
This method will do nothing if bRequireAllPlatformsKnown and some of the keys in PlatformData are unrecognized as either Platform names or PlatformGroup names.
```

<a id="sym-1380878"></a>

## FPerQualityLevelProperty::SetQualityLevelCVarForCooking

Source/Runtime/Engine/Public/PerQualityLevelProperties.h, строка 133 · function

```
void FPerQualityLevelProperty::SetQualityLevelCVarForCooking(const TCHAR * InCVarName,const TCHAR * InSection)
```

AST · строки 133–139

```
135 Ветка препроцессора — #if WITH_EDITOR
136   Записывает в ScalabilitySection значение FString(InSection)
138 Записывает в CVarName значение FString(InCVarName)
```

<a id="sym-1380879"></a>

## FPerQualityLevelProperty::Init

Source/Runtime/Engine/Public/PerQualityLevelProperties.h, строка 142 · function

```
void FPerQualityLevelProperty::Init(const TCHAR * InCVarName,const TCHAR * InSection)
```

Передаёт управление SetQualityLevelCVarForCooking с аргументами InCVarName, InSection. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает SetQualityLevelCVarForCooking(InCVarName, InSection)
```

<a id="sym-1380880"></a>

## FPerQualityLevelProperty::GetDefault

Source/Runtime/Engine/Public/PerQualityLevelProperties.h, строка 147 · function

```
_ValueType FPerQualityLevelProperty::GetDefault() const
```

AST · строки 147–151

```
149 Объявляет — const _StructType* This = StaticCast<const _StructType*>(this);
150 Возвращает This->Default
```

<a id="sym-1380881"></a>

## FPerQualityLevelProperty::GetValue

Source/Runtime/Engine/Public/PerQualityLevelProperties.h, строка 153 · function

```
_ValueType FPerQualityLevelProperty::GetValue(int32 QualityLevel) const
```

Возвращает результат GetValueForQualityLevel с аргументами QualityLevel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает GetValueForQualityLevel(QualityLevel)
```

<a id="sym-1380882"></a>

## FPerQualityLevelProperty::GetLowestValue

Source/Runtime/Engine/Public/PerQualityLevelProperties.h, строка 158 · function

```
_ValueType FPerQualityLevelProperty::GetLowestValue() const
```

AST · строки 158–171

```
160 Объявляет — const _StructType* This = StaticCast<const _StructType*>(this);
161 Объявляет — _ValueType Value = This->Default;
163 Перебор — for (const TPair<int32, _ValueType>& Pair : This->PerQuality)
165   Если (Pair.Value < Value)
167     Записывает в Value значение Pair.Value
170 Возвращает Value
```

<a id="sym-1380883"></a>

## FPerQualityLevelProperty::SerializeFromMismatchedTag

Source/Runtime/Engine/Public/PerQualityLevelProperties.h, строка 174 · function

```
bool FPerQualityLevelProperty::SerializeFromMismatchedTag(const FPropertyTag & Tag,FArchive & Ar)
```

AST · строки 174–185

```
176 Если (Tag.Type == _BasePropertyName)
178   Объявляет — _StructType* This = StaticCast<_StructType*>(this);
179   Объявляет — _ValueType OldValue;
180   Операция — Ar << OldValue
181   Записывает в *This значение _StructType(OldValue)
182   Возвращает true
184 Возвращает false
```

<a id="sym-1380884"></a>

## FPerQualityLevelProperty::Serialize

Source/Runtime/Engine/Public/PerQualityLevelProperties.h, строка 188 · function

```
bool FPerQualityLevelProperty::Serialize(FArchive & Ar)
```

AST · строки 188–192

```
190 Операция — Ar << *this
191 Возвращает true
```

<a id="sym-1380885"></a>

## FPerQualityLevelProperty::Serialize

Source/Runtime/Engine/Public/PerQualityLevelProperties.h, строка 195 · function

```
bool FPerQualityLevelProperty::Serialize(FStructuredArchive::FSlot Slot)
```

AST · строки 195–199

```
197 Операция — Slot << *this
198 Возвращает true
```

<a id="sym-1380886"></a>

## operator <<

Source/Runtime/Engine/Public/PerQualityLevelProperties.h, строка 209 · function

```
FArchive & operator <<(FArchive & Ar,FPerQualityLevelProperty & Property)
```

Границы Ctags · строки 209–209

```
209 Вызывает Property.StreamArchive(Ar)
209 Возвращает Ar
```

<a id="sym-1380887"></a>

## operator <<

Source/Runtime/Engine/Public/PerQualityLevelProperties.h, строка 210 · function

```
void operator <<(FStructuredArchive::FSlot Slot,FPerQualityLevelProperty & Property)
```

Передаёт управление Property.StreamStructuredArchive с аргументами Slot. Сам вызов записан как отдельная инструкция.

AST · строки 210–210

```
210 Вызывает Property.StreamStructuredArchive(Slot)
```

<a id="sym-1380888"></a>

## FPerQualityLevelProperty::StreamArchive

Source/Runtime/Engine/Public/PerQualityLevelProperties.h, строка 212 · prototype

```
void FPerQualityLevelProperty::StreamArchive(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343735)

<a id="sym-1380889"></a>

## FPerQualityLevelProperty::StreamStructuredArchive

Source/Runtime/Engine/Public/PerQualityLevelProperties.h, строка 213 · prototype

```
void FPerQualityLevelProperty::StreamStructuredArchive(FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343736)

<a id="sym-1380890"></a>

## FPerQualityLevelInt::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/PerQualityLevelProperties.h, строка 234 · prototype

```
FPerQualityLevelInt::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1380891"></a>

## FPerQualityLevelInt::FPerQualityLevelInt

Source/Runtime/Engine/Public/PerQualityLevelProperties.h, строка 242 · function

```
FPerQualityLevelInt::FPerQualityLevelInt()
```

Выполняет присваивание Default из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 242–245

```
244 Записывает в Default значение 0
```

<a id="sym-1380892"></a>

## FPerQualityLevelInt::FPerQualityLevelInt

Source/Runtime/Engine/Public/PerQualityLevelProperties.h, строка 247 · function

```
FPerQualityLevelInt::FPerQualityLevelInt(int32 InDefaultValue)
```

Выполняет присваивание Default из InDefaultValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 247–250

```
249 Записывает в Default значение InDefaultValue
```

<a id="sym-1380893"></a>

## FPerQualityLevelInt::ToString

Source/Runtime/Engine/Public/PerQualityLevelProperties.h, строка 252 · prototype

```
FString FPerQualityLevelInt::ToString() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343749)

<a id="sym-1380894"></a>

## FPerQualityLevelInt::MaxType

Source/Runtime/Engine/Public/PerQualityLevelProperties.h, строка 253 · function

```
int32 FPerQualityLevelInt::MaxType() const
```

AST · строки 253–253

```
253 Возвращает MAX_int32
```

<a id="sym-1380895"></a>

## FPerQualityLevelFloat::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/PerQualityLevelProperties.h, строка 274 · prototype

```
FPerQualityLevelFloat::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1380896"></a>

## FPerQualityLevelFloat::FPerQualityLevelFloat

Source/Runtime/Engine/Public/PerQualityLevelProperties.h, строка 282 · function

```
FPerQualityLevelFloat::FPerQualityLevelFloat()
```

Выполняет присваивание Default из 0.0f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 282–285

```
284 Записывает в Default значение 0.0f
```

<a id="sym-1380897"></a>

## FPerQualityLevelFloat::FPerQualityLevelFloat

Source/Runtime/Engine/Public/PerQualityLevelProperties.h, строка 287 · function

```
FPerQualityLevelFloat::FPerQualityLevelFloat(float InDefaultValue)
```

Выполняет присваивание Default из InDefaultValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 287–290

```
289 Записывает в Default значение InDefaultValue
```

<a id="sym-1380898"></a>

## FPerQualityLevelFloat::ToString

Source/Runtime/Engine/Public/PerQualityLevelProperties.h, строка 292 · prototype

```
FString FPerQualityLevelFloat::ToString() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343762)

<a id="sym-1380899"></a>

## FPerQualityLevelFloat::MaxType

Source/Runtime/Engine/Public/PerQualityLevelProperties.h, строка 293 · function

```
float FPerQualityLevelFloat::MaxType() const
```

AST · строки 293–293

```
293 Возвращает UE_MAX_FLT
```

<a id="sym-1380900"></a>

## FEnginePerformanceTargets::GetTargetFrameTimeThresholdMS

Source/Runtime/Engine/Public/Performance/EnginePerformanceTargets.h, строка 12 · prototype

```
float FEnginePerformanceTargets::GetTargetFrameTimeThresholdMS()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343772)

Комментарий исходника

```
The target threshold for frame time in miliseconds (*cosmetic only* and used for fps/stat display, should not be used in scalability code)
Values below this will be green, values between this and the unacceptable threshold will be yellow, and values above that will be red
```

<a id="sym-1380901"></a>

## FEnginePerformanceTargets::GetUnacceptableFrameTimeThresholdMS

Source/Runtime/Engine/Public/Performance/EnginePerformanceTargets.h, строка 16 · prototype

```
float FEnginePerformanceTargets::GetUnacceptableFrameTimeThresholdMS()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343773)

Комментарий исходника

```
The maximum threshold for an 'OK' frame time in miliseconds (*cosmetic only* and used for fps/stat display, should not be used in scalability code)
Values above this will be red, values between this and the acceptable limit will be yellow, and values below will be green.
```

<a id="sym-1380902"></a>

## FEnginePerformanceTargets::GetHitchFrameTimeThresholdMS

Source/Runtime/Engine/Public/Performance/EnginePerformanceTargets.h, строка 20 · prototype

```
float FEnginePerformanceTargets::GetHitchFrameTimeThresholdMS()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343774)

Комментарий исходника

```
The threshold that would be considered so bad that it would cause a hitch in gameplay
(*cosmetic only* for reporting purposes such as FPS charts, should not be used in scalability code)
```

<a id="sym-1380903"></a>

## FEnginePerformanceTargets::GetMinTimeBetweenHitchesMS

Source/Runtime/Engine/Public/Performance/EnginePerformanceTargets.h, строка 23 · prototype

```
float FEnginePerformanceTargets::GetMinTimeBetweenHitchesMS()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343775)

Комментарий исходника

```
Minimum time passed before we'll record a new hitch
```

<a id="sym-1380904"></a>

## FEnginePerformanceTargets::GetHitchToNonHitchRatio

Source/Runtime/Engine/Public/Performance/EnginePerformanceTargets.h, строка 26 · prototype

```
float FEnginePerformanceTargets::GetHitchToNonHitchRatio()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343776)

Комментарий исходника

```
For the current frame to be considered a hitch, it must have run at least this many times slower than the previous frame
```

<a id="sym-1380905"></a>

## FEnginePerformanceTargets::FEnginePerformanceTargets

Source/Runtime/Engine/Public/Performance/EnginePerformanceTargets.h, строка 29 · function

```
FEnginePerformanceTargets::FEnginePerformanceTargets()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1380906"></a>

## ILatencyMarkerModule::GetModularFeatureName

Source/Runtime/Engine/Public/Performance/LatencyMarkerModule.h, строка 11 · function

```
FName ILatencyMarkerModule::GetModularFeatureName()
```

AST · строки 11–15

```
13 Объявляет — static FName FeatureName = FName("LatencyMarker");
14 Возвращает FeatureName
```

<a id="sym-1380907"></a>

## ILatencyMarkerModule::Initialize

Source/Runtime/Engine/Public/Performance/LatencyMarkerModule.h, строка 17 · prototype

```
void ILatencyMarkerModule::Initialize()
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380908"></a>

## ILatencyMarkerModule::SetEnabled

Source/Runtime/Engine/Public/Performance/LatencyMarkerModule.h, строка 19 · prototype

```
void ILatencyMarkerModule::SetEnabled(bool bInEnabled)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380909"></a>

## ILatencyMarkerModule::GetEnabled

Source/Runtime/Engine/Public/Performance/LatencyMarkerModule.h, строка 20 · prototype

```
bool ILatencyMarkerModule::GetEnabled()
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380910"></a>

## ILatencyMarkerModule::GetAvailable

Source/Runtime/Engine/Public/Performance/LatencyMarkerModule.h, строка 21 · prototype

```
bool ILatencyMarkerModule::GetAvailable()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380911"></a>

## ILatencyMarkerModule::SetFlashIndicatorEnabled

Source/Runtime/Engine/Public/Performance/LatencyMarkerModule.h, строка 22 · prototype

```
void ILatencyMarkerModule::SetFlashIndicatorEnabled(bool bInEnabled)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380912"></a>

## ILatencyMarkerModule::GetFlashIndicatorEnabled

Source/Runtime/Engine/Public/Performance/LatencyMarkerModule.h, строка 23 · prototype

```
bool ILatencyMarkerModule::GetFlashIndicatorEnabled()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380913"></a>

## ILatencyMarkerModule::SetInputSampleLatencyMarker

Source/Runtime/Engine/Public/Performance/LatencyMarkerModule.h, строка 25 · prototype

```
void ILatencyMarkerModule::SetInputSampleLatencyMarker(uint64 FrameNumber)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380914"></a>

## ILatencyMarkerModule::SetSimulationLatencyMarkerStart

Source/Runtime/Engine/Public/Performance/LatencyMarkerModule.h, строка 26 · prototype

```
void ILatencyMarkerModule::SetSimulationLatencyMarkerStart(uint64 FrameNumber)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380915"></a>

## ILatencyMarkerModule::SetSimulationLatencyMarkerEnd

Source/Runtime/Engine/Public/Performance/LatencyMarkerModule.h, строка 27 · prototype

```
void ILatencyMarkerModule::SetSimulationLatencyMarkerEnd(uint64 FrameNumber)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380916"></a>

## ILatencyMarkerModule::SetPresentLatencyMarkerStart

Source/Runtime/Engine/Public/Performance/LatencyMarkerModule.h, строка 28 · prototype

```
void ILatencyMarkerModule::SetPresentLatencyMarkerStart(uint64 FrameNumber)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380917"></a>

## ILatencyMarkerModule::SetPresentLatencyMarkerEnd

Source/Runtime/Engine/Public/Performance/LatencyMarkerModule.h, строка 29 · prototype

```
void ILatencyMarkerModule::SetPresentLatencyMarkerEnd(uint64 FrameNumber)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380918"></a>

## ILatencyMarkerModule::SetRenderSubmitLatencyMarkerStart

Source/Runtime/Engine/Public/Performance/LatencyMarkerModule.h, строка 30 · prototype

```
void ILatencyMarkerModule::SetRenderSubmitLatencyMarkerStart(uint64 FrameNumber)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380919"></a>

## ILatencyMarkerModule::SetRenderSubmitLatencyMarkerEnd

Source/Runtime/Engine/Public/Performance/LatencyMarkerModule.h, строка 31 · prototype

```
void ILatencyMarkerModule::SetRenderSubmitLatencyMarkerEnd(uint64 FrameNumber)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380920"></a>

## ILatencyMarkerModule::SetFlashIndicatorLatencyMarker

Source/Runtime/Engine/Public/Performance/LatencyMarkerModule.h, строка 32 · prototype

```
void ILatencyMarkerModule::SetFlashIndicatorLatencyMarker(uint64 FrameNumber)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380921"></a>

## ILatencyMarkerModule::SetCustomLatencyMarker

Source/Runtime/Engine/Public/Performance/LatencyMarkerModule.h, строка 33 · prototype

```
void ILatencyMarkerModule::SetCustomLatencyMarker(uint32 MarkerId,uint64 FrameNumber)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380922"></a>

## ILatencyMarkerModule::GetTotalLatencyInMs

Source/Runtime/Engine/Public/Performance/LatencyMarkerModule.h, строка 35 · prototype

```
float ILatencyMarkerModule::GetTotalLatencyInMs()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380923"></a>

## ILatencyMarkerModule::GetGameLatencyInMs

Source/Runtime/Engine/Public/Performance/LatencyMarkerModule.h, строка 36 · prototype

```
float ILatencyMarkerModule::GetGameLatencyInMs()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380924"></a>

## ILatencyMarkerModule::GetRenderLatencyInMs

Source/Runtime/Engine/Public/Performance/LatencyMarkerModule.h, строка 37 · prototype

```
float ILatencyMarkerModule::GetRenderLatencyInMs()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380925"></a>

## ILatencyMarkerModule::GetSimulationLatencyInMs

Source/Runtime/Engine/Public/Performance/LatencyMarkerModule.h, строка 39 · prototype

```
float ILatencyMarkerModule::GetSimulationLatencyInMs()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380926"></a>

## ILatencyMarkerModule::GetRenderSubmitLatencyInMs

Source/Runtime/Engine/Public/Performance/LatencyMarkerModule.h, строка 40 · prototype

```
float ILatencyMarkerModule::GetRenderSubmitLatencyInMs()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380927"></a>

## ILatencyMarkerModule::GetPresentLatencyInMs

Source/Runtime/Engine/Public/Performance/LatencyMarkerModule.h, строка 41 · prototype

```
float ILatencyMarkerModule::GetPresentLatencyInMs()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380928"></a>

## ILatencyMarkerModule::GetDriverLatencyInMs

Source/Runtime/Engine/Public/Performance/LatencyMarkerModule.h, строка 42 · prototype

```
float ILatencyMarkerModule::GetDriverLatencyInMs()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380929"></a>

## ILatencyMarkerModule::GetOSRenderQueueLatencyInMs

Source/Runtime/Engine/Public/Performance/LatencyMarkerModule.h, строка 43 · prototype

```
float ILatencyMarkerModule::GetOSRenderQueueLatencyInMs()
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380930"></a>

## ILatencyMarkerModule::GetGPURenderLatencyInMs

Source/Runtime/Engine/Public/Performance/LatencyMarkerModule.h, строка 44 · prototype

```
float ILatencyMarkerModule::GetGPURenderLatencyInMs()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380931"></a>

## ILatencyMarkerModule::GetRenderSubmitOffsetFromFrameStartInMs

Source/Runtime/Engine/Public/Performance/LatencyMarkerModule.h, строка 46 · prototype

```
float ILatencyMarkerModule::GetRenderSubmitOffsetFromFrameStartInMs()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380932"></a>

## ILatencyMarkerModule::GetPresentOffsetFromFrameStartInMs

Source/Runtime/Engine/Public/Performance/LatencyMarkerModule.h, строка 47 · prototype

```
float ILatencyMarkerModule::GetPresentOffsetFromFrameStartInMs()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380933"></a>

## ILatencyMarkerModule::GetDriverOffsetFromFrameStartInMs

Source/Runtime/Engine/Public/Performance/LatencyMarkerModule.h, строка 48 · prototype

```
float ILatencyMarkerModule::GetDriverOffsetFromFrameStartInMs()
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380934"></a>

## ILatencyMarkerModule::GetOSRenderQueueOffsetFromFrameStartInMs

Source/Runtime/Engine/Public/Performance/LatencyMarkerModule.h, строка 49 · prototype

```
float ILatencyMarkerModule::GetOSRenderQueueOffsetFromFrameStartInMs()
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380935"></a>

## ILatencyMarkerModule::GetGPURenderOffsetFromFrameStartInMs

Source/Runtime/Engine/Public/Performance/LatencyMarkerModule.h, строка 50 · prototype

```
float ILatencyMarkerModule::GetGPURenderOffsetFromFrameStartInMs()
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380936"></a>

## IMaxTickRateHandlerModule::GetModularFeatureName

Source/Runtime/Engine/Public/Performance/MaxTickRateHandlerModule.h, строка 11 · function

```
FName IMaxTickRateHandlerModule::GetModularFeatureName()
```

AST · строки 11–15

```
13 Объявляет — static FName FeatureName = FName("MaxTickRateHandler");
14 Возвращает FeatureName
```

<a id="sym-1380937"></a>

## IMaxTickRateHandlerModule::Initialize

Source/Runtime/Engine/Public/Performance/MaxTickRateHandlerModule.h, строка 17 · prototype

```
void IMaxTickRateHandlerModule::Initialize()
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380938"></a>

## IMaxTickRateHandlerModule::SetEnabled

Source/Runtime/Engine/Public/Performance/MaxTickRateHandlerModule.h, строка 18 · prototype

```
void IMaxTickRateHandlerModule::SetEnabled(bool bInEnabled)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380939"></a>

## IMaxTickRateHandlerModule::GetEnabled

Source/Runtime/Engine/Public/Performance/MaxTickRateHandlerModule.h, строка 19 · prototype

```
bool IMaxTickRateHandlerModule::GetEnabled()
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380940"></a>

## IMaxTickRateHandlerModule::GetAvailable

Source/Runtime/Engine/Public/Performance/MaxTickRateHandlerModule.h, строка 20 · prototype

```
bool IMaxTickRateHandlerModule::GetAvailable()
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380941"></a>

## IMaxTickRateHandlerModule::SetFlags

Source/Runtime/Engine/Public/Performance/MaxTickRateHandlerModule.h, строка 22 · prototype

```
void IMaxTickRateHandlerModule::SetFlags(uint32 Flags)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380942"></a>

## IMaxTickRateHandlerModule::GetFlags

Source/Runtime/Engine/Public/Performance/MaxTickRateHandlerModule.h, строка 23 · prototype

```
uint32 IMaxTickRateHandlerModule::GetFlags()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380943"></a>

## IMaxTickRateHandlerModule::HandleMaxTickRate

Source/Runtime/Engine/Public/Performance/MaxTickRateHandlerModule.h, строка 26 · prototype

```
bool IMaxTickRateHandlerModule::HandleMaxTickRate(float DesiredMaxTickRate)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1380944"></a>

## UAsyncPhysicsData::~UAsyncPhysicsData

Source/Runtime/Engine/Public/Physics/AsyncPhysicsData.h, строка 17 · prototype

```
UAsyncPhysicsData::~UAsyncPhysicsData()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1380945"></a>

## UAsyncPhysicsData::GetServerFrame

Source/Runtime/Engine/Public/Physics/AsyncPhysicsData.h, строка 18 · function

```
int32 UAsyncPhysicsData::GetServerFrame() const
```

AST · строки 18–18

```
18 Возвращает ServerFrame
```

<a id="sym-1380946"></a>

## UAsyncPhysicsInputComponent::UAsyncPhysicsInputComponent

Source/Runtime/Engine/Public/Physics/AsyncPhysicsInputComponent.h, строка 14 · prototype

```
UAsyncPhysicsInputComponent::UAsyncPhysicsInputComponent()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343782)

<a id="sym-1380947"></a>

## UAsyncPhysicsInputComponent::SetDataClass

Source/Runtime/Engine/Public/Physics/AsyncPhysicsInputComponent.h, строка 17 · prototype

```
void UAsyncPhysicsInputComponent::SetDataClass(TSubclassOf<UAsyncPhysicsData> InDataClass)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343783)

Комментарий исходника

```
Sets the data class used. Can only call this once after the component has been created
```

<a id="sym-1380948"></a>

## UAsyncPhysicsInputComponent::AsyncPhysicsTickComponent

Source/Runtime/Engine/Public/Physics/AsyncPhysicsInputComponent.h, строка 19 · prototype

```
void UAsyncPhysicsInputComponent::AsyncPhysicsTickComponent(float DeltaTime,float SimTime)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343784)

<a id="sym-1380949"></a>

## UAsyncPhysicsInputComponent::ServerRPCBufferInput

Source/Runtime/Engine/Public/Physics/AsyncPhysicsInputComponent.h, строка 22 · prototype

```
void UAsyncPhysicsInputComponent::ServerRPCBufferInput(UAsyncPhysicsData * AsyncPhysicsData)
```

Явное объявление · строки 22–22

```
22 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerRPCBufferInput_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1344.md#sym-1343785)

<a id="sym-1380950"></a>

## UAsyncPhysicsInputComponent::OnDispatchPhysicsTick

Source/Runtime/Engine/Public/Physics/AsyncPhysicsInputComponent.h, строка 24 · prototype

```
void UAsyncPhysicsInputComponent::OnDispatchPhysicsTick(int32 PhysicsStep,int32 NumSteps,int32 ServerFrame)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343786)

<a id="sym-1380951"></a>

## UAsyncPhysicsInputComponent::GetPlayerController

Source/Runtime/Engine/Public/Physics/AsyncPhysicsInputComponent.h, строка 26 · prototype

```
APlayerController * UAsyncPhysicsInputComponent::GetPlayerController()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343787)

<a id="sym-1380952"></a>

## UAsyncPhysicsInputComponent::GetDataToWrite

Source/Runtime/Engine/Public/Physics/AsyncPhysicsInputComponent.h, строка 30 · prototype

```
UAsyncPhysicsData * UAsyncPhysicsInputComponent::GetDataToWrite() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343788)

Комментарий исходника

```
Get the async physics data to write to. This data will make its way to the async physics tick on client and server. Should not be called from async tick
```

<a id="sym-1380953"></a>

## UAsyncPhysicsInputComponent::GetDataToConsume

Source/Runtime/Engine/Public/Physics/AsyncPhysicsInputComponent.h, строка 34 · prototype

```
const UAsyncPhysicsData * UAsyncPhysicsInputComponent::GetDataToConsume() const
```

[Разбор связанной реализации](symbols-1344.md#sym-1343789)

Комментарий исходника

```
Get the async physics data to execute logic off of. This data should not be modified and will NOT make its way back. Should be called from async tick
```

<a id="sym-1380954"></a>

## UDefaultPhysicsQueryHandler::Overlap

Source/Runtime/Engine/Public/Physics/DefaultPhysicsQueryHandler.h, строка 16 · prototype

```
bool UDefaultPhysicsQueryHandler::Overlap(const EQueryInfo InfoType,const EThreadQueryContext ThreadContext,const UWorld * World,const FOverlapQueryData & OverlapData,const FCommonQueryData & CommonData,TArray<FOverlapResult> & OutOverlaps)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344595)

<a id="sym-1380955"></a>

## UDefaultPhysicsQueryHandler::RaycastTest

Source/Runtime/Engine/Public/Physics/DefaultPhysicsQueryHandler.h, строка 18 · prototype

```
bool UDefaultPhysicsQueryHandler::RaycastTest(const EThreadQueryContext ThreadContext,const UWorld * World,const FRayQueryData & RayData,const FCommonQueryData & CommonData,FHitResult & OutHits)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344596)

<a id="sym-1380956"></a>

## UDefaultPhysicsQueryHandler::RaycastSingle

Source/Runtime/Engine/Public/Physics/DefaultPhysicsQueryHandler.h, строка 19 · prototype

```
bool UDefaultPhysicsQueryHandler::RaycastSingle(const EThreadQueryContext ThreadContext,const UWorld * World,const FRayQueryData & RayData,const FCommonQueryData & CommonData,FHitResult & OutHits)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344597)

<a id="sym-1380957"></a>

## UDefaultPhysicsQueryHandler::RaycastMulti

Source/Runtime/Engine/Public/Physics/DefaultPhysicsQueryHandler.h, строка 20 · prototype

```
bool UDefaultPhysicsQueryHandler::RaycastMulti(const EThreadQueryContext ThreadContext,const UWorld * World,const FRayQueryData & RayData,const FCommonQueryData & CommonData,TArray<FHitResult> & OutHits)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344598)

<a id="sym-1380958"></a>

## UDefaultPhysicsQueryHandler::SweepTest

Source/Runtime/Engine/Public/Physics/DefaultPhysicsQueryHandler.h, строка 22 · prototype

```
bool UDefaultPhysicsQueryHandler::SweepTest(const EThreadQueryContext ThreadContext,const UWorld * World,const FSweepQueryData & SweepData,const FCommonQueryData & CommonData,FHitResult & OutHits)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344599)

<a id="sym-1380959"></a>

## UDefaultPhysicsQueryHandler::SweepSingle

Source/Runtime/Engine/Public/Physics/DefaultPhysicsQueryHandler.h, строка 23 · prototype

```
bool UDefaultPhysicsQueryHandler::SweepSingle(const EThreadQueryContext ThreadContext,const UWorld * World,const FSweepQueryData & SweepData,const FCommonQueryData & CommonData,FHitResult & OutHits)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344600)

<a id="sym-1380960"></a>

## UDefaultPhysicsQueryHandler::SweepMulti

Source/Runtime/Engine/Public/Physics/DefaultPhysicsQueryHandler.h, строка 24 · prototype

```
bool UDefaultPhysicsQueryHandler::SweepMulti(const EThreadQueryContext ThreadContext,const UWorld * World,const FSweepQueryData & SweepData,const FCommonQueryData & CommonData,TArray<FHitResult> & OutHits)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344601)

<a id="sym-1380961"></a>

## IAsyncPhysicsStateProcessor::AllowsAsyncPhysicsStateCreation

Source/Runtime/Engine/Public/Physics/Experimental/AsyncPhysicsStateProcessorInterface.h, строка 17 · function

```
bool IAsyncPhysicsStateProcessor::AllowsAsyncPhysicsStateCreation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 17–17

```
17 Возвращает false
```

<a id="sym-1380962"></a>

## IAsyncPhysicsStateProcessor::AllowsAsyncPhysicsStateDestruction

Source/Runtime/Engine/Public/Physics/Experimental/AsyncPhysicsStateProcessorInterface.h, строка 20 · function

```
bool IAsyncPhysicsStateProcessor::AllowsAsyncPhysicsStateDestruction() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–20

```
20 Возвращает false
```

<a id="sym-1380963"></a>

## IAsyncPhysicsStateProcessor::IsAsyncPhysicsStateCreated

Source/Runtime/Engine/Public/Physics/Experimental/AsyncPhysicsStateProcessorInterface.h, строка 23 · function

```
bool IAsyncPhysicsStateProcessor::IsAsyncPhysicsStateCreated() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–23

```
23 Возвращает false
```

<a id="sym-1380964"></a>

## IAsyncPhysicsStateProcessor::GetAsyncPhysicsStateObject

Source/Runtime/Engine/Public/Physics/Experimental/AsyncPhysicsStateProcessorInterface.h, строка 26 · function

```
UObject * IAsyncPhysicsStateProcessor::GetAsyncPhysicsStateObject() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 26–26

```
26 Возвращает nullptr
```

<a id="sym-1380965"></a>

## IAsyncPhysicsStateProcessor::CollectBodySetupsWithPhysicsMeshesToCreate

Source/Runtime/Engine/Public/Physics/Experimental/AsyncPhysicsStateProcessorInterface.h, строка 29 · function

```
void IAsyncPhysicsStateProcessor::CollectBodySetupsWithPhysicsMeshesToCreate(TSet<UBodySetup * > & OutBodySetups) const
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1380966"></a>

## IAsyncPhysicsStateProcessor::OnAsyncCreatePhysicsStateBegin_GameThread

Source/Runtime/Engine/Public/Physics/Experimental/AsyncPhysicsStateProcessorInterface.h, строка 38 · function

```
void IAsyncPhysicsStateProcessor::OnAsyncCreatePhysicsStateBegin_GameThread(TSet<UObject * > & OutRootedObjects)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1380967"></a>

## IAsyncPhysicsStateProcessor::OnAsyncCreatePhysicsState

Source/Runtime/Engine/Public/Physics/Experimental/AsyncPhysicsStateProcessorInterface.h, строка 41 · function

```
bool IAsyncPhysicsStateProcessor::OnAsyncCreatePhysicsState(const UE::FTimeout & TimeOut)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–41

```
41 Возвращает true
```

<a id="sym-1380968"></a>

## IAsyncPhysicsStateProcessor::OnAsyncCreatePhysicsStateEnd_GameThread

Source/Runtime/Engine/Public/Physics/Experimental/AsyncPhysicsStateProcessorInterface.h, строка 47 · function

```
void IAsyncPhysicsStateProcessor::OnAsyncCreatePhysicsStateEnd_GameThread()
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-1380969"></a>

## IAsyncPhysicsStateProcessor::OnAsyncDestroyPhysicsStateBegin_GameThread

Source/Runtime/Engine/Public/Physics/Experimental/AsyncPhysicsStateProcessorInterface.h, строка 56 · function

```
void IAsyncPhysicsStateProcessor::OnAsyncDestroyPhysicsStateBegin_GameThread(TSet<UObject * > & OutRootedObjects)
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1380970"></a>

## IAsyncPhysicsStateProcessor::OnAsyncDestroyPhysicsState

Source/Runtime/Engine/Public/Physics/Experimental/AsyncPhysicsStateProcessorInterface.h, строка 59 · function

```
bool IAsyncPhysicsStateProcessor::OnAsyncDestroyPhysicsState(const UE::FTimeout & TimeOut)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–59

```
59 Возвращает true
```

<a id="sym-1380971"></a>

## IAsyncPhysicsStateProcessor::OnAsyncDestroyPhysicsStateEnd_GameThread

Source/Runtime/Engine/Public/Physics/Experimental/AsyncPhysicsStateProcessorInterface.h, строка 65 · function

```
void IAsyncPhysicsStateProcessor::OnAsyncDestroyPhysicsStateEnd_GameThread()
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-1380972"></a>

## IAsyncPhysicsStateProcessor::OnAsyncCreatePhysicsStateBegin_GameThread

Source/Runtime/Engine/Public/Physics/Experimental/AsyncPhysicsStateProcessorInterface.h, строка 68 · function

```
void IAsyncPhysicsStateProcessor::OnAsyncCreatePhysicsStateBegin_GameThread()
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-1380973"></a>

## IAsyncPhysicsStateProcessor::OnAsyncDestroyPhysicsStateBegin_GameThread

Source/Runtime/Engine/Public/Physics/Experimental/AsyncPhysicsStateProcessorInterface.h, строка 71 · function

```
void IAsyncPhysicsStateProcessor::OnAsyncDestroyPhysicsStateBegin_GameThread()
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-1380974"></a>

## FChaosDerivedDataReader::FChaosDerivedDataReader

Source/Runtime/Engine/Public/Physics/Experimental/ChaosDerivedDataReader.h, строка 22 · prototype

```
FChaosDerivedDataReader::FChaosDerivedDataReader(FBulkData * InBulkData)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344641)

Комментарий исходника

```
Only valid use is to explicitly read chaos bulk data
```

<a id="sym-1380975"></a>

## FChaosDerivedDataReader::FChaosDerivedDataReader

Source/Runtime/Engine/Public/Physics/Experimental/ChaosDerivedDataReader.h, строка 36 · prototype

```
FChaosDerivedDataReader::FChaosDerivedDataReader()
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1380976"></a>

## FChaosDerivedDataReader::FChaosDerivedDataReader

Source/Runtime/Engine/Public/Physics/Experimental/ChaosDerivedDataReader.h, строка 37 · prototype

```
FChaosDerivedDataReader::FChaosDerivedDataReader(const FChaosDerivedDataReader & Other)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1380977"></a>

## FChaosDerivedDataReader::FChaosDerivedDataReader

Source/Runtime/Engine/Public/Physics/Experimental/ChaosDerivedDataReader.h, строка 38 · prototype

```
FChaosDerivedDataReader::FChaosDerivedDataReader(FChaosDerivedDataReader && Other)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1380978"></a>

## FChaosDerivedDataReader::operator =

Source/Runtime/Engine/Public/Physics/Experimental/ChaosDerivedDataReader.h, строка 39 · prototype

```
FChaosDerivedDataReader & FChaosDerivedDataReader::operator =(const FChaosDerivedDataReader & Other)
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1380979"></a>

## FChaosDerivedDataReader::operator =

Source/Runtime/Engine/Public/Physics/Experimental/ChaosDerivedDataReader.h, строка 40 · prototype

```
FChaosDerivedDataReader & FChaosDerivedDataReader::operator =(FChaosDerivedDataReader && Other)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1380980"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/Physics/Experimental/ChaosEventRelay.h, строка 14 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FCollisionEventSignature,const TArray<FCollisionChaosEvent> &,CollisionEvents)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FCollisionEventSignature,const TArray<FCollisionChaosEvent> &,CollisionEvents). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1380981"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/Physics/Experimental/ChaosEventRelay.h, строка 15 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FBreakEventSignature,const TArray<FChaosBreakEvent> &,BreakEvents)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FBreakEventSignature,const TArray<FChaosBreakEvent> &,BreakEvents). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1380982"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/Physics/Experimental/ChaosEventRelay.h, строка 16 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FRemovalEventSignature,const TArray<FChaosRemovalEvent> &,RemovalEvents)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FRemovalEventSignature,const TArray<FChaosRemovalEvent> &,RemovalEvents). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1380983"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/Physics/Experimental/ChaosEventRelay.h, строка 17 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FCrumblingEventSignature,const TArray<FChaosCrumblingEvent> &,CrumblingEvents)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FCrumblingEventSignature,const TArray<FChaosCrumblingEvent> &,CrumblingEvents). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1380984"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/Physics/Experimental/ChaosEventRelay.h, строка 18 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FTrailingEventSignature,const TArray<FChaosTrailingEvent> &,TrailingEvents)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (FTrailingEventSignature,const TArray<FChaosTrailingEvent> &,TrailingEvents). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1380985"></a>

## UChaosEventRelay::UChaosEventRelay

Source/Runtime/Engine/Public/Physics/Experimental/ChaosEventRelay.h, строка 31 · prototype

```
UChaosEventRelay::UChaosEventRelay()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344650)

<a id="sym-1380986"></a>

## UChaosEventRelay::DispatchPhysicsCollisionEvents

Source/Runtime/Engine/Public/Physics/Experimental/ChaosEventRelay.h, строка 33 · prototype

```
void UChaosEventRelay::DispatchPhysicsCollisionEvents(const TArray<FCollisionChaosEvent> & CollisionEvents)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344651)

<a id="sym-1380987"></a>

## UChaosEventRelay::DispatchPhysicsBreakEvents

Source/Runtime/Engine/Public/Physics/Experimental/ChaosEventRelay.h, строка 34 · prototype

```
void UChaosEventRelay::DispatchPhysicsBreakEvents(const TArray<FChaosBreakEvent> & BreakEvents)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344652)

<a id="sym-1380988"></a>

## UChaosEventRelay::DispatchPhysicsRemovalEvents

Source/Runtime/Engine/Public/Physics/Experimental/ChaosEventRelay.h, строка 35 · prototype

```
void UChaosEventRelay::DispatchPhysicsRemovalEvents(const TArray<FChaosRemovalEvent> & RemovalEvents)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344653)

<a id="sym-1380989"></a>

## UChaosEventRelay::DispatchPhysicsCrumblingEvents

Source/Runtime/Engine/Public/Physics/Experimental/ChaosEventRelay.h, строка 36 · prototype

```
void UChaosEventRelay::DispatchPhysicsCrumblingEvents(const TArray<FChaosCrumblingEvent> & CrumblingEvents)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344654)

<a id="sym-1380990"></a>

## UChaosEventRelay::DispatchPhysicsTrailingEvents

Source/Runtime/Engine/Public/Physics/Experimental/ChaosEventRelay.h, строка 37 · prototype

```
void UChaosEventRelay::DispatchPhysicsTrailingEvents(const TArray<FChaosTrailingEvent> & TrailingEvents)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344655)

<a id="sym-1380991"></a>

## FCollisionChaosEventBodyInfo::FCollisionChaosEventBodyInfo

Source/Runtime/Engine/Public/Physics/Experimental/ChaosEventType.h, строка 23 · prototype

```
FCollisionChaosEventBodyInfo::FCollisionChaosEventBodyInfo()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344656)

<a id="sym-1380992"></a>

## FCollisionChaosEvent::FCollisionChaosEvent

Source/Runtime/Engine/Public/Physics/Experimental/ChaosEventType.h, строка 58 · prototype

```
FCollisionChaosEvent::FCollisionChaosEvent()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344657)

<a id="sym-1380993"></a>

## FCollisionChaosEvent::FCollisionChaosEvent

Source/Runtime/Engine/Public/Physics/Experimental/ChaosEventType.h, строка 59 · prototype

```
FCollisionChaosEvent::FCollisionChaosEvent(const Chaos::FCollidingData & CollisionData)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344658)

<a id="sym-1380994"></a>

## FChaosBreakEvent::FChaosBreakEvent

Source/Runtime/Engine/Public/Physics/Experimental/ChaosEventType.h, строка 89 · prototype

```
FChaosBreakEvent::FChaosBreakEvent()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344659)

<a id="sym-1380995"></a>

## FChaosBreakEvent::FChaosBreakEvent

Source/Runtime/Engine/Public/Physics/Experimental/ChaosEventType.h, строка 90 · prototype

```
FChaosBreakEvent::FChaosBreakEvent(const Chaos::FBreakingData & BreakingData)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344660)

<a id="sym-1380996"></a>

## FChaosRemovalEvent::FChaosRemovalEvent

Source/Runtime/Engine/Public/Physics/Experimental/ChaosEventType.h, строка 136 · prototype

```
FChaosRemovalEvent::FChaosRemovalEvent()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344661)

<a id="sym-1380997"></a>

## FChaosCrumblingEvent::FChaosCrumblingEvent

Source/Runtime/Engine/Public/Physics/Experimental/ChaosEventType.h, строка 155 · function

```
FChaosCrumblingEvent::FChaosCrumblingEvent()
```

AST · строки 155–163

```
156 Инициализирует — : Component(nullptr) , Location(FVector::ZeroVector) , Orientation(FQuat::Identity) , LinearVelocity(FVector::ZeroVector) , AngularVelocity(FVector::ZeroVector) , Mass(0) , LocalBounds(ForceInitToZero)
163 Пустое тело функции.
```

<a id="sym-1380998"></a>

## FChaosTrailingEvent::FChaosTrailingEvent

Source/Runtime/Engine/Public/Physics/Experimental/ChaosEventType.h, строка 205 · function

```
FChaosTrailingEvent::FChaosTrailingEvent()
```

AST · строки 205–214

```
206 Инициализирует — : Component(nullptr) , Location(FVector::ZeroVector) , Orientation(FQuat::Identity) , LinearVelocity(FVector::ZeroVector) , AngularVelocity(FVector::ZeroVector) , Mass(0) , LocalBounds(ForceInitToZero) , Index(INDEX_NONE)
214 Пустое тело функции.
```

<a id="sym-1380999"></a>

## ChaosInterface::ConvertCollisionTraceFlag

Source/Runtime/Engine/Public/Physics/Experimental/ChaosInterfaceUtils.h, строка 16 · prototype

```
Chaos::EChaosCollisionTraceFlag ChaosInterface::ConvertCollisionTraceFlag(ECollisionTraceFlag Flag)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344663)

<a id="sym-1381000"></a>

## ChaosInterface::CreateGeometry

Source/Runtime/Engine/Public/Physics/Experimental/ChaosInterfaceUtils.h, строка 21 · prototype

```
void ChaosInterface::CreateGeometry(const FGeometryAddParams & InParams,TArray<Chaos::FImplicitObjectPtr> & OutGeoms,Chaos::FShapesArray & OutShapes)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344665)

Комментарий исходника

```
Create the Chaos Geometry based on the geometry parameters.
```

