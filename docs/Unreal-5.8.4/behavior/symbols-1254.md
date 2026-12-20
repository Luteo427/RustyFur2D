# Записи 1253001–1254000

[По модулям](README.md) · [Предыдущий том](symbols-1253.md) · [Следующий том](symbols-1255.md)

<a id="sym-1253001"></a>

## FPropertyBagPropertyDesc::GetMetaData

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 332 · prototype

```
UE_API FString FPropertyBagPropertyDesc::GetMetaData(FName SpecifierName) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241760)

Комментарий исходника

```
@return retrieves the metadata specifier value
```

<a id="sym-1253002"></a>

## FPropertyBagPropertyDesc::RemoveMetadata

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 335 · prototype

```
UE_API void FPropertyBagPropertyDesc::RemoveMetadata(FName SpecifierName)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241762)

Комментарий исходника

```
Remove the metadata specifier value from the property.
```

<a id="sym-1253003"></a>

## FInstancedPropertyBag::FInstancedPropertyBag

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 442 · prototype

```
FInstancedPropertyBag::FInstancedPropertyBag()
```

Явное объявление · строки 442–442

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1253004"></a>

## FInstancedPropertyBag::FInstancedPropertyBag

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 443 · prototype

```
FInstancedPropertyBag::FInstancedPropertyBag(const FInstancedPropertyBag & Other)
```

Явное объявление · строки 443–443

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1253005"></a>

## FInstancedPropertyBag::FInstancedPropertyBag

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 444 · prototype

```
FInstancedPropertyBag::FInstancedPropertyBag(FInstancedPropertyBag && Other)
```

Явное объявление · строки 444–444

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1253006"></a>

## FInstancedPropertyBag::operator =

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 446 · prototype

```
FInstancedPropertyBag & FInstancedPropertyBag::operator =(const FInstancedPropertyBag & InOther)
```

Явное объявление · строки 446–446

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1253007"></a>

## FInstancedPropertyBag::operator =

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 447 · prototype

```
FInstancedPropertyBag & FInstancedPropertyBag::operator =(FInstancedPropertyBag && InOther)
```

Явное объявление · строки 447–447

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1253008"></a>

## FInstancedPropertyBag::IsValid

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 450 · function

```
bool FInstancedPropertyBag::IsValid() const
```

Возвращает результат Value.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 450–453

```
452 Возвращает Value.IsValid()
```

<a id="sym-1253009"></a>

## FInstancedPropertyBag::Reset

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 456 · function

```
void FInstancedPropertyBag::Reset()
```

Передаёт управление Value.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 456–459

```
458 Вызывает Value.Reset()
```

<a id="sym-1253010"></a>

## FInstancedPropertyBag::InitializeFromBagStruct

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 462 · prototype

```
UE_API void FInstancedPropertyBag::InitializeFromBagStruct(const UPropertyBag * NewBagStruct)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241764)

Комментарий исходника

```
Initializes the instance from a bag struct.
```

<a id="sym-1253011"></a>

## FInstancedPropertyBag::CopyMatchingValuesByID

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 470 · prototype

```
UE_API void FInstancedPropertyBag::CopyMatchingValuesByID(const FInstancedPropertyBag & Other,TOptional<TConstArrayView<FGuid>> OptionalPropertyIdsSubset={})
```

[Разбор связанной реализации](symbols-1242.md#sym-1241765)

Комментарий исходника

```
Copies matching property values from another bag of potentially mismatching layout.
The properties are matched between the bags based on the property ID.
@param Other Reference to the bag to copy the values from
@param OptionalPropertyIdsSubset Optional array of property ids subset to copy from Other
```

<a id="sym-1253012"></a>

## FInstancedPropertyBag::CopyMatchingValuesByName

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 478 · prototype

```
UE_API void FInstancedPropertyBag::CopyMatchingValuesByName(const FInstancedPropertyBag & Other,TOptional<TConstArrayView<FName>> OptionalPropertyNamesSubset={})
```

[Разбор связанной реализации](symbols-1242.md#sym-1241766)

Комментарий исходника

```
Copies matching property values from another bag of potentially mismatching layout.
The properties are matched between the bags based on the property name.
@param Other Reference to the bag to copy the values from
@param OptionalPropertyNamesSubset Optional array of property names subset to copy from Other
```

<a id="sym-1253013"></a>

## FInstancedPropertyBag::GetNumPropertiesInBag

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 481 · prototype

```
UE_API int32 FInstancedPropertyBag::GetNumPropertiesInBag() const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241768)

Комментарий исходника

```
Returns number of the Properties in this Property Bag
```

<a id="sym-1253014"></a>

## FInstancedPropertyBag::AddProperties

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 490 · prototype

```
UE_API EPropertyBagAlterationResult FInstancedPropertyBag::AddProperties(const TConstArrayView<FPropertyBagPropertyDesc> Descs,bool bOverwrite=true)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241769)

Комментарий исходника

```
Adds properties to the bag. If property of same name already exists, it will be replaced with the new type.
Numeric property values will be converted if possible, when a property's type changes.
@param Descs Descriptors of new properties to add.
@param bOverwrite Overwrite the property if it already exists.
@return The result of the alteration.
```

<a id="sym-1253015"></a>

## FInstancedPropertyBag::AddProperty

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 501 · prototype

```
UE_API EPropertyBagAlterationResult FInstancedPropertyBag::AddProperty(const FName InName,const EPropertyBagPropertyType InValueType,const UObject * InValueTypeObject=nullptr,bool bOverwrite=true)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241771)

Комментарий исходника

```
Adds a new property to the bag. If property of same name already exists, it will be replaced with the new type.
Numeric property values will be converted if possible, when a property's type changes.
@param InName Name of the new property
@param InValueType Type of the new property
@param InValueTypeObject Type object (for struct, class, enum) of the new property
@param bOverwrite Overwrite the property if it already exists.
@return The result of the alteration.
```

<a id="sym-1253016"></a>

## FInstancedPropertyBag::AddContainerProperty

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 514 · prototype

```
UE_API EPropertyBagAlterationResult FInstancedPropertyBag::AddContainerProperty(const FName InName,const EPropertyBagContainerType InContainerType,const EPropertyBagPropertyType InValueType,const UObject * InValueTypeObject=nullptr,bool bOverwrite=true,const EPropertyBagPropertyType InKeyType=EPropertyBagPropertyType::None,const UObject * InKeyTypeObject=nullptr)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241772)

Комментарий исходника

```
Adds a new container property to the bag. If property of same name already exists, it will be replaced with the new type.
@param InName Name of the new property
@param InContainerType Type of the new container
@param InValueType Type of the new property
@param InValueTypeObject Type object (for struct, class, enum) of the new property
@param bOverwrite Overwrite the property if it already exists.
@param InKeyType Type of the new property's key
@param InKeyTypeObject Type object (for struct, class, enum) of the new property's key
@return The result of the alteration.
```

<a id="sym-1253017"></a>

## FInstancedPropertyBag::AddContainerProperty

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 527 · prototype

```
UE_API EPropertyBagAlterationResult FInstancedPropertyBag::AddContainerProperty(const FName InName,const FPropertyBagContainerTypes InContainerTypes,const EPropertyBagPropertyType InValueType,const UObject * InValueTypeObject,bool bOverwrite=true,const EPropertyBagPropertyType InKeyType=EPropertyBagPropertyType::None,const UObject * InKeyTypeObject=nullptr)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241773)

Комментарий исходника

```
Adds a new container property to the bag. If property of same name already exists, it will be replaced with the new type.
@param InName Name of the new property
@param InContainerTypes List of (optionally nested) containers to create
@param InValueType Type of the new property
@param InValueTypeObject Type object (for struct, class, enum) of the new property
@param bOverwrite Overwrite the property if it already exists.
@param InKeyType Type of the new property's key
@param InKeyTypeObject Type object (for struct, class, enum) of the new property's key
@return The result of the alteration.
```

<a id="sym-1253018"></a>

## FInstancedPropertyBag::AddMapProperty

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 540 · prototype

```
UE_API EPropertyBagAlterationResult FInstancedPropertyBag::AddMapProperty(const FName InName,const EPropertyBagPropertyType InKeyType,const EPropertyBagPropertyType InValueType,const UObject * InKeyTypeObject=nullptr,const UObject * InValueTypeObject=nullptr,const EPropertyBagContainerType InNestedContainerType=EPropertyBagContainerType::None,bool bOverwrite=true)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241774)

Комментарий исходника

```
Adds a new map property to the bag. If property of same name already exists, it will be replaced with the new type.
@param InName Name of the new property
@param InKeyType Type of the new property's key
@param InValueType Type of the new property
@param InKeyTypeObject Type object (for struct, class, enum) of the new property's key
@param InValueTypeObject Type object (for struct, class, enum) of the new property
@param InNestedContainerType Type of (optional) nested container to create
@param bOverwrite Overwrite the property if it already exists.
@return The result of the alteration.
```

<a id="sym-1253019"></a>

## FInstancedPropertyBag::AddProperty

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 550 · prototype

```
UE_API EPropertyBagAlterationResult FInstancedPropertyBag::AddProperty(const FName InName,const FProperty * InSourceProperty,bool bOverwrite=true)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241775)

Комментарий исходника

```
Adds a new property to the bag. Property type duplicated from source property to. If property of same name already exists, it will be replaced with the new type.
@param InName Name of the property to add
@param InSourceProperty The property to add
@param bOverwrite Overwrite the property if it already exists.
@return The result of the alteration.
```

<a id="sym-1253020"></a>

## FInstancedPropertyBag::DuplicateProperty

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 557 · prototype

```
UE_API EPropertyBagAlterationResult FInstancedPropertyBag::DuplicateProperty(FName InName,FName * InOutNewName=nullptr)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241776)

Комментарий исходника

```
Duplicates the given property in the bag if it exists.
@param InName Name of the existing property
@param InOutNewName Name of the new property
```

<a id="sym-1253021"></a>

## FInstancedPropertyBag::ReplaceAllPropertiesAndValues

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 565 · prototype

```
UE_API EPropertyBagResult FInstancedPropertyBag::ReplaceAllPropertiesAndValues(const TConstArrayView<FPropertyBagPropertyDesc> InDescs,const TConstArrayView<TConstArrayView<uint8>> InValues)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241777)

Комментарий исходника

```
Clears all properties, then adds the supplied properties to the bag and sets their respective values.
Numeric property values will be converted if possible, when a property's type changes.
@param InDescs Descriptors of new properties to add. Must be the same size as InValues.
@param InValues Values of new properties to add. Must be the same size as InDescs.
```

<a id="sym-1253022"></a>

## FInstancedPropertyBag::RemovePropertiesByName

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 572 · prototype

```
UE_API EPropertyBagAlterationResult FInstancedPropertyBag::RemovePropertiesByName(const TConstArrayView<FName> PropertiesToRemove)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241778)

Комментарий исходника

```
Removes properties from the bag by name if they exist.
@param PropertiesToRemove The names of the properties to remove.
@return The result of the alteration.
```

<a id="sym-1253023"></a>

## FInstancedPropertyBag::RemovePropertyByName

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 579 · prototype

```
UE_API EPropertyBagAlterationResult FInstancedPropertyBag::RemovePropertyByName(const FName PropertyToRemove)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241779)

Комментарий исходника

```
Removes a property from the bag by name if it exists.
@param PropertyToRemove The name of the property to remove.
@return The result of the alteration.
```

<a id="sym-1253024"></a>

## FInstancedPropertyBag::RenameProperty

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 587 · prototype

```
UE_API EPropertyBagAlterationResult FInstancedPropertyBag::RenameProperty(FName PropertyToRename,FName NewName)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241780)

Комментарий исходника

```
Renames a property in the bag if it exists.
@param PropertyToRename The name of the property to rename
@param NewName The new name of the property
@return The result of the alteration
```

<a id="sym-1253025"></a>

## FInstancedPropertyBag::ReorderProperty

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 596 · prototype

```
UE_API EPropertyBagAlterationResult FInstancedPropertyBag::ReorderProperty(FName SourcePropertyName,FName TargetPropertyName,bool bInsertBefore=true)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241781)

Комментарий исходника

```
Reorders a property either before or after another target property.
@param SourcePropertyName The source property to insert elsewhere in the array.
@param TargetPropertyName The target property to conduct the reorder around (before or after).
@param bInsertBefore Insert the source property before the target property. If false, it will be inserted after.
@return The result of the alteration.
```

<a id="sym-1253026"></a>

## FInstancedPropertyBag::ReorderProperty

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 605 · prototype

```
UE_API EPropertyBagAlterationResult FInstancedPropertyBag::ReorderProperty(int32 SourcePropertyIndex,int32 TargetPropertyIndex,bool bInsertBefore=true)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241782)

Комментарий исходника

```
Reorders a property either before or after another target property.
@param SourcePropertyIndex The index of the source property to insert elsewhere in the array.
@param TargetPropertyIndex The index of the target property to conduct the reorder around (before or after).
@param bInsertBefore Insert the source property before the target property. If false, it will be inserted after.
@return The result of the alteration.
```

<a id="sym-1253027"></a>

## FInstancedPropertyBag::MigrateToNewBagStruct

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 612 · prototype

```
UE_API void FInstancedPropertyBag::MigrateToNewBagStruct(const UPropertyBag * NewBagStruct)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241783)

Комментарий исходника

```
Changes the type of this bag and migrates existing values.
The properties are matched between the bags based on the property ID.
@param NewBagStruct Pointer to the new type.
```

<a id="sym-1253028"></a>

## FInstancedPropertyBag::MigrateToNewBagInstance

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 620 · prototype

```
UE_API void FInstancedPropertyBag::MigrateToNewBagInstance(const FInstancedPropertyBag & InNewBagInstance)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241784)

Комментарий исходника

```
Changes the type of this bag to the InNewBagInstance, and migrates existing values over.
Properties that do not exist in this bag will get values from NewBagInstance.
The properties are matched between the bags based on the property ID.
@param InNewBagInstance New bag composition and values used for new properties.
```

<a id="sym-1253029"></a>

## FInstancedPropertyBag::MigrateToNewBagInstanceWithOverrides

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 629 · prototype

```
UE_API void FInstancedPropertyBag::MigrateToNewBagInstanceWithOverrides(const FInstancedPropertyBag & InNewBagInstance,TConstArrayView<FGuid> OverriddenPropertyIDs)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241785)

Комментарий исходника

```
Changes the type of this bag to the InNewBagInstance, and migrates existing values over if marked as overridden in the OverriddenPropertyIDs.
Properties that does not exist in this bag, or are not overridden, will get values from InNewBagInstance.
The properties are matched between the bags based on the property ID.
@param InNewBagInstance New bag composition and values used for new properties.
@param OverriddenPropertyIDs Array if property IDs which should be copied over to the new instance.
```

<a id="sym-1253030"></a>

## FInstancedPropertyBag::GetPropertyBagStruct

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 632 · prototype

```
UE_API const UPropertyBag * FInstancedPropertyBag::GetPropertyBagStruct() const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241786)

Комментарий исходника

```
@return pointer to the property bag struct.
```

<a id="sym-1253031"></a>

## FInstancedPropertyBag::FindPropertyDescByID

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 635 · prototype

```
UE_API const FPropertyBagPropertyDesc * FInstancedPropertyBag::FindPropertyDescByID(const FGuid ID) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241787)

Комментарий исходника

```
Returns property descriptor by specified name.
```

<a id="sym-1253032"></a>

## FInstancedPropertyBag::FindPropertyDescByName

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 638 · prototype

```
UE_API const FPropertyBagPropertyDesc * FInstancedPropertyBag::FindPropertyDescByName(const FName Name) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241788)

Комментарий исходника

```
Returns property descriptor by specified ID.
```

<a id="sym-1253033"></a>

## FInstancedPropertyBag::OwnsPropertyDesc

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 641 · prototype

```
UE_API bool FInstancedPropertyBag::OwnsPropertyDesc(const FPropertyBagPropertyDesc & Desc) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241789)

Комментарий исходника

```
Returns true if we own the supplied property description, false otherwise.
```

<a id="sym-1253034"></a>

## FInstancedPropertyBag::HasSameLayout

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 644 · prototype

```
UE_API bool FInstancedPropertyBag::HasSameLayout(const FInstancedPropertyBag & Other) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241790)

Комментарий исходника

```
Returns true if our propertybag has the same layout & per property types as another propertybag.
```

<a id="sym-1253035"></a>

## FInstancedPropertyBag::GetValue

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 647 · function

```
FConstStructView FInstancedPropertyBag::GetValue() const
```

AST · строки 647–647

```
647 Возвращает Value
```

<a id="sym-1253036"></a>

## FInstancedPropertyBag::GetMutableValue

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 650 · function

```
FStructView FInstancedPropertyBag::GetMutableValue()
```

AST · строки 650–650

```
650 Возвращает Value
```

<a id="sym-1253037"></a>

## FInstancedPropertyBag::Detach

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 653 · prototype

```
UE_API FInstancedStruct FInstancedPropertyBag::Detach()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241793)

Комментарий исходника

```
Return Internal instanced struct to be able to take ownership on the internal memory of this instanced property bag. Internal value will be reset to invalid state.
```

<a id="sym-1253038"></a>

## FInstancedPropertyBag::GetValueBool

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 659 · prototype

```
UE_API TValueOrError<bool,EPropertyBagResult> FInstancedPropertyBag::GetValueBool(const FName Name) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241794)

Комментарий исходника

```
Getters
Numeric types (bool, (u)int8, (u)int16, (u)int32, (u)int64, float, double) support type conversion.
```

<a id="sym-1253039"></a>

## FInstancedPropertyBag::GetValueInt8

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 660 · prototype

```
UE_API TValueOrError<int8,EPropertyBagResult> FInstancedPropertyBag::GetValueInt8(const FName Name) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241796)

<a id="sym-1253040"></a>

## FInstancedPropertyBag::GetValueByte

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 661 · prototype

```
UE_API TValueOrError<uint8,EPropertyBagResult> FInstancedPropertyBag::GetValueByte(const FName Name) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241797)

<a id="sym-1253041"></a>

## FInstancedPropertyBag::GetValueInt16

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 662 · prototype

```
UE_API TValueOrError<int16,EPropertyBagResult> FInstancedPropertyBag::GetValueInt16(const FName Name) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241798)

<a id="sym-1253042"></a>

## FInstancedPropertyBag::GetValueUInt16

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 663 · prototype

```
UE_API TValueOrError<uint16,EPropertyBagResult> FInstancedPropertyBag::GetValueUInt16(const FName Name) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241799)

<a id="sym-1253043"></a>

## FInstancedPropertyBag::GetValueInt32

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 664 · prototype

```
UE_API TValueOrError<int32,EPropertyBagResult> FInstancedPropertyBag::GetValueInt32(const FName Name) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241800)

<a id="sym-1253044"></a>

## FInstancedPropertyBag::GetValueUInt32

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 665 · prototype

```
UE_API TValueOrError<uint32,EPropertyBagResult> FInstancedPropertyBag::GetValueUInt32(const FName Name) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241801)

<a id="sym-1253045"></a>

## FInstancedPropertyBag::GetValueInt64

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 666 · prototype

```
UE_API TValueOrError<int64,EPropertyBagResult> FInstancedPropertyBag::GetValueInt64(const FName Name) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241802)

<a id="sym-1253046"></a>

## FInstancedPropertyBag::GetValueUInt64

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 667 · prototype

```
UE_API TValueOrError<uint64,EPropertyBagResult> FInstancedPropertyBag::GetValueUInt64(const FName Name) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241803)

<a id="sym-1253047"></a>

## FInstancedPropertyBag::GetValueFloat

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 668 · prototype

```
UE_API TValueOrError<float,EPropertyBagResult> FInstancedPropertyBag::GetValueFloat(const FName Name) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241804)

<a id="sym-1253048"></a>

## FInstancedPropertyBag::GetValueDouble

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 669 · prototype

```
UE_API TValueOrError<double,EPropertyBagResult> FInstancedPropertyBag::GetValueDouble(const FName Name) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241805)

<a id="sym-1253049"></a>

## FInstancedPropertyBag::GetValueName

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 670 · prototype

```
UE_API TValueOrError<FName,EPropertyBagResult> FInstancedPropertyBag::GetValueName(const FName Name) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241806)

<a id="sym-1253050"></a>

## FInstancedPropertyBag::GetValueString

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 671 · prototype

```
UE_API TValueOrError<FString,EPropertyBagResult> FInstancedPropertyBag::GetValueString(const FName Name) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241807)

<a id="sym-1253051"></a>

## FInstancedPropertyBag::GetValueText

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 672 · prototype

```
UE_API TValueOrError<FText,EPropertyBagResult> FInstancedPropertyBag::GetValueText(const FName Name) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241808)

<a id="sym-1253052"></a>

## FInstancedPropertyBag::GetValueEnum

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 673 · prototype

```
UE_API TValueOrError<uint8,EPropertyBagResult> FInstancedPropertyBag::GetValueEnum(const FName Name,const UEnum * RequestedEnum) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241809)

<a id="sym-1253053"></a>

## FInstancedPropertyBag::GetValueEnumInt64

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 674 · prototype

```
UE_API TValueOrError<int64,EPropertyBagResult> FInstancedPropertyBag::GetValueEnumInt64(const FName Name,const UEnum * RequestedEnum) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241810)

<a id="sym-1253054"></a>

## FInstancedPropertyBag::GetValueStruct

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 675 · prototype

```
UE_API TValueOrError<FStructView,EPropertyBagResult> FInstancedPropertyBag::GetValueStruct(const FName Name,const UScriptStruct * RequestedStruct=nullptr) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241811)

<a id="sym-1253055"></a>

## FInstancedPropertyBag::GetValueObject

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 676 · prototype

```
UE_API TValueOrError<UObject *,EPropertyBagResult> FInstancedPropertyBag::GetValueObject(const FName Name,const UClass * RequestedClass=nullptr) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241812)

<a id="sym-1253056"></a>

## FInstancedPropertyBag::GetValueClass

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 677 · prototype

```
UE_API TValueOrError<UClass *,EPropertyBagResult> FInstancedPropertyBag::GetValueClass(const FName Name) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241813)

<a id="sym-1253057"></a>

## FInstancedPropertyBag::GetValueSoftPath

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 678 · prototype

```
UE_API TValueOrError<FSoftObjectPath,EPropertyBagResult> FInstancedPropertyBag::GetValueSoftPath(const FName Name) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241814)

<a id="sym-1253058"></a>

## FInstancedPropertyBag::GetValueSerializedString

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 681 · prototype

```
UE_API TValueOrError<FString,EPropertyBagResult> FInstancedPropertyBag::GetValueSerializedString(const FName Name) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241815)

Комментарий исходника

```
@return string-based serialized representation of the value.
```

<a id="sym-1253059"></a>

## FInstancedPropertyBag::GetValueEnum

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 685 · function

```
TValueOrError<T,EPropertyBagResult> FInstancedPropertyBag::GetValueEnum(const FName Name) const
```

AST · строки 685–695

```
687 Операция — static_assert(TIsEnum<T>::Value, "Should only call this with enum types");
689 Объявляет — TValueOrError<int64, EPropertyBagResult> Result = GetValueEnumInt64(Name, StaticEnum<T>());
690 Если (!Result.IsValid())
692   Возвращает MakeError(Result.GetError())
694 Возвращает MakeValue(static_cast<T>(Result.GetValue()))
```

<a id="sym-1253060"></a>

## FInstancedPropertyBag::GetValueStruct

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 699 · function

```
TValueOrError<T *,EPropertyBagResult> FInstancedPropertyBag::GetValueStruct(const FName Name) const
```

AST · строки 699–711

```
701 Объявляет — TValueOrError<FStructView, EPropertyBagResult> Result = GetValueStruct(Name, TBaseStructure<T>::Get());
702 Если (!Result.IsValid())
704   Возвращает MakeError(Result.GetError())
706 Если (T* ValuePtr = Result.GetValue().GetPtr<T>())
708   Возвращает MakeValue(ValuePtr)
710 Возвращает MakeError(EPropertyBagResult::TypeMismatch)
```

<a id="sym-1253061"></a>

## FInstancedPropertyBag::GetValueObject

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 715 · function

```
TValueOrError<T *,EPropertyBagResult> FInstancedPropertyBag::GetValueObject(const FName Name) const
```

AST · строки 715–733

```
717 Операция — static_assert(TIsDerivedFrom<T, UObject>::Value, "Should only call this with object types");
719 Объявляет — TValueOrError<UObject*, EPropertyBagResult> Result = GetValueObject(Name, T::StaticClass());
720 Если (!Result.IsValid())
722   Возвращает MakeError(Result.GetError())
724 Если (Result.GetValue() == nullptr)
726   Возвращает MakeValue(nullptr)
728 Если (T* Object = Cast<T>(Result.GetValue()))
730   Возвращает MakeValue(Object)
732 Возвращает MakeError(EPropertyBagResult::TypeMismatch)
```

<a id="sym-1253062"></a>

## FInstancedPropertyBag::GetNumericalValue

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 737 · prototype

```
TValueOrError<T,EPropertyBagResult> FInstancedPropertyBag::GetNumericalValue(const FName Desc) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241795)

<a id="sym-1253063"></a>

## FInstancedPropertyBag::GetValueBool

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 740 · prototype

```
UE_API TValueOrError<bool,EPropertyBagResult> FInstancedPropertyBag::GetValueBool(const FPropertyBagPropertyDesc & Desc) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241816)

<a id="sym-1253064"></a>

## FInstancedPropertyBag::GetValueInt8

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 741 · prototype

```
UE_API TValueOrError<int8,EPropertyBagResult> FInstancedPropertyBag::GetValueInt8(const FPropertyBagPropertyDesc & Desc) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241818)

<a id="sym-1253065"></a>

## FInstancedPropertyBag::GetValueByte

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 742 · prototype

```
UE_API TValueOrError<uint8,EPropertyBagResult> FInstancedPropertyBag::GetValueByte(const FPropertyBagPropertyDesc & Desc) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241819)

<a id="sym-1253066"></a>

## FInstancedPropertyBag::GetValueInt16

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 743 · prototype

```
UE_API TValueOrError<int16,EPropertyBagResult> FInstancedPropertyBag::GetValueInt16(const FPropertyBagPropertyDesc & Desc) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241820)

<a id="sym-1253067"></a>

## FInstancedPropertyBag::GetValueUInt16

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 744 · prototype

```
UE_API TValueOrError<uint16,EPropertyBagResult> FInstancedPropertyBag::GetValueUInt16(const FPropertyBagPropertyDesc & Desc) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241821)

<a id="sym-1253068"></a>

## FInstancedPropertyBag::GetValueInt32

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 745 · prototype

```
UE_API TValueOrError<int32,EPropertyBagResult> FInstancedPropertyBag::GetValueInt32(const FPropertyBagPropertyDesc & Desc) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241822)

<a id="sym-1253069"></a>

## FInstancedPropertyBag::GetValueUInt32

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 746 · prototype

```
UE_API TValueOrError<uint32,EPropertyBagResult> FInstancedPropertyBag::GetValueUInt32(const FPropertyBagPropertyDesc & Desc) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241823)

<a id="sym-1253070"></a>

## FInstancedPropertyBag::GetValueInt64

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 747 · prototype

```
UE_API TValueOrError<int64,EPropertyBagResult> FInstancedPropertyBag::GetValueInt64(const FPropertyBagPropertyDesc & Desc) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241824)

<a id="sym-1253071"></a>

## FInstancedPropertyBag::GetValueUInt64

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 748 · prototype

```
UE_API TValueOrError<uint64,EPropertyBagResult> FInstancedPropertyBag::GetValueUInt64(const FPropertyBagPropertyDesc & Desc) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241825)

<a id="sym-1253072"></a>

## FInstancedPropertyBag::GetValueFloat

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 749 · prototype

```
UE_API TValueOrError<float,EPropertyBagResult> FInstancedPropertyBag::GetValueFloat(const FPropertyBagPropertyDesc & Desc) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241826)

<a id="sym-1253073"></a>

## FInstancedPropertyBag::GetValueDouble

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 750 · prototype

```
UE_API TValueOrError<double,EPropertyBagResult> FInstancedPropertyBag::GetValueDouble(const FPropertyBagPropertyDesc & Desc) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241827)

<a id="sym-1253074"></a>

## FInstancedPropertyBag::GetValueName

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 751 · prototype

```
UE_API TValueOrError<FName,EPropertyBagResult> FInstancedPropertyBag::GetValueName(const FPropertyBagPropertyDesc & Desc) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241828)

<a id="sym-1253075"></a>

## FInstancedPropertyBag::GetValueString

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 752 · prototype

```
UE_API TValueOrError<FString,EPropertyBagResult> FInstancedPropertyBag::GetValueString(const FPropertyBagPropertyDesc & Desc) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241829)

<a id="sym-1253076"></a>

## FInstancedPropertyBag::GetValueText

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 753 · prototype

```
UE_API TValueOrError<FText,EPropertyBagResult> FInstancedPropertyBag::GetValueText(const FPropertyBagPropertyDesc & Desc) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241830)

<a id="sym-1253077"></a>

## FInstancedPropertyBag::GetValueEnum

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 754 · prototype

```
UE_API TValueOrError<uint8,EPropertyBagResult> FInstancedPropertyBag::GetValueEnum(const FPropertyBagPropertyDesc & Desc,const UEnum * RequestedEnum) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241831)

<a id="sym-1253078"></a>

## FInstancedPropertyBag::GetValueEnumInt64

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 755 · prototype

```
UE_API TValueOrError<int64,EPropertyBagResult> FInstancedPropertyBag::GetValueEnumInt64(const FPropertyBagPropertyDesc & Desc,const UEnum * RequestedEnum) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241832)

<a id="sym-1253079"></a>

## FInstancedPropertyBag::GetValueStruct

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 756 · prototype

```
UE_API TValueOrError<FStructView,EPropertyBagResult> FInstancedPropertyBag::GetValueStruct(const FPropertyBagPropertyDesc & Desc,const UScriptStruct * RequestedStruct=nullptr) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241833)

<a id="sym-1253080"></a>

## FInstancedPropertyBag::GetValueObject

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 757 · prototype

```
UE_API TValueOrError<UObject *,EPropertyBagResult> FInstancedPropertyBag::GetValueObject(const FPropertyBagPropertyDesc & Desc,const UClass * RequestedClass=nullptr) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241834)

<a id="sym-1253081"></a>

## FInstancedPropertyBag::GetValueClass

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 758 · prototype

```
UE_API TValueOrError<UClass *,EPropertyBagResult> FInstancedPropertyBag::GetValueClass(const FPropertyBagPropertyDesc & Desc) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241835)

<a id="sym-1253082"></a>

## FInstancedPropertyBag::GetValueSoftPath

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 759 · prototype

```
UE_API TValueOrError<FSoftObjectPath,EPropertyBagResult> FInstancedPropertyBag::GetValueSoftPath(const FPropertyBagPropertyDesc & Desc) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241836)

<a id="sym-1253083"></a>

## FInstancedPropertyBag::GetMutableArrayRef

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 760 · prototype

```
UE_API TValueOrError<FPropertyBagArrayRef,EPropertyBagResult> FInstancedPropertyBag::GetMutableArrayRef(const FPropertyBagPropertyDesc & Desc)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241837)

<a id="sym-1253084"></a>

## FInstancedPropertyBag::GetArrayRef

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 761 · prototype

```
UE_API TValueOrError<const FPropertyBagArrayRef,EPropertyBagResult> FInstancedPropertyBag::GetArrayRef(const FPropertyBagPropertyDesc & Desc) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241838)

<a id="sym-1253085"></a>

## FInstancedPropertyBag::GetMutableSetRef

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 762 · prototype

```
UE_API TValueOrError<FPropertyBagSetRef,EPropertyBagResult> FInstancedPropertyBag::GetMutableSetRef(const FPropertyBagPropertyDesc & Desc)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241839)

<a id="sym-1253086"></a>

## FInstancedPropertyBag::GetSetRef

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 763 · prototype

```
UE_API TValueOrError<const FPropertyBagSetRef,EPropertyBagResult> FInstancedPropertyBag::GetSetRef(const FPropertyBagPropertyDesc & Desc) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241840)

<a id="sym-1253087"></a>

## FInstancedPropertyBag::GetMutableMapRef

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 764 · prototype

```
UE_API TValueOrError<FPropertyBagMapRef,EPropertyBagResult> FInstancedPropertyBag::GetMutableMapRef(const FPropertyBagPropertyDesc & Desc)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241841)

<a id="sym-1253088"></a>

## FInstancedPropertyBag::GetMapRef

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 765 · prototype

```
UE_API TValueOrError<const FPropertyBagMapRef,EPropertyBagResult> FInstancedPropertyBag::GetMapRef(const FPropertyBagPropertyDesc & Desc) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241842)

<a id="sym-1253089"></a>

## FInstancedPropertyBag::GetValueEnum

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 769 · function

```
TValueOrError<T,EPropertyBagResult> FInstancedPropertyBag::GetValueEnum(const FPropertyBagPropertyDesc & Desc) const
```

AST · строки 769–779

```
771 Операция — static_assert(TIsEnum<T>::Value, "Should only call this with enum types");
773 Объявляет — TValueOrError<int64, EPropertyBagResult> Result = GetValueEnumInt64(Desc, StaticEnum<T>());
774 Если (!Result.IsValid())
776   Возвращает MakeError(Result.GetError())
778 Возвращает MakeValue(static_cast<T>(Result.GetValue()))
```

<a id="sym-1253090"></a>

## FInstancedPropertyBag::GetValueStruct

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 783 · function

```
TValueOrError<T *,EPropertyBagResult> FInstancedPropertyBag::GetValueStruct(const FPropertyBagPropertyDesc & Desc) const
```

AST · строки 783–795

```
785 Объявляет — TValueOrError<FStructView, EPropertyBagResult> Result = GetValueStruct(Desc, TBaseStructure<T>::Get());
786 Если (!Result.IsValid())
788   Возвращает MakeError(Result.GetError())
790 Если (T* ValuePtr = Result.GetValue().GetPtr<T>())
792   Возвращает MakeValue(ValuePtr)
794 Возвращает MakeError(EPropertyBagResult::TypeMismatch)
```

<a id="sym-1253091"></a>

## FInstancedPropertyBag::GetValueObject

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 799 · function

```
TValueOrError<T *,EPropertyBagResult> FInstancedPropertyBag::GetValueObject(const FPropertyBagPropertyDesc & Desc) const
```

AST · строки 799–817

```
801 Операция — static_assert(TIsDerivedFrom<T, UObject>::Value, "Should only call this with object types");
803 Объявляет — TValueOrError<UObject*, EPropertyBagResult> Result = GetValueObject(Desc, T::StaticClass());
804 Если (!Result.IsValid())
806   Возвращает MakeError(Result.GetError())
808 Если (Result.GetValue() == nullptr)
810   Возвращает MakeValue(nullptr)
812 Если (T* Object = Cast<T>(Result.GetValue()))
814   Возвращает MakeValue(Object)
816 Возвращает MakeError(EPropertyBagResult::TypeMismatch)
```

<a id="sym-1253092"></a>

## FInstancedPropertyBag::GetNumericalValue

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 821 · prototype

```
TValueOrError<T,EPropertyBagResult> FInstancedPropertyBag::GetNumericalValue(const FPropertyBagPropertyDesc & Desc) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241817)

<a id="sym-1253093"></a>

## FInstancedPropertyBag::SetValueBool

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 828 · prototype

```
UE_API EPropertyBagResult FInstancedPropertyBag::SetValueBool(const FName Name,const bool bInValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241843)

Комментарий исходника

```
Value Setters. A property must exist in that bag before it can be set.  
Numeric types (bool, (u)int8, (u)int16, (u)int32, (u)int64, float, double) support type conversion.
```

<a id="sym-1253094"></a>

## FInstancedPropertyBag::SetValueInt8

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 829 · prototype

```
UE_API EPropertyBagResult FInstancedPropertyBag::SetValueInt8(const FName Name,const int8 InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241844)

<a id="sym-1253095"></a>

## FInstancedPropertyBag::SetValueByte

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 830 · prototype

```
UE_API EPropertyBagResult FInstancedPropertyBag::SetValueByte(const FName Name,const uint8 InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241845)

<a id="sym-1253096"></a>

## FInstancedPropertyBag::SetValueInt16

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 831 · prototype

```
UE_API EPropertyBagResult FInstancedPropertyBag::SetValueInt16(const FName Name,const int16 InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241846)

<a id="sym-1253097"></a>

## FInstancedPropertyBag::SetValueUInt16

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 832 · prototype

```
UE_API EPropertyBagResult FInstancedPropertyBag::SetValueUInt16(const FName Name,const uint16 InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241847)

<a id="sym-1253098"></a>

## FInstancedPropertyBag::SetValueInt32

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 833 · prototype

```
UE_API EPropertyBagResult FInstancedPropertyBag::SetValueInt32(const FName Name,const int32 InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241848)

<a id="sym-1253099"></a>

## FInstancedPropertyBag::SetValueUInt32

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 834 · prototype

```
UE_API EPropertyBagResult FInstancedPropertyBag::SetValueUInt32(const FName Name,const uint32 InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241849)

<a id="sym-1253100"></a>

## FInstancedPropertyBag::SetValueInt64

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 835 · prototype

```
UE_API EPropertyBagResult FInstancedPropertyBag::SetValueInt64(const FName Name,const int64 InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241850)

<a id="sym-1253101"></a>

## FInstancedPropertyBag::SetValueUInt64

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 836 · prototype

```
UE_API EPropertyBagResult FInstancedPropertyBag::SetValueUInt64(const FName Name,const uint64 InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241851)

<a id="sym-1253102"></a>

## FInstancedPropertyBag::SetValueFloat

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 837 · prototype

```
UE_API EPropertyBagResult FInstancedPropertyBag::SetValueFloat(const FName Name,const float InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241852)

<a id="sym-1253103"></a>

## FInstancedPropertyBag::SetValueDouble

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 838 · prototype

```
UE_API EPropertyBagResult FInstancedPropertyBag::SetValueDouble(const FName Name,const double InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241853)

<a id="sym-1253104"></a>

## FInstancedPropertyBag::SetValueName

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 839 · prototype

```
UE_API EPropertyBagResult FInstancedPropertyBag::SetValueName(const FName Name,const FName InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241854)

<a id="sym-1253105"></a>

## FInstancedPropertyBag::SetValueString

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 840 · prototype

```
UE_API EPropertyBagResult FInstancedPropertyBag::SetValueString(const FName Name,const FString & InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241855)

<a id="sym-1253106"></a>

## FInstancedPropertyBag::SetValueText

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 841 · prototype

```
UE_API EPropertyBagResult FInstancedPropertyBag::SetValueText(const FName Name,const FText & InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241856)

<a id="sym-1253107"></a>

## FInstancedPropertyBag::SetValueEnum

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 842 · prototype

```
UE_API EPropertyBagResult FInstancedPropertyBag::SetValueEnum(const FName Name,const int64 InValue,const UEnum * Enum)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241857)

<a id="sym-1253108"></a>

## FInstancedPropertyBag::SetValueStruct

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 843 · prototype

```
UE_API EPropertyBagResult FInstancedPropertyBag::SetValueStruct(const FName Name,FConstStructView InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241858)

<a id="sym-1253109"></a>

## FInstancedPropertyBag::SetValueObject

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 844 · prototype

```
UE_API EPropertyBagResult FInstancedPropertyBag::SetValueObject(const FName Name,UObject * InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241859)

<a id="sym-1253110"></a>

## FInstancedPropertyBag::SetValueClass

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 845 · prototype

```
UE_API EPropertyBagResult FInstancedPropertyBag::SetValueClass(const FName Name,UClass * InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241860)

<a id="sym-1253111"></a>

## FInstancedPropertyBag::SetValueSoftPath

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 846 · prototype

```
UE_API EPropertyBagResult FInstancedPropertyBag::SetValueSoftPath(const FName Name,const FSoftObjectPath & InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241861)

<a id="sym-1253112"></a>

## FInstancedPropertyBag::SetValueSoftPath

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 847 · prototype

```
UE_API EPropertyBagResult FInstancedPropertyBag::SetValueSoftPath(const FName Name,const UObject * InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241862)

<a id="sym-1253113"></a>

## FInstancedPropertyBag::SetValueSerializedString

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 853 · prototype

```
UE_API EPropertyBagResult FInstancedPropertyBag::SetValueSerializedString(const FName Name,const FString & InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241863)

Комментарий исходника

```
Sets property value from a serialized representation of the value. If the string value provided
cannot be parsed by the property, the operation will fail.
```

<a id="sym-1253114"></a>

## FInstancedPropertyBag::SetValueEnum

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 857 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueEnum(const FName Name,const T InValue)
```

AST · строки 857–861

```
859 Операция — static_assert(TIsEnum<T>::Value, "Should only call this with enum types");
860 Возвращает SetValueEnum(Name, static_cast<int64>(InValue), StaticEnum<T>())
```

<a id="sym-1253115"></a>

## FInstancedPropertyBag::SetValueStruct

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 865 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueStruct(const FName Name,const T & InValue)
```

AST · строки 865–868

```
867 Возвращает SetValueStruct(Name, FConstStructView::Make(InValue))
```

<a id="sym-1253116"></a>

## FInstancedPropertyBag::SetValueObject

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 872 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueObject(const FName Name,T * InValue)
```

AST · строки 872–876

```
874 Операция — static_assert(TIsDerivedFrom<T, UObject>::Value, "Should only call this with object types");
875 Возвращает SetValueObject(Name, (UObject*)InValue)
```

<a id="sym-1253117"></a>

## FInstancedPropertyBag::SetValue

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 882 · prototype

```
UE_API EPropertyBagResult FInstancedPropertyBag::SetValue(const FName Name,const FProperty * InSourceProperty,const void * InSourceContainerAddress)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241864)

Комментарий исходника

```
Sets property value from given source property and source container address
A property must exist in that bag before it can be set.
```

<a id="sym-1253118"></a>

## FInstancedPropertyBag::SetValueBool

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 884 · prototype

```
UE_API EPropertyBagResult FInstancedPropertyBag::SetValueBool(const FPropertyBagPropertyDesc & Desc,const bool bInValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241865)

<a id="sym-1253119"></a>

## FInstancedPropertyBag::SetValueInt8

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 885 · prototype

```
UE_API EPropertyBagResult FInstancedPropertyBag::SetValueInt8(const FPropertyBagPropertyDesc & Desc,const int8 InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241866)

<a id="sym-1253120"></a>

## FInstancedPropertyBag::SetValueByte

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 886 · prototype

```
UE_API EPropertyBagResult FInstancedPropertyBag::SetValueByte(const FPropertyBagPropertyDesc & Desc,const uint8 InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241867)

<a id="sym-1253121"></a>

## FInstancedPropertyBag::SetValueInt16

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 887 · prototype

```
UE_API EPropertyBagResult FInstancedPropertyBag::SetValueInt16(const FPropertyBagPropertyDesc & Desc,const int16 InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241868)

<a id="sym-1253122"></a>

## FInstancedPropertyBag::SetValueUInt16

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 888 · prototype

```
UE_API EPropertyBagResult FInstancedPropertyBag::SetValueUInt16(const FPropertyBagPropertyDesc & Desc,const uint16 InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241869)

<a id="sym-1253123"></a>

## FInstancedPropertyBag::SetValueInt32

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 889 · prototype

```
UE_API EPropertyBagResult FInstancedPropertyBag::SetValueInt32(const FPropertyBagPropertyDesc & Desc,const int32 InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241870)

<a id="sym-1253124"></a>

## FInstancedPropertyBag::SetValueUInt32

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 890 · prototype

```
UE_API EPropertyBagResult FInstancedPropertyBag::SetValueUInt32(const FPropertyBagPropertyDesc & Desc,const uint32 InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241871)

<a id="sym-1253125"></a>

## FInstancedPropertyBag::SetValueInt64

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 891 · prototype

```
UE_API EPropertyBagResult FInstancedPropertyBag::SetValueInt64(const FPropertyBagPropertyDesc & Desc,const int64 InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241872)

<a id="sym-1253126"></a>

## FInstancedPropertyBag::SetValueUInt64

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 892 · prototype

```
UE_API EPropertyBagResult FInstancedPropertyBag::SetValueUInt64(const FPropertyBagPropertyDesc & Desc,const uint64 InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241873)

<a id="sym-1253127"></a>

## FInstancedPropertyBag::SetValueFloat

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 893 · prototype

```
UE_API EPropertyBagResult FInstancedPropertyBag::SetValueFloat(const FPropertyBagPropertyDesc & Desc,const float InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241874)

<a id="sym-1253128"></a>

## FInstancedPropertyBag::SetValueDouble

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 894 · prototype

```
UE_API EPropertyBagResult FInstancedPropertyBag::SetValueDouble(const FPropertyBagPropertyDesc & Desc,const double InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241875)

<a id="sym-1253129"></a>

## FInstancedPropertyBag::SetValueName

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 895 · prototype

```
UE_API EPropertyBagResult FInstancedPropertyBag::SetValueName(const FPropertyBagPropertyDesc & Desc,const FName InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241876)

<a id="sym-1253130"></a>

## FInstancedPropertyBag::SetValueString

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 896 · prototype

```
UE_API EPropertyBagResult FInstancedPropertyBag::SetValueString(const FPropertyBagPropertyDesc & Desc,const FString & InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241877)

<a id="sym-1253131"></a>

## FInstancedPropertyBag::SetValueText

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 897 · prototype

```
UE_API EPropertyBagResult FInstancedPropertyBag::SetValueText(const FPropertyBagPropertyDesc & Desc,const FText & InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241878)

<a id="sym-1253132"></a>

## FInstancedPropertyBag::SetValueEnum

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 898 · prototype

```
UE_API EPropertyBagResult FInstancedPropertyBag::SetValueEnum(const FPropertyBagPropertyDesc & Desc,const int64 InValue,const UEnum * Enum)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241879)

<a id="sym-1253133"></a>

## FInstancedPropertyBag::SetValueStruct

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 899 · prototype

```
UE_API EPropertyBagResult FInstancedPropertyBag::SetValueStruct(const FPropertyBagPropertyDesc & Desc,FConstStructView InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241880)

<a id="sym-1253134"></a>

## FInstancedPropertyBag::SetValueObject

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 900 · prototype

```
UE_API EPropertyBagResult FInstancedPropertyBag::SetValueObject(const FPropertyBagPropertyDesc & Desc,UObject * InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241881)

<a id="sym-1253135"></a>

## FInstancedPropertyBag::SetValueClass

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 901 · prototype

```
UE_API EPropertyBagResult FInstancedPropertyBag::SetValueClass(const FPropertyBagPropertyDesc & Desc,UClass * InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241882)

<a id="sym-1253136"></a>

## FInstancedPropertyBag::SetValueSoftPath

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 902 · prototype

```
UE_API EPropertyBagResult FInstancedPropertyBag::SetValueSoftPath(const FPropertyBagPropertyDesc & Desc,const FSoftObjectPath & InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241883)

<a id="sym-1253137"></a>

## FInstancedPropertyBag::SetValueSoftPath

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 903 · prototype

```
UE_API EPropertyBagResult FInstancedPropertyBag::SetValueSoftPath(const FPropertyBagPropertyDesc & Desc,const UObject * InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241884)

<a id="sym-1253138"></a>

## FInstancedPropertyBag::SetValueEnum

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 907 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueEnum(const FPropertyBagPropertyDesc & Desc,const T InValue)
```

AST · строки 907–911

```
909 Операция — static_assert(TIsEnum<T>::Value, "Should only call this with enum types");
910 Возвращает SetValueEnum(Desc, static_cast<int64>(InValue), StaticEnum<T>())
```

<a id="sym-1253139"></a>

## FInstancedPropertyBag::SetValueStruct

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 915 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueStruct(const FPropertyBagPropertyDesc & Desc,const T & InValue)
```

AST · строки 915–918

```
917 Возвращает SetValueStruct(Desc, FConstStructView::Make(InValue))
```

<a id="sym-1253140"></a>

## FInstancedPropertyBag::SetValueObject

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 922 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueObject(const FPropertyBagPropertyDesc & Desc,T * InValue)
```

AST · строки 922–926

```
924 Операция — static_assert(TIsDerivedFrom<T, UObject>::Value, "Should only call this with object types");
925 Возвращает SetValueObject(Desc, (UObject*)InValue)
```

<a id="sym-1253141"></a>

## FInstancedPropertyBag::GetMutableArrayRef

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 933 · prototype

```
UE_API TValueOrError<FPropertyBagArrayRef,EPropertyBagResult> FInstancedPropertyBag::GetMutableArrayRef(const FName Name)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241885)

Комментарий исходника

```
Returns helper class to modify and access an array property.
Note: The array reference is not valid after the layout of the referenced property bag has changed!
@returns helper class to modify and access arrays
```

<a id="sym-1253142"></a>

## FInstancedPropertyBag::GetArrayRef

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 940 · prototype

```
UE_API TValueOrError<const FPropertyBagArrayRef,EPropertyBagResult> FInstancedPropertyBag::GetArrayRef(const FName Name) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241886)

Комментарий исходника

```
Returns helper class to access an array property.
Note: The array reference is not valid after the layout of the referenced property bag has changed!
@returns helper class to modify and access arrays
```

<a id="sym-1253143"></a>

## FInstancedPropertyBag::GetMutableSetRef

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 947 · prototype

```
UE_API TValueOrError<FPropertyBagSetRef,EPropertyBagResult> FInstancedPropertyBag::GetMutableSetRef(const FName Name)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241887)

Комментарий исходника

```
Returns helper class to modify and access a set property.
Note: The set reference is not valid after the layout of the referenced property bag has changed!
@returns helper class to modify and access sets
```

<a id="sym-1253144"></a>

## FInstancedPropertyBag::GetSetRef

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 954 · prototype

```
UE_API TValueOrError<const FPropertyBagSetRef,EPropertyBagResult> FInstancedPropertyBag::GetSetRef(const FName Name) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241888)

Комментарий исходника

```
Returns helper class to access a set property.
Note: The set reference is not valid after the layout of the referenced property bag has changed!
@returns helper class to modify and access sets
```

<a id="sym-1253145"></a>

## FInstancedPropertyBag::GetMutableMapRef

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 961 · prototype

```
UE_API TValueOrError<FPropertyBagMapRef,EPropertyBagResult> FInstancedPropertyBag::GetMutableMapRef(const FName Name)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241889)

Комментарий исходника

```
Returns helper class to modify and access a map property.
Note: The map reference is not valid after the layout of the referenced property bag has changed!
@returns helper class to modify and access maps
```

<a id="sym-1253146"></a>

## FInstancedPropertyBag::GetMapRef

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 968 · prototype

```
UE_API TValueOrError<const FPropertyBagMapRef,EPropertyBagResult> FInstancedPropertyBag::GetMapRef(const FName Name) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241890)

Комментарий исходника

```
Returns helper class to access a map property.
Note: The map reference is not valid after the layout of the referenced property bag has changed!
@returns helper class to modify and access maps
```

<a id="sym-1253147"></a>

## FInstancedPropertyBag::Identical

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 970 · prototype

```
UE_API bool FInstancedPropertyBag::Identical(const FInstancedPropertyBag * Other,uint32 PortFlags) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241891)

<a id="sym-1253148"></a>

## FInstancedPropertyBag::Serialize

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 971 · prototype

```
UE_API bool FInstancedPropertyBag::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241893)

<a id="sym-1253149"></a>

## FInstancedPropertyBag::AddStructReferencedObjects

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 972 · prototype

```
UE_API void FInstancedPropertyBag::AddStructReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241894)

<a id="sym-1253150"></a>

## FInstancedPropertyBag::GetPreloadDependencies

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 973 · prototype

```
UE_API void FInstancedPropertyBag::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241896)

<a id="sym-1253151"></a>

## FInstancedPropertyBag::IsPropertyNameValid

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 982 · prototype

```
UE_API bool FInstancedPropertyBag::IsPropertyNameValid(const FString & Name)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241897)

Комментарий исходника

```
Checks whether a provided name is a valid property bag name to create a new property bag property.
Note: Some characters are allowed that are still invalid, but for workflow reasons they are acceptable and
should still be sanitized to remove them when adding to the property bag, ex. spaces.
@param Name The name to check for invalid characters.
@return True if the property name is void of any strictly invalid characters.
```

<a id="sym-1253152"></a>

## FInstancedPropertyBag::IsPropertyNameValid

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 991 · prototype

```
UE_API bool FInstancedPropertyBag::IsPropertyNameValid(const FName Name)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241898)

Комментарий исходника

```
Checks whether a provided name is a valid property bag name to create a new property bag property.
Note: Some characters are allowed that are still invalid, but for workflow reasons they are acceptable and
should still be sanitized to remove them when adding to the property bag, ex. spaces.
@param Name The name to check for invalid characters.
@return True if the property name is void of any strictly invalid characters.
```

<a id="sym-1253153"></a>

## FInstancedPropertyBag::SanitizePropertyName

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 999 · prototype

```
UE_API FName FInstancedPropertyBag::SanitizePropertyName(const FString & Name,const TCHAR ReplacementChar=TEXT ('_'))
```

[Разбор связанной реализации](symbols-1242.md#sym-1241899)

Комментарий исходника

```
Returns a sanitized version of the provided name without invalid characters.
@param Name The name to sanitize.
@param ReplacementChar Will replace invalid characters.
@return Potentially modified property name replacing invalid characters with the provided replacement.
```

<a id="sym-1253154"></a>

## FInstancedPropertyBag::SanitizePropertyName

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1007 · prototype

```
UE_API FName FInstancedPropertyBag::SanitizePropertyName(FName Name,const TCHAR ReplacementChar=TEXT ('_'))
```

[Разбор связанной реализации](symbols-1242.md#sym-1241900)

Комментарий исходника

```
Returns a sanitized version of the provided name without invalid characters.
@param Name The name to sanitize.
@param ReplacementChar Will replace invalid characters.
@return Potentially modified property name replacing invalid characters with the provided replacement.
```

<a id="sym-1253155"></a>

## FInstancedPropertyBag::GetValueAddress

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1010 · prototype

```
UE_API const void * FInstancedPropertyBag::GetValueAddress(const FPropertyBagPropertyDesc * Desc) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241791)

<a id="sym-1253156"></a>

## FInstancedPropertyBag::GetMutableValueAddress

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1011 · prototype

```
UE_API void * FInstancedPropertyBag::GetMutableValueAddress(const FPropertyBagPropertyDesc * Desc)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241792)

<a id="sym-1253157"></a>

## FPropertyBagArrayRef::GetAddress

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1051 · function

```
const void * FPropertyBagArrayRef::GetAddress(const int32 Index) const
```

AST · строки 1051–1060

```
1053 Если (IsValidIndex(Index) == false)
1055   Возвращает nullptr
1058 Объявляет — FPropertyBagArrayRef* NonConstThis = const_cast<FPropertyBagArrayRef*>(this);
1059 Возвращает static_cast<void*>(NonConstThis->GetRawPtr(Index))
```

<a id="sym-1253158"></a>

## FPropertyBagArrayRef::GetMutableAddress

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1062 · function

```
void * FPropertyBagArrayRef::GetMutableAddress(const int32 Index) const
```

AST · строки 1062–1071

```
1064 Если (IsValidIndex(Index) == false)
1066   Возвращает nullptr
1069 Объявляет — FPropertyBagArrayRef* NonConstThis = const_cast<FPropertyBagArrayRef*>(this);
1070 Возвращает (void*)NonConstThis->GetRawPtr(Index)
```

<a id="sym-1253159"></a>

## FPropertyBagArrayRef::FPropertyBagArrayRef

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1074 · function

```
FPropertyBagArrayRef::FPropertyBagArrayRef(const FPropertyBagPropertyDesc & InDesc,const void * InArray)
```

AST · строки 1074–1086

```
1075 Инициализирует — : FScriptArrayHelper(CastField<FArrayProperty>(InDesc.CachedProperty), InArray)
1077 Объявляет — const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(InDesc.CachedProperty);
1078 Вызывает check(ArrayProperty)
1079 Вызывает check(ArrayProperty->Inner)
1081 Записывает в ValueDesc.ValueType значение InDesc.ValueType
1082 Записывает в ValueDesc.ValueTypeObject значение InDesc.ValueTypeObject
1083 Записывает в ValueDesc.CachedProperty значение ArrayProperty->Inner
1084 Записывает в ValueDesc.ContainerTypes значение InDesc.ContainerTypes
1085 Вызывает ValueDesc.ContainerTypes.PopHead()
```

<a id="sym-1253160"></a>

## FPropertyBagArrayRef::GetValueBool

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1093 · prototype

```
UE_API TValueOrError<bool,EPropertyBagResult> FPropertyBagArrayRef::GetValueBool(const int32 Index) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241901)

<a id="sym-1253161"></a>

## FPropertyBagArrayRef::GetValueInt8

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1094 · prototype

```
UE_API TValueOrError<int8,EPropertyBagResult> FPropertyBagArrayRef::GetValueInt8(const int32 Index) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241903)

<a id="sym-1253162"></a>

## FPropertyBagArrayRef::GetValueByte

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1095 · prototype

```
UE_API TValueOrError<uint8,EPropertyBagResult> FPropertyBagArrayRef::GetValueByte(const int32 Index) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241904)

<a id="sym-1253163"></a>

## FPropertyBagArrayRef::GetValueInt16

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1096 · prototype

```
UE_API TValueOrError<int16,EPropertyBagResult> FPropertyBagArrayRef::GetValueInt16(const int32 Index) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241905)

<a id="sym-1253164"></a>

## FPropertyBagArrayRef::GetValueUInt16

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1097 · prototype

```
UE_API TValueOrError<uint16,EPropertyBagResult> FPropertyBagArrayRef::GetValueUInt16(const int32 Index) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241906)

<a id="sym-1253165"></a>

## FPropertyBagArrayRef::GetValueInt32

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1098 · prototype

```
UE_API TValueOrError<int32,EPropertyBagResult> FPropertyBagArrayRef::GetValueInt32(const int32 Index) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241907)

<a id="sym-1253166"></a>

## FPropertyBagArrayRef::GetValueUInt32

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1099 · prototype

```
UE_API TValueOrError<uint32,EPropertyBagResult> FPropertyBagArrayRef::GetValueUInt32(const int32 Index) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241908)

<a id="sym-1253167"></a>

## FPropertyBagArrayRef::GetValueInt64

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1100 · prototype

```
UE_API TValueOrError<int64,EPropertyBagResult> FPropertyBagArrayRef::GetValueInt64(const int32 Index) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241909)

<a id="sym-1253168"></a>

## FPropertyBagArrayRef::GetValueUInt64

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1101 · prototype

```
UE_API TValueOrError<uint64,EPropertyBagResult> FPropertyBagArrayRef::GetValueUInt64(const int32 Index) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241910)

<a id="sym-1253169"></a>

## FPropertyBagArrayRef::GetValueFloat

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1102 · prototype

```
UE_API TValueOrError<float,EPropertyBagResult> FPropertyBagArrayRef::GetValueFloat(const int32 Index) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241911)

<a id="sym-1253170"></a>

## FPropertyBagArrayRef::GetValueDouble

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1103 · prototype

```
UE_API TValueOrError<double,EPropertyBagResult> FPropertyBagArrayRef::GetValueDouble(const int32 Index) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241912)

<a id="sym-1253171"></a>

## FPropertyBagArrayRef::GetValueName

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1104 · prototype

```
UE_API TValueOrError<FName,EPropertyBagResult> FPropertyBagArrayRef::GetValueName(const int32 Index) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241913)

<a id="sym-1253172"></a>

## FPropertyBagArrayRef::GetValueString

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1105 · prototype

```
UE_API TValueOrError<FString,EPropertyBagResult> FPropertyBagArrayRef::GetValueString(const int32 Index) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241914)

<a id="sym-1253173"></a>

## FPropertyBagArrayRef::GetValueText

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1106 · prototype

```
UE_API TValueOrError<FText,EPropertyBagResult> FPropertyBagArrayRef::GetValueText(const int32 Index) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241915)

<a id="sym-1253174"></a>

## FPropertyBagArrayRef::GetValueEnum

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1107 · prototype

```
UE_API TValueOrError<uint8,EPropertyBagResult> FPropertyBagArrayRef::GetValueEnum(const int32 Index,const UEnum * RequestedEnum) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241916)

<a id="sym-1253175"></a>

## FPropertyBagArrayRef::GetValueEnumInt64

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1108 · prototype

```
UE_API TValueOrError<int64,EPropertyBagResult> FPropertyBagArrayRef::GetValueEnumInt64(const int32 Index,const UEnum * RequestedEnum) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241917)

<a id="sym-1253176"></a>

## FPropertyBagArrayRef::GetValueStruct

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1109 · prototype

```
UE_API TValueOrError<FStructView,EPropertyBagResult> FPropertyBagArrayRef::GetValueStruct(const int32 Index,const UScriptStruct * RequestedStruct=nullptr) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241918)

<a id="sym-1253177"></a>

## FPropertyBagArrayRef::GetValueObject

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1110 · prototype

```
UE_API TValueOrError<UObject *,EPropertyBagResult> FPropertyBagArrayRef::GetValueObject(const int32 Index,const UClass * RequestedClass=nullptr) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241919)

<a id="sym-1253178"></a>

## FPropertyBagArrayRef::GetValueClass

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1111 · prototype

```
UE_API TValueOrError<UClass *,EPropertyBagResult> FPropertyBagArrayRef::GetValueClass(const int32 Index) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241920)

<a id="sym-1253179"></a>

## FPropertyBagArrayRef::GetValueSoftPath

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1112 · prototype

```
UE_API TValueOrError<FSoftObjectPath,EPropertyBagResult> FPropertyBagArrayRef::GetValueSoftPath(const int32 Index) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241923)

<a id="sym-1253180"></a>

## FPropertyBagArrayRef::GetValueEnum

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1116 · function

```
TValueOrError<T,EPropertyBagResult> FPropertyBagArrayRef::GetValueEnum(const int32 Index) const
```

AST · строки 1116–1126

```
1118 Операция — static_assert(TIsEnum<T>::Value, "Should only call this with enum types");
1120 Объявляет — TValueOrError<int64, EPropertyBagResult> Result = GetValueEnumInt64(Index, StaticEnum<T>());
1121 Если (!Result.IsValid())
1123   Возвращает MakeError(Result.GetError())
1125 Возвращает MakeValue(static_cast<T>(Result.GetValue()))
```

<a id="sym-1253181"></a>

## FPropertyBagArrayRef::GetValueStruct

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1130 · function

```
TValueOrError<T *,EPropertyBagResult> FPropertyBagArrayRef::GetValueStruct(const int32 Index) const
```

AST · строки 1130–1142

```
1132 Объявляет — TValueOrError<FStructView, EPropertyBagResult> Result = GetValueStruct(Index, TBaseStructure<T>::Get());
1133 Если (!Result.IsValid())
1135   Возвращает MakeError(Result.GetError())
1137 Если (T* ValuePtr = Result.GetValue().GetPtr<T>())
1139   Возвращает MakeValue(ValuePtr)
1141 Возвращает MakeError(EPropertyBagResult::TypeMismatch)
```

<a id="sym-1253182"></a>

## FPropertyBagArrayRef::GetValueObject

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1146 · function

```
TValueOrError<T *,EPropertyBagResult> FPropertyBagArrayRef::GetValueObject(const int32 Index) const
```

AST · строки 1146–1164

```
1148 Операция — static_assert(TIsDerivedFrom<T, UObject>::Value, "Should only call this with object types");
1150 Объявляет — TValueOrError<UObject*, EPropertyBagResult> Result = GetValueObject(Index, T::StaticClass());
1151 Если (!Result.IsValid())
1153   Возвращает MakeError(Result.GetError())
1155 Если (Result.GetValue() == nullptr)
1157   Возвращает MakeValue(nullptr)
1159 Если (T* Object = Cast<T>(Result.GetValue()))
1161   Возвращает MakeValue(Object)
1163 Возвращает MakeError(EPropertyBagResult::TypeMismatch)
```

<a id="sym-1253183"></a>

## FPropertyBagArrayRef::GetNumericalValue

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1168 · prototype

```
TValueOrError<T,EPropertyBagResult> FPropertyBagArrayRef::GetNumericalValue(const int32 Index) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241902)

<a id="sym-1253184"></a>

## FPropertyBagArrayRef::GetMutableNestedArrayRef

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1176 · prototype

```
UE_API TValueOrError<FPropertyBagArrayRef,EPropertyBagResult> FPropertyBagArrayRef::GetMutableNestedArrayRef(const int32 Index=0) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241921)

Комментарий исходника

```
Returns helper class to modify and access a nested array (mutable version).
Note: Note: The array reference is not valid after the layout of the referenced property bag has changed!
@returns helper class to modify and access arrays
```

<a id="sym-1253185"></a>

## FPropertyBagArrayRef::GetNestedArrayRef

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1183 · prototype

```
UE_API TValueOrError<const FPropertyBagArrayRef,EPropertyBagResult> FPropertyBagArrayRef::GetNestedArrayRef(const int32 Index=0) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241922)

Комментарий исходника

```
Returns helper class to access a nested array (const version).
Note: Note: The array reference is not valid after the layout of the referenced property bag has changed!
@returns helper class to access arrays
```

<a id="sym-1253186"></a>

## FPropertyBagArrayRef::SetValueBool

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1189 · prototype

```
UE_API EPropertyBagResult FPropertyBagArrayRef::SetValueBool(const int32 Index,const bool bInValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241924)

Комментарий исходника

```
Value Setters. A property must exist in that bag before it can be set.  
Numeric types (bool, (u)int8, (u)int16, (u)int32, (u)int64, float, double) support type conversion.
```

<a id="sym-1253187"></a>

## FPropertyBagArrayRef::SetValueInt8

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1190 · prototype

```
UE_API EPropertyBagResult FPropertyBagArrayRef::SetValueInt8(const int32 Index,const int8 InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241925)

<a id="sym-1253188"></a>

## FPropertyBagArrayRef::SetValueByte

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1191 · prototype

```
UE_API EPropertyBagResult FPropertyBagArrayRef::SetValueByte(const int32 Index,const uint8 InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241926)

<a id="sym-1253189"></a>

## FPropertyBagArrayRef::SetValueInt16

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1192 · prototype

```
UE_API EPropertyBagResult FPropertyBagArrayRef::SetValueInt16(const int32 Index,const int16 InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241927)

<a id="sym-1253190"></a>

## FPropertyBagArrayRef::SetValueUInt16

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1193 · prototype

```
UE_API EPropertyBagResult FPropertyBagArrayRef::SetValueUInt16(const int32 Index,const uint16 InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241928)

<a id="sym-1253191"></a>

## FPropertyBagArrayRef::SetValueInt32

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1194 · prototype

```
UE_API EPropertyBagResult FPropertyBagArrayRef::SetValueInt32(const int32 Index,const int32 InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241929)

<a id="sym-1253192"></a>

## FPropertyBagArrayRef::SetValueUInt32

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1195 · prototype

```
UE_API EPropertyBagResult FPropertyBagArrayRef::SetValueUInt32(const int32 Index,const uint32 InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241930)

<a id="sym-1253193"></a>

## FPropertyBagArrayRef::SetValueInt64

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1196 · prototype

```
UE_API EPropertyBagResult FPropertyBagArrayRef::SetValueInt64(const int32 Index,const int64 InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241931)

<a id="sym-1253194"></a>

## FPropertyBagArrayRef::SetValueUInt64

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1197 · prototype

```
UE_API EPropertyBagResult FPropertyBagArrayRef::SetValueUInt64(const int32 Index,const uint64 InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241932)

<a id="sym-1253195"></a>

## FPropertyBagArrayRef::SetValueFloat

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1198 · prototype

```
UE_API EPropertyBagResult FPropertyBagArrayRef::SetValueFloat(const int32 Index,const float InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241933)

<a id="sym-1253196"></a>

## FPropertyBagArrayRef::SetValueDouble

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1199 · prototype

```
UE_API EPropertyBagResult FPropertyBagArrayRef::SetValueDouble(const int32 Index,const double InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241934)

<a id="sym-1253197"></a>

## FPropertyBagArrayRef::SetValueName

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1200 · prototype

```
UE_API EPropertyBagResult FPropertyBagArrayRef::SetValueName(const int32 Index,const FName InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241935)

<a id="sym-1253198"></a>

## FPropertyBagArrayRef::SetValueString

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1201 · prototype

```
UE_API EPropertyBagResult FPropertyBagArrayRef::SetValueString(const int32 Index,const FString & InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241936)

<a id="sym-1253199"></a>

## FPropertyBagArrayRef::SetValueText

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1202 · prototype

```
UE_API EPropertyBagResult FPropertyBagArrayRef::SetValueText(const int32 Index,const FText & InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241937)

<a id="sym-1253200"></a>

## FPropertyBagArrayRef::SetValueEnum

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1203 · prototype

```
UE_API EPropertyBagResult FPropertyBagArrayRef::SetValueEnum(const int32 Index,const int64 InValue,const UEnum * Enum)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241938)

<a id="sym-1253201"></a>

## FPropertyBagArrayRef::SetValueStruct

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1204 · prototype

```
UE_API EPropertyBagResult FPropertyBagArrayRef::SetValueStruct(const int32 Index,FConstStructView InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241939)

<a id="sym-1253202"></a>

## FPropertyBagArrayRef::SetValueObject

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1205 · prototype

```
UE_API EPropertyBagResult FPropertyBagArrayRef::SetValueObject(const int32 Index,UObject * InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241940)

<a id="sym-1253203"></a>

## FPropertyBagArrayRef::SetValueClass

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1206 · prototype

```
UE_API EPropertyBagResult FPropertyBagArrayRef::SetValueClass(const int32 Index,UClass * InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241941)

<a id="sym-1253204"></a>

## FPropertyBagArrayRef::SetValueSoftPath

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1207 · prototype

```
UE_API EPropertyBagResult FPropertyBagArrayRef::SetValueSoftPath(const int32 Index,const FSoftObjectPath & InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241942)

<a id="sym-1253205"></a>

## FPropertyBagArrayRef::SetValueSoftPath

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1208 · prototype

```
UE_API EPropertyBagResult FPropertyBagArrayRef::SetValueSoftPath(const int32 Index,const UObject * InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241943)

<a id="sym-1253206"></a>

## FPropertyBagArrayRef::SetValueEnum

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1212 · function

```
EPropertyBagResult FPropertyBagArrayRef::SetValueEnum(const int32 Index,const T InValue)
```

AST · строки 1212–1216

```
1214 Операция — static_assert(TIsEnum<T>::Value, "Should only call this with enum types");
1215 Возвращает SetValueEnum(Index, static_cast<int64>(InValue), StaticEnum<T>())
```

<a id="sym-1253207"></a>

## FPropertyBagArrayRef::SetValueStruct

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1220 · function

```
EPropertyBagResult FPropertyBagArrayRef::SetValueStruct(const int32 Index,const T & InValue)
```

AST · строки 1220–1223

```
1222 Возвращает SetValueStruct(Index, FConstStructView::Make(InValue))
```

<a id="sym-1253208"></a>

## FPropertyBagArrayRef::SetValueObject

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1227 · function

```
EPropertyBagResult FPropertyBagArrayRef::SetValueObject(const int32 Index,T * InValue)
```

AST · строки 1227–1231

```
1229 Операция — static_assert(TIsDerivedFrom<T, UObject>::Value, "Should only call this with object types");
1230 Возвращает SetValueObject(Index, static_cast<UObject*>(InValue))
```

<a id="sym-1253209"></a>

## FPropertyBagSetRef::FPropertyBagSetRef

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1254 · function

```
FPropertyBagSetRef::FPropertyBagSetRef(const FPropertyBagPropertyDesc & InDesc,const void * InSet)
```

AST · строки 1254–1266

```
1255 Инициализирует — : FScriptSetHelper(CastField<FSetProperty>(InDesc.CachedProperty), InSet)
1257 Объявляет — const FSetProperty* SetProperty = CastField<FSetProperty>(InDesc.CachedProperty);
1258 Вызывает check(SetProperty)
1259 Вызывает check(SetProperty->ElementProp)
1261 Записывает в ValueDesc.ValueType значение InDesc.ValueType
1262 Записывает в ValueDesc.ValueTypeObject значение InDesc.ValueTypeObject
1263 Записывает в ValueDesc.CachedProperty значение SetProperty->ElementProp
1264 Записывает в ValueDesc.ContainerTypes значение InDesc.ContainerTypes
1265 Вызывает ValueDesc.ContainerTypes.PopHead()
```

<a id="sym-1253210"></a>

## FPropertyBagSetRef::AddValueBool

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1269 · prototype

```
UE_API EPropertyBagResult FPropertyBagSetRef::AddValueBool(const bool bInValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241944)

Комментарий исходника

```
Add value to set. If value is already present, it will not be added
```

<a id="sym-1253211"></a>

## FPropertyBagSetRef::AddValueInt8

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1270 · prototype

```
UE_API EPropertyBagResult FPropertyBagSetRef::AddValueInt8(const int8 InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241945)

<a id="sym-1253212"></a>

## FPropertyBagSetRef::AddValueByte

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1271 · prototype

```
UE_API EPropertyBagResult FPropertyBagSetRef::AddValueByte(const uint8 InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241946)

<a id="sym-1253213"></a>

## FPropertyBagSetRef::AddValueInt16

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1272 · prototype

```
UE_API EPropertyBagResult FPropertyBagSetRef::AddValueInt16(const int16 InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241947)

<a id="sym-1253214"></a>

## FPropertyBagSetRef::AddValueUInt16

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1273 · prototype

```
UE_API EPropertyBagResult FPropertyBagSetRef::AddValueUInt16(const uint16 InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241948)

<a id="sym-1253215"></a>

## FPropertyBagSetRef::AddValueInt32

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1274 · prototype

```
UE_API EPropertyBagResult FPropertyBagSetRef::AddValueInt32(const int32 InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241949)

<a id="sym-1253216"></a>

## FPropertyBagSetRef::AddValueUInt32

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1275 · prototype

```
UE_API EPropertyBagResult FPropertyBagSetRef::AddValueUInt32(const uint32 InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241950)

<a id="sym-1253217"></a>

## FPropertyBagSetRef::AddValueInt64

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1276 · prototype

```
UE_API EPropertyBagResult FPropertyBagSetRef::AddValueInt64(const int64 InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241951)

<a id="sym-1253218"></a>

## FPropertyBagSetRef::AddValueUInt64

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1277 · prototype

```
UE_API EPropertyBagResult FPropertyBagSetRef::AddValueUInt64(const uint64 InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241952)

<a id="sym-1253219"></a>

## FPropertyBagSetRef::AddValueFloat

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1278 · prototype

```
UE_API EPropertyBagResult FPropertyBagSetRef::AddValueFloat(const float InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241953)

<a id="sym-1253220"></a>

## FPropertyBagSetRef::AddValueDouble

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1279 · prototype

```
UE_API EPropertyBagResult FPropertyBagSetRef::AddValueDouble(const double InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241954)

<a id="sym-1253221"></a>

## FPropertyBagSetRef::AddValueName

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1280 · prototype

```
UE_API EPropertyBagResult FPropertyBagSetRef::AddValueName(const FName InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241955)

<a id="sym-1253222"></a>

## FPropertyBagSetRef::AddValueString

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1281 · prototype

```
UE_API EPropertyBagResult FPropertyBagSetRef::AddValueString(const FString & InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241956)

<a id="sym-1253223"></a>

## FPropertyBagSetRef::AddValueText

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1282 · prototype

```
UE_API EPropertyBagResult FPropertyBagSetRef::AddValueText(const FText & InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241957)

<a id="sym-1253224"></a>

## FPropertyBagSetRef::AddValueEnum

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1283 · prototype

```
UE_API EPropertyBagResult FPropertyBagSetRef::AddValueEnum(const int64 InValue,const UEnum * Enum)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241958)

<a id="sym-1253225"></a>

## FPropertyBagSetRef::AddValueStruct

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1284 · prototype

```
UE_API EPropertyBagResult FPropertyBagSetRef::AddValueStruct(FConstStructView InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241959)

<a id="sym-1253226"></a>

## FPropertyBagSetRef::AddValueObject

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1285 · prototype

```
UE_API EPropertyBagResult FPropertyBagSetRef::AddValueObject(UObject * InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241960)

<a id="sym-1253227"></a>

## FPropertyBagSetRef::AddValueClass

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1286 · prototype

```
UE_API EPropertyBagResult FPropertyBagSetRef::AddValueClass(UClass * InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241961)

<a id="sym-1253228"></a>

## FPropertyBagSetRef::AddValueSoftPath

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1287 · prototype

```
UE_API EPropertyBagResult FPropertyBagSetRef::AddValueSoftPath(const FSoftObjectPath & InValue)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241962)

<a id="sym-1253229"></a>

## FPropertyBagSetRef::AddValueEnum

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1291 · function

```
EPropertyBagResult FPropertyBagSetRef::AddValueEnum(const T InValue)
```

AST · строки 1291–1295

```
1293 Операция — static_assert(TIsEnum<T>::Value, "Should only call this with enum types");
1294 Возвращает AddValueEnum(static_cast<int64>(InValue), StaticEnum<T>())
```

<a id="sym-1253230"></a>

## FPropertyBagSetRef::AddValueStruct

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1299 · function

```
EPropertyBagResult FPropertyBagSetRef::AddValueStruct(const T & InValue)
```

AST · строки 1299–1302

```
1301 Возвращает AddValueStruct(FConstStructView::Make(InValue))
```

<a id="sym-1253231"></a>

## FPropertyBagSetRef::AddValueObject

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1306 · function

```
EPropertyBagResult FPropertyBagSetRef::AddValueObject(T * InValue)
```

AST · строки 1306–1310

```
1308 Операция — static_assert(TIsDerivedFrom<T, UObject>::Value, "Should only call this with object types");
1309 Возвращает AddValueObject(static_cast<UObject*>(InValue))
```

<a id="sym-1253232"></a>

## FPropertyBagSetRef::Remove

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1315 · function

```
EPropertyBagResult FPropertyBagSetRef::Remove(const T & Value)
```

AST · строки 1315–1326

```
1317 Объявляет — int32 ElementIndex = FindElementIndex(&Value);
1319 Если (ElementIndex == INDEX_NONE)
1321   Возвращает EPropertyBagResult::PropertyNotFound
1324 Вызывает RemoveAt(ElementIndex)
1325 Возвращает EPropertyBagResult::Success
```

<a id="sym-1253233"></a>

## FPropertyBagSetRef::Contains

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1330 · function

```
TValueOrError<bool,EPropertyBagResult> FPropertyBagSetRef::Contains(const T & Value) const
```

AST · строки 1330–1338

```
1332 Если (ValueDesc.CachedProperty == nullptr)
1334   Возвращает MakeError(EPropertyBagResult::PropertyNotFound)
1337 Возвращает MakeValue(FindElementIndex(&Value) != INDEX_NONE)
```

<a id="sym-1253234"></a>

## FPropertyBagSetRef::Num

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1341 · function

```
UE_FORCEINLINE_HINT int32 FPropertyBagSetRef::Num() const
```

Возвращает результат FScriptSetHelper::Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1341–1344

```
1343 Возвращает FScriptSetHelper::Num()
```

<a id="sym-1253235"></a>

## FPropertyBagSetRef::Add

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1351 · function

```
EPropertyBagResult FPropertyBagSetRef::Add(const T & Value)
```

AST · строки 1351–1367

```
1353 Если (ValueDesc.CachedProperty == nullptr)
1355   Возвращает EPropertyBagResult::PropertyNotFound
1358 Объявляет — int32 ElementIndex = FindElementIndex(&Value);
1360 Если (ElementIndex != INDEX_NONE)
1362   Возвращает EPropertyBagResult::DuplicatedValue
1365 Вызывает AddElement(&Value)
1366 Возвращает EPropertyBagResult::Success
```

<a id="sym-1253236"></a>

## UPropertyBag::GetOrCreateFromDescs

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1413 · prototype

```
UE_API const UPropertyBag * UPropertyBag::GetOrCreateFromDescs(const TConstArrayView<FPropertyBagPropertyDesc> InPropertyDescs,const TCHAR * PrefixName=nullptr)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241966)

Комментарий исходника

```
Returns UPropertyBag struct based on the property descriptions passed in.
UPropertyBag struct names will be auto-generated by prefixing 'PropertyBag_' to the hash of the descriptions.
If a UPropertyBag with same name already exists, the existing object is returned.
This means that a property bags which share same layout (same descriptions) will share the same UPropertyBag.
If there are multiple properties that have the same name, only the first property is added.
The caller is expected to ensure unique names for the property descriptions.
```

<a id="sym-1253237"></a>

## UPropertyBag::SanitizePropertyDescs

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1420 · prototype

```
UE_API TArray<FPropertyBagPropertyDesc> UPropertyBag::SanitizePropertyDescs(const TArrayView<const FPropertyBagPropertyDesc> PropertyDescs)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241963)

Комментарий исходника

```
Fix property descriptions that are not properly formed.
Remove duplicated property descriptions.
Remove unsupported types.
```

<a id="sym-1253238"></a>

## UPropertyBag::GetPropertyDescs

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1423 · function

```
TConstArrayView<FPropertyBagPropertyDesc> UPropertyBag::GetPropertyDescs() const
```

AST · строки 1423–1423

```
1423 Возвращает PropertyDescs
```

<a id="sym-1253239"></a>

## UPropertyBag::FindPropertyDescByID

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1426 · prototype

```
UE_API const FPropertyBagPropertyDesc * UPropertyBag::FindPropertyDescByID(const FGuid ID) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241975)

Комментарий исходника

```
@return property description based on ID.
```

<a id="sym-1253240"></a>

## UPropertyBag::FindPropertyDescByName

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1429 · prototype

```
UE_API const FPropertyBagPropertyDesc * UPropertyBag::FindPropertyDescByName(const FName Name) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241977)

Комментарий исходника

```
@return property description based on name.
```

<a id="sym-1253241"></a>

## UPropertyBag::FindPropertyDescByPropertyName

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1432 · prototype

```
UE_API const FPropertyBagPropertyDesc * UPropertyBag::FindPropertyDescByPropertyName(const FName PropertyName) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241979)

Комментарий исходника

```
@return property description based on the created property name. The name can be different from the descriptor name due to name sanitization.
```

<a id="sym-1253242"></a>

## UPropertyBag::FindPropertyDescByProperty

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1435 · prototype

```
UE_API const FPropertyBagPropertyDesc * UPropertyBag::FindPropertyDescByProperty(const FProperty * Property) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241981)

Комментарий исходника

```
@return property description based on pointer to property.
```

<a id="sym-1253243"></a>

## UPropertyBag::FindPropertyDescByIndex

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1438 · prototype

```
UE_API const FPropertyBagPropertyDesc * UPropertyBag::FindPropertyDescByIndex(int32 Index) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241983)

Комментарий исходника

```
@return property description based on index.
```

<a id="sym-1253244"></a>

## UPropertyBag::OwnsPropertyDesc

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1441 · prototype

```
UE_API bool UPropertyBag::OwnsPropertyDesc(const FPropertyBagPropertyDesc & Desc) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241984)

Комментарий исходника

```
@return true if we own the supplied property description, false otherwise.
```

<a id="sym-1253245"></a>

## UPropertyBag::ContainsUserDefinedStruct

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1445 · prototype

```
UE_API bool UPropertyBag::ContainsUserDefinedStruct(const UUserDefinedStruct * UserDefinedStruct) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241968)

Комментарий исходника

```
@return true if any of the properties on the bag has type of the specified user defined struct.
```

<a id="sym-1253246"></a>

## UPropertyBag::DecrementRefCount

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1450 · prototype

```
UE_API void UPropertyBag::DecrementRefCount() const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241969)

<a id="sym-1253247"></a>

## UPropertyBag::IncrementRefCount

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1451 · prototype

```
UE_API void UPropertyBag::IncrementRefCount() const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241970)

<a id="sym-1253248"></a>

## UPropertyBag::InitializeStruct

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1453 · prototype

```
UE_API void UPropertyBag::InitializeStruct(void * Dest,int32 ArrayDim=1) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241972)

<a id="sym-1253249"></a>

## UPropertyBag::DestroyStruct

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1454 · prototype

```
UE_API void UPropertyBag::DestroyStruct(void * Dest,int32 ArrayDim=1) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241973)

<a id="sym-1253250"></a>

## UPropertyBag::FinishDestroy

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1455 · prototype

```
UE_API void UPropertyBag::FinishDestroy()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241974)

<a id="sym-1253251"></a>

## UPropertyBag::Link

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1456 · prototype

```
UE_API void UPropertyBag::Link(FArchive & Ar,bool bRelinkExistingProperties)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241967)

<a id="sym-1253252"></a>

## UPropertyBag::ArePropertyGuidsAvailable

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1458 · function

```
bool UPropertyBag::ArePropertyGuidsAvailable() const
```

AST · строки 1458–1461

```
1460 Возвращает PropertyDescs.Num() > 0
```

<a id="sym-1253253"></a>

## UPropertyBag::FindPropertyNameFromGuid

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1463 · prototype

```
UE_API FName UPropertyBag::FindPropertyNameFromGuid(const FGuid & PropertyID) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241985)

<a id="sym-1253254"></a>

## UPropertyBag::FindPropertyGuidFromName

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBag.h, строка 1464 · prototype

```
UE_API FGuid UPropertyBag::FindPropertyGuidFromName(const FName PropertyName) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241986)

<a id="sym-1253255"></a>

## FPropertyBagMapRef::FPropertyBagMapRef

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBagMapRef.h, строка 11 · function

```
FPropertyBagMapRef::FPropertyBagMapRef(const FPropertyBagPropertyDesc & InDesc,const void * InMap)
```

Границы Ctags · строки 11–33

```
14 Объявляет — const FMapProperty* MapProperty = CastField<FMapProperty>(InDesc.CachedProperty);
15 Вызывает check(MapProperty)
16 Вызывает check(MapProperty->KeyProp)
17 Вызывает check(MapProperty->ValueProp)
19 Записывает в KeyDesc.ValueType значение InDesc.KeyType
20 Записывает в KeyDesc.ValueTypeObject значение InDesc.KeyTypeObject
21 Записывает в KeyDesc.CachedProperty значение MapProperty->KeyProp
22 Вызывает KeyDesc.ContainerTypes.Reset()
23 Записывает в ValueDesc.ValueType значение InDesc.ValueType
24 Записывает в ValueDesc.ValueTypeObject значение InDesc.ValueTypeObject
25 Записывает в ValueDesc.CachedProperty значение MapProperty->ValueProp
26 Записывает в ValueDesc.ContainerTypes значение InDesc.ContainerTypes
27 Вызывает ValueDesc.ContainerTypes.PopHead()
28 Если (ValueDesc.ContainerTypes.GetFirstContainerType() == EPropertyBagContainerType::Map)
30   Записывает в ValueDesc.KeyType значение InDesc.KeyType
31   Записывает в ValueDesc.KeyTypeObject значение InDesc.KeyTypeObject
```

<a id="sym-1253256"></a>

## FPropertyBagMapRef::Empty

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBagMapRef.h, строка 37 · function

```
void FPropertyBagMapRef::Empty()
```

Передаёт управление FScriptMapHelper::EmptyValues без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает FScriptMapHelper::EmptyValues()
```

<a id="sym-1253257"></a>

## FPropertyBagMapRef::Contains

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBagMapRef.h, строка 43 · function

```
TValueOrError<bool,EPropertyBagResult> FPropertyBagMapRef::Contains(const KeyType & InKey) const
```

AST · строки 43–57

```
45 Объявляет — EPropertyBagResult Result = CheckType<KeyType>(KeyDesc, InKey);
46 Если (Result != EPropertyBagResult::Success)
48   Возвращает MakeError(Result)
51 Объявляет — const int32 PairIndex = Call<KeyType, int32>([this](const void* Key) { return const_cast<FPropertyBagMapRef*>(this)->FindMapPairIndexFromHash(Key); }, KeyDesc, InKey);
56 Возвращает MakeValue(PairIndex != INDEX_NONE)
```

<a id="sym-1253258"></a>

## FPropertyBagMapRef::Contains::__anon3e40f1af0102

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBagMapRef.h, строка 52 · function

```
FPropertyBagMapRef::Contains::__anon3e40f1af0102(const void* Key)
```

Лямбда AST · строки 52–54

```
51 Захват лямбды — [this]
53 Возвращает const_cast<FPropertyBagMapRef*>(this)->FindMapPairIndexFromHash(Key)
```

<a id="sym-1253259"></a>

## FPropertyBagMapRef::Find

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBagMapRef.h, строка 60 · function

```
TValueOrError<ValueType,EPropertyBagResult> FPropertyBagMapRef::Find(const KeyType & InKey) const
```

AST · строки 60–88

```
62 Объявляет — EPropertyBagResult Result = CheckType<KeyType>(KeyDesc, InKey);
63 Если (Result != EPropertyBagResult::Success)
65   Возвращает MakeError(Result)
68 Объявляет — uint8* RawValue = Call<KeyType, uint8*>([this](const void* Key) { return const_cast<FPropertyBagMapRef*>(this)->FindValueFromHash(Key); }, KeyDesc, InKey);
73 Если (RawValue == nullptr)
75   Возвращает MakeError(EPropertyBagResult::PropertyNotFound)
78 Объявляет — ValueType Value;
79 Вызывает Convert(ValueDesc, RawValue, Value)
81 Записывает в Result значение CheckType<ValueType>(ValueDesc, Value)
82 Если (Result != EPropertyBagResult::Success)
84   Возвращает MakeError(Result)
87 Возвращает MakeValue(Value)
```

<a id="sym-1253260"></a>

## FPropertyBagMapRef::Find::__anon3e40f1af0202

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBagMapRef.h, строка 69 · function

```
FPropertyBagMapRef::Find::__anon3e40f1af0202(const void* Key)
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — [this]
70 Возвращает const_cast<FPropertyBagMapRef*>(this)->FindValueFromHash(Key)
```

<a id="sym-1253261"></a>

## FPropertyBagMapRef::Add

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBagMapRef.h, строка 91 · function

```
EPropertyBagResult FPropertyBagMapRef::Add(const KeyType & InKey)
```

AST · строки 91–107

```
93 Объявляет — TValueOrError<bool, EPropertyBagResult> Result = Contains(InKey);
94 Если (Result.HasError())
96   Возвращает Result.GetError()
98 Если (Result.GetValue())
100   Возвращает EPropertyBagResult::DuplicatedValue
103 Объявляет — void* RawValue = Call<KeyType, void*>([this](const void* Key) { return FScriptMapHelper::FindOrAdd(Key); }, KeyDesc, InKey);
104 Вызывает check(RawValue)
106 Возвращает EPropertyBagResult::Success
```

<a id="sym-1253262"></a>

## FPropertyBagMapRef::Add::__anon3e40f1af0302

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBagMapRef.h, строка 103 · function

```
FPropertyBagMapRef::Add::__anon3e40f1af0302(const void* Key)
```

Лямбда AST · строки 103–103

```
103 Захват лямбды — [this]
103 Возвращает FScriptMapHelper::FindOrAdd(Key)
```

<a id="sym-1253263"></a>

## FPropertyBagMapRef::Add

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBagMapRef.h, строка 110 · function

```
EPropertyBagResult FPropertyBagMapRef::Add(const KeyType & InKey,const ValueType & InValue)
```

AST · строки 110–125

```
112 Объявляет — EPropertyBagResult Result = CheckType<KeyType>(KeyDesc, InKey);
113 Если (Result != EPropertyBagResult::Success)
115   Возвращает Result
118 Записывает в Result значение CheckType<ValueType>(ValueDesc, InValue)
119 Если (Result != EPropertyBagResult::Success)
121   Возвращает Result
124 Возвращает AddPair(KeyDesc, InKey, ValueDesc, InValue)
```

<a id="sym-1253264"></a>

## FPropertyBagMapRef::Remove

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBagMapRef.h, строка 128 · function

```
EPropertyBagResult FPropertyBagMapRef::Remove(const KeyType & InKey)
```

AST · строки 128–139

```
130 Объявляет — EPropertyBagResult Result = CheckType<KeyType>(KeyDesc, InKey);
131 Если (Result != EPropertyBagResult::Success)
133   Возвращает Result
136 Объявляет — const bool bWasRemoved = Call<KeyType, bool>([this](const void* Key) { return FScriptMapHelper::RemovePair(Key); }, KeyDesc, InKey);
138 Возвращает bWasRemoved ? EPropertyBagResult::Success : EPropertyBagResult::PropertyNotFound
```

<a id="sym-1253265"></a>

## FPropertyBagMapRef::Remove::__anon3e40f1af0402

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBagMapRef.h, строка 136 · function

```
FPropertyBagMapRef::Remove::__anon3e40f1af0402(const void* Key)
```

Лямбда AST · строки 136–136

```
136 Захват лямбды — [this]
136 Возвращает FScriptMapHelper::RemovePair(Key)
```

<a id="sym-1253266"></a>

## FPropertyBagMapRef::GetMutableNestedArrayRef

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBagMapRef.h, строка 142 · function

```
TValueOrError<FPropertyBagArrayRef,EPropertyBagResult> FPropertyBagMapRef::GetMutableNestedArrayRef(const KeyType & InKey)
```

AST · строки 142–162

```
144 Объявляет — EPropertyBagResult Result = CheckType<KeyType>(KeyDesc, InKey);
145 Если (Result != EPropertyBagResult::Success)
147   Возвращает MakeError(Result)
150 Если (ValueDesc.ContainerTypes.GetFirstContainerType() != EPropertyBagContainerType::Array)
152   Возвращает MakeError(EPropertyBagResult::TypeMismatch)
155 Объявляет — uint8* RawValue = Call<KeyType, uint8*>([this](const void* Key) { return FScriptMapHelper::FindValueFromHash(Key); }, KeyDesc, InKey);
156 Если (RawValue == nullptr)
158   Возвращает MakeError(EPropertyBagResult::PropertyNotFound)
161 Возвращает MakeValue(FPropertyBagArrayRef(ValueDesc, RawValue))
```

<a id="sym-1253267"></a>

## FPropertyBagMapRef::GetMutableNestedArrayRef::__anon3e40f1af0502

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBagMapRef.h, строка 155 · function

```
FPropertyBagMapRef::GetMutableNestedArrayRef::__anon3e40f1af0502(const void* Key)
```

Лямбда AST · строки 155–155

```
155 Захват лямбды — [this]
155 Возвращает FScriptMapHelper::FindValueFromHash(Key)
```

<a id="sym-1253268"></a>

## FPropertyBagMapRef::GetNestedArrayRef

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBagMapRef.h, строка 165 · function

```
TValueOrError<const FPropertyBagArrayRef,EPropertyBagResult> FPropertyBagMapRef::GetNestedArrayRef(const KeyType & InKey)
```

AST · строки 165–174

```
167 Объявляет — TValueOrError<FPropertyBagArrayRef, EPropertyBagResult> Result = GetMutableNestedArrayRef(InKey);
168 Если (Result.HasError())
170   Возвращает MakeError(Result.GetError())
173 Возвращает MakeValue(Result.GetValue())
```

<a id="sym-1253269"></a>

## FPropertyBagMapRef::GetMutableNestedSetRef

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBagMapRef.h, строка 177 · function

```
TValueOrError<FPropertyBagSetRef,EPropertyBagResult> FPropertyBagMapRef::GetMutableNestedSetRef(const KeyType & InKey)
```

AST · строки 177–197

```
179 Объявляет — EPropertyBagResult Result = CheckType<KeyType>(KeyDesc, InKey);
180 Если (Result != EPropertyBagResult::Success)
182   Возвращает MakeError(Result)
185 Если (ValueDesc.ContainerTypes.GetFirstContainerType() != EPropertyBagContainerType::Set)
187   Возвращает MakeError(EPropertyBagResult::TypeMismatch)
190 Объявляет — uint8* RawValue = Call<KeyType, uint8*>([this](const void* Key) { return FScriptMapHelper::FindValueFromHash(Key); }, KeyDesc, InKey);
191 Если (RawValue == nullptr)
193   Возвращает MakeError(EPropertyBagResult::PropertyNotFound)
196 Возвращает MakeValue(FPropertyBagSetRef(ValueDesc, RawValue))
```

<a id="sym-1253270"></a>

## FPropertyBagMapRef::GetMutableNestedSetRef::__anon3e40f1af0602

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBagMapRef.h, строка 190 · function

```
FPropertyBagMapRef::GetMutableNestedSetRef::__anon3e40f1af0602(const void* Key)
```

Лямбда AST · строки 190–190

```
190 Захват лямбды — [this]
190 Возвращает FScriptMapHelper::FindValueFromHash(Key)
```

<a id="sym-1253271"></a>

## FPropertyBagMapRef::GetNestedSetRef

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBagMapRef.h, строка 200 · function

```
TValueOrError<const FPropertyBagSetRef,EPropertyBagResult> FPropertyBagMapRef::GetNestedSetRef(const KeyType & InKey)
```

AST · строки 200–209

```
202 Объявляет — TValueOrError<FPropertyBagSetRef, EPropertyBagResult> Result = GetMutableNestedSetRef(InKey);
203 Если (Result.HasError())
205   Возвращает MakeError(Result.GetError())
208 Возвращает MakeValue(Result.GetValue())
```

<a id="sym-1253272"></a>

## FPropertyBagMapRef::GetMutableNestedMapRef

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBagMapRef.h, строка 212 · function

```
TValueOrError<FPropertyBagMapRef,EPropertyBagResult> FPropertyBagMapRef::GetMutableNestedMapRef(const KeyType & InKey)
```

AST · строки 212–232

```
214 Объявляет — EPropertyBagResult Result = CheckType<KeyType>(KeyDesc, InKey);
215 Если (Result != EPropertyBagResult::Success)
217   Возвращает MakeError(Result)
220 Если (ValueDesc.ContainerTypes.GetFirstContainerType() != EPropertyBagContainerType::Map)
222   Возвращает MakeError(EPropertyBagResult::TypeMismatch)
225 Объявляет — uint8* RawValue = Call<KeyType, uint8*>([this](const void* Key) { return FScriptMapHelper::FindValueFromHash(Key); }, KeyDesc, InKey);
226 Если (RawValue == nullptr)
228   Возвращает MakeError(EPropertyBagResult::PropertyNotFound)
231 Возвращает MakeValue(FPropertyBagMapRef(ValueDesc, RawValue))
```

<a id="sym-1253273"></a>

## FPropertyBagMapRef::GetMutableNestedMapRef::__anon3e40f1af0702

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBagMapRef.h, строка 225 · function

```
FPropertyBagMapRef::GetMutableNestedMapRef::__anon3e40f1af0702(const void* Key)
```

Лямбда AST · строки 225–225

```
225 Захват лямбды — [this]
225 Возвращает FScriptMapHelper::FindValueFromHash(Key)
```

<a id="sym-1253274"></a>

## FPropertyBagMapRef::GetNestedMapRef

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBagMapRef.h, строка 235 · function

```
TValueOrError<const FPropertyBagMapRef,EPropertyBagResult> FPropertyBagMapRef::GetNestedMapRef(const KeyType & InKey)
```

AST · строки 235–244

```
237 Объявляет — TValueOrError<FPropertyBagMapRef, EPropertyBagResult> Result = GetMutableNestedMapRef(InKey);
238 Если (Result.HasError())
240   Возвращает MakeError(Result.GetError())
243 Возвращает MakeValue(Result.GetValue())
```

<a id="sym-1253275"></a>

## FPropertyBagMapRef::CheckType

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBagMapRef.h, строка 249 · function

```
EPropertyBagResult FPropertyBagMapRef::CheckType(FPropertyBagPropertyDesc InDesc,const T InValue)
```

AST · строки 249–267

```
251 Если (!InDesc.ContainerTypes.IsEmpty())
253   Возвращает EPropertyBagResult::TypeMismatch
256 Если (InDesc.ValueType == EPropertyBagPropertyType::Enum)
258   Объявляет — const FEnumProperty* EnumProperty = CastField<FEnumProperty>(InDesc.CachedProperty);
260   Если (EnumProperty && EnumProperty->GetEnum() == StaticEnum<T>())
262     Возвращает EPropertyBagResult::Success
266 Возвращает EPropertyBagResult::TypeMismatch
```

<a id="sym-1253276"></a>

## FPropertyBagMapRef::CheckType

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBagMapRef.h, строка 270 · function

```
EPropertyBagResult FPropertyBagMapRef::CheckType(FPropertyBagPropertyDesc InDesc,const T InValue)
```

AST · строки 270–292

```
272 Если (!InDesc.ContainerTypes.IsEmpty())
274   Возвращает EPropertyBagResult::TypeMismatch
277 Если (InDesc.ValueType == EPropertyBagPropertyType::Struct)
279   Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(InDesc.CachedProperty);
281   Если (StructProperty && StructProperty->Struct == TBaseStructure<T>::Get())
283     Возвращает EPropertyBagResult::Success
286 Иначе
286   Если (TIsDerivedFrom<T, FSoftObjectPath>::Value && (InDesc.ValueType == EPropertyBagPropertyType::SoftObject || InDesc.ValueType == EPropertyBagPropertyType::SoftClass))
288     Возвращает EPropertyBagResult::Success
291 Возвращает EPropertyBagResult::TypeMismatch
```

<a id="sym-1253277"></a>

## FPropertyBagMapRef::CheckType

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBagMapRef.h, строка 295 · function

```
EPropertyBagResult FPropertyBagMapRef::CheckType(FPropertyBagPropertyDesc InDesc,const UObject * InValue)
```

AST · строки 295–345

```
297 Если (!InDesc.ContainerTypes.IsEmpty())
299   Возвращает EPropertyBagResult::TypeMismatch
302 Если (InDesc.ValueType == EPropertyBagPropertyType::Object || InDesc.ValueType == EPropertyBagPropertyType::SoftObject)
304   Если (!IsValid(InValue))
306     Возвращает EPropertyBagResult::Success
308   Иначе
308     Если (const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(InDesc.CachedProperty))
310       Объявляет — const UClass* Class = InValue->GetClass();
311       Объявляет — const UClass* PropertyClass = ObjectProperty->PropertyClass;
313       Если (Class && PropertyClass && Class->IsChildOf(PropertyClass))
315         Возвращает EPropertyBagResult::Success
319 Иначе
319   Если (InDesc.ValueType == EPropertyBagPropertyType::Class || InDesc.ValueType == EPropertyBagPropertyType::SoftClass)
321     Если (!IsValid(InValue))
323       Возвращает EPropertyBagResult::Success
326     Объявляет — const UClass* Class = Cast<UClass>(InValue);
327     Объявляет — const UClass* PropertyClass = nullptr;
329     Если (const FClassProperty* ClassProperty = CastField<FClassProperty>(InDesc.CachedProperty))
331       Записывает в PropertyClass значение ClassProperty->MetaClass
333     Иначе
333       Если (const FSoftClassProperty* SoftClassProperty = CastField<FSoftClassProperty>(InDesc.CachedProperty))
335         Записывает в PropertyClass значение SoftClassProperty->MetaClass
338     Если (Class && PropertyClass && Class->IsChildOf(PropertyClass))
340       Возвращает EPropertyBagResult::Success
344 Возвращает EPropertyBagResult::TypeMismatch
```

<a id="sym-1253278"></a>

## FPropertyBagMapRef::CheckType

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBagMapRef.h, строка 348 · function

```
EPropertyBagResult FPropertyBagMapRef::CheckType(FPropertyBagPropertyDesc InDesc,const T InValue)
```

AST · строки 348–377

```
350 Если (!InDesc.ContainerTypes.IsEmpty())
352   Возвращает EPropertyBagResult::TypeMismatch
357 Если ((std::is_same_v<T, bool> && InDesc.ValueType == EPropertyBagPropertyType::Bool) || (std::is_same_v<T, uint8> && InDesc.ValueType == EPropertyBagPropertyType::Byte) || (std::is_same_v<T, int8> && InDesc.ValueType == EPropertyBagPropertyType::Int8) || (std::is_same_v<T, int16> && InDesc.ValueType == EPropertyBagPropertyType::Int16) || (std::is_same_v<T, int32> && InDesc.ValueType == EPropertyBagPropertyType::Int32) || (std::is_same_v<T, int64> && InDesc.ValueType == EPropertyBagPropertyType::Int64) || (std::is_same_v<T, uint16> && InDesc.ValueType == EPropertyBagPropertyType::UInt16) || (std::is_same_v<T, uint32> && InDesc.ValueType == EPropertyBagPropertyType::UInt32) || (std::is_same_v<T, uint64> && InDesc.ValueType == EPropertyBagPropertyType::UInt64) || (std::is_same_v<T, float> && InDesc.ValueType == EPropertyBagPropertyType::Float) || (std::is_same_v<T, double> && InDesc.ValueType == EPropertyBagPropertyType::Double) || (std::is_same_v<T, FName> && InDesc.ValueType == EPropertyBagPropertyType::Name) || (std::is_same_v<T, FString> && InDesc.ValueType == EPropertyBagPropertyType::String) || (std::is_same_v<T, FText> && InDesc.ValueType == EPropertyBagPropertyType::Text) || (std::is_same_v<T, FSoftObjectPtr> && InDesc.ValueType == EPropertyBagPropertyType::SoftObject))
373   Возвращает EPropertyBagResult::Success
376 Возвращает EPropertyBagResult::TypeMismatch
```

<a id="sym-1253279"></a>

## FPropertyBagMapRef::Call

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBagMapRef.h, строка 380 · function

```
ReturnType FPropertyBagMapRef::Call(TFunction<ReturnType (const void *)> && Func,const FPropertyBagPropertyDesc & InDesc,const T & InValue)
```

AST · строки 380–391

```
382 Если (TIsDerivedFrom<T, FSoftObjectPath>::Value || TIsDerivedFrom<std::remove_pointer_t<T>, UObject>::Value)
384   Если (InDesc.ValueType == EPropertyBagPropertyType::SoftObject || InDesc.ValueType == EPropertyBagPropertyType::SoftClass)
386     Возвращает Call(MoveTemp(Func), InDesc, FSoftObjectPtr(InValue))
390 Возвращает Func(&InValue)
```

<a id="sym-1253280"></a>

## FPropertyBagMapRef::Convert

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBagMapRef.h, строка 394 · function

```
void FPropertyBagMapRef::Convert(const FPropertyBagPropertyDesc & InDesc,void * InValue,T & OutValue)
```

AST · строки 394–429

```
396 Если (TIsDerivedFrom<std::remove_pointer_t<T>, UObject>::Value)
398   Операция — static_assert(std::is_pointer_v<T>);
400   Если (InDesc.ValueType == EPropertyBagPropertyType::SoftObject || InDesc.ValueType == EPropertyBagPropertyType::SoftClass)
402     Объявляет — const FObjectPropertyBase* ObjectProperty = CastFieldChecked<FObjectPropertyBase>(InDesc.CachedProperty);
403     Вызывает check(ObjectProperty->PropertyClass)
405     Записывает в OutValue значение Cast<std::remove_pointer_t<T>>(ObjectProperty->GetObjectPropertyValue(InValue))
406     Завершает вызов без значения
409 Иначе
409   Если (TIsDerivedFrom<T, FSoftObjectPath>::Value)
411     Если (InDesc.ValueType == EPropertyBagPropertyType::SoftObject || InDesc.ValueType == EPropertyBagPropertyType::SoftClass)
413       Объявляет — const FSoftObjectProperty* SoftObjectProperty = CastFieldChecked<FSoftObjectProperty>(InDesc.CachedProperty);
414       Вызывает check(SoftObjectProperty->PropertyClass)
416       Если (TIsDerivedFrom<T, FSoftClassPath>::Value)
418         Записывает в OutValue значение FSoftClassPath(SoftObjectProperty->GetPropertyValue(InValue).ToSoftObjectPath().ToString())
420       Иначе
422         Записывает в OutValue значение SoftObjectProperty->GetPropertyValue(InValue).ToSoftObjectPath()
424       Завершает вызов без значения
428 Записывает в OutValue значение *reinterpret_cast<T*>(InValue)
```

<a id="sym-1253281"></a>

## FPropertyBagMapRef::AddPair

Source/Runtime/CoreUObject/Public/StructUtils/PropertyBagMapRef.h, строка 432 · function

```
EPropertyBagResult FPropertyBagMapRef::AddPair(const FPropertyBagPropertyDesc & InKeyDesc,const KeyType & InKey,const FPropertyBagPropertyDesc & InValueDesc,const ValueType & InValue)
```

AST · строки 432–462

```
434 Если ( (TIsDerivedFrom<KeyType, FSoftObjectPath>::Value || TIsDerivedFrom<std::remove_pointer_t<KeyType>, UObject>::Value) && (TIsDerivedFrom<ValueType, FSoftObjectPath>::Value || TIsDerivedFrom<std::remove_pointer_t<ValueType>, UObject>::Value) )
439   Если ((InKeyDesc.ValueType == EPropertyBagPropertyType::SoftObject || InKeyDesc.ValueType == EPropertyBagPropertyType::SoftClass) && (InValueDesc.ValueType == EPropertyBagPropertyType::SoftObject || InValueDesc.ValueType == EPropertyBagPropertyType::SoftClass))
442     Возвращает AddPair(InKeyDesc, FSoftObjectPtr(InKey), InValueDesc, FSoftObjectPtr(InValue))
445 Иначе
445   Если (TIsDerivedFrom<KeyType, FSoftObjectPath>::Value || TIsDerivedFrom<std::remove_pointer_t<KeyType>, UObject>::Value)
447     Если (InKeyDesc.ValueType == EPropertyBagPropertyType::SoftObject || InKeyDesc.ValueType == EPropertyBagPropertyType::SoftClass)
449       Возвращает AddPair(InKeyDesc, FSoftObjectPtr(InKey), InValueDesc, InValue)
452   Иначе
452     Если (TIsDerivedFrom<ValueType, FSoftObjectPath>::Value || TIsDerivedFrom<std::remove_pointer_t<ValueType>, UObject>::Value)
454       Если (InValueDesc.ValueType == EPropertyBagPropertyType::SoftObject || InValueDesc.ValueType == EPropertyBagPropertyType::SoftClass)
456         Возвращает AddPair(InKeyDesc, InKey, InValueDesc, FSoftObjectPtr(InValue))
460 Вызывает FScriptMapHelper::AddPair(&InKey, &InValue)
461 Возвращает EPropertyBagResult::Success
```

<a id="sym-1253282"></a>

## FStructSharedMemory::~FStructSharedMemory

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 40 · function

```
FStructSharedMemory::~FStructSharedMemory()
```

AST · строки 40–43

```
42 Вызывает ScriptStruct->DestroyStruct(GetMutableMemory())
```

<a id="sym-1253283"></a>

## FStructSharedMemory::FStructSharedMemory

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 45 · prototype

```
FStructSharedMemory::FStructSharedMemory(const FStructSharedMemory & Other)
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1253284"></a>

## FStructSharedMemory::FStructSharedMemory

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 46 · prototype

```
FStructSharedMemory::FStructSharedMemory(const FStructSharedMemory && Other)
```

Явное объявление · строки 46–46

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1253285"></a>

## FStructSharedMemory::operator =

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 47 · prototype

```
FStructSharedMemory & FStructSharedMemory::operator =(const FStructSharedMemory & Other)
```

Явное объявление · строки 47–47

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1253286"></a>

## FStructSharedMemory::operator =

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 48 · prototype

```
FStructSharedMemory & FStructSharedMemory::operator =(const FStructSharedMemory && Other)
```

Явное объявление · строки 48–48

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1253287"></a>

## FStructSharedMemory::FStructSharedMemoryDeleter::operator ()

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 52 · function

```
void FStructSharedMemory::FStructSharedMemoryDeleter::operator ()(FStructSharedMemory * StructSharedMemory) const
```

AST · строки 52–60

```
54 Вызывает checkf(StructSharedMemory != nullptr , TEXT("FStructSharedMemoryDeleter is expected to be used only with a valid FStructSharedMemory. " "See FStructSharedMemory::Create/CreateArgs"))
58 Вызывает StructSharedMemory->~FStructSharedMemory()
59 Вызывает FMemory::Free(StructSharedMemory)
```

<a id="sym-1253288"></a>

## FStructSharedMemory::Create

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 63 · function

```
TSharedPtr<FStructSharedMemory> FStructSharedMemory::Create(const UScriptStruct * InScriptStruct,const uint8 * InStructMemory=nullptr)
```

AST · строки 63–71

```
65 Вызывает checkf(InScriptStruct, TEXT("FStructSharedMemory::Create - script struct cannot be null"))
67 Объявляет — FStructSharedMemory* const StructMemory = CreateImpl(InScriptStruct, InStructMemory);
68 Вызывает checkf(StructMemory != nullptr, TEXT("CreateImpl is expected to always return a valid pointer to FStructSharedMemory."))
70 Возвращает MakeShareable(StructMemory, FStructSharedMemoryDeleter())
```

<a id="sym-1253289"></a>

## FStructSharedMemory::CreateArgs

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 74 · function

```
TSharedPtr<FStructSharedMemory> FStructSharedMemory::CreateArgs(TArgs &&...InArgs)
```

AST · строки 74–83

```
76 Вызывает UE::StructUtils::CheckStructType<T>()
78 Объявляет — FStructSharedMemory* const StructMemory = CreateImpl(TBaseStructure<T>::Get());
79 Вызывает checkf(StructMemory != nullptr, TEXT("CreateImpl is expected to always return a valid pointer to FStructSharedMemory."))
81 Операция — new (StructMemory->GetMutableMemory()) T(Forward<TArgs>(InArgs)...)
82 Возвращает MakeShareable(StructMemory, FStructSharedMemoryDeleter())
```

<a id="sym-1253290"></a>

## FStructSharedMemory::GetMemory

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 86 · function

```
const uint8 * FStructSharedMemory::GetMemory() const
```

AST · строки 86–89

```
88 Возвращает Align((uint8*)StructMemory, ScriptStruct->GetMinAlignment())
```

<a id="sym-1253291"></a>

## FStructSharedMemory::GetMutableMemory

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 92 · function

```
uint8 * FStructSharedMemory::GetMutableMemory()
```

AST · строки 92–95

```
94 Возвращает Align((uint8*)StructMemory, ScriptStruct->GetMinAlignment())
```

<a id="sym-1253292"></a>

## FStructSharedMemory::GetScriptStruct

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 98 · function

```
const UScriptStruct & FStructSharedMemory::GetScriptStruct() const
```

Границы Ctags · строки 98–101

```
100 Возвращает *ObjectPtrDecay(ScriptStruct)
```

<a id="sym-1253293"></a>

## FStructSharedMemory::GetScriptStructPtr

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 103 · function

```
TObjectPtr<const UScriptStruct> & FStructSharedMemory::GetScriptStructPtr()
```

Границы Ctags · строки 103–106

```
105 Возвращает ScriptStruct
```

<a id="sym-1253294"></a>

## FStructSharedMemory::FStructSharedMemory

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 109 · function

```
FStructSharedMemory::FStructSharedMemory(const UScriptStruct * InScriptStruct,const uint8 * InStructMemory=nullptr)
```

AST · строки 109–118

```
110 Инициализирует — : ScriptStruct(InScriptStruct)
112 Вызывает ScriptStruct->InitializeStruct(GetMutableMemory())
114 Если (InStructMemory)
116   Вызывает ScriptStruct->CopyScriptStruct(GetMutableMemory(), InStructMemory)
```

<a id="sym-1253295"></a>

## FStructSharedMemory::CreateImpl

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 120 · function

```
FStructSharedMemory * FStructSharedMemory::CreateImpl(const UScriptStruct * InScriptStruct,const uint8 * InStructMemory=nullptr)
```

AST с фрагментами · строки 120–129

```
124 Объявляет — const int32 RequiredSize = static_cast<int32>(Align(sizeof(FStructSharedMemory), InScriptStruct->GetMinAlignment())) + InScriptStruct->GetStructureSize();
126 Вызывает CA_SUPPRESS( 6386 )
127 Объявляет — FStructSharedMemory* StructMemory = new(FMemory::Malloc(RequiredSize, InScriptStruct->GetMinAlignment())) FStructSharedMemory(InScriptStruct, InStructMemory);
128 Возвращает StructMemory
```

<a id="sym-1253296"></a>

## FSharedStruct::FSharedStruct

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 160 · prototype

```
FSharedStruct::FSharedStruct()
```

Явное объявление · строки 160–160

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1253297"></a>

## FSharedStruct::~FSharedStruct

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 162 · function

```
FSharedStruct::~FSharedStruct()
```

AST · строки 162–164

```
163 Пустое тело функции.
```

<a id="sym-1253298"></a>

## FSharedStruct::FSharedStruct

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 167 · prototype

```
FSharedStruct::FSharedStruct(const FSharedStruct & InOther)
```

Явное объявление · строки 167–167

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1253299"></a>

## FSharedStruct::FSharedStruct

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 168 · prototype

```
FSharedStruct::FSharedStruct(FSharedStruct && InOther)
```

Явное объявление · строки 168–168

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1253300"></a>

## FSharedStruct::operator =

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 171 · prototype

```
FSharedStruct & FSharedStruct::operator =(const FSharedStruct & InOther)
```

Явное объявление · строки 171–171

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1253301"></a>

## FSharedStruct::operator =

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 172 · prototype

```
FSharedStruct & FSharedStruct::operator =(FSharedStruct && InOther)
```

Явное объявление · строки 172–172

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1253302"></a>

## FSharedStruct::Identical

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 175 · prototype

```
UE_API bool FSharedStruct::Identical(const FSharedStruct * Other,uint32 PortFlags) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241989)

Комментарий исходника

```
For StructOpsTypeTraits
```

<a id="sym-1253303"></a>

## FSharedStruct::AddStructReferencedObjects

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 176 · prototype

```
UE_API void FSharedStruct::AddStructReferencedObjects(class FReferenceCollector & Collector) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241990)

<a id="sym-1253304"></a>

## FSharedStruct::GetScriptStruct

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 179 · function

```
const UScriptStruct * FSharedStruct::GetScriptStruct() const
```

AST · строки 179–182

```
181 Возвращает StructMemoryPtr ? &(StructMemoryPtr.Get()->GetScriptStruct()) : nullptr
```

<a id="sym-1253305"></a>

## FSharedStruct::GetScriptStructPtr

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 184 · function

```
TObjectPtr<const UScriptStruct> * FSharedStruct::GetScriptStructPtr() const
```

AST · строки 184–187

```
186 Возвращает StructMemoryPtr ? &StructMemoryPtr.Get()->GetScriptStructPtr() : nullptr
```

<a id="sym-1253306"></a>

## FSharedStruct::GetMemory

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 190 · function

```
uint8 * FSharedStruct::GetMemory() const
```

AST · строки 190–193

```
192 Возвращает StructMemoryPtr ? StructMemoryPtr.Get()->GetMutableMemory() : nullptr
```

<a id="sym-1253307"></a>

## FSharedStruct::Reset

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 196 · function

```
void FSharedStruct::Reset()
```

Передаёт управление StructMemoryPtr.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 196–199

```
198 Вызывает StructMemoryPtr.Reset()
```

<a id="sym-1253308"></a>

## FSharedStruct::InitializeAs

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 203 · function

```
void FSharedStruct::InitializeAs()
```

AST · строки 203–208

```
205 Вызывает UE::StructUtils::CheckStructType<T>()
207 Вызывает InitializeAs(TBaseStructure<T>::Get(), nullptr)
```

<a id="sym-1253309"></a>

## FSharedStruct::InitializeAs

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 212 · function

```
void FSharedStruct::InitializeAs(const T & Struct)
```

AST · строки 212–222

```
214 Если (UE::StructUtils::TIsSharedInstancedOrViewStruct_V<T>)
216   Вызывает InitializeAs(Struct.GetScriptStruct(), Struct.GetMemory())
218 Иначе
220   Вызывает InitializeAs(TBaseStructure<T>::Get(), reinterpret_cast<const uint8*>(&Struct))
```

<a id="sym-1253310"></a>

## FSharedStruct::InitializeAs

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 225 · function

```
void FSharedStruct::InitializeAs(const UScriptStruct * InScriptStruct,const uint8 * InStructMemory=nullptr)
```

AST · строки 225–235

```
227 Если (InScriptStruct)
229   Записывает в StructMemoryPtr значение FStructSharedMemory::Create(InScriptStruct, InStructMemory)
231 Иначе
233   Вызывает Reset()
```

<a id="sym-1253311"></a>

## FSharedStruct::InitializeAs

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 239 · function

```
void FSharedStruct::InitializeAs(TArgs &&...InArgs)
```

AST · строки 239–244

```
241 Вызывает UE::StructUtils::CheckStructType<T>()
243 Записывает в StructMemoryPtr значение FStructSharedMemory::CreateArgs<T>(Forward<TArgs>(InArgs)...)
```

<a id="sym-1253312"></a>

## FSharedStruct::Make

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 248 · function

```
FSharedStruct FSharedStruct::Make()
```

AST · строки 248–253

```
250 Объявляет — FSharedStruct SharedStruct;
251 Вызывает SharedStruct.InitializeAs<T>()
252 Возвращает SharedStruct
```

<a id="sym-1253313"></a>

## FSharedStruct::Make

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 257 · function

```
FSharedStruct FSharedStruct::Make(const T & Struct)
```

AST · строки 257–262

```
259 Объявляет — FSharedStruct SharedStruct;
260 Вызывает SharedStruct.InitializeAs(Struct)
261 Возвращает SharedStruct
```

<a id="sym-1253314"></a>

## FSharedStruct::Make

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 265 · function

```
FSharedStruct FSharedStruct::Make(const UScriptStruct * InScriptStruct,const uint8 * InStructMemory=nullptr)
```

AST · строки 265–270

```
267 Объявляет — FSharedStruct SharedStruct;
268 Вызывает SharedStruct.InitializeAs(InScriptStruct, InStructMemory)
269 Возвращает SharedStruct
```

<a id="sym-1253315"></a>

## FSharedStruct::Make

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 274 · function

```
FSharedStruct FSharedStruct::Make(TArgs &&...InArgs)
```

AST · строки 274–279

```
276 Объявляет — FSharedStruct SharedStruct;
277 Вызывает SharedStruct.InitializeAs<T>(Forward<TArgs>(InArgs)...)
278 Возвращает SharedStruct
```

<a id="sym-1253316"></a>

## FSharedStruct::Get

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 283 · function

```
T & FSharedStruct::Get() const
```

Границы Ctags · строки 283–286

```
285 Возвращает UE::StructUtils::GetStructRef<T>(GetScriptStruct(), GetMemory())
```

<a id="sym-1253317"></a>

## FSharedStruct::GetPtr

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 290 · function

```
T * FSharedStruct::GetPtr() const
```

AST · строки 290–293

```
292 Возвращает UE::StructUtils::GetStructPtr<T>(GetScriptStruct(), GetMemory())
```

<a id="sym-1253318"></a>

## FSharedStruct::IsValid

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 296 · function

```
bool FSharedStruct::IsValid() const
```

AST · строки 296–299

```
298 Возвращает GetMemory() != nullptr && GetScriptStruct() != nullptr
```

<a id="sym-1253319"></a>

## FSharedStruct::operator ==

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 303 · function

```
bool FSharedStruct::operator ==(const OtherType & Other) const
```

AST · строки 303–306

```
305 Возвращает ((GetScriptStruct() == Other.GetScriptStruct()) && (GetMemory() == Other.GetMemory()))
```

<a id="sym-1253320"></a>

## FSharedStruct::operator !=

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 309 · function

```
bool FSharedStruct::operator !=(const OtherType & Other) const
```

AST · строки 309–312

```
311 Возвращает !operator==(Other)
```

<a id="sym-1253321"></a>

## FSharedStruct::CompareStructValues

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 319 · function

```
bool FSharedStruct::CompareStructValues(const OtherType & Other,uint32 PortFlags=0) const
```

AST · строки 319–325

```
321 Вызывает UE::StructUtils::CheckWrapperType<OtherType>()
322 Объявляет — const UScriptStruct* ScriptStruct = GetScriptStruct();
323 Возвращает (ScriptStruct == Other.GetScriptStruct()) && (!ScriptStruct || ScriptStruct->CompareScriptStruct(GetMemory(), Other.GetMemory(), PortFlags))
```

<a id="sym-1253322"></a>

## TSharedStruct::TSharedStruct

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 344 · prototype

```
TSharedStruct::TSharedStruct()
```

Явное объявление · строки 344–344

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1253323"></a>

## TSharedStruct::TSharedStruct

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 349 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>) TSharedStruct::TSharedStruct(const TSharedStruct<T> & InOther)
```

AST · строки 349–352

```
350 Инициализирует — : SharedStruct(InOther.SharedStruct)
351 Пустое тело функции.
```

<a id="sym-1253324"></a>

## TSharedStruct::TSharedStruct

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 356 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>) TSharedStruct::TSharedStruct(TSharedStruct<T> && InOther)
```

AST · строки 356–359

```
357 Инициализирует — : SharedStruct(MoveTemp(InOther.SharedStruct))
358 Пустое тело функции.
```

<a id="sym-1253325"></a>

## TSharedStruct::operator =

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 364 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>)TSharedStruct & TSharedStruct::operator =(const TSharedStruct<T> & InOther)
```

Границы Ctags · строки 364–371

```
366 Если (this != &InOther)
368   Записывает в SharedStruct значение InOther.SharedStruct
370 Возвращает *this
```

<a id="sym-1253326"></a>

## TSharedStruct::operator =

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 375 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>)TSharedStruct & TSharedStruct::operator =(TSharedStruct<T> && InOther)
```

Границы Ctags · строки 375–382

```
377 Если (this != &InOther)
379   Записывает в SharedStruct значение MoveTemp(InOther.SharedStruct)
381 Возвращает *this
```

<a id="sym-1253327"></a>

## TSharedStruct::GetScriptStruct

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 385 · function

```
const UScriptStruct * TSharedStruct::GetScriptStruct() const
```

Возвращает результат SharedStruct.GetScriptStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 385–388

```
387 Возвращает SharedStruct.GetScriptStruct()
```

<a id="sym-1253328"></a>

## TSharedStruct::GetScriptStructPtr

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 390 · function

```
TObjectPtr<const UScriptStruct> * TSharedStruct::GetScriptStructPtr() const
```

Возвращает результат SharedStruct.GetScriptStructPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–393

```
392 Возвращает SharedStruct.GetScriptStructPtr()
```

<a id="sym-1253329"></a>

## TSharedStruct::GetMemory

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 396 · function

```
uint8 * TSharedStruct::GetMemory() const
```

Возвращает результат SharedStruct.GetMemory без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 396–399

```
398 Возвращает SharedStruct.GetMemory()
```

<a id="sym-1253330"></a>

## TSharedStruct::Reset

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 402 · function

```
void TSharedStruct::Reset()
```

Передаёт управление SharedStruct.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 402–405

```
404 Вызывает SharedStruct.Reset()
```

<a id="sym-1253331"></a>

## TSharedStruct::Initialize

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 410 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>)void TSharedStruct::Initialize()
```

AST · строки 410–413

```
412 Вызывает SharedStruct.InitializeAs<T>()
```

<a id="sym-1253332"></a>

## TSharedStruct::Initialize

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 424 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>> &&!(std::is_same_v<TStructView<T>,T>||std::is_same_v<TConstStructView<T>,T>||std::is_same_v<TSharedStruct<T>,T>||std::is_same_v<TConstSharedStruct<T>,T>||std::is_same_v<TInstancedStruct<T>,T>))void TSharedStruct::Initialize(const T & Struct)
```

AST · строки 424–427

```
426 Вызывает SharedStruct.InitializeAs(TBaseStructure<T>::Get(), reinterpret_cast<const uint8*>(&Struct))
```

<a id="sym-1253333"></a>

## TSharedStruct::Initialize

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 432 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>)void TSharedStruct::Initialize(TArgs &&...InArgs)
```

AST · строки 432–435

```
434 Вызывает SharedStruct.InitializeAs(Forward<TArgs>(InArgs)...)
```

<a id="sym-1253334"></a>

## TSharedStruct::Make

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 440 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>)TSharedStruct TSharedStruct::Make()
```

AST · строки 440–445

```
442 Объявляет — TSharedStruct Result;
443 Записывает в Result.SharedStruct значение FSharedStruct::Make<T>()
444 Возвращает Result
```

<a id="sym-1253335"></a>

## TSharedStruct::Make

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 450 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>)TSharedStruct TSharedStruct::Make(const T & Struct)
```

AST · строки 450–455

```
452 Объявляет — TSharedStruct Result;
453 Записывает в Result.SharedStruct значение FSharedStruct::Make<T>(Struct)
454 Возвращает Result
```

<a id="sym-1253336"></a>

## TSharedStruct::Make

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 459 · function

```
TSharedStruct TSharedStruct::Make(TArgs &&...InArgs)
```

AST · строки 459–464

```
461 Объявляет — TSharedStruct Result;
462 Записывает в Result.SharedStruct значение FSharedStruct::Make<BaseStructT>(Forward<TArgs>(InArgs)...)
463 Возвращает Result
```

<a id="sym-1253337"></a>

## TSharedStruct::Get

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 469 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>)T & TSharedStruct::Get() const
```

Границы Ctags · строки 469–472

```
471 Возвращает SharedStruct.Get<T>()
```

<a id="sym-1253338"></a>

## TSharedStruct::GetPtr

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 477 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>)T * TSharedStruct::GetPtr() const
```

AST · строки 477–480

```
479 Возвращает SharedStruct.GetPtr<T>()
```

<a id="sym-1253339"></a>

## TSharedStruct::IsValid

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 483 · function

```
bool TSharedStruct::IsValid() const
```

Возвращает результат SharedStruct.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 483–486

```
485 Возвращает SharedStruct.IsValid()
```

<a id="sym-1253340"></a>

## TSharedStruct::operator ==

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 491 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>)bool TSharedStruct::operator ==(const TSharedStruct<T> & Other) const
```

AST с фрагментами · строки 491–494

```
493 Возвращает SharedStruct.operator==(Other.SharedStruct)
```

<a id="sym-1253341"></a>

## TSharedStruct::operator !=

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 498 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>)bool TSharedStruct::operator !=(const TSharedStruct<T> & Other) const
```

AST с фрагментами · строки 498–501

```
500 Возвращает SharedStruct.operator!=(Other.SharedStruct)
```

<a id="sym-1253342"></a>

## TSharedStruct::operator ==

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 505 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>)bool TSharedStruct::operator ==(const TConstSharedStruct<T> & Other) const
```

AST с фрагментами · строки 505–508

```
507 Возвращает SharedStruct.operator==(Other.ConstSharedStruct)
```

<a id="sym-1253343"></a>

## TSharedStruct::operator !=

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 512 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>)bool TSharedStruct::operator !=(const TConstSharedStruct<T> & Other) const
```

AST с фрагментами · строки 512–515

```
514 Возвращает SharedStruct.operator!=(Other.ConstSharedStruct)
```

<a id="sym-1253344"></a>

## FConstSharedStruct::FConstSharedStruct

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 556 · prototype

```
FConstSharedStruct::FConstSharedStruct()
```

Явное объявление · строки 556–556

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1253345"></a>

## FConstSharedStruct::FConstSharedStruct

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 558 · prototype

```
FConstSharedStruct::FConstSharedStruct(const FConstSharedStruct & Other)
```

Явное объявление · строки 558–558

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1253346"></a>

## FConstSharedStruct::FConstSharedStruct

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 559 · function

```
FConstSharedStruct::FConstSharedStruct(const FSharedStruct & SharedStruct)
```

AST · строки 559–561

```
560 Инициализирует — : StructMemoryPtr(SharedStruct.StructMemoryPtr)
561 Пустое тело функции.
```

<a id="sym-1253347"></a>

## FConstSharedStruct::FConstSharedStruct

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 563 · prototype

```
FConstSharedStruct::FConstSharedStruct(FConstSharedStruct && Other)
```

Явное объявление · строки 563–563

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1253348"></a>

## FConstSharedStruct::FConstSharedStruct

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 564 · function

```
FConstSharedStruct::FConstSharedStruct(FSharedStruct && SharedStruct)
```

AST · строки 564–566

```
565 Инициализирует — : StructMemoryPtr(MoveTemp(SharedStruct.StructMemoryPtr))
566 Пустое тело функции.
```

<a id="sym-1253349"></a>

## FConstSharedStruct::operator =

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 568 · prototype

```
FConstSharedStruct & FConstSharedStruct::operator =(const FConstSharedStruct & Other)
```

Явное объявление · строки 568–568

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1253350"></a>

## FConstSharedStruct::operator =

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 569 · function

```
FConstSharedStruct & FConstSharedStruct::operator =(const FSharedStruct & SharedStruct)
```

Границы Ctags · строки 569–573

```
571 Записывает в StructMemoryPtr значение SharedStruct.StructMemoryPtr
572 Возвращает *this
```

<a id="sym-1253351"></a>

## FConstSharedStruct::operator =

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 575 · prototype

```
FConstSharedStruct & FConstSharedStruct::operator =(FConstSharedStruct && Other)
```

Явное объявление · строки 575–575

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1253352"></a>

## FConstSharedStruct::operator =

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 576 · function

```
FConstSharedStruct & FConstSharedStruct::operator =(FSharedStruct && InSharedStruct)
```

Границы Ctags · строки 576–580

```
578 Записывает в StructMemoryPtr значение MoveTemp(InSharedStruct.StructMemoryPtr)
579 Возвращает *this
```

<a id="sym-1253353"></a>

## FConstSharedStruct::Identical

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 583 · prototype

```
UE_API bool FConstSharedStruct::Identical(const FConstSharedStruct * Other,uint32 PortFlags) const
```

[Разбор связанной реализации](symbols-1242.md#sym-1241987)

Комментарий исходника

```
For StructOpsTypeTraits
```

<a id="sym-1253354"></a>

## FConstSharedStruct::AddStructReferencedObjects

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 584 · prototype

```
UE_API void FConstSharedStruct::AddStructReferencedObjects(class FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241988)

<a id="sym-1253355"></a>

## FConstSharedStruct::GetScriptStruct

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 587 · function

```
const UScriptStruct * FConstSharedStruct::GetScriptStruct() const
```

AST · строки 587–590

```
589 Возвращает StructMemoryPtr ? &(StructMemoryPtr.Get()->GetScriptStruct()) : nullptr
```

<a id="sym-1253356"></a>

## FConstSharedStruct::GetScriptStructPtr

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 592 · function

```
TObjectPtr<const UScriptStruct> * FConstSharedStruct::GetScriptStructPtr()
```

AST · строки 592–596

```
594 Возвращает StructMemoryPtr ? &const_cast<FStructSharedMemory*>(StructMemoryPtr.Get())->GetScriptStructPtr() : nullptr
```

<a id="sym-1253357"></a>

## FConstSharedStruct::GetMemory

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 599 · function

```
const uint8 * FConstSharedStruct::GetMemory() const
```

AST · строки 599–602

```
601 Возвращает StructMemoryPtr ? StructMemoryPtr.Get()->GetMemory() : nullptr
```

<a id="sym-1253358"></a>

## FConstSharedStruct::Reset

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 605 · function

```
void FConstSharedStruct::Reset()
```

Передаёт управление StructMemoryPtr.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 605–608

```
607 Вызывает StructMemoryPtr.Reset()
```

<a id="sym-1253359"></a>

## FConstSharedStruct::InitializeAs

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 612 · function

```
void FConstSharedStruct::InitializeAs()
```

AST · строки 612–617

```
614 Вызывает UE::StructUtils::CheckStructType<T>()
616 Вызывает InitializeAs(TBaseStructure<T>::Get(), nullptr)
```

<a id="sym-1253360"></a>

## FConstSharedStruct::InitializeAs

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 621 · function

```
void FConstSharedStruct::InitializeAs(const T & Struct)
```

AST · строки 621–631

```
623 Если (UE::StructUtils::TIsSharedInstancedOrViewStruct_V<T>)
625   Вызывает InitializeAs(Struct.GetScriptStruct(), Struct.GetMemory())
627 Иначе
629   Вызывает InitializeAs(TBaseStructure<T>::Get(), reinterpret_cast<const uint8*>(&Struct))
```

<a id="sym-1253361"></a>

## FConstSharedStruct::InitializeAs

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 634 · function

```
void FConstSharedStruct::InitializeAs(const UScriptStruct * InScriptStruct,const uint8 * InStructMemory=nullptr)
```

AST · строки 634–644

```
636 Если (InScriptStruct)
638   Записывает в StructMemoryPtr значение FStructSharedMemory::Create(InScriptStruct, InStructMemory)
640 Иначе
642   Вызывает Reset()
```

<a id="sym-1253362"></a>

## FConstSharedStruct::InitializeAs

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 648 · function

```
void FConstSharedStruct::InitializeAs(TArgs &&...InArgs)
```

AST · строки 648–653

```
650 Вызывает UE::StructUtils::CheckStructType<T>()
652 Записывает в StructMemoryPtr значение FStructSharedMemory::CreateArgs<T>(Forward<TArgs>(InArgs)...)
```

<a id="sym-1253363"></a>

## FConstSharedStruct::Make

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 657 · function

```
FConstSharedStruct FConstSharedStruct::Make()
```

AST · строки 657–662

```
659 Объявляет — FConstSharedStruct SharedStruct;
660 Вызывает SharedStruct.InitializeAs<T>()
661 Возвращает SharedStruct
```

<a id="sym-1253364"></a>

## FConstSharedStruct::Make

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 666 · function

```
FConstSharedStruct FConstSharedStruct::Make(const T & Struct)
```

AST · строки 666–671

```
668 Объявляет — FConstSharedStruct SharedStruct;
669 Вызывает SharedStruct.InitializeAs<T>(Struct)
670 Возвращает SharedStruct
```

<a id="sym-1253365"></a>

## FConstSharedStruct::Make

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 674 · function

```
FConstSharedStruct FConstSharedStruct::Make(const UScriptStruct * InScriptStruct,const uint8 * InStructMemory=nullptr)
```

AST · строки 674–679

```
676 Объявляет — FConstSharedStruct SharedStruct;
677 Вызывает SharedStruct.InitializeAs(InScriptStruct, InStructMemory)
678 Возвращает SharedStruct
```

<a id="sym-1253366"></a>

## FConstSharedStruct::Make

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 683 · function

```
FConstSharedStruct FConstSharedStruct::Make(TArgs &&...InArgs)
```

AST · строки 683–688

```
685 Объявляет — FConstSharedStruct SharedStruct;
686 Вызывает SharedStruct.InitializeAs<T>(Forward<TArgs>(InArgs)...)
687 Возвращает SharedStruct
```

<a id="sym-1253367"></a>

## FConstSharedStruct::Get

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 692 · function

```
const T & FConstSharedStruct::Get() const
```

Границы Ctags · строки 692–695

```
694 Возвращает UE::StructUtils::GetStructRef<T>(GetScriptStruct(), GetMemory())
```

<a id="sym-1253368"></a>

## FConstSharedStruct::GetPtr

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 699 · function

```
const T * FConstSharedStruct::GetPtr() const
```

AST · строки 699–702

```
701 Возвращает UE::StructUtils::GetStructPtr<T>(GetScriptStruct(), GetMemory())
```

<a id="sym-1253369"></a>

## FConstSharedStruct::IsValid

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 705 · function

```
bool FConstSharedStruct::IsValid() const
```

AST · строки 705–708

```
707 Возвращает GetMemory() != nullptr && GetScriptStruct() != nullptr
```

<a id="sym-1253370"></a>

## FConstSharedStruct::operator ==

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 712 · function

```
bool FConstSharedStruct::operator ==(const OtherType & Other) const
```

AST · строки 712–715

```
714 Возвращает ((GetScriptStruct() == Other.GetScriptStruct()) && (GetMemory() == Other.GetMemory()))
```

<a id="sym-1253371"></a>

## FConstSharedStruct::operator !=

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 718 · function

```
bool FConstSharedStruct::operator !=(const OtherType & Other) const
```

AST · строки 718–721

```
720 Возвращает !operator==(Other)
```

<a id="sym-1253372"></a>

## FConstSharedStruct::CompareStructValues

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 728 · function

```
bool FConstSharedStruct::CompareStructValues(const OtherType & Other,uint32 PortFlags=0) const
```

AST · строки 728–734

```
730 Вызывает UE::StructUtils::CheckWrapperType<OtherType>()
731 Объявляет — const UScriptStruct* ScriptStruct = GetScriptStruct();
732 Возвращает (ScriptStruct == Other.GetScriptStruct()) && (!ScriptStruct || ScriptStruct->CompareScriptStruct(GetMemory(), Other.GetMemory(), PortFlags))
```

<a id="sym-1253373"></a>

## TConstSharedStruct::TConstSharedStruct

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 754 · prototype

```
TConstSharedStruct::TConstSharedStruct()
```

Явное объявление · строки 754–754

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1253374"></a>

## TConstSharedStruct::TConstSharedStruct

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 758 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>) TConstSharedStruct::TConstSharedStruct(const TConstSharedStruct<T> & Other)
```

AST · строки 758–761

```
759 Инициализирует — : ConstSharedStruct(Other.ConstSharedStruct)
760 Пустое тело функции.
```

<a id="sym-1253375"></a>

## TConstSharedStruct::TConstSharedStruct

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 765 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>) TConstSharedStruct::TConstSharedStruct(const TSharedStruct<T> & SharedStruct)
```

AST · строки 765–768

```
766 Инициализирует — : ConstSharedStruct(SharedStruct.SharedStruct)
767 Пустое тело функции.
```

<a id="sym-1253376"></a>

## TConstSharedStruct::TConstSharedStruct

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 772 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>) TConstSharedStruct::TConstSharedStruct(TConstSharedStruct<T> && Other)
```

AST · строки 772–775

```
773 Инициализирует — : ConstSharedStruct(MoveTemp(Other.ConstSharedStruct))
774 Пустое тело функции.
```

<a id="sym-1253377"></a>

## TConstSharedStruct::TConstSharedStruct

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 779 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>) TConstSharedStruct::TConstSharedStruct(TSharedStruct<T> && SharedStruct)
```

AST · строки 779–782

```
780 Инициализирует — : ConstSharedStruct(MoveTemp(SharedStruct.SharedStruct))
781 Пустое тело функции.
```

<a id="sym-1253378"></a>

## TConstSharedStruct::operator =

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 786 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>)TConstSharedStruct & TConstSharedStruct::operator =(const TConstSharedStruct<T> & Other)
```

Границы Ctags · строки 786–793

```
788 Если (this != &Other)
790   Записывает в ConstSharedStruct значение Other.ConstSharedStruct
792 Возвращает *this
```

<a id="sym-1253379"></a>

## TConstSharedStruct::operator =

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 797 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>)TConstSharedStruct & TConstSharedStruct::operator =(const TSharedStruct<T> & SharedStruct)
```

Границы Ctags · строки 797–801

```
799 Записывает в ConstSharedStruct значение SharedStruct.SharedStruct
800 Возвращает *this
```

<a id="sym-1253380"></a>

## TConstSharedStruct::GetMemory

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 804 · function

```
const uint8 * TConstSharedStruct::GetMemory() const
```

Возвращает результат ConstSharedStruct.GetMemory без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 804–807

```
806 Возвращает ConstSharedStruct.GetMemory()
```

<a id="sym-1253381"></a>

## TConstSharedStruct::Reset

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 810 · function

```
void TConstSharedStruct::Reset()
```

Передаёт управление ConstSharedStruct.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 810–813

```
812 Вызывает ConstSharedStruct.Reset()
```

<a id="sym-1253382"></a>

## TConstSharedStruct::Initialize

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 816 · function

```
void TConstSharedStruct::Initialize()
```

AST · строки 816–819

```
818 Вызывает ConstSharedStruct.InitializeAs<BaseStructT>()
```

<a id="sym-1253383"></a>

## TConstSharedStruct::Initialize

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 830 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>> &&!(std::is_same_v<TStructView<T>,T>||std::is_same_v<TConstStructView<T>,T>||std::is_same_v<TSharedStruct<T>,T>||std::is_same_v<TConstSharedStruct<T>,T>||std::is_same_v<TInstancedStruct<T>,T>))void TConstSharedStruct::Initialize(const T & Struct)
```

AST · строки 830–833

```
832 Вызывает ConstSharedStruct.InitializeAs<T>(Struct)
```

<a id="sym-1253384"></a>

## TConstSharedStruct::Initialize

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 838 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>)void TConstSharedStruct::Initialize(TArgs &&...InArgs)
```

AST · строки 838–841

```
840 Вызывает ConstSharedStruct.InitializeAs<T>(Forward<TArgs>(InArgs)...)
```

<a id="sym-1253385"></a>

## TConstSharedStruct::Make

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 846 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>)TConstSharedStruct TConstSharedStruct::Make()
```

AST · строки 846–851

```
848 Объявляет — TConstSharedStruct SharedStruct;
849 Вызывает SharedStruct.Initialize<BaseStructT>()
850 Возвращает SharedStruct
```

<a id="sym-1253386"></a>

## TConstSharedStruct::Make

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 856 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>)TConstSharedStruct TConstSharedStruct::Make(const T & Struct)
```

AST · строки 856–861

```
858 Объявляет — TConstSharedStruct SharedStruct;
859 Вызывает SharedStruct.Initialize<BaseStructT>(Struct)
860 Возвращает SharedStruct
```

<a id="sym-1253387"></a>

## TConstSharedStruct::Make

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 866 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>)TConstSharedStruct TConstSharedStruct::Make(TArgs &&...InArgs)
```

AST · строки 866–871

```
868 Объявляет — TConstSharedStruct SharedStruct;
869 Вызывает SharedStruct.template Initialize<T>(Forward<TArgs>(InArgs)...)
870 Возвращает SharedStruct
```

<a id="sym-1253388"></a>

## TConstSharedStruct::Get

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 876 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>)const T & TConstSharedStruct::Get() const
```

Границы Ctags · строки 876–879

```
878 Возвращает ConstSharedStruct.Get<T>()
```

<a id="sym-1253389"></a>

## TConstSharedStruct::GetPtr

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 884 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>)const T * TConstSharedStruct::GetPtr() const
```

AST · строки 884–887

```
886 Возвращает ConstSharedStruct.GetPtr<T>()
```

<a id="sym-1253390"></a>

## TConstSharedStruct::IsValid

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 890 · function

```
bool TConstSharedStruct::IsValid() const
```

Возвращает результат ConstSharedStruct.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 890–893

```
892 Возвращает ConstSharedStruct.IsValid()
```

<a id="sym-1253391"></a>

## TConstSharedStruct::operator ==

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 898 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>)bool TConstSharedStruct::operator ==(const TSharedStruct<T> & Other) const
```

AST с фрагментами · строки 898–901

```
900 Возвращает ConstSharedStruct.operator==(Other.SharedStruct)
```

<a id="sym-1253392"></a>

## TConstSharedStruct::operator !=

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 905 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>)bool TConstSharedStruct::operator !=(const TSharedStruct<T> & Other) const
```

AST с фрагментами · строки 905–908

```
907 Возвращает ConstSharedStruct.operator!=(Other.SharedStruct)
```

<a id="sym-1253393"></a>

## TConstSharedStruct::operator ==

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 912 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>)bool TConstSharedStruct::operator ==(const TConstSharedStruct<T> & Other) const
```

AST с фрагментами · строки 912–915

```
914 Возвращает ConstSharedStruct.operator==(Other.ConstSharedStruct)
```

<a id="sym-1253394"></a>

## TConstSharedStruct::operator !=

Source/Runtime/CoreUObject/Public/StructUtils/SharedStruct.h, строка 919 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>)bool TConstSharedStruct::operator !=(const TConstSharedStruct<T> & Other) const
```

AST с фрагментами · строки 919–922

```
921 Возвращает ConstSharedStruct.operator!=(Other.ConstSharedStruct)
```

<a id="sym-1253395"></a>

## FStructArrayView::FStructArrayView

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 20 · prototype

```
FStructArrayView::FStructArrayView()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1253396"></a>

## FStructArrayView::FStructArrayView

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 23 · function

```
FStructArrayView::FStructArrayView(TArray<T> & InArray)
```

AST · строки 23–28

```
24 Инициализирует — : DataPtr(InArray.GetData()) , ScriptStruct(StaticStruct<std::remove_reference_t<T>>()) , ElementSize(sizeof(T)) , ArrayNum(InArray.Num())
28 Пустое тело функции.
```

<a id="sym-1253397"></a>

## FStructArrayView::FStructArrayView

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 31 · function

```
FStructArrayView::FStructArrayView(TArrayView<T> InArrayView)
```

AST · строки 31–36

```
32 Инициализирует — : DataPtr(InArrayView.GetData()) , ScriptStruct(StaticStruct<std::remove_reference_t<T>>()) , ElementSize(sizeof(T)) , ArrayNum(InArrayView.Num())
36 Пустое тело функции.
```

<a id="sym-1253398"></a>

## FStructArrayView::FStructArrayView

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 38 · function

```
FStructArrayView::FStructArrayView(const UScriptStruct * InScriptStruct,void * InData,const uint32 InElementSize,const int32 InCount)
```

AST · строки 38–46

```
39 Инициализирует — : DataPtr(InData) , ScriptStruct(InScriptStruct) , ElementSize(InElementSize) , ArrayNum(InCount)
44 Вызывает check((InData == nullptr) || ((InScriptStruct != nullptr) && (InElementSize > 0) && (InCount >= 0)))
45 Вызывает check((InData != nullptr) || ((InScriptStruct == nullptr) && (InElementSize == 0) && (InCount == 0)))
```

<a id="sym-1253399"></a>

## FStructArrayView::FStructArrayView

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 48 · function

```
FStructArrayView::FStructArrayView(const UScriptStruct & InScriptStruct,void * InData,const int32 InCount)
```

AST · строки 48–56

```
49 Инициализирует — : DataPtr(InData) , ScriptStruct(&InScriptStruct) , ElementSize(InScriptStruct.GetStructureSize()) , ArrayNum(InCount)
54 Вызывает check(InCount >= 0)
55 Вызывает check(InData != nullptr || InCount == 0)
```

<a id="sym-1253400"></a>

## FStructArrayView::CheckInvariants

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 61 · function

```
void FStructArrayView::CheckInvariants() const
```

Передаёт управление checkSlow с аргументами ArrayNum >= 0. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает checkSlow(ArrayNum >= 0)
```

<a id="sym-1253401"></a>

## FStructArrayView::RangeCheck

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 71 · function

```
void FStructArrayView::RangeCheck(int32 Index) const
```

AST · строки 71–74

```
73 Вызывает checkf((Index >= 0) & (Index < ArrayNum), TEXT("Array index out of bounds: %d from an array of size %d"), Index, ArrayNum)
```

<a id="sym-1253402"></a>

## FStructArrayView::SliceRangeCheck

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 83 · function

```
void FStructArrayView::SliceRangeCheck(const int32 Index,const int32 InNum) const
```

AST · строки 83–88

```
85 Вызывает checkf(Index >= 0, TEXT("Invalid index (%d)"), Index)
86 Вызывает checkf(InNum >= 0, TEXT("Invalid count (%d)"), InNum)
87 Вызывает checkf(Index + InNum <= ArrayNum, TEXT("Range (index: %d, count: %d) lies outside the view of %d elements"), Index, InNum, ArrayNum)
```

<a id="sym-1253403"></a>

## FStructArrayView::IsValidIndex

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 97 · function

```
bool FStructArrayView::IsValidIndex(const int32 Index) const
```

AST · строки 97–100

```
99 Возвращает (Index >= 0) && (Index < ArrayNum)
```

<a id="sym-1253404"></a>

## FStructArrayView::IsEmpty

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 108 · function

```
bool FStructArrayView::IsEmpty() const
```

Результат определяет оператор == для левого операнда ArrayNum и правого операнда 0.

AST · строки 108–111

```
110 Возвращает ArrayNum == 0
```

<a id="sym-1253405"></a>

## FStructArrayView::GetData

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 118 · function

```
void * FStructArrayView::GetData() const
```

AST · строки 118–121

```
120 Возвращает DataPtr
```

<a id="sym-1253406"></a>

## FStructArrayView::GetDataAt

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 129 · function

```
void * FStructArrayView::GetDataAt(const int32 Index) const
```

AST · строки 129–133

```
131 Вызывает RangeCheck(Index)
132 Возвращает (uint8*)DataPtr + ((SIZE_T)Index * ElementSize)
```

<a id="sym-1253407"></a>

## FStructArrayView::GetTypeSize

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 140 · function

```
UE_FORCEINLINE_HINT uint32 FStructArrayView::GetTypeSize() const
```

AST · строки 140–143

```
142 Возвращает ElementSize
```

<a id="sym-1253408"></a>

## FStructArrayView::Num

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 150 · function

```
int32 FStructArrayView::Num() const
```

AST · строки 150–150

```
150 Возвращает ArrayNum
```

<a id="sym-1253409"></a>

## FStructArrayView::GetScriptStruct

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 153 · function

```
const UScriptStruct * FStructArrayView::GetScriptStruct() const
```

AST · строки 153–153

```
153 Возвращает ScriptStruct
```

<a id="sym-1253410"></a>

## FStructArrayView::GetPtrAt

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 164 · function

```
T * FStructArrayView::GetPtrAt(const int32 Index) const
```

AST · строки 164–167

```
166 Возвращает UE::StructUtils::GetStructPtr<T>(ScriptStruct, GetDataAt(Index))
```

<a id="sym-1253411"></a>

## FStructArrayView::GetAt

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 177 · function

```
T & FStructArrayView::GetAt(const int32 Index) const
```

Границы Ctags · строки 177–180

```
179 Возвращает UE::StructUtils::GetStructRef<T>(ScriptStruct, GetDataAt(Index))
```

<a id="sym-1253412"></a>

## FStructArrayView::operator []

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 187 · function

```
FStructView FStructArrayView::operator [](const int32 Index) const
```

AST · строки 187–190

```
189 Возвращает FStructView(ScriptStruct, (uint8*)GetDataAt(Index))
```

<a id="sym-1253413"></a>

## FStructArrayView::Last

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 201 · function

```
T & FStructArrayView::Last(const int32 IndexFromTheEnd=0) const
```

Границы Ctags · строки 201–204

```
203 Возвращает GetAt<T>(ArrayNum - IndexFromTheEnd - 1)
```

<a id="sym-1253414"></a>

## FStructArrayView::Slice

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 216 · function

```
FStructArrayView FStructArrayView::Slice(const int32 Index,const int32 InNum) const
```

AST · строки 216–220

```
218 Вызывает SliceRangeCheck(Index, InNum)
219 Возвращает FStructArrayView(ScriptStruct, GetDataAt(Index), ElementSize, InNum)
```

<a id="sym-1253415"></a>

## FStructArrayView::Left

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 223 · function

```
FStructArrayView FStructArrayView::Left(const int32 Count) const
```

AST · строки 223–226

```
225 Возвращает FStructArrayView(ScriptStruct, DataPtr, ElementSize, FMath::Clamp(Count, 0, ArrayNum))
```

<a id="sym-1253416"></a>

## FStructArrayView::LeftChop

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 229 · function

```
FStructArrayView FStructArrayView::LeftChop(const int32 Count) const
```

AST · строки 229–232

```
231 Возвращает FStructArrayView(ScriptStruct, DataPtr, ElementSize, FMath::Clamp(ArrayNum - Count, 0, ArrayNum))
```

<a id="sym-1253417"></a>

## FStructArrayView::Right

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 235 · function

```
FStructArrayView FStructArrayView::Right(const int32 Count) const
```

AST · строки 235–239

```
237 Объявляет — const int32 OutLen = FMath::Clamp(Count, 0, ArrayNum);
238 Возвращает FStructArrayView(ScriptStruct, GetDataAt(ArrayNum - OutLen), ElementSize, OutLen)
```

<a id="sym-1253418"></a>

## FStructArrayView::RightChop

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 242 · function

```
FStructArrayView FStructArrayView::RightChop(const int32 Count) const
```

AST · строки 242–246

```
244 Объявляет — const int32 OutLen = FMath::Clamp(ArrayNum - Count, 0, ArrayNum);
245 Возвращает FStructArrayView(ScriptStruct, GetDataAt(ArrayNum - OutLen), ElementSize, OutLen)
```

<a id="sym-1253419"></a>

## FStructArrayView::Mid

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 249 · function

```
FStructArrayView FStructArrayView::Mid(int32 Index,int32 Count=TNumericLimits<int32>::Max ()) const
```

AST · строки 249–253

```
251 Вызывает UE::StructUtils::CalcMidIndexAndCount(ArrayNum, Index, Count)
252 Возвращает FStructArrayView(ScriptStruct, GetDataAt(Index), ElementSize, Count)
252 Операция — ;
```

<a id="sym-1253420"></a>

## FStructArrayView::LeftInline

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 256 · function

```
void FStructArrayView::LeftInline(const int32 Count)
```

AST · строки 256–259

```
258 Записывает в *this значение Left(Count)
```

<a id="sym-1253421"></a>

## FStructArrayView::LeftChopInline

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 262 · function

```
void FStructArrayView::LeftChopInline(const int32 Count)
```

AST · строки 262–265

```
264 Записывает в *this значение LeftChop(Count)
```

<a id="sym-1253422"></a>

## FStructArrayView::RightInline

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 268 · function

```
void FStructArrayView::RightInline(const int32 Count)
```

AST · строки 268–271

```
270 Записывает в *this значение Right(Count)
```

<a id="sym-1253423"></a>

## FStructArrayView::RightChopInline

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 274 · function

```
void FStructArrayView::RightChopInline(const int32 Count)
```

AST · строки 274–277

```
276 Записывает в *this значение RightChop(Count)
```

<a id="sym-1253424"></a>

## FStructArrayView::MidInline

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 280 · function

```
void FStructArrayView::MidInline(const int32 Position,const int32 Count=TNumericLimits<int32>::Max ())
```

AST · строки 280–283

```
282 Записывает в *this значение Mid(Position, Count)
```

<a id="sym-1253425"></a>

## FStructArrayView::FIterator::FIterator

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 287 · function

```
FStructArrayView::FIterator::FIterator(const FStructArrayView & InOwner,int32 InIndex)
```

AST · строки 287–290

```
288 Инициализирует — : Owner(&InOwner) , Index(InIndex)
290 Пустое тело функции.
```

<a id="sym-1253426"></a>

## FStructArrayView::FIterator::operator ++

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 292 · function

```
FIterator & FStructArrayView::FIterator::operator ++()
```

Границы Ctags · строки 292–296

```
294 Операция — ++Index
295 Возвращает *this
```

<a id="sym-1253427"></a>

## FStructArrayView::FIterator::operator *

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 298 · function

```
FStructView FStructArrayView::FIterator::operator *() const
```

AST · строки 298–301

```
300 Возвращает (*Owner)[Index]
```

<a id="sym-1253428"></a>

## FStructArrayView::FIterator::operator ==

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 303 · function

```
bool FStructArrayView::FIterator::operator ==(const FIterator & Other) const
```

AST · строки 303–307

```
305 Возвращает Owner == Other.Owner && Index == Other.Index
```

<a id="sym-1253429"></a>

## FStructArrayView::FIterator::operator !=

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 309 · function

```
UE_FORCEINLINE_HINT bool FStructArrayView::FIterator::operator !=(const FIterator & Other) const
```

AST · строки 309–312

```
311 Возвращает !(*this == Other)
```

<a id="sym-1253430"></a>

## FStructArrayView::begin

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 320 · function

```
UE_FORCEINLINE_HINT FIterator FStructArrayView::begin() const
```

Возвращает результат FIterator с аргументами *this, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–320

```
320 Возвращает FIterator(*this, 0)
```

<a id="sym-1253431"></a>

## FStructArrayView::end

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 321 · function

```
UE_FORCEINLINE_HINT FIterator FStructArrayView::end() const
```

AST · строки 321–321

```
321 Возвращает FIterator(*this, Num())
```

<a id="sym-1253432"></a>

## FStructArrayView::Swap

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 324 · function

```
UE_FORCEINLINE_HINT void FStructArrayView::Swap(const int32 Index1,const int32 Index2)
```

AST · строки 324–327

```
326 Вызывает FMemory::Memswap(GetDataAt(Index1), GetDataAt(Index2), ElementSize)
```

<a id="sym-1253433"></a>

## FConstStructArrayView::FConstStructArrayView

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 345 · prototype

```
FConstStructArrayView::FConstStructArrayView()
```

Явное объявление · строки 345–345

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1253434"></a>

## FConstStructArrayView::FConstStructArrayView

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 348 · function

```
FConstStructArrayView::FConstStructArrayView(TArray<T> & InArray)
```

AST · строки 348–353

```
349 Инициализирует — : DataPtr(InArray.GetData()) , ScriptStruct(StaticStruct<std::remove_reference_t<T>>()) , ElementSize(sizeof(T)) , ArrayNum(InArray.Num())
353 Пустое тело функции.
```

<a id="sym-1253435"></a>

## FConstStructArrayView::FConstStructArrayView

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 356 · function

```
FConstStructArrayView::FConstStructArrayView(TArrayView<T> InArrayView)
```

AST · строки 356–361

```
357 Инициализирует — : DataPtr(InArrayView.GetData()) , ScriptStruct(StaticStruct<std::remove_reference_t<T>>()) , ElementSize(sizeof(T)) , ArrayNum(InArrayView.Num())
361 Пустое тело функции.
```

<a id="sym-1253436"></a>

## FConstStructArrayView::FConstStructArrayView

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 363 · function

```
FConstStructArrayView::FConstStructArrayView(const FStructArrayView Src)
```

AST · строки 363–368

```
364 Инициализирует — : DataPtr(Src.GetData()) , ScriptStruct(Src.GetScriptStruct()) , ElementSize(Src.GetTypeSize()) , ArrayNum(Src.Num())
368 Пустое тело функции.
```

<a id="sym-1253437"></a>

## FConstStructArrayView::FConstStructArrayView

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 370 · function

```
FConstStructArrayView::FConstStructArrayView(const UScriptStruct * InScriptStruct,const void * InData,const uint32 InElementSize,const int32 InCount)
```

AST · строки 370–378

```
371 Инициализирует — : DataPtr(InData) , ScriptStruct(InScriptStruct) , ElementSize(InElementSize) , ArrayNum(InCount)
376 Вызывает check((InData == nullptr) || ((InScriptStruct != nullptr) && (InElementSize > 0) && (InCount >= 0)))
377 Вызывает check((InData != nullptr) || ((InScriptStruct == nullptr) && (InElementSize == 0) && (InCount == 0)))
```

<a id="sym-1253438"></a>

## FConstStructArrayView::FConstStructArrayView

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 380 · function

```
FConstStructArrayView::FConstStructArrayView(const UScriptStruct & InScriptStruct,const void * InData,const int32 InCount)
```

AST · строки 380–388

```
381 Инициализирует — : DataPtr(InData) , ScriptStruct(&InScriptStruct) , ElementSize(InScriptStruct.GetStructureSize()) , ArrayNum(InCount)
386 Вызывает check(InCount >= 0)
387 Вызывает check(InData != nullptr || InCount == 0)
```

<a id="sym-1253439"></a>

## FConstStructArrayView::operator =

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 390 · function

```
FConstStructArrayView & FConstStructArrayView::operator =(const FStructArrayView StructArrayView)
```

Границы Ctags · строки 390–394

```
392 Записывает в *this значение FConstStructArrayView(StructArrayView)
393 Возвращает *this
```

<a id="sym-1253440"></a>

## FConstStructArrayView::CheckInvariants

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 399 · function

```
void FConstStructArrayView::CheckInvariants() const
```

Передаёт управление checkSlow с аргументами ArrayNum >= 0. Сам вызов записан как отдельная инструкция.

AST · строки 399–402

```
401 Вызывает checkSlow(ArrayNum >= 0)
```

<a id="sym-1253441"></a>

## FConstStructArrayView::RangeCheck

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 409 · function

```
void FConstStructArrayView::RangeCheck(int32 Index) const
```

AST · строки 409–412

```
411 Вызывает checkf((Index >= 0) & (Index < ArrayNum), TEXT("Array index out of bounds: %d from an array of size %d"), Index, ArrayNum)
```

<a id="sym-1253442"></a>

## FConstStructArrayView::SliceRangeCheck

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 421 · function

```
void FConstStructArrayView::SliceRangeCheck(int32 Index,int32 InNum) const
```

AST · строки 421–426

```
423 Вызывает checkf(Index >= 0, TEXT("Invalid index (%d)"), Index)
424 Вызывает checkf(InNum >= 0, TEXT("Invalid count (%d)"), InNum)
425 Вызывает checkf(Index + InNum <= ArrayNum, TEXT("Range (index: %d, count: %d) lies outside the view of %d elements"), Index, InNum, ArrayNum)
```

<a id="sym-1253443"></a>

## FConstStructArrayView::IsValidIndex

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 435 · function

```
bool FConstStructArrayView::IsValidIndex(int32 Index) const
```

AST · строки 435–438

```
437 Возвращает (Index >= 0) && (Index < ArrayNum)
```

<a id="sym-1253444"></a>

## FConstStructArrayView::IsEmpty

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 446 · function

```
bool FConstStructArrayView::IsEmpty() const
```

Результат определяет оператор == для левого операнда ArrayNum и правого операнда 0.

AST · строки 446–449

```
448 Возвращает ArrayNum == 0
```

<a id="sym-1253445"></a>

## FConstStructArrayView::GetData

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 456 · function

```
const void * FConstStructArrayView::GetData() const
```

AST · строки 456–459

```
458 Возвращает DataPtr
```

<a id="sym-1253446"></a>

## FConstStructArrayView::GetDataAt

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 467 · function

```
const void * FConstStructArrayView::GetDataAt(const int32 Index) const
```

AST · строки 467–471

```
469 Вызывает RangeCheck(Index)
470 Возвращает (uint8*)DataPtr + (SIZE_T)Index * ElementSize
```

<a id="sym-1253447"></a>

## FConstStructArrayView::GetTypeSize

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 478 · function

```
UE_FORCEINLINE_HINT uint32 FConstStructArrayView::GetTypeSize()
```

AST · строки 478–481

```
480 Возвращает ElementSize
```

<a id="sym-1253448"></a>

## FConstStructArrayView::Num

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 488 · function

```
int32 FConstStructArrayView::Num() const
```

AST · строки 488–488

```
488 Возвращает ArrayNum
```

<a id="sym-1253449"></a>

## FConstStructArrayView::GetScriptStruct

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 491 · function

```
const UScriptStruct * FConstStructArrayView::GetScriptStruct() const
```

AST · строки 491–491

```
491 Возвращает ScriptStruct
```

<a id="sym-1253450"></a>

## FConstStructArrayView::GetPtrAt

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 503 · function

```
requires (std::is_const_v<T>)T * FConstStructArrayView::GetPtrAt(const int32 Index) const
```

AST · строки 503–506

```
505 Возвращает UE::StructUtils::GetStructPtr<T>(ScriptStruct, GetDataAt(Index))
```

<a id="sym-1253451"></a>

## FConstStructArrayView::GetAt

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 517 · function

```
requires (std::is_const_v<T>)T & FConstStructArrayView::GetAt(const int32 Index) const
```

Границы Ctags · строки 517–520

```
519 Возвращает UE::StructUtils::GetStructRef<T>(ScriptStruct, GetDataAt(Index))
```

<a id="sym-1253452"></a>

## FConstStructArrayView::operator []

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 527 · function

```
FConstStructView FConstStructArrayView::operator [](int32 Index) const
```

AST · строки 527–530

```
529 Возвращает FConstStructView(ScriptStruct, (const uint8*)GetDataAt(Index))
```

<a id="sym-1253453"></a>

## FConstStructArrayView::Last

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 542 · function

```
requires (std::is_const_v<T>)T & FConstStructArrayView::Last(int32 IndexFromTheEnd=0) const
```

Границы Ctags · строки 542–545

```
544 Возвращает GetAt<T>(ArrayNum - IndexFromTheEnd - 1)
```

<a id="sym-1253454"></a>

## FConstStructArrayView::Slice

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 557 · function

```
FConstStructArrayView FConstStructArrayView::Slice(const int32 Index,const int32 InNum) const
```

AST · строки 557–561

```
559 Вызывает SliceRangeCheck(Index, InNum)
560 Возвращает FConstStructArrayView(ScriptStruct, GetDataAt(Index), ElementSize, InNum)
```

<a id="sym-1253455"></a>

## FConstStructArrayView::Left

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 564 · function

```
FConstStructArrayView FConstStructArrayView::Left(const int32 Count) const
```

AST · строки 564–567

```
566 Возвращает FConstStructArrayView(ScriptStruct, DataPtr, ElementSize, FMath::Clamp(Count, 0, ArrayNum))
```

<a id="sym-1253456"></a>

## FConstStructArrayView::LeftChop

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 570 · function

```
FConstStructArrayView FConstStructArrayView::LeftChop(const int32 Count) const
```

AST · строки 570–573

```
572 Возвращает FConstStructArrayView(ScriptStruct, DataPtr, ElementSize, FMath::Clamp(ArrayNum - Count, 0, ArrayNum))
```

<a id="sym-1253457"></a>

## FConstStructArrayView::Right

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 576 · function

```
FConstStructArrayView FConstStructArrayView::Right(const int32 Count) const
```

AST · строки 576–580

```
578 Объявляет — const int32 OutLen = FMath::Clamp(Count, 0, ArrayNum);
579 Возвращает FConstStructArrayView(ScriptStruct, GetDataAt(ArrayNum - OutLen), ElementSize, OutLen)
```

<a id="sym-1253458"></a>

## FConstStructArrayView::RightChop

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 583 · function

```
FConstStructArrayView FConstStructArrayView::RightChop(const int32 Count) const
```

AST · строки 583–587

```
585 Объявляет — const int32 OutLen = FMath::Clamp(ArrayNum - Count, 0, ArrayNum);
586 Возвращает FConstStructArrayView(ScriptStruct, GetDataAt(ArrayNum - OutLen), ElementSize, OutLen)
```

<a id="sym-1253459"></a>

## FConstStructArrayView::Mid

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 590 · function

```
FConstStructArrayView FConstStructArrayView::Mid(int32 Index,int32 Count=TNumericLimits<int32>::Max ()) const
```

AST · строки 590–594

```
592 Вызывает UE::StructUtils::CalcMidIndexAndCount(ArrayNum, Index, Count)
593 Возвращает FConstStructArrayView(ScriptStruct, GetDataAt(Index), ElementSize, Count)
593 Операция — ;
```

<a id="sym-1253460"></a>

## FConstStructArrayView::LeftInline

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 597 · function

```
void FConstStructArrayView::LeftInline(const int32 Count)
```

AST · строки 597–600

```
599 Записывает в *this значение Left(Count)
```

<a id="sym-1253461"></a>

## FConstStructArrayView::LeftChopInline

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 603 · function

```
void FConstStructArrayView::LeftChopInline(const int32 Count)
```

AST · строки 603–606

```
605 Записывает в *this значение LeftChop(Count)
```

<a id="sym-1253462"></a>

## FConstStructArrayView::RightInline

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 609 · function

```
void FConstStructArrayView::RightInline(const int32 Count)
```

AST · строки 609–612

```
611 Записывает в *this значение Right(Count)
```

<a id="sym-1253463"></a>

## FConstStructArrayView::RightChopInline

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 615 · function

```
void FConstStructArrayView::RightChopInline(const int32 Count)
```

AST · строки 615–618

```
617 Записывает в *this значение RightChop(Count)
```

<a id="sym-1253464"></a>

## FConstStructArrayView::MidInline

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 621 · function

```
void FConstStructArrayView::MidInline(const int32 Position,const int32 Count=TNumericLimits<int32>::Max ())
```

AST · строки 621–624

```
623 Записывает в *this значение Mid(Position, Count)
```

<a id="sym-1253465"></a>

## FConstStructArrayView::FIterator::FIterator

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 628 · function

```
FConstStructArrayView::FIterator::FIterator(const FConstStructArrayView & InOwner,int32 InIndex)
```

AST · строки 628–631

```
629 Инициализирует — : Owner(&InOwner) , Index(InIndex)
631 Пустое тело функции.
```

<a id="sym-1253466"></a>

## FConstStructArrayView::FIterator::operator ++

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 633 · function

```
FIterator & FConstStructArrayView::FIterator::operator ++()
```

Границы Ctags · строки 633–637

```
635 Операция — ++Index
636 Возвращает *this
```

<a id="sym-1253467"></a>

## FConstStructArrayView::FIterator::operator *

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 639 · function

```
FConstStructView FConstStructArrayView::FIterator::operator *() const
```

AST · строки 639–642

```
641 Возвращает (*Owner)[Index]
```

<a id="sym-1253468"></a>

## FConstStructArrayView::FIterator::operator ==

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 644 · function

```
bool FConstStructArrayView::FIterator::operator ==(const FIterator & Other) const
```

AST · строки 644–648

```
646 Возвращает Owner == Other.Owner && Index == Other.Index
```

<a id="sym-1253469"></a>

## FConstStructArrayView::FIterator::operator !=

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 650 · function

```
UE_FORCEINLINE_HINT bool FConstStructArrayView::FIterator::operator !=(const FIterator & Other) const
```

AST · строки 650–653

```
652 Возвращает !(*this == Other)
```

<a id="sym-1253470"></a>

## FConstStructArrayView::begin

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 661 · function

```
UE_FORCEINLINE_HINT FIterator FConstStructArrayView::begin() const
```

Возвращает результат FIterator с аргументами *this, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 661–661

```
661 Возвращает FIterator(*this, 0)
```

<a id="sym-1253471"></a>

## FConstStructArrayView::end

Source/Runtime/CoreUObject/Public/StructUtils/StructArrayView.h, строка 662 · function

```
UE_FORCEINLINE_HINT FIterator FConstStructArrayView::end() const
```

AST · строки 662–662

```
662 Возвращает FIterator(*this, Num())
```

<a id="sym-1253472"></a>

## UE::StructUtils::FStructReinstancer::GetInstance

Source/Runtime/CoreUObject/Public/StructUtils/StructReinstancer.h, строка 32 · prototype

```
UE_API FStructReinstancer * UE::StructUtils::FStructReinstancer::GetInstance()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241991)

<a id="sym-1253473"></a>

## UE::StructUtils::FStructReinstancer::AddStruct

Source/Runtime/CoreUObject/Public/StructUtils/StructReinstancer.h, строка 37 · prototype

```
UE_API void UE::StructUtils::FStructReinstancer::AddStruct(TNotNull<const UScriptStruct * > Original,TNotNull<const UScriptStruct * > Duplicated)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241992)

Комментарий исходника

```
Add a UScriptStrut to the re-instancer and its duplicated struct.
The duplicated UScriptStrut is used to keep the raw memory readable while the UScriptStrut is compiled.
```

<a id="sym-1253474"></a>

## UE::StructUtils::FStructReinstancer::SetCompiledStruct

Source/Runtime/CoreUObject/Public/StructUtils/StructReinstancer.h, строка 40 · prototype

```
UE_API void UE::StructUtils::FStructReinstancer::SetCompiledStruct(TNotNull<const UScriptStruct * > Original,TNotNull<const UScriptStruct * > Compiled)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241993)

Комментарий исходника

```
Set the new compiled UScriptStrut created for the original struct.
```

<a id="sym-1253475"></a>

## UE::StructUtils::FStructReinstancer::CollectObjects

Source/Runtime/CoreUObject/Public/StructUtils/StructReinstancer.h, строка 43 · prototype

```
UE_API void UE::StructUtils::FStructReinstancer::CollectObjects()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241995)

Комментарий исходника

```
Collect all objects that use structs that will be re-instantiated.
```

<a id="sym-1253476"></a>

## UE::StructUtils::FStructReinstancer::ReinstanceObjects

Source/Runtime/CoreUObject/Public/StructUtils/StructReinstancer.h, строка 46 · prototype

```
UE_API void UE::StructUtils::FStructReinstancer::ReinstanceObjects()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241999)

Комментарий исходника

```
Re-instantiate previously collected objects with the new struct.
```

<a id="sym-1253477"></a>

## UE::StructUtils::FStructReinstancer::IsSerializingForReinstantiation

Source/Runtime/CoreUObject/Public/StructUtils/StructReinstancer.h, строка 49 · function

```
bool UE::StructUtils::FStructReinstancer::IsSerializingForReinstantiation() const
```

AST · строки 49–52

```
51 Возвращает bSerializingForReinstantiation
```

<a id="sym-1253478"></a>

## UE::StructUtils::FStructReinstancer::IsReinstanting

Source/Runtime/CoreUObject/Public/StructUtils/StructReinstancer.h, строка 55 · function

```
bool UE::StructUtils::FStructReinstancer::IsReinstanting(TNotNull<const UScriptStruct * > Struct) const
```

AST · строки 55–63

```
57 Возвращает StructuresToReinstantiate.ContainsByPredicate( [Struct](const FStruct& Other) { return Other.Original.Get() == Struct || Other.Duplicated.Get() == Struct; })
```

<a id="sym-1253479"></a>

## UE::StructUtils::FStructReinstancer::IsReinstanting::__anoneaf20d680102

Source/Runtime/CoreUObject/Public/StructUtils/StructReinstancer.h, строка 59 · function

```
UE::StructUtils::FStructReinstancer::IsReinstanting::__anoneaf20d680102(const FStruct& Other)
```

Лямбда AST · строки 59–62

```
58 Захват лямбды — [Struct]
60 Возвращает Other.Original.Get() == Struct || Other.Duplicated.Get() == Struct
```

<a id="sym-1253480"></a>

## UE::StructUtils::FStructReinstancer::GetDuplicatedReinstantingStruct

Source/Runtime/CoreUObject/Public/StructUtils/StructReinstancer.h, строка 69 · function

```
const UScriptStruct * UE::StructUtils::FStructReinstancer::GetDuplicatedReinstantingStruct(TNotNull<const UScriptStruct * > Struct) const
```

AST · строки 69–77

```
71 Объявляет — const FStruct* Found = StructuresToReinstantiate.FindByPredicate( [Struct](const FStruct& Other) { return Other.Original.Get() == Struct; });
76 Возвращает Found ? Found->Duplicated.Get() : nullptr
```

<a id="sym-1253481"></a>

## UE::StructUtils::FStructReinstancer::GetDuplicatedReinstantingStruct::__anoneaf20d680202

Source/Runtime/CoreUObject/Public/StructUtils/StructReinstancer.h, строка 73 · function

```
UE::StructUtils::FStructReinstancer::GetDuplicatedReinstantingStruct::__anoneaf20d680202(const FStruct& Other)
```

Лямбда AST · строки 73–75

```
72 Захват лямбды — [Struct]
74 Возвращает Other.Original.Get() == Struct
```

<a id="sym-1253482"></a>

## UE::StructUtils::FStructReinstancer::GetCompiledReinstantingStruct

Source/Runtime/CoreUObject/Public/StructUtils/StructReinstancer.h, строка 83 · function

```
const UScriptStruct * UE::StructUtils::FStructReinstancer::GetCompiledReinstantingStruct(TNotNull<const UScriptStruct * > Struct) const
```

AST · строки 83–92

```
85 Объявляет — const FStruct* Found = StructuresToReinstantiate.FindByPredicate( [Struct](const FStruct& Other) { return Other.Original == Struct || Other.Duplicated == Struct; });
91 Возвращает Found ? Found->New.Get() : nullptr
```

<a id="sym-1253483"></a>

## UE::StructUtils::FStructReinstancer::GetCompiledReinstantingStruct::__anoneaf20d680302

Source/Runtime/CoreUObject/Public/StructUtils/StructReinstancer.h, строка 87 · function

```
UE::StructUtils::FStructReinstancer::GetCompiledReinstantingStruct::__anoneaf20d680302(const FStruct& Other)
```

Лямбда AST · строки 87–90

```
86 Захват лямбды — [Struct]
88 Возвращает Other.Original == Struct || Other.Duplicated == Struct
```

<a id="sym-1253484"></a>

## UE::StructUtils::FStructReinstancer::MarkAsRequiresReinstantiation

Source/Runtime/CoreUObject/Public/StructUtils/StructReinstancer.h, строка 95 · function

```
void UE::StructUtils::FStructReinstancer::MarkAsRequiresReinstantiation()
```

Выполняет присваивание bRequiresReinstantiation из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–98

```
97 Записывает в bRequiresReinstantiation значение true
```

<a id="sym-1253485"></a>

## UE::StructUtils::FStructReinstancerScope::FStructReinstancerScope

Source/Runtime/CoreUObject/Public/StructUtils/StructReinstancer.h, строка 124 · prototype

```
UE_API UE::StructUtils::FStructReinstancerScope::FStructReinstancerScope()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242001)

<a id="sym-1253486"></a>

## UE::StructUtils::FStructReinstancerScope::~FStructReinstancerScope

Source/Runtime/CoreUObject/Public/StructUtils/StructReinstancer.h, строка 125 · prototype

```
UE_API UE::StructUtils::FStructReinstancerScope::~FStructReinstancerScope()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242002)

<a id="sym-1253487"></a>

## FStructTypeBitSet::FConstBitSetContainer::FConstBitSetContainer

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 26 · prototype

```
FStructTypeBitSet::FConstBitSetContainer::FConstBitSetContainer()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1253488"></a>

## FStructTypeBitSet::FConstBitSetContainer::HasAll

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 32 · function

```
bool FStructTypeBitSet::FConstBitSetContainer::HasAll(const FBitArrayBase & Other) const
```

AST · строки 32–51

```
34 Объявляет — FConstWordIterator ThisIterator(*this);
35 Объявляет — FConstWordIterator OtherIterator(Other);
37 Цикл с условием — while (ThisIterator || OtherIterator)
39   Объявляет — const uint32 A = ThisIterator ? ThisIterator.GetWord() : 0;
40   Объявляет — const uint32 B = OtherIterator ? OtherIterator.GetWord() : 0;
41   Если ((A & B) != B)
43     Возвращает false
46   Операция — ++ThisIterator
47   Операция — ++OtherIterator
50 Возвращает true
```

<a id="sym-1253489"></a>

## FStructTypeBitSet::FConstBitSetContainer::HasAny

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 57 · function

```
bool FStructTypeBitSet::FConstBitSetContainer::HasAny(const FBitArrayBase & Other) const
```

AST · строки 57–76

```
59 Объявляет — FConstWordIterator ThisIterator(*this);
60 Объявляет — FConstWordIterator OtherIterator(Other);
62 Цикл с условием — while (ThisIterator || OtherIterator)
64   Объявляет — const uint32 A = ThisIterator ? ThisIterator.GetWord() : 0;
65   Объявляет — const uint32 B = OtherIterator ? OtherIterator.GetWord() : 0;
66   Если ((A & B) != 0)
68     Возвращает true
71   Операция — ++ThisIterator
72   Операция — ++OtherIterator
75 Возвращает false
```

<a id="sym-1253490"></a>

## FStructTypeBitSet::FConstBitSetContainer::operator &

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 78 · function

```
FConstBitSetContainer FStructTypeBitSet::FConstBitSetContainer::operator &(const FBitArrayBase & Other) const
```

AST · строки 78–100

```
80 Объявляет — const int32 MinNumBits = FMath::Min(Num(), Other.Num());
81 Если (MinNumBits > 0)
83   Объявляет — FBitArrayBase Result(false, MinNumBits);
85   Объявляет — FConstWordIterator IteratorA(*this);
86   Объявляет — FConstWordIterator IteratorB(Other);
88   Объявляет — FWordIterator IteratorResult(Result);
90   Цикл — for ( ; IteratorResult; ++IteratorResult, ++IteratorA, ++IteratorB)
92     Объявляет — const uint32 NewValue = IteratorA.GetWord() & IteratorB.GetWord();
93     Вызывает IteratorResult.SetWord(NewValue)
96   Возвращает FConstBitSetContainer(MoveTemp(Result))
99 Возвращает {}
```

<a id="sym-1253491"></a>

## FStructTypeBitSet::FConstBitSetContainer::operator |

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 102 · function

```
FConstBitSetContainer FStructTypeBitSet::FConstBitSetContainer::operator |(const FBitArrayBase & Other) const
```

AST · строки 102–134

```
104 Объявляет — const int32 MaxNumBits = FMath::Max(Num(), Other.Num());
105 Если (MaxNumBits > 0)
107   Объявляет — FBitArrayBase Result(false, MaxNumBits);
109   Объявляет — FConstWordIterator IteratorA(*this);
110   Объявляет — FConstWordIterator IteratorB(Other);
112   Объявляет — FWordIterator IteratorResult(Result);
114   Цикл — for (; IteratorA && IteratorB; ++IteratorResult, ++IteratorA, ++IteratorB)
116     Объявляет — const uint32 NewValue = IteratorA.GetWord() | IteratorB.GetWord();
117     Вызывает IteratorResult.SetWord(NewValue)
119   Цикл — for (; IteratorA; ++IteratorResult, ++IteratorA)
121     Объявляет — const uint32 NewValue = IteratorA.GetWord();
122     Вызывает IteratorResult.SetWord(NewValue)
124   Цикл — for (; IteratorB; ++IteratorResult, ++IteratorB)
126     Объявляет — const uint32 NewValue = IteratorB.GetWord();
127     Вызывает IteratorResult.SetWord(NewValue)
130   Возвращает FConstBitSetContainer(MoveTemp(Result))
133 Возвращает {}
```

<a id="sym-1253492"></a>

## FStructTypeBitSet::FConstBitSetContainer::AndNot

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 136 · function

```
FConstBitSetContainer FStructTypeBitSet::FConstBitSetContainer::AndNot(const FBitArrayBase & Other) const
```

AST · строки 136–160

```
138 Объявляет — const int32 NumResultBits = Num();
139 Если (NumResultBits > 0)
141   Объявляет — FBitArrayBase Result(false, NumResultBits);
143   Объявляет — FConstWordIterator IteratorA(*this);
144   Объявляет — FConstWordIterator IteratorB(Other);
146   Объявляет — FWordIterator IteratorResult(Result);
148   Цикл — for ( ; IteratorResult; ++IteratorResult, ++IteratorA, ++IteratorB)
150     Объявляет — const uint32 NewValue = IteratorB ? IteratorA.GetWord() & ~IteratorB.GetWord() : IteratorA.GetWord();
153     Вызывает IteratorResult.SetWord(NewValue)
156   Возвращает FConstBitSetContainer(MoveTemp(Result))
159 Возвращает {}
```

<a id="sym-1253493"></a>

## FStructTypeBitSet::FConstBitSetContainer::IsEmpty

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 165 · function

```
bool FStructTypeBitSet::FConstBitSetContainer::IsEmpty() const
```

AST · строки 165–175

```
167 Объявляет — FConstWordIterator Iterator(*this);
169 Цикл с условием — while (Iterator && Iterator.GetWord() == 0)
171   Операция — ++Iterator
174 Возвращает !Iterator
```

<a id="sym-1253494"></a>

## FStructTypeBitSet::FConstBitSetContainer::operator ==

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 181 · function

```
bool FStructTypeBitSet::FConstBitSetContainer::operator ==(const FConstBitSetContainer & Other) const
```

AST · строки 181–184

```
183 Возвращает (IsEmpty() && Other.IsEmpty()) || FBitArrayBase::operator==(Other)
```

<a id="sym-1253495"></a>

## FStructTypeBitSet::GetTypeHash

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 190 · function

```
uint32 FStructTypeBitSet::GetTypeHash(const FConstBitSetContainer & Instance)
```

AST · строки 190–210

```
192 Объявляет — FConstWordIterator Iterator(Instance);
193 Объявляет — uint32 Hash = 0;
194 Объявляет — uint32 TrailingZeroHash = 0;
195 Цикл с условием — while (Iterator)
197   Объявляет — const uint32 Word = Iterator.GetWord();
198   Если (Word)
200     Записывает в Hash значение HashCombine(TrailingZeroHash ? TrailingZeroHash : Hash, Word)
201     Записывает в TrailingZeroHash значение 0
203   Иначе
205     Записывает в TrailingZeroHash значение HashCombine(TrailingZeroHash ? TrailingZeroHash : Hash, Word)
207   Операция — ++Iterator
209 Возвращает Hash
```

<a id="sym-1253496"></a>

## FStructTypeBitSet::FConstBitSetContainer::Contains

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 217 · function

```
bool FStructTypeBitSet::FConstBitSetContainer::Contains(const int32 Index) const
```

AST · строки 217–221

```
219 Вызывает check(Index >= 0)
220 Возвращает (Index < Num()) && (*this)[Index]
```

<a id="sym-1253497"></a>

## FStructTypeBitSet::FConstBitSetContainer::CountStoredTypes

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 227 · function

```
int32 FStructTypeBitSet::FConstBitSetContainer::CountStoredTypes() const
```

Возвращает результат CountSetBits без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–230

```
229 Возвращает CountSetBits()
```

<a id="sym-1253498"></a>

## FStructTypeBitSet::FConstBitSetContainer::FConstBitSetContainer

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 237 · function

```
FStructTypeBitSet::FConstBitSetContainer::FConstBitSetContainer(const FBitArrayBase & Source)
```

AST · строки 237–240

```
238 Инициализирует — : FBitArrayBase(Source)
239 Пустое тело функции.
```

<a id="sym-1253499"></a>

## FStructTypeBitSet::FConstBitSetContainer::FConstBitSetContainer

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 246 · function

```
FStructTypeBitSet::FConstBitSetContainer::FConstBitSetContainer(FBitArrayBase && Source)
```

AST · строки 246–249

```
247 Инициализирует — : FBitArrayBase(Forward<FBitArrayBase>(Source))
248 Пустое тело функции.
```

<a id="sym-1253500"></a>

## FStructTypeBitSet::FBitSetContainer::FBitSetContainer

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 259 · prototype

```
FStructTypeBitSet::FBitSetContainer::FBitSetContainer()
```

Явное объявление · строки 259–259

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1253501"></a>

## FStructTypeBitSet::FBitSetContainer::FBitSetContainer

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 261 · function

```
FStructTypeBitSet::FBitSetContainer::FBitSetContainer(const FBitArrayBase & Source)
```

AST · строки 261–264

```
262 Инициализирует — : FConstBitSetContainer(Source)
263 Пустое тело функции.
```

<a id="sym-1253502"></a>

## FStructTypeBitSet::FBitSetContainer::FBitSetContainer

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 265 · function

```
FStructTypeBitSet::FBitSetContainer::FBitSetContainer(FBitArrayBase && Source)
```

AST · строки 265–268

```
266 Инициализирует — : FConstBitSetContainer(Forward<FBitArrayBase>(Source))
267 Пустое тело функции.
```

<a id="sym-1253503"></a>

## FStructTypeBitSet::FBitSetContainer::FBitSetContainer

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 269 · function

```
FStructTypeBitSet::FBitSetContainer::FBitSetContainer(FConstBitSetContainer && Source)
```

AST · строки 269–272

```
270 Инициализирует — : FConstBitSetContainer(Forward<FConstBitSetContainer>(Source))
271 Пустое тело функции.
```

<a id="sym-1253504"></a>

## FStructTypeBitSet::FBitSetContainer::operator =

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 274 · function

```
FBitSetContainer & FStructTypeBitSet::FBitSetContainer::operator =(const FBitArrayBase & Other)
```

Границы Ctags · строки 274–280

```
276 Операция — static_assert(sizeof(FBitSetContainer) == sizeof(FBitArrayBase) , "This operator requires FBitSetContainer and FBitArrayBase sizes to match (i.e. FBitSetContainer cannot have member variables nor virtual funtions)");
278 Записывает в *((FBitArrayBase*)this) значение Other
279 Возвращает *this
```

<a id="sym-1253505"></a>

## FStructTypeBitSet::FBitSetContainer::SetAll

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 288 · function

```
void FStructTypeBitSet::FBitSetContainer::SetAll(const bool bValue,const int32 Count)
```

Передаёт управление Init с аргументами bValue, Count. Сам вызов записан как отдельная инструкция.

AST · строки 288–291

```
290 Вызывает Init(bValue, Count)
```

<a id="sym-1253506"></a>

## FStructTypeBitSet::FBitSetContainer::operator -=

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 297 · function

```
FBitSetContainer & FStructTypeBitSet::FBitSetContainer::operator -=(const FBitArrayBase & Other)
```

Границы Ctags · строки 297–310

```
299 Объявляет — FWordIterator ThisIterator(*this);
300 Объявляет — FConstWordIterator OtherIterator(Other);
302 Цикл с условием — while (ThisIterator && OtherIterator)
304   Вызывает ThisIterator.SetWord(ThisIterator.GetWord() & ~OtherIterator.GetWord())
306   Операция — ++ThisIterator
307   Операция — ++OtherIterator
309 Возвращает *this
```

<a id="sym-1253507"></a>

## FStructTypeBitSet::FBitSetContainer::operator +=

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 312 · function

```
FBitSetContainer & FStructTypeBitSet::FBitSetContainer::operator +=(const FBitArrayBase & Other)
```

Границы Ctags · строки 312–329

```
316 Вызывает Add(false, Other.Num() - Num())
318 Объявляет — FWordIterator ThisIterator(*this);
319 Объявляет — FConstWordIterator OtherIterator(Other);
321 Цикл с условием — while (OtherIterator)
323   Вызывает ThisIterator.SetWord(ThisIterator.GetWord() | OtherIterator.GetWord())
325   Операция — ++ThisIterator
326   Операция — ++OtherIterator
328 Возвращает *this
```

<a id="sym-1253508"></a>

## FStructTypeBitSet::FBitSetContainer::AddAtIndex

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 335 · function

```
void FStructTypeBitSet::FBitSetContainer::AddAtIndex(const int32 Index)
```

AST · строки 335–340

```
337 Вызывает check(Index >= 0)
338 Вызывает PadToNum(Index + 1, false)
339 Вызывает SetBitNoCheck(Index, true)
```

<a id="sym-1253509"></a>

## FStructTypeBitSet::FBitSetContainer::RemoveAtIndex

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 346 · function

```
void FStructTypeBitSet::FBitSetContainer::RemoveAtIndex(const int32 Index)
```

AST · строки 346–354

```
348 Вызывает check(Index >= 0)
349 Если (Index < Num())
351   Вызывает SetBitNoCheck(Index, false)
```

<a id="sym-1253510"></a>

## FStructTypeBitSet::FBitSetContainer::SetBitNoCheck

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 362 · function

```
void FStructTypeBitSet::FBitSetContainer::SetBitNoCheck(const int32 Index,const bool Value)
```

AST · строки 362–367

```
364 Объявляет — uint32& Word = GetData()[Index / NumBitsPerDWORD];
365 Объявляет — const uint32 BitOffset = (Index % NumBitsPerDWORD);
366 Записывает в Word значение (Word & ~(1 << BitOffset)) | (((uint32)Value) << BitOffset)
```

<a id="sym-1253511"></a>

## FStructTracker::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 387 · prototype

```
FStructTracker::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnTypeRegistered,TNotNull<const UStruct * >,int32)
```

Явное объявление · строки 387–387

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTypeRegistered,TNotNull<const UStruct * >,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1253512"></a>

## FStructTracker::FStructTracker

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 395 · prototype

```
UE_API FStructTracker::FStructTracker(const FBaseStructGetter & InBaseStructGetter)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242009)

Комментарий исходника

```
The input parameter is a function that fetches the UStruct representing the base class for all the stored structs.
We're unable to get the UStruct parameter directly since FStructTracker instances are being created during
module loading (via DEFINE_TYPEBITSET macro), and the ::StaticStruct call fails at that point for types defined
in the same module.
```

<a id="sym-1253513"></a>

## FStructTracker::FStructTracker

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 396 · prototype

```
UE_API FStructTracker::FStructTracker(const UStruct * InBaseType,const FTypeValidation & InTypeVerification=FTypeValidation ())
```

[Разбор связанной реализации](symbols-1243.md#sym-1242011)

<a id="sym-1253514"></a>

## FStructTracker::~FStructTracker

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 397 · prototype

```
UE_API FStructTracker::~FStructTracker()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242012)

<a id="sym-1253515"></a>

## FStructTracker::UE_NONCOPYABLE

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 399 · prototype

```
FStructTracker::UE_NONCOPYABLE(FStructTracker)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1253516"></a>

## FStructTracker::FindStructTypeIndex

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 404 · prototype

```
UE_API int32 FStructTracker::FindStructTypeIndex(TNotNull<const UStruct * > InStructType) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242016)

Комментарий исходника

```
@return the index for the given type, or INDEX_NONE if it hasn't been registered with this struct tracker
```

<a id="sym-1253517"></a>

## FStructTracker::FindStructTypeIndex

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 407 · function

```
int32 FStructTracker::FindStructTypeIndex(const UStruct & InStructType) const
```

Возвращает результат FindStructTypeIndex с аргументами &InStructType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 407–410

```
409 Возвращает FindStructTypeIndex(&InStructType)
```

<a id="sym-1253518"></a>

## FStructTracker::FindOrAddStructTypeIndex

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 416 · prototype

```
UE_API int32 FStructTracker::FindOrAddStructTypeIndex(TNotNull<const UStruct * > InStructType)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242014)

Комментарий исходника

```
Fetches the internal index representing the given UStruct instance. If it hasn't been registered yet, it will be automatically added.
@return the index for the given type.
```

<a id="sym-1253519"></a>

## FStructTracker::FindOrAddStructTypeIndex

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 419 · function

```
int32 FStructTracker::FindOrAddStructTypeIndex(const UStruct & InStructType)
```

Возвращает результат FindOrAddStructTypeIndex с аргументами &InStructType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 419–422

```
421 Возвращает FindOrAddStructTypeIndex(&InStructType)
```

<a id="sym-1253520"></a>

## FStructTracker::Register

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 428 · function

```
int32 FStructTracker::Register(TNotNull<const UStruct * > InStructType)
```

Возвращает результат RegisterImplementation с аргументами InStructType, /*bCheckPrevious=*/true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 428–431

```
430 Возвращает RegisterImplementation(InStructType, /*bCheckPrevious=*/true)
```

<a id="sym-1253521"></a>

## FStructTracker::Register

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 434 · function

```
int32 FStructTracker::Register(const UStruct & InStructType)
```

Возвращает результат Register с аргументами &InStructType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 434–437

```
436 Возвращает Register(&InStructType)
```

<a id="sym-1253522"></a>

## FStructTracker::GetStructType

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 444 · function

```
const UStruct * FStructTracker::GetStructType(const int32 StructTypeIndex) const
```

AST · строки 444–447

```
446 Возвращает StructTypesList.IsValidIndex(StructTypeIndex) ? StructTypesList[StructTypeIndex].Get() : nullptr
```

<a id="sym-1253523"></a>

## FStructTracker::GetBaseType

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 453 · prototype

```
UE_API const UStruct * FStructTracker::GetBaseType() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242013)

Комментарий исходника

```
Retrieves the base UStruct type used for validation.
@return Pointer to the base UStruct.
```

<a id="sym-1253524"></a>

## FStructTracker::Num

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 459 · function

```
int32 FStructTracker::Num() const
```

Возвращает результат StructTypeToIndexSet.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 459–459

```
459 Возвращает StructTypeToIndexSet.Num()
```

<a id="sym-1253525"></a>

## FStructTracker::Serialize

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 466 · prototype

```
UE_API void FStructTracker::Serialize(FArchive & Ar,FStructTypeBitSet::FBitSetContainer & StructTypesBitArray)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242017)

Комментарий исходника

```
Serializes the struct types bit array using the archive provided.
@param Ar - The archive to serialize with.
@param StructTypesBitArray - The bit array representing struct types.
```

<a id="sym-1253526"></a>

## FStructTracker::DebugGetStructTypeName

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 474 · function

```
FName FStructTracker::DebugGetStructTypeName(const int32 StructTypeIndex) const
```

AST · строки 474–477

```
476 Возвращает DebugStructTypeNamesList.IsValidIndex(StructTypeIndex) ? DebugStructTypeNamesList[StructTypeIndex] : FName()
```

<a id="sym-1253527"></a>

## FStructTracker::DebugGetAllStructTypes

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 480 · function

```
TConstArrayView<TWeakObjectPtr<const T>> FStructTracker::DebugGetAllStructTypes() const
```

AST · строки 480–483

```
482 Возвращает MakeArrayView(reinterpret_cast<const TWeakObjectPtr<const T>*>(StructTypesList.GetData()), StructTypesList.Num())
```

<a id="sym-1253528"></a>

## FStructTracker::DebugResetStructTypeMappingInfo

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 488 · function

```
void FStructTracker::DebugResetStructTypeMappingInfo()
```

AST · строки 488–493

```
490 Вызывает StructTypeToIndexSet.Reset()
491 Вызывает StructTypesList.Reset()
492 Вызывает DebugStructTypeNamesList.Reset()
```

<a id="sym-1253529"></a>

## FStructTracker::DebugFindTypeByPartialName

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 495 · prototype

```
UE_API const UStruct * FStructTracker::DebugFindTypeByPartialName(const FString & PartialName) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242018)

<a id="sym-1253530"></a>

## FStructTracker::RegisterImplementation

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 502 · prototype

```
UE_API int32 FStructTracker::RegisterImplementation(TNotNull<const UStruct * > InStructType,const bool bCheckPrevious)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242015)

<a id="sym-1253531"></a>

## FStructTracker::RegisterImplementation

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 505 · function

```
int32 FStructTracker::RegisterImplementation(const UStruct & InStructType,const bool bCheckPrevious)
```

Возвращает результат RegisterImplementation с аргументами &InStructType, bCheckPrevious. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 505–508

```
507 Возвращает RegisterImplementation(&InStructType, bCheckPrevious)
```

<a id="sym-1253532"></a>

## TTypeBitSetBase::FIndexIterator::FIndexIterator

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 549 · function

```
TTypeBitSetBase::FIndexIterator::FIndexIterator(const FStructTypeBitSet::FBitSetContainer & BitArray,const bool bInValueToCheck=true)
```

AST · строки 549–557

```
550 Инициализирует — : It(BitArray), bValueToCheck(bInValueToCheck)
552 Если (It && It.GetValue() != bInValueToCheck)
555   Операция — ++(*this)
```

<a id="sym-1253533"></a>

## TTypeBitSetBase::FIndexIterator::operator bool

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 559 · function

```
TTypeBitSetBase::FIndexIterator::operator bool() const
```

Возвращает результат bool с аргументами It. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 559–562

```
561 Возвращает bool(It)
```

<a id="sym-1253534"></a>

## TTypeBitSetBase::FIndexIterator::operator ++

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 565 · function

```
FIndexIterator & TTypeBitSetBase::FIndexIterator::operator ++()
```

Границы Ctags · строки 565–575

```
567 Цикл с условием — while (++It)
569   Если (It.GetValue() == bValueToCheck)
571     Выходит из ближайшего цикла или switch — break;
574 Возвращает *this
```

<a id="sym-1253535"></a>

## TTypeBitSetBase::FIndexIterator::operator *

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 578 · function

```
int32 TTypeBitSetBase::FIndexIterator::operator *() const
```

Возвращает результат It.GetIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 578–581

```
580 Возвращает It.GetIndex()
```

<a id="sym-1253536"></a>

## TTypeBitSetBase::GetIndexIterator

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 593 · function

```
FIndexIterator TTypeBitSetBase::GetIndexIterator(const bool bValueToCheck=true) const
```

Возвращает результат FIndexIterator с аргументами StructTypesBitArray, bValueToCheck. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 593–596

```
595 Возвращает FIndexIterator(StructTypesBitArray, bValueToCheck)
```

<a id="sym-1253537"></a>

## TTypeBitSetBase::GetImplementation

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 602 · function

```
TImplementation & TTypeBitSetBase::GetImplementation()
```

Границы Ctags · строки 602–605

```
604 Возвращает *reinterpret_cast<TImplementation*>(this)
```

<a id="sym-1253538"></a>

## TTypeBitSetBase::GetImplementation

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 611 · function

```
const TImplementation & TTypeBitSetBase::GetImplementation() const
```

Границы Ctags · строки 611–614

```
613 Возвращает *reinterpret_cast<const TImplementation*>(this)
```

<a id="sym-1253539"></a>

## TTypeBitSetBase::GetBaseUStruct

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 620 · function

```
const UStruct * TTypeBitSetBase::GetBaseUStruct()
```

AST · строки 620–631

```
622 Если (bTestInheritanceAtRuntime)
624   Объявляет — static const UStruct* Instance = UE::StructUtils::GetAsUStruct<FBaseStruct>();
625   Возвращает Instance
627 Иначе
629   Возвращает nullptr
```

<a id="sym-1253540"></a>

## TTypeBitSetBase::SetAll

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 637 · function

```
void TTypeBitSetBase::SetAll(const bool bValue=true)
```

AST · строки 637–640

```
639 Вызывает StructTypesBitArray.SetAll(bValue, GetImplementation().GetStructTracker().Num())
```

<a id="sym-1253541"></a>

## TTypeBitSetBase::Add

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 646 · function

```
void TTypeBitSetBase::Add(TNotNull<const TUStructType * > InStructType)
```

AST · строки 646–660

```
648 Если (bTestInheritanceAtRuntime)
650   Если (UNLIKELY(!ensureMsgf(InStructType->IsChildOf(GetBaseUStruct()), TEXT("Registering '%s' with FStructTracker while it doesn't derive from the expected struct type %s"), *InStructType->GetPathName(), *GetBaseUStruct()->GetName())))
654     Завершает вызов без значения
658 Объявляет — const int32 StructTypeIndex = GetImplementation().GetStructTracker().FindOrAddStructTypeIndex(InStructType);
659 Вызывает StructTypesBitArray.AddAtIndex(StructTypeIndex)
```

<a id="sym-1253542"></a>

## TTypeBitSetBase::Add

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 663 · function

```
void TTypeBitSetBase::Add(const TUStructType & InStructType)
```

Передаёт управление Add с аргументами &InStructType. Сам вызов записан как отдельная инструкция.

AST · строки 663–666

```
665 Вызывает Add(&InStructType)
```

<a id="sym-1253543"></a>

## TTypeBitSetBase::AddAtIndex

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 669 · function

```
void TTypeBitSetBase::AddAtIndex(const int32 StructTypeIndex)
```

Передаёт управление StructTypesBitArray.AddAtIndex с аргументами StructTypeIndex. Сам вызов записан как отдельная инструкция.

AST · строки 669–672

```
671 Вызывает StructTypesBitArray.AddAtIndex(StructTypeIndex)
```

<a id="sym-1253544"></a>

## TTypeBitSetBase::Remove

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 678 · function

```
void TTypeBitSetBase::Remove(TNotNull<const TUStructType * > InStructType)
```

AST · строки 678–692

```
680 Если (bTestInheritanceAtRuntime)
682   Если (UNLIKELY(!ensureMsgf(InStructType->IsChildOf(GetBaseUStruct()), TEXT("Registering '%s' with FStructTracker while it doesn't derive from the expected struct type %s"), *InStructType->GetPathName(), *GetBaseUStruct()->GetName())))
686     Завершает вызов без значения
690 Объявляет — const int32 StructTypeIndex = GetImplementation().GetStructTracker().FindOrAddStructTypeIndex(InStructType);
691 Вызывает StructTypesBitArray.RemoveAtIndex(StructTypeIndex)
```

<a id="sym-1253545"></a>

## TTypeBitSetBase::Remove

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 695 · function

```
void TTypeBitSetBase::Remove(const TUStructType & InStructType)
```

Передаёт управление Remove с аргументами &InStructType. Сам вызов записан как отдельная инструкция.

AST · строки 695–698

```
697 Вызывает Remove(&InStructType)
```

<a id="sym-1253546"></a>

## TTypeBitSetBase::RemoveAtIndex

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 701 · function

```
void TTypeBitSetBase::RemoveAtIndex(const int32 StructTypeIndex)
```

Передаёт управление StructTypesBitArray.RemoveAtIndex с аргументами StructTypeIndex. Сам вызов записан как отдельная инструкция.

AST · строки 701–704

```
703 Вызывает StructTypesBitArray.RemoveAtIndex(StructTypeIndex)
```

<a id="sym-1253547"></a>

## TTypeBitSetBase::Reset

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 709 · function

```
void TTypeBitSetBase::Reset()
```

Передаёт управление StructTypesBitArray.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 709–712

```
711 Вызывает StructTypesBitArray.Reset()
```

<a id="sym-1253548"></a>

## TTypeBitSetBase::Contains

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 719 · function

```
bool TTypeBitSetBase::Contains(TNotNull<const TUStructType * > InStructType) const
```

AST · строки 719–733

```
721 Если (bTestInheritanceAtRuntime)
723   Если (UNLIKELY(!ensureMsgf(InStructType->IsChildOf(GetBaseUStruct()), TEXT("Registering '%s' with FStructTracker while it doesn't derive from the expected struct type %s"), *InStructType->GetPathName(), *GetBaseUStruct()->GetName())))
727     Возвращает false
731 Объявляет — const int32 StructTypeIndex = GetImplementation().GetStructTracker().FindStructTypeIndex(InStructType);
732 Возвращает StructTypeIndex != INDEX_NONE && StructTypesBitArray.Contains(StructTypeIndex)
```

<a id="sym-1253549"></a>

## TTypeBitSetBase::Contains

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 736 · function

```
void TTypeBitSetBase::Contains(const TUStructType & InStructType)
```

Передаёт управление Contains с аргументами &InStructType. Сам вызов записан как отдельная инструкция.

AST · строки 736–739

```
738 Вызывает Contains(&InStructType)
```

<a id="sym-1253550"></a>

## TTypeBitSetBase::operator &

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 746 · function

```
UE_FORCEINLINE_HINT TImplementation TTypeBitSetBase::operator &(const TImplementation & Other) const
```

Возвращает результат TImplementation с аргументами StructTypesBitArray & Other.StructTypesBitArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 746–749

```
748 Возвращает TImplementation(StructTypesBitArray & Other.StructTypesBitArray)
```

<a id="sym-1253551"></a>

## TTypeBitSetBase::operator |

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 756 · function

```
UE_FORCEINLINE_HINT TImplementation TTypeBitSetBase::operator |(const TImplementation & Other) const
```

Возвращает результат TImplementation с аргументами StructTypesBitArray | Other.StructTypesBitArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 756–759

```
758 Возвращает TImplementation(StructTypesBitArray | Other.StructTypesBitArray)
```

<a id="sym-1253552"></a>

## TTypeBitSetBase::AndNot

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 765 · function

```
UE_FORCEINLINE_HINT TImplementation TTypeBitSetBase::AndNot(const TImplementation & Other) const
```

AST · строки 765–768

```
767 Возвращает TImplementation(StructTypesBitArray.AndNot(Other.StructTypesBitArray))
```

<a id="sym-1253553"></a>

## TTypeBitSetBase::GetOverlap

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 770 · function

```
UE_FORCEINLINE_HINT TImplementation TTypeBitSetBase::GetOverlap(const TImplementation & Other) const
```

AST · строки 770–773

```
772 Возвращает GetImplementation() & Other
```

<a id="sym-1253554"></a>

## TTypeBitSetBase::IsEquivalent

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 781 · function

```
UE_FORCEINLINE_HINT bool TTypeBitSetBase::IsEquivalent(const TImplementation & Other) const
```

Возвращает результат StructTypesBitArray.CompareSetBits с аргументами Other.StructTypesBitArray, /*bMissingBitValue=*/false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 781–784

```
783 Возвращает StructTypesBitArray.CompareSetBits(Other.StructTypesBitArray, /*bMissingBitValue=*/false)
```

<a id="sym-1253555"></a>

## TTypeBitSetBase::IsEquivalentFiltered

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 786 · function

```
bool TTypeBitSetBase::IsEquivalentFiltered(const TImplementation & Other,const TImplementation & Filter) const
```

AST · строки 786–813

```
788 Объявляет — constexpr uint32 MissingBitsFill = 0;
790 Объявляет — FBitArrayBase::FConstWordIterator ThisIterator(StructTypesBitArray);
791 Объявляет — FBitArrayBase::FConstWordIterator OtherIterator(Other.StructTypesBitArray);
792 Объявляет — FBitArrayBase::FConstWordIterator FilterIterator(Filter.StructTypesBitArray);
794 Вызывает ThisIterator.FillMissingBits(MissingBitsFill)
795 Вызывает OtherIterator.FillMissingBits(MissingBitsFill)
796 Вызывает FilterIterator.FillMissingBits(MissingBitsFill)
798 Цикл с условием — while (FilterIterator && (ThisIterator || OtherIterator))
800   Объявляет — const uint32 A = ThisIterator ? (ThisIterator.GetWord() & FilterIterator.GetWord()) : MissingBitsFill;
801   Объявляет — const uint32 B = OtherIterator ? (OtherIterator.GetWord() & FilterIterator.GetWord()) : MissingBitsFill;
802   Если (A != B)
804     Возвращает false
807   Операция — ++ThisIterator
808   Операция — ++OtherIterator
809   Операция — ++FilterIterator
812 Возвращает true
```

<a id="sym-1253556"></a>

## TTypeBitSetBase::HasAll

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 815 · function

```
UE_FORCEINLINE_HINT bool TTypeBitSetBase::HasAll(const TImplementation & Other) const
```

Возвращает результат StructTypesBitArray.HasAll с аргументами Other.StructTypesBitArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 815–818

```
817 Возвращает StructTypesBitArray.HasAll(Other.StructTypesBitArray)
```

<a id="sym-1253557"></a>

## TTypeBitSetBase::HasAny

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 820 · function

```
UE_FORCEINLINE_HINT bool TTypeBitSetBase::HasAny(const TImplementation & Other) const
```

Возвращает результат StructTypesBitArray.HasAny с аргументами Other.StructTypesBitArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 820–823

```
822 Возвращает StructTypesBitArray.HasAny(Other.StructTypesBitArray)
```

<a id="sym-1253558"></a>

## TTypeBitSetBase::HasNone

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 825 · function

```
UE_FORCEINLINE_HINT bool TTypeBitSetBase::HasNone(const TImplementation & Other) const
```

AST · строки 825–828

```
827 Возвращает !StructTypesBitArray.HasAny(Other.StructTypesBitArray)
```

<a id="sym-1253559"></a>

## TTypeBitSetBase::IsEmpty

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 834 · function

```
bool TTypeBitSetBase::IsEmpty() const
```

Возвращает результат StructTypesBitArray.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 834–837

```
836 Возвращает StructTypesBitArray.IsEmpty()
```

<a id="sym-1253560"></a>

## TTypeBitSetBase::IsBitSet

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 844 · function

```
UE_FORCEINLINE_HINT bool TTypeBitSetBase::IsBitSet(const int32 BitIndex) const
```

Возвращает результат StructTypesBitArray.Contains с аргументами BitIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 844–847

```
846 Возвращает StructTypesBitArray.Contains(BitIndex)
```

<a id="sym-1253561"></a>

## TTypeBitSetBase::operator +=

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 853 · function

```
TTypeBitSetBase & TTypeBitSetBase::operator +=(const TImplementation & Other)
```

Границы Ctags · строки 853–857

```
855 Обновляет StructTypesBitArray операцией += с Other.StructTypesBitArray
856 Возвращает *this
```

<a id="sym-1253562"></a>

## TTypeBitSetBase::operator -=

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 863 · function

```
UE_FORCEINLINE_HINT TTypeBitSetBase & TTypeBitSetBase::operator -=(const TImplementation & Other)
```

Границы Ctags · строки 863–867

```
865 Обновляет StructTypesBitArray операцией -= с Other.StructTypesBitArray
866 Возвращает *this
```

<a id="sym-1253563"></a>

## TTypeBitSetBase::operator +

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 874 · function

```
TImplementation TTypeBitSetBase::operator +(TNotNull<const TUStructType * > NewElement) const
```

AST · строки 874–879

```
876 Объявляет — TImplementation Result = GetImplementation();
877 Вызывает Result.Add(NewElement)
878 Возвращает MoveTemp(Result)
```

<a id="sym-1253564"></a>

## TTypeBitSetBase::operator +

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 882 · function

```
TImplementation TTypeBitSetBase::operator +(const TUStructType & NewElement) const
```

AST · строки 882–885

```
884 Возвращает operator+(&NewElement)
```

<a id="sym-1253565"></a>

## TTypeBitSetBase::operator -

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 892 · function

```
TImplementation TTypeBitSetBase::operator -(TNotNull<const TUStructType * > NewElement) const
```

AST · строки 892–897

```
894 Объявляет — TImplementation Result = GetImplementation();
895 Вызывает Result.Remove(NewElement)
896 Возвращает MoveTemp(Result)
```

<a id="sym-1253566"></a>

## TTypeBitSetBase::operator -

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 900 · function

```
TImplementation TTypeBitSetBase::operator -(const TUStructType & NewElement) const
```

AST · строки 900–903

```
902 Возвращает operator-(&NewElement)
```

<a id="sym-1253567"></a>

## TTypeBitSetBase::CountStoredTypes

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 909 · function

```
int32 TTypeBitSetBase::CountStoredTypes() const
```

Возвращает результат StructTypesBitArray.CountSetBits без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 909–912

```
911 Возвращает StructTypesBitArray.CountSetBits()
```

<a id="sym-1253568"></a>

## TTypeBitSetBase::ExportTypes

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 921 · function

```
void TTypeBitSetBase::ExportTypes(TArray<const TOutStructType *,Allocator> & OutTypes) const
```

AST · строки 921–932

```
923 Объявляет — FBitArrayBase::FConstIterator It(StructTypesBitArray);
924 Цикл с условием — while (It)
926   Если (It.GetValue())
928     Вызывает OutTypes.Add(Cast<TOutStructType>(GetImplementation().GetStructTracker().GetStructType(It.GetIndex())))
930   Операция — ++It
```

<a id="sym-1253569"></a>

## TTypeBitSetBase::DebugGetStringDesc

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 938 · function

```
void TTypeBitSetBase::DebugGetStringDesc(FOutputDevice & Ar) const
```

AST · строки 938–947

```
940 Цикл — for (int32 Index = 0; Index < StructTypesBitArray.Num(); ++Index)
942   Если (StructTypesBitArray[Index])
944     Вызывает Ar.Logf(TEXT("%s, "), *GetImplementation().GetStructTracker().DebugGetStructTypeName(Index).ToString())
```

<a id="sym-1253570"></a>

## TTypeBitSetBase::DebugGetIndividualNames

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 953 · function

```
void TTypeBitSetBase::DebugGetIndividualNames(TArray<FName> & OutFNames) const
```

AST · строки 953–962

```
955 Цикл — for (int32 Index = 0; Index < StructTypesBitArray.Num(); ++Index)
957   Если (StructTypesBitArray[Index])
959     Вызывает OutFNames.Add(GetImplementation().GetStructTracker().DebugGetStructTypeName(Index))
```

<a id="sym-1253571"></a>

## TTypeBitSetBase::GetAllocatedSize

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 969 · function

```
SIZE_T TTypeBitSetBase::GetAllocatedSize() const
```

Возвращает результат StructTypesBitArray.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 969–972

```
971 Возвращает StructTypesBitArray.GetAllocatedSize()
```

<a id="sym-1253572"></a>

## TTypeBitSetBase::TTypeBitSetBase

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 978 · prototype

```
TTypeBitSetBase::TTypeBitSetBase()
```

Явное объявление · строки 978–978

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1253573"></a>

## TTypeBitSetBase::TTypeBitSetBase

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 984 · function

```
TTypeBitSetBase::TTypeBitSetBase(const FContainer & InContainer)
```

AST · строки 984–987

```
985 Инициализирует — : StructTypesBitArray(InContainer)
986 Пустое тело функции.
```

<a id="sym-1253574"></a>

## TTypeBitSetBase::TTypeBitSetBase

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 989 · function

```
TTypeBitSetBase::TTypeBitSetBase(FBitArrayBase && InContainer)
```

AST · строки 989–992

```
990 Инициализирует — : StructTypesBitArray(MoveTemp(InContainer))
991 Пустое тело функции.
```

<a id="sym-1253575"></a>

## TTypeBitSetBase::DebugGetStructTypesBitArray

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 996 · function

```
const FBitArrayBase & TTypeBitSetBase::DebugGetStructTypesBitArray() const
```

Границы Ctags · строки 996–996

```
996 Возвращает StructTypesBitArray
```

<a id="sym-1253576"></a>

## TTypeBitSetBase::DebugGetMutableStructTypesBitArray

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 997 · function

```
FBitArrayBase & TTypeBitSetBase::DebugGetMutableStructTypesBitArray()
```

Границы Ctags · строки 997–997

```
997 Возвращает StructTypesBitArray
```

<a id="sym-1253577"></a>

## TStructTypeBitSet::TStructTypeBitSet

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 1052 · prototype

```
TStructTypeBitSet::TStructTypeBitSet()
```

Явное объявление · строки 1052–1052

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1253578"></a>

## TStructTypeBitSet::TStructTypeBitSet

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 1053 · prototype

```
TStructTypeBitSet::TStructTypeBitSet(const TStructTypeBitSet &)
```

Явное объявление · строки 1053–1053

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1253579"></a>

## TStructTypeBitSet::TStructTypeBitSet

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 1054 · prototype

```
TStructTypeBitSet::TStructTypeBitSet(TStructTypeBitSet &&)
```

Явное объявление · строки 1054–1054

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1253580"></a>

## TStructTypeBitSet::operator =

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 1055 · prototype

```
TStructTypeBitSet & TStructTypeBitSet::operator =(const TStructTypeBitSet &)
```

Явное объявление · строки 1055–1055

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1253581"></a>

## TStructTypeBitSet::operator =

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 1056 · prototype

```
TStructTypeBitSet & TStructTypeBitSet::operator =(TStructTypeBitSet &&)
```

Явное объявление · строки 1056–1056

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1253582"></a>

## TStructTypeBitSet::TStructTypeBitSet

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 1062 · function

```
TStructTypeBitSet::TStructTypeBitSet(TNotNull<const TUStructType * > StructType)
```

Передаёт управление Add с аргументами StructType. Сам вызов записан как отдельная инструкция.

AST · строки 1062–1065

```
1064 Вызывает Add(StructType)
```

<a id="sym-1253583"></a>

## TStructTypeBitSet::TStructTypeBitSet

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 1068 · function

```
TStructTypeBitSet::TStructTypeBitSet(const TUStructType & StructType)
```

AST · строки 1068–1071

```
1069 Инициализирует — : TStructTypeBitSet(&StructType)
1070 Пустое тело функции.
```

<a id="sym-1253584"></a>

## TStructTypeBitSet::TStructTypeBitSet

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 1077 · function

```
TStructTypeBitSet::TStructTypeBitSet(std::initializer_list<const TUStructType * > InitList)
```

AST · строки 1077–1087

```
1080 Перебор — for (const TUStructType* StructType : InitList)
1082   Если (StructType)
1084     Вызывает Add(StructType)
```

<a id="sym-1253585"></a>

## TStructTypeBitSet::TStructTypeBitSet

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 1093 · function

```
TStructTypeBitSet::TStructTypeBitSet(TConstArrayView<const TUStructType * > InitList)
```

AST · строки 1093–1102

```
1095 Перебор — for (const TUStructType* StructType : InitList)
1097   Если (StructType)
1099     Вызывает Add(StructType)
```

<a id="sym-1253586"></a>

## TStructTypeBitSet::TStructTypeBitSet

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 1110 · function

```
TStructTypeBitSet::TStructTypeBitSet(TConstArrayView<FInstancedStruct> InitList)
```

AST · строки 1110–1119

```
1112 Перебор — for (const FInstancedStruct& StructInstance : InitList)
1114   Если (StructInstance.GetScriptStruct())
1116     Вызывает Add(StructInstance.GetScriptStruct())
```

<a id="sym-1253587"></a>

## TStructTypeBitSet::TStructTypeBitSet

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 1127 · function

```
TStructTypeBitSet::TStructTypeBitSet(FBitArrayBase && Source)
```

AST · строки 1127–1130

```
1128 Инициализирует — : Super(MoveTemp(Source))
1129 Пустое тело функции.
```

<a id="sym-1253588"></a>

## TStructTypeBitSet::TStructTypeBitSet

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 1132 · function

```
TStructTypeBitSet::TStructTypeBitSet(const FBitArrayBase & Source)
```

Выполняет присваивание StructTypesBitArray из Source. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1132–1135

```
1134 Записывает в StructTypesBitArray значение Source
```

<a id="sym-1253589"></a>

## TStructTypeBitSet::TStructTypeBitSet

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 1138 · function

```
TStructTypeBitSet::TStructTypeBitSet(const int32 BitToSet)
```

Передаёт управление StructTypesBitArray.AddAtIndex с аргументами BitToSet. Сам вызов записан как отдельная инструкция.

AST · строки 1138–1141

```
1140 Вызывает StructTypesBitArray.AddAtIndex(BitToSet)
```

<a id="sym-1253590"></a>

## TStructTypeBitSet::GetStructTracker

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 1147 · function

```
FStructTracker & TStructTypeBitSet::GetStructTracker()
```

Границы Ctags · строки 1147–1150

```
1149 Возвращает TStructTrackerWrapper::StructTracker
```

<a id="sym-1253591"></a>

## TStructTypeBitSet::GetStructTracker

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 1156 · function

```
const FStructTracker & TStructTypeBitSet::GetStructTracker() const
```

Границы Ctags · строки 1156–1159

```
1158 Возвращает TStructTrackerWrapper::StructTracker
```

<a id="sym-1253592"></a>

## TStructTypeBitSet::GetTypeIndex

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 1166 · function

```
int32 TStructTypeBitSet::GetTypeIndex(TNotNull<const TUStructType * > InStructType)
```

AST · строки 1166–1176

```
1169 Ветка препроцессора — #if WITH_STRUCTUTILS_DEBUG
1170   Вызывает ensureMsgf(InStructType->IsChildOf(GetBaseUStruct()) , TEXT("Creating index for '%s' while it doesn't derive from the expected struct type %s") , *InStructType->GetPathName(), *GetBaseUStruct()->GetName())
1175 Возвращает TStructTrackerWrapper::StructTracker.FindOrAddStructTypeIndex(InStructType)
```

<a id="sym-1253593"></a>

## TStructTypeBitSet::GetTypeIndex

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 1179 · function

```
int32 TStructTypeBitSet::GetTypeIndex(const TUStructType & InStructType)
```

Возвращает результат GetTypeIndex с аргументами &InStructType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1179–1182

```
1181 Возвращает GetTypeIndex(&InStructType)
```

<a id="sym-1253594"></a>

## TStructTypeBitSet::GetTypeIndex

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 1191 · function

```
int32 TStructTypeBitSet::GetTypeIndex()
```

AST · строки 1191–1196

```
1193 Операция — static_assert(TIsDerivedFrom<T, TBaseStruct>::IsDerived, "Given struct type doesn't match the expected base struct type.");
1194 Объявляет — static const int32 TypeIndex = GetTypeIndex(UE::StructUtils::GetAsUStruct<T>());
1195 Возвращает TypeIndex
```

<a id="sym-1253595"></a>

## TStructTypeBitSet::GetTypeBitSet

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 1204 · function

```
const TStructTypeBitSet & TStructTypeBitSet::GetTypeBitSet()
```

Границы Ctags · строки 1204–1209

```
1206 Операция — static_assert(TIsDerivedFrom<T, TBaseStruct>::IsDerived, "Given struct type doesn't match the expected base struct type.");
1207 Объявляет — static const TStructTypeBitSet TypeBitSet(GetTypeIndex<T>());
1208 Возвращает TypeBitSet
```

<a id="sym-1253596"></a>

## TStructTypeBitSet::GetTypeAtIndex

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 1216 · function

```
const TUStructType * TStructTypeBitSet::GetTypeAtIndex(const int32 Index)
```

AST · строки 1216–1219

```
1218 Возвращает Cast<const TUStructType>(TStructTrackerWrapper::StructTracker.GetStructType(Index))
```

<a id="sym-1253597"></a>

## TStructTypeBitSet::Add

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 1226 · function

```
void TStructTypeBitSet::Add()
```

AST · строки 1226–1231

```
1228 Операция — static_assert(TIsDerivedFrom<T, TBaseStruct>::IsDerived, "Given struct type doesn't match the expected base struct type.");
1229 Объявляет — const int32 StructTypeIndex = GetTypeIndex<T>();
1230 Вызывает StructTypesBitArray.AddAtIndex(StructTypeIndex)
```

<a id="sym-1253598"></a>

## TStructTypeBitSet::Remove

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 1238 · function

```
void TStructTypeBitSet::Remove()
```

AST · строки 1238–1243

```
1240 Операция — static_assert(TIsDerivedFrom<T, TBaseStruct>::IsDerived, "Given struct type doesn't match the expected base struct type.");
1241 Объявляет — const int32 StructTypeIndex = GetTypeIndex<T>();
1242 Вызывает StructTypesBitArray.RemoveAtIndex(StructTypeIndex)
```

<a id="sym-1253599"></a>

## TStructTypeBitSet::Remove

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 1249 · function

```
UE_FORCEINLINE_HINT void TStructTypeBitSet::Remove(const TStructTypeBitSet & Other)
```

AST · строки 1249–1252

```
1251 Обновляет StructTypesBitArray операцией -= с Other.StructTypesBitArray
```

<a id="sym-1253600"></a>

## TStructTypeBitSet::Contains

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 1260 · function

```
bool TStructTypeBitSet::Contains() const
```

AST · строки 1260–1265

```
1262 Операция — static_assert(TIsDerivedFrom<T, TBaseStruct>::IsDerived, "Given struct type doesn't match the expected base struct type.");
1263 Объявляет — const int32 StructTypeIndex = GetTypeIndex<T>();
1264 Возвращает StructTypesBitArray.Contains(StructTypeIndex)
```

<a id="sym-1253601"></a>

## TStructTypeBitSet::operator +

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 1272 · function

```
TStructTypeBitSet TStructTypeBitSet::operator +(const TStructTypeBitSet & Other) const
```

AST · строки 1272–1275

```
1274 Возвращает (*this) | Other
```

<a id="sym-1253602"></a>

## TStructTypeBitSet::GetMaxNum

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 1281 · function

```
int32 TStructTypeBitSet::GetMaxNum()
```

Возвращает результат TStructTrackerWrapper::StructTracker.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1281–1284

```
1283 Возвращает TStructTrackerWrapper::StructTracker.Num()
```

<a id="sym-1253603"></a>

## TStructTypeBitSet::operator ==

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 1291 · function

```
UE_FORCEINLINE_HINT bool TStructTypeBitSet::operator ==(const TStructTypeBitSet & Other) const
```

Результат определяет оператор == для левого операнда Super::StructTypesBitArray и правого операнда Other.StructTypesBitArray.

AST · строки 1291–1294

```
1293 Возвращает Super::StructTypesBitArray == Other.StructTypesBitArray
```

<a id="sym-1253604"></a>

## TStructTypeBitSet::operator !=

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 1301 · function

```
UE_FORCEINLINE_HINT bool TStructTypeBitSet::operator !=(const TStructTypeBitSet & Other) const
```

AST · строки 1301–1304

```
1303 Возвращает !(*this == Other)
```

<a id="sym-1253605"></a>

## TStructTypeBitSet::operator -

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 1311 · function

```
TStructTypeBitSet TStructTypeBitSet::operator -(const TStructTypeBitSet & Other) const
```

AST · строки 1311–1316

```
1313 Объявляет — TStructTypeBitSet Result = *this;
1314 Обновляет Result операцией -= с Other
1315 Возвращает MoveTemp(Result)
```

<a id="sym-1253606"></a>

## TStructTypeBitSet::ExportTypes

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 1326 · function

```
void TStructTypeBitSet::ExportTypes(TFunctionRef<bool (const TUStructType *)> Callback) const
```

AST · строки 1326–1338

```
1328 Объявляет — FBitArrayBase::FConstIterator It(Super::StructTypesBitArray);
1329 Объявляет — bool bKeepGoing = true;
1330 Цикл с условием — while (bKeepGoing && It)
1332   Если (It.GetValue())
1334     Записывает в bKeepGoing значение Callback(GetTypeAtIndex(It.GetIndex()))
1336   Операция — ++It
```

<a id="sym-1253607"></a>

## TStructTypeBitSet::DebugGetStringDesc

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 1346 · function

```
FString TStructTypeBitSet::DebugGetStringDesc() const
```

AST · строки 1346–1351

```
1348 Объявляет — FStringOutputDevice Ar;
1349 Вызывает DebugGetStringDesc(Ar)
1350 Возвращает static_cast<FString>(Ar)
```

<a id="sym-1253608"></a>

## TStructTypeBitSet::DebugGetStringDesc

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 1357 · function

```
FString TStructTypeBitSet::DebugGetStringDesc() const
```

Возвращает результат TEXT с аргументами "DEBUG INFO COMPILED OUT". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1357–1360

```
1359 Возвращает TEXT("DEBUG INFO COMPILED OUT")
```

<a id="sym-1253609"></a>

## TStructTypeBitSet::DebugGetStructTypeName

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 1369 · function

```
FName TStructTypeBitSet::DebugGetStructTypeName(const int32 StructTypeIndex)
```

Возвращает результат TStructTrackerWrapper::StructTracker.DebugGetStructTypeName с аргументами StructTypeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1369–1372

```
1371 Возвращает TStructTrackerWrapper::StructTracker.DebugGetStructTypeName(StructTypeIndex)
```

<a id="sym-1253610"></a>

## TStructTypeBitSet::DebugGetAllStructTypes

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 1378 · function

```
TConstArrayView<TWeakObjectPtr<const TUStructType>> TStructTypeBitSet::DebugGetAllStructTypes()
```

AST · строки 1378–1381

```
1380 Возвращает TStructTrackerWrapper::StructTracker.template DebugGetAllStructTypes<TUStructType>()
```

<a id="sym-1253611"></a>

## TStructTypeBitSet::DebugResetStructTypeMappingInfo

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 1388 · function

```
void TStructTypeBitSet::DebugResetStructTypeMappingInfo()
```

Передаёт управление TStructTrackerWrapper::StructTracker.DebugResetStructTypeMappingInfo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1388–1391

```
1390 Вызывает TStructTrackerWrapper::StructTracker.DebugResetStructTypeMappingInfo()
```

<a id="sym-1253612"></a>

## TStructTypeBitSet::DebugFindTypeByPartialName

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 1393 · function

```
const TUStructType * TStructTypeBitSet::DebugFindTypeByPartialName(const FString & PartialName)
```

AST · строки 1393–1396

```
1395 Возвращает reinterpret_cast<const TUStructType*>(TStructTrackerWrapper::StructTracker.DebugFindTypeByPartialName(PartialName))
```

<a id="sym-1253613"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 1405 · function

```
uint32 GetTypeHash(const TStructTypeBitSet & Instance)
```

AST · строки 1405–1410

```
1407 Объявляет — const uint32 StoredTypeHash = PointerHash(GetBaseUStruct());
1408 Объявляет — const uint32 BitArrayHash = GetTypeHash(Instance.StructTypesBitArray);
1409 Возвращает HashCombine(StoredTypeHash, BitArrayHash)
```

<a id="sym-1253614"></a>

## TStructTypeBitSet::Serialize

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 1416 · function

```
void TStructTypeBitSet::Serialize(FArchive & Ar)
```

Передаёт управление TStructTrackerWrapper::StructTracker.Serialize с аргументами Ar, Super::StructTypesBitArray. Сам вызов записан как отдельная инструкция.

AST · строки 1416–1419

```
1418 Вызывает TStructTrackerWrapper::StructTracker.Serialize(Ar, Super::StructTypesBitArray)
```

<a id="sym-1253615"></a>

## operator <<

Source/Runtime/CoreUObject/Public/StructUtils/StructTypeBitSet.h, строка 1427 · function

```
FArchive & operator <<(FArchive & Ar,TStructTypeBitSet & Instance)
```

Границы Ctags · строки 1427–1431

```
1429 Вызывает Instance.Serialize(Ar)
1430 Возвращает Ar
```

<a id="sym-1253616"></a>

## UE::StructUtils::CheckStructType

Source/Runtime/CoreUObject/Public/StructUtils/StructUtils.h, строка 18 · function

```
void UE::StructUtils::CheckStructType()
```

AST · строки 18–25

```
20 Операция — static_assert(!TIsDerivedFrom<T, struct FInstancedStruct>::IsDerived && !TIsDerivedFrom<T, struct FStructView>::IsDerived && !TIsDerivedFrom<T, struct FConstStructView>::IsDerived && !TIsDerivedFrom<T, struct FSharedStruct>::IsDerived && !TIsDerivedFrom<T, struct FConstSharedStruct>::IsDerived, "It does not make sense to create wrapper over these types.");
```

<a id="sym-1253617"></a>

## UE::StructUtils::CheckWrapperType

Source/Runtime/CoreUObject/Public/StructUtils/StructUtils.h, строка 28 · function

```
void UE::StructUtils::CheckWrapperType()
```

AST · строки 28–35

```
30 Операция — static_assert(TIsDerivedFrom<T, struct FInstancedStruct>::IsDerived || TIsDerivedFrom<T, struct FStructView>::IsDerived || TIsDerivedFrom<T, struct FConstStructView>::IsDerived || TIsDerivedFrom<T, struct FSharedStruct>::IsDerived || TIsDerivedFrom<T, struct FConstSharedStruct>::IsDerived, "This function is meant to compare contents of wrapped structs.");
```

<a id="sym-1253618"></a>

## UE::StructUtils::GetStructRef

Source/Runtime/CoreUObject/Public/StructUtils/StructUtils.h, строка 39 · function

```
T & UE::StructUtils::GetStructRef(const UScriptStruct * ScriptStruct,void * StructMemory)
```

Границы Ctags · строки 39–48

```
41 Вызывает check(StructMemory != nullptr)
42 Вызывает check(ScriptStruct != nullptr)
43 Вызывает checkf(ScriptStruct == TBaseStructure<T>::Get() || ScriptStruct->IsChildOf(TBaseStructure<T>::Get()), TEXT("Incompatible struct types: Cannot cast '%s' to '%s'"), *ScriptStruct->GetPathName(), *TBaseStructure<T>::Get()->GetPathName())
47 Возвращает *((T*)StructMemory)
```

<a id="sym-1253619"></a>

## UE::StructUtils::GetStructPtr

Source/Runtime/CoreUObject/Public/StructUtils/StructUtils.h, строка 52 · function

```
T * UE::StructUtils::GetStructPtr(const UScriptStruct * ScriptStruct,void * StructMemory)
```

AST · строки 52–62

```
54 Если (StructMemory != nullptr && ScriptStruct && (ScriptStruct == TBaseStructure<T>::Get() || ScriptStruct->IsChildOf(TBaseStructure<T>::Get())))
59   Возвращает ((T*)StructMemory)
61 Возвращает nullptr
```

<a id="sym-1253620"></a>

## UE::StructUtils::GetStructPtr

Source/Runtime/CoreUObject/Public/StructUtils/StructUtils.h, строка 66 · function

```
T * UE::StructUtils::GetStructPtr(const UScriptStruct * ScriptStruct,void * StructMemory)
```

AST · строки 66–89

```
68 Если (std::is_same_v<BaseStructT, std::decay_t<T>>)
70   Ветка препроцессора — #if WITH_EDITOR || !UE_BUILD_SHIPPING
71     Если (StructMemory && ScriptStruct)
74       Если (ensureAlwaysMsgf(ScriptStruct == TBaseStructure<T>::Get() || ScriptStruct->IsChildOf(TBaseStructure<T>::Get()), TEXT("Incompatible struct types: Cannot cast '%s' to '%s'. Falling back to return nullptr, but this may crash in shipping!"), *ScriptStruct->GetPathName(), *TBaseStructure<T>::Get()->GetPathName()))
77         Возвращает ((T*)StructMemory)
80     Возвращает nullptr
81     Ветка препроцессора — #else
82       Возвращает ((T*)StructMemory)
85 Иначе
87   Возвращает GetStructPtr<T>(ScriptStruct, StructMemory)
```

<a id="sym-1253621"></a>

## UE::StructUtils::GetStructRef

Source/Runtime/CoreUObject/Public/StructUtils/StructUtils.h, строка 93 · function

```
const T & UE::StructUtils::GetStructRef(const UScriptStruct * ScriptStruct,const void * StructMemory)
```

Границы Ctags · строки 93–96

```
95 Возвращает GetStructRef<T>(ScriptStruct, const_cast<void*>(StructMemory))
```

<a id="sym-1253622"></a>

## UE::StructUtils::GetStructPtr

Source/Runtime/CoreUObject/Public/StructUtils/StructUtils.h, строка 100 · function

```
const T * UE::StructUtils::GetStructPtr(const UScriptStruct * ScriptStruct,const void * StructMemory)
```

AST · строки 100–103

```
102 Возвращает GetStructPtr<T>(ScriptStruct, const_cast<void*>(StructMemory))
```

<a id="sym-1253623"></a>

## UE::StructUtils::GetStructPtr

Source/Runtime/CoreUObject/Public/StructUtils/StructUtils.h, строка 107 · function

```
const T * UE::StructUtils::GetStructPtr(const UScriptStruct * ScriptStruct,const void * StructMemory)
```

AST · строки 107–110

```
109 Возвращает GetStructPtr<T, BaseStructT>(ScriptStruct, const_cast<void*>(StructMemory))
```

<a id="sym-1253624"></a>

## UE::StructUtils::CalcMidIndexAndCount

Source/Runtime/CoreUObject/Public/StructUtils/StructUtils.h, строка 116 · function

```
void UE::StructUtils::CalcMidIndexAndCount(int32 ArrayNum,int32 & InOutIndex,int32 & InOutCount)
```

AST · строки 116–128

```
119 Объявляет — const int32 NegativeIndexOffset = (InOutIndex < 0) ? InOutIndex : 0;
120 Обновляет InOutCount операцией += с NegativeIndexOffset
121 Обновляет InOutIndex операцией -= с NegativeIndexOffset
124 Записывает в InOutIndex значение (InOutIndex > ArrayNum) ? ArrayNum : InOutIndex
127 Записывает в InOutCount значение FMath::Clamp(InOutCount, 0, (ArrayNum - InOutIndex))
```

<a id="sym-1253625"></a>

## UE::StructUtils::AppendPropertyDescs

Source/Runtime/CoreUObject/Public/StructUtils/StructUtils.h, строка 130 · prototype

```
void UE::StructUtils::AppendPropertyDescs(FXxHash64Builder & HashBuilder,const FPropertyBagPropertyDesc & Desc)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242021)

<a id="sym-1253626"></a>

## UE::StructUtils::CalcPropertyDescArrayHash

Source/Runtime/CoreUObject/Public/StructUtils/StructUtils.h, строка 132 · prototype

```
uint64 UE::StructUtils::CalcPropertyDescArrayHash(const TConstArrayView<FPropertyBagPropertyDesc> Descs)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242022)

<a id="sym-1253627"></a>

## UE::StructUtils::GetPropertyValueAsInt64

Source/Runtime/CoreUObject/Public/StructUtils/StructUtils.h, строка 138 · prototype

```
TValueOrError<int64,void> UE::StructUtils::GetPropertyValueAsInt64(TNotNull<const FProperty * > InProperty,TNotNull<const void * > Address)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242023)

Комментарий исходника

```
Return the numerical value (not in container).
Works with property of type: bool, int8, uint8, int16, uint16, int32, uint32, int64, uint64, float, double, enum.
```

<a id="sym-1253628"></a>

## UE::StructUtils::GetPropertyValueAsUInt64

Source/Runtime/CoreUObject/Public/StructUtils/StructUtils.h, строка 139 · prototype

```
TValueOrError<uint64,void> UE::StructUtils::GetPropertyValueAsUInt64(TNotNull<const FProperty * > InProperty,TNotNull<const void * > Address)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242024)

<a id="sym-1253629"></a>

## UE::StructUtils::GetPropertyValueAsDouble

Source/Runtime/CoreUObject/Public/StructUtils/StructUtils.h, строка 140 · prototype

```
TValueOrError<double,void> UE::StructUtils::GetPropertyValueAsDouble(TNotNull<const FProperty * > InProperty,TNotNull<const void * > Address)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242025)

<a id="sym-1253630"></a>

## UE::StructUtils::SetPropertyValueFromInt64

Source/Runtime/CoreUObject/Public/StructUtils/StructUtils.h, строка 146 · prototype

```
bool UE::StructUtils::SetPropertyValueFromInt64(TNotNull<const FProperty * > InProperty,TNotNull<void * > Address,int64 Value)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242026)

Комментарий исходника

```
Set the numerical value (not in container).
Works with property of type: bool, int8, uint8, int16, uint16, int32, uint32, int64, uint64, float, double, enum.
```

<a id="sym-1253631"></a>

## UE::StructUtils::SetPropertyValueFromUInt64

Source/Runtime/CoreUObject/Public/StructUtils/StructUtils.h, строка 147 · prototype

```
bool UE::StructUtils::SetPropertyValueFromUInt64(TNotNull<const FProperty * > InProperty,TNotNull<void * > Address,uint64 Value)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242027)

<a id="sym-1253632"></a>

## UE::StructUtils::SetPropertyValueFromDouble

Source/Runtime/CoreUObject/Public/StructUtils/StructUtils.h, строка 148 · prototype

```
bool UE::StructUtils::SetPropertyValueFromDouble(TNotNull<const FProperty * > InProperty,TNotNull<void * > Address,double Value)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242028)

<a id="sym-1253633"></a>

## UE::StructUtils::GetStructCrc32

Source/Runtime/CoreUObject/Public/StructUtils/StructUtilsTypes.h, строка 26 · prototype

```
UE_API uint32 UE::StructUtils::GetStructCrc32(const UScriptStruct & ScriptStruct,const uint8 * StructMemory,const uint32 CRC=0)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242033)

Комментарий исходника

```
FArchiveCrc32-based struct hashing functions using object path for UObjects.
i.e., Objects with same name will produce the same hash
```

<a id="sym-1253634"></a>

## UE::StructUtils::GetStructCrc32

Source/Runtime/CoreUObject/Public/StructUtils/StructUtilsTypes.h, строка 27 · prototype

```
UE_API uint32 UE::StructUtils::GetStructCrc32(const FStructView & StructView,const uint32 CRC=0)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242035)

<a id="sym-1253635"></a>

## UE::StructUtils::GetStructCrc32

Source/Runtime/CoreUObject/Public/StructUtils/StructUtilsTypes.h, строка 28 · prototype

```
UE_API uint32 UE::StructUtils::GetStructCrc32(const FConstStructView & StructView,const uint32 CRC=0)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242036)

<a id="sym-1253636"></a>

## UE::StructUtils::GetStructCrc32

Source/Runtime/CoreUObject/Public/StructUtils/StructUtilsTypes.h, строка 29 · prototype

```
UE_API uint32 UE::StructUtils::GetStructCrc32(const FSharedStruct & SharedView,const uint32 CRC=0)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242037)

<a id="sym-1253637"></a>

## UE::StructUtils::GetStructCrc32

Source/Runtime/CoreUObject/Public/StructUtils/StructUtilsTypes.h, строка 30 · prototype

```
UE_API uint32 UE::StructUtils::GetStructCrc32(const FConstSharedStruct & SharedView,const uint32 CRC=0)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242038)

<a id="sym-1253638"></a>

## UE::StructUtils::GetStructInstanceCrc32

Source/Runtime/CoreUObject/Public/StructUtils/StructUtilsTypes.h, строка 36 · prototype

```
UE_API uint32 UE::StructUtils::GetStructInstanceCrc32(const UScriptStruct & ScriptStruct,const uint8 * StructMemory,const uint32 CRC=0)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242032)

Комментарий исходника

```
FArchiveCrc32-based struct hashing functions using object key for UObjects.
i.e., Generated hash will be unique per object instance
```

<a id="sym-1253639"></a>

## UE::StructUtils::GetStructInstanceCrc32

Source/Runtime/CoreUObject/Public/StructUtils/StructUtilsTypes.h, строка 37 · prototype

```
UE_API uint32 UE::StructUtils::GetStructInstanceCrc32(const FStructView & StructView,const uint32 CRC=0)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242039)

<a id="sym-1253640"></a>

## UE::StructUtils::GetStructInstanceCrc32

Source/Runtime/CoreUObject/Public/StructUtils/StructUtilsTypes.h, строка 38 · prototype

```
UE_API uint32 UE::StructUtils::GetStructInstanceCrc32(const FConstStructView & StructView,const uint32 CRC=0)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242040)

<a id="sym-1253641"></a>

## UE::StructUtils::GetStructInstanceCrc32

Source/Runtime/CoreUObject/Public/StructUtils/StructUtilsTypes.h, строка 39 · prototype

```
UE_API uint32 UE::StructUtils::GetStructInstanceCrc32(const FSharedStruct & SharedView,const uint32 CRC=0)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242041)

<a id="sym-1253642"></a>

## UE::StructUtils::GetStructInstanceCrc32

Source/Runtime/CoreUObject/Public/StructUtils/StructUtilsTypes.h, строка 40 · prototype

```
UE_API uint32 UE::StructUtils::GetStructInstanceCrc32(const FConstSharedStruct & SharedView,const uint32 CRC=0)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242042)

<a id="sym-1253643"></a>

## UE::StructUtils::GetStructHash64

Source/Runtime/CoreUObject/Public/StructUtils/StructUtilsTypes.h, строка 47 · prototype

```
UE_API uint64 UE::StructUtils::GetStructHash64(const UScriptStruct & ScriptStruct,const uint8 * StructMemory)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242050)

Комментарий исходника

```
CityHash64-based struct hashing functions.
Note that these are relatively slow due to using either UScriptStruct.GetStructTypeHash (if implemented) or
a serialization path.
```

<a id="sym-1253644"></a>

## UE::StructUtils::GetStructHash64

Source/Runtime/CoreUObject/Public/StructUtils/StructUtilsTypes.h, строка 48 · prototype

```
UE_API uint64 UE::StructUtils::GetStructHash64(const FStructView & StructView)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242052)

<a id="sym-1253645"></a>

## UE::StructUtils::GetStructHash64

Source/Runtime/CoreUObject/Public/StructUtils/StructUtilsTypes.h, строка 49 · prototype

```
UE_API uint64 UE::StructUtils::GetStructHash64(const FConstStructView & StructView)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242053)

<a id="sym-1253646"></a>

## UE::StructUtils::GetStructHash64

Source/Runtime/CoreUObject/Public/StructUtils/StructUtilsTypes.h, строка 50 · prototype

```
UE_API uint64 UE::StructUtils::GetStructHash64(const FSharedStruct & SharedView)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242054)

<a id="sym-1253647"></a>

## UE::StructUtils::GetStructHash64

Source/Runtime/CoreUObject/Public/StructUtils/StructUtilsTypes.h, строка 51 · prototype

```
UE_API uint64 UE::StructUtils::GetStructHash64(const FConstSharedStruct & SharedView)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242055)

<a id="sym-1253648"></a>

## UE::StructUtils::GetAsUStruct

Source/Runtime/CoreUObject/Public/StructUtils/StructUtilsTypes.h, строка 54 · function

```
auto * UE::StructUtils::GetAsUStruct()
```

AST · строки 54–64

```
56 Если (std::is_base_of_v<UObject, T>)
58   Возвращает T::StaticClass()
60 Иначе
62   Возвращает T::StaticStruct()
```

<a id="sym-1253649"></a>

## UE::StructUtils::TheSameLayout

Source/Runtime/CoreUObject/Public/StructUtils/StructUtilsTypes.h, строка 78 · prototype

```
UE_API bool UE::StructUtils::TheSameLayout(const FInstancedPropertyBag & A,const UScriptStruct * B,bool bCheckPropertiesNames=false)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242056)

Комментарий исходника

```
Whether an FInstancedPropertyBag and an UScriptStruct have exactly the same memory layout.
The struct UPropertyBag might not be generated if there are no properties in the struct.
In that case, it matches if the UScriptStruct also doesn’t have properties.
```

<a id="sym-1253650"></a>

## FStructTypeEqualOperator::FStructTypeEqualOperator

Source/Runtime/CoreUObject/Public/StructUtils/StructUtilsTypes.h, строка 86 · function

```
FStructTypeEqualOperator::FStructTypeEqualOperator(const UScriptStruct * InTypePtr)
```

AST · строки 86–89

```
87 Инициализирует — : TypePtr(InTypePtr)
88 Пустое тело функции.
```

<a id="sym-1253651"></a>

## FStructTypeEqualOperator::FStructTypeEqualOperator

Source/Runtime/CoreUObject/Public/StructUtils/StructUtilsTypes.h, строка 93 · function

```
requires (UE::StructUtils::TIsSharedInstancedOrViewStruct_V<T>) FStructTypeEqualOperator::FStructTypeEqualOperator(const T & Struct)
```

AST · строки 93–96

```
94 Инициализирует — : TypePtr(Struct.GetScriptStruct())
95 Пустое тело функции.
```

<a id="sym-1253652"></a>

## FStructTypeEqualOperator::operator ()

Source/Runtime/CoreUObject/Public/StructUtils/StructUtilsTypes.h, строка 100 · function

```
requires (UE::StructUtils::TIsSharedInstancedOrViewStruct_V<T>)bool FStructTypeEqualOperator::operator ()(const T & Struct) const
```

AST · строки 100–103

```
102 Возвращает Struct.GetScriptStruct() == TypePtr
```

<a id="sym-1253653"></a>

## FScriptStructSortOperator::operator ()

Source/Runtime/CoreUObject/Public/StructUtils/StructUtilsTypes.h, строка 109 · function

```
bool FScriptStructSortOperator::operator ()(const T & A,const T & B) const
```

AST · строки 109–113

```
111 Возвращает (A.GetStructureSize() > B.GetStructureSize()) || (A.GetStructureSize() == B.GetStructureSize() && B.GetFName().FastLess(A.GetFName()))
```

<a id="sym-1253654"></a>

## FStructTypeSortOperator::operator ()

Source/Runtime/CoreUObject/Public/StructUtils/StructUtilsTypes.h, строка 120 · function

```
requires (UE::StructUtils::TIsSharedInstancedOrViewStruct_V<T>)bool FStructTypeSortOperator::operator ()(const T & A,const T & B) const
```

AST · строки 120–133

```
122 Объявляет — const UScriptStruct* AScriptStruct = A.GetScriptStruct();
123 Объявляет — const UScriptStruct* BScriptStruct = B.GetScriptStruct();
124 Если (!AScriptStruct)
126   Возвращает true
128 Иначе
128   Если (!BScriptStruct)
130     Возвращает false
132 Возвращает FScriptStructSortOperator()(*AScriptStruct, *BScriptStruct)
```

<a id="sym-1253655"></a>

## UE::StructUtils::Private::FStructureToReinstantiateScope::FStructureToReinstantiateScope

Source/Runtime/CoreUObject/Public/StructUtils/StructUtilsTypes.h, строка 142 · function

```
UE::StructUtils::Private::FStructureToReinstantiateScope::FStructureToReinstantiateScope(const UUserDefinedStruct * StructureToReinstantiate)
```

AST · строки 142–142

```
142 Пустое тело функции.
```

<a id="sym-1253656"></a>

## UE::StructUtils::Private::FCurrentReinstantiationOuterObjectScope::FCurrentReinstantiationOuterObjectScope

Source/Runtime/CoreUObject/Public/StructUtils/StructUtilsTypes.h, строка 147 · function

```
UE::StructUtils::Private::FCurrentReinstantiationOuterObjectScope::FCurrentReinstantiationOuterObjectScope(UObject * CurrentReinstantiateOuterObject)
```

AST · строки 147–147

```
147 Пустое тело функции.
```

<a id="sym-1253657"></a>

## UE::StructUtils::Private::GetStructureToReinstantiate

Source/Runtime/CoreUObject/Public/StructUtils/StructUtilsTypes.h, строка 151 · function

```
const UUserDefinedStruct * UE::StructUtils::Private::GetStructureToReinstantiate()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 151–154

```
153 Возвращает nullptr
```

<a id="sym-1253658"></a>

## UE::StructUtils::Private::GetCurrentReinstantiationOuterObject

Source/Runtime/CoreUObject/Public/StructUtils/StructUtilsTypes.h, строка 157 · function

```
UObject * UE::StructUtils::Private::GetCurrentReinstantiationOuterObject()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 157–160

```
159 Возвращает nullptr
```

<a id="sym-1253659"></a>

## FStructView::FStructView

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 27 · prototype

```
FStructView::FStructView()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1253660"></a>

## FStructView::FStructView

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 29 · function

```
FStructView::FStructView(const UScriptStruct * InScriptStruct,uint8 * InStructMemory=nullptr)
```

AST · строки 29–32

```
30 Инициализирует — : ScriptStruct(InScriptStruct) , StructMemory(InStructMemory)
32 Пустое тело функции.
```

<a id="sym-1253661"></a>

## FStructView::FStructView

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 34 · function

```
FStructView::FStructView(FInstancedStruct & InstancedStruct)
```

AST · строки 34–36

```
35 Инициализирует — : FStructView(InstancedStruct.GetScriptStruct(), InstancedStruct.GetMutableMemory())
36 Пустое тело функции.
```

<a id="sym-1253662"></a>

## FStructView::FStructView

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 38 · function

```
FStructView::FStructView(const FSharedStruct & SharedStruct)
```

AST · строки 38–40

```
39 Инициализирует — : FStructView(SharedStruct.GetScriptStruct(), SharedStruct.GetMemory())
40 Пустое тело функции.
```

<a id="sym-1253663"></a>

## FStructView::Make

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 44 · function

```
FStructView FStructView::Make(T & InStruct)
```

AST · строки 44–48

```
46 Вызывает UE::StructUtils::CheckStructType<T>()
47 Возвращает FStructView(TBaseStructure<T>::Get(), reinterpret_cast<uint8*>(&InStruct))
```

<a id="sym-1253664"></a>

## FStructView::Get

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 52 · function

```
T & FStructView::Get() const
```

Границы Ctags · строки 52–55

```
54 Возвращает UE::StructUtils::GetStructRef<T>(ScriptStruct, StructMemory)
```

<a id="sym-1253665"></a>

## FStructView::GetPtr

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 59 · function

```
T * FStructView::GetPtr() const
```

AST · строки 59–62

```
61 Возвращает UE::StructUtils::GetStructPtr<T>(ScriptStruct, StructMemory)
```

<a id="sym-1253666"></a>

## FStructView::GetScriptStruct

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 65 · function

```
const UScriptStruct * FStructView::GetScriptStruct() const
```

AST · строки 65–68

```
67 Возвращает ScriptStruct
```

<a id="sym-1253667"></a>

## FStructView::GetMemory

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 71 · function

```
uint8 * FStructView::GetMemory() const
```

AST · строки 71–74

```
73 Возвращает StructMemory
```

<a id="sym-1253668"></a>

## FStructView::Reset

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 77 · function

```
void FStructView::Reset()
```

AST · строки 77–81

```
79 Записывает в StructMemory значение nullptr
80 Записывает в ScriptStruct значение nullptr
```

<a id="sym-1253669"></a>

## FStructView::IsValid

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 84 · function

```
bool FStructView::IsValid() const
```

AST · строки 84–87

```
86 Возвращает StructMemory != nullptr && ScriptStruct != nullptr
```

<a id="sym-1253670"></a>

## FStructView::operator ==

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 91 · function

```
bool FStructView::operator ==(const OtherType & Other) const
```

AST · строки 91–94

```
93 Возвращает ((ScriptStruct == Other.GetScriptStruct()) && (StructMemory == Other.GetMemory()))
```

<a id="sym-1253671"></a>

## FStructView::operator !=

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 97 · function

```
bool FStructView::operator !=(const OtherType & Other) const
```

AST · строки 97–100

```
99 Возвращает !operator==(Other)
```

<a id="sym-1253672"></a>

## TStructView::TStructView

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 121 · prototype

```
TStructView::TStructView()
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1253673"></a>

## TStructView::TStructView

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 125 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>) TStructView::TStructView(T & InStruct)
```

AST · строки 125–128

```
126 Инициализирует — : FStructView(T::StaticStruct(), reinterpret_cast<uint8*>(&InStruct))
127 Пустое тело функции.
```

<a id="sym-1253674"></a>

## TStructView::TStructView

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 132 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>) TStructView::TStructView(uint8 * InStructMemory=nullptr)
```

AST · строки 132–135

```
133 Инициализирует — : FStructView(T::StaticStruct(), InStructMemory)
134 Пустое тело функции.
```

<a id="sym-1253675"></a>

## TStructView::TStructView

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 139 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>) TStructView::TStructView(const UScriptStruct * InScriptStruct,uint8 * InStructMemory=nullptr)
```

AST · строки 139–143

```
140 Инициализирует — : FStructView(InScriptStruct, InStructMemory)
142 Вызывает checkf(!InScriptStruct || InScriptStruct->IsChildOf(TBaseStructure<T>::Get()), TEXT("Struct type must be a child of T!"))
```

<a id="sym-1253676"></a>

## TStructView::TStructView

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 147 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>) TStructView::TStructView(TInstancedStruct<T> & InstancedStruct)
```

AST · строки 147–150

```
148 Инициализирует — : FStructView(InstancedStruct.GetScriptStruct(), InstancedStruct.GetMutableMemory())
149 Пустое тело функции.
```

<a id="sym-1253677"></a>

## TStructView::TStructView

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 154 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>) TStructView::TStructView(const TSharedStruct<T> & SharedStruct)
```

AST · строки 154–157

```
155 Инициализирует — : FStructView(SharedStruct.GetScriptStruct(), SharedStruct.GetMemory())
156 Пустое тело функции.
```

<a id="sym-1253678"></a>

## TStructView::Get

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 162 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>)T & TStructView::Get() const
```

Границы Ctags · строки 162–165

```
164 Возвращает UE::StructUtils::GetStructRef<T>(ScriptStruct, StructMemory)
```

<a id="sym-1253679"></a>

## TStructView::GetPtr

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 170 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>)T * TStructView::GetPtr() const
```

AST · строки 170–173

```
172 Возвращает UE::StructUtils::GetStructPtr<T, BaseStructT>(ScriptStruct, StructMemory)
```

<a id="sym-1253680"></a>

## TStructView::operator ->

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 176 · function

```
BaseStructT * TStructView::operator ->() const
```

AST · строки 176–180

```
178 Вызывает check(IsValid())
179 Возвращает GetPtr()
```

<a id="sym-1253681"></a>

## TStructView::operator ==

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 185 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>)bool TStructView::operator ==(const TStructView<T> & Other) const
```

AST · строки 185–188

```
187 Возвращает ((ScriptStruct == Other.GetScriptStruct()) && (StructMemory == Other.GetMemory()))
```

<a id="sym-1253682"></a>

## TStructView::operator !=

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 192 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>)bool TStructView::operator !=(const TStructView<T> & Other) const
```

AST · строки 192–195

```
194 Возвращает !operator==(Other)
```

<a id="sym-1253683"></a>

## FConstStructView::FConstStructView

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 220 · prototype

```
FConstStructView::FConstStructView()
```

Явное объявление · строки 220–220

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1253684"></a>

## FConstStructView::FConstStructView

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 222 · function

```
FConstStructView::FConstStructView(const UScriptStruct * InScriptStruct,const uint8 * InStructMemory=nullptr)
```

AST · строки 222–225

```
223 Инициализирует — : ScriptStruct(InScriptStruct) , StructMemory(InStructMemory)
225 Пустое тело функции.
```

<a id="sym-1253685"></a>

## FConstStructView::FConstStructView

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 227 · function

```
FConstStructView::FConstStructView(const FInstancedStruct & InstancedStruct)
```

AST · строки 227–229

```
228 Инициализирует — : FConstStructView(InstancedStruct.GetScriptStruct(), InstancedStruct.GetMemory())
229 Пустое тело функции.
```

<a id="sym-1253686"></a>

## FConstStructView::FConstStructView

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 231 · function

```
FConstStructView::FConstStructView(const FSharedStruct & SharedStruct)
```

AST · строки 231–233

```
232 Инициализирует — : FConstStructView(SharedStruct.GetScriptStruct(), SharedStruct.GetMemory())
233 Пустое тело функции.
```

<a id="sym-1253687"></a>

## FConstStructView::FConstStructView

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 235 · function

```
FConstStructView::FConstStructView(const FConstSharedStruct & SharedStruct)
```

AST · строки 235–237

```
236 Инициализирует — : FConstStructView(SharedStruct.GetScriptStruct(), SharedStruct.GetMemory())
237 Пустое тело функции.
```

<a id="sym-1253688"></a>

## FConstStructView::FConstStructView

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 239 · function

```
FConstStructView::FConstStructView(const FStructView StructView)
```

AST · строки 239–242

```
240 Инициализирует — : FConstStructView(StructView.GetScriptStruct(), StructView.GetMemory())
242 Пустое тело функции.
```

<a id="sym-1253689"></a>

## FConstStructView::Make

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 246 · function

```
FConstStructView FConstStructView::Make(const T & Struct)
```

AST · строки 246–250

```
248 Вызывает UE::StructUtils::CheckStructType<T>()
249 Возвращает FConstStructView(TBaseStructure<T>::Get(), reinterpret_cast<const uint8*>(&Struct))
```

<a id="sym-1253690"></a>

## FConstStructView::Get

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 254 · function

```
const T & FConstStructView::Get() const
```

Границы Ctags · строки 254–257

```
256 Возвращает UE::StructUtils::GetStructRef<T>(ScriptStruct, StructMemory)
```

<a id="sym-1253691"></a>

## FConstStructView::GetPtr

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 261 · function

```
const T * FConstStructView::GetPtr() const
```

AST · строки 261–264

```
263 Возвращает UE::StructUtils::GetStructPtr<T>(ScriptStruct, StructMemory)
```

<a id="sym-1253692"></a>

## FConstStructView::GetScriptStruct

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 267 · function

```
const UScriptStruct * FConstStructView::GetScriptStruct() const
```

AST · строки 267–270

```
269 Возвращает ScriptStruct
```

<a id="sym-1253693"></a>

## FConstStructView::GetMemory

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 273 · function

```
const uint8 * FConstStructView::GetMemory() const
```

AST · строки 273–276

```
275 Возвращает StructMemory
```

<a id="sym-1253694"></a>

## FConstStructView::Reset

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 279 · function

```
void FConstStructView::Reset()
```

AST · строки 279–283

```
281 Записывает в StructMemory значение nullptr
282 Записывает в ScriptStruct значение nullptr
```

<a id="sym-1253695"></a>

## FConstStructView::IsValid

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 286 · function

```
bool FConstStructView::IsValid() const
```

AST · строки 286–289

```
288 Возвращает StructMemory != nullptr && ScriptStruct != nullptr
```

<a id="sym-1253696"></a>

## FConstStructView::operator ==

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 293 · function

```
bool FConstStructView::operator ==(const OtherType & Other) const
```

AST · строки 293–296

```
295 Возвращает ((ScriptStruct == Other.GetScriptStruct()) && (StructMemory == Other.GetMemory()))
```

<a id="sym-1253697"></a>

## FConstStructView::operator !=

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 299 · function

```
bool FConstStructView::operator !=(const OtherType & Other) const
```

AST · строки 299–302

```
301 Возвращает !operator==(Other)
```

<a id="sym-1253698"></a>

## FConstStructView::SetStructData

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 304 · function

```
void FConstStructView::SetStructData(const UScriptStruct * InScriptStruct,const uint8 * InStructMemory)
```

AST · строки 304–308

```
306 Записывает в ScriptStruct значение InScriptStruct
307 Записывает в StructMemory значение InStructMemory
```

<a id="sym-1253699"></a>

## TConstStructView::TConstStructView

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 327 · prototype

```
TConstStructView::TConstStructView()
```

Явное объявление · строки 327–327

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1253700"></a>

## TConstStructView::TConstStructView

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 331 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>) TConstStructView::TConstStructView(const T & InStruct)
```

AST · строки 331–334

```
332 Инициализирует — : FConstStructView(T::StaticStruct(), reinterpret_cast<const uint8*>(&InStruct))
333 Пустое тело функции.
```

<a id="sym-1253701"></a>

## TConstStructView::TConstStructView

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 338 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>) TConstStructView::TConstStructView(const uint8 * InStructMemory=nullptr)
```

AST · строки 338–341

```
339 Инициализирует — : FConstStructView(T::StaticStruct(), InStructMemory)
340 Пустое тело функции.
```

<a id="sym-1253702"></a>

## TConstStructView::TConstStructView

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 345 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>) TConstStructView::TConstStructView(const TInstancedStruct<T> & InstancedStruct)
```

AST · строки 345–348

```
346 Инициализирует — : FConstStructView(InstancedStruct.GetScriptStruct(), InstancedStruct.GetMemory())
347 Пустое тело функции.
```

<a id="sym-1253703"></a>

## TConstStructView::TConstStructView

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 352 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>) TConstStructView::TConstStructView(const TSharedStruct<T> & SharedStruct)
```

AST · строки 352–355

```
353 Инициализирует — : FConstStructView(SharedStruct.GetScriptStruct(), SharedStruct.GetMemory())
354 Пустое тело функции.
```

<a id="sym-1253704"></a>

## TConstStructView::TConstStructView

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 359 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>) TConstStructView::TConstStructView(const TConstSharedStruct<T> & SharedStruct)
```

AST · строки 359–362

```
360 Инициализирует — : FConstStructView(SharedStruct.GetScriptStruct(), SharedStruct.GetMemory())
361 Пустое тело функции.
```

<a id="sym-1253705"></a>

## TConstStructView::TConstStructView

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 366 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>) TConstStructView::TConstStructView(const TStructView<T> StructView)
```

AST · строки 366–369

```
367 Инициализирует — : FConstStructView(StructView.GetScriptStruct(), StructView.GetMemory())
368 Пустое тело функции.
```

<a id="sym-1253706"></a>

## TConstStructView::Get

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 374 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>)const T & TConstStructView::Get() const
```

Границы Ctags · строки 374–377

```
376 Возвращает UE::StructUtils::GetStructRef<T>(ScriptStruct, StructMemory)
```

<a id="sym-1253707"></a>

## TConstStructView::GetPtr

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 382 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>)const T * TConstStructView::GetPtr() const
```

AST · строки 382–385

```
384 Возвращает UE::StructUtils::GetStructPtr<T, BaseStructT>(ScriptStruct, StructMemory)
```

<a id="sym-1253708"></a>

## TConstStructView::operator ->

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 388 · function

```
const BaseStructT * TConstStructView::operator ->() const
```

AST · строки 388–392

```
390 Вызывает check(IsValid())
391 Возвращает GetPtr()
```

<a id="sym-1253709"></a>

## TConstStructView::operator ==

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 397 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>)bool TConstStructView::operator ==(const TConstStructView<T> & Other) const
```

AST · строки 397–400

```
399 Возвращает ((ScriptStruct == Other.GetScriptStruct()) && (StructMemory == Other.GetMemory()))
```

<a id="sym-1253710"></a>

## TConstStructView::operator !=

Source/Runtime/CoreUObject/Public/StructUtils/StructView.h, строка 404 · function

```
requires (std::is_base_of_v<BaseStructT,std::decay_t<T>>)bool TConstStructView::operator !=(const TConstStructView<T> & Other) const
```

AST · строки 404–407

```
406 Возвращает !operator==(Other)
```

<a id="sym-1253711"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStruct.h, строка 20 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnStructChanged,UUserDefinedStruct *)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnStructChanged,UUserDefinedStruct *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1253712"></a>

## FUserStructOnScopeIgnoreDefaults::FUserStructOnScopeIgnoreDefaults

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStruct.h, строка 42 · function

```
FUserStructOnScopeIgnoreDefaults::FUserStructOnScopeIgnoreDefaults()
```

AST · строки 42–42

```
42 Инициализирует — : FStructOnScope()
42 Пустое тело функции.
```

<a id="sym-1253713"></a>

## FUserStructOnScopeIgnoreDefaults::FUserStructOnScopeIgnoreDefaults

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStruct.h, строка 45 · prototype

```
FUserStructOnScopeIgnoreDefaults::FUserStructOnScopeIgnoreDefaults(const UUserDefinedStruct * InUserStruct)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242057)

Комментарий исходника

```
Constructor that initializes for you
```

<a id="sym-1253714"></a>

## FUserStructOnScopeIgnoreDefaults::FUserStructOnScopeIgnoreDefaults

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStruct.h, строка 48 · prototype

```
FUserStructOnScopeIgnoreDefaults::FUserStructOnScopeIgnoreDefaults(const UUserDefinedStruct * InUserStruct,uint8 * InData)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242058)

Комментарий исходника

```
Initialize from existing data, will free when scope closes
```

<a id="sym-1253715"></a>

## FUserStructOnScopeIgnoreDefaults::Recreate

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStruct.h, строка 51 · prototype

```
void FUserStructOnScopeIgnoreDefaults::Recreate(const UUserDefinedStruct * InUserStruct)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242059)

Комментарий исходника

```
Destroys and creates new struct
```

<a id="sym-1253716"></a>

## FUserStructOnScopeIgnoreDefaults::Initialize

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStruct.h, строка 53 · prototype

```
void FUserStructOnScopeIgnoreDefaults::Initialize()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242060)

<a id="sym-1253717"></a>

## UUserDefinedStruct::PostDuplicate

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStruct.h, строка 110 · prototype

```
void UUserDefinedStruct::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242066)

Комментарий исходника

```
~ UObject interface.
```

<a id="sym-1253718"></a>

## UUserDefinedStruct::GetAssetRegistryTags

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStruct.h, строка 111 · prototype

```
void UUserDefinedStruct::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242070)

<a id="sym-1253719"></a>

## UUserDefinedStruct::PostLoad

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStruct.h, строка 112 · prototype

```
void UUserDefinedStruct::PostLoad()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242067)

<a id="sym-1253720"></a>

## UUserDefinedStruct::PreSaveRoot

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStruct.h, строка 113 · prototype

```
void UUserDefinedStruct::PreSaveRoot(FObjectPreSaveRootContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242068)

<a id="sym-1253721"></a>

## UUserDefinedStruct::PostSaveRoot

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStruct.h, строка 114 · prototype

```
void UUserDefinedStruct::PostSaveRoot(FObjectPostSaveRootContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242069)

<a id="sym-1253722"></a>

## UUserDefinedStruct::ValidateGuid

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStruct.h, строка 118 · prototype

```
void UUserDefinedStruct::ValidateGuid()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242071)

Комментарий исходника

```
Creates a new guid if needed
```

<a id="sym-1253723"></a>

## UUserDefinedStruct::OnChanged

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStruct.h, строка 120 · prototype

```
void UUserDefinedStruct::OnChanged()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242072)

<a id="sym-1253724"></a>

## UUserDefinedStruct::Serialize

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStruct.h, строка 127 · prototype

```
void UUserDefinedStruct::Serialize(FStructuredArchive::FRecord Record)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242065)

Комментарий исходника

```
~ UObject interface.
```

<a id="sym-1253725"></a>

## UUserDefinedStruct::SerializeTaggedProperties

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStruct.h, строка 128 · prototype

```
void UUserDefinedStruct::SerializeTaggedProperties(FStructuredArchive::FSlot Slot,TNotNull<uint8 * > Data,const UStruct * DefaultsStruct,const uint8 * Defaults,const UObject * BreakRecursionIfFullyLoad=nullptr) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242077)

<a id="sym-1253726"></a>

## UUserDefinedStruct::GetAuthoredNameForField

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStruct.h, строка 129 · prototype

```
FString UUserDefinedStruct::GetAuthoredNameForField(const FField * Field) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242074)

<a id="sym-1253727"></a>

## UUserDefinedStruct::InitializeStruct

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStruct.h, строка 133 · prototype

```
void UUserDefinedStruct::InitializeStruct(void * Dest,int32 ArrayDim=1) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242076)

Комментарий исходника

```
~ UScriptStruct interface.
```

<a id="sym-1253728"></a>

## UUserDefinedStruct::GetStructTypeHash

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStruct.h, строка 134 · prototype

```
uint32 UUserDefinedStruct::GetStructTypeHash(const void * Src) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242078)

<a id="sym-1253729"></a>

## UUserDefinedStruct::RecursivelyPreload

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStruct.h, строка 135 · prototype

```
void UUserDefinedStruct::RecursivelyPreload()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242079)

<a id="sym-1253730"></a>

## UUserDefinedStruct::GetCustomGuid

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStruct.h, строка 136 · prototype

```
FGuid UUserDefinedStruct::GetCustomGuid() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242080)

<a id="sym-1253731"></a>

## UUserDefinedStruct::GetStructCPPName

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStruct.h, строка 137 · prototype

```
FString UUserDefinedStruct::GetStructCPPName(uint32 CPPExportFlags) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242082)

<a id="sym-1253732"></a>

## UUserDefinedStruct::CustomFindProperty

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStruct.h, строка 138 · prototype

```
FProperty * UUserDefinedStruct::CustomFindProperty(const FName Name) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242073)

<a id="sym-1253733"></a>

## UUserDefinedStruct::PrepareCppStructOps

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStruct.h, строка 139 · prototype

```
void UUserDefinedStruct::PrepareCppStructOps()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242062)

<a id="sym-1253734"></a>

## UUserDefinedStruct::ArePropertyGuidsAvailable

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStruct.h, строка 140 · function

```
bool UUserDefinedStruct::ArePropertyGuidsAvailable() const
```

AST · строки 140–143

```
142 Возвращает PropertyIDs.Num() > 0
```

<a id="sym-1253735"></a>

## UUserDefinedStruct::FindPropertyNameFromGuid

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStruct.h, строка 144 · prototype

```
FName UUserDefinedStruct::FindPropertyNameFromGuid(const FGuid & PropertyID) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242063)

<a id="sym-1253736"></a>

## UUserDefinedStruct::FindPropertyGuidFromName

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStruct.h, строка 145 · prototype

```
FGuid UUserDefinedStruct::FindPropertyGuidFromName(const FName PropertyName) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242064)

<a id="sym-1253737"></a>

## UUserDefinedStruct::GetDefaultInstance

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStruct.h, строка 149 · prototype

```
const uint8 * UUserDefinedStruct::GetDefaultInstance() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242085)

Комментарий исходника

```
Returns the raw memory of the default instance
```

<a id="sym-1253738"></a>

## UUserDefinedStruct::InitializeStructIgnoreDefaults

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStruct.h, строка 152 · prototype

```
void UUserDefinedStruct::InitializeStructIgnoreDefaults(void * Dest,int32 ArrayDim=1) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242075)

Комментарий исходника

```
Specifically initialize this struct without using the default instance data
```

<a id="sym-1253739"></a>

## UUserDefinedStruct::GetUserDefinedStructTypeHash

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStruct.h, строка 155 · prototype

```
uint32 UUserDefinedStruct::GetUserDefinedStructTypeHash(const void * Src,const UScriptStruct * Type)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242083)

Комментарий исходника

```
Computes hash
```

<a id="sym-1253740"></a>

## UUserDefinedStruct::AddReferencedObjects

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStruct.h, строка 158 · prototype

```
void UUserDefinedStruct::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242086)

Комментарий исходника

```
returns references from default instance
```

<a id="sym-1253741"></a>

## UUserDefinedStruct::UpdateStructFlags

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStruct.h, строка 161 · prototype

```
void UUserDefinedStruct::UpdateStructFlags()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242087)

Комментарий исходника

```
Inspects properties and default values, setting appropriate StructFlags
```

<a id="sym-1253742"></a>

## UUserDefinedStruct::OnStructChanged

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStruct.h, строка 164 · function

```
UE_FORCEINLINE_HINT FOnStructChanged & UUserDefinedStruct::OnStructChanged()
```

Границы Ctags · строки 164–164

```
164 Возвращает ChangedEvent
```

<a id="sym-1253743"></a>

## UUserDefinedStruct::GetCookedMetaDataClass

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStruct.h, строка 169 · prototype

```
TSubclassOf<UStructCookedMetaData> UUserDefinedStruct::GetCookedMetaDataClass() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242088)

<a id="sym-1253744"></a>

## UUserDefinedStruct::NewCookedMetaData

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStruct.h, строка 172 · prototype

```
UStructCookedMetaData * UUserDefinedStruct::NewCookedMetaData()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242089)

<a id="sym-1253745"></a>

## UUserDefinedStruct::FindCookedMetaData

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStruct.h, строка 173 · prototype

```
const UStructCookedMetaData * UUserDefinedStruct::FindCookedMetaData()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242090)

<a id="sym-1253746"></a>

## UUserDefinedStruct::PurgeCookedMetaData

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStruct.h, строка 174 · prototype

```
void UUserDefinedStruct::PurgeCookedMetaData()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242091)

<a id="sym-1253747"></a>

## UUserDefinedStructEditorDataBase::RecreateDefaultInstance

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStructEditorUtils.h, строка 19 · function

```
void UUserDefinedStructEditorDataBase::RecreateDefaultInstance(FString * OutLog=nullptr)
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-1253748"></a>

## UUserDefinedStructEditorDataBase::ReinitializeDefaultInstance

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStructEditorUtils.h, строка 23 · function

```
void UUserDefinedStructEditorDataBase::ReinitializeDefaultInstance(FString * OutLog=nullptr)
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-1253749"></a>

## UUserDefinedStructEditorDataBase::FindProperty

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStructEditorUtils.h, строка 27 · function

```
FProperty * UUserDefinedStructEditorDataBase::FindProperty(const UUserDefinedStruct * Struct,FName Name) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 27–30

```
29 Возвращает nullptr
```

<a id="sym-1253750"></a>

## UUserDefinedStructEditorDataBase::GetFriendlyNameForProperty

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStructEditorUtils.h, строка 32 · function

```
FString UUserDefinedStructEditorDataBase::GetFriendlyNameForProperty(const UUserDefinedStruct * Struct,const FProperty * Property) const
```

AST · строки 32–35

```
34 Возвращает {}
```

<a id="sym-1253751"></a>

## UUserDefinedStructEditorDataBase::GetTooltip

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStructEditorUtils.h, строка 37 · function

```
FString UUserDefinedStructEditorDataBase::GetTooltip() const
```

AST · строки 37–40

```
39 Возвращает {}
```

<a id="sym-1253752"></a>

## FUserDefinedStructEditorUtils::DECLARE_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStructEditorUtils.h, строка 48 · prototype

```
FUserDefinedStructEditorUtils::DECLARE_DELEGATE_OneParam(FOnUserDefinedStructChanged,UUserDefinedStruct *)
```

Явное объявление · строки 48–48

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnUserDefinedStructChanged,UUserDefinedStruct *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1253753"></a>

## FUserDefinedStructEditorUtils::OnStructureChanged

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStructEditorUtils.h, строка 52 · prototype

```
void FUserDefinedStructEditorUtils::OnStructureChanged(UUserDefinedStruct * Struct)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242093)

Комментарий исходника

```
called after UDS was changed by editor
```

<a id="sym-1253754"></a>

## FUserDefinedStructEditorUtils::IsStructureValid

Source/Runtime/CoreUObject/Public/StructUtils/UserDefinedStructEditorUtils.h, строка 67 · prototype

```
EStructureError FUserDefinedStructEditorUtils::IsStructureValid(const UScriptStruct * Struct,const UStruct * RecursionParent=nullptr,FString * OutMsg=nullptr)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242094)

Комментарий исходника

```
Can the structure be a member variable for a BPGClass or BPGStruct
```

<a id="sym-1253755"></a>

## CastLogError

Source/Runtime/CoreUObject/Public/Templates/Casts.h, строка 39 · prototype

```
void CastLogError(const TCHAR * FromType,const TCHAR * ToType)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242097)

<a id="sym-1253756"></a>

## TIsIInterface::Resolve

Source/Runtime/CoreUObject/Public/Templates/Casts.h, строка 59 · prototype

```
char (&)[(U::UClassType::StaticClassFlags & CLASS_Interface)?2:1] TIsIInterface::Resolve(typename U::UClassType *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1253757"></a>

## TIsIInterface::Resolve

Source/Runtime/CoreUObject/Public/Templates/Casts.h, строка 60 · prototype

```
char (&)[1] TIsIInterface::Resolve(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1253758"></a>

## GetTypeName

Source/Runtime/CoreUObject/Public/Templates/Casts.h, строка 66 · function

```
FString GetTypeName()
```

AST · строки 66–76

```
68 Если (TIsIInterface<T>::Value)
70   Возвращает T::UClassType::StaticClass()->GetName()
72 Иначе
74   Возвращает T::StaticClass()->GetName()
```

<a id="sym-1253759"></a>

## Cast

Source/Runtime/CoreUObject/Public/Templates/Casts.h, строка 89 · function

```
TCopyQualifiersFromTo_T<From,To> * Cast(From * Src)
```

AST с фрагментами · строки 89–167

```
91 Операция — static_assert(sizeof(From) > 0 && sizeof(To) > 0, "Attempting to cast between incomplete types");
93 Если (Src)
95   Если (TIsIInterface<From>::Value)
97     Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
121   Иначе
123     Операция — static_assert(std::is_base_of_v<UObjectBase, From>, "Attempting to use Cast<> on a type that is not a UObject or an Interface");
125     Если (UE_USE_CAST_FLAGS && UE::CoreUObject::Private::TCastFlags_V<To> != CASTCLASS_None)
127       Если (std::is_base_of_v<To, From>)
129         Возвращает (To*)Src
131       Иначе
133         Ветка препроцессора — #if UE_ENABLE_UNRELATED_CAST_WARNINGS
134           Вызывает UE_STATIC_ASSERT_WARN((std::is_base_of_v<From, To>), "Attempting to use Cast<> on types that are not related")
136         Если (((const UObject*)Src)->GetClass()->HasAnyCastFlag(UE::CoreUObject::Private::TCastFlags_V<To>))
138           Возвращает (To*)Src
142     Иначе
144       Если (TIsIInterface<To>::Value)
146         Возвращает (To*)((UObject*)Src)->GetInterfaceAddress(To::UClassType::StaticClass())
148       Иначе
148         Если (std::is_base_of_v<To, From>)
150           Возвращает Src
152         Иначе
154           Ветка препроцессора — #if UE_ENABLE_UNRELATED_CAST_WARNINGS
155             Вызывает UE_STATIC_ASSERT_WARN((std::is_base_of_v<From, To>), "Attempting to use Cast<> on types that are not related")
157           Если (((const UObject*)Src)->IsA<To>())
159             Возвращает (To*)Src
166 Возвращает nullptr
```

<a id="sym-1253760"></a>

## ExactCast

Source/Runtime/CoreUObject/Public/Templates/Casts.h, строка 170 · function

```
UE_FORCEINLINE_HINT TCopyQualifiersFromTo_T<From,To> * ExactCast(From * Src)
```

Границы Ctags · строки 170–173

```
172 Возвращает Src && (Src->GetClass() == To::StaticClass()) ? (To*)Src : nullptr
```

<a id="sym-1253761"></a>

## GetFullNameForCastLogError

Source/Runtime/CoreUObject/Public/Templates/Casts.h, строка 179 · function

```
FString GetFullNameForCastLogError(T * InObjectOrInterface)
```

AST · строки 179–194

```
182 Если (std::is_base_of_v<FField, T>)
184   Возвращает GetFullNameSafe(InObjectOrInterface)
186 Иначе
186   Если (std::is_base_of_v<UObject, T>)
188     Возвращает InObjectOrInterface->GetFullName()
188     Операция — ;
190   Иначе
192     Возвращает Cast<UObject>(InObjectOrInterface)->GetFullName()
```

<a id="sym-1253762"></a>

## CastChecked

Source/Runtime/CoreUObject/Public/Templates/Casts.h, строка 198 · function

```
FUNCTION_NON_NULL_RETURN_START TCopyQualifiersFromTo_T<From,To> * CastChecked(From * Src)
```

Границы Ctags · строки 198–215

```
201 Операция — static_assert(sizeof(From) > 0 && sizeof(To) > 0, "Attempting to cast between incomplete types");
203 Если (!Src)
205   Вызывает CastLogError(TEXT("nullptr"), *GetTypeName<To>())
208 Объявляет — TCopyQualifiersFromTo_T<From, To>* Result = Cast<To>(Src);
209 Если (!Result)
211   Вызывает CastLogError(*GetFullNameForCastLogError(Src), *GetTypeName<To>())
214 Возвращает Result
```

<a id="sym-1253763"></a>

## CastChecked

Source/Runtime/CoreUObject/Public/Templates/Casts.h, строка 218 · function

```
TCopyQualifiersFromTo_T<From,To> * CastChecked(From * Src,ECastCheckedType::Type CheckType)
```

AST · строки 218–239

```
220 Операция — static_assert(sizeof(From) > 0 && sizeof(To) > 0, "Attempting to cast between incomplete types");
222 Если (Src)
224   Объявляет — TCopyQualifiersFromTo_T<From, To>* Result = Cast<To>(Src);
225   Если (!Result)
227     Вызывает CastLogError(*GetFullNameForCastLogError(Src), *GetTypeName<To>())
230   Возвращает Result
233 Если (CheckType == ECastCheckedType::NullChecked)
235   Вызывает CastLogError(TEXT("nullptr"), *GetTypeName<To>())
238 Возвращает nullptr
```

<a id="sym-1253764"></a>

## CastChecked

Source/Runtime/CoreUObject/Public/Templates/Casts.h, строка 245 · function

```
FUNCTION_NON_NULL_RETURN_START TCopyQualifiersFromTo_T<From,To> * CastChecked(From * Src)
```

Границы Ctags с фрагментами · строки 245–277

```
248 Операция — static_assert(sizeof(From) > 0 && sizeof(To) > 0, "Attempting to cast between incomplete types");
250 Если (TIsIInterface<From>::Value)
252   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS UObject* Obj = Src->_getUObject();
254   Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
259   Фрагмент с неоднозначным синтаксисом — else { return (To*)Obj
261   Операция — ;
```

<a id="sym-1253765"></a>

## CastChecked

Source/Runtime/CoreUObject/Public/Templates/Casts.h, строка 280 · function

```
UE_FORCEINLINE_HINT TCopyQualifiersFromTo_T<From,To> * CastChecked(From * Src,ECastCheckedType::Type CheckType)
```

Границы Ctags · строки 280–288

```
282 Если (CheckType == ECastCheckedType::NullAllowed && !Src)
284   Возвращает nullptr
287 Возвращает CastChecked<To>(Src)
```

<a id="sym-1253766"></a>

## Cast

Source/Runtime/CoreUObject/Public/Templates/Casts.h, строка 294 · function

```
UE_FORCEINLINE_HINT TCopyQualifiersFromTo_T<From,To> * Cast(const TWeakObjectPtr<From> & Src)
```

Границы Ctags · строки 294–297

```
296 Возвращает Cast<To>(Src.Get())
```

<a id="sym-1253767"></a>

## ExactCast

Source/Runtime/CoreUObject/Public/Templates/Casts.h, строка 299 · function

```
UE_FORCEINLINE_HINT TCopyQualifiersFromTo_T<From,To> * ExactCast(const TWeakObjectPtr<From> & Src)
```

Границы Ctags · строки 299–302

```
301 Возвращает ExactCast <To>(Src.Get())
```

<a id="sym-1253768"></a>

## CastChecked

Source/Runtime/CoreUObject/Public/Templates/Casts.h, строка 304 · function

```
UE_FORCEINLINE_HINT TCopyQualifiersFromTo_T<From,To> * CastChecked(const TWeakObjectPtr<From> & Src)
```

Границы Ctags · строки 304–307

```
306 Возвращает CastChecked<To>(Src.Get())
```

<a id="sym-1253769"></a>

## CastChecked

Source/Runtime/CoreUObject/Public/Templates/Casts.h, строка 309 · function

```
UE_FORCEINLINE_HINT TCopyQualifiersFromTo_T<From,To> * CastChecked(const TWeakObjectPtr<From> & Src,ECastCheckedType::Type CheckType)
```

Границы Ctags · строки 309–312

```
311 Возвращает CastChecked<To>(Src.Get(), CheckType)
```

<a id="sym-1253770"></a>

## Cast

Source/Runtime/CoreUObject/Public/Templates/Casts.h, строка 316 · function

```
TCopyQualifiersFromTo_T<From,To> * Cast(const TObjectPtr<From> & InSrc)
```

AST · строки 316–370

```
318 Операция — static_assert(sizeof(To) > 0 && sizeof(From) > 0, "Attempting to cast between incomplete types");
320 Объявляет — const FObjectPtr& Src = (const FObjectPtr&)InSrc;
322 Если (UE_USE_CAST_FLAGS && UE::CoreUObject::Private::TCastFlags_V<To> != CASTCLASS_None)
324   Если (Src)
326     Если (std::is_base_of_v<To, From>)
328       Возвращает (To*)Src.Get()
330     Иначе
332       Ветка препроцессора — #if UE_ENABLE_UNRELATED_CAST_WARNINGS
333         Вызывает UE_STATIC_ASSERT_WARN((std::is_base_of_v<From, To>), "Attempting to use Cast<> on types that are not related")
335       Если (Src.GetClass()->HasAnyCastFlag(UE::CoreUObject::Private::TCastFlags_V<To>))
337         Возвращает (To*)Src.Get()
342 Иначе
342   Если (TIsIInterface<To>::Value)
344     Объявляет — const UObject* SrcObj = UE::CoreUObject::Private::ResolveObjectHandleNoRead(Src.GetHandleRef());
345     Если (SrcObj)
347       Вызывает UE::CoreUObject::Private::OnHandleRead(SrcObj)
348       Возвращает (To*)Src.Get()->GetInterfaceAddress(To::UClassType::StaticClass())
351   Иначе
351     Если (std::is_base_of_v<To, From>)
353       Если (Src)
355         Возвращает (To*)Src.Get()
358     Иначе
360       Ветка препроцессора — #if UE_ENABLE_UNRELATED_CAST_WARNINGS
361         Вызывает UE_STATIC_ASSERT_WARN((std::is_base_of_v<From, To>), "Attempting to use Cast<> on types that are not related")
363       Если (Src && Src.IsA<To>())
365         Возвращает (To*)Src.Get()
369 Возвращает nullptr
```

<a id="sym-1253771"></a>

## ExactCast

Source/Runtime/CoreUObject/Public/Templates/Casts.h, строка 373 · function

```
TCopyQualifiersFromTo_T<From,To> * ExactCast(const TObjectPtr<From> & Src)
```

AST · строки 373–384

```
375 Операция — static_assert(sizeof(To) > 0, "Attempting to cast to an incomplete type");
377 Объявляет — UObject* SrcObj = UE::CoreUObject::Private::ResolveObjectHandleNoRead(((const FObjectPtr&)Src).GetHandleRef());
378 Если (SrcObj && (SrcObj->GetClass() == To::StaticClass()))
380   Вызывает UE::CoreUObject::Private::OnHandleRead(SrcObj)
381   Возвращает (To*)SrcObj
383 Возвращает nullptr
```

<a id="sym-1253772"></a>

## CastChecked

Source/Runtime/CoreUObject/Public/Templates/Casts.h, строка 387 · function

```
TCopyQualifiersFromTo_T<From,To> * CastChecked(const TObjectPtr<From> & Src,ECastCheckedType::Type CheckType=ECastCheckedType::NullChecked)
```

AST · строки 387–425

```
389 Операция — static_assert(sizeof(From) > 0 && sizeof(To) > 0, "Attempting to cast between incomplete types");
391 Ветка препроцессора — #if DO_CHECK
392   Если (Src)
394     Объявляет — auto* Result = Cast<To>(Src);
395     Если (!Result)
397       Вызывает CastLogError(*GetFullNameForCastLogError(Src.Get()), *GetTypeName<To>())
400     Возвращает Result
403   Если (CheckType == ECastCheckedType::NullChecked)
405     Вызывает CastLogError(TEXT("nullptr"), *GetTypeName<To>())
408   Возвращает nullptr
409   Ветка препроцессора — #else
410     Если (UE_USE_CAST_FLAGS && UE::CoreUObject::Private::TCastFlags_V<To> != CASTCLASS_None)
412       Возвращает (To*)((const FObjectPtr&)Src).Get()
414     Иначе
414       Если (TIsIInterface<To>::Value)
416         Объявляет — UObject* SrcObj = UE::CoreUObject::Private::ResolveObjectHandleNoRead(((const FObjectPtr&)Src).GetHandleRef());
417         Вызывает UE::CoreUObject::Private::OnHandleRead(SrcObj)
418         Возвращает (To*)((const FObjectPtr&)Src).Get()->GetInterfaceAddress(To::UClassType::StaticClass())
420       Иначе
422         Возвращает (To*)((const FObjectPtr&)Src).Get()
```

<a id="sym-1253773"></a>

## Cast

Source/Runtime/CoreUObject/Public/Templates/Casts.h, строка 429 · function

```
UE_FORCEINLINE_HINT TCopyQualifiersFromTo_T<From,To> * Cast(const TSubclassOf<From> & Src)
```

Границы Ctags · строки 429–432

```
431 Возвращает Cast<To>(*Src)
```

<a id="sym-1253774"></a>

## CastChecked

Source/Runtime/CoreUObject/Public/Templates/Casts.h, строка 434 · function

```
UE_FORCEINLINE_HINT TCopyQualifiersFromTo_T<From,To> * CastChecked(const TSubclassOf<From> & Src)
```

Границы Ctags · строки 434–437

```
436 Возвращает CastChecked<To>(*Src)
```

<a id="sym-1253775"></a>

## CastChecked

Source/Runtime/CoreUObject/Public/Templates/Casts.h, строка 439 · function

```
UE_FORCEINLINE_HINT TCopyQualifiersFromTo_T<From,To> * CastChecked(const TSubclassOf<From> & Src,ECastCheckedType::Type CheckType)
```

Границы Ctags · строки 439–442

```
441 Возвращает CastChecked<To>(*Src, CheckType)
```

<a id="sym-1253776"></a>

## Cast

Source/Runtime/CoreUObject/Public/Templates/Casts.h, строка 447 · function

```
decltype(Cast<T> ((U)Ptr)) Cast(TNotNull<U> Ptr)
```

AST · строки 447–450

```
449 Возвращает Cast<T>((U)Ptr)
```

<a id="sym-1253777"></a>

## ExactCast

Source/Runtime/CoreUObject/Public/Templates/Casts.h, строка 452 · function

```
decltype(ExactCast<T> ((U)Ptr)) ExactCast(TNotNull<U> Ptr)
```

AST · строки 452–455

```
454 Возвращает ExactCast<T>((U)Ptr)
```

<a id="sym-1253778"></a>

## CastChecked

Source/Runtime/CoreUObject/Public/Templates/Casts.h, строка 457 · function

```
decltype(CastChecked<T> ((U)Ptr)) CastChecked(TNotNull<U> Ptr)
```

AST · строки 457–460

```
459 Возвращает CastChecked<T>((U)Ptr)
```

<a id="sym-1253779"></a>

## CastChecked

Source/Runtime/CoreUObject/Public/Templates/Casts.h, строка 462 · function

```
decltype(CastChecked<T> ((U)Ptr,CheckType)) CastChecked(TNotNull<U> Ptr,ECastCheckedType::Type CheckType)
```

AST · строки 462–465

```
464 Возвращает CastChecked<T>((U)Ptr, CheckType)
```

<a id="sym-1253780"></a>

## UE::CoreUObject::Private::DynamicCast

Source/Runtime/CoreUObject/Public/Templates/Casts.h, строка 544 · function

```
To UE::CoreUObject::Private::DynamicCast(From * Arg)
```

AST · строки 544–567

```
546 Операция — using ToValueType = std::remove_pointer_t<To>;
548 Если (!std::is_pointer_v<To> || !TIsCastable<From>::Value || !TIsCastable<ToValueType>::Value)
550   Возвращает dynamic_cast<To>(Arg)
552 Иначе
555   Операция — static_assert(!TLosesQualifiersFromTo_V<From, ToValueType>, "Conversion loses qualifiers");
557   Если (std::is_void_v<ToValueType>)
560     Возвращает Cast<UObject>(Arg)
562   Иначе
564     Возвращает Cast<ToValueType>(Arg)
```

<a id="sym-1253781"></a>

## UE::CoreUObject::Private::DynamicCast

Source/Runtime/CoreUObject/Public/Templates/Casts.h, строка 570 · function

```
To UE::CoreUObject::Private::DynamicCast(From && Arg)
```

AST · строки 570–591

```
572 Операция — using FromValueType = std::remove_reference_t<From>;
573 Операция — using ToValueType = std::remove_reference_t<To>;
575 Если (!TIsCastable<FromValueType>::Value || !TIsCastable<ToValueType>::Value)
578   Возвращает dynamic_cast<To>(Arg)
580 Иначе
583   Операция — static_assert(!TLosesQualifiersFromTo_V<FromValueType, ToValueType>, "Conversion loses qualifiers");
587   Операция — static_assert(std::is_lvalue_reference_v<From> || std::is_rvalue_reference_v<To>, "Cannot dynamic_cast from an rvalue to a non-rvalue reference");
589   Возвращает Forward<To>(*CastChecked<ToValueType>(&Arg))
```

<a id="sym-1253782"></a>

## TNonNullSubclassOf::TNonNullSubclassOf

Source/Runtime/CoreUObject/Public/Templates/NonNullSubclassOf.h, строка 24 · function

```
UE_FORCEINLINE_HINT TNonNullSubclassOf::TNonNullSubclassOf(EDefaultConstructNonNullSubclassOf)
```

Границы Ctags · строки 24–27

```
26 Пустое тело функции.
```

<a id="sym-1253783"></a>

## TNonNullSubclassOf::TNonNullSubclassOf

Source/Runtime/CoreUObject/Public/Templates/NonNullSubclassOf.h, строка 33 · function

```
TNonNullSubclassOf::TNonNullSubclassOf(PtrType * From)
```

AST · строки 33–37

```
34 Инициализирует — : Super(From)
36 Вызывает checkf(From, TEXT("Initializing TNonNullSubclassOf with null"))
```

<a id="sym-1253784"></a>

## TNonNullSubclassOf::TNonNullSubclassOf

Source/Runtime/CoreUObject/Public/Templates/NonNullSubclassOf.h, строка 44 · function

```
UE_FORCEINLINE_HINT TNonNullSubclassOf::TNonNullSubclassOf(const TSubclassOf<U> & From)
```

Границы Ctags · строки 44–47

```
46 Пустое тело функции.
```

<a id="sym-1253785"></a>

## TNonNullSubclassOf::operator =

Source/Runtime/CoreUObject/Public/Templates/NonNullSubclassOf.h, строка 55 · function

```
TNonNullSubclassOf & TNonNullSubclassOf::operator =(const TSubclassOf<U> & From)
```

Границы Ctags · строки 55–60

```
57 Вызывает checkf(*From, TEXT("Assigning null to TNonNullSubclassOf"))
58 Вызывает Super::operator=(From)
59 Возвращает *this
```

<a id="sym-1253786"></a>

## TNonNullSubclassOf::operator =

Source/Runtime/CoreUObject/Public/Templates/NonNullSubclassOf.h, строка 64 · function

```
TNonNullSubclassOf & TNonNullSubclassOf::operator =(PtrType * From)
```

Границы Ctags · строки 64–69

```
66 Вызывает checkf(From, TEXT("Assigning null to TNonNullSubclassOf"))
67 Вызывает Super::operator=(From)
68 Возвращает *this
```

<a id="sym-1253787"></a>

## TNonNullSubclassOf::TNonNullSubclassOf

Source/Runtime/CoreUObject/Public/Templates/NonNullSubclassOf.h, строка 76 · function

```
UE_FORCEINLINE_HINT TNonNullSubclassOf::TNonNullSubclassOf(FIntrusiveUnsetOptionalState)
```

Границы Ctags · строки 76–79

```
78 Пустое тело функции.
```

<a id="sym-1253788"></a>

## TNonNullSubclassOf::operator ==

Source/Runtime/CoreUObject/Public/Templates/NonNullSubclassOf.h, строка 81 · function

```
UE_FORCEINLINE_HINT bool TNonNullSubclassOf::operator ==(FIntrusiveUnsetOptionalState) const
```

AST · строки 81–84

```
83 Возвращает Super::Get() == nullptr
```

<a id="sym-1253789"></a>

## FSubScriptStructOf::FSubScriptStructOf

Source/Runtime/CoreUObject/Public/Templates/SubScriptStructOf.h, строка 24 · prototype

```
FSubScriptStructOf::FSubScriptStructOf()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1253790"></a>

## FSubScriptStructOf::FSubScriptStructOf

Source/Runtime/CoreUObject/Public/Templates/SubScriptStructOf.h, строка 27 · function

```
UE_REWRITE FSubScriptStructOf::FSubScriptStructOf(UScriptStruct * From)
```

Границы Ctags · строки 27–30

```
29 Пустое тело функции.
```

<a id="sym-1253791"></a>

## FSubScriptStructOf::operator =

Source/Runtime/CoreUObject/Public/Templates/SubScriptStructOf.h, строка 33 · function

```
UE_REWRITE FSubScriptStructOf & FSubScriptStructOf::operator =(UScriptStruct * From)
```

Границы Ctags · строки 33–37

```
35 Записывает в ScriptStruct значение From
36 Возвращает *this
```

<a id="sym-1253792"></a>

## FSubScriptStructOf::operator *

Source/Runtime/CoreUObject/Public/Templates/SubScriptStructOf.h, строка 40 · function

```
UE_REWRITE UScriptStruct * FSubScriptStructOf::operator *() const
```

AST · строки 40–43

```
42 Возвращает ScriptStruct
```

<a id="sym-1253793"></a>

## FSubScriptStructOf::Get

Source/Runtime/CoreUObject/Public/Templates/SubScriptStructOf.h, строка 46 · function

```
UE_REWRITE UScriptStruct * FSubScriptStructOf::Get() const
```

AST · строки 46–49

```
48 Возвращает **this
```

<a id="sym-1253794"></a>

## FSubScriptStructOf::operator ->

Source/Runtime/CoreUObject/Public/Templates/SubScriptStructOf.h, строка 52 · function

```
UE_REWRITE UScriptStruct * FSubScriptStructOf::operator ->() const
```

AST · строки 52–55

```
54 Возвращает **this
```

<a id="sym-1253795"></a>

## FSubScriptStructOf::operator UScriptStruct*

Source/Runtime/CoreUObject/Public/Templates/SubScriptStructOf.h, строка 58 · function

```
UE_REWRITE FSubScriptStructOf::operator UScriptStruct*() const
```

AST · строки 58–61

```
60 Возвращает **this
```

<a id="sym-1253796"></a>

## FSubScriptStructOf::Serialize

Source/Runtime/CoreUObject/Public/Templates/SubScriptStructOf.h, строка 63 · function

```
UE_REWRITE void FSubScriptStructOf::Serialize(FArchive & Ar)
```

AST · строки 63–66

```
65 Операция — Ar << ScriptStruct
```

<a id="sym-1253797"></a>

## FSubScriptStructOf::Serialize

Source/Runtime/CoreUObject/Public/Templates/SubScriptStructOf.h, строка 68 · function

```
UE_REWRITE void FSubScriptStructOf::Serialize(FStructuredArchiveSlot & Slot)
```

AST · строки 68–71

```
70 Операция — Slot << ScriptStruct
```

<a id="sym-1253798"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/Templates/SubScriptStructOf.h, строка 73 · function

```
uint32 GetTypeHash(const FSubScriptStructOf & SubScriptStructOf)
```

Возвращает результат GetTypeHash с аргументами SubScriptStructOf.ScriptStruct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает GetTypeHash(SubScriptStructOf.ScriptStruct)
```

<a id="sym-1253799"></a>

## TSubScriptStructOf::TSubScriptStructOf

Source/Runtime/CoreUObject/Public/Templates/SubScriptStructOf.h, строка 114 · prototype

```
TSubScriptStructOf::TSubScriptStructOf()
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1253800"></a>

## TSubScriptStructOf::TSubScriptStructOf

Source/Runtime/CoreUObject/Public/Templates/SubScriptStructOf.h, строка 117 · function

```
UE_REWRITE TSubScriptStructOf::TSubScriptStructOf(UScriptStruct * From)
```

Границы Ctags · строки 117–120

```
119 Пустое тело функции.
```

<a id="sym-1253801"></a>

## TSubScriptStructOf::TSubScriptStructOf

Source/Runtime/CoreUObject/Public/Templates/SubScriptStructOf.h, строка 125 · function

```
requires (UE::CConvertibleTo<U,UScriptStruct * > &&!TIsTSubScriptStructOf_V<std::decay_t<U>>)UE_REWRITE TSubScriptStructOf::TSubScriptStructOf(U && From)
```

Границы Ctags · строки 125–128

```
127 Пустое тело функции.
```

<a id="sym-1253802"></a>

## TSubScriptStructOf::TSubScriptStructOf

Source/Runtime/CoreUObject/Public/Templates/SubScriptStructOf.h, строка 132 · function

```
UE_REWRITE TSubScriptStructOf::TSubScriptStructOf(const TSubScriptStructOf<U> & Other)
```

Передаёт управление IWYU_MARKUP_IMPLICIT_CAST с аргументами U, T. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 132–136

```
135 Вызывает IWYU_MARKUP_IMPLICIT_CAST(U, T)
```

<a id="sym-1253803"></a>

## TSubScriptStructOf::operator =

Source/Runtime/CoreUObject/Public/Templates/SubScriptStructOf.h, строка 140 · function

```
UE_REWRITE TSubScriptStructOf & TSubScriptStructOf::operator =(const TSubScriptStructOf<U> & From)
```

Границы Ctags · строки 140–145

```
142 Вызывает IWYU_MARKUP_IMPLICIT_CAST(U, T)
143 Вызывает FSubScriptStructOf::operator=(From.Get())
144 Возвращает *this
```

<a id="sym-1253804"></a>

## TSubScriptStructOf::operator =

Source/Runtime/CoreUObject/Public/Templates/SubScriptStructOf.h, строка 148 · function

```
UE_REWRITE TSubScriptStructOf & TSubScriptStructOf::operator =(UScriptStruct * From)
```

Границы Ctags · строки 148–152

```
150 Вызывает FSubScriptStructOf::operator=(From)
151 Возвращает *this
```

<a id="sym-1253805"></a>

## TSubScriptStructOf::operator =

Source/Runtime/CoreUObject/Public/Templates/SubScriptStructOf.h, строка 157 · function

```
requires (UE::CConvertibleTo<U,UScriptStruct * > &&!TIsTSubScriptStructOf_V<std::decay_t<U>>)UE_REWRITE TSubScriptStructOf & TSubScriptStructOf::operator =(U && From)
```

Границы Ctags · строки 157–161

```
159 Вызывает FSubScriptStructOf::operator=(From.Get())
160 Возвращает *this
```

<a id="sym-1253806"></a>

## TSubScriptStructOf::operator *

Source/Runtime/CoreUObject/Public/Templates/SubScriptStructOf.h, строка 164 · function

```
UE_REWRITE UScriptStruct * TSubScriptStructOf::operator *() const
```

AST · строки 164–172

```
166 Объявляет — UScriptStruct* Local = FSubScriptStructOf::Get();
167 Если (!Local || !Local->IsChildOf(T::StaticStruct()))
169   Возвращает nullptr
171 Возвращает Local
```

<a id="sym-1253807"></a>

## TSubScriptStructOf::Get

Source/Runtime/CoreUObject/Public/Templates/SubScriptStructOf.h, строка 175 · function

```
UE_REWRITE UScriptStruct * TSubScriptStructOf::Get() const
```

AST · строки 175–178

```
177 Возвращает **this
```

<a id="sym-1253808"></a>

## TSubScriptStructOf::operator ->

Source/Runtime/CoreUObject/Public/Templates/SubScriptStructOf.h, строка 181 · function

```
UE_REWRITE UScriptStruct * TSubScriptStructOf::operator ->() const
```

AST · строки 181–184

```
183 Возвращает **this
```

<a id="sym-1253809"></a>

## TSubScriptStructOf::operator UScriptStruct*

Source/Runtime/CoreUObject/Public/Templates/SubScriptStructOf.h, строка 187 · function

```
UE_REWRITE TSubScriptStructOf::operator UScriptStruct*() const
```

AST · строки 187–190

```
189 Возвращает **this
```

<a id="sym-1253810"></a>

## TSubclassOf::TSubclassOf

Source/Runtime/CoreUObject/Public/Templates/SubclassOf.h, строка 25 · prototype

```
TSubclassOf::TSubclassOf()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1253811"></a>

## TSubclassOf::TSubclassOf

Source/Runtime/CoreUObject/Public/Templates/SubclassOf.h, строка 26 · prototype

```
TSubclassOf::TSubclassOf(TSubclassOf &&)
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1253812"></a>

## TSubclassOf::TSubclassOf

Source/Runtime/CoreUObject/Public/Templates/SubclassOf.h, строка 27 · prototype

```
TSubclassOf::TSubclassOf(const TSubclassOf &)
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1253813"></a>

## TSubclassOf::operator =

Source/Runtime/CoreUObject/Public/Templates/SubclassOf.h, строка 28 · prototype

```
TSubclassOf & TSubclassOf::operator =(TSubclassOf &&)
```

Явное объявление · строки 28–28

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1253814"></a>

## TSubclassOf::operator =

Source/Runtime/CoreUObject/Public/Templates/SubclassOf.h, строка 29 · prototype

```
TSubclassOf & TSubclassOf::operator =(const TSubclassOf &)
```

Явное объявление · строки 29–29

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1253815"></a>

## TSubclassOf::~TSubclassOf

Source/Runtime/CoreUObject/Public/Templates/SubclassOf.h, строка 30 · prototype

```
TSubclassOf::~TSubclassOf()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1253816"></a>

## TSubclassOf::TSubclassOf

Source/Runtime/CoreUObject/Public/Templates/SubclassOf.h, строка 33 · function

```
UE_FORCEINLINE_HINT TSubclassOf::TSubclassOf(UClass * From)
```

Границы Ctags · строки 33–36

```
35 Пустое тело функции.
```

<a id="sym-1253817"></a>

## TSubclassOf::TSubclassOf

Source/Runtime/CoreUObject/Public/Templates/SubclassOf.h, строка 46 · function

```
UE_FORCEINLINE_HINT TSubclassOf::TSubclassOf(U && From)
```

Границы Ctags · строки 46–49

```
48 Пустое тело функции.
```

<a id="sym-1253818"></a>

## TSubclassOf::TSubclassOf

Source/Runtime/CoreUObject/Public/Templates/SubclassOf.h, строка 56 · function

```
TSubclassOf::TSubclassOf(const TSubclassOf<OtherT> & Other)
```

AST · строки 56–60

```
57 Инициализирует — : Class(Other.Class)
59 Вызывает IWYU_MARKUP_IMPLICIT_CAST(OtherT, T)
```

<a id="sym-1253819"></a>

## TSubclassOf::operator =

Source/Runtime/CoreUObject/Public/Templates/SubclassOf.h, строка 67 · function

```
TSubclassOf & TSubclassOf::operator =(const TSubclassOf<OtherT> & Other)
```

Границы Ctags · строки 67–72

```
69 Вызывает IWYU_MARKUP_IMPLICIT_CAST(OtherT, T)
70 Записывает в Class значение Other.Class
71 Возвращает *this
```

<a id="sym-1253820"></a>

## TSubclassOf::operator =

Source/Runtime/CoreUObject/Public/Templates/SubclassOf.h, строка 75 · function

```
TSubclassOf & TSubclassOf::operator =(UClass * From)
```

Границы Ctags · строки 75–79

```
77 Записывает в Class значение From
78 Возвращает *this
```

<a id="sym-1253821"></a>

## TSubclassOf::operator =

Source/Runtime/CoreUObject/Public/Templates/SubclassOf.h, строка 89 · function

```
TSubclassOf & TSubclassOf::operator =(U && From)
```

Границы Ctags · строки 89–93

```
91 Записывает в Class значение From
92 Возвращает *this
```

<a id="sym-1253822"></a>

## TSubclassOf::operator *

Source/Runtime/CoreUObject/Public/Templates/SubclassOf.h, строка 96 · function

```
UClass * TSubclassOf::operator *() const
```

AST · строки 96–103

```
98 Если (!Class || !Class->IsChildOf(T::StaticClass()))
100   Возвращает nullptr
102 Возвращает Class
```

<a id="sym-1253823"></a>

## TSubclassOf::Get

Source/Runtime/CoreUObject/Public/Templates/SubclassOf.h, строка 106 · function

```
UE_FORCEINLINE_HINT UClass * TSubclassOf::Get() const
```

AST · строки 106–109

```
108 Возвращает **this
```

<a id="sym-1253824"></a>

## TSubclassOf::operator ->

Source/Runtime/CoreUObject/Public/Templates/SubclassOf.h, строка 112 · function

```
UE_FORCEINLINE_HINT UClass * TSubclassOf::operator ->() const
```

AST · строки 112–115

```
114 Возвращает **this
```

<a id="sym-1253825"></a>

## TSubclassOf::operator UClass*

Source/Runtime/CoreUObject/Public/Templates/SubclassOf.h, строка 118 · function

```
UE_FORCEINLINE_HINT TSubclassOf::operator UClass*() const
```

AST · строки 118–121

```
120 Возвращает **this
```

<a id="sym-1253826"></a>

## TSubclassOf::GetDefaultObject

Source/Runtime/CoreUObject/Public/Templates/SubclassOf.h, строка 128 · function

```
T * TSubclassOf::GetDefaultObject() const
```

AST · строки 128–137

```
130 Объявляет — UObject* Result = nullptr;
131 Если (Class)
133   Записывает в Result значение Class->GetDefaultObject()
134   Вызывает check(Result && Result->IsA(T::StaticClass()))
136 Возвращает (T*)Result
```

<a id="sym-1253827"></a>

## TSubclassOf::Serialize

Source/Runtime/CoreUObject/Public/Templates/SubclassOf.h, строка 139 · function

```
UE_FORCEINLINE_HINT void TSubclassOf::Serialize(FArchive & Ar)
```

AST · строки 139–142

```
141 Операция — Ar << Class
```

<a id="sym-1253828"></a>

## TSubclassOf::Serialize

Source/Runtime/CoreUObject/Public/Templates/SubclassOf.h, строка 144 · function

```
UE_FORCEINLINE_HINT void TSubclassOf::Serialize(FStructuredArchiveSlot & Slot)
```

AST · строки 144–147

```
146 Операция — Slot << Class
```

<a id="sym-1253829"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/Templates/SubclassOf.h, строка 149 · function

```
uint32 GetTypeHash(const TSubclassOf & SubclassOf)
```

Возвращает результат GetTypeHash с аргументами SubclassOf.Class. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает GetTypeHash(SubclassOf.Class)
```

<a id="sym-1253830"></a>

## TSubclassOf::GetGCPtr

Source/Runtime/CoreUObject/Public/Templates/SubclassOf.h, строка 154 · function

```
TObjectPtr<UClass> & TSubclassOf::GetGCPtr()
```

Границы Ctags · строки 154–157

```
156 Возвращает Class
```

<a id="sym-1253831"></a>

## TSubclassOf::DebugAccessRawClassPtr

Source/Runtime/CoreUObject/Public/Templates/SubclassOf.h, строка 162 · function

```
UClass * TSubclassOf::DebugAccessRawClassPtr() const
```

AST · строки 162–165

```
164 Возвращает Class
```

<a id="sym-1253832"></a>

## operator <<

Source/Runtime/CoreUObject/Public/Templates/SubclassOf.h, строка 179 · function

```
FArchive & operator <<(FArchive & Ar,TSubclassOf<T> & SubclassOf)
```

Границы Ctags · строки 179–183

```
181 Вызывает SubclassOf.Serialize(Ar)
182 Возвращает Ar
```

<a id="sym-1253833"></a>

## operator <<

Source/Runtime/CoreUObject/Public/Templates/SubclassOf.h, строка 186 · function

```
void operator <<(FStructuredArchiveSlot Slot,TSubclassOf<T> & SubclassOf)
```

Передаёт управление SubclassOf.Serialize с аргументами Slot. Сам вызов записан как отдельная инструкция.

AST · строки 186–189

```
188 Вызывает SubclassOf.Serialize(Slot)
```

<a id="sym-1253834"></a>

## TSubclassOfField::TSubclassOfField

Source/Runtime/CoreUObject/Public/Templates/SubclassOfField.h, строка 35 · prototype

```
TSubclassOfField::TSubclassOfField()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1253835"></a>

## TSubclassOfField::TSubclassOfField

Source/Runtime/CoreUObject/Public/Templates/SubclassOfField.h, строка 36 · prototype

```
TSubclassOfField::TSubclassOfField(TSubclassOfField &&)
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1253836"></a>

## TSubclassOfField::TSubclassOfField

Source/Runtime/CoreUObject/Public/Templates/SubclassOfField.h, строка 37 · prototype

```
TSubclassOfField::TSubclassOfField(const TSubclassOfField &)
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1253837"></a>

## TSubclassOfField::operator =

Source/Runtime/CoreUObject/Public/Templates/SubclassOfField.h, строка 38 · prototype

```
TSubclassOfField & TSubclassOfField::operator =(TSubclassOfField &&)
```

Явное объявление · строки 38–38

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1253838"></a>

## TSubclassOfField::operator =

Source/Runtime/CoreUObject/Public/Templates/SubclassOfField.h, строка 39 · prototype

```
TSubclassOfField & TSubclassOfField::operator =(const TSubclassOfField &)
```

Явное объявление · строки 39–39

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1253839"></a>

## TSubclassOfField::~TSubclassOfField

Source/Runtime/CoreUObject/Public/Templates/SubclassOfField.h, строка 40 · prototype

```
TSubclassOfField::~TSubclassOfField()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1253840"></a>

## TSubclassOfField::TSubclassOfField

Source/Runtime/CoreUObject/Public/Templates/SubclassOfField.h, строка 43 · function

```
UE_FORCEINLINE_HINT TSubclassOfField::TSubclassOfField(FFieldClass * From)
```

Границы Ctags · строки 43–46

```
45 Пустое тело функции.
```

<a id="sym-1253841"></a>

## TSubclassOfField::TSubclassOfField

Source/Runtime/CoreUObject/Public/Templates/SubclassOfField.h, строка 56 · function

```
UE_FORCEINLINE_HINT TSubclassOfField::TSubclassOfField(U && From)
```

Границы Ctags · строки 56–59

```
58 Пустое тело функции.
```

<a id="sym-1253842"></a>

## TSubclassOfField::TSubclassOfField

Source/Runtime/CoreUObject/Public/Templates/SubclassOfField.h, строка 66 · function

```
UE_FORCEINLINE_HINT TSubclassOfField::TSubclassOfField(const TSubclassOfField<OtherT> & Other)
```

Границы Ctags · строки 66–69

```
68 Пустое тело функции.
```

<a id="sym-1253843"></a>

## TSubclassOfField::operator =

Source/Runtime/CoreUObject/Public/Templates/SubclassOfField.h, строка 76 · function

```
TSubclassOfField & TSubclassOfField::operator =(const TSubclassOfField<OtherT> & Other)
```

Границы Ctags · строки 76–80

```
78 Записывает в Class значение Other.Class
79 Возвращает *this
```

<a id="sym-1253844"></a>

## TSubclassOfField::operator =

Source/Runtime/CoreUObject/Public/Templates/SubclassOfField.h, строка 83 · function

```
TSubclassOfField & TSubclassOfField::operator =(FFieldClass * From)
```

Границы Ctags · строки 83–87

```
85 Записывает в Class значение From
86 Возвращает *this
```

<a id="sym-1253845"></a>

## TSubclassOfField::operator =

Source/Runtime/CoreUObject/Public/Templates/SubclassOfField.h, строка 97 · function

```
TSubclassOfField & TSubclassOfField::operator =(U && From)
```

Границы Ctags · строки 97–101

```
99 Записывает в Class значение From
100 Возвращает *this
```

<a id="sym-1253846"></a>

## TSubclassOfField::operator *

Source/Runtime/CoreUObject/Public/Templates/SubclassOfField.h, строка 104 · function

```
FFieldClass * TSubclassOfField::operator *() const
```

AST · строки 104–111

```
106 Если (!Class || !Class->IsChildOf(T::StaticClass()))
108   Возвращает nullptr
110 Возвращает Class
```

<a id="sym-1253847"></a>

## TSubclassOfField::Get

Source/Runtime/CoreUObject/Public/Templates/SubclassOfField.h, строка 114 · function

```
UE_FORCEINLINE_HINT FFieldClass * TSubclassOfField::Get() const
```

AST · строки 114–117

```
116 Возвращает **this
```

<a id="sym-1253848"></a>

## TSubclassOfField::operator ->

Source/Runtime/CoreUObject/Public/Templates/SubclassOfField.h, строка 120 · function

```
UE_FORCEINLINE_HINT FFieldClass * TSubclassOfField::operator ->() const
```

AST · строки 120–123

```
122 Возвращает **this
```

<a id="sym-1253849"></a>

## TSubclassOfField::operator FFieldClass*

Source/Runtime/CoreUObject/Public/Templates/SubclassOfField.h, строка 126 · function

```
UE_FORCEINLINE_HINT TSubclassOfField::operator FFieldClass*() const
```

AST · строки 126–129

```
128 Возвращает **this
```

<a id="sym-1253850"></a>

## TSubclassOfField::GetDefaultObject

Source/Runtime/CoreUObject/Public/Templates/SubclassOfField.h, строка 136 · function

```
T * TSubclassOfField::GetDefaultObject() const
```

AST · строки 136–145

```
138 Объявляет — FField* Result = nullptr;
139 Если (Class)
141   Записывает в Result значение Class->GetDefaultObject()
142   Вызывает check(Result && Result->IsA(T::StaticClass()))
144 Возвращает (T*)Result
```

<a id="sym-1253851"></a>

## TSubclassOfField::Serialize

Source/Runtime/CoreUObject/Public/Templates/SubclassOfField.h, строка 147 · function

```
UE_FORCEINLINE_HINT void TSubclassOfField::Serialize(FArchive & Ar)
```

AST · строки 147–150

```
149 Операция — Ar << Class
```

<a id="sym-1253852"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/Templates/SubclassOfField.h, строка 152 · function

```
uint32 GetTypeHash(const TSubclassOfField & SubclassOf)
```

Возвращает результат GetTypeHash с аргументами SubclassOf.Class. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает GetTypeHash(SubclassOf.Class)
```

<a id="sym-1253853"></a>

## operator <<

Source/Runtime/CoreUObject/Public/Templates/SubclassOfField.h, строка 162 · function

```
FArchive & operator <<(FArchive & Ar,TSubclassOfField<T> & SubclassOf)
```

Границы Ctags · строки 162–166

```
164 Вызывает SubclassOf.Serialize(Ar)
165 Возвращает Ar
```

<a id="sym-1253854"></a>

## FArchiveCookContext::FArchiveCookContext

Source/Runtime/CoreUObject/Public/UObject/ArchiveCookContext.h, строка 27 · prototype

```
FArchiveCookContext::FArchiveCookContext(UPackage * InPackage,UE::Cook::ECookType InCookType,UE::Cook::ECookingDLC InCookingDLC,const ITargetPlatform * InTargetPlatform,UE::Cook::ICookInfo * InCookInfo)
```

[Разбор связанной реализации](symbols-1254.md#sym-1253864)

<a id="sym-1253855"></a>

## FArchiveCookContext::Reset

Source/Runtime/CoreUObject/Public/UObject/ArchiveCookContext.h, строка 30 · prototype

```
void FArchiveCookContext::Reset()
```

[Разбор связанной реализации](symbols-1254.md#sym-1253865)

<a id="sym-1253856"></a>

## FArchiveCookContext::GetCookTagList

Source/Runtime/CoreUObject/Public/UObject/ArchiveCookContext.h, строка 32 · prototype

```
FCookTagList * FArchiveCookContext::GetCookTagList()
```

[Разбор связанной реализации](symbols-1254.md#sym-1253866)

<a id="sym-1253857"></a>

## FArchiveCookContext::GetTargetPlatform

Source/Runtime/CoreUObject/Public/UObject/ArchiveCookContext.h, строка 33 · prototype

```
const ITargetPlatform * FArchiveCookContext::GetTargetPlatform() const
```

[Разбор связанной реализации](symbols-1254.md#sym-1253867)

<a id="sym-1253858"></a>

## FArchiveCookContext::IsCookByTheBook

Source/Runtime/CoreUObject/Public/UObject/ArchiveCookContext.h, строка 35 · prototype

```
bool FArchiveCookContext::IsCookByTheBook() const
```

[Разбор связанной реализации](symbols-1254.md#sym-1253868)

<a id="sym-1253859"></a>

## FArchiveCookContext::IsCookOnTheFly

Source/Runtime/CoreUObject/Public/UObject/ArchiveCookContext.h, строка 36 · prototype

```
bool FArchiveCookContext::IsCookOnTheFly() const
```

[Разбор связанной реализации](symbols-1254.md#sym-1253869)

<a id="sym-1253860"></a>

## FArchiveCookContext::IsCookTypeUnknown

Source/Runtime/CoreUObject/Public/UObject/ArchiveCookContext.h, строка 37 · prototype

```
bool FArchiveCookContext::IsCookTypeUnknown() const
```

[Разбор связанной реализации](symbols-1254.md#sym-1253870)

<a id="sym-1253861"></a>

## FArchiveCookContext::GetCookType

Source/Runtime/CoreUObject/Public/UObject/ArchiveCookContext.h, строка 38 · prototype

```
UE::Cook::ECookType FArchiveCookContext::GetCookType() const
```

[Разбор связанной реализации](symbols-1254.md#sym-1253871)

<a id="sym-1253862"></a>

## FArchiveCookContext::GetCookingDLC

Source/Runtime/CoreUObject/Public/UObject/ArchiveCookContext.h, строка 39 · prototype

```
UE::Cook::ECookingDLC FArchiveCookContext::GetCookingDLC() const
```

[Разбор связанной реализации](symbols-1254.md#sym-1253872)

<a id="sym-1253863"></a>

## FArchiveCookContext::GetCookInfo

Source/Runtime/CoreUObject/Public/UObject/ArchiveCookContext.h, строка 40 · prototype

```
UE::Cook::ICookInfo * FArchiveCookContext::GetCookInfo()
```

[Разбор связанной реализации](symbols-1254.md#sym-1253873)

<a id="sym-1253864"></a>

## FArchiveCookContext::FArchiveCookContext

Source/Runtime/CoreUObject/Public/UObject/ArchiveCookContext.h, строка 49 · function

```
FArchiveCookContext::FArchiveCookContext(UPackage * InPackage,UE::Cook::ECookType InCookType,UE::Cook::ECookingDLC InCookingDLC,const ITargetPlatform * InTargetPlatform,UE::Cook::ICookInfo * InCookInfo)
```

AST · строки 49–58

```
51 Инициализирует — : CookTagList(InPackage) , TargetPlatform(InTargetPlatform) , bCookTagListEnabled(InPackage && InCookType == UE::Cook::ECookType::ByTheBook) , CookType(InCookType) , CookingDLC(InCookingDLC) , CookInfo(InCookInfo)
57 Пустое тело функции.
```

<a id="sym-1253865"></a>

## FArchiveCookContext::Reset

Source/Runtime/CoreUObject/Public/UObject/ArchiveCookContext.h, строка 60 · function

```
void FArchiveCookContext::Reset()
```

Передаёт управление CookTagList.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает CookTagList.Reset()
```

<a id="sym-1253866"></a>

## FArchiveCookContext::GetCookTagList

Source/Runtime/CoreUObject/Public/UObject/ArchiveCookContext.h, строка 65 · function

```
FCookTagList * FArchiveCookContext::GetCookTagList()
```

AST · строки 65–68

```
67 Возвращает bCookTagListEnabled ? &CookTagList : nullptr
```

<a id="sym-1253867"></a>

## FArchiveCookContext::GetTargetPlatform

Source/Runtime/CoreUObject/Public/UObject/ArchiveCookContext.h, строка 70 · function

```
const ITargetPlatform * FArchiveCookContext::GetTargetPlatform() const
```

AST · строки 70–73

```
72 Возвращает TargetPlatform
```

<a id="sym-1253868"></a>

## FArchiveCookContext::IsCookByTheBook

Source/Runtime/CoreUObject/Public/UObject/ArchiveCookContext.h, строка 75 · function

```
bool FArchiveCookContext::IsCookByTheBook() const
```

Результат определяет оператор == для левого операнда CookType и правого операнда UE::Cook::ECookType::ByTheBook.

AST · строки 75–78

```
77 Возвращает CookType == UE::Cook::ECookType::ByTheBook
```

<a id="sym-1253869"></a>

## FArchiveCookContext::IsCookOnTheFly

Source/Runtime/CoreUObject/Public/UObject/ArchiveCookContext.h, строка 80 · function

```
bool FArchiveCookContext::IsCookOnTheFly() const
```

Результат определяет оператор == для левого операнда CookType и правого операнда UE::Cook::ECookType::OnTheFly.

AST · строки 80–83

```
82 Возвращает CookType == UE::Cook::ECookType::OnTheFly
```

<a id="sym-1253870"></a>

## FArchiveCookContext::IsCookTypeUnknown

Source/Runtime/CoreUObject/Public/UObject/ArchiveCookContext.h, строка 85 · function

```
bool FArchiveCookContext::IsCookTypeUnknown() const
```

Результат определяет оператор == для левого операнда CookType и правого операнда UE::Cook::ECookType::Unknown.

AST · строки 85–88

```
87 Возвращает CookType == UE::Cook::ECookType::Unknown
```

<a id="sym-1253871"></a>

## FArchiveCookContext::GetCookType

Source/Runtime/CoreUObject/Public/UObject/ArchiveCookContext.h, строка 90 · function

```
UE::Cook::ECookType FArchiveCookContext::GetCookType() const
```

AST · строки 90–93

```
92 Возвращает CookType
```

<a id="sym-1253872"></a>

## FArchiveCookContext::GetCookingDLC

Source/Runtime/CoreUObject/Public/UObject/ArchiveCookContext.h, строка 95 · function

```
UE::Cook::ECookingDLC FArchiveCookContext::GetCookingDLC() const
```

AST · строки 95–98

```
97 Возвращает CookingDLC
```

<a id="sym-1253873"></a>

## FArchiveCookContext::GetCookInfo

Source/Runtime/CoreUObject/Public/UObject/ArchiveCookContext.h, строка 100 · function

```
UE::Cook::ICookInfo * FArchiveCookContext::GetCookInfo()
```

AST · строки 100–103

```
102 Возвращает CookInfo
```

<a id="sym-1253874"></a>

## FAssetRegistryTagsContextData::FAssetRegistryTagsContextData

Source/Runtime/CoreUObject/Public/UObject/AssetRegistryTagsContext.h, строка 64 · prototype

```
FAssetRegistryTagsContextData::FAssetRegistryTagsContextData(const UObject * CallTarget,EAssetRegistryTagsCaller InCaller=EAssetRegistryTagsCaller::Uncategorized)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242098)

<a id="sym-1253875"></a>

## FAssetRegistryTagsContext::FAssetRegistryTagsContext

Source/Runtime/CoreUObject/Public/UObject/AssetRegistryTagsContext.h, строка 101 · prototype

```
FAssetRegistryTagsContext::FAssetRegistryTagsContext(FAssetRegistryTagsContextData & InData)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242099)

Комментарий исходника

```
This is an implicit constructor to reduce the boilerplate for calling GetAssetRegistryTags
```

<a id="sym-1253876"></a>

## FAssetRegistryTagsContext::FAssetRegistryTagsContext

Source/Runtime/CoreUObject/Public/UObject/AssetRegistryTagsContext.h, строка 102 · prototype

```
FAssetRegistryTagsContext::FAssetRegistryTagsContext(const FAssetRegistryTagsContext & Other)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242100)

<a id="sym-1253877"></a>

## FAssetRegistryTagsContext::GetCaller

Source/Runtime/CoreUObject/Public/UObject/AssetRegistryTagsContext.h, строка 104 · prototype

```
EAssetRegistryTagsCaller FAssetRegistryTagsContext::GetCaller() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242102)

<a id="sym-1253878"></a>

## FAssetRegistryTagsContext::GetObject

Source/Runtime/CoreUObject/Public/UObject/AssetRegistryTagsContext.h, строка 105 · prototype

```
const UObject * FAssetRegistryTagsContext::GetObject() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242101)

<a id="sym-1253879"></a>

## FAssetRegistryTagsContext::IsFullUpdate

Source/Runtime/CoreUObject/Public/UObject/AssetRegistryTagsContext.h, строка 108 · prototype

```
bool FAssetRegistryTagsContext::IsFullUpdate() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242103)

Комментарий исходника

```
Whether all tags should be calculated, as set by the creator of the context (e.g. SavePackage).
```

<a id="sym-1253880"></a>

## FAssetRegistryTagsContext::IsSaving

Source/Runtime/CoreUObject/Public/UObject/AssetRegistryTagsContext.h, строка 110 · prototype

```
bool FAssetRegistryTagsContext::IsSaving() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242104)

Комментарий исходника

```
Whether the call is coming from SavePackage. See functions below for determining what kind of save.
```

<a id="sym-1253881"></a>

## FAssetRegistryTagsContext::IsProceduralSave

Source/Runtime/CoreUObject/Public/UObject/AssetRegistryTagsContext.h, строка 116 · prototype

```
bool FAssetRegistryTagsContext::IsProceduralSave() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242105)

Комментарий исходника

```
Return whether the package is being saved due to a procedural save. False if not saving.
Any save without the possibility of user-generated edits to the package is a procedural save (Cooking, EditorDomain).
This allows us to add or update tags that only need to be modified in response to new user data.
```

<a id="sym-1253882"></a>

## FAssetRegistryTagsContext::IsCooking

Source/Runtime/CoreUObject/Public/UObject/AssetRegistryTagsContext.h, строка 118 · prototype

```
bool FAssetRegistryTagsContext::IsCooking() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242106)

Комментарий исходника

```
Report whether this is a save into a target-specific cooked format. False if not saving.
```

<a id="sym-1253883"></a>

## FAssetRegistryTagsContext::GetTargetPlatform

Source/Runtime/CoreUObject/Public/UObject/AssetRegistryTagsContext.h, строка 120 · prototype

```
const ITargetPlatform * FAssetRegistryTagsContext::GetTargetPlatform() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242107)

Комментарий исходника

```
Return the targetplatform of the save, if cooking. Null if not saving or not cooking.
```

<a id="sym-1253884"></a>

## FAssetRegistryTagsContext::IsCookByTheBook

Source/Runtime/CoreUObject/Public/UObject/AssetRegistryTagsContext.h, строка 126 · prototype

```
bool FAssetRegistryTagsContext::IsCookByTheBook() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242108)

Комментарий исходника

```
If IsCooking is true, reports whether the cook is CookByTheBook. @see FAssetRegistryTagsContext.
If IsCooking is false, returns false.
```

<a id="sym-1253885"></a>

## FAssetRegistryTagsContext::IsCookOnTheFly

Source/Runtime/CoreUObject/Public/UObject/AssetRegistryTagsContext.h, строка 131 · prototype

```
bool FAssetRegistryTagsContext::IsCookOnTheFly() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242109)

Комментарий исходника

```
If IsCooking is true, reports whether the cook is CookByTheBook. @see FAssetRegistryTagsContext.
If IsCooking is false, returns false.
```

<a id="sym-1253886"></a>

## FAssetRegistryTagsContext::IsCookTypeUnknown

Source/Runtime/CoreUObject/Public/UObject/AssetRegistryTagsContext.h, строка 136 · prototype

```
bool FAssetRegistryTagsContext::IsCookTypeUnknown() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242110)

Комментарий исходника

```
If IsCooking is true, reports whether the cook type is unknown and could be any type of cook.
If IsCooking is false, returns true.
```

<a id="sym-1253887"></a>

## FAssetRegistryTagsContext::GetCookType

Source/Runtime/CoreUObject/Public/UObject/AssetRegistryTagsContext.h, строка 141 · prototype

```
UE::Cook::ECookType FAssetRegistryTagsContext::GetCookType() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242111)

Комментарий исходника

```
If IsCooking is true, returns the cook type, @see FAssetRegistryTagsContext.
If IsCooking is false, returns ECookType::Unknown.
```

<a id="sym-1253888"></a>

## FAssetRegistryTagsContext::GetCookingDLC

Source/Runtime/CoreUObject/Public/UObject/AssetRegistryTagsContext.h, строка 146 · prototype

```
UE::Cook::ECookingDLC FAssetRegistryTagsContext::GetCookingDLC() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242112)

Комментарий исходника

```
If IsCooking is true, returns whether whether the cook is for a DLC rather than base game.
If IsCooking is false, returns ECookingDLC::Unknown.
```

<a id="sym-1253889"></a>

## FAssetRegistryTagsContext::FindOrAddTag

Source/Runtime/CoreUObject/Public/UObject/AssetRegistryTagsContext.h, строка 152 · prototype

```
UObject::FAssetRegistryTag & FAssetRegistryTagsContext::FindOrAddTag(FName TagName,bool * bOutAlreadyExists=nullptr)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242113)

Комментарий исходника

```
Output function: Add a tag if it does not already exist. Return reference to the existing tag and optionally
report whether it already existed. Issues an error and returns referenced to unused global if TagName is invalid.
```

<a id="sym-1253890"></a>

## FAssetRegistryTagsContext::FindTag

Source/Runtime/CoreUObject/Public/UObject/AssetRegistryTagsContext.h, строка 154 · prototype

```
UObject::FAssetRegistryTag * FAssetRegistryTagsContext::FindTag(FName TagName)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242114)

Комментарий исходника

```
Output function: Find a tag in the output if it already exists. Issues an error if TagName is invalid.
```

<a id="sym-1253891"></a>

## FAssetRegistryTagsContext::ContainsTag

Source/Runtime/CoreUObject/Public/UObject/AssetRegistryTagsContext.h, строка 156 · prototype

```
bool FAssetRegistryTagsContext::ContainsTag(FName TagName) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242115)

Комментарий исходника

```
Output function: Report whether a tag is already in the output. Issues an error if TagName is invalid.
```

<a id="sym-1253892"></a>

## FAssetRegistryTagsContext::AddTag

Source/Runtime/CoreUObject/Public/UObject/AssetRegistryTagsContext.h, строка 158 · prototype

```
void FAssetRegistryTagsContext::AddTag(UObject::FAssetRegistryTag TagResult)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242116)

Комментарий исходника

```
Output function: move the given tag into the results, overwriting previous result if it exists.
```

<a id="sym-1253893"></a>

## FAssetRegistryTagsContext::RemoveTag

Source/Runtime/CoreUObject/Public/UObject/AssetRegistryTagsContext.h, строка 160 · prototype

```
void FAssetRegistryTagsContext::RemoveTag(FName TagName)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242117)

Комментарий исходника

```
Removes the tag from the output.
```

<a id="sym-1253894"></a>

## FAssetRegistryTagsContext::GetNumTags

Source/Runtime/CoreUObject/Public/UObject/AssetRegistryTagsContext.h, строка 162 · prototype

```
int32 FAssetRegistryTagsContext::GetNumTags() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242118)

Комментарий исходника

```
Return the number of tags so far reported to the context, including CookTags.
```

<a id="sym-1253895"></a>

## FAssetRegistryTagsContext::EnumerateTags

Source/Runtime/CoreUObject/Public/UObject/AssetRegistryTagsContext.h, строка 164 · prototype

```
void FAssetRegistryTagsContext::EnumerateTags(TFunctionRef<void (const UObject::FAssetRegistryTag &)> Visitor) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242119)

Комментарий исходника

```
Pass each tag so far reported to the context into the provided Visitor, including CookTags.
```

<a id="sym-1253896"></a>

## FAssetRegistryTagsContext::WantsBundleResult

Source/Runtime/CoreUObject/Public/UObject/AssetRegistryTagsContext.h, строка 170 · prototype

```
bool FAssetRegistryTagsContext::WantsBundleResult() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242120)

Комментарий исходника

```
True if the caller wants the FAssetBundleData structure (if present) to be stored as a pointer.
If false, the FAssetBundleData structure should instead be converted to text and stored as a tag.
```

<a id="sym-1253897"></a>

## FAssetRegistryTagsContext::GetBundleResult

Source/Runtime/CoreUObject/Public/UObject/AssetRegistryTagsContext.h, строка 171 · prototype

```
const FAssetBundleData * FAssetRegistryTagsContext::GetBundleResult()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242121)

<a id="sym-1253898"></a>

## FAssetRegistryTagsContext::SetBundleResult

Source/Runtime/CoreUObject/Public/UObject/AssetRegistryTagsContext.h, строка 172 · prototype

```
void FAssetRegistryTagsContext::SetBundleResult(const FAssetBundleData * InBundleResult)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242122)

<a id="sym-1253899"></a>

## FAssetRegistryTagsContext::WantsCookTags

Source/Runtime/CoreUObject/Public/UObject/AssetRegistryTagsContext.h, строка 178 · prototype

```
bool FAssetRegistryTagsContext::WantsCookTags() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242123)

Комментарий исходника

```
Return whether the context is collecting cook tags. CookTag functions are noops if this returns
false. CookTags are only collected for CookByTheBook.
```

<a id="sym-1253900"></a>

## FAssetRegistryTagsContext::FindOrAddCookTag

Source/Runtime/CoreUObject/Public/UObject/AssetRegistryTagsContext.h, строка 181 · prototype

```
UObject::FAssetRegistryTag & FAssetRegistryTagsContext::FindOrAddCookTag(FName TagName,bool * bOutAlreadyExists)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242124)

Комментарий исходника

```
FindOrAddCookTag but for a cooktag. @see FindOrAddTag and @see FAssetRegistryTagsContext
```

<a id="sym-1253901"></a>

## FAssetRegistryTagsContext::FindCookTag

Source/Runtime/CoreUObject/Public/UObject/AssetRegistryTagsContext.h, строка 183 · prototype

```
UObject::FAssetRegistryTag * FAssetRegistryTagsContext::FindCookTag(FName TagName)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242125)

Комментарий исходника

```
FindTag but for a cooktag. @see FindTag and @see FAssetRegistryTagsContext
```

<a id="sym-1253902"></a>

## FAssetRegistryTagsContext::ContainsCookTag

Source/Runtime/CoreUObject/Public/UObject/AssetRegistryTagsContext.h, строка 185 · prototype

```
bool FAssetRegistryTagsContext::ContainsCookTag(FName TagName) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242126)

Комментарий исходника

```
ContainsTag but for a cooktag. @see ContainsTag and @see FAssetRegistryTagsContext
```

<a id="sym-1253903"></a>

## FAssetRegistryTagsContext::AddCookTag

Source/Runtime/CoreUObject/Public/UObject/AssetRegistryTagsContext.h, строка 187 · prototype

```
void FAssetRegistryTagsContext::AddCookTag(UObject::FAssetRegistryTag TagResult)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242127)

Комментарий исходника

```
AddTag but for a cooktag. @see AddTag and @see FAssetRegistryTagsContext
```

<a id="sym-1253904"></a>

## FAssetRegistryTagsContext::RemoveCookTag

Source/Runtime/CoreUObject/Public/UObject/AssetRegistryTagsContext.h, строка 189 · prototype

```
void FAssetRegistryTagsContext::RemoveCookTag(FName TagName)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242128)

Комментарий исходника

```
Removes the cooktag from the output.
```

<a id="sym-1253905"></a>

## FAssetRegistryTagsContext::TryValidateTagName

Source/Runtime/CoreUObject/Public/UObject/AssetRegistryTagsContext.h, строка 192 · prototype

```
bool FAssetRegistryTagsContext::TryValidateTagName(FName TagName) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242129)

<a id="sym-1253906"></a>

## FAssetRegistryTagsContext::TransformTagName

Source/Runtime/CoreUObject/Public/UObject/AssetRegistryTagsContext.h, строка 193 · prototype

```
FName FAssetRegistryTagsContext::TransformTagName(FName TagName,FStringView PrefixToAdd,bool bCreateNameIfDoesNotExist=true) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242130)

<a id="sym-1253907"></a>

## FAssetRegistryTagsContext::FindOrAddTagInternal

Source/Runtime/CoreUObject/Public/UObject/AssetRegistryTagsContext.h, строка 194 · prototype

```
UObject::FAssetRegistryTag & FAssetRegistryTagsContext::FindOrAddTagInternal(FName TagName,FStringView PrefixToAdd,bool * bOutAlreadyExists)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242131)

<a id="sym-1253908"></a>

## FAssetRegistryTagsContext::FindTagInternal

Source/Runtime/CoreUObject/Public/UObject/AssetRegistryTagsContext.h, строка 195 · prototype

```
UObject::FAssetRegistryTag * FAssetRegistryTagsContext::FindTagInternal(FName TagName,FStringView PrefixToAdd)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242132)

<a id="sym-1253909"></a>

## FAssetRegistryTagsContext::ContainsTagInternal

Source/Runtime/CoreUObject/Public/UObject/AssetRegistryTagsContext.h, строка 196 · prototype

```
bool FAssetRegistryTagsContext::ContainsTagInternal(FName TagName,FStringView PrefixToAdd) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242133)

<a id="sym-1253910"></a>

## FAssetRegistryTagsContext::AddTagInternal

Source/Runtime/CoreUObject/Public/UObject/AssetRegistryTagsContext.h, строка 197 · prototype

```
void FAssetRegistryTagsContext::AddTagInternal(UObject::FAssetRegistryTag && TagResult,FStringView PrefixToAdd)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242134)

<a id="sym-1253911"></a>

## FAssetRegistryTagsContext::RemoveTagInternal

Source/Runtime/CoreUObject/Public/UObject/AssetRegistryTagsContext.h, строка 198 · prototype

```
void FAssetRegistryTagsContext::RemoveTagInternal(FName TagName,FStringView PrefixToAdd)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242135)

<a id="sym-1253912"></a>

## UE::CoreUObject::Private::ConstructUClassPartials

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 124 · prototype

```
void UE::CoreUObject::Private::ConstructUClassPartials(UClass &)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248675)

<a id="sym-1253913"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 126 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogClass,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1253914"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 127 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogScriptSerialization,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1253915"></a>

## FRepRecord::FRepRecord

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 158 · function

```
FRepRecord::FRepRecord(FProperty * InProperty,int32 InIndex)
```

AST · строки 158–160

```
159 Инициализирует — : Property(InProperty), Index(InIndex)
160 Пустое тело функции.
```

<a id="sym-1253916"></a>

## UField::UField

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 184 · function

```
UField::UField(const FObjectInitializer & ObjectInitializer)
```

AST · строки 184–187

```
185 Инициализирует — : Super(ObjectInitializer)
186 Пустое тело функции.
```

<a id="sym-1253917"></a>

## UField::UField

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 189 · prototype

```
UField::UField(EStaticConstructor,EObjectFlags InFlags)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242146)

<a id="sym-1253918"></a>

## UField::UField

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 192 · function

```
UField::UField(UE::CodeGen::ConstInit::FObjectParams ObjectParams,UE::CodeGen::ConstInit::FUFieldParams FieldParams)
```

AST · строки 192–199

```
196 Инициализирует — : Super(ObjectParams) , Next(FieldParams.Next)
198 Пустое тело функции.
```

<a id="sym-1253919"></a>

## UField::~UField

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 202 · prototype

```
UField::~UField()
```

Явное объявление · строки 202–202

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1253920"></a>

## UField::Serialize

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 205 · prototype

```
void UField::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242154)

Комментарий исходника

```
UObject interface.
```

<a id="sym-1253921"></a>

## UField::PostLoad

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 206 · prototype

```
void UField::PostLoad()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242151)

<a id="sym-1253922"></a>

## UField::NeedsLoadForClient

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 207 · prototype

```
bool UField::NeedsLoadForClient() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242152)

<a id="sym-1253923"></a>

## UField::NeedsLoadForServer

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 208 · prototype

```
bool UField::NeedsLoadForServer() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242153)

<a id="sym-1253924"></a>

## UField::LinkCompiledInPointerFields

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 210 · prototype

```
void UField::LinkCompiledInPointerFields(UE::CoreUObject::Private::FCompiledInObjectLinker & Linker)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242594)

<a id="sym-1253925"></a>

## UField::AddCppProperty

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 214 · prototype

```
void UField::AddCppProperty(FProperty * Property)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242155)

Комментарий исходника

```
UField interface.
```

<a id="sym-1253926"></a>

## UField::Bind

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 215 · prototype

```
void UField::Bind()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242150)

<a id="sym-1253927"></a>

## UField::GetOwnerClass

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 218 · prototype

```
UClass * UField::GetOwnerClass() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242147)

Комментарий исходника

```
Goes up the outer chain to look for a UClass
```

<a id="sym-1253928"></a>

## UField::GetOwnerStruct

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 221 · prototype

```
UStruct * UField::GetOwnerStruct() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242148)

Комментарий исходника

```
Goes up the outer chain to look for a UStruct
```

<a id="sym-1253929"></a>

## UField::GetAuthoredName

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 228 · prototype

```
FString UField::GetAuthoredName() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242149)

Комментарий исходника

```
Returns a human readable string that was assigned to this field at creation. 
By default this is the same as GetName() but it can be overridden if that is an internal-only name.
This name is consistent in editor/cooked builds, is not localized, and is useful for data import/export.
```

<a id="sym-1253930"></a>

## UField::GetDisplayNameText

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 236 · prototype

```
FText UField::GetDisplayNameText() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242157)

Комментарий исходника

```
Finds the localized display name or native display name as a fallback.

@return The display name for this object.
```

<a id="sym-1253931"></a>

## UField::GetToolTipText

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 245 · prototype

```
FText UField::GetToolTipText(bool bShortTooltip=false) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242158)

Комментарий исходника

```
Finds the localized tooltip or native tooltip as a fallback.

@param bShortTooltip Look for a shorter version of the tooltip (falls back to the long tooltip if none was specified)

@return The tooltip for this object.
```

<a id="sym-1253932"></a>

## UField::FormatNativeToolTip

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 253 · prototype

```
void UField::FormatNativeToolTip(FString & ToolTipString,bool bRemoveExtraSections=true)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242159)

Комментарий исходника

```
Formats a source comment into the form we want to show in the editor, is used by GetToolTipText and anything else that will get a native tooltip 

@param ToolTipString			String parsed out of C++ headers that is modified in place
@param bRemoveExtraSections	If true, cut off the comment on first line separator or 2 empty lines in a row
```

<a id="sym-1253933"></a>

## UField::HasMetaData

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 263 · function

```
bool UField::HasMetaData(const TCHAR * Key) const
```

AST · строки 263–263

```
263 Возвращает FindMetaData(Key) != nullptr
```

<a id="sym-1253934"></a>

## UField::HasMetaData

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 264 · function

```
bool UField::HasMetaData(const FName & Key) const
```

AST · строки 264–264

```
264 Возвращает FindMetaData(Key) != nullptr
```

<a id="sym-1253935"></a>

## UField::FindMetaData

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 272 · prototype

```
const FString * UField::FindMetaData(const TCHAR * Key) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242160)

Комментарий исходника

```
Find the metadata value associated with the key

@param Key The key to lookup in the metadata
@return The value associated with the key if exists, null otherwise
```

<a id="sym-1253936"></a>

## UField::FindMetaData

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 273 · prototype

```
const FString * UField::FindMetaData(const FName & Key) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242161)

<a id="sym-1253937"></a>

## UField::GetMetaData

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 281 · prototype

```
const FString & UField::GetMetaData(const TCHAR * Key) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242162)

Комментарий исходника

```
Find the metadata value associated with the key

@param Key The key to lookup in the metadata
@return The value associated with the key
```

<a id="sym-1253938"></a>

## UField::GetMetaData

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 282 · prototype

```
const FString & UField::GetMetaData(const FName & Key) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242163)

<a id="sym-1253939"></a>

## UField::GetMetaDataText

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 292 · prototype

```
FText UField::GetMetaDataText(const TCHAR * MetaDataKey,const FTextKey LocalizationNamespace=FTextKey (),const FTextKey LocalizationKey=FTextKey ()) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242164)

Комментарий исходника

```
Find the metadata value associated with the key and localization namespace and key

@param Key						The key to lookup in the metadata
@param LocalizationNamespace		Namespace to lookup in the localization manager
@param LocalizationKey			Key to lookup in the localization manager
@return							Localized metadata if available, defaults to whatever is provided via GetMetaData
```

<a id="sym-1253940"></a>

## UField::GetMetaDataText

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 293 · prototype

```
FText UField::GetMetaDataText(const FName & MetaDataKey,const FTextKey LocalizationNamespace=FTextKey (),const FTextKey LocalizationKey=FTextKey ()) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242165)

<a id="sym-1253941"></a>

## UField::SetMetaData

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 301 · prototype

```
void UField::SetMetaData(const TCHAR * Key,const TCHAR * InValue)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242166)

Комментарий исходника

```
Sets the metadata value associated with the key

@param Key The key to lookup in the metadata
@return The value associated with the key
```

<a id="sym-1253942"></a>

## UField::SetMetaData

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 302 · prototype

```
void UField::SetMetaData(const FName & Key,const TCHAR * InValue)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242167)

<a id="sym-1253943"></a>

## UField::GetBoolMetaData

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 310 · function

```
bool UField::GetBoolMetaData(const TCHAR * Key) const
```

AST · строки 310–315

```
312 Объявляет — const FString& BoolString = GetMetaData(Key);
314 Возвращает (BoolString == "true")
```

<a id="sym-1253944"></a>

## UField::GetBoolMetaData

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 316 · function

```
bool UField::GetBoolMetaData(const FName & Key) const
```

AST · строки 316–321

```
318 Объявляет — const FString& BoolString = GetMetaData(Key);
320 Возвращает (BoolString == "true")
```

<a id="sym-1253945"></a>

## UField::GetIntMetaData

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 329 · function

```
int32 UField::GetIntMetaData(const TCHAR * Key) const
```

AST · строки 329–334

```
331 Объявляет — const FString& IntString = GetMetaData(Key);
332 Объявляет — int32 Value = FCString::Atoi(*IntString);
333 Возвращает Value
```

<a id="sym-1253946"></a>

## UField::GetIntMetaData

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 335 · function

```
int32 UField::GetIntMetaData(const FName & Key) const
```

AST · строки 335–340

```
337 Объявляет — const FString& IntString = GetMetaData(Key);
338 Объявляет — int32 Value = FCString::Atoi(*IntString);
339 Возвращает Value
```

<a id="sym-1253947"></a>

## UField::GetFloatMetaData

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 348 · function

```
float UField::GetFloatMetaData(const TCHAR * Key) const
```

AST · строки 348–353

```
350 Объявляет — const FString& FloatString = GetMetaData(Key);
351 Объявляет — float Value = FCString::Atof(*FloatString);
352 Возвращает Value
```

<a id="sym-1253948"></a>

## UField::GetFloatMetaData

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 354 · function

```
float UField::GetFloatMetaData(const FName & Key) const
```

AST · строки 354–359

```
356 Объявляет — const FString& FloatString = GetMetaData(Key);
357 Объявляет — float Value = FCString::Atof(*FloatString);
358 Возвращает Value
```

<a id="sym-1253949"></a>

## UField::GetClassMetaData

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 367 · prototype

```
UClass * UField::GetClassMetaData(const TCHAR * Key) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242168)

Комментарий исходника

```
Find the metadata value associated with the key
and return Class
@param Key The key to lookup in the metadata
@return the class value stored in the metadata.
```

<a id="sym-1253950"></a>

## UField::GetClassMetaData

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 368 · prototype

```
UClass * UField::GetClassMetaData(const FName & Key) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242169)

<a id="sym-1253951"></a>

## UField::RemoveMetaData

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 371 · prototype

```
void UField::RemoveMetaData(const TCHAR * Key)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242170)

Комментарий исходника

```
Clear any metadata associated with the key
```

<a id="sym-1253952"></a>

## UField::RemoveMetaData

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 372 · prototype

```
void UField::RemoveMetaData(const FName & Key)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242171)

<a id="sym-1253953"></a>

## UField::HasAnyCastFlags

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 375 · prototype

```
bool UField::HasAnyCastFlags(const uint64 InCastFlags) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242172)

<a id="sym-1253954"></a>

## UField::HasAllCastFlags

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 376 · prototype

```
bool UField::HasAllCastFlags(const uint64 InCastFlags) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242173)

<a id="sym-1253955"></a>

## UField::GetAssociatedFField

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 382 · prototype

```
FField * UField::GetAssociatedFField()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242174)

Комментарий исходника

```
Gets the FField object associated with this Field
```

<a id="sym-1253956"></a>

## UField::SetAssociatedFField

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 386 · prototype

```
void UField::SetAssociatedFField(FField * InField)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242175)

Комментарий исходника

```
Sets the FField object associated with this Field
```

<a id="sym-1253957"></a>

## FStructBaseChain::FStructBaseChain

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 409 · prototype

```
FStructBaseChain::FStructBaseChain()
```

Явное объявление · строки 409–409

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1253958"></a>

## FStructBaseChain::~FStructBaseChain

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 411 · prototype

```
FStructBaseChain::~FStructBaseChain()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242350)

<a id="sym-1253959"></a>

## FStructBaseChain::UE_NONCOPYABLE

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 412 · prototype

```
FStructBaseChain::UE_NONCOPYABLE(FStructBaseChain)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1253960"></a>

## FStructBaseChain::FStructBaseChain

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 416 · function

```
FStructBaseChain::FStructBaseChain(TArrayView<UE::CodeGen::ConstInit::TCompiledInObjectPtr<const FStructBaseChain>> InBases)
```

AST · строки 416–420

```
417 Инициализирует — : CompiledInBases(InBases.GetData()) , NumStructBasesInChainMinusOne(InBases.Num()-1)
419 Пустое тело функции.
```

<a id="sym-1253961"></a>

## FStructBaseChain::FStructBaseChain

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 423 · function

```
FStructBaseChain::FStructBaseChain(TArrayView<const FStructBaseChain * > InBases)
```

AST · строки 423–427

```
424 Инициализирует — : StructBaseChainArray(InBases.GetData()) , NumStructBasesInChainMinusOne(InBases.Num()-1)
426 Пустое тело функции.
```

<a id="sym-1253962"></a>

## FStructBaseChain::ReinitializeBaseChainArray

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 430 · prototype

```
void FStructBaseChain::ReinitializeBaseChainArray()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242351)

<a id="sym-1253963"></a>

## FStructBaseChain::IsChildOfUsingStructArray

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 432 · function

```
bool FStructBaseChain::IsChildOfUsingStructArray(const FStructBaseChain & Parent) const
```

AST · строки 432–436

```
434 Объявляет — int32 NumParentStructBasesInChainMinusOne = Parent.NumStructBasesInChainMinusOne;
435 Возвращает NumParentStructBasesInChainMinusOne <= NumStructBasesInChainMinusOne && StructBaseChainArray[NumParentStructBasesInChainMinusOne] == &Parent
```

<a id="sym-1253964"></a>

## UE::Private::AsStructBaseChain

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 456 · prototype

```
FStructBaseChain * UE::Private::AsStructBaseChain(UStruct * Struct)
```

[Разбор связанной реализации](symbols-1255.md#sym-1254043)

<a id="sym-1253965"></a>

## UStruct::GetSchemaHash

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 583 · prototype

```
const FBlake3Hash & UStruct::GetSchemaHash(bool bSkipEditorOnly) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242203)

Комментарий исходника

```
Get the Schema Hash for this struct - the hash of its property names and types.
```

<a id="sym-1253966"></a>

## UStruct::UStruct

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 595 · function

```
UStruct::UStruct(const FObjectInitializer & ObjectInitializer)
```

AST · строки 595–598

```
596 Инициализирует — : Super(ObjectInitializer)
597 Пустое тело функции.
```

<a id="sym-1253967"></a>

## UStruct::UStruct

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 599 · prototype

```
UStruct::UStruct(EStaticConstructor,int32 InSize,int32 InAlignment,EObjectFlags InFlags)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242178)

<a id="sym-1253968"></a>

## UStruct::UStruct

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 600 · prototype

```
UStruct::UStruct(UStruct * InSuperStruct,SIZE_T ParamsSize=0,SIZE_T Alignment=0)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242179)

<a id="sym-1253969"></a>

## UStruct::UStruct

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 601 · prototype

```
UStruct::UStruct(const FObjectInitializer & ObjectInitializer,UStruct * InSuperStruct,SIZE_T ParamsSize=0,SIZE_T Alignment=0)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242180)

<a id="sym-1253970"></a>

## UStruct::~UStruct

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 602 · prototype

```
UStruct::~UStruct()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242211)

<a id="sym-1253971"></a>

## UStruct::UStruct

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 604 · function

```
UStruct::UStruct(UE::CodeGen::ConstInit::FObjectParams ObjectParams,UE::CodeGen::ConstInit::FUFieldParams FieldParams,UE::CodeGen::ConstInit::FStructParams StructParams)
```

AST · строки 604–637

```
609 Инициализирует — : Super(ObjectParams, FieldParams) #if USTRUCT_FAST_ISCHILDOF_IMPL == USTRUCT_ISCHILDOF_STRUCTARRAY , FStructBaseChain(StructParams.BaseChain) #endif , SuperStruct(StructParams.Super) , Children(StructParams.FirstChild) , ChildProperties(StructParams.ChildProperties) , PropertiesSize(StructParams.PropertiesSize) , MinAlignment(StructParams.MinAlignment) #if WITH_METADATA , CompiledInMetaData(StructParams.MetaData) #else , Script(ConstEval) #endif , PropertyLink(nullptr) , RefLink(nullptr) , DestructorLink(nullptr) , PostConstructLink(nullptr) , ScriptAndPropertyObjectReferences(ConstEval) , UnresolvedScriptProperties(nullptr) #if WITH_EDITORONLY_DATA , PropertyWrappers(ConstEval) #endif #if WITH_EDITORONLY_DATA , FieldPathSerialNumber(0) , bHasAssetRegistrySearchableProperties(false)
636 Пустое тело функции.
```

<a id="sym-1253972"></a>

## UStruct::LinkCompiledInPointerFields

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 642 · prototype

```
void UStruct::LinkCompiledInPointerFields(UE::CoreUObject::Private::FCompiledInObjectLinker & Linker)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242595)

<a id="sym-1253973"></a>

## UStruct::Serialize

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 644 · prototype

```
void UStruct::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242215)

<a id="sym-1253974"></a>

## UStruct::Serialize

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 645 · prototype

```
void UStruct::Serialize(FStructuredArchive::FRecord Record)
```

Реализация для этой записи пока не установлена.

<a id="sym-1253975"></a>

## UStruct::PostLoad

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 646 · prototype

```
void UStruct::PostLoad()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242216)

<a id="sym-1253976"></a>

## UStruct::FinishDestroy

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 647 · prototype

```
void UStruct::FinishDestroy()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242208)

<a id="sym-1253977"></a>

## UStruct::RegisterDependencies

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 649 · prototype

```
void UStruct::RegisterDependencies()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242181)

<a id="sym-1253978"></a>

## UStruct::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 651 · prototype

```
void UStruct::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242217)

<a id="sym-1253979"></a>

## UStruct::GetPreloadDependencies

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 652 · prototype

```
void UStruct::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242184)

<a id="sym-1253980"></a>

## UStruct::AddCppProperty

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 655 · prototype

```
void UStruct::AddCppProperty(FProperty * Property)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242182)

Комментарий исходника

```
UField interface.
```

<a id="sym-1253981"></a>

## UStruct::GetStructPathName

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 660 · prototype

```
FTopLevelAssetPath UStruct::GetStructPathName() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242232)

Комментарий исходника

```
Returns struct path name as a package + struct FName pair
```

<a id="sym-1253982"></a>

## UStruct::FindPropertyByName

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 663 · prototype

```
FProperty * UStruct::FindPropertyByName(FName InName) const
```

[Разбор связанной реализации](symbols-1246.md#sym-1245450)

Комментарий исходника

```
Searches property link chain for a property with the specified name
```

<a id="sym-1253983"></a>

## UStruct::FindPropertyByOffset

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 666 · prototype

```
UE_INTERNAL FProperty * UStruct::FindPropertyByOffset(int32 Offset) const
```

Комментарий исходника

```
Internal API that searches the property link chain for a property with the specified offset
```

<a id="sym-1253984"></a>

## UStruct::InstanceSubobjectTemplates

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 677 · prototype

```
void UStruct::InstanceSubobjectTemplates(TNotNull<void * > Data,const void * DefaultData,const UStruct * DefaultStruct,TNotNull<UObject * > Owner,FObjectInstancingGraph * InstanceGraph)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242233)

Комментарий исходника

```
Creates new copies of components

@param	Data						pointer to the address of the subobject referenced by this FProperty
@param	DefaultData					pointer to the address of the default value of the subbject referenced by this FProperty
@param	DefaultStruct				the struct corresponding to the buffer pointed to by DefaultData
@param	Owner						the object that contains the component currently located at Data
@param	InstanceGraph				contains the mappings of instanced objects and components to their templates
```

<a id="sym-1253985"></a>

## UStruct::GetInheritanceSuper

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 680 · function

```
UStruct * UStruct::GetInheritanceSuper() const
```

Возвращает результат GetSuperStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 680–680

```
680 Возвращает GetSuperStruct()
```

<a id="sym-1253986"></a>

## UStruct::StaticLink

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 683 · prototype

```
void UStruct::StaticLink(bool bRelinkExistingProperties=false)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242183)

Комментарий исходника

```
Static wrapper for Link, using a dummy archive
```

<a id="sym-1253987"></a>

## UStruct::Link

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 686 · prototype

```
void UStruct::Link(FArchive & Ar,bool bRelinkExistingProperties)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242195)

Комментарий исходника

```
Creates the field/property links and gets structure ready for use at runtime
```

<a id="sym-1253988"></a>

## UStruct::SerializeBin

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 699 · function

```
void UStruct::SerializeBin(FArchive & Ar,TNotNull<void * > Data) const
```

AST · строки 699–702

```
701 Вызывает SerializeBin(FStructuredArchiveFromArchive(Ar).GetSlot(), Data)
```

<a id="sym-1253989"></a>

## UStruct::SerializeBin

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 715 · prototype

```
void UStruct::SerializeBin(FStructuredArchive::FSlot Slot,TNotNull<void * > Data) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242199)

Комментарий исходника

```
Serializes struct properties, does not handle defaults.  See SerializeBinEx for handling defaults.

@param	Slot			The structured archive slot we are serializing to
@param	Data			pointer to the location of the beginning of the property data

@note Binary serialization will read and write unstructured data from the archive.  As deprecated
      properties are read from archives but not written, it is dangerous to call this function on
      types with deprecated properties, unless the ArWantBinarySerialization flag is set on the
      archive to force serialization to occur always.
```

<a id="sym-1253990"></a>

## UStruct::SerializeBinEx

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 730 · prototype

```
void UStruct::SerializeBinEx(FStructuredArchive::FSlot Slot,TNotNull<void * > Data,void const * DefaultData,UStruct * DefaultStruct) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242200)

Комментарий исходника

```
Serializes the class properties that reside in Data if they differ from the corresponding values in DefaultData

@param	Slot			The structured archive slot we are serializing to
@param	Data			pointer to the location of the beginning of the property data
@param	DefaultData		pointer to the location of the beginning of the data that should be compared against
@param	DefaultStruct	the struct corresponding to the block of memory located at DefaultData 

@note Binary serialization will read and write unstructured data from the archive.  As deprecated
      properties are read from archives but not written, it is dangerous to call this function on
      types with deprecated properties, unless the ArWantBinarySerialization flag is set on the
      archive to force serialization to occur always.
```

<a id="sym-1253991"></a>

## UStruct::SerializeTaggedProperties

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 733 · function

```
void UStruct::SerializeTaggedProperties(FArchive & Ar,TNotNull<uint8 * > Data,const UStruct * DefaultsStruct,const uint8 * Defaults,const UObject * BreakRecursionIfFullyLoad=nullptr) const
```

AST · строки 733–736

```
735 Вызывает SerializeTaggedProperties(FStructuredArchiveFromArchive(Ar).GetSlot(), Data, DefaultsStruct, Defaults, BreakRecursionIfFullyLoad)
```

<a id="sym-1253992"></a>

## UStruct::SerializeTaggedProperties

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 739 · prototype

```
void UStruct::SerializeTaggedProperties(FStructuredArchive::FSlot Slot,TNotNull<uint8 * > Data,const UStruct * DefaultsStruct,const uint8 * Defaults,const UObject * BreakRecursionIfFullyLoad=nullptr) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242202)

Комментарий исходника

```
Serializes list of properties, using property tags to handle mismatches
```

<a id="sym-1253993"></a>

## UStruct::PreloadChildren

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 745 · prototype

```
void UStruct::PreloadChildren(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242194)

Комментарий исходника

```
Preloads all fields that belong to this struct
@param Ar Archive used for loading this struct
```

<a id="sym-1253994"></a>

## UStruct::InitializeStruct

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 754 · prototype

```
void UStruct::InitializeStruct(void * Dest,int32 ArrayDim=1) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242196)

Комментарий исходника

```
Initialize a struct over uninitialized memory. This may be done by calling the native constructor or individually initializing properties

@param	Dest		Pointer to memory to initialize
@param	ArrayDim	Number of elements in the array
@param	Stride		Stride of the array, If this default (0), then we will pull the size from the struct
```

<a id="sym-1253995"></a>

## UStruct::DestroyStruct

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 763 · prototype

```
void UStruct::DestroyStruct(void * Dest,int32 ArrayDim=1) const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242197)

Комментарий исходника

```
Destroy a struct in memory. This may be done by calling the native destructor or individually destroying properties

@param	Dest		Pointer to memory to destory
@param	ArrayDim	Number of elements in the array
@param	Stride		Stride of the array. If this default (0), then we will pull the size from the struct
```

<a id="sym-1253996"></a>

## UStruct::DebugIsPropertyChainReady

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 767 · prototype

```
bool UStruct::DebugIsPropertyChainReady() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242198)

Комментарий исходника

```
Returns true if this object has been initialized to the point that its property chain data is available.
```

<a id="sym-1253997"></a>

## UStruct::CustomFindProperty

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 771 · function

```
FProperty * UStruct::CustomFindProperty(const FName InName) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 771–771

```
771 Возвращает nullptr
```

<a id="sym-1253998"></a>

## UStruct::SerializeExpr

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 774 · prototype

```
EExprToken UStruct::SerializeExpr(int32 & iCode,FArchive & Ar)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242231)

Комментарий исходника

```
Serialize an expression to an archive. Returns expression token
```

<a id="sym-1253999"></a>

## UStruct::GetPrefixCPP

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 781 · function

```
const TCHAR * UStruct::GetPrefixCPP() const
```

Возвращает результат TEXT с аргументами "F". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 781–781

```
781 Возвращает TEXT("F")
```

<a id="sym-1254000"></a>

## UStruct::GetPropertiesSize

Source/Runtime/CoreUObject/Public/UObject/Class.h, строка 784 · function

```
UE_FORCEINLINE_HINT int32 UStruct::GetPropertiesSize() const
```

AST · строки 784–787

```
786 Возвращает PropertiesSize
```

