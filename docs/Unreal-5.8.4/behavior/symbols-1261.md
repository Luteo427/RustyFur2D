# Записи 1260001–1261000

[По модулям](README.md) · [Предыдущий том](symbols-1260.md) · [Следующий том](symbols-1262.md)

<a id="sym-1260001"></a>

## FReferenceCollector::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2923 · prototype

```
void FReferenceCollector::AddReferencedObjects(TObjectPtr<const UScriptStruct> & ScriptStruct,void * Instance,const UObject * ReferencingObject=nullptr,const FProperty * ReferencingProperty=nullptr)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248433)

<a id="sym-1260002"></a>

## FReferenceCollector::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2924 · prototype

```
void FReferenceCollector::AddReferencedObjects(TWeakObjectPtr<const UScriptStruct> & ScriptStruct,void * Instance,const UObject * ReferencingObject=nullptr,const FProperty * ReferencingProperty=nullptr)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248432)

<a id="sym-1260003"></a>

## FReferenceCollector::AddPropertyReferences

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2927 · prototype

```
void FReferenceCollector::AddPropertyReferences(const UStruct * Struct,void * Instance,const UObject * ReferencingObject=nullptr)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248455)

Комментарий исходника

```
Adds all strong property references from a struct instance, but not the struct itself. Skips AddStructReferencedObjects.
```

<a id="sym-1260004"></a>

## FReferenceCollector::AddPropertyReferencesWithStructARO

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2930 · prototype

```
void FReferenceCollector::AddPropertyReferencesWithStructARO(const UScriptStruct * Struct,void * Instance,const UObject * ReferencingObject=nullptr)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248456)

Комментарий исходника

```
Same as AddPropertyReferences but also calls AddStructReferencedObjects on Struct and all nested structs
```

<a id="sym-1260005"></a>

## FReferenceCollector::AddPropertyReferencesWithStructARO

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2933 · prototype

```
void FReferenceCollector::AddPropertyReferencesWithStructARO(const UClass * Class,void * Instance,const UObject * ReferencingObject=nullptr)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248457)

Комментарий исходника

```
Same as AddPropertyReferences but also calls AddStructReferencedObjects on all nested structs
```

<a id="sym-1260006"></a>

## FReferenceCollector::AddPropertyReferencesLimitedToObjectProperties

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2936 · prototype

```
void FReferenceCollector::AddPropertyReferencesLimitedToObjectProperties(const UStruct * Struct,void * Instance,const UObject * ReferencingObject=nullptr)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248458)

Комментарий исходника

```
Internal use only. Same as AddPropertyReferences but skips field path and interface properties. Might get removed.
```

<a id="sym-1260007"></a>

## FReferenceCollector::NeedsPropertyReferencer

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2944 · function

```
bool FReferenceCollector::NeedsPropertyReferencer() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2944–2944

```
2944 Возвращает true
```

<a id="sym-1260008"></a>

## FReferenceCollector::IsIgnoringArchetypeRef

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2949 · prototype

```
bool FReferenceCollector::IsIgnoringArchetypeRef() const
```

Явное объявление · строки 2949–2949

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1260009"></a>

## FReferenceCollector::IsIgnoringTransient

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2953 · prototype

```
bool FReferenceCollector::IsIgnoringTransient() const
```

Явное объявление · строки 2953–2953

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1260010"></a>

## FReferenceCollector::AllowEliminatingReferences

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2957 · function

```
void FReferenceCollector::AllowEliminatingReferences(bool bAllow)
```

AST · строки 2957–2957

```
2957 Пустое тело функции.
```

<a id="sym-1260011"></a>

## FReferenceCollector::SetSerializedProperty

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2963 · function

```
void FReferenceCollector::SetSerializedProperty(class FProperty * Inproperty)
```

AST · строки 2963–2963

```
2963 Пустое тело функции.
```

<a id="sym-1260012"></a>

## FReferenceCollector::GetSerializedProperty

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2967 · function

```
class:FProperty * FReferenceCollector::GetSerializedProperty() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 2967–2967

```
2967 Возвращает nullptr
```

<a id="sym-1260013"></a>

## FReferenceCollector::MarkWeakObjectReferenceForClearing

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2972 · function

```
bool FReferenceCollector::MarkWeakObjectReferenceForClearing(UObject ** WeakReference,UObject * ReferenceOwner)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2972–2972

```
2972 Возвращает false
```

<a id="sym-1260014"></a>

## FReferenceCollector::SetIsProcessingNativeReferences

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2976 · function

```
void FReferenceCollector::SetIsProcessingNativeReferences(bool bIsNative)
```

AST · строки 2976–2976

```
2976 Пустое тело функции.
```

<a id="sym-1260015"></a>

## FReferenceCollector::IsProcessingNativeReferences

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2980 · function

```
bool FReferenceCollector::IsProcessingNativeReferences() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2980–2980

```
2980 Возвращает true
```

<a id="sym-1260016"></a>

## FReferenceCollector::NeedsInitialReferences

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2983 · function

```
bool FReferenceCollector::NeedsInitialReferences() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2983–2983

```
2983 Возвращает true
```

<a id="sym-1260017"></a>

## FReferenceCollector::GetVerySlowReferenceCollectorArchive

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 2990 · function

```
FReferenceCollectorArchive & FReferenceCollector::GetVerySlowReferenceCollectorArchive()
```

Границы Ctags · строки 2990–2997

```
2992 Если (!DefaultReferenceCollectorArchive)
2994   Вызывает CreateVerySlowReferenceCollectorArchive()
2996 Возвращает *DefaultReferenceCollectorArchive
```

<a id="sym-1260018"></a>

## FReferenceCollector::AROPrivate::AddReferencedObject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3003 · function

```
void FReferenceCollector::AROPrivate::AddReferencedObject(FReferenceCollector & Coll,UObjectType * & Object,const UObject * ReferencingObject=nullptr,const FProperty * ReferencingProperty=nullptr)
```

AST · строки 3003–3010

```
3009 Вызывает Coll.HandleObjectReference(*(UObject**)&Object, ReferencingObject, ReferencingProperty)
```

<a id="sym-1260019"></a>

## FReferenceCollector::AROPrivate::AddReferencedObject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3013 · function

```
void FReferenceCollector::AROPrivate::AddReferencedObject(FReferenceCollector & Coll,const UObjectType * & Object,const UObject * ReferencingObject=nullptr,const FProperty * ReferencingProperty=nullptr)
```

AST · строки 3013–3022

```
3021 Вызывает Coll.HandleObjectReference(*(UObject**)const_cast<UObjectType**>(&Object), ReferencingObject, ReferencingProperty)
```

<a id="sym-1260020"></a>

## FReferenceCollector::AROPrivate::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3025 · function

```
void FReferenceCollector::AROPrivate::AddReferencedObjects(FReferenceCollector & Coll,TArray<UObjectType * > & ObjectArray,const UObject * ReferencingObject=nullptr,const FProperty * ReferencingProperty=nullptr)
```

AST · строки 3025–3033

```
3030 Операция — static_assert(sizeof(UObjectType) > 0, "AddReferencedObjects: Elements must be pointers to a fully-defined type");
3031 Операция — static_assert(TPointerIsConvertibleFromTo<UObjectType, const UObjectBase>::Value, "AddReferencedObjects: Elements must be pointers to a type derived from UObject");
3032 Вызывает Coll.HandleObjectReferences(reinterpret_cast<UObject**>(ObjectArray.GetData()), ObjectArray.Num(), ReferencingObject, ReferencingProperty)
```

<a id="sym-1260021"></a>

## FReferenceCollector::AROPrivate::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3043 · function

```
void FReferenceCollector::AROPrivate::AddReferencedObjects(FReferenceCollector & Coll,TArray<const UObjectType * > & ObjectArray,const UObject * ReferencingObject=nullptr,const FProperty * ReferencingProperty=nullptr)
```

AST · строки 3043–3051

```
3048 Операция — static_assert(sizeof(UObjectType) > 0, "AddReferencedObjects: Elements must be pointers to a fully-defined type");
3049 Операция — static_assert(TPointerIsConvertibleFromTo<UObjectType, const UObjectBase>::Value, "AddReferencedObjects: Elements must be pointers to a type derived from UObject");
3050 Вызывает Coll.HandleObjectReferences(reinterpret_cast<UObject**>(const_cast<UObjectType**>(ObjectArray.GetData())), ObjectArray.Num(), ReferencingObject, ReferencingProperty)
```

<a id="sym-1260022"></a>

## FReferenceCollector::AROPrivate::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3054 · function

```
void FReferenceCollector::AROPrivate::AddReferencedObjects(FReferenceCollector & Coll,TSet<UObjectType * > & ObjectSet,const UObject * ReferencingObject=nullptr,const FProperty * ReferencingProperty=nullptr)
```

AST · строки 3054–3065

```
3059 Операция — static_assert(sizeof(UObjectType) > 0, "AddReferencedObjects: Elements must be pointers to a fully-defined type");
3060 Операция — static_assert(TPointerIsConvertibleFromTo<UObjectType, const UObjectBase>::Value, "AddReferencedObjects: Elements must be pointers to a type derived from UObject");
3061 Перебор — for (auto& Object : ObjectSet)
3063   Вызывает Coll.HandleObjectReference(*(UObject**)&Object, ReferencingObject, ReferencingProperty)
```

<a id="sym-1260023"></a>

## FReferenceCollector::AROPrivate::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3068 · function

```
void FReferenceCollector::AROPrivate::AddReferencedObjects(FReferenceCollector & Coll,TMapBase<KeyType *,ValueType,Allocator,KeyFuncs> & Map,const UObject * ReferencingObject=nullptr,const FProperty * ReferencingProperty=nullptr)
```

AST · строки 3068–3079

```
3073 Операция — static_assert(sizeof(KeyType) > 0, "AddReferencedObjects: Keys must be pointers to a fully-defined type");
3074 Операция — static_assert(TPointerIsConvertibleFromTo<KeyType, const UObjectBase>::Value, "AddReferencedObjects: Keys must be pointers to a type derived from UObject");
3075 Перебор — for (auto& It : Map)
3077   Вызывает Coll.HandleObjectReference(*(UObject**)&It.Key, ReferencingObject, ReferencingProperty)
```

<a id="sym-1260024"></a>

## FReferenceCollector::AROPrivate::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3082 · function

```
void FReferenceCollector::AROPrivate::AddReferencedObjects(FReferenceCollector & Coll,TMapBase<KeyType,ValueType *,Allocator,KeyFuncs> & Map,const UObject * ReferencingObject=nullptr,const FProperty * ReferencingProperty=nullptr)
```

AST · строки 3082–3093

```
3087 Операция — static_assert(sizeof(ValueType) > 0, "AddReferencedObjects: Values must be pointers to a fully-defined type");
3088 Операция — static_assert(TPointerIsConvertibleFromTo<ValueType, const UObjectBase>::Value, "AddReferencedObjects: Values must be pointers to a type derived from UObject");
3089 Перебор — for (auto& It : Map)
3091   Вызывает Coll.HandleObjectReference(*(UObject**)&It.Value, ReferencingObject, ReferencingProperty)
```

<a id="sym-1260025"></a>

## FReferenceCollector::AROPrivate::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3096 · function

```
void FReferenceCollector::AROPrivate::AddReferencedObjects(FReferenceCollector & Coll,TMapBase<KeyType *,ValueType *,Allocator,KeyFuncs> & Map,const UObject * ReferencingObject=nullptr,const FProperty * ReferencingProperty=nullptr)
```

AST · строки 3096–3107

```
3098 Операция — static_assert(sizeof(KeyType) > 0, "AddReferencedObjects: Keys must be pointers to a fully-defined type");
3099 Операция — static_assert(sizeof(ValueType) > 0, "AddReferencedObjects: Values must be pointers to a fully-defined type");
3100 Операция — static_assert(TPointerIsConvertibleFromTo<KeyType, const UObjectBase>::Value, "AddReferencedObjects: Keys must be pointers to a type derived from UObject");
3101 Операция — static_assert(TPointerIsConvertibleFromTo<ValueType, const UObjectBase>::Value, "AddReferencedObjects: Values must be pointers to a type derived from UObject");
3102 Перебор — for (auto& It : Map)
3104   Вызывает Coll.HandleObjectReference(*(UObject**)&It.Key, ReferencingObject, ReferencingProperty)
3105   Вызывает Coll.HandleObjectReference(*(UObject**)&It.Value, ReferencingObject, ReferencingProperty)
```

<a id="sym-1260026"></a>

## FReferenceCollector::AROPrivate::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3109 · prototype

```
void FReferenceCollector::AROPrivate::AddReferencedObjects(FReferenceCollector & Coll,const UScriptStruct * & ScriptStruct,void * Instance,const UObject * ReferencingObject=nullptr,const FProperty * ReferencingProperty=nullptr)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248435)

<a id="sym-1260027"></a>

## FReferenceCollector::HandleObjectReference

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3122 · prototype

```
void FReferenceCollector::HandleObjectReference(UObject * & InObject,const UObject * InReferencingObject,const FProperty * InReferencingProperty)
```

Явное объявление · строки 3122–3122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1260028"></a>

## FReferenceCollector::HandleObjectReferences

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3132 · function

```
void FReferenceCollector::HandleObjectReferences(UObject ** InObjects,const int32 ObjectNum,const UObject * InReferencingObject,const FProperty * InReferencingProperty)
```

AST · строки 3132–3139

```
3134 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < ObjectNum; ++ObjectIndex)
3136   Объявляет — UObject*& Object = InObjects[ObjectIndex];
3137   Вызывает HandleObjectReference(Object, InReferencingObject, InReferencingProperty)
```

<a id="sym-1260029"></a>

## FReferenceCollector::HandleObjectReferences

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3149 · prototype

```
void FReferenceCollector::HandleObjectReferences(FObjectPtr * InObjects,const int32 ObjectNum,const UObject * InReferencingObject,const FProperty * InReferencingProperty)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248436)

Комментарий исходника

```
Handle multiple object references. Called by AddReferencedObjects.
DEFAULT IMPLEMENTATION IS SLOW as it calls HandleObjectReference multiple times. In order to optimize it, provide your own implementation.

@param Object Referenced object.
@param ReferencingObject Referencing object (if available).
@param ReferencingProperty Referencing property (if available).
```

<a id="sym-1260030"></a>

## FReferenceCollector::HandleVCellReference

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3159 · function

```
void FReferenceCollector::HandleVCellReference(Verse::VCell * InCell,const UObject * InReferencingObject,const FProperty * InReferencingProperty)
```

AST · строки 3159–3162

```
3160 Пустое тело функции.
```

<a id="sym-1260031"></a>

## FReferenceCollector::CreateVerySlowReferenceCollectorArchive

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3167 · prototype

```
void FReferenceCollector::CreateVerySlowReferenceCollectorArchive()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248459)

Комментарий исходника

```
Creates the proxy archive that uses serialization to add objects to this collector
```

<a id="sym-1260032"></a>

## FReferenceCollector::AddStableReferenceSetFwd

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3172 · prototype

```
void FReferenceCollector::AddStableReferenceSetFwd(TSet<FObjectPtr> * Objects)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248503)

<a id="sym-1260033"></a>

## FReferenceCollector::AddStableReferenceArrayFwd

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3173 · prototype

```
void FReferenceCollector::AddStableReferenceArrayFwd(TArray<FObjectPtr> * Objects)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248504)

<a id="sym-1260034"></a>

## FReferenceCollector::AddStableReferenceFwd

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3174 · prototype

```
void FReferenceCollector::AddStableReferenceFwd(FObjectPtr * Object)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248505)

<a id="sym-1260035"></a>

## FReferenceFinder::FReferenceFinder

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3197 · prototype

```
FReferenceFinder::FReferenceFinder(TArray<UObject * > & InObjectArray,UObject * InOuter=nullptr,bool bInRequireDirectOuter=true,bool bInShouldIgnoreArchetype=false,bool bInSerializeRecursively=false,bool bInShouldIgnoreTransient=false)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243532)

Комментарий исходника

```
Constructor

@param InObjectArray Array to add object references to
@param	InOuter					value for LimitOuter
@param	bInRequireDirectOuter	value for bRequireDirectOuter
@param	bShouldIgnoreArchetype	whether to disable serialization of ObjectArchetype references
@param	bInSerializeRecursively	only applicable when LimitOuter != nullptr && bRequireDirectOuter==true;
								serializes each object encountered looking for subobjects of referenced
								objects that have LimitOuter for their Outer (i.e. nested subobjects/components)
@param	bShouldIgnoreTransient	true to skip serialization of transient properties
```

<a id="sym-1260036"></a>

## FReferenceFinder::~FReferenceFinder

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3199 · prototype

```
FReferenceFinder::~FReferenceFinder()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243533)

<a id="sym-1260037"></a>

## FReferenceFinder::FindReferences

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3207 · prototype

```
void FReferenceFinder::FindReferences(UObject * Object,UObject * ReferencingObject=nullptr,FProperty * ReferencingProperty=nullptr)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243534)

Комментарий исходника

```
Finds all objects referenced by Object.

@param Object Object which references are to be found.
@param ReferencingObject object that's referencing the current object.
@param ReferencingProperty property the current object is being referenced through.
```

<a id="sym-1260038"></a>

## FReferenceFinder::HandleObjectReference

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3210 · prototype

```
void FReferenceFinder::HandleObjectReference(UObject * & Object,const UObject * ReferencingObject,const FProperty * InReferencingProperty)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243535)

Комментарий исходника

```
FReferenceCollector interface.
```

<a id="sym-1260039"></a>

## FReferenceFinder::IsIgnoringArchetypeRef

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3211 · function

```
bool FReferenceFinder::IsIgnoringArchetypeRef() const
```

AST · строки 3211–3211

```
3211 Возвращает bShouldIgnoreArchetype
```

<a id="sym-1260040"></a>

## FReferenceFinder::IsIgnoringTransient

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3212 · function

```
bool FReferenceFinder::IsIgnoringTransient() const
```

AST · строки 3212–3212

```
3212 Возвращает bShouldIgnoreTransient
```

<a id="sym-1260041"></a>

## FReferenceFinder::SetSerializedProperty

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3213 · function

```
void FReferenceFinder::SetSerializedProperty(class FProperty * Inproperty)
```

Выполняет присваивание SerializedProperty из Inproperty. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3213–3216

```
3215 Записывает в SerializedProperty значение Inproperty
```

<a id="sym-1260042"></a>

## FReferenceFinder::GetSerializedProperty

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3217 · function

```
class:FProperty * FReferenceFinder::GetSerializedProperty() const
```

AST · строки 3217–3220

```
3219 Возвращает SerializedProperty
```

<a id="sym-1260043"></a>

## FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3293 · prototype

```
FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnObjectPropertyChanged,UObject *,struct FPropertyChangedEvent &)
```

Явное объявление · строки 3293–3293

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnObjectPropertyChanged,UObject *,struct FPropertyChangedEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1260044"></a>

## FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3297 · prototype

```
FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPreObjectPropertyChanged,UObject *,const class FEditPropertyChain &)
```

Явное объявление · строки 3297–3297

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPreObjectPropertyChanged,UObject *,const class FEditPropertyChain &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1260045"></a>

## FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3301 · prototype

```
FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPostObjectPropertyChanged,UObject *,const struct FPropertyChangedChainEvent &)
```

Явное объявление · строки 3301–3301

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPostObjectPropertyChanged,UObject *,const struct FPropertyChangedChainEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1260046"></a>

## FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3305 · prototype

```
FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnObjectModified,UObject *)
```

Явное объявление · строки 3305–3305

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnObjectModified,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1260047"></a>

## FCoreUObjectDelegates::BroadcastOnObjectModified

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3312 · function

```
void FCoreUObjectDelegates::BroadcastOnObjectModified(UObject * Object)
```

AST · строки 3312–3319

```
3314 Если (OnObjectModified.IsBound() && !ObjectsModifiedThisFrame.Contains(Object))
3316   Вызывает ObjectsModifiedThisFrame.Add(Object)
3317   Вызывает OnObjectModified.Broadcast(Object)
```

<a id="sym-1260048"></a>

## FCoreUObjectDelegates::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3321 · prototype

```
FCoreUObjectDelegates::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams(FOnObjectRenamed,UObject *,UObject *,FName)
```

[Одноимённые определения макроса](macros.md#macro-378)

<a id="sym-1260049"></a>

## FCoreUObjectDelegates::BroadcastOnObjectRenamed

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3329 · function

```
void FCoreUObjectDelegates::BroadcastOnObjectRenamed(UObject * Object,UObject * OldOuter,FName OldName)
```

Передаёт управление OnObjectRenamed.Broadcast с аргументами Object, OldOuter, OldName. Сам вызов записан как отдельная инструкция.

AST · строки 3329–3332

```
3331 Вызывает OnObjectRenamed.Broadcast(Object, OldOuter, OldName)
```

<a id="sym-1260050"></a>

## FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3335 · prototype

```
FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnObjectTransacted,UObject *,const class FTransactionObjectEvent &)
```

Явное объявление · строки 3335–3335

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnObjectTransacted,UObject *,const class FTransactionObjectEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1260051"></a>

## FCoreUObjectDelegates::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3344 · prototype

```
FCoreUObjectDelegates::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnObjectsReplaced,const FReplacementObjectMap &)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-1260052"></a>

## FCoreUObjectDelegates::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3352 · prototype

```
FCoreUObjectDelegates::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnObjectsReinstanced,const FReplacementObjectMap &)
```

[Одноимённые определения макроса](macros.md#macro-377)

Комментарий исходника

```
Called when UObjects have been re-instanced to allow others a chance to fix their references
Note that this is called after references to replacement objects are fixed up in other objects (i.e. all object
references should be self-consistent).
```

<a id="sym-1260053"></a>

## FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3358 · prototype

```
FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnVerseDeadReferences,const TSet<UClass * > &,const TSet<UObject * > &,const TSet<UObject * > &)
```

Явное объявление · строки 3358–3358

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVerseDeadReferences,const TSet<UClass * > &,const TSet<UObject * > &,const TSet<UObject * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1260054"></a>

## FCoreUObjectDelegates::DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3366 · prototype

```
FCoreUObjectDelegates::DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FOnObjectPostCDOCompiled,UObject *,const FObjectPostCDOCompiledContext &)
```

[Одноимённые определения макроса](macros.md#macro-379)

Комментарий исходника

```
Called after the Blueprint compiler has finished generating the Class Default Object (CDO) for a class. This can only happen in the editor.
This is called when the CDO and its associated class structure have been fully generated and populated, and allows the assignment of cached/derived data,
eg) caching the name/count of properties of a certain type, or inspecting the properties on the class and using their meta-data and CDO default values to derive game data.
```

<a id="sym-1260055"></a>

## FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3370 · prototype

```
FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnObjectPreSave,UObject *,FObjectPreSaveContext)
```

Явное объявление · строки 3370–3370

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnObjectPreSave,UObject *,FObjectPreSaveContext). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1260056"></a>

## FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3374 · prototype

```
FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnAssetLoaded,UObject *)
```

Явное объявление · строки 3374–3374

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAssetLoaded,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1260057"></a>

## FCoreUObjectDelegates::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3377 · prototype

```
FCoreUObjectDelegates::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnObjectConstructed,UObject *)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-1260058"></a>

## FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3385 · prototype

```
FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnEndLoadPackage,const FEndLoadPackageContext &)
```

Явное объявление · строки 3385–3385

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEndLoadPackage,const FEndLoadPackageContext &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1260059"></a>

## FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3392 · prototype

```
FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPackageLoadCompleted,UPackage *)
```

Явное объявление · строки 3392–3392

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPackageLoadCompleted,UPackage *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1260060"></a>

## FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3396 · prototype

```
FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnHotfixableAssetLoaded,UObject *)
```

Явное объявление · строки 3396–3396

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnHotfixableAssetLoaded,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1260061"></a>

## FCoreUObjectDelegates::RegisterHotfixableAssetClass

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3404 · prototype

```
void FCoreUObjectDelegates::RegisterHotfixableAssetClass(UClass * Class)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248254)

Комментарий исходника

```
Registers a class whose instances should trigger OnHotfixableAssetLoaded when loaded.
Only the exact class is matched; derived and parent classes are not included.
Register each concrete class separately. Reference-counted to support multiple callers.
```

<a id="sym-1260062"></a>

## FCoreUObjectDelegates::UnregisterHotfixableAssetClass

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3408 · prototype

```
void FCoreUObjectDelegates::UnregisterHotfixableAssetClass(UClass * Class)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248255)

Комментарий исходника

```
Unregisters a previously registered hotfixable class. Only affects the exact class passed.
```

<a id="sym-1260063"></a>

## FCoreUObjectDelegates::IsHotfixableAssetClass

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3410 · prototype

```
bool FCoreUObjectDelegates::IsHotfixableAssetClass(UClass * Class)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248256)

Комментарий исходника

```
Returns whether the exact class (not parents or subclasses) is registered as hotfixable.
```

<a id="sym-1260064"></a>

## FCoreUObjectDelegates::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3413 · prototype

```
FCoreUObjectDelegates::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams(FOnPostInitSparseClassData,UClass *,UScriptStruct *,void *)
```

[Одноимённые определения макроса](macros.md#macro-378)

Комментарий исходника

```
Called when new sparse class data has been created (and the base data initialized) for the given class
```

<a id="sym-1260065"></a>

## FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3417 · prototype

```
FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPackageReloaded,EPackageReloadPhase,FPackageReloadedEvent *)
```

Явное объявление · строки 3417–3417

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPackageReloaded,EPackageReloadPhase,FPackageReloadedEvent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1260066"></a>

## FCoreUObjectDelegates::DECLARE_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3421 · prototype

```
FCoreUObjectDelegates::DECLARE_DELEGATE_OneParam(FNetworkFileRequestPackageReload,const TArray<FString> &)
```

Явное объявление · строки 3421–3421

```
Объявляет одноадресный делегат. Аргументы объявления — (FNetworkFileRequestPackageReload,const TArray<FString> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1260067"></a>

## FCoreUObjectDelegates::DECLARE_DELEGATE_RetVal_ThreeParams

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3425 · prototype

```
FCoreUObjectDelegates::DECLARE_DELEGATE_RetVal_ThreeParams(bool,FIsPackageOKToSaveDelegate,UPackage *,const FString &,FOutputDevice *)
```

Явное объявление · строки 3425–3425

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsPackageOKToSaveDelegate,UPackage *,const FString &,FOutputDevice *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1260068"></a>

## FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3429 · prototype

```
FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FReloadAddedClassesDelegate,const TArray<UClass * > &)
```

Явное объявление · строки 3429–3429

```
Объявляет многоадресный делегат. Аргументы объявления — (FReloadAddedClassesDelegate,const TArray<UClass * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1260069"></a>

## FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3433 · prototype

```
FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE(FReloadReinstancingCompleteDelegate)
```

Явное объявление · строки 3433–3433

```
Объявляет многоадресный делегат. Аргументы объявления — (FReloadReinstancingCompleteDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1260070"></a>

## FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3437 · prototype

```
FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FReloadCompleteDelegate,EReloadCompleteReason)
```

Явное объявление · строки 3437–3437

```
Объявляет многоадресный делегат. Аргументы объявления — (FReloadCompleteDelegate,EReloadCompleteReason). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1260071"></a>

## FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3455 · prototype

```
FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FCompiledInUObjectsRegisteredDelegate,FName,ECompiledInUObjectsRegisteredStatus Status)
```

Явное объявление · строки 3455–3455

```
Объявляет многоадресный делегат. Аргументы объявления — (FCompiledInUObjectsRegisteredDelegate,FName,ECompiledInUObjectsRegisteredStatus Status). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1260072"></a>

## FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3459 · prototype

```
FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FCompiledInUObjectsRemovedDelegate,TConstArrayView<UPackage * >)
```

Явное объявление · строки 3459–3459

```
Объявляет многоадресный делегат. Аргументы объявления — (FCompiledInUObjectsRemovedDelegate,TConstArrayView<UPackage * >). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1260073"></a>

## FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3463 · prototype

```
FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FPreLoadMapDelegate,const FString &)
```

Явное объявление · строки 3463–3463

```
Объявляет многоадресный делегат. Аргументы объявления — (FPreLoadMapDelegate,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1260074"></a>

## FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3467 · prototype

```
FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FPreLoadMapWithContextDelegate,const FWorldContext &,const FString &)
```

Явное объявление · строки 3467–3467

```
Объявляет многоадресный делегат. Аргументы объявления — (FPreLoadMapWithContextDelegate,const FWorldContext &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1260075"></a>

## FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3471 · prototype

```
FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FPostLoadMapDelegate,UWorld *)
```

Явное объявление · строки 3471–3471

```
Объявляет многоадресный делегат. Аргументы объявления — (FPostLoadMapDelegate,UWorld *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1260076"></a>

## FCoreUObjectDelegates::GetPreGarbageCollectDelegate

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3478 · prototype

```
FSimpleMulticastDelegate & FCoreUObjectDelegates::GetPreGarbageCollectDelegate()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248257)

Комментарий исходника

```
Called before garbage collection, before the GC lock is acquired.
```

<a id="sym-1260077"></a>

## FCoreUObjectDelegates::GetGarbageCollectStartedDelegate

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3481 · prototype

```
FSimpleMulticastDelegate & FCoreUObjectDelegates::GetGarbageCollectStartedDelegate()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248258)

Комментарий исходника

```
Called at the very beginning of garbage collection, once the GC lock is held.
```

<a id="sym-1260078"></a>

## FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3484 · prototype

```
FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_ThreeParams(FTraceExternalRootsForReachabilityAnalysisDelegate,FGarbageCollectionTracer &,EObjectFlags,bool)
```

Явное объявление · строки 3484–3484

```
Объявляет многоадресный делегат. Аргументы объявления — (FTraceExternalRootsForReachabilityAnalysisDelegate,FGarbageCollectionTracer &,EObjectFlags,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1260079"></a>

## FCoreUObjectDelegates::GetPostGarbageCollect

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3490 · prototype

```
FSimpleMulticastDelegate & FCoreUObjectDelegates::GetPostGarbageCollect()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248259)

Комментарий исходника

```
Called after garbage collection (before purge phase if incremental purge is enabled and after purge phase if incremental purge is disabled)
```

<a id="sym-1260080"></a>

## FCoreUObjectDelegates::GetPostPurgeGarbageDelegate

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3493 · prototype

```
FSimpleMulticastDelegate & FCoreUObjectDelegates::GetPostPurgeGarbageDelegate()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248260)

Комментарий исходника

```
Called after purging unreachable objects during garbage collection
```

<a id="sym-1260081"></a>

## FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3497 · prototype

```
FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnReportGarbageReferencers,TConstArrayView<struct FGarbageReferenceInfo>)
```

Явное объявление · строки 3497–3497

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnReportGarbageReferencers,TConstArrayView<struct FGarbageReferenceInfo>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1260082"></a>

## FCoreUObjectDelegates::GetGarbageCollectReportGarbageReferencers

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3498 · prototype

```
FOnReportGarbageReferencers & FCoreUObjectDelegates::GetGarbageCollectReportGarbageReferencers()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248261)

<a id="sym-1260083"></a>

## FCoreUObjectDelegates::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3511 · prototype

```
FCoreUObjectDelegates::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnLoadObjectsOnTop,const FString &)
```

Явное объявление · строки 3511–3511

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnLoadObjectsOnTop,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1260084"></a>

## FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3515 · prototype

```
FCoreUObjectDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FPackageCreatedForLoad,class UPackage *)
```

Явное объявление · строки 3515–3515

```
Объявляет многоадресный делегат. Аргументы объявления — (FPackageCreatedForLoad,class UPackage *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1260085"></a>

## FCoreUObjectDelegates::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3519 · prototype

```
FCoreUObjectDelegates::DECLARE_DELEGATE_RetVal_OneParam(FPrimaryAssetId,FGetPrimaryAssetIdForObject,const UObject *)
```

Явное объявление · строки 3519–3519

```
Объявляет одноадресный делегат. Аргументы объявления — (FPrimaryAssetId,FGetPrimaryAssetIdForObject,const UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1260086"></a>

## FCoreUObjectDelegates::DECLARE_DELEGATE_RetVal_TwoParams

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3523 · prototype

```
FCoreUObjectDelegates::DECLARE_DELEGATE_RetVal_TwoParams(bool,FShouldCookPackageForPlatform,const UPackage *,const ITargetPlatform *)
```

Явное объявление · строки 3523–3523

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FShouldCookPackageForPlatform,const UPackage *,const ITargetPlatform *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1260087"></a>

## GetFallbackStruct

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3537 · prototype

```
UScriptStruct * GetFallbackStruct()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248473)

Комментарий исходника

```
A struct used as stub for deleted ones.
```

<a id="sym-1260088"></a>

## GetAllowNativeComponentClassOverrides

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3540 · prototype

```
bool GetAllowNativeComponentClassOverrides()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248235)

Комментарий исходника

```
Utility accessor for whether we are running with component class overrides enabled
```

<a id="sym-1260089"></a>

## UE::FAssetLog::FAssetLog

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3548 · function

```
UE::FAssetLog::FAssetLog(const TCHAR * InPath UE_LIFETIMEBOUND)
```

AST · строки 3548–3548

```
3548 Инициализирует — : Path(InPath)
3548 Пустое тело функции.
```

<a id="sym-1260090"></a>

## UE::FAssetLog::FAssetLog

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3549 · function

```
UE::FAssetLog::FAssetLog(const FPackagePath & InPath UE_LIFETIMEBOUND)
```

AST · строки 3549–3549

```
3549 Инициализирует — : PackagePath(&InPath)
3549 Пустое тело функции.
```

<a id="sym-1260091"></a>

## UE::FAssetLog::FAssetLog

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3550 · function

```
UE::FAssetLog::FAssetLog(const UObject * InObject UE_LIFETIMEBOUND)
```

AST · строки 3550–3550

```
3550 Инициализирует — : Object(InObject)
3550 Пустое тело функции.
```

<a id="sym-1260092"></a>

## UE::SerializeForLog

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3552 · function

```
void UE::SerializeForLog(FCbWriter & Writer,const FAssetLog & AssetLog)
```

Передаёт управление AssetLog.SerializeForLog с аргументами Writer. Сам вызов записан как отдельная инструкция.

AST · строки 3552–3552

```
3552 Вызывает AssetLog.SerializeForLog(Writer)
```

<a id="sym-1260093"></a>

## UE::FAssetLog::SerializeForLog

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3555 · prototype

```
void UE::FAssetLog::SerializeForLog(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-1249.md#sym-1248477)

<a id="sym-1260094"></a>

## UE::Core::Private::RecordAssetLog

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3565 · prototype

```
void UE::Core::Private::RecordAssetLog(const FName & CategoryName,ELogVerbosity::Type Verbosity,const FAssetLog & AssetLog,const FString & Message,const ANSICHAR * File,int32 Line)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248479)

<a id="sym-1260095"></a>

## FAssetMsg::FormatPathForAssetLog

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3581 · prototype

```
FString FAssetMsg::FormatPathForAssetLog(const TCHAR * Path)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248480)

Комментарий исходника

```
Formats a path for the UE_ASSET_LOG macro
```

<a id="sym-1260096"></a>

## FAssetMsg::FormatPathForAssetLog

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3584 · prototype

```
FString FAssetMsg::FormatPathForAssetLog(const FPackagePath & Path)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248481)

Комментарий исходника

```
Formats a path for the UE_ASSET_LOG macro
```

<a id="sym-1260097"></a>

## FAssetMsg::FormatPathForAssetLog

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3587 · prototype

```
FString FAssetMsg::FormatPathForAssetLog(const UObject * Object)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248482)

Комментарий исходника

```
If possible, finds a path to the underlying asset for the provided object and formats it for the UE_ASSET_LOG macro
```

<a id="sym-1260098"></a>

## FAssetMsg::GetAssetLogString

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3589 · prototype

```
FString FAssetMsg::GetAssetLogString(const TCHAR * Path,const FString & Message)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248483)

<a id="sym-1260099"></a>

## FAssetMsg::GetAssetLogString

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3590 · prototype

```
FString FAssetMsg::GetAssetLogString(const FPackagePath & Path,const FString & Message)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248484)

<a id="sym-1260100"></a>

## FAssetMsg::GetAssetLogString

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3591 · prototype

```
FString FAssetMsg::GetAssetLogString(const UObject * Object,const FString & Message)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248485)

<a id="sym-1260101"></a>

## IsEditorOnlyObject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3652 · prototype

```
bool IsEditorOnlyObject(const UObject * InObject,bool bCheckRecursive=true)
```

Комментарий исходника

```
Returns if true if the object is editor-only:
- it's a package marked as PKG_EditorOnly or inside one
or
- IsEditorOnly returns true
or
- if bCheckMarks is true, if it has the EditorOnly object mark
or 
- if bCheckRecursive is true, if its class, super struct, outer, or archetypes are editor only
```

<a id="sym-1260102"></a>

## IsEditorOnlyObject

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3653 · prototype

```
bool IsEditorOnlyObject(const UObject * InObject,bool bCheckRecursive,TFunctionRef<UE::SavePackageUtilities::EEditorOnlyObjectResult (const UObject * Object)> LookupInCache,TFunctionRef<void (const UObject * Object,bool bEditorOnly)> AddToCache)
```

Реализация для этой записи пока не установлена.

<a id="sym-1260103"></a>

## UECodeGen_Private::ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 3726 · prototype

```
UECodeGen_Private::ENUM_CLASS_FLAGS(EPropertyGenFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1260104"></a>

## UECodeGen_Private::ConstructUFunction

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 4065 · prototype

```
void UECodeGen_Private::ConstructUFunction(UFunction ** SingletonPtr,const FFunctionParams & Params)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248490)

<a id="sym-1260105"></a>

## UECodeGen_Private::ConstructUDelegateFunction

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 4066 · prototype

```
void UECodeGen_Private::ConstructUDelegateFunction(UFunction ** SingletonPtr,const FDelegateFunctionParams & Params)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248492)

<a id="sym-1260106"></a>

## UECodeGen_Private::ConstructUSparseDelegateFunction

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 4067 · prototype

```
void UECodeGen_Private::ConstructUSparseDelegateFunction(UFunction ** SingletonPtr,const FSparseDelegateFunctionParams & Params)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248494)

<a id="sym-1260107"></a>

## UECodeGen_Private::ConstructUEnum

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 4068 · prototype

```
void UECodeGen_Private::ConstructUEnum(UEnum * & OutEnum,const FEnumParams & Params)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248496)

<a id="sym-1260108"></a>

## UECodeGen_Private::ConstructUScriptStruct

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 4069 · prototype

```
void UECodeGen_Private::ConstructUScriptStruct(UScriptStruct * & OutStruct,const FStructParams & Params)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248498)

<a id="sym-1260109"></a>

## UECodeGen_Private::ConstructUPackage

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 4070 · prototype

```
void UECodeGen_Private::ConstructUPackage(UPackage * & OutPackage,const FPackageParams & Params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1260110"></a>

## UECodeGen_Private::ConstructUClass

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 4071 · prototype

```
void UECodeGen_Private::ConstructUClass(UClass * & OutClass,const FClassParams & Params)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248500)

<a id="sym-1260111"></a>

## StaticEnum

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 4121 · prototype

```
UEnum * StaticEnum()
```

Реализация для этой записи пока не установлена.

<a id="sym-1260112"></a>

## CombineDataValidationResults

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 4131 · prototype

```
EDataValidationResult CombineDataValidationResults(EDataValidationResult Result1,EDataValidationResult Result2)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239188)

Комментарий исходника

```
Combines two different data validation results and returns the combined result.

@param	Result1			One of the data validation results to be combined
@param	Result2			One of the data validation results to be combined

@return	Returns the combined data validation result
```

<a id="sym-1260113"></a>

## UE::CodeGen::ConstInit::FFieldOwnerParam::FFieldOwnerParam

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 4176 · function

```
UE::CodeGen::ConstInit::FFieldOwnerParam::FFieldOwnerParam()
```

AST · строки 4176–4180

```
4178 Записывает в Value.Object значение nullptr
4179 Записывает в bIsObject значение true
```

<a id="sym-1260114"></a>

## UE::CodeGen::ConstInit::FFieldOwnerParam::FFieldOwnerParam

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 4182 · function

```
UE::CodeGen::ConstInit::FFieldOwnerParam::FFieldOwnerParam(UObject * InObject)
```

AST · строки 4182–4186

```
4184 Записывает в Value.Object значение InObject
4185 Записывает в bIsObject значение true
```

<a id="sym-1260115"></a>

## UE::CodeGen::ConstInit::FFieldOwnerParam::FFieldOwnerParam

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 4188 · function

```
UE::CodeGen::ConstInit::FFieldOwnerParam::FFieldOwnerParam(FField * InField)
```

AST · строки 4188–4192

```
4190 Записывает в Value.Field значение InField
4191 Записывает в bIsObject значение false
```

<a id="sym-1260116"></a>

## UE::CodeGen::ConstInit::TObjectRefParam::TObjectRefParam

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 4205 · prototype

```
UE::CodeGen::ConstInit::TObjectRefParam::TObjectRefParam()
```

Явное объявление · строки 4205–4205

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1260117"></a>

## UE::CodeGen::ConstInit::TObjectRefParam::TObjectRefParam

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 4206 · prototype

```
UE::CodeGen::ConstInit::TObjectRefParam::TObjectRefParam(const TObjectRefParam &)
```

Явное объявление · строки 4206–4206

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1260118"></a>

## UE::CodeGen::ConstInit::TObjectRefParam::operator =

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 4207 · prototype

```
TObjectRefParam & UE::CodeGen::ConstInit::TObjectRefParam::operator =(const TObjectRefParam &)
```

Явное объявление · строки 4207–4207

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1260119"></a>

## UE::CodeGen::ConstInit::TObjectRefParam::TObjectRefParam

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 4210 · function

```
UE::CodeGen::ConstInit::TObjectRefParam::TObjectRefParam(T * InPtr)
```

AST · строки 4210–4213

```
4211 Инициализирует — : ObjectPtr(InPtr)
4212 Пустое тело функции.
```

<a id="sym-1260120"></a>

## UE::CodeGen::ConstInit::TObjectRefParam::IsUnset

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 4216 · function

```
bool UE::CodeGen::ConstInit::TObjectRefParam::IsUnset() const
```

Результат определяет оператор == для левого операнда ObjectPtr и правого операнда nullptr.

AST · строки 4216–4219

```
4218 Возвращает ObjectPtr == nullptr
```

<a id="sym-1260121"></a>

## UE::CodeGen::ConstInit::TObjectRefParam::TObjectRefParam

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 4221 · function

```
UE::CodeGen::ConstInit::TObjectRefParam::TObjectRefParam(uint32 InModuleId,uint32 InObjectId)
```

AST · строки 4221–4224

```
4222 Инициализирует — : CompiledInPtr(FCompiledInObjectReference{InModuleId, InObjectId})
4223 Пустое тело функции.
```

<a id="sym-1260122"></a>

## UE::CodeGen::ConstInit::TObjectRefParam::TObjectRefParam

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 4226 · function

```
UE::CodeGen::ConstInit::TObjectRefParam::TObjectRefParam(FCompiledInObjectReference InRef)
```

AST · строки 4226–4229

```
4227 Инициализирует — : CompiledInPtr(InRef)
4228 Пустое тело функции.
```

<a id="sym-1260123"></a>

## UE::CodeGen::ConstInit::TObjectRefParam::IsUnset

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 4230 · function

```
bool UE::CodeGen::ConstInit::TObjectRefParam::IsUnset() const
```

AST · строки 4230–4233

```
4232 Возвращает ObjectPtr == nullptr && CompiledInPtr.IsUnset()
```

<a id="sym-1260124"></a>

## UE::CodeGen::ConstInit::TObjectRefParam::operator bool

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 4236 · function

```
UE::CodeGen::ConstInit::TObjectRefParam::operator bool() const
```

Границы Ctags · строки 4236–4239

```
4238 Возвращает !IsUnset()
```

<a id="sym-1260125"></a>

## UE::CodeGen::ConstInit::TObjectRefParam::operator ==

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 4241 · function

```
bool UE::CodeGen::ConstInit::TObjectRefParam::operator ==(TYPE_OF_NULLPTR)
```

Возвращает результат IsUnset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4241–4244

```
4243 Возвращает IsUnset()
```

<a id="sym-1260126"></a>

## UE::CodeGen::ConstInit::TObjectRefParam::operator !=

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 4246 · function

```
bool UE::CodeGen::ConstInit::TObjectRefParam::operator !=(TYPE_OF_NULLPTR)
```

AST · строки 4246–4249

```
4248 Возвращает !IsUnset()
```

<a id="sym-1260127"></a>

## UE::CodeGen::ConstInit::FPropertyParams::SetElementSize

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 4270 · function

```
FPropertyParams & UE::CodeGen::ConstInit::FPropertyParams::SetElementSize(int32 InSize)
```

Границы Ctags · строки 4270–4274

```
4272 Записывает в ElementSize значение InSize
4273 Возвращает *this
```

<a id="sym-1260128"></a>

## UE::CodeGen::ConstInit::FObjectParams::SetClass

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 4290 · function

```
FObjectParams & UE::CodeGen::ConstInit::FObjectParams::SetClass(UObject * InClass)
```

Границы Ctags · строки 4290–4294

```
4292 Записывает в Class.ObjectPtr значение InClass
4293 Возвращает *this
```

<a id="sym-1260129"></a>

## UE::CodeGen::ConstInit::FClassParams::SetWithin

Source/Runtime/CoreUObject/Public/UObject/UObjectGlobals.h, строка 4348 · function

```
FClassParams & UE::CodeGen::ConstInit::FClassParams::SetWithin(UClass * WithinClass)
```

Границы Ctags · строки 4348–4352

```
4350 Записывает в ClassWithin.ObjectPtr значение WithinClass
4351 Возвращает *this
```

<a id="sym-1260130"></a>

## StaticFindObjectFastInternal

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 46 · prototype

```
UObject * StaticFindObjectFastInternal(const UClass * Class,const UObject * InOuter,FName InName,EFindObjectFlags Flags=EFindObjectFlags::None,EObjectFlags ExclusiveFlags=RF_NoFlags,EInternalObjectFlags ExclusiveInternalFlags=EInternalObjectFlags::None)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248577)

Комментарий исходника

```
Private internal version of StaticFindObjectFast that allows using 0 exclusion flags.

@param	Class			The to be found object's class
@param	InOuter			The to be found object's outer
@param	InName			The to be found object's class
@param	ExactClass		Whether to require an exact match with the passed in class
@param	ExclusiveFlags	Ignores objects that contain any of the specified exclusive flags
@param	ExclusiveInternalFlags	Ignores objects that contain any of the specified internal exclusive flags
@return	Returns a pointer to the found object or NULL if none could be found
```

<a id="sym-1260131"></a>

## StaticFindObjectFastInternal

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 49 · function

```
StaticFindObjectFastInternal(const UClass * Class,const UObject * InOuter,FName InName,ExactClassType bExactClass,EObjectFlags ExclusiveFlags=RF_NoFlags,EInternalObjectFlags ExclusiveInternalFlags=EInternalObjectFlags::None)
```

Возвращает результат StaticFindObjectFastInternal с аргументами Class, InOuter, InName, bExactClass ? EFindObjectFlags::ExactClass : EFindObjectFlags::None, ExclusiveFlags, ExclusiveInternalFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает StaticFindObjectFastInternal(Class, InOuter, InName, bExactClass ? EFindObjectFlags::ExactClass : EFindObjectFlags::None, ExclusiveFlags, ExclusiveInternalFlags)
```

<a id="sym-1260132"></a>

## StaticFindAllObjectsFastInternal

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 65 · prototype

```
bool StaticFindAllObjectsFastInternal(TArray<UObject * > & OutFoundObjects,const UClass * ObjectClass,FName ObjectName,EFindObjectFlags Flags=EFindObjectFlags::None,EObjectFlags ExcludeFlags=RF_NoFlags,EInternalObjectFlags ExclusiveInternalFlags=EInternalObjectFlags::None)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248579)

Комментарий исходника

```
Private internal version of StaticFindAllObjectsFast that allows using 0 exclusion flags.

@param	OutFoundObjects	Array of objects matching the specified search parameters
@param	ObjectClass		The to be found object's class
@param	ObjectName		The to be found object's name
@param	bExactClass		Whether to require an exact match with the passed in class
@param	ExcludeFlags	Ignores objects that contain any of the specified exclusive flags
@param	ExclusiveInternalFlags	Ignores objects that contain any of the specified internal exclusive flags
@return	Returns true if any objects were found, false otherwise
```

<a id="sym-1260133"></a>

## StaticFindAllObjectsFastInternal

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 68 · function

```
StaticFindAllObjectsFastInternal(TArray<UObject * > & OutFoundObjects,const UClass * ObjectClass,FName ObjectName,ExactClassType bExactClass,EObjectFlags ExcludeFlags=RF_NoFlags,EInternalObjectFlags ExclusiveInternalFlags=EInternalObjectFlags::None)
```

Возвращает результат StaticFindAllObjectsFastInternal с аргументами OutFoundObjects, ObjectClass, ObjectName, bExactClass ? EFindObjectFlags::ExactClass : EFindObjectFlags::None, ExcludeFlags, ExclusiveInternalFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает StaticFindAllObjectsFastInternal(OutFoundObjects, ObjectClass, ObjectName, bExactClass ? EFindObjectFlags::ExactClass : EFindObjectFlags::None, ExcludeFlags, ExclusiveInternalFlags)
```

<a id="sym-1260134"></a>

## StaticFindFirstObjectFastInternal

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 83 · prototype

```
UObject * StaticFindFirstObjectFastInternal(const UClass * ObjectClass,FName ObjectName,EFindObjectFlags Flags=EFindObjectFlags::None,EObjectFlags ExcludeFlag=RF_NoFlags,EInternalObjectFlags ExclusiveInternalFlags=EInternalObjectFlags::None)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248580)

Комментарий исходника

```
Private internal version of StaticFindFirstObject that allows using 0 exclusion flags.

@param	ObjectClass		The to be found object's class
@param	ObjectName		The to be found object's name
@param	bExactClass		Whether to require an exact match with the passed in class
@param	ExcludeFlag		Ignores objects that contain any of the specified exclusive flags
@param	ExclusiveInternalFlags	Ignores objects that contain any of the specified internal exclusive flags
@return	Returns first object with the specified name and class, null if not found
```

<a id="sym-1260135"></a>

## StaticFindFirstObjectFastInternal

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 86 · function

```
StaticFindFirstObjectFastInternal(const UClass * ObjectClass,FName ObjectName,ExactClassType bExactClass,EObjectFlags ExcludeFlag=RF_NoFlags,EInternalObjectFlags ExclusiveInternalFlags=EInternalObjectFlags::None)
```

Возвращает результат StaticFindFirstObjectFastInternal с аргументами ObjectClass, ObjectName, bExactClass ? EFindObjectFlags::ExactClass : EFindObjectFlags::None, ExcludeFlag, ExclusiveInternalFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает StaticFindFirstObjectFastInternal(ObjectClass, ObjectName, bExactClass ? EFindObjectFlags::ExactClass : EFindObjectFlags::None, ExcludeFlag, ExclusiveInternalFlags)
```

<a id="sym-1260136"></a>

## StaticFindObjectFastExplicit

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 101 · prototype

```
UObject * StaticFindObjectFastExplicit(const UClass * ObjectClass,FName ObjectName,const FString & ObjectPathName,EFindObjectFlags Flags=EFindObjectFlags::None,EObjectFlags ExcludeFlags=RF_NoFlags)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248571)

Комментарий исходника

```
Variation of StaticFindObjectFast that uses explicit path.

@param	ObjectClass		The to be found object's class
@param	ObjectName		The to be found object's name
@param	ObjectPathName	Full path name for the object to search for
@param	ExactClass		Whether to require an exact match with the passed in class
@param	ExclusiveFlags	Ignores objects that contain any of the specified exclusive flags
@return	Returns a pointer to the found object or NULL if none could be found
```

<a id="sym-1260137"></a>

## StaticFindObjectFastExplicit

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 104 · function

```
StaticFindObjectFastExplicit(const UClass * ObjectClass,FName ObjectName,const FString & ObjectPathName,ExactClassType bExactClass,EObjectFlags ExcludeFlags=RF_NoFlags)
```

Возвращает результат StaticFindObjectFastExplicit с аргументами ObjectClass, ObjectName, ObjectPathName, bExactClass ? EFindObjectFlags::ExactClass : EFindObjectFlags::None, ExcludeFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает StaticFindObjectFastExplicit(ObjectClass, ObjectName, ObjectPathName, bExactClass ? EFindObjectFlags::ExactClass : EFindObjectFlags::None, ExcludeFlags)
```

<a id="sym-1260138"></a>

## StaticFindObjectFastInternal

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 117 · prototype

```
UObject * StaticFindObjectFastInternal(FRemoteObjectId RemoteId,EObjectFlags InExclusiveFlags=RF_NoFlags,EInternalObjectFlags InExlusiveInternalFlags=EInternalObjectFlags::None)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248582)

Комментарий исходника

```
Variation of StaticFindObjectFastInternal that uses remote id.

@param	RemoteId				The to be found object's remote id
@param	InExclusiveFlags		Ignores objects that contain any of the specified exclusive flags
@param	InExlusiveInternalFlags	Ignores objects that contain any of the specified internal exclusive flags
@return	Returns a pointer to the found object or NULL if none could be found
```

<a id="sym-1260139"></a>

## GetObjectsWithOuter

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 128 · prototype

```
void GetObjectsWithOuter(const class UObjectBase * Outer,TArray<UObject * > & Results,EGetObjectsFlags Flags=EGetObjectsFlags::IncludeNestedObjects,EObjectFlags ExclusionFlags=RF_NoFlags,EInternalObjectFlags ExclusionInternalFlags=EInternalObjectFlags::None)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248599)

Комментарий исходника

```
Return all objects with a given outer

@param	Outer						Outer to search for
@param	Results						Returned results
@param	Flags						Additional flags, see EGetObjectsFlags
@param	ExclusionFlags				Specifies flags to use as a filter for which objects to return
@param	ExclusiveInternalFlags	Specifies internal flags to use as a filter for which objects to return
```

<a id="sym-1260140"></a>

## GetObjectsWithOuter

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 131 · function

```
GetObjectsWithOuter(const class UObjectBase * Outer,TArray<UObject * > & Results,bool bIncludeNestedObjects,EObjectFlags ExclusionFlags=RF_NoFlags,EInternalObjectFlags ExclusionInternalFlags=EInternalObjectFlags::None)
```

Передаёт управление GetObjectsWithOuter с аргументами Outer, Results, bIncludeNestedObjects ? EGetObjectsFlags::IncludeNestedObjects : EGetObjectsFlags::None, ExclusionFlags, ExclusionInternalFlags. Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает GetObjectsWithOuter(Outer, Results, bIncludeNestedObjects ? EGetObjectsFlags::IncludeNestedObjects : EGetObjectsFlags::None, ExclusionFlags, ExclusionInternalFlags)
```

<a id="sym-1260141"></a>

## ForEachObjectWithOuterBreakable

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 146 · prototype

```
void ForEachObjectWithOuterBreakable(const class UObjectBase * Outer,TFunctionRef<bool (UObject *)> Operation,EGetObjectsFlags Flags=EGetObjectsFlags::IncludeNestedObjects,EObjectFlags ExclusionFlags=RF_NoFlags,EInternalObjectFlags ExclusionInternalFlags=EInternalObjectFlags::None)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248600)

Комментарий исходника

```
Performs an operation on objects with a given outer, with the possibility to break iteration
Note that the operation must not modify the UObject hash maps so it can not create, rename or destroy UObjects.

@param	Outer						Outer to search for
@param	Operation					Function to be called for each object, returning if we want to continue iteration or not
@param	Flags						Additional flags, see EGetObjectsFlags
@param	ExclusionFlags				Specifies flags to use as a filter for which objects to return
@param	ExclusiveInternalFlags	Specifies internal flags to use as a filter for which objects to return
```

<a id="sym-1260142"></a>

## ForEachObjectWithOuterBreakable

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 149 · function

```
ForEachObjectWithOuterBreakable(const class UObjectBase * Outer,TFunctionRef<bool (UObject *)> Operation,bool bIncludeNestedObjects,EObjectFlags ExclusionFlags=RF_NoFlags,EInternalObjectFlags ExclusionInternalFlags=EInternalObjectFlags::None)
```

Передаёт управление ForEachObjectWithOuterBreakable с аргументами Outer, Operation, bIncludeNestedObjects ? EGetObjectsFlags::IncludeNestedObjects : EGetObjectsFlags::None, ExclusionFlags, ExclusionInternalFlags. Сам вызов записан как отдельная инструкция.

AST · строки 149–152

```
151 Вызывает ForEachObjectWithOuterBreakable(Outer, Operation, bIncludeNestedObjects ? EGetObjectsFlags::IncludeNestedObjects : EGetObjectsFlags::None, ExclusionFlags, ExclusionInternalFlags)
```

<a id="sym-1260143"></a>

## ForEachObjectWithOuter

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 164 · function

```
void ForEachObjectWithOuter(const class UObjectBase * Outer,TFunctionRef<void (UObject *)> Operation,EGetObjectsFlags Flags=EGetObjectsFlags::IncludeNestedObjects,EObjectFlags ExclusionFlags=RF_NoFlags,EInternalObjectFlags ExclusionInternalFlags=EInternalObjectFlags::None)
```

AST · строки 164–167

```
166 Вызывает ForEachObjectWithOuterBreakable(Outer, [Operation](UObject* Object) { Operation(Object); return true; }, Flags, ExclusionFlags, ExclusionInternalFlags)
```

<a id="sym-1260144"></a>

## ForEachObjectWithOuter::__anon4084094b0102

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 166 · function

```
ForEachObjectWithOuter::__anon4084094b0102(UObject* Object)
```

Лямбда AST · строки 166–166

```
166 Захват лямбды — [Operation]
166 Вызывает Operation(Object)
166 Возвращает true
```

<a id="sym-1260145"></a>

## ForEachObjectWithOuter

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 170 · function

```
UE_INCLUDENESTEDOBJECTS_BOOL_DEPRECATED ("ForEachObjectWithOuter")void ForEachObjectWithOuter(const class UObjectBase * Outer,TFunctionRef<void (UObject *)> Operation,bool bIncludeNestedObjects,EObjectFlags ExclusionFlags=RF_NoFlags,EInternalObjectFlags ExclusionInternalFlags=EInternalObjectFlags::None)
```

AST · строки 170–173

```
172 Вызывает ForEachObjectWithOuterBreakable(Outer, [Operation](UObject* Object) { Operation(Object); return true; }, bIncludeNestedObjects ? EGetObjectsFlags::IncludeNestedObjects : EGetObjectsFlags::None, ExclusionFlags, ExclusionInternalFlags)
```

<a id="sym-1260146"></a>

## ForEachObjectWithOuter::__anon4084094b0202

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 172 · function

```
ForEachObjectWithOuter::__anon4084094b0202(UObject* Object)
```

Лямбда AST · строки 172–172

```
172 Захват лямбды — [Operation]
172 Вызывает Operation(Object)
172 Возвращает true
```

<a id="sym-1260147"></a>

## FindObjectWithOuter

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 182 · prototype

```
class:UObjectBase * FindObjectWithOuter(const class UObjectBase * Outer,const class UClass * ClassToLookFor=nullptr,FName NameToLookFor=NAME_None)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248602)

Комментарий исходника

```
Find an objects with a given name and or class within an outer

@param	Outer						Outer to search for
@param	ClassToLookFor				if NULL, ignore this parameter, otherwise require the returned object have this class
@param	NameToLookFor				if NAME_None, ignore this parameter, otherwise require the returned object have this name
```

<a id="sym-1260148"></a>

## GetObjectsWithPackage

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 193 · prototype

```
void GetObjectsWithPackage(const class UPackage * Outer,TArray<UObject * > & Results,EGetObjectsFlags Flags=EGetObjectsFlags::IncludeNestedObjects,EObjectFlags ExclusionFlags=RF_NoFlags,EInternalObjectFlags ExclusionInternalFlags=EInternalObjectFlags::None)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248603)

Комментарий исходника

```
Returns an array of all objects found within a given package

@param	Package						Package to search into
@param	Results						Array to put the results
@param	Flags						Additional flags, see EGetObjectsFlags
@param	ExclusionFlags				Specifies flags to use as a filter for which objects to return
@param	ExclusiveInternalFlags		Specifies internal flags to use as a filter for which objects to return
```

<a id="sym-1260149"></a>

## GetObjectsWithPackage

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 196 · function

```
GetObjectsWithPackage(const class UPackage * Outer,TArray<UObject * > & Results,bool bIncludeNestedObjects,EObjectFlags ExclusionFlags=RF_NoFlags,EInternalObjectFlags ExclusionInternalFlags=EInternalObjectFlags::None)
```

Передаёт управление GetObjectsWithPackage с аргументами Outer, Results, bIncludeNestedObjects ? EGetObjectsFlags::IncludeNestedObjects : EGetObjectsFlags::None, ExclusionFlags, ExclusionInternalFlags. Сам вызов записан как отдельная инструкция.

AST · строки 196–199

```
198 Вызывает GetObjectsWithPackage(Outer, Results, bIncludeNestedObjects ? EGetObjectsFlags::IncludeNestedObjects : EGetObjectsFlags::None, ExclusionFlags, ExclusionInternalFlags)
```

<a id="sym-1260150"></a>

## ForEachObjectWithPackage

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 211 · prototype

```
void ForEachObjectWithPackage(const class UPackage * Outer,TFunctionRef<bool (UObject *)> Operation,EGetObjectsFlags Flags=EGetObjectsFlags::IncludeNestedObjects,EObjectFlags ExclusionFlags=RF_NoFlags,EInternalObjectFlags ExclusionInternalFlags=EInternalObjectFlags::None)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248605)

Комментарий исходника

```
Performs an operation on all objects found within a given package
Note that the operation must not modify UObject hash maps so it can not create, rename or destroy UObjects.

@param	Package						Package to iterate into
@param	Operation					Function to be called for each object, return false to break out of the iteration
@param	Flags						Additional flags, see EGetObjectsFlags
@param	ExclusionFlags				Specifies flags to use as a filter for which objects to return
@param	ExclusiveInternalFlags		Specifies internal flags to use as a filter for which objects to return
```

<a id="sym-1260151"></a>

## ForEachObjectWithPackage

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 214 · function

```
ForEachObjectWithPackage(const class UPackage * Outer,TFunctionRef<bool (UObject *)> Operation,bool bIncludeNestedObjects,EObjectFlags ExclusionFlags=RF_NoFlags,EInternalObjectFlags ExclusionInternalFlags=EInternalObjectFlags::None)
```

Передаёт управление ForEachObjectWithPackage с аргументами Outer, Operation, bIncludeNestedObjects ? EGetObjectsFlags::IncludeNestedObjects : EGetObjectsFlags::None, ExclusionFlags, ExclusionInternalFlags. Сам вызов записан как отдельная инструкция.

AST · строки 214–217

```
216 Вызывает ForEachObjectWithPackage(Outer, Operation, bIncludeNestedObjects ? EGetObjectsFlags::IncludeNestedObjects : EGetObjectsFlags::None, ExclusionFlags, ExclusionInternalFlags)
```

<a id="sym-1260152"></a>

## GetObjectsOfClass

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 228 · prototype

```
void GetObjectsOfClass(const UClass * ClassToLookFor,TArray<UObject * > & Results,bool bIncludeDerivedClasses=true,EObjectFlags ExcludeFlags=RF_ClassDefaultObject,EInternalObjectFlags ExclusionInternalFlags=EInternalObjectFlags::None)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248607)

Комментарий исходника

```
Returns an array of objects of a specific class. Optionally, results can include objects of derived classes as well.

@param	ClassToLookFor				Class of the objects to return.
@param	Results						An output list of objects of the specified class.
@param	bIncludeDerivedClasses		If true, the results will include objects of child classes as well.
@param	AdditionalExcludeFlags		Objects with any of these flags will be excluded from the results.
@param	ExclusiveInternalFlags	Specifies internal flags to use as a filter for which objects to return
```

<a id="sym-1260153"></a>

## ForEachObjectOfClass

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 239 · prototype

```
void ForEachObjectOfClass(const UClass * ClassToLookFor,TFunctionRef<void (UObject *)> Operation,bool bIncludeDerivedClasses=true,EObjectFlags ExcludeFlags=RF_ClassDefaultObject,EInternalObjectFlags ExclusionInternalFlags=EInternalObjectFlags::None)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248610)

Комментарий исходника

```
Performs an operation on all objects of the provided class
Note that the operation must not modify UObject hash maps so it can not create, rename or destroy UObjects.

@param	Outer						UObject class to loop over instances of
@param	Operation					Function to be called for each object
@param	bIncludeDerivedClasses		If true, the results will include objects of child classes as well.
@param	AdditionalExcludeFlags		Objects with any of these flags will be excluded from the results.
```

<a id="sym-1260154"></a>

## ForEachObjectOfClasses

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 250 · prototype

```
void ForEachObjectOfClasses(TArrayView<const UClass * const> ClassesToLookFor,TFunctionRef<void (UObject *)> Operation,EObjectFlags ExcludeFlags=RF_ClassDefaultObject,EInternalObjectFlags ExclusionInternalFlags=EInternalObjectFlags::None)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248611)

Комментарий исходника

```
Performs an operation on all objects of the provided classes
Note that the operation must not modify UObject hash maps so it can not create, rename or destroy UObjects.

@param	Classes						UObject Classes to loop over instances of
@param	Operation					Function to be called for each object
@param	bIncludeDerivedClasses		If true, the results will include objects of child classes as well.
@param	AdditionalExcludeFlags		Objects with any of these flags will be excluded from the results.
```

<a id="sym-1260155"></a>

## GetDerivedClasses

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 259 · prototype

```
void GetDerivedClasses(const UClass * ClassToLookFor,TArray<UClass * > & Results,bool bRecursive=true)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248612)

Комментарий исходника

```
Returns an array of classes that were derived from the specified class.

@param	ClassToLookFor				The parent class of the classes to return.
@param	Results						An output list of child classes of the specified parent class.
@param	bRecursive					If true, the results will include children of the children classes, recursively. Otherwise, only direct decedents will be included.
```

<a id="sym-1260156"></a>

## GetAllDerivedClasses

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 262 · prototype

```
TMap<UClass *,TSet<UClass * >> GetAllDerivedClasses()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248613)

Комментарий исходника

```
Get all base classes and their direct subclasses
```

<a id="sym-1260157"></a>

## ClassHasInstancesAsyncLoading

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 270 · prototype

```
bool ClassHasInstancesAsyncLoading(const UClass * ClassToLookFor)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248614)

Комментарий исходника

```
Returns true if any instances of the class in question are currently being async loaded.

@param	ClassToLookFor				The class in question
@return	True if there are any instances of the class being async loaded - includes instances based on derived classes. Otherwise, false
```

<a id="sym-1260158"></a>

## HashObject

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 277 · prototype

```
void HashObject(class UObjectBase * Object)
```

Комментарий исходника

```
Add an object to the name hash tables

@param	Object		Object to add to the hash tables
```

<a id="sym-1260159"></a>

## UnhashObject

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 283 · prototype

```
void UnhashObject(class UObjectBase * Object)
```

Комментарий исходника

```
Remove an object to the name hash tables

@param	Object		Object to remove from the hash tables
```

<a id="sym-1260160"></a>

## HashObjectExternalPackage

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 291 · prototype

```
void HashObjectExternalPackage(class UObjectBase * Object,class UPackage * Package)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248617)

Комментарий исходника

```
Assign an external package directly to an object in the hash tables
@param Object	Object to assign a package to
@param Package	Package to assign, null will call UnhashObjectExternalPackage
```

<a id="sym-1260161"></a>

## UnhashObjectExternalPackage

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 297 · prototype

```
void UnhashObjectExternalPackage(class UObjectBase * Object)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248618)

Комментарий исходника

```
Assign an external package directly to an object in the hash tables
@param Object	Object to unassign a package from
```

<a id="sym-1260162"></a>

## GetObjectExternalPackageThreadSafe

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 304 · prototype

```
UPackage * GetObjectExternalPackageThreadSafe(const class UObjectBase * Object)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248619)

Комментарий исходника

```
Return the assigned external package of an object, if any
@param Object	Object to get the external package of
@return the assigned external package if any
```

<a id="sym-1260163"></a>

## GetObjectExternalPackageInternal

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 312 · prototype

```
UPackage * GetObjectExternalPackageInternal(const class UObjectBase * Object)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248620)

Комментарий исходника

```
Return the assigned external package of an object, if any
@param Object	Object to get the external package of
@return the assigned external package if any
@note DO NOT USE, only for internal GC reference collecting
```

<a id="sym-1260164"></a>

## ShrinkUObjectHashTables

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 317 · prototype

```
void ShrinkUObjectHashTables()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248593)

Комментарий исходника

```
Shrink the UObject hash tables
```

<a id="sym-1260165"></a>

## GetRegisteredClassesVersionNumber

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 324 · prototype

```
uint64 GetRegisteredClassesVersionNumber()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248594)

Комментарий исходника

```
Get a version number representing the current state of registered classes.

Can be stored and then compared to invalidate external caching of classes hierarchy whenever it changes.
```

<a id="sym-1260166"></a>

## GetRegisteredNativeClassesVersionNumber

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 331 · prototype

```
uint64 GetRegisteredNativeClassesVersionNumber()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248595)

Комментарий исходника

```
Get a version number representing the current state of registered native classes.

Can be stored and then compared to invalidate external caching of native classes hierarchy whenever it changes.
```

<a id="sym-1260167"></a>

## LogHashStatistics

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 339 · prototype

```
void LogHashStatistics(FOutputDevice & Ar,const bool bShowHashBucketCollisionInfo)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248625)

Комментарий исходника

```
Logs out information about the object hash for debug purposes

@param Ar the archive to write the log data to
@param bShowHashBucketCollisionInfo whether to log each bucket's collision count
```

<a id="sym-1260168"></a>

## LogHashOuterStatistics

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 347 · prototype

```
void LogHashOuterStatistics(FOutputDevice & Ar,const bool bShowHashBucketCollisionInfo)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248626)

Комментарий исходника

```
Logs out information about the outer object hash for debug purposes

@param Ar the archive to write the log data to
@param bShowHashBucketCollisionInfo whether to log each bucket's collision count
```

<a id="sym-1260169"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 355 · prototype

```
ENUM_CLASS_FLAGS(EObjectMemoryOverheadOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1260170"></a>

## LockUObjectHashTables

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 368 · prototype

```
void LockUObjectHashTables()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248621)

Комментарий исходника

```
Locks UObject hash tables so that other threads can't hash or find new UObjects
```

<a id="sym-1260171"></a>

## UnlockUObjectHashTables

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 372 · prototype

```
void UnlockUObjectHashTables()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248622)

Комментарий исходника

```
Unlocks UObject hash tables
```

<a id="sym-1260172"></a>

## FScopedUObjectHashTablesLock::FScopedUObjectHashTablesLock

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 378 · function

```
UE_FORCEINLINE_HINT FScopedUObjectHashTablesLock::FScopedUObjectHashTablesLock()
```

Передаёт управление LockUObjectHashTables без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 378–381

```
380 Вызывает LockUObjectHashTables()
```

<a id="sym-1260173"></a>

## FScopedUObjectHashTablesLock::~FScopedUObjectHashTablesLock

Source/Runtime/CoreUObject/Public/UObject/UObjectHash.h, строка 382 · function

```
UE_FORCEINLINE_HINT FScopedUObjectHashTablesLock::~FScopedUObjectHashTablesLock()
```

Передаёт управление UnlockUObjectHashTables без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 382–385

```
384 Вызывает UnlockUObjectHashTables()
```

<a id="sym-1260174"></a>

## FRawObjectIterator::FRawObjectIterator

Source/Runtime/CoreUObject/Public/UObject/UObjectIterator.h, строка 27 · function

```
FRawObjectIterator::FRawObjectIterator(bool bOnlyGCedObjects=false)
```

AST · строки 27–30

```
27 Инициализирует — : FUObjectArray::TIterator( GUObjectArray, bOnlyGCedObjects )
29 Пустое тело функции.
```

<a id="sym-1260175"></a>

## FRawObjectIterator::operator *

Source/Runtime/CoreUObject/Public/UObject/UObjectIterator.h, строка 35 · function

```
UE_FORCEINLINE_HINT FUObjectItem * FRawObjectIterator::operator *() const
```

Возвращает результат GetObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–39

```
38 Возвращает GetObject()
```

<a id="sym-1260176"></a>

## FRawObjectIterator::operator ->

Source/Runtime/CoreUObject/Public/UObject/UObjectIterator.h, строка 44 · function

```
UE_FORCEINLINE_HINT FUObjectItem * FRawObjectIterator::operator ->() const
```

Возвращает результат GetObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает GetObject()
```

<a id="sym-1260177"></a>

## GetObjectIteratorDefaultInternalExclusionFlags

Source/Runtime/CoreUObject/Public/UObject/UObjectIterator.h, строка 59 · function

```
EInternalObjectFlags GetObjectIteratorDefaultInternalExclusionFlags(EInternalObjectFlags InternalExclusionFlags)
```

AST с фрагментами · строки 59–66

```
61 Возвращает InternalExclusionFlags | EInternalObjectFlags::Unreachable | EInternalObjectFlags::AutoRTFMConstructionAborted | EInternalObjectFlags::PendingConstruction | UE::GetAsyncLoadingInternalFlagsExclusion() #if UE_WITH_REMOTE_OBJECT_HANDLE | EInternalObjectFlags::Remote #endif
```

<a id="sym-1260178"></a>

## TObjectIteratorBase::AdvanceIterator

Source/Runtime/CoreUObject/Public/UObject/UObjectIterator.h, строка 80 · function

```
bool TObjectIteratorBase::AdvanceIterator()
```

AST · строки 80–94

```
82 Объявляет — bool bResult = false;
83 Если (IteratorThreadSafety != EObjectIteratorThreadSafetyOptions::ThreadSafeAdvance)
85   Записывает в bResult значение Advance()
87 Иначе
89   Вызывает GetIteratedArray().LockInternalArray()
90   Записывает в bResult значение Advance()
91   Вызывает GetIteratedArray().UnlockInternalArray()
93 Возвращает bResult
```

<a id="sym-1260179"></a>

## TObjectIteratorBase::TObjectIteratorBase

Source/Runtime/CoreUObject/Public/UObject/UObjectIterator.h, строка 106 · function

```
TObjectIteratorBase::TObjectIteratorBase(UClass * InClass=UObject::StaticClass (),bool bOnlyGCedObjects=false,EObjectFlags AdditionalExclusionFlags=RF_NoFlags,EInternalObjectFlags InInternalExclusionFlags=EInternalObjectFlags::None)
```

AST · строки 106–127

```
107 Инициализирует — : FUObjectArray::TIterator(GUObjectArray, bOnlyGCedObjects) , Class(InClass) , ExclusionFlags(AdditionalExclusionFlags) , InternalExclusionFlags(GetObjectIteratorDefaultInternalExclusionFlags(InInternalExclusionFlags))
112 Вызывает check(Class)
114 Если (IteratorThreadSafety == EObjectIteratorThreadSafetyOptions::ThreadSafe)
116   Вызывает GetIteratedArray().LockInternalArray()
119 Тело цикла — do
121   Объявляет — UObject* Object = **this;
122   Если (!(Object->HasAnyFlags(ExclusionFlags) || Object->HasAnyInternalFlags(InternalExclusionFlags) || (Class != UObject::StaticClass() && !Object->IsA(Class))))
124     Выходит из ближайшего цикла или switch — break;
119 Условие продолжения — (AdvanceIterator())
```

<a id="sym-1260180"></a>

## TObjectIteratorBase::TObjectIteratorBase

Source/Runtime/CoreUObject/Public/UObject/UObjectIterator.h, строка 134 · function

```
TObjectIteratorBase::TObjectIteratorBase(FUObjectArray::TIterator::EEndTagType,const TObjectIteratorBase & Begin)
```

AST · строки 134–144

```
135 Инициализирует — : FUObjectArray::TIterator(FUObjectArray::TIterator::EndTag, Begin) , Class(Begin.Class) , ExclusionFlags(Begin.ExclusionFlags) , InternalExclusionFlags(Begin.InternalExclusionFlags)
140 Если (IteratorThreadSafety == EObjectIteratorThreadSafetyOptions::ThreadSafe)
142   Вызывает GetIteratedArray().LockInternalArray()
```

<a id="sym-1260181"></a>

## TObjectIteratorBase::TObjectIteratorBase

Source/Runtime/CoreUObject/Public/UObject/UObjectIterator.h, строка 149 · function

```
TObjectIteratorBase::TObjectIteratorBase(const TObjectIteratorBase & Other)
```

AST · строки 149–159

```
150 Инициализирует — : FUObjectArray::TIterator(Other) , Class(Other.Class) , ExclusionFlags(Other.ExclusionFlags) , InternalExclusionFlags(Other.InternalExclusionFlags)
155 Если (IteratorThreadSafety == EObjectIteratorThreadSafetyOptions::ThreadSafe)
157   Вызывает GetIteratedArray().LockInternalArray()
```

<a id="sym-1260182"></a>

## TObjectIteratorBase::~TObjectIteratorBase

Source/Runtime/CoreUObject/Public/UObject/UObjectIterator.h, строка 164 · function

```
TObjectIteratorBase::~TObjectIteratorBase()
```

AST · строки 164–170

```
166 Если (IteratorThreadSafety == EObjectIteratorThreadSafetyOptions::ThreadSafe)
168   Вызывает GetIteratedArray().UnlockInternalArray()
```

<a id="sym-1260183"></a>

## TObjectIteratorBase::operator ++

Source/Runtime/CoreUObject/Public/UObject/UObjectIterator.h, строка 175 · function

```
void TObjectIteratorBase::operator ++()
```

AST · строки 175–189

```
179 Вызывает checkSlow(IsInAsyncLoadingThread() || int32(InternalExclusionFlags & EInternalObjectFlags_AsyncLoading))
181 Цикл с условием — while (AdvanceIterator())
183   Объявляет — UObject* Object = **this;
184   Если (!(Object->HasAnyFlags(ExclusionFlags) || (Class != UObject::StaticClass() && !Object->IsA(Class)) || Object->HasAnyInternalFlags(InternalExclusionFlags)))
186     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1260184"></a>

## TObjectIteratorBase::operator *

Source/Runtime/CoreUObject/Public/UObject/UObjectIterator.h, строка 194 · function

```
UObject * TObjectIteratorBase::operator *() const
```

AST · строки 194–199

```
197 Объявляет — FUObjectItem* ObjectItem = GetObject();
198 Возвращает (UObject*)(ObjectItem ? ObjectItem->GetObject() : nullptr)
```

<a id="sym-1260185"></a>

## TObjectIteratorBase::operator ->

Source/Runtime/CoreUObject/Public/UObject/UObjectIterator.h, строка 204 · function

```
UObject * TObjectIteratorBase::operator ->() const
```

AST · строки 204–208

```
206 Объявляет — FUObjectItem* ObjectItem = GetObject();
207 Возвращает (UObject*)(ObjectItem ? ObjectItem->GetObject() : nullptr)
```

<a id="sym-1260186"></a>

## TObjectIterator::TObjectIterator

Source/Runtime/CoreUObject/Public/UObject/UObjectIterator.h, строка 262 · function

```
TObjectIterator::TObjectIterator(EObjectFlags AdditionalExclusionFlags=RF_ClassDefaultObject,bool bIncludeDerivedClasses=true,EInternalObjectFlags InInternalExclusionFlags=EInternalObjectFlags::None)
```

AST · строки 262–267

```
263 Инициализирует — : Index(-1)
265 Вызывает GetObjectsOfClass(T::StaticClass(), ObjectArray, bIncludeDerivedClasses, AdditionalExclusionFlags, GetObjectIteratorDefaultInternalExclusionFlags(InInternalExclusionFlags))
266 Вызывает Advance()
```

<a id="sym-1260187"></a>

## TObjectIterator::TObjectIterator

Source/Runtime/CoreUObject/Public/UObject/UObjectIterator.h, строка 272 · function

```
TObjectIterator::TObjectIterator(EEndTagType,const TObjectIterator & Begin)
```

AST · строки 272–275

```
273 Инициализирует — : Index(Begin.ObjectArray.Num())
274 Пустое тело функции.
```

<a id="sym-1260188"></a>

## TObjectIterator::operator ++

Source/Runtime/CoreUObject/Public/UObject/UObjectIterator.h, строка 280 · function

```
UE_FORCEINLINE_HINT void TObjectIterator::operator ++()
```

Передаёт управление Advance без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 280–283

```
282 Вызывает Advance()
```

<a id="sym-1260189"></a>

## TObjectIterator::operator bool

Source/Runtime/CoreUObject/Public/UObject/UObjectIterator.h, строка 286 · function

```
UE_FORCEINLINE_HINT TObjectIterator::operator bool() const
```

Возвращает результат ObjectArray.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 286–289

```
288 Возвращает ObjectArray.IsValidIndex(Index)
```

<a id="sym-1260190"></a>

## TObjectIterator::operator !

Source/Runtime/CoreUObject/Public/UObject/UObjectIterator.h, строка 291 · function

```
UE_FORCEINLINE_HINT bool TObjectIterator::operator !() const
```

AST · строки 291–294

```
293 Возвращает !(bool)*this
```

<a id="sym-1260191"></a>

## TObjectIterator::operator *

Source/Runtime/CoreUObject/Public/UObject/UObjectIterator.h, строка 301 · function

```
FUNCTION_NON_NULL_RETURN_START UE_FORCEINLINE_HINT T * TObjectIterator::operator *() const
```

Границы Ctags · строки 301–305

```
304 Возвращает (T*)GetObject()
```

<a id="sym-1260192"></a>

## TObjectIterator::operator ->

Source/Runtime/CoreUObject/Public/UObject/UObjectIterator.h, строка 311 · function

```
FUNCTION_NON_NULL_RETURN_START UE_FORCEINLINE_HINT T * TObjectIterator::operator ->() const
```

Границы Ctags · строки 311–315

```
314 Возвращает (T*)GetObject()
```

<a id="sym-1260193"></a>

## TObjectIterator::operator ==

Source/Runtime/CoreUObject/Public/UObject/UObjectIterator.h, строка 317 · function

```
UE_FORCEINLINE_HINT bool TObjectIterator::operator ==(const TObjectIterator & Rhs) const
```

Результат определяет оператор == для левого операнда Index и правого операнда Rhs.Index.

AST · строки 317–317

```
317 Возвращает Index == Rhs.Index
```

<a id="sym-1260194"></a>

## TObjectIterator::operator !=

Source/Runtime/CoreUObject/Public/UObject/UObjectIterator.h, строка 318 · function

```
UE_FORCEINLINE_HINT bool TObjectIterator::operator !=(const TObjectIterator & Rhs) const
```

Результат определяет оператор != для левого операнда Index и правого операнда Rhs.Index.

AST · строки 318–318

```
318 Возвращает Index != Rhs.Index
```

<a id="sym-1260195"></a>

## TObjectIterator::GetObject

Source/Runtime/CoreUObject/Public/UObject/UObjectIterator.h, строка 326 · function

```
UE_FORCEINLINE_HINT UObject * TObjectIterator::GetObject() const
```

Возвращает результат индексирования ObjectArray значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа ObjectArray.

AST · строки 326–329

```
328 Возвращает ObjectArray[Index]
```

<a id="sym-1260196"></a>

## TObjectIterator::Advance

Source/Runtime/CoreUObject/Public/UObject/UObjectIterator.h, строка 335 · function

```
bool TObjectIterator::Advance()
```

AST · строки 335–346

```
338 Цикл с условием — while(++Index < ObjectArray.Num())
340   Если (GetObject())
342     Возвращает true
345 Возвращает false
```

<a id="sym-1260197"></a>

## TObjectIterator::TObjectIterator

Source/Runtime/CoreUObject/Public/UObject/UObjectIterator.h, строка 366 · function

```
TObjectIterator::TObjectIterator(EObjectFlags AdditionalExclusionFlags=RF_ClassDefaultObject,bool bIncludeDerivedClasses=true,EInternalObjectFlags InInternalExclusionFlags=EInternalObjectFlags::None)
```

AST · строки 366–369

```
367 Инициализирует — : FThreadSafeObjectIterator(UObject::StaticClass(), false, AdditionalExclusionFlags, GetObjectIteratorDefaultInternalExclusionFlags(InInternalExclusionFlags))
368 Пустое тело функции.
```

<a id="sym-1260198"></a>

## TObjectIterator::TObjectIterator

Source/Runtime/CoreUObject/Public/UObject/UObjectIterator.h, строка 376 · function

```
TObjectIterator::TObjectIterator(bool bOnlyGCedObjects)
```

AST · строки 376–379

```
376 Инициализирует — : FThreadSafeObjectIterator(UObject::StaticClass(), bOnlyGCedObjects, RF_ClassDefaultObject)
378 Пустое тело функции.
```

<a id="sym-1260199"></a>

## TObjectIterator::TObjectIterator

Source/Runtime/CoreUObject/Public/UObject/UObjectIterator.h, строка 386 · function

```
TObjectIterator::TObjectIterator(TObjectIteratorBase::EEndTagType,const TObjectIterator & Begin)
```

AST · строки 386–389

```
386 Инициализирует — : FThreadSafeObjectIterator(FUObjectArray::TIterator::EndTag, Begin)
388 Пустое тело функции.
```

<a id="sym-1260200"></a>

## TObjectIterator::operator ++

Source/Runtime/CoreUObject/Public/UObject/UObjectIterator.h, строка 394 · function

```
void TObjectIterator::operator ++()
```

AST · строки 394–405

```
397 Вызывает checkSlow(IsInAsyncLoadingThread() || int32(InternalExclusionFlags & EInternalObjectFlags_AsyncLoading))
398 Цикл с условием — while (AdvanceIterator())
400   Если (!(*this)->HasAnyFlags(ExclusionFlags) && !(*this)->HasAnyInternalFlags(InternalExclusionFlags))
402     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1260201"></a>

## TObjectRange::TObjectRange

Source/Runtime/CoreUObject/Public/UObject/UObjectIterator.h, строка 411 · function

```
TObjectRange::TObjectRange(EObjectFlags AdditionalExclusionFlags=RF_ClassDefaultObject,bool bIncludeDerivedClasses=true,EInternalObjectFlags InInternalExclusionFlags=EInternalObjectFlags::None)
```

AST · строки 411–414

```
412 Инициализирует — : Begin(AdditionalExclusionFlags, bIncludeDerivedClasses, InInternalExclusionFlags)
413 Пустое тело функции.
```

<a id="sym-1260202"></a>

## begin

Source/Runtime/CoreUObject/Public/UObject/UObjectIterator.h, строка 416 · function

```
TObjectIterator<T> begin(const TObjectRange & Range)
```

AST · строки 416–416

```
416 Возвращает Range.Begin
```

<a id="sym-1260203"></a>

## end

Source/Runtime/CoreUObject/Public/UObject/UObjectIterator.h, строка 417 · function

```
TObjectIterator<T> end(const TObjectRange & Range)
```

Границы Ctags · строки 417–417

```
417 Возвращает TObjectIterator<T>(TObjectIterator<T>::EndTag, Range.Begin)
```

<a id="sym-1260204"></a>

## TObjectRange::TObjectRange

Source/Runtime/CoreUObject/Public/UObject/UObjectIterator.h, строка 425 · function

```
TObjectRange::TObjectRange(EObjectFlags AdditionalExclusionFlags=RF_ClassDefaultObject,bool bIncludeDerivedClasses=true,EInternalObjectFlags InInternalExclusionFlags=EInternalObjectFlags::None)
```

AST · строки 425–428

```
426 Инициализирует — : Begin(AdditionalExclusionFlags, bIncludeDerivedClasses, InInternalExclusionFlags)
427 Пустое тело функции.
```

<a id="sym-1260205"></a>

## TObjectRange::TObjectRange

Source/Runtime/CoreUObject/Public/UObject/UObjectIterator.h, строка 430 · function

```
TObjectRange::TObjectRange(bool bOnlyGCedObjects)
```

AST · строки 430–433

```
431 Инициализирует — : Begin(bOnlyGCedObjects)
432 Пустое тело функции.
```

<a id="sym-1260206"></a>

## begin

Source/Runtime/CoreUObject/Public/UObject/UObjectIterator.h, строка 435 · function

```
TObjectIterator<UObject> begin(const TObjectRange & Range)
```

AST · строки 435–435

```
435 Возвращает Range.Begin
```

<a id="sym-1260207"></a>

## end

Source/Runtime/CoreUObject/Public/UObject/UObjectIterator.h, строка 436 · function

```
TObjectIterator<UObject> end(const TObjectRange & Range)
```

Границы Ctags · строки 436–436

```
436 Возвращает TObjectIterator<UObject>(TObjectIterator<UObject>::EndTag, Range.Begin)
```

<a id="sym-1260208"></a>

## MarkObject

Source/Runtime/CoreUObject/Public/UObject/UObjectMarks.h, строка 67 · prototype

```
void MarkObject(const class UObjectBase * Object,EObjectMark Marks)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248656)

Комментарий исходника

```
Adds marks to an object

@param	Object	Object to add marks to
@param	Marks	Logical OR of OBJECTMARK_'s to apply
```

<a id="sym-1260209"></a>

## UnMarkObject

Source/Runtime/CoreUObject/Public/UObject/UObjectMarks.h, строка 75 · prototype

```
void UnMarkObject(const class UObjectBase * Object,EObjectMark Marks)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248657)

Комментарий исходника

```
Removes marks from and object

@param	Object	Object to remove marks from
@param	Marks	Logical OR of OBJECTMARK_'s to remove
```

<a id="sym-1260210"></a>

## MarkAllObjects

Source/Runtime/CoreUObject/Public/UObject/UObjectMarks.h, строка 83 · prototype

```
void MarkAllObjects(EObjectMark Marks)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248658)

Комментарий исходника

```
Adds marks to an ALL objects
Note: Some objects, those not accessible via FObjectIterator, will not be marked

@param	Marks	Logical OR of OBJECTMARK_'s to apply
```

<a id="sym-1260211"></a>

## UnMarkAllObjects

Source/Runtime/CoreUObject/Public/UObject/UObjectMarks.h, строка 91 · prototype

```
void UnMarkAllObjects(EObjectMark Marks=OBJECTMARK_ALLMARKS)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248659)

Комментарий исходника

```
Removes marks from ALL objects
Note: Some objects, those not accessible via FObjectIterator, will not be marked

@param	Marks	Logical OR of OBJECTMARK_'s to remove
```

<a id="sym-1260212"></a>

## ObjectHasAnyMarks

Source/Runtime/CoreUObject/Public/UObject/UObjectMarks.h, строка 100 · prototype

```
bool ObjectHasAnyMarks(const class UObjectBase * Object,EObjectMark Marks)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248660)

Комментарий исходника

```
Tests an object for having ANY of a set of marks

@param	Object	Object to test marks on
@param	Marks	Logical OR of OBJECTMARK_'s to test
@return	true if the object has any of the given marks.
```

<a id="sym-1260213"></a>

## ObjectHasAllMarks

Source/Runtime/CoreUObject/Public/UObject/UObjectMarks.h, строка 109 · prototype

```
bool ObjectHasAllMarks(const class UObjectBase * Object,EObjectMark Marks)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248661)

Комментарий исходника

```
Tests an object for having ALL of a set of marks

@param	Object	Object to test marks on
@param	Marks	Logical OR of OBJECTMARK_'s to test
@return	true if the object has any of the given marks.
```

<a id="sym-1260214"></a>

## ObjectGetAllMarks

Source/Runtime/CoreUObject/Public/UObject/UObjectMarks.h, строка 117 · prototype

```
EObjectMark ObjectGetAllMarks(const class UObjectBase * Object)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248662)

Комментарий исходника

```
Returns all of the object marks on a specific object

@param	Object	Object to get marks for
@return	all Marks for an object
```

<a id="sym-1260215"></a>

## GetObjectsWithAllMarks

Source/Runtime/CoreUObject/Public/UObject/UObjectMarks.h, строка 125 · prototype

```
void GetObjectsWithAllMarks(TArray<UObject * > & Results,EObjectMark Marks)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248663)

Комментарий исходника

```
Build an array of objects having ALL of a set of marks

@param	Results		array of objects which have any flag. This array is emptied before we add to it.
@param	Marks		Logical OR of OBJECTMARK_'s to test
```

<a id="sym-1260216"></a>

## GetObjectsWithAnyMarks

Source/Runtime/CoreUObject/Public/UObject/UObjectMarks.h, строка 133 · prototype

```
void GetObjectsWithAnyMarks(TArray<UObject * > & Results,EObjectMark Marks)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248664)

Комментарий исходника

```
Build an array of objects having ANY of a set of marks

@param	Results		array of objects which have any flag. This array is emptied before we add to it.
@param	Marks		Logical OR of OBJECTMARK_'s to test
```

<a id="sym-1260217"></a>

## UE::CoreUObject::Private::FPartialClass::LinkToClass

Source/Runtime/CoreUObject/Public/UObject/UObjectPartials.h, строка 60 · prototype

```
void UE::CoreUObject::Private::FPartialClass::LinkToClass(UClass & PartialClass)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248676)

Комментарий исходника

```
This call will link in the partial into the class (sorted by alignment/name)
```

<a id="sym-1260218"></a>

## UE::CoreUObject::Private::ConstructPartials

Source/Runtime/CoreUObject/Public/UObject/UObjectPartials.h, строка 67 · prototype

```
void UE::CoreUObject::Private::ConstructPartials(const UClass & Class,UObject * Obj)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248677)

Комментарий исходника

```
Run the constructors for partial classes associated with this object/class.
Does not do anything with properties added by the partials as those are in the list owned by the extended class
```

<a id="sym-1260219"></a>

## UE::CoreUObject::Private::BeginDestroyPartials

Source/Runtime/CoreUObject/Public/UObject/UObjectPartials.h, строка 68 · prototype

```
void UE::CoreUObject::Private::BeginDestroyPartials(const UClass & Class,UObject * Obj)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248678)

<a id="sym-1260220"></a>

## UE::CoreUObject::Private::DestructPartials

Source/Runtime/CoreUObject/Public/UObject/UObjectPartials.h, строка 70 · prototype

```
void UE::CoreUObject::Private::DestructPartials(const UClass & Class,UObject * Obj)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248679)

Комментарий исходника

```
UNIMPLEMENTED: IsReadyForFinishDestroy/FinishDestroy
```

<a id="sym-1260221"></a>

## UE::CoreUObject::Private::CallPartialsGetLifetimeReplicatedProps

Source/Runtime/CoreUObject/Public/UObject/UObjectPartials.h, строка 71 · prototype

```
void UE::CoreUObject::Private::CallPartialsGetLifetimeReplicatedProps(const UClass & Class,UObject * Obj,TArray<FLifetimeProperty> & OutLifetimeProps)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248680)

<a id="sym-1260222"></a>

## UObjectStats::IncrementUObjectCount

Source/Runtime/CoreUObject/Public/UObject/UObjectStats.h, строка 18 · function

```
UE_FORCEINLINE_HINT void UObjectStats::IncrementUObjectCount()
```

Передаёт управление GUObjectCount.fetch_add с аргументами 1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает GUObjectCount.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-1260223"></a>

## UObjectStats::DecrementUObjectCount

Source/Runtime/CoreUObject/Public/UObject/UObjectStats.h, строка 23 · function

```
UE_FORCEINLINE_HINT void UObjectStats::DecrementUObjectCount()
```

Передаёт управление GUObjectCount.fetch_sub с аргументами 1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает GUObjectCount.fetch_sub(1, std::memory_order_relaxed)
```

<a id="sym-1260224"></a>

## UObjectStats::GetUObjectCount

Source/Runtime/CoreUObject/Public/UObject/UObjectStats.h, строка 28 · function

```
UE_FORCEINLINE_HINT int32 UObjectStats::GetUObjectCount()
```

Возвращает результат GUObjectCount.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает GUObjectCount.load(std::memory_order_relaxed)
```

<a id="sym-1260225"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/CoreUObject/Public/UObject/UObjectThreadContext.h, строка 34 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogUObjectThreadContext,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1260226"></a>

## FUObjectThreadContext::FUObjectThreadContext

Source/Runtime/CoreUObject/Public/UObject/UObjectThreadContext.h, строка 42 · prototype

```
FUObjectThreadContext::FUObjectThreadContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-1260227"></a>

## FUObjectThreadContext::~FUObjectThreadContext

Source/Runtime/CoreUObject/Public/UObject/UObjectThreadContext.h, строка 43 · prototype

```
FUObjectThreadContext::~FUObjectThreadContext()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248685)

<a id="sym-1260228"></a>

## FUObjectThreadContext::PopInitializer

Source/Runtime/CoreUObject/Public/UObject/UObjectThreadContext.h, строка 53 · function

```
void FUObjectThreadContext::PopInitializer()
```

Передаёт управление InitializerStack.Pop с аргументами EAllowShrinking::No. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает InitializerStack.Pop(EAllowShrinking::No)
```

<a id="sym-1260229"></a>

## FUObjectThreadContext::PushInitializer

Source/Runtime/CoreUObject/Public/UObject/UObjectThreadContext.h, строка 62 · function

```
void FUObjectThreadContext::PushInitializer(FObjectInitializer * Initializer)
```

Передаёт управление InitializerStack.Push с аргументами Initializer. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает InitializerStack.Push(Initializer)
```

<a id="sym-1260230"></a>

## FUObjectThreadContext::TopInitializer

Source/Runtime/CoreUObject/Public/UObject/UObjectThreadContext.h, строка 71 · function

```
FObjectInitializer * FUObjectThreadContext::TopInitializer()
```

AST · строки 71–74

```
73 Возвращает InitializerStack.Num() ? InitializerStack.Last() : nullptr
```

<a id="sym-1260231"></a>

## FUObjectThreadContext::TopInitializerChecked

Source/Runtime/CoreUObject/Public/UObject/UObjectThreadContext.h, строка 80 · function

```
FObjectInitializer & FUObjectThreadContext::TopInitializerChecked()
```

Границы Ctags · строки 80–87

```
82 Если (FObjectInitializer* ObjectInitializerPtr = TopInitializer())
84   Возвращает *ObjectInitializerPtr
86 Возвращает ReportNull()
```

<a id="sym-1260232"></a>

## FUObjectThreadContext::GetSerializeContext

Source/Runtime/CoreUObject/Public/UObject/UObjectThreadContext.h, строка 116 · function

```
FUObjectSerializeContext * FUObjectThreadContext::GetSerializeContext()
```

AST · строки 116–119

```
118 Возвращает SerializeContext
```

<a id="sym-1260233"></a>

## FUObjectThreadContext::ReportNull

Source/Runtime/CoreUObject/Public/UObject/UObjectThreadContext.h, строка 123 · prototype

```
FObjectInitializer & FUObjectThreadContext::ReportNull()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248686)

Комментарий исходника

```
Report that the current ObjectInitializer is null.
```

<a id="sym-1260234"></a>

## FUObjectSerializeContext::FUObjectSerializeContext

Source/Runtime/CoreUObject/Public/UObject/UObjectThreadContext.h, строка 137 · prototype

```
FUObjectSerializeContext::FUObjectSerializeContext()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248687)

Комментарий исходника

```
Constructor
```

<a id="sym-1260235"></a>

## FUObjectSerializeContext::~FUObjectSerializeContext

Source/Runtime/CoreUObject/Public/UObject/UObjectThreadContext.h, строка 140 · prototype

```
FUObjectSerializeContext::~FUObjectSerializeContext()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248688)

Комментарий исходника

```
Destructor
```

<a id="sym-1260236"></a>

## FUObjectSerializeContext::AddLoadedObject

Source/Runtime/CoreUObject/Public/UObject/UObjectThreadContext.h, строка 197 · prototype

```
void FUObjectSerializeContext::AddLoadedObject(UObject * InObject)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248692)

Комментарий исходника

```
Adds a new loaded object
```

<a id="sym-1260237"></a>

## FUObjectSerializeContext::AddUniqueLoadedObjects

Source/Runtime/CoreUObject/Public/UObject/UObjectThreadContext.h, строка 198 · prototype

```
void FUObjectSerializeContext::AddUniqueLoadedObjects(const TArray<UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248691)

<a id="sym-1260238"></a>

## FUObjectSerializeContext::HasStartedLoading

Source/Runtime/CoreUObject/Public/UObject/UObjectThreadContext.h, строка 201 · function

```
bool FUObjectSerializeContext::HasStartedLoading() const
```

Результат определяет оператор > для левого операнда ObjBeginLoadCount и правого операнда 0.

AST · строки 201–204

```
203 Возвращает ObjBeginLoadCount > 0
```

<a id="sym-1260239"></a>

## FUObjectSerializeContext::GetBeginLoadCount

Source/Runtime/CoreUObject/Public/UObject/UObjectThreadContext.h, строка 205 · function

```
int32 FUObjectSerializeContext::GetBeginLoadCount() const
```

AST · строки 205–208

```
207 Возвращает ObjBeginLoadCount
```

<a id="sym-1260240"></a>

## FUObjectSerializeContext::IncrementBeginLoadCount

Source/Runtime/CoreUObject/Public/UObject/UObjectThreadContext.h, строка 210 · prototype

```
int32 FUObjectSerializeContext::IncrementBeginLoadCount()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248689)

<a id="sym-1260241"></a>

## FUObjectSerializeContext::DecrementBeginLoadCount

Source/Runtime/CoreUObject/Public/UObject/UObjectThreadContext.h, строка 211 · prototype

```
int32 FUObjectSerializeContext::DecrementBeginLoadCount()
```

[Разбор связанной реализации](symbols-1249.md#sym-1248690)

<a id="sym-1260242"></a>

## FUObjectSerializeContext::IncrementImportCount

Source/Runtime/CoreUObject/Public/UObject/UObjectThreadContext.h, строка 213 · function

```
int32 FUObjectSerializeContext::IncrementImportCount()
```

AST · строки 213–216

```
215 Возвращает ++ImportCount
```

<a id="sym-1260243"></a>

## FUObjectSerializeContext::ResetImportCount

Source/Runtime/CoreUObject/Public/UObject/UObjectThreadContext.h, строка 217 · function

```
void FUObjectSerializeContext::ResetImportCount()
```

Выполняет присваивание ImportCount из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 217–220

```
219 Записывает в ImportCount значение 0
```

<a id="sym-1260244"></a>

## FUObjectSerializeContext::IncrementForcedExportCount

Source/Runtime/CoreUObject/Public/UObject/UObjectThreadContext.h, строка 222 · function

```
int32 FUObjectSerializeContext::IncrementForcedExportCount()
```

AST · строки 222–225

```
224 Возвращает ++ForcedExportCount
```

<a id="sym-1260245"></a>

## FUObjectSerializeContext::ResetForcedExports

Source/Runtime/CoreUObject/Public/UObject/UObjectThreadContext.h, строка 226 · function

```
void FUObjectSerializeContext::ResetForcedExports()
```

Выполняет присваивание ForcedExportCount из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 226–229

```
228 Записывает в ForcedExportCount значение 0
```

<a id="sym-1260246"></a>

## FUObjectSerializeContext::HasPendingImportsOrForcedExports

Source/Runtime/CoreUObject/Public/UObject/UObjectThreadContext.h, строка 231 · function

```
bool FUObjectSerializeContext::HasPendingImportsOrForcedExports() const
```

AST · строки 231–234

```
233 Возвращает ImportCount || ForcedExportCount
```

<a id="sym-1260247"></a>

## FUObjectSerializeContext::HasLoadedObjects

Source/Runtime/CoreUObject/Public/UObject/UObjectThreadContext.h, строка 236 · function

```
bool FUObjectSerializeContext::HasLoadedObjects() const
```

AST · строки 236–239

```
238 Возвращает !!ObjectsLoaded.Num()
```

<a id="sym-1260248"></a>

## FUObjectSerializeContext::PRIVATE_PatchNewObjectIntoExport

Source/Runtime/CoreUObject/Public/UObject/UObjectThreadContext.h, строка 241 · prototype

```
bool FUObjectSerializeContext::PRIVATE_PatchNewObjectIntoExport(UObject * OldObject,UObject * NewObject)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248693)

<a id="sym-1260249"></a>

## FUObjectSerializeContext::PRIVATE_GetObjectsLoadedInternalUseOnly

Source/Runtime/CoreUObject/Public/UObject/UObjectThreadContext.h, строка 244 · function

```
TArray<UObject * > & FUObjectSerializeContext::PRIVATE_GetObjectsLoadedInternalUseOnly()
```

Границы Ctags · строки 244–247

```
246 Возвращает ObjectsLoaded
```

<a id="sym-1260250"></a>

## FUObjectSerializeContext::AppendLoadedObjectsAndEmpty

Source/Runtime/CoreUObject/Public/UObject/UObjectThreadContext.h, строка 249 · function

```
void FUObjectSerializeContext::AppendLoadedObjectsAndEmpty(TArray<UObject * > & InLoadedObject)
```

AST · строки 249–253

```
251 Вызывает InLoadedObject.Append(ObjectsLoaded)
252 Вызывает ObjectsLoaded.Reset()
```

<a id="sym-1260251"></a>

## FUObjectSerializeContext::ReserveObjectsLoaded

Source/Runtime/CoreUObject/Public/UObject/UObjectThreadContext.h, строка 255 · function

```
void FUObjectSerializeContext::ReserveObjectsLoaded(int32 InReserveSize)
```

Передаёт управление ObjectsLoaded.Reserve с аргументами InReserveSize. Сам вызов записан как отдельная инструкция.

AST · строки 255–258

```
257 Вызывает ObjectsLoaded.Reserve(InReserveSize)
```

<a id="sym-1260252"></a>

## FUObjectSerializeContext::GetNumObjectsLoaded

Source/Runtime/CoreUObject/Public/UObject/UObjectThreadContext.h, строка 260 · function

```
int32 FUObjectSerializeContext::GetNumObjectsLoaded() const
```

Возвращает результат ObjectsLoaded.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–263

```
262 Возвращает ObjectsLoaded.Num()
```

<a id="sym-1260253"></a>

## FUObjectSerializeContext::AddDelayedLinkerClosePackage

Source/Runtime/CoreUObject/Public/UObject/UObjectThreadContext.h, строка 265 · function

```
void FUObjectSerializeContext::AddDelayedLinkerClosePackage(class FLinkerLoad * InLinker)
```

Передаёт управление DelayedLinkerClosePackages.AddUnique с аргументами InLinker. Сам вызов записан как отдельная инструкция.

AST · строки 265–268

```
267 Вызывает DelayedLinkerClosePackages.AddUnique(InLinker)
```

<a id="sym-1260254"></a>

## FUObjectSerializeContext::RemoveDelayedLinkerClosePackage

Source/Runtime/CoreUObject/Public/UObject/UObjectThreadContext.h, строка 270 · function

```
void FUObjectSerializeContext::RemoveDelayedLinkerClosePackage(class FLinkerLoad * InLinker)
```

Передаёт управление DelayedLinkerClosePackages.Remove с аргументами InLinker. Сам вызов записан как отдельная инструкция.

AST · строки 270–273

```
272 Вызывает DelayedLinkerClosePackages.Remove(InLinker)
```

<a id="sym-1260255"></a>

## FUObjectSerializeContext::MoveDelayedLinkerClosePackages

Source/Runtime/CoreUObject/Public/UObject/UObjectThreadContext.h, строка 275 · function

```
void FUObjectSerializeContext::MoveDelayedLinkerClosePackages(TArray<class FLinkerLoad * > & OutDelayedLinkerClosePackages)
```

AST · строки 275–278

```
277 Записывает в OutDelayedLinkerClosePackages значение MoveTemp(DelayedLinkerClosePackages)
```

<a id="sym-1260256"></a>

## FUObjectSerializeContext::AddRef

Source/Runtime/CoreUObject/Public/UObject/UObjectThreadContext.h, строка 282 · function

```
int32 FUObjectSerializeContext::AddRef()
```

AST · строки 282–285

```
284 Возвращает ++RefCount
```

<a id="sym-1260257"></a>

## FUObjectSerializeContext::Release

Source/Runtime/CoreUObject/Public/UObject/UObjectThreadContext.h, строка 286 · function

```
int32 FUObjectSerializeContext::Release()
```

AST · строки 286–295

```
288 Объявляет — int32 CurrentRefCount = --RefCount;
289 Вызывает check(CurrentRefCount >= 0)
290 Если (CurrentRefCount == 0)
292   Операция — delete this
294 Возвращает CurrentRefCount
```

<a id="sym-1260258"></a>

## FUObjectSerializeContext::GetRefCount

Source/Runtime/CoreUObject/Public/UObject/UObjectThreadContext.h, строка 296 · function

```
int32 FUObjectSerializeContext::GetRefCount() const
```

AST · строки 296–299

```
298 Возвращает RefCount
```

<a id="sym-1260259"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 87 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogType,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1260260"></a>

## UE::CoreUObject::Private::GetNonNullableBehavior

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 98 · prototype

```
ENonNullableBehavior UE::CoreUObject::Private::GetNonNullableBehavior()
```

[Разбор связанной реализации](symbols-1246.md#sym-1245595)

<a id="sym-1260261"></a>

## UE::CoreUObject::Private::ImportEnumFromBuffer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 165 · prototype

```
const TCHAR * UE::CoreUObject::Private::ImportEnumFromBuffer(UEnum * Enum,const FProperty * PropertyToSet,const FNumericProperty * UnderlyingProp,const TCHAR * PropertyClassName,const TCHAR * Buffer,void * ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,FOutputDevice * ErrorText)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242992)

Комментарий исходника

```
Defined in EnumProperty.cpp and used by both FEnumProperty and FByteProperty.
They don't have an API macro because they're not intended to be called outside of CoreUObject.
```

<a id="sym-1260262"></a>

## UE::CoreUObject::Private::ExportEnumToBuffer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 167 · prototype

```
void UE::CoreUObject::Private::ExportEnumToBuffer(const UEnum * Enum,const FProperty * Prop,const FNumericProperty * NumericProp,FString & ValueStr,const void * PropertyValueOrContainer,EPropertyPointerType PropertyPointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242993)

<a id="sym-1260263"></a>

## FProperty::DECLARE_FIELD_API

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 175 · prototype

```
FProperty::DECLARE_FIELD_API(FProperty,FField,CASTCLASS_FProperty,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-312)

<a id="sym-1260264"></a>

## FProperty::FProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 244 · prototype

```
FProperty::FProperty(FFieldVariant InOwner,const FName & InName)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245383)

Комментарий исходника

```
Constructors.
```

<a id="sym-1260265"></a>

## FProperty::FProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 246 · function

```
FProperty::FProperty(FFieldVariant InOwner,const FName & InName,EObjectFlags InObjectFlags)
```

AST · строки 246–246

```
246 Инициализирует — : FProperty(InOwner, InName)
246 Пустое тело функции.
```

<a id="sym-1260266"></a>

## FProperty::FProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 253 · prototype

```
FProperty::FProperty(FFieldVariant InOwner,const UECodeGen_Private::FPropertyParamsBaseWithOffset & Prop,EPropertyFlags AdditionalPropertyFlags=CPF_None)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245384)

Комментарий исходника

```
Constructor used for constructing compiled-in properties
@param InOwner Owner of the property
@param PropBase Pointer to the compiled in structure describing the property
```

<a id="sym-1260267"></a>

## FProperty::FProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 260 · prototype

```
FProperty::FProperty(FFieldVariant InOwner,const UECodeGen_Private::FPropertyParamsBaseWithoutOffset & Prop,EPropertyFlags AdditionalPropertyFlags=CPF_None)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245385)

Комментарий исходника

```
Constructor used for constructing compiled-in properties
@param InOwner Owner of the property
@param PropBase Pointer to the compiled in structure describing the property
```

<a id="sym-1260268"></a>

## FProperty::FProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 264 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS  FProperty::FProperty(UE::CodeGen::ConstInit::FPropertyParams InParams)
```

AST · строки 264–281

```
265 Инициализирует — : Super(ConstEval, InParams.Owner, InParams.NextProperty, InParams.NameUTF8) , ArrayDim(InParams.ArrayDim) , ElementSize(InParams.ElementSize) , PropertyFlags(InParams.PropertyFlags) , RepIndex(0) , BlueprintReplicationCondition() #if WITH_METADATA , NumMetaDataParams(InParams.MetaData.Num()) #endif , Offset_Internal(InParams.Offset) , PropertyLinkNext(nullptr) #if WITH_METADATA , MetaDataParams(InParams.MetaData.GetData()) #endif , RepNotifyFuncNameUTF8(InParams.RepNotifyFuncUTF8)
280 Пустое тело функции.
```

<a id="sym-1260269"></a>

## FProperty::InitializeConstInitProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 283 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FProperty::InitializeConstInitProperty(UStruct * InStructOwner)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242589)

<a id="sym-1260270"></a>

## FProperty::InitializeConstInitProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 284 · prototype

```
void FProperty::InitializeConstInitProperty(FProperty * InPropertyOwner)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242590)

<a id="sym-1260271"></a>

## FProperty::FProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 288 · prototype

```
FProperty::FProperty(UField * InField)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245386)

<a id="sym-1260272"></a>

## FProperty::SetElementSize

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 292 · prototype

```
void FProperty::SetElementSize(int32 NewSize)
```

Комментарий исходника

```
ElementSize accessors to facilitate underlying type change
```

<a id="sym-1260273"></a>

## FProperty::GetElementSize

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 293 · function

```
int32 FProperty::GetElementSize() const
```

AST с фрагментами · строки 293–298

```
295 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return ElementSize;
297 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1260274"></a>

## FProperty::Serialize

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 301 · prototype

```
void FProperty::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245388)

Комментарий исходника

```
UObject interface
```

<a id="sym-1260275"></a>

## FProperty::PostDuplicate

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 305 · prototype

```
void FProperty::PostDuplicate(const FField & InField)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245389)

Комментарий исходника

```
FField interface
```

<a id="sym-1260276"></a>

## FProperty::ImportSingleProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 318 · prototype

```
const TCHAR * FProperty::ImportSingleProperty(const TCHAR * Str,void * DestData,const UStruct * ObjectStruct,UObject * SubobjectOuter,int32 PortFlags,FOutputDevice * Warn,TArray<struct FDefinedProperty> & DefinedProperties)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245434)

Комментарий исходника

```
parses and imports a text definition of a single property's value (if array, may be an individual element)
also includes parsing of special operations for array properties (Add/Remove/RemoveIndex/Empty)
@param Str	the string to parse
@param DestData	base location the parsed property should place its data (DestData + ParsedProperty->Offset)
@param ObjectStruct	the struct containing the valid fields
@param SubobjectOuter	owner of DestData and any subobjects within it
@param PortFlags	property import flags
@param Warn	output device for any error messages
@param DefinedProperties (out)	list of properties/indices that have been parsed by previous calls, so duplicate definitions cause an error
@return pointer to remaining text in the stream (even on failure, but on failure it may not be advanced past the entire key/value pair)
```

<a id="sym-1260277"></a>

## FProperty::FindRedirectedPropertyName

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 322 · prototype

```
FName FProperty::FindRedirectedPropertyName(const UStruct * ObjectStruct,FName OldName)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245437)

Комментарий исходника

```
Gets a redirected property name, will return NAME_None if no redirection was found
```

<a id="sym-1260278"></a>

## FProperty::GetNameCPP

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 330 · prototype

```
FString FProperty::GetNameCPP() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245402)

Комментарий исходника

```
Returns the C++ name of the property, including the _DEPRECATED suffix if the
property is deprecated.

@return C++ name of property
```

<a id="sym-1260279"></a>

## FProperty::GetCPPMacroType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 333 · prototype

```
FString FProperty::GetCPPMacroType(FString & ExtendedTypeText) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245403)

Комментарий исходника

```
UHT interface
```

<a id="sym-1260280"></a>

## FProperty::GetCPPType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 341 · prototype

```
FString FProperty::GetCPPType(FString * ExtendedTypeText=NULL,uint32 CPPExportFlags=0) const
```

Явное объявление · строки 341–341

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1260281"></a>

## FProperty::GetUPropertyWrapper

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 346 · prototype

```
UPropertyWrapper * FProperty::GetUPropertyWrapper()
```

[Разбор связанной реализации](symbols-1246.md#sym-1245445)

Комментарий исходника

```
Gets the wrapper object for this property or creates one if it doesn't exist yet
```

<a id="sym-1260282"></a>

## FProperty::HasSetter

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 350 · function

```
bool FProperty::HasSetter() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 350–353

```
352 Возвращает false
```

<a id="sym-1260283"></a>

## FProperty::HasGetter

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 355 · function

```
bool FProperty::HasGetter() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 355–358

```
357 Возвращает false
```

<a id="sym-1260284"></a>

## FProperty::HasSetterOrGetter

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 360 · function

```
bool FProperty::HasSetterOrGetter() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 360–363

```
362 Возвращает false
```

<a id="sym-1260285"></a>

## FProperty::CallSetter

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 369 · function

```
void FProperty::CallSetter(void * Container,const void * InValue) const
```

AST · строки 369–372

```
371 Вызывает checkf(HasSetter(), TEXT("Calling a setter on %s but it doesn't have one"), *GetFullName())
```

<a id="sym-1260286"></a>

## FProperty::CallGetter

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 378 · function

```
void FProperty::CallGetter(const void * Container,void * OutValue) const
```

AST · строки 378–381

```
380 Вызывает checkf(HasGetter(), TEXT("Calling a getter on %s but it doesn't have one"), *GetFullName())
```

<a id="sym-1260287"></a>

## FProperty::Visit

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 384 · prototype

```
EPropertyVisitorControlFlow FProperty::Visit(const FPropertyVisitorData & Data,const TFunctionRef<EPropertyVisitorControlFlow (const FPropertyVisitorPath &,const FPropertyVisitorData &)> InFunc) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245416)

<a id="sym-1260288"></a>

## FProperty::Visit

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 394 · prototype

```
EPropertyVisitorControlFlow FProperty::Visit(const FPropertyVisitorData & Data,const TFunctionRef<EPropertyVisitorControlFlow (const FPropertyVisitorContext &)> InFunc) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245418)

Комментарий исходника

```
Visits this property and allows recursion into the inner properties
This method allows callers to visit inner properties without knowing about its container type as opposed to TPropertyIterator.
This visit property pattern facilitates the recursion into user defined properties and allows users to add specific visit logic on UStruct via traits. 
@param Data to the property to visit
@param InFunc to call on each visited property, the return value controls what is the next behavior once this property has been visited
@return the new action to take one visited this property
```

<a id="sym-1260289"></a>

## FProperty::Visit

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 404 · prototype

```
EPropertyVisitorControlFlow FProperty::Visit(FPropertyVisitorContext & Context,const TFunctionRef<EPropertyVisitorControlFlow (const FPropertyVisitorContext &)> InFunc) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245419)

Комментарий исходника

```
Visits this property and allows recursion into the inner properties
This method allows callers to visit inner properties without knowing about its container type as opposed to TPropertyIterator.
This visit property pattern facilitates the recursion into user defined properties and allows users to add specific visit logic on UStruct via traits. 
@param Context which containes the path that was computed until we reached this property and the sata to the property to visit
@param InFunc to call on each visited property, the return value controls what is the next behavior once this property has been visited
@return the new action to take one visited this property
```

<a id="sym-1260290"></a>

## FProperty::ResolveVisitedPathInfo

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 410 · prototype

```
void * FProperty::ResolveVisitedPathInfo(void * Data,const FPropertyVisitorInfo & Info) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245420)

Комментарий исходника

```
Attempt to resolve the given inner path info against this outer property to get the inner property value.
@return The inner property value, or null if the path info is incompatible/missing on this property.
```

<a id="sym-1260291"></a>

## FProperty::SetupOffset

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 416 · prototype

```
int32 FProperty::SetupOffset()
```

[Разбор связанной реализации](symbols-1246.md#sym-1245421)

Комментарий исходника

```
Set the alignment offset for this property 
@return the size of the structure including this newly added property
```

<a id="sym-1260292"></a>

## FProperty::SetOffset_Internal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 423 · prototype

```
void FProperty::SetOffset_Internal(int32 NewOffset)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245422)

Комментарий исходника

```
Set the alignment offset for this property - added for FMapProperty
```

<a id="sym-1260293"></a>

## FProperty::Init

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 428 · prototype

```
void FProperty::Init()
```

[Разбор связанной реализации](symbols-1246.md#sym-1245387)

Комментарий исходника

```
Initializes internal state.
```

<a id="sym-1260294"></a>

## FProperty::GetIndexInOwner

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 433 · function

```
UE_INTERNAL UE_FORCEINLINE_HINT int32 FProperty::GetIndexInOwner() const
```

AST · строки 433–436

```
435 Возвращает IndexInOwner
```

<a id="sym-1260295"></a>

## FProperty::SetIndexInOwner

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 439 · function

```
UE_INTERNAL UE_FORCEINLINE_HINT void FProperty::SetIndexInOwner(int32 Index)
```

Выполняет присваивание IndexInOwner из Index. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 439–442

```
441 Записывает в IndexInOwner значение Index
```

<a id="sym-1260296"></a>

## FProperty::GetOffset_ForDebug

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 446 · function

```
UE_FORCEINLINE_HINT int32 FProperty::GetOffset_ForDebug() const
```

AST · строки 446–449

```
448 Возвращает Offset_Internal
```

<a id="sym-1260297"></a>

## FProperty::GetOffset_ForUFunction

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 451 · function

```
UE_FORCEINLINE_HINT int32 FProperty::GetOffset_ForUFunction() const
```

AST · строки 451–454

```
453 Возвращает Offset_Internal
```

<a id="sym-1260298"></a>

## FProperty::GetOffset_ForGC

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 456 · function

```
UE_FORCEINLINE_HINT int32 FProperty::GetOffset_ForGC() const
```

AST · строки 456–459

```
458 Возвращает Offset_Internal
```

<a id="sym-1260299"></a>

## FProperty::GetOffset_ForInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 461 · function

```
UE_FORCEINLINE_HINT int32 FProperty::GetOffset_ForInternal() const
```

AST · строки 461–464

```
463 Возвращает Offset_Internal
```

<a id="sym-1260300"></a>

## FProperty::GetOffset_ReplaceWith_ContainerPtrToValuePtr

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 466 · function

```
UE_FORCEINLINE_HINT int32 FProperty::GetOffset_ReplaceWith_ContainerPtrToValuePtr() const
```

AST · строки 466–469

```
468 Возвращает Offset_Internal
```

<a id="sym-1260301"></a>

## FProperty::LinkWithoutChangingOffset

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 471 · function

```
void FProperty::LinkWithoutChangingOffset(FArchive & Ar)
```

Передаёт управление LinkInternal с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 471–474

```
473 Вызывает LinkInternal(Ar)
```

<a id="sym-1260302"></a>

## FProperty::Link

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 476 · function

```
int32 FProperty::Link(FArchive & Ar)
```

AST · строки 476–480

```
478 Вызывает LinkInternal(Ar)
479 Возвращает SetupOffset()
```

<a id="sym-1260303"></a>

## FProperty::InitializeMetaData

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 484 · prototype

```
void FProperty::InitializeMetaData()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242591)

Комментарий исходника

```
Move metadata from static memory into metadata object on package
```

<a id="sym-1260304"></a>

## FProperty::LinkInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 488 · prototype

```
void FProperty::LinkInternal(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245413)

<a id="sym-1260305"></a>

## FProperty::ConvertFromType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 506 · prototype

```
EConvertFromTypeResult FProperty::ConvertFromType(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot,uint8 * Data,const UStruct * DefaultsStruct,const uint8 * Defaults)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245414)

Комментарий исходника

```
Allows a property to implement backwards compatibility handling for tagged properties

@param	Tag			property tag of the loading data
@param	Ar			the archive the data is being loaded from
@param	Data		a pointer to the container to write the loaded data to
@param	DefaultsStruct 
@param	Defaults	if available, a pointer to the container containing the default value for this property, or null

@return	A state which tells the tagged property system how the property dealt with the data.
		Converted:        the function handled conversion.
		CannotConvert:    the tag is not something that the property can convert.
		Serialized:       the function handled serialization without conversion.
		UseSerializeItem: no conversion was done on the property - this can mean that the tag is correct and normal serialization applies or that the tag is incompatible.
```

<a id="sym-1260306"></a>

## FProperty::Identical

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 517 · prototype

```
bool FProperty::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags=0) const
```

Явное объявление · строки 517–517

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1260307"></a>

## FProperty::Identical_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 528 · function

```
bool FProperty::Identical_InContainer(TNotNull<const void * > A,const void * B,int32 ArrayIndex=0,uint32 PortFlags=0) const
```

AST · строки 528–531

```
530 Возвращает Identical(ContainerPtrToValuePtr<void>(A, ArrayIndex), B ? ContainerPtrToValuePtr<void>(B, ArrayIndex) : nullptr, PortFlags)
```

<a id="sym-1260308"></a>

## FProperty::SerializeBinProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 540 · function

```
void FProperty::SerializeBinProperty(FStructuredArchive::FSlot Slot,TNotNull<void * > Data,int32 ArrayIdx=-1)
```

AST · строки 540–554

```
542 Объявляет — FStructuredArchive::FStream Stream = Slot.EnterStream();
543 Если ( ShouldSerializeValue(Slot.GetUnderlyingArchive()) )
545   Объявляет — const int32 LoopMin = ArrayIdx < 0 ? 0 : ArrayIdx;
546   Объявляет — const int32 LoopMax = ArrayIdx < 0 ? ArrayDim : ArrayIdx + 1;
547   Цикл — for (int32 Idx = LoopMin; Idx < LoopMax; Idx++)
550     Объявляет — FSerializedPropertyScope SerializedProperty(Slot.GetUnderlyingArchive(), this);
551     Вызывает SerializeItem(Stream.EnterElement(), ContainerPtrToValuePtr<void>(Data, Idx))
```

<a id="sym-1260309"></a>

## FProperty::SerializeNonMatchingBinProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 563 · function

```
void FProperty::SerializeNonMatchingBinProperty(FStructuredArchive::FSlot Slot,TNotNull<void * > Data,void const * DefaultData,UStruct * DefaultStruct)
```

AST · строки 563–581

```
565 Объявляет — FArchive& UnderlyingArchive = Slot.GetUnderlyingArchive();
566 Объявляет — FStructuredArchive::FStream Stream = Slot.EnterStream();
568 Если ( ShouldSerializeValue(UnderlyingArchive) )
570   Цикл — for (int32 Idx = 0; Idx < ArrayDim; Idx++)
572     Объявляет — void* Target = ContainerPtrToValuePtr<void>(Data, Idx);
573     Объявляет — void const* Default = ContainerPtrToValuePtrForDefaults<void>(DefaultStruct, DefaultData, Idx);
574     Если ( !Identical(Target, Default, UnderlyingArchive.GetPortFlags()) )
576       Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, this);
577       Вызывает SerializeItem( Stream.EnterElement(), Target, Default )
```

<a id="sym-1260310"></a>

## FProperty::SerializeItem

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 583 · prototype

```
void FProperty::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > Value,void const * Defaults=nullptr) const
```

Явное объявление · строки 583–583

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1260311"></a>

## FProperty::NetSerializeItem

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 584 · prototype

```
bool FProperty::NetSerializeItem(FArchive & Ar,UPackageMap * Map,TNotNull<void * > Data,TArray<uint8> * MetaData=nullptr) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245406)

<a id="sym-1260312"></a>

## FProperty::SupportsNetSharedSerialization

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 585 · prototype

```
bool FProperty::SupportsNetSharedSerialization() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245407)

<a id="sym-1260313"></a>

## FProperty::ExportTextItem_Direct

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 587 · function

```
void FProperty::ExportTextItem_Direct(FString & ValueStr,TNotNull<const void * > PropertyValue,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope=nullptr) const
```

Передаёт управление ExportText_Internal с аргументами ValueStr, PropertyValue, EPropertyPointerType::Direct, DefaultValue, Parent, PortFlags, ExportRootScope. Сам вызов записан как отдельная инструкция.

AST · строки 587–590

```
589 Вызывает ExportText_Internal(ValueStr, PropertyValue, EPropertyPointerType::Direct, DefaultValue, Parent, PortFlags, ExportRootScope)
```

<a id="sym-1260314"></a>

## FProperty::ExportTextItem_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 592 · function

```
void FProperty::ExportTextItem_InContainer(FString & ValueStr,TNotNull<const void * > Container,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope=nullptr) const
```

Передаёт управление ExportText_Internal с аргументами ValueStr, Container, EPropertyPointerType::Container, DefaultValue, Parent, PortFlags, ExportRootScope. Сам вызов записан как отдельная инструкция.

AST · строки 592–595

```
594 Вызывает ExportText_Internal(ValueStr, Container, EPropertyPointerType::Container, DefaultValue, Parent, PortFlags, ExportRootScope)
```

<a id="sym-1260315"></a>

## FProperty::ImportText_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 606 · function

```
const TCHAR * FProperty::ImportText_InContainer(const TCHAR * Buffer,TNotNull<void * > Container,UObject * OwnerObject,int32 PortFlags,FOutputDevice * ErrorText=(FOutputDevice *)GWarn) const
```

AST · строки 606–614

```
608 Если (!ValidateImportFlags(PortFlags, ErrorText) || Buffer == nullptr)
610   Возвращает nullptr
612 Обновляет PortFlags операцией |= с EPropertyPortFlags::PPF_UseDeprecatedProperties
613 Возвращает ImportText_Internal(Buffer, Container, EPropertyPointerType::Container, OwnerObject, PortFlags, ErrorText)
```

<a id="sym-1260316"></a>

## FProperty::ImportText_Direct

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 625 · function

```
const TCHAR * FProperty::ImportText_Direct(const TCHAR * Buffer,TNotNull<void * > PropertyPtr,UObject * OwnerObject,int32 PortFlags,FOutputDevice * ErrorText=(FOutputDevice *)GWarn) const
```

AST · строки 625–633

```
627 Если (!ValidateImportFlags(PortFlags, ErrorText) || Buffer == NULL)
629   Возвращает NULL
631 Обновляет PortFlags операцией |= с EPropertyPortFlags::PPF_UseDeprecatedProperties
632 Возвращает ImportText_Internal(Buffer, PropertyPtr, EPropertyPointerType::Direct, OwnerObject, PortFlags, ErrorText)
```

<a id="sym-1260317"></a>

## FProperty::SetValue_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 635 · function

```
void FProperty::SetValue_InContainer(void * OutContainer,const void * InValue) const
```

AST · строки 635–645

```
637 Если (!HasSetter())
639   Вызывает CopyCompleteValue(ContainerVoidPtrToValuePtrInternal(OutContainer, 0), InValue)
641 Иначе
643   Вызывает CallSetter(OutContainer, InValue)
```

<a id="sym-1260318"></a>

## FProperty::GetValue_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 646 · function

```
void FProperty::GetValue_InContainer(void const * InContainer,void * OutValue) const
```

AST · строки 646–656

```
648 Если (!HasGetter())
650   Вызывает CopyCompleteValue(OutValue, ContainerVoidPtrToValuePtrInternal((void*)InContainer, 0))
652 Иначе
654   Вызывает CallGetter(InContainer, OutValue)
```

<a id="sym-1260319"></a>

## FProperty::SetSingleValue_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 664 · prototype

```
void FProperty::SetSingleValue_InContainer(void * OutContainer,const void * InValue,int32 ArrayIndex) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245427)

Комментарий исходника

```
Copies a single value to the property even if the property represents a static array of values
@param OutContainer Instance owner of the property
@param InValue Pointer to the memory that the value will be copied from. Must be at least ElementSize big
@param ArrayIndex Index into the static array to copy the value from. If the property is not a static array it should be 0
```

<a id="sym-1260320"></a>

## FProperty::GetSingleValue_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 672 · prototype

```
void FProperty::GetSingleValue_InContainer(const void * InContainer,void * OutValue,int32 ArrayIndex) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245428)

Комментарий исходника

```
Copies a single value to OutValue even if the property represents a static array of values
@param InContainer Instance owner of the property
@param OutValue Pointer to the memory that the value will be copied to. Must be at least ElementSize big
@param ArrayIndex Index into the static array to copy the value from. If the property is not a static array it should be 0
```

<a id="sym-1260321"></a>

## FProperty::AllocateAndInitializeValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 675 · prototype

```
void * FProperty::AllocateAndInitializeValue() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245424)

Комментарий исходника

```
Allocates and initializes memory to hold a value this property represents
```

<a id="sym-1260322"></a>

## FProperty::DestroyAndFreeValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 678 · prototype

```
void FProperty::DestroyAndFreeValue(void * InMemory) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245425)

Комментарий исходника

```
Destroys and frees memory with a value this property represents
```

<a id="sym-1260323"></a>

## FProperty::PerformOperationWithSetter

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 686 · prototype

```
void FProperty::PerformOperationWithSetter(void * OutContainer,void * DirectPropertyAddress,TFunctionRef<void (void *)> DirectValueAccessFunc) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245429)

Комментарий исходника

```
Helper function for setting container / struct property value and performing operation directly on the value memory
@param OutContainer Pointer to the container that owns the property. Can be null but then setters and getters will not be used.
@param DirectPropertyAddress Direct property value address. Can be null only if OutContainer is a valid pointer.
@param DirectValueAccessFunc Function that manipulates directly on property value address. The value address can be different than the passed in DirectPropertyAddress if setters and getters are present and OutContainer pointer is valid.
```

<a id="sym-1260324"></a>

## FProperty::PerformOperationWithGetter

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 694 · prototype

```
void FProperty::PerformOperationWithGetter(void * OutContainer,const void * DirectPropertyAddress,TFunctionRef<void (const void *)> DirectValueAccessFunc) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245430)

Комментарий исходника

```
Helper function for getting container / struct property value and performing operation directly on the value memory
@param OutContainer Pointer to the container that owns the property. Can be null but then setters and getters will not be used.
@param DirectPropertyAddress Direct property value address. Can be null only if OutContainer is a valid pointer.
@param DirectValueAccessFunc Function that manipulates directly on property value address. The value address can be different than the passed in DirectPropertyAddress if setters and getters are present and OutContainer pointer is valid.
```

<a id="sym-1260325"></a>

## FProperty::GetValueAddressAtIndex_Direct

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 702 · prototype

```
void * FProperty::GetValueAddressAtIndex_Direct(const FProperty * Inner,void * InValueAddress,int32 Index) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245426)

Комментарий исходника

```
Gets value address at given index inside of a static array or container
@param InValueAddress address of the value represented by this property
@param Index into the static array or container
@returns address of the value at given index
```

<a id="sym-1260326"></a>

## FProperty::AppendSchemaHash

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 716 · prototype

```
void FProperty::AppendSchemaHash(FBlake3 & Builder,bool bSkipEditorOnly) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245408)

Комментарий исходника

```
Updates the given HashBuilder with name and type information of this Property.
Contract: the hashed data is different from any property that serializes differently in Tagged Property Serialization.
If necessary to follow the contract, subclasses should override and add further information after calling
Super::AppendSchemaHash. e.g. FStructProperty needs to append the schema hash of its UStruct.

@param HashBuilder The builder to Update with property information
@param bSkipEditorOnly Used by subclasses with sub- properties that may be editor-only.
                       If true, sub- properties that are editor-only should not be appended to the hash.
                       This property's base data is appended without regard for bSkipEditorOnly.
```

<a id="sym-1260327"></a>

## FProperty::ExportText_Internal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 720 · prototype

```
void FProperty::ExportText_Internal(FString & ValueStr,TNotNull<const void * > PropertyValueOrContainer,EPropertyPointerType PointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope=nullptr) const
```

Явное объявление · строки 720–720

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1260328"></a>

## FProperty::ImportText_Internal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 721 · prototype

```
const TCHAR * FProperty::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PointerType,UObject * OwnerObject,int32 PortFlags,FOutputDevice * ErrorText) const
```

Явное объявление · строки 721–721

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1260329"></a>

## FProperty::ExportText_Direct

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 725 · prototype

```
bool FProperty::ExportText_Direct(FString & ValueStr,TNotNull<const void * > Data,const void * Delta,UObject * Parent,int32 PortFlags,UObject * ExportRootScope=nullptr) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245404)

<a id="sym-1260330"></a>

## FProperty::ExportText_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 726 · function

```
UE_FORCEINLINE_HINT bool FProperty::ExportText_InContainer(int32 Index,FString & ValueStr,TNotNull<const void * > Data,const void * Delta,UObject * Parent,int32 PortFlags,UObject * ExportRootScope=nullptr) const
```

AST · строки 726–729

```
728 Возвращает ExportText_Direct(ValueStr, ContainerPtrToValuePtr<void>(Data, Index), ContainerPtrToValuePtrForDefaults<void>(NULL, Delta, Index), Parent, PortFlags, ExportRootScope)
```

<a id="sym-1260331"></a>

## FProperty::ContainerVoidPtrToValuePtrInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 733 · function

```
void * FProperty::ContainerVoidPtrToValuePtrInternal(void * ContainerPtr,int32 ArrayIndex) const
```

AST · строки 733–745

```
735 Вызывает checkf((ArrayIndex >= 0) && (ArrayIndex < ArrayDim), TEXT("Array index out of bounds: %i from an array of size %i"), ArrayIndex, ArrayDim)
736 Вызывает check(ContainerPtr)
738 Если (0)
741   Вызывает check(!GetOwner<UClass>())
744 Возвращает (uint8*)ContainerPtr + Offset_Internal + static_cast<size_t>(GetElementSize()) * ArrayIndex
```

<a id="sym-1260332"></a>

## FProperty::ContainerUObjectPtrToValuePtrInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 747 · function

```
void * FProperty::ContainerUObjectPtrToValuePtrInternal(UObject * ContainerPtr,int32 ArrayIndex) const
```

AST · строки 747–772

```
749 Вызывает checkf((ArrayIndex >= 0) && (ArrayIndex < ArrayDim), TEXT("Array index out of bounds: %i from an array of size %i"), ArrayIndex, ArrayDim)
750 Вызывает check(ContainerPtr)
754 Вызывает checkf(((UObject*)ContainerPtr)->IsValidLowLevel(), TEXT("%s does not belong to a valid ContainerPtr"), *GetName())
755 Вызывает checkf(((UObject*)ContainerPtr)->GetClass() != NULL, TEXT("Expected that %s belongs to a class, and %s is not a class"), *GetName(), *((UObject*)ContainerPtr)->GetName())
756 Вызывает checkf(GetOwner<UClass>(), TEXT("%s does not belong to a class"), *GetName())
759 Вызывает checkf(((UObject*)ContainerPtr)->IsA(GetOwner<UClass>()), TEXT("'%s' is of class '%s' however property '%s' belongs to class '%s'") , *((UObject*)ContainerPtr)->GetName() , *((UObject*)ContainerPtr)->GetClass()->GetName() , *GetName() , *GetOwner<UClass>()->GetName())
765 Если (0)
768   Вызывает check(!GetOwner<UClass>())
771 Возвращает (uint8*)ContainerPtr + Offset_Internal + static_cast<size_t>(GetElementSize()) * ArrayIndex
```

<a id="sym-1260333"></a>

## FProperty::PointerToValuePtr

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 779 · function

```
void * FProperty::PointerToValuePtr(void const * ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,int32 ArrayIndex=0) const
```

AST · строки 779–789

```
781 Если (PropertyPointerType == EPropertyPointerType::Container)
783   Возвращает (uint8*)ContainerOrPropertyPtr + Offset_Internal + static_cast<size_t>(GetElementSize()) * ArrayIndex
785 Иначе
787   Возвращает (void*)ContainerOrPropertyPtr
```

<a id="sym-1260334"></a>

## FProperty::ContainerPtrToValuePtr

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 801 · function

```
UE_FORCEINLINE_HINT ValueType * FProperty::ContainerPtrToValuePtr(UObject * ContainerPtr,int32 ArrayIndex=0) const
```

AST · строки 801–804

```
803 Возвращает (ValueType*)ContainerUObjectPtrToValuePtrInternal(ContainerPtr, ArrayIndex)
```

<a id="sym-1260335"></a>

## FProperty::ContainerPtrToValuePtr

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 806 · function

```
UE_FORCEINLINE_HINT ValueType * FProperty::ContainerPtrToValuePtr(void * ContainerPtr,int32 ArrayIndex=0) const
```

AST · строки 806–809

```
808 Возвращает (ValueType*)ContainerVoidPtrToValuePtrInternal(ContainerPtr, ArrayIndex)
```

<a id="sym-1260336"></a>

## FProperty::ContainerPtrToValuePtr

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 811 · function

```
UE_FORCEINLINE_HINT ValueType const * FProperty::ContainerPtrToValuePtr(UObject const * ContainerPtr,int32 ArrayIndex=0) const
```

AST · строки 811–814

```
813 Возвращает ContainerPtrToValuePtr<ValueType>((UObject*)ContainerPtr, ArrayIndex)
```

<a id="sym-1260337"></a>

## FProperty::ContainerPtrToValuePtr

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 816 · function

```
UE_FORCEINLINE_HINT ValueType const * FProperty::ContainerPtrToValuePtr(void const * ContainerPtr,int32 ArrayIndex=0) const
```

AST · строки 816–819

```
818 Возвращает ContainerPtrToValuePtr<ValueType>((void*)ContainerPtr, ArrayIndex)
```

<a id="sym-1260338"></a>

## FProperty::ContainerPtrToValuePtrForDefaults

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 824 · function

```
ValueType * FProperty::ContainerPtrToValuePtrForDefaults(const UStruct * ContainerClass,UObject * ContainerPtr,int32 ArrayIndex=0) const
```

AST · строки 824–831

```
826 Если (ContainerPtr && IsInContainer(ContainerClass))
828   Возвращает ContainerPtrToValuePtr<ValueType>(ContainerPtr, ArrayIndex)
830 Возвращает nullptr
```

<a id="sym-1260339"></a>

## FProperty::ContainerPtrToValuePtrForDefaults

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 833 · function

```
ValueType * FProperty::ContainerPtrToValuePtrForDefaults(const UStruct * ContainerClass,void * ContainerPtr,int32 ArrayIndex=0) const
```

AST · строки 833–840

```
835 Если (ContainerPtr && IsInContainer(ContainerClass))
837   Возвращает ContainerPtrToValuePtr<ValueType>(ContainerPtr, ArrayIndex)
839 Возвращает nullptr
```

<a id="sym-1260340"></a>

## FProperty::ContainerPtrToValuePtrForDefaults

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 842 · function

```
const ValueType * FProperty::ContainerPtrToValuePtrForDefaults(const UStruct * ContainerClass,const UObject * ContainerPtr,int32 ArrayIndex=0) const
```

AST · строки 842–849

```
844 Если (ContainerPtr && IsInContainer(ContainerClass))
846   Возвращает ContainerPtrToValuePtr<ValueType>(ContainerPtr, ArrayIndex)
848 Возвращает nullptr
```

<a id="sym-1260341"></a>

## FProperty::ContainerPtrToValuePtrForDefaults

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 851 · function

```
const ValueType * FProperty::ContainerPtrToValuePtrForDefaults(const UStruct * ContainerClass,const void * ContainerPtr,int32 ArrayIndex=0) const
```

AST · строки 851–858

```
853 Если (ContainerPtr && IsInContainer(ContainerClass))
855   Возвращает ContainerPtrToValuePtr<ValueType>(ContainerPtr, ArrayIndex)
857 Возвращает nullptr
```

<a id="sym-1260342"></a>

## FProperty::IsInContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 860 · function

```
UE_FORCEINLINE_HINT bool FProperty::IsInContainer(int32 ContainerSize) const
```

AST · строки 860–863

```
862 Возвращает Offset_Internal + GetSize() <= ContainerSize
```

<a id="sym-1260343"></a>

## FProperty::IsInContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 865 · function

```
UE_FORCEINLINE_HINT bool FProperty::IsInContainer(const UStruct * ContainerClass) const
```

AST · строки 865–868

```
867 Возвращает Offset_Internal + GetSize() <= (ContainerClass ? ContainerClass->GetPropertiesSize() : MAX_int32)
```

<a id="sym-1260344"></a>

## FProperty::CopySingleValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 881 · function

```
void FProperty::CopySingleValue(void * Dest,void const * Src) const
```

AST · строки 881–894

```
883 Если (Dest != Src)
885   Если (PropertyFlags & CPF_IsPlainOldData)
887     Вызывает FMemory::Memcpy( Dest, Src, GetElementSize() )
889   Иначе
891     Вызывает CopyValuesInternal(Dest, Src, 1)
```

<a id="sym-1260345"></a>

## FProperty::GetValueTypeHash

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 899 · prototype

```
uint32 FProperty::GetValueTypeHash(const void * Src) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245438)

Комментарий исходника

```
Returns the hash value for an element of this property.
```

<a id="sym-1260346"></a>

## FProperty::CopyValuesInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 902 · prototype

```
void FProperty::CopyValuesInternal(void * Dest,void const * Src,int32 Count) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245439)

<a id="sym-1260347"></a>

## FProperty::GetValueTypeHashInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 903 · prototype

```
uint32 FProperty::GetValueTypeHashInternal(const void * Src) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245440)

<a id="sym-1260348"></a>

## FProperty::CopyCompleteValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 915 · function

```
void FProperty::CopyCompleteValue(void * Dest,void const * Src) const
```

AST · строки 915–928

```
917 Если (Dest != Src)
919   Если (PropertyFlags & CPF_IsPlainOldData)
921     Вызывает FMemory::Memcpy( Dest, Src, static_cast<size_t>(GetElementSize()) * ArrayDim )
923   Иначе
925     Вызывает CopyValuesInternal(Dest, Src, ArrayDim)
```

<a id="sym-1260349"></a>

## FProperty::CopyCompleteValue_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 929 · function

```
UE_FORCEINLINE_HINT void FProperty::CopyCompleteValue_InContainer(void * Dest,void const * Src) const
```

AST · строки 929–932

```
931 Возвращает CopyCompleteValue(ContainerPtrToValuePtr<void>(Dest), ContainerPtrToValuePtr<void>(Src))
```

<a id="sym-1260350"></a>

## FProperty::CopySingleValueToScriptVM

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 944 · prototype

```
void FProperty::CopySingleValueToScriptVM(void * Dest,void const * Src) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245390)

Комментарий исходника

```
Copy the value for a single element of this property. To the script VM.

@param	Dest				the address where the value should be copied to.  This should always correspond to the BASE + OFFSET + INDEX * SIZE, where
								BASE = (for member properties) the address of the UObject which contains this data, (for locals/parameters) the address of the space allocated for the function's locals
								OFFSET = the Offset of this FProperty
								INDEX = the index that you want to copy.  for properties which are not arrays, this should always be 0
								SIZE = the ElementSize of this FProperty
@param	Src					the address of the value to copy from. should be evaluated the same way as Dest
```

<a id="sym-1260351"></a>

## FProperty::CopyCompleteValueToScriptVM

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 954 · prototype

```
void FProperty::CopyCompleteValueToScriptVM(void * Dest,void const * Src) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245391)

Комментарий исходника

```
Copy the value for all elements of this property. To the script VM.

@param	Dest				the address where the value should be copied to.  This should always correspond to the BASE + OFFSET, where
								BASE = (for member properties) the address of the UObject which contains this data, (for locals/parameters) the address of the space allocated for the function's locals
								OFFSET = the Offset of this FProperty
@param	Src					the address of the value to copy from. should be evaluated the same way as Dest
```

<a id="sym-1260352"></a>

## FProperty::CopyCompleteValueToScriptVM_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 959 · prototype

```
void FProperty::CopyCompleteValueToScriptVM_InContainer(void * OutValue,void const * InContainer) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245394)

Комментарий исходника

```
Equivalent to the above functions, but using the container and aware of getters/setters when the container has them.
```

<a id="sym-1260353"></a>

## FProperty::CopyCompleteValueFromScriptVM_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 960 · prototype

```
void FProperty::CopyCompleteValueFromScriptVM_InContainer(void * OutContainer,void const * InValue) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245395)

<a id="sym-1260354"></a>

## FProperty::CopySingleValueFromScriptVM

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 972 · prototype

```
void FProperty::CopySingleValueFromScriptVM(void * Dest,void const * Src) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245392)

Комментарий исходника

```
Copy the value for a single element of this property. From the script VM.

@param	Dest				the address where the value should be copied to.  This should always correspond to the BASE + OFFSET + INDEX * SIZE, where
								BASE = (for member properties) the address of the UObject which contains this data, (for locals/parameters) the address of the space allocated for the function's locals
								OFFSET = the Offset of this FProperty
								INDEX = the index that you want to copy.  for properties which are not arrays, this should always be 0
								SIZE = the ElementSize of this FProperty
@param	Src					the address of the value to copy from. should be evaluated the same way as Dest
```

<a id="sym-1260355"></a>

## FProperty::CopyCompleteValueFromScriptVM

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 982 · prototype

```
void FProperty::CopyCompleteValueFromScriptVM(void * Dest,void const * Src) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245393)

Комментарий исходника

```
Copy the value for all elements of this property. From the script VM.

@param	Dest				the address where the value should be copied to.  This should always correspond to the BASE + OFFSET, where
								BASE = (for member properties) the address of the UObject which contains this data, (for locals/parameters) the address of the space allocated for the function's locals
								OFFSET = the Offset of this FProperty
@param	Src					the address of the value to copy from. should be evaluated the same way as Dest
```

<a id="sym-1260356"></a>

## FProperty::ClearValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 990 · function

```
void FProperty::ClearValue(void * Data) const
```

AST · строки 990–1000

```
992 Если (HasAllPropertyFlags(CPF_NoDestructor | CPF_ZeroConstructor))
994   Вызывает FMemory::Memzero( Data, GetElementSize() )
996 Иначе
998   Вызывает ClearValueInternal((uint8*)Data)
```

<a id="sym-1260357"></a>

## FProperty::ClearValue_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1007 · function

```
void FProperty::ClearValue_InContainer(void * Data,int32 ArrayIndex=0) const
```

AST · строки 1007–1017

```
1009 Если (HasAllPropertyFlags(CPF_NoDestructor | CPF_ZeroConstructor))
1011   Вызывает FMemory::Memzero( ContainerPtrToValuePtr<void>(Data, ArrayIndex), GetElementSize() )
1013 Иначе
1015   Вызывает ClearValueInternal(ContainerPtrToValuePtr<uint8>(Data, ArrayIndex))
```

<a id="sym-1260358"></a>

## FProperty::ClearValueInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1019 · prototype

```
void FProperty::ClearValueInternal(void * Data) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245396)

<a id="sym-1260359"></a>

## FProperty::DestroyValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1027 · function

```
void FProperty::DestroyValue(void * Dest) const
```

AST · строки 1027–1033

```
1029 Если (!(PropertyFlags & CPF_NoDestructor))
1031   Вызывает DestroyValueInternal(Dest)
```

<a id="sym-1260360"></a>

## FProperty::DestroyValue_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1040 · function

```
void FProperty::DestroyValue_InContainer(void * Dest) const
```

AST · строки 1040–1046

```
1042 Если (!(PropertyFlags & CPF_NoDestructor))
1044   Вызывает DestroyValueInternal(ContainerPtrToValuePtr<void>(Dest))
```

<a id="sym-1260361"></a>

## FProperty::DestroyValueInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1049 · prototype

```
void FProperty::DestroyValueInternal(void * Dest) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245397)

<a id="sym-1260362"></a>

## FProperty::ContainsFinishDestroy

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1055 · function

```
bool FProperty::ContainsFinishDestroy(TArray<const FStructProperty * > & EncounteredStructProps) const
```

AST · строки 1055–1063

```
1058 Если (PropertyFlags & (CPF_IsPlainOldData | CPF_NoDestructor))
1060   Возвращает false
1062 Возвращает ContainsClearOnFinishDestroyInternal(EncounteredStructProps)
```

<a id="sym-1260363"></a>

## FProperty::FinishDestroy

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1072 · function

```
void FProperty::FinishDestroy(void * Data) const
```

AST · строки 1072–1080

```
1075 Если (PropertyFlags & (CPF_IsPlainOldData | CPF_NoDestructor))
1077   Завершает вызов без значения
1079 Вызывает FinishDestroyInternal(Data)
```

<a id="sym-1260364"></a>

## FProperty::FinishDestroy_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1089 · function

```
void FProperty::FinishDestroy_InContainer(void * Data) const
```

AST · строки 1089–1097

```
1092 Если (PropertyFlags & (CPF_IsPlainOldData | CPF_NoDestructor))
1094   Завершает вызов без значения
1096 Вызывает FinishDestroyInternal(ContainerPtrToValuePtr<void>(Data))
```

<a id="sym-1260365"></a>

## FProperty::ContainsClearOnFinishDestroyInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1099 · prototype

```
bool FProperty::ContainsClearOnFinishDestroyInternal(TArray<const FStructProperty * > & EncounteredStructProps) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245399)

<a id="sym-1260366"></a>

## FProperty::FinishDestroyInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1100 · prototype

```
void FProperty::FinishDestroyInternal(void * Data) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245400)

<a id="sym-1260367"></a>

## FProperty::InitializeValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1110 · function

```
void FProperty::InitializeValue(void * Dest) const
```

AST · строки 1110–1120

```
1112 Если (PropertyFlags & CPF_ZeroConstructor)
1114   Вызывает FMemory::Memzero(Dest, static_cast<size_t>(GetElementSize()) * ArrayDim)
1116 Иначе
1118   Вызывает InitializeValueInternal(Dest)
```

<a id="sym-1260368"></a>

## FProperty::InitializeValue_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1128 · function

```
void FProperty::InitializeValue_InContainer(void * Dest) const
```

AST · строки 1128–1138

```
1130 Если (PropertyFlags & CPF_ZeroConstructor)
1132   Вызывает FMemory::Memzero(ContainerPtrToValuePtr<void>(Dest), static_cast<size_t>(GetElementSize()) * ArrayDim)
1134 Иначе
1136   Вызывает InitializeValueInternal(ContainerPtrToValuePtr<void>(Dest))
```

<a id="sym-1260369"></a>

## FProperty::InitializeValueInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1140 · prototype

```
void FProperty::InitializeValueInternal(void * Dest) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245398)

<a id="sym-1260370"></a>

## FProperty::ValidateImportFlags

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1151 · prototype

```
bool FProperty::ValidateImportFlags(uint32 PortFlags,FOutputDevice * ErrorText=NULL) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245401)

Комментарий исходника

```
Verify that modifying this property's value via ImportText is allowed.

@param	PortFlags	the flags specified in the call to ImportText
@param	ErrorText	[out] set to the error message that should be displayed if returns false

@return	true if ImportText should be allowed
```

<a id="sym-1260371"></a>

## FProperty::ShouldPort

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1152 · prototype

```
bool FProperty::ShouldPort(uint32 PortFlags=0) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245409)

<a id="sym-1260372"></a>

## FProperty::GetID

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1153 · prototype

```
FName FProperty::GetID() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245410)

<a id="sym-1260373"></a>

## FProperty::InstanceSubobjects

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1163 · prototype

```
void FProperty::InstanceSubobjects(void * Data,void const * DefaultData,TNotNull<UObject * > Owner,struct FObjectInstancingGraph * InstanceGraph)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245411)

Комментарий исходника

```
Creates new copies of components

@param	Data				pointer to the address of the instanced object referenced by this UComponentProperty
@param	DefaultData			pointer to the address of the default value of the instanced object referenced by this UComponentProperty
@param	Owner				the object that contains this property's data
@param	InstanceGraph		contains the mappings of instanced objects and components to their templates
```

<a id="sym-1260374"></a>

## FProperty::GetMinAlignment

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1165 · prototype

```
int32 FProperty::GetMinAlignment() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245412)

<a id="sym-1260375"></a>

## FProperty::ContainsObjectReference

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1175 · prototype

```
bool FProperty::ContainsObjectReference(TArray<const FStructProperty * > & EncounteredStructProps,EPropertyObjectReferenceType InReferenceType=EPropertyObjectReferenceType::Strong) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243627)

Комментарий исходника

```
Returns true if this property, or in the case of e.g. array or struct properties any sub- property, contains a
UObject reference.
@param	EncounteredStructProps		used to check for recursion in arrays
@param	InReferenceType				type of object reference (strong / weak)

@return true if property (or sub- properties) contains the specified type of UObject reference, false otherwise
```

<a id="sym-1260376"></a>

## FProperty::ContainsWeakObjectReference

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1183 · function

```
bool FProperty::ContainsWeakObjectReference() const
```

AST · строки 1183–1187

```
1185 Объявляет — TArray<const FStructProperty*> EncounteredStructProps;
1186 Возвращает ContainsObjectReference(EncounteredStructProps, EPropertyObjectReferenceType::Weak)
```

<a id="sym-1260377"></a>

## FProperty::ContainsInstancedObjectProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1195 · function

```
UE_FORCEINLINE_HINT bool FProperty::ContainsInstancedObjectProperty() const
```

AST · строки 1195–1198

```
1197 Возвращает (PropertyFlags&(CPF_ContainsInstancedReference | CPF_InstancedReference)) != 0
```

<a id="sym-1260378"></a>

## FProperty::EmitReferenceInfo

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1204 · prototype

```
void FProperty::EmitReferenceInfo(UE::GC::FSchemaBuilder & Schema,int32 BaseOffset,TArray<const FStructProperty * > & EncounteredStructProps,UE::GC::FPropertyStack & DebugPath)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243636)

Комментарий исходника

```
Emits tokens used by realtime garbage collection code to passed in ReferenceTokenStream. The offset emitted is relative
to the passed in BaseOffset which is used by e.g. arrays of structs.
```

<a id="sym-1260379"></a>

## FProperty::GetSize

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1208 · function

```
UE_FORCEINLINE_HINT int32 FProperty::GetSize() const
```

AST · строки 1208–1211

```
1210 Возвращает ArrayDim * GetElementSize()
```

<a id="sym-1260380"></a>

## FProperty::ShouldSerializeValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1212 · prototype

```
bool FProperty::ShouldSerializeValue(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245405)

<a id="sym-1260381"></a>

## FProperty::UseBinaryOrNativeSerialization

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1214 · prototype

```
bool FProperty::UseBinaryOrNativeSerialization(const FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245446)

<a id="sym-1260382"></a>

## FProperty::ShouldDuplicateValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1221 · function

```
bool FProperty::ShouldDuplicateValue() const
```

AST · строки 1221–1224

```
1223 Возвращает ShouldPort() && GetOwnerClass() != UObject::StaticClass()
```

<a id="sym-1260383"></a>

## FProperty::LoadTypeName

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1231 · prototype

```
bool FProperty::LoadTypeName(UE::FPropertyTypeName Type,const FPropertyTag * Tag=nullptr)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245447)

Комментарий исходника

```
Restores this property and its owned properties from the type name.

@return true if this property loaded from the type name and is in a valid and usable state.
```

<a id="sym-1260384"></a>

## FProperty::SaveTypeName

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1236 · prototype

```
void FProperty::SaveTypeName(UE::FPropertyTypeNameBuilder & Type) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245448)

Комментарий исходника

```
Saves the type name of this property and its owned properties.
```

<a id="sym-1260385"></a>

## FProperty::CanSerializeFromTypeName

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1241 · prototype

```
bool FProperty::CanSerializeFromTypeName(UE::FPropertyTypeName Type) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245449)

Комментарий исходника

```
Returns true if the type of this property matches the type name.
```

<a id="sym-1260386"></a>

## FProperty::GetOwnerProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1246 · function

```
FProperty * FProperty::GetOwnerProperty()
```

AST · строки 1246–1254

```
1248 Объявляет — FProperty* Result = this;
1249 Цикл — for (FProperty* PropBase = GetOwner<FProperty>(); PropBase; PropBase = PropBase->GetOwner<FProperty>())
1251   Записывает в Result значение PropBase
1253 Возвращает Result
```

<a id="sym-1260387"></a>

## FProperty::GetOwnerProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1256 · function

```
const FProperty * FProperty::GetOwnerProperty() const
```

AST · строки 1256–1264

```
1258 Объявляет — const FProperty* Result = this;
1259 Цикл — for (const FProperty* PropBase = GetOwner<FProperty>(); PropBase; PropBase = PropBase->GetOwner<FProperty>())
1261   Записывает в Result значение PropBase
1263 Возвращает Result
```

<a id="sym-1260388"></a>

## FProperty::GetPropertyFlags

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1269 · function

```
UE_FORCEINLINE_HINT EPropertyFlags FProperty::GetPropertyFlags() const
```

AST · строки 1269–1272

```
1271 Возвращает PropertyFlags
```

<a id="sym-1260389"></a>

## FProperty::SetPropertyFlags

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1273 · function

```
UE_FORCEINLINE_HINT void FProperty::SetPropertyFlags(EPropertyFlags NewFlags)
```

AST · строки 1273–1276

```
1275 Обновляет PropertyFlags операцией |= с NewFlags
```

<a id="sym-1260390"></a>

## FProperty::ClearPropertyFlags

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1277 · function

```
UE_FORCEINLINE_HINT void FProperty::ClearPropertyFlags(EPropertyFlags NewFlags)
```

AST · строки 1277–1280

```
1279 Обновляет PropertyFlags операцией &= с ~NewFlags
```

<a id="sym-1260391"></a>

## FProperty::HasAnyPropertyFlags

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1288 · function

```
UE_FORCEINLINE_HINT bool FProperty::HasAnyPropertyFlags(uint64 FlagsToCheck) const
```

AST · строки 1288–1291

```
1290 Возвращает (PropertyFlags & FlagsToCheck) != 0 || FlagsToCheck == CPF_AllFlags
```

<a id="sym-1260392"></a>

## FProperty::HasAllPropertyFlags

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1299 · function

```
UE_FORCEINLINE_HINT bool FProperty::HasAllPropertyFlags(uint64 FlagsToCheck) const
```

AST · строки 1299–1302

```
1301 Возвращает ((PropertyFlags & FlagsToCheck) == FlagsToCheck)
```

<a id="sym-1260393"></a>

## FProperty::GetRepOwner

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1308 · function

```
UE_FORCEINLINE_HINT FProperty * FProperty::GetRepOwner()
```

AST · строки 1308–1311

```
1310 Возвращает (!GIsEditor && ((PropertyFlags & CPF_Net) != 0)) ? this : NULL
```

<a id="sym-1260394"></a>

## FProperty::IsEditorOnlyProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1320 · function

```
UE_FORCEINLINE_HINT bool FProperty::IsEditorOnlyProperty() const
```

AST · строки 1320–1323

```
1322 Возвращает (PropertyFlags & CPF_DevelopmentAssets) != 0
```

<a id="sym-1260395"></a>

## FProperty::SameType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1326 · prototype

```
bool FProperty::SameType(const FProperty * Other) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245423)

Комментарий исходника

```
returns true, if Other is property of exactly the same type
```

<a id="sym-1260396"></a>

## FProperty::GetBlueprintReplicationCondition

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1328 · function

```
ELifetimeCondition FProperty::GetBlueprintReplicationCondition() const
```

AST · строки 1328–1328

```
1328 Возвращает BlueprintReplicationCondition
```

<a id="sym-1260397"></a>

## FProperty::SetBlueprintReplicationCondition

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1329 · function

```
void FProperty::SetBlueprintReplicationCondition(ELifetimeCondition InBlueprintReplicationCondition)
```

Выполняет присваивание BlueprintReplicationCondition из InBlueprintReplicationCondition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1329–1329

```
1329 Записывает в BlueprintReplicationCondition значение InBlueprintReplicationCondition
```

<a id="sym-1260398"></a>

## FProperty::HasIntrusiveUnsetOptionalState

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1337 · prototype

```
bool FProperty::HasIntrusiveUnsetOptionalState() const
```

Явное объявление · строки 1337–1337

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1260399"></a>

## FProperty::IsIntrusiveOptionalValueSet

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1354 · prototype

```
bool FProperty::IsIntrusiveOptionalValueSet(const void * Data) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245442)

Комментарий исходника

```
Returns whether an optional value of this inner type is unset. Only valid to call if HasIntrusiveUnsetOptionalState returns true.
Equivalent to TOptional<T>::IsSet()
@see operator==(FIntrusiveUnsetOptionalState)

@param Data Address of value to inspect, already offset.
@return true if the value is unset
```

<a id="sym-1260400"></a>

## FProperty::ClearIntrusiveOptionalValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1362 · prototype

```
void FProperty::ClearIntrusiveOptionalValue(void * Data) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245443)

Комментарий исходника

```
Set the value to it's special unset state. Equivalent to TOptional<T>::Reset. Only valid to call if HasIntrusiveUnsetOptionalState returns true.
@see operator=(FIntrusiveUnsetOptionalState)

@param Data Address of the alue, already offset.
```

<a id="sym-1260401"></a>

## FProperty::EmitIntrusiveOptionalReferenceInfo

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1369 · prototype

```
void FProperty::EmitIntrusiveOptionalReferenceInfo(UE::GC::FSchemaBuilder & Schema,int32 BaseOffset,TArray<const FStructProperty * > & EncounteredStructProps,UE::GC::FPropertyStack & DebugPath)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245444)

Комментарий исходника

```
For properties returning true from HasIntrusiveUnsetOptionalState which also contain object references, 
emit information for the garbage collector to safely gather the references from the value whether the 
optional value is set or unset.
```

<a id="sym-1260402"></a>

## FPropertyHelpers::ReadToken

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1377 · prototype

```
const TCHAR * FPropertyHelpers::ReadToken(const TCHAR * Buffer,FString & Out,bool DottedNames=false)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245377)

Комментарий исходника

```
@param Out Appended to
```

<a id="sym-1260403"></a>

## FPropertyHelpers::ReadToken

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1378 · prototype

```
const TCHAR * FPropertyHelpers::ReadToken(const TCHAR * Buffer,FStringBuilderBase & Out,bool DottedNames=false)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245378)

<a id="sym-1260404"></a>

## FPropertyHelpers::ReadTerminatedToken

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1392 · prototype

```
const TCHAR * FPropertyHelpers::ReadTerminatedToken(const TCHAR * Buffer,FString & Out,const TCHAR Terminator,const int32 * MaxTokenLen=nullptr)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245380)

Комментарий исходника

```
Parse a token from the given buffer until we find the given terminating character, or we run out of buffer/hit the given limit.
@note This will also parse and unescape any quoted strings found prior to the terminating character, 
      however a terminating character within a quoted string is not considered as a termination point.

@param Buffer		The buffer to parse from.
@param Out			The value to append to on success.
@param Terminator	The token terminator to stop at.
@param MaxTokenLen	Optional limit; will fail if we don't find the terminator within this limit.

@return The terminating character location in the buffer, or null if parsing failed.
```

<a id="sym-1260405"></a>

## FPropertyHelpers::ReadTerminatedToken

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1393 · prototype

```
const TCHAR * FPropertyHelpers::ReadTerminatedToken(const TCHAR * Buffer,FStringBuilderBase & Out,const TCHAR Terminator,const int32 * MaxTokenLen=nullptr)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245381)

<a id="sym-1260406"></a>

## UEProperty_Private::FProperty_DoNotUse::Unsafe_AlterOffset

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1410 · function

```
void UEProperty_Private::FProperty_DoNotUse::Unsafe_AlterOffset(FProperty & Property,const int32 OffsetOverride)
```

Передаёт управление Property.SetOffset_Internal с аргументами OffsetOverride. Сам вызов записан как отдельная инструкция.

AST · строки 1410–1413

```
1412 Вызывает Property.SetOffset_Internal(OffsetOverride)
```

<a id="sym-1260407"></a>

## FDefinedProperty::operator ==

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1422 · function

```
bool FDefinedProperty::operator ==(const FDefinedProperty & Other) const
```

AST · строки 1422–1425

```
1424 Возвращает (Property == Other.Property && Index == Other.Index)
```

<a id="sym-1260408"></a>

## FDefaultConstructedPropertyElement::FDefaultConstructedPropertyElement

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1434 · prototype

```
FDefaultConstructedPropertyElement::FDefaultConstructedPropertyElement()
```

Явное объявление · строки 1434–1434

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1260409"></a>

## FDefaultConstructedPropertyElement::__anona0f82b240402

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1437 · function

```
FDefaultConstructedPropertyElement::__anona0f82b240402(void* Object)
```

Лямбда AST · строки 1437–1440

```
1436 Захват лямбды — [InProp]
1438 Вызывает InProp->DestroyValue(Object)
1439 Вызывает FMemory::Free(Object)
```

<a id="sym-1260410"></a>

## FDefaultConstructedPropertyElement::FDefaultConstructedPropertyElement

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1435 · function

```
FDefaultConstructedPropertyElement::FDefaultConstructedPropertyElement(const FProperty * InProp)
```

AST · строки 1435–1443

```
1436 Инициализирует — : Obj(FMemory::Malloc(InProp->GetSize(), InProp->GetMinAlignment()), [InProp](void* Object) { InProp->DestroyValue(Object); FMemory::Free(Object); })
1442 Вызывает InProp->InitializeValue(Obj.Get())
```

<a id="sym-1260411"></a>

## FDefaultConstructedPropertyElement::GetObjAddress

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1445 · function

```
void * FDefaultConstructedPropertyElement::GetObjAddress() const
```

Возвращает результат Obj.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1445–1448

```
1447 Возвращает Obj.Get()
```

<a id="sym-1260412"></a>

## TPropertyTypeFundamentals::GetTypeName

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1472 · function

```
UE_FORCEINLINE_HINT TCHAR const * TPropertyTypeFundamentals::GetTypeName()
```

AST · строки 1472–1475

```
1474 Возвращает TNameOf<TCppType>::GetName()
```

<a id="sym-1260413"></a>

## TPropertyTypeFundamentals::GetPropertyValuePtr

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1478 · function

```
UE_FORCEINLINE_HINT TCppType const * TPropertyTypeFundamentals::GetPropertyValuePtr(void const * A)
```

AST · строки 1478–1481

```
1480 Возвращает (TCppType const*)A
```

<a id="sym-1260414"></a>

## TPropertyTypeFundamentals::GetPropertyValuePtr

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1483 · function

```
UE_FORCEINLINE_HINT TCppType * TPropertyTypeFundamentals::GetPropertyValuePtr(void * A)
```

AST · строки 1483–1486

```
1485 Возвращает (TCppType*)A
```

<a id="sym-1260415"></a>

## TPropertyTypeFundamentals::GetPropertyValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1488 · function

```
UE_FORCEINLINE_HINT TCppType const & TPropertyTypeFundamentals::GetPropertyValue(void const * A)
```

Границы Ctags · строки 1488–1491

```
1490 Возвращает *GetPropertyValuePtr(A)
```

<a id="sym-1260416"></a>

## TPropertyTypeFundamentals::GetDefaultPropertyValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1493 · function

```
UE_FORCEINLINE_HINT TCppType TPropertyTypeFundamentals::GetDefaultPropertyValue()
```

Возвращает результат TCppType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1493–1496

```
1495 Возвращает TCppType()
```

<a id="sym-1260417"></a>

## TPropertyTypeFundamentals::GetOptionalPropertyValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1498 · function

```
UE_FORCEINLINE_HINT TCppType TPropertyTypeFundamentals::GetOptionalPropertyValue(void const * B)
```

AST · строки 1498–1501

```
1500 Возвращает B ? GetPropertyValue(B) : GetDefaultPropertyValue()
```

<a id="sym-1260418"></a>

## TPropertyTypeFundamentals::SetPropertyValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1503 · function

```
UE_FORCEINLINE_HINT void TPropertyTypeFundamentals::SetPropertyValue(void * A,TCppType const & Value)
```

AST · строки 1503–1506

```
1505 Записывает в *GetPropertyValuePtr(A) значение Value
```

<a id="sym-1260419"></a>

## TPropertyTypeFundamentals::InitializePropertyValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1508 · function

```
UE_FORCEINLINE_HINT TCppType * TPropertyTypeFundamentals::InitializePropertyValue(void * A)
```

AST · строки 1508–1511

```
1510 Возвращает new (A) TCppType()
```

<a id="sym-1260420"></a>

## TPropertyTypeFundamentals::DestroyPropertyValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1513 · function

```
UE_FORCEINLINE_HINT void TPropertyTypeFundamentals::DestroyPropertyValue(void * A)
```

AST · строки 1513–1516

```
1515 Вызывает GetPropertyValuePtr(A)->~TCppType()
```

<a id="sym-1260421"></a>

## TPropertyTypeFundamentals::HasIntrusiveUnsetOptionalState

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1518 · function

```
UE_FORCEINLINE_HINT bool TPropertyTypeFundamentals::HasIntrusiveUnsetOptionalState()
```

AST · строки 1518–1521

```
1520 Возвращает ::HasIntrusiveUnsetOptionalState<TCppType>()
```

<a id="sym-1260422"></a>

## TPropertyTypeFundamentals::InitializeIntrusiveUnsetOptionalValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1523 · function

```
UE_FORCEINLINE_HINT void TPropertyTypeFundamentals::InitializeIntrusiveUnsetOptionalValue(void * Data)
```

AST · строки 1523–1526

```
1525 Операция — new(Data) TOptional<TCppType>()
```

<a id="sym-1260423"></a>

## TPropertyTypeFundamentals::IsIntrusiveOptionalValueSet

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1528 · function

```
UE_FORCEINLINE_HINT bool TPropertyTypeFundamentals::IsIntrusiveOptionalValueSet(const void * A)
```

AST · строки 1528–1531

```
1530 Возвращает reinterpret_cast<const TOptional<TCppType>*>(A)->IsSet()
```

<a id="sym-1260424"></a>

## TPropertyTypeFundamentals::ClearIntrusiveOptionalValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1533 · function

```
UE_FORCEINLINE_HINT void TPropertyTypeFundamentals::ClearIntrusiveOptionalValue(void * A)
```

AST · строки 1533–1536

```
1535 Вызывает reinterpret_cast<TOptional<TCppType>*>(A)->Reset()
```

<a id="sym-1260425"></a>

## TPropertyTypeFundamentals::GetComputedFlagsPropertyFlags

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1540 · function

```
EPropertyFlags TPropertyTypeFundamentals::GetComputedFlagsPropertyFlags()
```

AST · строки 1540–1548

```
1542 Возвращает (TIsPODType<TCppType>::Value ? CPF_IsPlainOldData : CPF_None) | (std::is_trivially_destructible_v<TCppType> ? CPF_NoDestructor : CPF_None) | (TIsZeroConstructType<TCppType>::Value ? CPF_ZeroConstructor : CPF_None) | (TModels_V<CGetTypeHashable, TCppType> ? CPF_HasGetValueTypeHash : CPF_None)
```

<a id="sym-1260426"></a>

## TProperty::TProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1561 · function

```
TProperty::TProperty(EInternal InInernal,FFieldClass * InClass)
```

AST · строки 1561–1564

```
1562 Инициализирует — : Super(EC_InternalUseOnlyConstructor, InClass)
1563 Пустое тело функции.
```

<a id="sym-1260427"></a>

## TProperty::TProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1566 · function

```
TProperty::TProperty(FFieldVariant InOwner,const FName & InName)
```

AST · строки 1566–1570

```
1567 Инициализирует — : Super(InOwner, InName)
1569 Вызывает this->SetElementSize(TTypeFundamentals::CPPSize)
```

<a id="sym-1260428"></a>

## TProperty::TProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1572 · function

```
TProperty::TProperty(FFieldVariant InOwner,const FName & InName,EObjectFlags InObjectFlags)
```

AST · строки 1572–1572

```
1572 Инициализирует — : TProperty(InOwner, InName)
1572 Пустое тело функции.
```

<a id="sym-1260429"></a>

## TProperty::TProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1580 · function

```
TProperty::TProperty(FFieldVariant InOwner,PropertyParamsType & Prop)
```

AST · строки 1580–1584

```
1581 Инициализирует — : Super(InOwner, Prop, TTypeFundamentals::GetComputedFlagsPropertyFlags())
1583 Вызывает this->SetElementSize(TTypeFundamentals::CPPSize)
```

<a id="sym-1260430"></a>

## TProperty::TProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1588 · function

```
TProperty::TProperty(UE::CodeGen::ConstInit::FPropertyParams InBaseParams,Ts &&...AdditionalArgs)
```

AST · строки 1588–1595

```
1593 Инициализирует — : Super(InBaseParams.SetElementSize(TTypeFundamentals::CPPSize), Forward<Ts>(AdditionalArgs)...)
1594 Пустое тело функции.
```

<a id="sym-1260431"></a>

## TProperty::TProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1601 · function

```
TProperty::TProperty(UField * InField)
```

AST · строки 1601–1605

```
1602 Инициализирует — : Super(InField)
1604 Вызывает this->SetElementSize(TTypeFundamentals::CPPSize)
```

<a id="sym-1260432"></a>

## TProperty::GetCPPType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1609 · function

```
FString TProperty::GetCPPType(FString * ExtendedTypeText=NULL,uint32 CPPExportFlags=0) const
```

AST · строки 1609–1612

```
1611 Возвращает FString(TTypeFundamentals::GetTypeName())
```

<a id="sym-1260433"></a>

## TProperty::GetMinAlignment

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1616 · function

```
int32 TProperty::GetMinAlignment() const
```

AST · строки 1616–1619

```
1618 Возвращает TTypeFundamentals::CPPAlignment
```

<a id="sym-1260434"></a>

## TProperty::LinkInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1620 · function

```
void TProperty::LinkInternal(FArchive & Ar)
```

AST · строки 1620–1625

```
1622 Вызывает this->SetElementSize(TTypeFundamentals::CPPSize)
1623 Обновляет this->PropertyFlags операцией |= с TTypeFundamentals::GetComputedFlagsPropertyFlags()
```

<a id="sym-1260435"></a>

## TProperty::CopyValuesInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1626 · function

```
void TProperty::CopyValuesInternal(void * Dest,void const * Src,int32 Count) const
```

AST · строки 1626–1632

```
1628 Цикл — for (int32 Index = 0; Index < Count; Index++)
1630   Записывает в TTypeFundamentals::GetPropertyValuePtr(Dest)[Index] значение TTypeFundamentals::GetPropertyValuePtr(Src)[Index]
```

<a id="sym-1260436"></a>

## TProperty::ClearValueInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1633 · function

```
void TProperty::ClearValueInternal(void * Data) const
```

AST · строки 1633–1636

```
1635 Вызывает TTypeFundamentals::SetPropertyValue(Data, TTypeFundamentals::GetDefaultPropertyValue())
```

<a id="sym-1260437"></a>

## TProperty::InitializeValueInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1637 · function

```
void TProperty::InitializeValueInternal(void * Dest) const
```

AST · строки 1637–1643

```
1639 Цикл — for (int32 i = 0; i < this->ArrayDim; ++i)
1641   Вызывает TTypeFundamentals::InitializePropertyValue((uint8*)Dest + i * static_cast<size_t>(this->GetElementSize()))
```

<a id="sym-1260438"></a>

## TProperty::DestroyValueInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1644 · function

```
void TProperty::DestroyValueInternal(void * Dest) const
```

AST · строки 1644–1650

```
1646 Цикл — for (int32 i = 0; i < this->ArrayDim; ++i)
1648   Вызывает TTypeFundamentals::DestroyPropertyValue((uint8*)Dest + i * static_cast<size_t>(this->GetElementSize()))
```

<a id="sym-1260439"></a>

## TProperty::GetPropertyValuePtr_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1653 · function

```
UE_FORCEINLINE_HINT TCppType const * TProperty::GetPropertyValuePtr_InContainer(void const * A,int32 ArrayIndex=0) const
```

AST · строки 1653–1656

```
1655 Возвращает TTypeFundamentals::GetPropertyValuePtr(Super::template ContainerPtrToValuePtr<void>(A, ArrayIndex))
```

<a id="sym-1260440"></a>

## TProperty::GetPropertyValuePtr_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1658 · function

```
UE_FORCEINLINE_HINT TCppType * TProperty::GetPropertyValuePtr_InContainer(void * A,int32 ArrayIndex=0) const
```

AST · строки 1658–1661

```
1660 Возвращает TTypeFundamentals::GetPropertyValuePtr(Super::template ContainerPtrToValuePtr<void>(A, ArrayIndex))
```

<a id="sym-1260441"></a>

## TProperty::GetPropertyValue_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1663 · function

```
UE_FORCEINLINE_HINT TCppType const & TProperty::GetPropertyValue_InContainer(void const * A,int32 ArrayIndex=0) const
```

Границы Ctags · строки 1663–1666

```
1665 Возвращает *GetPropertyValuePtr_InContainer(A, ArrayIndex)
```

<a id="sym-1260442"></a>

## TProperty::GetOptionalPropertyValue_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1668 · function

```
UE_FORCEINLINE_HINT TCppType TProperty::GetOptionalPropertyValue_InContainer(void const * B,int32 ArrayIndex=0) const
```

AST · строки 1668–1671

```
1670 Возвращает B ? GetPropertyValue_InContainer(B, ArrayIndex) : TTypeFundamentals::GetDefaultPropertyValue()
```

<a id="sym-1260443"></a>

## TProperty::SetPropertyValue_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1673 · function

```
UE_FORCEINLINE_HINT void TProperty::SetPropertyValue_InContainer(void * A,TCppType const & Value,int32 ArrayIndex=0) const
```

AST · строки 1673–1676

```
1675 Записывает в *GetPropertyValuePtr_InContainer(A, ArrayIndex) значение Value
```

<a id="sym-1260444"></a>

## TProperty::SetValue_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1678 · function

```
UE_FORCEINLINE_HINT void TProperty::SetValue_InContainer(void * OutContainer,const TCppType & InValue) const
```

Передаёт управление TInPropertyBaseClass::SetValue_InContainer с аргументами OutContainer, &InValue. Сам вызов записан как отдельная инструкция.

AST · строки 1678–1681

```
1680 Вызывает TInPropertyBaseClass::SetValue_InContainer(OutContainer, &InValue)
```

<a id="sym-1260445"></a>

## TProperty::GetValue_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1683 · function

```
UE_FORCEINLINE_HINT void TProperty::GetValue_InContainer(void const * InContainer,TCppType * OutValue) const
```

Передаёт управление TInPropertyBaseClass::GetValue_InContainer с аргументами InContainer, OutValue. Сам вызов записан как отдельная инструкция.

AST · строки 1683–1686

```
1685 Вызывает TInPropertyBaseClass::GetValue_InContainer(InContainer, OutValue)
```

<a id="sym-1260446"></a>

## TProperty::HasIntrusiveUnsetOptionalState

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1688 · function

```
bool TProperty::HasIntrusiveUnsetOptionalState() const
```

Возвращает результат TTypeFundamentals::HasIntrusiveUnsetOptionalState без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1688–1691

```
1690 Возвращает TTypeFundamentals::HasIntrusiveUnsetOptionalState()
```

<a id="sym-1260447"></a>

## TProperty::InitializeIntrusiveUnsetOptionalValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1693 · function

```
void TProperty::InitializeIntrusiveUnsetOptionalValue(void * Data) const
```

Передаёт управление TTypeFundamentals::InitializeIntrusiveUnsetOptionalValue с аргументами Data. Сам вызов записан как отдельная инструкция.

AST · строки 1693–1696

```
1695 Вызывает TTypeFundamentals::InitializeIntrusiveUnsetOptionalValue(Data)
```

<a id="sym-1260448"></a>

## TProperty::IsIntrusiveOptionalValueSet

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1698 · function

```
bool TProperty::IsIntrusiveOptionalValueSet(const void * Data) const
```

Возвращает результат TTypeFundamentals::IsIntrusiveOptionalValueSet с аргументами Data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1698–1701

```
1700 Возвращает TTypeFundamentals::IsIntrusiveOptionalValueSet(Data)
```

<a id="sym-1260449"></a>

## TProperty::ClearIntrusiveOptionalValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1703 · function

```
void TProperty::ClearIntrusiveOptionalValue(void * Data) const
```

Передаёт управление TTypeFundamentals::ClearIntrusiveOptionalValue с аргументами Data. Сам вызов записан как отдельная инструкция.

AST · строки 1703–1706

```
1705 Вызывает TTypeFundamentals::ClearIntrusiveOptionalValue(Data)
```

<a id="sym-1260450"></a>

## TProperty_WithEqualityAndSerializer::TProperty_WithEqualityAndSerializer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1719 · function

```
TProperty_WithEqualityAndSerializer::TProperty_WithEqualityAndSerializer(EInternal InInernal,FFieldClass * InClass)
```

AST · строки 1719–1722

```
1720 Инициализирует — : Super(EC_InternalUseOnlyConstructor, InClass)
1721 Пустое тело функции.
```

<a id="sym-1260451"></a>

## TProperty_WithEqualityAndSerializer::TProperty_WithEqualityAndSerializer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1724 · function

```
TProperty_WithEqualityAndSerializer::TProperty_WithEqualityAndSerializer(FFieldVariant InOwner,const FName & InName)
```

AST · строки 1724–1727

```
1725 Инициализирует — : Super(InOwner, InName)
1726 Пустое тело функции.
```

<a id="sym-1260452"></a>

## TProperty_WithEqualityAndSerializer::TProperty_WithEqualityAndSerializer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1729 · function

```
TProperty_WithEqualityAndSerializer::TProperty_WithEqualityAndSerializer(FFieldVariant InOwner,const FName & InName,EObjectFlags InObjectFlags)
```

AST · строки 1729–1729

```
1729 Инициализирует — : TProperty_WithEqualityAndSerializer(InOwner, InName)
1729 Пустое тело функции.
```

<a id="sym-1260453"></a>

## TProperty_WithEqualityAndSerializer::TProperty_WithEqualityAndSerializer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1736 · function

```
TProperty_WithEqualityAndSerializer::TProperty_WithEqualityAndSerializer(FFieldVariant InOwner,const UECodeGen_Private::FPropertyParamsBaseWithOffset & Prop)
```

AST · строки 1736–1739

```
1737 Инициализирует — : Super(InOwner, Prop)
1738 Пустое тело функции.
```

<a id="sym-1260454"></a>

## TProperty_WithEqualityAndSerializer::TProperty_WithEqualityAndSerializer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1743 · function

```
TProperty_WithEqualityAndSerializer::TProperty_WithEqualityAndSerializer(UE::CodeGen::ConstInit::FPropertyParams InBaseParams,Ts &&...Args)
```

AST · строки 1743–1749

```
1747 Инициализирует — : Super(InBaseParams, Forward<Ts>(Args)...)
1748 Пустое тело функции.
```

<a id="sym-1260455"></a>

## TProperty_WithEqualityAndSerializer::TProperty_WithEqualityAndSerializer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1753 · function

```
TProperty_WithEqualityAndSerializer::TProperty_WithEqualityAndSerializer(UField * InField)
```

AST · строки 1753–1756

```
1754 Инициализирует — : Super(InField)
1755 Пустое тело функции.
```

<a id="sym-1260456"></a>

## TProperty_WithEqualityAndSerializer::Identical

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1760 · function

```
bool TProperty_WithEqualityAndSerializer::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags=0) const
```

AST · строки 1760–1775

```
1767 Если (B)
1769   Возвращает TTypeFundamentals::GetPropertyValue(A) == TTypeFundamentals::GetPropertyValue(B)
1771 Иначе
1773   Возвращает TTypeFundamentals::GetPropertyValue(A) == TTypeFundamentals::GetDefaultPropertyValue()
```

<a id="sym-1260457"></a>

## TProperty_WithEqualityAndSerializer::SerializeItem

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1777 · function

```
void TProperty_WithEqualityAndSerializer::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > Value,void const * Defaults) const
```

AST · строки 1777–1780

```
1779 Операция — Slot << *TTypeFundamentals::GetPropertyValuePtr(Value)
```

<a id="sym-1260458"></a>

## FNumericProperty::DECLARE_FIELD_API

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1787 · prototype

```
FNumericProperty::DECLARE_FIELD_API(FNumericProperty,FProperty,CASTCLASS_FNumericProperty,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-312)

<a id="sym-1260459"></a>

## FNumericProperty::FNumericProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1791 · function

```
FNumericProperty::FNumericProperty(FFieldVariant InOwner,const FName & InName,EObjectFlags InObjectFlags)
```

AST · строки 1791–1791

```
1791 Инициализирует — : FNumericProperty(InOwner, InName)
1791 Пустое тело функции.
```

<a id="sym-1260460"></a>

## FNumericProperty::FNumericProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1798 · prototype

```
UE_API FNumericProperty::FNumericProperty(FFieldVariant InOwner,const UECodeGen_Private::FPropertyParamsBaseWithOffset & Prop,EPropertyFlags AdditionalPropertyFlags=CPF_None)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245917)

Комментарий исходника

```
Constructor used for constructing compiled in properties
@param InOwner Owner of the property
@param PropBase Pointer to the compiled in structure describing the property
```

<a id="sym-1260461"></a>

## FNumericProperty::FNumericProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1801 · function

```
FNumericProperty::FNumericProperty(UE::CodeGen::ConstInit::FPropertyParams InBaseParams)
```

AST · строки 1801–1804

```
1802 Инициализирует — : Super(InBaseParams)
1803 Пустое тело функции.
```

<a id="sym-1260462"></a>

## FNumericProperty::FNumericProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1808 · prototype

```
UE_API FNumericProperty::FNumericProperty(UField * InField)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245918)

<a id="sym-1260463"></a>

## FNumericProperty::ImportText_Internal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1812 · prototype

```
UE_API const TCHAR * FNumericProperty::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * Parent,int32 PortFlags,FOutputDevice * ErrorText) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245920)

Комментарий исходника

```
FProperty interface.
```

<a id="sym-1260464"></a>

## FNumericProperty::ExportText_Internal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1813 · prototype

```
UE_API void FNumericProperty::ExportText_Internal(FString & ValueStr,TNotNull<const void * > PropertyValueOrContainer,EPropertyPointerType PropertyPointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245921)

<a id="sym-1260465"></a>

## FNumericProperty::IsFloatingPoint

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1819 · prototype

```
UE_API bool FNumericProperty::IsFloatingPoint() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245922)

Комментарий исходника

```
Return true if this property is for a floating point number *
```

<a id="sym-1260466"></a>

## FNumericProperty::IsInteger

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1822 · prototype

```
UE_API bool FNumericProperty::IsInteger() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245923)

Комментарий исходника

```
Return true if this property is for a integral or enum type *
```

<a id="sym-1260467"></a>

## FNumericProperty::CanHoldValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1825 · function

```
bool FNumericProperty::CanHoldValue(T Value) const
```

AST · строки 1825–1840

```
1827 Если (std::is_floating_point_v<T>)
1830   Возвращает CanHoldDoubleValueInternal((double)Value)
1832 Иначе
1832   Если (std::is_signed_v<T>)
1834     Возвращает CanHoldSignedValueInternal(Value)
1836   Иначе
1838     Возвращает CanHoldUnsignedValueInternal(Value)
```

<a id="sym-1260468"></a>

## FNumericProperty::IsEnum

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1843 · function

```
UE_FORCEINLINE_HINT bool FNumericProperty::IsEnum() const
```

AST · строки 1843–1846

```
1845 Возвращает !!GetIntPropertyEnum()
```

<a id="sym-1260469"></a>

## FNumericProperty::GetIntPropertyEnum

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1849 · prototype

```
UE_API UEnum * FNumericProperty::GetIntPropertyEnum() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245924)

Комментарий исходника

```
Return the UEnum if this property is a FByteProperty with a non-null Enum *
```

<a id="sym-1260470"></a>

## FNumericProperty::SetIntPropertyValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1856 · prototype

```
UE_API void FNumericProperty::SetIntPropertyValue(void * Data,uint64 Value) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245925)

Комментарий исходника

```
Set the value of an unsigned integral property type
@param Data - pointer to property data to set
@param Value - Value to set data to
```

<a id="sym-1260471"></a>

## FNumericProperty::SetIntPropertyValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1863 · prototype

```
UE_API void FNumericProperty::SetIntPropertyValue(void * Data,int64 Value) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245926)

Комментарий исходника

```
Set the value of a signed integral property type
@param Data - pointer to property data to set
@param Value - Value to set data to
```

<a id="sym-1260472"></a>

## FNumericProperty::SetFloatingPointPropertyValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1870 · prototype

```
UE_API void FNumericProperty::SetFloatingPointPropertyValue(void * Data,double Value) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245927)

Комментарий исходника

```
Set the value of a floating point property type
@param Data - pointer to property data to set
@param Value - Value to set data to
```

<a id="sym-1260473"></a>

## FNumericProperty::SetNumericPropertyValueFromString

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1878 · prototype

```
UE_API void FNumericProperty::SetNumericPropertyValueFromString(void * Data,TCHAR const * Value) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245928)

Комментарий исходника

```
Set the value of any numeric type from a string point
@param Data - pointer to property data to set
@param Value - Value (as a string) to set 
CAUTION: This routine does not do enum name conversion
```

<a id="sym-1260474"></a>

## FNumericProperty::SetNumericPropertyValueFromString_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1879 · prototype

```
UE_API void FNumericProperty::SetNumericPropertyValueFromString_InContainer(void * Container,TCHAR const * Value) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245929)

<a id="sym-1260475"></a>

## FNumericProperty::GetSignedIntPropertyValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1886 · prototype

```
UE_API int64 FNumericProperty::GetSignedIntPropertyValue(void const * Data) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245930)

Комментарий исходника

```
Gets the value of a signed integral property type
@param Data - pointer to property data to get
@return Data as a signed int
```

<a id="sym-1260476"></a>

## FNumericProperty::GetSignedIntPropertyValue_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1887 · prototype

```
UE_API int64 FNumericProperty::GetSignedIntPropertyValue_InContainer(void const * Container) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245931)

<a id="sym-1260477"></a>

## FNumericProperty::GetUnsignedIntPropertyValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1894 · prototype

```
UE_API uint64 FNumericProperty::GetUnsignedIntPropertyValue(void const * Data) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245932)

Комментарий исходника

```
Gets the value of an unsigned integral property type
@param Data - pointer to property data to get
@return Data as an unsigned int
```

<a id="sym-1260478"></a>

## FNumericProperty::GetUnsignedIntPropertyValue_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1895 · prototype

```
UE_API uint64 FNumericProperty::GetUnsignedIntPropertyValue_InContainer(void const * Container) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245933)

<a id="sym-1260479"></a>

## FNumericProperty::GetFloatingPointPropertyValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1902 · prototype

```
UE_API double FNumericProperty::GetFloatingPointPropertyValue(void const * Data) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245934)

Комментарий исходника

```
Gets the value of an floating point property type
@param Data - pointer to property data to get
@return Data as a double
```

<a id="sym-1260480"></a>

## FNumericProperty::GetNumericPropertyValueToString

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1910 · prototype

```
UE_API FString FNumericProperty::GetNumericPropertyValueToString(void const * Data) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245935)

Комментарий исходника

```
Get the value of any numeric type and return it as a string
@param Data - pointer to property data to get
@return Data as a string
CAUTION: This routine does not do enum name conversion
```

<a id="sym-1260481"></a>

## FNumericProperty::GetNumericPropertyValueToString_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1911 · prototype

```
UE_API FString FNumericProperty::GetNumericPropertyValueToString_InContainer(void const * Container) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245936)

<a id="sym-1260482"></a>

## FNumericProperty::ReadEnumAsInt64

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1914 · prototype

```
UE_API int64 FNumericProperty::ReadEnumAsInt64(FStructuredArchive::FSlot Slot,const UStruct * DefaultsStruct,const FPropertyTag & Tag)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245919)

<a id="sym-1260483"></a>

## FNumericProperty::CanHoldDoubleValueInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1917 · prototype

```
bool FNumericProperty::CanHoldDoubleValueInternal(double Value) const
```

Явное объявление · строки 1917–1917

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1260484"></a>

## FNumericProperty::CanHoldSignedValueInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1918 · prototype

```
bool FNumericProperty::CanHoldSignedValueInternal(int64 Value) const
```

Явное объявление · строки 1918–1918

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1260485"></a>

## FNumericProperty::CanHoldUnsignedValueInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1919 · prototype

```
bool FNumericProperty::CanHoldUnsignedValueInternal(uint64 Value) const
```

Явное объявление · строки 1919–1919

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1260486"></a>

## TProperty_Numeric::TProperty_Numeric

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1930 · function

```
TProperty_Numeric::TProperty_Numeric(EInternal InInernal,FFieldClass * InClass)
```

AST · строки 1930–1933

```
1931 Инициализирует — : Super(EC_InternalUseOnlyConstructor, InClass)
1932 Пустое тело функции.
```

<a id="sym-1260487"></a>

## TProperty_Numeric::TProperty_Numeric

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1935 · function

```
TProperty_Numeric::TProperty_Numeric(FFieldVariant InOwner,const FName & InName)
```

AST · строки 1935–1938

```
1936 Инициализирует — : Super(InOwner, InName)
1937 Пустое тело функции.
```

<a id="sym-1260488"></a>

## TProperty_Numeric::TProperty_Numeric

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1940 · function

```
TProperty_Numeric::TProperty_Numeric(FFieldVariant InOwner,const FName & InName,EObjectFlags InObjectFlags)
```

AST · строки 1940–1940

```
1940 Инициализирует — : TProperty_Numeric(InOwner, InName)
1940 Пустое тело функции.
```

<a id="sym-1260489"></a>

## TProperty_Numeric::TProperty_Numeric

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1947 · function

```
TProperty_Numeric::TProperty_Numeric(FFieldVariant InOwner,const UECodeGen_Private::FPropertyParamsBaseWithOffset & Prop)
```

AST · строки 1947–1950

```
1948 Инициализирует — : Super(InOwner, Prop)
1949 Пустое тело функции.
```

<a id="sym-1260490"></a>

## TProperty_Numeric::TProperty_Numeric

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1953 · function

```
TProperty_Numeric::TProperty_Numeric(UE::CodeGen::ConstInit::FPropertyParams InBaseParams)
```

AST · строки 1953–1956

```
1954 Инициализирует — : Super(InBaseParams)
1955 Пустое тело функции.
```

<a id="sym-1260491"></a>

## TProperty_Numeric::TProperty_Numeric

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1960 · function

```
TProperty_Numeric::TProperty_Numeric(UField * InField)
```

AST · строки 1960–1963

```
1961 Инициализирует — : Super(InField)
1962 Пустое тело функции.
```

<a id="sym-1260492"></a>

## TProperty_Numeric::GetValueTypeHashInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1967 · function

```
uint32 TProperty_Numeric::GetValueTypeHashInternal(const void * Src) const
```

AST · строки 1967–1970

```
1969 Возвращает GetTypeHash(*(const InTCppType*)Src)
```

<a id="sym-1260493"></a>

## TProperty_Numeric::ConvertFromArithmeticValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1974 · function

```
UE_FORCEINLINE_HINT void TProperty_Numeric::ConvertFromArithmeticValue(FStructuredArchive::FSlot Slot,void * Obj,const FPropertyTag & Tag) const
```

AST · строки 1974–1977

```
1976 Вызывает TConvertAndSet<OldNumericType, TCppType>(*this, Slot, Obj, Tag)
```

<a id="sym-1260494"></a>

## TProperty_Numeric::TConvertAndSet::TConvertAndSet

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 1983 · function

```
TProperty_Numeric::TConvertAndSet::TConvertAndSet(const TProperty_Numeric & Property,FStructuredArchive::FSlot Slot,void * Obj,const FPropertyTag & Tag)
```

AST · строки 1983–2001

```
1985 Объявляет — FromType OldValue;
1986 Операция — Slot << OldValue
1987 Объявляет — ToType NewValue = (ToType)OldValue;
1988 Вызывает Property.SetPropertyValue_InContainer(Obj, NewValue, Tag.ArrayIndex)
1990 Вызывает UE_CLOG( ((std::is_signed_v<FromType> || std::is_floating_point_v<FromType>) && (!std::is_signed_v<ToType> && !std::is_floating_point_v<ToType>) && OldValue < 0) || ((FromType)NewValue != OldValue), LogClass, Warning, TEXT("Potential data loss during conversion of integer property %s of %s - was (%s) now (%s) - for package: %s"), *Property.GetName(), *Slot.GetUnderlyingArchive().GetArchiveName(), *LexToString(OldValue), *LexToString(NewValue), *Slot.GetUnderlyingArchive().GetArchiveName() )
```

<a id="sym-1260495"></a>

## TProperty_Numeric::TConvertAndSet::TConvertAndSet

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2007 · function

```
TProperty_Numeric::TConvertAndSet::TConvertAndSet(const TProperty_Numeric & Property,FStructuredArchive::FSlot Slot,void * Obj,const FPropertyTag & Tag)
```

AST · строки 2007–2012

```
2009 Объявляет — SameType Value;
2010 Операция — Slot << Value
2011 Вызывает Property.SetPropertyValue_InContainer(Obj, Value, Tag.ArrayIndex)
```

<a id="sym-1260496"></a>

## TProperty_Numeric::ConvertFromType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2016 · function

```
EConvertFromTypeResult TProperty_Numeric::ConvertFromType(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot,uint8 * Data,const UStruct * DefaultsStruct,const uint8 * Defaults)
```

AST · строки 2016–2088

```
2018 Если (const EName* TagType = Tag.Type.ToEName(); TagType && Tag.Type.GetNumber() == NAME_NO_NUMBER_INTERNAL)
2020   Операция — PRAGMA_DISABLE_SWITCH_UNHANDLED_ENUM_CASE_WARNINGS
2021   Выбор ветви — switch (*TagType)
2023     Ветка NAME_Int8Property
2024       Вызывает ConvertFromArithmeticValue<int8>(Slot, Data, Tag)
2025       Возвращает std::is_same_v<TCppType, int8> ? EConvertFromTypeResult::Serialized : EConvertFromTypeResult::Converted
2027     Ветка NAME_Int16Property
2028       Вызывает ConvertFromArithmeticValue<int16>(Slot, Data, Tag)
2029       Возвращает std::is_same_v<TCppType, int16> ? EConvertFromTypeResult::Serialized : EConvertFromTypeResult::Converted
2031     Ветка NAME_IntProperty
2032       Вызывает ConvertFromArithmeticValue<int32>(Slot, Data, Tag)
2033       Возвращает std::is_same_v<TCppType, int32> ? EConvertFromTypeResult::Serialized : EConvertFromTypeResult::Converted
2035     Ветка NAME_Int64Property
2036       Вызывает ConvertFromArithmeticValue<int64>(Slot, Data, Tag)
2037       Возвращает std::is_same_v<TCppType, int64> ? EConvertFromTypeResult::Serialized : EConvertFromTypeResult::Converted
2039     Ветка NAME_ByteProperty
2040       Если (Tag.GetType().GetParameterCount() >= 1)
2042         Объявляет — int64 PreviousValue = this->ReadEnumAsInt64(Slot, DefaultsStruct, Tag);
2043         Вызывает this->SetPropertyValue_InContainer(Data, (TCppType)PreviousValue, Tag.ArrayIndex)
2044         Возвращает EConvertFromTypeResult::Converted
2046       Вызывает ConvertFromArithmeticValue<int8>(Slot, Data, Tag)
2047       Возвращает std::is_same_v<TCppType, uint8> ? EConvertFromTypeResult::Serialized : EConvertFromTypeResult::Converted
2049     Ветка NAME_EnumProperty
2051       Объявляет — int64 PreviousValue = this->ReadEnumAsInt64(Slot, DefaultsStruct, Tag);
2052       Вызывает this->SetPropertyValue_InContainer(Data, (TCppType)PreviousValue, Tag.ArrayIndex)
2053       Возвращает EConvertFromTypeResult::Converted
2056     Ветка NAME_UInt16Property
2057       Вызывает ConvertFromArithmeticValue<uint16>(Slot, Data, Tag)
2058       Возвращает std::is_same_v<TCppType, uint16> ? EConvertFromTypeResult::Serialized : EConvertFromTypeResult::Converted
2060     Ветка NAME_UInt32Property
2061       Вызывает ConvertFromArithmeticValue<uint32>(Slot, Data, Tag)
2062       Возвращает std::is_same_v<TCppType, uint32> ? EConvertFromTypeResult::Serialized : EConvertFromTypeResult::Converted
2064     Ветка NAME_UInt64Property
2065       Вызывает ConvertFromArithmeticValue<uint64>(Slot, Data, Tag)
2066       Возвращает std::is_same_v<TCppType, uint64> ? EConvertFromTypeResult::Serialized : EConvertFromTypeResult::Converted
2068     Ветка NAME_FloatProperty
2069       Вызывает ConvertFromArithmeticValue<float>(Slot, Data, Tag)
2070       Возвращает std::is_same_v<TCppType, float> ? EConvertFromTypeResult::Serialized : EConvertFromTypeResult::Converted
2072     Ветка NAME_DoubleProperty
2073       Вызывает ConvertFromArithmeticValue<double>(Slot, Data, Tag)
2074       Возвращает std::is_same_v<TCppType, double> ? EConvertFromTypeResult::Serialized : EConvertFromTypeResult::Converted
2076     Ветка NAME_BoolProperty
2077       Вызывает this->SetPropertyValue_InContainer(Data, (TCppType)Tag.BoolVal, Tag.ArrayIndex)
2078       Возвращает std::is_same_v<TCppType, bool> ? EConvertFromTypeResult::Serialized : EConvertFromTypeResult::Converted
2080     Ветка default
2082       Выходит из ближайшего цикла или switch — break;
2084   Операция — PRAGMA_RESTORE_SWITCH_UNHANDLED_ENUM_CASE_WARNINGS
2087 Возвращает EConvertFromTypeResult::UseSerializeItem
```

<a id="sym-1260497"></a>

## TProperty_Numeric::IsFloatingPoint

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2092 · function

```
bool TProperty_Numeric::IsFloatingPoint() const
```

AST · строки 2092–2095

```
2094 Возвращает std::is_floating_point_v<TCppType>
```

<a id="sym-1260498"></a>

## TProperty_Numeric::IsInteger

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2096 · function

```
bool TProperty_Numeric::IsInteger() const
```

AST · строки 2096–2099

```
2098 Возвращает std::is_integral_v<TCppType>
```

<a id="sym-1260499"></a>

## TProperty_Numeric::SetIntPropertyValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2100 · function

```
void TProperty_Numeric::SetIntPropertyValue(void * Data,uint64 Value) const
```

AST · строки 2100–2104

```
2102 Вызывает check(std::is_integral_v<TCppType>)
2103 Вызывает TTypeFundamentals::SetPropertyValue(Data, (TCppType)Value)
```

<a id="sym-1260500"></a>

## TProperty_Numeric::SetIntPropertyValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2105 · function

```
void TProperty_Numeric::SetIntPropertyValue(void * Data,int64 Value) const
```

AST · строки 2105–2109

```
2107 Вызывает check(std::is_integral_v<TCppType>)
2108 Вызывает TTypeFundamentals::SetPropertyValue(Data, (TCppType)Value)
```

<a id="sym-1260501"></a>

## TProperty_Numeric::SetFloatingPointPropertyValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2110 · function

```
void TProperty_Numeric::SetFloatingPointPropertyValue(void * Data,double Value) const
```

AST · строки 2110–2114

```
2112 Вызывает check(std::is_floating_point_v<TCppType>)
2113 Вызывает TTypeFundamentals::SetPropertyValue(Data, (TCppType)Value)
```

<a id="sym-1260502"></a>

## TProperty_Numeric::SetNumericPropertyValueFromString

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2115 · function

```
void TProperty_Numeric::SetNumericPropertyValueFromString(void * Data,TCHAR const * Value) const
```

AST · строки 2115–2118

```
2117 Вызывает LexFromString(*TTypeFundamentals::GetPropertyValuePtr(Data), Value)
```

<a id="sym-1260503"></a>

## TProperty_Numeric::SetNumericPropertyValueFromString_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2119 · function

```
void TProperty_Numeric::SetNumericPropertyValueFromString_InContainer(void * Container,TCHAR const * Value) const
```

AST · строки 2119–2124

```
2121 Объявляет — TCppType LocalValue{};
2122 Вызывает LexFromString(LocalValue, Value)
2123 Вызывает FNumericProperty::SetValue_InContainer(Container, &LocalValue)
```

<a id="sym-1260504"></a>

## TProperty_Numeric::GetNumericPropertyValueToString

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2125 · function

```
FString TProperty_Numeric::GetNumericPropertyValueToString(void const * Data) const
```

AST · строки 2125–2128

```
2127 Возвращает LexToString(TTypeFundamentals::GetPropertyValue(Data))
```

<a id="sym-1260505"></a>

## TProperty_Numeric::GetNumericPropertyValueToString_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2129 · function

```
FString TProperty_Numeric::GetNumericPropertyValueToString_InContainer(void const * Container) const
```

AST · строки 2129–2134

```
2131 Объявляет — TCppType LocalValue{};
2132 Вызывает FNumericProperty::GetValue_InContainer(Container, &LocalValue)
2133 Возвращает LexToString(LocalValue)
```

<a id="sym-1260506"></a>

## TProperty_Numeric::GetSignedIntPropertyValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2135 · function

```
int64 TProperty_Numeric::GetSignedIntPropertyValue(void const * Data) const
```

AST · строки 2135–2139

```
2137 Вызывает check(std::is_integral_v<TCppType>)
2138 Возвращает (int64)TTypeFundamentals::GetPropertyValue(Data)
```

<a id="sym-1260507"></a>

## TProperty_Numeric::GetSignedIntPropertyValue_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2140 · function

```
int64 TProperty_Numeric::GetSignedIntPropertyValue_InContainer(void const * Container) const
```

AST · строки 2140–2146

```
2142 Вызывает check(std::is_integral_v<TCppType>)
2143 Объявляет — TCppType LocalValue{};
2144 Вызывает FNumericProperty::GetValue_InContainer(Container, &LocalValue)
2145 Возвращает (int64)LocalValue
```

<a id="sym-1260508"></a>

## TProperty_Numeric::GetUnsignedIntPropertyValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2147 · function

```
uint64 TProperty_Numeric::GetUnsignedIntPropertyValue(void const * Data) const
```

AST · строки 2147–2151

```
2149 Вызывает check(std::is_integral_v<TCppType>)
2150 Возвращает (uint64)TTypeFundamentals::GetPropertyValue(Data)
```

<a id="sym-1260509"></a>

## TProperty_Numeric::GetUnsignedIntPropertyValue_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2152 · function

```
uint64 TProperty_Numeric::GetUnsignedIntPropertyValue_InContainer(void const * Container) const
```

AST · строки 2152–2158

```
2154 Вызывает check(std::is_integral_v<TCppType>)
2155 Объявляет — TCppType LocalValue{};
2156 Вызывает FNumericProperty::GetValue_InContainer(Container, &LocalValue)
2157 Возвращает (uint64)LocalValue
```

<a id="sym-1260510"></a>

## TProperty_Numeric::GetFloatingPointPropertyValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2159 · function

```
double TProperty_Numeric::GetFloatingPointPropertyValue(void const * Data) const
```

AST · строки 2159–2163

```
2161 Вызывает check(std::is_floating_point_v<TCppType>)
2162 Возвращает (double)TTypeFundamentals::GetPropertyValue(Data)
```

<a id="sym-1260511"></a>

## TProperty_Numeric::CanHoldDoubleValueInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2167 · function

```
bool TProperty_Numeric::CanHoldDoubleValueInternal(double Value) const
```

AST · строки 2167–2170

```
2169 Возвращает (double)(InTCppType)Value == Value
```

<a id="sym-1260512"></a>

## TProperty_Numeric::CanHoldSignedValueInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2172 · function

```
bool TProperty_Numeric::CanHoldSignedValueInternal(int64 Value) const
```

AST · строки 2172–2175

```
2174 Возвращает (int64)(InTCppType)Value == Value
```

<a id="sym-1260513"></a>

## TProperty_Numeric::CanHoldUnsignedValueInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2177 · function

```
bool TProperty_Numeric::CanHoldUnsignedValueInternal(uint64 Value) const
```

AST · строки 2177–2180

```
2179 Возвращает (uint64)(InTCppType)Value == Value
```

<a id="sym-1260514"></a>

## FByteProperty::DECLARE_FIELD_API

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2192 · prototype

```
FByteProperty::DECLARE_FIELD_API(FByteProperty,TProperty_Numeric<uint8>,CASTCLASS_FByteProperty,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-312)

<a id="sym-1260515"></a>

## FByteProperty::FByteProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2197 · prototype

```
UE_API FByteProperty::FByteProperty(FFieldVariant InOwner,const FName & InName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1260516"></a>

## FByteProperty::FByteProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2199 · function

```
FByteProperty::FByteProperty(FFieldVariant InOwner,const FName & InName,EObjectFlags InObjectFlags)
```

AST · строки 2199–2199

```
2199 Инициализирует — : FByteProperty(InOwner, InName)
2199 Пустое тело функции.
```

<a id="sym-1260517"></a>

## FByteProperty::FByteProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2206 · prototype

```
UE_API FByteProperty::FByteProperty(FFieldVariant InOwner,const UECodeGen_Private::FBytePropertyParams & Prop)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245662)

Комментарий исходника

```
Constructor used for constructing compiled in properties
@param InOwner Owner of the property
@param PropBase Pointer to the compiled in structure describing the property
```

<a id="sym-1260518"></a>

## FByteProperty::FByteProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2209 · function

```
FByteProperty::FByteProperty(UE::CodeGen::ConstInit::FPropertyParams InBaseParams,UE::CodeGen::ConstInit::TObjectRefParam<UEnum> InEnum)
```

AST · строки 2209–2213

```
2210 Инициализирует — : Super(InBaseParams) , Enum(InEnum)
2212 Пустое тело функции.
```

<a id="sym-1260519"></a>

## FByteProperty::FByteProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2217 · prototype

```
UE_API FByteProperty::FByteProperty(UField * InField)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245663)

<a id="sym-1260520"></a>

## FByteProperty::Serialize

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2221 · prototype

```
UE_API void FByteProperty::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245667)

Комментарий исходника

```
UObject interface.
```

<a id="sym-1260521"></a>

## FByteProperty::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2222 · prototype

```
UE_API void FByteProperty::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245669)

<a id="sym-1260522"></a>

## FByteProperty::GetPreloadDependencies

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2223 · prototype

```
UE_API void FByteProperty::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245664)

<a id="sym-1260523"></a>

## FByteProperty::LinkCompiledInPointerFields

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2225 · prototype

```
UE_API void FByteProperty::LinkCompiledInPointerFields(UE::CoreUObject::Private::FCompiledInObjectLinker & Linker)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242598)

<a id="sym-1260524"></a>

## FByteProperty::PostDuplicate

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2230 · prototype

```
UE_API void FByteProperty::PostDuplicate(const FField & InField)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245668)

Комментарий исходника

```
Field interface
```

<a id="sym-1260525"></a>

## FByteProperty::GetCPPType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2233 · prototype

```
UE_API FString FByteProperty::GetCPPType(FString * ExtendedTypeText=NULL,uint32 CPPExportFlags=0) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245670)

Комментарий исходника

```
UHT interface
```

<a id="sym-1260526"></a>

## FByteProperty::SerializeItem

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2237 · prototype

```
UE_API void FByteProperty::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > Value,void const * Defaults) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245665)

Комментарий исходника

```
FProperty interface.
```

<a id="sym-1260527"></a>

## FByteProperty::NetSerializeItem

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2238 · prototype

```
UE_API bool FByteProperty::NetSerializeItem(FArchive & Ar,UPackageMap * Map,TNotNull<void * > Data,TArray<uint8> * MetaData=nullptr) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245666)

<a id="sym-1260528"></a>

## FByteProperty::ExportText_Internal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2240 · prototype

```
UE_API void FByteProperty::ExportText_Internal(FString & ValueStr,TNotNull<const void * > PropertyValueOrContainer,EPropertyPointerType PropertyPointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245675)

<a id="sym-1260529"></a>

## FByteProperty::ImportText_Internal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2241 · prototype

```
UE_API const TCHAR * FByteProperty::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * Parent,int32 PortFlags,FOutputDevice * ErrorText) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245676)

<a id="sym-1260530"></a>

## FByteProperty::ConvertFromType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2243 · prototype

```
UE_API EConvertFromTypeResult FByteProperty::ConvertFromType(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot,uint8 * Data,const UStruct * DefaultsStruct,const uint8 * Defaults)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245673)

<a id="sym-1260531"></a>

## FByteProperty::AppendSchemaHash

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2245 · prototype

```
UE_API void FByteProperty::AppendSchemaHash(FBlake3 & Builder,bool bSkipEditorOnly) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245674)

<a id="sym-1260532"></a>

## FByteProperty::LoadTypeName

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2247 · prototype

```
UE_API bool FByteProperty::LoadTypeName(UE::FPropertyTypeName Type,const FPropertyTag * Tag=nullptr)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245679)

<a id="sym-1260533"></a>

## FByteProperty::SaveTypeName

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2248 · prototype

```
UE_API void FByteProperty::SaveTypeName(UE::FPropertyTypeNameBuilder & Type) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245680)

<a id="sym-1260534"></a>

## FByteProperty::CanSerializeFromTypeName

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2249 · prototype

```
UE_API bool FByteProperty::CanSerializeFromTypeName(UE::FPropertyTypeName Type) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245681)

<a id="sym-1260535"></a>

## FByteProperty::GetIntPropertyEnum

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2253 · prototype

```
UE_API UEnum * FByteProperty::GetIntPropertyEnum() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245677)

Комментарий исходника

```
FNumericProperty interface.
```

<a id="sym-1260536"></a>

## FByteProperty::GetMaxNetSerializeBits

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2257 · prototype

```
UE_API uint64 FByteProperty::GetMaxNetSerializeBits() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245678)

Комментарий исходника

```
Returns the number of bits required by NetSerializeItem to encode this property (may be fewer than 8 if this byte represents an enum)
```

<a id="sym-1260537"></a>

## FInt8Property::DECLARE_FIELD_API

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2269 · prototype

```
FInt8Property::DECLARE_FIELD_API(FInt8Property,TProperty_Numeric<int8>,CASTCLASS_FInt8Property,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-312)

<a id="sym-1260538"></a>

## FInt8Property::FInt8Property

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2273 · function

```
FInt8Property::FInt8Property(FFieldVariant InOwner,const FName & InName,EObjectFlags InObjectFlags)
```

AST · строки 2273–2273

```
2273 Инициализирует — : FInt8Property(InOwner, InName)
2273 Пустое тело функции.
```

<a id="sym-1260539"></a>

## FInt8Property::FInt8Property

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2280 · prototype

```
UE_API FInt8Property::FInt8Property(FFieldVariant InOwner,const UECodeGen_Private::FInt8PropertyParams & Prop)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245777)

Комментарий исходника

```
Constructor used for constructing compiled in properties
@param InOwner Owner of the property
@param PropBase Pointer to the compiled in structure describing the property
```

<a id="sym-1260540"></a>

## FInt8Property::FInt8Property

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2283 · function

```
FInt8Property::FInt8Property(UE::CodeGen::ConstInit::FPropertyParams InBaseParams)
```

AST · строки 2283–2286

```
2284 Инициализирует — : Super(InBaseParams)
2285 Пустое тело функции.
```

<a id="sym-1260541"></a>

## FInt8Property::FInt8Property

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2290 · prototype

```
UE_API FInt8Property::FInt8Property(UField * InField)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245778)

<a id="sym-1260542"></a>

## FInt16Property::DECLARE_FIELD_API

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2303 · prototype

```
FInt16Property::DECLARE_FIELD_API(FInt16Property,TProperty_Numeric<int16>,CASTCLASS_FInt16Property,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-312)

<a id="sym-1260543"></a>

## FInt16Property::FInt16Property

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2307 · function

```
FInt16Property::FInt16Property(FFieldVariant InOwner,const FName & InName,EObjectFlags InObjectFlags)
```

AST · строки 2307–2307

```
2307 Инициализирует — : FInt16Property(InOwner, InName)
2307 Пустое тело функции.
```

<a id="sym-1260544"></a>

## FInt16Property::FInt16Property

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2314 · prototype

```
UE_API FInt16Property::FInt16Property(FFieldVariant InOwner,const UECodeGen_Private::FInt16PropertyParams & Prop)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245771)

Комментарий исходника

```
Constructor used for constructing compiled in properties
@param InOwner Owner of the property
@param PropBase Pointer to the compiled in structure describing the property
```

<a id="sym-1260545"></a>

## FInt16Property::FInt16Property

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2317 · function

```
FInt16Property::FInt16Property(UE::CodeGen::ConstInit::FPropertyParams InBaseParams)
```

AST · строки 2317–2320

```
2318 Инициализирует — : Super(InBaseParams)
2319 Пустое тело функции.
```

<a id="sym-1260546"></a>

## FInt16Property::FInt16Property

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2324 · prototype

```
UE_API FInt16Property::FInt16Property(UField * InField)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245772)

<a id="sym-1260547"></a>

## FIntProperty::DECLARE_FIELD_API

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2338 · prototype

```
FIntProperty::DECLARE_FIELD_API(FIntProperty,TProperty_Numeric<int32>,CASTCLASS_FIntProperty,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-312)

<a id="sym-1260548"></a>

## FIntProperty::FIntProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2342 · function

```
FIntProperty::FIntProperty(FFieldVariant InOwner,const FName & InName,EObjectFlags InObjectFlags)
```

AST · строки 2342–2342

```
2342 Инициализирует — : FIntProperty(InOwner, InName)
2342 Пустое тело функции.
```

<a id="sym-1260549"></a>

## FIntProperty::FIntProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2349 · prototype

```
UE_API FIntProperty::FIntProperty(FFieldVariant InOwner,const UECodeGen_Private::FIntPropertyParams & Prop)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245768)

Комментарий исходника

```
Constructor used for constructing compiled in properties
@param InOwner Owner of the property
@param PropBase Pointer to the compiled in structure describing the property
```

<a id="sym-1260550"></a>

## FIntProperty::FIntProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2352 · function

```
FIntProperty::FIntProperty(UE::CodeGen::ConstInit::FPropertyParams InBaseParams)
```

AST · строки 2352–2355

```
2353 Инициализирует — : Super(InBaseParams)
2354 Пустое тело функции.
```

<a id="sym-1260551"></a>

## FIntProperty::FIntProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2359 · prototype

```
UE_API FIntProperty::FIntProperty(UField * InField)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245769)

<a id="sym-1260552"></a>

## FInt64Property::DECLARE_FIELD_API

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2372 · prototype

```
FInt64Property::DECLARE_FIELD_API(FInt64Property,TProperty_Numeric<int64>,CASTCLASS_FInt64Property,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-312)

<a id="sym-1260553"></a>

## FInt64Property::FInt64Property

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2376 · function

```
FInt64Property::FInt64Property(FFieldVariant InOwner,const FName & InName,EObjectFlags InObjectFlags)
```

AST · строки 2376–2376

```
2376 Инициализирует — : FInt64Property(InOwner, InName)
2376 Пустое тело функции.
```

<a id="sym-1260554"></a>

## FInt64Property::FInt64Property

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2383 · prototype

```
UE_API FInt64Property::FInt64Property(FFieldVariant InOwner,const UECodeGen_Private::FInt64PropertyParams & Prop)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245774)

Комментарий исходника

```
Constructor used for constructing compiled in properties
@param InOwner Owner of the property
@param PropBase Pointer to the compiled in structure describing the property
```

<a id="sym-1260555"></a>

## FInt64Property::FInt64Property

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2386 · function

```
FInt64Property::FInt64Property(UE::CodeGen::ConstInit::FPropertyParams InBaseParams)
```

AST · строки 2386–2389

```
2387 Инициализирует — : Super(InBaseParams)
2388 Пустое тело функции.
```

<a id="sym-1260556"></a>

## FInt64Property::FInt64Property

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2393 · prototype

```
UE_API FInt64Property::FInt64Property(UField * InField)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245775)

<a id="sym-1260557"></a>

## FUInt16Property::DECLARE_FIELD_API

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2406 · prototype

```
FUInt16Property::DECLARE_FIELD_API(FUInt16Property,TProperty_Numeric<uint16>,CASTCLASS_FUInt16Property,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-312)

<a id="sym-1260558"></a>

## FUInt16Property::FUInt16Property

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2410 · function

```
FUInt16Property::FUInt16Property(FFieldVariant InOwner,const FName & InName,EObjectFlags InObjectFlags)
```

AST · строки 2410–2410

```
2410 Инициализирует — : FUInt16Property(InOwner, InName)
2410 Пустое тело функции.
```

<a id="sym-1260559"></a>

## FUInt16Property::FUInt16Property

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2417 · prototype

```
UE_API FUInt16Property::FUInt16Property(FFieldVariant InOwner,const UECodeGen_Private::FUInt16PropertyParams & Prop)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246275)

Комментарий исходника

```
Constructor used for constructing compiled in properties
@param InOwner Owner of the property
@param PropBase Pointer to the compiled in structure describing the property
```

<a id="sym-1260560"></a>

## FUInt16Property::FUInt16Property

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2420 · function

```
FUInt16Property::FUInt16Property(UE::CodeGen::ConstInit::FPropertyParams InBaseParams)
```

AST · строки 2420–2423

```
2421 Инициализирует — : Super(InBaseParams)
2422 Пустое тело функции.
```

<a id="sym-1260561"></a>

## FUInt16Property::FUInt16Property

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2427 · prototype

```
UE_API FUInt16Property::FUInt16Property(UField * InField)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246276)

<a id="sym-1260562"></a>

## FUInt32Property::DECLARE_FIELD_API

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2440 · prototype

```
FUInt32Property::DECLARE_FIELD_API(FUInt32Property,TProperty_Numeric<uint32>,CASTCLASS_FUInt32Property,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-312)

<a id="sym-1260563"></a>

## FUInt32Property::FUInt32Property

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2444 · function

```
FUInt32Property::FUInt32Property(FFieldVariant InOwner,const FName & InName,EObjectFlags InObjectFlags)
```

AST · строки 2444–2444

```
2444 Инициализирует — : FUInt32Property(InOwner, InName)
2444 Пустое тело функции.
```

<a id="sym-1260564"></a>

## FUInt32Property::FUInt32Property

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2451 · prototype

```
UE_API FUInt32Property::FUInt32Property(FFieldVariant InOwner,const UECodeGen_Private::FUInt32PropertyParams & Prop)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246278)

Комментарий исходника

```
Constructor used for constructing compiled in properties
@param InOwner Owner of the property
@param PropBase Pointer to the compiled in structure describing the property
```

<a id="sym-1260565"></a>

## FUInt32Property::FUInt32Property

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2454 · function

```
FUInt32Property::FUInt32Property(UE::CodeGen::ConstInit::FPropertyParams InBaseParams)
```

AST · строки 2454–2457

```
2455 Инициализирует — : Super(InBaseParams)
2456 Пустое тело функции.
```

<a id="sym-1260566"></a>

## FUInt32Property::FUInt32Property

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2461 · prototype

```
UE_API FUInt32Property::FUInt32Property(UField * InField)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246279)

<a id="sym-1260567"></a>

## FUInt64Property::DECLARE_FIELD_API

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2474 · prototype

```
FUInt64Property::DECLARE_FIELD_API(FUInt64Property,TProperty_Numeric<uint64>,CASTCLASS_FUInt64Property,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-312)

<a id="sym-1260568"></a>

## FUInt64Property::FUInt64Property

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2478 · function

```
FUInt64Property::FUInt64Property(FFieldVariant InOwner,const FName & InName,EObjectFlags InObjectFlags)
```

AST · строки 2478–2478

```
2478 Инициализирует — : FUInt64Property(InOwner, InName)
2478 Пустое тело функции.
```

<a id="sym-1260569"></a>

## FUInt64Property::FUInt64Property

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2485 · prototype

```
UE_API FUInt64Property::FUInt64Property(FFieldVariant InOwner,const UECodeGen_Private::FUInt64PropertyParams & Prop)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246281)

Комментарий исходника

```
Constructor used for constructing compiled in properties
@param InOwner Owner of the property
@param PropBase Pointer to the compiled in structure describing the property
```

<a id="sym-1260570"></a>

## FUInt64Property::FUInt64Property

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2488 · function

```
FUInt64Property::FUInt64Property(UE::CodeGen::ConstInit::FPropertyParams InBaseParams)
```

AST · строки 2488–2491

```
2489 Инициализирует — : Super(InBaseParams)
2490 Пустое тело функции.
```

<a id="sym-1260571"></a>

## FUInt64Property::FUInt64Property

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2495 · prototype

```
UE_API FUInt64Property::FUInt64Property(UField * InField)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246282)

<a id="sym-1260572"></a>

## FFloatProperty::DECLARE_FIELD_API

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2509 · prototype

```
FFloatProperty::DECLARE_FIELD_API(FFloatProperty,TProperty_Numeric<float>,CASTCLASS_FFloatProperty,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-312)

<a id="sym-1260573"></a>

## FFloatProperty::FFloatProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2513 · function

```
FFloatProperty::FFloatProperty(FFieldVariant InOwner,const FName & InName,EObjectFlags InObjectFlags)
```

AST · строки 2513–2513

```
2513 Инициализирует — : FFloatProperty(InOwner, InName)
2513 Пустое тело функции.
```

<a id="sym-1260574"></a>

## FFloatProperty::FFloatProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2520 · prototype

```
UE_API FFloatProperty::FFloatProperty(FFieldVariant InOwner,const UECodeGen_Private::FFloatPropertyParams & Prop)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245718)

Комментарий исходника

```
Constructor used for constructing compiled in properties
@param InOwner Owner of the property
@param PropBase Pointer to the compiled in structure describing the property
```

<a id="sym-1260575"></a>

## FFloatProperty::FFloatProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2523 · function

```
FFloatProperty::FFloatProperty(UE::CodeGen::ConstInit::FPropertyParams InBaseParams)
```

AST · строки 2523–2526

```
2524 Инициализирует — : Super(InBaseParams)
2525 Пустое тело функции.
```

<a id="sym-1260576"></a>

## FFloatProperty::FFloatProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2530 · prototype

```
UE_API FFloatProperty::FFloatProperty(UField * InField)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245719)

<a id="sym-1260577"></a>

## FFloatProperty::Identical

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2533 · prototype

```
UE_API bool FFloatProperty::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245720)

<a id="sym-1260578"></a>

## FFloatProperty::GetValueTypeHashInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2537 · prototype

```
UE_API uint32 FFloatProperty::GetValueTypeHashInternal(const void * Src) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245721)

<a id="sym-1260579"></a>

## FDoubleProperty::DECLARE_FIELD_API

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2549 · prototype

```
FDoubleProperty::DECLARE_FIELD_API(FDoubleProperty,TProperty_Numeric<double>,CASTCLASS_FDoubleProperty,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-312)

<a id="sym-1260580"></a>

## FDoubleProperty::FDoubleProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2553 · function

```
FDoubleProperty::FDoubleProperty(FFieldVariant InOwner,const FName & InName,EObjectFlags InObjectFlags)
```

AST · строки 2553–2553

```
2553 Инициализирует — : FDoubleProperty(InOwner, InName)
2553 Пустое тело функции.
```

<a id="sym-1260581"></a>

## FDoubleProperty::FDoubleProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2560 · prototype

```
UE_API FDoubleProperty::FDoubleProperty(FFieldVariant InOwner,const UECodeGen_Private::FDoublePropertyParams & Prop)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245713)

Комментарий исходника

```
Constructor used for constructing compiled in properties
@param InOwner Owner of the property
@param PropBase Pointer to the compiled in structure describing the property
```

<a id="sym-1260582"></a>

## FDoubleProperty::FDoubleProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2563 · function

```
FDoubleProperty::FDoubleProperty(UE::CodeGen::ConstInit::FPropertyParams InBaseParams)
```

AST · строки 2563–2566

```
2564 Инициализирует — : Super(InBaseParams)
2565 Пустое тело функции.
```

<a id="sym-1260583"></a>

## FDoubleProperty::FDoubleProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2570 · prototype

```
UE_API FDoubleProperty::FDoubleProperty(UField * InField)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245714)

<a id="sym-1260584"></a>

## FDoubleProperty::Identical

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2573 · prototype

```
UE_API bool FDoubleProperty::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245715)

<a id="sym-1260585"></a>

## FDoubleProperty::GetValueTypeHashInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2577 · prototype

```
UE_API uint32 FDoubleProperty::GetValueTypeHashInternal(const void * Src) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245716)

<a id="sym-1260586"></a>

## FBoolProperty::FBoolProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2612 · prototype

```
UE_API FBoolProperty::FBoolProperty(FFieldVariant InOwner,const FName & InName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1260587"></a>

## FBoolProperty::FBoolProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2614 · function

```
FBoolProperty::FBoolProperty(FFieldVariant InOwner,const FName & InName,EObjectFlags InObjectFlags)
```

AST · строки 2614–2614

```
2614 Инициализирует — : FBoolProperty(InOwner, InName)
2614 Пустое тело функции.
```

<a id="sym-1260588"></a>

## FBoolProperty::FBoolProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2621 · prototype

```
UE_API FBoolProperty::FBoolProperty(FFieldVariant InOwner,const UECodeGen_Private::FBoolPropertyParams & Prop)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245638)

Комментарий исходника

```
Constructor used for constructing compiled in properties
@param InOwner Owner of the property
@param PropBase Pointer to the compiled in structure describing the property
```

<a id="sym-1260589"></a>

## FBoolProperty::FBoolProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2624 · function

```
FBoolProperty::FBoolProperty(UE::CodeGen::ConstInit::FPropertyParams InBaseParams,int32 InElementSize,bool bIsNativeBool,void (* InSetBitFunc)(void *))
```

AST · строки 2624–2638

```
2630 Инициализирует — : Super(InBaseParams.SetElementSize(InElementSize)) , FieldSize(0) , ByteOffset(0) , ByteMask(1) , FieldMask(bIsNativeBool ? 0xFF : 1) , SetBitFunc(InSetBitFunc)
2637 Обновляет PropertyFlags операцией |= с CPF_HasGetValueTypeHash
```

<a id="sym-1260590"></a>

## FBoolProperty::FBoolProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2642 · prototype

```
UE_API FBoolProperty::FBoolProperty(UField * InField)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245639)

<a id="sym-1260591"></a>

## FBoolProperty::Serialize

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2646 · prototype

```
UE_API void FBoolProperty::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245645)

Комментарий исходника

```
UObject interface.
```

<a id="sym-1260592"></a>

## FBoolProperty::PostDuplicate

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2650 · prototype

```
UE_API void FBoolProperty::PostDuplicate(const FField & InField)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245640)

Комментарий исходника

```
Field interface
```

<a id="sym-1260593"></a>

## FBoolProperty::GetCPPType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2653 · prototype

```
UE_API FString FBoolProperty::GetCPPType(FString * ExtendedTypeText,uint32 CPPExportFlags) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245646)

Комментарий исходника

```
UHT interface
```

<a id="sym-1260594"></a>

## FBoolProperty::GetCPPMacroType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2654 · prototype

```
UE_API FString FBoolProperty::GetCPPMacroType(FString & ExtendedTypeText) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245647)

<a id="sym-1260595"></a>

## FBoolProperty::LinkInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2658 · prototype

```
UE_API void FBoolProperty::LinkInternal(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245644)

Комментарий исходника

```
FProperty interface.
```

<a id="sym-1260596"></a>

## FBoolProperty::Identical

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2659 · prototype

```
UE_API bool FBoolProperty::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245653)

<a id="sym-1260597"></a>

## FBoolProperty::SerializeItem

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2660 · prototype

```
UE_API void FBoolProperty::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > Value,void const * Defaults) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245654)

<a id="sym-1260598"></a>

## FBoolProperty::NetSerializeItem

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2661 · prototype

```
UE_API bool FBoolProperty::NetSerializeItem(FArchive & Ar,UPackageMap * Map,TNotNull<void * > Data,TArray<uint8> * MetaData=nullptr) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245655)

<a id="sym-1260599"></a>

## FBoolProperty::ExportText_Internal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2663 · prototype

```
UE_API void FBoolProperty::ExportText_Internal(FString & ValueStr,TNotNull<const void * > PropertyValueOrContainer,EPropertyPointerType PropertyPointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245651)

<a id="sym-1260600"></a>

## FBoolProperty::ImportText_Internal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2664 · prototype

```
UE_API const TCHAR * FBoolProperty::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * Parent,int32 PortFlags,FOutputDevice * ErrorText) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245652)

<a id="sym-1260601"></a>

## FBoolProperty::CopyValuesInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2666 · prototype

```
UE_API void FBoolProperty::CopyValuesInternal(void * Dest,void const * Src,int32 Count) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245656)

<a id="sym-1260602"></a>

## FBoolProperty::ClearValueInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2667 · prototype

```
UE_API void FBoolProperty::ClearValueInternal(void * Data) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245657)

<a id="sym-1260603"></a>

## FBoolProperty::InitializeValueInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2668 · prototype

```
UE_API void FBoolProperty::InitializeValueInternal(void * Dest) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245658)

<a id="sym-1260604"></a>

## FBoolProperty::GetMinAlignment

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2669 · prototype

```
UE_API int32 FBoolProperty::GetMinAlignment() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245643)

<a id="sym-1260605"></a>

## FBoolProperty::ConvertFromType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2670 · prototype

```
UE_API EConvertFromTypeResult FBoolProperty::ConvertFromType(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot,uint8 * Data,const UStruct * DefaultsStruct,const uint8 * Defaults)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245649)

<a id="sym-1260606"></a>

## FBoolProperty::AppendSchemaHash

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2672 · prototype

```
UE_API void FBoolProperty::AppendSchemaHash(FBlake3 & Builder,bool bSkipEditorOnly) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245650)

<a id="sym-1260607"></a>

## FBoolProperty::DetermineBitfieldOffsetAndMask

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2677 · prototype

```
void FBoolProperty::DetermineBitfieldOffsetAndMask(uint32 & Offset,uint32 & BitMask,void (* SetBit)(void * Obj),SIZE_T SizeOf)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245642)

<a id="sym-1260608"></a>

## FBoolProperty::GetPropertyValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2682 · function

```
bool FBoolProperty::GetPropertyValue(void const * A) const
```

AST · строки 2682–2687

```
2684 Вызывает check(FieldSize != 0)
2685 Объявляет — uint8* ByteValue = (uint8*)A + ByteOffset;
2686 Возвращает !!(*ByteValue & FieldMask)
```

<a id="sym-1260609"></a>

## FBoolProperty::GetPropertyValue_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2688 · function

```
UE_FORCEINLINE_HINT bool FBoolProperty::GetPropertyValue_InContainer(void const * A,int32 ArrayIndex=0) const
```

AST · строки 2688–2691

```
2690 Возвращает GetPropertyValue(ContainerPtrToValuePtr<void>(A, ArrayIndex))
```

<a id="sym-1260610"></a>

## FBoolProperty::GetDefaultPropertyValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2692 · function

```
UE_FORCEINLINE_HINT bool FBoolProperty::GetDefaultPropertyValue()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2692–2695

```
2694 Возвращает false
```

<a id="sym-1260611"></a>

## FBoolProperty::GetOptionalPropertyValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2696 · function

```
UE_FORCEINLINE_HINT bool FBoolProperty::GetOptionalPropertyValue(void const * B) const
```

AST · строки 2696–2699

```
2698 Возвращает B ? GetPropertyValue(B) : GetDefaultPropertyValue()
```

<a id="sym-1260612"></a>

## FBoolProperty::GetOptionalPropertyValue_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2700 · function

```
UE_FORCEINLINE_HINT bool FBoolProperty::GetOptionalPropertyValue_InContainer(void const * B,int32 ArrayIndex=0) const
```

AST · строки 2700–2703

```
2702 Возвращает B ? GetPropertyValue_InContainer(B, ArrayIndex) : GetDefaultPropertyValue()
```

<a id="sym-1260613"></a>

## FBoolProperty::SetPropertyValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2704 · function

```
void FBoolProperty::SetPropertyValue(void * A,bool Value) const
```

AST · строки 2704–2709

```
2706 Вызывает check(FieldSize != 0)
2707 Объявляет — uint8* ByteValue = (uint8*)A + ByteOffset;
2708 Записывает в *ByteValue значение ((*ByteValue) & ~FieldMask) | (Value ? ByteMask : 0)
```

<a id="sym-1260614"></a>

## FBoolProperty::SetPropertyValue_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2710 · function

```
UE_FORCEINLINE_HINT void FBoolProperty::SetPropertyValue_InContainer(void * A,bool Value,int32 ArrayIndex=0) const
```

AST · строки 2710–2713

```
2712 Вызывает SetPropertyValue(ContainerPtrToValuePtr<void>(A, ArrayIndex), Value)
```

<a id="sym-1260615"></a>

## FBoolProperty::SetBoolSize

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2723 · prototype

```
UE_API void FBoolProperty::SetBoolSize(const uint32 InSize,const bool bIsNativeBool=false,const uint32 InBitMask=0)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245641)

Комментарий исходника

```
Sets the bitfield/bool type and size. 
This function must be called before FBoolProperty can be used.

@param InSize size of the bitfield/bool type.
@param bIsNativeBool true if this property represents C++ bool type.
```

<a id="sym-1260616"></a>

## FBoolProperty::IsNativeBool

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2728 · function

```
UE_FORCEINLINE_HINT bool FBoolProperty::IsNativeBool() const
```

AST · строки 2728–2731

```
2730 Возвращает FieldMask == 0xff
```

<a id="sym-1260617"></a>

## FBoolProperty::GetFieldMask

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2734 · function

```
UE_FORCEINLINE_HINT uint8 FBoolProperty::GetFieldMask() const
```

AST · строки 2734–2737

```
2736 Возвращает FieldMask
```

<a id="sym-1260618"></a>

## FBoolProperty::GetByteOffset

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2740 · function

```
UE_FORCEINLINE_HINT uint8 FBoolProperty::GetByteOffset() const
```

AST · строки 2740–2743

```
2742 Возвращает ByteOffset
```

<a id="sym-1260619"></a>

## FBoolProperty::GetBoolFieldSize

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2746 · function

```
uint8 FBoolProperty::GetBoolFieldSize() const
```

AST · строки 2746–2749

```
2748 Возвращает FieldSize
```

<a id="sym-1260620"></a>

## FBoolProperty::GetByteMask

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2752 · function

```
uint8 FBoolProperty::GetByteMask() const
```

AST · строки 2752–2755

```
2754 Возвращает ByteMask
```

<a id="sym-1260621"></a>

## FBoolProperty::GetValueTypeHashInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2758 · prototype

```
UE_API uint32 FBoolProperty::GetValueTypeHashInternal(const void * Src) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245659)

<a id="sym-1260622"></a>

## FBoolProperty::HasIntrusiveUnsetOptionalState

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2760 · function

```
bool FBoolProperty::HasIntrusiveUnsetOptionalState() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2760–2763

```
2762 Возвращает false
```

<a id="sym-1260623"></a>

## FObjectPropertyBase::FObjectPropertyBase

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2782 · prototype

```
UE_API FObjectPropertyBase::FObjectPropertyBase(FFieldVariant InOwner,const FName & InName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1260624"></a>

## FObjectPropertyBase::FObjectPropertyBase

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2784 · function

```
FObjectPropertyBase::FObjectPropertyBase(FFieldVariant InOwner,const FName & InName,EObjectFlags InObjectFlags)
```

AST · строки 2784–2784

```
2784 Инициализирует — : FObjectPropertyBase(InOwner, InName)
2784 Пустое тело функции.
```

<a id="sym-1260625"></a>

## FObjectPropertyBase::FObjectPropertyBase

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2791 · prototype

```
UE_API FObjectPropertyBase::FObjectPropertyBase(FFieldVariant InOwner,const UECodeGen_Private::FObjectPropertyParams & Prop,EPropertyFlags AdditionalPropertyFlags=CPF_None)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245597)

Комментарий исходника

```
Constructor used for constructing compiled-in properties
@param InOwner Owner of the property
@param PropBase Pointer to the compiled in structure describing the property
```

<a id="sym-1260626"></a>

## FObjectPropertyBase::FObjectPropertyBase

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2792 · prototype

```
UE_API FObjectPropertyBase::FObjectPropertyBase(FFieldVariant InOwner,const UECodeGen_Private::FObjectPropertyParamsWithoutClass & Prop,EPropertyFlags AdditionalPropertyFlags=CPF_None)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245598)

<a id="sym-1260627"></a>

## FObjectPropertyBase::FObjectPropertyBase

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2796 · function

```
FObjectPropertyBase::FObjectPropertyBase(UE::CodeGen::ConstInit::FPropertyParams InBaseParams,UE::CodeGen::ConstInit::TObjectRefParam<UClass> InPropertyClass)
```

AST · строки 2796–2800

```
2797 Инициализирует — : Super(InBaseParams) , PropertyClass(InPropertyClass)
2799 Пустое тело функции.
```

<a id="sym-1260628"></a>

## FObjectPropertyBase::FObjectPropertyBase

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2805 · prototype

```
UE_API FObjectPropertyBase::FObjectPropertyBase(UField * InField)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245599)

<a id="sym-1260629"></a>

## FObjectPropertyBase::Serialize

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2809 · prototype

```
UE_API void FObjectPropertyBase::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245604)

Комментарий исходника

```
UObject interface
```

<a id="sym-1260630"></a>

## FObjectPropertyBase::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2810 · prototype

```
UE_API void FObjectPropertyBase::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245607)

<a id="sym-1260631"></a>

## FObjectPropertyBase::LinkCompiledInPointerFields

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2812 · prototype

```
UE_API void FObjectPropertyBase::LinkCompiledInPointerFields(UE::CoreUObject::Private::FCompiledInObjectLinker & Linker)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242599)

<a id="sym-1260632"></a>

## FObjectPropertyBase::PostDuplicate

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2817 · prototype

```
UE_API void FObjectPropertyBase::PostDuplicate(const FField & InField)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245605)

Комментарий исходника

```
Field interface
```

<a id="sym-1260633"></a>

## FObjectPropertyBase::Identical

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2820 · prototype

```
UE_API bool FObjectPropertyBase::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245601)

Комментарий исходника

```
FProperty interface
```

<a id="sym-1260634"></a>

## FObjectPropertyBase::NetSerializeItem

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2821 · prototype

```
UE_API bool FObjectPropertyBase::NetSerializeItem(FArchive & Ar,UPackageMap * Map,TNotNull<void * > Data,TArray<uint8> * MetaData=nullptr) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245603)

<a id="sym-1260635"></a>

## FObjectPropertyBase::SupportsNetSharedSerialization

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2822 · function

```
bool FObjectPropertyBase::SupportsNetSharedSerialization() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2822–2822

```
2822 Возвращает false
```

<a id="sym-1260636"></a>

## FObjectPropertyBase::ExportText_Internal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2824 · prototype

```
UE_API void FObjectPropertyBase::ExportText_Internal(FString & ValueStr,TNotNull<const void * > PropertyValueOrContainer,EPropertyPointerType PropertyPointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245610)

<a id="sym-1260637"></a>

## FObjectPropertyBase::ImportText_Internal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2825 · prototype

```
UE_API const TCHAR * FObjectPropertyBase::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * OwnerObject,int32 PortFlags,FOutputDevice * ErrorText) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245612)

<a id="sym-1260638"></a>

## FObjectPropertyBase::GetID

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2827 · prototype

```
UE_API FName FObjectPropertyBase::GetID() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245614)

<a id="sym-1260639"></a>

## FObjectPropertyBase::InstanceSubobjects

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2828 · prototype

```
UE_API void FObjectPropertyBase::InstanceSubobjects(void * Data,void const * DefaultData,TNotNull<UObject * > Owner,struct FObjectInstancingGraph * InstanceGraph)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245600)

<a id="sym-1260640"></a>

## FObjectPropertyBase::SameType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2829 · prototype

```
UE_API bool FObjectPropertyBase::SameType(const FProperty * Other) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245634)

<a id="sym-1260641"></a>

## FObjectPropertyBase::Visit

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2830 · prototype

```
UE_API EPropertyVisitorControlFlow FObjectPropertyBase::Visit(FPropertyVisitorContext & Context,const TFunctionRef<EPropertyVisitorControlFlow (const FPropertyVisitorContext &)> InFunc) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245635)

<a id="sym-1260642"></a>

## FObjectPropertyBase::ResolveVisitedPathInfo

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2831 · prototype

```
UE_API void * FObjectPropertyBase::ResolveVisitedPathInfo(void * Data,const FPropertyVisitorInfo & Info) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245636)

<a id="sym-1260643"></a>

## FObjectPropertyBase::GetCPPTypeCustom

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2838 · function

```
FString FObjectPropertyBase::GetCPPTypeCustom(FString * ExtendedTypeText,uint32 CPPExportFlags,const FString & InnerNativeTypeName) const
```

AST · строки 2838–2838

```
2838 Возвращает {}
```

<a id="sym-1260644"></a>

## FObjectPropertyBase::ParseObjectPropertyValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2855 · prototype

```
UE_API bool FObjectPropertyBase::ParseObjectPropertyValue(const FProperty * Property,UObject * OwnerObject,UClass * RequiredMetaClass,uint32 PortFlags,const TCHAR * & Buffer,TObjectPtr<UObject> & out_ResolvedValue,FUObjectSerializeContext * InSerializeContext=nullptr,bool bAllowAnyPackage=true)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245611)

Комментарий исходника

```
Parses a text buffer into an object reference.

@param	Property			the property that the value is being importing to
@param	OwnerObject			the object that is importing the value; used for determining search scope.
@param	RequiredMetaClass	the meta-class for the object to find; if the object that is resolved is not of this class type, the result is NULL.
@param	PortFlags			bitmask of EPropertyPortFlags that can modify the behavior of the search
@param	Buffer				the text to parse; should point to a textual representation of an object reference.  Can be just the object name (either fully 
							fully qualified or not), or can be formatted as a const object reference (i.e. SomeClass'SomePackage.TheObject')
							When the function returns, Buffer will be pointing to the first character after the object value text in the input stream.
@param	ResolvedValue		receives the object that is resolved from the input text.
@param InSerializeContext	Additional context when called during serialization
@param bAllowAnyPackage		allows ignoring package name to find any object that happens to be loaded with the same name
@return	true if the text is successfully resolved into a valid object reference of the correct type, false otherwise.
```

<a id="sym-1260645"></a>

## FObjectPropertyBase::FindImportedObject

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2856 · prototype

```
UE_API TObjectPtr<UObject> FObjectPropertyBase::FindImportedObject(const FProperty * Property,UObject * OwnerObject,UClass * ObjectClass,UClass * RequiredMetaClass,const TCHAR * Text,uint32 PortFlags=0,FUObjectSerializeContext * InSerializeContext=nullptr,bool bAllowAnyPackage=true)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245613)

<a id="sym-1260646"></a>

## FObjectPropertyBase::GetExportPath

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2866 · prototype

```
UE_API FString FObjectPropertyBase::GetExportPath(const TObjectPtr<const UObject> & Object,const UObject * Parent=nullptr,const UObject * ExportRootScope=nullptr,const uint32 PortFlags=PPF_None)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245609)

Комментарий исходника

```
Returns the qualified export path for a given object, parent, and export root scope
@param Object Object to get the export path for
@param Parent Outer of the Object used as a root object for generating the Objects path name
@param ExportRootScope Similar to Parent but used when exporting from one package or graph to another package or graph
@param PortFlags Property port flags
@return A string representing the export path of an object, usually in the form of /ClassPackage.ClassName'/Package/Path.Object'
```

<a id="sym-1260647"></a>

## FObjectPropertyBase::GetExportPath

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2874 · prototype

```
UE_API FString FObjectPropertyBase::GetExportPath(FTopLevelAssetPath ClassPathName,const FString & ObjectPathName)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245608)

Комментарий исходника

```
Returns the qualified export path given a class path name and object path name
@param ClassPathName Class path name
@param ObjectPathName of the Object used as a root object for generating the Objects path name
@return A string representing the export path of an object in the form of /ClassPackage.ClassName'/Package/Path.Object'
```

<a id="sym-1260648"></a>

## FObjectPropertyBase::StaticIdentical

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2877 · prototype

```
UE_API bool FObjectPropertyBase::StaticIdentical(UObject * A,UObject * B,uint32 PortFlags)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245602)

Комментарий исходника

```
Helper method for deep comparing objects
```

<a id="sym-1260649"></a>

## FObjectPropertyBase::LoadObjectPropertyValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2879 · function

```
UObject * FObjectPropertyBase::LoadObjectPropertyValue(const void * PropertyValueAddress) const
```

Возвращает результат GetObjectPropertyValue с аргументами PropertyValueAddress. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2879–2882

```
2881 Возвращает GetObjectPropertyValue(PropertyValueAddress)
```

<a id="sym-1260650"></a>

## FObjectPropertyBase::LoadObjectPropertyValue_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2883 · function

```
UE_FORCEINLINE_HINT UObject * FObjectPropertyBase::LoadObjectPropertyValue_InContainer(const void * PropertyValueAddress,int32 ArrayIndex=0) const
```

AST · строки 2883–2886

```
2885 Возвращает LoadObjectPropertyValue(ContainerPtrToValuePtr<void>(PropertyValueAddress, ArrayIndex))
```

<a id="sym-1260651"></a>

## FObjectPropertyBase::SetObjectPropertyValueUnchecked

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2889 · prototype

```
UE_API void FObjectPropertyBase::SetObjectPropertyValueUnchecked(void * PropertyValueAddress,UObject * Value) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245619)

<a id="sym-1260652"></a>

## FObjectPropertyBase::SetObjectPtrPropertyValueUnchecked

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2890 · prototype

```
UE_API void FObjectPropertyBase::SetObjectPtrPropertyValueUnchecked(void * PropertyValueAddress,TObjectPtr<UObject> Ptr) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245620)

<a id="sym-1260653"></a>

## FObjectPropertyBase::SetObjectPropertyValueUnchecked_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2891 · prototype

```
UE_API void FObjectPropertyBase::SetObjectPropertyValueUnchecked_InContainer(void * ContainerAddress,UObject * Value,int32 ArrayIndex=0) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245621)

<a id="sym-1260654"></a>

## FObjectPropertyBase::SetObjectPtrPropertyValueUnchecked_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2892 · prototype

```
UE_API void FObjectPropertyBase::SetObjectPtrPropertyValueUnchecked_InContainer(void * ContainerAddress,TObjectPtr<UObject> Ptr,int32 ArrayIndex=0) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245622)

<a id="sym-1260655"></a>

## FObjectPropertyBase::GetObjectPropertyValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2894 · prototype

```
UE_API UObject * FObjectPropertyBase::GetObjectPropertyValue(const void * PropertyValueAddress) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245615)

<a id="sym-1260656"></a>

## FObjectPropertyBase::GetObjectPtrPropertyValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2895 · prototype

```
UE_API TObjectPtr<UObject> FObjectPropertyBase::GetObjectPtrPropertyValue(const void * PropertyValueAddress) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245616)

<a id="sym-1260657"></a>

## FObjectPropertyBase::GetObjectPropertyValue_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2896 · prototype

```
UE_API UObject * FObjectPropertyBase::GetObjectPropertyValue_InContainer(const void * ContainerAddress,int32 ArrayIndex=0) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245617)

<a id="sym-1260658"></a>

## FObjectPropertyBase::GetObjectPtrPropertyValue_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2897 · prototype

```
UE_API TObjectPtr<UObject> FObjectPropertyBase::GetObjectPtrPropertyValue_InContainer(const void * ContainerAddress,int32 ArrayIndex=0) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245618)

<a id="sym-1260659"></a>

## FObjectPropertyBase::SetObjectPropertyValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2899 · prototype

```
UE_API void FObjectPropertyBase::SetObjectPropertyValue(void * PropertyValueAddress,UObject * Value) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245623)

<a id="sym-1260660"></a>

## FObjectPropertyBase::SetObjectPtrPropertyValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2900 · prototype

```
UE_API void FObjectPropertyBase::SetObjectPtrPropertyValue(void * PropertyValueAddress,TObjectPtr<UObject> Ptr) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245624)

<a id="sym-1260661"></a>

## FObjectPropertyBase::SetObjectPropertyValue_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2901 · prototype

```
UE_API void FObjectPropertyBase::SetObjectPropertyValue_InContainer(void * ContainerAddress,UObject * Value,int32 ArrayIndex=0) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245625)

<a id="sym-1260662"></a>

## FObjectPropertyBase::SetObjectPtrPropertyValue_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2902 · prototype

```
UE_API void FObjectPropertyBase::SetObjectPtrPropertyValue_InContainer(void * ContainerAddress,TObjectPtr<UObject> Ptr,int32 ArrayIndex=0) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245626)

<a id="sym-1260663"></a>

## FObjectPropertyBase::SetPropertyClass

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2914 · prototype

```
UE_API void FObjectPropertyBase::SetPropertyClass(UClass * NewPropertyClass)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245606)

<a id="sym-1260664"></a>

## FObjectPropertyBase::SetPropertyClass

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2916 · function

```
UE_FORCEINLINE_HINT void FObjectPropertyBase::SetPropertyClass(UClass * NewPropertyClass)
```

Выполняет присваивание PropertyClass из NewPropertyClass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2916–2916

```
2916 Записывает в PropertyClass значение NewPropertyClass
```

<a id="sym-1260665"></a>

## FObjectPropertyBase::CheckValidObject

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2919 · prototype

```
UE_API void FObjectPropertyBase::CheckValidObject(void * ValueAddress,TObjectPtr<UObject> OldValue,const void * Defaults=nullptr) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245631)

<a id="sym-1260666"></a>

## FObjectPropertyBase::AllowObjectTypeReinterpretationTo

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2920 · prototype

```
UE_API bool FObjectPropertyBase::AllowObjectTypeReinterpretationTo(const FObjectPropertyBase * Other) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245628)

<a id="sym-1260667"></a>

## FObjectPropertyBase::AllowCrossLevel

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2923 · prototype

```
UE_API bool FObjectPropertyBase::AllowCrossLevel() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245627)

<a id="sym-1260668"></a>

## FObjectPropertyBase::ConstructDefaultObjectValueIfNecessary

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2934 · prototype

```
UE_API UObject * FObjectPropertyBase::ConstructDefaultObjectValueIfNecessary(UObject * ExistingValue,FString * OutFailureReason=nullptr,const void * Defaults=nullptr) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245630)

Комментарий исходника

```
Constructs a new object if the existing one is missing or is not compatible with the property class
Used for making sure non-nullable properties have valid values.
@param ExistingValue Previous object value (can be null)
@param OutFailureReason An optional output string describing the reason why null was returned.
@param Defaults Defaults object to use when constructing the object value (can be null).
@return Pointer that should be assigned to the property value, or null if a default value could not be created.
```

<a id="sym-1260669"></a>

## FObjectPropertyBase::GetWrappedUObjectPtrValues

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2940 · function

```
PGO_LINK_DISABLE_WARNINGS void FObjectPropertyBase::GetWrappedUObjectPtrValues(OutType * OutObjects,const void * SrcAddress,EPropertyMemoryAccess SrcAccess,int32 ArrayIndex,int32 ArrayCount) const
```

AST · строки 2940–2993

```
2943 Операция — static_assert((std::is_pointer_v<OutType> && std::is_convertible_v<OutType, const UObject*>) || TIsTObjectPtr_V<OutType>);
2946 Вызывает checkf(ArrayIndex >= 0 && ArrayCount >= 0 && ArrayIndex <= ArrayDim && ArrayCount <= ArrayDim && ArrayIndex <= ArrayDim - ArrayCount, TEXT("ArrayIndex (%d) and ArrayCount (%d) is invalid for an array of size %d"), ArrayIndex, ArrayCount, ArrayDim)
2948 Если (SrcAccess == EPropertyMemoryAccess::InContainer)
2950   Если (HasGetter())
2952     Если (ArrayCount == 1)
2955       Объявляет — T Value;
2956       Вызывает GetValue_InContainer(SrcAddress, &Value)
2957       Записывает в *OutObjects значение Value.Get()
2959     Иначе
2962       Объявляет — T* ValueArray = (T*)AllocateAndInitializeValue();
2963       Вызывает FProperty::GetValue_InContainer(SrcAddress, ValueArray)
2966       Объявляет — int32 LocalElementSize = GetElementSize();
2967       Цикл — for (int32 OutIndex = 0; OutIndex != ArrayCount; ++OutIndex)
2969         Записывает в OutObjects[OutIndex] значение ValueArray[ArrayIndex + OutIndex].Get()
2971       Вызывает DestroyAndFreeValue(ValueArray)
2974     Завершает вызов без значения
2977   Записывает в SrcAddress значение ContainerPtrToValuePtr<void>(SrcAddress, ArrayIndex)
2981 Если (ArrayCount == 1)
2983   Записывает в *OutObjects значение GetObjectPropertyValue(SrcAddress)
2985 Иначе
2987   Объявляет — int32 LocalElementSize = GetElementSize();
2988   Цикл — for (int32 OutIndex = 0; OutIndex != ArrayCount; ++OutIndex)
2990     Записывает в OutObjects[OutIndex] значение GetObjectPropertyValue((const uint8*)SrcAddress + OutIndex * LocalElementSize)
```

<a id="sym-1260670"></a>

## FObjectPropertyBase::SetWrappedUObjectPtrValues

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 2998 · function

```
PGO_LINK_ENABLE_WARNINGS void FObjectPropertyBase::SetWrappedUObjectPtrValues(void * DestAddress,EPropertyMemoryAccess DestAccess,ValueType * InValues,int32 ArrayIndex,int32 ArrayCount) const
```

AST · строки 2998–3053

```
3001 Операция — static_assert((std::is_pointer_v<ValueType> && std::is_convertible_v<ValueType, const UObject*>) || TIsTObjectPtr_V<ValueType>);
3004 Вызывает checkf(ArrayIndex >= 0 && ArrayCount >= 0 && ArrayIndex <= ArrayDim && ArrayCount <= ArrayDim && ArrayIndex <= ArrayDim - ArrayCount, TEXT("ArrayIndex (%d) and ArrayCount (%d) is invalid for an array of size %d"), ArrayIndex, ArrayCount, ArrayDim)
3006 Если (DestAccess == EPropertyMemoryAccess::InContainer)
3008   Если (HasSetter())
3010     Если (ArrayCount == 1)
3013       Объявляет — T WrappedValue(*InValues);
3014       Вызывает SetValue_InContainer(DestAddress, &WrappedValue)
3016     Иначе
3019       Объявляет — T* ValueArray = (T*)AllocateAndInitializeValue();
3020       Вызывает FProperty::GetValue_InContainer(DestAddress, ValueArray)
3023       Объявляет — int32 LocalElementSize = GetElementSize();
3024       Цикл — for (int32 OutIndex = 0; OutIndex != ArrayCount; ++OutIndex)
3026         Записывает в ValueArray[ArrayIndex + OutIndex] значение InValues[OutIndex]
3030       Вызывает SetValue_InContainer(DestAddress, ValueArray)
3031       Вызывает DestroyAndFreeValue(ValueArray)
3034     Завершает вызов без значения
3037   Записывает в DestAddress значение ContainerPtrToValuePtr<void>(DestAddress, ArrayIndex)
3041 Если (ArrayCount == 1)
3043   Вызывает SetObjectPropertyValue(DestAddress, *InValues)
3045 Иначе
3047   Объявляет — int32 LocalElementSize = GetElementSize();
3048   Цикл — for (int32 OutIndex = 0; OutIndex != ArrayCount; ++OutIndex)
3050     Вызывает SetObjectPropertyValue((uint8*)DestAddress + OutIndex * LocalElementSize, InValues[OutIndex])
```

<a id="sym-1260671"></a>

## TFObjectPropertyBase::TFObjectPropertyBase

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3064 · function

```
TFObjectPropertyBase::TFObjectPropertyBase(EInternal InInernal,FFieldClass * InClass)
```

AST · строки 3064–3067

```
3065 Инициализирует — : Super(EC_InternalUseOnlyConstructor, InClass)
3066 Пустое тело функции.
```

<a id="sym-1260672"></a>

## TFObjectPropertyBase::TFObjectPropertyBase

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3069 · function

```
TFObjectPropertyBase::TFObjectPropertyBase(FFieldVariant InOwner,const FName & InName)
```

AST · строки 3069–3073

```
3070 Инициализирует — : Super(InOwner, InName)
3072 Записывает в this->PropertyClass значение nullptr
```

<a id="sym-1260673"></a>

## TFObjectPropertyBase::TFObjectPropertyBase

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3075 · function

```
TFObjectPropertyBase::TFObjectPropertyBase(FFieldVariant InOwner,const FName & InName,EObjectFlags InObjectFlags)
```

AST · строки 3075–3075

```
3075 Инициализирует — : TFObjectPropertyBase(InOwner, InName)
3075 Пустое тело функции.
```

<a id="sym-1260674"></a>

## TFObjectPropertyBase::TFObjectPropertyBase

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3082 · function

```
TFObjectPropertyBase::TFObjectPropertyBase(FFieldVariant InOwner,const UECodeGen_Private::FObjectPropertyParams & Prop)
```

AST · строки 3082–3086

```
3083 Инициализирует — : Super(InOwner, Prop)
3085 Записывает в this->PropertyClass значение Prop.ClassFunc ? Prop.ClassFunc(ETypeConstructPhase::Inner) : nullptr
```

<a id="sym-1260675"></a>

## TFObjectPropertyBase::TFObjectPropertyBase

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3093 · function

```
TFObjectPropertyBase::TFObjectPropertyBase(FFieldVariant InOwner,const UECodeGen_Private::FObjectPropertyParamsWithoutClass & Prop,UClass * InClass)
```

AST · строки 3093–3097

```
3094 Инициализирует — : Super(InOwner, Prop)
3096 Записывает в this->PropertyClass значение InClass
```

<a id="sym-1260676"></a>

## TFObjectPropertyBase::TFObjectPropertyBase

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3101 · function

```
TFObjectPropertyBase::TFObjectPropertyBase(UE::CodeGen::ConstInit::FPropertyParams InBaseParams,UE::CodeGen::ConstInit::TObjectRefParam<UClass> InPropertyClass)
```

AST · строки 3101–3104

```
3102 Инициализирует — : Super(InBaseParams, InPropertyClass)
3103 Пустое тело функции.
```

<a id="sym-1260677"></a>

## TFObjectPropertyBase::TFObjectPropertyBase

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3109 · function

```
TFObjectPropertyBase::TFObjectPropertyBase(UField * InField)
```

AST · строки 3109–3112

```
3110 Инициализирует — : Super(InField)
3111 Пустое тело функции.
```

<a id="sym-1260678"></a>

## TFObjectPropertyBase::ContainsObjectReference

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3116 · function

```
bool TFObjectPropertyBase::ContainsObjectReference(TArray<const FStructProperty * > & EncounteredStructProps,EPropertyObjectReferenceType InReferenceType=EPropertyObjectReferenceType::Strong) const
```

AST · строки 3116–3121

```
3118 Возвращает (EnumHasAnyFlags(InReferenceType, EPropertyObjectReferenceType::Strong) && !TIsWeakPointerType<InTCppType>::Value) || (EnumHasAnyFlags(InReferenceType, EPropertyObjectReferenceType::Weak) && TIsWeakPointerType<InTCppType>::Value) || (EnumHasAnyFlags(InReferenceType, EPropertyObjectReferenceType::Soft) && TIsSoftObjectPointerType<InTCppType>::Value)
```

<a id="sym-1260679"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3130 · prototype

```
ENUM_CLASS_FLAGS(EObjectPropertyOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1260680"></a>

## FObjectProperty::DECLARE_FIELD_API

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3137 · prototype

```
FObjectProperty::DECLARE_FIELD_API(FObjectProperty,TFObjectPropertyBase<TObjectPtr<UObject>>,CASTCLASS_FObjectProperty,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-312)

<a id="sym-1260681"></a>

## FObjectProperty::FObjectProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3141 · function

```
FObjectProperty::FObjectProperty(FFieldVariant InOwner,const FName & InName,EObjectFlags InObjectFlags)
```

AST · строки 3141–3141

```
3141 Инициализирует — : FObjectProperty(InOwner, InName)
3141 Пустое тело функции.
```

<a id="sym-1260682"></a>

## FObjectProperty::FObjectProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3148 · prototype

```
UE_API FObjectProperty::FObjectProperty(FFieldVariant InOwner,const UECodeGen_Private::FObjectPropertyParams & Prop)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245938)

Комментарий исходника

```
Constructor used for constructing compiled in properties
@param InOwner Owner of the property
@param PropBase Pointer to the compiled in structure describing the property
```

<a id="sym-1260683"></a>

## FObjectProperty::FObjectProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3151 · function

```
FObjectProperty::FObjectProperty(UE::CodeGen::ConstInit::FPropertyParams InBaseParams,UE::CodeGen::ConstInit::TObjectRefParam<UClass> PropertyClass)
```

AST · строки 3151–3154

```
3152 Инициализирует — : Super(InBaseParams, PropertyClass)
3153 Пустое тело функции.
```

<a id="sym-1260684"></a>

## FObjectProperty::FObjectProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3158 · prototype

```
UE_API FObjectProperty::FObjectProperty(UField * InField)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245939)

<a id="sym-1260685"></a>

## FObjectProperty::GetCPPType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3162 · prototype

```
UE_API FString FObjectProperty::GetCPPType(FString * ExtendedTypeText,uint32 CPPExportFlags) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245940)

Комментарий исходника

```
UHT interface
```

<a id="sym-1260686"></a>

## FObjectProperty::GetCPPMacroType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3163 · prototype

```
UE_API FString FObjectProperty::GetCPPMacroType(FString & ExtendedTypeText) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245941)

<a id="sym-1260687"></a>

## FObjectProperty::SerializeItem

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3167 · prototype

```
UE_API void FObjectProperty::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > Value,void const * Defaults) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245945)

Комментарий исходника

```
FProperty interface
```

<a id="sym-1260688"></a>

## FObjectProperty::NetSerializeItem

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3169 · prototype

```
UE_API bool FObjectProperty::NetSerializeItem(FArchive & Ar,UPackageMap * Map,TNotNull<void * > Data,TArray<uint8> * MetaData=nullptr) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245948)

<a id="sym-1260689"></a>

## FObjectProperty::EmitReferenceInfo

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3171 · prototype

```
UE_API void FObjectProperty::EmitReferenceInfo(UE::GC::FSchemaBuilder & Schema,int32 BaseOffset,TArray<const FStructProperty * > & EncounteredStructProps,UE::GC::FPropertyStack & DebugPath)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243637)

<a id="sym-1260690"></a>

## FObjectProperty::ImportText_Internal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3172 · prototype

```
UE_API const TCHAR * FObjectProperty::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * OwnerObject,int32 PortFlags,FOutputDevice * ErrorText) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245949)

<a id="sym-1260691"></a>

## FObjectProperty::ConvertFromType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3173 · prototype

```
UE_API EConvertFromTypeResult FObjectProperty::ConvertFromType(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot,uint8 * Data,const UStruct * DefaultsStruct,const uint8 * Defaults)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245942)

<a id="sym-1260692"></a>

## FObjectProperty::AllowCrossLevel

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3174 · prototype

```
UE_API bool FObjectProperty::AllowCrossLevel() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245944)

<a id="sym-1260693"></a>

## FObjectProperty::GetValueTypeHashInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3176 · prototype

```
UE_API uint32 FObjectProperty::GetValueTypeHashInternal(const void * Src) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245950)

<a id="sym-1260694"></a>

## FObjectProperty::CopyValuesInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3177 · prototype

```
UE_API void FObjectProperty::CopyValuesInternal(void * Dest,void const * Src,int32 Count) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245965)

<a id="sym-1260695"></a>

## FObjectProperty::CopySingleValueToScriptVM

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3179 · prototype

```
UE_API void FObjectProperty::CopySingleValueToScriptVM(void * Dest,void const * Src) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1260696"></a>

## FObjectProperty::CopySingleValueFromScriptVM

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3180 · prototype

```
UE_API void FObjectProperty::CopySingleValueFromScriptVM(void * Dest,void const * Src) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1260697"></a>

## FObjectProperty::CopyCompleteValueToScriptVM

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3181 · prototype

```
UE_API void FObjectProperty::CopyCompleteValueToScriptVM(void * Dest,void const * Src) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1260698"></a>

## FObjectProperty::CopyCompleteValueFromScriptVM

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3182 · prototype

```
UE_API void FObjectProperty::CopyCompleteValueFromScriptVM(void * Dest,void const * Src) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1260699"></a>

## FObjectProperty::CopyCompleteValueToScriptVM_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3183 · prototype

```
UE_API void FObjectProperty::CopyCompleteValueToScriptVM_InContainer(void * OutValue,void const * InContainer) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245963)

<a id="sym-1260700"></a>

## FObjectProperty::CopyCompleteValueFromScriptVM_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3184 · prototype

```
UE_API void FObjectProperty::CopyCompleteValueFromScriptVM_InContainer(void * OutContainer,void const * InValue) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245964)

<a id="sym-1260701"></a>

## FObjectProperty::Identical

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3185 · prototype

```
UE_API bool FObjectProperty::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245943)

<a id="sym-1260702"></a>

## FObjectProperty::GetObjectPropertyValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3189 · prototype

```
UE_API UObject * FObjectProperty::GetObjectPropertyValue(const void * PropertyValueAddress) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245951)

Комментарий исходника

```
FObjectPropertyBase interface
```

<a id="sym-1260703"></a>

## FObjectProperty::GetObjectPtrPropertyValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3190 · prototype

```
UE_API TObjectPtr<UObject> FObjectProperty::GetObjectPtrPropertyValue(const void * PropertyValueAddress) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245952)

<a id="sym-1260704"></a>

## FObjectProperty::GetObjectPropertyValue_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3191 · prototype

```
UE_API UObject * FObjectProperty::GetObjectPropertyValue_InContainer(const void * ContainerAddress,int32 ArrayIndex=0) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245953)

<a id="sym-1260705"></a>

## FObjectProperty::GetObjectPtrPropertyValue_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3192 · prototype

```
UE_API TObjectPtr<UObject> FObjectProperty::GetObjectPtrPropertyValue_InContainer(const void * ContainerAddress,int32 ArrayIndex=0) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245954)

<a id="sym-1260706"></a>

## FObjectProperty::SetObjectPropertyValueUnchecked

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3194 · prototype

```
UE_API void FObjectProperty::SetObjectPropertyValueUnchecked(void * PropertyValueAddress,UObject * Value) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245956)

<a id="sym-1260707"></a>

## FObjectProperty::SetObjectPtrPropertyValueUnchecked

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3195 · prototype

```
UE_API void FObjectProperty::SetObjectPtrPropertyValueUnchecked(void * PropertyValueAddress,TObjectPtr<UObject> Ptr) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245955)

<a id="sym-1260708"></a>

## FObjectProperty::SetObjectPropertyValueUnchecked_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3196 · prototype

```
UE_API void FObjectProperty::SetObjectPropertyValueUnchecked_InContainer(void * ContainerAddress,UObject * Value,int32 ArrayIndex=0) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245958)

<a id="sym-1260709"></a>

## FObjectProperty::SetObjectPtrPropertyValueUnchecked_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3197 · prototype

```
UE_API void FObjectProperty::SetObjectPtrPropertyValueUnchecked_InContainer(void * ContainerAddress,TObjectPtr<UObject> Ptr,int32 ArrayIndex=0) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245957)

<a id="sym-1260710"></a>

## FObjectProperty::PostSerializeObjectItem

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3209 · prototype

```
UE_API void FObjectProperty::PostSerializeObjectItem(FArchive & SerializingArchive,void * Value,UObject * CurrentValue,UObject * ObjectValue,EObjectPropertyOptions Options=EObjectPropertyOptions::None,const void * Defaults=nullptr) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245946)

Комментарий исходника

```
Performs post serialization steps after loading a property value
@param SerializingArchive Archive used for serialization
@param Value Property address
@param CurrentValue Current Object value
@param ObjectValue Deserialized Object value
@param Defaults Defaults used during serialization
```

<a id="sym-1260711"></a>

## FObjectProperty::GetObjectPtrPropertyValuePtr

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3211 · function

```
TObjectPtr<UObject> * FObjectProperty::GetObjectPtrPropertyValuePtr(const void * PropertyValueAddress) const
```

AST · строки 3211–3214

```
3213 Возвращает reinterpret_cast<TObjectPtr<UObject>*>(const_cast<void*>(PropertyValueAddress))
```

<a id="sym-1260712"></a>

## FObjectProperty::GetObjectPtrPropertyValueRef

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3216 · function

```
TObjectPtr<UObject> & FObjectProperty::GetObjectPtrPropertyValueRef(const void * PropertyValueAddress) const
```

Границы Ctags · строки 3216–3219

```
3218 Возвращает *reinterpret_cast<TObjectPtr<UObject>*>(const_cast<void*>(PropertyValueAddress))
```

<a id="sym-1260713"></a>

## FObjectProperty::HasIntrusiveUnsetOptionalState

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3221 · function

```
bool FObjectProperty::HasIntrusiveUnsetOptionalState() const
```

AST · строки 3221–3227

```
3226 Возвращает (PropertyFlags & CPF_NonNullable) != 0
```

<a id="sym-1260714"></a>

## FObjectProperty::InitializeIntrusiveUnsetOptionalValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3229 · function

```
void FObjectProperty::InitializeIntrusiveUnsetOptionalValue(void * Data) const
```

Передаёт управление ClearValue с аргументами Data. Сам вызов записан как отдельная инструкция.

AST · строки 3229–3232

```
3231 Вызывает ClearValue(Data)
```

<a id="sym-1260715"></a>

## FObjectProperty::IsIntrusiveOptionalValueSet

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3234 · function

```
bool FObjectProperty::IsIntrusiveOptionalValueSet(const void * Data) const
```

AST · строки 3234–3238

```
3236 Вызывает checkSlow(!IsNative())
3237 Возвращает GetPropertyValue(Data) != nullptr
```

<a id="sym-1260716"></a>

## FObjectProperty::ClearIntrusiveOptionalValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3240 · function

```
void FObjectProperty::ClearIntrusiveOptionalValue(void * Data) const
```

AST · строки 3240–3244

```
3242 Вызывает checkSlow(!IsNative())
3243 Вызывает ClearValue(Data)
```

<a id="sym-1260717"></a>

## FObjectProperty::EmitIntrusiveOptionalReferenceInfo

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3246 · prototype

```
UE_API void FObjectProperty::EmitIntrusiveOptionalReferenceInfo(UE::GC::FSchemaBuilder & Schema,int32 BaseOffset,TArray<const FStructProperty * > & EncounteredStructProps,UE::GC::FPropertyStack & DebugPath)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243638)

<a id="sym-1260718"></a>

## FWeakObjectProperty::DECLARE_FIELD_API

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3254 · prototype

```
FWeakObjectProperty::DECLARE_FIELD_API(FWeakObjectProperty,TFObjectPropertyBase<FWeakObjectPtr>,CASTCLASS_FWeakObjectProperty,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-312)

<a id="sym-1260719"></a>

## FWeakObjectProperty::FWeakObjectProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3258 · function

```
FWeakObjectProperty::FWeakObjectProperty(FFieldVariant InOwner,const FName & InName,EObjectFlags InObjectFlags)
```

AST · строки 3258–3258

```
3258 Инициализирует — : FWeakObjectProperty(InOwner, InName)
3258 Пустое тело функции.
```

<a id="sym-1260720"></a>

## FWeakObjectProperty::FWeakObjectProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3265 · prototype

```
UE_API FWeakObjectProperty::FWeakObjectProperty(FFieldVariant InOwner,const UECodeGen_Private::FWeakObjectPropertyParams & Prop)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246302)

Комментарий исходника

```
Constructor used for constructing compiled in properties
@param InOwner Owner of the property
@param PropBase Pointer to the compiled in structure describing the property
```

<a id="sym-1260721"></a>

## FWeakObjectProperty::FWeakObjectProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3268 · function

```
FWeakObjectProperty::FWeakObjectProperty(UE::CodeGen::ConstInit::FPropertyParams InBaseParams,UE::CodeGen::ConstInit::TObjectRefParam<UClass> PropertyClass)
```

AST · строки 3268–3271

```
3269 Инициализирует — : Super(InBaseParams, PropertyClass)
3270 Пустое тело функции.
```

<a id="sym-1260722"></a>

## FWeakObjectProperty::FWeakObjectProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3275 · prototype

```
UE_API FWeakObjectProperty::FWeakObjectProperty(UField * InField)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246303)

<a id="sym-1260723"></a>

## FWeakObjectProperty::GetCPPMacroType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3279 · prototype

```
UE_API FString FWeakObjectProperty::GetCPPMacroType(FString & ExtendedTypeText) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246305)

Комментарий исходника

```
UHT interface
```

<a id="sym-1260724"></a>

## FWeakObjectProperty::GetCPPType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3280 · prototype

```
UE_API FString FWeakObjectProperty::GetCPPType(FString * ExtendedTypeText,uint32 CPPExportFlags) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246304)

<a id="sym-1260725"></a>

## FWeakObjectProperty::SerializeItem

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3284 · prototype

```
UE_API void FWeakObjectProperty::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > Value,void const * Defaults) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246307)

Комментарий исходника

```
FProperty interface
```

<a id="sym-1260726"></a>

## FWeakObjectProperty::Identical

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3286 · prototype

```
UE_API bool FWeakObjectProperty::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246308)

<a id="sym-1260727"></a>

## FWeakObjectProperty::NetSerializeItem

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3287 · prototype

```
UE_API bool FWeakObjectProperty::NetSerializeItem(FArchive & Ar,UPackageMap * Map,TNotNull<void * > Data,TArray<uint8> * MetaData=nullptr) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246309)

<a id="sym-1260728"></a>

## FWeakObjectProperty::LinkInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3290 · prototype

```
UE_API void FWeakObjectProperty::LinkInternal(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246306)

<a id="sym-1260729"></a>

## FWeakObjectProperty::GetValueTypeHashInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3292 · prototype

```
UE_API uint32 FWeakObjectProperty::GetValueTypeHashInternal(const void * Src) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246318)

<a id="sym-1260730"></a>

## FWeakObjectProperty::CopySingleValueToScriptVM

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3294 · prototype

```
UE_API void FWeakObjectProperty::CopySingleValueToScriptVM(void * Dest,void const * Src) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246319)

<a id="sym-1260731"></a>

## FWeakObjectProperty::CopySingleValueFromScriptVM

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3295 · prototype

```
UE_API void FWeakObjectProperty::CopySingleValueFromScriptVM(void * Dest,void const * Src) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246320)

<a id="sym-1260732"></a>

## FWeakObjectProperty::CopyCompleteValueToScriptVM

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3296 · prototype

```
UE_API void FWeakObjectProperty::CopyCompleteValueToScriptVM(void * Dest,void const * Src) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246321)

<a id="sym-1260733"></a>

## FWeakObjectProperty::CopyCompleteValueFromScriptVM

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3297 · prototype

```
UE_API void FWeakObjectProperty::CopyCompleteValueFromScriptVM(void * Dest,void const * Src) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246322)

<a id="sym-1260734"></a>

## FWeakObjectProperty::CopyCompleteValueToScriptVM_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3298 · prototype

```
UE_API void FWeakObjectProperty::CopyCompleteValueToScriptVM_InContainer(void * OutValue,void const * InContainer) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246323)

<a id="sym-1260735"></a>

## FWeakObjectProperty::CopyCompleteValueFromScriptVM_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3299 · prototype

```
UE_API void FWeakObjectProperty::CopyCompleteValueFromScriptVM_InContainer(void * OutContainer,void const * InValue) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246324)

<a id="sym-1260736"></a>

## FWeakObjectProperty::GetObjectPropertyValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3303 · prototype

```
UE_API UObject * FWeakObjectProperty::GetObjectPropertyValue(const void * PropertyValueAddress) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246310)

Комментарий исходника

```
FObjectProperty interface
```

<a id="sym-1260737"></a>

## FWeakObjectProperty::GetObjectPtrPropertyValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3304 · prototype

```
UE_API TObjectPtr<UObject> FWeakObjectProperty::GetObjectPtrPropertyValue(const void * PropertyValueAddress) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246311)

<a id="sym-1260738"></a>

## FWeakObjectProperty::GetObjectPropertyValue_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3305 · prototype

```
UE_API UObject * FWeakObjectProperty::GetObjectPropertyValue_InContainer(const void * ContainerAddress,int32 ArrayIndex=0) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246312)

<a id="sym-1260739"></a>

## FWeakObjectProperty::GetObjectPtrPropertyValue_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3306 · prototype

```
UE_API TObjectPtr<UObject> FWeakObjectProperty::GetObjectPtrPropertyValue_InContainer(const void * ContainerAddress,int32 ArrayIndex=0) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246313)

<a id="sym-1260740"></a>

## FWeakObjectProperty::SetObjectPropertyValueUnchecked

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3308 · prototype

```
UE_API void FWeakObjectProperty::SetObjectPropertyValueUnchecked(void * PropertyValueAddress,UObject * Value) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246314)

<a id="sym-1260741"></a>

## FWeakObjectProperty::SetObjectPtrPropertyValueUnchecked

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3309 · prototype

```
UE_API void FWeakObjectProperty::SetObjectPtrPropertyValueUnchecked(void * PropertyValueAddress,TObjectPtr<UObject> Ptr) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246315)

<a id="sym-1260742"></a>

## FWeakObjectProperty::SetObjectPropertyValueUnchecked_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3310 · prototype

```
UE_API void FWeakObjectProperty::SetObjectPropertyValueUnchecked_InContainer(void * ContainerAddress,UObject * Value,int32 ArrayIndex=0) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246316)

<a id="sym-1260743"></a>

## FWeakObjectProperty::SetObjectPtrPropertyValueUnchecked_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3311 · prototype

```
UE_API void FWeakObjectProperty::SetObjectPtrPropertyValueUnchecked_InContainer(void * ContainerAddress,TObjectPtr<UObject> Ptr,int32 ArrayIndex=0) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246317)

<a id="sym-1260744"></a>

## FLazyObjectProperty::DECLARE_FIELD_API

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3321 · prototype

```
FLazyObjectProperty::DECLARE_FIELD_API(FLazyObjectProperty,TFObjectPropertyBase<FLazyObjectPtr>,CASTCLASS_FLazyObjectProperty,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-312)

<a id="sym-1260745"></a>

## FLazyObjectProperty::FLazyObjectProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3325 · function

```
FLazyObjectProperty::FLazyObjectProperty(FFieldVariant InOwner,const FName & InName,EObjectFlags InObjectFlags)
```

AST · строки 3325–3325

```
3325 Инициализирует — : FLazyObjectProperty(InOwner, InName)
3325 Пустое тело функции.
```

<a id="sym-1260746"></a>

## FLazyObjectProperty::FLazyObjectProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3332 · prototype

```
UE_API FLazyObjectProperty::FLazyObjectProperty(FFieldVariant InOwner,const UECodeGen_Private::FLazyObjectPropertyParams & Prop)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245799)

Комментарий исходника

```
Constructor used for constructing compiled in properties
@param InOwner Owner of the property
@param PropBase Pointer to the compiled in structure describing the property
```

<a id="sym-1260747"></a>

## FLazyObjectProperty::FLazyObjectProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3335 · prototype

```
UE_API FLazyObjectProperty::FLazyObjectProperty(UField * InField)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245800)

<a id="sym-1260748"></a>

## FLazyObjectProperty::FLazyObjectProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3339 · function

```
FLazyObjectProperty::FLazyObjectProperty(UE::CodeGen::ConstInit::FPropertyParams InBaseParams,UE::CodeGen::ConstInit::TObjectRefParam<UClass> PropertyClass)
```

AST · строки 3339–3342

```
3340 Инициализирует — : Super(InBaseParams, PropertyClass)
3341 Пустое тело функции.
```

<a id="sym-1260749"></a>

## FLazyObjectProperty::GetCPPMacroType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3346 · prototype

```
UE_API FString FLazyObjectProperty::GetCPPMacroType(FString & ExtendedTypeText) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245802)

Комментарий исходника

```
UHT interface
```

<a id="sym-1260750"></a>

## FLazyObjectProperty::GetCPPType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3347 · prototype

```
UE_API FString FLazyObjectProperty::GetCPPType(FString * ExtendedTypeText,uint32 CPPExportFlags) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245801)

<a id="sym-1260751"></a>

## FLazyObjectProperty::GetID

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3351 · prototype

```
UE_API FName FLazyObjectProperty::GetID() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245803)

Комментарий исходника

```
FProperty interface
```

<a id="sym-1260752"></a>

## FLazyObjectProperty::Identical

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3352 · prototype

```
UE_API bool FLazyObjectProperty::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245805)

<a id="sym-1260753"></a>

## FLazyObjectProperty::SerializeItem

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3353 · prototype

```
UE_API void FLazyObjectProperty::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > Value,void const * Defaults) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245804)

<a id="sym-1260754"></a>

## FLazyObjectProperty::CopySingleValueToScriptVM

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3354 · prototype

```
UE_API void FLazyObjectProperty::CopySingleValueToScriptVM(void * Dest,void const * Src) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245816)

<a id="sym-1260755"></a>

## FLazyObjectProperty::CopySingleValueFromScriptVM

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3355 · prototype

```
UE_API void FLazyObjectProperty::CopySingleValueFromScriptVM(void * Dest,void const * Src) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245817)

<a id="sym-1260756"></a>

## FLazyObjectProperty::CopyCompleteValueToScriptVM

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3356 · prototype

```
UE_API void FLazyObjectProperty::CopyCompleteValueToScriptVM(void * Dest,void const * Src) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245818)

<a id="sym-1260757"></a>

## FLazyObjectProperty::CopyCompleteValueFromScriptVM

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3357 · prototype

```
UE_API void FLazyObjectProperty::CopyCompleteValueFromScriptVM(void * Dest,void const * Src) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245819)

<a id="sym-1260758"></a>

## FLazyObjectProperty::CopyCompleteValueToScriptVM_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3358 · prototype

```
UE_API void FLazyObjectProperty::CopyCompleteValueToScriptVM_InContainer(void * OutValue,void const * InContainer) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245820)

<a id="sym-1260759"></a>

## FLazyObjectProperty::CopyCompleteValueFromScriptVM_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3359 · prototype

```
UE_API void FLazyObjectProperty::CopyCompleteValueFromScriptVM_InContainer(void * OutContainer,void const * InValue) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245821)

<a id="sym-1260760"></a>

## FLazyObjectProperty::GetObjectPropertyValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3363 · prototype

```
UE_API UObject * FLazyObjectProperty::GetObjectPropertyValue(const void * PropertyValueAddress) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245806)

Комментарий исходника

```
FObjectProperty interface
```

<a id="sym-1260761"></a>

## FLazyObjectProperty::GetObjectPtrPropertyValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3364 · prototype

```
UE_API TObjectPtr<UObject> FLazyObjectProperty::GetObjectPtrPropertyValue(const void * PropertyValueAddress) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245807)

<a id="sym-1260762"></a>

## FLazyObjectProperty::GetObjectPropertyValue_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3365 · prototype

```
UE_API UObject * FLazyObjectProperty::GetObjectPropertyValue_InContainer(const void * ContainerAddress,int32 ArrayIndex=0) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245808)

<a id="sym-1260763"></a>

## FLazyObjectProperty::GetObjectPtrPropertyValue_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3366 · prototype

```
UE_API TObjectPtr<UObject> FLazyObjectProperty::GetObjectPtrPropertyValue_InContainer(const void * ContainerAddress,int32 ArrayIndex=0) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245809)

<a id="sym-1260764"></a>

## FLazyObjectProperty::SetObjectPropertyValueUnchecked

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3368 · prototype

```
UE_API void FLazyObjectProperty::SetObjectPropertyValueUnchecked(void * PropertyValueAddress,UObject * Value) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245810)

<a id="sym-1260765"></a>

## FLazyObjectProperty::SetObjectPtrPropertyValueUnchecked

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3369 · prototype

```
UE_API void FLazyObjectProperty::SetObjectPtrPropertyValueUnchecked(void * PropertyValueAddress,TObjectPtr<UObject> Ptr) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245811)

<a id="sym-1260766"></a>

## FLazyObjectProperty::SetObjectPropertyValueUnchecked_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3370 · prototype

```
UE_API void FLazyObjectProperty::SetObjectPropertyValueUnchecked_InContainer(void * ContainerAddress,UObject * Value,int32 ArrayIndex=0) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245812)

<a id="sym-1260767"></a>

## FLazyObjectProperty::SetObjectPtrPropertyValueUnchecked_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3371 · prototype

```
UE_API void FLazyObjectProperty::SetObjectPtrPropertyValueUnchecked_InContainer(void * ContainerAddress,TObjectPtr<UObject> Ptr,int32 ArrayIndex=0) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245813)

<a id="sym-1260768"></a>

## FLazyObjectProperty::AllowCrossLevel

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3373 · prototype

```
UE_API bool FLazyObjectProperty::AllowCrossLevel() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245814)

<a id="sym-1260769"></a>

## FLazyObjectProperty::GetValueTypeHashInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3375 · prototype

```
UE_API uint32 FLazyObjectProperty::GetValueTypeHashInternal(const void * Src) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245815)

<a id="sym-1260770"></a>

## FSoftObjectProperty::DECLARE_FIELD_API

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3385 · prototype

```
FSoftObjectProperty::DECLARE_FIELD_API(FSoftObjectProperty,TFObjectPropertyBase<FSoftObjectPtr>,CASTCLASS_FSoftObjectProperty,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-312)

<a id="sym-1260771"></a>

## FSoftObjectProperty::FSoftObjectProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3389 · function

```
FSoftObjectProperty::FSoftObjectProperty(FFieldVariant InOwner,const FName & InName,EObjectFlags InObjectFlags)
```

AST · строки 3389–3389

```
3389 Инициализирует — : FSoftObjectProperty(InOwner, InName)
3389 Пустое тело функции.
```

<a id="sym-1260772"></a>

## FSoftObjectProperty::FSoftObjectProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3396 · prototype

```
UE_API FSoftObjectProperty::FSoftObjectProperty(FFieldVariant InOwner,const UECodeGen_Private::FSoftObjectPropertyParams & Prop)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246127)

Комментарий исходника

```
Constructor used for constructing compiled-in properties
@param InOwner Owner of the property
@param PropBase Pointer to the compiled in structure describing the property
```

<a id="sym-1260773"></a>

## FSoftObjectProperty::FSoftObjectProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3404 · prototype

```
UE_API FSoftObjectProperty::FSoftObjectProperty(FFieldVariant InOwner,const UECodeGen_Private::FObjectPropertyParamsWithoutClass & Prop,UClass * InClass)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246128)

Комментарий исходника

```
Constructor used for constructing compiled-in properties
@param InOwner Owner of the property
@param PropBase Pointer to the compiled in structure describing the property
@param Class Class of the object this property represents
```

<a id="sym-1260774"></a>

## FSoftObjectProperty::FSoftObjectProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3407 · function

```
FSoftObjectProperty::FSoftObjectProperty(UE::CodeGen::ConstInit::FPropertyParams InBaseParams,UE::CodeGen::ConstInit::TObjectRefParam<UClass> PropertyClass)
```

AST · строки 3407–3410

```
3408 Инициализирует — : Super(InBaseParams, PropertyClass)
3409 Пустое тело функции.
```

<a id="sym-1260775"></a>

## FSoftObjectProperty::FSoftObjectProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3414 · prototype

```
UE_API FSoftObjectProperty::FSoftObjectProperty(UField * InField)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246129)

<a id="sym-1260776"></a>

## FSoftObjectProperty::GetCPPMacroType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3418 · prototype

```
UE_API FString FSoftObjectProperty::GetCPPMacroType(FString & ExtendedTypeText) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246131)

Комментарий исходника

```
UHT interface
```

<a id="sym-1260777"></a>

## FSoftObjectProperty::GetID

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3422 · prototype

```
UE_API FName FSoftObjectProperty::GetID() const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246132)

Комментарий исходника

```
FProperty interface
```

<a id="sym-1260778"></a>

## FSoftObjectProperty::Identical

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3423 · prototype

```
UE_API bool FSoftObjectProperty::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246133)

<a id="sym-1260779"></a>

## FSoftObjectProperty::SerializeItem

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3424 · prototype

```
UE_API void FSoftObjectProperty::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > Value,void const * Defaults) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246135)

<a id="sym-1260780"></a>

## FSoftObjectProperty::NetSerializeItem

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3425 · prototype

```
UE_API bool FSoftObjectProperty::NetSerializeItem(FArchive & Ar,UPackageMap * Map,TNotNull<void * > Data,TArray<uint8> * MetaData=nullptr) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246136)

<a id="sym-1260781"></a>

## FSoftObjectProperty::LinkInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3427 · prototype

```
UE_API void FSoftObjectProperty::LinkInternal(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246134)

<a id="sym-1260782"></a>

## FSoftObjectProperty::ExportText_Internal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3428 · prototype

```
UE_API void FSoftObjectProperty::ExportText_Internal(FString & ValueStr,TNotNull<const void * > PropertyValueOrContainer,EPropertyPointerType PropertyPointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246137)

<a id="sym-1260783"></a>

## FSoftObjectProperty::ImportText_Internal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3429 · prototype

```
UE_API const TCHAR * FSoftObjectProperty::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * OwnerObject,int32 PortFlags,FOutputDevice * ErrorText) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246138)

<a id="sym-1260784"></a>

## FSoftObjectProperty::ConvertFromType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3431 · prototype

```
UE_API EConvertFromTypeResult FSoftObjectProperty::ConvertFromType(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot,uint8 * Data,const UStruct * DefaultsStruct,const uint8 * Defaults)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246139)

<a id="sym-1260785"></a>

## FSoftObjectProperty::LoadObjectPropertyValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3435 · prototype

```
UE_API UObject * FSoftObjectProperty::LoadObjectPropertyValue(const void * PropertyValueAddress) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246140)

Комментарий исходника

```
FObjectProperty interface
```

<a id="sym-1260786"></a>

## FSoftObjectProperty::GetObjectPropertyValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3437 · prototype

```
UE_API UObject * FSoftObjectProperty::GetObjectPropertyValue(const void * PropertyValueAddress) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246141)

<a id="sym-1260787"></a>

## FSoftObjectProperty::GetObjectPtrPropertyValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3438 · prototype

```
UE_API TObjectPtr<UObject> FSoftObjectProperty::GetObjectPtrPropertyValue(const void * PropertyValueAddress) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246142)

<a id="sym-1260788"></a>

## FSoftObjectProperty::GetObjectPropertyValue_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3439 · prototype

```
UE_API UObject * FSoftObjectProperty::GetObjectPropertyValue_InContainer(const void * ContainerAddress,int32 ArrayIndex=0) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246143)

<a id="sym-1260789"></a>

## FSoftObjectProperty::GetObjectPtrPropertyValue_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3440 · prototype

```
UE_API TObjectPtr<UObject> FSoftObjectProperty::GetObjectPtrPropertyValue_InContainer(const void * ContainerAddress,int32 ArrayIndex=0) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246144)

<a id="sym-1260790"></a>

## FSoftObjectProperty::SetObjectPropertyValueUnchecked

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3442 · prototype

```
UE_API void FSoftObjectProperty::SetObjectPropertyValueUnchecked(void * PropertyValueAddress,UObject * Value) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246145)

<a id="sym-1260791"></a>

## FSoftObjectProperty::SetObjectPtrPropertyValueUnchecked

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3443 · prototype

```
UE_API void FSoftObjectProperty::SetObjectPtrPropertyValueUnchecked(void * PropertyValueAddress,TObjectPtr<UObject> Ptr) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246146)

<a id="sym-1260792"></a>

## FSoftObjectProperty::SetObjectPropertyValueUnchecked_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3444 · prototype

```
UE_API void FSoftObjectProperty::SetObjectPropertyValueUnchecked_InContainer(void * ContainerAddress,UObject * Value,int32 ArrayIndex=0) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246147)

<a id="sym-1260793"></a>

## FSoftObjectProperty::SetObjectPtrPropertyValueUnchecked_InContainer

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3445 · prototype

```
UE_API void FSoftObjectProperty::SetObjectPtrPropertyValueUnchecked_InContainer(void * ContainerAddress,TObjectPtr<UObject> Ptr,int32 ArrayIndex=0) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246148)

<a id="sym-1260794"></a>

## FSoftObjectProperty::AllowCrossLevel

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3447 · prototype

```
UE_API bool FSoftObjectProperty::AllowCrossLevel() const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246149)

<a id="sym-1260795"></a>

## FSoftObjectProperty::GetCPPType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3448 · prototype

```
UE_API FString FSoftObjectProperty::GetCPPType(FString * ExtendedTypeText,uint32 CPPExportFlags) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246130)

<a id="sym-1260796"></a>

## FSoftObjectProperty::GetValueTypeHashInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3451 · prototype

```
UE_API uint32 FSoftObjectProperty::GetValueTypeHashInternal(const void * Src) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246150)

<a id="sym-1260797"></a>

## FClassProperty::DECLARE_FIELD_API

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3467 · prototype

```
FClassProperty::DECLARE_FIELD_API(FClassProperty,FObjectProperty,CASTCLASS_FClassProperty,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-312)

<a id="sym-1260798"></a>

## FClassProperty::FClassProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3473 · prototype

```
UE_API FClassProperty::FClassProperty(FFieldVariant InOwner,const FName & InName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1260799"></a>

## FClassProperty::FClassProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3475 · function

```
FClassProperty::FClassProperty(FFieldVariant InOwner,const FName & InName,EObjectFlags InObjectFlags)
```

AST · строки 3475–3475

```
3475 Инициализирует — : FClassProperty(InOwner, InName)
3475 Пустое тело функции.
```

<a id="sym-1260800"></a>

## FClassProperty::FClassProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3482 · prototype

```
UE_API FClassProperty::FClassProperty(FFieldVariant InOwner,const UECodeGen_Private::FClassPropertyParams & Prop)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245683)

Комментарий исходника

```
Constructor used for constructing compiled in properties
@param InOwner Owner of the property
@param PropBase Pointer to the compiled in structure describing the property
```

<a id="sym-1260801"></a>

## FClassProperty::FClassProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3485 · function

```
FClassProperty::FClassProperty(UE::CodeGen::ConstInit::FPropertyParams InBaseParams,UE::CodeGen::ConstInit::TObjectRefParam<UClass> InPropertyClass,UE::CodeGen::ConstInit::TObjectRefParam<UClass> InMetaClass)
```

AST · строки 3485–3493

```
3490 Инициализирует — : Super(InBaseParams, InPropertyClass) , MetaClass(InMetaClass)
3492 Пустое тело функции.
```

<a id="sym-1260802"></a>

## FClassProperty::FClassProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3497 · prototype

```
UE_API FClassProperty::FClassProperty(UField * InField)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245684)

<a id="sym-1260803"></a>

## FClassProperty::Serialize

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3501 · prototype

```
UE_API void FClassProperty::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245686)

Комментарий исходника

```
UObject interface
```

<a id="sym-1260804"></a>

## FClassProperty::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3502 · prototype

```
UE_API void FClassProperty::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245688)

<a id="sym-1260805"></a>

## FClassProperty::LinkCompiledInPointerFields

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3504 · prototype

```
UE_API void FClassProperty::LinkCompiledInPointerFields(UE::CoreUObject::Private::FCompiledInObjectLinker & Linker)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242600)

<a id="sym-1260806"></a>

## FClassProperty::PostDuplicate

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3509 · prototype

```
UE_API void FClassProperty::PostDuplicate(const FField & InField)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245685)

Комментарий исходника

```
Field Interface
```

<a id="sym-1260807"></a>

## FClassProperty::GetCPPType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3512 · prototype

```
UE_API FString FClassProperty::GetCPPType(FString * ExtendedTypeText,uint32 CPPExportFlags) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245691)

Комментарий исходника

```
UHT interface
```

<a id="sym-1260808"></a>

## FClassProperty::GetCPPMacroType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3513 · prototype

```
UE_API FString FClassProperty::GetCPPMacroType(FString & ExtendedTypeText) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245692)

<a id="sym-1260809"></a>

## FClassProperty::ImportText_Internal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3517 · prototype

```
UE_API const TCHAR * FClassProperty::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * OwnerObject,int32 PortFlags,FOutputDevice * ErrorText) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245689)

Комментарий исходника

```
FProperty interface
```

<a id="sym-1260810"></a>

## FClassProperty::SameType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3518 · prototype

```
UE_API bool FClassProperty::SameType(const FProperty * Other) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245693)

<a id="sym-1260811"></a>

## FClassProperty::Identical

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3519 · prototype

```
UE_API bool FClassProperty::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245694)

<a id="sym-1260812"></a>

## FClassProperty::AppendSchemaHash

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3521 · prototype

```
UE_API void FClassProperty::AppendSchemaHash(FBlake3 & Builder,bool bSkipEditorOnly) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245695)

<a id="sym-1260813"></a>

## FClassProperty::SetMetaClass

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3536 · prototype

```
UE_API void FClassProperty::SetMetaClass(UClass * NewMetaClass)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245687)

<a id="sym-1260814"></a>

## FClassProperty::SetMetaClass

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3538 · function

```
UE_FORCEINLINE_HINT void FClassProperty::SetMetaClass(UClass * NewMetaClass)
```

Выполняет присваивание MetaClass из NewMetaClass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3538–3538

```
3538 Записывает в MetaClass значение NewMetaClass
```

<a id="sym-1260815"></a>

## FSoftClassProperty::DECLARE_FIELD_API

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3552 · prototype

```
FSoftClassProperty::DECLARE_FIELD_API(FSoftClassProperty,FSoftObjectProperty,CASTCLASS_FSoftClassProperty,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-312)

<a id="sym-1260816"></a>

## FSoftClassProperty::FSoftClassProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3558 · prototype

```
UE_API FSoftClassProperty::FSoftClassProperty(FFieldVariant InOwner,const FName & InName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1260817"></a>

## FSoftClassProperty::FSoftClassProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3560 · function

```
FSoftClassProperty::FSoftClassProperty(FFieldVariant InOwner,const FName & InName,EObjectFlags InObjectFlags)
```

AST · строки 3560–3560

```
3560 Инициализирует — : FSoftClassProperty(InOwner, InName)
3560 Пустое тело функции.
```

<a id="sym-1260818"></a>

## FSoftClassProperty::FSoftClassProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3567 · prototype

```
UE_API FSoftClassProperty::FSoftClassProperty(FFieldVariant InOwner,const UECodeGen_Private::FSoftClassPropertyParams & Prop)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246117)

Комментарий исходника

```
Constructor used for constructing compiled in properties
@param InOwner Owner of the property
@param PropBase Pointer to the compiled in structure describing the property
```

<a id="sym-1260819"></a>

## FSoftClassProperty::FSoftClassProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3570 · function

```
FSoftClassProperty::FSoftClassProperty(UE::CodeGen::ConstInit::FPropertyParams InBaseParams,UE::CodeGen::ConstInit::TObjectRefParam<UClass> ClassClass,UE::CodeGen::ConstInit::TObjectRefParam<UClass> InMetaClass)
```

AST · строки 3570–3578

```
3575 Инициализирует — : Super(InBaseParams, ClassClass) , MetaClass(InMetaClass)
3577 Пустое тело функции.
```

<a id="sym-1260820"></a>

## FSoftClassProperty::FSoftClassProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3582 · prototype

```
UE_API FSoftClassProperty::FSoftClassProperty(UField * InField)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246118)

<a id="sym-1260821"></a>

## FSoftClassProperty::GetCPPType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3586 · prototype

```
UE_API FString FSoftClassProperty::GetCPPType(FString * ExtendedTypeText,uint32 CPPExportFlags) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246120)

Комментарий исходника

```
UHT interface
```

<a id="sym-1260822"></a>

## FSoftClassProperty::GetCPPMacroType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3587 · prototype

```
UE_API FString FSoftClassProperty::GetCPPMacroType(FString & ExtendedTypeText) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246121)

<a id="sym-1260823"></a>

## FSoftClassProperty::PostDuplicate

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3591 · prototype

```
UE_API void FSoftClassProperty::PostDuplicate(const FField & InField)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246119)

Комментарий исходника

```
Field Interface
```

<a id="sym-1260824"></a>

## FSoftClassProperty::Serialize

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3594 · prototype

```
UE_API void FSoftClassProperty::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246122)

Комментарий исходника

```
UObject interface
```

<a id="sym-1260825"></a>

## FSoftClassProperty::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3595 · prototype

```
UE_API void FSoftClassProperty::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246124)

<a id="sym-1260826"></a>

## FSoftClassProperty::LinkCompiledInPointerFields

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3597 · prototype

```
UE_API void FSoftClassProperty::LinkCompiledInPointerFields(UE::CoreUObject::Private::FCompiledInObjectLinker & Linker)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242601)

<a id="sym-1260827"></a>

## FSoftClassProperty::SameType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3602 · prototype

```
UE_API bool FSoftClassProperty::SameType(const FProperty * Other) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246125)

Комментарий исходника

```
FProperty interface
```

<a id="sym-1260828"></a>

## FSoftClassProperty::SetMetaClass

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3616 · prototype

```
UE_API void FSoftClassProperty::SetMetaClass(UClass * NewMetaClass)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246123)

<a id="sym-1260829"></a>

## FSoftClassProperty::SetMetaClass

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3618 · function

```
UE_FORCEINLINE_HINT void FSoftClassProperty::SetMetaClass(UClass * NewMetaClass)
```

Выполняет присваивание MetaClass из NewMetaClass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3618–3618

```
3618 Записывает в MetaClass значение NewMetaClass
```

<a id="sym-1260830"></a>

## FInterfaceProperty::FInterfaceProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3642 · prototype

```
UE_API FInterfaceProperty::FInterfaceProperty(FFieldVariant InOwner,const FName & InName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1260831"></a>

## FInterfaceProperty::FInterfaceProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3644 · function

```
FInterfaceProperty::FInterfaceProperty(FFieldVariant InOwner,const FName & InName,EObjectFlags InObjectFlags)
```

AST · строки 3644–3644

```
3644 Инициализирует — : FInterfaceProperty(InOwner, InName)
3644 Пустое тело функции.
```

<a id="sym-1260832"></a>

## FInterfaceProperty::FInterfaceProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3651 · prototype

```
UE_API FInterfaceProperty::FInterfaceProperty(FFieldVariant InOwner,const UECodeGen_Private::FInterfacePropertyParams & Prop)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245780)

Комментарий исходника

```
Constructor used for constructing compiled in properties
@param InOwner Owner of the property
@param PropBase Pointer to the compiled in structure describing the property
```

<a id="sym-1260833"></a>

## FInterfaceProperty::FInterfaceProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3654 · function

```
FInterfaceProperty::FInterfaceProperty(UE::CodeGen::ConstInit::FPropertyParams InBaseParams,UE::CodeGen::ConstInit::TObjectRefParam<UClass> InInterfaceClass)
```

AST · строки 3654–3658

```
3655 Инициализирует — : Super(InBaseParams) , InterfaceClass(InInterfaceClass)
3657 Пустое тело функции.
```

<a id="sym-1260834"></a>

## FInterfaceProperty::FInterfaceProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3662 · prototype

```
UE_API FInterfaceProperty::FInterfaceProperty(UField * InField)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245781)

<a id="sym-1260835"></a>

## FInterfaceProperty::GetCPPMacroType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3666 · prototype

```
UE_API FString FInterfaceProperty::GetCPPMacroType(FString & ExtendedTypeText) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245783)

Комментарий исходника

```
UHT interface
```

<a id="sym-1260836"></a>

## FInterfaceProperty::GetCPPType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3667 · prototype

```
UE_API FString FInterfaceProperty::GetCPPType(FString * ExtendedTypeText,uint32 CPPExportFlags) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245784)

<a id="sym-1260837"></a>

## FInterfaceProperty::PostDuplicate

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3671 · prototype

```
UE_API void FInterfaceProperty::PostDuplicate(const FField & InField)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245782)

Комментарий исходника

```
Field interface
```

<a id="sym-1260838"></a>

## FInterfaceProperty::LinkInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3674 · prototype

```
UE_API void FInterfaceProperty::LinkInternal(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245785)

Комментарий исходника

```
FProperty interface
```

<a id="sym-1260839"></a>

## FInterfaceProperty::Identical

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3675 · prototype

```
UE_API bool FInterfaceProperty::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245786)

<a id="sym-1260840"></a>

## FInterfaceProperty::SerializeItem

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3676 · prototype

```
UE_API void FInterfaceProperty::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > Value,void const * Defaults) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245787)

<a id="sym-1260841"></a>

## FInterfaceProperty::NetSerializeItem

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3677 · prototype

```
UE_API bool FInterfaceProperty::NetSerializeItem(FArchive & Ar,UPackageMap * Map,TNotNull<void * > Data,TArray<uint8> * MetaData=nullptr) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245788)

<a id="sym-1260842"></a>

## FInterfaceProperty::SupportsNetSharedSerialization

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3678 · function

```
bool FInterfaceProperty::SupportsNetSharedSerialization() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3678–3678

```
3678 Возвращает false
```

<a id="sym-1260843"></a>

## FInterfaceProperty::ExportText_Internal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3680 · prototype

```
UE_API void FInterfaceProperty::ExportText_Internal(FString & ValueStr,TNotNull<const void * > PropertyValueOrContainer,EPropertyPointerType PropertyPointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245789)

<a id="sym-1260844"></a>

## FInterfaceProperty::ImportText_Internal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3681 · prototype

```
UE_API const TCHAR * FInterfaceProperty::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * OwnerObject,int32 PortFlags,FOutputDevice * ErrorText) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245790)

<a id="sym-1260845"></a>

## FInterfaceProperty::ContainsObjectReference

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3683 · prototype

```
UE_API bool FInterfaceProperty::ContainsObjectReference(TArray<const FStructProperty * > & EncounteredStructProps,EPropertyObjectReferenceType InReferenceType=EPropertyObjectReferenceType::Strong) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245792)

<a id="sym-1260846"></a>

## FInterfaceProperty::SameType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3684 · prototype

```
UE_API bool FInterfaceProperty::SameType(const FProperty * Other) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245795)

<a id="sym-1260847"></a>

## FInterfaceProperty::AppendSchemaHash

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3686 · prototype

```
UE_API void FInterfaceProperty::AppendSchemaHash(FBlake3 & Builder,bool bSkipEditorOnly) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245796)

<a id="sym-1260848"></a>

## FInterfaceProperty::Serialize

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3691 · prototype

```
UE_API void FInterfaceProperty::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245793)

Комментарий исходника

```
UObject interface
```

<a id="sym-1260849"></a>

## FInterfaceProperty::EmitReferenceInfo

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3692 · prototype

```
UE_API void FInterfaceProperty::EmitReferenceInfo(UE::GC::FSchemaBuilder & Schema,int32 BaseOffset,TArray<const FStructProperty * > & EncounteredStructProps,UE::GC::FPropertyStack & DebugPath)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243647)

<a id="sym-1260850"></a>

## FInterfaceProperty::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3693 · prototype

```
UE_API void FInterfaceProperty::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245797)

<a id="sym-1260851"></a>

## FInterfaceProperty::LinkCompiledInPointerFields

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3695 · prototype

```
UE_API void FInterfaceProperty::LinkCompiledInPointerFields(UE::CoreUObject::Private::FCompiledInObjectLinker & Linker)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242602)

<a id="sym-1260852"></a>

## FInterfaceProperty::SetInterfaceClass

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3709 · prototype

```
UE_API void FInterfaceProperty::SetInterfaceClass(UClass * NewInterfaceClass)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245794)

<a id="sym-1260853"></a>

## FInterfaceProperty::SetInterfaceClass

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3711 · function

```
UE_FORCEINLINE_HINT void FInterfaceProperty::SetInterfaceClass(UClass * NewInterfaceClass)
```

Выполняет присваивание InterfaceClass из NewInterfaceClass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3711–3711

```
3711 Записывает в InterfaceClass значение NewInterfaceClass
```

<a id="sym-1260854"></a>

## FNameProperty::FNameProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3730 · prototype

```
UE_API FNameProperty::FNameProperty(FFieldVariant InOwner,const FName & InName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1260855"></a>

## FNameProperty::FNameProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3732 · function

```
FNameProperty::FNameProperty(FFieldVariant InOwner,const FName & InName,EObjectFlags InObjectFlags)
```

AST · строки 3732–3732

```
3732 Инициализирует — : FNameProperty(InOwner, InName)
3732 Пустое тело функции.
```

<a id="sym-1260856"></a>

## FNameProperty::FNameProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3739 · prototype

```
UE_API FNameProperty::FNameProperty(FFieldVariant InOwner,const UECodeGen_Private::FNamePropertyParams & Prop)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245910)

Комментарий исходника

```
Constructor used for constructing compiled in properties
@param InOwner Owner of the property
@param PropBase Pointer to the compiled in structure describing the property
```

<a id="sym-1260857"></a>

## FNameProperty::FNameProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3742 · function

```
FNameProperty::FNameProperty(UE::CodeGen::ConstInit::FPropertyParams InBaseParams)
```

AST · строки 3742–3745

```
3743 Инициализирует — : Super(InBaseParams)
3744 Пустое тело функции.
```

<a id="sym-1260858"></a>

## FNameProperty::FNameProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3749 · prototype

```
UE_API FNameProperty::FNameProperty(UField * InField)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245911)

<a id="sym-1260859"></a>

## FNameProperty::ExportText_Internal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3754 · prototype

```
UE_API void FNameProperty::ExportText_Internal(FString & ValueStr,TNotNull<const void * > PropertyValueOrContainer,EPropertyPointerType PropertyPointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245912)

<a id="sym-1260860"></a>

## FNameProperty::ImportText_Internal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3755 · prototype

```
UE_API const TCHAR * FNameProperty::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * OwnerObject,int32 PortFlags,FOutputDevice * ErrorText) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245913)

<a id="sym-1260861"></a>

## FNameProperty::ConvertFromType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3757 · prototype

```
UE_API EConvertFromTypeResult FNameProperty::ConvertFromType(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot,uint8 * Data,const UStruct * DefaultsStruct,const uint8 * Defaults)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245914)

<a id="sym-1260862"></a>

## FNameProperty::GetValueTypeHashInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3758 · prototype

```
UE_API uint32 FNameProperty::GetValueTypeHashInternal(const void * Src) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245915)

<a id="sym-1260863"></a>

## FArrayProperty::FArrayProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3796 · prototype

```
UE_API FArrayProperty::FArrayProperty(FFieldVariant InOwner,const FName & InName,EArrayPropertyFlags InArrayPropertyFlags=EArrayPropertyFlags::None)
```

Реализация для этой записи пока не установлена.

<a id="sym-1260864"></a>

## FArrayProperty::FArrayProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3798 · function

```
FArrayProperty::FArrayProperty(FFieldVariant InOwner,const FName & InName,EObjectFlags InObjectFlags,EArrayPropertyFlags InArrayPropertyFlags=EArrayPropertyFlags::None)
```

AST · строки 3798–3798

```
3798 Инициализирует — : FArrayProperty(InOwner, InName, InArrayPropertyFlags)
3798 Пустое тело функции.
```

<a id="sym-1260865"></a>

## FArrayProperty::FArrayProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3805 · prototype

```
UE_API FArrayProperty::FArrayProperty(FFieldVariant InOwner,const UECodeGen_Private::FArrayPropertyParams & Prop)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245489)

Комментарий исходника

```
Constructor used for constructing compiled in properties
@param InOwner Owner of the property
@param PropBase Pointer to the compiled in structure describing the property
```

<a id="sym-1260866"></a>

## FArrayProperty::FArrayProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3808 · function

```
FArrayProperty::FArrayProperty(UE::CodeGen::ConstInit::FPropertyParams InBaseParams,EArrayPropertyFlags InArrayFlags,FProperty * InInnerProperty)
```

AST · строки 3808–3815

```
3811 Инициализирует — : Super(InBaseParams) , ArrayFlags(InArrayFlags) , Inner(InInnerProperty)
3814 Пустое тело функции.
```

<a id="sym-1260867"></a>

## FArrayProperty::~FArrayProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3818 · prototype

```
UE_API FArrayProperty::~FArrayProperty()
```

[Разбор связанной реализации](symbols-1246.md#sym-1245491)

<a id="sym-1260868"></a>

## FArrayProperty::FArrayProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3821 · prototype

```
UE_API FArrayProperty::FArrayProperty(UField * InField)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245490)

<a id="sym-1260869"></a>

## FArrayProperty::Serialize

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3825 · prototype

```
UE_API void FArrayProperty::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245502)

Комментарий исходника

```
UObject interface
```

<a id="sym-1260870"></a>

## FArrayProperty::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3826 · prototype

```
UE_API void FArrayProperty::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245503)

<a id="sym-1260871"></a>

## FArrayProperty::GetPreloadDependencies

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3827 · prototype

```
UE_API void FArrayProperty::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245492)

<a id="sym-1260872"></a>

## FArrayProperty::LinkCompiledInPointerFields

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3829 · prototype

```
UE_API void FArrayProperty::LinkCompiledInPointerFields(UE::CoreUObject::Private::FCompiledInObjectLinker & Linker)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242609)

<a id="sym-1260873"></a>

## FArrayProperty::PostDuplicate

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3834 · prototype

```
UE_API void FArrayProperty::PostDuplicate(const FField & InField)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245493)

Комментарий исходника

```
Field interface
```

<a id="sym-1260874"></a>

## FArrayProperty::AddCppProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3837 · prototype

```
UE_API void FArrayProperty::AddCppProperty(FProperty * Property)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245512)

Комментарий исходника

```
UField interface
```

<a id="sym-1260875"></a>

## FArrayProperty::GetInnerFieldByName

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3838 · prototype

```
UE_API FField * FArrayProperty::GetInnerFieldByName(const FName & InName)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245521)

<a id="sym-1260876"></a>

## FArrayProperty::GetInnerFields

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3839 · prototype

```
UE_API void FArrayProperty::GetInnerFields(TArray<FField * > & OutFields)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245522)

<a id="sym-1260877"></a>

## FArrayProperty::GetCPPMacroType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3844 · prototype

```
UE_API FString FArrayProperty::GetCPPMacroType(FString & ExtendedTypeText) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245506)

Комментарий исходника

```
FProperty interface
```

<a id="sym-1260878"></a>

## FArrayProperty::GetCPPType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3845 · prototype

```
UE_API FString FArrayProperty::GetCPPType(FString * ExtendedTypeText,uint32 CPPExportFlags) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245505)

<a id="sym-1260879"></a>

## FArrayProperty::LinkInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3846 · prototype

```
UE_API void FArrayProperty::LinkInternal(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245494)

<a id="sym-1260880"></a>

## FArrayProperty::Identical

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3847 · prototype

```
UE_API bool FArrayProperty::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245495)

<a id="sym-1260881"></a>

## FArrayProperty::SerializeItem

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3848 · prototype

```
UE_API void FArrayProperty::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > Value,void const * Defaults) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245497)

<a id="sym-1260882"></a>

## FArrayProperty::NetSerializeItem

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3849 · prototype

```
UE_API bool FArrayProperty::NetSerializeItem(FArchive & Ar,UPackageMap * Map,TNotNull<void * > Data,TArray<uint8> * MetaData=NULL) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245501)

<a id="sym-1260883"></a>

## FArrayProperty::ExportText_Internal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3851 · prototype

```
UE_API void FArrayProperty::ExportText_Internal(FString & ValueStr,TNotNull<const void * > PropertyValueOrContainer,EPropertyPointerType PropertyPointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245507)

<a id="sym-1260884"></a>

## FArrayProperty::ImportText_Internal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3852 · prototype

```
UE_API const TCHAR * FArrayProperty::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * OwnerObject,int32 PortFlags,FOutputDevice * ErrorText) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245509)

<a id="sym-1260885"></a>

## FArrayProperty::ContainsClearOnFinishDestroyInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3853 · prototype

```
UE_API bool FArrayProperty::ContainsClearOnFinishDestroyInternal(TArray<const FStructProperty * > & EncounteredStructProps) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245516)

<a id="sym-1260886"></a>

## FArrayProperty::FinishDestroyInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3854 · prototype

```
UE_API void FArrayProperty::FinishDestroyInternal(void * Data) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245517)

<a id="sym-1260887"></a>

## FArrayProperty::InitializeValueInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3856 · function

```
void FArrayProperty::InitializeValueInternal(void * Dest) const
```

AST · строки 3856–3872

```
3858 Если (EnumHasAnyFlags(ArrayFlags, EArrayPropertyFlags::UsesMemoryImageAllocator))
3860   Цикл — for (int32 i = 0; i < this->ArrayDim; ++i)
3862     Операция — new ((uint8*)Dest + i * static_cast<size_t>(this->GetElementSize())) FFreezableScriptArray
3865 Иначе
3867   Цикл — for (int32 i = 0; i < this->ArrayDim; ++i)
3869     Операция — new ((uint8*)Dest + i * static_cast<size_t>(this->GetElementSize())) FScriptArray
```

<a id="sym-1260888"></a>

## FArrayProperty::CopyValuesInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3873 · prototype

```
UE_API void FArrayProperty::CopyValuesInternal(void * Dest,void const * Src,int32 Count) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245513)

<a id="sym-1260889"></a>

## FArrayProperty::ClearValueInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3874 · prototype

```
UE_API void FArrayProperty::ClearValueInternal(void * Data) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245514)

<a id="sym-1260890"></a>

## FArrayProperty::DestroyValueInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3875 · prototype

```
UE_API void FArrayProperty::DestroyValueInternal(void * Dest) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245515)

<a id="sym-1260891"></a>

## FArrayProperty::InstanceSubobjects

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3876 · prototype

```
UE_API void FArrayProperty::InstanceSubobjects(void * Data,void const * DefaultData,TNotNull<UObject * > Owner,struct FObjectInstancingGraph * InstanceGraph)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245518)

<a id="sym-1260892"></a>

## FArrayProperty::ContainsObjectReference

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3877 · prototype

```
UE_API bool FArrayProperty::ContainsObjectReference(TArray<const FStructProperty * > & EncounteredStructProps,EPropertyObjectReferenceType InReferenceType=EPropertyObjectReferenceType::Strong) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243628)

<a id="sym-1260893"></a>

## FArrayProperty::EmitReferenceInfo

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3878 · prototype

```
UE_API void FArrayProperty::EmitReferenceInfo(UE::GC::FSchemaBuilder & Schema,int32 BaseOffset,TArray<const FStructProperty * > & EncounteredStructProps,UE::GC::FPropertyStack & DebugPath)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243642)

<a id="sym-1260894"></a>

## FArrayProperty::SameType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3879 · prototype

```
UE_API bool FArrayProperty::SameType(const FProperty * Other) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245519)

<a id="sym-1260895"></a>

## FArrayProperty::ConvertFromType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3880 · prototype

```
UE_API EConvertFromTypeResult FArrayProperty::ConvertFromType(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot,uint8 * Data,const UStruct * DefaultsStruct,const uint8 * Defaults)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245520)

<a id="sym-1260896"></a>

## FArrayProperty::GetMinAlignment

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3882 · function

```
int32 FArrayProperty::GetMinAlignment() const
```

Возвращает результат alignof с аргументами FScriptArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3882–3886

```
3885 Возвращает alignof(FScriptArray)
```

<a id="sym-1260897"></a>

## FArrayProperty::GetValueAddressAtIndex_Direct

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3888 · prototype

```
UE_API void * FArrayProperty::GetValueAddressAtIndex_Direct(const FProperty * Inner,void * InValueAddress,int32 Index) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245523)

<a id="sym-1260898"></a>

## FArrayProperty::UseBinaryOrNativeSerialization

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3889 · prototype

```
UE_API bool FArrayProperty::UseBinaryOrNativeSerialization(const FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245524)

<a id="sym-1260899"></a>

## FArrayProperty::LoadTypeName

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3890 · prototype

```
UE_API bool FArrayProperty::LoadTypeName(UE::FPropertyTypeName Type,const FPropertyTag * Tag=nullptr)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245525)

<a id="sym-1260900"></a>

## FArrayProperty::SaveTypeName

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3891 · prototype

```
UE_API void FArrayProperty::SaveTypeName(UE::FPropertyTypeNameBuilder & Type) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245526)

<a id="sym-1260901"></a>

## FArrayProperty::CanSerializeFromTypeName

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3892 · prototype

```
UE_API bool FArrayProperty::CanSerializeFromTypeName(UE::FPropertyTypeName Type) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245527)

<a id="sym-1260902"></a>

## FArrayProperty::Visit

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3893 · prototype

```
UE_API EPropertyVisitorControlFlow FArrayProperty::Visit(FPropertyVisitorContext & Context,const TFunctionRef<EPropertyVisitorControlFlow (const FPropertyVisitorContext &)> InFunc) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245528)

<a id="sym-1260903"></a>

## FArrayProperty::ResolveVisitedPathInfo

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3894 · prototype

```
UE_API void * FArrayProperty::ResolveVisitedPathInfo(void * Data,const FPropertyVisitorInfo & Info) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245529)

<a id="sym-1260904"></a>

## FArrayProperty::GetCPPTypeCustom

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3897 · prototype

```
UE_API FString FArrayProperty::GetCPPTypeCustom(FString * ExtendedTypeText,uint32 CPPExportFlags,const FString & InnerTypeText,const FString & InInnerExtendedTypeText) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245504)

<a id="sym-1260905"></a>

## FArrayProperty::ExportTextInnerItem

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3900 · prototype

```
UE_API void FArrayProperty::ExportTextInnerItem(FString & ValueStr,const FProperty * Inner,const void * PropertyValue,int32 NumElements,const void * DefaultValue,int32 DefaultSize,UObject * Parent=nullptr,int32 PortFlags=0,UObject * ExportRootScope=nullptr)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245508)

Комментарий исходника

```
Called by ExportText_Internal, but can also be used by a non-ArrayProperty whose ArrayDim is > 1.
```

<a id="sym-1260906"></a>

## FArrayProperty::ImportTextInnerItem

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3903 · prototype

```
UE_API const TCHAR * FArrayProperty::ImportTextInnerItem(const TCHAR * Buffer,const FProperty * Inner,void * Data,int32 PortFlags,UObject * OwnerObject,FScriptArrayHelper * ArrayHelper=nullptr,FOutputDevice * ErrorText=(FOutputDevice *)GWarn)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245510)

Комментарий исходника

```
Called by ImportTextItem, but can also be used by a non-ArrayProperty whose ArrayDim is > 1. ArrayHelper should be supplied by ArrayProperties and nullptr for fixed-size arrays.
```

<a id="sym-1260907"></a>

## FArrayProperty::AppendSchemaHash

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3905 · prototype

```
UE_API void FArrayProperty::AppendSchemaHash(FBlake3 & Builder,bool bSkipEditorOnly) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245511)

<a id="sym-1260908"></a>

## FArrayProperty::HasIntrusiveUnsetOptionalState

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3908 · prototype

```
UE_API bool FArrayProperty::HasIntrusiveUnsetOptionalState() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245530)

<a id="sym-1260909"></a>

## FArrayProperty::InitializeIntrusiveUnsetOptionalValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3909 · prototype

```
UE_API void FArrayProperty::InitializeIntrusiveUnsetOptionalValue(void * Data) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245531)

<a id="sym-1260910"></a>

## FArrayProperty::IsIntrusiveOptionalValueSet

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3910 · prototype

```
UE_API bool FArrayProperty::IsIntrusiveOptionalValueSet(const void * Data) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245532)

<a id="sym-1260911"></a>

## FArrayProperty::ClearIntrusiveOptionalValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3911 · prototype

```
UE_API void FArrayProperty::ClearIntrusiveOptionalValue(void * Data) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245533)

<a id="sym-1260912"></a>

## FArrayProperty::EmitIntrusiveOptionalReferenceInfo

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3912 · prototype

```
UE_API void FArrayProperty::EmitIntrusiveOptionalReferenceInfo(UE::GC::FSchemaBuilder & Schema,int32 BaseOffset,TArray<const FStructProperty * > & EncounteredStructProps,UE::GC::FPropertyStack & DebugPath)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243639)

<a id="sym-1260913"></a>

## FMapProperty::WithScriptMap

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3931 · function

```
auto FMapProperty::WithScriptMap(void * InMap,CallableType && Callable) const
```

AST · строки 3931–3941

```
3933 Если (!!(MapFlags & EMapPropertyFlags::UsesMemoryImageAllocator))
3935   Возвращает Callable((FFreezableScriptMap*)InMap)
3937 Иначе
3939   Возвращает Callable((FScriptMap*)InMap)
```

<a id="sym-1260914"></a>

## FMapProperty::FMapProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3947 · prototype

```
UE_API FMapProperty::FMapProperty(FFieldVariant InOwner,const FName & InName,EMapPropertyFlags InMapFlags=EMapPropertyFlags::None)
```

Реализация для этой записи пока не установлена.

<a id="sym-1260915"></a>

## FMapProperty::FMapProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3949 · function

```
FMapProperty::FMapProperty(FFieldVariant InOwner,const FName & InName,EObjectFlags InObjectFlags,EMapPropertyFlags InMapFlags=EMapPropertyFlags::None)
```

AST · строки 3949–3949

```
3949 Инициализирует — : FMapProperty(InOwner, InName, InMapFlags)
3949 Пустое тело функции.
```

<a id="sym-1260916"></a>

## FMapProperty::FMapProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3956 · prototype

```
UE_API FMapProperty::FMapProperty(FFieldVariant InOwner,const UECodeGen_Private::FMapPropertyParams & Prop)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245826)

Комментарий исходника

```
Constructor used for constructing compiled in properties
@param InOwner Owner of the property
@param PropBase Pointer to the compiled in structure describing the property
```

<a id="sym-1260917"></a>

## FMapProperty::FMapProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3959 · function

```
FMapProperty::FMapProperty(UE::CodeGen::ConstInit::FPropertyParams InBaseParams,FProperty * InKeyProperty,FProperty * InValueProperty,EMapPropertyFlags InMapFlags,int32 InKeySize,int16 InKeyAlignment,int32 InValueSize,int16 InValueAlignment)
```

AST · строки 3959–3976

```
3969 Инициализирует — : Super(InBaseParams) , KeyProp(InKeyProperty) , ValueProp(InValueProperty) , MapLayout() , MapFlags(InMapFlags)
3975 Записывает в MapLayout значение FScriptMap::GetScriptLayout(InKeySize, InKeyAlignment, InValueSize, InValueAlignment)
```

<a id="sym-1260918"></a>

## FMapProperty::FMapProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3980 · prototype

```
UE_API FMapProperty::FMapProperty(UField * InField)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245827)

<a id="sym-1260919"></a>

## FMapProperty::~FMapProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3983 · prototype

```
UE_API FMapProperty::~FMapProperty()
```

[Разбор связанной реализации](symbols-1246.md#sym-1245828)

<a id="sym-1260920"></a>

## FMapProperty::Serialize

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3986 · prototype

```
UE_API void FMapProperty::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245836)

Комментарий исходника

```
UObject interface
```

<a id="sym-1260921"></a>

## FMapProperty::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3987 · prototype

```
UE_API void FMapProperty::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245837)

<a id="sym-1260922"></a>

## FMapProperty::GetPreloadDependencies

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3988 · prototype

```
UE_API void FMapProperty::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245832)

<a id="sym-1260923"></a>

## FMapProperty::LinkCompiledInPointerFields

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3990 · prototype

```
UE_API void FMapProperty::LinkCompiledInPointerFields(UE::CoreUObject::Private::FCompiledInObjectLinker & Linker)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242607)

<a id="sym-1260924"></a>

## FMapProperty::PostDuplicate

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3995 · prototype

```
UE_API void FMapProperty::PostDuplicate(const FField & InField)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245829)

Комментарий исходника

```
Field Interface
```

<a id="sym-1260925"></a>

## FMapProperty::GetInnerFieldByName

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3996 · prototype

```
UE_API FField * FMapProperty::GetInnerFieldByName(const FName & InName)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245858)

<a id="sym-1260926"></a>

## FMapProperty::GetInnerFields

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 3997 · prototype

```
UE_API void FMapProperty::GetInnerFields(TArray<FField * > & OutFields)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245859)

<a id="sym-1260927"></a>

## FMapProperty::AddCppProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4000 · prototype

```
UE_API void FMapProperty::AddCppProperty(FProperty * Property)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245843)

Комментарий исходника

```
UField interface
```

<a id="sym-1260928"></a>

## FMapProperty::GetCPPMacroType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4004 · prototype

```
UE_API FString FMapProperty::GetCPPMacroType(FString & ExtendedTypeText) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245840)

Комментарий исходника

```
FProperty interface
```

<a id="sym-1260929"></a>

## FMapProperty::GetCPPType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4005 · prototype

```
UE_API FString FMapProperty::GetCPPType(FString * ExtendedTypeText,uint32 CPPExportFlags) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245839)

<a id="sym-1260930"></a>

## FMapProperty::LinkInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4006 · prototype

```
UE_API void FMapProperty::LinkInternal(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245830)

<a id="sym-1260931"></a>

## FMapProperty::Identical

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4007 · prototype

```
UE_API bool FMapProperty::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245831)

<a id="sym-1260932"></a>

## FMapProperty::SerializeItem

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4008 · prototype

```
UE_API void FMapProperty::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > Value,void const * Defaults) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1260933"></a>

## FMapProperty::NetSerializeItem

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4009 · prototype

```
UE_API bool FMapProperty::NetSerializeItem(FArchive & Ar,UPackageMap * Map,TNotNull<void * > Data,TArray<uint8> * MetaData=NULL) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245835)

<a id="sym-1260934"></a>

## FMapProperty::ExportText_Internal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4011 · prototype

```
UE_API void FMapProperty::ExportText_Internal(FString & ValueStr,TNotNull<const void * > PropertyValueOrContainer,EPropertyPointerType PropertyPointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245841)

<a id="sym-1260935"></a>

## FMapProperty::ImportText_Internal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4012 · prototype

```
UE_API const TCHAR * FMapProperty::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * OwnerObject,int32 PortFlags,FOutputDevice * ErrorText) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245842)

<a id="sym-1260936"></a>

## FMapProperty::ContainsClearOnFinishDestroyInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4013 · prototype

```
UE_API bool FMapProperty::ContainsClearOnFinishDestroyInternal(TArray<const FStructProperty * > & EncounteredStructProps) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245847)

<a id="sym-1260937"></a>

## FMapProperty::FinishDestroyInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4014 · prototype

```
UE_API void FMapProperty::FinishDestroyInternal(void * Data) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245848)

<a id="sym-1260938"></a>

## FMapProperty::InitializeValueInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4016 · function

```
void FMapProperty::InitializeValueInternal(void * Dest) const
```

AST · строки 4016–4034

```
4018 Если (EnumHasAnyFlags(MapFlags, EMapPropertyFlags::UsesMemoryImageAllocator))
4020   Вызывает checkf(false, TEXT("FFreezableScriptMap is not supported at the moment"))
4022   Цикл — for (int32 i = 0; i < this->ArrayDim; ++i)
4024     Операция — new ((uint8*)Dest + i * static_cast<size_t>(this->GetElementSize())) FFreezableScriptMap
4027 Иначе
4029   Цикл — for (int32 i = 0; i < this->ArrayDim; ++i)
4031     Операция — new ((uint8*)Dest + i * static_cast<size_t>(this->GetElementSize())) FScriptMap
```

<a id="sym-1260939"></a>

## FMapProperty::CopyValuesInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4035 · prototype

```
UE_API void FMapProperty::CopyValuesInternal(void * Dest,void const * Src,int32 Count) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245844)

<a id="sym-1260940"></a>

## FMapProperty::ClearValueInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4036 · prototype

```
UE_API void FMapProperty::ClearValueInternal(void * Data) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245845)

<a id="sym-1260941"></a>

## FMapProperty::DestroyValueInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4037 · prototype

```
UE_API void FMapProperty::DestroyValueInternal(void * Dest) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245846)

<a id="sym-1260942"></a>

## FMapProperty::InstanceSubobjects

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4038 · prototype

```
UE_API void FMapProperty::InstanceSubobjects(void * Data,void const * DefaultData,TNotNull<UObject * > Owner,struct FObjectInstancingGraph * InstanceGraph)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245849)

<a id="sym-1260943"></a>

## FMapProperty::ContainsObjectReference

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4039 · prototype

```
UE_API bool FMapProperty::ContainsObjectReference(TArray<const FStructProperty * > & EncounteredStructProps,EPropertyObjectReferenceType InReferenceType=EPropertyObjectReferenceType::Strong) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243629)

<a id="sym-1260944"></a>

## FMapProperty::EmitReferenceInfo

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4040 · prototype

```
UE_API void FMapProperty::EmitReferenceInfo(UE::GC::FSchemaBuilder & Schema,int32 BaseOffset,TArray<const FStructProperty * > & EncounteredStructProps,UE::GC::FPropertyStack & DebugPath)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243643)

<a id="sym-1260945"></a>

## FMapProperty::SameType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4041 · prototype

```
UE_API bool FMapProperty::SameType(const FProperty * Other) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245850)

<a id="sym-1260946"></a>

## FMapProperty::ConvertFromType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4042 · prototype

```
UE_API EConvertFromTypeResult FMapProperty::ConvertFromType(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot,uint8 * Data,const UStruct * DefaultsStruct,const uint8 * Defaults)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245851)

<a id="sym-1260947"></a>

## FMapProperty::GetValueAddressAtIndex_Direct

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4043 · prototype

```
UE_API void * FMapProperty::GetValueAddressAtIndex_Direct(const FProperty * Inner,void * InValueAddress,int32 LogicalIndex) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245860)

<a id="sym-1260948"></a>

## FMapProperty::UseBinaryOrNativeSerialization

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4044 · prototype

```
UE_API bool FMapProperty::UseBinaryOrNativeSerialization(const FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245861)

<a id="sym-1260949"></a>

## FMapProperty::LoadTypeName

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4045 · prototype

```
UE_API bool FMapProperty::LoadTypeName(UE::FPropertyTypeName Type,const FPropertyTag * Tag=nullptr)
```

[Разбор связанной реализации](symbols-1246.md#sym-1245862)

<a id="sym-1260950"></a>

## FMapProperty::SaveTypeName

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4046 · prototype

```
UE_API void FMapProperty::SaveTypeName(UE::FPropertyTypeNameBuilder & Type) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245863)

<a id="sym-1260951"></a>

## FMapProperty::CanSerializeFromTypeName

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4047 · prototype

```
UE_API bool FMapProperty::CanSerializeFromTypeName(UE::FPropertyTypeName Type) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245864)

<a id="sym-1260952"></a>

## FMapProperty::Visit

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4048 · prototype

```
UE_API EPropertyVisitorControlFlow FMapProperty::Visit(FPropertyVisitorContext & Context,const TFunctionRef<EPropertyVisitorControlFlow (const FPropertyVisitorContext &)> InFunc) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245865)

<a id="sym-1260953"></a>

## FMapProperty::ResolveVisitedPathInfo

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4049 · prototype

```
UE_API void * FMapProperty::ResolveVisitedPathInfo(void * Data,const FPropertyVisitorInfo & Info) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245866)

<a id="sym-1260954"></a>

## FMapProperty::GetCPPTypeCustom

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4052 · prototype

```
UE_API FString FMapProperty::GetCPPTypeCustom(FString * ExtendedTypeText,uint32 CPPExportFlags,const FString & KeyTypeText,const FString & InKeyExtendedTypeText,const FString & ValueTypeText,const FString & InValueExtendedTypeText) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245838)

<a id="sym-1260955"></a>

## FMapProperty::GetNum

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4058 · function

```
int32 FMapProperty::GetNum(void * InMap) const
```

AST · строки 4058–4061

```
4060 Возвращает WithScriptMap(InMap, [](auto* Map) { return Map->Num(); })
```

<a id="sym-1260956"></a>

## FMapProperty::GetNum::__anona0f82b240702

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4060 · function

```
FMapProperty::GetNum::__anona0f82b240702(auto* Map)
```

Лямбда AST · строки 4060–4060

```
4060 Захват лямбды — []
4060 Возвращает Map->Num()
```

<a id="sym-1260957"></a>

## FMapProperty::GetPairStride

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4067 · function

```
int32 FMapProperty::GetPairStride() const
```

AST · строки 4067–4070

```
4069 Возвращает MapLayout.SetLayout.Size
```

<a id="sym-1260958"></a>

## FMapProperty::IsValidIndex

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4076 · function

```
bool FMapProperty::IsValidIndex(void * InMap,int32 InternalIndex) const
```

AST · строки 4076–4079

```
4078 Возвращает WithScriptMap(InMap, [InternalIndex](auto* Map) { return Map->IsValidIndex(InternalIndex); })
```

<a id="sym-1260959"></a>

## FMapProperty::IsValidIndex::__anona0f82b240802

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4078 · function

```
FMapProperty::IsValidIndex::__anona0f82b240802(auto* Map)
```

Лямбда AST · строки 4078–4078

```
4078 Захват лямбды — [InternalIndex]
4078 Возвращает Map->IsValidIndex(InternalIndex)
```

<a id="sym-1260960"></a>

## FMapProperty::GetPairPtr

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4085 · function

```
uint8 * FMapProperty::GetPairPtr(void * InMap,int32 InternalIndex) const
```

AST · строки 4085–4088

```
4087 Возвращает WithScriptMap(InMap, [this, InternalIndex](auto* Map) { return (uint8*)Map->GetData(InternalIndex, MapLayout); })
```

<a id="sym-1260961"></a>

## FMapProperty::GetPairPtr::__anona0f82b240902

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4087 · function

```
FMapProperty::GetPairPtr::__anona0f82b240902(auto* Map)
```

Лямбда AST · строки 4087–4087

```
4087 Захват лямбды — [this, InternalIndex]
4087 Возвращает (uint8*)Map->GetData(InternalIndex, MapLayout)
```

<a id="sym-1260962"></a>

## FMapProperty::GetKeyProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4090 · function

```
const FProperty * FMapProperty::GetKeyProperty() const
```

AST · строки 4090–4093

```
4092 Возвращает KeyProp
```

<a id="sym-1260963"></a>

## FMapProperty::GetValueProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4095 · function

```
const FProperty * FMapProperty::GetValueProperty() const
```

AST · строки 4095–4098

```
4097 Возвращает ValueProp
```

<a id="sym-1260964"></a>

## FMapProperty::AppendSchemaHash

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4100 · prototype

```
UE_API void FMapProperty::AppendSchemaHash(FBlake3 & Builder,bool bSkipEditorOnly) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245854)

<a id="sym-1260965"></a>

## FMapProperty::HasIntrusiveUnsetOptionalState

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4103 · prototype

```
UE_API bool FMapProperty::HasIntrusiveUnsetOptionalState() const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245867)

<a id="sym-1260966"></a>

## FMapProperty::InitializeIntrusiveUnsetOptionalValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4104 · prototype

```
UE_API void FMapProperty::InitializeIntrusiveUnsetOptionalValue(void * Data) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245868)

<a id="sym-1260967"></a>

## FMapProperty::IsIntrusiveOptionalValueSet

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4105 · prototype

```
UE_API bool FMapProperty::IsIntrusiveOptionalValueSet(const void * Data) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245869)

<a id="sym-1260968"></a>

## FMapProperty::ClearIntrusiveOptionalValue

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4106 · prototype

```
UE_API void FMapProperty::ClearIntrusiveOptionalValue(void * Data) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245870)

<a id="sym-1260969"></a>

## FMapProperty::EmitIntrusiveOptionalReferenceInfo

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4107 · prototype

```
UE_API void FMapProperty::EmitIntrusiveOptionalReferenceInfo(UE::GC::FSchemaBuilder & Schema,int32 BaseOffset,TArray<const FStructProperty * > & EncounteredStructProps,UE::GC::FPropertyStack & DebugPath)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243640)

<a id="sym-1260970"></a>

## FSetProperty::FSetProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4122 · prototype

```
UE_API FSetProperty::FSetProperty(FFieldVariant InOwner,const FName & InName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1260971"></a>

## FSetProperty::FSetProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4124 · function

```
FSetProperty::FSetProperty(FFieldVariant InOwner,const FName & InName,EObjectFlags InObjectFlags)
```

AST · строки 4124–4124

```
4124 Инициализирует — : FSetProperty(InOwner, InName)
4124 Пустое тело функции.
```

<a id="sym-1260972"></a>

## FSetProperty::FSetProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4131 · prototype

```
UE_API FSetProperty::FSetProperty(FFieldVariant InOwner,const UECodeGen_Private::FSetPropertyParams & Prop)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246075)

Комментарий исходника

```
Constructor used for constructing compiled in properties
@param InOwner Owner of the property
@param PropBase Pointer to the compiled in structure describing the property
```

<a id="sym-1260973"></a>

## FSetProperty::FSetProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4134 · function

```
FSetProperty::FSetProperty(UE::CodeGen::ConstInit::FPropertyParams InBaseParams,FProperty * InElementProperty,int32 InElementPropertySize,int32 InElementPropertyAlignment)
```

AST · строки 4134–4144

```
4140 Инициализирует — : Super(InBaseParams) , ElementProp(InElementProperty) , SetLayout(FScriptSet::GetScriptLayout(InElementPropertySize, InElementPropertyAlignment))
4143 Пустое тело функции.
```

<a id="sym-1260974"></a>

## FSetProperty::FSetProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4149 · prototype

```
UE_API FSetProperty::FSetProperty(UField * InField)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246076)

<a id="sym-1260975"></a>

## FSetProperty::~FSetProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4152 · prototype

```
UE_API FSetProperty::~FSetProperty()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246077)

<a id="sym-1260976"></a>

## FSetProperty::Serialize

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4155 · prototype

```
UE_API void FSetProperty::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246084)

Комментарий исходника

```
UObject interface
```

<a id="sym-1260977"></a>

## FSetProperty::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4156 · prototype

```
UE_API void FSetProperty::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246085)

<a id="sym-1260978"></a>

## FSetProperty::GetPreloadDependencies

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4157 · prototype

```
UE_API void FSetProperty::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246081)

<a id="sym-1260979"></a>

## FSetProperty::LinkCompiledInPointerFields

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4159 · prototype

```
UE_API void FSetProperty::LinkCompiledInPointerFields(UE::CoreUObject::Private::FCompiledInObjectLinker & Linker)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242608)

<a id="sym-1260980"></a>

## FSetProperty::PostDuplicate

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4164 · prototype

```
UE_API void FSetProperty::PostDuplicate(const FField & InField)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246078)

Комментарий исходника

```
Field interface
```

<a id="sym-1260981"></a>

## FSetProperty::GetInnerFieldByName

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4165 · prototype

```
UE_API FField * FSetProperty::GetInnerFieldByName(const FName & InName)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246103)

<a id="sym-1260982"></a>

## FSetProperty::GetInnerFields

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4166 · prototype

```
UE_API void FSetProperty::GetInnerFields(TArray<FField * > & OutFields)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246104)

<a id="sym-1260983"></a>

## FSetProperty::AddCppProperty

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4169 · prototype

```
UE_API void FSetProperty::AddCppProperty(FProperty * Property)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246091)

Комментарий исходника

```
UField interface
```

<a id="sym-1260984"></a>

## FSetProperty::GetCPPMacroType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4173 · prototype

```
UE_API FString FSetProperty::GetCPPMacroType(FString & ExtendedTypeText) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246086)

Комментарий исходника

```
FProperty interface
```

<a id="sym-1260985"></a>

## FSetProperty::GetCPPType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4174 · prototype

```
UE_API FString FSetProperty::GetCPPType(FString * ExtendedTypeText,uint32 CPPExportFlags) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246088)

<a id="sym-1260986"></a>

## FSetProperty::LinkInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4175 · prototype

```
UE_API void FSetProperty::LinkInternal(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246079)

<a id="sym-1260987"></a>

## FSetProperty::Identical

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4176 · prototype

```
UE_API bool FSetProperty::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246080)

<a id="sym-1260988"></a>

## FSetProperty::SerializeItem

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4177 · prototype

```
UE_API void FSetProperty::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > Value,void const * Defaults) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1260989"></a>

## FSetProperty::NetSerializeItem

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4178 · prototype

```
UE_API bool FSetProperty::NetSerializeItem(FArchive & Ar,UPackageMap * Map,TNotNull<void * > Data,TArray<uint8> * MetaData=NULL) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246083)

<a id="sym-1260990"></a>

## FSetProperty::ExportText_Internal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4180 · prototype

```
UE_API void FSetProperty::ExportText_Internal(FString & ValueStr,TNotNull<const void * > PropertyValueOrContainer,EPropertyPointerType PropertyPointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246089)

<a id="sym-1260991"></a>

## FSetProperty::ImportText_Internal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4181 · prototype

```
UE_API const TCHAR * FSetProperty::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * OwnerObject,int32 PortFlags,FOutputDevice * ErrorText) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246090)

<a id="sym-1260992"></a>

## FSetProperty::ContainsClearOnFinishDestroyInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4182 · prototype

```
UE_API bool FSetProperty::ContainsClearOnFinishDestroyInternal(TArray<const FStructProperty * > & EncounteredStructProps) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246095)

<a id="sym-1260993"></a>

## FSetProperty::FinishDestroyInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4183 · prototype

```
UE_API void FSetProperty::FinishDestroyInternal(void * Data) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246096)

<a id="sym-1260994"></a>

## FSetProperty::CopyValuesInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4185 · prototype

```
UE_API void FSetProperty::CopyValuesInternal(void * Dest,void const * Src,int32 Count) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246092)

<a id="sym-1260995"></a>

## FSetProperty::ClearValueInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4186 · prototype

```
UE_API void FSetProperty::ClearValueInternal(void * Data) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246093)

<a id="sym-1260996"></a>

## FSetProperty::DestroyValueInternal

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4187 · prototype

```
UE_API void FSetProperty::DestroyValueInternal(void * Dest) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246094)

<a id="sym-1260997"></a>

## FSetProperty::InstanceSubobjects

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4188 · prototype

```
UE_API void FSetProperty::InstanceSubobjects(void * Data,void const * DefaultData,TNotNull<UObject * > Owner,struct FObjectInstancingGraph * InstanceGraph)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246097)

<a id="sym-1260998"></a>

## FSetProperty::ContainsObjectReference

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4189 · prototype

```
UE_API bool FSetProperty::ContainsObjectReference(TArray<const FStructProperty * > & EncounteredStructProps,EPropertyObjectReferenceType InReferenceType=EPropertyObjectReferenceType::Strong) const
```

[Разбор связанной реализации](symbols-1244.md#sym-1243630)

<a id="sym-1260999"></a>

## FSetProperty::EmitReferenceInfo

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4190 · prototype

```
UE_API void FSetProperty::EmitReferenceInfo(UE::GC::FSchemaBuilder & Schema,int32 BaseOffset,TArray<const FStructProperty * > & EncounteredStructProps,UE::GC::FPropertyStack & DebugPath)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243644)

<a id="sym-1261000"></a>

## FSetProperty::SameType

Source/Runtime/CoreUObject/Public/UObject/UnrealType.h, строка 4191 · prototype

```
UE_API bool FSetProperty::SameType(const FProperty * Other) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246098)

