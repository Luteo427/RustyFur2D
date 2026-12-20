# Записи 1254001–1255000

[По модулям](README.md) · [Предыдущий том](symbols-1254.md) · [Следующий том](symbols-1256.md)

<a id="sym-1254001"></a>

## UStruct::GetMinAlignment

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 790 · function

```
UE_FORCEINLINE_HINT int32 UStruct::GetMinAlignment() const
```

AST · строки 790–793

```
792 Возвращает MinAlignment
```

<a id="sym-1254002"></a>

## UStruct::GetStructureSize

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 796 · function

```
UE_FORCEINLINE_HINT int32 UStruct::GetStructureSize() const
```

Возвращает результат Align с аргументами PropertiesSize,MinAlignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 796–799

```
798 Возвращает Align(PropertiesSize,MinAlignment)
```

<a id="sym-1254003"></a>

## UStruct::SetPropertiesSize

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 802 · function

```
void UStruct::SetPropertiesSize(int32 NewSize)
```

Выполняет присваивание PropertiesSize из NewSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 802–805

```
804 Записывает в PropertiesSize значение NewSize
```

<a id="sym-1254004"></a>

## UStruct::IsChildOf

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 809 · function

```
bool UStruct::IsChildOf() const
```

AST · строки 809–824

```
811 Если (TModels_V<CStaticClassProvider, T>)
813   Возвращает IsChildOf(T::StaticClass())
815 Иначе
815   Если (TModels_V<CStaticStructProvider, T>)
817     Возвращает IsChildOf(T::StaticStruct())
819   Иначе
821     Операция — static_assert(sizeof(T) == 0, "Unsupported type - requires StaticClass or StaticStruct.");
822     Возвращает false
```

<a id="sym-1254005"></a>

## UStruct::IsChildOf

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 828 · prototype

```
bool UStruct::IsChildOf(const UStruct * SomeBase) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242234)

<a id="sym-1254006"></a>

## UStruct::IsChildOf

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 830 · function

```
bool UStruct::IsChildOf(const UStruct * SomeBase) const
```

AST · строки 830–833

```
832 Возвращает (SomeBase ? IsChildOfUsingStructArray(*SomeBase) : false)
```

<a id="sym-1254007"></a>

## UStruct::GetSuperStructIterator

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 837 · function

```
FSuperStructIterator UStruct::GetSuperStructIterator()
```

Возвращает результат FSuperStructIterator с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 837–840

```
839 Возвращает FSuperStructIterator(this)
```

<a id="sym-1254008"></a>

## UStruct::GetSuperStructIterator

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 842 · function

```
FConstSuperStructIterator UStruct::GetSuperStructIterator() const
```

Возвращает результат FConstSuperStructIterator с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 842–845

```
844 Возвращает FConstSuperStructIterator(this)
```

<a id="sym-1254009"></a>

## UStruct::GetSuperStruct

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 848 · function

```
UStruct * UStruct::GetSuperStruct() const
```

AST · строки 848–851

```
850 Возвращает SuperStruct
```

<a id="sym-1254010"></a>

## UStruct::SetSuperStruct

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 857 · prototype

```
void UStruct::SetSuperStruct(UStruct * NewSuperStruct)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242218)

Комментарий исходника

```
Sets the super struct pointer and updates hash information as necessary.
Note that this is not sufficient to actually reparent a struct, it simply sets a pointer.
```

<a id="sym-1254011"></a>

## UStruct::GetAuthoredNameForField

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 860 · prototype

```
FString UStruct::GetAuthoredNameForField(const UField * Field) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242219)

Комментарий исходника

```
Returns a human readable string for a given field, overridden for user defined structs
```

<a id="sym-1254012"></a>

## UStruct::GetAuthoredNameForField

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 863 · prototype

```
FString UStruct::GetAuthoredNameForField(const FField * Field) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242220)

Комментарий исходника

```
Returns a human readable string for a given field, overridden for user defined structs
```

<a id="sym-1254013"></a>

## UStruct::IsStructTrashed

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 866 · function

```
bool UStruct::IsStructTrashed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 866–869

```
868 Возвращает false
```

<a id="sym-1254014"></a>

## UStruct::DestroyChildPropertiesAndResetPropertyLinks

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 872 · prototype

```
void UStruct::DestroyChildPropertiesAndResetPropertyLinks()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242210)

Комментарий исходника

```
Destroys all properties owned by this struct
```

<a id="sym-1254015"></a>

## UStruct::GetBoolMetaDataHierarchical

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 876 · prototype

```
bool UStruct::GetBoolMetaDataHierarchical(const FName & Key) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242221)

Комментарий исходника

```
Try and find boolean metadata with the given key. If not found on this class, work up hierarchy looking for it.
```

<a id="sym-1254016"></a>

## UStruct::GetStringMetaDataHierarchical

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 879 · prototype

```
bool UStruct::GetStringMetaDataHierarchical(const FName & Key,FString * OutValue=nullptr) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242222)

Комментарий исходника

```
Try and find string metadata with the given key. If not found on this class, work up hierarchy looking for it.
```

<a id="sym-1254017"></a>

## UStruct::HasMetaDataHierarchical

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 887 · prototype

```
const UStruct * UStruct::HasMetaDataHierarchical(const FName & Key) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242223)

Комментарий исходника

```
Determines if the struct or any of its super structs has any metadata associated with the provided key

@param Key The key to lookup in the metadata
@return pointer to the UStruct that has associated metadata, nullptr if Key is not associated with any UStruct in the hierarchy
```

<a id="sym-1254018"></a>

## UStruct::ActivateTrackingPropertyValueFlag

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 896 · prototype

```
UE_INTERNAL bool UStruct::ActivateTrackingPropertyValueFlag(EPropertyValueFlags Flags,void * Data) const
```

Комментарий исходника

```
Try to activate tracking of this type of flag for the instance.

@return Whether the instance is tracking this type of flag.
```

<a id="sym-1254019"></a>

## UStruct::IsTrackingPropertyValueFlag

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 899 · prototype

```
UE_INTERNAL bool UStruct::IsTrackingPropertyValueFlag(EPropertyValueFlags Flags,const void * Data) const
```

Комментарий исходника

```
Query whether the instance is tracking this type of flag.
```

<a id="sym-1254020"></a>

## UStruct::HasPropertyValueFlag

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 902 · prototype

```
UE_INTERNAL bool UStruct::HasPropertyValueFlag(EPropertyValueFlags Flags,const void * Data,const FProperty * Property,int32 ArrayIndex=0) const
```

Комментарий исходника

```
Query whether the instance has the flag set for the property. True if tracking is inactive.
```

<a id="sym-1254021"></a>

## UStruct::SetPropertyValueFlag

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 905 · prototype

```
UE_INTERNAL void UStruct::SetPropertyValueFlag(EPropertyValueFlags Flags,bool bValue,void * Data,const FProperty * Property,int32 ArrayIndex=0) const
```

Комментарий исходника

```
Set the value of the flag for the property on the instance. Ignored if tracking is inactive.
```

<a id="sym-1254022"></a>

## UStruct::ResetPropertyValueFlags

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 908 · prototype

```
UE_INTERNAL void UStruct::ResetPropertyValueFlags(EPropertyValueFlags Flags,void * Data) const
```

Комментарий исходника

```
Reset the flag to false for every property on the instance.
```

<a id="sym-1254023"></a>

## UStruct::SerializePropertyValueFlags

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 911 · prototype

```
UE_INTERNAL void UStruct::SerializePropertyValueFlags(EPropertyValueFlags Flags,void * Data,FStructuredArchiveRecord Record,FArchiveFieldName Name) const
```

Комментарий исходника

```
Serialize the flag for every property on the instance. NOT FOR PERSISTENT SERIALIZATION!
```

<a id="sym-1254024"></a>

## UStruct::HasAssetRegistrySearchableProperties

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 914 · function

```
UE_FORCEINLINE_HINT bool UStruct::HasAssetRegistrySearchableProperties() const
```

AST · строки 914–917

```
916 Возвращает bHasAssetRegistrySearchableProperties
```

<a id="sym-1254025"></a>

## UStruct::SetUnresolvedScriptProperties

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 921 · function

```
void UStruct::SetUnresolvedScriptProperties(FUnresolvedScriptPropertiesArray & InUnresolvedProperties)
```

AST · строки 921–928

```
923 Если (!UnresolvedScriptProperties)
925   Записывает в UnresolvedScriptProperties значение new FUnresolvedScriptPropertiesArray()
927 Записывает в *UnresolvedScriptProperties значение MoveTemp(InUnresolvedProperties)
```

<a id="sym-1254026"></a>

## UStruct::DeleteUnresolvedScriptProperties

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 931 · function

```
void UStruct::DeleteUnresolvedScriptProperties()
```

AST · строки 931–938

```
933 Если (UnresolvedScriptProperties)
935   Операция — delete UnresolvedScriptProperties
936   Записывает в UnresolvedScriptProperties значение nullptr
```

<a id="sym-1254027"></a>

## UStruct::CollectBytecodeReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 944 · prototype

```
void UStruct::CollectBytecodeReferencedObjects(TArray<UObject * > & OutReferencedObjects)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242185)

Комментарий исходника

```
Collects UObjects referenced by bytecode
@param OutReferencedObjects buffer to store the referenced objects in (not cleared by this function)
```

<a id="sym-1254028"></a>

## UStruct::CollectPropertyReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 949 · prototype

```
void UStruct::CollectPropertyReferencedObjects(TArray<UObject * > & OutReferencedObjects)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242186)

Комментарий исходника

```
Collects UObjects referenced by properties
@param OutReferencedObjects buffer to store the referenced objects in (not cleared by this function)
```

<a id="sym-1254029"></a>

## UStruct::CollectBytecodeAndPropertyReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 953 · prototype

```
void UStruct::CollectBytecodeAndPropertyReferencedObjects()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242187)

Комментарий исходника

```
Collects UObjects referenced by bytecode and properties for faster GC access
```

<a id="sym-1254030"></a>

## UStruct::CollectBytecodeAndPropertyReferencedObjectsRecursively

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 957 · prototype

```
void UStruct::CollectBytecodeAndPropertyReferencedObjectsRecursively()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242188)

Комментарий исходника

```
Collects UObjects referenced by bytecode and properties for this class and its child fields and their children...
```

<a id="sym-1254031"></a>

## UStruct::Visit

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 960 · prototype

```
EPropertyVisitorControlFlow UStruct::Visit(void * Data,const TFunctionRef<EPropertyVisitorControlFlow (const FPropertyVisitorPath &,const FPropertyVisitorData &)> InFunc) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242189)

<a id="sym-1254032"></a>

## UStruct::Visit

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 970 · prototype

```
EPropertyVisitorControlFlow UStruct::Visit(void * Data,const TFunctionRef<EPropertyVisitorControlFlow (const FPropertyVisitorContext &)> InFunc,FPropertyVisitorContext::EScope InScope=FPropertyVisitorContext::EScope::All) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242191)

Комментарий исходника

```
Visits this property and allows recursion into the inner properties
This method allows callers to visit inner properties without knowing about its container type as opposed to TPropertyIterator.
This visit property pattern facilitates the recursion into user defined properties and allows users to add specific visit logic on UStruct via traits. 
@param Data to the property to visit
@param InFunc to call on each visited property, the return value controls what is the next behavior once this property has been visited
@return the new action to take one visited this property
```

<a id="sym-1254033"></a>

## UStruct::Visit

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 980 · prototype

```
EPropertyVisitorControlFlow UStruct::Visit(FPropertyVisitorContext & Context,const TFunctionRef<EPropertyVisitorControlFlow (const FPropertyVisitorContext &)> InFunc) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242192)

Комментарий исходника

```
Visits this property and allows recursion into the inner properties
This method allows callers to visit inner properties without knowing about its container type as opposed to TPropertyIterator.
This visit property pattern facilitates the recursion into user defined properties and allows users to add specific visit logic on UStruct via traits. 
@param Context which contains the path that was computed until we reached this property and the data to the property to visit
@param InFunc to call on each visited property, the return value controls what is the next behavior once this property has been visited
@return the new action to take one visited this property
```

<a id="sym-1254034"></a>

## UStruct::ResolveVisitedPathInfo

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 986 · prototype

```
void * UStruct::ResolveVisitedPathInfo(void * Data,const FPropertyVisitorInfo & Info) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242193)

Комментарий исходника

```
Attempt to resolve the given inner path info against this outer struct to get the inner property value.
@return The inner property value, or null if the path info is incompatible/missing on this struct.
```

<a id="sym-1254035"></a>

## UStruct::FindPropertyNameFromGuid

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 989 · function

```
FName UStruct::FindPropertyNameFromGuid(const FGuid & PropertyGuid) const
```

AST · строки 989–989

```
989 Возвращает NAME_None
```

<a id="sym-1254036"></a>

## UStruct::FindPropertyGuidFromName

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 992 · function

```
FGuid UStruct::FindPropertyGuidFromName(const FName InName) const
```

Возвращает результат FGuid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 992–992

```
992 Возвращает FGuid()
```

<a id="sym-1254037"></a>

## UStruct::ArePropertyGuidsAvailable

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 995 · function

```
bool UStruct::ArePropertyGuidsAvailable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 995–995

```
995 Возвращает false
```

<a id="sym-1254038"></a>

## UStruct::SerializeProperties

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1000 · prototype

```
void UStruct::SerializeProperties(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242214)

Комментарий исходника

```
Serializes properties of this struct
```

<a id="sym-1254039"></a>

## UStruct::ConvertUFieldsToFFields

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1003 · prototype

```
void UStruct::ConvertUFieldsToFFields()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242213)

<a id="sym-1254040"></a>

## UStruct::LoadTaggedPropertiesFromText

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1007 · prototype

```
void UStruct::LoadTaggedPropertiesFromText(FStructuredArchive::FSlot Slot,TNotNull<uint8 * > Data,const UStruct * DefaultsStruct,const uint8 * Defaults,const UObject * BreakRecursionIfFullyLoad) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242201)

Комментарий исходника

```
Serializes list of properties to a te, using property tags to handle mismatches
```

<a id="sym-1254041"></a>

## UStruct::HasAllStructStateFlags

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1021 · prototype

```
bool UStruct::HasAllStructStateFlags(EStructStateFlags TestStructStateFlags) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242206)

Комментарий исходника

```
This method is private to discourage extension of the StructStateFlags. Returns true if StructStateFlags contains all the TestStructStateFlags specified.
```

<a id="sym-1254042"></a>

## UStruct::SerializeVersionedTaggedProperties

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1023 · prototype

```
void UStruct::SerializeVersionedTaggedProperties(FStructuredArchive::FSlot Slot,TNotNull<uint8 * > Data,const UStruct * DefaultsStruct,const uint8 * Defaults,const UObject * BreakRecursionIfFullyLoad) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242207)

<a id="sym-1254043"></a>

## UE::Private::AsStructBaseChain

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1031 · function

```
FStructBaseChain * UE::Private::AsStructBaseChain(UStruct * Struct)
```

Границы Ctags · строки 1031–1034

```
1033 Возвращает Struct
```

<a id="sym-1254044"></a>

## AddStructReferencedObjectsOrNot

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1148 · function

```
void AddStructReferencedObjectsOrNot(void * A,FReferenceCollector & Collector)
```

AST · строки 1148–1154

```
1150 Если (TStructOpsTypeTraits<CPPSTRUCT>::WithAddStructReferencedObjects)
1152   Вызывает ((CPPSTRUCT*)A)->AddStructReferencedObjects(Collector)
```

<a id="sym-1254045"></a>

## UE::CoreUObject::Private::GetCapabilities

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1204 · function

```
FCapabilities UE::CoreUObject::Private::GetCapabilities()
```

AST с фрагментами · строки 1204–1252

```
1206 Операция — using TraitsType = TStructOpsTypeTraits<CppStruct>;
1208 Объявляет — constexpr FCapabilities Capabilities { .ComputedPropertyFlags = (TIsPODType<CppStruct>::Value ? CPF_IsPlainOldData : CPF_None) | (std::is_trivially_destructible_v<CppStruct> ? CPF_NoDestructor : CPF_None) | (TIsZeroConstructType<CppStruct>::Value ? CPF_ZeroConstructor : CPF_None) | (TModels_V<CGetTypeHashable, CppStruct> ? CPF_HasGetValueTypeHash : CPF_None), .HasSerializerObjectReferences = TraitsType::WithSerializerObjectReferences, .HasNoopConstructor = TraitsType::WithNoInitConstructor, .HasZeroConstructor = TraitsType::WithZeroConstructor, .HasDestructor = !(TraitsType::WithNoDestructor || TIsPODType<CppStruct>::Value), .HasSerializer = TraitsType::WithSerializer, .HasStructuredSerializer = TraitsType::WithStructuredSerializer, .HasPostSerialize = TraitsType::WithPostSerialize, .HasNetSerializer = TraitsType::WithNetSerializer, .HasNetSharedSerialization = TraitsType::WithNetSharedSerialization, .HasNetDeltaSerializer = TraitsType::WithNetDeltaSerializer, .HasPostScriptConstruct = TraitsType::WithPostScriptConstruct, .IsPlainOldData = TIsPODType<CppStruct>::Value, .IsUECoreType = TIsUECoreType<CppStruct>::Value, .IsUECoreVariant = TIsUECoreVariant<CppStruct>::Value, .HasCopy = TraitsType::WithCopy, .HasMoveAssign = TraitsType::WithMoveAssign, .HasIdentical = TraitsType::WithIdentical || TraitsType::WithIdenticalViaEquality, .HasExportTextItem = TraitsType::WithExportTextItem, .HasImportTextItem = TraitsType::WithImportTextItem, .HasAddStructReferencedObjects = TraitsType::WithAddStructReferencedObjects, .HasSerializeFromMismatchedTag = TraitsType::WithSerializeFromMismatchedTag, .HasStructuredSerializeFromMismatchedTag = TraitsType::WithStructuredSerializeFromMismatchedTag, .HasGetTypeHash = TModels_V<CGetTypeHashable, CppStruct>, .HasIntrusiveUnsetOptionalState = ::HasIntrusiveUnsetOptionalState<CppStruct>(), .IsAbstract = TIsAbstract<CppStruct>::Value, .HasFindInnerPropertyInstance = TraitsType::WithFindInnerPropertyInstance, .ClearOnFinishDestroy = TraitsType::WithClearOnFinishDestroy, #if WITH_EDITOR .HasCanEditChange = TraitsType::WithCanEditChange, PRAGMA_DISABLE_INTERNAL_WARNINGS .HasPostLoad = TraitsType::WithPostLoad, PRAGMA_ENABLE_INTERNAL_WARNINGS #endif .HasVisitor = TraitsType::WithVisitor, .HasGetPreloadDependencies = TraitsType::WithGetPreloadDependencies, .IsIntrusiveOptionalSafeForGC = TraitsType::WithIntrusiveOptionalSafeForGC, };
1251 Возвращает Capabilities
```

<a id="sym-1254046"></a>

## UE::CoreUObject::Private::Construct

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1256 · function

```
requires (!TStructOpsTypeTraits<CppStruct>::WithZeroConstructor)void UE::CoreUObject::Private::Construct(void * Dest)
```

AST с фрагментами · строки 1256–1273

```
1258 Операция — using TraitsType = TStructOpsTypeTraits<CppStruct>;
1260 Ветка препроцессора — #if CHECK_PUREVIRTUALS
1261   Если (!TraitsType::WithPureVirtual)
1261     Операция — 
1264 Если (TraitsType::WithNoInitConstructor)
1266   Операция — ::new (Dest) CppStruct(ForceInit)
1268 Иначе
1270   Операция — ::new (Dest) CppStruct()
```

<a id="sym-1254047"></a>

## UE::CoreUObject::Private::ConstructForTests

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1278 · function

```
requires (!TStructOpsTypeTraits<CppStruct>::WithZeroConstructor)void UE::CoreUObject::Private::ConstructForTests(void * Dest)
```

AST с фрагментами · строки 1278–1296

```
1280 Операция — using TraitsType = TStructOpsTypeTraits<CppStruct>;
1282 Ветка препроцессора — #if CHECK_PUREVIRTUALS
1283   Если (!TraitsType::WithPureVirtual)
1283     Операция — 
1286 Если (TraitsType::WithNoInitConstructor)
1288   Операция — ::new (Dest) CppStruct(ForceInit)
1290 Иначе
1293   Операция — ::new (Dest) CppStruct
```

<a id="sym-1254048"></a>

## UE::CoreUObject::Private::Destruct

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1301 · function

```
requires (!TStructOpsTypeTraits<CppStruct>::WithNoDestructor &&!TIsPODType<CppStruct>::Value)void UE::CoreUObject::Private::Destruct(void * Dest)
```

AST · строки 1301–1304

```
1303 Вызывает DestructItem((CppStruct*)Dest)
```

<a id="sym-1254049"></a>

## UE::CoreUObject::Private::SerializeArchive

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1308 · function

```
requires (!!TStructOpsTypeTraits<CppStruct>::WithSerializer)bool UE::CoreUObject::Private::SerializeArchive(FArchive & Ar,void * Data,UStruct * DefaultsStruct,const void * Defaults)
```

AST · строки 1308–1318

```
1310 Если (TModels_V<CStructSerializableWithDefaults, CppStruct>)
1312   Возвращает ((CppStruct*)Data)->Serialize(Ar, DefaultsStruct, Defaults)
1314 Иначе
1316   Возвращает ((CppStruct*)Data)->Serialize(Ar)
```

<a id="sym-1254050"></a>

## UE::CoreUObject::Private::SerializeSlot

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1322 · function

```
requires (!!TStructOpsTypeTraits<CppStruct>::WithStructuredSerializer)bool UE::CoreUObject::Private::SerializeSlot(FStructuredArchive::FSlot Slot,void * Data,UStruct * DefaultsStruct,const void * Defaults)
```

AST · строки 1322–1332

```
1324 Если (TModels_V<CStructStructuredSerializableWithDefaults, CppStruct>)
1326   Возвращает ((CppStruct*)Data)->Serialize(Slot, DefaultsStruct, Defaults)
1328 Иначе
1330   Возвращает ((CppStruct*)Data)->Serialize(Slot)
```

<a id="sym-1254051"></a>

## UE::CoreUObject::Private::PostSerialize

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1336 · function

```
requires (!!TStructOpsTypeTraits<CppStruct>::WithPostSerialize)void UE::CoreUObject::Private::PostSerialize(const FArchive & Ar,void * Data)
```

AST · строки 1336–1339

```
1338 Вызывает ((CppStruct*)Data)->PostSerialize(Ar)
```

<a id="sym-1254052"></a>

## UE::CoreUObject::Private::NetSerialize

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1343 · function

```
requires (!!TStructOpsTypeTraits<CppStruct>::WithNetSerializer)bool UE::CoreUObject::Private::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess,void * Data)
```

AST · строки 1343–1346

```
1345 Возвращает ((CppStruct*)Data)->NetSerialize(Ar, Map, bOutSuccess)
```

<a id="sym-1254053"></a>

## UE::CoreUObject::Private::NetDeltaSerialize

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1350 · function

```
requires (!!TStructOpsTypeTraits<CppStruct>::WithNetDeltaSerializer)bool UE::CoreUObject::Private::NetDeltaSerialize(FNetDeltaSerializeInfo & DeltaParms,void * Data)
```

AST · строки 1350–1353

```
1352 Возвращает ((CppStruct*)Data)->NetDeltaSerialize(DeltaParms)
```

<a id="sym-1254054"></a>

## UE::CoreUObject::Private::PostScriptConstruct

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1357 · function

```
requires (!!TStructOpsTypeTraits<CppStruct>::WithPostScriptConstruct)void UE::CoreUObject::Private::PostScriptConstruct(void * Data)
```

AST · строки 1357–1360

```
1359 Вызывает ((CppStruct*)Data)->PostScriptConstruct()
```

<a id="sym-1254055"></a>

## UE::CoreUObject::Private::GetPreloadDependencies

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1364 · function

```
requires (!!TStructOpsTypeTraits<CppStruct>::WithGetPreloadDependencies)void UE::CoreUObject::Private::GetPreloadDependencies(void * Data,TArray<UObject * > & OutDeps)
```

AST · строки 1364–1367

```
1366 Вызывает ((CppStruct*)Data)->GetPreloadDependencies(OutDeps)
```

<a id="sym-1254056"></a>

## UE::CoreUObject::Private::Copy

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1371 · function

```
requires (!!TStructOpsTypeTraits<CppStruct>::WithCopy)bool UE::CoreUObject::Private::Copy(void * Dest,void const * Src,int32 ArrayDim)
```

AST · строки 1371–1383

```
1373 Операция — static_assert((!TIsPODType<CppStruct>::Value), "You probably don't want custom copy for a POD type.");
1375 Объявляет — CppStruct* TypedDest = (CppStruct*)Dest;
1376 Объявляет — const CppStruct* TypedSrc = (const CppStruct*)Src;
1378 Цикл — for (; ArrayDim; --ArrayDim)
1380   Записывает в *TypedDest++ значение *TypedSrc++
1382 Возвращает true
```

<a id="sym-1254057"></a>

## UE::CoreUObject::Private::MoveAssign

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1387 · function

```
requires (!!TStructOpsTypeTraits<CppStruct>::WithMoveAssign)bool UE::CoreUObject::Private::MoveAssign(void * Dest,void * Src,int32 ArrayDim)
```

AST · строки 1387–1399

```
1389 Операция — static_assert((!TIsPODType<CppStruct>::Value), "You probably don't want custom move for a POD type.");
1391 Объявляет — CppStruct* TypedDest = (CppStruct*)Dest;
1392 Объявляет — CppStruct* TypedSrc = (CppStruct*)Src;
1394 Цикл — for (; ArrayDim; --ArrayDim)
1396   Записывает в *TypedDest++ значение MoveTemp(*TypedSrc++)
1398 Возвращает true
```

<a id="sym-1254058"></a>

## UE::CoreUObject::Private::Identical

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1405 · function

```
requires (!!TStructOpsTypeTraits<CppStruct>::WithIdentical)bool UE::CoreUObject::Private::Identical(const void * A,const void * B,uint32 PortFlags,bool & bOutResult)
```

AST · строки 1405–1409

```
1407 Записывает в bOutResult значение ((const CppStruct*)A)->Identical((const CppStruct*)B, PortFlags)
1408 Возвращает true
```

<a id="sym-1254059"></a>

## UE::CoreUObject::Private::Identical

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1412 · function

```
requires (!!TStructOpsTypeTraits<CppStruct>::WithIdenticalViaEquality)bool UE::CoreUObject::Private::Identical(const void * A,const void * B,uint32 PortFlags,bool & bOutResult)
```

AST · строки 1412–1416

```
1414 Записывает в bOutResult значение (*(const CppStruct*)A == *(const CppStruct*)B)
1415 Возвращает true
```

<a id="sym-1254060"></a>

## UE::CoreUObject::Private::ExportTextItem

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1420 · function

```
requires (!!TStructOpsTypeTraits<CppStruct>::WithExportTextItem)bool UE::CoreUObject::Private::ExportTextItem(FString & ValueStr,const void * PropertyValue,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope)
```

AST · строки 1420–1444

```
1422 Если (DefaultValue)
1424   Возвращает ((const CppStruct*)PropertyValue)->ExportTextItem(ValueStr, *(const CppStruct*)DefaultValue, Parent, PortFlags, ExportRootScope)
1426 Иначе
1428   Объявляет — TTypeCompatibleBytes<CppStruct> TmpDefaultValue;
1429   Вызывает FMemory::Memzero(TmpDefaultValue.GetTypedPtr(), sizeof(CppStruct))
1430   Если (!GetCapabilities<CppStruct>().HasZeroConstructor)
1432     Вызывает Construct<CppStruct>(TmpDefaultValue.GetTypedPtr())
1435   Объявляет — const bool bResult = ((const CppStruct*)PropertyValue)->ExportTextItem(ValueStr, *(const CppStruct*)TmpDefaultValue.GetTypedPtr(), Parent, PortFlags, ExportRootScope);
1437   Если (GetCapabilities<CppStruct>().HasDestructor)
1439     Вызывает Destruct<CppStruct>(TmpDefaultValue.GetTypedPtr())
1442   Возвращает bResult
```

<a id="sym-1254061"></a>

## UE::CoreUObject::Private::ImportTextItem

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1448 · function

```
requires (!!TStructOpsTypeTraits<CppStruct>::WithImportTextItem)bool UE::CoreUObject::Private::ImportTextItem(const TCHAR * & Buffer,void * Data,int32 PortFlags,UObject * OwnerObject,FOutputDevice * ErrorText)
```

AST · строки 1448–1451

```
1450 Возвращает ((CppStruct*)Data)->ImportTextItem(Buffer, PortFlags, OwnerObject, ErrorText)
```

<a id="sym-1254062"></a>

## UE::CoreUObject::Private::FindInnerPropertyInstance

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1455 · function

```
requires (!!TStructOpsTypeTraits<CppStruct>::WithFindInnerPropertyInstance)bool UE::CoreUObject::Private::FindInnerPropertyInstance(FName PropertyName,const void * Data,const FProperty * & OutProp,const void * & OutData)
```

AST · строки 1455–1458

```
1457 Возвращает ((CppStruct*)Data)->FindInnerPropertyInstance(PropertyName, OutProp, OutData)
```

<a id="sym-1254063"></a>

## UE::CoreUObject::Private::AddStructReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1462 · function

```
requires (!!TStructOpsTypeTraits<CppStruct>::WithAddStructReferencedObjects)void (*)(void * A,FReferenceCollector & Collector) UE::CoreUObject::Private::AddStructReferencedObjects()
```

Границы Ctags · строки 1462–1465

```
1464 Возвращает &AddStructReferencedObjectsOrNot<CppStruct>
```

<a id="sym-1254064"></a>

## UE::CoreUObject::Private::SerializeFromMismatchedTag

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1469 · function

```
requires (!!TStructOpsTypeTraits<CppStruct>::WithSerializeFromMismatchedTag)bool UE::CoreUObject::Private::SerializeFromMismatchedTag(FPropertyTag const & Tag,FArchive & Ar,void * Data)
```

AST · строки 1469–1485

```
1471 Если (TIsUECoreType<CppStruct>::Value)
1474   Объявляет — FName StructName;
1475   Если (Tag.GetType().GetName() == NAME_StructProperty && Tag.GetType().GetParameterCount() >= 1)
1477     Записывает в StructName значение Tag.GetType().GetParameterName(0)
1479   Возвращает ((CppStruct*)Data)->SerializeFromMismatchedTag(StructName, Ar)
1481 Иначе
1483   Возвращает ((CppStruct*)Data)->SerializeFromMismatchedTag(Tag, Ar)
```

<a id="sym-1254065"></a>

## UE::CoreUObject::Private::StructuredSerializeFromMismatchedTag

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1489 · function

```
requires (!!TStructOpsTypeTraits<CppStruct>::WithStructuredSerializeFromMismatchedTag)bool UE::CoreUObject::Private::StructuredSerializeFromMismatchedTag(FPropertyTag const & Tag,FStructuredArchive::FSlot Slot,void * Data)
```

AST · строки 1489–1505

```
1491 Если (TIsUECoreType<CppStruct>::Value)
1494   Объявляет — FName StructName;
1495   Если (Tag.GetType().GetName() == NAME_StructProperty && Tag.GetType().GetParameterCount() >= 1)
1497     Записывает в StructName значение Tag.GetType().GetParameterName(0)
1499   Возвращает ((CppStruct*)Data)->SerializeFromMismatchedTag(StructName, Slot)
1501 Иначе
1503   Возвращает ((CppStruct*)Data)->SerializeFromMismatchedTag(Tag, Slot)
```

<a id="sym-1254066"></a>

## UE::CoreUObject::Private::GetStructTypeHash

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1509 · function

```
requires (TModels_V<CGetTypeHashable,CppStruct>)uint32 UE::CoreUObject::Private::GetStructTypeHash(const void * Src)
```

AST · строки 1509–1512

```
1511 Возвращает GetTypeHashHelper(*(const CppStruct*)Src)
```

<a id="sym-1254067"></a>

## UE::CoreUObject::Private::InitializeIntrusiveUnsetOptionalValue

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1516 · function

```
requires (HasIntrusiveUnsetOptionalState<CppStruct> ())void UE::CoreUObject::Private::InitializeIntrusiveUnsetOptionalValue(void * Data)
```

AST · строки 1516–1519

```
1518 Операция — new (Data) TOptional<CppStruct>()
```

<a id="sym-1254068"></a>

## UE::CoreUObject::Private::IsIntrusiveOptionalValueSet

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1523 · function

```
requires (HasIntrusiveUnsetOptionalState<CppStruct> ())bool UE::CoreUObject::Private::IsIntrusiveOptionalValueSet(const void * Data)
```

AST · строки 1523–1526

```
1525 Возвращает reinterpret_cast<const TOptional<CppStruct>*>(Data)->IsSet()
```

<a id="sym-1254069"></a>

## UE::CoreUObject::Private::ClearIntrusiveOptionalValue

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1530 · function

```
requires (HasIntrusiveUnsetOptionalState<CppStruct> ())void UE::CoreUObject::Private::ClearIntrusiveOptionalValue(void * Data)
```

AST · строки 1530–1533

```
1532 Вызывает reinterpret_cast<TOptional<CppStruct>*>(Data)->Reset()
```

<a id="sym-1254070"></a>

## UE::CoreUObject::Private::CanEditChange

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1538 · function

```
requires (!!TStructOpsTypeTraits<CppStruct>::WithCanEditChange)bool UE::CoreUObject::Private::CanEditChange(const FEditPropertyChain & PropertyChain,const void * Data)
```

AST · строки 1538–1541

```
1540 Возвращает ((const CppStruct*)Data)->CanEditChange(PropertyChain)
```

<a id="sym-1254071"></a>

## UE::CoreUObject::Private::PostLoad

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1544 · function

```
requires (!!TStructOpsTypeTraits<CppStruct>::WithPostLoad)UE_INTERNAL void UE::CoreUObject::Private::PostLoad(void * Data)
```

AST · строки 1544–1547

```
1546 Вызывает ((CppStruct*)Data)->PostLoad()
```

<a id="sym-1254072"></a>

## UE::CoreUObject::Private::Visit

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1561 · function

```
requires (!!TStructOpsTypeTraits<CppStruct>::WithVisitor)EPropertyVisitorControlFlow UE::CoreUObject::Private::Visit(FPropertyVisitorContext & Context,const TFunctionRef<EPropertyVisitorControlFlow (const FPropertyVisitorContext & Context)> InFunc)
```

AST · строки 1561–1565

```
1563 Объявляет — CppStruct* Struct = (CppStruct*)Context.Data.PropertyData;
1564 Возвращает Struct->Visit(Context, InFunc)
```

<a id="sym-1254073"></a>

## UE::CoreUObject::Private::ResolveVisitedPathInfo

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1569 · function

```
requires (!!TStructOpsTypeTraits<CppStruct>::WithVisitor)void * UE::CoreUObject::Private::ResolveVisitedPathInfo(void * Data,const FPropertyVisitorInfo & Info)
```

AST · строки 1569–1572

```
1571 Возвращает ((CppStruct*)Data)->ResolveVisitedPathInfo(Info)
```

<a id="sym-1254074"></a>

## UE::CoreUObject::Private::UE_FOREACH_FAKE_VTABLE_FUNC

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1634 · function

```
UE::CoreUObject::Private::UE_FOREACH_FAKE_VTABLE_FUNC(UE_VTABLE_FUNC)
```

Границы Ctags с фрагментами · строки 1634–1653

```
1640 Операция — using TraitsType = TStructOpsTypeTraits<CppStruct>;
1642 Объявляет — EStructOpsFakeVTableFlags Result = EStructOpsFakeVTableFlags::None;
1644 Операция — #define UE_VTABLE_SETFLAG(Index, Name, Functype) \ if constexpr (requires(TIdentity_T<Functype>*& PtrRef) { PtrRef = &Name<CppStruct>; }) /* assignment to RefPtr shouldn't be needed, but is a workaround for MSVC bug: https://developercommunity.microsoft.com/t/Compiler-fails-overload-resolution-when/10939568 */
1647 Обновляет Result операцией |= с EStructOpsFakeVTableFlags::Name
1649 Вызывает UE_FOREACH_FAKE_VTABLE_FUNC(UE_VTABLE_SETFLAG)
1650 Операция — #undef UE_VTABLE_SETFLAG
1652 Возвращает Result
```

<a id="sym-1254075"></a>

## UE::CoreUObject::Private::FStructOpsFakeVTable::GetHandlingFunc

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1673 · function

```
UE_REWRITE auto UE::CoreUObject::Private::FStructOpsFakeVTable::GetHandlingFunc() const
```

AST с фрагментами · строки 1673–1681

```
1676 Операция — static_assert(EnumNumSetFlags(FuncFlag) == 1);
1678 Объявляет — PRAGMA_DISABLE_CAST_FUNCTION_TYPE_MISMATCH_WARNINGS return (typename THandlingFunctionType<FuncFlag>::Type*)this->GetHandlingFuncImpl(FuncFlag);
1680 Операция — PRAGMA_ENABLE_CAST_FUNCTION_TYPE_MISMATCH_WARNINGS
```

<a id="sym-1254076"></a>

## UE::CoreUObject::Private::FStructOpsFakeVTable::GetHandlingFuncImpl

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1684 · function

```
void (* const)() UE::CoreUObject::Private::FStructOpsFakeVTable::GetHandlingFuncImpl(EStructOpsFakeVTableFlags FuncFlag) const
```

Границы Ctags · строки 1684–1709

```
1687 Вызывает check(!!(this->Flags & FuncFlag))
1690 Объявляет — uint32 StructFlagsInt = (uint32)this->Flags;
1691 Обновляет StructFlagsInt операцией &= с (uint32)FuncFlag - 1
1695 Объявляет — uint32 Index = 0;
1696 Цикл с условием — while (StructFlagsInt != 0)
1698   Обновляет StructFlagsInt операцией &= с StructFlagsInt - 1
1699   Операция — ++Index
1702 Ветка препроцессора — #ifdef _MSC_VER
1704   Операция — static_assert(alignof(FStructOpsFakeVTable) == alignof(void(*)()));
1705   Возвращает ((void(**)())(this + 1))[Index]
1706   Ветка препроцессора — #else
1707     Возвращает this->HandlingFunctions[Index]
```

<a id="sym-1254077"></a>

## UScriptStruct::ICppStructOps::ICppStructOps

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1789 · function

```
UScriptStruct::ICppStructOps::ICppStructOps(int32 InSize,int32 InAlignment)
```

AST · строки 1789–1793

```
1790 Инициализирует — : Size(InSize) , Alignment(InAlignment)
1792 Пустое тело функции.
```

<a id="sym-1254078"></a>

## UScriptStruct::ICppStructOps::GetCapabilities

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1796 · function

```
const FCapabilities & UScriptStruct::ICppStructOps::GetCapabilities() const
```

Границы Ctags · строки 1796–1799

```
1798 Возвращает FakeVPtr->Capabilities
```

<a id="sym-1254079"></a>

## UScriptStruct::ICppStructOps::HasNoopConstructor

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1802 · function

```
bool UScriptStruct::ICppStructOps::HasNoopConstructor() const
```

AST · строки 1802–1805

```
1804 Возвращает GetCapabilities().HasNoopConstructor
```

<a id="sym-1254080"></a>

## UScriptStruct::ICppStructOps::HasZeroConstructor

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1808 · function

```
bool UScriptStruct::ICppStructOps::HasZeroConstructor() const
```

AST · строки 1808–1811

```
1810 Возвращает GetCapabilities().HasZeroConstructor
```

<a id="sym-1254081"></a>

## UScriptStruct::ICppStructOps::Construct

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1814 · function

```
void UScriptStruct::ICppStructOps::Construct(void * Dest)
```

AST · строки 1814–1817

```
1816 Вызывает FakeVPtr->GetHandlingFunc<UE::CoreUObject::Private::EStructOpsFakeVTableFlags::Construct>()(Dest)
```

<a id="sym-1254082"></a>

## UScriptStruct::ICppStructOps::ConstructForTests

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1821 · function

```
void UScriptStruct::ICppStructOps::ConstructForTests(void * Dest)
```

AST · строки 1821–1824

```
1823 Вызывает FakeVPtr->GetHandlingFunc<UE::CoreUObject::Private::EStructOpsFakeVTableFlags::ConstructForTests>()(Dest)
```

<a id="sym-1254083"></a>

## UScriptStruct::ICppStructOps::HasDestructor

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1828 · function

```
bool UScriptStruct::ICppStructOps::HasDestructor() const
```

AST · строки 1828–1831

```
1830 Возвращает GetCapabilities().HasDestructor
```

<a id="sym-1254084"></a>

## UScriptStruct::ICppStructOps::Destruct

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1834 · function

```
void UScriptStruct::ICppStructOps::Destruct(void * Dest)
```

AST · строки 1834–1837

```
1836 Вызывает FakeVPtr->GetHandlingFunc<UE::CoreUObject::Private::EStructOpsFakeVTableFlags::Destruct>()(Dest)
```

<a id="sym-1254085"></a>

## UScriptStruct::ICppStructOps::GetSize

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1840 · function

```
UE_FORCEINLINE_HINT int32 UScriptStruct::ICppStructOps::GetSize() const
```

AST · строки 1840–1843

```
1842 Возвращает Size
```

<a id="sym-1254086"></a>

## UScriptStruct::ICppStructOps::GetAlignment

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1846 · function

```
UE_FORCEINLINE_HINT int32 UScriptStruct::ICppStructOps::GetAlignment() const
```

AST · строки 1846–1849

```
1848 Возвращает Alignment
```

<a id="sym-1254087"></a>

## UScriptStruct::ICppStructOps::HasSerializer

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1852 · function

```
bool UScriptStruct::ICppStructOps::HasSerializer() const
```

AST · строки 1852–1855

```
1854 Возвращает GetCapabilities().HasSerializer
```

<a id="sym-1254088"></a>

## UScriptStruct::ICppStructOps::HasStructuredSerializer

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1858 · function

```
bool UScriptStruct::ICppStructOps::HasStructuredSerializer() const
```

AST · строки 1858–1861

```
1860 Возвращает GetCapabilities().HasStructuredSerializer
```

<a id="sym-1254089"></a>

## UScriptStruct::ICppStructOps::Serialize

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1867 · function

```
bool UScriptStruct::ICppStructOps::Serialize(FArchive & Ar,void * Data,UStruct * DefaultsStruct,const void * Defaults)
```

AST · строки 1867–1870

```
1869 Возвращает FakeVPtr->GetHandlingFunc<UE::CoreUObject::Private::EStructOpsFakeVTableFlags::SerializeArchive>()(Ar, Data, DefaultsStruct, Defaults)
```

<a id="sym-1254090"></a>

## UScriptStruct::ICppStructOps::Serialize

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1871 · function

```
bool UScriptStruct::ICppStructOps::Serialize(FStructuredArchive::FSlot Slot,void * Data,UStruct * DefaultsStruct,const void * Defaults)
```

AST · строки 1871–1874

```
1873 Возвращает FakeVPtr->GetHandlingFunc<UE::CoreUObject::Private::EStructOpsFakeVTableFlags::SerializeSlot>()(Slot, Data, DefaultsStruct, Defaults)
```

<a id="sym-1254091"></a>

## UScriptStruct::ICppStructOps::HasPostSerialize

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1877 · function

```
bool UScriptStruct::ICppStructOps::HasPostSerialize() const
```

AST · строки 1877–1880

```
1879 Возвращает GetCapabilities().HasPostSerialize
```

<a id="sym-1254092"></a>

## UScriptStruct::ICppStructOps::PostSerialize

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1883 · function

```
void UScriptStruct::ICppStructOps::PostSerialize(const FArchive & Ar,void * Data)
```

AST · строки 1883–1886

```
1885 Возвращает FakeVPtr->GetHandlingFunc<UE::CoreUObject::Private::EStructOpsFakeVTableFlags::PostSerialize>()(Ar, Data)
```

<a id="sym-1254093"></a>

## UScriptStruct::ICppStructOps::HasNetSerializer

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1889 · function

```
bool UScriptStruct::ICppStructOps::HasNetSerializer() const
```

AST · строки 1889–1892

```
1891 Возвращает GetCapabilities().HasNetSerializer
```

<a id="sym-1254094"></a>

## UScriptStruct::ICppStructOps::HasNetSharedSerialization

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1895 · function

```
bool UScriptStruct::ICppStructOps::HasNetSharedSerialization() const
```

AST · строки 1895–1898

```
1897 Возвращает GetCapabilities().HasNetSharedSerialization
```

<a id="sym-1254095"></a>

## UScriptStruct::ICppStructOps::NetSerialize

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1904 · function

```
bool UScriptStruct::ICppStructOps::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess,void * Data)
```

AST · строки 1904–1907

```
1906 Возвращает HasNetSerializer() && FakeVPtr->GetHandlingFunc<UE::CoreUObject::Private::EStructOpsFakeVTableFlags::NetSerialize>()(Ar, Map, bOutSuccess, Data)
```

<a id="sym-1254096"></a>

## UScriptStruct::ICppStructOps::HasNetDeltaSerializer

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1910 · function

```
bool UScriptStruct::ICppStructOps::HasNetDeltaSerializer() const
```

AST · строки 1910–1913

```
1912 Возвращает GetCapabilities().HasNetDeltaSerializer
```

<a id="sym-1254097"></a>

## UScriptStruct::ICppStructOps::NetDeltaSerialize

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1919 · function

```
bool UScriptStruct::ICppStructOps::NetDeltaSerialize(FNetDeltaSerializeInfo & DeltaParms,void * Data)
```

AST · строки 1919–1922

```
1921 Возвращает HasNetDeltaSerializer() && FakeVPtr->GetHandlingFunc<UE::CoreUObject::Private::EStructOpsFakeVTableFlags::NetDeltaSerialize>()(DeltaParms, Data)
```

<a id="sym-1254098"></a>

## UScriptStruct::ICppStructOps::HasPostScriptConstruct

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1925 · function

```
bool UScriptStruct::ICppStructOps::HasPostScriptConstruct() const
```

AST · строки 1925–1928

```
1927 Возвращает GetCapabilities().HasPostScriptConstruct
```

<a id="sym-1254099"></a>

## UScriptStruct::ICppStructOps::PostScriptConstruct

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1931 · function

```
void UScriptStruct::ICppStructOps::PostScriptConstruct(void * Data)
```

AST · строки 1931–1934

```
1933 Вызывает FakeVPtr->GetHandlingFunc<UE::CoreUObject::Private::EStructOpsFakeVTableFlags::PostScriptConstruct>()(Data)
```

<a id="sym-1254100"></a>

## UScriptStruct::ICppStructOps::HasGetPreloadDependencies

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1937 · function

```
bool UScriptStruct::ICppStructOps::HasGetPreloadDependencies() const
```

AST · строки 1937–1940

```
1939 Возвращает GetCapabilities().HasGetPreloadDependencies
```

<a id="sym-1254101"></a>

## UScriptStruct::ICppStructOps::GetPreloadDependencies

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1943 · function

```
void UScriptStruct::ICppStructOps::GetPreloadDependencies(void * Data,TArray<UObject * > & OutDeps)
```

AST · строки 1943–1949

```
1945 Если (HasGetPreloadDependencies())
1947   Вызывает FakeVPtr->GetHandlingFunc<UE::CoreUObject::Private::EStructOpsFakeVTableFlags::GetPreloadDependencies>()(Data, OutDeps)
```

<a id="sym-1254102"></a>

## UScriptStruct::ICppStructOps::IsPlainOldData

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1952 · function

```
bool UScriptStruct::ICppStructOps::IsPlainOldData() const
```

AST · строки 1952–1955

```
1954 Возвращает GetCapabilities().IsPlainOldData
```

<a id="sym-1254103"></a>

## UScriptStruct::ICppStructOps::IsUECoreType

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1958 · function

```
bool UScriptStruct::ICppStructOps::IsUECoreType() const
```

AST · строки 1958–1961

```
1960 Возвращает GetCapabilities().IsUECoreType
```

<a id="sym-1254104"></a>

## UScriptStruct::ICppStructOps::IsUECoreVariant

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1964 · function

```
bool UScriptStruct::ICppStructOps::IsUECoreVariant() const
```

AST · строки 1964–1967

```
1966 Возвращает GetCapabilities().IsUECoreVariant
```

<a id="sym-1254105"></a>

## UScriptStruct::ICppStructOps::HasCopy

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1970 · function

```
bool UScriptStruct::ICppStructOps::HasCopy() const
```

AST · строки 1970–1973

```
1972 Возвращает GetCapabilities().HasCopy
```

<a id="sym-1254106"></a>

## UScriptStruct::ICppStructOps::Copy

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1979 · function

```
bool UScriptStruct::ICppStructOps::Copy(void * Dest,void const * Src,int32 ArrayDim)
```

AST · строки 1979–1982

```
1981 Возвращает HasCopy() && FakeVPtr->GetHandlingFunc<UE::CoreUObject::Private::EStructOpsFakeVTableFlags::Copy>()(Dest, Src, ArrayDim)
```

<a id="sym-1254107"></a>

## UScriptStruct::ICppStructOps::HasMoveAssign

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1985 · function

```
bool UScriptStruct::ICppStructOps::HasMoveAssign() const
```

AST · строки 1985–1988

```
1987 Возвращает GetCapabilities().HasMoveAssign
```

<a id="sym-1254108"></a>

## UScriptStruct::ICppStructOps::MoveAssign

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 1994 · function

```
bool UScriptStruct::ICppStructOps::MoveAssign(void * Dest,void * Src,int32 ArrayDim)
```

AST · строки 1994–1997

```
1996 Возвращает HasMoveAssign() && FakeVPtr->GetHandlingFunc<UE::CoreUObject::Private::EStructOpsFakeVTableFlags::MoveAssign>()(Dest, Src, ArrayDim)
```

<a id="sym-1254109"></a>

## UScriptStruct::ICppStructOps::HasIdentical

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2000 · function

```
bool UScriptStruct::ICppStructOps::HasIdentical() const
```

AST · строки 2000–2003

```
2002 Возвращает GetCapabilities().HasIdentical
```

<a id="sym-1254110"></a>

## UScriptStruct::ICppStructOps::Identical

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2009 · function

```
bool UScriptStruct::ICppStructOps::Identical(const void * A,const void * B,uint32 PortFlags,bool & bOutResult)
```

AST · строки 2009–2012

```
2011 Возвращает FakeVPtr->GetHandlingFunc<UE::CoreUObject::Private::EStructOpsFakeVTableFlags::Identical>()(A, B, PortFlags, bOutResult)
```

<a id="sym-1254111"></a>

## UScriptStruct::ICppStructOps::HasExportTextItem

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2015 · function

```
bool UScriptStruct::ICppStructOps::HasExportTextItem() const
```

AST · строки 2015–2018

```
2017 Возвращает GetCapabilities().HasExportTextItem
```

<a id="sym-1254112"></a>

## UScriptStruct::ICppStructOps::ExportTextItem

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2024 · function

```
bool UScriptStruct::ICppStructOps::ExportTextItem(FString & ValueStr,const void * PropertyValue,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope)
```

AST · строки 2024–2027

```
2026 Возвращает FakeVPtr->GetHandlingFunc<UE::CoreUObject::Private::EStructOpsFakeVTableFlags::ExportTextItem>()(ValueStr, PropertyValue, DefaultValue, Parent, PortFlags, ExportRootScope)
```

<a id="sym-1254113"></a>

## UScriptStruct::ICppStructOps::HasImportTextItem

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2030 · function

```
bool UScriptStruct::ICppStructOps::HasImportTextItem() const
```

AST · строки 2030–2033

```
2032 Возвращает GetCapabilities().HasImportTextItem
```

<a id="sym-1254114"></a>

## UScriptStruct::ICppStructOps::ImportTextItem

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2039 · function

```
bool UScriptStruct::ICppStructOps::ImportTextItem(const TCHAR * & Buffer,void * Data,int32 PortFlags,UObject * OwnerObject,FOutputDevice * ErrorText)
```

AST · строки 2039–2042

```
2041 Возвращает FakeVPtr->GetHandlingFunc<UE::CoreUObject::Private::EStructOpsFakeVTableFlags::ImportTextItem>()(Buffer, Data, PortFlags, OwnerObject, ErrorText)
```

<a id="sym-1254115"></a>

## UScriptStruct::ICppStructOps::HasFindInnerPropertyInstance

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2044 · function

```
bool UScriptStruct::ICppStructOps::HasFindInnerPropertyInstance() const
```

AST · строки 2044–2047

```
2046 Возвращает GetCapabilities().HasFindInnerPropertyInstance
```

<a id="sym-1254116"></a>

## UScriptStruct::ICppStructOps::FindInnerPropertyInstance

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2049 · function

```
bool UScriptStruct::ICppStructOps::FindInnerPropertyInstance(FName PropertyName,const void * Data,const FProperty * & OutProp,const void * & OutData) const
```

AST · строки 2049–2052

```
2051 Возвращает FakeVPtr->GetHandlingFunc<UE::CoreUObject::Private::EStructOpsFakeVTableFlags::FindInnerPropertyInstance>()(PropertyName, Data, OutProp, OutData)
```

<a id="sym-1254117"></a>

## UScriptStruct::ICppStructOps::HasAddStructReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2055 · function

```
bool UScriptStruct::ICppStructOps::HasAddStructReferencedObjects() const
```

AST · строки 2055–2058

```
2057 Возвращает GetCapabilities().HasAddStructReferencedObjects
```

<a id="sym-1254118"></a>

## UScriptStruct::ICppStructOps::HasSerializerObjectReferences

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2061 · function

```
bool UScriptStruct::ICppStructOps::HasSerializerObjectReferences(EPropertyObjectReferenceType Type) const
```

AST · строки 2061–2064

```
2063 Возвращает EnumHasAnyFlags(GetCapabilities().HasSerializerObjectReferences, Type)
```

<a id="sym-1254119"></a>

## UScriptStruct::ICppStructOps::AddStructReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2073 · function

```
PointerToAddStructReferencedObjectsType UScriptStruct::ICppStructOps::AddStructReferencedObjects()
```

AST · строки 2073–2076

```
2075 Возвращает FakeVPtr->GetHandlingFunc<UE::CoreUObject::Private::EStructOpsFakeVTableFlags::AddStructReferencedObjects>()()
```

<a id="sym-1254120"></a>

## UScriptStruct::ICppStructOps::HasSerializeFromMismatchedTag

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2079 · function

```
bool UScriptStruct::ICppStructOps::HasSerializeFromMismatchedTag() const
```

AST · строки 2079–2082

```
2081 Возвращает GetCapabilities().HasSerializeFromMismatchedTag
```

<a id="sym-1254121"></a>

## UScriptStruct::ICppStructOps::HasStructuredSerializeFromMismatchedTag

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2084 · function

```
bool UScriptStruct::ICppStructOps::HasStructuredSerializeFromMismatchedTag() const
```

AST · строки 2084–2087

```
2086 Возвращает GetCapabilities().HasStructuredSerializeFromMismatchedTag
```

<a id="sym-1254122"></a>

## UScriptStruct::ICppStructOps::SerializeFromMismatchedTag

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2093 · function

```
bool UScriptStruct::ICppStructOps::SerializeFromMismatchedTag(FPropertyTag const & Tag,FArchive & Ar,void * Data)
```

AST · строки 2093–2096

```
2095 Возвращает FakeVPtr->GetHandlingFunc<UE::CoreUObject::Private::EStructOpsFakeVTableFlags::SerializeFromMismatchedTag>()(Tag, Ar, Data)
```

<a id="sym-1254123"></a>

## UScriptStruct::ICppStructOps::StructuredSerializeFromMismatchedTag

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2098 · function

```
bool UScriptStruct::ICppStructOps::StructuredSerializeFromMismatchedTag(FPropertyTag const & Tag,FStructuredArchive::FSlot Slot,void * Data)
```

AST · строки 2098–2101

```
2100 Возвращает FakeVPtr->GetHandlingFunc<UE::CoreUObject::Private::EStructOpsFakeVTableFlags::StructuredSerializeFromMismatchedTag>()(Tag, Slot, Data)
```

<a id="sym-1254124"></a>

## UScriptStruct::ICppStructOps::HasGetTypeHash

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2104 · function

```
bool UScriptStruct::ICppStructOps::HasGetTypeHash() const
```

AST · строки 2104–2107

```
2106 Возвращает GetCapabilities().HasGetTypeHash
```

<a id="sym-1254125"></a>

## UScriptStruct::ICppStructOps::GetStructTypeHash

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2110 · function

```
uint32 UScriptStruct::ICppStructOps::GetStructTypeHash(const void * Src)
```

AST · строки 2110–2120

```
2112 Если (HasGetTypeHash())
2114   Возвращает FakeVPtr->GetHandlingFunc<UE::CoreUObject::Private::EStructOpsFakeVTableFlags::GetStructTypeHash>()(Src)
2116 Иначе
2118   Возвращает 0
```

<a id="sym-1254126"></a>

## UScriptStruct::ICppStructOps::GetComputedPropertyFlags

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2123 · function

```
EPropertyFlags UScriptStruct::ICppStructOps::GetComputedPropertyFlags() const
```

AST · строки 2123–2126

```
2125 Возвращает GetCapabilities().ComputedPropertyFlags
```

<a id="sym-1254127"></a>

## UScriptStruct::ICppStructOps::IsAbstract

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2129 · function

```
bool UScriptStruct::ICppStructOps::IsAbstract() const
```

AST · строки 2129–2132

```
2131 Возвращает GetCapabilities().IsAbstract
```

<a id="sym-1254128"></a>

## UScriptStruct::ICppStructOps::HasClearOnFinishDestroy

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2135 · function

```
bool UScriptStruct::ICppStructOps::HasClearOnFinishDestroy() const
```

AST · строки 2135–2138

```
2137 Возвращает GetCapabilities().ClearOnFinishDestroy
```

<a id="sym-1254129"></a>

## UScriptStruct::ICppStructOps::HasIntrusiveUnsetOptionalState

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2141 · function

```
bool UScriptStruct::ICppStructOps::HasIntrusiveUnsetOptionalState() const
```

AST · строки 2141–2144

```
2143 Возвращает GetCapabilities().HasIntrusiveUnsetOptionalState
```

<a id="sym-1254130"></a>

## UScriptStruct::ICppStructOps::InitializeIntrusiveUnsetOptionalValue

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2147 · function

```
void UScriptStruct::ICppStructOps::InitializeIntrusiveUnsetOptionalValue(void * Data) const
```

AST · строки 2147–2150

```
2149 Вызывает FakeVPtr->GetHandlingFunc<UE::CoreUObject::Private::EStructOpsFakeVTableFlags::InitializeIntrusiveUnsetOptionalValue>()(Data)
```

<a id="sym-1254131"></a>

## UScriptStruct::ICppStructOps::IsIntrusiveOptionalValueSet

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2153 · function

```
bool UScriptStruct::ICppStructOps::IsIntrusiveOptionalValueSet(const void * Data) const
```

AST · строки 2153–2156

```
2155 Возвращает FakeVPtr->GetHandlingFunc<UE::CoreUObject::Private::EStructOpsFakeVTableFlags::IsIntrusiveOptionalValueSet>()(Data)
```

<a id="sym-1254132"></a>

## UScriptStruct::ICppStructOps::ClearIntrusiveOptionalValue

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2159 · function

```
void UScriptStruct::ICppStructOps::ClearIntrusiveOptionalValue(void * Data) const
```

AST · строки 2159–2162

```
2161 Вызывает FakeVPtr->GetHandlingFunc<UE::CoreUObject::Private::EStructOpsFakeVTableFlags::ClearIntrusiveOptionalValue>()(Data)
```

<a id="sym-1254133"></a>

## UScriptStruct::ICppStructOps::IsIntrusiveOptionalSafeForGC

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2168 · function

```
bool UScriptStruct::ICppStructOps::IsIntrusiveOptionalSafeForGC() const
```

AST · строки 2168–2171

```
2170 Возвращает GetCapabilities().IsIntrusiveOptionalSafeForGC
```

<a id="sym-1254134"></a>

## UScriptStruct::ICppStructOps::HasCanEditChange

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2175 · function

```
bool UScriptStruct::ICppStructOps::HasCanEditChange() const
```

AST · строки 2175–2178

```
2177 Возвращает GetCapabilities().HasCanEditChange
```

<a id="sym-1254135"></a>

## UScriptStruct::ICppStructOps::CanEditChange

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2181 · function

```
bool UScriptStruct::ICppStructOps::CanEditChange(const FEditPropertyChain & PropertyChain,const void * Data) const
```

AST · строки 2181–2184

```
2183 Возвращает HasCanEditChange() && FakeVPtr->GetHandlingFunc<UE::CoreUObject::Private::EStructOpsFakeVTableFlags::CanEditChange>()(PropertyChain, Data)
```

<a id="sym-1254136"></a>

## UScriptStruct::ICppStructOps::HasPostLoad

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2187 · function

```
UE_INTERNAL bool UScriptStruct::ICppStructOps::HasPostLoad() const
```

AST · строки 2187–2190

```
2189 Возвращает GetCapabilities().HasPostLoad
```

<a id="sym-1254137"></a>

## UScriptStruct::ICppStructOps::PostLoad

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2193 · function

```
UE_INTERNAL void UScriptStruct::ICppStructOps::PostLoad(void * Data) const
```

AST с фрагментами · строки 2193–2201

```
2195 Вложенное определение — PRAGMA_DISABLE_INTERNAL_WARNINGS
2200 Операция — PRAGMA_ENABLE_INTERNAL_WARNINGS
```

<a id="sym-1254138"></a>

## UScriptStruct::ICppStructOps::HasVisitor

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2205 · function

```
bool UScriptStruct::ICppStructOps::HasVisitor() const
```

AST · строки 2205–2208

```
2207 Возвращает GetCapabilities().HasVisitor
```

<a id="sym-1254139"></a>

## UScriptStruct::ICppStructOps::Visit

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2211 · function

```
EPropertyVisitorControlFlow UScriptStruct::ICppStructOps::Visit(FPropertyVisitorContext & Context,const TFunctionRef<EPropertyVisitorControlFlow (const FPropertyVisitorContext & Context)> InFunc) const
```

AST · строки 2211–2221

```
2213 Если (HasVisitor())
2215   Возвращает FakeVPtr->GetHandlingFunc<UE::CoreUObject::Private::EStructOpsFakeVTableFlags::Visit>()(Context, InFunc)
2217 Иначе
2219   Возвращает EPropertyVisitorControlFlow::StepOver
```

<a id="sym-1254140"></a>

## UScriptStruct::ICppStructOps::ResolveVisitedPathInfo

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2223 · function

```
void * UScriptStruct::ICppStructOps::ResolveVisitedPathInfo(void * Data,const FPropertyVisitorInfo & Info) const
```

AST · строки 2223–2233

```
2225 Если (HasVisitor())
2227   Возвращает FakeVPtr->GetHandlingFunc<UE::CoreUObject::Private::EStructOpsFakeVTableFlags::ResolveVisitedPathInfo>()(Data, Info)
2229 Иначе
2231   Возвращает nullptr
```

<a id="sym-1254141"></a>

## UScriptStruct::TCppStructOps::TCppStructOps

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2247 · function

```
UScriptStruct::TCppStructOps::TCppStructOps()
```

AST · строки 2247–2258

```
2248 Инициализирует — : ICppStructOps(sizeof(CPPSTRUCT), alignof(CPPSTRUCT))
2250 Операция — static_assert(!(TTraits::WithAddStructReferencedObjects && alignof(CPPSTRUCT) < alignof(UObject*)), "AddStructReferencedObjects() requires pointer alignment");
2252 Записывает в FakeVPtr значение UE::CoreUObject::Private::TStructOpsFakeVTableForType<CPPSTRUCT>::Value
2255 Операция — static_assert(sizeof(TCppStructOps) == sizeof(ICppStructOps));
2256 Операция — static_assert(std::is_trivially_destructible_v<TCppStructOps>);
2257 Операция — static_assert(!std::is_polymorphic_v<TCppStructOps>);
```

<a id="sym-1254142"></a>

## UScriptStruct::TAutoCppStructOps::TAutoCppStructOps

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2267 · function

```
UScriptStruct::TAutoCppStructOps::TAutoCppStructOps(FTopLevelAssetPath InName)
```

AST · строки 2267–2271

```
2268 Инициализирует — : Name(InName)
2270 Вызывает DeferCppStructOps(Name,new TCppStructOps<CPPSTRUCT>)
```

<a id="sym-1254143"></a>

## UScriptStruct::TAutoCppStructOps::~TAutoCppStructOps

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2273 · function

```
UScriptStruct::TAutoCppStructOps::~TAutoCppStructOps()
```

Передаёт управление RemoveDeferredCppStructOps с аргументами Name. Сам вызов записан как отдельная инструкция.

AST · строки 2273–2276

```
2275 Вызывает RemoveDeferredCppStructOps(Name)
```

<a id="sym-1254144"></a>

## UScriptStruct::UScriptStruct

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2285 · prototype

```
UScriptStruct::UScriptStruct(EStaticConstructor,int32 InSize,int32 InAlignment,EObjectFlags InFlags)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242238)

<a id="sym-1254145"></a>

## UScriptStruct::UScriptStruct

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2286 · prototype

```
UScriptStruct::UScriptStruct(const FObjectInitializer & ObjectInitializer,UScriptStruct * InSuperStruct,ICppStructOps * InCppStructOps=nullptr,EStructFlags InStructFlags=STRUCT_NoFlags,SIZE_T ExplicitSize=0,SIZE_T ExplicitAlignment=0)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242239)

<a id="sym-1254146"></a>

## UScriptStruct::UScriptStruct

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2287 · prototype

```
UScriptStruct::UScriptStruct(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1243.md#sym-1242240)

<a id="sym-1254147"></a>

## UScriptStruct::UScriptStruct

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2290 · prototype

```
UScriptStruct::UScriptStruct(UE::CodeGen::ConstInit::FObjectParams ObjectParams,UE::CodeGen::ConstInit::FUFieldParams FieldParams,UE::CodeGen::ConstInit::FStructParams StructParams,UE::CodeGen::ConstInit::FScriptStructParams Params)
```

[Разбор связанной реализации](symbols-1255.md#sym-1254495)

<a id="sym-1254148"></a>

## UScriptStruct::GetFlattenedStructPathName

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2312 · prototype

```
FTopLevelAssetPath UScriptStruct::GetFlattenedStructPathName() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242244)

Комментарий исходника

```
Similar to GetStructPathName() but works with nested structs by using just the package name and struct name
so a struct path name /Package/Name.Object:Struct will be flattened to /Package/Name.Struct.
This function is used only for generating keys for DeferredCppStructOps
```

<a id="sym-1254149"></a>

## UScriptStruct::Serialize

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2317 · prototype

```
void UScriptStruct::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242247)

Комментарий исходника

```
UObject Interface
```

<a id="sym-1254150"></a>

## UScriptStruct::Serialize

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2318 · prototype

```
void UScriptStruct::Serialize(FStructuredArchive::FRecord Record)
```

Реализация для этой записи пока не установлена.

<a id="sym-1254151"></a>

## UScriptStruct::Link

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2321 · prototype

```
void UScriptStruct::Link(FArchive & Ar,bool bRelinkExistingProperties)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242255)

Комментарий исходника

```
UStruct interface.
```

<a id="sym-1254152"></a>

## UScriptStruct::InitializeStruct

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2322 · prototype

```
void UScriptStruct::InitializeStruct(void * Dest,int32 ArrayDim=1) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242260)

<a id="sym-1254153"></a>

## UScriptStruct::DestroyStruct

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2323 · prototype

```
void UScriptStruct::DestroyStruct(void * Dest,int32 ArrayDim=1) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242266)

<a id="sym-1254154"></a>

## UScriptStruct::IsStructTrashed

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2324 · prototype

```
bool UScriptStruct::IsStructTrashed() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242267)

<a id="sym-1254155"></a>

## UScriptStruct::SetStructTrashed

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2328 · prototype

```
void UScriptStruct::SetStructTrashed(bool bIsTrash)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242268)

Комментарий исходника

```
Sets or unsets the trashed flag on this struct
```

<a id="sym-1254156"></a>

## UScriptStruct::DeferCppStructOps

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2335 · prototype

```
void UScriptStruct::DeferCppStructOps(FTopLevelAssetPath Target,ICppStructOps * InCppStructOps)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242241)

Комментарий исходника

```
Stash a CppStructOps for future use 
@param Target Name of the struct 
@param InCppStructOps Cpp ops for this struct
```

<a id="sym-1254157"></a>

## UScriptStruct::RemoveDeferredCppStructOps

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2341 · prototype

```
void UScriptStruct::RemoveDeferredCppStructOps(FTopLevelAssetPath Target)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242242)

Комментарий исходника

```
On module unload, remove the entry from the stash
@param Target Name of the struct
```

<a id="sym-1254158"></a>

## UScriptStruct::RemoveAllDeferredCppStructOps

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2348 · prototype

```
void UScriptStruct::RemoveAllDeferredCppStructOps(FName PackageName)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242243)

Комментарий исходника

```
On module unload, remove all entries in a package from the stash
The package name should be the full package name, such as "/Script/Engine"
@param PackageName Name of the package
```

<a id="sym-1254159"></a>

## UScriptStruct::DeferCppStructOps

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2351 · function

```
void UScriptStruct::DeferCppStructOps(FTopLevelAssetPath Target)
```

AST · строки 2351–2361

```
2353 Если (DISABLE_ABSTRACT_CONSTRUCT)
2355   Вызывает DeferCppStructOps(Target, nullptr)
2357 Иначе
2359   Вызывает DeferCppStructOps(Target, new UScriptStruct::TCppStructOps<CPPSTRUCT>)
```

<a id="sym-1254160"></a>

## UScriptStruct::PrepareCppStructOps

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2364 · prototype

```
void UScriptStruct::PrepareCppStructOps()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242245)

Комментарий исходника

```
Look for the CppStructOps and hook it up *
```

<a id="sym-1254161"></a>

## UScriptStruct::GetCppStructOps

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2367 · function

```
ICppStructOps * UScriptStruct::GetCppStructOps() const
```

AST · строки 2367–2371

```
2369 Вызывает checkf(bPrepareCppStructOpsCompleted, TEXT("GetCppStructOps: PrepareCppStructOps() has not been called for class %s"), *GetPathName())
2370 Возвращает CppStructOps
```

<a id="sym-1254162"></a>

## UScriptStruct::ClearCppStructOps

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2374 · function

```
void UScriptStruct::ClearCppStructOps()
```

AST · строки 2374–2379

```
2376 Записывает в StructFlags значение EStructFlags(StructFlags & ~STRUCT_ComputedFlags)
2377 Записывает в bPrepareCppStructOpsCompleted значение false
2378 Записывает в CppStructOps значение nullptr
```

<a id="sym-1254163"></a>

## UScriptStruct::HasDefaults

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2385 · function

```
UE_FORCEINLINE_HINT bool UScriptStruct::HasDefaults() const
```

AST · строки 2385–2388

```
2387 Возвращает !!GetCppStructOps()
```

<a id="sym-1254164"></a>

## UScriptStruct::ShouldSerializeAtomically

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2394 · function

```
bool UScriptStruct::ShouldSerializeAtomically(FArchive & Ar) const
```

AST · строки 2394–2404

```
2396 Если ( (StructFlags&STRUCT_Atomic) != 0)
2398   Возвращает true
2400 Иначе
2402   Возвращает false
```

<a id="sym-1254165"></a>

## UScriptStruct::UseNativeSerialization

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2407 · function

```
bool UScriptStruct::UseNativeSerialization() const
```

AST · строки 2407–2417

```
2409 Если ((StructFlags&(STRUCT_SerializeNative)) != 0)
2411   Возвращает true
2413 Иначе
2415   Возвращает false
```

<a id="sym-1254166"></a>

## UScriptStruct::UseBinarySerialization

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2420 · prototype

```
bool UScriptStruct::UseBinarySerialization(const FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242248)

Комментарий исходника

```
Returns true if this struct should be binary serialized for the given archive
```

<a id="sym-1254167"></a>

## UScriptStruct::SerializeItem

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2429 · prototype

```
void UScriptStruct::SerializeItem(FArchive & Ar,TNotNull<void * > Value,void const * Defaults)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242249)

Комментарий исходника

```
Serializes a specific instance of a struct 

@param	Slot		The structured archive slot we are serializing to
@param	Value		Pointer to memory of struct
@param	Defaults	Default value for this struct, pass nullptr to not use defaults
```

<a id="sym-1254168"></a>

## UScriptStruct::SerializeItem

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2430 · prototype

```
void UScriptStruct::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > Value,void const * Defaults)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242250)

<a id="sym-1254169"></a>

## UScriptStruct::ExportText

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2443 · prototype

```
void UScriptStruct::ExportText(FString & ValueStr,TNotNull<const void * > Value,const void * Defaults,UObject * OwnerObject,int32 PortFlags,UObject * ExportRootScope,bool bAllowNativeOverride=true) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242254)

Комментарий исходника

```
Export script struct to a string that can later be imported

@param	ValueStr		String to write to
@param	Value			Actual struct being exported
@param	Defaults		Default value for this struct, pass nullptr to not use defaults 
@param	OwnerObject		UObject that contains this struct
@param	PortFlags		EPropertyPortFlags controlling export behavior
@param	ExportRootScope	The scope to create relative paths from, if the PPF_ExportsNotFullyQualified flag is passed in.  If NULL, the package containing the object will be used instead.
@param	bAllowNativeOverride If true, will try to run native version of export text on the struct
```

<a id="sym-1254170"></a>

## UScriptStruct::ImportText

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2457 · prototype

```
const TCHAR * UScriptStruct::ImportText(const TCHAR * Buffer,TNotNull<void * > Value,UObject * OwnerObject,int32 PortFlags,FOutputDevice * ErrorText,const FString & StructName,bool bAllowNativeOverride=true) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242251)

Комментарий исходника

```
Sets value of script struct based on imported string

@param	Buffer			String to read text data out of
@param	Value			Struct that will be modified
@param	OwnerObject		UObject that contains this struct
@param	PortFlags		EPropertyPortFlags controlling import behavior
@param	ErrorText		What to print import errors to
@param	StructName		Name of struct, used in error display
@param	bAllowNativeOverride If true, will try to run native version of export text on the struct
@return Buffer after parsing has succeeded, or NULL on failure
```

<a id="sym-1254171"></a>

## UScriptStruct::ImportText

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2471 · prototype

```
const TCHAR * UScriptStruct::ImportText(const TCHAR * Buffer,TNotNull<void * > Value,UObject * OwnerObject,int32 PortFlags,FOutputDevice * ErrorText,const TFunctionRef<FString ()> & StructNameGetter,bool bAllowNativeOverride=true) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242253)

Комментарий исходника

```
Sets value of script struct based on imported string

@param	Buffer			String to read text data out of
@param	Value			Struct that will be modified
@param	OwnerObject		UObject that contains this struct
@param	PortFlags		EPropertyPortFlags controlling import behavior
@param	ErrorText		What to print import errors to
@param	StructNameGetter Function to return the struct name to avoid doing work if no error message is forthcoming
@param	bAllowNativeOverride If true, will try to run native version of export text on the struct
@return Buffer after parsing has succeeded, or NULL on failure
```

<a id="sym-1254172"></a>

## UScriptStruct::CompareScriptStruct

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2481 · prototype

```
bool UScriptStruct::CompareScriptStruct(const void * A,const void * B,uint32 PortFlags) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242256)

Комментарий исходника

```
Compare two script structs

@param	Dest		Pointer to memory to a struct
@param	Src			Pointer to memory to the other struct
@param	PortFlags	Comparison flags
@return true if the structs are identical
```

<a id="sym-1254173"></a>

## UScriptStruct::CopyScriptStruct

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2491 · prototype

```
void UScriptStruct::CopyScriptStruct(void * Dest,void const * Src,int32 ArrayDim=1) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242257)

Комментарий исходника

```
Copy a struct over an existing struct

@param	Dest		Pointer to memory to initialize
@param	Src			Pointer to memory to copy from
@param	ArrayDim	Number of elements in the array
@param	Stride		Stride of the array, If this default (0), then we will pull the size from the struct
```

<a id="sym-1254174"></a>

## UScriptStruct::MoveAssignScriptStruct

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2503 · prototype

```
void UScriptStruct::MoveAssignScriptStruct(void * Dest,void * Src,int32 ArrayDim=1) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242258)

Комментарий исходника

```
Move-assign a struct over an existing struct. Uses C++ move assignment operator (operator=(T&&))
if the struct has opted in via WithMoveAssign trait. Falls back to CopyScriptStruct for types
without the trait, or for POD types (where move == copy).
Source is left in a valid but unspecified (moved-from) state after a successful move.

@param	Dest		Pointer to initialized destination memory
@param	Src			Pointer to source memory (will be moved from)
@param	ArrayDim	Number of elements in the array
```

<a id="sym-1254175"></a>

## UScriptStruct::ClearScriptStruct

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2512 · prototype

```
void UScriptStruct::ClearScriptStruct(void * Dest,int32 ArrayDim=1) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242265)

Комментарий исходника

```
Reinitialize a struct in memory. This may be done by calling the native destructor and then the constructor or individually reinitializing properties

@param	Dest		Pointer to memory to reinitialize
@param	ArrayDim	Number of elements in the array
@param	Stride		Stride of the array, only relevant if there more than one element. If this default (0), then we will pull the size from the struct
```

<a id="sym-1254176"></a>

## UScriptStruct::GetStructTypeHash

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2520 · prototype

```
uint32 UScriptStruct::GetStructTypeHash(const void * Src) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242259)

Комментарий исходника

```
Calls GetTypeHash for native structs, otherwise computes a hash of all struct members

@param Src		Pointer to instance to hash
@return hashed value of Src
```

<a id="sym-1254177"></a>

## UScriptStruct::RecursivelyPreload

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2523 · prototype

```
void UScriptStruct::RecursivelyPreload()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242269)

Комментарий исходника

```
Used by User Defined Structs to preload this struct and any child objects
```

<a id="sym-1254178"></a>

## UScriptStruct::GetCustomGuid

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2526 · prototype

```
FGuid UScriptStruct::GetCustomGuid() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242270)

Комментарий исходника

```
Returns the custom Guid assigned to this struct for User Defined Structs, or an invalid Guid
```

<a id="sym-1254179"></a>

## UScriptStruct::GetStructCPPName

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2529 · prototype

```
FString UScriptStruct::GetStructCPPName(uint32 CPPExportFlags=0) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242271)

Комментарий исходника

```
Returns the (native, c++) name of the struct
```

<a id="sym-1254180"></a>

## UScriptStruct::InitializeDefaultValue

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2535 · prototype

```
void UScriptStruct::InitializeDefaultValue(uint8 * InStructData) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242261)

Комментарий исходника

```
Initializes this structure to its default values
@param InStructData		The memory location to initialize
```

<a id="sym-1254181"></a>

## UScriptStruct::FindInnerPropertyInstance

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2546 · prototype

```
bool UScriptStruct::FindInnerPropertyInstance(FName PropertyName,const void * Data,const FProperty * & OutProp,const void * & OutData) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242262)

Комментарий исходника

```
Provide an FProperty and data pointer when given an FName of a property that this object owns indirectly (ie FInstancedStruct)
@param PropertyName	Name of the property to retrieve
@param Data			Pointer to struct to retrieve property from
@param OutProp		Filled with the found property
@param OutData		Filled with a pointer to the data containing the property.
					Not offset to property instance yet - Call ContainerPtrToValuePtr before use.
@return				whether the property instance was found
```

<a id="sym-1254182"></a>

## UScriptStruct::Visit

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2550 · prototype

```
EPropertyVisitorControlFlow UScriptStruct::Visit(FPropertyVisitorContext & Context,const TFunctionRef<EPropertyVisitorControlFlow (const FPropertyVisitorContext &)> InFunc) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242263)

<a id="sym-1254183"></a>

## UScriptStruct::ResolveVisitedPathInfo

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2551 · prototype

```
void * UScriptStruct::ResolveVisitedPathInfo(void * Data,const FPropertyVisitorInfo & Info) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242264)

<a id="sym-1254184"></a>

## UFunction::GetNativeFunc

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2610 · function

```
UE_FORCEINLINE_HINT FNativeFuncPtr UFunction::GetNativeFunc() const
```

AST · строки 2610–2613

```
2612 Возвращает Func
```

<a id="sym-1254185"></a>

## UFunction::SetNativeFunc

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2620 · function

```
UE_FORCEINLINE_HINT void UFunction::SetNativeFunc(FNativeFuncPtr InFunc)
```

Выполняет присваивание Func из InFunc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2620–2623

```
2622 Записывает в Func значение InFunc
```

<a id="sym-1254186"></a>

## UFunction::Invoke

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2632 · prototype

```
void UFunction::Invoke(UObject * Obj,FFrame & Stack,RESULT_DECL)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242423)

Комментарий исходника

```
Invokes the UFunction on a UObject.

@param Obj    - The object to invoke the function on.
@param Stack  - The parameter stack for the function call.
@param Result - The result of the function.
```

<a id="sym-1254187"></a>

## UFunction::UFunction

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2635 · function

```
UFunction::UFunction(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2635–2638

```
2636 Инициализирует — : Super(ObjectInitializer)
2637 Пустое тело функции.
```

<a id="sym-1254188"></a>

## UFunction::UFunction

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2639 · prototype

```
UFunction::UFunction(const FObjectInitializer & ObjectInitializer,UFunction * InSuperFunction,EFunctionFlags InFunctionFlags=FUNC_None,SIZE_T ParamsSize=0)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242420)

<a id="sym-1254189"></a>

## UFunction::UFunction

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2640 · prototype

```
UFunction::UFunction(UFunction * InSuperFunction,EFunctionFlags InFunctionFlags=FUNC_None,SIZE_T ParamsSize=0)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242421)

<a id="sym-1254190"></a>

## UFunction::UFunction

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2643 · function

```
UFunction::UFunction(UE::CodeGen::ConstInit::FObjectParams ObjectParams,UE::CodeGen::ConstInit::FUFieldParams FieldParams,UE::CodeGen::ConstInit::FStructParams StructParams,UE::CodeGen::ConstInit::FFunctionParams Params)
```

AST · строки 2643–2662

```
2648 Инициализирует — : Super(ObjectParams, FieldParams, StructParams) , FunctionFlags(Params.FunctionFlags) , NumParms(0) , ParmsSize(0) , ReturnValueOffset(0) , RPCId(Params.RPCId) , RPCResponseId(Params.RPCResponseId) , FirstPropertyToInit(nullptr) #if UE_BLUEPRINT_EVENTGRAPH_FASTCALLS , EventGraphFunction(nullptr) , EventGraphCallOffset(INDEX_NONE) #endif , Func(Params.NativeFunction)
2661 Пустое тело функции.
```

<a id="sym-1254191"></a>

## UFunction::InitializeDerivedMembers

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2666 · prototype

```
void UFunction::InitializeDerivedMembers()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242422)

Комментарий исходника

```
Initializes transient members like return value offset
```

<a id="sym-1254192"></a>

## UFunction::Serialize

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2669 · prototype

```
void UFunction::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242424)

Комментарий исходника

```
UObject interface.
```

<a id="sym-1254193"></a>

## UFunction::PostLoad

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2670 · prototype

```
void UFunction::PostLoad()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242425)

<a id="sym-1254194"></a>

## UFunction::Bind

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2673 · prototype

```
void UFunction::Bind()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242427)

Комментарий исходника

```
UField interface.
```

<a id="sym-1254195"></a>

## UFunction::GetInheritanceSuper

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2676 · function

```
UStruct * UFunction::GetInheritanceSuper() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 2676–2676

```
2676 Возвращает nullptr
```

<a id="sym-1254196"></a>

## UFunction::Link

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2677 · prototype

```
void UFunction::Link(FArchive & Ar,bool bRelinkExistingProperties)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242429)

<a id="sym-1254197"></a>

## UFunction::GetSuperFunction

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2680 · prototype

```
UFunction * UFunction::GetSuperFunction() const
```

[Разбор связанной реализации](symbols-1255.md#sym-1254520)

Комментарий исходника

```
Returns parent function if there is one, or null
```

<a id="sym-1254198"></a>

## UFunction::GetReturnProperty

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2683 · prototype

```
FProperty * UFunction::GetReturnProperty() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242426)

Комментарий исходника

```
Returns the return value property if there is one, or null
```

<a id="sym-1254199"></a>

## UFunction::GetOuterUClass

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2686 · function

```
UE_FORCEINLINE_HINT UClass * UFunction::GetOuterUClass() const
```

AST · строки 2686–2694

```
2688 Объявляет — UObject* Outer = GetOuter();
2689 Если (Outer && Outer->IsA<UClass>())
2691   Возвращает reinterpret_cast<UClass*>(Outer)
2693 Возвращает nullptr
```

<a id="sym-1254200"></a>

## UFunction::GetOuterUClassUnchecked

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2697 · function

```
UE_FORCEINLINE_HINT UClass * UFunction::GetOuterUClassUnchecked() const
```

AST · строки 2697–2701

```
2700 Возвращает reinterpret_cast<UClass*>(GetOuter())
```

<a id="sym-1254201"></a>

## UFunction::HasAnyFunctionFlags

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2711 · function

```
UE_FORCEINLINE_HINT bool UFunction::HasAnyFunctionFlags(EFunctionFlags FlagsToCheck) const
```

AST · строки 2711–2714

```
2713 Возвращает (FunctionFlags&FlagsToCheck) != 0 || FlagsToCheck == FUNC_AllFlags
```

<a id="sym-1254202"></a>

## UFunction::HasAllFunctionFlags

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2722 · function

```
UE_FORCEINLINE_HINT bool UFunction::HasAllFunctionFlags(EFunctionFlags FlagsToCheck) const
```

AST · строки 2722–2725

```
2724 Возвращает ((FunctionFlags & FlagsToCheck) == FlagsToCheck)
```

<a id="sym-1254203"></a>

## UFunction::GetDefaultIgnoredSignatureCompatibilityFlags

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2730 · function

```
uint64 UFunction::GetDefaultIgnoredSignatureCompatibilityFlags()
```

AST · строки 2730–2737

```
2733 Объявляет — const uint64 IgnoreFlags = CPF_PersistentInstance | CPF_ExportObject | CPF_InstancedReference | CPF_ContainsInstancedReference | CPF_ComputedFlags | CPF_ConstParm | CPF_UObjectWrapper | CPF_TObjectPtr | CPF_NativeAccessSpecifiers | CPF_AdvancedDisplay | CPF_BlueprintVisible | CPF_BlueprintReadOnly;
2736 Возвращает IgnoreFlags
```

<a id="sym-1254204"></a>

## UFunction::IsSignatureCompatibleWith

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2748 · prototype

```
bool UFunction::IsSignatureCompatibleWith(const UFunction * OtherFunction) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242430)

Комментарий исходника

```
Determines if two functions have an identical signature (note: currently doesn't allow
matches with class parameters that differ only in how derived they are; there is no
directionality to the call)

@param	OtherFunction	Function to compare this function against.

@return	true if function signatures are compatible.
```

<a id="sym-1254205"></a>

## UFunction::IsSignatureCompatibleWith

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2760 · prototype

```
bool UFunction::IsSignatureCompatibleWith(const UFunction * OtherFunction,uint64 IgnoreFlags) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242434)

Комментарий исходника

```
Determines if two functions have an identical signature (note: currently doesn't allow
matches with class parameters that differ only in how derived they are; there is no
directionality to the call)

@param	OtherFunction	Function to compare this function against.
@param   IgnoreFlags     Custom flags to ignore when comparing parameters between the functions.

@return	true if function signatures are compatible.
```

<a id="sym-1254206"></a>

## UDelegateFunction::UDelegateFunction

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2772 · function

```
UDelegateFunction::UDelegateFunction(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2772–2775

```
2773 Инициализирует — : Super(ObjectInitializer)
2774 Пустое тело функции.
```

<a id="sym-1254207"></a>

## UDelegateFunction::UDelegateFunction

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2776 · prototype

```
UDelegateFunction::UDelegateFunction(const FObjectInitializer & ObjectInitializer,UFunction * InSuperFunction,EFunctionFlags InFunctionFlags=FUNC_None,SIZE_T ParamsSize=0)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242491)

<a id="sym-1254208"></a>

## UDelegateFunction::UDelegateFunction

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2777 · prototype

```
UDelegateFunction::UDelegateFunction(UFunction * InSuperFunction,EFunctionFlags InFunctionFlags=FUNC_None,SIZE_T ParamsSize=0)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242492)

<a id="sym-1254209"></a>

## UDelegateFunction::UDelegateFunction

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2780 · function

```
UDelegateFunction::UDelegateFunction(UE::CodeGen::ConstInit::FObjectParams ObjectParams,UE::CodeGen::ConstInit::FUFieldParams FieldParams,UE::CodeGen::ConstInit::FStructParams StructParams,UE::CodeGen::ConstInit::FFunctionParams Params)
```

AST · строки 2780–2788

```
2786 Инициализирует — : Super(ObjectParams, FieldParams, StructParams, Params)
2787 Пустое тело функции.
```

<a id="sym-1254210"></a>

## USparseDelegateFunction::USparseDelegateFunction

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2801 · function

```
USparseDelegateFunction::USparseDelegateFunction(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2801–2804

```
2802 Инициализирует — : Super(ObjectInitializer)
2803 Пустое тело функции.
```

<a id="sym-1254211"></a>

## USparseDelegateFunction::USparseDelegateFunction

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2805 · prototype

```
USparseDelegateFunction::USparseDelegateFunction(const FObjectInitializer & ObjectInitializer,UFunction * InSuperFunction,EFunctionFlags InFunctionFlags=FUNC_None,SIZE_T ParamsSize=0)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242493)

<a id="sym-1254212"></a>

## USparseDelegateFunction::USparseDelegateFunction

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2806 · prototype

```
USparseDelegateFunction::USparseDelegateFunction(UFunction * InSuperFunction,EFunctionFlags InFunctionFlags=FUNC_None,SIZE_T ParamsSize=0)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242494)

<a id="sym-1254213"></a>

## USparseDelegateFunction::USparseDelegateFunction

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2809 · function

```
USparseDelegateFunction::USparseDelegateFunction(UE::CodeGen::ConstInit::FObjectParams ObjectParams,UE::CodeGen::ConstInit::FUFieldParams FieldParams,UE::CodeGen::ConstInit::FStructParams StructParams,UE::CodeGen::ConstInit::FFunctionParams FunctionParams,UE::CodeGen::ConstInit::FSparseDelegateParams Params)
```

AST · строки 2809–2820

```
2816 Инициализирует — : Super(ObjectParams, FieldParams, StructParams, FunctionParams) , CompiledInOwningClassName(Params.SparseOwningClassNameUTF8) , CompiledInDelegateName(Params.SparseDelegateNameUTF8)
2819 Пустое тело функции.
```

<a id="sym-1254214"></a>

## USparseDelegateFunction::Serialize

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2823 · prototype

```
void USparseDelegateFunction::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242495)

<a id="sym-1254215"></a>

## UEnum::UEnum

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2882 · prototype

```
UEnum::UEnum(const FObjectInitializer & ObjectInitialzer)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242932)

<a id="sym-1254216"></a>

## UEnum::UEnum

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2911 · function

```
UEnum::UEnum(UE::CodeGen::ConstInit::FObjectParams ObjectParams,UE::CodeGen::ConstInit::FUFieldParams FieldParams,UE::CodeGen::ConstInit::FEnumParams EnumParams)
```

AST · строки 2911–2928

```
2916 Инициализирует — : Super(ObjectParams, FieldParams) , CppTypeStaticUTF8(EnumParams.CppTypeStaticUTF8) #if WITH_METADATA , CompiledInMetaData(EnumParams.MetaData) #endif , Names(EnumParams.EnumValues.Num(), EnumParams.StaticNamesUTF8.GetData(), EnumParams.EnumValues.GetData()) , CppForm((ECppForm)EnumParams.CppForm) , UnderlyingType((EUnderlyingType)EnumParams.UnderlyingType) , EnumFlags(EnumParams.EnumFlags) , EnumDisplayNameFn(EnumParams.DisplayNameFn)
2927 Вызывает check(EnumParams.StaticNamesUTF8.Num() == EnumParams.EnumValues.Num())
```

<a id="sym-1254217"></a>

## UEnum::GetIndexByValue

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2955 · function

```
int32 UEnum::GetIndexByValue(int64 InValue) const
```

AST · строки 2955–2965

```
2957 Цикл — for (int32 i = 0; i < Names.Num(); ++i)
2959   Если (Names[i].Value == InValue)
2961     Возвращает i
2964 Возвращает INDEX_NONE
```

<a id="sym-1254218"></a>

## UEnum::GetValueByIndex

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2968 · function

```
int64 UEnum::GetValueByIndex(int32 Index) const
```

AST · строки 2968–2972

```
2970 Вызывает check(Names.IsValidIndex(Index))
2971 Возвращает Names[Index].Value
```

<a id="sym-1254219"></a>

## UEnum::GetNameByIndex

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2975 · prototype

```
FName UEnum::GetNameByIndex(int32 Index) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242940)

Комментарий исходника

```
Gets enum name by index in Names array. Returns NAME_None if Index is not valid.
```

<a id="sym-1254220"></a>

## UEnum::GetIndexByName

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2978 · prototype

```
int32 UEnum::GetIndexByName(FName InName,EGetByNameFlags Flags=EGetByNameFlags::None) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242942)

Комментарий исходника

```
Gets index of name in enum, returns INDEX_NONE and optionally errors when name is not found. This is faster than ByNameString if the FName is exact, but will fall back if needed
```

<a id="sym-1254221"></a>

## UEnum::GetNameByValue

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2981 · prototype

```
FName UEnum::GetNameByValue(int64 InValue) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242941)

Комментарий исходника

```
Gets enum name by value. Returns NAME_None if value is not found.
```

<a id="sym-1254222"></a>

## UEnum::GetValueByName

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2984 · prototype

```
int64 UEnum::GetValueByName(FName InName,EGetByNameFlags Flags=EGetByNameFlags::None) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242943)

Комментарий исходника

```
Gets enum value by name, returns INDEX_NONE and optionally errors when name is not found. This is faster than ByNameString if the FName is exact, but will fall back if needed
```

<a id="sym-1254223"></a>

## UEnum::GetValueOrBitfieldFromString

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2987 · prototype

```
int64 UEnum::GetValueOrBitfieldFromString(FStringView InString,EGetByNameFlags LookupFlags=EGetByNameFlags::None) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242944)

Комментарий исходника

```
Gets enum value by name, returns INDEX_NONE and optionally errors when name is not found. This is faster than ByNameString if the FName is exact, but will fall back if needed
```

<a id="sym-1254224"></a>

## UEnum::GetNameStringByIndex

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2990 · prototype

```
FString UEnum::GetNameStringByIndex(int32 InIndex) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242961)

Комментарий исходника

```
Returns the short name at the enum index, returns empty string if invalid
```

<a id="sym-1254225"></a>

## UEnum::GetIndexByNameString

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2993 · prototype

```
int32 UEnum::GetIndexByNameString(const FString & SearchString,EGetByNameFlags Flags=EGetByNameFlags::None) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242977)

Комментарий исходника

```
Gets index of name in enum, returns INDEX_NONE and optionally errors when name is not found. Handles full or short names.
```

<a id="sym-1254226"></a>

## UEnum::GetNameStringByValue

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2996 · prototype

```
FString UEnum::GetNameStringByValue(int64 InValue) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242962)

Комментарий исходника

```
Returns the short name matching the enum Value, returns empty string if invalid
```

<a id="sym-1254227"></a>

## UEnum::GetValueOrBitfieldAsString

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 2999 · prototype

```
FString UEnum::GetValueOrBitfieldAsString(int64 InValue) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242964)

Комментарий исходника

```
If the enumeration is declared as UENUM(Flags), returns a string of the form A | B | C representing set bits A, B, and C. If it is not a bitfield, the result is the same as calling GetNameStringByValue
```

<a id="sym-1254228"></a>

## UEnum::GetValueOrBitfieldAsAuthoredNameString

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3002 · prototype

```
FString UEnum::GetValueOrBitfieldAsAuthoredNameString(int64 InValue) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242966)

Комментарий исходника

```
If the enumeration is declared as UENUM(Flags), returns a string of the form A | B | C representing set bits A, B, and C. If it is not a bitfield, the result is the same as calling GetAuthoredNameStringByValue
```

<a id="sym-1254229"></a>

## UEnum::GetValueOrBitfieldAsDisplayNameText

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3005 · prototype

```
FText UEnum::GetValueOrBitfieldAsDisplayNameText(int64 InValue) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242968)

Комментарий исходника

```
If the enumeration is declared as UENUM(Flags), returns a string of the form A | B | C representing set bits A, B, and C. If it is not a bitfield, the result is the same as calling GetDisplayNameTextByValue
```

<a id="sym-1254230"></a>

## UEnum::FindNameStringByValue

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3008 · prototype

```
bool UEnum::FindNameStringByValue(FString & Out,int64 InValue) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242970)

Комментарий исходника

```
Looks for a name with a given value and returns true and writes the name to Out if one was found
```

<a id="sym-1254231"></a>

## UEnum::GetValueByNameString

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3011 · prototype

```
int64 UEnum::GetValueByNameString(const FString & SearchString,EGetByNameFlags Flags=EGetByNameFlags::None) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242978)

Комментарий исходника

```
Gets enum value by name, returns INDEX_NONE and optionally errors when name is not found. Handles full or short names
```

<a id="sym-1254232"></a>

## UEnum::GetDisplayNameTextByIndex

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3021 · prototype

```
FText UEnum::GetDisplayNameTextByIndex(int32 InIndex) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242971)

Комментарий исходника

```
Finds the localized display name or native display name as a fallback.
If called from a cooked build this will normally return the short name as Metadata is not available.

@param InIndex Index of the enum value to get Display Name for

@return The display name for this object, or an empty text if Index is invalid
```

<a id="sym-1254233"></a>

## UEnum::GetDisplayNameTextByValue

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3024 · prototype

```
FText UEnum::GetDisplayNameTextByValue(int64 InValue) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242972)

Комментарий исходника

```
Version of GetDisplayNameTextByIndex that takes a value instead
```

<a id="sym-1254234"></a>

## UEnum::FindDisplayNameTextByValue

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3027 · prototype

```
bool UEnum::FindDisplayNameTextByValue(FText & Out,int64 InValue) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242973)

Комментарий исходника

```
Looks for a display name with a given value and returns true and writes the name to Out if one was found
```

<a id="sym-1254235"></a>

## UEnum::GetAuthoredNameStringByIndex

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3038 · prototype

```
FString UEnum::GetAuthoredNameStringByIndex(int32 InIndex) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242974)

Комментарий исходника

```
Returns the unlocalized logical name originally assigned to the enum at creation.
By default this is the same as the short name but it is overridden in child classes with different internal name storage.
This name is consistent in cooked and editor builds and is useful for things like external data import/export.

@param InIndex Index of the enum value to get Display Name for

@return The author-specified name, or an empty string if Index is invalid
```

<a id="sym-1254236"></a>

## UEnum::GetAuthoredNameStringByValue

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3041 · prototype

```
FString UEnum::GetAuthoredNameStringByValue(int64 InValue) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242975)

Комментарий исходника

```
Version of GetAuthoredNameByIndex that takes a value instead
```

<a id="sym-1254237"></a>

## UEnum::FindAuthoredNameStringByValue

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3044 · prototype

```
bool UEnum::FindAuthoredNameStringByValue(FString & Out,int64 InValue) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242976)

Комментарий исходника

```
Looks for a display name with a given value and returns true and writes the unlocalized logical name to Out if one was found
```

<a id="sym-1254238"></a>

## UEnum::GetMaxEnumValue

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3047 · prototype

```
int64 UEnum::GetMaxEnumValue() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242948)

Комментарий исходника

```
Gets max value of Enum. Defaults to zero if there are no entries.
```

<a id="sym-1254239"></a>

## UEnum::IsValidEnumValue

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3050 · prototype

```
bool UEnum::IsValidEnumValue(int64 InValue) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242949)

Комментарий исходника

```
Checks if enum has entry with given value. Includes autogenerated _MAX entry.
```

<a id="sym-1254240"></a>

## UEnum::IsValidEnumValueOrBitfield

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3053 · prototype

```
bool UEnum::IsValidEnumValueOrBitfield(int64 InValue) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242950)

Комментарий исходника

```
Checks if enum has entry with given value, or combination of flag values. If the enum is not a bitfield, this is equivalent to IsValidEnumValue.
```

<a id="sym-1254241"></a>

## UEnum::IsValidEnumName

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3056 · prototype

```
bool UEnum::IsValidEnumName(FName InName) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242951)

Комментарий исходника

```
Checks if enum has entry with given name. Includes autogenerated _MAX entry.
```

<a id="sym-1254242"></a>

## UEnum::RemoveNamesFromPrimaryList

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3059 · prototype

```
void UEnum::RemoveNamesFromPrimaryList()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242953)

Комментарий исходника

```
Removes the Names in this enum from the primary AllEnumNames list
```

<a id="sym-1254243"></a>

## UEnum::ResolveEnumerator

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3062 · prototype

```
int64 UEnum::ResolveEnumerator(FArchive & Ar,int64 EnumeratorIndex) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242938)

Комментарий исходника

```
Try to update an out-of-date enum index after an enum changes at runtime
```

<a id="sym-1254244"></a>

## UEnum::SetEnumDisplayNameFn

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3065 · function

```
void UEnum::SetEnumDisplayNameFn(FEnumDisplayNameFn InEnumDisplayNameFn)
```

Выполняет присваивание EnumDisplayNameFn из InEnumDisplayNameFn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3065–3068

```
3067 Записывает в EnumDisplayNameFn значение InEnumDisplayNameFn
```

<a id="sym-1254245"></a>

## UEnum::GetCppForm

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3075 · function

```
ECppForm UEnum::GetCppForm() const
```

AST · строки 3075–3078

```
3077 Возвращает CppForm
```

<a id="sym-1254246"></a>

## UEnum::GetUnderlyingType

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3084 · function

```
EUnderlyingType UEnum::GetUnderlyingType() const
```

AST · строки 3084–3087

```
3086 Возвращает UnderlyingType
```

<a id="sym-1254247"></a>

## UEnum::SetEnumFlags

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3089 · function

```
void UEnum::SetEnumFlags(EEnumFlags FlagsToSet)
```

AST · строки 3089–3092

```
3091 Обновляет EnumFlags операцией |= с FlagsToSet
```

<a id="sym-1254248"></a>

## UEnum::HasAnyEnumFlags

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3094 · function

```
bool UEnum::HasAnyEnumFlags(EEnumFlags InFlags) const
```

Возвращает результат EnumHasAnyFlags с аргументами EnumFlags, InFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3094–3097

```
3096 Возвращает EnumHasAnyFlags(EnumFlags, InFlags)
```

<a id="sym-1254249"></a>

## UEnum::IsFullEnumName

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3105 · function

```
bool UEnum::IsFullEnumName(const TCHAR * InEnumName)
```

AST · строки 3105–3108

```
3107 Возвращает !!FCString::Strstr(InEnumName, TEXT("::"))
```

<a id="sym-1254250"></a>

## UEnum::GenerateFullEnumName

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3116 · prototype

```
FString UEnum::GenerateFullEnumName(const TCHAR * InEnumName) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242939)

Комментарий исходника

```
Generates full name including EnumName:: given enum name.

@param InEnumName Enum name.
@return Full enum name.
```

<a id="sym-1254251"></a>

## UEnum::LookupEnumName

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3126 · prototype

```
int64 UEnum::LookupEnumName(FName PackageName,FName TestName,EFindFirstObjectOptions Options=EFindFirstObjectOptions::None,UEnum ** OutFoundEnum=nullptr)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242956)

Комментарий исходника

```
Searches the list of all enum value names for the specified name
@param PackageName Package where the enum was defined (/Script/ModuleName or uasset package name in case of script defined enums). If an empty (None) name is specified the function will look through all enums to find a match
@param TestName Fully qualified enum value name (EEnumName::ValueName)
@Param Options Optional options that may limit search results or define ambiguous search result behavior
@param OutFoundEnum Optional address of a variable where the resulting UEnum object should be stored
@return The value the specified name represents if found, otherwise INDEX_NONE
```

<a id="sym-1254252"></a>

## UEnum::LookupEnumNameSlow

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3136 · prototype

```
int64 UEnum::LookupEnumNameSlow(FName PackageName,const TCHAR * InTestShortName,EFindFirstObjectOptions Options=EFindFirstObjectOptions::None,UEnum ** OutFoundEnum=nullptr)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242958)

Комментарий исходника

```
Searches the list of all enum value names for the specified name
@param PackageName Package where the enum was defined (/Script/ModuleName or uasset package name in case of script defined enums). If an empty (None) name is specified the function will look through all native enums to find a match
@param InTestShortName Fully qualified or short enum value name (EEnumName::ValueName or ValueName)
@Param Options Optional Options that may limit search results or define ambiguous search result behavior
@param OutFoundEnum Optional address of a variable where the resulting UEnum object should be stored
@return The value the specified name represents if found, otherwise INDEX_NONE
```

<a id="sym-1254253"></a>

## UEnum::ParseEnum

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3142 · prototype

```
int64 UEnum::ParseEnum(const TCHAR * & Str)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242988)

Комментарий исходника

```
parses the passed in string for a name, then searches for that name in any Enum (in any package)
@param Str	pointer to string to parse; if we successfully find an enum, this pointer is advanced past the name found
@return index of the value the parsed enum name matches, or INDEX_NONE if no matches
```

<a id="sym-1254254"></a>

## UEnum::ContainsExistingMax

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3149 · prototype

```
bool UEnum::ContainsExistingMax() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242979)

Комментарий исходника

```
Tests if the enum contains a MAX value

@return	true if the enum contains a MAX enum, false otherwise.
```

<a id="sym-1254255"></a>

## UEnum::SetEnums

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3166 · prototype

```
bool UEnum::SetEnums(TArray<TPair<FName,int64>> & InNames,ECppForm InCppForm,EUnderlyingType InUnderlyingType,EEnumFlags InFlags,EAddMaxKeyIfMissing AddMaxKeyIfMissing)
```

Комментарий исходника

```
Sets the array of enums.

@param InNames List of enum names.
@param InCppForm The form of enum.
@param InUnderlyingType The underlying type of enum.
@param AddMaxKeyIfMissing Should a default Max item be added.
@return	true unless the MAX enum already exists and isn't the last enum.
```

<a id="sym-1254256"></a>

## UEnum::SetEnums

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3169 · prototype

```
bool UEnum::SetEnums(TArray<TPair<FName,int64>> & InNames,ECppForm InCppForm,EEnumFlags InFlags=EEnumFlags::None,bool bAddMaxKeyIfMissing=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1254257"></a>

## UEnum::InitializeNames

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3177 · prototype

```
void UEnum::InitializeNames()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242980)

Комментарий исходника

```
Creates the array of enum names & values from compiled-in data.

@param bAddMaxKeyIfMissing
```

<a id="sym-1254258"></a>

## UEnum::NumEnums

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3183 · function

```
int32 UEnum::NumEnums() const
```

Возвращает результат Names.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3183–3186

```
3185 Возвращает Names.Num()
```

<a id="sym-1254259"></a>

## UEnum::GenerateEnumPrefix

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3194 · prototype

```
FString UEnum::GenerateEnumPrefix() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242960)

Комментарий исходника

```
Find the longest common prefix of all items in the enumeration.

@return	the longest common prefix between all items in the enum.  If a common prefix
		cannot be found, returns the full name of the enum.
```

<a id="sym-1254260"></a>

## UEnum::GenerateEnumPrefix

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3202 · prototype

```
FString UEnum::GenerateEnumPrefix(const TArray<TPair<FName,int64>> & InNames,FName InEnumName)
```

Комментарий исходника

```
@brief Find the longest common prefix of all enum names in the provided list.

@return	the longest common prefix between all items in the enum.  If a common prefix
		cannot be found, returns the full name of the enum.
```

<a id="sym-1254261"></a>

## UEnum::GetToolTipTextByIndex

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3212 · prototype

```
FText UEnum::GetToolTipTextByIndex(int32 NameIndex) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242983)

Комментарий исходника

```
Finds the localized tooltip or native tooltip as a fallback.

@param NameIndex Index of the enum value to get tooltip for

@return The tooltip for this object.
```

<a id="sym-1254262"></a>

## UEnum::HasMetaData

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3224 · prototype

```
bool UEnum::HasMetaData(const TCHAR * Key,int32 NameIndex=INDEX_NONE) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242984)

Комментарий исходника

```
Wrapper method for easily determining whether this enum has metadata associated with it.

@param	Key			the metadata tag to check for
@param	NameIndex	if specified, will search for metadata linked to a specified value in this enum; otherwise, searches for metadata for the enum itself

@return true if the specified key exists in the list of metadata for this enum, even if the value of that key is empty
```

<a id="sym-1254263"></a>

## UEnum::GetMetaData

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3235 · prototype

```
FString UEnum::GetMetaData(const TCHAR * Key,int32 NameIndex=INDEX_NONE,bool bAllowRemap=true) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242985)

Комментарий исходника

```
Return the metadata value associated with the specified key.

@param	Key			the metadata tag to find the value for
@param	NameIndex	if specified, will search the metadata linked for that enum value; otherwise, searches the metadata for the enum itself
@param	bAllowRemap	if true, the returned value may be remapped from a .ini if the value starts with ini: Pass false when you need the exact string, including any ini:

@return	the value for the key specified, or an empty string if the key wasn't found or had no value.
```

<a id="sym-1254264"></a>

## UEnum::SetMetaData

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3245 · prototype

```
void UEnum::SetMetaData(const TCHAR * Key,const TCHAR * InValue,int32 NameIndex=INDEX_NONE) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242986)

Комментарий исходника

```
Set the metadata value associated with the specified key.

@param	Key			the metadata tag to find the value for
@param	NameIndex	if specified, will search the metadata linked for that enum value; otherwise, searches the metadata for the enum itself
@param	InValue		Value of the metadata for the key
```

<a id="sym-1254265"></a>

## UEnum::RemoveMetaData

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3254 · prototype

```
void UEnum::RemoveMetaData(const TCHAR * Key,int32 NameIndex=INDEX_NONE) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242987)

Комментарий исходника

```
Remove given key meta data

@param	Key			the metadata tag to find the value for
@param	NameIndex	if specified, will search the metadata linked for that enum value; otherwise, searches the metadata for the enum itself
```

<a id="sym-1254266"></a>

## UEnum::GetValueAsString

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3264 · function

```
FString UEnum::GetValueAsString(const TCHAR * EnumPath,const T EnumeratorValue)
```

AST · строки 3264–3269

```
3267 Операция — static_assert(TIsEnum<T>::Value, "Should only call this with enum types");
3268 Возвращает GetValueAsString_Internal(EnumPath, (int64)EnumeratorValue)
```

<a id="sym-1254267"></a>

## UEnum::GetValueAsString

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3272 · function

```
UE_FORCEINLINE_HINT FString UEnum::GetValueAsString(const TCHAR * EnumPath,const TEnumAsByte<T> EnumeratorValue)
```

AST · строки 3272–3275

```
3274 Возвращает GetValueAsString_Internal(EnumPath, (int64)EnumeratorValue.GetValue())
```

<a id="sym-1254268"></a>

## UEnum::GetValueAsString

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3278 · function

```
UE_FORCEINLINE_HINT void UEnum::GetValueAsString(const TCHAR * EnumPath,const T EnumeratorValue,FString & out_StringValue)
```

AST · строки 3278–3281

```
3280 Записывает в out_StringValue значение GetValueAsString( EnumPath, EnumeratorValue )
```

<a id="sym-1254269"></a>

## UEnum::GetValueOrBitfieldAsString

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3284 · function

```
FString UEnum::GetValueOrBitfieldAsString(const TCHAR * EnumPath,const T EnumeratorValue)
```

AST · строки 3284–3289

```
3287 Операция — static_assert(TIsEnum<T>::Value, "Should only call this with enum types");
3288 Возвращает GetValueOrBitfieldAsString_Internal(EnumPath, (int64)EnumeratorValue)
```

<a id="sym-1254270"></a>

## UEnum::GetValueOrBitfieldAsString

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3292 · function

```
UE_FORCEINLINE_HINT FString UEnum::GetValueOrBitfieldAsString(const TCHAR * EnumPath,const TEnumAsByte<T> EnumeratorValue)
```

AST · строки 3292–3295

```
3294 Возвращает GetValueOrBitfieldAsString_Internal(EnumPath, (int64)EnumeratorValue.GetValue())
```

<a id="sym-1254271"></a>

## UEnum::GetValueOrBitfieldAsString

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3298 · function

```
UE_FORCEINLINE_HINT void UEnum::GetValueOrBitfieldAsString(const TCHAR * EnumPath,const T EnumeratorValue,FString & out_StringValue)
```

AST · строки 3298–3301

```
3300 Записывает в out_StringValue значение GetValueOrBitfieldAsString( EnumPath, EnumeratorValue )
```

<a id="sym-1254272"></a>

## UEnum::GetDisplayValueAsText

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3309 · function

```
FText UEnum::GetDisplayValueAsText(const TCHAR * EnumPath,const T EnumeratorValue)
```

AST · строки 3309–3314

```
3312 Операция — static_assert(TIsEnum<T>::Value, "Should only call this with enum types");
3313 Возвращает GetDisplayValueAsText_Internal(EnumPath, (int64)EnumeratorValue)
```

<a id="sym-1254273"></a>

## UEnum::GetDisplayValueAsText

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3317 · function

```
UE_FORCEINLINE_HINT FText UEnum::GetDisplayValueAsText(const TCHAR * EnumPath,const TEnumAsByte<T> EnumeratorValue)
```

AST · строки 3317–3320

```
3319 Возвращает GetDisplayValueAsText_Internal(EnumPath, (int64)EnumeratorValue.GetValue())
```

<a id="sym-1254274"></a>

## UEnum::GetDisplayValueAsText

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3323 · function

```
UE_FORCEINLINE_HINT void UEnum::GetDisplayValueAsText(const TCHAR * EnumPath,const T EnumeratorValue,FText & out_TextValue)
```

AST · строки 3323–3326

```
3325 Записывает в out_TextValue значение GetDisplayValueAsText( EnumPath, EnumeratorValue)
```

<a id="sym-1254275"></a>

## UEnum::GetValueAsName

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3334 · function

```
FName UEnum::GetValueAsName(const EnumType EnumeratorValue)
```

AST · строки 3334–3341

```
3337 Операция — static_assert(TIsEnum<EnumType>::Value, "Should only call this with enum types");
3338 Объявляет — UEnum* EnumClass = StaticEnum<EnumType>();
3339 Вызывает check(EnumClass != nullptr)
3340 Возвращает EnumClass->GetNameByValue((int64)EnumeratorValue)
```

<a id="sym-1254276"></a>

## UEnum::GetValueAsName

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3344 · function

```
UE_FORCEINLINE_HINT FName UEnum::GetValueAsName(const TEnumAsByte<EnumType> EnumeratorValue)
```

AST · строки 3344–3347

```
3346 Возвращает GetValueAsName(EnumeratorValue.GetValue())
```

<a id="sym-1254277"></a>

## UEnum::GetValueAsName

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3350 · function

```
UE_FORCEINLINE_HINT void UEnum::GetValueAsName(const EnumType EnumeratorValue,FName & out_NameValue)
```

AST · строки 3350–3353

```
3352 Записывает в out_NameValue значение GetValueAsName(EnumeratorValue)
```

<a id="sym-1254278"></a>

## UEnum::GetValueAsString

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3361 · function

```
FString UEnum::GetValueAsString(const EnumType EnumeratorValue)
```

AST · строки 3361–3366

```
3364 Операция — static_assert(TIsEnum<EnumType>::Value, "Should only call this with enum types");
3365 Возвращает GetValueAsName(EnumeratorValue).ToString()
```

<a id="sym-1254279"></a>

## UEnum::GetValueAsString

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3369 · function

```
UE_FORCEINLINE_HINT FString UEnum::GetValueAsString(const TEnumAsByte<EnumType> EnumeratorValue)
```

AST · строки 3369–3372

```
3371 Возвращает GetValueAsString(EnumeratorValue.GetValue())
```

<a id="sym-1254280"></a>

## UEnum::GetValueAsString

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3375 · function

```
UE_FORCEINLINE_HINT void UEnum::GetValueAsString(const EnumType EnumeratorValue,FString & out_StringValue)
```

AST · строки 3375–3378

```
3377 Записывает в out_StringValue значение GetValueAsString(EnumeratorValue )
```

<a id="sym-1254281"></a>

## UEnum::GetValueOrBitfieldAsString

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3389 · function

```
FString UEnum::GetValueOrBitfieldAsString(const EnumType EnumeratorValue)
```

AST · строки 3389–3396

```
3392 Операция — static_assert(TIsEnum<EnumType>::Value, "Should only call this with enum types");
3393 Объявляет — UEnum* EnumClass = StaticEnum<EnumType>();
3394 Вызывает check(EnumClass != nullptr)
3395 Возвращает EnumClass->GetValueOrBitfieldAsString((int64)EnumeratorValue)
```

<a id="sym-1254282"></a>

## UEnum::GetValueOrBitfieldAsString

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3404 · function

```
UE_FORCEINLINE_HINT FString UEnum::GetValueOrBitfieldAsString(const TEnumAsByte<EnumType> EnumeratorValue)
```

AST · строки 3404–3407

```
3406 Возвращает GetValueOrBitfieldAsString(EnumeratorValue.GetValue())
```

<a id="sym-1254283"></a>

## UEnum::GetValueOrBitfieldAsString

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3414 · function

```
FString UEnum::GetValueOrBitfieldAsString(const IntegralType EnumeratorValue)
```

AST · строки 3414–3421

```
3417 Операция — static_assert(TIsEnum<EnumType>::Value, "Should only call this with enum types");
3418 Объявляет — UEnum* EnumClass = StaticEnum<EnumType>();
3419 Вызывает check(EnumClass != nullptr)
3420 Возвращает EnumClass->GetValueOrBitfieldAsString((int64)EnumeratorValue)
```

<a id="sym-1254284"></a>

## UEnum::GetValueOrBitfieldAsString

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3424 · function

```
UE_FORCEINLINE_HINT void UEnum::GetValueOrBitfieldAsString(const EnumType EnumeratorValue,FString & out_StringValue)
```

AST · строки 3424–3427

```
3426 Записывает в out_StringValue значение GetValueOrBitfieldAsString(EnumeratorValue)
```

<a id="sym-1254285"></a>

## UEnum::GetValueOrBitfieldAsString

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3434 · function

```
UE_FORCEINLINE_HINT void UEnum::GetValueOrBitfieldAsString(const IntegralType EnumeratorValue,FString & out_StringValue)
```

AST · строки 3434–3437

```
3436 Записывает в out_StringValue значение GetValueOrBitfieldAsString<EnumType>(EnumeratorValue)
```

<a id="sym-1254286"></a>

## UEnum::GetDisplayValueAsText

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3445 · function

```
FText UEnum::GetDisplayValueAsText(const EnumType EnumeratorValue)
```

AST · строки 3445–3452

```
3448 Операция — static_assert(TIsEnum<EnumType>::Value, "Should only call this with enum types");
3449 Объявляет — UEnum* EnumClass = StaticEnum<EnumType>();
3450 Вызывает check(EnumClass != nullptr)
3451 Возвращает EnumClass->GetDisplayNameTextByValue((int64)EnumeratorValue)
```

<a id="sym-1254287"></a>

## UEnum::GetDisplayValueAsText

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3455 · function

```
UE_FORCEINLINE_HINT FText UEnum::GetDisplayValueAsText(const TEnumAsByte<EnumType> EnumeratorValue)
```

AST · строки 3455–3458

```
3457 Возвращает GetDisplayValueAsText(EnumeratorValue.GetValue())
```

<a id="sym-1254288"></a>

## UEnum::GetDisplayValueAsText

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3461 · function

```
UE_FORCEINLINE_HINT void UEnum::GetDisplayValueAsText(const EnumType EnumeratorValue,FText & out_TextValue)
```

AST · строки 3461–3464

```
3463 Записывает в out_TextValue значение GetDisplayValueAsText(EnumeratorValue)
```

<a id="sym-1254289"></a>

## UEnum::Serialize

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3467 · prototype

```
void UEnum::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242934)

Комментарий исходника

```
UObject interface.
```

<a id="sym-1254290"></a>

## UEnum::BeginDestroy

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3468 · prototype

```
void UEnum::BeginDestroy()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242935)

<a id="sym-1254291"></a>

## UEnum::~UEnum

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3471 · prototype

```
UEnum::~UEnum()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242933)

<a id="sym-1254292"></a>

## UEnum::CalculateMaxEnumValue

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3474 · function

```
int64 UEnum::CalculateMaxEnumValue(std::initializer_list<int64> Values,EEnumFlags InFlags)
```

AST · строки 3474–3490

```
3476 Вызывает check(Values.size() != 0)
3477 Если (EnumHasAllFlags(InFlags, EEnumFlags::Flags))
3479   Объявляет — int64 CombinedFlags = 0;
3480   Перебор — for (int64 Val : Values)
3482     Если (FMath::IsPowerOfTwo(Val))
3484       Обновляет CombinedFlags операцией |= с Val
3487   Возвращает 1 + CombinedFlags
3489 Возвращает 1 + *Algo::MaxElement(Values)
```

<a id="sym-1254293"></a>

## UEnum::FNameData::DeleteNames

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3520 · prototype

```
void UEnum::FNameData::DeleteNames()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242919)

<a id="sym-1254294"></a>

## UEnum::FNameData::DeleteValues

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3521 · prototype

```
void UEnum::FNameData::DeleteValues()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242920)

<a id="sym-1254295"></a>

## UEnum::FNameData::AllocateNames

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3523 · prototype

```
FName * UEnum::FNameData::AllocateNames(int32 InNum)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242921)

<a id="sym-1254296"></a>

## UEnum::FNameData::AllocateValues

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3524 · prototype

```
int64 * UEnum::FNameData::AllocateValues(int32 InNum)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242922)

<a id="sym-1254297"></a>

## UEnum::FNameData::UE_NONCOPYABLE

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3527 · prototype

```
UEnum::FNameData::UE_NONCOPYABLE(FNameData)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1254298"></a>

## UEnum::FNameData::FNameData

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3530 · function

```
UEnum::FNameData::FNameData(int32 InNum,const UTF8CHAR * const * InStaticNamesUTF8,const int64 * InValues)
```

AST · строки 3530–3535

```
3531 Инициализирует — : StaticNamesUTF8(InStaticNamesUTF8) , StaticValues(InValues) , NumValues(InNum)
3534 Пустое тело функции.
```

<a id="sym-1254299"></a>

## UEnum::FNameData::~FNameData

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3537 · prototype

```
UEnum::FNameData::~FNameData()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242918)

<a id="sym-1254300"></a>

## UEnum::FNameData::Num

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3539 · function

```
int32 UEnum::FNameData::Num() const
```

AST · строки 3539–3542

```
3541 Возвращает NumValues
```

<a id="sym-1254301"></a>

## UEnum::FNameData::IsValidIndex

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3544 · function

```
bool UEnum::FNameData::IsValidIndex(int32 Index) const
```

AST · строки 3544–3547

```
3546 Возвращает Index >= 0 && Index < NumValues
```

<a id="sym-1254302"></a>

## UEnum::FNameData::operator []

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3549 · function

```
TPair<FName,int64> UEnum::FNameData::operator [](int32 Index) const
```

AST · строки 3549–3553

```
3551 Вызывает check(IsValidIndex(Index))
3552 Возвращает { GetNames()[Index], GetValues()[Index] }
```

<a id="sym-1254303"></a>

## UEnum::FNameData::InitializeFromCompiledInData

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3557 · prototype

```
void UEnum::FNameData::InitializeFromCompiledInData()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242924)

Комментарий исходника

```
Initialize from constinit data
```

<a id="sym-1254304"></a>

## UEnum::FNameData::Initialize

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3560 · prototype

```
void UEnum::FNameData::Initialize(const TArray<FName> & InNames)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242925)

Комментарий исходника

```
Initialize from legacy serialization of names without values
```

<a id="sym-1254305"></a>

## UEnum::FNameData::Initialize

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3562 · prototype

```
void UEnum::FNameData::Initialize(const TArray<TPair<FName,uint8>> & InNames)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242926)

Комментарий исходника

```
Initialize from legacy serialization of names with byte values
```

<a id="sym-1254306"></a>

## UEnum::FNameData::Initialize

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3564 · prototype

```
void UEnum::FNameData::Initialize(const TArray<TPair<FName,int64>> & InNames)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242927)

Комментарий исходника

```
Initialize from names and int64 values
```

<a id="sym-1254307"></a>

## UEnum::FNameData::InitializeWithPlaceholder

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3566 · prototype

```
void UEnum::FNameData::InitializeWithPlaceholder(const TArray<TPair<FName,int64>> & InNames,int64 MaxValue)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242928)

Комментарий исходника

```
Initialize from names and int64 values with a placeholder to generate a max element
```

<a id="sym-1254308"></a>

## UEnum::FNameData::MakeValuesSequentialFromZero

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3568 · prototype

```
void UEnum::FNameData::MakeValuesSequentialFromZero()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242929)

Комментарий исходника

```
If necessary, replace values with sequential values counting up from zero
```

<a id="sym-1254309"></a>

## UEnum::FNameData::Empty

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3570 · prototype

```
void UEnum::FNameData::Empty()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242923)

Комментарий исходника

```
Deallocate arrays - ConstInit objects should not delete the values as they are a static array created by UHT.
```

<a id="sym-1254310"></a>

## UEnum::FNameData::UsePlaceholder

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3572 · prototype

```
void UEnum::FNameData::UsePlaceholder(FName InName,int64 InValue)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242930)

<a id="sym-1254311"></a>

## UEnum::FNameData::DiscardPlaceholder

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3573 · prototype

```
void UEnum::FNameData::DiscardPlaceholder()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242931)

<a id="sym-1254312"></a>

## UEnum::FNameData::GetMutableNames

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3576 · function

```
TArrayView<FName> UEnum::FNameData::GetMutableNames()
```

AST · строки 3576–3580

```
3578 Вызывает checkfSlow(!TaggedNames || !!(TaggedNames & TagDynamic), TEXT("This function should only be used after compiled-in enums have copied their static string names into FNames"))
3579 Возвращает MakeArrayView(reinterpret_cast<FName*>(TaggedNames & MaskPointer), NumValues)
```

<a id="sym-1254313"></a>

## UEnum::FNameData::GetNames

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3583 · function

```
TConstArrayView<FName> UEnum::FNameData::GetNames() const
```

AST · строки 3583–3587

```
3585 Вызывает checkfSlow(!TaggedNames || !!(TaggedNames & TagDynamic), TEXT("This function should only be used after compiled-in enums have copied their static string names into FNames"))
3586 Возвращает MakeConstArrayView(reinterpret_cast<const FName*>(TaggedNames & MaskPointer), NumValues)
```

<a id="sym-1254314"></a>

## UEnum::FNameData::GetValues

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3590 · function

```
TConstArrayView<int64> UEnum::FNameData::GetValues() const
```

AST · строки 3590–3593

```
3592 Возвращает MakeConstArrayView(reinterpret_cast<int64*>(TaggedValues & MaskPointer), NumValues)
```

<a id="sym-1254315"></a>

## UEnum::FNameData::FIterator::operator ++

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3601 · function

```
void UEnum::FNameData::FIterator::operator ++()
```

AST · строки 3601–3604

```
3603 Операция — ++Index
```

<a id="sym-1254316"></a>

## UEnum::FNameData::FIterator::operator ==

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3606 · function

```
bool UEnum::FNameData::FIterator::operator ==(FIteratorEnd) const
```

Результат определяет оператор >= для левого операнда Index и правого операнда Num.

AST · строки 3606–3609

```
3608 Возвращает Index >= Num
```

<a id="sym-1254317"></a>

## UEnum::FNameData::FIterator::operator !=

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3612 · function

```
bool UEnum::FNameData::FIterator::operator !=(FIteratorEnd) const
```

Результат определяет оператор < для левого операнда Index и правого операнда Num.

AST · строки 3612–3615

```
3614 Возвращает Index < Num
```

<a id="sym-1254318"></a>

## UEnum::FNameData::FIterator::operator *

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3618 · function

```
TPair<FName,int64> UEnum::FNameData::FIterator::operator *() const
```

AST · строки 3618–3621

```
3620 Возвращает { Names[Index], Values[Index] }
```

<a id="sym-1254319"></a>

## UEnum::FNameData::begin

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3629 · function

```
FIterator UEnum::FNameData::begin() const
```

AST · строки 3629–3636

```
3631 Возвращает FIterator{ .Num = Num(), .Names = reinterpret_cast<FName*>(TaggedNames & MaskPointer), .Values = reinterpret_cast<int64*>(TaggedValues & MaskPointer) }
```

<a id="sym-1254320"></a>

## UEnum::FNameData::end

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3637 · function

```
FIteratorEnd UEnum::FNameData::end() const
```

Возвращает результат FIteratorEnd без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3637–3640

```
3639 Возвращает FIteratorEnd()
```

<a id="sym-1254321"></a>

## UEnum::AddNamesToPrimaryList

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3671 · prototype

```
void UEnum::AddNamesToPrimaryList()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242952)

Комментарий исходника

```
adds the Names in this enum to the primary AllEnumNames list
```

<a id="sym-1254322"></a>

## UEnum::GetMaxEnumValue

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3674 · prototype

```
int64 UEnum::GetMaxEnumValue(const TArray<TPair<FName,int64>> & InNames,EEnumFlags InFlags)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242947)

Комментарий исходника

```
Gets max value of Enum. Defaults to zero if there are no entries. Static version to calculate during construction.
```

<a id="sym-1254323"></a>

## UEnum::LookupAllEnumNamesWithOptions

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3685 · prototype

```
UEnum * UEnum::LookupAllEnumNamesWithOptions(FName PackageName,EFindFirstObjectOptions Options,TFunctionRef<bool (FName)> CompareNameFunction)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242954)

Комментарий исходника

```
Searches the list of all enum value names and returns a UEnum object that contains an enum value name matching the provided comparison function criteria
@param PackageName Package where the enum was defined (/Script/ModuleName or uasset package name in case of script defined enums). If an empty (None) name is specified the function will look through all native enums to find a match
@Param Options Options that may limit search results or define ambiguous search result behavior
@param CompareNameFunction Functions used to compare the existing enum value names with the one that should be found
@return UEnum object if a matching enum value name was found otherwise nullptr
```

<a id="sym-1254324"></a>

## UEnum::GetValueAsString_Internal

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3687 · function

```
FString UEnum::GetValueAsString_Internal(const TCHAR * EnumPath,const int64 EnumeratorValue)
```

AST · строки 3687–3692

```
3689 Объявляет — UEnum* EnumClass = FindObject<UEnum>( nullptr, EnumPath );
3690 Вызывает UE_CLOGF( !EnumClass, LogClass, Fatal, "Couldn't find enum '%ls'", EnumPath )
3691 Возвращает EnumClass->GetNameStringByValue(EnumeratorValue)
```

<a id="sym-1254325"></a>

## UEnum::GetValueOrBitfieldAsString_Internal

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3694 · function

```
FString UEnum::GetValueOrBitfieldAsString_Internal(const TCHAR * EnumPath,const int64 EnumeratorValue)
```

AST · строки 3694–3699

```
3696 Объявляет — UEnum* EnumClass = FindObject<UEnum>(nullptr, EnumPath);
3697 Вызывает UE_CLOGF(!EnumClass, LogClass, Fatal, "Couldn't find enum '%ls'", EnumPath)
3698 Возвращает EnumClass->GetValueOrBitfieldAsString(EnumeratorValue)
```

<a id="sym-1254326"></a>

## UEnum::GetDisplayValueAsText_Internal

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3701 · function

```
FText UEnum::GetDisplayValueAsText_Internal(const TCHAR * EnumPath,const int64 EnumeratorValue)
```

AST · строки 3701–3706

```
3703 Объявляет — UEnum* EnumClass = FindObject<UEnum>(nullptr, EnumPath);
3704 Вызывает UE_CLOGF(!EnumClass, LogClass, Fatal, "Couldn't find enum '%ls'", EnumPath)
3705 Возвращает EnumClass->GetDisplayNameTextByValue(EnumeratorValue)
```

<a id="sym-1254327"></a>

## UEnum::RenameNamesAfterDuplication

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3719 · prototype

```
void UEnum::RenameNamesAfterDuplication()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242937)

Комментарий исходника

```
Renames enum values to use duplicated enum name instead of base one, e.g.:

MyEnum::MyVal
MyEnum::MyEnum_MAX

becomes

MyDuplicatedEnum::MyVal
MyDuplicatedEnum::MyDuplicatedEnum_MAX
```

<a id="sym-1254328"></a>

## UEnum::GetBaseEnumNameOnDuplication

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3722 · prototype

```
FString UEnum::GetBaseEnumNameOnDuplication() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242936)

Комментарий исходника

```
Gets name of enum "this" is duplicate of. If we're not duplicating, just returns "this" name.
```

<a id="sym-1254329"></a>

## ICppClassTypeInfo::IsAbstract

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3754 · prototype

```
bool ICppClassTypeInfo::IsAbstract() const
```

Явное объявление · строки 3754–3754

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1254330"></a>

## FCppClassTypeInfo::FCppClassTypeInfo

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3767 · function

```
FCppClassTypeInfo::FCppClassTypeInfo(const FCppClassTypeInfoStatic * InInfo)
```

AST · строки 3767–3770

```
3768 Инициализирует — : Info(InInfo)
3769 Пустое тело функции.
```

<a id="sym-1254331"></a>

## FCppClassTypeInfo::FCppClassTypeInfo

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3773 · prototype

```
FCppClassTypeInfo::FCppClassTypeInfo(const FCppClassTypeInfo &)
```

Явное объявление · строки 3773–3773

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1254332"></a>

## FCppClassTypeInfo::operator =

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3774 · prototype

```
FCppClassTypeInfo & FCppClassTypeInfo::operator =(const FCppClassTypeInfo &)
```

Явное объявление · строки 3774–3774

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1254333"></a>

## FCppClassTypeInfo::IsAbstract

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3777 · function

```
bool FCppClassTypeInfo::IsAbstract() const
```

AST · строки 3777–3780

```
3779 Возвращает Info->bIsAbstract
```

<a id="sym-1254334"></a>

## FImplementedInterface::FImplementedInterface

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3797 · function

```
FImplementedInterface::FImplementedInterface()
```

AST · строки 3797–3801

```
3798 Инициализирует — : Class(nullptr) , PointerOffset(0) , bImplementedByK2(false)
3801 Пустое тело функции.
```

<a id="sym-1254335"></a>

## FImplementedInterface::FImplementedInterface

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3802 · function

```
FImplementedInterface::FImplementedInterface(UClass * InClass,int32 InOffset,bool InImplementedByK2)
```

AST · строки 3802–3806

```
3803 Инициализирует — : Class(InClass) , PointerOffset(InOffset) , bImplementedByK2(InImplementedByK2)
3806 Пустое тело функции.
```

<a id="sym-1254336"></a>

## FNativeFunctionLookup::FNativeFunctionLookup

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3819 · function

```
FNativeFunctionLookup::FNativeFunctionLookup(UE::CodeGen::FClassNativeFunction InCompiledIn)
```

AST · строки 3819–3822

```
3820 Инициализирует — : Name(InCompiledIn.NameUTF8) , Pointer(InCompiledIn.Pointer)
3822 Пустое тело функции.
```

<a id="sym-1254337"></a>

## FNativeFunctionLookup::FNativeFunctionLookup

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3825 · function

```
FNativeFunctionLookup::FNativeFunctionLookup(FName InName,FNativeFuncPtr InPointer)
```

AST · строки 3825–3828

```
3826 Инициализирует — : Name(InName) , Pointer(InPointer)
3828 Пустое тело функции.
```

<a id="sym-1254338"></a>

## InternalConstructor

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3884 · prototype

```
AUTORTFM_INFER void InternalConstructor(const FObjectInitializer & X)
```

Реализация для этой записи пока не установлена.

<a id="sym-1254339"></a>

## InternalVTableHelperCtorCaller

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3887 · prototype

```
UObject * InternalVTableHelperCtorCaller(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-1255.md#sym-1254492)

<a id="sym-1254340"></a>

## UClass::DestroyPropertiesPendingDestruction

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3957 · prototype

```
void UClass::DestroyPropertiesPendingDestruction()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242373)

Комментарий исходника

```
Destroys properties that couldn't be destroyed in PurgeClass
```

<a id="sym-1254341"></a>

## UClass::ConditionalRecompileClass

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3965 · function

```
void UClass::ConditionalRecompileClass(FUObjectSerializeContext * InLoadContext)
```

AST · строки 3965–3965

```
3965 Пустое тело функции.
```

<a id="sym-1254342"></a>

## UClass::FlushCompilationQueueForLevel

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3966 · function

```
void UClass::FlushCompilationQueueForLevel()
```

AST · строки 3966–3966

```
3966 Пустое тело функции.
```

<a id="sym-1254343"></a>

## UClass::GetHideFunctions

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3992 · prototype

```
void UClass::GetHideFunctions(TArray<FString> & OutHideFunctions) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242406)

Комментарий исходника

```
Editor only properties
```

<a id="sym-1254344"></a>

## UClass::IsFunctionHidden

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3993 · prototype

```
bool UClass::IsFunctionHidden(const TCHAR * InFunction) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242407)

<a id="sym-1254345"></a>

## UClass::GetAutoExpandCategories

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3994 · prototype

```
void UClass::GetAutoExpandCategories(TArray<FString> & OutAutoExpandCategories) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242408)

<a id="sym-1254346"></a>

## UClass::IsAutoExpandCategory

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3995 · prototype

```
bool UClass::IsAutoExpandCategory(const TCHAR * InCategory) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242409)

<a id="sym-1254347"></a>

## UClass::GetPrioritizeCategories

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3996 · prototype

```
void UClass::GetPrioritizeCategories(TArray<FString> & OutPrioritizedCategories) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242410)

<a id="sym-1254348"></a>

## UClass::IsPrioritizeCategory

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3997 · prototype

```
bool UClass::IsPrioritizeCategory(const TCHAR * InCategory) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242411)

<a id="sym-1254349"></a>

## UClass::GetAutoCollapseCategories

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3998 · prototype

```
void UClass::GetAutoCollapseCategories(TArray<FString> & OutAutoCollapseCategories) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242412)

<a id="sym-1254350"></a>

## UClass::IsAutoCollapseCategory

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 3999 · prototype

```
bool UClass::IsAutoCollapseCategory(const TCHAR * InCategory) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242413)

<a id="sym-1254351"></a>

## UClass::GetClassGroupNames

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4000 · prototype

```
void UClass::GetClassGroupNames(TArray<FString> & OutClassGroupNames) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242414)

<a id="sym-1254352"></a>

## UClass::IsClassGroupName

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4001 · prototype

```
bool UClass::IsClassGroupName(const TCHAR * InGroupName) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242415)

<a id="sym-1254353"></a>

## UClass::CallAddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4009 · function

```
void UClass::CallAddReferencedObjects(UObject * This,FReferenceCollector & Collector) const
```

AST · строки 4009–4016

```
4012 Вызывает check(This->IsA(this))
4014 Вызывает check(CppClassStaticFunctions.GetAddReferencedObjects() != nullptr)
4015 Вызывает CppClassStaticFunctions.GetAddReferencedObjects()(This, Collector)
```

<a id="sym-1254354"></a>

## UClass::CallDeclareCustomVersions

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4020 · function

```
void UClass::CallDeclareCustomVersions(FArchive & Ar) const
```

AST · строки 4020–4024

```
4022 Вызывает check(CppClassStaticFunctions.GetDeclareCustomVersions())
4023 Вызывает CppClassStaticFunctions.GetDeclareCustomVersions()(Ar, this)
```

<a id="sym-1254355"></a>

## UClass::CallAppendToClassSchema

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4027 · prototype

```
void UClass::CallAppendToClassSchema(FAppendToClassSchemaContext & Context) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242416)

Комментарий исходника

```
Calls the c++ class's AppendToClassSchema static function
```

<a id="sym-1254356"></a>

## UClass::CallDeclareConstructClasses

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4030 · function

```
void UClass::CallDeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses) const
```

AST · строки 4030–4034

```
4032 Вызывает check(CppClassStaticFunctions.GetDeclareConstructClasses())
4033 Вызывает CppClassStaticFunctions.GetDeclareConstructClasses()(OutConstructClasses, this)
```

<a id="sym-1254357"></a>

## UClass::CallInjectDynamicImportsFor

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4037 · function

```
void UClass::CallInjectDynamicImportsFor(const class FLinkerLoad & Linker,const struct FObjectExport & Export,TArray<struct FDynamicImport> & OutDynamicImports) const
```

AST · строки 4037–4041

```
4039 Вызывает check(CppClassStaticFunctions.GetInjectDynamicImportsFor())
4040 Вызывает CppClassStaticFunctions.GetInjectDynamicImportsFor()(Linker, Export, OutDynamicImports)
```

<a id="sym-1254358"></a>

## UClass::GetSparseClassData

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4065 · prototype

```
const void * UClass::GetSparseClassData(const EGetSparseClassDataMethod GetMethod)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242384)

Комментарий исходника

```
Returns a pointer to the sidecar data structure, based on the EGetSparseClassDataMethod.
@note It is only safe to mutate this data when using "CreateIfNull", as others may return archetype/default data; consider GetOrCreateSparseClassData for this use-case.
```

<a id="sym-1254359"></a>

## UClass::GetOrCreateSparseClassData

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4070 · function

```
void * UClass::GetOrCreateSparseClassData()
```

AST · строки 4070–4070

```
4070 Возвращает const_cast<void*>(GetSparseClassData(EGetSparseClassDataMethod::CreateIfNull))
```

<a id="sym-1254360"></a>

## UClass::GetSparseClassDataStruct

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4075 · prototype

```
UScriptStruct * UClass::GetSparseClassDataStruct() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242385)

Комментарий исходника

```
Returns a pointer to the type of the sidecar data structure if one is specified.
```

<a id="sym-1254361"></a>

## UClass::SetSparseClassDataStruct

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4077 · prototype

```
void UClass::SetSparseClassDataStruct(UScriptStruct * InSparseClassDataStruct)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242386)

<a id="sym-1254362"></a>

## UClass::ClearSparseClassDataStruct

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4083 · prototype

```
void UClass::ClearSparseClassDataStruct(bool bInRecomplingOnLoad)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242387)

Комментарий исходника

```
Clears the sparse class data struct for this and all child classes that directly reference it as a super-struct 
This will rename the current sparse class data struct aside into the transient package
```

<a id="sym-1254363"></a>

## UClass::AssembleReferenceTokenStreams

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4086 · prototype

```
void UClass::AssembleReferenceTokenStreams()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242397)

Комментарий исходника

```
Assemble reference token streams for all classes if they haven't had it assembled already
```

<a id="sym-1254364"></a>

## UClass::GenerateFunctionList

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4089 · function

```
void UClass::GenerateFunctionList(TArray<FName> & OutArray) const
```

AST · строки 4089–4093

```
4091 Объявляет — FUClassFuncScopeReadLock ScopeLock(FuncMapLock);
4092 Вызывает FuncMap.GenerateKeyArray(OutArray)
```

<a id="sym-1254365"></a>

## UClass::CreateSparseClassData

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4097 · prototype

```
void * UClass::CreateSparseClassData()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242382)

<a id="sym-1254366"></a>

## UClass::CleanupSparseClassData

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4099 · prototype

```
void UClass::CleanupSparseClassData()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242383)

<a id="sym-1254367"></a>

## UClass::UClass

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4160 · prototype

```
UClass::UClass(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1243.md#sym-1242378)

Комментарий исходника

```
Constructors
```

<a id="sym-1254368"></a>

## UClass::UClass

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4161 · prototype

```
UClass::UClass(const FObjectInitializer & ObjectInitializer,UClass * InSuperClass)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242379)

<a id="sym-1254369"></a>

## UClass::UClass

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4162 · prototype

```
UClass::UClass(EStaticConstructor,FName InName,uint32 InSize,uint32 InAlignment,EClassFlags InClassFlags,EClassCastFlags InClassCastFlags,const TCHAR * InClassConfigName,EObjectFlags InFlags,ClassConstructorType InClassConstructor,ClassVTableHelperCtorCallerType InClassVTableHelperCtorCaller,FUObjectCppClassStaticFunctions && InCppClassStaticFunctions)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242380)

<a id="sym-1254370"></a>

## UClass::UClass

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4167 · prototype

```
UClass::UClass(UE::CodeGen::ConstInit::FObjectParams ObjectParams,UE::CodeGen::ConstInit::FUFieldParams FieldParams,UE::CodeGen::ConstInit::FStructParams StructParams,UE::CodeGen::ConstInit::FClassParams Params)
```

[Разбор связанной реализации](symbols-1255.md#sym-1254490)

<a id="sym-1254371"></a>

## UClass::UClass

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4174 · prototype

```
UClass::UClass(UE::CodeGen::ConstInit::EClass,UE::CodeGen::ConstInit::FObjectParams ObjectParams,UE::CodeGen::ConstInit::FUFieldParams FieldParams,UE::CodeGen::ConstInit::FStructParams StructParams,UE::CodeGen::ConstInit::FClassParams Params)
```

[Разбор связанной реализации](symbols-1255.md#sym-1254488)

Комментарий исходника

```
Special constructor for the UClass representing UClass itself
```

<a id="sym-1254372"></a>

## UClass::UClass

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4182 · prototype

```
UClass::UClass(UE::CodeGen::ConstInit::EObject,UE::CodeGen::ConstInit::FObjectParams ObjectParams,UE::CodeGen::ConstInit::FUFieldParams FieldParams,UE::CodeGen::ConstInit::FStructParams StructParams,UE::CodeGen::ConstInit::FClassParams Params)
```

[Разбор связанной реализации](symbols-1255.md#sym-1254489)

Комментарий исходника

```
Special constructor for the UClass representing UObject itself
```

<a id="sym-1254373"></a>

## UClass::~UClass

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4192 · prototype

```
UClass::~UClass()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242381)

Комментарий исходника

```
Destructor
```

<a id="sym-1254374"></a>

## UClass::HotReloadPrivateStaticClass

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4205 · prototype

```
bool UClass::HotReloadPrivateStaticClass(uint32 InSize,EClassFlags InClassFlags,EClassCastFlags InClassCastFlags,const TCHAR * InConfigName,ClassConstructorType InClassConstructor,ClassVTableHelperCtorCallerType InClassVTableHelperCtorCaller,FUObjectCppClassStaticFunctions && InCppClassStaticFunctions,class UClass * TClass_Super_StaticClass,class UClass * TClass_WithinClass_StaticClass)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242388)

Комментарий исходника

```
Called when a class is reloading from a DLL...updates various information in-place.
@param	InSize							sizeof the class
@param	InClassFlags					Class flags for the class
@param	InClassCastFlags				Cast Flags for the class
@param	InConfigName					Config Name
@param	InClassConstructor				Pointer to InternalConstructor<TClass>
@param	TClass_Super_StaticClass		Static class of the super class
@param	TClass_WithinClass_StaticClass	Static class of the WithinClass
```

<a id="sym-1254375"></a>

## UClass::ReplaceNativeFunction

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4227 · prototype

```
bool UClass::ReplaceNativeFunction(FName InName,FNativeFuncPtr InPointer,bool bAddToFunctionRemapTable)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242390)

Комментарий исходника

```
Replace a native function in the  internal native function table
@param	InName							name of the function
@param	InPointer						pointer to the function
@param	bAddToFunctionRemapTable		For C++ hot-reloading, UFunctions are patched in a deferred manner and this should be true
										For script hot-reloading, script integrations may have a many to 1 mapping of UFunction to native pointer
										because dispatch is shared, so the C++ remap table does not work in this case, and this should be false
@return	true if the function was found and replaced, false if it was not
```

<a id="sym-1254376"></a>

## UClass::GetAuthoritativeClass

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4235 · prototype

```
UClass * UClass::GetAuthoritativeClass()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242391)

Комментарий исходника

```
If there are potentially multiple versions of this class (e.g. blueprint generated classes), this function will return the authoritative version, which should be used for references

@return The version of this class that references should be stored to
```

<a id="sym-1254377"></a>

## UClass::GetAuthoritativeClass

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4236 · function

```
const UClass * UClass::GetAuthoritativeClass() const
```

AST · строки 4236–4236

```
4236 Возвращает const_cast<UClass*>(this)->GetAuthoritativeClass()
```

<a id="sym-1254378"></a>

## UClass::AddNativeFunction

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4243 · prototype

```
void UClass::AddNativeFunction(const ANSICHAR * InName,FNativeFuncPtr InPointer)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242392)

Комментарий исходника

```
Add a native function to the internal native function table
@param	InName							name of the function
@param	InPointer						pointer to the function
```

<a id="sym-1254379"></a>

## UClass::AddNativeFunction

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4251 · prototype

```
void UClass::AddNativeFunction(const WIDECHAR * InName,FNativeFuncPtr InPointer)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242393)

Комментарий исходника

```
Add a native function to the internal native function table, but with a unicode name. Used when generating code from blueprints, 
which can have unicode identifiers for functions and properties.
@param	InName							name of the function
@param	InPointer						pointer to the function
```

<a id="sym-1254380"></a>

## UClass::AddFunctionToFunctionMap

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4254 · function

```
void UClass::AddFunctionToFunctionMap(UFunction * Function,FName FuncName)
```

AST · строки 4254–4265

```
4257 Объявляет — FUClassFuncScopeWriteLock ScopeLock(FuncMapLock);
4258 Вызывает FuncMap.Add(FuncName, Function)
4262 Объявляет — FUClassFuncScopeWriteLock ScopeLock(AllFunctionsCacheLock);
4263 Вызывает AllFunctionsCache.Remove(FuncName)
```

<a id="sym-1254381"></a>

## UClass::InitFuncMap

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4269 · prototype

```
void UClass::InitFuncMap()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242612)

Комментарий исходника

```
Add all functions from the Children linked list to the function map
```

<a id="sym-1254382"></a>

## UClass::CreateLinkAndAddChildFunctionsToMap

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4271 · prototype

```
void UClass::CreateLinkAndAddChildFunctionsToMap(const FClassFunctionLinkInfo * Functions,uint32 NumFunctions)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242394)

<a id="sym-1254383"></a>

## UClass::RemoveFunctionFromFunctionMap

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4275 · function

```
void UClass::RemoveFunctionFromFunctionMap(UFunction * Function)
```

AST · строки 4275–4286

```
4278 Объявляет — FUClassFuncScopeWriteLock ScopeLock(FuncMapLock);
4279 Вызывает FuncMap.Remove(Function->GetFName())
4283 Объявляет — FUClassFuncScopeWriteLock ScopeLock(AllFunctionsCacheLock);
4284 Вызывает AllFunctionsCache.Remove(Function->GetFName())
```

<a id="sym-1254384"></a>

## UClass::ClearFunctionMapsCaches

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4289 · prototype

```
void UClass::ClearFunctionMapsCaches()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242395)

Комментарий исходника

```
Clears the function name caches, in case things have changed
```

<a id="sym-1254385"></a>

## UClass::FindFunctionByName

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4292 · prototype

```
UFunction * UClass::FindFunctionByName(FName InName,EIncludeSuperFlag::Type IncludeSuper=EIncludeSuperFlag::IncludeSuper) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242396)

Комментарий исходника

```
Looks for a given function name
```

<a id="sym-1254386"></a>

## UClass::LinkCompiledInPointerFields

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4296 · prototype

```
void UClass::LinkCompiledInPointerFields(UE::CoreUObject::Private::FCompiledInObjectLinker & Linker)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242596)

<a id="sym-1254387"></a>

## UClass::Serialize

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4298 · prototype

```
void UClass::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242364)

<a id="sym-1254388"></a>

## UClass::PostLoad

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4299 · prototype

```
void UClass::PostLoad()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242330)

<a id="sym-1254389"></a>

## UClass::FinishDestroy

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4300 · prototype

```
void UClass::FinishDestroy()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242329)

<a id="sym-1254390"></a>

## UClass::DeferredRegister

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4301 · prototype

```
void UClass::DeferredRegister(UClass * UClassStaticClass,const TCHAR * PackageName,const TCHAR * InName,FRemoteObjectId RemoteId)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242323)

<a id="sym-1254391"></a>

## UClass::Rename

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4306 · prototype

```
bool UClass::Rename(const TCHAR * NewName=nullptr,UObject * NewOuter=nullptr,ERenameFlags Flags=REN_None)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242324)

<a id="sym-1254392"></a>

## UClass::TagSubobjects

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4307 · prototype

```
void UClass::TagSubobjects(EObjectFlags NewFlags)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242325)

<a id="sym-1254393"></a>

## UClass::PostInitProperties

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4308 · prototype

```
void UClass::PostInitProperties()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242311)

<a id="sym-1254394"></a>

## UClass::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4309 · prototype

```
void UClass::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242314)

<a id="sym-1254395"></a>

## UClass::GetRestoreForUObjectOverwrite

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4310 · prototype

```
FRestoreForUObjectOverwrite * UClass::GetRestoreForUObjectOverwrite()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242317)

<a id="sym-1254396"></a>

## UClass::GetDesc

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4311 · prototype

```
FString UClass::GetDesc()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242331)

<a id="sym-1254397"></a>

## UClass::GetAssetRegistryTags

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4312 · prototype

```
void UClass::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242333)

<a id="sym-1254398"></a>

## UClass::GetAssetRegistryTags

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4314 · prototype

```
void UClass::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242332)

<a id="sym-1254399"></a>

## UClass::ThreadedPostLoadAssetRegistryTagsOverride

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4318 · prototype

```
void UClass::ThreadedPostLoadAssetRegistryTagsOverride(FPostLoadAssetRegistryTagsContext & Context) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242335)

<a id="sym-1254400"></a>

## UClass::GetAssetRegistryTagMetadata

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4320 · prototype

```
void UClass::GetAssetRegistryTagMetadata(TMap<FName,FAssetRegistryTagMetadata> & OutMetadata) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242334)

<a id="sym-1254401"></a>

## UClass::IsAsset

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4323 · function

```
bool UClass::IsAsset() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4323–4323

```
4323 Возвращает false
```

<a id="sym-1254402"></a>

## UClass::IsNameStableForNetworking

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4324 · function

```
bool UClass::IsNameStableForNetworking() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4324–4324

```
4324 Возвращает true
```

<a id="sym-1254403"></a>

## UClass::GetPreloadDependencies

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4325 · prototype

```
void UClass::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242336)

<a id="sym-1254404"></a>

## UClass::Bind

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4329 · prototype

```
void UClass::Bind()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242326)

Комментарий исходника

```
UField interface.
```

<a id="sym-1254405"></a>

## UClass::GetPrefixCPP

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4330 · prototype

```
const TCHAR * UClass::GetPrefixCPP() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242327)

<a id="sym-1254406"></a>

## UClass::Link

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4334 · prototype

```
void UClass::Link(FArchive & Ar,bool bRelinkExistingProperties)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242337)

Комментарий исходника

```
UStruct interface.
```

<a id="sym-1254407"></a>

## UClass::SetSuperStruct

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4335 · prototype

```
void UClass::SetSuperStruct(UStruct * NewSuperStruct)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242352)

<a id="sym-1254408"></a>

## UClass::IsStructTrashed

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4336 · prototype

```
bool UClass::IsStructTrashed() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242353)

<a id="sym-1254409"></a>

## UClass::GetPropertyLinkFlags

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4337 · prototype

```
UE_INTERNAL EStructPropertyLinkFlags UClass::GetPropertyLinkFlags(UStruct * ContainerStruct,FProperty * Property) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1254410"></a>

## UClass::ActivateTrackingPropertyValueFlag

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4341 · prototype

```
UE_INTERNAL bool UClass::ActivateTrackingPropertyValueFlag(EPropertyValueFlags Flags,void * Data) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1254411"></a>

## UClass::IsTrackingPropertyValueFlag

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4342 · prototype

```
UE_INTERNAL bool UClass::IsTrackingPropertyValueFlag(EPropertyValueFlags Flags,const void * Data) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1254412"></a>

## UClass::HasPropertyValueFlag

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4343 · prototype

```
UE_INTERNAL bool UClass::HasPropertyValueFlag(EPropertyValueFlags Flags,const void * Data,const FProperty * Property,int32 ArrayIndex=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1254413"></a>

## UClass::SetPropertyValueFlag

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4344 · prototype

```
UE_INTERNAL void UClass::SetPropertyValueFlag(EPropertyValueFlags Flags,bool bValue,void * Data,const FProperty * Property,int32 ArrayIndex=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1254414"></a>

## UClass::ResetPropertyValueFlags

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4345 · prototype

```
UE_INTERNAL void UClass::ResetPropertyValueFlags(EPropertyValueFlags Flags,void * Data) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1254415"></a>

## UClass::SerializePropertyValueFlags

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4346 · prototype

```
UE_INTERNAL void UClass::SerializePropertyValueFlags(EPropertyValueFlags Flags,void * Data,FStructuredArchiveRecord Record,FArchiveFieldName Name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1254416"></a>

## UClass::GetPropertiesStartOffset

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4350 · function

```
UE_FORCEINLINE_HINT int32 UClass::GetPropertiesStartOffset() const
```

AST · строки 4350–4353

```
4352 Возвращает PropertiesStartOffset
```

<a id="sym-1254417"></a>

## UClass::GetClassPathName

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4358 · function

```
UE_FORCEINLINE_HINT FTopLevelAssetPath UClass::GetClassPathName() const
```

Возвращает результат GetStructPathName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4358–4361

```
4360 Возвращает GetStructPathName()
```

<a id="sym-1254418"></a>

## UClass::TryFindTypeSlow

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4371 · prototype

```
UField * UClass::TryFindTypeSlow(UClass * TypeClass,FStringView InPathNameOrShortName,EFindFirstObjectOptions InOptions=EFindFirstObjectOptions::None)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242399)

Комментарий исходника

```
Utility function that tries to find a type (class/struct/enum) given a path name or a short name however it will throw a warning (with a callstack) if it's the latter.
Useful for tracking down and fixing remaining places that use short class names.
This function is slow and should not be used in performance critical situations
@param TypeClass Class of the expected type. Must be a subclass of UField
@param InShortNameOrPathName Class name
@return Pointer to a type object if successful, nullptr otherwise
```

<a id="sym-1254419"></a>

## UClass::TryFindTypeSlow

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4381 · function

```
T * UClass::TryFindTypeSlow(FStringView InShortNameOrPathName,EFindFirstObjectOptions InOptions=EFindFirstObjectOptions::None)
```

AST · строки 4381–4384

```
4383 Возвращает (T*)TryFindTypeSlow(T::StaticClass(), InShortNameOrPathName, InOptions)
```

<a id="sym-1254420"></a>

## UClass::TryFindTypeSlowSafe

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4395 · prototype

```
UField * UClass::TryFindTypeSlowSafe(UClass * TypeClass,FStringView InPathNameOrShortName,EFindFirstObjectOptions InOptions=EFindFirstObjectOptions::None)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242400)

Комментарий исходника

```
Utility function that tries to find a type (class/struct/enum) given a path name or a short name however it will throw a warning (with a callstack) if it's the latter.
Useful for tracking down and fixing remaining places that use short class names.
This function is slow and should not be used in performance critical situations
This version of TryFindType will not assert when saving package or when collecting garbage
@param TypeClass Class of the expected type. Must be a subclass of UField
@param InShortNameOrPathName Class name
@return Pointer to a type object if successful, nullptr otherwise
```

<a id="sym-1254421"></a>

## UClass::TryFindTypeSlowSafe

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4406 · function

```
T * UClass::TryFindTypeSlowSafe(FStringView InShortNameOrPathName,EFindFirstObjectOptions InOptions=EFindFirstObjectOptions::None)
```

AST · строки 4406–4409

```
4408 Возвращает (T*)TryFindTypeSlowSafe(T::StaticClass(), InShortNameOrPathName, InOptions)
```

<a id="sym-1254422"></a>

## UClass::TryConvertShortTypeNameToPathName

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4420 · prototype

```
FTopLevelAssetPath UClass::TryConvertShortTypeNameToPathName(UClass * TypeClass,FStringView InShortTypeName,ELogVerbosity::Type AmbiguousMessageVerbosity=ELogVerbosity::NoLogging,const TCHAR * AmbiguousClassMessage=nullptr)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242401)

Комментарий исходника

```
Tries to convert short class name to class path name. This will only work if the class exists in memory
This function is slow and should not be used in performance critical situations
@param TypeClass Expected Class of the type that needs to be converted (UEnum / UStruct / UClass)
@param InShortClassName Short class name. If this parameter is already a path name then it's going to be returned as FTopLevelAssetPath
@param AmbiguousMessageVerbosity Verbosity with which to log a message if class name is ambiguous 
@param AmbiguousClassMessage Additional message to log when class name is ambiguous (e.g. current operation) 
@return Class path name if successful. Empty FTopLevelAssetPath otherwise.
```

<a id="sym-1254423"></a>

## UClass::TryConvertShortTypeNameToPathName

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4430 · function

```
FTopLevelAssetPath UClass::TryConvertShortTypeNameToPathName(FStringView InShortTypeName,ELogVerbosity::Type AmbiguousMessageVerbosity=ELogVerbosity::NoLogging,const TCHAR * AmbiguousClassMessage=nullptr)
```

AST · строки 4430–4433

```
4432 Возвращает TryConvertShortTypeNameToPathName(T::StaticClass(), InShortTypeName, AmbiguousMessageVerbosity, AmbiguousClassMessage)
```

<a id="sym-1254424"></a>

## UClass::TryFixShortClassNameExportPath

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4446 · prototype

```
bool UClass::TryFixShortClassNameExportPath(FString & InOutExportPathToFix,ELogVerbosity::Type AmbiguousMessageVerbosity=ELogVerbosity::NoLogging,const TCHAR * AmbiguousClassMessage=nullptr,bool bClearOnError=false)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242402)

Комментарий исходника

```
Tries to fix an export path containing short class name. Will not modify the input InOutExportPathToFix if a
fixup was not necessary. Optionally modifies it if a fixup is necessary but unsuccessful.
@param InOutExportPathToFix Export path (Class'/Path/To.Object')
@param AmbiguousMessageVerbosity Verbosity with which to log a message if class name is ambiguous
@param AmbiguousClassMessage Additional message to log when class name is ambiguous (e.g. current operation)
@param bClearOnError If the fixup is necessary but unsuccessful, if bClearOnError, clear the value and return
       true, otherwise leave the value unchanged and return false.
@return True if the short path was successfully fixed. False if the provided export path did not contain short
        class name or the short path could not be fixed.
```

<a id="sym-1254425"></a>

## UClass::ConvertPathNameToShortTypeName

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4454 · prototype

```
FString UClass::ConvertPathNameToShortTypeName(FStringView InClassPathOrShortTypeName)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242403)

Комментарий исходника

```
Returns the ObjectName portion of a ClassPath name: "/Path/To.Object" is converted to "Object". 
Returns the full string if it is already a ShortTypeName.
```

<a id="sym-1254426"></a>

## UClass::ConvertFullNameToShortTypeFullName

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4462 · prototype

```
FString UClass::ConvertFullNameToShortTypeFullName(FStringView InFullName)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242404)

Комментарий исходника

```
Takes a FullName (from e.g. AssetData.GetFullName or UObject.GetFullName) in either ShortTypeFullName or PathFullName form
ShortTypeFullName: "ClassObjectName /PackagePath/PackageShortName.ObjectName:SubObjectName"
PathFullName: "/ClassPath/ClassPackage.ClassObjectName /PackagePath/PackageShortName.ObjectName:SubObjectName"
Converts it to ShortTypeFullName if not already in that format and returns it
```

<a id="sym-1254427"></a>

## UClass::IsShortTypeName

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4468 · prototype

```
bool UClass::IsShortTypeName(FStringView ClassPathOrShortTypeName)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242405)

Комментарий исходника

```
Returns whether the given stringview is in ShortTypeName form: No directory separators "/" or object separators ".", SUBOBJECT_DELIMITER
Returns true for empty string.
```

<a id="sym-1254428"></a>

## UClass::GetCppTypeInfo

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4472 · function

```
const ICppClassTypeInfo * UClass::GetCppTypeInfo() const
```

AST · строки 4472–4475

```
4474 Возвращает CppTypeInfo ? &CppTypeInfo.GetValue() : nullptr
```

<a id="sym-1254429"></a>

## UClass::SetCppTypeInfoStatic

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4479 · function

```
void UClass::SetCppTypeInfoStatic(const FCppClassTypeInfoStatic * InCppTypeInfoStatic)
```

AST · строки 4479–4485

```
4481 Ветка препроцессора — #if WITH_EDITOR
4482   Вызывает check(InCppTypeInfoStatic)
4483   Вызывает CppTypeInfo.Emplace(InCppTypeInfoStatic)
```

<a id="sym-1254430"></a>

## UClass::GetConfigName

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4495 · prototype

```
const FString UClass::GetConfigName() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242398)

Комментарий исходника

```
Translates the hardcoded script config names (engine, editor, input and 
game) to their global pendants and otherwise uses config(myini) name to
look for a game specific implementation and creates one based on the
default if it doesn't exist yet.

@return	name of the class specific ini file
```

<a id="sym-1254431"></a>

## UClass::GetSuperClass

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4498 · function

```
UClass * UClass::GetSuperClass() const
```

AST · строки 4498–4501

```
4500 Возвращает (UClass*)GetSuperStruct()
```

<a id="sym-1254432"></a>

## UClass::GetDefaultPropertiesFeedbackContext

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4504 · prototype

```
class:FFeedbackContext & UClass::GetDefaultPropertiesFeedbackContext()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242321)

Комментарий исходника

```
Feedback context for default property import *
```

<a id="sym-1254433"></a>

## UClass::GetDefaultsCount

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4507 · function

```
int32 UClass::GetDefaultsCount()
```

AST с фрагментами · строки 4507–4512

```
4509 Фрагмент с неоднозначным синтаксисом — PRAGMA_DISABLE_DEPRECATION_WARNINGS return ClassDefaultObject != nullptr ? GetPropertiesSize() : 0; PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1254434"></a>

## UClass::GetDefaultObject

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4519 · function

```
UObject * UClass::GetDefaultObject(bool bCreateIfNeeded=true) const
```

AST с фрагментами · строки 4519–4529

```
4521 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (ClassDefaultObject == nullptr && bCreateIfNeeded)
4524 Вызывает InternalCreateDefaultObjectWrapper()
4527 Возвращает ClassDefaultObject
4528 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1254435"></a>

## UClass::GetImmutableDefaultObject

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4537 · function

```
const UObject * UClass::GetImmutableDefaultObject(bool bCreateIfNeeded=true) const
```

AST · строки 4537–4544

```
4539 Если (ImmutableDefaultObject == nullptr && bCreateIfNeeded)
4541   Вызывает InternalCreateImmutableDefaultObject()
4543 Возвращает ImmutableDefaultObject
```

<a id="sym-1254436"></a>

## UClass::SetDefaultObject

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4551 · prototype

```
void UClass::SetDefaultObject(UObject * InClassDefaultObject)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242346)

Комментарий исходника

```
Sets the default object of the class
@param	InClassDefaultObject new class default object or null
```

<a id="sym-1254437"></a>

## UClass::CheckDefaultObjectIsValidLowLevelFast

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4558 · function

```
bool UClass::CheckDefaultObjectIsValidLowLevelFast(const int32 AlignmentCheck) const
```

AST с фрагментами · строки 4558–4563

```
4560 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return ClassDefaultObject != nullptr && ((UPTRINT)ObjectPtr_Private::Friend::NoAccessTrackingGet(ClassDefaultObject) & AlignmentCheck) == 0;
4562 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1254438"></a>

## UClass::PostInitInstance

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4568 · function

```
void UClass::PostInitInstance(UObject * InObj,FObjectInstancingGraph * InstanceGraph)
```

AST · строки 4568–4568

```
4568 Пустое тело функции.
```

<a id="sym-1254439"></a>

## UClass::PostLoadInstance

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4573 · function

```
void UClass::PostLoadInstance(UObject * InObj)
```

AST · строки 4573–4573

```
4573 Пустое тело функции.
```

<a id="sym-1254440"></a>

## UClass::InitPropertiesFromCustomList

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4582 · function

```
void UClass::InitPropertiesFromCustomList(uint8 * DataPtr,const uint8 * DefaultDataPtr)
```

AST · строки 4582–4582

```
4582 Пустое тело функции.
```

<a id="sym-1254441"></a>

## UClass::SetupObjectInitializer

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4587 · function

```
void UClass::SetupObjectInitializer(FObjectInitializer & ObjectInitializer) const
```

AST · строки 4587–4587

```
4587 Пустое тело функции.
```

<a id="sym-1254442"></a>

## UClass::CanCreateAssetOfClass

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4592 · function

```
bool UClass::CanCreateAssetOfClass() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4592–4595

```
4594 Возвращает true
```

<a id="sym-1254443"></a>

## UClass::GetDefaultObjectName

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4601 · prototype

```
FName UClass::GetDefaultObjectName() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242322)

Комментарий исходника

```
Get the name of the CDO for the this class
@return The name of the CDO
```

<a id="sym-1254444"></a>

## UClass::GetPersistentUberGraphFrame

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4604 · function

```
uint8 * UClass::GetPersistentUberGraphFrame(UObject * Obj,UFunction * FuncToCheck) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 4604–4607

```
4606 Возвращает nullptr
```

<a id="sym-1254445"></a>

## UClass::CreatePersistentUberGraphFrame

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4610 · function

```
void UClass::CreatePersistentUberGraphFrame(UObject * Obj,bool bCreateOnlyIfEmpty=false,bool bSkipSuperClass=false,UClass * OldClass=nullptr) const
```

AST · строки 4610–4612

```
4611 Пустое тело функции.
```

<a id="sym-1254446"></a>

## UClass::DestroyPersistentUberGraphFrame

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4615 · function

```
void UClass::DestroyPersistentUberGraphFrame(UObject * Obj,bool bSkipSuperClass=false) const
```

AST · строки 4615–4617

```
4616 Пустое тело функции.
```

<a id="sym-1254447"></a>

## UClass::GetDefaultObject

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4624 · function

```
T * UClass::GetDefaultObject() const
```

AST · строки 4624–4629

```
4626 Объявляет — UObject *Ret = GetDefaultObject();
4627 Вызывает check(Ret->IsA(T::StaticClass()))
4628 Возвращает (T*)Ret
```

<a id="sym-1254448"></a>

## UClass::GetDefaultSubobjectByName

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4632 · prototype

```
UObject * UClass::GetDefaultSubobjectByName(FName ToFind)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242312)

Комментарий исходника

```
Searches for the default instanced object (often a component) by name *
```

<a id="sym-1254449"></a>

## UClass::AddDefaultSubobject

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4635 · function

```
void UClass::AddDefaultSubobject(UObject * NewSubobject,const UClass * BaseClass)
```

AST · строки 4635–4641

```
4638 Вызывает check(NewSubobject->IsA(BaseClass))
4640 Вызывает check(IsChildOf(NewSubobject->GetOuter()->GetClass()))
```

<a id="sym-1254450"></a>

## UClass::GetDefaultObjectSubobjects

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4648 · prototype

```
void UClass::GetDefaultObjectSubobjects(TArray<UObject * > & OutDefaultSubobjects)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242313)

Комментарий исходника

```
Gets all default instanced objects (often components).

@param OutDefaultSubobjects An array to be filled with default subobjects.
```

<a id="sym-1254451"></a>

## UClass::HasAnyClassFlags

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4658 · function

```
UE_FORCEINLINE_HINT bool UClass::HasAnyClassFlags(EClassFlags FlagsToCheck) const
```

AST · строки 4658–4661

```
4660 Возвращает EnumHasAnyFlags(ClassFlags, FlagsToCheck) != 0
```

<a id="sym-1254452"></a>

## UClass::HasAllClassFlags

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4669 · function

```
UE_FORCEINLINE_HINT bool UClass::HasAllClassFlags(EClassFlags FlagsToCheck) const
```

Возвращает результат EnumHasAllFlags с аргументами ClassFlags, FlagsToCheck. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4669–4672

```
4671 Возвращает EnumHasAllFlags(ClassFlags, FlagsToCheck)
```

<a id="sym-1254453"></a>

## UClass::GetClassFlags

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4679 · function

```
UE_FORCEINLINE_HINT EClassFlags UClass::GetClassFlags() const
```

AST · строки 4679–4682

```
4681 Возвращает ClassFlags
```

<a id="sym-1254454"></a>

## UClass::HasAnyCastFlag

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4692 · function

```
UE_FORCEINLINE_HINT bool UClass::HasAnyCastFlag(EClassCastFlags FlagToCheck) const
```

AST · строки 4692–4695

```
4694 Возвращает (ClassCastFlags&FlagToCheck) != 0
```

<a id="sym-1254455"></a>

## UClass::HasAllCastFlags

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4696 · function

```
UE_FORCEINLINE_HINT bool UClass::HasAllCastFlags(EClassCastFlags FlagsToCheck) const
```

AST · строки 4696–4699

```
4698 Возвращает (ClassCastFlags&FlagsToCheck) == FlagsToCheck
```

<a id="sym-1254456"></a>

## UClass::GetDescription

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4701 · prototype

```
FString UClass::GetDescription() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242328)

<a id="sym-1254457"></a>

## UClass::AssembleReferenceTokenStream

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4709 · prototype

```
void UClass::AssembleReferenceTokenStream(bool bForce=false)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243650)

Комментарий исходника

```
Assembles the token stream for realtime garbage collection by combining the per class only
token stream for each class in the class hierarchy. This is only done once and duplicate
work is avoided by using an object flag.
@param bForce Assemble the stream even if it has been already assembled (deletes the old one)
```

<a id="sym-1254458"></a>

## UClass::ImplementsInterface

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4716 · prototype

```
bool UClass::ImplementsInterface(const class UClass * SomeInterface) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242365)

Комментарий исходника

```
This will return whether or not this class implements the passed in class / interface 

@param SomeClass - the interface to check and see if this class implements it
```

<a id="sym-1254459"></a>

## UClass::SerializeDefaultObject

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4722 · prototype

```
void UClass::SerializeDefaultObject(UObject * Object,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242366)

Комментарий исходника

```
serializes the passed in object as this class's default object using the given archive slot
@param Object the object to serialize as default
@param Slot the structured archive slot to serialize from
```

<a id="sym-1254460"></a>

## UClass::SerializeDefaultObject

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4728 · function

```
void UClass::SerializeDefaultObject(UObject * Object,FArchive & Ar)
```

AST · строки 4728–4731

```
4730 Вызывает SerializeDefaultObject(Object, FStructuredArchiveFromArchive(Ar).GetSlot())
```

<a id="sym-1254461"></a>

## UClass::SerializeSparseClassData

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4736 · prototype

```
void UClass::SerializeSparseClassData(FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242367)

Комментарий исходника

```
serializes the associated sparse class data for the passed in object using the given archive slot. This should only be called if the class has an associated sparse data structure.
@param Slot the structured archive slot to serialize from
```

<a id="sym-1254462"></a>

## UClass::PostLoadDefaultObject

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4741 · prototype

```
void UClass::PostLoadDefaultObject(UObject * Object)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242347)

Комментарий исходника

```
Wraps the PostLoad() call for the class default object.
@param Object the default object to call PostLoad() on
```

<a id="sym-1254463"></a>

## UClass::PurgeClass

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4749 · prototype

```
void UClass::PurgeClass(bool bRecompilingOnLoad)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242372)

Комментарий исходника

```
Purges out the properties of this class in preparation for it to be regenerated
@param bRecompilingOnLoad - true if we are recompiling on load

In editor, properties are not freed until DestroyPropertiesPendingDestruction is called.
```

<a id="sym-1254464"></a>

## UClass::FindCommonBase

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4758 · prototype

```
UClass * UClass::FindCommonBase(UClass * InClassA,UClass * InClassB)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242374)

Комментарий исходника

```
Finds the common base class that parents the two classes passed in.

@param InClassA		the first class to find the common base for
@param InClassB		the second class to find the common base for
@return				the common base class or NULL
```

<a id="sym-1254465"></a>

## UClass::FindCommonBase

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4766 · prototype

```
UClass * UClass::FindCommonBase(const TArray<UClass * > & InClasses)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242375)

Комментарий исходника

```
Finds the common base class that parents the array of classes passed in.

@param InClasses		the array of classes to find the common base for
@return				the common base class or NULL
```

<a id="sym-1254466"></a>

## UClass::IsFunctionImplementedInScript

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4774 · prototype

```
bool UClass::IsFunctionImplementedInScript(FName InFunctionName) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242376)

Комментарий исходника

```
Determines if the specified function has been implemented in a Blueprint

@param InFunctionName	The name of the function to test
@return					True if the specified function exists and is implemented in a blueprint generated class
```

<a id="sym-1254467"></a>

## UClass::HasProperty

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4781 · prototype

```
bool UClass::HasProperty(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242377)

Комментарий исходника

```
Checks if the property exists on this class or a parent class.
@param InProperty	The property to check if it is contained in this or a parent class.
@return				True if the property exists on this or a parent class.
```

<a id="sym-1254468"></a>

## UClass::FindArchetype

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4784 · function

```
UObject * UClass::FindArchetype(const UClass * ArchetypeClass,const FName ArchetypeName) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 4784–4784

```
4784 Возвращает nullptr
```

<a id="sym-1254469"></a>

## UClass::GetArchetypeForCDO

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4787 · prototype

```
UObject * UClass::GetArchetypeForCDO() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242371)

Комментарий исходника

```
Returns archetype object for CDO
```

<a id="sym-1254470"></a>

## UClass::GetArchetypeForSparseClassData

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4790 · prototype

```
const void * UClass::GetArchetypeForSparseClassData(const EGetSparseClassDataMethod GetMethod=EGetSparseClassDataMethod::ArchetypeIfNull) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242369)

Комментарий исходника

```
Returns archetype for sparse class data
```

<a id="sym-1254471"></a>

## UClass::GetSparseClassDataArchetypeStruct

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4794 · prototype

```
UScriptStruct * UClass::GetSparseClassDataArchetypeStruct() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242370)

Комментарий исходника

```
Returns the struct used by the sparse class data archetype
```

<a id="sym-1254472"></a>

## UClass::GetDefaultObjectPreloadDependencies

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4801 · function

```
void UClass::GetDefaultObjectPreloadDependencies(TArray<UObject * > & OutDeps)
```

AST · строки 4801–4801

```
4801 Пустое тело функции.
```

<a id="sym-1254473"></a>

## UClass::SetUpRuntimeReplicationData

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4811 · prototype

```
void UClass::SetUpRuntimeReplicationData()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242342)

Комментарий исходника

```
Initializes the ClassReps and NetFields arrays used by replication.
This happens lazily based on the CLASS_ReplicationDataIsSetUp flag,
and will generally occur in Link or PostLoad. It's possible that replicated UFunctions
will load after their owning class, so UFunction::PostLoad will clear the flag on its owning class
to force lazy initialization next time the data is needed.
Also happens after blueprint compiliation.
```

<a id="sym-1254474"></a>

## UClass::IsSafeToSerializeToStructuredArchives

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4816 · prototype

```
bool UClass::IsSafeToSerializeToStructuredArchives(UClass * InClass)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242348)

Комментарий исходника

```
Helper function for determining if the given class is compatible with structured archive serialization
```

<a id="sym-1254475"></a>

## UClass::CanCreateInstanceDataObject

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4820 · prototype

```
UE_INTERNAL bool UClass::CanCreateInstanceDataObject() const
```

Комментарий исходника

```
Returns true if an InstanceDataObject be created from an instance of this type.
```

<a id="sym-1254476"></a>

## UClass::GetReinstancedClassPathName

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4828 · prototype

```
FTopLevelAssetPath UClass::GetReinstancedClassPathName() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242349)

Комментарий исходника

```
If this class was recompiled, returns the path to where we should find the new (i.e. reinstanced) class.
Note: If this is not a recompiled class, this will return a NULL path and should be handled appropriately.
```

<a id="sym-1254477"></a>

## UClass::ShouldUseDynamicSubobjectInstancing

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4835 · function

```
bool UClass::ShouldUseDynamicSubobjectInstancing() const
```

AST · строки 4835–4838

```
4837 Возвращает bNeedsDynamicSubobjectInstancing
```

<a id="sym-1254478"></a>

## UClass::RequiresPostLoadSubobjectInstancing

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4843 · function

```
bool UClass::RequiresPostLoadSubobjectInstancing() const
```

AST · строки 4843–4846

```
4845 Возвращает bNeedsPostLoadSubobjectInstancing
```

<a id="sym-1254479"></a>

## UClass::IsA

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4853 · function

```
bool UClass::IsA(const UClass * Parent) const
```

Возвращает результат UObject::IsA с аргументами Parent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4853–4856

```
4855 Возвращает UObject::IsA(Parent)
```

<a id="sym-1254480"></a>

## UClass::Implements

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4863 · function

```
bool UClass::Implements() const
```

AST · строки 4863–4866

```
4865 Возвращает UObject::Implements<T>()
```

<a id="sym-1254481"></a>

## UClass::FindFunction

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4872 · function

```
UFunction * UClass::FindFunction(FName InName) const
```

Возвращает результат UObject::FindFunction с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4872–4875

```
4874 Возвращает UObject::FindFunction(InName)
```

<a id="sym-1254482"></a>

## UClass::FindFunctionChecked

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4881 · function

```
UFunction * UClass::FindFunctionChecked(FName InName) const
```

Возвращает результат UObject::FindFunctionChecked с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4881–4884

```
4883 Возвращает UObject::FindFunctionChecked(InName)
```

<a id="sym-1254483"></a>

## UClass::AssembleReferenceTokenStreamInternal

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4889 · prototype

```
void UClass::AssembleReferenceTokenStreamInternal(bool bForce=false)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243652)

Комментарий исходника

```
Tests if all properties tagged with Replicate were registered in GetLifetimeReplicatedProps
```

<a id="sym-1254484"></a>

## UClass::InternalCreateDefaultObjectWrapper

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4890 · prototype

```
void UClass::InternalCreateDefaultObjectWrapper() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242344)

<a id="sym-1254485"></a>

## UClass::InternalCreateImmutableDefaultObject

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4892 · prototype

```
void UClass::InternalCreateImmutableDefaultObject() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242345)

<a id="sym-1254486"></a>

## UClass::CreateDefaultObject

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4899 · prototype

```
UObject * UClass::CreateDefaultObject()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242318)

Комментарий исходника

```
Get the default object from the class, creating it if missing, if requested or under a few other circumstances
@return		the CDO for this class
```

<a id="sym-1254487"></a>

## UClass::GetReinstancedClassPathName_Impl

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4906 · function

```
FTopLevelAssetPath UClass::GetReinstancedClassPathName_Impl() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 4906–4906

```
4906 Возвращает nullptr
```

<a id="sym-1254488"></a>

## UClass::UClass

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4913 · function

```
UClass::UClass(UE::CodeGen::ConstInit::EClass,UE::CodeGen::ConstInit::FObjectParams ObjectParams,UE::CodeGen::ConstInit::FUFieldParams FieldParams,UE::CodeGen::ConstInit::FStructParams StructParams,UE::CodeGen::ConstInit::FClassParams Params)
```

AST · строки 4913–4922

```
4920 Инициализирует — : UClass(ObjectParams.SetClass(&Z_ConstInit_UClass_UClass), FieldParams, StructParams, Params)
4921 Пустое тело функции.
```

<a id="sym-1254489"></a>

## UClass::UClass

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4923 · function

```
UClass::UClass(UE::CodeGen::ConstInit::EObject,UE::CodeGen::ConstInit::FObjectParams ObjectParams,UE::CodeGen::ConstInit::FUFieldParams FieldParams,UE::CodeGen::ConstInit::FStructParams StructParams,UE::CodeGen::ConstInit::FClassParams Params)
```

AST · строки 4923–4932

```
4930 Инициализирует — : UClass(ObjectParams, FieldParams, StructParams, Params.SetWithin(&Z_ConstInit_UClass_UObject))
4931 Пустое тело функции.
```

<a id="sym-1254490"></a>

## UClass::UClass

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4933 · function

```
UClass::UClass(UE::CodeGen::ConstInit::FObjectParams ObjectParams,UE::CodeGen::ConstInit::FUFieldParams FieldParams,UE::CodeGen::ConstInit::FStructParams StructParams,UE::CodeGen::ConstInit::FClassParams Params)
```

AST · строки 4933–4972

```
4940 Инициализирует — : Super(ObjectParams, FieldParams, StructParams) , ClassConstructor(Params.ClassConstructor) , ClassVTableHelperCtorCaller(Params.ClassVTableHelperCtorCaller) , CppClassStaticFunctions(Params.CppClassStaticFunctions) , ClassUnique(0) , bCooked(false) , bLayoutChanging(false) , ClassFlags(Params.ClassFlags | CLASS_Native) , ClassCastFlags(Params.ClassCastFlags) , ClassWithin(Params.ClassWithin) #if WITH_EDITORONLY_DATA , PropertiesPendingDestruction(nullptr) #endif , CompiledInClassConfigName(Params.ConfigName) , ClassReps(ConstEval) , NetFields(ConstEval) , SparseClassData(nullptr) , SparseClassDataStruct(Params.SparseClassDataStruct) #if WITH_EDITOR , CppTypeInfo(InPlace, Params.CppClassTypeInfo) #endif , FuncMap(ConstEval) , FuncMapLock() , AllFunctionsCacheLock() , AllFunctionsCache(ConstEval) , CompiledInInterfaces(Params.Interfaces) , CompiledInNativeFunctions(Params.NativeFunctions)
4968 Если (StructParams.Super == nullptr)
4970   Вызывает checkf(Params.NativeFunctions.Num() == 0, TEXT("UObject must have no native functions because ScriptCore will try and override it"))
```

<a id="sym-1254491"></a>

## InternalConstructor

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4979 · function

```
void InternalConstructor(const FObjectInitializer & X)
```

Передаёт управление T::__DefaultConstructor с аргументами X. Сам вызов записан как отдельная инструкция.

AST · строки 4979–4982

```
4981 Вызывает T::__DefaultConstructor(X)
```

<a id="sym-1254492"></a>

## InternalVTableHelperCtorCaller

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4989 · function

```
UObject * InternalVTableHelperCtorCaller(FVTableHelper & Helper)
```

Возвращает результат T::__VTableCtorCaller с аргументами Helper. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4989–4992

```
4991 Возвращает T::__VTableCtorCaller(Helper)
```

<a id="sym-1254493"></a>

## InitializePrivateStaticClass

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 4994 · prototype

```
void InitializePrivateStaticClass(class UClass * (* TClass_StaticClassFn)(),class UClass * TClass_Super_StaticClass,class UClass * TClass_PrivateStaticClass,class UClass * TClass_WithinClass_StaticClass,const TCHAR * PackageName,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242141)

<a id="sym-1254494"></a>

## GetPrivateStaticClassBody

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5021 · prototype

```
void GetPrivateStaticClassBody(const TCHAR * PackageName,const TCHAR * Name,UClass * & ReturnClass,void (* RegisterNativeFunc)(),uint32 InSize,uint32 InAlignment,EClassFlags InClassFlags,EClassCastFlags InClassCastFlags,const TCHAR * InConfigName,UClass::ClassConstructorType InClassConstructor,UClass::ClassVTableHelperCtorCallerType InClassVTableHelperCtorCaller,FUObjectCppClassStaticFunctions && InCppClassStaticFunctions,UClass::StaticClassFunctionType InSuperClassFn,UClass::StaticClassFunctionType InWithinClassFn)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242418)

Комментарий исходника

```
Helper template allocate and construct a UClass

@param PackageName name of the package this class will be inside
@param Name of the class
@param ReturnClass reference to pointer to result. This must be PrivateStaticClass.
@param RegisterNativeFunc Native function registration function pointer.
@param InSize Size of the class
@param InAlignment Alignment of the class
@param InClassFlags Class flags
@param InClassCastFlags Class cast flags
@param InConfigName Class config name
@param InClassConstructor Class constructor function pointer
@param InClassVTableHelperCtorCaller Class constructor function for vtable pointer
@param InCppClassStaticFunctions Function pointers for the class's version of Unreal's reflected static functions
@param InSuperClassFn Super class function pointer
@param InWithinClassFn Within class function pointer
```

<a id="sym-1254495"></a>

## UScriptStruct::UScriptStruct

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5047 · function

```
UScriptStruct::UScriptStruct(UE::CodeGen::ConstInit::FObjectParams ObjectParams,UE::CodeGen::ConstInit::FUFieldParams FieldParams,UE::CodeGen::ConstInit::FStructParams StructParams,UE::CodeGen::ConstInit::FScriptStructParams Params)
```

AST · строки 5047–5058

```
5053 Инициализирует — : UStruct(ObjectParams, FieldParams, StructParams) , StructFlags(Params.StructFlags) , bPrepareCppStructOpsCompleted(false) , CppStructOps(Params.StructOps)
5057 Пустое тело функции.
```

<a id="sym-1254496"></a>

## FObjectInstancingGraph::FObjectInstancingGraph

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5102 · prototype

```
FObjectInstancingGraph::FObjectInstancingGraph(bool bDisableInstancing=false)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242657)

Комментарий исходника

```
Default Constructor 
@param bDisableInstancing - if true, start with component instancing disabled
```

<a id="sym-1254497"></a>

## FObjectInstancingGraph::FObjectInstancingGraph

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5108 · prototype

```
FObjectInstancingGraph::FObjectInstancingGraph(EObjectInstancingGraphOptions InOptions)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242658)

Комментарий исходника

```
Constructor with options
@param InOptions Additional options to modify the behavior of this graph
```

<a id="sym-1254498"></a>

## FObjectInstancingGraph::FObjectInstancingGraph

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5116 · prototype

```
FObjectInstancingGraph::FObjectInstancingGraph(class UObject * DestinationSubobjectRoot,EObjectInstancingGraphOptions InOptions=EObjectInstancingGraphOptions::None)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242659)

Комментарий исходника

```
Standard constructor

@param	DestinationSubobjectRoot	the top-level object that is being created
@param	InOptions					Additional options to modify the behavior of this graph
```

<a id="sym-1254499"></a>

## FObjectInstancingGraph::HasDestinationRoot

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5121 · function

```
bool FObjectInstancingGraph::HasDestinationRoot() const
```

AST · строки 5121–5124

```
5123 Возвращает GetDestinationRoot() != nullptr
```

<a id="sym-1254500"></a>

## FObjectInstancingGraph::GetDestinationRoot

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5129 · function

```
const UObject * FObjectInstancingGraph::GetDestinationRoot() const
```

AST · строки 5129–5132

```
5131 Возвращает DestinationRoot
```

<a id="sym-1254501"></a>

## FObjectInstancingGraph::SetDestinationRoot

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5140 · prototype

```
void FObjectInstancingGraph::SetDestinationRoot(class UObject * DestinationSubobjectRoot,class UObject * InSourceRoot=nullptr)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242660)

Комментарий исходника

```
Sets the DestinationRoot for this instancing graph.

@param	DestinationSubobjectRoot	the top-level object that is being created
@param	InSourceRoot	Archetype of DestinationSubobjectRoot
```

<a id="sym-1254502"></a>

## FObjectInstancingGraph::GetDestinationObject

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5147 · prototype

```
class:UObject * FObjectInstancingGraph::GetDestinationObject(class UObject * SourceObject)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242661)

Комментарий исходника

```
Finds the destination object instance corresponding to the specified source object.

@param	SourceObject			the object to find the corresponding instance for
```

<a id="sym-1254503"></a>

## FObjectInstancingGraph::InstancePropertyValue

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5162 · prototype

```
class:UObject * FObjectInstancingGraph::InstancePropertyValue(class UObject * SourceComponent,TNotNull<UObject * > CurrentValue,TNotNull<UObject * > Owner,EInstancePropertyValueFlags Flags=EInstancePropertyValueFlags::None)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242663)

Комментарий исходника

```
Returns the component that has SourceComponent as its archetype, instancing the component as necessary.

@param	SourceComponent		the component to find the corresponding component instance for
@param	CurrentValue		the component currently assigned as the value for the component property
							being instanced.  Used when updating archetypes to ensure that the new instanced component
							replaces the existing component instance in memory.
@param	Owner				the object that owns the component property currently being instanced;  this is NOT necessarily the object
							that should be the Outer for the new component.
@param	Flags				reinstancing flags - see EInstancePropertyValueFlags

@return	As with GetInstancedSubobject, above, but also deals with archetype creation and a few other special cases
```

<a id="sym-1254504"></a>

## FObjectInstancingGraph::AddNewObject

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5169 · prototype

```
void FObjectInstancingGraph::AddNewObject(class UObject * ObjectInstance,class UObject * InArchetype=nullptr)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242664)

Комментарий исходника

```
Adds a partially built object instance to the map(s) of source objects to their instances.
@param	ObjectInstance  Object that was just allocated, but has not been constructed yet
@param	InArchetype     Archetype of ObjectInstance
```

<a id="sym-1254505"></a>

## FObjectInstancingGraph::AddNewInstance

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5178 · prototype

```
void FObjectInstancingGraph::AddNewInstance(class UObject * ObjectInstance,class UObject * InArchetype=nullptr)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242665)

Комментарий исходника

```
Adds an object instance to the map of source objects to their instances.  If there is already a mapping for this object, it will be replaced
and the value corresponding to ObjectInstance's archetype will now point to ObjectInstance.

@param	ObjectInstance  the object that should be added as the corresopnding instance for ObjectSource
@param	InArchetype     Archetype of ObjectInstance
```

<a id="sym-1254506"></a>

## FObjectInstancingGraph::PrepopulateWithInstance

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5189 · prototype

```
void FObjectInstancingGraph::PrepopulateWithInstance(TNotNull<UObject * > ObjectInstance,TNotNull<UObject * > InArchetype)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242666)

Комментарий исходника

```
Adds an object instance to the map of source objects to their instances of the outer chain already instanciated as part of prepopulation.
We use this to pre-create the instantiation graph when subobject are re-instantiated
If there is already a mapping for this object, it will be replaced
and the value corresponding to ObjectInstance's archetype will now point to ObjectInstance.

@param	ObjectInstance  the object that should be added as the corresopnding instance for ObjectSource
@param	InArchetype     Archetype of ObjectInstance
```

<a id="sym-1254507"></a>

## FObjectInstancingGraph::RemoveInstanceFromPrepopulate

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5194 · prototype

```
void FObjectInstancingGraph::RemoveInstanceFromPrepopulate(TNotNull<UObject * > ObjectInstance)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242667)

Комментарий исходника

```
Removes an object instance from the prepopulated graph, if it exists
```

<a id="sym-1254508"></a>

## FObjectInstancingGraph::RetrieveObjectInstances

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5202 · prototype

```
void FObjectInstancingGraph::RetrieveObjectInstances(class UObject * SearchOuter,TArray<class UObject * > & out_Objects)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242668)

Комментарий исходника

```
Retrieves a list of objects that have the specified Outer

@param	SearchOuter		the object to retrieve object instances for
@param	out_Components	receives the list of objects contained by SearchOuter
```

<a id="sym-1254509"></a>

## FObjectInstancingGraph::ForEachObjectInstance

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5210 · function

```
void FObjectInstancingGraph::ForEachObjectInstance(Predicate Pred)
```

AST · строки 5210–5217

```
5212 Цикл — for (TMap<UObject*, UObject*>::TIterator It(SourceToDestinationMap); It; ++It)
5214   Объявляет — UObject* InstancedObject = It.Value();
5215   Вызывает Pred(InstancedObject)
```

<a id="sym-1254510"></a>

## FObjectInstancingGraph::EnableSubobjectInstancing

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5222 · function

```
void FObjectInstancingGraph::EnableSubobjectInstancing(bool bEnabled)
```

AST · строки 5222–5232

```
5224 Если (bEnabled)
5226   Обновляет InstancingOptions операцией &= с ~EObjectInstancingGraphOptions::DisableInstancing
5228 Иначе
5230   Обновляет InstancingOptions операцией |= с EObjectInstancingGraphOptions::DisableInstancing
```

<a id="sym-1254511"></a>

## FObjectInstancingGraph::IsSubobjectInstancingEnabled

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5237 · function

```
bool FObjectInstancingGraph::IsSubobjectInstancingEnabled() const
```

AST · строки 5237–5240

```
5239 Возвращает !(InstancingOptions & EObjectInstancingGraphOptions::DisableInstancing)
```

<a id="sym-1254512"></a>

## FObjectInstancingGraph::SetLoadingObject

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5245 · function

```
void FObjectInstancingGraph::SetLoadingObject(bool bIsLoading)
```

Выполняет присваивание bLoadingObject из bIsLoading. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 5245–5248

```
5247 Записывает в bLoadingObject значение bIsLoading
```

<a id="sym-1254513"></a>

## FObjectInstancingGraph::AddPropertyToSubobjectExclusionList

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5253 · function

```
void FObjectInstancingGraph::AddPropertyToSubobjectExclusionList(const FProperty * Property)
```

Передаёт управление SubobjectInstantiationExclusionList.Add с аргументами Property. Сам вызов записан как отдельная инструкция.

AST · строки 5253–5256

```
5255 Вызывает SubobjectInstantiationExclusionList.Add(Property)
```

<a id="sym-1254514"></a>

## FObjectInstancingGraph::IsPropertyInSubobjectExclusionList

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5261 · function

```
bool FObjectInstancingGraph::IsPropertyInSubobjectExclusionList(const FProperty * Property) const
```

Возвращает результат SubobjectInstantiationExclusionList.Contains с аргументами Property. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5261–5264

```
5263 Возвращает SubobjectInstantiationExclusionList.Contains(Property)
```

<a id="sym-1254515"></a>

## FObjectInstancingGraph::IsCreatingArchetype

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5273 · function

```
bool FObjectInstancingGraph::IsCreatingArchetype(bool bUserGeneratedOnly=true) const
```

AST · строки 5273–5277

```
5276 Возвращает bCreatingArchetype && (!bUserGeneratedOnly || !bLoadingObject)
```

<a id="sym-1254516"></a>

## FObjectInstancingGraph::IsLoadingObject

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5282 · function

```
bool FObjectInstancingGraph::IsLoadingObject() const
```

AST · строки 5282–5285

```
5284 Возвращает bLoadingObject
```

<a id="sym-1254517"></a>

## FObjectInstancingGraph::GetInstancedSubobject

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5304 · prototype

```
class:UObject * FObjectInstancingGraph::GetInstancedSubobject(class UObject * SourceSubobject,class UObject * CurrentValue,class UObject * CurrentObject,EInstancePropertyValueFlags Flags)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242662)

Комментарий исходника

```
Returns the component that has SourceComponent as its archetype, instancing the component as necessary.

@param	SourceComponent		the component to find the corresponding component instance for
@param	CurrentValue		the component currently assigned as the value for the component property
							being instanced.  Used when updating archetypes to ensure that the new instanced component
							replaces the existing component instance in memory.
@param	CurrentObject		the object that owns the component property currently being instanced;  this is NOT necessarily the object
							that should be the Outer for the new component.
@param	Flags				reinstancing flags - see EInstancePropertyValueFlags

@return	if SourceComponent is contained within SourceRoot, returns a pointer to a unique component instance corresponding to
		SourceComponent if SourceComponent is allowed to be instanced in this context, or NULL if the component isn't allowed to be
		instanced at this time (such as when we're a client and the component isn't loaded on clients)
		if SourceComponent is not contained by SourceRoot, return INVALID_OBJECT, indicating that the that has SourceComponent as its ObjectArchetype, or NULL if SourceComponent is not contained within
		SourceRoot.
```

<a id="sym-1254518"></a>

## Expose_TNameOf

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5352 · prototype

```
Expose_TNameOf(FObjectInstancingGraph)
```

[Одноимённые определения макроса](macros.md#macro-532)

<a id="sym-1254519"></a>

## Expose_TNameOf

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5354 · prototype

```
Expose_TNameOf(FObjectInstancingGraph *)
```

[Одноимённые определения макроса](macros.md#macro-532)

<a id="sym-1254520"></a>

## UFunction::GetSuperFunction

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5358 · function

```
UFunction * UFunction::GetSuperFunction() const
```

AST · строки 5358–5363

```
5360 Объявляет — UStruct* Result = GetSuperStruct();
5361 Вызывает checkSlow(!Result || Result->IsA<UFunction>())
5362 Возвращает (UFunction*)Result
```

<a id="sym-1254521"></a>

## UObject::Implements

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5372 · function

```
bool UObject::Implements() const
```

AST · строки 5372–5376

```
5374 Объявляет — UClass const* const MyClass = GetClass();
5375 Возвращает MyClass && MyClass->ImplementsInterface(T::StaticClass())
```

<a id="sym-1254522"></a>

## GetDefault

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5393 · function

```
const T * GetDefault(const UClass * Class)
```

AST · строки 5393–5397

```
5395 Вызывает check(Class->GetDefaultObject()->IsA(T::StaticClass()))
5396 Возвращает (const T*)Class->GetDefaultObject()
```

<a id="sym-1254523"></a>

## GetMutableDefault

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5409 · function

```
T * GetMutableDefault(UClass * Class)
```

AST · строки 5409–5413

```
5411 Вызывает check(Class->GetDefaultObject()->IsA(T::StaticClass()))
5412 Возвращает (T*)Class->GetDefaultObject()
```

<a id="sym-1254524"></a>

## FStructUtils::ArePropertiesTheSame

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5417 · prototype

```
bool FStructUtils::ArePropertiesTheSame(const FProperty * A,const FProperty * B,bool bCheckPropertiesNames)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242431)

<a id="sym-1254525"></a>

## FStructUtils::TheSameLayout

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5420 · prototype

```
bool FStructUtils::TheSameLayout(const UStruct * StructA,const UStruct * StructB,bool bCheckPropertiesNames=false)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242432)

Комментарий исходника

```
Do structures have exactly the same memory layout
```

<a id="sym-1254526"></a>

## FStructUtils::FindStructureInPackageChecked

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5423 · prototype

```
UStruct * FStructUtils::FindStructureInPackageChecked(const TCHAR * StructName,const TCHAR * PackageName)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242433)

Комментарий исходника

```
Locates a named structure in the package with the given name. Not expected to fail
```

<a id="sym-1254527"></a>

## FStructUtils::AttemptToFindUninitializedScriptStructMembers

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5427 · prototype

```
int32 FStructUtils::AttemptToFindUninitializedScriptStructMembers()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242279)

Комментарий исходника

```
Looks for uninitialized script struct pointers. Returns the number found
```

<a id="sym-1254528"></a>

## FStructUtils::AttemptToFindShortTypeNamesInMetaData

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5431 · prototype

```
int32 FStructUtils::AttemptToFindShortTypeNamesInMetaData()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242295)

Комментарий исходника

```
Looks for short type names within struct metadata. Returns the number found
```

<a id="sym-1254529"></a>

## TBaseStructureBase::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5445 · function

```
UScriptStruct * TBaseStructureBase::Get()
```

Возвращает результат T::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5445–5448

```
5447 Возвращает T::StaticStruct()
```

<a id="sym-1254530"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5468 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254531"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5473 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254532"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5478 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254533"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5483 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254534"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5488 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254535"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5493 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254536"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5498 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254537"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5503 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254538"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5508 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254539"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5513 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254540"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5518 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254541"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5523 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254542"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5528 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254543"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5533 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254544"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5538 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254545"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5543 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254546"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5548 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254547"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5553 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254548"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5558 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254549"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5563 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254550"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5568 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254551"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5573 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254552"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5578 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254553"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5583 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254554"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5588 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254555"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5593 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254556"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5598 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254557"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5603 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254558"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5608 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254559"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5613 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254560"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5620 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254561"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5627 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254562"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5634 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254563"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5647 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254564"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5654 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254565"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5662 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254566"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5678 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254567"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5684 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254568"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5690 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254569"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5696 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254570"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5702 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254571"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5708 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254572"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5713 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254573"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5729 · prototype

```
UScriptStruct * TBaseStructure::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242436) · [вариант 2](symbols-1243.md#sym-1242437) · [вариант 3](symbols-1243.md#sym-1242438) · [вариант 4](symbols-1243.md#sym-1242439) · [вариант 5](symbols-1243.md#sym-1242440) · [вариант 6](symbols-1243.md#sym-1242441) · [вариант 7](symbols-1243.md#sym-1242442) · [вариант 8](symbols-1243.md#sym-1242443) · [вариант 9](symbols-1243.md#sym-1242444) · [вариант 10](symbols-1243.md#sym-1242445) · [вариант 11](symbols-1243.md#sym-1242446) · [вариант 12](symbols-1243.md#sym-1242447) · [вариант 13](symbols-1243.md#sym-1242448) · [вариант 14](symbols-1243.md#sym-1242449) · [вариант 15](symbols-1243.md#sym-1242450) · [вариант 16](symbols-1243.md#sym-1242451) · [вариант 17](symbols-1243.md#sym-1242452) · [вариант 18](symbols-1243.md#sym-1242453) · [вариант 19](symbols-1243.md#sym-1242454) · [вариант 20](symbols-1243.md#sym-1242455) · [вариант 21](symbols-1243.md#sym-1242456) · [вариант 22](symbols-1243.md#sym-1242457) · [вариант 23](symbols-1243.md#sym-1242458) · [вариант 24](symbols-1243.md#sym-1242459) · [вариант 25](symbols-1243.md#sym-1242460) · [вариант 26](symbols-1243.md#sym-1242461) · [вариант 27](symbols-1243.md#sym-1242462) · [вариант 28](symbols-1243.md#sym-1242463) · [вариант 29](symbols-1243.md#sym-1242464) · [вариант 30](symbols-1243.md#sym-1242465) · [вариант 31](symbols-1243.md#sym-1242466) · [вариант 32](symbols-1243.md#sym-1242467) · [вариант 33](symbols-1243.md#sym-1242468) · [вариант 34](symbols-1243.md#sym-1242469) · [вариант 35](symbols-1243.md#sym-1242470) · [вариант 36](symbols-1243.md#sym-1242471) · [вариант 37](symbols-1243.md#sym-1242472) · [вариант 38](symbols-1243.md#sym-1242473) · [вариант 39](symbols-1243.md#sym-1242474) · [вариант 40](symbols-1243.md#sym-1242475) · [вариант 41](symbols-1243.md#sym-1242476) · [вариант 42](symbols-1243.md#sym-1242477) · [вариант 43](symbols-1243.md#sym-1242478) · [вариант 44](symbols-1243.md#sym-1242479)

<a id="sym-1254574"></a>

## UE_DECLARE_CORE_VARIANT_TYPE

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5743 · prototype

```
UE_DECLARE_CORE_VARIANT_TYPE(Vector2,Vector2D)
```

[Одноимённые определения макроса](macros.md#macro-1920)

<a id="sym-1254575"></a>

## UE_DECLARE_CORE_VARIANT_TYPE

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5744 · prototype

```
UE_DECLARE_CORE_VARIANT_TYPE(Vector3,Vector)
```

[Одноимённые определения макроса](macros.md#macro-1920)

<a id="sym-1254576"></a>

## UE_DECLARE_CORE_VARIANT_TYPE

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5745 · prototype

```
UE_DECLARE_CORE_VARIANT_TYPE(Vector4,Vector4)
```

[Одноимённые определения макроса](macros.md#macro-1920)

<a id="sym-1254577"></a>

## UE_DECLARE_CORE_VARIANT_TYPE

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5746 · prototype

```
UE_DECLARE_CORE_VARIANT_TYPE(Plane4,Plane)
```

[Одноимённые определения макроса](macros.md#macro-1920)

<a id="sym-1254578"></a>

## UE_DECLARE_CORE_VARIANT_TYPE

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5747 · prototype

```
UE_DECLARE_CORE_VARIANT_TYPE(Quat4,Quat)
```

[Одноимённые определения макроса](macros.md#macro-1920)

<a id="sym-1254579"></a>

## UE_DECLARE_CORE_VARIANT_TYPE

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5748 · prototype

```
UE_DECLARE_CORE_VARIANT_TYPE(Rotator3,Rotator)
```

[Одноимённые определения макроса](macros.md#macro-1920)

<a id="sym-1254580"></a>

## UE_DECLARE_CORE_VARIANT_TYPE

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5749 · prototype

```
UE_DECLARE_CORE_VARIANT_TYPE(Transform3,Transform)
```

[Одноимённые определения макроса](macros.md#macro-1920)

<a id="sym-1254581"></a>

## UE_DECLARE_CORE_VARIANT_TYPE

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5750 · prototype

```
UE_DECLARE_CORE_VARIANT_TYPE(Matrix44,Matrix)
```

[Одноимённые определения макроса](macros.md#macro-1920)

<a id="sym-1254582"></a>

## UE_DECLARE_CORE_VARIANT_TYPE

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5751 · prototype

```
UE_DECLARE_CORE_VARIANT_TYPE(Box2,Box2D)
```

[Одноимённые определения макроса](macros.md#macro-1920)

<a id="sym-1254583"></a>

## UE_DECLARE_CORE_VARIANT_TYPE

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5752 · prototype

```
UE_DECLARE_CORE_VARIANT_TYPE(Ray3,Ray)
```

[Одноимённые определения макроса](macros.md#macro-1920)

<a id="sym-1254584"></a>

## UE_DECLARE_CORE_VARIANT_TYPE

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 5753 · prototype

```
UE_DECLARE_CORE_VARIANT_TYPE(Sphere3,Sphere)
```

[Одноимённые определения макроса](macros.md#macro-1920)

<a id="sym-1254585"></a>

## FClassTree::AddChildClass

Source/Runtime/CoreUObject/Public/UObject/ClassTree.h, строка 48 · function

```
bool FClassTree::AddChildClass(UClass * ChildClass)
```

AST · строки 48–86

```
50 Вызывает check(ChildClass)
53 Если ( ChildClass == Class )
54   Возвращает true
59 Если ( !ChildClass->IsChildOf(Class) )
61   Если ( Parent )
63     Если ( ChildClass != Parent->GetClass() && // if our parent node's class is not the same as the new class Class->IsChildOf(ChildClass) )
67       Вызывает Parent->ReplaceChild(ChildClass,this)
68       Возвращает true
72   Возвращает false
76 Цикл — for ( int32 ChildIndex = 0; ChildIndex < Children.Num(); ChildIndex++ )
78   Если ( Children[ChildIndex]->AddChildClass(ChildClass) )
79     Возвращает 1
83 Объявляет — FClassTree* NewChild = new FClassTree( ChildClass );
84 Вызывает AddChildNode(NewChild)
85 Возвращает 1
```

<a id="sym-1254586"></a>

## FClassTree::AddChildNode

Source/Runtime/CoreUObject/Public/UObject/ClassTree.h, строка 97 · function

```
int32 FClassTree::AddChildNode(FClassTree * NewChild)
```

AST · строки 97–121

```
99 Вызывает check(NewChild)
101 Записывает в NewChild->Parent значение this
102 Объявляет — int32 i = Children.Find(NewChild);
103 Если ( i == INDEX_NONE )
105   Цикл — for ( i = 0; i < Children.Num(); i++ )
107     Объявляет — FClassTree* Child = Children[i];
110     Если ( FCString::Stricmp(*Child->GetClass()->GetName(), *NewChild->GetClass()->GetName()) >= 0 )
112       Выходит из ближайшего цикла или switch — break;
116   Вызывает Children.InsertUninitialized(i)
117   Записывает в Children[i] значение NewChild
120 Возвращает i
```

<a id="sym-1254587"></a>

## FClassTree::ReplaceChild

Source/Runtime/CoreUObject/Public/UObject/ClassTree.h, строка 132 · function

```
void FClassTree::ReplaceChild(UClass * NewChild,FClassTree * CurrentChild)
```

AST · строки 132–162

```
134 Объявляет — FClassTree* NewChildNode = new FClassTree( NewChild );
137 Объявляет — int32 OldIndex = Children.Find(CurrentChild);
140 Вызывает Children.RemoveAt(OldIndex)
143 Цикл — for ( int32 ChildIndex = Children.Num() - 1; ChildIndex >= 0; ChildIndex-- )
145   Объявляет — FClassTree* ChildNode = Children[ChildIndex];
146   Объявляет — UClass* ChildClass = ChildNode->GetClass();
147   Если ( ChildClass->IsChildOf(NewChild) )
150     Вызывает Children.RemoveAt(ChildIndex)
153     Вызывает NewChildNode->AddChildNode(ChildNode)
158 Объявляет — int32 NewIndex = AddChildNode(NewChildNode);
161 Вызывает Children[NewIndex]->AddChildNode(CurrentChild)
```

<a id="sym-1254588"></a>

## FClassTree::GetNode

Source/Runtime/CoreUObject/Public/UObject/ClassTree.h, строка 173 · function

```
FClassTree * FClassTree::GetNode(UClass * SearchClass,bool bBruteForce)
```

AST · строки 173–191

```
175 Объявляет — FClassTree* Result(NULL);
177 Если ( SearchClass == Class )
178   Записывает в Result значение this
180 Иначе
180   Если ( bBruteForce || SearchClass->IsChildOf(Class) )
182     Цикл — for ( int32 i = 0; i < Children.Num(); i++ )
184       Записывает в Result значение Children[i]->GetNode(SearchClass,bBruteForce)
185       Если ( Result != NULL )
186         Выходит из ближайшего цикла или switch — break;
190 Возвращает Result
```

<a id="sym-1254589"></a>

## FClassTree::FindChildIndex

Source/Runtime/CoreUObject/Public/UObject/ClassTree.h, строка 201 · function

```
int32 FClassTree::FindChildIndex(UClass * SearchClass) const
```

AST · строки 201–210

```
203 Цикл — for ( int32 i = 0; i < Children.Num(); i++ )
205   Если ( Children[i]->GetClass() == SearchClass )
206     Возвращает i
209 Возвращает INDEX_NONE
```

<a id="sym-1254590"></a>

## FClassTree::PopulateTree

Source/Runtime/CoreUObject/Public/UObject/ClassTree.h, строка 219 · function

```
void FClassTree::PopulateTree()
```

AST · строки 219–226

```
221 Объявляет — FClassTree* RootNode = GetRootNode();
222 Цикл — for ( TObjectIterator<UClass> It; It; ++It )
224   Вызывает RootNode->AddClass(*It)
```

<a id="sym-1254591"></a>

## FClassTree::AddClass

Source/Runtime/CoreUObject/Public/UObject/ClassTree.h, строка 241 · function

```
bool FClassTree::AddClass(UClass * ChildClass)
```

AST · строки 241–249

```
245 Объявляет — FClassTree* ReceivingNode;
246 Цикл — for ( ReceivingNode = this; ReceivingNode->Parent != NULL; ReceivingNode = ReceivingNode->Parent )
246   Операция — ;
248 Возвращает ReceivingNode->AddChildClass(ChildClass)
```

<a id="sym-1254592"></a>

## FClassTree::GetClass

Source/Runtime/CoreUObject/Public/UObject/ClassTree.h, строка 256 · function

```
UClass * FClassTree::GetClass() const
```

AST · строки 256–259

```
258 Возвращает Class
```

<a id="sym-1254593"></a>

## FClassTree::FScopedRecurseDepthCounter::FScopedRecurseDepthCounter

Source/Runtime/CoreUObject/Public/UObject/ClassTree.h, строка 265 · function

```
FClassTree::FScopedRecurseDepthCounter::FScopedRecurseDepthCounter(int32 * InCounter)
```

AST · строки 265–269

```
266 Инициализирует — : Counter(InCounter)
268 Операция — (*Counter)++
```

<a id="sym-1254594"></a>

## FClassTree::FScopedRecurseDepthCounter::~FScopedRecurseDepthCounter

Source/Runtime/CoreUObject/Public/UObject/ClassTree.h, строка 270 · function

```
FClassTree::FScopedRecurseDepthCounter::~FScopedRecurseDepthCounter()
```

AST · строки 270–273

```
272 Операция — (*Counter)--
```

<a id="sym-1254595"></a>

## FClassTree::GetChildClasses

Source/Runtime/CoreUObject/Public/UObject/ClassTree.h, строка 283 · function

```
void FClassTree::GetChildClasses(TArray<FClassTree * > & ChildClasses,bool bRecurse=false)
```

AST · строки 283–303

```
285 Объявляет — static int32 RecurseDepth = 0;
286 Если (RecurseDepth == 0)
288   Вызывает ChildClasses.Empty()
290 Цикл — for ( int32 i = 0; i < Children.Num(); i++ )
292   Вызывает ChildClasses.Add( Children[i] )
295 Если ( bRecurse )
297   Объявляет — FScopedRecurseDepthCounter Counter(&RecurseDepth);
298   Цикл — for ( int32 i = 0; i < Children.Num(); i++ )
300     Вызывает Children[i]->GetChildClasses(ChildClasses, bRecurse)
```

<a id="sym-1254596"></a>

## FClassTree::GetChildClasses

Source/Runtime/CoreUObject/Public/UObject/ClassTree.h, строка 311 · function

```
void FClassTree::GetChildClasses(TArray<const FClassTree * > & ChildClasses,bool bRecurse=false) const
```

AST · строки 311–331

```
313 Объявляет — static int32 RecurseDepth = 0;
314 Если (RecurseDepth == 0)
316   Вызывает ChildClasses.Empty()
318 Цикл — for ( int32 i = 0; i < Children.Num(); i++ )
320   Вызывает ChildClasses.Add( Children[i] )
323 Если ( bRecurse )
325   Объявляет — FScopedRecurseDepthCounter Counter(&RecurseDepth);
326   Цикл — for ( int32 i = 0; i < Children.Num(); i++ )
328     Вызывает Children[i]->GetChildClasses(ChildClasses, bRecurse)
```

<a id="sym-1254597"></a>

## FClassTree::GetChildClasses

Source/Runtime/CoreUObject/Public/UObject/ClassTree.h, строка 342 · function

```
void FClassTree::GetChildClasses(TArray<UClass * > & ChildClasses,const Comparator & Mask,bool bRecurse=false) const
```

AST · строки 342–357

```
344 Цикл — for ( int32 i = 0; i < Children.Num(); i++ )
346   Объявляет — FClassTree* ChildNode = Children[i];
347   Если ( Mask(ChildNode->GetClass()) )
349     Вызывает ChildClasses.Add( ChildNode->GetClass() )
352   Если ( bRecurse )
354     Вызывает ChildNode->GetChildClasses(ChildClasses, Mask, bRecurse)
```

<a id="sym-1254598"></a>

## FClassTree::GenerateMaskedClassTree

Source/Runtime/CoreUObject/Public/UObject/ClassTree.h, строка 373 · function

```
FClassTree * FClassTree::GenerateMaskedClassTree(const Comparator & Mask) const
```

AST · строки 373–391

```
375 Объявляет — FClassTree* ResultTree = NULL;
376 Если ( Mask.IsValidClass(this) )
378   Записывает в ResultTree значение new FClassTree(Class)
379   Цикл — for ( int32 ChildIndex = 0; ChildIndex < Children.Num(); ChildIndex++ )
381     Объявляет — FClassTree* ChildNode = Children[ChildIndex]->GenerateMaskedClassTree(Mask);
382     Если ( ChildNode != NULL )
384       Записывает в ChildNode->Parent значение ResultTree
385       Вызывает ResultTree->Children.Add(ChildNode)
390 Возвращает ResultTree
```

<a id="sym-1254599"></a>

## FClassTree::GetRootNode

Source/Runtime/CoreUObject/Public/UObject/ClassTree.h, строка 396 · function

```
FClassTree * FClassTree::GetRootNode()
```

AST · строки 396–401

```
398 Объявляет — FClassTree* RootNode;
399 Цикл — for ( RootNode = this; RootNode->Parent != NULL; RootNode = RootNode->Parent )
399   Операция — ;
400 Возвращает RootNode
```

<a id="sym-1254600"></a>

## FClassTree::GetRootNode

Source/Runtime/CoreUObject/Public/UObject/ClassTree.h, строка 406 · function

```
const FClassTree * FClassTree::GetRootNode() const
```

AST · строки 406–411

```
408 Объявляет — const FClassTree* RootNode;
409 Цикл — for ( RootNode = this; RootNode->Parent != NULL; RootNode = RootNode->Parent )
409   Операция — ;
410 Возвращает RootNode
```

<a id="sym-1254601"></a>

## FClassTree::GetNode

Source/Runtime/CoreUObject/Public/UObject/ClassTree.h, строка 420 · function

```
FClassTree * FClassTree::GetNode(UClass * SearchClass)
```

Возвращает результат GetNode с аргументами SearchClass,false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 420–423

```
422 Возвращает GetNode(SearchClass,false)
```

<a id="sym-1254602"></a>

## FClassTree::FindNode

Source/Runtime/CoreUObject/Public/UObject/ClassTree.h, строка 432 · function

```
const FClassTree * FClassTree::FindNode(UClass * SearchClass) const
```

AST · строки 432–447

```
434 Если ( SearchClass == Class )
435   Возвращает this
437 Если (!SearchClass->IsChildOf(Class))
438   Возвращает NULL
440 Перебор — for (auto Child : Children)
442   Если (auto Result = Child->FindNode(SearchClass))
443     Возвращает Result
446 Возвращает NULL
```

<a id="sym-1254603"></a>

## FClassTree::ChangeParentClass

Source/Runtime/CoreUObject/Public/UObject/ClassTree.h, строка 457 · function

```
bool FClassTree::ChangeParentClass(UClass * SearchClass,UClass * InNewParentClass=NULL)
```

AST · строки 457–499

```
461 Если ( Parent != NULL )
463   Объявляет — FClassTree* ReceivingNode;
464   Цикл — for ( ReceivingNode = this; ReceivingNode->Parent != NULL; ReceivingNode = ReceivingNode->Parent )
464     Операция — ;
466   Возвращает ReceivingNode->ChangeParentClass(SearchClass)
469 Вызывает check(SearchClass)
471 Объявляет — UClass* NewParentClass = InNewParentClass ? InNewParentClass : SearchClass->GetSuperClass();
474 Объявляет — FClassTree* NewParentNode = GetNode(NewParentClass);
475 Если (!NewParentNode)
478   Если (!AddClass(NewParentClass))
479     Возвращает false
481   Записывает в NewParentNode значение GetNode(NewParentClass)
483 Вызывает check(NewParentNode)
486 Если (FClassTree* ClassNode = GetNode(SearchClass,true))
489   Если (ClassNode->Parent)
491     Вызывает ClassNode->Parent->Children.RemoveSingle(ClassNode)
495   Возвращает NewParentNode->AddChildNode(ClassNode) != INDEX_NONE
498 Возвращает AddClass(SearchClass)
```

<a id="sym-1254604"></a>

## FClassTree::Num

Source/Runtime/CoreUObject/Public/UObject/ClassTree.h, строка 507 · function

```
int32 FClassTree::Num() const
```

AST · строки 507–516

```
509 Объявляет — int32 Count = 1;
510 Цикл — for ( int32 i = 0; i < Children.Num(); i++ )
512   Обновляет Count операцией += с Children[i]->Num()
515 Возвращает Count
```

<a id="sym-1254605"></a>

## FClassTree::Validate

Source/Runtime/CoreUObject/Public/UObject/ClassTree.h, строка 521 · function

```
void FClassTree::Validate() const
```

AST · строки 521–553

```
523 Если ( Parent == NULL )
526   Вызывает check(Class==UObject::StaticClass())
530 Иначе
530   Если ( Parent->GetClass() == UObject::StaticClass() )
532     Объявляет — TArray<const FClassTree*> ChildClasses;
533     Вызывает Parent->GetChildClasses(ChildClasses)
535     Цикл — for ( int32 i = 0; i < ChildClasses.Num(); i++ )
538       Если ( ChildClasses[i] != this )
540         Объявляет — UClass* OtherClass = ChildClasses[i]->GetClass();
541         Вызывает check(OtherClass)
544         Вызывает check(!Class->IsChildOf(OtherClass))
548   Иначе
551     Вызывает check(Class->GetSuperClass() == Parent->GetClass())
```

<a id="sym-1254606"></a>

## FClassTree::FClassTree

Source/Runtime/CoreUObject/Public/UObject/ClassTree.h, строка 560 · function

```
FClassTree::FClassTree(UClass * BaseClass)
```

AST · строки 560–563

```
560 Инициализирует — : Class(BaseClass), Parent(NULL)
562 Вызывает check(Class)
```

<a id="sym-1254607"></a>

## FClassTree::~FClassTree

Source/Runtime/CoreUObject/Public/UObject/ClassTree.h, строка 568 · function

```
FClassTree::~FClassTree()
```

AST · строки 568–583

```
570 Записывает в Class значение NULL
573 Цикл — for ( int32 i = 0; i < Children.Num(); i++ )
575   Объявляет — FClassTree* p = Children[i];
576   Если ( p != NULL )
578     Операция — delete p
582 Вызывает Children.Empty()
```

<a id="sym-1254608"></a>

## FClassTree::DumpClassTree

Source/Runtime/CoreUObject/Public/UObject/ClassTree.h, строка 585 · function

```
void FClassTree::DumpClassTree(int32 IndentCount,FOutputDevice & Ar)
```

AST · строки 585–593

```
587 Вызывает Ar.Logf(TEXT("%s%s"), FCString::Spc(IndentCount), *Class->GetName())
588 Цикл — for ( int32 ChildIndex = 0; ChildIndex < Children.Num(); ChildIndex++ )
590   Объявляет — FClassTree* ChildNode = Children[ChildIndex];
591   Вызывает ChildNode->DumpClassTree(IndentCount + 2, Ar)
```

<a id="sym-1254609"></a>

## FClassTree::NumChildren

Source/Runtime/CoreUObject/Public/UObject/ClassTree.h, строка 600 · function

```
UE_FORCEINLINE_HINT int32 FClassTree::NumChildren() const
```

Возвращает результат Children.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 600–603

```
602 Возвращает Children.Num()
```

<a id="sym-1254610"></a>

## FClassTree::GetChild

Source/Runtime/CoreUObject/Public/UObject/ClassTree.h, строка 605 · function

```
UE_FORCEINLINE_HINT const FClassTree * FClassTree::GetChild(int32 Index) const
```

Возвращает результат индексирования Children значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Children.

AST · строки 605–608

```
607 Возвращает Children[Index]
```

<a id="sym-1254611"></a>

## UE::CodeGen::ConstInit::FCompiledInObjectReference::IsEncodedRef

Source/Runtime/CoreUObject/Public/UObject/CompiledInObjectPtr.h, строка 61 · function

```
bool UE::CodeGen::ConstInit::FCompiledInObjectReference::IsEncodedRef(UPTRINT InEncoded)
```

AST · строки 61–64

```
63 Возвращает (InEncoded & CompiledInRefMask) == CompiledInRefMask
```

<a id="sym-1254612"></a>

## UE::CodeGen::ConstInit::FCompiledInObjectReference::FromEncoded

Source/Runtime/CoreUObject/Public/UObject/CompiledInObjectPtr.h, строка 67 · function

```
FCompiledInObjectReference UE::CodeGen::ConstInit::FCompiledInObjectReference::FromEncoded(UPTRINT InEncoded)
```

AST · строки 67–73

```
69 Обновляет InEncoded операцией >>= с CompiledInRefShift
70 Объявляет — uint32 ModuleId = InEncoded >> NumObjectIdBits;
71 Объявляет — uint32 ObjectId = InEncoded & MaskObjectId;
72 Возвращает { .ModuleId = ModuleId, .ObjectId = ObjectId }
```

<a id="sym-1254613"></a>

## UE::CodeGen::ConstInit::FCompiledInObjectReference::GetEncoded

Source/Runtime/CoreUObject/Public/UObject/CompiledInObjectPtr.h, строка 76 · function

```
UPTRINT UE::CodeGen::ConstInit::FCompiledInObjectReference::GetEncoded() const
```

AST · строки 76–80

```
78 Объявляет — const UPTRINT CombinedId = ((UPTRINT)ModuleId << NumObjectIdBits) | ObjectId;
79 Возвращает (CombinedId << CompiledInRefShift) | CompiledInRefMask
```

<a id="sym-1254614"></a>

## UE::CodeGen::ConstInit::FCompiledInObjectPtr::FCompiledInObjectPtr

Source/Runtime/CoreUObject/Public/UObject/CompiledInObjectPtr.h, строка 86 · prototype

```
UE::CodeGen::ConstInit::FCompiledInObjectPtr::FCompiledInObjectPtr()
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1254615"></a>

## UE::CodeGen::ConstInit::FCompiledInObjectPtr::FCompiledInObjectPtr

Source/Runtime/CoreUObject/Public/UObject/CompiledInObjectPtr.h, строка 87 · function

```
UE::CodeGen::ConstInit::FCompiledInObjectPtr::FCompiledInObjectPtr(FCompiledInObjectReference InRef)
```

AST · строки 87–90

```
88 Инициализирует — : Encoded(InRef.GetEncoded())
89 Пустое тело функции.
```

<a id="sym-1254616"></a>

## UE::CodeGen::ConstInit::FCompiledInObjectPtr::FCompiledInObjectPtr

Source/Runtime/CoreUObject/Public/UObject/CompiledInObjectPtr.h, строка 91 · prototype

```
UE::CodeGen::ConstInit::FCompiledInObjectPtr::FCompiledInObjectPtr(const FCompiledInObjectPtr &)
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1254617"></a>

## UE::CodeGen::ConstInit::FCompiledInObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/CompiledInObjectPtr.h, строка 92 · prototype

```
FCompiledInObjectPtr & UE::CodeGen::ConstInit::FCompiledInObjectPtr::operator =(const FCompiledInObjectPtr &)
```

Явное объявление · строки 92–92

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1254618"></a>

## UE::CodeGen::ConstInit::FCompiledInObjectPtr::IsUnset

Source/Runtime/CoreUObject/Public/UObject/CompiledInObjectPtr.h, строка 94 · function

```
bool UE::CodeGen::ConstInit::FCompiledInObjectPtr::IsUnset() const
```

AST · строки 94–97

```
96 Возвращает !FCompiledInObjectReference::IsEncodedRef(Encoded)
```

<a id="sym-1254619"></a>

## UE::CodeGen::ConstInit::FCompiledInObjectPtr::IsEncodedRef

Source/Runtime/CoreUObject/Public/UObject/CompiledInObjectPtr.h, строка 99 · function

```
bool UE::CodeGen::ConstInit::FCompiledInObjectPtr::IsEncodedRef() const
```

Возвращает результат FCompiledInObjectReference::IsEncodedRef с аргументами Encoded. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает FCompiledInObjectReference::IsEncodedRef(Encoded)
```

<a id="sym-1254620"></a>

## UE::CodeGen::ConstInit::FCompiledInObjectPtr::GetDecoded

Source/Runtime/CoreUObject/Public/UObject/CompiledInObjectPtr.h, строка 104 · function

```
FCompiledInObjectReference UE::CodeGen::ConstInit::FCompiledInObjectPtr::GetDecoded() const
```

Возвращает результат FCompiledInObjectReference::FromEncoded с аргументами Encoded. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает FCompiledInObjectReference::FromEncoded(Encoded)
```

<a id="sym-1254621"></a>

## UE::CodeGen::ConstInit::TCompiledInObjectPtr::TCompiledInObjectPtr

Source/Runtime/CoreUObject/Public/UObject/CompiledInObjectPtr.h, строка 132 · prototype

```
UE::CodeGen::ConstInit::TCompiledInObjectPtr::TCompiledInObjectPtr()
```

Явное объявление · строки 132–132

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1254622"></a>

## UE::CodeGen::ConstInit::TCompiledInObjectPtr::TCompiledInObjectPtr

Source/Runtime/CoreUObject/Public/UObject/CompiledInObjectPtr.h, строка 133 · prototype

```
UE::CodeGen::ConstInit::TCompiledInObjectPtr::TCompiledInObjectPtr(const TCompiledInObjectPtr &)
```

Явное объявление · строки 133–133

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1254623"></a>

## UE::CodeGen::ConstInit::TCompiledInObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/CompiledInObjectPtr.h, строка 134 · prototype

```
TCompiledInObjectPtr & UE::CodeGen::ConstInit::TCompiledInObjectPtr::operator =(const TCompiledInObjectPtr &)
```

Явное объявление · строки 134–134

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1254624"></a>

## UE::CodeGen::ConstInit::TCompiledInObjectPtr::TCompiledInObjectPtr

Source/Runtime/CoreUObject/Public/UObject/CompiledInObjectPtr.h, строка 138 · function

```
requires (UE::CConvertibleTo<U,T * > &&!UE::CSameAs<T,U>) UE::CodeGen::ConstInit::TCompiledInObjectPtr::TCompiledInObjectPtr(U && InPtr)
```

AST · строки 138–141

```
139 Инициализирует — : Pointer(InPtr)
140 Пустое тело функции.
```

<a id="sym-1254625"></a>

## UE::CodeGen::ConstInit::TCompiledInObjectPtr::TCompiledInObjectPtr

Source/Runtime/CoreUObject/Public/UObject/CompiledInObjectPtr.h, строка 144 · function

```
UE::CodeGen::ConstInit::TCompiledInObjectPtr::TCompiledInObjectPtr(FCompiledInObjectReference InRef)
```

AST · строки 144–147

```
145 Инициализирует — : CompiledInPtr(InRef)
146 Пустое тело функции.
```

<a id="sym-1254626"></a>

## UE::CodeGen::ConstInit::TCompiledInObjectPtr::operator T*

Source/Runtime/CoreUObject/Public/UObject/CompiledInObjectPtr.h, строка 150 · function

```
UE::CodeGen::ConstInit::TCompiledInObjectPtr::operator T*() const
```

Возвращает результат GetPointer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 150–153

```
152 Возвращает GetPointer()
```

<a id="sym-1254627"></a>

## UE::CodeGen::ConstInit::TCompiledInObjectPtr::operator ->

Source/Runtime/CoreUObject/Public/UObject/CompiledInObjectPtr.h, строка 155 · function

```
T * UE::CodeGen::ConstInit::TCompiledInObjectPtr::operator ->()
```

Возвращает результат GetPointer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает GetPointer()
```

<a id="sym-1254628"></a>

## UE::CodeGen::ConstInit::TCompiledInObjectPtr::operator ->

Source/Runtime/CoreUObject/Public/UObject/CompiledInObjectPtr.h, строка 160 · function

```
const T * UE::CodeGen::ConstInit::TCompiledInObjectPtr::operator ->() const
```

Возвращает результат GetPointer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает GetPointer()
```

<a id="sym-1254629"></a>

## UE::CodeGen::ConstInit::TCompiledInObjectPtr::operator *

Source/Runtime/CoreUObject/Public/UObject/CompiledInObjectPtr.h, строка 165 · function

```
T & UE::CodeGen::ConstInit::TCompiledInObjectPtr::operator *()
```

Границы Ctags · строки 165–168

```
167 Возвращает *GetPointer()
```

<a id="sym-1254630"></a>

## UE::CodeGen::ConstInit::TCompiledInObjectPtr::operator *

Source/Runtime/CoreUObject/Public/UObject/CompiledInObjectPtr.h, строка 170 · function

```
const T & UE::CodeGen::ConstInit::TCompiledInObjectPtr::operator *() const
```

Границы Ctags · строки 170–173

```
172 Возвращает *GetPointer()
```

<a id="sym-1254631"></a>

## UE::CodeGen::ConstInit::TCompiledInObjectPtr::GetPointer

Source/Runtime/CoreUObject/Public/UObject/CompiledInObjectPtr.h, строка 175 · function

```
T * UE::CodeGen::ConstInit::TCompiledInObjectPtr::GetPointer() const
```

AST · строки 175–179

```
177 Вызывает check(!IsEncodedRef())
178 Возвращает reinterpret_cast<T*>(Pointer)
```

<a id="sym-1254632"></a>

## UE::CodeGen::ConstInit::TCompiledInObjectPtr::IsEncodedRef

Source/Runtime/CoreUObject/Public/UObject/CompiledInObjectPtr.h, строка 181 · function

```
bool UE::CodeGen::ConstInit::TCompiledInObjectPtr::IsEncodedRef() const
```

Возвращает результат CompiledInPtr.IsEncodedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–184

```
183 Возвращает CompiledInPtr.IsEncodedRef()
```

<a id="sym-1254633"></a>

## UE::CodeGen::ConstInit::TCompiledInObjectPtr::GetDecoded

Source/Runtime/CoreUObject/Public/UObject/CompiledInObjectPtr.h, строка 186 · function

```
FCompiledInObjectReference UE::CodeGen::ConstInit::TCompiledInObjectPtr::GetDecoded() const
```

Возвращает результат CompiledInPtr.GetDecoded без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает CompiledInPtr.GetDecoded()
```

<a id="sym-1254634"></a>

## UE::CodeGen::ConstInit::TCompiledInObjectPtr::IsUnset

Source/Runtime/CoreUObject/Public/UObject/CompiledInObjectPtr.h, строка 191 · function

```
bool UE::CodeGen::ConstInit::TCompiledInObjectPtr::IsUnset() const
```

Результат определяет оператор == для левого операнда Pointer и правого операнда nullptr.

AST · строки 191–194

```
193 Возвращает Pointer == nullptr
```

<a id="sym-1254635"></a>

## UE::CodeGen::ConstInit::TCompiledInObjectPtr::operator bool

Source/Runtime/CoreUObject/Public/UObject/CompiledInObjectPtr.h, строка 196 · function

```
UE::CodeGen::ConstInit::TCompiledInObjectPtr::operator bool() const
```

Границы Ctags · строки 196–199

```
198 Возвращает !IsUnset()
```

<a id="sym-1254636"></a>

## UE::CodeGen::ConstInit::TCompiledInObjectPtr::operator ==

Source/Runtime/CoreUObject/Public/UObject/CompiledInObjectPtr.h, строка 201 · function

```
bool UE::CodeGen::ConstInit::TCompiledInObjectPtr::operator ==(TYPE_OF_NULLPTR)
```

Возвращает результат IsUnset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–204

```
203 Возвращает IsUnset()
```

<a id="sym-1254637"></a>

## UE::CodeGen::ConstInit::TCompiledInObjectPtr::operator !=

Source/Runtime/CoreUObject/Public/UObject/CompiledInObjectPtr.h, строка 206 · function

```
bool UE::CodeGen::ConstInit::TCompiledInObjectPtr::operator !=(TYPE_OF_NULLPTR)
```

AST · строки 206–209

```
208 Возвращает !IsUnset()
```

<a id="sym-1254638"></a>

## UE::Private::AsStructBaseChain

Source/Runtime/CoreUObject/Public/UObject/CompiledInObjectPtr.h, строка 224 · function

```
UE::CodeGen::ConstInit::TCompiledInObjectPtr<const FStructBaseChain> UE::Private::AsStructBaseChain(UE::CodeGen::ConstInit::FCompiledInObjectReference Ptr)
```

AST · строки 224–227

```
226 Возвращает UE::CodeGen::ConstInit::TCompiledInObjectPtr<const std::conditional_t<std::is_void_v<Dummy>, FStructBaseChain, FStructBaseChain>>(Ptr)
```

<a id="sym-1254639"></a>

## ConstructorHelpersInternal::FindOrLoadObject

Source/Runtime/CoreUObject/Public/UObject/ConstructorHelpers.h, строка 16 · function

```
T * ConstructorHelpersInternal::FindOrLoadObject(FString & PathName,uint32 LoadFlags)
```

AST · строки 16–41

```
19 Объявляет — int32 PackageDelimPos = INDEX_NONE;
20 Вызывает PathName.FindChar( TCHAR('.'), PackageDelimPos )
21 Если ( PackageDelimPos == INDEX_NONE )
23   Объявляет — int32 ObjectNameStart = INDEX_NONE;
24   Вызывает PathName.FindLastChar( TCHAR('/'), ObjectNameStart )
25   Если ( ObjectNameStart != INDEX_NONE )
27     Объявляет — const FString ObjectName = PathName.Mid( ObjectNameStart+1 );
28     Обновляет PathName операцией += с TCHAR('.')
29     Обновляет PathName операцией += с ObjectName
33 Объявляет — UClass* Class = T::StaticClass();
34 Вызывает Class->GetDefaultObject()
35 Объявляет — T* ObjectPtr = LoadObject<T>(NULL, *PathName, nullptr, LoadFlags);
36 Если (ObjectPtr)
38   Вызывает ObjectPtr->AddToRoot()
40 Возвращает ObjectPtr
```

<a id="sym-1254640"></a>

## ConstructorHelpersInternal::FindOrLoadObject

Source/Runtime/CoreUObject/Public/UObject/ConstructorHelpers.h, строка 44 · prototype

```
UPackage * ConstructorHelpersInternal::FindOrLoadObject(FString & PathName,uint32 LoadFlags)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242613)

<a id="sym-1254641"></a>

## ConstructorHelpersInternal::FindOrLoadClass

Source/Runtime/CoreUObject/Public/UObject/ConstructorHelpers.h, строка 46 · function

```
UClass * ConstructorHelpersInternal::FindOrLoadClass(FString & PathName,UClass * BaseClass)
```

AST · строки 46–70

```
49 Объявляет — int32 PackageDelimPos = INDEX_NONE;
50 Вызывает PathName.FindChar(TCHAR('.'), PackageDelimPos)
51 Если (PackageDelimPos == INDEX_NONE)
53   Объявляет — int32 ObjectNameStart = INDEX_NONE;
54   Вызывает PathName.FindLastChar(TCHAR('/'), ObjectNameStart)
55   Если (ObjectNameStart != INDEX_NONE)
57     Объявляет — const FString ObjectName = PathName.Mid(ObjectNameStart + 1);
58     Обновляет PathName операцией += с TCHAR('.')
59     Обновляет PathName операцией += с ObjectName
60     Обновляет PathName операцией += с TCHAR('_')
61     Обновляет PathName операцией += с TCHAR('C')
64 Объявляет — UClass* LoadedClass = StaticLoadClass(BaseClass, NULL, *PathName);
65 Если (LoadedClass)
67   Вызывает LoadedClass->AddToRoot()
69 Возвращает LoadedClass
```

<a id="sym-1254642"></a>

## ConstructorHelpers::FObjectFinder::FObjectFinder

Source/Runtime/CoreUObject/Public/UObject/ConstructorHelpers.h, строка 80 · function

```
ConstructorHelpers::FObjectFinder::FObjectFinder(const TCHAR * ObjectToFind,uint32 InLoadFlags=LOAD_None)
```

AST · строки 80–88

```
82 Вызывает CheckIfIsInConstructor(ObjectToFind)
83 Объявляет — FString PathName(ObjectToFind);
84 Вызывает StripObjectClass(PathName,true)
86 Записывает в Object значение ConstructorHelpersInternal::FindOrLoadObject<T>(PathName, InLoadFlags)
87 Вызывает ValidateObject( Object, PathName, ObjectToFind )
```

<a id="sym-1254643"></a>

## ConstructorHelpers::FObjectFinder::Succeeded

Source/Runtime/CoreUObject/Public/UObject/ConstructorHelpers.h, строка 89 · function

```
bool ConstructorHelpers::FObjectFinder::Succeeded() const
```

AST · строки 89–92

```
91 Возвращает !!Object
```

<a id="sym-1254644"></a>

## ConstructorHelpers::FObjectFinder::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/ConstructorHelpers.h, строка 94 · function

```
void ConstructorHelpers::FObjectFinder::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает Collector.AddReferencedObject(Object)
```

<a id="sym-1254645"></a>

## ConstructorHelpers::FObjectFinder::GetReferencerName

Source/Runtime/CoreUObject/Public/UObject/ConstructorHelpers.h, строка 99 · function

```
FString ConstructorHelpers::FObjectFinder::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FObjectFinder". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает TEXT("FObjectFinder")
```

<a id="sym-1254646"></a>

## ConstructorHelpers::FObjectFinderOptional::FObjectFinderOptional

Source/Runtime/CoreUObject/Public/UObject/ConstructorHelpers.h, строка 113 · function

```
ConstructorHelpers::FObjectFinderOptional::FObjectFinderOptional(const TCHAR * InObjectToFind,uint32 InLoadFlags=LOAD_None)
```

AST · строки 113–118

```
114 Инициализирует — : Object(nullptr) , ObjectToFind(InObjectToFind) , LoadFlags(InLoadFlags)
117 Пустое тело функции.
```

<a id="sym-1254647"></a>

## ConstructorHelpers::FObjectFinderOptional::Get

Source/Runtime/CoreUObject/Public/UObject/ConstructorHelpers.h, строка 119 · function

```
T * ConstructorHelpers::FObjectFinderOptional::Get()
```

AST · строки 119–139

```
121 Если (!Object && ObjectToFind)
123   Вызывает CheckIfIsInConstructor(ObjectToFind)
124   Объявляет — FString PathName(ObjectToFind);
125   Вызывает StripObjectClass(PathName,true)
127   Записывает в Object значение ConstructorHelpersInternal::FindOrLoadObject<T>(PathName, LoadFlags)
129   Объявляет — bool WarnMissing = (LoadFlags & (LOAD_Quiet | LOAD_NoWarn)) == 0;
131   Если (Object || WarnMissing)
133     Вызывает ValidateObject(Object, PathName, ObjectToFind)
136   Записывает в ObjectToFind значение nullptr
138 Возвращает Object
```

<a id="sym-1254648"></a>

## ConstructorHelpers::FObjectFinderOptional::Succeeded

Source/Runtime/CoreUObject/Public/UObject/ConstructorHelpers.h, строка 140 · function

```
bool ConstructorHelpers::FObjectFinderOptional::Succeeded()
```

AST · строки 140–143

```
142 Возвращает !!Get()
```

<a id="sym-1254649"></a>

## ConstructorHelpers::FObjectFinderOptional::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/ConstructorHelpers.h, строка 145 · function

```
void ConstructorHelpers::FObjectFinderOptional::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает Collector.AddReferencedObject(Object)
```

<a id="sym-1254650"></a>

## ConstructorHelpers::FObjectFinderOptional::GetReferencerName

Source/Runtime/CoreUObject/Public/UObject/ConstructorHelpers.h, строка 150 · function

```
FString ConstructorHelpers::FObjectFinderOptional::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FObjectFinderOptional". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает TEXT("FObjectFinderOptional")
```

<a id="sym-1254651"></a>

## ConstructorHelpers::FClassFinder::FClassFinder

Source/Runtime/CoreUObject/Public/UObject/ConstructorHelpers.h, строка 160 · function

```
ConstructorHelpers::FClassFinder::FClassFinder(const TCHAR * ClassToFind)
```

AST · строки 160–167

```
162 Вызывает CheckIfIsInConstructor(ClassToFind)
163 Объявляет — FString PathName(ClassToFind);
164 Вызывает StripObjectClass(PathName, true)
165 Записывает в Class значение ConstructorHelpersInternal::FindOrLoadClass(PathName, T::StaticClass())
166 Вызывает ValidateObject(*Class, PathName, *PathName)
```

<a id="sym-1254652"></a>

## ConstructorHelpers::FClassFinder::Succeeded

Source/Runtime/CoreUObject/Public/UObject/ConstructorHelpers.h, строка 168 · function

```
bool ConstructorHelpers::FClassFinder::Succeeded()
```

AST · строки 168–171

```
170 Возвращает !!*Class
```

<a id="sym-1254653"></a>

## ConstructorHelpers::FClassFinder::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/ConstructorHelpers.h, строка 173 · function

```
void ConstructorHelpers::FClassFinder::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 173–176

```
175 Вызывает Collector.AddReferencedObject(Class.GetGCPtr())
```

<a id="sym-1254654"></a>

## ConstructorHelpers::FClassFinder::GetReferencerName

Source/Runtime/CoreUObject/Public/UObject/ConstructorHelpers.h, строка 178 · function

```
FString ConstructorHelpers::FClassFinder::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FClassFinder". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–181

```
180 Возвращает TEXT("FClassFinder")
```

<a id="sym-1254655"></a>

## ConstructorHelpers::StripObjectClass

Source/Runtime/CoreUObject/Public/UObject/ConstructorHelpers.h, строка 186 · prototype

```
void ConstructorHelpers::StripObjectClass(FString & PathName,bool bAssertOnBadPath=false)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248419)

Комментарий исходника

```
If there is an object class, strips it off.
```

<a id="sym-1254656"></a>

## ConstructorHelpers::ValidateObject

Source/Runtime/CoreUObject/Public/UObject/ConstructorHelpers.h, строка 189 · function

```
void ConstructorHelpers::ValidateObject(UObject * Object,const FString & PathName,const TCHAR * ObjectToFind)
```

AST с фрагментами · строки 189–201

```
191 Если (!Object)
193   Вызывает FailedToFind(ObjectToFind)
195 Ветка препроцессора — #if UE_BUILD_DEBUG
196   Операция — else { CheckFoundViaRedirect(Object, PathName, ObjectToFind); }
```

<a id="sym-1254657"></a>

## ConstructorHelpers::FailedToFind

Source/Runtime/CoreUObject/Public/UObject/ConstructorHelpers.h, строка 203 · prototype

```
void ConstructorHelpers::FailedToFind(const TCHAR * ObjectToFind)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248416)

<a id="sym-1254658"></a>

## ConstructorHelpers::CheckFoundViaRedirect

Source/Runtime/CoreUObject/Public/UObject/ConstructorHelpers.h, строка 204 · prototype

```
void ConstructorHelpers::CheckFoundViaRedirect(UObject * Object,const FString & PathName,const TCHAR * ObjectToFind)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248417)

<a id="sym-1254659"></a>

## ConstructorHelpers::CheckIfIsInConstructor

Source/Runtime/CoreUObject/Public/UObject/ConstructorHelpers.h, строка 205 · prototype

```
void ConstructorHelpers::CheckIfIsInConstructor(const TCHAR * ObjectToFind)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248418)

<a id="sym-1254660"></a>

## UE::Cook::ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/UObject/CookEnums.h, строка 70 · prototype

```
UE::Cook::ENUM_CLASS_FLAGS(ECookValidationOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1254661"></a>

## FObjectCookedMetaDataStore::HasMetaData

Source/Runtime/CoreUObject/Public/UObject/CookedMetaData.h, строка 22 · prototype

```
bool FObjectCookedMetaDataStore::HasMetaData() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242618)

<a id="sym-1254662"></a>

## FObjectCookedMetaDataStore::CacheMetaData

Source/Runtime/CoreUObject/Public/UObject/CookedMetaData.h, строка 23 · prototype

```
void FObjectCookedMetaDataStore::CacheMetaData(const UObject * SourceObject)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242619)

<a id="sym-1254663"></a>

## FObjectCookedMetaDataStore::ApplyMetaData

Source/Runtime/CoreUObject/Public/UObject/CookedMetaData.h, строка 24 · prototype

```
void FObjectCookedMetaDataStore::ApplyMetaData(UObject * TargetObject) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242620)

<a id="sym-1254664"></a>

## FFieldCookedMetaDataKey::FFieldCookedMetaDataKey

Source/Runtime/CoreUObject/Public/UObject/CookedMetaData.h, строка 43 · prototype

```
FFieldCookedMetaDataKey::FFieldCookedMetaDataKey()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242617)

<a id="sym-1254665"></a>

## FFieldCookedMetaDataKey::operator ==

Source/Runtime/CoreUObject/Public/UObject/CookedMetaData.h, строка 45 · function

```
bool FFieldCookedMetaDataKey::operator ==(const FFieldCookedMetaDataKey & Other) const
```

Результат определяет оператор == для левого операнда Other.FieldPath и правого операнда FieldPath.

AST · строки 45–48

```
47 Возвращает Other.FieldPath == FieldPath
```

<a id="sym-1254666"></a>

## FFieldCookedMetaDataKey::operator !=

Source/Runtime/CoreUObject/Public/UObject/CookedMetaData.h, строка 50 · function

```
bool FFieldCookedMetaDataKey::operator !=(const FFieldCookedMetaDataKey & Other) const
```

Результат определяет оператор != для левого операнда Other.FieldPath и правого операнда FieldPath.

AST · строки 50–53

```
52 Возвращает Other.FieldPath != FieldPath
```

<a id="sym-1254667"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/UObject/CookedMetaData.h, строка 55 · function

```
uint32 GetTypeHash(const FFieldCookedMetaDataKey & Key)
```

Возвращает результат GetTypeHash с аргументами Key.FieldPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает GetTypeHash(Key.FieldPath)
```

<a id="sym-1254668"></a>

## FFieldCookedMetaDataStore::HasMetaData

Source/Runtime/CoreUObject/Public/UObject/CookedMetaData.h, строка 83 · prototype

```
bool FFieldCookedMetaDataStore::HasMetaData() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242621)

<a id="sym-1254669"></a>

## FFieldCookedMetaDataStore::CacheMetaData

Source/Runtime/CoreUObject/Public/UObject/CookedMetaData.h, строка 84 · prototype

```
void FFieldCookedMetaDataStore::CacheMetaData(const FField * SourceField)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242622)

<a id="sym-1254670"></a>

## FFieldCookedMetaDataStore::ApplyMetaData

Source/Runtime/CoreUObject/Public/UObject/CookedMetaData.h, строка 85 · prototype

```
void FFieldCookedMetaDataStore::ApplyMetaData(FField * TargetField) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242623)

<a id="sym-1254671"></a>

## FFieldCookedMetaDataStore::CacheFieldMetaDataInternal

Source/Runtime/CoreUObject/Public/UObject/CookedMetaData.h, строка 88 · prototype

```
void FFieldCookedMetaDataStore::CacheFieldMetaDataInternal(const FField * SourceField,TMap<FName,FString> & TargetFieldMetaData,FFieldCookedMetaDataKey & SubFieldMapKey)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242624)

<a id="sym-1254672"></a>

## FFieldCookedMetaDataStore::ApplyFieldMetaDataInternal

Source/Runtime/CoreUObject/Public/UObject/CookedMetaData.h, строка 89 · prototype

```
void FFieldCookedMetaDataStore::ApplyFieldMetaDataInternal(FField * TargetField,const TMap<FName,FString> & SourceFieldMetaData,FFieldCookedMetaDataKey & SubFieldMapKey) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242625)

<a id="sym-1254673"></a>

## FStructCookedMetaDataStore::HasMetaData

Source/Runtime/CoreUObject/Public/UObject/CookedMetaData.h, строка 108 · prototype

```
bool FStructCookedMetaDataStore::HasMetaData() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242626)

<a id="sym-1254674"></a>

## FStructCookedMetaDataStore::CacheMetaData

Source/Runtime/CoreUObject/Public/UObject/CookedMetaData.h, строка 109 · prototype

```
void FStructCookedMetaDataStore::CacheMetaData(const UStruct * SourceStruct)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242627)

<a id="sym-1254675"></a>

## FStructCookedMetaDataStore::ApplyMetaData

Source/Runtime/CoreUObject/Public/UObject/CookedMetaData.h, строка 110 · prototype

```
void FStructCookedMetaDataStore::ApplyMetaData(UStruct * TargetStruct) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242628)

<a id="sym-1254676"></a>

## UEnumCookedMetaData::Serialize

Source/Runtime/CoreUObject/Public/UObject/CookedMetaData.h, строка 139 · prototype

```
void UEnumCookedMetaData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242629)

<a id="sym-1254677"></a>

## UEnumCookedMetaData::HasMetaData

Source/Runtime/CoreUObject/Public/UObject/CookedMetaData.h, строка 141 · prototype

```
bool UEnumCookedMetaData::HasMetaData() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242630)

<a id="sym-1254678"></a>

## UEnumCookedMetaData::CacheMetaData

Source/Runtime/CoreUObject/Public/UObject/CookedMetaData.h, строка 142 · prototype

```
void UEnumCookedMetaData::CacheMetaData(const UEnum * SourceEnum)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242631)

<a id="sym-1254679"></a>

## UEnumCookedMetaData::ApplyMetaData

Source/Runtime/CoreUObject/Public/UObject/CookedMetaData.h, строка 143 · prototype

```
void UEnumCookedMetaData::ApplyMetaData(UEnum * TargetEnum) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242632)

<a id="sym-1254680"></a>

## UStructCookedMetaData::Serialize

Source/Runtime/CoreUObject/Public/UObject/CookedMetaData.h, строка 159 · prototype

```
void UStructCookedMetaData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242633)

<a id="sym-1254681"></a>

## UStructCookedMetaData::HasMetaData

Source/Runtime/CoreUObject/Public/UObject/CookedMetaData.h, строка 161 · prototype

```
bool UStructCookedMetaData::HasMetaData() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242634)

<a id="sym-1254682"></a>

## UStructCookedMetaData::CacheMetaData

Source/Runtime/CoreUObject/Public/UObject/CookedMetaData.h, строка 162 · prototype

```
void UStructCookedMetaData::CacheMetaData(const UScriptStruct * SourceStruct)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242635)

<a id="sym-1254683"></a>

## UStructCookedMetaData::ApplyMetaData

Source/Runtime/CoreUObject/Public/UObject/CookedMetaData.h, строка 163 · prototype

```
void UStructCookedMetaData::ApplyMetaData(UScriptStruct * TargetStruct) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242636)

<a id="sym-1254684"></a>

## UClassCookedMetaData::Serialize

Source/Runtime/CoreUObject/Public/UObject/CookedMetaData.h, строка 179 · prototype

```
void UClassCookedMetaData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242637)

<a id="sym-1254685"></a>

## UClassCookedMetaData::HasMetaData

Source/Runtime/CoreUObject/Public/UObject/CookedMetaData.h, строка 181 · prototype

```
bool UClassCookedMetaData::HasMetaData() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242638)

<a id="sym-1254686"></a>

## UClassCookedMetaData::CacheMetaData

Source/Runtime/CoreUObject/Public/UObject/CookedMetaData.h, строка 182 · prototype

```
void UClassCookedMetaData::CacheMetaData(const UClass * SourceClass)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242639)

<a id="sym-1254687"></a>

## UClassCookedMetaData::ApplyMetaData

Source/Runtime/CoreUObject/Public/UObject/CookedMetaData.h, строка 183 · prototype

```
void UClassCookedMetaData::ApplyMetaData(UClass * TargetClass) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242640)

<a id="sym-1254688"></a>

## CookedMetaDataUtil::Internal::PrepareCookedMetaDataForPurge

Source/Runtime/CoreUObject/Public/UObject/CookedMetaData.h, строка 198 · prototype

```
void CookedMetaDataUtil::Internal::PrepareCookedMetaDataForPurge(UObject * CookedMetaDataPtr)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242614)

<a id="sym-1254689"></a>

## CookedMetaDataUtil::NewCookedMetaData

Source/Runtime/CoreUObject/Public/UObject/CookedMetaData.h, строка 202 · function

```
CookedMetaDataType * CookedMetaDataUtil::NewCookedMetaData(UObject * Outer,FName Name,TSubclassOf<CookedMetaDataType> Class=CookedMetaDataType::StaticClass ())
```

AST · строки 202–205

```
204 Возвращает NewObject<CookedMetaDataType>(Outer, Class, Name, RF_Standalone | RF_Public)
```

<a id="sym-1254690"></a>

## CookedMetaDataUtil::FindCookedMetaData

Source/Runtime/CoreUObject/Public/UObject/CookedMetaData.h, строка 208 · function

```
CookedMetaDataType * CookedMetaDataUtil::FindCookedMetaData(UObject * Outer,const TCHAR * Name)
```

AST · строки 208–211

```
210 Возвращает FindObject<CookedMetaDataType>(Outer, Name)
```

<a id="sym-1254691"></a>

## CookedMetaDataUtil::PurgeCookedMetaData

Source/Runtime/CoreUObject/Public/UObject/CookedMetaData.h, строка 214 · function

```
void CookedMetaDataUtil::PurgeCookedMetaData(CookedMetaDataPtrType & CookedMetaDataPtr)
```

AST · строки 214–218

```
216 Вызывает Internal::PrepareCookedMetaDataForPurge(CookedMetaDataPtr)
217 Записывает в CookedMetaDataPtr значение nullptr
```

<a id="sym-1254692"></a>

## FNativeFunctionRegistrar::FNativeFunctionRegistrar

Source/Runtime/CoreUObject/Public/UObject/CoreNative.h, строка 39 · function

```
FNativeFunctionRegistrar::FNativeFunctionRegistrar(class UClass * Class,const ANSICHAR * InName,FNativeFuncPtr InPointer)
```

Передаёт управление RegisterFunction с аргументами Class, InName, InPointer. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает RegisterFunction(Class, InName, InPointer)
```

<a id="sym-1254693"></a>

## FNativeFunctionRegistrar::RegisterFunction

Source/Runtime/CoreUObject/Public/UObject/CoreNative.h, строка 43 · prototype

```
void FNativeFunctionRegistrar::RegisterFunction(class UClass * Class,const ANSICHAR * InName,FNativeFuncPtr InPointer)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242142)

<a id="sym-1254694"></a>

## FNativeFunctionRegistrar::RegisterFunction

Source/Runtime/CoreUObject/Public/UObject/CoreNative.h, строка 45 · prototype

```
void FNativeFunctionRegistrar::RegisterFunction(class UClass * Class,const WIDECHAR * InName,FNativeFuncPtr InPointer)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242143)

Комментарий исходника

```
overload for types generated from blueprints, which can have unicode names:
```

<a id="sym-1254695"></a>

## FNativeFunctionRegistrar::RegisterFunctions

Source/Runtime/CoreUObject/Public/UObject/CoreNative.h, строка 48 · prototype

```
void FNativeFunctionRegistrar::RegisterFunctions(class UClass * Class,TConstArrayView<UE::CodeGen::FClassNativeFunction> InFunctions)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242144)

<a id="sym-1254696"></a>

## FNativeFunctionRegistrar::RegisterFunctions

Source/Runtime/CoreUObject/Public/UObject/CoreNative.h, строка 49 · prototype

```
void FNativeFunctionRegistrar::RegisterFunctions(class UClass * Class,const FNameNativePtrPair * InArray,int32 NumFunctions)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242145)

<a id="sym-1254697"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 67 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FNetObjectIsDynamic,const UObject *)
```

Явное объявление · строки 67–67

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FNetObjectIsDynamic,const UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1254698"></a>

## FFieldNetCache::FFieldNetCache

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 80 · function

```
FFieldNetCache::FFieldNetCache()
```

AST · строки 80–81

```
81 Пустое тело функции.
```

<a id="sym-1254699"></a>

## FFieldNetCache::FFieldNetCache

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 82 · function

```
FFieldNetCache::FFieldNetCache(FFieldVariant InField,int32 InFieldNetIndex,uint32 InFieldChecksum)
```

AST · строки 82–84

```
83 Инициализирует — : Field(InField), FieldNetIndex(InFieldNetIndex), FieldChecksum(InFieldChecksum), bIncompatible(false)
84 Пустое тело функции.
```

<a id="sym-1254700"></a>

## FClassNetCache::FClassNetCache

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 94 · prototype

```
FClassNetCache::FClassNetCache()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242670)

<a id="sym-1254701"></a>

## FClassNetCache::FClassNetCache

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 95 · prototype

```
FClassNetCache::FClassNetCache(const UClass * Class)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242671)

<a id="sym-1254702"></a>

## FClassNetCache::GetMaxIndex

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 97 · function

```
int32 FClassNetCache::GetMaxIndex() const
```

AST · строки 97–100

```
99 Возвращает FieldsBase + Fields.Num()
```

<a id="sym-1254703"></a>

## FClassNetCache::GetFromField

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 102 · function

```
const FFieldNetCache * FClassNetCache::GetFromField(FFieldVariant Field) const
```

AST · строки 102–114

```
104 Объявляет — FFieldNetCache* Result = NULL;
106 Цикл — for ( const FClassNetCache* C= this; C; C = C->Super )
108   Если ( ( Result = C->FieldMap.FindRef( Field.GetRawPointer() ) ) != NULL )
110     Выходит из ближайшего цикла или switch — break;
113 Возвращает Result
```

<a id="sym-1254704"></a>

## FClassNetCache::GetFromChecksum

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 116 · function

```
const FFieldNetCache * FClassNetCache::GetFromChecksum(const uint32 Checksum) const
```

AST · строки 116–128

```
118 Объявляет — FFieldNetCache* Result = NULL;
120 Цикл — for ( const FClassNetCache* C = this; C; C = C->Super )
122   Если ( ( Result = C->FieldChecksumMap.FindRef( Checksum ) ) != NULL )
124     Выходит из ближайшего цикла или switch — break;
127 Возвращает Result
```

<a id="sym-1254705"></a>

## FClassNetCache::GetFromIndex

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 130 · function

```
const FFieldNetCache * FClassNetCache::GetFromIndex(const int32 Index) const
```

AST · строки 130–140

```
132 Цикл — for ( const FClassNetCache* C = this; C; C = C->Super )
134   Если ( Index >= C->FieldsBase && Index < C->FieldsBase + C->Fields.Num() )
136     Возвращает &C->Fields[Index-C->FieldsBase]
139 Возвращает NULL
```

<a id="sym-1254706"></a>

## FClassNetCache::GetClassChecksum

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 142 · function

```
uint32 FClassNetCache::GetClassChecksum() const
```

AST · строки 142–142

```
142 Возвращает ClassChecksum
```

<a id="sym-1254707"></a>

## FClassNetCache::GetSuper

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 144 · function

```
const FClassNetCache * FClassNetCache::GetSuper() const
```

AST · строки 144–144

```
144 Возвращает Super
```

<a id="sym-1254708"></a>

## FClassNetCache::GetFields

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 145 · function

```
const TArray<FFieldNetCache> & FClassNetCache::GetFields() const
```

Границы Ctags · строки 145–145

```
145 Возвращает Fields
```

<a id="sym-1254709"></a>

## FClassNetCache::CountBytes

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 147 · prototype

```
void FClassNetCache::CountBytes(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242681)

<a id="sym-1254710"></a>

## FClassNetCacheMgr::FClassNetCacheMgr

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 163 · function

```
FClassNetCacheMgr::FClassNetCacheMgr()
```

AST · строки 163–163

```
163 Инициализирует — : bDebugChecksum( false ), DebugChecksumIndent( 0 )
163 Пустое тело функции.
```

<a id="sym-1254711"></a>

## FClassNetCacheMgr::~FClassNetCacheMgr

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 164 · function

```
FClassNetCacheMgr::~FClassNetCacheMgr()
```

Передаёт управление ClearClassNetCache без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 164–164

```
164 Вызывает ClearClassNetCache()
```

<a id="sym-1254712"></a>

## FClassNetCacheMgr::GetClassNetCache

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 167 · prototype

```
const FClassNetCache * FClassNetCacheMgr::GetClassNetCache(UClass * Class)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242678)

Комментарий исходника

```
get the cached field to index mappings for the given class
```

<a id="sym-1254713"></a>

## FClassNetCacheMgr::ClearClassNetCache

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 168 · prototype

```
void FClassNetCacheMgr::ClearClassNetCache()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242679)

<a id="sym-1254714"></a>

## FClassNetCacheMgr::SortProperties

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 170 · prototype

```
void FClassNetCacheMgr::SortProperties(TArray<FProperty * > & Properties) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242672)

<a id="sym-1254715"></a>

## FClassNetCacheMgr::SortedStructFieldsChecksum

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 171 · prototype

```
uint32 FClassNetCacheMgr::SortedStructFieldsChecksum(const UStruct * Struct,uint32 Checksum) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242674)

<a id="sym-1254716"></a>

## FClassNetCacheMgr::GetPropertyChecksum

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 172 · prototype

```
uint32 FClassNetCacheMgr::GetPropertyChecksum(const FProperty * Property,uint32 Checksum,const bool bIncludeChildren) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242675)

<a id="sym-1254717"></a>

## FClassNetCacheMgr::GetFunctionChecksum

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 173 · prototype

```
uint32 FClassNetCacheMgr::GetFunctionChecksum(const UFunction * Function,uint32 Checksum) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242676)

<a id="sym-1254718"></a>

## FClassNetCacheMgr::GetFieldChecksum

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 174 · prototype

```
uint32 FClassNetCacheMgr::GetFieldChecksum(const UField * Field,uint32 Checksum) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242677)

<a id="sym-1254719"></a>

## FClassNetCacheMgr::CountBytes

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 179 · prototype

```
void FClassNetCacheMgr::CountBytes(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242680)

<a id="sym-1254720"></a>

## UPackageMap::WriteObject

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 195 · function

```
bool UPackageMap::WriteObject(FArchive & Ar,UObject * InOuter,FNetworkGUID NetGUID,FString ObjName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 195–195

```
195 Возвращает false
```

<a id="sym-1254721"></a>

## UPackageMap::SerializeObject

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 198 · function

```
bool UPackageMap::SerializeObject(FArchive & Ar,UClass * InClass,UObject * & Obj,FNetworkGUID * OutNetGUID=NULL)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 198–198

```
198 Возвращает false
```

<a id="sym-1254722"></a>

## UPackageMap::SerializeName

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 201 · prototype

```
bool UPackageMap::SerializeName(FArchive & Ar,FName & InName)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242685)

Комментарий исходника

```
@todo document
```

<a id="sym-1254723"></a>

## UPackageMap::StaticSerializeName

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 203 · prototype

```
bool UPackageMap::StaticSerializeName(FArchive & Ar,FName & InName)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242686)

<a id="sym-1254724"></a>

## UPackageMap::ResolvePathAndAssignNetGUID

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 205 · function

```
UObject * UPackageMap::ResolvePathAndAssignNetGUID(const FNetworkGUID & NetGUID,const FString & PathName)
```

AST · строки 205–205

```
205 Возвращает NULL
```

<a id="sym-1254725"></a>

## UPackageMap::SerializeNewActor

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 207 · function

```
bool UPackageMap::SerializeNewActor(FArchive & Ar,class UActorChannel * Channel,class AActor * & Actor)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 207–207

```
207 Возвращает false
```

<a id="sym-1254726"></a>

## UPackageMap::ReceivedNak

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 209 · function

```
void UPackageMap::ReceivedNak(const int32 NakPacketId)
```

AST · строки 209–209

```
209 Пустое тело функции.
```

<a id="sym-1254727"></a>

## UPackageMap::ReceivedAck

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 210 · function

```
void UPackageMap::ReceivedAck(const int32 AckPacketId)
```

AST · строки 210–210

```
210 Пустое тело функции.
```

<a id="sym-1254728"></a>

## UPackageMap::NotifyBunchCommit

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 211 · function

```
void UPackageMap::NotifyBunchCommit(const int32 OutPacketId,const FOutBunch * OutBunch)
```

AST · строки 211–211

```
211 Пустое тело функции.
```

<a id="sym-1254729"></a>

## UPackageMap::GetNetGUIDStats

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 213 · function

```
void UPackageMap::GetNetGUIDStats(int32 & AckCount,int32 & UnAckCount,int32 & PendingCount)
```

AST · строки 213–213

```
213 Пустое тело функции.
```

<a id="sym-1254730"></a>

## UPackageMap::NotifyStreamingLevelUnload

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 215 · function

```
void UPackageMap::NotifyStreamingLevelUnload(UObject * UnloadedLevel)
```

AST · строки 215–215

```
215 Пустое тело функции.
```

<a id="sym-1254731"></a>

## UPackageMap::PrintExportBatch

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 217 · function

```
bool UPackageMap::PrintExportBatch()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 217–217

```
217 Возвращает false
```

<a id="sym-1254732"></a>

## UPackageMap::SetDebugContextString

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 219 · function

```
void UPackageMap::SetDebugContextString(const FString & Str)
```

Выполняет присваивание DebugContextString из Str. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 219–219

```
219 Записывает в DebugContextString значение Str
```

<a id="sym-1254733"></a>

## UPackageMap::ClearDebugContextString

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 220 · function

```
void UPackageMap::ClearDebugContextString()
```

Передаёт управление DebugContextString.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 220–220

```
220 Вызывает DebugContextString.Empty()
```

<a id="sym-1254734"></a>

## UPackageMap::ResetTrackedGuids

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 222 · function

```
void UPackageMap::ResetTrackedGuids(bool bShouldTrack)
```

AST · строки 222–222

```
222 Вызывает TrackedUnmappedNetGuids.Empty()
222 Вызывает TrackedMappedDynamicNetGuids.Empty()
222 Записывает в bShouldTrackUnmappedGuids значение bShouldTrack
```

<a id="sym-1254735"></a>

## UPackageMap::GetTrackedUnmappedGuids

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 223 · function

```
const TSet<FNetworkGUID> & UPackageMap::GetTrackedUnmappedGuids() const
```

Границы Ctags · строки 223–223

```
223 Возвращает TrackedUnmappedNetGuids
```

<a id="sym-1254736"></a>

## UPackageMap::GetTrackedDynamicMappedGuids

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 224 · function

```
const TSet<FNetworkGUID> & UPackageMap::GetTrackedDynamicMappedGuids() const
```

Границы Ctags · строки 224–224

```
224 Возвращает TrackedMappedDynamicNetGuids
```

<a id="sym-1254737"></a>

## UPackageMap::AddUnmappedNetGUIDReference

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 226 · function

```
void UPackageMap::AddUnmappedNetGUIDReference(FNetworkGUID UnmappedGUID)
```

AST · строки 226–226

```
226 Пустое тело функции.
```

<a id="sym-1254738"></a>

## UPackageMap::RemoveUnmappedNetGUIDReference

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 227 · function

```
void UPackageMap::RemoveUnmappedNetGUIDReference(FNetworkGUID UnmappedGUID)
```

AST · строки 227–227

```
227 Пустое тело функции.
```

<a id="sym-1254739"></a>

## UPackageMap::ResetTrackedSyncLoadedGuids

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 230 · function

```
void UPackageMap::ResetTrackedSyncLoadedGuids()
```

AST · строки 230–230

```
230 Пустое тело функции.
```

<a id="sym-1254740"></a>

## UPackageMap::ReportSyncLoadsForProperty

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 231 · function

```
void UPackageMap::ReportSyncLoadsForProperty(const FProperty * Property,const UObject * Object)
```

AST · строки 231–231

```
231 Пустое тело функции.
```

<a id="sym-1254741"></a>

## UPackageMap::LogDebugInfo

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 233 · function

```
void UPackageMap::LogDebugInfo(FOutputDevice & Ar)
```

AST · строки 233–233

```
233 Пустое тело функции.
```

<a id="sym-1254742"></a>

## UPackageMap::GetObjectFromNetGUID

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 234 · function

```
UObject * UPackageMap::GetObjectFromNetGUID(const FNetworkGUID & NetGUID,const bool bIgnoreMustBeMapped)
```

AST · строки 234–234

```
234 Возвращает NULL
```

<a id="sym-1254743"></a>

## UPackageMap::GetNetGUIDFromObject

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 235 · function

```
FNetworkGUID UPackageMap::GetNetGUIDFromObject(const UObject * InObject) const
```

Возвращает результат FNetworkGUID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–235

```
235 Возвращает FNetworkGUID()
```

<a id="sym-1254744"></a>

## UPackageMap::IsGUIDBroken

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 236 · function

```
bool UPackageMap::IsGUIDBroken(const FNetworkGUID & NetGUID,const bool bMustBeRegistered) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 236–236

```
236 Возвращает false
```

<a id="sym-1254745"></a>

## UPackageMap::IsUsingRemoteObjectReferences

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 237 · function

```
bool UPackageMap::IsUsingRemoteObjectReferences() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 237–237

```
237 Возвращает false
```

<a id="sym-1254746"></a>

## UPackageMap::Serialize

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 239 · prototype

```
void UPackageMap::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242687)

<a id="sym-1254747"></a>

## UPackageMap::GetNetTokenResolveContext

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 242 · function

```
const UE::Net::FNetTokenResolveContext * UPackageMap::GetNetTokenResolveContext() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 242–242

```
242 Возвращает nullptr
```

<a id="sym-1254748"></a>

## UPackageMap::UPackageMap

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 244 · prototype

```
UPackageMap::UPackageMap()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242682)

<a id="sym-1254749"></a>

## UPackageMap::UPackageMap

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 245 · prototype

```
UPackageMap::UPackageMap(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242683)

<a id="sym-1254750"></a>

## UPackageMap::~UPackageMap

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 246 · prototype

```
UPackageMap::~UPackageMap()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242684)

<a id="sym-1254751"></a>

## FPacketIdRange::FPacketIdRange

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 260 · function

```
FPacketIdRange::FPacketIdRange(int32 _First,int32 _Last)
```

AST · строки 260–260

```
260 Инициализирует — : First(_First), Last(_Last)
260 Пустое тело функции.
```

<a id="sym-1254752"></a>

## FPacketIdRange::FPacketIdRange

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 261 · function

```
FPacketIdRange::FPacketIdRange(int32 PacketId)
```

AST · строки 261–261

```
261 Инициализирует — : First(PacketId), Last(PacketId)
261 Пустое тело функции.
```

<a id="sym-1254753"></a>

## FPacketIdRange::FPacketIdRange

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 262 · function

```
FPacketIdRange::FPacketIdRange()
```

AST · строки 262–262

```
262 Инициализирует — : First(INDEX_NONE), Last(INDEX_NONE)
262 Пустое тело функции.
```

<a id="sym-1254754"></a>

## FPacketIdRange::InRange

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 266 · function

```
bool FPacketIdRange::InRange(int32 PacketId) const
```

AST · строки 266–269

```
268 Возвращает (First <= PacketId && PacketId <= Last)
```

<a id="sym-1254755"></a>

## FPropertyRetirement::FPropertyRetirement

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 283 · function

```
FPropertyRetirement::FPropertyRetirement()
```

AST · строки 283–287

```
283 Инициализирует — : Next(nullptr) , DynamicState(nullptr) , FastArrayChangelistHistory(0)
287 Пустое тело функции.
```

<a id="sym-1254756"></a>

## FPropertyRetirement::CountBytes

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 289 · prototype

```
void FPropertyRetirement::CountBytes(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242689)

<a id="sym-1254757"></a>

## FLifetimeProperty::FLifetimeProperty

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 318 · prototype

```
FLifetimeProperty::FLifetimeProperty()
```

Явное объявление · строки 318–318

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1254758"></a>

## FLifetimeProperty::FLifetimeProperty

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 320 · function

```
FLifetimeProperty::FLifetimeProperty(int32 InRepIndex)
```

AST · строки 320–324

```
321 Инициализирует — : RepIndex((uint16)InRepIndex)
323 Вызывает check(InRepIndex <= 65535)
```

<a id="sym-1254759"></a>

## FLifetimeProperty::FLifetimeProperty

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 326 · function

```
FLifetimeProperty::FLifetimeProperty(int32 InRepIndex,ELifetimeCondition InCondition,ELifetimeRepNotifyCondition InRepNotifyCondition=REPNOTIFY_OnChanged,bool bInIsPushBased=false)
```

AST · строки 326–333

```
327 Инициализирует — : RepIndex((uint16)InRepIndex) , Condition(InCondition) , RepNotifyCondition(InRepNotifyCondition) , bIsPushBased(bInIsPushBased)
332 Вызывает check(InRepIndex <= 65535)
```

<a id="sym-1254760"></a>

## FLifetimeProperty::operator ==

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 335 · function

```
bool FLifetimeProperty::operator ==(const FLifetimeProperty & Other) const
```

AST · строки 335–348

```
337 Если (RepIndex == Other.RepIndex)
340   Вызывает check(Condition == Other.Condition)
341   Вызывает check(RepNotifyCondition == Other.RepNotifyCondition)
342   Вызывает check(bIsPushBased == Other.bIsPushBased)
343   Вызывает check(CreateAndRegisterReplicationFragmentFunction == Other.CreateAndRegisterReplicationFragmentFunction)
344   Возвращает true
347 Возвращает false
```

<a id="sym-1254761"></a>

## TNetDoNotCopyPtr::TNetDoNotCopyPtr

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 363 · function

```
TNetDoNotCopyPtr::TNetDoNotCopyPtr()
```

AST · строки 363–363

```
363 Инициализирует — : Ptr(nullptr)
363 Пустое тело функции.
```

<a id="sym-1254762"></a>

## TNetDoNotCopyPtr::TNetDoNotCopyPtr

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 364 · function

```
TNetDoNotCopyPtr::TNetDoNotCopyPtr(const TNetDoNotCopyPtr &)
```

AST · строки 364–364

```
364 Инициализирует — : Ptr(nullptr)
364 Пустое тело функции.
```

<a id="sym-1254763"></a>

## TNetDoNotCopyPtr::TNetDoNotCopyPtr

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 365 · function

```
TNetDoNotCopyPtr::TNetDoNotCopyPtr(TNetDoNotCopyPtr &&)
```

Выполняет присваивание Ptr из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 365–365

```
365 Записывает в Ptr значение nullptr
```

<a id="sym-1254764"></a>

## TNetDoNotCopyPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 366 · function

```
TNetDoNotCopyPtr & TNetDoNotCopyPtr::operator =(const TNetDoNotCopyPtr & Other)
```

Границы Ctags · строки 366–366

```
366 Записывает в Ptr значение nullptr
366 Возвращает *this
```

<a id="sym-1254765"></a>

## TNetDoNotCopyPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 367 · function

```
TNetDoNotCopyPtr & TNetDoNotCopyPtr::operator =(TNetDoNotCopyPtr &&)
```

Границы Ctags · строки 367–367

```
367 Записывает в Ptr значение nullptr
367 Возвращает *this
```

<a id="sym-1254766"></a>

## TNetDoNotCopyPtr::Set

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 368 · function

```
void TNetDoNotCopyPtr::Set(T * InPtr)
```

Выполняет присваивание Ptr из InPtr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 368–368

```
368 Записывает в Ptr значение InPtr
```

<a id="sym-1254767"></a>

## TNetDoNotCopyPtr::Get

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 369 · function

```
T * TNetDoNotCopyPtr::Get() const
```

AST · строки 369–369

```
369 Возвращает Ptr
```

<a id="sym-1254768"></a>

## FNetBitWriter::FNetBitWriter

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 386 · prototype

```
FNetBitWriter::FNetBitWriter(UPackageMap * InPackageMap,int64 InMaxBits)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242692)

<a id="sym-1254769"></a>

## FNetBitWriter::FNetBitWriter

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 387 · prototype

```
FNetBitWriter::FNetBitWriter(int64 InMaxBits)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242691)

<a id="sym-1254770"></a>

## FNetBitWriter::FNetBitWriter

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 388 · prototype

```
FNetBitWriter::FNetBitWriter()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242690)

<a id="sym-1254771"></a>

## FNetBitWriter::operator <<

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 396 · prototype

```
FArchive & FNetBitWriter::operator <<(FName & Name)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242693)

<a id="sym-1254772"></a>

## FNetBitWriter::operator <<

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 397 · prototype

```
FArchive & FNetBitWriter::operator <<(UObject * & Object)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242694)

<a id="sym-1254773"></a>

## FNetBitWriter::operator <<

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 398 · prototype

```
FArchive & FNetBitWriter::operator <<(FSoftObjectPath & Value)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242695)

<a id="sym-1254774"></a>

## FNetBitWriter::operator <<

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 399 · prototype

```
FArchive & FNetBitWriter::operator <<(FSoftObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242696)

<a id="sym-1254775"></a>

## FNetBitWriter::operator <<

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 400 · prototype

```
FArchive & FNetBitWriter::operator <<(FObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242697)

<a id="sym-1254776"></a>

## FNetBitWriter::operator <<

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 401 · prototype

```
FArchive & FNetBitWriter::operator <<(struct FWeakObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242698)

<a id="sym-1254777"></a>

## FNetBitWriter::CountMemory

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 403 · prototype

```
void FNetBitWriter::CountMemory(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242699)

<a id="sym-1254778"></a>

## FNetBitReader::FNetBitReader

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 424 · prototype

```
FNetBitReader::FNetBitReader(UPackageMap * InPackageMap=nullptr,const uint8 * Src=nullptr,int64 CountBits=0)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242700)

<a id="sym-1254779"></a>

## FNetBitReader::FNetBitReader

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 425 · prototype

```
FNetBitReader::FNetBitReader(const FNetBitReader &)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242701)

<a id="sym-1254780"></a>

## FNetBitReader::operator =

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 426 · prototype

```
FNetBitReader & FNetBitReader::operator =(const FNetBitReader &)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242702)

<a id="sym-1254781"></a>

## FNetBitReader::FNetBitReader

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 427 · prototype

```
FNetBitReader::FNetBitReader(FNetBitReader &&)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242703)

<a id="sym-1254782"></a>

## FNetBitReader::operator =

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 428 · prototype

```
FNetBitReader & FNetBitReader::operator =(FNetBitReader &&)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242704)

<a id="sym-1254783"></a>

## FNetBitReader::~FNetBitReader

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 429 · prototype

```
FNetBitReader::~FNetBitReader()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242705)

<a id="sym-1254784"></a>

## FNetBitReader::operator <<

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 431 · prototype

```
FArchive & FNetBitReader::operator <<(FName & Name)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242707)

<a id="sym-1254785"></a>

## FNetBitReader::operator <<

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 432 · prototype

```
FArchive & FNetBitReader::operator <<(UObject * & Object)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242706)

<a id="sym-1254786"></a>

## FNetBitReader::operator <<

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 433 · prototype

```
FArchive & FNetBitReader::operator <<(FSoftObjectPath & Value)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242708)

<a id="sym-1254787"></a>

## FNetBitReader::operator <<

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 434 · prototype

```
FArchive & FNetBitReader::operator <<(FSoftObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242709)

<a id="sym-1254788"></a>

## FNetBitReader::operator <<

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 435 · prototype

```
FArchive & FNetBitReader::operator <<(FObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242710)

<a id="sym-1254789"></a>

## FNetBitReader::operator <<

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 436 · prototype

```
FArchive & FNetBitReader::operator <<(struct FWeakObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242711)

<a id="sym-1254790"></a>

## FNetBitReader::CountMemory

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 438 · prototype

```
void FNetBitReader::CountMemory(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242712)

<a id="sym-1254791"></a>

## GetBitStreamPositionForNetTrace

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 442 · function

```
uint32 GetBitStreamPositionForNetTrace(const FBitWriter & Stream)
```

AST · строки 442–442

```
442 Возвращает (uint32)Stream.GetNumBits()
```

<a id="sym-1254792"></a>

## GetBitStreamPositionForNetTrace

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 443 · function

```
uint32 GetBitStreamPositionForNetTrace(const FBitReader & Stream)
```

AST · строки 443–443

```
443 Возвращает (uint32)Stream.GetPosBits()
```

<a id="sym-1254793"></a>

## GetTraceCollector

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 446 · function

```
FNetTraceCollector * GetTraceCollector(const FNetBitWriter & BitWriter)
```

Возвращает результат BitWriter.TraceCollector.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 446–446

```
446 Возвращает BitWriter.TraceCollector.Get()
```

<a id="sym-1254794"></a>

## SetTraceCollector

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 447 · function

```
void SetTraceCollector(FNetBitWriter & BitWriter,FNetTraceCollector * Collector)
```

Передаёт управление BitWriter.TraceCollector.Set с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 447–447

```
447 Вызывает BitWriter.TraceCollector.Set(Collector)
```

<a id="sym-1254795"></a>

## GetTraceCollector

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 449 · function

```
FNetTraceCollector * GetTraceCollector(const FNetBitWriter & BitWriter)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 449–449

```
449 Возвращает nullptr
```

<a id="sym-1254796"></a>

## SetTraceCollector

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 450 · function

```
void SetTraceCollector(FNetBitWriter & BitWriter,FNetTraceCollector * Collector)
```

AST · строки 450–450

```
450 Пустое тело функции.
```

<a id="sym-1254797"></a>

## NetworkGuidSetsAreSame

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 453 · function

```
bool NetworkGuidSetsAreSame(const TSet<FNetworkGUID> & A,const TSet<FNetworkGUID> & B)
```

AST · строки 453–469

```
455 Если ( A.Num() != B.Num() )
457   Возвращает false
460 Перебор — for ( const FNetworkGUID& CompareGuid : A )
462   Если ( !B.Contains( CompareGuid ) )
464     Возвращает false
468 Возвращает true
```

<a id="sym-1254798"></a>

## INetDeltaBaseState::INetDeltaBaseState

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 478 · function

```
INetDeltaBaseState::INetDeltaBaseState()
```

AST · строки 478–483

```
479 Инициализирует — : LastAckedHistory(0) , ChangelistHistory(0)
481 Пустое тело функции.
```

<a id="sym-1254799"></a>

## INetDeltaBaseState::~INetDeltaBaseState

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 485 · prototype

```
INetDeltaBaseState::~INetDeltaBaseState()
```

Явное объявление · строки 485–485

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1254800"></a>

## INetDeltaBaseState::IsStateEqual

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 487 · prototype

```
bool INetDeltaBaseState::IsStateEqual(INetDeltaBaseState * Otherstate)
```

Явное объявление · строки 487–487

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1254801"></a>

## INetDeltaBaseState::CountBytes

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 493 · function

```
void INetDeltaBaseState::CountBytes(FArchive & Ar) const
```

AST · строки 493–493

```
493 Пустое тело функции.
```

<a id="sym-1254802"></a>

## INetDeltaBaseState::GetLastAckedHistory

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 495 · function

```
uint32 INetDeltaBaseState::GetLastAckedHistory() const
```

AST · строки 495–495

```
495 Возвращает LastAckedHistory
```

<a id="sym-1254803"></a>

## INetDeltaBaseState::SetLastAckedHistory

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 496 · function

```
void INetDeltaBaseState::SetLastAckedHistory(uint32 InAckedHistory)
```

Выполняет присваивание LastAckedHistory из InAckedHistory. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 496–496

```
496 Записывает в LastAckedHistory значение InAckedHistory
```

<a id="sym-1254804"></a>

## INetDeltaBaseState::GetChangelistHistory

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 498 · function

```
uint32 INetDeltaBaseState::GetChangelistHistory() const
```

AST · строки 498–498

```
498 Возвращает ChangelistHistory
```

<a id="sym-1254805"></a>

## INetDeltaBaseState::SetChangelistHistory

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 499 · function

```
void INetDeltaBaseState::SetChangelistHistory(uint32 InChangelistHistory)
```

Выполняет присваивание ChangelistHistory из InChangelistHistory. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 499–499

```
499 Записывает в ChangelistHistory значение InChangelistHistory
```

<a id="sym-1254806"></a>

## INetSerializeCB::INetSerializeCB

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 521 · function

```
INetSerializeCB::INetSerializeCB()
```

AST · строки 521–521

```
521 Пустое тело функции.
```

<a id="sym-1254807"></a>

## INetSerializeCB::~INetSerializeCB

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 523 · prototype

```
INetSerializeCB::~INetSerializeCB()
```

Явное объявление · строки 523–523

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1254808"></a>

## INetSerializeCB::NetSerializeStruct

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 539 · prototype

```
void INetSerializeCB::NetSerializeStruct(FNetDeltaSerializeInfo & Params)
```

Явное объявление · строки 539–539

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1254809"></a>

## INetSerializeCB::GatherGuidReferencesForFastArray

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 545 · prototype

```
void INetSerializeCB::GatherGuidReferencesForFastArray(struct FFastArrayDeltaSerializeParams & Params)
```

Явное объявление · строки 545–545

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1254810"></a>

## INetSerializeCB::MoveGuidToUnmappedForFastArray

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 553 · prototype

```
bool INetSerializeCB::MoveGuidToUnmappedForFastArray(struct FFastArrayDeltaSerializeParams & Params)
```

Явное объявление · строки 553–553

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1254811"></a>

## INetSerializeCB::UpdateUnmappedGuidsForFastArray

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 559 · prototype

```
void INetSerializeCB::UpdateUnmappedGuidsForFastArray(struct FFastArrayDeltaSerializeParams & Params)
```

Явное объявление · строки 559–559

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1254812"></a>

## INetSerializeCB::NetDeltaSerializeForFastArray

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 565 · prototype

```
bool INetSerializeCB::NetDeltaSerializeForFastArray(struct FFastArrayDeltaSerializeParams & Params)
```

Явное объявление · строки 565–565

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1254813"></a>

## IRepChangedPropertyTracker::IRepChangedPropertyTracker

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 573 · function

```
IRepChangedPropertyTracker::IRepChangedPropertyTracker()
```

AST · строки 573–573

```
573 Пустое тело функции.
```

<a id="sym-1254814"></a>

## IRepChangedPropertyTracker::~IRepChangedPropertyTracker

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 574 · prototype

```
IRepChangedPropertyTracker::~IRepChangedPropertyTracker()
```

Явное объявление · строки 574–574

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1254815"></a>

## FCustomPropertyConditionState::FCustomPropertyConditionState

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 580 · prototype

```
FCustomPropertyConditionState::FCustomPropertyConditionState()
```

Явное объявление · строки 580–580

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1254816"></a>

## FCustomPropertyConditionState::FCustomPropertyConditionState

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 581 · function

```
FCustomPropertyConditionState::FCustomPropertyConditionState(int32 NumProperties)
```

AST · строки 581–585

```
582 Инициализирует — : CurrentState(true /* initial value of all bits */, NumProperties) , DynamicConditionChangeCounter(0)
584 Пустое тело функции.
```

<a id="sym-1254817"></a>

## FCustomPropertyConditionState::SetActiveState

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 587 · function

```
void FCustomPropertyConditionState::SetActiveState(const uint16 RepIndex,const bool bIsActive)
```

AST · строки 587–590

```
589 Записывает в CurrentState[RepIndex] значение bIsActive
```

<a id="sym-1254818"></a>

## FCustomPropertyConditionState::GetActiveState

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 592 · function

```
bool FCustomPropertyConditionState::GetActiveState(const uint16 RepIndex) const
```

Возвращает результат индексирования CurrentState значением RepIndex. Проверка допустимости индекса внутри оператора [] зависит от типа CurrentState.

AST · строки 592–595

```
594 Возвращает CurrentState[RepIndex]
```

<a id="sym-1254819"></a>

## FCustomPropertyConditionState::SetDynamicCondition

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 597 · function

```
void FCustomPropertyConditionState::SetDynamicCondition(const uint16 RepIndex,const ELifetimeCondition Condition)
```

AST · строки 597–603

```
599 Операция — static_assert(static_cast<__underlying_type(ELifetimeCondition)>(ELifetimeCondition::COND_Max - 1) <= int16(32767), "Unable to use int16 for ELifetimeCondition values");
601 Операция — ++DynamicConditionChangeCounter
602 Вызывает DynamicConditions.Emplace(RepIndex, static_cast<int16>(Condition))
```

<a id="sym-1254820"></a>

## FCustomPropertyConditionState::GetDynamicCondition

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 605 · function

```
ELifetimeCondition FCustomPropertyConditionState::GetDynamicCondition(const uint16 RepIndex) const
```

AST · строки 605–613

```
607 Если (const int16* Condition = DynamicConditions.Find(RepIndex))
609   Возвращает static_cast<const ELifetimeCondition>(*Condition)
612 Возвращает COND_Dynamic
```

<a id="sym-1254821"></a>

## FCustomPropertyConditionState::GetNumProperties

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 616 · function

```
int32 FCustomPropertyConditionState::GetNumProperties() const
```

Возвращает результат CurrentState.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 616–619

```
618 Возвращает CurrentState.Num()
```

<a id="sym-1254822"></a>

## FCustomPropertyConditionState::GetDynamicConditionChangeCounter

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 621 · function

```
uint32 FCustomPropertyConditionState::GetDynamicConditionChangeCounter() const
```

AST · строки 621–624

```
623 Возвращает DynamicConditionChangeCounter
```

<a id="sym-1254823"></a>

## FCustomPropertyConditionState::CountBytes

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 626 · function

```
void FCustomPropertyConditionState::CountBytes(FArchive & Ar) const
```

Передаёт управление CurrentState.CountBytes с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 626–629

```
628 Вызывает CurrentState.CountBytes(Ar)
```

<a id="sym-1254824"></a>

## SerializeChecksum

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 751 · prototype

```
void SerializeChecksum(FArchive & Ar,uint32 x,bool ErrorOK)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242688)

Комментарий исходника

```
Checksum macros for verifying archives stay in sync
```

<a id="sym-1254825"></a>

## RPC_ResetLastFailedReason

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 800 · prototype

```
void RPC_ResetLastFailedReason()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242713)

Комментарий исходника

```
Functions to assist in detecting errors during RPC calls
```

<a id="sym-1254826"></a>

## RPC_ValidateFailed

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 801 · prototype

```
void RPC_ValidateFailed(const TCHAR * Reason)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242714)

<a id="sym-1254827"></a>

## RPC_GetLastFailedReason

Source/Runtime/CoreUObject/Public/UObject/CoreNet.h, строка 802 · prototype

```
const TCHAR * RPC_GetLastFailedReason()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242715)

<a id="sym-1254828"></a>

## UE::Net::Private::FCoreNetContext::Get

Source/Runtime/CoreUObject/Public/UObject/CoreNetContext.h, строка 27 · prototype

```
FCoreNetContext * UE::Net::Private::FCoreNetContext::Get()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242717)

<a id="sym-1254829"></a>

## UE::Net::Private::FCoreNetContext::GetCurrentRemoteFunctionMode

Source/Runtime/CoreUObject/Public/UObject/CoreNetContext.h, строка 32 · prototype

```
ERemoteFunctionMode UE::Net::Private::FCoreNetContext::GetCurrentRemoteFunctionMode()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242718)

Комментарий исходника

```
Returns the "Remote" function mode currently at the top of the stack.
Used internally to determine whether a "Remote"-specified function
should be run locally or sent over the network as an RPC instead.
```

<a id="sym-1254830"></a>

## UE::Net::Private::FScopedRemoteRPCMode::FScopedRemoteRPCMode

Source/Runtime/CoreUObject/Public/UObject/CoreNetContext.h, строка 48 · prototype

```
UE_API UE::Net::Private::FScopedRemoteRPCMode::FScopedRemoteRPCMode(const UFunction * Function,ERemoteFunctionMode Mode)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242719)

<a id="sym-1254831"></a>

## UE::Net::Private::FScopedRemoteRPCMode::~FScopedRemoteRPCMode

Source/Runtime/CoreUObject/Public/UObject/CoreNetContext.h, строка 49 · prototype

```
UE_API UE::Net::Private::FScopedRemoteRPCMode::~FScopedRemoteRPCMode()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242720)

<a id="sym-1254832"></a>

## LexToString

Source/Runtime/CoreUObject/Public/UObject/CoreNetTypes.h, строка 57 · prototype

```
const TCHAR * LexToString(const EChannelCloseReason Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1254833"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 35 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCoreRedirects,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1254834"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 70 · prototype

```
ENUM_CLASS_FLAGS(ECoreRedirectFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1254835"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 83 · prototype

```
ENUM_CLASS_FLAGS(ECoreRedirectMatchFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1254836"></a>

## FCoreRedirectObjectName::FCoreRedirectObjectName

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 100 · prototype

```
FCoreRedirectObjectName::FCoreRedirectObjectName()
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1254837"></a>

## FCoreRedirectObjectName::FCoreRedirectObjectName

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 103 · function

```
FCoreRedirectObjectName::FCoreRedirectObjectName(FName InObjectName,FName InOuterName,FName InPackageName)
```

AST · строки 103–107

```
104 Инициализирует — : ObjectName(InObjectName), OuterName(InOuterName), PackageName(InPackageName)
105 Пустое тело функции.
```

<a id="sym-1254838"></a>

## FCoreRedirectObjectName::FCoreRedirectObjectName

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 109 · prototype

```
FCoreRedirectObjectName::FCoreRedirectObjectName(const FTopLevelAssetPath & TopLevelAssetPath)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242746)

<a id="sym-1254839"></a>

## FCoreRedirectObjectName::FCoreRedirectObjectName

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 111 · prototype

```
FCoreRedirectObjectName::FCoreRedirectObjectName(const FSoftObjectPath & SoftObjectPath)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242747)

<a id="sym-1254840"></a>

## FCoreRedirectObjectName::FCoreRedirectObjectName

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 113 · prototype

```
FCoreRedirectObjectName::FCoreRedirectObjectName(const FString & InString)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242748)

<a id="sym-1254841"></a>

## FCoreRedirectObjectName::FCoreRedirectObjectName

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 116 · prototype

```
FCoreRedirectObjectName::FCoreRedirectObjectName(const class UObject * Object)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242749)

Комментарий исходника

```
Construct from object in memory
```

<a id="sym-1254842"></a>

## FCoreRedirectObjectName::ToString

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 119 · prototype

```
FString FCoreRedirectObjectName::ToString() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242750)

Комментарий исходника

```
Creates FString version
```

<a id="sym-1254843"></a>

## FCoreRedirectObjectName::Reset

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 122 · prototype

```
void FCoreRedirectObjectName::Reset()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242751)

Комментарий исходника

```
Sets back to invalid state
```

<a id="sym-1254844"></a>

## FCoreRedirectObjectName::operator ==

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 125 · function

```
bool FCoreRedirectObjectName::operator ==(const FCoreRedirectObjectName & Other) const
```

AST · строки 125–128

```
127 Возвращает ObjectName == Other.ObjectName && OuterName == Other.OuterName && PackageName == Other.PackageName
```

<a id="sym-1254845"></a>

## FCoreRedirectObjectName::operator !=

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 130 · function

```
bool FCoreRedirectObjectName::operator !=(const FCoreRedirectObjectName & Other) const
```

AST · строки 130–133

```
132 Возвращает !(*this == Other)
```

<a id="sym-1254846"></a>

## FCoreRedirectObjectName::Compare

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 136 · prototype

```
int FCoreRedirectObjectName::Compare(const FCoreRedirectObjectName & Other) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242785)

Комментарий исходника

```
Compares the two names lexically, returning -,0,+
```

<a id="sym-1254847"></a>

## FCoreRedirectObjectName::Matches

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 172 · prototype

```
bool FCoreRedirectObjectName::Matches(const FCoreRedirectObjectName & Other,EMatchFlags MatchFlags=EMatchFlags::None) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242757)

Комментарий исходника

```
Returns true if the passed in name matches requirements.
```

<a id="sym-1254848"></a>

## FCoreRedirectObjectName::MatchScore

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 175 · prototype

```
int32 FCoreRedirectObjectName::MatchScore(const FCoreRedirectObjectName & Other,ECoreRedirectFlags RedirectFlags,ECoreRedirectMatchFlags MatchFlags) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242760)

Комментарий исходника

```
Returns integer of degree of match. 0 if doesn't match at all, higher integer for better matches
```

<a id="sym-1254849"></a>

## FCoreRedirectObjectName::UnionFieldsInline

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 178 · prototype

```
void FCoreRedirectObjectName::UnionFieldsInline(const FCoreRedirectObjectName & Other)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242761)

Комментарий исходника

```
Fills in any empty fields on this with the corresponding fields from Other.
```

<a id="sym-1254850"></a>

## FCoreRedirectObjectName::GetSearchKey

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 181 · prototype

```
FName FCoreRedirectObjectName::GetSearchKey(ECoreRedirectFlags Type) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242762)

Комментарий исходника

```
Returns the name used as the key into the acceleration map
```

<a id="sym-1254851"></a>

## FCoreRedirectObjectName::IsValid

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 184 · function

```
bool FCoreRedirectObjectName::IsValid() const
```

AST · строки 184–187

```
186 Возвращает ObjectName != NAME_None || PackageName != NAME_None
```

<a id="sym-1254852"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 189 · function

```
uint32 GetTypeHash(const FCoreRedirectObjectName & RedirectName)
```

AST · строки 189–192

```
191 Возвращает HashCombine(GetTypeHash(RedirectName.ObjectName), HashCombine(GetTypeHash(RedirectName.OuterName), GetTypeHash(RedirectName.PackageName)))
```

<a id="sym-1254853"></a>

## FCoreRedirectObjectName::HasValidCharacters

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 195 · prototype

```
bool FCoreRedirectObjectName::HasValidCharacters(ECoreRedirectFlags Type) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242763)

Комментарий исходника

```
Returns true if all names have valid characters
```

<a id="sym-1254854"></a>

## FCoreRedirectObjectName::AppendHash

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 198 · prototype

```
void FCoreRedirectObjectName::AppendHash(FBlake3 & Hasher) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242784)

Комментарий исходника

```
Update Hasher with all fields from this
```

<a id="sym-1254855"></a>

## FCoreRedirectObjectName::ExpandNames

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 201 · prototype

```
bool FCoreRedirectObjectName::ExpandNames(const FStringView FullString,FName & OutName,FName & OutOuter,FName & OutPackage)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242764)

Комментарий исходника

```
Expand OldName/NewName as needed
```

<a id="sym-1254856"></a>

## FCoreRedirectObjectName::CombineNames

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 204 · prototype

```
FString FCoreRedirectObjectName::CombineNames(FName NewName,FName NewOuter,FName NewPackage)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242765)

Комментарий исходника

```
Turn it back into an FString
```

<a id="sym-1254857"></a>

## FCoreRedirectObjectName::AppendObjectName

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 208 · prototype

```
FCoreRedirectObjectName FCoreRedirectObjectName::AppendObjectName(const FCoreRedirectObjectName & Parent,FName ObjectName)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242768)

<a id="sym-1254858"></a>

## FCoreRedirectObjectName::GetParent

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 213 · prototype

```
FCoreRedirectObjectName FCoreRedirectObjectName::GetParent(const FCoreRedirectObjectName & Child)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242769)

Комментарий исходника

```
Given a child FCoreRedirectObjectName, return its parent's FCoreRedirectObjectName.
If the input has no parent (empty or is package with no outer), returns an empty FCoreRedirectObjectName.
```

<a id="sym-1254859"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 215 · prototype

```
ENUM_CLASS_FLAGS(FCoreRedirectObjectName::EMatchFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1254860"></a>

## FCoreRedirect::FCoreRedirect

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 238 · function

```
FCoreRedirect::FCoreRedirect(ECoreRedirectFlags InRedirectFlags,FString InOldName,FString InNewName)
```

AST · строки 238–242

```
239 Инициализирует — : RedirectFlags(InRedirectFlags), OldName(InOldName), NewName(InNewName)
241 Вызывает NormalizeNewName()
```

<a id="sym-1254861"></a>

## FCoreRedirect::FCoreRedirect

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 245 · function

```
FCoreRedirect::FCoreRedirect(ECoreRedirectFlags InRedirectFlags,const FCoreRedirectObjectName & InOldName,const FCoreRedirectObjectName & InNewName)
```

AST · строки 245–249

```
246 Инициализирует — : RedirectFlags(InRedirectFlags), OldName(InOldName), NewName(InNewName)
248 Вызывает NormalizeNewName()
```

<a id="sym-1254862"></a>

## FCoreRedirect::NormalizeNewName

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 252 · prototype

```
void FCoreRedirect::NormalizeNewName()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242770)

Комментарий исходника

```
Normalizes NewName with data from OldName
```

<a id="sym-1254863"></a>

## FCoreRedirect::ParseValueChanges

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 255 · prototype

```
const TCHAR * FCoreRedirect::ParseValueChanges(const TCHAR * Buffer)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242771)

Комментарий исходника

```
Parses a char buffer into the ValueChanges map
```

<a id="sym-1254864"></a>

## FCoreRedirect::Matches

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 258 · prototype

```
bool FCoreRedirect::Matches(ECoreRedirectFlags InFlags,const FCoreRedirectObjectName & InName,ECoreRedirectMatchFlags MatchFlags=ECoreRedirectMatchFlags::None) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242773)

Комментарий исходника

```
Returns true if the passed in name and flags match requirements
```

<a id="sym-1254865"></a>

## FCoreRedirect::Matches

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 261 · prototype

```
bool FCoreRedirect::Matches(const FCoreRedirectObjectName & InName,ECoreRedirectMatchFlags MatchFlags=ECoreRedirectMatchFlags::None) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242774)

Комментарий исходника

```
Returns true if the passed in name matches requirements
```

<a id="sym-1254866"></a>

## FCoreRedirect::HasValueChanges

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 265 · prototype

```
bool FCoreRedirect::HasValueChanges() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242775)

Комментарий исходника

```
Returns true if this has value redirects
```

<a id="sym-1254867"></a>

## FCoreRedirect::IsSubstringMatch

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 268 · prototype

```
bool FCoreRedirect::IsSubstringMatch() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242776)

Комментарий исходника

```
Returns true if this is a substring match
```

<a id="sym-1254868"></a>

## FCoreRedirect::RedirectName

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 271 · prototype

```
FCoreRedirectObjectName FCoreRedirect::RedirectName(const FCoreRedirectObjectName & OldObjectName) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242779)

Комментарий исходника

```
Convert to new names based on mapping
```

<a id="sym-1254869"></a>

## FCoreRedirect::IdenticalMatchRules

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 274 · prototype

```
bool FCoreRedirect::IdenticalMatchRules(const FCoreRedirect & Other) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242780)

Комментарий исходника

```
See if search criteria is identical
```

<a id="sym-1254870"></a>

## FCoreRedirect::GetSearchKey

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 277 · function

```
FName FCoreRedirect::GetSearchKey() const
```

Возвращает результат OldName.GetSearchKey с аргументами RedirectFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–280

```
279 Возвращает OldName.GetSearchKey(RedirectFlags)
```

<a id="sym-1254871"></a>

## FCoreRedirect::AppendHash

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 283 · prototype

```
void FCoreRedirect::AppendHash(FBlake3 & Hasher) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242781)

Комментарий исходника

```
Update Hasher with all fields from this
```

<a id="sym-1254872"></a>

## FCoreRedirect::Compare

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 285 · prototype

```
int FCoreRedirect::Compare(const FCoreRedirect & Other) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242782)

Комментарий исходника

```
Returns -,0,+ based on a full lexical-fnames compare of all fields on the two CoreRedirects.
```

<a id="sym-1254873"></a>

## FCoreRedirect::GetTypeHash

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 287 · prototype

```
int32 FCoreRedirect::GetTypeHash() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242783)

<a id="sym-1254874"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 289 · function

```
int32 GetTypeHash(const FCoreRedirect & CoreRedirect)
```

Возвращает результат CoreRedirect.GetTypeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–292

```
291 Возвращает CoreRedirect.GetTypeHash()
```

<a id="sym-1254875"></a>

## FCoreRedirect::operator ==

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 294 · function

```
bool FCoreRedirect::operator ==(const FCoreRedirect & Other) const
```

AST · строки 294–297

```
296 Возвращает Compare(Other) == 0
```

<a id="sym-1254876"></a>

## FCoreRedirect::operator <

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 299 · function

```
bool FCoreRedirect::operator <(const FCoreRedirect & Other) const
```

AST · строки 299–302

```
301 Возвращает Compare(Other) < 0
```

<a id="sym-1254877"></a>

## FCoreRedirect::RedirectName

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 310 · prototype

```
FCoreRedirectObjectName FCoreRedirect::RedirectName(const FCoreRedirectObjectName & OldObjectName,bool bIsKnownToMatch) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242777)

Комментарий исходника

```
Returns the updated name after redirection. If bIsKnownToMatch is true, OldObjectName must have 
been validated previously to be acceptable for redirection
```

<a id="sym-1254878"></a>

## FCoreRedirect::IsWildcardMatch

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 313 · function

```
bool FCoreRedirect::IsWildcardMatch() const
```

Возвращает результат EnumHasAnyFlags с аргументами RedirectFlags, ECoreRedirectFlags::Option_MatchWildcardMask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 313–316

```
315 Возвращает EnumHasAnyFlags(RedirectFlags, ECoreRedirectFlags::Option_MatchWildcardMask)
```

<a id="sym-1254879"></a>

## FCoreRedirect::IsPrefixMatch

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 319 · function

```
bool FCoreRedirect::IsPrefixMatch() const
```

Возвращает результат EnumHasAllFlags с аргументами RedirectFlags, ECoreRedirectFlags::Option_MatchPrefix. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–322

```
321 Возвращает EnumHasAllFlags(RedirectFlags, ECoreRedirectFlags::Option_MatchPrefix)
```

<a id="sym-1254880"></a>

## FCoreRedirect::IsSuffixMatch

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 325 · function

```
bool FCoreRedirect::IsSuffixMatch() const
```

Возвращает результат EnumHasAllFlags с аргументами RedirectFlags, ECoreRedirectFlags::Option_MatchSuffix. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 325–328

```
327 Возвращает EnumHasAllFlags(RedirectFlags, ECoreRedirectFlags::Option_MatchSuffix)
```

<a id="sym-1254881"></a>

## FCoreRedirects::Initialize

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 340 · prototype

```
void FCoreRedirects::Initialize()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242791)

Комментарий исходника

```
Run initialization steps that are needed before any data can be stored in FCoreRedirects.
Reads can occur before this, but no redirects will exist and redirect queries will all return empty.
```

<a id="sym-1254882"></a>

## FCoreRedirects::GetRedirectedName

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 343 · prototype

```
FCoreRedirectObjectName FCoreRedirects::GetRedirectedName(ECoreRedirectFlags Type,const FCoreRedirectObjectName & OldObjectName,ECoreRedirectMatchFlags MatchFlags=ECoreRedirectMatchFlags::None)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242797)

Комментарий исходника

```
Returns a redirected version of the object name. If there are no valid redirects, it will return the original name
```

<a id="sym-1254883"></a>

## FCoreRedirects::GetValueRedirects

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 347 · prototype

```
const TMap<FString,FString> * FCoreRedirects::GetValueRedirects(ECoreRedirectFlags Type,const FCoreRedirectObjectName & OldObjectName,ECoreRedirectMatchFlags MatchFlags=ECoreRedirectMatchFlags::None)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242798)

Комментарий исходника

```
Returns map of String->String value redirects for the object name, or nullptr if none found
```

<a id="sym-1254884"></a>

## FCoreRedirects::RedirectNameAndValues

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 351 · prototype

```
bool FCoreRedirects::RedirectNameAndValues(ECoreRedirectFlags Type,const FCoreRedirectObjectName & OldObjectName,FCoreRedirectObjectName & NewObjectName,const FCoreRedirect ** FoundValueRedirect,ECoreRedirectMatchFlags MatchFlags=ECoreRedirectMatchFlags::None)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242792)

Комментарий исходника

```
Performs both a name redirect and gets a value redirect struct if it exists. Returns true if either redirect found
```

<a id="sym-1254885"></a>

## FCoreRedirects::IsKnownMissing

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 356 · prototype

```
bool FCoreRedirects::IsKnownMissing(ECoreRedirectFlags Type,const FCoreRedirectObjectName & ObjectName)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242803)

Комментарий исходника

```
Returns true if this name has been registered as explicitly missing
```

<a id="sym-1254886"></a>

## FCoreRedirects::AddKnownMissing

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 365 · prototype

```
bool FCoreRedirects::AddKnownMissing(ECoreRedirectFlags Type,const FCoreRedirectObjectName & ObjectName,ECoreRedirectFlags Channel=ECoreRedirectFlags::Option_MissingLoad)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242804)

Комментарий исходника

```
Adds the given combination of (Type, ObjectName, Channel) as a missing name; IsKnownMissing queries will now find it

@param Type Combination of the ECoreRedirectFlags::Type_* flags specifying the type of the object now known to be missing
@param ObjectName The name of the object now known to be missing
@param Channel may be Option_MissingLoad or Option_None; used to distinguish between detected-at-runtime and specified-by-ini
```

<a id="sym-1254887"></a>

## FCoreRedirects::RemoveKnownMissing

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 374 · prototype

```
bool FCoreRedirects::RemoveKnownMissing(ECoreRedirectFlags Type,const FCoreRedirectObjectName & ObjectName,ECoreRedirectFlags Channel=ECoreRedirectFlags::Option_MissingLoad)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242805)

Комментарий исходника

```
Removes the given combination of (Type, ObjectName, Channel) as a missing name

@param Type Combination of the ECoreRedirectFlags::Type_* flags specifying the type of the object that has just been loaded.
@param ObjectName The name of the object that has just been loaded.
@param Channel may be Option_MissingLoad or Option_None; used to distinguish between detected-at-runtime and specified-by-ini
```

<a id="sym-1254888"></a>

## FCoreRedirects::ClearKnownMissing

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 376 · prototype

```
void FCoreRedirects::ClearKnownMissing(ECoreRedirectFlags Type,ECoreRedirectFlags Channel=ECoreRedirectFlags::Option_MissingLoad)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242806)

<a id="sym-1254889"></a>

## FCoreRedirects::FindPreviousNames

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 379 · prototype

```
bool FCoreRedirects::FindPreviousNames(ECoreRedirectFlags Type,const FCoreRedirectObjectName & NewObjectName,TArray<FCoreRedirectObjectName> & PreviousNames)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242801)

Комментарий исходника

```
Returns list of names it may have been before
```

<a id="sym-1254890"></a>

## FCoreRedirects::GetMatchingRedirects

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 382 · prototype

```
bool FCoreRedirects::GetMatchingRedirects(ECoreRedirectFlags Type,const FCoreRedirectObjectName & OldObjectName,TArray<const FCoreRedirect * > & FoundRedirects,ECoreRedirectMatchFlags MatchFlags=ECoreRedirectMatchFlags::None)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242799)

Комментарий исходника

```
Returns list of all core redirects that match requirements
```

<a id="sym-1254891"></a>

## FCoreRedirects::ReadRedirectsFromIni

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 386 · prototype

```
bool FCoreRedirects::ReadRedirectsFromIni(const FString & IniName)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242820)

Комментарий исходника

```
Parse all redirects out of a given ini file
```

<a id="sym-1254892"></a>

## FCoreRedirects::AddRedirectList

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 389 · prototype

```
bool FCoreRedirects::AddRedirectList(TArrayView<const FCoreRedirect> Redirects,const FString & SourceString)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242821)

Комментарий исходника

```
Adds an array of redirects to global list
```

<a id="sym-1254893"></a>

## FCoreRedirects::RemoveRedirectList

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 392 · prototype

```
bool FCoreRedirects::RemoveRedirectList(TArrayView<const FCoreRedirect> Redirects,const FString & SourceString)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242824)

Комментарий исходника

```
Removes an array of redirects from global list
```

<a id="sym-1254894"></a>

## FCoreRedirects::IsInitialized

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 395 · prototype

```
bool FCoreRedirects::IsInitialized()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242825)

Комментарий исходника

```
Returns true if this has ever been initialized
```

<a id="sym-1254895"></a>

## FCoreRedirects::IsInDebugMode

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 398 · prototype

```
bool FCoreRedirects::IsInDebugMode()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242826)

Комментарий исходника

```
Returns true if this is in debug mode that slows loading and adds additional warnings
```

<a id="sym-1254896"></a>

## FCoreRedirects::ValidateRedirectList

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 401 · prototype

```
void FCoreRedirects::ValidateRedirectList(TArrayView<const FCoreRedirect> Redirects,const FString & SourceString)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242828)

Комментарий исходника

```
Validate a named list of redirects
```

<a id="sym-1254897"></a>

## FCoreRedirects::ValidateAllRedirects

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 404 · prototype

```
void FCoreRedirects::ValidateAllRedirects()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242829)

Комментарий исходника

```
Validates all known redirects and warn if they seem to point to missing things or violate other constraints
```

<a id="sym-1254898"></a>

## FCoreRedirects::ValidateAssetRedirects

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 407 · prototype

```
bool FCoreRedirects::ValidateAssetRedirects()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242830)

Комментарий исходника

```
Validates asset redirects and warns if chains are detected. Chains should be resolved before adding asset redirects.
```

<a id="sym-1254899"></a>

## FCoreRedirects::GetConfigKeyMap

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 410 · prototype

```
const TMap<FName,ECoreRedirectFlags> & FCoreRedirects::GetConfigKeyMap()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242831)

Комментарий исходника

```
Gets map from config key -> Flags. It may only be accessed once it becomes constant data after the system is initialized
```

<a id="sym-1254900"></a>

## FCoreRedirects::GetFlagsForTypeName

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 413 · prototype

```
ECoreRedirectFlags FCoreRedirects::GetFlagsForTypeName(FName PackageName,FName TypeName)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242832)

Комментарий исходника

```
Goes from the containing package and name of the type to the type flag
```

<a id="sym-1254901"></a>

## FCoreRedirects::GetFlagsForTypeClass

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 416 · prototype

```
ECoreRedirectFlags FCoreRedirects::GetFlagsForTypeClass(UClass * TypeClass)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242833)

Комментарий исходника

```
Goes from UClass Type to the type flag
```

<a id="sym-1254902"></a>

## FCoreRedirects::GetHashOfRedirectsAffectingPackages

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 424 · prototype

```
void FCoreRedirects::GetHashOfRedirectsAffectingPackages(const TConstArrayView<FName> & PackageNames,TArray<FBlake3Hash> & Hashes)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242807)

Комментарий исходника

```
For each package in PackageNames, compute the hash of all redirects that affect the package, either
redirecting from or to the package. It doesn't include the GlobalRedirects and doesn't include the object redirects.
Used in Incremental cooking to invalidate the cooked version of packages when CoreRedirects change.
```

<a id="sym-1254903"></a>

## FCoreRedirects::AppendHashOfGlobalRedirects

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 430 · prototype

```
void FCoreRedirects::AppendHashOfGlobalRedirects(FBlake3 & Hasher)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242808)

Комментарий исходника

```
Append the hash of all redirects that can affect multiple packages, or for which the affected packages are unknown.
Used in Incremental cooking to invalidate the cooked version of packages when CoreRedirects change.
```

<a id="sym-1254904"></a>

## FCoreRedirects::GetObjectRedirectHashAffectingPackage

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 433 · prototype

```
void FCoreRedirects::GetObjectRedirectHashAffectingPackage(const FName & PackageName,FBlake3 & Hasher)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242809)

Комментарий исходника

```
Calculate the hash of the object redirectors affecting a package, if any.
```

<a id="sym-1254905"></a>

## FCoreRedirects::RecordAddedObjectRedirector

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 436 · prototype

```
void FCoreRedirects::RecordAddedObjectRedirector(const FSoftObjectPath & Source,const FSoftObjectPath & Dest)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242810)

Комментарий исходника

```
Add the given Source->Path redirector to the summary used for GetObjectRedirectHashAffectingPackage.
```

<a id="sym-1254906"></a>

## FCoreRedirects::RecordRemovedObjectRedirector

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 439 · prototype

```
void FCoreRedirects::RecordRemovedObjectRedirector(const FSoftObjectPath & Source,const FSoftObjectPath & Dest)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242811)

Комментарий исходника

```
Remove the given Source->Path redirector to the summary used for GetObjectRedirectHashAffectingPackage.
```

<a id="sym-1254907"></a>

## FCoreRedirects::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 442 · prototype

```
FCoreRedirects::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FGlobalCoreRedirectAddedEvent,const FCoreRedirect & CoreRedirect)
```

[Одноимённые определения макроса](macros.md#macro-377)

Комментарий исходника

```
Thread-safe delegate broadcasted when a global core redirect is added to FRedirectionSummary. It can be called from any thread.
```

<a id="sym-1254908"></a>

## FCoreRedirects::GetOnGlobalCoreRedirectAdded

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 448 · prototype

```
FGlobalCoreRedirectAddedEvent * FCoreRedirects::GetOnGlobalCoreRedirectAdded()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242812)

Комментарий исходника

```
Return the delegate called when a global core redirect is added to FRedirectionSummary.
Can return nullptr if the current thread context does not use a FRedirectionSummary.
```

<a id="sym-1254909"></a>

## FCoreRedirects::RunTests

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 453 · prototype

```
bool FCoreRedirects::RunTests()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242813)

Комментарий исходника

```
Runs set of redirector tests, returns false on failure
```

<a id="sym-1254910"></a>

## FCoreRedirects::AddAssetRedirects

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 459 · prototype

```
void FCoreRedirects::AddAssetRedirects(const TMap<FSoftObjectPath,FSoftObjectPath> & InRedirects)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242817)

Комментарий исходника

```
Adds a collection of redirects as Type_Asset. These allow FCoreRedirects to support the functions
 of UObjectRedirector. Any duplicate sources are logged and discarded (only the first redirect from a path is used)
 Package redirects corresponding to the soft object paths are implicitly created.
```

<a id="sym-1254911"></a>

## FCoreRedirects::RemoveAllAssetRedirects

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 462 · prototype

```
void FCoreRedirects::RemoveAllAssetRedirects()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242818)

Комментарий исходника

```
Clears all redirects added via AddAssetRedirects
```

<a id="sym-1254912"></a>

## FCoreRedirects::FCoreRedirects

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 467 · prototype

```
FCoreRedirects::FCoreRedirects()
```

Комментарий исходника

```
Static only class, never constructed
```

<a id="sym-1254913"></a>

## FCoreRedirects::AddRedirectListUnderWriteLock

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 470 · prototype

```
bool FCoreRedirects::AddRedirectListUnderWriteLock(TArrayView<const FCoreRedirect> Redirects,const FString & SourceString,FScopeCoreRedirectsWriteLockedContext & LockedContext)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242822)

Комментарий исходника

```
Internal implementation for AddRedirectList that requires a write lock to already have been acquired
```

<a id="sym-1254914"></a>

## FCoreRedirects::AddSingleRedirectUnderWriteLock

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 474 · prototype

```
bool FCoreRedirects::AddSingleRedirectUnderWriteLock(const FCoreRedirect & NewRedirect,const FString & SourceString,FScopeCoreRedirectsWriteLockedContext & LockedContext)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242823)

Комментарий исходника

```
Internal implementation for AddSingleRedirect that requires a write lock to already have been acquired
```

<a id="sym-1254915"></a>

## FCoreRedirects::RemoveSingleRedirectUnderWriteLock

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 478 · prototype

```
bool FCoreRedirects::RemoveSingleRedirectUnderWriteLock(const FCoreRedirect & OldRedirect,const FString & SourceString,FScopeCoreRedirectsWriteLockedContext & LockedContext)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242827)

Комментарий исходника

```
Internal implementation for RemoveSingleRedirect that requires a write lock to already have been acquired
```

<a id="sym-1254916"></a>

## FCoreRedirects::RegisterNativeRedirectsUnderWriteLock

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 482 · prototype

```
void FCoreRedirects::RegisterNativeRedirectsUnderWriteLock(FScopeCoreRedirectsWriteLockedContext & LockedContext)
```

Комментарий исходника

```
Add native redirects, called before ini is parsed for the first time
```

<a id="sym-1254917"></a>

## FCoreRedirects::GetMatchingRedirectsUnderReadLock

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 485 · prototype

```
bool FCoreRedirects::GetMatchingRedirectsUnderReadLock(ECoreRedirectFlags Type,const FCoreRedirectObjectName & OldObjectName,TArray<const FCoreRedirect * > & FoundRedirects,ECoreRedirectMatchFlags MatchFlags,FScopeCoreRedirectsReadLockedContext & LockedContext)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242800)

Комментарий исходника

```
Internal implementation for GetMatchingRedirects that requires a read lock to already have been acquired
```

<a id="sym-1254918"></a>

## FCoreRedirects::RedirectNameAndValuesUnderReadLock

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 490 · prototype

```
bool FCoreRedirects::RedirectNameAndValuesUnderReadLock(ECoreRedirectFlags Type,const FCoreRedirectObjectName & OldObjectName,FCoreRedirectObjectName & NewObjectName,const FCoreRedirect ** FoundValueRedirect,ECoreRedirectMatchFlags MatchFlags,FScopeCoreRedirectsReadLockedContext & LockedContext)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242793)

Комментарий исходника

```
Internal implementation for RedirectNameAndValues that requires a read lock to already have been acquired
```

<a id="sym-1254919"></a>

## FCoreRedirects::ValidateAssetRedirectsUnderReadLock

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 495 · prototype

```
bool FCoreRedirects::ValidateAssetRedirectsUnderReadLock(FScopeCoreRedirectsReadLockedContext & LockedContext)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242796)

Комментарий исходника

```
Internal implementation for ValidateAssetRedirects that requires a read lock to already have been acquired
```

<a id="sym-1254920"></a>

## FCoreRedirects::FWildcardData::Add

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 500 · prototype

```
void FCoreRedirects::FWildcardData::Add(const FCoreRedirect & Redirect)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242752)

<a id="sym-1254921"></a>

## FCoreRedirects::FWildcardData::Rebuild

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 502 · prototype

```
void FCoreRedirects::FWildcardData::Rebuild()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242755)

<a id="sym-1254922"></a>

## FCoreRedirects::FWildcardData::Matches

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 503 · prototype

```
bool FCoreRedirects::FWildcardData::Matches(ECoreRedirectFlags InFlags,const FCoreRedirectObjectName & InName,ECoreRedirectMatchFlags InMatchFlags,TArray<const FCoreRedirect * > & OutFoundRedirects) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242756)

<a id="sym-1254923"></a>

## FCoreRedirects::FWildcardData::MatchSubstringApproximate

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 510 · prototype

```
bool FCoreRedirects::FWildcardData::MatchSubstringApproximate(const UE::CoreRedirects::Private::FCoreRedirectObjectUtf8Name & RedirectName) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242754)

Комментарий исходника

```
This function may return false positives, but will not return false negatives
```

<a id="sym-1254924"></a>

## FCoreRedirects::FWildcardData::AddPredictionWords

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 511 · prototype

```
void FCoreRedirects::FWildcardData::AddPredictionWords(const FCoreRedirect & Redirect)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242753)

<a id="sym-1254925"></a>

## FCoreRedirects::FRedirectTypeMap::FRedirectTypeMap

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 529 · prototype

```
FCoreRedirects::FRedirectTypeMap::FRedirectTypeMap()
```

Явное объявление · строки 529–529

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1254926"></a>

## FCoreRedirects::FRedirectTypeMap::FRedirectTypeMap

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 530 · prototype

```
FCoreRedirects::FRedirectTypeMap::FRedirectTypeMap(const FRedirectTypeMap & Other)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242786)

<a id="sym-1254927"></a>

## FCoreRedirects::FRedirectTypeMap::operator =

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 531 · prototype

```
FRedirectTypeMap & FCoreRedirects::FRedirectTypeMap::operator =(const FRedirectTypeMap & Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1254928"></a>

## FCoreRedirects::FRedirectTypeMap::FindOrAdd

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 532 · prototype

```
FRedirectNameMap & FCoreRedirects::FRedirectTypeMap::FindOrAdd(ECoreRedirectFlags Key)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242788)

<a id="sym-1254929"></a>

## FCoreRedirects::FRedirectTypeMap::Find

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 533 · prototype

```
FRedirectNameMap * FCoreRedirects::FRedirectTypeMap::Find(ECoreRedirectFlags Key)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242789)

<a id="sym-1254930"></a>

## FCoreRedirects::FRedirectTypeMap::Empty

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 534 · prototype

```
void FCoreRedirects::FRedirectTypeMap::Empty()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242790)

<a id="sym-1254931"></a>

## FCoreRedirects::FRedirectTypeMap::begin

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 536 · function

```
TArray<TPair<ECoreRedirectFlags,FRedirectNameMap>>::RangedForIteratorType FCoreRedirects::FRedirectTypeMap::begin()
```

Возвращает результат FastIterable.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 536–536

```
536 Возвращает FastIterable.begin()
```

<a id="sym-1254932"></a>

## FCoreRedirects::FRedirectTypeMap::end

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 537 · function

```
TArray<TPair<ECoreRedirectFlags,FRedirectNameMap>>::RangedForIteratorType FCoreRedirects::FRedirectTypeMap::end()
```

Возвращает результат FastIterable.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 537–537

```
537 Возвращает FastIterable.end()
```

<a id="sym-1254933"></a>

## FCoreRedirects::FRedirectTypeMap::FRedirectTypeMap

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 539 · prototype

```
FCoreRedirects::FRedirectTypeMap::FRedirectTypeMap(const FRedirectTypeMap && Other)
```

Явное объявление · строки 539–539

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1254934"></a>

## FCoreRedirects::FRedirectTypeMap::operator =

Source/Runtime/CoreUObject/Public/UObject/CoreRedirects.h, строка 540 · prototype

```
FRedirectTypeMap & FCoreRedirects::FRedirectTypeMap::operator =(const FRedirectTypeMap && Other)
```

Явное объявление · строки 540–540

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1254935"></a>

## UDynamicDelegateTestObject::UDynamicDelegateTestObject

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 72 · function

```
UDynamicDelegateTestObject::UDynamicDelegateTestObject()
```

AST · строки 72–74

```
73 Пустое тело функции.
```

<a id="sym-1254936"></a>

## UDynamicDelegateTestObject::Func0

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 76 · function

```
void UDynamicDelegateTestObject::Func0()
```

AST · строки 76–80

```
78 Вызывает CHECK(GCalledFunctionName.IsEmpty())
79 Записывает в GCalledFunctionName значение "Func0"
```

<a id="sym-1254937"></a>

## UDynamicDelegateTestObject::Func1

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 82 · function

```
void UDynamicDelegateTestObject::Func1(int16 Int)
```

AST · строки 82–88

```
84 Вызывает CHECK(GCalledFunctionName.IsEmpty())
85 Записывает в GCalledFunctionName значение "Func1"
87 Вызывает CHECK(Int == GInt16Arg)
```

<a id="sym-1254938"></a>

## UDynamicDelegateTestObject::Func2

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 90 · function

```
void UDynamicDelegateTestObject::Func2(int16 Int,ETestUnscopedEnum::Type UnscopedEnum)
```

AST · строки 90–97

```
92 Вызывает CHECK(GCalledFunctionName.IsEmpty())
93 Записывает в GCalledFunctionName значение "Func2"
95 Вызывает CHECK(Int == GInt16Arg)
96 Вызывает CHECK(UnscopedEnum == GUnscopedEnumArg)
```

<a id="sym-1254939"></a>

## UDynamicDelegateTestObject::Func3

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 99 · function

```
void UDynamicDelegateTestObject::Func3(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str)
```

AST · строки 99–107

```
101 Вызывает CHECK(GCalledFunctionName.IsEmpty())
102 Записывает в GCalledFunctionName значение "Func3"
104 Вызывает CHECK(Int == GInt16Arg)
105 Вызывает CHECK(UnscopedEnum == GUnscopedEnumArg)
106 Вызывает CHECK(Str == GStrArg)
```

<a id="sym-1254940"></a>

## UDynamicDelegateTestObject::Func4

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 109 · function

```
void UDynamicDelegateTestObject::Func4(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr)
```

AST · строки 109–118

```
111 Вызывает CHECK(GCalledFunctionName.IsEmpty())
112 Записывает в GCalledFunctionName значение "Func4"
114 Вызывает CHECK(Int == GInt16Arg)
115 Вызывает CHECK(UnscopedEnum == GUnscopedEnumArg)
116 Вызывает CHECK(Str == GStrArg)
117 Вызывает CHECK(Ptr == GPtrArg)
```

<a id="sym-1254941"></a>

## UDynamicDelegateTestObject::Func5

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 120 · function

```
void UDynamicDelegateTestObject::Func5(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr,FName Name)
```

AST · строки 120–130

```
122 Вызывает CHECK(GCalledFunctionName.IsEmpty())
123 Записывает в GCalledFunctionName значение "Func5"
125 Вызывает CHECK(Int == GInt16Arg)
126 Вызывает CHECK(UnscopedEnum == GUnscopedEnumArg)
127 Вызывает CHECK(Str == GStrArg)
128 Вызывает CHECK(Ptr == GPtrArg)
129 Вызывает CHECK(Name == GNameArg)
```

<a id="sym-1254942"></a>

## UDynamicDelegateTestObject::Func6

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 132 · function

```
void UDynamicDelegateTestObject::Func6(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr,FName Name,bool bBool)
```

AST · строки 132–143

```
134 Вызывает CHECK(GCalledFunctionName.IsEmpty())
135 Записывает в GCalledFunctionName значение "Func6"
137 Вызывает CHECK(Int == GInt16Arg)
138 Вызывает CHECK(UnscopedEnum == GUnscopedEnumArg)
139 Вызывает CHECK(Str == GStrArg)
140 Вызывает CHECK(Ptr == GPtrArg)
141 Вызывает CHECK(Name == GNameArg)
142 Вызывает CHECK(bBool == bGBoolArg)
```

<a id="sym-1254943"></a>

## UDynamicDelegateTestObject::Func7

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 145 · function

```
void UDynamicDelegateTestObject::Func7(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr,FName Name,bool bBool,TWeakObjectPtr<UDynamicDelegateTestObject> WeakObjPtr)
```

AST · строки 145–157

```
147 Вызывает CHECK(GCalledFunctionName.IsEmpty())
148 Записывает в GCalledFunctionName значение "Func7"
150 Вызывает CHECK(Int == GInt16Arg)
151 Вызывает CHECK(UnscopedEnum == GUnscopedEnumArg)
152 Вызывает CHECK(Str == GStrArg)
153 Вызывает CHECK(Ptr == GPtrArg)
154 Вызывает CHECK(Name == GNameArg)
155 Вызывает CHECK(bBool == bGBoolArg)
156 Вызывает CHECK(WeakObjPtr == GWeakObjPtrArg)
```

<a id="sym-1254944"></a>

## UDynamicDelegateTestObject::ConstFunc0

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 159 · function

```
void UDynamicDelegateTestObject::ConstFunc0() const
```

AST · строки 159–163

```
161 Вызывает CHECK(GCalledFunctionName.IsEmpty())
162 Записывает в GCalledFunctionName значение "ConstFunc0"
```

<a id="sym-1254945"></a>

## UDynamicDelegateTestObject::ConstFunc1

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 165 · function

```
void UDynamicDelegateTestObject::ConstFunc1(int16 Int) const
```

AST · строки 165–171

```
167 Вызывает CHECK(GCalledFunctionName.IsEmpty())
168 Записывает в GCalledFunctionName значение "ConstFunc1"
170 Вызывает CHECK(Int == GInt16Arg)
```

<a id="sym-1254946"></a>

## UDynamicDelegateTestObject::ConstFunc2

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 173 · function

```
void UDynamicDelegateTestObject::ConstFunc2(int16 Int,ETestUnscopedEnum::Type UnscopedEnum) const
```

AST · строки 173–180

```
175 Вызывает CHECK(GCalledFunctionName.IsEmpty())
176 Записывает в GCalledFunctionName значение "ConstFunc2"
178 Вызывает CHECK(Int == GInt16Arg)
179 Вызывает CHECK(UnscopedEnum == GUnscopedEnumArg)
```

<a id="sym-1254947"></a>

## UDynamicDelegateTestObject::ConstFunc3

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 182 · function

```
void UDynamicDelegateTestObject::ConstFunc3(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str) const
```

AST · строки 182–190

```
184 Вызывает CHECK(GCalledFunctionName.IsEmpty())
185 Записывает в GCalledFunctionName значение "ConstFunc3"
187 Вызывает CHECK(Int == GInt16Arg)
188 Вызывает CHECK(UnscopedEnum == GUnscopedEnumArg)
189 Вызывает CHECK(Str == GStrArg)
```

<a id="sym-1254948"></a>

## UDynamicDelegateTestObject::ConstFunc4

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 192 · function

```
void UDynamicDelegateTestObject::ConstFunc4(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr) const
```

AST · строки 192–201

```
194 Вызывает CHECK(GCalledFunctionName.IsEmpty())
195 Записывает в GCalledFunctionName значение "ConstFunc4"
197 Вызывает CHECK(Int == GInt16Arg)
198 Вызывает CHECK(UnscopedEnum == GUnscopedEnumArg)
199 Вызывает CHECK(Str == GStrArg)
200 Вызывает CHECK(Ptr == GPtrArg)
```

<a id="sym-1254949"></a>

## UDynamicDelegateTestObject::ConstFunc5

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 203 · function

```
void UDynamicDelegateTestObject::ConstFunc5(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr,FName Name) const
```

AST · строки 203–213

```
205 Вызывает CHECK(GCalledFunctionName.IsEmpty())
206 Записывает в GCalledFunctionName значение "ConstFunc5"
208 Вызывает CHECK(Int == GInt16Arg)
209 Вызывает CHECK(UnscopedEnum == GUnscopedEnumArg)
210 Вызывает CHECK(Str == GStrArg)
211 Вызывает CHECK(Ptr == GPtrArg)
212 Вызывает CHECK(Name == GNameArg)
```

<a id="sym-1254950"></a>

## UDynamicDelegateTestObject::ConstFunc6

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 215 · function

```
void UDynamicDelegateTestObject::ConstFunc6(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr,FName Name,bool bBool) const
```

AST · строки 215–226

```
217 Вызывает CHECK(GCalledFunctionName.IsEmpty())
218 Записывает в GCalledFunctionName значение "ConstFunc6"
220 Вызывает CHECK(Int == GInt16Arg)
221 Вызывает CHECK(UnscopedEnum == GUnscopedEnumArg)
222 Вызывает CHECK(Str == GStrArg)
223 Вызывает CHECK(Ptr == GPtrArg)
224 Вызывает CHECK(Name == GNameArg)
225 Вызывает CHECK(bBool == bGBoolArg)
```

<a id="sym-1254951"></a>

## UDynamicDelegateTestObject::ConstFunc7

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 228 · function

```
void UDynamicDelegateTestObject::ConstFunc7(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr,FName Name,bool bBool,TWeakObjectPtr<UDynamicDelegateTestObject> WeakObjPtr) const
```

AST · строки 228–240

```
230 Вызывает CHECK(GCalledFunctionName.IsEmpty())
231 Записывает в GCalledFunctionName значение "ConstFunc7"
233 Вызывает CHECK(Int == GInt16Arg)
234 Вызывает CHECK(UnscopedEnum == GUnscopedEnumArg)
235 Вызывает CHECK(Str == GStrArg)
236 Вызывает CHECK(Ptr == GPtrArg)
237 Вызывает CHECK(Name == GNameArg)
238 Вызывает CHECK(bBool == bGBoolArg)
239 Вызывает CHECK(WeakObjPtr == GWeakObjPtrArg)
```

<a id="sym-1254952"></a>

## UDynamicDelegateTestObject::FuncRetInt0

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 242 · function

```
int UDynamicDelegateTestObject::FuncRetInt0()
```

AST · строки 242–247

```
244 Вызывает Func0()
245 Записывает в GCalledFunctionName значение "FuncRetInt0"
246 Возвращает GIntRet
```

<a id="sym-1254953"></a>

## UDynamicDelegateTestObject::FuncRetInt1

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 249 · function

```
int UDynamicDelegateTestObject::FuncRetInt1(int16 Int)
```

AST · строки 249–254

```
251 Вызывает Func1(Int)
252 Записывает в GCalledFunctionName значение "FuncRetInt1"
253 Возвращает GIntRet
```

<a id="sym-1254954"></a>

## UDynamicDelegateTestObject::FuncRetInt2

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 256 · function

```
int UDynamicDelegateTestObject::FuncRetInt2(int16 Int,ETestUnscopedEnum::Type UnscopedEnum)
```

AST · строки 256–261

```
258 Вызывает Func2(Int, UnscopedEnum)
259 Записывает в GCalledFunctionName значение "FuncRetInt2"
260 Возвращает GIntRet
```

<a id="sym-1254955"></a>

## UDynamicDelegateTestObject::FuncRetInt3

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 263 · function

```
int UDynamicDelegateTestObject::FuncRetInt3(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str)
```

AST · строки 263–268

```
265 Вызывает Func3(Int, UnscopedEnum, Str)
266 Записывает в GCalledFunctionName значение "FuncRetInt3"
267 Возвращает GIntRet
```

<a id="sym-1254956"></a>

## UDynamicDelegateTestObject::FuncRetInt4

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 270 · function

```
int UDynamicDelegateTestObject::FuncRetInt4(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr)
```

AST · строки 270–275

```
272 Вызывает Func4(Int, UnscopedEnum, Str, Ptr)
273 Записывает в GCalledFunctionName значение "FuncRetInt4"
274 Возвращает GIntRet
```

<a id="sym-1254957"></a>

## UDynamicDelegateTestObject::FuncRetInt5

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 277 · function

```
int UDynamicDelegateTestObject::FuncRetInt5(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr,FName Name)
```

AST · строки 277–282

```
279 Вызывает Func5(Int, UnscopedEnum, Str, Ptr, Name)
280 Записывает в GCalledFunctionName значение "FuncRetInt5"
281 Возвращает GIntRet
```

<a id="sym-1254958"></a>

## UDynamicDelegateTestObject::FuncRetInt6

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 284 · function

```
int UDynamicDelegateTestObject::FuncRetInt6(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr,FName Name,bool bBool)
```

AST · строки 284–289

```
286 Вызывает Func6(Int, UnscopedEnum, Str, Ptr, Name, bBool)
287 Записывает в GCalledFunctionName значение "FuncRetInt6"
288 Возвращает GIntRet
```

<a id="sym-1254959"></a>

## UDynamicDelegateTestObject::FuncRetInt7

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 291 · function

```
int UDynamicDelegateTestObject::FuncRetInt7(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr,FName Name,bool bBool,TWeakObjectPtr<UDynamicDelegateTestObject> WeakObjPtr)
```

AST · строки 291–296

```
293 Вызывает Func7(Int, UnscopedEnum, Str, Ptr, Name, bBool, WeakObjPtr)
294 Записывает в GCalledFunctionName значение "FuncRetInt7"
295 Возвращает GIntRet
```

<a id="sym-1254960"></a>

## UDynamicDelegateTestObject::FuncRetStr0

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 298 · function

```
FString UDynamicDelegateTestObject::FuncRetStr0()
```

AST · строки 298–303

```
300 Вызывает Func0()
301 Записывает в GCalledFunctionName значение "FuncRetStr0"
302 Возвращает GStrRet
```

<a id="sym-1254961"></a>

## UDynamicDelegateTestObject::FuncRetStr1

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 305 · function

```
FString UDynamicDelegateTestObject::FuncRetStr1(int16 Int)
```

AST · строки 305–310

```
307 Вызывает Func1(Int)
308 Записывает в GCalledFunctionName значение "FuncRetStr1"
309 Возвращает GStrRet
```

<a id="sym-1254962"></a>

## UDynamicDelegateTestObject::FuncRetStr2

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 312 · function

```
FString UDynamicDelegateTestObject::FuncRetStr2(int16 Int,ETestUnscopedEnum::Type UnscopedEnum)
```

AST · строки 312–317

```
314 Вызывает Func2(Int, UnscopedEnum)
315 Записывает в GCalledFunctionName значение "FuncRetStr2"
316 Возвращает GStrRet
```

<a id="sym-1254963"></a>

## UDynamicDelegateTestObject::FuncRetStr3

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 319 · function

```
FString UDynamicDelegateTestObject::FuncRetStr3(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str)
```

AST · строки 319–324

```
321 Вызывает Func3(Int, UnscopedEnum, Str)
322 Записывает в GCalledFunctionName значение "FuncRetStr3"
323 Возвращает GStrRet
```

<a id="sym-1254964"></a>

## UDynamicDelegateTestObject::FuncRetStr4

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 326 · function

```
FString UDynamicDelegateTestObject::FuncRetStr4(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr)
```

AST · строки 326–331

```
328 Вызывает Func4(Int, UnscopedEnum, Str, Ptr)
329 Записывает в GCalledFunctionName значение "FuncRetStr4"
330 Возвращает GStrRet
```

<a id="sym-1254965"></a>

## UDynamicDelegateTestObject::FuncRetStr5

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 333 · function

```
FString UDynamicDelegateTestObject::FuncRetStr5(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr,FName Name)
```

AST · строки 333–338

```
335 Вызывает Func5(Int, UnscopedEnum, Str, Ptr, Name)
336 Записывает в GCalledFunctionName значение "FuncRetStr5"
337 Возвращает GStrRet
```

<a id="sym-1254966"></a>

## UDynamicDelegateTestObject::FuncRetStr6

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 340 · function

```
FString UDynamicDelegateTestObject::FuncRetStr6(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr,FName Name,bool bBool)
```

AST · строки 340–345

```
342 Вызывает Func6(Int, UnscopedEnum, Str, Ptr, Name, bBool)
343 Записывает в GCalledFunctionName значение "FuncRetStr6"
344 Возвращает GStrRet
```

<a id="sym-1254967"></a>

## UDynamicDelegateTestObject::FuncRetStr7

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 347 · function

```
FString UDynamicDelegateTestObject::FuncRetStr7(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr,FName Name,bool bBool,TWeakObjectPtr<UDynamicDelegateTestObject> WeakObjPtr)
```

AST · строки 347–352

```
349 Вызывает Func7(Int, UnscopedEnum, Str, Ptr, Name, bBool, WeakObjPtr)
350 Записывает в GCalledFunctionName значение "FuncRetStr7"
351 Возвращает GStrRet
```

<a id="sym-1254968"></a>

## UDynamicDelegateTestObject::ConstFuncRetInt0

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 354 · function

```
int UDynamicDelegateTestObject::ConstFuncRetInt0() const
```

AST · строки 354–359

```
356 Вызывает ConstFunc0()
357 Записывает в GCalledFunctionName значение "ConstFuncRetInt0"
358 Возвращает GIntRet
```

<a id="sym-1254969"></a>

## UDynamicDelegateTestObject::ConstFuncRetInt1

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 361 · function

```
int UDynamicDelegateTestObject::ConstFuncRetInt1(int16 Int) const
```

AST · строки 361–366

```
363 Вызывает ConstFunc1(Int)
364 Записывает в GCalledFunctionName значение "ConstFuncRetInt1"
365 Возвращает GIntRet
```

<a id="sym-1254970"></a>

## UDynamicDelegateTestObject::ConstFuncRetInt2

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 368 · function

```
int UDynamicDelegateTestObject::ConstFuncRetInt2(int16 Int,ETestUnscopedEnum::Type UnscopedEnum) const
```

AST · строки 368–373

```
370 Вызывает ConstFunc2(Int, UnscopedEnum)
371 Записывает в GCalledFunctionName значение "ConstFuncRetInt2"
372 Возвращает GIntRet
```

<a id="sym-1254971"></a>

## UDynamicDelegateTestObject::ConstFuncRetInt3

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 375 · function

```
int UDynamicDelegateTestObject::ConstFuncRetInt3(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str) const
```

AST · строки 375–380

```
377 Вызывает ConstFunc3(Int, UnscopedEnum, Str)
378 Записывает в GCalledFunctionName значение "ConstFuncRetInt3"
379 Возвращает GIntRet
```

<a id="sym-1254972"></a>

## UDynamicDelegateTestObject::ConstFuncRetInt4

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 382 · function

```
int UDynamicDelegateTestObject::ConstFuncRetInt4(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr) const
```

AST · строки 382–387

```
384 Вызывает ConstFunc4(Int, UnscopedEnum, Str, Ptr)
385 Записывает в GCalledFunctionName значение "ConstFuncRetInt4"
386 Возвращает GIntRet
```

<a id="sym-1254973"></a>

## UDynamicDelegateTestObject::ConstFuncRetInt5

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 389 · function

```
int UDynamicDelegateTestObject::ConstFuncRetInt5(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr,FName Name) const
```

AST · строки 389–394

```
391 Вызывает ConstFunc5(Int, UnscopedEnum, Str, Ptr, Name)
392 Записывает в GCalledFunctionName значение "ConstFuncRetInt5"
393 Возвращает GIntRet
```

<a id="sym-1254974"></a>

## UDynamicDelegateTestObject::ConstFuncRetInt6

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 396 · function

```
int UDynamicDelegateTestObject::ConstFuncRetInt6(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr,FName Name,bool bBool) const
```

AST · строки 396–401

```
398 Вызывает ConstFunc6(Int, UnscopedEnum, Str, Ptr, Name, bBool)
399 Записывает в GCalledFunctionName значение "ConstFuncRetInt6"
400 Возвращает GIntRet
```

<a id="sym-1254975"></a>

## UDynamicDelegateTestObject::ConstFuncRetInt7

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 403 · function

```
int UDynamicDelegateTestObject::ConstFuncRetInt7(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr,FName Name,bool bBool,TWeakObjectPtr<UDynamicDelegateTestObject> WeakObjPtr) const
```

AST · строки 403–408

```
405 Вызывает ConstFunc7(Int, UnscopedEnum, Str, Ptr, Name, bBool, WeakObjPtr)
406 Записывает в GCalledFunctionName значение "ConstFuncRetInt7"
407 Возвращает GIntRet
```

<a id="sym-1254976"></a>

## UDynamicDelegateTestObject::ConstFuncRetStr0

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 410 · function

```
FString UDynamicDelegateTestObject::ConstFuncRetStr0() const
```

AST · строки 410–415

```
412 Вызывает ConstFunc0()
413 Записывает в GCalledFunctionName значение "ConstFuncRetStr0"
414 Возвращает GStrRet
```

<a id="sym-1254977"></a>

## UDynamicDelegateTestObject::ConstFuncRetStr1

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 417 · function

```
FString UDynamicDelegateTestObject::ConstFuncRetStr1(int16 Int) const
```

AST · строки 417–422

```
419 Вызывает ConstFunc1(Int)
420 Записывает в GCalledFunctionName значение "ConstFuncRetStr1"
421 Возвращает GStrRet
```

<a id="sym-1254978"></a>

## UDynamicDelegateTestObject::ConstFuncRetStr2

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 424 · function

```
FString UDynamicDelegateTestObject::ConstFuncRetStr2(int16 Int,ETestUnscopedEnum::Type UnscopedEnum) const
```

AST · строки 424–429

```
426 Вызывает ConstFunc2(Int, UnscopedEnum)
427 Записывает в GCalledFunctionName значение "ConstFuncRetStr2"
428 Возвращает GStrRet
```

<a id="sym-1254979"></a>

## UDynamicDelegateTestObject::ConstFuncRetStr3

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 431 · function

```
FString UDynamicDelegateTestObject::ConstFuncRetStr3(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str) const
```

AST · строки 431–436

```
433 Вызывает ConstFunc3(Int, UnscopedEnum, Str)
434 Записывает в GCalledFunctionName значение "ConstFuncRetStr3"
435 Возвращает GStrRet
```

<a id="sym-1254980"></a>

## UDynamicDelegateTestObject::ConstFuncRetStr4

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 438 · function

```
FString UDynamicDelegateTestObject::ConstFuncRetStr4(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr) const
```

AST · строки 438–443

```
440 Вызывает ConstFunc4(Int, UnscopedEnum, Str, Ptr)
441 Записывает в GCalledFunctionName значение "ConstFuncRetStr4"
442 Возвращает GStrRet
```

<a id="sym-1254981"></a>

## UDynamicDelegateTestObject::ConstFuncRetStr5

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 445 · function

```
FString UDynamicDelegateTestObject::ConstFuncRetStr5(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr,FName Name) const
```

AST · строки 445–450

```
447 Вызывает ConstFunc5(Int, UnscopedEnum, Str, Ptr, Name)
448 Записывает в GCalledFunctionName значение "ConstFuncRetStr5"
449 Возвращает GStrRet
```

<a id="sym-1254982"></a>

## UDynamicDelegateTestObject::ConstFuncRetStr6

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 452 · function

```
FString UDynamicDelegateTestObject::ConstFuncRetStr6(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr,FName Name,bool bBool) const
```

AST · строки 452–457

```
454 Вызывает ConstFunc6(Int, UnscopedEnum, Str, Ptr, Name, bBool)
455 Записывает в GCalledFunctionName значение "ConstFuncRetStr6"
456 Возвращает GStrRet
```

<a id="sym-1254983"></a>

## UDynamicDelegateTestObject::ConstFuncRetStr7

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 459 · function

```
FString UDynamicDelegateTestObject::ConstFuncRetStr7(int16 Int,ETestUnscopedEnum::Type UnscopedEnum,FString Str,const UDynamicDelegateTestObject * Ptr,FName Name,bool bBool,TWeakObjectPtr<UDynamicDelegateTestObject> WeakObjPtr) const
```

AST · строки 459–464

```
461 Вызывает ConstFunc7(Int, UnscopedEnum, Str, Ptr, Name, bBool, WeakObjPtr)
462 Записывает в GCalledFunctionName значение "ConstFuncRetStr7"
463 Возвращает GStrRet
```

<a id="sym-1254984"></a>

## UDynamicDelegateTestObject::FuncOut1

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 466 · function

```
void UDynamicDelegateTestObject::FuncOut1(int16 & Int)
```

AST · строки 466–472

```
468 Вызывает CHECK(GCalledFunctionName.IsEmpty())
469 Записывает в GCalledFunctionName значение "FuncOut1"
470 Вызывает CHECK(Int == GInt16Arg)
471 Записывает в Int значение GInt16Out
```

<a id="sym-1254985"></a>

## UDynamicDelegateTestObject::FuncOut2

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 474 · function

```
void UDynamicDelegateTestObject::FuncOut2(int16 & Int,TEnumAsByte<ETestUnscopedEnum::Type> & UnscopedEnum)
```

AST · строки 474–480

```
476 Вызывает FuncOut1(Int)
477 Записывает в GCalledFunctionName значение "FuncOut2"
478 Вызывает CHECK(UnscopedEnum == GUnscopedEnumArg)
479 Записывает в UnscopedEnum значение GUnscopedEnumOut
```

<a id="sym-1254986"></a>

## UDynamicDelegateTestObject::FuncOut3

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 482 · function

```
void UDynamicDelegateTestObject::FuncOut3(int16 & Int,TEnumAsByte<ETestUnscopedEnum::Type> & UnscopedEnum,FString & Str)
```

AST · строки 482–488

```
484 Вызывает FuncOut2(Int, UnscopedEnum)
485 Записывает в GCalledFunctionName значение "FuncOut3"
486 Вызывает CHECK(Str == GStrArg)
487 Записывает в Str значение GStrOut
```

<a id="sym-1254987"></a>

## UDynamicDelegateTestObject::FuncOut4

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 490 · function

```
void UDynamicDelegateTestObject::FuncOut4(int16 & Int,TEnumAsByte<ETestUnscopedEnum::Type> & UnscopedEnum,FString & Str,FName & Name)
```

AST · строки 490–496

```
492 Вызывает FuncOut3(Int, UnscopedEnum, Str)
493 Записывает в GCalledFunctionName значение "FuncOut4"
494 Вызывает CHECK(Name == GNameArg)
495 Записывает в Name значение GNameOut
```

<a id="sym-1254988"></a>

## UDynamicDelegateTestObject::FuncOut5

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 498 · function

```
void UDynamicDelegateTestObject::FuncOut5(int16 & Int,TEnumAsByte<ETestUnscopedEnum::Type> & UnscopedEnum,FString & Str,FName & Name,bool & bBool)
```

AST · строки 498–504

```
500 Вызывает FuncOut4(Int, UnscopedEnum, Str, Name)
501 Записывает в GCalledFunctionName значение "FuncOut5"
502 Вызывает CHECK(bBool == bGBoolArg)
503 Записывает в bBool значение bGBoolOut
```

<a id="sym-1254989"></a>

## UDynamicDelegateTestObject::FuncOut6

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 506 · function

```
void UDynamicDelegateTestObject::FuncOut6(int16 & Int,TEnumAsByte<ETestUnscopedEnum::Type> & UnscopedEnum,FString & Str,FName & Name,bool & bBool,TWeakObjectPtr<UDynamicDelegateTestObject> & WeakObjPtr)
```

AST · строки 506–512

```
508 Вызывает FuncOut5(Int, UnscopedEnum, Str, Name, bBool)
509 Записывает в GCalledFunctionName значение "FuncOut6"
510 Вызывает CHECK(WeakObjPtr == GWeakObjPtrArg)
511 Записывает в WeakObjPtr значение GWeakObjPtrOut
```

<a id="sym-1254990"></a>

## UDynamicDelegateTestObject::ConstFuncOut1

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 514 · function

```
void UDynamicDelegateTestObject::ConstFuncOut1(int16 & Int) const
```

AST · строки 514–520

```
516 Вызывает CHECK(GCalledFunctionName.IsEmpty())
517 Записывает в GCalledFunctionName значение "ConstFuncOut1"
518 Вызывает CHECK(Int == GInt16Arg)
519 Записывает в Int значение GInt16Out
```

<a id="sym-1254991"></a>

## UDynamicDelegateTestObject::ConstFuncOut2

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 522 · function

```
void UDynamicDelegateTestObject::ConstFuncOut2(int16 & Int,TEnumAsByte<ETestUnscopedEnum::Type> & UnscopedEnum) const
```

AST · строки 522–528

```
524 Вызывает ConstFuncOut1(Int)
525 Записывает в GCalledFunctionName значение "ConstFuncOut2"
526 Вызывает CHECK(UnscopedEnum == GUnscopedEnumArg)
527 Записывает в UnscopedEnum значение GUnscopedEnumOut
```

<a id="sym-1254992"></a>

## UDynamicDelegateTestObject::ConstFuncOut3

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 530 · function

```
void UDynamicDelegateTestObject::ConstFuncOut3(int16 & Int,TEnumAsByte<ETestUnscopedEnum::Type> & UnscopedEnum,FString & Str) const
```

AST · строки 530–536

```
532 Вызывает ConstFuncOut2(Int, UnscopedEnum)
533 Записывает в GCalledFunctionName значение "ConstFuncOut3"
534 Вызывает CHECK(Str == GStrArg)
535 Записывает в Str значение GStrOut
```

<a id="sym-1254993"></a>

## UDynamicDelegateTestObject::ConstFuncOut4

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 538 · function

```
void UDynamicDelegateTestObject::ConstFuncOut4(int16 & Int,TEnumAsByte<ETestUnscopedEnum::Type> & UnscopedEnum,FString & Str,FName & Name) const
```

AST · строки 538–544

```
540 Вызывает ConstFuncOut3(Int, UnscopedEnum, Str)
541 Записывает в GCalledFunctionName значение "ConstFuncOut4"
542 Вызывает CHECK(Name == GNameArg)
543 Записывает в Name значение GNameOut
```

<a id="sym-1254994"></a>

## UDynamicDelegateTestObject::ConstFuncOut5

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 546 · function

```
void UDynamicDelegateTestObject::ConstFuncOut5(int16 & Int,TEnumAsByte<ETestUnscopedEnum::Type> & UnscopedEnum,FString & Str,FName & Name,bool & bBool) const
```

AST · строки 546–552

```
548 Вызывает ConstFuncOut4(Int, UnscopedEnum, Str, Name)
549 Записывает в GCalledFunctionName значение "ConstFuncOut5"
550 Вызывает CHECK(bBool == bGBoolArg)
551 Записывает в bBool значение bGBoolOut
```

<a id="sym-1254995"></a>

## UDynamicDelegateTestObject::ConstFuncOut6

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 554 · function

```
void UDynamicDelegateTestObject::ConstFuncOut6(int16 & Int,TEnumAsByte<ETestUnscopedEnum::Type> & UnscopedEnum,FString & Str,FName & Name,bool & bBool,TWeakObjectPtr<UDynamicDelegateTestObject> & WeakObjPtr) const
```

AST · строки 554–560

```
556 Вызывает ConstFuncOut5(Int, UnscopedEnum, Str, Name, bBool)
557 Записывает в GCalledFunctionName значение "ConstFuncOut6"
558 Вызывает CHECK(WeakObjPtr == GWeakObjPtrArg)
559 Записывает в WeakObjPtr значение GWeakObjPtrOut
```

<a id="sym-1254996"></a>

## UDynamicDelegateTestObject::FuncFloat

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 562 · function

```
void UDynamicDelegateTestObject::FuncFloat(float Float)
```

AST · строки 562–567

```
564 Вызывает CHECK(GCalledFunctionName.IsEmpty())
565 Записывает в GCalledFunctionName значение "FuncFloat"
566 Вызывает CHECK(Float == GFloatArg)
```

<a id="sym-1254997"></a>

## UDynamicDelegateTestObject::FuncDouble

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 569 · function

```
void UDynamicDelegateTestObject::FuncDouble(double Double)
```

AST · строки 569–574

```
571 Вызывает CHECK(GCalledFunctionName.IsEmpty())
572 Записывает в GCalledFunctionName значение "FuncDouble"
573 Вызывает CHECK(Double == GDoubleArg)
```

<a id="sym-1254998"></a>

## UDynamicDelegateTestObject::FuncByte

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 576 · function

```
void UDynamicDelegateTestObject::FuncByte(uint8 Byte)
```

AST · строки 576–581

```
578 Вызывает CHECK(GCalledFunctionName.IsEmpty())
579 Записывает в GCalledFunctionName значение "FuncByte"
580 Вызывает CHECK(Byte == GByteArg)
```

<a id="sym-1254999"></a>

## UDynamicDelegateTestObject::FuncInt64

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 583 · function

```
void UDynamicDelegateTestObject::FuncInt64(int64 Int64)
```

AST · строки 583–588

```
585 Вызывает CHECK(GCalledFunctionName.IsEmpty())
586 Записывает в GCalledFunctionName значение "FuncInt64"
587 Вызывает CHECK(Int64 == GInt64Arg)
```

<a id="sym-1255000"></a>

## UDynamicDelegateTestObject::FuncText

Source/Runtime/CoreUObject/Public/UObject/DynamicDelegateTestObject.cpp, строка 590 · function

```
void UDynamicDelegateTestObject::FuncText(FText Text)
```

AST · строки 590–595

```
592 Вызывает CHECK(GCalledFunctionName.IsEmpty())
593 Записывает в GCalledFunctionName значение "FuncText"
594 Вызывает CHECK(Text.EqualTo(GTextArg))
```

