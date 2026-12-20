# Записи 69001–70000

[По модулям](README.md) · [Предыдущий том](symbols-0069.md) · [Следующий том](symbols-0071.md)

<a id="sym-69001"></a>

## FIKRetargetOpBase::CopyStructProperties

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 417 · prototype

```
UE_API void FIKRetargetOpBase::CopyStructProperties(const UStruct * InStructType,const void * InSrcStruct,void * InOutDestStruct,const TArray<FName> & InPropertiesToIgnore)
```

[Разбор связанной реализации](symbols-0068.md#sym-67897)

Комментарий исходника

```
a convenience function to copy all properties from one struct to another while ignoring some
```

<a id="sym-69002"></a>

## FIKRetargetOpBase::GetDeprecatedEnabledState

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 432 · function

```
bool FIKRetargetOpBase::GetDeprecatedEnabledState() const
```

AST · строки 432–432

```
432 Возвращает bIsEnabled_DEPRECATED
```

<a id="sym-69003"></a>

## URetargetOpBase::ConvertToInstancedStruct

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 491 · function

```
void URetargetOpBase::ConvertToInstancedStruct(FInstancedStruct & OutInstancedStruct)
```

Границы Ctags · строки 491–491

```
491 Пустое тело функции.
```

<a id="sym-69004"></a>

## URetargetOpBase::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 493 · function

```
bool URetargetOpBase::Initialize(const FIKRetargetProcessor & Processor,const FRetargetSkeleton & SourceSkeleton,const FTargetSkeleton & TargetSkeleton,FIKRigLogger & Log)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 493–497

```
497 Возвращает false
```

<a id="sym-69005"></a>

## URetargetOpBase::Run

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 498 · function

```
void URetargetOpBase::Run(const FIKRetargetProcessor & Processor,const TArray<FTransform> & InOutSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

Границы Ctags · строки 498–501

```
501 Пустое тело функции.
```

<a id="sym-69006"></a>

## URetargetOpBase::OnAddedToStack

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 509 · function

```
void URetargetOpBase::OnAddedToStack(const UIKRetargeter * Asset)
```

Границы Ctags · строки 509–509

```
509 Пустое тело функции.
```

<a id="sym-69007"></a>

## URetargetOpBase::GetNiceName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 510 · function

```
FText URetargetOpBase::GetNiceName() const
```

AST · строки 510–510

```
510 Возвращает FText::FromString(TEXT("Default Op Name"))
```

<a id="sym-69008"></a>

## URetargetOpBase::WarningMessage

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOps.h, строка 511 · function

```
FText URetargetOpBase::WarningMessage() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 511–511

```
511 Возвращает FText::GetEmpty()
```

<a id="sym-69009"></a>

## FIKRetargetRuntimeOverrideManager::FOpOverridesKey::FOpOverridesKey

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOverrideManager.h, строка 17 · prototype

```
FIKRetargetRuntimeOverrideManager::FOpOverridesKey::FOpOverridesKey()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-69010"></a>

## FIKRetargetRuntimeOverrideManager::FOpOverridesKey::FOpOverridesKey

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOverrideManager.h, строка 18 · function

```
FIKRetargetRuntimeOverrideManager::FOpOverridesKey::FOpOverridesKey(FName ProfileName,FName OpName)
```

AST · строки 18–18

```
18 Инициализирует — : OverrideSetName(ProfileName), OpName(OpName)
18 Пустое тело функции.
```

<a id="sym-69011"></a>

## FIKRetargetRuntimeOverrideManager::FOpOverridesKey::operator ==

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOverrideManager.h, строка 20 · function

```
bool FIKRetargetRuntimeOverrideManager::FOpOverridesKey::operator ==(const FOpOverridesKey & Other) const
```

AST · строки 20–23

```
22 Возвращает OverrideSetName == Other.OverrideSetName && OpName == Other.OpName
```

<a id="sym-69012"></a>

## FIKRetargetRuntimeOverrideManager::GetTypeHash

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOverrideManager.h, строка 25 · function

```
uint32 FIKRetargetRuntimeOverrideManager::GetTypeHash(const FOpOverridesKey & Key)
```

AST · строки 25–29

```
27 Объявляет — uint32 Hash = GetTypeHash(Key.OverrideSetName);
28 Возвращает HashCombine(Hash, GetTypeHash(Key.OpName))
```

<a id="sym-69013"></a>

## FIKRetargetRuntimeOverrideManager::ApplyPropertyOverridesToOps

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOverrideManager.h, строка 71 · prototype

```
void FIKRetargetRuntimeOverrideManager::ApplyPropertyOverridesToOps(FIKRetargetProcessor & Processor,const TArrayView<const FName> InOverrideSetsToApply,FInstancedPropertyBag * InVariables,TMap<FName,float> * InBoundCurveValues)
```

[Разбор связанной реализации](symbols-0068.md#sym-67898)

<a id="sym-69014"></a>

## FIKRetargetRuntimeOverrideManager::DirtyProfileCache

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOverrideManager.h, строка 77 · function

```
void FIKRetargetRuntimeOverrideManager::DirtyProfileCache()
```

Выполняет присваивание bIsCacheDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–77

```
77 Записывает в bIsCacheDirty значение true
```

<a id="sym-69015"></a>

## FIKRetargetRuntimeOverrideManager::DebugPrintVariables

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOverrideManager.h, строка 81 · prototype

```
void FIKRetargetRuntimeOverrideManager::DebugPrintVariables(FInstancedPropertyBag * InVariables)
```

[Разбор связанной реализации](symbols-0068.md#sym-67902)

<a id="sym-69016"></a>

## FIKRetargetRuntimeOverrideManager::UpdateCachedValues

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOverrideManager.h, строка 83 · prototype

```
void FIKRetargetRuntimeOverrideManager::UpdateCachedValues(FIKRetargetProcessor & Processor)
```

[Разбор связанной реализации](symbols-0068.md#sym-67903)

<a id="sym-69017"></a>

## FIKRetargetRuntimeOverrideManager::UpdateFullListOfOverrideSets

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOverrideManager.h, строка 85 · prototype

```
void FIKRetargetRuntimeOverrideManager::UpdateFullListOfOverrideSets(FIKRetargetProcessor & Processor,const TArrayView<const FName> InOverrideSetsToApply)
```

[Разбор связанной реализации](symbols-0068.md#sym-67899)

<a id="sym-69018"></a>

## FIKRetargetRuntimeOverrideManager::RebuildCache

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOverrideManager.h, строка 87 · prototype

```
void FIKRetargetRuntimeOverrideManager::RebuildCache(FIKRetargetProcessor & Processor,FInstancedPropertyBag * InVariables)
```

[Разбор связанной реализации](symbols-0068.md#sym-67901)

<a id="sym-69019"></a>

## FIKRetargetRuntimeOverrideManager::GetOverrideSetArrayHash

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOverrideManager.h, строка 89 · prototype

```
uint32 FIKRetargetRuntimeOverrideManager::GetOverrideSetArrayHash(const TArray<FName> & InProfileNames)
```

[Разбор связанной реализации](symbols-0068.md#sym-67900)

<a id="sym-69020"></a>

## FPropertyPathParser::FPropertyPathStep::IsArray

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOverrides.h, строка 26 · function

```
bool FPropertyPathParser::FPropertyPathStep::IsArray() const
```

Результат определяет оператор != для левого операнда ArrayIndex и правого операнда INDEX_NONE.

AST · строки 26–26

```
26 Возвращает ArrayIndex != INDEX_NONE
```

<a id="sym-69021"></a>

## FPropertyPathParser::ParsePath

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOverrides.h, строка 29 · prototype

```
TArray<FPropertyPathStep> FPropertyPathParser::ParsePath(const FString & InPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-69022"></a>

## FRetargetPropertyOverrideNode::AddPropertiesFromStruct

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOverrides.h, строка 63 · prototype

```
void FRetargetPropertyOverrideNode::AddPropertiesFromStruct(const UScriptStruct * InStruct,const uint8 * InStructData,FString PathPrefix)
```

[Разбор связанной реализации](symbols-0068.md#sym-67905)

Комментарий исходника

```
* helper to populate this node with properties from a specific struct.
@param InStruct The struct type to reflect.
@param InStructData pointer to the struct instance (needed for dynamic content like array elements)
@param PathPrefix The string path leading to this struct (e.g., "Chains[0]")
```

<a id="sym-69023"></a>

## FRetargetOpPropertyOverride::FRetargetOpPropertyOverride

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOverrides.h, строка 73 · prototype

```
FRetargetOpPropertyOverride::FRetargetOpPropertyOverride()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-69024"></a>

## FRetargetOpPropertyOverride::FRetargetOpPropertyOverride

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOverrides.h, строка 74 · function

```
FRetargetOpPropertyOverride::FRetargetOpPropertyOverride(const FString & InPropertyPath)
```

AST · строки 74–77

```
74 Инициализирует — : PropertyPath(InPropertyPath)
76 Записывает в PropertyPathHash значение GetTypeHash(InPropertyPath)
```

<a id="sym-69025"></a>

## FRetargetOpPropertyOverride::GetPropertyPath

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOverrides.h, строка 80 · function

```
const FString & FRetargetOpPropertyOverride::GetPropertyPath() const
```

Границы Ctags · строки 80–80

```
80 Возвращает PropertyPath
```

<a id="sym-69026"></a>

## FRetargetOpPropertyOverride::GetValueString

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOverrides.h, строка 82 · function

```
const FString & FRetargetOpPropertyOverride::GetValueString() const
```

Границы Ctags · строки 82–82

```
82 Возвращает ValueAsString
```

<a id="sym-69027"></a>

## FRetargetOpPropertyOverride::GetValueStringEditable

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOverrides.h, строка 84 · function

```
FString & FRetargetOpPropertyOverride::GetValueStringEditable()
```

Границы Ctags · строки 84–84

```
84 Возвращает ValueAsString
```

<a id="sym-69028"></a>

## FRetargetOpPropertyOverride::GetPropertyPathHash

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOverrides.h, строка 86 · function

```
uint32 FRetargetOpPropertyOverride::GetPropertyPathHash() const
```

AST · строки 86–86

```
86 Возвращает PropertyPathHash
```

<a id="sym-69029"></a>

## FRetargetOpPropertyOverride::SetBoundVariableName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOverrides.h, строка 90 · function

```
void FRetargetOpPropertyOverride::SetBoundVariableName(const FName InVariableName)
```

Выполняет присваивание BoundVariableName из InVariableName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–90

```
90 Записывает в BoundVariableName значение InVariableName
```

<a id="sym-69030"></a>

## FRetargetOpPropertyOverride::GetBoundVariableName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOverrides.h, строка 91 · function

```
FName FRetargetOpPropertyOverride::GetBoundVariableName() const
```

AST · строки 91–91

```
91 Возвращает BoundVariableName
```

<a id="sym-69031"></a>

## FRetargetOpPropertyOverride::SetBoundCurveName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOverrides.h, строка 95 · function

```
void FRetargetOpPropertyOverride::SetBoundCurveName(const FName InCurveName)
```

Выполняет присваивание BoundCurveName из InCurveName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–95

```
95 Записывает в BoundCurveName значение InCurveName
```

<a id="sym-69032"></a>

## FRetargetOpPropertyOverride::GetBoundCurveName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOverrides.h, строка 96 · function

```
FName FRetargetOpPropertyOverride::GetBoundCurveName() const
```

AST · строки 96–96

```
96 Возвращает BoundCurveName
```

<a id="sym-69033"></a>

## FRetargetOpPropertyOverride::IsValid

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOverrides.h, строка 99 · prototype

```
bool FRetargetOpPropertyOverride::IsValid(const UScriptStruct * InSettingsStruct) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67906)

Комментарий исходника

```
validate that this property exists and is accessible
```

<a id="sym-69034"></a>

## FRetargetOpPropertyOverride::IsStructPropertyAtDefault

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOverrides.h, строка 102 · prototype

```
UE_API bool FRetargetOpPropertyOverride::IsStructPropertyAtDefault(const UScriptStruct * InStruct,uint8 * InStructData,const FString & InPropertyPath)
```

[Разбор связанной реализации](symbols-0068.md#sym-67907)

Комментарий исходника

```
return true if the given property path is at the default value
```

<a id="sym-69035"></a>

## FRetargetOpPropertyOverride::GetSegmentsFromProperyPath

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOverrides.h, строка 111 · prototype

```
UE_API bool FRetargetOpPropertyOverride::GetSegmentsFromProperyPath(const FString & InPath,const UScriptStruct * InOwnerStruct,TArray<FPropertySegment> & OutSegments)
```

[Разбор связанной реализации](symbols-0068.md#sym-67908)

Комментарий исходника

```
parse a property path string into segments
```

<a id="sym-69036"></a>

## FRetargetOpPropertyOverride::GetDataPointerFromPathSegments

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOverrides.h, строка 117 · prototype

```
UE_API uint8 * FRetargetOpPropertyOverride::GetDataPointerFromPathSegments(uint8 * InStructPtr,const TArray<FPropertySegment> & InSegments,bool bResizeArrays=false)
```

[Разбор связанной реализации](symbols-0068.md#sym-67909)

Комментарий исходника

```
navigate from a struct pointer to the final property pointer
```

<a id="sym-69037"></a>

## FRetargetOpPropertyOverride::GetLeafProperty

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOverrides.h, строка 123 · prototype

```
UE_API FProperty * FRetargetOpPropertyOverride::GetLeafProperty(const TArray<FPropertySegment> & InSegments)
```

[Разбор связанной реализации](symbols-0068.md#sym-67910)

Комментарий исходника

```
get the leaf property from the segment chain
```

<a id="sym-69038"></a>

## FRetargetOpPropertyOverride::FindProperty

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOverrides.h, строка 126 · prototype

```
FProperty * FRetargetOpPropertyOverride::FindProperty(const UStruct * InStruct,const FString & InNameOrDisplayName)
```

[Разбор связанной реализации](symbols-0068.md#sym-67911)

Комментарий исходника

```
find a property by name with redirect support
```

<a id="sym-69039"></a>

## FRetargetOpPropertyOverride::GetPropertyPathName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOverrides.h, строка 131 · function

```
FName FRetargetOpPropertyOverride::GetPropertyPathName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FRetargetOpPropertyOverride, PropertyPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–131

```
131 Возвращает GET_MEMBER_NAME_CHECKED(FRetargetOpPropertyOverride, PropertyPath)
```

<a id="sym-69040"></a>

## FRetargetOpPropertyOverride::GetValeAsStringName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOverrides.h, строка 132 · function

```
FName FRetargetOpPropertyOverride::GetValeAsStringName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FRetargetOpPropertyOverride, ValueAsString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–132

```
132 Возвращает GET_MEMBER_NAME_CHECKED(FRetargetOpPropertyOverride, ValueAsString)
```

<a id="sym-69041"></a>

## FRetargetOpOverrides::AddPropertyOverride

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOverrides.h, строка 181 · prototype

```
UE_API bool FRetargetOpOverrides::AddPropertyOverride(const FString & InPropertyPath,const uint8 * InSettingsPtr,const UScriptStruct * InSettingsStruct,bool bRequiresReinit)
```

[Разбор связанной реализации](symbols-0068.md#sym-67912)

Комментарий исходника

```
* registers a new property override for this operation.
@param InPropertyPath    The string path to the property (e.g., "Settings->Alpha").
@param InSettingsPtr     Pointer to the memory block containing the source value.
@param InSettingsStruct  The reflection data (UScriptStruct) for the settings type.
@param bRequiresReinit   True if applying this property at runtime requires a full op re-initialization.
@return True if the override was successfully added.
```

<a id="sym-69042"></a>

## FRetargetOpOverrides::RemovePropertyOverride

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOverrides.h, строка 187 · prototype

```
UE_API bool FRetargetOpOverrides::RemovePropertyOverride(const FString & InPropertyPath)
```

[Разбор связанной реализации](symbols-0068.md#sym-67913)

Комментарий исходника

```
* Removes an existing property override based on its path.
@param InPropertyPath    The string path of the override to remove.
@return True if a matching override was found and removed.
```

<a id="sym-69043"></a>

## FRetargetOpOverrides::UpdateOverrideValue

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOverrides.h, строка 195 · prototype

```
UE_API bool FRetargetOpOverrides::UpdateOverrideValue(FRetargetOpPropertyOverride & InPropertyOverride,const uint8 * InStructData,const UScriptStruct * InScriptStruct)
```

[Разбор связанной реализации](symbols-0068.md#sym-67915)

Комментарий исходника

```
* updates the serialized value of an existing property override.
@param InPropertyOverride	The override to update.
@param InStructData			Pointer to the memory block containing the new value.
@param InScriptStruct		The reflection data (UScriptStruct) for the settings type.
@return True if the value was updated, false if no matching override exists.
```

<a id="sym-69044"></a>

## FRetargetOpOverrides::HasPropertyOverride

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOverrides.h, строка 198 · prototype

```
UE_API bool FRetargetOpOverrides::HasPropertyOverride(const FString & InPropertyPath) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67916)

Комментарий исходника

```
@return True if an overrides with the given property path exists in this op profile
```

<a id="sym-69045"></a>

## FRetargetOpOverrides::FindPropertyOverride

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOverrides.h, строка 204 · prototype

```
UE_API FRetargetOpPropertyOverride * FRetargetOpOverrides::FindPropertyOverride(const FString & InPropertyPath)
```

[Разбор связанной реализации](symbols-0068.md#sym-67917)

Комментарий исходника

```
* attempts to locate a specific property override by its path.
@param InPropertyPath    The string path to search for.
@return A pointer to the override data if found, otherwise nullptr.
```

<a id="sym-69046"></a>

## FRetargetOpOverrides::GetNumPropertyOverrides

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOverrides.h, строка 208 · prototype

```
UE_API int32 FRetargetOpOverrides::GetNumPropertyOverrides() const
```

[Разбор связанной реализации](symbols-0068.md#sym-67918)

Комментарий исходника

```
* returns the total count of properties currently overridden for this operation.
```

<a id="sym-69047"></a>

## FRetargetOpOverrides::GetValueVersion

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOverrides.h, строка 211 · function

```
int32 FRetargetOpOverrides::GetValueVersion() const
```

AST · строки 211–211

```
211 Возвращает Version
```

<a id="sym-69048"></a>

## FRetargetOverrideSet::FindOpOverrideByOpName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetOverrides.h, строка 245 · prototype

```
UE_API FRetargetOpOverrides * FRetargetOverrideSet::FindOpOverrideByOpName(const FName InOpName)
```

[Разбор связанной реализации](symbols-0068.md#sym-67919)

Комментарий исходника

```
get an op override by the op name
```

<a id="sym-69049"></a>

## FRetargetPoseScaleWithPivot::FRetargetPoseScaleWithPivot

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 39 · prototype

```
FRetargetPoseScaleWithPivot::FRetargetPoseScaleWithPivot()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-69050"></a>

## FRetargetPoseScaleWithPivot::FRetargetPoseScaleWithPivot

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 40 · function

```
FRetargetPoseScaleWithPivot::FRetargetPoseScaleWithPivot(const double InFactor,const FVector & InPivot)
```

AST · строки 40–40

```
40 Инициализирует — : Factor(InFactor), Pivot(InPivot)
40 Пустое тело функции.
```

<a id="sym-69051"></a>

## FRetargetPoseScaleWithPivot::operator ==

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 42 · function

```
bool FRetargetPoseScaleWithPivot::operator ==(const FRetargetPoseScaleWithPivot & Other) const
```

Возвращает результат FMath::IsNearlyEqual с аргументами Factor, Other.Factor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает FMath::IsNearlyEqual(Factor, Other.Factor)
```

<a id="sym-69052"></a>

## FRetargetPoseScaleWithPivot::ScalePose

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 47 · prototype

```
bool FRetargetPoseScaleWithPivot::ScalePose(TArray<FTransform> & InOutGlobalPose) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68483)

<a id="sym-69053"></a>

## FResolvedRetargetPose::FResolvedRetargetPose

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 56 · function

```
FResolvedRetargetPose::FResolvedRetargetPose(const FName InName)
```

AST · строки 56–56

```
56 Инициализирует — : Name(InName)
56 Пустое тело функции.
```

<a id="sym-69054"></a>

## FResolvedRetargetPoseSet::AddOrUpdateRetargetPose

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 72 · prototype

```
UE_API FResolvedRetargetPose & FResolvedRetargetPoseSet::AddOrUpdateRetargetPose(const FRetargetSkeleton & InSkeleton,const FName InRetargetPoseName,const FIKRetargetPose * InRetargetPose,const FName PelvisBoneName,const FRetargetPoseScaleWithPivot & InSourceScale)
```

[Разбор связанной реализации](symbols-0068.md#sym-67921)

<a id="sym-69055"></a>

## FResolvedRetargetPoseSet::FindRetargetPoseByName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 79 · prototype

```
UE_API const FResolvedRetargetPose * FResolvedRetargetPoseSet::FindRetargetPoseByName(const FName InRetargetPoseName) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67923)

<a id="sym-69056"></a>

## FResolvedRetargetPoseSet::FindOrAddRetargetPose

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 81 · prototype

```
FResolvedRetargetPose & FResolvedRetargetPoseSet::FindOrAddRetargetPose(const FName InRetargetPoseName)
```

[Разбор связанной реализации](symbols-0068.md#sym-67922)

<a id="sym-69057"></a>

## FResolvedRetargetPoseSet::GetLocalRetargetPose

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 83 · prototype

```
UE_API const TArray<FTransform> & FResolvedRetargetPoseSet::GetLocalRetargetPose() const
```

[Разбор связанной реализации](symbols-0068.md#sym-67924)

<a id="sym-69058"></a>

## FResolvedRetargetPoseSet::GetGlobalRetargetPose

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 85 · prototype

```
UE_API const TArray<FTransform> & FResolvedRetargetPoseSet::GetGlobalRetargetPose() const
```

[Разбор связанной реализации](symbols-0068.md#sym-67925)

<a id="sym-69059"></a>

## FResolvedRetargetPoseSet::GetGlobalRetargetPoseOfSingleBone

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 87 · prototype

```
UE_API FTransform FResolvedRetargetPoseSet::GetGlobalRetargetPoseOfSingleBone(const FRetargetSkeleton & InSkeleton,const int32 BoneIndex,const TArray<FTransform> & InGlobalPose) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67926)

<a id="sym-69060"></a>

## FResolvedRetargetPoseSet::Reset

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 92 · prototype

```
UE_API void FResolvedRetargetPoseSet::Reset()
```

[Разбор связанной реализации](symbols-0068.md#sym-67927)

<a id="sym-69061"></a>

## FRetargetSkeleton::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 110 · prototype

```
UE_API void FRetargetSkeleton::Initialize(const USkeletalMesh * InSkeletalMesh,const ERetargetSourceOrTarget InSourceOrTarget,const UIKRetargeter * InRetargetAsset,const FName PelvisBoneName,const FRetargetPoseScaleWithPivot & InPoseScale)
```

[Разбор связанной реализации](symbols-0068.md#sym-67928)

<a id="sym-69062"></a>

## FRetargetSkeleton::Reset

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 117 · prototype

```
UE_API void FRetargetSkeleton::Reset()
```

[Разбор связанной реализации](symbols-0068.md#sym-67929)

<a id="sym-69063"></a>

## FRetargetSkeleton::FindBoneIndexByName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 119 · prototype

```
UE_API int32 FRetargetSkeleton::FindBoneIndexByName(const FName InName) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67930)

<a id="sym-69064"></a>

## FRetargetSkeleton::GetParentIndex

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 121 · prototype

```
UE_API int32 FRetargetSkeleton::GetParentIndex(const int32 BoneIndex) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67944)

<a id="sym-69065"></a>

## FRetargetSkeleton::GetParentTransform

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 123 · prototype

```
const FTransform & FRetargetSkeleton::GetParentTransform(const int32 BoneIndex,const TArray<FTransform> & InPose) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67945)

<a id="sym-69066"></a>

## FRetargetSkeleton::UpdateGlobalTransformsBelowBone

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 125 · prototype

```
UE_API void FRetargetSkeleton::UpdateGlobalTransformsBelowBone(const int32 StartBoneIndex,const TArray<FTransform> & InLocalPose,TArray<FTransform> & OutGlobalPose) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67932)

<a id="sym-69067"></a>

## FRetargetSkeleton::SetGlobalTransformAndUpdateChildren

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 130 · prototype

```
UE_API void FRetargetSkeleton::SetGlobalTransformAndUpdateChildren(const int32 InBoneToSetIndex,const FTransform & NewTransform,TArray<FTransform> & InOutGlobalPose) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67933)

<a id="sym-69068"></a>

## FRetargetSkeleton::UpdateLocalTransformsBelowBone

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 135 · prototype

```
UE_API void FRetargetSkeleton::UpdateLocalTransformsBelowBone(const int32 StartBoneIndex,TArray<FTransform> & OutLocalPose,const TArray<FTransform> & InGlobalPose) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67934)

<a id="sym-69069"></a>

## FRetargetSkeleton::UpdateGlobalTransformOfSingleBone

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 140 · prototype

```
UE_API void FRetargetSkeleton::UpdateGlobalTransformOfSingleBone(const int32 BoneIndex,const FTransform & InLocalTransform,TArray<FTransform> & OutGlobalPose) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67935)

<a id="sym-69070"></a>

## FRetargetSkeleton::UpdateLocalTransformOfSingleBone

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 145 · prototype

```
UE_API void FRetargetSkeleton::UpdateLocalTransformOfSingleBone(const int32 BoneIndex,TArray<FTransform> & OutLocalPose,const TArray<FTransform> & InGlobalPose) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67936)

<a id="sym-69071"></a>

## FRetargetSkeleton::GetLocalTransformOfSingleBone

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 150 · prototype

```
UE_API FTransform FRetargetSkeleton::GetLocalTransformOfSingleBone(const int32 BoneIndex,const TArray<FTransform> & InGlobalPose) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67937)

<a id="sym-69072"></a>

## FRetargetSkeleton::GetLocalTransformsOfMultipleBones

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 154 · prototype

```
UE_API TArray<FTransform> FRetargetSkeleton::GetLocalTransformsOfMultipleBones(const TArray<int32> & InBoneIndices,const TArray<FTransform> & InGlobalPose) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67938)

<a id="sym-69073"></a>

## FRetargetSkeleton::UpdateGlobalTransformsOfMultipleBones

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 158 · prototype

```
UE_API void FRetargetSkeleton::UpdateGlobalTransformsOfMultipleBones(const TArray<int32> & InBoneIndices,const TArray<FTransform> & InLocalTransforms,TArray<FTransform> & OutGlobalPose) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67939)

<a id="sym-69074"></a>

## FRetargetSkeleton::GetCachedEndOfBranchIndex

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 163 · prototype

```
UE_API int32 FRetargetSkeleton::GetCachedEndOfBranchIndex(const int32 InBoneIndex) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67940)

<a id="sym-69075"></a>

## FRetargetSkeleton::GetChildrenIndices

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 165 · prototype

```
UE_API void FRetargetSkeleton::GetChildrenIndices(const int32 BoneIndex,TArray<int32> & OutChildren) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67941)

<a id="sym-69076"></a>

## FRetargetSkeleton::GetChildrenIndicesRecursive

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 167 · prototype

```
UE_API void FRetargetSkeleton::GetChildrenIndicesRecursive(const int32 BoneIndex,TArray<int32> & OutChildren) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67942)

<a id="sym-69077"></a>

## FRetargetSkeleton::IsParentOf

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 169 · prototype

```
UE_API bool FRetargetSkeleton::IsParentOf(const int32 PotentialParentIndex,const int32 ChildBoneIndex) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67943)

<a id="sym-69078"></a>

## FTargetSkeleton::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 187 · prototype

```
void FTargetSkeleton::Initialize(const USkeletalMesh * InSkeletalMesh,const ERetargetSourceOrTarget InSourceOrTarget,const UIKRetargeter * InRetargetAsset,const FName RetargetRootBone,const FRetargetPoseScaleWithPivot & InPoseScale)
```

[Разбор связанной реализации](symbols-0068.md#sym-67946)

<a id="sym-69079"></a>

## FTargetSkeleton::Reset

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 194 · prototype

```
void FTargetSkeleton::Reset()
```

[Разбор связанной реализации](symbols-0068.md#sym-67947)

<a id="sym-69080"></a>

## FTargetSkeleton::SetRetargetedBones

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 196 · prototype

```
void FTargetSkeleton::SetRetargetedBones(const TSet<int32> & InRetargetedBones)
```

[Разбор связанной реализации](symbols-0068.md#sym-67948)

<a id="sym-69081"></a>

## FTargetSkeleton::GetIsBoneRetargeted

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 198 · prototype

```
bool FTargetSkeleton::GetIsBoneRetargeted(int32 InBoneIndex) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67949)

<a id="sym-69082"></a>

## FTargetSkeleton::GetRetargetedBonesMask

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 200 · prototype

```
const TArray<bool> & FTargetSkeleton::GetRetargetedBonesMask() const
```

[Разбор связанной реализации](symbols-0068.md#sym-67950)

<a id="sym-69083"></a>

## FResolvedBoneChain::FResolvedBoneChain

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 221 · prototype

```
UE_API FResolvedBoneChain::FResolvedBoneChain(const FBoneChain & InBoneChain,const FRetargetSkeleton & InSkeleton,FIKRigLogger & InLog)
```

[Разбор связанной реализации](symbols-0068.md#sym-67951)

<a id="sym-69084"></a>

## FResolvedBoneChain::IsValid

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 226 · prototype

```
UE_API bool FResolvedBoneChain::IsValid() const
```

[Разбор связанной реализации](symbols-0068.md#sym-67952)

<a id="sym-69085"></a>

## FResolvedBoneChain::UpdatePoseFromSkeleton

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 228 · prototype

```
UE_API void FResolvedBoneChain::UpdatePoseFromSkeleton(const FRetargetSkeleton & InSkeleton)
```

[Разбор связанной реализации](symbols-0068.md#sym-67953)

<a id="sym-69086"></a>

## FResolvedBoneChain::GetWarnings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 230 · prototype

```
UE_API void FResolvedBoneChain::GetWarnings(const FRetargetSkeleton & Skeleton,FIKRigLogger & Log) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67954)

<a id="sym-69087"></a>

## FResolvedBoneChain::GetTransformAtChainParam

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 232 · prototype

```
UE_API FTransform FResolvedBoneChain::GetTransformAtChainParam(const TArray<FTransform> & Transforms,const double & Param) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67955)

<a id="sym-69088"></a>

## FResolvedBoneChain::GetStretchAtParam

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 236 · prototype

```
UE_API double FResolvedBoneChain::GetStretchAtParam(const TArray<FTransform> & InitialTransforms,const TArray<FTransform> & CurrentTransforms,const double & Param) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67956)

<a id="sym-69089"></a>

## FResolvedBoneChain::GetBoneClosestToParam

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 241 · prototype

```
int32 FResolvedBoneChain::GetBoneClosestToParam(const double & Param) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67957)

<a id="sym-69090"></a>

## FResolvedBoneChain::GetBoneAtParam

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 243 · prototype

```
int32 FResolvedBoneChain::GetBoneAtParam(const double & Param) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67958)

<a id="sym-69091"></a>

## FResolvedBoneChain::GetEquivalentBoneInOtherChain

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 245 · prototype

```
int32 FResolvedBoneChain::GetEquivalentBoneInOtherChain(const int32 InChainIndex,const FResolvedBoneChain & InOtherBoneChain) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67959)

<a id="sym-69092"></a>

## FResolvedBoneChain::GetChainLength

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 247 · prototype

```
UE_API double FResolvedBoneChain::GetChainLength(const TArray<FTransform> & Transforms)
```

[Разбор связанной реализации](symbols-0068.md#sym-67960)

<a id="sym-69093"></a>

## FResolvedBoneChain::FillTransformsWithLocalSpaceOfChain

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 249 · prototype

```
UE_API void FResolvedBoneChain::FillTransformsWithLocalSpaceOfChain(const FRetargetSkeleton & Skeleton,const TArray<FTransform> & InGlobalPose,const TArray<int32> & BoneIndices,TArray<FTransform> & OutLocalTransforms)
```

[Разбор связанной реализации](symbols-0068.md#sym-67961)

<a id="sym-69094"></a>

## FResolvedBoneChain::FillTransformsWithGlobalRetargetPoseOfChain

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 255 · prototype

```
UE_API void FResolvedBoneChain::FillTransformsWithGlobalRetargetPoseOfChain(const FRetargetSkeleton & Skeleton,const TArray<FTransform> & InGlobalPose,const TArray<int32> & BoneIndices,TArray<FTransform> & OutGlobalTransforms)
```

[Разбор связанной реализации](symbols-0068.md#sym-67962)

<a id="sym-69095"></a>

## FResolvedBoneChain::GetChainTransformsFromPose

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 261 · prototype

```
UE_API TArray<FTransform> FResolvedBoneChain::GetChainTransformsFromPose(const TArray<FTransform> & InPose) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67963)

<a id="sym-69096"></a>

## FResolvedBoneChain::CalculateBoneParameters

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 285 · prototype

```
void FResolvedBoneChain::CalculateBoneParameters(FIKRigLogger & Log)
```

[Разбор связанной реализации](symbols-0068.md#sym-67964)

<a id="sym-69097"></a>

## FRetargeterBoneChains::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 293 · prototype

```
UE_API bool FRetargeterBoneChains::Initialize(const UIKRetargeter * InRetargetAsset,const TArray<const UIKRigDefinition * > & InTargetIKRigs,const FRetargetSkeleton & InSourceSkeleton,const FRetargetSkeleton & InTargetSkeleton,FIKRigLogger & InLog)
```

[Разбор связанной реализации](symbols-0068.md#sym-67965)

Комментарий исходника

```
Load all chains from the IK Rigs and resolved them on the current skeletal meshes
```

<a id="sym-69098"></a>

## FRetargeterBoneChains::GetResolvedBoneChains

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 302 · prototype

```
UE_API const TArray<FResolvedBoneChain> * FRetargeterBoneChains::GetResolvedBoneChains(ERetargetSourceOrTarget SourceOrTarget,const UIKRigDefinition * TargetIKRig=nullptr) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67968)

Комментарий исходника

```
Get read only access to the resolved bone chains on either the source or the target
If asking for a target chain, must supply the IK Rig it belongs to
```

<a id="sym-69099"></a>

## FRetargeterBoneChains::GetAllResolvedTargetBoneChains

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 307 · prototype

```
UE_API const TMap<const UIKRigDefinition *,TArray<FResolvedBoneChain>> & FRetargeterBoneChains::GetAllResolvedTargetBoneChains() const
```

[Разбор связанной реализации](symbols-0068.md#sym-67969)

Комментарий исходника

```
Get read only access to all resolved bone chains, for all IK Rigs used on the target
```

<a id="sym-69100"></a>

## FRetargeterBoneChains::GetResolvedBoneChainByName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 311 · prototype

```
UE_API const FResolvedBoneChain * FRetargeterBoneChains::GetResolvedBoneChainByName(const FName InChainName,const ERetargetSourceOrTarget SourceOrTarget,const UIKRigDefinition * TargetIKRig=nullptr) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67970)

Комментарий исходника

```
Get a fully resolved bone chain by name
If asking for a target chain, must supply the IK Rig it belongs to.
```

<a id="sym-69101"></a>

## FRetargeterBoneChains::UpdatePoseFromSkeleton

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 317 · prototype

```
UE_API void FRetargeterBoneChains::UpdatePoseFromSkeleton(const FRetargetSkeleton & InSkeleton,const ERetargetSourceOrTarget SourceOrTarget)
```

[Разбор связанной реализации](symbols-0068.md#sym-67972)

Комментарий исходника

```
Update all transforms stored in the chains. This is needed whenever the retarget pose is modified
```

<a id="sym-69102"></a>

## FRetargeterBoneChains::GetChainsThatContainBone

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 322 · prototype

```
UE_API TSet<FName> FRetargeterBoneChains::GetChainsThatContainBone(int32 InBoneIndex,ERetargetSourceOrTarget SourceOrTarget) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67973)

Комментарий исходника

```
Get a list of all chains that contain the bone with the given index
```

<a id="sym-69103"></a>

## FRetargeterBoneChains::Reset

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 325 · prototype

```
UE_API void FRetargeterBoneChains::Reset()
```

[Разбор связанной реализации](symbols-0068.md#sym-67974)

Комментарий исходника

```
Reset everything (between initializations)
```

<a id="sym-69104"></a>

## FIKRetargetProcessor::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 406 · prototype

```
UE_API void FIKRetargetProcessor::Initialize(const FRetargetInitParameters & Params)
```

[Разбор связанной реализации](symbols-0068.md#sym-67978)

Комментарий исходника

```
Initialize the retargeter to enable running it.
@param Params - The initialization settings and source/target skeletons.
```

<a id="sym-69105"></a>

## FIKRetargetProcessor::RunRetargeter

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 413 · prototype

```
UE_API TArray<FTransform> & FIKRetargetProcessor::RunRetargeter(const FRetargetRunParameters & Params)
```

[Разбор связанной реализации](symbols-0068.md#sym-67979)

Комментарий исходника

```
Run the retarget to generate a new pose.
@param Params - The input pose and runtime configuration.
@return The retargeted Component/Global space pose for the target skeleton
```

<a id="sym-69106"></a>

## FIKRetargetProcessor::IsInitialized

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 416 · prototype

```
UE_API bool FIKRetargetProcessor::IsInitialized() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68014)

Комментарий исходника

```
Get whether this processor is ready to call RunRetargeter() and generate new poses.
```

<a id="sym-69107"></a>

## FIKRetargetProcessor::SetNeedsInitialized

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 419 · prototype

```
UE_API void FIKRetargetProcessor::SetNeedsInitialized()
```

[Разбор связанной реализации](symbols-0069.md#sym-68015)

Комментарий исходника

```
Set that this processor needs to be reinitialized.
```

<a id="sym-69108"></a>

## FIKRetargetProcessor::WasInitializedWithTheseAssets

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 422 · prototype

```
UE_API bool FIKRetargetProcessor::WasInitializedWithTheseAssets(const USkeletalMesh * InSourceMesh,const USkeletalMesh * InTargetMesh,const UIKRetargeter * InRetargetAsset) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67997)

Комментарий исходника

```
Get whether this processor was initialized with these skeletal meshes and retarget asset
```

<a id="sym-69109"></a>

## FIKRetargetProcessor::UpdateRetargetPoseAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 429 · prototype

```
UE_API void FIKRetargetProcessor::UpdateRetargetPoseAtRuntime(const FName RetargetPoseToUseName,ERetargetSourceOrTarget SourceOrTarget)
```

[Разбор связанной реализации](symbols-0069.md#sym-68017)

Комментарий исходника

```
Does a partial reinitialization (at runtime) whenever the retarget pose is swapped to a different or if the
pose has been modified. Does nothing if the pose has not changed.
```

<a id="sym-69110"></a>

## FIKRetargetProcessor::GetSkeleton

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 432 · prototype

```
UE_API const FRetargetSkeleton & FIKRetargetProcessor::GetSkeleton(ERetargetSourceOrTarget SourceOrTarget) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68011)

Комментарий исходника

```
Get read-only access to either source or target skeleton.
```

<a id="sym-69111"></a>

## FIKRetargetProcessor::GetTargetSkeleton

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 436 · prototype

```
UE_API FTargetSkeleton & FIKRetargetProcessor::GetTargetSkeleton()
```

[Разбор связанной реализации](symbols-0069.md#sym-68012)

Комментарий исходника

```
Get read/write access to the target skeleton.
NOTE: this skeleton contains the output pose of the target skeleton
```

<a id="sym-69112"></a>

## FIKRetargetProcessor::GetTargetSkeleton

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 437 · prototype

```
UE_API const FTargetSkeleton & FIKRetargetProcessor::GetTargetSkeleton() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68013)

<a id="sym-69113"></a>

## FIKRetargetProcessor::GetBoneChains

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 440 · function

```
const FRetargeterBoneChains & FIKRetargetProcessor::GetBoneChains() const
```

Границы Ctags · строки 440–440

```
440 Возвращает AllBoneChains
```

<a id="sym-69114"></a>

## FIKRetargetProcessor::GetIKRigGoalContainer

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 445 · function

```
FIKRigGoalContainer & FIKRetargetProcessor::GetIKRigGoalContainer()
```

Границы Ctags · строки 445–445

```
445 Возвращает GoalContainer
```

<a id="sym-69115"></a>

## FIKRetargetProcessor::GetIKRigGoalContainer

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 446 · function

```
const FIKRigGoalContainer & FIKRetargetProcessor::GetIKRigGoalContainer() const
```

Границы Ctags · строки 446–446

```
446 Возвращает GoalContainer
```

<a id="sym-69116"></a>

## FIKRetargetProcessor::GetRetargetOps

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 449 · function

```
const TArray<FInstancedStruct> & FIKRetargetProcessor::GetRetargetOps() const
```

Границы Ctags · строки 449–449

```
449 Возвращает OpStack
```

<a id="sym-69117"></a>

## FIKRetargetProcessor::GetRetargetOpsByType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 452 · prototype

```
UE_API TArray<const FIKRetargetOpBase * > FIKRetargetProcessor::GetRetargetOpsByType(const UScriptStruct * OpType) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67992)

Комментарий исходника

```
Get list of ops of a given type
```

<a id="sym-69118"></a>

## FIKRetargetProcessor::GetRetargetOpByName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 455 · prototype

```
UE_API FIKRetargetOpBase * FIKRetargetProcessor::GetRetargetOpByName(const FName InOpName)
```

[Разбор связанной реализации](symbols-0068.md#sym-67993)

Комментарий исходника

```
Get an op with the given name
```

<a id="sym-69119"></a>

## FIKRetargetProcessor::GetFirstRetargetOpOfType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 459 · function

```
const T * FIKRetargetProcessor::GetFirstRetargetOpOfType(ERetargetOpsToSearch SourceOfOps=ERetargetOpsToSearch::ProcessorOps) const
```

AST · строки 459–486

```
462 Объявляет — const TArray<FInstancedStruct>* OpsToSearch;
463 Если (SourceOfOps == ERetargetOpsToSearch::AssetOps)
465   Если (!RetargeterAsset)
467     Возвращает nullptr
469   Записывает в OpsToSearch значение &RetargeterAsset->GetRetargetOps()
471 Иначе
473   Записывает в OpsToSearch значение &OpStack
477 Перебор — for (const FInstancedStruct& OpStruct : *OpsToSearch)
479   Если (OpStruct.GetScriptStruct()->IsChildOf(T::StaticStruct()))
481     Возвращает OpStruct.GetPtr<T>()
485 Возвращает nullptr
```

<a id="sym-69120"></a>

## FIKRetargetProcessor::IsIKForcedOff

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 489 · function

```
bool FIKRetargetProcessor::IsIKForcedOff() const
```

AST · строки 489–489

```
489 Возвращает bIKForcedOff
```

<a id="sym-69121"></a>

## FIKRetargetProcessor::GetRetargetAsset

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 492 · function

```
const UIKRetargeter * FIKRetargetProcessor::GetRetargetAsset() const
```

AST · строки 492–492

```
492 Возвращает RetargeterAsset
```

<a id="sym-69122"></a>

## FIKRetargetProcessor::OnPlaybackReset

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 495 · prototype

```
UE_API void FIKRetargetProcessor::OnPlaybackReset()
```

[Разбор связанной реализации](symbols-0068.md#sym-67994)

Комментарий исходника

```
Calls OnPlaybackReset() for all ops in the stack
```

<a id="sym-69123"></a>

## FIKRetargetProcessor::OnAnimGraphPreUpdateMainThread

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 498 · prototype

```
UE_API void FIKRetargetProcessor::OnAnimGraphPreUpdateMainThread(USkeletalMeshComponent & SourceMeshComponent,USkeletalMeshComponent & TargetMeshComponent)
```

[Разбор связанной реализации](symbols-0068.md#sym-67995)

Комментарий исходника

```
Calls AnimGraphPreUpdateMainThread() for all ops in the stack
```

<a id="sym-69124"></a>

## FIKRetargetProcessor::OnAnimGraphEvaluateAnyThread

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 501 · prototype

```
UE_API void FIKRetargetProcessor::OnAnimGraphEvaluateAnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-0068.md#sym-67996)

Комментарий исходника

```
Calls AnimGraphEvaluateAnyThread() for all ops in the stack
```

<a id="sym-69125"></a>

## FIKRetargetProcessor::GetPelvisBone

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 504 · prototype

```
UE_API FName FIKRetargetProcessor::GetPelvisBone(ERetargetSourceOrTarget SourceOrTarget,ERetargetOpsToSearch InOpsToSearch) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68019)

Комментарий исходника

```
Get name of the pelvis bone for either the source or target skeleton.
```

<a id="sym-69126"></a>

## FIKRetargetProcessor::ApplySourceScaleToPose

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 513 · prototype

```
UE_API void FIKRetargetProcessor::ApplySourceScaleToPose(TArray<FTransform> & InOutSourceGlobalPose) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68020)

Комментарий исходника

```
This scales the input source pose according to the source scale factor
This must be called outside of the retargeter itself because otherwise the pose may be scaled multiple times.
This is because we don't copy the source pose and we don't control when it's updated.
By explicitly scaling outside of RunRetargeter(), outside systems can scale it whenever they update it.
@param InOutSourceGlobalPose: an array of global space transforms for each bone in the source input pose
```

<a id="sym-69127"></a>

## FIKRetargetProcessor::GetSourceScaleFactor

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 516 · prototype

```
UE_API double FIKRetargetProcessor::GetSourceScaleFactor() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68022)

Комментарий исходника

```
Get the scale factor for the source pose (comes from presence of SourceScaleOp)
```

<a id="sym-69128"></a>

## FIKRetargetProcessor::GetPoseScale

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 519 · prototype

```
UE_API const FRetargetPoseScaleWithPivot & FIKRetargetProcessor::GetPoseScale(const ERetargetSourceOrTarget SourceOrTarget) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68023)

Комментарий исходника

```
Get the scale factor and pivot for the retarget pose (comes from presence of SourceScaleOp)
```

<a id="sym-69129"></a>

## FIKRetargetProcessor::DECLARE_MULTICAST_DELEGATE

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 527 · prototype

```
FIKRetargetProcessor::DECLARE_MULTICAST_DELEGATE(FOnRetargeterInitialized)
```

Явное объявление · строки 527–527

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRetargeterInitialized). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-69130"></a>

## FIKRetargetProcessor::IsBoneMapped

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 531 · prototype

```
UE_API bool FIKRetargetProcessor::IsBoneMapped(const FName BoneName,const ERetargetSourceOrTarget SourceOrTarget) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67998)

Комментарий исходника

```
Returns true if the bone is part of a retarget chain or root bone, false otherwise.
```

<a id="sym-69131"></a>

## FIKRetargetProcessor::GetBoneIndexFromName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 533 · prototype

```
UE_API int32 FIKRetargetProcessor::GetBoneIndexFromName(const FName BoneName,const ERetargetSourceOrTarget SourceOrTarget) const
```

[Разбор связанной реализации](symbols-0068.md#sym-67999)

Комментарий исходника

```
Returns index of the bone with the given name in either Source or Target skeleton.
```

<a id="sym-69132"></a>

## FIKRetargetProcessor::GetBoneChains

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 535 · prototype

```
UE_API const FRetargeterBoneChains & FIKRetargetProcessor::GetBoneChains()
```

[Разбор связанной реализации](symbols-0068.md#sym-68000)

Комментарий исходника

```
Get access to all the fully resolved bone chain data
```

<a id="sym-69133"></a>

## FIKRetargetProcessor::GetFirstChainForBone

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 537 · prototype

```
UE_API FName FIKRetargetProcessor::GetFirstChainForBone(const FName BoneName,const ERetargetSourceOrTarget SourceOrTarget) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68001)

Комментарий исходника

```
Returns name of the chain associated with this bone. Returns NAME_None if bone is not in a chain.
```

<a id="sym-69134"></a>

## FIKRetargetProcessor::GetAllChainNamesForBone

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 539 · prototype

```
UE_API TSet<FName> FIKRetargetProcessor::GetAllChainNamesForBone(const FName BoneName,const ERetargetSourceOrTarget SourceOrTarget) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68002)

Комментарий исходника

```
Returns names of all the chains associated with this bone. Returns empty set if bone is not in a chain.
```

<a id="sym-69135"></a>

## FIKRetargetProcessor::GetFirstChainMappingForBone

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 541 · prototype

```
UE_API bool FIKRetargetProcessor::GetFirstChainMappingForBone(const FName BoneName,const ERetargetSourceOrTarget SourceOrTarget,FName & OutChainContainingBone,FName & OutMappedChain) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68003)

Комментарий исходника

```
get the first mapping that contains the given bone, returns false if no mapping exists
```

<a id="sym-69136"></a>

## FIKRetargetProcessor::GetGlobalRetargetPoseAtParam

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 543 · prototype

```
UE_API FTransform FIKRetargetProcessor::GetGlobalRetargetPoseAtParam(const FName InChainName,const float Param,const ERetargetSourceOrTarget SourceOrTarget) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68004)

Комментарий исходника

```
Get a transform at a given param in a chain
```

<a id="sym-69137"></a>

## FIKRetargetProcessor::GetRetargetPoseBoneTransform

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 545 · prototype

```
UE_API FTransform FIKRetargetProcessor::GetRetargetPoseBoneTransform(const FName InBoneName,const ERetargetSourceOrTarget SourceOrTarget,ERetargetBoneSpace BoneSpace) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68005)

Комментарий исходника

```
Get a transform of a bone in the retarget pose
```

<a id="sym-69138"></a>

## FIKRetargetProcessor::GetParamOfBoneInChain

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 548 · prototype

```
UE_API float FIKRetargetProcessor::GetParamOfBoneInChain(const FName InBoneName,const ERetargetSourceOrTarget SourceOrTarget,const FName InChain=NAME_None) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68006)

Комментарий исходника

```
Get the param of the bone in it's retarget chain. Ranges from 0 to NumBonesInChain.
```

<a id="sym-69139"></a>

## FIKRetargetProcessor::GetClosestBoneToParam

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 550 · prototype

```
UE_API FName FIKRetargetProcessor::GetClosestBoneToParam(const FName InChainName,const float InParam,const ERetargetSourceOrTarget SourceOrTarget) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68007)

Комментарий исходника

```
Get the bone in the chain at the given param.
```

<a id="sym-69140"></a>

## FIKRetargetProcessor::GetFirstChainMappedToChain

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 552 · prototype

```
UE_API FName FIKRetargetProcessor::GetFirstChainMappedToChain(const FName InChainName,const ERetargetSourceOrTarget InSourceOrTarget) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68008)

Комментарий исходника

```
Get the chain mapped to this one.
```

<a id="sym-69141"></a>

## FIKRetargetProcessor::OnRetargeterInitialized

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 554 · function

```
FOnRetargeterInitialized & FIKRetargetProcessor::OnRetargeterInitialized()
```

Границы Ctags · строки 554–554

```
554 Возвращает RetargeterInitialized
```

<a id="sym-69142"></a>

## FIKRetargetProcessor::DebugDrawAllOps

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 556 · prototype

```
UE_API void FIKRetargetProcessor::DebugDrawAllOps(FPrimitiveDrawInterface * InPDI,const FIKRetargetDebugDrawState & EditorState) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68009)

Комментарий исходника

```
Run debug drawing on all ops in the stack
```

<a id="sym-69143"></a>

## FIKRetargetProcessor::UpdateOpsFromAnimSequence

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 559 · prototype

```
UE_API void FIKRetargetProcessor::UpdateOpsFromAnimSequence(UAnimSequence * Sequence,float FrameTime)
```

[Разбор связанной реализации](symbols-0069.md#sym-68010)

Комментарий исходника

```
Run UpdateFromAnimSequence on all ops
```

<a id="sym-69144"></a>

## FIKRetargetProcessor::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 565 · prototype

```
UE_API void FIKRetargetProcessor::Initialize(const USkeletalMesh * SourceSkeleton,const USkeletalMesh * TargetSkeleton,const UIKRetargeter * InRetargeterAsset,const FRetargetProfile & InCustomProfile,const bool bSuppressWarnings=false)
```

[Разбор связанной реализации](symbols-0068.md#sym-67980)

Комментарий исходника

```
BEGIN DEPRECATED API
```

<a id="sym-69145"></a>

## FIKRetargetProcessor::RunRetargeter

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 572 · prototype

```
UE_API TArray<FTransform> & FIKRetargetProcessor::RunRetargeter(TArray<FTransform> & InSourceGlobalPose,const FRetargetProfile & InProfile,const float InDeltaTime,const int32 InLOD=-1)
```

[Разбор связанной реализации](symbols-0068.md#sym-67981)

<a id="sym-69146"></a>

## FIKRetargetProcessor::UpdateSettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 614 · prototype

```
void FIKRetargetProcessor::UpdateSettingsAtRuntime(const FRetargetProfile * InProfile,const TArrayView<const FName> InOverrideSetsToApply,FInstancedPropertyBag * InVariables,TMap<FName,float> * InBoundCurveValues)
```

[Разбор связанной реализации](symbols-0069.md#sym-68016)

Комментарий исходника

```
Apply the settings stored in a retarget profile. As well as any stored property overrides.
```

<a id="sym-69147"></a>

## FIKRetargetProcessor::GenerateBasePoses

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 621 · prototype

```
void FIKRetargetProcessor::GenerateBasePoses(TArray<FTransform> & InSourceGlobalPose)
```

[Разбор связанной реализации](symbols-0068.md#sym-67982)

Комментарий исходника

```
Internal retarget phase that does simple bone-to-bone copying from source
```

<a id="sym-69148"></a>

## FIKRetargetProcessor::InitialOpStackSetup

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 624 · prototype

```
void FIKRetargetProcessor::InitialOpStackSetup(const TArray<FInstancedStruct> & OpsFromAsset,const FRetargetProfile * InRetargetProfile)
```

[Разбор связанной реализации](symbols-0068.md#sym-67975)

Комментарий исходника

```
Initial setup of the retarget op stack (copies op stack from asset into processor)
```

<a id="sym-69149"></a>

## FIKRetargetProcessor::InitializeRetargetOps

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 629 · prototype

```
void FIKRetargetProcessor::InitializeRetargetOps()
```

[Разбор связанной реализации](symbols-0068.md#sym-67976)

Комментарий исходника

```
Run Initialize() on all ops then collects retargeted bones and call PostInitialize() on each Op
```

<a id="sym-69150"></a>

## FIKRetargetProcessor::RunRetargetOps

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 632 · prototype

```
void FIKRetargetProcessor::RunRetargetOps(const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose,const double InDeltaTime,const int32 InLOD)
```

[Разбор связанной реализации](symbols-0068.md#sym-67983)

Комментарий исходника

```
Run all post process operations on the retargeted result.
```

<a id="sym-69151"></a>

## FIKRetargetProcessor::ShouldExecuteOp

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 639 · prototype

```
bool FIKRetargetProcessor::ShouldExecuteOp(const FIKRetargetOpBase & InOp,int32 InLOD)
```

[Разбор связанной реализации](symbols-0068.md#sym-67984)

Комментарий исходника

```
Helper function to determine if an op should run this frame
```

<a id="sym-69152"></a>

## FIKRetargetProcessor::FRetargetOpCall::FRetargetOpCall

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 667 · function

```
FIKRetargetProcessor::FRetargetOpCall::FRetargetOpCall(const ERetargetOpPhase InPhase,FOpEntry * InOpEntry)
```

AST · строки 667–667

```
667 Инициализирует — : Phase(InPhase), OpEntry(InOpEntry)
667 Пустое тело функции.
```

<a id="sym-69153"></a>

## FIKRetargetProcessor::FRetargetOpCall::GetOp

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 668 · prototype

```
FIKRetargetOpBase * FIKRetargetProcessor::FRetargetOpCall::GetOp()
```

[Разбор связанной реализации](symbols-0068.md#sym-67985)

<a id="sym-69154"></a>

## FIKRetargetProcessor::FRetargetOpCall::GetParentOp

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 669 · prototype

```
FIKRetargetOpBase * FIKRetargetProcessor::FRetargetOpCall::GetParentOp()
```

[Разбор связанной реализации](symbols-0068.md#sym-67986)

<a id="sym-69155"></a>

## FIKRetargetProcessor::BuildExecutionStack

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 676 · prototype

```
void FIKRetargetProcessor::BuildExecutionStack(int32 InLOD,TArray<FRetargetOpCall> & OutStack)
```

[Разбор связанной реализации](symbols-0068.md#sym-67987)

<a id="sym-69156"></a>

## FIKRetargetProcessor::BuildInitializationStack

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 678 · prototype

```
void FIKRetargetProcessor::BuildInitializationStack(TArray<FRetargetOpCall> & OutStack)
```

[Разбор связанной реализации](symbols-0068.md#sym-67988)

<a id="sym-69157"></a>

## FIKRetargetProcessor::InitializeOpEntries

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 680 · prototype

```
void FIKRetargetProcessor::InitializeOpEntries()
```

[Разбор связанной реализации](symbols-0068.md#sym-67989)

<a id="sym-69158"></a>

## UIKRetargetProcessor::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 700 · function

```
void UIKRetargetProcessor::Initialize(const USkeletalMesh * SourceSkeleton,const USkeletalMesh * TargetSkeleton,const UIKRetargeter * InRetargeterAsset,const FRetargetProfile & Settings,const bool bSuppressWarnings=false)
```

Передаёт управление Processor.Initialize с аргументами SourceSkeleton, TargetSkeleton, InRetargeterAsset, Settings, bSuppressWarnings. Сам вызов записан как отдельная инструкция.

AST · строки 700–708

```
707 Вызывает Processor.Initialize(SourceSkeleton, TargetSkeleton, InRetargeterAsset, Settings, bSuppressWarnings)
```

<a id="sym-69159"></a>

## UIKRetargetProcessor::RunRetargeter

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 710 · function

```
TArray<FTransform> & UIKRetargetProcessor::RunRetargeter(TArray<FTransform> & InSourceGlobalPose,const TMap<FName,float> & SpeedValuesFromCurves,const float DeltaTime,const FRetargetProfile & Profile)
```

Возвращает результат Processor.RunRetargeter с аргументами InSourceGlobalPose, Profile, DeltaTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 710–717

```
716 Возвращает Processor.RunRetargeter(InSourceGlobalPose, Profile, DeltaTime)
```

<a id="sym-69160"></a>

## UIKRetargetProcessor::UpdateRetargetPoseAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 719 · function

```
void UIKRetargetProcessor::UpdateRetargetPoseAtRuntime(const FName NewRetargetPoseName,ERetargetSourceOrTarget SourceOrTarget)
```

Передаёт управление Processor.UpdateRetargetPoseAtRuntime с аргументами NewRetargetPoseName, SourceOrTarget. Сам вызов записан как отдельная инструкция.

AST · строки 719–724

```
723 Вызывает Processor.UpdateRetargetPoseAtRuntime(NewRetargetPoseName, SourceOrTarget)
```

<a id="sym-69161"></a>

## UIKRetargetProcessor::GetSkeleton

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 726 · function

```
const FRetargetSkeleton & UIKRetargetProcessor::GetSkeleton(ERetargetSourceOrTarget SourceOrTarget) const
```

Возвращает результат Processor.GetSkeleton с аргументами SourceOrTarget. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 726–729

```
728 Возвращает Processor.GetSkeleton(SourceOrTarget)
```

<a id="sym-69162"></a>

## UIKRetargetProcessor::GetRetargetRoot

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 730 · function

```
FName UIKRetargetProcessor::GetRetargetRoot(ERetargetSourceOrTarget SourceOrTarget) const
```

Возвращает результат Processor.GetPelvisBone с аргументами SourceOrTarget, ERetargetOpsToSearch::AssetOps. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 730–733

```
732 Возвращает Processor.GetPelvisBone(SourceOrTarget, ERetargetOpsToSearch::AssetOps)
```

<a id="sym-69163"></a>

## UIKRetargetProcessor::IsInitialized

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 734 · function

```
bool UIKRetargetProcessor::IsInitialized() const
```

Возвращает результат Processor.IsInitialized без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 734–737

```
736 Возвращает Processor.IsInitialized()
```

<a id="sym-69164"></a>

## UIKRetargetProcessor::WasInitializedWithTheseAssets

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 738 · function

```
bool UIKRetargetProcessor::WasInitializedWithTheseAssets(const USkeletalMesh * InSourceMesh,const USkeletalMesh * InTargetMesh,const UIKRetargeter * InRetargetAsset) const
```

Возвращает результат Processor.WasInitializedWithTheseAssets с аргументами InSourceMesh, InTargetMesh, InRetargetAsset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 738–744

```
743 Возвращает Processor.WasInitializedWithTheseAssets(InSourceMesh, InTargetMesh, InRetargetAsset)
```

<a id="sym-69165"></a>

## UIKRetargetProcessor::GetRetargetOps

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 745 · function

```
const TArray<TObjectPtr<URetargetOpBase>> & UIKRetargetProcessor::GetRetargetOps() const
```

Границы Ctags · строки 745–748

```
747 Возвращает DummyStack
```

<a id="sym-69166"></a>

## UIKRetargetProcessor::GetGlobalSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 749 · function

```
const FRetargetGlobalSettings & UIKRetargetProcessor::GetGlobalSettings() const
```

Границы Ctags · строки 749–752

```
751 Возвращает DummyGlobalSettings
```

<a id="sym-69167"></a>

## UIKRetargetProcessor::ResetPlanting

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 753 · function

```
void UIKRetargetProcessor::ResetPlanting()
```

Передаёт управление Processor.OnPlaybackReset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 753–756

```
755 Вызывает Processor.OnPlaybackReset()
```

<a id="sym-69168"></a>

## UIKRetargetProcessor::SetNeedsInitialized

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 757 · function

```
void UIKRetargetProcessor::SetNeedsInitialized()
```

Передаёт управление Processor.SetNeedsInitialized без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 757–760

```
759 Вызывает Processor.SetNeedsInitialized()
```

<a id="sym-69169"></a>

## UIKRetargetProcessor::IsBoneRetargeted

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 765 · function

```
bool UIKRetargetProcessor::IsBoneRetargeted(const FName BoneName,const ERetargetSourceOrTarget SourceOrTarget) const
```

Возвращает результат Processor.IsBoneMapped с аргументами BoneName, SourceOrTarget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 765–768

```
767 Возвращает Processor.IsBoneMapped(BoneName, SourceOrTarget)
```

<a id="sym-69170"></a>

## UIKRetargetProcessor::GetBoneIndexFromName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 769 · function

```
int32 UIKRetargetProcessor::GetBoneIndexFromName(const FName BoneName,const ERetargetSourceOrTarget SourceOrTarget) const
```

Возвращает результат Processor.GetBoneIndexFromName с аргументами BoneName, SourceOrTarget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 769–772

```
771 Возвращает Processor.GetBoneIndexFromName(BoneName, SourceOrTarget)
```

<a id="sym-69171"></a>

## UIKRetargetProcessor::GetChainNameForBone

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 773 · function

```
FName UIKRetargetProcessor::GetChainNameForBone(const FName BoneName,const ERetargetSourceOrTarget SourceOrTarget) const
```

Возвращает результат Processor.GetFirstChainForBone с аргументами BoneName, SourceOrTarget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 773–776

```
775 Возвращает Processor.GetFirstChainForBone(BoneName, SourceOrTarget)
```

<a id="sym-69172"></a>

## UIKRetargetProcessor::GetGlobalRetargetPoseAtParam

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 777 · function

```
FTransform UIKRetargetProcessor::GetGlobalRetargetPoseAtParam(const FName InChainName,const float Param,const ERetargetSourceOrTarget SourceOrTarget) const
```

Возвращает результат Processor.GetGlobalRetargetPoseAtParam с аргументами InChainName, Param, SourceOrTarget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 777–780

```
779 Возвращает Processor.GetGlobalRetargetPoseAtParam(InChainName, Param, SourceOrTarget)
```

<a id="sym-69173"></a>

## UIKRetargetProcessor::GetRetargetPoseBoneTransform

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 781 · function

```
FTransform UIKRetargetProcessor::GetRetargetPoseBoneTransform(const FName InBoneName,const ERetargetSourceOrTarget SourceOrTarget,ERetargetBoneSpace BoneSpace) const
```

Возвращает результат Processor.GetRetargetPoseBoneTransform с аргументами InBoneName, SourceOrTarget, BoneSpace. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 781–784

```
783 Возвращает Processor.GetRetargetPoseBoneTransform(InBoneName, SourceOrTarget, BoneSpace)
```

<a id="sym-69174"></a>

## UIKRetargetProcessor::GetParamOfBoneInChain

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 785 · function

```
float UIKRetargetProcessor::GetParamOfBoneInChain(const FName InBoneName,const ERetargetSourceOrTarget SourceOrTarget) const
```

Возвращает результат Processor.GetParamOfBoneInChain с аргументами InBoneName, SourceOrTarget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 785–788

```
787 Возвращает Processor.GetParamOfBoneInChain(InBoneName, SourceOrTarget)
```

<a id="sym-69175"></a>

## UIKRetargetProcessor::GetClosestBoneToParam

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 789 · function

```
FName UIKRetargetProcessor::GetClosestBoneToParam(const FName InChainName,const float InParam,const ERetargetSourceOrTarget SourceOrTarget) const
```

Возвращает результат Processor.GetClosestBoneToParam с аргументами InChainName, InParam, SourceOrTarget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 789–792

```
791 Возвращает Processor.GetClosestBoneToParam(InChainName, InParam, SourceOrTarget)
```

<a id="sym-69176"></a>

## UIKRetargetProcessor::GetMappedChainName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProcessor.h, строка 793 · function

```
FName UIKRetargetProcessor::GetMappedChainName(const FName InChainName,const ERetargetSourceOrTarget SourceOrTarget)
```

Возвращает результат Processor.GetFirstChainMappedToChain с аргументами InChainName, SourceOrTarget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 793–796

```
795 Возвращает Processor.GetFirstChainMappedToChain(InChainName, SourceOrTarget)
```

<a id="sym-69177"></a>

## FRetargetOpProfile::FRetargetOpProfile

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProfile.h, строка 32 · prototype

```
FRetargetOpProfile::FRetargetOpProfile()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-69178"></a>

## FRetargetOpProfile::FRetargetOpProfile

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProfile.h, строка 34 · prototype

```
UE_API FRetargetOpProfile::FRetargetOpProfile(const FName InOpName,const UScriptStruct * InSettingsType,const FIKRetargetOpSettingsBase * InOpSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68024)

<a id="sym-69179"></a>

## FRetargetOpProfile::CopySettingsToOp

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProfile.h, строка 45 · prototype

```
bool FRetargetOpProfile::CopySettingsToOp(FInstancedStruct & InOutOpStruct,ECopyOpSettingsContext InApplyContext) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68026)

Комментарий исходника

```
* Applies the stored settings from this profile into the provided operation's instance data.
@param InOutOpStruct     The destination operation struct to receive these settings.
@param InApplyContext    The execution context (e.g., Runtime vs Editor). In Runtime mode, 
overrides that require reinitialization will be skipped.
@return True if the settings were compatible and successfully applied, false otherwise.
```

<a id="sym-69180"></a>

## FRetargetOpProfile::CopyFromOtherOpProfile

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProfile.h, строка 51 · prototype

```
void FRetargetOpProfile::CopyFromOtherOpProfile(const FRetargetOpProfile & OtherOpProfile)
```

[Разбор связанной реализации](symbols-0069.md#sym-68025)

Комментарий исходника

```
Duplicates all settings from another op profile.
@param OtherOpProfile    The source profile to copy settings data from.
```

<a id="sym-69181"></a>

## FRetargetOpProfile::CreateControllerIfNeeded

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProfile.h, строка 57 · prototype

```
UIKRetargetOpControllerBase * FRetargetOpProfile::CreateControllerIfNeeded(UObject * Outer)
```

[Разбор связанной реализации](symbols-0069.md#sym-68027)

Комментарий исходника

```
* Helper utility for operations to instantiate and retrieve their associated controller.
@param Outer             The UObject that will own the newly created controller.
@return A pointer to the existing or newly created controller base.
```

<a id="sym-69182"></a>

## FRetargetProfile::FRetargetProfile

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProfile.h, строка 87 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FRetargetProfile::FRetargetProfile()
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-69183"></a>

## FRetargetProfile::FRetargetProfile

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProfile.h, строка 88 · prototype

```
FRetargetProfile::FRetargetProfile(const FRetargetProfile &)
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-69184"></a>

## FRetargetProfile::FRetargetProfile

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProfile.h, строка 89 · prototype

```
FRetargetProfile::FRetargetProfile(FRetargetProfile &&)
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-69185"></a>

## FRetargetProfile::operator =

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProfile.h, строка 90 · prototype

```
FRetargetProfile & FRetargetProfile::operator =(const FRetargetProfile &)
```

Явное объявление · строки 90–90

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-69186"></a>

## FRetargetProfile::operator =

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProfile.h, строка 91 · prototype

```
FRetargetProfile & FRetargetProfile::operator =(FRetargetProfile &&)
```

Явное объявление · строки 91–91

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-69187"></a>

## FRetargetProfile::FillProfileWithAssetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProfile.h, строка 120 · prototype

```
UE_API void FRetargetProfile::FillProfileWithAssetSettings(const UIKRetargeter * InAsset)
```

[Разбор связанной реализации](symbols-0069.md#sym-68028)

<a id="sym-69188"></a>

## FRetargetProfile::MergeWithOtherProfile

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProfile.h, строка 122 · prototype

```
UE_API void FRetargetProfile::MergeWithOtherProfile(const FRetargetProfile & OtherProfile)
```

[Разбор связанной реализации](symbols-0069.md#sym-68029)

<a id="sym-69189"></a>

## FRetargetProfile::FindMatchingOpProfile

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProfile.h, строка 124 · prototype

```
UE_API FRetargetOpProfile * FRetargetProfile::FindMatchingOpProfile(const FRetargetOpProfile & OtherOpProfile)
```

[Разбор связанной реализации](symbols-0069.md#sym-68030)

<a id="sym-69190"></a>

## FRetargetProfile::ApplyOpProfilesToOpStruct

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProfile.h, строка 126 · prototype

```
UE_API bool FRetargetProfile::ApplyOpProfilesToOpStruct(FInstancedStruct & InOutOpStruct,const ECopyOpSettingsContext InCopyContext) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68031)

<a id="sym-69191"></a>

## FRetargetProfile::GetOpProfileByName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProfile.h, строка 128 · prototype

```
UE_API FRetargetOpProfile * FRetargetProfile::GetOpProfileByName(const FName InOpName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68032)

<a id="sym-69192"></a>

## FRetargetProfile::GetOpSettingsByTypeInProfile

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProfile.h, строка 132 · function

```
void FRetargetProfile::GetOpSettingsByTypeInProfile(TArray<T * > & OutMatchingOpSettings)
```

AST · строки 132–144

```
134 Объявляет — const UScriptStruct* SettingsTypeToMatch = T::StaticStruct();
136 Перебор — for (FRetargetOpProfile& OpProfile : RetargetOpProfiles)
138   Объявляет — FInstancedStruct& OpSettingsStruct = OpProfile.SettingsToApply;
139   Если (OpSettingsStruct.GetScriptStruct() == SettingsTypeToMatch)
141     Вызывает OutMatchingOpSettings.Add(OpSettingsStruct.GetMutablePtr<T>())
```

<a id="sym-69193"></a>

## FRetargetProfile::MergeDeprecatedProperties

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProfile.h, строка 154 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FRetargetProfile::MergeDeprecatedProperties(const FRetargetProfile & OtherProfile)
```

[Разбор связанной реализации](symbols-0069.md#sym-68035)

Комментарий исходника

```
consolidating/isolating deprecation code
```

<a id="sym-69194"></a>

## URetargetProfileLibrary::CopyRetargetProfileFromRetargetAsset

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProfile.h, строка 199 · prototype

```
FRetargetProfile URetargetProfileLibrary::CopyRetargetProfileFromRetargetAsset(const UIKRetargeter * InRetargetAsset)
```

[Разбор связанной реализации](symbols-0069.md#sym-68033)

<a id="sym-69195"></a>

## URetargetProfileLibrary::GetOpControllerFromRetargetProfile

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargetProfile.h, строка 202 · prototype

```
UIKRetargetOpControllerBase * URetargetProfileLibrary::GetOpControllerFromRetargetProfile(FRetargetProfile & InRetargetProfile,const FName InRetargetOpName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68034)

<a id="sym-69196"></a>

## FIKRetargetPose::FIKRetargetPose

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 38 · prototype

```
FIKRetargetPose::FIKRetargetPose()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-69197"></a>

## FIKRetargetPose::GetDeltaRotationForBone

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 40 · prototype

```
UE_API FQuat FIKRetargetPose::GetDeltaRotationForBone(const FName BoneName) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68073)

<a id="sym-69198"></a>

## FIKRetargetPose::SetDeltaRotationForBone

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 41 · prototype

```
UE_API void FIKRetargetPose::SetDeltaRotationForBone(FName BoneName,const FQuat & RotationDelta)
```

[Разбор связанной реализации](symbols-0069.md#sym-68074)

<a id="sym-69199"></a>

## FIKRetargetPose::GetAllDeltaRotations

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 42 · function

```
const TMap<FName,FQuat> & FIKRetargetPose::GetAllDeltaRotations() const
```

Границы Ctags · строки 42–42

```
42 Возвращает BoneRotationOffsets
```

<a id="sym-69200"></a>

## FIKRetargetPose::GetRootTranslationDelta

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 44 · prototype

```
UE_API FVector FIKRetargetPose::GetRootTranslationDelta() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68075)

<a id="sym-69201"></a>

## FIKRetargetPose::SetRootTranslationDelta

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 45 · prototype

```
UE_API void FIKRetargetPose::SetRootTranslationDelta(const FVector & TranslationDelta)
```

[Разбор связанной реализации](symbols-0069.md#sym-68076)

<a id="sym-69202"></a>

## FIKRetargetPose::AddToRootTranslationDelta

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 46 · prototype

```
UE_API void FIKRetargetPose::AddToRootTranslationDelta(const FVector & TranslationDelta)
```

[Разбор связанной реализации](symbols-0069.md#sym-68077)

<a id="sym-69203"></a>

## FIKRetargetPose::SortHierarchically

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 48 · prototype

```
UE_API void FIKRetargetPose::SortHierarchically(const FIKRigSkeleton & Skeleton)
```

[Разбор связанной реализации](symbols-0069.md#sym-68078)

<a id="sym-69204"></a>

## FIKRetargetPose::GetVersion

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 50 · function

```
int32 FIKRetargetPose::GetVersion() const
```

AST · строки 50–50

```
50 Возвращает Version
```

<a id="sym-69205"></a>

## FIKRetargetPose::IncrementVersion

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 51 · function

```
void FIKRetargetPose::IncrementVersion()
```

AST · строки 51–51

```
51 Операция — ++Version
```

<a id="sym-69206"></a>

## UIKRetargeter::UIKRetargeter

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 76 · prototype

```
UE_API UIKRetargeter::UIKRetargeter(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0069.md#sym-68040)

<a id="sym-69207"></a>

## UIKRetargeter::GetIKRig

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 79 · prototype

```
UE_API const UIKRigDefinition * UIKRetargeter::GetIKRig(ERetargetSourceOrTarget SourceOrTarget) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68041)

Комментарий исходника

```
Get read-only access to the source or target IK Rig asset
```

<a id="sym-69208"></a>

## UIKRetargeter::GetIKRigWriteable

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 82 · prototype

```
UE_API UIKRigDefinition * UIKRetargeter::GetIKRigWriteable(ERetargetSourceOrTarget SourceOrTarget) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68042)

Комментарий исходника

```
Get read-write access to the source IK Rig asset.
WARNING: do not use for editing the data model. Use Controller class instead.
```

<a id="sym-69209"></a>

## UIKRetargeter::GetPreviewMesh

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 85 · prototype

```
UE_API USkeletalMesh * UIKRetargeter::GetPreviewMesh(ERetargetSourceOrTarget SourceOrTarget) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68043)

Комментарий исходника

```
Get read-only access to preview meshes
```

<a id="sym-69210"></a>

## UIKRetargeter::GetRetargetOps

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 89 · function

```
const TArray<FInstancedStruct> & UIKRetargeter::GetRetargetOps() const
```

Границы Ctags · строки 89–89

```
89 Возвращает RetargetOps
```

<a id="sym-69211"></a>

## UIKRetargeter::GetFirstRetargetOpOfType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 92 · function

```
T * UIKRetargeter::GetFirstRetargetOpOfType()
```

AST · строки 92–103

```
94 Перебор — for (FInstancedStruct& OpStruct : RetargetOps)
96   Если (OpStruct.GetScriptStruct()->IsChildOf(T::StaticStruct()))
98     Возвращает OpStruct.GetMutablePtr<T>()
102 Возвращает nullptr
```

<a id="sym-69212"></a>

## UIKRetargeter::GetAllRetargetOpsOfType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 106 · function

```
TArray<T * > UIKRetargeter::GetAllRetargetOpsOfType()
```

AST · строки 106–122

```
108 Объявляет — TArray<T*> Results;
110 Перебор — for (FInstancedStruct& OpStruct : RetargetOps)
112   Если (OpStruct.GetScriptStruct()->IsChildOf(T::StaticStruct()))
114     Если (T* Instance = OpStruct.GetMutablePtr<T>())
116       Вызывает Results.Add(Instance)
121 Возвращает Results
```

<a id="sym-69213"></a>

## UIKRetargeter::GetRetargetOpByName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 124 · prototype

```
UE_API const FIKRetargetOpBase * UIKRetargeter::GetRetargetOpByName(const FName & InOpName) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68080)

Комментарий исходника

```
Get a retarget op by name
```

<a id="sym-69214"></a>

## UIKRetargeter::GetRetargetOpByNameNonConst

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 127 · prototype

```
UE_API FIKRetargetOpBase * UIKRetargeter::GetRetargetOpByNameNonConst(const FName & InOpName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68081)

Комментарий исходника

```
Get a retarget op by name non-const
NOTE: be careful with this, general op-editing should be done through a controller
```

<a id="sym-69215"></a>

## UIKRetargeter::GetIndexOfRetargetOp

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 129 · prototype

```
UE_API int32 UIKRetargeter::GetIndexOfRetargetOp(const FIKRetargetOpBase * InOp) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68082)

Комментарий исходника

```
Get index of a retarget op
```

<a id="sym-69216"></a>

## UIKRetargeter::GetCurrentRetargetPose

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 131 · prototype

```
UE_API const FIKRetargetPose * UIKRetargeter::GetCurrentRetargetPose(const ERetargetSourceOrTarget & SourceOrTarget) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68083)

Комментарий исходника

```
Get read-only access to a retarget pose
```

<a id="sym-69217"></a>

## UIKRetargeter::GetCurrentRetargetPoseName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 133 · prototype

```
UE_API FName UIKRetargeter::GetCurrentRetargetPoseName(const ERetargetSourceOrTarget & SourceOrTarget) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68084)

Комментарий исходника

```
Get name of the current retarget pose
```

<a id="sym-69218"></a>

## UIKRetargeter::GetRetargetPoseByName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 135 · prototype

```
UE_API const FIKRetargetPose * UIKRetargeter::GetRetargetPoseByName(const ERetargetSourceOrTarget & SourceOrTarget,const FName PoseName) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68085)

Комментарий исходника

```
Get read-only access to a retarget pose
```

<a id="sym-69219"></a>

## UIKRetargeter::GetDefaultPoseName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 137 · prototype

```
UE_API const FName UIKRetargeter::GetDefaultPoseName()
```

[Разбор связанной реализации](symbols-0069.md#sym-68086)

Комментарий исходника

```
Get name of default pose
```

<a id="sym-69220"></a>

## UIKRetargeter::GetCurrentProfile

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 140 · prototype

```
UE_API const FRetargetProfile * UIKRetargeter::GetCurrentProfile() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68087)

Комментарий исходника

```
Get the current retarget profile (may be null)
```

<a id="sym-69221"></a>

## UIKRetargeter::GetProfileByName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 142 · prototype

```
UE_API const FRetargetProfile * UIKRetargeter::GetProfileByName(const FName & ProfileName) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68088)

Комментарий исходника

```
Get the retarget profile by name (may be null)
```

<a id="sym-69222"></a>

## UIKRetargeter::GetOverrideSets

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 145 · function

```
const TMap<FName,FRetargetOverrideSet> & UIKRetargeter::GetOverrideSets() const
```

Границы Ctags · строки 145–145

```
145 Возвращает OverrideSets
```

<a id="sym-69223"></a>

## UIKRetargeter::GetOverrideSetsWriteable

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 147 · function

```
TMap<FName,FRetargetOverrideSet> & UIKRetargeter::GetOverrideSetsWriteable()
```

Границы Ctags · строки 147–147

```
147 Возвращает OverrideSets
```

<a id="sym-69224"></a>

## UIKRetargeter::GetOverrideSetsToApply

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 149 · prototype

```
UE_API const TArray<FName> & UIKRetargeter::GetOverrideSetsToApply() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68089)

Комментарий исходника

```
Get all the override sets that are enabled
```

<a id="sym-69225"></a>

## UIKRetargeter::GetOverrideSetByName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 151 · prototype

```
UE_API const FRetargetOverrideSet * UIKRetargeter::GetOverrideSetByName(const FName & OverrideName) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68090)

Комментарий исходника

```
Get a set of overrides by name (may be null)
```

<a id="sym-69226"></a>

## UIKRetargeter::GetOverrideVersion

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 153 · function

```
int32 UIKRetargeter::GetOverrideVersion() const
```

AST · строки 153–153

```
153 Возвращает OverridesVersion
```

<a id="sym-69227"></a>

## UIKRetargeter::GetVariables

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 156 · function

```
FRetargetVariableContainer & UIKRetargeter::GetVariables()
```

Границы Ctags · строки 156–156

```
156 Возвращает Variables
```

<a id="sym-69228"></a>

## UIKRetargeter::GetVersion

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 159 · function

```
int32 UIKRetargeter::GetVersion() const
```

AST · строки 159–159

```
159 Возвращает Version
```

<a id="sym-69229"></a>

## UIKRetargeter::IncrementVersion

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 161 · function

```
void UIKRetargeter::IncrementVersion() const
```

AST · строки 161–161

```
161 Операция — ++Version
```

<a id="sym-69230"></a>

## UIKRetargeter::HasSourceIKRig

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 165 · function

```
bool UIKRetargeter::HasSourceIKRig() const
```

Результат определяет оператор != для левого операнда SourceIKRigAsset и правого операнда nullptr.

AST · строки 165–165

```
165 Возвращает SourceIKRigAsset != nullptr
```

<a id="sym-69231"></a>

## UIKRetargeter::HasTargetIKRig

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 169 · function

```
bool UIKRetargeter::HasTargetIKRig() const
```

Результат определяет оператор != для левого операнда TargetIKRigAsset и правого операнда nullptr.

AST · строки 169–169

```
169 Возвращает TargetIKRigAsset != nullptr
```

<a id="sym-69232"></a>

## UIKRetargeter::PostDuplicate

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 172 · prototype

```
UE_API void UIKRetargeter::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0069.md#sym-68044)

Комментарий исходника

```
UObject
```

<a id="sym-69233"></a>

## UIKRetargeter::Serialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 173 · prototype

```
UE_API void UIKRetargeter::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0069.md#sym-68045)

<a id="sym-69234"></a>

## UIKRetargeter::PostLoad

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 174 · prototype

```
UE_API void UIKRetargeter::PostLoad()
```

[Разбор связанной реализации](symbols-0069.md#sym-68046)

<a id="sym-69235"></a>

## UIKRetargeter::DeclareConstructClasses

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 177 · prototype

```
UE_API void UIKRetargeter::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-0069.md#sym-68072)

<a id="sym-69236"></a>

## UIKRetargeter::GetSourceIKRigPropertyName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 182 · prototype

```
UE_API const FName UIKRetargeter::GetSourceIKRigPropertyName()
```

[Разбор связанной реализации](symbols-0069.md#sym-68036)

Комментарий исходника

```
Get name of Source IK Rig property
```

<a id="sym-69237"></a>

## UIKRetargeter::GetTargetIKRigPropertyName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 184 · prototype

```
UE_API const FName UIKRetargeter::GetTargetIKRigPropertyName()
```

[Разбор связанной реализации](symbols-0069.md#sym-68037)

Комментарий исходника

```
Get name of Target IK Rig property
```

<a id="sym-69238"></a>

## UIKRetargeter::GetSourcePreviewMeshPropertyName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 186 · prototype

```
UE_API const FName UIKRetargeter::GetSourcePreviewMeshPropertyName()
```

[Разбор связанной реализации](symbols-0069.md#sym-68038)

Комментарий исходника

```
Get name of Source Preview Mesh property
```

<a id="sym-69239"></a>

## UIKRetargeter::GetTargetPreviewMeshPropertyName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 188 · prototype

```
UE_API const FName UIKRetargeter::GetTargetPreviewMeshPropertyName()
```

[Разбор связанной реализации](symbols-0069.md#sym-68039)

Комментарий исходника

```
Get name of Target Preview Mesh property
```

<a id="sym-69240"></a>

## UIKRetargeter::GetChainMapping

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 204 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FRetargetChainMapping & UIKRetargeter::GetChainMapping()
```

Границы Ctags · строки 204–204

```
204 Возвращает ChainMap_DEPRECATED
```

<a id="sym-69241"></a>

## UIKRetargeter::GetChainMapping

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 208 · function

```
const FRetargetChainMapping & UIKRetargeter::GetChainMapping() const
```

Границы Ctags · строки 208–208

```
208 Возвращает ChainMap_DEPRECATED
```

<a id="sym-69242"></a>

## UIKRetargeter::GetAllChainSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 212 · function

```
const TArray<TObjectPtr<URetargetChainSettings>> & UIKRetargeter::GetAllChainSettings() const
```

Границы Ctags · строки 212–212

```
212 Возвращает ChainSettings_DEPRECATED
```

<a id="sym-69243"></a>

## UIKRetargeter::GetChainMapByName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 216 · prototype

```
UE_API const TObjectPtr<URetargetChainSettings> UIKRetargeter::GetChainMapByName(const FName & TargetChainName) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68091)

Комментарий исходника

```
Get read-only access to the chain map for a given chain (null if chain not in retargeter)
```

<a id="sym-69244"></a>

## UIKRetargeter::GetChainSettingsByName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 220 · prototype

```
UE_API const FTargetChainSettings * UIKRetargeter::GetChainSettingsByName(const FName & TargetChainName) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68093)

Комментарий исходника

```
Get read-only access to the chain settings for a given chain (null if chain not in retargeter)
```

<a id="sym-69245"></a>

## UIKRetargeter::GetRootSettingsUObject

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 224 · function

```
URetargetRootSettings * UIKRetargeter::GetRootSettingsUObject() const
```

AST · строки 224–224

```
224 Возвращает RootSettings_DEPRECATED
```

<a id="sym-69246"></a>

## UIKRetargeter::GetGlobalSettingsUObject

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 228 · function

```
UIKRetargetGlobalSettings * UIKRetargeter::GetGlobalSettingsUObject() const
```

AST · строки 228–228

```
228 Возвращает GlobalSettings_DEPRECATED
```

<a id="sym-69247"></a>

## UIKRetargeter::GetGlobalSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 232 · function

```
const FRetargetGlobalSettings & UIKRetargeter::GetGlobalSettings() const
```

Границы Ctags · строки 232–232

```
232 Возвращает GlobalSettings_DEPRECATED->Settings
```

<a id="sym-69248"></a>

## UIKRetargeter::GetChainUsingGoalFromRetargetAsset

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 237 · prototype

```
UE_API FTargetChainSettings UIKRetargeter::GetChainUsingGoalFromRetargetAsset(const UIKRetargeter * RetargetAsset,const FName IKGoalName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68094)

Комментарий исходника

```
Returns the chain settings associated with a given Goal in an IK Retargeter Asset using the given profile name (optional)
```

<a id="sym-69249"></a>

## UIKRetargeter::GetChainSettingsFromRetargetAsset

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 244 · prototype

```
UE_API FTargetChainSettings UIKRetargeter::GetChainSettingsFromRetargetAsset(const UIKRetargeter * RetargetAsset,const FName TargetChainName,const FName OptionalProfileName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68095)

Комментарий исходника

```
Returns the chain settings associated with a given target chain in an IK Retargeter Asset using the given profile name (optional)
```

<a id="sym-69250"></a>

## UIKRetargeter::GetChainSettingsFromRetargetProfile

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 252 · prototype

```
UE_API FTargetChainSettings UIKRetargeter::GetChainSettingsFromRetargetProfile(FRetargetProfile & RetargetProfile,const FName TargetChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68096)

Комментарий исходника

```
Returns the chain settings associated with a given target chain in the supplied Retarget Profile.
```

<a id="sym-69251"></a>

## UIKRetargeter::GetRootSettingsFromRetargetAsset

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 259 · prototype

```
UE_API void UIKRetargeter::GetRootSettingsFromRetargetAsset(const UIKRetargeter * RetargetAsset,const FName OptionalProfileName,FTargetRootSettings & OutSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68097)

Комментарий исходника

```
Returns the root settings in an IK Retargeter Asset using the given profile name (optional)
```

<a id="sym-69252"></a>

## UIKRetargeter::GetRootSettingsFromRetargetProfile

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 267 · prototype

```
UE_API FTargetRootSettings UIKRetargeter::GetRootSettingsFromRetargetProfile(FRetargetProfile & RetargetProfile)
```

[Разбор связанной реализации](symbols-0069.md#sym-68098)

Комментарий исходника

```
Returns the root settings in the supplied Retarget Profile.
```

<a id="sym-69253"></a>

## UIKRetargeter::GetGlobalSettingsFromRetargetAsset

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 272 · prototype

```
UE_API void UIKRetargeter::GetGlobalSettingsFromRetargetAsset(const UIKRetargeter * RetargetAsset,const FName OptionalProfileName,FRetargetGlobalSettings & OutSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68099)

Комментарий исходника

```
Returns the global settings in an IK Retargeter Asset using the given profile name (optional)
```

<a id="sym-69254"></a>

## UIKRetargeter::GetGlobalSettingsFromRetargetProfile

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 280 · prototype

```
UE_API FRetargetGlobalSettings UIKRetargeter::GetGlobalSettingsFromRetargetProfile(FRetargetProfile & RetargetProfile)
```

[Разбор связанной реализации](symbols-0069.md#sym-68100)

Комментарий исходника

```
Returns the global settings in the supplied Retarget Profile.
```

<a id="sym-69255"></a>

## UIKRetargeter::SetGlobalSettingsInRetargetProfile

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 285 · prototype

```
UE_API void UIKRetargeter::SetGlobalSettingsInRetargetProfile(FRetargetProfile & RetargetProfile,const FRetargetGlobalSettings & GlobalSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68101)

Комментарий исходника

```
Set the global settings in a retarget profile (will set bApplyGlobalSettings to true).
```

<a id="sym-69256"></a>

## UIKRetargeter::SetRootSettingsInRetargetProfile

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 292 · prototype

```
UE_API void UIKRetargeter::SetRootSettingsInRetargetProfile(FRetargetProfile & RetargetProfile,const FTargetRootSettings & RootSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68102)

Комментарий исходника

```
Set the root settings in a retarget profile (will set bApplyRootSettings to true).
```

<a id="sym-69257"></a>

## UIKRetargeter::SetChainSettingsInRetargetProfile

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 299 · prototype

```
UE_API void UIKRetargeter::SetChainSettingsInRetargetProfile(FRetargetProfile & RetargetProfile,const FTargetChainSettings & ChainSettings,const FName TargetChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68103)

Комментарий исходника

```
Set the chain settings in a retarget profile (will set bApplyChainSettings to true).
```

<a id="sym-69258"></a>

## UIKRetargeter::SetChainFKSettingsInRetargetProfile

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 307 · prototype

```
UE_API void UIKRetargeter::SetChainFKSettingsInRetargetProfile(FRetargetProfile & RetargetProfile,const FTargetChainFKSettings & FKSettings,const FName TargetChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68104)

Комментарий исходника

```
Set the chain FK settings in a retarget profile (will set bApplyChainSettings to true).
```

<a id="sym-69259"></a>

## UIKRetargeter::SetChainIKSettingsInRetargetProfile

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 315 · prototype

```
UE_API void UIKRetargeter::SetChainIKSettingsInRetargetProfile(FRetargetProfile & RetargetProfile,const FTargetChainIKSettings & IKSettings,const FName TargetChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68105)

Комментарий исходника

```
Set the chain IK settings in a retarget profile (will set bApplyChainSettings to true).
```

<a id="sym-69260"></a>

## UIKRetargeter::SetChainSpeedPlantSettingsInRetargetProfile

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 323 · prototype

```
UE_API void UIKRetargeter::SetChainSpeedPlantSettingsInRetargetProfile(FRetargetProfile & RetargetProfile,const FTargetChainSpeedPlantSettings & SpeedPlantSettings,const FName TargetChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68106)

Комментарий исходника

```
Set the chain Speed Plant settings in a retarget profile (will set bApplyChainSettings to true).
```

<a id="sym-69261"></a>

## UIKRetargeter::PostLoadOldSettingsToNew

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 336 · prototype

```
void UIKRetargeter::PostLoadOldSettingsToNew()
```

[Разбор связанной реализации](symbols-0069.md#sym-68048)

Комментарий исходника

```
upgrade old assets to new data formats
```

<a id="sym-69262"></a>

## UIKRetargeter::PostLoadOldOpsToNewStructOps

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 337 · prototype

```
UE_API void UIKRetargeter::PostLoadOldOpsToNewStructOps()
```

[Разбор связанной реализации](symbols-0069.md#sym-68049)

<a id="sym-69263"></a>

## UIKRetargeter::PostLoadConvertEverythingToOps

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 338 · prototype

```
UE_API void UIKRetargeter::PostLoadConvertEverythingToOps()
```

[Разбор связанной реализации](symbols-0069.md#sym-68051)

<a id="sym-69264"></a>

## UIKRetargeter::PostLoadPutChainMappingInOps

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 339 · prototype

```
UE_API void UIKRetargeter::PostLoadPutChainMappingInOps()
```

[Разбор связанной реализации](symbols-0069.md#sym-68052)

<a id="sym-69265"></a>

## UIKRetargeter::PostLoadSplitIKChainsOp

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 340 · prototype

```
UE_API void UIKRetargeter::PostLoadSplitIKChainsOp()
```

[Разбор связанной реализации](symbols-0069.md#sym-68053)

<a id="sym-69266"></a>

## UIKRetargeter::PostLoadSplitOps

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 341 · prototype

```
UE_API void UIKRetargeter::PostLoadSplitOps()
```

[Разбор связанной реализации](symbols-0069.md#sym-68063)

<a id="sym-69267"></a>

## UIKRetargeter::CleanRetargetPoses

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 343 · prototype

```
UE_API void UIKRetargeter::CleanRetargetPoses()
```

[Разбор связанной реализации](symbols-0069.md#sym-68066)

<a id="sym-69268"></a>

## UIKRetargeter::CleanOpStack

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 344 · prototype

```
UE_API void UIKRetargeter::CleanOpStack()
```

[Разбор связанной реализации](symbols-0069.md#sym-68067)

<a id="sym-69269"></a>

## UIKRetargeter::PostLoadOpStack

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 345 · prototype

```
UE_API void UIKRetargeter::PostLoadOpStack()
```

[Разбор связанной реализации](symbols-0069.md#sym-68071)

<a id="sym-69270"></a>

## UIKRetargeter::GetCleanAndUniqueOpName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/IKRetargeter.h, строка 349 · prototype

```
UE_API FName UIKRetargeter::GetCleanAndUniqueOpName(const FName & InOpName,const int32 InIndexOfOp)
```

[Разбор связанной реализации](symbols-0069.md#sym-68064)

Комментарий исходника

```
make the provided op name valid and unique
NOTE: if InIndexOfOp is INDEX_None, then it assumes this is a new op
```

<a id="sym-69271"></a>

## FIKRetargetAdditivePoseOpSettings::GetControllerType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/AdditivePoseOp.h, строка 26 · prototype

```
UE_API const UClass * FIKRetargetAdditivePoseOpSettings::GetControllerType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68107)

<a id="sym-69272"></a>

## FIKRetargetAdditivePoseOpSettings::CopySettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/AdditivePoseOp.h, строка 28 · prototype

```
UE_API void FIKRetargetAdditivePoseOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

[Разбор связанной реализации](symbols-0069.md#sym-68108)

<a id="sym-69273"></a>

## FIKRetargetAdditivePoseOp::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/AdditivePoseOp.h, строка 36 · prototype

```
UE_API bool FIKRetargetAdditivePoseOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & Log)
```

[Разбор связанной реализации](symbols-0069.md#sym-68109)

<a id="sym-69274"></a>

## FIKRetargetAdditivePoseOp::Run

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/AdditivePoseOp.h, строка 43 · prototype

```
UE_API void FIKRetargetAdditivePoseOp::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

[Разбор связанной реализации](symbols-0069.md#sym-68110)

<a id="sym-69275"></a>

## FIKRetargetAdditivePoseOp::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/AdditivePoseOp.h, строка 49 · prototype

```
UE_API FIKRetargetOpSettingsBase * FIKRetargetAdditivePoseOp::GetSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68111)

<a id="sym-69276"></a>

## FIKRetargetAdditivePoseOp::GetSettingsType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/AdditivePoseOp.h, строка 51 · prototype

```
UE_API const UScriptStruct * FIKRetargetAdditivePoseOp::GetSettingsType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68112)

<a id="sym-69277"></a>

## FIKRetargetAdditivePoseOp::GetType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/AdditivePoseOp.h, строка 53 · prototype

```
UE_API const UScriptStruct * FIKRetargetAdditivePoseOp::GetType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68113)

<a id="sym-69278"></a>

## FIKRetargetAdditivePoseOp::ApplyAdditivePose

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/AdditivePoseOp.h, строка 57 · prototype

```
void FIKRetargetAdditivePoseOp::ApplyAdditivePose(FIKRetargetProcessor & InProcessor,TArray<FTransform> & OutTargetGlobalPose)
```

[Разбор связанной реализации](symbols-0069.md#sym-68114)

<a id="sym-69279"></a>

## UIKRetargetAdditivePoseController::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/AdditivePoseOp.h, строка 76 · prototype

```
UE_API FIKRetargetAdditivePoseOpSettings UIKRetargetAdditivePoseController::GetSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68115)

Комментарий исходника

```
Get the current op settings as a struct.
@return FIKRetargetPoseOpSettings struct with the current settings used by the op.
```

<a id="sym-69280"></a>

## UIKRetargetAdditivePoseController::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/AdditivePoseOp.h, строка 81 · prototype

```
UE_API void UIKRetargetAdditivePoseController::SetSettings(FIKRetargetAdditivePoseOpSettings InSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68116)

Комментарий исходника

```
Set the op settings. Input is a custom struct type for this op.
@param InSettings a FIKRetargetPoseOpSettings struct containing all the settings to apply to this op
```

<a id="sym-69281"></a>

## FPoleVectorMatcher::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/AlignPoleVectorOp.h, строка 27 · prototype

```
bool FPoleVectorMatcher::Initialize(const FRetargetPoleVectorSettings * InSettings,const FResolvedBoneChain & InSourceBoneChain,const FResolvedBoneChain & InTargetBoneChain,const FRetargetSkeleton & InSourceSkeleton,const FRetargetSkeleton & InTargetSkeleton)
```

[Разбор связанной реализации](symbols-0069.md#sym-68117)

<a id="sym-69282"></a>

## FPoleVectorMatcher::MatchPoleVector

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/AlignPoleVectorOp.h, строка 34 · prototype

```
void FPoleVectorMatcher::MatchPoleVector(const TArray<FTransform> & SourceGlobalPose,const FRetargetSkeleton & TargetSkeleton,TArray<FTransform> & OutTargetGlobalPose)
```

[Разбор связанной реализации](symbols-0069.md#sym-68118)

<a id="sym-69283"></a>

## FPoleVectorMatcher::CalculateBestPoleAxisForChain

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/AlignPoleVectorOp.h, строка 41 · prototype

```
EAxis::Type FPoleVectorMatcher::CalculateBestPoleAxisForChain(const TArray<int32> & BoneIndices,const TArray<FTransform> & GlobalPose)
```

[Разбор связанной реализации](symbols-0069.md#sym-68119)

<a id="sym-69284"></a>

## FPoleVectorMatcher::CalculatePoleVector

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/AlignPoleVectorOp.h, строка 45 · prototype

```
FVector FPoleVectorMatcher::CalculatePoleVector(const EAxis::Type & PoleAxis,const TArray<int32> & BoneIndices,const TArray<FTransform> & GlobalPose)
```

[Разбор связанной реализации](symbols-0069.md#sym-68120)

<a id="sym-69285"></a>

## FPoleVectorMatcher::GetMostDifferentAxis

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/AlignPoleVectorOp.h, строка 50 · prototype

```
EAxis::Type FPoleVectorMatcher::GetMostDifferentAxis(const FTransform & Transform,const FVector & InNormal)
```

[Разбор связанной реализации](symbols-0069.md#sym-68121)

<a id="sym-69286"></a>

## FPoleVectorMatcher::GetChainAxisNormalized

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/AlignPoleVectorOp.h, строка 54 · prototype

```
FVector FPoleVectorMatcher::GetChainAxisNormalized(const TArray<int32> & BoneIndices,const TArray<FTransform> & GlobalPose)
```

[Разбор связанной реализации](symbols-0069.md#sym-68122)

<a id="sym-69287"></a>

## FRetargetPoleVectorSettings::FRetargetPoleVectorSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/AlignPoleVectorOp.h, строка 64 · prototype

```
FRetargetPoleVectorSettings::FRetargetPoleVectorSettings()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-69288"></a>

## FRetargetPoleVectorSettings::FRetargetPoleVectorSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/AlignPoleVectorOp.h, строка 65 · function

```
FRetargetPoleVectorSettings::FRetargetPoleVectorSettings(FName InTargetChainName)
```

AST · строки 65–65

```
65 Инициализирует — : TargetChainName(InTargetChainName)
65 Пустое тело функции.
```

<a id="sym-69289"></a>

## FRetargetPoleVectorSettings::operator ==

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/AlignPoleVectorOp.h, строка 89 · prototype

```
UE_API bool FRetargetPoleVectorSettings::operator ==(const FRetargetPoleVectorSettings & Other) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68123)

<a id="sym-69290"></a>

## FRetargetPoleVectorSettings::GetName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/AlignPoleVectorOp.h, строка 90 · function

```
FName FRetargetPoleVectorSettings::GetName() const
```

AST · строки 90–90

```
90 Возвращает TargetChainName
```

<a id="sym-69291"></a>

## FRetargetPoleVectorSettings::SetName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/AlignPoleVectorOp.h, строка 91 · function

```
void FRetargetPoleVectorSettings::SetName(const FName InName)
```

Выполняет присваивание TargetChainName из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 91–91

```
91 Записывает в TargetChainName значение InName
```

<a id="sym-69292"></a>

## FIKRetargetAlignPoleVectorOpSettings::MergePoleVectorSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/AlignPoleVectorOp.h, строка 110 · prototype

```
UE_API void FIKRetargetAlignPoleVectorOpSettings::MergePoleVectorSettings(const FRetargetPoleVectorSettings & InSettingsToMerge)
```

[Разбор связанной реализации](symbols-0069.md#sym-68124)

<a id="sym-69293"></a>

## FIKRetargetAlignPoleVectorOpSettings::GetControllerType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/AlignPoleVectorOp.h, строка 112 · prototype

```
UE_API const UClass * FIKRetargetAlignPoleVectorOpSettings::GetControllerType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68125)

<a id="sym-69294"></a>

## FIKRetargetAlignPoleVectorOpSettings::CopySettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/AlignPoleVectorOp.h, строка 114 · prototype

```
UE_API void FIKRetargetAlignPoleVectorOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

[Разбор связанной реализации](symbols-0069.md#sym-68126)

<a id="sym-69295"></a>

## FIKRetargetAlignPoleVectorOp::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/AlignPoleVectorOp.h, строка 122 · prototype

```
UE_API bool FIKRetargetAlignPoleVectorOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & InLog)
```

[Разбор связанной реализации](symbols-0069.md#sym-68127)

<a id="sym-69296"></a>

## FIKRetargetAlignPoleVectorOp::Run

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/AlignPoleVectorOp.h, строка 129 · prototype

```
UE_API void FIKRetargetAlignPoleVectorOp::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

[Разбор связанной реализации](symbols-0069.md#sym-68128)

<a id="sym-69297"></a>

## FIKRetargetAlignPoleVectorOp::OnAddedToStack

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/AlignPoleVectorOp.h, строка 135 · prototype

```
UE_API void FIKRetargetAlignPoleVectorOp::OnAddedToStack(const UIKRetargeter * InRetargetAsset,const FIKRetargetOpBase * InParentOp)
```

[Разбор связанной реализации](symbols-0069.md#sym-68129)

<a id="sym-69298"></a>

## FIKRetargetAlignPoleVectorOp::OnAssignIKRig

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/AlignPoleVectorOp.h, строка 137 · prototype

```
void FIKRetargetAlignPoleVectorOp::OnAssignIKRig(const ERetargetSourceOrTarget SourceOrTarget,const UIKRigDefinition * InIKRig,const FIKRetargetOpBase * InParentOp)
```

[Разбор связанной реализации](symbols-0069.md#sym-68130)

<a id="sym-69299"></a>

## FIKRetargetAlignPoleVectorOp::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/AlignPoleVectorOp.h, строка 139 · prototype

```
UE_API FIKRetargetOpSettingsBase * FIKRetargetAlignPoleVectorOp::GetSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68131)

<a id="sym-69300"></a>

## FIKRetargetAlignPoleVectorOp::GetSettingsType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/AlignPoleVectorOp.h, строка 141 · prototype

```
UE_API const UScriptStruct * FIKRetargetAlignPoleVectorOp::GetSettingsType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68132)

<a id="sym-69301"></a>

## FIKRetargetAlignPoleVectorOp::GetType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/AlignPoleVectorOp.h, строка 143 · prototype

```
UE_API const UScriptStruct * FIKRetargetAlignPoleVectorOp::GetType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68133)

<a id="sym-69302"></a>

## FIKRetargetAlignPoleVectorOp::GetCustomTargetIKRig

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/AlignPoleVectorOp.h, строка 145 · prototype

```
UE_API const UIKRigDefinition * FIKRetargetAlignPoleVectorOp::GetCustomTargetIKRig() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68134)

<a id="sym-69303"></a>

## FIKRetargetAlignPoleVectorOp::GetChainMapping

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/AlignPoleVectorOp.h, строка 147 · prototype

```
UE_API FRetargetChainMapping * FIKRetargetAlignPoleVectorOp::GetChainMapping()
```

[Разбор связанной реализации](symbols-0069.md#sym-68135)

<a id="sym-69304"></a>

## FIKRetargetAlignPoleVectorOp::OnTargetChainRenamed

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/AlignPoleVectorOp.h, строка 149 · prototype

```
UE_API void FIKRetargetAlignPoleVectorOp::OnTargetChainRenamed(const FName InOldChainName,const FName InNewChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68136)

<a id="sym-69305"></a>

## FIKRetargetAlignPoleVectorOp::OnReinitPropertyEdited

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/AlignPoleVectorOp.h, строка 151 · prototype

```
UE_API void FIKRetargetAlignPoleVectorOp::OnReinitPropertyEdited(const FPropertyChangedEvent * InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0069.md#sym-68137)

<a id="sym-69306"></a>

## FIKRetargetAlignPoleVectorOp::GetWarningMessage

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/AlignPoleVectorOp.h, строка 154 · prototype

```
UE_API FText FIKRetargetAlignPoleVectorOp::GetWarningMessage() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68138)

<a id="sym-69307"></a>

## FIKRetargetAlignPoleVectorOp::ResetChainSettingsToDefault

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/AlignPoleVectorOp.h, строка 155 · prototype

```
UE_API void FIKRetargetAlignPoleVectorOp::ResetChainSettingsToDefault(const FName & InChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68139)

<a id="sym-69308"></a>

## FIKRetargetAlignPoleVectorOp::AreChainSettingsAtDefault

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/AlignPoleVectorOp.h, строка 156 · prototype

```
UE_API bool FIKRetargetAlignPoleVectorOp::AreChainSettingsAtDefault(const FName & InChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68140)

<a id="sym-69309"></a>

## FIKRetargetAlignPoleVectorOp::GetChainSettingsMemory

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/AlignPoleVectorOp.h, строка 157 · prototype

```
UE_API uint8 * FIKRetargetAlignPoleVectorOp::GetChainSettingsMemory(const FName InChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68141)

<a id="sym-69310"></a>

## FIKRetargetAlignPoleVectorOp::ApplyIKRigs

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/AlignPoleVectorOp.h, строка 168 · prototype

```
void FIKRetargetAlignPoleVectorOp::ApplyIKRigs(const UIKRigDefinition * InSourceIKRig,const UIKRigDefinition * InTargetIKRig)
```

[Разбор связанной реализации](symbols-0069.md#sym-68142)

<a id="sym-69311"></a>

## UIKRetargetAlignPoleVectorController::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/AlignPoleVectorOp.h, строка 183 · prototype

```
UE_API FIKRetargetAlignPoleVectorOpSettings UIKRetargetAlignPoleVectorController::GetSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68144)

Комментарий исходника

```
Get the current op settings as a struct.
@return FIKRetargetAlignPoleVectorOpSettings struct with the current settings used by the op.
```

<a id="sym-69312"></a>

## UIKRetargetAlignPoleVectorController::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/AlignPoleVectorOp.h, строка 188 · prototype

```
UE_API void UIKRetargetAlignPoleVectorController::SetSettings(FIKRetargetAlignPoleVectorOpSettings InSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68145)

Комментарий исходника

```
Set the op settings. Input is a custom struct type for this op.
@param InSettings a FIKRetargetAlignPoleVectorOpSettings struct containing all the settings to apply to this op
```

<a id="sym-69313"></a>

## FIKRetargetBlendToSourceChainSettings::FIKRetargetBlendToSourceChainSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/BlendToSourceOp.h, строка 21 · prototype

```
FIKRetargetBlendToSourceChainSettings::FIKRetargetBlendToSourceChainSettings()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-69314"></a>

## FIKRetargetBlendToSourceChainSettings::FIKRetargetBlendToSourceChainSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/BlendToSourceOp.h, строка 22 · function

```
FIKRetargetBlendToSourceChainSettings::FIKRetargetBlendToSourceChainSettings(const FName InTargetChainName)
```

AST · строки 22–22

```
22 Инициализирует — : TargetChainName(InTargetChainName)
22 Пустое тело функции.
```

<a id="sym-69315"></a>

## FIKRetargetBlendToSourceChainSettings::operator ==

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/BlendToSourceOp.h, строка 23 · prototype

```
bool FIKRetargetBlendToSourceChainSettings::operator ==(const FIKRetargetBlendToSourceChainSettings & Other) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68146)

<a id="sym-69316"></a>

## FIKRetargetBlendToSourceChainSettings::GetName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/BlendToSourceOp.h, строка 24 · function

```
FName FIKRetargetBlendToSourceChainSettings::GetName() const
```

AST · строки 24–24

```
24 Возвращает TargetChainName
```

<a id="sym-69317"></a>

## FIKRetargetBlendToSourceChainSettings::SetName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/BlendToSourceOp.h, строка 25 · function

```
void FIKRetargetBlendToSourceChainSettings::SetName(const FName InName)
```

Выполняет присваивание TargetChainName из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–25

```
25 Записывает в TargetChainName значение InName
```

<a id="sym-69318"></a>

## FIKRetargetBlendToSourceOpSettings::GetControllerType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/BlendToSourceOp.h, строка 77 · prototype

```
const UClass * FIKRetargetBlendToSourceOpSettings::GetControllerType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68147)

<a id="sym-69319"></a>

## FIKRetargetBlendToSourceOpSettings::CopySettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/BlendToSourceOp.h, строка 79 · prototype

```
void FIKRetargetBlendToSourceOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

[Разбор связанной реализации](symbols-0069.md#sym-68148)

<a id="sym-69320"></a>

## FIKChainToBlend::FIKChainToBlend

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/BlendToSourceOp.h, строка 84 · prototype

```
FIKChainToBlend::FIKChainToBlend()
```

Явное объявление · строки 84–84

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-69321"></a>

## FIKChainToBlend::FIKChainToBlend

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/BlendToSourceOp.h, строка 85 · function

```
FIKChainToBlend::FIKChainToBlend(const FResolvedBoneChain & InSourceBoneChain,const FResolvedBoneChain & InTargetBoneChain,const FIKRetargetBlendToSourceChainSettings & InSettings)
```

AST · строки 85–89

```
89 Инициализирует — : SourceBoneChain(&InSourceBoneChain), TargetBoneChain(&InTargetBoneChain), Settings(&InSettings)
89 Пустое тело функции.
```

<a id="sym-69322"></a>

## FIKChainToBlend::Run

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/BlendToSourceOp.h, строка 91 · prototype

```
void FIKChainToBlend::Run(FIKRigGoalContainer & InGoalContainer,const TArray<FTransform> & InSourceGlobalPose,const FIKRetargetBlendToSourceOpSettings & InOpSettings,const FIKRetargetPelvisMotionOp * InPelvisMotionOp) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68149)

<a id="sym-69323"></a>

## FIKChainToBlend::DebugDraw

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/BlendToSourceOp.h, строка 98 · prototype

```
void FIKChainToBlend::DebugDraw(FPrimitiveDrawInterface * InPDI,const FTransform & InComponentTransform,const double InDrawSize) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68150)

<a id="sym-69324"></a>

## FIKRetargetBlendToSourceOp::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/BlendToSourceOp.h, строка 121 · prototype

```
bool FIKRetargetBlendToSourceOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & InLog)
```

[Разбор связанной реализации](symbols-0069.md#sym-68151)

<a id="sym-69325"></a>

## FIKRetargetBlendToSourceOp::Run

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/BlendToSourceOp.h, строка 128 · prototype

```
void FIKRetargetBlendToSourceOp::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

[Разбор связанной реализации](symbols-0069.md#sym-68152)

<a id="sym-69326"></a>

## FIKRetargetBlendToSourceOp::OnAddedToStack

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/BlendToSourceOp.h, строка 134 · prototype

```
void FIKRetargetBlendToSourceOp::OnAddedToStack(const UIKRetargeter * InRetargetAsset,const FIKRetargetOpBase * InParentOp)
```

[Разбор связанной реализации](symbols-0069.md#sym-68157)

<a id="sym-69327"></a>

## FIKRetargetBlendToSourceOp::OnAssignIKRig

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/BlendToSourceOp.h, строка 136 · prototype

```
void FIKRetargetBlendToSourceOp::OnAssignIKRig(const ERetargetSourceOrTarget SourceOrTarget,const UIKRigDefinition * InIKRig,const FIKRetargetOpBase * InParentOp)
```

[Разбор связанной реализации](symbols-0069.md#sym-68158)

<a id="sym-69328"></a>

## FIKRetargetBlendToSourceOp::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/BlendToSourceOp.h, строка 138 · prototype

```
FIKRetargetOpSettingsBase * FIKRetargetBlendToSourceOp::GetSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68153)

<a id="sym-69329"></a>

## FIKRetargetBlendToSourceOp::GetSettingsType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/BlendToSourceOp.h, строка 140 · prototype

```
const UScriptStruct * FIKRetargetBlendToSourceOp::GetSettingsType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68154)

<a id="sym-69330"></a>

## FIKRetargetBlendToSourceOp::GetType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/BlendToSourceOp.h, строка 142 · prototype

```
const UScriptStruct * FIKRetargetBlendToSourceOp::GetType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68155)

<a id="sym-69331"></a>

## FIKRetargetBlendToSourceOp::GetParentOpType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/BlendToSourceOp.h, строка 144 · prototype

```
const UScriptStruct * FIKRetargetBlendToSourceOp::GetParentOpType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68156)

<a id="sym-69332"></a>

## FIKRetargetBlendToSourceOp::OnTargetChainRenamed

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/BlendToSourceOp.h, строка 146 · prototype

```
void FIKRetargetBlendToSourceOp::OnTargetChainRenamed(const FName InOldChainName,const FName InNewChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68159)

<a id="sym-69333"></a>

## FIKRetargetBlendToSourceOp::OnParentReinitPropertyEdited

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/BlendToSourceOp.h, строка 148 · prototype

```
void FIKRetargetBlendToSourceOp::OnParentReinitPropertyEdited(const FIKRetargetOpBase & InParentOp,const FPropertyChangedEvent * InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0069.md#sym-68160)

<a id="sym-69334"></a>

## FIKRetargetBlendToSourceOp::DebugDraw

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/BlendToSourceOp.h, строка 155 · prototype

```
void FIKRetargetBlendToSourceOp::DebugDraw(FPrimitiveDrawInterface * InPDI,const FTransform & InSourceTransform,const FTransform & InComponentTransform,const double InComponentScale,const FIKRetargetDebugDrawState & InEditorState) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68164)

<a id="sym-69335"></a>

## FIKRetargetBlendToSourceOp::HasDebugDrawing

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/BlendToSourceOp.h, строка 161 · function

```
bool FIKRetargetBlendToSourceOp::HasDebugDrawing()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 161–161

```
161 Возвращает true
```

<a id="sym-69336"></a>

## FIKRetargetBlendToSourceOp::ResetChainSettingsToDefault

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/BlendToSourceOp.h, строка 162 · prototype

```
void FIKRetargetBlendToSourceOp::ResetChainSettingsToDefault(const FName & InChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68165)

<a id="sym-69337"></a>

## FIKRetargetBlendToSourceOp::AreChainSettingsAtDefault

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/BlendToSourceOp.h, строка 163 · prototype

```
bool FIKRetargetBlendToSourceOp::AreChainSettingsAtDefault(const FName & InChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68166)

<a id="sym-69338"></a>

## FIKRetargetBlendToSourceOp::GetChainSettingsMemory

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/BlendToSourceOp.h, строка 164 · prototype

```
uint8 * FIKRetargetBlendToSourceOp::GetChainSettingsMemory(const FName InChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68167)

<a id="sym-69339"></a>

## FIKRetargetBlendToSourceOp::RegenerateChainSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/BlendToSourceOp.h, строка 167 · prototype

```
void FIKRetargetBlendToSourceOp::RegenerateChainSettings(const FIKRetargetOpBase * InParentOp)
```

[Разбор связанной реализации](symbols-0069.md#sym-68161)

<a id="sym-69340"></a>

## UIKRetargetBlendToSourceController::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/BlendToSourceOp.h, строка 185 · prototype

```
FIKRetargetBlendToSourceOpSettings UIKRetargetBlendToSourceController::GetSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68162)

Комментарий исходника

```
Get the current op settings as a struct.
@return FIKBlendToSourceChainSettings struct with the current settings used by the op.
```

<a id="sym-69341"></a>

## UIKRetargetBlendToSourceController::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/BlendToSourceOp.h, строка 190 · prototype

```
void UIKRetargetBlendToSourceController::SetSettings(FIKRetargetBlendToSourceOpSettings InSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68163)

Комментарий исходника

```
Set the op settings. Input is a custom struct type for this op.
@param InSettings a FIKBlendToSourceChainSettings struct containing all the settings to apply to this op
```

<a id="sym-69342"></a>

## FIKRetargetCopyBasePoseOpSettings::GetControllerType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/CopyBasePoseOp.h, строка 35 · prototype

```
UE_API const UClass * FIKRetargetCopyBasePoseOpSettings::GetControllerType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68168)

<a id="sym-69343"></a>

## FIKRetargetCopyBasePoseOpSettings::CopySettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/CopyBasePoseOp.h, строка 37 · prototype

```
UE_API void FIKRetargetCopyBasePoseOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

[Разбор связанной реализации](symbols-0069.md#sym-68169)

<a id="sym-69344"></a>

## FIKRetargetCopyBasePoseOpSettings::PostLoad

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/CopyBasePoseOp.h, строка 40 · prototype

```
void FIKRetargetCopyBasePoseOpSettings::PostLoad(const FIKRigObjectVersion::Type InVersion)
```

[Разбор связанной реализации](symbols-0069.md#sym-68170)

Комментарий исходника

```
Custom serialization to handle conversion from deprecated CopyBasePoseRoot to CopyFromStart
```

<a id="sym-69345"></a>

## FIKRetargetCopyBasePoseOpSettings::Serialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/CopyBasePoseOp.h, строка 41 · prototype

```
bool FIKRetargetCopyBasePoseOpSettings::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0069.md#sym-68171)

<a id="sym-69346"></a>

## FIKRetargetCopyBasePoseOp::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/CopyBasePoseOp.h, строка 61 · prototype

```
UE_API bool FIKRetargetCopyBasePoseOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & Log)
```

[Разбор связанной реализации](symbols-0069.md#sym-68172)

<a id="sym-69347"></a>

## FIKRetargetCopyBasePoseOp::Run

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/CopyBasePoseOp.h, строка 68 · prototype

```
void FIKRetargetCopyBasePoseOp::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

[Разбор связанной реализации](symbols-0069.md#sym-68173)

<a id="sym-69348"></a>

## FIKRetargetCopyBasePoseOp::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/CopyBasePoseOp.h, строка 74 · prototype

```
UE_API FIKRetargetOpSettingsBase * FIKRetargetCopyBasePoseOp::GetSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68174)

<a id="sym-69349"></a>

## FIKRetargetCopyBasePoseOp::GetSettingsType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/CopyBasePoseOp.h, строка 76 · prototype

```
UE_API const UScriptStruct * FIKRetargetCopyBasePoseOp::GetSettingsType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68175)

<a id="sym-69350"></a>

## FIKRetargetCopyBasePoseOp::GetType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/CopyBasePoseOp.h, строка 78 · prototype

```
UE_API const UScriptStruct * FIKRetargetCopyBasePoseOp::GetType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68176)

<a id="sym-69351"></a>

## FIKRetargetCopyBasePoseOp::IsSingleton

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/CopyBasePoseOp.h, строка 80 · function

```
bool FIKRetargetCopyBasePoseOp::IsSingleton() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 80–80

```
80 Возвращает true
```

<a id="sym-69352"></a>

## UIKRetargetCopyBasePoseController::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/CopyBasePoseOp.h, строка 104 · prototype

```
UE_API FIKRetargetCopyBasePoseOpSettings UIKRetargetCopyBasePoseController::GetSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68177)

Комментарий исходника

```
Get the current op settings as a struct.
@return FIKRetargetCopyBasePoseOpSettings struct with the current settings used by the op.
```

<a id="sym-69353"></a>

## UIKRetargetCopyBasePoseController::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/CopyBasePoseOp.h, строка 109 · prototype

```
UE_API void UIKRetargetCopyBasePoseController::SetSettings(FIKRetargetCopyBasePoseOpSettings InSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68178)

Комментарий исходника

```
Set the op settings. Input is a custom struct type for this op.
@param InSettings a FIKRetargetCopyBasePoseOpSettings struct containing all the settings to apply to this op
```

<a id="sym-69354"></a>

## UIKRetargetCopyBasePoseController::SetCopyFromStart

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/CopyBasePoseOp.h, строка 113 · prototype

```
UE_API void UIKRetargetCopyBasePoseController::SetCopyFromStart(const FName InBoneName) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68179)

Комментарий исходника

```
Set the name of the bone to use as the "Copy From Start" in the op
```

<a id="sym-69355"></a>

## UIKRetargetCopyBasePoseController::GetCopyFromStart

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/CopyBasePoseOp.h, строка 117 · prototype

```
UE_API FName UIKRetargetCopyBasePoseController::GetCopyFromStart() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68180)

Комментарий исходника

```
Get the name of the bone to use as the "Copy From Start" in the op
```

<a id="sym-69356"></a>

## UIKRetargetCopyBasePoseController::AddBoneToExclude

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/CopyBasePoseOp.h, строка 121 · prototype

```
UE_API void UIKRetargetCopyBasePoseController::AddBoneToExclude(const FName InBoneName) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68181)

Комментарий исходника

```
Add a bone to the "BonesToExclude" array
```

<a id="sym-69357"></a>

## UIKRetargetCopyBasePoseController::GetBonesToExclude

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/CopyBasePoseOp.h, строка 125 · prototype

```
UE_API TArray<FName> UIKRetargetCopyBasePoseController::GetBonesToExclude() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68182)

Комментарий исходника

```
Get an array of all the excluded bones.
```

<a id="sym-69358"></a>

## UIKRetargetCopyBasePoseController::ResetBonesToExclude

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/CopyBasePoseOp.h, строка 129 · prototype

```
UE_API void UIKRetargetCopyBasePoseController::ResetBonesToExclude() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68183)

Комментарий исходника

```
Reset the array of Bones to Exclude
```

<a id="sym-69359"></a>

## FIKRetargetCurveRemapOpSettings::GetControllerType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/CurveRemapOp.h, строка 52 · prototype

```
UE_API const UClass * FIKRetargetCurveRemapOpSettings::GetControllerType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68184)

<a id="sym-69360"></a>

## FIKRetargetCurveRemapOpSettings::CopySettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/CurveRemapOp.h, строка 54 · prototype

```
UE_API void FIKRetargetCurveRemapOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

[Разбор связанной реализации](symbols-0069.md#sym-68185)

<a id="sym-69361"></a>

## FIKRetargetCurveRemapOp::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/CurveRemapOp.h, строка 67 · function

```
bool FIKRetargetCurveRemapOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & Log)
```

AST · строки 67–76

```
74 Записывает в bIsInitialized значение true
75 Возвращает true
```

<a id="sym-69362"></a>

## FIKRetargetCurveRemapOp::Run

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/CurveRemapOp.h, строка 78 · function

```
void FIKRetargetCurveRemapOp::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

Границы Ctags · строки 78–82

```
82 Пустое тело функции.
```

<a id="sym-69363"></a>

## FIKRetargetCurveRemapOp::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/CurveRemapOp.h, строка 84 · function

```
FIKRetargetOpSettingsBase * FIKRetargetCurveRemapOp::GetSettings()
```

Применяет унарный оператор & к Settings и возвращает результат.

AST · строки 84–87

```
86 Возвращает &Settings
```

<a id="sym-69364"></a>

## FIKRetargetCurveRemapOp::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/CurveRemapOp.h, строка 89 · function

```
void FIKRetargetCurveRemapOp::SetSettings(const FIKRetargetOpSettingsBase * InSettings)
```

AST · строки 89–92

```
91 Записывает в Settings значение *reinterpret_cast<const FIKRetargetCurveRemapOpSettings*>(InSettings)
```

<a id="sym-69365"></a>

## FIKRetargetCurveRemapOp::GetSettingsType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/CurveRemapOp.h, строка 94 · function

```
const UScriptStruct * FIKRetargetCurveRemapOp::GetSettingsType() const
```

Возвращает результат FIKRetargetCurveRemapOpSettings::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает FIKRetargetCurveRemapOpSettings::StaticStruct()
```

<a id="sym-69366"></a>

## FIKRetargetCurveRemapOp::GetType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/CurveRemapOp.h, строка 99 · function

```
const UScriptStruct * FIKRetargetCurveRemapOp::GetType() const
```

Возвращает результат FIKRetargetCurveRemapOp::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает FIKRetargetCurveRemapOp::StaticStruct()
```

<a id="sym-69367"></a>

## FIKRetargetCurveRemapOp::CanHaveChildOps

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/CurveRemapOp.h, строка 104 · function

```
bool FIKRetargetCurveRemapOp::CanHaveChildOps() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 104–107

```
106 Возвращает true
```

<a id="sym-69368"></a>

## FIKRetargetCurveRemapOp::IsAbstract

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/CurveRemapOp.h, строка 109 · function

```
bool FIKRetargetCurveRemapOp::IsAbstract() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 109–109

```
109 Возвращает false
```

<a id="sym-69369"></a>

## FIKRetargetCurveRemapOp::IsSingleton

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/CurveRemapOp.h, строка 111 · function

```
bool FIKRetargetCurveRemapOp::IsSingleton() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 111–111

```
111 Возвращает true
```

<a id="sym-69370"></a>

## FIKRetargetCurveRemapOp::HasCurveProcessing

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/CurveRemapOp.h, строка 113 · function

```
bool FIKRetargetCurveRemapOp::HasCurveProcessing() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 113–116

```
115 Возвращает true
```

<a id="sym-69371"></a>

## FIKRetargetCurveRemapOp::ProcessAnimSequenceCurves

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/CurveRemapOp.h, строка 118 · prototype

```
void FIKRetargetCurveRemapOp::ProcessAnimSequenceCurves(FIKRetargetCurvesOpBase::FCurveData InCurveMetaData,FIKRetargetCurvesOpBase::FFrameValues InCurveFrameValues,FIKRetargetCurvesOpBase::FCurveData & OutCurveMetaData,FIKRetargetCurvesOpBase::FFrameValues & OutCurveFrameValues) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68189)

<a id="sym-69372"></a>

## FIKRetargetCurveRemapOp::AnimGraphPreUpdateMainThread

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/CurveRemapOp.h, строка 121 · prototype

```
UE_API void FIKRetargetCurveRemapOp::AnimGraphPreUpdateMainThread(USkeletalMeshComponent & SourceMeshComponent,USkeletalMeshComponent & TargetMeshComponent)
```

[Разбор связанной реализации](symbols-0069.md#sym-68186)

<a id="sym-69373"></a>

## FIKRetargetCurveRemapOp::AnimGraphEvaluateAnyThread

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/CurveRemapOp.h, строка 123 · prototype

```
UE_API void FIKRetargetCurveRemapOp::AnimGraphEvaluateAnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-0069.md#sym-68187)

<a id="sym-69374"></a>

## UIKRetargetCurveRemapController::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/CurveRemapOp.h, строка 139 · prototype

```
UE_API FIKRetargetCurveRemapOpSettings UIKRetargetCurveRemapController::GetSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68190)

Комментарий исходника

```
Get the current op settings as a struct.
@return FIKRetargetCurveRemapOpSettings struct with the current settings used by the op.
```

<a id="sym-69375"></a>

## UIKRetargetCurveRemapController::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/CurveRemapOp.h, строка 144 · prototype

```
UE_API void UIKRetargetCurveRemapController::SetSettings(FIKRetargetCurveRemapOpSettings InSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68191)

Комментарий исходника

```
Set the op settings. Input is a custom struct type for this op.
@param InSettings a FIKRetargetCurveRemapOpSettings struct containing all the settings to apply to this op
```

<a id="sym-69376"></a>

## UCurveRemapOp::ConvertToInstancedStruct

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/CurveRemapOp.h, строка 157 · function

```
void UCurveRemapOp::ConvertToInstancedStruct(FInstancedStruct & OutInstancedStruct)
```

AST · строки 157–164

```
159 Вызывает OutInstancedStruct.InitializeAs(FIKRetargetCurveRemapOp::StaticStruct())
160 Объявляет — FIKRetargetCurveRemapOp& NewOp = OutInstancedStruct.GetMutable<FIKRetargetCurveRemapOp>();
161 Вызывает NewOp.SetEnabled(bIsEnabled)
162 Записывает в NewOp.Settings.CurvesToRemap значение CurvesToRemap
163 Записывает в NewOp.Settings.bCopyAllSourceCurves значение bCopyAllSourceCurves
```

<a id="sym-69377"></a>

## FChainEncoderFK::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 18 · prototype

```
void FChainEncoderFK::Initialize(const FResolvedBoneChain * InBoneChain)
```

[Разбор связанной реализации](symbols-0069.md#sym-68193)

<a id="sym-69378"></a>

## FChainEncoderFK::EncodePose

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 20 · prototype

```
void FChainEncoderFK::EncodePose(const FRetargetSkeleton & SourceSkeleton,const TArray<int32> & SourceBoneIndices,const TArray<FTransform> & InSourceGlobalPose)
```

[Разбор связанной реализации](symbols-0069.md#sym-68194)

<a id="sym-69379"></a>

## FChainEncoderFK::TransformCurrentChainTransforms

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 25 · prototype

```
void FChainEncoderFK::TransformCurrentChainTransforms(const FTransform & NewParentTransform)
```

[Разбор связанной реализации](symbols-0069.md#sym-68195)

<a id="sym-69380"></a>

## FChainDecoderCachedData::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 39 · prototype

```
void FChainDecoderCachedData::Initialize(const FResolvedBoneChain * InSourceBoneChain,const FResolvedBoneChain * InTargetBoneChain,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton)
```

[Разбор связанной реализации](symbols-0069.md#sym-68196)

<a id="sym-69381"></a>

## FChainDecoderFK::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 48 · prototype

```
void FChainDecoderFK::Initialize(const FResolvedBoneChain * InSourceBoneChain,const FResolvedBoneChain * InTargetBoneChain,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton)
```

[Разбор связанной реализации](symbols-0069.md#sym-68197)

<a id="sym-69382"></a>

## FChainDecoderFK::InitializeIntermediateParentIndices

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 54 · prototype

```
void FChainDecoderFK::InitializeIntermediateParentIndices(const int32 InRetargetRootBoneIndex,const int32 InChainRootBoneIndex,const FTargetSkeleton & InTargetSkeleton)
```

[Разбор связанной реализации](symbols-0069.md#sym-68198)

<a id="sym-69383"></a>

## FChainDecoderFK::UpdateIntermediateLocalTransforms

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 59 · prototype

```
void FChainDecoderFK::UpdateIntermediateLocalTransforms(const FTargetSkeleton & TargetSkeleton,const TArray<FTransform> & InOutGlobalPose)
```

[Разбор связанной реализации](symbols-0069.md#sym-68209)

<a id="sym-69384"></a>

## FChainDecoderFK::DecodePose

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 63 · prototype

```
void FChainDecoderFK::DecodePose(const FIKRetargetPelvisMotionOp * PelvisMotionOp,const FRetargetFKChainSettings & Settings,const TArray<int32> & TargetBoneIndices,FChainEncoderFK & SourceChain,const TArray<FTransform> & InSourceGlobalPose,const FRetargetSkeleton & SourceSkeleton,const FTargetSkeleton & TargetSkeleton,TArray<FTransform> & InOutGlobalPose)
```

[Разбор связанной реализации](symbols-0069.md#sym-68199)

<a id="sym-69385"></a>

## FChainDecoderFK::RetargetRotation

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 75 · prototype

```
FQuat FChainDecoderFK::RetargetRotation(const int32 InChainIndex,const FRetargetFKChainSettings & Settings,const TArray<int32> & TargetBoneIndices,const FTargetSkeleton & TargetSkeleton,const TArray<FTransform> & InOutGlobalPose,FChainEncoderFK & SourceChain,FTransform & OutSourceCurrentTransform,FTransform & OutSourceInitialTransform) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68200)

<a id="sym-69386"></a>

## FChainDecoderFK::RetargetPosition

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 85 · prototype

```
FVector FChainDecoderFK::RetargetPosition(const int32 InChainIndex,const FQuat & NewRotation,const FIKRetargetPelvisMotionOp * PelvisMotionOp,const FRetargetFKChainSettings & Settings,const TArray<int32> & TargetBoneIndices,FChainEncoderFK & SourceChain,const TArray<FTransform> & InSourceGlobalPose,const FRetargetSkeleton & SourceSkeleton,const FTargetSkeleton & TargetSkeleton,TArray<FTransform> & InOutGlobalPose,const FTransform & InCurrentSourceGlobal)
```

[Разбор связанной реализации](symbols-0069.md#sym-68201)

<a id="sym-69387"></a>

## FChainDecoderFK::RetargetScale

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 98 · prototype

```
FVector FChainDecoderFK::RetargetScale(const int32 InChainIndex,const FTransform & OutSourceCurrentTransform,const FTransform & OutSourceInitialTransform) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68202)

<a id="sym-69388"></a>

## FChainDecoderFK::MatchChain

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 103 · prototype

```
void FChainDecoderFK::MatchChain(const bool bScaleSourceChain,const FChainEncoderFK & SourceChain,const TArray<int32> & TargetBoneIndices,const FVector & TargetChainOrigin,TArray<FTransform> & InOutGlobalPose)
```

[Разбор связанной реализации](symbols-0069.md#sym-68203)

<a id="sym-69389"></a>

## FChainDecoderFK::BlendByAlpha

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 110 · prototype

```
void FChainDecoderFK::BlendByAlpha(const FRetargetFKChainSettings & Settings,const TArray<int32> & TargetBoneIndices,const FTargetSkeleton & TargetSkeleton,TArray<FTransform> & InOutGlobalPose)
```

[Разбор связанной реализации](symbols-0069.md#sym-68204)

<a id="sym-69390"></a>

## FChainDecoderFK::GetPointOnSplineFromIndexAndAlpha

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 116 · prototype

```
FVector FChainDecoderFK::GetPointOnSplineFromIndexAndAlpha(const TArray<FVector> & InSplinePoints,const int32 InPointIndex,const double InSegmentAlpha)
```

[Разбор связанной реализации](symbols-0069.md#sym-68205)

<a id="sym-69391"></a>

## FChainDecoderFK::GetPointOnSplineDistanceFromPoint

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 118 · prototype

```
void FChainDecoderFK::GetPointOnSplineDistanceFromPoint(const TArray<FVector> & InSplinePoints,const int32 InOriginPointIndex,const double InOriginPointAlpha,const double InTargetDistanceFromOrigin,int32 & OutPointIndex,double & OutPointAlpha)
```

[Разбор связанной реализации](symbols-0069.md#sym-68206)

<a id="sym-69392"></a>

## FChainDecoderFK::UpdateIntermediateParents

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 126 · prototype

```
void FChainDecoderFK::UpdateIntermediateParents(const FTargetSkeleton & TargetSkeleton,TArray<FTransform> & InOutGlobalPose)
```

[Разбор связанной реализации](symbols-0069.md#sym-68208)

<a id="sym-69393"></a>

## FChainPairFK::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 138 · prototype

```
bool FChainPairFK::Initialize(const FResolvedBoneChain & InSourceBoneChain,const FResolvedBoneChain & InTargetBoneChain,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FRetargetFKChainSettings & InSettings,const FIKRigLogger & InLog)
```

[Разбор связанной реализации](symbols-0069.md#sym-68210)

<a id="sym-69394"></a>

## FRetargetFKChainSettings::FRetargetFKChainSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 181 · prototype

```
FRetargetFKChainSettings::FRetargetFKChainSettings()
```

Явное объявление · строки 181–181

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-69395"></a>

## FRetargetFKChainSettings::FRetargetFKChainSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 182 · function

```
FRetargetFKChainSettings::FRetargetFKChainSettings(const FName InTargetChainName)
```

AST · строки 182–182

```
182 Инициализирует — : TargetChainName(InTargetChainName)
182 Пустое тело функции.
```

<a id="sym-69396"></a>

## FRetargetFKChainSettings::operator ==

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 227 · prototype

```
bool FRetargetFKChainSettings::operator ==(const FRetargetFKChainSettings & Other) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68211)

<a id="sym-69397"></a>

## FRetargetFKChainSettings::GetName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 228 · function

```
FName FRetargetFKChainSettings::GetName() const
```

AST · строки 228–228

```
228 Возвращает TargetChainName
```

<a id="sym-69398"></a>

## FRetargetFKChainSettings::SetName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 229 · function

```
void FRetargetFKChainSettings::SetName(const FName InName)
```

Выполняет присваивание TargetChainName из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 229–229

```
229 Записывает в TargetChainName значение InName
```

<a id="sym-69399"></a>

## FIKRetargetFKChainsOpSettings::GetControllerType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 266 · prototype

```
const UClass * FIKRetargetFKChainsOpSettings::GetControllerType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68212)

<a id="sym-69400"></a>

## FIKRetargetFKChainsOpSettings::CopySettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 268 · prototype

```
void FIKRetargetFKChainsOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

[Разбор связанной реализации](symbols-0069.md#sym-68213)

<a id="sym-69401"></a>

## FIKRetargetFKChainsOp::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 288 · prototype

```
bool FIKRetargetFKChainsOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & InLog)
```

[Разбор связанной реализации](symbols-0069.md#sym-68214)

<a id="sym-69402"></a>

## FIKRetargetFKChainsOp::Run

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 295 · prototype

```
void FIKRetargetFKChainsOp::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

[Разбор связанной реализации](symbols-0069.md#sym-68217)

<a id="sym-69403"></a>

## FIKRetargetFKChainsOp::PostInitialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 301 · prototype

```
void FIKRetargetFKChainsOp::PostInitialize(const FIKRetargetProcessor & Processor,const FRetargetSkeleton & SourceSkeleton,const FTargetSkeleton & TargetSkeleton,FIKRigLogger & Log)
```

[Разбор связанной реализации](symbols-0069.md#sym-68218)

<a id="sym-69404"></a>

## FIKRetargetFKChainsOp::OnAddedToStack

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 306 · prototype

```
void FIKRetargetFKChainsOp::OnAddedToStack(const UIKRetargeter * InRetargetAsset,const FIKRetargetOpBase * InParentOp)
```

[Разбор связанной реализации](symbols-0069.md#sym-68219)

<a id="sym-69405"></a>

## FIKRetargetFKChainsOp::OnAssignIKRig

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 308 · prototype

```
void FIKRetargetFKChainsOp::OnAssignIKRig(const ERetargetSourceOrTarget SourceOrTarget,const UIKRigDefinition * InIKRig,const FIKRetargetOpBase * InParentOp)
```

[Разбор связанной реализации](symbols-0069.md#sym-68220)

<a id="sym-69406"></a>

## FIKRetargetFKChainsOp::CollectRetargetedBones

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 310 · prototype

```
void FIKRetargetFKChainsOp::CollectRetargetedBones(TSet<int32> & OutRetargetedBones) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68221)

<a id="sym-69407"></a>

## FIKRetargetFKChainsOp::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 312 · prototype

```
FIKRetargetOpSettingsBase * FIKRetargetFKChainsOp::GetSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68226)

<a id="sym-69408"></a>

## FIKRetargetFKChainsOp::GetSettingsType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 314 · prototype

```
const UScriptStruct * FIKRetargetFKChainsOp::GetSettingsType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68227)

<a id="sym-69409"></a>

## FIKRetargetFKChainsOp::GetType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 316 · prototype

```
const UScriptStruct * FIKRetargetFKChainsOp::GetType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68228)

<a id="sym-69410"></a>

## FIKRetargetFKChainsOp::GetCustomTargetIKRig

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 318 · prototype

```
const UIKRigDefinition * FIKRetargetFKChainsOp::GetCustomTargetIKRig() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68222)

<a id="sym-69411"></a>

## FIKRetargetFKChainsOp::GetChainMapping

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 320 · prototype

```
FRetargetChainMapping * FIKRetargetFKChainsOp::GetChainMapping()
```

[Разбор связанной реализации](symbols-0069.md#sym-68223)

<a id="sym-69412"></a>

## FIKRetargetFKChainsOp::OnTargetChainRenamed

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 322 · prototype

```
void FIKRetargetFKChainsOp::OnTargetChainRenamed(const FName InOldChainName,const FName InNewChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68224)

<a id="sym-69413"></a>

## FIKRetargetFKChainsOp::OnReinitPropertyEdited

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 324 · prototype

```
void FIKRetargetFKChainsOp::OnReinitPropertyEdited(const FPropertyChangedEvent * InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0069.md#sym-68225)

<a id="sym-69414"></a>

## FIKRetargetFKChainsOp::PostLoad

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 326 · prototype

```
void FIKRetargetFKChainsOp::PostLoad(const FIKRigObjectVersion::Type InVersion)
```

[Разбор связанной реализации](symbols-0069.md#sym-68229)

<a id="sym-69415"></a>

## FIKRetargetFKChainsOp::DebugDraw

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 334 · prototype

```
void FIKRetargetFKChainsOp::DebugDraw(FPrimitiveDrawInterface * InPDI,const FTransform & InSourceTransform,const FTransform & InComponentTransform,const double InComponentScale,const FIKRetargetDebugDrawState & InEditorState) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68230)

<a id="sym-69416"></a>

## FIKRetargetFKChainsOp::HasDebugDrawing

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 341 · function

```
bool FIKRetargetFKChainsOp::HasDebugDrawing()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 341–341

```
341 Возвращает true
```

<a id="sym-69417"></a>

## FIKRetargetFKChainsOp::SaveDebugData

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 343 · prototype

```
void FIKRetargetFKChainsOp::SaveDebugData(const TArray<FTransform> & OutTargetGlobalPose)
```

[Разбор связанной реализации](symbols-0069.md#sym-68231)

<a id="sym-69418"></a>

## FIKRetargetFKChainsOp::ResetChainSettingsToDefault

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 347 · prototype

```
void FIKRetargetFKChainsOp::ResetChainSettingsToDefault(const FName & InChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68232)

<a id="sym-69419"></a>

## FIKRetargetFKChainsOp::AreChainSettingsAtDefault

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 348 · prototype

```
bool FIKRetargetFKChainsOp::AreChainSettingsAtDefault(const FName & InChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68233)

<a id="sym-69420"></a>

## FIKRetargetFKChainsOp::GetChainSettingsMemory

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 349 · prototype

```
uint8 * FIKRetargetFKChainsOp::GetChainSettingsMemory(const FName InChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68234)

<a id="sym-69421"></a>

## FIKRetargetFKChainsOp::ApplyIKRigs

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 354 · prototype

```
void FIKRetargetFKChainsOp::ApplyIKRigs(const UIKRigDefinition * InSourceIKRig,const UIKRigDefinition * InTargetIKRig)
```

[Разбор связанной реализации](symbols-0069.md#sym-68235)

<a id="sym-69422"></a>

## UIKRetargetFKChainsController::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 378 · prototype

```
FIKRetargetFKChainsOpSettings UIKRetargetFKChainsController::GetSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68237)

Комментарий исходника

```
Get the current op settings as a struct.
@return FIKRetargetFKChainsOpSettings struct with the current settings used by the op.
```

<a id="sym-69423"></a>

## UIKRetargetFKChainsController::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 383 · prototype

```
void UIKRetargetFKChainsController::SetSettings(FIKRetargetFKChainsOpSettings InSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68238)

Комментарий исходника

```
Set the op settings. Input is a custom struct type for this op.
@param InSettings a FIKRetargetFKChainsOpSettings struct containing all the settings to apply to this op
```

<a id="sym-69424"></a>

## HIKRetargetEditorChainProxy::DECLARE_HIT_PROXY

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 390 · prototype

```
HIKRetargetEditorChainProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-69425"></a>

## HIKRetargetEditorChainProxy::HIKRetargetEditorChainProxy

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 394 · function

```
HIKRetargetEditorChainProxy::HIKRetargetEditorChainProxy(const FName & InTargetChainName)
```

AST · строки 394–396

```
395 Инициализирует — : HHitProxy(HPP_World) , TargetChainName(InTargetChainName)
396 Пустое тело функции.
```

<a id="sym-69426"></a>

## HIKRetargetEditorChainProxy::GetMouseCursor

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 398 · function

```
EMouseCursor::Type HIKRetargetEditorChainProxy::GetMouseCursor()
```

AST · строки 398–401

```
400 Возвращает EMouseCursor::Crosshairs
```

<a id="sym-69427"></a>

## HIKRetargetEditorChainProxy::AlwaysAllowsTranslucentPrimitives

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FKChainsOp.h, строка 403 · function

```
bool HIKRetargetEditorChainProxy::AlwaysAllowsTranslucentPrimitives() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 403–406

```
405 Возвращает true
```

<a id="sym-69428"></a>

## FIKRetargetFilterBoneOpSettings::GetControllerType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FilterBoneOp.h, строка 52 · prototype

```
UE_API const UClass * FIKRetargetFilterBoneOpSettings::GetControllerType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68239)

<a id="sym-69429"></a>

## FIKRetargetFilterBoneOpSettings::CopySettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FilterBoneOp.h, строка 54 · prototype

```
UE_API void FIKRetargetFilterBoneOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

[Разбор связанной реализации](symbols-0069.md#sym-68240)

<a id="sym-69430"></a>

## FIKRetargetFilterBoneOp::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FilterBoneOp.h, строка 62 · prototype

```
UE_API bool FIKRetargetFilterBoneOp::Initialize(const FIKRetargetProcessor & Processor,const FRetargetSkeleton & SourceSkeleton,const FTargetSkeleton & TargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & Log)
```

[Разбор связанной реализации](symbols-0069.md#sym-68241)

<a id="sym-69431"></a>

## FIKRetargetFilterBoneOp::Run

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FilterBoneOp.h, строка 69 · prototype

```
UE_API void FIKRetargetFilterBoneOp::Run(FIKRetargetProcessor & Processor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

[Разбор связанной реализации](symbols-0069.md#sym-68242)

<a id="sym-69432"></a>

## FIKRetargetFilterBoneOp::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FilterBoneOp.h, строка 75 · prototype

```
UE_API FIKRetargetOpSettingsBase * FIKRetargetFilterBoneOp::GetSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68247)

<a id="sym-69433"></a>

## FIKRetargetFilterBoneOp::GetSettingsType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FilterBoneOp.h, строка 77 · prototype

```
UE_API const UScriptStruct * FIKRetargetFilterBoneOp::GetSettingsType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68243)

<a id="sym-69434"></a>

## FIKRetargetFilterBoneOp::GetType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FilterBoneOp.h, строка 79 · prototype

```
UE_API const UScriptStruct * FIKRetargetFilterBoneOp::GetType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68244)

<a id="sym-69435"></a>

## FIKRetargetFilterBoneOp::OnPlaybackReset

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FilterBoneOp.h, строка 81 · prototype

```
UE_API void FIKRetargetFilterBoneOp::OnPlaybackReset()
```

[Разбор связанной реализации](symbols-0069.md#sym-68245)

<a id="sym-69436"></a>

## FIKRetargetFilterBoneOp::ResetFilters

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FilterBoneOp.h, строка 87 · prototype

```
void FIKRetargetFilterBoneOp::ResetFilters(TArray<FTransform> & OutTargetGlobalPose)
```

[Разбор связанной реализации](symbols-0069.md#sym-68246)

<a id="sym-69437"></a>

## UIKRetargetFilterBoneController::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FilterBoneOp.h, строка 102 · prototype

```
UE_API FIKRetargetFilterBoneOpSettings UIKRetargetFilterBoneController::GetSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68248)

Комментарий исходника

```
Get the current op settings as a struct.
@return FIKRetargetPinBoneOpSettings struct with the current settings used by the op.
```

<a id="sym-69438"></a>

## UIKRetargetFilterBoneController::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FilterBoneOp.h, строка 107 · prototype

```
UE_API void UIKRetargetFilterBoneController::SetSettings(FIKRetargetFilterBoneOpSettings InSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68249)

Комментарий исходника

```
Set the op settings. Input is a custom struct type for this op.
@param InSettings a FIKRetargetPinBoneOpSettings struct containing all the settings to apply to this op
```

<a id="sym-69439"></a>

## UIKRetargetFilterBoneController::ClearBonesToFilter

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FilterBoneOp.h, строка 111 · prototype

```
UE_API void UIKRetargetFilterBoneController::ClearBonesToFilter()
```

[Разбор связанной реализации](symbols-0069.md#sym-68250)

Комментарий исходника

```
Clear all the bones
```

<a id="sym-69440"></a>

## UIKRetargetFilterBoneController::AddBoneToFilter

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FilterBoneOp.h, строка 115 · prototype

```
UE_API void UIKRetargetFilterBoneController::AddBoneToFilter(const FName InTargetBone)
```

[Разбор связанной реализации](symbols-0069.md#sym-68251)

Комментарий исходника

```
Add a target bone to filter.
```

<a id="sym-69441"></a>

## UIKRetargetFilterBoneController::GetAllBonesToFilter

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FilterBoneOp.h, строка 120 · prototype

```
UE_API TArray<FName> UIKRetargetFilterBoneController::GetAllBonesToFilter()
```

[Разбор связанной реализации](symbols-0069.md#sym-68252)

Комментарий исходника

```
Get all the bones currently stored in the op.
@return an array of target bone names
```

<a id="sym-69442"></a>

## FFloorConstraintChainSettings::FFloorConstraintChainSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FloorConstraintOp.h, строка 103 · prototype

```
FFloorConstraintChainSettings::FFloorConstraintChainSettings()
```

Явное объявление · строки 103–103

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-69443"></a>

## FFloorConstraintChainSettings::FFloorConstraintChainSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FloorConstraintOp.h, строка 104 · function

```
FFloorConstraintChainSettings::FFloorConstraintChainSettings(const FName InTargetChainName)
```

AST · строки 104–104

```
104 Инициализирует — : TargetChainName(InTargetChainName)
104 Пустое тело функции.
```

<a id="sym-69444"></a>

## FFloorConstraintChainSettings::operator ==

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FloorConstraintOp.h, строка 144 · prototype

```
UE_API bool FFloorConstraintChainSettings::operator ==(const FFloorConstraintChainSettings & Other) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68253)

<a id="sym-69445"></a>

## FFloorConstraintChainSettings::GetName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FloorConstraintOp.h, строка 146 · function

```
FName FFloorConstraintChainSettings::GetName() const
```

AST · строки 146–146

```
146 Возвращает TargetChainName
```

<a id="sym-69446"></a>

## FFloorConstraintChainSettings::SetName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FloorConstraintOp.h, строка 147 · function

```
void FFloorConstraintChainSettings::SetName(const FName InName)
```

Выполняет присваивание TargetChainName из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 147–147

```
147 Записывает в TargetChainName значение InName
```

<a id="sym-69447"></a>

## FIKRetargetFloorConstraintOpSettings::GetControllerType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FloorConstraintOp.h, строка 174 · prototype

```
UE_API const UClass * FIKRetargetFloorConstraintOpSettings::GetControllerType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68254)

<a id="sym-69448"></a>

## FIKRetargetFloorConstraintOpSettings::CopySettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FloorConstraintOp.h, строка 176 · prototype

```
UE_API void FIKRetargetFloorConstraintOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

[Разбор связанной реализации](symbols-0069.md#sym-68255)

<a id="sym-69449"></a>

## FIKRetargetFloorConstraintOpSettings::AssignSkeletonAssets

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FloorConstraintOp.h, строка 179 · prototype

```
UE_API void FIKRetargetFloorConstraintOpSettings::AssignSkeletonAssets(const USkeleton * InSourceSkeleton,const USkeleton * InTargetSkeleton)
```

[Разбор связанной реализации](symbols-0069.md#sym-68256)

<a id="sym-69450"></a>

## FToeConstraint::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FloorConstraintOp.h, строка 202 · prototype

```
void FToeConstraint::Initialize(const FTargetSkeleton & InTargetSkeleton,const FFloorConstraintToesDefinition & InAllToeSettings,const FFloorConstraintToeDefinition & InToeSettings,const int32 InAnkleBoneIndex,FIKRigLogger & InLog)
```

[Разбор связанной реализации](symbols-0069.md#sym-68260)

<a id="sym-69451"></a>

## FToeConstraint::RunAfterParent

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FloorConstraintOp.h, строка 209 · prototype

```
void FToeConstraint::RunAfterParent(const FTargetSkeleton & InTargetSkeleton,TArray<FTransform> & OutGlobalPose,const FFloorConstraintChainSettings * InChainSettings,FIKRetargetFloorConstraintOpSettings & InOpSettings,const double InDeltaTime)
```

[Разбор связанной реализации](symbols-0069.md#sym-68261)

<a id="sym-69452"></a>

## FToeConstraint::UpdateFramePoints

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FloorConstraintOp.h, строка 216 · prototype

```
void FToeConstraint::UpdateFramePoints(const TArray<FTransform> & InGlobalPose,const FIKRigGoal * InGoal,bool bUpdateLocalOffset)
```

[Разбор связанной реализации](symbols-0069.md#sym-68262)

<a id="sym-69453"></a>

## FToeConstraint::CalcToeCorrectionAngle

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FloorConstraintOp.h, строка 221 · prototype

```
double FToeConstraint::CalcToeCorrectionAngle()
```

[Разбор связанной реализации](symbols-0069.md#sym-68263)

<a id="sym-69454"></a>

## FFootConstraint::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FloorConstraintOp.h, строка 242 · prototype

```
void FFootConstraint::Initialize(const FTargetSkeleton & InTargetSkeleton,const FFloorConstraintFootDefinition & InFootSettings,const int32 InAnkleBoneIndex,FIKRigLogger & InLog)
```

[Разбор связанной реализации](symbols-0069.md#sym-68257)

<a id="sym-69455"></a>

## FFootConstraint::Run

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FloorConstraintOp.h, строка 248 · prototype

```
void FFootConstraint::Run(FIKRigGoal & InOutGoal,const TArray<FTransform> & OutTargetGlobalPose,const FFloorConstraintChainSettings & InChainSettings,const FIKRetargetFloorConstraintOpSettings & InOpSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68264)

<a id="sym-69456"></a>

## FFootConstraint::UpdateBasePoints

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FloorConstraintOp.h, строка 254 · prototype

```
void FFootConstraint::UpdateBasePoints(const TArray<FTransform> & InGlobalPose,const FIKRigGoal * InGoal)
```

[Разбор связанной реализации](symbols-0069.md#sym-68258)

<a id="sym-69457"></a>

## FFootConstraint::GetIndexOfLowestPoint

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FloorConstraintOp.h, строка 256 · prototype

```
int32 FFootConstraint::GetIndexOfLowestPoint()
```

[Разбор связанной реализации](symbols-0069.md#sym-68259)

<a id="sym-69458"></a>

## FFloorConstraint::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FloorConstraintOp.h, строка 270 · prototype

```
void FFloorConstraint::Initialize(const FResolvedBoneChain & InSourceBoneChain,const FResolvedBoneChain & InTargetBoneChain,const FFloorConstraintChainSettings & InSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68265)

<a id="sym-69459"></a>

## FFloorConstraint::Run

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FloorConstraintOp.h, строка 275 · prototype

```
void FFloorConstraint::Run(const FTargetSkeleton & InTargetSkeleton,FIKRigGoalContainer & InGoalContainer,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose,const FIKRetargetFloorConstraintOpSettings & InOpSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68266)

<a id="sym-69460"></a>

## FIKRetargetFloorConstraintOp::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FloorConstraintOp.h, строка 288 · prototype

```
UE_API bool FIKRetargetFloorConstraintOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & InLog)
```

[Разбор связанной реализации](symbols-0069.md#sym-68267)

<a id="sym-69461"></a>

## FIKRetargetFloorConstraintOp::Run

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FloorConstraintOp.h, строка 295 · prototype

```
UE_API void FIKRetargetFloorConstraintOp::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

[Разбор связанной реализации](symbols-0069.md#sym-68268)

<a id="sym-69462"></a>

## FIKRetargetFloorConstraintOp::RunAfterParent

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FloorConstraintOp.h, строка 301 · prototype

```
UE_API void FIKRetargetFloorConstraintOp::RunAfterParent(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

[Разбор связанной реализации](symbols-0069.md#sym-68269)

<a id="sym-69463"></a>

## FIKRetargetFloorConstraintOp::OnAddedToStack

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FloorConstraintOp.h, строка 307 · prototype

```
UE_API void FIKRetargetFloorConstraintOp::OnAddedToStack(const UIKRetargeter * InRetargetAsset,const FIKRetargetOpBase * InParentOp)
```

[Разбор связанной реализации](symbols-0069.md#sym-68270)

<a id="sym-69464"></a>

## FIKRetargetFloorConstraintOp::OnAssignIKRig

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FloorConstraintOp.h, строка 309 · prototype

```
UE_API void FIKRetargetFloorConstraintOp::OnAssignIKRig(const ERetargetSourceOrTarget SourceOrTarget,const UIKRigDefinition * InIKRig,const FIKRetargetOpBase * InParentOp)
```

[Разбор связанной реализации](symbols-0069.md#sym-68271)

<a id="sym-69465"></a>

## FIKRetargetFloorConstraintOp::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FloorConstraintOp.h, строка 311 · prototype

```
UE_API FIKRetargetOpSettingsBase * FIKRetargetFloorConstraintOp::GetSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68272)

<a id="sym-69466"></a>

## FIKRetargetFloorConstraintOp::GetSettingsType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FloorConstraintOp.h, строка 313 · prototype

```
UE_API const UScriptStruct * FIKRetargetFloorConstraintOp::GetSettingsType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68273)

<a id="sym-69467"></a>

## FIKRetargetFloorConstraintOp::GetType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FloorConstraintOp.h, строка 315 · prototype

```
UE_API const UScriptStruct * FIKRetargetFloorConstraintOp::GetType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68274)

<a id="sym-69468"></a>

## FIKRetargetFloorConstraintOp::GetParentOpType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FloorConstraintOp.h, строка 317 · prototype

```
UE_API const UScriptStruct * FIKRetargetFloorConstraintOp::GetParentOpType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68275)

<a id="sym-69469"></a>

## FIKRetargetFloorConstraintOp::OnTargetChainRenamed

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FloorConstraintOp.h, строка 319 · prototype

```
UE_API void FIKRetargetFloorConstraintOp::OnTargetChainRenamed(const FName InOldChainName,const FName InNewChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68276)

<a id="sym-69470"></a>

## FIKRetargetFloorConstraintOp::OnParentReinitPropertyEdited

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FloorConstraintOp.h, строка 321 · prototype

```
UE_API void FIKRetargetFloorConstraintOp::OnParentReinitPropertyEdited(const FIKRetargetOpBase & InParentOp,const FPropertyChangedEvent * InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0069.md#sym-68277)

<a id="sym-69471"></a>

## FIKRetargetFloorConstraintOp::ResetChainSettingsToDefault

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FloorConstraintOp.h, строка 327 · prototype

```
UE_API void FIKRetargetFloorConstraintOp::ResetChainSettingsToDefault(const FName & InChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68278)

<a id="sym-69472"></a>

## FIKRetargetFloorConstraintOp::AreChainSettingsAtDefault

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FloorConstraintOp.h, строка 328 · prototype

```
UE_API bool FIKRetargetFloorConstraintOp::AreChainSettingsAtDefault(const FName & InChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68279)

<a id="sym-69473"></a>

## FIKRetargetFloorConstraintOp::GetChainSettingsMemory

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FloorConstraintOp.h, строка 329 · prototype

```
UE_API uint8 * FIKRetargetFloorConstraintOp::GetChainSettingsMemory(const FName InChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68280)

<a id="sym-69474"></a>

## FIKRetargetFloorConstraintOp::DebugDraw

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FloorConstraintOp.h, строка 331 · prototype

```
void FIKRetargetFloorConstraintOp::DebugDraw(FPrimitiveDrawInterface * InPDI,const FTransform & InSourceTransform,const FTransform & InTargetTransform,const double InComponentScale,const FIKRetargetDebugDrawState & InEditorState) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68281)

<a id="sym-69475"></a>

## FIKRetargetFloorConstraintOp::HasDebugDrawing

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FloorConstraintOp.h, строка 337 · function

```
bool FIKRetargetFloorConstraintOp::HasDebugDrawing()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 337–337

```
337 Возвращает true
```

<a id="sym-69476"></a>

## UIKRetargetFloorConstraintController::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FloorConstraintOp.h, строка 355 · prototype

```
UE_API FIKRetargetFloorConstraintOpSettings UIKRetargetFloorConstraintController::GetSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68283)

Комментарий исходника

```
Get the current op settings as a struct.
@return FIKRetargetFloorConstraintOpSettings struct with the current settings used by the op.
```

<a id="sym-69477"></a>

## UIKRetargetFloorConstraintController::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/FloorConstraintOp.h, строка 360 · prototype

```
UE_API void UIKRetargetFloorConstraintController::SetSettings(FIKRetargetFloorConstraintOpSettings InSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68284)

Комментарий исходника

```
Set the op settings. Input is a custom struct type for this op.
@param InSettings a FIKRetargetFloorConstraintOpSettings struct containing all the settings to apply to this op
```

<a id="sym-69478"></a>

## FIKChainRetargeter::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/IKChainsOp.h, строка 21 · prototype

```
bool FIKChainRetargeter::Initialize(const FResolvedBoneChain & InSourceBoneChain,const FResolvedBoneChain & InTargetBoneChain,const FRetargetIKChainSettings & InSettings,FIKRigLogger & InLog)
```

[Разбор связанной реализации](symbols-0069.md#sym-68285)

<a id="sym-69479"></a>

## FIKChainRetargeter::GenerateGoalTransform

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/IKChainsOp.h, строка 27 · prototype

```
const FTransform & FIKChainRetargeter::GenerateGoalTransform(const FIKRetargetPelvisMotionOp * InPelvisMotionOp,const TArray<FTransform> & InSourceGlobalPose,const TArray<FTransform> & InTargetGlobalPose,const FRetargetSkeleton & InSourceSkeleton,const FRetargetSkeleton & InTargetSkeleton)
```

[Разбор связанной реализации](symbols-0069.md#sym-68286)

<a id="sym-69480"></a>

## FIKChainRetargeter::GetSourceChain

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/IKChainsOp.h, строка 34 · function

```
const FResolvedBoneChain & FIKChainRetargeter::GetSourceChain() const
```

Границы Ctags · строки 34–34

```
34 Возвращает *SourceBoneChain
```

<a id="sym-69481"></a>

## FIKChainRetargeter::GetTargetChain

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/IKChainsOp.h, строка 36 · function

```
const FResolvedBoneChain & FIKChainRetargeter::GetTargetChain() const
```

Границы Ctags · строки 36–36

```
36 Возвращает *TargetBoneChain
```

<a id="sym-69482"></a>

## FIKChainRetargeter::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/IKChainsOp.h, строка 38 · function

```
const FRetargetIKChainSettings * FIKChainRetargeter::GetSettings() const
```

AST · строки 38–38

```
38 Возвращает Settings
```

<a id="sym-69483"></a>

## FIKChainRetargeter::GetGoalTransform

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/IKChainsOp.h, строка 40 · function

```
const FTransform & FIKChainRetargeter::GetGoalTransform() const
```

Границы Ctags · строки 40–40

```
40 Возвращает GoalOutput
```

<a id="sym-69484"></a>

## FIKChainRetargeter::CalculateGoalRotation

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/IKChainsOp.h, строка 44 · prototype

```
FQuat FIKChainRetargeter::CalculateGoalRotation(const TArray<FTransform> & InSourceGlobalPose) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68287)

<a id="sym-69485"></a>

## FIKChainRetargeter::CalculateGoalPosition

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/IKChainsOp.h, строка 46 · prototype

```
FVector FIKChainRetargeter::CalculateGoalPosition(const FIKRetargetPelvisMotionOp * InPelvisMotionOp,const TArray<FTransform> & InSourceGlobalPose,const TArray<FTransform> & InTargetGlobalPose,const FRetargetSkeleton & InSourceSkeleton,const FRetargetSkeleton & InTargetSkeleton) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68288)

<a id="sym-69486"></a>

## FRetargetIKChainSettings::FRetargetIKChainSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/IKChainsOp.h, строка 69 · prototype

```
FRetargetIKChainSettings::FRetargetIKChainSettings()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-69487"></a>

## FRetargetIKChainSettings::FRetargetIKChainSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/IKChainsOp.h, строка 70 · function

```
FRetargetIKChainSettings::FRetargetIKChainSettings(const FName InTargetChainName)
```

AST · строки 70–70

```
70 Инициализирует — : TargetChainName(InTargetChainName)
70 Пустое тело функции.
```

<a id="sym-69488"></a>

## FRetargetIKChainSettings::operator ==

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/IKChainsOp.h, строка 136 · prototype

```
UE_API bool FRetargetIKChainSettings::operator ==(const FRetargetIKChainSettings & Other) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68289)

<a id="sym-69489"></a>

## FRetargetIKChainSettings::GetName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/IKChainsOp.h, строка 137 · function

```
FName FRetargetIKChainSettings::GetName() const
```

AST · строки 137–137

```
137 Возвращает TargetChainName
```

<a id="sym-69490"></a>

## FRetargetIKChainSettings::SetName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/IKChainsOp.h, строка 138 · function

```
void FRetargetIKChainSettings::SetName(const FName InName)
```

Выполняет присваивание TargetChainName из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 138–138

```
138 Записывает в TargetChainName значение InName
```

<a id="sym-69491"></a>

## FRetargetIKChainSettings::Serialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/IKChainsOp.h, строка 141 · prototype

```
bool FRetargetIKChainSettings::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0069.md#sym-68290)

Комментарий исходника

```
Custom serialization to handle loading old assets
```

<a id="sym-69492"></a>

## FIKRetargetIKChainsOpSettings::GetControllerType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/IKChainsOp.h, строка 174 · prototype

```
UE_API const UClass * FIKRetargetIKChainsOpSettings::GetControllerType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68291)

<a id="sym-69493"></a>

## FIKRetargetIKChainsOpSettings::CopySettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/IKChainsOp.h, строка 176 · prototype

```
UE_API void FIKRetargetIKChainsOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

[Разбор связанной реализации](symbols-0069.md#sym-68292)

<a id="sym-69494"></a>

## FIKRetargetIKChainsOpSettings::PostLoad

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/IKChainsOp.h, строка 178 · prototype

```
void FIKRetargetIKChainsOpSettings::PostLoad(const FIKRigObjectVersion::Type InVersion)
```

[Разбор связанной реализации](symbols-0069.md#sym-68293)

<a id="sym-69495"></a>

## FIKRetargetIKChainsOpSettings::Serialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/IKChainsOp.h, строка 179 · prototype

```
bool FIKRetargetIKChainsOpSettings::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0069.md#sym-68294)

<a id="sym-69496"></a>

## FIKRetargetIKChainsOp::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/IKChainsOp.h, строка 204 · prototype

```
UE_API bool FIKRetargetIKChainsOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & InLog)
```

[Разбор связанной реализации](symbols-0069.md#sym-68295)

<a id="sym-69497"></a>

## FIKRetargetIKChainsOp::Run

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/IKChainsOp.h, строка 211 · prototype

```
UE_API void FIKRetargetIKChainsOp::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

[Разбор связанной реализации](symbols-0069.md#sym-68296)

<a id="sym-69498"></a>

## FIKRetargetIKChainsOp::OnAddedToStack

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/IKChainsOp.h, строка 217 · prototype

```
UE_API void FIKRetargetIKChainsOp::OnAddedToStack(const UIKRetargeter * InRetargetAsset,const FIKRetargetOpBase * InParentOp)
```

[Разбор связанной реализации](symbols-0069.md#sym-68297)

<a id="sym-69499"></a>

## FIKRetargetIKChainsOp::OnAssignIKRig

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/IKChainsOp.h, строка 219 · prototype

```
UE_API void FIKRetargetIKChainsOp::OnAssignIKRig(const ERetargetSourceOrTarget SourceOrTarget,const UIKRigDefinition * InIKRig,const FIKRetargetOpBase * InParentOp)
```

[Разбор связанной реализации](symbols-0069.md#sym-68298)

<a id="sym-69500"></a>

## FIKRetargetIKChainsOp::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/IKChainsOp.h, строка 221 · prototype

```
UE_API FIKRetargetOpSettingsBase * FIKRetargetIKChainsOp::GetSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68299)

<a id="sym-69501"></a>

## FIKRetargetIKChainsOp::GetSettingsType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/IKChainsOp.h, строка 223 · prototype

```
UE_API const UScriptStruct * FIKRetargetIKChainsOp::GetSettingsType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68300)

<a id="sym-69502"></a>

## FIKRetargetIKChainsOp::GetType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/IKChainsOp.h, строка 225 · prototype

```
UE_API const UScriptStruct * FIKRetargetIKChainsOp::GetType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68301)

<a id="sym-69503"></a>

## FIKRetargetIKChainsOp::GetParentOpType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/IKChainsOp.h, строка 227 · prototype

```
UE_API const UScriptStruct * FIKRetargetIKChainsOp::GetParentOpType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68302)

<a id="sym-69504"></a>

## FIKRetargetIKChainsOp::OnTargetChainRenamed

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/IKChainsOp.h, строка 229 · prototype

```
UE_API void FIKRetargetIKChainsOp::OnTargetChainRenamed(const FName InOldChainName,const FName InNewChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68303)

<a id="sym-69505"></a>

## FIKRetargetIKChainsOp::OnParentReinitPropertyEdited

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/IKChainsOp.h, строка 231 · prototype

```
UE_API void FIKRetargetIKChainsOp::OnParentReinitPropertyEdited(const FIKRetargetOpBase & InParentOp,const FPropertyChangedEvent * InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0069.md#sym-68304)

<a id="sym-69506"></a>

## FIKRetargetIKChainsOp::DebugDraw

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/IKChainsOp.h, строка 238 · prototype

```
UE_API void FIKRetargetIKChainsOp::DebugDraw(FPrimitiveDrawInterface * InPDI,const FTransform & InSourceTransform,const FTransform & InComponentTransform,const double InComponentScale,const FIKRetargetDebugDrawState & InEditorState) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68305)

<a id="sym-69507"></a>

## FIKRetargetIKChainsOp::HasDebugDrawing

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/IKChainsOp.h, строка 245 · function

```
bool FIKRetargetIKChainsOp::HasDebugDrawing()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 245–245

```
245 Возвращает true
```

<a id="sym-69508"></a>

## FIKRetargetIKChainsOp::SaveDebugData

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/IKChainsOp.h, строка 247 · prototype

```
UE_API void FIKRetargetIKChainsOp::SaveDebugData(const FIKRetargetProcessor & InProcessor,const TArray<FTransform> & InSourceGlobalPose,const TArray<FTransform> & OutTargetGlobalPose)
```

[Разбор связанной реализации](symbols-0069.md#sym-68306)

<a id="sym-69509"></a>

## FIKRetargetIKChainsOp::ResetChainSettingsToDefault

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/IKChainsOp.h, строка 256 · prototype

```
UE_API void FIKRetargetIKChainsOp::ResetChainSettingsToDefault(const FName & InChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68307)

<a id="sym-69510"></a>

## FIKRetargetIKChainsOp::AreChainSettingsAtDefault

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/IKChainsOp.h, строка 257 · prototype

```
UE_API bool FIKRetargetIKChainsOp::AreChainSettingsAtDefault(const FName & InChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68308)

<a id="sym-69511"></a>

## FIKRetargetIKChainsOp::GetChainSettingsMemory

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/IKChainsOp.h, строка 258 · prototype

```
UE_API uint8 * FIKRetargetIKChainsOp::GetChainSettingsMemory(const FName InChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68309)

<a id="sym-69512"></a>

## FIKRetargetIKChainsOp::RegenerateChainSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/IKChainsOp.h, строка 263 · prototype

```
void FIKRetargetIKChainsOp::RegenerateChainSettings(const FIKRetargetOpBase * InParentOp)
```

[Разбор связанной реализации](symbols-0069.md#sym-68310)

<a id="sym-69513"></a>

## UIKRetargetIKChainsController::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/IKChainsOp.h, строка 278 · prototype

```
UE_API FIKRetargetIKChainsOpSettings UIKRetargetIKChainsController::GetSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68312)

Комментарий исходника

```
Get the current op settings as a struct.
@return FIKRetargetIKChainsOpSettings struct with the current settings used by the op.
```

<a id="sym-69514"></a>

## UIKRetargetIKChainsController::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/IKChainsOp.h, строка 283 · prototype

```
UE_API void UIKRetargetIKChainsController::SetSettings(FIKRetargetIKChainsOpSettings InSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68313)

Комментарий исходника

```
Set the op settings. Input is a custom struct type for this op.
@param InSettings a FIKRetargetIKChainsOpSettings struct containing all the settings to apply to this op
```

<a id="sym-69515"></a>

## FIKRetargetOffsetGoalsChainSettings::FIKRetargetOffsetGoalsChainSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/OffsetGoalsOp.h, строка 20 · prototype

```
FIKRetargetOffsetGoalsChainSettings::FIKRetargetOffsetGoalsChainSettings()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-69516"></a>

## FIKRetargetOffsetGoalsChainSettings::FIKRetargetOffsetGoalsChainSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/OffsetGoalsOp.h, строка 21 · function

```
FIKRetargetOffsetGoalsChainSettings::FIKRetargetOffsetGoalsChainSettings(const FName InTargetChainName)
```

AST · строки 21–21

```
21 Инициализирует — : TargetChainName(InTargetChainName)
21 Пустое тело функции.
```

<a id="sym-69517"></a>

## FIKRetargetOffsetGoalsChainSettings::operator ==

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/OffsetGoalsOp.h, строка 22 · prototype

```
bool FIKRetargetOffsetGoalsChainSettings::operator ==(const FIKRetargetOffsetGoalsChainSettings & Other) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68314)

<a id="sym-69518"></a>

## FIKRetargetOffsetGoalsChainSettings::GetName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/OffsetGoalsOp.h, строка 23 · function

```
FName FIKRetargetOffsetGoalsChainSettings::GetName() const
```

AST · строки 23–23

```
23 Возвращает TargetChainName
```

<a id="sym-69519"></a>

## FIKRetargetOffsetGoalsChainSettings::SetName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/OffsetGoalsOp.h, строка 24 · function

```
void FIKRetargetOffsetGoalsChainSettings::SetName(const FName InName)
```

Выполняет присваивание TargetChainName из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 24–24

```
24 Записывает в TargetChainName значение InName
```

<a id="sym-69520"></a>

## FIKRetargetOffsetGoalsOpSettings::GetControllerType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/OffsetGoalsOp.h, строка 71 · prototype

```
const UClass * FIKRetargetOffsetGoalsOpSettings::GetControllerType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68315)

<a id="sym-69521"></a>

## FIKRetargetOffsetGoalsOpSettings::CopySettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/OffsetGoalsOp.h, строка 73 · prototype

```
void FIKRetargetOffsetGoalsOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

[Разбор связанной реализации](symbols-0069.md#sym-68316)

<a id="sym-69522"></a>

## FIKChainToOffset::FIKChainToOffset

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/OffsetGoalsOp.h, строка 78 · prototype

```
FIKChainToOffset::FIKChainToOffset()
```

Явное объявление · строки 78–78

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-69523"></a>

## FIKChainToOffset::FIKChainToOffset

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/OffsetGoalsOp.h, строка 79 · function

```
FIKChainToOffset::FIKChainToOffset(const FResolvedBoneChain & InTargetBoneChain,const FIKRetargetOffsetGoalsChainSettings & InSettings)
```

AST · строки 79–83

```
82 Инициализирует — : TargetBoneChain(&InTargetBoneChain) , Settings(&InSettings)
83 Пустое тело функции.
```

<a id="sym-69524"></a>

## FIKChainToOffset::Run

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/OffsetGoalsOp.h, строка 85 · prototype

```
void FIKChainToOffset::Run(FIKRigGoalContainer & InGoalContainer,const FIKRetargetOffsetGoalsOpSettings & InOpSettings) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68317)

<a id="sym-69525"></a>

## FIKRetargetOffsetGoalsOp::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/OffsetGoalsOp.h, строка 101 · prototype

```
bool FIKRetargetOffsetGoalsOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & InLog)
```

[Разбор связанной реализации](symbols-0069.md#sym-68318)

<a id="sym-69526"></a>

## FIKRetargetOffsetGoalsOp::Run

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/OffsetGoalsOp.h, строка 108 · prototype

```
void FIKRetargetOffsetGoalsOp::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

[Разбор связанной реализации](symbols-0069.md#sym-68319)

<a id="sym-69527"></a>

## FIKRetargetOffsetGoalsOp::OnAddedToStack

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/OffsetGoalsOp.h, строка 114 · prototype

```
void FIKRetargetOffsetGoalsOp::OnAddedToStack(const UIKRetargeter * InRetargetAsset,const FIKRetargetOpBase * InParentOp)
```

[Разбор связанной реализации](symbols-0069.md#sym-68324)

<a id="sym-69528"></a>

## FIKRetargetOffsetGoalsOp::OnAssignIKRig

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/OffsetGoalsOp.h, строка 116 · prototype

```
void FIKRetargetOffsetGoalsOp::OnAssignIKRig(const ERetargetSourceOrTarget SourceOrTarget,const UIKRigDefinition * InIKRig,const FIKRetargetOpBase * InParentOp)
```

[Разбор связанной реализации](symbols-0069.md#sym-68325)

<a id="sym-69529"></a>

## FIKRetargetOffsetGoalsOp::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/OffsetGoalsOp.h, строка 118 · prototype

```
FIKRetargetOpSettingsBase * FIKRetargetOffsetGoalsOp::GetSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68320)

<a id="sym-69530"></a>

## FIKRetargetOffsetGoalsOp::GetSettingsType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/OffsetGoalsOp.h, строка 120 · prototype

```
const UScriptStruct * FIKRetargetOffsetGoalsOp::GetSettingsType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68321)

<a id="sym-69531"></a>

## FIKRetargetOffsetGoalsOp::GetType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/OffsetGoalsOp.h, строка 122 · prototype

```
const UScriptStruct * FIKRetargetOffsetGoalsOp::GetType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68322)

<a id="sym-69532"></a>

## FIKRetargetOffsetGoalsOp::GetParentOpType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/OffsetGoalsOp.h, строка 124 · prototype

```
const UScriptStruct * FIKRetargetOffsetGoalsOp::GetParentOpType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68323)

<a id="sym-69533"></a>

## FIKRetargetOffsetGoalsOp::OnTargetChainRenamed

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/OffsetGoalsOp.h, строка 126 · prototype

```
void FIKRetargetOffsetGoalsOp::OnTargetChainRenamed(const FName InOldChainName,const FName InNewChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68326)

<a id="sym-69534"></a>

## FIKRetargetOffsetGoalsOp::OnParentReinitPropertyEdited

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/OffsetGoalsOp.h, строка 128 · prototype

```
void FIKRetargetOffsetGoalsOp::OnParentReinitPropertyEdited(const FIKRetargetOpBase & InParentOp,const FPropertyChangedEvent * InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0069.md#sym-68327)

<a id="sym-69535"></a>

## FIKRetargetOffsetGoalsOp::ResetChainSettingsToDefault

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/OffsetGoalsOp.h, строка 135 · prototype

```
void FIKRetargetOffsetGoalsOp::ResetChainSettingsToDefault(const FName & InChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68331)

<a id="sym-69536"></a>

## FIKRetargetOffsetGoalsOp::AreChainSettingsAtDefault

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/OffsetGoalsOp.h, строка 136 · prototype

```
bool FIKRetargetOffsetGoalsOp::AreChainSettingsAtDefault(const FName & InChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68332)

<a id="sym-69537"></a>

## FIKRetargetOffsetGoalsOp::GetChainSettingsMemory

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/OffsetGoalsOp.h, строка 137 · prototype

```
uint8 * FIKRetargetOffsetGoalsOp::GetChainSettingsMemory(const FName InChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68333)

<a id="sym-69538"></a>

## FIKRetargetOffsetGoalsOp::RegenerateChainSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/OffsetGoalsOp.h, строка 140 · prototype

```
void FIKRetargetOffsetGoalsOp::RegenerateChainSettings(const FIKRetargetOpBase * InParentOp)
```

[Разбор связанной реализации](symbols-0069.md#sym-68328)

<a id="sym-69539"></a>

## UIKRetargetOffsetGoalsController::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/OffsetGoalsOp.h, строка 157 · prototype

```
FIKRetargetOffsetGoalsOpSettings UIKRetargetOffsetGoalsController::GetSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68329)

Комментарий исходника

```
Get the current op settings as a struct.
@return FIKRetargetOffsetGoalsOpSettings struct with the current settings used by the op.
```

<a id="sym-69540"></a>

## UIKRetargetOffsetGoalsController::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/OffsetGoalsOp.h, строка 162 · prototype

```
void UIKRetargetOffsetGoalsController::SetSettings(FIKRetargetOffsetGoalsOpSettings InSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68330)

Комментарий исходника

```
Set the op settings. Input is a custom struct type for this op.
@param InSettings a FIKRetargetOffsetGoalsOpSettings struct containing all the settings to apply to this op
```

<a id="sym-69541"></a>

## FIKRetargetPelvisMotionOpSettings::GetControllerType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PelvisMotionOp.h, строка 127 · prototype

```
const UClass * FIKRetargetPelvisMotionOpSettings::GetControllerType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68334)

<a id="sym-69542"></a>

## FIKRetargetPelvisMotionOpSettings::CopySettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PelvisMotionOp.h, строка 129 · prototype

```
void FIKRetargetPelvisMotionOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

[Разбор связанной реализации](symbols-0069.md#sym-68335)

<a id="sym-69543"></a>

## FIKRetargetPelvisMotionOpSettings::GetSkeleton

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PelvisMotionOp.h, строка 133 · prototype

```
USkeleton * FIKRetargetPelvisMotionOpSettings::GetSkeleton(const FName InPropertyName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68336)

<a id="sym-69544"></a>

## FIKRetargetPelvisMotionOpSettings::PostLoad

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PelvisMotionOp.h, строка 145 · prototype

```
void FIKRetargetPelvisMotionOpSettings::PostLoad(const FIKRigObjectVersion::Type InVersion)
```

[Разбор связанной реализации](symbols-0069.md#sym-68337)

<a id="sym-69545"></a>

## FIKRetargetPelvisMotionOpSettings::Serialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PelvisMotionOp.h, строка 146 · prototype

```
bool FIKRetargetPelvisMotionOpSettings::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0069.md#sym-68338)

<a id="sym-69546"></a>

## FIKRetargetPelvisMotionOp::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PelvisMotionOp.h, строка 183 · prototype

```
bool FIKRetargetPelvisMotionOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & InLog)
```

[Разбор связанной реализации](symbols-0069.md#sym-68339)

<a id="sym-69547"></a>

## FIKRetargetPelvisMotionOp::Run

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PelvisMotionOp.h, строка 190 · prototype

```
void FIKRetargetPelvisMotionOp::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

[Разбор связанной реализации](symbols-0069.md#sym-68340)

<a id="sym-69548"></a>

## FIKRetargetPelvisMotionOp::OnAddedToStack

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PelvisMotionOp.h, строка 196 · prototype

```
void FIKRetargetPelvisMotionOp::OnAddedToStack(const UIKRetargeter * InRetargetAsset,const FIKRetargetOpBase * InParentOp)
```

[Разбор связанной реализации](symbols-0069.md#sym-68341)

<a id="sym-69549"></a>

## FIKRetargetPelvisMotionOp::OnAssignIKRig

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PelvisMotionOp.h, строка 198 · prototype

```
void FIKRetargetPelvisMotionOp::OnAssignIKRig(const ERetargetSourceOrTarget SourceOrTarget,const UIKRigDefinition * InIKRig,const FIKRetargetOpBase * InParentOp)
```

[Разбор связанной реализации](symbols-0069.md#sym-68342)

<a id="sym-69550"></a>

## FIKRetargetPelvisMotionOp::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PelvisMotionOp.h, строка 200 · prototype

```
FIKRetargetOpSettingsBase * FIKRetargetPelvisMotionOp::GetSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68345)

<a id="sym-69551"></a>

## FIKRetargetPelvisMotionOp::GetSettingsType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PelvisMotionOp.h, строка 202 · prototype

```
const UScriptStruct * FIKRetargetPelvisMotionOp::GetSettingsType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68346)

<a id="sym-69552"></a>

## FIKRetargetPelvisMotionOp::GetType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PelvisMotionOp.h, строка 204 · prototype

```
const UScriptStruct * FIKRetargetPelvisMotionOp::GetType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68347)

<a id="sym-69553"></a>

## FIKRetargetPelvisMotionOp::CollectRetargetedBones

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PelvisMotionOp.h, строка 206 · prototype

```
void FIKRetargetPelvisMotionOp::CollectRetargetedBones(TSet<int32> & OutRetargetedBones) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68348)

<a id="sym-69554"></a>

## FIKRetargetPelvisMotionOp::GetPelvisBoneName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PelvisMotionOp.h, строка 208 · prototype

```
FName FIKRetargetPelvisMotionOp::GetPelvisBoneName(ERetargetSourceOrTarget SourceOrTarget) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68349)

<a id="sym-69555"></a>

## FIKRetargetPelvisMotionOp::GetGlobalScaleVector

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PelvisMotionOp.h, строка 210 · prototype

```
FVector FIKRetargetPelvisMotionOp::GetGlobalScaleVector() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68350)

<a id="sym-69556"></a>

## FIKRetargetPelvisMotionOp::GetAffectIKWeightAsVector

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PelvisMotionOp.h, строка 212 · prototype

```
FVector FIKRetargetPelvisMotionOp::GetAffectIKWeightAsVector() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68351)

<a id="sym-69557"></a>

## FIKRetargetPelvisMotionOp::GetPelvisTranslationOffset

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PelvisMotionOp.h, строка 214 · prototype

```
FVector FIKRetargetPelvisMotionOp::GetPelvisTranslationOffset() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68352)

<a id="sym-69558"></a>

## FIKRetargetPelvisMotionOp::GetPelvisBoneIndex

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PelvisMotionOp.h, строка 216 · prototype

```
int32 FIKRetargetPelvisMotionOp::GetPelvisBoneIndex(ERetargetSourceOrTarget SourceOrTarget) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68353)

<a id="sym-69559"></a>

## FIKRetargetPelvisMotionOp::Reset

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PelvisMotionOp.h, строка 223 · prototype

```
void FIKRetargetPelvisMotionOp::Reset()
```

[Разбор связанной реализации](symbols-0069.md#sym-68354)

<a id="sym-69560"></a>

## FIKRetargetPelvisMotionOp::InitializeSource

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PelvisMotionOp.h, строка 225 · prototype

```
bool FIKRetargetPelvisMotionOp::InitializeSource(const FName SourcePelvisBoneName,const FRetargetSkeleton & SourceSkeleton,FIKRigLogger & Log)
```

[Разбор связанной реализации](symbols-0069.md#sym-68343)

<a id="sym-69561"></a>

## FIKRetargetPelvisMotionOp::InitializeTarget

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PelvisMotionOp.h, строка 230 · prototype

```
bool FIKRetargetPelvisMotionOp::InitializeTarget(const FName TargetPelvisBoneName,const FTargetSkeleton & TargetSkeleton,FIKRigLogger & Log)
```

[Разбор связанной реализации](symbols-0069.md#sym-68344)

<a id="sym-69562"></a>

## FIKRetargetPelvisMotionOp::RetargetPelvisTransform

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PelvisMotionOp.h, строка 235 · prototype

```
void FIKRetargetPelvisMotionOp::RetargetPelvisTransform(const TArray<FTransform> & SourceGlobalPose,FTransform & OutPelvisGlobalPose)
```

[Разбор связанной реализации](symbols-0069.md#sym-68355)

<a id="sym-69563"></a>

## FIKRetargetPelvisMotionOp::GetWarningMessage

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PelvisMotionOp.h, строка 245 · prototype

```
FText FIKRetargetPelvisMotionOp::GetWarningMessage() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68356)

<a id="sym-69564"></a>

## FIKRetargetPelvisMotionOp::DebugDraw

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PelvisMotionOp.h, строка 247 · prototype

```
void FIKRetargetPelvisMotionOp::DebugDraw(FPrimitiveDrawInterface * InPDI,const FTransform & InSourceTransform,const FTransform & InComponentTransform,const double InComponentScale,const FIKRetargetDebugDrawState & InEditorState) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68357)

<a id="sym-69565"></a>

## FIKRetargetPelvisMotionOp::HasDebugDrawing

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PelvisMotionOp.h, строка 254 · function

```
bool FIKRetargetPelvisMotionOp::HasDebugDrawing()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 254–254

```
254 Возвращает true
```

<a id="sym-69566"></a>

## UIKRetargetPelvisMotionController::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PelvisMotionOp.h, строка 271 · prototype

```
FIKRetargetPelvisMotionOpSettings UIKRetargetPelvisMotionController::GetSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68358)

Комментарий исходника

```
Get the current op settings as a struct.
@return FIKRetargetPelvisMotionOpSettings struct with the current settings used by the op.
```

<a id="sym-69567"></a>

## UIKRetargetPelvisMotionController::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PelvisMotionOp.h, строка 276 · prototype

```
void UIKRetargetPelvisMotionController::SetSettings(FIKRetargetPelvisMotionOpSettings InSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68359)

Комментарий исходника

```
Set the op settings. Input is a custom struct type for this op.
@param InSettings a FIKRetargetPelvisMotionOpSettings struct containing all the settings to apply to this op
```

<a id="sym-69568"></a>

## UIKRetargetPelvisMotionController::SetSourcePelvisBone

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PelvisMotionOp.h, строка 281 · prototype

```
void UIKRetargetPelvisMotionController::SetSourcePelvisBone(const FName InSourcePelvisBone)
```

[Разбор связанной реализации](symbols-0069.md#sym-68360)

Комментарий исходника

```
Set the pelvis bone for the source.
@param InSourcePelvisBone the name of the pelvis bone on the source skeleton.
```

<a id="sym-69569"></a>

## UIKRetargetPelvisMotionController::GetSourcePelvisBone

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PelvisMotionOp.h, строка 286 · prototype

```
FName UIKRetargetPelvisMotionController::GetSourcePelvisBone()
```

[Разбор связанной реализации](symbols-0069.md#sym-68361)

Комментарий исходника

```
Get the pelvis bone for the source.
@return the name of the pelvis bone on the source skeleton.
```

<a id="sym-69570"></a>

## UIKRetargetPelvisMotionController::SetTargetPelvisBone

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PelvisMotionOp.h, строка 291 · prototype

```
void UIKRetargetPelvisMotionController::SetTargetPelvisBone(const FName InTargetPelvisBone)
```

[Разбор связанной реализации](symbols-0069.md#sym-68362)

Комментарий исходника

```
Set the pelvis bone for the target.
@param InTargetPelvisBone the name of the pelvis bone on the target skeleton.
```

<a id="sym-69571"></a>

## UIKRetargetPelvisMotionController::GetTargetPelvisBone

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PelvisMotionOp.h, строка 296 · prototype

```
FName UIKRetargetPelvisMotionController::GetTargetPelvisBone()
```

[Разбор связанной реализации](symbols-0069.md#sym-68363)

Комментарий исходника

```
Get the pelvis bone for the target.
@return the name of the pelvis bone on the target skeleton.
```

<a id="sym-69572"></a>

## UIKRetargetPelvisMotionController::GetPelvisOpSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PelvisMotionOp.h, строка 300 · prototype

```
FIKRetargetPelvisMotionOpSettings & UIKRetargetPelvisMotionController::GetPelvisOpSettings() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68364)

<a id="sym-69573"></a>

## HIKRetargetEditorRootProxy::DECLARE_HIT_PROXY

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PelvisMotionOp.h, строка 307 · prototype

```
HIKRetargetEditorRootProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-69574"></a>

## HIKRetargetEditorRootProxy::HIKRetargetEditorRootProxy

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PelvisMotionOp.h, строка 309 · function

```
HIKRetargetEditorRootProxy::HIKRetargetEditorRootProxy()
```

AST · строки 309–310

```
310 Инициализирует — : HHitProxy(HPP_World)
310 Пустое тело функции.
```

<a id="sym-69575"></a>

## HIKRetargetEditorRootProxy::GetMouseCursor

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PelvisMotionOp.h, строка 312 · function

```
EMouseCursor::Type HIKRetargetEditorRootProxy::GetMouseCursor()
```

AST · строки 312–315

```
314 Возвращает EMouseCursor::Crosshairs
```

<a id="sym-69576"></a>

## HIKRetargetEditorRootProxy::AlwaysAllowsTranslucentPrimitives

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PelvisMotionOp.h, строка 317 · function

```
bool HIKRetargetEditorRootProxy::AlwaysAllowsTranslucentPrimitives() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 317–320

```
319 Возвращает true
```

<a id="sym-69577"></a>

## FPinBoneData::CachePinData

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PinBoneOp.h, строка 29 · prototype

```
void FPinBoneData::CachePinData(ERetargetSourceOrTarget InSkeletonToCopyFrom,const FIKRetargetProcessor & Processor)
```

[Разбор связанной реализации](symbols-0069.md#sym-68365)

<a id="sym-69578"></a>

## FPinBoneData::PostSerialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PinBoneOp.h, строка 53 · prototype

```
void FPinBoneData::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0069.md#sym-68366)

<a id="sym-69579"></a>

## FIKRetargetPinBoneOpSettings::GetControllerType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PinBoneOp.h, строка 134 · prototype

```
UE_API const UClass * FIKRetargetPinBoneOpSettings::GetControllerType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68367)

<a id="sym-69580"></a>

## FIKRetargetPinBoneOpSettings::CopySettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PinBoneOp.h, строка 136 · prototype

```
UE_API void FIKRetargetPinBoneOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

[Разбор связанной реализации](symbols-0069.md#sym-68368)

<a id="sym-69581"></a>

## FIKRetargetPinBoneOpSettings::GetSkeleton

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PinBoneOp.h, строка 139 · prototype

```
UE_API USkeleton * FIKRetargetPinBoneOpSettings::GetSkeleton(const FName InPropertyName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68369)

<a id="sym-69582"></a>

## FIKRetargetPinBoneOpSettings::PostLoad

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PinBoneOp.h, строка 142 · prototype

```
UE_API void FIKRetargetPinBoneOpSettings::PostLoad(const FIKRigObjectVersion::Type InVersion)
```

[Разбор связанной реализации](symbols-0069.md#sym-68370)

<a id="sym-69583"></a>

## FIKRetargetPinBoneOpSettings::Serialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PinBoneOp.h, строка 143 · prototype

```
bool FIKRetargetPinBoneOpSettings::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0069.md#sym-68371)

<a id="sym-69584"></a>

## FIKRetargetPinBoneOp::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PinBoneOp.h, строка 157 · prototype

```
UE_API bool FIKRetargetPinBoneOp::Initialize(const FIKRetargetProcessor & Processor,const FRetargetSkeleton & SourceSkeleton,const FTargetSkeleton & TargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & Log)
```

[Разбор связанной реализации](symbols-0069.md#sym-68372)

<a id="sym-69585"></a>

## FIKRetargetPinBoneOp::Run

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PinBoneOp.h, строка 164 · prototype

```
UE_API void FIKRetargetPinBoneOp::Run(FIKRetargetProcessor & Processor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

[Разбор связанной реализации](symbols-0069.md#sym-68373)

<a id="sym-69586"></a>

## FIKRetargetPinBoneOp::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PinBoneOp.h, строка 170 · prototype

```
UE_API FIKRetargetOpSettingsBase * FIKRetargetPinBoneOp::GetSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68374)

<a id="sym-69587"></a>

## FIKRetargetPinBoneOp::GetSettingsType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PinBoneOp.h, строка 172 · prototype

```
UE_API const UScriptStruct * FIKRetargetPinBoneOp::GetSettingsType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68375)

<a id="sym-69588"></a>

## FIKRetargetPinBoneOp::GetType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PinBoneOp.h, строка 174 · prototype

```
UE_API const UScriptStruct * FIKRetargetPinBoneOp::GetType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68376)

<a id="sym-69589"></a>

## FIKRetargetPinBoneOp::GetWarningMessage

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PinBoneOp.h, строка 180 · prototype

```
UE_API FText FIKRetargetPinBoneOp::GetWarningMessage() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68377)

<a id="sym-69590"></a>

## FIKRetargetPinBoneOp::GetNewBoneTransform

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PinBoneOp.h, строка 187 · prototype

```
FTransform FIKRetargetPinBoneOp::GetNewBoneTransform(const FPinBoneData & PinData,const FIKRetargetProcessor & Processor,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68378)

<a id="sym-69591"></a>

## UIKRetargetPinBoneController::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PinBoneOp.h, строка 204 · prototype

```
UE_API FIKRetargetPinBoneOpSettings UIKRetargetPinBoneController::GetSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68381)

Комментарий исходника

```
Get the current op settings as a struct.
@return FIKRetargetPinBoneOpSettings struct with the current settings used by the op.
```

<a id="sym-69592"></a>

## UIKRetargetPinBoneController::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PinBoneOp.h, строка 209 · prototype

```
UE_API void UIKRetargetPinBoneController::SetSettings(FIKRetargetPinBoneOpSettings InSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68382)

Комментарий исходника

```
Set the op settings. Input is a custom struct type for this op.
@param InSettings a FIKRetargetPinBoneOpSettings struct containing all the settings to apply to this op
```

<a id="sym-69593"></a>

## UIKRetargetPinBoneController::ClearAllBonePairs

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PinBoneOp.h, строка 213 · prototype

```
UE_API void UIKRetargetPinBoneController::ClearAllBonePairs()
```

[Разбор связанной реализации](symbols-0069.md#sym-68383)

Комментарий исходника

```
Clear all the bone pairs
```

<a id="sym-69594"></a>

## UIKRetargetPinBoneController::SetBonePair

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PinBoneOp.h, строка 220 · prototype

```
UE_API void UIKRetargetPinBoneController::SetBonePair(const FName InBoneToCopyFrom,const FName InBoneToCopyTo)
```

[Разбор связанной реализации](symbols-0069.md#sym-68384)

Комментарий исходника

```
Add a pair of bones to copy animation between.
@param InBoneToCopyFrom the name of the bone to copy animation from
@param InBoneToCopyTo the name of the bone to apply animation to
NOTE: if the bone to copy to is already present in the op, it will be updated with the new bone to copy from.
```

<a id="sym-69595"></a>

## UIKRetargetPinBoneController::GetAllBonePairs

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PinBoneOp.h, строка 225 · prototype

```
UE_API TMap<FName,FName> UIKRetargetPinBoneController::GetAllBonePairs()
```

[Разбор связанной реализации](symbols-0069.md#sym-68385)

Комментарий исходника

```
Get all the bone pairs currently stored in the op.
@return a map with target bones as keys and source bones as values.
```

<a id="sym-69596"></a>

## UPinBoneOp::ConvertToInstancedStruct

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PinBoneOp.h, строка 240 · function

```
void UPinBoneOp::ConvertToInstancedStruct(FInstancedStruct & OutInstancedStruct)
```

AST · строки 240–254

```
242 Вызывает OutInstancedStruct.InitializeAs(FIKRetargetPinBoneOp::StaticStruct())
243 Объявляет — FIKRetargetPinBoneOp& NewOp = OutInstancedStruct.GetMutable<FIKRetargetPinBoneOp>();
244 Вызывает NewOp.SetEnabled(bIsEnabled)
245 Записывает в NewOp.Settings.BonesToPin значение BonesToPin
246 Записывает в NewOp.Settings.SkeletonToCopyFrom значение PinTo
247 Записывает в NewOp.Settings.bCopyTranslation значение bCopyTranslation
248 Записывает в NewOp.Settings.bCopyRotation значение bCopyRotation
249 Записывает в NewOp.Settings.bCopyScale значение bCopyScale
250 Записывает в NewOp.Settings.TranslationMode значение TranslationMode
251 Записывает в NewOp.Settings.RotationMode значение RotationMode
252 Записывает в NewOp.Settings.GlobalOffset значение GlobalOffset
253 Записывает в NewOp.Settings.LocalOffset значение LocalOffset
```

<a id="sym-69597"></a>

## UPinBoneOp::Serialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/PinBoneOp.h, строка 257 · prototype

```
UE_API void UPinBoneOp::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0069.md#sym-68380)

Комментарий исходника

```
UObject interface
```

<a id="sym-69598"></a>

## FIKRetargetCurvesOpBase::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RetargetCurvesOp.h, строка 25 · function

```
bool FIKRetargetCurvesOpBase::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & Log)
```

AST · строки 25–34

```
32 Записывает в bIsInitialized значение true
33 Возвращает true
```

<a id="sym-69599"></a>

## FIKRetargetCurvesOpBase::Run

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RetargetCurvesOp.h, строка 36 · function

```
void FIKRetargetCurvesOpBase::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

Границы Ctags · строки 36–41

```
40 Пустое тело функции.
```

<a id="sym-69600"></a>

## FIKRetargetCurvesOpBase::GetType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RetargetCurvesOp.h, строка 43 · function

```
const UScriptStruct * FIKRetargetCurvesOpBase::GetType() const
```

Возвращает результат FIKRetargetCurvesOpBase::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает FIKRetargetCurvesOpBase::StaticStruct()
```

<a id="sym-69601"></a>

## FIKRetargetCurvesOpBase::CanHaveChildOps

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RetargetCurvesOp.h, строка 45 · function

```
bool FIKRetargetCurvesOpBase::CanHaveChildOps() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-69602"></a>

## FIKRetargetCurvesOpBase::IsSingleton

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RetargetCurvesOp.h, строка 47 · function

```
bool FIKRetargetCurvesOpBase::IsSingleton() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-69603"></a>

## FIKRetargetCurvesOpBase::IsAbstract

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RetargetCurvesOp.h, строка 50 · function

```
bool FIKRetargetCurvesOpBase::IsAbstract() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–50

```
50 Возвращает true
```

<a id="sym-69604"></a>

## FIKRetargetCurvesOpBase::HasCurveProcessing

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RetargetCurvesOp.h, строка 53 · function

```
bool FIKRetargetCurvesOpBase::HasCurveProcessing() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–53

```
53 Возвращает true
```

<a id="sym-69605"></a>

## FIKRetargetCurvesOpBase::ProcessAnimSequenceCurves

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RetargetCurvesOp.h, строка 65 · function

```
void FIKRetargetCurvesOpBase::ProcessAnimSequenceCurves(FIKRetargetCurvesOpBase::FCurveData InCurveMetaData,FIKRetargetCurvesOpBase::FFrameValues InCurveFrameValues,FIKRetargetCurvesOpBase::FCurveData & OutCurveMetaData,FIKRetargetCurvesOpBase::FFrameValues & OutCurveFrameValues) const
```

AST · строки 65–70

```
68 Записывает в OutCurveMetaData значение MoveTemp(InCurveMetaData)
69 Записывает в OutCurveFrameValues значение MoveTemp(InCurveFrameValues)
```

<a id="sym-69606"></a>

## FIKRetargetCurvesOpBase::SetTakeInputCurvesFromSourceAnimInstance

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RetargetCurvesOp.h, строка 73 · function

```
void FIKRetargetCurvesOpBase::SetTakeInputCurvesFromSourceAnimInstance(bool bInTakeInputCurvesFromSourceAnimInstance)
```

Выполняет присваивание bTakeInputCurvesFromSourceAnimInstance из bInTakeInputCurvesFromSourceAnimInstance. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 73–76

```
75 Записывает в bTakeInputCurvesFromSourceAnimInstance значение bInTakeInputCurvesFromSourceAnimInstance
```

<a id="sym-69607"></a>

## FIKRetargetCurvesOpBase::GetTakeInputCurvesFromSourceAnimInstance

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RetargetCurvesOp.h, строка 79 · function

```
bool FIKRetargetCurvesOpBase::GetTakeInputCurvesFromSourceAnimInstance() const
```

AST · строки 79–82

```
81 Возвращает bTakeInputCurvesFromSourceAnimInstance
```

<a id="sym-69608"></a>

## FOneEuroScalarFilter::Update

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RetargetOpUtils.h, строка 37 · prototype

```
double FOneEuroScalarFilter::Update(const double InValue,const double InDeltaTime,const FOneEuroFilterSettings & InSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68386)

<a id="sym-69609"></a>

## FOneEuroScalarFilter::Reset

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RetargetOpUtils.h, строка 39 · prototype

```
void FOneEuroScalarFilter::Reset(const double InValue)
```

[Разбор связанной реализации](symbols-0069.md#sym-68388)

<a id="sym-69610"></a>

## FOneEuroScalarFilter::Reset

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RetargetOpUtils.h, строка 40 · function

```
void FOneEuroScalarFilter::Reset()
```

Выполняет присваивание bIsFirstRun из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–40

```
40 Записывает в bIsFirstRun значение true
```

<a id="sym-69611"></a>

## FOneEuroScalarFilter::AlphaFromHz

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RetargetOpUtils.h, строка 42 · prototype

```
double FOneEuroScalarFilter::AlphaFromHz(const double InDeltaTime,const double InFreqCutoffHz)
```

[Разбор связанной реализации](symbols-0069.md#sym-68389)

<a id="sym-69612"></a>

## FOneEuroScalarFilter::ClampDeltaTime

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RetargetOpUtils.h, строка 44 · prototype

```
double FOneEuroScalarFilter::ClampDeltaTime(const double InDeltaTime)
```

[Разбор связанной реализации](symbols-0069.md#sym-68390)

<a id="sym-69613"></a>

## FOneEuroScalarFilter::ClampFreqToFramerate

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RetargetOpUtils.h, строка 46 · prototype

```
double FOneEuroScalarFilter::ClampFreqToFramerate(const double InHz,const double InDeltaTime)
```

[Разбор связанной реализации](symbols-0069.md#sym-68391)

<a id="sym-69614"></a>

## FOneEuroVectorFilter::Update

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RetargetOpUtils.h, строка 59 · prototype

```
FVector FOneEuroVectorFilter::Update(const FVector & InValue,const double InDeltaTime,const FOneEuroFilterSettings & InSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68392)

<a id="sym-69615"></a>

## FOneEuroVectorFilter::Reset

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RetargetOpUtils.h, строка 61 · prototype

```
void FOneEuroVectorFilter::Reset(const FVector & StartingValue)
```

[Разбор связанной реализации](symbols-0069.md#sym-68393)

<a id="sym-69616"></a>

## FOneEuroVectorFilter::Reset

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RetargetOpUtils.h, строка 62 · prototype

```
void FOneEuroVectorFilter::Reset()
```

[Разбор связанной реализации](symbols-0069.md#sym-68394)

<a id="sym-69617"></a>

## FOneEuroQuatFilter::Update

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RetargetOpUtils.h, строка 74 · prototype

```
FQuat FOneEuroQuatFilter::Update(const FQuat & InTargetRotation,double InDeltaTime,const FOneEuroFilterSettings & InSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68395)

<a id="sym-69618"></a>

## FOneEuroQuatFilter::Reset

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RetargetOpUtils.h, строка 76 · function

```
void FOneEuroQuatFilter::Reset()
```

Выполняет присваивание bIsFirstRun из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 76–76

```
76 Записывает в bIsFirstRun значение true
```

<a id="sym-69619"></a>

## FIKRetargetPoseOpSettings::GetControllerType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RetargetPoseOp.h, строка 33 · prototype

```
UE_API const UClass * FIKRetargetPoseOpSettings::GetControllerType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68396)

<a id="sym-69620"></a>

## FIKRetargetPoseOpSettings::CopySettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RetargetPoseOp.h, строка 35 · prototype

```
UE_API void FIKRetargetPoseOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

[Разбор связанной реализации](symbols-0069.md#sym-68397)

<a id="sym-69621"></a>

## FIKRetargetPoseOp::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RetargetPoseOp.h, строка 43 · prototype

```
UE_API bool FIKRetargetPoseOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & Log)
```

[Разбор связанной реализации](symbols-0069.md#sym-68398)

<a id="sym-69622"></a>

## FIKRetargetPoseOp::Run

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RetargetPoseOp.h, строка 50 · prototype

```
UE_API void FIKRetargetPoseOp::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

[Разбор связанной реализации](symbols-0069.md#sym-68399)

<a id="sym-69623"></a>

## FIKRetargetPoseOp::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RetargetPoseOp.h, строка 56 · prototype

```
UE_API FIKRetargetOpSettingsBase * FIKRetargetPoseOp::GetSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68400)

<a id="sym-69624"></a>

## FIKRetargetPoseOp::GetSettingsType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RetargetPoseOp.h, строка 58 · prototype

```
UE_API const UScriptStruct * FIKRetargetPoseOp::GetSettingsType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68401)

<a id="sym-69625"></a>

## FIKRetargetPoseOp::GetType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RetargetPoseOp.h, строка 60 · prototype

```
UE_API const UScriptStruct * FIKRetargetPoseOp::GetType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68402)

<a id="sym-69626"></a>

## FIKRetargetPoseOp::IsSingleton

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RetargetPoseOp.h, строка 62 · function

```
bool FIKRetargetPoseOp::IsSingleton() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 62–62

```
62 Возвращает true
```

<a id="sym-69627"></a>

## UIKRetargetPoseController::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RetargetPoseOp.h, строка 80 · prototype

```
UE_API FIKRetargetPoseOpSettings UIKRetargetPoseController::GetSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68403)

Комментарий исходника

```
Get the current op settings as a struct.
@return FIKRetargetPoseOpSettings struct with the current settings used by the op.
```

<a id="sym-69628"></a>

## UIKRetargetPoseController::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RetargetPoseOp.h, строка 85 · prototype

```
UE_API void UIKRetargetPoseController::SetSettings(FIKRetargetPoseOpSettings InSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68404)

Комментарий исходника

```
Set the op settings. Input is a custom struct type for this op.
@param InSettings a FIKRetargetPoseOpSettings struct containing all the settings to apply to this op
```

<a id="sym-69629"></a>

## FIKRetargetRootMotionOpSettings::GetControllerType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RootMotionGeneratorOp.h, строка 79 · prototype

```
UE_API const UClass * FIKRetargetRootMotionOpSettings::GetControllerType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68406)

<a id="sym-69630"></a>

## FIKRetargetRootMotionOpSettings::CopySettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RootMotionGeneratorOp.h, строка 81 · prototype

```
UE_API void FIKRetargetRootMotionOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

[Разбор связанной реализации](symbols-0069.md#sym-68407)

<a id="sym-69631"></a>

## FIKRetargetRootMotionOpSettings::GetSkeleton

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RootMotionGeneratorOp.h, строка 85 · prototype

```
UE_API USkeleton * FIKRetargetRootMotionOpSettings::GetSkeleton(const FName InPropertyName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68408)

<a id="sym-69632"></a>

## FIKRetargetRootMotionOpSettings::PostLoad

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RootMotionGeneratorOp.h, строка 96 · prototype

```
void FIKRetargetRootMotionOpSettings::PostLoad(const FIKRigObjectVersion::Type InVersion)
```

[Разбор связанной реализации](symbols-0069.md#sym-68409)

<a id="sym-69633"></a>

## FIKRetargetRootMotionOpSettings::Serialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RootMotionGeneratorOp.h, строка 97 · prototype

```
bool FIKRetargetRootMotionOpSettings::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0069.md#sym-68410)

<a id="sym-69634"></a>

## FIKRetargetRootMotionOp::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RootMotionGeneratorOp.h, строка 111 · prototype

```
UE_API bool FIKRetargetRootMotionOp::Initialize(const FIKRetargetProcessor & Processor,const FRetargetSkeleton & SourceSkeleton,const FTargetSkeleton & TargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & Log)
```

[Разбор связанной реализации](symbols-0069.md#sym-68411)

<a id="sym-69635"></a>

## FIKRetargetRootMotionOp::Run

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RootMotionGeneratorOp.h, строка 118 · prototype

```
UE_API void FIKRetargetRootMotionOp::Run(FIKRetargetProcessor & Processor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

[Разбор связанной реализации](symbols-0069.md#sym-68412)

<a id="sym-69636"></a>

## FIKRetargetRootMotionOp::PostInitialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RootMotionGeneratorOp.h, строка 124 · prototype

```
UE_API void FIKRetargetRootMotionOp::PostInitialize(const FIKRetargetProcessor & Processor,const FRetargetSkeleton & SourceSkeleton,const FTargetSkeleton & TargetSkeleton,FIKRigLogger & Log)
```

[Разбор связанной реализации](symbols-0069.md#sym-68413)

<a id="sym-69637"></a>

## FIKRetargetRootMotionOp::OnAddedToStack

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RootMotionGeneratorOp.h, строка 130 · prototype

```
UE_API void FIKRetargetRootMotionOp::OnAddedToStack(const UIKRetargeter * InRetargetAsset,const FIKRetargetOpBase * InParentOp)
```

[Разбор связанной реализации](symbols-0069.md#sym-68414)

<a id="sym-69638"></a>

## FIKRetargetRootMotionOp::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RootMotionGeneratorOp.h, строка 132 · prototype

```
UE_API FIKRetargetOpSettingsBase * FIKRetargetRootMotionOp::GetSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68415)

<a id="sym-69639"></a>

## FIKRetargetRootMotionOp::GetSettingsType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RootMotionGeneratorOp.h, строка 134 · prototype

```
UE_API const UScriptStruct * FIKRetargetRootMotionOp::GetSettingsType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68416)

<a id="sym-69640"></a>

## FIKRetargetRootMotionOp::GetType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RootMotionGeneratorOp.h, строка 136 · prototype

```
UE_API const UScriptStruct * FIKRetargetRootMotionOp::GetType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68417)

<a id="sym-69641"></a>

## FIKRetargetRootMotionOp::GetWarningMessage

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RootMotionGeneratorOp.h, строка 142 · prototype

```
UE_API FText FIKRetargetRootMotionOp::GetWarningMessage() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68421)

<a id="sym-69642"></a>

## FIKRetargetRootMotionOp::Reset

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RootMotionGeneratorOp.h, строка 147 · prototype

```
void FIKRetargetRootMotionOp::Reset()
```

[Разбор связанной реализации](symbols-0069.md#sym-68418)

<a id="sym-69643"></a>

## FIKRetargetRootMotionOp::GenerateRootMotionFromTargetPelvis

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RootMotionGeneratorOp.h, строка 149 · prototype

```
void FIKRetargetRootMotionOp::GenerateRootMotionFromTargetPelvis(FTransform & OutRootTransform,const TArray<FTransform> & InSourceGlobalPose,const TArray<FTransform> & InTargetGlobalPose) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68419)

<a id="sym-69644"></a>

## FIKRetargetRootMotionOp::CopyRootMotionFromSourceRoot

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RootMotionGeneratorOp.h, строка 154 · prototype

```
void FIKRetargetRootMotionOp::CopyRootMotionFromSourceRoot(FTransform & OutRootTransform,const FIKRetargetProcessor & Processor,const TArray<FTransform> & InSourceGlobalPose) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68420)

<a id="sym-69645"></a>

## UIKRetargetRootMotionController::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RootMotionGeneratorOp.h, строка 181 · prototype

```
UE_API FIKRetargetRootMotionOpSettings UIKRetargetRootMotionController::GetSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68423)

Комментарий исходника

```
Get the current op settings as a struct.
@return FIKRetargetRootMotionOpSettings struct with the current settings used by the op.
```

<a id="sym-69646"></a>

## UIKRetargetRootMotionController::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RootMotionGeneratorOp.h, строка 186 · prototype

```
UE_API void UIKRetargetRootMotionController::SetSettings(FIKRetargetRootMotionOpSettings InSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68424)

Комментарий исходника

```
Set the op settings. Input is a custom struct type for this op.
@param InSettings a FIKRetargetRootMotionOpSettings struct containing all the settings to apply to this op
```

<a id="sym-69647"></a>

## UIKRetargetRootMotionController::SetSourceRootBone

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RootMotionGeneratorOp.h, строка 191 · prototype

```
UE_API void UIKRetargetRootMotionController::SetSourceRootBone(const FName InSourceRootBone)
```

[Разбор связанной реализации](symbols-0069.md#sym-68425)

Комментарий исходника

```
Set the root bone for the source.
@param InSourceRootBone the name of the root bone on the source skeleton.
```

<a id="sym-69648"></a>

## UIKRetargetRootMotionController::GetSourceRootBone

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RootMotionGeneratorOp.h, строка 196 · prototype

```
UE_API FName UIKRetargetRootMotionController::GetSourceRootBone()
```

[Разбор связанной реализации](symbols-0069.md#sym-68426)

Комментарий исходника

```
Get the root bone for the source.
@return the name of the root bone on the source skeleton.
```

<a id="sym-69649"></a>

## UIKRetargetRootMotionController::SetTargetRootBone

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RootMotionGeneratorOp.h, строка 201 · prototype

```
UE_API void UIKRetargetRootMotionController::SetTargetRootBone(const FName InTargetRootBone)
```

[Разбор связанной реализации](symbols-0069.md#sym-68427)

Комментарий исходника

```
Set the root bone for the target.
@param InTargetRootBone the name of the root bone on the target skeleton.
```

<a id="sym-69650"></a>

## UIKRetargetRootMotionController::GetTargetRootBone

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RootMotionGeneratorOp.h, строка 206 · prototype

```
UE_API FName UIKRetargetRootMotionController::GetTargetRootBone()
```

[Разбор связанной реализации](symbols-0069.md#sym-68428)

Комментарий исходника

```
Get the root bone for the target.
@return the name of the root bone on the target skeleton.
```

<a id="sym-69651"></a>

## UIKRetargetRootMotionController::SetTargetPelvisBone

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RootMotionGeneratorOp.h, строка 211 · prototype

```
UE_API void UIKRetargetRootMotionController::SetTargetPelvisBone(const FName InTargetPelvisBone)
```

[Разбор связанной реализации](symbols-0069.md#sym-68429)

Комментарий исходника

```
Set the pelvis bone for the target.
@param InTargetPelvisBone the name of the pelvis bone on the target skeleton.
```

<a id="sym-69652"></a>

## UIKRetargetRootMotionController::GetTargetPelvisBone

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RootMotionGeneratorOp.h, строка 216 · prototype

```
UE_API FName UIKRetargetRootMotionController::GetTargetPelvisBone()
```

[Разбор связанной реализации](symbols-0069.md#sym-68430)

Комментарий исходника

```
Get the pelvis bone for the target.
@return the name of the pelvis bone on the target skeleton.
```

<a id="sym-69653"></a>

## UIKRetargetRootMotionController::GetSettingsPtr

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RootMotionGeneratorOp.h, строка 220 · prototype

```
FIKRetargetRootMotionOpSettings * UIKRetargetRootMotionController::GetSettingsPtr() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68431)

<a id="sym-69654"></a>

## URootMotionGeneratorOp::ConvertToInstancedStruct

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RootMotionGeneratorOp.h, строка 235 · prototype

```
UE_API void URootMotionGeneratorOp::ConvertToInstancedStruct(FInstancedStruct & OutInstancedStruct)
```

[Разбор связанной реализации](symbols-0069.md#sym-68422)

<a id="sym-69655"></a>

## FIKRetargetRunIKRigChainSettings::FIKRetargetRunIKRigChainSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RunIKRigOp.h, строка 23 · prototype

```
FIKRetargetRunIKRigChainSettings::FIKRetargetRunIKRigChainSettings()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-69656"></a>

## FIKRetargetRunIKRigChainSettings::FIKRetargetRunIKRigChainSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RunIKRigOp.h, строка 24 · function

```
FIKRetargetRunIKRigChainSettings::FIKRetargetRunIKRigChainSettings(const FName InTargetChainName)
```

AST · строки 24–24

```
24 Инициализирует — : TargetChainName(InTargetChainName)
24 Пустое тело функции.
```

<a id="sym-69657"></a>

## FIKRetargetRunIKRigChainSettings::operator ==

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RunIKRigOp.h, строка 25 · prototype

```
bool FIKRetargetRunIKRigChainSettings::operator ==(const FIKRetargetRunIKRigChainSettings & Other) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68432)

<a id="sym-69658"></a>

## FIKRetargetRunIKRigChainSettings::GetName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RunIKRigOp.h, строка 26 · function

```
FName FIKRetargetRunIKRigChainSettings::GetName() const
```

AST · строки 26–26

```
26 Возвращает TargetChainName
```

<a id="sym-69659"></a>

## FIKRetargetRunIKRigChainSettings::SetName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RunIKRigOp.h, строка 27 · function

```
void FIKRetargetRunIKRigChainSettings::SetName(const FName InName)
```

Выполняет присваивание TargetChainName из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 27–27

```
27 Записывает в TargetChainName значение InName
```

<a id="sym-69660"></a>

## FIKRetargetRunIKRigOpSettings::GetControllerType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RunIKRigOp.h, строка 101 · prototype

```
UE_API const UClass * FIKRetargetRunIKRigOpSettings::GetControllerType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68433)

<a id="sym-69661"></a>

## FIKRetargetRunIKRigOpSettings::CopySettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RunIKRigOp.h, строка 103 · prototype

```
UE_API void FIKRetargetRunIKRigOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

[Разбор связанной реализации](symbols-0069.md#sym-68434)

<a id="sym-69662"></a>

## FRunIKRigChain::FRunIKRigChain

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RunIKRigOp.h, строка 108 · prototype

```
FRunIKRigChain::FRunIKRigChain(const FResolvedBoneChain & InSourceBoneChain,const FResolvedBoneChain & InTargetBoneChain,const FIKRetargetRunIKRigChainSettings & InSettings,FIKRigLogger & InLog)
```

[Разбор связанной реализации](symbols-0069.md#sym-68435)

<a id="sym-69663"></a>

## FRunIKRigChain::Run

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RunIKRigOp.h, строка 114 · prototype

```
void FRunIKRigChain::Run(FIKRigGoalContainer & InGoalContainer,const TArray<FTransform> & InSourceGlobalPose,const TArray<FTransform> & InTargetGlobalPose,const FIKRetargetRunIKRigOpSettings & InOpSettings,const FIKRetargetPelvisMotionOp * InPelvisMotionOp) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68436)

<a id="sym-69664"></a>

## FRunIKRigChain::SetGoalAlpha

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RunIKRigOp.h, строка 121 · prototype

```
void FRunIKRigChain::SetGoalAlpha(FIKRigGoalContainer & InGoalContainer)
```

[Разбор связанной реализации](symbols-0069.md#sym-68437)

<a id="sym-69665"></a>

## FIKRetargetRunIKRigOp::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RunIKRigOp.h, строка 146 · prototype

```
UE_API bool FIKRetargetRunIKRigOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & InLog)
```

[Разбор связанной реализации](symbols-0069.md#sym-68438)

<a id="sym-69666"></a>

## FIKRetargetRunIKRigOp::Run

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RunIKRigOp.h, строка 153 · prototype

```
UE_API void FIKRetargetRunIKRigOp::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

[Разбор связанной реализации](symbols-0069.md#sym-68439)

<a id="sym-69667"></a>

## FIKRetargetRunIKRigOp::OnAddedToStack

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RunIKRigOp.h, строка 159 · prototype

```
UE_API void FIKRetargetRunIKRigOp::OnAddedToStack(const UIKRetargeter * InRetargetAsset,const FIKRetargetOpBase * InParentOp)
```

[Разбор связанной реализации](symbols-0069.md#sym-68442)

<a id="sym-69668"></a>

## FIKRetargetRunIKRigOp::OnAssignIKRig

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RunIKRigOp.h, строка 161 · prototype

```
UE_API void FIKRetargetRunIKRigOp::OnAssignIKRig(const ERetargetSourceOrTarget SourceOrTarget,const UIKRigDefinition * InIKRig,const FIKRetargetOpBase * InParentOp)
```

[Разбор связанной реализации](symbols-0069.md#sym-68443)

<a id="sym-69669"></a>

## FIKRetargetRunIKRigOp::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RunIKRigOp.h, строка 163 · prototype

```
UE_API FIKRetargetOpSettingsBase * FIKRetargetRunIKRigOp::GetSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68444)

<a id="sym-69670"></a>

## FIKRetargetRunIKRigOp::GetSettingsType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RunIKRigOp.h, строка 165 · prototype

```
UE_API const UScriptStruct * FIKRetargetRunIKRigOp::GetSettingsType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68445)

<a id="sym-69671"></a>

## FIKRetargetRunIKRigOp::GetType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RunIKRigOp.h, строка 167 · prototype

```
UE_API const UScriptStruct * FIKRetargetRunIKRigOp::GetType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68446)

<a id="sym-69672"></a>

## FIKRetargetRunIKRigOp::CanHaveChildOps

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RunIKRigOp.h, строка 169 · function

```
bool FIKRetargetRunIKRigOp::CanHaveChildOps() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 169–169

```
169 Возвращает true
```

<a id="sym-69673"></a>

## FIKRetargetRunIKRigOp::InitializeBeforeChildren

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RunIKRigOp.h, строка 171 · prototype

```
UE_API void FIKRetargetRunIKRigOp::InitializeBeforeChildren(FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,FIKRigLogger & Log)
```

[Разбор связанной реализации](symbols-0069.md#sym-68440)

<a id="sym-69674"></a>

## FIKRetargetRunIKRigOp::RunBeforeChildren

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RunIKRigOp.h, строка 177 · prototype

```
UE_API void FIKRetargetRunIKRigOp::RunBeforeChildren(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

[Разбор связанной реализации](symbols-0069.md#sym-68441)

<a id="sym-69675"></a>

## FIKRetargetRunIKRigOp::GetCustomTargetIKRig

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RunIKRigOp.h, строка 183 · prototype

```
UE_API const UIKRigDefinition * FIKRetargetRunIKRigOp::GetCustomTargetIKRig() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68447)

<a id="sym-69676"></a>

## FIKRetargetRunIKRigOp::GetChainMapping

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RunIKRigOp.h, строка 185 · prototype

```
UE_API FRetargetChainMapping * FIKRetargetRunIKRigOp::GetChainMapping()
```

[Разбор связанной реализации](symbols-0069.md#sym-68448)

<a id="sym-69677"></a>

## FIKRetargetRunIKRigOp::OnReinitPropertyEdited

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RunIKRigOp.h, строка 187 · prototype

```
UE_API void FIKRetargetRunIKRigOp::OnReinitPropertyEdited(const FPropertyChangedEvent * InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0069.md#sym-68449)

<a id="sym-69678"></a>

## FIKRetargetRunIKRigOp::ValidateIKChain

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RunIKRigOp.h, строка 190 · prototype

```
bool FIKRetargetRunIKRigOp::ValidateIKChain(const FName & InChainToValidate,const FIKRigGoalContainer & InGoalContainer,const FRetargeterBoneChains & InBoneChains,const FIKRetargetOpBase * InOp,const FIKRetargetOpBase * InParentOp,FIKRigLogger & InLog,const FResolvedBoneChain * & OutSourceBoneChain,const FResolvedBoneChain * & OutTargetBoneChain)
```

[Разбор связанной реализации](symbols-0069.md#sym-68450)

Комментарий исходника

```
a helper function that sub-ops can use to validate IK chains before use
```

<a id="sym-69679"></a>

## FIKRetargetRunIKRigOp::DebugDraw

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RunIKRigOp.h, строка 209 · prototype

```
UE_API void FIKRetargetRunIKRigOp::DebugDraw(FPrimitiveDrawInterface * InPDI,const FTransform & InSourceTransform,const FTransform & InComponentTransform,const double InComponentScale,const FIKRetargetDebugDrawState & InEditorState) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68451)

<a id="sym-69680"></a>

## FIKRetargetRunIKRigOp::ResetChainSettingsToDefault

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RunIKRigOp.h, строка 216 · prototype

```
void FIKRetargetRunIKRigOp::ResetChainSettingsToDefault(const FName & InChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68452)

<a id="sym-69681"></a>

## FIKRetargetRunIKRigOp::AreChainSettingsAtDefault

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RunIKRigOp.h, строка 217 · prototype

```
bool FIKRetargetRunIKRigOp::AreChainSettingsAtDefault(const FName & InChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68453)

<a id="sym-69682"></a>

## FIKRetargetRunIKRigOp::GetChainSettingsMemory

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RunIKRigOp.h, строка 218 · prototype

```
uint8 * FIKRetargetRunIKRigOp::GetChainSettingsMemory(const FName InChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68454)

<a id="sym-69683"></a>

## FIKRetargetRunIKRigOp::HasDebugDrawing

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RunIKRigOp.h, строка 220 · function

```
bool FIKRetargetRunIKRigOp::HasDebugDrawing()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 220–220

```
220 Возвращает true
```

<a id="sym-69684"></a>

## FIKRetargetRunIKRigOp::SaveInitialGoalTransformsIntoDebugData

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RunIKRigOp.h, строка 222 · prototype

```
UE_API void FIKRetargetRunIKRigOp::SaveInitialGoalTransformsIntoDebugData(const FIKRetargetProcessor & InProcessor,const TArray<FTransform> & InTargetGlobalPose)
```

[Разбор связанной реализации](symbols-0069.md#sym-68455)

<a id="sym-69685"></a>

## FIKRetargetRunIKRigOp::SaveCurrentGoalTransformsIntoDebugData

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RunIKRigOp.h, строка 224 · prototype

```
UE_API void FIKRetargetRunIKRigOp::SaveCurrentGoalTransformsIntoDebugData()
```

[Разбор связанной реализации](symbols-0069.md#sym-68456)

<a id="sym-69686"></a>

## FIKRetargetRunIKRigOp::GetRequiredTargetChains

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RunIKRigOp.h, строка 230 · prototype

```
UE_API TArray<FName> FIKRetargetRunIKRigOp::GetRequiredTargetChains() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68457)

<a id="sym-69687"></a>

## FIKRetargetRunIKRigOp::RegenerateChainSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RunIKRigOp.h, строка 231 · prototype

```
void FIKRetargetRunIKRigOp::RegenerateChainSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68459)

<a id="sym-69688"></a>

## FIKRetargetRunIKRigOp::ResetGoalContainer

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RunIKRigOp.h, строка 235 · prototype

```
void FIKRetargetRunIKRigOp::ResetGoalContainer(const TArray<FTransform> & InTargetGlobalPose,FIKRigGoalContainer & InOutGoalContainer)
```

[Разбор связанной реализации](symbols-0069.md#sym-68458)

<a id="sym-69689"></a>

## UIKRetargetRunIKRigController::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RunIKRigOp.h, строка 255 · prototype

```
UE_API FIKRetargetRunIKRigOpSettings UIKRetargetRunIKRigController::GetSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68460)

Комментарий исходника

```
Get the current op settings as a struct.
@return FIKRetargetRunIKRigOpSettings struct with the current settings used by the op.
```

<a id="sym-69690"></a>

## UIKRetargetRunIKRigController::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/RunIKRigOp.h, строка 260 · prototype

```
UE_API void UIKRetargetRunIKRigController::SetSettings(FIKRetargetRunIKRigOpSettings InSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68461)

Комментарий исходника

```
Set the op settings. Input is a custom struct type for this op.
@param InSettings a FIKRetargetRunIKRigOpSettings struct containing all the settings to apply to this op
```

<a id="sym-69691"></a>

## FIKRetargetScaleGoalsChainSettings::FIKRetargetScaleGoalsChainSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/ScaleGoalsOp.h, строка 19 · prototype

```
FIKRetargetScaleGoalsChainSettings::FIKRetargetScaleGoalsChainSettings()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-69692"></a>

## FIKRetargetScaleGoalsChainSettings::FIKRetargetScaleGoalsChainSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/ScaleGoalsOp.h, строка 20 · function

```
FIKRetargetScaleGoalsChainSettings::FIKRetargetScaleGoalsChainSettings(const FName InTargetChainName)
```

AST · строки 20–20

```
20 Инициализирует — : TargetChainName(InTargetChainName)
20 Пустое тело функции.
```

<a id="sym-69693"></a>

## FIKRetargetScaleGoalsChainSettings::operator ==

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/ScaleGoalsOp.h, строка 21 · prototype

```
bool FIKRetargetScaleGoalsChainSettings::operator ==(const FIKRetargetScaleGoalsChainSettings & Other) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68462)

<a id="sym-69694"></a>

## FIKRetargetScaleGoalsChainSettings::GetName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/ScaleGoalsOp.h, строка 22 · function

```
FName FIKRetargetScaleGoalsChainSettings::GetName() const
```

AST · строки 22–22

```
22 Возвращает TargetChainName
```

<a id="sym-69695"></a>

## FIKRetargetScaleGoalsChainSettings::SetName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/ScaleGoalsOp.h, строка 23 · function

```
void FIKRetargetScaleGoalsChainSettings::SetName(const FName InName)
```

Выполняет присваивание TargetChainName из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–23

```
23 Записывает в TargetChainName значение InName
```

<a id="sym-69696"></a>

## FIKRetargetScaleGoalsOpSettings::GetControllerType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/ScaleGoalsOp.h, строка 58 · prototype

```
const UClass * FIKRetargetScaleGoalsOpSettings::GetControllerType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68463)

<a id="sym-69697"></a>

## FIKRetargetScaleGoalsOpSettings::CopySettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/ScaleGoalsOp.h, строка 60 · prototype

```
void FIKRetargetScaleGoalsOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

[Разбор связанной реализации](symbols-0069.md#sym-68464)

<a id="sym-69698"></a>

## FIKChainToScale::FIKChainToScale

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/ScaleGoalsOp.h, строка 65 · prototype

```
FIKChainToScale::FIKChainToScale()
```

Явное объявление · строки 65–65

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-69699"></a>

## FIKChainToScale::FIKChainToScale

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/ScaleGoalsOp.h, строка 66 · function

```
FIKChainToScale::FIKChainToScale(const FResolvedBoneChain & InTargetBoneChain,const FIKRetargetScaleGoalsChainSettings & InSettings)
```

AST · строки 66–70

```
69 Инициализирует — : TargetBoneChain(&InTargetBoneChain) , Settings(&InSettings)
70 Пустое тело функции.
```

<a id="sym-69700"></a>

## FIKChainToScale::Run

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/ScaleGoalsOp.h, строка 72 · prototype

```
void FIKChainToScale::Run(FIKRigGoalContainer & InGoalContainer,const TArray<FTransform> & InTargetGlobalPose,const FIKRetargetScaleGoalsOpSettings & InOpSettings) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68465)

<a id="sym-69701"></a>

## FIKRetargetScaleGoalsOp::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/ScaleGoalsOp.h, строка 89 · prototype

```
bool FIKRetargetScaleGoalsOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & InLog)
```

[Разбор связанной реализации](symbols-0069.md#sym-68466)

<a id="sym-69702"></a>

## FIKRetargetScaleGoalsOp::Run

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/ScaleGoalsOp.h, строка 96 · prototype

```
void FIKRetargetScaleGoalsOp::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

[Разбор связанной реализации](symbols-0069.md#sym-68467)

<a id="sym-69703"></a>

## FIKRetargetScaleGoalsOp::OnAddedToStack

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/ScaleGoalsOp.h, строка 102 · prototype

```
void FIKRetargetScaleGoalsOp::OnAddedToStack(const UIKRetargeter * InRetargetAsset,const FIKRetargetOpBase * InParentOp)
```

[Разбор связанной реализации](symbols-0069.md#sym-68472)

<a id="sym-69704"></a>

## FIKRetargetScaleGoalsOp::OnAssignIKRig

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/ScaleGoalsOp.h, строка 104 · prototype

```
void FIKRetargetScaleGoalsOp::OnAssignIKRig(const ERetargetSourceOrTarget SourceOrTarget,const UIKRigDefinition * InIKRig,const FIKRetargetOpBase * InParentOp)
```

[Разбор связанной реализации](symbols-0069.md#sym-68473)

<a id="sym-69705"></a>

## FIKRetargetScaleGoalsOp::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/ScaleGoalsOp.h, строка 106 · prototype

```
FIKRetargetOpSettingsBase * FIKRetargetScaleGoalsOp::GetSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68468)

<a id="sym-69706"></a>

## FIKRetargetScaleGoalsOp::GetSettingsType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/ScaleGoalsOp.h, строка 108 · prototype

```
const UScriptStruct * FIKRetargetScaleGoalsOp::GetSettingsType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68469)

<a id="sym-69707"></a>

## FIKRetargetScaleGoalsOp::GetType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/ScaleGoalsOp.h, строка 110 · prototype

```
const UScriptStruct * FIKRetargetScaleGoalsOp::GetType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68470)

<a id="sym-69708"></a>

## FIKRetargetScaleGoalsOp::GetParentOpType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/ScaleGoalsOp.h, строка 112 · prototype

```
const UScriptStruct * FIKRetargetScaleGoalsOp::GetParentOpType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68471)

<a id="sym-69709"></a>

## FIKRetargetScaleGoalsOp::OnTargetChainRenamed

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/ScaleGoalsOp.h, строка 114 · prototype

```
void FIKRetargetScaleGoalsOp::OnTargetChainRenamed(const FName InOldChainName,const FName InNewChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68474)

<a id="sym-69710"></a>

## FIKRetargetScaleGoalsOp::OnParentReinitPropertyEdited

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/ScaleGoalsOp.h, строка 116 · prototype

```
void FIKRetargetScaleGoalsOp::OnParentReinitPropertyEdited(const FIKRetargetOpBase & InParentOp,const FPropertyChangedEvent * InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0069.md#sym-68475)

<a id="sym-69711"></a>

## FIKRetargetScaleGoalsOp::DebugDraw

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/ScaleGoalsOp.h, строка 123 · prototype

```
void FIKRetargetScaleGoalsOp::DebugDraw(FPrimitiveDrawInterface * InPDI,const FTransform & InSourceTransform,const FTransform & InComponentTransform,const double InComponentScale,const FIKRetargetDebugDrawState & InEditorState) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68479)

<a id="sym-69712"></a>

## FIKRetargetScaleGoalsOp::ResetChainSettingsToDefault

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/ScaleGoalsOp.h, строка 129 · prototype

```
void FIKRetargetScaleGoalsOp::ResetChainSettingsToDefault(const FName & InChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68480)

<a id="sym-69713"></a>

## FIKRetargetScaleGoalsOp::AreChainSettingsAtDefault

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/ScaleGoalsOp.h, строка 130 · prototype

```
bool FIKRetargetScaleGoalsOp::AreChainSettingsAtDefault(const FName & InChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68481)

<a id="sym-69714"></a>

## FIKRetargetScaleGoalsOp::GetChainSettingsMemory

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/ScaleGoalsOp.h, строка 131 · prototype

```
uint8 * FIKRetargetScaleGoalsOp::GetChainSettingsMemory(const FName InChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68482)

<a id="sym-69715"></a>

## FIKRetargetScaleGoalsOp::RegenerateChainSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/ScaleGoalsOp.h, строка 134 · prototype

```
void FIKRetargetScaleGoalsOp::RegenerateChainSettings(const FIKRetargetOpBase * InParentOp)
```

[Разбор связанной реализации](symbols-0069.md#sym-68476)

<a id="sym-69716"></a>

## UIKRetargetScaleGoalsController::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/ScaleGoalsOp.h, строка 151 · prototype

```
FIKRetargetScaleGoalsOpSettings UIKRetargetScaleGoalsController::GetSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68477)

Комментарий исходника

```
Get the current op settings as a struct.
@return FIKRetargetScaleGoalsOpSettings struct with the current settings used by the op.
```

<a id="sym-69717"></a>

## UIKRetargetScaleGoalsController::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/ScaleGoalsOp.h, строка 156 · prototype

```
void UIKRetargetScaleGoalsController::SetSettings(FIKRetargetScaleGoalsOpSettings InSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68478)

Комментарий исходника

```
Set the op settings. Input is a custom struct type for this op.
@param InSettings a FIKRetargetScaleGoalsOpSettings struct containing all the settings to apply to this op
```

<a id="sym-69718"></a>

## FIKRetargetScaleSourceOpSettings::GetControllerType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/ScaleSourceOp.h, строка 38 · prototype

```
UE_API const UClass * FIKRetargetScaleSourceOpSettings::GetControllerType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68484)

<a id="sym-69719"></a>

## FIKRetargetScaleSourceOpSettings::CopySettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/ScaleSourceOp.h, строка 40 · prototype

```
UE_API void FIKRetargetScaleSourceOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

[Разбор связанной реализации](symbols-0069.md#sym-68485)

<a id="sym-69720"></a>

## FIKRetargetScaleSourceOpSettings::GetSkeleton

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/ScaleSourceOp.h, строка 43 · prototype

```
USkeleton * FIKRetargetScaleSourceOpSettings::GetSkeleton(const FName InPropertyName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68486)

<a id="sym-69721"></a>

## FIKRetargetScaleSourceOp::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/ScaleSourceOp.h, строка 55 · prototype

```
UE_API bool FIKRetargetScaleSourceOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & Log)
```

[Разбор связанной реализации](symbols-0069.md#sym-68487)

<a id="sym-69722"></a>

## FIKRetargetScaleSourceOp::Run

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/ScaleSourceOp.h, строка 62 · function

```
void FIKRetargetScaleSourceOp::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

Границы Ctags · строки 62–66

```
66 Пустое тело функции.
```

<a id="sym-69723"></a>

## FIKRetargetScaleSourceOp::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/ScaleSourceOp.h, строка 68 · prototype

```
UE_API FIKRetargetOpSettingsBase * FIKRetargetScaleSourceOp::GetSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68488)

<a id="sym-69724"></a>

## FIKRetargetScaleSourceOp::GetSettingsType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/ScaleSourceOp.h, строка 70 · prototype

```
UE_API const UScriptStruct * FIKRetargetScaleSourceOp::GetSettingsType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68489)

<a id="sym-69725"></a>

## FIKRetargetScaleSourceOp::GetType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/ScaleSourceOp.h, строка 72 · prototype

```
UE_API const UScriptStruct * FIKRetargetScaleSourceOp::GetType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68490)

<a id="sym-69726"></a>

## FIKRetargetScaleSourceOp::IsSingleton

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/ScaleSourceOp.h, строка 74 · function

```
bool FIKRetargetScaleSourceOp::IsSingleton() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 74–74

```
74 Возвращает true
```

<a id="sym-69727"></a>

## FIKRetargetScaleSourceOp::GetScalePivotBoneIndex

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/ScaleSourceOp.h, строка 76 · prototype

```
int32 FIKRetargetScaleSourceOp::GetScalePivotBoneIndex(const FRetargetSkeleton & InSourceSkeleton) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68491)

<a id="sym-69728"></a>

## UIKRetargetScaleSourceController::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/ScaleSourceOp.h, строка 98 · prototype

```
UE_API FIKRetargetScaleSourceOpSettings UIKRetargetScaleSourceController::GetSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68492)

Комментарий исходника

```
Get the current op settings as a struct.
@return FIKRetargetScaleSourceOpSettings struct with the current settings used by the op.
```

<a id="sym-69729"></a>

## UIKRetargetScaleSourceController::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/ScaleSourceOp.h, строка 103 · prototype

```
UE_API void UIKRetargetScaleSourceController::SetSettings(FIKRetargetScaleSourceOpSettings InSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68493)

Комментарий исходника

```
Set the op settings. Input is a custom struct type for this op.
@param InSettings a FIKRetargetScaleSourceOpSettings struct containing all the settings to apply to this op
```

<a id="sym-69730"></a>

## FRetargetSpeedPlantingSettings::FRetargetSpeedPlantingSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/SpeedPlantingOp.h, строка 20 · prototype

```
FRetargetSpeedPlantingSettings::FRetargetSpeedPlantingSettings()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-69731"></a>

## FRetargetSpeedPlantingSettings::FRetargetSpeedPlantingSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/SpeedPlantingOp.h, строка 21 · function

```
FRetargetSpeedPlantingSettings::FRetargetSpeedPlantingSettings(const FName InTargetChainName)
```

AST · строки 21–21

```
21 Инициализирует — : TargetChainName(InTargetChainName)
21 Пустое тело функции.
```

<a id="sym-69732"></a>

## FRetargetSpeedPlantingSettings::operator ==

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/SpeedPlantingOp.h, строка 36 · prototype

```
bool FRetargetSpeedPlantingSettings::operator ==(const FRetargetSpeedPlantingSettings & Other) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68494)

<a id="sym-69733"></a>

## FRetargetSpeedPlantingSettings::GetName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/SpeedPlantingOp.h, строка 37 · function

```
FName FRetargetSpeedPlantingSettings::GetName() const
```

AST · строки 37–37

```
37 Возвращает TargetChainName
```

<a id="sym-69734"></a>

## FRetargetSpeedPlantingSettings::SetName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/SpeedPlantingOp.h, строка 38 · function

```
void FRetargetSpeedPlantingSettings::SetName(const FName InName)
```

Выполняет присваивание TargetChainName из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–38

```
38 Записывает в TargetChainName значение InName
```

<a id="sym-69735"></a>

## FIKRetargetSpeedPlantingOpSettings::GetControllerType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/SpeedPlantingOp.h, строка 104 · prototype

```
UE_API const UClass * FIKRetargetSpeedPlantingOpSettings::GetControllerType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68495)

<a id="sym-69736"></a>

## FIKRetargetSpeedPlantingOpSettings::CopySettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/SpeedPlantingOp.h, строка 106 · prototype

```
UE_API void FIKRetargetSpeedPlantingOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

[Разбор связанной реализации](symbols-0069.md#sym-68496)

<a id="sym-69737"></a>

## FIKRetargetSpeedPlantingOpSettings::PostLoad

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/SpeedPlantingOp.h, строка 109 · prototype

```
void FIKRetargetSpeedPlantingOpSettings::PostLoad(const FIKRigObjectVersion::Type InVersion)
```

[Разбор связанной реализации](symbols-0069.md#sym-68497)

Комментарий исходника

```
Custom override to load old "Stiffness" as new "Strength"
```

<a id="sym-69738"></a>

## FSpeedPlantingGoalState::FSpeedPlantingGoalState

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/SpeedPlantingOp.h, строка 114 · function

```
FSpeedPlantingGoalState::FSpeedPlantingGoalState(const FName InGoalName,const FRetargetSpeedPlantingSettings * InSettings)
```

AST · строки 114–118

```
116 Инициализирует — : GoalName(InGoalName), Settings(InSettings)
118 Пустое тело функции.
```

<a id="sym-69739"></a>

## FSpeedPlantingGoalState::Update

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/SpeedPlantingOp.h, строка 120 · prototype

```
void FSpeedPlantingGoalState::Update(FIKRigGoal * IKRigGoal,const double InDeltaTime,const FIKRetargetSpeedPlantingOpSettings & InSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68498)

<a id="sym-69740"></a>

## FSpeedPlantingGoalState::Reset

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/SpeedPlantingOp.h, строка 125 · prototype

```
void FSpeedPlantingGoalState::Reset()
```

[Разбор связанной реализации](symbols-0069.md#sym-68499)

<a id="sym-69741"></a>

## FIKRetargetSpeedPlantingOp::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/SpeedPlantingOp.h, строка 151 · prototype

```
UE_API bool FIKRetargetSpeedPlantingOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & InLog)
```

[Разбор связанной реализации](symbols-0069.md#sym-68500)

<a id="sym-69742"></a>

## FIKRetargetSpeedPlantingOp::Run

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/SpeedPlantingOp.h, строка 158 · prototype

```
UE_API void FIKRetargetSpeedPlantingOp::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

[Разбор связанной реализации](symbols-0069.md#sym-68501)

<a id="sym-69743"></a>

## FIKRetargetSpeedPlantingOp::OnAddedToStack

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/SpeedPlantingOp.h, строка 164 · prototype

```
UE_API void FIKRetargetSpeedPlantingOp::OnAddedToStack(const UIKRetargeter * InRetargetAsset,const FIKRetargetOpBase * InParentOp)
```

[Разбор связанной реализации](symbols-0069.md#sym-68502)

<a id="sym-69744"></a>

## FIKRetargetSpeedPlantingOp::OnAssignIKRig

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/SpeedPlantingOp.h, строка 166 · prototype

```
UE_API void FIKRetargetSpeedPlantingOp::OnAssignIKRig(const ERetargetSourceOrTarget SourceOrTarget,const UIKRigDefinition * InIKRig,const FIKRetargetOpBase * InParentOp)
```

[Разбор связанной реализации](symbols-0069.md#sym-68503)

<a id="sym-69745"></a>

## FIKRetargetSpeedPlantingOp::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/SpeedPlantingOp.h, строка 168 · prototype

```
UE_API FIKRetargetOpSettingsBase * FIKRetargetSpeedPlantingOp::GetSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68504)

<a id="sym-69746"></a>

## FIKRetargetSpeedPlantingOp::GetSettingsType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/SpeedPlantingOp.h, строка 170 · prototype

```
UE_API const UScriptStruct * FIKRetargetSpeedPlantingOp::GetSettingsType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68505)

<a id="sym-69747"></a>

## FIKRetargetSpeedPlantingOp::GetType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/SpeedPlantingOp.h, строка 172 · prototype

```
UE_API const UScriptStruct * FIKRetargetSpeedPlantingOp::GetType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68506)

<a id="sym-69748"></a>

## FIKRetargetSpeedPlantingOp::OnPlaybackReset

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/SpeedPlantingOp.h, строка 174 · prototype

```
UE_API void FIKRetargetSpeedPlantingOp::OnPlaybackReset()
```

[Разбор связанной реализации](symbols-0069.md#sym-68510)

<a id="sym-69749"></a>

## FIKRetargetSpeedPlantingOp::AnimGraphPreUpdateMainThread

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/SpeedPlantingOp.h, строка 176 · prototype

```
UE_API void FIKRetargetSpeedPlantingOp::AnimGraphPreUpdateMainThread(USkeletalMeshComponent & SourceMeshComponent,USkeletalMeshComponent & TargetMeshComponent)
```

[Разбор связанной реализации](symbols-0069.md#sym-68511)

<a id="sym-69750"></a>

## FIKRetargetSpeedPlantingOp::AnimGraphEvaluateAnyThread

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/SpeedPlantingOp.h, строка 178 · prototype

```
UE_API void FIKRetargetSpeedPlantingOp::AnimGraphEvaluateAnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-0069.md#sym-68512)

<a id="sym-69751"></a>

## FIKRetargetSpeedPlantingOp::GetParentOpType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/SpeedPlantingOp.h, строка 180 · prototype

```
UE_API const UScriptStruct * FIKRetargetSpeedPlantingOp::GetParentOpType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68507)

<a id="sym-69752"></a>

## FIKRetargetSpeedPlantingOp::OnTargetChainRenamed

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/SpeedPlantingOp.h, строка 182 · prototype

```
UE_API void FIKRetargetSpeedPlantingOp::OnTargetChainRenamed(const FName InOldChainName,const FName InNewChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68508)

<a id="sym-69753"></a>

## FIKRetargetSpeedPlantingOp::OnParentReinitPropertyEdited

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/SpeedPlantingOp.h, строка 184 · prototype

```
UE_API void FIKRetargetSpeedPlantingOp::OnParentReinitPropertyEdited(const FIKRetargetOpBase & InParentOp,const FPropertyChangedEvent * InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0069.md#sym-68509)

<a id="sym-69754"></a>

## FIKRetargetSpeedPlantingOp::GetRequiredSpeedCurves

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/SpeedPlantingOp.h, строка 187 · prototype

```
UE_API TArray<FName> FIKRetargetSpeedPlantingOp::GetRequiredSpeedCurves() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68513)

Комментарий исходника

```
return array of names of all the speed curves referenced by this op.
```

<a id="sym-69755"></a>

## FIKRetargetSpeedPlantingOp::DebugDraw

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/SpeedPlantingOp.h, строка 194 · prototype

```
UE_API void FIKRetargetSpeedPlantingOp::DebugDraw(FPrimitiveDrawInterface * InPDI,const FTransform & InSourceTransform,const FTransform & InComponentTransform,const double InComponentScale,const FIKRetargetDebugDrawState & InEditorState) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68514)

<a id="sym-69756"></a>

## FIKRetargetSpeedPlantingOp::HasDebugDrawing

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/SpeedPlantingOp.h, строка 200 · function

```
bool FIKRetargetSpeedPlantingOp::HasDebugDrawing()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 200–200

```
200 Возвращает true
```

<a id="sym-69757"></a>

## FIKRetargetSpeedPlantingOp::GetWarningMessage

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/SpeedPlantingOp.h, строка 201 · prototype

```
UE_API FText FIKRetargetSpeedPlantingOp::GetWarningMessage() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68515)

<a id="sym-69758"></a>

## FIKRetargetSpeedPlantingOp::ResetChainSettingsToDefault

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/SpeedPlantingOp.h, строка 202 · prototype

```
UE_API void FIKRetargetSpeedPlantingOp::ResetChainSettingsToDefault(const FName & InChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68516)

<a id="sym-69759"></a>

## FIKRetargetSpeedPlantingOp::AreChainSettingsAtDefault

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/SpeedPlantingOp.h, строка 203 · prototype

```
UE_API bool FIKRetargetSpeedPlantingOp::AreChainSettingsAtDefault(const FName & InChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68517)

<a id="sym-69760"></a>

## FIKRetargetSpeedPlantingOp::GetChainSettingsMemory

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/SpeedPlantingOp.h, строка 204 · prototype

```
UE_API uint8 * FIKRetargetSpeedPlantingOp::GetChainSettingsMemory(const FName InChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68518)

<a id="sym-69761"></a>

## FIKRetargetSpeedPlantingOp::RegenerateChainSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/SpeedPlantingOp.h, строка 209 · prototype

```
void FIKRetargetSpeedPlantingOp::RegenerateChainSettings(const FIKRetargetOpBase * InParentOp)
```

[Разбор связанной реализации](symbols-0069.md#sym-68519)

<a id="sym-69762"></a>

## UIKRetargetSpeedPlantingController::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/SpeedPlantingOp.h, строка 224 · prototype

```
UE_API FIKRetargetSpeedPlantingOpSettings UIKRetargetSpeedPlantingController::GetSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68520)

Комментарий исходника

```
Get the current op settings as a struct.
@return FIKRetargetSpeedPlantingOpSettings struct with the current settings used by the op.
```

<a id="sym-69763"></a>

## UIKRetargetSpeedPlantingController::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/SpeedPlantingOp.h, строка 229 · prototype

```
UE_API void UIKRetargetSpeedPlantingController::SetSettings(FIKRetargetSpeedPlantingOpSettings InSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68521)

Комментарий исходника

```
Set the op settings. Input is a custom struct type for this op.
@param InSettings a FIKRetargetSpeedPlantingOpSettings struct containing all the settings to apply to this op
```

<a id="sym-69764"></a>

## FChainStretcher::FChainStretcher

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StretchChainOp.h, строка 18 · prototype

```
FChainStretcher::FChainStretcher(const FRetargetStretchChainSettings * InSettings,const FResolvedBoneChain & InSourceBoneChain,const FResolvedBoneChain & InTargetBoneChain)
```

[Разбор связанной реализации](symbols-0069.md#sym-68522)

<a id="sym-69765"></a>

## FChainStretcher::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StretchChainOp.h, строка 23 · prototype

```
void FChainStretcher::Initialize(const FRetargetSkeleton & InTargetSkeleton)
```

[Разбор связанной реализации](symbols-0069.md#sym-68523)

<a id="sym-69766"></a>

## FChainStretcher::StretchChain

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StretchChainOp.h, строка 25 · prototype

```
void FChainStretcher::StretchChain(const TArray<FTransform> & InSourceGlobalPose,const FRetargetSkeleton & InTargetSkeleton,TArray<FTransform> & OutTargetGlobalPose)
```

[Разбор связанной реализации](symbols-0069.md#sym-68525)

<a id="sym-69767"></a>

## FRetargetStretchChainSettings::FRetargetStretchChainSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StretchChainOp.h, строка 44 · prototype

```
FRetargetStretchChainSettings::FRetargetStretchChainSettings()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-69768"></a>

## FRetargetStretchChainSettings::FRetargetStretchChainSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StretchChainOp.h, строка 45 · function

```
FRetargetStretchChainSettings::FRetargetStretchChainSettings(FName InTargetChainName)
```

AST · строки 45–45

```
45 Инициализирует — : TargetChainName(InTargetChainName)
45 Пустое тело функции.
```

<a id="sym-69769"></a>

## FRetargetStretchChainSettings::operator ==

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StretchChainOp.h, строка 65 · prototype

```
bool FRetargetStretchChainSettings::operator ==(const FRetargetStretchChainSettings & Other) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68526)

<a id="sym-69770"></a>

## FRetargetStretchChainSettings::GetName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StretchChainOp.h, строка 66 · function

```
FName FRetargetStretchChainSettings::GetName() const
```

AST · строки 66–66

```
66 Возвращает TargetChainName
```

<a id="sym-69771"></a>

## FRetargetStretchChainSettings::SetName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StretchChainOp.h, строка 67 · function

```
void FRetargetStretchChainSettings::SetName(const FName InName)
```

Выполняет присваивание TargetChainName из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–67

```
67 Записывает в TargetChainName значение InName
```

<a id="sym-69772"></a>

## FIKRetargetStretchChainOpSettings::GetControllerType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StretchChainOp.h, строка 82 · prototype

```
const UClass * FIKRetargetStretchChainOpSettings::GetControllerType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68527)

<a id="sym-69773"></a>

## FIKRetargetStretchChainOpSettings::CopySettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StretchChainOp.h, строка 84 · prototype

```
void FIKRetargetStretchChainOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

[Разбор связанной реализации](symbols-0069.md#sym-68528)

<a id="sym-69774"></a>

## FIKRetargetStretchChainOp::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StretchChainOp.h, строка 92 · prototype

```
UE_API bool FIKRetargetStretchChainOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & InLog)
```

[Разбор связанной реализации](symbols-0069.md#sym-68529)

<a id="sym-69775"></a>

## FIKRetargetStretchChainOp::Run

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StretchChainOp.h, строка 99 · prototype

```
UE_API void FIKRetargetStretchChainOp::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

[Разбор связанной реализации](symbols-0069.md#sym-68530)

<a id="sym-69776"></a>

## FIKRetargetStretchChainOp::OnAddedToStack

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StretchChainOp.h, строка 105 · prototype

```
UE_API void FIKRetargetStretchChainOp::OnAddedToStack(const UIKRetargeter * InRetargetAsset,const FIKRetargetOpBase * InParentOp)
```

[Разбор связанной реализации](symbols-0069.md#sym-68531)

<a id="sym-69777"></a>

## FIKRetargetStretchChainOp::OnAssignIKRig

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StretchChainOp.h, строка 107 · prototype

```
UE_API void FIKRetargetStretchChainOp::OnAssignIKRig(const ERetargetSourceOrTarget SourceOrTarget,const UIKRigDefinition * InIKRig,const FIKRetargetOpBase * InParentOp)
```

[Разбор связанной реализации](symbols-0069.md#sym-68532)

<a id="sym-69778"></a>

## FIKRetargetStretchChainOp::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StretchChainOp.h, строка 109 · prototype

```
UE_API FIKRetargetOpSettingsBase * FIKRetargetStretchChainOp::GetSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68533)

<a id="sym-69779"></a>

## FIKRetargetStretchChainOp::GetSettingsType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StretchChainOp.h, строка 111 · prototype

```
UE_API const UScriptStruct * FIKRetargetStretchChainOp::GetSettingsType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68534)

<a id="sym-69780"></a>

## FIKRetargetStretchChainOp::GetType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StretchChainOp.h, строка 113 · prototype

```
UE_API const UScriptStruct * FIKRetargetStretchChainOp::GetType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68535)

<a id="sym-69781"></a>

## FIKRetargetStretchChainOp::GetCustomTargetIKRig

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StretchChainOp.h, строка 115 · prototype

```
UE_API const UIKRigDefinition * FIKRetargetStretchChainOp::GetCustomTargetIKRig() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68536)

<a id="sym-69782"></a>

## FIKRetargetStretchChainOp::GetChainMapping

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StretchChainOp.h, строка 117 · prototype

```
UE_API FRetargetChainMapping * FIKRetargetStretchChainOp::GetChainMapping()
```

[Разбор связанной реализации](symbols-0069.md#sym-68537)

<a id="sym-69783"></a>

## FIKRetargetStretchChainOp::OnTargetChainRenamed

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StretchChainOp.h, строка 119 · prototype

```
UE_API void FIKRetargetStretchChainOp::OnTargetChainRenamed(const FName InOldChainName,const FName InNewChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68538)

<a id="sym-69784"></a>

## FIKRetargetStretchChainOp::OnReinitPropertyEdited

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StretchChainOp.h, строка 121 · prototype

```
UE_API void FIKRetargetStretchChainOp::OnReinitPropertyEdited(const FPropertyChangedEvent * InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0069.md#sym-68539)

<a id="sym-69785"></a>

## FIKRetargetStretchChainOp::GetWarningMessage

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StretchChainOp.h, строка 124 · prototype

```
UE_API FText FIKRetargetStretchChainOp::GetWarningMessage() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68540)

<a id="sym-69786"></a>

## FIKRetargetStretchChainOp::ResetChainSettingsToDefault

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StretchChainOp.h, строка 125 · prototype

```
UE_API void FIKRetargetStretchChainOp::ResetChainSettingsToDefault(const FName & InChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68541)

<a id="sym-69787"></a>

## FIKRetargetStretchChainOp::AreChainSettingsAtDefault

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StretchChainOp.h, строка 126 · prototype

```
UE_API bool FIKRetargetStretchChainOp::AreChainSettingsAtDefault(const FName & InChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68542)

<a id="sym-69788"></a>

## FIKRetargetStretchChainOp::GetChainSettingsMemory

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StretchChainOp.h, строка 127 · prototype

```
UE_API uint8 * FIKRetargetStretchChainOp::GetChainSettingsMemory(const FName InChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68543)

<a id="sym-69789"></a>

## FIKRetargetStretchChainOp::ApplyIKRigs

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StretchChainOp.h, строка 139 · prototype

```
void FIKRetargetStretchChainOp::ApplyIKRigs(const UIKRigDefinition * InSourceIKRig,const UIKRigDefinition * InTargetIKRig)
```

[Разбор связанной реализации](symbols-0069.md#sym-68544)

<a id="sym-69790"></a>

## UIKRetargetStretchChainController::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StretchChainOp.h, строка 154 · prototype

```
UE_API FIKRetargetStretchChainOpSettings UIKRetargetStretchChainController::GetSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68546)

Комментарий исходника

```
Get the current op settings as a struct.
@return FIKRetargetStretchChainOpSettings struct with the current settings used by the op.
```

<a id="sym-69791"></a>

## UIKRetargetStretchChainController::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StretchChainOp.h, строка 159 · prototype

```
UE_API void UIKRetargetStretchChainController::SetSettings(FIKRetargetStretchChainOpSettings InSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68547)

Комментарий исходника

```
Set the op settings. Input is a custom struct type for this op.
@param InSettings a FIKRetargetStretchChainOpSettings struct containing all the settings to apply to this op
```

<a id="sym-69792"></a>

## FRetargetStrideWarpChainSettings::FRetargetStrideWarpChainSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StrideWarpingOp.h, строка 27 · prototype

```
FRetargetStrideWarpChainSettings::FRetargetStrideWarpChainSettings()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-69793"></a>

## FRetargetStrideWarpChainSettings::FRetargetStrideWarpChainSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StrideWarpingOp.h, строка 28 · function

```
FRetargetStrideWarpChainSettings::FRetargetStrideWarpChainSettings(const FName InTargetChainName)
```

AST · строки 28–28

```
28 Инициализирует — : TargetChainName(InTargetChainName)
28 Пустое тело функции.
```

<a id="sym-69794"></a>

## FRetargetStrideWarpChainSettings::operator ==

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StrideWarpingOp.h, строка 42 · prototype

```
UE_API bool FRetargetStrideWarpChainSettings::operator ==(const FRetargetStrideWarpChainSettings & Other) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68548)

<a id="sym-69795"></a>

## FRetargetStrideWarpChainSettings::GetName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StrideWarpingOp.h, строка 43 · function

```
FName FRetargetStrideWarpChainSettings::GetName() const
```

AST · строки 43–43

```
43 Возвращает TargetChainName
```

<a id="sym-69796"></a>

## FRetargetStrideWarpChainSettings::SetName

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StrideWarpingOp.h, строка 44 · function

```
void FRetargetStrideWarpChainSettings::SetName(const FName InName)
```

Выполняет присваивание TargetChainName из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–44

```
44 Записывает в TargetChainName значение InName
```

<a id="sym-69797"></a>

## FIKRetargetStrideWarpingOpSettings::GetControllerType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StrideWarpingOp.h, строка 104 · prototype

```
UE_API const UClass * FIKRetargetStrideWarpingOpSettings::GetControllerType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68549)

<a id="sym-69798"></a>

## FIKRetargetStrideWarpingOpSettings::CopySettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StrideWarpingOp.h, строка 106 · prototype

```
UE_API void FIKRetargetStrideWarpingOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

[Разбор связанной реализации](symbols-0069.md#sym-68550)

<a id="sym-69799"></a>

## FIKRetargetStrideWarpingOpSettings::GetAxisVector

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StrideWarpingOp.h, строка 108 · prototype

```
UE_API FVector FIKRetargetStrideWarpingOpSettings::GetAxisVector(const EBasicAxis & Axis)
```

[Разбор связанной реализации](symbols-0069.md#sym-68551)

<a id="sym-69800"></a>

## FIKRetargetStrideWarpingOpSettings::operator ==

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StrideWarpingOp.h, строка 110 · prototype

```
UE_API bool FIKRetargetStrideWarpingOpSettings::operator ==(const FIKRetargetStrideWarpingOpSettings & Other) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68552)

<a id="sym-69801"></a>

## FIKRetargetStrideWarpingOpSettings::PostLoad

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StrideWarpingOp.h, строка 115 · prototype

```
void FIKRetargetStrideWarpingOpSettings::PostLoad(const FIKRigObjectVersion::Type InVersion)
```

[Разбор связанной реализации](symbols-0069.md#sym-68553)

<a id="sym-69802"></a>

## FIKRetargetStrideWarpingOpSettings::Serialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StrideWarpingOp.h, строка 116 · prototype

```
bool FIKRetargetStrideWarpingOpSettings::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0069.md#sym-68554)

<a id="sym-69803"></a>

## FStrideWarpGoalData::FStrideWarpGoalData

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StrideWarpingOp.h, строка 127 · function

```
FStrideWarpGoalData::FStrideWarpGoalData(const FName InGoalName,const FTransform & InGlobalRefPoseOfGoalBone,const FRetargetStrideWarpChainSettings & InChainSettings)
```

AST · строки 127–133

```
130 Инициализирует — : IKRigGoalName(InGoalName), GlobalRefPoseOfGoalBone(InGlobalRefPoseOfGoalBone), Settings(&InChainSettings)
133 Пустое тело функции.
```

<a id="sym-69804"></a>

## FIKRetargetStrideWarpingOp::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StrideWarpingOp.h, строка 145 · prototype

```
UE_API bool FIKRetargetStrideWarpingOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & InLog)
```

[Разбор связанной реализации](symbols-0069.md#sym-68555)

<a id="sym-69805"></a>

## FIKRetargetStrideWarpingOp::Run

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StrideWarpingOp.h, строка 152 · prototype

```
UE_API void FIKRetargetStrideWarpingOp::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

[Разбор связанной реализации](symbols-0069.md#sym-68556)

<a id="sym-69806"></a>

## FIKRetargetStrideWarpingOp::OnAddedToStack

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StrideWarpingOp.h, строка 158 · prototype

```
UE_API void FIKRetargetStrideWarpingOp::OnAddedToStack(const UIKRetargeter * InRetargetAsset,const FIKRetargetOpBase * InParentOp)
```

[Разбор связанной реализации](symbols-0069.md#sym-68558)

<a id="sym-69807"></a>

## FIKRetargetStrideWarpingOp::OnAssignIKRig

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StrideWarpingOp.h, строка 160 · prototype

```
UE_API void FIKRetargetStrideWarpingOp::OnAssignIKRig(const ERetargetSourceOrTarget SourceOrTarget,const UIKRigDefinition * InIKRig,const FIKRetargetOpBase * InParentOp)
```

[Разбор связанной реализации](symbols-0069.md#sym-68559)

<a id="sym-69808"></a>

## FIKRetargetStrideWarpingOp::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StrideWarpingOp.h, строка 162 · prototype

```
UE_API FIKRetargetOpSettingsBase * FIKRetargetStrideWarpingOp::GetSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68560)

<a id="sym-69809"></a>

## FIKRetargetStrideWarpingOp::GetSettingsType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StrideWarpingOp.h, строка 164 · prototype

```
UE_API const UScriptStruct * FIKRetargetStrideWarpingOp::GetSettingsType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68561)

<a id="sym-69810"></a>

## FIKRetargetStrideWarpingOp::GetType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StrideWarpingOp.h, строка 166 · prototype

```
UE_API const UScriptStruct * FIKRetargetStrideWarpingOp::GetType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68562)

<a id="sym-69811"></a>

## FIKRetargetStrideWarpingOp::GetParentOpType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StrideWarpingOp.h, строка 168 · prototype

```
UE_API const UScriptStruct * FIKRetargetStrideWarpingOp::GetParentOpType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68563)

<a id="sym-69812"></a>

## FIKRetargetStrideWarpingOp::OnTargetChainRenamed

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StrideWarpingOp.h, строка 170 · prototype

```
UE_API void FIKRetargetStrideWarpingOp::OnTargetChainRenamed(const FName InOldChainName,const FName InNewChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68564)

<a id="sym-69813"></a>

## FIKRetargetStrideWarpingOp::OnParentReinitPropertyEdited

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StrideWarpingOp.h, строка 172 · prototype

```
UE_API void FIKRetargetStrideWarpingOp::OnParentReinitPropertyEdited(const FIKRetargetOpBase & InParentOp,const FPropertyChangedEvent * InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0069.md#sym-68565)

<a id="sym-69814"></a>

## FIKRetargetStrideWarpingOp::DebugDraw

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StrideWarpingOp.h, строка 179 · prototype

```
UE_API void FIKRetargetStrideWarpingOp::DebugDraw(FPrimitiveDrawInterface * InPDI,const FTransform & InSourceTransform,const FTransform & InComponentTransform,const double InComponentScale,const FIKRetargetDebugDrawState & InEditorState) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68566)

<a id="sym-69815"></a>

## FIKRetargetStrideWarpingOp::HasDebugDrawing

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StrideWarpingOp.h, строка 186 · function

```
bool FIKRetargetStrideWarpingOp::HasDebugDrawing()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 186–186

```
186 Возвращает true
```

<a id="sym-69816"></a>

## FIKRetargetStrideWarpingOp::ResetChainSettingsToDefault

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StrideWarpingOp.h, строка 191 · prototype

```
UE_API void FIKRetargetStrideWarpingOp::ResetChainSettingsToDefault(const FName & InChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68567)

<a id="sym-69817"></a>

## FIKRetargetStrideWarpingOp::AreChainSettingsAtDefault

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StrideWarpingOp.h, строка 192 · prototype

```
UE_API bool FIKRetargetStrideWarpingOp::AreChainSettingsAtDefault(const FName & InChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68568)

<a id="sym-69818"></a>

## FIKRetargetStrideWarpingOp::GetChainSettingsMemory

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StrideWarpingOp.h, строка 193 · prototype

```
UE_API uint8 * FIKRetargetStrideWarpingOp::GetChainSettingsMemory(const FName InChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68569)

<a id="sym-69819"></a>

## FIKRetargetStrideWarpingOp::RegenerateChainSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StrideWarpingOp.h, строка 196 · prototype

```
UE_API void FIKRetargetStrideWarpingOp::RegenerateChainSettings(const FIKRetargetOpBase * InParentOp)
```

[Разбор связанной реализации](symbols-0069.md#sym-68570)

<a id="sym-69820"></a>

## UIKRetargetStrideWarpingController::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StrideWarpingOp.h, строка 213 · prototype

```
UE_API FIKRetargetStrideWarpingOpSettings UIKRetargetStrideWarpingController::GetSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68572)

Комментарий исходника

```
Get the current op settings as a struct.
@return FIKRetargetStrideWarpingOpSettings struct with the current settings used by the op.
```

<a id="sym-69821"></a>

## UIKRetargetStrideWarpingController::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/StrideWarpingOp.h, строка 218 · prototype

```
UE_API void UIKRetargetStrideWarpingController::SetSettings(FIKRetargetStrideWarpingOpSettings InSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68573)

Комментарий исходника

```
Set the solver settings. Input is a custom struct type for this solver.
@param InSettings a FIKRetargetStrideWarpingOpSettings struct containing all the settings to apply to this op
```

<a id="sym-69822"></a>

## FIKRetargetWeaponGoalsOpSettings::FIKRetargetWeaponGoalsOpSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/WeaponGoalsOp.h, строка 18 · prototype

```
FIKRetargetWeaponGoalsOpSettings::FIKRetargetWeaponGoalsOpSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68574)

<a id="sym-69823"></a>

## FIKRetargetWeaponGoalsOpSettings::GetControllerType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/WeaponGoalsOp.h, строка 98 · prototype

```
const UClass * FIKRetargetWeaponGoalsOpSettings::GetControllerType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68575)

<a id="sym-69824"></a>

## FIKRetargetWeaponGoalsOpSettings::CopySettingsAtRuntime

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/WeaponGoalsOp.h, строка 100 · prototype

```
void FIKRetargetWeaponGoalsOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

[Разбор связанной реализации](symbols-0069.md#sym-68576)

<a id="sym-69825"></a>

## FIKRetargetWeaponGoalOp::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/WeaponGoalsOp.h, строка 124 · prototype

```
UE_API bool FIKRetargetWeaponGoalOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & InLog)
```

[Разбор связанной реализации](symbols-0069.md#sym-68577)

<a id="sym-69826"></a>

## FIKRetargetWeaponGoalOp::Run

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/WeaponGoalsOp.h, строка 131 · prototype

```
UE_API void FIKRetargetWeaponGoalOp::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

[Разбор связанной реализации](symbols-0069.md#sym-68578)

<a id="sym-69827"></a>

## FIKRetargetWeaponGoalOp::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/WeaponGoalsOp.h, строка 137 · prototype

```
UE_API FIKRetargetOpSettingsBase * FIKRetargetWeaponGoalOp::GetSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68580)

<a id="sym-69828"></a>

## FIKRetargetWeaponGoalOp::GetSettingsType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/WeaponGoalsOp.h, строка 139 · prototype

```
UE_API const UScriptStruct * FIKRetargetWeaponGoalOp::GetSettingsType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68581)

<a id="sym-69829"></a>

## FIKRetargetWeaponGoalOp::GetType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/WeaponGoalsOp.h, строка 141 · prototype

```
UE_API const UScriptStruct * FIKRetargetWeaponGoalOp::GetType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68582)

<a id="sym-69830"></a>

## FIKRetargetWeaponGoalOp::GetParentOpType

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/WeaponGoalsOp.h, строка 143 · prototype

```
UE_API const UScriptStruct * FIKRetargetWeaponGoalOp::GetParentOpType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68583)

<a id="sym-69831"></a>

## UIKRetargetWeaponGoalsOpController::GetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/WeaponGoalsOp.h, строка 164 · prototype

```
UE_API FIKRetargetWeaponGoalsOpSettings UIKRetargetWeaponGoalsOpController::GetSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68584)

Комментарий исходника

```
Get the current op settings as a struct.
@return FIKRetargetWeaponGoalsOpSettings struct with the current settings used by the op.
```

<a id="sym-69832"></a>

## UIKRetargetWeaponGoalsOpController::SetSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Retargeter/RetargetOps/WeaponGoalsOp.h, строка 169 · prototype

```
UE_API void UIKRetargetWeaponGoalsOpController::SetSettings(FIKRetargetWeaponGoalsOpSettings InSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68585)

Комментарий исходника

```
Set the op settings. Input is a custom struct type for this op.
@param InSettings a FIKRetargetWeaponGoalsOpSettings struct containing all the settings to apply to this op
```

<a id="sym-69833"></a>

## FIKRigGoal::FIKRigGoal

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDataTypes.h, строка 100 · prototype

```
FIKRigGoal::FIKRigGoal()
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-69834"></a>

## FIKRigGoal::FIKRigGoal

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDataTypes.h, строка 102 · function

```
FIKRigGoal::FIKRigGoal(const FName & InGoalName,const FName & InBoneName)
```

AST · строки 102–102

```
102 Инициализирует — : Name(InGoalName), BoneName(InBoneName)
102 Пустое тело функции.
```

<a id="sym-69835"></a>

## FIKRigGoal::FIKRigGoal

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDataTypes.h, строка 104 · function

```
FIKRigGoal::FIKRigGoal(const FName & InName,const FName & InBoneName,const FVector & InPosition,const FQuat & InRotation,const float InPositionAlpha,const float InRotationAlpha,EIKRigGoalSpace InPositionSpace,EIKRigGoalSpace InRotationSpace,bool bInEnabled)
```

AST · строки 104–124

```
114 Инициализирует — : Name(InName), BoneName(InBoneName), Position(InPosition), Rotation(InRotation.Rotator()), PositionAlpha(InPositionAlpha), RotationAlpha(InRotationAlpha), PositionSpace(InPositionSpace), RotationSpace(InRotationSpace), FinalBlendedPosition(InPosition), FinalBlendedRotation(InRotation), bEnabled(bInEnabled)
124 Пустое тело функции.
```

<a id="sym-69836"></a>

## FIKRigGoal::FIKRigGoal

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDataTypes.h, строка 126 · function

```
FIKRigGoal::FIKRigGoal(const UIKRigEffectorGoal * InGoal)
```

AST · строки 126–136

```
127 Инициализирует — : Name(InGoal->GoalName), BoneName(InGoal->BoneName), Position(InGoal->CurrentTransform.GetTranslation()), Rotation(InGoal->CurrentTransform.Rotator()), PositionAlpha(InGoal->PositionAlpha), RotationAlpha(InGoal->RotationAlpha), PositionSpace(EIKRigGoalSpace::Component), RotationSpace(EIKRigGoalSpace::Component), FinalBlendedPosition(ForceInitToZero), FinalBlendedRotation(FQuat::Identity)
136 Пустое тело функции.
```

<a id="sym-69837"></a>

## FIKRigGoal::ToString

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDataTypes.h, строка 138 · function

```
FString FIKRigGoal::ToString() const
```

AST · строки 138–142

```
140 Возвращает FString::Printf(TEXT("Name=%s, Pos=(%s, Alpha=%3.3f), Rot=(%s, Alpha=%3.3f)"), *Name.ToString(), *FinalBlendedPosition.ToString(), PositionAlpha, *FinalBlendedRotation.ToString(), RotationAlpha)
```

<a id="sym-69838"></a>

## GetTypeHash

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDataTypes.h, строка 145 · function

```
uint32 GetTypeHash(FIKRigGoal ObjectRef)
```

Возвращает результат GetTypeHash с аргументами ObjectRef.Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–145

```
145 Возвращает GetTypeHash(ObjectRef.Name)
```

<a id="sym-69839"></a>

## FIKRigGoalContainer::SetIKGoal

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDataTypes.h, строка 156 · prototype

```
UE_API void FIKRigGoalContainer::SetIKGoal(const FIKRigGoal & InGoal)
```

[Разбор связанной реализации](symbols-0069.md#sym-68586)

Комментарий исходника

```
Set an IK goal to go to a specific location and rotation (in the specified space) blended by alpha.
Will ADD the goal if none exist with the input name.
```

<a id="sym-69840"></a>

## FIKRigGoalContainer::SetIKGoal

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDataTypes.h, строка 160 · prototype

```
UE_API void FIKRigGoalContainer::SetIKGoal(const UIKRigEffectorGoal * InEffectorGoal)
```

[Разбор связанной реализации](symbols-0069.md#sym-68587)

Комментарий исходника

```
Set an IK goal to go to a specific location and rotation (in the specified space) blended by alpha.
Will ADD the goal if none exist with the input name.
```

<a id="sym-69841"></a>

## FIKRigGoalContainer::FindGoalByName

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDataTypes.h, строка 163 · prototype

```
UE_API const FIKRigGoal * FIKRigGoalContainer::FindGoalByName(const FName & GoalName) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68588)

Комментарий исходника

```
Get an IK goal with the given name. Returns nullptr if no Goal is found in the container with the name.
```

<a id="sym-69842"></a>

## FIKRigGoalContainer::FindGoalByName

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDataTypes.h, строка 166 · prototype

```
UE_API FIKRigGoal * FIKRigGoalContainer::FindGoalByName(const FName & GoalName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68590)

Комментарий исходника

```
Get an IK goal with the given name. Returns nullptr if no Goal is found in the container with the name.
```

<a id="sym-69843"></a>

## FIKRigGoalContainer::Empty

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDataTypes.h, строка 169 · function

```
void FIKRigGoalContainer::Empty()
```

AST · строки 169–169

```
169 Вызывает Goals.Empty()
169 Записывает в bRigNeedsInitialized значение true
```

<a id="sym-69844"></a>

## FIKRigGoalContainer::IsEmpty

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDataTypes.h, строка 172 · function

```
bool FIKRigGoalContainer::IsEmpty() const
```

AST · строки 172–172

```
172 Возвращает Goals.Num() <= 0
```

<a id="sym-69845"></a>

## FIKRigGoalContainer::NeedsInitialized

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDataTypes.h, строка 175 · function

```
bool FIKRigGoalContainer::NeedsInitialized() const
```

AST · строки 175–175

```
175 Возвращает bRigNeedsInitialized
```

<a id="sym-69846"></a>

## FIKRigGoalContainer::GetGoalArray

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDataTypes.h, строка 178 · function

```
const TArray<FIKRigGoal> & FIKRigGoalContainer::GetGoalArray() const
```

Границы Ctags · строки 178–178

```
178 Возвращает Goals
```

<a id="sym-69847"></a>

## FIKRigGoalContainer::GetGoalArray

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDataTypes.h, строка 179 · function

```
TArray<FIKRigGoal> & FIKRigGoalContainer::GetGoalArray()
```

Границы Ctags · строки 179–179

```
179 Возвращает Goals
```

<a id="sym-69848"></a>

## FIKRigGoalContainer::FillWithGoalArray

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDataTypes.h, строка 182 · prototype

```
UE_API const void FIKRigGoalContainer::FillWithGoalArray(const TArray<UIKRigEffectorGoal * > & InGoals)
```

[Разбор связанной реализации](symbols-0069.md#sym-68592)

Комментарий исходника

```
Fill this contain with all the goals in the input array
```

<a id="sym-69849"></a>

## FIKRigGoalContainer::FindGoalWriteable

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDataTypes.h, строка 191 · prototype

```
UE_API FIKRigGoal * FIKRigGoalContainer::FindGoalWriteable(const FName & GoalName) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68593)

<a id="sym-69850"></a>

## UIKRigEffectorGoal::operator ==

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDefinition.h, строка 70 · function

```
bool UIKRigEffectorGoal::operator ==(const UIKRigEffectorGoal & Other) const
```

Результат определяет оператор == для левого операнда GoalName и правого операнда Other.GoalName.

AST · строки 70–70

```
70 Возвращает GoalName == Other.GoalName
```

<a id="sym-69851"></a>

## UIKRigEffectorGoal::PostLoad

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDefinition.h, строка 97 · function

```
void UIKRigEffectorGoal::PostLoad()
```

AST · строки 97–101

```
99 Вызывает Super::PostLoad()
100 Вызывает SetFlags(RF_Transactional)
```

<a id="sym-69852"></a>

## UIKRigEffectorGoal::GetNumericValue

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDefinition.h, строка 107 · prototype

```
TOptional<FTransform::FReal> UIKRigEffectorGoal::GetNumericValue(ESlateTransformComponent::Type Component,ESlateRotationRepresentation::Type Representation,ESlateTransformSubComponent::Type SubComponent,EIKRigTransformType::Type TransformType) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68595)

<a id="sym-69853"></a>

## UIKRigEffectorGoal::PrepareNumericValueChanged

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDefinition.h, строка 114 · prototype

```
TTuple<FTransform,FTransform> UIKRigEffectorGoal::PrepareNumericValueChanged(ESlateTransformComponent::Type Component,ESlateRotationRepresentation::Type Representation,ESlateTransformSubComponent::Type SubComponent,FTransform::FReal Value,EIKRigTransformType::Type TransformType) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68596)

<a id="sym-69854"></a>

## UIKRigEffectorGoal::SetTransform

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDefinition.h, строка 122 · prototype

```
void UIKRigEffectorGoal::SetTransform(const FTransform & InTransform,EIKRigTransformType::Type InTransformType)
```

[Разбор связанной реализации](symbols-0069.md#sym-68597)

<a id="sym-69855"></a>

## UIKRigEffectorGoal::OnCopyToClipboard

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDefinition.h, строка 124 · prototype

```
void UIKRigEffectorGoal::OnCopyToClipboard(ESlateTransformComponent::Type Component,EIKRigTransformType::Type TransformType) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68602)

<a id="sym-69856"></a>

## UIKRigEffectorGoal::OnPasteFromClipboard

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDefinition.h, строка 125 · prototype

```
void UIKRigEffectorGoal::OnPasteFromClipboard(ESlateTransformComponent::Type Component,EIKRigTransformType::Type TransformType)
```

[Разбор связанной реализации](symbols-0069.md#sym-68603)

<a id="sym-69857"></a>

## UIKRigEffectorGoal::TransformDiffersFromDefault

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDefinition.h, строка 127 · prototype

```
bool UIKRigEffectorGoal::TransformDiffersFromDefault(ESlateTransformComponent::Type Component,TSharedPtr<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68604)

<a id="sym-69858"></a>

## UIKRigEffectorGoal::ResetTransformToDefault

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDefinition.h, строка 128 · prototype

```
void UIKRigEffectorGoal::ResetTransformToDefault(ESlateTransformComponent::Type Component,TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-0069.md#sym-68605)

<a id="sym-69859"></a>

## FBoneChain::FBoneChain

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDefinition.h, строка 138 · prototype

```
FBoneChain::FBoneChain()
```

Явное объявление · строки 138–138

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-69860"></a>

## FBoneChain::FBoneChain

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDefinition.h, строка 140 · function

```
FBoneChain::FBoneChain(FName InName,const FName InStartBone,const FName InEndBone,const FName InGoalName=NAME_None)
```

AST · строки 140–149

```
145 Инициализирует — : ChainName(InName) , StartBone(InStartBone) , EndBone(InEndBone) , IKGoalName(InGoalName)
149 Пустое тело функции.
```

<a id="sym-69861"></a>

## FRetargetDefinition::AddBoneChain

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDefinition.h, строка 181 · prototype

```
void FRetargetDefinition::AddBoneChain(const FName & ChainName,const FName & StartBone,const FName & EndBone,const FName & GoalName=NAME_None)
```

[Разбор связанной реализации](symbols-0069.md#sym-68606)

Комментарий исходника

```
add a bone chain from start bone to end bone and store it in this retarget definition
```

<a id="sym-69862"></a>

## FRetargetDefinition::GetEditableBoneChainByName

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDefinition.h, строка 187 · prototype

```
FBoneChain * FRetargetDefinition::GetEditableBoneChainByName(FName ChainName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68607)

<a id="sym-69863"></a>

## FRetargetDefinition::Serialize

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDefinition.h, строка 190 · prototype

```
bool FRetargetDefinition::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0069.md#sym-68608)

Комментарий исходника

```
post load patch old data
```

<a id="sym-69864"></a>

## FRetargetDefinition::PostSerialize

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDefinition.h, строка 191 · prototype

```
void FRetargetDefinition::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0069.md#sym-68609)

<a id="sym-69865"></a>

## UIKRigDefinition::GetSkeleton

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDefinition.h, строка 219 · function

```
const FIKRigSkeleton & UIKRigDefinition::GetSkeleton() const
```

Границы Ctags · строки 219–219

```
219 Возвращает Skeleton
```

<a id="sym-69866"></a>

## UIKRigDefinition::GetGoalArray

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDefinition.h, строка 222 · function

```
const TArray<UIKRigEffectorGoal * > & UIKRigDefinition::GetGoalArray() const
```

Границы Ctags · строки 222–222

```
222 Возвращает Goals
```

<a id="sym-69867"></a>

## UIKRigDefinition::GetSolverStructs

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDefinition.h, строка 225 · prototype

```
const TArray<FInstancedStruct> & UIKRigDefinition::GetSolverStructs() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68616)

Комментарий исходника

```
runtime, read-only access to array of Solvers structs, all modifications must go through UIKRigController
```

<a id="sym-69868"></a>

## UIKRigDefinition::GetRetargetChains

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDefinition.h, строка 228 · function

```
const TArray<FBoneChain> & UIKRigDefinition::GetRetargetChains() const
```

Границы Ctags · строки 228–228

```
228 Возвращает RetargetDefinition.BoneChains
```

<a id="sym-69869"></a>

## UIKRigDefinition::GetPelvis

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDefinition.h, строка 231 · function

```
const FName & UIKRigDefinition::GetPelvis() const
```

Границы Ctags · строки 231–231

```
231 Возвращает RetargetDefinition.PelvisBone
```

<a id="sym-69870"></a>

## UIKRigDefinition::GetRoot

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDefinition.h, строка 234 · function

```
const FName & UIKRigDefinition::GetRoot() const
```

Границы Ctags · строки 234–234

```
234 Возвращает RetargetDefinition.RootBone
```

<a id="sym-69871"></a>

## UIKRigDefinition::GetRetargetChainByName

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDefinition.h, строка 237 · prototype

```
const FBoneChain * UIKRigDefinition::GetRetargetChainByName(FName ChainName) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68617)

Комментарий исходника

```
runtime, read-only access to read a bone chain, all modifications must go through UIKRigController
```

<a id="sym-69872"></a>

## UIKRigDefinition::GetRetargetChainNames

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDefinition.h, строка 240 · prototype

```
TArray<FName> UIKRigDefinition::GetRetargetChainNames() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68618)

Комментарий исходника

```
get a list of the retarget chains contained in this IK Rig
```

<a id="sym-69873"></a>

## UIKRigDefinition::PostDuplicate

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDefinition.h, строка 243 · prototype

```
void UIKRigDefinition::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0069.md#sym-68610)

Комментарий исходника

```
UObject
```

<a id="sym-69874"></a>

## UIKRigDefinition::Serialize

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDefinition.h, строка 244 · prototype

```
void UIKRigDefinition::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0069.md#sym-68611)

<a id="sym-69875"></a>

## UIKRigDefinition::PostLoad

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDefinition.h, строка 245 · prototype

```
void UIKRigDefinition::PostLoad()
```

[Разбор связанной реализации](symbols-0069.md#sym-68612)

<a id="sym-69876"></a>

## UIKRigDefinition::SetPreviewMesh

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDefinition.h, строка 249 · prototype

```
void UIKRigDefinition::SetPreviewMesh(USkeletalMesh * PreviewMesh,bool bMarkAsDirty=true)
```

[Разбор связанной реализации](symbols-0069.md#sym-68619)

Комментарий исходника

```
IInterface_PreviewMeshProvider interface
```

<a id="sym-69877"></a>

## UIKRigDefinition::GetPreviewMesh

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDefinition.h, строка 250 · prototype

```
USkeletalMesh * UIKRigDefinition::GetPreviewMesh() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68620)

<a id="sym-69878"></a>

## UIKRigDefinition::GetPreviewMeshPropertyName

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigDefinition.h, строка 255 · prototype

```
const FName UIKRigDefinition::GetPreviewMeshPropertyName()
```

[Разбор связанной реализации](symbols-0069.md#sym-68594)

Комментарий исходника

```
Get name of Preview Mesh property
```

<a id="sym-69879"></a>

## FIKRigProcessor::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigProcessor.h, строка 48 · prototype

```
UE_API void FIKRigProcessor::Initialize(const UIKRigDefinition * InRigAsset,const USkeletalMesh * InSkeletalMesh,const FIKRigGoalContainer & InOptionalGoals)
```

[Разбор связанной реализации](symbols-0069.md#sym-68621)

Комментарий исходника

```
setup a new processor to run the given IKRig asset
 NOTE!! this function creates new UObjects and consequently MUST be called from the main thread!!
 @param InRigAsset - the IK Rig defining the collection of solvers to execute and all the rig settings
 @param SkeletalMesh - the skeletal mesh you want to solve the IK on
 @param GoalContainer - an optional list of goals to initialize with, if empty it will use the goals from the IK Rig asset
```

<a id="sym-69880"></a>

## FIKRigProcessor::SetInputPoseGlobal

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigProcessor.h, строка 60 · prototype

```
UE_API void FIKRigProcessor::SetInputPoseGlobal(const TArray<FTransform> & InGlobalBoneTransforms)
```

[Разбор связанной реализации](symbols-0069.md#sym-68623)

Комментарий исходника

```
Set all bone transforms in global space. This is the pose the IK solve will start from
```

<a id="sym-69881"></a>

## FIKRigProcessor::SetInputBoneGlobal

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigProcessor.h, строка 63 · prototype

```
UE_API void FIKRigProcessor::SetInputBoneGlobal(const int32 & InBoneIndex,const FTransform & InGlobalBoneTransform)
```

[Разбор связанной реализации](symbols-0069.md#sym-68624)

Комментарий исходника

```
Set input pose bone transforms individually
```

<a id="sym-69882"></a>

## FIKRigProcessor::SetInputPoseToRefPose

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigProcessor.h, строка 66 · prototype

```
UE_API void FIKRigProcessor::SetInputPoseToRefPose()
```

[Разбор связанной реализации](symbols-0069.md#sym-68625)

Комментарий исходника

```
Optionally can be called before Solve() to use the reference pose as start pose
```

<a id="sym-69883"></a>

## FIKRigProcessor::ApplyGoalsFromOtherContainer

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigProcessor.h, строка 69 · prototype

```
UE_API void FIKRigProcessor::ApplyGoalsFromOtherContainer(const FIKRigGoalContainer & InGoalContainer)
```

[Разбор связанной реализации](symbols-0069.md#sym-68626)

Комментарий исходника

```
Assign an entire container of goals to the rig.
```

<a id="sym-69884"></a>

## FIKRigProcessor::SetIKGoal

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigProcessor.h, строка 72 · prototype

```
UE_API void FIKRigProcessor::SetIKGoal(const FIKRigGoal & Goal)
```

[Разбор связанной реализации](symbols-0069.md#sym-68627)

Комментарий исходника

```
Set a named IK goal to go to a specific location, rotation and space, blended by separate position/rotation alpha (0-1)
```

<a id="sym-69885"></a>

## FIKRigProcessor::SetIKGoal

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigProcessor.h, строка 75 · prototype

```
UE_API void FIKRigProcessor::SetIKGoal(const UIKRigEffectorGoal * Goal)
```

[Разбор связанной реализации](symbols-0069.md#sym-68628)

Комментарий исходника

```
Set a named IK goal to go to a specific location, rotation and space, blended by separate position/rotation alpha (0-1)
```

<a id="sym-69886"></a>

## FIKRigProcessor::Solve

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigProcessor.h, строка 79 · prototype

```
UE_API void FIKRigProcessor::Solve(const FTransform & WorldToComponent=FTransform::Identity)
```

[Разбор связанной реализации](symbols-0069.md#sym-68629)

Комментарий исходника

```
Run entire stack of solvers.
If any Goals were supplied in World Space, a valid WorldToComponent transform must be provided.
```

<a id="sym-69887"></a>

## FIKRigProcessor::GetOutputPoseGlobal

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigProcessor.h, строка 82 · prototype

```
UE_API void FIKRigProcessor::GetOutputPoseGlobal(TArray<FTransform> & OutputPoseGlobal) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68630)

Комментарий исходника

```
Get the results after calling Solve()
```

<a id="sym-69888"></a>

## FIKRigProcessor::Reset

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigProcessor.h, строка 85 · prototype

```
UE_API void FIKRigProcessor::Reset()
```

[Разбор связанной реализации](symbols-0069.md#sym-68631)

Комментарий исходника

```
Reset all internal data structures. Will require re-initialization before solving again.
```

<a id="sym-69889"></a>

## FIKRigProcessor::GetGoalContainer

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigProcessor.h, строка 92 · prototype

```
UE_API const FIKRigGoalContainer & FIKRigProcessor::GetGoalContainer() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68635)

Комментарий исходника

```
Get access to the internal goal data (read only)
```

<a id="sym-69890"></a>

## FIKRigProcessor::GetGoalContainer

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigProcessor.h, строка 93 · prototype

```
UE_API FIKRigGoalContainer & FIKRigProcessor::GetGoalContainer()
```

[Разбор связанной реализации](symbols-0069.md#sym-68636)

<a id="sym-69891"></a>

## FIKRigProcessor::GetGoalBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigProcessor.h, строка 95 · prototype

```
UE_API const FGoalBone * FIKRigProcessor::GetGoalBone(const FName & GoalName) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68637)

Комментарий исходника

```
Get the bone associated with a goal
```

<a id="sym-69892"></a>

## FIKRigProcessor::GetSkeletonWriteable

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigProcessor.h, строка 98 · prototype

```
UE_API FIKRigSkeleton & FIKRigProcessor::GetSkeletonWriteable()
```

[Разбор связанной реализации](symbols-0069.md#sym-68638)

Комментарий исходника

```
Get read/write access to the internal skeleton data
```

<a id="sym-69893"></a>

## FIKRigProcessor::GetSkeleton

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigProcessor.h, строка 100 · prototype

```
UE_API const FIKRigSkeleton & FIKRigProcessor::GetSkeleton() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68639)

Комментарий исходника

```
Get read-only access to the internal skeleton data
```

<a id="sym-69894"></a>

## FIKRigProcessor::IsIKRigCompatibleWithSkeleton

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigProcessor.h, строка 103 · prototype

```
UE_API bool FIKRigProcessor::IsIKRigCompatibleWithSkeleton(const UIKRigDefinition * InRigAsset,const FIKRigInputSkeleton & InputSkeleton,const FIKRigLogger * Log)
```

[Разбор связанной реализации](symbols-0069.md#sym-68622)

Комментарий исходника

```
Used to determine if the IK Rig asset is compatible with a given skeleton.
```

<a id="sym-69895"></a>

## FIKRigProcessor::IsInitialized

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigProcessor.h, строка 109 · function

```
bool FIKRigProcessor::IsInitialized() const
```

AST · строки 109–109

```
109 Возвращает bInitialized
```

<a id="sym-69896"></a>

## FIKRigProcessor::SetNeedsInitialized

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigProcessor.h, строка 112 · prototype

```
UE_API void FIKRigProcessor::SetNeedsInitialized()
```

[Разбор связанной реализации](symbols-0069.md#sym-68632)

Комментарий исходника

```
force the processor to reinitialize
```

<a id="sym-69897"></a>

## FIKRigProcessor::GetSolver

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigProcessor.h, строка 115 · prototype

```
UE_API const FIKRigSolverBase * FIKRigProcessor::GetSolver(const int32 InSolverIndex) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68633)

Комментарий исходника

```
Get read-only access to a currently running solver
```

<a id="sym-69898"></a>

## FIKRigProcessor::CopyAllSettingsFromAsset

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigProcessor.h, строка 119 · prototype

```
UE_API void FIKRigProcessor::CopyAllSettingsFromAsset(const UIKRigDefinition * SourceAsset)
```

[Разбор связанной реализации](symbols-0069.md#sym-68634)

Комментарий исходника

```
Used to propagate setting values from the source asset at runtime (settings that do not require re-initialization)
This allows the user to edit their IK Rig asset and see the effects in PIE.
```

<a id="sym-69899"></a>

## FIKRigProcessor::ResolveFinalGoalTransforms

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigProcessor.h, строка 127 · prototype

```
UE_API void FIKRigProcessor::ResolveFinalGoalTransforms(const FTransform & WorldToComponent)
```

[Разбор связанной реализации](symbols-0069.md#sym-68640)

Комментарий исходника

```
Update the final pos/rot of all the goals based on their alpha values and their space settings.
```

<a id="sym-69900"></a>

## UIKRigProcessor::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigProcessor.h, строка 166 · function

```
void UIKRigProcessor::Initialize(const UIKRigDefinition * InRigAsset,const USkeletalMesh * SkeletalMesh,const TArray<FName> & ExcludedGoals=TArray<FName> ())
```

AST · строки 166–169

```
168 Вызывает Processor.Initialize(InRigAsset, SkeletalMesh, FIKRigGoalContainer())
```

<a id="sym-69901"></a>

## UIKRigProcessor::SetInputPoseGlobal

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigProcessor.h, строка 170 · function

```
void UIKRigProcessor::SetInputPoseGlobal(const TArray<FTransform> & InGlobalBoneTransforms)
```

Передаёт управление Processor.SetInputPoseGlobal с аргументами InGlobalBoneTransforms. Сам вызов записан как отдельная инструкция.

AST · строки 170–173

```
172 Вызывает Processor.SetInputPoseGlobal(InGlobalBoneTransforms)
```

<a id="sym-69902"></a>

## UIKRigProcessor::SetInputPoseToRefPose

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigProcessor.h, строка 174 · function

```
void UIKRigProcessor::SetInputPoseToRefPose()
```

Передаёт управление Processor.SetInputPoseToRefPose без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает Processor.SetInputPoseToRefPose()
```

<a id="sym-69903"></a>

## UIKRigProcessor::SetIKGoal

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigProcessor.h, строка 178 · function

```
void UIKRigProcessor::SetIKGoal(const FIKRigGoal & Goal)
```

Передаёт управление Processor.SetIKGoal с аргументами Goal. Сам вызов записан как отдельная инструкция.

AST · строки 178–181

```
180 Вызывает Processor.SetIKGoal(Goal)
```

<a id="sym-69904"></a>

## UIKRigProcessor::SetIKGoal

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigProcessor.h, строка 182 · function

```
void UIKRigProcessor::SetIKGoal(const UIKRigEffectorGoal * Goal)
```

Передаёт управление Processor.SetIKGoal с аргументами Goal. Сам вызов записан как отдельная инструкция.

AST · строки 182–185

```
184 Вызывает Processor.SetIKGoal(Goal)
```

<a id="sym-69905"></a>

## UIKRigProcessor::Solve

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigProcessor.h, строка 186 · function

```
void UIKRigProcessor::Solve(const FTransform & WorldToComponent=FTransform::Identity)
```

Передаёт управление Processor.Solve с аргументами WorldToComponent. Сам вызов записан как отдельная инструкция.

AST · строки 186–189

```
188 Вызывает Processor.Solve(WorldToComponent)
```

<a id="sym-69906"></a>

## UIKRigProcessor::GetOutputPoseGlobal

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigProcessor.h, строка 190 · function

```
void UIKRigProcessor::GetOutputPoseGlobal(TArray<FTransform> & OutputPoseGlobal) const
```

Передаёт управление Processor.GetOutputPoseGlobal с аргументами OutputPoseGlobal. Сам вызов записан как отдельная инструкция.

AST · строки 190–193

```
192 Вызывает Processor.GetOutputPoseGlobal(OutputPoseGlobal)
```

<a id="sym-69907"></a>

## UIKRigProcessor::Reset

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigProcessor.h, строка 194 · function

```
void UIKRigProcessor::Reset()
```

Передаёт управление Processor.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 194–197

```
196 Вызывает Processor.Reset()
```

<a id="sym-69908"></a>

## UIKRigProcessor::GetGoalContainer

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigProcessor.h, строка 198 · function

```
const FIKRigGoalContainer & UIKRigProcessor::GetGoalContainer() const
```

Возвращает результат Processor.GetGoalContainer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 198–201

```
200 Возвращает Processor.GetGoalContainer()
```

<a id="sym-69909"></a>

## UIKRigProcessor::GetGoalBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigProcessor.h, строка 202 · function

```
const FGoalBone * UIKRigProcessor::GetGoalBone(const FName & GoalName) const
```

Возвращает результат Processor.GetGoalBone с аргументами GoalName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–205

```
204 Возвращает Processor.GetGoalBone(GoalName)
```

<a id="sym-69910"></a>

## UIKRigProcessor::GetSkeletonWriteable

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigProcessor.h, строка 206 · function

```
FIKRigSkeleton & UIKRigProcessor::GetSkeletonWriteable()
```

Возвращает результат Processor.GetSkeletonWriteable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 206–209

```
208 Возвращает Processor.GetSkeletonWriteable()
```

<a id="sym-69911"></a>

## UIKRigProcessor::GetSkeleton

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigProcessor.h, строка 210 · function

```
const FIKRigSkeleton & UIKRigProcessor::GetSkeleton() const
```

Возвращает результат Processor.GetSkeleton без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 210–213

```
212 Возвращает Processor.GetSkeleton()
```

<a id="sym-69912"></a>

## UIKRigProcessor::IsIKRigCompatibleWithSkeleton

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigProcessor.h, строка 214 · function

```
bool UIKRigProcessor::IsIKRigCompatibleWithSkeleton(const UIKRigDefinition * InRigAsset,const FIKRigInputSkeleton & InputSkeleton,const FIKRigLogger * Log)
```

Возвращает результат FIKRigProcessor::IsIKRigCompatibleWithSkeleton с аргументами InRigAsset, InputSkeleton, Log. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает FIKRigProcessor::IsIKRigCompatibleWithSkeleton(InRigAsset, InputSkeleton, Log)
```

<a id="sym-69913"></a>

## UIKRigProcessor::IsInitialized

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigProcessor.h, строка 218 · function

```
bool UIKRigProcessor::IsInitialized() const
```

Возвращает результат Processor.IsInitialized без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–221

```
220 Возвращает Processor.IsInitialized()
```

<a id="sym-69914"></a>

## UIKRigProcessor::SetNeedsInitialized

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigProcessor.h, строка 222 · function

```
void UIKRigProcessor::SetNeedsInitialized()
```

Передаёт управление Processor.SetNeedsInitialized без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 222–225

```
224 Вызывает Processor.SetNeedsInitialized()
```

<a id="sym-69915"></a>

## UIKRigProcessor::CopyAllSettingsFromAsset

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigProcessor.h, строка 226 · function

```
void UIKRigProcessor::CopyAllSettingsFromAsset(const UIKRigDefinition * SourceAsset)
```

Передаёт управление Processor.CopyAllSettingsFromAsset с аргументами SourceAsset. Сам вызов записан как отдельная инструкция.

AST · строки 226–229

```
228 Вызывает Processor.CopyAllSettingsFromAsset(SourceAsset)
```

<a id="sym-69916"></a>

## FIKRigInputSkeleton::FIKRigInputSkeleton

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigSkeleton.h, строка 36 · prototype

```
FIKRigInputSkeleton::FIKRigInputSkeleton()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-69917"></a>

## FIKRigInputSkeleton::FIKRigInputSkeleton

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigSkeleton.h, строка 38 · prototype

```
UE_API FIKRigInputSkeleton::FIKRigInputSkeleton(const USkeletalMesh * InSkeletalMesh)
```

[Разбор связанной реализации](symbols-0069.md#sym-68641)

<a id="sym-69918"></a>

## FIKRigInputSkeleton::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigSkeleton.h, строка 40 · prototype

```
UE_API void FIKRigInputSkeleton::Initialize(const USkeletalMesh * InSkeletalMesh)
```

[Разбор связанной реализации](symbols-0069.md#sym-68642)

<a id="sym-69919"></a>

## FIKRigInputSkeleton::Reset

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigSkeleton.h, строка 42 · prototype

```
UE_API void FIKRigInputSkeleton::Reset()
```

[Разбор связанной реализации](symbols-0069.md#sym-68643)

<a id="sym-69920"></a>

## FIKRigSkeleton::SetInputSkeleton

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigSkeleton.h, строка 78 · prototype

```
UE_API void FIKRigSkeleton::SetInputSkeleton(const USkeletalMesh * InSkeletalMesh,const TArray<FName> & InExcludedBones)
```

[Разбор связанной реализации](symbols-0069.md#sym-68644)

<a id="sym-69921"></a>

## FIKRigSkeleton::SetInputSkeleton

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigSkeleton.h, строка 80 · prototype

```
UE_API void FIKRigSkeleton::SetInputSkeleton(const FIKRigInputSkeleton & InputSkeleton,const TArray<FName> & InExcludedBones)
```

[Разбор связанной реализации](symbols-0069.md#sym-68645)

<a id="sym-69922"></a>

## FIKRigSkeleton::Reset

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigSkeleton.h, строка 82 · prototype

```
UE_API void FIKRigSkeleton::Reset()
```

[Разбор связанной реализации](symbols-0069.md#sym-68646)

<a id="sym-69923"></a>

## FIKRigSkeleton::GetBoneIndexFromName

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigSkeleton.h, строка 84 · prototype

```
UE_API int32 FIKRigSkeleton::GetBoneIndexFromName(const FName InName) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68647)

<a id="sym-69924"></a>

## FIKRigSkeleton::GetBoneNameFromIndex

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigSkeleton.h, строка 86 · prototype

```
UE_API const FName & FIKRigSkeleton::GetBoneNameFromIndex(const int32 BoneIndex) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68648)

<a id="sym-69925"></a>

## FIKRigSkeleton::GetParentIndex

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigSkeleton.h, строка 88 · prototype

```
UE_API int32 FIKRigSkeleton::GetParentIndex(const int32 BoneIndex) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68649)

<a id="sym-69926"></a>

## FIKRigSkeleton::GetParentIndexThatIsNotExcluded

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigSkeleton.h, строка 90 · prototype

```
UE_API int32 FIKRigSkeleton::GetParentIndexThatIsNotExcluded(const int32 BoneIndex) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68650)

<a id="sym-69927"></a>

## FIKRigSkeleton::GetChildIndices

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigSkeleton.h, строка 92 · prototype

```
UE_API int32 FIKRigSkeleton::GetChildIndices(const int32 ParentBoneIndex,TArray<int32> & Children) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68651)

<a id="sym-69928"></a>

## FIKRigSkeleton::GetChildrenIndicesRecursive

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigSkeleton.h, строка 94 · prototype

```
UE_API void FIKRigSkeleton::GetChildrenIndicesRecursive(const int32 BoneIndex,TArray<int32> & OutChildren) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68652)

<a id="sym-69929"></a>

## FIKRigSkeleton::GetCachedEndOfBranchIndex

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigSkeleton.h, строка 96 · prototype

```
UE_API int32 FIKRigSkeleton::GetCachedEndOfBranchIndex(const int32 InBoneIndex) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68653)

<a id="sym-69930"></a>

## FIKRigSkeleton::ConvertLocalPoseToGlobal

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigSkeleton.h, строка 98 · prototype

```
UE_API void FIKRigSkeleton::ConvertLocalPoseToGlobal(const TArray<int32> & InParentIndices,const TArray<FTransform> & InLocalPose,TArray<FTransform> & OutGlobalPose)
```

[Разбор связанной реализации](symbols-0069.md#sym-68654)

<a id="sym-69931"></a>

## FIKRigSkeleton::UpdateAllGlobalTransformFromLocal

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigSkeleton.h, строка 103 · prototype

```
UE_API void FIKRigSkeleton::UpdateAllGlobalTransformFromLocal()
```

[Разбор связанной реализации](symbols-0069.md#sym-68655)

<a id="sym-69932"></a>

## FIKRigSkeleton::UpdateAllLocalTransformFromGlobal

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigSkeleton.h, строка 105 · prototype

```
UE_API void FIKRigSkeleton::UpdateAllLocalTransformFromGlobal()
```

[Разбор связанной реализации](symbols-0069.md#sym-68657)

<a id="sym-69933"></a>

## FIKRigSkeleton::UpdateGlobalTransformFromLocal

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigSkeleton.h, строка 107 · prototype

```
UE_API void FIKRigSkeleton::UpdateGlobalTransformFromLocal(const int32 BoneIndex)
```

[Разбор связанной реализации](symbols-0069.md#sym-68656)

<a id="sym-69934"></a>

## FIKRigSkeleton::UpdateLocalTransformFromGlobal

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigSkeleton.h, строка 109 · prototype

```
UE_API void FIKRigSkeleton::UpdateLocalTransformFromGlobal(const int32 BoneIndex)
```

[Разбор связанной реализации](symbols-0069.md#sym-68658)

<a id="sym-69935"></a>

## FIKRigSkeleton::PropagateGlobalPoseBelowBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigSkeleton.h, строка 111 · prototype

```
UE_API void FIKRigSkeleton::PropagateGlobalPoseBelowBone(const int32 BoneIndex)
```

[Разбор связанной реализации](symbols-0069.md#sym-68659)

<a id="sym-69936"></a>

## FIKRigSkeleton::IsBoneInDirectLineage

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigSkeleton.h, строка 113 · prototype

```
UE_API bool FIKRigSkeleton::IsBoneInDirectLineage(const FName & Child,const FName & PotentialParent) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68660)

<a id="sym-69937"></a>

## FIKRigSkeleton::IsBoneExcluded

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigSkeleton.h, строка 115 · prototype

```
UE_API bool FIKRigSkeleton::IsBoneExcluded(const int32 BoneIndex) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68661)

<a id="sym-69938"></a>

## FIKRigSkeleton::NormalizeRotations

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigSkeleton.h, строка 117 · prototype

```
UE_API void FIKRigSkeleton::NormalizeRotations(TArray<FTransform> & Transforms)
```

[Разбор связанной реализации](symbols-0069.md#sym-68662)

<a id="sym-69939"></a>

## FIKRigSkeleton::GetChainsInList

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigSkeleton.h, строка 119 · prototype

```
UE_API void FIKRigSkeleton::GetChainsInList(const TArray<int32> & SelectedBones,TArray<FBoneChain> & OutChains) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68663)

<a id="sym-69940"></a>

## FIKRigSkeleton::ValidateChainAndGetBones

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigSkeleton.h, строка 122 · prototype

```
UE_API bool FIKRigSkeleton::ValidateChainAndGetBones(const FBoneChain & Chain,TArray<int32> & OutBoneIndices) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68664)

Комментарий исходника

```
get indices of bones in this chain, ordered from tip to root. returns false if chain is invalid.
```

<a id="sym-69941"></a>

## FIKRigSkeleton::GetMirroredBoneIndices

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/IKRigSkeleton.h, строка 126 · prototype

```
UE_API bool FIKRigSkeleton::GetMirroredBoneIndices(const TArray<int32> & BoneIndices,TArray<int32> & OutMirroredIndices) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68665)

Комментарий исходника

```
given a set of bones, returns a set of indices of bones that are mirrored across X axis (YZ plane)
return false if any of the bones do not have a mirrored pair within the MaxDistanceThreshold
```

<a id="sym-69942"></a>

## FIKRigBodyMoverSolver::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigBodyMoverSolver.h, строка 92 · prototype

```
UE_API void FIKRigBodyMoverSolver::Initialize(const FIKRigSkeleton & InIKRigSkeleton)
```

[Разбор связанной реализации](symbols-0069.md#sym-68670)

Комментарий исходника

```
FIKRigSolverBase interface
```

<a id="sym-69943"></a>

## FIKRigBodyMoverSolver::Solve

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigBodyMoverSolver.h, строка 93 · prototype

```
UE_API void FIKRigBodyMoverSolver::Solve(FIKRigSkeleton & InIKRigSkeleton,const FIKRigGoalContainer & InGoals)
```

[Разбор связанной реализации](symbols-0069.md#sym-68671)

<a id="sym-69944"></a>

## FIKRigBodyMoverSolver::GetRequiredBones

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigBodyMoverSolver.h, строка 94 · prototype

```
UE_API void FIKRigBodyMoverSolver::GetRequiredBones(TSet<FName> & OutRequiredBones) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68672)

<a id="sym-69945"></a>

## FIKRigBodyMoverSolver::GetRequiredGoals

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigBodyMoverSolver.h, строка 95 · prototype

```
UE_API void FIKRigBodyMoverSolver::GetRequiredGoals(TSet<FName> & OutRequiredGoals) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68673)

<a id="sym-69946"></a>

## FIKRigBodyMoverSolver::GetSolverSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigBodyMoverSolver.h, строка 98 · prototype

```
UE_API FIKRigSolverSettingsBase * FIKRigBodyMoverSolver::GetSolverSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68674)

Комментарий исходника

```
solver settings
```

<a id="sym-69947"></a>

## FIKRigBodyMoverSolver::GetSolverSettingsType

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigBodyMoverSolver.h, строка 99 · prototype

```
UE_API const UScriptStruct * FIKRigBodyMoverSolver::GetSolverSettingsType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68675)

<a id="sym-69948"></a>

## FIKRigBodyMoverSolver::AddGoal

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigBodyMoverSolver.h, строка 102 · prototype

```
UE_API void FIKRigBodyMoverSolver::AddGoal(const UIKRigEffectorGoal & InNewGoal)
```

[Разбор связанной реализации](symbols-0069.md#sym-68676)

Комментарий исходника

```
goals
```

<a id="sym-69949"></a>

## FIKRigBodyMoverSolver::OnGoalRemoved

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigBodyMoverSolver.h, строка 103 · prototype

```
UE_API void FIKRigBodyMoverSolver::OnGoalRemoved(const FName & InGoalName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68677)

<a id="sym-69950"></a>

## FIKRigBodyMoverSolver::OnGoalRenamed

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigBodyMoverSolver.h, строка 104 · prototype

```
UE_API void FIKRigBodyMoverSolver::OnGoalRenamed(const FName & InOldName,const FName & InNewName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68678)

<a id="sym-69951"></a>

## FIKRigBodyMoverSolver::OnGoalMovedToDifferentBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigBodyMoverSolver.h, строка 105 · prototype

```
UE_API void FIKRigBodyMoverSolver::OnGoalMovedToDifferentBone(const FName & InGoalName,const FName & InNewBoneName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68679)

<a id="sym-69952"></a>

## FIKRigBodyMoverSolver::UsesCustomGoalSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigBodyMoverSolver.h, строка 108 · function

```
bool FIKRigBodyMoverSolver::UsesCustomGoalSettings() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 108–108

```
108 Возвращает true
```

<a id="sym-69953"></a>

## FIKRigBodyMoverSolver::GetGoalSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigBodyMoverSolver.h, строка 109 · prototype

```
UE_API FIKRigGoalSettingsBase * FIKRigBodyMoverSolver::GetGoalSettings(const FName & InGoalName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68680)

<a id="sym-69954"></a>

## FIKRigBodyMoverSolver::GetGoalSettingsType

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigBodyMoverSolver.h, строка 110 · prototype

```
UE_API const UScriptStruct * FIKRigBodyMoverSolver::GetGoalSettingsType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68681)

<a id="sym-69955"></a>

## FIKRigBodyMoverSolver::GetGoalsWithSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigBodyMoverSolver.h, строка 111 · prototype

```
UE_API void FIKRigBodyMoverSolver::GetGoalsWithSettings(TSet<FName> & OutGoalsWithSettings) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68682)

<a id="sym-69956"></a>

## FIKRigBodyMoverSolver::UsesStartBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigBodyMoverSolver.h, строка 114 · function

```
bool FIKRigBodyMoverSolver::UsesStartBone() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 114–114

```
114 Возвращает true
```

<a id="sym-69957"></a>

## FIKRigBodyMoverSolver::GetStartBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigBodyMoverSolver.h, строка 115 · function

```
FName FIKRigBodyMoverSolver::GetStartBone() const
```

AST · строки 115–115

```
115 Возвращает Settings.StartBone
```

<a id="sym-69958"></a>

## FIKRigBodyMoverSolver::SetStartBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigBodyMoverSolver.h, строка 116 · prototype

```
UE_API void FIKRigBodyMoverSolver::SetStartBone(const FName & InRootBoneName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68683)

<a id="sym-69959"></a>

## FIKRigBodyMoverSolver::GetSolverController

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigBodyMoverSolver.h, строка 120 · prototype

```
UE_API UIKRigSolverControllerBase * FIKRigBodyMoverSolver::GetSolverController(UObject * Outer)
```

[Разбор связанной реализации](symbols-0069.md#sym-68688)

Комментарий исходника

```
return custom controller for scripting this solver
```

<a id="sym-69960"></a>

## FIKRigBodyMoverSolver::GetNiceName

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigBodyMoverSolver.h, строка 122 · prototype

```
UE_API FText FIKRigBodyMoverSolver::GetNiceName() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68689)

Комментарий исходника

```
UI stuff
```

<a id="sym-69961"></a>

## FIKRigBodyMoverSolver::GetWarningMessage

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigBodyMoverSolver.h, строка 123 · prototype

```
UE_API bool FIKRigBodyMoverSolver::GetWarningMessage(FText & OutWarningMessage) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68690)

<a id="sym-69962"></a>

## FIKRigBodyMoverSolver::IsBoneAffectedBySolver

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigBodyMoverSolver.h, строка 124 · prototype

```
UE_API bool FIKRigBodyMoverSolver::IsBoneAffectedBySolver(const FName & InBoneName,const FIKRigSkeleton & InIKRigSkeleton) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68691)

<a id="sym-69963"></a>

## FIKRigBodyMoverSolver::GetIndexOfGoal

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigBodyMoverSolver.h, строка 129 · prototype

```
UE_API int32 FIKRigBodyMoverSolver::GetIndexOfGoal(const FName & InGoalName) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68692)

<a id="sym-69964"></a>

## UIKRigBodyMoverController::GetSolverSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigBodyMoverSolver.h, строка 146 · prototype

```
UE_API FIKRigBodyMoverSettings UIKRigBodyMoverController::GetSolverSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68684)

Комментарий исходника

```
Get the current solver settings as a struct.
@return FIKRigBodyMoverSettings struct with the current settings used by the solver.
```

<a id="sym-69965"></a>

## UIKRigBodyMoverController::SetSolverSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigBodyMoverSolver.h, строка 151 · prototype

```
UE_API void UIKRigBodyMoverController::SetSolverSettings(FIKRigBodyMoverSettings InSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68685)

Комментарий исходника

```
Set the solver settings. Input is a custom struct type for this solver.
@param InSettings a FIKRigBodyMoverSettings struct containing all the settings to apply to this solver
```

<a id="sym-69966"></a>

## UIKRigBodyMoverController::GetGoalSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigBodyMoverSolver.h, строка 157 · prototype

```
UE_API FIKRigBodyMoverGoalSettings UIKRigBodyMoverController::GetGoalSettings(const FName InGoalName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68686)

Комментарий исходника

```
Get the settings for the specified goal.
@param InGoalName the name of the goal to get settings for
@return FIKRigBodyMoverGoalSettings struct (empty if the specified goal does not belong to this solver)
```

<a id="sym-69967"></a>

## UIKRigBodyMoverController::SetGoalSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigBodyMoverSolver.h, строка 163 · prototype

```
UE_API void UIKRigBodyMoverController::SetGoalSettings(const FName InGoalName,FIKRigBodyMoverGoalSettings InSettings)
```

[Разбор связанной реализации](symbols-0069.md#sym-68687)

Комментарий исходника

```
Set the settings for the specified goal.
@param InGoalName: the name of the goal to assign the settings to.
@param InSettings: a custom struct type with all the settings for a goal
```

<a id="sym-69968"></a>

## UIKRig_BodyMover::ConvertToInstancedStruct

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigBodyMoverSolver.h, строка 195 · function

```
void UIKRig_BodyMover::ConvertToInstancedStruct(FInstancedStruct & OutInstancedStruct)
```

AST с фрагментами · строки 195–225

```
197 Вызывает OutInstancedStruct.InitializeAs(FIKRigBodyMoverSolver::StaticStruct())
198 Объявляет — FIKRigBodyMoverSolver& NewSolver = OutInstancedStruct.GetMutable<FIKRigBodyMoverSolver>();
201 Вызывает NewSolver.SetEnabled(IsEnabled())
202 Записывает в NewSolver.Settings.StartBone значение RootBone
203 Записывает в NewSolver.Settings.PositionAlpha значение PositionAlpha
204 Записывает в NewSolver.Settings.PositionPositiveX значение PositionPositiveX
205 Записывает в NewSolver.Settings.PositionNegativeX значение PositionNegativeX
206 Записывает в NewSolver.Settings.PositionPositiveY значение PositionPositiveY
207 Записывает в NewSolver.Settings.PositionNegativeY значение PositionNegativeY
208 Записывает в NewSolver.Settings.PositionPositiveZ значение PositionPositiveZ
209 Записывает в NewSolver.Settings.PositionNegativeZ значение PositionNegativeZ
210 Записывает в NewSolver.Settings.RotationAlpha значение RotationAlpha
211 Записывает в NewSolver.Settings.RotateXAlpha значение RotateXAlpha
212 Записывает в NewSolver.Settings.RotateYAlpha значение RotateYAlpha
213 Записывает в NewSolver.Settings.RotateZAlpha значение RotateZAlpha
214 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
224 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-69969"></a>

## FIKRigFBIKGoalSettings::FIKRigFBIKGoalSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigFullBodyIK.h, строка 19 · prototype

```
FIKRigFBIKGoalSettings::FIKRigFBIKGoalSettings()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-69970"></a>

## FIKRigFBIKGoalSettings::FIKRigFBIKGoalSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigFullBodyIK.h, строка 20 · function

```
FIKRigFBIKGoalSettings::FIKRigFBIKGoalSettings(FName InGoalName,FName InBoneName)
```

AST · строки 20–20

```
20 Инициализирует — : BoneName(InBoneName)
20 Записывает в Goal значение InGoalName
```

<a id="sym-69971"></a>

## FIKRigFBIKBoneSettings::FIKRigFBIKBoneSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigFullBodyIK.h, строка 63 · prototype

```
FIKRigFBIKBoneSettings::FIKRigFBIKBoneSettings()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-69972"></a>

## FIKRigFBIKBoneSettings::FIKRigFBIKBoneSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigFullBodyIK.h, строка 64 · function

```
FIKRigFBIKBoneSettings::FIKRigFBIKBoneSettings(FName InBoneName)
```

Выполняет присваивание Bone из InBoneName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–64

```
64 Записывает в Bone значение InBoneName
```

<a id="sym-69973"></a>

## FIKRigFBIKBoneSettings::CopyToCoreStruct

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigFullBodyIK.h, строка 124 · function

```
void FIKRigFBIKBoneSettings::CopyToCoreStruct(PBIK::FBoneSettings & Settings) const
```

AST · строки 124–141

```
126 Записывает в Settings.RotationStiffness значение RotationStiffness
127 Записывает в Settings.PositionStiffness значение PositionStiffness
128 Записывает в Settings.X значение static_cast<PBIK::ELimitType>(X)
129 Записывает в Settings.MinX значение MinX
130 Записывает в Settings.MaxX значение MaxX
131 Записывает в Settings.Y значение static_cast<PBIK::ELimitType>(Y)
132 Записывает в Settings.MinY значение MinY
133 Записывает в Settings.MaxY значение MaxY
134 Записывает в Settings.Z значение static_cast<PBIK::ELimitType>(Z)
135 Записывает в Settings.MinZ значение MinZ
136 Записывает в Settings.MaxZ значение MaxZ
137 Записывает в Settings.bUsePreferredAngles значение bUsePreferredAngles
138 Записывает в Settings.PreferredAngles.Pitch значение PreferredAngles.Y
139 Записывает в Settings.PreferredAngles.Yaw значение PreferredAngles.Z
140 Записывает в Settings.PreferredAngles.Roll значение PreferredAngles.X
```

<a id="sym-69974"></a>

## FIKRigFullBodyIKSolver::Initialize

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigFullBodyIK.h, строка 213 · prototype

```
UE_API void FIKRigFullBodyIKSolver::Initialize(const FIKRigSkeleton & InIKRigSkeleton)
```

[Разбор связанной реализации](symbols-0069.md#sym-68694)

Комментарий исходника

```
FIKRigSolverBase runtime interface
```

<a id="sym-69975"></a>

## FIKRigFullBodyIKSolver::Solve

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigFullBodyIK.h, строка 214 · prototype

```
UE_API void FIKRigFullBodyIKSolver::Solve(FIKRigSkeleton & InIKRigSkeleton,const FIKRigGoalContainer & InGoals)
```

[Разбор связанной реализации](symbols-0069.md#sym-68695)

<a id="sym-69976"></a>

## FIKRigFullBodyIKSolver::GetRequiredBones

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigFullBodyIK.h, строка 215 · prototype

```
UE_API void FIKRigFullBodyIKSolver::GetRequiredBones(TSet<FName> & OutRequiredBones) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68696)

<a id="sym-69977"></a>

## FIKRigFullBodyIKSolver::GetRequiredGoals

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigFullBodyIK.h, строка 216 · prototype

```
UE_API void FIKRigFullBodyIKSolver::GetRequiredGoals(TSet<FName> & OutRequiredGoals) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68697)

<a id="sym-69978"></a>

## FIKRigFullBodyIKSolver::GetSolverSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigFullBodyIK.h, строка 220 · prototype

```
UE_API FIKRigSolverSettingsBase * FIKRigFullBodyIKSolver::GetSolverSettings()
```

[Разбор связанной реализации](symbols-0069.md#sym-68698)

Комментарий исходника

```
solver settings
```

<a id="sym-69979"></a>

## FIKRigFullBodyIKSolver::GetSolverSettingsType

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigFullBodyIK.h, строка 221 · prototype

```
UE_API const UScriptStruct * FIKRigFullBodyIKSolver::GetSolverSettingsType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68699)

<a id="sym-69980"></a>

## FIKRigFullBodyIKSolver::AddGoal

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigFullBodyIK.h, строка 225 · prototype

```
UE_API void FIKRigFullBodyIKSolver::AddGoal(const UIKRigEffectorGoal & InNewGoal)
```

[Разбор связанной реализации](symbols-0069.md#sym-68700)

Комментарий исходника

```
goals
```

<a id="sym-69981"></a>

## FIKRigFullBodyIKSolver::OnGoalRenamed

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigFullBodyIK.h, строка 226 · prototype

```
UE_API void FIKRigFullBodyIKSolver::OnGoalRenamed(const FName & InOldName,const FName & InNewName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68701)

<a id="sym-69982"></a>

## FIKRigFullBodyIKSolver::OnGoalMovedToDifferentBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigFullBodyIK.h, строка 227 · prototype

```
UE_API void FIKRigFullBodyIKSolver::OnGoalMovedToDifferentBone(const FName & InGoalName,const FName & InNewBoneName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68702)

<a id="sym-69983"></a>

## FIKRigFullBodyIKSolver::OnGoalRemoved

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigFullBodyIK.h, строка 228 · prototype

```
UE_API void FIKRigFullBodyIKSolver::OnGoalRemoved(const FName & InGoalName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68703)

<a id="sym-69984"></a>

## FIKRigFullBodyIKSolver::UsesCustomGoalSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigFullBodyIK.h, строка 232 · prototype

```
UE_API bool FIKRigFullBodyIKSolver::UsesCustomGoalSettings() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68704)

Комментарий исходника

```
goal settings
```

<a id="sym-69985"></a>

## FIKRigFullBodyIKSolver::GetGoalSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigFullBodyIK.h, строка 233 · prototype

```
UE_API FIKRigGoalSettingsBase * FIKRigFullBodyIKSolver::GetGoalSettings(const FName & InGoalName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68705)

<a id="sym-69986"></a>

## FIKRigFullBodyIKSolver::GetGoalSettingsType

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigFullBodyIK.h, строка 234 · prototype

```
UE_API const UScriptStruct * FIKRigFullBodyIKSolver::GetGoalSettingsType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68706)

<a id="sym-69987"></a>

## FIKRigFullBodyIKSolver::GetGoalsWithSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigFullBodyIK.h, строка 235 · prototype

```
UE_API void FIKRigFullBodyIKSolver::GetGoalsWithSettings(TSet<FName> & OutGoalsWithSettings) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68707)

<a id="sym-69988"></a>

## FIKRigFullBodyIKSolver::UsesStartBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigFullBodyIK.h, строка 239 · prototype

```
UE_API bool FIKRigFullBodyIKSolver::UsesStartBone() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68708)

Комментарий исходника

```
start bone
```

<a id="sym-69989"></a>

## FIKRigFullBodyIKSolver::SetStartBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigFullBodyIK.h, строка 240 · prototype

```
UE_API void FIKRigFullBodyIKSolver::SetStartBone(const FName & InStartBoneName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68710)

<a id="sym-69990"></a>

## FIKRigFullBodyIKSolver::GetStartBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigFullBodyIK.h, строка 241 · prototype

```
UE_API FName FIKRigFullBodyIKSolver::GetStartBone() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68709)

<a id="sym-69991"></a>

## FIKRigFullBodyIKSolver::UsesCustomBoneSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigFullBodyIK.h, строка 245 · prototype

```
UE_API bool FIKRigFullBodyIKSolver::UsesCustomBoneSettings() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68711)

Комментарий исходника

```
bone settings
```

<a id="sym-69992"></a>

## FIKRigFullBodyIKSolver::AddSettingsToBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigFullBodyIK.h, строка 246 · prototype

```
UE_API void FIKRigFullBodyIKSolver::AddSettingsToBone(const FName & InBoneName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68712)

<a id="sym-69993"></a>

## FIKRigFullBodyIKSolver::RemoveSettingsOnBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigFullBodyIK.h, строка 247 · prototype

```
UE_API void FIKRigFullBodyIKSolver::RemoveSettingsOnBone(const FName & InBoneName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68714)

<a id="sym-69994"></a>

## FIKRigFullBodyIKSolver::GetBoneSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigFullBodyIK.h, строка 248 · prototype

```
UE_API FIKRigBoneSettingsBase * FIKRigFullBodyIKSolver::GetBoneSettings(const FName & InBoneName)
```

[Разбор связанной реализации](symbols-0069.md#sym-68716)

<a id="sym-69995"></a>

## FIKRigFullBodyIKSolver::GetBoneSettingsType

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigFullBodyIK.h, строка 249 · prototype

```
UE_API const UScriptStruct * FIKRigFullBodyIKSolver::GetBoneSettingsType() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68717)

<a id="sym-69996"></a>

## FIKRigFullBodyIKSolver::HasSettingsOnBone

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigFullBodyIK.h, строка 250 · prototype

```
UE_API bool FIKRigFullBodyIKSolver::HasSettingsOnBone(const FName & InBoneName) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68718)

<a id="sym-69997"></a>

## FIKRigFullBodyIKSolver::GetBonesWithSettings

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigFullBodyIK.h, строка 251 · prototype

```
UE_API void FIKRigFullBodyIKSolver::GetBonesWithSettings(TSet<FName> & OutBonesWithSettings) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68719)

<a id="sym-69998"></a>

## FIKRigFullBodyIKSolver::GetSolverController

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigFullBodyIK.h, строка 256 · prototype

```
UE_API UIKRigSolverControllerBase * FIKRigFullBodyIKSolver::GetSolverController(UObject * Outer)
```

[Разбор связанной реализации](symbols-0069.md#sym-68720)

Комментарий исходника

```
return custom controller for scripting this solver
```

<a id="sym-69999"></a>

## FIKRigFullBodyIKSolver::GetNiceName

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigFullBodyIK.h, строка 258 · prototype

```
UE_API FText FIKRigFullBodyIKSolver::GetNiceName() const
```

[Разбор связанной реализации](symbols-0069.md#sym-68721)

Комментарий исходника

```
ui
```

<a id="sym-70000"></a>

## FIKRigFullBodyIKSolver::GetWarningMessage

Plugins/Animation/IKRig/Source/IKRig/Public/Rig/Solvers/IKRigFullBodyIK.h, строка 259 · prototype

```
UE_API bool FIKRigFullBodyIKSolver::GetWarningMessage(FText & OutWarningMessage) const
```

[Разбор связанной реализации](symbols-0069.md#sym-68722)

