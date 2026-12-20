# Записи 1292001–1293000

[По модулям](README.md) · [Предыдущий том](symbols-1292.md) · [Следующий том](symbols-1294.md)

<a id="sym-1292001"></a>

## FDebuggingInfoForSingleFunction::FDebuggingInfoForSingleFunction

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 79 · function

```
FDebuggingInfoForSingleFunction::FDebuggingInfoForSingleFunction()
```

AST · строки 79–81

```
80 Пустое тело функции.
```

<a id="sym-1292002"></a>

## FPointerToUberGraphFrame::FPointerToUberGraphFrame

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 99 · function

```
FPointerToUberGraphFrame::FPointerToUberGraphFrame()
```

AST · строки 99–104

```
100 Инициализирует — : RawPointer(nullptr) #if VALIDATE_UBER_GRAPH_PERSISTENT_FRAME , UberGraphFunctionKey(0)
104 Пустое тело функции.
```

<a id="sym-1292003"></a>

## FPointerToUberGraphFrame::~FPointerToUberGraphFrame

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 106 · prototype

```
FPointerToUberGraphFrame::~FPointerToUberGraphFrame()
```

Явное объявление · строки 106–106

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1292004"></a>

## TSimpleRingBuffer::TSimpleRingBuffer

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 128 · function

```
TSimpleRingBuffer::TSimpleRingBuffer(int32 MaxItems)
```

AST · строки 128–132

```
129 Инициализирует — : WriteIndex(0)
131 Вызывает Storage.Empty(MaxItems)
```

<a id="sym-1292005"></a>

## TSimpleRingBuffer::Num

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 134 · function

```
int32 TSimpleRingBuffer::Num() const
```

Возвращает результат Storage.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает Storage.Num()
```

<a id="sym-1292006"></a>

## TSimpleRingBuffer::operator ()

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 139 · function

```
ElementType & TSimpleRingBuffer::operator ()(int32 i)
```

Границы Ctags · строки 139–146

```
142 Объявляет — const int32 RingIndex = (WriteIndex - 1 - i);
143 Объявляет — const int32 WrappedRingIndex = (RingIndex < 0) ? (RingIndex + ArrayMax()) : RingIndex;
145 Возвращает Storage[WrappedRingIndex]
```

<a id="sym-1292007"></a>

## TSimpleRingBuffer::operator ()

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 148 · function

```
const ElementType & TSimpleRingBuffer::operator ()(int32 i) const
```

Границы Ctags · строки 148–155

```
151 Объявляет — const int32 RingIndex = (WriteIndex - 1 - i);
152 Объявляет — const int32 WrappedRingIndex = (RingIndex < 0) ? (RingIndex + ArrayMax()) : RingIndex;
154 Возвращает Storage[WrappedRingIndex]
```

<a id="sym-1292008"></a>

## TSimpleRingBuffer::ArrayMax

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 157 · function

```
int32 TSimpleRingBuffer::ArrayMax() const
```

AST · строки 157–160

```
159 Возвращает Storage.GetSlack() + Storage.Num()
```

<a id="sym-1292009"></a>

## TSimpleRingBuffer::WriteNewElementUninitialized

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 163 · function

```
ElementType & TSimpleRingBuffer::WriteNewElementUninitialized()
```

Границы Ctags · строки 163–173

```
165 Объявляет — const int32 OldWriteIndex = WriteIndex;
166 Записывает в WriteIndex значение (WriteIndex + 1) % ArrayMax()
168 Если (Storage.GetSlack())
170   Вызывает Storage.AddUninitialized(1)
172 Возвращает Storage[OldWriteIndex]
```

<a id="sym-1292010"></a>

## TSimpleRingBuffer::WriteNewElementInitialized

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 175 · function

```
ElementType & TSimpleRingBuffer::WriteNewElementInitialized()
```

Границы Ctags · строки 175–189

```
177 Объявляет — const int32 OldWriteIndex = WriteIndex;
178 Записывает в WriteIndex значение (WriteIndex + 1) % ArrayMax()
180 Если (Storage.GetSlack())
182   Вызывает Storage.Add(ElementType())
184 Иначе
186   Записывает в Storage[OldWriteIndex] значение ElementType()
188 Возвращает Storage[OldWriteIndex]
```

<a id="sym-1292011"></a>

## FBlueprintDebugData::FBlueprintDebugData

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 201 · prototype

```
GENERATED_USTRUCT_BODY () FBlueprintDebugData::FBlueprintDebugData()
```

Реализация для этой записи пока не установлена.

<a id="sym-1292012"></a>

## FBlueprintDebugData::FBlueprintDebugData

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 202 · prototype

```
FBlueprintDebugData::FBlueprintDebugData(FBlueprintDebugData &&)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318398)

<a id="sym-1292013"></a>

## FBlueprintDebugData::FBlueprintDebugData

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 203 · prototype

```
FBlueprintDebugData::FBlueprintDebugData(const FBlueprintDebugData &)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318399)

<a id="sym-1292014"></a>

## FBlueprintDebugData::operator =

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 204 · prototype

```
FBlueprintDebugData & FBlueprintDebugData::operator =(FBlueprintDebugData &&)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318400)

<a id="sym-1292015"></a>

## FBlueprintDebugData::operator =

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 205 · prototype

```
FBlueprintDebugData & FBlueprintDebugData::operator =(const FBlueprintDebugData &)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318401)

<a id="sym-1292016"></a>

## FBlueprintDebugData::~FBlueprintDebugData

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 206 · prototype

```
FBlueprintDebugData::~FBlueprintDebugData()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318402)

<a id="sym-1292017"></a>

## FBlueprintDebugData::FindNodeFromUUID

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 237 · prototype

```
UEdGraphNode * FBlueprintDebugData::FindNodeFromUUID(int32 UUID) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318403)

Комментарий исходника

```
Returns the UEdGraphNode associated with the UUID, or nullptr if there isn't one.
```

<a id="sym-1292018"></a>

## FBlueprintDebugData::IsValid

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 239 · prototype

```
bool FBlueprintDebugData::IsValid() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318404)

<a id="sym-1292019"></a>

## FBlueprintDebugData::FindSourceNodeFromCodeLocation

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 242 · prototype

```
UEdGraphNode * FBlueprintDebugData::FindSourceNodeFromCodeLocation(const UFunction * Function,int32 CodeOffset,bool bAllowImpreciseHit) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318405)

Комментарий исходника

```
Finds the UEdGraphNode associated with the code location Function+CodeOffset, or nullptr if there isn't one
```

<a id="sym-1292020"></a>

## FBlueprintDebugData::FindSourcePinFromCodeLocation

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 245 · prototype

```
UEdGraphPin * FBlueprintDebugData::FindSourcePinFromCodeLocation(UFunction * Function,int32 CodeOffset) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318406)

Комментарий исходника

```
Finds the source pin associated with the code location Function+CodeOffset, or nullptr if there isn't one
```

<a id="sym-1292021"></a>

## FBlueprintDebugData::FindAllCodeLocationsFromSourcePin

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 248 · prototype

```
void FBlueprintDebugData::FindAllCodeLocationsFromSourcePin(UEdGraphPin const * SourcePin,UFunction * InFunction,TArray<int32> & OutPinToCodeAssociations) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318407)

Комментарий исходника

```
Finds all code locations (Function+CodeOffset) associated with the source pin
```

<a id="sym-1292022"></a>

## FBlueprintDebugData::FindCodeLocationFromSourcePin

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 251 · prototype

```
int32 FBlueprintDebugData::FindCodeLocationFromSourcePin(UEdGraphPin const * SourcePin,UFunction * InFunction,FInt32Range InRange=FInt32Range ()) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318408)

Комментарий исходника

```
Finds the first code location (Function+CodeOffset) associated with the source pin within the given range, or INDEX_NONE if there isn't one
```

<a id="sym-1292023"></a>

## FBlueprintDebugData::FindAllCodeLocationsFromSourceNode

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 254 · prototype

```
void FBlueprintDebugData::FindAllCodeLocationsFromSourceNode(UEdGraphNode * SourceNode,UFunction * InFunction,TArray<int32> & OutNodeToCodeAssociations) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318409)

Комментарий исходника

```
Finds all code locations (Function+CodeOffset) associated with the source node
```

<a id="sym-1292024"></a>

## FBlueprintDebugData::FindPureNodeScriptCodeRangeFromSourceNode

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 257 · prototype

```
FInt32Range FBlueprintDebugData::FindPureNodeScriptCodeRangeFromSourceNode(const UEdGraphNode * SourceNode,UFunction * InFunction) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318410)

Комментарий исходника

```
Finds the pure node script code range associated with the [impure] source node, or FInt32Range(INDEX_NONE) if there is no existing association
```

<a id="sym-1292025"></a>

## FBlueprintDebugData::FindExpansionSourceNodesFromCodeLocation

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 259 · prototype

```
const TArray<TWeakObjectPtr<UEdGraphNode>> * FBlueprintDebugData::FindExpansionSourceNodesFromCodeLocation(UFunction * Function,int32 CodeOffset) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318411)

<a id="sym-1292026"></a>

## FBlueprintDebugData::FindBreakpointInjectionSites

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 262 · prototype

```
void FBlueprintDebugData::FindBreakpointInjectionSites(UEdGraphNode * Node,TArray<uint8 * > & InstallSites) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318412)

Комментарий исходника

```
Finds the breakpoint injection site(s) in bytecode if any were associated with the given node
```

<a id="sym-1292027"></a>

## FBlueprintDebugData::FindClassPropertyForPin

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 265 · prototype

```
FProperty * FBlueprintDebugData::FindClassPropertyForPin(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318413)

Комментарий исходника

```
Looks thru the debugging data for any class variables associated with the node
```

<a id="sym-1292028"></a>

## FBlueprintDebugData::FindClassPropertyForNode

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 268 · prototype

```
FProperty * FBlueprintDebugData::FindClassPropertyForNode(const UEdGraphNode * Node) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318414)

Комментарий исходника

```
Looks thru the debugging data for any class variables associated with the node (e.g., temporary variables or timelines)
```

<a id="sym-1292029"></a>

## FBlueprintDebugData::RegisterNodeToCodeAssociation

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 271 · prototype

```
void FBlueprintDebugData::RegisterNodeToCodeAssociation(UEdGraphNode * SourceNode,const TArray<TWeakObjectPtr<UEdGraphNode>> & ExpansionSourceNodes,UFunction * InFunction,int32 CodeOffset,bool bBreakpointSite)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318415)

Комментарий исходника

```
Adds a debug record for a source node and destination in the bytecode of a specified function
```

<a id="sym-1292030"></a>

## FBlueprintDebugData::RegisterPureNodeScriptCodeRange

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 273 · prototype

```
void FBlueprintDebugData::RegisterPureNodeScriptCodeRange(UEdGraphNode * SourceNode,UFunction * InFunction,FInt32Range InPureNodeScriptCodeRange)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318416)

<a id="sym-1292031"></a>

## FBlueprintDebugData::RegisterPinToCodeAssociation

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 275 · prototype

```
void FBlueprintDebugData::RegisterPinToCodeAssociation(UEdGraphPin const * SourcePin,UFunction * InFunction,int32 CodeOffset)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318417)

<a id="sym-1292032"></a>

## FBlueprintDebugData::GetEntryPoints

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 277 · prototype

```
const TMap<int32,FName> & FBlueprintDebugData::GetEntryPoints() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318418)

<a id="sym-1292033"></a>

## FBlueprintDebugData::IsValidEntryPoint

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 279 · prototype

```
bool FBlueprintDebugData::IsValidEntryPoint(const int32 LinkId) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318419)

<a id="sym-1292034"></a>

## FBlueprintDebugData::RegisterEntryPoint

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 281 · prototype

```
void FBlueprintDebugData::RegisterEntryPoint(const int32 ScriptOffset,const FName FunctionName)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318420)

<a id="sym-1292035"></a>

## FBlueprintDebugData::RegisterClassPropertyAssociation

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 284 · prototype

```
void FBlueprintDebugData::RegisterClassPropertyAssociation(class UObject * TrueSourceObject,class FProperty * AssociatedProperty)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318421)

Комментарий исходника

```
Registers an association between an object (pin or node typically) and an associated class member property
```

<a id="sym-1292036"></a>

## FBlueprintDebugData::RegisterClassPropertyAssociation

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 286 · prototype

```
void FBlueprintDebugData::RegisterClassPropertyAssociation(const UEdGraphPin * TrueSourcePin,class FProperty * AssociatedProperty)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318422)

<a id="sym-1292037"></a>

## FBlueprintDebugData::RegisterUUIDAssociation

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 289 · prototype

```
void FBlueprintDebugData::RegisterUUIDAssociation(UEdGraphNode * TrueSourceNode,int32 UUID)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318423)

Комментарий исходника

```
Registers an association between a UUID and a node
```

<a id="sym-1292038"></a>

## FBlueprintDebugData::FindObjectThatCreatedProperty

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 292 · prototype

```
UObject * FBlueprintDebugData::FindObjectThatCreatedProperty(class FProperty * AssociatedProperty) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318424)

Комментарий исходника

```
Returns the object that caused the specified property to be created (can return nullptr if the association is unknown)
```

<a id="sym-1292039"></a>

## FBlueprintDebugData::FindPinThatCreatedProperty

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 295 · prototype

```
UEdGraphPin * FBlueprintDebugData::FindPinThatCreatedProperty(class FProperty * AssociatedProperty) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318425)

Комментарий исходника

```
Returns the pin that caused the specified property to be created (can return nullptr if the association is unknown or the association is from an object instead)
```

<a id="sym-1292040"></a>

## FBlueprintDebugData::GenerateReversePropertyMap

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 297 · prototype

```
void FBlueprintDebugData::GenerateReversePropertyMap(TMap<FProperty *,UObject * > & PropertySourceMap)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318426)

<a id="sym-1292041"></a>

## FEventGraphFastCallPair::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 304 · prototype

```
FEventGraphFastCallPair::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1292042"></a>

## FBlueprintComponentChangedPropertyInfo::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 317 · prototype

```
FBlueprintComponentChangedPropertyInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1292043"></a>

## FBlueprintComponentChangedPropertyInfo::FBlueprintComponentChangedPropertyInfo

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 332 · function

```
FBlueprintComponentChangedPropertyInfo::FBlueprintComponentChangedPropertyInfo()
```

AST · строки 332–336

```
334 Записывает в ArrayIndex значение 0
335 Записывает в PropertyScope значение nullptr
```

<a id="sym-1292044"></a>

## FBlueprintCookedComponentInstancingData::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 343 · prototype

```
FBlueprintCookedComponentInstancingData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1292045"></a>

## FBlueprintCookedComponentInstancingData::FBlueprintCookedComponentInstancingData

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 363 · function

```
FBlueprintCookedComponentInstancingData::FBlueprintCookedComponentInstancingData()
```

AST · строки 363–368

```
365 Записывает в bHasValidCookedData значение false
366 Записывает в ComponentTemplateClass значение nullptr
367 Записывает в ComponentTemplateFlags значение RF_NoFlags
```

<a id="sym-1292046"></a>

## FBlueprintCookedComponentInstancingData::~FBlueprintCookedComponentInstancingData

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 371 · prototype

```
FBlueprintCookedComponentInstancingData::~FBlueprintCookedComponentInstancingData()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318376)

Комментарий исходника

```
Destructor.
```

<a id="sym-1292047"></a>

## FBlueprintCookedComponentInstancingData::GetCachedPropertyList

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 374 · prototype

```
const FCustomPropertyListNode * FBlueprintCookedComponentInstancingData::GetCachedPropertyList() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318379)

Комментарий исходника

```
Builds/returns the internal property list that's used for serialization. This is a linked list of FProperty references.
```

<a id="sym-1292048"></a>

## FBlueprintCookedComponentInstancingData::BuildCachedPropertyDataFromTemplate

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 377 · prototype

```
void FBlueprintCookedComponentInstancingData::BuildCachedPropertyDataFromTemplate(UActorComponent * SourceTemplate)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318380)

Комментарий исходника

```
Called at load time to generate the internal cached property data stream from serialization of the source template object.
```

<a id="sym-1292049"></a>

## FBlueprintCookedComponentInstancingData::GetCachedPropertyData

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 380 · function

```
const TArray<uint8> & FBlueprintCookedComponentInstancingData::GetCachedPropertyData() const
```

Границы Ctags · строки 380–380

```
380 Возвращает CachedPropertyData
```

<a id="sym-1292050"></a>

## FBlueprintCookedComponentInstancingData::BuildCachedPropertyList

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 384 · prototype

```
void FBlueprintCookedComponentInstancingData::BuildCachedPropertyList(FCustomPropertyListNode ** CurrentNode,const UStruct * CurrentScope,int32 * CurrentSourceIdx=nullptr) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318377)

Комментарий исходника

```
Internal method used to help recursively build the cached property list for serialization.
```

<a id="sym-1292051"></a>

## FBlueprintCookedComponentInstancingData::BuildCachedArrayPropertyList

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 387 · prototype

```
void FBlueprintCookedComponentInstancingData::BuildCachedArrayPropertyList(const FArrayProperty * ArraySubPropertyNode,FCustomPropertyListNode ** CurrentNode,int32 * CurrentSourceIdx) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318378)

Комментарий исходника

```
Internal method used to help recursively build a cached sub property list from an array property for serialization.
```

<a id="sym-1292052"></a>

## FBPComponentClassOverride::FBPComponentClassOverride

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 411 · function

```
FBPComponentClassOverride::FBPComponentClassOverride()
```

AST · строки 411–414

```
412 Инициализирует — : ComponentClass(nullptr)
413 Пустое тело функции.
```

<a id="sym-1292053"></a>

## FBPComponentClassOverride::FBPComponentClassOverride

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 416 · function

```
FBPComponentClassOverride::FBPComponentClassOverride(FName InComponentName,const UClass * InComponentClass)
```

AST · строки 416–420

```
417 Инициализирует — : ComponentName(InComponentName) , ComponentClass(InComponentClass)
419 Пустое тело функции.
```

<a id="sym-1292054"></a>

## FBPComponentClassOverride::operator ==

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 422 · function

```
bool FBPComponentClassOverride::operator ==(const FName OtherComponentName) const
```

AST · строки 422–425

```
424 Возвращает (ComponentName == OtherComponentName)
```

<a id="sym-1292055"></a>

## UBlueprintGeneratedClass::GetGeneratedClassesHierarchy

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 542 · prototype

```
bool UBlueprintGeneratedClass::GetGeneratedClassesHierarchy(const UClass * InClass,TArray<const UBlueprintGeneratedClass * > & OutBPGClasses)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318336)

Комментарий исходника

```
Gets an array of all BPGeneratedClasses (including InClass as 0th element) parents of given generated class 

@param InClass				The class to get the blueprint lineage for
@param OutBlueprintParents	Array with the blueprints used to generate this class and its parents.  0th = this, Nth = least derived BP-based parent
@return						true if there were no status errors in any of the parent blueprints, otherwise false
```

<a id="sym-1292056"></a>

## UBlueprintGeneratedClass::ForEachGeneratedClassInHierarchy

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 551 · prototype

```
bool UBlueprintGeneratedClass::ForEachGeneratedClassInHierarchy(const UClass * InClass,TFunctionRef<bool (const UBlueprintGeneratedClass *)> InFunc)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318338)

Комментарий исходника

```
Iterate over all BPGCs used to generate this class and its parents, calling InFunc on them. First element is the BPGC used to generate InClass

@param InClass				The class to get the blueprint lineage for
@param InFunc				Function that will be called for each BPGC. Must return true to continue iteration, or false to stop.
@return						true if there were no status errors in any of the parent blueprints, otherwise false
```

<a id="sym-1292057"></a>

## UBlueprintGeneratedClass::GetInheritableComponentHandler

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 553 · prototype

```
UInheritableComponentHandler * UBlueprintGeneratedClass::GetInheritableComponentHandler(const bool bCreateIfNecessary=false)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318330)

<a id="sym-1292058"></a>

## UBlueprintGeneratedClass::FindComponentTemplateByName

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 556 · prototype

```
UActorComponent * UBlueprintGeneratedClass::FindComponentTemplateByName(const FName & TemplateName) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318339)

Комментарий исходника

```
Find the object in the TemplateObjects array with the supplied name
```

<a id="sym-1292059"></a>

## UBlueprintGeneratedClass::CreateComponentsForActor

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 559 · prototype

```
void UBlueprintGeneratedClass::CreateComponentsForActor(const UClass * ThisClass,AActor * Actor)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318341)

Комментарий исходника

```
Create Timeline objects for this Actor based on the Timelines array
```

<a id="sym-1292060"></a>

## UBlueprintGeneratedClass::CreateTimelineComponent

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 560 · prototype

```
void UBlueprintGeneratedClass::CreateTimelineComponent(AActor * Actor,const UTimelineTemplate * TimelineTemplate)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318340)

<a id="sym-1292061"></a>

## UBlueprintGeneratedClass::ForEachFieldNotify

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 563 · prototype

```
void UBlueprintGeneratedClass::ForEachFieldNotify(TFunctionRef<bool (::UE::FieldNotification::FFieldId FieldId)> Callback,bool bIncludeSuper) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318390)

Комментарий исходника

```
Called by the UE::FieldNotification::IClassDescriptor.
```

<a id="sym-1292062"></a>

## UBlueprintGeneratedClass::InitializeFieldNotifies

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 564 · prototype

```
void UBlueprintGeneratedClass::InitializeFieldNotifies()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318301)

<a id="sym-1292063"></a>

## UBlueprintGeneratedClass::ReinitializeObjectAfterCompile

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 568 · prototype

```
void UBlueprintGeneratedClass::ReinitializeObjectAfterCompile(UObject * Object) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318316)

Комментарий исходника

```
Customization point for fixing up backpointers to the class or CDO after compile for instances that can be reused (e.g. no layout change)
```

<a id="sym-1292064"></a>

## UBlueprintGeneratedClass::HandleReinitializeObjectAfterCompile

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 569 · function

```
void UBlueprintGeneratedClass::HandleReinitializeObjectAfterCompile(UObject * Object) const
```

AST · строки 569–569

```
569 Пустое тело функции.
```

<a id="sym-1292065"></a>

## UBlueprintGeneratedClass::PrepareToConformSparseClassData

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 575 · prototype

```
void UBlueprintGeneratedClass::PrepareToConformSparseClassData(UScriptStruct * SparseClassDataArchetypeStruct)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318317)

Комментарий исходника

```
Called during serialization to allow the class to stash any sparse class data that needs to 
be conformed against the archetype once the CDO is available.
```

<a id="sym-1292066"></a>

## UBlueprintGeneratedClass::ConformSparseClassData

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 581 · prototype

```
void UBlueprintGeneratedClass::ConformSparseClassData(UObject * Object)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318318)

Комментарий исходника

```
Called to conform any pending sparse class data stashed by PrepareToConformSparseClassData.
@note Called either prior to generating the CDO (compile-on-load) or after loading the CDO.
```

<a id="sym-1292067"></a>

## UBlueprintGeneratedClass::FindBlueprintPropertyNameFromGuid

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 585 · prototype

```
FName UBlueprintGeneratedClass::FindBlueprintPropertyNameFromGuid(const FGuid & PropertyGuid) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318382)

Комментарий исходника

```
~ IBlueprintPropertyGuidProvider interface
```

<a id="sym-1292068"></a>

## UBlueprintGeneratedClass::FindBlueprintPropertyGuidFromName

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 586 · prototype

```
FGuid UBlueprintGeneratedClass::FindBlueprintPropertyGuidFromName(const FName PropertyName) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318384)

<a id="sym-1292069"></a>

## UBlueprintGeneratedClass::GetVersePath

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 590 · prototype

```
UE::Core::FVersePath UBlueprintGeneratedClass::GetVersePath() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318372)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-1292070"></a>

## UBlueprintGeneratedClass::Serialize

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 591 · prototype

```
void UBlueprintGeneratedClass::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318373)

<a id="sym-1292071"></a>

## UBlueprintGeneratedClass::PostLoad

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 592 · prototype

```
void UBlueprintGeneratedClass::PostLoad()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318298)

<a id="sym-1292072"></a>

## UBlueprintGeneratedClass::PostInitProperties

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 593 · prototype

```
void UBlueprintGeneratedClass::PostInitProperties()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318297)

<a id="sym-1292073"></a>

## UBlueprintGeneratedClass::GetPreloadDependencies

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 594 · prototype

```
void UBlueprintGeneratedClass::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318346)

<a id="sym-1292074"></a>

## UBlueprintGeneratedClass::GetAssetRegistryTags

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 595 · prototype

```
void UBlueprintGeneratedClass::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318303)

<a id="sym-1292075"></a>

## UBlueprintGeneratedClass::GetAdditionalAssetDataObjectsForCook

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 597 · prototype

```
void UBlueprintGeneratedClass::GetAdditionalAssetDataObjectsForCook(FArchiveCookContext & CookContext,TArray<UObject * > & OutObjects) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318304)

<a id="sym-1292076"></a>

## UBlueprintGeneratedClass::ThreadedPostLoadAssetRegistryTagsOverride

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 600 · prototype

```
void UBlueprintGeneratedClass::ThreadedPostLoadAssetRegistryTagsOverride(FPostLoadAssetRegistryTagsContext & Context) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318305)

<a id="sym-1292077"></a>

## UBlueprintGeneratedClass::GetPrimaryAssetId

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 603 · prototype

```
FPrimaryAssetId UBlueprintGeneratedClass::GetPrimaryAssetId() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318307)

<a id="sym-1292078"></a>

## UBlueprintGeneratedClass::NeedsLoadForServer

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 604 · prototype

```
bool UBlueprintGeneratedClass::NeedsLoadForServer() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318349)

<a id="sym-1292079"></a>

## UBlueprintGeneratedClass::NeedsLoadForClient

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 605 · prototype

```
bool UBlueprintGeneratedClass::NeedsLoadForClient() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318350)

<a id="sym-1292080"></a>

## UBlueprintGeneratedClass::NeedsLoadForEditorGame

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 606 · prototype

```
bool UBlueprintGeneratedClass::NeedsLoadForEditorGame() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318351)

<a id="sym-1292081"></a>

## UBlueprintGeneratedClass::CanBeClusterRoot

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 607 · prototype

```
bool UBlueprintGeneratedClass::CanBeClusterRoot() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318352)

<a id="sym-1292082"></a>

## UBlueprintGeneratedClass::RegenerateClass

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 609 · prototype

```
UClass * UBlueprintGeneratedClass::RegenerateClass(UClass * ClassToRegenerate,UObject * PreviousCDO)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318353)

<a id="sym-1292083"></a>

## UBlueprintGeneratedClass::PreSaveRoot

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 610 · prototype

```
void UBlueprintGeneratedClass::PreSaveRoot(FObjectPreSaveRootContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318354)

<a id="sym-1292084"></a>

## UBlueprintGeneratedClass::PostSaveRoot

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 611 · prototype

```
void UBlueprintGeneratedClass::PostSaveRoot(FObjectPostSaveRootContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318356)

<a id="sym-1292085"></a>

## UBlueprintGeneratedClass::IsAsset

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 613 · prototype

```
bool UBlueprintGeneratedClass::IsAsset() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318357)

<a id="sym-1292086"></a>

## UBlueprintGeneratedClass::GetAuthoritativeClass

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 618 · prototype

```
UClass * UBlueprintGeneratedClass::GetAuthoritativeClass()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318308)

<a id="sym-1292087"></a>

## UBlueprintGeneratedClass::ConditionalRecompileClass

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 619 · prototype

```
void UBlueprintGeneratedClass::ConditionalRecompileClass(FUObjectSerializeContext * InLoadContext)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318309)

<a id="sym-1292088"></a>

## UBlueprintGeneratedClass::FlushCompilationQueueForLevel

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 620 · prototype

```
void UBlueprintGeneratedClass::FlushCompilationQueueForLevel()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318310)

<a id="sym-1292089"></a>

## UBlueprintGeneratedClass::GetArchetypeForCDO

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 621 · prototype

```
UObject * UBlueprintGeneratedClass::GetArchetypeForCDO() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318311)

<a id="sym-1292090"></a>

## UBlueprintGeneratedClass::SerializeDefaultObject

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 623 · prototype

```
void UBlueprintGeneratedClass::SerializeDefaultObject(UObject * Object,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318312)

<a id="sym-1292091"></a>

## UBlueprintGeneratedClass::PostLoadDefaultObject

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 624 · prototype

```
void UBlueprintGeneratedClass::PostLoadDefaultObject(UObject * Object)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318315)

<a id="sym-1292092"></a>

## UBlueprintGeneratedClass::IsFunctionImplementedInScript

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 625 · prototype

```
bool UBlueprintGeneratedClass::IsFunctionImplementedInScript(FName InFunctionName) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318329)

<a id="sym-1292093"></a>

## UBlueprintGeneratedClass::GetPersistentUberGraphFrame

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 626 · prototype

```
uint8 * UBlueprintGeneratedClass::GetPersistentUberGraphFrame(UObject * Obj,UFunction * FuncToCheck) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318343)

<a id="sym-1292094"></a>

## UBlueprintGeneratedClass::CreatePersistentUberGraphFrame

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 627 · prototype

```
void UBlueprintGeneratedClass::CreatePersistentUberGraphFrame(UObject * Obj,bool bCreateOnlyIfEmpty=false,bool bSkipSuperClass=false,UClass * OldClass=nullptr) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318344)

<a id="sym-1292095"></a>

## UBlueprintGeneratedClass::DestroyPersistentUberGraphFrame

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 628 · prototype

```
void UBlueprintGeneratedClass::DestroyPersistentUberGraphFrame(UObject * Obj,bool bSkipSuperClass=false) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318345)

<a id="sym-1292096"></a>

## UBlueprintGeneratedClass::Link

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 629 · prototype

```
void UBlueprintGeneratedClass::Link(FArchive & Ar,bool bRelinkExistingProperties)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318358)

<a id="sym-1292097"></a>

## UBlueprintGeneratedClass::PurgeClass

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 630 · prototype

```
void UBlueprintGeneratedClass::PurgeClass(bool bRecompilingOnLoad)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318359)

<a id="sym-1292098"></a>

## UBlueprintGeneratedClass::Bind

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 631 · prototype

```
void UBlueprintGeneratedClass::Bind()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318360)

<a id="sym-1292099"></a>

## UBlueprintGeneratedClass::GetDefaultObjectPreloadDependencies

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 632 · prototype

```
void UBlueprintGeneratedClass::GetDefaultObjectPreloadDependencies(TArray<UObject * > & OutDeps)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318348)

<a id="sym-1292100"></a>

## UBlueprintGeneratedClass::FindArchetype

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 633 · prototype

```
UObject * UBlueprintGeneratedClass::FindArchetype(const UClass * ArchetypeClass,const FName ArchetypeName) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318331)

<a id="sym-1292101"></a>

## UBlueprintGeneratedClass::InitPropertiesFromCustomList

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 635 · prototype

```
void UBlueprintGeneratedClass::InitPropertiesFromCustomList(uint8 * DataPtr,const uint8 * DefaultDataPtr)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318325)

<a id="sym-1292102"></a>

## UBlueprintGeneratedClass::SetupObjectInitializer

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 636 · prototype

```
void UBlueprintGeneratedClass::SetupObjectInitializer(FObjectInitializer & ObjectInitializer) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318322)

<a id="sym-1292103"></a>

## UBlueprintGeneratedClass::PostInitInstance

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 637 · prototype

```
void UBlueprintGeneratedClass::PostInitInstance(UObject * InObj,FObjectInstancingGraph * InstanceGraph)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318323)

<a id="sym-1292104"></a>

## UBlueprintGeneratedClass::PostLoadInstance

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 638 · prototype

```
void UBlueprintGeneratedClass::PostLoadInstance(UObject * InObj)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318324)

<a id="sym-1292105"></a>

## UBlueprintGeneratedClass::FindPropertyNameFromGuid

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 642 · prototype

```
FName UBlueprintGeneratedClass::FindPropertyNameFromGuid(const FGuid & PropertyGuid) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318388)

<a id="sym-1292106"></a>

## UBlueprintGeneratedClass::FindPropertyGuidFromName

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 643 · prototype

```
FGuid UBlueprintGeneratedClass::FindPropertyGuidFromName(const FName InName) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318389)

<a id="sym-1292107"></a>

## UBlueprintGeneratedClass::ArePropertyGuidsAvailable

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 644 · prototype

```
bool UBlueprintGeneratedClass::ArePropertyGuidsAvailable() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318386)

<a id="sym-1292108"></a>

## UBlueprintGeneratedClass::GetCustomPropertyListForPostConstruction

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 651 · function

```
const FCustomPropertyListNode * UBlueprintGeneratedClass::GetCustomPropertyListForPostConstruction() const
```

AST · строки 651–654

```
653 Возвращает CustomPropertyListForPostConstruction.Num() > 0 ? *CustomPropertyListForPostConstruction.GetData() : nullptr
```

<a id="sym-1292109"></a>

## UBlueprintGeneratedClass::InitPropertiesFromCustomList

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 664 · prototype

```
void UBlueprintGeneratedClass::InitPropertiesFromCustomList(const FCustomPropertyListNode * InPropertyList,UStruct * InStruct,uint8 * DataPtr,const uint8 * DefaultDataPtr)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318326)

Комментарий исходника

```
Helper method to assist with initializing object properties from an explicit list.

@param	InPropertyList		only these properties will be copied from defaults
@param	InStruct			the current scope for which the given property list applies
@param	DataPtr				destination address (where to start copying values to)
@param	DefaultDataPtr		source address (where to start copying the defaults data from)
```

<a id="sym-1292110"></a>

## UBlueprintGeneratedClass::InitArrayPropertyFromCustomList

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 674 · prototype

```
void UBlueprintGeneratedClass::InitArrayPropertyFromCustomList(const FArrayProperty * ArrayProperty,const FCustomPropertyListNode * InPropertyList,uint8 * DataPtr,const uint8 * DefaultDataPtr)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318327)

Комментарий исходника

```
Helper method to assist with initializing from an array property with an explicit item list.

@param	ArrayProperty		the array property for which the given property list applies
@param	InPropertyList		only these properties (indices) will be copied from defaults
@param	DataPtr				destination address (where to start copying values to)
@param	DefaultDataPtr		source address (where to start copying the defaults data from)
```

<a id="sym-1292111"></a>

## UBlueprintGeneratedClass::InitPropertyFromSubPropertyList

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 686 · prototype

```
bool UBlueprintGeneratedClass::InitPropertyFromSubPropertyList(const FProperty * Property,const FCustomPropertyListNode * SubPropertyList,uint8 * PropertyValue,const uint8 * DefaultPropertyValue)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318328)

Комментарий исходника

```
Helper method to assist with initializing a property from sub property list

@param	Property					the property to copy
@param	CustomPropertySubListNode	the list node of the sub property to copy
@param	PropertyValue				destination address (where to start copying values to)
@param	DefaultPropertyValue		source address (where to start copying the defaults data from)
@return	true if the method was able to copy the property successfully via the sub custom property list
```

<a id="sym-1292112"></a>

## UBlueprintGeneratedClass::UpdateCustomPropertyListForPostConstruction

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 691 · prototype

```
void UBlueprintGeneratedClass::UpdateCustomPropertyListForPostConstruction()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318321)

Комментарий исходника

```
Called when the custom list of properties used during post-construct initialization needs to be rebuilt (e.g. after serialization and recompilation).
```

<a id="sym-1292113"></a>

## UBlueprintGeneratedClass::AddReferencedObjectsInUbergraphFrame

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 693 · prototype

```
void UBlueprintGeneratedClass::AddReferencedObjectsInUbergraphFrame(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318367)

<a id="sym-1292114"></a>

## UBlueprintGeneratedClass::GetUberGraphFrameName

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 695 · prototype

```
FName UBlueprintGeneratedClass::GetUberGraphFrameName()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318369)

<a id="sym-1292115"></a>

## UBlueprintGeneratedClass::UsePersistentUberGraphFrame

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 696 · prototype

```
bool UBlueprintGeneratedClass::UsePersistentUberGraphFrame()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318370)

<a id="sym-1292116"></a>

## UBlueprintGeneratedClass::UseFastPathComponentInstancing

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 699 · prototype

```
bool UBlueprintGeneratedClass::UseFastPathComponentInstancing()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318342)

Комментарий исходника

```
Whether or not to use "fast path" component instancing.
```

<a id="sym-1292117"></a>

## UBlueprintGeneratedClass::IsInternalClass

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 704 · function

```
bool UBlueprintGeneratedClass::IsInternalClass() const
```

AST · строки 704–712

```
706 Ветка препроцессора — #if WITH_EDITORONLY_DATA
707   Возвращает bIsInternalClass
708   Ветка препроцессора — #else
710     Возвращает false
```

<a id="sym-1292118"></a>

## UBlueprintGeneratedClass::GetDebugData

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 718 · function

```
FBlueprintDebugData & UBlueprintGeneratedClass::GetDebugData()
```

Границы Ctags · строки 718–721

```
720 Возвращает DebugData
```

<a id="sym-1292119"></a>

## UBlueprintGeneratedClass::GetDebugData

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 723 · function

```
const FBlueprintDebugData & UBlueprintGeneratedClass::GetDebugData() const
```

Границы Ctags · строки 723–726

```
725 Возвращает DebugData
```

<a id="sym-1292120"></a>

## UBlueprintGeneratedClass::BindDynamicDelegates

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 730 · prototype

```
void UBlueprintGeneratedClass::BindDynamicDelegates(const UClass * ThisClass,UObject * InInstance)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318333)

Комментарий исходника

```
Bind functions on supplied actor to delegates
```

<a id="sym-1292121"></a>

## UBlueprintGeneratedClass::GetDynamicBindingObject

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 733 · prototype

```
UDynamicBlueprintBinding * UBlueprintGeneratedClass::GetDynamicBindingObject(const UClass * ThisClass,UClass * BindingClass)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318332)

Комментарий исходника

```
Finds the desired dynamic binding object for this blueprint generated class
```

<a id="sym-1292122"></a>

## UBlueprintGeneratedClass::UnbindDynamicDelegates

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 737 · prototype

```
void UBlueprintGeneratedClass::UnbindDynamicDelegates(const UClass * ThisClass,UObject * InInstance)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318334)

Комментарий исходника

```
Unbind functions on supplied actor from delegates
```

<a id="sym-1292123"></a>

## UBlueprintGeneratedClass::UnbindDynamicDelegatesForProperty

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 740 · prototype

```
void UBlueprintGeneratedClass::UnbindDynamicDelegatesForProperty(UObject * InInstance,const FObjectProperty * InObjectProperty)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318335)

Комментарий исходника

```
Unbind functions on supplied actor from delegates tied to a specific property
```

<a id="sym-1292124"></a>

## UBlueprintGeneratedClass::GetLifetimeBlueprintReplicationList

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 744 · prototype

```
void UBlueprintGeneratedClass::GetLifetimeBlueprintReplicationList(TArray<class FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318375)

Комментарий исходника

```
called to gather blueprint replicated properties
```

<a id="sym-1292125"></a>

## UBlueprintGeneratedClass::BuildCustomPropertyListForPostConstruction

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 748 · prototype

```
bool UBlueprintGeneratedClass::BuildCustomPropertyListForPostConstruction(FCustomPropertyListNode * & InPropertyList,UStruct * InStruct,const uint8 * DataPtr,const uint8 * DefaultDataPtr)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318319)

Комментарий исходника

```
Internal helper method used to recursively build the custom property list that's used for post-construct initialization.
```

<a id="sym-1292126"></a>

## UBlueprintGeneratedClass::BuildCustomArrayPropertyListForPostConstruction

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 751 · prototype

```
bool UBlueprintGeneratedClass::BuildCustomArrayPropertyListForPostConstruction(FArrayProperty * ArrayProperty,FCustomPropertyListNode * & InPropertyList,const uint8 * DataPtr,const uint8 * DefaultDataPtr,int32 StartIndex=0)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318320)

Комментарий исходника

```
Internal helper method used to recursively build a custom property list from an array property used for post-construct initialization.
```

<a id="sym-1292127"></a>

## UBlueprintGeneratedClass::GetEditorTags

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 762 · prototype

```
void UBlueprintGeneratedClass::GetEditorTags(FEditorTags & Tags) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318391)

<a id="sym-1292128"></a>

## UBlueprintGeneratedClass::GetCookedMetaDataClass

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 768 · prototype

```
TSubclassOf<UClassCookedMetaData> UBlueprintGeneratedClass::GetCookedMetaDataClass() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318393)

<a id="sym-1292129"></a>

## UBlueprintGeneratedClass::NewCookedMetaData

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 771 · prototype

```
UClassCookedMetaData * UBlueprintGeneratedClass::NewCookedMetaData()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318394)

<a id="sym-1292130"></a>

## UBlueprintGeneratedClass::FindCookedMetaData

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 772 · prototype

```
const UClassCookedMetaData * UBlueprintGeneratedClass::FindCookedMetaData()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318395)

<a id="sym-1292131"></a>

## UBlueprintGeneratedClass::PurgeCookedMetaData

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 773 · prototype

```
void UBlueprintGeneratedClass::PurgeCookedMetaData()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318396)

<a id="sym-1292132"></a>

## UBookmarkBase::OnCleared

Source/Runtime/Engine/Classes/Engine/BookmarkBase.h, строка 34 · function

```
void UBookmarkBase::OnCleared()
```

AST · строки 34–38

```
36 Вызывает Modify()
37 Вызывает MarkAsGarbage()
```

<a id="sym-1292133"></a>

## FGeomSelection::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 50 · prototype

```
FGeomSelection::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1292134"></a>

## FGeomSelection::FGeomSelection

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 62 · function

```
FGeomSelection::FGeomSelection()
```

AST · строки 62–66

```
63 Инициализирует — : Type(0) , Index(0) , SelectionIndex(0)
66 Пустое тело функции.
```

<a id="sym-1292135"></a>

## operator <<

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 68 · function

```
FArchive & operator <<(FArchive & Ar,FGeomSelection & MyGeomSelection)
```

Границы Ctags · строки 68–71

```
70 Возвращает Ar << MyGeomSelection.Type << MyGeomSelection.Index << MyGeomSelection.SelectionIndex
```

<a id="sym-1292136"></a>

## ABrush::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 140 · prototype

```
ABrush::DECLARE_MULTICAST_DELEGATE_OneParam(FOnBrushRegistered,ABrush *)
```

Явное объявление · строки 140–140

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnBrushRegistered,ABrush *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1292137"></a>

## ABrush::GetOnBrushRegisteredDelegate

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 142 · function

```
FOnBrushRegistered & ABrush::GetOnBrushRegisteredDelegate()
```

Границы Ctags · строки 142–145

```
144 Возвращает OnBrushRegistered
```

<a id="sym-1292138"></a>

## ABrush::PostLoad

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 152 · prototype

```
void ABrush::PostLoad()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318615)

<a id="sym-1292139"></a>

## ABrush::PostEditMove

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 153 · prototype

```
void ABrush::PostEditMove(bool bFinished)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318597)

<a id="sym-1292140"></a>

## ABrush::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 154 · prototype

```
void ABrush::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318600)

<a id="sym-1292141"></a>

## ABrush::PostEditChangeChainProperty

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 155 · prototype

```
void ABrush::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318598)

<a id="sym-1292142"></a>

## ABrush::GetCustomIconName

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 156 · prototype

```
FName ABrush::GetCustomIconName() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318599)

<a id="sym-1292143"></a>

## ABrush::Modify

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 157 · prototype

```
bool ABrush::Modify(bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318623)

<a id="sym-1292144"></a>

## ABrush::NeedsLoadForClient

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 160 · function

```
bool ABrush::NeedsLoadForClient() const
```

AST · строки 160–163

```
162 Возвращает !IsNotForClientOrServer() && Super::NeedsLoadForClient()
```

<a id="sym-1292145"></a>

## ABrush::NeedsLoadForServer

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 165 · function

```
bool ABrush::NeedsLoadForServer() const
```

AST · строки 165–168

```
167 Возвращает !IsNotForClientOrServer() && Super::NeedsLoadForServer()
```

<a id="sym-1292146"></a>

## ABrush::IsLevelBoundsRelevant

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 173 · prototype

```
bool ABrush::IsLevelBoundsRelevant() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318618)

Комментарий исходника

```
AActor interface
```

<a id="sym-1292147"></a>

## ABrush::IsComponentRelevantForNavigation

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 174 · prototype

```
bool ABrush::IsComponentRelevantForNavigation(UActorComponent * Component) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318619)

<a id="sym-1292148"></a>

## ABrush::RebuildNavigationData

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 175 · prototype

```
void ABrush::RebuildNavigationData()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318620)

<a id="sym-1292149"></a>

## ABrush::Destroyed

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 178 · prototype

```
void ABrush::Destroyed()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318616)

<a id="sym-1292150"></a>

## ABrush::PostRegisterAllComponents

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 179 · prototype

```
void ABrush::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318617)

<a id="sym-1292151"></a>

## ABrush::CheckForErrors

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 180 · prototype

```
void ABrush::CheckForErrors()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326875)

<a id="sym-1292152"></a>

## ABrush::SetIsTemporarilyHiddenInEditor

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 181 · prototype

```
void ABrush::SetIsTemporarilyHiddenInEditor(bool bIsHidden)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318608)

<a id="sym-1292153"></a>

## ABrush::SetIsHiddenEdLayer

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 182 · prototype

```
bool ABrush::SetIsHiddenEdLayer(bool bIsHiddenEdLayer)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318609)

<a id="sym-1292154"></a>

## ABrush::SupportsLayers

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 183 · prototype

```
bool ABrush::SupportsLayers() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318610)

<a id="sym-1292155"></a>

## ABrush::SupportsExternalPackaging

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 184 · prototype

```
bool ABrush::SupportsExternalPackaging() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318611)

<a id="sym-1292156"></a>

## ABrush::CanDeleteSelectedActor

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 185 · prototype

```
bool ABrush::CanDeleteSelectedActor(FText & OutReason) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318612)

<a id="sym-1292157"></a>

## ABrush::CanReplaceSelectedActor

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 186 · prototype

```
bool ABrush::CanReplaceSelectedActor(FText & OutReason) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318613)

<a id="sym-1292158"></a>

## ABrush::IsActorLabelEditable

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 187 · prototype

```
bool ABrush::IsActorLabelEditable() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318614)

<a id="sym-1292159"></a>

## ABrush::InitPosRotScale

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 190 · prototype

```
void ABrush::InitPosRotScale()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318607)

<a id="sym-1292160"></a>

## ABrush::CopyPosRotScaleFrom

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 191 · prototype

```
void ABrush::CopyPosRotScaleFrom(ABrush * Other)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318601)

<a id="sym-1292161"></a>

## ABrush::CanEverAffectBSP

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 194 · prototype

```
bool ABrush::CanEverAffectBSP() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318605)

Комментарий исходника

```
@return true if its Brush Component should ever participate in BSP Rebuild
```

<a id="sym-1292162"></a>

## ABrush::ShouldExportStaticNavigableGeometry

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 197 · prototype

```
bool ABrush::ShouldExportStaticNavigableGeometry() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318606)

Комментарий исходника

```
@return true if its Brush Component should be considered when building the level's static navigable geometry
```

<a id="sym-1292163"></a>

## ABrush::SetSuppressBSPRegeneration

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 199 · function

```
void ABrush::SetSuppressBSPRegeneration(bool bSuppress)
```

Выполняет присваивание bSuppressBSPRegeneration из bSuppress. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 199–199

```
199 Записывает в bSuppressBSPRegeneration значение bSuppress
```

<a id="sym-1292164"></a>

## ABrush::GetSuppressBSPRegeneration

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 200 · function

```
bool ABrush::GetSuppressBSPRegeneration()
```

AST · строки 200–200

```
200 Возвращает bSuppressBSPRegeneration
```

<a id="sym-1292165"></a>

## ABrush::NeedsRebuild

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 220 · prototype

```
bool ABrush::NeedsRebuild(TArray<TWeakObjectPtr<ULevel>> * OutLevels=nullptr)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318602)

Комментарий исходника

```
Called to see if any of the levels need rebuilding

@param	OutLevels if specified, provides a copy of the levels array
@return	true if the csg needs to be rebuilt on the next editor tick.
```

<a id="sym-1292166"></a>

## ABrush::OnRebuildDone

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 225 · function

```
void ABrush::OnRebuildDone()
```

Передаёт управление LevelsToRebuild.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 225–228

```
227 Вызывает LevelsToRebuild.Empty()
```

<a id="sym-1292167"></a>

## ABrush::SetNeedRebuild

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 235 · prototype

```
void ABrush::SetNeedRebuild(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318604)

Комментарий исходника

```
Called to make not of the level that needs rebuilding

@param	InLevel The level that needs rebuilding
```

<a id="sym-1292168"></a>

## ABrush::IsStaticBrush

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 239 · prototype

```
bool ABrush::IsStaticBrush() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318622)

Комментарий исходника

```
@return true if this is a static brush
```

<a id="sym-1292169"></a>

## ABrush::IsVolumeBrush

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 242 · function

```
bool ABrush::IsVolumeBrush() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 242–242

```
242 Возвращает false
```

<a id="sym-1292170"></a>

## ABrush::IsBrushShape

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 245 · function

```
bool ABrush::IsBrushShape() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 245–245

```
245 Возвращает false
```

<a id="sym-1292171"></a>

## ABrush::GetWireColor

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 250 · prototype

```
FColor ABrush::GetWireColor() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318621)

Комментарий исходника

```
Figures out the best color to use for this brushes wireframe drawing.
```

<a id="sym-1292172"></a>

## ABrush::IsNotForClientOrServer

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 257 · function

```
bool ABrush::IsNotForClientOrServer() const
```

AST · строки 257–260

```
259 Возвращает bNotForClientOrServer
```

<a id="sym-1292173"></a>

## ABrush::SetNotForClientOrServer

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 263 · function

```
void ABrush::SetNotForClientOrServer()
```

Выполняет присваивание bNotForClientOrServer из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 263–266

```
265 Записывает в bNotForClientOrServer значение true
```

<a id="sym-1292174"></a>

## ABrush::ClearNotForClientOrServer

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 269 · function

```
void ABrush::ClearNotForClientOrServer()
```

Выполняет присваивание bNotForClientOrServer из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 269–272

```
271 Записывает в bNotForClientOrServer значение false
```

<a id="sym-1292175"></a>

## ABrush::GetBrushBuilder

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 276 · function

```
const UBrushBuilder * ABrush::GetBrushBuilder() const
```

AST · строки 276–276

```
276 Возвращает BrushBuilder
```

<a id="sym-1292176"></a>

## ABrush::GetBrushComponent

Source/Runtime/Engine/Classes/Engine/Brush.h, строка 281 · function

```
class:UBrushComponent * ABrush::GetBrushComponent() const
```

AST · строки 281–281

```
281 Возвращает BrushComponent
```

<a id="sym-1292177"></a>

## FBuilderPoly::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/BrushBuilder.h, строка 16 · prototype

```
FBuilderPoly::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1292178"></a>

## FBuilderPoly::FBuilderPoly

Source/Runtime/Engine/Classes/Engine/BrushBuilder.h, строка 30 · function

```
FBuilderPoly::FBuilderPoly()
```

AST · строки 30–32

```
31 Инициализирует — : Direction(0), ItemName(NAME_None), PolyFlags(0)
32 Пустое тело функции.
```

<a id="sym-1292179"></a>

## UBrushBuilder::BeginBrush

Source/Runtime/Engine/Classes/Engine/BrushBuilder.h, строка 85 · function

```
void UBrushBuilder::BeginBrush(bool InMergeCoplanars,FName InLayer)
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-1292180"></a>

## UBrushBuilder::EndBrush

Source/Runtime/Engine/Classes/Engine/BrushBuilder.h, строка 86 · function

```
bool UBrushBuilder::EndBrush(UWorld * InWorld,ABrush * InBrush)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 86–86

```
86 Возвращает false
```

<a id="sym-1292181"></a>

## UBrushBuilder::GetVertexCount

Source/Runtime/Engine/Classes/Engine/BrushBuilder.h, строка 87 · function

```
int32 UBrushBuilder::GetVertexCount() const
```

AST · строки 87–87

```
87 Возвращает 0
```

<a id="sym-1292182"></a>

## UBrushBuilder::GetVertex

Source/Runtime/Engine/Classes/Engine/BrushBuilder.h, строка 88 · function

```
FVector UBrushBuilder::GetVertex(int32 i) const
```

AST · строки 88–88

```
88 Возвращает FVector::ZeroVector
```

<a id="sym-1292183"></a>

## UBrushBuilder::GetPolyCount

Source/Runtime/Engine/Classes/Engine/BrushBuilder.h, строка 89 · function

```
int32 UBrushBuilder::GetPolyCount() const
```

AST · строки 89–89

```
89 Возвращает 0
```

<a id="sym-1292184"></a>

## UBrushBuilder::BadParameters

Source/Runtime/Engine/Classes/Engine/BrushBuilder.h, строка 90 · function

```
bool UBrushBuilder::BadParameters(const FText & msg)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 90–90

```
90 Возвращает false
```

<a id="sym-1292185"></a>

## UBrushBuilder::Vertexv

Source/Runtime/Engine/Classes/Engine/BrushBuilder.h, строка 91 · function

```
int32 UBrushBuilder::Vertexv(FVector v)
```

AST · строки 91–91

```
91 Возвращает 0
```

<a id="sym-1292186"></a>

## UBrushBuilder::Vertex3f

Source/Runtime/Engine/Classes/Engine/BrushBuilder.h, строка 92 · function

```
int32 UBrushBuilder::Vertex3f(float X,float Y,float Z)
```

AST · строки 92–92

```
92 Возвращает 0
```

<a id="sym-1292187"></a>

## UBrushBuilder::Poly3i

Source/Runtime/Engine/Classes/Engine/BrushBuilder.h, строка 93 · function

```
void UBrushBuilder::Poly3i(int32 Direction,int32 i,int32 j,int32 k,FName ItemName=NAME_None,bool bIsTwoSidedNonSolid=false)
```

AST · строки 93–93

```
93 Пустое тело функции.
```

<a id="sym-1292188"></a>

## UBrushBuilder::Poly4i

Source/Runtime/Engine/Classes/Engine/BrushBuilder.h, строка 94 · function

```
void UBrushBuilder::Poly4i(int32 Direction,int32 i,int32 j,int32 k,int32 l,FName ItemName=NAME_None,bool bIsTwoSidedNonSolid=false)
```

AST · строки 94–94

```
94 Пустое тело функции.
```

<a id="sym-1292189"></a>

## UBrushBuilder::PolyBegin

Source/Runtime/Engine/Classes/Engine/BrushBuilder.h, строка 95 · function

```
void UBrushBuilder::PolyBegin(int32 Direction,FName ItemName=NAME_None)
```

AST · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-1292190"></a>

## UBrushBuilder::Polyi

Source/Runtime/Engine/Classes/Engine/BrushBuilder.h, строка 96 · function

```
void UBrushBuilder::Polyi(int32 i)
```

AST · строки 96–96

```
96 Пустое тело функции.
```

<a id="sym-1292191"></a>

## UBrushBuilder::PolyEnd

Source/Runtime/Engine/Classes/Engine/BrushBuilder.h, строка 97 · function

```
void UBrushBuilder::PolyEnd()
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-1292192"></a>

## UBrushBuilder::Build

Source/Runtime/Engine/Classes/Engine/BrushBuilder.h, строка 105 · function

```
bool UBrushBuilder::Build(UWorld * InWorld,ABrush * InBrush=nullptr)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 105–108

```
107 Возвращает false
```

<a id="sym-1292193"></a>

## ABrushShape::IsStaticBrush

Source/Runtime/Engine/Classes/Engine/BrushShape.h, строка 24 · function

```
bool ABrushShape::IsStaticBrush() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–27

```
26 Возвращает false
```

<a id="sym-1292194"></a>

## ABrushShape::IsBrushShape

Source/Runtime/Engine/Classes/Engine/BrushShape.h, строка 29 · function

```
bool ABrushShape::IsBrushShape() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–32

```
31 Возвращает true
```

<a id="sym-1292195"></a>

## UCancellableAsyncAction::BeginDestroy

Source/Runtime/Engine/Classes/Engine/CancellableAsyncAction.h, строка 21 · prototype

```
void UCancellableAsyncAction::BeginDestroy()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326568)

Комментарий исходника

```
Handle when this action is being destroyed to ensure that the action is canceled and child classes can clean up.
```

<a id="sym-1292196"></a>

## UCancellableAsyncAction::Cancel

Source/Runtime/Engine/Classes/Engine/CancellableAsyncAction.h, строка 25 · prototype

```
void UCancellableAsyncAction::Cancel()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326567)

Комментарий исходника

```
Cancel an asynchronous action, this attempts to cancel any lower level processes and also prevents delegates from being fired
```

<a id="sym-1292197"></a>

## UCancellableAsyncAction::IsActive

Source/Runtime/Engine/Classes/Engine/CancellableAsyncAction.h, строка 29 · prototype

```
bool UCancellableAsyncAction::IsActive() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326569)

Комментарий исходника

```
Returns true if this action is still active and has not completed or been cancelled
```

<a id="sym-1292198"></a>

## UCancellableAsyncAction::ShouldBroadcastDelegates

Source/Runtime/Engine/Classes/Engine/CancellableAsyncAction.h, строка 32 · prototype

```
bool UCancellableAsyncAction::ShouldBroadcastDelegates() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326570)

Комментарий исходника

```
This should be called prior to broadcasting delegates back into the event graph, this ensures the action is still valid
```

<a id="sym-1292199"></a>

## UCancellableAsyncAction::IsRegistered

Source/Runtime/Engine/Classes/Engine/CancellableAsyncAction.h, строка 35 · prototype

```
bool UCancellableAsyncAction::IsRegistered() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326571)

Комментарий исходника

```
Returns true if this action is registered with a valid game instance
```

<a id="sym-1292200"></a>

## UCancellableAsyncAction::GetTimerManager

Source/Runtime/Engine/Classes/Engine/CancellableAsyncAction.h, строка 38 · prototype

```
class:FTimerManager * UCancellableAsyncAction::GetTimerManager() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326572)

Комментарий исходника

```
Wrapper function to get a timer manager for scheduling callbacks
```

<a id="sym-1292201"></a>

## FCanvasIcon::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 24 · prototype

```
FCanvasIcon::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1292202"></a>

## FCanvasIcon::FCanvasIcon

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 43 · function

```
FCanvasIcon::FCanvasIcon()
```

AST · строки 43–49

```
44 Инициализирует — : Texture(nullptr) , U(0) , V(0) , UL(0) , VL(0)
49 Пустое тело функции.
```

<a id="sym-1292203"></a>

## FDisplayDebugManager::FDisplayDebugManager

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 64 · function

```
FDisplayDebugManager::FDisplayDebugManager()
```

AST · строки 64–74

```
65 Инициализирует — : DebugTextItem(FCanvasTextItem(FVector2D(0, 0), FText::GetEmpty(), nullptr, FLinearColor::White)) , CurrentPos(FVector2f::ZeroVector) , NextColumXPos(0.f) , MaxCharHeight(0.f) , InitialPos(FVector2f::ZeroVector) , Canvas(nullptr) , ColumnCount(0)
73 Вызывает DebugTextItem.EnableShadow(FLinearColor::Black)
```

<a id="sym-1292204"></a>

## FDisplayDebugManager::Initialize

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 76 · function

```
void FDisplayDebugManager::Initialize(class UCanvas * InCanvas,const UFont * NewFont,FVector2D InInitialPosition)
```

AST · строки 76–84

```
78 Вызывает SetFont(NewFont)
79 Записывает в Canvas значение InCanvas
80 Записывает в InitialPos значение (FVector2f)InInitialPosition
81 Записывает в CurrentPos значение InitialPos
82 Записывает в NextColumXPos значение 0.f
83 Записывает в ColumnCount значение 0
```

<a id="sym-1292205"></a>

## FDisplayDebugManager::SetFont

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 86 · function

```
void FDisplayDebugManager::SetFont(const UFont * NewFont)
```

AST · строки 86–93

```
88 Если (NewFont && (NewFont != DebugTextItem.Font))
90   Записывает в DebugTextItem.Font значение NewFont
91   Записывает в MaxCharHeight значение DebugTextItem.Font->GetMaxCharHeight()
```

<a id="sym-1292206"></a>

## FDisplayDebugManager::SetDrawColor

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 95 · function

```
void FDisplayDebugManager::SetDrawColor(const FColor & NewColor)
```

AST · строки 95–98

```
97 Вызывает DebugTextItem.SetColor(NewColor.ReinterpretAsLinear())
```

<a id="sym-1292207"></a>

## FDisplayDebugManager::SetLinearDrawColor

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 100 · function

```
void FDisplayDebugManager::SetLinearDrawColor(const FLinearColor & NewColor)
```

Передаёт управление DebugTextItem.SetColor с аргументами NewColor. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает DebugTextItem.SetColor(NewColor)
```

<a id="sym-1292208"></a>

## FDisplayDebugManager::DrawString

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 105 · prototype

```
void FDisplayDebugManager::DrawString(const FString & InDebugString,const float & OptionalXOffset=0.f)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359474)

<a id="sym-1292209"></a>

## FDisplayDebugManager::AddColumnIfNeeded

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 107 · prototype

```
void FDisplayDebugManager::AddColumnIfNeeded()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359476)

<a id="sym-1292210"></a>

## FDisplayDebugManager::GetTextScale

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 109 · prototype

```
float FDisplayDebugManager::GetTextScale() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359475)

<a id="sym-1292211"></a>

## FDisplayDebugManager::GetYStep

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 111 · function

```
float FDisplayDebugManager::GetYStep() const
```

AST · строки 111–114

```
113 Возвращает MaxCharHeight * 1.15f * GetTextScale()
```

<a id="sym-1292212"></a>

## FDisplayDebugManager::GetXPos

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 116 · function

```
float FDisplayDebugManager::GetXPos() const
```

AST · строки 116–119

```
118 Возвращает CurrentPos.X
```

<a id="sym-1292213"></a>

## FDisplayDebugManager::GetYPos

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 121 · function

```
float FDisplayDebugManager::GetYPos() const
```

AST · строки 121–124

```
123 Возвращает CurrentPos.Y
```

<a id="sym-1292214"></a>

## FDisplayDebugManager::GetYPosRef

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 126 · function

```
float & FDisplayDebugManager::GetYPosRef()
```

Границы Ctags · строки 126–129

```
128 Возвращает CurrentPos.Y
```

<a id="sym-1292215"></a>

## FDisplayDebugManager::SetYPos

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 131 · function

```
void FDisplayDebugManager::SetYPos(const float NewYPos)
```

Выполняет присваивание CurrentPos.Y из NewYPos. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 131–134

```
133 Записывает в CurrentPos.Y значение NewYPos
```

<a id="sym-1292216"></a>

## FDisplayDebugManager::GetMaxCharHeight

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 136 · function

```
float FDisplayDebugManager::GetMaxCharHeight() const
```

AST · строки 136–139

```
138 Возвращает MaxCharHeight
```

<a id="sym-1292217"></a>

## FDisplayDebugManager::GetMaxCharHeightRef

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 141 · function

```
float & FDisplayDebugManager::GetMaxCharHeightRef()
```

Границы Ctags · строки 141–144

```
143 Возвращает MaxCharHeight
```

<a id="sym-1292218"></a>

## FDisplayDebugManager::ShiftYDrawPosition

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 146 · function

```
void FDisplayDebugManager::ShiftYDrawPosition(const float & YOffset)
```

AST · строки 146–150

```
148 Обновляет CurrentPos.Y операцией += с YOffset
149 Вызывает AddColumnIfNeeded()
```

<a id="sym-1292219"></a>

## UCanvas::Init

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 229 · prototype

```
void UCanvas::Init(int32 InSizeX,int32 InSizeY,FSceneView * InSceneView,FCanvas * InCanvas)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359409)

Комментарий исходника

```
Initializes the canvas.
```

<a id="sym-1292220"></a>

## UCanvas::BeginDestroy

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 231 · prototype

```
void UCanvas::BeginDestroy()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359410)

<a id="sym-1292221"></a>

## UCanvas::SetView

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 234 · prototype

```
void UCanvas::SetView(FSceneView * InView)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359459)

Комментарий исходника

```
Changes the view for the canvas.
```

<a id="sym-1292222"></a>

## UCanvas::Update

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 237 · prototype

```
void UCanvas::Update()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359415)

Комментарий исходника

```
Updates the canvas.
```

<a id="sym-1292223"></a>

## UCanvas::ApplySafeZoneTransform

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 240 · prototype

```
void UCanvas::ApplySafeZoneTransform()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359411)

Комментарий исходника

```
Applies the current Platform's safe zone to the current Canvas position. Automatically called by Update.
```

<a id="sym-1292224"></a>

## UCanvas::PopSafeZoneTransform

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 241 · prototype

```
void UCanvas::PopSafeZoneTransform()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359412)

<a id="sym-1292225"></a>

## UCanvas::UpdateSafeZoneData

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 244 · prototype

```
void UCanvas::UpdateSafeZoneData()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359413)

Комментарий исходника

```
Updates cached SafeZone data from the device.  Call when main device is resized.
```

<a id="sym-1292226"></a>

## UCanvas::UpdateAllCanvasSafeZoneData

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 247 · prototype

```
void UCanvas::UpdateAllCanvasSafeZoneData()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359414)

Комментарий исходника

```
Function to go through all constructed canvas items and update their safe zone data.
```

<a id="sym-1292227"></a>

## UCanvas::DrawTile

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 263 · prototype

```
void UCanvas::DrawTile(UTexture * Tex,float X,float Y,float XL,float YL,float U,float V,float UL,float VL,EBlendMode BlendMode=BLEND_Translucent)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359420)

Комментарий исходника

```
Draw arbitrary aligned rectangle.

@param Tex Texture to draw.
@param X Position to draw X.
@param Y Position to draw Y.
@param XL Width of tile.
@param YL Height of tile.
@param U Horizontal position of the upper left corner of the portion of the texture to be shown(texels).
@param V Vertical position of the upper left corner of the portion of the texture to be shown(texels).
@param UL The width of the portion of the texture to be drawn(texels).
@param VL The height of the portion of the texture to be drawn(texels).
@param BlendMode Blending mode of texture.
```

<a id="sym-1292228"></a>

## UCanvas::ClippedStrLen

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 275 · prototype

```
void UCanvas::ClippedStrLen(const UFont * Font,float ScaleX,float ScaleY,int32 & XL,int32 & YL,FStringView Text)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359421)

Комментарий исходника

```
Calculate the length of a string.

@param Font The font used.
@param ScaleX Scale in X axis.
@param ScaleY Scale in Y axis.
@param XL out Horizontal length of string.
@param YL out Vertical length of string.
@param Text String to calculate for.
```

<a id="sym-1292229"></a>

## UCanvas::WrappedStrLenf

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 280 · prototype

```
void VARARGS UCanvas::WrappedStrLenf(const UFont * Font,float ScaleX,float ScaleY,int32 & XL,int32 & YL,const TCHAR * Fmt,...)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359422)

Комментарий исходника

```
Calculate the size of a string built from a font, word wrapped to a specified region.
```

<a id="sym-1292230"></a>

## UCanvas::WrappedPrint

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 285 · prototype

```
int32 UCanvas::WrappedPrint(bool Draw,float X,float Y,int32 & out_XL,int32 & out_YL,const UFont * Font,float ScaleX,float ScaleY,bool bCenterTextX,bool bCenterTextY,FStringView Text,const FFontRenderInfo & RenderInfo)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359426)

Комментарий исходника

```
Compute size and optionally print text with word wrap.
```

<a id="sym-1292231"></a>

## UCanvas::DrawText

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 299 · prototype

```
float UCanvas::DrawText(const UFont * InFont,FStringView InText,float X,float Y,float XScale=1.f,float YScale=1.f,const FFontRenderInfo & RenderInfo=FFontRenderInfo ())
```

[Разбор связанной реализации](symbols-1360.md#sym-1359424)

Комментарий исходника

```
Draws a string of text to the screen.

@param InFont The font to draw with.
@param InText The string to be drawn.
@param X Position to draw X.
@param Y Position to draw Y.
@param XScale Optional. The horizontal scaling to apply to the text. 
@param YScale Optional. The vertical scaling to apply to the text. 
@param RenderInfo Optional. The FontRenderInfo to use when drawing the text.
@return The Y extent of the rendered text.
```

<a id="sym-1292232"></a>

## UCanvas::DrawText

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 300 · prototype

```
float UCanvas::DrawText(const UFont * InFont,const FText & InText,float X,float Y,float XScale=1.f,float YScale=1.f,const FFontRenderInfo & RenderInfo=FFontRenderInfo ())
```

[Разбор связанной реализации](symbols-1360.md#sym-1359423)

<a id="sym-1292233"></a>

## UCanvas::DrawText

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 305 · prototype

```
float UCanvas::DrawText(const UFont * InFont,FAnsiStringView InText,float X,float Y,float XScale=1.f,float YScale=1.f,const FFontRenderInfo & RenderInfo=FFontRenderInfo ())
```

[Разбор связанной реализации](symbols-1360.md#sym-1359425)

<a id="sym-1292234"></a>

## UCanvas::MeasureStringInternal

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 333 · prototype

```
void UCanvas::MeasureStringInternal(FTextSizingParameters & Parameters,FStringView Text,const int32 StopAfterHorizontalOffset,const ELastCharacterIndexFormat CharIndexFormat,int32 & OutLastCharacterIndex)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359402)

Комментарий исходника

```
Measures a string, optionally stopped after the specified horizontal offset in pixels is reached.

@param	Parameters	Used for various purposes
						DrawXL:		[out] will be set to the width of the string
						DrawYL:		[out] will be set to the height of the string
						DrawFont:	[in] specifies the font to use for retrieving the size of the characters in the string
						Scale:		[in] specifies the amount of scaling to apply to the string
@param	Text		The string to calculate the size for
@param	StopAfterHorizontalOffset  Offset horizontally into the string to stop measuring characters after, in pixels (or INDEX_NONE)
@param	CharIndexFormat  Behavior to use for StopAfterHorizontalOffset
@param	OutLastCharacterIndex  The index of the last character processed (used with StopAfterHorizontalOffset)
```

<a id="sym-1292235"></a>

## UCanvas::MeasureStringInternal

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 336 · prototype

```
void UCanvas::MeasureStringInternal(FTextSizingParameters & Parameters,const TCHAR * const Text,const int32 TextLength,const int32 StopAfterHorizontalOffset,const ELastCharacterIndexFormat CharIndexFormat,int32 & OutLastCharacterIndex)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359403)

<a id="sym-1292236"></a>

## UCanvas::CanvasStringSize

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 348 · prototype

```
void UCanvas::CanvasStringSize(FTextSizingParameters & Parameters,FStringView Text)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359404)

Комментарий исходника

```
Calculates the size of the specified string.

@param	Parameters	Used for various purposes
						DrawXL:		[out] will be set to the width of the string
						DrawYL:		[out] will be set to the height of the string
						DrawFont:	[in] specifies the font to use for retrieving the size of the characters in the string
						Scale:		[in] specifies the amount of scaling to apply to the string
@param	Text		the string to calculate the size for
```

<a id="sym-1292237"></a>

## UCanvas::WrapString

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 371 · prototype

```
void UCanvas::WrapString(FCanvasWordWrapper & Wrapper,FTextSizingParameters & Parameters,const float InCurX,FStringView Text,TArray<FWrappedStringElement> & out_Lines,FCanvasWordWrapper::FWrappedLineData * const OutWrappedLineData=nullptr)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359405)

Комментарий исходника

```
Parses a single string into an array of strings that will fit inside the specified bounding region.

@param	Parameters		Used for various purposes:
						DrawX:		[in] specifies the pixel location of the start of the horizontal bounding region that should be used for wrapping.
						DrawY:		[in] specifies the Y origin of the bounding region.  This should normally be set to 0, as this will be
									     used as the base value for DrawYL.
									[out] Will be set to the Y position (+YL) of the last line, i.e. the total height of all wrapped lines relative to the start of the bounding region
						DrawXL:		[in] specifies the pixel location of the end of the horizontal bounding region that should be used for wrapping
						DrawYL:		[in] specifies the height of the bounding region, in pixels.  A input value of 0 indicates that
									     the bounding region height should not be considered.  Once the total height of lines reaches this
									     value, the function returns and no further processing occurs.
						DrawFont:	[in] specifies the font to use for retrieving the size of the characters in the string
						Scale:		[in] specifies the amount of scaling to apply to the string
@param	CurX			specifies the pixel location to begin the wrapping; usually equal to the X pos of the bounding region, unless wrapping is initiated
							in the middle of the bounding region (i.e. indentation)
@param	Text			the text that should be wrapped
@param	out_Lines		[out] will contain an array of strings which fit inside the bounding region specified.  Does
						not clear the array first.
@param	OutWrappedLineData An optional array to fill with the indices from the source string marking the begin and end points of the wrapped lines
```

<a id="sym-1292238"></a>

## UCanvas::WrapString

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 373 · prototype

```
void UCanvas::WrapString(FTextSizingParameters & Parameters,const float InCurX,FStringView Text,TArray<FWrappedStringElement> & out_Lines,FCanvasWordWrapper::FWrappedLineData * const OutWrappedLineData=nullptr)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359406)

<a id="sym-1292239"></a>

## UCanvas::Project

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 382 · prototype

```
FVector UCanvas::Project(FVector Location,bool bClampToZeroPlane=true) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359439)

Комментарий исходника

```
Transforms a 3D world-space vector into 2D screen coordinates.

@param Location			The vector to transform.
@param bClampToZeroPlane	If true, 2D screen coordinates behind the viewing plane (-Z) will have Z set to 0 (leaving X and Y alone)
@return The transformed vector.
```

<a id="sym-1292240"></a>

## UCanvas::Deproject

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 391 · prototype

```
void UCanvas::Deproject(FVector2D ScreenPos,FVector & WorldOrigin,FVector & WorldDirection) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359440)

Комментарий исходника

```
Transforms 2D screen coordinates into a 3D world-space origin and direction.

@param ScreenPos Screen coordinates in pixels.
@param WorldOrigin (out) World-space origin vector.
@param WorldDirection (out) World-space direction vector.
```

<a id="sym-1292241"></a>

## UCanvas::StrLen

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 403 · prototype

```
void UCanvas::StrLen(const UFont * InFont,FStringView InText,float & XL,float & YL,bool bDPIAware,FCanvas * InCanvas)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359431)

Комментарий исходника

```
Calculate the length of a string, taking text wrapping into account.

@param InFont The Font use.
@param InText The string to calculate for.
@param XL out Horizontal length of string.
@param YL out Vertical length of string.
@param bDPIAware If true measures text considering the current DPI scale factor of the canvas.  Defaults to false for backwards compatibility
@param InCanvas Canvas state object
```

<a id="sym-1292242"></a>

## UCanvas::StrLen

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 404 · prototype

```
void UCanvas::StrLen(const UFont * InFont,FStringView InText,double & XL,double & YL,bool bDPIAware,FCanvas * InCanvas)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359432)

<a id="sym-1292243"></a>

## UCanvas::StrLen

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 409 · prototype

```
void UCanvas::StrLen(const UFont * InFont,FAnsiStringView InText,float & XL,float & YL,bool bDPIAware,FCanvas * InCanvas)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359433)

<a id="sym-1292244"></a>

## UCanvas::StrLen

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 411 · prototype

```
void UCanvas::StrLen(const UFont * InFont,FAnsiStringView InText,double & XL,double & YL,bool bDPIAware,FCanvas * InCanvas)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359434)

<a id="sym-1292245"></a>

## UCanvas::StrLen

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 424 · prototype

```
void UCanvas::StrLen(const UFont * InFont,FStringView InText,float & XL,float & YL,bool bDPIAware=false)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359427)

Комментарий исходника

```
Calculate the length of a string, taking text wrapping into account.

@param InFont The Font use.
@param InText The string to calculate for.
@param XL out Horizontal length of string.
@param YL out Vertical length of string.
@param bDPIAware If true measures text considering the current DPI scale factor of the canvas.  Defaults to false for backwards compatibility
```

<a id="sym-1292246"></a>

## UCanvas::StrLen

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 425 · prototype

```
void UCanvas::StrLen(const UFont * InFont,FStringView InText,double & XL,double & YL,bool bDPIAware=false)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359428)

<a id="sym-1292247"></a>

## UCanvas::StrLen

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 430 · prototype

```
void UCanvas::StrLen(const UFont * InFont,FAnsiStringView InText,float & XL,float & YL,bool bDPIAware=false)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359429)

<a id="sym-1292248"></a>

## UCanvas::StrLen

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 432 · prototype

```
void UCanvas::StrLen(const UFont * InFont,FAnsiStringView InText,double & XL,double & YL,bool bDPIAware=false)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359430)

<a id="sym-1292249"></a>

## UCanvas::TextSize

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 446 · prototype

```
void UCanvas::TextSize(const UFont * InFont,FStringView InText,float & XL,float & YL,float ScaleX=1.f,float ScaleY=1.f)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359435)

Комментарий исходника

```
Calculates the horizontal and vertical size of a given string. This is used for clipped text as it does not take wrapping into account.

@param InFont The font to use.
@param InText String to calculate for.
@param XL out Horizontal length of string.
@param YL out Vertical length of string.
@param ScaleX Scale that the string is expected to draw at horizontally.
@param ScaleY Scale that the string is expected to draw at vertically.
```

<a id="sym-1292250"></a>

## UCanvas::TextSize

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 447 · prototype

```
void UCanvas::TextSize(const UFont * InFont,FStringView InText,double & XL,double & YL,double ScaleX=1.f,double ScaleY=1.f)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359436)

<a id="sym-1292251"></a>

## UCanvas::TextSize

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 452 · prototype

```
void UCanvas::TextSize(const UFont * InFont,FAnsiStringView InText,float & XL,float & YL,float ScaleX=1.f,float ScaleY=1.f)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359437)

<a id="sym-1292252"></a>

## UCanvas::TextSize

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 454 · prototype

```
void UCanvas::TextSize(const UFont * InFont,FAnsiStringView InText,double & XL,double & YL,double ScaleX=1.f,double ScaleY=1.f)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359438)

<a id="sym-1292253"></a>

## UCanvas::SetLinearDrawColor

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 459 · prototype

```
void UCanvas::SetLinearDrawColor(FLinearColor InColor,float OpacityOverride=-1.f)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359416)

Комментарий исходника

```
Set DrawColor with a FLinearColor and optional opacity override
```

<a id="sym-1292254"></a>

## UCanvas::SetDrawColor

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 462 · prototype

```
void UCanvas::SetDrawColor(uint8 R,uint8 G,uint8 B,uint8 A=255)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359417)

Комментарий исходника

```
Set draw color. (R,G,B,A)
```

<a id="sym-1292255"></a>

## UCanvas::SetDrawColor

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 465 · prototype

```
void UCanvas::SetDrawColor(FColor const & C)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359418)

Комментарий исходника

```
Set draw color. (FColor)
```

<a id="sym-1292256"></a>

## UCanvas::CreateFontRenderInfo

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 468 · prototype

```
FFontRenderInfo UCanvas::CreateFontRenderInfo(bool bClipText=false,bool bEnableShadow=false,FLinearColor GlowColor=FLinearColor (),FVector2D GlowOuterRadius=FVector2D (),FVector2D GlowInnerRadius=FVector2D ())
```

[Разбор связанной реализации](symbols-1360.md#sym-1359441)

Комментарий исходника

```
constructor for FontRenderInfo
```

<a id="sym-1292257"></a>

## UCanvas::Reset

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 471 · prototype

```
void UCanvas::Reset(bool bKeepOrigin=false)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359442)

Комментарий исходника

```
reset canvas parameters, optionally do not change the origin
```

<a id="sym-1292258"></a>

## UCanvas::SetClip

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 474 · prototype

```
void UCanvas::SetClip(float X,float Y)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359443)

Комментарий исходника

```
Sets the position of the lower-left corner of the clipping region of the Canvas
```

<a id="sym-1292259"></a>

## UCanvas::GetCenter

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 477 · prototype

```
void UCanvas::GetCenter(float & outX,float & outY) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359448)

Комментарий исходника

```
Return X,Y for center of the draw region.
```

<a id="sym-1292260"></a>

## UCanvas::GetCenter

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 478 · prototype

```
void UCanvas::GetCenter(double & outX,double & outY) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359449)

<a id="sym-1292261"></a>

## UCanvas::MakeIcon

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 481 · prototype

```
FCanvasIcon UCanvas::MakeIcon(class UTexture * Texture,float U=0.f,float V=0.f,float UL=0.f,float VL=0.f)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359444)

Комментарий исходника

```
Fake CanvasIcon constructor.
```

<a id="sym-1292262"></a>

## UCanvas::DrawScaledIcon

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 484 · prototype

```
void UCanvas::DrawScaledIcon(FCanvasIcon Icon,float X,float Y,FVector Scale)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359445)

Комментарий исходника

```
Draw a scaled CanvasIcon at the desired canvas position.
```

<a id="sym-1292263"></a>

## UCanvas::DrawIcon

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 487 · prototype

```
void UCanvas::DrawIcon(FCanvasIcon Icon,float X,float Y,float Scale=0.f)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359446)

Комментарий исходника

```
Draw a CanvasIcon at the desired canvas position.
```

<a id="sym-1292264"></a>

## UCanvas::DrawDebugGraph

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 502 · prototype

```
void UCanvas::DrawDebugGraph(const FString & Title,float ValueX,float ValueY,float UL_X,float UL_Y,float W,float H,FVector2D RangeX,FVector2D RangeY)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359447)

Комментарий исходника

```
Draws a graph comparing 2 variables.  Useful for visual debugging and tweaking.

@param Title		Label to draw on the graph, or "" for none
@param ValueX	X-axis value of the point to plot
@param ValueY	Y-axis value of the point to plot
@param UL_X		X screen coord of the upper-left corner of the graph
@param UL_Y		Y screen coord of the upper-left corner of the graph
@param W			Width of the graph, in pixels
@param H			Height of the graph, in pixels
@param RangeX	Range of values expressed by the X axis of the graph
@param RangeY	Range of values expressed by the Y axis of the graph
```

<a id="sym-1292265"></a>

## UCanvas::DrawItem

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 509 · prototype

```
void UCanvas::DrawItem(FCanvasItem & Item)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359450)

Комментарий исходника

```
Draw a CanvasItem

@param Item			Item to draw
```

<a id="sym-1292266"></a>

## UCanvas::DrawItem

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 517 · prototype

```
void UCanvas::DrawItem(FCanvasItem & Item,const FVector2D & InPosition)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359451)

Комментарий исходника

```
Draw a CanvasItem at the given coordinates

@param Item			Item to draw
@param InPosition	Position to draw item
```

<a id="sym-1292267"></a>

## UCanvas::DrawItem

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 526 · prototype

```
void UCanvas::DrawItem(FCanvasItem & Item,float X,float Y)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359452)

Комментарий исходника

```
Draw a CanvasItem at the given coordinates

@param Item			Item to draw
@param X				X Position to draw item
@param Y				Y Position to draw item
```

<a id="sym-1292268"></a>

## UCanvas::GetReporterGraph

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 529 · prototype

```
TWeakObjectPtr<class UReporterGraph> UCanvas::GetReporterGraph()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359460)

Комментарий исходника

```
Creates if necessary and returns ReporterGraph instance for 2d graph canvas drawing
```

<a id="sym-1292269"></a>

## UCanvas::GetDPIScale

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 532 · function

```
float UCanvas::GetDPIScale() const
```

Возвращает результат Canvas->GetDPIScale без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 532–532

```
532 Возвращает Canvas->GetDPIScale()
```

<a id="sym-1292270"></a>

## UCanvas::K2_DrawLine

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 543 · prototype

```
void UCanvas::K2_DrawLine(FVector2D ScreenPositionA=FVector2D::ZeroVector,FVector2D ScreenPositionB=FVector2D::ZeroVector,float Thickness=1.0f,FLinearColor RenderColor=FLinearColor::White)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359461)

Комментарий исходника

```
Draws a line on the Canvas.

@param ScreenPositionA		Starting position of the line in screen space.
@param ScreenPositionB		Ending position of the line in screen space.
@param Thickness				How many pixels thick this line should be.
@param RenderColor			Color to render the line.
```

<a id="sym-1292271"></a>

## UCanvas::K2_DrawTexture

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 559 · prototype

```
void UCanvas::K2_DrawTexture(UTexture * RenderTexture,FVector2D ScreenPosition,FVector2D ScreenSize,FVector2D CoordinatePosition,FVector2D CoordinateSize=FVector2D::UnitVector,FLinearColor RenderColor=FLinearColor::White,EBlendMode BlendMode=BLEND_Translucent,float Rotation=0.f,FVector2D PivotPoint=FVector2D (0.5f,0.5f))
```

[Разбор связанной реализации](symbols-1360.md#sym-1359462)

Комментарий исходника

```
Draws a texture on the Canvas.

@param RenderTexture				Texture to use when rendering. If no texture is set then this will use the default white texture.
@param ScreenPosition			Screen space position to render the texture.
@param ScreenSize				Screen space size to render the texture.
@param CoordinatePosition		Normalized UV starting coordinate to use when rendering the texture.
@param CoordinateSize			Normalized UV size coordinate to use when rendering the texture.
@param RenderColor				Color to use when rendering the texture.
@param BlendMode					Blending mode to use when rendering the texture.
@param Rotation					Rotation, in degrees, to render the texture.
@param PivotPoint				Normalized pivot point to use when rotating the texture.
```

<a id="sym-1292272"></a>

## UCanvas::K2_DrawMaterial

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 573 · prototype

```
void UCanvas::K2_DrawMaterial(UMaterialInterface * RenderMaterial,FVector2D ScreenPosition,FVector2D ScreenSize,FVector2D CoordinatePosition,FVector2D CoordinateSize=FVector2D::UnitVector,float Rotation=0.f,FVector2D PivotPoint=FVector2D (0.5f,0.5f))
```

[Разбор связанной реализации](symbols-1360.md#sym-1359463)

Комментарий исходника

```
Draws a material on the Canvas.

@param RenderMaterial			Material to use when rendering. Remember that only the emissive channel is able to be rendered as no lighting is performed when rendering to the Canvas.
@param ScreenPosition			Screen space position to render the texture.
@param ScreenSize				Screen space size to render the texture.
@param CoordinatePosition		Normalized UV starting coordinate to use when rendering the texture.
@param CoordinateSize			Normalized UV size coordinate to use when rendering the texture.
@param Rotation					Rotation, in degrees, to render the texture.
@param PivotPoint				Normalized pivot point to use when rotating the texture.
```

<a id="sym-1292273"></a>

## UCanvas::K2_DrawText

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 591 · prototype

```
void UCanvas::K2_DrawText(UFont * RenderFont,const FString & RenderText,FVector2D ScreenPosition,FVector2D Scale=FVector2D (1.0f,1.0f),FLinearColor RenderColor=FLinearColor::White,float Kerning=0.0f,FLinearColor ShadowColor=FLinearColor::Black,FVector2D ShadowOffset=FVector2D::UnitVector,bool bCentreX=false,bool bCentreY=false,bool bOutlined=false,FLinearColor OutlineColor=FLinearColor::Black)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359464)

Комментарий исходника

```
Draws text on the Canvas.

@param RenderFont				Font to use when rendering the text. If this is null, then a default engine font is used.
@param RenderText				Text to render on the Canvas.
@param ScreenPosition			Screen space position to render the text.
@param RenderColor				Color to render the text.
@param Kerning					Horizontal spacing adjustment to modify the spacing between each letter.
@param ShadowColor				Color to render the shadow of the text.
@param ShadowOffset				Pixel offset relative to the screen space position to render the shadow of the text.
@param bCentreX					If true, then interpret the screen space position X coordinate as the center of the rendered text.
@param bCentreY					If true, then interpret the screen space position Y coordinate as the center of the rendered text.
@param bOutlined					If true, then the text should be rendered with an outline.
@param OutlineColor				Color to render the outline for the text.
```

<a id="sym-1292274"></a>

## UCanvas::K2_DrawBorder

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 614 · prototype

```
void UCanvas::K2_DrawBorder(UTexture * BorderTexture,UTexture * BackgroundTexture,UTexture * LeftBorderTexture,UTexture * RightBorderTexture,UTexture * TopBorderTexture,UTexture * BottomBorderTexture,FVector2D ScreenPosition,FVector2D ScreenSize,FVector2D CoordinatePosition,FVector2D CoordinateSize=FVector2D::UnitVector,FLinearColor RenderColor=FLinearColor::White,FVector2D BorderScale=FVector2D (0.1f,0.1f),FVector2D BackgroundScale=FVector2D (0.1f,0.1f),float Rotation=0.0f,FVector2D PivotPoint=FVector2D (0.5f,0.5f),FVector2D CornerSize=FVector2D::ZeroVector)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359465)

Комментарий исходника

```
Draws a 3x3 grid border with tiled frame and tiled interior on the Canvas.

@param BorderTexture				Texture to use for border.
@param BackgroundTexture			Texture to use for border background.
@param LeftBorderTexture			Texture to use for the tiling left border.
@param RightBorderTexture		Texture to use for the tiling right border.
@param TopBorderTexture			Texture to use for the tiling top border.
@param BottomBorderTexture		Texture to use for the tiling bottom border.
@param ScreenPosition			Screen space position to render the texture.
@param ScreenSize				Screen space size to render the texture.
@param CoordinatePosition		Normalized UV starting coordinate to use when rendering the border texture.
@param CoordinateSize			Normalized UV size coordinate to use when rendering the border texture.
@param RenderColor				Color to tint the border.
@param BorderScale				Scale of the border.
@param BackgroundScale			Scale of the background.
@param Rotation					Rotation, in degrees, to render the texture.
@param PivotPoint				Normalized pivot point to use when rotating the texture.
@param CornerSize				Frame corner size in percent of frame texture (should be < 0.5f).
```

<a id="sym-1292275"></a>

## UCanvas::K2_DrawBox

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 625 · prototype

```
void UCanvas::K2_DrawBox(FVector2D ScreenPosition,FVector2D ScreenSize,float Thickness=1.0f,FLinearColor RenderColor=FLinearColor::White)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359466)

Комментарий исходника

```
Draws an unfilled box on the Canvas.

@param ScreenPosition			Screen space position to render the text.
@param ScreenSize				Screen space size to render the texture.
@param Thickness					How many pixels thick the box lines should be.
@param RenderColor				Color to tint the box.
```

<a id="sym-1292276"></a>

## UCanvas::K2_DrawTriangle

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 634 · prototype

```
void UCanvas::K2_DrawTriangle(UTexture * RenderTexture,TArray<FCanvasUVTri> Triangles)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359467)

Комментарий исходника

```
Draws a set of triangles on the Canvas.

@param RenderTexture				Texture to use when rendering the triangles. If no texture is set, then the default white texture is used.
@param Triangles					Triangles to render.
```

<a id="sym-1292277"></a>

## UCanvas::K2_DrawMaterialTriangle

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 643 · prototype

```
void UCanvas::K2_DrawMaterialTriangle(UMaterialInterface * RenderMaterial,TArray<FCanvasUVTri> Triangles)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359468)

Комментарий исходника

```
Draws a set of triangles on the Canvas.

@param RenderMaterial			Material to use when rendering. Remember that only the emissive channel is able to be rendered as no lighting is performed when rendering to the Canvas.
@param Triangles					Triangles to render.
```

<a id="sym-1292278"></a>

## UCanvas::K2_DrawPolygon

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 654 · prototype

```
void UCanvas::K2_DrawPolygon(UTexture * RenderTexture,FVector2D ScreenPosition,FVector2D Radius=FVector2D::UnitVector,int32 NumberOfSides=3,FLinearColor RenderColor=FLinearColor::White)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359469)

Комментарий исходника

```
Draws a polygon on the Canvas.

@param RenderTexture				Texture to use when rendering the triangles. If no texture is set, then the default white texture is used.
@param ScreenPosition			Screen space position to render the text.
@param Radius					How large in pixels this polygon should be.
@param NumberOfSides				How many sides this polygon should have. This should be above or equal to three.
@param RenderColor				Color to tint the polygon.
```

<a id="sym-1292279"></a>

## UCanvas::K2_Project

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 663 · prototype

```
FVector UCanvas::K2_Project(FVector WorldLocation)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359470)

Комментарий исходника

```
Performs a projection of a world space coordinates using the projection matrix set up for the Canvas.

@param WorldLocation				World space location to project onto the Canvas rendering plane.
@return							Returns a vector where X, Y defines a screen space position representing the world space location.
```

<a id="sym-1292280"></a>

## UCanvas::K2_Deproject

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 673 · prototype

```
void UCanvas::K2_Deproject(FVector2D ScreenPosition,FVector & WorldOrigin,FVector & WorldDirection)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359471)

Комментарий исходника

```
Performs a deprojection of a screen space coordinate using the projection matrix set up for the Canvas.

@param ScreenPosition			Screen space position to deproject to the World.
@param WorldOrigin				Vector which is the world position of the screen space position.
@param WorldDirection			Vector which can be used in a trace to determine what is "behind" the screen space position. Useful for object picking.
```

<a id="sym-1292281"></a>

## UCanvas::K2_StrLen

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 683 · prototype

```
FVector2D UCanvas::K2_StrLen(UFont * RenderFont,const FString & RenderText)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359472)

Комментарий исходника

```
Returns the wrapped text size in screen space coordinates.

@param RenderFont				Font to use when determining the size of the text. If this is null, then a default engine font is used.
@param RenderText				Text to determine the size of.
@return							Returns the screen space size of the text.
```

<a id="sym-1292282"></a>

## UCanvas::K2_TextSize

Source/Runtime/Engine/Classes/Engine/Canvas.h, строка 694 · prototype

```
FVector2D UCanvas::K2_TextSize(UFont * RenderFont,const FString & RenderText,FVector2D Scale=FVector2D::UnitVector)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359473)

Комментарий исходника

```
Returns the clipped text size in screen space coordinates.

@param RenderFont				Font to use when determining the size of the text. If this is null, then a default engine font is used.
@param RenderText				Text to determine the size of.
@param Scale						Scale of the font to use when determining the size of the text.
@return							Returns the screen space size of the text.
```

<a id="sym-1292283"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Engine/Classes/Engine/CanvasRenderTarget2D.h, строка 15 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FOnCanvasRenderTargetUpdate,UCanvas *,Canvas,int32,Width,int32,Height)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCanvasRenderTargetUpdate,UCanvas *,Canvas,int32,Width,int32,Height). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-1292284"></a>

## UCanvasRenderTarget2D::UpdateResourceWithParams

Source/Runtime/Engine/Classes/Engine/CanvasRenderTarget2D.h, строка 33 · prototype

```
void UCanvasRenderTarget2D::UpdateResourceWithParams(EUpdateResourceFlags InFlags)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318811)

<a id="sym-1292285"></a>

## UCanvasRenderTarget2D::UpdateResource

Source/Runtime/Engine/Classes/Engine/CanvasRenderTarget2D.h, строка 44 · function

```
void UCanvasRenderTarget2D::UpdateResource()
```

Передаёт управление UpdateResourceWithParams с аргументами EUpdateResourceFlags::None. Сам вызов записан как отдельная инструкция.

AST · строки 44–44

```
44 Вызывает UpdateResourceWithParams(EUpdateResourceFlags::None)
```

<a id="sym-1292286"></a>

## UCanvasRenderTarget2D::CreateCanvasRenderTarget2D

Source/Runtime/Engine/Classes/Engine/CanvasRenderTarget2D.h, строка 57 · prototype

```
UCanvasRenderTarget2D * UCanvasRenderTarget2D::CreateCanvasRenderTarget2D(UObject * WorldContextObject,TSubclassOf<UCanvasRenderTarget2D> CanvasRenderTarget2DClass,int32 Width=1024,int32 Height=1024)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318820)

Комментарий исходника

```
Creates a new canvas render target and initializes it to the specified dimensions

@param	WorldContextObject	The world where this render target will be rendered for
@param	CanvasRenderTarget2DClass	Class of the render target.  Unless you want to use a special sub-class, you can simply pass UCanvasRenderTarget2D::StaticClass() here.
@param	Width				Width of the render target.
@param	Height				Height of the render target.

@return						Returns the instanced render target.
```

<a id="sym-1292287"></a>

## UCanvasRenderTarget2D::ReceiveUpdate

Source/Runtime/Engine/Classes/Engine/CanvasRenderTarget2D.h, строка 67 · prototype

```
void UCanvasRenderTarget2D::ReceiveUpdate(UCanvas * Canvas,int32 Width,int32 Height)
```

Явное объявление · строки 67–67

```
67 Объявляет событие UCanvasRenderTarget2D::ReceiveUpdate для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1292288"></a>

## UCanvasRenderTarget2D::GetSize

Source/Runtime/Engine/Classes/Engine/CanvasRenderTarget2D.h, строка 76 · prototype

```
void UCanvasRenderTarget2D::GetSize(int32 & Width,int32 & Height)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318821)

Комментарий исходника

```
Gets a specific render target's size from the global map of canvas render targets.

@param	Width	Output variable for the render target's width
@param	Height	Output variable for the render target's height
```

<a id="sym-1292289"></a>

## UCanvasRenderTarget2D::GetWorld

Source/Runtime/Engine/Classes/Engine/CanvasRenderTarget2D.h, строка 84 · prototype

```
UWorld * UCanvasRenderTarget2D::GetWorld() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318822)

Комментарий исходника

```
UObject overrides
```

<a id="sym-1292290"></a>

## UCanvasRenderTarget2D::FastUpdateResource

Source/Runtime/Engine/Classes/Engine/CanvasRenderTarget2D.h, строка 87 · prototype

```
void UCanvasRenderTarget2D::FastUpdateResource()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318812)

Комментарий исходника

```
Don't delete the underlying resource if it already exists
```

<a id="sym-1292291"></a>

## UCanvasRenderTarget2D::ShouldClearRenderTargetOnReceiveUpdate

Source/Runtime/Engine/Classes/Engine/CanvasRenderTarget2D.h, строка 89 · function

```
bool UCanvasRenderTarget2D::ShouldClearRenderTargetOnReceiveUpdate() const
```

AST · строки 89–89

```
89 Возвращает bShouldClearRenderTargetOnReceiveUpdate
```

<a id="sym-1292292"></a>

## UCanvasRenderTarget2D::SetShouldClearRenderTargetOnReceiveUpdate

Source/Runtime/Engine/Classes/Engine/CanvasRenderTarget2D.h, строка 90 · function

```
void UCanvasRenderTarget2D::SetShouldClearRenderTargetOnReceiveUpdate(bool bInShouldClearRenderTargetOnReceiveUpdate)
```

Выполняет присваивание bShouldClearRenderTargetOnReceiveUpdate из bInShouldClearRenderTargetOnReceiveUpdate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–93

```
92 Записывает в bShouldClearRenderTargetOnReceiveUpdate значение bInShouldClearRenderTargetOnReceiveUpdate
```

<a id="sym-1292293"></a>

## UCanvasRenderTarget2D::GetSampleCount

Source/Runtime/Engine/Classes/Engine/CanvasRenderTarget2D.h, строка 96 · prototype

```
ETextureRenderTargetSampleCount UCanvasRenderTarget2D::GetSampleCount() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318813)

<a id="sym-1292294"></a>

## UCanvasRenderTarget2D::SetSampleCount

Source/Runtime/Engine/Classes/Engine/CanvasRenderTarget2D.h, строка 99 · prototype

```
void UCanvasRenderTarget2D::SetSampleCount(ETextureRenderTargetSampleCount InSampleCount)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318814)

<a id="sym-1292295"></a>

## UCanvasRenderTarget2D::CanEditChange

Source/Runtime/Engine/Classes/Engine/CanvasRenderTarget2D.h, строка 102 · prototype

```
bool UCanvasRenderTarget2D::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318815)

<a id="sym-1292296"></a>

## UCanvasRenderTarget2D::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/CanvasRenderTarget2D.h, строка 103 · prototype

```
void UCanvasRenderTarget2D::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318816)

<a id="sym-1292297"></a>

## UCanvasRenderTarget2D::RepaintCanvas

Source/Runtime/Engine/Classes/Engine/CanvasRenderTarget2D.h, строка 108 · prototype

```
void UCanvasRenderTarget2D::RepaintCanvas()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318817)

<a id="sym-1292298"></a>

## UCanvasRenderTarget2D::OnSampleCountChanged

Source/Runtime/Engine/Classes/Engine/CanvasRenderTarget2D.h, строка 110 · prototype

```
void UCanvasRenderTarget2D::OnSampleCountChanged()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318819)

<a id="sym-1292299"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Classes/Engine/Channel.h, строка 45 · prototype

```
ENUM_CLASS_FLAGS(EChannelCreateFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1292300"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Classes/Engine/Channel.h, строка 52 · prototype

```
ENUM_CLASS_FLAGS(EChannelGetAdditionalRequiredBunchesFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1292301"></a>

## UChannel::BeginDestroy

Source/Runtime/Engine/Classes/Engine/Channel.h, строка 98 · prototype

```
void UChannel::BeginDestroy()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324433)

<a id="sym-1292302"></a>

## UChannel::Serialize

Source/Runtime/Engine/Classes/Engine/Channel.h, строка 99 · prototype

```
void UChannel::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324434)

<a id="sym-1292303"></a>

## UChannel::Init

Source/Runtime/Engine/Classes/Engine/Channel.h, строка 103 · prototype

```
void UChannel::Init(UNetConnection * InConnection,int32 InChIndex,EChannelCreateFlags CreateFlags)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324428)

Комментарий исходника

```
Initialize this channel for the given connection and index.
```

<a id="sym-1292304"></a>

## UChannel::ReInit

Source/Runtime/Engine/Classes/Engine/Channel.h, строка 106 · function

```
void UChannel::ReInit()
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-1292305"></a>

## UChannel::SetClosingFlag

Source/Runtime/Engine/Classes/Engine/Channel.h, строка 109 · prototype

```
void UChannel::SetClosingFlag()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324429)

Комментарий исходника

```
Set the closing flag.
```

<a id="sym-1292306"></a>

## UChannel::Close

Source/Runtime/Engine/Classes/Engine/Channel.h, строка 112 · prototype

```
int64 UChannel::Close(EChannelCloseReason Reason)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324430)

Комментарий исходника

```
Close the base channel. Returns how many bits were written to the send buffer
```

<a id="sym-1292307"></a>

## UChannel::Describe

Source/Runtime/Engine/Classes/Engine/Channel.h, строка 115 · prototype

```
FString UChannel::Describe()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324454)

Комментарий исходника

```
Describe the channel.
```

<a id="sym-1292308"></a>

## UChannel::ReceivedBunch

Source/Runtime/Engine/Classes/Engine/Channel.h, строка 118 · prototype

```
void UChannel::ReceivedBunch(FInBunch & Bunch)
```

Явное объявление · строки 118–118

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1292309"></a>

## UChannel::ReceivedAck

Source/Runtime/Engine/Classes/Engine/Channel.h, строка 121 · prototype

```
void UChannel::ReceivedAck(int32 AckPacketId)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324457)

Комментарий исходника

```
Positive acknowledgment processing.
```

<a id="sym-1292310"></a>

## UChannel::ReceivedNak

Source/Runtime/Engine/Classes/Engine/Channel.h, строка 124 · prototype

```
void UChannel::ReceivedNak(int32 NakPacketId)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324458)

Комментарий исходника

```
Negative acknowledgment processing.
```

<a id="sym-1292311"></a>

## UChannel::Tick

Source/Runtime/Engine/Classes/Engine/Channel.h, строка 127 · prototype

```
void UChannel::Tick()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324437)

Комментарий исходника

```
Handle time passing on this channel.
```

<a id="sym-1292312"></a>

## UChannel::CanStopTicking

Source/Runtime/Engine/Classes/Engine/Channel.h, строка 130 · function

```
bool UChannel::CanStopTicking() const
```

Возвращает результат применения оператора ! к bPendingDormancy.

AST · строки 130–130

```
130 Возвращает !bPendingDormancy
```

<a id="sym-1292313"></a>

## UChannel::ReceivedAcks

Source/Runtime/Engine/Classes/Engine/Channel.h, строка 134 · prototype

```
bool UChannel::ReceivedAcks(EChannelCloseReason & OutCloseReason)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324435)

Комментарий исходника

```
Handle an acknowledgment on this channel, returns true if the channel should be closed and fills in the OutCloseReason leaving it to the caller to cleanup the channel. Note: Temporary channels might be closed/cleaned-up by this call.
```

<a id="sym-1292314"></a>

## UChannel::ReceivedAcks

Source/Runtime/Engine/Classes/Engine/Channel.h, строка 137 · prototype

```
void UChannel::ReceivedAcks()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324436)

Комментарий исходника

```
Handle an acknowledgment on this channel. Note: Channel might be closed/cleaned-up by this call.
```

<a id="sym-1292315"></a>

## UChannel::ReceivedSequencedBunch

Source/Runtime/Engine/Classes/Engine/Channel.h, строка 140 · prototype

```
bool UChannel::ReceivedSequencedBunch(FInBunch & Bunch)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324439)

Комментарий исходника

```
Process a properly-sequenced bunch.
```

<a id="sym-1292316"></a>

## UChannel::ReceivedRawBunch

Source/Runtime/Engine/Classes/Engine/Channel.h, строка 146 · prototype

```
void UChannel::ReceivedRawBunch(FInBunch & Bunch,bool & bOutSkipAck)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324440)

Комментарий исходника

```
Process a raw, possibly out-of-sequence bunch: either queue it or dispatch it.
The bunch is sure not to be discarded.
```

<a id="sym-1292317"></a>

## UChannel::AppendExportBunches

Source/Runtime/Engine/Classes/Engine/Channel.h, строка 150 · prototype

```
void UChannel::AppendExportBunches(TArray<FOutBunch * > & OutExportBunches)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324443)

Комментарий исходника

```
Append any export bunches
```

<a id="sym-1292318"></a>

## UChannel::GetAdditionalRequiredBunches

Source/Runtime/Engine/Classes/Engine/Channel.h, строка 153 · prototype

```
TArray<FOutBunch * > UChannel::GetAdditionalRequiredBunches(const FOutBunch & OutgoingBunch,EChannelGetAdditionalRequiredBunchesFlags Flags=EChannelGetAdditionalRequiredBunchesFlags::None)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324444)

Комментарий исходника

```
Returns any additional bunches (such as exports) needed by the passed-in OutgoingBunch
```

<a id="sym-1292319"></a>

## UChannel::AppendMustBeMappedGuids

Source/Runtime/Engine/Classes/Engine/Channel.h, строка 156 · prototype

```
void UChannel::AppendMustBeMappedGuids(FOutBunch * Bunch)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324445)

Комментарий исходника

```
Append any "must be mapped" guids to front of bunch. These are guids that the client will wait on before processing this bunch.
```

<a id="sym-1292320"></a>

## UChannel::SendBunch

Source/Runtime/Engine/Classes/Engine/Channel.h, строка 159 · prototype

```
FPacketIdRange UChannel::SendBunch(FOutBunch * Bunch,bool Merge)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324451)

Комментарий исходника

```
Send a bunch if it's not overflowed, and queue it if it's reliable.
```

<a id="sym-1292321"></a>

## UChannel::IsNetReady

Source/Runtime/Engine/Classes/Engine/Channel.h, строка 163 · prototype

```
int32 UChannel::IsNetReady(bool Saturate)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324455)

Комментарий исходника

```
Return whether this channel is ready for sending.
```

<a id="sym-1292322"></a>

## UChannel::IsNetReady

Source/Runtime/Engine/Classes/Engine/Channel.h, строка 166 · prototype

```
bool UChannel::IsNetReady() const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324456)

Комментарий исходника

```
Returns true if this channel is ready to send and has not exceeded the bandwidth limit yet.
```

<a id="sym-1292323"></a>

## UChannel::AssertInSequenced

Source/Runtime/Engine/Classes/Engine/Channel.h, строка 169 · prototype

```
void UChannel::AssertInSequenced()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324438)

Комментарий исходника

```
Make sure the incoming buffer is in sequence and there are no duplicates.
```

<a id="sym-1292324"></a>

## UChannel::ConditionalCleanUp

Source/Runtime/Engine/Classes/Engine/Channel.h, строка 172 · prototype

```
void UChannel::ConditionalCleanUp(const bool bForDestroy,EChannelCloseReason CloseReason)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324431)

Комментарий исходника

```
cleans up channel if it hasn't already been
```

<a id="sym-1292325"></a>

## UChannel::ReadyForDormancy

Source/Runtime/Engine/Classes/Engine/Channel.h, строка 175 · function

```
bool UChannel::ReadyForDormancy(bool suppressLogs=false)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 175–175

```
175 Возвращает false
```

<a id="sym-1292326"></a>

## UChannel::StartBecomingDormant

Source/Runtime/Engine/Classes/Engine/Channel.h, строка 178 · function

```
void UChannel::StartBecomingDormant()
```

AST · строки 178–178

```
178 Пустое тело функции.
```

<a id="sym-1292327"></a>

## UChannel::PrintReliableBunchBuffer

Source/Runtime/Engine/Classes/Engine/Channel.h, строка 181 · prototype

```
void UChannel::PrintReliableBunchBuffer()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324459)

<a id="sym-1292328"></a>

## UChannel::AddedToChannelPool

Source/Runtime/Engine/Classes/Engine/Channel.h, строка 184 · prototype

```
void UChannel::AddedToChannelPool()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324460)

Комментарий исходника

```
Notification that this channel has been placed in a channel pool and needs to reset to its original state so it can be used again like a new channel
```

<a id="sym-1292329"></a>

## UChannel::HasAcknowledgedAllReliableData

Source/Runtime/Engine/Classes/Engine/Channel.h, строка 187 · prototype

```
bool UChannel::HasAcknowledgedAllReliableData() const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324461)

Комментарий исходника

```
Returns true if this channel has flushed and acknowledged pending reliable data during a graceful close (when net.EnableGracefulClose is true)
```

<a id="sym-1292330"></a>

## UChannel::SupportsParallelTick

Source/Runtime/Engine/Classes/Engine/Channel.h, строка 190 · function

```
bool UChannel::SupportsParallelTick() const
```

AST · строки 190–193

```
192 Возвращает bSupportsParallelTick
```

<a id="sym-1292331"></a>

## UChannel::BecomeDormant

Source/Runtime/Engine/Classes/Engine/Channel.h, строка 198 · function

```
void UChannel::BecomeDormant()
```

AST · строки 198–198

```
198 Пустое тело функции.
```

<a id="sym-1292332"></a>

## UChannel::CleanUp

Source/Runtime/Engine/Classes/Engine/Channel.h, строка 201 · prototype

```
bool UChannel::CleanUp(const bool bForDestroy,EChannelCloseReason CloseReason)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324432)

Комментарий исходника

```
cleans up channel structures and nulls references to the channel
```

<a id="sym-1292333"></a>

## UChannel::SetReplicationPaused

Source/Runtime/Engine/Classes/Engine/Channel.h, строка 205 · function

```
void UChannel::SetReplicationPaused(bool InbIsReplicationPaused)
```

AST с фрагментами · строки 205–210

```
207 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bIsReplicationPaused = InbIsReplicationPaused;
209 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1292334"></a>

## UChannel::IsReplicationPaused

Source/Runtime/Engine/Classes/Engine/Channel.h, строка 214 · function

```
bool UChannel::IsReplicationPaused()
```

AST с фрагментами · строки 214–219

```
216 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return bIsReplicationPaused;
218 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1292335"></a>

## UChannel::SendRawBunch

Source/Runtime/Engine/Classes/Engine/Channel.h, строка 224 · prototype

```
int32 UChannel::SendRawBunch(FOutBunch * Bunch,bool Merge,const FNetTraceCollector * Collector=nullptr)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324453)

Комментарий исходника

```
Just sends the bunch out on the connection
```

<a id="sym-1292336"></a>

## UChannel::PrepBunch

Source/Runtime/Engine/Classes/Engine/Channel.h, строка 227 · prototype

```
FOutBunch * UChannel::PrepBunch(FOutBunch * Bunch,FOutBunch * OutBunch,bool Merge)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324452)

Комментарий исходника

```
Final step to prepare bunch to be sent. If reliable, adds to acknowldege list.
```

<a id="sym-1292337"></a>

## UChannel::ReceivedNextBunch

Source/Runtime/Engine/Classes/Engine/Channel.h, строка 230 · prototype

```
bool UChannel::ReceivedNextBunch(FInBunch & Bunch,bool & bOutSkipAck)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324442)

Комментарий исходника

```
Received next bunch to process. This handles partial bunches
```

<a id="sym-1292338"></a>

## UE::Net::ENUM_CLASS_FLAGS

Source/Runtime/Engine/Classes/Engine/ChildConnection.h, строка 19 · prototype

```
UE::Net::ENUM_CLASS_FLAGS(ECloseChildFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1292339"></a>

## UChildConnection::GetParentConnection

Source/Runtime/Engine/Classes/Engine/ChildConnection.h, строка 36 · function

```
UNetConnection * UChildConnection::GetParentConnection()
```

AST · строки 36–36

```
36 Возвращает Parent
```

<a id="sym-1292340"></a>

## UChildConnection::GetUChildConnection

Source/Runtime/Engine/Classes/Engine/ChildConnection.h, строка 40 · function

```
UChildConnection * UChildConnection::GetUChildConnection()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 40–43

```
42 Возвращает this
```

<a id="sym-1292341"></a>

## UChildConnection::LowLevelGetRemoteAddress

Source/Runtime/Engine/Classes/Engine/ChildConnection.h, строка 45 · function

```
FString UChildConnection::LowLevelGetRemoteAddress(bool bAppendPort=false)
```

Возвращает результат Parent->LowLevelGetRemoteAddress с аргументами bAppendPort. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает Parent->LowLevelGetRemoteAddress(bAppendPort)
```

<a id="sym-1292342"></a>

## UChildConnection::LowLevelDescribe

Source/Runtime/Engine/Classes/Engine/ChildConnection.h, строка 50 · function

```
FString UChildConnection::LowLevelDescribe()
```

Возвращает результат Parent->LowLevelDescribe без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает Parent->LowLevelDescribe()
```

<a id="sym-1292343"></a>

## UChildConnection::LowLevelSend

Source/Runtime/Engine/Classes/Engine/ChildConnection.h, строка 55 · function

```
void UChildConnection::LowLevelSend(void * Data,int32 CountBits,FOutPacketTraits & Traits)
```

AST · строки 55–57

```
56 Пустое тело функции.
```

<a id="sym-1292344"></a>

## UChildConnection::InitSendBuffer

Source/Runtime/Engine/Classes/Engine/ChildConnection.h, строка 59 · function

```
void UChildConnection::InitSendBuffer()
```

Передаёт управление Parent->InitSendBuffer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает Parent->InitSendBuffer()
```

<a id="sym-1292345"></a>

## UChildConnection::AssertValid

Source/Runtime/Engine/Classes/Engine/ChildConnection.h, строка 64 · function

```
void UChildConnection::AssertValid()
```

Передаёт управление Parent->AssertValid без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает Parent->AssertValid()
```

<a id="sym-1292346"></a>

## UChildConnection::FlushNet

Source/Runtime/Engine/Classes/Engine/ChildConnection.h, строка 69 · function

```
void UChildConnection::FlushNet(bool bIgnoreSimulation=false)
```

Передаёт управление Parent->FlushNet с аргументами bIgnoreSimulation. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает Parent->FlushNet(bIgnoreSimulation)
```

<a id="sym-1292347"></a>

## UChildConnection::IsNetReady

Source/Runtime/Engine/Classes/Engine/ChildConnection.h, строка 75 · function

```
int32 UChildConnection::IsNetReady(bool Saturate)
```

AST с фрагментами · строки 75–80

```
77 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return Parent->IsNetReady(Saturate);
79 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1292348"></a>

## UChildConnection::IsNetReady

Source/Runtime/Engine/Classes/Engine/ChildConnection.h, строка 82 · function

```
bool UChildConnection::IsNetReady() const
```

Возвращает результат Parent->IsNetReady без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает Parent->IsNetReady()
```

<a id="sym-1292349"></a>

## UChildConnection::IsEncryptionEnabled

Source/Runtime/Engine/Classes/Engine/ChildConnection.h, строка 87 · function

```
bool UChildConnection::IsEncryptionEnabled() const
```

Возвращает результат Parent->IsEncryptionEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает Parent->IsEncryptionEnabled()
```

<a id="sym-1292350"></a>

## UChildConnection::Tick

Source/Runtime/Engine/Classes/Engine/ChildConnection.h, строка 92 · function

```
void UChildConnection::Tick(float DeltaSeconds)
```

AST · строки 92–95

```
94 Вызывает SetConnectionState(Parent->GetConnectionState())
```

<a id="sym-1292351"></a>

## UChildConnection::GracefulClose

Source/Runtime/Engine/Classes/Engine/ChildConnection.h, строка 96 · prototype

```
void UChildConnection::GracefulClose(FNetCloseResult && CloseReason)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340042)

<a id="sym-1292352"></a>

## UChildConnection::HandleClientPlayer

Source/Runtime/Engine/Classes/Engine/ChildConnection.h, строка 97 · prototype

```
void UChildConnection::HandleClientPlayer(class APlayerController * PC,class UNetConnection * NetConnection)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340114)

<a id="sym-1292353"></a>

## UChildConnection::CleanUp

Source/Runtime/Engine/Classes/Engine/ChildConnection.h, строка 98 · prototype

```
void UChildConnection::CleanUp()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340035)

<a id="sym-1292354"></a>

## UChildConnection::CloseAndRemoveChild

Source/Runtime/Engine/Classes/Engine/ChildConnection.h, строка 101 · prototype

```
void UChildConnection::CloseAndRemoveChild(UE::Net::ECloseChildFlags Flags)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340037)

Комментарий исходника

```
Close the child connection without closing the parent and any other child connections and remove it from it's parent.
```

<a id="sym-1292355"></a>

## UChildConnection::InitRemoteConnection

Source/Runtime/Engine/Classes/Engine/ChildConnection.h, строка 103 · function

```
void UChildConnection::InitRemoteConnection(UNetDriver * InDriver,class FSocket * InSocket,const FURL & InURL,const class FInternetAddr & InRemoteAddr,EConnectionState InState,int32 InMaxPacket=0,int32 InPacketOverhead=0)
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-1292356"></a>

## UChildConnection::InitLocalConnection

Source/Runtime/Engine/Classes/Engine/ChildConnection.h, строка 104 · function

```
void UChildConnection::InitLocalConnection(UNetDriver * InDriver,class FSocket * InSocket,const FURL & InURL,EConnectionState InState,int32 InMaxPacket=0,int32 InPacketOverhead=0)
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-1292357"></a>

## UChildConnection::InitChildConnection

Source/Runtime/Engine/Classes/Engine/ChildConnection.h, строка 106 · prototype

```
void UChildConnection::InitChildConnection(UNetDriver * InDriver,UNetConnection * InParent)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340038)

<a id="sym-1292358"></a>

## UChildConnection::SetProxyConnection

Source/Runtime/Engine/Classes/Engine/ChildConnection.h, строка 108 · prototype

```
void UChildConnection::SetProxyConnection(bool bEnabled)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340039)

<a id="sym-1292359"></a>

## UChildConnection::IsProxyConnection

Source/Runtime/Engine/Classes/Engine/ChildConnection.h, строка 109 · prototype

```
bool UChildConnection::IsProxyConnection() const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340040)

<a id="sym-1292360"></a>

## UChildConnection::AssignConnectionHandle

Source/Runtime/Engine/Classes/Engine/ChildConnection.h, строка 112 · prototype

```
void UChildConnection::AssignConnectionHandle()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340041)

<a id="sym-1292361"></a>

## UChildConnection::RemoveLocalPlayer

Source/Runtime/Engine/Classes/Engine/ChildConnection.h, строка 115 · prototype

```
void UChildConnection::RemoveLocalPlayer(UGameInstance * GameInstance,ULocalPlayer * LocalPlayer)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340036)

<a id="sym-1292362"></a>

## UCloudStorageBase::Init

Source/Runtime/Engine/Classes/Engine/CloudStorageBase.h, строка 48 · prototype

```
void UCloudStorageBase::Init()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349535)

Комментарий исходника

```
Performs any initialization.
```

<a id="sym-1292363"></a>

## UCloudStorageBase::ReadKeyValue

Source/Runtime/Engine/Classes/Engine/CloudStorageBase.h, строка 59 · prototype

```
bool UCloudStorageBase::ReadKeyValue(const FString & KeyName,EPlatformInterfaceDataType Type,class UObject * SerializedObj=nullptr)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349536)

Комментарий исходника

```
Initiate reading a key/value pair from cloud storage. A CSD_KeyValueReadComplete.
delegate will be called when it completes (if this function returns true).

@param KeyName String name of the key to retrieve.
@param Type Type of data to retrieve .
@param SerializedObj If you are reading an object (PIDT_Object), it will de-serialize the binary blob into this object.
@return true on success, false otherwise.
```

<a id="sym-1292364"></a>

## UCloudStorageBase::WriteKeyValue

Source/Runtime/Engine/Classes/Engine/CloudStorageBase.h, строка 69 · prototype

```
bool UCloudStorageBase::WriteKeyValue(const FString & KeyName,const FPlatformInterfaceData & Value)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349537)

Комментарий исходника

```
Write a key/value pair to the cloud. A CSD_KeyValueWriteComplete.
delegate will be called when it completes (if this function returns true).

@param KeyName String name of the key to write.
@param Value The type and value to write.
@return true on success, false otherwise.
```

<a id="sym-1292365"></a>

## UCloudStorageBase::QueryForCloudDocuments

Source/Runtime/Engine/Classes/Engine/CloudStorageBase.h, строка 80 · prototype

```
bool UCloudStorageBase::QueryForCloudDocuments()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349538)

Комментарий исходника

```
Kick off an async query of documents that exist in the cloud. If any documents have
already been retrieved, this will flush those documents, and refresh the set. A
CSD_DocumentQueryComplete delegate will be called when it completes  (if this 
function returns true). Then use GetNumCloudDocuments() and GetCloudDocumentName() 
to get the information about any existing documents.

@return true on success, false otherwise.
```

<a id="sym-1292366"></a>

## UCloudStorageBase::GetNumCloudDocuments

Source/Runtime/Engine/Classes/Engine/CloudStorageBase.h, строка 85 · prototype

```
int32 UCloudStorageBase::GetNumCloudDocuments(bool bIsForConflict=false)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349539)

Комментарий исходника

```
@return the number of documents that are known to exist in the cloud
```

<a id="sym-1292367"></a>

## UCloudStorageBase::GetCloudDocumentName

Source/Runtime/Engine/Classes/Engine/CloudStorageBase.h, строка 90 · prototype

```
FString UCloudStorageBase::GetCloudDocumentName(int32 Index)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349540)

Комментарий исходника

```
@return the name of the given cloud by index (up to GetNumCloudDocuments() - 1)
```

<a id="sym-1292368"></a>

## UCloudStorageBase::CreateCloudDocument

Source/Runtime/Engine/Classes/Engine/CloudStorageBase.h, строка 98 · prototype

```
int32 UCloudStorageBase::CreateCloudDocument(const FString & Filename)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349541)

Комментарий исходника

```
Create a new document in the cloud (uninitialized, unsaved, use the Write/Save functions)

@param Filename Filename for the cloud document (with any extension you want).
@return Index of the new document, or -1 on failure.
```

<a id="sym-1292369"></a>

## UCloudStorageBase::ReadCloudDocument

Source/Runtime/Engine/Classes/Engine/CloudStorageBase.h, строка 108 · prototype

```
bool UCloudStorageBase::ReadCloudDocument(int32 Index,bool bIsForConflict=false)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349542)

Комментарий исходника

```
Reads a document into memory (or whatever is needed so that the ParseDocumentAs* functions
operate synchronously without stalling the game). A CSD_DocumentReadComplete delegate
will be called (if this function returns true).

@param Index index of the document to read
@param True if successful
```

<a id="sym-1292370"></a>

## UCloudStorageBase::ParseDocumentAsString

Source/Runtime/Engine/Classes/Engine/CloudStorageBase.h, строка 118 · prototype

```
FString UCloudStorageBase::ParseDocumentAsString(int32 Index,bool bIsForConflict=false)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349543)

Комментарий исходника

```
Once a document has been read in, use this to return a string representing the 
entire document. This should only be used if SaveDocumentWithString was used to
generate the document.

@param Index index of the document to read
@return The document as a string. It will be empty if anything went wrong.
```

<a id="sym-1292371"></a>

## UCloudStorageBase::ParseDocumentAsBytes

Source/Runtime/Engine/Classes/Engine/CloudStorageBase.h, строка 127 · prototype

```
void UCloudStorageBase::ParseDocumentAsBytes(int32 Index,TArray<uint8> & ByteData,bool bIsForConflict=false)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349544)

Комментарий исходника

```
Once a document has been read in, use this to return a string representing the.
entire document. This should only be used if SaveDocumentWithString was used to generate the document.

@param Index index of the document to read.
@param ByteData The array of bytes to be filled out. It will be empty if anything went wrong.
```

<a id="sym-1292372"></a>

## UCloudStorageBase::ParseDocumentAsObject

Source/Runtime/Engine/Classes/Engine/CloudStorageBase.h, строка 139 · prototype

```
class:UObject * UCloudStorageBase::ParseDocumentAsObject(int32 Index,TSubclassOf<class UObject> ObjectClass,int32 ExpectedVersion,bool bIsForConflict=false)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349545)

Комментарий исходника

```
Once a document has been read in, use this to return a string representing the
entire document. This should only be used if SaveDocumentWithString was used to
generate the document.

@param Index index of the document to read.
@param ExpectedVersion Version number expected to be in the save data. If this doesn't match what's there, this function will return nullptr.
@param ObjectClass The class of the object to create.
@return The object deserialized from the document. It will be none if anything went wrongs.
```

<a id="sym-1292373"></a>

## UCloudStorageBase::WriteCloudDocument

Source/Runtime/Engine/Classes/Engine/CloudStorageBase.h, строка 148 · prototype

```
bool UCloudStorageBase::WriteCloudDocument(int32 Index)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349546)

Комментарий исходника

```
Writes a document that has been already "saved" using the SaveDocumentWith* functions.
A CSD_DocumentWriteComplete delegate will be called (if this function returns true).

@param Index index of the document to read.
@param True if successful.
```

<a id="sym-1292374"></a>

## UCloudStorageBase::SaveDocumentWithString

Source/Runtime/Engine/Classes/Engine/CloudStorageBase.h, строка 157 · prototype

```
bool UCloudStorageBase::SaveDocumentWithString(int32 Index,const FString & StringData)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349547)

Комментарий исходника

```
Prepare a document for writing to the cloud with a string as input data. This is synchronous.

@param Index index of the document to save.
@param StringData The data to put into the document.
@param True if successful
```

<a id="sym-1292375"></a>

## UCloudStorageBase::SaveDocumentWithBytes

Source/Runtime/Engine/Classes/Engine/CloudStorageBase.h, строка 166 · prototype

```
bool UCloudStorageBase::SaveDocumentWithBytes(int32 Index,const TArray<uint8> & ByteData)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349548)

Комментарий исходника

```
Prepare a document for writing to the cloud with an array of bytes as input data. This is synchronous.

@param Index index of the document to save.
@param ByteData The array of generic bytes to put into the document.
@param True if successful.
```

<a id="sym-1292376"></a>

## UCloudStorageBase::SaveDocumentWithObject

Source/Runtime/Engine/Classes/Engine/CloudStorageBase.h, строка 175 · prototype

```
bool UCloudStorageBase::SaveDocumentWithObject(int32 Index,class UObject * ObjectData,int32 SaveVersion)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349549)

Комментарий исходника

```
Prepare a document for writing to the cloud with an object as input data. This is synchronous.

@param Index index of the document to save.
@param ObjectData The object to serialize to bytes and put into the document.
@param true on success, false otherwise.
```

<a id="sym-1292377"></a>

## UCloudStorageBase::ResolveConflictWithNewestDocument

Source/Runtime/Engine/Classes/Engine/CloudStorageBase.h, строка 181 · prototype

```
bool UCloudStorageBase::ResolveConflictWithNewestDocument()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349550)

Комментарий исходника

```
If there was a conflict notification, this will simply tell the cloud interface
to choose the most recently modified version, and toss any others.
```

<a id="sym-1292378"></a>

## UCloudStorageBase::ResolveConflictWithVersionIndex

Source/Runtime/Engine/Classes/Engine/CloudStorageBase.h, строка 190 · prototype

```
bool UCloudStorageBase::ResolveConflictWithVersionIndex(int32 Index)
```

[Разбор связанной реализации](symbols-1350.md#sym-1349551)

Комментарий исходника

```
If there was a conflict notification, this will tell the cloud interface
to choose the version with a given Index to be the primary version, and to
toss any others.

@param Index Conflict version index.
```

<a id="sym-1292379"></a>

## FCollisionProfileName::FCollisionProfileName

Source/Runtime/Engine/Classes/Engine/CollisionProfile.h, строка 27 · function

```
GENERATED_USTRUCT_BODY () FCollisionProfileName::FCollisionProfileName()
```

AST · строки 27–29

```
28 Инициализирует — : Name(NAME_None)
29 Пустое тело функции.
```

<a id="sym-1292380"></a>

## FCollisionProfileName::FCollisionProfileName

Source/Runtime/Engine/Classes/Engine/CollisionProfile.h, строка 31 · function

```
FCollisionProfileName::FCollisionProfileName(const FName InName)
```

AST · строки 31–33

```
32 Инициализирует — : Name(InName)
33 Пустое тело функции.
```

<a id="sym-1292381"></a>

## FCollisionResponseTemplate::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/CollisionProfile.h, строка 46 · prototype

```
FCollisionResponseTemplate::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1292382"></a>

## FCollisionResponseTemplate::FCollisionResponseTemplate

Source/Runtime/Engine/Classes/Engine/CollisionProfile.h, строка 82 · prototype

```
FCollisionResponseTemplate::FCollisionResponseTemplate()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319362)

Комментарий исходника

```
This constructor
```

<a id="sym-1292383"></a>

## FCollisionResponseTemplate::IsEqual

Source/Runtime/Engine/Classes/Engine/CollisionProfile.h, строка 84 · prototype

```
bool FCollisionResponseTemplate::IsEqual(const TEnumAsByte<ECollisionEnabled::Type> InCollisionEnabled,const TEnumAsByte<enum ECollisionChannel> InCollisionObjectType,const struct FCollisionResponseContainer & InResponseToChannels)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319363)

<a id="sym-1292384"></a>

## FCollisionResponseTemplate::CreateCustomResponsesFromResponseContainers

Source/Runtime/Engine/Classes/Engine/CollisionProfile.h, строка 88 · prototype

```
void FCollisionResponseTemplate::CreateCustomResponsesFromResponseContainers()
```

Реализация для этой записи пока не установлена.

<a id="sym-1292385"></a>

## FCustomChannelSetup::FCustomChannelSetup

Source/Runtime/Engine/Classes/Engine/CollisionProfile.h, строка 120 · function

```
FCustomChannelSetup::FCustomChannelSetup()
```

AST · строки 120–125

```
121 Инициализирует — : Channel(ECC_WorldStatic) , DefaultResponse(ECR_Block) , bTraceType(false) , bStaticObject(false)
125 Пустое тело функции.
```

<a id="sym-1292386"></a>

## FCustomChannelSetup::operator ==

Source/Runtime/Engine/Classes/Engine/CollisionProfile.h, строка 127 · function

```
bool FCustomChannelSetup::operator ==(const FCustomChannelSetup & Other) const
```

AST · строки 127–130

```
129 Возвращает (Channel == Other.Channel)
```

<a id="sym-1292387"></a>

## FCustomProfile::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/CollisionProfile.h, строка 144 · prototype

```
FCustomProfile::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1292388"></a>

## UCollisionProfile::Get

Source/Runtime/Engine/Classes/Engine/CollisionProfile.h, строка 199 · prototype

```
UCollisionProfile * UCollisionProfile::Get()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319365)

Комментарий исходника

```
Accessor and initializer *
```

<a id="sym-1292389"></a>

## UCollisionProfile::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/CollisionProfile.h, строка 202 · prototype

```
UCollisionProfile::DECLARE_MULTICAST_DELEGATE_OneParam(FOnLoadProfileConfig,UCollisionProfile *)
```

Явное объявление · строки 202–202

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLoadProfileConfig,UCollisionProfile *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1292390"></a>

## UCollisionProfile::PostReloadConfig

Source/Runtime/Engine/Classes/Engine/CollisionProfile.h, строка 206 · prototype

```
void UCollisionProfile::PostReloadConfig(class FProperty * PropertyThatWasLoaded)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319366)

Комментарий исходника

```
Begin UObject interface
```

<a id="sym-1292391"></a>

## UCollisionProfile::GetProfileNames

Source/Runtime/Engine/Classes/Engine/CollisionProfile.h, строка 210 · prototype

```
void UCollisionProfile::GetProfileNames(TArray<TSharedPtr<FName>> & OutNameList)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319367)

Комментарий исходника

```
Fill up the array with the profile names *
```

<a id="sym-1292392"></a>

## UCollisionProfile::GetChannelAndResponseParams

Source/Runtime/Engine/Classes/Engine/CollisionProfile.h, строка 213 · prototype

```
bool UCollisionProfile::GetChannelAndResponseParams(FName ProfileName,ECollisionChannel & CollisionChannel,FCollisionResponseParams & ResponseParams)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319368)

Комментарий исходника

```
Get the channel and response params from the specified profile
```

<a id="sym-1292393"></a>

## UCollisionProfile::ReadConfig

Source/Runtime/Engine/Classes/Engine/CollisionProfile.h, строка 216 · prototype

```
bool UCollisionProfile::ReadConfig(FName ProfileName,struct FBodyInstance & BodyInstance) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319373)

Комментарий исходника

```
Fill up the loaded config of the profile name to the BodyInstance *
```

<a id="sym-1292394"></a>

## UCollisionProfile::GetProfileTemplate

Source/Runtime/Engine/Classes/Engine/CollisionProfile.h, строка 219 · prototype

```
bool UCollisionProfile::GetProfileTemplate(FName ProfileName,struct FCollisionResponseTemplate & ProfileData) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319369)

Комментарий исходника

```
Fill up the loaded config of the profile name to the BodyInstance *
```

<a id="sym-1292395"></a>

## UCollisionProfile::LookForProfileRedirect

Source/Runtime/Engine/Classes/Engine/CollisionProfile.h, строка 222 · prototype

```
const FName * UCollisionProfile::LookForProfileRedirect(FName ProfileName) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319371)

Комментарий исходника

```
Check if this profile name has been redirected *
```

<a id="sym-1292396"></a>

## UCollisionProfile::GetNumOfProfiles

Source/Runtime/Engine/Classes/Engine/CollisionProfile.h, строка 225 · function

```
int32 UCollisionProfile::GetNumOfProfiles() const
```

Возвращает результат Profiles.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–225

```
225 Возвращает Profiles.Num()
```

<a id="sym-1292397"></a>

## UCollisionProfile::GetProfileByIndex

Source/Runtime/Engine/Classes/Engine/CollisionProfile.h, строка 228 · prototype

```
const FCollisionResponseTemplate * UCollisionProfile::GetProfileByIndex(int32 Index) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319374)

Комментарий исходника

```
Accessor for UI customization *
```

<a id="sym-1292398"></a>

## UCollisionProfile::LoadProfileConfig

Source/Runtime/Engine/Classes/Engine/CollisionProfile.h, строка 237 · prototype

```
void UCollisionProfile::LoadProfileConfig(bool bForceInit=false)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319377)

Комментарий исходника

```
This function loads all config data to memory

1. First it fixes the meta data for each custom channel name since those meta data is used for #2
2. Second it sets up Correct ResponseToChannel for all profiles
3. It loads profile redirect data
```

<a id="sym-1292399"></a>

## UCollisionProfile::ReturnContainerIndexFromChannelName

Source/Runtime/Engine/Classes/Engine/CollisionProfile.h, строка 241 · prototype

```
int32 UCollisionProfile::ReturnContainerIndexFromChannelName(FName & InOutDisplayName) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319384)

Комментарий исходника

```
this is misnamed now since I changed to update name if the name changed *
```

<a id="sym-1292400"></a>

## UCollisionProfile::ReturnChannelNameFromContainerIndex

Source/Runtime/Engine/Classes/Engine/CollisionProfile.h, строка 242 · prototype

```
FName UCollisionProfile::ReturnChannelNameFromContainerIndex(int32 ContainerIndex) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319385)

<a id="sym-1292401"></a>

## UCollisionProfile::ConvertToCollisionChannel

Source/Runtime/Engine/Classes/Engine/CollisionProfile.h, строка 245 · prototype

```
ECollisionChannel UCollisionProfile::ConvertToCollisionChannel(bool TraceType,int32 Index) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319386)

Комментарий исходника

```
Convert ObjectType or TraceType to CollisionChannel
```

<a id="sym-1292402"></a>

## UCollisionProfile::ConvertToObjectType

Source/Runtime/Engine/Classes/Engine/CollisionProfile.h, строка 251 · prototype

```
EObjectTypeQuery UCollisionProfile::ConvertToObjectType(ECollisionChannel CollisionChannel) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319387)

Комментарий исходника

```
Convert collision channel to ObjectTypeQuery. Note: performs a search of object types.
@return ObjectTypeQuery_MAX if the conversion was not possible
```

<a id="sym-1292403"></a>

## UCollisionProfile::ConvertToTraceType

Source/Runtime/Engine/Classes/Engine/CollisionProfile.h, строка 257 · prototype

```
ETraceTypeQuery UCollisionProfile::ConvertToTraceType(ECollisionChannel CollisionChannel) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319388)

Комментарий исходника

```
Convert collision channel to TraceTypeQuery. Note: performs a search of object types.
@return TraceTypeQuery_MAX if the conversion was not possible
```

<a id="sym-1292404"></a>

## UCollisionProfile::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/CollisionProfile.h, строка 263 · prototype

```
void UCollisionProfile::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319389)

<a id="sym-1292405"></a>

## UCollisionProfile::FindProfileData

Source/Runtime/Engine/Classes/Engine/CollisionProfile.h, строка 291 · prototype

```
bool UCollisionProfile::FindProfileData(const TArray<FCollisionResponseTemplate> & ProfileList,FName ProfileName,struct FCollisionResponseTemplate & ProfileData) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319372)

Комментарий исходника

```
Get Profile Data from the list given *
```

<a id="sym-1292406"></a>

## UCollisionProfile::CheckRedirect

Source/Runtime/Engine/Classes/Engine/CollisionProfile.h, строка 298 · prototype

```
bool UCollisionProfile::CheckRedirect(FName ProfileName,FBodyInstance & BodyInstance,struct FCollisionResponseTemplate & Template) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319370)

Комментарий исходника

```
Check redirect and see if this needs to replace

returns true if it has been replaced
returns false if it hasn't
```

<a id="sym-1292407"></a>

## UCollisionProfile::FillProfileData

Source/Runtime/Engine/Classes/Engine/CollisionProfile.h, строка 303 · prototype

```
void UCollisionProfile::FillProfileData(TArray<FCollisionResponseTemplate> & ProfileList,const UEnum * CollisionChannelEnum,TArray<FCustomProfile> & EditProfileList)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319380)

Комментарий исходника

```
Fill up ResponseToChannels for ProfileList data from config
```

<a id="sym-1292408"></a>

## UCollisionProfile::LoadCustomResponses

Source/Runtime/Engine/Classes/Engine/CollisionProfile.h, строка 308 · prototype

```
int32 UCollisionProfile::LoadCustomResponses(FCollisionResponseTemplate & Template,const UEnum * CollisionChannelEnum,TArray<FResponseChannel> & CustomResponses) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319381)

Комментарий исходника

```
Load Custom Responses to the Template. Returns true if all are found and customized. False otherwise
```

<a id="sym-1292409"></a>

## UCollisionProfile::SaveCustomResponses

Source/Runtime/Engine/Classes/Engine/CollisionProfile.h, строка 312 · prototype

```
void UCollisionProfile::SaveCustomResponses(FCollisionResponseTemplate & Template) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319382)

Комментарий исходника

```
Saves Template.ResponseToChannel to CustomResponses
```

<a id="sym-1292410"></a>

## UCollisionProfile::AddChannelRedirect

Source/Runtime/Engine/Classes/Engine/CollisionProfile.h, строка 314 · prototype

```
void UCollisionProfile::AddChannelRedirect(FName OldName,FName NewName)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319375)

<a id="sym-1292411"></a>

## UCollisionProfile::AddProfileRedirect

Source/Runtime/Engine/Classes/Engine/CollisionProfile.h, строка 315 · prototype

```
void UCollisionProfile::AddProfileRedirect(FName OldName,FName NewName)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319376)

<a id="sym-1292412"></a>

## FCollisionProfilePrivateAccessor::AddProfileTemplate

Source/Runtime/Engine/Classes/Engine/CollisionProfile.h, строка 323 · prototype

```
bool FCollisionProfilePrivateAccessor::AddProfileTemplate(FCollisionResponseTemplate & NewProfileData)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319390)

<a id="sym-1292413"></a>

## FBlueprintComponentDelegateBinding::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/ComponentDelegateBinding.h, строка 15 · prototype

```
FBlueprintComponentDelegateBinding::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1292414"></a>

## FBlueprintComponentDelegateBinding::FBlueprintComponentDelegateBinding

Source/Runtime/Engine/Classes/Engine/ComponentDelegateBinding.h, строка 29 · function

```
FBlueprintComponentDelegateBinding::FBlueprintComponentDelegateBinding()
```

AST · строки 29–33

```
30 Инициализирует — : ComponentPropertyName(NAME_None) , DelegatePropertyName(NAME_None) , FunctionNameToBind(NAME_None)
33 Пустое тело функции.
```

<a id="sym-1292415"></a>

## UComponentDelegateBinding::BindDynamicDelegates

Source/Runtime/Engine/Classes/Engine/ComponentDelegateBinding.h, строка 47 · prototype

```
void UComponentDelegateBinding::BindDynamicDelegates(UObject * InInstance) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319723)

Комментарий исходника

```
~ Begin DynamicBlueprintBinding Interface
```

<a id="sym-1292416"></a>

## UComponentDelegateBinding::UnbindDynamicDelegates

Source/Runtime/Engine/Classes/Engine/ComponentDelegateBinding.h, строка 48 · prototype

```
void UComponentDelegateBinding::UnbindDynamicDelegates(UObject * InInstance) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319724)

<a id="sym-1292417"></a>

## UComponentDelegateBinding::UnbindDynamicDelegatesForProperty

Source/Runtime/Engine/Classes/Engine/ComponentDelegateBinding.h, строка 49 · prototype

```
void UComponentDelegateBinding::UnbindDynamicDelegatesForProperty(UObject * InInstance,const FObjectProperty * InObjectProperty) const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319725)

<a id="sym-1292418"></a>

## UCompositeCurveTable::GetPreloadDependencies

Source/Runtime/Engine/Classes/Engine/CompositeCurveTable.h, строка 18 · prototype

```
void UCompositeCurveTable::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323673)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1292419"></a>

## UCompositeCurveTable::Serialize

Source/Runtime/Engine/Classes/Engine/CompositeCurveTable.h, строка 19 · prototype

```
void UCompositeCurveTable::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323675)

<a id="sym-1292420"></a>

## UCompositeCurveTable::PostLoad

Source/Runtime/Engine/Classes/Engine/CompositeCurveTable.h, строка 20 · prototype

```
void UCompositeCurveTable::PostLoad()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323674)

<a id="sym-1292421"></a>

## UCompositeCurveTable::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/CompositeCurveTable.h, строка 24 · prototype

```
void UCompositeCurveTable::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323678)

<a id="sym-1292422"></a>

## UCompositeCurveTable::PostEditUndo

Source/Runtime/Engine/Classes/Engine/CompositeCurveTable.h, строка 26 · prototype

```
void UCompositeCurveTable::PostEditUndo()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323679)

<a id="sym-1292423"></a>

## UCompositeCurveTable::EmptyTable

Source/Runtime/Engine/Classes/Engine/CompositeCurveTable.h, строка 29 · prototype

```
void UCompositeCurveTable::EmptyTable()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323681)

<a id="sym-1292424"></a>

## UCompositeCurveTable::AppendParentTables

Source/Runtime/Engine/Classes/Engine/CompositeCurveTable.h, строка 33 · prototype

```
void UCompositeCurveTable::AppendParentTables(const TArray<UCurveTable * > & NewTables)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323682)

Комментарий исходника

```
Support for runtime modification of parent tables,
Be aware this can be slow and can cause hitches during gameplay
```

<a id="sym-1292425"></a>

## UCompositeCurveTable::FindLoops

Source/Runtime/Engine/Classes/Engine/CompositeCurveTable.h, строка 39 · prototype

```
const UCompositeCurveTable * UCompositeCurveTable::FindLoops(TArray<const UCompositeCurveTable * > AlreadySeenTables) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323683)

Комментарий исходника

```
Searches the parent tables to see if there are any loops.
Returns a pointer to the first table found that depends on itself if a loop exists. Returns nullptr if no loops are found.
```

<a id="sym-1292426"></a>

## UCompositeCurveTable::UpdateCachedRowMap

Source/Runtime/Engine/Classes/Engine/CompositeCurveTable.h, строка 41 · prototype

```
void UCompositeCurveTable::UpdateCachedRowMap(bool bWarnOnInvalidChildren=true)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323676)

<a id="sym-1292427"></a>

## UCompositeCurveTable::OnParentTablesUpdated

Source/Runtime/Engine/Classes/Engine/CompositeCurveTable.h, строка 43 · prototype

```
void UCompositeCurveTable::OnParentTablesUpdated(EPropertyChangeType::Type ChangeType=EPropertyChangeType::Unspecified)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323680)

<a id="sym-1292428"></a>

## UCompositeDataTable::GetPreloadDependencies

Source/Runtime/Engine/Classes/Engine/CompositeDataTable.h, строка 35 · prototype

```
void UCompositeDataTable::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323685)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1292429"></a>

## UCompositeDataTable::Serialize

Source/Runtime/Engine/Classes/Engine/CompositeDataTable.h, строка 36 · prototype

```
void UCompositeDataTable::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323695)

<a id="sym-1292430"></a>

## UCompositeDataTable::PostLoad

Source/Runtime/Engine/Classes/Engine/CompositeDataTable.h, строка 37 · prototype

```
void UCompositeDataTable::PostLoad()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323686)

<a id="sym-1292431"></a>

## UCompositeDataTable::GetRowState

Source/Runtime/Engine/Classes/Engine/CompositeDataTable.h, строка 39 · prototype

```
ERowState UCompositeDataTable::GetRowState(FName RowName) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323687)

<a id="sym-1292432"></a>

## UCompositeDataTable::EmptyTable

Source/Runtime/Engine/Classes/Engine/CompositeDataTable.h, строка 44 · prototype

```
void UCompositeDataTable::EmptyTable()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323690)

Комментарий исходника

```
Table management overrides. Composite data tables don't currently add or remove rows.
```

<a id="sym-1292433"></a>

## UCompositeDataTable::RemoveRow

Source/Runtime/Engine/Classes/Engine/CompositeDataTable.h, строка 45 · prototype

```
void UCompositeDataTable::RemoveRow(FName RowName)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323692)

<a id="sym-1292434"></a>

## UCompositeDataTable::AddRow

Source/Runtime/Engine/Classes/Engine/CompositeDataTable.h, строка 46 · prototype

```
void UCompositeDataTable::AddRow(FName RowName,const FTableRowBase & RowData)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323693)

<a id="sym-1292435"></a>

## UCompositeDataTable::AddRow

Source/Runtime/Engine/Classes/Engine/CompositeDataTable.h, строка 47 · prototype

```
void UCompositeDataTable::AddRow(FName RowName,const uint8 * RowData,const UScriptStruct * RowType)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323694)

<a id="sym-1292436"></a>

## UCompositeDataTable::CleanBeforeStructChange

Source/Runtime/Engine/Classes/Engine/CompositeDataTable.h, строка 50 · prototype

```
void UCompositeDataTable::CleanBeforeStructChange()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323696)

<a id="sym-1292437"></a>

## UCompositeDataTable::RestoreAfterStructChange

Source/Runtime/Engine/Classes/Engine/CompositeDataTable.h, строка 51 · prototype

```
void UCompositeDataTable::RestoreAfterStructChange()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323697)

<a id="sym-1292438"></a>

## UCompositeDataTable::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/CompositeDataTable.h, строка 53 · prototype

```
void UCompositeDataTable::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323698)

<a id="sym-1292439"></a>

## UCompositeDataTable::PostEditUndo

Source/Runtime/Engine/Classes/Engine/CompositeDataTable.h, строка 54 · prototype

```
void UCompositeDataTable::PostEditUndo()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323699)

<a id="sym-1292440"></a>

## UCompositeDataTable::AppendParentTables

Source/Runtime/Engine/Classes/Engine/CompositeDataTable.h, строка 59 · prototype

```
void UCompositeDataTable::AppendParentTables(const TArray<UDataTable * > & NewTables)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323700)

Комментарий исходника

```
Support for runtime modification of parent tables
Be aware this can be slow and can cause hitches during gameplay
```

<a id="sym-1292441"></a>

## UCompositeDataTable::RemoveParentTables

Source/Runtime/Engine/Classes/Engine/CompositeDataTable.h, строка 60 · prototype

```
void UCompositeDataTable::RemoveParentTables(const TArray<UDataTable * > & TablesToRemove)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323701)

<a id="sym-1292442"></a>

## UCompositeDataTable::AddParentTable

Source/Runtime/Engine/Classes/Engine/CompositeDataTable.h, строка 61 · prototype

```
void UCompositeDataTable::AddParentTable(const TObjectPtr<UDataTable> & TableToAdd)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323702)

<a id="sym-1292443"></a>

## UCompositeDataTable::RemoveParentTable

Source/Runtime/Engine/Classes/Engine/CompositeDataTable.h, строка 62 · prototype

```
void UCompositeDataTable::RemoveParentTable(const TObjectPtr<UDataTable> & TableToRemove)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323703)

<a id="sym-1292444"></a>

## UCompositeDataTable::GetParentTables

Source/Runtime/Engine/Classes/Engine/CompositeDataTable.h, строка 64 · prototype

```
const TArray<UDataTable * > & UCompositeDataTable::GetParentTables() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323704)

<a id="sym-1292445"></a>

## UCompositeDataTable::FindLoops

Source/Runtime/Engine/Classes/Engine/CompositeDataTable.h, строка 70 · prototype

```
const UCompositeDataTable * UCompositeDataTable::FindLoops(TArray<const UCompositeDataTable * > AlreadySeenTables) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323689)

Комментарий исходника

```
Searches the parent tables to see if there are any loops.
Returns a pointer to the first table found that depends on itself if a loop exists. Returns nullptr if no loops are found.
```

<a id="sym-1292446"></a>

## UCompositeDataTable::EmptyCompositeTable

Source/Runtime/Engine/Classes/Engine/CompositeDataTable.h, строка 74 · prototype

```
void UCompositeDataTable::EmptyCompositeTable(bool bClearParentTables)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323691)

Комментарий исходника

```
Empties the table
if bClearParentTables is false then the row map will be cleared but the parent table array won't be changed
```

<a id="sym-1292447"></a>

## UCompositeDataTable::UpdateCachedRowMap

Source/Runtime/Engine/Classes/Engine/CompositeDataTable.h, строка 76 · prototype

```
void UCompositeDataTable::UpdateCachedRowMap(bool bWarnOnInvalidChildren=true)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323688)

<a id="sym-1292448"></a>

## UCompositeDataTable::OnParentTablesUpdated

Source/Runtime/Engine/Classes/Engine/CompositeDataTable.h, строка 78 · prototype

```
void UCompositeDataTable::OnParentTablesUpdated(EPropertyChangeType::Type ChangeType=EPropertyChangeType::Unspecified)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323705)

<a id="sym-1292449"></a>

## FAutoCompleteNode::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/Console.h, строка 27 · prototype

```
FAutoCompleteNode::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1292450"></a>

## FAutoCompleteNode::FAutoCompleteNode

Source/Runtime/Engine/Classes/Engine/Console.h, строка 40 · function

```
FAutoCompleteNode::FAutoCompleteNode()
```

Выполняет присваивание IndexChar из INDEX_NONE. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–43

```
42 Записывает в IndexChar значение INDEX_NONE
```

<a id="sym-1292451"></a>

## FAutoCompleteNode::FAutoCompleteNode

Source/Runtime/Engine/Classes/Engine/Console.h, строка 45 · function

```
FAutoCompleteNode::FAutoCompleteNode(int32 NewChar)
```

Выполняет присваивание IndexChar из NewChar. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 45–48

```
47 Записывает в IndexChar значение NewChar
```

<a id="sym-1292452"></a>

## FAutoCompleteNode::~FAutoCompleteNode

Source/Runtime/Engine/Classes/Engine/Console.h, строка 50 · function

```
FAutoCompleteNode::~FAutoCompleteNode()
```

AST · строки 50–58

```
52 Цикл — for (int32 Idx = 0; Idx < ChildNodes.Num(); Idx++)
54   Объявляет — FAutoCompleteNode *Node = ChildNodes[Idx];
55   Операция — delete Node
57 Вызывает ChildNodes.Empty()
```

<a id="sym-1292453"></a>

## UConsole::~UConsole

Source/Runtime/Engine/Classes/Engine/Console.h, строка 159 · prototype

```
UConsole::~UConsole()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359530)

<a id="sym-1292454"></a>

## UConsole::PostInitProperties

Source/Runtime/Engine/Classes/Engine/Console.h, строка 162 · prototype

```
void UConsole::PostInitProperties()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359531)

Комментарий исходника

```
UObject Interface
```

<a id="sym-1292455"></a>

## UConsole::SetInputText

Source/Runtime/Engine/Classes/Engine/Console.h, строка 165 · prototype

```
void UConsole::SetInputText(const FString & Text)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359544)

Комментарий исходника

```
Set the input to text
```

<a id="sym-1292456"></a>

## UConsole::SetCursorPos

Source/Runtime/Engine/Classes/Engine/Console.h, строка 168 · prototype

```
void UConsole::SetCursorPos(int32 Position)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359545)

Комментарий исходника

```
Set cursor position for typing text
```

<a id="sym-1292457"></a>

## UConsole::ConsoleCommand

Source/Runtime/Engine/Classes/Engine/Console.h, строка 174 · prototype

```
void UConsole::ConsoleCommand(const FString & Command)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359546)

Комментарий исходника

```
Executes a console command.
@param Command The command to execute.
```

<a id="sym-1292458"></a>

## UConsole::ClearOutput

Source/Runtime/Engine/Classes/Engine/Console.h, строка 179 · prototype

```
void UConsole::ClearOutput()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359547)

Комментарий исходника

```
Clears the console output buffer.
```

<a id="sym-1292459"></a>

## UConsole::OutputText

Source/Runtime/Engine/Classes/Engine/Console.h, строка 187 · prototype

```
void UConsole::OutputText(const FString & Text)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359549)

Комментарий исходника

```
Prints a (potentially multi-line) FString of text to the console.
The text is split into separate lines and passed to OutputTextLine.

@param Text Text to display on the console.
```

<a id="sym-1292460"></a>

## UConsole::StartTyping

Source/Runtime/Engine/Classes/Engine/Console.h, строка 194 · prototype

```
void UConsole::StartTyping(const FString & Text)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359550)

Комментарий исходника

```
Opens the typing bar with text already entered.

@param Text The text to enter in the typing bar.
```

<a id="sym-1292461"></a>

## UConsole::FlushPlayerInput

Source/Runtime/Engine/Classes/Engine/Console.h, строка 199 · prototype

```
void UConsole::FlushPlayerInput()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359551)

Комментарий исходника

```
Clears out all pressed keys from the player's input object.
```

<a id="sym-1292462"></a>

## UConsole::ProcessControlKey

Source/Runtime/Engine/Classes/Engine/Console.h, строка 202 · prototype

```
bool UConsole::ProcessControlKey(FKey Key,EInputEvent Event)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359552)

Комментарий исходника

```
looks for Control key presses and the copy/paste combination that apply to both the console bar and the full open console
```

<a id="sym-1292463"></a>

## UConsole::ProcessShiftKey

Source/Runtime/Engine/Classes/Engine/Console.h, строка 205 · prototype

```
bool UConsole::ProcessShiftKey(FKey Key,EInputEvent Event)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359553)

Комментарий исходника

```
looks for Shift key presses
```

<a id="sym-1292464"></a>

## UConsole::AppendInputText

Source/Runtime/Engine/Classes/Engine/Console.h, строка 208 · prototype

```
void UConsole::AppendInputText(const FString & Text)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359554)

Комментарий исходника

```
appends the specified text to the string of typed text
```

<a id="sym-1292465"></a>

## UConsole::BuildRuntimeAutoCompleteList

Source/Runtime/Engine/Classes/Engine/Console.h, строка 211 · prototype

```
void UConsole::BuildRuntimeAutoCompleteList(bool bForce=false)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359533)

Комментарий исходника

```
Build the list of auto complete console commands
```

<a id="sym-1292466"></a>

## UConsole::AugmentRuntimeAutoCompleteList

Source/Runtime/Engine/Classes/Engine/Console.h, строка 214 · prototype

```
void UConsole::AugmentRuntimeAutoCompleteList(TArray<FAutoCompleteCommand> & List)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359539)

Комментарий исходника

```
Virtual function to allow subclasses of UConsole to add additional commands
```

<a id="sym-1292467"></a>

## UConsole::UpdateCompleteIndices

Source/Runtime/Engine/Classes/Engine/Console.h, строка 217 · prototype

```
void UConsole::UpdateCompleteIndices(bool bIsSearchNarrowing=false)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359541)

Комментарий исходника

```
Update the auto complete indices from the typed string, optionally using a hint about whether our search term has just gotten more specific (i.e. narrowing down the search)
```

<a id="sym-1292468"></a>

## UConsole::InputChar_Typing

Source/Runtime/Engine/Classes/Engine/Console.h, строка 228 · prototype

```
bool UConsole::InputChar_Typing(FInputDeviceId DeviceId,const FString & Unicode)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359555)

Комментарий исходника

```
Process a character input event (typing) routed through unrealscript from another object. This method is assigned as the value for the
OnReceivedNativeInputKey delegate so that native input events are routed to this unrealscript function.

@param	DeviceId		the input device that generated this character input event
@param	Unicode			the character that was typed

@return	True to consume the character, false to pass it on.
```

<a id="sym-1292469"></a>

## UConsole::PostRender_Console_Typing

Source/Runtime/Engine/Classes/Engine/Console.h, строка 233 · prototype

```
void UConsole::PostRender_Console_Typing(class UCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359563)

Комментарий исходника

```
perform rendering of the console on the canvas
```

<a id="sym-1292470"></a>

## UConsole::BeginState_Typing

Source/Runtime/Engine/Classes/Engine/Console.h, строка 236 · prototype

```
void UConsole::BeginState_Typing(FName PreviousStateName)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359564)

Комментарий исходника

```
Perform actions on transition to Typing state
```

<a id="sym-1292471"></a>

## UConsole::EndState_Typing

Source/Runtime/Engine/Classes/Engine/Console.h, строка 239 · prototype

```
void UConsole::EndState_Typing(FName NextStateName)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359565)

Комментарий исходника

```
Perform actions on transition from Typing state
```

<a id="sym-1292472"></a>

## UConsole::InputChar_Open

Source/Runtime/Engine/Classes/Engine/Console.h, строка 244 · prototype

```
bool UConsole::InputChar_Open(FInputDeviceId DeviceId,const FString & Unicode)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359566)

Комментарий исходника

```
This state is used when the console is open.
```

<a id="sym-1292473"></a>

## UConsole::InputKey_Open

Source/Runtime/Engine/Classes/Engine/Console.h, строка 257 · prototype

```
bool UConsole::InputKey_Open(FInputDeviceId DeviceId,FKey Key,EInputEvent Event,float AmountDepressed=1.f,bool bGamepad=false)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359567)

Комментарий исходника

```
Process an input key event routed through unrealscript from another object. This method is assigned as the value for the
OnReceivedNativeInputKey delegate so that native input events are routed to this unrealscript function.

@param	ControllerId	the controller that generated this input key event
@param	Key				the name of the key which an event occured for (KEY_Up, KEY_Down, etc.)
@param	EventType		the type of event which occured (pressed, released, etc.)
@param	AmountDepressed	for analog keys, the depression percent.

@return	true to consume the key event, false to pass it on.
```

<a id="sym-1292474"></a>

## UConsole::PostRender_Console_Open

Source/Runtime/Engine/Classes/Engine/Console.h, строка 262 · prototype

```
void UConsole::PostRender_Console_Open(class UCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359568)

Комментарий исходника

```
perform rendering of the console on the canvas
```

<a id="sym-1292475"></a>

## UConsole::BeginState_Open

Source/Runtime/Engine/Classes/Engine/Console.h, строка 265 · prototype

```
void UConsole::BeginState_Open(FName PreviousStateName)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359573)

Комментарий исходника

```
Perform actions on transition to the Open state
```

<a id="sym-1292476"></a>

## UConsole::EndState_Open

Source/Runtime/Engine/Classes/Engine/Console.h, строка 268 · prototype

```
void UConsole::EndState_Open(FName NextStateName)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359574)

Комментарий исходника

```
Perform actions on transition from Open state
```

<a id="sym-1292477"></a>

## UConsole::InputChar

Source/Runtime/Engine/Classes/Engine/Console.h, строка 270 · prototype

```
bool UConsole::InputChar(FInputDeviceId DeviceId,const FString & Unicode)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359575)

<a id="sym-1292478"></a>

## UConsole::InputKey

Source/Runtime/Engine/Classes/Engine/Console.h, строка 272 · prototype

```
bool UConsole::InputKey(FInputDeviceId DeviceId,FKey Key,EInputEvent Event,float AmountDepressed=1.f,bool bGamepad=false)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359576)

<a id="sym-1292479"></a>

## UConsole::InputAxis

Source/Runtime/Engine/Classes/Engine/Console.h, строка 274 · function

```
bool UConsole::InputAxis(FInputDeviceId DevideId,FKey Key,float Delta,float DeltaTime,int32 NumSamples=1,bool bGamepad=false)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 274–274

```
274 Возвращает false
```

<a id="sym-1292480"></a>

## UConsole::InputTouch

Source/Runtime/Engine/Classes/Engine/Console.h, строка 277 · function

```
bool UConsole::InputTouch(const FInputDeviceId DevideId,const uint32 Handle,const ETouchType::Type Type,const FVector2D & TouchLocation,const float Force,const FDateTime DeviceTimestamp,const uint32 TouchpadIndex)
```

AST · строки 277–280

```
279 Возвращает InputTouch(FTouchId(DevideId, static_cast<ETouchIndex::Type>(Handle)), Type, TouchLocation, Force, DeviceTimestamp.GetTicks())
```

<a id="sym-1292481"></a>

## UConsole::InputTouch

Source/Runtime/Engine/Classes/Engine/Console.h, строка 293 · function

```
bool UConsole::InputTouch(const FTouchId TouchId,const ETouchType::Type Type,const FVector2D & TouchLocation,const float Force,const uint64 Timestamp)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 293–296

```
295 Возвращает false
```

<a id="sym-1292482"></a>

## UConsole::MouseMove

Source/Runtime/Engine/Classes/Engine/Console.h, строка 298 · prototype

```
void UConsole::MouseMove(FViewport * Viewport,int32 X,int32 Y)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359577)

<a id="sym-1292483"></a>

## UConsole::CapturedMouseMove

Source/Runtime/Engine/Classes/Engine/Console.h, строка 299 · prototype

```
void UConsole::CapturedMouseMove(FViewport * InViewport,int32 X,int32 Y)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359578)

<a id="sym-1292484"></a>

## UConsole::PostRender_Console

Source/Runtime/Engine/Classes/Engine/Console.h, строка 302 · prototype

```
void UConsole::PostRender_Console(class UCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359579)

Комментарий исходника

```
render to the canvas based on the console state
```

<a id="sym-1292485"></a>

## UConsole::FakeGotoState

Source/Runtime/Engine/Classes/Engine/Console.h, строка 305 · prototype

```
void UConsole::FakeGotoState(FName NextStateName)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359583)

Комментарий исходника

```
controls state transitions for the console
```

<a id="sym-1292486"></a>

## UConsole::ConsoleActive

Source/Runtime/Engine/Classes/Engine/Console.h, строка 307 · prototype

```
bool UConsole::ConsoleActive() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359582)

<a id="sym-1292487"></a>

## UConsole::InvalidateAutocomplete

Source/Runtime/Engine/Classes/Engine/Console.h, строка 309 · prototype

```
void UConsole::InvalidateAutocomplete()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359532)

<a id="sym-1292488"></a>

## UConsole::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/Console.h, строка 312 · prototype

```
UConsole::DECLARE_MULTICAST_DELEGATE_OneParam(FRegisterConsoleAutoCompleteEntries,TArray<FAutoCompleteCommand> &)
```

Явное объявление · строки 312–312

```
Объявляет многоадресный делегат. Аргументы объявления — (FRegisterConsoleAutoCompleteEntries,TArray<FAutoCompleteCommand> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1292489"></a>

## UConsole::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/Console.h, строка 316 · prototype

```
UConsole::DECLARE_MULTICAST_DELEGATE_OneParam(FOnConsoleActivationStateChanged,bool)
```

Явное объявление · строки 316–316

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConsoleActivationStateChanged,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1292490"></a>

## UConsole::InputKey_InputLine

Source/Runtime/Engine/Classes/Engine/Console.h, строка 321 · prototype

```
bool UConsole::InputKey_InputLine(FInputDeviceId DeviceId,FKey Key,EInputEvent Event,float AmountDepressed=1.f,bool bGamepad=false)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359556)

<a id="sym-1292491"></a>

## UConsole::Serialize

Source/Runtime/Engine/Classes/Engine/Console.h, строка 324 · prototype

```
void UConsole::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359584)

Комментарий исходника

```
interface FOutputDevice
```

<a id="sym-1292492"></a>

## UConsole::OutputTextLine

Source/Runtime/Engine/Classes/Engine/Console.h, строка 332 · prototype

```
void UConsole::OutputTextLine(const FString & Text)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359548)

Комментарий исходника

```
Prints a single line of text to the console.
@param Text - A line of text to display on the console.
```

<a id="sym-1292493"></a>

## UConsole::PostRender_InputLine

Source/Runtime/Engine/Classes/Engine/Console.h, строка 334 · prototype

```
void UConsole::PostRender_InputLine(class UCanvas * Canvas,FIntPoint UserInputLinePos)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359580)

<a id="sym-1292494"></a>

## UConsole::SetAutoCompleteFromHistory

Source/Runtime/Engine/Classes/Engine/Console.h, строка 336 · prototype

```
void UConsole::SetAutoCompleteFromHistory()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359543)

<a id="sym-1292495"></a>

## UConsole::SetInputLineFromAutoComplete

Source/Runtime/Engine/Classes/Engine/Console.h, строка 338 · prototype

```
void UConsole::SetInputLineFromAutoComplete()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359560)

<a id="sym-1292496"></a>

## UConsole::UpdatePrecompletedInputLine

Source/Runtime/Engine/Classes/Engine/Console.h, строка 340 · prototype

```
void UConsole::UpdatePrecompletedInputLine()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359561)

<a id="sym-1292497"></a>

## UConsole::NormalizeHistoryBuffer

Source/Runtime/Engine/Classes/Engine/Console.h, строка 342 · prototype

```
void UConsole::NormalizeHistoryBuffer()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359562)

<a id="sym-1292498"></a>

## UConsole::DrawLine

Source/Runtime/Engine/Classes/Engine/Console.h, строка 345 · prototype

```
void UConsole::DrawLine(UCanvas * Canvas,UFont * Font,FCanvasTileItem & TileBlack,FCanvasTileItem & TileWhite,FCanvasTextItem ConsoleText,const FString & Line,float PenX,float PenY,float PosLeft,TArray<FString> & SelectedLines)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359569)

Комментарий исходника

```
Scrollback region selection utilities
```

<a id="sym-1292499"></a>

## UConsole::GetPosInTextLine

Source/Runtime/Engine/Classes/Engine/Console.h, строка 349 · prototype

```
void UConsole::GetPosInTextLine(UCanvas * Canvas,UFont * Font,const FString & Line,float MousePosX,float & PosInLine,int32 & PosInString)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359571)

<a id="sym-1292500"></a>

## UConsole::GetPosTextLineEnd

Source/Runtime/Engine/Classes/Engine/Console.h, строка 350 · prototype

```
float UConsole::GetPosTextLineEnd(UCanvas * Canvas,UFont * Font,const FString & Line)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359572)

<a id="sym-1292501"></a>

## FContentEncryptionConfig::AddPackage

Source/Runtime/Engine/Classes/Engine/ContentEncryptionConfig.h, строка 42 · function

```
void FContentEncryptionConfig::AddPackage(FName InGroupName,FName InPackageName)
```

AST · строки 42–45

```
44 Вызывает PackageGroups.FindOrAdd(InGroupName).PackageNames.Add(InPackageName)
```

<a id="sym-1292502"></a>

## FContentEncryptionConfig::AddNonAssetFile

Source/Runtime/Engine/Classes/Engine/ContentEncryptionConfig.h, строка 47 · function

```
void FContentEncryptionConfig::AddNonAssetFile(FName InGroupName,const FString & InFilename)
```

AST · строки 47–50

```
49 Вызывает PackageGroups.FindOrAdd(InGroupName).NonAssetFiles.Add(InFilename)
```

<a id="sym-1292503"></a>

## FContentEncryptionConfig::AddMountPoint

Source/Runtime/Engine/Classes/Engine/ContentEncryptionConfig.h, строка 52 · function

```
void FContentEncryptionConfig::AddMountPoint(FName InGroupName,FName InMountPoint)
```

AST · строки 52–55

```
54 Вызывает PackageGroups.FindOrAdd(InGroupName).MountPoints.Add(InMountPoint)
```

<a id="sym-1292504"></a>

## FContentEncryptionConfig::SetGroupType

Source/Runtime/Engine/Classes/Engine/ContentEncryptionConfig.h, строка 57 · function

```
void FContentEncryptionConfig::SetGroupType(FName InGroupName,EGroupType InGroupType)
```

AST · строки 57–60

```
59 Записывает в PackageGroups.FindOrAdd(InGroupName).GroupType значение InGroupType
```

<a id="sym-1292505"></a>

## FContentEncryptionConfig::SetAllowedReferences

Source/Runtime/Engine/Classes/Engine/ContentEncryptionConfig.h, строка 62 · function

```
void FContentEncryptionConfig::SetAllowedReferences(FName InGroupName,EAllowedReferences InAllowedReferences)
```

AST · строки 62–65

```
64 Записывает в PackageGroups.FindOrAdd(InGroupName).AllowedReferences значение InAllowedReferences
```

<a id="sym-1292506"></a>

## FContentEncryptionConfig::SetDesiredChunkId

Source/Runtime/Engine/Classes/Engine/ContentEncryptionConfig.h, строка 67 · function

```
void FContentEncryptionConfig::SetDesiredChunkId(FName InGroupName,int32 InChunkId)
```

AST · строки 67–70

```
69 Записывает в PackageGroups.FindOrAdd(InGroupName).DesiredChunkId значение InChunkId
```

<a id="sym-1292507"></a>

## FContentEncryptionConfig::AddReleasedKey

Source/Runtime/Engine/Classes/Engine/ContentEncryptionConfig.h, строка 72 · function

```
void FContentEncryptionConfig::AddReleasedKey(FGuid InKey)
```

Передаёт управление ReleasedKeys.Add с аргументами InKey. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает ReleasedKeys.Add(InKey)
```

<a id="sym-1292508"></a>

## FContentEncryptionConfig::GetPackageGroupMap

Source/Runtime/Engine/Classes/Engine/ContentEncryptionConfig.h, строка 77 · function

```
const TGroupMap & FContentEncryptionConfig::GetPackageGroupMap() const
```

Границы Ctags · строки 77–80

```
79 Возвращает PackageGroups
```

<a id="sym-1292509"></a>

## FContentEncryptionConfig::GetReleasedKeys

Source/Runtime/Engine/Classes/Engine/ContentEncryptionConfig.h, строка 83 · function

```
const TSet<FGuid> & FContentEncryptionConfig::GetReleasedKeys() const
```

Границы Ctags · строки 83–86

```
85 Возвращает ReleasedKeys
```

<a id="sym-1292510"></a>

## FContentEncryptionConfig::DissolveGroups

Source/Runtime/Engine/Classes/Engine/ContentEncryptionConfig.h, строка 88 · function

```
void FContentEncryptionConfig::DissolveGroups(const TSet<FName> & InGroupsToDissolve)
```

AST · строки 88–98

```
90 Перебор — for (FName GroupName : InGroupsToDissolve)
92   Если (PackageGroups.Contains(GroupName))
94     Вызывает PackageGroups.FindOrAdd(NAME_None).PackageNames.Append(PackageGroups.Find(GroupName)->PackageNames)
95     Вызывает PackageGroups.Remove(GroupName)
```

<a id="sym-1292511"></a>

## FQueuedControlMessage::FQueuedControlMessage

Source/Runtime/Engine/Classes/Engine/ControlChannel.h, строка 32 · function

```
FQueuedControlMessage::FQueuedControlMessage()
```

AST · строки 32–36

```
33 Инициализирует — : Data() , CountBits(0)
35 Пустое тело функции.
```

<a id="sym-1292512"></a>

## UControlChannel::CheckEndianess

Source/Runtime/Engine/Classes/Engine/ControlChannel.h, строка 75 · prototype

```
bool UControlChannel::CheckEndianess(FInBunch & Bunch)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324492)

Комментарий исходника

```
Inspects the packet for endianess information. Validates this information
against what the client sent. If anything seems wrong, the connection is
closed

@param Bunch the packet to inspect

@return true if the packet is good, false otherwise (closes socket)
```

<a id="sym-1292513"></a>

## UControlChannel::QueueMessage

Source/Runtime/Engine/Classes/Engine/ControlChannel.h, строка 78 · prototype

```
void UControlChannel::QueueMessage(const FOutBunch * Bunch)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324495)

Комментарий исходника

```
adds the given bunch to the QueuedMessages list. Closes the connection if MAX_QUEUED_CONTROL_MESSAGES is exceeded
```

<a id="sym-1292514"></a>

## UControlChannel::UControlChannel

Source/Runtime/Engine/Classes/Engine/ControlChannel.h, строка 83 · function

```
UControlChannel::UControlChannel(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

AST · строки 83–87

```
84 Инициализирует — : UChannel(ObjectInitializer)
86 Записывает в ChName значение NAME_Control
```

<a id="sym-1292515"></a>

## UControlChannel::Init

Source/Runtime/Engine/Classes/Engine/ControlChannel.h, строка 89 · prototype

```
void UControlChannel::Init(UNetConnection * InConnection,int32 InChIndex,EChannelCreateFlags CreateFlags)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324491)

<a id="sym-1292516"></a>

## UControlChannel::SendBunch

Source/Runtime/Engine/Classes/Engine/ControlChannel.h, строка 92 · prototype

```
FPacketIdRange UControlChannel::SendBunch(FOutBunch * Bunch,bool Merge)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324496)

Комментарий исходника

```
~ Begin UChannel Interface.
```

<a id="sym-1292517"></a>

## UControlChannel::Tick

Source/Runtime/Engine/Classes/Engine/ControlChannel.h, строка 94 · prototype

```
void UControlChannel::Tick()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324497)

<a id="sym-1292518"></a>

## UControlChannel::CanStopTicking

Source/Runtime/Engine/Classes/Engine/ControlChannel.h, строка 97 · function

```
bool UControlChannel::CanStopTicking() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 97–97

```
97 Возвращает false
```

<a id="sym-1292519"></a>

## UControlChannel::ReceivedBunch

Source/Runtime/Engine/Classes/Engine/ControlChannel.h, строка 102 · prototype

```
void UControlChannel::ReceivedBunch(FInBunch & Bunch)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324493)

Комментарий исходника

```
Handle an incoming bunch.
```

<a id="sym-1292520"></a>

## UControlChannel::Describe

Source/Runtime/Engine/Classes/Engine/ControlChannel.h, строка 105 · prototype

```
FString UControlChannel::Describe()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324498)

Комментарий исходника

```
Describe the text channel.
```

<a id="sym-1292521"></a>

## UControlChannel::SendDestructionInfo

Source/Runtime/Engine/Classes/Engine/ControlChannel.h, строка 108 · prototype

```
int64 UControlChannel::SendDestructionInfo(FActorDestructionInfo * DestructionInfo)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324499)

Комментарий исходника

```
Sends a message to destroy a specific actor without creating an actor channel.
```

<a id="sym-1292522"></a>

## UControlChannel::ReceiveDestructionInfo

Source/Runtime/Engine/Classes/Engine/ControlChannel.h, строка 111 · prototype

```
void UControlChannel::ReceiveDestructionInfo(FInBunch & Bunch)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324500)

Комментарий исходника

```
Handle receiving a destruction message for an actor outside of an actor channel.
```

<a id="sym-1292523"></a>

## UStreamingSettings::UStreamingSettings

Source/Runtime/Engine/Classes/Engine/CoreSettings.h, строка 23 · prototype

```
UStreamingSettings::UStreamingSettings()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323880)

<a id="sym-1292524"></a>

## UStreamingSettings::PostInitProperties

Source/Runtime/Engine/Classes/Engine/CoreSettings.h, строка 119 · prototype

```
void UStreamingSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323881)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1292525"></a>

## UGarbageCollectionSettings::UGarbageCollectionSettings

Source/Runtime/Engine/Classes/Engine/CoreSettings.h, строка 179 · prototype

```
UGarbageCollectionSettings::UGarbageCollectionSettings()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323882)

<a id="sym-1292526"></a>

## UGarbageCollectionSettings::PostInitProperties

Source/Runtime/Engine/Classes/Engine/CoreSettings.h, строка 259 · prototype

```
void UGarbageCollectionSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323883)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1292527"></a>

## UGarbageCollectionSettings::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/CoreSettings.h, строка 262 · prototype

```
void UGarbageCollectionSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323884)

<a id="sym-1292528"></a>

## FCullDistanceSizePair::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/CullDistanceVolume.h, строка 18 · prototype

```
FCullDistanceSizePair::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1292529"></a>

## FCullDistanceSizePair::FCullDistanceSizePair

Source/Runtime/Engine/Classes/Engine/CullDistanceVolume.h, строка 29 · function

```
FCullDistanceSizePair::FCullDistanceSizePair()
```

AST · строки 29–32

```
30 Инициализирует — : Size(0) , CullDistance(0)
32 Пустое тело функции.
```

<a id="sym-1292530"></a>

## FCullDistanceSizePair::FCullDistanceSizePair

Source/Runtime/Engine/Classes/Engine/CullDistanceVolume.h, строка 34 · function

```
FCullDistanceSizePair::FCullDistanceSizePair(float InSize,float InCullDistance)
```

AST · строки 34–37

```
35 Инициализирует — : Size(InSize) , CullDistance(InCullDistance)
37 Пустое тело функции.
```

<a id="sym-1292531"></a>

## ACullDistanceVolume::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/CullDistanceVolume.h, строка 65 · prototype

```
void ACullDistanceVolume::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323904)

<a id="sym-1292532"></a>

## ACullDistanceVolume::PostEditMove

Source/Runtime/Engine/Classes/Engine/CullDistanceVolume.h, строка 66 · prototype

```
void ACullDistanceVolume::PostEditMove(bool bFinished)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323905)

<a id="sym-1292533"></a>

## ACullDistanceVolume::Destroyed

Source/Runtime/Engine/Classes/Engine/CullDistanceVolume.h, строка 67 · prototype

```
void ACullDistanceVolume::Destroyed()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323903)

<a id="sym-1292534"></a>

## ACullDistanceVolume::CanBeAffectedByVolumes

Source/Runtime/Engine/Classes/Engine/CullDistanceVolume.h, строка 76 · prototype

```
bool ACullDistanceVolume::CanBeAffectedByVolumes(UPrimitiveComponent * PrimitiveComponent)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323906)

Комментарий исходника

```
Returns whether the passed in primitive can be affected by cull distance volumes.

@param	PrimitiveComponent	Component to test
@return	true if tested component can be affected, false otherwise
```

<a id="sym-1292535"></a>

## ACullDistanceVolume::GetPrimitiveMaxDrawDistances

Source/Runtime/Engine/Classes/Engine/CullDistanceVolume.h, строка 82 · prototype

```
void ACullDistanceVolume::GetPrimitiveMaxDrawDistances(TMap<UPrimitiveComponent *,float> & OutCullDistances)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323907)

Комментарий исходника

```
Get the set of primitives and new max draw distances defined by this volume. 
Presumes only primitives that can be affected by volumes are being passed in.
```

<a id="sym-1292536"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCurveTable,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1292537"></a>

## UCurveTable::DECLARE_TS_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 46 · prototype

```
UCurveTable::DECLARE_TS_MULTICAST_DELEGATE(FOnCurveTableChanged)
```

[Одноимённые определения макроса](macros.md#macro-374)

<a id="sym-1292538"></a>

## UCurveTable::GetRowMap

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 48 · function

```
const TMap<FName,FRealCurve * > & UCurveTable::GetRowMap() const
```

Границы Ctags · строки 48–48

```
48 Возвращает RowMap
```

<a id="sym-1292539"></a>

## UCurveTable::GetRowMap

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 49 · function

```
const TMap<FName,FRealCurve * > & UCurveTable::GetRowMap()
```

Границы Ctags · строки 49–49

```
49 Возвращает RowMap
```

<a id="sym-1292540"></a>

## UCurveTable::GetRichCurveRowMap

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 51 · function

```
const TMap<FName,FRichCurve * > & UCurveTable::GetRichCurveRowMap() const
```

Границы Ctags · строки 51–51

```
51 Вызывает check(CurveTableMode != ECurveTableMode::SimpleCurves)
51 Возвращает *reinterpret_cast<const TMap<FName, FRichCurve*>*>(&RowMap)
```

<a id="sym-1292541"></a>

## UCurveTable::GetRichCurveRowMap

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 52 · function

```
const TMap<FName,FRichCurve * > & UCurveTable::GetRichCurveRowMap()
```

Границы Ctags · строки 52–52

```
52 Вызывает check(CurveTableMode != ECurveTableMode::SimpleCurves)
52 Возвращает *reinterpret_cast<TMap<FName, FRichCurve*>*>(&RowMap)
```

<a id="sym-1292542"></a>

## UCurveTable::GetSimpleCurveRowMap

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 54 · function

```
const TMap<FName,FSimpleCurve * > & UCurveTable::GetSimpleCurveRowMap() const
```

Границы Ctags · строки 54–54

```
54 Вызывает check(CurveTableMode != ECurveTableMode::RichCurves)
54 Возвращает *reinterpret_cast<const TMap<FName, FSimpleCurve*>*>(&RowMap)
```

<a id="sym-1292543"></a>

## UCurveTable::GetSimpleCurveRowMap

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 55 · function

```
const TMap<FName,FSimpleCurve * > & UCurveTable::GetSimpleCurveRowMap()
```

Границы Ctags · строки 55–55

```
55 Вызывает check(CurveTableMode != ECurveTableMode::RichCurves)
55 Возвращает *reinterpret_cast<TMap<FName, FSimpleCurve*>*>(&RowMap)
```

<a id="sym-1292544"></a>

## UCurveTable::GetCurveTableMode

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 57 · function

```
ECurveTableMode UCurveTable::GetCurveTableMode() const
```

AST · строки 57–57

```
57 Возвращает CurveTableMode
```

<a id="sym-1292545"></a>

## UCurveTable::RemoveRow

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 60 · prototype

```
void UCurveTable::RemoveRow(FName RowName)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323929)

Комментарий исходника

```
Removes a single row from the CurveTable by name. Just returns if row is not found.
```

<a id="sym-1292546"></a>

## UCurveTable::AddRichCurve

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 61 · prototype

```
FRichCurve & UCurveTable::AddRichCurve(FName RowName)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323930)

<a id="sym-1292547"></a>

## UCurveTable::AddSimpleCurve

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 62 · prototype

```
FSimpleCurve & UCurveTable::AddSimpleCurve(FName RowName)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323931)

<a id="sym-1292548"></a>

## UCurveTable::RenameRow

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 65 · prototype

```
void UCurveTable::RenameRow(const FName & CurveName,const FName & NewCurveName)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323932)

Комментарий исходника

```
Move the curve to another FName in the table
```

<a id="sym-1292549"></a>

## UCurveTable::DeleteRow

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 68 · prototype

```
void UCurveTable::DeleteRow(const FName & CurveName)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323933)

Комментарий исходника

```
Remove a curve row from the table.  Note the associated curve will be deleted.
```

<a id="sym-1292550"></a>

## UCurveTable::GetCurveTableChangeCriticalSection

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 78 · prototype

```
FTransactionallySafeCriticalSection & UCurveTable::GetCurveTableChangeCriticalSection()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323911)

<a id="sym-1292551"></a>

## UCurveTable::FinishDestroy

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 82 · prototype

```
void UCurveTable::FinishDestroy()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323915)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1292552"></a>

## UCurveTable::Serialize

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 83 · prototype

```
void UCurveTable::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323914)

<a id="sym-1292553"></a>

## UCurveTable::GetAssetRegistryTags

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 86 · prototype

```
void UCurveTable::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323916)

<a id="sym-1292554"></a>

## UCurveTable::PostInitProperties

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 87 · prototype

```
void UCurveTable::PostInitProperties()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323917)

<a id="sym-1292555"></a>

## UCurveTable::PostLoad

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 88 · prototype

```
void UCurveTable::PostLoad()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323918)

<a id="sym-1292556"></a>

## UCurveTable::GetCurves

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 107 · prototype

```
TArray<FRichCurveEditInfoConst> UCurveTable::GetCurves() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323942)

Комментарий исходника

```
~ Begin FCurveOwnerInterface Interface.
```

<a id="sym-1292557"></a>

## UCurveTable::GetCurves

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 108 · prototype

```
void UCurveTable::GetCurves(TAdderReserverRef<FRichCurveEditInfoConst> Curves) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323943)

<a id="sym-1292558"></a>

## UCurveTable::GetCurves

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 109 · prototype

```
TArray<FRichCurveEditInfo> UCurveTable::GetCurves()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323944)

<a id="sym-1292559"></a>

## UCurveTable::ModifyOwner

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 110 · prototype

```
void UCurveTable::ModifyOwner()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323945)

<a id="sym-1292560"></a>

## UCurveTable::MakeTransactional

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 111 · prototype

```
void UCurveTable::MakeTransactional()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323946)

<a id="sym-1292561"></a>

## UCurveTable::OnCurveChanged

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 112 · prototype

```
void UCurveTable::OnCurveChanged(const TArray<FRichCurveEditInfo> & ChangedCurveEditInfos)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323947)

<a id="sym-1292562"></a>

## UCurveTable::IsValidCurve

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 113 · prototype

```
bool UCurveTable::IsValidCurve(FRichCurveEditInfo CurveInfo)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323948)

<a id="sym-1292563"></a>

## UCurveTable::GetOwners

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 114 · prototype

```
TArray<const UObject * > UCurveTable::GetOwners() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323950)

<a id="sym-1292564"></a>

## UCurveTable::RepointCurveOwner

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 115 · function

```
bool UCurveTable::RepointCurveOwner(const FPackageReloadedEvent & InPackageReloadedEvent,FCurveOwnerInterface * & OutNewCurveOwner) const
```

Возвращает результат RepointCurveOwnerAsset с аргументами InPackageReloadedEvent, this, OutNewCurveOwner. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает RepointCurveOwnerAsset(InPackageReloadedEvent, this, OutNewCurveOwner)
```

<a id="sym-1292565"></a>

## UCurveTable::HasRichCurves

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 119 · function

```
bool UCurveTable::HasRichCurves() const
```

Результат определяет оператор != для левого операнда CurveTableMode и правого операнда ECurveTableMode::SimpleCurves.

AST · строки 119–122

```
121 Возвращает CurveTableMode != ECurveTableMode::SimpleCurves
```

<a id="sym-1292566"></a>

## UCurveTable::OnCurveTableChanged

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 126 · function

```
FOnCurveTableChanged & UCurveTable::OnCurveTableChanged()
```

Границы Ctags · строки 126–126

```
126 Возвращает OnCurveTableChangedDelegate
```

<a id="sym-1292567"></a>

## UCurveTable::FindCurve

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 131 · function

```
FRealCurve * UCurveTable::FindCurve(FName RowName,const FString & ContextString,bool bWarnIfNotFound=true) const
```

AST · строки 131–148

```
133 Если (RowName.IsNone())
135   Вызывает UE_CLOGF(bWarnIfNotFound, LogCurveTable, Warning, "UCurveTable::FindCurve : NAME_None is invalid row name for CurveTable '%ls' (%ls).", *GetPathName(), *ContextString)
136   Возвращает nullptr
139 Объявляет — FRealCurve* const* FoundCurve = RowMap.Find(RowName);
141 Если (FoundCurve == nullptr)
143   Вызывает UE_CLOGF(bWarnIfNotFound, LogCurveTable, Warning, "UCurveTable::FindCurve : Row '%ls' not found in CurveTable '%ls' (%ls).", *RowName.ToString(), *GetPathName(), *ContextString)
144   Возвращает nullptr
147 Возвращает *FoundCurve
```

<a id="sym-1292568"></a>

## UCurveTable::FindRichCurve

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 150 · function

```
FRichCurve * UCurveTable::FindRichCurve(FName RowName,const FString & ContextString,bool bWarnIfNotFound=true) const
```

AST · строки 150–159

```
152 Если (CurveTableMode == ECurveTableMode::SimpleCurves)
154   Вызывает UE_LOGF(LogCurveTable, Error, "UCurveTable::FindCurve : Using FindRichCurve on CurveTable '%ls' (%ls) that is storing simple curves.", *GetPathName(), *ContextString)
155   Возвращает nullptr
158 Возвращает (FRichCurve*)FindCurve(RowName, ContextString, bWarnIfNotFound)
```

<a id="sym-1292569"></a>

## UCurveTable::FindSimpleCurve

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 161 · function

```
FSimpleCurve * UCurveTable::FindSimpleCurve(FName RowName,const FString & ContextString,bool bWarnIfNotFound=true) const
```

AST · строки 161–170

```
163 Если (CurveTableMode == ECurveTableMode::RichCurves)
165   Вызывает UE_LOGF(LogCurveTable, Error, "UCurveTable::FindCurve : Using FindSimpleCurve on CurveTable '%ls' (%ls) that is storing rich curves.", *GetPathName(), *ContextString)
166   Возвращает nullptr
169 Возвращает (FSimpleCurve*)FindCurve(RowName, ContextString, bWarnIfNotFound)
```

<a id="sym-1292570"></a>

## UCurveTable::FindCurveUnchecked

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 173 · function

```
FRealCurve * UCurveTable::FindCurveUnchecked(FName RowName) const
```

AST · строки 173–184

```
176 Объявляет — FRealCurve* const* FoundCurve = RowMap.Find(RowName);
178 Если (FoundCurve == nullptr)
180   Возвращает nullptr
183 Возвращает *FoundCurve
```

<a id="sym-1292571"></a>

## UCurveTable::GetTableAsString

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 187 · prototype

```
FString UCurveTable::GetTableAsString() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323920)

Комментарий исходника

```
Output entire contents of table as a string
```

<a id="sym-1292572"></a>

## UCurveTable::GetTableAsCSV

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 190 · prototype

```
FString UCurveTable::GetTableAsCSV() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323922)

Комментарий исходника

```
Output entire contents of table as CSV
```

<a id="sym-1292573"></a>

## UCurveTable::GetTableAsJSON

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 193 · prototype

```
FString UCurveTable::GetTableAsJSON() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323923)

Комментарий исходника

```
Output entire contents of table as JSON
```

<a id="sym-1292574"></a>

## UCurveTable::WriteTableAsJSON

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 197 · prototype

```
bool UCurveTable::WriteTableAsJSON(const TSharedRef<TJsonWriter<CharType,TPrettyJsonPrintPolicy<CharType>>> & JsonWriter,bool bAsArray=true) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323925)

Комментарий исходника

```
Output entire contents of table as JSON. bAsArray true will write is as a JSON array, false will write it as a series of named objects
```

<a id="sym-1292575"></a>

## UCurveTable::CreateTableFromCSVString

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 206 · prototype

```
TArray<FString> UCurveTable::CreateTableFromCSVString(const FString & InString,ERichCurveInterpMode InterpMode=RCIM_Linear)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323936)

Комментарий исходника

```
Create table from CSV style comma-separated string. 
RowCurve must be defined before calling this function. 
 @param InString The string representing the CurveTable
 @param InterpMode The mode of interpolation to use for the curves
@return	Set of problems encountered while processing input
```

<a id="sym-1292576"></a>

## UCurveTable::CreateTableFromJSONString

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 215 · prototype

```
TArray<FString> UCurveTable::CreateTableFromJSONString(const FString & InString,ERichCurveInterpMode InterpMode=RCIM_Linear)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323941)

Комментарий исходника

```
Create table from JSON string. 
RowCurve must be defined before calling this function. 
 @param InString The string representing the CurveTable
 @param InterpMode The mode of interpolation to use for the curves
@return	Set of problems encountered while processing input
```

<a id="sym-1292577"></a>

## UCurveTable::CreateTableFromOtherTable

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 221 · prototype

```
TArray<FString> UCurveTable::CreateTableFromOtherTable(const UCurveTable * InTable)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323940)

Комментарий исходника

```
Create table from another Curve Table
@return	Set of problems encountered while processing input
```

<a id="sym-1292578"></a>

## UCurveTable::EmptyTable

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 224 · prototype

```
void UCurveTable::EmptyTable()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323928)

Комментарий исходника

```
Empty the table info (will not clear RowCurve)
```

<a id="sym-1292579"></a>

## UCurveTable::InvalidateAllCachedCurves

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 226 · prototype

```
void UCurveTable::InvalidateAllCachedCurves()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323949)

<a id="sym-1292580"></a>

## UCurveTable::GetGlobalCachedCurveID

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 228 · function

```
int32 UCurveTable::GetGlobalCachedCurveID()
```

AST · строки 228–231

```
230 Возвращает GlobalCachedCurveID
```

<a id="sym-1292581"></a>

## UCurveTable::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 234 · prototype

```
void UCurveTable::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323951)

<a id="sym-1292582"></a>

## UCurveTable::MakeValidName

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 243 · prototype

```
FName UCurveTable::MakeValidName(const FString & InString)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323913)

Комментарий исходника

```
Util that removes invalid chars and then make an FName
@param InString The string to create a valid name from
@return A valid name from InString
```

<a id="sym-1292583"></a>

## FCurveTableRowHandle::FCurveTableRowHandle

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 266 · function

```
GENERATED_USTRUCT_BODY () FCurveTableRowHandle::FCurveTableRowHandle()
```

AST · строки 266–269

```
267 Инициализирует — : CurveTable(nullptr) , RowName(NAME_None)
269 Пустое тело функции.
```

<a id="sym-1292584"></a>

## FCurveTableRowHandle::IsValid

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 280 · function

```
bool FCurveTableRowHandle::IsValid(const FString & ContextString) const
```

AST · строки 280–283

```
282 Возвращает (GetCurve(ContextString, false) != nullptr)
```

<a id="sym-1292585"></a>

## FCurveTableRowHandle::IsNull

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 286 · function

```
bool FCurveTableRowHandle::IsNull() const
```

AST · строки 286–289

```
288 Возвращает CurveTable == nullptr && RowName.IsNone()
```

<a id="sym-1292586"></a>

## FCurveTableRowHandle::GetCurve

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 292 · prototype

```
FRealCurve * FCurveTableRowHandle::GetCurve(const FString & ContextString,bool bWarnIfNotFound=true) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323952)

Комментарий исходника

```
Get the curve straight from the row handle
```

<a id="sym-1292587"></a>

## FCurveTableRowHandle::GetRichCurve

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 295 · prototype

```
FRichCurve * FCurveTableRowHandle::GetRichCurve(const FString & ContextString,bool bWarnIfNotFound=true) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323953)

Комментарий исходника

```
Get the rich curve straight from the row handle
```

<a id="sym-1292588"></a>

## FCurveTableRowHandle::GetSimpleCurve

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 298 · prototype

```
FSimpleCurve * FCurveTableRowHandle::GetSimpleCurve(const FString & ContextString,bool bWarnIfNotFound=true) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323954)

Комментарий исходника

```
Get the simple curve straight from the row handle
```

<a id="sym-1292589"></a>

## FCurveTableRowHandle::Eval

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 305 · function

```
float FCurveTableRowHandle::Eval(float XValue,const FString & ContextString) const
```

AST · строки 305–310

```
307 Объявляет — float Result = 0.f;
308 Вызывает Eval(XValue, &Result, ContextString)
309 Возвращает Result
```

<a id="sym-1292590"></a>

## FCurveTableRowHandle::Eval

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 318 · prototype

```
bool FCurveTableRowHandle::Eval(float XValue,float * YValue,const FString & ContextString) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323955)

Комментарий исходника

```
Evaluate the curve if it is valid
@param XValue The input X value to the curve
@param YValue The output Y value from the curve
@param ContextString A string to provide context for where this operation is being carried out
@return True if it filled out YValue with a valid number, false otherwise
```

<a id="sym-1292591"></a>

## FCurveTableRowHandle::operator ==

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 320 · prototype

```
bool FCurveTableRowHandle::operator ==(const FCurveTableRowHandle & Other) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323956)

<a id="sym-1292592"></a>

## FCurveTableRowHandle::operator !=

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 321 · prototype

```
bool FCurveTableRowHandle::operator !=(const FCurveTableRowHandle & Other) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323957)

<a id="sym-1292593"></a>

## FCurveTableRowHandle::PostSerialize

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 322 · prototype

```
void FCurveTableRowHandle::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323958)

<a id="sym-1292594"></a>

## GetTypeHash

Source/Runtime/Engine/Classes/Engine/CurveTable.h, строка 325 · function

```
uint32 GetTypeHash(const FCurveTableRowHandle & Handle)
```

AST · строки 325–328

```
327 Возвращает HashCombine(GetTypeHash(Handle.RowName), PointerHash(Handle.CurveTable))
```

<a id="sym-1292595"></a>

## UDPICustomScalingRule::GetDPIScaleBasedOnSize

Source/Runtime/Engine/Classes/Engine/DPICustomScalingRule.h, строка 26 · prototype

```
float UDPICustomScalingRule::GetDPIScaleBasedOnSize(FIntPoint Size) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324388)

Комментарий исходника

```
Return the scale to use given the size of the viewport.
@param Size The size of the viewport.
@return The Scale to apply to the entire UI.
```

<a id="sym-1292596"></a>

## FDamageEvent::FDamageEvent

Source/Runtime/Engine/Classes/Engine/DamageEvents.h, строка 21 · function

```
FDamageEvent::FDamageEvent()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1292597"></a>

## FDamageEvent::FDamageEvent

Source/Runtime/Engine/Classes/Engine/DamageEvents.h, строка 23 · function

```
FDamageEvent::FDamageEvent(FDamageEvent const & InDamageEvent)
```

AST · строки 23–25

```
24 Инициализирует — : DamageTypeClass(InDamageEvent.DamageTypeClass)
25 Пустое тело функции.
```

<a id="sym-1292598"></a>

## FDamageEvent::~FDamageEvent

Source/Runtime/Engine/Classes/Engine/DamageEvents.h, строка 27 · prototype

```
FDamageEvent::~FDamageEvent()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1292599"></a>

## FDamageEvent::FDamageEvent

Source/Runtime/Engine/Classes/Engine/DamageEvents.h, строка 29 · function

```
FDamageEvent::FDamageEvent(TSubclassOf<UDamageType> InDamageTypeClass)
```

AST · строки 29–31

```
30 Инициализирует — : DamageTypeClass(InDamageTypeClass)
31 Пустое тело функции.
```

<a id="sym-1292600"></a>

## FDamageEvent::GetTypeID

Source/Runtime/Engine/Classes/Engine/DamageEvents.h, строка 40 · function

```
int32 FDamageEvent::GetTypeID() const
```

AST · строки 40–40

```
40 Возвращает FDamageEvent::ClassID
```

<a id="sym-1292601"></a>

## FDamageEvent::IsOfType

Source/Runtime/Engine/Classes/Engine/DamageEvents.h, строка 41 · function

```
bool FDamageEvent::IsOfType(int32 InID) const
```

Результат определяет оператор == для левого операнда FDamageEvent::ClassID и правого операнда InID.

AST · строки 41–41

```
41 Возвращает FDamageEvent::ClassID == InID
```

<a id="sym-1292602"></a>

## FDamageEvent::GetBestHitInfo

Source/Runtime/Engine/Classes/Engine/DamageEvents.h, строка 44 · prototype

```
void FDamageEvent::GetBestHitInfo(AActor const * HitActor,AActor const * HitInstigator,FHitResult & OutHitInfo,FVector & OutImpulseDir) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326573)

Комментарий исходника

```
This is for compatibility with old-style functions which want a unified set of hit data regardless of type of hit.  Ideally this will go away over time.
```

<a id="sym-1292603"></a>

## FPointDamageEvent::FPointDamageEvent

Source/Runtime/Engine/Classes/Engine/DamageEvents.h, строка 65 · function

```
FPointDamageEvent::FPointDamageEvent()
```

AST · строки 65–65

```
65 Инициализирует — : Damage(0.0f), ShotDirection(ForceInitToZero), HitInfo()
65 Пустое тело функции.
```

<a id="sym-1292604"></a>

## FPointDamageEvent::FPointDamageEvent

Source/Runtime/Engine/Classes/Engine/DamageEvents.h, строка 66 · function

```
FPointDamageEvent::FPointDamageEvent(float InDamage,const FHitResult & InHitInfo,FVector const & InShotDirection,TSubclassOf<UDamageType> InDamageTypeClass)
```

AST · строки 66–68

```
67 Инициализирует — : FDamageEvent(InDamageTypeClass), Damage(InDamage), ShotDirection(InShotDirection), HitInfo(InHitInfo)
68 Пустое тело функции.
```

<a id="sym-1292605"></a>

## FPointDamageEvent::GetTypeID

Source/Runtime/Engine/Classes/Engine/DamageEvents.h, строка 73 · function

```
int32 FPointDamageEvent::GetTypeID() const
```

AST · строки 73–73

```
73 Возвращает FPointDamageEvent::ClassID
```

<a id="sym-1292606"></a>

## FPointDamageEvent::IsOfType

Source/Runtime/Engine/Classes/Engine/DamageEvents.h, строка 74 · function

```
bool FPointDamageEvent::IsOfType(int32 InID) const
```

AST · строки 74–74

```
74 Возвращает (FPointDamageEvent::ClassID == InID) || FDamageEvent::IsOfType(InID)
```

<a id="sym-1292607"></a>

## FPointDamageEvent::GetBestHitInfo

Source/Runtime/Engine/Classes/Engine/DamageEvents.h, строка 77 · prototype

```
void FPointDamageEvent::GetBestHitInfo(AActor const * HitActor,AActor const * HitInstigator,FHitResult & OutHitInfo,FVector & OutImpulseDir) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326574)

Комментарий исходника

```
Simple API for common cases where we are happy to assume a single hit is expected, even though damage event may have multiple hits.
```

<a id="sym-1292608"></a>

## FRadialDamageParams::FRadialDamageParams

Source/Runtime/Engine/Classes/Engine/DamageEvents.h, строка 106 · function

```
FRadialDamageParams::FRadialDamageParams()
```

AST · строки 106–108

```
107 Инициализирует — : BaseDamage(0.f), MinimumDamage(0.f), InnerRadius(0.f), OuterRadius(0.f), DamageFalloff(1.f)
108 Пустое тело функции.
```

<a id="sym-1292609"></a>

## FRadialDamageParams::FRadialDamageParams

Source/Runtime/Engine/Classes/Engine/DamageEvents.h, строка 109 · function

```
FRadialDamageParams::FRadialDamageParams(float InBaseDamage,float InInnerRadius,float InOuterRadius,float InDamageFalloff)
```

AST · строки 109–111

```
110 Инициализирует — : BaseDamage(InBaseDamage), MinimumDamage(0.f), InnerRadius(InInnerRadius), OuterRadius(InOuterRadius), DamageFalloff(InDamageFalloff)
111 Пустое тело функции.
```

<a id="sym-1292610"></a>

## FRadialDamageParams::FRadialDamageParams

Source/Runtime/Engine/Classes/Engine/DamageEvents.h, строка 112 · function

```
FRadialDamageParams::FRadialDamageParams(float InBaseDamage,float InMinimumDamage,float InInnerRadius,float InOuterRadius,float InDamageFalloff)
```

AST · строки 112–114

```
113 Инициализирует — : BaseDamage(InBaseDamage), MinimumDamage(InMinimumDamage), InnerRadius(InInnerRadius), OuterRadius(InOuterRadius), DamageFalloff(InDamageFalloff)
114 Пустое тело функции.
```

<a id="sym-1292611"></a>

## FRadialDamageParams::FRadialDamageParams

Source/Runtime/Engine/Classes/Engine/DamageEvents.h, строка 115 · function

```
FRadialDamageParams::FRadialDamageParams(float InBaseDamage,float InRadius)
```

AST · строки 115–117

```
116 Инициализирует — : BaseDamage(InBaseDamage), MinimumDamage(0.f), InnerRadius(0.f), OuterRadius(InRadius), DamageFalloff(1.f)
117 Пустое тело функции.
```

<a id="sym-1292612"></a>

## FRadialDamageParams::GetDamageScale

Source/Runtime/Engine/Classes/Engine/DamageEvents.h, строка 120 · prototype

```
float FRadialDamageParams::GetDamageScale(float DistanceFromEpicenter) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326576)

Комментарий исходника

```
Returns damage done at a certain distance
```

<a id="sym-1292613"></a>

## FRadialDamageParams::GetMaxRadius

Source/Runtime/Engine/Classes/Engine/DamageEvents.h, строка 123 · function

```
float FRadialDamageParams::GetMaxRadius() const
```

AST · строки 123–123

```
123 Возвращает FMath::Max( FMath::Max(InnerRadius, OuterRadius), 0.f )
```

<a id="sym-1292614"></a>

## FRadialDamageEvent::GetTypeID

Source/Runtime/Engine/Classes/Engine/DamageEvents.h, строка 147 · function

```
int32 FRadialDamageEvent::GetTypeID() const
```

AST · строки 147–147

```
147 Возвращает FRadialDamageEvent::ClassID
```

<a id="sym-1292615"></a>

## FRadialDamageEvent::IsOfType

Source/Runtime/Engine/Classes/Engine/DamageEvents.h, строка 148 · function

```
bool FRadialDamageEvent::IsOfType(int32 InID) const
```

AST · строки 148–148

```
148 Возвращает (FRadialDamageEvent::ClassID == InID) || FDamageEvent::IsOfType(InID)
```

<a id="sym-1292616"></a>

## FRadialDamageEvent::GetBestHitInfo

Source/Runtime/Engine/Classes/Engine/DamageEvents.h, строка 151 · prototype

```
void FRadialDamageEvent::GetBestHitInfo(AActor const * HitActor,AActor const * HitInstigator,FHitResult & OutHitInfo,FVector & OutImpulseDir) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326575)

Комментарий исходника

```
Simple API for common cases where we are happy to assume a single hit is expected, even though damage event may have multiple hits.
```

<a id="sym-1292617"></a>

## FRadialDamageEvent::FRadialDamageEvent

Source/Runtime/Engine/Classes/Engine/DamageEvents.h, строка 153 · function

```
FRadialDamageEvent::FRadialDamageEvent()
```

AST · строки 153–155

```
154 Инициализирует — : Origin(ForceInitToZero)
155 Пустое тело функции.
```

<a id="sym-1292618"></a>

## UDataAsset::GetAssetRegistryTags

Source/Runtime/Engine/Classes/Engine/DataAsset.h, строка 22 · prototype

```
void UDataAsset::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324390)

Комментарий исходника

```
UObject interface
```

<a id="sym-1292619"></a>

## UDataAsset::Serialize

Source/Runtime/Engine/Classes/Engine/DataAsset.h, строка 24 · prototype

```
void UDataAsset::Serialize(FStructuredArchiveRecord Record)
```

Реализация для этой записи пока не установлена.

<a id="sym-1292620"></a>

## UDataAsset::GetDisplayNameText

Source/Runtime/Engine/Classes/Engine/DataAsset.h, строка 28 · prototype

```
FText UDataAsset::GetDisplayNameText() const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324391)

<a id="sym-1292621"></a>

## UPrimaryDataAsset::GetPrimaryAssetId

Source/Runtime/Engine/Classes/Engine/DataAsset.h, строка 53 · prototype

```
FPrimaryAssetId UPrimaryDataAsset::GetPrimaryAssetId() const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324395)

Комментарий исходника

```
UObject interface
```

<a id="sym-1292622"></a>

## UPrimaryDataAsset::PostLoad

Source/Runtime/Engine/Classes/Engine/DataAsset.h, строка 54 · prototype

```
void UPrimaryDataAsset::PostLoad()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324396)

<a id="sym-1292623"></a>

## UPrimaryDataAsset::UpdateAssetBundleData

Source/Runtime/Engine/Classes/Engine/DataAsset.h, строка 58 · prototype

```
void UPrimaryDataAsset::UpdateAssetBundleData()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324393)

Комментарий исходника

```
This scans the class for AssetBundles metadata on asset properties and initializes the AssetBundleData with InitializeAssetBundlesFromMetadata
```

<a id="sym-1292624"></a>

## UPrimaryDataAsset::PreSave

Source/Runtime/Engine/Classes/Engine/DataAsset.h, строка 61 · prototype

```
void UPrimaryDataAsset::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324394)

Комментарий исходника

```
Updates AssetBundleData
```

<a id="sym-1292625"></a>

## FTableRowBase::FTableRowBase

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 37 · function

```
GENERATED_USTRUCT_BODY () FTableRowBase::FTableRowBase()
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1292626"></a>

## FTableRowBase::~FTableRowBase

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 38 · prototype

```
FTableRowBase::~FTableRowBase()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1292627"></a>

## FTableRowBase::OnPostDataImport

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 48 · function

```
void FTableRowBase::OnPostDataImport(const UDataTable * InDataTable,const FName InRowName,TArray<FString> & OutCollectedImportProblems)
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-1292628"></a>

## FTableRowBase::OnDataTableChanged

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 58 · function

```
void FTableRowBase::OnDataTableChanged(const UDataTable * InDataTable,const FName InRowName)
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-1292629"></a>

## FTableRowBase::IsDataValid

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 67 · function

```
EDataValidationResult FTableRowBase::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 67–67

```
67 Возвращает EDataValidationResult::NotValidated
```

<a id="sym-1292630"></a>

## UDataTable::DECLARE_TS_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 81 · prototype

```
UDataTable::DECLARE_TS_MULTICAST_DELEGATE(FOnDataTableChanged)
```

[Одноимённые определения макроса](macros.md#macro-374)

<a id="sym-1292631"></a>

## UDataTable::DECLARE_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 82 · prototype

```
UDataTable::DECLARE_MULTICAST_DELEGATE(FOnDataTableImport)
```

Явное объявление · строки 82–82

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDataTableImport). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1292632"></a>

## UDataTable::GetNonConstRowMap

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 98 · function

```
TMap<FName,uint8 * > & UDataTable::GetNonConstRowMap()
```

Границы Ctags · строки 98–98

```
98 Возвращает RowMap
```

<a id="sym-1292633"></a>

## UDataTable::AddRowInternal

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 101 · prototype

```
void UDataTable::AddRowInternal(FName RowName,uint8 * RowDataPtr)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324674)

Комментарий исходника

```
Called to add rows to the data table
```

<a id="sym-1292634"></a>

## UDataTable::RemoveRowInternal

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 104 · prototype

```
void UDataTable::RemoveRowInternal(FName RowName)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324671)

Комментарий исходника

```
Deletes the row memory
```

<a id="sym-1292635"></a>

## UDataTable::GetRowMap

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 107 · function

```
const TMap<FName,uint8 * > & UDataTable::GetRowMap() const
```

Границы Ctags · строки 107–107

```
107 Возвращает RowMap
```

<a id="sym-1292636"></a>

## UDataTable::GetRowMap

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 108 · function

```
const TMap<FName,uint8 * > & UDataTable::GetRowMap()
```

Границы Ctags · строки 108–108

```
108 Возвращает RowMap
```

<a id="sym-1292637"></a>

## UDataTable::GetRowStruct

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 110 · function

```
const UScriptStruct * UDataTable::GetRowStruct() const
```

AST · строки 110–110

```
110 Возвращает RowStruct
```

<a id="sym-1292638"></a>

## UDataTable::AllowDuplicateRowsOnImport

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 113 · function

```
bool UDataTable::AllowDuplicateRowsOnImport() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 113–113

```
113 Возвращает false
```

<a id="sym-1292639"></a>

## UDataTable::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 136 · prototype

```
void UDataTable::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324652)

<a id="sym-1292640"></a>

## UDataTable::IsDataValid

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 137 · prototype

```
EDataValidationResult UDataTable::IsDataValid(FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324667)

<a id="sym-1292641"></a>

## UDataTable::ThreadedPostLoadAssetRegistryTagsOverride

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 139 · prototype

```
void UDataTable::ThreadedPostLoadAssetRegistryTagsOverride(FPostLoadAssetRegistryTagsContext & Context) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324666)

<a id="sym-1292642"></a>

## UDataTable::FinishDestroy

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 144 · prototype

```
void UDataTable::FinishDestroy()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324661)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1292643"></a>

## UDataTable::Serialize

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 145 · prototype

```
void UDataTable::Serialize(FStructuredArchiveRecord Record)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324658)

<a id="sym-1292644"></a>

## UDataTable::AddReferencedObjects

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 146 · prototype

```
void UDataTable::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324659)

<a id="sym-1292645"></a>

## UDataTable::GetPreloadDependencies

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 147 · prototype

```
void UDataTable::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324655)

<a id="sym-1292646"></a>

## UDataTable::GetResourceSizeEx

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 148 · prototype

```
void UDataTable::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324660)

<a id="sym-1292647"></a>

## UDataTable::NeedsLoadForClient

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 149 · function

```
bool UDataTable::NeedsLoadForClient() const
```

AST · строки 149–149

```
149 Возвращает bStripFromClientBuilds ? false : Super::NeedsLoadForClient()
```

<a id="sym-1292648"></a>

## UDataTable::NeedsLoadForEditorGame

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 150 · function

```
bool UDataTable::NeedsLoadForEditorGame() const
```

AST · строки 150–150

```
150 Возвращает bStripFromClientBuilds ? false : Super::NeedsLoadForEditorGame()
```

<a id="sym-1292649"></a>

## UDataTable::GetRowStructPathName

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 152 · prototype

```
FTopLevelAssetPath UDataTable::GetRowStructPathName() const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324662)

<a id="sym-1292650"></a>

## UDataTable::GetAssetRegistryTags

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 153 · prototype

```
void UDataTable::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324663)

<a id="sym-1292651"></a>

## UDataTable::PostInitProperties

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 154 · prototype

```
void UDataTable::PostInitProperties()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324664)

<a id="sym-1292652"></a>

## UDataTable::PostLoad

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 155 · prototype

```
void UDataTable::PostLoad()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324665)

<a id="sym-1292653"></a>

## UDataTable::OnDataTableChanged

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 189 · function

```
FOnDataTableChanged & UDataTable::OnDataTableChanged()
```

Границы Ctags · строки 189–189

```
189 Возвращает OnDataTableChangedDelegate
```

<a id="sym-1292654"></a>

## UDataTable::HandleDataTableChanged

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 195 · prototype

```
void UDataTable::HandleDataTableChanged(FName ChangedRowName=NAME_None)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324657)

Комментарий исходника

```
Call whenever the data of a table has changed, this calls the OnDataTableChanged() delegate and per-row callbacks.
If ChangedRowName is not none, only that row was changed, otherwise assume all rows have changed
```

<a id="sym-1292655"></a>

## UDataTable::GetAllRows

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 199 · function

```
void UDataTable::GetAllRows(const TCHAR * ContextString,OUT TArray<T * > & OutRowArray) const
```

AST · строки 199–209

```
201 Если (CommonTypeCheck(T::StaticStruct(), TEXT("UDataTable::GetAllRows"), ContextString))
203   Вызывает OutRowArray.Reserve(OutRowArray.Num() + GetRowMap().Num())
204   Цикл — for (TMap<FName, uint8*>::TConstIterator RowMapIter(GetRowMap().CreateConstIterator()); RowMapIter; ++RowMapIter)
206     Вызывает OutRowArray.Add(reinterpret_cast<T*>(RowMapIter.Value()))
```

<a id="sym-1292656"></a>

## UDataTable::GetAllRows

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 212 · function

```
void UDataTable::GetAllRows(const FString & ContextString,OUT TArray<T * > & OutRowArray) const
```

AST · строки 212–215

```
214 Вызывает GetAllRows<T>(*ContextString, OutRowArray)
```

<a id="sym-1292657"></a>

## UDataTable::FindRow

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 219 · function

```
T * UDataTable::FindRow(FName RowName,const TCHAR * ContextString,bool bWarnIfRowMissing=true) const
```

AST · строки 219–222

```
221 Возвращает reinterpret_cast<T*>(FindRowInternal(T::StaticStruct(), RowName, ContextString, bWarnIfRowMissing))
```

<a id="sym-1292658"></a>

## UDataTable::FindRow

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 225 · function

```
T * UDataTable::FindRow(FName RowName,const FString & ContextString,bool bWarnIfRowMissing=true) const
```

AST · строки 225–228

```
227 Возвращает FindRow<T>(RowName, *ContextString, bWarnIfRowMissing)
```

<a id="sym-1292659"></a>

## UDataTable::ForeachRow

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 232 · function

```
void UDataTable::ForeachRow(const TCHAR * ContextString,TFunctionRef<void (const FName & Key,const T & Value)> Predicate) const
```

AST · строки 232–242

```
234 Если (CommonTypeCheck(T::StaticStruct(), TEXT("UDataTable::ForeachRow"), ContextString))
236   Цикл — for (TMap<FName, uint8*>::TConstIterator RowMapIter(GetRowMap().CreateConstIterator()); RowMapIter; ++RowMapIter)
238     Объявляет — T* Entry = reinterpret_cast<T*>(RowMapIter.Value());
239     Вызывает Predicate(RowMapIter.Key(), *Entry)
```

<a id="sym-1292660"></a>

## UDataTable::ForeachRow

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 245 · function

```
void UDataTable::ForeachRow(const FString & ContextString,TFunctionRef<void (const FName & Key,const T & Value)> Predicate) const
```

AST · строки 245–248

```
247 Вызывает ForeachRow<T>(*ContextString, Predicate)
```

<a id="sym-1292661"></a>

## UDataTable::FindTableProperty

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 251 · prototype

```
FProperty * UDataTable::FindTableProperty(const FName & PropertyName) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324675)

Комментарий исходника

```
Returns the column property where PropertyName matches the name of the column property. Returns nullptr if no match is found or the match is not a supported table property
```

<a id="sym-1292662"></a>

## UDataTable::FindRowUnchecked

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 254 · function

```
uint8 * UDataTable::FindRowUnchecked(FName RowName) const
```

AST · строки 254–270

```
256 Если (RowStruct == nullptr)
258   Возвращает nullptr
262 Объявляет — uint8* const* RowDataPtr = GetRowMap().Find(RowName);
264 Если (RowDataPtr == nullptr)
266   Возвращает nullptr
269 Возвращает *RowDataPtr
```

<a id="sym-1292663"></a>

## UDataTable::GetCellValue

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 277 · function

```
const TReturnType * UDataTable::GetCellValue(const FName & RowName,const FName & ColumnName,TFunction<const TReturnType * (const TPropertyType *,const uint8 *)> GetPropertyValueFromCell)
```

AST · строки 277–304

```
279 Объявляет — const FProperty* Property = FindTableProperty(ColumnName);
280 Если (!Property)
282   Возвращает nullptr
285 Объявляет — const TPropertyType* PropertyType = CastField<TPropertyType>(Property);
286 Если (!PropertyType)
288   Возвращает nullptr
291 Объявляет — const uint8* RowData = FindRowUnchecked(RowName);
292 Если (!RowData)
294   Возвращает nullptr
297 Объявляет — const uint8* CellData = Property->ContainerPtrToValuePtr<uint8>(RowData, 0);
298 Если (!CellData)
300   Возвращает nullptr
303 Возвращает GetPropertyValueFromCell(PropertyType, CellData)
```

<a id="sym-1292664"></a>

## UDataTable::EmptyTable

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 307 · prototype

```
void UDataTable::EmptyTable()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324669)

Комментарий исходника

```
Empty the table info (will not clear RowStruct)
```

<a id="sym-1292665"></a>

## UDataTable::GetRowNames

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 309 · prototype

```
TArray<FName> UDataTable::GetRowNames() const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324703)

<a id="sym-1292666"></a>

## UDataTable::RemoveRow

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 312 · prototype

```
void UDataTable::RemoveRow(FName RowName)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324670)

Комментарий исходника

```
Removes a single row from the DataTable by name. Just returns if row is not found.
```

<a id="sym-1292667"></a>

## UDataTable::AddRow

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 315 · prototype

```
void UDataTable::AddRow(FName RowName,const FTableRowBase & RowData)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324672)

Комментарий исходника

```
Copies RowData into table. That is: create Row if not found and copy data into the RowMap based on RowData. This is a "copy in" operation, so changing the passed in RowData after the fact does nothing.
```

<a id="sym-1292668"></a>

## UDataTable::AddRow

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 316 · prototype

```
void UDataTable::AddRow(FName RowName,const uint8 * RowData,const UScriptStruct * RowType)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324673)

<a id="sym-1292669"></a>

## UDataTable::CleanBeforeStructChange

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 319 · prototype

```
void UDataTable::CleanBeforeStructChange()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324676)

<a id="sym-1292670"></a>

## UDataTable::RestoreAfterStructChange

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 320 · prototype

```
void UDataTable::RestoreAfterStructChange()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324679)

<a id="sym-1292671"></a>

## UDataTable::GetTableAsString

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 323 · prototype

```
FString UDataTable::GetTableAsString(const EDataTableExportFlags InDTExportFlags=EDataTableExportFlags::None) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324682)

Комментарий исходника

```
Output entire contents of table as a string
```

<a id="sym-1292672"></a>

## UDataTable::GetTableAsCSV

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 326 · prototype

```
FString UDataTable::GetTableAsCSV(const EDataTableExportFlags InDTExportFlags=EDataTableExportFlags::None) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324683)

Комментарий исходника

```
Output entire contents of table as CSV
```

<a id="sym-1292673"></a>

## UDataTable::GetTableAsJSON

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 329 · prototype

```
FString UDataTable::GetTableAsJSON(const EDataTableExportFlags InDTExportFlags=EDataTableExportFlags::None) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324684)

Комментарий исходника

```
Output entire contents of table as JSON
```

<a id="sym-1292674"></a>

## UDataTable::WriteTableAsJSON

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 333 · prototype

```
bool UDataTable::WriteTableAsJSON(const TSharedRef<TJsonWriter<CharType,TPrettyJsonPrintPolicy<CharType>>> & JsonWriter,const EDataTableExportFlags InDTExportFlags=EDataTableExportFlags::None) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324689)

Комментарий исходника

```
Output entire contents of table as JSON
```

<a id="sym-1292675"></a>

## UDataTable::WriteTableAsJSONObject

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 337 · prototype

```
bool UDataTable::WriteTableAsJSONObject(const TSharedRef<TJsonWriter<CharType,TPrettyJsonPrintPolicy<CharType>>> & JsonWriter,const EDataTableExportFlags InDTExportFlags=EDataTableExportFlags::None) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324692)

Комментарий исходника

```
Output entire contents of table as a JSON Object
```

<a id="sym-1292676"></a>

## UDataTable::WriteRowAsJSON

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 341 · prototype

```
bool UDataTable::WriteRowAsJSON(const TSharedRef<TJsonWriter<CharType,TPrettyJsonPrintPolicy<CharType>>> & JsonWriter,const void * RowData,const EDataTableExportFlags InDTExportFlags=EDataTableExportFlags::None) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324685)

Комментарий исходника

```
Output the fields from a particular row (use RowMap to get RowData) to an existing JsonWriter
```

<a id="sym-1292677"></a>

## UDataTable::CopyImportOptions

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 344 · prototype

```
bool UDataTable::CopyImportOptions(UDataTable * SourceTable)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324688)

Комментарий исходника

```
Copies all the import options from another table, this does not copy row dawta
```

<a id="sym-1292678"></a>

## UDataTable::CreateTableFromCSVString

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 351 · prototype

```
TArray<FString> UDataTable::CreateTableFromCSVString(const FString & InString)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324696)

Комментарий исходника

```
Create table from CSV style comma-separated string. 
RowStruct must be defined before calling this function. 
@return	Set of problems encountered while processing input
```

<a id="sym-1292679"></a>

## UDataTable::CreateTableFromJSONString

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 358 · prototype

```
TArray<FString> UDataTable::CreateTableFromJSONString(const FString & InString)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324697)

Комментарий исходника

```
Create table from JSON style string. 
RowStruct must be defined before calling this function. 
@return	Set of problems encountered while processing input
```

<a id="sym-1292680"></a>

## UDataTable::GetTablePropertyArray

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 361 · prototype

```
TArray<FProperty * > UDataTable::GetTablePropertyArray(const TArray<const TCHAR * > & Cells,UStruct * RowStruct,TArray<FString> & OutProblems,int32 KeyColumn=0)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324695)

Комментарий исходника

```
Get array of UProperties that corresponds to columns in the table
```

<a id="sym-1292681"></a>

## UDataTable::CreateTableFromOtherTable

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 367 · prototype

```
TArray<FString> UDataTable::CreateTableFromOtherTable(const UDataTable * InTable)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324698)

Комментарий исходника

```
Create table from another Data Table
@return	Set of problems encountered while processing input
```

<a id="sym-1292682"></a>

## UDataTable::CreateTableFromRawData

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 373 · prototype

```
TArray<FString> UDataTable::CreateTableFromRawData(TMap<FName,const uint8 * > & DataMap,UScriptStruct * InRowStruct)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324699)

Комментарий исходника

```
Create table from a raw data map with a given script struct
@return	Set of problems encountered while processing input
```

<a id="sym-1292683"></a>

## UDataTable::GetColumnTitles

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 377 · prototype

```
TArray<FString> UDataTable::GetColumnTitles() const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324700)

Комментарий исходника

```
Get an array of all the column titles, using the friendly display name from the property
```

<a id="sym-1292684"></a>

## UDataTable::GetUniqueColumnTitles

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 380 · prototype

```
TArray<FString> UDataTable::GetUniqueColumnTitles() const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324701)

Комментарий исходника

```
Get an array of all the column titles, using the unique name from the property
```

<a id="sym-1292685"></a>

## UDataTable::GetTableData

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 383 · prototype

```
TArray<TArray<FString>> UDataTable::GetTableData(const EDataTableExportFlags InDTExportFlags=EDataTableExportFlags::None) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324702)

Комментарий исходника

```
Get array for each row in the table. The first row is the titles
```

<a id="sym-1292686"></a>

## UDataTable::SaveStructData

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 389 · prototype

```
void UDataTable::SaveStructData(FStructuredArchiveSlot Slot)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324654)

<a id="sym-1292687"></a>

## UDataTable::LoadStructData

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 390 · prototype

```
void UDataTable::LoadStructData(FStructuredArchiveSlot Slot)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324653)

<a id="sym-1292688"></a>

## UDataTable::OnPostDataImported

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 398 · prototype

```
void UDataTable::OnPostDataImported(OUT TArray<FString> & OutCollectedImportProblems)
```

Комментарий исходника

```
Called whenever new data is imported into the data table via CreateTableFrom*; Alerts each imported row and gives the
row struct a chance to operate on the imported data

@param OutCollectedImportProblems	[OUT] Array of strings of import problems
```

<a id="sym-1292689"></a>

## UDataTable::GetEmptyUsingStruct

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 400 · prototype

```
UScriptStruct & UDataTable::GetEmptyUsingStruct() const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324668)

<a id="sym-1292690"></a>

## UDataTable::FScopedDataTableChange::FScopedDataTableChange

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 405 · prototype

```
UDataTable::FScopedDataTableChange::FScopedDataTableChange(UDataTable * InTable)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324648)

<a id="sym-1292691"></a>

## UDataTable::FScopedDataTableChange::FScopedDataTableChange

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 406 · prototype

```
UDataTable::FScopedDataTableChange::FScopedDataTableChange(UDataTable * InTable,FName Row)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324649)

<a id="sym-1292692"></a>

## UDataTable::FScopedDataTableChange::~FScopedDataTableChange

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 407 · prototype

```
UDataTable::FScopedDataTableChange::~FScopedDataTableChange()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324650)

<a id="sym-1292693"></a>

## UDataTable::CommonTypeCheck

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 417 · prototype

```
bool UDataTable::CommonTypeCheck(UScriptStruct * Type,const TCHAR * MethodName,const TCHAR * ContextString) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324704)

<a id="sym-1292694"></a>

## UDataTable::FindRowInternal

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 418 · prototype

```
uint8 * UDataTable::FindRowInternal(UScriptStruct * Type,FName RowName,const TCHAR * ContextString,bool bWarnIfRowMissing) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324705)

<a id="sym-1292695"></a>

## FDataTableRowHandle::FDataTableRowHandle

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 428 · function

```
GENERATED_USTRUCT_BODY () FDataTableRowHandle::FDataTableRowHandle()
```

AST · строки 428–433

```
429 Инициализирует — : DataTable(nullptr) , RowName(NAME_None)
431 Пустое тело функции.
```

<a id="sym-1292696"></a>

## FDataTableRowHandle::IsNull

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 444 · function

```
bool FDataTableRowHandle::IsNull() const
```

AST · строки 444–447

```
446 Возвращает DataTable == nullptr && RowName.IsNone()
```

<a id="sym-1292697"></a>

## FDataTableRowHandle::GetRow

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 451 · function

```
T * FDataTableRowHandle::GetRow(const TCHAR * ContextString) const
```

AST · строки 451–463

```
453 Если (DataTable == nullptr)
455   Если (RowName != NAME_None)
457     Вызывает UE_LOGF(LogDataTable, Warning, "FDataTableRowHandle::GetRow : No DataTable for row %ls (%ls).", *RowName.ToString(), ContextString)
459   Возвращает nullptr
462 Возвращает DataTable->FindRow<T>(RowName, ContextString)
```

<a id="sym-1292698"></a>

## FDataTableRowHandle::GetRow

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 466 · function

```
T * FDataTableRowHandle::GetRow(const FString & ContextString) const
```

AST · строки 466–469

```
468 Возвращает GetRow<T>(*ContextString)
```

<a id="sym-1292699"></a>

## FDataTableRowHandle::ToDebugString

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 471 · function

```
FString FDataTableRowHandle::ToDebugString(bool bUseFullPath=false) const
```

AST · строки 471–479

```
473 Если (DataTable == nullptr)
475   Возвращает FString::Printf(TEXT("No Data Table Specified, Row: %s"), *RowName.ToString())
478 Возвращает FString::Printf(TEXT("Table: %s, Row: %s"), bUseFullPath ? *DataTable->GetPathName() : *DataTable->GetName(), *RowName.ToString())
```

<a id="sym-1292700"></a>

## FDataTableRowHandle::operator ==

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 481 · prototype

```
bool FDataTableRowHandle::operator ==(FDataTableRowHandle const & Other) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324706)

<a id="sym-1292701"></a>

## FDataTableRowHandle::operator !=

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 482 · prototype

```
bool FDataTableRowHandle::operator !=(FDataTableRowHandle const & Other) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324707)

<a id="sym-1292702"></a>

## FDataTableRowHandle::PostSerialize

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 483 · prototype

```
void FDataTableRowHandle::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324708)

<a id="sym-1292703"></a>

## FDataTableCategoryHandle::IsNull

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 514 · function

```
bool FDataTableCategoryHandle::IsNull() const
```

AST · строки 514–517

```
516 Возвращает DataTable == nullptr && ColumnName == NAME_None && RowContents == NAME_None
```

<a id="sym-1292704"></a>

## FDataTableCategoryHandle::GetRows

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 521 · function

```
void FDataTableCategoryHandle::GetRows(TArray<T * > & OutRows,const FString & ContextString) const
```

AST · строки 521–572

```
523 Вызывает OutRows.Empty()
524 Если (DataTable == nullptr)
526   Если (RowContents != NAME_None)
528     Вызывает UE_LOGF(LogDataTable, Warning, "FDataTableCategoryHandle::GetRows : No DataTable for row %ls (%ls).", *RowContents.ToString(), *ContextString)
531   Завершает вызов без значения
534 Если (ColumnName == NAME_None)
536   Если (RowContents != NAME_None)
538     Вызывает UE_LOGF(LogDataTable, Warning, "FDataTableCategoryHandle::GetRows : No Column selected for row %ls (%ls).", *RowContents.ToString(), *ContextString)
541   Завершает вызов без значения
545 Объявляет — FProperty* Property = DataTable->FindTableProperty(ColumnName);
546 Если (Property == nullptr)
548   Завершает вызов без значения
552 Объявляет — uint8* RowContentsAsBinary = (uint8*)FMemory_Alloca(Property->GetSize());
553 Вызывает Property->InitializeValue(RowContentsAsBinary)
554 Если (Property->ImportText_Direct(*RowContents.ToString(), RowContentsAsBinary, nullptr, PPF_None) == nullptr)
556   Вызывает Property->DestroyValue(RowContentsAsBinary)
557   Завершает вызов без значения
560 Цикл — for (auto RowIt = DataTable->GetRowMap().CreateConstIterator(); RowIt; ++RowIt)
562   Объявляет — uint8* RowData = RowIt.Value();
564   Если (Property->Identical(Property->ContainerPtrToValuePtr<void>(RowData, 0), RowContentsAsBinary, PPF_None))
566     Вызывает OutRows.Add((T*)RowData)
569 Вызывает Property->DestroyValue(RowContentsAsBinary)
571 Завершает вызов без значения
```

<a id="sym-1292705"></a>

## FDataTableCategoryHandle::operator ==

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 574 · prototype

```
bool FDataTableCategoryHandle::operator ==(FDataTableCategoryHandle const & Other) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324709)

<a id="sym-1292706"></a>

## FDataTableCategoryHandle::operator !=

Source/Runtime/Engine/Classes/Engine/DataTable.h, строка 575 · prototype

```
bool FDataTableCategoryHandle::operator !=(FDataTableCategoryHandle const & Other) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324710)

<a id="sym-1292707"></a>

## ADebugCameraController::ShowDebugSelectedInfo

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 67 · prototype

```
void ADebugCameraController::ShowDebugSelectedInfo()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324911)

Комментарий исходника

```
Sets whether to show information about the selected actor on the debug camera HUD.
```

<a id="sym-1292708"></a>

## ADebugCameraController::SelectTargetedObject

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 70 · prototype

```
void ADebugCameraController::SelectTargetedObject()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324910)

Комментарий исходника

```
Selects the object the camera is aiming at.
```

<a id="sym-1292709"></a>

## ADebugCameraController::Unselect

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 73 · prototype

```
void ADebugCameraController::Unselect()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324873)

Комментарий исходника

```
Called when the user pressed the deselect key, just before the selected actor is cleared.
```

<a id="sym-1292710"></a>

## ADebugCameraController::IncreaseCameraSpeed

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 76 · prototype

```
void ADebugCameraController::IncreaseCameraSpeed()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324912)

Комментарий исходника

```
Speeds up camera movement
```

<a id="sym-1292711"></a>

## ADebugCameraController::DecreaseCameraSpeed

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 79 · prototype

```
void ADebugCameraController::DecreaseCameraSpeed()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324913)

Комментарий исходника

```
Slows down camera movement
```

<a id="sym-1292712"></a>

## ADebugCameraController::IncreaseFOV

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 82 · prototype

```
void ADebugCameraController::IncreaseFOV()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324916)

Комментарий исходника

```
Increases camera field of vision
```

<a id="sym-1292713"></a>

## ADebugCameraController::DecreaseFOV

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 85 · prototype

```
void ADebugCameraController::DecreaseFOV()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324917)

Комментарий исходника

```
Decreases camera field of vision
```

<a id="sym-1292714"></a>

## ADebugCameraController::ToggleDisplay

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 89 · prototype

```
void ADebugCameraController::ToggleDisplay()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324918)

Комментарий исходника

```
Toggles the display of debug info and input commands for the Debug Camera.
```

<a id="sym-1292715"></a>

## ADebugCameraController::SetDisplay

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 92 · prototype

```
void ADebugCameraController::SetDisplay(bool bEnabled)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324920)

Комментарий исходника

```
Sets display of debug info and input commands.
```

<a id="sym-1292716"></a>

## ADebugCameraController::IsDisplayEnabled

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 95 · prototype

```
bool ADebugCameraController::IsDisplayEnabled()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324919)

Комментарий исходника

```
Returns whether debug info display is enabled
```

<a id="sym-1292717"></a>

## ADebugCameraController::ToggleFreezeRendering

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 101 · prototype

```
void ADebugCameraController::ToggleFreezeRendering()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324883)

Комментарий исходника

```
function called from key bindings command to save information about
turning on/off FreezeRendering command.
```

<a id="sym-1292718"></a>

## ADebugCameraController::PreProcessInput

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 104 · prototype

```
void ADebugCameraController::PreProcessInput(const float DeltaTime,const bool bGamePaused)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324884)

Комментарий исходника

```
Method called prior to processing input
```

<a id="sym-1292719"></a>

## ADebugCameraController::UpdateRotation

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 110 · prototype

```
void ADebugCameraController::UpdateRotation(float DeltaTime)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324885)

Комментарий исходника

```
Updates the rotation of player, based on ControlRotation after RotationInput has been applied.
This may then be modified by the PlayerCamera, and is passed to Pawn->FaceRotation().
```

<a id="sym-1292720"></a>

## ADebugCameraController::PreProcessInputForOrbit

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 113 · prototype

```
void ADebugCameraController::PreProcessInputForOrbit(const float DeltaTime,const bool bGamePaused)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324886)

Комментарий исходника

```
Pre process input when orbiting
```

<a id="sym-1292721"></a>

## ADebugCameraController::UpdateRotationForOrbit

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 116 · prototype

```
void ADebugCameraController::UpdateRotationForOrbit(float DeltaTime)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324887)

Комментарий исходника

```
Updates the rotation and location of player when orbiting
```

<a id="sym-1292722"></a>

## ADebugCameraController::GetPivotForOrbit

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 119 · prototype

```
bool ADebugCameraController::GetPivotForOrbit(FVector & PivotLocation) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324888)

Комментарий исходника

```
Gets pivot to use when orbiting
```

<a id="sym-1292723"></a>

## ADebugCameraController::ToggleOrbit

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 122 · prototype

```
void ADebugCameraController::ToggleOrbit(bool bOrbitCenter)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324889)

Комментарий исходника

```
Toggles camera orbit
```

<a id="sym-1292724"></a>

## ADebugCameraController::ToggleOrbitCenter

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 125 · prototype

```
void ADebugCameraController::ToggleOrbitCenter()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324890)

Комментарий исходника

```
Toggles camera orbit center
```

<a id="sym-1292725"></a>

## ADebugCameraController::ToggleOrbitHitPoint

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 128 · prototype

```
void ADebugCameraController::ToggleOrbitHitPoint()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324891)

Комментарий исходника

```
Toggles camera orbit hitpoint
```

<a id="sym-1292726"></a>

## ADebugCameraController::EnableDebugBuffers

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 133 · prototype

```
bool ADebugCameraController::EnableDebugBuffers()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324893)

Комментарий исходника

```
Whether buffer visualization option should be enabled
```

<a id="sym-1292727"></a>

## ADebugCameraController::EnableDebugViewmodes

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 136 · prototype

```
bool ADebugCameraController::EnableDebugViewmodes()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324892)

Комментарий исходника

```
Whether cycle viewmode option should be enabled
```

<a id="sym-1292728"></a>

## ADebugCameraController::CycleViewMode

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 139 · prototype

```
void ADebugCameraController::CycleViewMode()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324894)

Комментарий исходника

```
Cycle view mode
```

<a id="sym-1292729"></a>

## ADebugCameraController::ToggleBufferVisualizationOverviewMode

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 142 · prototype

```
void ADebugCameraController::ToggleBufferVisualizationOverviewMode()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324896)

Комментарий исходника

```
Toggle buffer visualization overview
```

<a id="sym-1292730"></a>

## ADebugCameraController::BufferVisualizationMoveUp

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 145 · prototype

```
void ADebugCameraController::BufferVisualizationMoveUp()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324901)

Комментарий исходника

```
Buffer overview move up
```

<a id="sym-1292731"></a>

## ADebugCameraController::BufferVisualizationMoveDown

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 148 · prototype

```
void ADebugCameraController::BufferVisualizationMoveDown()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324902)

Комментарий исходника

```
Buffer overview move down
```

<a id="sym-1292732"></a>

## ADebugCameraController::BufferVisualizationMoveRight

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 151 · prototype

```
void ADebugCameraController::BufferVisualizationMoveRight()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324903)

Комментарий исходника

```
Buffer overview move right
```

<a id="sym-1292733"></a>

## ADebugCameraController::BufferVisualizationMoveLeft

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 154 · prototype

```
void ADebugCameraController::BufferVisualizationMoveLeft()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324904)

Комментарий исходника

```
Buffer overview move left
```

<a id="sym-1292734"></a>

## ADebugCameraController::ConsumeAxisMotion

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 157 · prototype

```
void ADebugCameraController::ConsumeAxisMotion(float Val)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324907)

Комментарий исходника

```
Ignores axis motion
```

<a id="sym-1292735"></a>

## ADebugCameraController::ToggleBufferVisualizationFullMode

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 160 · prototype

```
void ADebugCameraController::ToggleBufferVisualizationFullMode()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324908)

Комментарий исходника

```
Toggle buffer visualization full display
```

<a id="sym-1292736"></a>

## ADebugCameraController::SetBufferVisualizationFullMode

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 163 · prototype

```
void ADebugCameraController::SetBufferVisualizationFullMode(bool bFullMode)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324909)

Комментарий исходника

```
Set buffer visualization full mode
```

<a id="sym-1292737"></a>

## ADebugCameraController::UpdateVisualizeBufferPostProcessing

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 166 · prototype

```
void ADebugCameraController::UpdateVisualizeBufferPostProcessing(FFinalPostProcessSettings & InOutPostProcessingSettings)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324897)

Комментарий исходника

```
Update visualize buffer post processing settings
```

<a id="sym-1292738"></a>

## ADebugCameraController::GetBufferMaterialName

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 169 · prototype

```
FString ADebugCameraController::GetBufferMaterialName(const FString & InBuffer)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324905)

Комментарий исходника

```
Get visualization buffer's material name used by post processing settings
```

<a id="sym-1292739"></a>

## ADebugCameraController::GetSelectedBufferMaterialName

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 172 · prototype

```
FString ADebugCameraController::GetSelectedBufferMaterialName()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324906)

Комментарий исходника

```
Get current visualization buffer's material name
```

<a id="sym-1292740"></a>

## ADebugCameraController::GetSelectedActor

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 185 · prototype

```
AActor * ADebugCameraController::GetSelectedActor() const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324871)

Комментарий исходника

```
Returns the currently selected actor, or null if it is invalid or not set
```

<a id="sym-1292741"></a>

## ADebugCameraController::SetPawnMovementSpeedScale

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 209 · prototype

```
void ADebugCameraController::SetPawnMovementSpeedScale(float NewSpeedScale)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324915)

Комментарий исходника

```
Sets the pawn movement speed scale.
```

<a id="sym-1292742"></a>

## ADebugCameraController::ApplySpeedScale

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 226 · prototype

```
void ADebugCameraController::ApplySpeedScale()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324914)

Комментарий исходника

```
Adjusts movement speed limits based on SpeedScale.
```

<a id="sym-1292743"></a>

## ADebugCameraController::SetupInputComponent

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 227 · prototype

```
void ADebugCameraController::SetupInputComponent()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324866)

<a id="sym-1292744"></a>

## ADebugCameraController::SetupBufferVisualizationOverviewInput

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 230 · prototype

```
void ADebugCameraController::SetupBufferVisualizationOverviewInput()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324867)

Комментарий исходника

```
Sets up or clears input for buffer visualization overview
```

<a id="sym-1292745"></a>

## ADebugCameraController::ReceiveOnActivate

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 239 · prototype

```
void ADebugCameraController::ReceiveOnActivate(class APlayerController * OriginalPC)
```

Явное объявление · строки 239–239

```
239 Объявляет событие ADebugCameraController::ReceiveOnActivate для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1292746"></a>

## ADebugCameraController::OnActivate

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 242 · prototype

```
void ADebugCameraController::OnActivate(class APlayerController * OriginalPC)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324880)

Комментарий исходника

```
Function called on activation debug camera controller
```

<a id="sym-1292747"></a>

## ADebugCameraController::ReceiveOnDeactivate

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 249 · prototype

```
void ADebugCameraController::ReceiveOnDeactivate(class APlayerController * RestoredPC)
```

Явное объявление · строки 249–249

```
249 Объявляет событие ADebugCameraController::ReceiveOnDeactivate для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1292748"></a>

## ADebugCameraController::OnDeactivate

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 252 · prototype

```
void ADebugCameraController::OnDeactivate(class APlayerController * RestoredPC)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324882)

Комментарий исходника

```
Function called on deactivation debug camera controller
```

<a id="sym-1292749"></a>

## ADebugCameraController::UpdateHiddenComponents

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 260 · prototype

```
void ADebugCameraController::UpdateHiddenComponents(const FVector & ViewLocation,TSet<FPrimitiveComponentId> & HiddenComponents)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324875)

Комментарий исходника

```
Builds a list of components that are hidden based upon gameplay

@param ViewLocation the view point to hide/unhide from
@param HiddenComponents the list to add to/remove from
```

<a id="sym-1292750"></a>

## ADebugCameraController::PostInitializeComponents

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 266 · prototype

```
void ADebugCameraController::PostInitializeComponents()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324879)

<a id="sym-1292751"></a>

## ADebugCameraController::ConsoleCommand

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 267 · prototype

```
FString ADebugCameraController::ConsoleCommand(const FString & Command,bool bWriteToLog=true)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324874)

<a id="sym-1292752"></a>

## ADebugCameraController::AddCheats

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 268 · prototype

```
void ADebugCameraController::AddCheats(bool bForce)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324881)

<a id="sym-1292753"></a>

## ADebugCameraController::EndSpectatingState

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 269 · prototype

```
void ADebugCameraController::EndSpectatingState()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324878)

<a id="sym-1292754"></a>

## ADebugCameraController::SpawnSpectatorPawn

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 271 · prototype

```
ASpectatorPawn * ADebugCameraController::SpawnSpectatorPawn()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324876)

Комментарий исходника

```
Custom spawn to spawn a default SpectatorPawn, to use as a spectator and initialize it. By default it is spawned at the PC's current location and rotation.
```

<a id="sym-1292755"></a>

## ADebugCameraController::ReceiveOnActorSelected

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 284 · prototype

```
void ADebugCameraController::ReceiveOnActorSelected(AActor * NewSelectedActor,const FVector & SelectHitLocation,const FVector & SelectHitNormal,const FHitResult & Hit)
```

Явное объявление · строки 284–284

```
284 Объявляет событие ADebugCameraController::ReceiveOnActorSelected для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1292756"></a>

## ADebugCameraController::Select

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 290 · prototype

```
void ADebugCameraController::Select(FHitResult const & Hit)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324872)

Комментарий исходника

```
Called when an actor has been selected with the primary key (e.g. left mouse button).
@param Hit	Info struct for the selection point.
```

<a id="sym-1292757"></a>

## ADebugCameraController::SetSpectatorPawn

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 292 · prototype

```
void ADebugCameraController::SetSpectatorPawn(class ASpectatorPawn * NewSpectatorPawn)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324877)

<a id="sym-1292758"></a>

## ADebugCameraController::GetBufferVisualizationOverviewTargets

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 297 · prototype

```
TArray<FString> ADebugCameraController::GetBufferVisualizationOverviewTargets()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324895)

Комментарий исходника

```
Get buffer visualization overview targets based on console var
```

<a id="sym-1292759"></a>

## ADebugCameraController::GetNextBuffer

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 300 · prototype

```
void ADebugCameraController::GetNextBuffer(const TArray<FString> & OverviewBuffers,int32 Step=1)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324899)

Комментарий исходника

```
Get next buffer
```

<a id="sym-1292760"></a>

## ADebugCameraController::GetNextBuffer

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 303 · prototype

```
void ADebugCameraController::GetNextBuffer(int32 Step=1)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324898)

Комментарий исходника

```
Get next buffer
```

<a id="sym-1292761"></a>

## ADebugCameraController::OnTouchBegin

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 327 · prototype

```
void ADebugCameraController::OnTouchBegin(ETouchIndex::Type FingerIndex,FVector Location)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324868)

<a id="sym-1292762"></a>

## ADebugCameraController::OnTouchEnd

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 328 · prototype

```
void ADebugCameraController::OnTouchEnd(ETouchIndex::Type FingerIndex,FVector Location)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324869)

<a id="sym-1292763"></a>

## ADebugCameraController::OnFingerMove

Source/Runtime/Engine/Classes/Engine/DebugCameraController.h, строка 329 · prototype

```
void ADebugCameraController::OnFingerMove(ETouchIndex::Type FingerIndex,FVector Location)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324870)

<a id="sym-1292764"></a>

## FDebugCameraControllerSettingsViewModeIndex::FDebugCameraControllerSettingsViewModeIndex

Source/Runtime/Engine/Classes/Engine/DebugCameraControllerSettings.h, строка 19 · function

```
GENERATED_USTRUCT_BODY () FDebugCameraControllerSettingsViewModeIndex::FDebugCameraControllerSettingsViewModeIndex()
```

Выполняет присваивание ViewModeIndex из VMI_BrushWireframe. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 19–19

```
19 Записывает в ViewModeIndex значение VMI_BrushWireframe
```

<a id="sym-1292765"></a>

## FDebugCameraControllerSettingsViewModeIndex::FDebugCameraControllerSettingsViewModeIndex

Source/Runtime/Engine/Classes/Engine/DebugCameraControllerSettings.h, строка 20 · function

```
FDebugCameraControllerSettingsViewModeIndex::FDebugCameraControllerSettingsViewModeIndex(EViewModeIndex InViewModeIndex)
```

AST · строки 20–20

```
20 Инициализирует — : ViewModeIndex(InViewModeIndex)
20 Пустое тело функции.
```

<a id="sym-1292766"></a>

## FDebugCameraControllerSettingsViewModeIndex::~FDebugCameraControllerSettingsViewModeIndex

Source/Runtime/Engine/Classes/Engine/DebugCameraControllerSettings.h, строка 22 · prototype

```
FDebugCameraControllerSettingsViewModeIndex::~FDebugCameraControllerSettingsViewModeIndex()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1292767"></a>

## UDebugCameraControllerSettings::PostLoad

Source/Runtime/Engine/Classes/Engine/DebugCameraControllerSettings.h, строка 43 · prototype

```
void UDebugCameraControllerSettings::PostLoad()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324923)

Комментарий исходника

```
UObject interface.
```

<a id="sym-1292768"></a>

## UDebugCameraControllerSettings::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/DebugCameraControllerSettings.h, строка 44 · prototype

```
void UDebugCameraControllerSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324924)

<a id="sym-1292769"></a>

## UDebugCameraControllerSettings::RemoveInvalidViewModes

Source/Runtime/Engine/Classes/Engine/DebugCameraControllerSettings.h, строка 47 · prototype

```
void UDebugCameraControllerSettings::RemoveInvalidViewModes()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324925)

<a id="sym-1292770"></a>

## UDebugCameraControllerSettings::GetCycleViewModes

Source/Runtime/Engine/Classes/Engine/DebugCameraControllerSettings.h, строка 52 · prototype

```
TArray<EViewModeIndex> UDebugCameraControllerSettings::GetCycleViewModes()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324922)

<a id="sym-1292771"></a>

## UDebugCameraControllerSettings::Get

Source/Runtime/Engine/Classes/Engine/DebugCameraControllerSettings.h, строка 54 · function

```
UDebugCameraControllerSettings * UDebugCameraControllerSettings::Get()
```

AST · строки 54–54

```
54 Возвращает CastChecked<UDebugCameraControllerSettings>(UDebugCameraControllerSettings::StaticClass()->GetDefaultObject())
```

<a id="sym-1292772"></a>

## ADebugCameraHUD::DisplayMaterials

Source/Runtime/Engine/Classes/Engine/DebugCameraHUD.h, строка 20 · prototype

```
bool ADebugCameraHUD::DisplayMaterials(float X,float & Y,float DY,class UMeshComponent * MeshComp)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324927)

Комментарий исходника

```
@todo document
```

<a id="sym-1292773"></a>

## ADebugCameraHUD::PostRender

Source/Runtime/Engine/Classes/Engine/DebugCameraHUD.h, строка 23 · prototype

```
void ADebugCameraHUD::PostRender()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324928)

Комментарий исходника

```
~ Begin AActor Interface
```

<a id="sym-1292774"></a>

## FDebugDisplayProperty::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/DebugDisplayProperty.h, строка 21 · prototype

```
FDebugDisplayProperty::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1292775"></a>

## FDebugDisplayProperty::FDebugDisplayProperty

Source/Runtime/Engine/Classes/Engine/DebugDisplayProperty.h, строка 38 · function

```
FDebugDisplayProperty::FDebugDisplayProperty()
```

AST · строки 38–42

```
39 Инициализирует — : Obj(nullptr) , WithinClass(nullptr) , bSpecialProperty(false)
42 Пустое тело функции.
```

<a id="sym-1292776"></a>

## ADecalActor::SetDecalMaterial

Source/Runtime/Engine/Classes/Engine/DecalActor.h, строка 50 · prototype

```
void ADecalActor::SetDecalMaterial(class UMaterialInterface * NewDecalMaterial)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325008)

Комментарий исходника

```
BEGIN DEPRECATED (use component functions now in level script)
```

<a id="sym-1292777"></a>

## ADecalActor::GetDecalMaterial

Source/Runtime/Engine/Classes/Engine/DecalActor.h, строка 52 · prototype

```
class:UMaterialInterface * ADecalActor::GetDecalMaterial() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325009)

<a id="sym-1292778"></a>

## ADecalActor::CreateDynamicMaterialInstance

Source/Runtime/Engine/Classes/Engine/DecalActor.h, строка 54 · prototype

```
class:UMaterialInstanceDynamic * ADecalActor::CreateDynamicMaterialInstance()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325010)

<a id="sym-1292779"></a>

## ADecalActor::PostEditMove

Source/Runtime/Engine/Classes/Engine/DecalActor.h, строка 60 · prototype

```
void ADecalActor::PostEditMove(bool bFinished)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325003)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1292780"></a>

## ADecalActor::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/DecalActor.h, строка 61 · prototype

```
void ADecalActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325004)

<a id="sym-1292781"></a>

## ADecalActor::EditorApplyScale

Source/Runtime/Engine/Classes/Engine/DecalActor.h, строка 65 · prototype

```
void ADecalActor::EditorApplyScale(const FVector & DeltaScale,const FVector * PivotLocation,bool bAltDown,bool bShiftDown,bool bCtrlDown)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325006)

Комментарий исходника

```
~ Begin AActor Interface.
```

<a id="sym-1292782"></a>

## ADecalActor::GetReferencedContentObjects

Source/Runtime/Engine/Classes/Engine/DecalActor.h, строка 66 · prototype

```
bool ADecalActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325007)

<a id="sym-1292783"></a>

## ADecalActor::Serialize

Source/Runtime/Engine/Classes/Engine/DecalActor.h, строка 71 · prototype

```
void ADecalActor::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325011)

<a id="sym-1292784"></a>

## ADecalActor::PostLoad

Source/Runtime/Engine/Classes/Engine/DecalActor.h, строка 72 · prototype

```
void ADecalActor::PostLoad()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325012)

<a id="sym-1292785"></a>

## ADecalActor::GetDecal

Source/Runtime/Engine/Classes/Engine/DecalActor.h, строка 77 · function

```
UDecalComponent * ADecalActor::GetDecal() const
```

AST · строки 77–77

```
77 Возвращает Decal
```

<a id="sym-1292786"></a>

## ADecalActor::GetArrowComponent

Source/Runtime/Engine/Classes/Engine/DecalActor.h, строка 80 · function

```
UArrowComponent * ADecalActor::GetArrowComponent() const
```

AST · строки 80–80

```
80 Возвращает ArrowComponent
```

<a id="sym-1292787"></a>

## ADecalActor::GetSpriteComponent

Source/Runtime/Engine/Classes/Engine/DecalActor.h, строка 82 · function

```
UBillboardComponent * ADecalActor::GetSpriteComponent() const
```

AST · строки 82–82

```
82 Возвращает SpriteComponent
```

<a id="sym-1292788"></a>

## UDemoNetConnection::UDemoNetConnection

Source/Runtime/Engine/Classes/Engine/DemoNetConnection.h, строка 24 · prototype

```
UDemoNetConnection::UDemoNetConnection(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325196)

<a id="sym-1292789"></a>

## UDemoNetConnection::InitConnection

Source/Runtime/Engine/Classes/Engine/DemoNetConnection.h, строка 28 · prototype

```
void UDemoNetConnection::InitConnection(class UNetDriver * InDriver,EConnectionState InState,const FURL & InURL,int32 InConnectionSpeed=0,int32 InMaxPacket=0)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325197)

<a id="sym-1292790"></a>

## UDemoNetConnection::LowLevelGetRemoteAddress

Source/Runtime/Engine/Classes/Engine/DemoNetConnection.h, строка 29 · prototype

```
FString UDemoNetConnection::LowLevelGetRemoteAddress(bool bAppendPort=false)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325198)

<a id="sym-1292791"></a>

## UDemoNetConnection::LowLevelDescribe

Source/Runtime/Engine/Classes/Engine/DemoNetConnection.h, строка 30 · prototype

```
FString UDemoNetConnection::LowLevelDescribe()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325201)

<a id="sym-1292792"></a>

## UDemoNetConnection::LowLevelSend

Source/Runtime/Engine/Classes/Engine/DemoNetConnection.h, строка 31 · prototype

```
void UDemoNetConnection::LowLevelSend(void * Data,int32 CountBits,FOutPacketTraits & Traits)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325199)

<a id="sym-1292793"></a>

## UDemoNetConnection::IsNetReady

Source/Runtime/Engine/Classes/Engine/DemoNetConnection.h, строка 34 · prototype

```
int32 UDemoNetConnection::IsNetReady(bool Saturate)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325202)

<a id="sym-1292794"></a>

## UDemoNetConnection::IsNetReady

Source/Runtime/Engine/Classes/Engine/DemoNetConnection.h, строка 36 · function

```
bool UDemoNetConnection::IsNetReady() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–39

```
38 Возвращает true
```

<a id="sym-1292795"></a>

## UDemoNetConnection::FlushNet

Source/Runtime/Engine/Classes/Engine/DemoNetConnection.h, строка 41 · prototype

```
void UDemoNetConnection::FlushNet(bool bIgnoreSimulation=false)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325203)

<a id="sym-1292796"></a>

## UDemoNetConnection::HandleClientPlayer

Source/Runtime/Engine/Classes/Engine/DemoNetConnection.h, строка 42 · prototype

```
void UDemoNetConnection::HandleClientPlayer(APlayerController * PC,class UNetConnection * NetConnection)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325204)

<a id="sym-1292797"></a>

## UDemoNetConnection::GetRemoteAddr

Source/Runtime/Engine/Classes/Engine/DemoNetConnection.h, строка 43 · prototype

```
TSharedPtr<const FInternetAddr> UDemoNetConnection::GetRemoteAddr()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325205)

<a id="sym-1292798"></a>

## UDemoNetConnection::ClientHasInitializedLevel

Source/Runtime/Engine/Classes/Engine/DemoNetConnection.h, строка 44 · prototype

```
bool UDemoNetConnection::ClientHasInitializedLevel(const ULevel * TestLevel) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325206)

<a id="sym-1292799"></a>

## UDemoNetConnection::CreateReplicatorForNewActorChannel

Source/Runtime/Engine/Classes/Engine/DemoNetConnection.h, строка 45 · prototype

```
TSharedPtr<FObjectReplicator> UDemoNetConnection::CreateReplicatorForNewActorChannel(UObject * Object)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325207)

<a id="sym-1292800"></a>

## UDemoNetConnection::RemoteAddressToString

Source/Runtime/Engine/Classes/Engine/DemoNetConnection.h, строка 46 · function

```
FString UDemoNetConnection::RemoteAddressToString()
```

Возвращает результат TEXT с аргументами "Demo". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает TEXT("Demo")
```

<a id="sym-1292801"></a>

## UDemoNetConnection::NotifyActorNetGUID

Source/Runtime/Engine/Classes/Engine/DemoNetConnection.h, строка 48 · prototype

```
void UDemoNetConnection::NotifyActorNetGUID(UActorChannel * Channel)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325210)

<a id="sym-1292802"></a>

## UDemoNetConnection::NotifyActorChannelCleanedUp

Source/Runtime/Engine/Classes/Engine/DemoNetConnection.h, строка 49 · prototype

```
void UDemoNetConnection::NotifyActorChannelCleanedUp(UActorChannel * Channel,EChannelCloseReason CloseReason)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325211)

<a id="sym-1292803"></a>

## UDemoNetConnection::InitRemoteConnection

Source/Runtime/Engine/Classes/Engine/DemoNetConnection.h, строка 51 · function

```
void UDemoNetConnection::InitRemoteConnection(UNetDriver * InDriver,class FSocket * InSocket,const FURL & InURL,const class FInternetAddr & InRemoteAddr,EConnectionState InState,int32 InMaxPacket=0,int32 InPacketOverhead=0)
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-1292804"></a>

## UDemoNetConnection::InitLocalConnection

Source/Runtime/Engine/Classes/Engine/DemoNetConnection.h, строка 52 · function

```
void UDemoNetConnection::InitLocalConnection(UNetDriver * InDriver,class FSocket * InSocket,const FURL & InURL,EConnectionState InState,int32 InMaxPacket=0,int32 InPacketOverhead=0)
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1292805"></a>

## UDemoNetConnection::Serialize

Source/Runtime/Engine/Classes/Engine/DemoNetConnection.h, строка 56 · prototype

```
void UDemoNetConnection::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325242)

<a id="sym-1292806"></a>

## UDemoNetConnection::GetDriver

Source/Runtime/Engine/Classes/Engine/DemoNetConnection.h, строка 59 · function

```
class:UDemoNetDriver * UDemoNetConnection::GetDriver()
```

AST · строки 59–62

```
61 Возвращает (UDemoNetDriver*)Driver
```

<a id="sym-1292807"></a>

## UDemoNetConnection::GetDriver

Source/Runtime/Engine/Classes/Engine/DemoNetConnection.h, строка 65 · function

```
const class UDemoNetDriver * UDemoNetConnection::GetDriver() const
```

AST · строки 65–68

```
67 Возвращает (UDemoNetDriver*)Driver
```

<a id="sym-1292808"></a>

## UDemoNetConnection::GetOpenChannelMap

Source/Runtime/Engine/Classes/Engine/DemoNetConnection.h, строка 70 · function

```
TMap<FNetworkGUID,UActorChannel * > & UDemoNetConnection::GetOpenChannelMap()
```

Границы Ctags · строки 70–70

```
70 Возвращает OpenChannelMap
```

<a id="sym-1292809"></a>

## UDemoNetConnection::DestroyIgnoredActor

Source/Runtime/Engine/Classes/Engine/DemoNetConnection.h, строка 73 · prototype

```
void UDemoNetConnection::DestroyIgnoredActor(AActor * Actor)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325208)

<a id="sym-1292810"></a>

## UDemoNetConnection::QueueNetStartupActorForRewind

Source/Runtime/Engine/Classes/Engine/DemoNetConnection.h, строка 75 · prototype

```
void UDemoNetConnection::QueueNetStartupActorForRewind(AActor * Actor)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325209)

<a id="sym-1292811"></a>

## UDemoNetConnection::TrackSendForProfiler

Source/Runtime/Engine/Classes/Engine/DemoNetConnection.h, строка 78 · prototype

```
void UDemoNetConnection::TrackSendForProfiler(const void * Data,int32 NumBytes)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325200)

<a id="sym-1292812"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 31 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnGotoTimeMCDelegate)
```

Явное объявление · строки 31–31

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGotoTimeMCDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1292813"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 32 · prototype

```
DECLARE_DELEGATE_OneParam(FOnGotoTimeDelegate,const bool)
```

Явное объявление · строки 32–32

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGotoTimeDelegate,const bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1292814"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 34 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnDemoStartedDelegate,UDemoNetDriver *)
```

Явное объявление · строки 34–34

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDemoStartedDelegate,UDemoNetDriver *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1292815"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 38 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS DECLARE_MULTICAST_DELEGATE_TwoParams(FOnDemoFailedToStartDelegate,UDemoNetDriver *,EDemoPlayFailure::Type)
```

Явное объявление · строки 38–38

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDemoFailedToStartDelegate,UDemoNetDriver *,EDemoPlayFailure::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1292816"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 41 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS DECLARE_MULTICAST_DELEGATE(FOnDemoFinishPlaybackDelegate)
```

Явное объявление · строки 41–41

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDemoFinishPlaybackDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1292817"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 42 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnDemoFinishRecordingDelegate)
```

Явное объявление · строки 42–42

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDemoFinishRecordingDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1292818"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 44 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnPauseChannelsDelegate,const bool)
```

Явное объявление · строки 44–44

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPauseChannelsDelegate,const bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1292819"></a>

## FQueuedReplayTask::FQueuedReplayTask

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 49 · function

```
FQueuedReplayTask::FQueuedReplayTask(UDemoNetDriver * InDriver)
```

AST · строки 49–51

```
49 Инициализирует — : Driver(InDriver)
50 Пустое тело функции.
```

<a id="sym-1292820"></a>

## FQueuedReplayTask::~FQueuedReplayTask

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 53 · prototype

```
FQueuedReplayTask::~FQueuedReplayTask()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1292821"></a>

## FQueuedReplayTask::StartTask

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 55 · prototype

```
void FQueuedReplayTask::StartTask()
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1292822"></a>

## FQueuedReplayTask::Tick

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 56 · prototype

```
bool FQueuedReplayTask::Tick()
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1292823"></a>

## FQueuedReplayTask::GetName

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 57 · prototype

```
FName FQueuedReplayTask::GetName() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1292824"></a>

## FQueuedReplayTask::ShouldPausePlayback

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 58 · function

```
bool FQueuedReplayTask::ShouldPausePlayback() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 58–58

```
58 Возвращает true
```

<a id="sym-1292825"></a>

## FRollbackNetStartupActorInfo::CountBytes

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 83 · function

```
void FRollbackNetStartupActorInfo::CountBytes(FArchive & Ar) const
```

AST · строки 83–105

```
85 Если (FRepState const * const LocalRepState = RepState.Get())
87   Вызывает Ar.CountBytes(sizeof(FRepState), sizeof(FRepState))
88   Вызывает LocalRepState->CountBytes(Ar)
91 Вызывает SubObjRepState.CountBytes(Ar)
92 Перебор — for (const auto& SubObjRepStatePair : SubObjRepState)
94   Вызывает SubObjRepStatePair.Key.CountBytes(Ar)
96   Если (FRepState const * const LocalRepState = SubObjRepStatePair.Value.Get())
98     Объявляет — const SIZE_T SizeOfRepState = sizeof(FRepState);
99     Вызывает Ar.CountBytes(SizeOfRepState, SizeOfRepState)
100     Вызывает LocalRepState->CountBytes(Ar)
104 Вызывает ObjReferences.CountBytes(Ar)
```

<a id="sym-1292826"></a>

## FDemoSavedRepObjectState::FDemoSavedRepObjectState

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 110 · prototype

```
FDemoSavedRepObjectState::FDemoSavedRepObjectState(const TWeakObjectPtr<const UObject> & InObject,const TSharedRef<const FRepLayout> & InRepLayout,FRepStateStaticBuffer && InPropertyData)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325190)

<a id="sym-1292827"></a>

## FDemoSavedRepObjectState::~FDemoSavedRepObjectState

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 115 · prototype

```
FDemoSavedRepObjectState::~FDemoSavedRepObjectState()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325191)

<a id="sym-1292828"></a>

## FDemoSavedRepObjectState::CountBytes

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 121 · function

```
void FDemoSavedRepObjectState::CountBytes(FArchive & Ar) const
```

Передаёт управление PropertyData.CountBytes с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 121–127

```
126 Вызывает PropertyData.CountBytes(Ar)
```

<a id="sym-1292829"></a>

## UDemoNetDriver::UDemoNetDriver

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 156 · prototype

```
UDemoNetDriver::UDemoNetDriver(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325075)

<a id="sym-1292830"></a>

## UDemoNetDriver::UDemoNetDriver

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 157 · prototype

```
UDemoNetDriver::UDemoNetDriver(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325076)

<a id="sym-1292831"></a>

## UDemoNetDriver::~UDemoNetDriver

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 158 · prototype

```
UDemoNetDriver::~UDemoNetDriver()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325077)

<a id="sym-1292832"></a>

## UDemoNetDriver::SetWorld

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 160 · prototype

```
void UDemoNetDriver::SetWorld(class UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325244)

<a id="sym-1292833"></a>

## UDemoNetDriver::GetDemoFrameNum

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 163 · function

```
int32 UDemoNetDriver::GetDemoFrameNum() const
```

AST · строки 163–163

```
163 Возвращает ReplayHelper.DemoFrameNum
```

<a id="sym-1292834"></a>

## UDemoNetDriver::GetChannelsArePaused

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 165 · function

```
bool UDemoNetDriver::GetChannelsArePaused() const
```

AST · строки 165–165

```
165 Возвращает bChannelsArePaused
```

<a id="sym-1292835"></a>

## UDemoNetDriver::GetCurrentLevelIndex

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 167 · function

```
double UDemoNetDriver::GetCurrentLevelIndex() const
```

AST · строки 167–167

```
167 Возвращает ReplayHelper.CurrentLevelIndex
```

<a id="sym-1292836"></a>

## UDemoNetDriver::SetCurrentLevelIndex

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 169 · function

```
void UDemoNetDriver::SetCurrentLevelIndex(int32 Index)
```

Выполняет присваивание ReplayHelper.CurrentLevelIndex из Index. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 169–172

```
171 Записывает в ReplayHelper.CurrentLevelIndex значение Index
```

<a id="sym-1292837"></a>

## UDemoNetDriver::GetSpectatorController

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 174 · function

```
APlayerController * UDemoNetDriver::GetSpectatorController() const
```

AST · строки 174–174

```
174 Возвращает SpectatorController
```

<a id="sym-1292838"></a>

## UDemoNetDriver::GetReplayStreamer

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 185 · function

```
TSharedPtr<class INetworkReplayStreamer> UDemoNetDriver::GetReplayStreamer() const
```

AST · строки 185–185

```
185 Возвращает ReplayStreamer
```

<a id="sym-1292839"></a>

## UDemoNetDriver::GetDemoCurrentTimeInMS

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 187 · function

```
uint32 UDemoNetDriver::GetDemoCurrentTimeInMS() const
```

AST · строки 187–187

```
187 Возвращает (uint32)((double)GetDemoCurrentTime() * 1000)
```

<a id="sym-1292840"></a>

## UDemoNetDriver::GetLastCheckpointTime

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 204 · function

```
double UDemoNetDriver::GetLastCheckpointTime() const
```

AST · строки 204–204

```
204 Возвращает ReplayHelper.LastCheckpointTime
```

<a id="sym-1292841"></a>

## UDemoNetDriver::SetLastCheckpointTime

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 206 · function

```
void UDemoNetDriver::SetLastCheckpointTime(double CheckpointTime)
```

Выполняет присваивание ReplayHelper.LastCheckpointTime из CheckpointTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 206–209

```
208 Записывает в ReplayHelper.LastCheckpointTime значение CheckpointTime
```

<a id="sym-1292842"></a>

## UDemoNetDriver::RespawnNecessaryNetStartupActors

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 211 · prototype

```
void UDemoNetDriver::RespawnNecessaryNetStartupActors(TArray<AActor * > & SpawnedActors,ULevel * Level=nullptr)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325171)

<a id="sym-1292843"></a>

## UDemoNetDriver::RestoreComponentState

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 214 · prototype

```
void UDemoNetDriver::RestoreComponentState(UActorComponent * ActorComp,FRollbackNetStartupActorInfo & RollbackActor)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325170)

<a id="sym-1292844"></a>

## UDemoNetDriver::InitDefaults

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 216 · prototype

```
void UDemoNetDriver::InitDefaults()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325074)

<a id="sym-1292845"></a>

## UDemoNetDriver::LoadCheckpoint

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 218 · prototype

```
bool UDemoNetDriver::LoadCheckpoint(const FGotoResult & GotoResult)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325179)

<a id="sym-1292846"></a>

## UDemoNetDriver::SetPlayingPlaylist

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 226 · function

```
void UDemoNetDriver::SetPlayingPlaylist(TSharedPtr<struct FReplayPlaylistTracker> InPlaylistTracker)
```

Выполняет присваивание PlaylistTracker из InPlaylistTracker. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 226–229

```
228 Записывает в PlaylistTracker значение InPlaylistTracker
```

<a id="sym-1292847"></a>

## UDemoNetDriver::Serialize

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 231 · prototype

```
void UDemoNetDriver::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325241)

<a id="sym-1292848"></a>

## UDemoNetDriver::IsSavingCheckpoint

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 234 · prototype

```
bool UDemoNetDriver::IsSavingCheckpoint() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325182)

Комментарий исходника

```
Returns true if we're in the process of saving a checkpoint.
```

<a id="sym-1292849"></a>

## UDemoNetDriver::IsLoadingCheckpoint

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 235 · function

```
bool UDemoNetDriver::IsLoadingCheckpoint() const
```

AST · строки 235–235

```
235 Возвращает ReplayHelper.bIsLoadingCheckpoint
```

<a id="sym-1292850"></a>

## UDemoNetDriver::IsPlayingClientReplay

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 237 · prototype

```
bool UDemoNetDriver::IsPlayingClientReplay() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325213)

<a id="sym-1292851"></a>

## UDemoNetDriver::IsRecordingMapChanges

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 242 · function

```
bool UDemoNetDriver::IsRecordingMapChanges() const
```

AST · строки 242–242

```
242 Возвращает ReplayHelper.bRecordMapChanges
```

<a id="sym-1292852"></a>

## UDemoNetDriver::RequestCheckpoint

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 244 · prototype

```
void UDemoNetDriver::RequestCheckpoint()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325246)

<a id="sym-1292853"></a>

## UDemoNetDriver::TickFlushInternal

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 308 · prototype

```
void UDemoNetDriver::TickFlushInternal(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325103)

Комментарий исходника

```
Does the actual work of TickFlush, either on the main thread or in a task thread in parallel with Slate.
```

<a id="sym-1292854"></a>

## UDemoNetDriver::GetLastCheckpointTimeInMS

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 311 · function

```
uint32 UDemoNetDriver::GetLastCheckpointTimeInMS() const
```

Возвращает результат ReplayHelper.GetLastCheckpointTimeInMS без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–311

```
311 Возвращает ReplayHelper.GetLastCheckpointTimeInMS()
```

<a id="sym-1292855"></a>

## UDemoNetDriver::TickDemoRecordFrame

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 314 · prototype

```
void UDemoNetDriver::TickDemoRecordFrame(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325131)

Комментарий исходника

```
Called during a normal demoFrame
```

<a id="sym-1292856"></a>

## UDemoNetDriver::InitBase

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 324 · prototype

```
bool UDemoNetDriver::InitBase(bool bInitAsClient,FNetworkNotify * InNotify,const FURL & URL,bool bReuseAddressAndPort,FString & Error)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325084)

<a id="sym-1292857"></a>

## UDemoNetDriver::FinishDestroy

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 325 · prototype

```
void UDemoNetDriver::FinishDestroy()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325085)

<a id="sym-1292858"></a>

## UDemoNetDriver::LowLevelGetNetworkNumber

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 326 · prototype

```
FString UDemoNetDriver::LowLevelGetNetworkNumber()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325086)

<a id="sym-1292859"></a>

## UDemoNetDriver::InitConnect

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 327 · prototype

```
bool UDemoNetDriver::InitConnect(FNetworkNotify * InNotify,const FURL & ConnectURL,FString & Error)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325088)

<a id="sym-1292860"></a>

## UDemoNetDriver::InitListen

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 328 · prototype

```
bool UDemoNetDriver::InitListen(FNetworkNotify * InNotify,FURL & ListenURL,bool bReuseAddressAndPort,FString & Error)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325090)

<a id="sym-1292861"></a>

## UDemoNetDriver::TickFlush

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 329 · prototype

```
void UDemoNetDriver::TickFlush(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325100)

<a id="sym-1292862"></a>

## UDemoNetDriver::PostTickFlush

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 330 · prototype

```
void UDemoNetDriver::PostTickFlush()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325101)

<a id="sym-1292863"></a>

## UDemoNetDriver::TickDispatch

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 331 · prototype

```
void UDemoNetDriver::TickDispatch(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325105)

<a id="sym-1292864"></a>

## UDemoNetDriver::ProcessRemoteFunction

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 332 · prototype

```
void UDemoNetDriver::ProcessRemoteFunction(class AActor * Actor,class UFunction * Function,void * Parameters,struct FOutParmRec * OutParms,struct FFrame * Stack,class UObject * SubObject=nullptr)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325107)

<a id="sym-1292865"></a>

## UDemoNetDriver::IsAvailable

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 333 · function

```
bool UDemoNetDriver::IsAvailable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 333–333

```
333 Возвращает true
```

<a id="sym-1292866"></a>

## UDemoNetDriver::SkipTime

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 334 · prototype

```
void UDemoNetDriver::SkipTime(const float InTimeToSkip)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325150)

<a id="sym-1292867"></a>

## UDemoNetDriver::SkipTimeInternal

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 337 · prototype

```
void UDemoNetDriver::SkipTimeInternal(const float SecondsToSkip,const bool InFastForward,const bool InIsForCheckpoint)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325151)

<a id="sym-1292868"></a>

## UDemoNetDriver::InitConnectInternal

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 339 · prototype

```
bool UDemoNetDriver::InitConnectInternal(FString & Error)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325089)

<a id="sym-1292869"></a>

## UDemoNetDriver::ShouldClientDestroyTearOffActors

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 341 · prototype

```
bool UDemoNetDriver::ShouldClientDestroyTearOffActors() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325108)

<a id="sym-1292870"></a>

## UDemoNetDriver::ShouldSkipRepNotifies

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 342 · prototype

```
bool UDemoNetDriver::ShouldSkipRepNotifies() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325109)

<a id="sym-1292871"></a>

## UDemoNetDriver::ShouldQueueBunchesForActorGUID

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 343 · prototype

```
bool UDemoNetDriver::ShouldQueueBunchesForActorGUID(FNetworkGUID InGUID) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325183)

<a id="sym-1292872"></a>

## UDemoNetDriver::ShouldIgnoreRPCs

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 344 · prototype

```
bool UDemoNetDriver::ShouldIgnoreRPCs() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325184)

<a id="sym-1292873"></a>

## UDemoNetDriver::GetGUIDForActor

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 345 · prototype

```
FNetworkGUID UDemoNetDriver::GetGUIDForActor(const AActor * InActor) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325185)

<a id="sym-1292874"></a>

## UDemoNetDriver::GetActorForGUID

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 346 · prototype

```
AActor * UDemoNetDriver::GetActorForGUID(FNetworkGUID InGUID) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325186)

<a id="sym-1292875"></a>

## UDemoNetDriver::ShouldReceiveRepNotifiesForObject

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 347 · prototype

```
bool UDemoNetDriver::ShouldReceiveRepNotifiesForObject(UObject * Object) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325187)

<a id="sym-1292876"></a>

## UDemoNetDriver::ForceNetUpdate

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 348 · prototype

```
void UDemoNetDriver::ForceNetUpdate(AActor * Actor)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325226)

<a id="sym-1292877"></a>

## UDemoNetDriver::IsServer

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 349 · prototype

```
bool UDemoNetDriver::IsServer() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325098)

<a id="sym-1292878"></a>

## UDemoNetDriver::ShouldReplicateFunction

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 350 · prototype

```
bool UDemoNetDriver::ShouldReplicateFunction(AActor * Actor,UFunction * Function) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325232)

<a id="sym-1292879"></a>

## UDemoNetDriver::ShouldReplicateActor

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 351 · prototype

```
bool UDemoNetDriver::ShouldReplicateActor(AActor * Actor) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325234)

<a id="sym-1292880"></a>

## UDemoNetDriver::ShouldForwardFunction

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 352 · prototype

```
bool UDemoNetDriver::ShouldForwardFunction(AActor * Actor,UFunction * Function,void * Parms) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325245)

<a id="sym-1292881"></a>

## UDemoNetDriver::NotifyActorChannelOpen

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 353 · prototype

```
void UDemoNetDriver::NotifyActorChannelOpen(UActorChannel * Channel,AActor * Actor)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325221)

<a id="sym-1292882"></a>

## UDemoNetDriver::NotifyActorChannelCleanedUp

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 354 · prototype

```
void UDemoNetDriver::NotifyActorChannelCleanedUp(UActorChannel * Channel,EChannelCloseReason CloseReason)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325223)

<a id="sym-1292883"></a>

## UDemoNetDriver::NotifyActorClientDormancyChanged

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 355 · prototype

```
void UDemoNetDriver::NotifyActorClientDormancyChanged(AActor * Actor,ENetDormancy OldDormancyState)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325222)

<a id="sym-1292884"></a>

## UDemoNetDriver::NotifyActorTornOff

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 356 · prototype

```
void UDemoNetDriver::NotifyActorTornOff(AActor * Actor)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325219)

<a id="sym-1292885"></a>

## UDemoNetDriver::ProcessLocalServerPackets

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 358 · function

```
void UDemoNetDriver::ProcessLocalServerPackets()
```

AST · строки 358–358

```
358 Пустое тело функции.
```

<a id="sym-1292886"></a>

## UDemoNetDriver::ProcessLocalClientPackets

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 359 · function

```
void UDemoNetDriver::ProcessLocalClientPackets()
```

AST · строки 359–359

```
359 Пустое тело функции.
```

<a id="sym-1292887"></a>

## UDemoNetDriver::InitDestroyedStartupActors

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 361 · prototype

```
void UDemoNetDriver::InitDestroyedStartupActors()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325216)

<a id="sym-1292888"></a>

## UDemoNetDriver::SetAnalyticsProvider

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 363 · prototype

```
void UDemoNetDriver::SetAnalyticsProvider(TSharedPtr<IAnalyticsProvider> InProvider)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325243)

<a id="sym-1292889"></a>

## UDemoNetDriver::LowLevelSend

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 365 · function

```
void UDemoNetDriver::LowLevelSend(TSharedPtr<const FInternetAddr> Address,void * Data,int32 CountBits,FOutPacketTraits & Traits)
```

AST · строки 365–365

```
365 Пустое тело функции.
```

<a id="sym-1292890"></a>

## UDemoNetDriver::GetSocketSubsystem

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 366 · function

```
class:ISocketSubsystem * UDemoNetDriver::GetSocketSubsystem()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 366–366

```
366 Возвращает nullptr
```

<a id="sym-1292891"></a>

## UDemoNetDriver::DoesSupportEncryption

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 368 · function

```
bool UDemoNetDriver::DoesSupportEncryption() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 368–368

```
368 Возвращает false
```

<a id="sym-1292892"></a>

## UDemoNetDriver::InternalCreateChannelByName

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 371 · prototype

```
UChannel * UDemoNetDriver::InternalCreateChannelByName(const FName & ChName)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325227)

<a id="sym-1292893"></a>

## UDemoNetDriver::ContinueListen

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 375 · prototype

```
bool UDemoNetDriver::ContinueListen(FURL & ListenURL)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325095)

Комментарий исходника

```
Called when we are already recording but have traveled to a new map to start recording again
```

<a id="sym-1292894"></a>

## UDemoNetDriver::GotoTimeInSeconds

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 383 · prototype

```
void UDemoNetDriver::GotoTimeInSeconds(const float TimeInSeconds,const FOnGotoTimeDelegate & InOnGotoTimeDelegate=FOnGotoTimeDelegate ())
```

[Разбор связанной реализации](symbols-1326.md#sym-1325152)

Комментарий исходника

```
Scrubs playback to the given time. 

@param TimeInSeconds
@param InOnGotoTimeDelegate		Delegate to call when finished. Will be called only once at most.
```

<a id="sym-1292895"></a>

## UDemoNetDriver::IsRecording

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 385 · prototype

```
bool UDemoNetDriver::IsRecording() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325096)

<a id="sym-1292896"></a>

## UDemoNetDriver::IsPlaying

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 386 · prototype

```
bool UDemoNetDriver::IsPlaying() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325097)

<a id="sym-1292897"></a>

## UDemoNetDriver::GetDemoTotalTime

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 389 · function

```
float UDemoNetDriver::GetDemoTotalTime() const
```

AST · строки 389–389

```
389 Возвращает ReplayHelper.DemoTotalTime
```

<a id="sym-1292898"></a>

## UDemoNetDriver::SetDemoTotalTime

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 391 · function

```
void UDemoNetDriver::SetDemoTotalTime(float TotalTime)
```

Выполняет присваивание ReplayHelper.DemoTotalTime из TotalTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 391–394

```
393 Записывает в ReplayHelper.DemoTotalTime значение TotalTime
```

<a id="sym-1292899"></a>

## UDemoNetDriver::GetDemoCurrentTime

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 397 · function

```
float UDemoNetDriver::GetDemoCurrentTime() const
```

AST · строки 397–397

```
397 Возвращает ReplayHelper.DemoCurrentTime
```

<a id="sym-1292900"></a>

## UDemoNetDriver::SetDemoCurrentTime

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 399 · function

```
void UDemoNetDriver::SetDemoCurrentTime(float CurrentTime)
```

Выполняет присваивание ReplayHelper.DemoCurrentTime из CurrentTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 399–402

```
401 Записывает в ReplayHelper.DemoCurrentTime значение CurrentTime
```

<a id="sym-1292901"></a>

## UDemoNetDriver::GetDemoURL

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 404 · function

```
FString UDemoNetDriver::GetDemoURL() const
```

Возвращает результат ReplayHelper.DemoURL.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 404–404

```
404 Возвращает ReplayHelper.DemoURL.ToString()
```

<a id="sym-1292902"></a>

## UDemoNetDriver::SetMaxDesiredRecordTimeMS

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 407 · function

```
void UDemoNetDriver::SetMaxDesiredRecordTimeMS(const float InMaxDesiredRecordTimeMS)
```

Выполняет присваивание MaxDesiredRecordTimeMS из InMaxDesiredRecordTimeMS. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 407–407

```
407 Записывает в MaxDesiredRecordTimeMS значение InMaxDesiredRecordTimeMS
```

<a id="sym-1292903"></a>

## UDemoNetDriver::GetMaxDesiredRecordTimeMS

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 409 · function

```
float UDemoNetDriver::GetMaxDesiredRecordTimeMS() const
```

AST · строки 409–409

```
409 Возвращает MaxDesiredRecordTimeMS
```

<a id="sym-1292904"></a>

## UDemoNetDriver::SetViewerOverride

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 412 · function

```
void UDemoNetDriver::SetViewerOverride(APlayerController * const InViewerOverride)
```

Выполняет присваивание ViewerOverride из InViewerOverride. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 412–412

```
412 Записывает в ViewerOverride значение InViewerOverride
```

<a id="sym-1292905"></a>

## UDemoNetDriver::SetActorPrioritizationEnabled

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 415 · function

```
void UDemoNetDriver::SetActorPrioritizationEnabled(const bool bInPrioritizeActors)
```

Выполняет присваивание bPrioritizeActors из bInPrioritizeActors. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 415–415

```
415 Записывает в bPrioritizeActors значение bInPrioritizeActors
```

<a id="sym-1292906"></a>

## UDemoNetDriver::IsActorPrioritizationEnabled

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 417 · function

```
bool UDemoNetDriver::IsActorPrioritizationEnabled() const
```

AST · строки 417–417

```
417 Возвращает bPrioritizeActors
```

<a id="sym-1292907"></a>

## UDemoNetDriver::SetCheckpointSaveMaxMSPerFrame

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 420 · function

```
void UDemoNetDriver::SetCheckpointSaveMaxMSPerFrame(const float InCheckpointSaveMaxMSPerFrame)
```

AST · строки 420–424

```
422 Записывает в CheckpointSaveMaxMSPerFrame значение InCheckpointSaveMaxMSPerFrame
423 Записывает в ReplayHelper.CheckpointSaveMaxMSPerFrame значение InCheckpointSaveMaxMSPerFrame
```

<a id="sym-1292908"></a>

## UDemoNetDriver::TickFlushAsyncEndOfFrame

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 427 · prototype

```
void UDemoNetDriver::TickFlushAsyncEndOfFrame(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325102)

Комментарий исходника

```
Called by a task thread if the engine is doing async end of frame tasks in parallel with Slate.
```

<a id="sym-1292909"></a>

## UDemoNetDriver::GetLevelNameAndTimeList

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 429 · prototype

```
const TArray<FLevelNameAndTime> & UDemoNetDriver::GetLevelNameAndTimeList()
```

Реализация для этой записи пока не установлена.

<a id="sym-1292910"></a>

## UDemoNetDriver::SavePropertyState

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 432 · prototype

```
FDemoSavedPropertyState UDemoNetDriver::SavePropertyState() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325192)

Комментарий исходника

```
Returns the replicated state of every object on a current actor channel. Use the result to compare in DiffReplicatedProperties.
```

<a id="sym-1292911"></a>

## UDemoNetDriver::ComparePropertyState

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 435 · prototype

```
bool UDemoNetDriver::ComparePropertyState(const FDemoSavedPropertyState & State) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325193)

Комментарий исходника

```
Compares the values of replicated properties stored in State with the current values of the object replicators. Logs and returns true if there were any differences.
```

<a id="sym-1292912"></a>

## UDemoNetDriver::IsNetResourceValid

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 439 · function

```
bool UDemoNetDriver::IsNetResourceValid(void)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 439–439

```
439 Возвращает true
```

<a id="sym-1292913"></a>

## UDemoNetDriver::TickDemoRecord

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 441 · prototype

```
void UDemoNetDriver::TickDemoRecord(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325128)

<a id="sym-1292914"></a>

## UDemoNetDriver::PauseChannels

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 442 · prototype

```
void UDemoNetDriver::PauseChannels(const bool bPause)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325138)

<a id="sym-1292915"></a>

## UDemoNetDriver::PauseRecording

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 443 · prototype

```
void UDemoNetDriver::PauseRecording(const bool bInPauseRecording)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325165)

<a id="sym-1292916"></a>

## UDemoNetDriver::IsRecordingPaused

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 444 · prototype

```
bool UDemoNetDriver::IsRecordingPaused() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325166)

<a id="sym-1292917"></a>

## UDemoNetDriver::ConditionallyProcessPlaybackPackets

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 446 · prototype

```
bool UDemoNetDriver::ConditionallyProcessPlaybackPackets()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325144)

<a id="sym-1292918"></a>

## UDemoNetDriver::ProcessAllPlaybackPackets

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 447 · prototype

```
void UDemoNetDriver::ProcessAllPlaybackPackets()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325145)

<a id="sym-1292919"></a>

## UDemoNetDriver::ConditionallyReadDemoFrameIntoPlaybackPackets

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 449 · prototype

```
bool UDemoNetDriver::ConditionallyReadDemoFrameIntoPlaybackPackets(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325142)

<a id="sym-1292920"></a>

## UDemoNetDriver::ProcessPacket

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 451 · prototype

```
bool UDemoNetDriver::ProcessPacket(const uint8 * Data,int32 Count)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325147)

<a id="sym-1292921"></a>

## UDemoNetDriver::ProcessPacket

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 452 · function

```
bool UDemoNetDriver::ProcessPacket(const FPlaybackPacket & PlaybackPacket)
```

AST · строки 452–456

```
454 Возвращает ShouldSkipPlaybackPacket(PlaybackPacket) || ProcessPacket(PlaybackPacket.Data.GetData(), PlaybackPacket.Data.Num())
```

<a id="sym-1292922"></a>

## UDemoNetDriver::WriteDemoFrameFromQueuedDemoPackets

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 458 · prototype

```
void UDemoNetDriver::WriteDemoFrameFromQueuedDemoPackets(FArchive & Ar,TArray<FQueuedDemoPacket> & QueuedPackets,float FrameTime,EWriteDemoFrameFlags Flags)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325148)

<a id="sym-1292923"></a>

## UDemoNetDriver::WritePacket

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 460 · prototype

```
void UDemoNetDriver::WritePacket(FArchive & Ar,uint8 * Data,int32 Count)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325149)

<a id="sym-1292924"></a>

## UDemoNetDriver::TickDemoPlayback

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 462 · prototype

```
void UDemoNetDriver::TickDemoPlayback(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325158)

<a id="sym-1292925"></a>

## UDemoNetDriver::FinalizeFastForward

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 464 · prototype

```
void UDemoNetDriver::FinalizeFastForward(const double StartTime)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325159)

<a id="sym-1292926"></a>

## UDemoNetDriver::SpawnDemoRecSpectator

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 466 · prototype

```
void UDemoNetDriver::SpawnDemoRecSpectator(UNetConnection * Connection,const FURL & ListenURL)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325161)

<a id="sym-1292927"></a>

## UDemoNetDriver::RestoreConnectionPostScrub

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 475 · prototype

```
void UDemoNetDriver::RestoreConnectionPostScrub(APlayerController * PC,UNetConnection * NetConnection)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325194)

Комментарий исходника

```
Restores the given player controller so that it properly points to the given NetConnection
after scrubbing when viewing a replay.

@param PC			The PlayerController to set up the given NetConnection for
@param NetConnection	The NetConnection to be assigned to the player controller.
```

<a id="sym-1292928"></a>

## UDemoNetDriver::SetSpectatorController

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 482 · prototype

```
void UDemoNetDriver::SetSpectatorController(APlayerController * PC)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325195)

Комментарий исходника

```
Sets the main spectator controller to be used and adds them to the spectator control array

@param PC			The PlayerController to set the main controller param to.
```

<a id="sym-1292929"></a>

## UDemoNetDriver::SpawnSplitscreenViewer

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 494 · prototype

```
bool UDemoNetDriver::SpawnSplitscreenViewer(ULocalPlayer * NewPlayer,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325162)

Комментарий исходника

```
Creates a new splitscreen replay viewer.

@param NewPlayer		The LocalPlayer in control of this new viewer
@param InWorld		The world to spawn the new viewer in.

@return If the viewer was able to be created or not.
```

<a id="sym-1292930"></a>

## UDemoNetDriver::RemoveSplitscreenViewer

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 504 · prototype

```
bool UDemoNetDriver::RemoveSplitscreenViewer(APlayerController * RemovePlayer,bool bMarkOwnerForDeletion=false)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325163)

Комментарий исходника

```
Removes a splitscreen demo viewer and cleans up its connection.

@param RemovePlayer		The PlayerController to remove from the replay system
@param bMarkOwnerForDeletion		If this function should handle deleting the given player as well.

@return If the player was successfully removed from the replay.
```

<a id="sym-1292931"></a>

## UDemoNetDriver::CleanUpSplitscreenConnections

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 522 · prototype

```
int32 UDemoNetDriver::CleanUpSplitscreenConnections(bool bDeleteOwner)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325164)

Комментарий исходника

```
Removes all child connections for splitscreen viewers.
This should be done before the ClientConnections or ServerConnection
variables change or during most travel scenarios.

@param bDeleteOwner	If the connections should delete the owning actor to the connection

@return The number of splitscreen connections cleaned up.
```

<a id="sym-1292932"></a>

## UDemoNetDriver::ResetDemoState

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 526 · prototype

```
void UDemoNetDriver::ResetDemoState()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325087)

<a id="sym-1292933"></a>

## UDemoNetDriver::JumpToEndOfLiveReplay

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 527 · prototype

```
void UDemoNetDriver::JumpToEndOfLiveReplay()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325153)

<a id="sym-1292934"></a>

## UDemoNetDriver::AddEvent

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 528 · prototype

```
void UDemoNetDriver::AddEvent(const FString & Group,const FString & Meta,const TArray<uint8> & Data)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325112)

<a id="sym-1292935"></a>

## UDemoNetDriver::AddOrUpdateEvent

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 529 · prototype

```
void UDemoNetDriver::AddOrUpdateEvent(const FString & EventName,const FString & Group,const FString & Meta,const TArray<uint8> & Data)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325113)

<a id="sym-1292936"></a>

## UDemoNetDriver::EnumerateEvents

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 531 · prototype

```
void UDemoNetDriver::EnumerateEvents(const FString & Group,const FEnumerateEventsCallback & Delegate)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325114)

<a id="sym-1292937"></a>

## UDemoNetDriver::EnumerateEventsForActiveReplay

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 535 · prototype

```
void UDemoNetDriver::EnumerateEventsForActiveReplay(const FString & Group,const FEnumerateEventsCallback & Delegate)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325116)

Комментарий исходника

```
In most cases, this is desirable over EnumerateEvents because it will explicitly use ActiveReplayName
instead of letting the streamer decide.
```

<a id="sym-1292938"></a>

## UDemoNetDriver::EnumerateEventsForActiveReplay

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 536 · prototype

```
void UDemoNetDriver::EnumerateEventsForActiveReplay(const FString & Group,const int32 UserIndex,const FEnumerateEventsCallback & Delegate)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325117)

<a id="sym-1292939"></a>

## UDemoNetDriver::RequestEventData

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 538 · prototype

```
void UDemoNetDriver::RequestEventData(const FString & EventID,const FRequestEventDataCallback & Delegate)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325115)

<a id="sym-1292940"></a>

## UDemoNetDriver::RequestEventDataForActiveReplay

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 542 · prototype

```
void UDemoNetDriver::RequestEventDataForActiveReplay(const FString & EventID,const FRequestEventDataCallback & Delegate)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325118)

Комментарий исходника

```
In most cases, this is desirable over RequestEventData because it will explicitly use ActiveReplayName
instead of letting the streamer decide.
```

<a id="sym-1292941"></a>

## UDemoNetDriver::RequestEventDataForActiveReplay

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 543 · prototype

```
void UDemoNetDriver::RequestEventDataForActiveReplay(const FString & EventID,const int32 UserIndex,const FRequestEventDataCallback & Delegate)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325119)

<a id="sym-1292942"></a>

## UDemoNetDriver::RequestEventGroupDataForActiveReplay

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 546 · prototype

```
void UDemoNetDriver::RequestEventGroupDataForActiveReplay(const FString & Group,const FRequestEventGroupDataCallback & Delegate)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325120)

Комментарий исходника

```
Retrieve data for all events matching the requested group, and call the passed in delegate on completion.
```

<a id="sym-1292943"></a>

## UDemoNetDriver::RequestEventGroupDataForActiveReplay

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 547 · prototype

```
void UDemoNetDriver::RequestEventGroupDataForActiveReplay(const FString & Group,const int32 UserIndex,const FRequestEventGroupDataCallback & Delegate)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325121)

<a id="sym-1292944"></a>

## UDemoNetDriver::IsFastForwarding

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 549 · function

```
bool UDemoNetDriver::IsFastForwarding() const
```

AST · строки 549–549

```
549 Возвращает bIsFastForwarding
```

<a id="sym-1292945"></a>

## UDemoNetDriver::IsFinalizingFastForward

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 550 · function

```
bool UDemoNetDriver::IsFinalizingFastForward() const
```

AST · строки 550–550

```
550 Возвращает bIsFinalizingFastForward
```

<a id="sym-1292946"></a>

## UDemoNetDriver::IsRestoringStartupActors

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 551 · function

```
bool UDemoNetDriver::IsRestoringStartupActors() const
```

AST · строки 551–551

```
551 Возвращает bIsRestoringStartupActors
```

<a id="sym-1292947"></a>

## UDemoNetDriver::GetExternalDataArrayForObject

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 553 · prototype

```
FReplayExternalDataArray * UDemoNetDriver::GetExternalDataArrayForObject(UObject * Object)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325168)

<a id="sym-1292948"></a>

## UDemoNetDriver::SetExternalDataForObject

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 555 · prototype

```
bool UDemoNetDriver::SetExternalDataForObject(UObject * OwningObject,const uint8 * Src,const int32 NumBits)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325169)

<a id="sym-1292949"></a>

## UDemoNetDriver::ReadDemoFrameIntoPlaybackPackets

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 557 · prototype

```
bool UDemoNetDriver::ReadDemoFrameIntoPlaybackPackets(FArchive & Ar,TArray<FPlaybackPacket> & Packets,const bool bForLevelFastForward,float * OutTime)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325139)

<a id="sym-1292950"></a>

## UDemoNetDriver::ReadDemoFrameIntoPlaybackPackets

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 558 · function

```
bool UDemoNetDriver::ReadDemoFrameIntoPlaybackPackets(FArchive & Ar)
```

Возвращает результат ReadDemoFrameIntoPlaybackPackets с аргументами Ar, PlaybackPackets, false, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 558–558

```
558 Возвращает ReadDemoFrameIntoPlaybackPackets(Ar, PlaybackPackets, false, nullptr)
```

<a id="sym-1292951"></a>

## UDemoNetDriver::AddUserToReplay

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 565 · prototype

```
void UDemoNetDriver::AddUserToReplay(const FString & UserString)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325154)

Комментарий исходника

```
Adds a join-in-progress user to the set of users associated with the currently recording replay (if any)

@param UserString a string that uniquely identifies the user, usually their FUniqueNetId
```

<a id="sym-1292952"></a>

## UDemoNetDriver::StopDemo

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 567 · prototype

```
void UDemoNetDriver::StopDemo()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325110)

<a id="sym-1292953"></a>

## UDemoNetDriver::ReplayStreamingReady

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 569 · prototype

```
void UDemoNetDriver::ReplayStreamingReady(const FStartStreamingResult & Result)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325167)

<a id="sym-1292954"></a>

## UDemoNetDriver::AddReplayTask

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 571 · prototype

```
void UDemoNetDriver::AddReplayTask(FQueuedReplayTask * NewTask)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325078)

<a id="sym-1292955"></a>

## UDemoNetDriver::IsAnyTaskPending

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 572 · prototype

```
bool UDemoNetDriver::IsAnyTaskPending() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325079)

<a id="sym-1292956"></a>

## UDemoNetDriver::ClearReplayTasks

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 573 · prototype

```
void UDemoNetDriver::ClearReplayTasks()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325080)

<a id="sym-1292957"></a>

## UDemoNetDriver::ProcessReplayTasks

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 574 · prototype

```
bool UDemoNetDriver::ProcessReplayTasks()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325081)

<a id="sym-1292958"></a>

## UDemoNetDriver::IsNamedTaskInQueue

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 575 · prototype

```
bool UDemoNetDriver::IsNamedTaskInQueue(const FName & Name) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325082)

<a id="sym-1292959"></a>

## UDemoNetDriver::GetNextQueuedTaskName

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 576 · prototype

```
FName UDemoNetDriver::GetNextQueuedTaskName() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325083)

<a id="sym-1292960"></a>

## UDemoNetDriver::AddNonQueuedActorForScrubbing

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 579 · prototype

```
void UDemoNetDriver::AddNonQueuedActorForScrubbing(AActor const * Actor)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325188)

Комментарий исходника

```
If a channel is associated with Actor, adds the channel's GUID to the list of GUIDs excluded from queuing bunches during scrubbing.
```

<a id="sym-1292961"></a>

## UDemoNetDriver::AddNonQueuedGUIDForScrubbing

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 581 · prototype

```
void UDemoNetDriver::AddNonQueuedGUIDForScrubbing(FNetworkGUID InGUID)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325189)

Комментарий исходника

```
Adds the channel's GUID to the list of GUIDs excluded from queuing bunches during scrubbing.
```

<a id="sym-1292962"></a>

## UDemoNetDriver::IsLevelInitializedForActor

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 583 · prototype

```
bool UDemoNetDriver::IsLevelInitializedForActor(const AActor * InActor,const UNetConnection * InConnection) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325212)

<a id="sym-1292963"></a>

## UDemoNetDriver::NotifyGotoTimeFinished

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 586 · prototype

```
void UDemoNetDriver::NotifyGotoTimeFinished(bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325214)

Комментарий исходника

```
Called when a "go to time" operation is completed.
```

<a id="sym-1292964"></a>

## UDemoNetDriver::NotifyActorDestroyed

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 588 · prototype

```
void UDemoNetDriver::NotifyActorDestroyed(AActor * ThisActor,bool IsSeamlessTravel=false,EChannelCloseReason CloseReason=EChannelCloseReason::Destroyed)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325218)

<a id="sym-1292965"></a>

## UDemoNetDriver::NotifyActorLevelUnloaded

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 589 · prototype

```
void UDemoNetDriver::NotifyActorLevelUnloaded(AActor * Actor)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325224)

<a id="sym-1292966"></a>

## UDemoNetDriver::NotifyStreamingLevelUnload

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 590 · prototype

```
void UDemoNetDriver::NotifyStreamingLevelUnload(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325091)

<a id="sym-1292967"></a>

## UDemoNetDriver::QueueNetStartupActorForRollbackViaDeletion

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 593 · prototype

```
void UDemoNetDriver::QueueNetStartupActorForRollbackViaDeletion(AActor * Actor)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325225)

Комментарий исходника

```
Call this function during playback to track net startup actors that need a hard reset when scrubbing, which is done by destroying and then re-spawning
```

<a id="sym-1292968"></a>

## UDemoNetDriver::OnSeamlessTravelStartDuringRecording

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 596 · prototype

```
void UDemoNetDriver::OnSeamlessTravelStartDuringRecording(const FString & LevelName)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325215)

Комментарий исходника

```
Called when seamless travel begins when recording a replay.
```

<a id="sym-1292969"></a>

## UDemoNetDriver::GetDemoSessionID

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 599 · function

```
const FString & UDemoNetDriver::GetDemoSessionID() const
```

Границы Ctags · строки 599–599

```
599 Возвращает DemoSessionID
```

<a id="sym-1292970"></a>

## UDemoNetDriver::ShouldTickFlushAsyncEndOfFrame

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 602 · prototype

```
bool UDemoNetDriver::ShouldTickFlushAsyncEndOfFrame() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325099)

Комментарий исходника

```
Returns true if TickFlush can be called in parallel with the Slate tick.
```

<a id="sym-1292971"></a>

## UDemoNetDriver::HasLevelStreamingFixes

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 605 · function

```
bool UDemoNetDriver::HasLevelStreamingFixes() const
```

Возвращает результат ReplayHelper.HasLevelStreamingFixes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 605–608

```
607 Возвращает ReplayHelper.HasLevelStreamingFixes()
```

<a id="sym-1292972"></a>

## UDemoNetDriver::HasDeltaCheckpoints

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 611 · function

```
bool UDemoNetDriver::HasDeltaCheckpoints() const
```

Возвращает результат ReplayHelper.HasDeltaCheckpoints без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 611–614

```
613 Возвращает ReplayHelper.HasDeltaCheckpoints()
```

<a id="sym-1292973"></a>

## UDemoNetDriver::HasGameSpecificFrameData

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 617 · function

```
bool UDemoNetDriver::HasGameSpecificFrameData() const
```

Возвращает результат ReplayHelper.HasGameSpecificFrameData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 617–620

```
619 Возвращает ReplayHelper.HasGameSpecificFrameData()
```

<a id="sym-1292974"></a>

## UDemoNetDriver::GetActiveReplayName

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 626 · function

```
const FString & UDemoNetDriver::GetActiveReplayName() const
```

Границы Ctags · строки 626–629

```
628 Возвращает ReplayHelper.ActiveReplayName
```

<a id="sym-1292975"></a>

## UDemoNetDriver::GetPlaybackDemoChangelist

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 631 · function

```
uint32 UDemoNetDriver::GetPlaybackDemoChangelist() const
```

Возвращает результат ReplayHelper.PlaybackDemoHeader.EngineVersion.GetChangelist без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 631–631

```
631 Возвращает ReplayHelper.PlaybackDemoHeader.EngineVersion.GetChangelist()
```

<a id="sym-1292976"></a>

## UDemoNetDriver::GetPlaybackDemoVersion

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 634 · function

```
uint32 UDemoNetDriver::GetPlaybackDemoVersion() const
```

Текст тела в диапазоне Ctags · строки 634–639

```
636 Строка реализации — PRAGMA_DISABLE_DEPRECATION_WARNINGS
637 Возвращает — return ReplayHelper.PlaybackDemoHeader.Version;
638 Строка реализации — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1292977"></a>

## UDemoNetDriver::GetPlaybackReplayVersion

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 641 · function

```
FReplayCustomVersion::Type UDemoNetDriver::GetPlaybackReplayVersion() const
```

Возвращает результат ReplayHelper.GetPlaybackReplayVersion без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 641–641

```
641 Возвращает ReplayHelper.GetPlaybackReplayVersion()
```

<a id="sym-1292978"></a>

## UDemoNetDriver::GetPlaybackEngineNetworkProtocolVersion

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 643 · function

```
uint32 UDemoNetDriver::GetPlaybackEngineNetworkProtocolVersion() const
```

Возвращает результат ReplayHelper.PlaybackDemoHeader.GetCustomVersion с аргументами FEngineNetworkCustomVersion::Guid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 643–643

```
643 Возвращает ReplayHelper.PlaybackDemoHeader.GetCustomVersion(FEngineNetworkCustomVersion::Guid)
```

<a id="sym-1292979"></a>

## UDemoNetDriver::GetPlaybackGameNetworkProtocolVersion

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 644 · function

```
uint32 UDemoNetDriver::GetPlaybackGameNetworkProtocolVersion() const
```

Возвращает результат ReplayHelper.PlaybackDemoHeader.GetCustomVersion с аргументами FGameNetworkCustomVersion::Guid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 644–644

```
644 Возвращает ReplayHelper.PlaybackDemoHeader.GetCustomVersion(FGameNetworkCustomVersion::Guid)
```

<a id="sym-1292980"></a>

## UDemoNetDriver::GetPlaybackCustomVersionVersion

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 646 · function

```
uint32 UDemoNetDriver::GetPlaybackCustomVersionVersion(const FGuid & VersionGuid) const
```

Возвращает результат ReplayHelper.PlaybackDemoHeader.GetCustomVersion с аргументами VersionGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 646–646

```
646 Возвращает ReplayHelper.PlaybackDemoHeader.GetCustomVersion(VersionGuid)
```

<a id="sym-1292981"></a>

## UDemoNetDriver::GetDemoPath

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 648 · prototype

```
FString UDemoNetDriver::GetDemoPath() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325231)

<a id="sym-1292982"></a>

## UDemoNetDriver::BuildSortedLevelPriorityOnLevels

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 662 · prototype

```
void UDemoNetDriver::BuildSortedLevelPriorityOnLevels(const TArray<FDemoActorPriority> & PrioritizedActorList,TArray<FLevelnterval> & OutLevelIntervals)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325129)

<a id="sym-1292983"></a>

## UDemoNetDriver::OnRefreshHeaderCompletePrivate

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 665 · prototype

```
void UDemoNetDriver::OnRefreshHeaderCompletePrivate(const FDownloadHeaderResult & Result,int32 LevelIndex)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325141)

Комментарий исходника

```
Called when the downloading header request from the replay streamer completes.
```

<a id="sym-1292984"></a>

## UDemoNetDriver::CleanupOutstandingRewindActors

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 667 · prototype

```
void UDemoNetDriver::CleanupOutstandingRewindActors()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325220)

<a id="sym-1292985"></a>

## UDemoNetDriver::ShouldSkipPlaybackPacket

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 680 · prototype

```
bool UDemoNetDriver::ShouldSkipPlaybackPacket(const FPlaybackPacket & Packet)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325143)

Комментарий исходника

```
Determines whether or not a packet should be skipped, based on it's level association.
```

<a id="sym-1292986"></a>

## UDemoNetDriver::ReplicatePrioritizedActors

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 692 · prototype

```
bool UDemoNetDriver::ReplicatePrioritizedActors(const FDemoActorPriority * ActorsToReplicate,uint32 Count,class FRepActorsParams & Params)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325137)

Комментарий исходника

```
Replicates the given prioritized actors, so their packets can be captured for recording.
This should be used for normal frame recording.
@see ReplicateCheckpointActor for recording during checkpoints.

@param ToReplicate	The actors to replicate.
@param Params		Implementation specific params necessary to replicate the actor.

@return True if there is time remaining to replicate more actors. False otherwise.
```

<a id="sym-1292987"></a>

## UDemoNetDriver::ReplicatePrioritizedActor

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 693 · prototype

```
bool UDemoNetDriver::ReplicatePrioritizedActor(const FActorPriority & ActorPriority,class FRepActorsParams & Params)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325136)

<a id="sym-1292988"></a>

## UDemoNetDriver::PrepFastForwardLevels

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 698 · prototype

```
void UDemoNetDriver::PrepFastForwardLevels()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325172)

Комментарий исходника

```
Manages basic setup of newly visible levels, and queuing a FastForward task if necessary.
```

<a id="sym-1292989"></a>

## UDemoNetDriver::FastForwardLevels

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 701 · prototype

```
bool UDemoNetDriver::FastForwardLevels(const FGotoResult & GotoResult)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325174)

Комментарий исходника

```
Performs the logic for actually fast-forwarding a level.
```

<a id="sym-1292990"></a>

## UDemoNetDriver::OnPostLoadMapWithWorld

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 703 · prototype

```
void UDemoNetDriver::OnPostLoadMapWithWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325092)

<a id="sym-1292991"></a>

## UDemoNetDriver::DiffActorProperties

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 706 · prototype

```
void UDemoNetDriver::DiffActorProperties(UActorChannel * const ActorChannel)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325093)

Комментарий исходника

```
Diff Actor plus it's Components and Subobjects from given ActorChannel
```

<a id="sym-1292992"></a>

## UDemoNetDriver::OnActorPreDestroy

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 709 · prototype

```
void UDemoNetDriver::OnActorPreDestroy(AActor * DestroyedActor)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325217)

Комментарий исходника

```
Callback sent just before an actor has destroy called on itself.
```

<a id="sym-1292993"></a>

## UDemoNetDriver::ProcessSeamlessTravel

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 715 · prototype

```
void UDemoNetDriver::ProcessSeamlessTravel(int32 LevelIndex)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325140)

<a id="sym-1292994"></a>

## UDemoNetDriver::DemoReplicateActor

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 717 · prototype

```
bool UDemoNetDriver::DemoReplicateActor(AActor * Actor,UNetConnection * Connection,bool bMustReplicate)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325111)

<a id="sym-1292995"></a>

## UDemoNetDriver::NotifyDemoPlaybackFailure

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 721 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UDemoNetDriver::NotifyDemoPlaybackFailure(EDemoPlayFailure::Type FailureType)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325228)

<a id="sym-1292996"></a>

## UDemoNetDriver::NotifyDemoPlaybackError

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 724 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UDemoNetDriver::NotifyDemoPlaybackError(const UE::Net::TNetResult<EReplayResult> & Result)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325229)

<a id="sym-1292997"></a>

## UDemoNetDriver::NotifyDemoRecordFailure

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 725 · prototype

```
void UDemoNetDriver::NotifyDemoRecordFailure(const UE::Net::TNetResult<EReplayResult> & Result)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325230)

<a id="sym-1292998"></a>

## UDemoNetDriver::AdjustConsiderTime

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 740 · prototype

```
void UDemoNetDriver::AdjustConsiderTime(const float ReplicatedPercent)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325235)

<a id="sym-1292999"></a>

## UDemoNetDriver::ProcessFastForwardPackets

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 742 · prototype

```
bool UDemoNetDriver::ProcessFastForwardPackets(TArrayView<FPlaybackPacket> Packets,const TSet<int32> & LevelIndices)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325173)

<a id="sym-1293000"></a>

## UDemoNetDriver::ProcessPlaybackPackets

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 743 · prototype

```
void UDemoNetDriver::ProcessPlaybackPackets(TArrayView<FPlaybackPacket> Packets)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325146)

