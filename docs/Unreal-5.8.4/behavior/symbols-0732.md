# Записи 731001–732000

[По модулям](README.md) · [Предыдущий том](symbols-0731.md) · [Следующий том](symbols-0733.md)

<a id="sym-731001"></a>

## FRigVMProfilingInfo::GetLastExecutionMicroSeconds

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 188 · function

```
double FRigVMProfilingInfo::GetLastExecutionMicroSeconds() const
```

AST · строки 188–188

```
188 Возвращает LastExecutionMicroSeconds
```

<a id="sym-731002"></a>

## FRigVMProfilingInfo::SetLastExecutionMicroSeconds

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 189 · function

```
void FRigVMProfilingInfo::SetLastExecutionMicroSeconds(double InLastExecutionMicroSeconds)
```

Выполняет присваивание LastExecutionMicroSeconds из InLastExecutionMicroSeconds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 189–189

```
189 Записывает в LastExecutionMicroSeconds значение InLastExecutionMicroSeconds
```

<a id="sym-731003"></a>

## FRigVMProfilingInfo::StartProfiling

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 191 · prototype

```
UE_API void FRigVMProfilingInfo::StartProfiling(bool bEnableProfiling)
```

[Разбор связанной реализации](symbols-0729.md#sym-728046)

<a id="sym-731004"></a>

## FRigVMProfilingInfo::StopProfiling

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMProfilingInfo.h, строка 192 · prototype

```
UE_API void FRigVMProfilingInfo::StopProfiling()
```

[Разбор связанной реализации](symbols-0729.md#sym-728047)

<a id="sym-731005"></a>

## FRigVMPropertyDescription::FRigVMPropertyDescription

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 64 · function

```
FRigVMPropertyDescription::FRigVMPropertyDescription()
```

AST · строки 64–71

```
65 Инициализирует — : Name(NAME_None) , Property(nullptr) , CPPType() , CPPTypeObject(nullptr) , Containers() , DefaultValue()
71 Пустое тело функции.
```

<a id="sym-731006"></a>

## FRigVMPropertyDescription::FRigVMPropertyDescription

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 74 · prototype

```
FRigVMPropertyDescription::FRigVMPropertyDescription(const FProperty * InProperty,const FString & InDefaultValue,const FName & InName=NAME_None,const bool bAllowSpacesInName=false)
```

[Разбор связанной реализации](symbols-0729.md#sym-728048)

Комментарий исходника

```
Constructor from an existing property
```

<a id="sym-731007"></a>

## FRigVMPropertyDescription::FRigVMPropertyDescription

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 77 · prototype

```
FRigVMPropertyDescription::FRigVMPropertyDescription(const FName & InName,const FString & InCPPType,UObject * InCPPTypeObject,const FString & InDefaultValue,const bool bAllowSpacesInName=false)
```

[Разбор связанной реализации](symbols-0729.md#sym-728049)

Комментарий исходника

```
Constructor from complete data
```

<a id="sym-731008"></a>

## FRigVMPropertyDescription::FRigVMPropertyDescription

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 81 · prototype

```
FRigVMPropertyDescription::FRigVMPropertyDescription(const FName & InName,const FString & InCPPType,UObject * InCPPTypeObject,const FString & InDefaultValue,const EPropertyFlags InPropertyFlags,const TMap<FName,FString> & InMetaData,const bool bAllowSpacesInName=false)
```

[Разбор связанной реализации](symbols-0729.md#sym-728050)

Комментарий исходника

```
Constructor from complete data
```

<a id="sym-731009"></a>

## FRigVMPropertyDescription::FRigVMPropertyDescription

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 84 · prototype

```
FRigVMPropertyDescription::FRigVMPropertyDescription(const FName & InName,const FString & InCPPType,UObject * InCPPTypeObject,const FString & InDefaultValue,const EPropertyFlags InPropertyFlags,const bool bAllowSpacesInName=false)
```

Комментарий исходника

```
Constructor from complete data
```

<a id="sym-731010"></a>

## FRigVMPropertyDescription::SanitizeName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 88 · prototype

```
FName FRigVMPropertyDescription::SanitizeName(const FName & InName,const bool bAllowSpaces=false)
```

[Разбор связанной реализации](symbols-0729.md#sym-728051)

Комментарий исходника

```
Returns a sanitized, valid name to use for a new property
```

<a id="sym-731011"></a>

## FRigVMPropertyDescription::SanitizeName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 91 · prototype

```
void FRigVMPropertyDescription::SanitizeName(FString & InString,const bool bAllowSpaces=false)
```

[Разбор связанной реализации](symbols-0729.md#sym-728052)

Комментарий исходника

```
Sanitizes a name using a string ref, creating a valid name to use for a new property
```

<a id="sym-731012"></a>

## FRigVMPropertyDescription::SanitizeName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 94 · prototype

```
void FRigVMPropertyDescription::SanitizeName(const bool bAllowSpaces=false)
```

[Разбор связанной реализации](symbols-0729.md#sym-728053)

Комментарий исходника

```
Sanitize the name of this description in line
```

<a id="sym-731013"></a>

## FRigVMPropertyDescription::IsValid

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 97 · function

```
bool FRigVMPropertyDescription::IsValid() const
```

AST · строки 97–97

```
97 Возвращает !Name.IsNone()
```

<a id="sym-731014"></a>

## FRigVMPropertyDescription::GetTailCPPType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 100 · prototype

```
FString FRigVMPropertyDescription::GetTailCPPType() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728054)

Комментарий исходника

```
Returns the CPP type of the tail property, for ex: '[2].Translation' it is 'FVector'
```

<a id="sym-731015"></a>

## FRigVMPropertyBag::FRigVMPropertyBag

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 114 · prototype

```
UE_API FRigVMPropertyBag::FRigVMPropertyBag()
```

[Разбор связанной реализации](symbols-0729.md#sym-728055)

<a id="sym-731016"></a>

## FRigVMPropertyBag::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 116 · prototype

```
UE_API bool FRigVMPropertyBag::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0729.md#sym-728056)

<a id="sym-731017"></a>

## FRigVMPropertyBag::AddStructReferencedObjects

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 117 · prototype

```
UE_API void FRigVMPropertyBag::AddStructReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0729.md#sym-728057)

<a id="sym-731018"></a>

## FRigVMPropertyBag::GetUserDefinedDependencies

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 118 · prototype

```
UE_API void FRigVMPropertyBag::GetUserDefinedDependencies(TArray<const UObject * > & OutDependencies) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728058)

<a id="sym-731019"></a>

## FRigVMPropertyBag::GetRequiredPlugins

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 119 · prototype

```
UE_API void FRigVMPropertyBag::GetRequiredPlugins(TArray<FString> & OutPlugins) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728060)

<a id="sym-731020"></a>

## operator <<

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 121 · function

```
FArchive & operator <<(FArchive & Ar,FRigVMPropertyBag & P)
```

Границы Ctags · строки 121–125

```
123 Вызывает P.Serialize(Ar)
124 Возвращает Ar
```

<a id="sym-731021"></a>

## FRigVMPropertyBag::IsClassOf

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 127 · function

```
bool FRigVMPropertyBag::IsClassOf(const FRigVMPropertyBag * InElement)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 127–130

```
129 Возвращает true
```

<a id="sym-731022"></a>

## FRigVMPropertyBag::AddProperties

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 139 · prototype

```
UE_API void FRigVMPropertyBag::AddProperties(const TArray<FRigVMPropertyDescription> & InPropertyDescriptions)
```

[Разбор связанной реализации](symbols-0729.md#sym-728063)

Комментарий исходника

```
Adds properties to the storage. If property of same name already exists, it will be replaced with the new type.
Numeric property values will be converted if possible, when a property's type changes.
@param InPropertyDescriptions : Descriptors of new properties to add.
```

<a id="sym-731023"></a>

## FRigVMPropertyBag::RemovePropertyByName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 146 · prototype

```
UE_API EPropertyBagAlterationResult FRigVMPropertyBag::RemovePropertyByName(const FName & InPropertyName)
```

[Разбор связанной реализации](symbols-0729.md#sym-728065)

Комментарий исходника

```
Remove property from the storage. 
@param InPropertyName : The name of the property to remove
@return Success if the property was successfully removed
```

<a id="sym-731024"></a>

## FRigVMPropertyBag::Num

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 150 · function

```
int32 FRigVMPropertyBag::Num() const
```

AST · строки 150–154

```
152 Объявляет — const TArray<const FProperty*>& Properties = GetProperties();
153 Возвращает Properties.Num()
```

<a id="sym-731025"></a>

## FRigVMPropertyBag::IsValidIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 157 · function

```
bool FRigVMPropertyBag::IsValidIndex(int32 InIndex) const
```

AST · строки 157–161

```
159 Объявляет — const TArray<const FProperty*>& Properties = GetProperties();
160 Возвращает Properties.IsValidIndex(InIndex)
```

<a id="sym-731026"></a>

## FRigVMPropertyBag::GetProperties

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 165 · function

```
const TArray<const FProperty * > & FRigVMPropertyBag::GetProperties() const
```

Границы Ctags · строки 165–168

```
167 Возвращает LinkedProperties
```

<a id="sym-731027"></a>

## FRigVMPropertyBag::GetPropertyIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 171 · prototype

```
UE_API int32 FRigVMPropertyBag::GetPropertyIndex(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728066)

Комментарий исходника

```
Returns the index of a property given the property itself
```

<a id="sym-731028"></a>

## FRigVMPropertyBag::GetPropertyIndexByName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 174 · prototype

```
UE_API int32 FRigVMPropertyBag::GetPropertyIndexByName(const FName & InName) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728067)

Комментарий исходника

```
Returns the index of a property given its name
```

<a id="sym-731029"></a>

## FRigVMPropertyBag::GetProperty

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 177 · function

```
const FProperty * FRigVMPropertyBag::GetProperty(int32 InPropertyIndex) const
```

AST · строки 177–181

```
179 Объявляет — const TArray<const FProperty*>& Properties = GetProperties();
180 Возвращает Properties[InPropertyIndex]
```

<a id="sym-731030"></a>

## FRigVMPropertyBag::FindPropertyByName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 184 · prototype

```
UE_API FProperty * FRigVMPropertyBag::FindPropertyByName(const FName & InName) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728068)

Комментарий исходника

```
Returns a property given its name (or nullptr if the name wasn't found)
```

<a id="sym-731031"></a>

## FRigVMPropertyBag::GetContainerPtr

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 187 · prototype

```
UE_API void * FRigVMPropertyBag::GetContainerPtr() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728069)

Комментарий исходника

```
Returns the raw memory storage pointer
```

<a id="sym-731032"></a>

## FRigVMPropertyBag::IsArray

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 190 · function

```
bool FRigVMPropertyBag::IsArray(int32 InPropertyIndex) const
```

AST · строки 190–193

```
192 Возвращает GetProperty(InPropertyIndex)->IsA<FArrayProperty>()
```

<a id="sym-731033"></a>

## FRigVMPropertyBag::IsMap

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 196 · function

```
bool FRigVMPropertyBag::IsMap(int32 InPropertyIndex) const
```

AST · строки 196–199

```
198 Возвращает GetProperty(InPropertyIndex)->IsA<FMapProperty>()
```

<a id="sym-731034"></a>

## FRigVMPropertyBag::GetData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 205 · function

```
T * FRigVMPropertyBag::GetData(int32 InPropertyIndex)
```

AST · строки 205–210

```
207 Объявляет — const TArray<const FProperty*>& Properties = GetProperties();
208 Вызывает check(Properties.IsValidIndex(InPropertyIndex))
209 Возвращает Properties[InPropertyIndex]->ContainerPtrToValuePtr<T>(GetMutableValue().GetMemory())
```

<a id="sym-731035"></a>

## FRigVMPropertyBag::GetData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 212 · function

```
const T * FRigVMPropertyBag::GetData(int32 InPropertyIndex) const
```

AST · строки 212–217

```
214 Объявляет — const TArray<const FProperty*>& Properties = GetProperties();
215 Вызывает check(Properties.IsValidIndex(InPropertyIndex))
216 Возвращает Properties[InPropertyIndex]->ContainerPtrToValuePtr<T>(GetValue().GetMemory())
```

<a id="sym-731036"></a>

## FRigVMPropertyBag::GetDataByName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 221 · function

```
T * FRigVMPropertyBag::GetDataByName(const FName & InName)
```

AST · строки 221–229

```
223 Объявляет — const int32 PropertyIndex = GetPropertyIndexByName(InName);
224 Если (PropertyIndex == INDEX_NONE)
226   Возвращает nullptr
228 Возвращает GetData<T>(PropertyIndex)
```

<a id="sym-731037"></a>

## FRigVMPropertyBag::GetData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 233 · function

```
T * FRigVMPropertyBag::GetData(const FProperty * Property)
```

AST · строки 233–241

```
235 Если (const int32 PropertyIndex = GetPropertyIndex(Property); PropertyIndex != INDEX_NONE)
237   Возвращает GetData<T>(PropertyIndex)
240 Возвращает nullptr
```

<a id="sym-731038"></a>

## FRigVMPropertyBag::GetData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 243 · function

```
const T * FRigVMPropertyBag::GetData(const FProperty * Property) const
```

AST · строки 243–251

```
245 Если (const int32 PropertyIndex = GetPropertyIndex(Property); PropertyIndex != INDEX_NONE)
247   Возвращает GetData<T>(PropertyIndex)
250 Возвращает nullptr
```

<a id="sym-731039"></a>

## FRigVMPropertyBag::GetData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 255 · function

```
T * FRigVMPropertyBag::GetData(int32 InPropertyIndex,const FRigVMPropertyPath & InPropertyPath)
```

AST · строки 255–259

```
257 Объявляет — const FProperty* Property = GetProperty(InPropertyIndex);
258 Возвращает InPropertyPath.GetData<T>(GetData<uint8>(InPropertyIndex), Property)
```

<a id="sym-731040"></a>

## FRigVMPropertyBag::GetDataByName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 263 · function

```
T * FRigVMPropertyBag::GetDataByName(const FName & InName,const FRigVMPropertyPath & InPropertyPath)
```

AST · строки 263–271

```
265 Объявляет — const int32 PropertyIndex = GetPropertyIndexByName(InName);
266 Если (PropertyIndex == INDEX_NONE)
268   Возвращает nullptr
270 Возвращает GetData<T>(PropertyIndex, InPropertyPath)
```

<a id="sym-731041"></a>

## FRigVMPropertyBag::GetRef

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 275 · function

```
T & FRigVMPropertyBag::GetRef(int32 InPropertyIndex)
```

Границы Ctags · строки 275–278

```
277 Возвращает *GetData<T>(InPropertyIndex)
```

<a id="sym-731042"></a>

## FRigVMPropertyBag::GetRefByName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 282 · function

```
T & FRigVMPropertyBag::GetRefByName(const FName & InName)
```

Границы Ctags · строки 282–285

```
284 Возвращает *GetDataByName<T>(InName)
```

<a id="sym-731043"></a>

## FRigVMPropertyBag::GetRef

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 289 · function

```
T & FRigVMPropertyBag::GetRef(int32 InPropertyIndex,const FRigVMPropertyPath & InPropertyPath)
```

Границы Ctags · строки 289–292

```
291 Возвращает *GetData<T>(InPropertyIndex, InPropertyPath)
```

<a id="sym-731044"></a>

## FRigVMPropertyBag::GetRefByName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 296 · function

```
T & FRigVMPropertyBag::GetRefByName(const FName & InName,const FRigVMPropertyPath & InPropertyPath)
```

Границы Ctags · строки 296–299

```
298 Возвращает *GetDataByName<T>(InName, InPropertyPath)
```

<a id="sym-731045"></a>

## FRigVMPropertyBag::GetDataAsString

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 304 · prototype

```
UE_API FString FRigVMPropertyBag::GetDataAsString(int32 InPropertyIndex,int32 PortFlags=PPF_None) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728070)

Комментарий исходника

```
Returns the exported text for a given property index
```

<a id="sym-731046"></a>

## FRigVMPropertyBag::GetDataAsStringByName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 307 · function

```
FString FRigVMPropertyBag::GetDataAsStringByName(const FName & InName,int32 PortFlags=PPF_None) const
```

AST · строки 307–311

```
309 Объявляет — const int32 PropertyIndex = GetPropertyIndexByName(InName);
310 Возвращает GetDataAsString(PropertyIndex, PortFlags)
```

<a id="sym-731047"></a>

## FRigVMPropertyBag::GetDataAsStringSafe

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 314 · prototype

```
UE_API FString FRigVMPropertyBag::GetDataAsStringSafe(int32 InPropertyIndex,int32 PortFlags=PPF_None) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728071)

Комментарий исходника

```
Returns the exported text for a given property index
```

<a id="sym-731048"></a>

## FRigVMPropertyBag::GetDataAsStringByNameSafe

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 317 · function

```
FString FRigVMPropertyBag::GetDataAsStringByNameSafe(const FName & InName,int32 PortFlags=PPF_None) const
```

AST · строки 317–321

```
319 Объявляет — const int32 PropertyIndex = GetPropertyIndexByName(InName);
320 Возвращает GetDataAsStringSafe(PropertyIndex, PortFlags)
```

<a id="sym-731049"></a>

## FRigVMPropertyBag::SetDataFromString

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 324 · prototype

```
UE_API bool FRigVMPropertyBag::SetDataFromString(int32 InPropertyIndex,const FString & InValue)
```

[Разбор связанной реализации](symbols-0729.md#sym-728072)

Комментарий исходника

```
Sets the content of a property by index given an exported string. Returns true if succeeded
```

<a id="sym-731050"></a>

## FRigVMPropertyBag::SetDataFromStringByName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 327 · function

```
bool FRigVMPropertyBag::SetDataFromStringByName(const FName & InName,const FString & InValue)
```

AST · строки 327–331

```
329 Объявляет — const int32 PropertyIndex = GetPropertyIndexByName(InName);
330 Возвращает SetDataFromString(PropertyIndex, InValue)
```

<a id="sym-731051"></a>

## FRigVMPropertyBag::Refresh

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 334 · prototype

```
UE_API void FRigVMPropertyBag::Refresh()
```

[Разбор связанной реализации](symbols-0729.md#sym-728074)

Комментарий исходника

```
---------------------------------------------------------------------------
```

<a id="sym-731052"></a>

## FRigVMPropertyBag::CopyProperty

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 344 · prototype

```
UE_API bool FRigVMPropertyBag::CopyProperty(const FProperty * InTargetProperty,uint8 * InTargetPtr,const FProperty * InSourceProperty,const uint8 * InSourcePtr)
```

[Разбор связанной реализации](symbols-0729.md#sym-728073)

Комментарий исходника

```
Copies the content of a source property and memory into the memory of a target property
@param InTargetProperty The target property to copy into
@param InTargetPtr The memory of the target value to copy into
@param InSourceProperty The source property to copy from
@param InSourcePtr The memory of the source value to copy from
@return true if the copy operations was successful
```

<a id="sym-731053"></a>

## FRigVMPropertyBag::GeneratePropertyBagDescriptor

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 352 · prototype

```
UE_API FPropertyBagPropertyDesc FRigVMPropertyBag::GeneratePropertyBagDescriptor(const FRigVMPropertyDescription & RigVMDescriptor,bool bComputeId=true)
```

[Разбор связанной реализации](symbols-0729.md#sym-728078)

Комментарий исходника

```
Helper function to generate a property bag desc from a FRigVMPropertyDescription
```

<a id="sym-731054"></a>

## FRigVMPropertyBag::ForEachObjectDependency

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 364 · prototype

```
void FRigVMPropertyBag::ForEachObjectDependency(const TFunction<void (const UObject *)> & InCallBack) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728062)

<a id="sym-731055"></a>

## FRigVMPropertyBag::RefreshLinkedProperties

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 366 · prototype

```
UE_API void FRigVMPropertyBag::RefreshLinkedProperties()
```

[Разбор связанной реализации](symbols-0729.md#sym-728075)

<a id="sym-731056"></a>

## FRigVMPropertyBag::SetDefaultValues

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 368 · prototype

```
UE_API void FRigVMPropertyBag::SetDefaultValues(const TArray<FRigVMPropertyDescription> & InPropertyDescriptions)
```

[Разбор связанной реализации](symbols-0729.md#sym-728076)

<a id="sym-731057"></a>

## FRigVMPropertyBag::SetDefaultValuesOnTailProperties

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 371 · prototype

```
UE_API void FRigVMPropertyBag::SetDefaultValuesOnTailProperties(const TArray<FRigVMPropertyDescription> & InPropertyDescriptions)
```

[Разбор связанной реализации](symbols-0729.md#sym-728077)

Комментарий исходника

```
Set default values on the last properties added
```

<a id="sym-731058"></a>

## FRigVMPropertyBag::GetPropertyTypeDataFromVMDescriptor

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyBag.h, строка 373 · prototype

```
UE_API bool FRigVMPropertyBag::GetPropertyTypeDataFromVMDescriptor(const FRigVMPropertyDescription & RigVMDescriptor,EPropertyBagPropertyType & OutBagPropertyType,FPropertyBagContainerTypes & OutBagContainerTypes)
```

[Разбор связанной реализации](symbols-0729.md#sym-728079)

<a id="sym-731059"></a>

## FRigVMPropertyPathDescription::FRigVMPropertyPathDescription

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyPath.h, строка 40 · function

```
FRigVMPropertyPathDescription::FRigVMPropertyPathDescription()
```

AST · строки 40–44

```
41 Инициализирует — : PropertyIndex(INDEX_NONE) , HeadCPPType() , SegmentPath()
44 Пустое тело функции.
```

<a id="sym-731060"></a>

## FRigVMPropertyPathDescription::FRigVMPropertyPathDescription

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyPath.h, строка 47 · function

```
FRigVMPropertyPathDescription::FRigVMPropertyPathDescription(int32 InPropertyIndex,const FString & InHeadCPPType,const FString & InSegmentPath)
```

AST · строки 47–51

```
48 Инициализирует — : PropertyIndex(InPropertyIndex) , HeadCPPType(InHeadCPPType) , SegmentPath(InSegmentPath)
51 Пустое тело функции.
```

<a id="sym-731061"></a>

## FRigVMPropertyPathDescription::IsValid

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyPath.h, строка 54 · function

```
bool FRigVMPropertyPathDescription::IsValid() const
```

AST · строки 54–54

```
54 Возвращает PropertyIndex != INDEX_NONE && !HeadCPPType.IsEmpty() && !SegmentPath.IsEmpty()
```

<a id="sym-731062"></a>

## operator <<

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyPath.h, строка 57 · function

```
FArchive & operator <<(FArchive & Ar,FRigVMPropertyPathDescription & Path)
```

Границы Ctags · строки 57–63

```
59 Операция — Ar << Path.PropertyIndex
60 Операция — Ar << Path.HeadCPPType
61 Операция — Ar << Path.SegmentPath
62 Возвращает Ar
```

<a id="sym-731063"></a>

## FRigVMPropertyPath::FRigVMPropertyPath

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyPath.h, строка 109 · prototype

```
UE_API FRigVMPropertyPath::FRigVMPropertyPath()
```

[Разбор связанной реализации](symbols-0729.md#sym-728080)

Комментарий исходника

```
Default constructor
```

<a id="sym-731064"></a>

## FRigVMPropertyPath::FRigVMPropertyPath

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyPath.h, строка 116 · prototype

```
UE_API FRigVMPropertyPath::FRigVMPropertyPath(const FProperty * InProperty,const FString & InSegmentPath)
```

[Разбор связанной реализации](symbols-0729.md#sym-728081)

Комментарий исходника

```
Constructor from complete data
@param InProperty The head property to base this property path off of
@param InSegmentPath A . separated string providing all of the segments of this path
```

<a id="sym-731065"></a>

## FRigVMPropertyPath::ToString

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyPath.h, строка 119 · function

```
const FString & FRigVMPropertyPath::ToString() const
```

Границы Ctags · строки 119–119

```
119 Возвращает Path
```

<a id="sym-731066"></a>

## FRigVMPropertyPath::GetName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyPath.h, строка 122 · prototype

```
UE_API FString FRigVMPropertyPath::GetName() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728082)

Комментарий исходника

```
Returns a descriptive name
```

<a id="sym-731067"></a>

## FRigVMPropertyPath::Num

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyPath.h, строка 125 · function

```
int32 FRigVMPropertyPath::Num() const
```

Возвращает результат Segments.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–125

```
125 Возвращает Segments.Num()
```

<a id="sym-731068"></a>

## FRigVMPropertyPath::IsValid

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyPath.h, строка 128 · function

```
bool FRigVMPropertyPath::IsValid() const
```

AST · строки 128–128

```
128 Возвращает Num() > 0
```

<a id="sym-731069"></a>

## FRigVMPropertyPath::IsEmpty

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyPath.h, строка 131 · function

```
bool FRigVMPropertyPath::IsEmpty() const
```

AST · строки 131–131

```
131 Возвращает Num() == 0
```

<a id="sym-731070"></a>

## FRigVMPropertyPath::operator []

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyPath.h, строка 134 · function

```
const FRigVMPropertyPathSegment & FRigVMPropertyPath::operator [](int32 InIndex) const
```

Возвращает результат индексирования Segments значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Segments.

Границы Ctags · строки 134–134

```
134 Возвращает Segments[InIndex]
```

<a id="sym-731071"></a>

## FRigVMPropertyPath::GetSegments

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyPath.h, строка 137 · function

```
const TArray<FRigVMPropertyPathSegment> & FRigVMPropertyPath::GetSegments() const
```

Границы Ctags · строки 137–137

```
137 Возвращает Segments
```

<a id="sym-731072"></a>

## FRigVMPropertyPath::operator ==

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyPath.h, строка 139 · function

```
bool FRigVMPropertyPath::operator ==(const FRigVMPropertyPath & Other) const
```

AST · строки 139–142

```
141 Возвращает GetTypeHash(this) == GetTypeHash(Other)
```

<a id="sym-731073"></a>

## FRigVMPropertyPath::operator !=

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyPath.h, строка 144 · function

```
bool FRigVMPropertyPath::operator !=(const FRigVMPropertyPath & Other) const
```

AST · строки 144–147

```
146 Возвращает GetTypeHash(this) != GetTypeHash(Other)
```

<a id="sym-731074"></a>

## FRigVMPropertyPath::operator >

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyPath.h, строка 149 · function

```
bool FRigVMPropertyPath::operator >(const FRigVMPropertyPath & Other) const
```

AST · строки 149–152

```
151 Возвращает GetTypeHash(this) > GetTypeHash(Other)
```

<a id="sym-731075"></a>

## FRigVMPropertyPath::operator <

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyPath.h, строка 154 · function

```
bool FRigVMPropertyPath::operator <(const FRigVMPropertyPath & Other) const
```

AST · строки 154–157

```
156 Возвращает GetTypeHash(this) < GetTypeHash(Other)
```

<a id="sym-731076"></a>

## FRigVMPropertyPath::GetData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyPath.h, строка 165 · function

```
T * FRigVMPropertyPath::GetData(uint8 * InPtr,const FProperty * InProperty) const
```

AST · строки 165–168

```
167 Возвращает (T*)GetData_Internal(InPtr, InProperty)
```

<a id="sym-731077"></a>

## GetTypeHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyPath.h, строка 171 · function

```
uint32 GetTypeHash(const FRigVMPropertyPath & InPropertyPath)
```

AST · строки 171–182

```
173 Если (InPropertyPath.IsEmpty())
175   Возвращает 0
178 Возвращает HashCombine( GetTypeHash(InPropertyPath[0].Property), GetTypeHash(InPropertyPath.ToString()) )
```

<a id="sym-731078"></a>

## FRigVMPropertyPath::GetHeadCPPType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyPath.h, строка 185 · prototype

```
UE_API FString FRigVMPropertyPath::GetHeadCPPType() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728083)

Комментарий исходника

```
Return the owner's native type. the owner can be a property or a struct.
```

<a id="sym-731079"></a>

## FRigVMPropertyPath::GetTailProperty

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyPath.h, строка 188 · prototype

```
UE_API const FProperty * FRigVMPropertyPath::GetTailProperty() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728084)

Комментарий исходника

```
Returns the property of the last segment
```

<a id="sym-731080"></a>

## FRigVMPropertyPath::GetData_Internal

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMPropertyPath.h, строка 196 · prototype

```
UE_API uint8 * FRigVMPropertyPath::GetData_Internal(uint8 * InPtr,const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728085)

Комментарий исходника

```
Internal traversal method
```

<a id="sym-731081"></a>

## FRigVMRegistry_NoLock::IsGlobalRegistry

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 58 · function

```
bool FRigVMRegistry_NoLock::IsGlobalRegistry() const
```

AST · строки 58–58

```
58 Возвращает bIsGlobalRegistry
```

<a id="sym-731082"></a>

## FRigVMRegistry_NoLock::GetHandle_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 61 · prototype

```
UE_API const FRigVMRegistryHandle & FRigVMRegistry_NoLock::GetHandle_NoLock() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728105)

Комментарий исходника

```
returns the handle referring to this hierarchy
```

<a id="sym-731083"></a>

## FRigVMRegistry_NoLock::GetHandle_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 62 · prototype

```
UE_API FRigVMRegistryHandle & FRigVMRegistry_NoLock::GetHandle_NoLock()
```

[Разбор связанной реализации](symbols-0729.md#sym-728106)

<a id="sym-731084"></a>

## FRigVMRegistry_NoLock::CreateLocalizedRegistry

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 65 · prototype

```
UE_API TSharedRef<FRigVMRegistry_NoLock> FRigVMRegistry_NoLock::CreateLocalizedRegistry()
```

[Разбор связанной реализации](symbols-0729.md#sym-728091)

Комментарий исходника

```
Constructor for a localized, independent registry
```

<a id="sym-731085"></a>

## FRigVMRegistry_NoLock::CloneLocalizedRegistry

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 68 · prototype

```
UE_API TSharedRef<FRigVMRegistry_NoLock> FRigVMRegistry_NoLock::CloneLocalizedRegistry(FRigVMRegistry_NoLock * InRegistry)
```

[Разбор связанной реализации](symbols-0729.md#sym-728092)

Комментарий исходника

```
Constructor for a localized, independent registry based on an existing registry
```

<a id="sym-731086"></a>

## FRigVMRegistry_NoLock::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 70 · prototype

```
FRigVMRegistry_NoLock::DECLARE_MULTICAST_DELEGATE(FOnRigVMRegistryChanged)
```

Явное объявление · строки 70–70

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRigVMRegistryChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-731087"></a>

## FRigVMRegistry_NoLock::~FRigVMRegistry_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 72 · prototype

```
UE_API FRigVMRegistry_NoLock::~FRigVMRegistry_NoLock()
```

[Разбор связанной реализации](symbols-0729.md#sym-728093)

<a id="sym-731088"></a>

## FRigVMRegistry_NoLock::AddReferencedObjects

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 75 · prototype

```
UE_API void FRigVMRegistry_NoLock::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0729.md#sym-728094)

Комментарий исходника

```
FGCObject overrides
```

<a id="sym-731089"></a>

## FRigVMRegistry_NoLock::GetReferencerName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 76 · prototype

```
UE_API FString FRigVMRegistry_NoLock::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728096)

<a id="sym-731090"></a>

## FRigVMRegistry_NoLock::Register_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 81 · prototype

```
UE_API void FRigVMRegistry_NoLock::Register_NoLock(const TCHAR * InName,FRigVMFunctionPtr InFunctionPtr,UScriptStruct * InStruct=nullptr,const TArray<FRigVMFunctionArgument> & InArguments=TArray<FRigVMFunctionArgument> ())
```

[Разбор связанной реализации](symbols-0729.md#sym-728169)

Комментарий исходника

```
Registers a function given its name.
The name will be the name of the struct and virtual method,
for example "FMyStruct::MyVirtualMethod"
```

<a id="sym-731091"></a>

## FRigVMRegistry_NoLock::RegisterCompiledInStruct_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 84 · prototype

```
UE_API void FRigVMRegistry_NoLock::RegisterCompiledInStruct_NoLock(UScriptStruct * InStruct,TConstArrayView<FRigVMCompiledInFunction> InFunctions)
```

[Разбор связанной реализации](symbols-0729.md#sym-728170)

Комментарий исходника

```
Register many functions, as if calling Register_NoLock in a loop
```

<a id="sym-731092"></a>

## FRigVMRegistry_NoLock::RemoveFunction_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 87 · prototype

```
UE_API bool FRigVMRegistry_NoLock::RemoveFunction_NoLock(int32 InFunctionIndex)
```

[Разбор связанной реализации](symbols-0729.md#sym-728171)

Комментарий исходника

```
This keeps the function index stable - but assigns an invalid function
```

<a id="sym-731093"></a>

## FRigVMRegistry_NoLock::RegisterFactory_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 90 · prototype

```
UE_API const FRigVMDispatchFactory * FRigVMRegistry_NoLock::RegisterFactory_NoLock(UScriptStruct * InFactoryStruct,const TArray<FRigVMTemplateArgumentInfo> & InArgumentInfos={})
```

[Разбор связанной реализации](symbols-0729.md#sym-728172)

Комментарий исходника

```
Registers a dispatch factory given its struct.
```

<a id="sym-731094"></a>

## FRigVMRegistry_NoLock::RemoveFactory_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 94 · prototype

```
UE_API bool FRigVMRegistry_NoLock::RemoveFactory_NoLock(UScriptStruct * InFactoryStruct)
```

[Разбор связанной реализации](symbols-0729.md#sym-728173)

Комментарий исходника

```
Unregisters a factory given its script struct.
This keeps the template index stable
```

<a id="sym-731095"></a>

## FRigVMRegistry_NoLock::RemoveTemplate_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 98 · prototype

```
UE_API bool FRigVMRegistry_NoLock::RemoveTemplate_NoLock(int32 InTemplateIndex)
```

[Разбор связанной реализации](symbols-0729.md#sym-728175)

Комментарий исходника

```
Unregisters a template given its index.
This keeps the template index stable - but assigns an invalid template
```

<a id="sym-731096"></a>

## FRigVMRegistry_NoLock::RegisterPredicate_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 101 · prototype

```
UE_API void FRigVMRegistry_NoLock::RegisterPredicate_NoLock(UScriptStruct * InStruct,const TCHAR * InName,const TArray<FRigVMFunctionArgument> & InArguments)
```

[Разбор связанной реализации](symbols-0729.md#sym-728176)

Комментарий исходника

```
Register a predicate contained in the input struct
```

<a id="sym-731097"></a>

## FRigVMRegistry_NoLock::RegisterObjectTypes_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 114 · prototype

```
UE_API void FRigVMRegistry_NoLock::RegisterObjectTypes_NoLock(TConstArrayView<TPair<UClass *,ERegisterObjectOperation>> InClasses)
```

[Разбор связанной реализации](symbols-0729.md#sym-728178)

Комментарий исходника

```
Register a set of allowed object types
```

<a id="sym-731098"></a>

## FRigVMRegistry_NoLock::RegisterStructTypes_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 117 · prototype

```
UE_API void FRigVMRegistry_NoLock::RegisterStructTypes_NoLock(TConstArrayView<UScriptStruct * > InStructs)
```

[Разбор связанной реализации](symbols-0729.md#sym-728179)

Комментарий исходника

```
Register a set of allowed struct types
```

<a id="sym-731099"></a>

## FRigVMRegistry_NoLock::RefreshEngineTypes_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 121 · prototype

```
UE_API void FRigVMRegistry_NoLock::RefreshEngineTypes_NoLock()
```

[Разбор связанной реализации](symbols-0729.md#sym-728111)

Комментарий исходника

```
Refreshes the list and finds the function pointers
based on the names.
```

<a id="sym-731100"></a>

## FRigVMRegistry_NoLock::RefreshFunctionsAndDispatches_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 124 · prototype

```
UE_API bool FRigVMRegistry_NoLock::RefreshFunctionsAndDispatches_NoLock()
```

[Разбор связанной реализации](symbols-0729.md#sym-728112)

Комментарий исходника

```
Refreshes the registered functions and dispatches.
```

<a id="sym-731101"></a>

## FRigVMRegistry_NoLock::RefreshEngineTypesIfRequired_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 128 · prototype

```
UE_API void FRigVMRegistry_NoLock::RefreshEngineTypesIfRequired_NoLock()
```

[Разбор связанной реализации](symbols-0729.md#sym-728110)

Комментарий исходника

```
Refreshes the list and finds the function pointers
based on the names.
```

<a id="sym-731102"></a>

## FRigVMRegistry_NoLock::OnCleanupUnloadingObjects_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 131 · prototype

```
UE_API bool FRigVMRegistry_NoLock::OnCleanupUnloadingObjects_NoLock(const TArrayView<UObject * > InObjects)
```

[Разбор связанной реализации](symbols-0729.md#sym-728113)

Комментарий исходника

```
Update the registry when old types are being unloaded
```

<a id="sym-731103"></a>

## FRigVMRegistry_NoLock::OnAssetRenamed_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 134 · prototype

```
UE_API void FRigVMRegistry_NoLock::OnAssetRenamed_NoLock(const FAssetData & InAssetData,const FString & InOldObjectPath)
```

[Разбор связанной реализации](symbols-0729.md#sym-728114)

Комментарий исходника

```
Update the registry when types are renamed
```

<a id="sym-731104"></a>

## FRigVMRegistry_NoLock::OnAssetRemoved_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 137 · prototype

```
UE_API bool FRigVMRegistry_NoLock::OnAssetRemoved_NoLock(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0729.md#sym-728115)

Комментарий исходника

```
Update the registry when old types are removed
```

<a id="sym-731105"></a>

## FRigVMRegistry_NoLock::GetPluginModulePrefixes

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 140 · prototype

```
UE_API TArray<FString> FRigVMRegistry_NoLock::GetPluginModulePrefixes(const IPlugin & InPlugin)
```

[Разбор связанной реализации](symbols-0729.md#sym-728117)

Комментарий исходника

```
Returns the prefixes for all modules within a plugin
```

<a id="sym-731106"></a>

## FRigVMRegistry_NoLock::IsWithinPlugin

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 143 · prototype

```
UE_API bool FRigVMRegistry_NoLock::IsWithinPlugin(const IPlugin & InPlugin,const UObject * InObject)
```

[Разбор связанной реализации](symbols-0729.md#sym-728118)

Комментарий исходника

```
Returns true if a given object is part of a plugin
```

<a id="sym-731107"></a>

## FRigVMRegistry_NoLock::IsWithinPlugin

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 146 · prototype

```
UE_API bool FRigVMRegistry_NoLock::IsWithinPlugin(const TArray<FString> & InModulePrefixes,const UObject * InObject)
```

[Разбор связанной реализации](symbols-0729.md#sym-728119)

Комментарий исходника

```
Returns true if a given object is part of a plugin object path
```

<a id="sym-731108"></a>

## FRigVMRegistry_NoLock::OnPluginLoaded_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 149 · prototype

```
UE_API bool FRigVMRegistry_NoLock::OnPluginLoaded_NoLock(IPlugin & InPlugin)
```

[Разбор связанной реализации](symbols-0729.md#sym-728116)

Комментарий исходника

```
May add factories and unit functions declared in the plugin
```

<a id="sym-731109"></a>

## FRigVMRegistry_NoLock::OnPluginUnloaded_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 152 · prototype

```
UE_API bool FRigVMRegistry_NoLock::OnPluginUnloaded_NoLock(IPlugin & InPlugin)
```

[Разбор связанной реализации](symbols-0729.md#sym-728120)

Комментарий исходника

```
Removes all types associated with a plugin that's being unloaded.
```

<a id="sym-731110"></a>

## FRigVMRegistry_NoLock::OnModulesUnloaded_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 155 · prototype

```
UE_API bool FRigVMRegistry_NoLock::OnModulesUnloaded_NoLock(TConstArrayView<FName> ModuleNames)
```

[Разбор связанной реализации](symbols-0729.md#sym-728121)

Комментарий исходника

```
Removes all types associated with modules that are being unloaded.
```

<a id="sym-731111"></a>

## FRigVMRegistry_NoLock::OnAnimationAttributeTypesChanged_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 159 · prototype

```
UE_API void FRigVMRegistry_NoLock::OnAnimationAttributeTypesChanged_NoLock(const UScriptStruct * InStruct,bool bIsAdded)
```

[Разбор связанной реализации](symbols-0729.md#sym-728127)

Комментарий исходника

```
Update the registry when new types are added to the attribute system so that they can be selected
on Attribute Nodes
```

<a id="sym-731112"></a>

## FRigVMRegistry_NoLock::Reset_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 162 · prototype

```
UE_API void FRigVMRegistry_NoLock::Reset_NoLock()
```

[Разбор связанной реализации](symbols-0729.md#sym-728128)

Комментарий исходника

```
Clear the registry
```

<a id="sym-731113"></a>

## FRigVMRegistry_NoLock::Serialize_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 165 · prototype

```
UE_API void FRigVMRegistry_NoLock::Serialize_NoLock(FArchive & Ar,const UObject * Owner=nullptr)
```

[Разбор связанной реализации](symbols-0729.md#sym-728109)

Комментарий исходника

```
Serializes the registry to an archive. This throws for the global registry.
```

<a id="sym-731114"></a>

## FRigVMRegistry_NoLock::FindOrAddType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 169 · prototype

```
UE_API TRigVMTypeIndex FRigVMRegistry_NoLock::FindOrAddType_NoLock(const FRigVMTemplateArgumentType & InType,bool bForce=false)
```

[Разбор связанной реализации](symbols-0729.md#sym-728129)

Комментарий исходника

```
Adds a type if it doesn't exist yet and returns its index.
This function is thread-safe
```

<a id="sym-731115"></a>

## FRigVMRegistry_NoLock::RemoveType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 173 · prototype

```
UE_API bool FRigVMRegistry_NoLock::RemoveType_NoLock(const FSoftObjectPath & InObjectPath)
```

[Разбор связанной реализации](symbols-0729.md#sym-728133)

Комментарий исходника

```
Removes a type from the registry, and updates all dependent templates
which also creates invalid permutations in templates that we should ignore
```

<a id="sym-731116"></a>

## FRigVMRegistry_NoLock::RemoveType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 177 · prototype

```
UE_API bool FRigVMRegistry_NoLock::RemoveType_NoLock(TRigVMTypeIndex InTypeIndex)
```

[Разбор связанной реализации](symbols-0729.md#sym-728134)

Комментарий исходника

```
Removes a type from the registry, and updates all dependent templates
which also creates invalid permutations in templates that we should ignore
```

<a id="sym-731117"></a>

## FRigVMRegistry_NoLock::GetTypeIndex_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 180 · prototype

```
UE_API TRigVMTypeIndex FRigVMRegistry_NoLock::GetTypeIndex_NoLock(const FRigVMTemplateArgumentType & InType) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728146)

Комментарий исходника

```
Returns the type index given a type
```

<a id="sym-731118"></a>

## FRigVMRegistry_NoLock::GetTypeIndex_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 183 · function

```
TRigVMTypeIndex FRigVMRegistry_NoLock::GetTypeIndex_NoLock(const FName & InCPPType,UObject * InCPPTypeObject) const
```

AST · строки 183–186

```
185 Возвращает GetTypeIndex_NoLock(FRigVMTemplateArgumentType(InCPPType, InCPPTypeObject))
```

<a id="sym-731119"></a>

## FRigVMRegistry_NoLock::GetTypeIndex_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 193 · function

```
TRigVMTypeIndex FRigVMRegistry_NoLock::GetTypeIndex_NoLock(bool bAsArray=false) const
```

AST · строки 193–201

```
195 Объявляет — FRigVMTemplateArgumentType Type(StaticEnum<T>());
196 Если (bAsArray)
198   Вызывает Type.ConvertToArray()
200 Возвращает GetTypeIndex_NoLock(Type)
```

<a id="sym-731120"></a>

## FRigVMRegistry_NoLock::GetTypeIndex_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 208 · function

```
TRigVMTypeIndex FRigVMRegistry_NoLock::GetTypeIndex_NoLock(bool bAsArray=false) const
```

AST · строки 208–216

```
210 Объявляет — FRigVMTemplateArgumentType Type(TBaseStructure<T>::Get());
211 Если (bAsArray)
213   Вызывает Type.ConvertToArray()
215 Возвращает GetTypeIndex_NoLock(Type)
```

<a id="sym-731121"></a>

## FRigVMRegistry_NoLock::GetTypeIndex_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 223 · function

```
TRigVMTypeIndex FRigVMRegistry_NoLock::GetTypeIndex_NoLock(bool bAsArray=false) const
```

AST · строки 223–231

```
225 Объявляет — FRigVMTemplateArgumentType Type(T::StaticStruct());
226 Если (bAsArray)
228   Вызывает Type.ConvertToArray()
230 Возвращает GetTypeIndex_NoLock(Type)
```

<a id="sym-731122"></a>

## FRigVMRegistry_NoLock::GetTypeIndex_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 238 · function

```
TRigVMTypeIndex FRigVMRegistry_NoLock::GetTypeIndex_NoLock(bool bAsArray=false) const
```

AST · строки 238–246

```
240 Объявляет — FRigVMTemplateArgumentType Type(T::StaticClass(), RigVMTypeUtils::EClassArgType::AsObject);
241 Если (bAsArray)
243   Вызывает Type.ConvertToArray()
245 Возвращает GetTypeIndex_NoLock(Type)
```

<a id="sym-731123"></a>

## FRigVMRegistry_NoLock::GetType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 249 · prototype

```
UE_API const FRigVMTemplateArgumentType & FRigVMRegistry_NoLock::GetType_NoLock(TRigVMTypeIndex InTypeIndex) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728147)

Комментарий исходника

```
Returns the type given its index
```

<a id="sym-731124"></a>

## FRigVMRegistry_NoLock::NumTypes_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 252 · function

```
int32 FRigVMRegistry_NoLock::NumTypes_NoLock() const
```

Возвращает результат Types.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–252

```
252 Возвращает Types.Num()
```

<a id="sym-731125"></a>

## FRigVMRegistry_NoLock::FindTypeFromCPPType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 255 · prototype

```
UE_API const FRigVMTemplateArgumentType & FRigVMRegistry_NoLock::FindTypeFromCPPType_NoLock(const FString & InCPPType) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728148)

Комментарий исходника

```
Returns the type given only its cpp type
```

<a id="sym-731126"></a>

## FRigVMRegistry_NoLock::GetTypeIndexFromCPPType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 258 · prototype

```
UE_API TRigVMTypeIndex FRigVMRegistry_NoLock::GetTypeIndexFromCPPType_NoLock(const FString & InCPPType) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728149)

Комментарий исходника

```
Returns the type index given only its cpp type
```

<a id="sym-731127"></a>

## FRigVMRegistry_NoLock::IsArrayType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 261 · prototype

```
UE_API bool FRigVMRegistry_NoLock::IsArrayType_NoLock(TRigVMTypeIndex InTypeIndex) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728152)

Комментарий исходника

```
Returns true if the type is an array
```

<a id="sym-731128"></a>

## FRigVMRegistry_NoLock::IsExecuteType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 264 · prototype

```
UE_API bool FRigVMRegistry_NoLock::IsExecuteType_NoLock(TRigVMTypeIndex InTypeIndex) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728153)

Комментарий исходника

```
Returns true if the type is an execute type
```

<a id="sym-731129"></a>

## FRigVMRegistry_NoLock::ConvertExecuteContextToBaseType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 267 · prototype

```
UE_API bool FRigVMRegistry_NoLock::ConvertExecuteContextToBaseType_NoLock(TRigVMTypeIndex & InOutTypeIndex) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728154)

Комментарий исходника

```
Converts the given execute context type to the base execute context type
```

<a id="sym-731130"></a>

## FRigVMRegistry_NoLock::GetArrayDimensionsForType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 270 · prototype

```
UE_API int32 FRigVMRegistry_NoLock::GetArrayDimensionsForType_NoLock(TRigVMTypeIndex InTypeIndex) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728155)

Комментарий исходника

```
Returns the dimensions of the array
```

<a id="sym-731131"></a>

## FRigVMRegistry_NoLock::IsWildCardType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 273 · prototype

```
UE_API bool FRigVMRegistry_NoLock::IsWildCardType_NoLock(TRigVMTypeIndex InTypeIndex) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728156)

Комментарий исходника

```
Returns true if the type is a wildcard type
```

<a id="sym-731132"></a>

## FRigVMRegistry_NoLock::CanMatchTypes_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 276 · prototype

```
UE_API bool FRigVMRegistry_NoLock::CanMatchTypes_NoLock(TRigVMTypeIndex InTypeIndexA,TRigVMTypeIndex InTypeIndexB,bool bAllowFloatingPointCasts) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728157)

Комментарий исходника

```
Returns true if the types can be matched.
```

<a id="sym-731133"></a>

## FRigVMRegistry_NoLock::GetCompatibleTypes_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 279 · prototype

```
UE_API const TArray<TRigVMTypeIndex> & FRigVMRegistry_NoLock::GetCompatibleTypes_NoLock(TRigVMTypeIndex InTypeIndex) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728158)

Комментарий исходника

```
Returns the list of compatible types for a given type
```

<a id="sym-731134"></a>

## FRigVMRegistry_NoLock::GetTypesForCategory_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 282 · prototype

```
UE_API const TArray<TRigVMTypeIndex> & FRigVMRegistry_NoLock::GetTypesForCategory_NoLock(FRigVMTemplateArgument::ETypeCategory InCategory) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728159)

Комментарий исходника

```
Returns all compatible types given a category
```

<a id="sym-731135"></a>

## FRigVMRegistry_NoLock::GetArrayTypeFromBaseTypeIndex_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 285 · prototype

```
UE_API TRigVMTypeIndex FRigVMRegistry_NoLock::GetArrayTypeFromBaseTypeIndex_NoLock(TRigVMTypeIndex InTypeIndex) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728160)

Комментарий исходника

```
Returns the type index of the array matching the given element type index
```

<a id="sym-731136"></a>

## FRigVMRegistry_NoLock::GetBaseTypeFromArrayTypeIndex_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 288 · prototype

```
UE_API TRigVMTypeIndex FRigVMRegistry_NoLock::GetBaseTypeFromArrayTypeIndex_NoLock(TRigVMTypeIndex InTypeIndex) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728161)

Комментарий исходника

```
Returns the type index of the element matching the given array type index
```

<a id="sym-731137"></a>

## FRigVMRegistry_NoLock::IsSpecificallyAllowedType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 291 · prototype

```
UE_API bool FRigVMRegistry_NoLock::IsSpecificallyAllowedType_NoLock(const UObject * InObject) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728162)

Комментарий исходника

```
Returns true if the given type is specifically allowed
```

<a id="sym-731138"></a>

## FRigVMRegistry_NoLock::AddSpecificallyAllowedType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 294 · prototype

```
UE_API void FRigVMRegistry_NoLock::AddSpecificallyAllowedType_NoLock(const UObject * InObject)
```

[Разбор связанной реализации](symbols-0729.md#sym-728163)

Комментарий исходника

```
Sets a given type as specifically allowed
```

<a id="sym-731139"></a>

## FRigVMRegistry_NoLock::FindFunction_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 297 · prototype

```
UE_API const FRigVMFunction * FRigVMRegistry_NoLock::FindFunction_NoLock(const TCHAR * InName,const FRigVMUserDefinedTypeResolver & InTypeResolver=FRigVMUserDefinedTypeResolver ()) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728180)

Комментарий исходника

```
Returns the function given its name (or nullptr)
```

<a id="sym-731140"></a>

## FRigVMRegistry_NoLock::FindFunction_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 300 · prototype

```
UE_API const FRigVMFunction * FRigVMRegistry_NoLock::FindFunction_NoLock(UScriptStruct * InStruct,const TCHAR * InName,const FRigVMUserDefinedTypeResolver & InResolvalInfo=FRigVMUserDefinedTypeResolver ()) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728181)

Комментарий исходника

```
Returns the function given its backing up struct and method name
```

<a id="sym-731141"></a>

## FRigVMRegistry_NoLock::GetFunctions_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 303 · prototype

```
UE_API const TChunkedArray<FRigVMFunction> & FRigVMRegistry_NoLock::GetFunctions_NoLock() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728182)

Комментарий исходника

```
Returns all current RigVM functions
```

<a id="sym-731142"></a>

## FRigVMRegistry_NoLock::FindTemplate_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 306 · prototype

```
UE_API const FRigVMTemplate * FRigVMRegistry_NoLock::FindTemplate_NoLock(const FName & InNotation,bool bIncludeDeprecated=false,bool bRemapToCoreDispatch=true) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728183)

Комментарий исходника

```
Returns a template pointer given its notation (or nullptr)
```

<a id="sym-731143"></a>

## FRigVMRegistry_NoLock::GetTemplates_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 309 · prototype

```
UE_API const TChunkedArray<FRigVMTemplate> & FRigVMRegistry_NoLock::GetTemplates_NoLock() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728184)

Комментарий исходника

```
Returns all current RigVM functions
```

<a id="sym-731144"></a>

## FRigVMRegistry_NoLock::GetOrAddTemplateFromArguments_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 312 · prototype

```
UE_API const FRigVMTemplate * FRigVMRegistry_NoLock::GetOrAddTemplateFromArguments_NoLock(const FName & InName,const TArray<FRigVMTemplateArgumentInfo> & InInfos,const FRigVMTemplateDelegates & InDelegates)
```

[Разбор связанной реализации](symbols-0729.md#sym-728185)

Комментарий исходника

```
Defines and retrieves a template given its arguments
```

<a id="sym-731145"></a>

## FRigVMRegistry_NoLock::AddTemplateFromArguments_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 318 · prototype

```
UE_API const FRigVMTemplate * FRigVMRegistry_NoLock::AddTemplateFromArguments_NoLock(const FName & InName,const TArray<FRigVMTemplateArgumentInfo> & InInfos,const FRigVMTemplateDelegates & InDelegates)
```

[Разбор связанной реализации](symbols-0729.md#sym-728186)

Комментарий исходника

```
Adds a new template given its arguments
```

<a id="sym-731146"></a>

## FRigVMRegistry_NoLock::FindDispatchFactory_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 324 · prototype

```
UE_API FRigVMDispatchFactory * FRigVMRegistry_NoLock::FindDispatchFactory_NoLock(const FName & InFactoryName) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728187)

Комментарий исходника

```
Returns a dispatch factory given its name (or nullptr)
```

<a id="sym-731147"></a>

## FRigVMRegistry_NoLock::FindOrAddDispatchFactory_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 327 · prototype

```
UE_API FRigVMDispatchFactory * FRigVMRegistry_NoLock::FindOrAddDispatchFactory_NoLock(UScriptStruct * InFactoryStruct)
```

[Разбор связанной реализации](symbols-0729.md#sym-728188)

Комментарий исходника

```
Returns a dispatch factory given its static struct (or nullptr)
```

<a id="sym-731148"></a>

## FRigVMRegistry_NoLock::FindOrAddDispatchFactory_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 334 · function

```
FRigVMDispatchFactory * FRigVMRegistry_NoLock::FindOrAddDispatchFactory_NoLock()
```

AST · строки 334–337

```
336 Возвращает FindOrAddDispatchFactory_NoLock(T::StaticStruct())
```

<a id="sym-731149"></a>

## FRigVMRegistry_NoLock::FindOrAddSingletonDispatchFunction_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 340 · prototype

```
UE_API FString FRigVMRegistry_NoLock::FindOrAddSingletonDispatchFunction_NoLock(UScriptStruct * InFactoryStruct)
```

[Разбор связанной реализации](symbols-0729.md#sym-728189)

Комментарий исходника

```
Returns a dispatch factory's singleton function name if that exists
```

<a id="sym-731150"></a>

## FRigVMRegistry_NoLock::FindOrAddSingletonDispatchFunction_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 347 · function

```
FString FRigVMRegistry_NoLock::FindOrAddSingletonDispatchFunction_NoLock()
```

AST · строки 347–350

```
349 Возвращает FindOrAddSingletonDispatchFunction_NoLock(T::StaticStruct())
```

<a id="sym-731151"></a>

## FRigVMRegistry_NoLock::GetFactories_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 353 · prototype

```
UE_API const TArray<FRigVMDispatchFactory * > & FRigVMRegistry_NoLock::GetFactories_NoLock() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728190)

Комментарий исходника

```
Returns all dispatch factories
```

<a id="sym-731152"></a>

## FRigVMRegistry_NoLock::GetPredicatesForStruct_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 356 · prototype

```
UE_API const TArray<FRigVMFunction> * FRigVMRegistry_NoLock::GetPredicatesForStruct_NoLock(const FName & InStructName) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728191)

Комментарий исходника

```
Given a struct name, return the predicates
```

<a id="sym-731153"></a>

## FRigVMRegistry_NoLock::GetMathTypes

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 358 · prototype

```
UE_API const TArray<UScriptStruct * > & FRigVMRegistry_NoLock::GetMathTypes()
```

[Разбор связанной реализации](symbols-0729.md#sym-728097)

<a id="sym-731154"></a>

## FRigVMRegistry_NoLock::GetHashForType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 362 · prototype

```
UE_API uint32 FRigVMRegistry_NoLock::GetHashForType_NoLock(TRigVMTypeIndex InTypeIndex) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728098)

Комментарий исходника

```
Returns a unique hash per type index
```

<a id="sym-731155"></a>

## FRigVMRegistry_NoLock::GetHashForScriptStruct_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 363 · prototype

```
UE_API uint32 FRigVMRegistry_NoLock::GetHashForScriptStruct_NoLock(const UScriptStruct * InScriptStruct,bool bCheckTypeIndex=true) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728099)

<a id="sym-731156"></a>

## FRigVMRegistry_NoLock::GetHashForStruct_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 364 · prototype

```
UE_API uint32 FRigVMRegistry_NoLock::GetHashForStruct_NoLock(const UStruct * InStruct) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728100)

<a id="sym-731157"></a>

## FRigVMRegistry_NoLock::GetHashForEnum_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 365 · prototype

```
UE_API uint32 FRigVMRegistry_NoLock::GetHashForEnum_NoLock(const UEnum * InEnum,bool bCheckTypeIndex=true) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728101)

<a id="sym-731158"></a>

## FRigVMRegistry_NoLock::GetHashForProperty_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 366 · prototype

```
UE_API uint32 FRigVMRegistry_NoLock::GetHashForProperty_NoLock(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728102)

<a id="sym-731159"></a>

## FRigVMRegistry_NoLock::RebuildRegistry_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 368 · prototype

```
UE_API void FRigVMRegistry_NoLock::RebuildRegistry_NoLock()
```

[Разбор связанной реализации](symbols-0729.md#sym-728103)

<a id="sym-731160"></a>

## FRigVMRegistry_NoLock::OnEngineInit

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 372 · prototype

```
UE_API void FRigVMRegistry_NoLock::OnEngineInit()
```

[Разбор связанной реализации](symbols-0729.md#sym-728136)

<a id="sym-731161"></a>

## FRigVMRegistry_NoLock::FRigVMRegistry_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 377 · prototype

```
UE_API FRigVMRegistry_NoLock::FRigVMRegistry_NoLock(bool InIsGlobalRegistry)
```

[Разбор связанной реализации](symbols-0729.md#sym-728090)

<a id="sym-731162"></a>

## FRigVMRegistry_NoLock::FRigVMRegistry_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 380 · prototype

```
FRigVMRegistry_NoLock::FRigVMRegistry_NoLock(const FRigVMRegistry_NoLock &)
```

Комментарий исходника

```
disable copy constructor
```

<a id="sym-731163"></a>

## FRigVMRegistry_NoLock::operator =

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 382 · prototype

```
FRigVMRegistry_NoLock & FRigVMRegistry_NoLock::operator =(const FRigVMRegistry_NoLock & InOther)
```

Явное объявление · строки 382–382

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-731164"></a>

## FRigVMRegistry_NoLock::FTypeInfo::FTypeInfo

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 386 · function

```
FRigVMRegistry_NoLock::FTypeInfo::FTypeInfo()
```

AST · строки 386–393

```
387 Инициализирует — : Type() , BaseTypeIndex(INDEX_NONE) , ArrayTypeIndex(INDEX_NONE) , bIsArray(false) , bIsExecute(false) , Hash(UINT32_MAX)
393 Пустое тело функции.
```

<a id="sym-731165"></a>

## FRigVMRegistry_NoLock::FTypeInfo::Serialize_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 402 · prototype

```
void FRigVMRegistry_NoLock::FTypeInfo::Serialize_NoLock(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0729.md#sym-728104)

<a id="sym-731166"></a>

## FRigVMRegistry_NoLock::FTypeInfo::IsUnknownType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 404 · function

```
bool FRigVMRegistry_NoLock::FTypeInfo::IsUnknownType() const
```

Возвращает результат Type.IsUnknownType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 404–407

```
406 Возвращает Type.IsUnknownType()
```

<a id="sym-731167"></a>

## FRigVMRegistry_NoLock::InitializeBaseTypes_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 411 · prototype

```
UE_API void FRigVMRegistry_NoLock::InitializeBaseTypes_NoLock()
```

[Разбор связанной реализации](symbols-0729.md#sym-728107)

Комментарий исходника

```
Initialize the base types
```

<a id="sym-731168"></a>

## FRigVMRegistry_NoLock::DisallowedFlags

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 413 · function

```
EObjectFlags FRigVMRegistry_NoLock::DisallowedFlags()
```

AST · строки 413–416

```
415 Возвращает RF_BeginDestroyed | RF_FinishDestroyed
```

<a id="sym-731169"></a>

## FRigVMRegistry_NoLock::NeededFlags

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 418 · function

```
EObjectFlags FRigVMRegistry_NoLock::NeededFlags()
```

AST · строки 418–421

```
420 Возвращает RF_Public
```

<a id="sym-731170"></a>

## FRigVMRegistry_NoLock::OnModulesUnloadedInternal

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 423 · prototype

```
UE_API bool FRigVMRegistry_NoLock::OnModulesUnloadedInternal(const TArray<FString> & ModulePrefixes)
```

[Разбор связанной реализации](symbols-0729.md#sym-728124)

<a id="sym-731171"></a>

## FRigVMRegistry_NoLock::IsAllowedType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 425 · prototype

```
UE_API bool FRigVMRegistry_NoLock::IsAllowedType_NoLock(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728164)

<a id="sym-731172"></a>

## FRigVMRegistry_NoLock::IsAllowedType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 426 · prototype

```
UE_API bool FRigVMRegistry_NoLock::IsAllowedType_NoLock(const UEnum * InEnum) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728165)

<a id="sym-731173"></a>

## FRigVMRegistry_NoLock::IsAllowedType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 427 · prototype

```
UE_API bool FRigVMRegistry_NoLock::IsAllowedType_NoLock(const UStruct * InStruct) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728166)

<a id="sym-731174"></a>

## FRigVMRegistry_NoLock::IsAllowedType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 428 · prototype

```
UE_API bool FRigVMRegistry_NoLock::IsAllowedType_NoLock(const UClass * InClass) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728167)

<a id="sym-731175"></a>

## FRigVMRegistry_NoLock::IsTypeOfByName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 429 · prototype

```
UE_API bool FRigVMRegistry_NoLock::IsTypeOfByName(const UObject * InObject,const FName & InName)
```

[Разбор связанной реализации](symbols-0729.md#sym-728168)

<a id="sym-731176"></a>

## FRigVMRegistry_NoLock::RegisterTypeInCategory_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 431 · prototype

```
UE_API void FRigVMRegistry_NoLock::RegisterTypeInCategory_NoLock(const FRigVMTemplateArgument::ETypeCategory InCategory,const TRigVMTypeIndex InTypeIndex)
```

[Разбор связанной реализации](symbols-0729.md#sym-728131)

<a id="sym-731177"></a>

## FRigVMRegistry_NoLock::PropagateTypeAddedToCategory_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 432 · prototype

```
UE_API void FRigVMRegistry_NoLock::PropagateTypeAddedToCategory_NoLock(const FRigVMTemplateArgument::ETypeCategory InCategory,const TRigVMTypeIndex InTypeIndex)
```

[Разбор связанной реализации](symbols-0729.md#sym-728132)

<a id="sym-731178"></a>

## FRigVMRegistry_NoLock::RemoveTypeInCategory_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 433 · prototype

```
UE_API void FRigVMRegistry_NoLock::RemoveTypeInCategory_NoLock(FRigVMTemplateArgument::ETypeCategory InCategory,TRigVMTypeIndex InTypeIndex)
```

[Разбор связанной реализации](symbols-0729.md#sym-728135)

<a id="sym-731179"></a>

## FRigVMRegistry_RWLock::FConditionalScopeLock::FConditionalScopeLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 534 · function

```
UE_NODISCARD_CTOR FRigVMRegistry_RWLock::FConditionalScopeLock::FConditionalScopeLock(const FRigVMRegistry_RWLock & InRegistry,ELockType InLockType,bool bInLockEnabled=true)
```

Границы Ctags с фрагментами · строки 534–599

```
539 Если (!bLockEnabled)
541   Завершает вызов без значения
544 Вызывает checkSlow(DesiredLockType == LockType_Read || DesiredLockType == LockType_Write)
547 Если (DesiredLockType == LockType_Read)
550   Если (Registry->WriteLockOwnerThread == FPlatformTLS::GetCurrentThreadId())
552     Записывает в bLockEnabled значение false
553     Завершает вызов без значения
556   Вызывает Registry->Lock.ReadLock()
558 Иначе
558   Если (DesiredLockType == LockType_Write)
560     Вызывает Registry->Lock.WriteLock()
561     Операция — UE_AUTORTFM_OPEN { Registry->WriteLockOwnerThread.store(FPlatformTLS::GetCurrentThreadId()); }
568 Объявляет — int32 CurrentLockCount = 0;
569 Операция — UE_AUTORTFM_OPEN { CurrentLockCount = ++Registry->LockCount; }
575 Вызывает AutoRTFM::PushOnAbortHandler(Registry, [Registry = this->Registry] { int32 RollbackLockCount = --Registry->LockCount; // If we are rolling back the initial lock, invalidate the lock type. if (RollbackLockCount == 0) { Registry->LockType.store(LockType_Invalid); } })
586 Если (CurrentLockCount == 1)
589   Операция — UE_AUTORTFM_OPEN { Registry->LockType.store(DesiredLockType); }
594 Иначе
597   Вызывает ensure(DesiredLockType != LockType_Write)
```

<a id="sym-731180"></a>

## FRigVMRegistry_RWLock::FConditionalScopeLock::FConditionalScopeLock::__anon93920b700102

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 576 · function

```
FRigVMRegistry_RWLock::FConditionalScopeLock::FConditionalScopeLock::__anon93920b700102
```

Лямбда AST · строки 576–584

```
575 Захват лямбды — [Registry = this->Registry]
577 Объявляет — int32 RollbackLockCount = --Registry->LockCount;
580 Если (RollbackLockCount == 0)
582   Вызывает Registry->LockType.store(LockType_Invalid)
```

<a id="sym-731181"></a>

## FRigVMRegistry_RWLock::FConditionalScopeLock::~FConditionalScopeLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 601 · function

```
FRigVMRegistry_RWLock::FConditionalScopeLock::~FConditionalScopeLock()
```

AST с фрагментами · строки 601–646

```
603 Если (!bLockEnabled)
605   Завершает вызов без значения
609 Объявляет — int32 CurrentLockCount = 0;
610 Операция — UE_AUTORTFM_OPEN { CurrentLockCount = --Registry->LockCount; }
616 Вызывает AutoRTFM::PopOnAbortHandler(Registry)
619 Если (CurrentLockCount == 0)
621   Операция — UE_AUTORTFM_OPEN { Registry->LockType.store(LockType_Invalid); }
628 Если (DesiredLockType == LockType_Read)
630   Вызывает ensure(CurrentLockCount >= 0)
633   Вызывает ensure (Registry->WriteLockOwnerThread != FPlatformTLS::GetCurrentThreadId())
635   Вызывает Registry->Lock.ReadUnlock()
637 Иначе
637   Если (DesiredLockType == LockType_Write)
639     Вызывает ensure(CurrentLockCount == 0)
640     Операция — UE_AUTORTFM_OPEN { Registry->WriteLockOwnerThread.store(static_cast<uint32>(-1)); }
644     Вызывает Registry->Lock.WriteUnlock()
```

<a id="sym-731182"></a>

## FRigVMRegistry_RWLock::FConditionalScopeLock::GetRegistry

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 648 · function

```
FRigVMRegistry_NoLock & FRigVMRegistry_RWLock::FConditionalScopeLock::GetRegistry()
```

Границы Ctags · строки 648–651

```
650 Возвращает *Registry
```

<a id="sym-731183"></a>

## FRigVMRegistry_RWLock::FConditionalScopeLock::GetRegistry

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 653 · function

```
const FRigVMRegistry_NoLock & FRigVMRegistry_RWLock::FConditionalScopeLock::GetRegistry() const
```

Границы Ctags · строки 653–656

```
655 Возвращает *Registry
```

<a id="sym-731184"></a>

## FRigVMRegistry_RWLock::FConditionalScopeLock::UE_NONCOPYABLE

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 662 · prototype

```
FRigVMRegistry_RWLock::FConditionalScopeLock::UE_NONCOPYABLE(FConditionalScopeLock)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-731185"></a>

## FRigVMRegistry_RWLock::FConditionalReadScopeLock::FConditionalReadScopeLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 670 · function

```
UE_NODISCARD_CTOR FRigVMRegistry_RWLock::FConditionalReadScopeLock::FConditionalReadScopeLock(const FRigVMRegistry_RWLock & InRegistry,bool bInLockEnabled=true)
```

Границы Ctags · строки 670–673

```
672 Пустое тело функции.
```

<a id="sym-731186"></a>

## FRigVMRegistry_RWLock::FConditionalReadScopeLock::FConditionalReadScopeLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 675 · function

```
UE_NODISCARD_CTOR FRigVMRegistry_RWLock::FConditionalReadScopeLock::FConditionalReadScopeLock(bool bInLockEnabled=true)
```

AST · строки 675–678

```
677 Пустое тело функции.
```

<a id="sym-731187"></a>

## FRigVMRegistry_RWLock::FConditionalReadScopeLock::UE_NONCOPYABLE

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 680 · prototype

```
FRigVMRegistry_RWLock::FConditionalReadScopeLock::UE_NONCOPYABLE(FConditionalReadScopeLock)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-731188"></a>

## FRigVMRegistry_RWLock::FConditionalWriteScopeLock::FConditionalWriteScopeLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 686 · function

```
UE_NODISCARD_CTOR FRigVMRegistry_RWLock::FConditionalWriteScopeLock::FConditionalWriteScopeLock(const FRigVMRegistry_RWLock & InRegistry,bool bInLockEnabled=true)
```

Границы Ctags · строки 686–689

```
688 Пустое тело функции.
```

<a id="sym-731189"></a>

## FRigVMRegistry_RWLock::FConditionalWriteScopeLock::FConditionalWriteScopeLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 691 · function

```
UE_NODISCARD_CTOR FRigVMRegistry_RWLock::FConditionalWriteScopeLock::FConditionalWriteScopeLock(bool bInLockEnabled=true)
```

AST · строки 691–694

```
693 Пустое тело функции.
```

<a id="sym-731190"></a>

## FRigVMRegistry_RWLock::FConditionalWriteScopeLock::UE_NONCOPYABLE

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 696 · prototype

```
FRigVMRegistry_RWLock::FConditionalWriteScopeLock::UE_NONCOPYABLE(FConditionalWriteScopeLock)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-731191"></a>

## FRigVMRegistry_RWLock::FSuspendPluginUnmounting::FSuspendPluginUnmounting

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 702 · function

```
UE_NODISCARD_CTOR FRigVMRegistry_RWLock::FSuspendPluginUnmounting::FSuspendPluginUnmounting()
```

Передаёт управление SuspendGlobalUnmount без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 702–702

```
702 Вызывает SuspendGlobalUnmount()
```

<a id="sym-731192"></a>

## FRigVMRegistry_RWLock::FSuspendPluginUnmounting::~FSuspendPluginUnmounting

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 703 · function

```
FRigVMRegistry_RWLock::FSuspendPluginUnmounting::~FSuspendPluginUnmounting()
```

Передаёт управление ResumeGlobalUnmount без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 703–703

```
703 Вызывает ResumeGlobalUnmount()
```

<a id="sym-731193"></a>

## FRigVMRegistry_RWLock::Get

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 707 · prototype

```
FRigVMRegistry_RWLock & FRigVMRegistry_RWLock::Get()
```

[Разбор связанной реализации](symbols-0729.md#sym-728137)

Комментарий исходника

```
Returns the singleton registry
```

<a id="sym-731194"></a>

## FRigVMRegistry_RWLock::Get

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 709 · prototype

```
FRigVMRegistry_NoLock & FRigVMRegistry_RWLock::Get(ELockType InLockType)
```

Явное объявление · строки 709–709

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-731195"></a>

## FRigVMRegistry_RWLock::GetForRead

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 710 · prototype

```
const FRigVMRegistry_NoLock & FRigVMRegistry_RWLock::GetForRead()
```

Явное объявление · строки 710–710

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-731196"></a>

## FRigVMRegistry_RWLock::GetForWrite

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 711 · prototype

```
FRigVMRegistry_NoLock & FRigVMRegistry_RWLock::GetForWrite()
```

Явное объявление · строки 711–711

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-731197"></a>

## FRigVMRegistry_RWLock::Register

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 716 · function

```
void FRigVMRegistry_RWLock::Register(const TCHAR * InName,FRigVMFunctionPtr InFunctionPtr,UScriptStruct * InStruct=nullptr,const TArray<FRigVMFunctionArgument> & InArguments=TArray<FRigVMFunctionArgument> (),bool bLockRegistry=true)
```

AST · строки 716–720

```
718 Объявляет — FConditionalWriteScopeLock _(*this);
719 Вызывает Super::Register_NoLock(InName, InFunctionPtr, InStruct, InArguments)
```

<a id="sym-731198"></a>

## FRigVMRegistry_RWLock::RegisterCompiledInStruct

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 722 · function

```
void FRigVMRegistry_RWLock::RegisterCompiledInStruct(UScriptStruct * InStruct,TConstArrayView<FRigVMCompiledInFunction> InFunctions)
```

AST · строки 722–726

```
724 Объявляет — FConditionalWriteScopeLock _(*this);
725 Вызывает Super::RegisterCompiledInStruct_NoLock(InStruct, InFunctions)
```

<a id="sym-731199"></a>

## FRigVMRegistry_RWLock::RemoveFunction

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 730 · function

```
bool FRigVMRegistry_RWLock::RemoveFunction(int32 InFunctionIndex)
```

AST · строки 730–734

```
732 Объявляет — FConditionalWriteScopeLock _(*this);
733 Возвращает Super::RemoveFunction_NoLock(InFunctionIndex)
```

<a id="sym-731200"></a>

## FRigVMRegistry_RWLock::RegisterFactory

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 737 · function

```
const FRigVMDispatchFactory * FRigVMRegistry_RWLock::RegisterFactory(UScriptStruct * InFactoryStruct)
```

AST · строки 737–741

```
739 Объявляет — FConditionalWriteScopeLock _(*this);
740 Возвращает Super::RegisterFactory_NoLock(InFactoryStruct)
```

<a id="sym-731201"></a>

## FRigVMRegistry_RWLock::RemoveFactory

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 745 · function

```
bool FRigVMRegistry_RWLock::RemoveFactory(UScriptStruct * InFactoryStruct)
```

AST · строки 745–749

```
747 Объявляет — FConditionalWriteScopeLock _(*this);
748 Возвращает Super::RemoveFactory_NoLock(InFactoryStruct)
```

<a id="sym-731202"></a>

## FRigVMRegistry_RWLock::RemoveTemplate

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 753 · function

```
bool FRigVMRegistry_RWLock::RemoveTemplate(int32 InTemplateIndex)
```

AST · строки 753–757

```
755 Объявляет — FConditionalWriteScopeLock _(*this);
756 Возвращает Super::RemoveTemplate_NoLock(InTemplateIndex)
```

<a id="sym-731203"></a>

## FRigVMRegistry_RWLock::RegisterPredicate

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 760 · function

```
void FRigVMRegistry_RWLock::RegisterPredicate(UScriptStruct * InStruct,const TCHAR * InName,const TArray<FRigVMFunctionArgument> & InArguments)
```

AST · строки 760–764

```
762 Объявляет — FConditionalWriteScopeLock _(*this);
763 Возвращает Super::RegisterPredicate_NoLock(InStruct, InName, InArguments)
```

<a id="sym-731204"></a>

## FRigVMRegistry_RWLock::RegisterObjectTypes

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 767 · function

```
void FRigVMRegistry_RWLock::RegisterObjectTypes(TConstArrayView<TPair<UClass *,ERegisterObjectOperation>> InClasses)
```

AST · строки 767–771

```
769 Объявляет — FConditionalWriteScopeLock _(*this);
770 Вызывает Super::RegisterObjectTypes_NoLock(InClasses)
```

<a id="sym-731205"></a>

## FRigVMRegistry_RWLock::RegisterStructTypes

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 774 · function

```
void FRigVMRegistry_RWLock::RegisterStructTypes(TConstArrayView<UScriptStruct * > InStructs)
```

AST · строки 774–778

```
776 Объявляет — FConditionalWriteScopeLock _(*this);
777 Вызывает Super::RegisterStructTypes_NoLock(InStructs)
```

<a id="sym-731206"></a>

## FRigVMRegistry_RWLock::RefreshEngineTypes

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 782 · function

```
void FRigVMRegistry_RWLock::RefreshEngineTypes()
```

AST · строки 782–786

```
784 Объявляет — FConditionalWriteScopeLock _(*this);
785 Вызывает Super::RefreshEngineTypes_NoLock()
```

<a id="sym-731207"></a>

## FRigVMRegistry_RWLock::RefreshEngineTypesIfRequired

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 790 · function

```
void FRigVMRegistry_RWLock::RefreshEngineTypesIfRequired()
```

AST · строки 790–794

```
792 Объявляет — FConditionalWriteScopeLock _(*this);
793 Вызывает Super::RefreshEngineTypesIfRequired_NoLock()
```

<a id="sym-731208"></a>

## FRigVMRegistry_RWLock::RefreshFunctionsAndDispatches

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 797 · function

```
bool FRigVMRegistry_RWLock::RefreshFunctionsAndDispatches()
```

AST · строки 797–801

```
799 Объявляет — FConditionalWriteScopeLock _(*this);
800 Возвращает Super::RefreshFunctionsAndDispatches_NoLock()
```

<a id="sym-731209"></a>

## FRigVMRegistry_RWLock::OnAssetRenamed

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 804 · function

```
void FRigVMRegistry_RWLock::OnAssetRenamed(const FAssetData & InAssetData,const FString & InOldObjectPath)
```

AST · строки 804–808

```
806 Объявляет — FConditionalWriteScopeLock _(*this);
807 Вызывает Super::OnAssetRenamed_NoLock(InAssetData, InOldObjectPath)
```

<a id="sym-731210"></a>

## FRigVMRegistry_RWLock::OnCleanupUnloadingObjects

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 811 · prototype

```
void FRigVMRegistry_RWLock::OnCleanupUnloadingObjects(const TArrayView<UObject * > InObjects)
```

[Разбор связанной реализации](symbols-0729.md#sym-728138)

Комментарий исходника

```
Update the registry when old types are being unloaded
```

<a id="sym-731211"></a>

## FRigVMRegistry_RWLock::OnAssetRemoved

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 814 · prototype

```
void FRigVMRegistry_RWLock::OnAssetRemoved(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0729.md#sym-728139)

Комментарий исходника

```
Update the registry when old types are removed
```

<a id="sym-731212"></a>

## FRigVMRegistry_RWLock::OnPluginLoaded

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 817 · prototype

```
void FRigVMRegistry_RWLock::OnPluginLoaded(IPlugin & InPlugin)
```

[Разбор связанной реализации](symbols-0729.md#sym-728140)

Комментарий исходника

```
May add factories and unit functions declared in the plugin
```

<a id="sym-731213"></a>

## FRigVMRegistry_RWLock::OnPluginUnloaded

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 820 · prototype

```
void FRigVMRegistry_RWLock::OnPluginUnloaded(IPlugin & InPlugin)
```

[Разбор связанной реализации](symbols-0729.md#sym-728143)

Комментарий исходника

```
Removes all types associated with a plugin that's being unloaded.
```

<a id="sym-731214"></a>

## FRigVMRegistry_RWLock::OnModulesUnloaded

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 823 · prototype

```
void FRigVMRegistry_RWLock::OnModulesUnloaded(TConstArrayView<FName> ModuleNames)
```

[Разбор связанной реализации](symbols-0729.md#sym-728144)

Комментарий исходника

```
Removes all types associated with modules that are being unloaded.
```

<a id="sym-731215"></a>

## FRigVMRegistry_RWLock::OnAnimationAttributeTypesChanged

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 827 · prototype

```
void FRigVMRegistry_RWLock::OnAnimationAttributeTypesChanged(const UScriptStruct * InStruct,bool bIsAdded)
```

[Разбор связанной реализации](symbols-0729.md#sym-728145)

Комментарий исходника

```
Update the registry when new types are added to the attribute system so that they can be selected
on Attribute Nodes
```

<a id="sym-731216"></a>

## FRigVMRegistry_RWLock::OnRigVMRegistryChanged

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 830 · function

```
FOnRigVMRegistryChanged & FRigVMRegistry_RWLock::OnRigVMRegistryChanged()
```

Границы Ctags · строки 830–830

```
830 Возвращает OnRigVMRegistryChangedDelegate
```

<a id="sym-731217"></a>

## FRigVMRegistry_RWLock::Reset

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 833 · function

```
void FRigVMRegistry_RWLock::Reset()
```

AST · строки 833–837

```
835 Объявляет — FConditionalWriteScopeLock _(*this);
836 Вызывает Super::Reset_NoLock()
```

<a id="sym-731218"></a>

## FRigVMRegistry_RWLock::FindOrAddType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 841 · function

```
TRigVMTypeIndex FRigVMRegistry_RWLock::FindOrAddType(const FRigVMTemplateArgumentType & InType,bool bForce=false)
```

AST · строки 841–845

```
843 Объявляет — FConditionalWriteScopeLock _(*this);
844 Возвращает Super::FindOrAddType_NoLock(InType, bForce)
```

<a id="sym-731219"></a>

## FRigVMRegistry_RWLock::RemoveType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 849 · function

```
bool FRigVMRegistry_RWLock::RemoveType(const FSoftObjectPath & InObjectPath)
```

AST · строки 849–853

```
851 Объявляет — FConditionalWriteScopeLock _(*this);
852 Возвращает Super::RemoveType_NoLock(InObjectPath)
```

<a id="sym-731220"></a>

## FRigVMRegistry_RWLock::RemoveType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 857 · function

```
bool FRigVMRegistry_RWLock::RemoveType(TRigVMTypeIndex InTypeIndex)
```

AST · строки 857–861

```
859 Объявляет — FConditionalWriteScopeLock _(*this);
860 Возвращает Super::RemoveType_NoLock(InTypeIndex)
```

<a id="sym-731221"></a>

## FRigVMRegistry_RWLock::GetTypeIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 864 · function

```
TRigVMTypeIndex FRigVMRegistry_RWLock::GetTypeIndex(const FRigVMTemplateArgumentType & InType) const
```

AST · строки 864–868

```
866 Объявляет — FConditionalReadScopeLock _(*this);
867 Возвращает Super::GetTypeIndex_NoLock(InType)
```

<a id="sym-731222"></a>

## FRigVMRegistry_RWLock::GetTypeIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 871 · function

```
TRigVMTypeIndex FRigVMRegistry_RWLock::GetTypeIndex(const FName & InCPPType,UObject * InCPPTypeObject) const
```

AST · строки 871–874

```
873 Возвращает GetTypeIndex(FRigVMTemplateArgumentType(InCPPType, InCPPTypeObject))
```

<a id="sym-731223"></a>

## FRigVMRegistry_RWLock::GetTypeIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 878 · function

```
TRigVMTypeIndex FRigVMRegistry_RWLock::GetTypeIndex(bool bAsArray=false) const
```

AST · строки 878–882

```
880 Объявляет — FConditionalReadScopeLock _(*this);
881 Возвращает Super::GetTypeIndex_NoLock<T>(bAsArray)
```

<a id="sym-731224"></a>

## FRigVMRegistry_RWLock::GetType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 885 · function

```
const FRigVMTemplateArgumentType & FRigVMRegistry_RWLock::GetType(TRigVMTypeIndex InTypeIndex) const
```

Границы Ctags · строки 885–889

```
887 Объявляет — FConditionalReadScopeLock _(*this);
888 Возвращает Super::GetType_NoLock(InTypeIndex)
```

<a id="sym-731225"></a>

## FRigVMRegistry_RWLock::NumTypes

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 892 · function

```
int32 FRigVMRegistry_RWLock::NumTypes() const
```

AST · строки 892–896

```
894 Объявляет — FConditionalReadScopeLock _(*this);
895 Возвращает Super::NumTypes_NoLock()
```

<a id="sym-731226"></a>

## FRigVMRegistry_RWLock::FindTypeFromCPPType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 899 · function

```
const FRigVMTemplateArgumentType & FRigVMRegistry_RWLock::FindTypeFromCPPType(const FString & InCPPType) const
```

Границы Ctags · строки 899–903

```
901 Объявляет — FConditionalReadScopeLock _(*this);
902 Возвращает Super::FindTypeFromCPPType_NoLock(InCPPType)
```

<a id="sym-731227"></a>

## FRigVMRegistry_RWLock::GetTypeIndexFromCPPType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 906 · function

```
TRigVMTypeIndex FRigVMRegistry_RWLock::GetTypeIndexFromCPPType(const FString & InCPPType) const
```

AST · строки 906–910

```
908 Объявляет — FConditionalReadScopeLock _(*this);
909 Возвращает Super::GetTypeIndexFromCPPType_NoLock(InCPPType)
```

<a id="sym-731228"></a>

## FRigVMRegistry_RWLock::IsArrayType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 913 · function

```
bool FRigVMRegistry_RWLock::IsArrayType(TRigVMTypeIndex InTypeIndex) const
```

AST · строки 913–917

```
915 Объявляет — FConditionalReadScopeLock _(*this);
916 Возвращает Super::IsArrayType_NoLock(InTypeIndex)
```

<a id="sym-731229"></a>

## FRigVMRegistry_RWLock::IsExecuteType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 920 · function

```
bool FRigVMRegistry_RWLock::IsExecuteType(TRigVMTypeIndex InTypeIndex) const
```

AST · строки 920–924

```
922 Объявляет — FConditionalReadScopeLock _(*this);
923 Возвращает Super::IsExecuteType_NoLock(InTypeIndex)
```

<a id="sym-731230"></a>

## FRigVMRegistry_RWLock::ConvertExecuteContextToBaseType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 927 · function

```
bool FRigVMRegistry_RWLock::ConvertExecuteContextToBaseType(TRigVMTypeIndex & InOutTypeIndex) const
```

AST · строки 927–931

```
929 Объявляет — FConditionalReadScopeLock _(*this);
930 Возвращает Super::ConvertExecuteContextToBaseType_NoLock(InOutTypeIndex)
```

<a id="sym-731231"></a>

## FRigVMRegistry_RWLock::GetArrayDimensionsForType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 934 · function

```
int32 FRigVMRegistry_RWLock::GetArrayDimensionsForType(TRigVMTypeIndex InTypeIndex) const
```

AST · строки 934–938

```
936 Объявляет — FConditionalReadScopeLock _(*this);
937 Возвращает Super::GetArrayDimensionsForType_NoLock(InTypeIndex)
```

<a id="sym-731232"></a>

## FRigVMRegistry_RWLock::IsWildCardType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 941 · function

```
bool FRigVMRegistry_RWLock::IsWildCardType(TRigVMTypeIndex InTypeIndex) const
```

Возвращает результат Super::IsWildCardType_NoLock с аргументами InTypeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 941–945

```
944 Возвращает Super::IsWildCardType_NoLock(InTypeIndex)
```

<a id="sym-731233"></a>

## FRigVMRegistry_RWLock::CanMatchTypes

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 948 · function

```
bool FRigVMRegistry_RWLock::CanMatchTypes(TRigVMTypeIndex InTypeIndexA,TRigVMTypeIndex InTypeIndexB,bool bAllowFloatingPointCasts) const
```

AST · строки 948–952

```
950 Объявляет — FConditionalReadScopeLock _(*this);
951 Возвращает Super::CanMatchTypes_NoLock(InTypeIndexA, InTypeIndexB, bAllowFloatingPointCasts)
```

<a id="sym-731234"></a>

## FRigVMRegistry_RWLock::GetCompatibleTypes

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 955 · function

```
const TArray<TRigVMTypeIndex> & FRigVMRegistry_RWLock::GetCompatibleTypes(TRigVMTypeIndex InTypeIndex) const
```

Возвращает результат Super::GetCompatibleTypes_NoLock с аргументами InTypeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 955–959

```
958 Возвращает Super::GetCompatibleTypes_NoLock(InTypeIndex)
```

<a id="sym-731235"></a>

## FRigVMRegistry_RWLock::GetTypesForCategory

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 962 · function

```
const TArray<TRigVMTypeIndex> & FRigVMRegistry_RWLock::GetTypesForCategory(FRigVMTemplateArgument::ETypeCategory InCategory) const
```

Границы Ctags · строки 962–966

```
964 Объявляет — FConditionalReadScopeLock _(*this);
965 Возвращает Super::GetTypesForCategory_NoLock(InCategory)
```

<a id="sym-731236"></a>

## FRigVMRegistry_RWLock::GetArrayTypeFromBaseTypeIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 969 · function

```
TRigVMTypeIndex FRigVMRegistry_RWLock::GetArrayTypeFromBaseTypeIndex(TRigVMTypeIndex InTypeIndex) const
```

AST · строки 969–973

```
971 Объявляет — FConditionalReadScopeLock _(*this);
972 Возвращает Super::GetArrayTypeFromBaseTypeIndex_NoLock(InTypeIndex)
```

<a id="sym-731237"></a>

## FRigVMRegistry_RWLock::GetBaseTypeFromArrayTypeIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 976 · function

```
TRigVMTypeIndex FRigVMRegistry_RWLock::GetBaseTypeFromArrayTypeIndex(TRigVMTypeIndex InTypeIndex) const
```

AST · строки 976–980

```
978 Объявляет — FConditionalReadScopeLock _(*this);
979 Возвращает Super::GetBaseTypeFromArrayTypeIndex_NoLock(InTypeIndex)
```

<a id="sym-731238"></a>

## FRigVMRegistry_RWLock::IsSpecificallyAllowedType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 983 · function

```
bool FRigVMRegistry_RWLock::IsSpecificallyAllowedType(const UObject * InObject) const
```

AST · строки 983–987

```
985 Объявляет — FConditionalReadScopeLock _(*this);
986 Возвращает Super::IsSpecificallyAllowedType_NoLock(InObject)
```

<a id="sym-731239"></a>

## FRigVMRegistry_RWLock::AddSpecificallyAllowedType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 990 · function

```
void FRigVMRegistry_RWLock::AddSpecificallyAllowedType(const UObject * InObject)
```

AST · строки 990–994

```
992 Объявляет — FConditionalWriteScopeLock _(*this);
993 Вызывает Super::AddSpecificallyAllowedType_NoLock(InObject)
```

<a id="sym-731240"></a>

## FRigVMRegistry_RWLock::FindFunction

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 997 · function

```
const FRigVMFunction * FRigVMRegistry_RWLock::FindFunction(const TCHAR * InName,const FRigVMUserDefinedTypeResolver & InTypeResolver=FRigVMUserDefinedTypeResolver ()) const
```

AST · строки 997–1001

```
999 Объявляет — FConditionalWriteScopeLock _(*this);
1000 Возвращает Super::FindFunction_NoLock(InName, InTypeResolver)
```

<a id="sym-731241"></a>

## FRigVMRegistry_RWLock::FindFunction

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1004 · function

```
const FRigVMFunction * FRigVMRegistry_RWLock::FindFunction(UScriptStruct * InStruct,const TCHAR * InName,const FRigVMUserDefinedTypeResolver & InResolvalInfo=FRigVMUserDefinedTypeResolver ()) const
```

AST · строки 1004–1008

```
1006 Объявляет — FConditionalWriteScopeLock _(*this);
1007 Возвращает Super::FindFunction_NoLock(InStruct, InName, InResolvalInfo)
```

<a id="sym-731242"></a>

## FRigVMRegistry_RWLock::GetFunctions

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1011 · function

```
const TChunkedArray<FRigVMFunction> & FRigVMRegistry_RWLock::GetFunctions() const
```

Границы Ctags · строки 1011–1015

```
1013 Объявляет — FConditionalReadScopeLock _(*this);
1014 Возвращает Super::GetFunctions_NoLock()
```

<a id="sym-731243"></a>

## FRigVMRegistry_RWLock::FindTemplate

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1018 · function

```
const FRigVMTemplate * FRigVMRegistry_RWLock::FindTemplate(const FName & InNotation,bool bIncludeDeprecated=false,bool bRemapToCoreDispatch=true) const
```

AST · строки 1018–1022

```
1020 Объявляет — FConditionalWriteScopeLock _(*this);
1021 Возвращает Super::FindTemplate_NoLock(InNotation, bIncludeDeprecated, bRemapToCoreDispatch)
```

<a id="sym-731244"></a>

## FRigVMRegistry_RWLock::GetTemplates

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1025 · function

```
const TChunkedArray<FRigVMTemplate> & FRigVMRegistry_RWLock::GetTemplates() const
```

Границы Ctags · строки 1025–1029

```
1027 Объявляет — FConditionalReadScopeLock _(*this);
1028 Возвращает Super::GetTemplates_NoLock()
```

<a id="sym-731245"></a>

## FRigVMRegistry_RWLock::GetOrAddTemplateFromArguments

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1032 · function

```
const FRigVMTemplate * FRigVMRegistry_RWLock::GetOrAddTemplateFromArguments(const FName & InName,const TArray<FRigVMTemplateArgumentInfo> & InInfos,const FRigVMTemplateDelegates & InDelegates)
```

AST · строки 1032–1039

```
1037 Объявляет — FConditionalWriteScopeLock _(*this);
1038 Возвращает Super::GetOrAddTemplateFromArguments_NoLock(InName, InInfos, InDelegates)
```

<a id="sym-731246"></a>

## FRigVMRegistry_RWLock::AddTemplateFromArguments

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1042 · function

```
const FRigVMTemplate * FRigVMRegistry_RWLock::AddTemplateFromArguments(const FName & InName,const TArray<FRigVMTemplateArgumentInfo> & InInfos,const FRigVMTemplateDelegates & InDelegates)
```

AST · строки 1042–1049

```
1047 Объявляет — FConditionalWriteScopeLock _(*this);
1048 Возвращает Super::AddTemplateFromArguments_NoLock(InName, InInfos, InDelegates)
```

<a id="sym-731247"></a>

## FRigVMRegistry_RWLock::FindDispatchFactory

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1052 · function

```
FRigVMDispatchFactory * FRigVMRegistry_RWLock::FindDispatchFactory(const FName & InFactoryName) const
```

AST · строки 1052–1056

```
1054 Объявляет — FConditionalReadScopeLock _(*this);
1055 Возвращает Super::FindDispatchFactory_NoLock(InFactoryName)
```

<a id="sym-731248"></a>

## FRigVMRegistry_RWLock::FindOrAddDispatchFactory

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1059 · function

```
FRigVMDispatchFactory * FRigVMRegistry_RWLock::FindOrAddDispatchFactory(UScriptStruct * InFactoryStruct)
```

AST · строки 1059–1063

```
1061 Объявляет — FConditionalWriteScopeLock _(*this);
1062 Возвращает Super::FindOrAddDispatchFactory_NoLock(InFactoryStruct)
```

<a id="sym-731249"></a>

## FRigVMRegistry_RWLock::FindOrAddDispatchFactory

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1070 · function

```
FRigVMDispatchFactory * FRigVMRegistry_RWLock::FindOrAddDispatchFactory()
```

AST · строки 1070–1074

```
1072 Объявляет — FConditionalWriteScopeLock _(*this);
1073 Возвращает Super::FindOrAddDispatchFactory_NoLock<T>()
```

<a id="sym-731250"></a>

## FRigVMRegistry_RWLock::FindOrAddSingletonDispatchFunction

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1077 · function

```
FString FRigVMRegistry_RWLock::FindOrAddSingletonDispatchFunction(UScriptStruct * InFactoryStruct)
```

AST · строки 1077–1081

```
1079 Объявляет — FConditionalWriteScopeLock _(*this);
1080 Возвращает Super::FindOrAddSingletonDispatchFunction_NoLock(InFactoryStruct)
```

<a id="sym-731251"></a>

## FRigVMRegistry_RWLock::FindOrAddSingletonDispatchFunction

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1088 · function

```
FString FRigVMRegistry_RWLock::FindOrAddSingletonDispatchFunction()
```

AST · строки 1088–1092

```
1090 Объявляет — FConditionalWriteScopeLock _(*this);
1091 Возвращает Super::FindOrAddSingletonDispatchFunction_NoLock<T>()
```

<a id="sym-731252"></a>

## FRigVMRegistry_RWLock::GetFactories

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1095 · function

```
const TArray<FRigVMDispatchFactory * > & FRigVMRegistry_RWLock::GetFactories() const
```

Границы Ctags · строки 1095–1099

```
1097 Объявляет — FConditionalReadScopeLock _(*this);
1098 Возвращает Super::GetFactories_NoLock()
```

<a id="sym-731253"></a>

## FRigVMRegistry_RWLock::GetPredicatesForStruct

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1102 · function

```
const TArray<FRigVMFunction> * FRigVMRegistry_RWLock::GetPredicatesForStruct(const FName & InStructName) const
```

AST · строки 1102–1106

```
1104 Объявляет — FConditionalReadScopeLock _(*this);
1105 Возвращает Super::GetPredicatesForStruct_NoLock(InStructName)
```

<a id="sym-731254"></a>

## FRigVMRegistry_RWLock::GetHashForType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1109 · function

```
uint32 FRigVMRegistry_RWLock::GetHashForType(TRigVMTypeIndex InTypeIndex) const
```

AST · строки 1109–1113

```
1111 Объявляет — FConditionalReadScopeLock _(*this);
1112 Возвращает Super::GetHashForType_NoLock(InTypeIndex)
```

<a id="sym-731255"></a>

## FRigVMRegistry_RWLock::GetHashForScriptStruct

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1115 · function

```
uint32 FRigVMRegistry_RWLock::GetHashForScriptStruct(const UScriptStruct * InScriptStruct,bool bCheckTypeIndex=true) const
```

AST · строки 1115–1119

```
1117 Объявляет — FConditionalReadScopeLock _(*this);
1118 Возвращает Super::GetHashForScriptStruct_NoLock(InScriptStruct, bCheckTypeIndex)
```

<a id="sym-731256"></a>

## FRigVMRegistry_RWLock::GetHashForStruct

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1121 · function

```
uint32 FRigVMRegistry_RWLock::GetHashForStruct(const UStruct * InStruct) const
```

AST · строки 1121–1125

```
1123 Объявляет — FConditionalReadScopeLock _(*this);
1124 Возвращает Super::GetHashForStruct_NoLock(InStruct)
```

<a id="sym-731257"></a>

## FRigVMRegistry_RWLock::GetHashForEnum

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1127 · function

```
uint32 FRigVMRegistry_RWLock::GetHashForEnum(const UEnum * InEnum,bool bCheckTypeIndex=true) const
```

AST · строки 1127–1131

```
1129 Объявляет — const FConditionalReadScopeLock _(*this);
1130 Возвращает Super::GetHashForEnum_NoLock(InEnum, bCheckTypeIndex)
```

<a id="sym-731258"></a>

## FRigVMRegistry_RWLock::GetHashForProperty

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1133 · function

```
uint32 FRigVMRegistry_RWLock::GetHashForProperty(const FProperty * InProperty) const
```

AST · строки 1133–1137

```
1135 Объявляет — const FConditionalReadScopeLock _(*this);
1136 Возвращает Super::GetHashForProperty_NoLock(InProperty)
```

<a id="sym-731259"></a>

## FRigVMRegistry_RWLock::RebuildRegistry

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1139 · function

```
void FRigVMRegistry_RWLock::RebuildRegistry()
```

AST · строки 1139–1143

```
1141 Объявляет — FConditionalWriteScopeLock _(*this);
1142 Вызывает Super::RebuildRegistry_NoLock()
```

<a id="sym-731260"></a>

## FRigVMRegistry_RWLock::Register_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1151 · function

```
void FRigVMRegistry_RWLock::Register_NoLock(const TCHAR * InName,FRigVMFunctionPtr InFunctionPtr,UScriptStruct * InStruct=nullptr,const TArray<FRigVMFunctionArgument> & InArguments=TArray<FRigVMFunctionArgument> ())
```

Передаёт управление Super::Register_NoLock с аргументами InName, InFunctionPtr, InStruct, InArguments. Сам вызов записан как отдельная инструкция.

AST · строки 1151–1154

```
1153 Вызывает Super::Register_NoLock(InName, InFunctionPtr, InStruct, InArguments)
```

<a id="sym-731261"></a>

## FRigVMRegistry_RWLock::RegisterCompiledInStruct_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1157 · function

```
void FRigVMRegistry_RWLock::RegisterCompiledInStruct_NoLock(UScriptStruct * InStruct,TConstArrayView<FRigVMCompiledInFunction> InFunctions)
```

Передаёт управление Super::RegisterCompiledInStruct_NoLock с аргументами InStruct, InFunctions. Сам вызов записан как отдельная инструкция.

AST · строки 1157–1160

```
1159 Вызывает Super::RegisterCompiledInStruct_NoLock(InStruct, InFunctions)
```

<a id="sym-731262"></a>

## FRigVMRegistry_RWLock::RemoveFunction_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1163 · function

```
bool FRigVMRegistry_RWLock::RemoveFunction_NoLock(int32 InFunctionIndex)
```

Возвращает результат Super::RemoveFunction_NoLock с аргументами InFunctionIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1163–1166

```
1165 Возвращает Super::RemoveFunction_NoLock(InFunctionIndex)
```

<a id="sym-731263"></a>

## FRigVMRegistry_RWLock::RegisterFactory_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1170 · function

```
const FRigVMDispatchFactory * FRigVMRegistry_RWLock::RegisterFactory_NoLock(UScriptStruct * InFactoryStruct,const TArray<FRigVMTemplateArgumentInfo> & InArgumentInfos={})
```

Возвращает результат Super::RegisterFactory_NoLock с аргументами InFactoryStruct, InArgumentInfos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1170–1173

```
1172 Возвращает Super::RegisterFactory_NoLock(InFactoryStruct, InArgumentInfos)
```

<a id="sym-731264"></a>

## FRigVMRegistry_RWLock::RemoveFactory_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1177 · function

```
bool FRigVMRegistry_RWLock::RemoveFactory_NoLock(UScriptStruct * InFactoryStruct)
```

Возвращает результат Super::RemoveFactory_NoLock с аргументами InFactoryStruct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1177–1180

```
1179 Возвращает Super::RemoveFactory_NoLock(InFactoryStruct)
```

<a id="sym-731265"></a>

## FRigVMRegistry_RWLock::RemoveTemplate_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1184 · function

```
bool FRigVMRegistry_RWLock::RemoveTemplate_NoLock(int32 InTemplateIndex)
```

Возвращает результат Super::RemoveTemplate_NoLock с аргументами InTemplateIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1184–1187

```
1186 Возвращает Super::RemoveTemplate_NoLock(InTemplateIndex)
```

<a id="sym-731266"></a>

## FRigVMRegistry_RWLock::RegisterPredicate_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1191 · function

```
void FRigVMRegistry_RWLock::RegisterPredicate_NoLock(UScriptStruct * InStruct,const TCHAR * InName,const TArray<FRigVMFunctionArgument> & InArguments)
```

Возвращает результат Super::RegisterPredicate_NoLock с аргументами InStruct, InName, InArguments. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1191–1194

```
1193 Возвращает Super::RegisterPredicate_NoLock(InStruct, InName, InArguments)
```

<a id="sym-731267"></a>

## FRigVMRegistry_RWLock::RegisterObjectTypes_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1198 · function

```
void FRigVMRegistry_RWLock::RegisterObjectTypes_NoLock(TConstArrayView<TPair<UClass *,ERegisterObjectOperation>> InClasses)
```

Передаёт управление Super::RegisterObjectTypes_NoLock с аргументами InClasses. Сам вызов записан как отдельная инструкция.

AST · строки 1198–1201

```
1200 Вызывает Super::RegisterObjectTypes_NoLock(InClasses)
```

<a id="sym-731268"></a>

## FRigVMRegistry_RWLock::RefreshEngineTypes_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1206 · function

```
void FRigVMRegistry_RWLock::RefreshEngineTypes_NoLock()
```

Передаёт управление Super::RefreshEngineTypes_NoLock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1206–1209

```
1208 Вызывает Super::RefreshEngineTypes_NoLock()
```

<a id="sym-731269"></a>

## FRigVMRegistry_RWLock::RefreshFunctionsAndDispatches_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1212 · function

```
bool FRigVMRegistry_RWLock::RefreshFunctionsAndDispatches_NoLock()
```

Возвращает результат Super::RefreshFunctionsAndDispatches_NoLock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1212–1215

```
1214 Возвращает Super::RefreshFunctionsAndDispatches_NoLock()
```

<a id="sym-731270"></a>

## FRigVMRegistry_RWLock::RefreshEngineTypesIfRequired_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1220 · function

```
void FRigVMRegistry_RWLock::RefreshEngineTypesIfRequired_NoLock()
```

Передаёт управление Super::RefreshEngineTypesIfRequired_NoLock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1220–1223

```
1222 Вызывает Super::RefreshEngineTypesIfRequired_NoLock()
```

<a id="sym-731271"></a>

## FRigVMRegistry_RWLock::OnCleanupUnloadingObjects_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1227 · function

```
bool FRigVMRegistry_RWLock::OnCleanupUnloadingObjects_NoLock(const TArrayView<UObject * > InObjects)
```

Возвращает результат Super::OnCleanupUnloadingObjects_NoLock с аргументами InObjects. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1227–1230

```
1229 Возвращает Super::OnCleanupUnloadingObjects_NoLock(InObjects)
```

<a id="sym-731272"></a>

## FRigVMRegistry_RWLock::OnAssetRenamed_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1234 · function

```
void FRigVMRegistry_RWLock::OnAssetRenamed_NoLock(const FAssetData & InAssetData,const FString & InOldObjectPath)
```

Передаёт управление Super::OnAssetRenamed_NoLock с аргументами InAssetData, InOldObjectPath. Сам вызов записан как отдельная инструкция.

AST · строки 1234–1237

```
1236 Вызывает Super::OnAssetRenamed_NoLock(InAssetData, InOldObjectPath)
```

<a id="sym-731273"></a>

## FRigVMRegistry_RWLock::OnAssetRemoved_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1241 · function

```
bool FRigVMRegistry_RWLock::OnAssetRemoved_NoLock(const FAssetData & InAssetData)
```

Возвращает результат Super::OnAssetRemoved_NoLock с аргументами InAssetData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1241–1244

```
1243 Возвращает Super::OnAssetRemoved_NoLock(InAssetData)
```

<a id="sym-731274"></a>

## FRigVMRegistry_RWLock::OnPluginLoaded_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1248 · function

```
bool FRigVMRegistry_RWLock::OnPluginLoaded_NoLock(IPlugin & InPlugin)
```

Возвращает результат Super::OnPluginLoaded_NoLock с аргументами InPlugin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1248–1251

```
1250 Возвращает Super::OnPluginLoaded_NoLock(InPlugin)
```

<a id="sym-731275"></a>

## FRigVMRegistry_RWLock::OnPluginUnloaded_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1255 · function

```
bool FRigVMRegistry_RWLock::OnPluginUnloaded_NoLock(IPlugin & InPlugin)
```

Возвращает результат Super::OnPluginUnloaded_NoLock с аргументами InPlugin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1255–1258

```
1257 Возвращает Super::OnPluginUnloaded_NoLock(InPlugin)
```

<a id="sym-731276"></a>

## FRigVMRegistry_RWLock::OnAnimationAttributeTypesChanged_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1263 · function

```
void FRigVMRegistry_RWLock::OnAnimationAttributeTypesChanged_NoLock(const UScriptStruct * InStruct,bool bIsAdded)
```

Передаёт управление Super::OnAnimationAttributeTypesChanged_NoLock с аргументами InStruct, bIsAdded. Сам вызов записан как отдельная инструкция.

AST · строки 1263–1266

```
1265 Вызывает Super::OnAnimationAttributeTypesChanged_NoLock(InStruct, bIsAdded)
```

<a id="sym-731277"></a>

## FRigVMRegistry_RWLock::Reset_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1270 · function

```
void FRigVMRegistry_RWLock::Reset_NoLock()
```

Передаёт управление Super::Reset_NoLock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1270–1273

```
1272 Вызывает Super::Reset_NoLock()
```

<a id="sym-731278"></a>

## FRigVMRegistry_RWLock::FindOrAddType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1278 · function

```
TRigVMTypeIndex FRigVMRegistry_RWLock::FindOrAddType_NoLock(const FRigVMTemplateArgumentType & InType,bool bForce=false)
```

Возвращает результат Super::FindOrAddType_NoLock с аргументами InType, bForce. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1278–1281

```
1280 Возвращает Super::FindOrAddType_NoLock(InType, bForce)
```

<a id="sym-731279"></a>

## FRigVMRegistry_RWLock::RemoveType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1286 · function

```
bool FRigVMRegistry_RWLock::RemoveType_NoLock(const FSoftObjectPath & InObjectPath)
```

Возвращает результат Super::RemoveType_NoLock с аргументами InObjectPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1286–1289

```
1288 Возвращает Super::RemoveType_NoLock(InObjectPath)
```

<a id="sym-731280"></a>

## FRigVMRegistry_RWLock::RemoveType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1294 · function

```
bool FRigVMRegistry_RWLock::RemoveType_NoLock(TRigVMTypeIndex InTypeIndex)
```

Возвращает результат Super::RemoveType_NoLock с аргументами InTypeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1294–1297

```
1296 Возвращает Super::RemoveType_NoLock(InTypeIndex)
```

<a id="sym-731281"></a>

## FRigVMRegistry_RWLock::GetTypeIndex_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1301 · function

```
TRigVMTypeIndex FRigVMRegistry_RWLock::GetTypeIndex_NoLock(const FRigVMTemplateArgumentType & InType) const
```

Возвращает результат Super::GetTypeIndex_NoLock с аргументами InType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1301–1304

```
1303 Возвращает Super::GetTypeIndex_NoLock(InType)
```

<a id="sym-731282"></a>

## FRigVMRegistry_RWLock::GetTypeIndex_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1308 · function

```
TRigVMTypeIndex FRigVMRegistry_RWLock::GetTypeIndex_NoLock(const FName & InCPPType,UObject * InCPPTypeObject) const
```

AST · строки 1308–1311

```
1310 Возвращает Super::GetTypeIndex_NoLock(FRigVMTemplateArgumentType(InCPPType, InCPPTypeObject))
```

<a id="sym-731283"></a>

## FRigVMRegistry_RWLock::GetType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1315 · function

```
const FRigVMTemplateArgumentType & FRigVMRegistry_RWLock::GetType_NoLock(TRigVMTypeIndex InTypeIndex) const
```

Возвращает результат Super::GetType_NoLock с аргументами InTypeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1315–1318

```
1317 Возвращает Super::GetType_NoLock(InTypeIndex)
```

<a id="sym-731284"></a>

## FRigVMRegistry_RWLock::NumTypes_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1322 · function

```
int32 FRigVMRegistry_RWLock::NumTypes_NoLock() const
```

Возвращает результат Super::NumTypes_NoLock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1322–1325

```
1324 Возвращает Super::NumTypes_NoLock()
```

<a id="sym-731285"></a>

## FRigVMRegistry_RWLock::FindTypeFromCPPType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1329 · function

```
const FRigVMTemplateArgumentType & FRigVMRegistry_RWLock::FindTypeFromCPPType_NoLock(const FString & InCPPType) const
```

Возвращает результат Super::FindTypeFromCPPType_NoLock с аргументами InCPPType. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1329–1332

```
1331 Возвращает Super::FindTypeFromCPPType_NoLock(InCPPType)
```

<a id="sym-731286"></a>

## FRigVMRegistry_RWLock::GetTypeIndexFromCPPType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1336 · function

```
TRigVMTypeIndex FRigVMRegistry_RWLock::GetTypeIndexFromCPPType_NoLock(const FString & InCPPType) const
```

Возвращает результат Super::GetTypeIndexFromCPPType_NoLock с аргументами InCPPType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1336–1339

```
1338 Возвращает Super::GetTypeIndexFromCPPType_NoLock(InCPPType)
```

<a id="sym-731287"></a>

## FRigVMRegistry_RWLock::IsArrayType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1343 · function

```
bool FRigVMRegistry_RWLock::IsArrayType_NoLock(TRigVMTypeIndex InTypeIndex) const
```

Возвращает результат Super::IsArrayType_NoLock с аргументами InTypeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1343–1346

```
1345 Возвращает Super::IsArrayType_NoLock(InTypeIndex)
```

<a id="sym-731288"></a>

## FRigVMRegistry_RWLock::IsExecuteType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1350 · function

```
bool FRigVMRegistry_RWLock::IsExecuteType_NoLock(TRigVMTypeIndex InTypeIndex) const
```

Возвращает результат Super::IsExecuteType_NoLock с аргументами InTypeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1350–1353

```
1352 Возвращает Super::IsExecuteType_NoLock(InTypeIndex)
```

<a id="sym-731289"></a>

## FRigVMRegistry_RWLock::ConvertExecuteContextToBaseType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1357 · function

```
bool FRigVMRegistry_RWLock::ConvertExecuteContextToBaseType_NoLock(TRigVMTypeIndex & InOutTypeIndex) const
```

Возвращает результат Super::ConvertExecuteContextToBaseType_NoLock с аргументами InOutTypeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1357–1360

```
1359 Возвращает Super::ConvertExecuteContextToBaseType_NoLock(InOutTypeIndex)
```

<a id="sym-731290"></a>

## FRigVMRegistry_RWLock::GetArrayDimensionsForType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1364 · function

```
int32 FRigVMRegistry_RWLock::GetArrayDimensionsForType_NoLock(TRigVMTypeIndex InTypeIndex) const
```

Возвращает результат Super::GetArrayDimensionsForType_NoLock с аргументами InTypeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1364–1367

```
1366 Возвращает Super::GetArrayDimensionsForType_NoLock(InTypeIndex)
```

<a id="sym-731291"></a>

## FRigVMRegistry_RWLock::IsWildCardType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1371 · function

```
bool FRigVMRegistry_RWLock::IsWildCardType_NoLock(TRigVMTypeIndex InTypeIndex) const
```

Возвращает результат Super::IsWildCardType_NoLock с аргументами InTypeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1371–1374

```
1373 Возвращает Super::IsWildCardType_NoLock(InTypeIndex)
```

<a id="sym-731292"></a>

## FRigVMRegistry_RWLock::CanMatchTypes_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1378 · function

```
bool FRigVMRegistry_RWLock::CanMatchTypes_NoLock(TRigVMTypeIndex InTypeIndexA,TRigVMTypeIndex InTypeIndexB,bool bAllowFloatingPointCasts) const
```

Возвращает результат Super::CanMatchTypes_NoLock с аргументами InTypeIndexA, InTypeIndexB, bAllowFloatingPointCasts. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1378–1381

```
1380 Возвращает Super::CanMatchTypes_NoLock(InTypeIndexA, InTypeIndexB, bAllowFloatingPointCasts)
```

<a id="sym-731293"></a>

## FRigVMRegistry_RWLock::GetCompatibleTypes_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1385 · function

```
const TArray<TRigVMTypeIndex> & FRigVMRegistry_RWLock::GetCompatibleTypes_NoLock(TRigVMTypeIndex InTypeIndex) const
```

Возвращает результат Super::GetCompatibleTypes_NoLock с аргументами InTypeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1385–1388

```
1387 Возвращает Super::GetCompatibleTypes_NoLock(InTypeIndex)
```

<a id="sym-731294"></a>

## FRigVMRegistry_RWLock::GetTypesForCategory_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1392 · function

```
const TArray<TRigVMTypeIndex> & FRigVMRegistry_RWLock::GetTypesForCategory_NoLock(FRigVMTemplateArgument::ETypeCategory InCategory) const
```

Возвращает результат Super::GetTypesForCategory_NoLock с аргументами InCategory. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1392–1395

```
1394 Возвращает Super::GetTypesForCategory_NoLock(InCategory)
```

<a id="sym-731295"></a>

## FRigVMRegistry_RWLock::GetArrayTypeFromBaseTypeIndex_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1399 · function

```
TRigVMTypeIndex FRigVMRegistry_RWLock::GetArrayTypeFromBaseTypeIndex_NoLock(TRigVMTypeIndex InTypeIndex) const
```

Возвращает результат Super::GetArrayTypeFromBaseTypeIndex_NoLock с аргументами InTypeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1399–1402

```
1401 Возвращает Super::GetArrayTypeFromBaseTypeIndex_NoLock(InTypeIndex)
```

<a id="sym-731296"></a>

## FRigVMRegistry_RWLock::GetBaseTypeFromArrayTypeIndex_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1406 · function

```
TRigVMTypeIndex FRigVMRegistry_RWLock::GetBaseTypeFromArrayTypeIndex_NoLock(TRigVMTypeIndex InTypeIndex) const
```

Возвращает результат Super::GetBaseTypeFromArrayTypeIndex_NoLock с аргументами InTypeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1406–1409

```
1408 Возвращает Super::GetBaseTypeFromArrayTypeIndex_NoLock(InTypeIndex)
```

<a id="sym-731297"></a>

## FRigVMRegistry_RWLock::IsSpecificallyAllowedType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1413 · function

```
bool FRigVMRegistry_RWLock::IsSpecificallyAllowedType_NoLock(const UObject * InObject) const
```

Возвращает результат Super::IsSpecificallyAllowedType_NoLock с аргументами InObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1413–1416

```
1415 Возвращает Super::IsSpecificallyAllowedType_NoLock(InObject)
```

<a id="sym-731298"></a>

## FRigVMRegistry_RWLock::AddSpecificallyAllowedType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1420 · function

```
void FRigVMRegistry_RWLock::AddSpecificallyAllowedType_NoLock(const UObject * InObject)
```

Передаёт управление Super::AddSpecificallyAllowedType_NoLock с аргументами InObject. Сам вызов записан как отдельная инструкция.

AST · строки 1420–1423

```
1422 Вызывает Super::AddSpecificallyAllowedType_NoLock(InObject)
```

<a id="sym-731299"></a>

## FRigVMRegistry_RWLock::FindFunction_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1427 · function

```
const FRigVMFunction * FRigVMRegistry_RWLock::FindFunction_NoLock(const TCHAR * InName,const FRigVMUserDefinedTypeResolver & InTypeResolver=FRigVMUserDefinedTypeResolver ()) const
```

Возвращает результат Super::FindFunction_NoLock с аргументами InName, InTypeResolver. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1427–1430

```
1429 Возвращает Super::FindFunction_NoLock(InName, InTypeResolver)
```

<a id="sym-731300"></a>

## FRigVMRegistry_RWLock::FindFunction_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1434 · function

```
const FRigVMFunction * FRigVMRegistry_RWLock::FindFunction_NoLock(UScriptStruct * InStruct,const TCHAR * InName,const FRigVMUserDefinedTypeResolver & InResolvalInfo=FRigVMUserDefinedTypeResolver ()) const
```

Возвращает результат Super::FindFunction_NoLock с аргументами InStruct, InName, InResolvalInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1434–1437

```
1436 Возвращает Super::FindFunction_NoLock(InStruct, InName, InResolvalInfo)
```

<a id="sym-731301"></a>

## FRigVMRegistry_RWLock::GetFunctions_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1441 · function

```
const TChunkedArray<FRigVMFunction> & FRigVMRegistry_RWLock::GetFunctions_NoLock() const
```

Возвращает результат Super::GetFunctions_NoLock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1441–1444

```
1443 Возвращает Super::GetFunctions_NoLock()
```

<a id="sym-731302"></a>

## FRigVMRegistry_RWLock::FindTemplate_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1448 · function

```
const FRigVMTemplate * FRigVMRegistry_RWLock::FindTemplate_NoLock(const FName & InNotation,bool bIncludeDeprecated=false,bool bRemapToCoreDispatch=true) const
```

Возвращает результат Super::FindTemplate_NoLock с аргументами InNotation, bIncludeDeprecated, bRemapToCoreDispatch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1448–1451

```
1450 Возвращает Super::FindTemplate_NoLock(InNotation, bIncludeDeprecated, bRemapToCoreDispatch)
```

<a id="sym-731303"></a>

## FRigVMRegistry_RWLock::GetTemplates_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1455 · function

```
const TChunkedArray<FRigVMTemplate> & FRigVMRegistry_RWLock::GetTemplates_NoLock() const
```

Возвращает результат Super::GetTemplates_NoLock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1455–1458

```
1457 Возвращает Super::GetTemplates_NoLock()
```

<a id="sym-731304"></a>

## FRigVMRegistry_RWLock::GetOrAddTemplateFromArguments_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1462 · function

```
const FRigVMTemplate * FRigVMRegistry_RWLock::GetOrAddTemplateFromArguments_NoLock(const FName & InName,const TArray<FRigVMTemplateArgumentInfo> & InInfos,const FRigVMTemplateDelegates & InDelegates)
```

Возвращает результат Super::GetOrAddTemplateFromArguments_NoLock с аргументами InName, InInfos, InDelegates. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1462–1468

```
1467 Возвращает Super::GetOrAddTemplateFromArguments_NoLock(InName, InInfos, InDelegates)
```

<a id="sym-731305"></a>

## FRigVMRegistry_RWLock::AddTemplateFromArguments_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1472 · function

```
const FRigVMTemplate * FRigVMRegistry_RWLock::AddTemplateFromArguments_NoLock(const FName & InName,const TArray<FRigVMTemplateArgumentInfo> & InInfos,const FRigVMTemplateDelegates & InDelegates)
```

Возвращает результат Super::AddTemplateFromArguments_NoLock с аргументами InName, InInfos, InDelegates. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1472–1478

```
1477 Возвращает Super::AddTemplateFromArguments_NoLock(InName, InInfos, InDelegates)
```

<a id="sym-731306"></a>

## FRigVMRegistry_RWLock::FindDispatchFactory_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1482 · function

```
FRigVMDispatchFactory * FRigVMRegistry_RWLock::FindDispatchFactory_NoLock(const FName & InFactoryName) const
```

Возвращает результат Super::FindDispatchFactory_NoLock с аргументами InFactoryName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1482–1485

```
1484 Возвращает Super::FindDispatchFactory_NoLock(InFactoryName)
```

<a id="sym-731307"></a>

## FRigVMRegistry_RWLock::FindOrAddDispatchFactory_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1489 · function

```
FRigVMDispatchFactory * FRigVMRegistry_RWLock::FindOrAddDispatchFactory_NoLock(UScriptStruct * InFactoryStruct)
```

Возвращает результат Super::FindOrAddDispatchFactory_NoLock с аргументами InFactoryStruct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1489–1492

```
1491 Возвращает Super::FindOrAddDispatchFactory_NoLock(InFactoryStruct)
```

<a id="sym-731308"></a>

## FRigVMRegistry_RWLock::FindOrAddSingletonDispatchFunction_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1496 · function

```
FString FRigVMRegistry_RWLock::FindOrAddSingletonDispatchFunction_NoLock(UScriptStruct * InFactoryStruct)
```

Возвращает результат Super::FindOrAddSingletonDispatchFunction_NoLock с аргументами InFactoryStruct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1496–1499

```
1498 Возвращает Super::FindOrAddSingletonDispatchFunction_NoLock(InFactoryStruct)
```

<a id="sym-731309"></a>

## FRigVMRegistry_RWLock::GetFactories_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1503 · function

```
const TArray<FRigVMDispatchFactory * > & FRigVMRegistry_RWLock::GetFactories_NoLock() const
```

Возвращает результат Super::GetFactories_NoLock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1503–1506

```
1505 Возвращает Super::GetFactories_NoLock()
```

<a id="sym-731310"></a>

## FRigVMRegistry_RWLock::GetPredicatesForStruct_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1510 · function

```
const TArray<FRigVMFunction> * FRigVMRegistry_RWLock::GetPredicatesForStruct_NoLock(const FName & InStructName) const
```

Возвращает результат Super::GetPredicatesForStruct_NoLock с аргументами InStructName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1510–1513

```
1512 Возвращает Super::GetPredicatesForStruct_NoLock(InStructName)
```

<a id="sym-731311"></a>

## FRigVMRegistry_RWLock::GetHashForType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1517 · function

```
uint32 FRigVMRegistry_RWLock::GetHashForType_NoLock(TRigVMTypeIndex InTypeIndex) const
```

Возвращает результат Super::GetHashForType_NoLock с аргументами InTypeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1517–1520

```
1519 Возвращает Super::GetHashForType_NoLock(InTypeIndex)
```

<a id="sym-731312"></a>

## FRigVMRegistry_RWLock::GetHashForScriptStruct_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1523 · function

```
uint32 FRigVMRegistry_RWLock::GetHashForScriptStruct_NoLock(const UScriptStruct * InScriptStruct,bool bCheckTypeIndex=true) const
```

Возвращает результат Super::GetHashForScriptStruct_NoLock с аргументами InScriptStruct, bCheckTypeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1523–1526

```
1525 Возвращает Super::GetHashForScriptStruct_NoLock(InScriptStruct, bCheckTypeIndex)
```

<a id="sym-731313"></a>

## FRigVMRegistry_RWLock::GetHashForStruct_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1529 · function

```
uint32 FRigVMRegistry_RWLock::GetHashForStruct_NoLock(const UStruct * InStruct) const
```

Возвращает результат Super::GetHashForStruct_NoLock с аргументами InStruct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1529–1532

```
1531 Возвращает Super::GetHashForStruct_NoLock(InStruct)
```

<a id="sym-731314"></a>

## FRigVMRegistry_RWLock::GetHashForEnum_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1535 · function

```
uint32 FRigVMRegistry_RWLock::GetHashForEnum_NoLock(const UEnum * InEnum,bool bCheckTypeIndex=true) const
```

Возвращает результат Super::GetHashForEnum_NoLock с аргументами InEnum, bCheckTypeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1535–1538

```
1537 Возвращает Super::GetHashForEnum_NoLock(InEnum, bCheckTypeIndex)
```

<a id="sym-731315"></a>

## FRigVMRegistry_RWLock::GetHashForProperty_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1541 · function

```
uint32 FRigVMRegistry_RWLock::GetHashForProperty_NoLock(const FProperty * InProperty) const
```

Возвращает результат Super::GetHashForProperty_NoLock с аргументами InProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1541–1544

```
1543 Возвращает Super::GetHashForProperty_NoLock(InProperty)
```

<a id="sym-731316"></a>

## FRigVMRegistry_RWLock::RebuildRegistry_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1547 · function

```
void FRigVMRegistry_RWLock::RebuildRegistry_NoLock()
```

Передаёт управление Super::RebuildRegistry_NoLock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1547–1550

```
1549 Вызывает Super::RebuildRegistry_NoLock()
```

<a id="sym-731317"></a>

## FRigVMRegistry_RWLock::FRigVMRegistry_RWLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1554 · prototype

```
FRigVMRegistry_RWLock::FRigVMRegistry_RWLock(bool bInIsGlobalRegistry)
```

[Разбор связанной реализации](symbols-0729.md#sym-728192)

<a id="sym-731318"></a>

## FRigVMRegistry_RWLock::EnsureLocked

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1556 · prototype

```
void FRigVMRegistry_RWLock::EnsureLocked(ELockType InLockType)
```

[Разбор связанной реализации](symbols-0729.md#sym-728194)

<a id="sym-731319"></a>

## FRigVMRegistry_RWLock::Initialize_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1558 · prototype

```
UE_API void FRigVMRegistry_RWLock::Initialize_NoLock()
```

[Разбор связанной реализации](symbols-0729.md#sym-728193)

<a id="sym-731320"></a>

## FRigVMRegistry_RWLock::SuspendGlobalUnmount

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1560 · prototype

```
UE_API void FRigVMRegistry_RWLock::SuspendGlobalUnmount()
```

[Разбор связанной реализации](symbols-0729.md#sym-728141)

<a id="sym-731321"></a>

## FRigVMRegistry_RWLock::ResumeGlobalUnmount

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1561 · prototype

```
UE_API void FRigVMRegistry_RWLock::ResumeGlobalUnmount()
```

[Разбор связанной реализации](symbols-0729.md#sym-728142)

<a id="sym-731322"></a>

## FRegisterRigVMStructs::FRegisterRigVMStructs

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistry.h, строка 1596 · prototype

```
UE_API FRegisterRigVMStructs::FRegisterRigVMStructs(TConstArrayView<FRigVMCompiledInStruct> InStructs)
```

[Разбор связанной реализации](symbols-0729.md#sym-728086)

<a id="sym-731323"></a>

## FRigVMRegistryHandle::FRigVMRegistryHandle

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistryHandle.h, строка 15 · prototype

```
UE_API FRigVMRegistryHandle::FRigVMRegistryHandle()
```

[Разбор связанной реализации](symbols-0729.md#sym-728196)

<a id="sym-731324"></a>

## FRigVMRegistryHandle::IsValid

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistryHandle.h, строка 17 · prototype

```
UE_API bool FRigVMRegistryHandle::IsValid() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728197)

<a id="sym-731325"></a>

## FRigVMRegistryHandle::operator ->

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistryHandle.h, строка 19 · prototype

```
UE_API FRigVMRegistry_NoLock * FRigVMRegistryHandle::operator ->()
```

[Разбор связанной реализации](symbols-0729.md#sym-728198)

<a id="sym-731326"></a>

## FRigVMRegistryHandle::operator ->

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistryHandle.h, строка 20 · prototype

```
UE_API const FRigVMRegistry_NoLock * FRigVMRegistryHandle::operator ->() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728199)

<a id="sym-731327"></a>

## FRigVMRegistryHandle::GetRegistry

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistryHandle.h, строка 22 · prototype

```
UE_API FRigVMRegistry_NoLock * FRigVMRegistryHandle::GetRegistry()
```

[Разбор связанной реализации](symbols-0729.md#sym-728200)

<a id="sym-731328"></a>

## FRigVMRegistryHandle::GetRegistry

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistryHandle.h, строка 23 · prototype

```
UE_API const FRigVMRegistry_NoLock * FRigVMRegistryHandle::GetRegistry() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728201)

<a id="sym-731329"></a>

## FRigVMRegistryHandle::UE_NONCOPYABLE

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistryHandle.h, строка 25 · prototype

```
FRigVMRegistryHandle::UE_NONCOPYABLE(FRigVMRegistryHandle)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-731330"></a>

## FRigVMRegistryHandle::FRigVMRegistryHandle

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistryHandle.h, строка 28 · prototype

```
UE_API FRigVMRegistryHandle::FRigVMRegistryHandle(const FRigVMRegistry_NoLock * InRegistry)
```

[Разбор связанной реализации](symbols-0729.md#sym-728195)

<a id="sym-731331"></a>

## FRigVMRegistryHandleLock::FRigVMRegistryHandleLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistryHandle.h, строка 38 · function

```
FRigVMRegistryHandleLock::FRigVMRegistryHandleLock(const FRigVMRegistry_NoLock * InRegistry,bool bInLockEnabled)
```

AST · строки 38–42

```
39 Инициализирует — : FRigVMRegistryHandle(InRegistry) , bLockEnabled(bInLockEnabled)
41 Пустое тело функции.
```

<a id="sym-731332"></a>

## FRigVMRegistryHandleLock::UE_NONCOPYABLE

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMRegistryHandle.h, строка 44 · prototype

```
FRigVMRegistryHandleLock::UE_NONCOPYABLE(FRigVMRegistryHandleLock)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-731333"></a>

## FRigVMUnitNodeCreatedContext::FScope::FScope

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 61 · function

```
FRigVMUnitNodeCreatedContext::FScope::FScope(FRigVMUnitNodeCreatedContext & InContext,ERigVMNodeCreatedReason InReason,IRigVMClientHost * InHost)
```

AST · строки 61–72

```
62 Инициализирует — : Context(InContext) , PreviousReason(InContext.GetReason()) #if WITH_EDITOR , PreviousHost(InContext.GetHost())
68 Записывает в Context.Reason значение InReason
69 Ветка препроцессора — #if WITH_EDITOR
70   Записывает в Context.Host значение InHost
```

<a id="sym-731334"></a>

## FRigVMUnitNodeCreatedContext::FScope::~FScope

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 74 · function

```
FRigVMUnitNodeCreatedContext::FScope::~FScope()
```

AST · строки 74–80

```
76 Записывает в Context.Reason значение PreviousReason
77 Ветка препроцессора — #if WITH_EDITOR
78   Записывает в Context.Host значение PreviousHost
```

<a id="sym-731335"></a>

## FRigVMUnitNodeCreatedContext::IsValid

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 91 · prototype

```
bool FRigVMUnitNodeCreatedContext::IsValid() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728202)

Комментарий исходника

```
Returns true if this context is valid to use
```

<a id="sym-731336"></a>

## FRigVMUnitNodeCreatedContext::GetReason

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 94 · function

```
ERigVMNodeCreatedReason FRigVMUnitNodeCreatedContext::GetReason() const
```

AST · строки 94–94

```
94 Возвращает Reason
```

<a id="sym-731337"></a>

## FRigVMUnitNodeCreatedContext::GetController

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 97 · function

```
URigVMController * FRigVMUnitNodeCreatedContext::GetController() const
```

AST · строки 97–97

```
97 Возвращает Controller
```

<a id="sym-731338"></a>

## FRigVMUnitNodeCreatedContext::GetHost

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 98 · function

```
IRigVMClientHost * FRigVMUnitNodeCreatedContext::GetHost() const
```

AST · строки 98–98

```
98 Возвращает Host
```

<a id="sym-731339"></a>

## FRigVMUnitNodeCreatedContext::GetNodeName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 102 · function

```
FName FRigVMUnitNodeCreatedContext::GetNodeName() const
```

AST · строки 102–102

```
102 Возвращает NodeName
```

<a id="sym-731340"></a>

## FRigVMUnitNodeCreatedContext::GetExternalVariables

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 105 · prototype

```
TArray<FRigVMExternalVariable> FRigVMUnitNodeCreatedContext::GetExternalVariables() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728203)

Комментарий исходника

```
Returns all currently existing external variables
```

<a id="sym-731341"></a>

## FRigVMUnitNodeCreatedContext::AddExternalVariable

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 108 · prototype

```
FName FRigVMUnitNodeCreatedContext::AddExternalVariable(const FRigVMExternalVariable & InVariableToCreate,FString InDefaultValue=FString ())
```

[Разбор связанной реализации](symbols-0729.md#sym-728204)

Комментарий исходника

```
Creates a new variable within the host of this VM
```

<a id="sym-731342"></a>

## FRigVMUnitNodeCreatedContext::BindPinToExternalVariable

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 111 · prototype

```
bool FRigVMUnitNodeCreatedContext::BindPinToExternalVariable(FString InPinPath,FString InVariablePath)
```

[Разбор связанной реализации](symbols-0729.md#sym-728205)

Комментарий исходника

```
Binds a pin to an external variable on the created node
```

<a id="sym-731343"></a>

## FRigVMUnitNodeCreatedContext::FindVariable

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 114 · prototype

```
FRigVMExternalVariable FRigVMUnitNodeCreatedContext::FindVariable(FName InVariableName) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728206)

Комментарий исходника

```
Returns a variable given a name (or a non-valid variable if not found)
```

<a id="sym-731344"></a>

## FRigVMUnitNodeCreatedContext::FindFirstVariableOfType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 117 · prototype

```
FName FRigVMUnitNodeCreatedContext::FindFirstVariableOfType(FName InCPPTypeName) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728207)

Комментарий исходника

```
Returns the name of the first variable given a(or NAME_None if not found)
```

<a id="sym-731345"></a>

## FRigVMUnitNodeCreatedContext::FindFirstVariableOfType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 124 · function

```
FName FRigVMUnitNodeCreatedContext::FindFirstVariableOfType() const
```

AST · строки 124–127

```
126 Возвращает FindFirstVariableOfType(TBaseStructure<T>::Get())
```

<a id="sym-731346"></a>

## FRigVMUnitNodeCreatedContext::FindFirstVariableOfType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 134 · function

```
FName FRigVMUnitNodeCreatedContext::FindFirstVariableOfType() const
```

AST · строки 134–137

```
136 Возвращает FindFirstVariableOfType(T::StaticStruct())
```

<a id="sym-731347"></a>

## FRigVMUnitNodeCreatedContext::FindFirstVariableOfType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 144 · function

```
FName FRigVMUnitNodeCreatedContext::FindFirstVariableOfType() const
```

AST · строки 144–147

```
146 Возвращает FindFirstVariableOfType(T::StaticClass())
```

<a id="sym-731348"></a>

## FRigVMUnitNodeCreatedContext::FindFirstVariableOfType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 154 · function

```
FName FRigVMUnitNodeCreatedContext::FindFirstVariableOfType() const
```

AST · строки 154–157

```
156 Возвращает FindFirstVariableOfType(StaticEnum<T>())
```

<a id="sym-731349"></a>

## FRigVMUnitNodeCreatedContext::GetAllExternalVariablesDelegate

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 159 · function

```
FRigVMGetExternalVariablesDelegate & FRigVMUnitNodeCreatedContext::GetAllExternalVariablesDelegate()
```

Границы Ctags · строки 159–159

```
159 Возвращает AllExternalVariablesDelegate
```

<a id="sym-731350"></a>

## FRigVMUnitNodeCreatedContext::GetCreateExternalVariableDelegate

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 160 · function

```
FRigVMCreateExternalVariableDelegate & FRigVMUnitNodeCreatedContext::GetCreateExternalVariableDelegate()
```

Границы Ctags · строки 160–160

```
160 Возвращает CreateExternalVariableDelegate
```

<a id="sym-731351"></a>

## FRigVMUnitNodeCreatedContext::GetBindPinToExternalVariableDelegate

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 161 · function

```
FRigVMBindPinToExternalVariableDelegate & FRigVMUnitNodeCreatedContext::GetBindPinToExternalVariableDelegate()
```

Границы Ctags · строки 161–161

```
161 Возвращает BindPinToExternalVariableDelegate
```

<a id="sym-731352"></a>

## FRigVMUnitNodeCreatedContext::FindFirstVariableOfType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 175 · prototype

```
FName FRigVMUnitNodeCreatedContext::FindFirstVariableOfType(UObject * InCPPTypeObject) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728208)

<a id="sym-731353"></a>

## FRigVMStruct::~FRigVMStruct

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 189 · prototype

```
FRigVMStruct::~FRigVMStruct()
```

Явное объявление · строки 189–189

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-731354"></a>

## FRigVMStruct::ProcessPinLabelForInjection

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 190 · function

```
FString FRigVMStruct::ProcessPinLabelForInjection(const FString & InLabel) const
```

AST · строки 190–190

```
190 Возвращает InLabel
```

<a id="sym-731355"></a>

## FRigVMStruct::GetEventName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 191 · function

```
FName FRigVMStruct::GetEventName() const
```

AST · строки 191–191

```
191 Возвращает NAME_None
```

<a id="sym-731356"></a>

## FRigVMStruct::CanOnlyExistOnce

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 192 · function

```
bool FRigVMStruct::CanOnlyExistOnce() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 192–192

```
192 Возвращает false
```

<a id="sym-731357"></a>

## FRigVMStruct::GetUnitLabel

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 193 · function

```
FString FRigVMStruct::GetUnitLabel() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–193

```
193 Возвращает FString()
```

<a id="sym-731358"></a>

## FRigVMStruct::GetUnitSubTitle

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 194 · function

```
FString FRigVMStruct::GetUnitSubTitle() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–194

```
194 Возвращает FString()
```

<a id="sym-731359"></a>

## FRigVMStruct::GetExecuteContextStruct

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 199 · function

```
const UScriptStruct * FRigVMStruct::GetExecuteContextStruct() const
```

Возвращает результат FRigVMExecuteContext::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–199

```
199 Возвращает FRigVMExecuteContext::StaticStruct()
```

<a id="sym-731360"></a>

## FRigVMStruct::Initialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 202 · function

```
void FRigVMStruct::Initialize()
```

AST · строки 202–202

```
202 Пустое тело функции.
```

<a id="sym-731361"></a>

## FRigVMStruct::Execute

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 205 · function

```
void FRigVMStruct::Execute()
```

AST · строки 205–205

```
205 Пустое тело функции.
```

<a id="sym-731362"></a>

## FRigVMStruct::GetNumSlices

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 208 · function

```
int32 FRigVMStruct::GetNumSlices() const
```

AST · строки 208–208

```
208 Возвращает 1
```

<a id="sym-731363"></a>

## FRigVMStruct::IsForLoop

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 210 · prototype

```
bool FRigVMStruct::IsForLoop() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728220)

<a id="sym-731364"></a>

## FRigVMStruct::IsControlFlowNode

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 211 · prototype

```
bool FRigVMStruct::IsControlFlowNode() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728221)

<a id="sym-731365"></a>

## FRigVMStruct::GetControlFlowBlocks

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 212 · prototype

```
const TArray<FName> & FRigVMStruct::GetControlFlowBlocks() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728222)

<a id="sym-731366"></a>

## FRigVMStruct::IsControlFlowBlockSliced

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 214 · function

```
const bool FRigVMStruct::IsControlFlowBlockSliced(const FName & InBlockName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 214–214

```
214 Возвращает false
```

<a id="sym-731367"></a>

## FRigVMStruct::OnUnitNodeCreated

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 217 · function

```
void FRigVMStruct::OnUnitNodeCreated(FRigVMUnitNodeCreatedContext & InContext) const
```

AST · строки 217–217

```
217 Пустое тело функции.
```

<a id="sym-731368"></a>

## FRigVMStruct::GetWorkflows

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 220 · prototype

```
TArray<FRigVMUserWorkflow> FRigVMStruct::GetWorkflows(ERigVMUserWorkflowType InType,const UObject * InSubject) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728223)

Комментарий исходника

```
user workflow
```

<a id="sym-731369"></a>

## FRigVMStruct::ValidateStruct

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 223 · prototype

```
bool FRigVMStruct::ValidateStruct(UScriptStruct * InStruct,FString * OutErrorMessage)
```

[Разбор связанной реализации](symbols-0729.md#sym-728225)

<a id="sym-731370"></a>

## FRigVMStruct::CheckPinType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 224 · prototype

```
bool FRigVMStruct::CheckPinType(UScriptStruct * InStruct,const FName & PinName,const FString & ExpectedType,FString * OutErrorMessage=nullptr)
```

[Разбор связанной реализации](symbols-0729.md#sym-728227)

<a id="sym-731371"></a>

## FRigVMStruct::CheckPinDirection

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 225 · prototype

```
bool FRigVMStruct::CheckPinDirection(UScriptStruct * InStruct,const FName & PinName,const FName & InDirectionMetaName)
```

[Разбор связанной реализации](symbols-0729.md#sym-728226)

<a id="sym-731372"></a>

## FRigVMStruct::GetPinDirectionFromProperty

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 226 · prototype

```
ERigVMPinDirection FRigVMStruct::GetPinDirectionFromProperty(FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0729.md#sym-728232)

<a id="sym-731373"></a>

## FRigVMStruct::CheckPinExists

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 227 · prototype

```
bool FRigVMStruct::CheckPinExists(UScriptStruct * InStruct,const FName & PinName,const FString & ExpectedType=FString (),FString * OutErrorMessage=nullptr)
```

[Разбор связанной реализации](symbols-0729.md#sym-728228)

<a id="sym-731374"></a>

## FRigVMStruct::CheckMetadata

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 228 · prototype

```
bool FRigVMStruct::CheckMetadata(UScriptStruct * InStruct,const FName & PinName,const FName & InMetadataKey,FString * OutErrorMessage=nullptr)
```

[Разбор связанной реализации](symbols-0729.md#sym-728229)

<a id="sym-731375"></a>

## FRigVMStruct::CheckFunctionExists

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 229 · prototype

```
bool FRigVMStruct::CheckFunctionExists(UScriptStruct * InStruct,const FName & FunctionName,FString * OutErrorMessage=nullptr)
```

[Разбор связанной реализации](symbols-0729.md#sym-728230)

<a id="sym-731376"></a>

## FRigVMStruct::ShouldCreatePinForProperty

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 230 · prototype

```
bool FRigVMStruct::ShouldCreatePinForProperty(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728231)

<a id="sym-731377"></a>

## FRigVMStruct::ExportToFullyQualifiedText

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 232 · prototype

```
FString FRigVMStruct::ExportToFullyQualifiedText(const FProperty * InMemberProperty,const uint8 * InMemberMemoryPtr,bool bUseQuotes=true)
```

[Разбор связанной реализации](symbols-0729.md#sym-728233)

<a id="sym-731378"></a>

## FRigVMStruct::ExportToFullyQualifiedText

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 233 · prototype

```
FString FRigVMStruct::ExportToFullyQualifiedText(const UScriptStruct * InStruct,const uint8 * InStructMemoryPtr,bool bUseQuotes=true)
```

[Разбор связанной реализации](symbols-0729.md#sym-728234)

<a id="sym-731379"></a>

## FRigVMStruct::ExportToFullyQualifiedText

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 239 · function

```
FString FRigVMStruct::ExportToFullyQualifiedText(const T & InStructValue)
```

AST · строки 239–242

```
241 Возвращает ExportToFullyQualifiedText(TBaseStructure<T>::Get(), (const uint8*)&InStructValue)
```

<a id="sym-731380"></a>

## FRigVMStruct::ExportToFullyQualifiedText

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 248 · function

```
FString FRigVMStruct::ExportToFullyQualifiedText(const T & InStructValue)
```

AST · строки 248–251

```
250 Возвращает ExportToFullyQualifiedText(T::StaticStruct(), (const uint8*)&InStructValue)
```

<a id="sym-731381"></a>

## FRigVMStruct::ExportToFullyQualifiedText

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 253 · prototype

```
FString FRigVMStruct::ExportToFullyQualifiedText(const UScriptStruct * InScriptStruct,const FName & InPropertyName,const uint8 * InStructMemoryPointer=nullptr,bool bUseQuotes=true) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728235)

<a id="sym-731382"></a>

## FRigVMStruct::GetNextAggregateName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 255 · prototype

```
FName FRigVMStruct::GetNextAggregateName(const FName & InLastAggregatePinName) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728236)

<a id="sym-731383"></a>

## FRigVMStruct::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 256 · function

```
FRigVMStructUpgradeInfo FRigVMStruct::GetUpgradeInfo() const
```

Возвращает результат FRigVMStructUpgradeInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–256

```
256 Возвращает FRigVMStructUpgradeInfo()
```

<a id="sym-731384"></a>

## FRigVMStruct::HasMetaData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 312 · function

```
bool FRigVMStruct::HasMetaData(const UScriptStruct * InStruct,const FName & InMetaDataKey)
```

AST · строки 312–322

```
314 Цикл — for (const UScriptStruct* Current = InStruct; Current; Current = Cast<UScriptStruct>(Current->GetSuperStruct()))
316   Если (Current->HasMetaData(InMetaDataKey))
318     Возвращает true
321 Возвращает false
```

<a id="sym-731385"></a>

## FRigVMStruct::GetRatioFromIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 327 · prototype

```
float FRigVMStruct::GetRatioFromIndex(int32 InIndex,int32 InCount)
```

[Разбор связанной реализации](symbols-0729.md#sym-728219)

<a id="sym-731386"></a>

## FRigVMStruct::GetDefaultValues

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 328 · prototype

```
TMap<FName,FString> FRigVMStruct::GetDefaultValues(UScriptStruct * InScriptStruct) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728237)

<a id="sym-731387"></a>

## FRigVMStruct::GetDefaultValues

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 329 · prototype

```
TMap<FName,FString> FRigVMStruct::GetDefaultValues(const void * InValue,UScriptStruct * InScriptStruct)
```

[Разбор связанной реализации](symbols-0729.md#sym-728238)

<a id="sym-731388"></a>

## FRigVMStruct::ApplyUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 330 · prototype

```
bool FRigVMStruct::ApplyUpgradeInfo(const FRigVMStructUpgradeInfo & InUpgradeInfo)
```

[Разбор связанной реализации](symbols-0729.md#sym-728241)

<a id="sym-731389"></a>

## FRigVMStruct::GetSupportedWorkflows

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 331 · function

```
TArray<FRigVMUserWorkflow> FRigVMStruct::GetSupportedWorkflows(const UObject * InSubject) const
```

AST · строки 331–331

```
331 Возвращает TArray<FRigVMUserWorkflow>()
```

<a id="sym-731390"></a>

## FRigVMStruct::GetControlFlowBlocks_Impl

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 334 · prototype

```
const TArray<FName> & FRigVMStruct::GetControlFlowBlocks_Impl() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728242)

<a id="sym-731391"></a>

## FRigVMStruct::ValidateControlFlowBlocks

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 338 · prototype

```
void FRigVMStruct::ValidateControlFlowBlocks(const TArray<FName> & InBlocks)
```

[Разбор связанной реализации](symbols-0729.md#sym-728243)

<a id="sym-731392"></a>

## FRigVMStructMutable::~FRigVMStructMutable

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStruct.h, строка 355 · prototype

```
FRigVMStructMutable::~FRigVMStructMutable()
```

Явное объявление · строки 355–355

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-731393"></a>

## FRigVMStructTestBase::FRigVMStructTestBase

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStructTest.h, строка 12 · function

```
FRigVMStructTestBase::FRigVMStructTestBase(const FString & InName,bool bIsComplex)
```

AST · строки 12–17

```
13 Инициализирует — : FAutomationTestBase(InName, bIsComplex) , ExtendedExecuteContext(nullptr) , ExecuteContext(DefaultExecuteContext)
16 Пустое тело функции.
```

<a id="sym-731394"></a>

## FRigVMStructTestBase::~FRigVMStructTestBase

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStructTest.h, строка 19 · prototype

```
FRigVMStructTestBase::~FRigVMStructTestBase()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-731395"></a>

## FRigVMStructTestBase::Initialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStructTest.h, строка 21 · function

```
void FRigVMStructTestBase::Initialize()
```

AST · строки 21–25

```
23 Записывает в ExtendedExecuteContext значение FRigVMExtendedExecuteContext(ExecuteContextType::StaticStruct())
24 Записывает в ExecuteContext значение ExtendedExecuteContext.GetPublicData<ExecuteContextType>()
```

<a id="sym-731396"></a>

## FRigVMStructUpgradeInfo::FRigVMStructUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStructUpgradeInfo.h, строка 17 · prototype

```
UE_API FRigVMStructUpgradeInfo::FRigVMStructUpgradeInfo()
```

[Разбор связанной реализации](symbols-0729.md#sym-728209)

<a id="sym-731397"></a>

## FRigVMStructUpgradeInfo::FRigVMStructUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStructUpgradeInfo.h, строка 20 · function

```
FRigVMStructUpgradeInfo::FRigVMStructUpgradeInfo(const Old & InOld,const New & InNew)
```

AST · строки 20–27

```
22 Записывает в OldStruct значение Old::StaticStruct()
23 Записывает в NewStruct значение New::StaticStruct()
24 Записывает в OldDispatchFunction значение NAME_None
25 Записывает в NewDispatchFunction значение NAME_None
26 Вызывает SetDefaultValues(&InNew)
```

<a id="sym-731398"></a>

## FRigVMStructUpgradeInfo::FRigVMStructUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStructUpgradeInfo.h, строка 29 · function

```
FRigVMStructUpgradeInfo::FRigVMStructUpgradeInfo(UScriptStruct * InOldDispatchStruct,UScriptStruct * InNewDispatchStruct,const FName & InOldDispatchFunction,const FName & InNewDispatchFunction)
```

AST · строки 29–35

```
31 Записывает в OldStruct значение InOldDispatchStruct
32 Записывает в NewStruct значение InNewDispatchStruct
33 Записывает в OldDispatchFunction значение InOldDispatchFunction
34 Записывает в NewDispatchFunction значение InNewDispatchFunction
```

<a id="sym-731399"></a>

## FRigVMStructUpgradeInfo::IsValid

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStructUpgradeInfo.h, строка 40 · prototype

```
UE_API bool FRigVMStructUpgradeInfo::IsValid() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728212)

Комментарий исходника

```
returns true if this upgrade info can be applied
```

<a id="sym-731400"></a>

## FRigVMStructUpgradeInfo::GetOldStruct

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStructUpgradeInfo.h, строка 43 · function

```
UScriptStruct * FRigVMStructUpgradeInfo::GetOldStruct() const
```

AST · строки 43–43

```
43 Возвращает OldStruct
```

<a id="sym-731401"></a>

## FRigVMStructUpgradeInfo::GetNewStruct

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStructUpgradeInfo.h, строка 46 · function

```
UScriptStruct * FRigVMStructUpgradeInfo::GetNewStruct() const
```

AST · строки 46–46

```
46 Возвращает NewStruct
```

<a id="sym-731402"></a>

## FRigVMStructUpgradeInfo::GetDefaultValues

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStructUpgradeInfo.h, строка 49 · function

```
const TMap<FName,FString> & FRigVMStructUpgradeInfo::GetDefaultValues() const
```

Границы Ctags · строки 49–49

```
49 Возвращает DefaultValues
```

<a id="sym-731403"></a>

## FRigVMStructUpgradeInfo::GetDefaultValueForPin

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStructUpgradeInfo.h, строка 52 · prototype

```
UE_API const FString & FRigVMStructUpgradeInfo::GetDefaultValueForPin(const FName & InPinName) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728213)

Комментарий исходника

```
returns the default value for a given pin
```

<a id="sym-731404"></a>

## FRigVMStructUpgradeInfo::SetDefaultValueForPin

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStructUpgradeInfo.h, строка 55 · prototype

```
UE_API void FRigVMStructUpgradeInfo::SetDefaultValueForPin(const FName & InPinName,const FString & InDefaultValue)
```

[Разбор связанной реализации](symbols-0729.md#sym-728214)

Комментарий исходника

```
sets the default value for a given pin
```

<a id="sym-731405"></a>

## FRigVMStructUpgradeInfo::AddRemappedPin

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStructUpgradeInfo.h, строка 58 · prototype

```
UE_API void FRigVMStructUpgradeInfo::AddRemappedPin(const FString & InOldPinPath,const FString & InNewPinPath,bool bAsInput=true,bool bAsOutput=true)
```

[Разбор связанной реализации](symbols-0729.md#sym-728215)

Комментарий исходника

```
adds a pin to be remapped
```

<a id="sym-731406"></a>

## FRigVMStructUpgradeInfo::RemapPin

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStructUpgradeInfo.h, строка 61 · prototype

```
UE_API FString FRigVMStructUpgradeInfo::RemapPin(const FString & InPinPath,bool bIsInput,bool bContainsNodeName) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728216)

Комментарий исходника

```
remaps a pin path based on our internals
```

<a id="sym-731407"></a>

## FRigVMStructUpgradeInfo::AddAggregatePin

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStructUpgradeInfo.h, строка 64 · prototype

```
UE_API FString FRigVMStructUpgradeInfo::AddAggregatePin(FString InPinName=FString ())
```

[Разбор связанной реализации](symbols-0729.md#sym-728217)

Комментарий исходника

```
adds a new aggregate pin
```

<a id="sym-731408"></a>

## FRigVMStructUpgradeInfo::GetAggregatePins

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStructUpgradeInfo.h, строка 67 · function

```
const TArray<FString> & FRigVMStructUpgradeInfo::GetAggregatePins() const
```

Границы Ctags · строки 67–67

```
67 Возвращает AggregatePins
```

<a id="sym-731409"></a>

## FRigVMStructUpgradeInfo::GetTypeMapFromStruct

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStructUpgradeInfo.h, строка 70 · prototype

```
UE_API FRigVMTemplateTypeMap FRigVMStructUpgradeInfo::GetTypeMapFromStruct(UScriptStruct * InScriptStruct)
```

[Разбор связанной реализации](symbols-0729.md#sym-728211)

Комментарий исходника

```
returns a type map representing the struct members
```

<a id="sym-731410"></a>

## FRigVMStructUpgradeInfo::SetDefaultValues

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMStructUpgradeInfo.h, строка 105 · prototype

```
UE_API void FRigVMStructUpgradeInfo::SetDefaultValues(const void * InNewStructMemory)
```

[Разбор связанной реализации](symbols-0729.md#sym-728218)

Комментарий исходника

```
sets the default values from the new struct.
```

<a id="sym-731411"></a>

## DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 37 · prototype

```
DECLARE_DELEGATE_RetVal_ThreeParams(FRigVMTemplateTypeMap,FRigVMTemplate_NewArgumentTypeDelegate,const FName &,TRigVMTypeIndex,const FRigVMRegistryHandle &)
```

Явное объявление · строки 37–37

```
Объявляет одноадресный делегат. Аргументы объявления — (FRigVMTemplateTypeMap,FRigVMTemplate_NewArgumentTypeDelegate,const FName &,TRigVMTypeIndex,const FRigVMRegistryHandle &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-731412"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 38 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FRigVMDispatchFactory *,FRigVMTemplate_GetDispatchFactoryDelegate,const FRigVMRegistryHandle &)
```

Явное объявление · строки 38–38

```
Объявляет одноадресный делегат. Аргументы объявления — (FRigVMDispatchFactory *,FRigVMTemplate_GetDispatchFactoryDelegate,const FRigVMRegistryHandle &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-731413"></a>

## FRigVMTemplateArgumentType::FRigVMTemplateArgumentType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 57 · function

```
FRigVMTemplateArgumentType::FRigVMTemplateArgumentType()
```

AST · строки 57–63

```
58 Инициализирует — : CPPType(NAME_None) , CPPTypeObject(nullptr)
61 Записывает в CPPType значение RigVMTypeUtils::GetWildCardCPPTypeName()
62 Записывает в CPPTypeObject значение RigVMTypeUtils::GetWildCardCPPTypeObject()
```

<a id="sym-731414"></a>

## FRigVMTemplateArgumentType::FRigVMTemplateArgumentType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 65 · prototype

```
FRigVMTemplateArgumentType::FRigVMTemplateArgumentType(const FName & InCPPType,UObject * InCPPTypeObject=nullptr,bool bIsSerializing=false)
```

[Разбор связанной реализации](symbols-0729.md#sym-728244)

<a id="sym-731415"></a>

## FRigVMTemplateArgumentType::FRigVMTemplateArgumentType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 67 · function

```
FRigVMTemplateArgumentType::FRigVMTemplateArgumentType(UClass * InClass,RigVMTypeUtils::EClassArgType InClassArgType=RigVMTypeUtils::EClassArgType::AsObject)
```

AST · строки 67–71

```
68 Инициализирует — : CPPType(*RigVMTypeUtils::CPPTypeFromObject(InClass, InClassArgType)) , CPPTypeObject(InClass)
70 Пустое тело функции.
```

<a id="sym-731416"></a>

## FRigVMTemplateArgumentType::FRigVMTemplateArgumentType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 73 · function

```
FRigVMTemplateArgumentType::FRigVMTemplateArgumentType(UScriptStruct * InScriptStruct)
```

AST · строки 73–77

```
74 Инициализирует — : CPPType(*RigVMTypeUtils::GetUniqueStructTypeName(InScriptStruct)) , CPPTypeObject(InScriptStruct)
76 Пустое тело функции.
```

<a id="sym-731417"></a>

## FRigVMTemplateArgumentType::FRigVMTemplateArgumentType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 79 · function

```
FRigVMTemplateArgumentType::FRigVMTemplateArgumentType(UEnum * InEnum)
```

AST · строки 79–83

```
80 Инициализирует — : CPPType(*RigVMTypeUtils::CPPTypeFromEnum(InEnum)) , CPPTypeObject(InEnum)
82 Пустое тело функции.
```

<a id="sym-731418"></a>

## FRigVMTemplateArgumentType::IsValid

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 85 · function

```
bool FRigVMTemplateArgumentType::IsValid() const
```

AST · строки 85–88

```
87 Возвращает !CPPType.IsNone()
```

<a id="sym-731419"></a>

## FRigVMTemplateArgumentType::IsUnknownType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 90 · function

```
bool FRigVMTemplateArgumentType::IsUnknownType() const
```

AST · строки 90–97

```
92 Если (CPPTypeObject)
94   Возвращает CPPTypeObject == RigVMTypeUtils::GetWildCardCPPTypeObject()
96 Возвращает false
```

<a id="sym-731420"></a>

## FRigVMTemplateArgumentType::Serialize_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 99 · prototype

```
void FRigVMTemplateArgumentType::Serialize_NoLock(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0729.md#sym-728245)

<a id="sym-731421"></a>

## FRigVMTemplateArgumentType::Array

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 101 · function

```
FRigVMTemplateArgumentType FRigVMTemplateArgumentType::Array()
```

AST · строки 101–104

```
103 Возвращает FRigVMTemplateArgumentType(RigVMTypeUtils::GetWildCardArrayCPPTypeName(), RigVMTypeUtils::GetWildCardCPPTypeObject())
```

<a id="sym-731422"></a>

## FRigVMTemplateArgumentType::operator ==

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 106 · function

```
bool FRigVMTemplateArgumentType::operator ==(const FRigVMTemplateArgumentType & InOther) const
```

Результат определяет оператор == для левого операнда CPPType и правого операнда InOther.CPPType.

AST · строки 106–109

```
108 Возвращает CPPType == InOther.CPPType
```

<a id="sym-731423"></a>

## FRigVMTemplateArgumentType::operator !=

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 111 · function

```
bool FRigVMTemplateArgumentType::operator !=(const FRigVMTemplateArgumentType & InOther) const
```

Результат определяет оператор != для левого операнда CPPType и правого операнда InOther.CPPType.

AST · строки 111–114

```
113 Возвращает CPPType != InOther.CPPType
```

<a id="sym-731424"></a>

## GetTypeHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 116 · function

```
uint32 GetTypeHash(const FRigVMTemplateArgumentType & InType)
```

AST · строки 116–119

```
118 Возвращает GetTypeHash(InType.CPPType.ToString())
```

<a id="sym-731425"></a>

## FRigVMTemplateArgumentType::GetCPPTypeObjectPath

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 121 · function

```
FName FRigVMTemplateArgumentType::GetCPPTypeObjectPath() const
```

AST · строки 121–128

```
123 Если (CPPTypeObject)
125   Возвращает *CPPTypeObject->GetPathName()
127 Возвращает NAME_None
```

<a id="sym-731426"></a>

## FRigVMTemplateArgumentType::IsWildCard

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 130 · function

```
bool FRigVMTemplateArgumentType::IsWildCard() const
```

AST · строки 130–135

```
132 Возвращает CPPTypeObject == RigVMTypeUtils::GetWildCardCPPTypeObject() || CPPType == RigVMTypeUtils::GetWildCardCPPTypeName() || CPPType == RigVMTypeUtils::GetWildCardArrayCPPTypeName()
```

<a id="sym-731427"></a>

## FRigVMTemplateArgumentType::IsArray

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 137 · function

```
bool FRigVMTemplateArgumentType::IsArray() const
```

AST · строки 137–140

```
139 Возвращает RigVMTypeUtils::IsArrayType(CPPType.ToString())
```

<a id="sym-731428"></a>

## FRigVMTemplateArgumentType::GetBaseCPPType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 142 · function

```
FString FRigVMTemplateArgumentType::GetBaseCPPType() const
```

AST · строки 142–149

```
144 Если (IsArray())
146   Возвращает RigVMTypeUtils::BaseTypeFromArrayType(CPPType.ToString())
148 Возвращает CPPType.ToString()
```

<a id="sym-731429"></a>

## FRigVMTemplateArgumentType::ConvertToArray

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 151 · function

```
FRigVMTemplateArgumentType & FRigVMTemplateArgumentType::ConvertToArray()
```

Границы Ctags · строки 151–155

```
153 Записывает в CPPType значение *RigVMTypeUtils::ArrayTypeFromBaseType(CPPType.ToString())
154 Возвращает *this
```

<a id="sym-731430"></a>

## FRigVMTemplateArgumentType::ConvertToBaseElement

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 157 · function

```
FRigVMTemplateArgumentType & FRigVMTemplateArgumentType::ConvertToBaseElement()
```

Границы Ctags · строки 157–161

```
159 Записывает в CPPType значение *RigVMTypeUtils::BaseTypeFromArrayType(CPPType.ToString())
160 Возвращает *this
```

<a id="sym-731431"></a>

## FRigVMTemplateArgument::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 170 · prototype

```
FRigVMTemplateArgument::DECLARE_DELEGATE_RetVal_TwoParams(bool,FTypeFilter,const TRigVMTypeIndex &,const FRigVMRegistryHandle &)
```

Явное объявление · строки 170–170

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FTypeFilter,const TRigVMTypeIndex &,const FRigVMRegistryHandle &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-731432"></a>

## FRigVMTemplateArgument::FRigVMTemplateArgument

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 208 · prototype

```
FRigVMTemplateArgument::FRigVMTemplateArgument()
```

[Разбор связанной реализации](symbols-0729.md#sym-728246)

Комментарий исходника

```
default constructor
```

<a id="sym-731433"></a>

## FRigVMTemplateArgument::FRigVMTemplateArgument

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 210 · prototype

```
FRigVMTemplateArgument::FRigVMTemplateArgument(const FName & InName,ERigVMPinDirection InDirection)
```

[Разбор связанной реализации](symbols-0729.md#sym-728247)

<a id="sym-731434"></a>

## FRigVMTemplateArgument::FRigVMTemplateArgument

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 211 · prototype

```
FRigVMTemplateArgument::FRigVMTemplateArgument(const FName & InName,ERigVMPinDirection InDirection,TRigVMTypeIndex InType,const FRigVMRegistryHandle & InRegistry)
```

[Разбор связанной реализации](symbols-0729.md#sym-728251)

<a id="sym-731435"></a>

## FRigVMTemplateArgument::FRigVMTemplateArgument

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 212 · prototype

```
FRigVMTemplateArgument::FRigVMTemplateArgument(const FName & InName,ERigVMPinDirection InDirection,const TArray<TRigVMTypeIndex> & InTypeIndices,const FRigVMRegistryHandle & InRegistry)
```

[Разбор связанной реализации](symbols-0729.md#sym-728252)

<a id="sym-731436"></a>

## FRigVMTemplateArgument::FRigVMTemplateArgument

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 213 · prototype

```
FRigVMTemplateArgument::FRigVMTemplateArgument(const FName & InName,ERigVMPinDirection InDirection,const TArray<ETypeCategory> & InTypeCategories,TFunction<bool (const TRigVMTypeIndex &,const FRigVMRegistryHandle &)> InFilterType,const FRigVMRegistryHandle & InRegistry)
```

[Разбор связанной реализации](symbols-0729.md#sym-728253)

<a id="sym-731437"></a>

## FRigVMTemplateArgument::GetName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 216 · function

```
const FName & FRigVMTemplateArgument::GetName() const
```

Границы Ctags · строки 216–216

```
216 Возвращает Name
```

<a id="sym-731438"></a>

## FRigVMTemplateArgument::GetDirection

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 219 · function

```
ERigVMPinDirection FRigVMTemplateArgument::GetDirection() const
```

AST · строки 219–219

```
219 Возвращает Direction
```

<a id="sym-731439"></a>

## FRigVMTemplateArgument::SupportsTypeIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 223 · prototype

```
bool FRigVMTemplateArgument::SupportsTypeIndex(TRigVMTypeIndex InTypeIndex,TRigVMTypeIndex * OutTypeIndex=nullptr) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728258)

Комментарий исходника

```
returns true if this argument supports a given type across a set of permutations
```

<a id="sym-731440"></a>

## FRigVMTemplateArgument::SupportsTypeIndex_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 224 · prototype

```
bool FRigVMTemplateArgument::SupportsTypeIndex_NoLock(const FRigVMRegistryHandle & InRegistry,TRigVMTypeIndex InTypeIndex,TRigVMTypeIndex * OutTypeIndex=nullptr) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728259)

<a id="sym-731441"></a>

## FRigVMTemplateArgument::GetAllTypes

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 228 · prototype

```
void FRigVMTemplateArgument::GetAllTypes(TArray<TRigVMTypeIndex> & OutTypes) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728271)

Комментарий исходника

```
returns the flat list of types (including duplicates) of this argument
```

<a id="sym-731442"></a>

## FRigVMTemplateArgument::GetAllTypes_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 229 · prototype

```
void FRigVMTemplateArgument::GetAllTypes_NoLock(TArray<TRigVMTypeIndex> & OutTypes,const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728272)

<a id="sym-731443"></a>

## FRigVMTemplateArgument::GetTypeIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 231 · prototype

```
TRigVMTypeIndex FRigVMTemplateArgument::GetTypeIndex(const int32 InIndex) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728273)

<a id="sym-731444"></a>

## FRigVMTemplateArgument::GetTypeIndex_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 232 · prototype

```
TRigVMTypeIndex FRigVMTemplateArgument::GetTypeIndex_NoLock(const int32 InIndex,const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728274)

<a id="sym-731445"></a>

## FRigVMTemplateArgument::TryToGetTypeIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 233 · prototype

```
TOptional<TRigVMTypeIndex> FRigVMTemplateArgument::TryToGetTypeIndex(const int32 InIndex) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728276)

<a id="sym-731446"></a>

## FRigVMTemplateArgument::TryToGetTypeIndex_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 234 · prototype

```
TOptional<TRigVMTypeIndex> FRigVMTemplateArgument::TryToGetTypeIndex_NoLock(const int32 InIndex,const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728277)

<a id="sym-731447"></a>

## FRigVMTemplateArgument::GetNumTypes

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 235 · prototype

```
int32 FRigVMTemplateArgument::GetNumTypes(const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728280)

<a id="sym-731448"></a>

## FRigVMTemplateArgument::GetNumTypes_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 236 · prototype

```
int32 FRigVMTemplateArgument::GetNumTypes_NoLock(const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728283)

<a id="sym-731449"></a>

## FRigVMTemplateArgument::AddTypeIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 237 · prototype

```
void FRigVMTemplateArgument::AddTypeIndex(const TRigVMTypeIndex InTypeIndex)
```

[Разбор связанной реализации](symbols-0729.md#sym-728286)

<a id="sym-731450"></a>

## FRigVMTemplateArgument::RemoveType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 238 · prototype

```
void FRigVMTemplateArgument::RemoveType(const int32 InIndex)
```

[Разбор связанной реализации](symbols-0729.md#sym-728287)

<a id="sym-731451"></a>

## FRigVMTemplateArgument::ForEachType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 239 · prototype

```
void FRigVMTemplateArgument::ForEachType(TFunction<bool (const TRigVMTypeIndex InType)> && InCallback,const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728288)

<a id="sym-731452"></a>

## FRigVMTemplateArgument::FindTypeIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 240 · prototype

```
int32 FRigVMTemplateArgument::FindTypeIndex(const TRigVMTypeIndex InTypeIndex,const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728278)

<a id="sym-731453"></a>

## FRigVMTemplateArgument::IndexOfByPredicate

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 243 · function

```
int32 FRigVMTemplateArgument::IndexOfByPredicate(Predicate Pred,const FRigVMRegistryHandle & InRegistry) const
```

AST · строки 243–273

```
245 Если (!bUseCategories)
247   Возвращает TypeIndices.IndexOfByPredicate(Pred)
249 Если (FilterType)
251   Объявляет — bool bFound = false;
252   Объявляет — int32 ValidIndex = 0;
253   Вызывает CategoryViews(TypeCategories, InRegistry).ForEachType([this, &ValidIndex, &bFound, Pred, &InRegistry](const TRigVMTypeIndex Type) { if (FilterType(Type, InRegistry)) { if (Pred(Type)) { bFound = true; return false; } ValidIndex++; } return true; })
266   Если (bFound)
268     Возвращает ValidIndex
270   Возвращает INDEX_NONE
272 Возвращает CategoryViews(TypeCategories, InRegistry).IndexOfByPredicate(Pred)
```

<a id="sym-731454"></a>

## FRigVMTemplateArgument::IndexOfByPredicate::__anon2e5ea9f30102

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 254 · function

```
FRigVMTemplateArgument::IndexOfByPredicate::__anon2e5ea9f30102(const TRigVMTypeIndex Type)
```

Лямбда AST · строки 254–265

```
253 Захват лямбды — [this, &ValidIndex, &bFound, Pred, &InRegistry]
255 Если (FilterType(Type, InRegistry))
257   Если (Pred(Type))
259     Записывает в bFound значение true
260     Возвращает false
262   Операция — ValidIndex++
264 Возвращает true
```

<a id="sym-731455"></a>

## FRigVMTemplateArgument::GetSupportedTypeIndices

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 276 · prototype

```
TArray<TRigVMTypeIndex> FRigVMTemplateArgument::GetSupportedTypeIndices(const TArray<int32> & InPermutationIndices=TArray<int32> ()) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728290)

Комментарий исходника

```
returns an array of all of the supported types
```

<a id="sym-731456"></a>

## FRigVMTemplateArgument::GetSupportedTypeIndices_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 277 · prototype

```
TArray<TRigVMTypeIndex> FRigVMTemplateArgument::GetSupportedTypeIndices_NoLock(const TArray<int32> & InPermutationIndices,const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728291)

<a id="sym-731457"></a>

## FRigVMTemplateArgument::GetSupportedTypeStrings

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 280 · prototype

```
TArray<FString> FRigVMTemplateArgument::GetSupportedTypeStrings(const TArray<int32> & InPermutationIndices=TArray<int32> ()) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728294)

Комментарий исходника

```
returns an array of all supported types as strings. this is used for automated testing only.
```

<a id="sym-731458"></a>

## FRigVMTemplateArgument::GetSupportedTypeStrings_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 281 · prototype

```
TArray<FString> FRigVMTemplateArgument::GetSupportedTypeStrings_NoLock(const TArray<int32> & InPermutationIndices,const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728295)

<a id="sym-731459"></a>

## FRigVMTemplateArgument::IsSingleton

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 284 · prototype

```
bool FRigVMTemplateArgument::IsSingleton(const TArray<int32> & InPermutationIndices=TArray<int32> ()) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728260)

Комментарий исходника

```
returns true if an argument is singleton (same type for all variants)
```

<a id="sym-731460"></a>

## FRigVMTemplateArgument::IsSingleton_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 285 · prototype

```
bool FRigVMTemplateArgument::IsSingleton_NoLock(const TArray<int32> & InPermutationIndices,const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728261)

<a id="sym-731461"></a>

## FRigVMTemplateArgument::IsExecute

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 288 · prototype

```
bool FRigVMTemplateArgument::IsExecute() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728262)

Комментарий исходника

```
returns true if this argument is an execute
```

<a id="sym-731462"></a>

## FRigVMTemplateArgument::IsExecute_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 289 · prototype

```
bool FRigVMTemplateArgument::IsExecute_NoLock(const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728263)

<a id="sym-731463"></a>

## FRigVMTemplateArgument::GetArrayType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 292 · prototype

```
EArrayType FRigVMTemplateArgument::GetArrayType() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728265)

Комментарий исходника

```
returns true if the argument uses an array container
```

<a id="sym-731464"></a>

## FRigVMTemplateArgument::GetArrayType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 293 · prototype

```
EArrayType FRigVMTemplateArgument::GetArrayType_NoLock(const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728266)

<a id="sym-731465"></a>

## FRigVMTemplateArgument::GetPermutations

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 299 · prototype

```
const TArray<int32> & FRigVMTemplateArgument::GetPermutations(const TRigVMTypeIndex InType) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728267)

Комментарий исходника

```
Get the map of types to permutation indices
```

<a id="sym-731466"></a>

## FRigVMTemplateArgument::GetPermutations_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 300 · prototype

```
const TArray<int32> & FRigVMTemplateArgument::GetPermutations_NoLock(const TRigVMTypeIndex InType,const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728268)

<a id="sym-731467"></a>

## FRigVMTemplateArgument::InvalidatePermutations

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 301 · prototype

```
void FRigVMTemplateArgument::InvalidatePermutations(const TRigVMTypeIndex InType)
```

[Разбор связанной реализации](symbols-0729.md#sym-728270)

<a id="sym-731468"></a>

## FRigVMTemplateArgument::FRigVMTemplateArgument

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 321 · prototype

```
FRigVMTemplateArgument::FRigVMTemplateArgument(FProperty * InProperty,FRigVMRegistryHandle & InRegistry)
```

[Разбор связанной реализации](symbols-0729.md#sym-728248)

Комментарий исходника

```
constructor from a property. this forces the type to be created
```

<a id="sym-731469"></a>

## FRigVMTemplateArgument::Make

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 324 · prototype

```
FRigVMTemplateArgument FRigVMTemplateArgument::Make(FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0729.md#sym-728249)

Комментарий исходника

```
static make function using a lock to create it
```

<a id="sym-731470"></a>

## FRigVMTemplateArgument::Make_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 327 · prototype

```
FRigVMTemplateArgument FRigVMTemplateArgument::Make_NoLock(FProperty * InProperty)
```

Комментарий исходника

```
static make function using a lock to create it
```

<a id="sym-731471"></a>

## FRigVMTemplateArgument::Make_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 328 · prototype

```
FRigVMTemplateArgument FRigVMTemplateArgument::Make_NoLock(FProperty * InProperty,FRigVMRegistryHandle & InRegistry)
```

[Разбор связанной реализации](symbols-0729.md#sym-728250)

<a id="sym-731472"></a>

## FRigVMTemplateArgument::EnsureValidExecuteType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 330 · prototype

```
void FRigVMTemplateArgument::EnsureValidExecuteType_NoLock(const FRigVMRegistryHandle & InRegistry)
```

[Разбор связанной реализации](symbols-0729.md#sym-728255)

<a id="sym-731473"></a>

## FRigVMTemplateArgument::UpdateTypeToPermutationsSlow

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 333 · prototype

```
void FRigVMTemplateArgument::UpdateTypeToPermutationsSlow(const FRigVMRegistryHandle & InRegistry)
```

[Разбор связанной реализации](symbols-0729.md#sym-728256)

<a id="sym-731474"></a>

## FRigVMTemplateArgument::CategoryViews::CategoryViews

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 348 · prototype

```
FRigVMTemplateArgument::CategoryViews::CategoryViews()
```

Явное объявление · строки 348–348

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-731475"></a>

## FRigVMTemplateArgument::CategoryViews::CategoryViews

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 349 · prototype

```
FRigVMTemplateArgument::CategoryViews::CategoryViews(const TArray<ETypeCategory> & InCategories,const FRigVMRegistryHandle & InRegistry)
```

[Разбор связанной реализации](symbols-0729.md#sym-728297)

<a id="sym-731476"></a>

## FRigVMTemplateArgument::CategoryViews::ForEachType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 351 · prototype

```
void FRigVMTemplateArgument::CategoryViews::ForEachType(TFunction<bool (const TRigVMTypeIndex InType)> && InCallback) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728298)

<a id="sym-731477"></a>

## FRigVMTemplateArgument::CategoryViews::GetTypeIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 353 · prototype

```
TRigVMTypeIndex FRigVMTemplateArgument::CategoryViews::GetTypeIndex(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728299)

<a id="sym-731478"></a>

## FRigVMTemplateArgument::CategoryViews::FindIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 355 · prototype

```
int32 FRigVMTemplateArgument::CategoryViews::FindIndex(const TRigVMTypeIndex InTypeIndex) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728300)

<a id="sym-731479"></a>

## FRigVMTemplateArgument::CategoryViews::IndexOfByPredicate

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 358 · function

```
int32 FRigVMTemplateArgument::CategoryViews::IndexOfByPredicate(Predicate Pred) const
```

AST · строки 358–371

```
360 Объявляет — int32 Offset = 0;
361 Перебор — for (const TArrayView<const TRigVMTypeIndex>& TypeView: Types)
363   Объявляет — const int32 Found = TypeView.IndexOfByPredicate(Pred);
364   Если (Found != INDEX_NONE)
366     Возвращает Found + Offset
368   Обновляет Offset операцией += с TypeView.Num()
370 Возвращает INDEX_NONE
```

<a id="sym-731480"></a>

## FRigVMTemplateArgumentInfo::__anon2e5ea9f30202

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 391 · function

```
FRigVMTemplateArgumentInfo::__anon2e5ea9f30202(const FName, ERigVMPinDirection, const FRigVMRegistryHandle&)
```

Лямбда AST · строки 391–391

```
391 Захват лямбды — []
391 Возвращает FRigVMTemplateArgument()
```

<a id="sym-731481"></a>

## FRigVMTemplateArgumentInfo::FRigVMTemplateArgumentInfo

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 394 · prototype

```
FRigVMTemplateArgumentInfo::FRigVMTemplateArgumentInfo(const FName InName,ERigVMPinDirection InDirection,TRigVMTypeIndex InTypeIndex)
```

[Разбор связанной реализации](symbols-0729.md#sym-728304)

<a id="sym-731482"></a>

## FRigVMTemplateArgumentInfo::FRigVMTemplateArgumentInfo

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 395 · prototype

```
FRigVMTemplateArgumentInfo::FRigVMTemplateArgumentInfo(const FName InName,ERigVMPinDirection InDirection,const TArray<TRigVMTypeIndex> & InTypeIndices)
```

[Разбор связанной реализации](symbols-0729.md#sym-728302)

<a id="sym-731483"></a>

## FRigVMTemplateArgumentInfo::FRigVMTemplateArgumentInfo

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 396 · prototype

```
FRigVMTemplateArgumentInfo::FRigVMTemplateArgumentInfo(const FName InName,ERigVMPinDirection InDirection,const TArray<FRigVMTemplateArgument::ETypeCategory> & InTypeCategories,TypeFilterCallback InTypeFilter=nullptr)
```

[Разбор связанной реализации](symbols-0729.md#sym-728306)

<a id="sym-731484"></a>

## FRigVMTemplateArgumentInfo::FRigVMTemplateArgumentInfo

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 397 · prototype

```
FRigVMTemplateArgumentInfo::FRigVMTemplateArgumentInfo(const FName InName,ERigVMPinDirection InDirection)
```

[Разбор связанной реализации](symbols-0729.md#sym-728307)

<a id="sym-731485"></a>

## FRigVMTemplateArgumentInfo::FRigVMTemplateArgumentInfo

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 398 · prototype

```
FRigVMTemplateArgumentInfo::FRigVMTemplateArgumentInfo(const FName InName,ERigVMPinDirection InDirection,ArgumentCallback && InCallback)
```

[Разбор связанной реализации](symbols-0729.md#sym-728308)

<a id="sym-731486"></a>

## FRigVMTemplateArgumentInfo::MakeFlattenedFromTypeIndices

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 400 · prototype

```
FRigVMTemplateArgumentInfo FRigVMTemplateArgumentInfo::MakeFlattenedFromTypeIndices(const FName InName,ERigVMPinDirection InDirection,const TArray<TRigVMTypeIndex> & InTypeIndices)
```

[Разбор связанной реализации](symbols-0729.md#sym-728309)

<a id="sym-731487"></a>

## FRigVMTemplateArgumentInfo::GetArgument

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 402 · prototype

```
FRigVMTemplateArgument FRigVMTemplateArgumentInfo::GetArgument() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728310)

<a id="sym-731488"></a>

## FRigVMTemplateArgumentInfo::GetArgument_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 403 · prototype

```
FRigVMTemplateArgument FRigVMTemplateArgumentInfo::GetArgument_NoLock(const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728311)

<a id="sym-731489"></a>

## FRigVMTemplateArgumentInfo::ComputeTemplateNotation

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 405 · prototype

```
FName FRigVMTemplateArgumentInfo::ComputeTemplateNotation(const FName InTemplateName,const TArray<FRigVMTemplateArgumentInfo> & InInfos)
```

[Разбор связанной реализации](symbols-0729.md#sym-728312)

<a id="sym-731490"></a>

## FRigVMTemplateArgumentInfo::GetTypesFromCategories

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 409 · prototype

```
TArray<TRigVMTypeIndex> FRigVMTemplateArgumentInfo::GetTypesFromCategories(const TArray<FRigVMTemplateArgument::ETypeCategory> & InTypeCategories,const FRigVMTemplateArgument::FTypeFilter & InTypeFilter={})
```

[Разбор связанной реализации](symbols-0729.md#sym-728315)

<a id="sym-731491"></a>

## FRigVMTemplateArgumentInfo::GetTypesFromCategories_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 413 · prototype

```
TArray<TRigVMTypeIndex> FRigVMTemplateArgumentInfo::GetTypesFromCategories_NoLock(const TArray<FRigVMTemplateArgument::ETypeCategory> & InTypeCategories,const FRigVMTemplateArgument::FTypeFilter & InTypeFilter,const FRigVMRegistryHandle & InRegistry)
```

[Разбор связанной реализации](symbols-0729.md#sym-728316)

<a id="sym-731492"></a>

## FRigVMTemplate::FRigVMTemplate

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 433 · prototype

```
FRigVMTemplate::FRigVMTemplate()
```

[Разбор связанной реализации](symbols-0729.md#sym-728317)

Комментарий исходника

```
Default constructor
```

<a id="sym-731493"></a>

## FRigVMTemplate::IsValid

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 436 · prototype

```
bool FRigVMTemplate::IsValid() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728329)

Комментарий исходника

```
returns true if this is a valid template
```

<a id="sym-731494"></a>

## FRigVMTemplate::GetNotation

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 439 · prototype

```
const FName & FRigVMTemplate::GetNotation() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728330)

Комментарий исходника

```
Returns the notation of this template
```

<a id="sym-731495"></a>

## FRigVMTemplate::GetName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 442 · prototype

```
FName FRigVMTemplate::GetName() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728331)

Комментарий исходника

```
Returns the name of the template
```

<a id="sym-731496"></a>

## FRigVMTemplate::GetNodeName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 445 · prototype

```
FName FRigVMTemplate::GetNodeName() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728332)

Комментарий исходника

```
Returns the name to use for a node
```

<a id="sym-731497"></a>

## FRigVMTemplate::Merge

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 448 · prototype

```
bool FRigVMTemplate::Merge(const FRigVMTemplate & InOther,const FRigVMRegistryHandle & InRegistry)
```

[Разбор связанной реализации](symbols-0729.md#sym-728341)

Комментарий исходника

```
returns true if this template can merge another one
```

<a id="sym-731498"></a>

## FRigVMTemplate::NumArguments

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 451 · function

```
int32 FRigVMTemplate::NumArguments() const
```

Возвращает результат Arguments.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 451–451

```
451 Возвращает Arguments.Num()
```

<a id="sym-731499"></a>

## FRigVMTemplate::GetArgument

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 454 · function

```
const FRigVMTemplateArgument * FRigVMTemplate::GetArgument(int32 InIndex) const
```

AST · строки 454–454

```
454 Возвращает &Arguments[InIndex]
```

<a id="sym-731500"></a>

## FRigVMTemplate::FindArgument

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 457 · prototype

```
const FRigVMTemplateArgument * FRigVMTemplate::FindArgument(const FName & InArgumentName) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728342)

Комментарий исходника

```
returns an argument given a name (or nullptr)
```

<a id="sym-731501"></a>

## FRigVMTemplate::NumExecuteArguments

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 460 · prototype

```
int32 FRigVMTemplate::NumExecuteArguments(const FRigVMDispatchContext & InContext) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728344)

Комментарий исходника

```
returns the number of args of this template
```

<a id="sym-731502"></a>

## FRigVMTemplate::GetExecuteArgument

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 463 · prototype

```
const FRigVMExecuteArgument * FRigVMTemplate::GetExecuteArgument(int32 InIndex,const FRigVMDispatchContext & InContext) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728345)

Комментарий исходника

```
returns an argument for a given index
```

<a id="sym-731503"></a>

## FRigVMTemplate::FindExecuteArgument

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 466 · prototype

```
const FRigVMExecuteArgument * FRigVMTemplate::FindExecuteArgument(const FName & InArgumentName,const FRigVMDispatchContext & InContext) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728346)

Комментарий исходника

```
returns an argument given a name (or nullptr)
```

<a id="sym-731504"></a>

## FRigVMTemplate::FindExecuteArgument_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 467 · prototype

```
const FRigVMExecuteArgument * FRigVMTemplate::FindExecuteArgument_NoLock(const FName & InArgumentName,const FRigVMDispatchContext & InContext,const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728347)

<a id="sym-731505"></a>

## FRigVMTemplate::GetExecuteContextStruct

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 470 · prototype

```
const UScriptStruct * FRigVMTemplate::GetExecuteContextStruct() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728351)

Комментарий исходника

```
returns the top level execute context struct this template uses
```

<a id="sym-731506"></a>

## FRigVMTemplate::GetExecuteContextStruct_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 471 · prototype

```
const UScriptStruct * FRigVMTemplate::GetExecuteContextStruct_NoLock(const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728352)

<a id="sym-731507"></a>

## FRigVMTemplate::SupportsExecuteContextStruct

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 474 · prototype

```
bool FRigVMTemplate::SupportsExecuteContextStruct(const UScriptStruct * InExecuteContextStruct) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728353)

Комментарий исходника

```
returns true if this template supports a given execute context struct
```

<a id="sym-731508"></a>

## FRigVMTemplate::SupportsExecuteContextStruct_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 475 · prototype

```
bool FRigVMTemplate::SupportsExecuteContextStruct_NoLock(const UScriptStruct * InExecuteContextStruct,const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728354)

<a id="sym-731509"></a>

## FRigVMTemplate::ArgumentSupportsTypeIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 479 · prototype

```
bool FRigVMTemplate::ArgumentSupportsTypeIndex(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,TRigVMTypeIndex * OutTypeIndex=nullptr) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728355)

Комментарий исходника

```
returns true if a given arg supports a type
```

<a id="sym-731510"></a>

## FRigVMTemplate::NumPermutations

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 483 · prototype

```
int32 FRigVMTemplate::NumPermutations() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728356)

Комментарий исходника

```
returns the number of permutations supported by this template
```

<a id="sym-731511"></a>

## FRigVMTemplate::NumPermutations_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 484 · function

```
int32 FRigVMTemplate::NumPermutations_NoLock(const FRigVMRegistryHandle & InRegistry) const
```

Возвращает результат Permutations.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 484–484

```
484 Возвращает Permutations.Num()
```

<a id="sym-731512"></a>

## FRigVMTemplate::GetPrimaryPermutation

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 487 · prototype

```
const FRigVMFunction * FRigVMTemplate::GetPrimaryPermutation() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728357)

Комментарий исходника

```
returns the first / primary permutation of the template
```

<a id="sym-731513"></a>

## FRigVMTemplate::GetPrimaryPermutation_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 488 · prototype

```
const FRigVMFunction * FRigVMTemplate::GetPrimaryPermutation_NoLock(const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728358)

<a id="sym-731514"></a>

## FRigVMTemplate::GetPermutation

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 491 · prototype

```
const FRigVMFunction * FRigVMTemplate::GetPermutation(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728359)

Комментарий исходника

```
returns a permutation given an index
```

<a id="sym-731515"></a>

## FRigVMTemplate::GetPermutation_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 492 · prototype

```
const FRigVMFunction * FRigVMTemplate::GetPermutation_NoLock(int32 InIndex,const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728360)

<a id="sym-731516"></a>

## FRigVMTemplate::GetOrCreatePermutation

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 495 · prototype

```
const FRigVMFunction * FRigVMTemplate::GetOrCreatePermutation(int32 InIndex)
```

[Разбор связанной реализации](symbols-0729.md#sym-728361)

Комментарий исходника

```
returns a permutation given an index and creates it using the backing factory if needed
```

<a id="sym-731517"></a>

## FRigVMTemplate::GetOrCreatePermutation_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 496 · prototype

```
const FRigVMFunction * FRigVMTemplate::GetOrCreatePermutation_NoLock(int32 InIndex,FRigVMRegistryHandle & InRegistry)
```

[Разбор связанной реализации](symbols-0729.md#sym-728362)

<a id="sym-731518"></a>

## FRigVMTemplate::ContainsPermutation

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 499 · prototype

```
bool FRigVMTemplate::ContainsPermutation(const FRigVMFunction * InPermutation) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728363)

Комментарий исходника

```
returns true if a given function is a permutation of this template
```

<a id="sym-731519"></a>

## FRigVMTemplate::ContainsPermutation_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 500 · prototype

```
bool FRigVMTemplate::ContainsPermutation_NoLock(const FRigVMFunction * InPermutation,const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728364)

<a id="sym-731520"></a>

## FRigVMTemplate::FindPermutation

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 503 · prototype

```
int32 FRigVMTemplate::FindPermutation(const FRigVMFunction * InPermutation) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728365)

Комментарий исходника

```
returns the index of the permutation within the template of a given function (or INDEX_NONE)
```

<a id="sym-731521"></a>

## FRigVMTemplate::FindPermutation_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 504 · prototype

```
int32 FRigVMTemplate::FindPermutation_NoLock(const FRigVMFunction * InPermutation,const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728366)

<a id="sym-731522"></a>

## FRigVMTemplate::FindPermutation

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 507 · prototype

```
int32 FRigVMTemplate::FindPermutation(const FTypeMap & InTypes) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728367)

Комментарий исходника

```
returns the index of the permutation within the template of a given set of types
```

<a id="sym-731523"></a>

## FRigVMTemplate::FindPermutation_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 508 · prototype

```
int32 FRigVMTemplate::FindPermutation_NoLock(const FTypeMap & InTypes,const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728368)

<a id="sym-731524"></a>

## FRigVMTemplate::FullyResolve

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 511 · prototype

```
bool FRigVMTemplate::FullyResolve(FTypeMap & InOutTypes,int32 & OutPermutationIndex) const
```

Комментарий исходника

```
returns true if the template was able to resolve to single permutation
```

<a id="sym-731525"></a>

## FRigVMTemplate::FullyResolve_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 512 · prototype

```
bool FRigVMTemplate::FullyResolve_NoLock(FTypeMap & InOutTypes,int32 & OutPermutationIndex,const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728370)

<a id="sym-731526"></a>

## FRigVMTemplate::Resolve

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 515 · prototype

```
bool FRigVMTemplate::Resolve(FTypeMap & InOutTypes,TArray<int32> & OutPermutationIndices,bool bAllowFloatingPointCasts) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728371)

Комментарий исходника

```
returns true if the template was able to resolve to at least one permutation
```

<a id="sym-731527"></a>

## FRigVMTemplate::Resolve_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 516 · prototype

```
bool FRigVMTemplate::Resolve_NoLock(FTypeMap & InOutTypes,TArray<int32> & OutPermutationIndices,bool bAllowFloatingPointCasts,const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728372)

<a id="sym-731528"></a>

## FRigVMTemplate::GetTypesHashFromTypes

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 520 · prototype

```
uint32 FRigVMTemplate::GetTypesHashFromTypes(const FTypeMap & InTypes,const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728374)

Комментарий исходника

```
Will return the hash of the input type map, if it is a valid type map. Otherwise, will return 0.
It is only a valid type map if it includes all arguments, and non of the types is a wildcard.
```

<a id="sym-731529"></a>

## FRigVMTemplate::ContainsPermutation

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 523 · prototype

```
bool FRigVMTemplate::ContainsPermutation(const FTypeMap & InTypes) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728375)

Комментарий исходника

```
returns true if the template was able to resolve to at least one permutation
```

<a id="sym-731530"></a>

## FRigVMTemplate::ContainsPermutation_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 524 · prototype

```
bool FRigVMTemplate::ContainsPermutation_NoLock(const FTypeMap & InTypes,const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728376)

<a id="sym-731531"></a>

## FRigVMTemplate::ResolveArgument

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 527 · prototype

```
bool FRigVMTemplate::ResolveArgument(const FName & InArgumentName,const TRigVMTypeIndex InTypeIndex,FTypeMap & InOutTypes) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728378)

Комментарий исходника

```
returns true if the template can resolve an argument to a new type
```

<a id="sym-731532"></a>

## FRigVMTemplate::ResolveArgument_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 528 · prototype

```
bool FRigVMTemplate::ResolveArgument_NoLock(const FName & InArgumentName,const TRigVMTypeIndex InTypeIndex,FTypeMap & InOutTypes,const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728379)

<a id="sym-731533"></a>

## FRigVMTemplate::GetTypesForPermutation

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 531 · prototype

```
FRigVMTemplateTypeMap FRigVMTemplate::GetTypesForPermutation(const int32 InPermutationIndex) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728382)

Комментарий исходника

```
returns the types for a specific permutation
```

<a id="sym-731534"></a>

## FRigVMTemplate::GetTypesForPermutation_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 532 · prototype

```
FRigVMTemplateTypeMap FRigVMTemplate::GetTypesForPermutation_NoLock(const int32 InPermutationIndex,const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728383)

<a id="sym-731535"></a>

## FRigVMTemplate::IsValidArgumentForTemplate

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 535 · prototype

```
bool FRigVMTemplate::IsValidArgumentForTemplate(const ERigVMPinDirection InDirection)
```

[Разбор связанной реализации](symbols-0729.md#sym-728321)

Комментарий исходника

```
returns true if a given argument is valid for a template
```

<a id="sym-731536"></a>

## FRigVMTemplate::GetDirectionPrefix

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 538 · prototype

```
const FString & FRigVMTemplate::GetDirectionPrefix(const ERigVMPinDirection InDirection)
```

[Разбор связанной реализации](symbols-0729.md#sym-728322)

Комментарий исходника

```
returns the prefix for an argument in the notation
```

<a id="sym-731537"></a>

## FRigVMTemplate::GetArgumentNotation

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 541 · prototype

```
FString FRigVMTemplate::GetArgumentNotation(const FName InName,const ERigVMPinDirection InDirection)
```

[Разбор связанной реализации](symbols-0729.md#sym-728323)

Комментарий исходника

```
returns the notation of an argument
```

<a id="sym-731538"></a>

## FRigVMTemplate::ComputeNotationFromArguments

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 544 · prototype

```
void FRigVMTemplate::ComputeNotationFromArguments(const FString & InTemplateName)
```

[Разбор связанной реализации](symbols-0729.md#sym-728324)

Комментарий исходника

```
recomputes the notation from its arguments
```

<a id="sym-731539"></a>

## FRigVMTemplate::GetSuperStructs

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 547 · prototype

```
TArray<UStruct * > FRigVMTemplate::GetSuperStructs(UStruct * InStruct,bool bIncludeLeaf=true)
```

[Разбор связанной реализации](symbols-0729.md#sym-728325)

Комментарий исходника

```
returns an array of structs in the inheritance order of a given struct
```

<a id="sym-731540"></a>

## FRigVMTemplate::GetArgumentTypesFromString

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 550 · prototype

```
FTypeMap FRigVMTemplate::GetArgumentTypesFromString(const FString & InTypeString,const FRigVMUserDefinedTypeResolver * InTypeResolver=nullptr) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728326)

Комментарий исходника

```
converts the types provided by a string (like "A:float,B:int32") into a type map
```

<a id="sym-731541"></a>

## FRigVMTemplate::GetStringFromArgumentTypes

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 553 · prototype

```
FString FRigVMTemplate::GetStringFromArgumentTypes(const FTypeMap & InTypes,const FRigVMRegistryHandle & InRegistry)
```

[Разбор связанной реализации](symbols-0729.md#sym-728328)

Комментарий исходника

```
converts the types provided to a string (like "A:float,B:int32")
```

<a id="sym-731542"></a>

## FRigVMTemplate::GetColor

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 558 · prototype

```
FLinearColor FRigVMTemplate::GetColor(const TArray<int32> & InPermutationIndices=TArray<int32> ()) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728333)

Комментарий исходника

```
Returns the color based on the permutation's metadata
```

<a id="sym-731543"></a>

## FRigVMTemplate::GetTooltipText

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 561 · prototype

```
FText FRigVMTemplate::GetTooltipText(const TArray<int32> & InPermutationIndices=TArray<int32> ()) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728335)

Комментарий исходника

```
Returns the tooltip based on the permutation's metadata
```

<a id="sym-731544"></a>

## FRigVMTemplate::GetDisplayNameForArgument

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 564 · prototype

```
FText FRigVMTemplate::GetDisplayNameForArgument(const FName & InArgumentName,const TArray<int32> & InPermutationIndices=TArray<int32> ()) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728337)

Комментарий исходника

```
Returns the display name text for an argument
```

<a id="sym-731545"></a>

## FRigVMTemplate::GetArgumentMetaData

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 567 · prototype

```
FString FRigVMTemplate::GetArgumentMetaData(const FName & InArgumentName,const FName & InMetaDataKey,const TArray<int32> & InPermutationIndices=TArray<int32> ()) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728339)

Комментарий исходника

```
Returns meta data on the property of the permutations
```

<a id="sym-731546"></a>

## FRigVMTemplate::GetCategory

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 569 · prototype

```
FString FRigVMTemplate::GetCategory() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728384)

<a id="sym-731547"></a>

## FRigVMTemplate::GetKeywords

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 570 · prototype

```
FString FRigVMTemplate::GetKeywords() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728385)

<a id="sym-731548"></a>

## FRigVMTemplate::UpdateAllArgumentTypesSlow

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 576 · prototype

```
bool FRigVMTemplate::UpdateAllArgumentTypesSlow(FRigVMRegistryHandle & InRegistry)
```

[Разбор связанной реализации](symbols-0729.md#sym-728386)

Комментарий исходника

```
Updates the template's argument types. This only affects templates which have category based
arguments and will resolve the other arguments to the expected types.
```

<a id="sym-731549"></a>

## FRigVMTemplate::HandlePropagatedArgumentType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 579 · prototype

```
bool FRigVMTemplate::HandlePropagatedArgumentType(const TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry)
```

[Разбор связанной реализации](symbols-0729.md#sym-728392)

Комментарий исходника

```
Updates the template's argument types by adding a single new type
```

<a id="sym-731550"></a>

## FRigVMTemplate::HandleTypeRemoval

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 582 · prototype

```
void FRigVMTemplate::HandleTypeRemoval(TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry)
```

[Разбор связанной реализации](symbols-0729.md#sym-728395)

Комментарий исходника

```
Invalidates template permutations whenever a type such as a user defined struct is removed
```

<a id="sym-731551"></a>

## FRigVMTemplate::OnNewArgumentType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 586 · function

```
FRigVMTemplate_NewArgumentTypeDelegate & FRigVMTemplate::OnNewArgumentType()
```

Границы Ctags · строки 586–586

```
586 Возвращает Delegates.NewArgumentTypeDelegate
```

<a id="sym-731552"></a>

## FRigVMTemplate::GetDispatchFactory

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 589 · prototype

```
const FRigVMDispatchFactory * FRigVMTemplate::GetDispatchFactory() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728396)

Комментарий исходника

```
Returns the factory this template was created by
```

<a id="sym-731553"></a>

## FRigVMTemplate::GetDispatchFactory_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 592 · prototype

```
const FRigVMDispatchFactory * FRigVMTemplate::GetDispatchFactory_NoLock(const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728397)

Комментарий исходника

```
Returns the factory this template was created by
```

<a id="sym-731554"></a>

## FRigVMTemplate::UsesDispatch

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 595 · function

```
bool FRigVMTemplate::UsesDispatch() const
```

Возвращает результат Delegates.GetDispatchFactoryDelegate.IsBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 595–598

```
597 Возвращает Delegates.GetDispatchFactoryDelegate.IsBound()
```

<a id="sym-731555"></a>

## FRigVMTemplate::RecomputeTypesHashToPermutations

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 600 · prototype

```
void FRigVMTemplate::RecomputeTypesHashToPermutations(const FRigVMRegistryHandle & InRegistry)
```

[Разбор связанной реализации](symbols-0729.md#sym-728398)

<a id="sym-731556"></a>

## FRigVMTemplate::RecomputeTypesHashToPermutations

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 601 · prototype

```
void FRigVMTemplate::RecomputeTypesHashToPermutations(const TArray<FRigVMTypeCacheScope_NoLock> & InTypeCaches,const FRigVMRegistryHandle & InRegistry)
```

[Разбор связанной реализации](symbols-0729.md#sym-728399)

<a id="sym-731557"></a>

## FRigVMTemplate::UpdateTypesHashToPermutation

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 603 · prototype

```
void FRigVMTemplate::UpdateTypesHashToPermutation(const int32 InPermutation,const FRigVMRegistryHandle & InRegistry)
```

[Разбор связанной реализации](symbols-0729.md#sym-728400)

<a id="sym-731558"></a>

## FRigVMTemplate::GetFlattenedArgumentInfos_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 608 · prototype

```
TArray<FRigVMTemplateArgumentInfo> FRigVMTemplate::GetFlattenedArgumentInfos_NoLock(FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728401)

<a id="sym-731559"></a>

## FRigVMTemplate::GetFlattenedArgumentInfosForFunctions_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 609 · prototype

```
TArray<FRigVMTemplateArgumentInfo> FRigVMTemplate::GetFlattenedArgumentInfosForFunctions_NoLock(const TArray<const FRigVMFunction * > & InFunctions,FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728402)

<a id="sym-731560"></a>

## FRigVMTemplate::FRigVMTemplate

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 612 · prototype

```
FRigVMTemplate::FRigVMTemplate(UScriptStruct * InStruct,const FString & InTemplateName,int32 InFunctionIndex,FRigVMRegistryHandle & InRegistry)
```

[Разбор связанной реализации](symbols-0729.md#sym-728318)

Комментарий исходника

```
Constructor from a struct, a template name and a function index
```

<a id="sym-731561"></a>

## FRigVMTemplate::FRigVMTemplate

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 615 · prototype

```
FRigVMTemplate::FRigVMTemplate(const FName & InTemplateName,const TArray<FRigVMTemplateArgumentInfo> & InInfos,const FRigVMRegistryHandle & InRegistry)
```

[Разбор связанной реализации](symbols-0729.md#sym-728319)

Комментарий исходника

```
Constructor from a template name and argument infos
```

<a id="sym-731562"></a>

## FRigVMTemplate::GetColorFromMetadata

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 619 · prototype

```
FLinearColor FRigVMTemplate::GetColorFromMetadata(FString InMetadata)
```

[Разбор связанной реализации](symbols-0729.md#sym-728320)

<a id="sym-731563"></a>

## FRigVMTemplate::UpdateTypesIndicesToPermutationIndices

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 621 · prototype

```
void FRigVMTemplate::UpdateTypesIndicesToPermutationIndices(int32 InPermutationIndex,const FRigVMRegistryHandle & InRegistry)
```

[Разбор связанной реализации](symbols-0729.md#sym-728394)

<a id="sym-731564"></a>

## FRigVMTemplate::InvalidateHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 622 · function

```
void FRigVMTemplate::InvalidateHash()
```

Выполняет присваивание Hash из UINT32_MAX. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 622–622

```
622 Записывает в Hash значение UINT32_MAX
```

<a id="sym-731565"></a>

## FRigVMTemplate::GetExecuteArguments

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 623 · prototype

```
const TArray<FRigVMExecuteArgument> & FRigVMTemplate::GetExecuteArguments(const FRigVMDispatchContext & InContext) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728349)

<a id="sym-731566"></a>

## FRigVMTemplate::GetExecuteArguments_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 624 · prototype

```
const TArray<FRigVMExecuteArgument> & FRigVMTemplate::GetExecuteArguments_NoLock(const FRigVMDispatchContext & InContext,const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728350)

<a id="sym-731567"></a>

## FRigVMTemplate::GetArgumentTypesFromString_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 626 · prototype

```
FTypeMap FRigVMTemplate::GetArgumentTypesFromString_NoLock(const FString & InTypeString,const FRigVMUserDefinedTypeResolver * InTypeResolver,FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728327)

<a id="sym-731568"></a>

## FRigVMTemplate::ComputeTypeHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 628 · prototype

```
uint32 FRigVMTemplate::ComputeTypeHash(const FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728407)

<a id="sym-731569"></a>

## FRigVMTemplate::UpdateArgumentTypes_Impl

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 630 · prototype

```
bool FRigVMTemplate::UpdateArgumentTypes_Impl(const FRigVMTemplateArgument & InPrimaryArgument,const TRigVMTypeIndex InPrimaryTypeIndex,FRigVMRegistryHandle & InRegistry,const FRigVMDispatchFactory * InFactory,TArray<FRigVMTemplateTypeMap,TInlineAllocator<1>> & InOutTypesArray)
```

[Разбор связанной реализации](symbols-0729.md#sym-728389)

<a id="sym-731570"></a>

## FRigVMTemplate::IsIgnoredType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 639 · prototype

```
bool FRigVMTemplate::IsIgnoredType(const TRigVMTypeIndex & InTypeIndex) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728390)

Комментарий исходника

```
returns true if this is a type which should be ignored by this template
since it got removed by unloading a plugin
```

<a id="sym-731571"></a>

## FRigVMTemplate::IsIgnoredType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 640 · prototype

```
bool FRigVMTemplate::IsIgnoredType(const FName & InTypeName) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728391)

<a id="sym-731572"></a>

## FRigVMTypeCacheScope_NoLock::FRigVMTypeCacheScope_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 667 · prototype

```
FRigVMTypeCacheScope_NoLock::FRigVMTypeCacheScope_NoLock()
```

[Разбор связанной реализации](symbols-0729.md#sym-728408)

<a id="sym-731573"></a>

## FRigVMTypeCacheScope_NoLock::FRigVMTypeCacheScope_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 668 · prototype

```
FRigVMTypeCacheScope_NoLock::FRigVMTypeCacheScope_NoLock(const FRigVMRegistryHandle & InRegistry,const FRigVMTemplateArgument & InArgument)
```

[Разбор связанной реализации](symbols-0729.md#sym-728409)

<a id="sym-731574"></a>

## FRigVMTypeCacheScope_NoLock::~FRigVMTypeCacheScope_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 669 · prototype

```
FRigVMTypeCacheScope_NoLock::~FRigVMTypeCacheScope_NoLock()
```

[Разбор связанной реализации](symbols-0729.md#sym-728410)

<a id="sym-731575"></a>

## FRigVMTypeCacheScope_NoLock::IsValid

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 671 · function

```
bool FRigVMTypeCacheScope_NoLock::IsValid() const
```

Результат определяет оператор != для левого операнда Argument и правого операнда nullptr.

AST · строки 671–671

```
671 Возвращает Argument != nullptr
```

<a id="sym-731576"></a>

## FRigVMTypeCacheScope_NoLock::UpdateIfRequired

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 672 · prototype

```
const FRigVMTypeCacheScope_NoLock & FRigVMTypeCacheScope_NoLock::UpdateIfRequired(const FRigVMRegistryHandle & InRegistry,const FRigVMTemplateArgument & InArgument)
```

[Разбор связанной реализации](symbols-0729.md#sym-728411)

<a id="sym-731577"></a>

## FRigVMTypeCacheScope_NoLock::GetNumTypes_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 673 · prototype

```
int32 FRigVMTypeCacheScope_NoLock::GetNumTypes_NoLock() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728412)

<a id="sym-731578"></a>

## FRigVMTypeCacheScope_NoLock::GetTypeIndex_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 674 · prototype

```
TRigVMTypeIndex FRigVMTypeCacheScope_NoLock::GetTypeIndex_NoLock(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728413)

<a id="sym-731579"></a>

## FRigVMTypeCacheScope_NoLock::UpdateTypesIfRequired

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTemplate.h, строка 678 · prototype

```
void FRigVMTypeCacheScope_NoLock::UpdateTypesIfRequired() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728414)

<a id="sym-731580"></a>

## FRigVMTrait::FRigVMTrait

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTrait.h, строка 27 · function

```
FRigVMTrait::FRigVMTrait()
```

AST · строки 27–28

```
28 Пустое тело функции.
```

<a id="sym-731581"></a>

## FRigVMTrait::~FRigVMTrait

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTrait.h, строка 30 · prototype

```
FRigVMTrait::~FRigVMTrait()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-731582"></a>

## FRigVMTrait::GetName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTrait.h, строка 33 · function

```
FString FRigVMTrait::GetName() const
```

AST · строки 33–33

```
33 Возвращает Name
```

<a id="sym-731583"></a>

## FRigVMTrait::GetDisplayName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTrait.h, строка 36 · function

```
FString FRigVMTrait::GetDisplayName() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает FString()
```

<a id="sym-731584"></a>

## FRigVMTrait::CanBeAddedToNode

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTrait.h, строка 44 · function

```
bool FRigVMTrait::CanBeAddedToNode(URigVMNode * InNode,FString * OutFailureReason) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 44–44

```
44 Возвращает true
```

<a id="sym-731585"></a>

## FRigVMTrait::OnTraitAdded

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTrait.h, строка 47 · function

```
void FRigVMTrait::OnTraitAdded(URigVMController * InController,URigVMNode * InNode)
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-731586"></a>

## FRigVMTrait::GetProgrammaticPins

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTrait.h, строка 50 · function

```
void FRigVMTrait::GetProgrammaticPins(URigVMController * InController,int32 InParentPinIndex,const URigVMPin * InTraitPin,const FString & InDefaultValue,struct FRigVMPinInfoArray & OutPinArray) const
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-731587"></a>

## FRigVMTrait::GetTraitSharedDataStruct

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTrait.h, строка 52 · function

```
UScriptStruct * FRigVMTrait::GetTraitSharedDataStruct() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 52–52

```
52 Возвращает nullptr
```

<a id="sym-731588"></a>

## FRigVMTrait::ShouldCreatePinForProperty

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTrait.h, строка 54 · function

```
bool FRigVMTrait::ShouldCreatePinForProperty(const FProperty * InProperty) const
```

AST · строки 54–61

```
56 Если (!Super::ShouldCreatePinForProperty(InProperty))
58   Возвращает false
60 Возвращает InProperty->GetFName() != GET_MEMBER_NAME_CHECKED(FRigVMTrait, Name)
```

<a id="sym-731589"></a>

## FRigVMTrait::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTrait.h, строка 63 · function

```
FRigVMStructUpgradeInfo FRigVMTrait::GetUpgradeInfo() const
```

Возвращает результат FRigVMStructUpgradeInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает FRigVMStructUpgradeInfo()
```

<a id="sym-731590"></a>

## FRigVMTraitScope::FRigVMTraitScope

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTraitScope.h, строка 15 · function

```
FRigVMTraitScope::FRigVMTraitScope()
```

AST · строки 15–19

```
16 Инициализирует — : Trait(nullptr) , ScriptStruct(nullptr)
18 Пустое тело функции.
```

<a id="sym-731591"></a>

## FRigVMTraitScope::FRigVMTraitScope

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTraitScope.h, строка 21 · function

```
FRigVMTraitScope::FRigVMTraitScope(FRigVMTrait * InTrait,const UScriptStruct * InScriptStruct)
```

AST · строки 21–25

```
22 Инициализирует — : Trait(InTrait) , ScriptStruct(InScriptStruct)
24 Пустое тело функции.
```

<a id="sym-731592"></a>

## FRigVMTraitScope::FRigVMTraitScope

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTraitScope.h, строка 27 · function

```
FRigVMTraitScope::FRigVMTraitScope(FRigVMTrait * InTrait,const UScriptStruct * InScriptStruct,TConstArrayView<FRigVMMemoryHandle> InAdditionalMemoryHandles)
```

AST · строки 27–32

```
28 Инициализирует — : Trait(InTrait) , ScriptStruct(InScriptStruct) , AdditionalMemoryHandles(InAdditionalMemoryHandles)
31 Пустое тело функции.
```

<a id="sym-731593"></a>

## FRigVMTraitScope::IsValid

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTraitScope.h, строка 34 · function

```
bool FRigVMTraitScope::IsValid() const
```

AST · строки 34–37

```
36 Возвращает (Trait != nullptr) && (ScriptStruct != nullptr)
```

<a id="sym-731594"></a>

## FRigVMTraitScope::IsA

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTraitScope.h, строка 40 · function

```
bool FRigVMTraitScope::IsA() const
```

AST · строки 40–43

```
42 Возвращает ScriptStruct->IsChildOf(T::StaticStruct())
```

<a id="sym-731595"></a>

## FRigVMTraitScope::GetTrait

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTraitScope.h, строка 46 · function

```
const T * FRigVMTraitScope::GetTrait() const
```

AST · строки 46–53

```
48 Если (IsA<T>())
50   Возвращает static_cast<T*>(Trait)
52 Возвращает nullptr
```

<a id="sym-731596"></a>

## FRigVMTraitScope::GetTraitChecked

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTraitScope.h, строка 56 · function

```
const T * FRigVMTraitScope::GetTraitChecked() const
```

AST · строки 56–60

```
58 Вызывает check(IsA<T>())
59 Возвращает static_cast<T*>(Trait)
```

<a id="sym-731597"></a>

## FRigVMTraitScope::GetTrait

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTraitScope.h, строка 63 · function

```
T * FRigVMTraitScope::GetTrait()
```

AST · строки 63–70

```
65 Если (IsA<T>())
67   Возвращает static_cast<T*>(Trait)
69 Возвращает nullptr
```

<a id="sym-731598"></a>

## FRigVMTraitScope::GetTraitChecked

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTraitScope.h, строка 73 · function

```
T * FRigVMTraitScope::GetTraitChecked()
```

AST · строки 73–77

```
75 Вызывает check(IsA<T>())
76 Возвращает static_cast<T*>(Trait)
```

<a id="sym-731599"></a>

## FRigVMTraitScope::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTraitScope.h, строка 79 · function

```
const UScriptStruct * FRigVMTraitScope::GetScriptStruct() const
```

AST · строки 79–82

```
81 Возвращает ScriptStruct
```

<a id="sym-731600"></a>

## FRigVMTraitScope::GetAdditionalMemoryHandles

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTraitScope.h, строка 84 · function

```
TConstArrayView<FRigVMMemoryHandle> FRigVMTraitScope::GetAdditionalMemoryHandles() const
```

AST · строки 84–87

```
86 Возвращает AdditionalMemoryHandles
```

<a id="sym-731601"></a>

## CRigVMUStruct::Requires

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTraits.h, строка 13 · prototype

```
decltype(Val=T::StaticStruct ()) CRigVMUStruct::Requires(UScriptStruct * & Val)
```

Реализация для этой записи пока не установлена.

<a id="sym-731602"></a>

## CRigVMUClass::Requires

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTraits.h, строка 21 · prototype

```
decltype(Val=T::StaticClass ()) CRigVMUClass::Requires(UClass * & Val)
```

Реализация для этой записи пока не установлена.

<a id="sym-731603"></a>

## RigVMInitialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTraits.h, строка 130 · function

```
void RigVMInitialize(void * InPtr,int32 InCount=1)
```

AST · строки 130–134

```
132 Вызывает ensure(InCount >= 0)
133 Вызывает FMemory::Memzero(InPtr, InCount * sizeof(T))
```

<a id="sym-731604"></a>

## RigVMDestroy

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTraits.h, строка 140 · function

```
void RigVMDestroy(void * InPtr,int32 InCount=1)
```

AST · строки 140–143

```
141 Пустое тело функции.
```

<a id="sym-731605"></a>

## RigVMCopy

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTraits.h, строка 149 · function

```
void RigVMCopy(void * InTargetPtr,const void * InSourcePtr,int32 InCount=1)
```

AST · строки 149–153

```
151 Вызывает ensure(InCount >= 0)
152 Вызывает FMemory::Memcpy(InTargetPtr, InSourcePtr, InCount * sizeof(T))
```

<a id="sym-731606"></a>

## RigVMInitialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTraits.h, строка 159 · function

```
void RigVMInitialize(void * InPtr,int32 InCount)
```

AST · строки 159–169

```
161 Вызывает ensure(InCount >= 0)
162 Вызывает FMemory::Memzero(InPtr, InCount * sizeof(FString))
164 Объявляет — FString* Values = (FString*)InPtr;
165 Цикл — for(int32 Index=0;Index<InCount;Index++)
167   Записывает в Values[Index] значение FString()
```

<a id="sym-731607"></a>

## RigVMDestroy

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTraits.h, строка 175 · function

```
void RigVMDestroy(void * InPtr,int32 InCount)
```

AST · строки 175–183

```
177 Вызывает ensure(InCount >= 0)
178 Объявляет — FString* Values = (FString*)InPtr;
179 Цикл — for(int32 Index=0;Index<InCount;Index++)
181   Записывает в Values[Index] значение FString()
```

<a id="sym-731608"></a>

## RigVMCopy

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTraits.h, строка 189 · function

```
void RigVMCopy(void * InTargetPtr,const void * InSourcePtr,int32 InCount=1)
```

AST · строки 189–199

```
191 Вызывает ensure(InCount >= 0)
193 Объявляет — FString* Target = (FString*)InTargetPtr;
194 Объявляет — const FString* Source = (const FString*)InSourcePtr;
195 Цикл — for(int32 Index=0;Index<InCount;Index++)
197   Записывает в Target[Index] значение Source[Index]
```

<a id="sym-731609"></a>

## RigVMInitialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTraits.h, строка 205 · function

```
void RigVMInitialize(void * InPtr,int32 InCount)
```

AST · строки 205–209

```
207 Вызывает ensure(InCount >= 0)
208 Вызывает FMemory::Memzero(InPtr, InCount * sizeof(FName))
```

<a id="sym-731610"></a>

## RigVMDestroy

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTraits.h, строка 215 · function

```
void RigVMDestroy(void * InPtr,int32 InCount)
```

AST · строки 215–219

```
217 Вызывает ensure(InCount >= 0)
218 Вызывает FMemory::Memzero(InPtr, InCount * sizeof(FName))
```

<a id="sym-731611"></a>

## RigVMCopy

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTraits.h, строка 225 · function

```
void RigVMCopy(void * InTargetPtr,const void * InSourcePtr,int32 InCount=1)
```

AST · строки 225–229

```
227 Вызывает ensure(InCount >= 0)
228 Вызывает FMemory::Memcpy(InTargetPtr, InSourcePtr, InCount * sizeof(FName))
```

<a id="sym-731612"></a>

## RigVMInitialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTraits.h, строка 235 · function

```
void RigVMInitialize(void * InPtr,int32 InCount)
```

AST · строки 235–239

```
237 Вызывает ensure(InCount >= 0)
238 Вызывает T::StaticStruct()->InitializeStruct(InPtr, InCount)
```

<a id="sym-731613"></a>

## RigVMDestroy

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTraits.h, строка 245 · function

```
void RigVMDestroy(void * InPtr,int32 InCount)
```

AST · строки 245–249

```
247 Вызывает ensure(InCount >= 0)
248 Вызывает T::StaticStruct()->DestroyStruct(InPtr, InCount)
```

<a id="sym-731614"></a>

## RigVMCopy

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTraits.h, строка 255 · function

```
void RigVMCopy(void * InTargetPtr,const void * InSourcePtr,int32 InCount=1)
```

AST · строки 255–259

```
257 Вызывает ensure(InCount >= 0)
258 Вызывает T::StaticStruct()->CopyScriptStruct(InTargetPtr, InSourcePtr, InCount)
```

<a id="sym-731615"></a>

## RigVMInitialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTraits.h, строка 265 · function

```
void RigVMInitialize(void * InPtr,int32 InCount)
```

AST · строки 265–268

```
267 Вызывает FMemory::Memzero(InPtr, InCount * sizeof(T))
```

<a id="sym-731616"></a>

## RigVMDestroy

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTraits.h, строка 274 · function

```
void RigVMDestroy(void * InPtr,int32 InCount)
```

AST · строки 274–277

```
275 Пустое тело функции.
```

<a id="sym-731617"></a>

## RigVMCopy

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTraits.h, строка 283 · function

```
void RigVMCopy(void * InTargetPtr,const void * InSourcePtr,int32 InCount=1)
```

AST · строки 283–286

```
285 Вызывает FMemory::Memcpy(InTargetPtr, InSourcePtr, InCount * sizeof(T))
```

<a id="sym-731618"></a>

## RigVMInitialize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTraits.h, строка 291 · function

```
void RigVMInitialize(void * InPtr,int32 InCount)
```

AST · строки 291–295

```
293 Вызывает ensure(InCount >= 0)
294 Вызывает TBaseStructure<T>::Get()->InitializeStruct(InPtr, InCount)
```

<a id="sym-731619"></a>

## RigVMDestroy

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTraits.h, строка 301 · function

```
void RigVMDestroy(void * InPtr,int32 InCount)
```

AST · строки 301–304

```
302 Пустое тело функции.
```

<a id="sym-731620"></a>

## RigVMCopy

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTraits.h, строка 310 · function

```
void RigVMCopy(void * InTargetPtr,const void * InSourcePtr,int32 InCount=1)
```

AST · строки 310–314

```
312 Вызывает ensure(InCount >= 0)
313 Вызывает FMemory::Memcpy(InTargetPtr, InSourcePtr, InCount * sizeof(T))
```

<a id="sym-731621"></a>

## TRigVMTypeIndex::TRigVMTypeIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTypeIndex.h, строка 17 · function

```
TRigVMTypeIndex::TRigVMTypeIndex()
```

AST · строки 17–20

```
18 Инициализирует — : Name(NAME_None) , Index(0)
20 Пустое тело функции.
```

<a id="sym-731622"></a>

## TRigVMTypeIndex::TRigVMTypeIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTypeIndex.h, строка 22 · function

```
TRigVMTypeIndex::TRigVMTypeIndex(int32 InIndex)
```

AST · строки 22–25

```
23 Инициализирует — : Name(NAME_None) , Index(InIndex)
25 Пустое тело функции.
```

<a id="sym-731623"></a>

## TRigVMTypeIndex::GetIndex

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTypeIndex.h, строка 27 · function

```
int32 TRigVMTypeIndex::GetIndex() const
```

AST · строки 27–27

```
27 Возвращает Index
```

<a id="sym-731624"></a>

## TRigVMTypeIndex::GetName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTypeIndex.h, строка 28 · function

```
const FName & TRigVMTypeIndex::GetName() const
```

Границы Ctags · строки 28–28

```
28 Возвращает Name
```

<a id="sym-731625"></a>

## TRigVMTypeIndex::operator int

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTypeIndex.h, строка 30 · function

```
TRigVMTypeIndex::operator int() const
```

Границы Ctags · строки 30–33

```
32 Возвращает Index
```

<a id="sym-731626"></a>

## TRigVMTypeIndex::operator ==

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTypeIndex.h, строка 35 · function

```
bool TRigVMTypeIndex::operator ==(const TRigVMTypeIndex & Other) const
```

Результат определяет оператор == для левого операнда Index и правого операнда Other.Index.

AST · строки 35–38

```
37 Возвращает Index == Other.Index
```

<a id="sym-731627"></a>

## TRigVMTypeIndex::operator ==

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTypeIndex.h, строка 40 · function

```
bool TRigVMTypeIndex::operator ==(const int32 & Other) const
```

Результат определяет оператор == для левого операнда Index и правого операнда Other.

AST · строки 40–43

```
42 Возвращает Index == Other
```

<a id="sym-731628"></a>

## TRigVMTypeIndex::operator !=

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTypeIndex.h, строка 45 · function

```
bool TRigVMTypeIndex::operator !=(const TRigVMTypeIndex & Other) const
```

Результат определяет оператор != для левого операнда Index и правого операнда Other.Index.

AST · строки 45–48

```
47 Возвращает Index != Other.Index
```

<a id="sym-731629"></a>

## TRigVMTypeIndex::operator !=

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTypeIndex.h, строка 50 · function

```
bool TRigVMTypeIndex::operator !=(const int32 & Other) const
```

Результат определяет оператор != для левого операнда Index и правого операнда Other.

AST · строки 50–53

```
52 Возвращает Index != Other
```

<a id="sym-731630"></a>

## TRigVMTypeIndex::operator >

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTypeIndex.h, строка 55 · function

```
bool TRigVMTypeIndex::operator >(const TRigVMTypeIndex & Other) const
```

Результат определяет оператор > для левого операнда Index и правого операнда Other.Index.

AST · строки 55–58

```
57 Возвращает Index > Other.Index
```

<a id="sym-731631"></a>

## TRigVMTypeIndex::operator >

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTypeIndex.h, строка 60 · function

```
bool TRigVMTypeIndex::operator >(const int32 & Other) const
```

Результат определяет оператор > для левого операнда Index и правого операнда Other.

AST · строки 60–63

```
62 Возвращает Index > Other
```

<a id="sym-731632"></a>

## TRigVMTypeIndex::operator <

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTypeIndex.h, строка 65 · function

```
bool TRigVMTypeIndex::operator <(const TRigVMTypeIndex & Other) const
```

Результат определяет оператор < для левого операнда Index и правого операнда Other.Index.

AST · строки 65–68

```
67 Возвращает Index < Other.Index
```

<a id="sym-731633"></a>

## TRigVMTypeIndex::operator <

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTypeIndex.h, строка 70 · function

```
bool TRigVMTypeIndex::operator <(const int32 & Other) const
```

Результат определяет оператор < для левого операнда Index и правого операнда Other.

AST · строки 70–73

```
72 Возвращает Index < Other
```

<a id="sym-731634"></a>

## GetTypeHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMTypeIndex.h, строка 75 · function

```
uint32 GetTypeHash(const TRigVMTypeIndex & InIndex)
```

Возвращает результат GetTypeHash с аргументами InIndex.Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает GetTypeHash(InIndex.Index)
```

<a id="sym-731635"></a>

## FRigVMUnknownType::FRigVMUnknownType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMUnknownType.h, строка 20 · function

```
FRigVMUnknownType::FRigVMUnknownType()
```

AST · строки 20–22

```
21 Инициализирует — : Hash(0)
22 Пустое тело функции.
```

<a id="sym-731636"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMUserWorkflow.h, строка 29 · prototype

```
DECLARE_DELEGATE_ThreeParams(FRigVMReportDelegate,EMessageSeverity::Type,UObject *,const FString &)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (FRigVMReportDelegate,EMessageSeverity::Type,UObject *,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-731637"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMUserWorkflow.h, строка 30 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FRigVMPerformUserWorkflowDelegate,const URigVMUserWorkflowOptions *,UObject *)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FRigVMPerformUserWorkflowDelegate,const URigVMUserWorkflowOptions *,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-731638"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal_TwoParams

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMUserWorkflow.h, строка 31 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal_TwoParams(bool,FRigVMPeformUserWorkflowDynamicDelegate,const URigVMUserWorkflowOptions *,InOptions,UObject *,InController)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FRigVMPeformUserWorkflowDynamicDelegate,const URigVMUserWorkflowOptions *,InOptions,UObject *,InController). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:64  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-731639"></a>

## FRigVMUserWorkflow::FRigVMUserWorkflow

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMUserWorkflow.h, строка 52 · function

```
FRigVMUserWorkflow::FRigVMUserWorkflow()
```

AST · строки 52–55

```
53 Инициализирует — : Type(ERigVMUserWorkflowType::Invalid) , OptionsClass(nullptr)
55 Пустое тело функции.
```

<a id="sym-731640"></a>

## FRigVMUserWorkflow::FRigVMUserWorkflow

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMUserWorkflow.h, строка 57 · function

```
FRigVMUserWorkflow::FRigVMUserWorkflow(const FString & InTitle,const FString & InTooltip,ERigVMUserWorkflowType InType,FRigVMPerformUserWorkflowDelegate InGetActionsDelegate,UClass * InOptionsClass)
```

AST · строки 57–68

```
63 Инициализирует — : Title(InTitle) , Tooltip(InTooltip) , Type(InType) , PerformDelegate(InGetActionsDelegate) , OptionsClass(InOptionsClass)
68 Пустое тело функции.
```

<a id="sym-731641"></a>

## FRigVMUserWorkflow::~FRigVMUserWorkflow

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMUserWorkflow.h, строка 70 · prototype

```
FRigVMUserWorkflow::~FRigVMUserWorkflow()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-731642"></a>

## FRigVMUserWorkflow::IsValid

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMUserWorkflow.h, строка 72 · function

```
bool FRigVMUserWorkflow::IsValid() const
```

AST · строки 72–77

```
74 Возвращает Type != ERigVMUserWorkflowType::Invalid && GetOptionsClass() != nullptr && (PerformDelegate.IsBound() || PerformDynamicDelegate.IsBound())
```

<a id="sym-731643"></a>

## FRigVMUserWorkflow::GetTitle

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMUserWorkflow.h, строка 79 · function

```
const FString & FRigVMUserWorkflow::GetTitle() const
```

Границы Ctags · строки 79–79

```
79 Возвращает Title
```

<a id="sym-731644"></a>

## FRigVMUserWorkflow::GetTooltip

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMUserWorkflow.h, строка 80 · function

```
const FString & FRigVMUserWorkflow::GetTooltip() const
```

Границы Ctags · строки 80–80

```
80 Возвращает Tooltip
```

<a id="sym-731645"></a>

## FRigVMUserWorkflow::GetType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMUserWorkflow.h, строка 81 · function

```
ERigVMUserWorkflowType FRigVMUserWorkflow::GetType() const
```

AST · строки 81–81

```
81 Возвращает Type
```

<a id="sym-731646"></a>

## FRigVMUserWorkflow::GetOptionsClass

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMUserWorkflow.h, строка 82 · function

```
UClass * FRigVMUserWorkflow::GetOptionsClass() const
```

AST · строки 82–82

```
82 Возвращает OptionsClass
```

<a id="sym-731647"></a>

## FRigVMUserWorkflow::Perform

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMUserWorkflow.h, строка 84 · prototype

```
UE_API bool FRigVMUserWorkflow::Perform(const URigVMUserWorkflowOptions * InOptions,UObject * InController) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728419)

<a id="sym-731648"></a>

## FRigVMUserWorkflow::ValidateOptions

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMUserWorkflow.h, строка 88 · prototype

```
UE_API bool FRigVMUserWorkflow::ValidateOptions(const URigVMUserWorkflowOptions * InOptions) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728420)

<a id="sym-731649"></a>

## URigVMUserWorkflowOptions::IsValid

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMUserWorkflow.h, строка 116 · function

```
bool URigVMUserWorkflowOptions::IsValid() const
```

Результат определяет оператор != для левого операнда Subject и правого операнда nullptr.

AST · строки 116–116

```
116 Возвращает Subject != nullptr
```

<a id="sym-731650"></a>

## URigVMUserWorkflowOptions::RequiresDialog

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMUserWorkflow.h, строка 119 · prototype

```
UE_API bool URigVMUserWorkflowOptions::RequiresDialog() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728416)

<a id="sym-731651"></a>

## URigVMUserWorkflowOptions::GetSubject

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMUserWorkflow.h, строка 122 · function

```
T * URigVMUserWorkflowOptions::GetSubject() const
```

AST · строки 122–122

```
122 Возвращает Cast<T>(Subject.Get())
```

<a id="sym-731652"></a>

## URigVMUserWorkflowOptions::GetSubjectChecked

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMUserWorkflow.h, строка 124 · function

```
UObject * URigVMUserWorkflowOptions::GetSubjectChecked() const
```

AST · строки 124–129

```
126 Объявляет — UObject* Object = Subject.Get();
127 Вызывает check(Object)
128 Возвращает Object
```

<a id="sym-731653"></a>

## URigVMUserWorkflowOptions::GetSubjectChecked

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMUserWorkflow.h, строка 132 · function

```
T * URigVMUserWorkflowOptions::GetSubjectChecked() const
```

AST · строки 132–132

```
132 Возвращает CastChecked<T>(Subject.Get())
```

<a id="sym-731654"></a>

## URigVMUserWorkflowOptions::GetWorkflow

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMUserWorkflow.h, строка 134 · function

```
const FRigVMUserWorkflow & URigVMUserWorkflowOptions::GetWorkflow() const
```

Границы Ctags · строки 134–134

```
134 Возвращает Workflow
```

<a id="sym-731655"></a>

## URigVMUserWorkflowOptions::Report

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMUserWorkflow.h, строка 136 · prototype

```
UE_API void URigVMUserWorkflowOptions::Report(EMessageSeverity::Type InSeverity,const FString & InMessage) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728418)

<a id="sym-731656"></a>

## URigVMUserWorkflowOptions::Reportf

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMUserWorkflow.h, строка 139 · function

```
void URigVMUserWorkflowOptions::Reportf(EMessageSeverity::Type InSeverity,UE::Core::TCheckedFormatString<FString::FmtCharType,Types...> Fmt,Types...Args) const
```

AST · строки 139–142

```
141 Вызывает Report(InSeverity, FString::Printf(Fmt, Args...))
```

<a id="sym-731657"></a>

## URigVMUserWorkflowOptions::ReportError

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMUserWorkflow.h, строка 145 · function

```
void URigVMUserWorkflowOptions::ReportError(const FString & InMessage)
```

Передаёт управление Report с аргументами EMessageSeverity::Error, InMessage. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает Report(EMessageSeverity::Error, InMessage)
```

<a id="sym-731658"></a>

## URigVMUserWorkflowOptions::ReportWarning

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMUserWorkflow.h, строка 151 · function

```
void URigVMUserWorkflowOptions::ReportWarning(const FString & InMessage)
```

Передаёт управление Report с аргументами EMessageSeverity::Warning, InMessage. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает Report(EMessageSeverity::Warning, InMessage)
```

<a id="sym-731659"></a>

## URigVMUserWorkflowOptions::ReportInfo

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMUserWorkflow.h, строка 157 · function

```
void URigVMUserWorkflowOptions::ReportInfo(const FString & InMessage)
```

Передаёт управление Report с аргументами EMessageSeverity::Info, InMessage. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает Report(EMessageSeverity::Info, InMessage)
```

<a id="sym-731660"></a>

## URigVMUserWorkflowOptions::RequiresDialog

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMUserWorkflow.h, строка 164 · prototype

```
UE_API bool URigVMUserWorkflowOptions::RequiresDialog(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0729.md#sym-728417)

<a id="sym-731661"></a>

## FRigVMGraphVariableDescription::operator ==

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMVariableDescription.h, строка 25 · function

```
bool FRigVMGraphVariableDescription::operator ==(const FRigVMGraphVariableDescription & Other) const
```

AST · строки 25–32

```
27 Если (Guid.IsValid() && Other.Guid.IsValid())
29   Возвращает Guid == Other.Guid
31 Возвращает Name == Other.Name
```

<a id="sym-731662"></a>

## FRigVMGraphVariableDescription::ToExternalVariable

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMVariableDescription.h, строка 83 · prototype

```
FRigVMExternalVariable FRigVMGraphVariableDescription::ToExternalVariable() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728421)

Комментарий исходника

```
Returns nullptr external variable matching this description
```

<a id="sym-731663"></a>

## FRigVMGraphVariableDescription::ChangeType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMVariableDescription.h, строка 85 · prototype

```
bool FRigVMGraphVariableDescription::ChangeType(const FString & InCPPType,UObject * InCPPTypeObject)
```

[Разбор связанной реализации](symbols-0729.md#sym-728422)

<a id="sym-731664"></a>

## RigVMVariableUtils::ExternalVariableFromRigVMVariableDescription

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMVariableDescription.h, строка 91 · prototype

```
FRigVMExternalVariable RigVMVariableUtils::ExternalVariableFromRigVMVariableDescription(const FRigVMGraphVariableDescription & InVariableDescription)
```

[Разбор связанной реализации](symbols-0729.md#sym-728423)

<a id="sym-731665"></a>

## RigVMVariableUtils::VariableDescriptionFromPropertyDesc

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMVariableDescription.h, строка 93 · prototype

```
FRigVMGraphVariableDescription RigVMVariableUtils::VariableDescriptionFromPropertyDesc(const FPropertyBagPropertyDesc & InPropertyDesc)
```

[Разбор связанной реализации](symbols-0729.md#sym-728424)

<a id="sym-731666"></a>

## RigVMVariableUtils::PropertyDescriptionFromVariableDescription

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMVariableDescription.h, строка 95 · prototype

```
FRigVMPropertyDescription RigVMVariableUtils::PropertyDescriptionFromVariableDescription(const FRigVMGraphVariableDescription & InVariableDescription,const bool bAllowSpacesInName)
```

[Разбор связанной реализации](symbols-0729.md#sym-728425)

<a id="sym-731667"></a>

## FRigVMTag::FRigVMTag

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMVariant.h, строка 19 · function

```
FRigVMTag::FRigVMTag()
```

AST · строки 19–26

```
20 Инициализирует — : Name(NAME_None) , Label() , ToolTip() , Color(FLinearColor::White) , bShowInUserInterface(true) , bMarksSubjectAsInvalid(false)
26 Пустое тело функции.
```

<a id="sym-731668"></a>

## FRigVMTag::FRigVMTag

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMVariant.h, строка 28 · function

```
FRigVMTag::FRigVMTag(const FName & InName,const FString & InLabel,const FText & InToolTip,const FLinearColor & InColor,bool InShowInUserInterface=true,bool InMarksSubjectAsInvalid=false)
```

AST · строки 28–35

```
29 Инициализирует — : Name(InName) , Label(InLabel) , ToolTip(InToolTip) , Color(InColor) , bShowInUserInterface(InShowInUserInterface) , bMarksSubjectAsInvalid(InMarksSubjectAsInvalid)
35 Пустое тело функции.
```

<a id="sym-731669"></a>

## FRigVMTag::IsValid

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMVariant.h, строка 61 · function

```
bool FRigVMTag::IsValid() const
```

AST · строки 61–64

```
63 Возвращает !Name.IsNone()
```

<a id="sym-731670"></a>

## FRigVMTag::GetLabel

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMVariant.h, строка 66 · function

```
FString FRigVMTag::GetLabel() const
```

AST · строки 66–73

```
68 Если (Label.IsEmpty())
70   Возвращает Name.ToString()
72 Возвращает Label
```

<a id="sym-731671"></a>

## GetTypeHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMVariant.h, строка 75 · function

```
uint32 GetTypeHash(const FRigVMTag & InTag)
```

AST · строки 75–84

```
77 Объявляет — uint32 Hash = GetTypeHash(InTag.Name.ToString());
78 Записывает в Hash значение HashCombine(Hash, GetTypeHash(InTag.Label))
79 Записывает в Hash значение HashCombine(Hash, GetTypeHash(InTag.ToolTip.ToString()))
80 Записывает в Hash значение HashCombine(Hash, GetTypeHash(InTag.Color))
81 Записывает в Hash значение HashCombine(Hash, GetTypeHash(InTag.bShowInUserInterface))
82 Записывает в Hash значение HashCombine(Hash, GetTypeHash(InTag.bMarksSubjectAsInvalid))
83 Возвращает Hash
```

<a id="sym-731672"></a>

## operator <<

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMVariant.h, строка 86 · function

```
FArchive & operator <<(FArchive & Ar,FRigVMTag & Data)
```

Границы Ctags · строки 86–97

```
88 Вызывает Ar.UsingCustomVersion(FRigVMObjectVersion::GUID)
90 Операция — Ar << Data.Name
91 Операция — Ar << Data.Label
92 Операция — Ar << Data.ToolTip
93 Операция — Ar << Data.Color
94 Операция — Ar << Data.bShowInUserInterface
95 Операция — Ar << Data.bMarksSubjectAsInvalid
96 Возвращает Ar
```

<a id="sym-731673"></a>

## operator ==

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMVariant.h, строка 99 · function

```
bool operator ==(const FRigVMTag & A,const FRigVMTag & B)
```

AST · строки 99–107

```
101 Возвращает A.Name == B.Name && A.Label == B.Label && A.ToolTip.EqualTo(B.ToolTip) && A.Color == B.Color && A.bShowInUserInterface == B.bShowInUserInterface && A.bMarksSubjectAsInvalid == B.bMarksSubjectAsInvalid
```

<a id="sym-731674"></a>

## FRigVMVariant::FRigVMVariant

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMVariant.h, строка 115 · function

```
FRigVMVariant::FRigVMVariant(const FRigVMVariant & OtherVariant)
```

AST · строки 115–119

```
117 Записывает в Guid значение OtherVariant.Guid
118 Записывает в Tags значение OtherVariant.Tags
```

<a id="sym-731675"></a>

## FRigVMVariant::FRigVMVariant

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMVariant.h, строка 129 · function

```
FRigVMVariant::FRigVMVariant()
```

AST · строки 129–130

```
130 Инициализирует — : Guid(FGuid())
130 Пустое тело функции.
```

<a id="sym-731676"></a>

## FRigVMVariant::IsValid

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMVariant.h, строка 132 · function

```
bool FRigVMVariant::IsValid() const
```

Возвращает результат Guid.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает Guid.IsValid()
```

<a id="sym-731677"></a>

## operator <<

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMVariant.h, строка 137 · function

```
FArchive & operator <<(FArchive & Ar,FRigVMVariant & Data)
```

Границы Ctags · строки 137–144

```
139 Вызывает Ar.UsingCustomVersion(FRigVMObjectVersion::GUID)
141 Операция — Ar << Data.Guid
142 Операция — Ar << Data.Tags
143 Возвращает Ar
```

<a id="sym-731678"></a>

## FRigVMVariant::GenerateGUID

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMVariant.h, строка 146 · function

```
FGuid FRigVMVariant::GenerateGUID(const FString InPath=FString ())
```

AST · строки 146–153

```
148 Если (!InPath.IsEmpty())
150   Возвращает FGuid::NewDeterministicGuid(InPath)
152 Возвращает FGuid::NewGuid()
```

<a id="sym-731679"></a>

## FRigVMVariantRef::FRigVMVariantRef

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMVariant.h, строка 163 · function

```
FRigVMVariantRef::FRigVMVariantRef()
```

AST · строки 163–163

```
163 Пустое тело функции.
```

<a id="sym-731680"></a>

## FRigVMVariantRef::FRigVMVariantRef

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMVariant.h, строка 165 · function

```
FRigVMVariantRef::FRigVMVariantRef(const FSoftObjectPath & InPath,const FRigVMVariant & InVariant)
```

AST · строки 165–166

```
166 Инициализирует — : ObjectPath(InPath), Variant(InVariant)
166 Пустое тело функции.
```

<a id="sym-731681"></a>

## FRigVMVariantRef::operator ==

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMVariant.h, строка 168 · function

```
bool FRigVMVariantRef::operator ==(const FRigVMVariantRef & Other) const
```

AST · строки 168–171

```
170 Возвращает Variant.Guid == Other.Variant.Guid && ObjectPath == Other.ObjectPath
```

<a id="sym-731682"></a>

## FRigVMVariantRef::IsValid

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMVariant.h, строка 173 · function

```
bool FRigVMVariantRef::IsValid() const
```

AST · строки 173–176

```
175 Возвращает ObjectPath.IsValid() && Variant.IsValid()
```

<a id="sym-731683"></a>

## GetTypeHash

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMCore/RigVMVariant.h, строка 178 · function

```
uint32 GetTypeHash(const FRigVMVariantRef & InVariantRef)
```

AST · строки 178–181

```
180 Возвращает HashCombine(GetTypeHash(InVariantRef.ObjectPath.ToString()), GetTypeHash(InVariantRef.Variant.Guid))
```

<a id="sym-731684"></a>

## FRigVMArchiveTrace::FRigVMArchiveTrace

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMDefines.h, строка 62 · function

```
FRigVMArchiveTrace::FRigVMArchiveTrace()
```

AST · строки 62–66

```
63 Инициализирует — : Counter(1) , Archive(nullptr)
65 Пустое тело функции.
```

<a id="sym-731685"></a>

## FRigVMArchiveTrace::AddRefTrace

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMDefines.h, строка 73 · prototype

```
FRigVMArchiveTrace * FRigVMArchiveTrace::AddRefTrace(FArchive * InArchive)
```

[Разбор связанной реализации](symbols-0728.md#sym-727639)

<a id="sym-731686"></a>

## FRigVMArchiveTrace::DecRefTrace

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMDefines.h, строка 74 · prototype

```
void FRigVMArchiveTrace::DecRefTrace(FRigVMArchiveTrace * InTrace)
```

[Разбор связанной реализации](symbols-0728.md#sym-727640)

<a id="sym-731687"></a>

## FRigVMArchiveTraceBracket::FRigVMArchiveTraceBracket

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMDefines.h, строка 86 · prototype

```
FRigVMArchiveTraceBracket::FRigVMArchiveTraceBracket(FArchive & InArchive,const FString & InScope)
```

[Разбор связанной реализации](symbols-0728.md#sym-727641)

<a id="sym-731688"></a>

## FRigVMArchiveTraceBracket::~FRigVMArchiveTraceBracket

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMDefines.h, строка 87 · prototype

```
FRigVMArchiveTraceBracket::~FRigVMArchiveTraceBracket()
```

[Разбор связанной реализации](symbols-0728.md#sym-727642)

<a id="sym-731689"></a>

## FRigVMArchiveTraceBracket::AddEntry

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMDefines.h, строка 89 · prototype

```
void FRigVMArchiveTraceBracket::AddEntry(FArchive & InArchive,const FString & InScope)
```

[Разбор связанной реализации](symbols-0728.md#sym-727643)

<a id="sym-731690"></a>

## FRigVMArchiveTraceBracket::WhiteSpace

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMDefines.h, строка 91 · prototype

```
FString FRigVMArchiveTraceBracket::WhiteSpace(int32 InCount)
```

[Разбор связанной реализации](symbols-0728.md#sym-727644)

<a id="sym-731691"></a>

## FRigVMArchiveTraceBracket::ArchiveOffsetToString

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMDefines.h, строка 92 · prototype

```
FString FRigVMArchiveTraceBracket::ArchiveOffsetToString(int64 InOffset)
```

[Разбор связанной реализации](symbols-0728.md#sym-727645)

<a id="sym-731692"></a>

## FRigVMFunction_AnimEasingType::FRigVMFunction_AnimEasingType

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Animation/RigVMFunction_AnimEasing.h, строка 17 · function

```
FRigVMFunction_AnimEasingType::FRigVMFunction_AnimEasingType()
```

Выполняет присваивание Type из ERigVMAnimEasingType::CubicEaseInOut. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 17–20

```
19 Записывает в Type значение ERigVMAnimEasingType::CubicEaseInOut
```

<a id="sym-731693"></a>

## FRigVMFunction_AnimEasingType::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Animation/RigVMFunction_AnimEasing.h, строка 22 · prototype

```
FRigVMFunction_AnimEasingType::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731694"></a>

## FRigVMFunction_AnimEasing::FRigVMFunction_AnimEasing

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Animation/RigVMFunction_AnimEasing.h, строка 38 · function

```
FRigVMFunction_AnimEasing::FRigVMFunction_AnimEasing()
```

AST · строки 38–44

```
40 Записывает в Value значение Result = 0.f
41 Записывает в Type значение ERigVMAnimEasingType::CubicEaseInOut
42 Записывает в SourceMinimum значение TargetMinimum = 0.f
43 Записывает в SourceMaximum значение TargetMaximum = 1.f
```

<a id="sym-731695"></a>

## FRigVMFunction_AnimEasing::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Animation/RigVMFunction_AnimEasing.h, строка 46 · prototype

```
FRigVMFunction_AnimEasing::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731696"></a>

## FRigVMFunction_AnimEvalRichCurve::FRigVMFunction_AnimEvalRichCurve

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Animation/RigVMFunction_AnimEvalRichCurve.h, строка 19 · function

```
FRigVMFunction_AnimEvalRichCurve::FRigVMFunction_AnimEvalRichCurve()
```

AST · строки 19–27

```
21 Записывает в Value значение Result = 0.f
22 Записывает в Curve значение FRuntimeFloatCurve()
23 Вызывает Curve.GetRichCurve()->AddKey(0.f, 0.f)
24 Вызывает Curve.GetRichCurve()->AddKey(1.f, 1.f)
25 Записывает в SourceMinimum значение TargetMinimum = 0.f
26 Записывает в SourceMaximum значение TargetMaximum = 1.f
```

<a id="sym-731697"></a>

## FRigVMFunction_AnimEvalRichCurve::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Animation/RigVMFunction_AnimEvalRichCurve.h, строка 29 · prototype

```
FRigVMFunction_AnimEvalRichCurve::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731698"></a>

## FRigVMFunction_AnimRichCurve::FRigVMFunction_AnimRichCurve

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Animation/RigVMFunction_AnimRichCurve.h, строка 17 · function

```
FRigVMFunction_AnimRichCurve::FRigVMFunction_AnimRichCurve()
```

AST · строки 17–22

```
19 Записывает в Curve значение FRuntimeFloatCurve()
20 Вызывает Curve.GetRichCurve()->AddKey(0.f, 0.f)
21 Вызывает Curve.GetRichCurve()->AddKey(1.f, 1.f)
```

<a id="sym-731699"></a>

## FRigVMFunction_AnimRichCurve::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Animation/RigVMFunction_AnimRichCurve.h, строка 24 · prototype

```
FRigVMFunction_AnimRichCurve::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731700"></a>

## FRigVMFunction_GetDeltaTime::FRigVMFunction_GetDeltaTime

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Animation/RigVMFunction_GetDeltaTime.h, строка 16 · function

```
FRigVMFunction_GetDeltaTime::FRigVMFunction_GetDeltaTime()
```

AST · строки 16–19

```
18 Записывает в Result значение 0.f
```

<a id="sym-731701"></a>

## FRigVMFunction_GetDeltaTime::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Animation/RigVMFunction_GetDeltaTime.h, строка 21 · prototype

```
FRigVMFunction_GetDeltaTime::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731702"></a>

## FRigVMFunction_GetAbsoluteTime::FRigVMFunction_GetAbsoluteTime

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Animation/RigVMFunction_GetDeltaTime.h, строка 37 · function

```
FRigVMFunction_GetAbsoluteTime::FRigVMFunction_GetAbsoluteTime()
```

AST · строки 37–40

```
39 Записывает в Result значение 0.f
```

<a id="sym-731703"></a>

## FRigVMFunction_GetAbsoluteTime::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Animation/RigVMFunction_GetDeltaTime.h, строка 42 · prototype

```
FRigVMFunction_GetAbsoluteTime::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731704"></a>

## FRigVMFunction_GetWorldTime::FRigVMFunction_GetWorldTime

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Animation/RigVMFunction_GetWorldTime.h, строка 16 · function

```
FRigVMFunction_GetWorldTime::FRigVMFunction_GetWorldTime()
```

AST · строки 16–19

```
18 Записывает в Year значение Month = Day = WeekDay = Hours = Minutes = Seconds = OverallSeconds = 0.f
```

<a id="sym-731705"></a>

## FRigVMFunction_GetWorldTime::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Animation/RigVMFunction_GetWorldTime.h, строка 21 · prototype

```
FRigVMFunction_GetWorldTime::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731706"></a>

## FRigVMFunction_FramesToSeconds::FRigVMFunction_FramesToSeconds

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Animation/RigVMFunction_TimeConversion.h, строка 16 · function

```
FRigVMFunction_FramesToSeconds::FRigVMFunction_FramesToSeconds()
```

AST · строки 16–19

```
18 Записывает в Seconds значение Frames = 0.f
```

<a id="sym-731707"></a>

## FRigVMFunction_FramesToSeconds::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Animation/RigVMFunction_TimeConversion.h, строка 21 · prototype

```
FRigVMFunction_FramesToSeconds::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731708"></a>

## FRigVMFunction_SecondsToFrames::FRigVMFunction_SecondsToFrames

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Animation/RigVMFunction_TimeConversion.h, строка 41 · function

```
FRigVMFunction_SecondsToFrames::FRigVMFunction_SecondsToFrames()
```

AST · строки 41–44

```
43 Записывает в Seconds значение Frames = 0.f
```

<a id="sym-731709"></a>

## FRigVMFunction_SecondsToFrames::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Animation/RigVMFunction_TimeConversion.h, строка 46 · prototype

```
FRigVMFunction_SecondsToFrames::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731710"></a>

## FRigVMFunction_DebugLineNoSpace::FRigVMFunction_DebugLineNoSpace

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_DebugLine.h, строка 18 · function

```
FRigVMFunction_DebugLineNoSpace::FRigVMFunction_DebugLineNoSpace()
```

AST · строки 18–25

```
20 Записывает в A значение B = FVector::ZeroVector
21 Записывает в Color значение FLinearColor::Red
22 Записывает в Thickness значение 0.f
23 Записывает в WorldOffset значение FTransform::Identity
24 Записывает в bEnabled значение true
```

<a id="sym-731711"></a>

## FRigVMFunction_DebugLineNoSpace::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_DebugLine.h, строка 27 · prototype

```
FRigVMFunction_DebugLineNoSpace::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731712"></a>

## FRigVMFunction_DebugLineStripNoSpace::FRigVMFunction_DebugLineStripNoSpace

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_DebugLineStrip.h, строка 16 · function

```
FRigVMFunction_DebugLineStripNoSpace::FRigVMFunction_DebugLineStripNoSpace()
```

AST · строки 16–22

```
18 Записывает в Color значение FLinearColor::Red
19 Записывает в Thickness значение 0.f
20 Записывает в WorldOffset значение FTransform::Identity
21 Записывает в bEnabled значение true
```

<a id="sym-731713"></a>

## FRigVMFunction_DebugLineStripNoSpace::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_DebugLineStrip.h, строка 24 · prototype

```
FRigVMFunction_DebugLineStripNoSpace::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731714"></a>

## FRigVMFunction_DebugPoint::FRigVMFunction_DebugPoint

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_DebugPoint.h, строка 26 · function

```
FRigVMFunction_DebugPoint::FRigVMFunction_DebugPoint()
```

AST · строки 26–35

```
28 Записывает в Vector значение FVector::ZeroVector
29 Записывает в Mode значение ERigUnitDebugPointMode::Point
30 Записывает в Color значение FLinearColor::Red
31 Записывает в Scale значение 10.f
32 Записывает в Thickness значение 0.f
33 Записывает в WorldOffset значение FTransform::Identity
34 Записывает в bEnabled значение true
```

<a id="sym-731715"></a>

## FRigVMFunction_DebugPoint::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_DebugPoint.h, строка 37 · prototype

```
FRigVMFunction_DebugPoint::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731716"></a>

## FRigVMFunction_DebugPoint::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_DebugPoint.h, строка 64 · prototype

```
FRigVMFunction_DebugPoint::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731717"></a>

## FRigVMFunction_DebugPointMutable::FRigVMFunction_DebugPointMutable

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_DebugPoint.h, строка 73 · function

```
FRigVMFunction_DebugPointMutable::FRigVMFunction_DebugPointMutable()
```

AST · строки 73–82

```
75 Записывает в Vector значение FVector::ZeroVector
76 Записывает в Mode значение ERigUnitDebugPointMode::Point
77 Записывает в Color значение FLinearColor::Red
78 Записывает в Scale значение 10.f
79 Записывает в Thickness значение 0.f
80 Записывает в WorldOffset значение FTransform::Identity
81 Записывает в bEnabled значение true
```

<a id="sym-731718"></a>

## FRigVMFunction_DebugPointMutable::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_DebugPoint.h, строка 84 · prototype

```
FRigVMFunction_DebugPointMutable::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731719"></a>

## FRigVMFunction_DebugPointMutable::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_DebugPoint.h, строка 113 · prototype

```
FRigVMFunction_DebugPointMutable::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731720"></a>

## FRigVMFunction_DebugRectangle::FRigVMFunction_DebugRectangle

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_DebugPrimitives.h, строка 15 · function

```
FRigVMFunction_DebugRectangle::FRigVMFunction_DebugRectangle()
```

AST · строки 15–23

```
17 Записывает в Transform значение WorldOffset = FTransform::Identity
18 Записывает в Color значение FLinearColor::Red
19 Записывает в Thickness значение 0.f
20 Записывает в Scale значение 10.f
21 Записывает в WorldOffset значение FTransform::Identity
22 Записывает в bEnabled значение true
```

<a id="sym-731721"></a>

## FRigVMFunction_DebugRectangle::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_DebugPrimitives.h, строка 25 · prototype

```
FRigVMFunction_DebugRectangle::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731722"></a>

## FRigVMFunction_DebugRectangle::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_DebugPrimitives.h, строка 55 · prototype

```
FRigVMFunction_DebugRectangle::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731723"></a>

## FRigVMFunction_DebugRectangleNoSpace::FRigVMFunction_DebugRectangleNoSpace

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_DebugPrimitives.h, строка 67 · function

```
FRigVMFunction_DebugRectangleNoSpace::FRigVMFunction_DebugRectangleNoSpace()
```

AST · строки 67–75

```
69 Записывает в Transform значение WorldOffset = FTransform::Identity
70 Записывает в Color значение FLinearColor::Red
71 Записывает в Thickness значение 0.f
72 Записывает в Scale значение 10.f
73 Записывает в WorldOffset значение FTransform::Identity
74 Записывает в bEnabled значение true
```

<a id="sym-731724"></a>

## FRigVMFunction_DebugRectangleNoSpace::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_DebugPrimitives.h, строка 77 · prototype

```
FRigVMFunction_DebugRectangleNoSpace::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731725"></a>

## FRigVMFunction_DebugArc::FRigVMFunction_DebugArc

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_DebugPrimitives.h, строка 111 · function

```
FRigVMFunction_DebugArc::FRigVMFunction_DebugArc()
```

AST · строки 111–121

```
113 Записывает в Transform значение WorldOffset = FTransform::Identity
114 Записывает в Color значение FLinearColor::Red
115 Записывает в Thickness значение MinimumDegrees = 0.f
116 Записывает в Radius значение 10.f
117 Записывает в MaximumDegrees значение 360.f
118 Записывает в Detail значение 16
119 Записывает в WorldOffset значение FTransform::Identity
120 Записывает в bEnabled значение true
```

<a id="sym-731726"></a>

## FRigVMFunction_DebugArc::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_DebugPrimitives.h, строка 123 · prototype

```
FRigVMFunction_DebugArc::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731727"></a>

## FRigVMFunction_DebugArc::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_DebugPrimitives.h, строка 160 · prototype

```
FRigVMFunction_DebugArc::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731728"></a>

## FRigVMFunction_DebugArcNoSpace::FRigVMFunction_DebugArcNoSpace

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_DebugPrimitives.h, строка 172 · function

```
FRigVMFunction_DebugArcNoSpace::FRigVMFunction_DebugArcNoSpace()
```

AST · строки 172–182

```
174 Записывает в Transform значение WorldOffset = FTransform::Identity
175 Записывает в Color значение FLinearColor::Red
176 Записывает в Thickness значение MinimumDegrees = 0.f
177 Записывает в Radius значение 10.f
178 Записывает в MaximumDegrees значение 360.f
179 Записывает в Detail значение 16
180 Записывает в WorldOffset значение FTransform::Identity
181 Записывает в bEnabled значение true
```

<a id="sym-731729"></a>

## FRigVMFunction_DebugArcNoSpace::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_DebugPrimitives.h, строка 184 · prototype

```
FRigVMFunction_DebugArcNoSpace::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731730"></a>

## FRigVMFunction_DebugBoxNoSpace::FRigVMFunction_DebugBoxNoSpace

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_DebugPrimitives.h, строка 232 · function

```
FRigVMFunction_DebugBoxNoSpace::FRigVMFunction_DebugBoxNoSpace()
```

AST · строки 232–240

```
234 Записывает в Box значение FBox(EForceInit::ForceInit)
235 Записывает в WorldOffset значение FTransform::Identity
236 Записывает в Color значение FLinearColor::Red
237 Записывает в Thickness значение 0.f
238 Записывает в WorldOffset значение FTransform::Identity
239 Записывает в bEnabled значение true
```

<a id="sym-731731"></a>

## FRigVMFunction_DebugBoxNoSpace::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_DebugPrimitives.h, строка 242 · prototype

```
FRigVMFunction_DebugBoxNoSpace::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731732"></a>

## FRigVMFunction_DebugTransformMutableNoSpace::FRigVMFunction_DebugTransformMutableNoSpace

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_DebugTransform.h, строка 32 · function

```
FRigVMFunction_DebugTransformMutableNoSpace::FRigVMFunction_DebugTransformMutableNoSpace()
```

AST · строки 32–40

```
34 Записывает в Transform значение WorldOffset = FTransform::Identity
35 Записывает в Mode значение ERigUnitDebugTransformMode::Axes
36 Записывает в Color значение FLinearColor::Red
37 Записывает в Thickness значение 0.f
38 Записывает в Scale значение 10.f
39 Записывает в bEnabled значение true
```

<a id="sym-731733"></a>

## FRigVMFunction_DebugTransformMutableNoSpace::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_DebugTransform.h, строка 42 · prototype

```
FRigVMFunction_DebugTransformMutableNoSpace::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731734"></a>

## FRigVMFunction_DebugTransformArrayMutableNoSpace::FRigVMFunction_DebugTransformArrayMutableNoSpace

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_DebugTransform.h, строка 91 · function

```
FRigVMFunction_DebugTransformArrayMutableNoSpace::FRigVMFunction_DebugTransformArrayMutableNoSpace()
```

AST · строки 91–99

```
93 Записывает в WorldOffset значение FTransform::Identity
94 Записывает в Mode значение ERigUnitDebugTransformMode::Axes
95 Записывает в Color значение FLinearColor::White
96 Записывает в Thickness значение 0.f
97 Записывает в Scale значение 10.f
98 Записывает в bEnabled значение true
```

<a id="sym-731735"></a>

## FRigVMFunction_DebugTransformArrayMutableNoSpace::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_DebugTransform.h, строка 101 · prototype

```
FRigVMFunction_DebugTransformArrayMutableNoSpace::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731736"></a>

## FRigVMFunction_VisualDebugVector::FRigVMFunction_VisualDebugVector

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_VisualDebug.h, строка 26 · function

```
FRigVMFunction_VisualDebugVector::FRigVMFunction_VisualDebugVector()
```

AST · строки 26–35

```
28 Записывает в Value значение FVector::ZeroVector
29 Записывает в bEnabled значение true
30 Записывает в Mode значение ERigUnitVisualDebugPointMode::Point
31 Записывает в Color значение FLinearColor::Red
32 Записывает в Thickness значение 10.f
33 Записывает в Scale значение 1.f
34 Записывает в BoneSpace значение NAME_None
```

<a id="sym-731737"></a>

## FRigVMFunction_VisualDebugVector::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_VisualDebug.h, строка 37 · prototype

```
FRigVMFunction_VisualDebugVector::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731738"></a>

## FRigVMFunction_VisualDebugVector::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_VisualDebug.h, строка 61 · prototype

```
FRigVMFunction_VisualDebugVector::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731739"></a>

## FRigVMFunction_VisualDebugVectorNoSpace::FRigVMFunction_VisualDebugVectorNoSpace

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_VisualDebug.h, строка 73 · function

```
FRigVMFunction_VisualDebugVectorNoSpace::FRigVMFunction_VisualDebugVectorNoSpace()
```

AST · строки 73–81

```
75 Записывает в Value значение FVector::ZeroVector
76 Записывает в bEnabled значение true
77 Записывает в Mode значение ERigUnitVisualDebugPointMode::Point
78 Записывает в Color значение FLinearColor::Red
79 Записывает в Thickness значение 10.f
80 Записывает в Scale значение 1.f
```

<a id="sym-731740"></a>

## FRigVMFunction_VisualDebugVectorNoSpace::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_VisualDebug.h, строка 83 · prototype

```
FRigVMFunction_VisualDebugVectorNoSpace::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731741"></a>

## FRigVMFunction_VisualDebugQuat::FRigVMFunction_VisualDebugQuat

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_VisualDebug.h, строка 116 · function

```
FRigVMFunction_VisualDebugQuat::FRigVMFunction_VisualDebugQuat()
```

AST · строки 116–123

```
118 Записывает в Value значение FQuat::Identity
119 Записывает в bEnabled значение true
120 Записывает в Thickness значение 0.f
121 Записывает в Scale значение 10.f
122 Записывает в BoneSpace значение NAME_None
```

<a id="sym-731742"></a>

## FRigVMFunction_VisualDebugQuat::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_VisualDebug.h, строка 125 · prototype

```
FRigVMFunction_VisualDebugQuat::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731743"></a>

## FRigVMFunction_VisualDebugQuat::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_VisualDebug.h, строка 143 · prototype

```
FRigVMFunction_VisualDebugQuat::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731744"></a>

## FRigVMFunction_VisualDebugQuatNoSpace::FRigVMFunction_VisualDebugQuatNoSpace

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_VisualDebug.h, строка 155 · function

```
FRigVMFunction_VisualDebugQuatNoSpace::FRigVMFunction_VisualDebugQuatNoSpace()
```

AST · строки 155–161

```
157 Записывает в Value значение FQuat::Identity
158 Записывает в bEnabled значение true
159 Записывает в Thickness значение 0.f
160 Записывает в Scale значение 10.f
```

<a id="sym-731745"></a>

## FRigVMFunction_VisualDebugQuatNoSpace::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_VisualDebug.h, строка 163 · prototype

```
FRigVMFunction_VisualDebugQuatNoSpace::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731746"></a>

## FRigVMFunction_VisualDebugTransform::FRigVMFunction_VisualDebugTransform

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_VisualDebug.h, строка 188 · function

```
FRigVMFunction_VisualDebugTransform::FRigVMFunction_VisualDebugTransform()
```

AST · строки 188–195

```
190 Записывает в Value значение FTransform::Identity
191 Записывает в bEnabled значение true
192 Записывает в Thickness значение 0.f
193 Записывает в Scale значение 10.f
194 Записывает в BoneSpace значение NAME_None
```

<a id="sym-731747"></a>

## FRigVMFunction_VisualDebugTransform::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_VisualDebug.h, строка 197 · prototype

```
FRigVMFunction_VisualDebugTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731748"></a>

## FRigVMFunction_VisualDebugTransform::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_VisualDebug.h, строка 215 · prototype

```
FRigVMFunction_VisualDebugTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731749"></a>

## FRigVMFunction_VisualDebugTransformNoSpace::FRigVMFunction_VisualDebugTransformNoSpace

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_VisualDebug.h, строка 227 · function

```
FRigVMFunction_VisualDebugTransformNoSpace::FRigVMFunction_VisualDebugTransformNoSpace()
```

AST · строки 227–233

```
229 Записывает в Value значение FTransform::Identity
230 Записывает в bEnabled значение true
231 Записывает в Thickness значение 0.f
232 Записывает в Scale значение 10.f
```

<a id="sym-731750"></a>

## FRigVMFunction_VisualDebugTransformNoSpace::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_VisualDebug.h, строка 235 · prototype

```
FRigVMFunction_VisualDebugTransformNoSpace::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731751"></a>

## FRigVMFunction_VisualLogText::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_VisualLog.h, строка 29 · prototype

```
FRigVMFunction_VisualLogText::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731752"></a>

## FRigVMFunction_VisualLogLocation::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_VisualLog.h, строка 50 · prototype

```
FRigVMFunction_VisualLogLocation::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731753"></a>

## FRigVMFunction_VisualLogSphere::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_VisualLog.h, строка 79 · prototype

```
FRigVMFunction_VisualLogSphere::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731754"></a>

## FRigVMFunction_VisualLogCone::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_VisualLog.h, строка 97 · prototype

```
FRigVMFunction_VisualLogCone::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731755"></a>

## FRigVMFunction_VisualLogCylinder::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_VisualLog.h, строка 123 · prototype

```
FRigVMFunction_VisualLogCylinder::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731756"></a>

## FRigVMFunction_VisualLogCapsule::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_VisualLog.h, строка 145 · prototype

```
FRigVMFunction_VisualLogCapsule::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731757"></a>

## FRigVMFunction_VisualLogBox::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_VisualLog.h, строка 171 · prototype

```
FRigVMFunction_VisualLogBox::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731758"></a>

## FRigVMFunction_VisualLogOrientedBox::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_VisualLog.h, строка 185 · prototype

```
FRigVMFunction_VisualLogOrientedBox::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731759"></a>

## FRigVMFunction_VisualLogArrow::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_VisualLog.h, строка 203 · prototype

```
FRigVMFunction_VisualLogArrow::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731760"></a>

## FRigVMFunction_VisualLogCircle::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_VisualLog.h, строка 225 · prototype

```
FRigVMFunction_VisualLogCircle::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731761"></a>

## FRigVMFunction_VisualLogSegment::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Debug/RigVMFunction_VisualLog.h, строка 251 · prototype

```
FRigVMFunction_VisualLogSegment::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731762"></a>

## FRigVMFunction_BreakFromLoop::FRigVMFunction_BreakFromLoop

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Execution/RigVMFunction_BreakLoop.h, строка 49 · function

```
FRigVMFunction_BreakFromLoop::FRigVMFunction_BreakFromLoop()
```

Выполняет присваивание BlockToRun из NAME_None. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–52

```
51 Записывает в BlockToRun значение NAME_None
```

<a id="sym-731763"></a>

## FRigVMFunction_BreakFromLoop::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Execution/RigVMFunction_BreakLoop.h, строка 55 · prototype

```
FRigVMFunction_BreakFromLoop::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

Комментарий исходника

```
Writes ControlFlowCompletedName into BlockToRun to signal the enclosing loop to exit.
```

<a id="sym-731764"></a>

## FRigVMFunction_IsHostBeingDebugged::FRigVMFunction_IsHostBeingDebugged

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Execution/RigVMFunction_Context.h, строка 16 · function

```
FRigVMFunction_IsHostBeingDebugged::FRigVMFunction_IsHostBeingDebugged()
```

AST · строки 16–18

```
17 Инициализирует — : Result(false)
18 Пустое тело функции.
```

<a id="sym-731765"></a>

## FRigVMFunction_IsHostBeingDebugged::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Execution/RigVMFunction_Context.h, строка 20 · prototype

```
FRigVMFunction_IsHostBeingDebugged::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731766"></a>

## FRigVMFunction_ContinueLoop::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Execution/RigVMFunction_ContinueLoop.h, строка 53 · prototype

```
FRigVMFunction_ContinueLoop::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

Комментарий исходника

```
Intentionally empty — continue semantics are handled by the compiler's JumpForward.
```

<a id="sym-731767"></a>

## FRigVMFunction_ForLoopCount::FRigVMFunction_ForLoopCount

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Execution/RigVMFunction_ForLoop.h, строка 16 · function

```
FRigVMFunction_ForLoopCount::FRigVMFunction_ForLoopCount()
```

AST · строки 16–22

```
18 Записывает в BlockToRun значение NAME_None
19 Записывает в Count значение 1
20 Записывает в Index значение 0
21 Записывает в Ratio значение 0.f
```

<a id="sym-731768"></a>

## FRigVMFunction_ForLoopCount::GetControlFlowBlocks_Impl

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Execution/RigVMFunction_ForLoop.h, строка 26 · function

```
const TArray<FName> & FRigVMFunction_ForLoopCount::GetControlFlowBlocks_Impl() const
```

Границы Ctags · строки 26–30

```
28 Объявляет — static const TArray<FName> Blocks = {ExecutePinName, ForLoopCompletedPinName};
29 Возвращает Blocks
```

<a id="sym-731769"></a>

## FRigVMFunction_ForLoopCount::IsControlFlowBlockSliced

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Execution/RigVMFunction_ForLoop.h, строка 32 · function

```
const bool FRigVMFunction_ForLoopCount::IsControlFlowBlockSliced(const FName & InBlockName) const
```

Результат определяет оператор == для левого операнда InBlockName и правого операнда ExecutePinName.

AST · строки 32–32

```
32 Возвращает InBlockName == ExecutePinName
```

<a id="sym-731770"></a>

## FRigVMFunction_ForLoopCount::GetNumSlices

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Execution/RigVMFunction_ForLoop.h, строка 33 · function

```
int32 FRigVMFunction_ForLoopCount::GetNumSlices() const
```

AST · строки 33–33

```
33 Возвращает Count
```

<a id="sym-731771"></a>

## FRigVMFunction_ForLoopCount::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Execution/RigVMFunction_ForLoop.h, строка 35 · prototype

```
FRigVMFunction_ForLoopCount::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731772"></a>

## FRigVMFunction_Sequence::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Execution/RigVMFunction_Sequence.h, строка 16 · prototype

```
FRigVMFunction_Sequence::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731773"></a>

## FRigVMFunction_UserDefinedEvent::FRigVMFunction_UserDefinedEvent

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Execution/RigVMFunction_UserDefinedEvent.h, строка 18 · function

```
FRigVMFunction_UserDefinedEvent::FRigVMFunction_UserDefinedEvent()
```

AST · строки 18–21

```
20 Записывает в EventName значение TEXT("My Event")
```

<a id="sym-731774"></a>

## FRigVMFunction_UserDefinedEvent::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Execution/RigVMFunction_UserDefinedEvent.h, строка 23 · prototype

```
FRigVMFunction_UserDefinedEvent::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731775"></a>

## FRigVMFunction_UserDefinedEvent::GetUnitLabel

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Execution/RigVMFunction_UserDefinedEvent.h, строка 26 · prototype

```
UE_API FString FRigVMFunction_UserDefinedEvent::GetUnitLabel() const
```

[Разбор связанной реализации](symbols-0729.md#sym-728478)

<a id="sym-731776"></a>

## FRigVMFunction_UserDefinedEvent::GetEventName

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Execution/RigVMFunction_UserDefinedEvent.h, строка 27 · function

```
FName FRigVMFunction_UserDefinedEvent::GetEventName() const
```

AST · строки 27–27

```
27 Возвращает EventName
```

<a id="sym-731777"></a>

## FRigVMFunction_UserDefinedEvent::CanOnlyExistOnce

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Execution/RigVMFunction_UserDefinedEvent.h, строка 28 · function

```
bool FRigVMFunction_UserDefinedEvent::CanOnlyExistOnce() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–28

```
28 Возвращает false
```

<a id="sym-731778"></a>

## FRigVMFunction_MathBase::Execute

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBase.h, строка 17 · function

```
void FRigVMFunction_MathBase::Execute()
```

Границы Ctags · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-731779"></a>

## FRigVMFunction_MathMutableBase::Execute

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBase.h, строка 28 · function

```
void FRigVMFunction_MathMutableBase::Execute()
```

Границы Ctags · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-731780"></a>

## FRigVMFunction_MathBoolConstant::FRigVMFunction_MathBoolConstant

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBool.h, строка 25 · function

```
FRigVMFunction_MathBoolConstant::FRigVMFunction_MathBoolConstant()
```

Выполняет присваивание Value из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–28

```
27 Записывает в Value значение false
```

<a id="sym-731781"></a>

## FRigVMFunction_MathBoolUnaryOp::FRigVMFunction_MathBoolUnaryOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBool.h, строка 43 · function

```
FRigVMFunction_MathBoolUnaryOp::FRigVMFunction_MathBoolUnaryOp()
```

AST · строки 43–46

```
45 Записывает в Value значение Result = 0.f
```

<a id="sym-731782"></a>

## FRigVMFunction_MathBoolBinaryOp::FRigVMFunction_MathBoolBinaryOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBool.h, строка 65 · function

```
FRigVMFunction_MathBoolBinaryOp::FRigVMFunction_MathBoolBinaryOp()
```

AST · строки 65–68

```
67 Записывает в A значение B = Result = 0.f
```

<a id="sym-731783"></a>

## FRigVMFunction_MathBoolBinaryAggregateOp::FRigVMFunction_MathBoolBinaryAggregateOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBool.h, строка 91 · function

```
FRigVMFunction_MathBoolBinaryAggregateOp::FRigVMFunction_MathBoolBinaryAggregateOp()
```

AST · строки 91–94

```
93 Записывает в A значение B = Result = 0.f
```

<a id="sym-731784"></a>

## FRigVMFunction_MathBoolMake::FRigVMFunction_MathBoolMake

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBool.h, строка 117 · function

```
FRigVMFunction_MathBoolMake::FRigVMFunction_MathBoolMake()
```

Выполняет присваивание Value из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 117–120

```
119 Записывает в Value значение false
```

<a id="sym-731785"></a>

## FRigVMFunction_MathBoolMake::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBool.h, строка 122 · prototype

```
FRigVMFunction_MathBoolMake::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731786"></a>

## FRigVMFunction_MathBoolMake::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBool.h, строка 128 · prototype

```
FRigVMFunction_MathBoolMake::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731787"></a>

## FRigVMFunction_MathBoolConstTrue::FRigVMFunction_MathBoolConstTrue

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBool.h, строка 140 · function

```
FRigVMFunction_MathBoolConstTrue::FRigVMFunction_MathBoolConstTrue()
```

Выполняет присваивание Value из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 140–143

```
142 Записывает в Value значение true
```

<a id="sym-731788"></a>

## FRigVMFunction_MathBoolConstTrue::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBool.h, строка 145 · prototype

```
FRigVMFunction_MathBoolConstTrue::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731789"></a>

## FRigVMFunction_MathBoolConstFalse::FRigVMFunction_MathBoolConstFalse

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBool.h, строка 157 · function

```
FRigVMFunction_MathBoolConstFalse::FRigVMFunction_MathBoolConstFalse()
```

Выполняет присваивание Value из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 157–160

```
159 Записывает в Value значение false
```

<a id="sym-731790"></a>

## FRigVMFunction_MathBoolConstFalse::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBool.h, строка 162 · prototype

```
FRigVMFunction_MathBoolConstFalse::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731791"></a>

## FRigVMFunction_MathBoolNot::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBool.h, строка 174 · prototype

```
FRigVMFunction_MathBoolNot::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731792"></a>

## FRigVMFunction_MathBoolAnd::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBool.h, строка 186 · prototype

```
FRigVMFunction_MathBoolAnd::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731793"></a>

## FRigVMFunction_MathBoolNand::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBool.h, строка 198 · prototype

```
FRigVMFunction_MathBoolNand::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731794"></a>

## FRigVMFunction_MathBoolNand::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBool.h, строка 201 · prototype

```
FRigVMFunction_MathBoolNand::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731795"></a>

## FRigVMFunction_MathBoolNand2::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBool.h, строка 213 · prototype

```
FRigVMFunction_MathBoolNand2::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731796"></a>

## FRigVMFunction_MathBoolOr::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBool.h, строка 225 · prototype

```
FRigVMFunction_MathBoolOr::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731797"></a>

## FRigVMFunction_MathBoolEquals::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBool.h, строка 236 · prototype

```
FRigVMFunction_MathBoolEquals::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731798"></a>

## FRigVMFunction_MathBoolEquals::FRigVMFunction_MathBoolEquals

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBool.h, строка 239 · function

```
FRigVMFunction_MathBoolEquals::FRigVMFunction_MathBoolEquals()
```

AST · строки 239–243

```
241 Записывает в A значение B = false
242 Записывает в Result значение true
```

<a id="sym-731799"></a>

## FRigVMFunction_MathBoolEquals::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBool.h, строка 254 · prototype

```
FRigVMFunction_MathBoolEquals::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731800"></a>

## FRigVMFunction_MathBoolNotEquals::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBool.h, строка 265 · prototype

```
FRigVMFunction_MathBoolNotEquals::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731801"></a>

## FRigVMFunction_MathBoolNotEquals::FRigVMFunction_MathBoolNotEquals

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBool.h, строка 268 · function

```
FRigVMFunction_MathBoolNotEquals::FRigVMFunction_MathBoolNotEquals()
```

AST · строки 268–272

```
270 Записывает в A значение B = false
271 Записывает в Result значение false
```

<a id="sym-731802"></a>

## FRigVMFunction_MathBoolNotEquals::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBool.h, строка 283 · prototype

```
FRigVMFunction_MathBoolNotEquals::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731803"></a>

## FRigVMFunction_MathBoolToggled::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBool.h, строка 294 · prototype

```
FRigVMFunction_MathBoolToggled::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731804"></a>

## FRigVMFunction_MathBoolToggled::FRigVMFunction_MathBoolToggled

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBool.h, строка 297 · function

```
FRigVMFunction_MathBoolToggled::FRigVMFunction_MathBoolToggled()
```

AST · строки 297–300

```
299 Записывает в Value значение Toggled = Initialized = LastValue = false
```

<a id="sym-731805"></a>

## FRigVMFunction_MathBoolFlipFlop::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBool.h, строка 324 · prototype

```
FRigVMFunction_MathBoolFlipFlop::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731806"></a>

## FRigVMFunction_MathBoolFlipFlop::FRigVMFunction_MathBoolFlipFlop

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBool.h, строка 327 · function

```
FRigVMFunction_MathBoolFlipFlop::FRigVMFunction_MathBoolFlipFlop()
```

AST · строки 327–332

```
329 Записывает в Duration значение TimeLeft = 0.f
330 Записывает в StartValue значение false
331 Записывает в Result значение LastValue = !StartValue
```

<a id="sym-731807"></a>

## FRigVMFunction_MathBoolOnce::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBool.h, строка 363 · prototype

```
FRigVMFunction_MathBoolOnce::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731808"></a>

## FRigVMFunction_MathBoolOnce::FRigVMFunction_MathBoolOnce

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBool.h, строка 366 · function

```
FRigVMFunction_MathBoolOnce::FRigVMFunction_MathBoolOnce()
```

AST · строки 366–371

```
368 Записывает в Duration значение TimeLeft = 0.f
369 Записывает в Result значение false
370 Записывает в LastValue значение true
```

<a id="sym-731809"></a>

## FRigVMFunction_MathBoolToFloat::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBool.h, строка 398 · prototype

```
FRigVMFunction_MathBoolToFloat::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731810"></a>

## FRigVMFunction_MathBoolToFloat::FRigVMFunction_MathBoolToFloat

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBool.h, строка 401 · function

```
FRigVMFunction_MathBoolToFloat::FRigVMFunction_MathBoolToFloat()
```

AST · строки 401–405

```
403 Записывает в Value значение false
404 Записывает в Result значение 0.f
```

<a id="sym-731811"></a>

## FRigVMFunction_MathBoolToInteger::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBool.h, строка 423 · prototype

```
FRigVMFunction_MathBoolToInteger::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731812"></a>

## FRigVMFunction_MathBoolToInteger::FRigVMFunction_MathBoolToInteger

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBool.h, строка 426 · function

```
FRigVMFunction_MathBoolToInteger::FRigVMFunction_MathBoolToInteger()
```

AST · строки 426–430

```
428 Записывает в Value значение false
429 Записывает в Result значение 0
```

<a id="sym-731813"></a>

## FRigVMFunction_MathBoolAny::FRigVMFunction_MathBoolAny

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBool.h, строка 449 · function

```
FRigVMFunction_MathBoolAny::FRigVMFunction_MathBoolAny()
```

AST · строки 449–454

```
451 Вызывает Array.Reset()
452 Записывает в Result значение false
453 Записывает в IsEmpty значение false
```

<a id="sym-731814"></a>

## FRigVMFunction_MathBoolAny::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBool.h, строка 456 · prototype

```
FRigVMFunction_MathBoolAny::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731815"></a>

## FRigVMFunction_MathBoolAll::FRigVMFunction_MathBoolAll

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBool.h, строка 481 · function

```
FRigVMFunction_MathBoolAll::FRigVMFunction_MathBoolAll()
```

AST · строки 481–486

```
483 Вызывает Array.Reset()
484 Записывает в Result значение false
485 Записывает в IsEmpty значение false
```

<a id="sym-731816"></a>

## FRigVMFunction_MathBoolAll::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBool.h, строка 488 · prototype

```
FRigVMFunction_MathBoolAll::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731817"></a>

## FRigVMFunction_MathBoxFromArray::FRigVMFunction_MathBoxFromArray

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBox.h, строка 26 · function

```
FRigVMFunction_MathBoxFromArray::FRigVMFunction_MathBoxFromArray()
```

AST · строки 26–30

```
28 Записывает в Box значение FBox(EForceInit::ForceInit)
29 Записывает в Minimum значение Maximum = Center = Size = FVector::ZeroVector
```

<a id="sym-731818"></a>

## FRigVMFunction_MathBoxFromArray::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBox.h, строка 33 · prototype

```
FRigVMFunction_MathBoxFromArray::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

Комментарий исходника

```
Execute logic for this rig unit
```

<a id="sym-731819"></a>

## FRigVMFunction_MathBoxIsValid::FRigVMFunction_MathBoxIsValid

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBox.h, строка 69 · function

```
FRigVMFunction_MathBoxIsValid::FRigVMFunction_MathBoxIsValid()
```

AST · строки 69–73

```
71 Записывает в Box значение FBox(EForceInit::ForceInit)
72 Записывает в Valid значение false
```

<a id="sym-731820"></a>

## FRigVMFunction_MathBoxIsValid::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBox.h, строка 76 · prototype

```
FRigVMFunction_MathBoxIsValid::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

Комментарий исходника

```
Execute logic for this rig unit
```

<a id="sym-731821"></a>

## FRigVMFunction_MathBoxGetCenter::FRigVMFunction_MathBoxGetCenter

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBox.h, строка 96 · function

```
FRigVMFunction_MathBoxGetCenter::FRigVMFunction_MathBoxGetCenter()
```

AST · строки 96–100

```
98 Записывает в Box значение FBox(EForceInit::ForceInit)
99 Записывает в Center значение FVector::ZeroVector
```

<a id="sym-731822"></a>

## FRigVMFunction_MathBoxGetCenter::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBox.h, строка 103 · prototype

```
FRigVMFunction_MathBoxGetCenter::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

Комментарий исходника

```
Execute logic for this rig unit
```

<a id="sym-731823"></a>

## FRigVMFunction_MathBoxGetSize::FRigVMFunction_MathBoxGetSize

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBox.h, строка 123 · function

```
FRigVMFunction_MathBoxGetSize::FRigVMFunction_MathBoxGetSize()
```

AST · строки 123–127

```
125 Записывает в Box значение FBox(EForceInit::ForceInit)
126 Записывает в Size значение Extent = FVector::ZeroVector
```

<a id="sym-731824"></a>

## FRigVMFunction_MathBoxGetSize::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBox.h, строка 130 · prototype

```
FRigVMFunction_MathBoxGetSize::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

Комментарий исходника

```
Execute logic for this rig unit
```

<a id="sym-731825"></a>

## FRigVMFunction_MathBoxShift::FRigVMFunction_MathBoxShift

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBox.h, строка 154 · function

```
FRigVMFunction_MathBoxShift::FRigVMFunction_MathBoxShift()
```

AST · строки 154–158

```
156 Записывает в Box значение Result = FBox(EForceInit::ForceInit)
157 Записывает в Amount значение FVector::ZeroVector
```

<a id="sym-731826"></a>

## FRigVMFunction_MathBoxShift::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBox.h, строка 161 · prototype

```
FRigVMFunction_MathBoxShift::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

Комментарий исходника

```
Execute logic for this rig unit
```

<a id="sym-731827"></a>

## FRigVMFunction_MathBoxMoveTo::FRigVMFunction_MathBoxMoveTo

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBox.h, строка 185 · function

```
FRigVMFunction_MathBoxMoveTo::FRigVMFunction_MathBoxMoveTo()
```

AST · строки 185–189

```
187 Записывает в Box значение Result = FBox(EForceInit::ForceInit)
188 Записывает в Center значение FVector::ZeroVector
```

<a id="sym-731828"></a>

## FRigVMFunction_MathBoxMoveTo::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBox.h, строка 192 · prototype

```
FRigVMFunction_MathBoxMoveTo::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

Комментарий исходника

```
Execute logic for this rig unit
```

<a id="sym-731829"></a>

## FRigVMFunction_MathBoxExpand::FRigVMFunction_MathBoxExpand

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBox.h, строка 216 · function

```
FRigVMFunction_MathBoxExpand::FRigVMFunction_MathBoxExpand()
```

AST · строки 216–220

```
218 Записывает в Box значение Result = FBox(EForceInit::ForceInit)
219 Записывает в Amount значение FVector::ZeroVector
```

<a id="sym-731830"></a>

## FRigVMFunction_MathBoxExpand::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBox.h, строка 223 · prototype

```
FRigVMFunction_MathBoxExpand::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

Комментарий исходника

```
Execute logic for this rig unit
```

<a id="sym-731831"></a>

## FRigVMFunction_MathBoxTransform::FRigVMFunction_MathBoxTransform

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBox.h, строка 247 · function

```
FRigVMFunction_MathBoxTransform::FRigVMFunction_MathBoxTransform()
```

AST · строки 247–251

```
249 Записывает в Box значение Result = FBox(EForceInit::ForceInit)
250 Записывает в Transform значение FTransform::Identity
```

<a id="sym-731832"></a>

## FRigVMFunction_MathBoxTransform::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBox.h, строка 254 · prototype

```
FRigVMFunction_MathBoxTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

Комментарий исходника

```
Execute logic for this rig unit
```

<a id="sym-731833"></a>

## FRigVMFunction_MathBoxGetDistance::FRigVMFunction_MathBoxGetDistance

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBox.h, строка 278 · function

```
FRigVMFunction_MathBoxGetDistance::FRigVMFunction_MathBoxGetDistance()
```

AST · строки 278–285

```
280 Записывает в Box значение FBox(EForceInit::ForceInit)
281 Записывает в Position значение FVector::ZeroVector
282 Записывает в Square значение true
283 Записывает в Valid значение false
284 Записывает в Distance значение 0.f
```

<a id="sym-731834"></a>

## FRigVMFunction_MathBoxGetDistance::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBox.h, строка 288 · prototype

```
FRigVMFunction_MathBoxGetDistance::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

Комментарий исходника

```
Execute logic for this rig unit
```

<a id="sym-731835"></a>

## FRigVMFunction_MathBoxIsInside::FRigVMFunction_MathBoxIsInside

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBox.h, строка 320 · function

```
FRigVMFunction_MathBoxIsInside::FRigVMFunction_MathBoxIsInside()
```

AST · строки 320–325

```
322 Записывает в Box значение FBox(EForceInit::ForceInit)
323 Записывает в Position значение FVector::ZeroVector
324 Записывает в Result значение false
```

<a id="sym-731836"></a>

## FRigVMFunction_MathBoxIsInside::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBox.h, строка 328 · prototype

```
FRigVMFunction_MathBoxIsInside::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

Комментарий исходника

```
Execute logic for this rig unit
```

<a id="sym-731837"></a>

## FRigVMFunction_MathBoxGetVolume::FRigVMFunction_MathBoxGetVolume

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBox.h, строка 353 · function

```
FRigVMFunction_MathBoxGetVolume::FRigVMFunction_MathBoxGetVolume()
```

AST · строки 353–357

```
355 Записывает в Box значение FBox(EForceInit::ForceInit)
356 Записывает в Volume значение 0.f
```

<a id="sym-731838"></a>

## FRigVMFunction_MathBoxGetVolume::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathBox.h, строка 360 · prototype

```
FRigVMFunction_MathBoxGetVolume::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

Комментарий исходника

```
Execute logic for this rig unit
```

<a id="sym-731839"></a>

## FRigVMFunction_MathColorBinaryAggregateOp::FRigVMFunction_MathColorBinaryAggregateOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathColor.h, строка 25 · function

```
FRigVMFunction_MathColorBinaryAggregateOp::FRigVMFunction_MathColorBinaryAggregateOp()
```

AST · строки 25–28

```
27 Записывает в A значение B = Result = FLinearColor::Black
```

<a id="sym-731840"></a>

## FRigVMFunction_MathColorMake::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathColor.h, строка 50 · prototype

```
FRigVMFunction_MathColorMake::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731841"></a>

## FRigVMFunction_MathColorMake::FRigVMFunction_MathColorMake

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathColor.h, строка 53 · function

```
FRigVMFunction_MathColorMake::FRigVMFunction_MathColorMake()
```

AST · строки 53–58

```
55 Записывает в R значение G = B = 0.f
56 Записывает в A значение 1.f
57 Записывает в Result значение FLinearColor::Black
```

<a id="sym-731842"></a>

## FRigVMFunction_MathColorMake::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathColor.h, строка 75 · prototype

```
FRigVMFunction_MathColorMake::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731843"></a>

## FRigVMFunction_MathColorFromFloat::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathColor.h, строка 86 · prototype

```
FRigVMFunction_MathColorFromFloat::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731844"></a>

## FRigVMFunction_MathColorFromFloat::FRigVMFunction_MathColorFromFloat

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathColor.h, строка 89 · function

```
FRigVMFunction_MathColorFromFloat::FRigVMFunction_MathColorFromFloat()
```

AST · строки 89–93

```
91 Записывает в Value значение 0.f
92 Записывает в Result значение FLinearColor::Black
```

<a id="sym-731845"></a>

## FRigVMFunction_MathColorFromDouble::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathColor.h, строка 111 · prototype

```
FRigVMFunction_MathColorFromDouble::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731846"></a>

## FRigVMFunction_MathColorFromDouble::FRigVMFunction_MathColorFromDouble

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathColor.h, строка 114 · function

```
FRigVMFunction_MathColorFromDouble::FRigVMFunction_MathColorFromDouble()
```

AST · строки 114–118

```
116 Записывает в Value значение 0.0
117 Записывает в Result значение FLinearColor::Black
```

<a id="sym-731847"></a>

## FRigVMFunction_MathColorAdd::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathColor.h, строка 137 · prototype

```
FRigVMFunction_MathColorAdd::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731848"></a>

## FRigVMFunction_MathColorSub::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathColor.h, строка 149 · prototype

```
FRigVMFunction_MathColorSub::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731849"></a>

## FRigVMFunction_MathColorMul::FRigVMFunction_MathColorMul

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathColor.h, строка 161 · function

```
FRigVMFunction_MathColorMul::FRigVMFunction_MathColorMul()
```

AST · строки 161–164

```
163 Записывает в A значение B = FLinearColor::White
```

<a id="sym-731850"></a>

## FRigVMFunction_MathColorMul::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathColor.h, строка 166 · prototype

```
FRigVMFunction_MathColorMul::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731851"></a>

## FRigVMFunction_MathColorLerp::FRigVMFunction_MathColorLerp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathColor.h, строка 178 · function

```
FRigVMFunction_MathColorLerp::FRigVMFunction_MathColorLerp()
```

AST · строки 178–183

```
180 Записывает в A значение Result = FLinearColor::Black
181 Записывает в B значение FLinearColor::White
182 Записывает в T значение 0.f
```

<a id="sym-731852"></a>

## FRigVMFunction_MathColorLerp::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathColor.h, строка 185 · prototype

```
FRigVMFunction_MathColorLerp::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731853"></a>

## FRigVMFunction_MathDoubleConstant::FRigVMFunction_MathDoubleConstant

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 25 · function

```
FRigVMFunction_MathDoubleConstant::FRigVMFunction_MathDoubleConstant()
```

Выполняет присваивание Value из 0.0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–28

```
27 Записывает в Value значение 0.0
```

<a id="sym-731854"></a>

## FRigVMFunction_MathDoubleUnaryOp::FRigVMFunction_MathDoubleUnaryOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 43 · function

```
FRigVMFunction_MathDoubleUnaryOp::FRigVMFunction_MathDoubleUnaryOp()
```

AST · строки 43–46

```
45 Записывает в Value значение Result = 0.0
```

<a id="sym-731855"></a>

## FRigVMFunction_MathDoubleBinaryOp::FRigVMFunction_MathDoubleBinaryOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 65 · function

```
FRigVMFunction_MathDoubleBinaryOp::FRigVMFunction_MathDoubleBinaryOp()
```

AST · строки 65–68

```
67 Записывает в A значение B = Result = 0.0
```

<a id="sym-731856"></a>

## FRigVMFunction_MathDoubleBinaryAggregateOp::FRigVMFunction_MathDoubleBinaryAggregateOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 91 · function

```
FRigVMFunction_MathDoubleBinaryAggregateOp::FRigVMFunction_MathDoubleBinaryAggregateOp()
```

AST · строки 91–94

```
93 Записывает в A значение B = Result = 0.0
```

<a id="sym-731857"></a>

## FRigVMFunction_MathDoubleMake::FRigVMFunction_MathDoubleMake

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 117 · function

```
FRigVMFunction_MathDoubleMake::FRigVMFunction_MathDoubleMake()
```

Выполняет присваивание Value из 0.0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 117–120

```
119 Записывает в Value значение 0.0
```

<a id="sym-731858"></a>

## FRigVMFunction_MathDoubleMake::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 122 · prototype

```
FRigVMFunction_MathDoubleMake::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731859"></a>

## FRigVMFunction_MathDoubleMake::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 128 · prototype

```
FRigVMFunction_MathDoubleMake::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731860"></a>

## FRigVMFunction_MathDoubleConstPi::FRigVMFunction_MathDoubleConstPi

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 140 · function

```
FRigVMFunction_MathDoubleConstPi::FRigVMFunction_MathDoubleConstPi()
```

Выполняет присваивание Value из PI. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 140–143

```
142 Записывает в Value значение PI
```

<a id="sym-731861"></a>

## FRigVMFunction_MathDoubleConstPi::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 145 · prototype

```
FRigVMFunction_MathDoubleConstPi::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731862"></a>

## FRigVMFunction_MathDoubleConstHalfPi::FRigVMFunction_MathDoubleConstHalfPi

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 157 · function

```
FRigVMFunction_MathDoubleConstHalfPi::FRigVMFunction_MathDoubleConstHalfPi()
```

Выполняет присваивание Value из HALF_PI. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 157–160

```
159 Записывает в Value значение HALF_PI
```

<a id="sym-731863"></a>

## FRigVMFunction_MathDoubleConstHalfPi::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 162 · prototype

```
FRigVMFunction_MathDoubleConstHalfPi::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731864"></a>

## FRigVMFunction_MathDoubleConstTwoPi::FRigVMFunction_MathDoubleConstTwoPi

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 174 · function

```
FRigVMFunction_MathDoubleConstTwoPi::FRigVMFunction_MathDoubleConstTwoPi()
```

AST · строки 174–177

```
176 Записывает в Value значение 2.0 * PI
```

<a id="sym-731865"></a>

## FRigVMFunction_MathDoubleConstTwoPi::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 179 · prototype

```
FRigVMFunction_MathDoubleConstTwoPi::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731866"></a>

## FRigVMFunction_MathDoubleConstE::FRigVMFunction_MathDoubleConstE

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 191 · function

```
FRigVMFunction_MathDoubleConstE::FRigVMFunction_MathDoubleConstE()
```

Выполняет присваивание Value из EULERS_NUMBER. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 191–194

```
193 Записывает в Value значение EULERS_NUMBER
```

<a id="sym-731867"></a>

## FRigVMFunction_MathDoubleConstE::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 196 · prototype

```
FRigVMFunction_MathDoubleConstE::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731868"></a>

## FRigVMFunction_MathDoubleAdd::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 208 · prototype

```
FRigVMFunction_MathDoubleAdd::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731869"></a>

## FRigVMFunction_MathDoubleSub::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 220 · prototype

```
FRigVMFunction_MathDoubleSub::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731870"></a>

## FRigVMFunction_MathDoubleMul::FRigVMFunction_MathDoubleMul

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 232 · function

```
FRigVMFunction_MathDoubleMul::FRigVMFunction_MathDoubleMul()
```

AST · строки 232–236

```
234 Записывает в A значение 1.0
235 Записывает в B значение 1.0
```

<a id="sym-731871"></a>

## FRigVMFunction_MathDoubleMul::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 238 · prototype

```
FRigVMFunction_MathDoubleMul::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731872"></a>

## FRigVMFunction_MathDoubleDiv::FRigVMFunction_MathDoubleDiv

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 250 · function

```
FRigVMFunction_MathDoubleDiv::FRigVMFunction_MathDoubleDiv()
```

Выполняет присваивание B из 1.0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 250–253

```
252 Записывает в B значение 1.0
```

<a id="sym-731873"></a>

## FRigVMFunction_MathDoubleDiv::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 255 · prototype

```
FRigVMFunction_MathDoubleDiv::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731874"></a>

## FRigVMFunction_MathDoubleMod::FRigVMFunction_MathDoubleMod

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 267 · function

```
FRigVMFunction_MathDoubleMod::FRigVMFunction_MathDoubleMod()
```

AST · строки 267–271

```
269 Записывает в A значение 0.0
270 Записывает в B значение 1.0
```

<a id="sym-731875"></a>

## FRigVMFunction_MathDoubleMod::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 273 · prototype

```
FRigVMFunction_MathDoubleMod::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731876"></a>

## FRigVMFunction_MathDoubleMin::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 285 · prototype

```
FRigVMFunction_MathDoubleMin::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731877"></a>

## FRigVMFunction_MathDoubleMax::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 297 · prototype

```
FRigVMFunction_MathDoubleMax::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731878"></a>

## FRigVMFunction_MathDoublePow::FRigVMFunction_MathDoublePow

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 309 · function

```
FRigVMFunction_MathDoublePow::FRigVMFunction_MathDoublePow()
```

AST · строки 309–313

```
311 Записывает в A значение 1.0
312 Записывает в B значение 1.0
```

<a id="sym-731879"></a>

## FRigVMFunction_MathDoublePow::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 315 · prototype

```
FRigVMFunction_MathDoublePow::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731880"></a>

## FRigVMFunction_MathDoubleSqrt::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 327 · prototype

```
FRigVMFunction_MathDoubleSqrt::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731881"></a>

## FRigVMFunction_MathDoubleNegate::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 339 · prototype

```
FRigVMFunction_MathDoubleNegate::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731882"></a>

## FRigVMFunction_MathDoubleAbs::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 351 · prototype

```
FRigVMFunction_MathDoubleAbs::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731883"></a>

## FRigVMFunction_MathDoubleOneMinus::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 364 · prototype

```
FRigVMFunction_MathDoubleOneMinus::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731884"></a>

## FRigVMFunction_MathDoubleFloor::FRigVMFunction_MathDoubleFloor

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 376 · function

```
FRigVMFunction_MathDoubleFloor::FRigVMFunction_MathDoubleFloor()
```

AST · строки 376–380

```
378 Записывает в Value значение Result = 0.0
379 Записывает в Int значение 0
```

<a id="sym-731885"></a>

## FRigVMFunction_MathDoubleFloor::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 382 · prototype

```
FRigVMFunction_MathDoubleFloor::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731886"></a>

## FRigVMFunction_MathDoubleCeil::FRigVMFunction_MathDoubleCeil

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 406 · function

```
FRigVMFunction_MathDoubleCeil::FRigVMFunction_MathDoubleCeil()
```

AST · строки 406–410

```
408 Записывает в Value значение Result = 0.0
409 Записывает в Int значение 0
```

<a id="sym-731887"></a>

## FRigVMFunction_MathDoubleCeil::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 412 · prototype

```
FRigVMFunction_MathDoubleCeil::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731888"></a>

## FRigVMFunction_MathDoubleRound::FRigVMFunction_MathDoubleRound

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 436 · function

```
FRigVMFunction_MathDoubleRound::FRigVMFunction_MathDoubleRound()
```

AST · строки 436–440

```
438 Записывает в Value значение Result = 0.0
439 Записывает в Int значение 0
```

<a id="sym-731889"></a>

## FRigVMFunction_MathDoubleRound::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 442 · prototype

```
FRigVMFunction_MathDoubleRound::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731890"></a>

## FRigVMFunction_MathDoubleToInt::FRigVMFunction_MathDoubleToInt

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 466 · function

```
FRigVMFunction_MathDoubleToInt::FRigVMFunction_MathDoubleToInt()
```

AST · строки 466–470

```
468 Записывает в Value значение 0.0
469 Записывает в Result значение 0
```

<a id="sym-731891"></a>

## FRigVMFunction_MathDoubleToInt::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 472 · prototype

```
FRigVMFunction_MathDoubleToInt::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731892"></a>

## FRigVMFunction_MathDoubleToFloat::FRigVMFunction_MathDoubleToFloat

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 492 · function

```
FRigVMFunction_MathDoubleToFloat::FRigVMFunction_MathDoubleToFloat()
```

AST · строки 492–496

```
494 Записывает в Value значение 0.0
495 Записывает в Result значение 0.f
```

<a id="sym-731893"></a>

## FRigVMFunction_MathDoubleToFloat::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 498 · prototype

```
FRigVMFunction_MathDoubleToFloat::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731894"></a>

## FRigVMFunction_MathDoubleSign::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 518 · prototype

```
FRigVMFunction_MathDoubleSign::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731895"></a>

## FRigVMFunction_MathDoubleClamp::FRigVMFunction_MathDoubleClamp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 530 · function

```
FRigVMFunction_MathDoubleClamp::FRigVMFunction_MathDoubleClamp()
```

AST · строки 530–533

```
532 Записывает в Value значение Minimum = Maximum = Result = 0.0
```

<a id="sym-731896"></a>

## FRigVMFunction_MathDoubleClamp::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 535 · prototype

```
FRigVMFunction_MathDoubleClamp::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731897"></a>

## FRigVMFunction_MathDoubleWrap::FRigVMFunction_MathDoubleWrap

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 564 · function

```
FRigVMFunction_MathDoubleWrap::FRigVMFunction_MathDoubleWrap()
```

AST · строки 564–569

```
566 Записывает в Value значение Result = 0.0
567 Записывает в Minimum значение -1.0
568 Записывает в Maximum значение 1.0
```

<a id="sym-731898"></a>

## FRigVMFunction_MathDoubleWrap::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 571 · prototype

```
FRigVMFunction_MathDoubleWrap::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731899"></a>

## FRigVMFunction_MathDoubleLerp::FRigVMFunction_MathDoubleLerp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 599 · function

```
FRigVMFunction_MathDoubleLerp::FRigVMFunction_MathDoubleLerp()
```

AST · строки 599–603

```
601 Записывает в A значение B = T = Result = 0.0
602 Записывает в B значение 1.0
```

<a id="sym-731900"></a>

## FRigVMFunction_MathDoubleLerp::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 605 · prototype

```
FRigVMFunction_MathDoubleLerp::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731901"></a>

## FRigVMFunction_MathDoubleRemap::FRigVMFunction_MathDoubleRemap

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 633 · function

```
FRigVMFunction_MathDoubleRemap::FRigVMFunction_MathDoubleRemap()
```

AST · строки 633–638

```
635 Записывает в Value значение SourceMinimum = TargetMinimum = Result = 0.0
636 Записывает в SourceMaximum значение TargetMaximum = 1.0
637 Записывает в bClamp значение false
```

<a id="sym-731902"></a>

## FRigVMFunction_MathDoubleRemap::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 640 · prototype

```
FRigVMFunction_MathDoubleRemap::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731903"></a>

## FRigVMFunction_MathDoubleEquals::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 679 · prototype

```
FRigVMFunction_MathDoubleEquals::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731904"></a>

## FRigVMFunction_MathDoubleEquals::FRigVMFunction_MathDoubleEquals

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 682 · function

```
FRigVMFunction_MathDoubleEquals::FRigVMFunction_MathDoubleEquals()
```

AST · строки 682–686

```
684 Записывает в A значение B = 0.0
685 Записывает в Result значение true
```

<a id="sym-731905"></a>

## FRigVMFunction_MathDoubleEquals::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 697 · prototype

```
FRigVMFunction_MathDoubleEquals::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731906"></a>

## FRigVMFunction_MathDoubleNotEquals::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 708 · prototype

```
FRigVMFunction_MathDoubleNotEquals::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731907"></a>

## FRigVMFunction_MathDoubleNotEquals::FRigVMFunction_MathDoubleNotEquals

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 711 · function

```
FRigVMFunction_MathDoubleNotEquals::FRigVMFunction_MathDoubleNotEquals()
```

AST · строки 711–715

```
713 Записывает в A значение B = 0.0
714 Записывает в Result значение false
```

<a id="sym-731908"></a>

## FRigVMFunction_MathDoubleNotEquals::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 726 · prototype

```
FRigVMFunction_MathDoubleNotEquals::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731909"></a>

## FRigVMFunction_MathDoubleGreater::FRigVMFunction_MathDoubleGreater

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 738 · function

```
FRigVMFunction_MathDoubleGreater::FRigVMFunction_MathDoubleGreater()
```

AST · строки 738–742

```
740 Записывает в A значение B = 0.0
741 Записывает в Result значение false
```

<a id="sym-731910"></a>

## FRigVMFunction_MathDoubleGreater::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 744 · prototype

```
FRigVMFunction_MathDoubleGreater::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731911"></a>

## FRigVMFunction_MathDoubleLess::FRigVMFunction_MathDoubleLess

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 768 · function

```
FRigVMFunction_MathDoubleLess::FRigVMFunction_MathDoubleLess()
```

AST · строки 768–772

```
770 Записывает в A значение B = 0.0
771 Записывает в Result значение false
```

<a id="sym-731912"></a>

## FRigVMFunction_MathDoubleLess::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 774 · prototype

```
FRigVMFunction_MathDoubleLess::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731913"></a>

## FRigVMFunction_MathDoubleGreaterEqual::FRigVMFunction_MathDoubleGreaterEqual

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 798 · function

```
FRigVMFunction_MathDoubleGreaterEqual::FRigVMFunction_MathDoubleGreaterEqual()
```

AST · строки 798–802

```
800 Записывает в A значение B = 0.0
801 Записывает в Result значение true
```

<a id="sym-731914"></a>

## FRigVMFunction_MathDoubleGreaterEqual::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 804 · prototype

```
FRigVMFunction_MathDoubleGreaterEqual::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731915"></a>

## FRigVMFunction_MathDoubleLessEqual::FRigVMFunction_MathDoubleLessEqual

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 828 · function

```
FRigVMFunction_MathDoubleLessEqual::FRigVMFunction_MathDoubleLessEqual()
```

AST · строки 828–832

```
830 Записывает в A значение B = 0.0
831 Записывает в Result значение true
```

<a id="sym-731916"></a>

## FRigVMFunction_MathDoubleLessEqual::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 834 · prototype

```
FRigVMFunction_MathDoubleLessEqual::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731917"></a>

## FRigVMFunction_MathDoubleIsNearlyZero::FRigVMFunction_MathDoubleIsNearlyZero

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 858 · function

```
FRigVMFunction_MathDoubleIsNearlyZero::FRigVMFunction_MathDoubleIsNearlyZero()
```

AST · строки 858–862

```
860 Записывает в Value значение Tolerance = 0.0
861 Записывает в Result значение true
```

<a id="sym-731918"></a>

## FRigVMFunction_MathDoubleIsNearlyZero::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 864 · prototype

```
FRigVMFunction_MathDoubleIsNearlyZero::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731919"></a>

## FRigVMFunction_MathDoubleIsNearlyEqual::FRigVMFunction_MathDoubleIsNearlyEqual

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 888 · function

```
FRigVMFunction_MathDoubleIsNearlyEqual::FRigVMFunction_MathDoubleIsNearlyEqual()
```

AST · строки 888–892

```
890 Записывает в A значение B = Tolerance = 0.0
891 Записывает в Result значение true
```

<a id="sym-731920"></a>

## FRigVMFunction_MathDoubleIsNearlyEqual::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 894 · prototype

```
FRigVMFunction_MathDoubleIsNearlyEqual::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731921"></a>

## FRigVMFunction_MathDoubleDeg::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 922 · prototype

```
FRigVMFunction_MathDoubleDeg::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731922"></a>

## FRigVMFunction_MathDoubleRad::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 934 · prototype

```
FRigVMFunction_MathDoubleRad::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731923"></a>

## FRigVMFunction_MathDoubleSin::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 946 · prototype

```
FRigVMFunction_MathDoubleSin::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731924"></a>

## FRigVMFunction_MathDoubleCos::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 958 · prototype

```
FRigVMFunction_MathDoubleCos::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731925"></a>

## FRigVMFunction_MathDoubleTan::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 970 · prototype

```
FRigVMFunction_MathDoubleTan::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731926"></a>

## FRigVMFunction_MathDoubleAsin::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 982 · prototype

```
FRigVMFunction_MathDoubleAsin::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731927"></a>

## FRigVMFunction_MathDoubleAcos::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 994 · prototype

```
FRigVMFunction_MathDoubleAcos::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731928"></a>

## FRigVMFunction_MathDoubleAtan::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 1006 · prototype

```
FRigVMFunction_MathDoubleAtan::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731929"></a>

## FRigVMFunction_MathDoubleAtan2::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 1018 · prototype

```
FRigVMFunction_MathDoubleAtan2::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731930"></a>

## FRigVMFunction_MathDoubleLawOfCosine::FRigVMFunction_MathDoubleLawOfCosine

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 1030 · function

```
FRigVMFunction_MathDoubleLawOfCosine::FRigVMFunction_MathDoubleLawOfCosine()
```

AST · строки 1030–1034

```
1032 Записывает в A значение B = C = AlphaAngle = BetaAngle = GammaAngle = 0.0
1033 Записывает в bValid значение false
```

<a id="sym-731931"></a>

## FRigVMFunction_MathDoubleLawOfCosine::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 1036 · prototype

```
FRigVMFunction_MathDoubleLawOfCosine::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731932"></a>

## FRigVMFunction_MathDoubleExponential::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 1076 · prototype

```
FRigVMFunction_MathDoubleExponential::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731933"></a>

## FRigVMFunction_MathDoubleArraySum::FRigVMFunction_MathDoubleArraySum

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 1088 · function

```
FRigVMFunction_MathDoubleArraySum::FRigVMFunction_MathDoubleArraySum()
```

Выполняет присваивание Sum из 0.0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1088–1091

```
1090 Записывает в Sum значение 0.0
```

<a id="sym-731934"></a>

## FRigVMFunction_MathDoubleArraySum::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 1094 · prototype

```
FRigVMFunction_MathDoubleArraySum::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

Комментарий исходника

```
Execute logic for this rig unit
```

<a id="sym-731935"></a>

## FRigVMFunction_MathDoubleArrayAverage::FRigVMFunction_MathDoubleArrayAverage

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 1114 · function

```
FRigVMFunction_MathDoubleArrayAverage::FRigVMFunction_MathDoubleArrayAverage()
```

Выполняет присваивание Average из 0.0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1114–1117

```
1116 Записывает в Average значение 0.0
```

<a id="sym-731936"></a>

## FRigVMFunction_MathDoubleArrayAverage::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathDouble.h, строка 1120 · prototype

```
FRigVMFunction_MathDoubleArrayAverage::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

Комментарий исходника

```
Execute logic for this rig unit
```

<a id="sym-731937"></a>

## FRigVMFunction_MathFloatConstant::FRigVMFunction_MathFloatConstant

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 27 · function

```
FRigVMFunction_MathFloatConstant::FRigVMFunction_MathFloatConstant()
```

AST · строки 27–30

```
29 Записывает в Value значение 0.f
```

<a id="sym-731938"></a>

## FRigVMFunction_MathFloatUnaryOp::FRigVMFunction_MathFloatUnaryOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 45 · function

```
FRigVMFunction_MathFloatUnaryOp::FRigVMFunction_MathFloatUnaryOp()
```

AST · строки 45–48

```
47 Записывает в Value значение Result = 0.f
```

<a id="sym-731939"></a>

## FRigVMFunction_MathFloatBinaryOp::FRigVMFunction_MathFloatBinaryOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 67 · function

```
FRigVMFunction_MathFloatBinaryOp::FRigVMFunction_MathFloatBinaryOp()
```

AST · строки 67–70

```
69 Записывает в A значение B = Result = 0.f
```

<a id="sym-731940"></a>

## FRigVMFunction_MathFloatBinaryAggregateOp::FRigVMFunction_MathFloatBinaryAggregateOp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 93 · function

```
FRigVMFunction_MathFloatBinaryAggregateOp::FRigVMFunction_MathFloatBinaryAggregateOp()
```

AST · строки 93–96

```
95 Записывает в A значение B = Result = 0.f
```

<a id="sym-731941"></a>

## FRigVMFunction_MathFloatMake::FRigVMFunction_MathFloatMake

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 119 · function

```
FRigVMFunction_MathFloatMake::FRigVMFunction_MathFloatMake()
```

AST · строки 119–122

```
121 Записывает в Value значение 0.f
```

<a id="sym-731942"></a>

## FRigVMFunction_MathFloatMake::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 124 · prototype

```
FRigVMFunction_MathFloatMake::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731943"></a>

## FRigVMFunction_MathFloatMake::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 130 · prototype

```
FRigVMFunction_MathFloatMake::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731944"></a>

## FRigVMFunction_MathFloatConstPi::FRigVMFunction_MathFloatConstPi

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 142 · function

```
FRigVMFunction_MathFloatConstPi::FRigVMFunction_MathFloatConstPi()
```

Выполняет присваивание Value из PI. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 142–145

```
144 Записывает в Value значение PI
```

<a id="sym-731945"></a>

## FRigVMFunction_MathFloatConstPi::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 147 · prototype

```
FRigVMFunction_MathFloatConstPi::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731946"></a>

## FRigVMFunction_MathFloatConstHalfPi::FRigVMFunction_MathFloatConstHalfPi

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 159 · function

```
FRigVMFunction_MathFloatConstHalfPi::FRigVMFunction_MathFloatConstHalfPi()
```

Выполняет присваивание Value из HALF_PI. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 159–162

```
161 Записывает в Value значение HALF_PI
```

<a id="sym-731947"></a>

## FRigVMFunction_MathFloatConstHalfPi::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 164 · prototype

```
FRigVMFunction_MathFloatConstHalfPi::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731948"></a>

## FRigVMFunction_MathFloatConstTwoPi::FRigVMFunction_MathFloatConstTwoPi

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 176 · function

```
FRigVMFunction_MathFloatConstTwoPi::FRigVMFunction_MathFloatConstTwoPi()
```

AST · строки 176–179

```
178 Записывает в Value значение PI * 2.f
```

<a id="sym-731949"></a>

## FRigVMFunction_MathFloatConstTwoPi::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 181 · prototype

```
FRigVMFunction_MathFloatConstTwoPi::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731950"></a>

## FRigVMFunction_MathFloatConstE::FRigVMFunction_MathFloatConstE

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 193 · function

```
FRigVMFunction_MathFloatConstE::FRigVMFunction_MathFloatConstE()
```

Выполняет присваивание Value из EULERS_NUMBER. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 193–196

```
195 Записывает в Value значение EULERS_NUMBER
```

<a id="sym-731951"></a>

## FRigVMFunction_MathFloatConstE::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 198 · prototype

```
FRigVMFunction_MathFloatConstE::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731952"></a>

## FRigVMFunction_MathFloatAdd::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 210 · prototype

```
FRigVMFunction_MathFloatAdd::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731953"></a>

## FRigVMFunction_MathFloatSub::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 222 · prototype

```
FRigVMFunction_MathFloatSub::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731954"></a>

## FRigVMFunction_MathFloatMul::FRigVMFunction_MathFloatMul

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 234 · function

```
FRigVMFunction_MathFloatMul::FRigVMFunction_MathFloatMul()
```

AST · строки 234–238

```
236 Записывает в A значение 1.f
237 Записывает в B значение 1.f
```

<a id="sym-731955"></a>

## FRigVMFunction_MathFloatMul::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 240 · prototype

```
FRigVMFunction_MathFloatMul::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731956"></a>

## FRigVMFunction_MathFloatDiv::FRigVMFunction_MathFloatDiv

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 252 · function

```
FRigVMFunction_MathFloatDiv::FRigVMFunction_MathFloatDiv()
```

AST · строки 252–255

```
254 Записывает в B значение 1.f
```

<a id="sym-731957"></a>

## FRigVMFunction_MathFloatDiv::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 257 · prototype

```
FRigVMFunction_MathFloatDiv::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731958"></a>

## FRigVMFunction_MathFloatMod::FRigVMFunction_MathFloatMod

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 269 · function

```
FRigVMFunction_MathFloatMod::FRigVMFunction_MathFloatMod()
```

AST · строки 269–273

```
271 Записывает в A значение 0.f
272 Записывает в B значение 1.f
```

<a id="sym-731959"></a>

## FRigVMFunction_MathFloatMod::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 275 · prototype

```
FRigVMFunction_MathFloatMod::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731960"></a>

## FRigVMFunction_MathFloatMin::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 287 · prototype

```
FRigVMFunction_MathFloatMin::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731961"></a>

## FRigVMFunction_MathFloatMax::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 299 · prototype

```
FRigVMFunction_MathFloatMax::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731962"></a>

## FRigVMFunction_MathFloatPow::FRigVMFunction_MathFloatPow

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 311 · function

```
FRigVMFunction_MathFloatPow::FRigVMFunction_MathFloatPow()
```

AST · строки 311–315

```
313 Записывает в A значение 1.f
314 Записывает в B значение 1.f
```

<a id="sym-731963"></a>

## FRigVMFunction_MathFloatPow::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 317 · prototype

```
FRigVMFunction_MathFloatPow::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731964"></a>

## FRigVMFunction_MathFloatSqrt::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 329 · prototype

```
FRigVMFunction_MathFloatSqrt::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731965"></a>

## FRigVMFunction_MathFloatNegate::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 341 · prototype

```
FRigVMFunction_MathFloatNegate::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731966"></a>

## FRigVMFunction_MathFloatAbs::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 353 · prototype

```
FRigVMFunction_MathFloatAbs::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731967"></a>

## FRigVMFunction_MathFloatOneMinus::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 366 · prototype

```
FRigVMFunction_MathFloatOneMinus::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731968"></a>

## FRigVMFunction_MathFloatFloor::FRigVMFunction_MathFloatFloor

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 378 · function

```
FRigVMFunction_MathFloatFloor::FRigVMFunction_MathFloatFloor()
```

AST · строки 378–382

```
380 Записывает в Value значение Result = 0.f
381 Записывает в Int значение 0
```

<a id="sym-731969"></a>

## FRigVMFunction_MathFloatFloor::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 384 · prototype

```
FRigVMFunction_MathFloatFloor::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731970"></a>

## FRigVMFunction_MathFloatCeil::FRigVMFunction_MathFloatCeil

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 408 · function

```
FRigVMFunction_MathFloatCeil::FRigVMFunction_MathFloatCeil()
```

AST · строки 408–412

```
410 Записывает в Value значение Result = 0.f
411 Записывает в Int значение 0
```

<a id="sym-731971"></a>

## FRigVMFunction_MathFloatCeil::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 414 · prototype

```
FRigVMFunction_MathFloatCeil::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731972"></a>

## FRigVMFunction_MathFloatRound::FRigVMFunction_MathFloatRound

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 438 · function

```
FRigVMFunction_MathFloatRound::FRigVMFunction_MathFloatRound()
```

AST · строки 438–442

```
440 Записывает в Value значение Result = 0.f
441 Записывает в Int значение 0
```

<a id="sym-731973"></a>

## FRigVMFunction_MathFloatRound::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 444 · prototype

```
FRigVMFunction_MathFloatRound::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731974"></a>

## FRigVMFunction_MathFloatToInt::FRigVMFunction_MathFloatToInt

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 468 · function

```
FRigVMFunction_MathFloatToInt::FRigVMFunction_MathFloatToInt()
```

AST · строки 468–472

```
470 Записывает в Value значение 0.f
471 Записывает в Result значение 0
```

<a id="sym-731975"></a>

## FRigVMFunction_MathFloatToInt::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 474 · prototype

```
FRigVMFunction_MathFloatToInt::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731976"></a>

## FRigVMFunction_MathFloatToDouble::FRigVMFunction_MathFloatToDouble

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 494 · function

```
FRigVMFunction_MathFloatToDouble::FRigVMFunction_MathFloatToDouble()
```

AST · строки 494–498

```
496 Записывает в Value значение 0.f
497 Записывает в Result значение 0.0
```

<a id="sym-731977"></a>

## FRigVMFunction_MathFloatToDouble::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 500 · prototype

```
FRigVMFunction_MathFloatToDouble::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731978"></a>

## FRigVMFunction_MathFloatSign::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 520 · prototype

```
FRigVMFunction_MathFloatSign::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731979"></a>

## FRigVMFunction_MathFloatClamp::FRigVMFunction_MathFloatClamp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 532 · function

```
FRigVMFunction_MathFloatClamp::FRigVMFunction_MathFloatClamp()
```

AST · строки 532–535

```
534 Записывает в Value значение Minimum = Maximum = Result = 0.f
```

<a id="sym-731980"></a>

## FRigVMFunction_MathFloatClamp::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 537 · prototype

```
FRigVMFunction_MathFloatClamp::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731981"></a>

## FRigVMFunction_MathFloatWrap::FRigVMFunction_MathFloatWrap

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 566 · function

```
FRigVMFunction_MathFloatWrap::FRigVMFunction_MathFloatWrap()
```

AST · строки 566–571

```
568 Записывает в Value значение Result = 0.0f
569 Записывает в Minimum значение -1.0f
570 Записывает в Maximum значение 1.0f
```

<a id="sym-731982"></a>

## FRigVMFunction_MathFloatWrap::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 573 · prototype

```
FRigVMFunction_MathFloatWrap::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731983"></a>

## FRigVMFunction_MathFloatLerp::FRigVMFunction_MathFloatLerp

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 601 · function

```
FRigVMFunction_MathFloatLerp::FRigVMFunction_MathFloatLerp()
```

AST · строки 601–605

```
603 Записывает в A значение B = T = Result = 0.f
604 Записывает в B значение 1.f
```

<a id="sym-731984"></a>

## FRigVMFunction_MathFloatLerp::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 607 · prototype

```
FRigVMFunction_MathFloatLerp::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731985"></a>

## FRigVMFunction_MathFloatRemap::FRigVMFunction_MathFloatRemap

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 635 · function

```
FRigVMFunction_MathFloatRemap::FRigVMFunction_MathFloatRemap()
```

AST · строки 635–640

```
637 Записывает в Value значение SourceMinimum = TargetMinimum = Result = 0.f
638 Записывает в SourceMaximum значение TargetMaximum = 1.f
639 Записывает в bClamp значение false
```

<a id="sym-731986"></a>

## FRigVMFunction_MathFloatRemap::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 642 · prototype

```
FRigVMFunction_MathFloatRemap::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731987"></a>

## FRigVMFunction_MathFloatEquals::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 681 · prototype

```
FRigVMFunction_MathFloatEquals::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731988"></a>

## FRigVMFunction_MathFloatEquals::FRigVMFunction_MathFloatEquals

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 684 · function

```
FRigVMFunction_MathFloatEquals::FRigVMFunction_MathFloatEquals()
```

AST · строки 684–688

```
686 Записывает в A значение B = 0.f
687 Записывает в Result значение true
```

<a id="sym-731989"></a>

## FRigVMFunction_MathFloatEquals::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 699 · prototype

```
FRigVMFunction_MathFloatEquals::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731990"></a>

## FRigVMFunction_MathFloatNotEquals::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 710 · prototype

```
FRigVMFunction_MathFloatNotEquals::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731991"></a>

## FRigVMFunction_MathFloatNotEquals::FRigVMFunction_MathFloatNotEquals

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 713 · function

```
FRigVMFunction_MathFloatNotEquals::FRigVMFunction_MathFloatNotEquals()
```

AST · строки 713–717

```
715 Записывает в A значение B = 0.f
716 Записывает в Result значение false
```

<a id="sym-731992"></a>

## FRigVMFunction_MathFloatNotEquals::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 728 · prototype

```
FRigVMFunction_MathFloatNotEquals::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731993"></a>

## FRigVMFunction_MathFloatGreater::FRigVMFunction_MathFloatGreater

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 740 · function

```
FRigVMFunction_MathFloatGreater::FRigVMFunction_MathFloatGreater()
```

AST · строки 740–744

```
742 Записывает в A значение B = 0.f
743 Записывает в Result значение false
```

<a id="sym-731994"></a>

## FRigVMFunction_MathFloatGreater::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 746 · prototype

```
FRigVMFunction_MathFloatGreater::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731995"></a>

## FRigVMFunction_MathFloatLess::FRigVMFunction_MathFloatLess

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 770 · function

```
FRigVMFunction_MathFloatLess::FRigVMFunction_MathFloatLess()
```

AST · строки 770–774

```
772 Записывает в A значение B = 0.f
773 Записывает в Result значение false
```

<a id="sym-731996"></a>

## FRigVMFunction_MathFloatLess::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 776 · prototype

```
FRigVMFunction_MathFloatLess::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731997"></a>

## FRigVMFunction_MathFloatGreaterEqual::FRigVMFunction_MathFloatGreaterEqual

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 800 · function

```
FRigVMFunction_MathFloatGreaterEqual::FRigVMFunction_MathFloatGreaterEqual()
```

AST · строки 800–804

```
802 Записывает в A значение B = 0.f
803 Записывает в Result значение true
```

<a id="sym-731998"></a>

## FRigVMFunction_MathFloatGreaterEqual::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 806 · prototype

```
FRigVMFunction_MathFloatGreaterEqual::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-731999"></a>

## FRigVMFunction_MathFloatLessEqual::FRigVMFunction_MathFloatLessEqual

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 830 · function

```
FRigVMFunction_MathFloatLessEqual::FRigVMFunction_MathFloatLessEqual()
```

AST · строки 830–834

```
832 Записывает в A значение B = 0.f
833 Записывает в Result значение true
```

<a id="sym-732000"></a>

## FRigVMFunction_MathFloatLessEqual::RIGVM_METHOD

Plugins/Runtime/RigVM/Source/RigVM/Public/RigVMFunctions/Math/RigVMFunction_MathFloat.h, строка 836 · prototype

```
FRigVMFunction_MathFloatLessEqual::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

