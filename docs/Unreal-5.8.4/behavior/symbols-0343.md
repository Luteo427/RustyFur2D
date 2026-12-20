# Записи 342001–343000

[По модулям](README.md) · [Предыдущий том](symbols-0342.md) · [Следующий том](symbols-0344.md)

<a id="sym-342001"></a>

## UE::UAF::UncookedOnly::DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 114 · prototype

```
UE::UAF::UncookedOnly::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnEditorDataModified,UUAFRigVMAssetEditorData *,EAnimNextEditorDataNotifType,UObject *)
```

Явное объявление · строки 114–114

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEditorDataModified,UUAFRigVMAssetEditorData *,EAnimNextEditorDataNotifType,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-342002"></a>

## UE::UAF::UncookedOnly::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 117 · prototype

```
UE::UAF::UncookedOnly::DECLARE_MULTICAST_DELEGATE_OneParam(FOnInteractionBracketFinished,UUAFRigVMAssetEditorData *)
```

Явное объявление · строки 117–117

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnInteractionBracketFinished,UUAFRigVMAssetEditorData *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-342003"></a>

## UUAFRigVMAssetLibrary::FindEntry

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 129 · prototype

```
UUAFRigVMAssetEntry * UUAFRigVMAssetLibrary::FindEntry(UUAFRigVMAsset * InAsset,FName InName)
```

[Разбор связанной реализации](symbols-0343.md#sym-342479)

Комментарий исходника

```
Finds an entry in an AnimNext asset
```

<a id="sym-342004"></a>

## UUAFRigVMAssetLibrary::RemoveEntry

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 133 · prototype

```
bool UUAFRigVMAssetLibrary::RemoveEntry(UUAFRigVMAsset * InAsset,UUAFRigVMAssetEntry * InEntry,bool bSetupUndoRedo=true,bool bPrintPythonCommand=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342487)

Комментарий исходника

```
Removes an entry from an UAF asset
```

<a id="sym-342005"></a>

## UUAFRigVMAssetLibrary::RemoveEntries

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 137 · prototype

```
bool UUAFRigVMAssetLibrary::RemoveEntries(UUAFRigVMAsset * InAsset,const TArray<UUAFRigVMAssetEntry * > & InEntries,bool bSetupUndoRedo=true,bool bPrintPythonCommand=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342489)

Комментарий исходника

```
Removes multiple entries from an UAF asset
```

<a id="sym-342006"></a>

## UUAFRigVMAssetLibrary::RemoveAllEntries

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 141 · prototype

```
bool UUAFRigVMAssetLibrary::RemoveAllEntries(UUAFRigVMAsset * InAsset,bool bSetupUndoRedo=true,bool bPrintPythonCommand=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342491)

Комментарий исходника

```
Removes all entries from an UAF asset
```

<a id="sym-342007"></a>

## UUAFRigVMAssetLibrary::AddVariable

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 145 · prototype

```
UAnimNextVariableEntry * UUAFRigVMAssetLibrary::AddVariable(UUAFRigVMAsset * InAsset,FName InName,EPropertyBagPropertyType InValueType,EPropertyBagContainerType InContainerType=EPropertyBagContainerType::None,const UObject * InValueTypeObject=nullptr,const FString & InDefaultValue=TEXT (""),bool bSetupUndoRedo=true,bool bPrintPythonCommand=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342502)

Комментарий исходника

```
Adds a parameter to an UAF asset
```

<a id="sym-342008"></a>

## UUAFRigVMAssetLibrary::AddEventGraph

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 149 · prototype

```
UAnimNextEventGraphEntry * UUAFRigVMAssetLibrary::AddEventGraph(UUAFRigVMAsset * InAsset,FName InName,UScriptStruct * InEventStruct,bool bSetupUndoRedo=true,bool bPrintPythonCommand=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342505)

Комментарий исходника

```
Adds an event graph to an UAF asset
```

<a id="sym-342009"></a>

## UUAFRigVMAssetLibrary::AddSharedVariables

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 153 · prototype

```
UUAFSharedVariablesEntry * UUAFRigVMAssetLibrary::AddSharedVariables(UUAFRigVMAsset * InAsset,UUAFSharedVariables * InSharedVariables,bool bSetupUndoRedo=true,bool bPrintPythonCommand=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342508)

Комментарий исходника

```
Adds shared variables to an UAF asset
```

<a id="sym-342010"></a>

## UUAFRigVMAssetLibrary::AddSharedVariablesStruct

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 157 · prototype

```
UUAFSharedVariablesEntry * UUAFRigVMAssetLibrary::AddSharedVariablesStruct(UUAFRigVMAsset * InAsset,UScriptStruct * InStruct,bool bSetupUndoRedo=true,bool bPrintPythonCommand=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342511)

Комментарий исходника

```
Adds shared variables struct to an UAF asset
```

<a id="sym-342011"></a>

## UUAFRigVMAssetLibrary::AddFunction

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 161 · prototype

```
URigVMLibraryNode * UUAFRigVMAssetLibrary::AddFunction(UUAFRigVMAsset * InAsset,FName InFunctionName,bool bInMutable,bool bSetupUndoRedo=true,bool bPrintPythonCommand=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342516)

Комментарий исходника

```
Adds a function to an UAF asset
```

<a id="sym-342012"></a>

## UUAFRigVMAssetLibrary::AddCategory

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 165 · prototype

```
bool UUAFRigVMAssetLibrary::AddCategory(UUAFRigVMAsset * InAsset,const FString & CategoryName,bool bSetupUndoRedo=true,bool bPrintPythonCommand=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342517)

Комментарий исходника

```
Adds a category to an UAF asset
```

<a id="sym-342013"></a>

## UUAFRigVMAssetLibrary::RenameCategory

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 169 · prototype

```
bool UUAFRigVMAssetLibrary::RenameCategory(UUAFRigVMAsset * InAsset,const FString & CategoryName,const FString & NewCategoryName,bool bSetupUndoRedo=true,bool bPrintPythonCommand=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342518)

Комментарий исходника

```
Renames a category within an UAF asset
```

<a id="sym-342014"></a>

## UUAFRigVMAssetLibrary::RemoveCategory

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 173 · prototype

```
bool UUAFRigVMAssetLibrary::RemoveCategory(UUAFRigVMAsset * InAsset,const FString & CategoryName,bool bSetupUndoRedo=true,bool bPrintPythonCommand=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342519)

Комментарий исходника

```
Removes a category from within an UAF asset
```

<a id="sym-342015"></a>

## UUAFRigVMAssetLibrary::RenameVariable

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 177 · prototype

```
bool UUAFRigVMAssetLibrary::RenameVariable(UUAFRigVMAsset * InAsset,FName InVariableName,FName InNewName,bool bSetupUndoRedo=true,bool bPrintPythonCommand=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342520)

Комментарий исходника

```
Renames a variable in an UAF asset, updating all references across the project
```

<a id="sym-342016"></a>

## UUAFRigVMAssetEditorData::AddVariable

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 188 · prototype

```
UE_API UAnimNextVariableEntry * UUAFRigVMAssetEditorData::AddVariable(FName InName,FAnimNextParamType InType,const FString & InDefaultValue=TEXT (""),bool bSetupUndoRedo=true,bool bPrintPythonCommand=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342503)

Комментарий исходника

```
Adds a parameter to this asset
```

<a id="sym-342017"></a>

## UUAFRigVMAssetEditorData::AddEventGraph

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 191 · prototype

```
UE_API UAnimNextEventGraphEntry * UUAFRigVMAssetEditorData::AddEventGraph(FName InName,UScriptStruct * InEventStruct,bool bSetupUndoRedo=true,bool bPrintPythonCommand=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342506)

Комментарий исходника

```
Adds an event graph to this asset
```

<a id="sym-342018"></a>

## UUAFRigVMAssetEditorData::AddSharedVariables

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 194 · prototype

```
UE_API UUAFSharedVariablesEntry * UUAFRigVMAssetEditorData::AddSharedVariables(const UUAFSharedVariables * InSharedVariables,bool bSetupUndoRedo=true,bool bPrintPythonCommand=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342509)

Комментарий исходника

```
Adds shared variables to this asset
```

<a id="sym-342019"></a>

## UUAFRigVMAssetEditorData::AddSharedVariablesStruct

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 197 · prototype

```
UE_API UUAFSharedVariablesEntry * UUAFRigVMAssetEditorData::AddSharedVariablesStruct(const UScriptStruct * InStruct,bool bSetupUndoRedo=true,bool bPrintPythonCommand=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342512)

Комментарий исходника

```
Adds shared variables struct to this asset
```

<a id="sym-342020"></a>

## UUAFRigVMAssetEditorData::AddSharedVariablesRigVMAsset

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 200 · prototype

```
UE_API UUAFSharedVariablesEntry * UUAFRigVMAssetEditorData::AddSharedVariablesRigVMAsset(const IRigVMRuntimeAssetInterface * InRigVMAsset,bool bSetupUndoRedo=true,bool bPrintPythonCommand=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342514)

Комментарий исходника

```
Adds shared variables from IRigVMRuntimeAssetInterfaces to this asset
```

<a id="sym-342021"></a>

## UUAFRigVMAssetEditorData::AddFunction

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 203 · prototype

```
UE_API URigVMLibraryNode * UUAFRigVMAssetEditorData::AddFunction(FName InFunctionName,bool bInMutable,bool bInSetupUndoRedo=true,bool bPrintPythonCommand=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342521)

Комментарий исходника

```
Adds a function to this asset
```

<a id="sym-342022"></a>

## UUAFRigVMAssetEditorData::FindEntry

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 206 · prototype

```
UE_API UUAFRigVMAssetEntry * UUAFRigVMAssetEditorData::FindEntry(FName InName) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342480)

Комментарий исходника

```
Find an entry by name
```

<a id="sym-342023"></a>

## UUAFRigVMAssetEditorData::AddCategory

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 209 · prototype

```
UE_API bool UUAFRigVMAssetEditorData::AddCategory(const FString & CategoryName,bool bInSetupUndoRedo=true,bool bPrintPythonCommand=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342482)

Комментарий исходника

```
Adds a category for variables/functions to this asset
```

<a id="sym-342024"></a>

## UUAFRigVMAssetEditorData::RenameCategory

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 212 · prototype

```
UE_API bool UUAFRigVMAssetEditorData::RenameCategory(const FString & OldName,const FString & NewName,bool bInSetupUndoRedo=true,bool bPrintPythonCommand=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342483)

Комментарий исходника

```
Renames a category using provided new name
```

<a id="sym-342025"></a>

## UUAFRigVMAssetEditorData::RemoveCategory

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 215 · prototype

```
UE_API bool UUAFRigVMAssetEditorData::RemoveCategory(const FString CategoryName,bool bInSetupUndoRedo=true,bool bPrintPythonCommand=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342484)

Комментарий исходника

```
Removes category with provided name
```

<a id="sym-342026"></a>

## UUAFRigVMAssetEditorData::ReorderCategory

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 218 · prototype

```
UE_API void UUAFRigVMAssetEditorData::ReorderCategory(const FString & CategoryName,const FString & BeforeCategoryName,bool bInSetupUndoRedo=true,bool bPrintPythonCommand=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342485)

Комментарий исходника

```
Reorders category entry to appear before provided BeforeCategoryName
```

<a id="sym-342027"></a>

## UUAFRigVMAssetEditorData::ReorderVariable

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 221 · prototype

```
UE_API void UUAFRigVMAssetEditorData::ReorderVariable(UAnimNextVariableEntry * VariableEntry,const UAnimNextVariableEntry * BeforeVariableEntry,bool bSetupUndoRedo=true,bool bPrintPythonCommand=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342486)

Комментарий исходника

```
Reorders variable entry to appear before provided BeforeVariableEntry
```

<a id="sym-342028"></a>

## UUAFRigVMAssetEditorData::ReportError

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 224 · prototype

```
UE_API void UUAFRigVMAssetEditorData::ReportError(const TCHAR * InMessage)
```

[Разбор связанной реализации](symbols-0343.md#sym-342387)

Комментарий исходника

```
Report an error to the user, typically used for scripting APIs
```

<a id="sym-342029"></a>

## UUAFRigVMAssetEditorData::Serialize

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 289 · prototype

```
UE_API void UUAFRigVMAssetEditorData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0343.md#sym-342389)

Комментарий исходника

```
UObject interface
```

<a id="sym-342030"></a>

## UUAFRigVMAssetEditorData::PostLoad

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 290 · prototype

```
UE_API void UUAFRigVMAssetEditorData::PostLoad()
```

[Разбор связанной реализации](symbols-0343.md#sym-342392)

<a id="sym-342031"></a>

## UUAFRigVMAssetEditorData::PostEditChangeProperty

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 291 · prototype

```
UE_API void UUAFRigVMAssetEditorData::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0343.md#sym-342394)

<a id="sym-342032"></a>

## UUAFRigVMAssetEditorData::PostTransacted

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 292 · prototype

```
UE_API void UUAFRigVMAssetEditorData::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-0343.md#sym-342395)

<a id="sym-342033"></a>

## UUAFRigVMAssetEditorData::GetAssetRegistryTags

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 293 · prototype

```
UE_API void UUAFRigVMAssetEditorData::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342396)

<a id="sym-342034"></a>

## UUAFRigVMAssetEditorData::IsEditorOnly

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 294 · function

```
bool UUAFRigVMAssetEditorData::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 294–294

```
294 Возвращает true
```

<a id="sym-342035"></a>

## UUAFRigVMAssetEditorData::Rename

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 295 · prototype

```
UE_API bool UUAFRigVMAssetEditorData::Rename(const TCHAR * NewName=nullptr,UObject * NewOuter=nullptr,ERenameFlags Flags=REN_None)
```

[Разбор связанной реализации](symbols-0343.md#sym-342397)

<a id="sym-342036"></a>

## UUAFRigVMAssetEditorData::PreDuplicate

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 296 · prototype

```
UE_API void UUAFRigVMAssetEditorData::PreDuplicate(FObjectDuplicationParameters & DupParams)
```

[Разбор связанной реализации](symbols-0343.md#sym-342398)

<a id="sym-342037"></a>

## UUAFRigVMAssetEditorData::PostDuplicate

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 297 · prototype

```
UE_API void UUAFRigVMAssetEditorData::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0343.md#sym-342399)

<a id="sym-342038"></a>

## UUAFRigVMAssetEditorData::HandlePackageDone

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 299 · prototype

```
UE_API void UUAFRigVMAssetEditorData::HandlePackageDone(const FEndLoadPackageContext & Context)
```

[Разбор связанной реализации](symbols-0343.md#sym-342400)

<a id="sym-342039"></a>

## UUAFRigVMAssetEditorData::HandlePackageDone

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 300 · prototype

```
UE_API void UUAFRigVMAssetEditorData::HandlePackageDone()
```

[Разбор связанной реализации](symbols-0343.md#sym-342401)

<a id="sym-342040"></a>

## UUAFRigVMAssetEditorData::GetAnimNextAssetRegistryTags

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 302 · prototype

```
UE_API void UUAFRigVMAssetEditorData::GetAnimNextAssetRegistryTags(FAssetRegistryTagsContext & Context,FAnimNextAssetRegistryExports & OutExports) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342402)

<a id="sym-342041"></a>

## UUAFRigVMAssetEditorData::GetAssetName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 305 · function

```
FString UUAFRigVMAssetEditorData::GetAssetName() const
```

Возвращает результат GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 305–305

```
305 Возвращает GetName()
```

<a id="sym-342042"></a>

## UUAFRigVMAssetEditorData::GetRigVMSchemaClass

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 306 · prototype

```
UE_API UClass * UUAFRigVMAssetEditorData::GetRigVMSchemaClass() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342428)

<a id="sym-342043"></a>

## UUAFRigVMAssetEditorData::GetRigVMExecuteContextStruct

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 307 · prototype

```
UE_API UScriptStruct * UUAFRigVMAssetEditorData::GetRigVMExecuteContextStruct() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342429)

<a id="sym-342044"></a>

## UUAFRigVMAssetEditorData::GetRigVMEdGraphClass

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 308 · prototype

```
UE_API UClass * UUAFRigVMAssetEditorData::GetRigVMEdGraphClass() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342430)

<a id="sym-342045"></a>

## UUAFRigVMAssetEditorData::GetRigVMEdGraphNodeClass

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 309 · prototype

```
UE_API UClass * UUAFRigVMAssetEditorData::GetRigVMEdGraphNodeClass() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342431)

<a id="sym-342046"></a>

## UUAFRigVMAssetEditorData::GetRigVMEdGraphSchemaClass

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 310 · prototype

```
UE_API UClass * UUAFRigVMAssetEditorData::GetRigVMEdGraphSchemaClass() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342432)

<a id="sym-342047"></a>

## UUAFRigVMAssetEditorData::GetRigVMEditorSettingsClass

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 311 · prototype

```
UE_API UClass * UUAFRigVMAssetEditorData::GetRigVMEditorSettingsClass() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342433)

<a id="sym-342048"></a>

## UUAFRigVMAssetEditorData::GetRigVMClient

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 312 · prototype

```
UE_API FRigVMClient * UUAFRigVMAssetEditorData::GetRigVMClient()
```

[Разбор связанной реализации](symbols-0343.md#sym-342434)

<a id="sym-342049"></a>

## UUAFRigVMAssetEditorData::GetRigVMClient

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 313 · prototype

```
UE_API const FRigVMClient * UUAFRigVMAssetEditorData::GetRigVMClient() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342435)

<a id="sym-342050"></a>

## UUAFRigVMAssetEditorData::GetRigVMGraphFunctionHost

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 314 · prototype

```
UE_API TScriptInterface<IRigVMGraphFunctionHost> UUAFRigVMAssetEditorData::GetRigVMGraphFunctionHost()
```

[Разбор связанной реализации](symbols-0343.md#sym-342436)

<a id="sym-342051"></a>

## UUAFRigVMAssetEditorData::GetRigVMGraphFunctionHost

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 315 · prototype

```
UE_API TScriptInterface<const IRigVMGraphFunctionHost> UUAFRigVMAssetEditorData::GetRigVMGraphFunctionHost() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342437)

<a id="sym-342052"></a>

## UUAFRigVMAssetEditorData::HandleRigVMGraphAdded

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 316 · prototype

```
UE_API void UUAFRigVMAssetEditorData::HandleRigVMGraphAdded(const FRigVMClient * InClient,const FString & InNodePath)
```

[Разбор связанной реализации](symbols-0343.md#sym-342438)

<a id="sym-342053"></a>

## UUAFRigVMAssetEditorData::HandleRigVMGraphRemoved

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 317 · prototype

```
UE_API void UUAFRigVMAssetEditorData::HandleRigVMGraphRemoved(const FRigVMClient * InClient,const FString & InNodePath)
```

[Разбор связанной реализации](symbols-0343.md#sym-342439)

<a id="sym-342054"></a>

## UUAFRigVMAssetEditorData::HandleRigVMGraphRenamed

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 318 · prototype

```
UE_API void UUAFRigVMAssetEditorData::HandleRigVMGraphRenamed(const FRigVMClient * InClient,const FString & InOldNodePath,const FString & InNewNodePath)
```

[Разбор связанной реализации](symbols-0343.md#sym-342440)

<a id="sym-342055"></a>

## UUAFRigVMAssetEditorData::HandleConfigureRigVMController

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 319 · prototype

```
UE_API void UUAFRigVMAssetEditorData::HandleConfigureRigVMController(const FRigVMClient * InClient,URigVMController * InControllerToConfigure)
```

[Разбор связанной реализации](symbols-0343.md#sym-342441)

<a id="sym-342056"></a>

## UUAFRigVMAssetEditorData::GetEditorObjectForRigVMGraph

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 320 · prototype

```
UE_API UObject * UUAFRigVMAssetEditorData::GetEditorObjectForRigVMGraph(const URigVMGraph * InVMGraph) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342445)

<a id="sym-342057"></a>

## UUAFRigVMAssetEditorData::GetRigVMGraphForEditorObject

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 321 · prototype

```
UE_API URigVMGraph * UUAFRigVMAssetEditorData::GetRigVMGraphForEditorObject(UObject * InObject) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342447)

<a id="sym-342058"></a>

## UUAFRigVMAssetEditorData::RecompileVM

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 322 · prototype

```
UE_API void UUAFRigVMAssetEditorData::RecompileVM()
```

[Разбор связанной реализации](symbols-0343.md#sym-342455)

<a id="sym-342059"></a>

## UUAFRigVMAssetEditorData::RecompileVMIfRequired

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 323 · prototype

```
UE_API void UUAFRigVMAssetEditorData::RecompileVMIfRequired()
```

[Разбор связанной реализации](symbols-0343.md#sym-342469)

<a id="sym-342060"></a>

## UUAFRigVMAssetEditorData::RequestAutoVMRecompilation

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 324 · prototype

```
UE_API void UUAFRigVMAssetEditorData::RequestAutoVMRecompilation()
```

[Разбор связанной реализации](symbols-0343.md#sym-342470)

<a id="sym-342061"></a>

## UUAFRigVMAssetEditorData::SetAutoVMRecompile

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 325 · prototype

```
UE_API void UUAFRigVMAssetEditorData::SetAutoVMRecompile(bool bAutoRecompile)
```

[Разбор связанной реализации](symbols-0343.md#sym-342472)

<a id="sym-342062"></a>

## UUAFRigVMAssetEditorData::GetAutoVMRecompile

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 326 · prototype

```
UE_API bool UUAFRigVMAssetEditorData::GetAutoVMRecompile() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342473)

<a id="sym-342063"></a>

## UUAFRigVMAssetEditorData::IncrementVMRecompileBracket

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 327 · prototype

```
UE_API void UUAFRigVMAssetEditorData::IncrementVMRecompileBracket()
```

[Разбор связанной реализации](symbols-0343.md#sym-342474)

<a id="sym-342064"></a>

## UUAFRigVMAssetEditorData::DecrementVMRecompileBracket

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 328 · prototype

```
UE_API void UUAFRigVMAssetEditorData::DecrementVMRecompileBracket()
```

[Разбор связанной реализации](symbols-0343.md#sym-342475)

<a id="sym-342065"></a>

## UUAFRigVMAssetEditorData::RefreshAllModels

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 329 · prototype

```
UE_API void UUAFRigVMAssetEditorData::RefreshAllModels(ERigVMLoadType InLoadType)
```

[Разбор связанной реализации](symbols-0343.md#sym-342403)

<a id="sym-342066"></a>

## UUAFRigVMAssetEditorData::OnRigVMRegistryChanged

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 330 · prototype

```
UE_API void UUAFRigVMAssetEditorData::OnRigVMRegistryChanged()
```

[Разбор связанной реализации](symbols-0343.md#sym-342404)

<a id="sym-342067"></a>

## UUAFRigVMAssetEditorData::RequestRigVMInit

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 331 · prototype

```
UE_API void UUAFRigVMAssetEditorData::RequestRigVMInit()
```

[Разбор связанной реализации](symbols-0343.md#sym-342405)

<a id="sym-342068"></a>

## UUAFRigVMAssetEditorData::GetModel

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 332 · prototype

```
UE_API URigVMGraph * UUAFRigVMAssetEditorData::GetModel(const UEdGraph * InEdGraph=nullptr) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342406)

<a id="sym-342069"></a>

## UUAFRigVMAssetEditorData::GetModel

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 333 · prototype

```
UE_API URigVMGraph * UUAFRigVMAssetEditorData::GetModel(const FString & InNodePath) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342407)

<a id="sym-342070"></a>

## UUAFRigVMAssetEditorData::GetDefaultModel

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 334 · prototype

```
UE_API URigVMGraph * UUAFRigVMAssetEditorData::GetDefaultModel() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342408)

<a id="sym-342071"></a>

## UUAFRigVMAssetEditorData::GetAllModels

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 335 · prototype

```
UE_API TArray<URigVMGraph * > UUAFRigVMAssetEditorData::GetAllModels() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342409)

<a id="sym-342072"></a>

## UUAFRigVMAssetEditorData::GetLocalFunctionLibrary

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 336 · prototype

```
UE_API URigVMFunctionLibrary * UUAFRigVMAssetEditorData::GetLocalFunctionLibrary() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342410)

<a id="sym-342073"></a>

## UUAFRigVMAssetEditorData::GetOrCreateLocalFunctionLibrary

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 337 · prototype

```
UE_API URigVMFunctionLibrary * UUAFRigVMAssetEditorData::GetOrCreateLocalFunctionLibrary(bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342411)

<a id="sym-342074"></a>

## UUAFRigVMAssetEditorData::AddModel

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 338 · prototype

```
UE_API URigVMGraph * UUAFRigVMAssetEditorData::AddModel(FString InName=TEXT ("Rig Graph"),bool bSetupUndoRedo=true,bool bPrintPythonCommand=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342412)

<a id="sym-342075"></a>

## UUAFRigVMAssetEditorData::RemoveModel

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 339 · prototype

```
UE_API bool UUAFRigVMAssetEditorData::RemoveModel(FString InName=TEXT ("Rig Graph"),bool bSetupUndoRedo=true,bool bPrintPythonCommand=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342413)

<a id="sym-342076"></a>

## UUAFRigVMAssetEditorData::OnGetFocusedGraph

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 340 · prototype

```
UE_API FRigVMGetFocusedGraph & UUAFRigVMAssetEditorData::OnGetFocusedGraph()
```

[Разбор связанной реализации](symbols-0343.md#sym-342414)

<a id="sym-342077"></a>

## UUAFRigVMAssetEditorData::OnGetFocusedGraph

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 341 · prototype

```
UE_API const FRigVMGetFocusedGraph & UUAFRigVMAssetEditorData::OnGetFocusedGraph() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342415)

<a id="sym-342078"></a>

## UUAFRigVMAssetEditorData::GetFocusedModel

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 342 · prototype

```
UE_API URigVMGraph * UUAFRigVMAssetEditorData::GetFocusedModel() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342416)

<a id="sym-342079"></a>

## UUAFRigVMAssetEditorData::GetController

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 343 · prototype

```
UE_API URigVMController * UUAFRigVMAssetEditorData::GetController(const URigVMGraph * InGraph=nullptr) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342417)

<a id="sym-342080"></a>

## UUAFRigVMAssetEditorData::GetControllerByName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 344 · prototype

```
UE_API URigVMController * UUAFRigVMAssetEditorData::GetControllerByName(const FString InGraphName=TEXT ("")) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342418)

<a id="sym-342081"></a>

## UUAFRigVMAssetEditorData::GetOrCreateController

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 345 · prototype

```
UE_API URigVMController * UUAFRigVMAssetEditorData::GetOrCreateController(URigVMGraph * InGraph=nullptr)
```

[Разбор связанной реализации](symbols-0343.md#sym-342419)

<a id="sym-342082"></a>

## UUAFRigVMAssetEditorData::GetController

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 346 · prototype

```
UE_API URigVMController * UUAFRigVMAssetEditorData::GetController(const UEdGraph * InEdGraph) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342420)

<a id="sym-342083"></a>

## UUAFRigVMAssetEditorData::GetOrCreateController

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 347 · prototype

```
UE_API URigVMController * UUAFRigVMAssetEditorData::GetOrCreateController(const UEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-0343.md#sym-342421)

<a id="sym-342084"></a>

## UUAFRigVMAssetEditorData::GeneratePythonCommands

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 348 · prototype

```
UE_API TArray<FString> UUAFRigVMAssetEditorData::GeneratePythonCommands()
```

[Разбор связанной реализации](symbols-0343.md#sym-342422)

<a id="sym-342085"></a>

## UUAFRigVMAssetEditorData::GeneratePythonCommands

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 350 · function

```
TArray<FString> UUAFRigVMAssetEditorData::GeneratePythonCommands(const FString InNewBlueprintName)
```

AST · строки 350–350

```
350 Возвращает TArray<FString>()
```

<a id="sym-342086"></a>

## UUAFRigVMAssetEditorData::SetupPinRedirectorsForBackwardsCompatibility

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 351 · prototype

```
UE_API void UUAFRigVMAssetEditorData::SetupPinRedirectorsForBackwardsCompatibility()
```

[Разбор связанной реализации](symbols-0343.md#sym-342423)

<a id="sym-342087"></a>

## UUAFRigVMAssetEditorData::OnModified

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 352 · prototype

```
UE_API FRigVMGraphModifiedEvent & UUAFRigVMAssetEditorData::OnModified()
```

[Разбор связанной реализации](symbols-0343.md#sym-342424)

<a id="sym-342088"></a>

## UUAFRigVMAssetEditorData::IsFunctionPublic

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 353 · prototype

```
UE_API bool UUAFRigVMAssetEditorData::IsFunctionPublic(const FName & InFunctionName) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342425)

<a id="sym-342089"></a>

## UUAFRigVMAssetEditorData::MarkFunctionPublic

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 354 · prototype

```
UE_API void UUAFRigVMAssetEditorData::MarkFunctionPublic(const FName & InFunctionName,bool bIsPublic=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342426)

<a id="sym-342090"></a>

## UUAFRigVMAssetEditorData::RenameGraph

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 355 · prototype

```
UE_API void UUAFRigVMAssetEditorData::RenameGraph(const FString & InNodePath,const FName & InNewName)
```

[Разбор связанной реализации](symbols-0343.md#sym-342427)

<a id="sym-342091"></a>

## UUAFRigVMAssetEditorData::GetRigVMGraphFunctionStore

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 359 · prototype

```
UE_API FRigVMGraphFunctionStore * UUAFRigVMAssetEditorData::GetRigVMGraphFunctionStore()
```

[Разбор связанной реализации](symbols-0343.md#sym-342448)

Комментарий исходника

```
IRigVMGraphFunctionHost interface
```

<a id="sym-342092"></a>

## UUAFRigVMAssetEditorData::GetRigVMGraphFunctionStore

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 360 · prototype

```
UE_API const FRigVMGraphFunctionStore * UUAFRigVMAssetEditorData::GetRigVMGraphFunctionStore() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342449)

<a id="sym-342093"></a>

## UUAFRigVMAssetEditorData::GetExternalModels

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 363 · function

```
const TArray<TObjectPtr<URigVMGraph>> & UUAFRigVMAssetEditorData::GetExternalModels() const
```

Границы Ctags · строки 363–363

```
363 Возвращает GraphModels
```

<a id="sym-342094"></a>

## UUAFRigVMAssetEditorData::CreateContainedGraphModel

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 364 · prototype

```
UE_API TObjectPtr<URigVMGraph> UUAFRigVMAssetEditorData::CreateContainedGraphModel(URigVMCollapseNode * CollapseNode,const FName & Name)
```

[Разбор связанной реализации](symbols-0343.md#sym-342450)

<a id="sym-342095"></a>

## UUAFRigVMAssetEditorData::GetControllerClass

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 367 · function

```
TSubclassOf<URigVMController> UUAFRigVMAssetEditorData::GetControllerClass() const
```

Возвращает результат UAnimNextControllerBase::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 367–367

```
367 Возвращает UAnimNextControllerBase::StaticClass()
```

<a id="sym-342096"></a>

## UUAFRigVMAssetEditorData::GetExecuteContextStruct

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 370 · prototype

```
UScriptStruct * UUAFRigVMAssetEditorData::GetExecuteContextStruct() const
```

Явное объявление · строки 370–370

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-342097"></a>

## UUAFRigVMAssetEditorData::CreateEdGraphForCollapseNode

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 376 · prototype

```
UE_API void UUAFRigVMAssetEditorData::CreateEdGraphForCollapseNode(URigVMCollapseNode * InNode,bool bForce)
```

[Разбор связанной реализации](symbols-0343.md#sym-342498)

Комментарий исходника

```
Create and store a UEdGraph that corresponds to a URigVMCollapseNode
```

<a id="sym-342098"></a>

## UUAFRigVMAssetEditorData::RemoveEdGraphForCollapseNode

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 379 · prototype

```
UE_API bool UUAFRigVMAssetEditorData::RemoveEdGraphForCollapseNode(URigVMCollapseNode * InNode,bool bNotify)
```

[Разбор связанной реализации](symbols-0343.md#sym-342499)

Комментарий исходника

```
Destroy a UEdGraph that corresponds to a URigVMCollapseNode
```

<a id="sym-342099"></a>

## UUAFRigVMAssetEditorData::RemoveEdGraph

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 382 · prototype

```
UE_API bool UUAFRigVMAssetEditorData::RemoveEdGraph(URigVMGraph * InModel)
```

[Разбор связанной реализации](symbols-0343.md#sym-342501)

Комментарий исходника

```
Remove the UEdGraph that corresponds to a URigVMGraph
```

<a id="sym-342100"></a>

## UUAFRigVMAssetEditorData::Initialize

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 385 · prototype

```
UE_API void UUAFRigVMAssetEditorData::Initialize(bool bRecompileVM)
```

[Разбор связанной реализации](symbols-0343.md#sym-342390)

Комментарий исходника

```
Initialize the asset for use
```

<a id="sym-342101"></a>

## UUAFRigVMAssetEditorData::HandleModifiedEvent

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 388 · prototype

```
UE_API void UUAFRigVMAssetEditorData::HandleModifiedEvent(ERigVMGraphNotifType InNotifType,URigVMGraph * InGraph,UObject * InSubject)
```

[Разбор связанной реализации](symbols-0343.md#sym-342476)

Комментарий исходника

```
Handle RigVM modification events
```

<a id="sym-342102"></a>

## UUAFRigVMAssetEditorData::GetAssetUserDataClass

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 391 · prototype

```
UE_API TSubclassOf<UAssetUserData> UUAFRigVMAssetEditorData::GetAssetUserDataClass() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342477)

Комментарий исходника

```
Class to use when instantiating AssetUserData for the EditorData instance
```

<a id="sym-342103"></a>

## UUAFRigVMAssetEditorData::InitializeAssetUserData

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 395 · prototype

```
UE_API void UUAFRigVMAssetEditorData::InitializeAssetUserData()
```

[Разбор связанной реализации](symbols-0343.md#sym-342391)

Комментарий исходника

```
Override point called during initialization (PostLoad/PostDuplicate) used for setting up asset user data.
By default this instantiates any asset user data that is missing according to GetAssetUserDataClass().
```

<a id="sym-342104"></a>

## UUAFRigVMAssetEditorData::GetEntryClasses

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 398 · function

```
TConstArrayView<TSubclassOf<UUAFRigVMAssetEntry>> UUAFRigVMAssetEditorData::GetEntryClasses() const
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 398–401

```
401 Возвращает true
```

<a id="sym-342105"></a>

## UUAFRigVMAssetEditorData::OnCompileJobStarted

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 407 · function

```
void UUAFRigVMAssetEditorData::OnCompileJobStarted()
```

AST · строки 407–407

```
407 Пустое тело функции.
```

<a id="sym-342106"></a>

## UUAFRigVMAssetEditorData::OnPreCompileAsset

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 410 · function

```
void UUAFRigVMAssetEditorData::OnPreCompileAsset(FRigVMCompileSettings & InSettings)
```

AST · строки 410–410

```
410 Пустое тело функции.
```

<a id="sym-342107"></a>

## UUAFRigVMAssetEditorData::OnPreCompileGetProgrammaticFunctionHeaders

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 414 · function

```
void UUAFRigVMAssetEditorData::OnPreCompileGetProgrammaticFunctionHeaders(const FRigVMCompileSettings & InSettings,FAnimNextGetFunctionHeaderCompileContext & OutCompileContext)
```

AST · строки 414–414

```
414 Пустое тело функции.
```

<a id="sym-342108"></a>

## UUAFRigVMAssetEditorData::OnPreCompileGetProgrammaticVariables

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 418 · function

```
void UUAFRigVMAssetEditorData::OnPreCompileGetProgrammaticVariables(const FRigVMCompileSettings & InSettings,FAnimNextGetVariableCompileContext & OutCompileContext)
```

AST · строки 418–418

```
418 Пустое тело функции.
```

<a id="sym-342109"></a>

## UUAFRigVMAssetEditorData::OnPostCompileVariables

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 422 · function

```
void UUAFRigVMAssetEditorData::OnPostCompileVariables(const FRigVMCompileSettings & InSettings,const FAnimNextGetVariableCompileContext & InCompileContext)
```

AST · строки 422–422

```
422 Пустое тело функции.
```

<a id="sym-342110"></a>

## UUAFRigVMAssetEditorData::OnPreCompileGetProgrammaticGraphs

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 425 · function

```
void UUAFRigVMAssetEditorData::OnPreCompileGetProgrammaticGraphs(const FRigVMCompileSettings & InSettings,FAnimNextGetGraphCompileContext & OutCompileContext)
```

AST · строки 425–425

```
425 Пустое тело функции.
```

<a id="sym-342111"></a>

## UUAFRigVMAssetEditorData::OnPreCompileProcessGraphs

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 428 · function

```
void UUAFRigVMAssetEditorData::OnPreCompileProcessGraphs(const FRigVMCompileSettings & InSettings,FAnimNextProcessGraphCompileContext & OutCompileContext)
```

AST · строки 428–428

```
428 Пустое тело функции.
```

<a id="sym-342112"></a>

## UUAFRigVMAssetEditorData::OnPostCompileCleanup

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 431 · function

```
void UUAFRigVMAssetEditorData::OnPostCompileCleanup(const FRigVMCompileSettings & InSettings)
```

AST · строки 431–431

```
431 Пустое тело функции.
```

<a id="sym-342113"></a>

## UUAFRigVMAssetEditorData::OnCompileJobFinished

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 434 · function

```
void UUAFRigVMAssetEditorData::OnCompileJobFinished()
```

AST · строки 434–434

```
434 Пустое тело функции.
```

<a id="sym-342114"></a>

## UUAFRigVMAssetEditorData::GetFunctionHeaderContext

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 440 · prototype

```
UE_API FAnimNextGetFunctionHeaderCompileContext UUAFRigVMAssetEditorData::GetFunctionHeaderContext(const FRigVMCompileSettings & InSettings,FAnimNextRigVMAssetCompileContext & InCompileContext) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342493)

Комментарий исходника

```
Return a function header compile context. Used when an external asset needs compile contexts for this asset.
```

<a id="sym-342115"></a>

## UUAFRigVMAssetEditorData::GetVariableCompileContext

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 443 · prototype

```
UE_API FAnimNextGetVariableCompileContext UUAFRigVMAssetEditorData::GetVariableCompileContext(const FRigVMCompileSettings & InSettings,FAnimNextRigVMAssetCompileContext & InCompileContext) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342494)

Комментарий исходника

```
Return a variable compile context. Used when an external asset needs compile contexts for this asset.
```

<a id="sym-342116"></a>

## UUAFRigVMAssetEditorData::CustomizeNewAssetEntry

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 446 · function

```
void UUAFRigVMAssetEditorData::CustomizeNewAssetEntry(UUAFRigVMAssetEntry * InNewEntry) const
```

AST · строки 446–446

```
446 Пустое тело функции.
```

<a id="sym-342117"></a>

## UUAFRigVMAssetEditorData::CreateNewSubEntry

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 449 · prototype

```
UE_API UObject * UUAFRigVMAssetEditorData::CreateNewSubEntry(UUAFRigVMAssetEditorData * InEditorData,TSubclassOf<UObject> InClass)
```

[Разбор связанной реализации](symbols-0343.md#sym-342495)

Комментарий исходника

```
Helper for creating new sub-entries. Sets package flags and outers appropriately
```

<a id="sym-342118"></a>

## UUAFRigVMAssetEditorData::CreateNewSubEntry

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 453 · function

```
EntryClassType * UUAFRigVMAssetEditorData::CreateNewSubEntry(UUAFRigVMAssetEditorData * InEditorData)
```

AST · строки 453–456

```
455 Возвращает CastChecked<EntryClassType>(CreateNewSubEntry(InEditorData, EntryClassType::StaticClass()))
```

<a id="sym-342119"></a>

## UUAFRigVMAssetEditorData::GetAllEntries

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 459 · function

```
TConstArrayView<TObjectPtr<UUAFRigVMAssetEntry>> UUAFRigVMAssetEditorData::GetAllEntries() const
```

AST · строки 459–459

```
459 Возвращает Entries
```

<a id="sym-342120"></a>

## UUAFRigVMAssetEditorData::GetAllEdGraphs

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 462 · prototype

```
UE_API TArray<UEdGraph * > UUAFRigVMAssetEditorData::GetAllEdGraphs() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342478)

Комментарий исходника

```
Access all the UEdGraphs in this asset
```

<a id="sym-342121"></a>

## UUAFRigVMAssetEditorData::GatherDefaultComponents

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 465 · prototype

```
void UUAFRigVMAssetEditorData::GatherDefaultComponents(UUAFRigVMAsset * InAsset)
```

[Разбор связанной реализации](symbols-0343.md#sym-342456)

Комментарий исходника

```
Called during compilation to gather instance components from nodes etc.
```

<a id="sym-342122"></a>

## UUAFRigVMAssetEditorData::ForEachEntryOfType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 470 · function

```
void UUAFRigVMAssetEditorData::ForEachEntryOfType(PredicateType InPredicate) const
```

AST · строки 470–482

```
472 Перебор — for(UUAFRigVMAssetEntry* Entry : Entries)
474   Если (EntryType* TypedEntry = Cast<EntryType>(Entry))
476     Если (!InPredicate(TypedEntry))
478       Завершает вызов без значения
```

<a id="sym-342123"></a>

## UUAFRigVMAssetEditorData::FindFirstEntryOfType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 486 · function

```
EntryType * UUAFRigVMAssetEditorData::FindFirstEntryOfType() const
```

AST · строки 486–495

```
488 Объявляет — EntryType* FirstEntry = nullptr;
489 Вызывает ForEachEntryOfType<EntryType>([&FirstEntry](EntryType* InEntry) { FirstEntry = InEntry; return false; })
494 Возвращает FirstEntry
```

<a id="sym-342124"></a>

## UUAFRigVMAssetEditorData::FindFirstEntryOfType::__anon841129fa0102

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 490 · function

```
UUAFRigVMAssetEditorData::FindFirstEntryOfType::__anon841129fa0102(EntryType* InEntry)
```

Лямбда AST · строки 490–493

```
489 Захват лямбды — [&FirstEntry]
491 Записывает в FirstEntry значение InEntry
492 Возвращает false
```

<a id="sym-342125"></a>

## UUAFRigVMAssetEditorData::GetAllNodesOfClass

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 499 · function

```
void UUAFRigVMAssetEditorData::GetAllNodesOfClass(TArray<T * > & OutNodes) const
```

AST с фрагментами · строки 499–541

```
501 Вызывает ForEachEntryOfType<IUAFRigVMGraphInterface>([&OutNodes](IUAFRigVMGraphInterface* InGraphInterface) { URigVMEdGraph* RigVMEdGraph = InGraphInterface->GetEdGraph(); check(RigVMEdGraph) TArray<T*> GraphNodes; RigVMEdGraph->GetNodesOfClass<T>(GraphNodes); TArray<UEdGraph*> SubGraphs; RigVMEdGraph->GetAllChildrenGraphs(SubGraphs); for (const UEdGraph* SubGraph : SubGraphs) { if (SubGraph) { SubGraph->GetNodesOfClass<T>(GraphNodes); } } OutNodes.Append(GraphNodes); return true; })
524 Перебор — for (URigVMEdGraph* RigVMEdGraph : FunctionEdGraphs)
526   Если (RigVMEdGraph)
528     Вызывает RigVMEdGraph->GetNodesOfClass<T>(OutNodes)
530     Объявляет — TArray<UEdGraph*> SubGraphs;
531     Вызывает RigVMEdGraph->GetAllChildrenGraphs(SubGraphs)
532     Перебор — for (const UEdGraph* SubGraph : SubGraphs)
534       Если (SubGraph)
536         Вызывает SubGraph->GetNodesOfClass<T>(OutNodes)
```

<a id="sym-342126"></a>

## UUAFRigVMAssetEditorData::GetAllNodesOfClass::__anon841129fa0202

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 502 · function

```
UUAFRigVMAssetEditorData::GetAllNodesOfClass::__anon841129fa0202(IUAFRigVMGraphInterface* InGraphInterface)
```

Лямбда AST с фрагментами · строки 502–522

```
501 Захват лямбды — [&OutNodes]
503 Объявляет — URigVMEdGraph* RigVMEdGraph = InGraphInterface->GetEdGraph();
504 Вызывает check(RigVMEdGraph)
506 Объявляет — TArray<T*> GraphNodes;
507 Вызывает RigVMEdGraph->GetNodesOfClass<T>(GraphNodes)
509 Объявляет — TArray<UEdGraph*> SubGraphs;
510 Вызывает RigVMEdGraph->GetAllChildrenGraphs(SubGraphs)
511 Перебор — for (const UEdGraph* SubGraph : SubGraphs)
513   Если (SubGraph)
515     Вызывает SubGraph->GetNodesOfClass<T>(GraphNodes)
519 Вызывает OutNodes.Append(GraphNodes)
521 Возвращает true
```

<a id="sym-342127"></a>

## UUAFRigVMAssetEditorData::RemoveEntry

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 545 · prototype

```
UE_API bool UUAFRigVMAssetEditorData::RemoveEntry(UUAFRigVMAssetEntry * InEntry,bool bSetupUndoRedo=true,bool bPrintPythonCommand=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342488)

Комментарий исходника

```
Remove an entry from the asset
@return true if the item was removed
```

<a id="sym-342128"></a>

## UUAFRigVMAssetEditorData::RemoveEntries

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 549 · prototype

```
UE_API bool UUAFRigVMAssetEditorData::RemoveEntries(TConstArrayView<UUAFRigVMAssetEntry * > InEntries,bool bSetupUndoRedo=true,bool bPrintPythonCommand=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342490)

Комментарий исходника

```
Remove a number of entries from the asset
@return true if any items were removed
```

<a id="sym-342129"></a>

## UUAFRigVMAssetEditorData::RemoveAllEntries

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 553 · prototype

```
UE_API bool UUAFRigVMAssetEditorData::RemoveAllEntries(bool bSetupUndoRedo=true,bool bPrintPythonCommand=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342492)

Комментарий исходника

```
Remove all entries from the asset
@return true if any items were removed
```

<a id="sym-342130"></a>

## UUAFRigVMAssetEditorData::BroadcastModified

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 555 · prototype

```
UE_API void UUAFRigVMAssetEditorData::BroadcastModified(EAnimNextEditorDataNotifType InType,UObject * InSubject)
```

[Разбор связанной реализации](symbols-0343.md#sym-342386)

<a id="sym-342131"></a>

## UUAFRigVMAssetEditorData::ReconstructAllNodes

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 557 · prototype

```
UE_API void UUAFRigVMAssetEditorData::ReconstructAllNodes()
```

[Разбор связанной реализации](symbols-0343.md#sym-342388)

<a id="sym-342132"></a>

## UUAFRigVMAssetEditorData::RequestVMRecompilation

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 559 · prototype

```
UE_API void UUAFRigVMAssetEditorData::RequestVMRecompilation()
```

[Разбор связанной реализации](symbols-0343.md#sym-342393)

<a id="sym-342133"></a>

## UUAFRigVMAssetEditorData::FindEntryForRigVMGraph

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 562 · prototype

```
UE_API UUAFRigVMAssetEntry * UUAFRigVMAssetEditorData::FindEntryForRigVMGraph(const URigVMGraph * InRigVMGraph) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342496)

Комментарий исходника

```
Find an entry that corresponds to the specified RigVMGraph. This uses the name of the graph to match the entry
```

<a id="sym-342134"></a>

## UUAFRigVMAssetEditorData::FindEntryForRigVMEdGraph

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 565 · prototype

```
UE_API UUAFRigVMAssetEntry * UUAFRigVMAssetEditorData::FindEntryForRigVMEdGraph(const URigVMEdGraph * InRigVMEdGraph) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342497)

Комментарий исходника

```
Find an entry that corresponds to the specified RigVMGraph. This uses the name of the graph to match the entry
```

<a id="sym-342135"></a>

## UUAFRigVMAssetEditorData::HasPublicVariables

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 568 · prototype

```
UE_API bool UUAFRigVMAssetEditorData::HasPublicVariables() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342522)

Комментарий исходника

```
Checks all entries to see if any are public variables
```

<a id="sym-342136"></a>

## UUAFRigVMAssetEditorData::GetTypeHash

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 581 · function

```
uint32 UUAFRigVMAssetEditorData::GetTypeHash(const FVariableInfo & Info)
```

AST · строки 581–584

```
583 Возвращает HashCombine(HashCombine(GetTypeHash(Info.Name), GetTypeHash(Info.Type)), GetTypeHash(Info.SourceObject), GetTypeHash(Info.StableGuid))
```

<a id="sym-342137"></a>

## UUAFRigVMAssetEditorData::FVariableInfo::operator ==

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 586 · function

```
bool UUAFRigVMAssetEditorData::FVariableInfo::operator ==(const FVariableInfo & Other) const
```

AST · строки 586–593

```
588 Возвращает Name == Other.Name && Type == Other.Type && SourceObject == Other.SourceObject && Access == Other.Access && StableGuid == Other.StableGuid
```

<a id="sym-342138"></a>

## UUAFRigVMAssetEditorData::GetAllVariables

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 613 · prototype

```
UE_API void UUAFRigVMAssetEditorData::GetAllVariables(TArray<FVariableInfo> & OutVariables,EVariableRecursion InRecursion,EVariableAccessFilter InAccess) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342523)

Комментарий исходника

```
Gets any variables that this asset has according to the pass-in params. Variables have no specified order.
May recurse into shared variables, so variables returned by this function may not be directly owned by this asset. In this case the
SourceObject will indicate where the variable came from.
```

<a id="sym-342139"></a>

## UUAFRigVMAssetEditorData::RefreshExternalModels

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 616 · prototype

```
UE_API void UUAFRigVMAssetEditorData::RefreshExternalModels()
```

[Разбор связанной реализации](symbols-0343.md#sym-342527)

Комментарий исходника

```
Refresh the 'external' models for the RigVM client to reference
```

<a id="sym-342140"></a>

## UUAFRigVMAssetEditorData::RefreshFunctionImplementationGraphs

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 619 · prototype

```
UE_API void UUAFRigVMAssetEditorData::RefreshFunctionImplementationGraphs()
```

[Разбор связанной реализации](symbols-0343.md#sym-342528)

Комментарий исходника

```
Update referenced function impl graph nodes to avoid compile issues. Doesn't recompile, only updates graph nodes.
```

<a id="sym-342141"></a>

## UUAFRigVMAssetEditorData::ClearErrorInfoForAllEdGraphs

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 622 · prototype

```
UE_API void UUAFRigVMAssetEditorData::ClearErrorInfoForAllEdGraphs()
```

[Разбор связанной реализации](symbols-0343.md#sym-342526)

Комментарий исходника

```
Clear the error info for all EdGraphNodes
```

<a id="sym-342142"></a>

## UUAFRigVMAssetEditorData::HandleReportFromCompiler

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 625 · prototype

```
UE_API void UUAFRigVMAssetEditorData::HandleReportFromCompiler(EMessageSeverity::Type InSeverity,UObject * InSubject,const FString & InMessage) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342524)

Комментарий исходника

```
Handle compiler reporting
```

<a id="sym-342143"></a>

## UUAFRigVMAssetEditorData::HandleMessageFromCompiler

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 626 · prototype

```
UE_API void UUAFRigVMAssetEditorData::HandleMessageFromCompiler(TSharedRef<FTokenizedMessage> InMessage,bool bAddMessageToLog=true) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342525)

<a id="sym-342144"></a>

## UUAFRigVMAssetEditorData::AddReferencedObjects

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 629 · prototype

```
UE_API void UUAFRigVMAssetEditorData::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0343.md#sym-342529)

Комментарий исходника

```
Support extra references in GC
```

<a id="sym-342145"></a>

## UUAFRigVMAssetEditorData::AddEntryInternal

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 632 · prototype

```
UE_API void UUAFRigVMAssetEditorData::AddEntryInternal(UUAFRigVMAssetEntry * InEntry)
```

[Разбор связанной реализации](symbols-0343.md#sym-342530)

Комментарий исходника

```
Add a new entry to this asset, taking into account external packaging status
```

<a id="sym-342146"></a>

## UUAFRigVMAssetEditorData::InsertEntryInternal

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 635 · prototype

```
void UUAFRigVMAssetEditorData::InsertEntryInternal(UUAFRigVMAssetEntry * InEntry,int32 InsertionIndex)
```

[Разбор связанной реализации](symbols-0343.md#sym-342531)

Комментарий исходника

```
Inserts a new entry to this asset, at the provided index, while taking into account external packaging status
```

<a id="sym-342147"></a>

## UUAFRigVMAssetEditorData::RemoveEntryInternal

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 638 · prototype

```
UE_API void UUAFRigVMAssetEditorData::RemoveEntryInternal(UUAFRigVMAssetEntry * InEntry)
```

[Разбор связанной реализации](symbols-0343.md#sym-342532)

Комментарий исходника

```
Remove an entry to this asset, taking into account external packaging status
```

<a id="sym-342148"></a>

## UUAFRigVMAssetEditorData::RemoveProgrammaticGraphs

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 641 · prototype

```
UE_API void UUAFRigVMAssetEditorData::RemoveProgrammaticGraphs(TArrayView<URigVMGraph * > InGraphs)
```

[Разбор связанной реализации](symbols-0343.md#sym-342463)

Комментарий исходника

```
Remove any programmatic graphs generated during compilation and consign them to the transient package
```

<a id="sym-342149"></a>

## UUAFRigVMAssetEditorData::RemoveTransientGraphs

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 644 · prototype

```
UE_API void UUAFRigVMAssetEditorData::RemoveTransientGraphs(TArrayView<URigVMGraph * > InGraphs)
```

[Разбор связанной реализации](symbols-0343.md#sym-342464)

Комментарий исходника

```
Remove any transient graphs in the passed-in array (e.g. generated during compilation) and consign them to the transient package
```

<a id="sym-342150"></a>

## UUAFRigVMAssetEditorData::HandleRemoveNotify

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 647 · prototype

```
UE_API void UUAFRigVMAssetEditorData::HandleRemoveNotify(UObject * InAsset,const FString & InFindString,bool bFindWholeWord,ESearchCase::Type InSearchCase)
```

[Разбор связанной реализации](symbols-0343.md#sym-342465)

Комментарий исходника

```
Handle removing a notify
```

<a id="sym-342151"></a>

## UUAFRigVMAssetEditorData::HandleReplaceNotify

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 650 · prototype

```
UE_API void UUAFRigVMAssetEditorData::HandleReplaceNotify(UObject * InAsset,const FString & InFindString,const FString & InReplaceString,bool bFindWholeWord,ESearchCase::Type InSearchCase)
```

[Разбор связанной реализации](symbols-0343.md#sym-342466)

Комментарий исходника

```
Handle replacing a notify
```

<a id="sym-342152"></a>

## UUAFRigVMAssetEditorData::IsDirtyForRecompilation

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 653 · prototype

```
UE_API bool UUAFRigVMAssetEditorData::IsDirtyForRecompilation() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342467)

Комментарий исходника

```
Check whether this asset should be recompiled
```

<a id="sym-342153"></a>

## UUAFRigVMAssetEditorData::BuildFunctionHeadersContext

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 656 · prototype

```
UE_API void UUAFRigVMAssetEditorData::BuildFunctionHeadersContext(const FRigVMCompileSettings & InSettings,FAnimNextGetFunctionHeaderCompileContext & OutCompileContext) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342451)

Комментарий исходника

```
Called pre programmatic function header population to allow population of compile context in a const manner. May be used by external assets querying our VM.
```

<a id="sym-342154"></a>

## UUAFRigVMAssetEditorData::BuildProgrammaticVariablesContext

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 659 · function

```
void UUAFRigVMAssetEditorData::BuildProgrammaticVariablesContext(const FRigVMCompileSettings & InSettings,FAnimNextGetVariableCompileContext & OutCompileContext) const
```

AST · строки 659–659

```
659 Пустое тело функции.
```

<a id="sym-342155"></a>

## UUAFRigVMAssetEditorData::BuildFunctionWrapperEventVariables

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 662 · prototype

```
UE_API void UUAFRigVMAssetEditorData::BuildFunctionWrapperEventVariables(FAnimNextRigVMAssetCompileContext & InContext) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342452)

Комментарий исходника

```
Called during compilation to generate internal variables used for natively-callable RigVM functions
```

<a id="sym-342156"></a>

## UUAFRigVMAssetEditorData::BuildFunctionWrapperEvents

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 665 · prototype

```
UE_API void UUAFRigVMAssetEditorData::BuildFunctionWrapperEvents(FAnimNextRigVMAssetCompileContext & InContext,const FRigVMCompileSettings & InSettings)
```

[Разбор связанной реализации](symbols-0343.md#sym-342453)

Комментарий исходника

```
Called during compilation to generate wrapper events for natively-callable RigVM functions
```

<a id="sym-342157"></a>

## UUAFRigVMAssetEditorData::GenerateCombinedPropertyBag

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 668 · prototype

```
UE_API FInstancedPropertyBag UUAFRigVMAssetEditorData::GenerateCombinedPropertyBag(const FRigVMCompileSettings & InSettings,const FAnimNextGetVariableCompileContext & InCompileContext) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342533)

Комментарий исходника

```
Generates a combined property bag consisting of all variables both internal and shared
```

<a id="sym-342158"></a>

## UUAFRigVMAssetEditorData::UpgradeDataInterfaces

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 671 · prototype

```
void UUAFRigVMAssetEditorData::UpgradeDataInterfaces()
```

[Разбор связанной реализации](symbols-0343.md#sym-342537)

Комментарий исходника

```
Serialization/post-load fixup for old data
```

<a id="sym-342159"></a>

## UUAFRigVMAssetEditorData::ConditionalPatchFunctionsOnLoad

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 674 · prototype

```
void UUAFRigVMAssetEditorData::ConditionalPatchFunctionsOnLoad()
```

[Разбор связанной реализации](symbols-0343.md#sym-342538)

Комментарий исходника

```
Conditionally calls PatchFunctionReferencesOnLoad and PatchFunctionsOnLoad on the RigVMClient
```

<a id="sym-342160"></a>

## UUAFRigVMAssetEditorData::SetVMRecompilationRequired

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetEditorData.h, строка 676 · prototype

```
void UUAFRigVMAssetEditorData::SetVMRecompilationRequired(bool bInIsRequired)
```

[Разбор связанной реализации](symbols-0343.md#sym-342471)

<a id="sym-342161"></a>

## UUAFRigVMAssetSchema::GetEdGraphSchemaClass

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetSchema.h, строка 17 · function

```
UClass * UUAFRigVMAssetSchema::GetEdGraphSchemaClass() const
```

Возвращает результат UAnimNextEdGraphSchema::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает UAnimNextEdGraphSchema::StaticClass()
```

<a id="sym-342162"></a>

## UUAFRigVMAssetSchema::SupportsNodeLayouts

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetSchema.h, строка 22 · function

```
bool UUAFRigVMAssetSchema::SupportsNodeLayouts(const URigVMGraph * InGraph) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–25

```
24 Возвращает true
```

<a id="sym-342163"></a>

## UUAFRigVMAssetSchema::UUAFRigVMAssetSchema

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetSchema.h, строка 28 · prototype

```
UE_API UUAFRigVMAssetSchema::UUAFRigVMAssetSchema()
```

[Разбор связанной реализации](symbols-0343.md#sym-342539)

<a id="sym-342164"></a>

## UUAFRigVMAssetSchema::ShouldPatchGraphSchema

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextRigVMAssetSchema.h, строка 30 · function

```
bool UUAFRigVMAssetSchema::ShouldPatchGraphSchema() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-342165"></a>

## UUAFSharedVariableNode::GetNodeSubTitle

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextSharedVariableNode.h, строка 28 · prototype

```
FString UUAFSharedVariableNode::GetNodeSubTitle() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342545)

Комментарий исходника

```
URigVMVariableNode interface
```

<a id="sym-342166"></a>

## UUAFSharedVariableNode::PostLoad

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextSharedVariableNode.h, строка 29 · prototype

```
void UUAFSharedVariableNode::PostLoad()
```

[Разбор связанной реализации](symbols-0343.md#sym-342540)

<a id="sym-342167"></a>

## UUAFSharedVariableNode::Serialize

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextSharedVariableNode.h, строка 30 · prototype

```
void UUAFSharedVariableNode::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0343.md#sym-342543)

<a id="sym-342168"></a>

## UUAFSharedVariableNode::UpdateCachedVariableGUID

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextSharedVariableNode.h, строка 33 · prototype

```
void UUAFSharedVariableNode::UpdateCachedVariableGUID()
```

[Разбор связанной реализации](symbols-0343.md#sym-342544)

<a id="sym-342169"></a>

## UAnimNextUnitNode::HasNonNativePins

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/AnimNextUnitNode.h, строка 20 · function

```
bool UAnimNextUnitNode::HasNonNativePins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–23

```
22 Возвращает true
```

<a id="sym-342170"></a>

## FAnimNextGetFunctionHeaderCompileContext::FAnimNextGetFunctionHeaderCompileContext

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Compilation/AnimNextGetFunctionHeaderCompileContext.h, строка 16 · prototype

```
UE_API FAnimNextGetFunctionHeaderCompileContext::FAnimNextGetFunctionHeaderCompileContext(FAnimNextRigVMAssetCompileContext & InCompilerContext)
```

[Разбор связанной реализации](symbols-0343.md#sym-342570)

<a id="sym-342171"></a>

## FAnimNextGetFunctionHeaderCompileContext::GetFunctionHeaders

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Compilation/AnimNextGetFunctionHeaderCompileContext.h, строка 20 · prototype

```
UE_API const TArray<FAnimNextProgrammaticFunctionHeader> & FAnimNextGetFunctionHeaderCompileContext::GetFunctionHeaders() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342571)

<a id="sym-342172"></a>

## FAnimNextGetFunctionHeaderCompileContext::AddUniqueFunctionHeader

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Compilation/AnimNextGetFunctionHeaderCompileContext.h, строка 21 · prototype

```
UE_API void FAnimNextGetFunctionHeaderCompileContext::AddUniqueFunctionHeader(const FAnimNextProgrammaticFunctionHeader & InFunctionHeader)
```

[Разбор связанной реализации](symbols-0343.md#sym-342572)

<a id="sym-342173"></a>

## FAnimNextGetFunctionHeaderCompileContext::GetOwningAssetEditorData

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Compilation/AnimNextGetFunctionHeaderCompileContext.h, строка 22 · prototype

```
UE_API const UUAFRigVMAssetEditorData * FAnimNextGetFunctionHeaderCompileContext::GetOwningAssetEditorData() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342573)

<a id="sym-342174"></a>

## FAnimNextGetGraphCompileContext::FAnimNextGetGraphCompileContext

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Compilation/AnimNextGetGraphCompileContext.h, строка 16 · prototype

```
UE_API FAnimNextGetGraphCompileContext::FAnimNextGetGraphCompileContext(FAnimNextRigVMAssetCompileContext & InCompilerContext)
```

[Разбор связанной реализации](symbols-0343.md#sym-342574)

<a id="sym-342175"></a>

## FAnimNextGetGraphCompileContext::GetFunctionHeaders

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Compilation/AnimNextGetGraphCompileContext.h, строка 20 · prototype

```
UE_API const TArray<FAnimNextProgrammaticFunctionHeader> & FAnimNextGetGraphCompileContext::GetFunctionHeaders() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342575)

<a id="sym-342176"></a>

## FAnimNextGetGraphCompileContext::GetProgrammaticGraphs

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Compilation/AnimNextGetGraphCompileContext.h, строка 22 · prototype

```
UE_API const TArray<URigVMGraph * > & FAnimNextGetGraphCompileContext::GetProgrammaticGraphs() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342576)

<a id="sym-342177"></a>

## FAnimNextGetGraphCompileContext::GetMutableProgrammaticGraphs

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Compilation/AnimNextGetGraphCompileContext.h, строка 23 · prototype

```
UE_API TArray<URigVMGraph * > & FAnimNextGetGraphCompileContext::GetMutableProgrammaticGraphs()
```

[Разбор связанной реализации](symbols-0343.md#sym-342577)

<a id="sym-342178"></a>

## FAnimNextGetGraphCompileContext::GetOwningAssetEditorData

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Compilation/AnimNextGetGraphCompileContext.h, строка 24 · prototype

```
UE_API const UUAFRigVMAssetEditorData * FAnimNextGetGraphCompileContext::GetOwningAssetEditorData() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342578)

<a id="sym-342179"></a>

## FAnimNextGetVariableCompileContext::FAnimNextGetVariableCompileContext

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Compilation/AnimNextGetVariableCompileContext.h, строка 16 · prototype

```
UE_API FAnimNextGetVariableCompileContext::FAnimNextGetVariableCompileContext(FAnimNextRigVMAssetCompileContext & InCompilerContext)
```

[Разбор связанной реализации](symbols-0343.md#sym-342579)

<a id="sym-342180"></a>

## FAnimNextGetVariableCompileContext::GetFunctionHeaders

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Compilation/AnimNextGetVariableCompileContext.h, строка 20 · prototype

```
UE_API const TArray<FAnimNextProgrammaticFunctionHeader> & FAnimNextGetVariableCompileContext::GetFunctionHeaders() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342580)

<a id="sym-342181"></a>

## FAnimNextGetVariableCompileContext::GetProgrammaticVariables

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Compilation/AnimNextGetVariableCompileContext.h, строка 22 · prototype

```
UE_API const TArray<FAnimNextProgrammaticVariable> & FAnimNextGetVariableCompileContext::GetProgrammaticVariables() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342581)

<a id="sym-342182"></a>

## FAnimNextGetVariableCompileContext::GetMutableProgrammaticVariables

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Compilation/AnimNextGetVariableCompileContext.h, строка 23 · prototype

```
UE_API TArray<FAnimNextProgrammaticVariable> & FAnimNextGetVariableCompileContext::GetMutableProgrammaticVariables()
```

[Разбор связанной реализации](symbols-0343.md#sym-342582)

<a id="sym-342183"></a>

## FAnimNextGetVariableCompileContext::GetOwningAssetEditorData

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Compilation/AnimNextGetVariableCompileContext.h, строка 24 · prototype

```
UE_API const UUAFRigVMAssetEditorData * FAnimNextGetVariableCompileContext::GetOwningAssetEditorData() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342583)

<a id="sym-342184"></a>

## FAnimNextGetVariableCompileContext::GetAssetCompileContext

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Compilation/AnimNextGetVariableCompileContext.h, строка 26 · prototype

```
UE_API const FAnimNextRigVMAssetCompileContext & FAnimNextGetVariableCompileContext::GetAssetCompileContext() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342584)

<a id="sym-342185"></a>

## FAnimNextProcessGraphCompileContext::FAnimNextProcessGraphCompileContext

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Compilation/AnimNextProcessGraphCompileContext.h, строка 16 · prototype

```
UE_API FAnimNextProcessGraphCompileContext::FAnimNextProcessGraphCompileContext(FAnimNextRigVMAssetCompileContext & InCompilerContext)
```

[Разбор связанной реализации](symbols-0343.md#sym-342585)

<a id="sym-342186"></a>

## FAnimNextProcessGraphCompileContext::GetAllGraphs

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Compilation/AnimNextProcessGraphCompileContext.h, строка 20 · prototype

```
UE_API const TArray<URigVMGraph * > & FAnimNextProcessGraphCompileContext::GetAllGraphs() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342586)

<a id="sym-342187"></a>

## FAnimNextProcessGraphCompileContext::GetMutableAllGraphs

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Compilation/AnimNextProcessGraphCompileContext.h, строка 21 · prototype

```
UE_API TArray<URigVMGraph * > & FAnimNextProcessGraphCompileContext::GetMutableAllGraphs()
```

[Разбор связанной реализации](symbols-0343.md#sym-342587)

<a id="sym-342188"></a>

## FAnimNextProcessGraphCompileContext::GetOwningAssetEditorData

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Compilation/AnimNextProcessGraphCompileContext.h, строка 22 · prototype

```
UE_API const UUAFRigVMAssetEditorData * FAnimNextProcessGraphCompileContext::GetOwningAssetEditorData() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342588)

<a id="sym-342189"></a>

## FAnimNextProgrammaticFunctionHeader::operator ==

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Compilation/AnimNextProgrammaticFunctionHeader.h, строка 18 · prototype

```
bool FAnimNextProgrammaticFunctionHeader::operator ==(const FAnimNextProgrammaticFunctionHeader & Other) const
```

Явное объявление · строки 18–18

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-342190"></a>

## FAnimNextRigVMAssetCompileContext::FAnimNextRigVMAssetCompileContext

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Compilation/AnimNextRigVMAssetCompileContext.h, строка 27 · function

```
FAnimNextRigVMAssetCompileContext::FAnimNextRigVMAssetCompileContext(const UUAFRigVMAssetEditorData * InOwningAssetEditorData)
```

AST · строки 27–30

```
28 Инициализирует — : OwningAssetEditorData(InOwningAssetEditorData)
29 Пустое тело функции.
```

<a id="sym-342191"></a>

## FAnimNextRigVMAssetCompileContext::Error

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Compilation/AnimNextRigVMAssetCompileContext.h, строка 34 · function

```
void FAnimNextRigVMAssetCompileContext::Error(UObject * Object,FTextFormat Format,ArgTypes...Args) const
```

AST · строки 34–37

```
36 Вызывает Message(EMessageSeverity::Error, Object, FText::Format(Format, Args...))
```

<a id="sym-342192"></a>

## FAnimNextRigVMAssetCompileContext::Error

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Compilation/AnimNextRigVMAssetCompileContext.h, строка 40 · function

```
void FAnimNextRigVMAssetCompileContext::Error(FTextFormat Format,ArgTypes...Args) const
```

AST · строки 40–43

```
42 Вызывает Message(EMessageSeverity::Error, OwningAssetEditorData, FText::Format(Format, Args...))
```

<a id="sym-342193"></a>

## FAnimNextRigVMAssetCompileContext::Warning

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Compilation/AnimNextRigVMAssetCompileContext.h, строка 46 · function

```
void FAnimNextRigVMAssetCompileContext::Warning(UObject * Object,FTextFormat Format,ArgTypes...Args) const
```

AST · строки 46–49

```
48 Вызывает Message(EMessageSeverity::Warning, Object, FText::Format(Format, Args...))
```

<a id="sym-342194"></a>

## FAnimNextRigVMAssetCompileContext::Warning

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Compilation/AnimNextRigVMAssetCompileContext.h, строка 52 · function

```
void FAnimNextRigVMAssetCompileContext::Warning(FTextFormat Format,ArgTypes...Args) const
```

AST · строки 52–55

```
54 Вызывает Message(EMessageSeverity::Warning, OwningAssetEditorData, FText::Format(Format, Args...))
```

<a id="sym-342195"></a>

## FAnimNextRigVMAssetCompileContext::Info

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Compilation/AnimNextRigVMAssetCompileContext.h, строка 58 · function

```
void FAnimNextRigVMAssetCompileContext::Info(UObject * Object,FTextFormat Format,ArgTypes...Args) const
```

AST · строки 58–61

```
60 Вызывает Message(EMessageSeverity::Info, Object, FText::Format(Format, Args...))
```

<a id="sym-342196"></a>

## FAnimNextRigVMAssetCompileContext::Info

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Compilation/AnimNextRigVMAssetCompileContext.h, строка 64 · function

```
void FAnimNextRigVMAssetCompileContext::Info(FTextFormat Format,ArgTypes...Args) const
```

AST · строки 64–67

```
66 Вызывает Message(EMessageSeverity::Info, OwningAssetEditorData, FText::Format(Format, Args...))
```

<a id="sym-342197"></a>

## FAnimNextRigVMAssetCompileContext::Message

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Compilation/AnimNextRigVMAssetCompileContext.h, строка 69 · prototype

```
UE_API void FAnimNextRigVMAssetCompileContext::Message(TSharedRef<FTokenizedMessage> InMessage) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342589)

<a id="sym-342198"></a>

## FAnimNextRigVMAssetCompileContext::Message

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Compilation/AnimNextRigVMAssetCompileContext.h, строка 72 · prototype

```
UE_API void FAnimNextRigVMAssetCompileContext::Message(EMessageSeverity::Type Severity,UObject * Object,const FText & Message) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342590)

<a id="sym-342199"></a>

## UAnimNextCategoryEntry::Initialize

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextCategoryEntry.h, строка 26 · prototype

```
void UAnimNextCategoryEntry::Initialize(UUAFRigVMAssetEditorData * InEditorData)
```

[Разбор связанной реализации](symbols-0343.md#sym-342591)

Комментарий исходника

```
UUAFRigVMAssetEntry interface
```

<a id="sym-342200"></a>

## UAnimNextCategoryEntry::GetEntryName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextCategoryEntry.h, строка 27 · function

```
FName UAnimNextCategoryEntry::GetEntryName() const
```

AST · строки 27–27

```
27 Возвращает CategoryName
```

<a id="sym-342201"></a>

## UAnimNextCategoryEntry::SetEntryName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextCategoryEntry.h, строка 28 · prototype

```
void UAnimNextCategoryEntry::SetEntryName(FName InName,bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342592)

<a id="sym-342202"></a>

## UAnimNextEventGraphEntry::GetEntryName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextEventGraphEntry.h, строка 48 · function

```
FName UAnimNextEventGraphEntry::GetEntryName() const
```

AST · строки 48–48

```
48 Возвращает GraphName
```

<a id="sym-342203"></a>

## UAnimNextEventGraphEntry::SetEntryName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextEventGraphEntry.h, строка 49 · prototype

```
void UAnimNextEventGraphEntry::SetEntryName(FName InName,bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342595)

<a id="sym-342204"></a>

## UAnimNextEventGraphEntry::GetDisplayName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextEventGraphEntry.h, строка 50 · prototype

```
FText UAnimNextEventGraphEntry::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342593)

<a id="sym-342205"></a>

## UAnimNextEventGraphEntry::GetDisplayNameTooltip

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextEventGraphEntry.h, строка 51 · prototype

```
FText UAnimNextEventGraphEntry::GetDisplayNameTooltip() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342594)

<a id="sym-342206"></a>

## UAnimNextEventGraphEntry::GetGraphName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextEventGraphEntry.h, строка 54 · prototype

```
const FName & UAnimNextEventGraphEntry::GetGraphName() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342596)

Комментарий исходника

```
IAnimNextRigVMGraphInterface interface
```

<a id="sym-342207"></a>

## UAnimNextEventGraphEntry::GetRigVMGraph

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextEventGraphEntry.h, строка 55 · prototype

```
URigVMGraph * UAnimNextEventGraphEntry::GetRigVMGraph() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342597)

<a id="sym-342208"></a>

## UAnimNextEventGraphEntry::GetEdGraph

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextEventGraphEntry.h, строка 56 · prototype

```
URigVMEdGraph * UAnimNextEventGraphEntry::GetEdGraph() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342598)

<a id="sym-342209"></a>

## UAnimNextEventGraphEntry::SetRigVMGraph

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextEventGraphEntry.h, строка 57 · prototype

```
void UAnimNextEventGraphEntry::SetRigVMGraph(URigVMGraph * InGraph)
```

[Разбор связанной реализации](symbols-0343.md#sym-342599)

<a id="sym-342210"></a>

## UAnimNextEventGraphEntry::SetEdGraph

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextEventGraphEntry.h, строка 58 · prototype

```
void UAnimNextEventGraphEntry::SetEdGraph(URigVMEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-0343.md#sym-342600)

<a id="sym-342211"></a>

## UUAFRigVMAssetEntry::Initialize

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextRigVMAssetEntry.h, строка 31 · prototype

```
UE_API void UUAFRigVMAssetEntry::Initialize(UUAFRigVMAssetEditorData * InEditorData)
```

[Разбор связанной реализации](symbols-0343.md#sym-342601)

Комментарий исходника

```
Binds delegates to owning editor data
```

<a id="sym-342212"></a>

## UUAFRigVMAssetEntry::HandleRigVMGraphModifiedEvent

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextRigVMAssetEntry.h, строка 34 · function

```
void UUAFRigVMAssetEntry::HandleRigVMGraphModifiedEvent(ERigVMGraphNotifType InNotifType,URigVMGraph * InGraph,UObject * InSubject)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-342213"></a>

## UUAFRigVMAssetEntry::GetEntryName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextRigVMAssetEntry.h, строка 37 · function

```
FName UUAFRigVMAssetEntry::GetEntryName() const
```

Границы Ctags · строки 37–40

```
40 Пустое тело функции.
```

<a id="sym-342214"></a>

## UUAFRigVMAssetEntry::GetDisplayName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextRigVMAssetEntry.h, строка 43 · function

```
FText UUAFRigVMAssetEntry::GetDisplayName() const
```

AST · строки 43–43

```
43 Возвращает FText::FromName(GetEntryName())
```

<a id="sym-342215"></a>

## UUAFRigVMAssetEntry::GetDisplayNameTooltip

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextRigVMAssetEntry.h, строка 46 · function

```
FText UUAFRigVMAssetEntry::GetDisplayNameTooltip() const
```

AST · строки 46–46

```
46 Возвращает FText::FromName(GetEntryName())
```

<a id="sym-342216"></a>

## UUAFRigVMAssetEntry::SetHiddenInOutliner

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextRigVMAssetEntry.h, строка 49 · function

```
void UUAFRigVMAssetEntry::SetHiddenInOutliner(bool bInHide)
```

Выполняет присваивание bHiddenInOutliner из bInHide. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–49

```
49 Записывает в bHiddenInOutliner значение bInHide
```

<a id="sym-342217"></a>

## UUAFRigVMAssetEntry::IsHiddenInOutliner

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextRigVMAssetEntry.h, строка 52 · function

```
bool UUAFRigVMAssetEntry::IsHiddenInOutliner() const
```

AST · строки 52–52

```
52 Возвращает bHiddenInOutliner
```

<a id="sym-342218"></a>

## UUAFRigVMAssetEntry::IsAsset

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextRigVMAssetEntry.h, строка 55 · prototype

```
UE_API bool UUAFRigVMAssetEntry::IsAsset() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342602)

Комментарий исходника

```
UObject interface
```

<a id="sym-342219"></a>

## UUAFRigVMAssetEntry::PostEditChangeProperty

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextRigVMAssetEntry.h, строка 57 · prototype

```
UE_API void UUAFRigVMAssetEntry::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0343.md#sym-342603)

<a id="sym-342220"></a>

## UUAFRigVMAssetEntry::PostTransacted

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextRigVMAssetEntry.h, строка 58 · prototype

```
UE_API void UUAFRigVMAssetEntry::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-0343.md#sym-342604)

<a id="sym-342221"></a>

## UUAFRigVMAssetEntry::PostEditUndo

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextRigVMAssetEntry.h, строка 59 · prototype

```
UE_API void UUAFRigVMAssetEntry::PostEditUndo()
```

[Разбор связанной реализации](symbols-0343.md#sym-342605)

<a id="sym-342222"></a>

## UUAFRigVMAssetEntry::BroadcastModified

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextRigVMAssetEntry.h, строка 63 · prototype

```
UE_API void UUAFRigVMAssetEntry::BroadcastModified(EAnimNextEditorDataNotifType InType)
```

[Разбор связанной реализации](symbols-0343.md#sym-342606)

<a id="sym-342223"></a>

## UUAFSharedVariablesEntry::Serialize

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextSharedVariablesEntry.h, строка 66 · prototype

```
void UUAFSharedVariablesEntry::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0343.md#sym-342607)

Комментарий исходника

```
UObject interface
```

<a id="sym-342224"></a>

## UUAFSharedVariablesEntry::PostLoad

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextSharedVariablesEntry.h, строка 67 · prototype

```
void UUAFSharedVariablesEntry::PostLoad()
```

[Разбор связанной реализации](symbols-0343.md#sym-342608)

<a id="sym-342225"></a>

## UUAFSharedVariablesEntry::Initialize

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextSharedVariablesEntry.h, строка 70 · prototype

```
void UUAFSharedVariablesEntry::Initialize(UUAFRigVMAssetEditorData * InEditorData)
```

[Разбор связанной реализации](symbols-0343.md#sym-342609)

Комментарий исходника

```
UUAFRigVMAssetEntry interface
```

<a id="sym-342226"></a>

## UUAFSharedVariablesEntry::GetEntryName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextSharedVariablesEntry.h, строка 71 · prototype

```
FName UUAFSharedVariablesEntry::GetEntryName() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342610)

<a id="sym-342227"></a>

## UUAFSharedVariablesEntry::SetEntryName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextSharedVariablesEntry.h, строка 72 · function

```
void UUAFSharedVariablesEntry::SetEntryName(FName InName,bool bSetupUndoRedo=true)
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-342228"></a>

## UUAFSharedVariablesEntry::GetDisplayName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextSharedVariablesEntry.h, строка 73 · prototype

```
FText UUAFSharedVariablesEntry::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342611)

<a id="sym-342229"></a>

## UUAFSharedVariablesEntry::GetDisplayNameTooltip

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextSharedVariablesEntry.h, строка 74 · prototype

```
FText UUAFSharedVariablesEntry::GetDisplayNameTooltip() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342612)

<a id="sym-342230"></a>

## UUAFSharedVariablesEntry::GetType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextSharedVariablesEntry.h, строка 77 · function

```
EAnimNextSharedVariablesType UUAFSharedVariablesEntry::GetType() const
```

AST · строки 77–80

```
79 Возвращает Type
```

<a id="sym-342231"></a>

## UUAFSharedVariablesEntry::SetAsset

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextSharedVariablesEntry.h, строка 83 · prototype

```
void UUAFSharedVariablesEntry::SetAsset(const UUAFSharedVariables * InAsset,bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342613)

Комментарий исходника

```
Set this entry to use an asset (rather than a struct)
```

<a id="sym-342232"></a>

## UUAFSharedVariablesEntry::SetRigVMAsset

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextSharedVariablesEntry.h, строка 86 · prototype

```
void UUAFSharedVariablesEntry::SetRigVMAsset(const IRigVMRuntimeAssetInterface * InRigVMAsset,bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342614)

Комментарий исходника

```
Set this entry to use an asset (rather than a struct)
```

<a id="sym-342233"></a>

## UUAFSharedVariablesEntry::GetAsset

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextSharedVariablesEntry.h, строка 89 · prototype

```
const UUAFSharedVariables * UUAFSharedVariablesEntry::GetAsset() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342615)

Комментарий исходника

```
Get the asset that this entry represents. If this entry uses a struct, this call will return nullptr
```

<a id="sym-342234"></a>

## UUAFSharedVariablesEntry::GetObjectPath

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextSharedVariablesEntry.h, строка 92 · prototype

```
FSoftObjectPath UUAFSharedVariablesEntry::GetObjectPath() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342616)

Комментарий исходника

```
Get the path to the asset/struct path that this entry represents, if any
```

<a id="sym-342235"></a>

## UUAFSharedVariablesEntry::SetStruct

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextSharedVariablesEntry.h, строка 95 · prototype

```
void UUAFSharedVariablesEntry::SetStruct(const UScriptStruct * InStruct,bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342617)

Комментарий исходника

```
Set this entry to use a struct (rather than an asset)
```

<a id="sym-342236"></a>

## UUAFSharedVariablesEntry::GetStruct

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextSharedVariablesEntry.h, строка 98 · prototype

```
const UScriptStruct * UUAFSharedVariablesEntry::GetStruct() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342618)

Комментарий исходника

```
Get the struct that this entry represents. If this entry uses an asset, this call will return nullptr
```

<a id="sym-342237"></a>

## UUAFSharedVariablesEntry::GetRigVMAsset

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextSharedVariablesEntry.h, строка 100 · function

```
const TScriptInterface<const IRigVMRuntimeAssetInterface> & UUAFSharedVariablesEntry::GetRigVMAsset() const
```

Границы Ctags · строки 100–100

```
100 Возвращает RigVMAsset
```

<a id="sym-342238"></a>

## UUAFSharedVariablesEntry::HandleAssetModified

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextSharedVariablesEntry.h, строка 103 · prototype

```
void UUAFSharedVariablesEntry::HandleAssetModified(UUAFRigVMAssetEditorData * InEditorData,EAnimNextEditorDataNotifType InType,UObject * InSubject)
```

[Разбор связанной реализации](symbols-0343.md#sym-342619)

Комментарий исходника

```
Recompiles this asset when the linked asset is modified
```

<a id="sym-342239"></a>

## UUAFSharedVariablesEntry::HandleAssetRequiresCompilation

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextSharedVariablesEntry.h, строка 106 · prototype

```
void UUAFSharedVariablesEntry::HandleAssetRequiresCompilation(TWeakObjectPtr<UUAFRigVMAssetEditorData> WeakEditorData) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342620)

Комментарий исходника

```
Marks this asset as requiring compilation when the linked asset is marked as such
```

<a id="sym-342240"></a>

## UUAFSharedVariablesEntry::HandlePatchComplete

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextSharedVariablesEntry.h, строка 110 · prototype

```
void UUAFSharedVariablesEntry::HandlePatchComplete()
```

[Разбор связанной реализации](symbols-0343.md#sym-342621)

Комментарий исходника

```
Recompiles this asset when live coding is run (potentially modifying the struct we reference)
```

<a id="sym-342241"></a>

## UAnimNextVariableEntry::UAnimNextVariableEntry

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextVariableEntry.h, строка 95 · prototype

```
UAnimNextVariableEntry::UAnimNextVariableEntry()
```

[Разбор связанной реализации](symbols-0343.md#sym-342622)

<a id="sym-342242"></a>

## UAnimNextVariableEntry::Serialize

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextVariableEntry.h, строка 98 · prototype

```
void UAnimNextVariableEntry::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0343.md#sym-342645)

Комментарий исходника

```
UObject interface
```

<a id="sym-342243"></a>

## UAnimNextVariableEntry::PostLoad

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextVariableEntry.h, строка 99 · prototype

```
void UAnimNextVariableEntry::PostLoad()
```

[Разбор связанной реализации](symbols-0343.md#sym-342646)

<a id="sym-342244"></a>

## UAnimNextVariableEntry::PostEditChangeProperty

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextVariableEntry.h, строка 101 · prototype

```
void UAnimNextVariableEntry::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0343.md#sym-342647)

<a id="sym-342245"></a>

## UAnimNextVariableEntry::GetExportType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextVariableEntry.h, строка 105 · prototype

```
FAnimNextParamType UAnimNextVariableEntry::GetExportType() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342623)

Комментарий исходника

```
IAnimNextRigVMExportInterface interface
```

<a id="sym-342246"></a>

## UAnimNextVariableEntry::GetExportName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextVariableEntry.h, строка 106 · prototype

```
FName UAnimNextVariableEntry::GetExportName() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342624)

<a id="sym-342247"></a>

## UAnimNextVariableEntry::GetExportAccessSpecifier

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextVariableEntry.h, строка 107 · prototype

```
EAnimNextExportAccessSpecifier UAnimNextVariableEntry::GetExportAccessSpecifier() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342625)

<a id="sym-342248"></a>

## UAnimNextVariableEntry::SetExportAccessSpecifier

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextVariableEntry.h, строка 108 · prototype

```
void UAnimNextVariableEntry::SetExportAccessSpecifier(EAnimNextExportAccessSpecifier InAccessSpecifier,bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342626)

<a id="sym-342249"></a>

## UAnimNextVariableEntry::GetEntryName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextVariableEntry.h, строка 111 · prototype

```
FName UAnimNextVariableEntry::GetEntryName() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342628)

Комментарий исходника

```
UUAFRigVMAssetEntry interface
```

<a id="sym-342250"></a>

## UAnimNextVariableEntry::SetEntryName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextVariableEntry.h, строка 112 · prototype

```
void UAnimNextVariableEntry::SetEntryName(FName InName,bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342642)

<a id="sym-342251"></a>

## UAnimNextVariableEntry::GetDisplayName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextVariableEntry.h, строка 113 · prototype

```
FText UAnimNextVariableEntry::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342643)

<a id="sym-342252"></a>

## UAnimNextVariableEntry::GetDisplayNameTooltip

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextVariableEntry.h, строка 114 · prototype

```
FText UAnimNextVariableEntry::GetDisplayNameTooltip() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342644)

<a id="sym-342253"></a>

## UAnimNextVariableEntry::GetType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextVariableEntry.h, строка 117 · prototype

```
FAnimNextParamType UAnimNextVariableEntry::GetType() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342627)

Комментарий исходника

```
IAnimNextRigVMVariableInterface interface
```

<a id="sym-342254"></a>

## UAnimNextVariableEntry::SetType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextVariableEntry.h, строка 118 · prototype

```
bool UAnimNextVariableEntry::SetType(const FAnimNextParamType & InType,bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342629)

<a id="sym-342255"></a>

## UAnimNextVariableEntry::GetVariableName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextVariableEntry.h, строка 119 · prototype

```
FName UAnimNextVariableEntry::GetVariableName() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342632)

<a id="sym-342256"></a>

## UAnimNextVariableEntry::SetVariableName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextVariableEntry.h, строка 120 · prototype

```
void UAnimNextVariableEntry::SetVariableName(FName InName,bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342633)

<a id="sym-342257"></a>

## UAnimNextVariableEntry::SetDefaultValue

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextVariableEntry.h, строка 121 · prototype

```
bool UAnimNextVariableEntry::SetDefaultValue(TConstArrayView<uint8> InValue,bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342630)

<a id="sym-342258"></a>

## UAnimNextVariableEntry::SetDefaultValueFromString

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextVariableEntry.h, строка 122 · prototype

```
bool UAnimNextVariableEntry::SetDefaultValueFromString(const FString & InDefaultValue,bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342631)

<a id="sym-342259"></a>

## UAnimNextVariableEntry::GetPropertyBag

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextVariableEntry.h, строка 123 · prototype

```
const FInstancedPropertyBag & UAnimNextVariableEntry::GetPropertyBag() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342634)

<a id="sym-342260"></a>

## UAnimNextVariableEntry::GetDefaultValue

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextVariableEntry.h, строка 124 · prototype

```
bool UAnimNextVariableEntry::GetDefaultValue(const FProperty * & OutProperty,TConstArrayView<uint8> & OutValue) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342635)

<a id="sym-342261"></a>

## UAnimNextVariableEntry::GetDefaultValueString

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextVariableEntry.h, строка 125 · prototype

```
bool UAnimNextVariableEntry::GetDefaultValueString(FString & OutValueString) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342636)

<a id="sym-342262"></a>

## UAnimNextVariableEntry::SetBindingType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextVariableEntry.h, строка 126 · prototype

```
void UAnimNextVariableEntry::SetBindingType(UScriptStruct * InBindingTypeStruct,bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342637)

<a id="sym-342263"></a>

## UAnimNextVariableEntry::SetBinding

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextVariableEntry.h, строка 127 · prototype

```
void UAnimNextVariableEntry::SetBinding(TInstancedStruct<FAnimNextVariableBindingData> && InBinding,bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342638)

<a id="sym-342264"></a>

## UAnimNextVariableEntry::GetBinding

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextVariableEntry.h, строка 128 · prototype

```
TConstStructView<FAnimNextVariableBindingData> UAnimNextVariableEntry::GetBinding() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342639)

<a id="sym-342265"></a>

## UAnimNextVariableEntry::GetVariableCategory

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextVariableEntry.h, строка 129 · prototype

```
FStringView UAnimNextVariableEntry::GetVariableCategory() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342640)

<a id="sym-342266"></a>

## UAnimNextVariableEntry::SetVariableCategory

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextVariableEntry.h, строка 130 · prototype

```
void UAnimNextVariableEntry::SetVariableCategory(FStringView InCategoryName,bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342641)

<a id="sym-342267"></a>

## UAnimNextVariableEntry::GetGuid

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextVariableEntry.h, строка 131 · function

```
const FGuid & UAnimNextVariableEntry::GetGuid() const
```

Границы Ctags · строки 131–131

```
131 Возвращает Guid
```

<a id="sym-342268"></a>

## UAnimNextVariableEntry::SetDefaultValue

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Entries/AnimNextVariableEntry.h, строка 135 · function

```
bool UAnimNextVariableEntry::SetDefaultValue(const ValueType & InValue,bool bSetupUndoRedo=true)
```

AST · строки 135–153

```
137 Объявляет — const FPropertyBagPropertyDesc* Desc = DefaultValue.FindPropertyDescByName(IUAFRigVMVariableInterface::ValueName);
138 Если (Desc == nullptr)
140   Вызывает UE_LOGFMT(LogAnimation, Error, "UAnimNextVariableEntry::SetDefaultValue: Could not find default value in property bag")
141   Возвращает false
144 Объявляет — FAnimNextParamType SuppliedType = FAnimNextParamType::GetType<ValueType>();
145 Объявляет — FAnimNextParamType InternalType = FAnimNextParamType(Desc->ValueType, Desc->ContainerTypes.GetFirstContainerType(), Desc->ValueTypeObject);
146 Если (SuppliedType != InternalType)
148   Вызывает UE_LOGFMT(LogAnimation, Error, "UAnimNextVariableEntry::SetDefaultValue: Mismatched types")
149   Возвращает false
152 Возвращает SetDefaultValue(TConstArrayView<uint8>((uint8*)&InValue, sizeof(ValueType)), bSetupUndoRedo)
```

<a id="sym-342269"></a>

## IUAFRigVMExportInterface::GetExportType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/IAnimNextRigVMExportInterface.h, строка 32 · prototype

```
FAnimNextParamType IUAFRigVMExportInterface::GetExportType() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-342270"></a>

## IUAFRigVMExportInterface::GetExportName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/IAnimNextRigVMExportInterface.h, строка 35 · prototype

```
FName IUAFRigVMExportInterface::GetExportName() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-342271"></a>

## IUAFRigVMExportInterface::GetExportAccessSpecifier

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/IAnimNextRigVMExportInterface.h, строка 38 · prototype

```
EAnimNextExportAccessSpecifier IUAFRigVMExportInterface::GetExportAccessSpecifier() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-342272"></a>

## IUAFRigVMExportInterface::SetExportAccessSpecifier

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/IAnimNextRigVMExportInterface.h, строка 41 · prototype

```
void IUAFRigVMExportInterface::SetExportAccessSpecifier(EAnimNextExportAccessSpecifier InAccessSpecifier,bool bSetupUndoRedo=true)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-342273"></a>

## IUAFRigVMGraphInterface::GetGraphName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/IAnimNextRigVMGraphInterface.h, строка 24 · prototype

```
const FName & IUAFRigVMGraphInterface::GetGraphName() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-342274"></a>

## IUAFRigVMGraphInterface::GetRigVMGraph

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/IAnimNextRigVMGraphInterface.h, строка 27 · prototype

```
URigVMGraph * IUAFRigVMGraphInterface::GetRigVMGraph() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-342275"></a>

## IUAFRigVMGraphInterface::GetEdGraph

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/IAnimNextRigVMGraphInterface.h, строка 30 · prototype

```
URigVMEdGraph * IUAFRigVMGraphInterface::GetEdGraph() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-342276"></a>

## IUAFRigVMGraphInterface::SetRigVMGraph

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/IAnimNextRigVMGraphInterface.h, строка 36 · prototype

```
void IUAFRigVMGraphInterface::SetRigVMGraph(URigVMGraph * InGraph)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-342277"></a>

## IUAFRigVMGraphInterface::SetEdGraph

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/IAnimNextRigVMGraphInterface.h, строка 39 · prototype

```
void IUAFRigVMGraphInterface::SetEdGraph(URigVMEdGraph * InGraph)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-342278"></a>

## UAnimNextEventGraphSchema::SupportsUnitFunction_NoLock

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Module/AnimNextEventGraphSchema.h, строка 15 · prototype

```
bool UAnimNextEventGraphSchema::SupportsUnitFunction_NoLock(URigVMController * InController,const FRigVMFunction * InUnitFunction,FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342653)

Комментарий исходника

```
URigVMSchema interface
```

<a id="sym-342279"></a>

## UUAFSystem_EditorData::GetExecuteContextStruct

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Module/AnimNextModule_EditorData.h, строка 57 · function

```
UScriptStruct * UUAFSystem_EditorData::GetExecuteContextStruct() const
```

Возвращает результат FAnimNextExecuteContext::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает FAnimNextExecuteContext::StaticStruct()
```

<a id="sym-342280"></a>

## UUAFSystem_EditorData::GetEntryClasses

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Module/AnimNextModule_EditorData.h, строка 58 · prototype

```
TConstArrayView<TSubclassOf<UUAFRigVMAssetEntry>> UUAFSystem_EditorData::GetEntryClasses() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342648)

<a id="sym-342281"></a>

## UUAFSystem_EditorData::OnPreCompileAsset

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Module/AnimNextModule_EditorData.h, строка 59 · prototype

```
void UUAFSystem_EditorData::OnPreCompileAsset(FRigVMCompileSettings & InSettings)
```

[Разбор связанной реализации](symbols-0343.md#sym-342649)

<a id="sym-342282"></a>

## UUAFSystem_EditorData::OnPreCompileGetProgrammaticGraphs

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Module/AnimNextModule_EditorData.h, строка 60 · prototype

```
void UUAFSystem_EditorData::OnPreCompileGetProgrammaticGraphs(const FRigVMCompileSettings & InSettings,FAnimNextGetGraphCompileContext & OutCompileContext)
```

[Разбор связанной реализации](symbols-0343.md#sym-342650)

<a id="sym-342283"></a>

## UUAFSystem_EditorData::OnPreCompileProcessGraphs

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Module/AnimNextModule_EditorData.h, строка 61 · prototype

```
void UUAFSystem_EditorData::OnPreCompileProcessGraphs(const FRigVMCompileSettings & InSettings,FAnimNextProcessGraphCompileContext & OutCompileContext)
```

[Разбор связанной реализации](symbols-0343.md#sym-342651)

<a id="sym-342284"></a>

## UUAFSystem_EditorData::CustomizeNewAssetEntry

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Module/AnimNextModule_EditorData.h, строка 62 · prototype

```
void UUAFSystem_EditorData::CustomizeNewAssetEntry(UUAFRigVMAssetEntry * InNewEntry) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342652)

<a id="sym-342285"></a>

## UE::UAF::UncookedOnly::FUtils::CompileVariables

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 60 · prototype

```
UE_API void UE::UAF::UncookedOnly::FUtils::CompileVariables(const FRigVMCompileSettings & InSettings,UUAFRigVMAsset * InAsset,FAnimNextGetVariableCompileContext & OutCompileContext)
```

[Разбор связанной реализации](symbols-0343.md#sym-342669)

<a id="sym-342286"></a>

## UE::UAF::UncookedOnly::FUtils::MakePropertyBagForEditorData

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 62 · prototype

```
UE_API FInstancedPropertyBag UE::UAF::UncookedOnly::FUtils::MakePropertyBagForEditorData(const UUAFRigVMAssetEditorData * InEditorData,const FAnimNextGetVariableCompileContext & InCompileContext)
```

[Разбор связанной реализации](symbols-0343.md#sym-342666)

<a id="sym-342287"></a>

## UE::UAF::UncookedOnly::FUtils::CompileVariableBindings

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 64 · prototype

```
UE_API void UE::UAF::UncookedOnly::FUtils::CompileVariableBindings(const FRigVMCompileSettings & InSettings,UUAFRigVMAsset * InAsset,TArray<URigVMGraph * > & OutGraphs)
```

[Разбор связанной реализации](symbols-0343.md#sym-342681)

<a id="sym-342288"></a>

## UE::UAF::UncookedOnly::FUtils::RecreateVM

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 66 · prototype

```
UE_API void UE::UAF::UncookedOnly::FUtils::RecreateVM(UUAFRigVMAsset * InAsset)
```

[Разбор связанной реализации](symbols-0343.md#sym-342665)

<a id="sym-342289"></a>

## UE::UAF::UncookedOnly::FUtils::GetAsset

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 69 · prototype

```
UE_API UUAFRigVMAsset * UE::UAF::UncookedOnly::FUtils::GetAsset(UUAFRigVMAssetEditorData * InEditorData)
```

[Разбор связанной реализации](symbols-0343.md#sym-342691)

Комментарий исходника

```
Get the corresponding asset from an asset's editor data (casts the outer appropriately)
```

<a id="sym-342290"></a>

## UE::UAF::UncookedOnly::FUtils::GetAsset

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 72 · function

```
AssetType * UE::UAF::UncookedOnly::FUtils::GetAsset(EditorDataType * InEditorData)
```

AST · строки 72–76

```
74 Операция — using NonConstEditorDataType = std::remove_const_t<EditorDataType>;
75 Возвращает CastChecked<AssetType>(GetAsset(const_cast<NonConstEditorDataType*>(InEditorData)))
```

<a id="sym-342291"></a>

## UE::UAF::UncookedOnly::FUtils::GetEditorData

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 79 · prototype

```
UE_API UUAFRigVMAssetEditorData * UE::UAF::UncookedOnly::FUtils::GetEditorData(UUAFRigVMAsset * InAsset)
```

[Разбор связанной реализации](symbols-0343.md#sym-342692)

Комментарий исходника

```
Get the corresponding editor data from an asset (casts the editor data appropriately)
```

<a id="sym-342292"></a>

## UE::UAF::UncookedOnly::FUtils::GetEditorData

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 80 · prototype

```
UE_API const UUAFRigVMAssetEditorData * UE::UAF::UncookedOnly::FUtils::GetEditorData(const UUAFRigVMAsset * InAsset)
```

[Разбор связанной реализации](symbols-0343.md#sym-342693)

<a id="sym-342293"></a>

## UE::UAF::UncookedOnly::FUtils::GetEditorData

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 83 · function

```
EditorDataType * UE::UAF::UncookedOnly::FUtils::GetEditorData(AssetType * InAsset)
```

AST · строки 83–87

```
85 Операция — using NonConstAssetType = std::remove_const_t<AssetType>;
86 Возвращает CastChecked<EditorDataType>(GetEditorData(const_cast<NonConstAssetType*>(InAsset)))
```

<a id="sym-342294"></a>

## UE::UAF::UncookedOnly::FUtils::GetParamTypeFromPinType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 93 · prototype

```
UE_API FAnimNextParamType UE::UAF::UncookedOnly::FUtils::GetParamTypeFromPinType(const FEdGraphPinType & InPinType)
```

[Разбор связанной реализации](symbols-0343.md#sym-342694)

Комментарий исходника

```
Get an AnimNext parameter type from an FEdGraphPinType.
Note that the returned handle may not be valid, so should be checked using IsValid() before use.
```

<a id="sym-342295"></a>

## UE::UAF::UncookedOnly::FUtils::GetPinTypeFromParamType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 99 · prototype

```
UE_API FEdGraphPinType UE::UAF::UncookedOnly::FUtils::GetPinTypeFromParamType(const FAnimNextParamType & InParamType)
```

[Разбор связанной реализации](symbols-0343.md#sym-342695)

Комментарий исходника

```
Get an FEdGraphPinType from an AnimNext parameter type/handle.
Note that the returned pin type may not be valid.
```

<a id="sym-342296"></a>

## UE::UAF::UncookedOnly::FUtils::GetRigVMArgTypeFromParamType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 105 · prototype

```
UE_API FRigVMTemplateArgumentType UE::UAF::UncookedOnly::FUtils::GetRigVMArgTypeFromParamType(const FAnimNextParamType & InParamType)
```

[Разбор связанной реализации](symbols-0343.md#sym-342696)

Комментарий исходника

```
Get an FRigVMTemplateArgumentType from an AnimNext parameter type/handle.
Note that the returned pin type may not be valid.
```

<a id="sym-342297"></a>

## UE::UAF::UncookedOnly::FUtils::SetupEventGraph

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 108 · prototype

```
UE_API void UE::UAF::UncookedOnly::FUtils::SetupEventGraph(URigVMController * InController,UScriptStruct * InEventStruct,FName InEventName=NAME_None,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0343.md#sym-342697)

Комментарий исходника

```
Set up a simple event graph
```

<a id="sym-342298"></a>

## UE::UAF::UncookedOnly::FUtils::GetExportedVariablesForAsset

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 111 · prototype

```
UE_API bool UE::UAF::UncookedOnly::FUtils::GetExportedVariablesForAsset(const FAssetData & InAsset,FAnimNextAssetRegistryExports & OutExports)
```

[Разбор связанной реализации](symbols-0343.md#sym-342700)

Комментарий исходника

```
Gets the variables that are exported to the asset registry for an asset
```

<a id="sym-342299"></a>

## UE::UAF::UncookedOnly::FUtils::GetExportedVariablesFromAssetRegistry

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 114 · prototype

```
UE_API bool UE::UAF::UncookedOnly::FUtils::GetExportedVariablesFromAssetRegistry(TMap<FAssetData,FAnimNextAssetRegistryExports> & OutExports)
```

[Разбор связанной реализации](symbols-0343.md#sym-342701)

Комментарий исходника

```
Gets all the variables that are exported to the asset registry
```

<a id="sym-342300"></a>

## UE::UAF::UncookedOnly::FUtils::GetExportsOfTypeForAsset

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 117 · function

```
bool UE::UAF::UncookedOnly::FUtils::GetExportsOfTypeForAsset(const FAssetData & InAsset,FAnimNextAssetRegistryExports & OutExports)
```

AST · строки 117–136

```
119 Объявляет — const int32 StartNum = OutExports.Exports.Num();
120 Объявляет — FAnimNextAssetRegistryExports AssetExports;
121 Объявляет — const FString TagValue = InAsset.GetTagValueRef<FString>(UE::UAF::ExportsAnimNextAssetRegistryTag);
122 Если (FAnimNextAssetRegistryExports::StaticStruct()->ImportText(*TagValue, &AssetExports, nullptr, PPF_None, nullptr, FAnimNextAssetRegistryExports::StaticStruct()->GetName()) != nullptr)
124   Вызывает Algo::TransformIf(AssetExports.Exports, OutExports.Exports, [](const FAnimNextExport& Export) { return Export.Data.GetScriptStruct() == ExportDataType::StaticStruct(); }, [](const FAnimNextExport& Export) { return Export; })
135 Возвращает OutExports.Exports.Num() > StartNum
```

<a id="sym-342301"></a>

## UE::UAF::UncookedOnly::FUtils::GetExportsOfTypeForAsset::__anon9a18b51b0102

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 126 · function

```
UE::UAF::UncookedOnly::FUtils::GetExportsOfTypeForAsset::__anon9a18b51b0102(const FAnimNextExport& Export)
```

Лямбда AST · строки 126–128

```
125 Захват лямбды — []
127 Возвращает Export.Data.GetScriptStruct() == ExportDataType::StaticStruct()
```

<a id="sym-342302"></a>

## UE::UAF::UncookedOnly::FUtils::GetExportsOfTypeForAsset::__anon9a18b51b0202

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 130 · function

```
UE::UAF::UncookedOnly::FUtils::GetExportsOfTypeForAsset::__anon9a18b51b0202(const FAnimNextExport& Export)
```

Лямбда AST · строки 130–132

```
129 Захват лямбды — []
131 Возвращает Export
```

<a id="sym-342303"></a>

## UE::UAF::UncookedOnly::FUtils::GetExportsOfTypeFromAssetRegistry

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 139 · function

```
bool UE::UAF::UncookedOnly::FUtils::GetExportsOfTypeFromAssetRegistry(TMap<FAssetData,FAnimNextAssetRegistryExports> & OutExports)
```

AST · строки 139–164

```
141 Объявляет — TArray<FAssetData> AssetData;
142 Вызывает IAssetRegistry::GetChecked().GetAssetsByTags({UE::UAF::ExportsAnimNextAssetRegistryTag}, AssetData)
144 Перебор — for (const FAssetData& Asset : AssetData)
146   Объявляет — const FString TagValue = Asset.GetTagValueRef<FString>(UE::UAF::ExportsAnimNextAssetRegistryTag);
147   Объявляет — FAnimNextAssetRegistryExports AssetExports;
148   Если (FAnimNextAssetRegistryExports::StaticStruct()->ImportText(*TagValue, &AssetExports, nullptr, PPF_None, nullptr, FAnimNextAssetRegistryExports::StaticStruct()->GetName()) != nullptr)
150     Объявляет — FAnimNextAssetRegistryExports& Export = OutExports.Add(Asset);
151     Вызывает Algo::TransformIf(AssetExports.Exports, Export.Exports, [](const FAnimNextExport& Export) { return Export.Data.GetScriptStruct() == ExportDataType::StaticStruct(); }, [](const FAnimNextExport& Export) { return Export; })
163 Возвращает OutExports.Num() > 0
```

<a id="sym-342304"></a>

## UE::UAF::UncookedOnly::FUtils::GetExportsOfTypeFromAssetRegistry::__anon9a18b51b0302

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 153 · function

```
UE::UAF::UncookedOnly::FUtils::GetExportsOfTypeFromAssetRegistry::__anon9a18b51b0302(const FAnimNextExport& Export)
```

Лямбда AST · строки 153–155

```
152 Захват лямбды — []
154 Возвращает Export.Data.GetScriptStruct() == ExportDataType::StaticStruct()
```

<a id="sym-342305"></a>

## UE::UAF::UncookedOnly::FUtils::GetExportsOfTypeFromAssetRegistry::__anon9a18b51b0402

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 157 · function

```
UE::UAF::UncookedOnly::FUtils::GetExportsOfTypeFromAssetRegistry::__anon9a18b51b0402(const FAnimNextExport& Export)
```

Лямбда AST · строки 157–159

```
156 Захват лямбды — []
158 Возвращает Export
```

<a id="sym-342306"></a>

## UE::UAF::UncookedOnly::FUtils::GetAssetVariableExports

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 166 · prototype

```
void UE::UAF::UncookedOnly::FUtils::GetAssetVariableExports(const UUAFRigVMAssetEditorData * EditorData,FAnimNextAssetRegistryExports & OutExports,FAssetRegistryTagsContext Context)
```

[Разбор связанной реализации](symbols-0343.md#sym-342706)

<a id="sym-342307"></a>

## UE::UAF::UncookedOnly::FUtils::GetExportedFunctionsFromAssetRegistry

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 169 · prototype

```
UE_API bool UE::UAF::UncookedOnly::FUtils::GetExportedFunctionsFromAssetRegistry(FName Tag,TMap<FAssetData,FRigVMGraphFunctionHeaderArray> & OutExports)
```

[Разбор связанной реализации](symbols-0343.md#sym-342704)

Комментарий исходника

```
Gets all the functions that are exported to the asset registry for the specified Tag
```

<a id="sym-342308"></a>

## UE::UAF::UncookedOnly::FUtils::GetAssetFunctions

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 172 · prototype

```
void UE::UAF::UncookedOnly::FUtils::GetAssetFunctions(const UUAFRigVMAssetEditorData * InEditorData,FRigVMGraphFunctionHeaderArray & OutExports)
```

[Разбор связанной реализации](symbols-0343.md#sym-342702)

Комментарий исходника

```
Gets the exported public functions that are used by a RigVM asset
```

<a id="sym-342309"></a>

## UE::UAF::UncookedOnly::FUtils::GetAssetPrivateFunctions

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 175 · prototype

```
UE_API void UE::UAF::UncookedOnly::FUtils::GetAssetPrivateFunctions(const UUAFRigVMAssetEditorData * InEditorData,FRigVMGraphFunctionHeaderArray & OutExports)
```

[Разбор связанной реализации](symbols-0343.md#sym-342703)

Комментарий исходника

```
Gets the non-exported private functions that are used by a RigVM asset
```

<a id="sym-342310"></a>

## UE::UAF::UncookedOnly::FUtils::GetAssetWorkspaceExports

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 179 · prototype

```
UE_API void UE::UAF::UncookedOnly::FUtils::GetAssetWorkspaceExports(const UUAFRigVMAssetEditorData * EditorData,FWorkspaceOutlinerItemExports & OutExports,FAssetRegistryTagsContext Context)
```

[Разбор связанной реализации](symbols-0343.md#sym-342709)

Комментарий исходника

```
Gets the asset-registry information needed for representing the contained data into the Workspace Outliner
Note: We pass parent as index to avoid the ref from being invalidated due to realloc as the export array grows recursively
```

<a id="sym-342311"></a>

## UE::UAF::UncookedOnly::FUtils::FindVariableType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 184 · prototype

```
UE_API FAnimNextParamType UE::UAF::UncookedOnly::FUtils::FindVariableType(const FAnimNextVariableReference & InVariableReference)
```

[Разбор связанной реализации](symbols-0343.md#sym-342698)

Комментарий исходника

```
Attempts to determine the type from a variable name & asset/struct path
If the name cannot be found, the returned type will be invalid
Note that this is expensive and can query the asset registry
```

<a id="sym-342312"></a>

## UE::UAF::UncookedOnly::FUtils::FindVariableType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 185 · prototype

```
UE_API FAnimNextParamType UE::UAF::UncookedOnly::FUtils::FindVariableType(const FAnimNextSoftVariableReference & InSoftVariableReference)
```

[Разбор связанной реализации](symbols-0343.md#sym-342699)

<a id="sym-342313"></a>

## UE::UAF::UncookedOnly::FUtils::GetFunctionLibraryDisplayName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 188 · prototype

```
UE_API const FText & UE::UAF::UncookedOnly::FUtils::GetFunctionLibraryDisplayName()
```

[Разбор связанной реализации](symbols-0343.md#sym-342722)

Комментарий исходника

```
Returns an user friendly name for the Function Library
```

<a id="sym-342314"></a>

## UE::UAF::UncookedOnly::FUtils::OpenProgrammaticGraphs

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 191 · prototype

```
UE_API void UE::UAF::UncookedOnly::FUtils::OpenProgrammaticGraphs(UUAFRigVMAssetEditorData * InEditorData,const TArray<URigVMGraph * > & ProgrammaticGraphs)
```

[Разбор связанной реализации](symbols-0343.md#sym-342723)

<a id="sym-342315"></a>

## UE::UAF::UncookedOnly::FUtils::MakeFunctionWrapperVariableName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 195 · prototype

```
UE_API FString UE::UAF::UncookedOnly::FUtils::MakeFunctionWrapperVariableName(FName InFunctionName,FName InVariableName)
```

[Разбор связанной реализации](symbols-0343.md#sym-342724)

Комментарий исходника

```
Make a variable name that we use as a wrapper for a function param or return
```

<a id="sym-342316"></a>

## UE::UAF::UncookedOnly::FUtils::MakeFunctionWrapperEventName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 198 · prototype

```
UE_API FString UE::UAF::UncookedOnly::FUtils::MakeFunctionWrapperEventName(FName InFunctionName)
```

[Разбор связанной реализации](symbols-0343.md#sym-342725)

Комментарий исходника

```
Make an event name that we use as a wrapper to call RigVM functions
```

<a id="sym-342317"></a>

## UE::UAF::UncookedOnly::FUtils::GetVariableNames

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 201 · prototype

```
UE_API void UE::UAF::UncookedOnly::FUtils::GetVariableNames(UUAFRigVMAssetEditorData * InEditorData,TArray<FName> & OutVariableNames,bool bRecursive=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342726)

Комментарий исходника

```
Returns all unique variable names found within provided editor data, optionally recursing into SharedVariable entries
```

<a id="sym-342318"></a>

## UE::UAF::UncookedOnly::FUtils::GetValidVariableName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 204 · prototype

```
UE_API FName UE::UAF::UncookedOnly::FUtils::GetValidVariableName(UUAFRigVMAssetEditorData * InEditorData,FName InBaseName)
```

[Разбор связанной реализации](symbols-0343.md#sym-342727)

Комментарий исходника

```
Return valid variable FName within the context of the provided EditorData (recurses into SharedVariable entries as well)
```

<a id="sym-342319"></a>

## UE::UAF::UncookedOnly::FUtils::GetValidVariableName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 207 · prototype

```
UE_API FName UE::UAF::UncookedOnly::FUtils::GetValidVariableName(FName InBaseName,const TArrayView<FName> ExistingNames)
```

[Разбор связанной реализации](symbols-0343.md#sym-342728)

Комментарий исходника

```
Return valid variable FName within the context of the provided set of existing variable names
```

<a id="sym-342320"></a>

## UE::UAF::UncookedOnly::FUtils::DeleteVariable

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 210 · prototype

```
UE_API void UE::UAF::UncookedOnly::FUtils::DeleteVariable(UAnimNextVariableEntry * VariableEntry,bool bSetupUndoRedo=true,bool bPrintPythonCommands=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342730)

Комментарий исходника

```
Deletes the provided variable entry from its editor data, removing any references across the project its assets
```

<a id="sym-342321"></a>

## UE::UAF::UncookedOnly::FUtils::RenameVariable

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 213 · prototype

```
UE_API void UE::UAF::UncookedOnly::FUtils::RenameVariable(UAnimNextVariableEntry * VariableEntry,const FName NewName,bool bSetupUndoRedo=true,bool bPrintPythonCommands=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342731)

Комментарий исходника

```
Deletes the provided variable entry from its editor data, renaming any references across the project its assets to reference it by the NewName
```

<a id="sym-342322"></a>

## UE::UAF::UncookedOnly::FUtils::MoveVariableToAsset

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 216 · prototype

```
UE_API UAnimNextVariableEntry * UE::UAF::UncookedOnly::FUtils::MoveVariableToAsset(UAnimNextVariableEntry * VariableEntry,UUAFRigVMAsset * NewOuter,bool bSetupUndoRedo=true,bool bPrintPythonCommands=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342732)

Комментарий исходника

```
Moves the provided variable entry from its editor data to the NewOuter, replacing any references across the project its assets to reference it by its new outer asset
```

<a id="sym-342323"></a>

## UE::UAF::UncookedOnly::FUtils::SetVariableType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 219 · prototype

```
UE_API void UE::UAF::UncookedOnly::FUtils::SetVariableType(UAnimNextVariableEntry * VariableEntry,const FAnimNextParamType NewType,bool bSetupUndoRedo=true,bool bPrintPythonCommands=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342733)

Комментарий исходника

```
Changes the provided variable entry its data type, replacing any references across the project to reference using its new data type
```

<a id="sym-342324"></a>

## UE::UAF::UncookedOnly::FUtils::ReplaceVariableReferences

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 222 · prototype

```
UE_API void UE::UAF::UncookedOnly::FUtils::ReplaceVariableReferences(UUAFRigVMAssetEditorData * InEditorData,const FAnimNextSoftVariableReference & ReferenceToFind,const FAnimNextSoftVariableReference & ReferenceToReplaceWith,bool bForceReplace=false,bool bSetupUndoRedo=true,bool bPrintPythonCommands=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342734)

Комментарий исходника

```
Replaces the provided variable reference with ReferenceToReplaceWith within the context of InEditorData
```

<a id="sym-342325"></a>

## UE::UAF::UncookedOnly::FUtils::ReplaceVariableReferencesAcrossProject

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 225 · prototype

```
UE_API void UE::UAF::UncookedOnly::FUtils::ReplaceVariableReferencesAcrossProject(const FAnimNextSoftVariableReference & ReferenceToFind,const FAnimNextSoftVariableReference & ReferenceToReplaceWith,bool bForceLoadAssets=false,bool bForceReplace=false,bool bSetupUndoRedo=true,bool bPrintPythonCommands=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342737)

Комментарий исходника

```
Replaces the provided variable reference with ReferenceToReplaceWith within the context of the project
```

<a id="sym-342326"></a>

## UE::UAF::UncookedOnly::FUtils::GenerateScriptStructPropertyGUID

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 228 · prototype

```
UE_API FGuid UE::UAF::UncookedOnly::FUtils::GenerateScriptStructPropertyGUID(const FProperty * Property)
```

[Разбор связанной реализации](symbols-0343.md#sym-342738)

Комментарий исходника

```
Generates a deterministic GUID provided a UStruct FProperty entry
```

<a id="sym-342327"></a>

## UE::UAF::UncookedOnly::FUtils::CanAddSharedVariablesReference

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 231 · prototype

```
UE_API bool UE::UAF::UncookedOnly::FUtils::CanAddSharedVariablesReference(UUAFRigVMAssetEditorData * InEditorData,const UUAFSharedVariables * InSharedVariables,FString * OutErrorMessage=nullptr)
```

[Разбор связанной реализации](symbols-0343.md#sym-342684)

Комментарий исходника

```
Returns whether or not it is valid to add InSharedVariables to InEditorData, and if not OutErrorMessage will contain the reasoning
```

<a id="sym-342328"></a>

## UE::UAF::UncookedOnly::FUtils::RemoveSharedVariablesReference

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 234 · prototype

```
UE_API bool UE::UAF::UncookedOnly::FUtils::RemoveSharedVariablesReference(UUAFRigVMAssetEditorData * EditorData,const FSoftObjectPath & SharedVariablesPath)
```

[Разбор связанной реализации](symbols-0343.md#sym-342686)

Комментарий исходника

```
Removes a SharedVariable reference from the provided EditorData, and ensures that any references to variables within the SharedVariables are replaced
```

<a id="sym-342329"></a>

## UE::UAF::UncookedOnly::FUtils::MakeFunctionExport

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 237 · prototype

```
UE_API FWorkspaceOutlinerItemExport UE::UAF::UncookedOnly::FUtils::MakeFunctionExport(const URigVMLibraryNode * FunctionNode,const FWorkspaceOutlinerItemExport & ParentExport)
```

[Разбор связанной реализации](symbols-0343.md#sym-342688)

Комментарий исходника

```
Generate a (function) workspace export for the provided URigVMLibraryNode
```

<a id="sym-342330"></a>

## UE::UAF::UncookedOnly::FUtils::MakeCollapsedGraphExport

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 240 · prototype

```
UE_API FWorkspaceOutlinerItemExport UE::UAF::UncookedOnly::FUtils::MakeCollapsedGraphExport(const URigVMCollapseNode * CollapseNode,const FWorkspaceOutlinerItemExport & ParentExport)
```

[Разбор связанной реализации](symbols-0343.md#sym-342689)

Комментарий исходника

```
Generate a (collapse graph) workspace export for the provided URigVMCollapseNode
```

<a id="sym-342331"></a>

## UE::UAF::UncookedOnly::FUtils::MakeAssetReferenceExport

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 243 · prototype

```
UE_API FWorkspaceOutlinerItemExport UE::UAF::UncookedOnly::FUtils::MakeAssetReferenceExport(const FSoftObjectPath & ReferencedAssetPath,const FWorkspaceOutlinerItemExport & ParentExport,bool bShouldExpand=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342690)

Комментарий исходника

```
Generate a (asset reference) workspace export for the provided asset path
```

<a id="sym-342332"></a>

## UE::UAF::UncookedOnly::FUtils::GetExternalVariables

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 245 · prototype

```
UE_API void UE::UAF::UncookedOnly::FUtils::GetExternalVariables(const UUAFRigVMAssetEditorData * EditorData,TArray<FRigVMExternalVariable> & OutVariables)
```

[Разбор связанной реализации](symbols-0343.md#sym-342674)

<a id="sym-342333"></a>

## UE::UAF::UncookedOnly::FUtils::ParseVariableReferenceFromPin

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 248 · prototype

```
UE_API FAnimNextVariableReference UE::UAF::UncookedOnly::FUtils::ParseVariableReferenceFromPin(const UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-0343.md#sym-342739)

Комментарий исходника

```
Parse a FAnimNextVariableReference from a pin's default value. Returns the parsed reference (may be None/invalid).
```

<a id="sym-342334"></a>

## UE::UAF::UncookedOnly::FUtils::PreloadVariableReferenceAssets

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 251 · prototype

```
UE_API void UE::UAF::UncookedOnly::FUtils::PreloadVariableReferenceAssets(const UEdGraphPin * InVariablePin)
```

[Разбор связанной реализации](symbols-0343.md#sym-342740)

Комментарий исходника

```
Preload assets referenced by a variable reference pin. Call from PreloadRequiredAssets.
```

<a id="sym-342335"></a>

## UE::UAF::UncookedOnly::FUtils::GetInternalVariables

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 254 · prototype

```
void UE::UAF::UncookedOnly::FUtils::GetInternalVariables(const UUAFRigVMAssetEditorData * EditorData,TArray<FRigVMExternalVariable> & OutVariables)
```

[Разбор связанной реализации](symbols-0343.md#sym-342676)

<a id="sym-342336"></a>

## UE::UAF::UncookedOnly::FUtils::CompileVariableBindingsInternal

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 256 · prototype

```
UE_API void UE::UAF::UncookedOnly::FUtils::CompileVariableBindingsInternal(const FRigVMCompileSettings & InSettings,UUAFRigVMAsset * InAsset,TArray<URigVMGraph * > & OutGraphs,bool bInThreadSafe)
```

[Разбор связанной реализации](symbols-0343.md#sym-342682)

<a id="sym-342337"></a>

## UE::UAF::UncookedOnly::FUtils::GetSubGraphWorkspaceExportsRecursive

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 258 · prototype

```
void UE::UAF::UncookedOnly::FUtils::GetSubGraphWorkspaceExportsRecursive(const UUAFRigVMAssetEditorData * EditorData,FWorkspaceOutlinerItemExports & OutExports,const FWorkspaceOutlinerItemExport & RootExport,int32 ParentExportIndex,URigVMEdGraph * RigVMEdGraph,FAssetRegistryTagsContext Context)
```

[Разбор связанной реализации](symbols-0343.md#sym-342719)

<a id="sym-342338"></a>

## UE::UAF::UncookedOnly::FUtils::GetAssetVariableExports

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 261 · prototype

```
void UE::UAF::UncookedOnly::FUtils::GetAssetVariableExports(const UUAFRigVMAssetEditorData * EditorData,TSet<FAnimNextExport> & OutExports,FAssetRegistryTagsContext Context,EAnimNextExportedVariableFlags InFlags=EAnimNextExportedVariableFlags::NoFlags)
```

[Разбор связанной реализации](symbols-0343.md#sym-342707)

Комментарий исходника

```
Gets the exported variables that are used by a RigVM asset
```

<a id="sym-342339"></a>

## UE::UAF::UncookedOnly::FUtils::GetStructVariableExports

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 263 · prototype

```
void UE::UAF::UncookedOnly::FUtils::GetStructVariableExports(const UScriptStruct * Struct,TSet<FAnimNextExport> & OutExports)
```

[Разбор связанной реализации](symbols-0343.md#sym-342708)

<a id="sym-342340"></a>

## UE::UAF::UncookedOnly::FUtils::GetSubGraphVariableExportsRecursive

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 264 · prototype

```
void UE::UAF::UncookedOnly::FUtils::GetSubGraphVariableExportsRecursive(const URigVMEdGraph * RigVMEdGraph,TSet<FAnimNextExport> & OutExports)
```

[Разбор связанной реализации](symbols-0343.md#sym-342721)

<a id="sym-342341"></a>

## UE::UAF::UncookedOnly::FUtils::ProcessPinAssetReferences

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 265 · prototype

```
void UE::UAF::UncookedOnly::FUtils::ProcessPinAssetReferences(const URigVMPin * InPin,FWorkspaceOutlinerItemExports & OutExports,const FWorkspaceOutlinerItemExport & RootExport,int32 ParentExportIndex)
```

[Разбор связанной реализации](symbols-0343.md#sym-342715)

<a id="sym-342342"></a>

## UE::UAF::UncookedOnly::FUtils::RetrieveReferencedSharedVariableSources

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/UncookedOnlyUtils.h, строка 266 · prototype

```
void UE::UAF::UncookedOnly::FUtils::RetrieveReferencedSharedVariableSources(const UUAFRigVMAsset * InAsset,TSet<const UUAFRigVMAsset * > & ReferencedVariableAssets,TSet<const UScriptStruct * > & ReferencedVariableStructs,TSet<TScriptInterface<const IRigVMRuntimeAssetInterface>> & ReferencedVariableRigVMAssets)
```

[Разбор связанной реализации](symbols-0343.md#sym-342679)

<a id="sym-342343"></a>

## UUAFSharedVariables_EditorData::GetExecuteContextStruct

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Variables/AnimNextSharedVariables_EditorData.h, строка 27 · function

```
UScriptStruct * UUAFSharedVariables_EditorData::GetExecuteContextStruct() const
```

Возвращает результат FAnimNextExecuteContext::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает FAnimNextExecuteContext::StaticStruct()
```

<a id="sym-342344"></a>

## UUAFSharedVariables_EditorData::GetEntryClasses

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Variables/AnimNextSharedVariables_EditorData.h, строка 28 · prototype

```
UE_API TConstArrayView<TSubclassOf<UUAFRigVMAssetEntry>> UUAFSharedVariables_EditorData::GetEntryClasses() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342753)

<a id="sym-342345"></a>

## UUAFSharedVariables_EditorData::CustomizeNewAssetEntry

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Variables/AnimNextSharedVariables_EditorData.h, строка 29 · prototype

```
UE_API void UUAFSharedVariables_EditorData::CustomizeNewAssetEntry(UUAFRigVMAssetEntry * InNewEntry) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342754)

<a id="sym-342346"></a>

## FAnimNextUniversalObjectLocatorBindingData::IsValid

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Variables/AnimNextUniversalObjectLocatorBindingData.h, строка 47 · function

```
bool FAnimNextUniversalObjectLocatorBindingData::IsValid() const
```

AST · строки 47–50

```
49 Возвращает !Locator.IsEmpty()
```

<a id="sym-342347"></a>

## FAnimNextUniversalObjectLocatorBindingData::IsThreadSafe

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Variables/AnimNextUniversalObjectLocatorBindingData.h, строка 54 · prototype

```
bool FAnimNextUniversalObjectLocatorBindingData::IsThreadSafe() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342755)

Комментарий исходника

```
Check if this binding data is safe to execute on a worker thread
```

<a id="sym-342348"></a>

## UK2Node_AnimNextComponentSetVariable::UK2Node_AnimNextComponentSetVariable

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Variables/K2Node_AnimNextComponentSetVariable.h, строка 15 · prototype

```
UK2Node_AnimNextComponentSetVariable::UK2Node_AnimNextComponentSetVariable()
```

[Разбор связанной реализации](symbols-0343.md#sym-342760)

<a id="sym-342349"></a>

## UK2Node_AnimNextComponentSetVariable::ReconstructNode

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Variables/K2Node_AnimNextComponentSetVariable.h, строка 19 · prototype

```
void UK2Node_AnimNextComponentSetVariable::ReconstructNode()
```

[Разбор связанной реализации](symbols-0343.md#sym-342761)

Комментарий исходника

```
//~ Begin UEdGraphNode Interface.
```

<a id="sym-342350"></a>

## UK2Node_AnimNextComponentSetVariable::PinDefaultValueChanged

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Variables/K2Node_AnimNextComponentSetVariable.h, строка 20 · prototype

```
void UK2Node_AnimNextComponentSetVariable::PinDefaultValueChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0343.md#sym-342762)

<a id="sym-342351"></a>

## UK2Node_AnimNextComponentSetVariable::PinConnectionListChanged

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Variables/K2Node_AnimNextComponentSetVariable.h, строка 21 · prototype

```
void UK2Node_AnimNextComponentSetVariable::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0343.md#sym-342763)

<a id="sym-342352"></a>

## UK2Node_AnimNextComponentSetVariable::GetMenuActions

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Variables/K2Node_AnimNextComponentSetVariable.h, строка 25 · prototype

```
void UK2Node_AnimNextComponentSetVariable::GetMenuActions(FBlueprintActionDatabaseRegistrar & InActionRegistrar) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342767)

Комментарий исходника

```
~ Begin K2Node Interface
```

<a id="sym-342353"></a>

## UK2Node_AnimNextComponentSetVariable::ValidateNodeDuringCompilation

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Variables/K2Node_AnimNextComponentSetVariable.h, строка 26 · prototype

```
void UK2Node_AnimNextComponentSetVariable::ValidateNodeDuringCompilation(FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342766)

<a id="sym-342354"></a>

## UK2Node_AnimNextComponentSetVariable::PreloadRequiredAssets

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Variables/K2Node_AnimNextComponentSetVariable.h, строка 27 · prototype

```
void UK2Node_AnimNextComponentSetVariable::PreloadRequiredAssets()
```

[Разбор связанной реализации](symbols-0343.md#sym-342768)

<a id="sym-342355"></a>

## UK2Node_AnimNextComponentSetVariable::CachePinType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Variables/K2Node_AnimNextComponentSetVariable.h, строка 30 · prototype

```
void UK2Node_AnimNextComponentSetVariable::CachePinType()
```

[Разбор связанной реализации](symbols-0343.md#sym-342764)

<a id="sym-342356"></a>

## UK2Node_AnimNextComponentSetVariable::PropagateCachedTypeToPin

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Variables/K2Node_AnimNextComponentSetVariable.h, строка 31 · prototype

```
void UK2Node_AnimNextComponentSetVariable::PropagateCachedTypeToPin()
```

[Разбор связанной реализации](symbols-0343.md#sym-342765)

<a id="sym-342357"></a>

## UK2Node_UAFComponentGetVariable::UK2Node_UAFComponentGetVariable

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Variables/K2Node_UAFComponentGetVariable.h, строка 15 · prototype

```
UK2Node_UAFComponentGetVariable::UK2Node_UAFComponentGetVariable()
```

[Разбор связанной реализации](symbols-0343.md#sym-342769)

<a id="sym-342358"></a>

## UK2Node_UAFComponentGetVariable::ReconstructNode

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Variables/K2Node_UAFComponentGetVariable.h, строка 19 · prototype

```
void UK2Node_UAFComponentGetVariable::ReconstructNode()
```

[Разбор связанной реализации](symbols-0343.md#sym-342770)

Комментарий исходника

```
//~ Begin UEdGraphNode Interface.
```

<a id="sym-342359"></a>

## UK2Node_UAFComponentGetVariable::PinDefaultValueChanged

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Variables/K2Node_UAFComponentGetVariable.h, строка 20 · prototype

```
void UK2Node_UAFComponentGetVariable::PinDefaultValueChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0343.md#sym-342771)

<a id="sym-342360"></a>

## UK2Node_UAFComponentGetVariable::GetMenuActions

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Variables/K2Node_UAFComponentGetVariable.h, строка 24 · prototype

```
void UK2Node_UAFComponentGetVariable::GetMenuActions(FBlueprintActionDatabaseRegistrar & InActionRegistrar) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342775)

Комментарий исходника

```
~ Begin K2Node Interface
```

<a id="sym-342361"></a>

## UK2Node_UAFComponentGetVariable::ValidateNodeDuringCompilation

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Variables/K2Node_UAFComponentGetVariable.h, строка 25 · prototype

```
void UK2Node_UAFComponentGetVariable::ValidateNodeDuringCompilation(FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342774)

<a id="sym-342362"></a>

## UK2Node_UAFComponentGetVariable::PreloadRequiredAssets

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Variables/K2Node_UAFComponentGetVariable.h, строка 26 · prototype

```
void UK2Node_UAFComponentGetVariable::PreloadRequiredAssets()
```

[Разбор связанной реализации](symbols-0343.md#sym-342776)

<a id="sym-342363"></a>

## UK2Node_UAFComponentGetVariable::CachePinType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Variables/K2Node_UAFComponentGetVariable.h, строка 29 · prototype

```
void UK2Node_UAFComponentGetVariable::CachePinType()
```

[Разбор связанной реализации](symbols-0343.md#sym-342772)

<a id="sym-342364"></a>

## UK2Node_UAFComponentGetVariable::PropagateCachedTypeToPin

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Variables/K2Node_UAFComponentGetVariable.h, строка 30 · prototype

```
void UK2Node_UAFComponentGetVariable::PropagateCachedTypeToPin()
```

[Разбор связанной реализации](symbols-0343.md#sym-342773)

<a id="sym-342365"></a>

## UK2Node_UAFComponentSetInputBinding::UK2Node_UAFComponentSetInputBinding

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Variables/K2Node_UAFComponentSetInputBinding.h, строка 15 · prototype

```
UK2Node_UAFComponentSetInputBinding::UK2Node_UAFComponentSetInputBinding()
```

[Разбор связанной реализации](symbols-0343.md#sym-342777)

<a id="sym-342366"></a>

## UK2Node_UAFComponentSetInputBinding::IsConnectionDisallowed

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Variables/K2Node_UAFComponentSetInputBinding.h, строка 19 · prototype

```
bool UK2Node_UAFComponentSetInputBinding::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342779)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-342367"></a>

## UK2Node_UAFComponentSetInputBinding::GetPinMetaData

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Variables/K2Node_UAFComponentSetInputBinding.h, строка 23 · prototype

```
FString UK2Node_UAFComponentSetInputBinding::GetPinMetaData(FName InPinName,FName InKey)
```

[Разбор связанной реализации](symbols-0343.md#sym-342778)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-342368"></a>

## UK2Node_UAFComponentSetInputBinding::GetMenuActions

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Variables/K2Node_UAFComponentSetInputBinding.h, строка 24 · prototype

```
void UK2Node_UAFComponentSetInputBinding::GetMenuActions(FBlueprintActionDatabaseRegistrar & InActionRegistrar) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342783)

<a id="sym-342369"></a>

## UK2Node_UAFComponentSetInputBinding::ValidateNodeDuringCompilation

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Variables/K2Node_UAFComponentSetInputBinding.h, строка 25 · prototype

```
void UK2Node_UAFComponentSetInputBinding::ValidateNodeDuringCompilation(FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342781)

<a id="sym-342370"></a>

## UK2Node_UAFComponentSetInputBinding::PreloadRequiredAssets

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Internal/Variables/K2Node_UAFComponentSetInputBinding.h, строка 26 · prototype

```
void UK2Node_UAFComponentSetInputBinding::PreloadRequiredAssets()
```

[Разбор связанной реализации](symbols-0343.md#sym-342784)

<a id="sym-342371"></a>

## UAnimNextAssetWorkspaceAssetUserData::GetAssetRegistryTags

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextAssetWorkspaceAssetUserData.cpp, строка 14 · function

```
void UAnimNextAssetWorkspaceAssetUserData::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 14–51

```
16 Вызывает Super::GetAssetRegistryTags(Context)
19 Если (!Context.IsSaving())
21   Вызывает CachedExports.Exports.Reset()
23   Объявляет — UUAFRigVMAsset* Asset = CastChecked<UUAFRigVMAsset>(GetOuter());
24   Если (const UUAFRigVMAssetEditorData* GraphEditorData = UE::UAF::UncookedOnly::FUtils::GetEditorData<UUAFRigVMAssetEditorData>(Asset))
26     Объявляет — FWorkspaceOutlinerItemExport& RootAssetExport = CachedExports.Exports.Add_GetRef(FWorkspaceOutlinerItemExport(Asset->GetFName(), Asset));
28     Если (Asset->IsA<UUAFSystem>())
30       Вызывает RootAssetExport.GetData().InitializeAsScriptStruct(FAnimNextModuleOutlinerData::StaticStruct())
32     Иначе
32       Если (Asset->IsA<UUAFSharedVariables>())
34         Вызывает RootAssetExport.GetData().InitializeAsScriptStruct(FAnimNextSharedVariablesOutlinerData::StaticStruct())
36       Иначе
38         Вызывает RootAssetExport.GetData().InitializeAsScriptStruct(FAnimNextRigVMAssetOutlinerData::StaticStruct())
40     Объявляет — FAnimNextRigVMAssetOutlinerData& Data = RootAssetExport.GetData().GetMutable<FAnimNextRigVMAssetOutlinerData>();
41     Записывает в Data.SoftAssetPtr значение Asset
43     Вызывает UE::UAF::UncookedOnly::FUtils::GetAssetWorkspaceExports(GraphEditorData, CachedExports, Context)
48 Объявляет — FString TagValue;
49 Вызывает FWorkspaceOutlinerItemExports::StaticStruct()->ExportText(TagValue, &CachedExports, nullptr, nullptr, PPF_None, nullptr)
50 Вызывает Context.AddTag(FAssetRegistryTag(UE::Workspace::ExportsWorkspaceItemsRegistryTag, TagValue, FAssetRegistryTag::TT_Hidden))
```

<a id="sym-342372"></a>

## UAnimNextControllerBase::AddAssetSharedVariableNode

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextControllerBase.cpp, строка 12 · function

```
UUAFSharedVariableNode * UAnimNextControllerBase::AddAssetSharedVariableNode(const UUAFSharedVariables * InAsset,const FName & InVariableName,const FString & InCPPType,UObject * InCPPTypeObject,bool bIsGetter,const FString & InDefaultValue,const FVector2D & InPosition,const FString & InNodeName,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 12–21

```
14 Если (InAsset == nullptr)
16   Вызывает ReportError(TEXT("Invalid asset supplied to AddAssetSharedVariableNode."))
17   Возвращает nullptr
20 Возвращает AddSharedVariableNode(InAsset->GetPathName(), InVariableName, InCPPType, InCPPTypeObject ? InCPPTypeObject->GetPathName() : TEXT(""), bIsGetter, InDefaultValue, InPosition, InNodeName, bSetupUndoRedo, bPrintPythonCommand)
```

<a id="sym-342373"></a>

## UAnimNextControllerBase::AddStructSharedVariableNode

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextControllerBase.cpp, строка 23 · function

```
UUAFSharedVariableNode * UAnimNextControllerBase::AddStructSharedVariableNode(const UScriptStruct * InStruct,const FName & InVariableName,const FString & InCPPType,UObject * InCPPTypeObject,bool bIsGetter,const FString & InDefaultValue,const FVector2D & InPosition,const FString & InNodeName,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 23–32

```
25 Если (InStruct == nullptr)
27   Вызывает ReportError(TEXT("Invalid struct supplied to AddStructSharedVariableNode."))
28   Возвращает nullptr
31 Возвращает AddSharedVariableNode(InStruct->GetPathName(), InVariableName, InCPPType, InCPPTypeObject ? InCPPTypeObject->GetPathName() : TEXT(""), bIsGetter, InDefaultValue, InPosition, InNodeName, bSetupUndoRedo, bPrintPythonCommand)
```

<a id="sym-342374"></a>

## UAnimNextControllerBase::AddSharedVariableNode

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextControllerBase.cpp, строка 34 · function

```
UUAFSharedVariableNode * UAnimNextControllerBase::AddSharedVariableNode(const FString & InSourceObjectPath,const FName & InVariableName,const FString & InCPPType,const FString & InCPPTypeObjectPath,bool bIsGetter,const FString & InDefaultValue,const FVector2D & InPosition,const FString & InNodeName,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 34–108

```
36 Объявляет — UObject* SourceObject = nullptr;
37 Если (!InSourceObjectPath.IsEmpty())
39   Записывает в SourceObject значение RigVMTypeUtils::FindObjectFromCPPTypeObjectPath<UObject>(InSourceObjectPath)
40   Если (SourceObject == nullptr)
42     Вызывает ReportErrorf(TEXT("Cannot find cpp type object for path '%s'."), *InSourceObjectPath)
43     Возвращает nullptr
47 Объявляет — UObject* CPPTypeObject = nullptr;
48 Если (!InCPPTypeObjectPath.IsEmpty())
50   Записывает в CPPTypeObject значение RigVMTypeUtils::FindObjectFromCPPTypeObjectPath<UObject>(InCPPTypeObjectPath)
51   Если (CPPTypeObject == nullptr)
53     Вызывает ReportErrorf(TEXT("Cannot find cpp type object for path '%s'."), *InCPPTypeObjectPath)
54     Возвращает nullptr
58 Объявляет — UUAFSharedVariableNode* VariableNode = CastChecked<UUAFSharedVariableNode>(AddVariableNode(InVariableName, UUAFSharedVariableNode::StaticClass(), InCPPType, CPPTypeObject, bIsGetter, InDefaultValue, InPosition, InNodeName, bSetupUndoRedo, false), ECastCheckedType::Type::NullAllowed);
59 Если (VariableNode == nullptr)
61   Возвращает nullptr
64 Если (const UUAFSharedVariables* Asset = Cast<UUAFSharedVariables>(SourceObject))
66   Записывает в VariableNode->Type значение EAnimNextSharedVariablesType::Asset
67   Записывает в VariableNode->Asset значение Asset
69   Вызывает VariableNode->UpdateCachedVariableGUID()
71 Иначе
71   Если (const UScriptStruct* Struct = Cast<UScriptStruct>(SourceObject))
73     Записывает в VariableNode->Type значение EAnimNextSharedVariablesType::Struct
74     Записывает в VariableNode->Struct значение Struct
76     Вызывает VariableNode->UpdateCachedVariableGUID()
78   Иначе
78     Если (const IRigVMRuntimeAssetInterface* RigVMAsset = Cast<IRigVMRuntimeAssetInterface>(SourceObject))
80       Записывает в VariableNode->Type значение EAnimNextSharedVariablesType::RigVMAsset
81       Записывает в VariableNode->RigVMAsset значение SourceObject
83     Иначе
85       Возвращает nullptr
88 Если (bPrintPythonCommand)
90   Объявляет — const FString GraphName = GetSchema()->GetSanitizedGraphName(GetGraph()->GetGraphName());
92   Вызывает RigVMPythonUtils::Print(GetSchema()->GetGraphOuterName(GetGraph()), FString::Printf(TEXT("asset.get_controller_by_name('%s').add_shared_variable_node('%s', '%s', '%s', '%s', '%s', '%s', %s, '%s')"), *GraphName, *InSourceObjectPath, *InVariableName.ToString(), *InCPPType, *InCPPTypeObjectPath, bIsGetter ? TEXT("True") : TEXT("False"), *InDefaultValue, *RigVMPythonUtils::Vector2DToPythonString(InPosition), *InNodeName ) )
107 Возвращает VariableNode
```

<a id="sym-342375"></a>

## UAnimNextControllerBase::AddUnitNodeOfClass

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextControllerBase.cpp, строка 110 · function

```
URigVMUnitNode * UAnimNextControllerBase::AddUnitNodeOfClass(const FString & InScriptStructPath,const FString & InUnitNodeClassPath,const FName & InMethodName,const FVector2D & InPosition,const FString & InNodeName,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 110–153

```
112 Объявляет — UScriptStruct* ScriptStruct = RigVMTypeUtils::FindObjectFromCPPTypeObjectPath<UScriptStruct>(InScriptStructPath);
113 Если (ScriptStruct == nullptr)
115   Вызывает ReportErrorf(TEXT("Cannot find struct for path '%s'."), *InScriptStructPath)
116   Возвращает nullptr
119 Объявляет — UClass* UnitNodeClass = RigVMTypeUtils::FindObjectFromCPPTypeObjectPath<UClass>(InUnitNodeClassPath);
120 Если (UnitNodeClass == nullptr)
122   Вызывает ReportErrorf(TEXT("Cannot find class for path '%s'."), *InUnitNodeClassPath)
123   Возвращает nullptr
126 Если (!UnitNodeClass->IsChildOf(URigVMUnitNode::StaticClass()))
128   Вызывает ReportErrorf(TEXT("Provided UnitNodeClass (%s) is not a subclass of URigVMUnitNode."), *UnitNodeClass->GetName())
129   Возвращает nullptr
132 Объявляет — URigVMUnitNode* UnitNode = AddUnitNode(ScriptStruct, UnitNodeClass, InMethodName, InPosition, InNodeName, bSetupUndoRedo, false);
134 Если (!UnitNode)
136   Вызывает ReportErrorf(TEXT("Failed to AddUnitNodeOfClass (%s)"), *UnitNodeClass->GetName())
137   Возвращает nullptr
140 Если (bPrintPythonCommand)
142   Объявляет — const FString GraphName = GetSchema()->GetSanitizedGraphName(GetGraph()->GetGraphName());
143   Вызывает RigVMPythonUtils::Print(GetSchema()->GetGraphOuterName(GetGraph()), FString::Printf(TEXT("asset.get_controller_by_name('%s').add_unit_node_of_class('%s', '%s', '%s', %s, '%s')"), *GraphName, *InScriptStructPath, *InUnitNodeClassPath, *InMethodName.ToString(), *RigVMPythonUtils::Vector2DToPythonString(UnitNode->GetPosition()), *UnitNode->GetName()))
152 Возвращает UnitNode
```

<a id="sym-342376"></a>

## UAnimNextControllerBase::RefreshSharedVariableNode

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextControllerBase.cpp, строка 155 · function

```
void UAnimNextControllerBase::RefreshSharedVariableNode(const FName & InNodeName,const FString & InSourceObjectPath,const FName & InVariableName,const FString & InCPPType,UObject * InCPPTypeObject,bool bSetupUndoRedo,bool bSetupOrphanPins,bool bPrintPythonCommand)
```

AST · строки 155–215

```
157 Объявляет — UObject* SourceObject = nullptr;
158 Если (!InSourceObjectPath.IsEmpty())
160   Записывает в SourceObject значение RigVMTypeUtils::FindObjectFromCPPTypeObjectPath<UObject>(InSourceObjectPath)
163 Объявляет — URigVMGraph* Graph = GetGraph();
164 Вызывает check(Graph)
165 Если (UUAFSharedVariableNode* VariableNode = Cast<UUAFSharedVariableNode>(Graph->FindNodeByName(InNodeName)))
167   Если (bSetupUndoRedo)
169     Вызывает VariableNode->Modify()
172   Вызывает RefreshVariableNode(InNodeName, InVariableName, InCPPType, InCPPTypeObject, bSetupUndoRedo, bSetupOrphanPins)
174   Если (SourceObject)
176     Если (const UUAFSharedVariables* Asset = Cast<UUAFSharedVariables>(SourceObject))
178       Записывает в VariableNode->Type значение EAnimNextSharedVariablesType::Asset
179       Записывает в VariableNode->Asset значение Asset
181     Иначе
181       Если (const UScriptStruct* Struct = Cast<UScriptStruct>(SourceObject))
183         Записывает в VariableNode->Type значение EAnimNextSharedVariablesType::Struct
184         Записывает в VariableNode->Struct значение Struct
187   Иначе
189     Записывает в VariableNode->Type значение EAnimNextSharedVariablesType::Asset
190     Записывает в VariableNode->Asset значение nullptr
193   Вызывает VariableNode->UpdateCachedVariableGUID()
195   Вызывает Notify(ERigVMGraphNotifType::NodeTitleChanged, VariableNode)
197   Если (bPrintPythonCommand)
199     Объявляет — const FString GraphName = GetSchema()->GetSanitizedGraphName(GetGraph()->GetGraphName());
201     Вызывает RigVMPythonUtils::Print(GetSchema()->GetGraphOuterName(GetGraph()), FString::Printf(TEXT("asset.get_controller_by_name('%s').refresh_shared_variable_node('%s', '%s', '%s', '%s', '%s', '%s', '%s', 'True')"), *GraphName, *InNodeName.ToString(), *InSourceObjectPath, *InVariableName.ToString(), *InCPPType, *RigVMTypeUtils::CPPTypeFromObject(InCPPTypeObject), bSetupUndoRedo ? TEXT("True") : TEXT("False"), bSetupOrphanPins ? TEXT("True") : TEXT("False") ) )
```

<a id="sym-342377"></a>

## UAnimNextControllerBase::ReplaceVariableNodeWithSharedVariableNode

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextControllerBase.cpp, строка 217 · function

```
UUAFSharedVariableNode * UAnimNextControllerBase::ReplaceVariableNodeWithSharedVariableNode(URigVMVariableNode * InVariableNode,FName InNewVariableName,const UObject * InAssetOrStruct,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 217–240

```
219 Вызывает check(InVariableNode)
220 Вызывает check(InAssetOrStruct)
221 Вызывает check(InNewVariableName != NAME_None)
223 Объявляет — UUAFSharedVariableNode* SharedVariableNode = AddSharedVariableNode(InAssetOrStruct->GetPathName(), InNewVariableName, InVariableNode->GetCPPType(), InVariableNode->GetCPPTypeObject() ? InVariableNode->GetCPPTypeObject()->GetPathName() : TEXT(""), InVariableNode->IsGetter(), InVariableNode->GetDefaultValue(), InVariableNode->GetPosition(), FString(), bSetupUndoRedo, bPrintPythonCommand);
224 Если (SharedVariableNode)
226   Если (!InVariableNode->IsGetter())
228     Вызывает RewireLinks(InVariableNode->GetValuePin(), SharedVariableNode->GetValuePin(), true, bSetupUndoRedo)
229     Вызывает RewireLinks(InVariableNode->FindExecutePin(), SharedVariableNode->FindExecutePin(), true, bSetupUndoRedo)
230     Вызывает RewireLinks(InVariableNode->FindExecutePin(), SharedVariableNode->FindExecutePin(), false, bSetupUndoRedo)
232   Иначе
234     Вызывает RewireLinks(InVariableNode->GetValuePin(), SharedVariableNode->GetValuePin(), false, bSetupUndoRedo)
236   Вызывает RemoveNode(InVariableNode, bSetupUndoRedo, bPrintPythonCommand)
239 Возвращает SharedVariableNode
```

<a id="sym-342378"></a>

## UAnimNextControllerBase::ReplaceSharedVariableNodeWithVariableNode

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextControllerBase.cpp, строка 242 · function

```
URigVMVariableNode * UAnimNextControllerBase::ReplaceSharedVariableNodeWithVariableNode(UUAFSharedVariableNode * InVariableNode,FName InNewVariableName,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 242–265

```
244 Вызывает check(InVariableNode)
245 Вызывает check(InNewVariableName != NAME_None)
248 Объявляет — URigVMVariableNode* VariableNode = AddVariableNode(InNewVariableName, InVariableNode->GetCPPType(), InVariableNode->GetCPPTypeObject(), InVariableNode->IsGetter(), InVariableNode->GetDefaultValue(), InVariableNode->GetPosition(), FString(), bSetupUndoRedo, bPrintPythonCommand);
249 Если (VariableNode)
251   Если (!InVariableNode->IsGetter())
253     Вызывает RewireLinks(InVariableNode->GetValuePin(), VariableNode->GetValuePin(), true, bSetupUndoRedo)
254     Вызывает RewireLinks(InVariableNode->FindExecutePin(), VariableNode->FindExecutePin(), true, bSetupUndoRedo)
255     Вызывает RewireLinks(InVariableNode->FindExecutePin(), VariableNode->FindExecutePin(), false, bSetupUndoRedo)
257   Иначе
259     Вызывает RewireLinks(InVariableNode->GetValuePin(), VariableNode->GetValuePin(), false, bSetupUndoRedo)
261   Вызывает RemoveNode(InVariableNode, bSetupUndoRedo, bPrintPythonCommand)
264 Возвращает VariableNode
```

<a id="sym-342379"></a>

## UAnimNextEdGraph::PostLoad

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextEdGraph.cpp, строка 8 · function

```
void UAnimNextEdGraph::PostLoad()
```

AST · строки 8–15

```
10 Вызывает Super::PostLoad()
12 Объявляет — UUAFRigVMAssetEditorData* EditorData = GetTypedOuter<UUAFRigVMAssetEditorData>();
13 Вызывает check(EditorData)
14 Вызывает Initialize(EditorData)
```

<a id="sym-342380"></a>

## UAnimNextEdGraph::Initialize

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextEdGraph.cpp, строка 17 · function

```
void UAnimNextEdGraph::Initialize(UUAFRigVMAssetEditorData * InEditorData)
```

AST · строки 17–25

```
19 Записывает в Schema значение InEditorData->GetRigVMEdGraphSchemaClass()
21 Вызывает InEditorData->RigVMGraphModifiedEvent.RemoveAll(this)
22 Вызывает InEditorData->RigVMGraphModifiedEvent.AddUObject(this, &UAnimNextEdGraph::HandleModifiedEvent)
23 Вызывает InEditorData->RigVMCompiledEvent.RemoveAll(this)
24 Вызывает InEditorData->RigVMCompiledEvent.AddUObject(this, &UAnimNextEdGraph::HandleVMCompiledEvent)
```

<a id="sym-342381"></a>

## UAnimNextEdGraph::GetRigVMClient

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextEdGraph.cpp, строка 27 · function

```
FRigVMClient * UAnimNextEdGraph::GetRigVMClient() const
```

AST · строки 27–34

```
29 Если (const UUAFRigVMAssetEditorData* EditorData = GetTypedOuter<UUAFRigVMAssetEditorData>())
31   Возвращает const_cast<FRigVMClient*>(EditorData->GetRigVMClient())
33 Возвращает nullptr
```

<a id="sym-342382"></a>

## UAnimNextEdGraphSchema::ShouldHidePinOnNode

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextEdGraphSchema.cpp, строка 14 · function

```
bool UAnimNextEdGraphSchema::ShouldHidePinOnNode(const URigVMPin * InModelPin) const
```

AST · строки 14–27

```
16 Если (InModelPin)
18   Если (const URigVMPin* RootPin = InModelPin->GetRootPin())
20     Если (RootPin->IsDefinedAsInputVariable() && RootPin->GetTypedOuter<UUAFRigVMAsset>())
22       Возвращает true
26 Возвращает Super::ShouldHidePinOnNode(InModelPin)
```

<a id="sym-342383"></a>

## UAnimNextEdGraphSchema::GetGraphDisplayInformation

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextEdGraphSchema.cpp, строка 29 · function

```
void UAnimNextEdGraphSchema::GetGraphDisplayInformation(const UEdGraph & Graph,FGraphDisplayInfo & DisplayInfo) const
```

AST · строки 29–38

```
31 Вызывает Super::GetGraphDisplayInformation(Graph, DisplayInfo)
33 Если (UUAFRigVMAssetEntry* AssetEntry = Cast<UUAFRigVMAssetEntry>(Graph.GetOuter()))
35   Записывает в DisplayInfo.DisplayName значение FText::Format(LOCTEXT("GraphTabTitleFormat", "{0}: {1}"), FText::FromName(AssetEntry->GetEntryName()), FText::FromName(AssetEntry->GetTypedOuter<UUAFRigVMAsset>()->GetFName()))
36   Записывает в DisplayInfo.Tooltip значение FText::Format(LOCTEXT("GraphTabTooltipFormat", "{0} in:\n{1}"), FText::FromName(AssetEntry->GetEntryName()), FText::FromString(AssetEntry->GetTypedOuter<UUAFRigVMAsset>()->GetPathName()))
```

<a id="sym-342384"></a>

## UAnimNextEdGraphSchema::MakeAssetReferenceFilter

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextEdGraphSchema.cpp, строка 40 · function

```
TSharedPtr<IAssetReferenceFilter> UAnimNextEdGraphSchema::MakeAssetReferenceFilter(const UEdGraph * Graph)
```

AST · строки 40–56

```
42 Если (Graph)
44   Если (UUAFRigVMAsset* Asset = Cast<UUAFRigVMAsset>(Graph->GetTypedOuter<UUAFRigVMAsset>()))
46     Если (GEditor)
48       Объявляет — FAssetReferenceFilterContext AssetReferenceFilterContext;
49       Вызывает AssetReferenceFilterContext.AddReferencingAsset(Asset)
50       Возвращает GEditor->MakeAssetReferenceFilter(AssetReferenceFilterContext)
55 Возвращает {}
```

<a id="sym-342385"></a>

## UAnimNextEdGraphSchema::IsStructEditable

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextEdGraphSchema.cpp, строка 59 · function

```
bool UAnimNextEdGraphSchema::IsStructEditable(UStruct * InStruct) const
```

AST · строки 59–66

```
61 Если (InStruct == FAnimNextVariableReference::StaticStruct())
63   Возвращает true
65 Возвращает Super::IsStructEditable(InStruct)
```

<a id="sym-342386"></a>

## UUAFRigVMAssetEditorData::BroadcastModified

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 56 · function

```
void UUAFRigVMAssetEditorData::BroadcastModified(EAnimNextEditorDataNotifType InType,UObject * InSubject)
```

AST · строки 56–75

```
58 Объявляет — using namespace UE::UAF::UncookedOnly;
60 Если (!IsValid(this))
62   Завершает вызов без значения
66 Объявляет — UUAFRigVMAsset* Asset = FUtils::GetAsset<UUAFRigVMAsset>(this);
67 Объявляет — FCompilationScope CompileScope(LOCTEXT("ModifiedAssetsJobName", "Modified Assets"), Asset);
69 Если (!bSuspendEditorDataNotifications)
71   Вызывает ModifiedDelegate.Broadcast(this, InType, InSubject)
74 Вызывает RequestAutoVMRecompilation()
```

<a id="sym-342387"></a>

## UUAFRigVMAssetEditorData::ReportError

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 77 · function

```
void UUAFRigVMAssetEditorData::ReportError(const TCHAR * InMessage)
```

AST · строки 77–80

```
79 Вызывает FScriptExceptionHandler::Get().HandleException(ELogVerbosity::Error, InMessage, TEXT(""))
```

<a id="sym-342388"></a>

## UUAFRigVMAssetEditorData::ReconstructAllNodes

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 82 · function

```
void UUAFRigVMAssetEditorData::ReconstructAllNodes()
```

AST · строки 82–112

```
85 Если (GIsCookerLoadingPackage)
87   Завершает вызов без значения
90 Если (GetRigVMClient()->GetDefaultModel() == nullptr)
92   Завершает вызов без значения
95 Объявляет — TArray<URigVMEdGraphNode*> AllNodes;
96 Вызывает GetAllNodesOfClass(AllNodes)
98 Перебор — for (URigVMEdGraphNode* Node : AllNodes)
100   Вызывает Node->SetFlags(RF_Transient)
103 Перебор — for(URigVMEdGraphNode* Node : AllNodes)
105   Вызывает Node->ReconstructNode()
108 Перебор — for (URigVMEdGraphNode* Node : AllNodes)
110   Вызывает Node->ClearFlags(RF_Transient)
```

<a id="sym-342389"></a>

## UUAFRigVMAssetEditorData::Serialize

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 114 · function

```
void UUAFRigVMAssetEditorData::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 114–161

```
116 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
119 Если (!Ar.IsTransacting())
121   Вызывает RigVMClient.SetDefaultSchemaClass(UUAFRigVMAssetSchema::StaticClass())
122   Вызывает RigVMClient.SetOuterClientHost(this, GET_MEMBER_NAME_CHECKED(UUAFRigVMAssetEditorData, RigVMClient))
125 Вызывает Super::Serialize(Ar)
127 Если (Ar.IsLoading() && Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::AnimNextVariableReferences)
129   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS DefaultInjectionSiteReference = FAnimNextVariableReference(DefaultInjectionSite_DEPRECATED);
131   Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
139   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS bUpgradeDataInterfacesOnLoad = true;
144 Если (Ar.IsLoading() && Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::DeprecateUAFExternalPackages)
146   Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
152   Вызывает Entries.Append(InternalEntries_DEPRECATED)
153   Вызывает InternalEntries_DEPRECATED.Empty()
154   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
157 Перебор — for (UUAFRigVMAssetEntry* Entry : Entries)
159   Вызывает Entry->ConditionalPreload()
```

<a id="sym-342390"></a>

## UUAFRigVMAssetEditorData::Initialize

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 163 · function

```
void UUAFRigVMAssetEditorData::Initialize(bool bRecompileVM)
```

AST · строки 163–220

```
165 Записывает в RigVMClient.bDefaultModelCanBeRemoved значение true
166 Вызывает RigVMClient.SetDefaultSchemaClass(UUAFRigVMAssetSchema::StaticClass())
167 Вызывает RigVMClient.SetControllerClass(GetControllerClass())
168 Вызывает RigVMClient.SetOuterClientHost(this, GET_MEMBER_NAME_CHECKED(UUAFRigVMAssetEditorData, RigVMClient))
169 Вызывает RigVMClient.SetExternalModelHost(this)
171 Объявляет — URigVMFunctionLibrary* RigVMFunctionLibrary = nullptr;
173 Объявляет — TGuardValue<bool> DisableClientNotifs(RigVMClient.bSuspendNotifications, true);
174 Записывает в RigVMFunctionLibrary значение RigVMClient.GetOrCreateFunctionLibrary(false)
177 Вызывает ensure(RigVMFunctionLibrary->GetFunctionHostObjectPathDelegate.IsBound())
179 Если (RigVMClient.GetController(0) == nullptr)
181   Если (RigVMClient.GetDefaultModel())
183     Вызывает RigVMClient.GetOrCreateController(RigVMClient.GetDefaultModel())
186   Вызывает check(RigVMFunctionLibrary)
187   Вызывает RigVMClient.GetOrCreateController(RigVMFunctionLibrary)
189   Если (!FunctionLibraryEdGraph)
191     Записывает в FunctionLibraryEdGraph значение NewObject<UAnimNextEdGraph>(CastChecked<UObject>(this), NAME_None, RF_Transactional)
193     Записывает в FunctionLibraryEdGraph->Schema значение UAnimNextEdGraphSchema::StaticClass()
194     Записывает в FunctionLibraryEdGraph->bAllowRenaming значение 0
195     Записывает в FunctionLibraryEdGraph->bEditable значение 0
196     Записывает в FunctionLibraryEdGraph->bAllowDeletion значение 0
197     Записывает в FunctionLibraryEdGraph->bIsFunctionDefinition значение false
198     Записывает в FunctionLibraryEdGraph->ModelNodePath значение RigVMClient.GetFunctionLibrary()->GetNodePath()
199     Вызывает FunctionLibraryEdGraph->Initialize(this)
203   Перебор — for(URigVMLibraryNode* LibraryNode : RigVMClient.GetFunctionLibrary()->GetFunctions())
205     Вызывает RigVMClient.GetOrCreateController(LibraryNode->GetContainedGraph())
208   Если (bRecompileVM)
210     Вызывает RecompileVM()
214 Перебор — for(UUAFRigVMAssetEntry* Entry : Entries)
216   Вызывает Entry->Initialize(this)
219 Вызывает InitializeAssetUserData()
```

<a id="sym-342391"></a>

## UUAFRigVMAssetEditorData::InitializeAssetUserData

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 222 · function

```
void UUAFRigVMAssetEditorData::InitializeAssetUserData()
```

AST · строки 222–231

```
224 Если (IInterface_AssetUserData* OuterUserData = Cast<IInterface_AssetUserData>(GetOuter()))
226   Если (!OuterUserData->HasAssetUserDataOfClass(GetAssetUserDataClass()))
228     Вызывает OuterUserData->AddAssetUserDataOfClass(GetAssetUserDataClass())
```

<a id="sym-342392"></a>

## UUAFRigVMAssetEditorData::PostLoad

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 233 · function

```
void UUAFRigVMAssetEditorData::PostLoad()
```

AST · строки 233–256

```
235 Вызывает Super::PostLoad()
237 Вызывает GraphModels.Reset()
240 Перебор — for (UUAFRigVMAssetEntry* Entry : Entries)
242   Вызывает Entry->ConditionalPostLoad()
245 Вызывает RefreshExternalModels()
247 Вызывает Initialize(/*bRecompileVM*/false)
250 Вызывает SetVMRecompilationRequired(true)
255 Вызывает FCoreUObjectDelegates::OnEndLoadPackage.AddUObject(this, &UUAFRigVMAssetEditorData::HandlePackageDone)
```

<a id="sym-342393"></a>

## UUAFRigVMAssetEditorData::RequestVMRecompilation

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 258 · function

```
void UUAFRigVMAssetEditorData::RequestVMRecompilation()
```

AST · строки 258–269

```
260 Если (VMRecompilationBracket == 0)
262   Вызывает RecompileVM()
264 Иначе
266   Вызывает SetVMRecompilationRequired(true)
267   Записывает в bVMRecompilationRequested значение true
```

<a id="sym-342394"></a>

## UUAFRigVMAssetEditorData::PostEditChangeProperty

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 271 · function

```
void UUAFRigVMAssetEditorData::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 271–276

```
273 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
275 Вызывает BroadcastModified(EAnimNextEditorDataNotifType::PropertyChanged, this)
```

<a id="sym-342395"></a>

## UUAFRigVMAssetEditorData::PostTransacted

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 278 · function

```
void UUAFRigVMAssetEditorData::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

AST · строки 278–286

```
280 Вызывает Super::PostTransacted(TransactionEvent)
282 Если (TransactionEvent.GetEventType() == ETransactionObjectEventType::UndoRedo)
284   Вызывает BroadcastModified(EAnimNextEditorDataNotifType::UndoRedo, this)
```

<a id="sym-342396"></a>

## UUAFRigVMAssetEditorData::GetAssetRegistryTags

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 288 · function

```
void UUAFRigVMAssetEditorData::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 288–325

```
290 Вызывает Super::GetAssetRegistryTags(Context)
294 Если (!CachedExports.IsSet())
296   Записывает в CachedExports значение FAnimNextAssetRegistryExports()
297   Объявляет — FAnimNextAssetRegistryExports& OutExports = CachedExports.GetValue();
298   Вызывает GetAnimNextAssetRegistryTags(Context, OutExports)
301 Объявляет — FString TagValue;
302 Вызывает FAnimNextAssetRegistryExports::StaticStruct()->ExportText(TagValue, &CachedExports.GetValue(), nullptr, nullptr, PPF_None, nullptr)
303 Вызывает Context.AddTag(FAssetRegistryTag(UE::UAF::ExportsAnimNextAssetRegistryTag, TagValue, FAssetRegistryTag::TT_Hidden))
307 Объявляет — FRigVMGraphFunctionHeaderArray FunctionExports;
308 Вызывает UE::UAF::UncookedOnly::FUtils::GetAssetFunctions(this, FunctionExports)
310 Объявляет — FString TagValue;
311 Объявляет — const FArrayProperty* HeadersProperty = CastField<FArrayProperty>(FRigVMGraphFunctionHeaderArray::StaticStruct()->FindPropertyByName(TEXT("Headers")));
312 Вызывает HeadersProperty->ExportText_Direct(TagValue, &(FunctionExports.Headers), &(FunctionExports.Headers), nullptr, PPF_None, nullptr)
313 Вызывает Context.AddTag(FAssetRegistryTag(UE::UAF::AnimNextPublicGraphFunctionsExportsRegistryTag, TagValue, FAssetRegistryTag::TT_Hidden))
318 Объявляет — FString NotifyList = USkeleton::AnimNotifyTagDelimiter;
319 Перебор — for(FName EventName : RigVMClient.GetEntryNames(FRigVMFunction_UserDefinedEvent::StaticStruct()))
321   Обновляет NotifyList операцией += с FString::Printf(TEXT("%s%s"), *EventName.ToString(), *USkeleton::AnimNotifyTagDelimiter)
323 Вызывает Context.AddTag(FAssetRegistryTag(USkeleton::AnimNotifyTag, NotifyList, FAssetRegistryTag::TT_Hidden))
```

<a id="sym-342397"></a>

## UUAFRigVMAssetEditorData::Rename

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 327 · function

```
bool UUAFRigVMAssetEditorData::Rename(const TCHAR * NewName,UObject * NewOuter,ERenameFlags Flags)
```

AST · строки 327–331

```
329 Объявляет — FExternalPackageHelper::FRenameExternalObjectsHelperContext Context(this, Flags);
330 Возвращает Super::Rename(NewName, NewOuter, Flags)
```

<a id="sym-342398"></a>

## UUAFRigVMAssetEditorData::PreDuplicate

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 333 · function

```
void UUAFRigVMAssetEditorData::PreDuplicate(FObjectDuplicationParameters & DupParams)
```

AST · строки 333–337

```
335 Вызывает UObject::PreDuplicate(DupParams)
336 Вызывает FExternalPackageHelper::DuplicateExternalPackages(this, DupParams)
```

<a id="sym-342399"></a>

## UUAFRigVMAssetEditorData::PostDuplicate

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 339 · function

```
void UUAFRigVMAssetEditorData::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 339–344

```
341 Вызывает Super::PostDuplicate(bDuplicateForPIE)
343 Вызывает HandlePackageDone()
```

<a id="sym-342400"></a>

## UUAFRigVMAssetEditorData::HandlePackageDone

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 346 · function

```
void UUAFRigVMAssetEditorData::HandlePackageDone(const FEndLoadPackageContext & Context)
```

AST · строки 346–353

```
348 Если (!Context.LoadedPackages.Contains(GetPackage()))
350   Завершает вызов без значения
352 Вызывает HandlePackageDone()
```

<a id="sym-342401"></a>

## UUAFRigVMAssetEditorData::HandlePackageDone

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 355 · function

```
void UUAFRigVMAssetEditorData::HandlePackageDone()
```

AST · строки 355–402

```
357 Вызывает FCoreUObjectDelegates::OnEndLoadPackage.RemoveAll(this)
360 Объявляет — TGuardValue<bool> ReentrantGuardSelf(bSuspendModelNotificationsForSelf, true);
361 Вызывает GetRigVMClient()->PatchModelsOnLoad()
362 Вызывает GetRigVMClient()->RefreshAllModels(ERigVMLoadType::PostLoad, false, bIsCompiling)
365 Вызывает ConditionalPatchFunctionsOnLoad()
368 Если (URigVMBuildData* BuildData = URigVMBuildData::Get())
370   Объявляет — TArray<FRigVMReferenceNodeData> ReferenceNodeDatas;
371   Объявляет — const TArray<URigVMGraph*> AllModels = GetAllModels();
372   Перебор — for (URigVMGraph* ModelToVisit : AllModels)
374     Перебор — for (URigVMNode* Node : ModelToVisit->GetNodes())
376       Если (URigVMFunctionReferenceNode* ReferenceNode = Cast<URigVMFunctionReferenceNode>(Node))
378         Вызывает ReferenceNodeDatas.Add(ReferenceNode->GetReferenceNodeData())
384   Перебор — for (const FRigVMReferenceNodeData& ReferenceNodeData : ReferenceNodeDatas)
386     Вызывает BuildData->RegisterFunctionReference(ReferenceNodeData)
389   Вызывает BuildData->ClearInvalidReferences()
392 Вызывает ReconstructAllNodes()
394 Объявляет — TGuardValue<bool> DisableCompilationNotifications(bSuspendCompilationNotifications, true);
396 Если (bUpgradeDataInterfacesOnLoad)
398   Вызывает UpgradeDataInterfaces()
401 Вызывает RecompileVM()
```

<a id="sym-342402"></a>

## UUAFRigVMAssetEditorData::GetAnimNextAssetRegistryTags

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 404 · function

```
void UUAFRigVMAssetEditorData::GetAnimNextAssetRegistryTags(FAssetRegistryTagsContext & Context,FAnimNextAssetRegistryExports & OutExports) const
```

Передаёт управление UE::UAF::UncookedOnly::FUtils::GetAssetVariableExports с аргументами this, OutExports, Context. Сам вызов записан как отдельная инструкция.

AST · строки 404–407

```
406 Вызывает UE::UAF::UncookedOnly::FUtils::GetAssetVariableExports(this, OutExports, Context)
```

<a id="sym-342403"></a>

## UUAFRigVMAssetEditorData::RefreshAllModels

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 409 · function

```
void UUAFRigVMAssetEditorData::RefreshAllModels(ERigVMLoadType InLoadType)
```

AST · строки 409–411

```
410 Пустое тело функции.
```

<a id="sym-342404"></a>

## UUAFRigVMAssetEditorData::OnRigVMRegistryChanged

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 413 · function

```
void UUAFRigVMAssetEditorData::OnRigVMRegistryChanged()
```

AST · строки 413–417

```
415 Вызывает GetRigVMClient()->RefreshAllModels(ERigVMLoadType::PostLoad, false, bIsCompiling)
```

<a id="sym-342405"></a>

## UUAFRigVMAssetEditorData::RequestRigVMInit

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 419 · function

```
void UUAFRigVMAssetEditorData::RequestRigVMInit()
```

AST · строки 419–422

```
420 Пустое тело функции.
```

<a id="sym-342406"></a>

## UUAFRigVMAssetEditorData::GetModel

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 424 · function

```
URigVMGraph * UUAFRigVMAssetEditorData::GetModel(const UEdGraph * InEdGraph) const
```

Возвращает результат RigVMClient.GetModel с аргументами InEdGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 424–427

```
426 Возвращает RigVMClient.GetModel(InEdGraph)
```

<a id="sym-342407"></a>

## UUAFRigVMAssetEditorData::GetModel

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 429 · function

```
URigVMGraph * UUAFRigVMAssetEditorData::GetModel(const FString & InNodePath) const
```

Возвращает результат RigVMClient.GetModel с аргументами InNodePath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 429–432

```
431 Возвращает RigVMClient.GetModel(InNodePath)
```

<a id="sym-342408"></a>

## UUAFRigVMAssetEditorData::GetDefaultModel

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 434 · function

```
URigVMGraph * UUAFRigVMAssetEditorData::GetDefaultModel() const
```

Возвращает результат RigVMClient.GetDefaultModel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 434–437

```
436 Возвращает RigVMClient.GetDefaultModel()
```

<a id="sym-342409"></a>

## UUAFRigVMAssetEditorData::GetAllModels

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 439 · function

```
TArray<URigVMGraph * > UUAFRigVMAssetEditorData::GetAllModels() const
```

Возвращает результат RigVMClient.GetAllModels с аргументами true, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 439–442

```
441 Возвращает RigVMClient.GetAllModels(true, true)
```

<a id="sym-342410"></a>

## UUAFRigVMAssetEditorData::GetLocalFunctionLibrary

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 444 · function

```
URigVMFunctionLibrary * UUAFRigVMAssetEditorData::GetLocalFunctionLibrary() const
```

Возвращает результат RigVMClient.GetFunctionLibrary без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 444–447

```
446 Возвращает RigVMClient.GetFunctionLibrary()
```

<a id="sym-342411"></a>

## UUAFRigVMAssetEditorData::GetOrCreateLocalFunctionLibrary

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 449 · function

```
URigVMFunctionLibrary * UUAFRigVMAssetEditorData::GetOrCreateLocalFunctionLibrary(bool bSetupUndoRedo)
```

Возвращает результат RigVMClient.GetOrCreateFunctionLibrary с аргументами bSetupUndoRedo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 449–452

```
451 Возвращает RigVMClient.GetOrCreateFunctionLibrary(bSetupUndoRedo)
```

<a id="sym-342412"></a>

## UUAFRigVMAssetEditorData::AddModel

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 454 · function

```
URigVMGraph * UUAFRigVMAssetEditorData::AddModel(FString InName,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 454–458

```
456 Объявляет — TGuardValue<bool> EnablePythonPrint(bSuspendPythonMessagesForRigVMClient, !bPrintPythonCommand);
457 Возвращает RigVMClient.AddModel(InName, bSetupUndoRedo, bPrintPythonCommand)
```

<a id="sym-342413"></a>

## UUAFRigVMAssetEditorData::RemoveModel

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 460 · function

```
bool UUAFRigVMAssetEditorData::RemoveModel(FString InName,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 460–464

```
462 Объявляет — TGuardValue<bool> EnablePythonPrint(bSuspendPythonMessagesForRigVMClient, !bPrintPythonCommand);
463 Возвращает RigVMClient.RemoveModel(InName, bSetupUndoRedo, bPrintPythonCommand)
```

<a id="sym-342414"></a>

## UUAFRigVMAssetEditorData::OnGetFocusedGraph

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 466 · function

```
FRigVMGetFocusedGraph & UUAFRigVMAssetEditorData::OnGetFocusedGraph()
```

Возвращает результат RigVMClient.OnGetFocusedGraph без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 466–469

```
468 Возвращает RigVMClient.OnGetFocusedGraph()
```

<a id="sym-342415"></a>

## UUAFRigVMAssetEditorData::OnGetFocusedGraph

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 471 · function

```
const FRigVMGetFocusedGraph & UUAFRigVMAssetEditorData::OnGetFocusedGraph() const
```

Возвращает результат RigVMClient.OnGetFocusedGraph без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 471–474

```
473 Возвращает RigVMClient.OnGetFocusedGraph()
```

<a id="sym-342416"></a>

## UUAFRigVMAssetEditorData::GetFocusedModel

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 476 · function

```
URigVMGraph * UUAFRigVMAssetEditorData::GetFocusedModel() const
```

Возвращает результат RigVMClient.GetFocusedModel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 476–479

```
478 Возвращает RigVMClient.GetFocusedModel()
```

<a id="sym-342417"></a>

## UUAFRigVMAssetEditorData::GetController

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 481 · function

```
URigVMController * UUAFRigVMAssetEditorData::GetController(const URigVMGraph * InGraph) const
```

Возвращает результат RigVMClient.GetController с аргументами InGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 481–484

```
483 Возвращает RigVMClient.GetController(InGraph)
```

<a id="sym-342418"></a>

## UUAFRigVMAssetEditorData::GetControllerByName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 486 · function

```
URigVMController * UUAFRigVMAssetEditorData::GetControllerByName(const FString InGraphName) const
```

Возвращает результат RigVMClient.GetControllerByName с аргументами InGraphName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 486–489

```
488 Возвращает RigVMClient.GetControllerByName(InGraphName)
```

<a id="sym-342419"></a>

## UUAFRigVMAssetEditorData::GetOrCreateController

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 491 · function

```
URigVMController * UUAFRigVMAssetEditorData::GetOrCreateController(URigVMGraph * InGraph)
```

Возвращает результат RigVMClient.GetOrCreateController с аргументами InGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 491–494

```
493 Возвращает RigVMClient.GetOrCreateController(InGraph)
```

<a id="sym-342420"></a>

## UUAFRigVMAssetEditorData::GetController

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 496 · function

```
URigVMController * UUAFRigVMAssetEditorData::GetController(const UEdGraph * InEdGraph) const
```

Возвращает результат RigVMClient.GetController с аргументами InEdGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 496–499

```
498 Возвращает RigVMClient.GetController(InEdGraph)
```

<a id="sym-342421"></a>

## UUAFRigVMAssetEditorData::GetOrCreateController

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 501 · function

```
URigVMController * UUAFRigVMAssetEditorData::GetOrCreateController(const UEdGraph * InEdGraph)
```

Возвращает результат RigVMClient.GetOrCreateController с аргументами InEdGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 501–504

```
503 Возвращает RigVMClient.GetOrCreateController(InEdGraph)
```

<a id="sym-342422"></a>

## UUAFRigVMAssetEditorData::GeneratePythonCommands

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 506 · function

```
TArray<FString> UUAFRigVMAssetEditorData::GeneratePythonCommands()
```

AST · строки 506–509

```
508 Возвращает TArray<FString>()
```

<a id="sym-342423"></a>

## UUAFRigVMAssetEditorData::SetupPinRedirectorsForBackwardsCompatibility

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 511 · function

```
void UUAFRigVMAssetEditorData::SetupPinRedirectorsForBackwardsCompatibility()
```

AST · строки 511–513

```
512 Пустое тело функции.
```

<a id="sym-342424"></a>

## UUAFRigVMAssetEditorData::OnModified

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 515 · function

```
FRigVMGraphModifiedEvent & UUAFRigVMAssetEditorData::OnModified()
```

Границы Ctags · строки 515–518

```
517 Возвращает RigVMGraphModifiedEvent
```

<a id="sym-342425"></a>

## UUAFRigVMAssetEditorData::IsFunctionPublic

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 520 · function

```
bool UUAFRigVMAssetEditorData::IsFunctionPublic(const FName & InFunctionName) const
```

AST · строки 520–523

```
522 Возвращает GetLocalFunctionLibrary()->IsFunctionPublic(InFunctionName)
```

<a id="sym-342426"></a>

## UUAFRigVMAssetEditorData::MarkFunctionPublic

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 525 · function

```
void UUAFRigVMAssetEditorData::MarkFunctionPublic(const FName & InFunctionName,bool bIsPublic)
```

AST · строки 525–534

```
527 Если (IsFunctionPublic(InFunctionName) == bIsPublic)
529   Завершает вызов без значения
532 Объявляет — URigVMController* Controller = RigVMClient.GetOrCreateController(GetLocalFunctionLibrary());
533 Вызывает Controller->MarkFunctionAsPublic(InFunctionName, bIsPublic)
```

<a id="sym-342427"></a>

## UUAFRigVMAssetEditorData::RenameGraph

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 536 · function

```
void UUAFRigVMAssetEditorData::RenameGraph(const FString & InNodePath,const FName & InNewName)
```

AST · строки 536–545

```
538 Если (URigVMGraph* ModelForNodePath = GetModel(InNodePath))
540   Если (UEdGraph* EdGraph = Cast<UEdGraph>(GetEditorObjectForRigVMGraph(ModelForNodePath)))
542     Вызывает RigVMClient.RenameModel(InNodePath, InNewName, true)
```

<a id="sym-342428"></a>

## UUAFRigVMAssetEditorData::GetRigVMSchemaClass

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 547 · function

```
UClass * UUAFRigVMAssetEditorData::GetRigVMSchemaClass() const
```

Возвращает результат UUAFRigVMAssetSchema::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 547–550

```
549 Возвращает UUAFRigVMAssetSchema::StaticClass()
```

<a id="sym-342429"></a>

## UUAFRigVMAssetEditorData::GetRigVMExecuteContextStruct

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 552 · function

```
UScriptStruct * UUAFRigVMAssetEditorData::GetRigVMExecuteContextStruct() const
```

Возвращает результат FAnimNextExecuteContext::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 552–555

```
554 Возвращает FAnimNextExecuteContext::StaticStruct()
```

<a id="sym-342430"></a>

## UUAFRigVMAssetEditorData::GetRigVMEdGraphClass

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 557 · function

```
UClass * UUAFRigVMAssetEditorData::GetRigVMEdGraphClass() const
```

Возвращает результат UAnimNextEdGraph::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 557–560

```
559 Возвращает UAnimNextEdGraph::StaticClass()
```

<a id="sym-342431"></a>

## UUAFRigVMAssetEditorData::GetRigVMEdGraphNodeClass

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 562 · function

```
UClass * UUAFRigVMAssetEditorData::GetRigVMEdGraphNodeClass() const
```

Возвращает результат UAnimNextEdGraphNode::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 562–565

```
564 Возвращает UAnimNextEdGraphNode::StaticClass()
```

<a id="sym-342432"></a>

## UUAFRigVMAssetEditorData::GetRigVMEdGraphSchemaClass

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 567 · function

```
UClass * UUAFRigVMAssetEditorData::GetRigVMEdGraphSchemaClass() const
```

Возвращает результат UAnimNextEdGraphSchema::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 567–570

```
569 Возвращает UAnimNextEdGraphSchema::StaticClass()
```

<a id="sym-342433"></a>

## UUAFRigVMAssetEditorData::GetRigVMEditorSettingsClass

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 572 · function

```
UClass * UUAFRigVMAssetEditorData::GetRigVMEditorSettingsClass() const
```

Возвращает результат URigVMEditorSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 572–575

```
574 Возвращает URigVMEditorSettings::StaticClass()
```

<a id="sym-342434"></a>

## UUAFRigVMAssetEditorData::GetRigVMClient

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 577 · function

```
FRigVMClient * UUAFRigVMAssetEditorData::GetRigVMClient()
```

Применяет унарный оператор & к RigVMClient и возвращает результат.

AST · строки 577–580

```
579 Возвращает &RigVMClient
```

<a id="sym-342435"></a>

## UUAFRigVMAssetEditorData::GetRigVMClient

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 582 · function

```
const FRigVMClient * UUAFRigVMAssetEditorData::GetRigVMClient() const
```

Применяет унарный оператор & к RigVMClient и возвращает результат.

AST · строки 582–585

```
584 Возвращает &RigVMClient
```

<a id="sym-342436"></a>

## UUAFRigVMAssetEditorData::GetRigVMGraphFunctionHost

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 587 · function

```
TScriptInterface<IRigVMGraphFunctionHost> UUAFRigVMAssetEditorData::GetRigVMGraphFunctionHost()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 587–590

```
589 Возвращает this
```

<a id="sym-342437"></a>

## UUAFRigVMAssetEditorData::GetRigVMGraphFunctionHost

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 592 · function

```
TScriptInterface<const IRigVMGraphFunctionHost> UUAFRigVMAssetEditorData::GetRigVMGraphFunctionHost() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 592–595

```
594 Возвращает this
```

<a id="sym-342438"></a>

## UUAFRigVMAssetEditorData::HandleRigVMGraphAdded

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 597 · function

```
void UUAFRigVMAssetEditorData::HandleRigVMGraphAdded(const FRigVMClient * InClient,const FString & InNodePath)
```

AST · строки 597–618

```
599 Если (URigVMGraph* RigVMGraph = InClient->GetModel(InNodePath))
601   Вызывает RigVMGraph->SetExecuteContextStruct(GetExecuteContextStruct())
603   Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedInitialization | RF_NeedLoad | RF_NeedPostLoad) && GetOuter() != GetTransientPackage())
606     Вызывает CreateEdGraph(RigVMGraph, true)
607     Вызывает RequestAutoVMRecompilation()
610   Ветка препроцессора — #if WITH_EDITOR
611     Если (!bSuspendPythonMessagesForRigVMClient)
613       Объявляет — const FString AssetName = RigVMGraph->GetSchema()->GetSanitizedName(GetName(), true, false);
614       Вызывает RigVMPythonUtils::Print(AssetName, FString::Printf(TEXT("asset.add_graph('%s')"), *RigVMGraph->GetName()))
```

<a id="sym-342439"></a>

## UUAFRigVMAssetEditorData::HandleRigVMGraphRemoved

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 620 · function

```
void UUAFRigVMAssetEditorData::HandleRigVMGraphRemoved(const FRigVMClient * InClient,const FString & InNodePath)
```

AST · строки 620–644

```
622 Если (URigVMGraph* RigVMGraph = InClient->GetModel(InNodePath))
624   Если (UUAFRigVMAssetEntry* Entry = FindEntryForRigVMGraph(RigVMGraph))
626     Если (IUAFRigVMGraphInterface* GraphInterface = Cast<IUAFRigVMGraphInterface>(Entry))
628       Вызывает GraphInterface->SetRigVMGraph(nullptr)
631   Вызывает GraphModels.Remove(RigVMGraph)
633   Вызывает RemoveEdGraph(RigVMGraph)
634   Вызывает RequestAutoVMRecompilation()
636   Ветка препроцессора — #if WITH_EDITOR
637     Если (!bSuspendPythonMessagesForRigVMClient)
639       Объявляет — const FString AssetName = RigVMGraph->GetSchema()->GetSanitizedName(GetName(), true, false);
640       Вызывает RigVMPythonUtils::Print(AssetName, FString::Printf(TEXT("asset.remove_graph('%s')"), *RigVMGraph->GetName()))
```

<a id="sym-342440"></a>

## UUAFRigVMAssetEditorData::HandleRigVMGraphRenamed

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 646 · function

```
void UUAFRigVMAssetEditorData::HandleRigVMGraphRenamed(const FRigVMClient * InClient,const FString & InOldNodePath,const FString & InNewNodePath)
```

AST · строки 646–659

```
648 Если (InClient->GetModel(InNewNodePath))
650   Объявляет — TArray<UEdGraph*> EdGraphs = GetAllEdGraphs();
651   Перебор — for (UEdGraph* EdGraph : EdGraphs)
653     Если (URigVMEdGraph* RigGraph = Cast<URigVMEdGraph>(EdGraph))
655       Вызывает RigGraph->HandleRigVMGraphRenamed(InOldNodePath, InNewNodePath)
```

<a id="sym-342441"></a>

## UUAFRigVMAssetEditorData::HandleConfigureRigVMController

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 662 · function

```
void UUAFRigVMAssetEditorData::HandleConfigureRigVMController(const FRigVMClient * InClient,URigVMController * InControllerToConfigure)
```

AST · строки 662–705

```
664 Вызывает InControllerToConfigure->OnModified().AddUObject(this, &UUAFRigVMAssetEditorData::HandleModifiedEvent)
666 Объявляет — TWeakObjectPtr<UUAFRigVMAssetEditorData> WeakThis(this);
668 Вызывает InControllerToConfigure->GetExternalVariablesDelegate.BindLambda([](URigVMGraph* InGraph) -> TArray<FRigVMExternalVariable> { if (InGraph) { if(URigVMHost* RigVMHost = InGraph->GetTypedOuter<URigVMHost>()) { return RigVMHost->GetExternalVariables(); } } return TArray<FRigVMExternalVariable>(); })
681 Вызывает InControllerToConfigure->GetCurrentByteCodeDelegate.BindLambda([WeakThis]() -> const FRigVMByteCode* { if (WeakThis.IsValid()) { if(UUAFRigVMAsset* Asset = WeakThis->GetTypedOuter<UUAFRigVMAsset>()) { if (Asset->VM) { return &Asset->VM->GetByteCode(); } } } return nullptr; })
697 Ветка препроцессора — #if WITH_EDITOR
698   Вызывает InControllerToConfigure->SetupDefaultUnitNodeDelegates(TDelegate<FName(FRigVMExternalVariable, FString)>::CreateLambda( [](FRigVMExternalVariable InVariableToCreate, FString InDefaultValue) -> FName { return NAME_None; } ))
```

<a id="sym-342442"></a>

## UUAFRigVMAssetEditorData::HandleConfigureRigVMController::__anon340532b30102

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 668 · function

```
TArray<FRigVMExternalVariable> UUAFRigVMAssetEditorData::HandleConfigureRigVMController::__anon340532b30102(URigVMGraph* InGraph)
```

Лямбда AST · строки 668–677

```
668 Захват лямбды — []
669 Если (InGraph)
671   Если (URigVMHost* RigVMHost = InGraph->GetTypedOuter<URigVMHost>())
673     Возвращает RigVMHost->GetExternalVariables()
676 Возвращает TArray<FRigVMExternalVariable>()
```

<a id="sym-342443"></a>

## UUAFRigVMAssetEditorData::HandleConfigureRigVMController::__anon340532b30202

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 682 · function

```
const FRigVMByteCode * UUAFRigVMAssetEditorData::HandleConfigureRigVMController::__anon340532b30202()
```

Лямбда AST · строки 682–695

```
681 Захват лямбды — [WeakThis]
683 Если (WeakThis.IsValid())
685   Если (UUAFRigVMAsset* Asset = WeakThis->GetTypedOuter<UUAFRigVMAsset>())
687     Если (Asset->VM)
689       Возвращает &Asset->VM->GetByteCode()
693 Возвращает nullptr
```

<a id="sym-342444"></a>

## UUAFRigVMAssetEditorData::HandleConfigureRigVMController::__anon340532b30302

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 700 · function

```
FName UUAFRigVMAssetEditorData::HandleConfigureRigVMController::__anon340532b30302(FRigVMExternalVariable InVariableToCreate, FString InDefaultValue)
```

Лямбда AST · строки 700–702

```
699 Захват лямбды — []
701 Возвращает NAME_None
```

<a id="sym-342445"></a>

## UUAFRigVMAssetEditorData::GetEditorObjectForRigVMGraph

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 707 · function

```
UObject * UUAFRigVMAssetEditorData::GetEditorObjectForRigVMGraph(const URigVMGraph * InVMGraph) const
```

AST · строки 707–769

```
709 Если (InVMGraph)
711   Если (InVMGraph->IsA<URigVMFunctionLibrary>())
713     Возвращает Cast<UObject>(FunctionLibraryEdGraph.Get())
716   Объявляет — const auto FindSubgraph = ([](const FString SearchGraphNodePath, URigVMEdGraph* EdGraph) -> URigVMEdGraph* { TArray<UEdGraph*> SubGraphs; EdGraph->GetAllChildrenGraphs(SubGraphs); for (UEdGraph* SubGraph : SubGraphs) { if (URigVMEdGraph* RigVMEdGraph = Cast<URigVMEdGraph>(SubGraph)) { if (RigVMEdGraph->GetRigVMNodePath() == SearchGraphNodePath) { return RigVMEdGraph; } } } return nullptr; });
733   Объявляет — const FString GraphNodePath = InVMGraph->GetNodePath();
734   Перебор — for(UUAFRigVMAssetEntry* Entry : Entries)
736     Если (IUAFRigVMGraphInterface* GraphInterface = Cast<IUAFRigVMGraphInterface>(Entry))
738       Объявляет — URigVMEdGraph* EdGraph = GraphInterface->GetEdGraph();
740       Если (const URigVMGraph* RigVMGraph = GraphInterface->GetRigVMGraph())
742         Если (RigVMGraph == InVMGraph)
744           Возвращает EdGraph
748       Если (URigVMEdGraph* RigVMEdGraph = FindSubgraph(GraphNodePath, EdGraph))
750         Возвращает RigVMEdGraph
755   Перебор — for (const TObjectPtr<URigVMEdGraph>& FunctionEdGraph : FunctionEdGraphs)
757     Если (FunctionEdGraph->ModelNodePath == GraphNodePath)
759       Возвращает FunctionEdGraph
762     Если (URigVMEdGraph* RigVMEdGraph = FindSubgraph(GraphNodePath, FunctionEdGraph))
764       Возвращает RigVMEdGraph
768 Возвращает nullptr
```

<a id="sym-342446"></a>

## UUAFRigVMAssetEditorData::GetEditorObjectForRigVMGraph::__anon340532b30402

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 717 · function

```
URigVMEdGraph * UUAFRigVMAssetEditorData::GetEditorObjectForRigVMGraph::__anon340532b30402(const FString SearchGraphNodePath, URigVMEdGraph* EdGraph)
```

Лямбда AST · строки 717–731

```
716 Захват лямбды — []
718 Объявляет — TArray<UEdGraph*> SubGraphs;
719 Вызывает EdGraph->GetAllChildrenGraphs(SubGraphs)
720 Перебор — for (UEdGraph* SubGraph : SubGraphs)
722   Если (URigVMEdGraph* RigVMEdGraph = Cast<URigVMEdGraph>(SubGraph))
724     Если (RigVMEdGraph->GetRigVMNodePath() == SearchGraphNodePath)
726       Возвращает RigVMEdGraph
730 Возвращает nullptr
```

<a id="sym-342447"></a>

## UUAFRigVMAssetEditorData::GetRigVMGraphForEditorObject

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 771 · function

```
URigVMGraph * UUAFRigVMAssetEditorData::GetRigVMGraphForEditorObject(UObject * InObject) const
```

AST · строки 771–789

```
773 Если (const URigVMEdGraph* Graph = Cast<URigVMEdGraph>(InObject))
775   Если (Graph->bIsFunctionDefinition)
777     Если (URigVMLibraryNode* LibraryNode = RigVMClient.GetFunctionLibrary()->FindFunction(*Graph->ModelNodePath))
779       Возвращает LibraryNode->GetContainedGraph()
782   Иначе
784     Возвращает RigVMClient.GetModel(Graph->ModelNodePath)
788 Возвращает nullptr
```

<a id="sym-342448"></a>

## UUAFRigVMAssetEditorData::GetRigVMGraphFunctionStore

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 791 · function

```
FRigVMGraphFunctionStore * UUAFRigVMAssetEditorData::GetRigVMGraphFunctionStore()
```

AST · строки 791–795

```
793 Вызывает ConditionalPatchFunctionsOnLoad()
794 Возвращает &GraphFunctionStore
```

<a id="sym-342449"></a>

## UUAFRigVMAssetEditorData::GetRigVMGraphFunctionStore

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 797 · function

```
const FRigVMGraphFunctionStore * UUAFRigVMAssetEditorData::GetRigVMGraphFunctionStore() const
```

Применяет унарный оператор & к GraphFunctionStore и возвращает результат.

AST · строки 797–800

```
799 Возвращает &GraphFunctionStore
```

<a id="sym-342450"></a>

## UUAFRigVMAssetEditorData::CreateContainedGraphModel

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 802 · function

```
TObjectPtr<URigVMGraph> UUAFRigVMAssetEditorData::CreateContainedGraphModel(URigVMCollapseNode * CollapseNode,const FName & Name)
```

AST · строки 802–822

```
804 Вызывает check(CollapseNode)
806 Объявляет — TObjectPtr<URigVMGraph> Model = NewObject<URigVMGraph>(CollapseNode, Name);
808 Вызывает check(CollapseNode->GetGraph())
809 Если (CollapseNode->GetGraph()->GetSchema() != nullptr)
811   Вызывает Model->SetSchemaClass(CollapseNode->GetGraph()->GetSchema()->GetClass())
813 Иначе
815   Вызывает Model->SetSchemaClass(RigVMClient.GetDefaultSchemaClass())
818 Объявляет — URigVMGraph* CollapseNodeModelRootGraph = CollapseNode->GetRootGraph();
819 Вызывает check(CollapseNodeModelRootGraph)
821 Возвращает Model
```

<a id="sym-342451"></a>

## UUAFRigVMAssetEditorData::BuildFunctionHeadersContext

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 824 · function

```
void UUAFRigVMAssetEditorData::BuildFunctionHeadersContext(const FRigVMCompileSettings & InSettings,FAnimNextGetFunctionHeaderCompileContext & OutCompileContext) const
```

AST · строки 824–836

```
827 Перебор — for (const FRigVMGraphFunctionData& FunctionData : GraphFunctionStore.PublicFunctions)
829   Если (FunctionData.Header.IsValid())
831     Объявляет — FAnimNextProgrammaticFunctionHeader AnimNextFunctionHeader = {};
832     Записывает в AnimNextFunctionHeader.FunctionHeader значение FunctionData.Header
833     Вызывает OutCompileContext.AddUniqueFunctionHeader(AnimNextFunctionHeader)
```

<a id="sym-342452"></a>

## UUAFRigVMAssetEditorData::BuildFunctionWrapperEventVariables

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 838 · function

```
void UUAFRigVMAssetEditorData::BuildFunctionWrapperEventVariables(FAnimNextRigVMAssetCompileContext & InContext) const
```

AST · строки 838–873

```
840 Объявляет — using namespace UE::UAF::UncookedOnly;
842 Перебор — for (const FAnimNextProgrammaticFunctionHeader& ProgrammaticFunctionHeader : InContext.FunctionHeaders)
844   Объявляет — const FRigVMGraphFunctionHeader& FunctionHeader = ProgrammaticFunctionHeader.FunctionHeader;
847   Если (FunctionHeader.GetFunctionHostObject() != this)
849     Переходит к следующей итерации — continue;
852   Перебор — for (const FRigVMGraphFunctionArgument& Argument : FunctionHeader.Arguments)
855     Если (Argument.Direction == ERigVMPinDirection::Input || Argument.Direction == ERigVMPinDirection::Output)
857       Если (Argument.IsValid())
859         Если (Argument.bIsInputVariable)
861           Переходит к следующей итерации — continue;
864         Объявляет — FRigVMGraphFunctionArgument InternallyNamedArgument = Argument;
865         Объявляет — FName InternalArgName = FName(FUtils::MakeFunctionWrapperVariableName(FunctionHeader.Name, Argument.Name));
866         Объявляет — FName SanitizedInternalArgName = FRigVMPropertyDescription::SanitizeName(InternalArgName);
867         Записывает в InternallyNamedArgument.Name значение SanitizedInternalArgName
868         Вызывает InContext.ProgrammaticVariables.Add(FAnimNextProgrammaticVariable::FromRigVMGraphFunctionArgument(InternallyNamedArgument))
```

<a id="sym-342453"></a>

## UUAFRigVMAssetEditorData::BuildFunctionWrapperEvents

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 875 · function

```
void UUAFRigVMAssetEditorData::BuildFunctionWrapperEvents(FAnimNextRigVMAssetCompileContext & InContext,const FRigVMCompileSettings & InSettings)
```

AST · строки 875–1071

```
877 Объявляет — using namespace UE::UAF::UncookedOnly;
879 Объявляет — UUAFRigVMAsset* Asset = FUtils::GetAsset<UUAFRigVMAsset>(this);
880 Вызывает Asset->FunctionData.Reset()
882 Объявляет — FRigVMClient* VMClient = GetRigVMClient();
885 Объявляет — const bool bSetupUndoRedo = false;
886 Объявляет — URigVMGraph* WrapperGraph = NewObject<URigVMGraph>(this, NAME_None, RF_Transient);
887 Объявляет — URigVMController* Controller = VMClient->GetOrCreateController(WrapperGraph);
888 Объявляет — FRigVMControllerNotifGuard NotifGuard(Controller);
889 Объявляет — FRigVMControllerASTLinkCheckGuard LinkCheckGuard(Controller);
890 Объявляет — bool bAddedWrapperEvent = true;
891 Объявляет — TArray<FRigVMExternalVariable> ExternalVariables = Asset->GetExternalVariables();
893 Перебор — for(const FAnimNextProgrammaticFunctionHeader& AnimNextFunctionHeader : InContext.FunctionHeaders)
896   Объявляет — constexpr bool bSuspendNotificationForInternalVariables = false;
897   Объявляет — FRigVMControllerNotifGuard VarNotifGuard(Controller, bSuspendNotificationForInternalVariables);
899   Объявляет — const FRigVMGraphFunctionHeader& FunctionHeader = AnimNextFunctionHeader.FunctionHeader;
901   Объявляет — URigVMLibraryNode* LibraryNode = Cast<URigVMLibraryNode>(FunctionHeader.LibraryPointer.GetNodeSoftPath().TryLoad());
902   Если (LibraryNode == nullptr)
904     Вызывает InSettings.ReportError(FString::Printf(TEXT("Could not find function '%s'"), *FunctionHeader.Name.ToString()))
905     Переходит к следующей итерации — continue;
909   Объявляет — FString WrapperEventName = FUtils::MakeFunctionWrapperEventName(FunctionHeader.Name);
910   Объявляет — URigVMUnitNode* EventNode = Controller->AddUnitNode(FRigVMFunction_UserDefinedEvent::StaticStruct(), TEXT("Execute"), FVector2D::ZeroVector, FunctionHeader.Name.ToString(), bSetupUndoRedo);
911   Если (EventNode == nullptr)
913     Вызывает InSettings.ReportError(FString::Printf(TEXT("Could not spawn event node for function '%s'"), *FunctionHeader.Name.ToString()))
914     Переходит к следующей итерации — continue;
916   Объявляет — URigVMPin* EventNamePin = EventNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigVMFunction_UserDefinedEvent, EventName));
917   Если (EventNamePin == nullptr)
919     Вызывает InSettings.ReportError(FString::Printf(TEXT("Could not find custom event name pin")))
920     Переходит к следующей итерации — continue;
922   Вызывает Controller->SetPinDefaultValue(EventNamePin->GetPinPath(), WrapperEventName, true, bSetupUndoRedo)
925   Объявляет — URigVMFunctionReferenceNode* FunctionNode = Controller->AddFunctionReferenceNode(LibraryNode, FVector2D::ZeroVector, FunctionHeader.Name.ToString(), bSetupUndoRedo);
926   Если (FunctionNode == nullptr)
928     Вызывает InSettings.ReportError(FString::Printf(TEXT("Could not spawn function node for function '%s'"), *FunctionHeader.Name.ToString()))
929     Переходит к следующей итерации — continue;
932   Если (!ExternalVariables.IsEmpty())
934     Перебор — for (const URigVMPin* Pin : FunctionNode->GetPins())
936       Если (!Pin->IsDefinedAsInputVariable())
938         Переходит к следующей итерации — continue;
940       Вызывает Controller->BindPinToVariable(Pin->GetPinPath(), Pin->GetName())
945   Объявляет — URigVMPin* CurrentExecuteOutputPin = EventNode->FindPin(FRigVMStruct::ExecuteContextName.ToString());
946   Объявляет — URigVMPin* ExecuteInputPin = FunctionNode->FindPin(FRigVMStruct::ExecuteContextName.ToString());
947   Если (ExecuteInputPin && !Controller->AddLink(CurrentExecuteOutputPin, ExecuteInputPin, bSetupUndoRedo))
949     Вызывает InSettings.ReportError(FString::Printf(TEXT("Could not link execute pins for function '%s'"), *FunctionHeader.Name.ToString()))
950     Переходит к следующей итерации — continue;
954   Записывает в CurrentExecuteOutputPin значение ExecuteInputPin ? ExecuteInputPin : CurrentExecuteOutputPin
957   Объявляет — TArray<int32> ArgIndices;
958   Перебор — for (const FRigVMGraphFunctionArgument& Argument : FunctionHeader.Arguments)
961     Если (Argument.Direction == ERigVMPinDirection::IO || !Argument.IsValid() || Argument.bIsInputVariable)
963       Переходит к следующей итерации — continue;
966     Объявляет — bool bIsGetter = Argument.Direction == ERigVMPinDirection::Input;
967     Объявляет — FName InternalArgName = FName(FUtils::MakeFunctionWrapperVariableName(FunctionHeader.Name, Argument.Name));
968     Объявляет — FName SanitizedInternalArgName = FRigVMPropertyDescription::SanitizeName(InternalArgName);
969     Объявляет — int32 VariableIndex = ExternalVariables.IndexOfByPredicate([&SanitizedInternalArgName](const FRigVMExternalVariable& InVariable) { return InVariable.GetName() == SanitizedInternalArgName; });
974     Если (VariableIndex == INDEX_NONE)
976       Если (FunctionHeader.GetFunctionHostObject() != this)
978         Вызывает InSettings.ReportError(FString::Printf(TEXT("Missing Shared Variables Reference to %s required for function %s"), FunctionHeader.GetFunctionHostObject() ? *FUtils::GetAsset(Cast<UUAFRigVMAssetEditorData>(FunctionHeader.GetFunctionHostObject().GetObject()))->GetFName().ToString() : TEXT("None"), *FunctionHeader.Name.ToString()))
980       Иначе
982         Вызывает InSettings.ReportError(FString::Printf(TEXT("Failed to link internal variable param node to function: %s -> %s"), *Argument.Name.ToString(), *FunctionHeader.Name.ToString()))
985       Переходит к следующей итерации — continue;
988     Вызывает ArgIndices.Add(VariableIndex)
990     Если (bIsGetter)
992       Объявляет — URigVMVariableNode* FunctionParamVariableNode = Controller->AddVariableNode(SanitizedInternalArgName , Argument.CPPType.ToString() , Argument.CPPTypeObject.Get() , bIsGetter , Argument.DefaultValue , FVector2D::ZeroVector , SanitizedInternalArgName.ToString() , bSetupUndoRedo);
1001       Если (!FunctionParamVariableNode)
1003         Вызывает InSettings.ReportError(FString::Printf(TEXT("Failed to add internal variable node for param: %s, var: %s"), *FunctionHeader.Name.ToString(), *InternalArgName.ToString()))
1004         Завершает вызов без значения
1008       Объявляет — URigVMPin* ParamValuePin = FunctionParamVariableNode->GetValuePin();
1009       Объявляет — URigVMPin* FunctionArgumentPin = FunctionNode->FindPin(Argument.Name.ToString());
1010       Если (!Controller->AddLink(ParamValuePin, FunctionArgumentPin, bSetupUndoRedo))
1012         Вызывает InSettings.ReportError(FString::Printf(TEXT("Failed to link internal variable param node to function: %s -> %s"), *GetNameSafe(ParamValuePin), *GetNameSafe(FunctionArgumentPin)))
1013         Завершает вызов без значения
1017     Если (!bIsGetter)
1020       Объявляет — URigVMVariableNode* FunctionResultVariableNode = Controller->AddVariableNode(SanitizedInternalArgName , Argument.CPPType.ToString() , Argument.CPPTypeObject.Get() , bIsGetter , Argument.DefaultValue , FVector2D::ZeroVector , SanitizedInternalArgName.ToString() , bSetupUndoRedo);
1029       Если (!FunctionResultVariableNode)
1031         Вызывает InSettings.ReportError(FString::Printf(TEXT("Failed to add internal variable node for result: %s, var: %s"), *FunctionHeader.Name.ToString(), *InternalArgName.ToString()))
1032         Завершает вызов без значения
1036       Объявляет — URigVMPin* FunctionResultPin = FunctionNode->FindPin(Argument.Name.ToString());
1037       Объявляет — URigVMPin* ResultValuePin = FunctionResultVariableNode->GetValuePin();
1038       Если (!Controller->AddLink(FunctionResultPin, ResultValuePin, bSetupUndoRedo))
1040         Вызывает InSettings.ReportError(FString::Printf(TEXT("Failed to link internal variable result node to function: %s -> %s"), *GetNameSafe(FunctionResultPin), *GetNameSafe(ResultValuePin)))
1041         Завершает вызов без значения
1045       Объявляет — URigVMPin* ResultExecuteInputPin = FunctionResultVariableNode->FindPin(FRigVMStruct::ExecuteContextName.ToString());
1046       Если (!Controller->AddLink(CurrentExecuteOutputPin, ResultExecuteInputPin, bSetupUndoRedo))
1048         Вызывает InSettings.ReportError(FString::Printf(TEXT("Failed to link execute pins for variable result node: %s -> %s"), *GetNameSafe(CurrentExecuteOutputPin), *GetNameSafe(ResultExecuteInputPin)))
1049         Завершает вызов без значения
1053       Записывает в CurrentExecuteOutputPin значение ResultExecuteInputPin
1057   Записывает в bAddedWrapperEvent значение true
1059   Объявляет — FAnimNextRigVMFunctionData FunctionData;
1060   Записывает в FunctionData.FunctionGuid значение FunctionHeader.Variant.Guid
1061   Записывает в FunctionData.Name значение FunctionHeader.Name
1062   Записывает в FunctionData.EventName значение FName(*WrapperEventName)
1063   Записывает в FunctionData.ArgIndices значение MoveTemp(ArgIndices)
1064   Вызывает Asset->FunctionData.Add(MoveTemp(FunctionData))
1067 Если (bAddedWrapperEvent)
1069   Вызывает InContext.ProgrammaticGraphs.Add(WrapperGraph)
```

<a id="sym-342454"></a>

## UUAFRigVMAssetEditorData::BuildFunctionWrapperEvents::__anon340532b30502

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 970 · function

```
UUAFRigVMAssetEditorData::BuildFunctionWrapperEvents::__anon340532b30502(const FRigVMExternalVariable& InVariable)
```

Лямбда AST · строки 970–972

```
969 Захват лямбды — [&SanitizedInternalArgName]
971 Возвращает InVariable.GetName() == SanitizedInternalArgName
```

<a id="sym-342455"></a>

## UUAFRigVMAssetEditorData::RecompileVM

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 1073 · function

```
void UUAFRigVMAssetEditorData::RecompileVM()
```

AST с фрагментами · строки 1073–1217

```
1075 Объявляет — using namespace UE::UAF::UncookedOnly;
1077 Если (bIsCompiling)
1079   Завершает вызов без значения
1082 Объявляет — TGuardValue<bool> CompilingGuard(bIsCompiling, true);
1084 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UUAFRigVMAssetEditorData::RecompileVM)
1086 Объявляет — UUAFRigVMAsset* Asset = FUtils::GetAsset<UUAFRigVMAsset>(this);
1087 Объявляет — FCompilationScope CompileScope(Asset);
1089 Вызывает VMCompileSettings.SetExecuteContextStruct(FAnimNextExecuteContext::StaticStruct())
1090 Объявляет — FRigVMCompileSettings Settings = (bCompileInDebugMode) ? FRigVMCompileSettings::Fast(VMCompileSettings.GetExecuteContextStruct()) : VMCompileSettings;
1091 Записывает в Settings.SurpressInfoMessages значение false
1092 Записывает в Settings.bWarnAboutDuplicateEvents значение true
1093 Вызывает Settings.ASTSettings.ReportDelegate.BindUObject(this, &UUAFRigVMAssetEditorData::HandleReportFromCompiler)
1095 Записывает в Asset->VMRuntimeSettings значение VMRuntimeSettings
1096 Вызывает Asset->Components.Empty()
1098 Записывает в bDisplayCompilePIEWarning значение true
1100 Вызывает OnPreCompileAsset(Settings)
1102 Вызывает CachedExports.Reset()
1104 Записывает в bWarningsDuringCompilation значение false
1105 Записывает в bErrorsDuringCompilation значение false
1106 Записывает в bHasCompiledVariables значение false
1108 Записывает в RigGraphDisplaySettings.MinMicroSeconds значение RigGraphDisplaySettings.LastMinMicroSeconds = DBL_MAX
1109 Записывает в RigGraphDisplaySettings.MaxMicroSeconds значение RigGraphDisplaySettings.LastMaxMicroSeconds = (double)INDEX_NONE
1111 Объявляет — FAnimNextRigVMAssetCompileContext CompileContext = { this };
1113 Объявляет — TGuardValue<bool> ReentrantGuardSelf(bSuspendModelNotificationsForSelf, true);
1114 Объявляет — TGuardValue<bool> ReentrantGuardOthers(RigVMClient.bSuspendModelNotificationsForOthers, true);
1116 Вызывает FUtils::RecreateVM(Asset)
1118 Вызывает GatherDefaultComponents(Asset)
1121 Объявляет — FAnimNextGetFunctionHeaderCompileContext GetFunctionHeaderCompileContext(CompileContext);
1122 Вызывает BuildFunctionHeadersContext(Settings, GetFunctionHeaderCompileContext)
1123 Вызывает OnPreCompileGetProgrammaticFunctionHeaders(Settings, GetFunctionHeaderCompileContext)
1126 Вызывает BuildFunctionWrapperEventVariables(CompileContext)
1129 Объявляет — FAnimNextGetVariableCompileContext GetVariableCompileContext(CompileContext);
1130 Вызывает BuildProgrammaticVariablesContext(Settings, GetVariableCompileContext)
1131 Вызывает FUtils::CompileVariables(Settings, Asset, GetVariableCompileContext)
1132 Вызывает OnPostCompileVariables(Settings, GetVariableCompileContext)
1135 Вызывает BuildFunctionWrapperEvents(CompileContext, Settings)
1138 Объявляет — FAnimNextGetGraphCompileContext GetGraphCompileContext(CompileContext);
1139 Вызывает OnPreCompileGetProgrammaticGraphs(Settings, GetGraphCompileContext)
1142 Перебор — for(URigVMGraph* ProgrammaticGraph : CompileContext.ProgrammaticGraphs)
1144   Вызывает check(ProgrammaticGraph != nullptr)
1147 Объявляет — FRigVMClient* VMClient = GetRigVMClient();
1149 Записывает в CompileContext.AllGraphs значение VMClient->GetAllModels(false, false)
1150 Вызывает CompileContext.AllGraphs.Append(CompileContext.ProgrammaticGraphs)
1153 Объявляет — FAnimNextProcessGraphCompileContext ProcessGraphCompileContext(CompileContext);
1154 Вызывает OnPreCompileProcessGraphs(Settings, ProcessGraphCompileContext)
1157 Если (CompileContext.AllGraphs.Num() > 0)
1159   Объявляет — URigVMController* Controller = VMClient->GetOrCreateController(CompileContext.AllGraphs[0]);
1161   Объявляет — URigVMCompiler* Compiler = URigVMCompiler::StaticClass()->GetDefaultObject<URigVMCompiler>();
1162   Вызывает Compiler->Compile(Settings, CompileContext.AllGraphs, Controller, Asset->VM, Asset->ExtendedExecuteContext, Asset->GetExternalVariables(), &PinToOperandMap)
1166 Вызывает Asset->VM->Initialize(Asset->ExtendedExecuteContext)
1167 Вызывает Asset->GenerateUserDefinedDependenciesData(Asset->ExtendedExecuteContext)
1168 Вызывает Asset->GenerateRequiredPluginsData(Asset->ExtendedExecuteContext)
1171 Вызывает Asset->InitializeVM(FRigUnit_AnimNextBeginExecution::EventName)
1173 Если (bErrorsDuringCompilation)
1175   Если (Settings.SurpressErrors)
1177     Вызывает Settings.Reportf(EMessageSeverity::Info, Asset, TEXT("Compilation Errors may be suppressed for AnimNext asset: %s. See VM Compile Settings for more Details"), *Asset->GetName())
1181 Вызывает SetVMRecompilationRequired(false)
1182 Записывает в bVMRecompilationRequested значение false
1184 Если (Asset->VM)
1186   Вызывает RigVMCompiledEvent.Broadcast(Asset, Asset->VM, Asset->ExtendedExecuteContext)
1189 Ветка препроцессора — #if WITH_EDITOR
1191   Если (CVarDumpProgrammaticGraphs.GetValueOnGameThread())
1193     Вызывает FUtils::OpenProgrammaticGraphs(this, CompileContext.ProgrammaticGraphs)
1195   Фрагмент с неоднозначным синтаксисом — else
1198 Вызывает RemoveProgrammaticGraphs(CompileContext.ProgrammaticGraphs)
1201 Вызывает RemoveTransientGraphs(CompileContext.AllGraphs)
1203 Вызывает OnPostCompileCleanup(Settings)
1205 Ветка препроцессора — #if WITH_EDITOR
1210 Если (IAssetRegistry* AssetRegistry = IAssetRegistry::Get())
1212   Вызывает AssetRegistry->AssetUpdateTags(Asset, EAssetRegistryTagsCaller::Fast)
1216 Вызывает checkf(bHasCompiledVariables, TEXT("Asset variables are expected to be compiled as part of compilation process"))
```

<a id="sym-342456"></a>

## UUAFRigVMAssetEditorData::GatherDefaultComponents

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 1219 · function

```
void UUAFRigVMAssetEditorData::GatherDefaultComponents(UUAFRigVMAsset * InAsset)
```

AST · строки 1219–1300

```
1221 Объявляет — TArray<TInstancedStruct<FUAFAssetInstanceComponent>> DefaultComponents;
1224 Вызывает DefaultComponents.Add(TInstancedStruct<FUAFRigVMComponent>::Make())
1227 Объявляет — FRigVMClient* VMClient = GetRigVMClient();
1228 Перебор — for(const URigVMGraph* Graph : VMClient->GetAllModels(false, false))
1230   Перебор — for(URigVMNode* Node : Graph->GetNodes())
1232     Объявляет — URigVMTemplateNode* TemplateNode = Cast<URigVMTemplateNode>(Node);
1233     Если (TemplateNode == nullptr)
1235       Переходит к следующей итерации — continue;
1238     Объявляет — UScriptStruct* Struct = TemplateNode->GetScriptStruct();
1239     Если (Struct == nullptr)
1241       Переходит к следующей итерации — continue;
1244     Объявляет — static FName Metadata_RequiredComponents("RequiredComponents");
1245     Объявляет — FString ComponentsString = Struct->GetMetaData(Metadata_RequiredComponents);
1246     Если (ComponentsString.Len() == 0)
1248       Переходит к следующей итерации — continue;
1251     Вызывает UE::String::ParseTokens(ComponentsString, TEXT(','), [this, &DefaultComponents](FStringView InToken) { FString StructName(InToken); UScriptStruct* ComponentStruct = FindFirstObject<UScriptStruct>(*StructName); if(ComponentStruct && !DefaultComponents.ContainsByPredicate([ComponentStruct](const TInstancedStruct<FUAFAssetInstanceComponent>& InComponent){ return InComponent.GetScriptStruct() == ComponentStruct; })) { TInstancedStruct<FUAFAssetInstanceComponent> NewComponent; NewComponent.InitializeAsScriptStruct(ComponentStruct); DefaultComponents.Add(MoveTemp(NewComponent)); } })
1266 Вызывает Components.RemoveAll([&DefaultComponents](const TInstancedStruct<FUAFAssetInstanceComponent>& InComponent) { return !DefaultComponents.ContainsByPredicate([&InComponent](const TInstancedStruct<FUAFAssetInstanceComponent>& InDefaultComponent) { return InDefaultComponent.GetScriptStruct() == InComponent.GetScriptStruct(); }); })
1275 Перебор — for (TInstancedStruct<FUAFAssetInstanceComponent>& DefaultComponent : DefaultComponents)
1277   Если (!Components.ContainsByPredicate([&DefaultComponent](const TInstancedStruct<FUAFAssetInstanceComponent>& InComponent) { return DefaultComponent.GetScriptStruct() == InComponent.GetScriptStruct(); }))
1282     Вызывает Components.Add(MoveTemp(DefaultComponent))
1287 Перебор — for (const TInstancedStruct<FUAFAssetInstanceComponent>& AdditionalComponent : AdditionalComponents)
1289   Если (AdditionalComponent.IsValid() && !Components.ContainsByPredicate([&AdditionalComponent](const TInstancedStruct<FUAFAssetInstanceComponent>& InComponent) { return AdditionalComponent.GetScriptStruct() == InComponent.GetScriptStruct(); }))
1294     Вызывает Components.Add(AdditionalComponent)
1299 Записывает в InAsset->Components значение Components
```

<a id="sym-342457"></a>

## UUAFRigVMAssetEditorData::GatherDefaultComponents::__anon340532b30602

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 1252 · function

```
UUAFRigVMAssetEditorData::GatherDefaultComponents::__anon340532b30602(FStringView InToken)
```

Лямбда AST · строки 1252–1261

```
1251 Захват лямбды — [this, &DefaultComponents]
1253 Объявляет — FString StructName(InToken);
1254 Объявляет — UScriptStruct* ComponentStruct = FindFirstObject<UScriptStruct>(*StructName);
1255 Если (ComponentStruct && !DefaultComponents.ContainsByPredicate([ComponentStruct](const TInstancedStruct<FUAFAssetInstanceComponent>& InComponent){ return InComponent.GetScriptStruct() == ComponentStruct; }))
1257   Объявляет — TInstancedStruct<FUAFAssetInstanceComponent> NewComponent;
1258   Вызывает NewComponent.InitializeAsScriptStruct(ComponentStruct)
1259   Вызывает DefaultComponents.Add(MoveTemp(NewComponent))
```

<a id="sym-342458"></a>

## UUAFRigVMAssetEditorData::GatherDefaultComponents::__anon340532b30602::__anon340532b30702

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 1255 · function

```
UUAFRigVMAssetEditorData::GatherDefaultComponents::__anon340532b30602::__anon340532b30702(const TInstancedStruct<FUAFAssetInstanceComponent>& InComponent)
```

Лямбда AST · строки 1255–1255

```
1255 Захват лямбды — [ComponentStruct]
1255 Возвращает InComponent.GetScriptStruct() == ComponentStruct
```

<a id="sym-342459"></a>

## UUAFRigVMAssetEditorData::GatherDefaultComponents::__anon340532b30802

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 1267 · function

```
UUAFRigVMAssetEditorData::GatherDefaultComponents::__anon340532b30802(const TInstancedStruct<FUAFAssetInstanceComponent>& InComponent)
```

Лямбда AST · строки 1267–1272

```
1266 Захват лямбды — [&DefaultComponents]
1268 Возвращает !DefaultComponents.ContainsByPredicate([&InComponent](const TInstancedStruct<FUAFAssetInstanceComponent>& InDefaultComponent) { return InDefaultComponent.GetScriptStruct() == InComponent.GetScriptStruct(); })
```

<a id="sym-342460"></a>

## UUAFRigVMAssetEditorData::GatherDefaultComponents::__anon340532b30802::__anon340532b30902

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 1269 · function

```
UUAFRigVMAssetEditorData::GatherDefaultComponents::__anon340532b30802::__anon340532b30902(const TInstancedStruct<FUAFAssetInstanceComponent>& InDefaultComponent)
```

Лямбда AST · строки 1269–1271

```
1268 Захват лямбды — [&InComponent]
1270 Возвращает InDefaultComponent.GetScriptStruct() == InComponent.GetScriptStruct()
```

<a id="sym-342461"></a>

## UUAFRigVMAssetEditorData::GatherDefaultComponents::__anon340532b30a02

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 1278 · function

```
UUAFRigVMAssetEditorData::GatherDefaultComponents::__anon340532b30a02(const TInstancedStruct<FUAFAssetInstanceComponent>& InComponent)
```

Лямбда AST · строки 1278–1280

```
1277 Захват лямбды — [&DefaultComponent]
1279 Возвращает DefaultComponent.GetScriptStruct() == InComponent.GetScriptStruct()
```

<a id="sym-342462"></a>

## UUAFRigVMAssetEditorData::GatherDefaultComponents::__anon340532b30b02

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 1290 · function

```
UUAFRigVMAssetEditorData::GatherDefaultComponents::__anon340532b30b02(const TInstancedStruct<FUAFAssetInstanceComponent>& InComponent)
```

Лямбда AST · строки 1290–1292

```
1289 Захват лямбды — [&AdditionalComponent]
1291 Возвращает AdditionalComponent.GetScriptStruct() == InComponent.GetScriptStruct()
```

<a id="sym-342463"></a>

## UUAFRigVMAssetEditorData::RemoveProgrammaticGraphs

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 1302 · function

```
void UUAFRigVMAssetEditorData::RemoveProgrammaticGraphs(TArrayView<URigVMGraph * > InGraphs)
```

AST · строки 1302–1311

```
1304 Объявляет — FRigVMClient* VMClient = GetRigVMClient();
1306 Перебор — for(URigVMGraph* Graph : InGraphs)
1308   Вызывает VMClient->RemoveController(Graph)
1309   Вызывает Graph->Rename(nullptr, GetTransientPackage(), REN_AllowPackageLinkerMismatch | REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional)
```

<a id="sym-342464"></a>

## UUAFRigVMAssetEditorData::RemoveTransientGraphs

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 1313 · function

```
void UUAFRigVMAssetEditorData::RemoveTransientGraphs(TArrayView<URigVMGraph * > InGraphs)
```

AST · строки 1313–1325

```
1315 Объявляет — FRigVMClient* VMClient = GetRigVMClient();
1317 Перебор — for(URigVMGraph* Graph : InGraphs)
1319   Если (Graph->HasAnyFlags(RF_Transient))
1321     Вызывает VMClient->RemoveController(Graph)
1322     Вызывает Graph->Rename(nullptr, GetTransientPackage(), REN_AllowPackageLinkerMismatch | REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional)
```

<a id="sym-342465"></a>

## UUAFRigVMAssetEditorData::HandleRemoveNotify

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 1327 · function

```
void UUAFRigVMAssetEditorData::HandleRemoveNotify(UObject * InAsset,const FString & InFindString,bool bFindWholeWord,ESearchCase::Type InSearchCase)
```

AST · строки 1327–1365

```
1329 Объявляет — UUAFRigVMAsset* Asset = Cast<UUAFRigVMAsset>(InAsset);
1330 Если (Asset == nullptr)
1332   Завершает вызов без значения
1335 Объявляет — UUAFRigVMAssetEditorData* EditorData = UE::UAF::UncookedOnly::FUtils::GetEditorData<UUAFRigVMAssetEditorData>(Asset);
1336 Если (EditorData == nullptr)
1338   Завершает вызов без значения
1341 Объявляет — URigVMController* Controller = EditorData->GetController();
1342 Вызывает Controller->OpenUndoBracket(LOCTEXT("RemoveNotifyEvents", "Remove Notify Events").ToString())
1344 Перебор — for(TObjectPtr<URigVMGraph> Model : EditorData->RigVMClient.GetModels())
1346   Перебор — for(URigVMNode* Node : Model->GetNodes())
1348     Если (URigVMUnitNode* UnitNode = Cast<URigVMUnitNode>(Node))
1350       Если (UnitNode->GetScriptStruct()->IsChildOf(FRigVMFunction_UserDefinedEvent::StaticStruct()))
1352         Объявляет — URigVMPin* Pin = UnitNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigVMFunction_UserDefinedEvent, EventName));
1353         Объявляет — FString EventNameString = Pin->GetDefaultValue();
1354         Если ( (bFindWholeWord && EventNameString.Equals(InFindString, InSearchCase)) || (!bFindWholeWord && EventNameString.Contains(InFindString, InSearchCase)))
1357           Вызывает Controller->RemoveNode(Node, true, true)
1364 Вызывает Controller->CloseUndoBracket()
```

<a id="sym-342466"></a>

## UUAFRigVMAssetEditorData::HandleReplaceNotify

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 1367 · function

```
void UUAFRigVMAssetEditorData::HandleReplaceNotify(UObject * InAsset,const FString & InFindString,const FString & InReplaceString,bool bFindWholeWord,ESearchCase::Type InSearchCase)
```

AST · строки 1367–1406

```
1369 Объявляет — UUAFRigVMAsset* Asset = Cast<UUAFRigVMAsset>(InAsset);
1370 Если (Asset == nullptr)
1372   Завершает вызов без значения
1375 Объявляет — UUAFRigVMAssetEditorData* EditorData = UE::UAF::UncookedOnly::FUtils::GetEditorData<UUAFRigVMAssetEditorData>(Asset);
1376 Если (EditorData == nullptr)
1378   Завершает вызов без значения
1381 Объявляет — URigVMController* Controller = EditorData->GetController();
1382 Вызывает Controller->OpenUndoBracket(LOCTEXT("ReplaceNotifyEvents", "Replace Notify Events").ToString())
1384 Перебор — for(TObjectPtr<URigVMGraph> Model : EditorData->RigVMClient.GetModels())
1386   Перебор — for(URigVMNode* Node : Model->GetNodes())
1388     Если (URigVMUnitNode* UnitNode = Cast<URigVMUnitNode>(Node))
1390       Если (UnitNode->GetScriptStruct()->IsChildOf(FRigVMFunction_UserDefinedEvent::StaticStruct()))
1392         Объявляет — URigVMPin* Pin = UnitNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigVMFunction_UserDefinedEvent, EventName));
1393         Объявляет — FString EventNameString = Pin->GetDefaultValue();
1394         Если ( (bFindWholeWord && EventNameString.Equals(InFindString, InSearchCase)) || (!bFindWholeWord && EventNameString.Contains(InFindString, InSearchCase)))
1397           Объявляет — const FString NewName = EventNameString.Replace(*InFindString, *InReplaceString, InSearchCase);
1398           Вызывает Controller->SetPinDefaultValue(Pin->GetPinPath(), NewName, true, true, false, true)
1405 Вызывает Controller->CloseUndoBracket()
```

<a id="sym-342467"></a>

## UUAFRigVMAssetEditorData::IsDirtyForRecompilation

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 1408 · function

```
bool UUAFRigVMAssetEditorData::IsDirtyForRecompilation() const
```

AST · строки 1408–1431

```
1410 Если (bVMRecompilationRequired)
1412   Возвращает true
1415 Объявляет — bool bDependencyDirty = false;
1416 Вызывает ForEachEntryOfType<UUAFSharedVariablesEntry>([&bDependencyDirty](UUAFSharedVariablesEntry* InEntry) { if(InEntry->Asset) { UUAFRigVMAssetEditorData* EditorData = UE::UAF::UncookedOnly::FUtils::GetEditorData<UUAFRigVMAssetEditorData>(InEntry->Asset.Get()); if(EditorData->IsDirtyForRecompilation()) { bDependencyDirty = true; return false; } } return true; })
1430 Возвращает bDependencyDirty
```

<a id="sym-342468"></a>

## UUAFRigVMAssetEditorData::IsDirtyForRecompilation::__anon340532b30c02

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 1417 · function

```
UUAFRigVMAssetEditorData::IsDirtyForRecompilation::__anon340532b30c02(UUAFSharedVariablesEntry* InEntry)
```

Лямбда AST · строки 1417–1428

```
1416 Захват лямбды — [&bDependencyDirty]
1418 Если (InEntry->Asset)
1420   Объявляет — UUAFRigVMAssetEditorData* EditorData = UE::UAF::UncookedOnly::FUtils::GetEditorData<UUAFRigVMAssetEditorData>(InEntry->Asset.Get());
1421   Если (EditorData->IsDirtyForRecompilation())
1423     Записывает в bDependencyDirty значение true
1424     Возвращает false
1427 Возвращает true
```

<a id="sym-342469"></a>

## UUAFRigVMAssetEditorData::RecompileVMIfRequired

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 1433 · function

```
void UUAFRigVMAssetEditorData::RecompileVMIfRequired()
```

AST · строки 1433–1439

```
1435 Если (bVMRecompilationRequired)
1437   Вызывает RecompileVM()
```

<a id="sym-342470"></a>

## UUAFRigVMAssetEditorData::RequestAutoVMRecompilation

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 1441 · function

```
void UUAFRigVMAssetEditorData::RequestAutoVMRecompilation()
```

AST · строки 1441–1448

```
1443 Вызывает SetVMRecompilationRequired(true)
1444 Если (bAutoRecompileVM && VMRecompilationBracket == 0)
1446   Вызывает RecompileVMIfRequired()
```

<a id="sym-342471"></a>

## UUAFRigVMAssetEditorData::SetVMRecompilationRequired

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 1450 · function

```
void UUAFRigVMAssetEditorData::SetVMRecompilationRequired(bool bInIsRequired)
```

AST · строки 1450–1457

```
1452 Если (bInIsRequired != bVMRecompilationRequired)
1454   Записывает в bVMRecompilationRequired значение bInIsRequired
1455   Вызывает RecompileRequiredChangedEvent.Broadcast()
```

<a id="sym-342472"></a>

## UUAFRigVMAssetEditorData::SetAutoVMRecompile

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 1459 · function

```
void UUAFRigVMAssetEditorData::SetAutoVMRecompile(bool bAutoRecompile)
```

AST · строки 1459–1466

```
1461 Если (bAutoRecompileVM != bAutoRecompile)
1463   Записывает в bAutoRecompileVM значение bAutoRecompile
1464   Вызывает MarkPackageDirty()
```

<a id="sym-342473"></a>

## UUAFRigVMAssetEditorData::GetAutoVMRecompile

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 1468 · function

```
bool UUAFRigVMAssetEditorData::GetAutoVMRecompile() const
```

AST · строки 1468–1471

```
1470 Возвращает bAutoRecompileVM
```

<a id="sym-342474"></a>

## UUAFRigVMAssetEditorData::IncrementVMRecompileBracket

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 1473 · function

```
void UUAFRigVMAssetEditorData::IncrementVMRecompileBracket()
```

AST · строки 1473–1476

```
1475 Операция — VMRecompilationBracket++
```

<a id="sym-342475"></a>

## UUAFRigVMAssetEditorData::DecrementVMRecompileBracket

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 1478 · function

```
void UUAFRigVMAssetEditorData::DecrementVMRecompileBracket()
```

AST · строки 1478–1500

```
1480 Если (VMRecompilationBracket == 1)
1484   Если ((bAutoRecompileVM && bVMRecompilationRequired) || bVMRecompilationRequested)
1486     Вызывает RecompileVM()
1489   Записывает в VMRecompilationBracket значение 0
1491   Если (InteractionBracketFinished.IsBound())
1493     Вызывает InteractionBracketFinished.Broadcast(this)
1496 Иначе
1496   Если (VMRecompilationBracket > 0)
1498     Операция — VMRecompilationBracket--
```

<a id="sym-342476"></a>

## UUAFRigVMAssetEditorData::HandleModifiedEvent

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 1502 · function

```
void UUAFRigVMAssetEditorData::HandleModifiedEvent(ERigVMGraphNotifType InNotifType,URigVMGraph * InGraph,UObject * InSubject)
```

AST · строки 1502–1641

```
1505 Если (bIsCompiling)
1507   Завершает вызов без значения
1510 Объявляет — bool bNotifForOthersPending = true;
1512 Если (!bSuspendModelNotificationsForSelf)
1514   Выбор ветви — switch(InNotifType)
1516     Ветка ERigVMGraphNotifType::InteractionBracketOpened
1518       Вызывает IncrementVMRecompileBracket()
1519       Выходит из ближайшего цикла или switch — break;
1521     Ветка ERigVMGraphNotifType::InteractionBracketClosed
1522     Ветка ERigVMGraphNotifType::InteractionBracketCanceled
1524       Вызывает DecrementVMRecompileBracket()
1525       Выходит из ближайшего цикла или switch — break;
1527     Ветка ERigVMGraphNotifType::NodeAdded
1529       Если (URigVMCollapseNode* CollapseNode = Cast<URigVMCollapseNode>(InSubject))
1531         Вызывает CreateEdGraphForCollapseNode(CollapseNode, false)
1532         Выходит из ближайшего цикла или switch — break;
1534       Вызывает RequestAutoVMRecompilation()
1535       Выходит из ближайшего цикла или switch — break;
1537     Ветка ERigVMGraphNotifType::NodeRemoved
1539       Если (URigVMCollapseNode* CollapseNode = Cast<URigVMCollapseNode>(InSubject))
1541         Записывает в bNotifForOthersPending значение !RemoveEdGraphForCollapseNode(CollapseNode, true)
1542         Выходит из ближайшего цикла или switch — break;
1544       Вызывает RequestAutoVMRecompilation()
1545       Выходит из ближайшего цикла или switch — break;
1547     Ветка ERigVMGraphNotifType::NodeRenamed
1549       Если (URigVMCollapseNode* CollapseNode = Cast<URigVMCollapseNode>(InSubject))
1551         Объявляет — FString NewNodePath = CollapseNode->GetNodePath(true /* recursive */);
1552         Объявляет — FString Left, Right = NewNodePath;
1553         Вызывает URigVMNode::SplitNodePathAtEnd(NewNodePath, Left, Right)
1554         Объявляет — FString OldNodePath = CollapseNode->GetPreviousFName().ToString();
1555         Если (!Left.IsEmpty())
1557           Записывает в OldNodePath значение URigVMNode::JoinNodePath(Left, OldNodePath)
1560         Вызывает HandleRigVMGraphRenamed(GetRigVMClient(), OldNodePath, NewNodePath)
1562         Если (UEdGraph* ContainedEdGraph = Cast<UEdGraph>(GetEditorObjectForRigVMGraph(CollapseNode->GetContainedGraph())))
1564           Объявляет — UObject* Outer = FindEntryForRigVMGraph(CollapseNode->GetRootGraph());
1565           Если (Outer == nullptr)
1567             Записывает в Outer значение this
1570           Объявляет — const FName SubGraphName = RigVMClient.GetUniqueName(Outer, *CollapseNode->GetEditorSubGraphName());
1571           Вызывает ContainedEdGraph->Rename(*SubGraphName.ToString(), nullptr)
1574       Выходит из ближайшего цикла или switch — break;
1576     Ветка ERigVMGraphNotifType::LinkAdded
1577     Ветка ERigVMGraphNotifType::LinkRemoved
1578     Ветка ERigVMGraphNotifType::PinArraySizeChanged
1579     Ветка ERigVMGraphNotifType::PinDirectionChanged
1581       Вызывает RequestAutoVMRecompilation()
1582       Выходит из ближайшего цикла или switch — break;
1585     Ветка ERigVMGraphNotifType::PinDefaultValueChanged
1587       Если (InGraph->GetRuntimeAST().IsValid())
1589         Объявляет — URigVMPin* RootPin = CastChecked<URigVMPin>(InSubject)->GetRootPin();
1590         Объявляет — FRigVMASTProxy RootPinProxy = FRigVMASTProxy::MakeFromUObject(RootPin);
1591         Объявляет — const FRigVMExprAST* Expression = InGraph->GetRuntimeAST()->GetExprForSubject(RootPinProxy);
1592         Если (Expression == nullptr)
1594           Вызывает InGraph->ClearAST()
1596         Иначе
1596           Если (Expression->NumParents() > 1)
1598             Вызывает InGraph->ClearAST()
1602       Вызывает RequestAutoVMRecompilation()
1603       Выходит из ближайшего цикла или switch — break;
1605     Ветка ERigVMGraphNotifType::PinAdded
1608       Вызывает RefreshFunctionImplementationGraphs()
1610       Если (URigVMPin* Pin = Cast<URigVMPin>(InSubject))
1612         Если (Pin->IsTraitPin())
1614           Вызывает RequestAutoVMRecompilation()
1617       Выходит из ближайшего цикла или switch — break;
1619     Ветка ERigVMGraphNotifType::PinRemoved
1621       Вызывает RequestAutoVMRecompilation()
1622       Выходит из ближайшего цикла или switch — break;
1624     Ветка ERigVMGraphNotifType::PinCategoryChanged
1625     Ветка ERigVMGraphNotifType::PinCategoriesChanged
1627       Вызывает RequestAutoVMRecompilation()
1628       Выходит из ближайшего цикла или switch — break;
1634 Если (bNotifForOthersPending && !RigVMClient.bSuspendModelNotificationsForOthers)
1636   Если (RigVMGraphModifiedEvent.IsBound())
1638     Вызывает RigVMGraphModifiedEvent.Broadcast(InNotifType, InGraph, InSubject)
```

<a id="sym-342477"></a>

## UUAFRigVMAssetEditorData::GetAssetUserDataClass

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 1643 · function

```
TSubclassOf<UAssetUserData> UUAFRigVMAssetEditorData::GetAssetUserDataClass() const
```

Возвращает результат UAnimNextAssetWorkspaceAssetUserData::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1643–1646

```
1645 Возвращает UAnimNextAssetWorkspaceAssetUserData::StaticClass()
```

<a id="sym-342478"></a>

## UUAFRigVMAssetEditorData::GetAllEdGraphs

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 1648 · function

```
TArray<UEdGraph * > UUAFRigVMAssetEditorData::GetAllEdGraphs() const
```

AST · строки 1648–1667

```
1650 Объявляет — TArray<UEdGraph*> Graphs;
1651 Перебор — for(UUAFRigVMAssetEntry* Entry : Entries)
1653   Если (IUAFRigVMGraphInterface* GraphInterface = Cast<IUAFRigVMGraphInterface>(Entry))
1655     Объявляет — UEdGraph* EdGraph = GraphInterface->GetEdGraph();
1656     Вызывает Graphs.Add(EdGraph)
1657     Вызывает EdGraph->GetAllChildrenGraphs(Graphs)
1660 Перебор — for (URigVMEdGraph* RigVMEdGraph : FunctionEdGraphs)
1662   Вызывает Graphs.Add(RigVMEdGraph)
1663   Вызывает RigVMEdGraph->GetAllChildrenGraphs(Graphs)
1666 Возвращает Graphs
```

<a id="sym-342479"></a>

## UUAFRigVMAssetLibrary::FindEntry

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 1669 · function

```
UUAFRigVMAssetEntry * UUAFRigVMAssetLibrary::FindEntry(UUAFRigVMAsset * InAsset,FName InName)
```

AST · строки 1669–1672

```
1671 Возвращает UE::UAF::UncookedOnly::FUtils::GetEditorData(InAsset)->FindEntry(InName)
```

<a id="sym-342480"></a>

## UUAFRigVMAssetEditorData::FindEntry

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 1674 · function

```
UUAFRigVMAssetEntry * UUAFRigVMAssetEditorData::FindEntry(FName InName) const
```

AST · строки 1674–1693

```
1676 Если (InName == NAME_None)
1678   Вызывает ReportError(TEXT("UUAFRigVMAssetEditorData::FindEntry: Invalid name supplied."))
1679   Возвращает nullptr
1682 Объявляет — const TObjectPtr<UUAFRigVMAssetEntry>* FoundEntry = Entries.FindByPredicate([InName](const UUAFRigVMAssetEntry* InEntry) { if (!InEntry) { return false; } return InEntry->GetEntryName() == InName; });
1692 Возвращает FoundEntry != nullptr ? *FoundEntry : nullptr
```

<a id="sym-342481"></a>

## UUAFRigVMAssetEditorData::FindEntry::__anon340532b30d02

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 1683 · function

```
UUAFRigVMAssetEditorData::FindEntry::__anon340532b30d02(const UUAFRigVMAssetEntry* InEntry)
```

Лямбда AST · строки 1683–1690

```
1682 Захват лямбды — [InName]
1684 Если (!InEntry)
1686   Возвращает false
1689 Возвращает InEntry->GetEntryName() == InName
```

<a id="sym-342482"></a>

## UUAFRigVMAssetEditorData::AddCategory

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 1695 · function

```
bool UUAFRigVMAssetEditorData::AddCategory(const FString & CategoryName,bool bInSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 1695–1726

```
1697 Если (CategoryName.IsEmpty())
1699   Вызывает ReportError(*FString::Printf(TEXT("UUAFRigVMAssetEditorData::AddCategory: Invalid empty category name provided.")))
1700   Возвращает false
1703 Объявляет — const int32 CategoryIndex = VariableAndFunctionCategories.IndexOfByKey(CategoryName);
1704 Если (CategoryIndex != INDEX_NONE)
1706   Вызывает ReportError(*FString::Printf(TEXT("UUAFRigVMAssetEditorData::AddCategory: Already contains category with name %s."), *CategoryName))
1707   Возвращает false
1710 Если (bInSetupUndoRedo)
1712   Вызывает Modify()
1715 Вызывает VariableAndFunctionCategories.Add(CategoryName)
1716 Вызывает BroadcastModified(EAnimNextEditorDataNotifType::CategoryAdded, this)
1718 Если (bPrintPythonCommand)
1720   Вызывает RigVMPythonUtils::Print(GetName(), FString::Printf(TEXT("asset.add_category('%s')"), *CategoryName))
1725 Возвращает true
```

<a id="sym-342483"></a>

## UUAFRigVMAssetEditorData::RenameCategory

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 1728 · function

```
bool UUAFRigVMAssetEditorData::RenameCategory(const FString & OldName,const FString & NewName,bool bInSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 1728–1766

```
1730 Объявляет — const int32 CategoryIndex = VariableAndFunctionCategories.IndexOfByKey(OldName);
1731 Если (CategoryIndex == INDEX_NONE)
1733   Вызывает ReportError(*FString::Printf(TEXT("UUAFRigVMAssetEditorDataUUAFRigVMAssetEditorData::RenameCategory: Invalid existing category name provided (not found).")))
1734   Возвращает false
1737 Если (bInSetupUndoRedo)
1739   Вызывает Modify()
1742 Записывает в VariableAndFunctionCategories[CategoryIndex] значение NewName
1744 Перебор — for(UUAFRigVMAssetEntry* Entry : Entries)
1746   Если (UAnimNextVariableEntry* VariableEntry = Cast<UAnimNextVariableEntry>(Entry))
1748     Если (VariableEntry->GetVariableCategory() == OldName)
1750       Вызывает VariableEntry->SetVariableCategory(NewName, bInSetupUndoRedo)
1755 Вызывает BroadcastModified(EAnimNextEditorDataNotifType::CategoryChanged, this)
1757 Если (bPrintPythonCommand)
1759   Вызывает RigVMPythonUtils::Print(GetName(), FString::Printf(TEXT("asset.rename_category('%s', '%s')"), *OldName, *NewName))
1765 Возвращает true
```

<a id="sym-342484"></a>

## UUAFRigVMAssetEditorData::RemoveCategory

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 1768 · function

```
bool UUAFRigVMAssetEditorData::RemoveCategory(const FString CategoryName,bool bInSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 1768–1799

```
1770 Если (CategoryName.IsEmpty())
1772   Вызывает ReportError(*FString::Printf(TEXT("UUAFRigVMAssetEditorData::RemoveCategory: Invalid empty category name provided.")))
1773   Возвращает false
1776 Объявляет — const int32 CategoryIndex = VariableAndFunctionCategories.IndexOfByKey(CategoryName);
1777 Если (CategoryIndex == INDEX_NONE)
1779   Вызывает ReportError(*FString::Printf(TEXT("UUAFRigVMAssetEditorData::RemoveCategory: Could not find category with name %s."), *CategoryName))
1780   Возвращает false
1783 Если (bInSetupUndoRedo)
1785   Вызывает Modify()
1788 Вызывает VariableAndFunctionCategories.Remove(CategoryName)
1789 Вызывает BroadcastModified(EAnimNextEditorDataNotifType::CategoryRemoved, this)
1791 Если (bPrintPythonCommand)
1793   Вызывает RigVMPythonUtils::Print(GetName(), FString::Printf(TEXT("asset.remove_category('%s')"), *CategoryName))
1798 Возвращает true
```

<a id="sym-342485"></a>

## UUAFRigVMAssetEditorData::ReorderCategory

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 1801 · function

```
void UUAFRigVMAssetEditorData::ReorderCategory(const FString & CategoryName,const FString & BeforeCategoryName,bool bInSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 1801–1844

```
1803 Объявляет — const int32 CategoryIndex = VariableAndFunctionCategories.IndexOfByKey(CategoryName);
1804 Если (CategoryIndex == INDEX_NONE)
1806   Завершает вызов без значения
1809 Объявляет — const int32 BeforeCategoryIndex = VariableAndFunctionCategories.IndexOfByKey(BeforeCategoryName);
1810 Если (BeforeCategoryIndex == INDEX_NONE)
1812   Завершает вызов без значения
1815 Если (BeforeCategoryIndex == CategoryIndex)
1817   Завершает вызов без значения
1820 Если (bInSetupUndoRedo)
1822   Вызывает Modify()
1825 Вызывает VariableAndFunctionCategories.RemoveAt(CategoryIndex)
1827 Объявляет — int32 NewCategoryIndex = 0;
1830 Если (CategoryIndex > BeforeCategoryIndex)
1833   Записывает в NewCategoryIndex значение FMath::Max(BeforeCategoryIndex, 0)
1835 Иначе
1838   Записывает в NewCategoryIndex значение FMath::Max(BeforeCategoryIndex - 1, 0)
1841 Вызывает VariableAndFunctionCategories.Insert(CategoryName, NewCategoryIndex)
1843 Вызывает BroadcastModified(EAnimNextEditorDataNotifType::CategoryChanged, this)
```

<a id="sym-342486"></a>

## UUAFRigVMAssetEditorData::ReorderVariable

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 1846 · function

```
void UUAFRigVMAssetEditorData::ReorderVariable(UAnimNextVariableEntry * VariableEntry,const UAnimNextVariableEntry * BeforeVariableEntry,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 1846–1889

```
1848 Объявляет — const int32 VariableEntryIndex = Entries.IndexOfByKey(VariableEntry);
1849 Если (VariableEntryIndex == INDEX_NONE)
1851   Завершает вызов без значения
1854 Объявляет — const int32 BeforeVariableEntryIndex = Entries.IndexOfByKey(BeforeVariableEntry);
1855 Если (BeforeVariableEntryIndex == INDEX_NONE)
1857   Завершает вызов без значения
1860 Если (BeforeVariableEntryIndex == VariableEntryIndex)
1862   Завершает вызов без значения
1865 Если (bSetupUndoRedo)
1867   Вызывает Modify()
1870 Вызывает RemoveEntryInternal(VariableEntry)
1872 Объявляет — int32 NewVariableEntryIndex = 0;
1875 Если (VariableEntryIndex > BeforeVariableEntryIndex)
1878   Записывает в NewVariableEntryIndex значение FMath::Max(BeforeVariableEntryIndex, 0)
1880 Иначе
1883   Записывает в NewVariableEntryIndex значение FMath::Max(BeforeVariableEntryIndex - 1, 0)
1886 Вызывает InsertEntryInternal(VariableEntry, NewVariableEntryIndex)
1888 Вызывает BroadcastModified(EAnimNextEditorDataNotifType::EntryAdded, VariableEntry)
```

<a id="sym-342487"></a>

## UUAFRigVMAssetLibrary::RemoveEntry

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 1891 · function

```
bool UUAFRigVMAssetLibrary::RemoveEntry(UUAFRigVMAsset * InAsset,UUAFRigVMAssetEntry * InEntry,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 1891–1894

```
1893 Возвращает UE::UAF::UncookedOnly::FUtils::GetEditorData(InAsset)->RemoveEntry(InEntry, bSetupUndoRedo, bPrintPythonCommand)
```

<a id="sym-342488"></a>

## UUAFRigVMAssetEditorData::RemoveEntry

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 1896 · function

```
bool UUAFRigVMAssetEditorData::RemoveEntry(UUAFRigVMAssetEntry * InEntry,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 1896–1951

```
1898 Если (InEntry == nullptr)
1900   Вызывает ReportError(TEXT("UUAFRigVMAssetEditorData::RemoveEntry: Invalid entry supplied."))
1901   Возвращает false
1904 Объявляет — TObjectPtr<UUAFRigVMAssetEntry>* EntryToRemovePtr = Entries.FindByKey(InEntry);
1905 Если (EntryToRemovePtr == nullptr)
1907   Вызывает ReportError(TEXT("UUAFRigVMAssetEditorData::RemoveEntry: Asset does not contain the supplied entry."))
1908   Возвращает false
1911 Если (bSetupUndoRedo)
1913   Вызывает Modify()
1917 Объявляет — UUAFRigVMAssetEntry* EntryToRemove = *EntryToRemovePtr;
1919 Объявляет — bool bResult = true;
1920 Если (const IUAFRigVMGraphInterface* GraphInterface = Cast<IUAFRigVMGraphInterface>(EntryToRemove))
1923   Если (URigVMGraph* RigVMGraph = GraphInterface->GetRigVMGraph())
1925     Объявляет — TGuardValue<bool> EnablePythonPrint(bSuspendPythonMessagesForRigVMClient, !bPrintPythonCommand);
1926     Объявляет — TGuardValue<bool> DisableAutoCompile(bAutoRecompileVM, false);
1927     Записывает в bResult значение RigVMClient.RemoveModel(RigVMGraph->GetNodePath(), bSetupUndoRedo)
1931 Если (bSetupUndoRedo)
1933   Вызывает EntryToRemove->Modify()
1935 Вызывает RemoveEntryInternal(EntryToRemove)
1936 Вызывает RefreshExternalModels()
1939 Вызывает EntryToRemove->MarkAsGarbage()
1941 Вызывает BroadcastModified(EAnimNextEditorDataNotifType::EntryRemoved, this)
1943 Если (bPrintPythonCommand)
1945   Вызывает RigVMPythonUtils::Print(GetName(), FString::Printf(TEXT("asset.remove_entry(asset.find_entry('%s'))"), *InEntry->GetEntryName().ToString()))
1950 Возвращает bResult
```

<a id="sym-342489"></a>

## UUAFRigVMAssetLibrary::RemoveEntries

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 1953 · function

```
bool UUAFRigVMAssetLibrary::RemoveEntries(UUAFRigVMAsset * InAsset,const TArray<UUAFRigVMAssetEntry * > & InEntries,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 1953–1956

```
1955 Возвращает UE::UAF::UncookedOnly::FUtils::GetEditorData(InAsset)->RemoveEntries(InEntries, bSetupUndoRedo, bPrintPythonCommand)
```

<a id="sym-342490"></a>

## UUAFRigVMAssetEditorData::RemoveEntries

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 1958 · function

```
bool UUAFRigVMAssetEditorData::RemoveEntries(TConstArrayView<UUAFRigVMAssetEntry * > InEntries,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 1958–1993

```
1960 Объявляет — bool bResult = false;
1962 Объявляет — TGuardValue<bool> DisableEditorDataNotifications(bSuspendEditorDataNotifications, true);
1963 Объявляет — TGuardValue<bool> DisableAutoCompile(bAutoRecompileVM, false);
1964 Перебор — for(UUAFRigVMAssetEntry* Entry : InEntries)
1966   Обновляет bResult операцией |= с RemoveEntry(Entry, bSetupUndoRedo, false)
1970 Вызывает BroadcastModified(EAnimNextEditorDataNotifType::EntryRemoved, this)
1972 Если (bPrintPythonCommand)
1975   Объявляет — FString ArrayStr = TEXT("[");
1976   Цикл — for (int32 Index = 0; Index < InEntries.Num(); ++Index)
1978     Обновляет ArrayStr операцией += с TEXT("asset.find_entry('") + InEntries[Index]->GetEntryName().ToString() + TEXT("')")
1979     Если (Index < InEntries.Num() - 1)
1981       Обновляет ArrayStr операцией += с TEXT(", ")
1984   Обновляет ArrayStr операцией += с TEXT("]")
1987   Вызывает RigVMPythonUtils::Print(GetName(), FString::Printf(TEXT("asset.remove_entries(%s)"), *ArrayStr))
1992 Возвращает bResult
```

<a id="sym-342491"></a>

## UUAFRigVMAssetLibrary::RemoveAllEntries

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 1995 · function

```
bool UUAFRigVMAssetLibrary::RemoveAllEntries(UUAFRigVMAsset * InAsset,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 1995–1998

```
1997 Возвращает UE::UAF::UncookedOnly::FUtils::GetEditorData(InAsset)->RemoveAllEntries(bSetupUndoRedo, bPrintPythonCommand)
```

<a id="sym-342492"></a>

## UUAFRigVMAssetEditorData::RemoveAllEntries

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 2000 · function

```
bool UUAFRigVMAssetEditorData::RemoveAllEntries(bool bSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 2000–2023

```
2002 Объявляет — bool bResult = false;
2004 Объявляет — TGuardValue<bool> DisableEditorDataNotifications(bSuspendEditorDataNotifications, true);
2005 Объявляет — TGuardValue<bool> DisableAutoCompile(bAutoRecompileVM, false);
2006 Объявляет — TArray<UUAFRigVMAssetEntry*> EntriesCopy = Entries;
2007 Перебор — for(UUAFRigVMAssetEntry* Entry : EntriesCopy)
2009   Обновляет bResult операцией |= с RemoveEntry(Entry, bSetupUndoRedo, false)
2013 Вызывает BroadcastModified(EAnimNextEditorDataNotifType::EntryRemoved, this)
2016 Если (bPrintPythonCommand)
2018   Вызывает RigVMPythonUtils::Print(GetName(), FString::Printf(TEXT("asset.remove_all_entries()")))
2022 Возвращает bResult
```

<a id="sym-342493"></a>

## UUAFRigVMAssetEditorData::GetFunctionHeaderContext

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 2025 · function

```
FAnimNextGetFunctionHeaderCompileContext UUAFRigVMAssetEditorData::GetFunctionHeaderContext(const FRigVMCompileSettings & InSettings,FAnimNextRigVMAssetCompileContext & InCompileContext) const
```

AST · строки 2025–2033

```
2028 Вызывает ensureMsgf(this == InCompileContext.OwningAssetEditorData, TEXT("Crossing RigVM asset with a different asset's compile context. Expect incorrect memory layout / variable generation"))
2030 Объявляет — FAnimNextGetFunctionHeaderCompileContext GetFunctionHeaderCompileContext(InCompileContext);
2031 Вызывает BuildFunctionHeadersContext(InSettings, GetFunctionHeaderCompileContext)
2032 Возвращает GetFunctionHeaderCompileContext
```

<a id="sym-342494"></a>

## UUAFRigVMAssetEditorData::GetVariableCompileContext

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 2035 · function

```
FAnimNextGetVariableCompileContext UUAFRigVMAssetEditorData::GetVariableCompileContext(const FRigVMCompileSettings & InSettings,FAnimNextRigVMAssetCompileContext & InCompileContext) const
```

AST · строки 2035–2050

```
2038 Вызывает ensureMsgf(this == InCompileContext.OwningAssetEditorData, TEXT("Crossing RigVM asset with a different asset's compile context. Expect incorrect memory layout / variable generation"))
2041 Объявляет — FAnimNextGetFunctionHeaderCompileContext GetFunctionHeaderCompileContext(InCompileContext);
2042 Вызывает BuildFunctionHeadersContext(InSettings, GetFunctionHeaderCompileContext)
2045 Вызывает BuildFunctionWrapperEventVariables(InCompileContext)
2047 Объявляет — FAnimNextGetVariableCompileContext GetVariableCompileContext(InCompileContext);
2048 Вызывает BuildProgrammaticVariablesContext(InSettings, GetVariableCompileContext)
2049 Возвращает GetVariableCompileContext
```

<a id="sym-342495"></a>

## UUAFRigVMAssetEditorData::CreateNewSubEntry

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 2052 · function

```
UObject * UUAFRigVMAssetEditorData::CreateNewSubEntry(UUAFRigVMAssetEditorData * InEditorData,TSubclassOf<UObject> InClass)
```

AST · строки 2052–2060

```
2054 Объявляет — UObject* NewEntry = NewObject<UObject>(InEditorData, InClass.Get(), NAME_None, RF_Transactional);
2056 Объявляет — UUAFRigVMAsset* Asset = UE::UAF::UncookedOnly::FUtils::GetAsset(InEditorData);
2057 Вызывает check(Asset)
2059 Возвращает NewEntry
```

<a id="sym-342496"></a>

## UUAFRigVMAssetEditorData::FindEntryForRigVMGraph

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 2062 · function

```
UUAFRigVMAssetEntry * UUAFRigVMAssetEditorData::FindEntryForRigVMGraph(const URigVMGraph * InRigVMGraph) const
```

AST · строки 2062–2079

```
2064 Перебор — for(UUAFRigVMAssetEntry* Entry : Entries)
2066   Если (IUAFRigVMGraphInterface* GraphInterface = Cast<IUAFRigVMGraphInterface>(Entry))
2068     Если (const URigVMGraph* RigVMGraph = GraphInterface->GetRigVMGraph())
2070       Если (RigVMGraph == InRigVMGraph)
2072         Возвращает Entry
2078 Возвращает nullptr
```

<a id="sym-342497"></a>

## UUAFRigVMAssetEditorData::FindEntryForRigVMEdGraph

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 2081 · function

```
UUAFRigVMAssetEntry * UUAFRigVMAssetEditorData::FindEntryForRigVMEdGraph(const URigVMEdGraph * InRigVMEdGraph) const
```

AST · строки 2081–2095

```
2083 Перебор — for (UUAFRigVMAssetEntry* Entry : Entries)
2085   Если (IUAFRigVMGraphInterface* GraphInterface = Cast<IUAFRigVMGraphInterface>(Entry))
2087     Если (GraphInterface->GetEdGraph() == InRigVMEdGraph)
2089       Возвращает Entry
2094 Возвращает nullptr
```

<a id="sym-342498"></a>

## UUAFRigVMAssetEditorData::CreateEdGraphForCollapseNode

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 2097 · function

```
void UUAFRigVMAssetEditorData::CreateEdGraphForCollapseNode(URigVMCollapseNode * InNode,bool bForce)
```

AST · строки 2097–2198

```
2099 Вызывает check(InNode)
2100 Объявляет — URigVMGraph* CollapseNodeGraph = InNode->GetGraph();
2101 Вызывает check(CollapseNodeGraph)
2103 Если (bForce)
2105   Вызывает RemoveEdGraphForCollapseNode(InNode, false)
2109 Если (InNode->GetGraph()->IsA<URigVMFunctionLibrary>())
2111   Если (URigVMGraph* ContainedGraph = InNode->GetContainedGraph())
2113     Объявляет — bool bFunctionGraphExists = false;
2114     Перебор — for (UEdGraph* FunctionGraph : FunctionEdGraphs)
2116       Если (URigVMEdGraph* RigFunctionGraph = Cast<URigVMEdGraph>(FunctionGraph))
2118         Если (RigFunctionGraph->ModelNodePath == ContainedGraph->GetNodePath())
2120           Записывает в bFunctionGraphExists значение true
2121           Выходит из ближайшего цикла или switch — break;
2126     Если (!bFunctionGraphExists)
2128       Объявляет — const FName SubGraphName = RigVMClient.GetUniqueName(this, *InNode->GetName());
2130       Объявляет — UAnimNextEdGraph* RigFunctionGraph = NewObject<UAnimNextEdGraph>(this, SubGraphName, RF_Transactional);
2131       Записывает в RigFunctionGraph->Schema значение UAnimNextEdGraphSchema::StaticClass()
2132       Записывает в RigFunctionGraph->bAllowRenaming значение true
2133       Записывает в RigFunctionGraph->bEditable значение true
2134       Записывает в RigFunctionGraph->bAllowDeletion значение true
2135       Записывает в RigFunctionGraph->ModelNodePath значение ContainedGraph->GetNodePath()
2136       Записывает в RigFunctionGraph->bIsFunctionDefinition значение true
2138       Вызывает RigFunctionGraph->Initialize(this)
2140       Вызывает FunctionEdGraphs.Add(RigFunctionGraph)
2142       Вызывает RigVMClient.GetOrCreateController(ContainedGraph)->ResendAllNotifications()
2147 Иначе
2147   Если (URigVMEdGraph* RigEdGraph = Cast<URigVMEdGraph>(GetEditorObjectForRigVMGraph(InNode->GetGraph())))
2149     Если (URigVMGraph* ContainedGraph = InNode->GetContainedGraph())
2151       Объявляет — bool bSubGraphExists = false;
2153       Объявляет — const FString ContainedGraphNodePath = ContainedGraph->GetNodePath();
2154       Перебор — for (UEdGraph* SubGraph : RigEdGraph->SubGraphs)
2156         Если (UAnimNextEdGraph* SubRigGraph = Cast<UAnimNextEdGraph>(SubGraph))
2158           Если (SubRigGraph->ModelNodePath == ContainedGraphNodePath)
2160             Записывает в bSubGraphExists значение true
2161             Выходит из ближайшего цикла или switch — break;
2166       Если (!bSubGraphExists)
2168         Объявляет — bool bEditable = true;
2169         Если (InNode->IsA<URigVMAggregateNode>())
2171           Записывает в bEditable значение false
2174         Объявляет — UObject* Outer = FindEntryForRigVMGraph(CollapseNodeGraph->GetRootGraph());
2175         Если (Outer == nullptr)
2177           Записывает в Outer значение this
2180         Объявляет — const FName SubGraphName = RigVMClient.GetUniqueName(Outer, *InNode->GetEditorSubGraphName());
2182         Объявляет — UAnimNextEdGraph* SubRigGraph = NewObject<UAnimNextEdGraph>(Outer, SubGraphName, RF_Transactional);
2183         Записывает в SubRigGraph->Schema значение UAnimNextEdGraphSchema::StaticClass()
2184         Записывает в SubRigGraph->bAllowRenaming значение 1
2185         Записывает в SubRigGraph->bEditable значение bEditable
2186         Записывает в SubRigGraph->bAllowDeletion значение 1
2187         Записывает в SubRigGraph->ModelNodePath значение ContainedGraphNodePath
2188         Записывает в SubRigGraph->bIsFunctionDefinition значение false
2190         Вызывает RigEdGraph->SubGraphs.Add(SubRigGraph)
2192         Вызывает SubRigGraph->Initialize(this)
2194         Вызывает GetOrCreateController(ContainedGraph)->ResendAllNotifications()
```

<a id="sym-342499"></a>

## UUAFRigVMAssetEditorData::RemoveEdGraphForCollapseNode

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 2200 · function

```
bool UUAFRigVMAssetEditorData::RemoveEdGraphForCollapseNode(URigVMCollapseNode * InNode,bool bNotify)
```

AST · строки 2200–2264

```
2202 Вызывает check(InNode)
2204 Если (InNode->GetGraph()->IsA<URigVMFunctionLibrary>())
2206   Если (URigVMGraph* ContainedGraph = InNode->GetContainedGraph())
2208     Перебор — for (UEdGraph* FunctionGraph : FunctionEdGraphs)
2210       Если (URigVMEdGraph* RigFunctionGraph = Cast<URigVMEdGraph>(FunctionGraph))
2212         Если (RigFunctionGraph->ModelNodePath == ContainedGraph->GetNodePath())
2214           Если (URigVMController* SubController = GetController(ContainedGraph))
2216             Вызывает SubController->OnModified().RemoveAll(RigFunctionGraph)
2219           Если (RigVMGraphModifiedEvent.IsBound() && bNotify)
2221             Вызывает RigVMGraphModifiedEvent.Broadcast(ERigVMGraphNotifType::NodeRemoved, InNode->GetGraph(), InNode)
2224           Вызывает FunctionEdGraphs.Remove(RigFunctionGraph)
2225           Вызывает RigFunctionGraph->Rename(nullptr, GetTransientPackage(), REN_AllowPackageLinkerMismatch | REN_DontCreateRedirectors)
2226           Вызывает RigFunctionGraph->MarkAsGarbage()
2227           Возвращает bNotify
2233 Иначе
2233   Если (URigVMEdGraph* RigGraph = Cast<URigVMEdGraph>(GetEditorObjectForRigVMGraph(InNode->GetGraph())))
2235     Если (URigVMGraph* ContainedGraph = InNode->GetContainedGraph())
2237       Перебор — for (UEdGraph* SubGraph : RigGraph->SubGraphs)
2239         Если (URigVMEdGraph* SubRigGraph = Cast<URigVMEdGraph>(SubGraph))
2241           Если (SubRigGraph->ModelNodePath == ContainedGraph->GetNodePath())
2243             Если (URigVMController* SubController = GetController(ContainedGraph))
2245               Вызывает SubController->OnModified().RemoveAll(SubRigGraph)
2248             Если (RigVMGraphModifiedEvent.IsBound() && bNotify)
2250               Вызывает RigVMGraphModifiedEvent.Broadcast(ERigVMGraphNotifType::NodeRemoved, InNode->GetGraph(), InNode)
2253             Вызывает RigGraph->SubGraphs.Remove(SubRigGraph)
2254             Вызывает SubRigGraph->Rename(nullptr, GetTransientPackage(), REN_AllowPackageLinkerMismatch | REN_DontCreateRedirectors)
2255             Вызывает SubRigGraph->MarkAsGarbage()
2256             Возвращает bNotify
2263 Возвращает false
```

<a id="sym-342500"></a>

## UUAFRigVMAssetEditorData::CreateEdGraph

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 2266 · function

```
UEdGraph * UUAFRigVMAssetEditorData::CreateEdGraph(URigVMGraph * InRigVMGraph,bool bForce)
```

AST · строки 2266–2332

```
2268 Вызывает check(InRigVMGraph)
2270 Если (InRigVMGraph->IsA<URigVMFunctionLibrary>())
2272   Возвращает nullptr
2275 Объявляет — const bool bIsTransient = InRigVMGraph->HasAnyFlags(RF_Transient);
2276 Объявляет — IUAFRigVMGraphInterface* Entry = Cast<IUAFRigVMGraphInterface>(FindEntryForRigVMGraph(InRigVMGraph));
2277 Если (Entry == nullptr && !bIsTransient)
2280   Вызывает check(Entries.Num() > 0)
2281   Вызывает check(Cast<IUAFRigVMGraphInterface>(Entries.Last()) != nullptr)
2282   Вызывает check(Cast<IUAFRigVMGraphInterface>(Entries.Last())->GetRigVMGraph() == nullptr)
2283   Записывает в Entry значение Cast<IUAFRigVMGraphInterface>(FindEntryForRigVMGraph(nullptr))
2286 Если (Entry == nullptr && !bIsTransient)
2288   Возвращает nullptr
2291 Если (bForce)
2293   Вызывает RemoveEdGraph(InRigVMGraph)
2296 Объявляет — UObject* Outer = nullptr;
2297 Объявляет — EObjectFlags Flags = RF_NoFlags;
2298 Если (!bIsTransient)
2300   Записывает в Outer значение CastChecked<UObject>(Entry)
2301   Записывает в Flags значение RF_Transactional
2303 Иначе
2306   Записывает в Outer значение InRigVMGraph
2307   Записывает в Flags значение RF_Transient
2310 Объявляет — const FName GraphName = Entry != nullptr ? RigVMClient.GetUniqueName(Outer, Entry->GetGraphName()) : NAME_None;
2311 Объявляет — UAnimNextEdGraph* RigFunctionGraph = NewObject<UAnimNextEdGraph>(Outer, GraphName, Flags);
2312 Записывает в RigFunctionGraph->Schema значение UAnimNextEdGraphSchema::StaticClass()
2313 Записывает в RigFunctionGraph->bAllowDeletion значение true
2314 Записывает в RigFunctionGraph->bIsFunctionDefinition значение false
2315 Записывает в RigFunctionGraph->ModelNodePath значение InRigVMGraph->GetNodePath()
2316 Вызывает RigFunctionGraph->Initialize(this)
2318 Если (!bIsTransient)
2320   Вызывает Entry->SetEdGraph(RigFunctionGraph)
2321   Если (Entry->GetRigVMGraph() == nullptr)
2323     Вызывает Entry->SetRigVMGraph(InRigVMGraph)
2325   Иначе
2327     Вызывает check(Entry->GetRigVMGraph() == InRigVMGraph)
2331 Возвращает RigFunctionGraph
```

<a id="sym-342501"></a>

## UUAFRigVMAssetEditorData::RemoveEdGraph

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 2334 · function

```
bool UUAFRigVMAssetEditorData::RemoveEdGraph(URigVMGraph * InModel)
```

AST · строки 2334–2343

```
2336 Если (IUAFRigVMGraphInterface* Entry = Cast<IUAFRigVMGraphInterface>(FindEntryForRigVMGraph(InModel)))
2338   Вызывает RigVMClient.DestroyObject(Entry->GetEdGraph())
2339   Вызывает Entry->SetEdGraph(nullptr)
2340   Возвращает true
2342 Возвращает false
```

<a id="sym-342502"></a>

## UUAFRigVMAssetLibrary::AddVariable

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 2345 · function

```
UAnimNextVariableEntry * UUAFRigVMAssetLibrary::AddVariable(UUAFRigVMAsset * InAsset,FName InName,EPropertyBagPropertyType InValueType,EPropertyBagContainerType InContainerType,const UObject * InValueTypeObject,const FString & InDefaultValue,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 2345–2349

```
2348 Возвращает UE::UAF::UncookedOnly::FUtils::GetEditorData(InAsset)->AddVariable(InName, FAnimNextParamType(InValueType, InContainerType, InValueTypeObject), InDefaultValue, bSetupUndoRedo, bPrintPythonCommand)
```

<a id="sym-342503"></a>

## UUAFRigVMAssetEditorData::AddVariable

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 2351 · function

```
UAnimNextVariableEntry * UUAFRigVMAssetEditorData::AddVariable(FName InName,FAnimNextParamType InType,const FString & InDefaultValue,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 2351–2446

```
2353 Объявляет — using namespace UE::UAF::UncookedOnly;
2355 Если (InName == NAME_None)
2357   Вызывает ReportError(TEXT("UUAFRigVMAssetEditorData::AddVariable: Invalid variable name supplied."))
2358   Возвращает nullptr
2361 Если (!GetEntryClasses().Contains(UAnimNextVariableEntry::StaticClass()) || !CanAddNewEntry(UAnimNextVariableEntry::StaticClass()))
2363   Вызывает ReportError(TEXT("UUAFRigVMAssetEditorData::AddVariable: Cannot add a variable to this asset - entry is not allowed."))
2364   Возвращает nullptr
2367 Если (!InType.IsValid())
2369   Вызывает ReportError(*FString::Printf(TEXT("UUAFRigVMAssetEditorData::AddVariable: Cannot add a variable to this asset - type (%s) is not valid."), *InType.ToString()))
2370   Возвращает nullptr
2373 Если (InType.ToRigVMTemplateArgument().IsUnknownType() || InType.ToRigVMTemplateArgument().IsWildCard())
2375   Вызывает ReportError(*FString::Printf(TEXT("UUAFRigVMAssetEditorData::AddVariable: Cannot add a variable to this asset - type (%s) is not supported by RigVM."), *InType.ToString()))
2376   Возвращает nullptr
2380 Объявляет — FName NewParameterName = InName;
2381 Объявляет — auto DuplicateNamePredicate = [&NewParameterName](const UUAFRigVMAssetEntry* InEntry) { if (!InEntry) { return false; } return InEntry->GetEntryName() == NewParameterName; };
2392 Объявляет — UUAFRigVMAsset* Asset = FUtils::GetAsset<UUAFRigVMAsset>(this);
2393 Объявляет — FCompilationScope CompileScope(LOCTEXT("ModifiedAssetsAddVariable", "Add Variable"), Asset);
2395 Объявляет — bool bAlreadyExists = Entries.ContainsByPredicate(DuplicateNamePredicate);
2396 Объявляет — int32 NameNumber = InName.GetNumber() + 1;
2397 Цикл с условием — while(bAlreadyExists)
2399   Записывает в NewParameterName значение FName(InName, NameNumber++)
2400   Записывает в bAlreadyExists значение Entries.ContainsByPredicate(DuplicateNamePredicate)
2403 Объявляет — UAnimNextVariableEntry* NewEntry = CreateNewSubEntry<UAnimNextVariableEntry>(this);
2405 Объявляет — TGuardValue<bool> DisableEditorDataNotifications(bSuspendEditorDataNotifications, true);
2406 Объявляет — TGuardValue<bool> DisableAutoCompile(bAutoRecompileVM, false);
2408 Вызывает NewEntry->SetVariableName(NewParameterName, false)
2409 Вызывает NewEntry->SetType(InType, false)
2410 Вызывает NewEntry->SetExportAccessSpecifier(EAnimNextExportAccessSpecifier::Public, false)
2411 Если (InDefaultValue.Len() > 0)
2413   Вызывает NewEntry->SetDefaultValueFromString(InDefaultValue, false)
2416 Вызывает NewEntry->Initialize(this)
2419 Если (bSetupUndoRedo)
2421   Вызывает NewEntry->Modify()
2422   Вызывает Modify()
2425 Вызывает AddEntryInternal(NewEntry)
2427 Вызывает CustomizeNewAssetEntry(NewEntry)
2429 Вызывает BroadcastModified(EAnimNextEditorDataNotifType::EntryAdded, NewEntry)
2431 Если (bPrintPythonCommand)
2433   Объявляет — const FString ValueTypeString = InType.GetValueTypeObject() ? FString::Printf(TEXT("unreal.%s.static_%s()"), *InType.GetValueTypeObject()->GetName(), InType.GetValueTypeObject()->IsA<UScriptStruct>() ? TEXT("struct") : TEXT("class")) : TEXT("None");
2436   Вызывает RigVMPythonUtils::Print(GetName(), FString::Printf(TEXT("asset.add_variable('%s', %s, %s, %s, '%s')"), *InName.ToString(), *RigVMPythonUtils::EnumValueToPythonString<EPropertyBagPropertyType>(static_cast<int64>(InType.GetValueType())), *RigVMPythonUtils::EnumValueToPythonString<EPropertyBagContainerType>(static_cast<int64>(InType.GetContainerType())), *ValueTypeString, *InDefaultValue))
2445 Возвращает NewEntry
```

<a id="sym-342504"></a>

## UUAFRigVMAssetEditorData::AddVariable::__anon340532b30e02

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 2382 · function

```
UUAFRigVMAssetEditorData::AddVariable::__anon340532b30e02(const UUAFRigVMAssetEntry* InEntry)
```

Лямбда AST · строки 2382–2389

```
2381 Захват лямбды — [&NewParameterName]
2383 Если (!InEntry)
2385   Возвращает false
2388 Возвращает InEntry->GetEntryName() == NewParameterName
```

<a id="sym-342505"></a>

## UUAFRigVMAssetLibrary::AddEventGraph

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 2448 · function

```
UAnimNextEventGraphEntry * UUAFRigVMAssetLibrary::AddEventGraph(UUAFRigVMAsset * InAsset,FName InName,UScriptStruct * InEventStruct,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 2448–2451

```
2450 Возвращает UE::UAF::UncookedOnly::FUtils::GetEditorData(InAsset)->AddEventGraph(InName, InEventStruct, bSetupUndoRedo, bPrintPythonCommand)
```

<a id="sym-342506"></a>

## UUAFRigVMAssetEditorData::AddEventGraph

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 2453 · function

```
UAnimNextEventGraphEntry * UUAFRigVMAssetEditorData::AddEventGraph(FName InName,UScriptStruct * InEventStruct,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 2453–2541

```
2455 Объявляет — using namespace UE::UAF::UncookedOnly;
2457 Если (InName == NAME_None)
2459   Вызывает ReportError(TEXT("UUAFRigVMAssetEditorData::AddEventGraph: Invalid graph name supplied."))
2460   Возвращает nullptr
2463 Если (InEventStruct == nullptr || !InEventStruct->IsChildOf(FRigVMStruct::StaticStruct()))
2465   Вызывает ReportError(TEXT("UUAFRigVMAssetEditorData::AddEventGraph: Invalid event struct name supplied."))
2466   Возвращает nullptr
2469 Если (!GetEntryClasses().Contains(UAnimNextEventGraphEntry::StaticClass()) || !CanAddNewEntry(UAnimNextEventGraphEntry::StaticClass()))
2471   Вызывает ReportError(TEXT("UUAFRigVMAssetEditorData::AddEventGraph: Cannot add an event graph to this asset - entry is not allowed."))
2472   Возвращает nullptr
2476 Объявляет — FName NewGraphName = InName;
2477 Объявляет — auto DuplicateNamePredicate = [&NewGraphName](const UUAFRigVMAssetEntry* InEntry) { return InEntry->GetEntryName() == NewGraphName; };
2482 Объявляет — bool bAlreadyExists = Entries.ContainsByPredicate(DuplicateNamePredicate);
2483 Объявляет — int32 NameNumber = InName.GetNumber() + 1;
2484 Цикл с условием — while(bAlreadyExists)
2486   Записывает в NewGraphName значение FName(InName, NameNumber++)
2487   Записывает в bAlreadyExists значение Entries.ContainsByPredicate(DuplicateNamePredicate)
2491 Объявляет — UUAFRigVMAsset* Asset = FUtils::GetAsset<UUAFRigVMAsset>(this);
2492 Объявляет — FCompilationScope CompileScope(LOCTEXT("ModifiedAssetsAddEventGraph", "Add Event Graph"), Asset);
2494 Объявляет — UAnimNextEventGraphEntry* NewEntry = CreateNewSubEntry<UAnimNextEventGraphEntry>(this);
2495 Записывает в NewEntry->GraphName значение NewGraphName
2496 Вызывает NewEntry->Initialize(this)
2498 Если (bSetupUndoRedo)
2500   Вызывает NewEntry->Modify()
2501   Вызывает Modify()
2504 Вызывает AddEntryInternal(NewEntry)
2508 Объявляет — TGuardValue<bool> EnablePythonPrint(bSuspendPythonMessagesForRigVMClient, !bPrintPythonCommand);
2509 Объявляет — TGuardValue<bool> DisableAutoCompile(bAutoRecompileVM, false);
2511 Объявляет — URigVMGraph* NewRigVMGraphModel = RigVMClient.CreateModel(URigVMGraph::StaticClass()->GetFName(), UAnimNextEventGraphSchema::StaticClass(), bSetupUndoRedo, this);
2512 Если (ensure(NewRigVMGraphModel))
2515   Если (!NewRigVMGraphModel->HasAnyFlags(RF_Transient))
2517     Вызывает NewRigVMGraphModel->SetExternalPackage(CastChecked<UObject>(NewEntry)->GetExternalPackage())
2519   Вызывает ensure(NewRigVMGraphModel)
2520   Записывает в NewEntry->Graph значение NewRigVMGraphModel
2522   Вызывает RefreshExternalModels()
2523   Вызывает RigVMClient.AddModel(NewRigVMGraphModel, true)
2524   Объявляет — URigVMController* Controller = RigVMClient.GetController(NewRigVMGraphModel);
2525   Вызывает UE::UAF::UncookedOnly::FUtils::SetupEventGraph(Controller, InEventStruct, NewGraphName)
2529 Вызывает CustomizeNewAssetEntry(NewEntry)
2531 Вызывает BroadcastModified(EAnimNextEditorDataNotifType::EntryAdded, NewEntry)
2533 Если (bPrintPythonCommand)
2535   Вызывает RigVMPythonUtils::Print(GetName(), FString::Printf(TEXT("asset.add_event_graph('%s', unreal.%s)"), *InName.ToString(), *InEventStruct->GetName()))
2540 Возвращает NewEntry
```

<a id="sym-342507"></a>

## UUAFRigVMAssetEditorData::AddEventGraph::__anon340532b30f02

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 2478 · function

```
UUAFRigVMAssetEditorData::AddEventGraph::__anon340532b30f02(const UUAFRigVMAssetEntry* InEntry)
```

Лямбда AST · строки 2478–2480

```
2477 Захват лямбды — [&NewGraphName]
2479 Возвращает InEntry->GetEntryName() == NewGraphName
```

<a id="sym-342508"></a>

## UUAFRigVMAssetLibrary::AddSharedVariables

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 2543 · function

```
UUAFSharedVariablesEntry * UUAFRigVMAssetLibrary::AddSharedVariables(UUAFRigVMAsset * InAsset,UUAFSharedVariables * InSharedVariables,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 2543–2546

```
2545 Возвращает UE::UAF::UncookedOnly::FUtils::GetEditorData(InAsset)->AddSharedVariables(InSharedVariables, bSetupUndoRedo, bPrintPythonCommand)
```

<a id="sym-342509"></a>

## UUAFRigVMAssetEditorData::AddSharedVariables

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 2548 · function

```
UUAFSharedVariablesEntry * UUAFRigVMAssetEditorData::AddSharedVariables(const UUAFSharedVariables * InSharedVariables,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 2548–2623

```
2550 Объявляет — using namespace UE::UAF::UncookedOnly;
2552 Если (InSharedVariables == nullptr)
2554   Вызывает ReportError(TEXT("UUAFRigVMAssetEditorData::AddSharedVariables: Invalid asset supplied."))
2555   Возвращает nullptr
2558 Если (!GetEntryClasses().Contains(UUAFSharedVariablesEntry::StaticClass()) || !CanAddNewEntry(UUAFSharedVariablesEntry::StaticClass()))
2560   Вызывает ReportError(TEXT("UUAFRigVMAssetEditorData::AddSharedVariables: Cannot add a shared variables to this asset - entry is not allowed."))
2561   Возвращает nullptr
2565 Объявляет — UUAFSharedVariables_EditorData* EditorData = UE::UAF::UncookedOnly::FUtils::GetEditorData<UUAFSharedVariables_EditorData>(InSharedVariables);
2566 Если (EditorData == nullptr)
2568   Вызывает ReportError(TEXT("UUAFRigVMAssetEditorData::AddSharedVariables: Invalid asset supplied - asset has no editor data."))
2569   Возвращает nullptr
2573 Если (!FUtils::CanAddSharedVariablesReference(this, InSharedVariables))
2575   Вызывает ReportError(TEXT("UUAFRigVMAssetEditorData::AddSharedVariables: Circular reference detected."))
2576   Возвращает nullptr
2580 Объявляет — auto DuplicatePredicate = [InSharedVariables](const UUAFRigVMAssetEntry* InEntry) { if(const UUAFSharedVariablesEntry* SharedVariablesEntry = Cast<UUAFSharedVariablesEntry>(InEntry)) { return SharedVariablesEntry->GetAsset() == InSharedVariables; } return false; };
2589 Если (Entries.ContainsByPredicate(DuplicatePredicate))
2591   Вызывает ReportError(TEXT("UUAFRigVMAssetEditorData::AddSharedVariables: Shared variables already referenced."))
2592   Возвращает nullptr
2596 Объявляет — UUAFRigVMAsset* Asset = FUtils::GetAsset<UUAFRigVMAsset>(this);
2597 Объявляет — FCompilationScope CompileScope(LOCTEXT("ModifiedAssetsAddSharedVariables", "Add Shared Variables"), Asset);
2599 Объявляет — UUAFSharedVariablesEntry* NewEntry = CreateNewSubEntry<UUAFSharedVariablesEntry>(this);
2600 Вызывает NewEntry->SetAsset(InSharedVariables)
2601 Вызывает NewEntry->Initialize(this)
2603 Если (bSetupUndoRedo)
2605   Вызывает NewEntry->Modify()
2606   Вызывает Modify()
2609 Вызывает AddEntryInternal(NewEntry)
2611 Вызывает CustomizeNewAssetEntry(NewEntry)
2613 Вызывает BroadcastModified(EAnimNextEditorDataNotifType::EntryAdded, NewEntry)
2615 Если (bPrintPythonCommand)
2617   Вызывает RigVMPythonUtils::Print(GetName(), FString::Printf(TEXT("asset.add_shared_variables(unreal.find_object(outer=None, name='%s'))"), *InSharedVariables->GetPathName()))
2622 Возвращает NewEntry
```

<a id="sym-342510"></a>

## UUAFRigVMAssetEditorData::AddSharedVariables::__anon340532b31002

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 2581 · function

```
UUAFRigVMAssetEditorData::AddSharedVariables::__anon340532b31002(const UUAFRigVMAssetEntry* InEntry)
```

Лямбда AST · строки 2581–2587

```
2580 Захват лямбды — [InSharedVariables]
2582 Если (const UUAFSharedVariablesEntry* SharedVariablesEntry = Cast<UUAFSharedVariablesEntry>(InEntry))
2584   Возвращает SharedVariablesEntry->GetAsset() == InSharedVariables
2586 Возвращает false
```

<a id="sym-342511"></a>

## UUAFRigVMAssetLibrary::AddSharedVariablesStruct

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 2626 · function

```
UUAFSharedVariablesEntry * UUAFRigVMAssetLibrary::AddSharedVariablesStruct(UUAFRigVMAsset * InAsset,UScriptStruct * InStruct,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 2626–2629

```
2628 Возвращает UE::UAF::UncookedOnly::FUtils::GetEditorData(InAsset)->AddSharedVariablesStruct(InStruct, bSetupUndoRedo, bPrintPythonCommand)
```

<a id="sym-342512"></a>

## UUAFRigVMAssetEditorData::AddSharedVariablesStruct

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 2631 · function

```
UUAFSharedVariablesEntry * UUAFRigVMAssetEditorData::AddSharedVariablesStruct(const UScriptStruct * InStruct,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 2631–2691

```
2633 Объявляет — using namespace UE::UAF::UncookedOnly;
2635 Если (InStruct == nullptr)
2637   Вызывает ReportError(TEXT("UUAFRigVMAssetEditorData::AddSharedVariablesStruct: Invalid struct supplied."))
2638   Возвращает nullptr
2641 Если (!GetEntryClasses().Contains(UUAFSharedVariablesEntry::StaticClass()) || !CanAddNewEntry(UUAFSharedVariablesEntry::StaticClass()))
2643   Вызывает ReportError(TEXT("UUAFRigVMAssetEditorData::AddSharedVariablesStruct: Cannot add a shared variables struct to this asset - entry is not allowed."))
2644   Возвращает nullptr
2648 Объявляет — auto DuplicatePredicate = [InStruct](const UUAFRigVMAssetEntry* InEntry) { if(const UUAFSharedVariablesEntry* SharedVariablesEntry = Cast<UUAFSharedVariablesEntry>(InEntry)) { return SharedVariablesEntry->GetStruct() == InStruct; } return false; };
2657 Если (Entries.ContainsByPredicate(DuplicatePredicate))
2659   Вызывает ReportError(TEXT("UUAFRigVMAssetEditorData::AddSharedVariables: Shared variables struct already referenced."))
2660   Возвращает nullptr
2664 Объявляет — UUAFRigVMAsset* Asset = FUtils::GetAsset<UUAFRigVMAsset>(this);
2665 Объявляет — FCompilationScope CompileScope(LOCTEXT("ModifiedAssetsAddSharedVariablesStruct", "Add Shared Variables Struct"), Asset);
2667 Объявляет — UUAFSharedVariablesEntry* NewEntry = CreateNewSubEntry<UUAFSharedVariablesEntry>(this);
2668 Вызывает NewEntry->SetStruct(InStruct)
2669 Вызывает NewEntry->Initialize(this)
2671 Если (bSetupUndoRedo)
2673   Вызывает NewEntry->Modify()
2674   Вызывает Modify()
2677 Вызывает AddEntryInternal(NewEntry)
2679 Вызывает CustomizeNewAssetEntry(NewEntry)
2681 Вызывает BroadcastModified(EAnimNextEditorDataNotifType::EntryAdded, NewEntry)
2683 Если (bPrintPythonCommand)
2685   Вызывает RigVMPythonUtils::Print(GetName(), FString::Printf(TEXT("asset.add_shared_variables_struct(unreal.find_object(outer=None, name='%s'))"), *InStruct->GetPathName()))
2690 Возвращает NewEntry
```

<a id="sym-342513"></a>

## UUAFRigVMAssetEditorData::AddSharedVariablesStruct::__anon340532b31102

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 2649 · function

```
UUAFRigVMAssetEditorData::AddSharedVariablesStruct::__anon340532b31102(const UUAFRigVMAssetEntry* InEntry)
```

Лямбда AST · строки 2649–2655

```
2648 Захват лямбды — [InStruct]
2650 Если (const UUAFSharedVariablesEntry* SharedVariablesEntry = Cast<UUAFSharedVariablesEntry>(InEntry))
2652   Возвращает SharedVariablesEntry->GetStruct() == InStruct
2654 Возвращает false
```

<a id="sym-342514"></a>

## UUAFRigVMAssetEditorData::AddSharedVariablesRigVMAsset

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 2693 · function

```
UUAFSharedVariablesEntry * UUAFRigVMAssetEditorData::AddSharedVariablesRigVMAsset(const IRigVMRuntimeAssetInterface * InRigVMAsset,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 2693–2754

```
2696 Объявляет — using namespace UE::UAF::UncookedOnly;
2698 Если (InRigVMAsset == nullptr)
2700   Вызывает ReportError(TEXT("UUAFRigVMAssetEditorData::AddSharedVariablesRigVMAsset: Invalid asset supplied."))
2701   Возвращает nullptr
2704 Если (!GetEntryClasses().Contains(UUAFSharedVariablesEntry::StaticClass()) || !CanAddNewEntry(UUAFSharedVariablesEntry::StaticClass()))
2706   Вызывает ReportError(TEXT("UUAFRigVMAssetEditorData::AddSharedVariables: Cannot add a shared variables to this asset - entry is not allowed."))
2707   Возвращает nullptr
2711 Объявляет — auto DuplicatePredicate = [InRigVMAsset](const UUAFRigVMAssetEntry* InEntry) { if(const UUAFSharedVariablesEntry* SharedVariablesEntry = Cast<UUAFSharedVariablesEntry>(InEntry)) { return SharedVariablesEntry->GetRigVMAsset() == InRigVMAsset; } return false; };
2720 Если (Entries.ContainsByPredicate(DuplicatePredicate))
2722   Вызывает ReportError(TEXT("UUAFRigVMAssetEditorData::AddSharedVariables: Shared variables already referenced."))
2723   Возвращает nullptr
2727 Объявляет — UUAFRigVMAsset* Asset = FUtils::GetAsset<UUAFRigVMAsset>(this);
2728 Объявляет — FCompilationScope CompileScope(LOCTEXT("ModifiedAssetsAddSharedVariables", "Add Shared Variables"), Asset);
2730 Объявляет — UUAFSharedVariablesEntry* NewEntry = CreateNewSubEntry<UUAFSharedVariablesEntry>(this);
2731 Вызывает NewEntry->SetRigVMAsset(InRigVMAsset)
2732 Вызывает NewEntry->Initialize(this)
2734 Если (bSetupUndoRedo)
2736   Вызывает NewEntry->Modify()
2737   Вызывает Modify()
2740 Вызывает AddEntryInternal(NewEntry)
2742 Вызывает CustomizeNewAssetEntry(NewEntry)
2744 Вызывает BroadcastModified(EAnimNextEditorDataNotifType::EntryAdded, NewEntry)
2746 Если (bPrintPythonCommand)
2748   Вызывает RigVMPythonUtils::Print(GetName(), FString::Printf(TEXT("asset.add_shared_variables(unreal.find_object(outer=None, name='%s'))"), *(Cast<UObject>(InRigVMAsset)->GetPathName())))
2753 Возвращает NewEntry
```

<a id="sym-342515"></a>

## UUAFRigVMAssetEditorData::AddSharedVariablesRigVMAsset::__anon340532b31202

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 2712 · function

```
UUAFRigVMAssetEditorData::AddSharedVariablesRigVMAsset::__anon340532b31202(const UUAFRigVMAssetEntry* InEntry)
```

Лямбда AST · строки 2712–2718

```
2711 Захват лямбды — [InRigVMAsset]
2713 Если (const UUAFSharedVariablesEntry* SharedVariablesEntry = Cast<UUAFSharedVariablesEntry>(InEntry))
2715   Возвращает SharedVariablesEntry->GetRigVMAsset() == InRigVMAsset
2717 Возвращает false
```

<a id="sym-342516"></a>

## UUAFRigVMAssetLibrary::AddFunction

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 2756 · function

```
URigVMLibraryNode * UUAFRigVMAssetLibrary::AddFunction(UUAFRigVMAsset * InAsset,FName InFunctionName,bool bInMutable,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 2756–2759

```
2758 Возвращает UE::UAF::UncookedOnly::FUtils::GetEditorData(InAsset)->AddFunction(InFunctionName, bInMutable, bSetupUndoRedo, bPrintPythonCommand)
```

<a id="sym-342517"></a>

## UUAFRigVMAssetLibrary::AddCategory

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 2761 · function

```
bool UUAFRigVMAssetLibrary::AddCategory(UUAFRigVMAsset * InAsset,const FString & CategoryName,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 2761–2764

```
2763 Возвращает UE::UAF::UncookedOnly::FUtils::GetEditorData(InAsset)->AddCategory(CategoryName, bSetupUndoRedo, bPrintPythonCommand)
```

<a id="sym-342518"></a>

## UUAFRigVMAssetLibrary::RenameCategory

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 2766 · function

```
bool UUAFRigVMAssetLibrary::RenameCategory(UUAFRigVMAsset * InAsset,const FString & CategoryName,const FString & NewCategoryName,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 2766–2769

```
2768 Возвращает UE::UAF::UncookedOnly::FUtils::GetEditorData(InAsset)->RenameCategory(CategoryName, NewCategoryName, bSetupUndoRedo, bPrintPythonCommand)
```

<a id="sym-342519"></a>

## UUAFRigVMAssetLibrary::RemoveCategory

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 2771 · function

```
bool UUAFRigVMAssetLibrary::RemoveCategory(UUAFRigVMAsset * InAsset,const FString & CategoryName,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 2771–2775

```
2774 Возвращает UE::UAF::UncookedOnly::FUtils::GetEditorData(InAsset)->RemoveCategory(CategoryName, bSetupUndoRedo, bPrintPythonCommand)
```

<a id="sym-342520"></a>

## UUAFRigVMAssetLibrary::RenameVariable

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 2777 · function

```
bool UUAFRigVMAssetLibrary::RenameVariable(UUAFRigVMAsset * InAsset,FName InVariableName,FName InNewName,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 2777–2788

```
2779 Объявляет — UUAFRigVMAssetEditorData* EditorData = UE::UAF::UncookedOnly::FUtils::GetEditorData(InAsset);
2780 Если (UAnimNextVariableEntry* VariableEntry = Cast<UAnimNextVariableEntry>(EditorData->FindEntry(InVariableName)))
2782   Вызывает UE::UAF::UncookedOnly::FUtils::RenameVariable(VariableEntry, InNewName, bSetupUndoRedo, bPrintPythonCommand)
2783   Возвращает true
2786 Вызывает UUAFRigVMAssetEditorData::ReportError(*FString::Printf(TEXT("UUAFRigVMAssetLibrary::RenameVariable: Variable '%s' not found."), *InVariableName.ToString()))
2787 Возвращает false
```

<a id="sym-342521"></a>

## UUAFRigVMAssetEditorData::AddFunction

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 2790 · function

```
URigVMLibraryNode * UUAFRigVMAssetEditorData::AddFunction(FName InFunctionName,bool bInMutable,bool bInSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 2790–2804

```
2792 Объявляет — URigVMController* Controller = RigVMClient.GetOrCreateController(GetLocalFunctionLibrary());
2793 Объявляет — URigVMLibraryNode* Node = Controller->AddFunctionToLibrary(InFunctionName, bInMutable, FVector2D::ZeroVector, bInSetupUndoRedo, false);
2795 Если (bPrintPythonCommand)
2797   Вызывает RigVMPythonUtils::Print(GetName(), FString::Printf(TEXT("asset.add_function('%s', %s)"), *InFunctionName.ToString(), bInMutable ? TEXT("True") : TEXT("False")))
2803 Возвращает Node
```

<a id="sym-342522"></a>

## UUAFRigVMAssetEditorData::HasPublicVariables

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 2806 · function

```
bool UUAFRigVMAssetEditorData::HasPublicVariables() const
```

AST · строки 2806–2827

```
2808 Перебор — for(UUAFRigVMAssetEntry* Entry : Entries)
2810   Если (UAnimNextVariableEntry* VariableEntry = Cast<UAnimNextVariableEntry>(Entry))
2812     Если (VariableEntry->GetExportAccessSpecifier() == EAnimNextExportAccessSpecifier::Public)
2814       Возвращает true
2817   Иначе
2817     Если (UUAFSharedVariablesEntry* SharedVariablesEntry = Cast<UUAFSharedVariablesEntry>(Entry))
2819       Если (SharedVariablesEntry->GetAsset())
2821         Объявляет — UUAFSharedVariables_EditorData* EditorData = UE::UAF::UncookedOnly::FUtils::GetEditorData<UUAFSharedVariables_EditorData>(SharedVariablesEntry->GetAsset());
2822         Возвращает EditorData->HasPublicVariables()
2826 Возвращает false
```

<a id="sym-342523"></a>

## UUAFRigVMAssetEditorData::GetAllVariables

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 2829 · function

```
void UUAFRigVMAssetEditorData::GetAllVariables(TArray<FVariableInfo> & OutVariables,EVariableRecursion InRecursion,EVariableAccessFilter InAccess) const
```

AST · строки 2829–2925

```
2831 Перебор — for(UUAFRigVMAssetEntry* Entry : Entries)
2833   Если (UAnimNextVariableEntry* VariableEntry = Cast<UAnimNextVariableEntry>(Entry))
2835     Если (InAccess == EVariableAccessFilter::All || VariableEntry->GetExportAccessSpecifier() == EAnimNextExportAccessSpecifier::Public)
2838       Объявляет — const UUAFRigVMAsset* Asset = UE::UAF::UncookedOnly::FUtils::GetAsset<UUAFRigVMAsset>(this);
2840       Объявляет — const FProperty* Property;
2841       Объявляет — TConstArrayView<uint8> Value;
2842       Вызывает VariableEntry->GetDefaultValue(Property, Value)
2844       Вызывает OutVariables.Add( { VariableEntry->GetExportName(), VariableEntry->GetType(), Asset, VariableEntry->GetExportAccessSpecifier(), Property, Value, VariableEntry->GetGuid() })
2856   Иначе
2856     Если (UUAFSharedVariablesEntry* SharedVariablesEntry = Cast<UUAFSharedVariablesEntry>(Entry))
2858       Если (InRecursion == EVariableRecursion::SelfOnly)
2860         Переходит к следующей итерации — continue;
2863       Выбор ветви — switch (SharedVariablesEntry->GetType())
2865         Ветка EAnimNextSharedVariablesType::Asset
2866           Если (SharedVariablesEntry->GetAsset())
2868             Объявляет — UUAFSharedVariables_EditorData* EditorData = UE::UAF::UncookedOnly::FUtils::GetEditorData<UUAFSharedVariables_EditorData>(SharedVariablesEntry->GetAsset());
2869             Вызывает EditorData->GetAllVariables(OutVariables, InRecursion, EVariableAccessFilter::PublicOnly)
2871           Выходит из ближайшего цикла или switch — break;
2872         Ветка EAnimNextSharedVariablesType::Struct
2873           Если (SharedVariablesEntry->GetStruct())
2875             Цикл — for (TFieldIterator<FProperty> It(SharedVariablesEntry->GetStruct()); It; ++It)
2877               Объявляет — const FProperty* Property = *It;
2878               Если (InAccess == EVariableAccessFilter::All || Property->HasAnyPropertyFlags(CPF_NativeAccessSpecifierPublic))
2880                 Вызывает OutVariables.Add( { Property->GetFName(), FAnimNextParamType::FromProperty(Property), SharedVariablesEntry->GetStruct(), EAnimNextExportAccessSpecifier::Public, Property, TConstArrayView<uint8>(), UE::UAF::UncookedOnly::FUtils::GenerateScriptStructPropertyGUID(Property) })
2893           Выходит из ближайшего цикла или switch — break;
2894         Ветка EAnimNextSharedVariablesType::RigVMAsset
2896           Если (const IRigVMRuntimeAssetInterface* RigVMAsset = SharedVariablesEntry->GetRigVMAsset().GetInterface())
2898             Объявляет — TArray<FRigVMExternalVariable> RigVMVariables = const_cast<IRigVMRuntimeAssetInterface*>(RigVMAsset)->GetExternalVariables();
2899             Перебор — for (const FRigVMExternalVariable& Variable : RigVMVariables)
2901               Объявляет — const FProperty* Property = Variable.GetProperty();
2902               Если (InAccess == EVariableAccessFilter::All || Property->HasAnyPropertyFlags(CPF_NativeAccessSpecifierPublic))
2904                 Объявляет — FGuid Guid = FGuid::NewDeterministicGuid(Property->GetPathName());
2905                 Вызывает OutVariables.Add( { Property->GetFName(), FAnimNextParamType::FromProperty(Property), SharedVariablesEntry->GetRigVMAsset().GetObject(), EAnimNextExportAccessSpecifier::Public, Property, TConstArrayView<uint8>(), Guid })
2919           Выходит из ближайшего цикла или switch — break;
2920         Ветка default
2921           Вызывает checkNoEntry()
```

<a id="sym-342524"></a>

## UUAFRigVMAssetEditorData::HandleReportFromCompiler

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 2927 · function

```
void UUAFRigVMAssetEditorData::HandleReportFromCompiler(EMessageSeverity::Type InSeverity,UObject * InSubject,const FString & InMessage) const
```

AST · строки 2927–3001

```
2929 Если (bSuspendCompilerReports)
2931   Завершает вызов без значения
2934 Объявляет — UUAFRigVMAsset* Asset = UE::UAF::UncookedOnly::FUtils::GetAsset<UUAFRigVMAsset>(this);
2935 Объявляет — FCompilerResultsLog& Log = UE::UAF::UncookedOnly::FCompilationScope::GetLogForObject(Asset);
2937 Объявляет — UObject* SubjectForMessage = InSubject;
2938 Если (URigVMNode* ModelNode = Cast<URigVMNode>(SubjectForMessage))
2940   Если (IRigVMClientHost* RigVMClientHost = ModelNode->GetImplementingOuter<IRigVMClientHost>())
2942     Если (URigVMNode* OriginalModelNode = Cast<URigVMNode>(Log.FindSourceObject(ModelNode)))
2944       Если (URigVMEdGraph* EdGraph = Cast<URigVMEdGraph>(RigVMClientHost->GetEditorObjectForRigVMGraph(OriginalModelNode->GetGraph())))
2946         Если (UEdGraphNode* EdNode = EdGraph->FindNodeForModelNodeName(OriginalModelNode->GetFName()))
2948           Записывает в SubjectForMessage значение EdNode
2955 Объявляет — TSharedPtr<FTokenizedMessage> Message;
2956 Если (InSeverity == EMessageSeverity::Error)
2959   Если (VMCompileSettings.SurpressErrors)
2961     Записывает в Log.bSilentMode значение true
2964   Если (InMessage.Contains(TEXT("@@")))
2966     Записывает в Message значение Log.Error(*InMessage, SubjectForMessage)
2968   Иначе
2970     Записывает в Message значение Log.Error(*InMessage)
2974 Иначе
2974   Если (InSeverity == EMessageSeverity::Warning)
2976     Если (InMessage.Contains(TEXT("@@")))
2978       Записывает в Message значение Log.Warning(*InMessage, SubjectForMessage)
2980     Иначе
2982       Записывает в Message значение Log.Warning(*InMessage)
2985   Иначе
2987     Если (InMessage.Contains(TEXT("@@")))
2989       Записывает в Message значение Log.Note(*InMessage, SubjectForMessage)
2991     Иначе
2993       Записывает в Message значение Log.Note(*InMessage)
2997 Если (Message.IsValid())
2999   Вызывает HandleMessageFromCompiler(Message.ToSharedRef(), false)
```

<a id="sym-342525"></a>

## UUAFRigVMAssetEditorData::HandleMessageFromCompiler

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 3003 · function

```
void UUAFRigVMAssetEditorData::HandleMessageFromCompiler(TSharedRef<FTokenizedMessage> InMessage,bool bAddMessageToLog) const
```

AST · строки 3003–3045

```
3005 Если (bSuspendCompilerReports)
3007   Завершает вызов без значения
3010 Объявляет — UUAFRigVMAsset* Asset = UE::UAF::UncookedOnly::FUtils::GetAsset<UUAFRigVMAsset>(this);
3011 Объявляет — FCompilerResultsLog& Log = UE::UAF::UncookedOnly::FCompilationScope::GetLogForObject(Asset);
3013 Объявляет — TSharedPtr<FTokenizedMessage> Message;
3014 Если (InMessage->GetSeverity() == EMessageSeverity::Error)
3017   Если (VMCompileSettings.SurpressErrors)
3019     Записывает в Log.bSilentMode значение true
3023   Если (!VMCompileSettings.SurpressErrors)
3025     Вызывает FScriptExceptionHandler::Get().HandleException(ELogVerbosity::Error, *InMessage->ToText().ToString(), *FString())
3028   Записывает в bErrorsDuringCompilation значение true
3030 Иначе
3030   Если (InMessage->GetSeverity() == EMessageSeverity::Warning)
3032     Вызывает FScriptExceptionHandler::Get().HandleException(ELogVerbosity::Warning, *InMessage->ToText().ToString(), *FString())
3034     Записывает в bWarningsDuringCompilation значение true
3036   Иначе
3038     Вызывает UE_LOGF(LogAnimation, Display, "%ls", *InMessage->ToText().ToString())
3041 Если (bAddMessageToLog)
3043   Вызывает Log.AddTokenizedMessage(InMessage)
```

<a id="sym-342526"></a>

## UUAFRigVMAssetEditorData::ClearErrorInfoForAllEdGraphs

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 3047 · function

```
void UUAFRigVMAssetEditorData::ClearErrorInfoForAllEdGraphs()
```

AST · строки 3047–3065

```
3049 Перебор — for (UEdGraph* Graph : GetAllEdGraphs())
3051   Объявляет — URigVMEdGraph* RigGraph = Cast<URigVMEdGraph>(Graph);
3052   Если (RigGraph == nullptr)
3054     Переходит к следующей итерации — continue;
3057   Перебор — for (UEdGraphNode* GraphNode : Graph->Nodes)
3059     Если (URigVMEdGraphNode* RigVMEdGraphNode = Cast<URigVMEdGraphNode>(GraphNode))
3061       Вызывает RigVMEdGraphNode->ClearErrorInfo()
```

<a id="sym-342527"></a>

## UUAFRigVMAssetEditorData::RefreshExternalModels

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 3067 · function

```
void UUAFRigVMAssetEditorData::RefreshExternalModels()
```

AST · строки 3067–3081

```
3069 Вызывает GraphModels.Reset()
3071 Перебор — for (UUAFRigVMAssetEntry* Entry : Entries)
3073   Если (IUAFRigVMGraphInterface* GraphInterface = Cast<IUAFRigVMGraphInterface>(Entry))
3075     Если (URigVMGraph* Model = GraphInterface->GetRigVMGraph())
3077       Вызывает GraphModels.Add(Model)
```

<a id="sym-342528"></a>

## UUAFRigVMAssetEditorData::RefreshFunctionImplementationGraphs

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 3084 · function

```
void UUAFRigVMAssetEditorData::RefreshFunctionImplementationGraphs()
```

AST · строки 3084–3140

```
3086 Объявляет — FRigVMClient* VMClient = GetRigVMClient();
3087 Объявляет — TArray<URigVMGraph*> AllModels = VMClient->GetAllModels(false, false);
3089 Перебор — for (URigVMGraph* Model : AllModels)
3091   Объявляет — URigVMController* Controller = RigVMClient.GetOrCreateController(Model);
3092   Если (!Controller)
3094     Переходит к следующей итерации — continue;
3097   Объявляет — const bool bSetupUndoRedo = false;
3101   Объявляет — TArray<URigVMNode*> Nodes = Model->GetNodes();
3102   Перебор — for (URigVMNode* Node : Nodes)
3104     Если (URigVMFunctionReferenceNode* ReferenceNode = Cast<URigVMFunctionReferenceNode>(Node))
3109       Объявляет — TArray<URigVMPin*> OrphanPins = ReferenceNode->GetOrphanedPins();
3110       Объявляет — TArray<URigVMNode*> OrphanVars;
3111       Вызывает OrphanVars.Reserve(OrphanPins.Num())
3113       Перебор — for (URigVMPin* OrphanPin : OrphanPins)
3115         Если (!OrphanPin->IsDefinedAsInputVariable())
3117           Переходит к следующей итерации — continue;
3119         Вызывает OrphanVars.Add(OrphanPin->GetBoundVariableNode())
3120         Вызывает Controller->UnbindPinFromVariable(OrphanPin->GetPinPath(), bSetupUndoRedo)
3122       Вызывает Controller->RemoveNodes(OrphanVars, bSetupUndoRedo)
3123       Вызывает Controller->RemoveUnusedOrphanedPins(ReferenceNode)
3128       Перебор — for (URigVMPin* Pin : ReferenceNode->GetPins())
3130         Если (!Pin->IsDefinedAsInputVariable())
3132           Переходит к следующей итерации — continue;
3134         Вызывает Controller->BindPinToVariable(Pin->GetPinPath(), Pin->GetName(), bSetupUndoRedo)
```

<a id="sym-342529"></a>

## UUAFRigVMAssetEditorData::AddReferencedObjects

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 3142 · function

```
void UUAFRigVMAssetEditorData::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 3142–3153

```
3144 Вызывает Super::AddReferencedObjects(InThis, Collector)
3146 Объявляет — UUAFRigVMAssetEditorData* This = CastChecked<UUAFRigVMAssetEditorData>(InThis);
3148 Если (This->CachedExports.IsSet())
3151   Вызывает Collector.AddPropertyReferences(FAnimNextAssetRegistryExports::StaticStruct(), &This->CachedExports.GetValue(), InThis)
```

<a id="sym-342530"></a>

## UUAFRigVMAssetEditorData::AddEntryInternal

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 3155 · function

```
void UUAFRigVMAssetEditorData::AddEntryInternal(UUAFRigVMAssetEntry * InEntry)
```

AST · строки 3155–3158

```
3157 Вызывает InsertEntryInternal(InEntry, Entries.Num())
```

<a id="sym-342531"></a>

## UUAFRigVMAssetEditorData::InsertEntryInternal

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 3160 · function

```
void UUAFRigVMAssetEditorData::InsertEntryInternal(UUAFRigVMAssetEntry * InEntry,int32 InsertionIndex)
```

Передаёт управление Entries.Insert с аргументами InEntry, InsertionIndex. Сам вызов записан как отдельная инструкция.

AST · строки 3160–3163

```
3162 Вызывает Entries.Insert(InEntry, InsertionIndex)
```

<a id="sym-342532"></a>

## UUAFRigVMAssetEditorData::RemoveEntryInternal

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 3165 · function

```
void UUAFRigVMAssetEditorData::RemoveEntryInternal(UUAFRigVMAssetEntry * InEntry)
```

Передаёт управление Entries.Remove с аргументами InEntry. Сам вызов записан как отдельная инструкция.

AST · строки 3165–3168

```
3167 Вызывает Entries.Remove(InEntry)
```

<a id="sym-342533"></a>

## UUAFRigVMAssetEditorData::GenerateCombinedPropertyBag

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 3170 · function

```
FInstancedPropertyBag UUAFRigVMAssetEditorData::GenerateCombinedPropertyBag(const FRigVMCompileSettings & InSettings,const FAnimNextGetVariableCompileContext & InCompileContext) const
```

AST · строки 3170–3313

```
3179 Объявляет — UUAFRigVMAsset* Asset = UE::UAF::UncookedOnly::FUtils::GetAsset<UUAFRigVMAsset>(this);
3181 Объявляет — TArray<FPropertyBagPropertyDesc> PropertyDescriptions;
3182 Объявляет — TArray<TConstArrayView<uint8>> PropertyDefaultValues;
3184 Объявляет — TArray<FInstancedPropertyBag> GeneratedPropertyBags;
3187 Объявляет — bool bHasOverlappingProperties = false;
3190 Объявляет — auto HasOverlappingPropertyName = [&PropertyDescriptions, &InCompileContext, &bHasOverlappingProperties, Asset](const FName& PropertyNameToAdd, const UObject* SourceObject) -> bool { const bool bPropertyWithSameNameAlreadyExists = PropertyDescriptions.ContainsByPredicate([&PropertyNameToAdd](const FPropertyBagPropertyDesc& ExistingDesc) { return ExistingDesc.Name == PropertyNameToAdd; }); if (bPropertyWithSameNameAlreadyExists) { bHasOverlappingProperties = true; InCompileContext.GetAssetCompileContext().Error(Asset, LOCTEXT("DuplicateVariableEntries", "Variable(s) with overlapping Name {0} found in {1}"), FText::FromName(PropertyNameToAdd), FText::FromString(SourceObject->GetPathName())); } return bPropertyWithSameNameAlreadyExists; };
3206 Объявляет — auto AddInstancedPropertyBag = [this, &PropertyDescriptions, &PropertyDefaultValues, &InCompileContext, Asset, &HasOverlappingPropertyName](const FInstancedPropertyBag& InPropertyBag, const UObject* SourceAsset, bool bValidateProperties = false) { if(const UPropertyBag* PropertyBag = InPropertyBag.GetPropertyBagStruct()) { TConstArrayView<FPropertyBagPropertyDesc> VariableDescs = PropertyBag->GetPropertyDescs(); if(VariableDescs.Num() != 0) { TArray<TConstArrayView<uint8>> Values; for (const FPropertyBagPropertyDesc& Desc : VariableDescs) { if (!bValidateProperties || !HasOverlappingPropertyName(Desc.Name, SourceAsset)) { PropertyDescriptions.Add(Desc); PropertyDefaultValues.Add(TConstArrayView<uint8>(InPropertyBag.GetValue().GetMemory() + Desc.CachedProperty->GetOffset_ForInternal(), Desc.CachedProperty->GetSize())); } } } } };
3231 Объявляет — FInstancedPropertyBag& AssetBag = GeneratedPropertyBags.Add_GetRef(UE::UAF::UncookedOnly::FUtils::MakePropertyBagForEditorData(this, InCompileContext));
3232 Вызывает AddInstancedPropertyBag(AssetBag, Asset, false)
3235 Перебор — for (const UUAFRigVMAsset* ReferencedVariableAsset : Asset->ReferencedVariableAssets)
3237   Если (ReferencedVariableAsset == nullptr)
3239     Переходит к следующей итерации — continue;
3242   Объявляет — const UUAFRigVMAssetEditorData* ReferencedEditorData = UE::UAF::UncookedOnly::FUtils::GetEditorData<UUAFRigVMAssetEditorData>(ReferencedVariableAsset);
3244   Объявляет — FAnimNextRigVMAssetCompileContext CompileContext = { ReferencedEditorData };
3245   Объявляет — FInstancedPropertyBag& ReferencedVariableAssetBag = GeneratedPropertyBags.Add_GetRef(UE::UAF::UncookedOnly::FUtils::MakePropertyBagForEditorData(ReferencedEditorData, ReferencedEditorData->GetVariableCompileContext(InSettings, CompileContext)));
3246   Вызывает AddInstancedPropertyBag(ReferencedVariableAssetBag, ReferencedVariableAsset, true)
3250 Перебор — for (TScriptInterface ReferencedRigVMAsset : Asset->ReferencedVariableRigVMAssets)
3252   Если (ReferencedRigVMAsset == nullptr)
3254     Переходит к следующей итерации — continue;
3257   Объявляет — TArray<FRigVMExternalVariable> ExternalVariables = const_cast<IRigVMRuntimeAssetInterface*>(ReferencedRigVMAsset.GetInterface())->GetExternalVariables();
3258   Перебор — for (FRigVMExternalVariable& ExternalVariable : ExternalVariables)
3260     Объявляет — FPropertyBagPropertyDesc PropertyDesc(ExternalVariable.GetName(), ExternalVariable.GetProperty());
3262     Если (!HasOverlappingPropertyName(ExternalVariable.GetName(), ReferencedRigVMAsset.GetObject()))
3264       Вызывает PropertyDescriptions.Add(PropertyDesc)
3265       Объявляет — TConstArrayView<uint8> DefaultValueMemory(ExternalVariable.GetMemory(), ExternalVariable.GetProperty()->GetSize());
3266       Вызывает PropertyDefaultValues.Add(DefaultValueMemory)
3272 Объявляет — TArray<FInstancedStruct> InstancedReferenceStructs;
3274 Перебор — for (const UScriptStruct* ReferencedStruct : Asset->ReferencedVariableStructs)
3277   Объявляет — FInstancedStruct& StructInstance = InstancedReferenceStructs.AddDefaulted_GetRef();
3278   Вызывает StructInstance.InitializeAs(ReferencedStruct)
3280   Объявляет — TSharedRef<UE::UAF::FStructDataCache> StructData = UE::UAF::FStructDataCache::GetStructInfo(ReferencedStruct);
3281   Перебор — for (const UE::UAF::FStructDataCache::FPropertyInfo& PropertyInfo : StructData->GetProperties())
3283     Объявляет — const FAnimNextParamType ParamType = FAnimNextParamType::FromProperty(PropertyInfo.Property);
3284     Объявляет — const FRigVMTemplateArgumentType RigVMArgumentType = ParamType.ToRigVMTemplateArgument();
3285     Если (!RigVMArgumentType.IsValid() || RigVMArgumentType.IsUnknownType())
3287       Вызывает InCompileContext.GetAssetCompileContext().Error(Asset, LOCTEXT("InvalidNativeVariableType", "@@ Variable '{0}' from '{1}' has unsupported variable type '{2}'"), FText::FromName(PropertyInfo.Property->GetFName()), FText::FromName(ReferencedStruct->GetFName()), FText::FromString(ParamType.ToString()))
3288       Переходит к следующей итерации — continue;
3291     Если (!HasOverlappingPropertyName(PropertyInfo.Property->GetFName(), ReferencedStruct))
3293       Вызывает PropertyDescriptions.Add(FPropertyBagPropertyDesc(PropertyInfo.Property->GetFName(), PropertyInfo.Property))
3294       Вызывает PropertyDefaultValues.Add(TConstArrayView<uint8>(StructInstance.GetMemory() + PropertyInfo.Property->GetOffset_ForInternal(), PropertyInfo.Property->GetSize()))
3299 Объявляет — FInstancedPropertyBag CombinedPropertyBag;
3300 Если (!bHasOverlappingProperties)
3302   Объявляет — const EPropertyBagResult Result = CombinedPropertyBag.ReplaceAllPropertiesAndValues(PropertyDescriptions, PropertyDefaultValues);
3303   Если (Result != EPropertyBagResult::Success)
3305     Вызывает InCompileContext.GetAssetCompileContext().Error( Asset, LOCTEXT("FailedToGenerateCombinedPropertyBag", "Failed to generate combined property bag for {0}"), FText::FromName(Asset->GetFName()) )
3312 Возвращает CombinedPropertyBag
```

<a id="sym-342534"></a>

## UUAFRigVMAssetEditorData::GenerateCombinedPropertyBag::__anon340532b31302

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 3191 · function

```
bool UUAFRigVMAssetEditorData::GenerateCombinedPropertyBag::__anon340532b31302(const FName& PropertyNameToAdd, const UObject* SourceObject)
```

Лямбда AST · строки 3191–3204

```
3190 Захват лямбды — [&PropertyDescriptions, &InCompileContext, &bHasOverlappingProperties, Asset]
3192 Объявляет — const bool bPropertyWithSameNameAlreadyExists = PropertyDescriptions.ContainsByPredicate([&PropertyNameToAdd](const FPropertyBagPropertyDesc& ExistingDesc) { return ExistingDesc.Name == PropertyNameToAdd; });
3197 Если (bPropertyWithSameNameAlreadyExists)
3199   Записывает в bHasOverlappingProperties значение true
3200   Вызывает InCompileContext.GetAssetCompileContext().Error(Asset, LOCTEXT("DuplicateVariableEntries", "Variable(s) with overlapping Name {0} found in {1}"), FText::FromName(PropertyNameToAdd), FText::FromString(SourceObject->GetPathName()))
3203 Возвращает bPropertyWithSameNameAlreadyExists
```

<a id="sym-342535"></a>

## UUAFRigVMAssetEditorData::GenerateCombinedPropertyBag::__anon340532b31302::__anon340532b31402

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 3193 · function

```
UUAFRigVMAssetEditorData::GenerateCombinedPropertyBag::__anon340532b31302::__anon340532b31402(const FPropertyBagPropertyDesc& ExistingDesc)
```

Лямбда AST · строки 3193–3195

```
3192 Захват лямбды — [&PropertyNameToAdd]
3194 Возвращает ExistingDesc.Name == PropertyNameToAdd
```

<a id="sym-342536"></a>

## UUAFRigVMAssetEditorData::GenerateCombinedPropertyBag::__anon340532b31502

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 3207 · function

```
UUAFRigVMAssetEditorData::GenerateCombinedPropertyBag::__anon340532b31502(const FInstancedPropertyBag& InPropertyBag, const UObject* SourceAsset, bool bValidateProperties = false)
```

Лямбда AST · строки 3207–3225

```
3206 Захват лямбды — [this, &PropertyDescriptions, &PropertyDefaultValues, &InCompileContext, Asset, &HasOverlappingPropertyName]
3208 Если (const UPropertyBag* PropertyBag = InPropertyBag.GetPropertyBagStruct())
3210   Объявляет — TConstArrayView<FPropertyBagPropertyDesc> VariableDescs = PropertyBag->GetPropertyDescs();
3211   Если (VariableDescs.Num() != 0)
3213     Объявляет — TArray<TConstArrayView<uint8>> Values;
3215     Перебор — for (const FPropertyBagPropertyDesc& Desc : VariableDescs)
3217       Если (!bValidateProperties || !HasOverlappingPropertyName(Desc.Name, SourceAsset))
3219         Вызывает PropertyDescriptions.Add(Desc)
3220         Вызывает PropertyDefaultValues.Add(TConstArrayView<uint8>(InPropertyBag.GetValue().GetMemory() + Desc.CachedProperty->GetOffset_ForInternal(), Desc.CachedProperty->GetSize()))
```

<a id="sym-342537"></a>

## UUAFRigVMAssetEditorData::UpgradeDataInterfaces

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 3315 · function

```
void UUAFRigVMAssetEditorData::UpgradeDataInterfaces()
```

AST с фрагментами · строки 3315–3445

```
3317 Объявляет — TGuardValue<bool> DisableEditorDataNotifications(bSuspendEditorDataNotifications, true);
3318 Объявляет — TGuardValue<bool> DisableAutoCompile(bAutoRecompileVM, false);
3320 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (NativeInterfaces_DEPRECATED.Num())
3324 Перебор — for (const UScriptStruct* Struct : NativeInterfaces_DEPRECATED)
3327   Объявляет — FInstancedStruct InstancedStruct(Struct);
3328   Объявляет — const UScriptStruct* UpgradeStruct = InstancedStruct.Get<FAnimNextNativeDataInterface>().GetUpgradeTraitStruct();
3329   Если (UpgradeStruct)
3331     Вызывает AddSharedVariablesStruct(UpgradeStruct, false, false)
3334     Цикл — for (TFieldIterator<FProperty> It(UpgradeStruct); It; ++It)
3336       Объявляет — const FName VariableName = It->GetFName();
3339       Если (It->IsA<FBoolProperty>())
3341         Объявляет — FString BoolName = VariableName.ToString();
3342         Если (BoolName.RemoveFromStart(TEXT("b")))
3344           Если (UAnimNextVariableEntry* VariableEntry = Cast<UAnimNextVariableEntry>(FindEntry(*BoolName)))
3346             Вызывает RemoveEntry(VariableEntry, false, false)
3347             Переходит к следующей итерации — continue;
3352       Если (UAnimNextVariableEntry* VariableEntry = Cast<UAnimNextVariableEntry>(FindEntry(VariableName)))
3354         Вызывает RemoveEntry(VariableEntry, false, false)
3355         Переходит к следующей итерации — continue;
3361 Вызывает NativeInterfaces_DEPRECATED.Empty()
3363 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS { // Recompile to incorporate any new native interface variables (will create errors, so suppress them) TGuardValue<bool> DisableCompilerReports(bSuspendCompilerReports, true)
3368 Вызывает RecompileVM()
```

<a id="sym-342538"></a>

## UUAFRigVMAssetEditorData::ConditionalPatchFunctionsOnLoad

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetEditorData.cpp, строка 3447 · function

```
void UUAFRigVMAssetEditorData::ConditionalPatchFunctionsOnLoad()
```

AST · строки 3447–3460

```
3449 Если (!bFunctionsPatched)
3451   Вызывает ensure(!HasAnyFlags(RF_NeedPostLoad))
3452   Записывает в bFunctionsPatched значение true
3453   Вызывает GetRigVMClient()->PatchFunctionReferencesOnLoad()
3454   Объявляет — TMap<URigVMLibraryNode*, FRigVMGraphFunctionHeader> OldHeaders;
3455   Объявляет — TArray<FName> BackwardsCompatiblePublicFunctions;
3456   Вызывает GetRigVMClient()->PatchFunctionsOnLoad(this, BackwardsCompatiblePublicFunctions, OldHeaders)
3458   Вызывает RefreshFunctionImplementationGraphs()
```

<a id="sym-342539"></a>

## UUAFRigVMAssetSchema::UUAFRigVMAssetSchema

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextRigVMAssetSchema.cpp, строка 8 · function

```
UUAFRigVMAssetSchema::UUAFRigVMAssetSchema()
```

AST · строки 8–11

```
10 Вызывает SetExecuteContextStruct(FAnimNextExecuteContext::StaticStruct())
```

<a id="sym-342540"></a>

## UUAFSharedVariableNode::PostLoad

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextSharedVariableNode.cpp, строка 10 · function

```
void UUAFSharedVariableNode::PostLoad()
```

AST · строки 10–213

```
12 Вызывает Super::PostLoad()
14 Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::UAFVariablesGuid)
16   Вызывает UpdateCachedVariableGUID()
18 Иначе
18   Если (!CachedGuid.IsValid())
20     Вызывает UE_LOGF(LogAnimation, Warning, "%ls had an invalid variable cached GUID value for %ls in %ls", *GetPathName(), *GetVariableName().ToString(), Type == EAnimNextSharedVariablesType::Asset ? (Asset ? *Asset->GetPathName() : TEXT("None")) : (Struct ? *Struct->GetPathName() : TEXT("None")) )
27     Вызывает UpdateCachedVariableGUID()
29   Иначе
31     Объявляет — const IRigVMClientHost* OuterHost = GetImplementingOuter<IRigVMClientHost>();
32     Объявляет — const URigVMGraph* OuterGraph = GetTypedOuter<URigVMGraph>();
34     Если (OuterHost && OuterGraph)
36       Объявляет — const FName ExpectedVariableName = GetVariableName();
38       Выбор ветви — switch (Type)
40         Ветка EAnimNextSharedVariablesType::Asset
42           Если (const UUAFSharedVariables* SharedVariablesAsset = Asset.Get())
44             Объявляет — const UUAFSharedVariables_EditorData* EditorData = UE::UAF::UncookedOnly::FUtils::GetEditorData<UUAFSharedVariables_EditorData>(SharedVariablesAsset);
45             Объявляет — const FRigVMTemplateArgumentType ExpectedVariableType(FName(*GetCPPType()), GetCPPTypeObject());
47             Объявляет — TArray<UUAFRigVMAssetEditorData::FVariableInfo> AssetVariables;
48             Вызывает EditorData->GetAllVariables(AssetVariables, UUAFRigVMAssetEditorData::EVariableRecursion::SelfOnly, UUAFRigVMAssetEditorData::EVariableAccessFilter::PublicOnly)
50             Объявляет — UUAFRigVMAssetEditorData::FVariableInfo* MatchingVariable = nullptr;
51             Записывает в MatchingVariable значение AssetVariables.FindByPredicate([SearchGuid = CachedGuid](const UUAFRigVMAssetEditorData::FVariableInfo& VariableInfo) { return VariableInfo.StableGuid == SearchGuid; })
52             Если (MatchingVariable)
55               Если (UAnimNextControllerBase* AnimNextController = Cast<UAnimNextControllerBase>(OuterHost->GetController(OuterGraph)))
57                 Объявляет — const FRigVMTemplateArgumentType VariableType = MatchingVariable->Type.ToRigVMTemplateArgument();
58                 Если (VariableType != ExpectedVariableType || MatchingVariable->Name != GetVariableName())
61                   Вызывает AnimNextController->RefreshSharedVariableNode(GetFName(), SharedVariablesAsset->GetPathName(), MatchingVariable->Name, VariableType.CPPType.ToString(), VariableType.CPPTypeObject.Get(), false, true, false )
65             Иначе
68               Записывает в MatchingVariable значение AssetVariables.FindByPredicate([ExpectedVariableName](const UUAFRigVMAssetEditorData::FVariableInfo& VariableInfo) { return VariableInfo.Name == ExpectedVariableName; })
69               Если (MatchingVariable)
72                 Вызывает checkf(CachedGuid != MatchingVariable->StableGuid, TEXT("Expected GUID to be different, otherwise previous search using GUID should have been successful"))
73                 Вызывает UpdateCachedVariableGUID()
75                 Если (UAnimNextControllerBase* AnimNextController = Cast<UAnimNextControllerBase>(OuterHost->GetController(OuterGraph)))
77                   Объявляет — const FRigVMTemplateArgumentType VariableType = MatchingVariable->Type.ToRigVMTemplateArgument();
78                   Если (VariableType != ExpectedVariableType)
81                     Вызывает AnimNextController->RefreshSharedVariableNode(GetFName(), SharedVariablesAsset->GetPathName(), ExpectedVariableName, VariableType.CPPType.ToString(), VariableType.CPPTypeObject.Get(), false, true, false )
85               Иначе
88                 Вызывает UE_LOGF(LogAnimation, Warning, "Unable to find public variable with expected name: %ls, type: %ls and GUID %ls in %ls, SharedVariableNode will be invalidated", *ExpectedVariableName.ToString(), *FAnimNextParamType::FromRigVMTemplateArgument(ExpectedVariableType).ToString(), *CachedGuid.ToString(EGuidFormats::Short), *SharedVariablesAsset->GetPathName())
90                 Если (UAnimNextControllerBase* AnimNextController = Cast<UAnimNextControllerBase>(OuterHost->GetController(OuterGraph)))
92                   Вызывает AnimNextController->RefreshSharedVariableNode(GetFName(), SharedVariablesAsset->GetPathName(), ExpectedVariableName, *RigVMTypeUtils::GetWildCardCPPTypeName().ToString(), RigVMTypeUtils::GetWildCardCPPTypeObject(), false, true, false )
97           Иначе
99             Вызывает UE_LOGF(LogAnimation, Warning, "Unable to load Asset for %ls when trying to resolve SharedVariable node source", *GetPathName())
101             Если (UAnimNextControllerBase* AnimNextController = Cast<UAnimNextControllerBase>(OuterHost->GetController(OuterGraph)))
103               Вызывает AnimNextController->RefreshSharedVariableNode(GetFName(), TEXT(""), ExpectedVariableName, *RigVMTypeUtils::GetWildCardCPPTypeName().ToString(), RigVMTypeUtils::GetWildCardCPPTypeObject(), false, true, false )
106           Выходит из ближайшего цикла или switch — break;
109         Ветка EAnimNextSharedVariablesType::Struct
111           Если (const UScriptStruct* SharedVariablesStruct = Struct.Get())
113             Объявляет — const FAnimNextParamType ExpectedVariableType = FAnimNextParamType::FromRigVMTemplateArgument(FRigVMTemplateArgumentType(FName(*GetCPPType()), GetCPPTypeObject()));
114             Объявляет — FName ExpectedStructVariableName = ExpectedVariableName;
115             Объявляет — const FProperty* Property = SharedVariablesStruct->FindPropertyByName(ExpectedStructVariableName);
118             Если (!Property)
120               Объявляет — const FName RedirectedName = FProperty::FindRedirectedPropertyName(SharedVariablesStruct, ExpectedStructVariableName);
121               Если (RedirectedName != NAME_None && RedirectedName != ExpectedStructVariableName)
123                 Записывает в Property значение SharedVariablesStruct->FindPropertyByName(RedirectedName)
124                 Записывает в ExpectedStructVariableName значение RedirectedName
128             Если (Property)
130               Объявляет — const FAnimNextParamType PropertyParamType = FAnimNextParamType::FromProperty(Property);
131               Если (ExpectedVariableType != PropertyParamType || ExpectedStructVariableName != ExpectedVariableName)
133                 Если (UAnimNextControllerBase* AnimNextController = Cast<UAnimNextControllerBase>(OuterHost->GetController(OuterGraph)))
136                   Вызывает AnimNextController->RefreshSharedVariableNode(GetFName(), SharedVariablesStruct->GetPathName(), ExpectedStructVariableName, *Property->GetCPPType(), const_cast<UObject*>(PropertyParamType.GetValueTypeObject()), false, true, false )
140             Иначе
143               Вызывает UE_LOGF(LogAnimation, Warning, "Unable to find struct FProperty with expected name: %ls, type: %ls in %ls, SharedVariableNode will be invalidated", *ExpectedVariableName.ToString(), *ExpectedVariableType.ToString(), *SharedVariablesStruct->GetPathName())
145               Если (UAnimNextControllerBase* AnimNextController = Cast<UAnimNextControllerBase>(OuterHost->GetController(OuterGraph)))
147                 Вызывает AnimNextController->RefreshSharedVariableNode(GetFName(), SharedVariablesStruct->GetPathName(), ExpectedStructVariableName, *RigVMTypeUtils::GetWildCardCPPTypeName().ToString(), RigVMTypeUtils::GetWildCardCPPTypeObject(), false, true, false )
151           Иначе
153             Вызывает UE_LOGF(LogAnimation, Warning, "Unable to find Struct for %ls when trying to resolve SharedVariable node source", *GetPathName())
155             Если (UAnimNextControllerBase* AnimNextController = Cast<UAnimNextControllerBase>(OuterHost->GetController(OuterGraph)))
157               Вызывает AnimNextController->RefreshSharedVariableNode(GetFName(), TEXT(""), ExpectedVariableName, *RigVMTypeUtils::GetWildCardCPPTypeName().ToString(), RigVMTypeUtils::GetWildCardCPPTypeObject(), false, true, false )
160           Выходит из ближайшего цикла или switch — break;
162         Ветка EAnimNextSharedVariablesType::RigVMAsset
164           Если (const IRigVMRuntimeAssetInterface* RigVMAssetInterface = RigVMAsset.GetInterface())
166             Вызывает check(RigVMAsset.GetObject() != nullptr)
167             Объявляет — const FAnimNextParamType ExpectedVariableType = FAnimNextParamType::FromRigVMTemplateArgument(FRigVMTemplateArgumentType(FName(*GetCPPType()), GetCPPTypeObject()));
168             Объявляет — FName ExpectedStructVariableName = ExpectedVariableName;
169             Объявляет — const FProperty* Property = RigVMAssetInterface->FindGeneratedPropertyByName(ExpectedStructVariableName);
171             Если (Property)
173               Объявляет — const FAnimNextParamType PropertyParamType = FAnimNextParamType::FromProperty(Property);
174               Если (ExpectedVariableType != PropertyParamType || ExpectedStructVariableName != ExpectedVariableName)
176                 Если (UAnimNextControllerBase* AnimNextController = Cast<UAnimNextControllerBase>(OuterHost->GetController(OuterGraph)))
179                   Вызывает AnimNextController->RefreshSharedVariableNode(GetFName(), RigVMAsset.GetObject()->GetPathName(), ExpectedStructVariableName, *Property->GetCPPType(), const_cast<UObject*>(PropertyParamType.GetValueTypeObject()), false, true, false )
183             Иначе
186               Вызывает UE_LOGF(LogAnimation, Warning, "Unable to find struct FProperty with expected name: %ls, type: %ls in %ls, SharedVariableNode will be invalidated", *ExpectedVariableName.ToString(), *ExpectedVariableType.ToString(), *RigVMAsset.GetObject()->GetPathName())
188               Если (UAnimNextControllerBase* AnimNextController = Cast<UAnimNextControllerBase>(OuterHost->GetController(OuterGraph)))
190                 Вызывает AnimNextController->RefreshSharedVariableNode(GetFName(), RigVMAsset.GetObject()->GetPathName(), ExpectedStructVariableName, *RigVMTypeUtils::GetWildCardCPPTypeName().ToString(), RigVMTypeUtils::GetWildCardCPPTypeObject(), false, true, false )
194           Иначе
196             Вызывает UE_LOGF(LogAnimation, Warning, "Unable to find RigVMAsset for %ls when trying to resolve SharedVariable node source", *GetPathName())
198             Если (UAnimNextControllerBase* AnimNextController = Cast<UAnimNextControllerBase>(OuterHost->GetController(OuterGraph)))
200               Вызывает AnimNextController->RefreshSharedVariableNode(GetFName(), TEXT(""), ExpectedVariableName, *RigVMTypeUtils::GetWildCardCPPTypeName().ToString(), RigVMTypeUtils::GetWildCardCPPTypeObject(), false, true, false )
204           Выходит из ближайшего цикла или switch — break;
205         Ветка default
207           Вызывает checkNoEntry()
209           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-342541"></a>

## UUAFSharedVariableNode::PostLoad::__anon0160f5b00102

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextSharedVariableNode.cpp, строка 51 · function

```
UUAFSharedVariableNode::PostLoad::__anon0160f5b00102(const UUAFRigVMAssetEditorData::FVariableInfo& VariableInfo)
```

Лямбда AST · строки 51–51

```
51 Захват лямбды — [SearchGuid = CachedGuid]
51 Возвращает VariableInfo.StableGuid == SearchGuid
```

<a id="sym-342542"></a>

## UUAFSharedVariableNode::PostLoad::__anon0160f5b00202

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextSharedVariableNode.cpp, строка 68 · function

```
UUAFSharedVariableNode::PostLoad::__anon0160f5b00202(const UUAFRigVMAssetEditorData::FVariableInfo& VariableInfo)
```

Лямбда AST · строки 68–68

```
68 Захват лямбды — [ExpectedVariableName]
68 Возвращает VariableInfo.Name == ExpectedVariableName
```

<a id="sym-342543"></a>

## UUAFSharedVariableNode::Serialize

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextSharedVariableNode.cpp, строка 215 · function

```
void UUAFSharedVariableNode::Serialize(FArchive & Ar)
```

AST · строки 215–219

```
217 Вызывает Super::Serialize(Ar)
218 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
```

<a id="sym-342544"></a>

## UUAFSharedVariableNode::UpdateCachedVariableGUID

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextSharedVariableNode.cpp, строка 221 · function

```
void UUAFSharedVariableNode::UpdateCachedVariableGUID()
```

AST · строки 221–291

```
223 Вызывает CachedGuid.Invalidate()
225 Выбор ветви — switch (Type)
227   Ветка EAnimNextSharedVariablesType::Asset
229     Если (Asset)
231       Объявляет — const UUAFSharedVariables_EditorData* EditorData = UE::UAF::UncookedOnly::FUtils::GetEditorData<const UUAFSharedVariables_EditorData>(Asset.Get());
233       Если (const IUAFRigVMVariableInterface* VariableInterface = EditorData != nullptr ? Cast<IUAFRigVMVariableInterface>(EditorData->FindEntry(GetVariableName())) : nullptr)
235         Записывает в CachedGuid значение VariableInterface->GetGuid()
237       Иначе
239         Вызывает UE_LOGF(LogAnimation, Warning, "Unable to generate GUID for %ls as Asset %ls does not contain variable %ls", *GetPathName(), *Asset->GetPathName(), *GetVariableName().ToString())
242     Иначе
244       Вызывает UE_LOGF(LogAnimation, Warning, "Unable to generate GUID for %ls as Asset is invalid", *GetPathName())
247     Выходит из ближайшего цикла или switch — break;
248   Ветка EAnimNextSharedVariablesType::Struct
250     Если (Struct)
252       Если (const FProperty* Property = Struct->FindPropertyByName(GetVariableName()))
254         Записывает в CachedGuid значение UE::UAF::UncookedOnly::FUtils::GenerateScriptStructPropertyGUID(Property)
256       Иначе
258         Вызывает UE_LOGF(LogAnimation, Warning, "Unable to generate GUID for %ls as Struct %ls does not contain variable %ls", *GetPathName(), *Struct->GetPathName(), *GetVariableName().ToString())
261     Иначе
263       Вызывает UE_LOGF(LogAnimation, Warning, "Unable to generate GUID for %ls as Struct is invalid", *GetPathName())
266     Выходит из ближайшего цикла или switch — break;
267   Ветка EAnimNextSharedVariablesType::RigVMAsset
269     Если (RigVMAsset)
271       Если (const FProperty* Property = RigVMAsset->FindGeneratedPropertyByName(GetVariableName()))
273         Записывает в CachedGuid значение UE::UAF::UncookedOnly::FUtils::GenerateScriptStructPropertyGUID(Property)
275       Иначе
277         Вызывает UE_LOGF(LogAnimation, Warning, "Unable to generate GUID for %ls as RigVMAsset %ls does not contain variable %ls", *GetPathName(), RigVMAsset.GetObject() ? *RigVMAsset.GetObject()->GetPathName() : TEXT("Invalid Asset Object"), *GetVariableName().ToString())
280     Иначе
282       Вызывает UE_LOGF(LogAnimation, Warning, "Unable to generate GUID for %ls as RigVMAsset is invalid", *GetPathName())
285     Выходит из ближайшего цикла или switch — break;
286   Ветка default
288     Вызывает checkNoEntry()
```

<a id="sym-342545"></a>

## UUAFSharedVariableNode::GetNodeSubTitle

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextSharedVariableNode.cpp, строка 293 · function

```
FString UUAFSharedVariableNode::GetNodeSubTitle() const
```

AST · строки 293–303

```
295 Выбор ветви — switch (Type)
297   Ветка EAnimNextSharedVariablesType::Asset
298     Возвращает Asset ? Asset->GetFName().ToString() : FString()
299   Ветка EAnimNextSharedVariablesType::Struct
300     Возвращает Struct ? Struct->GetDisplayNameText().ToString(): FString()
302 Возвращает FString()
```

<a id="sym-342546"></a>

## UE::UAF::UncookedOnly::FModule::StartupModule

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextUncookedOnlyModule.cpp, строка 20 · function

```
void UE::UAF::UncookedOnly::FModule::StartupModule()
```

AST · строки 20–30

```
22 Вызывает RegisterVariableBindingType("/Script/UAFUncookedOnly.AnimNextUniversalObjectLocatorBindingData", MakeShared<FUniversalObjectLocatorBindingType>())
25 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
26 Объявляет — FMessageLogInitializationOptions LogInitOptions;
27 Записывает в LogInitOptions.bShowInLogWindow значение false
28 Записывает в LogInitOptions.MaxPageCount значение 10
29 Вызывает MessageLogModule.RegisterLogListing("AnimNextCompilerResults", LOCTEXT("CompilerResults", "UAF Compiler Results"), LogInitOptions)
```

<a id="sym-342547"></a>

## UE::UAF::UncookedOnly::FModule::ShutdownModule

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextUncookedOnlyModule.cpp, строка 32 · function

```
void UE::UAF::UncookedOnly::FModule::ShutdownModule()
```

AST · строки 32–40

```
34 Если (FMessageLogModule* MessageLogModule = FModuleManager::GetModulePtr<FMessageLogModule>("MessageLog"))
36   Вызывает MessageLogModule->UnregisterLogListing("AnimNextCompilerResults")
39 Вызывает UnregisterVariableBindingType("/Script/UAFUncookedOnly.AnimNextUniversalObjectLocatorBindingData")
```

<a id="sym-342548"></a>

## UE::UAF::UncookedOnly::FModule::RegisterVariableBindingType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextUncookedOnlyModule.cpp, строка 42 · function

```
void UE::UAF::UncookedOnly::FModule::RegisterVariableBindingType(FName InStructName,TSharedPtr<IVariableBindingType> InType)
```

Передаёт управление VariableBindingTypes.Add с аргументами InStructName, InType. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает VariableBindingTypes.Add(InStructName, InType)
```

<a id="sym-342549"></a>

## UE::UAF::UncookedOnly::FModule::UnregisterVariableBindingType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextUncookedOnlyModule.cpp, строка 47 · function

```
void UE::UAF::UncookedOnly::FModule::UnregisterVariableBindingType(FName InStructName)
```

Передаёт управление VariableBindingTypes.Remove с аргументами InStructName. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает VariableBindingTypes.Remove(InStructName)
```

<a id="sym-342550"></a>

## UE::UAF::UncookedOnly::FModule::FindVariableBindingType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextUncookedOnlyModule.cpp, строка 52 · function

```
TSharedPtr<IVariableBindingType> UE::UAF::UncookedOnly::FModule::FindVariableBindingType(const UScriptStruct * InStruct) const
```

AST · строки 52–55

```
54 Возвращает VariableBindingTypes.FindRef(*InStruct->GetPathName())
```

<a id="sym-342551"></a>

## UE::UAF::UncookedOnly::FModule::GetVariableGuidByName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextUncookedOnlyModule.cpp, строка 58 · function

```
FGuid UE::UAF::UncookedOnly::FModule::GetVariableGuidByName(const FName InName,const UObject * InObject) const
```

AST · строки 58–110

```
60 Объявляет — FGuid Guid;
62 Если (InObject)
64   Вызывает const_cast<UObject*>(InObject)->ConditionalPreload()
66   Объявляет — auto GetGuidFromEditorData = [InName, &Guid](const UUAFRigVMAssetEditorData* EditorData) { if (UAnimNextVariableEntry* VariableEntry = Cast<UAnimNextVariableEntry>(EditorData->FindEntry(InName))) { Guid = VariableEntry->GetGuid(); } };
74   Если (const UUAFRigVMAsset* Asset = Cast<UUAFRigVMAsset>(InObject))
76     Вызывает GetGuidFromEditorData(FUtils::GetEditorData<UUAFRigVMAssetEditorData>(Asset))
78   Иначе
78     Если (const UUAFRigVMAssetEditorData* EditorData = Cast<UUAFRigVMAssetEditorData>(InObject))
80       Вызывает GetGuidFromEditorData(EditorData)
82     Иначе
82       Если (const UScriptStruct* Struct = Cast<UScriptStruct>(InObject))
84         Объявляет — const FName RedirectedName = FProperty::FindRedirectedPropertyName(Struct, InName);
85         Если (const FProperty* FoundProperty = Struct->FindPropertyByName(RedirectedName != NAME_None ? RedirectedName : InName))
87           Записывает в Guid значение FUtils::GenerateScriptStructPropertyGUID(FoundProperty)
90       Иначе
90         Если (const IRigVMRuntimeAssetInterface* RigVMRuntimeAssetInterface = Cast<IRigVMRuntimeAssetInterface>(InObject))
93           Если (const FProperty* Property = RigVMRuntimeAssetInterface->FindGeneratedPropertyByName(InName))
95             Записывает в Guid значение FGuid::NewDeterministicGuid(Property->GetPathName())
98         Иначе
98           Если (const IRigVMEditorAssetInterface* EditorAssetInterface = Cast<IRigVMEditorAssetInterface>(InObject))
101             Если (const FProperty* Property = EditorAssetInterface->GetRuntimeAssetInterface()->FindGeneratedPropertyByName(InName))
103               Записывает в Guid значение FGuid::NewDeterministicGuid(Property->GetPathName())
109 Возвращает Guid
```

<a id="sym-342552"></a>

## UE::UAF::UncookedOnly::FModule::GetVariableGuidByName::__anon0b2d072d0102

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextUncookedOnlyModule.cpp, строка 67 · function

```
UE::UAF::UncookedOnly::FModule::GetVariableGuidByName::__anon0b2d072d0102(const UUAFRigVMAssetEditorData* EditorData)
```

Лямбда AST · строки 67–72

```
66 Захват лямбды — [InName, &Guid]
68 Если (UAnimNextVariableEntry* VariableEntry = Cast<UAnimNextVariableEntry>(EditorData->FindEntry(InName)))
70   Записывает в Guid значение VariableEntry->GetGuid()
```

<a id="sym-342553"></a>

## UE::UAF::UncookedOnly::GetVariableNameByGuidRigVMRuntimeAsset

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextUncookedOnlyModule.cpp, строка 112 · function

```
FName UE::UAF::UncookedOnly::GetVariableNameByGuidRigVMRuntimeAsset(const FGuid InGuid,const IRigVMRuntimeAssetInterface * RigVMRuntimeAssetInterface)
```

AST · строки 112–131

```
114 Вызывает check(RigVMRuntimeAssetInterface)
118 Объявляет — TArray<FRigVMExternalVariable> Variables = const_cast<IRigVMRuntimeAssetInterface*>(RigVMRuntimeAssetInterface)->GetExternalVariables();
119 Объявляет — FRigVMExternalVariable* FoundVariable = Variables.FindByPredicate( [InGuid](const FRigVMExternalVariable& ItSearch) { FGuid CompareGuid = ItSearch.GetProperty() != nullptr ? FGuid::NewDeterministicGuid(ItSearch.GetProperty()->GetPathName()) : FGuid(); return CompareGuid == InGuid; });
125 Если (FoundVariable != nullptr)
127   Возвращает FoundVariable->GetName()
130 Возвращает NAME_None
```

<a id="sym-342554"></a>

## UE::UAF::UncookedOnly::GetVariableNameByGuidRigVMRuntimeAsset::__anon0b2d072d0202

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextUncookedOnlyModule.cpp, строка 120 · function

```
UE::UAF::UncookedOnly::GetVariableNameByGuidRigVMRuntimeAsset::__anon0b2d072d0202(const FRigVMExternalVariable& ItSearch)
```

Лямбда AST · строки 120–123

```
119 Захват лямбды — [InGuid]
121 Объявляет — FGuid CompareGuid = ItSearch.GetProperty() != nullptr ? FGuid::NewDeterministicGuid(ItSearch.GetProperty()->GetPathName()) : FGuid();
122 Возвращает CompareGuid == InGuid
```

<a id="sym-342555"></a>

## UE::UAF::UncookedOnly::FModule::GetVariableNameByGuid

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextUncookedOnlyModule.cpp, строка 133 · function

```
FName UE::UAF::UncookedOnly::FModule::GetVariableNameByGuid(const FGuid InGuid,const UObject * InObject) const
```

AST · строки 133–193

```
135 Объявляет — auto GetNameFromEditorData = [InGuid](const UUAFRigVMAssetEditorData* EditorData)-> FName { const UAnimNextVariableEntry* Entry = nullptr; EditorData->ForEachEntryOfType<UAnimNextVariableEntry>([InGuid, &Entry](const UAnimNextVariableEntry* VariableEntry) { if (VariableEntry->GetGuid() == InGuid) { Entry = VariableEntry; return false; } return true; }); return Entry ? Entry->GetVariableName() : NAME_None; };
153 Если (InObject)
155   Вызывает const_cast<UObject*>(InObject)->ConditionalPreload()
157   Если (const UUAFRigVMAsset* Asset = Cast<UUAFRigVMAsset>(InObject))
159     Возвращает GetNameFromEditorData(FUtils::GetEditorData<UUAFRigVMAssetEditorData>(Asset))
161   Иначе
161     Если (const UUAFRigVMAssetEditorData* EditorData = Cast<UUAFRigVMAssetEditorData>(InObject))
163       Возвращает GetNameFromEditorData(EditorData)
165     Иначе
165       Если (const UScriptStruct* Struct = Cast<UScriptStruct>(InObject))
168         Цикл — for (TFieldIterator<FProperty> PropertyIt(Struct); PropertyIt; ++PropertyIt)
170           Объявляет — const FGuid PropertyGuid = FUtils::GenerateScriptStructPropertyGUID(*PropertyIt);
171           Если (PropertyGuid == InGuid)
173             Возвращает PropertyIt->GetFName()
177       Иначе
177         Если (const UBlueprintGeneratedClass* BpGenerated = Cast<UBlueprintGeneratedClass>(InObject))
179           Возвращает BpGenerated->FindBlueprintPropertyNameFromGuid(InGuid)
181         Иначе
181           Если (const IRigVMRuntimeAssetInterface* RigVMRuntimeAssetInterface = Cast<IRigVMRuntimeAssetInterface>(InObject))
183             Возвращает GetVariableNameByGuidRigVMRuntimeAsset(InGuid, RigVMRuntimeAssetInterface)
185           Иначе
185             Если (const IRigVMEditorAssetInterface* RigVMEditorAssetInterface = Cast<IRigVMEditorAssetInterface>(InObject))
188               Возвращает GetVariableNameByGuidRigVMRuntimeAsset(InGuid, RigVMEditorAssetInterface->GetRuntimeAssetInterface().GetInterface())
192 Возвращает NAME_None
```

<a id="sym-342556"></a>

## UE::UAF::UncookedOnly::FModule::GetVariableNameByGuid::__anon0b2d072d0302

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextUncookedOnlyModule.cpp, строка 136 · function

```
FName UE::UAF::UncookedOnly::FModule::GetVariableNameByGuid::__anon0b2d072d0302(const UUAFRigVMAssetEditorData* EditorData)
```

Лямбда AST · строки 136–150

```
135 Захват лямбды — [InGuid]
137 Объявляет — const UAnimNextVariableEntry* Entry = nullptr;
138 Вызывает EditorData->ForEachEntryOfType<UAnimNextVariableEntry>([InGuid, &Entry](const UAnimNextVariableEntry* VariableEntry) { if (VariableEntry->GetGuid() == InGuid) { Entry = VariableEntry; return false; } return true; })
149 Возвращает Entry ? Entry->GetVariableName() : NAME_None
```

<a id="sym-342557"></a>

## UE::UAF::UncookedOnly::FModule::GetVariableNameByGuid::__anon0b2d072d0302::__anon0b2d072d0402

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextUncookedOnlyModule.cpp, строка 139 · function

```
UE::UAF::UncookedOnly::FModule::GetVariableNameByGuid::__anon0b2d072d0302::__anon0b2d072d0402(const UAnimNextVariableEntry* VariableEntry)
```

Лямбда AST · строки 139–147

```
138 Захват лямбды — [InGuid, &Entry]
140 Если (VariableEntry->GetGuid() == InGuid)
142   Записывает в Entry значение VariableEntry
143   Возвращает false
146 Возвращает true
```

<a id="sym-342558"></a>

## UE::UAF::UncookedOnly::FModule::GetExternalVariablesForAsset

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextUncookedOnlyModule.cpp, строка 195 · function

```
void UE::UAF::UncookedOnly::FModule::GetExternalVariablesForAsset(const UUAFRigVMAsset * InAsset,TArray<FRigVMExternalVariable> & OutVariables) const
```

AST · строки 195–198

```
197 Вызывает FUtils::GetExternalVariables(FUtils::GetEditorData<UUAFRigVMAssetEditorData>(InAsset), OutVariables)
```

<a id="sym-342559"></a>

## UE::UAF::UncookedOnly::FModule::DoesAssetVariablesRequireCompilation

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextUncookedOnlyModule.cpp, строка 200 · function

```
bool UE::UAF::UncookedOnly::FModule::DoesAssetVariablesRequireCompilation(const UUAFRigVMAsset * InAsset) const
```

AST · строки 200–208

```
202 Объявляет — UUAFRigVMAssetEditorData* EditorData = FUtils::GetEditorData<UUAFRigVMAssetEditorData>(InAsset);
204 Объявляет — const bool bNeedsCompilation = !EditorData->bIsCompiling && (EditorData->bVMRecompilationRequired || EditorData->bVMRecompilationRequested);
205 Объявляет — const bool bVariablesNotYetCompiled = EditorData->bIsCompiling && !EditorData->bHasCompiledVariables;
207 Возвращает bNeedsCompilation || bVariablesNotYetCompiled
```

<a id="sym-342560"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextUncookedOnlyModule.cpp, строка 214 · prototype

```
IMPLEMENT_MODULE(UE::UAF::UncookedOnly::FModule,UAFUncookedOnly)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-342561"></a>

## UE::UAF::UncookedOnly::FModule::StartupModule

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextUncookedOnlyModule.h, строка 20 · prototype

```
void UE::UAF::UncookedOnly::FModule::StartupModule()
```

[Разбор связанной реализации](symbols-0343.md#sym-342546)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-342562"></a>

## UE::UAF::UncookedOnly::FModule::ShutdownModule

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextUncookedOnlyModule.h, строка 21 · prototype

```
void UE::UAF::UncookedOnly::FModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0343.md#sym-342547)

<a id="sym-342563"></a>

## UE::UAF::UncookedOnly::FModule::RegisterVariableBindingType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextUncookedOnlyModule.h, строка 24 · prototype

```
void UE::UAF::UncookedOnly::FModule::RegisterVariableBindingType(FName InStructName,TSharedPtr<IVariableBindingType> InType)
```

[Разбор связанной реализации](symbols-0343.md#sym-342548)

Комментарий исходника

```
IAnimNextUncookedOnlyModule interface
```

<a id="sym-342564"></a>

## UE::UAF::UncookedOnly::FModule::UnregisterVariableBindingType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextUncookedOnlyModule.h, строка 25 · prototype

```
void UE::UAF::UncookedOnly::FModule::UnregisterVariableBindingType(FName InStructName)
```

[Разбор связанной реализации](symbols-0343.md#sym-342549)

<a id="sym-342565"></a>

## UE::UAF::UncookedOnly::FModule::FindVariableBindingType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextUncookedOnlyModule.h, строка 26 · prototype

```
TSharedPtr<IVariableBindingType> UE::UAF::UncookedOnly::FModule::FindVariableBindingType(const UScriptStruct * InInstanceIdStruct) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342550)

<a id="sym-342566"></a>

## UE::UAF::UncookedOnly::FModule::GetVariableGuidByName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextUncookedOnlyModule.h, строка 28 · prototype

```
FGuid UE::UAF::UncookedOnly::FModule::GetVariableGuidByName(const FName InName,const UObject * InObject) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342551)

<a id="sym-342567"></a>

## UE::UAF::UncookedOnly::FModule::GetVariableNameByGuid

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextUncookedOnlyModule.h, строка 29 · prototype

```
FName UE::UAF::UncookedOnly::FModule::GetVariableNameByGuid(const FGuid InGuid,const UObject * InObject) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342555)

<a id="sym-342568"></a>

## UE::UAF::UncookedOnly::FModule::GetExternalVariablesForAsset

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextUncookedOnlyModule.h, строка 31 · prototype

```
void UE::UAF::UncookedOnly::FModule::GetExternalVariablesForAsset(const UUAFRigVMAsset * InAsset,TArray<FRigVMExternalVariable> & OutVariables) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342558)

<a id="sym-342569"></a>

## UE::UAF::UncookedOnly::FModule::DoesAssetVariablesRequireCompilation

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/AnimNextUncookedOnlyModule.h, строка 32 · prototype

```
bool UE::UAF::UncookedOnly::FModule::DoesAssetVariablesRequireCompilation(const UUAFRigVMAsset * InAsset) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342559)

<a id="sym-342570"></a>

## FAnimNextGetFunctionHeaderCompileContext::FAnimNextGetFunctionHeaderCompileContext

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Compilation/AnimNextGetFunctionHeaderCompileContext.cpp, строка 5 · function

```
FAnimNextGetFunctionHeaderCompileContext::FAnimNextGetFunctionHeaderCompileContext(FAnimNextRigVMAssetCompileContext & InCompilerContext)
```

AST · строки 5–8

```
6 Инициализирует — : CompilerContext(InCompilerContext)
7 Пустое тело функции.
```

<a id="sym-342571"></a>

## FAnimNextGetFunctionHeaderCompileContext::GetFunctionHeaders

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Compilation/AnimNextGetFunctionHeaderCompileContext.cpp, строка 10 · function

```
const TArray<FAnimNextProgrammaticFunctionHeader> & FAnimNextGetFunctionHeaderCompileContext::GetFunctionHeaders() const
```

Границы Ctags · строки 10–13

```
12 Возвращает CompilerContext.FunctionHeaders
```

<a id="sym-342572"></a>

## FAnimNextGetFunctionHeaderCompileContext::AddUniqueFunctionHeader

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Compilation/AnimNextGetFunctionHeaderCompileContext.cpp, строка 15 · function

```
void FAnimNextGetFunctionHeaderCompileContext::AddUniqueFunctionHeader(const FAnimNextProgrammaticFunctionHeader & InFunctionHeader)
```

Передаёт управление CompilerContext.FunctionHeaders.AddUnique с аргументами InFunctionHeader. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает CompilerContext.FunctionHeaders.AddUnique(InFunctionHeader)
```

<a id="sym-342573"></a>

## FAnimNextGetFunctionHeaderCompileContext::GetOwningAssetEditorData

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Compilation/AnimNextGetFunctionHeaderCompileContext.cpp, строка 20 · function

```
const UUAFRigVMAssetEditorData * FAnimNextGetFunctionHeaderCompileContext::GetOwningAssetEditorData() const
```

AST · строки 20–23

```
22 Возвращает CompilerContext.OwningAssetEditorData
```

<a id="sym-342574"></a>

## FAnimNextGetGraphCompileContext::FAnimNextGetGraphCompileContext

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Compilation/AnimNextGetGraphCompileContext.cpp, строка 5 · function

```
FAnimNextGetGraphCompileContext::FAnimNextGetGraphCompileContext(FAnimNextRigVMAssetCompileContext & InCompilerContext)
```

AST · строки 5–8

```
6 Инициализирует — : CompilerContext(InCompilerContext)
7 Пустое тело функции.
```

<a id="sym-342575"></a>

## FAnimNextGetGraphCompileContext::GetFunctionHeaders

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Compilation/AnimNextGetGraphCompileContext.cpp, строка 10 · function

```
const TArray<FAnimNextProgrammaticFunctionHeader> & FAnimNextGetGraphCompileContext::GetFunctionHeaders() const
```

Границы Ctags · строки 10–13

```
12 Возвращает CompilerContext.FunctionHeaders
```

<a id="sym-342576"></a>

## FAnimNextGetGraphCompileContext::GetProgrammaticGraphs

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Compilation/AnimNextGetGraphCompileContext.cpp, строка 15 · function

```
const TArray<URigVMGraph * > & FAnimNextGetGraphCompileContext::GetProgrammaticGraphs() const
```

Границы Ctags · строки 15–18

```
17 Возвращает CompilerContext.ProgrammaticGraphs
```

<a id="sym-342577"></a>

## FAnimNextGetGraphCompileContext::GetMutableProgrammaticGraphs

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Compilation/AnimNextGetGraphCompileContext.cpp, строка 20 · function

```
TArray<URigVMGraph * > & FAnimNextGetGraphCompileContext::GetMutableProgrammaticGraphs()
```

Границы Ctags · строки 20–23

```
22 Возвращает CompilerContext.ProgrammaticGraphs
```

<a id="sym-342578"></a>

## FAnimNextGetGraphCompileContext::GetOwningAssetEditorData

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Compilation/AnimNextGetGraphCompileContext.cpp, строка 25 · function

```
const UUAFRigVMAssetEditorData * FAnimNextGetGraphCompileContext::GetOwningAssetEditorData() const
```

AST · строки 25–28

```
27 Возвращает CompilerContext.OwningAssetEditorData
```

<a id="sym-342579"></a>

## FAnimNextGetVariableCompileContext::FAnimNextGetVariableCompileContext

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Compilation/AnimNextGetVariableCompileContext.cpp, строка 5 · function

```
FAnimNextGetVariableCompileContext::FAnimNextGetVariableCompileContext(FAnimNextRigVMAssetCompileContext & InCompilerContext)
```

AST · строки 5–8

```
6 Инициализирует — : CompilerContext(InCompilerContext)
7 Пустое тело функции.
```

<a id="sym-342580"></a>

## FAnimNextGetVariableCompileContext::GetFunctionHeaders

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Compilation/AnimNextGetVariableCompileContext.cpp, строка 10 · function

```
const TArray<FAnimNextProgrammaticFunctionHeader> & FAnimNextGetVariableCompileContext::GetFunctionHeaders() const
```

Границы Ctags · строки 10–13

```
12 Возвращает CompilerContext.FunctionHeaders
```

<a id="sym-342581"></a>

## FAnimNextGetVariableCompileContext::GetProgrammaticVariables

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Compilation/AnimNextGetVariableCompileContext.cpp, строка 15 · function

```
const TArray<FAnimNextProgrammaticVariable> & FAnimNextGetVariableCompileContext::GetProgrammaticVariables() const
```

Границы Ctags · строки 15–18

```
17 Возвращает CompilerContext.ProgrammaticVariables
```

<a id="sym-342582"></a>

## FAnimNextGetVariableCompileContext::GetMutableProgrammaticVariables

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Compilation/AnimNextGetVariableCompileContext.cpp, строка 20 · function

```
TArray<FAnimNextProgrammaticVariable> & FAnimNextGetVariableCompileContext::GetMutableProgrammaticVariables()
```

Границы Ctags · строки 20–23

```
22 Возвращает CompilerContext.ProgrammaticVariables
```

<a id="sym-342583"></a>

## FAnimNextGetVariableCompileContext::GetOwningAssetEditorData

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Compilation/AnimNextGetVariableCompileContext.cpp, строка 25 · function

```
const UUAFRigVMAssetEditorData * FAnimNextGetVariableCompileContext::GetOwningAssetEditorData() const
```

AST · строки 25–28

```
27 Возвращает CompilerContext.OwningAssetEditorData
```

<a id="sym-342584"></a>

## FAnimNextGetVariableCompileContext::GetAssetCompileContext

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Compilation/AnimNextGetVariableCompileContext.cpp, строка 30 · function

```
const FAnimNextRigVMAssetCompileContext & FAnimNextGetVariableCompileContext::GetAssetCompileContext() const
```

Границы Ctags · строки 30–33

```
32 Возвращает CompilerContext
```

<a id="sym-342585"></a>

## FAnimNextProcessGraphCompileContext::FAnimNextProcessGraphCompileContext

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Compilation/AnimNextProcessGraphCompileContext.cpp, строка 5 · function

```
FAnimNextProcessGraphCompileContext::FAnimNextProcessGraphCompileContext(FAnimNextRigVMAssetCompileContext & InCompilerContext)
```

AST · строки 5–8

```
6 Инициализирует — : CompilerContext(InCompilerContext)
7 Пустое тело функции.
```

<a id="sym-342586"></a>

## FAnimNextProcessGraphCompileContext::GetAllGraphs

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Compilation/AnimNextProcessGraphCompileContext.cpp, строка 10 · function

```
const TArray<URigVMGraph * > & FAnimNextProcessGraphCompileContext::GetAllGraphs() const
```

Границы Ctags · строки 10–13

```
12 Возвращает CompilerContext.AllGraphs
```

<a id="sym-342587"></a>

## FAnimNextProcessGraphCompileContext::GetMutableAllGraphs

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Compilation/AnimNextProcessGraphCompileContext.cpp, строка 15 · function

```
TArray<URigVMGraph * > & FAnimNextProcessGraphCompileContext::GetMutableAllGraphs()
```

Границы Ctags · строки 15–18

```
17 Возвращает CompilerContext.AllGraphs
```

<a id="sym-342588"></a>

## FAnimNextProcessGraphCompileContext::GetOwningAssetEditorData

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Compilation/AnimNextProcessGraphCompileContext.cpp, строка 20 · function

```
const UUAFRigVMAssetEditorData * FAnimNextProcessGraphCompileContext::GetOwningAssetEditorData() const
```

AST · строки 20–23

```
22 Возвращает CompilerContext.OwningAssetEditorData
```

<a id="sym-342589"></a>

## FAnimNextRigVMAssetCompileContext::Message

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Compilation/AnimNextRigVMAssetCompileContext.cpp, строка 7 · function

```
void FAnimNextRigVMAssetCompileContext::Message(TSharedRef<FTokenizedMessage> InMessage) const
```

AST · строки 7–11

```
9 Вызывает check(OwningAssetEditorData)
10 Вызывает OwningAssetEditorData->HandleMessageFromCompiler(InMessage)
```

<a id="sym-342590"></a>

## FAnimNextRigVMAssetCompileContext::Message

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Compilation/AnimNextRigVMAssetCompileContext.cpp, строка 13 · function

```
void FAnimNextRigVMAssetCompileContext::Message(EMessageSeverity::Type Severity,UObject * Object,const FText & Message) const
```

AST · строки 13–17

```
15 Вызывает check(OwningAssetEditorData)
16 Вызывает OwningAssetEditorData->HandleReportFromCompiler(Severity, Object, Message.ToString())
```

<a id="sym-342591"></a>

## UAnimNextCategoryEntry::Initialize

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextCategoryEntry.cpp, строка 8 · function

```
void UAnimNextCategoryEntry::Initialize(UUAFRigVMAssetEditorData * InEditorData)
```

Передаёт управление Super::Initialize с аргументами InEditorData. Сам вызов записан как отдельная инструкция.

AST · строки 8–11

```
10 Вызывает Super::Initialize(InEditorData)
```

<a id="sym-342592"></a>

## UAnimNextCategoryEntry::SetEntryName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextCategoryEntry.cpp, строка 13 · function

```
void UAnimNextCategoryEntry::SetEntryName(FName InName,bool bSetupUndoRedo)
```

AST · строки 13–22

```
15 Если (bSetupUndoRedo)
17   Вызывает Modify()
20 Записывает в CategoryName значение InName
21 Вызывает BroadcastModified(EAnimNextEditorDataNotifType::EntryRenamed)
```

<a id="sym-342593"></a>

## UAnimNextEventGraphEntry::GetDisplayName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextEventGraphEntry.cpp, строка 12 · function

```
FText UAnimNextEventGraphEntry::GetDisplayName() const
```

Возвращает результат FText::FromName с аргументами GraphName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает FText::FromName(GraphName)
```

<a id="sym-342594"></a>

## UAnimNextEventGraphEntry::GetDisplayNameTooltip

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextEventGraphEntry.cpp, строка 17 · function

```
FText UAnimNextEventGraphEntry::GetDisplayNameTooltip() const
```

Возвращает результат FText::FromName с аргументами GraphName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает FText::FromName(GraphName)
```

<a id="sym-342595"></a>

## UAnimNextEventGraphEntry::SetEntryName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextEventGraphEntry.cpp, строка 22 · function

```
void UAnimNextEventGraphEntry::SetEntryName(FName InName,bool bSetupUndoRedo)
```

AST · строки 22–32

```
24 Если (bSetupUndoRedo)
26   Вызывает Modify()
29 Записывает в GraphName значение InName
31 Вызывает BroadcastModified(EAnimNextEditorDataNotifType::EntryRenamed)
```

<a id="sym-342596"></a>

## UAnimNextEventGraphEntry::GetGraphName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextEventGraphEntry.cpp, строка 34 · function

```
const FName & UAnimNextEventGraphEntry::GetGraphName() const
```

Границы Ctags · строки 34–37

```
36 Возвращает GraphName
```

<a id="sym-342597"></a>

## UAnimNextEventGraphEntry::GetRigVMGraph

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextEventGraphEntry.cpp, строка 39 · function

```
URigVMGraph * UAnimNextEventGraphEntry::GetRigVMGraph() const
```

AST · строки 39–42

```
41 Возвращает Graph
```

<a id="sym-342598"></a>

## UAnimNextEventGraphEntry::GetEdGraph

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextEventGraphEntry.cpp, строка 44 · function

```
URigVMEdGraph * UAnimNextEventGraphEntry::GetEdGraph() const
```

AST · строки 44–47

```
46 Возвращает EdGraph
```

<a id="sym-342599"></a>

## UAnimNextEventGraphEntry::SetRigVMGraph

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextEventGraphEntry.cpp, строка 49 · function

```
void UAnimNextEventGraphEntry::SetRigVMGraph(URigVMGraph * InGraph)
```

Выполняет присваивание Graph из InGraph. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–52

```
51 Записывает в Graph значение InGraph
```

<a id="sym-342600"></a>

## UAnimNextEventGraphEntry::SetEdGraph

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextEventGraphEntry.cpp, строка 54 · function

```
void UAnimNextEventGraphEntry::SetEdGraph(URigVMEdGraph * InGraph)
```

AST · строки 54–57

```
56 Записывает в EdGraph значение CastChecked<UAnimNextEdGraph>(InGraph, ECastCheckedType::NullAllowed)
```

<a id="sym-342601"></a>

## UUAFRigVMAssetEntry::Initialize

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextRigVMAssetEntry.cpp, строка 11 · function

```
void UUAFRigVMAssetEntry::Initialize(UUAFRigVMAssetEditorData * InEditorData)
```

AST · строки 11–15

```
13 Вызывает InEditorData->RigVMGraphModifiedEvent.RemoveAll(this)
14 Вызывает InEditorData->RigVMGraphModifiedEvent.AddUObject(this, &UUAFRigVMAssetEntry::HandleRigVMGraphModifiedEvent)
```

<a id="sym-342602"></a>

## UUAFRigVMAssetEntry::IsAsset

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextRigVMAssetEntry.cpp, строка 17 · function

```
bool UUAFRigVMAssetEntry::IsAsset() const
```

AST · строки 17–22

```
21 Возвращает IsPackageExternal() && !GetPackage()->HasAnyFlags(RF_Transient) && !HasAnyFlags(RF_Transient | RF_ClassDefaultObject)
```

<a id="sym-342603"></a>

## UUAFRigVMAssetEntry::PostEditChangeProperty

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextRigVMAssetEntry.cpp, строка 26 · function

```
void UUAFRigVMAssetEntry::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 26–31

```
28 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
30 Вызывает BroadcastModified(EAnimNextEditorDataNotifType::PropertyChanged)
```

<a id="sym-342604"></a>

## UUAFRigVMAssetEntry::PostTransacted

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextRigVMAssetEntry.cpp, строка 33 · function

```
void UUAFRigVMAssetEntry::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

AST · строки 33–41

```
35 Вызывает Super::PostTransacted(TransactionEvent)
37 Если (TransactionEvent.GetEventType() == ETransactionObjectEventType::UndoRedo)
39   Вызывает BroadcastModified(EAnimNextEditorDataNotifType::UndoRedo)
```

<a id="sym-342605"></a>

## UUAFRigVMAssetEntry::PostEditUndo

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextRigVMAssetEntry.cpp, строка 43 · function

```
void UUAFRigVMAssetEntry::PostEditUndo()
```

Передаёт управление BroadcastModified с аргументами EAnimNextEditorDataNotifType::UndoRedo. Сам вызов записан как отдельная инструкция.

AST · строки 43–48

```
47 Вызывает BroadcastModified(EAnimNextEditorDataNotifType::UndoRedo)
```

<a id="sym-342606"></a>

## UUAFRigVMAssetEntry::BroadcastModified

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextRigVMAssetEntry.cpp, строка 52 · function

```
void UUAFRigVMAssetEntry::BroadcastModified(EAnimNextEditorDataNotifType InType)
```

AST · строки 52–63

```
54 Если (!IsValid(this))
56   Завершает вызов без значения
59 Если (UUAFRigVMAssetEditorData* EditorData = Cast<UUAFRigVMAssetEditorData>(GetOuter()))
61   Вызывает EditorData->BroadcastModified(InType, this)
```

<a id="sym-342607"></a>

## UUAFSharedVariablesEntry::Serialize

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextSharedVariablesEntry.cpp, строка 21 · function

```
void UUAFSharedVariablesEntry::Serialize(FArchive & Ar)
```

AST · строки 21–42

```
23 Вызывает Super::Serialize(Ar)
25 Ветка препроцессора — #if WITH_EDITORONLY_DATA
26   Если (Ar.IsLoading())
29     Если (Asset)
31       Объявляет — UUAFSharedVariables* NonConstAsset = const_cast<UUAFSharedVariables*>(Asset.Get());
32       Вызывает NonConstAsset->ConditionalPreload()
35     Если (Struct)
37       Объявляет — UScriptStruct* NonConstStruct = const_cast<UScriptStruct*>(Struct.Get());
38       Вызывает NonConstStruct->ConditionalPreload()
```

<a id="sym-342608"></a>

## UUAFSharedVariablesEntry::PostLoad

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextSharedVariablesEntry.cpp, строка 44 · function

```
void UUAFSharedVariablesEntry::PostLoad()
```

AST · строки 44–62

```
46 Вызывает Super::PostLoad()
48 Ветка препроцессора — #if WITH_EDITORONLY_DATA
50   Если (Asset)
52     Объявляет — UUAFSharedVariables* NonConstAsset = const_cast<UUAFSharedVariables*>(Asset.Get());
53     Вызывает NonConstAsset->ConditionalPostLoad()
56   Если (Struct)
58     Объявляет — UScriptStruct* NonConstStruct = const_cast<UScriptStruct*>(Struct.Get());
59     Вызывает NonConstStruct->ConditionalPostLoad()
```

<a id="sym-342609"></a>

## UUAFSharedVariablesEntry::Initialize

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextSharedVariablesEntry.cpp, строка 64 · function

```
void UUAFSharedVariablesEntry::Initialize(UUAFRigVMAssetEditorData * InEditorData)
```

AST · строки 64–86

```
66 Вызывает Super::Initialize(InEditorData)
68 Если (Asset)
70   Объявляет — UUAFSharedVariables_EditorData* EditorData = UE::UAF::UncookedOnly::FUtils::GetEditorData<UUAFSharedVariables_EditorData>(Asset.Get());
71   Вызывает EditorData->ModifiedDelegate.AddUObject(this, &UUAFSharedVariablesEntry::HandleAssetModified)
73   Объявляет — TWeakObjectPtr<UUAFRigVMAssetEditorData> WeakEditorData = EditorData;
74   Вызывает EditorData->RecompileRequiredChangedEvent.AddUObject(this, &UUAFSharedVariablesEntry::HandleAssetRequiresCompilation, WeakEditorData)
76 Иначе
76   Если (Struct)
78     Ветка препроцессора — #if WITH_LIVE_CODING
79       Если (ILiveCodingModule* LiveCoding = FModuleManager::LoadModulePtr<ILiveCodingModule>(LIVE_CODING_MODULE_NAME))
81         Вызывает LiveCoding->GetOnPatchCompleteDelegate().AddUObject(this, &UUAFSharedVariablesEntry::HandlePatchComplete)
```

<a id="sym-342610"></a>

## UUAFSharedVariablesEntry::GetEntryName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextSharedVariablesEntry.cpp, строка 88 · function

```
FName UUAFSharedVariablesEntry::GetEntryName() const
```

AST · строки 88–103

```
90 Выбор ветви — switch (Type)
92   Ветка EAnimNextSharedVariablesType::Asset
93     Возвращает Asset ? Asset->GetFName() : NAME_None
94   Ветка EAnimNextSharedVariablesType::Struct
95     Возвращает Struct ? Struct->GetFName() : NAME_None
96   Ветка EAnimNextSharedVariablesType::RigVMAsset
97     Возвращает RigVMAsset ? RigVMAsset.GetObject()->GetFName() : NAME_None
98   Ветка default
99     Вызывает checkNoEntry()
102 Возвращает NAME_None
```

<a id="sym-342611"></a>

## UUAFSharedVariablesEntry::GetDisplayName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextSharedVariablesEntry.cpp, строка 105 · function

```
FText UUAFSharedVariablesEntry::GetDisplayName() const
```

AST · строки 105–120

```
107 Выбор ветви — switch (Type)
109   Ветка EAnimNextSharedVariablesType::Asset
110     Возвращает Asset ? FText::FromName(Asset->GetFName()) : LOCTEXT("InvalidSharedVariables", "Invalid Shared Variables")
111   Ветка EAnimNextSharedVariablesType::Struct
112     Возвращает Struct ? Struct->GetDisplayNameText() : LOCTEXT("InvalidSharedVariables", "Invalid Shared Variables")
113   Ветка EAnimNextSharedVariablesType::RigVMAsset
114     Возвращает RigVMAsset ? FText::FromName(RigVMAsset.GetObject()->GetFName()) : LOCTEXT("InvalidSharedVariables", "Invalid Shared Variables")
115   Ветка default
116     Вызывает checkNoEntry()
119 Возвращает FText::GetEmpty()
```

<a id="sym-342612"></a>

## UUAFSharedVariablesEntry::GetDisplayNameTooltip

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextSharedVariablesEntry.cpp, строка 122 · function

```
FText UUAFSharedVariablesEntry::GetDisplayNameTooltip() const
```

AST · строки 122–137

```
124 Выбор ветви — switch (Type)
126   Ветка EAnimNextSharedVariablesType::Asset
127     Возвращает Asset ? FText::FromName(Asset->GetFName()) : LOCTEXT("InvalidSharedVariablesTooltip", "Invalid or deleted Shared Variables")
128   Ветка EAnimNextSharedVariablesType::Struct
129     Возвращает Struct ? FText::FromString(Struct->GetPathName()) : LOCTEXT("InvalidSharedVariables", "Invalid Shared Variables")
130   Ветка EAnimNextSharedVariablesType::RigVMAsset
131     Возвращает RigVMAsset ? FText::FromString(RigVMAsset.GetObject()->GetPathName()) : LOCTEXT("InvalidSharedVariables", "Invalid Shared Variables")
132   Ветка default
133     Вызывает checkNoEntry()
136 Возвращает FText::GetEmpty()
```

<a id="sym-342613"></a>

## UUAFSharedVariablesEntry::SetAsset

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextSharedVariablesEntry.cpp, строка 139 · function

```
void UUAFSharedVariablesEntry::SetAsset(const UUAFSharedVariables * InAsset,bool bSetupUndoRedo)
```

AST · строки 139–153

```
141 Вызывает check(InAsset != nullptr)
143 Если (bSetupUndoRedo)
145   Вызывает Modify()
148 Записывает в Type значение EAnimNextSharedVariablesType::Asset
149 Записывает в Asset значение InAsset
150 Записывает в ObjectPath значение FSoftObjectPath(Asset)
151 Записывает в Struct значение nullptr
152 Записывает в RigVMAsset значение nullptr
```

<a id="sym-342614"></a>

## UUAFSharedVariablesEntry::SetRigVMAsset

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextSharedVariablesEntry.cpp, строка 155 · function

```
void UUAFSharedVariablesEntry::SetRigVMAsset(const IRigVMRuntimeAssetInterface * InRigVMAsset,bool bSetupUndoRedo)
```

AST · строки 155–170

```
157 Вызывает check(InRigVMAsset != nullptr)
159 Если (bSetupUndoRedo)
161   Вызывает Modify()
164 Записывает в Type значение EAnimNextSharedVariablesType::RigVMAsset
165 Объявляет — const UObject* Object = Cast<UObject>(InRigVMAsset);
166 Записывает в RigVMAsset значение Object
167 Записывает в ObjectPath значение FSoftObjectPath(Object)
168 Записывает в Struct значение nullptr
169 Записывает в Asset значение nullptr
```

<a id="sym-342615"></a>

## UUAFSharedVariablesEntry::GetAsset

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextSharedVariablesEntry.cpp, строка 172 · function

```
const UUAFSharedVariables * UUAFSharedVariablesEntry::GetAsset() const
```

AST · строки 172–175

```
174 Возвращает Type == EAnimNextSharedVariablesType::Asset ? Asset : nullptr
```

<a id="sym-342616"></a>

## UUAFSharedVariablesEntry::GetObjectPath

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextSharedVariablesEntry.cpp, строка 177 · function

```
FSoftObjectPath UUAFSharedVariablesEntry::GetObjectPath() const
```

AST · строки 177–180

```
179 Возвращает ObjectPath
```

<a id="sym-342617"></a>

## UUAFSharedVariablesEntry::SetStruct

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextSharedVariablesEntry.cpp, строка 182 · function

```
void UUAFSharedVariablesEntry::SetStruct(const UScriptStruct * InStruct,bool bSetupUndoRedo)
```

AST · строки 182–196

```
184 Вызывает check(InStruct != nullptr)
186 Если (bSetupUndoRedo)
188   Вызывает Modify()
191 Записывает в Type значение EAnimNextSharedVariablesType::Struct
192 Записывает в Struct значение InStruct
193 Записывает в ObjectPath значение FSoftObjectPath(Struct)
194 Записывает в Asset значение nullptr
195 Записывает в RigVMAsset значение nullptr
```

<a id="sym-342618"></a>

## UUAFSharedVariablesEntry::GetStruct

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextSharedVariablesEntry.cpp, строка 198 · function

```
const UScriptStruct * UUAFSharedVariablesEntry::GetStruct() const
```

AST · строки 198–201

```
200 Возвращает Type == EAnimNextSharedVariablesType::Struct ? Struct : nullptr
```

<a id="sym-342619"></a>

## UUAFSharedVariablesEntry::HandleAssetModified

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextSharedVariablesEntry.cpp, строка 203 · function

```
void UUAFSharedVariablesEntry::HandleAssetModified(UUAFRigVMAssetEditorData * InEditorData,EAnimNextEditorDataNotifType InType,UObject * InSubject)
```

AST · строки 203–224

```
205 Выбор ветви — switch(InType)
207   Ветка EAnimNextEditorDataNotifType::UndoRedo
208   Ветка EAnimNextEditorDataNotifType::EntryAdded
209   Ветка EAnimNextEditorDataNotifType::EntryRemoved
210   Ветка EAnimNextEditorDataNotifType::EntryRenamed
211   Ветка EAnimNextEditorDataNotifType::EntryAccessSpecifierChanged
212   Ветка EAnimNextEditorDataNotifType::VariableTypeChanged
213   Ветка EAnimNextEditorDataNotifType::VariableDefaultValueChanged
214   Ветка EAnimNextEditorDataNotifType::VariableBindingChanged
215     Если (UUAFRigVMAsset* OuterAsset = GetTypedOuter<UUAFRigVMAsset>())
218       Вызывает UE::UAF::UncookedOnly::Compilation::RequestAssetCompilation(OuterAsset)
220     Выходит из ближайшего цикла или switch — break;
221   Ветка default
222     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-342620"></a>

## UUAFSharedVariablesEntry::HandleAssetRequiresCompilation

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextSharedVariablesEntry.cpp, строка 226 · function

```
void UUAFSharedVariablesEntry::HandleAssetRequiresCompilation(TWeakObjectPtr<UUAFRigVMAssetEditorData> WeakEditorData) const
```

AST · строки 226–238

```
228 Если (UUAFRigVMAssetEditorData* EditorData = GetTypedOuter<UUAFRigVMAssetEditorData>())
230   Если (UUAFRigVMAssetEditorData* SharedAssetEditorData = WeakEditorData.Get())
232     Если (SharedAssetEditorData->bVMRecompilationRequired)
234       Вызывает EditorData->SetVMRecompilationRequired(true)
```

<a id="sym-342621"></a>

## UUAFSharedVariablesEntry::HandlePatchComplete

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextSharedVariablesEntry.cpp, строка 241 · function

```
void UUAFSharedVariablesEntry::HandlePatchComplete()
```

AST · строки 241–247

```
243 Если (UUAFRigVMAssetEditorData* EditorData = GetTypedOuter<UUAFRigVMAssetEditorData>())
245   Вызывает EditorData->RequestAutoVMRecompilation()
```

<a id="sym-342622"></a>

## UAnimNextVariableEntry::UAnimNextVariableEntry

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextVariableEntry.cpp, строка 15 · function

```
UAnimNextVariableEntry::UAnimNextVariableEntry()
```

AST · строки 15–18

```
17 Записывает в Guid значение FGuid::NewGuid()
```

<a id="sym-342623"></a>

## UAnimNextVariableEntry::GetExportType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextVariableEntry.cpp, строка 20 · function

```
FAnimNextParamType UAnimNextVariableEntry::GetExportType() const
```

Возвращает результат GetType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает GetType()
```

<a id="sym-342624"></a>

## UAnimNextVariableEntry::GetExportName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextVariableEntry.cpp, строка 25 · function

```
FName UAnimNextVariableEntry::GetExportName() const
```

Возвращает результат GetVariableName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает GetVariableName()
```

<a id="sym-342625"></a>

## UAnimNextVariableEntry::GetExportAccessSpecifier

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextVariableEntry.cpp, строка 30 · function

```
EAnimNextExportAccessSpecifier UAnimNextVariableEntry::GetExportAccessSpecifier() const
```

AST · строки 30–33

```
32 Возвращает Access
```

<a id="sym-342626"></a>

## UAnimNextVariableEntry::SetExportAccessSpecifier

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextVariableEntry.cpp, строка 35 · function

```
void UAnimNextVariableEntry::SetExportAccessSpecifier(EAnimNextExportAccessSpecifier InAccessSpecifier,bool bSetupUndoRedo)
```

AST · строки 35–45

```
37 Если (bSetupUndoRedo)
39   Вызывает Modify()
40 Операция — ;
42 Записывает в Access значение InAccessSpecifier
44 Вызывает BroadcastModified(EAnimNextEditorDataNotifType::EntryAccessSpecifierChanged)
```

<a id="sym-342627"></a>

## UAnimNextVariableEntry::GetType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextVariableEntry.cpp, строка 47 · function

```
FAnimNextParamType UAnimNextVariableEntry::GetType() const
```

AST · строки 47–50

```
49 Возвращает Type
```

<a id="sym-342628"></a>

## UAnimNextVariableEntry::GetEntryName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextVariableEntry.cpp, строка 52 · function

```
FName UAnimNextVariableEntry::GetEntryName() const
```

AST · строки 52–55

```
54 Возвращает ParameterName
```

<a id="sym-342629"></a>

## UAnimNextVariableEntry::SetType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextVariableEntry.cpp, строка 57 · function

```
bool UAnimNextVariableEntry::SetType(const FAnimNextParamType & InType,bool bSetupUndoRedo)
```

AST · строки 57–72

```
59 Если (bSetupUndoRedo)
61   Вызывает Modify()
64 Записывает в Type значение InType
66 Вызывает DefaultValue.Reset()
67 Вызывает DefaultValue.AddProperties({ FPropertyBagPropertyDesc(IUAFRigVMVariableInterface::ValueName, Type.GetContainerType(), Type.GetValueType(), Type.GetValueTypeObject()) })
69 Вызывает BroadcastModified(EAnimNextEditorDataNotifType::VariableTypeChanged)
71 Возвращает true
```

<a id="sym-342630"></a>

## UAnimNextVariableEntry::SetDefaultValue

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextVariableEntry.cpp, строка 74 · function

```
bool UAnimNextVariableEntry::SetDefaultValue(TConstArrayView<uint8> InValue,bool bSetupUndoRedo)
```

AST · строки 74–104

```
76 Вызывает check(!InValue.IsEmpty())
78 Если (bSetupUndoRedo)
80   Вызывает Modify()
83 Объявляет — const FPropertyBagPropertyDesc* Desc = DefaultValue.FindPropertyDescByName(IUAFRigVMVariableInterface::ValueName);
84 Если (Desc == nullptr)
86   Вызывает UE_LOGFMT(LogAnimation, Error, "UAnimNextVariableEntry::SetDefaultValue: Could not find default value in property bag")
87   Возвращает false
90 Вызывает check(Desc->CachedProperty)
91 Если (Desc->CachedProperty->GetElementSize() != InValue.Num())
93   Вызывает UE_LOGFMT(LogAnimation, Error, "UAnimNextVariableEntry::SetDefaultValue: Mismatched buffer sizes")
94   Возвращает false
97 Объявляет — uint8* DestPtr = Desc->CachedProperty->ContainerPtrToValuePtr<uint8>(DefaultValue.GetMutableValue().GetMemory());
98 Объявляет — const uint8* SrcPtr = InValue.GetData();
99 Вызывает Desc->CachedProperty->CopyCompleteValue(DestPtr, SrcPtr)
101 Вызывает BroadcastModified(EAnimNextEditorDataNotifType::VariableDefaultValueChanged)
103 Возвращает true
```

<a id="sym-342631"></a>

## UAnimNextVariableEntry::SetDefaultValueFromString

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextVariableEntry.cpp, строка 106 · function

```
bool UAnimNextVariableEntry::SetDefaultValueFromString(const FString & InDefaultValue,bool bSetupUndoRedo)
```

AST · строки 106–122

```
108 Если (bSetupUndoRedo)
110   Вызывает Modify()
113 Если (DefaultValue.SetValueSerializedString(IUAFRigVMVariableInterface::ValueName, InDefaultValue) != EPropertyBagResult::Success)
115   Вызывает UE_LOGFMT(LogAnimation, Error, "UAnimNextVariableEntry::SetDefaultValueFromString: Could not set value from string")
116   Возвращает false
119 Вызывает BroadcastModified(EAnimNextEditorDataNotifType::VariableDefaultValueChanged)
121 Возвращает true
```

<a id="sym-342632"></a>

## UAnimNextVariableEntry::GetVariableName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextVariableEntry.cpp, строка 124 · function

```
FName UAnimNextVariableEntry::GetVariableName() const
```

AST · строки 124–127

```
126 Возвращает ParameterName
```

<a id="sym-342633"></a>

## UAnimNextVariableEntry::SetVariableName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextVariableEntry.cpp, строка 129 · function

```
void UAnimNextVariableEntry::SetVariableName(FName InName,bool bSetupUndoRedo)
```

Передаёт управление SetEntryName с аргументами InName, bSetupUndoRedo. Сам вызов записан как отдельная инструкция.

AST · строки 129–132

```
131 Вызывает SetEntryName(InName, bSetupUndoRedo)
```

<a id="sym-342634"></a>

## UAnimNextVariableEntry::GetPropertyBag

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextVariableEntry.cpp, строка 134 · function

```
const FInstancedPropertyBag & UAnimNextVariableEntry::GetPropertyBag() const
```

Границы Ctags · строки 134–137

```
136 Возвращает DefaultValue
```

<a id="sym-342635"></a>

## UAnimNextVariableEntry::GetDefaultValue

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextVariableEntry.cpp, строка 139 · function

```
bool UAnimNextVariableEntry::GetDefaultValue(const FProperty * & OutProperty,TConstArrayView<uint8> & OutValue) const
```

AST · строки 139–153

```
141 Объявляет — const FPropertyBagPropertyDesc* Desc = DefaultValue.FindPropertyDescByName(IUAFRigVMVariableInterface::ValueName);
142 Если (Desc == nullptr)
144   Вызывает UE_LOGFMT(LogAnimation, Error, "UAnimNextVariableEntry::GetDefaultValue: Could not find default value in property bag")
145   Возвращает false
148 Вызывает check(Desc->CachedProperty)
149 Записывает в OutProperty значение Desc->CachedProperty
150 Объявляет — const uint8* ValuePtr = Desc->CachedProperty->ContainerPtrToValuePtr<uint8>(DefaultValue.GetValue().GetMemory());
151 Записывает в OutValue значение TConstArrayView<uint8>(ValuePtr, Desc->CachedProperty->GetElementSize())
152 Возвращает true
```

<a id="sym-342636"></a>

## UAnimNextVariableEntry::GetDefaultValueString

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextVariableEntry.cpp, строка 155 · function

```
bool UAnimNextVariableEntry::GetDefaultValueString(FString & OutValueString) const
```

AST · строки 155–168

```
157 Объявляет — const FPropertyBagPropertyDesc* Desc = DefaultValue.FindPropertyDescByName(IUAFRigVMVariableInterface::ValueName);
158 Если (Desc == nullptr)
160   Вызывает UE_LOGFMT(LogAnimation, Error, "UAnimNextVariableEntry::GetDefaultValueString: Could not find default value in property bag")
161   Возвращает false
164 Вызывает check(Desc->CachedProperty)
165 Вызывает Desc->CachedProperty->ExportTextItem_InContainer(OutValueString, DefaultValue.GetValue().GetMemory(), nullptr, nullptr, 0)
167 Возвращает true
```

<a id="sym-342637"></a>

## UAnimNextVariableEntry::SetBindingType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextVariableEntry.cpp, строка 170 · function

```
void UAnimNextVariableEntry::SetBindingType(UScriptStruct * InBindingTypeStruct,bool bSetupUndoRedo)
```

AST · строки 170–189

```
172 Вызывает check(InBindingTypeStruct == nullptr || InBindingTypeStruct->IsChildOf(FAnimNextVariableBindingData::StaticStruct()))
174 Если (bSetupUndoRedo)
176   Вызывает Modify()
179 Если (InBindingTypeStruct)
181   Вызывает Binding.BindingData.InitializeAsScriptStruct(InBindingTypeStruct)
183 Иначе
185   Вызывает Binding.BindingData.Reset()
188 Вызывает BroadcastModified(EAnimNextEditorDataNotifType::VariableBindingChanged)
```

<a id="sym-342638"></a>

## UAnimNextVariableEntry::SetBinding

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextVariableEntry.cpp, строка 191 · function

```
void UAnimNextVariableEntry::SetBinding(TInstancedStruct<FAnimNextVariableBindingData> && InBinding,bool bSetupUndoRedo)
```

AST · строки 191–201

```
193 Если (bSetupUndoRedo)
195   Вызывает Modify()
198 Записывает в Binding.BindingData значение MoveTemp(InBinding)
200 Вызывает BroadcastModified(EAnimNextEditorDataNotifType::VariableBindingChanged)
```

<a id="sym-342639"></a>

## UAnimNextVariableEntry::GetBinding

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextVariableEntry.cpp, строка 203 · function

```
TConstStructView<FAnimNextVariableBindingData> UAnimNextVariableEntry::GetBinding() const
```

AST · строки 203–206

```
205 Возвращает Binding.BindingData
```

<a id="sym-342640"></a>

## UAnimNextVariableEntry::GetVariableCategory

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextVariableEntry.cpp, строка 208 · function

```
FStringView UAnimNextVariableEntry::GetVariableCategory() const
```

AST · строки 208–211

```
210 Возвращает Category
```

<a id="sym-342641"></a>

## UAnimNextVariableEntry::SetVariableCategory

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextVariableEntry.cpp, строка 213 · function

```
void UAnimNextVariableEntry::SetVariableCategory(FStringView InCategoryName,bool bSetupUndoRedo)
```

AST · строки 213–223

```
215 Если (bSetupUndoRedo)
217   Вызывает Modify()
220 Записывает в Category значение InCategoryName
222 Вызывает BroadcastModified(EAnimNextEditorDataNotifType::VariableCategoryChanged)
```

<a id="sym-342642"></a>

## UAnimNextVariableEntry::SetEntryName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextVariableEntry.cpp, строка 225 · function

```
void UAnimNextVariableEntry::SetEntryName(FName InName,bool bSetupUndoRedo)
```

AST · строки 225–234

```
227 Если (bSetupUndoRedo)
229   Вызывает Modify()
232 Записывает в ParameterName значение InName
233 Вызывает BroadcastModified(EAnimNextEditorDataNotifType::EntryRenamed)
```

<a id="sym-342643"></a>

## UAnimNextVariableEntry::GetDisplayName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextVariableEntry.cpp, строка 236 · function

```
FText UAnimNextVariableEntry::GetDisplayName() const
```

Возвращает результат FText::FromName с аргументами ParameterName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–239

```
238 Возвращает FText::FromName(ParameterName)
```

<a id="sym-342644"></a>

## UAnimNextVariableEntry::GetDisplayNameTooltip

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextVariableEntry.cpp, строка 241 · function

```
FText UAnimNextVariableEntry::GetDisplayNameTooltip() const
```

Возвращает результат FText::FromString с аргументами Comment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–244

```
243 Возвращает FText::FromString(Comment)
```

<a id="sym-342645"></a>

## UAnimNextVariableEntry::Serialize

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextVariableEntry.cpp, строка 246 · function

```
void UAnimNextVariableEntry::Serialize(FArchive & Ar)
```

AST · строки 246–277

```
248 Вызывает Super::Serialize(Ar)
249 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
251 Если (Ar.IsLoading())
253   Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::AnimNextModuleRefactor)
256     Вызывает DefaultValue.Reset()
257     Вызывает DefaultValue.AddProperties({ FPropertyBagPropertyDesc(IUAFRigVMVariableInterface::ValueName, Type.GetContainerType(), Type.GetValueType(), Type.GetValueTypeObject()) })
260     Объявляет — UUAFRigVMAsset* Asset = GetTypedOuter<UUAFRigVMAsset>();
261     Объявляет — FString FullName = Asset->GetPathName() + TEXT(":") + GetVariableName().ToString();
262     Объявляет — const FPropertyBagPropertyDesc* OldDesc = Asset->VariableDefaults.GetPropertyBagStruct() ? Asset->VariableDefaults.GetPropertyBagStruct()->FindPropertyDescByName(*FullName) : nullptr;
263     Объявляет — const FPropertyBagPropertyDesc* NewDesc = DefaultValue.GetPropertyBagStruct() ? DefaultValue.GetPropertyBagStruct()->FindPropertyDescByName(IUAFRigVMVariableInterface::ValueName) : nullptr;
264     Если (OldDesc && NewDesc)
266       Объявляет — const void* OldValue = OldDesc->CachedProperty->ContainerPtrToValuePtr<void>(Asset->VariableDefaults.GetValue().GetMemory());
267       Объявляет — void* NewValue = NewDesc->CachedProperty->ContainerPtrToValuePtr<void>(DefaultValue.GetMutableValue().GetMemory());
268       Вызывает NewDesc->CachedProperty->CopyCompleteValue(NewValue, OldValue)
272   Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::UAFVariablesGuid)
274     Записывает в Guid значение FGuid::NewGuid()
```

<a id="sym-342646"></a>

## UAnimNextVariableEntry::PostLoad

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextVariableEntry.cpp, строка 279 · function

```
void UAnimNextVariableEntry::PostLoad()
```

Передаёт управление Super::PostLoad без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 279–282

```
281 Вызывает Super::PostLoad()
```

<a id="sym-342647"></a>

## UAnimNextVariableEntry::PostEditChangeProperty

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Entries/AnimNextVariableEntry.cpp, строка 286 · function

```
void UAnimNextVariableEntry::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 286–297

```
288 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetName() == GET_MEMBER_NAME_CHECKED(UAnimNextVariableEntry, Type))
290   Вызывает SetType(Type)
292 Иначе
295   Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-342648"></a>

## UUAFSystem_EditorData::GetEntryClasses

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Module/AnimNextModule_EditorData.cpp, строка 20 · function

```
TConstArrayView<TSubclassOf<UUAFRigVMAssetEntry>> UUAFSystem_EditorData::GetEntryClasses() const
```

AST · строки 20–30

```
22 Объявляет — static const TSubclassOf<UUAFRigVMAssetEntry> Classes[] = { UAnimNextEventGraphEntry::StaticClass(), UAnimNextVariableEntry::StaticClass(), UUAFSharedVariablesEntry::StaticClass(), };
29 Возвращает Classes
```

<a id="sym-342649"></a>

## UUAFSystem_EditorData::OnPreCompileAsset

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Module/AnimNextModule_EditorData.cpp, строка 32 · function

```
void UUAFSystem_EditorData::OnPreCompileAsset(FRigVMCompileSettings & InSettings)
```

AST · строки 32–39

```
34 Объявляет — using namespace UE::UAF::UncookedOnly;
36 Объявляет — UUAFSystem* Module = FUtils::GetAsset<UUAFSystem>(this);
38 Вызывает Module->Dependencies.Empty()
```

<a id="sym-342650"></a>

## UUAFSystem_EditorData::OnPreCompileGetProgrammaticGraphs

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Module/AnimNextModule_EditorData.cpp, строка 41 · function

```
void UUAFSystem_EditorData::OnPreCompileGetProgrammaticGraphs(const FRigVMCompileSettings & InSettings,FAnimNextGetGraphCompileContext & OutCompileContext)
```

AST · строки 41–46

```
43 Объявляет — using namespace UE::UAF::UncookedOnly;
45 Вызывает FUtils::CompileVariableBindings(InSettings, FUtils::GetAsset<UUAFSystem>(this), OutCompileContext.GetMutableProgrammaticGraphs())
```

<a id="sym-342651"></a>

## UUAFSystem_EditorData::OnPreCompileProcessGraphs

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Module/AnimNextModule_EditorData.cpp, строка 48 · function

```
void UUAFSystem_EditorData::OnPreCompileProcessGraphs(const FRigVMCompileSettings & InSettings,FAnimNextProcessGraphCompileContext & OutCompileContext)
```

AST · строки 48–56

```
50 Объявляет — using namespace UE::UAF::UncookedOnly;
52 Объявляет — UUAFSystem* Module = FUtils::GetAsset<UUAFSystem>(this);
55 Записывает в Module->Dependencies значение Dependencies
```

<a id="sym-342652"></a>

## UUAFSystem_EditorData::CustomizeNewAssetEntry

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Module/AnimNextModule_EditorData.cpp, строка 58 · function

```
void UUAFSystem_EditorData::CustomizeNewAssetEntry(UUAFRigVMAssetEntry * InNewEntry) const
```

AST · строки 58–69

```
60 Вызывает Super::CustomizeNewAssetEntry(InNewEntry)
62 Объявляет — UAnimNextVariableEntry* VariableEntry = Cast<UAnimNextVariableEntry>(InNewEntry);
63 Если (VariableEntry == nullptr)
65   Завершает вызов без значения
68 Вызывает VariableEntry->SetBindingType(FAnimNextUniversalObjectLocatorBindingData::StaticStruct(), false)
```

<a id="sym-342653"></a>

## UAnimNextEventGraphSchema::SupportsUnitFunction_NoLock

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Module/AnimNextModule_EventGraphSchema.cpp, строка 6 · function

```
bool UAnimNextEventGraphSchema::SupportsUnitFunction_NoLock(URigVMController * InController,const FRigVMFunction * InUnitFunction,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 6–23

```
8 Если (const UScriptStruct* FunctionExecuteContextStruct = InUnitFunction->GetExecuteContextStruct())
10   Если (FunctionExecuteContextStruct == FAnimNextExecuteContext::StaticStruct())
14     Объявляет — static const UScriptStruct* TraitStackStruct = FindObjectChecked<UScriptStruct>(nullptr, TEXT("/Script/UAFAnimGraph.RigUnit_AnimNextTraitStack"));
15     Если (InUnitFunction->Struct && InUnitFunction->Struct->IsChildOf(TraitStackStruct))
17       Возвращает false
22 Возвращает Super::SupportsUnitFunction_NoLock(InController, InUnitFunction, InRegistry)
```

<a id="sym-342654"></a>

## UE::UAF::UncookedOnly::Compilation::RequestAssetCompilation

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UAFCompilationScope.cpp, строка 30 · function

```
void UE::UAF::UncookedOnly::Compilation::RequestAssetCompilation(UUAFRigVMAsset * InAsset)
```

AST · строки 30–35

```
32 Объявляет — FCompilationScope Scope(InAsset);
33 Объявляет — UUAFRigVMAssetEditorData* EditorData = FUtils::GetEditorData<UUAFRigVMAssetEditorData>(InAsset);
34 Вызывает EditorData->RequestVMRecompilation()
```

<a id="sym-342655"></a>

## UE::UAF::UncookedOnly::Compilation::RequestAssetCompilation

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UAFCompilationScope.cpp, строка 37 · function

```
void UE::UAF::UncookedOnly::Compilation::RequestAssetCompilation(TConstArrayView<UUAFRigVMAsset * > InAssets)
```

AST · строки 37–50

```
39 Если (InAssets.Num())
41   Объявляет — FCompilationScope Scope(InAssets);
43   Перебор — for (UUAFRigVMAsset* Asset : InAssets)
45     Вызывает check(Asset)
46     Объявляет — UUAFRigVMAssetEditorData* EditorData = FUtils::GetEditorData<UUAFRigVMAssetEditorData>(Asset);
47     Вызывает EditorData->RequestVMRecompilation()
```

<a id="sym-342656"></a>

## UE::UAF::UncookedOnly::FCompilationScope::FCompilationScope

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UAFCompilationScope.cpp, строка 52 · function

```
UE::UAF::UncookedOnly::FCompilationScope::FCompilationScope(const FText & InJobName)
```

AST · строки 52–55

```
53 Инициализирует — : FCompilationScope(InJobName, TConstArrayView<UUAFRigVMAsset*>())
54 Пустое тело функции.
```

<a id="sym-342657"></a>

## UE::UAF::UncookedOnly::FCompilationScope::FCompilationScope

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UAFCompilationScope.cpp, строка 57 · function

```
UE::UAF::UncookedOnly::FCompilationScope::FCompilationScope(UUAFRigVMAsset * InAsset)
```

AST · строки 57–60

```
58 Инициализирует — : FCompilationScope(FText::Format(LOCTEXT("AssetCompilationFormat", "Compiling {0}"), FText::FromName(InAsset->GetFName())), InAsset)
59 Пустое тело функции.
```

<a id="sym-342658"></a>

## UE::UAF::UncookedOnly::FCompilationScope::FCompilationScope

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UAFCompilationScope.cpp, строка 62 · function

```
UE::UAF::UncookedOnly::FCompilationScope::FCompilationScope(TConstArrayView<UUAFRigVMAsset * > InAssets)
```

AST · строки 62–76

```
64 Объявляет — FString AssetsList;
65 Перебор — for (const UUAFRigVMAsset* Asset : InAssets)
67   Если (AssetsList.Len())
69     Вызывает AssetsList.Append(TEXT(", "))
72   Вызывает AssetsList.Append(Asset->GetName())
75 Вызывает ProcessAssets(FText::Format(LOCTEXT("MultiAssetCompilationFormat", "Compiling ({0})"), FText::FromString(AssetsList)), InAssets)
```

<a id="sym-342659"></a>

## UE::UAF::UncookedOnly::FCompilationScope::FCompilationScope

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UAFCompilationScope.cpp, строка 78 · function

```
UE::UAF::UncookedOnly::FCompilationScope::FCompilationScope(const FText & InJobName,UUAFRigVMAsset * InAsset)
```

AST · строки 78–82

```
79 Инициализирует — : FCompilationScope(InJobName, {&InAsset, 1})
81 Вызывает check(InAsset)
```

<a id="sym-342660"></a>

## UE::UAF::UncookedOnly::FCompilationScope::FCompilationScope

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UAFCompilationScope.cpp, строка 84 · function

```
UE::UAF::UncookedOnly::FCompilationScope::FCompilationScope(const FText & InJobName,TConstArrayView<UUAFRigVMAsset * > InAssets)
```

Передаёт управление ProcessAssets с аргументами InJobName, InAssets. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает ProcessAssets(InJobName, InAssets)
```

<a id="sym-342661"></a>

## UE::UAF::UncookedOnly::FCompilationScope::~FCompilationScope

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UAFCompilationScope.cpp, строка 89 · function

```
UE::UAF::UncookedOnly::FCompilationScope::~FCompilationScope()
```

AST · строки 89–229

```
91 Объявляет — FCompileJobThreadData* ThreadData = &GCompileJobData;
93 Если (ThreadData->ScopeDepth == 1)
95   Если (ThreadData->CompiledAssets.Num())
97     Объявляет — TArray<double> PerAssetTimeCompileTimeSpan;
98     Цикл — for (int32 AssetIndex = 0; AssetIndex < ThreadData->CompiledAssets.Num(); ++AssetIndex)
100       Объявляет — TWeakObjectPtr<UUAFRigVMAsset> WeakAsset = ThreadData->CompiledAssets[AssetIndex];
101       Объявляет — const double StartAssetTime = FPlatformTime::Seconds();
102       Если (UUAFRigVMAsset* Asset = WeakAsset.Get())
104         Объявляет — UUAFRigVMAssetEditorData* EditorData = FUtils::GetEditorData<UUAFRigVMAssetEditorData>(Asset);
105         Если (EditorData != nullptr && !EditorData->bSuspendCompilationNotifications)
107           Вызывает EditorData->DecrementVMRecompileBracket()
110       Объявляет — const double FinishAssetTime = FPlatformTime::Seconds();
111       Вызывает PerAssetTimeCompileTimeSpan.Add(FinishAssetTime - StartAssetTime)
114     Объявляет — FMessageLog MessageLog("AnimNextCompilerResults");
116     Вызывает MessageLog.NewPage(FText::Format(LOCTEXT("MessageLogPageFormat", "{0}: {1}"), ThreadData->JobName, FText::AsDateTime(FDateTime::UtcNow())))
118     Объявляет — int32 NumErrors = 0;
119     Объявляет — int32 NumWarnings = 0;
121     Перебор — for (const auto& LogPair : ThreadData->PerObjectCompileLog)
123       Обновляет NumErrors операцией += с LogPair.Value.NumErrors
124       Обновляет NumWarnings операцией += с LogPair.Value.NumWarnings
128     Объявляет — FNumberFormattingOptions TimeFormat;
129     Записывает в TimeFormat.MaximumFractionalDigits значение 2
130     Записывает в TimeFormat.MinimumFractionalDigits значение 0
131     Записывает в TimeFormat.UseGrouping значение false
133     Объявляет — const double ElapsedSeconds = FPlatformTime::Seconds() - ThreadData->StartTimeInSeconds;
134     Объявляет — FFormatNamedArguments Args;
135     Вызывает Args.Add(TEXT("JobName"), ThreadData->JobName)
136     Вызывает Args.Add(TEXT("CompileTimeMs"), ElapsedSeconds * 1000.f)
137     Вызывает Args.Add(TEXT("NumAssets"), ThreadData->CompiledAssets.Num())
139     Объявляет — const int32 AssetMessageIndentationLevel = ThreadData->PerObjectCompileLog.Num() == 1 ? 0 : 1;
141     Объявляет — FText JobOverViewMessage;
142     Если (NumErrors > 0)
144       Вызывает Args.Add(TEXT("NumErrors"), NumErrors)
145       Вызывает Args.Add(TEXT("NumWarnings"), NumWarnings)
146       Записывает в JobOverViewMessage значение FText::Format(LOCTEXT("CompileFailed", "[{JobName}] compilation has failed. {NumErrors} {NumErrors}|plural(one=Error,other=Errors), {NumWarnings} {NumWarnings}|plural(one=Warning,other=Warnings) [{NumAssets} {NumAssets}|plural(one=asset,other=assets) in {CompileTimeMs} ms]"), MoveTemp(Args))
148     Иначе
148       Если (NumWarnings > 0)
150         Вызывает Args.Add(TEXT("NumWarnings"), NumWarnings)
151         Записывает в JobOverViewMessage значение FText::Format(LOCTEXT("CompileWarning", "[{JobName}] compilation was successful. {NumWarnings} {NumWarnings}|plural(one=Warning,other=Warnings) [{NumAssets} {NumAssets}|plural(one=asset,other=assets) in {CompileTimeMs} ms]"), MoveTemp(Args))
153       Иначе
155         Записывает в JobOverViewMessage значение FText::Format(LOCTEXT("CompileSuccess", "[{JobName}] compilation was successful! [{NumAssets} {NumAssets}|plural(one=asset,other=assets) in {CompileTimeMs} ms]"), MoveTemp(Args))
158     Вызывает MessageLog.Info(JobOverViewMessage)
160     Перебор — for (const auto& LogPair : ThreadData->PerObjectCompileLog)
162       Объявляет — const int32 AssetIndex = ThreadData->CompiledAssets.IndexOfByKey(LogPair.Key);
164       Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Info);
165       Вызывает Message->AddToken(FUObjectToken::Create(LogPair.Key.Get()))
166       Вызывает Message->AddText(FText::Format(LOCTEXT("AssetCompileTimeFormat", "in {0} ms."), FText::AsNumber(AssetIndex != INDEX_NONE ? PerAssetTimeCompileTimeSpan[AssetIndex] * 1000.f : 0.f, &TimeFormat)))
167       Вызывает Message->SetIndentationLevel(AssetMessageIndentationLevel)
168       Вызывает MessageLog.AddMessage(Message)
170       Если (LogPair.Value.Messages.Num())
172         Перебор — for (auto LogMessage : LogPair.Value.Messages)
174           Вызывает LogMessage->SetIndentationLevel(AssetMessageIndentationLevel + 1)
175           Вызывает MessageLog.AddMessage(LogMessage)
178         Обновляет NumErrors операцией += с LogPair.Value.NumErrors
179         Обновляет NumWarnings операцией += с LogPair.Value.NumWarnings
184     Перебор — for (TWeakObjectPtr<UUAFRigVMAsset> WeakAsset : ThreadData->CompiledAssets)
186       Объявляет — UUAFRigVMAsset* Asset = WeakAsset.Get();
187       Если (Asset == nullptr)
189         Переходит к следующей итерации — continue;
192       Объявляет — UUAFRigVMAssetEditorData* EditorData = FUtils::GetEditorData<UUAFRigVMAssetEditorData>(Asset);
193       Если (EditorData == nullptr)
195         Переходит к следующей итерации — continue;
198       Записывает в Asset->CompilationState значение [&EditorData]() { if (EditorData->bErrorsDuringCompilation) { return EAnimNextRigVMAssetState::CompiledWithErrors; } if (EditorData->bWarningsDuringCompilation) { return EAnimNextRigVMAssetState::CompiledWithWarnings; } return EAnimNextRigVMAssetState::CompiledWithSuccess; }()
213       Если (!EditorData->bSuspendCompilationNotifications)
215         Вызывает UUAFRigVMAsset::OnCompileJobFinished().Broadcast(Asset)
216         Вызывает EditorData->OnCompileJobFinished()
221   Вызывает ThreadData->CompiledAssets.Empty()
223   Вызывает ThreadData->PerObjectCompileLog.Reset()
224   Записывает в ThreadData->JobName значение FText::GetEmpty()
225   Записывает в ThreadData->StartTimeInSeconds значение 0.0
228 Операция — --ThreadData->ScopeDepth
```

<a id="sym-342662"></a>

## UE::UAF::UncookedOnly::FCompilationScope::~FCompilationScope::__anon6c010b7e0102

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UAFCompilationScope.cpp, строка 199 · function

```
UE::UAF::UncookedOnly::FCompilationScope::~FCompilationScope::__anon6c010b7e0102()
```

Лямбда AST · строки 199–211

```
198 Захват лямбды — [&EditorData]
200 Если (EditorData->bErrorsDuringCompilation)
202   Возвращает EAnimNextRigVMAssetState::CompiledWithErrors
205 Если (EditorData->bWarningsDuringCompilation)
207   Возвращает EAnimNextRigVMAssetState::CompiledWithWarnings
210 Возвращает EAnimNextRigVMAssetState::CompiledWithSuccess
```

<a id="sym-342663"></a>

## UE::UAF::UncookedOnly::FCompilationScope::GetLogForObject

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UAFCompilationScope.cpp, строка 231 · function

```
FCompilerResultsLog & UE::UAF::UncookedOnly::FCompilationScope::GetLogForObject(const UObject * InObject)
```

Границы Ctags · строки 231–237

```
233 Вызывает check(InObject)
235 Объявляет — FCompileJobThreadData* ThreadData = &GCompileJobData;
236 Возвращает ThreadData->PerObjectCompileLog.FindOrAdd(InObject)
```

<a id="sym-342664"></a>

## UE::UAF::UncookedOnly::FCompilationScope::ProcessAssets

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UAFCompilationScope.cpp, строка 239 · function

```
void UE::UAF::UncookedOnly::FCompilationScope::ProcessAssets(const FText & InJobName,TConstArrayView<UUAFRigVMAsset * > InAssets)
```

AST · строки 239–273

```
241 Объявляет — FCompileJobThreadData* ThreadData = &GCompileJobData;
243 Если (ThreadData->ScopeDepth == 0)
245   Записывает в ThreadData->JobName значение InJobName
246   Записывает в ThreadData->StartTimeInSeconds значение FPlatformTime::Seconds()
249 Операция — ++ThreadData->ScopeDepth
251 Перебор — for(UUAFRigVMAsset* Asset : InAssets)
253   Вызывает check(Asset)
254   Объявляет — UUAFRigVMAssetEditorData* EditorData = FUtils::GetEditorData<UUAFRigVMAssetEditorData>(Asset);
255   Если (EditorData == nullptr)
257     Переходит к следующей итерации — continue;
260   Если (!ThreadData->CompiledAssets.Contains(Asset))
262     Вызывает ThreadData->CompiledAssets.Add(Asset)
263     Вызывает EditorData->ClearErrorInfoForAllEdGraphs()
265     Если (!EditorData->bSuspendCompilationNotifications)
267       Вызывает EditorData->OnCompileJobStarted()
268       Вызывает UUAFRigVMAsset::OnCompileJobStarted().Broadcast(Asset)
269       Вызывает EditorData->IncrementVMRecompileBracket()
```

<a id="sym-342665"></a>

## UE::UAF::UncookedOnly::FUtils::RecreateVM

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 66 · function

```
void UE::UAF::UncookedOnly::FUtils::RecreateVM(UUAFRigVMAsset * InAsset)
```

AST · строки 66–74

```
68 Если (InAsset->VM == nullptr)
70   Записывает в InAsset->VM значение NewObject<URigVM>(InAsset, TEXT("VM"), RF_NoFlags)
72 Вызывает InAsset->VM->Reset(InAsset->ExtendedExecuteContext)
73 Записывает в InAsset->RigVM значение InAsset->VM
```

<a id="sym-342666"></a>

## UE::UAF::UncookedOnly::FUtils::MakePropertyBagForEditorData

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 76 · function

```
FInstancedPropertyBag UE::UAF::UncookedOnly::FUtils::MakePropertyBagForEditorData(const UUAFRigVMAssetEditorData * InEditorData,const FAnimNextGetVariableCompileContext & InCompileContext)
```

AST · строки 76–204

```
78 Вызывает ensureMsgf(InEditorData == InCompileContext.GetOwningAssetEditorData(), TEXT("Crossing RigVM asset with a different asset's compile context. Expect incorrect memory layout / variable generation"))
80 Операция — struct FStructEntryInfo { FName Name; FAnimNextParamType Type; EAnimNextExportAccessSpecifier AccessSpecifier = EAnimNextExportAccessSpecifier::Private; TConstArrayView<uint8> Value; EPropertyFlags PropertyFlags = CPF_NativeAccessSpecifierPrivate | CPF_Edit; FGuid Guid; }
91 Объявляет — TMap<FName, int32> EntryInfoIndexMap;
92 Объявляет — TArray<FStructEntryInfo> StructEntryInfos;
93 Объявляет — const TArray<FAnimNextProgrammaticVariable>& ProgrammaticVariables = InCompileContext.GetProgrammaticVariables();
94 Вызывает StructEntryInfos.Reserve(InEditorData->Entries.Num() + ProgrammaticVariables.Num())
95 Объявляет — int32 NumPublicVariables = 0;
97 Объявляет — UUAFRigVMAsset* Asset = GetAsset<UUAFRigVMAsset>(InEditorData);
98 Объявляет — auto AddVariable = [Asset, &NumPublicVariables, &StructEntryInfos, &EntryInfoIndexMap, &InCompileContext](FName InName, const FAnimNextParamType& InType, EAnimNextExportAccessSpecifier InAccess, TConstArrayView<uint8> InValue, EPropertyFlags InFlags, FGuid InStableGUID) { const FRigVMTemplateArgumentType RigVmArgumentType = InType.ToRigVMTemplateArgument(); if (!RigVmArgumentType.IsValid() || RigVmArgumentType.IsUnknownType()) { InCompileContext.GetAssetCompileContext().Error(Asset, LOCTEXT("InvalidVariableTypeFound", "@@ Variable '{0}' has unsupported variable type '{1}'"), FText::FromName(InName), FText::FromString(InType.ToString())); return; } // Check for conflicts if(EntryInfoIndexMap.Contains(InName)) { InCompileContext.GetAssetCompileContext().Error(Asset, LOCTEXT("DuplicateVariableFound", "@@ Variable '{0}' with duplicate name found"), FText::FromName(InName)); return; } if(InAccess == EAnimNextExportAccessSpecifier::Public) { NumPublicVariables++; } int32 Index = StructEntryInfos.Add( { InName, FAnimNextParamType(InType.GetValueType(), InType.GetContainerType(), InType.GetValueTypeObject()), InAccess, InValue, InFlags, InStableGUID }); EntryInfoIndexMap.Add(InName, Index); };
132 Перебор — for(UUAFRigVMAssetEntry* Entry : InEditorData->Entries)
134   Если (const UAnimNextVariableEntry* VariableEntry = Cast<UAnimNextVariableEntry>(Entry))
136     Объявляет — EPropertyFlags Flags = CPF_Edit;
137     Если (VariableEntry->GetExportAccessSpecifier() == EAnimNextExportAccessSpecifier::Private)
139       Обновляет Flags операцией |= с CPF_NativeAccessSpecifierPrivate
141     Иначе
143       Обновляет Flags операцией |= с CPF_NativeAccessSpecifierPublic
146     Вызывает AddVariable( VariableEntry->GetExportName(), VariableEntry->GetType(), VariableEntry->GetExportAccessSpecifier(), TConstArrayView<uint8>(VariableEntry->GetValuePtr(), VariableEntry->GetType().GetSize()), Flags, VariableEntry->GetGuid())
156 Перебор — for (const FAnimNextProgrammaticVariable& Variable : ProgrammaticVariables)
158   Вызывает AddVariable( Variable.Name, Variable.Type, EAnimNextExportAccessSpecifier::Private, TConstArrayView<uint8>(Variable.GetValuePtr(), Variable.Type.GetSize()), CPF_AdvancedDisplay | CPF_NativeAccessSpecifierPrivate, Variable.GetGuid() )
169 Вызывает StructEntryInfos.Sort([](const FStructEntryInfo& InLHS, const FStructEntryInfo& InRHS) { if(InLHS.Type.GetSize() != InRHS.Type.GetSize()) { return InLHS.Type.GetSize() > InRHS.Type.GetSize(); } else { return InLHS.Name.LexicalLess(InRHS.Name); } })
181 Объявляет — FInstancedPropertyBag VariableDefaults;
183 Если (StructEntryInfos.Num() > 0)
186   Объявляет — TArray<FPropertyBagPropertyDesc> PropertyDescs;
187   Вызывает PropertyDescs.Reserve(StructEntryInfos.Num())
188   Объявляет — TArray<TConstArrayView<uint8>> Values;
189   Вызывает Values.Reserve(StructEntryInfos.Num())
191   Перебор — for (const FStructEntryInfo& StructEntryInfo : StructEntryInfos)
193     Объявляет — FPropertyBagPropertyDesc& Desc = PropertyDescs.Emplace_GetRef(StructEntryInfo.Name, StructEntryInfo.Type.ContainerType, StructEntryInfo.Type.ValueType, StructEntryInfo.Type.ValueTypeObject, StructEntryInfo.PropertyFlags);
194     Записывает в Desc.ID значение StructEntryInfo.Guid
195     Вызывает Values.Add(StructEntryInfo.Value)
199   Объявляет — EPropertyBagResult Result = VariableDefaults.ReplaceAllPropertiesAndValues(PropertyDescs, Values);
200   Вызывает check(Result == EPropertyBagResult::Success)
203 Возвращает VariableDefaults
```

<a id="sym-342667"></a>

## UE::UAF::UncookedOnly::FUtils::MakePropertyBagForEditorData::__anon165520d40102

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 99 · function

```
UE::UAF::UncookedOnly::FUtils::MakePropertyBagForEditorData::__anon165520d40102(FName InName, const FAnimNextParamType& InType, EAnimNextExportAccessSpecifier InAccess, TConstArrayView<uint8> InValue, EPropertyFlags InFlags, FGuid InStableGUID)
```

Лямбда AST · строки 99–130

```
98 Захват лямбды — [Asset, &NumPublicVariables, &StructEntryInfos, &EntryInfoIndexMap, &InCompileContext]
100 Объявляет — const FRigVMTemplateArgumentType RigVmArgumentType = InType.ToRigVMTemplateArgument();
101 Если (!RigVmArgumentType.IsValid() || RigVmArgumentType.IsUnknownType())
103   Вызывает InCompileContext.GetAssetCompileContext().Error(Asset, LOCTEXT("InvalidVariableTypeFound", "@@ Variable '{0}' has unsupported variable type '{1}'"), FText::FromName(InName), FText::FromString(InType.ToString()))
104   Завершает вызов без значения
108 Если (EntryInfoIndexMap.Contains(InName))
110   Вызывает InCompileContext.GetAssetCompileContext().Error(Asset, LOCTEXT("DuplicateVariableFound", "@@ Variable '{0}' with duplicate name found"), FText::FromName(InName))
111   Завершает вызов без значения
114 Если (InAccess == EAnimNextExportAccessSpecifier::Public)
116   Операция — NumPublicVariables++
119 Объявляет — int32 Index = StructEntryInfos.Add( { InName, FAnimNextParamType(InType.GetValueType(), InType.GetContainerType(), InType.GetValueTypeObject()), InAccess, InValue, InFlags, InStableGUID });
129 Вызывает EntryInfoIndexMap.Add(InName, Index)
```

<a id="sym-342668"></a>

## UE::UAF::UncookedOnly::FUtils::MakePropertyBagForEditorData::__anon165520d40202

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 170 · function

```
UE::UAF::UncookedOnly::FUtils::MakePropertyBagForEditorData::__anon165520d40202(const FStructEntryInfo& InLHS, const FStructEntryInfo& InRHS)
```

Лямбда AST · строки 170–179

```
169 Захват лямбды — []
171 Если (InLHS.Type.GetSize() != InRHS.Type.GetSize())
173   Возвращает InLHS.Type.GetSize() > InRHS.Type.GetSize()
175 Иначе
177   Возвращает InLHS.Name.LexicalLess(InRHS.Name)
```

<a id="sym-342669"></a>

## UE::UAF::UncookedOnly::FUtils::CompileVariables

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 206 · function

```
void UE::UAF::UncookedOnly::FUtils::CompileVariables(const FRigVMCompileSettings & InSettings,UUAFRigVMAsset * InAsset,FAnimNextGetVariableCompileContext & OutCompileContext)
```

AST · строки 206–414

```
208 Вызывает check(InAsset)
210 Объявляет — UUAFRigVMAssetEditorData* EditorData = GetEditorData<UUAFRigVMAssetEditorData>(InAsset);
217 Записывает в InAsset->VariableDefaults значение MakePropertyBagForEditorData(EditorData, OutCompileContext)
219 Объявляет — TSet<const UUAFRigVMAsset*> SharedVariableAssets;
220 Объявляет — TSet<const UScriptStruct*> SharedVariableStructs;
221 Объявляет — TSet<TScriptInterface<const IRigVMRuntimeAssetInterface>> SharedVariableRigVMAssets;
224 Объявляет — TSet<const UUAFRigVMAsset*> RecursiveSharedVariableAssets;
225 Объявляет — TSet<const UScriptStruct*> RecursiveSharedVariableStructs;
226 Объявляет — TSet<TScriptInterface<const IRigVMRuntimeAssetInterface>> RecursiveSharedVariableRigVMAssets;
228 Перебор — for(UUAFRigVMAssetEntry* Entry : EditorData->Entries)
230   Если (UUAFSharedVariablesEntry* SharedVariablesEntry = Cast<UUAFSharedVariablesEntry>(Entry))
232     Объявляет — auto SharedAssetEntryError = [InAsset, EditorData, SharedVariablesEntry, &OutCompileContext](const FText& InMessage) { TWeakObjectPtr<UUAFRigVMAssetEditorData> WeakEditorData = EditorData; TWeakObjectPtr<UUAFSharedVariablesEntry> WeakEntry = SharedVariablesEntry; TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Error); Message->AddToken(FUObjectToken::Create(InAsset)); Message->AddText(LOCTEXT("InvalidSharedVariableEntryFound", "Invalid shared variables entry found ({0})"), FText::FromString(SharedVariablesEntry->GetObjectPath().ToString())); Message->AddToken(FActionToken::Create(LOCTEXT("RemoveSharedVariablesEntry", "Remove Shared Variables entry"), LOCTEXT("RemoveSharedVariablesEntryDesc", "Removes the Shared Variables entry from the asset."), FOnActionTokenExecuted::CreateLambda([WeakEditorData, WeakEntry]() { UUAFRigVMAssetEditorData* EditorData = WeakEditorData.Get(); UUAFSharedVariablesEntry* Entry = WeakEntry.Get(); if (EditorData && Entry) { FScopedTransaction Transaction(LOCTEXT("RemoveSharedVariablesTransactionDesc", "Removing Shared Variables entry")); EditorData->RemoveEntry(Entry); } }), true)); OutCompileContext.GetAssetCompileContext().Message(Message); };
256     Выбор ветви — switch (SharedVariablesEntry->GetType())
258       Ветка EAnimNextSharedVariablesType::Asset
260         Объявляет — const UUAFSharedVariables* SharedVariablesAsset = SharedVariablesEntry->GetAsset();
261         Если (SharedVariablesAsset == nullptr)
263           Вызывает SharedAssetEntryError(FText::Format(LOCTEXT("InvalidSharedVariableAssetFound", "Invalid shared variables asset found ({0})"), FText::FromString(SharedVariablesEntry->GetObjectPath().ToString())))
264           Переходит к следующей итерации — continue;
267         Если (SharedVariableAssets.Contains(SharedVariablesAsset))
269           Вызывает SharedAssetEntryError(FText::Format(LOCTEXT("DuplicateSharedVariableAssetFound", "Duplicate shared variables asset found ({0})"), FText::FromString(SharedVariablesEntry->GetObjectPath().ToString())))
270           Переходит к следующей итерации — continue;
273         Вызывает RetrieveReferencedSharedVariableSources(SharedVariablesAsset, RecursiveSharedVariableAssets, RecursiveSharedVariableStructs, RecursiveSharedVariableRigVMAssets)
275         Если (RecursiveSharedVariableAssets.Remove(InAsset) != 0)
277           Вызывает OutCompileContext.GetAssetCompileContext().Warning(InAsset, LOCTEXT("RecursiveCircularReference", "@@ is recursively referenced by its own Shared Variable Asset reference {0} - chain should be broken."), FText::FromString(SharedVariablesEntry->GetObjectPath().ToString()))
280         Вызывает SharedVariableAssets.Add(SharedVariablesAsset)
281         Выходит из ближайшего цикла или switch — break;
283       Ветка EAnimNextSharedVariablesType::Struct
285         Объявляет — const UScriptStruct* SharedVariablesStruct = SharedVariablesEntry->GetStruct();
286         Если (SharedVariablesStruct == nullptr)
288           Вызывает SharedAssetEntryError(FText::Format(LOCTEXT("InvalidSharedVariableStructFound", "Invalid shared variables struct found ({0})"), FText::FromString(SharedVariablesEntry->GetObjectPath().ToString())))
289           Переходит к следующей итерации — continue;
292         Если (SharedVariableStructs.Contains(SharedVariablesStruct))
294           Вызывает SharedAssetEntryError(FText::Format(LOCTEXT("DuplicateSharedVariableStructFound", "Duplicate shared variables struct found ({0})"), FText::FromString(SharedVariablesEntry->GetObjectPath().ToString())))
295           Переходит к следующей итерации — continue;
298         Вызывает SharedVariableStructs.Add(SharedVariablesStruct)
299         Выходит из ближайшего цикла или switch — break;
301       Ветка EAnimNextSharedVariablesType::RigVMAsset
303         Объявляет — TScriptInterface<const IRigVMRuntimeAssetInterface> RigVMRuntimeAssetInterface = SharedVariablesEntry->GetRigVMAsset();
304         Если (RigVMRuntimeAssetInterface == nullptr)
306           Вызывает SharedAssetEntryError(FText::Format(LOCTEXT("InvalidSharedVariableRigVMAssetFound", "Invalid shared variables rig VM asset found ({0})"), FText::FromString(SharedVariablesEntry->GetObjectPath().ToString())))
307           Переходит к следующей итерации — continue;
310         Если (SharedVariableRigVMAssets.Contains(RigVMRuntimeAssetInterface))
312           Вызывает SharedAssetEntryError(FText::Format(LOCTEXT("DuplicateSharedVariableRigVMAssetFound", "Duplicate shared variables struct found ({0})"), FText::FromString(SharedVariablesEntry->GetObjectPath().ToString())))
313           Переходит к следующей итерации — continue;
316         Вызывает SharedVariableRigVMAssets.Add(RigVMRuntimeAssetInterface)
317         Выходит из ближайшего цикла или switch — break;
323 Вызывает SharedVariableAssets.Append(RecursiveSharedVariableAssets)
324 Вызывает SharedVariableStructs.Append(RecursiveSharedVariableStructs)
325 Вызывает SharedVariableRigVMAssets.Append(RecursiveSharedVariableRigVMAssets)
328 Если (SharedVariableAssets.Num() > 0)
330   Записывает в InAsset->ReferencedVariableAssets значение SharedVariableAssets.Array()
332 Иначе
334   Вызывает InAsset->ReferencedVariableAssets.Empty()
337 Если (SharedVariableStructs.Num() > 0)
339   Записывает в InAsset->ReferencedVariableStructs значение SharedVariableStructs.Array()
341 Иначе
343   Вызывает InAsset->ReferencedVariableStructs.Empty()
346 Если (SharedVariableRigVMAssets.Num() > 0)
348   Записывает в InAsset->ReferencedVariableRigVMAssets значение SharedVariableRigVMAssets.Array()
350 Иначе
352   Вызывает InAsset->ReferencedVariableRigVMAssets.Empty()
356 Записывает в InAsset->CombinedPropertyBag значение EditorData->GenerateCombinedPropertyBag(InSettings, OutCompileContext)
359 Если (InAsset->CombinedPropertyBag.GetNumPropertiesInBag() > 0)
361   Вызывает InAsset->VM->SetExternalVariableDefs(InAsset->GetExternalVariablesImpl(false))
363 Иначе
365   Вызывает InAsset->VM->ClearExternalVariables(InAsset->ExtendedExecuteContext)
368 Записывает в EditorData->bHasCompiledVariables значение true
370 Если (CVarValidatePropertyBagAgainstExternalVariables.GetValueOnAnyThread())
373   Если (const UPropertyBag* PropertyBag = InAsset->CombinedPropertyBag.GetPropertyBagStruct())
375     Объявляет — TConstArrayView<FPropertyBagPropertyDesc> PropertyDescs = PropertyBag->GetPropertyDescs();
376     Объявляет — TArray<FRigVMExternalVariable> ExternalVariables;
377     Вызывает GetExternalVariables(EditorData, ExternalVariables)
379     Объявляет — const int32 NumDescriptions = PropertyDescs.Num();
380     Если (ensure(NumDescriptions == ExternalVariables.Num()))
382       Цикл — for (int32 Index = 0; Index < NumDescriptions; ++Index)
384         Объявляет — const FPropertyBagPropertyDesc& Desc = PropertyDescs[Index];
385         Объявляет — const FRigVMExternalVariable& Variable = ExternalVariables[Index];
386         Вызывает ensureMsgf(Desc.Name == Variable.GetName(), TEXT("Mismatch between compiled property bag variable name %s and external variable entry at same index %s"), *Desc.Name.ToString(), *Variable.GetName().ToString())
395 Вызывает InAsset->DefaultInjectionSite.Reset()
397 Если (!EditorData->DefaultInjectionSiteReference.IsNone())
399   Если (!InAsset->DefaultInjectionSite.IsValid())
401     Вызывает OutCompileContext.GetAssetCompileContext().Error(InAsset, LOCTEXT("MissingDefaultInjectionSiteError", "@@ Could not find default injection site: {0}"), FText::FromName(EditorData->DefaultInjectionSiteReference.GetName()))
403   Иначе
406     Если (EditorData->DefaultInjectionSiteReference.GetObject() == nullptr)
408       Вызывает OutCompileContext.GetAssetCompileContext().Warning(InAsset, LOCTEXT("DeprecatedNamedInjectionSiteWarning", "@@ Default injection site '{0}' uses a name-based reference. Please select a full reference to an asset's variable."), FText::FromName(EditorData->DefaultInjectionSiteReference.GetName()))
411     Записывает в InAsset->DefaultInjectionSite значение EditorData->DefaultInjectionSiteReference
```

<a id="sym-342670"></a>

## UE::UAF::UncookedOnly::FUtils::CompileVariables::__anon165520d40302

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 233 · function

```
UE::UAF::UncookedOnly::FUtils::CompileVariables::__anon165520d40302(const FText& InMessage)
```

Лямбда AST · строки 233–254

```
232 Захват лямбды — [InAsset, EditorData, SharedVariablesEntry, &OutCompileContext]
234 Объявляет — TWeakObjectPtr<UUAFRigVMAssetEditorData> WeakEditorData = EditorData;
235 Объявляет — TWeakObjectPtr<UUAFSharedVariablesEntry> WeakEntry = SharedVariablesEntry;
237 Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Error);
238 Вызывает Message->AddToken(FUObjectToken::Create(InAsset))
239 Вызывает Message->AddText(LOCTEXT("InvalidSharedVariableEntryFound", "Invalid shared variables entry found ({0})"), FText::FromString(SharedVariablesEntry->GetObjectPath().ToString()))
240 Вызывает Message->AddToken(FActionToken::Create(LOCTEXT("RemoveSharedVariablesEntry", "Remove Shared Variables entry"), LOCTEXT("RemoveSharedVariablesEntryDesc", "Removes the Shared Variables entry from the asset."), FOnActionTokenExecuted::CreateLambda([WeakEditorData, WeakEntry]() { UUAFRigVMAssetEditorData* EditorData = WeakEditorData.Get(); UUAFSharedVariablesEntry* Entry = WeakEntry.Get(); if (EditorData && Entry) { FScopedTransaction Transaction(LOCTEXT("RemoveSharedVariablesTransactionDesc", "Removing Shared Variables entry")); EditorData->RemoveEntry(Entry); } }), true))
253 Вызывает OutCompileContext.GetAssetCompileContext().Message(Message)
```

<a id="sym-342671"></a>

## UE::UAF::UncookedOnly::FUtils::CompileVariables::__anon165520d40302::__anon165520d40402

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 241 · function

```
UE::UAF::UncookedOnly::FUtils::CompileVariables::__anon165520d40302::__anon165520d40402()
```

Лямбда AST · строки 241–250

```
240 Захват лямбды — [WeakEditorData, WeakEntry]
242 Объявляет — UUAFRigVMAssetEditorData* EditorData = WeakEditorData.Get();
243 Объявляет — UUAFSharedVariablesEntry* Entry = WeakEntry.Get();
244 Если (EditorData && Entry)
246   Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveSharedVariablesTransactionDesc", "Removing Shared Variables entry"));
247   Вызывает EditorData->RemoveEntry(Entry)
```

<a id="sym-342672"></a>

## UE::UAF::UncookedOnly::SortByValuesArray

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 418 · function

```
void UE::UAF::UncookedOnly::SortByValuesArray(TArrayView<SortType> ToSort,TConstArrayView<ValueType> Values,const SortPredicate & SortPred)
```

AST · строки 418–453

```
420 Объявляет — const int32 NumValues = Values.Num();
421 Если (!ensureMsgf(ToSort.Num() == NumValues, TEXT("Values array must have same length as ToSort array, but did not (%d vs %d)"), NumValues, ToSort.Num()))
423   Завершает вызов без значения
427 Объявляет — TArray<int32> Indices;
428 Вызывает Indices.SetNumUninitialized(NumValues)
429 Цикл — for (int32 Idx = 0; Idx < NumValues; ++Idx)
431   Записывает в Indices[Idx] значение Idx
434 Вызывает Indices.Sort([&SortPred, &Values](int32 IdxA, int32 IdxB) { return SortPred(Values[IdxA], Values[IdxB]); })
440 Цикл — for (int32 Idx = 0; Idx < NumValues; ++Idx)
442   Объявляет — int32 SwapFromIndex = Indices[Idx];
443   Цикл с условием — while (SwapFromIndex < Idx)
445     Записывает в SwapFromIndex значение Indices[SwapFromIndex]
448   Если (SwapFromIndex != Idx)
450     Вызывает Swap(ToSort[Idx], ToSort[SwapFromIndex])
```

<a id="sym-342673"></a>

## UE::UAF::UncookedOnly::SortByValuesArray::__anon165520d40502

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 435 · function

```
UE::UAF::UncookedOnly::SortByValuesArray::__anon165520d40502(int32 IdxA, int32 IdxB)
```

Лямбда AST · строки 435–437

```
434 Захват лямбды — [&SortPred, &Values]
436 Возвращает SortPred(Values[IdxA], Values[IdxB])
```

<a id="sym-342674"></a>

## UE::UAF::UncookedOnly::FUtils::GetExternalVariables

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 455 · function

```
void UE::UAF::UncookedOnly::FUtils::GetExternalVariables(const UUAFRigVMAssetEditorData * EditorData,TArray<FRigVMExternalVariable> & OutVariables)
```

AST · строки 455–548

```
457 Вызывает GetInternalVariables(EditorData, OutVariables)
459 Объявляет — TSet<const UScriptStruct*> ReferencedVariableStructs;
460 Объявляет — TSet<const UUAFRigVMAsset*> ReferencedSharedVariableAssets;
461 Объявляет — TSet<TScriptInterface<const IRigVMRuntimeAssetInterface>> ReferencedSharedVariableRigVMAssets;
463 Объявляет — TSet<const UUAFRigVMAsset*> RecursiveSharedVariableAssets;
464 Объявляет — TSet<const UScriptStruct*> RecursiveSharedVariableStructs;
465 Объявляет — TSet<TScriptInterface<const IRigVMRuntimeAssetInterface>> RecursiveSharedVariableRigVMAssets;
467 Перебор — for(UUAFRigVMAssetEntry* Entry : EditorData->Entries)
469   Если (UUAFSharedVariablesEntry* SharedVariablesEntry = Cast<UUAFSharedVariablesEntry>(Entry))
471     Выбор ветви — switch (SharedVariablesEntry->GetType())
473       Ветка EAnimNextSharedVariablesType::Asset
475         Если (const UUAFSharedVariables* SharedVariablesAsset = SharedVariablesEntry->GetAsset())
477           Вызывает RetrieveReferencedSharedVariableSources(SharedVariablesAsset, RecursiveSharedVariableAssets, RecursiveSharedVariableStructs, RecursiveSharedVariableRigVMAssets)
478           Вызывает ReferencedSharedVariableAssets.Add(SharedVariablesAsset)
480         Выходит из ближайшего цикла или switch — break;
482       Ветка EAnimNextSharedVariablesType::Struct
484         Если (const UScriptStruct* SharedVariablesStruct = SharedVariablesEntry->GetStruct())
486           Вызывает ReferencedVariableStructs.Add(SharedVariablesStruct)
488         Выходит из ближайшего цикла или switch — break;
490       Ветка EAnimNextSharedVariablesType::RigVMAsset
492         Вызывает ReferencedSharedVariableRigVMAssets.Add(SharedVariablesEntry->GetRigVMAsset())
493         Выходит из ближайшего цикла или switch — break;
495       Ветка default
496         Вызывает checkNoEntry()
501 Вызывает ReferencedSharedVariableAssets.Append(RecursiveSharedVariableAssets)
502 Вызывает ReferencedVariableStructs.Append(RecursiveSharedVariableStructs)
503 Вызывает ReferencedSharedVariableRigVMAssets.Append(RecursiveSharedVariableRigVMAssets)
506 Перебор — for (const UUAFRigVMAsset* ReferencedVariableAsset : ReferencedSharedVariableAssets)
508   Вызывает GetInternalVariables(GetEditorData<const UUAFRigVMAssetEditorData>(ReferencedVariableAsset), OutVariables)
512 Перебор — for (const UScriptStruct* ReferencedVariableStruct : ReferencedVariableStructs)
514   Объявляет — TArray<int32> PropertyOffsets;
515   Объявляет — TArray<FRigVMExternalVariable> StructVariables;
516   Цикл — for (TFieldIterator<FProperty> It(ReferencedVariableStruct); It; ++It)
518     Объявляет — const FProperty* Property = *It;
519     Объявляет — const FGuid Guid = IAnimNextUncookedOnlyModule::Get().GetVariableGuidByName(Property->GetFName(), ReferencedVariableStruct);
520     Объявляет — const FRigVMExternalVariable Variable = FRigVMExternalVariable::Make(Guid, Property, nullptr);
521     Если (!Variable.IsValid(true))
523       Вызывает UE_LOGF(LogRigVM, Error, "%ls: Property '%ls' of type '%ls' is not valid.", *ReferencedVariableStruct->GetName(), *Property->GetName(), *Property->GetCPPType())
524       Переходит к следующей итерации — continue;
527     Вызывает StructVariables.Add(Variable)
528     Вызывает PropertyOffsets.Add(It->GetOffset_ForInternal())
531   Вызывает SortByValuesArray(MakeArrayView(StructVariables), MakeConstArrayView(PropertyOffsets), [](const int32 OffsetA, const int32 OffsetB) -> bool { return OffsetA < OffsetB; })
537   Вызывает OutVariables.Append(StructVariables)
540 Перебор — for (TScriptInterface<const IRigVMRuntimeAssetInterface> ReferencedVariableRigVMAsset : ReferencedSharedVariableRigVMAssets)
542   Если (ReferencedVariableRigVMAsset.GetInterface())
544     Объявляет — TArray<FRigVMExternalVariable> RigVMExternalVariables = const_cast<IRigVMRuntimeAssetInterface*>(ReferencedVariableRigVMAsset.GetInterface())->GetExternalVariables();
545     Вызывает OutVariables.Append(RigVMExternalVariables)
```

<a id="sym-342675"></a>

## UE::UAF::UncookedOnly::FUtils::GetExternalVariables::__anon165520d40602

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 533 · function

```
bool UE::UAF::UncookedOnly::FUtils::GetExternalVariables::__anon165520d40602(const int32 OffsetA, const int32 OffsetB)
```

Лямбда AST · строки 533–535

```
532 Захват лямбды — []
534 Возвращает OffsetA < OffsetB
```

<a id="sym-342676"></a>

## UE::UAF::UncookedOnly::FUtils::GetInternalVariables

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 550 · function

```
void UE::UAF::UncookedOnly::FUtils::GetInternalVariables(const UUAFRigVMAssetEditorData * EditorData,TArray<FRigVMExternalVariable> & OutVariables)
```

AST · строки 550–592

```
552 Объявляет — TArray<TPair<FName, FAnimNextParamType>> VariableInfo;
553 Объявляет — TArray<FRigVMExternalVariable> AssetVariables;
554 Вызывает EditorData->ForEachEntryOfType<UAnimNextVariableEntry>([AssetName = EditorData->GetAssetName(), &AssetVariables, &VariableInfo](const UAnimNextVariableEntry* Entry) { const FRigVMExternalVariable Variable = FRigVMExternalVariable::Make(Entry->GetGuid(), Entry->GetVariableName(), Entry->GetType().ToString(), const_cast<UObject*>(Entry->GetType().GetValueTypeObject()), Entry->Access == EAnimNextExportAccessSpecifier::Public, false); if (!Variable.IsValid(true)) { UE_LOGF(LogRigVM, Error, "%ls: Property '%ls' of type '%ls' is not valid.", *AssetName, *Entry->GetName(), *Variable.GetExtendedCPPType().ToString()); return true; } VariableInfo.Add({Entry->GetVariableName(), Entry->GetType() }); AssetVariables.Add(Variable); return true; })
571 Объявляет — FAnimNextRigVMAssetCompileContext CompileContext = { EditorData };
572 Объявляет — FRigVMCompileSettings Settings;
573 Объявляет — const FAnimNextGetVariableCompileContext GetVariableCompileContext = EditorData->GetVariableCompileContext(Settings, CompileContext);
574 Перебор — for (const FAnimNextProgrammaticVariable& ProgrammaticVariable : GetVariableCompileContext.GetProgrammaticVariables())
576   Вызывает VariableInfo.Add({ProgrammaticVariable.GetVariableName(), ProgrammaticVariable.GetType()})
577   Вызывает AssetVariables.Add(FRigVMExternalVariable::Make(ProgrammaticVariable.GetGuid(), ProgrammaticVariable.GetVariableName(), ProgrammaticVariable.GetType().ToString(), const_cast<UObject*>(ProgrammaticVariable.GetType().GetValueTypeObject()), false, false))
581 Вызывает SortByValuesArray(MakeArrayView(AssetVariables), MakeConstArrayView(VariableInfo), [](const TPair<FName, FAnimNextParamType>& A, const TPair<FName, FAnimNextParamType>& B)-> bool { if (A.Value.GetSize() != B.Value.GetSize()) { return A.Value.GetSize() > B.Value.GetSize(); } return A.Key.LexicalLess(B.Key); })
591 Вызывает OutVariables.Append(AssetVariables)
```

<a id="sym-342677"></a>

## UE::UAF::UncookedOnly::FUtils::GetInternalVariables::__anon165520d40702

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 555 · function

```
UE::UAF::UncookedOnly::FUtils::GetInternalVariables::__anon165520d40702(const UAnimNextVariableEntry* Entry)
```

Лямбда AST · строки 555–567

```
554 Захват лямбды — [AssetName = EditorData->GetAssetName(), &AssetVariables, &VariableInfo]
556 Объявляет — const FRigVMExternalVariable Variable = FRigVMExternalVariable::Make(Entry->GetGuid(), Entry->GetVariableName(), Entry->GetType().ToString(), const_cast<UObject*>(Entry->GetType().GetValueTypeObject()), Entry->Access == EAnimNextExportAccessSpecifier::Public, false);
557 Если (!Variable.IsValid(true))
559   Вызывает UE_LOGF(LogRigVM, Error, "%ls: Property '%ls' of type '%ls' is not valid.", *AssetName, *Entry->GetName(), *Variable.GetExtendedCPPType().ToString())
560   Возвращает true
563 Вызывает VariableInfo.Add({Entry->GetVariableName(), Entry->GetType() })
565 Вызывает AssetVariables.Add(Variable)
566 Возвращает true
```

<a id="sym-342678"></a>

## UE::UAF::UncookedOnly::FUtils::GetInternalVariables::__anon165520d40802

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 583 · function

```
bool UE::UAF::UncookedOnly::FUtils::GetInternalVariables::__anon165520d40802(const TPair<FName, FAnimNextParamType>& A, const TPair<FName, FAnimNextParamType>& B)
```

Лямбда AST · строки 583–590

```
582 Захват лямбды — []
584 Если (A.Value.GetSize() != B.Value.GetSize())
586   Возвращает A.Value.GetSize() > B.Value.GetSize()
589 Возвращает A.Key.LexicalLess(B.Key)
```

<a id="sym-342679"></a>

## UE::UAF::UncookedOnly::FUtils::RetrieveReferencedSharedVariableSources

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 594 · function

```
void UE::UAF::UncookedOnly::FUtils::RetrieveReferencedSharedVariableSources(const UUAFRigVMAsset * InAsset,TSet<const UUAFRigVMAsset * > & ReferencedVariableAssets,TSet<const UScriptStruct * > & ReferencedVariableStructs,TSet<TScriptInterface<const IRigVMRuntimeAssetInterface>> & ReferencedVariableRigVMAssets)
```

AST · строки 594–622

```
596 Объявляет — const UUAFRigVMAssetEditorData* EditorData = GetEditorData<UUAFRigVMAssetEditorData>(InAsset);
597 Вызывает EditorData->ForEachEntryOfType<UUAFSharedVariablesEntry>( [&ReferencedVariableAssets, &ReferencedVariableStructs, &ReferencedVariableRigVMAssets](const UUAFSharedVariablesEntry* Entry) { if (Entry->Asset) { ensure(!Entry->HasAllFlags(RF_NeedPostLoad)); bool IsAlreadyInSet = false; ReferencedVariableAssets.Add(Entry->Asset, &IsAlreadyInSet); if (!IsAlreadyInSet) { // We added an element, recurse RetrieveReferencedSharedVariableSources(Entry->Asset.Get(), ReferencedVariableAssets, ReferencedVariableStructs, ReferencedVariableRigVMAssets); } } else if (Entry->Struct) { ReferencedVariableStructs.Add(Entry->Struct); } else if (Entry->RigVMAsset) { ReferencedVariableRigVMAssets.Add(Entry->RigVMAsset); } return true; })
```

<a id="sym-342680"></a>

## UE::UAF::UncookedOnly::FUtils::RetrieveReferencedSharedVariableSources::__anon165520d40902

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 599 · function

```
UE::UAF::UncookedOnly::FUtils::RetrieveReferencedSharedVariableSources::__anon165520d40902(const UUAFSharedVariablesEntry* Entry)
```

Лямбда AST · строки 599–621

```
598 Захват лямбды — [&ReferencedVariableAssets, &ReferencedVariableStructs, &ReferencedVariableRigVMAssets]
600 Если (Entry->Asset)
602   Вызывает ensure(!Entry->HasAllFlags(RF_NeedPostLoad))
603   Объявляет — bool IsAlreadyInSet = false;
604   Вызывает ReferencedVariableAssets.Add(Entry->Asset, &IsAlreadyInSet)
605   Если (!IsAlreadyInSet)
608     Вызывает RetrieveReferencedSharedVariableSources(Entry->Asset.Get(), ReferencedVariableAssets, ReferencedVariableStructs, ReferencedVariableRigVMAssets)
612 Иначе
612   Если (Entry->Struct)
614     Вызывает ReferencedVariableStructs.Add(Entry->Struct)
616   Иначе
616     Если (Entry->RigVMAsset)
618       Вызывает ReferencedVariableRigVMAssets.Add(Entry->RigVMAsset)
620 Возвращает true
```

<a id="sym-342681"></a>

## UE::UAF::UncookedOnly::FUtils::CompileVariableBindings

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 624 · function

```
void UE::UAF::UncookedOnly::FUtils::CompileVariableBindings(const FRigVMCompileSettings & InSettings,UUAFRigVMAsset * InAsset,TArray<URigVMGraph * > & OutGraphs)
```

AST · строки 624–628

```
626 Вызывает CompileVariableBindingsInternal(InSettings, InAsset, OutGraphs, true)
627 Вызывает CompileVariableBindingsInternal(InSettings, InAsset, OutGraphs, false)
```

<a id="sym-342682"></a>

## UE::UAF::UncookedOnly::FUtils::CompileVariableBindingsInternal

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 630 · function

```
void UE::UAF::UncookedOnly::FUtils::CompileVariableBindingsInternal(const FRigVMCompileSettings & InSettings,UUAFRigVMAsset * InAsset,TArray<URigVMGraph * > & OutGraphs,bool bInThreadSafe)
```

AST · строки 630–753

```
632 Вызывает check(InAsset)
634 Объявляет — FModule& Module = FModuleManager::LoadModuleChecked<FModule>("UAFUncookedOnly");
635 Объявляет — UUAFRigVMAssetEditorData* EditorData = GetEditorData(InAsset);
636 Объявляет — TMap<IVariableBindingType*, TArray<IVariableBindingType::FBindingGraphInput>> BindingGroups;
638 Перебор — for(const UUAFRigVMAssetEntry* Entry : EditorData->Entries)
640   Объявляет — auto AddBindingForEntry = [bInThreadSafe, &Module, &BindingGroups](const IUAFRigVMVariableInterface* InVariable) { TConstStructView<FAnimNextVariableBindingData> Binding = InVariable->GetBinding(); if(!Binding.IsValid() || !Binding.Get<FAnimNextVariableBindingData>().IsValid()) { return; } if(Binding.Get<FAnimNextVariableBindingData>().IsThreadSafe() != bInThreadSafe) { return; } TSharedPtr<IVariableBindingType> BindingType = Module.FindVariableBindingType(Binding.GetScriptStruct()); if(!BindingType.IsValid()) { return; } TArray<IVariableBindingType::FBindingGraphInput>& Group = BindingGroups.FindOrAdd(BindingType.Get()); FRigVMTemplateArgumentType RigVMArg = InVariable->GetType().ToRigVMTemplateArgument(); Group.Add({ InVariable->GetVariableName(), RigVMArg.GetBaseCPPType(), RigVMArg.CPPTypeObject, Binding}); };
664   Если (const IUAFRigVMVariableInterface* Variable = Cast<IUAFRigVMVariableInterface>(Entry))
666     Вызывает AddBindingForEntry(Variable)
668   Иначе
668     Если (const UUAFSharedVariablesEntry* SharedVariables = Cast<UUAFSharedVariablesEntry>(Entry))
670       Если (const UUAFRigVMAsset* SharedVariablesAsset = SharedVariables->GetAsset())
672         Объявляет — const UUAFRigVMAssetEditorData* SharedVariablesEditorData = GetEditorData<const UUAFRigVMAssetEditorData>(SharedVariablesAsset);
673         Перебор — for(const UUAFRigVMAssetEntry* SharedVariablesEntry : SharedVariablesEditorData->Entries)
675           Если (const IUAFRigVMVariableInterface* SharedVariable = Cast<IUAFRigVMVariableInterface>(SharedVariablesEntry))
677             Вызывает AddBindingForEntry(SharedVariable)
684 Объявляет — const bool bHasBindings = BindingGroups.Num() > 0;
685 Объявляет — const bool bHasPublicVariablesToCopy = EditorData->IsA<UUAFSystem_EditorData>() && EditorData->HasPublicVariables() && bInThreadSafe;
686 Если (!bHasBindings && !bHasPublicVariablesToCopy)
689   Завершает вызов без значения
692 Объявляет — URigVMGraph* BindingGraph = NewObject<URigVMGraph>(EditorData, NAME_None, RF_Transient);
694 Объявляет — FRigVMClient* VMClient = EditorData->GetRigVMClient();
695 Объявляет — URigVMController* Controller = VMClient->GetOrCreateController(BindingGraph);
697 Объявляет — FRigVMControllerASTLinkCheckGuard LinkCheckGuard(Controller);
699 Объявляет — UScriptStruct* BindingsNodeType = bInThreadSafe ? FRigUnit_AnimNextExecuteBindings_WT::StaticStruct() : FRigUnit_AnimNextExecuteBindings_GT::StaticStruct();
700 Объявляет — URigVMNode* ExecuteBindingsNode = Controller->AddUnitNode(BindingsNodeType, FRigVMStruct::ExecuteName, FVector2D::ZeroVector, FString(), false);
701 Если (ExecuteBindingsNode == nullptr)
703   Вызывает InSettings.ReportError(TEXT("Could not spawn Execute Bindings node"))
704   Завершает вызов без значения
706 Объявляет — URigVMPin* ExecuteBindingsExecPin = ExecuteBindingsNode->FindPin(FRigVMStruct::ExecuteContextName.ToString());
707 Если (ExecuteBindingsExecPin == nullptr)
709   Вызывает InSettings.ReportError(TEXT("Could not find execute pin on Execute Bindings node"))
710   Завершает вызов без значения
712 Объявляет — URigVMPin* ExecPin = ExecuteBindingsExecPin;
715 Если (bHasPublicVariablesToCopy && bInThreadSafe)
717   Объявляет — URigVMNode* CopyProxyVariablesNode = Controller->AddUnitNode(FRigUnit_CopyModuleProxyVariables::StaticStruct(), FRigVMStruct::ExecuteName, FVector2D(200, 0.0f), FString(), false);
718   Если (CopyProxyVariablesNode == nullptr)
720     Вызывает InSettings.ReportError(TEXT("Could not spawn Copy System Proxy Variables node"))
721     Завершает вызов без значения
723   Объявляет — URigVMPin* CopyProxyVariablesExecPin = CopyProxyVariablesNode->FindPin(FRigVMStruct::ExecuteContextName.ToString());
724   Если (CopyProxyVariablesExecPin == nullptr)
726     Вызывает InSettings.ReportError(TEXT("Could not find execute pin on Copy System Proxy Variables node"))
727     Завершает вызов без значения
729   Объявляет — bool bLinkAdded = Controller->AddLink(ExecuteBindingsExecPin, CopyProxyVariablesExecPin, false);
730   Если (!bLinkAdded)
732     Вызывает InSettings.ReportError(TEXT("Could not link Copy System Proxy Variables node"))
733     Завершает вызов без значения
735   Записывает в ExecPin значение CopyProxyVariablesExecPin
738 Объявляет — IVariableBindingType::FBindingGraphFragmentArgs Args;
739 Записывает в Args.Event значение BindingsNodeType
740 Записывает в Args.Controller значение Controller
741 Записывает в Args.BindingGraph значение BindingGraph
742 Записывает в Args.ExecTail значение ExecPin
743 Записывает в Args.bThreadSafe значение bInThreadSafe
745 Объявляет — FVector2D Location(0.0f, 0.0f);
746 Перебор — for(const TPair<IVariableBindingType*, TArray<IVariableBindingType::FBindingGraphInput>>& BindingGroupPair : BindingGroups)
748   Записывает в Args.Inputs значение BindingGroupPair.Value
749   Вызывает BindingGroupPair.Key->BuildBindingGraphFragment(InSettings, Args, ExecPin, Location)
752 Вызывает OutGraphs.Add(BindingGraph)
```

<a id="sym-342683"></a>

## UE::UAF::UncookedOnly::FUtils::CompileVariableBindingsInternal::__anon165520d40a02

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 641 · function

```
UE::UAF::UncookedOnly::FUtils::CompileVariableBindingsInternal::__anon165520d40a02(const IUAFRigVMVariableInterface* InVariable)
```

Лямбда AST · строки 641–662

```
640 Захват лямбды — [bInThreadSafe, &Module, &BindingGroups]
642 Объявляет — TConstStructView<FAnimNextVariableBindingData> Binding = InVariable->GetBinding();
643 Если (!Binding.IsValid() || !Binding.Get<FAnimNextVariableBindingData>().IsValid())
645   Завершает вызов без значения
648 Если (Binding.Get<FAnimNextVariableBindingData>().IsThreadSafe() != bInThreadSafe)
650   Завершает вызов без значения
653 Объявляет — TSharedPtr<IVariableBindingType> BindingType = Module.FindVariableBindingType(Binding.GetScriptStruct());
654 Если (!BindingType.IsValid())
656   Завершает вызов без значения
659 Объявляет — TArray<IVariableBindingType::FBindingGraphInput>& Group = BindingGroups.FindOrAdd(BindingType.Get());
660 Объявляет — FRigVMTemplateArgumentType RigVMArg = InVariable->GetType().ToRigVMTemplateArgument();
661 Вызывает Group.Add({ InVariable->GetVariableName(), RigVMArg.GetBaseCPPType(), RigVMArg.CPPTypeObject, Binding})
```

<a id="sym-342684"></a>

## UE::UAF::UncookedOnly::FUtils::CanAddSharedVariablesReference

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 755 · function

```
bool UE::UAF::UncookedOnly::FUtils::CanAddSharedVariablesReference(UUAFRigVMAssetEditorData * InEditorData,const UUAFSharedVariables * InSharedVariables,FString * OutErrorMessage)
```

AST · строки 755–812

```
757 Объявляет — auto CheckForCircularity = [InEditorData](UUAFSharedVariables_EditorData* SourceEditorData, auto& InCheckForCircularity, TArray<const UUAFSharedVariables_EditorData*>& InOutReferenceChain) { TArray<const UUAFSharedVariables_EditorData*> ReferenceChain = InOutReferenceChain; ReferenceChain.Add(SourceEditorData); if(SourceEditorData == InEditorData) { InOutReferenceChain = ReferenceChain; return true; } for(UUAFRigVMAssetEntry* Entry : SourceEditorData->Entries) { if(UUAFSharedVariablesEntry* SharedVariablesEntry = Cast<UUAFSharedVariablesEntry>(Entry)) { // SharedVariables could be nullptr as the entry is a Struct based source, or the underlying asset (UUAFSharedVariablesEntry::ObjectPath) has been deleted if (const UUAFSharedVariables* SharedVariables = SharedVariablesEntry->GetAsset()) { UUAFSharedVariables_EditorData* EditorData = GetEditorData<UUAFSharedVariables_EditorData>(SharedVariables); if(InCheckForCircularity(EditorData, InCheckForCircularity, ReferenceChain)) { InOutReferenceChain = ReferenceChain; return true; } } } } return false; };
788 Если (UUAFSharedVariables_EditorData* SharedVariablesEditorData = GetEditorData<UUAFSharedVariables_EditorData>(InSharedVariables))
790   Объявляет — TArray<const UUAFSharedVariables_EditorData*> EditorDataReferenceChain;
791   Вызывает EditorDataReferenceChain.Add(Cast<UUAFSharedVariables_EditorData>(InEditorData))
792   Объявляет — const bool bResult = CheckForCircularity(SharedVariablesEditorData, CheckForCircularity, EditorDataReferenceChain);
794   Если (bResult && OutErrorMessage)
796     Объявляет — FString DependencyString;
797     Перебор — for (const UUAFSharedVariables_EditorData* EditorData : EditorDataReferenceChain)
799       Если (!DependencyString.IsEmpty())
801         Обновляет DependencyString операцией += с TEXT("\n\t")
803       Обновляет DependencyString операцией += с GetAsset<UUAFSharedVariables>(EditorData)->GetPackage()->GetFName().ToString()
805     Записывает в *OutErrorMessage значение FString::Printf(TEXT("Failed to add Shared Variables dependency as this would introduce a circular reference:\n\t%s"), *DependencyString)
808   Возвращает !bResult
811 Возвращает false
```

<a id="sym-342685"></a>

## UE::UAF::UncookedOnly::FUtils::CanAddSharedVariablesReference::__anon165520d40b02

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 758 · function

```
UE::UAF::UncookedOnly::FUtils::CanAddSharedVariablesReference::__anon165520d40b02(UUAFSharedVariables_EditorData* SourceEditorData, auto& InCheckForCircularity, TArray<const UUAFSharedVariables_EditorData*>& InOutReferenceChain)
```

Лямбда AST · строки 758–786

```
757 Захват лямбды — [InEditorData]
759 Объявляет — TArray<const UUAFSharedVariables_EditorData*> ReferenceChain = InOutReferenceChain;
760 Вызывает ReferenceChain.Add(SourceEditorData)
761 Если (SourceEditorData == InEditorData)
763   Записывает в InOutReferenceChain значение ReferenceChain
764   Возвращает true
767 Перебор — for(UUAFRigVMAssetEntry* Entry : SourceEditorData->Entries)
769   Если (UUAFSharedVariablesEntry* SharedVariablesEntry = Cast<UUAFSharedVariablesEntry>(Entry))
772     Если (const UUAFSharedVariables* SharedVariables = SharedVariablesEntry->GetAsset())
774       Объявляет — UUAFSharedVariables_EditorData* EditorData = GetEditorData<UUAFSharedVariables_EditorData>(SharedVariables);
776       Если (InCheckForCircularity(EditorData, InCheckForCircularity, ReferenceChain))
778         Записывает в InOutReferenceChain значение ReferenceChain
779         Возвращает true
785 Возвращает false
```

<a id="sym-342686"></a>

## UE::UAF::UncookedOnly::FUtils::RemoveSharedVariablesReference

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 814 · function

```
bool UE::UAF::UncookedOnly::FUtils::RemoveSharedVariablesReference(UUAFRigVMAssetEditorData * InEditorData,const FSoftObjectPath & SharedVariablesPath)
```

AST · строки 814–858

```
816 Объявляет — const FText AssetNameText = FText::FromName(InEditorData->GetTypedOuter<UUAFRigVMAsset>()->GetFName());
817 Если (UUAFSharedVariablesEntry* SharedVariableEntryToRemove = Cast<UUAFSharedVariablesEntry>(InEditorData->FindEntry(SharedVariablesPath.GetAssetFName())))
819   Объявляет — const FText SharedVariablesAssetNameText = FText::FromName(SharedVariablesPath.GetAssetFName());
820   Объявляет — const FText FormattedMessage = FText::Format(LOCTEXT("RemovingSharedAssetEntryFormat", "Removing {0} from {1}"), SharedVariablesAssetNameText, AssetNameText);
821   Объявляет — FScopedTransaction Transaction(FormattedMessage);
823   Если (const UUAFSharedVariables* SharedVariablesToRemove = SharedVariableEntryToRemove->GetAsset())
826     Объявляет — FAnimNextAssetRegistryExports VariableExports;
827     Вызывает GetExportedVariablesForAsset(SharedVariablesToRemove, VariableExports)
829     Вызывает VariableExports.ForEachExportOfType<FAnimNextVariableDeclarationData>([InEditorData, SharedVariablesPath](const FName& Identifier, const FAnimNextVariableDeclarationData& VariableDeclaration) -> bool { FAnimNextSoftVariableReference VariableReference = FAnimNextSoftVariableReference::FromName(Identifier, SharedVariablesPath); FAnimNextSoftVariableReference EmptyReference; ReplaceVariableReferences(InEditorData, VariableReference, EmptyReference); return true; })
838   Иначе
838     Если (const UScriptStruct* Struct = SharedVariableEntryToRemove->GetStruct())
841       Цикл — for (TFieldIterator<FProperty> It(Struct); It; ++It)
843         Объявляет — const FProperty* Property = *It;
844         Если (Property->HasAnyPropertyFlags(CPF_NativeAccessSpecifierPublic))
846           Объявляет — FAnimNextSoftVariableReference VariableReference = FAnimNextSoftVariableReference::FromName(Property->GetFName(), SharedVariablesPath);
847           Объявляет — FAnimNextSoftVariableReference EmptyReference;
848           Вызывает ReplaceVariableReferences(InEditorData, VariableReference, EmptyReference)
854   Возвращает InEditorData->RemoveEntry(SharedVariableEntryToRemove)
857 Возвращает false
```

<a id="sym-342687"></a>

## UE::UAF::UncookedOnly::FUtils::RemoveSharedVariablesReference::__anon165520d40c02

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 830 · function

```
bool UE::UAF::UncookedOnly::FUtils::RemoveSharedVariablesReference::__anon165520d40c02(const FName& Identifier, const FAnimNextVariableDeclarationData& VariableDeclaration)
```

Лямбда AST · строки 830–836

```
829 Захват лямбды — [InEditorData, SharedVariablesPath]
831 Объявляет — FAnimNextSoftVariableReference VariableReference = FAnimNextSoftVariableReference::FromName(Identifier, SharedVariablesPath);
832 Объявляет — FAnimNextSoftVariableReference EmptyReference;
833 Вызывает ReplaceVariableReferences(InEditorData, VariableReference, EmptyReference)
835 Возвращает true
```

<a id="sym-342688"></a>

## UE::UAF::UncookedOnly::FUtils::MakeFunctionExport

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 860 · function

```
FWorkspaceOutlinerItemExport UE::UAF::UncookedOnly::FUtils::MakeFunctionExport(const URigVMLibraryNode * FunctionNode,const FWorkspaceOutlinerItemExport & ParentExport)
```

AST · строки 860–885

```
862 Объявляет — FWorkspaceOutlinerItemExport Export;
864 Вызывает check(FunctionNode)
865 Если (const URigVMGraph* ContainedModelGraph = FunctionNode->GetContainedGraph())
867   Если (const UUAFRigVMAssetEditorData* EditorData = FunctionNode->GetTypedOuter<UUAFRigVMAssetEditorData>())
869     Если (URigVMEdGraph* EditorObject = Cast<URigVMEdGraph>(EditorData->GetEditorObjectForRigVMGraph(ContainedModelGraph)))
871       Объявляет — const FSoftObjectPath EditorObjectSoftObjPath = EditorObject;
872       Вызывает ensureMsgf(EditorObjectSoftObjPath.IsSubobject(), TEXT("EditorObject for RigVMFunctionReferenceNode Graph was not a subobject as expected."))
874       Объявляет — const FName Identifier = EditorObjectSoftObjPath.IsSubobject() ? *EditorObjectSoftObjPath.GetSubPathUtf8String() : FunctionNode->GetFName();
875       Записывает в Export значение FWorkspaceOutlinerItemExport(Identifier, ParentExport)
877       Вызывает Export.GetData().InitializeAsScriptStruct(FAnimNextGraphFunctionOutlinerData::StaticStruct())
878       Объявляет — FAnimNextGraphFunctionOutlinerData& FnGraphData = Export.GetData().GetMutable<FAnimNextGraphFunctionOutlinerData>();
879       Записывает в FnGraphData.SoftEditorObject значение EditorObject
884 Возвращает Export
```

<a id="sym-342689"></a>

## UE::UAF::UncookedOnly::FUtils::MakeCollapsedGraphExport

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 887 · function

```
FWorkspaceOutlinerItemExport UE::UAF::UncookedOnly::FUtils::MakeCollapsedGraphExport(const URigVMCollapseNode * CollapseNode,const FWorkspaceOutlinerItemExport & ParentExport)
```

AST · строки 887–909

```
889 Объявляет — FWorkspaceOutlinerItemExport Export;
890 Если (CollapseNode)
892   Если (IRigVMClientHost* OuterHost = CollapseNode->GetImplementingOuter<IRigVMClientHost>())
894     Если (URigVMEdGraph* EditorObject = Cast<URigVMEdGraph>(OuterHost->GetEditorObjectForRigVMGraph(CollapseNode->GetContainedGraph())))
896       Объявляет — const FSoftObjectPath EditorObjectSoftObjPath = EditorObject;
897       Вызывает ensureMsgf(EditorObjectSoftObjPath.IsSubobject(), TEXT("EditorObject for RigVMCollapseNode Graph was not a subobject as expected."))
899       Объявляет — const FName Identifier = EditorObjectSoftObjPath.IsSubobject() ? *EditorObjectSoftObjPath.GetSubPathUtf8String() : CollapseNode->GetFName();
900       Записывает в Export значение FWorkspaceOutlinerItemExport(Identifier, ParentExport)
901       Вызывает Export.GetData().InitializeAsScriptStruct(FAnimNextCollapseGraphOutlinerData::StaticStruct())
902       Объявляет — FAnimNextCollapseGraphOutlinerData& FnGraphData = Export.GetData().GetMutable<FAnimNextCollapseGraphOutlinerData>();
903       Записывает в FnGraphData.SoftEditorObject значение EditorObject
908 Возвращает Export
```

<a id="sym-342690"></a>

## UE::UAF::UncookedOnly::FUtils::MakeAssetReferenceExport

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 911 · function

```
FWorkspaceOutlinerItemExport UE::UAF::UncookedOnly::FUtils::MakeAssetReferenceExport(const FSoftObjectPath & ReferencedAssetPath,const FWorkspaceOutlinerItemExport & ParentExport,bool bShouldExpand)
```

AST · строки 911–922

```
913 Вызывает check(ReferencedAssetPath.IsValid())
915 Объявляет — FWorkspaceOutlinerItemExport Export = FWorkspaceOutlinerItemExport(FName(ReferencedAssetPath.ToString()), ParentExport);
916 Вызывает Export.GetData().InitializeAs<FWorkspaceOutlinerAssetReferenceItemData>()
917 Объявляет — FWorkspaceOutlinerAssetReferenceItemData& Data = Export.GetData().GetMutable<FWorkspaceOutlinerAssetReferenceItemData>();
918 Записывает в Data.ReferredObjectPath значение ReferencedAssetPath
919 Записывает в Data.bShouldExpandReference значение bShouldExpand
921 Возвращает Export
```

<a id="sym-342691"></a>

## UE::UAF::UncookedOnly::FUtils::GetAsset

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 924 · function

```
UUAFRigVMAsset * UE::UAF::UncookedOnly::FUtils::GetAsset(UUAFRigVMAssetEditorData * InEditorData)
```

AST · строки 924–928

```
926 Вызывает check(InEditorData)
927 Возвращает CastChecked<UUAFRigVMAsset>(InEditorData->GetOuter())
```

<a id="sym-342692"></a>

## UE::UAF::UncookedOnly::FUtils::GetEditorData

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 930 · function

```
UUAFRigVMAssetEditorData * UE::UAF::UncookedOnly::FUtils::GetEditorData(UUAFRigVMAsset * InAsset)
```

AST · строки 930–934

```
932 Вызывает check(InAsset)
933 Возвращает CastChecked<UUAFRigVMAssetEditorData>(InAsset->EditorData)
```

<a id="sym-342693"></a>

## UE::UAF::UncookedOnly::FUtils::GetEditorData

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 936 · function

```
const UUAFRigVMAssetEditorData * UE::UAF::UncookedOnly::FUtils::GetEditorData(const UUAFRigVMAsset * InAsset)
```

AST · строки 936–940

```
938 Вызывает check(InAsset)
939 Возвращает CastChecked<UUAFRigVMAssetEditorData>(InAsset->EditorData)
```

<a id="sym-342694"></a>

## UE::UAF::UncookedOnly::FUtils::GetParamTypeFromPinType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 942 · function

```
FAnimNextParamType UE::UAF::UncookedOnly::FUtils::GetParamTypeFromPinType(const FEdGraphPinType & InPinType)
```

AST · строки 942–1050

```
944 Объявляет — FAnimNextParamType::EValueType ValueType = FAnimNextParamType::EValueType::None;
945 Объявляет — FAnimNextParamType::EContainerType ContainerType = FAnimNextParamType::EContainerType::None;
946 Объявляет — UObject* ValueTypeObject = nullptr;
948 Если (InPinType.PinCategory == UEdGraphSchema_K2::PC_Boolean)
950   Записывает в ValueType значение FAnimNextParamType::EValueType::Bool
952 Иначе
952   Если (InPinType.PinCategory == UEdGraphSchema_K2::PC_Byte)
954     Если (UEnum* Enum = Cast<UEnum>(InPinType.PinSubCategoryObject.Get()))
956       Записывает в ValueType значение FAnimNextParamType::EValueType::Enum
957       Записывает в ValueTypeObject значение Enum
959     Иначе
961       Записывает в ValueType значение FAnimNextParamType::EValueType::Byte
964   Иначе
964     Если (InPinType.PinCategory == UEdGraphSchema_K2::PC_Int)
966       Записывает в ValueType значение FAnimNextParamType::EValueType::Int32
968     Иначе
968       Если (InPinType.PinCategory == UEdGraphSchema_K2::PC_Int64)
970         Записывает в ValueType значение FAnimNextParamType::EValueType::Int64
972       Иначе
972         Если (InPinType.PinCategory == UEdGraphSchema_K2::PC_Real)
974           Если (InPinType.PinSubCategory == UEdGraphSchema_K2::PC_Float)
976             Записывает в ValueType значение FAnimNextParamType::EValueType::Float
978           Иначе
978             Если (InPinType.PinSubCategory == UEdGraphSchema_K2::PC_Double)
980               Записывает в ValueType значение FAnimNextParamType::EValueType::Double
982             Иначе
984               Вызывает ensure(false)
987         Иначе
987           Если (InPinType.PinCategory == UEdGraphSchema_K2::PC_Float)
989             Записывает в ValueType значение FAnimNextParamType::EValueType::Float
991           Иначе
991             Если (InPinType.PinCategory == UEdGraphSchema_K2::PC_Double)
993               Записывает в ValueType значение FAnimNextParamType::EValueType::Double
995             Иначе
995               Если (InPinType.PinCategory == UEdGraphSchema_K2::PC_Name)
997                 Записывает в ValueType значение FAnimNextParamType::EValueType::Name
999               Иначе
999                 Если (InPinType.PinCategory == UEdGraphSchema_K2::PC_String)
1001                   Записывает в ValueType значение FAnimNextParamType::EValueType::String
1003                 Иначе
1003                   Если (InPinType.PinCategory == UEdGraphSchema_K2::PC_Text)
1005                     Записывает в ValueType значение FAnimNextParamType::EValueType::Text
1007                   Иначе
1007                     Если (InPinType.PinCategory == UEdGraphSchema_K2::PC_Enum)
1009                       Записывает в ValueType значение FAnimNextParamType::EValueType::Enum
1010                       Записывает в ValueTypeObject значение Cast<UEnum>(InPinType.PinSubCategoryObject.Get())
1011                       Вызывает ensure(ValueTypeObject)
1013                     Иначе
1013                       Если (InPinType.PinCategory == UEdGraphSchema_K2::PC_Struct)
1015                         Записывает в ValueType значение FAnimNextParamType::EValueType::Struct
1016                         Записывает в ValueTypeObject значение Cast<UScriptStruct>(InPinType.PinSubCategoryObject.Get())
1018                       Иначе
1018                         Если (InPinType.PinCategory == UEdGraphSchema_K2::PC_Object || InPinType.PinCategory == UEdGraphSchema_K2::AllObjectTypes)
1020                           Записывает в ValueType значение FAnimNextParamType::EValueType::Object
1021                           Записывает в ValueTypeObject значение Cast<UClass>(InPinType.PinSubCategoryObject.Get())
1023                         Иначе
1023                           Если (InPinType.PinCategory == UEdGraphSchema_K2::PC_SoftObject)
1025                             Записывает в ValueType значение FAnimNextParamType::EValueType::SoftObject
1026                             Записывает в ValueTypeObject значение Cast<UClass>(InPinType.PinSubCategoryObject.Get())
1027                             Вызывает ensure(ValueTypeObject)
1029                           Иначе
1029                             Если (InPinType.PinCategory == UEdGraphSchema_K2::PC_SoftClass)
1031                               Записывает в ValueType значение FAnimNextParamType::EValueType::SoftClass
1032                               Записывает в ValueTypeObject значение Cast<UClass>(InPinType.PinSubCategoryObject.Get())
1033                               Вызывает ensure(ValueTypeObject)
1036 Если (InPinType.ContainerType == EPinContainerType::Array)
1038   Записывает в ContainerType значение FAnimNextParamType::EContainerType::Array
1040 Иначе
1040   Если (InPinType.ContainerType == EPinContainerType::Set)
1042     Вызывает ensureMsgf(false, TEXT("Set pins are not yet supported"))
1044 Если (InPinType.ContainerType == EPinContainerType::Map)
1046   Вызывает ensureMsgf(false, TEXT("Map pins are not yet supported"))
1049 Возвращает FAnimNextParamType(ValueType, ContainerType, ValueTypeObject)
```

<a id="sym-342695"></a>

## UE::UAF::UncookedOnly::FUtils::GetPinTypeFromParamType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 1052 · function

```
FEdGraphPinType UE::UAF::UncookedOnly::FUtils::GetPinTypeFromParamType(const FAnimNextParamType & InParamType)
```

AST · строки 1052–1136

```
1054 Объявляет — FEdGraphPinType PinType;
1055 Записывает в PinType.PinSubCategory значение NAME_None
1058 Выбор ветви — switch (InParamType.ContainerType)
1060   Ветка FAnimNextParamType::EContainerType::Array
1061     Записывает в PinType.ContainerType значение EPinContainerType::Array
1062     Выходит из ближайшего цикла или switch — break;
1063   Ветка default
1064     Записывает в PinType.ContainerType значение EPinContainerType::None
1068 Выбор ветви — switch (InParamType.ValueType)
1070   Ветка EPropertyBagPropertyType::Bool
1071     Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Boolean
1072     Выходит из ближайшего цикла или switch — break;
1073   Ветка EPropertyBagPropertyType::Byte
1074     Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Byte
1075     Выходит из ближайшего цикла или switch — break;
1076   Ветка EPropertyBagPropertyType::Int32
1077     Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Int
1078     Выходит из ближайшего цикла или switch — break;
1079   Ветка EPropertyBagPropertyType::Int64
1080     Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Int64
1081     Выходит из ближайшего цикла или switch — break;
1082   Ветка EPropertyBagPropertyType::Float
1083     Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Real
1084     Записывает в PinType.PinSubCategory значение UEdGraphSchema_K2::PC_Float
1085     Выходит из ближайшего цикла или switch — break;
1086   Ветка EPropertyBagPropertyType::Double
1087     Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Real
1088     Записывает в PinType.PinSubCategory значение UEdGraphSchema_K2::PC_Double
1089     Выходит из ближайшего цикла или switch — break;
1090   Ветка EPropertyBagPropertyType::Name
1091     Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Name
1092     Выходит из ближайшего цикла или switch — break;
1093   Ветка EPropertyBagPropertyType::String
1094     Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_String
1095     Выходит из ближайшего цикла или switch — break;
1096   Ветка EPropertyBagPropertyType::Text
1097     Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Text
1098     Выходит из ближайшего цикла или switch — break;
1099   Ветка EPropertyBagPropertyType::Enum
1100     Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Enum
1101     Записывает в PinType.PinSubCategoryObject значение const_cast<UObject*>(InParamType.ValueTypeObject.Get())
1102     Если (UEnum* Enum = Cast<UEnum>(PinType.PinSubCategoryObject))
1104       Если (Enum->GetMaxEnumValue() <= (int64)std::numeric_limits<uint8>::max())
1107         Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Byte
1110     Выходит из ближайшего цикла или switch — break;
1111   Ветка EPropertyBagPropertyType::Struct
1112     Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Struct
1113     Записывает в PinType.PinSubCategoryObject значение const_cast<UObject*>(InParamType.ValueTypeObject.Get())
1114     Выходит из ближайшего цикла или switch — break;
1115   Ветка EPropertyBagPropertyType::Object
1116     Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Object
1117     Записывает в PinType.PinSubCategoryObject значение const_cast<UObject*>(InParamType.ValueTypeObject.Get())
1118     Выходит из ближайшего цикла или switch — break;
1119   Ветка EPropertyBagPropertyType::SoftObject
1120     Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_SoftObject
1121     Записывает в PinType.PinSubCategoryObject значение const_cast<UObject*>(InParamType.ValueTypeObject.Get())
1122     Выходит из ближайшего цикла или switch — break;
1123   Ветка EPropertyBagPropertyType::Class
1124     Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Class
1125     Записывает в PinType.PinSubCategoryObject значение const_cast<UObject*>(InParamType.ValueTypeObject.Get())
1126     Выходит из ближайшего цикла или switch — break;
1127   Ветка EPropertyBagPropertyType::SoftClass
1128     Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_SoftClass
1129     Записывает в PinType.PinSubCategoryObject значение const_cast<UObject*>(InParamType.ValueTypeObject.Get())
1130     Выходит из ближайшего цикла или switch — break;
1131   Ветка default
1132     Выходит из ближайшего цикла или switch — break;
1135 Возвращает PinType
```

<a id="sym-342696"></a>

## UE::UAF::UncookedOnly::FUtils::GetRigVMArgTypeFromParamType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 1138 · function

```
FRigVMTemplateArgumentType UE::UAF::UncookedOnly::FUtils::GetRigVMArgTypeFromParamType(const FAnimNextParamType & InParamType)
```

AST · строки 1138–1217

```
1140 Объявляет — FRigVMTemplateArgumentType ArgType;
1142 Объявляет — FString CPPTypeString;
1145 Выбор ветви — switch (InParamType.ValueType)
1147   Ветка EPropertyBagPropertyType::Bool
1148     Записывает в CPPTypeString значение RigVMTypeUtils::BoolType
1149     Выходит из ближайшего цикла или switch — break;
1150   Ветка EPropertyBagPropertyType::Byte
1151     Записывает в CPPTypeString значение RigVMTypeUtils::UInt8Type
1152     Выходит из ближайшего цикла или switch — break;
1153   Ветка EPropertyBagPropertyType::Int32
1154     Записывает в CPPTypeString значение RigVMTypeUtils::UInt32Type
1155     Выходит из ближайшего цикла или switch — break;
1156   Ветка EPropertyBagPropertyType::Int64
1157     Вызывает ensureMsgf(false, TEXT("Unhandled value type %d"), EnumToUnderlyingType(InParamType.ValueType))
1158     Выходит из ближайшего цикла или switch — break;
1159   Ветка EPropertyBagPropertyType::Float
1160     Записывает в CPPTypeString значение RigVMTypeUtils::FloatType
1161     Выходит из ближайшего цикла или switch — break;
1162   Ветка EPropertyBagPropertyType::Double
1163     Записывает в CPPTypeString значение RigVMTypeUtils::DoubleType
1164     Выходит из ближайшего цикла или switch — break;
1165   Ветка EPropertyBagPropertyType::Name
1166     Записывает в CPPTypeString значение RigVMTypeUtils::FNameType
1167     Выходит из ближайшего цикла или switch — break;
1168   Ветка EPropertyBagPropertyType::String
1169     Записывает в CPPTypeString значение RigVMTypeUtils::FStringType
1170     Выходит из ближайшего цикла или switch — break;
1171   Ветка EPropertyBagPropertyType::Text
1172     Вызывает ensureMsgf(false, TEXT("Unhandled value type %d"), EnumToUnderlyingType(InParamType.ValueType))
1173     Выходит из ближайшего цикла или switch — break;
1174   Ветка EPropertyBagPropertyType::Enum
1175     Записывает в CPPTypeString значение RigVMTypeUtils::CPPTypeFromEnum(Cast<UEnum>(InParamType.ValueTypeObject.Get()))
1176     Записывает в ArgType.CPPTypeObject значение const_cast<UObject*>(InParamType.ValueTypeObject.Get())
1177     Выходит из ближайшего цикла или switch — break;
1178   Ветка EPropertyBagPropertyType::Struct
1179     Записывает в CPPTypeString значение RigVMTypeUtils::GetUniqueStructTypeName(Cast<UScriptStruct>(InParamType.ValueTypeObject.Get()))
1180     Записывает в ArgType.CPPTypeObject значение const_cast<UObject*>(InParamType.ValueTypeObject.Get())
1181     Выходит из ближайшего цикла или switch — break;
1182   Ветка EPropertyBagPropertyType::Object
1183     Записывает в CPPTypeString значение RigVMTypeUtils::CPPTypeFromObject(Cast<UClass>(InParamType.ValueTypeObject.Get()), RigVMTypeUtils::EClassArgType::AsObject)
1184     Записывает в ArgType.CPPTypeObject значение const_cast<UObject*>(InParamType.ValueTypeObject.Get())
1185     Выходит из ближайшего цикла или switch — break;
1186   Ветка EPropertyBagPropertyType::SoftObject
1187     Вызывает ensureMsgf(false, TEXT("Unhandled value type %d"), EnumToUnderlyingType(InParamType.ValueType))
1188     Выходит из ближайшего цикла или switch — break;
1189   Ветка EPropertyBagPropertyType::Class
1190     Записывает в CPPTypeString значение RigVMTypeUtils::CPPTypeFromObject(Cast<UClass>(InParamType.ValueTypeObject.Get()), RigVMTypeUtils::EClassArgType::AsClass)
1191     Записывает в ArgType.CPPTypeObject значение const_cast<UObject*>(InParamType.ValueTypeObject.Get())
1192     Выходит из ближайшего цикла или switch — break;
1193   Ветка EPropertyBagPropertyType::SoftClass
1194     Вызывает ensureMsgf(false, TEXT("Unhandled value type %d"), EnumToUnderlyingType(InParamType.ValueType))
1195     Выходит из ближайшего цикла или switch — break;
1196   Ветка default
1197     Вызывает ensureMsgf(false, TEXT("Unhandled value type %d"), EnumToUnderlyingType(InParamType.ValueType))
1198     Выходит из ближайшего цикла или switch — break;
1202 Выбор ветви — switch (InParamType.ContainerType)
1204   Ветка FAnimNextParamType::EContainerType::None
1205     Выходит из ближайшего цикла или switch — break;
1206   Ветка FAnimNextParamType::EContainerType::Array
1207     Записывает в CPPTypeString значение FString::Printf(RigVMTypeUtils::TArrayTemplate, *CPPTypeString)
1208     Выходит из ближайшего цикла или switch — break;
1209   Ветка default
1210     Вызывает ensureMsgf(false, TEXT("Unhandled container type %d"), EnumToUnderlyingType(InParamType.ContainerType))
1211     Выходит из ближайшего цикла или switch — break;
1214 Записывает в ArgType.CPPType значение *CPPTypeString
1216 Возвращает ArgType
```

<a id="sym-342697"></a>

## UE::UAF::UncookedOnly::FUtils::SetupEventGraph

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 1219 · function

```
void UE::UAF::UncookedOnly::FUtils::SetupEventGraph(URigVMController * InController,UScriptStruct * InEventStruct,FName InEventName,bool bPrintPythonCommand)
```

AST · строки 1219–1241

```
1222 Вызывает InController->RemoveNodes(InController->GetGraph()->GetNodes())
1224 Если (InEventStruct->IsChildOf(FRigUnit_AnimNextUserEvent::StaticStruct()))
1226   Объявляет — FRigUnit_AnimNextUserEvent Defaults;
1227   Записывает в Defaults.Name значение InEventName
1228   Записывает в Defaults.SortOrder значение InEventName.GetNumber()
1229   Вызывает InController->AddUnitNodeWithDefaults(InEventStruct, Defaults, FRigVMStruct::ExecuteName, FVector2D(0.0f, 0.0f), FString(), false)
1231 Иначе
1231   Если (InEventStruct == FRigVMFunction_UserDefinedEvent::StaticStruct())
1233     Объявляет — FRigVMFunction_UserDefinedEvent Defaults;
1234     Записывает в Defaults.EventName значение InEventName
1235     Вызывает InController->AddUnitNodeWithDefaults(InEventStruct, Defaults, FRigVMStruct::ExecuteName, FVector2D(0.0f, 0.0f), FString(), false)
1237   Иначе
1239     Вызывает InController->AddUnitNode(InEventStruct, FRigVMStruct::ExecuteName, FVector2D(0.0f, 0.0f), FString(), false)
```

<a id="sym-342698"></a>

## UE::UAF::UncookedOnly::FUtils::FindVariableType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 1243 · function

```
FAnimNextParamType UE::UAF::UncookedOnly::FUtils::FindVariableType(const FAnimNextVariableReference & InVariableReference)
```

AST · строки 1243–1271

```
1246 Если (const UScriptStruct* Struct = Cast<UScriptStruct>(InVariableReference.GetObject()))
1248   Если (const FProperty* Property = Struct->FindPropertyByName(InVariableReference.GetName()))
1250     Возвращает FAnimNextParamType::FromProperty(Property)
1253 Иначе
1253   Если (const UUAFRigVMAsset* Asset = Cast<UUAFRigVMAsset>(InVariableReference.GetObject()))
1255     Объявляет — UUAFRigVMAssetEditorData* AssetEditorData = CastChecked<UUAFRigVMAssetEditorData>(Asset->EditorData);
1256     Вызывает AssetEditorData->ConditionalPreload()
1257     Если (const IUAFRigVMVariableInterface* Variable = Cast<IUAFRigVMVariableInterface>(AssetEditorData->FindEntry(InVariableReference.GetName())))
1259       Возвращает Variable->GetType()
1262   Иначе
1262     Если (const IRigVMRuntimeAssetInterface* RigVMAsset = Cast<IRigVMRuntimeAssetInterface>(InVariableReference.GetObject()))
1264       Если (const FProperty* Property = InVariableReference.ResolveProperty())
1266         Возвращает FAnimNextParamType::FromProperty(Property)
1270 Возвращает FAnimNextParamType()
```

<a id="sym-342699"></a>

## UE::UAF::UncookedOnly::FUtils::FindVariableType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 1274 · function

```
FAnimNextParamType UE::UAF::UncookedOnly::FUtils::FindVariableType(const FAnimNextSoftVariableReference & InSoftVariableReference)
```

AST · строки 1274–1332

```
1277 Если (InSoftVariableReference.GetSoftObjectPath().GetLongPackageName().StartsWith(TEXT("/Script/")))
1279   Если (const UScriptStruct* Struct = Cast<UScriptStruct>(InSoftVariableReference.GetSoftObjectPath().TryLoad()))
1281     Если (const FProperty* Property = Struct->FindPropertyByName(InSoftVariableReference.GetName()))
1283       Возвращает FAnimNextParamType::FromProperty(Property)
1287 Иначе
1290   Объявляет — FAssetData AssetData = IAssetRegistry::GetChecked().GetAssetByObjectPath(InSoftVariableReference.GetSoftObjectPath());
1293   Если (const UUAFRigVMAsset* Asset = Cast<UUAFRigVMAsset>(AssetData.FastGetAsset(false)))
1295     Объявляет — const UUAFRigVMAssetEditorData* EditorData = GetEditorData<UUAFRigVMAssetEditorData>(Asset);
1296     Объявляет — FAnimNextAssetRegistryExports Exports;
1298     Объявляет — FAssetRegistryTagsContextData ContextData(EditorData, EAssetRegistryTagsCaller::Uncategorized);
1299     Объявляет — const FAssetRegistryTagsContext Context(ContextData);
1300     Вызывает GetAssetVariableExports(EditorData, Exports, Context)
1302     Перебор — for(const FAnimNextExport& Export : Exports.Exports)
1304       Объявляет — const FAnimNextVariableDeclarationData* Data = Export.Data.GetPtr<FAnimNextVariableDeclarationData>();
1305       Если (Export.Identifier == InSoftVariableReference.GetName() && Data)
1307         Возвращает Data->Type
1311   Иначе
1314     Объявляет — FAnimNextAssetRegistryExports Exports;
1315     Если (GetExportedVariablesForAsset(AssetData, Exports))
1317       Перебор — for(const FAnimNextExport& Export : Exports.Exports)
1319         Если (Export.Identifier == InSoftVariableReference.GetName())
1321           Если (const FAnimNextVariableDeclarationData* VariableDeclaration = Export.Data.GetPtr<FAnimNextVariableDeclarationData>())
1323             Возвращает VariableDeclaration->Type
1331 Возвращает FAnimNextParamType()
```

<a id="sym-342700"></a>

## UE::UAF::UncookedOnly::FUtils::GetExportedVariablesForAsset

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 1334 · function

```
bool UE::UAF::UncookedOnly::FUtils::GetExportedVariablesForAsset(const FAssetData & InAsset,FAnimNextAssetRegistryExports & OutExports)
```

AST · строки 1334–1337

```
1336 Возвращает GetExportsOfTypeForAsset<FAnimNextVariableDeclarationData>(InAsset, OutExports)
```

<a id="sym-342701"></a>

## UE::UAF::UncookedOnly::FUtils::GetExportedVariablesFromAssetRegistry

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 1339 · function

```
bool UE::UAF::UncookedOnly::FUtils::GetExportedVariablesFromAssetRegistry(TMap<FAssetData,FAnimNextAssetRegistryExports> & OutExports)
```

AST · строки 1339–1342

```
1341 Возвращает GetExportsOfTypeFromAssetRegistry<FAnimNextVariableDeclarationData>(OutExports)
```

<a id="sym-342702"></a>

## UE::UAF::UncookedOnly::FUtils::GetAssetFunctions

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 1344 · function

```
void UE::UAF::UncookedOnly::FUtils::GetAssetFunctions(const UUAFRigVMAssetEditorData * InEditorData,FRigVMGraphFunctionHeaderArray & OutExports)
```

AST · строки 1344–1354

```
1346 Перебор — for (const FRigVMGraphFunctionData& FunctionData : InEditorData->GraphFunctionStore.PublicFunctions)
1349   Если (FunctionData.CompilationData.IsValid())
1351     Вызывает OutExports.Headers.Add(FunctionData.Header)
```

<a id="sym-342703"></a>

## UE::UAF::UncookedOnly::FUtils::GetAssetPrivateFunctions

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 1356 · function

```
void UE::UAF::UncookedOnly::FUtils::GetAssetPrivateFunctions(const UUAFRigVMAssetEditorData * InEditorData,FRigVMGraphFunctionHeaderArray & OutExports)
```

AST · строки 1356–1363

```
1358 Перебор — for (const FRigVMGraphFunctionData& FunctionData : InEditorData->GraphFunctionStore.PrivateFunctions)
1361   Вызывает OutExports.Headers.Add(FunctionData.Header)
```

<a id="sym-342704"></a>

## UE::UAF::UncookedOnly::FUtils::GetExportedFunctionsFromAssetRegistry

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 1365 · function

```
bool UE::UAF::UncookedOnly::FUtils::GetExportedFunctionsFromAssetRegistry(FName Tag,TMap<FAssetData,FRigVMGraphFunctionHeaderArray> & OutExports)
```

AST · строки 1365–1388

```
1367 Объявляет — TArray<FAssetData> AssetData;
1368 Вызывает IAssetRegistry::GetChecked().GetAssetsByTags({ Tag }, AssetData)
1370 Объявляет — const FArrayProperty* HeadersProperty = CastField<FArrayProperty>(FRigVMGraphFunctionHeaderArray::StaticStruct()->FindPropertyByName(TEXT("Headers")));
1372 Перебор — for (const FAssetData& Asset : AssetData)
1374   Объявляет — const FString TagValue = Asset.GetTagValueRef<FString>(Tag);
1375   Объявляет — FRigVMGraphFunctionHeaderArray AssetExports;
1377   Если (HeadersProperty->ImportText_Direct(*TagValue, &AssetExports, nullptr, EPropertyPortFlags::PPF_None) != nullptr)
1379     Если (AssetExports.Headers.Num() > 0)
1381       Объявляет — FRigVMGraphFunctionHeaderArray& AssetArray = OutExports.FindOrAdd(Asset);
1382       Вызывает AssetArray.Headers.Append(MoveTemp(AssetExports.Headers))
1387 Возвращает OutExports.Num() > 0
```

<a id="sym-342705"></a>

## UE::UAF::UncookedOnly::AddParamToSet

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 1390 · function

```
void UE::UAF::UncookedOnly::AddParamToSet(const FAnimNextExport & InNewParam,TSet<FAnimNextExport> & OutExports)
```

AST · строки 1390–1408

```
1392 Если (FAnimNextExport* ExistingEntry = OutExports.Find(InNewParam))
1394   Объявляет — const FAnimNextVariableDeclarationData* NewData = InNewParam.Data.GetPtr<FAnimNextVariableDeclarationData>();
1395   Объявляет — FAnimNextVariableDeclarationData* ExistingData = ExistingEntry->Data.GetMutablePtr<FAnimNextVariableDeclarationData>();
1396   Вызывает check(NewData && ExistingData)
1398   Если (ExistingData->Type != NewData->Type)
1400     Вызывает UE_LOGFMT(LogAnimation, Warning, "Type mismatch between parameter {ParameterName}. {ParamType1} vs {ParamType1}", InNewParam.Identifier, NewData->Type.ToString(), ExistingData->Type.ToString())
1402   Обновляет ExistingData->Flags операцией |= с NewData->Flags
1404 Иначе
1406   Вызывает OutExports.Add(InNewParam)
```

<a id="sym-342706"></a>

## UE::UAF::UncookedOnly::FUtils::GetAssetVariableExports

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 1410 · function

```
void UE::UAF::UncookedOnly::FUtils::GetAssetVariableExports(const UUAFRigVMAssetEditorData * EditorData,FAnimNextAssetRegistryExports & OutExports,FAssetRegistryTagsContext Context)
```

AST · строки 1410–1417

```
1412 Вызывает OutExports.Exports.Reserve(EditorData->Entries.Num())
1414 Объявляет — TSet<FAnimNextExport> ExportSet;
1415 Вызывает GetAssetVariableExports(EditorData, ExportSet, Context)
1416 Вызывает OutExports.Exports.Append(ExportSet.Array())
```

<a id="sym-342707"></a>

## UE::UAF::UncookedOnly::FUtils::GetAssetVariableExports

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 1419 · function

```
void UE::UAF::UncookedOnly::FUtils::GetAssetVariableExports(const UUAFRigVMAssetEditorData * InEditorData,TSet<FAnimNextExport> & OutExports,FAssetRegistryTagsContext Context,EAnimNextExportedVariableFlags InFlags)
```

AST · строки 1419–1469

```
1421 Перебор — for(const UUAFRigVMAssetEntry* Entry : InEditorData->Entries)
1423   Если (const UAnimNextVariableEntry* VariableEntry = Cast<UAnimNextVariableEntry>(Entry))
1425     Объявляет — const bool bReferencedVariableEntry = EnumHasAnyFlags(InFlags, EAnimNextExportedVariableFlags::Referenced);
1427     Объявляет — EAnimNextExportedVariableFlags Flags = bReferencedVariableEntry ? InFlags : EAnimNextExportedVariableFlags::Declared | InFlags;
1428     Если (VariableEntry->GetExportAccessSpecifier() == EAnimNextExportAccessSpecifier::Public)
1430       Обновляет Flags операцией |= с EAnimNextExportedVariableFlags::Public
1433     Объявляет — FAnimNextExport ParameterExport = FAnimNextExport::MakeExport<FAnimNextVariableDeclarationData>(VariableEntry->GetExportName(), VariableEntry->GetExportType(), VariableEntry->GetGuid(), Flags);
1434     Вызывает AddParamToSet(ParameterExport, OutExports)
1436   Иначе
1436     Если (const UUAFSharedVariablesEntry* DataInterfaceEntry = Cast<UUAFSharedVariablesEntry>(Entry))
1438       Выбор ветви — switch(DataInterfaceEntry->Type)
1440         Ветка EAnimNextSharedVariablesType::Asset
1441           Если (const UUAFSharedVariables* SharedVariablesAsset = DataInterfaceEntry->Asset)
1443             Объявляет — UUAFSharedVariables_EditorData* EditorData = GetEditorData<UUAFSharedVariables_EditorData>(SharedVariablesAsset);
1444             Вызывает GetAssetVariableExports(EditorData, OutExports, Context, EAnimNextExportedVariableFlags::Referenced)
1446           Выходит из ближайшего цикла или switch — break;
1447         Ветка EAnimNextSharedVariablesType::Struct
1448           Если (const UScriptStruct* Struct = DataInterfaceEntry->Struct)
1450             Вызывает GetStructVariableExports(Struct, OutExports)
1452           Выходит из ближайшего цикла или switch — break;
1456   Если (const IUAFRigVMGraphInterface* GraphInterface = Cast<IUAFRigVMGraphInterface>(Entry))
1458     Если (URigVMEdGraph* RigVMEdGraph = GraphInterface->GetEdGraph())
1460       Вызывает GetSubGraphVariableExportsRecursive(RigVMEdGraph, OutExports)
1465 Перебор — for (const TObjectPtr<URigVMEdGraph>& FunctionGraph : InEditorData->FunctionEdGraphs)
1467   Вызывает GetSubGraphVariableExportsRecursive(FunctionGraph, OutExports)
```

<a id="sym-342708"></a>

## UE::UAF::UncookedOnly::FUtils::GetStructVariableExports

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 1471 · function

```
void UE::UAF::UncookedOnly::FUtils::GetStructVariableExports(const UScriptStruct * Struct,TSet<FAnimNextExport> & OutExports)
```

AST · строки 1471–1483

```
1473 Объявляет — constexpr EAnimNextExportedVariableFlags Flags = EAnimNextExportedVariableFlags::Declared | EAnimNextExportedVariableFlags::Public;
1474 Цикл — for (TFieldIterator<FProperty> It(Struct); It; ++It)
1476   Если (const FProperty* Property = *It)
1478     Объявляет — const FName PropertyName = Property->GetFName();
1479     Объявляет — FAnimNextExport ParameterExport = FAnimNextExport::MakeExport<FAnimNextVariableDeclarationData>(PropertyName, FAnimNextParamType::FromProperty(Property), GenerateScriptStructPropertyGUID(Property), Flags);
1480     Вызывает AddParamToSet(ParameterExport, OutExports)
```

<a id="sym-342709"></a>

## UE::UAF::UncookedOnly::FUtils::GetAssetWorkspaceExports

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 1485 · function

```
void UE::UAF::UncookedOnly::FUtils::GetAssetWorkspaceExports(const UUAFRigVMAssetEditorData * EditorData,FWorkspaceOutlinerItemExports & OutExports,FAssetRegistryTagsContext Context)
```

AST · строки 1485–1584

```
1487 Объявляет — FWorkspaceOutlinerItemExport AssetIdentifier = FWorkspaceOutlinerItemExport(EditorData->GetOuter()->GetFName(), EditorData->GetOuter());
1489 Объявляет — const int32 RootExportIndex = OutExports.Exports.Num() - 1;
1491 Объявляет — int32 SharedVariablesGroupIndex = INDEX_NONE;
1492 Объявляет — auto AddSharedVariablesGroupEntry = [&SharedVariablesGroupIndex, &OutExports, RootExportIndex]() { const FWorkspaceOutlinerItemExport& ParentExport = OutExports.Exports[RootExportIndex]; FWorkspaceOutlinerItemExport& GroupExport = OutExports.Exports.Add_GetRef(FWorkspaceOutlinerItemExport(FName("SharedVariablesGroup"), ParentExport)); GroupExport.GetData().InitializeAs<FWorkspaceOutlinerGroupItemData>(); GroupExport.GetData().GetMutable<FWorkspaceOutlinerGroupItemData>().GroupName = TEXT("Shared Variables"); GroupExport.GetData().GetMutable<FWorkspaceOutlinerGroupItemData>().GroupIcon = *FSlateIconFinder::FindIconBrushForClass(UUAFSharedVariables::StaticClass()); SharedVariablesGroupIndex = OutExports.Exports.Num() - 1; };
1504 Вызывает EditorData->ForEachEntryOfType<UUAFSharedVariablesEntry>([&OutExports, &SharedVariablesGroupIndex, AddSharedVariablesGroupEntry](const UUAFSharedVariablesEntry* SharedVariablesEntry) { if(SharedVariablesEntry) { if (SharedVariablesGroupIndex == INDEX_NONE) { AddSharedVariablesGroupEntry(); } const FSoftObjectPath ObjectPath = [SharedVariablesEntry]() -> FSoftObjectPath { switch(SharedVariablesEntry->Type) { case EAnimNextSharedVariablesType::Asset: { const UUAFRigVMAsset* Asset = SharedVariablesEntry->Asset; return Asset; } case EAnimNextSharedVariablesType::Struct: { const UScriptStruct* Struct = SharedVariablesEntry->Struct; return Struct; } } return nullptr; }(); if (ObjectPath.IsValid()) { OutExports.Exports.Add(MakeAssetReferenceExport(ObjectPath, OutExports.Exports[SharedVariablesGroupIndex], false)); } } return true; })
1541 Объявляет — int32 GraphsGroupIndex = INDEX_NONE;
1542 Объявляет — auto AddGraphsGroupEntry = [&GraphsGroupIndex, &OutExports, RootExportIndex]() { const FWorkspaceOutlinerItemExport& ParentExport = OutExports.Exports[RootExportIndex]; FWorkspaceOutlinerItemExport& GroupExport = OutExports.Exports.Add_GetRef(FWorkspaceOutlinerItemExport(FName("GraphsGroup"), ParentExport)); GroupExport.GetData().InitializeAs<FWorkspaceOutlinerGroupItemData>(); GroupExport.GetData().GetMutable<FWorkspaceOutlinerGroupItemData>().GroupName = TEXT("Graphs"); GroupExport.GetData().GetMutable<FWorkspaceOutlinerGroupItemData>().GroupIcon = *FAppStyle::GetBrush(TEXT("GraphEditor.EventGraph_24x")); GraphsGroupIndex = OutExports.Exports.Num() - 1; };
1553 Вызывает EditorData->ForEachEntryOfType<IUAFRigVMGraphInterface>([&EditorData, &OutExports, AssetIdentifier, &Context, &GraphsGroupIndex, &AddGraphsGroupEntry](IUAFRigVMGraphInterface* GraphInterface) { UUAFRigVMAssetEntry* Entry = CastChecked<UUAFRigVMAssetEntry>(GraphInterface); if (Entry->IsHiddenInOutliner()) { if (URigVMEdGraph* RigVMEdGraph = GraphInterface->GetEdGraph()) { GetSubGraphWorkspaceExportsRecursive(EditorData, OutExports, AssetIdentifier, INDEX_NONE, RigVMEdGraph, Context); } } else { if (GraphsGroupIndex == INDEX_NONE) { AddGraphsGroupEntry(); } FWorkspaceOutlinerItemExport& Export = OutExports.Exports.Add_GetRef(FWorkspaceOutlinerItemExport(Entry->GetEntryName(), OutExports.Exports[GraphsGroupIndex])); Export.GetData().InitializeAsScriptStruct(FAnimNextGraphOutlinerData::StaticStruct()); FAnimNextGraphOutlinerData& GraphData = Export.GetData().GetMutable<FAnimNextGraphOutlinerData>(); GraphData.SoftEntryPtr = Entry; if (URigVMEdGraph* RigVMEdGraph = GraphInterface->GetEdGraph()) { const int32 ExportIndex = OutExports.Exports.Num() - 1; GetSubGraphWorkspaceExportsRecursive(EditorData, OutExports, OutExports.Exports[ExportIndex], ExportIndex, RigVMEdGraph, Context); } } return true; })
```

<a id="sym-342710"></a>

## UE::UAF::UncookedOnly::FUtils::GetAssetWorkspaceExports::__anon165520d40d02

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 1493 · function

```
UE::UAF::UncookedOnly::FUtils::GetAssetWorkspaceExports::__anon165520d40d02()
```

Лямбда AST · строки 1493–1501

```
1492 Захват лямбды — [&SharedVariablesGroupIndex, &OutExports, RootExportIndex]
1494 Объявляет — const FWorkspaceOutlinerItemExport& ParentExport = OutExports.Exports[RootExportIndex];
1495 Объявляет — FWorkspaceOutlinerItemExport& GroupExport = OutExports.Exports.Add_GetRef(FWorkspaceOutlinerItemExport(FName("SharedVariablesGroup"), ParentExport));
1496 Вызывает GroupExport.GetData().InitializeAs<FWorkspaceOutlinerGroupItemData>()
1497 Записывает в GroupExport.GetData().GetMutable<FWorkspaceOutlinerGroupItemData>().GroupName значение TEXT("Shared Variables")
1498 Записывает в GroupExport.GetData().GetMutable<FWorkspaceOutlinerGroupItemData>().GroupIcon значение *FSlateIconFinder::FindIconBrushForClass(UUAFSharedVariables::StaticClass())
1500 Записывает в SharedVariablesGroupIndex значение OutExports.Exports.Num() - 1
```

<a id="sym-342711"></a>

## UE::UAF::UncookedOnly::FUtils::GetAssetWorkspaceExports::__anon165520d40e02

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 1505 · function

```
UE::UAF::UncookedOnly::FUtils::GetAssetWorkspaceExports::__anon165520d40e02(const UUAFSharedVariablesEntry* SharedVariablesEntry)
```

Лямбда AST · строки 1505–1538

```
1504 Захват лямбды — [&OutExports, &SharedVariablesGroupIndex, AddSharedVariablesGroupEntry]
1506 Если (SharedVariablesEntry)
1508   Если (SharedVariablesGroupIndex == INDEX_NONE)
1510     Вызывает AddSharedVariablesGroupEntry()
1513   Объявляет — const FSoftObjectPath ObjectPath = [SharedVariablesEntry]() -> FSoftObjectPath { switch(SharedVariablesEntry->Type) { case EAnimNextSharedVariablesType::Asset: { const UUAFRigVMAsset* Asset = SharedVariablesEntry->Asset; return Asset; } case EAnimNextSharedVariablesType::Struct: { const UScriptStruct* Struct = SharedVariablesEntry->Struct; return Struct; } } return nullptr; }();
1532   Если (ObjectPath.IsValid())
1534     Вызывает OutExports.Exports.Add(MakeAssetReferenceExport(ObjectPath, OutExports.Exports[SharedVariablesGroupIndex], false))
1537 Возвращает true
```

<a id="sym-342712"></a>

## UE::UAF::UncookedOnly::FUtils::GetAssetWorkspaceExports::__anon165520d40e02::__anon165520d40f02

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 1514 · function

```
FSoftObjectPath UE::UAF::UncookedOnly::FUtils::GetAssetWorkspaceExports::__anon165520d40e02::__anon165520d40f02()
```

Лямбда AST · строки 1514–1530

```
1513 Захват лямбды — [SharedVariablesEntry]
1515 Выбор ветви — switch(SharedVariablesEntry->Type)
1517   Ветка EAnimNextSharedVariablesType::Asset
1519     Объявляет — const UUAFRigVMAsset* Asset = SharedVariablesEntry->Asset;
1520     Возвращает Asset
1522   Ветка EAnimNextSharedVariablesType::Struct
1524     Объявляет — const UScriptStruct* Struct = SharedVariablesEntry->Struct;
1525     Возвращает Struct
1529 Возвращает nullptr
```

<a id="sym-342713"></a>

## UE::UAF::UncookedOnly::FUtils::GetAssetWorkspaceExports::__anon165520d41002

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 1543 · function

```
UE::UAF::UncookedOnly::FUtils::GetAssetWorkspaceExports::__anon165520d41002()
```

Лямбда AST · строки 1543–1551

```
1542 Захват лямбды — [&GraphsGroupIndex, &OutExports, RootExportIndex]
1544 Объявляет — const FWorkspaceOutlinerItemExport& ParentExport = OutExports.Exports[RootExportIndex];
1545 Объявляет — FWorkspaceOutlinerItemExport& GroupExport = OutExports.Exports.Add_GetRef(FWorkspaceOutlinerItemExport(FName("GraphsGroup"), ParentExport));
1546 Вызывает GroupExport.GetData().InitializeAs<FWorkspaceOutlinerGroupItemData>()
1547 Записывает в GroupExport.GetData().GetMutable<FWorkspaceOutlinerGroupItemData>().GroupName значение TEXT("Graphs")
1548 Записывает в GroupExport.GetData().GetMutable<FWorkspaceOutlinerGroupItemData>().GroupIcon значение *FAppStyle::GetBrush(TEXT("GraphEditor.EventGraph_24x"))
1550 Записывает в GraphsGroupIndex значение OutExports.Exports.Num() - 1
```

<a id="sym-342714"></a>

## UE::UAF::UncookedOnly::FUtils::GetAssetWorkspaceExports::__anon165520d41102

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 1554 · function

```
UE::UAF::UncookedOnly::FUtils::GetAssetWorkspaceExports::__anon165520d41102(IUAFRigVMGraphInterface* GraphInterface)
```

Лямбда AST · строки 1554–1583

```
1553 Захват лямбды — [&EditorData, &OutExports, AssetIdentifier, &Context, &GraphsGroupIndex, &AddGraphsGroupEntry]
1555 Объявляет — UUAFRigVMAssetEntry* Entry = CastChecked<UUAFRigVMAssetEntry>(GraphInterface);
1556 Если (Entry->IsHiddenInOutliner())
1558   Если (URigVMEdGraph* RigVMEdGraph = GraphInterface->GetEdGraph())
1560     Вызывает GetSubGraphWorkspaceExportsRecursive(EditorData, OutExports, AssetIdentifier, INDEX_NONE, RigVMEdGraph, Context)
1563 Иначе
1565   Если (GraphsGroupIndex == INDEX_NONE)
1567     Вызывает AddGraphsGroupEntry()
1570   Объявляет — FWorkspaceOutlinerItemExport& Export = OutExports.Exports.Add_GetRef(FWorkspaceOutlinerItemExport(Entry->GetEntryName(), OutExports.Exports[GraphsGroupIndex]));
1572   Вызывает Export.GetData().InitializeAsScriptStruct(FAnimNextGraphOutlinerData::StaticStruct())
1573   Объявляет — FAnimNextGraphOutlinerData& GraphData = Export.GetData().GetMutable<FAnimNextGraphOutlinerData>();
1574   Записывает в GraphData.SoftEntryPtr значение Entry
1576   Если (URigVMEdGraph* RigVMEdGraph = GraphInterface->GetEdGraph())
1578     Объявляет — const int32 ExportIndex = OutExports.Exports.Num() - 1;
1579     Вызывает GetSubGraphWorkspaceExportsRecursive(EditorData, OutExports, OutExports.Exports[ExportIndex], ExportIndex, RigVMEdGraph, Context)
1582 Возвращает true
```

<a id="sym-342715"></a>

## UE::UAF::UncookedOnly::FUtils::ProcessPinAssetReferences

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 1586 · function

```
void UE::UAF::UncookedOnly::FUtils::ProcessPinAssetReferences(const URigVMPin * InPin,FWorkspaceOutlinerItemExports & OutExports,const FWorkspaceOutlinerItemExport & RootExport,int32 ParentExportIndex)
```

AST · строки 1586–1713

```
1588 Объявляет — auto HandleSoftObjectPath = [&ParentExportIndex, &RootExport, &OutExports](const FSoftObjectPath& InSoftObjectPath) { // Only add export if object is loaded, or the path actually points to an asset FAssetData ReferenceAssetData; if (InSoftObjectPath.ResolveObject() || IAssetRegistry::GetChecked().TryGetAssetByObjectPath(InSoftObjectPath, ReferenceAssetData) == UE::AssetRegistry::EExists::Exists) { const FWorkspaceOutlinerItemExport& ParentExport = ParentExportIndex == INDEX_NONE ? RootExport : OutExports.Exports[ParentExportIndex]; OutExports.Exports.Add(MakeAssetReferenceExport(InSoftObjectPath, ParentExport, true)); } };
1599 Если (InPin)
1601   Объявляет — const UObject* TypeObject = InPin->GetCPPTypeObject();
1602   Если (Cast<UClass>(TypeObject))
1604     Объявляет — FSoftObjectPath ObjectPath(InPin->GetDefaultValue());
1605     Если (ObjectPath.IsValid())
1607       Вызывает HandleSoftObjectPath(ObjectPath)
1609     Иначе
1612       Объявляет — auto HandleDirectPinVariableLink = [&HandleSoftObjectPath](const IUAFRigVMVariableInterface* InVariableInterface) { FString DefaultValue; InVariableInterface->GetDefaultValueString(DefaultValue); const FSoftObjectPath ObjectPath = FSoftObjectPath(DefaultValue); if (ObjectPath.IsValid()) { HandleSoftObjectPath(ObjectPath); } };
1625       Перебор — for (URigVMPin* LinkedPin : InPin->GetLinkedSourcePins())
1627         Объявляет — const URigVMNode* LinkedNode = LinkedPin->GetNode();
1628         Если (const UUAFSharedVariableNode* LinkedSharedVariableNode = Cast<UUAFSharedVariableNode>(LinkedNode))
1630           Если (LinkedSharedVariableNode->Type == EAnimNextSharedVariablesType::Asset && LinkedSharedVariableNode->Asset)
1632             Если (const UUAFRigVMAssetEditorData* EditorData = GetEditorData<const UUAFRigVMAssetEditorData, const UUAFSharedVariables>(LinkedSharedVariableNode->Asset))
1634               Если (IUAFRigVMVariableInterface* VariableInterface = Cast<IUAFRigVMVariableInterface>(EditorData->FindEntry(LinkedSharedVariableNode->GetVariableName())))
1636                 Вызывает HandleDirectPinVariableLink(VariableInterface)
1641         Иначе
1641           Если (const URigVMVariableNode* LinkedVariableNode = Cast<URigVMVariableNode>(LinkedNode))
1643             Если (UUAFRigVMAssetEditorData* EditorData = InPin->GetTypedOuter<UUAFRigVMAssetEditorData>())
1645               Если (IUAFRigVMVariableInterface* VariableInterface = Cast<IUAFRigVMVariableInterface>(EditorData->FindEntry(LinkedVariableNode->GetVariableName())))
1647                 Вызывает HandleDirectPinVariableLink(VariableInterface)
1654       Если (InPin->GetParentPin())
1656         Объявляет — auto HandleParentPinVariableLink = [&HandleSoftObjectPath](const IUAFRigVMVariableInterface* InVariableInterface, const URigVMPin* InPin) { const FAnimNextParamType& ParameterType = InVariableInterface->GetType(); if (ParameterType.GetValueType() == FAnimNextParamType::EValueType::Struct && ParameterType.GetContainerType() == FAnimNextParamType::EContainerType::None) { if (const UScriptStruct* TypeStruct = Cast<UScriptStruct>(ParameterType.GetValueTypeObject())) { if (const FProperty* StructPinProperty = TypeStruct->FindPropertyByName(InPin->GetFName())) { FString DefaultValue; StructPinProperty->ExportTextItem_InContainer(DefaultValue, InVariableInterface->GetValuePtr(), nullptr, nullptr, 0 ); const FSoftObjectPath ObjectPath = FSoftObjectPath(DefaultValue); if (ObjectPath.IsValid()) { HandleSoftObjectPath(ObjectPath); } } } } };
1677         Перебор — for (URigVMPin* LinkedPin : InPin->GetParentPin()->GetLinkedSourcePins())
1679           Объявляет — const URigVMNode* LinkedNode = LinkedPin->GetNode();
1680           Если (const UUAFSharedVariableNode* LinkedSharedVariableNode = Cast<UUAFSharedVariableNode>(LinkedNode))
1682             Если (LinkedSharedVariableNode->Type == EAnimNextSharedVariablesType::Asset && LinkedSharedVariableNode->Asset)
1684               Если (const UUAFRigVMAssetEditorData* EditorData = GetEditorData<const UUAFRigVMAssetEditorData, const UUAFSharedVariables>(LinkedSharedVariableNode->Asset))
1686                 Если (IUAFRigVMVariableInterface* VariableInterface = Cast<IUAFRigVMVariableInterface>(EditorData->FindEntry(LinkedSharedVariableNode->GetVariableName())))
1688                   Вызывает HandleParentPinVariableLink(VariableInterface, InPin)
1693           Иначе
1693             Если (const URigVMVariableNode* LinkedVariableNode = Cast<URigVMVariableNode>(LinkedNode))
1695               Если (UUAFRigVMAssetEditorData* EditorData = InPin->GetTypedOuter<UUAFRigVMAssetEditorData>())
1697                 Если (IUAFRigVMVariableInterface* VariableInterface = Cast<IUAFRigVMVariableInterface>(EditorData->FindEntry(LinkedVariableNode->GetVariableName())))
1699                   Вызывает HandleParentPinVariableLink(VariableInterface, InPin)
1708   Перебор — for (const URigVMPin* SubPin : InPin->GetSubPins())
1710     Вызывает ProcessPinAssetReferences(SubPin, OutExports, RootExport, ParentExportIndex)
```

<a id="sym-342716"></a>

## UE::UAF::UncookedOnly::FUtils::ProcessPinAssetReferences::__anon165520d41202

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 1589 · function

```
UE::UAF::UncookedOnly::FUtils::ProcessPinAssetReferences::__anon165520d41202(const FSoftObjectPath& InSoftObjectPath)
```

Лямбда AST · строки 1589–1597

```
1588 Захват лямбды — [&ParentExportIndex, &RootExport, &OutExports]
1591 Объявляет — FAssetData ReferenceAssetData;
1592 Если (InSoftObjectPath.ResolveObject() || IAssetRegistry::GetChecked().TryGetAssetByObjectPath(InSoftObjectPath, ReferenceAssetData) == UE::AssetRegistry::EExists::Exists)
1594   Объявляет — const FWorkspaceOutlinerItemExport& ParentExport = ParentExportIndex == INDEX_NONE ? RootExport : OutExports.Exports[ParentExportIndex];
1595   Вызывает OutExports.Exports.Add(MakeAssetReferenceExport(InSoftObjectPath, ParentExport, true))
```

<a id="sym-342717"></a>

## UE::UAF::UncookedOnly::FUtils::ProcessPinAssetReferences::__anon165520d41302

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 1613 · function

```
UE::UAF::UncookedOnly::FUtils::ProcessPinAssetReferences::__anon165520d41302(const IUAFRigVMVariableInterface* InVariableInterface)
```

Лямбда AST · строки 1613–1622

```
1612 Захват лямбды — [&HandleSoftObjectPath]
1614 Объявляет — FString DefaultValue;
1615 Вызывает InVariableInterface->GetDefaultValueString(DefaultValue)
1616 Объявляет — const FSoftObjectPath ObjectPath = FSoftObjectPath(DefaultValue);
1618 Если (ObjectPath.IsValid())
1620   Вызывает HandleSoftObjectPath(ObjectPath)
```

<a id="sym-342718"></a>

## UE::UAF::UncookedOnly::FUtils::ProcessPinAssetReferences::__anon165520d41402

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 1657 · function

```
UE::UAF::UncookedOnly::FUtils::ProcessPinAssetReferences::__anon165520d41402(const IUAFRigVMVariableInterface* InVariableInterface, const URigVMPin* InPin)
```

Лямбда AST · строки 1657–1675

```
1656 Захват лямбды — [&HandleSoftObjectPath]
1658 Объявляет — const FAnimNextParamType& ParameterType = InVariableInterface->GetType();
1659 Если (ParameterType.GetValueType() == FAnimNextParamType::EValueType::Struct && ParameterType.GetContainerType() == FAnimNextParamType::EContainerType::None)
1661   Если (const UScriptStruct* TypeStruct = Cast<UScriptStruct>(ParameterType.GetValueTypeObject()))
1663     Если (const FProperty* StructPinProperty = TypeStruct->FindPropertyByName(InPin->GetFName()))
1665       Объявляет — FString DefaultValue;
1666       Вызывает StructPinProperty->ExportTextItem_InContainer(DefaultValue, InVariableInterface->GetValuePtr(), nullptr, nullptr, 0 )
1667       Объявляет — const FSoftObjectPath ObjectPath = FSoftObjectPath(DefaultValue);
1668       Если (ObjectPath.IsValid())
1670         Вызывает HandleSoftObjectPath(ObjectPath)
```

<a id="sym-342719"></a>

## UE::UAF::UncookedOnly::FUtils::GetSubGraphWorkspaceExportsRecursive

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 1715 · function

```
void UE::UAF::UncookedOnly::FUtils::GetSubGraphWorkspaceExportsRecursive(const UUAFRigVMAssetEditorData * EditorData,FWorkspaceOutlinerItemExports & OutExports,const FWorkspaceOutlinerItemExport & RootExport,int32 ParentExportIndex,URigVMEdGraph * RigVMEdGraph,FAssetRegistryTagsContext Context)
```

AST · строки 1715–1787

```
1717 Если (RigVMEdGraph == nullptr)
1719   Завершает вызов без значения
1723 Если (!Context.IsSaving())
1725   Перебор — for (const TObjectPtr<class UEdGraphNode>& Node : RigVMEdGraph->Nodes)
1727     Если (URigVMEdGraphNode* RigVMEdNode = Cast<URigVMEdGraphNode>(Node))
1729       Если (URigVMTemplateNode* TemplateRigVMNode = Cast<URigVMTemplateNode>(RigVMEdNode->GetModelNode()))
1731         Если (TemplateRigVMNode->GetScriptStruct() && TemplateRigVMNode->GetScriptStruct()->IsChildOf(FRigUnit_AnimNextBase::StaticStruct()))
1733           Перебор — for (URigVMPin* ModelPin : TemplateRigVMNode->GetPins())
1735             Если (ModelPin->GetDirection() == ERigVMPinDirection::Input)
1737               Объявляет — auto HandlePin = [&OutExports, &RootExport, ParentExportIndex](const URigVMPin* InPin) { if (InPin->GetMetaData(TEXT("ExportAsReference")) == TEXT("true")) { ProcessPinAssetReferences(InPin, OutExports, RootExport, ParentExportIndex); } };
1745               Вызывает HandlePin(ModelPin)
1747               Перебор — for (URigVMPin* TraitPin : ModelPin->GetSubPins())
1749                 Вызывает HandlePin(TraitPin)
1760 Перебор — for (const TObjectPtr<UEdGraph>& SubGraph : RigVMEdGraph->SubGraphs)
1762   Объявляет — URigVMEdGraph* EditorObject = Cast<URigVMEdGraph>(SubGraph);
1763   Если (IsValid(EditorObject))
1765     Если (ensure(EditorObject->GetModel()))
1768       Объявляет — const URigVMCollapseNode* CollapseNode = ExactCast<URigVMCollapseNode>(EditorObject->GetModel()->GetOuter());
1769       Если (CollapseNode)
1771         Объявляет — const FSoftObjectPath EditorObjectSoftObjPath = EditorObject;
1772         Вызывает ensureMsgf(EditorObjectSoftObjPath.IsSubobject(), TEXT("EditorObject for RigVMCollapseNode Graph was not a subobject as expected."))
1774         Объявляет — const FWorkspaceOutlinerItemExport& ParentExport = ParentExportIndex == INDEX_NONE ? RootExport : OutExports.Exports[ParentExportIndex];
1775         Объявляет — const FName Identifier = EditorObjectSoftObjPath.IsSubobject() ? *EditorObjectSoftObjPath.GetSubPathUtf8String() : CollapseNode->GetFName();
1776         Объявляет — FWorkspaceOutlinerItemExport& Export = OutExports.Exports.Add_GetRef(FWorkspaceOutlinerItemExport(Identifier, ParentExport));
1777         Вызывает Export.GetData().InitializeAsScriptStruct(FAnimNextCollapseGraphOutlinerData::StaticStruct())
1778         Объявляет — FAnimNextCollapseGraphOutlinerData& FnGraphData = Export.GetData().GetMutable<FAnimNextCollapseGraphOutlinerData>();
1779         Записывает в FnGraphData.SoftEditorObject значение EditorObject
1781         Объявляет — int32 ExportIndex = OutExports.Exports.Num() - 1;
1782         Вызывает GetSubGraphWorkspaceExportsRecursive(EditorData, OutExports, RootExport, ExportIndex, EditorObject, Context)
```

<a id="sym-342720"></a>

## UE::UAF::UncookedOnly::FUtils::GetSubGraphWorkspaceExportsRecursive::__anon165520d41502

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 1738 · function

```
UE::UAF::UncookedOnly::FUtils::GetSubGraphWorkspaceExportsRecursive::__anon165520d41502(const URigVMPin* InPin)
```

Лямбда AST · строки 1738–1743

```
1737 Захват лямбды — [&OutExports, &RootExport, ParentExportIndex]
1739 Если (InPin->GetMetaData(TEXT("ExportAsReference")) == TEXT("true"))
1741   Вызывает ProcessPinAssetReferences(InPin, OutExports, RootExport, ParentExportIndex)
```

<a id="sym-342721"></a>

## UE::UAF::UncookedOnly::FUtils::GetSubGraphVariableExportsRecursive

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 1789 · function

```
void UE::UAF::UncookedOnly::FUtils::GetSubGraphVariableExportsRecursive(const URigVMEdGraph * RigVMEdGraph,TSet<FAnimNextExport> & OutExports)
```

AST · строки 1789–1823

```
1791 Объявляет — TArray<URigVMEdGraphNode*> EdNodes;
1792 Вызывает RigVMEdGraph->GetNodesOfClass(EdNodes)
1794 Перебор — for (URigVMEdGraphNode* EdNode : EdNodes)
1796   Если (URigVMVariableNode* VariableNode = Cast<URigVMVariableNode>(EdNode->GetModelNode()))
1798     Вызывает OutExports.Add( FAnimNextExport::MakeExport<FAnimNextVariableReferenceData> ( VariableNode->GetVariableName(), RigVMEdGraph->GetFName(), VariableNode->GetNodePath(), VariableNode->GetValuePin()->GetPinPath(), VariableNode->IsGetter() ? EAnimNextExportedVariableFlags::Read : EAnimNextExportedVariableFlags::Write ) )
1809   Иначе
1809     Если (URigVMCollapseNode* CollapseNode = Cast<URigVMCollapseNode>(EdNode->GetModelNode()))
1811       Если (URigVMGraph* ContainedGraph = CollapseNode->GetContainedGraph())
1813         Если (IRigVMClientHost* ClientHost = ContainedGraph->GetImplementingOuter<IRigVMClientHost>())
1815           Если (URigVMEdGraph* ContainerEdGraph = Cast<URigVMEdGraph>(ClientHost->GetEditorObjectForRigVMGraph(ContainedGraph)))
1817             Вызывает GetSubGraphVariableExportsRecursive(ContainerEdGraph, OutExports)
```

<a id="sym-342722"></a>

## UE::UAF::UncookedOnly::FUtils::GetFunctionLibraryDisplayName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 1825 · function

```
const FText & UE::UAF::UncookedOnly::FUtils::GetFunctionLibraryDisplayName()
```

Границы Ctags · строки 1825–1829

```
1827 Объявляет — static const FText FunctionLibraryName = LOCTEXT("WorkspaceFunctionLibraryName", "Function Library");
1828 Возвращает FunctionLibraryName
```

<a id="sym-342723"></a>

## UE::UAF::UncookedOnly::FUtils::OpenProgrammaticGraphs

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 1832 · function

```
void UE::UAF::UncookedOnly::FUtils::OpenProgrammaticGraphs(UUAFRigVMAssetEditorData * EditorData,const TArray<URigVMGraph * > & ProgrammaticGraphs)
```

AST · строки 1832–1863

```
1834 Объявляет — UUAFRigVMAsset* OwningAsset = FUtils::GetAsset(EditorData);
1835 Объявляет — UE::Workspace::IWorkspaceEditorModule& WorkspaceEditorModule = FModuleManager::LoadModuleChecked<UE::Workspace::IWorkspaceEditorModule>("WorkspaceEditor");
1836 Если (UE::Workspace::IWorkspaceEditor* WorkspaceEditor = WorkspaceEditorModule.OpenWorkspaceForObject(OwningAsset, UE::Workspace::EOpenWorkspaceMethod::Default))
1838   Объявляет — TArray<UObject*> Graphs;
1839   Перебор — for(URigVMGraph* ProgrammaticGraph : ProgrammaticGraphs)
1844     Вызывает ProgrammaticGraph->Rename(nullptr, GetTransientPackage(), REN_AllowPackageLinkerMismatch | REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional)
1847     Объявляет — URigVMEdGraph* EdGraph = CastChecked<URigVMEdGraph>(EditorData->CreateEdGraph(ProgrammaticGraph, true));
1850     Вызывает EdGraph->GetModel()
1851     Вызывает Graphs.Add(EdGraph)
1854     Вызывает ProgrammaticGraph->Rename(nullptr, EditorData, REN_AllowPackageLinkerMismatch | REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional)
1855     Объявляет — URigVMController* ProgrammaticController = EditorData->GetOrCreateController(ProgrammaticGraph);
1858     Вызывает ProgrammaticController->ResendAllNotifications()
1861   Вызывает WorkspaceEditor->OpenObjects(Graphs)
```

<a id="sym-342724"></a>

## UE::UAF::UncookedOnly::FUtils::MakeFunctionWrapperVariableName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 1866 · function

```
FString UE::UAF::UncookedOnly::FUtils::MakeFunctionWrapperVariableName(FName InFunctionName,FName InVariableName)
```

AST · строки 1866–1870

```
1869 Возвращает InternalVariablePrefix + InFunctionName.ToString() + "_" + InVariableName.ToString()
```

<a id="sym-342725"></a>

## UE::UAF::UncookedOnly::FUtils::MakeFunctionWrapperEventName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 1872 · function

```
FString UE::UAF::UncookedOnly::FUtils::MakeFunctionWrapperEventName(FName InFunctionName)
```

AST · строки 1872–1875

```
1874 Возвращает TEXT("__InternalCall_") + InFunctionName.ToString()
```

<a id="sym-342726"></a>

## UE::UAF::UncookedOnly::FUtils::GetVariableNames

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 1877 · function

```
void UE::UAF::UncookedOnly::FUtils::GetVariableNames(UUAFRigVMAssetEditorData * InEditorData,TArray<FName> & OutVariableNames,bool bRecursive)
```

AST · строки 1877–1897

```
1879 Перебор — for(UUAFRigVMAssetEntry* Entry : InEditorData->Entries)
1881   Если (UAnimNextVariableEntry* VariableEntry = Cast<UAnimNextVariableEntry>(Entry))
1883     Если (VariableEntry->GetExportAccessSpecifier() == EAnimNextExportAccessSpecifier::Public)
1885       Вызывает OutVariableNames.Add(Entry->GetEntryName())
1888   Иначе
1888     Если (UUAFSharedVariablesEntry* DataInterfaceEntry = Cast<UUAFSharedVariablesEntry>(Entry))
1890       Если (bRecursive && DataInterfaceEntry->GetAsset())
1892         Объявляет — UUAFSharedVariables_EditorData* EditorData = GetEditorData<UUAFSharedVariables_EditorData>(DataInterfaceEntry->GetAsset());
1893         Вызывает GetVariableNames(EditorData, OutVariableNames)
```

<a id="sym-342727"></a>

## UE::UAF::UncookedOnly::FUtils::GetValidVariableName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 1899 · function

```
FName UE::UAF::UncookedOnly::FUtils::GetValidVariableName(UUAFRigVMAssetEditorData * InEditorData,FName InBaseName)
```

AST · строки 1899–1904

```
1901 Объявляет — TArray<FName> ExistingNames;
1902 Вызывает GetVariableNames(InEditorData, ExistingNames, true)
1903 Возвращает GetValidVariableName(InBaseName, ExistingNames)
```

<a id="sym-342728"></a>

## UE::UAF::UncookedOnly::FUtils::GetValidVariableName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 1906 · function

```
FName UE::UAF::UncookedOnly::FUtils::GetValidVariableName(FName InBaseName,const TArrayView<FName> ExistingNames)
```

AST · строки 1906–1941

```
1908 Объявляет — auto NameExists = [&ExistingNames](FName InName) { for(FName AdditionalName : ExistingNames) { if(AdditionalName == InName) { return true; } } return false; };
1921 Если (!NameExists(InBaseName))
1924   Возвращает InBaseName
1927 Объявляет — int32 PostFixIndex = 0;
1928 Объявляет — TStringBuilder<128> StringBuilder;
1929 Цикл с условием — while(true)
1931   Вызывает StringBuilder.Reset()
1932   Вызывает InBaseName.GetDisplayNameEntry()->AppendNameToString(StringBuilder)
1933   Вызывает StringBuilder.Appendf(TEXT("_%d"), PostFixIndex++)
1935   Объявляет — FName TestName(StringBuilder.ToString());
1936   Если (!NameExists(TestName))
1938     Возвращает TestName
```

<a id="sym-342729"></a>

## UE::UAF::UncookedOnly::FUtils::GetValidVariableName::__anon165520d41602

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 1909 · function

```
UE::UAF::UncookedOnly::FUtils::GetValidVariableName::__anon165520d41602(FName InName)
```

Лямбда AST · строки 1909–1919

```
1908 Захват лямбды — [&ExistingNames]
1910 Перебор — for(FName AdditionalName : ExistingNames)
1912   Если (AdditionalName == InName)
1914     Возвращает true
1918 Возвращает false
```

<a id="sym-342730"></a>

## UE::UAF::UncookedOnly::FUtils::DeleteVariable

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 1943 · function

```
void UE::UAF::UncookedOnly::FUtils::DeleteVariable(UAnimNextVariableEntry * VariableEntry,bool bSetupUndoRedo,bool bPrintPythonCommands)
```

AST · строки 1943–1972

```
1945 Если (VariableEntry)
1947   Объявляет — UUAFRigVMAsset* OuterRigVMAsset = VariableEntry->GetTypedOuter<UUAFRigVMAsset>();
1948   Вызывает check(OuterRigVMAsset)
1950   Объявляет — FCompilationScope CompilerResults(LOCTEXT("ModifiedAssets_DeleteVariable", "Modified Assets Delete Variable"), OuterRigVMAsset);
1952   Объявляет — const FAnimNextVariableReference FindReference = FAnimNextVariableReference::FromName(VariableEntry->GetEntryName(), OuterRigVMAsset);
1955   Объявляет — UUAFRigVMAssetEditorData* EditorData = GetEditorData<UUAFRigVMAssetEditorData>(OuterRigVMAsset);
1958   Объявляет — const bool bIsPublicVariable = VariableEntry->GetExportAccessSpecifier() == EAnimNextExportAccessSpecifier::Public;
1959   Если (bIsPublicVariable)
1961     Объявляет — constexpr bool bForceLoadReferencingAssets = false;
1962     Вызывает ReplaceVariableReferencesAcrossProject(FAnimNextSoftVariableReference(FindReference), FAnimNextSoftVariableReference(), bForceLoadReferencingAssets, bSetupUndoRedo, bPrintPythonCommands)
1964   Иначе
1967     Вызывает ReplaceVariableReferences(EditorData, FAnimNextSoftVariableReference(FindReference), FAnimNextSoftVariableReference(), bSetupUndoRedo, bPrintPythonCommands)
1970   Вызывает EditorData->RemoveEntry(VariableEntry)
```

<a id="sym-342731"></a>

## UE::UAF::UncookedOnly::FUtils::RenameVariable

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 1974 · function

```
void UE::UAF::UncookedOnly::FUtils::RenameVariable(UAnimNextVariableEntry * VariableEntry,const FName NewName,bool bSetupUndoRedo,bool bPrintPythonCommands)
```

AST · строки 1974–2003

```
1976 Если (VariableEntry)
1978   Объявляет — UUAFRigVMAsset* OuterRigVMAsset = VariableEntry->GetTypedOuter<UUAFRigVMAsset>();
1979   Вызывает check(OuterRigVMAsset)
1981   Объявляет — FCompilationScope CompilerResults(LOCTEXT("ModifiedAssets_RenameVariable", "Modified Assets Rename Variable"), OuterRigVMAsset);
1983   Объявляет — const FAnimNextSoftVariableReference FindReference = FAnimNextSoftVariableReference::FromNameAndType(VariableEntry->GetEntryName(), OuterRigVMAsset, VariableEntry->GetType());
1986   Вызывает VariableEntry->SetEntryName(NewName)
1988   Объявляет — const FAnimNextSoftVariableReference ReplaceReference = FAnimNextSoftVariableReference::FromName(NewName, OuterRigVMAsset);
1991   Объявляет — const bool bIsPublicVariable = VariableEntry->GetExportAccessSpecifier() == EAnimNextExportAccessSpecifier::Public;
1992   Если (bIsPublicVariable)
1994     Объявляет — constexpr bool bForceLoadReferencingAssets = false;
1995     Вызывает ReplaceVariableReferencesAcrossProject(FAnimNextSoftVariableReference(FindReference), FAnimNextSoftVariableReference(ReplaceReference), bForceLoadReferencingAssets, bSetupUndoRedo, bPrintPythonCommands)
1997   Иначе
2000     Вызывает ReplaceVariableReferences(GetEditorData(OuterRigVMAsset), FAnimNextSoftVariableReference(FindReference), FAnimNextSoftVariableReference(ReplaceReference), bSetupUndoRedo, bPrintPythonCommands)
```

<a id="sym-342732"></a>

## UE::UAF::UncookedOnly::FUtils::MoveVariableToAsset

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 2005 · function

```
UAnimNextVariableEntry * UE::UAF::UncookedOnly::FUtils::MoveVariableToAsset(UAnimNextVariableEntry * VariableEntry,UUAFRigVMAsset * NewOuter,bool bSetupUndoRedo,bool bPrintPythonCommands)
```

AST · строки 2005–2054

```
2007 Если (VariableEntry && NewOuter)
2009   Если (UUAFRigVMAsset* CurrentOuter = VariableEntry->GetTypedOuter<UUAFRigVMAsset>())
2011     Объявляет — FCompilationScope CompilerResults(LOCTEXT("ModifiedAssets_MoveVariableToAsset", "Modified Assets Move Variable"), MakeConstArrayView({ CurrentOuter, NewOuter }));
2013     Объявляет — UUAFRigVMAssetEditorData* CurrentEditorData = GetEditorData(CurrentOuter);
2014     Объявляет — UUAFRigVMAssetEditorData* NewEditorData = GetEditorData(NewOuter);
2016     Объявляет — FString DefaultValueString;
2017     Вызывает VariableEntry->GetDefaultValueString(DefaultValueString)
2019     Объявляет — UAnimNextVariableEntry* NewEntry = NewEditorData->AddVariable(VariableEntry->GetVariableName(), VariableEntry->GetType(), DefaultValueString, bSetupUndoRedo, bPrintPythonCommands);
2020     Вызывает check(NewEntry)
2022     Объявляет — TInstancedStruct<FAnimNextVariableBindingData> BindingCopy = VariableEntry->Binding.BindingData;
2023     Вызывает NewEntry->SetBinding(MoveTemp(BindingCopy))
2025     Вызывает NewEntry->SetExportAccessSpecifier(NewOuter->IsA<UUAFSharedVariables>() ? EAnimNextExportAccessSpecifier::Public : VariableEntry->GetExportAccessSpecifier())
2029     Объявляет — const FAnimNextSoftVariableReference FindReference = FAnimNextSoftVariableReference::FromName(VariableEntry->GetEntryName(), CurrentOuter);
2030     Объявляет — const FAnimNextSoftVariableReference ReplaceReference = FAnimNextSoftVariableReference::FromName(VariableEntry->GetEntryName(), NewOuter);
2033     Объявляет — const bool bIsPublicVariable = VariableEntry->GetExportAccessSpecifier() == EAnimNextExportAccessSpecifier::Public;
2034     Если (bIsPublicVariable)
2036       Объявляет — constexpr bool bForceLoadReferencingAssets = false;
2037       Объявляет — constexpr bool bForceReplace = true;
2038       Вызывает ReplaceVariableReferencesAcrossProject(FindReference, ReplaceReference, bForceLoadReferencingAssets, bForceReplace, bSetupUndoRedo, bPrintPythonCommands)
2040     Иначе
2043       Объявляет — constexpr bool bForceReplace = true;
2044       Вызывает ReplaceVariableReferences(CurrentEditorData, FindReference, ReplaceReference, bForceReplace, bSetupUndoRedo, bPrintPythonCommands)
2047     Вызывает CurrentEditorData->RemoveEntry(VariableEntry, bSetupUndoRedo, bPrintPythonCommands)
2049     Возвращает NewEntry
2053 Возвращает nullptr
```

<a id="sym-342733"></a>

## UE::UAF::UncookedOnly::FUtils::SetVariableType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 2056 · function

```
void UE::UAF::UncookedOnly::FUtils::SetVariableType(UAnimNextVariableEntry * VariableEntry,const FAnimNextParamType NewType,bool bSetupUndoRedo,bool bPrintPythonCommands)
```

AST · строки 2056–2084

```
2058 Если (VariableEntry)
2060   Объявляет — UUAFRigVMAsset* OuterRigVMAsset = VariableEntry->GetTypedOuter<UUAFRigVMAsset>();
2061   Вызывает check(OuterRigVMAsset)
2063   Объявляет — FCompilationScope CompilerResults(LOCTEXT("ModifiedAssets_SetVariableType", "Modified Assets Set Variable Type"), OuterRigVMAsset);
2065   Объявляет — const FAnimNextSoftVariableReference OldReference = FAnimNextSoftVariableReference::FromNameAndType(VariableEntry->GetEntryName(), OuterRigVMAsset, VariableEntry->GetType());
2066   Объявляет — const FAnimNextSoftVariableReference NewReference = FAnimNextSoftVariableReference::FromNameAndType(VariableEntry->GetEntryName(), OuterRigVMAsset, NewType);
2069   Вызывает VariableEntry->SetType(NewType)
2072   Объявляет — const bool bIsAPublicVariable = VariableEntry->GetExportAccessSpecifier() == EAnimNextExportAccessSpecifier::Public;
2073   Если (bIsAPublicVariable)
2075     Объявляет — constexpr bool bForceLoadReferencingAssets = false;
2076     Вызывает ReplaceVariableReferencesAcrossProject(OldReference, NewReference, bForceLoadReferencingAssets, bSetupUndoRedo, bPrintPythonCommands)
2078   Иначе
2081     Вызывает ReplaceVariableReferences(GetEditorData(OuterRigVMAsset), OldReference, NewReference, bSetupUndoRedo, bPrintPythonCommands)
```

<a id="sym-342734"></a>

## UE::UAF::UncookedOnly::FUtils::ReplaceVariableReferences

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 2086 · function

```
void UE::UAF::UncookedOnly::FUtils::ReplaceVariableReferences(UUAFRigVMAssetEditorData * InEditorData,const FAnimNextSoftVariableReference & SoftReferenceToFind,const FAnimNextSoftVariableReference & SoftReferenceToReplaceWith,bool bForceReplace,bool bSetupUndoRedo,bool bPrintPythonCommands)
```

AST · строки 2086–2325

```
2088 Если (InEditorData == nullptr)
2090   Завершает вызов без значения
2093 Объявляет — const FAnimNextVariableReference ReferenceToFind(SoftReferenceToFind);
2094 Если (ReferenceToFind.IsNone())
2097   Завершает вызов без значения
2100 Объявляет — UUAFRigVMAsset* ThisOuterAsset = GetAsset(InEditorData);
2101 Объявляет — const UUAFRigVMAsset* FindOuterAsset = Cast<UUAFRigVMAsset>(ReferenceToFind.GetObject());
2102 Объявляет — const FAnimNextVariableReference ReferenceToReplaceWith(SoftReferenceToReplaceWith);
2103 Объявляет — const UUAFRigVMAsset* ReplaceOuterAsset = Cast<UUAFRigVMAsset>(ReferenceToReplaceWith.GetObject());
2105 Объявляет — const bool bReplacingWithNone = ReferenceToReplaceWith.IsNone();
2106 Объявляет — const FGuid ReferenceGuid = bReplacingWithNone ? UE::UAF::UncookedOnly::IAnimNextUncookedOnlyModule::Get().GetVariableGuidByName(ReferenceToFind.GetName(), FindOuterAsset) : UE::UAF::UncookedOnly::IAnimNextUncookedOnlyModule::Get().GetVariableGuidByName(ReferenceToReplaceWith.GetName(), FindOuterAsset);
2111 Объявляет — const bool bInternalReplace = (ThisOuterAsset == FindOuterAsset) && (FindOuterAsset == ReplaceOuterAsset || bReplacingWithNone);
2114 Объявляет — const bool bDifferentVariableSource = FindOuterAsset != ReplaceOuterAsset;
2116 Объявляет — FAnimNextParamType FindReferenceType = SoftReferenceToFind.HasType() ? SoftReferenceToFind.GetType() : FindVariableType(ReferenceToFind);
2117 Объявляет — const FAnimNextParamType ReplaceReferenceType = SoftReferenceToReplaceWith.HasType() ? SoftReferenceToReplaceWith.GetType() : FindVariableType(ReferenceToReplaceWith);
2120 Если (!FindReferenceType.IsValid() && !ReferenceToReplaceWith.IsNone())
2122   Записывает в FindReferenceType значение ReplaceReferenceType
2125 Объявляет — const bool bVariableTypeChanged = FindReferenceType != ReplaceReferenceType;
2126 Объявляет — const bool bVariableNameChanged = ReferenceToFind.GetName() != ReferenceToReplaceWith.GetName();
2129 Объявляет — auto EnsureSharedVariableDependencyExists = [ReplaceOuterAsset, ThisOuterAsset, InEditorData, bSetupUndoRedo, bPrintPythonCommands]() { // Ensure that SharedVariables have been included for replace variable (if from another asset) const UUAFSharedVariables* SharedVariablesReplaceOuter = Cast<UUAFSharedVariables>(ReplaceOuterAsset); if (SharedVariablesReplaceOuter && ThisOuterAsset != SharedVariablesReplaceOuter) { bool bHasEntry = false; InEditorData->ForEachEntryOfType<UUAFSharedVariablesEntry>([&bHasEntry, SharedVariablesReplaceOuter](const UUAFSharedVariablesEntry* Entry) { if (Entry->GetType() == EAnimNextSharedVariablesType::Asset) { if (Entry->GetAsset() == SharedVariablesReplaceOuter) { bHasEntry = true; return false; } } return true; }); if (!bHasEntry) { FString ErrorMessage; if (CanAddSharedVariablesReference(InEditorData, SharedVariablesReplaceOuter, &ErrorMessage)) { FCompilationScope CompilerResults(LOCTEXT("AddSharedAssetJobName", "Add Shared Asset dependency"), ThisOuterAsset); InEditorData->AddSharedVariables(SharedVariablesReplaceOuter, bSetupUndoRedo, bPrintPythonCommands); } else { FText NotificationText = FText::FromString(ErrorMessage); FNotificationInfo Notification(NotificationText); Notification.ExpireDuration = 3.0f; FSlateNotificationManager::Get().AddNotification(Notification); UE_LOGFMT(LogAnimation, Error, "{0}", ErrorMessage); } } } };
2170 Объявляет — TArray<URigVMEdGraphNode*> EdNodes;
2173 Объявляет — TArray<URigVMEdGraph*> RigVMEdGraphsToTraverse;
2175 Перебор — for (const UUAFRigVMAssetEntry* Entry : InEditorData->Entries)
2177   Если (const IUAFRigVMGraphInterface* GraphInterface = Cast<IUAFRigVMGraphInterface>(Entry))
2179     Если (URigVMEdGraph* RigVMEdGraph = GraphInterface->GetEdGraph())
2181       Вызывает RigVMEdGraphsToTraverse.Add(RigVMEdGraph)
2186 Вызывает RigVMEdGraphsToTraverse.Append(InEditorData->FunctionEdGraphs)
2190 Цикл — for (int32 GraphToTraverseIndex = 0; GraphToTraverseIndex < RigVMEdGraphsToTraverse.Num(); ++GraphToTraverseIndex)
2192   Объявляет — URigVMEdGraph* RigVMEdGraph = RigVMEdGraphsToTraverse[GraphToTraverseIndex];
2193   Если (!RigVMEdGraph)
2195     Переходит к следующей итерации — continue;
2198   Объявляет — UAnimNextControllerBase* Controller = CastChecked<UAnimNextControllerBase>(RigVMEdGraph->GetController());
2200   Если (bInternalReplace)
2202     Если (bReplacingWithNone)
2204       Вызывает Controller->OnExternalVariableRemoved(ReferenceGuid, bSetupUndoRedo)
2206     Иначе
2208       Если (bVariableTypeChanged)
2210         Объявляет — const FRigVMTemplateArgumentType NewRigVMType = ReplaceReferenceType.ToRigVMTemplateArgument();
2211         Вызывает Controller->OnExternalVariableTypeChanged(ReferenceGuid, NewRigVMType.CPPType.ToString(), NewRigVMType.CPPTypeObject.Get(), bSetupUndoRedo)
2214       Если (bVariableNameChanged)
2216         Вызывает Controller->OnExternalVariableRenamed(ReferenceGuid, ReferenceToReplaceWith.GetName(), bSetupUndoRedo)
2220   Иначе
2222     Вызывает RigVMEdGraph->GetNodesOfClass(EdNodes)
2224     Перебор — for (URigVMEdGraphNode* EdNode : EdNodes)
2226       Если (URigVMVariableNode* VariableNode = Cast<URigVMVariableNode>(EdNode->GetModelNode()))
2228         Объявляет — const bool bNameMatch = VariableNode->GetVariableName() == ReferenceToFind.GetName();
2230         Если (!bNameMatch)
2232           Переходит к следующей итерации — continue;
2235         Если (UUAFSharedVariableNode* SharedVariableNode = Cast<UUAFSharedVariableNode>(VariableNode))
2237           Объявляет — const UObject* SearchObject = ReferenceToFind.GetObject();
2238           Объявляет — const bool bPropertySourceMatch = (SharedVariableNode->Asset && SharedVariableNode->Asset == SearchObject) || (SharedVariableNode->Struct && SharedVariableNode->Struct == SearchObject);
2239           Объявляет — const bool bValidProperty =ReferenceToReplaceWith.ResolveProperty() != nullptr;
2241           Если (bPropertySourceMatch && (bValidProperty || bReplacingWithNone || bForceReplace))
2243             Если (bReplacingWithNone)
2246               Вызывает Controller->RemoveNode(SharedVariableNode, bSetupUndoRedo, bPrintPythonCommands)
2249             Иначе
2251               Если (bDifferentVariableSource && ReplaceOuterAsset == ThisOuterAsset)
2253                 Вызывает Controller->ReplaceSharedVariableNodeWithVariableNode(SharedVariableNode, ReferenceToReplaceWith.GetName(), bSetupUndoRedo, bPrintPythonCommands)
2255               Иначе
2257                 Объявляет — const FRigVMTemplateArgumentType NewRigVMType = ReplaceReferenceType.ToRigVMTemplateArgument();
2259                 Вызывает EnsureSharedVariableDependencyExists()
2261                 Объявляет — constexpr bool bSetupOrphanPins = true;
2262                 Вызывает Controller->RefreshSharedVariableNode(SharedVariableNode->GetFName(), ReferenceToReplaceWith.GetObject().GetPath(), ReferenceToReplaceWith.GetName(), NewRigVMType.CPPType.ToString(), NewRigVMType.CPPTypeObject.Get(), bSetupUndoRedo, bSetupOrphanPins, bPrintPythonCommands)
2268         Иначе
2268           Если (FindOuterAsset == ThisOuterAsset)
2270             Если (bReplacingWithNone)
2273               Вызывает Controller->RemoveNode(VariableNode, bSetupUndoRedo, bPrintPythonCommands)
2275             Иначе
2277               Если (bDifferentVariableSource)
2279                 Если (FindOuterAsset == ThisOuterAsset && ReplaceOuterAsset != ThisOuterAsset)
2281                   Вызывает EnsureSharedVariableDependencyExists()
2282                   Вызывает Controller->ReplaceVariableNodeWithSharedVariableNode(VariableNode, ReferenceToReplaceWith.GetName(), ReferenceToReplaceWith.GetObject(), bSetupUndoRedo, bPrintPythonCommands)
2284                 Иначе
2286                   Вызывает UE_LOGFMT(LogAnimation, Error, "Found matching instance of Variable Type/Name ({0}/{1}) combination on {2} which differs from {3} from which the replace operation is being executed, this instance will be skipped.", FindReferenceType.ToString(), SoftReferenceToFind.GetName().ToString(), FindOuterAsset->GetPathName(), ThisOuterAsset->GetPathName())
2290               Иначе
2292                 Если (bVariableTypeChanged)
2294                   Объявляет — const FRigVMTemplateArgumentType NewRigVMType = ReplaceReferenceType.ToRigVMTemplateArgument();
2295                   Вызывает Controller->OnExternalVariableTypeChanged(ReferenceGuid, NewRigVMType.CPPType.ToString(), NewRigVMType.CPPTypeObject.Get(), bSetupUndoRedo)
2298                 Если (bVariableNameChanged)
2300                   Вызывает Controller->OnExternalVariableRenamed(ReferenceGuid, ReferenceToReplaceWith.GetName(), bSetupUndoRedo)
2306       Иначе
2306         Если (URigVMCollapseNode* CollapseNode = Cast<URigVMCollapseNode>(EdNode->GetModelNode()))
2308           Объявляет — URigVMGraph* ContainedGraph = CollapseNode->GetContainedGraph();
2309           Если (IRigVMClientHost* ClientHost = ContainedGraph->GetImplementingOuter<IRigVMClientHost>())
2311             Если (URigVMEdGraph* ContainedEdGraph = Cast<URigVMEdGraph>(ClientHost->GetEditorObjectForRigVMGraph(ContainedGraph)))
2313               Если (!RigVMEdGraphsToTraverse.Contains(ContainedEdGraph))
2315                 Вызывает RigVMEdGraphsToTraverse.Add(ContainedEdGraph)
2322     Вызывает EdNodes.Reset()
```

<a id="sym-342735"></a>

## UE::UAF::UncookedOnly::FUtils::ReplaceVariableReferences::__anon165520d41702

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 2130 · function

```
UE::UAF::UncookedOnly::FUtils::ReplaceVariableReferences::__anon165520d41702()
```

Лямбда AST · строки 2130–2168

```
2129 Захват лямбды — [ReplaceOuterAsset, ThisOuterAsset, InEditorData, bSetupUndoRedo, bPrintPythonCommands]
2132 Объявляет — const UUAFSharedVariables* SharedVariablesReplaceOuter = Cast<UUAFSharedVariables>(ReplaceOuterAsset);
2133 Если (SharedVariablesReplaceOuter && ThisOuterAsset != SharedVariablesReplaceOuter)
2135   Объявляет — bool bHasEntry = false;
2136   Вызывает InEditorData->ForEachEntryOfType<UUAFSharedVariablesEntry>([&bHasEntry, SharedVariablesReplaceOuter](const UUAFSharedVariablesEntry* Entry) { if (Entry->GetType() == EAnimNextSharedVariablesType::Asset) { if (Entry->GetAsset() == SharedVariablesReplaceOuter) { bHasEntry = true; return false; } } return true; })
2150   Если (!bHasEntry)
2152     Объявляет — FString ErrorMessage;
2153     Если (CanAddSharedVariablesReference(InEditorData, SharedVariablesReplaceOuter, &ErrorMessage))
2155       Объявляет — FCompilationScope CompilerResults(LOCTEXT("AddSharedAssetJobName", "Add Shared Asset dependency"), ThisOuterAsset);
2156       Вызывает InEditorData->AddSharedVariables(SharedVariablesReplaceOuter, bSetupUndoRedo, bPrintPythonCommands)
2158     Иначе
2160       Объявляет — FText NotificationText = FText::FromString(ErrorMessage);
2161       Объявляет — FNotificationInfo Notification(NotificationText);
2162       Записывает в Notification.ExpireDuration значение 3.0f
2163       Вызывает FSlateNotificationManager::Get().AddNotification(Notification)
2164       Вызывает UE_LOGFMT(LogAnimation, Error, "{0}", ErrorMessage)
```

<a id="sym-342736"></a>

## UE::UAF::UncookedOnly::FUtils::ReplaceVariableReferences::__anon165520d41702::__anon165520d41802

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 2137 · function

```
UE::UAF::UncookedOnly::FUtils::ReplaceVariableReferences::__anon165520d41702::__anon165520d41802(const UUAFSharedVariablesEntry* Entry)
```

Лямбда AST · строки 2137–2148

```
2136 Захват лямбды — [&bHasEntry, SharedVariablesReplaceOuter]
2138 Если (Entry->GetType() == EAnimNextSharedVariablesType::Asset)
2140   Если (Entry->GetAsset() == SharedVariablesReplaceOuter)
2142     Записывает в bHasEntry значение true
2143     Возвращает false
2147 Возвращает true
```

<a id="sym-342737"></a>

## UE::UAF::UncookedOnly::FUtils::ReplaceVariableReferencesAcrossProject

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 2327 · function

```
void UE::UAF::UncookedOnly::FUtils::ReplaceVariableReferencesAcrossProject(const FAnimNextSoftVariableReference & ReferenceToFind,const FAnimNextSoftVariableReference & ReferenceToReplaceWith,bool bForceLoadAssets,bool bForceReplace,bool bSetupUndoRedo,bool bPrintPythonCommands)
```

AST · строки 2327–2375

```
2329 Если (ReferenceToFind.IsNone())
2331   Завершает вызов без значения
2334 Объявляет — FARFilter AssetFilter;
2335 Записывает в AssetFilter.ClassPaths значение { UUAFRigVMAsset::StaticClass()->GetClassPathName() }
2336 Записывает в AssetFilter.bRecursiveClasses значение true
2341 Объявляет — TArray<FAssetData> AssetDatas;
2342 Вызывает FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry").Get().GetAssets(AssetFilter, AssetDatas)
2344 Объявляет — TArray<UUAFRigVMAssetEditorData*> EditorDataRequiringReplacing;
2345 Перебор — for (const FAssetData& AssetData : AssetDatas)
2348   Вызывает ensure(AssetData.FindTag(UE::UAF::ExportsAnimNextAssetRegistryTag))
2350   Объявляет — FAnimNextAssetRegistryExports AnimNextExports;
2351   Вызывает GetExportsOfTypeForAsset<FAnimNextVariableReferenceData>(AssetData, AnimNextExports)
2353   Перебор — for (const FAnimNextExport& Export : AnimNextExports.Exports)
2355     Если (ReferenceToFind.GetName() == Export.Identifier)
2357       Если (AssetData.IsAssetLoaded() || (bForceLoadAssets && AssetData.GetAsset()))
2359         Если (UUAFRigVMAsset* RigVMAsset = Cast<UUAFRigVMAsset>(AssetData.GetAsset()))
2361           Если (UUAFRigVMAssetEditorData* EditorData = GetEditorData(RigVMAsset))
2363             Вызывает EditorDataRequiringReplacing.Add(EditorData)
2371 Перебор — for (UUAFRigVMAssetEditorData* EditorData : EditorDataRequiringReplacing)
2373   Вызывает ReplaceVariableReferences(EditorData, ReferenceToFind, ReferenceToReplaceWith, bForceReplace, bSetupUndoRedo, bPrintPythonCommands)
```

<a id="sym-342738"></a>

## UE::UAF::UncookedOnly::FUtils::GenerateScriptStructPropertyGUID

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 2377 · function

```
FGuid UE::UAF::UncookedOnly::FUtils::GenerateScriptStructPropertyGUID(const FProperty * Property)
```

AST · строки 2377–2382

```
2379 Вызывает checkf(Property, TEXT("Expected valid property for GUID generation"))
2380 Вызывает checkf(Property->GetOwnerChecked<UStruct>(), TEXT("Expected valid owning UStruct for GUID generation"))
2381 Возвращает FGuid::NewDeterministicGuid(Property->GetPathName(), FCrc::StrCrc32<TCHAR>(TEXT("StructBasedSharedVariableEntry")))
```

<a id="sym-342739"></a>

## UE::UAF::UncookedOnly::FUtils::ParseVariableReferenceFromPin

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 2384 · function

```
FAnimNextVariableReference UE::UAF::UncookedOnly::FUtils::ParseVariableReferenceFromPin(const UEdGraphPin * InPin)
```

AST · строки 2384–2394

```
2386 Объявляет — FAnimNextVariableReference VariableReference;
2388 Если (InPin)
2390   Вызывает FAnimNextVariableReference::StaticStruct()->ImportText(*InPin->DefaultValue, &VariableReference, nullptr, PPF_None, nullptr, FAnimNextVariableReference::StaticStruct()->GetName())
2393 Возвращает VariableReference
```

<a id="sym-342740"></a>

## UE::UAF::UncookedOnly::FUtils::PreloadVariableReferenceAssets

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/UncookedOnlyUtils.cpp, строка 2396 · function

```
void UE::UAF::UncookedOnly::FUtils::PreloadVariableReferenceAssets(const UEdGraphPin * InVariablePin)
```

AST · строки 2396–2406

```
2398 Объявляет — const FAnimNextVariableReference VariableReference = ParseVariableReferenceFromPin(InVariablePin);
2399 Если (!VariableReference.IsNone() && VariableReference.GetObject())
2401   Если (UObject* Object = const_cast<UObject*>(VariableReference.GetObject().Get()))
2403     Вызывает Object->ConditionalPreload()
```

<a id="sym-342741"></a>

## FAnimNextProgrammaticVariable::GetType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/AnimNextProgrammaticVariable.cpp, строка 10 · function

```
FAnimNextParamType FAnimNextProgrammaticVariable::GetType() const
```

AST · строки 10–13

```
12 Возвращает Type
```

<a id="sym-342742"></a>

## FAnimNextProgrammaticVariable::SetType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/AnimNextProgrammaticVariable.cpp, строка 15 · function

```
bool FAnimNextProgrammaticVariable::SetType(const FAnimNextParamType & InType,bool bSetupUndoRedo)
```

AST · строки 15–23

```
17 Записывает в Type значение InType
19 Вызывает DefaultValue.Reset()
20 Вызывает DefaultValue.AddProperties({ FPropertyBagPropertyDesc(IUAFRigVMVariableInterface::ValueName, Type.GetContainerType(), Type.GetValueType(), Type.GetValueTypeObject()) })
22 Возвращает true
```

<a id="sym-342743"></a>

## FAnimNextProgrammaticVariable::GetVariableName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/AnimNextProgrammaticVariable.cpp, строка 25 · function

```
FName FAnimNextProgrammaticVariable::GetVariableName() const
```

AST · строки 25–28

```
27 Возвращает Name
```

<a id="sym-342744"></a>

## FAnimNextProgrammaticVariable::SetVariableName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/AnimNextProgrammaticVariable.cpp, строка 30 · function

```
void FAnimNextProgrammaticVariable::SetVariableName(FName InName,bool bSetupUndoRedo)
```

Выполняет присваивание Name из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–33

```
32 Записывает в Name значение InName
```

<a id="sym-342745"></a>

## FAnimNextProgrammaticVariable::SetDefaultValue

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/AnimNextProgrammaticVariable.cpp, строка 35 · function

```
bool FAnimNextProgrammaticVariable::SetDefaultValue(TConstArrayView<uint8> InValue,bool bSetupUndoRedo)
```

AST · строки 35–56

```
37 Объявляет — const FPropertyBagPropertyDesc* Desc = DefaultValue.FindPropertyDescByName(IUAFRigVMVariableInterface::ValueName);
38 Если (Desc == nullptr)
40   Вызывает UE_LOGFMT(LogAnimation, Error, "FAnimNextProgrammaticVariable::SetDefaultValue: Could not find default value in property bag")
41   Возвращает false
44 Вызывает check(Desc->CachedProperty)
45 Если (Desc->CachedProperty->GetElementSize() != InValue.Num())
47   Вызывает UE_LOGFMT(LogAnimation, Error, "FAnimNextProgrammaticVariable::SetDefaultValue: Mismatched buffer sizes")
48   Возвращает false
51 Объявляет — uint8* DestPtr = Desc->CachedProperty->ContainerPtrToValuePtr<uint8>(DefaultValue.GetMutableValue().GetMemory());
52 Объявляет — const uint8* SrcPtr = InValue.GetData();
53 Вызывает Desc->CachedProperty->CopyCompleteValue(DestPtr, SrcPtr)
55 Возвращает true
```

<a id="sym-342746"></a>

## FAnimNextProgrammaticVariable::SetDefaultValueFromString

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/AnimNextProgrammaticVariable.cpp, строка 58 · function

```
bool FAnimNextProgrammaticVariable::SetDefaultValueFromString(const FString & InDefaultValue,bool bSetupUndoRedo)
```

AST · строки 58–67

```
60 Если (DefaultValue.SetValueSerializedString(IUAFRigVMVariableInterface::ValueName, InDefaultValue) != EPropertyBagResult::Success)
62   Вызывает UE_LOGFMT(LogAnimation, Error, "FAnimNextProgrammaticVariable::FromRigVMGraphFunctionArgument: Could not set value from string")
63   Возвращает false
66 Возвращает true
```

<a id="sym-342747"></a>

## FAnimNextProgrammaticVariable::GetPropertyBag

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/AnimNextProgrammaticVariable.cpp, строка 69 · function

```
const FInstancedPropertyBag & FAnimNextProgrammaticVariable::GetPropertyBag() const
```

Границы Ctags · строки 69–72

```
71 Возвращает DefaultValue
```

<a id="sym-342748"></a>

## FAnimNextProgrammaticVariable::GetMutablePropertyBag

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/AnimNextProgrammaticVariable.cpp, строка 74 · function

```
FInstancedPropertyBag & FAnimNextProgrammaticVariable::GetMutablePropertyBag()
```

Границы Ctags · строки 74–77

```
76 Возвращает DefaultValue
```

<a id="sym-342749"></a>

## FAnimNextProgrammaticVariable::GetDefaultValue

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/AnimNextProgrammaticVariable.cpp, строка 79 · function

```
bool FAnimNextProgrammaticVariable::GetDefaultValue(const FProperty * & OutProperty,TConstArrayView<uint8> & OutValue) const
```

AST · строки 79–93

```
81 Объявляет — const FPropertyBagPropertyDesc* Desc = DefaultValue.FindPropertyDescByName(IUAFRigVMVariableInterface::ValueName);
82 Если (Desc == nullptr)
84   Вызывает UE_LOGFMT(LogAnimation, Error, "FAnimNextProgrammaticVariable::FromRigVMGraphFunctionArgument: Could not find default value in property bag")
85   Возвращает false
88 Вызывает check(Desc->CachedProperty)
89 Записывает в OutProperty значение Desc->CachedProperty
90 Объявляет — const uint8* ValuePtr = Desc->CachedProperty->ContainerPtrToValuePtr<uint8>(DefaultValue.GetValue().GetMemory());
91 Записывает в OutValue значение TConstArrayView<uint8>(ValuePtr, Desc->CachedProperty->GetElementSize())
92 Возвращает true
```

<a id="sym-342750"></a>

## FAnimNextProgrammaticVariable::GetValuePtr

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/AnimNextProgrammaticVariable.cpp, строка 95 · function

```
const uint8 * FAnimNextProgrammaticVariable::GetValuePtr() const
```

AST · строки 95–101

```
97 Объявляет — const FInstancedPropertyBag& PropertyBag = GetPropertyBag();
98 Объявляет — const UPropertyBag* PropertyBagStruct = PropertyBag.GetPropertyBagStruct();
99 Объявляет — const uint8* Memory = PropertyBag.GetValue().GetMemory();
100 Возвращает PropertyBagStruct && Memory ? PropertyBagStruct->GetPropertyDescs()[0].CachedProperty->ContainerPtrToValuePtr<uint8>(Memory) : nullptr
```

<a id="sym-342751"></a>

## FAnimNextProgrammaticVariable::GetGuid

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/AnimNextProgrammaticVariable.cpp, строка 103 · function

```
FGuid FAnimNextProgrammaticVariable::GetGuid() const
```

AST · строки 103–107

```
106 Возвращает FGuid::NewDeterministicGuid(Name.ToString(), FCrc::StrCrc32<TCHAR>(TEXT("ProgrammaticVariableGUID")))
```

<a id="sym-342752"></a>

## FAnimNextProgrammaticVariable::FromRigVMGraphFunctionArgument

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/AnimNextProgrammaticVariable.cpp, строка 109 · function

```
FAnimNextProgrammaticVariable FAnimNextProgrammaticVariable::FromRigVMGraphFunctionArgument(const FRigVMGraphFunctionArgument & RigVMGraphFunctionArgument)
```

AST · строки 109–122

```
111 Объявляет — FAnimNextProgrammaticVariable Result = {};
112 Записывает в Result.Name значение RigVMGraphFunctionArgument.Name
113 Вызывает Result.SetType(FAnimNextParamType::FromRigVMTemplateArgument(FRigVMTemplateArgumentType(RigVMGraphFunctionArgument.CPPType, RigVMGraphFunctionArgument.CPPTypeObject.Get())))
115 Если (RigVMGraphFunctionArgument.DefaultValue.Len() > 0)
118   Вызывает Result.SetDefaultValueFromString(RigVMGraphFunctionArgument.DefaultValue)
121 Возвращает Result
```

<a id="sym-342753"></a>

## UUAFSharedVariables_EditorData::GetEntryClasses

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/AnimNextSharedVariables_EditorData.cpp, строка 10 · function

```
TConstArrayView<TSubclassOf<UUAFRigVMAssetEntry>> UUAFSharedVariables_EditorData::GetEntryClasses() const
```

AST · строки 10–19

```
12 Объявляет — static const TSubclassOf<UUAFRigVMAssetEntry> Classes[] = { UAnimNextVariableEntry::StaticClass(), UUAFSharedVariablesEntry::StaticClass(), };
18 Возвращает Classes
```

<a id="sym-342754"></a>

## UUAFSharedVariables_EditorData::CustomizeNewAssetEntry

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/AnimNextSharedVariables_EditorData.cpp, строка 21 · function

```
void UUAFSharedVariables_EditorData::CustomizeNewAssetEntry(UUAFRigVMAssetEntry * InNewEntry) const
```

AST · строки 21–37

```
23 Объявляет — UAnimNextVariableEntry* VariableEntry = Cast<UAnimNextVariableEntry>(InNewEntry);
24 Если (VariableEntry == nullptr)
26   Завершает вызов без значения
29 Объявляет — const bool bIsSharedVariables = ExactCast<UUAFSharedVariables_EditorData>(this) != nullptr;
30 Если (!bIsSharedVariables)
32   Завершает вызов без значения
36 Вызывает VariableEntry->SetExportAccessSpecifier(EAnimNextExportAccessSpecifier::Public, false)
```

<a id="sym-342755"></a>

## FAnimNextUniversalObjectLocatorBindingData::IsThreadSafe

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/AnimNextUniversalObjectLocatorBindingData.cpp, строка 10 · function

```
bool FAnimNextUniversalObjectLocatorBindingData::IsThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 10–34

```
16 Возвращает false
```

<a id="sym-342756"></a>

## UE::UAF::UncookedOnly::FClassProxy::FClassProxy

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/ClassProxy.cpp, строка 11 · function

```
UE::UAF::UncookedOnly::FClassProxy::FClassProxy(const UClass * InClass)
```

Передаёт управление Refresh с аргументами InClass. Сам вызов записан как отдельная инструкция.

AST · строки 11–14

```
13 Вызывает Refresh(InClass)
```

<a id="sym-342757"></a>

## UE::UAF::UncookedOnly::FClassProxy::Refresh

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/ClassProxy.cpp, строка 16 · function

```
void UE::UAF::UncookedOnly::FClassProxy::Refresh(const UClass * InClass)
```

AST · строки 16–106

```
18 Записывает в Class значение InClass
19 Вызывает ParameterNameMap.Reset()
23 Объявляет — TArray<UClass*> Classes;
24 Вызывает GetDerivedClasses(UBlueprintFunctionLibrary::StaticClass(), Classes)
25 Перебор — for(UClass* ProxyClass : Classes)
27   Цикл — for(TFieldIterator<UFunction> It(ProxyClass); It; ++It)
29     Объявляет — UFunction* Function = *It;
30     Если (FParamUtils::CanUseFunction(Function, InClass))
32       Объявляет — const FProperty* ReturnProperty = Function->GetReturnProperty();
33       Объявляет — FAnimNextParamType Type = FAnimNextParamType::FromProperty(ReturnProperty);
34       Если (Type.IsValid())
36         Объявляет — FClassProxyParameter Parameter;
37         Записывает в Parameter.AccessType значение EClassProxyParameterAccessType::HoistedFunction
38         Записывает в Parameter.ParameterName значение *Function->GetPathName()
39         Записывает в Parameter.Function значение Function
40         Записывает в Parameter.Type значение Type
41         Записывает в Parameter.DisplayName значение Function->GetDisplayNameText()
42         Записывает в Parameter.Tooltip значение Function->GetToolTipText()
43         Записывает в Parameter.bThreadSafe значение Function->HasMetaData("BlueprintThreadSafe")
45         Вызывает ParameterNameMap.Add(Parameter.ParameterName, Parameters.Add(Parameter))
53 Цикл — for(TFieldIterator<UFunction> It(InClass, EFieldIterationFlags::IncludeSuper | EFieldIterationFlags::IncludeInterfaces); It; ++It)
55   Объявляет — UFunction* Function = *It;
56   Если (FParamUtils::CanUseFunction(Function, InClass))
58     Объявляет — const FProperty* ReturnProperty = Function->GetReturnProperty();
59     Объявляет — FAnimNextParamType Type = FAnimNextParamType::FromProperty(ReturnProperty);
60     Если (Type.IsValid())
62       Объявляет — FName ParameterName = *Function->GetPathName();
63       Если (!ParameterNameMap.Contains(ParameterName))
65         Объявляет — FClassProxyParameter Parameter;
66         Записывает в Parameter.AccessType значение EClassProxyParameterAccessType::AccessorFunction
67         Записывает в Parameter.ParameterName значение ParameterName
68         Записывает в Parameter.Function значение Function
69         Записывает в Parameter.Type значение Type
70         Записывает в Parameter.DisplayName значение Function->GetDisplayNameText()
71         Записывает в Parameter.Tooltip значение Function->GetToolTipText()
72         Записывает в Parameter.bThreadSafe значение Function->HasMetaData("BlueprintThreadSafe")
74         Вызывает ParameterNameMap.Add(Parameter.ParameterName, Parameters.Add(Parameter))
81 Цикл — for(TFieldIterator<FProperty> It(InClass, EFieldIterationFlags::IncludeSuper | EFieldIterationFlags::IncludeInterfaces); It; ++It)
83   Объявляет — FProperty* Property = *It;
84   Если (FParamUtils::CanUseProperty(Property))
86     Объявляет — FAnimNextParamType Type = FAnimNextParamType::FromProperty(Property);
87     Если (Type.IsValid())
89       Объявляет — FName ParameterName = *Property->GetPathName();
90       Если (!ParameterNameMap.Contains(ParameterName))
92         Объявляет — FClassProxyParameter Parameter;
93         Записывает в Parameter.AccessType значение EClassProxyParameterAccessType::Property
94         Записывает в Parameter.ParameterName значение ParameterName
95         Записывает в Parameter.Property значение Property
96         Записывает в Parameter.Type значение Type
97         Записывает в Parameter.DisplayName значение Property->GetDisplayNameText()
98         Записывает в Parameter.Tooltip значение Property->GetToolTipText()
99         Записывает в Parameter.bThreadSafe значение false
101         Вызывает ParameterNameMap.Add(Parameter.ParameterName, Parameters.Add(Parameter))
```

<a id="sym-342758"></a>

## UE::UAF::UncookedOnly::FClassProxy::FClassProxy

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/ClassProxy.h, строка 57 · prototype

```
UE::UAF::UncookedOnly::FClassProxy::FClassProxy(const UClass * InClass)
```

[Разбор связанной реализации](symbols-0343.md#sym-342756)

<a id="sym-342759"></a>

## UE::UAF::UncookedOnly::FClassProxy::Refresh

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/ClassProxy.h, строка 60 · prototype

```
void UE::UAF::UncookedOnly::FClassProxy::Refresh(const UClass * InClass)
```

[Разбор связанной реализации](symbols-0343.md#sym-342757)

Комментарий исходника

```
Refresh the cached class info
```

<a id="sym-342760"></a>

## UK2Node_AnimNextComponentSetVariable::UK2Node_AnimNextComponentSetVariable

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/K2Node_AnimNextComponentSetVariable.cpp, строка 21 · function

```
UK2Node_AnimNextComponentSetVariable::UK2Node_AnimNextComponentSetVariable()
```

AST · строки 21–24

```
23 Вызывает FunctionReference.SetExternalMember(GET_FUNCTION_NAME_CHECKED(UUAFComponent, BlueprintSetVariableReference), UUAFComponent::StaticClass())
```

<a id="sym-342761"></a>

## UK2Node_AnimNextComponentSetVariable::ReconstructNode

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/K2Node_AnimNextComponentSetVariable.cpp, строка 26 · function

```
void UK2Node_AnimNextComponentSetVariable::ReconstructNode()
```

AST · строки 26–31

```
28 Вызывает Super::ReconstructNode()
30 Вызывает PropagateCachedTypeToPin()
```

<a id="sym-342762"></a>

## UK2Node_AnimNextComponentSetVariable::PinDefaultValueChanged

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/K2Node_AnimNextComponentSetVariable.cpp, строка 33 · function

```
void UK2Node_AnimNextComponentSetVariable::PinDefaultValueChanged(UEdGraphPin * Pin)
```

AST · строки 33–42

```
35 Вызывает Super::PinDefaultValueChanged(Pin)
37 Если (Pin == FindPinChecked(TEXT("Variable")))
39   Вызывает CachePinType()
40   Вызывает PropagateCachedTypeToPin()
```

<a id="sym-342763"></a>

## UK2Node_AnimNextComponentSetVariable::PinConnectionListChanged

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/K2Node_AnimNextComponentSetVariable.cpp, строка 44 · function

```
void UK2Node_AnimNextComponentSetVariable::PinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 44–53

```
46 Вызывает Super::PinConnectionListChanged(Pin)
48 Если (Pin == FindPinChecked(TEXT("Value")))
50   Вызывает CachePinType()
51   Вызывает PropagateCachedTypeToPin()
```

<a id="sym-342764"></a>

## UK2Node_AnimNextComponentSetVariable::CachePinType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/K2Node_AnimNextComponentSetVariable.cpp, строка 55 · function

```
void UK2Node_AnimNextComponentSetVariable::CachePinType()
```

AST · строки 55–72

```
58 Объявляет — UEdGraphPin* VariablePin = FindPinChecked(TEXT("Variable"));
59 Если (VariablePin->LinkedTo.Num() == 0)
61   Объявляет — FAnimNextVariableReference VariableReference;
62   Вызывает FAnimNextVariableReference::StaticStruct()->ImportText(*VariablePin->DefaultValue, &VariableReference, nullptr, PPF_None, nullptr, FAnimNextVariableReference::StaticStruct()->GetName())
63   Если (VariableReference.IsValid())
65     Объявляет — FAnimNextParamType Type = UE::UAF::UncookedOnly::FUtils::FindVariableType(VariableReference);
66     Если (Type.IsValid())
68       Записывает в CachedPinType значение UE::UAF::UncookedOnly::FUtils::GetPinTypeFromParamType(Type)
```

<a id="sym-342765"></a>

## UK2Node_AnimNextComponentSetVariable::PropagateCachedTypeToPin

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/K2Node_AnimNextComponentSetVariable.cpp, строка 74 · function

```
void UK2Node_AnimNextComponentSetVariable::PropagateCachedTypeToPin()
```

AST · строки 74–100

```
77 Объявляет — UEdGraphPin* VariablePin = FindPinChecked(TEXT("Variable"));
78 Объявляет — UEdGraphPin* ValuePin = FindPinChecked(TEXT("Value"));
80 Если (!CachedPinType.PinCategory.IsNone() && ValuePin->PinType != CachedPinType)
82   Вызывает ValuePin->BreakAllPinLinks()
83   Записывает в ValuePin->PinType значение CachedPinType
86 Если (!CachedPinType.PinCategory.IsNone() && VariablePin->LinkedTo.Num() == 0 && ValuePin->LinkedTo.Num() == 0)
88   Если (!ValuePin->GetSchema()->IsCurrentPinDefaultValid(ValuePin).IsEmpty())
90     Вызывает ValuePin->GetSchema()->ResetPinToAutogeneratedDefaultValue(ValuePin)
92   Вызывает GetGraph()->NotifyNodeChanged(this)
94   Объявляет — UBlueprint* Blueprint = GetBlueprint();
95   Если (!Blueprint->bBeingCompiled)
97     Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
```

<a id="sym-342766"></a>

## UK2Node_AnimNextComponentSetVariable::ValidateNodeDuringCompilation

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/K2Node_AnimNextComponentSetVariable.cpp, строка 102 · function

```
void UK2Node_AnimNextComponentSetVariable::ValidateNodeDuringCompilation(FCompilerResultsLog & MessageLog) const
```

AST · строки 102–134

```
104 Вызывает Super::ValidateNodeDuringCompilation(MessageLog)
106 Объявляет — const UK2Node* SourceNode = Cast<UK2Node>(MessageLog.FindSourceObject(this));
107 Если (SourceNode == nullptr)
109   Завершает вызов без значения
112 Объявляет — UEdGraphPin* VariablePin = SourceNode->FindPinChecked(TEXT("Variable"));
113 Объявляет — UEdGraphPin* ValuePin = SourceNode->FindPinChecked(TEXT("Value"));
115 Объявляет — const FAnimNextVariableReference VariableReference = UE::UAF::UncookedOnly::FUtils::ParseVariableReferenceFromPin(VariablePin);
116 Если (VariableReference.IsValid())
118   Объявляет — const FAnimNextParamType Type = UE::UAF::UncookedOnly::FUtils::FindVariableType(VariableReference);
119   Объявляет — const FAnimNextParamType PinType = UE::UAF::UncookedOnly::FUtils::GetParamTypeFromPinType(ValuePin->PinType);
120   Объявляет — const UE::UAF::FParamCompatibility Compatibility = UE::UAF::FParamUtils::GetCompatibility(Type, PinType);
121   Если (Compatibility == UE::UAF::EParamCompatibility::Incompatible || Compatibility == UE::UAF::EParamCompatibility::Incompatible_DataLoss)
123     Вызывает MessageLog.Error(*FString::Printf(TEXT("@@ mismatched type, setting '%s' type, but variable is '%s' type"), *PinType.ToString(), *Type.ToString()), this)
126 Иначе
126   Если (VariableReference.IsNone())
128     Вызывает MessageLog.Error(TEXT("@@ variable reference not set"), this)
130   Иначе
132     Вызывает MessageLog.Error(*FString::Printf(TEXT("@@ variable reference '%s' was not found in '%s'"), *VariableReference.GetName().ToString(), VariableReference.GetObject() ? TEXT("None") : *VariableReference.GetObject()->GetPathName()), this)
```

<a id="sym-342767"></a>

## UK2Node_AnimNextComponentSetVariable::GetMenuActions

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/K2Node_AnimNextComponentSetVariable.cpp, строка 136 · function

```
void UK2Node_AnimNextComponentSetVariable::GetMenuActions(FBlueprintActionDatabaseRegistrar & InActionRegistrar) const
```

AST · строки 136–146

```
138 Объявляет — const UClass* ActionKey = GetClass();
139 Если (InActionRegistrar.IsOpenForRegistration(ActionKey))
141   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
142   Вызывает check(NodeSpawner != nullptr)
144   Вызывает InActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-342768"></a>

## UK2Node_AnimNextComponentSetVariable::PreloadRequiredAssets

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/K2Node_AnimNextComponentSetVariable.cpp, строка 148 · function

```
void UK2Node_AnimNextComponentSetVariable::PreloadRequiredAssets()
```

AST · строки 148–152

```
150 Вызывает Super::PreloadRequiredAssets()
151 Вызывает UE::UAF::UncookedOnly::FUtils::PreloadVariableReferenceAssets(FindPinChecked(TEXT("Variable")))
```

<a id="sym-342769"></a>

## UK2Node_UAFComponentGetVariable::UK2Node_UAFComponentGetVariable

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/K2Node_UAFComponentGetVariable.cpp, строка 21 · function

```
UK2Node_UAFComponentGetVariable::UK2Node_UAFComponentGetVariable()
```

AST · строки 21–24

```
23 Вызывает FunctionReference.SetExternalMember(GET_FUNCTION_NAME_CHECKED(UUAFComponent, BlueprintGetVariableReference), UUAFComponent::StaticClass())
```

<a id="sym-342770"></a>

## UK2Node_UAFComponentGetVariable::ReconstructNode

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/K2Node_UAFComponentGetVariable.cpp, строка 26 · function

```
void UK2Node_UAFComponentGetVariable::ReconstructNode()
```

AST · строки 26–31

```
28 Вызывает Super::ReconstructNode()
30 Вызывает PropagateCachedTypeToPin()
```

<a id="sym-342771"></a>

## UK2Node_UAFComponentGetVariable::PinDefaultValueChanged

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/K2Node_UAFComponentGetVariable.cpp, строка 33 · function

```
void UK2Node_UAFComponentGetVariable::PinDefaultValueChanged(UEdGraphPin * Pin)
```

AST · строки 33–42

```
35 Вызывает Super::PinDefaultValueChanged(Pin)
37 Если (Pin == FindPinChecked(TEXT("Variable")))
39   Вызывает CachePinType()
40   Вызывает PropagateCachedTypeToPin()
```

<a id="sym-342772"></a>

## UK2Node_UAFComponentGetVariable::CachePinType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/K2Node_UAFComponentGetVariable.cpp, строка 44 · function

```
void UK2Node_UAFComponentGetVariable::CachePinType()
```

AST · строки 44–61

```
47 Объявляет — UEdGraphPin* VariablePin = FindPinChecked(TEXT("Variable"));
48 Если (VariablePin->LinkedTo.Num() == 0)
50   Объявляет — FAnimNextVariableReference VariableReference;
51   Вызывает FAnimNextVariableReference::StaticStruct()->ImportText(*VariablePin->DefaultValue, &VariableReference, nullptr, PPF_None, nullptr, FAnimNextVariableReference::StaticStruct()->GetName())
52   Если (VariableReference.IsValid())
54     Объявляет — FAnimNextParamType Type = UE::UAF::UncookedOnly::FUtils::FindVariableType(VariableReference);
55     Если (Type.IsValid())
57       Записывает в CachedPinType значение UE::UAF::UncookedOnly::FUtils::GetPinTypeFromParamType(Type)
```

<a id="sym-342773"></a>

## UK2Node_UAFComponentGetVariable::PropagateCachedTypeToPin

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/K2Node_UAFComponentGetVariable.cpp, строка 63 · function

```
void UK2Node_UAFComponentGetVariable::PropagateCachedTypeToPin()
```

AST · строки 63–89

```
66 Объявляет — UEdGraphPin* VariablePin = FindPinChecked(TEXT("Variable"));
67 Объявляет — UEdGraphPin* ValuePin = FindPinChecked(TEXT("Value"));
69 Если (!CachedPinType.PinCategory.IsNone() && ValuePin->PinType != CachedPinType)
71   Вызывает ValuePin->BreakAllPinLinks()
72   Записывает в ValuePin->PinType значение CachedPinType
75 Если (!CachedPinType.PinCategory.IsNone() && VariablePin->LinkedTo.Num() == 0 && ValuePin->LinkedTo.Num() == 0)
77   Если (!ValuePin->GetSchema()->IsCurrentPinDefaultValid(ValuePin).IsEmpty())
79     Вызывает ValuePin->GetSchema()->ResetPinToAutogeneratedDefaultValue(ValuePin)
81   Вызывает GetGraph()->NotifyNodeChanged(this)
83   Объявляет — UBlueprint* Blueprint = GetBlueprint();
84   Если (!Blueprint->bBeingCompiled)
86     Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
```

<a id="sym-342774"></a>

## UK2Node_UAFComponentGetVariable::ValidateNodeDuringCompilation

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/K2Node_UAFComponentGetVariable.cpp, строка 91 · function

```
void UK2Node_UAFComponentGetVariable::ValidateNodeDuringCompilation(FCompilerResultsLog & MessageLog) const
```

AST · строки 91–123

```
93 Вызывает Super::ValidateNodeDuringCompilation(MessageLog)
95 Объявляет — const UK2Node* SourceNode = Cast<UK2Node>(MessageLog.FindSourceObject(this));
96 Если (SourceNode == nullptr)
98   Завершает вызов без значения
101 Объявляет — UEdGraphPin* VariablePin = SourceNode->FindPinChecked(TEXT("Variable"));
102 Объявляет — UEdGraphPin* ValuePin = SourceNode->FindPinChecked(TEXT("Value"));
104 Объявляет — const FAnimNextVariableReference VariableReference = UE::UAF::UncookedOnly::FUtils::ParseVariableReferenceFromPin(VariablePin);
105 Если (VariableReference.IsValid())
107   Объявляет — const FAnimNextParamType Type = UE::UAF::UncookedOnly::FUtils::FindVariableType(VariableReference);
108   Объявляет — const FAnimNextParamType PinType = UE::UAF::UncookedOnly::FUtils::GetParamTypeFromPinType(ValuePin->PinType);
109   Объявляет — const UE::UAF::FParamCompatibility Compatibility = UE::UAF::FParamUtils::GetCompatibility(Type, PinType);
110   Если (Compatibility == UE::UAF::EParamCompatibility::Incompatible || Compatibility == UE::UAF::EParamCompatibility::Incompatible_DataLoss)
112     Вызывает MessageLog.Error(*FString::Printf(TEXT("@@ mismatched type, setting '%s' type, but variable is '%s' type"), *PinType.ToString(), *Type.ToString()), this)
115 Иначе
115   Если (VariableReference.IsNone())
117     Вызывает MessageLog.Error(TEXT("@@ variable reference not set"), this)
119   Иначе
121     Вызывает MessageLog.Error(*FString::Printf(TEXT("@@ variable reference '%s' was not found in '%s'"), *VariableReference.GetName().ToString(), VariableReference.GetObject() ? *VariableReference.GetObject()->GetPathName() : TEXT("None")), this)
```

<a id="sym-342775"></a>

## UK2Node_UAFComponentGetVariable::GetMenuActions

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/K2Node_UAFComponentGetVariable.cpp, строка 125 · function

```
void UK2Node_UAFComponentGetVariable::GetMenuActions(FBlueprintActionDatabaseRegistrar & InActionRegistrar) const
```

AST · строки 125–135

```
127 Объявляет — const UClass* ActionKey = GetClass();
128 Если (InActionRegistrar.IsOpenForRegistration(ActionKey))
130   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
131   Вызывает check(NodeSpawner != nullptr)
133   Вызывает InActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-342776"></a>

## UK2Node_UAFComponentGetVariable::PreloadRequiredAssets

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/K2Node_UAFComponentGetVariable.cpp, строка 137 · function

```
void UK2Node_UAFComponentGetVariable::PreloadRequiredAssets()
```

AST · строки 137–141

```
139 Вызывает Super::PreloadRequiredAssets()
140 Вызывает UE::UAF::UncookedOnly::FUtils::PreloadVariableReferenceAssets(FindPinChecked(TEXT("Variable")))
```

<a id="sym-342777"></a>

## UK2Node_UAFComponentSetInputBinding::UK2Node_UAFComponentSetInputBinding

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/K2Node_UAFComponentSetInputBinding.cpp, строка 25 · function

```
UK2Node_UAFComponentSetInputBinding::UK2Node_UAFComponentSetInputBinding()
```

AST · строки 25–28

```
27 Вызывает FunctionReference.SetExternalMember(GET_FUNCTION_NAME_CHECKED(UUAFComponent, BlueprintSetInputBinding), UUAFComponent::StaticClass())
```

<a id="sym-342778"></a>

## UK2Node_UAFComponentSetInputBinding::GetPinMetaData

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/K2Node_UAFComponentSetInputBinding.cpp, строка 30 · function

```
FString UK2Node_UAFComponentSetInputBinding::GetPinMetaData(FName InPinName,FName InKey)
```

AST · строки 30–38

```
32 Если (InPinName == VariablePinName && InKey == TEXT("AllowedType"))
34   Возвращает FAnimNextParamType::GetType<FUAFValueBundle>().ToString()
37 Возвращает Super::GetPinMetaData(InPinName, InKey)
```

<a id="sym-342779"></a>

## UK2Node_UAFComponentSetInputBinding::IsConnectionDisallowed

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/K2Node_UAFComponentSetInputBinding.cpp, строка 40 · function

```
bool UK2Node_UAFComponentSetInputBinding::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

AST · строки 40–58

```
42 Если (MyPin->GetFName() == ComponentPinName && MyPin->Direction == EGPD_Input)
44   Если (const UClass* ConnectedClass = Cast<UClass>(OtherPin->PinType.PinSubCategoryObject.Get()))
46     Если (!AllowedComponentClasses.ContainsByPredicate([ConnectedClass](const UClass* AllowedClass) { return ConnectedClass->IsChildOf(AllowedClass); }))
51       Записывает в OutReason значение LOCTEXT("DisallowedComponentType", "Only UAFComponent and SkeletalMeshComponent types are allowed for input bindings.").ToString()
52       Возвращает true
57 Возвращает Super::IsConnectionDisallowed(MyPin, OtherPin, OutReason)
```

<a id="sym-342780"></a>

## UK2Node_UAFComponentSetInputBinding::IsConnectionDisallowed::__anon4be9b0b90102

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/K2Node_UAFComponentSetInputBinding.cpp, строка 47 · function

```
UK2Node_UAFComponentSetInputBinding::IsConnectionDisallowed::__anon4be9b0b90102(const UClass* AllowedClass)
```

Лямбда AST · строки 47–49

```
46 Захват лямбды — [ConnectedClass]
48 Возвращает ConnectedClass->IsChildOf(AllowedClass)
```

<a id="sym-342781"></a>

## UK2Node_UAFComponentSetInputBinding::ValidateNodeDuringCompilation

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/K2Node_UAFComponentSetInputBinding.cpp, строка 60 · function

```
void UK2Node_UAFComponentSetInputBinding::ValidateNodeDuringCompilation(FCompilerResultsLog & MessageLog) const
```

AST · строки 60–111

```
62 Вызывает Super::ValidateNodeDuringCompilation(MessageLog)
64 Объявляет — const UK2Node* SourceNode = Cast<UK2Node>(MessageLog.FindSourceObject(this));
65 Если (SourceNode == nullptr)
67   Завершает вызов без значения
70 Объявляет — const UEdGraphPin* VariablePin = SourceNode->FindPinChecked(VariablePinName);
72 Объявляет — FAnimNextVariableReference VariableReference = UE::UAF::UncookedOnly::FUtils::ParseVariableReferenceFromPin(VariablePin);
73 Если (VariableReference.IsValid())
75   Объявляет — const FAnimNextParamType Type = UE::UAF::UncookedOnly::FUtils::FindVariableType(VariableReference);
76   Объявляет — const FAnimNextParamType ExpectedType = FAnimNextParamType::GetType<FUAFValueBundle>();
77   Объявляет — const UE::UAF::FParamCompatibility Compatibility = UE::UAF::FParamUtils::GetCompatibility(ExpectedType, Type);
78   Если (Compatibility == UE::UAF::EParamCompatibility::Incompatible || Compatibility == UE::UAF::EParamCompatibility::Incompatible_DataLoss)
80     Вызывает MessageLog.Error(*FString::Printf(TEXT("@@ variable '%s' is of type '%s', but only ValueBundle type variables are allowed"), *VariableReference.GetName().ToString(), *Type.ToString()), this)
83 Иначе
83   Если (VariableReference.IsNone())
85     Вызывает MessageLog.Error(TEXT("@@ variable reference not set"), this)
87   Иначе
89     Вызывает MessageLog.Error(*FString::Printf(TEXT("@@ variable reference '%s' was not found in '%s'"), *VariableReference.GetName().ToString(), VariableReference.GetObject() ? *VariableReference.GetObject()->GetPathName() : TEXT("None")), this)
93 Объявляет — UEdGraphPin* ComponentPin = SourceNode->FindPinChecked(ComponentPinName);
94 Если (ComponentPin->LinkedTo.Num() > 0)
96   Если (const UEdGraphPin* LinkedPin = ComponentPin->LinkedTo[0])
98     Если (const UClass* ConnectedClass = Cast<UClass>(LinkedPin->PinType.PinSubCategoryObject.Get()))
100       Объявляет — const bool bIsAllowed = AllowedComponentClasses.ContainsByPredicate([ConnectedClass](const UClass* AllowedClass) { return ConnectedClass->IsChildOf(AllowedClass); });
104       Если (!bIsAllowed)
106         Вызывает MessageLog.Error(*FString::Printf(TEXT("@@ component type '%s' is not allowed, only UAFComponent and SkeletalMeshComponent are supported"), *ConnectedClass->GetName()), this)
```

<a id="sym-342782"></a>

## UK2Node_UAFComponentSetInputBinding::ValidateNodeDuringCompilation::__anon4be9b0b90202

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/K2Node_UAFComponentSetInputBinding.cpp, строка 101 · function

```
UK2Node_UAFComponentSetInputBinding::ValidateNodeDuringCompilation::__anon4be9b0b90202(const UClass* AllowedClass)
```

Лямбда AST · строки 101–103

```
100 Захват лямбды — [ConnectedClass]
102 Возвращает ConnectedClass->IsChildOf(AllowedClass)
```

<a id="sym-342783"></a>

## UK2Node_UAFComponentSetInputBinding::GetMenuActions

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/K2Node_UAFComponentSetInputBinding.cpp, строка 113 · function

```
void UK2Node_UAFComponentSetInputBinding::GetMenuActions(FBlueprintActionDatabaseRegistrar & InActionRegistrar) const
```

AST · строки 113–123

```
115 Объявляет — const UClass* ActionKey = GetClass();
116 Если (InActionRegistrar.IsOpenForRegistration(ActionKey))
118   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
119   Вызывает check(NodeSpawner != nullptr)
121   Вызывает InActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-342784"></a>

## UK2Node_UAFComponentSetInputBinding::PreloadRequiredAssets

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/K2Node_UAFComponentSetInputBinding.cpp, строка 125 · function

```
void UK2Node_UAFComponentSetInputBinding::PreloadRequiredAssets()
```

AST · строки 125–129

```
127 Вызывает Super::PreloadRequiredAssets()
128 Вызывает UE::UAF::UncookedOnly::FUtils::PreloadVariableReferenceAssets(FindPinChecked(VariablePinName))
```

<a id="sym-342785"></a>

## UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/UniversalObjectLocatorBindingType.cpp, строка 45 · function

```
TSharedRef<SWidget> UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget(const TSharedRef<IPropertyHandle> & InPropertyHandle,const FAnimNextParamType & InType) const
```

AST с фрагментами · строки 45–446

```
47 Операция — class SEditWidget : public SCompoundWidget { SLATE_BEGIN_ARGS(SEditWidget) {} SLATE_END_ARGS() void Construct(const FArguments& InArgs, const TSharedRef<IPropertyHandle>& InPropertyHandle, const FAnimNextParamType& InType) { FilterType = InType; StructProvider = MakeShared<FInstancedStructProvider>(InPropertyHandle); InPropertyHandle->AddChildStructure(StructProvider.ToSharedRef()); FieldIterator = MakeUnique<FFieldIterator>(InType); PropertyHandle = InPropertyHandle; FilterType = InType; LocatorHandle = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNextUniversalObjectLocatorBindingData, Locator)); check(LocatorHandle.IsValid()); LocatorHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([this, InType]() { // Reset property/function/type when setting container PropertyHandle->NotifyPreChange(); PropertyHandle->EnumerateRawData([InType](void* RawData, int32 Index, int32 Num) { TInstancedStruct<FAnimNextUniversalObjectLocatorBindingData>* InstancedStruct = static_cast<TInstancedStruct<FAnimNextUniversalObjectLocatorBindingData>*>(RawData); FAnimNextUniversalObjectLocatorBindingData& Data = InstancedStruct->GetMutable(); Data.Type = InType.IsObjectType() ? FAnimNextUniversalObjectLocatorBindingType::UOL : FAnimNextUniversalObjectLocatorBindingType::Property; Data.Property.Reset(); Data.Function.Reset(); return true; }); PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet); PropertyHandle->NotifyFinishedChangingProperties(); // Now refresh the entries to correspond to the new locator class RefreshEntries(); })); ChildSlot [ SNew(SBox) .WidthOverride(300.0f) .HeightOverride(400.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 2.0f)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ LocatorHandle->CreatePropertyValueWidgetWithCustomization(nullptr) ] ] +SVerticalBox::Slot() .FillHeight(1.0f) .Padding(2.0f) [ SAssignNew(PropertyViewer, UE::PropertyViewer::SPropertyViewer) .OnSelectionChanged(this, &SEditWidget::HandleFieldPicked) .OnGenerateContainer(this, &SEditWidget::HandleGenerateContainer) .FieldIterator(FieldIterator.Get()) .FieldExpander(&FieldExpander) .bShowSearchBox(true) ] ] ]; RefreshEntries(); } void RefreshEntries() { using namespace UE::UniversalObjectLocator; PropertyViewer->RemoveAll(); CachedContainers.Reset(); ContainerMap.Reset(); TOptional<FUniversalObjectLocator> CommonLocator; LocatorHandle->EnumerateConstRawData([&CommonLocator](const void* RawData, const int32 DataIndex, const int32 NumDatas) { const FUniversalObjectLocator& Locator = *static_cast<const FUniversalObjectLocator*>(RawData); if(!CommonLocator.IsSet()) { CommonLocator = Locator; } else if(CommonLocator.GetValue() != Locator) { // No common locator, use empty CommonLocator = FUniversalObjectLocator(); return false; } return true; }); if(!CommonLocator.IsSet()) { return; } FUniversalObjectLocator& Locator = CommonLocator.GetValue(); IUniversalObjectLocatorEditorModule& UolEditorModule = FModuleManager::LoadModuleChecked<IUniversalObjectLocatorEditorModule>("UniversalObjectLocatorEditor"); const FFragmentType* FragmentType = Locator.GetLastFragmentType(); if(FragmentType == nullptr) { return; } TSharedPtr<ILocatorFragmentEditor> LocatorEditor = UolEditorModule.FindLocatorEditor(FragmentType->PrimaryEditorType); if(!LocatorEditor.IsValid()) { return; } UObject* Context = UUAFComponent::StaticClass()->GetDefaultObject(); const UStruct* Struct = LocatorEditor->ResolveClass(*Locator.GetLastFragment(), Context); if(Struct == nullptr) { return; } FieldIterator->CurrentStruct = Struct; if(const UScriptStruct* ScriptStruct = Cast<UScriptStruct>(Struct)) { CachedContainers.Emplace(ScriptStruct->GetDisplayNameText(), ScriptStruct->GetToolTipText(), ScriptStruct); UE::PropertyViewer::SPropertyViewer::FHandle Handle = PropertyViewer->AddContainer(ScriptStruct); ContainerMap.Add(Handle, CachedContainers.Num() - 1); } else if(const UClass* Class = Cast<UClass>(Struct)) { // Add this class { CachedContainers.Emplace(Class->GetDisplayNameText(), Class->GetToolTipText(), Class); UE::PropertyViewer::SPropertyViewer::FHandle Handle = PropertyViewer->AddContainer(Class); ContainerMap.Add(Handle, CachedContainers.Num() - 1); } // Find any UBlueprintFunctionLibrary classes to extend this class TArray<UClass*> Classes; GetDerivedClasses(UBlueprintFunctionLibrary::StaticClass(), Classes, true); for (const UClass* LibraryClass : Classes) { if(LibraryClass->HasAnyClassFlags(CLASS_Abstract)) { continue; } if(LibraryClass->HasAnyClassFlags(CLASS_CompiledFromBlueprint)) { const UBlueprintGeneratedClass* BPClass = Cast<UBlueprintGeneratedClass>(LibraryClass); // Make sure we skip any out-of-date or skeleton classes if(LibraryClass->HasAnyClassFlags(CLASS_NewerVersionExists) || (BPClass && BPClass->IsInternalClass())) { continue; } } auto PassesFilterChecks = [this](const FProperty* InProperty) { if(InProperty && FilterType.IsValid()) { FAnimNextParamType Type = FAnimNextParamType::FromProperty(InProperty); return FParamUtils::GetCompatibility(FilterType, Type).IsCompatible(); } return false; }; for (TFieldIterator<UFunction> FieldIt(LibraryClass); FieldIt; ++FieldIt) { if (FParamUtils::CanUseFunction(*FieldIt, Class)) { if(PassesFilterChecks(FieldIt->GetReturnProperty())) { CachedContainers.Emplace(LibraryClass->GetDisplayNameText(), LibraryClass->GetToolTipText(), LibraryClass); UE::PropertyViewer::SPropertyViewer::FHandle Handle = PropertyViewer->AddContainer(LibraryClass); ContainerMap.Add(Handle, CachedContainers.Num() - 1); break; } } } } } } void HandleFieldPicked(UE::PropertyViewer::SPropertyViewer::FHandle InHandle, TArrayView<const FFieldVariant> InFields, ESelectInfo::Type InSelectionType) { FSlateApplication::Get().DismissAllMenus(); if (InFields.Num() == 0 && FilterType.IsObjectType()) { // Container picked, so set to 'UOL' if possible if (int32* ContainerIndexPtr = ContainerMap.Find(InHandle)) { FContainerInfo& ContainerInfo = CachedContainers[*ContainerIndexPtr]; if(ContainerInfo.Struct) { PropertyHandle->NotifyPreChange(); PropertyHandle->EnumerateRawData([](void* RawData, int32 Index, int32 Num) { TInstancedStruct<FAnimNextUniversalObjectLocatorBindingData>* InstancedStruct = static_cast<TInstancedStruct<FAnimNextUniversalObjectLocatorBindingData>*>(RawData); FAnimNextUniversalObjectLocatorBindingData& Data = InstancedStruct->GetMutable(); Data.Type = FAnimNextUniversalObjectLocatorBindingType::UOL; Data.Property.Reset(); Data.Function.Reset(); return true; }); PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet); PropertyHandle->NotifyFinishedChangingProperties(); } } } else if(InFields.Num() == 1) { if (const UClass* Class = InFields[0].Get<UClass>()) { PropertyHandle->NotifyPreChange(); PropertyHandle->EnumerateRawData([Class](void* RawData, int32 Index, int32 Num) { TInstancedStruct<FAnimNextUniversalObjectLocatorBindingData>* InstancedStruct = static_cast<TInstancedStruct<FAnimNextUniversalObjectLocatorBindingData>*>(RawData); FAnimNextUniversalObjectLocatorBindingData& Data = InstancedStruct->GetMutable(); Data.Type = FAnimNextUniversalObjectLocatorBindingType::UOL; Data.Property.Reset(); Data.Function.Reset(); return true; }); PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet); PropertyHandle->NotifyFinishedChangingProperties(); } else if(const FProperty* Property = InFields[0].Get<FProperty>()) { PropertyHandle->NotifyPreChange(); PropertyHandle->EnumerateRawData([Property](void* RawData, int32 Index, int32 Num) { TInstancedStruct<FAnimNextUniversalObjectLocatorBindingData>* InstancedStruct = static_cast<TInstancedStruct<FAnimNextUniversalObjectLocatorBindingData>*>(RawData); FAnimNextUniversalObjectLocatorBindingData& Data = InstancedStruct->GetMutable(); Data.Type = FAnimNextUniversalObjectLocatorBindingType::Property; Data.Property = const_cast<FProperty*>(Property); Data.Function.Reset(); return true; }); PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet); PropertyHandle->NotifyFinishedChangingProperties(); } else if(const UFunction* Function = InFields[0].Get<UFunction>()) { PropertyHandle->NotifyPreChange(); PropertyHandle->EnumerateRawData([Function](void* RawData, int32 Index, int32 Num) { TInstancedStruct<FAnimNextUniversalObjectLocatorBindingData>* InstancedStruct = static_cast<TInstancedStruct<FAnimNextUniversalObjectLocatorBindingData>*>(RawData); FAnimNextUniversalObjectLocatorBindingData& Data = InstancedStruct->GetMutable(); if(Function->GetOuterUClass()->IsChildOf(UBlueprintFunctionLibrary::StaticClass())) { Data.Type = FAnimNextUniversalObjectLocatorBindingType::HoistedFunction; } else { Data.Type = FAnimNextUniversalObjectLocatorBindingType::Function; } Data.Property.Reset(); Data.Function = const_cast<UFunction*>(Function); return true; }); PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet); PropertyHandle->NotifyFinishedChangingProperties(); } } } TSharedRef<SWidget> HandleGenerateContainer(UE::PropertyViewer::SPropertyViewer::FHandle InHandle, TOptional<FText> InDisplayName) { if(int32* ContainerIndexPtr = ContainerMap.Find(InHandle)) { if(CachedContainers.IsValidIndex(*ContainerIndexPtr)) { FContainerInfo& ContainerInfo = CachedContainers[*ContainerIndexPtr]; return SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("ClassIcon.Object")) ] +SHorizontalBox::Slot() .Padding(4.0f) [ SNew(STextBlock) .Text(ContainerInfo.DisplayName) .ToolTipText(ContainerInfo.TooltipText) ]; } } return SNullWidget::NullWidget; } TSharedPtr<IPropertyHandle> LocatorHandle; TSharedPtr<IPropertyHandle> PropertyHandle; TSharedPtr<UE::PropertyViewer::SPropertyViewer> PropertyViewer; FAnimNextParamType FilterType; struct FFieldIterator : UE::PropertyViewer::IFieldIterator { FFieldIterator(const FAnimNextParamType& InFilterType) : FilterType(InFilterType) {} virtual TArray<FFieldVariant> GetFields(const UStruct* InStruct, const FName InFieldName, const UStruct* InContainerStruct) const { auto PassesFilterChecks = [this](const FProperty* InProperty) { if(InProperty && FilterType.IsValid()) { FAnimNextParamType Type = FAnimNextParamType::FromProperty(InProperty); return FParamUtils::GetCompatibility(FilterType, Type).IsCompatible(); } return true; }; TArray<FFieldVariant> Result; for (TFieldIterator<FProperty> PropertyIt(InStruct, EFieldIteratorFlags::IncludeSuper, EFieldIteratorFlags::ExcludeDeprecated, EFieldIteratorFlags::IncludeInterfaces); PropertyIt; ++PropertyIt) { FProperty* Property = *PropertyIt; if (FParamUtils::CanUseProperty(Property)) { if(PassesFilterChecks(Property)) { Result.Add(FFieldVariant(Property)); } } } for (TFieldIterator<UFunction> FunctionIt(InStruct, EFieldIteratorFlags::IncludeSuper, EFieldIteratorFlags::ExcludeDeprecated, EFieldIteratorFlags::IncludeInterfaces); FunctionIt; ++FunctionIt) { UFunction* Function = *FunctionIt; if (FParamUtils::CanUseFunction(Function, CastChecked<UClass>(CurrentStruct))) { if(PassesFilterChecks(Function->GetReturnProperty())) { Result.Add(FFieldVariant(Function)); } } } return Result; } FAnimNextParamType FilterType; const UStruct* CurrentStruct = nullptr; }; struct FFieldExpander : UE::PropertyViewer::IFieldExpander { virtual TOptional<const UClass*> CanExpandObject(const FObjectPropertyBase* Property, const UObject* Instance) const override { return TOptional<const UClass*>(); } virtual bool CanExpandScriptStruct(const FStructProperty* StructProperty) const override { return false; } virtual TOptional<const UStruct*> GetExpandedFunction(const UFunction* Function) const override { return TOptional<const UStruct*>(); } } FieldExpander; TUniquePtr<FFieldIterator> FieldIterator; struct FContainerInfo { FContainerInfo(const FText& InDisplayName, const FText& InTooltipText, const UStruct* InStruct) : DisplayName(InDisplayName) , TooltipText(InTooltipText) , Struct(InStruct) {} FText DisplayName; FText TooltipText; const UStruct* Struct = nullptr; }; TArray<FContainerInfo> CachedContainers; TMap<UE::PropertyViewer::SPropertyViewer::FHandle, int32> ContainerMap; TSharedPtr<FInstancedStructProvider> StructProvider; }
445 Возвращает SNew(SEditWidget, InPropertyHandle, InType)
```

<a id="sym-342786"></a>

## UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget::SEditWidget::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/UniversalObjectLocatorBindingType.cpp, строка 49 · function

```
UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget::SEditWidget::SLATE_BEGIN_ARGS(SEditWidget)
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-342787"></a>

## UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget::SEditWidget::SLATE_END_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/UniversalObjectLocatorBindingType.cpp, строка 50 · function

```
UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget::SEditWidget::SLATE_END_ARGS()
```

Границы Ctags · строки 50–117

```
54 Записывает в FilterType значение InType
55 Записывает в StructProvider значение MakeShared<FInstancedStructProvider>(InPropertyHandle)
56 Вызывает InPropertyHandle->AddChildStructure(StructProvider.ToSharedRef())
57 Записывает в FieldIterator значение MakeUnique<FFieldIterator>(InType)
58 Записывает в PropertyHandle значение InPropertyHandle
59 Записывает в FilterType значение InType
61 Записывает в LocatorHandle значение InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNextUniversalObjectLocatorBindingData, Locator))
62 Вызывает check(LocatorHandle.IsValid())
64 Вызывает LocatorHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([this, InType]() { // Reset property/function/type when setting container PropertyHandle->NotifyPreChange(); PropertyHandle->EnumerateRawData([InType](void* RawData, int32 Index, int32 Num) { TInstancedStruct<FAnimNextUniversalObjectLocatorBindingData>* InstancedStruct = static_cast<TInstancedStruct<FAnimNextUniversalObjectLocatorBindingData>*>(RawData); FAnimNextUniversalObjectLocatorBindingData& Data = InstancedStruct->GetMutable(); Data.Type = InType.IsObjectType() ? FAnimNextUniversalObjectLocatorBindingType::UOL : FAnimNextUniversalObjectLocatorBindingType::Property; Data.Property.Reset(); Data.Function.Reset(); return true; }); PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet); PropertyHandle->NotifyFinishedChangingProperties(); // Now refresh the entries to correspond to the new locator class RefreshEntries(); }))
84 Операция — ChildSlot [ SNew(SBox) .WidthOverride(300.0f) .HeightOverride(400.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 2.0f)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ LocatorHandle->CreatePropertyValueWidgetWithCustomization(nullptr) ] ] +SVerticalBox::Slot() .FillHeight(1.0f) .Padding(2.0f) [ SAssignNew(PropertyViewer, UE::PropertyViewer::SPropertyViewer) .OnSelectionChanged(this, &SEditWidget::HandleFieldPicked) .OnGenerateContainer(this, &SEditWidget::HandleGenerateContainer) .FieldIterator(FieldIterator.Get()) .FieldExpander(&FieldExpander) .bShowSearchBox(true) ] ] ]
116 Вызывает RefreshEntries()
```

<a id="sym-342788"></a>

## UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget::SEditWidget::SLATE_END_ARGS::__anon41dad4f20102

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/UniversalObjectLocatorBindingType.cpp, строка 65 · function

```
UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget::SEditWidget::SLATE_END_ARGS::__anon41dad4f20102()
```

Лямбда AST · строки 65–82

```
64 Захват лямбды — [this, InType]
67 Вызывает PropertyHandle->NotifyPreChange()
68 Вызывает PropertyHandle->EnumerateRawData([InType](void* RawData, int32 Index, int32 Num) { TInstancedStruct<FAnimNextUniversalObjectLocatorBindingData>* InstancedStruct = static_cast<TInstancedStruct<FAnimNextUniversalObjectLocatorBindingData>*>(RawData); FAnimNextUniversalObjectLocatorBindingData& Data = InstancedStruct->GetMutable(); Data.Type = InType.IsObjectType() ? FAnimNextUniversalObjectLocatorBindingType::UOL : FAnimNextUniversalObjectLocatorBindingType::Property; Data.Property.Reset(); Data.Function.Reset(); return true; })
77 Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
78 Вызывает PropertyHandle->NotifyFinishedChangingProperties()
81 Вызывает RefreshEntries()
```

<a id="sym-342789"></a>

## UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget::SEditWidget::SLATE_END_ARGS::__anon41dad4f20102::__anon41dad4f20202

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/UniversalObjectLocatorBindingType.cpp, строка 69 · function

```
UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget::SEditWidget::SLATE_END_ARGS::__anon41dad4f20102::__anon41dad4f20202(void* RawData, int32 Index, int32 Num)
```

Лямбда AST · строки 69–76

```
68 Захват лямбды — [InType]
70 Объявляет — TInstancedStruct<FAnimNextUniversalObjectLocatorBindingData>* InstancedStruct = static_cast<TInstancedStruct<FAnimNextUniversalObjectLocatorBindingData>*>(RawData);
71 Объявляет — FAnimNextUniversalObjectLocatorBindingData& Data = InstancedStruct->GetMutable();
72 Записывает в Data.Type значение InType.IsObjectType() ? FAnimNextUniversalObjectLocatorBindingType::UOL : FAnimNextUniversalObjectLocatorBindingType::Property
73 Вызывает Data.Property.Reset()
74 Вызывает Data.Function.Reset()
75 Возвращает true
```

<a id="sym-342790"></a>

## UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget::SEditWidget::RefreshEntries

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/UniversalObjectLocatorBindingType.cpp, строка 119 · function

```
void UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget::SEditWidget::RefreshEntries()
```

AST · строки 119–236

```
121 Объявляет — using namespace UE::UniversalObjectLocator;
123 Вызывает PropertyViewer->RemoveAll()
124 Вызывает CachedContainers.Reset()
125 Вызывает ContainerMap.Reset()
127 Объявляет — TOptional<FUniversalObjectLocator> CommonLocator;
128 Вызывает LocatorHandle->EnumerateConstRawData([&CommonLocator](const void* RawData, const int32 DataIndex, const int32 NumDatas) { const FUniversalObjectLocator& Locator = *static_cast<const FUniversalObjectLocator*>(RawData); if(!CommonLocator.IsSet()) { CommonLocator = Locator; } else if(CommonLocator.GetValue() != Locator) { // No common locator, use empty CommonLocator = FUniversalObjectLocator(); return false; } return true; })
144 Если (!CommonLocator.IsSet())
146   Завершает вызов без значения
149 Объявляет — FUniversalObjectLocator& Locator = CommonLocator.GetValue();
151 Объявляет — IUniversalObjectLocatorEditorModule& UolEditorModule = FModuleManager::LoadModuleChecked<IUniversalObjectLocatorEditorModule>("UniversalObjectLocatorEditor");
152 Объявляет — const FFragmentType* FragmentType = Locator.GetLastFragmentType();
153 Если (FragmentType == nullptr)
155   Завершает вызов без значения
158 Объявляет — TSharedPtr<ILocatorFragmentEditor> LocatorEditor = UolEditorModule.FindLocatorEditor(FragmentType->PrimaryEditorType);
159 Если (!LocatorEditor.IsValid())
161   Завершает вызов без значения
164 Объявляет — UObject* Context = UUAFComponent::StaticClass()->GetDefaultObject();
165 Объявляет — const UStruct* Struct = LocatorEditor->ResolveClass(*Locator.GetLastFragment(), Context);
166 Если (Struct == nullptr)
168   Завершает вызов без значения
171 Записывает в FieldIterator->CurrentStruct значение Struct
173 Если (const UScriptStruct* ScriptStruct = Cast<UScriptStruct>(Struct))
175   Вызывает CachedContainers.Emplace(ScriptStruct->GetDisplayNameText(), ScriptStruct->GetToolTipText(), ScriptStruct)
176   Объявляет — UE::PropertyViewer::SPropertyViewer::FHandle Handle = PropertyViewer->AddContainer(ScriptStruct);
177   Вызывает ContainerMap.Add(Handle, CachedContainers.Num() - 1)
179 Иначе
179   Если (const UClass* Class = Cast<UClass>(Struct))
183     Вызывает CachedContainers.Emplace(Class->GetDisplayNameText(), Class->GetToolTipText(), Class)
184     Объявляет — UE::PropertyViewer::SPropertyViewer::FHandle Handle = PropertyViewer->AddContainer(Class);
185     Вызывает ContainerMap.Add(Handle, CachedContainers.Num() - 1)
189     Объявляет — TArray<UClass*> Classes;
190     Вызывает GetDerivedClasses(UBlueprintFunctionLibrary::StaticClass(), Classes, true)
191     Перебор — for (const UClass* LibraryClass : Classes)
193       Если (LibraryClass->HasAnyClassFlags(CLASS_Abstract))
195         Переходит к следующей итерации — continue;
198       Если (LibraryClass->HasAnyClassFlags(CLASS_CompiledFromBlueprint))
200         Объявляет — const UBlueprintGeneratedClass* BPClass = Cast<UBlueprintGeneratedClass>(LibraryClass);
203         Если (LibraryClass->HasAnyClassFlags(CLASS_NewerVersionExists) || (BPClass && BPClass->IsInternalClass()))
206           Переходит к следующей итерации — continue;
210       Объявляет — auto PassesFilterChecks = [this](const FProperty* InProperty) { if(InProperty && FilterType.IsValid()) { FAnimNextParamType Type = FAnimNextParamType::FromProperty(InProperty); return FParamUtils::GetCompatibility(FilterType, Type).IsCompatible(); } return false; };
221       Цикл — for (TFieldIterator<UFunction> FieldIt(LibraryClass); FieldIt; ++FieldIt)
223         Если (FParamUtils::CanUseFunction(*FieldIt, Class))
225           Если (PassesFilterChecks(FieldIt->GetReturnProperty()))
227             Вызывает CachedContainers.Emplace(LibraryClass->GetDisplayNameText(), LibraryClass->GetToolTipText(), LibraryClass)
228             Объявляет — UE::PropertyViewer::SPropertyViewer::FHandle Handle = PropertyViewer->AddContainer(LibraryClass);
229             Вызывает ContainerMap.Add(Handle, CachedContainers.Num() - 1)
230             Выходит из ближайшего цикла или switch — break;
```

<a id="sym-342791"></a>

## UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget::SEditWidget::RefreshEntries::__anon41dad4f20302

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/UniversalObjectLocatorBindingType.cpp, строка 129 · function

```
UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget::SEditWidget::RefreshEntries::__anon41dad4f20302(const void* RawData, const int32 DataIndex, const int32 NumDatas)
```

Лямбда AST · строки 129–142

```
128 Захват лямбды — [&CommonLocator]
130 Объявляет — const FUniversalObjectLocator& Locator = *static_cast<const FUniversalObjectLocator*>(RawData);
131 Если (!CommonLocator.IsSet())
133   Записывает в CommonLocator значение Locator
135 Иначе
135   Если (CommonLocator.GetValue() != Locator)
138     Записывает в CommonLocator значение FUniversalObjectLocator()
139     Возвращает false
141 Возвращает true
```

<a id="sym-342792"></a>

## UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget::SEditWidget::RefreshEntries::__anon41dad4f20402

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/UniversalObjectLocatorBindingType.cpp, строка 211 · function

```
UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget::SEditWidget::RefreshEntries::__anon41dad4f20402(const FProperty* InProperty)
```

Лямбда AST · строки 211–219

```
210 Захват лямбды — [this]
212 Если (InProperty && FilterType.IsValid())
214   Объявляет — FAnimNextParamType Type = FAnimNextParamType::FromProperty(InProperty);
215   Возвращает FParamUtils::GetCompatibility(FilterType, Type).IsCompatible()
218 Возвращает false
```

<a id="sym-342793"></a>

## UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget::SEditWidget::HandleFieldPicked

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/UniversalObjectLocatorBindingType.cpp, строка 238 · function

```
void UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget::SEditWidget::HandleFieldPicked(UE::PropertyViewer::SPropertyViewer::FHandle InHandle,TArrayView<const FFieldVariant> InFields,ESelectInfo::Type InSelectionType)
```

AST · строки 238–319

```
240 Вызывает FSlateApplication::Get().DismissAllMenus()
241 Если (InFields.Num() == 0 && FilterType.IsObjectType())
244   Если (int32* ContainerIndexPtr = ContainerMap.Find(InHandle))
246     Объявляет — FContainerInfo& ContainerInfo = CachedContainers[*ContainerIndexPtr];
247     Если (ContainerInfo.Struct)
249       Вызывает PropertyHandle->NotifyPreChange()
250       Вызывает PropertyHandle->EnumerateRawData([](void* RawData, int32 Index, int32 Num) { TInstancedStruct<FAnimNextUniversalObjectLocatorBindingData>* InstancedStruct = static_cast<TInstancedStruct<FAnimNextUniversalObjectLocatorBindingData>*>(RawData); FAnimNextUniversalObjectLocatorBindingData& Data = InstancedStruct->GetMutable(); Data.Type = FAnimNextUniversalObjectLocatorBindingType::UOL; Data.Property.Reset(); Data.Function.Reset(); return true; })
259       Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
260       Вызывает PropertyHandle->NotifyFinishedChangingProperties()
264 Иначе
264   Если (InFields.Num() == 1)
266     Если (const UClass* Class = InFields[0].Get<UClass>())
268       Вызывает PropertyHandle->NotifyPreChange()
269       Вызывает PropertyHandle->EnumerateRawData([Class](void* RawData, int32 Index, int32 Num) { TInstancedStruct<FAnimNextUniversalObjectLocatorBindingData>* InstancedStruct = static_cast<TInstancedStruct<FAnimNextUniversalObjectLocatorBindingData>*>(RawData); FAnimNextUniversalObjectLocatorBindingData& Data = InstancedStruct->GetMutable(); Data.Type = FAnimNextUniversalObjectLocatorBindingType::UOL; Data.Property.Reset(); Data.Function.Reset(); return true; })
278       Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
279       Вызывает PropertyHandle->NotifyFinishedChangingProperties()
281     Иначе
281       Если (const FProperty* Property = InFields[0].Get<FProperty>())
283         Вызывает PropertyHandle->NotifyPreChange()
284         Вызывает PropertyHandle->EnumerateRawData([Property](void* RawData, int32 Index, int32 Num) { TInstancedStruct<FAnimNextUniversalObjectLocatorBindingData>* InstancedStruct = static_cast<TInstancedStruct<FAnimNextUniversalObjectLocatorBindingData>*>(RawData); FAnimNextUniversalObjectLocatorBindingData& Data = InstancedStruct->GetMutable(); Data.Type = FAnimNextUniversalObjectLocatorBindingType::Property; Data.Property = const_cast<FProperty*>(Property); Data.Function.Reset(); return true; })
293         Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
294         Вызывает PropertyHandle->NotifyFinishedChangingProperties()
296       Иначе
296         Если (const UFunction* Function = InFields[0].Get<UFunction>())
298           Вызывает PropertyHandle->NotifyPreChange()
299           Вызывает PropertyHandle->EnumerateRawData([Function](void* RawData, int32 Index, int32 Num) { TInstancedStruct<FAnimNextUniversalObjectLocatorBindingData>* InstancedStruct = static_cast<TInstancedStruct<FAnimNextUniversalObjectLocatorBindingData>*>(RawData); FAnimNextUniversalObjectLocatorBindingData& Data = InstancedStruct->GetMutable(); if(Function->GetOuterUClass()->IsChildOf(UBlueprintFunctionLibrary::StaticClass())) { Data.Type = FAnimNextUniversalObjectLocatorBindingType::HoistedFunction; } else { Data.Type = FAnimNextUniversalObjectLocatorBindingType::Function; } Data.Property.Reset(); Data.Function = const_cast<UFunction*>(Function); return true; })
315           Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
316           Вызывает PropertyHandle->NotifyFinishedChangingProperties()
```

<a id="sym-342794"></a>

## UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget::SEditWidget::HandleFieldPicked::__anon41dad4f20502

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/UniversalObjectLocatorBindingType.cpp, строка 251 · function

```
UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget::SEditWidget::HandleFieldPicked::__anon41dad4f20502(void* RawData, int32 Index, int32 Num)
```

Лямбда AST · строки 251–258

```
250 Захват лямбды — []
252 Объявляет — TInstancedStruct<FAnimNextUniversalObjectLocatorBindingData>* InstancedStruct = static_cast<TInstancedStruct<FAnimNextUniversalObjectLocatorBindingData>*>(RawData);
253 Объявляет — FAnimNextUniversalObjectLocatorBindingData& Data = InstancedStruct->GetMutable();
254 Записывает в Data.Type значение FAnimNextUniversalObjectLocatorBindingType::UOL
255 Вызывает Data.Property.Reset()
256 Вызывает Data.Function.Reset()
257 Возвращает true
```

<a id="sym-342795"></a>

## UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget::SEditWidget::HandleFieldPicked::__anon41dad4f20602

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/UniversalObjectLocatorBindingType.cpp, строка 270 · function

```
UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget::SEditWidget::HandleFieldPicked::__anon41dad4f20602(void* RawData, int32 Index, int32 Num)
```

Лямбда AST · строки 270–277

```
269 Захват лямбды — [Class]
271 Объявляет — TInstancedStruct<FAnimNextUniversalObjectLocatorBindingData>* InstancedStruct = static_cast<TInstancedStruct<FAnimNextUniversalObjectLocatorBindingData>*>(RawData);
272 Объявляет — FAnimNextUniversalObjectLocatorBindingData& Data = InstancedStruct->GetMutable();
273 Записывает в Data.Type значение FAnimNextUniversalObjectLocatorBindingType::UOL
274 Вызывает Data.Property.Reset()
275 Вызывает Data.Function.Reset()
276 Возвращает true
```

<a id="sym-342796"></a>

## UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget::SEditWidget::HandleFieldPicked::__anon41dad4f20702

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/UniversalObjectLocatorBindingType.cpp, строка 285 · function

```
UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget::SEditWidget::HandleFieldPicked::__anon41dad4f20702(void* RawData, int32 Index, int32 Num)
```

Лямбда AST · строки 285–292

```
284 Захват лямбды — [Property]
286 Объявляет — TInstancedStruct<FAnimNextUniversalObjectLocatorBindingData>* InstancedStruct = static_cast<TInstancedStruct<FAnimNextUniversalObjectLocatorBindingData>*>(RawData);
287 Объявляет — FAnimNextUniversalObjectLocatorBindingData& Data = InstancedStruct->GetMutable();
288 Записывает в Data.Type значение FAnimNextUniversalObjectLocatorBindingType::Property
289 Записывает в Data.Property значение const_cast<FProperty*>(Property)
290 Вызывает Data.Function.Reset()
291 Возвращает true
```

<a id="sym-342797"></a>

## UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget::SEditWidget::HandleFieldPicked::__anon41dad4f20802

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/UniversalObjectLocatorBindingType.cpp, строка 300 · function

```
UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget::SEditWidget::HandleFieldPicked::__anon41dad4f20802(void* RawData, int32 Index, int32 Num)
```

Лямбда AST · строки 300–314

```
299 Захват лямбды — [Function]
301 Объявляет — TInstancedStruct<FAnimNextUniversalObjectLocatorBindingData>* InstancedStruct = static_cast<TInstancedStruct<FAnimNextUniversalObjectLocatorBindingData>*>(RawData);
302 Объявляет — FAnimNextUniversalObjectLocatorBindingData& Data = InstancedStruct->GetMutable();
303 Если (Function->GetOuterUClass()->IsChildOf(UBlueprintFunctionLibrary::StaticClass()))
305   Записывает в Data.Type значение FAnimNextUniversalObjectLocatorBindingType::HoistedFunction
307 Иначе
309   Записывает в Data.Type значение FAnimNextUniversalObjectLocatorBindingType::Function
311 Вызывает Data.Property.Reset()
312 Записывает в Data.Function значение const_cast<UFunction*>(Function)
313 Возвращает true
```

<a id="sym-342798"></a>

## UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget::SEditWidget::HandleGenerateContainer

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/UniversalObjectLocatorBindingType.cpp, строка 321 · function

```
TSharedRef<SWidget> UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget::SEditWidget::HandleGenerateContainer(UE::PropertyViewer::SPropertyViewer::FHandle InHandle,TOptional<FText> InDisplayName)
```

AST · строки 321–349

```
323 Если (int32* ContainerIndexPtr = ContainerMap.Find(InHandle))
325   Если (CachedContainers.IsValidIndex(*ContainerIndexPtr))
327     Объявляет — FContainerInfo& ContainerInfo = CachedContainers[*ContainerIndexPtr];
329     Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("ClassIcon.Object")) ] +SHorizontalBox::Slot() .Padding(4.0f) [ SNew(STextBlock) .Text(ContainerInfo.DisplayName) .ToolTipText(ContainerInfo.TooltipText) ]
348 Возвращает SNullWidget::NullWidget
```

<a id="sym-342799"></a>

## UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget::SEditWidget::FFieldIterator::FFieldIterator

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/UniversalObjectLocatorBindingType.cpp, строка 360 · function

```
UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget::SEditWidget::FFieldIterator::FFieldIterator(const FAnimNextParamType & InFilterType)
```

AST · строки 360–362

```
361 Инициализирует — : FilterType(InFilterType)
362 Пустое тело функции.
```

<a id="sym-342800"></a>

## UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget::SEditWidget::FFieldIterator::GetFields

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/UniversalObjectLocatorBindingType.cpp, строка 364 · function

```
TArray<FFieldVariant> UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget::SEditWidget::FFieldIterator::GetFields(const UStruct * InStruct,const FName InFieldName,const UStruct * InContainerStruct) const
```

AST · строки 364–401

```
366 Объявляет — auto PassesFilterChecks = [this](const FProperty* InProperty) { if(InProperty && FilterType.IsValid()) { FAnimNextParamType Type = FAnimNextParamType::FromProperty(InProperty); return FParamUtils::GetCompatibility(FilterType, Type).IsCompatible(); } return true; };
377 Объявляет — TArray<FFieldVariant> Result;
378 Цикл — for (TFieldIterator<FProperty> PropertyIt(InStruct, EFieldIteratorFlags::IncludeSuper, EFieldIteratorFlags::ExcludeDeprecated, EFieldIteratorFlags::IncludeInterfaces); PropertyIt; ++PropertyIt)
380   Объявляет — FProperty* Property = *PropertyIt;
381   Если (FParamUtils::CanUseProperty(Property))
383     Если (PassesFilterChecks(Property))
385       Вызывает Result.Add(FFieldVariant(Property))
389 Цикл — for (TFieldIterator<UFunction> FunctionIt(InStruct, EFieldIteratorFlags::IncludeSuper, EFieldIteratorFlags::ExcludeDeprecated, EFieldIteratorFlags::IncludeInterfaces); FunctionIt; ++FunctionIt)
391   Объявляет — UFunction* Function = *FunctionIt;
392   Если (FParamUtils::CanUseFunction(Function, CastChecked<UClass>(CurrentStruct)))
394     Если (PassesFilterChecks(Function->GetReturnProperty()))
396       Вызывает Result.Add(FFieldVariant(Function))
400 Возвращает Result
```

<a id="sym-342801"></a>

## UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget::SEditWidget::FFieldIterator::GetFields::__anon41dad4f20902

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/UniversalObjectLocatorBindingType.cpp, строка 367 · function

```
UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget::SEditWidget::FFieldIterator::GetFields::__anon41dad4f20902(const FProperty* InProperty)
```

Лямбда AST · строки 367–375

```
366 Захват лямбды — [this]
368 Если (InProperty && FilterType.IsValid())
370   Объявляет — FAnimNextParamType Type = FAnimNextParamType::FromProperty(InProperty);
371   Возвращает FParamUtils::GetCompatibility(FilterType, Type).IsCompatible()
374 Возвращает true
```

<a id="sym-342802"></a>

## UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget::SEditWidget::FFieldExpander::CanExpandObject

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/UniversalObjectLocatorBindingType.cpp, строка 409 · function

```
TOptional<const UClass * > UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget::SEditWidget::FFieldExpander::CanExpandObject(const FObjectPropertyBase * Property,const UObject * Instance) const
```

AST · строки 409–412

```
411 Возвращает TOptional<const UClass*>()
```

<a id="sym-342803"></a>

## UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget::SEditWidget::FFieldExpander::CanExpandScriptStruct

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/UniversalObjectLocatorBindingType.cpp, строка 413 · function

```
bool UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget::SEditWidget::FFieldExpander::CanExpandScriptStruct(const FStructProperty * StructProperty) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 413–416

```
415 Возвращает false
```

<a id="sym-342804"></a>

## UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget::SEditWidget::FFieldExpander::GetExpandedFunction

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/UniversalObjectLocatorBindingType.cpp, строка 417 · function

```
TOptional<const UStruct * > UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget::SEditWidget::FFieldExpander::GetExpandedFunction(const UFunction * Function) const
```

AST · строки 417–420

```
419 Возвращает TOptional<const UStruct*>()
```

<a id="sym-342805"></a>

## UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget::SEditWidget::FContainerInfo::FContainerInfo

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/UniversalObjectLocatorBindingType.cpp, строка 427 · function

```
UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget::SEditWidget::FContainerInfo::FContainerInfo(const FText & InDisplayName,const FText & InTooltipText,const UStruct * InStruct)
```

AST · строки 427–431

```
428 Инициализирует — : DisplayName(InDisplayName) , TooltipText(InTooltipText) , Struct(InStruct)
431 Пустое тело функции.
```

<a id="sym-342806"></a>

## UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::GetDisplayText

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/UniversalObjectLocatorBindingType.cpp, строка 448 · function

```
FText UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::GetDisplayText(TConstStructView<FAnimNextVariableBindingData> InBindingData) const
```

AST · строки 448–524

```
450 Объявляет — using namespace UE::UniversalObjectLocator;
452 Объявляет — const FAnimNextUniversalObjectLocatorBindingData* LocatorBinding = InBindingData.GetPtr<FAnimNextUniversalObjectLocatorBindingData>();
453 Если (LocatorBinding == nullptr)
455   Возвращает LOCTEXT("NoLocatorLabel", "None")
458 Объявляет — TStringBuilder<256> StringBuilder;
459 Объявляет — IUniversalObjectLocatorEditorModule& UolEditorModule = FModuleManager::LoadModuleChecked<IUniversalObjectLocatorEditorModule>("UniversalObjectLocatorEditor");
460 Вызывает LocatorBinding->Locator.ForEachFragment([&UolEditorModule, &StringBuilder](int32 FragmentIndex, int32 NumFragments, const FUniversalObjectLocatorFragment& InFragment) { if(const FFragmentType* FragmentType = InFragment.GetFragmentType()) { TSharedPtr<ILocatorFragmentEditor> LocatorEditor = UolEditorModule.FindLocatorEditor(FragmentType->PrimaryEditorType); if(LocatorEditor.IsValid()) { FText Text = LocatorEditor->GetDisplayText(&InFragment); if(FragmentIndex != 0) { StringBuilder.Append(TEXT(".")); } StringBuilder.Append(Text.ToString()); return true; } } return false; })
480 Выбор ветви — switch(LocatorBinding->Type)
482   Ветка FAnimNextUniversalObjectLocatorBindingType::UOL
483     Выходит из ближайшего цикла или switch — break;
484   Ветка FAnimNextUniversalObjectLocatorBindingType::Property
485     Если (StringBuilder.Len() > 0)
487       Вызывает StringBuilder.Append(TEXT("."))
489     Если (FProperty* Property = LocatorBinding->Property.Get())
491       Вызывает Property->GetFName().AppendString(StringBuilder)
493     Иначе
493       Если (!LocatorBinding->Property.IsPathToFieldEmpty())
495         Вызывает StringBuilder.Append(TEXT("???"))
497       Иначе
499         Вызывает StringBuilder.Append(TEXT("None"))
501     Выходит из ближайшего цикла или switch — break;
502   Ветка FAnimNextUniversalObjectLocatorBindingType::Function
503   Ветка FAnimNextUniversalObjectLocatorBindingType::HoistedFunction
504     Если (StringBuilder.Len() > 0)
506       Вызывает StringBuilder.Append(TEXT("."))
508     Если (UFunction* Function = LocatorBinding->Function.Get())
510       Вызывает Function->GetFName().AppendString(StringBuilder)
512     Иначе
512       Если (!LocatorBinding->Function.IsNull())
514         Вызывает StringBuilder.Append(TEXT("???"))
516       Иначе
518         Вызывает StringBuilder.Append(TEXT("None"))
520     Выходит из ближайшего цикла или switch — break;
523 Возвращает FText::FromStringView(StringBuilder)
```

<a id="sym-342807"></a>

## UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::GetDisplayText::__anon41dad4f20a02

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/UniversalObjectLocatorBindingType.cpp, строка 461 · function

```
UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::GetDisplayText::__anon41dad4f20a02(int32 FragmentIndex, int32 NumFragments, const FUniversalObjectLocatorFragment& InFragment)
```

Лямбда AST · строки 461–478

```
460 Захват лямбды — [&UolEditorModule, &StringBuilder]
462 Если (const FFragmentType* FragmentType = InFragment.GetFragmentType())
464   Объявляет — TSharedPtr<ILocatorFragmentEditor> LocatorEditor = UolEditorModule.FindLocatorEditor(FragmentType->PrimaryEditorType);
465   Если (LocatorEditor.IsValid())
467     Объявляет — FText Text = LocatorEditor->GetDisplayText(&InFragment);
468     Если (FragmentIndex != 0)
470       Вызывает StringBuilder.Append(TEXT("."))
472     Вызывает StringBuilder.Append(Text.ToString())
473     Возвращает true
477 Возвращает false
```

<a id="sym-342808"></a>

## UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::GetTooltipText

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/UniversalObjectLocatorBindingType.cpp, строка 526 · function

```
FText UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::GetTooltipText(TConstStructView<FAnimNextVariableBindingData> InBindingData) const
```

AST · строки 526–613

```
528 Объявляет — using namespace UE::UniversalObjectLocator;
530 Объявляет — const FAnimNextUniversalObjectLocatorBindingData* LocatorBinding = InBindingData.GetPtr<FAnimNextUniversalObjectLocatorBindingData>();
531 Если (LocatorBinding == nullptr)
533   Возвращает FText::GetEmpty()
536 Объявляет — TStringBuilder<256> StringBuilder;
537 Объявляет — IUniversalObjectLocatorEditorModule& UolEditorModule = FModuleManager::LoadModuleChecked<IUniversalObjectLocatorEditorModule>("UniversalObjectLocatorEditor");
538 Объявляет — bool bSuccess = LocatorBinding->Locator.ForEachFragment([&UolEditorModule, &StringBuilder](int32 FragmentIndex, int32 NumFragments, const FUniversalObjectLocatorFragment& InFragment) { if(const FFragmentType* FragmentType = InFragment.GetFragmentType()) { TSharedPtr<ILocatorFragmentEditor> LocatorEditor = UolEditorModule.FindLocatorEditor(FragmentType->PrimaryEditorType); if(LocatorEditor.IsValid()) { FText Text = LocatorEditor->GetDisplayText(&InFragment); if(FragmentIndex != 0) { StringBuilder.Append(TEXT(".")); } StringBuilder.Append(Text.ToString()); return true; } } return false; });
558 Если (StringBuilder.Len() > 0)
560   Вызывает StringBuilder.Append(TEXT("."))
563 Выбор ветви — switch(LocatorBinding->Type)
565   Ветка FAnimNextUniversalObjectLocatorBindingType::Property
566     Если (FProperty* Property = LocatorBinding->Property.Get())
568       Вызывает Property->GetFName().AppendString(StringBuilder)
570     Иначе
570       Если (!LocatorBinding->Property.IsPathToFieldEmpty())
572         Вызывает StringBuilder.Append(TEXT("???"))
574       Иначе
576         Вызывает StringBuilder.Append(TEXT("None"))
578     Выходит из ближайшего цикла или switch — break;
579   Ветка FAnimNextUniversalObjectLocatorBindingType::Function
580   Ветка FAnimNextUniversalObjectLocatorBindingType::HoistedFunction
581     Если (UFunction* Function = LocatorBinding->Function.Get())
583       Вызывает Function->GetFName().AppendString(StringBuilder)
585     Иначе
585       Если (!LocatorBinding->Function.IsNull())
587         Вызывает StringBuilder.Append(TEXT("???"))
589       Иначе
591         Вызывает StringBuilder.Append(TEXT("None"))
593     Выходит из ближайшего цикла или switch — break;
596 Объявляет — FTextBuilder TextBuilder;
597 Если (bSuccess)
599   Вызывает TextBuilder.AppendLine(FText::FromStringView(StringBuilder))
602 Объявляет — TStringBuilder<256> ScopeStringBuilder;
603 Вызывает LocatorBinding->Locator.ToString(ScopeStringBuilder)
604 Вызывает TextBuilder.AppendLine(FText::Format(LOCTEXT("ParameterUOLTooltipFormat", "UOL: {0}"), FText::FromStringView(ScopeStringBuilder)))
606 Объявляет — FText ValidationError;
607 Если (!Validate(InBindingData, ValidationError))
609   Вызывает TextBuilder.AppendLine(FText::Format(LOCTEXT("ValidationErrorFormat", "Error: {0}"), ValidationError))
612 Возвращает TextBuilder.ToText()
```

<a id="sym-342809"></a>

## UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::GetTooltipText::__anon41dad4f20b02

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/UniversalObjectLocatorBindingType.cpp, строка 539 · function

```
UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::GetTooltipText::__anon41dad4f20b02(int32 FragmentIndex, int32 NumFragments, const FUniversalObjectLocatorFragment& InFragment)
```

Лямбда AST · строки 539–556

```
538 Захват лямбды — [&UolEditorModule, &StringBuilder]
540 Если (const FFragmentType* FragmentType = InFragment.GetFragmentType())
542   Объявляет — TSharedPtr<ILocatorFragmentEditor> LocatorEditor = UolEditorModule.FindLocatorEditor(FragmentType->PrimaryEditorType);
543   Если (LocatorEditor.IsValid())
545     Объявляет — FText Text = LocatorEditor->GetDisplayText(&InFragment);
546     Если (FragmentIndex != 0)
548       Вызывает StringBuilder.Append(TEXT("."))
550     Вызывает StringBuilder.Append(Text.ToString())
551     Возвращает true
555 Возвращает false
```

<a id="sym-342810"></a>

## UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::Validate

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/UniversalObjectLocatorBindingType.cpp, строка 615 · function

```
bool UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::Validate(TConstStructView<FAnimNextVariableBindingData> InBindingData,FText & OutError) const
```

AST · строки 615–658

```
617 Объявляет — const FAnimNextUniversalObjectLocatorBindingData& LocatorBinding = InBindingData.Get<FAnimNextUniversalObjectLocatorBindingData>();
618 Если (LocatorBinding.Locator.IsEmpty())
620   Возвращает true
623 Выбор ветви — switch(LocatorBinding.Type)
625   Ветка FAnimNextUniversalObjectLocatorBindingType::UOL
626     Возвращает true
627   Ветка FAnimNextUniversalObjectLocatorBindingType::Property
629     Если (LocatorBinding.Property.Get() == nullptr)
631       Записывает в OutError значение FText::Format(LOCTEXT("PropertyBindingError", "Property binding '{0}' could not be found"), FText::FromString(LocatorBinding.Property.ToString()))
632       Возвращает false
634     Возвращает true
636   Ветка FAnimNextUniversalObjectLocatorBindingType::Function
638     Если (LocatorBinding.Function.Get() == nullptr)
640       Записывает в OutError значение FText::Format(LOCTEXT("FunctionBindingError", "Function '{0}' could not be found"), FText::FromString(LocatorBinding.Function.ToString()))
641       Возвращает false
643     Возвращает true
645   Ветка FAnimNextUniversalObjectLocatorBindingType::HoistedFunction
647     Если (LocatorBinding.Function.Get() == nullptr)
649       Записывает в OutError значение FText::Format(LOCTEXT("HoistedFunctionBindingError", "Function '{0}' could not be found"), FText::FromString(LocatorBinding.Function.ToString()))
650       Возвращает false
652     Возвращает true
654   Ветка default
655     Вызывает checkNoEntry()
656     Возвращает false
```

<a id="sym-342811"></a>

## UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::BuildBindingGraphFragment

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/UniversalObjectLocatorBindingType.cpp, строка 660 · function

```
void UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::BuildBindingGraphFragment(const FRigVMCompileSettings & InSettings,const FBindingGraphFragmentArgs & InArgs,URigVMPin * & OutExecTail,FVector2D & OutLocation) const
```

AST · строки 660–976

```
662 Если ( InArgs.Event != FRigUnit_AnimNextExecuteBindings_GT::StaticStruct() && InArgs.Event != FRigUnit_AnimNextExecuteBindings_WT::StaticStruct())
665   Завершает вызов без значения
668 Объявляет — URigVMPin* ExecTail = InArgs.ExecTail;
670 Операция — struct FBindingData { URigVMNode* GetterNode = nullptr; TArray<const FBindingGraphInput*> Inputs; }
677 Объявляет — TMap<FUniversalObjectLocator, FBindingData> LocatorDataMap;
678 Перебор — for(const FBindingGraphInput& Input : InArgs.Inputs)
680   Объявляет — const FAnimNextUniversalObjectLocatorBindingData& LocatorBinding = Input.BindingData.Get<FAnimNextUniversalObjectLocatorBindingData>();
683   Если (LocatorBinding.IsThreadSafe() == InArgs.bThreadSafe)
685     Объявляет — FBindingData& BindingData = LocatorDataMap.FindOrAdd(LocatorBinding.Locator);
686     Вызывает BindingData.Inputs.Add(&Input)
691 Объявляет — float YOffset = 100.0f;
692 Перебор — for(const TPair<FUniversalObjectLocator, FBindingData>& LocatorDataPair : LocatorDataMap)
694   Объявляет — URigVMNode* ResolverNode = InArgs.Controller->AddUnitNode(FRigUnit_ResolveUniversalObjectLocator::StaticStruct(), FRigVMStruct::ExecuteName, FVector2D(0.0f, YOffset), TEXT(""), false);
695   Если (ResolverNode == nullptr)
697     Вызывает InSettings.ReportError(TEXT("Could not spawn UOL resolver function"))
698     Переходит к следующей итерации — continue;
700   Объявляет — URigVMPin* LocatorPin = ResolverNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_ResolveUniversalObjectLocator, Locator));
701   Если (LocatorPin == nullptr)
703     Вызывает InSettings.ReportError(TEXT("Could find Locator pin"))
704     Переходит к следующей итерации — continue;
706   Объявляет — FString DefaultLocatorValue;
707   Вызывает FUniversalObjectLocator::StaticStruct()->ExportText(DefaultLocatorValue, &LocatorDataPair.Key, nullptr, nullptr, PPF_None, nullptr)
708   Объявляет — bool bLocatorPinDefaultValueSet = InArgs.Controller->SetPinDefaultValue(LocatorPin, DefaultLocatorValue, true, false, false);
709   Если (!bLocatorPinDefaultValueSet)
711     Вызывает InSettings.ReportError(TEXT("Could not set Locator pin's default value"))
712     Переходит к следующей итерации — continue;
714   Объявляет — URigVMPin* ResolvedObjectPin = ResolverNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_ResolveUniversalObjectLocator, Object));
715   Если (ResolvedObjectPin == nullptr)
717     Вызывает InSettings.ReportError(TEXT("Could not find UOL resolver object pin"))
718     Переходит к следующей итерации — continue;
722   Объявляет — float AccumulatedYOffset = 0.0f;
723   Перебор — for(const FBindingGraphInput* Input : LocatorDataPair.Value.Inputs)
725     Объявляет — FText ValidationError;
726     Если (!Validate(Input->BindingData, ValidationError))
728       Объявляет — FText ValidationErrorReport = FText::Format(LOCTEXT("ValidationErrorReport", "Variable '{0}': {1}"), FText::FromName(Input->VariableName), ValidationError);
729       Вызывает InSettings.ReportError(ValidationErrorReport.ToString())
730       Переходит к следующей итерации — continue;
733     Объявляет — const FAnimNextUniversalObjectLocatorBindingData& LocatorBinding = Input->BindingData.Get<FAnimNextUniversalObjectLocatorBindingData>();
734     Объявляет — URigVMTemplateNode* GetterNode = nullptr;
735     Выбор ветви — switch(LocatorBinding.Type)
737       Ветка FAnimNextUniversalObjectLocatorBindingType::UOL
738         Выходит из ближайшего цикла или switch — break;
739       Ветка FAnimNextUniversalObjectLocatorBindingType::Property
741         Если (LocatorBinding.Property.Get() == nullptr)
743           Вызывает InSettings.ReportErrorf(TEXT("Property binding '%s' for variable '%s' could not be found"), *LocatorBinding.Property.ToString(), *Input->VariableName.ToString())
744           Переходит к следующей итерации — continue;
747         Записывает в GetterNode значение InArgs.Controller->AddTemplateNode(FRigVMDispatch_GetObjectProperty().GetTemplateNotation(), FVector2D(200.0f, YOffset + AccumulatedYOffset), TEXT(""), false)
748         Если (GetterNode == nullptr)
750           Вызывает InSettings.ReportError(TEXT("Could not spawn Get Object Property node"))
751           Переходит к следующей итерации — continue;
753         Объявляет — URigVMPin* PropertyPin = GetterNode->FindPin(FRigVMDispatch_GetObjectProperty::PropertyName.ToString());
754         Если (PropertyPin == nullptr)
756           Вызывает InSettings.ReportError(TEXT("Could not find Property pin"))
757           Переходит к следующей итерации — continue;
760         Объявляет — FString DefaultPathValue;
761         Объявляет — FAnimNextFieldPath AnimNextFieldPath;
762         Записывает в AnimNextFieldPath.FieldPath значение LocatorBinding.Property
763         Вызывает FAnimNextFieldPath::StaticStruct()->ExportText(DefaultPathValue, &AnimNextFieldPath, nullptr, nullptr, PPF_None, nullptr)
764         Объявляет — bool bPropertyDefaultValueSet = InArgs.Controller->SetPinDefaultValue(PropertyPin, DefaultPathValue, true, false, false);
765         Если (!bPropertyDefaultValueSet)
767           Вызывает InSettings.ReportError(TEXT("Could not set Property pin's default value"))
768           Переходит к следующей итерации — continue;
771         Объявляет — URigVMPin* ValuePin = GetterNode->FindPin(FRigVMDispatch_GetObjectProperty::ValueName.ToString());
772         Если (ValuePin == nullptr)
774           Вызывает InSettings.ReportError(TEXT("Could not find Value pin"))
775           Переходит к следующей итерации — continue;
778         Если (!InArgs.Controller->ResolveWildCardPin(ValuePin->GetPinPath(), FRigVMRegistry::Get().GetTypeIndex(*Input->CPPType, Input->CPPTypeObject), false))
780           Вызывает InSettings.ReportError(TEXT("Could not resolve wildcard pin to function's return type"))
781           Переходит к следующей итерации — continue;
784         Выходит из ближайшего цикла или switch — break;
786       Ветка FAnimNextUniversalObjectLocatorBindingType::Function
788         Объявляет — UFunction* Function = LocatorBinding.Function.Get();
789         Если (Function == nullptr)
791           Вызывает InSettings.ReportErrorf(TEXT("Could not resolve function call %s"), *LocatorBinding.Function.ToString())
792           Переходит к следующей итерации — continue;
796         Объявляет — FName Notation;
797         Если (Function->HasAllFunctionFlags(FUNC_Native))
799           Записывает в Notation значение FRigVMDispatch_CallObjectAccessorFunctionNative().GetTemplateNotation()
801         Иначе
803           Записывает в Notation значение FRigVMDispatch_CallObjectAccessorFunctionScript().GetTemplateNotation()
806         Записывает в GetterNode значение InArgs.Controller->AddTemplateNode(Notation, FVector2D(200.0f, YOffset + AccumulatedYOffset), TEXT(""), false)
807         Если (GetterNode == nullptr)
809           Вызывает InSettings.ReportError(TEXT("Could not spawn Call Object Accessor Function node"))
810           Переходит к следующей итерации — continue;
812         Объявляет — URigVMPin* FunctionPin = GetterNode->FindPin(FRigVMDispatch_CallObjectAccessorFunctionBase::FunctionName.ToString());
813         Если (FunctionPin == nullptr)
815           Вызывает InSettings.ReportError(TEXT("Could not find Function pin"))
816           Переходит к следующей итерации — continue;
818         Объявляет — FString DefaultPtrValue;
819         Объявляет — FAnimNextSoftFunctionPtr AnimNextSoftFunctionPtr;
820         Записывает в AnimNextSoftFunctionPtr.SoftObjectPtr значение LocatorBinding.Function
821         Вызывает FAnimNextSoftFunctionPtr::StaticStruct()->ExportText(DefaultPtrValue, &AnimNextSoftFunctionPtr, nullptr, nullptr, PPF_None, nullptr)
822         Объявляет — bool bFunctionDefaultValueSet = InArgs.Controller->SetPinDefaultValue(FunctionPin, DefaultPtrValue, true, false, false);
823         Если (!bFunctionDefaultValueSet)
825           Вызывает InSettings.ReportError(TEXT("Could not set Function pin's default value"))
826           Переходит к следующей итерации — continue;
829         Объявляет — URigVMPin* ValuePin = GetterNode->FindPin(FRigVMDispatch_CallObjectAccessorFunctionBase::ValueName.ToString());
830         Если (ValuePin == nullptr)
832           Вызывает InSettings.ReportError(TEXT("Could not find Value pin"))
833           Переходит к следующей итерации — continue;
836         Если (!InArgs.Controller->ResolveWildCardPin(ValuePin->GetPinPath(), FRigVMRegistry::Get().GetTypeIndex(*Input->CPPType, Input->CPPTypeObject), false))
838           Вызывает InSettings.ReportError(TEXT("Could not resolve wildcard pin to function's return type"))
839           Переходит к следующей итерации — continue;
842         Выходит из ближайшего цикла или switch — break;
844       Ветка FAnimNextUniversalObjectLocatorBindingType::HoistedFunction
846         Объявляет — UFunction* Function = LocatorBinding.Function.Get();
847         Если (Function == nullptr)
849           Вызывает InSettings.ReportErrorf(TEXT("Could not resolve hoisted function call %s"), *LocatorBinding.Function.ToString())
850           Переходит к следующей итерации — continue;
854         Объявляет — FName Notation;
855         Если (Function->HasAllFunctionFlags(FUNC_Native))
857           Записывает в Notation значение FRigVMDispatch_CallHoistedAccessorFunctionNative().GetTemplateNotation()
859         Иначе
861           Записывает в Notation значение FRigVMDispatch_CallHoistedAccessorFunctionScript().GetTemplateNotation()
864         Записывает в GetterNode значение InArgs.Controller->AddTemplateNode(Notation, FVector2D(200.0f, YOffset + AccumulatedYOffset), TEXT(""), false)
865         Если (GetterNode == nullptr)
867           Вызывает InSettings.ReportError(TEXT("Could not spawn Call Hoisted Accessor Function node"))
868           Переходит к следующей итерации — continue;
870         Объявляет — URigVMPin* FunctionPin = GetterNode->FindPin(FRigVMDispatch_CallHoistedAccessorFunctionBase::FunctionName.ToString());
871         Если (FunctionPin == nullptr)
873           Вызывает InSettings.ReportError(TEXT("Could not find Function pin"))
874           Переходит к следующей итерации — continue;
876         Объявляет — FString DefaultValue;
877         Объявляет — FAnimNextSoftFunctionPtr AnimNextSoftFunctionPtr;
878         Записывает в AnimNextSoftFunctionPtr.SoftObjectPtr значение LocatorBinding.Function
879         Вызывает FAnimNextSoftFunctionPtr::StaticStruct()->ExportText(DefaultValue, &AnimNextSoftFunctionPtr, nullptr, nullptr, PPF_None, nullptr)
880         Объявляет — bool bFunctionDefaultValueSet = InArgs.Controller->SetPinDefaultValue(FunctionPin, DefaultValue, true, false, false);
881         Если (!bFunctionDefaultValueSet)
883           Вызывает InSettings.ReportError(TEXT("Could not set Function pin's default value"))
884           Переходит к следующей итерации — continue;
887         Объявляет — URigVMPin* ValuePin = GetterNode->FindPin(FRigVMDispatch_CallHoistedAccessorFunctionBase::ValueName.ToString());
888         Если (ValuePin == nullptr)
890           Вызывает InSettings.ReportError(TEXT("Could not find Value pin"))
891           Переходит к следующей итерации — continue;
894         Если (!InArgs.Controller->ResolveWildCardPin(ValuePin->GetPinPath(), FRigVMRegistry::Get().GetTypeIndex(*Input->CPPType, Input->CPPTypeObject), false))
896           Вызывает InSettings.ReportError(TEXT("Could not resolve wildcard pin to function's return type"))
897           Переходит к следующей итерации — continue;
900         Выходит из ближайшего цикла или switch — break;
902       Ветка default
903         Вызывает checkNoEntry()
904         Выходит из ближайшего цикла или switch — break;
907     Объявляет — URigVMPin* OutputValuePin = nullptr;
908     Если (LocatorBinding.Type != FAnimNextUniversalObjectLocatorBindingType::UOL)
910       Вызывает check(GetterNode)
911       Объявляет — URigVMPin* ObjectPin = GetterNode->FindPin(FRigVMDispatch_GetObjectProperty::ObjectName.ToString());
912       Если (ObjectPin == nullptr)
914         Вызывает InSettings.ReportError(TEXT("Could not find object input pin"))
915         Переходит к следующей итерации — continue;
917       Объявляет — bool bObjectPinLinked = InArgs.Controller->AddLink(ResolvedObjectPin, ObjectPin, false);
918       Если (!bObjectPinLinked)
920         Вызывает InSettings.ReportError(TEXT("Could not link object pins"))
921         Переходит к следующей итерации — continue;
923       Записывает в OutputValuePin значение GetterNode->FindPin(FRigVMDispatch_GetObjectProperty::ValueName.ToString())
924       Если (OutputValuePin == nullptr)
926         Вызывает InSettings.ReportError(TEXT("Could find output value pin"))
927         Переходит к следующей итерации — continue;
930     Иначе
932       Записывает в OutputValuePin значение ResolvedObjectPin
934     Вызывает check(OutputValuePin)
936     Объявляет — URigVMVariableNode* VariableSetNode = InArgs.Controller->AddVariableNode(Input->VariableName, Input->CPPType, Input->CPPTypeObject, false, TEXT(""), FVector2D(400.0f, YOffset + AccumulatedYOffset), TEXT(""), false);
937     Если (VariableSetNode == nullptr)
939       Вызывает InSettings.ReportError(TEXT("Could not spawn Variable Set node"))
940       Переходит к следующей итерации — continue;
942     Объявляет — URigVMPin* VariableExecPin = VariableSetNode->FindPin(FRigVMStruct::ExecuteContextName.ToString());
943     Если (VariableExecPin == nullptr)
945       Вызывает InSettings.ReportError(TEXT("Could not find Variable Set Execute pin"))
946       Переходит к следующей итерации — continue;
948     Объявляет — bool bExecPinLinked = InArgs.Controller->AddLink(ExecTail, VariableExecPin, false);
949     Если (!bExecPinLinked)
951       Вызывает InSettings.ReportError(TEXT("Could not link Variable Set Execute pin"))
952       Переходит к следующей итерации — continue;
954     Записывает в ExecTail значение VariableExecPin
955     Объявляет — URigVMPin* VariableInputPin = VariableSetNode->GetValuePin();
956     Если (VariableInputPin == nullptr)
958       Вызывает InSettings.ReportError(TEXT("Could not find Variable Set Value pin"))
959       Переходит к следующей итерации — continue;
961     Объявляет — bool bValuePinLinked = InArgs.Controller->AddLink(OutputValuePin, VariableInputPin, false, ERigVMPinDirection::Invalid, /*bCreateCastNode*/true);
962     Если (!bValuePinLinked)
964       Вызывает InSettings.ReportError(TEXT("Could not link Variable Set Value pin"))
965       Переходит к следующей итерации — continue;
968     Обновляет AccumulatedYOffset операцией += с 100.0f
971   Обновляет YOffset операцией += с AccumulatedYOffset
974 Записывает в OutExecTail значение ExecTail
975 Записывает в OutLocation значение FVector2D(0.0f, YOffset)
```

<a id="sym-342812"></a>

## UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::GetClass

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/UniversalObjectLocatorBindingType.cpp, строка 978 · function

```
const UClass * UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::GetClass(TConstStructView<FAnimNextVariableBindingData> InBindingData)
```

AST · строки 978–1003

```
980 Объявляет — using namespace UE::UniversalObjectLocator;
982 Объявляет — const FAnimNextUniversalObjectLocatorBindingData* LocatorBinding = InBindingData.GetPtr<FAnimNextUniversalObjectLocatorBindingData>();
983 Если (LocatorBinding == nullptr)
985   Возвращает nullptr
988 Объявляет — IUniversalObjectLocatorEditorModule& UolEditorModule = FModuleManager::LoadModuleChecked<IUniversalObjectLocatorEditorModule>("UniversalObjectLocatorEditor");
989 Объявляет — const FFragmentType* FragmentType = LocatorBinding->Locator.GetLastFragmentType();
990 Если (FragmentType == nullptr)
992   Возвращает nullptr
995 Объявляет — TSharedPtr<ILocatorFragmentEditor> LocatorEditor = UolEditorModule.FindLocatorEditor(FragmentType->PrimaryEditorType);
996 Если (!LocatorEditor.IsValid())
998   Возвращает nullptr
1001 Объявляет — UObject* Context = UUAFComponent::StaticClass()->GetDefaultObject();
1002 Возвращает LocatorEditor->ResolveClass(*LocatorBinding->Locator.GetLastFragment(), Context)
```

<a id="sym-342813"></a>

## UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/UniversalObjectLocatorBindingType.h, строка 21 · prototype

```
TSharedRef<SWidget> UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::CreateEditWidget(const TSharedRef<IPropertyHandle> & InPropertyHandle,const FAnimNextParamType & InType) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342785)

Комментарий исходника

```
IVariableBindingType interface
```

<a id="sym-342814"></a>

## UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::GetDisplayText

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/UniversalObjectLocatorBindingType.h, строка 22 · prototype

```
FText UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::GetDisplayText(TConstStructView<FAnimNextVariableBindingData> InBindingData) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342806)

<a id="sym-342815"></a>

## UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::GetTooltipText

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/UniversalObjectLocatorBindingType.h, строка 23 · prototype

```
FText UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::GetTooltipText(TConstStructView<FAnimNextVariableBindingData> InBindingData) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342808)

<a id="sym-342816"></a>

## UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::Validate

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/UniversalObjectLocatorBindingType.h, строка 24 · prototype

```
bool UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::Validate(TConstStructView<FAnimNextVariableBindingData> InBindingData,FText & OutError) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342810)

<a id="sym-342817"></a>

## UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::BuildBindingGraphFragment

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/UniversalObjectLocatorBindingType.h, строка 25 · prototype

```
void UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::BuildBindingGraphFragment(const FRigVMCompileSettings & InSettings,const FBindingGraphFragmentArgs & InArgs,URigVMPin * & OutExecTail,FVector2D & OutLocation) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342811)

<a id="sym-342818"></a>

## UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::GetClass

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Private/Variables/UniversalObjectLocatorBindingType.h, строка 27 · prototype

```
const UClass * UE::UAF::UncookedOnly::FUniversalObjectLocatorBindingType::GetClass(TConstStructView<FAnimNextVariableBindingData> InBindingData)
```

[Разбор связанной реализации](symbols-0343.md#sym-342812)

<a id="sym-342819"></a>

## FAnimNextExportData::FAnimNextExportData

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/AnimNextExports.h, строка 35 · prototype

```
FAnimNextExportData::FAnimNextExportData()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-342820"></a>

## FAnimNextExport::FAnimNextExport

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/AnimNextExports.h, строка 43 · prototype

```
FAnimNextExport::FAnimNextExport()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-342821"></a>

## FAnimNextExport::operator ==

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/AnimNextExports.h, строка 51 · function

```
bool FAnimNextExport::operator ==(const FAnimNextExport & Other) const
```

AST · строки 51–56

```
53 Объявляет — const UScriptStruct* ThisDataType = Data.GetScriptStruct();
54 Объявляет — const UScriptStruct* OtherDataType = Other.Data.GetScriptStruct();
55 Возвращает Identifier == Other.Identifier && ThisDataType == OtherDataType && (ThisDataType == nullptr || ThisDataType->CompareScriptStruct(Data.GetMemory(), Other.Data.GetMemory(), 0))
```

<a id="sym-342822"></a>

## GetTypeHash

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/AnimNextExports.h, строка 58 · function

```
uint32 GetTypeHash(const FAnimNextExport & Entry)
```

AST · строки 58–61

```
60 Возвращает Entry.Data.IsValid() ? HashCombine(GetTypeHash(Entry.Identifier), GetTypeHash(Entry.Data.GetScriptStruct())) : GetTypeHash(Entry.Identifier)
```

<a id="sym-342823"></a>

## FAnimNextExport::MakeExport

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/AnimNextExports.h, строка 64 · function

```
FAnimNextExport FAnimNextExport::MakeExport(const FName & InIdentifier,TArgs &&...InArgs)
```

AST · строки 64–71

```
66 Объявляет — FAnimNextExport Export;
67 Записывает в Export.Identifier значение InIdentifier
68 Вызывает Export.Data.InitializeAs<ItemDataType>(Forward<TArgs>(InArgs)...)
70 Возвращает Export
```

<a id="sym-342824"></a>

## FAnimNextVariableReferenceData::FAnimNextVariableReferenceData

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/AnimNextExports.h, строка 79 · prototype

```
FAnimNextVariableReferenceData::FAnimNextVariableReferenceData()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-342825"></a>

## FAnimNextVariableReferenceData::FAnimNextVariableReferenceData

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/AnimNextExports.h, строка 80 · function

```
FAnimNextVariableReferenceData::FAnimNextVariableReferenceData(const FName & InGraphName,FStringView InNodePath,FStringView InPinPath,EAnimNextExportedVariableFlags InFlags)
```

AST · строки 80–80

```
80 Инициализирует — : GraphName(InGraphName), NodePath(InNodePath), PinPath(InPinPath), Flags(static_cast<uint32>(InFlags))
80 Пустое тело функции.
```

<a id="sym-342826"></a>

## FAnimNextVariableDeclarationData::FAnimNextVariableDeclarationData

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/AnimNextExports.h, строка 100 · prototype

```
FAnimNextVariableDeclarationData::FAnimNextVariableDeclarationData()
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-342827"></a>

## FAnimNextVariableDeclarationData::FAnimNextVariableDeclarationData

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/AnimNextExports.h, строка 101 · function

```
FAnimNextVariableDeclarationData::FAnimNextVariableDeclarationData(const FAnimNextParamType & InType,const FGuid & InGuid,const EAnimNextExportedVariableFlags & InFlags)
```

AST · строки 101–101

```
101 Инициализирует — : Type(InType), Guid(InGuid), Flags(static_cast<uint32>(InFlags))
101 Пустое тело функции.
```

<a id="sym-342828"></a>

## FAnimNextManifestNodeData::FAnimNextManifestNodeData

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/AnimNextExports.h, строка 118 · prototype

```
FAnimNextManifestNodeData::FAnimNextManifestNodeData()
```

Явное объявление · строки 118–118

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-342829"></a>

## FAnimNextManifestNodeData::FAnimNextManifestNodeData

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/AnimNextExports.h, строка 120 · function

```
FAnimNextManifestNodeData::FAnimNextManifestNodeData(const TObjectPtr<URigVMGraph> & InModelGraph,const FString & InNodeName,const FString & InNodeCategory,const FString & InMenuDesc,const FString & InToolTip)
```

AST · строки 120–126

```
121 Инициализирует — : ModelGraph(FSoftObjectPath::ConstructFromObject(InModelGraph)) , NodeName(InNodeName) , NodeCategory(InNodeCategory) , MenuDesc(InMenuDesc) , ToolTip(InToolTip)
126 Пустое тело функции.
```

<a id="sym-342830"></a>

## FAnimNextManifestNodeData::operator ==

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/AnimNextExports.h, строка 128 · function

```
bool FAnimNextManifestNodeData::operator ==(const FAnimNextManifestNodeData & Other) const
```

AST · строки 128–131

```
130 Возвращает ModelGraph == Other.ModelGraph && NodeName == Other.NodeName
```

<a id="sym-342831"></a>

## FAnimNextAssetRegistryExports::FAnimNextAssetRegistryExports

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/AnimNextExports.h, строка 154 · prototype

```
FAnimNextAssetRegistryExports::FAnimNextAssetRegistryExports()
```

Явное объявление · строки 154–154

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-342832"></a>

## FAnimNextAssetRegistryExports::ForEachExportOfType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/AnimNextExports.h, строка 160 · function

```
void FAnimNextAssetRegistryExports::ForEachExportOfType(TFunctionRef<bool (const FName &,const ExportType &)> FunctionRef)
```

AST · строки 160–175

```
162 Перебор — for (const FAnimNextExport& Export : Exports)
164   Если (Export.Data.IsValid())
166     Если (Export.Data.GetScriptStruct() && Export.Data.GetScriptStruct()->IsChildOf(ExportType::StaticStruct()))
168       Если (!FunctionRef(Export.Identifier, Export.Data.Get<ExportType>()))
170         Завершает вызов без значения
```

<a id="sym-342833"></a>

## FAnimNextAssetRegistryExports::ForEachExportOfType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/AnimNextExports.h, строка 178 · function

```
void FAnimNextAssetRegistryExports::ForEachExportOfType(TFunctionRef<bool (const FName &,ExportType &)> FunctionRef)
```

AST · строки 178–193

```
180 Перебор — for (const FAnimNextExport& Export : Exports)
182   Если (Export.Data.IsValid())
184     Если (Export.Data.GetScriptStruct() && Export.Data.GetScriptStruct()->IsChildOf(ExportType::StaticStruct()))
186       Если (!FunctionRef(Export.Identifier, Export.Data.Get<ExportType>()))
188         Завершает вызов без значения
```

<a id="sym-342834"></a>

## UE::UAF::UncookedOnly::IAnimNextUncookedOnlyModule::RegisterVariableBindingType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/IAnimNextUncookedOnlyModule.h, строка 28 · prototype

```
void UE::UAF::UncookedOnly::IAnimNextUncookedOnlyModule::RegisterVariableBindingType(FName InStructName,TSharedPtr<IVariableBindingType> InType)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-342835"></a>

## UE::UAF::UncookedOnly::IAnimNextUncookedOnlyModule::UnregisterVariableBindingType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/IAnimNextUncookedOnlyModule.h, строка 32 · prototype

```
void UE::UAF::UncookedOnly::IAnimNextUncookedOnlyModule::UnregisterVariableBindingType(FName InStructName)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-342836"></a>

## UE::UAF::UncookedOnly::IAnimNextUncookedOnlyModule::FindVariableBindingType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/IAnimNextUncookedOnlyModule.h, строка 36 · prototype

```
TSharedPtr<IVariableBindingType> UE::UAF::UncookedOnly::IAnimNextUncookedOnlyModule::FindVariableBindingType(const UScriptStruct * InInstanceIdStruct) const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-342837"></a>

## UE::UAF::UncookedOnly::IAnimNextUncookedOnlyModule::GetVariableGuidByName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/IAnimNextUncookedOnlyModule.h, строка 42 · prototype

```
FGuid UE::UAF::UncookedOnly::IAnimNextUncookedOnlyModule::GetVariableGuidByName(const FName InName,const UObject * InObject) const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-342838"></a>

## UE::UAF::UncookedOnly::IAnimNextUncookedOnlyModule::GetVariableNameByGuid

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/IAnimNextUncookedOnlyModule.h, строка 47 · prototype

```
FName UE::UAF::UncookedOnly::IAnimNextUncookedOnlyModule::GetVariableNameByGuid(const FGuid InGuid,const UObject * InObject) const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-342839"></a>

## UE::UAF::UncookedOnly::IAnimNextUncookedOnlyModule::GetExternalVariablesForAsset

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/IAnimNextUncookedOnlyModule.h, строка 52 · prototype

```
void UE::UAF::UncookedOnly::IAnimNextUncookedOnlyModule::GetExternalVariablesForAsset(const UUAFRigVMAsset * InAsset,TArray<FRigVMExternalVariable> & OutVariables) const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-342840"></a>

## UE::UAF::UncookedOnly::IAnimNextUncookedOnlyModule::DoesAssetVariablesRequireCompilation

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/IAnimNextUncookedOnlyModule.h, строка 56 · prototype

```
bool UE::UAF::UncookedOnly::IAnimNextUncookedOnlyModule::DoesAssetVariablesRequireCompilation(const UUAFRigVMAsset * InAsset) const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-342841"></a>

## UE::UAF::UncookedOnly::IAnimNextUncookedOnlyModule::Get

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/IAnimNextUncookedOnlyModule.h, строка 59 · function

```
IAnimNextUncookedOnlyModule & UE::UAF::UncookedOnly::IAnimNextUncookedOnlyModule::Get()
```

Границы Ctags · строки 59–59

```
59 Возвращает FModuleManager::Get().LoadModuleChecked<IAnimNextUncookedOnlyModule>("UAFUncookedOnly")
```

<a id="sym-342842"></a>

## UE::UAF::UncookedOnly::Compilation::RequestAssetCompilation

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/UAFCompilationScope.h, строка 18 · prototype

```
void UE::UAF::UncookedOnly::Compilation::RequestAssetCompilation(UUAFRigVMAsset * InAsset)
```

[Разбор связанной реализации](symbols-0343.md#sym-342654)

Комментарий исходника

```
Request to synchronously compile the asset
```

<a id="sym-342843"></a>

## UE::UAF::UncookedOnly::Compilation::RequestAssetCompilation

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/UAFCompilationScope.h, строка 20 · prototype

```
void UE::UAF::UncookedOnly::Compilation::RequestAssetCompilation(TConstArrayView<UUAFRigVMAsset * > InAssets)
```

[Разбор связанной реализации](symbols-0343.md#sym-342655)

Комментарий исходника

```
Request to synchronously compile a set of assets
```

<a id="sym-342844"></a>

## UE::UAF::UncookedOnly::FCompilationScope::FCompilationScope

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/UAFCompilationScope.h, строка 29 · prototype

```
UE::UAF::UncookedOnly::FCompilationScope::FCompilationScope(const FText & InJobName)
```

[Разбор связанной реализации](symbols-0343.md#sym-342656)

Комментарий исходника

```
Standalone scope with no immediate related assets
```

<a id="sym-342845"></a>

## UE::UAF::UncookedOnly::FCompilationScope::FCompilationScope

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/UAFCompilationScope.h, строка 32 · prototype

```
UE::UAF::UncookedOnly::FCompilationScope::FCompilationScope(UUAFRigVMAsset * InAsset)
```

[Разбор связанной реализации](symbols-0343.md#sym-342657)

Комментарий исходника

```
Scope with a single asset which the caller will compile
```

<a id="sym-342846"></a>

## UE::UAF::UncookedOnly::FCompilationScope::FCompilationScope

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/UAFCompilationScope.h, строка 35 · prototype

```
UE::UAF::UncookedOnly::FCompilationScope::FCompilationScope(TConstArrayView<UUAFRigVMAsset * > InAssets)
```

[Разбор связанной реализации](symbols-0343.md#sym-342658)

Комментарий исходника

```
Scope with a set of assets which the caller will compile
```

<a id="sym-342847"></a>

## UE::UAF::UncookedOnly::FCompilationScope::FCompilationScope

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/UAFCompilationScope.h, строка 38 · prototype

```
UE::UAF::UncookedOnly::FCompilationScope::FCompilationScope(const FText & InJobName,TConstArrayView<UUAFRigVMAsset * > InAssets)
```

[Разбор связанной реализации](symbols-0343.md#sym-342660)

Комментарий исходника

```
Scope with a explicit name and set of assets which the caller will compile
```

<a id="sym-342848"></a>

## UE::UAF::UncookedOnly::FCompilationScope::FCompilationScope

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/UAFCompilationScope.h, строка 41 · prototype

```
UE::UAF::UncookedOnly::FCompilationScope::FCompilationScope(const FText & InJobName,UUAFRigVMAsset * InAsset)
```

[Разбор связанной реализации](symbols-0343.md#sym-342659)

Комментарий исходника

```
Scope with explicit name and a single asset which the caller will compile
```

<a id="sym-342849"></a>

## UE::UAF::UncookedOnly::FCompilationScope::~FCompilationScope

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/UAFCompilationScope.h, строка 43 · prototype

```
UE::UAF::UncookedOnly::FCompilationScope::~FCompilationScope()
```

[Разбор связанной реализации](symbols-0343.md#sym-342661)

<a id="sym-342850"></a>

## UE::UAF::UncookedOnly::FCompilationScope::GetLogForObject

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/UAFCompilationScope.h, строка 46 · prototype

```
FCompilerResultsLog & UE::UAF::UncookedOnly::FCompilationScope::GetLogForObject(const UObject * InObject)
```

[Разбор связанной реализации](symbols-0343.md#sym-342663)

Комментарий исходника

```
Returns a CompilerResultsLog instance specifically for the provided UObject
```

<a id="sym-342851"></a>

## UE::UAF::UncookedOnly::FCompilationScope::ProcessAssets

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/UAFCompilationScope.h, строка 48 · prototype

```
void UE::UAF::UncookedOnly::FCompilationScope::ProcessAssets(const FText & InJobName,TConstArrayView<UUAFRigVMAsset *,int> InAssets)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 75](symbols-0343.md#sym-342658) · [строка 86](symbols-0343.md#sym-342660)

<a id="sym-342852"></a>

## FAnimNextProgrammaticVariable::GetType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/Variables/AnimNextProgrammaticVariable.h, строка 21 · prototype

```
UE_API FAnimNextParamType FAnimNextProgrammaticVariable::GetType() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342741)

Комментарий исходника

```
Get arg AnimNext param type
```

<a id="sym-342853"></a>

## FAnimNextProgrammaticVariable::SetType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/Variables/AnimNextProgrammaticVariable.h, строка 24 · prototype

```
UE_API bool FAnimNextProgrammaticVariable::SetType(const FAnimNextParamType & InType,bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342742)

Комментарий исходника

```
Set AnimNext param type, also sets propertybag to hold that type
```

<a id="sym-342854"></a>

## FAnimNextProgrammaticVariable::GetVariableName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/Variables/AnimNextProgrammaticVariable.h, строка 27 · prototype

```
UE_API FName FAnimNextProgrammaticVariable::GetVariableName() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342743)

Комментарий исходника

```
Get VM variable name
```

<a id="sym-342855"></a>

## FAnimNextProgrammaticVariable::SetVariableName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/Variables/AnimNextProgrammaticVariable.h, строка 30 · prototype

```
UE_API void FAnimNextProgrammaticVariable::SetVariableName(FName InName,bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342744)

Комментарий исходника

```
Set VM variable name
```

<a id="sym-342856"></a>

## FAnimNextProgrammaticVariable::SetDefaultValue

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/Variables/AnimNextProgrammaticVariable.h, строка 33 · prototype

```
UE_API bool FAnimNextProgrammaticVariable::SetDefaultValue(TConstArrayView<uint8> InValue,bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342745)

Комментарий исходника

```
Set variable default value in propertybag
```

<a id="sym-342857"></a>

## FAnimNextProgrammaticVariable::SetDefaultValueFromString

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/Variables/AnimNextProgrammaticVariable.h, строка 36 · prototype

```
UE_API bool FAnimNextProgrammaticVariable::SetDefaultValueFromString(const FString & InDefaultValue,bool bSetupUndoRedo=true)
```

[Разбор связанной реализации](symbols-0343.md#sym-342746)

Комментарий исходника

```
Set variable default value in propertybag via string
```

<a id="sym-342858"></a>

## FAnimNextProgrammaticVariable::GetPropertyBag

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/Variables/AnimNextProgrammaticVariable.h, строка 39 · prototype

```
UE_API const FInstancedPropertyBag & FAnimNextProgrammaticVariable::GetPropertyBag() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342747)

Комментарий исходника

```
Get inner propertybag storing values
```

<a id="sym-342859"></a>

## FAnimNextProgrammaticVariable::GetMutablePropertyBag

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/Variables/AnimNextProgrammaticVariable.h, строка 42 · prototype

```
UE_API FInstancedPropertyBag & FAnimNextProgrammaticVariable::GetMutablePropertyBag()
```

[Разбор связанной реализации](symbols-0343.md#sym-342748)

Комментарий исходника

```
Get inner propertybag storing values, mutable
```

<a id="sym-342860"></a>

## FAnimNextProgrammaticVariable::GetDefaultValue

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/Variables/AnimNextProgrammaticVariable.h, строка 45 · prototype

```
UE_API bool FAnimNextProgrammaticVariable::GetDefaultValue(const FProperty * & OutProperty,TConstArrayView<uint8> & OutValue) const
```

[Разбор связанной реализации](symbols-0343.md#sym-342749)

Комментарий исходника

```
Get default value via property
```

<a id="sym-342861"></a>

## FAnimNextProgrammaticVariable::GetValuePtr

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/Variables/AnimNextProgrammaticVariable.h, строка 48 · prototype

```
UE_API const uint8 * FAnimNextProgrammaticVariable::GetValuePtr() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342750)

Комментарий исходника

```
Access the memory for the internal value
```

<a id="sym-342862"></a>

## FAnimNextProgrammaticVariable::GetGuid

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/Variables/AnimNextProgrammaticVariable.h, строка 51 · prototype

```
UE_API FGuid FAnimNextProgrammaticVariable::GetGuid() const
```

[Разбор связанной реализации](symbols-0343.md#sym-342751)

Комментарий исходника

```
Returns deterministic GUID
```

<a id="sym-342863"></a>

## FAnimNextProgrammaticVariable::FromRigVMGraphFunctionArgument

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/Variables/AnimNextProgrammaticVariable.h, строка 66 · prototype

```
UE_API FAnimNextProgrammaticVariable FAnimNextProgrammaticVariable::FromRigVMGraphFunctionArgument(const FRigVMGraphFunctionArgument & RigVMGraphFunctionArgument)
```

[Разбор связанной реализации](symbols-0343.md#sym-342752)

Комментарий исходника

```
Construct a parameter type from the passed in FRigVMTemplateArgumentType.
```

<a id="sym-342864"></a>

## FAnimNextVariableBinding::FAnimNextVariableBinding

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/Variables/AnimNextVariableBinding.h, строка 15 · prototype

```
FAnimNextVariableBinding::FAnimNextVariableBinding()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-342865"></a>

## FAnimNextVariableBinding::IsValid

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/Variables/AnimNextVariableBinding.h, строка 18 · function

```
bool FAnimNextVariableBinding::IsValid() const
```

AST · строки 18–21

```
20 Возвращает BindingData.IsValid() && BindingData.Get<FAnimNextVariableBindingData>().IsValid()
```

<a id="sym-342866"></a>

## FAnimNextVariableBindingData::~FAnimNextVariableBindingData

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/Variables/AnimNextVariableBindingData.h, строка 14 · prototype

```
FAnimNextVariableBindingData::~FAnimNextVariableBindingData()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-342867"></a>

## FAnimNextVariableBindingData::IsValid

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/Variables/AnimNextVariableBindingData.h, строка 17 · function

```
bool FAnimNextVariableBindingData::IsValid() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 17–17

```
17 Возвращает false
```

<a id="sym-342868"></a>

## FAnimNextVariableBindingData::IsThreadSafe

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/Variables/AnimNextVariableBindingData.h, строка 20 · function

```
bool FAnimNextVariableBindingData::IsThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–20

```
20 Возвращает false
```

<a id="sym-342869"></a>

## IUAFRigVMVariableInterface::GetType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/Variables/IAnimNextRigVMVariableInterface.h, строка 27 · prototype

```
FAnimNextParamType IUAFRigVMVariableInterface::GetType() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-342870"></a>

## IUAFRigVMVariableInterface::SetType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/Variables/IAnimNextRigVMVariableInterface.h, строка 30 · prototype

```
bool IUAFRigVMVariableInterface::SetType(const FAnimNextParamType & InType,bool bSetupUndoRedo=true)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-342871"></a>

## IUAFRigVMVariableInterface::GetVariableName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/Variables/IAnimNextRigVMVariableInterface.h, строка 33 · prototype

```
FName IUAFRigVMVariableInterface::GetVariableName() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-342872"></a>

## IUAFRigVMVariableInterface::SetVariableName

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/Variables/IAnimNextRigVMVariableInterface.h, строка 36 · prototype

```
void IUAFRigVMVariableInterface::SetVariableName(FName InName,bool bSetupUndoRedo=true)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-342873"></a>

## IUAFRigVMVariableInterface::SetDefaultValue

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/Variables/IAnimNextRigVMVariableInterface.h, строка 39 · prototype

```
bool IUAFRigVMVariableInterface::SetDefaultValue(TConstArrayView<uint8> InValue,bool bSetupUndoRedo=true)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-342874"></a>

## IUAFRigVMVariableInterface::SetDefaultValueFromString

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/Variables/IAnimNextRigVMVariableInterface.h, строка 42 · prototype

```
bool IUAFRigVMVariableInterface::SetDefaultValueFromString(const FString & InDefaultValue,bool bSetupUndoRedo=true)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-342875"></a>

## IUAFRigVMVariableInterface::GetPropertyBag

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/Variables/IAnimNextRigVMVariableInterface.h, строка 45 · prototype

```
const FInstancedPropertyBag & IUAFRigVMVariableInterface::GetPropertyBag() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-342876"></a>

## IUAFRigVMVariableInterface::GetMutablePropertyBag

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/Variables/IAnimNextRigVMVariableInterface.h, строка 48 · function

```
FInstancedPropertyBag & IUAFRigVMVariableInterface::GetMutablePropertyBag()
```

Границы Ctags · строки 48–51

```
50 Возвращает const_cast<FInstancedPropertyBag&>(GetPropertyBag())
```

<a id="sym-342877"></a>

## IUAFRigVMVariableInterface::GetDefaultValue

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/Variables/IAnimNextRigVMVariableInterface.h, строка 53 · prototype

```
bool IUAFRigVMVariableInterface::GetDefaultValue(const FProperty * & OutProperty,TConstArrayView<uint8> & OutValue) const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-342878"></a>

## IUAFRigVMVariableInterface::GetDefaultValueString

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/Variables/IAnimNextRigVMVariableInterface.h, строка 54 · prototype

```
bool IUAFRigVMVariableInterface::GetDefaultValueString(FString & OutValueString) const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-342879"></a>

## IUAFRigVMVariableInterface::SetBindingType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/Variables/IAnimNextRigVMVariableInterface.h, строка 57 · prototype

```
void IUAFRigVMVariableInterface::SetBindingType(UScriptStruct * InBindingTypeStruct,bool bSetupUndoRedo=true)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-342880"></a>

## IUAFRigVMVariableInterface::SetBinding

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/Variables/IAnimNextRigVMVariableInterface.h, строка 60 · prototype

```
void IUAFRigVMVariableInterface::SetBinding(TInstancedStruct<FAnimNextVariableBindingData> && InBinding,bool bSetupUndoRedo=true)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-342881"></a>

## IUAFRigVMVariableInterface::GetBinding

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/Variables/IAnimNextRigVMVariableInterface.h, строка 63 · prototype

```
TConstStructView<FAnimNextVariableBindingData> IUAFRigVMVariableInterface::GetBinding() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-342882"></a>

## IUAFRigVMVariableInterface::GetVariableCategory

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/Variables/IAnimNextRigVMVariableInterface.h, строка 66 · prototype

```
FStringView IUAFRigVMVariableInterface::GetVariableCategory() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-342883"></a>

## IUAFRigVMVariableInterface::SetVariableCategory

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/Variables/IAnimNextRigVMVariableInterface.h, строка 69 · prototype

```
void IUAFRigVMVariableInterface::SetVariableCategory(FStringView InCategoryName,bool bSetupUndoRedo=true)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-342884"></a>

## IUAFRigVMVariableInterface::GetGuid

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/Variables/IAnimNextRigVMVariableInterface.h, строка 72 · prototype

```
const FGuid & IUAFRigVMVariableInterface::GetGuid() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-342885"></a>

## IUAFRigVMVariableInterface::GetValuePtr

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/Variables/IAnimNextRigVMVariableInterface.h, строка 75 · function

```
const uint8 * IUAFRigVMVariableInterface::GetValuePtr() const
```

AST · строки 75–81

```
77 Объявляет — const FInstancedPropertyBag& PropertyBag = GetPropertyBag();
78 Объявляет — const UPropertyBag* PropertyBagStruct = PropertyBag.GetPropertyBagStruct();
79 Объявляет — const uint8* Memory = PropertyBag.GetValue().GetMemory();
80 Возвращает PropertyBagStruct && Memory ? PropertyBagStruct->GetPropertyDescs()[0].CachedProperty->ContainerPtrToValuePtr<uint8>(Memory) : nullptr
```

<a id="sym-342886"></a>

## UE::UAF::UncookedOnly::IVariableBindingType::~IVariableBindingType

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/Variables/IVariableBindingType.h, строка 36 · prototype

```
UE::UAF::UncookedOnly::IVariableBindingType::~IVariableBindingType()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-342887"></a>

## UE::UAF::UncookedOnly::IVariableBindingType::CreateEditWidget

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/Variables/IVariableBindingType.h, строка 71 · prototype

```
TSharedRef<SWidget> UE::UAF::UncookedOnly::IVariableBindingType::CreateEditWidget(const TSharedRef<IPropertyHandle> & InPropertyHandle,const FAnimNextParamType & InType) const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-342888"></a>

## UE::UAF::UncookedOnly::IVariableBindingType::GetDisplayText

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/Variables/IVariableBindingType.h, строка 74 · prototype

```
FText UE::UAF::UncookedOnly::IVariableBindingType::GetDisplayText(TConstStructView<FAnimNextVariableBindingData> InBindingData) const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-342889"></a>

## UE::UAF::UncookedOnly::IVariableBindingType::GetTooltipText

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/Variables/IVariableBindingType.h, строка 77 · prototype

```
FText UE::UAF::UncookedOnly::IVariableBindingType::GetTooltipText(TConstStructView<FAnimNextVariableBindingData> InBindingData) const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-342890"></a>

## UE::UAF::UncookedOnly::IVariableBindingType::Validate

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/Variables/IVariableBindingType.h, строка 80 · prototype

```
bool UE::UAF::UncookedOnly::IVariableBindingType::Validate(TConstStructView<FAnimNextVariableBindingData> InBindingData,FText & OutError) const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-342891"></a>

## UE::UAF::UncookedOnly::IVariableBindingType::BuildBindingGraphFragment

Plugins/Experimental/UAF/UAF/Source/UAFUncookedOnly/Public/Variables/IVariableBindingType.h, строка 84 · prototype

```
void UE::UAF::UncookedOnly::IVariableBindingType::BuildBindingGraphFragment(const FRigVMCompileSettings & InSettings,const FBindingGraphFragmentArgs & InArgs,URigVMPin * & OutExecTail,FVector2D & OutLocation) const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-342892"></a>

## UAnimNextAnimGraphSettings::GetAllowedAssetClasses

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/AnimNextAnimGraphSettings.h, строка 24 · prototype

```
UE_API TArray<UClass * > UAnimNextAnimGraphSettings::GetAllowedAssetClasses()
```

[Разбор связанной реализации](symbols-0344.md#sym-343191)

Комментарий исходника

```
Gets all allowed asset classes that users can reference that map via GetGraphFromObject
```

<a id="sym-342893"></a>

## UE::UAF::FAnimGraphBuilderContext::Build

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Factory/AnimGraphBuilderContext.h, строка 29 · prototype

```
const UUAFAnimGraph * UE::UAF::FAnimGraphBuilderContext::Build()
```

[Разбор связанной реализации](symbols-0344.md#sym-343341)

Комментарий исходника

```
Builds a graph using the populated TraitWriter and VariableStructs
```

<a id="sym-342894"></a>

## FAnimNode_AnimNextGraph::FAnimNode_AnimNextGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/AnimGraph/AnimNode_AnimNextGraph.h, строка 20 · prototype

```
UE_API FAnimNode_AnimNextGraph::FAnimNode_AnimNextGraph()
```

[Разбор связанной реализации](symbols-0344.md#sym-343382)

<a id="sym-342895"></a>

## FAnimNode_AnimNextGraph::OnInitializeAnimInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/AnimGraph/AnimNode_AnimNextGraph.h, строка 23 · prototype

```
UE_API void FAnimNode_AnimNextGraph::OnInitializeAnimInstance(const FAnimInstanceProxy * InProxy,const UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-0344.md#sym-343383)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-342896"></a>

## FAnimNode_AnimNextGraph::Initialize_AnyThread

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/AnimGraph/AnimNode_AnimNextGraph.h, строка 24 · prototype

```
UE_API void FAnimNode_AnimNextGraph::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-0344.md#sym-343386)

<a id="sym-342897"></a>

## FAnimNode_AnimNextGraph::GatherDebugData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/AnimGraph/AnimNode_AnimNextGraph.h, строка 25 · prototype

```
UE_API void FAnimNode_AnimNextGraph::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-0344.md#sym-343384)

<a id="sym-342898"></a>

## FAnimNode_AnimNextGraph::Update_AnyThread

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/AnimGraph/AnimNode_AnimNextGraph.h, строка 26 · prototype

```
UE_API void FAnimNode_AnimNextGraph::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0344.md#sym-343385)

<a id="sym-342899"></a>

## FAnimNode_AnimNextGraph::CacheBones_AnyThread

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/AnimGraph/AnimNode_AnimNextGraph.h, строка 27 · prototype

```
UE_API void FAnimNode_AnimNextGraph::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-0344.md#sym-343387)

<a id="sym-342900"></a>

## FAnimNode_AnimNextGraph::Evaluate_AnyThread

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/AnimGraph/AnimNode_AnimNextGraph.h, строка 28 · prototype

```
UE_API void FAnimNode_AnimNextGraph::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-0344.md#sym-343388)

<a id="sym-342901"></a>

## FAnimNode_AnimNextGraph::GetLODThreshold

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/AnimGraph/AnimNode_AnimNextGraph.h, строка 29 · function

```
int32 FAnimNode_AnimNextGraph::GetLODThreshold() const
```

AST · строки 29–29

```
29 Возвращает LODThreshold
```

<a id="sym-342902"></a>

## FAnimNode_AnimNextGraph::InitializeProperties

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/AnimGraph/AnimNode_AnimNextGraph.h, строка 31 · prototype

```
UE_API void FAnimNode_AnimNextGraph::InitializeProperties(const UObject * InSourceInstance,UClass * InTargetClass)
```

[Разбор связанной реализации](symbols-0344.md#sym-343391)

<a id="sym-342903"></a>

## FAnimNode_AnimNextGraph::PropagateInputProperties

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/AnimGraph/AnimNode_AnimNextGraph.h, строка 32 · prototype

```
UE_API void FAnimNode_AnimNextGraph::PropagateInputProperties(const UObject * InSourceInstance)
```

[Разбор связанной реализации](symbols-0344.md#sym-343392)

<a id="sym-342904"></a>

## FAnimNode_AnimNextGraph::HandleObjectsReinstanced_Impl

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/AnimGraph/AnimNode_AnimNextGraph.h, строка 36 · prototype

```
UE_API void FAnimNode_AnimNextGraph::HandleObjectsReinstanced_Impl(UObject * InSourceObject,UObject * InTargetObject,const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

[Разбор связанной реализации](symbols-0344.md#sym-343393)

<a id="sym-342905"></a>

## FAnimNode_AnimNextGraph::GetTargetClass

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/AnimGraph/AnimNode_AnimNextGraph.h, строка 60 · function

```
UClass * FAnimNode_AnimNextGraph::GetTargetClass() const
```

AST · строки 60–60

```
60 Возвращает AnimationGraph ? AnimationGraph->StaticClass() : nullptr
```

<a id="sym-342906"></a>

## FAnimNode_AnimNextGraph::PostSerialize

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/AnimGraph/AnimNode_AnimNextGraph.h, строка 64 · prototype

```
UE_API void FAnimNode_AnimNextGraph::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0344.md#sym-343389)

<a id="sym-342907"></a>

## FAnimNode_AnimNextGraph::AddStructReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/AnimGraph/AnimNode_AnimNextGraph.h, строка 65 · prototype

```
UE_API void FAnimNode_AnimNextGraph::AddStructReferencedObjects(class FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0344.md#sym-343390)

<a id="sym-342908"></a>

## FAnimNextGraphContextData::FAnimNextGraphContextData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/AnimNextGraphContextData.h, строка 20 · prototype

```
FAnimNextGraphContextData::FAnimNextGraphContextData()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-342909"></a>

## FAnimNextGraphContextData::FAnimNextGraphContextData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/AnimNextGraphContextData.h, строка 22 · function

```
FAnimNextGraphContextData::FAnimNextGraphContextData(FAnimNextGraphInstance & InInstance,FName InEventName,float InDeltaTime)
```

AST · строки 22–25

```
23 Инициализирует — : FUAFAssetContextData(InInstance, InEventName, InDeltaTime)
24 Пустое тело функции.
```

<a id="sym-342910"></a>

## FAnimNextGraphContextData::GetGraphInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/AnimNextGraphContextData.h, строка 27 · function

```
const FAnimNextGraphInstance & FAnimNextGraphContextData::GetGraphInstance() const
```

Границы Ctags · строки 27–27

```
27 Возвращает static_cast<const FAnimNextGraphInstance&>(GetInstance())
```

<a id="sym-342911"></a>

## FAnimNextGraphLatentPropertiesContextData::FAnimNextGraphLatentPropertiesContextData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/AnimNextGraphLatentPropertiesContextData.h, строка 22 · prototype

```
FAnimNextGraphLatentPropertiesContextData::FAnimNextGraphLatentPropertiesContextData()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-342912"></a>

## FAnimNextGraphLatentPropertiesContextData::FAnimNextGraphLatentPropertiesContextData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/AnimNextGraphLatentPropertiesContextData.h, строка 24 · function

```
FAnimNextGraphLatentPropertiesContextData::FAnimNextGraphLatentPropertiesContextData(FAnimNextGraphInstance & InInstance,const TConstArrayView<UE::UAF::FLatentPropertyHandle> & InLatentHandles,void * InDestinationBasePtr,float InDeltaTime,bool bInIsFrozen,bool bInJustBecameRelevant)
```

AST · строки 24–31

```
25 Инициализирует — : FAnimNextGraphContextData(InInstance, FRigUnit_AnimNextShimRoot::EventName, InDeltaTime) , LatentHandles(InLatentHandles) , DestinationBasePtr(InDestinationBasePtr) , bIsFrozen(bInIsFrozen) , bJustBecameRelevant(bInJustBecameRelevant)
30 Пустое тело функции.
```

<a id="sym-342913"></a>

## FAnimNextGraphLatentPropertiesContextData::GetLatentHandles

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/AnimNextGraphLatentPropertiesContextData.h, строка 33 · function

```
const TConstArrayView<UE::UAF::FLatentPropertyHandle> & FAnimNextGraphLatentPropertiesContextData::GetLatentHandles() const
```

Границы Ctags · строки 33–33

```
33 Возвращает LatentHandles
```

<a id="sym-342914"></a>

## FAnimNextGraphLatentPropertiesContextData::GetDestinationBasePtr

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/AnimNextGraphLatentPropertiesContextData.h, строка 34 · function

```
void * FAnimNextGraphLatentPropertiesContextData::GetDestinationBasePtr() const
```

AST · строки 34–34

```
34 Возвращает DestinationBasePtr
```

<a id="sym-342915"></a>

## FAnimNextGraphLatentPropertiesContextData::IsFrozen

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/AnimNextGraphLatentPropertiesContextData.h, строка 35 · function

```
bool FAnimNextGraphLatentPropertiesContextData::IsFrozen() const
```

AST · строки 35–35

```
35 Возвращает bIsFrozen
```

<a id="sym-342916"></a>

## FAnimNextGraphLatentPropertiesContextData::JustBecameRelevant

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/AnimNextGraphLatentPropertiesContextData.h, строка 36 · function

```
bool FAnimNextGraphLatentPropertiesContextData::JustBecameRelevant() const
```

AST · строки 36–36

```
36 Возвращает bJustBecameRelevant
```

<a id="sym-342917"></a>

## FAnimNextModuleAnimGraphComponent::DECLARE_UAF_ASSET_INSTANCE_COMPONENT

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/AnimNextModuleAnimGraphComponent.h, строка 24 · prototype

```
FAnimNextModuleAnimGraphComponent::DECLARE_UAF_ASSET_INSTANCE_COMPONENT()
```

[Одноимённые определения макроса](macros.md#macro-381)

<a id="sym-342918"></a>

## FAnimNextModuleAnimGraphComponent::ReleaseInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/AnimNextModuleAnimGraphComponent.h, строка 28 · prototype

```
void FAnimNextModuleAnimGraphComponent::ReleaseInstance(TWeakPtr<FAnimNextGraphInstance> InInstance)
```

[Разбор связанной реализации](symbols-0344.md#sym-343451)

<a id="sym-342919"></a>

## FAnimNextModuleAnimGraphComponent::AddStructReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/AnimNextModuleAnimGraphComponent.h, строка 30 · prototype

```
void FAnimNextModuleAnimGraphComponent::AddStructReferencedObjects(class FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0344.md#sym-343452)

<a id="sym-342920"></a>

## FRigDecorator_AnimNextCppDecorator::GetProgrammaticPins

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/RigDecorator_AnimNextCppTrait.h, строка 27 · prototype

```
UE_API void FRigDecorator_AnimNextCppDecorator::GetProgrammaticPins(URigVMController * InController,int32 InParentPinIndex,const URigVMPin * InTraitPin,const FString & InDefaultValue,struct FRigVMPinInfoArray & OutPinArray) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343455)

<a id="sym-342921"></a>

## FRigDecorator_AnimNextCppDecorator::GetTraitSharedDataStruct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/RigDecorator_AnimNextCppTrait.h, строка 29 · function

```
UScriptStruct * FRigDecorator_AnimNextCppDecorator::GetTraitSharedDataStruct() const
```

AST · строки 29–32

```
31 Возвращает DecoratorSharedDataStruct
```

<a id="sym-342922"></a>

## FRigDecorator_AnimNextCppDecorator::GetUpgradeInfo

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/RigDecorator_AnimNextCppTrait.h, строка 34 · prototype

```
UE_API FRigVMStructUpgradeInfo FRigDecorator_AnimNextCppDecorator::GetUpgradeInfo() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343457)

<a id="sym-342923"></a>

## FRigDecorator_AnimNextCppDecorator::GetTrait

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/RigDecorator_AnimNextCppTrait.h, строка 36 · prototype

```
UE_API const UE::UAF::FTrait * FRigDecorator_AnimNextCppDecorator::GetTrait() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343458)

<a id="sym-342924"></a>

## FRigUnit_AnimNextGraphEvaluator::StaticExecute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/RigUnit_AnimNextGraphEvaluator.h, строка 28 · prototype

```
UE_API void FRigUnit_AnimNextGraphEvaluator::StaticExecute(FRigVMExtendedExecuteContext & RigVMExecuteContext,FRigVMMemoryHandleArray RigVMMemoryHandles,FRigVMPredicateBranchArray RigVMBranches)
```

[Разбор связанной реализации](symbols-0344.md#sym-343460)

<a id="sym-342925"></a>

## FRigUnit_AnimNextGraphEvaluator::RegisterExecuteMethod

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/RigUnit_AnimNextGraphEvaluator.h, строка 32 · prototype

```
UE_API void FRigUnit_AnimNextGraphEvaluator::RegisterExecuteMethod(const FAnimNextGraphEvaluatorExecuteDefinition & ExecuteDefinition)
```

[Разбор связанной реализации](symbols-0344.md#sym-343461)

Комментарий исходника

```
The graph evaluator entry point is dynamically registered because it can have any number of latent pins with their own name/type
RigVM requires a mapping between argument list and method name and so we register things manually
```

<a id="sym-342926"></a>

## FRigUnit_AnimNextGraphEvaluator::FindExecuteMethod

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/RigUnit_AnimNextGraphEvaluator.h, строка 35 · prototype

```
UE_API const FAnimNextGraphEvaluatorExecuteDefinition * FRigUnit_AnimNextGraphEvaluator::FindExecuteMethod(uint32 ExecuteMethodHash)
```

[Разбор связанной реализации](symbols-0344.md#sym-343462)

Комментарий исходника

```
Returns an existing execute method, if found. Otherwise, nullptr is returned.
```

<a id="sym-342927"></a>

## FRigUnit_AnimNextGraphRoot::RIGVM_METHOD

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/RigUnit_AnimNextGraphRoot.h, строка 24 · prototype

```
FRigUnit_AnimNextGraphRoot::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-342928"></a>

## FRigUnit_AnimNextGraphRoot::GetEventName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/RigUnit_AnimNextGraphRoot.h, строка 27 · function

```
FName FRigUnit_AnimNextGraphRoot::GetEventName() const
```

AST · строки 27–27

```
27 Возвращает EventName
```

<a id="sym-342929"></a>

## FRigUnit_AnimNextGraphRoot::GetUnitSubTitle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/RigUnit_AnimNextGraphRoot.h, строка 28 · function

```
FString FRigUnit_AnimNextGraphRoot::GetUnitSubTitle() const
```

Возвращает результат EntryPoint.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает EntryPoint.ToString()
```

<a id="sym-342930"></a>

## FRigUnit_AnimNextGraphRoot::CanOnlyExistOnce

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/RigUnit_AnimNextGraphRoot.h, строка 29 · function

```
bool FRigUnit_AnimNextGraphRoot::CanOnlyExistOnce() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-342931"></a>

## FRigUnit_AnimNextRunAnimationGraph_v1::RIGVM_METHOD

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/RigUnit_AnimNextRunAnimationGraph_v1.h, строка 30 · prototype

```
FRigUnit_AnimNextRunAnimationGraph_v1::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-342932"></a>

## FRigUnit_AnimNextRunAnimationGraph_v2::RIGVM_METHOD

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/RigUnit_AnimNextRunAnimationGraph_v2.h, строка 34 · prototype

```
FRigUnit_AnimNextRunAnimationGraph_v2::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-342933"></a>

## FRigUnit_AnimNextRunAnimationGraph_v2::GetHostGraphToRun

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/RigUnit_AnimNextRunAnimationGraph_v2.h, строка 37 · prototype

```
UE_API const UUAFAnimGraph * FRigUnit_AnimNextRunAnimationGraph_v2::GetHostGraphToRun(FAnimNextExecuteContext & InExecuteContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-342934"></a>

## FRigUnit_AnimNextRunAnimationGraph_v2::RIGVM_METHOD

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/RigUnit_AnimNextRunAnimationGraph_v2.h, строка 71 · prototype

```
FRigUnit_AnimNextRunAnimationGraph_v2::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-342935"></a>

## FRigUnit_AnimNextShimRoot::RIGVM_METHOD

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/RigUnit_AnimNextShimRoot.h, строка 22 · prototype

```
FRigUnit_AnimNextShimRoot::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-342936"></a>

## FRigUnit_AnimNextShimRoot::GetEventName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/RigUnit_AnimNextShimRoot.h, строка 25 · function

```
FName FRigUnit_AnimNextShimRoot::GetEventName() const
```

AST · строки 25–25

```
25 Возвращает EventName
```

<a id="sym-342937"></a>

## FRigUnit_AnimNextShimRoot::CanOnlyExistOnce

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/RigUnit_AnimNextShimRoot.h, строка 26 · function

```
bool FRigUnit_AnimNextShimRoot::CanOnlyExistOnce() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-342938"></a>

## FRigUnit_AnimNextTraitStack::RIGVM_METHOD

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/RigUnit_AnimNextTraitStack.h, строка 24 · prototype

```
FRigUnit_AnimNextTraitStack::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-342939"></a>

## FRigUnit_UAFRunAsset::RIGVM_METHOD

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/RigUnit_UAFRunAsset.h, строка 35 · prototype

```
FRigUnit_UAFRunAsset::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-342940"></a>

## FRigUnit_UAFRunAsset::GetHostGraphToRun

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/RigUnit_UAFRunAsset.h, строка 38 · prototype

```
UE_API const UUAFAnimGraph * FRigUnit_UAFRunAsset::GetHostGraphToRun(FAnimNextExecuteContext & InExecuteContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-342941"></a>

## UE::UAF::FVirtualValueBundle_ExternalGraph::FVirtualValueBundle_ExternalGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/VirtualValueBundle_ExternalGraph.h, строка 15 · function

```
UE::UAF::FVirtualValueBundle_ExternalGraph::FVirtualValueBundle_ExternalGraph(const FWeakAnimGraphReference & InGraphReference)
```

AST · строки 15–17

```
16 Инициализирует — : WeakGraphReference(InGraphReference)
17 Пустое тело функции.
```

<a id="sym-342942"></a>

## UE::UAF::FVirtualValueBundle_ExternalGraph::FVirtualValueBundle_ExternalGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/VirtualValueBundle_ExternalGraph.h, строка 19 · function

```
UE::UAF::FVirtualValueBundle_ExternalGraph::FVirtualValueBundle_ExternalGraph(const FAnimGraphReference & InGraphReference)
```

AST · строки 19–21

```
20 Инициализирует — : WeakGraphReference(InGraphReference)
21 Пустое тело функции.
```

<a id="sym-342943"></a>

## UE::UAF::FVirtualValueBundle_ExternalGraph::GetAnimGraphReference

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/VirtualValueBundle_ExternalGraph.h, строка 25 · prototype

```
UE_API const FWeakAnimGraphReference * UE::UAF::FVirtualValueBundle_ExternalGraph::GetAnimGraphReference() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343540)

Комментарий исходника

```
IVirtualValueBundle interface
```

<a id="sym-342944"></a>

## UE::UAF::FVirtualValueBundle_InlineGraph::FVirtualValueBundle_InlineGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/VirtualValueBundle_InlineGraph.h, строка 16 · function

```
UE::UAF::FVirtualValueBundle_InlineGraph::FVirtualValueBundle_InlineGraph(const FTraitPtr & InTraitPtr)
```

AST · строки 16–18

```
17 Инициализирует — : TraitPtr(InTraitPtr)
18 Пустое тело функции.
```

<a id="sym-342945"></a>

## UE::UAF::FVirtualValueBundle_InlineGraph::GetInlineGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/VirtualValueBundle_InlineGraph.h, строка 22 · prototype

```
UE_API const FTraitPtr * UE::UAF::FVirtualValueBundle_InlineGraph::GetInlineGraph() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343541)

Комментарий исходника

```
IVirtualValueBundle interface
```

<a id="sym-342946"></a>

## UE::UAF::FVirtualValueBundle_ValueBundle::FVirtualValueBundle_ValueBundle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/VirtualValueBundle_ValueBundle.h, строка 17 · function

```
UE::UAF::FVirtualValueBundle_ValueBundle::FVirtualValueBundle_ValueBundle(const FAnimNextGraphLODPose & InPose)
```

AST · строки 17–19

```
18 Инициализирует — : Pose(InPose)
19 Пустое тело функции.
```

<a id="sym-342947"></a>

## UE::UAF::FVirtualValueBundle_ValueBundle::FVirtualValueBundle_ValueBundle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/VirtualValueBundle_ValueBundle.h, строка 21 · function

```
UE::UAF::FVirtualValueBundle_ValueBundle::FVirtualValueBundle_ValueBundle(FAnimNextGraphLODPose && InPose)
```

AST · строки 21–23

```
22 Инициализирует — : Pose(MoveTemp(InPose))
23 Пустое тело функции.
```

<a id="sym-342948"></a>

## UE::UAF::FVirtualValueBundle_ValueBundle::FVirtualValueBundle_ValueBundle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/VirtualValueBundle_ValueBundle.h, строка 25 · function

```
UE::UAF::FVirtualValueBundle_ValueBundle::FVirtualValueBundle_ValueBundle(const FValueBundleHeap & InValueBundle)
```

AST · строки 25–27

```
26 Инициализирует — : ValueBundle(InValueBundle)
27 Пустое тело функции.
```

<a id="sym-342949"></a>

## UE::UAF::FVirtualValueBundle_ValueBundle::FVirtualValueBundle_ValueBundle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/VirtualValueBundle_ValueBundle.h, строка 29 · function

```
UE::UAF::FVirtualValueBundle_ValueBundle::FVirtualValueBundle_ValueBundle(FValueBundleHeap && InValueBundle)
```

AST · строки 29–31

```
30 Инициализирует — : ValueBundle(MoveTemp(InValueBundle))
31 Пустое тело функции.
```

<a id="sym-342950"></a>

## UE::UAF::FVirtualValueBundle_ValueBundle::GetLODPose

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/VirtualValueBundle_ValueBundle.h, строка 34 · prototype

```
UE_API const FAnimNextGraphLODPose * UE::UAF::FVirtualValueBundle_ValueBundle::GetLODPose() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343542)

Комментарий исходника

```
IVirtualValueBundle interface
```

<a id="sym-342951"></a>

## UE::UAF::FVirtualValueBundle_ValueBundle::GetValueBundle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Graph/VirtualValueBundle_ValueBundle.h, строка 35 · prototype

```
UE_API const FValueBundleHeap * UE::UAF::FVirtualValueBundle_ValueBundle::GetValueBundle() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343543)

<a id="sym-342952"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/InjectionCallbackProxy.h, строка 13 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnInjectionDelegate)
```

Явное объявление · строки 13–13

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnInjectionDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-342953"></a>

## UInjectionCallbackProxy::CreateProxyObjectForInjection

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/InjectionCallbackProxy.h, строка 42 · prototype

```
UInjectionCallbackProxy * UInjectionCallbackProxy::CreateProxyObjectForInjection(UUAFComponent * AnimNextComponent,FAnimNextVariableReference Site,UObject * Object,FAnimNextFactoryParams FactoryParams=FAnimNextFactoryParams (),FAnimNextInjectionBlendSettings BlendInSettings=FAnimNextInjectionBlendSettings (),FAnimNextInjectionBlendSettings BlendOutSettings=FAnimNextInjectionBlendSettings ())
```

Комментарий исходника

```
Called to perform the query internally
```

<a id="sym-342954"></a>

## UInjectionCallbackProxy::Uninject

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/InjectionCallbackProxy.h, строка 52 · prototype

```
EUninjectionResult UInjectionCallbackProxy::Uninject()
```

[Разбор связанной реализации](symbols-0344.md#sym-343587)

Комментарий исходника

```
Un-inject a previously injected object. Cancelling this async tasks will also un-inject.
```

<a id="sym-342955"></a>

## UInjectionCallbackProxy::SetVariable

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/InjectionCallbackProxy.h, строка 58 · prototype

```
void UInjectionCallbackProxy::SetVariable(const FAnimNextVariableReference & Variable,const int32 & Value)
```

[Разбор связанной реализации](symbols-0344.md#sym-343588)

Комментарий исходника

```
Sets a variable's value.
@param    Name     The variable to set
@param    Value    The value to set the variable to
```

<a id="sym-342956"></a>

## UInjectionCallbackProxy::BeginDestroy

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/InjectionCallbackProxy.h, строка 61 · prototype

```
void UInjectionCallbackProxy::BeginDestroy()
```

[Разбор связанной реализации](symbols-0344.md#sym-343596)

Комментарий исходника

```
UObject Interface
```

<a id="sym-342957"></a>

## UInjectionCallbackProxy::Cancel

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/InjectionCallbackProxy.h, строка 64 · prototype

```
void UInjectionCallbackProxy::Cancel()
```

[Разбор связанной реализации](symbols-0344.md#sym-343591)

Комментарий исходника

```
UCancellableAsyncAction interface
```

<a id="sym-342958"></a>

## UInjectionCallbackProxy::OnInjectionCompleted

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/InjectionCallbackProxy.h, строка 67 · prototype

```
void UInjectionCallbackProxy::OnInjectionCompleted(const UE::UAF::FInjectionRequest & Request)
```

[Разбор связанной реализации](symbols-0344.md#sym-343592)

<a id="sym-342959"></a>

## UInjectionCallbackProxy::OnInjectionInterrupted

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/InjectionCallbackProxy.h, строка 68 · prototype

```
void UInjectionCallbackProxy::OnInjectionInterrupted(const UE::UAF::FInjectionRequest & Request)
```

[Разбор связанной реализации](symbols-0344.md#sym-343593)

<a id="sym-342960"></a>

## UInjectionCallbackProxy::OnInjectionBlendingOut

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/InjectionCallbackProxy.h, строка 69 · prototype

```
void UInjectionCallbackProxy::OnInjectionBlendingOut(const UE::UAF::FInjectionRequest & Request)
```

[Разбор связанной реализации](symbols-0344.md#sym-343594)

<a id="sym-342961"></a>

## UInjectionCallbackProxy::Inject

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/InjectionCallbackProxy.h, строка 72 · prototype

```
bool UInjectionCallbackProxy::Inject(UUAFComponent * AnimNextComponent,FAnimNextVariableReference Site,UObject * Object,FAnimNextFactoryParams && FactoryParams,const UE::UAF::FInjectionBlendSettings & BlendInSettings,const UE::UAF::FInjectionBlendSettings & BlendOutSettings)
```

[Разбор связанной реализации](symbols-0344.md#sym-343586)

Комментарий исходника

```
Attempts to play an object with the specified payload. Returns whether it started or not.
```

<a id="sym-342962"></a>

## UInjectionCallbackProxy::Reset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/InjectionCallbackProxy.h, строка 81 · prototype

```
void UInjectionCallbackProxy::Reset()
```

[Разбор связанной реализации](symbols-0344.md#sym-343595)

<a id="sym-342963"></a>

## UInjectionCallbackProxy::DECLARE_FUNCTION

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/InjectionCallbackProxy.h, строка 83 · prototype

```
UInjectionCallbackProxy::DECLARE_FUNCTION(execSetVariable)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-342964"></a>

## UE::UAF::FInjectionSiteTrait::FPendingInjectionRequest::IsValid

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/InjectionSiteTrait.h, строка 101 · function

```
bool UE::UAF::FInjectionSiteTrait::FPendingInjectionRequest::IsValid() const
```

AST · строки 101–101

```
101 Возвращает !!Request || bStop
```

<a id="sym-342965"></a>

## UE::UAF::FInjectionSiteTrait::FPendingInjectionRequest::Reset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/InjectionSiteTrait.h, строка 104 · function

```
void UE::UAF::FInjectionSiteTrait::FPendingInjectionRequest::Reset()
```

AST · строки 104–108

```
106 Записывает в Request значение nullptr
107 Записывает в bStop значение false
```

<a id="sym-342966"></a>

## UE::UAF::FInjectionSiteTrait::FInjectionTracker::Initialize

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/InjectionSiteTrait.h, строка 120 · prototype

```
void UE::UAF::FInjectionSiteTrait::FInjectionTracker::Initialize(FInjectionRequestPtr InRequest,EInjectionTrackerState InState)
```

Комментарий исходника

```
Initializes a tracker to the specified state
```

<a id="sym-342967"></a>

## UE::UAF::FInjectionSiteTrait::FInjectionTracker::Reset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/InjectionSiteTrait.h, строка 123 · prototype

```
void UE::UAF::FInjectionSiteTrait::FInjectionTracker::Reset()
```

[Разбор связанной реализации](symbols-0344.md#sym-343638)

Комментарий исходника

```
Resets the tracker for re-use
```

<a id="sym-342968"></a>

## UE::UAF::FInjectionSiteTrait::FInjectionTracker::IsRequestValid

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/InjectionSiteTrait.h, строка 126 · function

```
bool UE::UAF::FInjectionSiteTrait::FInjectionTracker::IsRequestValid() const
```

Возвращает результат Request.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает Request.IsValid()
```

<a id="sym-342969"></a>

## UE::UAF::FInjectionSiteTrait::FInstanceData::Construct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/InjectionSiteTrait.h, строка 148 · prototype

```
void UE::UAF::FInjectionSiteTrait::FInstanceData::Construct(const FExecutionContext & Context,const FTraitBinding & Binding)
```

[Разбор связанной реализации](symbols-0344.md#sym-343639)

<a id="sym-342970"></a>

## UE::UAF::FInjectionSiteTrait::TrackPendingInjectionRequest

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/InjectionSiteTrait.h, строка 153 · prototype

```
void UE::UAF::FInjectionSiteTrait::TrackPendingInjectionRequest(int32 InChildIndex,FInstanceData & InstanceData)
```

[Разбор связанной реализации](symbols-0344.md#sym-343640)

Комментарий исходника

```
Internal impl - ensure that we have a pending request that we have dispatched to the
blend stack, reserves space for tracking, then commits the pending tracking request
```

<a id="sym-342971"></a>

## UE::UAF::FInjectionSiteTrait::OnInjectEvent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/InjectionSiteTrait.h, строка 156 · prototype

```
ETraitStackPropagation UE::UAF::FInjectionSiteTrait::OnInjectEvent(const FExecutionContext & Context,FTraitBinding & Binding,FInjection_InjectEvent & Event) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343641)

Комментарий исходника

```
Event handling impl
```

<a id="sym-342972"></a>

## UE::UAF::FInjectionSiteTrait::OnUninjectEvent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/InjectionSiteTrait.h, строка 157 · prototype

```
ETraitStackPropagation UE::UAF::FInjectionSiteTrait::OnUninjectEvent(const FExecutionContext & Context,FTraitBinding & Binding,FInjection_UninjectEvent & Event) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343642)

<a id="sym-342973"></a>

## UE::UAF::FInjectionSiteTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/InjectionSiteTrait.h, строка 160 · prototype

```
void UE::UAF::FInjectionSiteTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343643)

Комментарий исходника

```
IUpdate impl
```

<a id="sym-342974"></a>

## UE::UAF::FInjectionSiteTrait::OnBlendInitiated

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/InjectionSiteTrait.h, строка 163 · prototype

```
void UE::UAF::FInjectionSiteTrait::OnBlendInitiated(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343645)

Комментарий исходника

```
IDiscreteBlend impl
```

<a id="sym-342975"></a>

## UE::UAF::FInjectionSiteTrait::OnBlendTerminated

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/InjectionSiteTrait.h, строка 164 · prototype

```
void UE::UAF::FInjectionSiteTrait::OnBlendTerminated(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343646)

<a id="sym-342976"></a>

## UE::UAF::FInjectionSiteTrait::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/InjectionSiteTrait.h, строка 167 · prototype

```
void UE::UAF::FInjectionSiteTrait::AddReferencedObjects(const FExecutionContext & Context,const TTraitBinding<IGarbageCollection> & Binding,FReferenceCollector & Collector) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343647)

Комментарий исходника

```
IGarbageCollection impl
```

<a id="sym-342977"></a>

## UE::UAF::FInjectionSiteTrait::PreEvaluate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/InjectionSiteTrait.h, строка 170 · prototype

```
void UE::UAF::FInjectionSiteTrait::PreEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343648)

Комментарий исходника

```
IEvaluate impl
```

<a id="sym-342978"></a>

## UE::UAF::FInjectionSiteTrait::PostEvaluate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/InjectionSiteTrait.h, строка 171 · prototype

```
void UE::UAF::FInjectionSiteTrait::PostEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343649)

<a id="sym-342979"></a>

## UE::UAF::FMontageTrait::FMontageEvalTaskData::FMontageEvalTaskData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/MontageTrait.h, строка 65 · function

```
UE::UAF::FMontageTrait::FMontageEvalTaskData::FMontageEvalTaskData(float InAnimPosition,UAnimSequence * InAnimSequence)
```

AST · строки 65–69

```
66 Инициализирует — : AnimPosition(InAnimPosition) , WeakAnimationSequence(InAnimSequence)
68 Пустое тело функции.
```

<a id="sym-342980"></a>

## UE::UAF::FMontageTrait::FInstanceData::Construct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/MontageTrait.h, строка 134 · prototype

```
void UE::UAF::FMontageTrait::FInstanceData::Construct(const FExecutionContext & Context,const FTraitBinding & Binding)
```

Реализация для этой записи пока не установлена.

<a id="sym-342981"></a>

## UE::UAF::FMontageTrait::FInstanceData::ResetData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/MontageTrait.h, строка 135 · prototype

```
void UE::UAF::FMontageTrait::FInstanceData::ResetData()
```

[Разбор связанной реализации](symbols-0344.md#sym-343662)

<a id="sym-342982"></a>

## UE::UAF::FMontageTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/MontageTrait.h, строка 141 · prototype

```
void UE::UAF::FMontageTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343663)

Комментарий исходника

```
IUpdate impl
```

<a id="sym-342983"></a>

## UE::UAF::FMontageTrait::PostEvaluate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/MontageTrait.h, строка 144 · prototype

```
void UE::UAF::FMontageTrait::PostEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343664)

Комментарий исходника

```
IEvaluate impl
```

<a id="sym-342984"></a>

## UE::UAF::FMontageTrait::GetNumChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/MontageTrait.h, строка 147 · prototype

```
uint32 UE::UAF::FMontageTrait::GetNumChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343665)

Комментарий исходника

```
IHierarchy impl
```

<a id="sym-342985"></a>

## UE::UAF::FMontageTrait::GetChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/MontageTrait.h, строка 148 · prototype

```
void UE::UAF::FMontageTrait::GetChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding,FChildrenArray & Children) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343666)

<a id="sym-342986"></a>

## UE::UAF::FMontageTrait::QueueChildrenForTraversal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/MontageTrait.h, строка 151 · prototype

```
void UE::UAF::FMontageTrait::QueueChildrenForTraversal(FUpdateTraversalContext & Context,const TTraitBinding<IUpdateTraversal> & Binding,const FTraitUpdateState & TraitState,FUpdateTraversalQueue & TraversalQueue) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343667)

Комментарий исходника

```
IUpdateTraversal impl
```

<a id="sym-342987"></a>

## UE::UAF::FMontageTrait::GetSyncMarkers

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/MontageTrait.h, строка 154 · prototype

```
void UE::UAF::FMontageTrait::GetSyncMarkers(const FExecutionContext & Context,const TTraitBinding<ITimeline> & Binding,FTimelineSyncMarkerArray & OutSyncMarkers) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343668)

Комментарий исходника

```
ITimeline impl
```

<a id="sym-342988"></a>

## UE::UAF::FMontageTrait::GetState

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/MontageTrait.h, строка 155 · prototype

```
bool UE::UAF::FMontageTrait::GetState(const FExecutionContext & Context,const TTraitBinding<ITimeline> & Binding,FTimelineState & OutTimelineState) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343669)

<a id="sym-342989"></a>

## UE::UAF::FMontageTrait::GetGroupParameters

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/MontageTrait.h, строка 158 · prototype

```
FSyncGroupParameters UE::UAF::FMontageTrait::GetGroupParameters(FExecutionContext & Context,const TTraitBinding<IGroupSynchronization> & Binding) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343671)

Комментарий исходника

```
IGroupSynchronization impl
```

<a id="sym-342990"></a>

## UE::UAF::FMontageTrait::AdvanceBy

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/MontageTrait.h, строка 159 · prototype

```
void UE::UAF::FMontageTrait::AdvanceBy(FExecutionContext & Context,const TTraitBinding<IGroupSynchronization> & Binding,float DeltaTime,bool bDispatchEvents) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343670)

<a id="sym-342991"></a>

## UE::UAF::FMontageTrait::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/MontageTrait.h, строка 162 · prototype

```
void UE::UAF::FMontageTrait::AddReferencedObjects(const FExecutionContext & Context,const TTraitBinding<IGarbageCollection> & Binding,FReferenceCollector & Collector) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343672)

Комментарий исходника

```
IGarbageCollection impl
```

<a id="sym-342992"></a>

## FUAFUpdateMontageTickFunction::ExecuteTick

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/UAFMontageComponent.h, строка 21 · prototype

```
void FUAFUpdateMontageTickFunction::ExecuteTick(float DeltaTime,enum ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-0344.md#sym-343673)

Комментарий исходника

```
Begin FTickFunction overrides
```

<a id="sym-342993"></a>

## FUAFUpdateMontageTickFunction::DiagnosticMessage

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/UAFMontageComponent.h, строка 22 · prototype

```
FString FUAFUpdateMontageTickFunction::DiagnosticMessage()
```

[Разбор связанной реализации](symbols-0344.md#sym-343674)

<a id="sym-342994"></a>

## FUAFUpdateMontageTickFunction::DiagnosticContext

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/UAFMontageComponent.h, строка 23 · prototype

```
FName FUAFUpdateMontageTickFunction::DiagnosticContext(bool bDetailed)
```

[Разбор связанной реализации](symbols-0344.md#sym-343675)

<a id="sym-342995"></a>

## FUAFMontageEvalData::FUAFMontageEvalData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/UAFMontageComponent.h, строка 40 · prototype

```
FUAFMontageEvalData::FUAFMontageEvalData()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-342996"></a>

## FUAFMontageEvalData::FUAFMontageEvalData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/UAFMontageComponent.h, строка 41 · function

```
FUAFMontageEvalData::FUAFMontageEvalData(UAnimMontage * InMontage,float InPosition,float InPlayRate,float InBlendStartAlpha,const FAlphaBlend & InBlendInfo,const UBlendProfile * InBlendProfile)
```

AST · строки 41–49

```
42 Инициализирует — : Montage(InMontage) , BlendInfo(InBlendInfo) , ActiveBlendProfile(InBlendProfile) , MontagePosition(InPosition) , MontagePlayRate(InPlayRate) , BlendStartAlpha(InBlendStartAlpha)
48 Пустое тело функции.
```

<a id="sym-342997"></a>

## FUAFMontageEvalData::IsActive

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/UAFMontageComponent.h, строка 52 · function

```
bool FUAFMontageEvalData::IsActive() const
```

AST · строки 52–52

```
52 Возвращает (Montage != nullptr && BlendInfo.GetDesiredValue() != 0.0f)
```

<a id="sym-342998"></a>

## FUAFMontageEvalData::GetMontage

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/UAFMontageComponent.h, строка 55 · function

```
const UAnimMontage * FUAFMontageEvalData::GetMontage() const
```

AST · строки 55–55

```
55 Возвращает Montage
```

<a id="sym-342999"></a>

## FUAFMontageEvalData::GetBlendInfo

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/UAFMontageComponent.h, строка 58 · function

```
const FAlphaBlend & FUAFMontageEvalData::GetBlendInfo() const
```

Границы Ctags · строки 58–58

```
58 Возвращает BlendInfo
```

<a id="sym-343000"></a>

## FUAFMontageComponent::FUAFMontageComponent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/UAFMontageComponent.h, строка 86 · prototype

```
FUAFMontageComponent::FUAFMontageComponent()
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

